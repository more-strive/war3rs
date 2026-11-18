//! 设备带三站：视口/深度域/裁剪盒站+帧清体+UI 正交构造（E-0268 面③
//! 消费；纯消费零新取证，2026-11-18）。
//!
//! 可执行转录（e0268.md 面③ asm 级）：视口站 [`viewport_station`]（槽18
//! FUN_6f0f11d0：参数序 **(x1,x2,y1,y2,near,far) 归一化 0..1**；像素化=
//! `[ctx+0xbf0]×p1/p2`（X 标度）与 `[ctx+0xbec]×p3/p4`（Y 标度）×4→
//! glViewport(x1,y1,x2−x1,y2−y1)→glDepthRange(p5,p6)→glScissor 同矩形）
//! ×帧清体 [`frame_clear`]（FUN_6f0f0a90：DepthMask 开→全屏
//! (0,1.0,0,1.0,0,1.0)→glClearColor〔ctx+0xe2 bit6 清零→**0xffff0000**
//! r=(v>>16)&0xff 提取式；否则 ctx+0x38〕→**glClear(0x4100)=
//! GL_COLOR|GL_DEPTH 无 stencil**→还原）×UI 正交构造体（FUN_6f0d30f0：
//! near=0、far=**0x43fa0000=500.0**）。
//!
//! 设备带（GL 桥）=journal 承载不模拟 GPU；运行期值（ctx 域读数）=
//! 显式输入。

// ===== 常量锚（e0268.md 面③） =====

/// 视口站（槽18 FUN_6f0f11d0——参数序 x1,x2,y1,y2,near,far）。
pub const FN_VIEWPORT_STATION: u32 = 0x6f0f_11d0;
/// 视口六浮点存体（FUN_6f0e71d0→ctx+0xe4..0xf8）。
pub const FN_VIEWPORT_STORE: u32 = 0x6f0e_71d0;
/// 像素化体（FUN_6f7712e0）。
pub const FN_PIXELATE: u32 = 0x6f77_12e0;
/// 帧清体（FUN_6f0f0a90）。
pub const FN_FRAME_CLEAR: u32 = 0x6f0f_0a90;
/// UI 正交投影构造体（FUN_6f0d30f0——呈现环内）。
pub const FN_UI_ORTHO: u32 = 0x6f0d_30f0;
/// glClear 掩码（GL_COLOR|GL_DEPTH=0x4100——无 stencil）。
pub const GL_CLEAR_MASK: u32 = 0x4100;
/// UI 正交 far（0x43fa0000=500.0f）。
pub const UI_ORTHO_FAR: f32 = 500.0;
/// UI 正交 near。
pub const UI_ORTHO_NEAR: f32 = 0.0;
/// 清色兜底（ctx+0xe2 bit6 清零态：0xffff0000——r=(v>>16)&0xff 提取式）。
pub const CLEAR_COLOR_FALLBACK: u32 = 0xffff_0000;

// ===== 视口站 =====

/// 视口站输入（归一化 0..1 六参+像素化标度域读数）。
#[derive(Debug, Clone, Copy)]
pub struct ViewportInput {
    /// p1=x1（归一化）。
    pub x1: f32,
    /// p2=x2。
    pub x2: f32,
    /// p3=y1。
    pub y1: f32,
    /// p4=y2。
    pub y2: f32,
    /// p5=near（glDepthRange）。
    pub near: f32,
    /// p6=far。
    pub far: f32,
    /// [ctx+0xbf0] X 标度运行期值。
    pub scale_x: f32,
    /// [ctx+0xbec] Y 标度运行期值。
    pub scale_y: f32,
}

/// 视口站产出（GL 调用序 journal）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportOutcome {
    /// 像素化 x1（`scale_x×p1/p2×4`）。
    pub px_x1: f32,
    /// 像素化 y1。
    pub px_y1: f32,
    /// glViewport 宽（像素化 x2−x1）。
    pub px_w: f32,
    /// glViewport 高。
    pub px_h: f32,
    /// glDepthRange(near,far)。
    pub depth_range: [f64; 2],
}

/// 视口站（FUN_6f0f11d0 转录：像素化双轴→glViewport→glDepthRange→
/// glScissor 同矩形；ctx+0xe4..0xf8 六浮点存=FUN_6f0e71d0 调用方承载）。
pub fn viewport_station(input: &ViewportInput) -> ViewportOutcome {
    let px_x1 = input.scale_x * input.x1 / input.x2 * 4.0;
    let px_x2 = input.scale_x * input.x2 / input.x2 * 4.0;
    let px_y1 = input.scale_y * input.y1 / input.y2 * 4.0;
    let px_y2 = input.scale_y * input.y2 / input.y2 * 4.0;
    ViewportOutcome {
        px_x1,
        px_y1,
        px_w: px_x2 - px_x1,
        px_h: px_y2 - px_y1,
        depth_range: [input.near as f64, input.far as f64],
    }
}

// ===== 帧清体 =====

/// 帧清产出（journal）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameClearOutcome {
    /// 清色（bit6 清零态=0xffff0000 提取式〔r=(v>>16)&0xff〕；否则
    /// ctx+0x38 读数）。
    pub clear_color: u32,
    /// glClear 掩码（0x4100=COLOR|DEPTH 无 stencil）。
    pub clear_mask: u32,
    /// 全屏视口序（FUN_6f0e7370 取视口→vt+0x48 全屏 (0,1.0,0,1.0,
    /// 0,1.0)→还原——journal 承载）。
    pub fullscreen_roundtrip: bool,
}

/// 帧清体（FUN_6f0f0a90 转录：DepthMask 开→全屏→glClearColor→
/// glClear(0x4100)→还原 DepthMask→还原视口）。`e2_bit6_set`=ctx+0xe2
/// bit6 置位读数（清零态=兜底 0xffff0000）；`color_0x38`=ctx+0x38 读数。
pub fn frame_clear(e2_bit6_set: bool, color_0x38: u32) -> FrameClearOutcome {
    FrameClearOutcome {
        clear_color: if e2_bit6_set {
            color_0x38
        } else {
            CLEAR_COLOR_FALLBACK
        },
        clear_mask: GL_CLEAR_MASK,
        fullscreen_roundtrip: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewport_pixelate_and_ranges() {
        let v = viewport_station(&ViewportInput {
            x1: 0.0,
            x2: 1.0,
            y1: 0.0,
            y2: 1.0,
            near: 0.0,
            far: 1.0,
            scale_x: 800.0,
            scale_y: 600.0,
        });
        // 全屏：像素化=标度×p/p×4=标度×4；w/h=x2−x1 像素化差。
        assert_eq!(v.px_x1, 0.0);
        assert!((v.px_w - 3200.0).abs() < 1e-3, "X 标度×4");
        assert!((v.px_h - 2400.0).abs() < 1e-3);
        assert_eq!(v.depth_range, [0.0, 1.0]);
        // 半屏：x1=0.25/x2=0.75→像素化按 p/p2 比。
        let v = viewport_station(&ViewportInput {
            x1: 0.25,
            x2: 0.75,
            y1: 0.0,
            y2: 1.0,
            near: 0.1,
            far: 0.9,
            scale_x: 800.0,
            scale_y: 600.0,
        });
        assert!((v.px_x1 - 800.0 * 0.25 / 0.75 * 4.0).abs() < 1e-3);
        assert!((v.depth_range[0] - 0.1).abs() < 1e-6 && (v.depth_range[1] - 0.9).abs() < 1e-6);
    }

    #[test]
    fn frame_clear_forms() {
        // bit6 清零态：兜底 0xffff0000。
        let o = frame_clear(false, 0x1234_5678);
        assert_eq!(o.clear_color, 0xffff_0000);
        assert_eq!(o.clear_mask, 0x4100, "COLOR|DEPTH 无 stencil");
        assert!(o.fullscreen_roundtrip);
        // bit6 置位：ctx+0x38 读数。
        let o = frame_clear(true, 0x1122_3344);
        assert_eq!(o.clear_color, 0x1122_3344);
    }

    #[test]
    fn ui_ortho_and_anchors() {
        assert_eq!(UI_ORTHO_FAR, 500.0);
        assert_eq!(UI_ORTHO_FAR.to_bits(), 0x43fa_0000, "0x43fa0000 位钉");
        assert_eq!(UI_ORTHO_NEAR, 0.0);
        assert_eq!(FN_VIEWPORT_STATION, 0x6f0f_11d0);
        assert_eq!(FN_FRAME_CLEAR, 0x6f0f_0a90);
        assert_eq!(FN_UI_ORTHO, 0x6f0d_30f0);
    }
}
