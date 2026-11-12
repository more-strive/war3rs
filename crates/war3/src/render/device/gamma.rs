//! gamma 换算链接入（设备层 gamma ramp 应用+重应用四点）。
//!
//! 消费证据（全部在库，零桥）：
//! - **E-0106 §⑩**（落码 `crate::devchain`，只读消费）：gamma_convert
//!   `(100−v)/100.0`、基表槽7 存值器 vs OGL 槽7 应用体分工、getter/setter
//!   this+0xd8、第二应用体 0x584 槽21/能力位 0x594&0x20000、重应用四点、
//!   公开 thunk `FUN_6f0e3310`（单例 vt+0x1c 直达派生槽7，force=0）。
//! - **E-0175 五项闭合**（摘要 `evidence/summaries/e0175-gamma-residual.txt`
//!   sha256 `b30862d9…`）：
//!   - E2 ramp pow 指数=`gamma_f + rand()/32767.0f/1000.0f`（IAT rand 直读
//!     0x6f94e414；一次应用取一次 rand 整 ramp 共用；灰度 ramp 三通道同值）；
//!   - E3 双布局同偏移终裁（+0x57c/0x580/0x584 两类分立，见 `d3d_shape`）；
//!   - E4 FUN_6f0e51f0=设备激活反查询 `*(this+0x9c)==0`（勘误 E-0018/E-0099
//!     「最小化查询」读法）；
//!   - E5 0x594=D3DCAPS9.Caps2（GetDeviceCaps 运行时填写）、0x20000=
//!     D3DCAPS2_FULLSCREENGAMMA 无游戏侧置位方；GL 版无能力门（仅 0x9c 门）
//!     ——双后端能力差异；
//!   - E1 状态5 arg2=滑条帧+0x1f4 float 实时值 ftol 取整（两站同构）。
//!
//! 建模口径：GL/D3D 双应用体**完全同构**（E-0175 E2 原话；差异仅落 ramp
//! 通道——GL=SetDeviceGammaRamp(this+0x57c)，D3D=this+0x584 vt+0x54 槽21），
//! 故共用 [`apply_gamma_model`] 核心、按后端注入落点。rand 为注入边界
//! （CRT rand 序列属运行期实现面，模型不冒充）；`None`=未接线→ramp 跳过。
//! 门序注记：D3D 侧能力门 TEST 锚 0x6f0ec131 先于存值/rand（0x6f0ec161），
//! 连接词等价下模型把能力门放在 D3D 包装层、激活/epsilon 门在核心——
//! 与字节序一致的纯谓词前臵，无可观察差异。

use crate::devchain::{
    self, gamma_convert, GAMMA_REAPPLY_SITES, GAMMA_SECOND_OBJ_OFF, GAMMA_SECOND_OBJ_VT_OFF,
};
use crate::render::device::gl::CGxDeviceOpenGL;
use crate::render::device::CGxDevice;

// ---------------------------------------------------------------------------
// 常量面（E-0175 摘要指令流机械转录；活档锚见 render_device_e0175 测试）
// ---------------------------------------------------------------------------

/// FLT_EPSILON 门常量（2.3841858e-7；VA=[`GAMMA_EPSILON_VA`]）。
pub const GAMMA_EPSILON: f32 = 2.384_185_8e-7;
/// epsilon 门常量 VA（0x6f95a884）。
pub const GAMMA_EPSILON_VA: u32 = 0x6f95_a884;
/// RAND_MAX 除数 32767.0f VA（0x6f95d870；位型 0x46fffe00）。
pub const RAND_MAX_DIV_VA: u32 = 0x6f95_d870;
/// 千分微扰除数 1000.0f VA（0x6f95668c；位型 0x447a0000）。
pub const PERTURB_DIV_VA: u32 = 0x6f95_668c;
/// ramp 缩放 65535.0f VA（0x6f95d874；位型 0x477fff00）。
pub const RAMP_SCALE_VA: u32 = 0x6f95_d874;
/// ramp 底数除数 255.0f VA（0x6f956ab0；位型 0x437f0000）。
pub const RAMP_BASE_DIV_VA: u32 = 0x6f95_6ab0;
/// rand IAT 槽 VA（0x6f94e414）。
pub const RAND_IAT_VA: u32 = 0x6f94_e414;
/// GL 体存值器调用站点（0x6f0e77ba CALL rel32→[`devchain::GAMMA_SETTER`]）。
pub const SETTER_CALL_SITE: u32 = 0x6f0e_77ba;
/// GL 体 rand 调用站点（0x6f0e77cf CALL [IAT]）。
pub const RAND_CALL_SITE: u32 = 0x6f0e_77cf;
/// GL 体 HDC 直传站点（0x6f0e785a PUSH [EDI+0x57c]；FF B7 7C 05 00 00）。
pub const GL_HDC_PUSH_SITE: u32 = 0x6f0e_785a;
/// GL 体 SetDeviceGammaRamp 调用站点（0x6f0e7860 CALL [0x6f94e0c4]）。
pub const GL_SETGAMMARAMP_SITE: u32 = 0x6f0e_7860;
/// D3D 体能力门站点（0x6f0ec131 TEST [EDI+0x594],0x20000）。
pub const D3D_CAPS_GATE_SITE: u32 = 0x6f0e_c131;
/// D3D 体设备指针装载站点（0x6f0ec1e3 MOV EAX,[EDI+0x584]）。
pub const D3D_DEV_LOAD_SITE: u32 = 0x6f0e_c1e3;
/// D3D 体落 ramp 站点（0x6f0ec1f7 CALL [ECX+0x54]=vt+0x54 槽21 SetGammaRamp）。
pub const D3D_SETGAMMARAMP_SITE: u32 = 0x6f0e_c1f7;
/// 设备激活反查询体 VA（=`devchain::GAMMA_CAP_QUERY` 0x6f0e51f0，E-0175 E4）。
pub const DEVICE_ACTIVE_QUERY: u32 = devchain::GAMMA_CAP_QUERY;
/// 设备激活位字段偏移（this+0x9c；≠0=就绪。**写方未决沿留**）。
pub const ACTIVE_FIELD_OFF: usize = 0x9c;
/// 状态5 arg2 装载域：滑条帧 float 当前值字段偏移（+0x1f4，两站同构；
/// E-0175 E1——arg2=ftol(滑条帧+0x1f4)）。
pub const SLIDER_VALUE_FIELD_OFF: usize = 0x1f4;

/// SetDeviceGammaRamp ramp 形状（WORD×3 通道×256 级；灰度 ramp=三通道同值）。
pub type GrayRamp = [[u16; 256]; 3];
/// rand 注入边界（CRT rand 序列属运行期实现面——模型不冒充其序列）。
pub type GammaRand = Box<dyn FnMut() -> i32>;

// ---------------------------------------------------------------------------
// 纯模型（E-0175 E2 指令流转录）
// ---------------------------------------------------------------------------

/// ramp pow 指数（0x6f0e77cf..0x6f0e77f6 指令流转录）：
/// `exp = gamma_f + rand()/32767.0f/1000.0f`——一次应用取一次 rand，
/// 整 ramp 共用；微扰幅度 ∈ [0, 0.001)（rand≥0 域）；动机不作推断（原档沿留）。
pub fn perturbed_exp(gamma_f: f32, rand: i32) -> f32 {
    gamma_f + (rand as f32) / 32767.0f32 / 1000.0f32
}

/// 单级 ramp 值（0x6f0e7800..0x6f0e7851 循环体转录）：
/// `(i/255.0f)^exp ×65535.0` 截断 u16。乘法域注记：伪码 MULSS 为 f32 乘，
/// pow 返回 f64——本模型按 f64 乘（高精度转录）；整数边界翻转差异沿留
/// （i=0/255 两端不受影响）。f32→u16 转换 Rust 语义=饱和截断（exp≤0 时
/// pow 可能 inf→u16::MAX；exp≤0 仅 gamma_f≤0 域出现）。
pub fn ramp_level(i: usize, exp: f32) -> u16 {
    let base = ((i as f32) / 255.0f32) as f64;
    let value = base.powf(exp as f64) * 65535.0f64;
    value as u16
}

/// 灰度 ramp（三通道同值；E-0175 E2「同值写红/绿/蓝三通道」）。
pub fn gray_ramp(exp: f32) -> GrayRamp {
    let channel: [u16; 256] = std::array::from_fn(|i| ramp_level(i, exp));
    [channel; 3]
}

/// 设备激活反查询（FUN_6f0e51f0 字节转录 `33 C0 39 81 9C 00 00 00`）：
/// `return *(int*)(this+0x9c)==0`——返 true=未激活（门=跳过）。
/// E-0018/E-0099「最小化查询」读法勘误（E-0175 E4）。
pub fn device_active_reverse_query(active_field: i32) -> bool {
    active_field == 0
}

/// gamma 应用核心（GL 槽7 `FUN_6f0e7750` / D3D 槽7 `FUN_6f0ec0d0` 同构体；
/// 差异仅落点=注入闭包）：
/// 1. 激活门：this+0x9c==0（未激活）→跳过（E-0175 E4：GL 入口内联门；
///    D3D 经 FUN_6f0e51f0）；
/// 2. epsilon 门：|cache−gamma_f|<FLT_EPSILON 且非 force→跳过（E-0022）；
/// 3. 存值器：cache=gamma_f（基表槽7 语义 `devchain::GAMMA_SETTER`）；
/// 4. rand 微扰（一次一取）+灰度 ramp→落点闭包。
/// `rand=None`（未接线）=门/存值照走、ramp 落点跳过——模型不冒充 rand 序列。
pub fn apply_gamma_model(
    active: &mut bool,
    gamma_cache: &mut f32,
    rand: Option<&mut GammaRand>,
    mut land: impl FnMut(Box<GrayRamp>),
    gamma_f: f32,
    force: bool,
) {
    if !*active {
        return;
    }
    if (*gamma_cache - gamma_f).abs() < GAMMA_EPSILON && !force {
        return;
    }
    *gamma_cache = gamma_f;
    let Some(rand) = rand else { return };
    let exp = perturbed_exp(*gamma_cache, rand());
    land(Box::new(gray_ramp(exp)));
}

// ---------------------------------------------------------------------------
// 设备层接线
// ---------------------------------------------------------------------------

/// gamma 公开 thunk 面（`devchain::GAMMA_PUBLIC_THUNK` 0x6f0e3310 转录）：
/// `(*单例→vt+0x1c)((100−pref)/100.0f, 0)`——状态机状态5 case 唯一入口
/// （E-0106 §⑩；force=0）。偏好 gamma=30→0.7（`devchain::gamma_convert`）。
pub fn gamma_thunk_apply(dev: &mut dyn CGxDevice, pref: i32) {
    let gamma_f = gamma_convert(pref);
    dev.gamma_apply(gamma_f, false);
}

/// 重应用四点（E-0106 §⑩ `devchain::GAMMA_REAPPLY_SITES` 语义对齐）：
/// WM_SETFOCUS（三守卫后）/模式切换成功尾/8 灯装配尾/BlizPlay TAB。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GammaReapplySite {
    /// 0x6f0e7e50 主窗 wndproc case 7（`DAT_6fbc546c==0 && FUN_6f0e51f0()==0
    /// && this[0x160]==0` 三守卫后）。
    WndprocSetFocus,
    /// 0x6f0e7670 模式切换成功尾（重绑后读缓存重调槽7）。
    ModeSwitchSuccess,
    /// 0x6f0ef590 8 灯装配尾（脏队列 init+flush 后，兼 [`crate::render::device::initial_state::FlushSite::EightLights`]）。
    EightLights,
    /// 0x6f0ec940 BlizPlay 子窗 TAB：**强制 1.0f+force=1**（唯一已证 force=1 点）。
    BlizPlayTab,
}

impl GammaReapplySite {
    /// 原版 VA（与 `devchain::GAMMA_REAPPLY_SITES` 逐位对齐）。
    pub fn va(self) -> u32 {
        GAMMA_REAPPLY_SITES[self as usize]
    }
}

/// WM_SETFOCUS 三守卫谓词（E-0106 摘要 wndproc case7 摘录转录）：
/// 全局旗==0 && 设备激活（反查询==0）&& 非最小化（this[0x160]==0）。
pub fn wm_setfocus_reapply_allowed(global_flag: bool, active: bool, minimized: bool) -> bool {
    !global_flag && active && !minimized
}

impl CGxDeviceOpenGL {
    /// gamma 重应用面（重应用三点通用形状：getter→槽7）：
    /// `slot7(getter(), force)`——缓存未变+非 force 时 epsilon 门跳过
    /// （原版同构：重绑定后缓存归零/变化才落 ramp）。
    /// 三点 force 实参未见逐点取证（BlizPlay=1 已证）——参数化沿留。
    pub fn gamma_reapply(&mut self, force: bool) {
        let cached = self.gamma_cache; // devchain::GAMMA_GETTER 语义域
        self.gamma_apply(cached, force);
    }

    /// BlizPlay TAB gamma 重置（`FUN_6f0ec940` TAB 分支转录）：
    /// `slot7(1.0f, force=1)`——强制回 1.0（字段暂存恢复语义属 wndproc 面，
    /// 不在本模型冒充）。
    pub fn blizplay_tab_gamma_reset(&mut self) {
        self.gamma_apply(1.0, true);
    }
}

/// GL 落点形状引用（消费面自检用；本模块不复制其偏移语义——
/// 落点=this+0x57c（HDC 直传）+IAT SetDeviceGammaRamp，见常量面站点锚）。
pub const GL_RAMP_FIELD_OFF: usize = devchain::GAMMA_RAMP_OFF;
/// D3D 落点形状引用：设备接口字段偏移 this+0x584（=[`GAMMA_SECOND_OBJ_OFF`]）
/// × vt+0x54（=[`GAMMA_SECOND_OBJ_VT_OFF`] 槽21 SetGammaRamp）。
pub const D3D_RAMP_LANDING: (usize, u32) = (GAMMA_SECOND_OBJ_OFF, GAMMA_SECOND_OBJ_VT_OFF);
