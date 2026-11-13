//! DXGI Desktop Duplication 帧捕获（ADR-0001 §决策 2：**仅作哈希源，绝不参与
//! 任何视觉判断**）。桌面复制帧 → 可选窗口矩形裁剪 → 打包行字节 SHA-256。
//!
//! 事实：桌面复制只在画面变化时交付帧——帧序列即「桌面变化事件流」；
//! 静态 UI 面会得到稀疏帧序列。同刻重复不手工去重（复制层语义决定）。

#![cfg(windows)]

use sha2::Digest;
use windows::core::Interface;
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D, D3D11_CPU_ACCESS_READ,
    D3D11_CREATE_DEVICE_FLAG, D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ, D3D11_SDK_VERSION,
    D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIAdapter1, IDXGIOutput1, IDXGIOutputDuplication, IDXGIResource,
    DXGI_ERROR_ACCESS_LOST, DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_DESC, DXGI_OUTDUPL_FRAME_INFO,
};

use crate::assemble::{sha256_hex, RawFrame};
use crate::session::Clock;

/// `DXGI_STATUS_WAIT_TIMEOUT`（0x087A0027，success-severity；公开 SDK 值）——
/// AcquireNextFrame 超时的真实返回。windows 0.59 只定义了 error-severity 别名
/// `DXGI_ERROR_WAIT_TIMEOUT`（0x887A0027），两值都按超时处理。
const DXGI_STATUS_WAIT_TIMEOUT: windows::core::HRESULT =
    windows::core::HRESULT(0x087A0027_u32 as _);

/// 裁剪区域（屏幕坐标）。`None` = 整帧。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crop {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// 捕获会话（一个桌面输出的复制流 + 预建 staging 纹理）。
pub struct FrameCapturer {
    duplication: IDXGIOutputDuplication,
    context: ID3D11DeviceContext,
    staging: ID3D11Texture2D,
    width: u32,
    height: u32,
}

impl FrameCapturer {
    /// 初始化：默认适配器输出 0（主显示器）的复制流。
    pub fn new() -> Result<Self, String> {
        let mut device: Option<ID3D11Device> = None;
        let mut context: Option<ID3D11DeviceContext> = None;
        let mut feature_level = D3D_FEATURE_LEVEL::default();
        let adapter: Option<&windows::Win32::Graphics::Dxgi::IDXGIAdapter> = None;
        unsafe {
            D3D11CreateDevice(
                adapter,
                D3D_DRIVER_TYPE_HARDWARE,
                Default::default(),
                D3D11_CREATE_DEVICE_FLAG(0),
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                Some(&mut feature_level),
                Some(&mut context),
            )
        }
        .map_err(|e| format!("D3D11CreateDevice 失败：{e}"))?;
        let device = device.ok_or("D3D11CreateDevice 未返回设备")?;
        let context = context.ok_or("D3D11CreateDevice 未返回立即上下文")?;

        let factory: windows::Win32::Graphics::Dxgi::IDXGIFactory1 =
            unsafe { CreateDXGIFactory1() }.map_err(|e| format!("CreateDXGIFactory1 失败：{e}"))?;
        let adapter1: IDXGIAdapter1 = unsafe { factory.EnumAdapters1(0) }
            .map_err(|e| format!("EnumAdapters1(0) 失败：{e}"))?;
        let output = unsafe { adapter1.EnumOutputs(0) }
            .map_err(|e| format!("EnumOutputs(0) 失败（无显示输出）：{e}"))?;
        let output1: IDXGIOutput1 = output
            .cast()
            .map_err(|e| format!("QueryInterface(IDXGIOutput1) 失败：{e}"))?;
        let duplication: IDXGIOutputDuplication = unsafe { output1.DuplicateOutput(&device) }
            .map_err(|e| format!("DuplicateOutput 失败：{e}"))?;

        let desc: DXGI_OUTDUPL_DESC = unsafe { duplication.GetDesc() };
        let width = desc.ModeDesc.Width;
        let height = desc.ModeDesc.Height;

        let tex_desc = D3D11_TEXTURE2D_DESC {
            Width: width,
            Height: height,
            MipLevels: 1,
            ArraySize: 1,
            Format: desc.ModeDesc.Format,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_STAGING,
            BindFlags: 0,
            CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
            MiscFlags: 0,
        };
        let mut staging: Option<ID3D11Texture2D> = None;
        unsafe { device.CreateTexture2D(&tex_desc, None, Some(&mut staging)) }
            .map_err(|e| format!("CreateTexture2D(staging) 失败：{e}"))?;
        let staging = staging.ok_or("CreateTexture2D 未返回纹理")?;

        Ok(FrameCapturer {
            duplication,
            context,
            staging,
            width,
            height,
        })
    }

    /// 阻塞捕获循环（B 案=到达驱动，既有行为）：直至 `deadline_us`（时钟域）
    /// 到点；返回帧哈希记录序列。每帧记录到达绝对时标（加法扩展）。
    /// `crop` 相对桌面帧坐标（越界自动钳位；裁剪面积为空即报错——静默产出
    /// 全零尺寸哈希会让双端 diff 失去意义，窗口最小化/离屏属操作错误，显式失败）。
    pub fn run_until(
        &mut self,
        clock: &Clock,
        deadline_us: u64,
        crop: Option<Crop>,
    ) -> Result<Vec<RawFrame>, String> {
        self.validate_crop(crop)?;
        let mut frames = Vec::new();
        let mut lost_reinits = 0u32;
        loop {
            if clock.now_us() >= deadline_us {
                return Ok(frames);
            }
            match self.acquire_next(100, &mut lost_reinits)? {
                Acquired::NewFrame => {
                    frames.push(self.sample_staging(clock, crop)?);
                }
                Acquired::NoNewFrame => continue,
                Acquired::Rebuilt => continue,
            }
        }
    }

    /// 阻塞捕获循环（A 案=固定节拍拉取，K2 标定期 §1）：按 `tick_period_us`
    /// 网格采样——每拍先以零超时拉取复制层最新交付（有新帧则更新暂存纹理，
    /// 无新帧保持原内容），随后对暂存纹理当前内容采样一帧。桌面静止时产出
    /// 重复哈希样本（密度恒定=两案对比的可比前提；游程坍缩口径可归一重复）。
    /// 首帧交付前不产样本（暂存纹理尚无内容，不猜）。
    pub fn run_until_fixed_tick(
        &mut self,
        clock: &Clock,
        deadline_us: u64,
        crop: Option<Crop>,
        tick_period_us: u64,
    ) -> Result<Vec<RawFrame>, String> {
        self.validate_crop(crop)?;
        if tick_period_us == 0 {
            return Err("固定节拍周期必须为正".into());
        }
        let mut frames = Vec::new();
        let mut lost_reinits = 0u32;
        let mut have_content = false;
        let start_us = clock.now_us();
        let mut tick: u64 = 1;
        loop {
            let target_us = start_us.saturating_add(tick.saturating_mul(tick_period_us));
            if target_us >= deadline_us {
                return Ok(frames);
            }
            clock.wait_until(target_us);
            match self.acquire_next(0, &mut lost_reinits)? {
                Acquired::NewFrame => have_content = true,
                Acquired::Rebuilt => have_content = false,
                Acquired::NoNewFrame => {}
            }
            if have_content {
                frames.push(self.sample_staging(clock, crop)?);
            }
            tick += 1;
        }
    }

    fn validate_crop(&self, crop: Option<Crop>) -> Result<(), String> {
        if let Some(c) = crop {
            let x0 = (c.left.max(0) as u32).min(self.width);
            let y0 = (c.top.max(0) as u32).min(self.height);
            let x1 = (c.right.max(0) as u32).min(self.width);
            let y1 = (c.bottom.max(0) as u32).min(self.height);
            if x1 <= x0 || y1 <= y0 {
                return Err(format!(
                    "裁剪区为空（桌面 {}x{}，窗口矩形 {:?}）——目标窗最小化或完全离屏，拒绝产出空哈希流",
                    self.width, self.height, c
                ));
            }
        }
        Ok(())
    }

    /// 拉取下一帧到暂存纹理。`timeout_ms`=0 表示非阻塞轮询（固定节拍模式）；
    /// 返回是否交付了新帧、或复制会话已重建（重建后暂存纹理无内容）。
    fn acquire_next(
        &mut self,
        timeout_ms: u32,
        lost_reinits: &mut u32,
    ) -> Result<Acquired, String> {
        let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
        let mut resource: Option<IDXGIResource> = None;
        let acquired = unsafe {
            self.duplication
                .AcquireNextFrame(timeout_ms, &mut info, &mut resource)
        };
        let resource = match acquired {
            Ok(()) => resource,
            Err(e)
                if e.code() == DXGI_STATUS_WAIT_TIMEOUT || e.code() == DXGI_ERROR_WAIT_TIMEOUT =>
            {
                return Ok(Acquired::NoNewFrame);
            }
            Err(e) if e.code() == DXGI_ERROR_ACCESS_LOST => {
                // 系统/显示拓扑变化：复制会话失效，重建（有界重试）。
                *lost_reinits += 1;
                if *lost_reinits > 3 {
                    return Err("DXGI 复制会话反复失效（ACCESS_LOST×3）".into());
                }
                let refreshed = Self::new()?;
                self.duplication = refreshed.duplication;
                self.context = refreshed.context;
                self.staging = refreshed.staging;
                self.width = refreshed.width;
                self.height = refreshed.height;
                return Ok(Acquired::Rebuilt);
            }
            Err(e) => return Err(format!("AcquireNextFrame 失败：{e}")),
        };
        let Some(res) = resource else {
            // 复制层超时以 success-severity 返回时无资源可取。
            return Ok(Acquired::NoNewFrame);
        };
        let tex: ID3D11Texture2D = res
            .cast()
            .map_err(|e| format!("帧资源 QueryInterface(Texture2D) 失败：{e}"))?;
        unsafe { self.context.CopyResource(&self.staging, &tex) };
        unsafe { self.duplication.ReleaseFrame() }
            .map_err(|e| format!("ReleaseFrame 失败：{e}"))?;
        Ok(Acquired::NewFrame)
    }

    /// 对暂存纹理当前内容采样一帧（Map→逐行打包哈希→Unmap）。
    fn sample_staging(&mut self, clock: &Clock, crop: Option<Crop>) -> Result<RawFrame, String> {
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        unsafe {
            self.context
                .Map(&self.staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
        }
        .map_err(|e| format!("Map(staging) 失败：{e}"))?;

        let (hash, w, h) = hash_mapped_frame(&mapped, self.width, self.height, crop);
        let t_us = clock.now_us();
        let frame = RawFrame {
            t_us,
            // 到达绝对时标（加法扩展）：会话钟原点的绝对时刻 + 相对读数线性映射。
            arrival_epoch_us: Some(clock.epoch_us_at(t_us)),
            width: w,
            height: h,
            sha256: hash,
        };

        unsafe { self.context.Unmap(&self.staging, 0) };
        Ok(frame)
    }
}

/// `acquire_next` 的拉取结果。
enum Acquired {
    /// 交付了新帧（已复制进暂存纹理并释放复制层帧）。
    NewFrame,
    /// 无新帧交付（超时/无资源）。
    NoNewFrame,
    /// 复制会话重建（暂存纹理已换新，内容无效）。
    Rebuilt,
}

/// 对映射帧逐行打包并哈希（去行距 RowPitch；裁剪在行内切片）。
/// 返回（哈希, 哈希区宽, 哈希区高）。
fn hash_mapped_frame(
    mapped: &D3D11_MAPPED_SUBRESOURCE,
    width: u32,
    height: u32,
    crop: Option<Crop>,
) -> (String, u32, u32) {
    // 复制模式桌面格式为 B8G8R8A8 系，每像素 4 字节。
    const BPP: usize = 4;
    let x0 = crop.map_or(0u32, |c| c.left.max(0) as u32).min(width);
    let y0 = crop.map_or(0u32, |c| c.top.max(0) as u32).min(height);
    let x1 = crop.map_or(width, |c| c.right.max(0) as u32).min(width);
    let y1 = crop.map_or(height, |c| c.bottom.max(0) as u32).min(height);
    let cw = x1.saturating_sub(x0);
    let ch = y1.saturating_sub(y0);
    let mut hasher = sha2::Sha256::new();
    let base = mapped.pData as *const u8;
    let pitch = mapped.RowPitch as usize;
    unsafe {
        for row in y0..y1 {
            let row_ptr = base.add((row as usize) * pitch + (x0 as usize) * BPP);
            let bytes = std::slice::from_raw_parts(row_ptr, (cw as usize) * BPP);
            hasher.update(bytes);
        }
    }
    (sha256_hex(&hasher.finalize()), cw, ch)
}

/// 窗口矩形 → 裁剪区（屏幕坐标口径一致）。
pub fn crop_from_window_rect(rect: (i32, i32, i32, i32)) -> Crop {
    let (l, t, r, b) = rect;
    Crop {
        left: l,
        top: t,
        right: r,
        bottom: b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_from_rect_fields() {
        let c = crop_from_window_rect((10, 20, 110, 220));
        assert_eq!((c.left, c.top, c.right, c.bottom), (10, 20, 110, 220));
    }

    #[test]
    fn timeout_status_constants_match_sdk_values() {
        // 公开 SDK 值锚：DXGI_STATUS_WAIT_TIMEOUT=0x087A0027，
        // windows 0.59 别名 DXGI_ERROR_WAIT_TIMEOUT=0x887A0027。
        assert_eq!(
            DXGI_STATUS_WAIT_TIMEOUT,
            windows::core::HRESULT(0x087A0027u32 as _)
        );
        assert_eq!(
            DXGI_ERROR_WAIT_TIMEOUT,
            windows::core::HRESULT(0x887A0027u32 as _)
        );
    }
}
