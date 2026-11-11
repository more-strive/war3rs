//! WASAPI loopback PCM 段捕获（ADR-0001 §决策 2：仅作哈希源）。默认渲染设备
//! 回路 → 混音格式识别 → 流式段切分（`segmenter::PcmSegmenter`）→ 段哈希。
//!
//! 静音纪律：`AUDCLNT_BUFFERFLAGS_SILENT` 段缓冲内容未定义——按全零字节
//! 哈希（schema 约定），保证静音段哈希可复现。
//!
//! 枚举器实例化：windows 0.59 无 coclass 助手函数，走 CoCreateInstance，
//! CLSID_MMDeviceEnumerator = BCDE0395-E52F-467C-8E3D-C4579291692E
//! （公开 SDK 值，MMDeviceAPI.h）。

#![cfg(windows)]

use windows::core::{IUnknown, GUID, PCWSTR};
use windows::Win32::Foundation::{RPC_E_CHANGED_MODE, WAIT_OBJECT_0};
use windows::Win32::Media::Audio::{
    eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator,
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
    AUDCLNT_STREAMFLAGS_LOOPBACK, WAVEFORMATEX,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED,
};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

use crate::segmenter::{PcmSegmenter, RawSegment};
use crate::session::Clock;

/// MMDeviceAPI 公开 CLSID：MMDeviceEnumerator。
const CLSID_MMDEVICE_ENUMERATOR: GUID = GUID::from_u128(0xBCDE0395_E52F_467C_8E3D_C4579291692E);

/// PCM 捕获结果（段序列 + 格式标识）。
pub struct PcmOutcome {
    pub segments: Vec<RawSegment>,
    pub format: String,
}

/// 阻塞捕获循环：默认渲染设备 loopback，直至 `deadline_us` 到点。
pub fn run_until(clock: &Clock, deadline_us: u64, segment_ms: u32) -> Result<PcmOutcome, String> {
    // COM：本线程 MTA；已按其他套间初始化时容忍 RPC_E_CHANGED_MODE。
    let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    if hr.is_err() && hr != RPC_E_CHANGED_MODE {
        return Err(format!("CoInitializeEx 失败：HRESULT {hr:?}"));
    }

    let enumerator: IMMDeviceEnumerator = unsafe {
        CoCreateInstance::<Option<&IUnknown>, IMMDeviceEnumerator>(
            &CLSID_MMDEVICE_ENUMERATOR,
            None,
            CLSCTX_ALL,
        )
    }
    .map_err(|e| format!("CoCreateInstance(MMDeviceEnumerator) 失败：{e}"))?;
    let device = unsafe { enumerator.GetDefaultAudioEndpoint(eRender, eConsole) }
        .map_err(|e| format!("GetDefaultAudioEndpoint(eRender,eConsole) 失败：{e}"))?;
    let client: IAudioClient = unsafe { device.Activate(CLSCTX_ALL, None) }
        .map_err(|e| format!("IMMDevice::Activate(IAudioClient) 失败：{e}"))?;
    let mix: *mut WAVEFORMATEX =
        unsafe { client.GetMixFormat() }.map_err(|e| format!("GetMixFormat 失败：{e}"))?;
    if mix.is_null() {
        return Err("GetMixFormat 返回空格式".into());
    }
    let format_tag = read_format(mix);
    let block_align = unsafe { (*mix).nBlockAlign } as usize;
    let sample_rate = unsafe { (*mix).nSamplesPerSec };
    if block_align == 0 || sample_rate == 0 {
        return Err(format!("混音格式异常：{format_tag}"));
    }

    unsafe {
        client.Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_LOOPBACK | AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
            10_000_000, // 1s（100ns 单位）
            0,
            mix,
            None,
        )
    }
    .map_err(|e| format!("IAudioClient::Initialize(loopback) 失败：{e}"))?;

    let event = unsafe { CreateEventW(None, false, false, PCWSTR::null()) }
        .map_err(|e| format!("CreateEventW 失败：{e}"))?;
    unsafe { client.SetEventHandle(event) }.map_err(|e| format!("SetEventHandle 失败：{e}"))?;
    let capture: IAudioCaptureClient = unsafe { client.GetService() }
        .map_err(|e| format!("GetService(IAudioCaptureClient) 失败：{e}"))?;
    unsafe { client.Start() }.map_err(|e| format!("IAudioClient::Start 失败：{e}"))?;

    let mut segmenter = PcmSegmenter::new(segment_ms, sample_rate, block_align, format_tag.clone())
        .map_err(|e| format!("段切分器初始化失败：{e}"))?;
    let mut segments = Vec::new();
    let mut stop = false;
    while !stop {
        // loopback 事件只在有声时触发：等待 + 超时轮询（100ms）双路径。
        let signaled = unsafe { WaitForSingleObject(event, 100) };
        if signaled == WAIT_OBJECT_0 {
            loop {
                let packet = unsafe { capture.GetNextPacketSize() }
                    .map_err(|e| format!("GetNextPacketSize 失败：{e}"))?;
                if packet == 0 {
                    break;
                }
                let mut data: *mut u8 = std::ptr::null_mut();
                let mut frames = 0u32;
                let mut flags = 0u32;
                unsafe { capture.GetBuffer(&mut data, &mut frames, &mut flags, None, None) }
                    .map_err(|e| format!("GetBuffer 失败：{e}"))?;
                if frames > 0 {
                    let byte_len = (frames as usize) * block_align;
                    if flags & (AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0 {
                        // 静音段：按全零哈希（schema 约定）。
                        segments.extend(segmenter.feed(&vec![0u8; byte_len])?);
                    } else if !data.is_null() {
                        let bytes = unsafe { std::slice::from_raw_parts(data, byte_len) };
                        segments.extend(segmenter.feed(bytes)?);
                    }
                }
                unsafe { capture.ReleaseBuffer(frames) }
                    .map_err(|e| format!("ReleaseBuffer 失败：{e}"))?;
            }
        }
        if clock.now_us() >= deadline_us {
            stop = true;
        }
    }
    unsafe { client.Stop() }.map_err(|e| format!("IAudioClient::Stop 失败：{e}"))?;
    if let Some(tail) = segmenter.finish() {
        segments.push(tail);
    }
    // CoUninitialize 省略：进程退出统一回收（MTA 引用计数由进程生命周期覆盖）。
    Ok(PcmOutcome {
        segments,
        format: format_tag,
    })
}

/// 读取混音格式标识：`<样本编码>_<采样率>_<声道>`；采样编码按
/// wFormatTag / WAVEFORMATEXTENSIBLE SubFormat 判别（IEEE_FLOAT=3 → f<bits>le；
/// PCM=1 → s<bits>le；EXTENSIBLE 按 SubFormat GUID Data1 判别 1=整数/3=浮点，
/// 公开 SDK GUID 值）。
fn read_format(p: *const WAVEFORMATEX) -> String {
    unsafe {
        let rate = (*p).nSamplesPerSec;
        let ch = (*p).nChannels;
        let bits = (*p).wBitsPerSample;
        let tag = (*p).wFormatTag;
        let enc = match tag {
            3 => format!("f{bits}le"), // WAVE_FORMAT_IEEE_FLOAT
            1 => format!("s{bits}le"), // WAVE_FORMAT_PCM
            0xFFFE => {
                // EXTENSIBLE：cbSize(≥22) 才有 SubFormat。
                let cb = (*p).cbSize;
                if cb >= 22 {
                    let ext = std::ptr::read_unaligned(
                        p as *const windows::Win32::Media::Audio::WAVEFORMATEXTENSIBLE,
                    );
                    match ext.SubFormat.data1 {
                        1 => format!("s{bits}le"), // KSDATAFORMAT_SUBTYPE_PCM
                        3 => format!("f{bits}le"), // KSDATAFORMAT_SUBTYPE_IEEE_FLOAT
                        other => format!("sub{other:x}_{bits}"),
                    }
                } else {
                    format!("ext_{bits}")
                }
            }
            other => format!("tag{other:x}_{bits}"),
        };
        format!("{enc}_{rate}_{ch}")
    }
}

#[cfg(test)]
mod tests {
    use windows::core::GUID;
    // read_format 依赖设备混音格式指针，真值在真机录制时核验；
    // 纯逻辑段切分已在 segmenter 单测覆盖。CLSID 为公开 SDK 值锚。
    #[test]
    fn clsid_matches_public_sdk_value() {
        assert_eq!(
            super::CLSID_MMDEVICE_ENUMERATOR,
            GUID::from_u128(0xBCDE0395_E52F_467C_8E3D_C4579291692E)
        );
    }
}
