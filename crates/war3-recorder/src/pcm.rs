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

/// 样本钟→墙钟锚：一个 WASAPI 包首样本的（流内样本序，采集时刻 QPC 值）。
/// `qpcPosition` 为公开 SDK 语义（GetBuffer 出参=包内首帧的性能计数时刻），
/// 与读取时刻无关（包内容是设备缓冲中更早采集的数据）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PacketAnchor {
    start_sample: u64,
    qpc: i64,
}

/// 段首边界绝对时标（UNIX epoch 微秒）：取「样本序 ≤ 段首样本序」的最近
/// 包锚，按样本钟线性内推 QPC（100ns 域整数运算），再经会话钟原点映射。
/// 无锚（设备未提供 qpcPosition）返回 None——留空不猜。
fn boundary_epoch_us(
    seg_start_sample: u64,
    anchors: &[PacketAnchor],
    sample_rate: u32,
    clock: &Clock,
) -> Option<u64> {
    let anchor = anchors
        .iter()
        .rev()
        .find(|a| a.start_sample <= seg_start_sample)?;
    let delta_100ns =
        ((seg_start_sample - anchor.start_sample) as i128) * 10_000_000i128 / (sample_rate as i128);
    let qpc_at =
        (anchor.qpc as i128 + delta_100ns).clamp(i64::MIN as i128, i64::MAX as i128) as i64;
    clock
        .qpc_to_session_us(qpc_at)
        .map(|session_us| clock.epoch_us_at(session_us))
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
    // 段边界绝对时标锚（K2 标定期 §1「记录段边界绝对时标」）：
    // 每个包首样本的（流内样本序, 采集时刻 QPC）——GetBuffer qpcPosition 出参，
    // 公开 SDK 语义；设备不提供（=0）时无锚，相关段边界留空。
    let mut anchors: Vec<PacketAnchor> = Vec::new();
    let mut fed_samples: u64 = 0;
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
                let mut device_pos = 0u64;
                let mut qpc_pos = 0u64;
                unsafe {
                    capture.GetBuffer(
                        &mut data,
                        &mut frames,
                        &mut flags,
                        Some(&mut device_pos),
                        Some(&mut qpc_pos),
                    )
                }
                .map_err(|e| format!("GetBuffer 失败：{e}"))?;
                if frames > 0 {
                    let byte_len = (frames as usize) * block_align;
                    let mut fed_this = 0u64;
                    let emitted;
                    if flags & (AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0 {
                        // 静音段：按全零哈希（schema 约定）。
                        emitted = segmenter.feed(&vec![0u8; byte_len])?;
                        fed_this = frames as u64;
                    } else if !data.is_null() {
                        let bytes = unsafe { std::slice::from_raw_parts(data, byte_len) };
                        emitted = segmenter.feed(bytes)?;
                        fed_this = frames as u64;
                    } else {
                        emitted = Vec::new();
                    }
                    if fed_this > 0 {
                        if qpc_pos != 0 {
                            anchors.push(PacketAnchor {
                                start_sample: fed_samples,
                                qpc: qpc_pos as i64,
                            });
                        }
                        fed_samples += fed_this;
                        for mut seg in emitted {
                            seg.boundary_epoch_us =
                                boundary_epoch_us(seg.start_sample, &anchors, sample_rate, clock);
                            segments.push(seg);
                        }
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
    if let Some(mut tail) = segmenter.finish() {
        tail.boundary_epoch_us = boundary_epoch_us(tail.start_sample, &anchors, sample_rate, clock);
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

    #[test]
    fn boundary_epoch_uses_latest_covering_anchor_linearly() {
        // 合成锚链：锚 0 覆盖样本 0..9600（qpc=会话原点），锚 1 从 9600 起
        // （qpc=原点+0.2s）。段首取样本序 ≤ 段首的最近锚线性内推。
        let clock = crate::session::Clock::start().unwrap();
        let rate = 48_000u32;
        let anchors = vec![
            super::PacketAnchor {
                start_sample: 0,
                qpc: clock.origin_qpc(),
            },
            super::PacketAnchor {
                start_sample: 9_600,
                qpc: clock.origin_qpc() + 2_000_000, // 0.2s（100ns 域）
            },
        ];
        // 段首 2400（0.05s）→ 锚 0 内推：会话相对 50_000us。
        let got = super::boundary_epoch_us(2_400, &anchors, rate, &clock).unwrap();
        assert_eq!(
            Some(got),
            clock
                .qpc_to_session_us(clock.origin_qpc() + 500_000)
                .map(|us| clock.epoch_us_at(us))
        );
        // 段首 9600（0.2s）→ 取锚 1（最近覆盖锚），非锚 0 内推（同值但路径不同）。
        let got2 = super::boundary_epoch_us(9_600, &anchors, rate, &clock).unwrap();
        assert_eq!(
            Some(got2),
            clock
                .qpc_to_session_us(clock.origin_qpc() + 2_000_000)
                .map(|us| clock.epoch_us_at(us))
        );
    }

    #[test]
    fn boundary_epoch_absent_or_preceding_anchor_is_none() {
        let clock = crate::session::Clock::start().unwrap();
        // 无锚 → None（留空不猜）。
        assert_eq!(super::boundary_epoch_us(0, &[], 48_000, &clock), None);
        // 锚 qpc 早于会话原点（不成立的时间）→ None，不猜负值。
        let anchors = vec![super::PacketAnchor {
            start_sample: 0,
            qpc: clock.origin_qpc() - 1,
        }];
        assert_eq!(super::boundary_epoch_us(0, &anchors, 48_000, &clock), None);
    }
}
