//! 渲染设备链与双后端静态契约（E-0139 四项收口 + E-0142 五项收口）：
//! 总装/重启/释放链 × 后端选择器 × 偏好→模式最近邻匹配 × GDI/D3D9 双源
//! 模式枚举 × GL 能力四 needle × 模式缓存 × 清屏色。
//!
//! 证据：E-0139（主数据源——显示模式链/分支选择器/最近邻匹配/GL 能力分支/
//! adapter 语义四项收口；摘要 `evidence/summaries/e0139-chain-sweep.txt`
//! sha256 `793ecf47…47d61`）、E-0142（第二后端身份 CGxDeviceD3d/默认 D3D 选择器/
//! EnumAdapterModes 枚举/模式缓存重建器/清屏色五项收口；摘要
//! `evidence/summaries/e0142-backend-tail.txt` sha256 `1337ef23…a5c6`）。
//! 跨面锚：E-0039（开关表定名 [`crate::boot::CMDLINE_NAMES`]）、E-0012/E-0018/
//! E-0022（0x6f0e3210 引擎初始化序/0x6f0e7670 两轮重试）、E-0106（CGxDevice 基表
//! 45 槽/GL 表 0x6f95d960）、E-0011（动态 D3D 排除闭合）、E-0046（CLAMP_TO_EDGE
//! 0x812f 能力位真身）、E-0131（S0 全屏试探按 7980 语义维持的裁定前提）、
//! E-0137/E-0117（输入回调 0x6f153710 逐消息面归泵面窗）。
//!
//! 只做**静态契约与确定性模型**：VA/偏移/调用形状/选择器与匹配器纯函数。
//! 运行时行为（真实模式切换时序、D3D9 实跑、弱 GL 实测）不实现（两档适用
//! 范围明记「不含运行时行为」）。顶层模块循 `assetreg`（E-0157）先例，不入
//! `render` feature 门——S0/S1 的 wgpu 活壳与本文档层互不依赖。
//!
//! 勘误消费：E-0142 摘要「宽>640」的字面为伪码 `0x27f < w`（即宽≥十进制
//! 640），与 GDI 面 `宽≥0x280` 同界；按伪码字面转录为 `w > 0x27f`。

use crate::pe::PeImage;

// ---------------------------------------------------------------------------
// ① 设备链函数与全局（E-0139 事实①③ + E-0142 事实B）
// ---------------------------------------------------------------------------

/// 总装入口 `FUN_6f0e2f70`：param_1=模式索引（-1→记录指针 0=窗口化；否则
/// `DAT_6fbc542c + idx*0x18`）；写选中索引/后端种类全局并按后端分配设备
/// 单例，随后走设备虚槽 +0xc（总装体 [`FN_ASSEMBLE_BODY`]）。唯一 caller=
/// [`FN_SELECTOR_HOST`]。
pub const FN_ASSEMBLE: u32 = 0x6f0e_2f70;
/// 设备虚槽 +0xc 总装体 `FUN_6f0e74e0`（E-0022 的 0x6f95d96c 数据引用定案）。
pub const FN_ASSEMBLE_BODY: u32 = 0x6f0e_74e0;
/// 虚槽 +0xc 的槽内偏移（`vt+0xc`）。
pub const ASSEMBLE_SLOT_OFF: u32 = 0xc;
/// 重启/再总装路径 `FUN_6f0e3050`：选中索引==-1→两参形；否则五参形+失败
/// 重试循环（`FUN_6f155860` 间隔）。
pub const FN_RESTART: u32 = 0x6f0e_3050;
/// 设备释放 `FUN_6f0e3100`：虚槽 +0x10→虚槽 +8(1)→单例/有效位清零、
/// 选中索引=-1、后端种类=2（哨兵——kind 2 为「已释放」态）。
pub const FN_DEVICE_RELEASE: u32 = 0x6f0e_3100;
/// 选项屏模式重切换 `FUN_6f0e3290`（callers：COptionsMenu 槽21 0x200 处理器
/// 0x6f295c20 + 视频子页面族 0x6f296100/0x6f298630）：设备虚槽 +0x14=
/// [`FN_MODE_RETRY`]；成功→选中索引=in_ECX。
pub const FN_OPTION_RESWITCH: u32 = 0x6f0e_3290;
/// 模式列表管理 `FUN_6f0e3190`：kind≠当前后端种类→失效重建（有效位=0、
/// 选中索引=-1；kind 0→GDI 枚举、kind 1→D3D9 枚举、其他→kind 2 返 0）；
/// 列表有效→返容器头 [`GA_MODE_LIST_HEAD`]。
pub const FN_LIST_MANAGER: u32 = 0x6f0e_3190;
/// 模式重切换体 `FUN_6f0e7670`（设备虚槽 +0x14；0x6f95d974=GL 表槽 5）：
/// 存当前结构→恢复桌面→写新结构→试探 [`FN_MAIN_CHAIN`]→GL 重绑；失败回退
/// 重试，再失败 `ChangeDisplaySettingsExA(0,0,0,0,0)` + "Unable to set
/// graphics mode" 弹框并退出；成功→虚槽 +0x1c gamma 重应用。
pub const FN_MODE_RETRY: u32 = 0x6f0e_7670;
/// 主窗设备链 `FUN_6f0e7980`（devIdx+modeIdx 直查 + CDS_FULLSCREEN 试探序；
/// 三调用方=总装族/重切换体/wndproc）。**S0 全屏试探按本链语义维持**
/// （E-0139 事实③裁定）。
pub const FN_MAIN_CHAIN: u32 = 0x6f0e_7980;
/// 主窗链调用方数（总装族/重切换体/wndproc）。
pub const MAIN_CHAIN_CALLERS: usize = 3;
/// BlizPlay（片头窗）专用链 `FUN_6f0e8d40`：**与主窗链非同链**（E-0139
/// 事实③定案）；唯二调用方=启动 0x6f0e9db0（CL=1 置模式）/收尾 0x6f0e9fa0
/// （CL=0 恢复桌面）。
pub const FN_BLIZPLAY_CHAIN: u32 = 0x6f0e_8d40;
/// BlizPlay 链调用方数（启动+收尾）。
pub const BLIZPLAY_CHAIN_CALLERS: usize = 2;
/// BlizPlay 启动窗 `FUN_6f0e9db0`：ShowCursor(0)→置模式→CoInitialize→
/// RegisterClassA("BlizPlay")→CreateWindowExA（桌面基线宽高）→gamma 初始化。
pub const FN_BLIZPLAY_START: u32 = 0x6f0e_9db0;
/// BlizPlay 收尾 `FUN_6f0e9fa0`：CoUninitialize→恢复桌面→ShowCursor(1)。
pub const FN_BLIZPLAY_END: u32 = 0x6f0e_9fa0;
/// BlizPlay 消息泵 `FUN_6f0e9fc0`：GetMessageA 循环至 [`GA_BLIZPLAY_EXIT`]
/// ≠0（E-0099 退出门对合）。
pub const FN_BLIZPLAY_PUMP: u32 = 0x6f0e_9fc0;
/// 引擎初始化序 `FUN_6f0e94f0`（←`FUN_6f0e3210` 总入口，E-0022）：
/// Ordinal_506/501 域设置→启动窗→泵→收尾。
pub const FN_ENGINE_INIT_SEQ: u32 = 0x6f0e_94f0;
/// BlizPlay 24 行候选模式表 VA（**仅 BlizPlay 用**；主窗链不走此表）。
pub const BLIZPLAY_TABLE_VA: u32 = 0x6fb6_6aa0;

/// 选中模式索引全局 `DAT_6fb665c4`（-1=窗口化；释放后亦 -1）。
pub const GA_SELECTED_MODE_IDX: u32 = 0x6fb6_65c4;
/// 后端种类全局 `DAT_6fb665c8`（0=GL，1=D3D，2=已释放哨兵）。
pub const GA_BACKEND_KIND: u32 = 0x6fb6_65c8;
/// 设备单例全局 `DAT_6fbc5420`。
pub const GA_DEVICE_SINGLETON: u32 = 0x6fbc_5420;
/// 模式列表容器头 `DAT_6fbc5424`（`{cap, count, 数组指针, 粒度}`）。
pub const GA_MODE_LIST_HEAD: u32 = 0x6fbc_5424;
/// 模式列表有效位 `DAT_6fbc5428`（0=失效重建）。
pub const GA_MODE_LIST_VALID: u32 = 0x6fbc_5428;
/// 模式记录数组指针 `DAT_6fbc542c`（记录步进 [`MODE_RECORD_SIZE`]）。
pub const GA_MODE_ARRAY: u32 = 0x6fbc_542c;
/// BlizPlay 退出门全局 `DAT_6fbc547c`。
pub const GA_BLIZPLAY_EXIT: u32 = 0x6fbc_547c;
/// 输入回调留存值全局 `DAT_6fbc5434`（=装配实参 EDX；真身见 [`INPUT_CB_VA`]）。
pub const GA_INPUT_CB_KEEP: u32 = 0x6fbc_5434;

/// 0x18B 模式记录（六域 u32）：`{+0 适配器号(枚举恒 0=主适配器), +4 modeIdx,
/// +8 w, +0xc h, +0x10 bpp, +0x14 freq}`——GDI 枚举与 D3D9 枚举**同构**。
pub const MODE_RECORD_SIZE: usize = 0x18;
/// 记录域偏移：适配器号/modeIdx/宽/高/bpp/刷新率。
pub const MODE_F_ADAPTER: usize = 0x0;
pub const MODE_F_MODEIDX: usize = 0x4;
pub const MODE_F_W: usize = 0x8;
pub const MODE_F_H: usize = 0xc;
pub const MODE_F_BPP: usize = 0x10;
pub const MODE_F_FREQ: usize = 0x14;
/// 设备侧当前模式结构偏移（this+0x94，24B；[`FN_MODE_COPY_TO_DEV`] 整拷）。
pub const DEVICE_MODE_STRUCT_OFF: usize = 0x94;
/// 记录→设备当前结构整拷 `FUN_6f0e5050`（(0)=全零复位）。
pub const FN_MODE_COPY_TO_DEV: u32 = 0x6f0e_5050;
/// 设备当前结构→局部反向拷贝 `FUN_6f0e4fd0`（选项屏回退用）。
pub const FN_MODE_COPY_FROM_DEV: u32 = 0x6f0e_4fd0;

// ---------------------------------------------------------------------------
// ② 后端选择器三旗标（E-0139 事实① + E-0142 事实B；FUN_6f027e20 汇编级）
// ---------------------------------------------------------------------------

/// 注册表节名（Ordinal_423 直读域；"Gfx*" 三键挂此节）。
pub const REG_SECTION: &str = "Warcraft III";
/// 全屏旗标注册表键（值为基，默认 1；读取体 0x6f12061c）。
pub const KEY_GFX_FULLSCREEN: &str = "Gfx Fullscreen";
/// 软 TnL 键。
pub const KEY_GFX_SWTNL: &str = "Gfx SwTNL";
/// 后端键（≠0→GL）。
pub const KEY_GFX_OPENGL: &str = "Gfx OpenGL";
/// 命令行开关号（E-0039 表 [`crate::boot::CMDLINE_NAMES`] 物理序）。
pub const SW_D3D: usize = 0;
pub const SW_OPENGL: usize = 1;
pub const SW_SWTNL: usize = 2;
pub const SW_FULLSCREEN: usize = 7;
pub const SW_WINDOW: usize = 8;
/// 选择器宿主 `FUN_6f027e20`（←`FUN_6f027fb0`=GameMain 门控体，E-0039）；
/// 装配点 0x6f027f00-13：`FUN_6f0e2f70(模式索引, ESI, 0, DAT_6fb592f0)`，
/// ECX=EDI（后端种类）、EDX=输入回调。
pub const FN_SELECTOR_HOST: u32 = 0x6f02_7e20;
/// GameMain 门控体 `FUN_6f027fb0`（选择器宿主的唯一上游）。
pub const FN_GAMEMAIN_GATE: u32 = 0x6f02_7fb0;
/// 输入回调真身 `FUN_6f153710`（LRESULT 消息分发前端；逐消息深解归泵面窗）。
pub const INPUT_CB_VA: u32 = 0x6f15_3710;
/// 匹配失败路径 `FUN_6f0277c0`（adapter 偏好≠0 零匹配时走此）。
pub const FN_MATCH_FAIL_PATH: u32 = 0x6f02_77c0;

/// 后端种类（`DAT_6fb665c8` / 装配 ECX 值域）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendKind {
    /// 0 = CGxDeviceOpenGL（选配：`-opengl` 或 "Gfx OpenGL"≠0）。
    OpenGL,
    /// 1 = CGxDeviceD3d（**默认**；`-d3d` 强制回置）。
    D3d,
}

impl BackendKind {
    /// 全局/装配 ECX 的编码值。
    pub fn code(self) -> u32 {
        match self {
            BackendKind::OpenGL => 0,
            BackendKind::D3d => 1,
        }
    }
}

/// 后端选择器（E-0142 事实B 汇编序）：默认 D3D；`-opengl` 或 "Gfx OpenGL"≠0
/// →GL；`-d3d` →强制回 D3D。
pub fn backend_select(sw_opengl: bool, sw_d3d: bool, reg_gfx_opengl: u32) -> BackendKind {
    let mut kind = BackendKind::D3d;
    if sw_opengl || reg_gfx_opengl != 0 {
        kind = BackendKind::OpenGL;
    }
    if sw_d3d {
        kind = BackendKind::D3d;
    }
    kind
}

/// 全屏旗标（E-0142 事实B）：基="Gfx Fullscreen" 注册表值（默认 1）；
/// `-fullscreen`→1；`-window`→覆盖 0。
pub fn fullscreen_select(reg_gfx_fullscreen: u32, sw_fullscreen: bool, sw_window: bool) -> bool {
    if sw_window {
        return false;
    }
    if sw_fullscreen {
        return true;
    }
    reg_gfx_fullscreen != 0
}

/// 软 TnL 位（装配实参 ESI）：默认 1；`-swtnl` 或 "Gfx SwTNL"≠0→0。
pub fn swtnl_bit(sw_swtnl: bool, reg_gfx_swtnl: u32) -> u32 {
    if sw_swtnl || reg_gfx_swtnl != 0 {
        0
    } else {
        1
    }
}

// ---------------------------------------------------------------------------
// ③ 偏好→模式最近邻匹配（E-0139 事实① + E-0142 事实B/D）
// ---------------------------------------------------------------------------

/// 偏好读取入口 `FUN_6f0278e0`：`MOV EDI,EDX; MOV EBX,ECX` 贯穿转发（全屏
/// 旗标存 EDI、后端种类存 EBX），按 [`PREF_READ_ORDER`] 序读偏好后调
/// [`FN_NEAREST_MATCH`]。
pub const FN_PREF_READ_ENTRY: u32 = 0x6f02_78e0;
/// 最近邻匹配器 `FUN_6f027960`（in_EDX=全屏旗标；EDX=0→索引 -1=窗口化）。
pub const FN_NEAREST_MATCH: u32 = 0x6f02_7960;
/// 偏好读取序（物理 id 序）：reswidth(0)/resheight(1)/colordepth(2)/
/// refreshrate(4)/adapter(3)——**id 4/3 换序**是原版读取顺序（E-0139 事实①）。
pub const PREF_READ_ORDER: [u8; 5] = [0, 1, 2, 4, 3];
/// 模式缓存重建器 `FUN_6f026e90`（caller 唯一=匹配器）：TSHashTable<
/// ModeCache,HASHKEY_STRI>，键 `"%d %d %d %d"`=(w,h,bpp,adapter)；miss→追加
/// 0x1cB 缓存记录；hit→保留 |freq−75| 更小者。
pub const FN_MODE_CACHE_REBUILD: u32 = 0x6f02_6e90;
/// 模式缓存记录大小（0x1cB）。
pub const MODE_CACHE_REC_SIZE: usize = 0x1c;
/// 模式缓存键格式串（w/h/bpp/adapter 四元组）。
pub const MODE_CACHE_KEY_FMT: &str = "%d %d %d %d";
/// 模式缓存目标刷新率锚（0x4b=75）。
pub const MODE_CACHE_TARGET_FREQ: u32 = 75;

/// 匹配结果（匹配器返回的索引语义）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeChoice {
    /// 索引 -1：窗口化（EDX=0 直取，不查表）。
    Windowed,
    /// 全屏：命中记录下标。
    Fullscreen(usize),
}

/// 一条 0x18B 模式记录（六域）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModeRecord {
    pub adapter: u32,
    pub mode_idx: u32,
    pub w: u32,
    pub h: u32,
    pub bpp: u32,
    pub freq: u32,
}

/// 偏好五值（按 [`PREF_READ_ORDER`] 语义命名；id 映射见
/// `render::params::PREF_ID_*`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModePrefs {
    pub reswidth: u32,
    pub resheight: u32,
    pub colordepth: u32,
    pub refreshrate: u32,
    pub adapter: u32,
}

/// 最近邻匹配（`FUN_6f027960` 转录）：
/// - 非全屏（EDX=0）→ [`ModeChoice::Windowed`]，不查表；
/// - 硬谓词 `record.adapter == prefs.adapter` 不满足的记录零参与
///   （枚举面恒主适配器=0 → adapter≠0 偏好**零匹配**→`None`=失败路径）；
/// - 距离平方 = (w−reswidth)²+(h−resheight)²+(bpp−colordepth)²
///   ＋(freq≠0 时 (freq−refreshrate)²，freq=0 项省略)；
/// - 取最小者；并列保持先到（扫描序），换主须严格更小。
pub fn nearest_mode(
    fullscreen: bool,
    prefs: &ModePrefs,
    records: &[ModeRecord],
) -> Option<ModeChoice> {
    if !fullscreen {
        return Some(ModeChoice::Windowed);
    }
    let mut best: Option<(u64, usize)> = None;
    for (i, r) in records.iter().enumerate() {
        if r.adapter != prefs.adapter {
            continue; // 硬谓词（E-0139 事实①）
        }
        let mut dist = square(r.w, prefs.reswidth)
            + square(r.h, prefs.resheight)
            + square(r.bpp, prefs.colordepth);
        if r.freq != 0 {
            dist += square(r.freq, prefs.refreshrate);
        }
        if best.map_or(true, |(d, _)| dist < d) {
            best = Some((dist, i));
        }
    }
    best.map(|(_, i)| ModeChoice::Fullscreen(i))
}

fn square(a: u32, b: u32) -> u64 {
    let d = a as i64 - b as i64;
    (d * d) as u64
}

/// 模式缓存 hit 换主判定：新记录须 |freq−75| **严格更小**才替换。
pub fn cache_hit_keeps_new(old_freq: u32, new_freq: u32) -> bool {
    (new_freq as i64 - MODE_CACHE_TARGET_FREQ as i64).abs()
        < (old_freq as i64 - MODE_CACHE_TARGET_FREQ as i64).abs()
}

// ---------------------------------------------------------------------------
// ④ 模式枚举双源与过滤谓词（E-0139 事实③④附带 + E-0142 事实A）
// ---------------------------------------------------------------------------

/// GDI 枚举面 `FUN_6f0e7b70`（kind 0）：恒 `EnumDisplayDevicesA(NULL,0)`=
/// 主适配器（记录 adapter 域恒 0）——1.27 静态面无多适配器选择。
pub const FN_GDI_ENUM: u32 = 0x6f0e_7b70;
/// GDI 过滤谓词 `FUN_6f0e7b00`（汇编级）：`[ECX+0x68]∈{0x10,0x20}` 且
/// `[ECX+0x6c] ≥ 0x280`（JNC 无符号）；ECX=同帧 DEVMODE 缓冲。
pub const FN_GDI_FILTER: u32 = 0x6f0e_7b00;
/// DEVMODEA 字段偏移（Ghidra 本会话注释；dmSize=0x9C 自洽验证）。
pub const DM_BITSPERPEL: usize = 0x68;
pub const DM_PELSWIDTH: usize = 0x6c;
pub const DM_PELSHEIGHT: usize = 0x70;
pub const DM_DISPLAYFREQUENCY: usize = 0x78;
pub const DM_SIZE: u16 = 0x9c;
/// GDI 过滤谓词模型：bpp∈{16,32} 且宽≥0x280(640)。
pub fn gdi_mode_accepted(w: u32, bpp: u32) -> bool {
    (bpp == 0x10 || bpp == 0x20) && w >= 0x280
}

/// D3D9 枚举面 `FUN_6f0e8400`（kind 1）：拉起 D3D9→格式表逐格式逐 modeIdx
/// 调接口虚槽 +0x1c（EnumAdapterModes）→过滤→追加同构 0x18B 记录→尾释放。
pub const FN_D3D_ENUM: u32 = 0x6f0e_8400;
/// D3D9 动态装载体 `FUN_6f0ec530`：`LoadLibraryA("d3d9.dll")`→
/// `GetProcAddress("Direct3DCreate9")`→`Direct3DCreate9(0x20)`；失败→
/// [`FN_D3D_RELEASE`] 返 0。
pub const FN_D3D_LOAD: u32 = 0x6f0e_c530;
/// D3D9 释放体 `FUN_6f0ec7d0`。
pub const FN_D3D_RELEASE: u32 = 0x6f0e_c7d0;
/// D3D SDK 版本实参（0x20）。
pub const D3D_SDK_VERSION: u32 = 0x20;
/// "d3d9.dll" 串 VA（.rdata）。
pub const STR_D3D9_DLL_VA: u32 = 0x6f95_fe3c;
/// "Direct3DCreate9" 串 VA。
pub const STR_D3D_CREATE_VA: u32 = 0x6f95_fe48;
/// D3D9 格式表 VA `DAT_6f95d930`（三 u32 {0x16,0x17,0x18}；活档字节实读，
/// 尾随 "CGxD…" 与 CGxDevice 表邻接）。
pub const D3D_FORMAT_TABLE_VA: u32 = 0x6f95_d930;
/// 格式表值：D3DFMT_X8R8G8B8。
pub const D3DFMT_X8R8G8B8: u32 = 0x16;
/// 格式表值：D3DFMT_R5G6B5。
pub const D3DFMT_R5G6B5: u32 = 0x17;
/// 格式表值：D3DFMT_X1R5G5B5。
pub const D3DFMT_X1R5G5B5: u32 = 0x18;
/// IDirect3D9 接口虚槽（IUnknown 3 槽后）：RegisterSoftwareDevice/GetAdapter-
/// Count/GetAdapterIdentifier/GetAdapterModeCount/EnumAdapterModes。
pub const ID3D9_VT_REGISTER_SOFTWARE: u32 = 0xc;
pub const ID3D9_VT_GET_ADAPTER_COUNT: u32 = 0x10;
pub const ID3D9_VT_GET_ADAPTER_IDENTIFIER: u32 = 0x14;
pub const ID3D9_VT_GET_ADAPTER_MODE_COUNT: u32 = 0x18;
pub const ID3D9_VT_ENUM_ADAPTER_MODES: u32 = 0x1c;

/// D3D 过滤谓词模型（伪码 `Format∈{0x16,0x17,0x18} ∧ 0x27f < w`）。
pub fn d3d_mode_accepted(w: u32, format: u32) -> bool {
    matches!(format, 0x16..=0x18) && w > 0x27f
}

/// D3D 格式→bpp 映射（0x16→0x20(32)/0x17→0x10(16)/0x18→0xf(15)）。
pub fn d3d_format_bpp(format: u32) -> Option<u32> {
    match format {
        0x16 => Some(0x20),
        0x17 => Some(0x10),
        0x18 => Some(0xf),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// ⑤ 双后端身份（E-0142 事实A + E-0139 事实①）
// ---------------------------------------------------------------------------

/// CGxDeviceD3d 工厂 `FUN_6f0e85b0`：`Ordinal_401(0x1ef8, "CGxDeviceD3d\
/// \CGxDeviceD3d.cpp", 0x5c)`→构造器 [`FN_D3D_CTOR`]。
pub const FN_D3D_FACTORY: u32 = 0x6f0e_85b0;
/// CGxDeviceD3d 构造器 `FUN_6f0e80f0`（写 `CGxDeviceD3d::vftable`；0x1ef8/4
/// 项初始化清单在案）。
pub const FN_D3D_CTOR: u32 = 0x6f0e_80f0;
/// CGxDeviceD3d 断言文件串（分配器实参）。
pub const D3D_ASSERT_FILE: &str = "CGxDeviceD3d\\CGxDeviceD3d.cpp";
/// CGxDeviceD3d 断言行号（0x5c）。
pub const D3D_ASSERT_LINE: u32 = 0x5c;
/// CGxDeviceD3d 对象大小（0x1ef8B）。
pub const D3D_OBJ_SIZE: usize = 0x1ef8;
/// CGxDeviceOpenGL 工厂 `FUN_6f0e8900`（对照）：`Ordinal_401(0xbfc,
/// "CGxDeviceOpenGL\\CGxDeviceOpenGl.cpp", 9)`。
pub const FN_GL_FACTORY: u32 = 0x6f0e_8900;
/// CGxDeviceOpenGL 构造器 `FUN_6f0e8630`（E-0106 构造锚对合）。
pub const FN_GL_CTOR: u32 = 0x6f0e_8630;
/// CGxDeviceOpenGL 断言文件串。
pub const GL_ASSERT_FILE: &str = "CGxDeviceOpenGL\\CGxDeviceOpenGl.cpp";
/// CGxDeviceOpenGL 断言行号（9）。
pub const GL_ASSERT_LINE: u32 = 9;
/// CGxDeviceOpenGL 对象大小（0xbfcB）。
pub const GL_OBJ_SIZE: usize = 0xbfc;
/// CGxDeviceOpenGL vtable VA（E-0106 基表 45 槽）。**D3D 侧 vtable 地址未取**
/// （E-0142 未决①），不臆造。
pub const GL_VTABLE_VA: u32 = 0x6f95_d960;
/// CGxDevice 基表槽数（E-0106）。
pub const CGXDEVICE_SLOTS: usize = 45;

// ---------------------------------------------------------------------------
// ⑥ GL 能力四 needle（E-0139 事实②；GL_EXTENSIONS 分词比对 FUN_6f0ebda0）
// ---------------------------------------------------------------------------

/// 分词比对体 `FUN_6f0ebda0`：GL_EXTENSIONS 空格分词 + Ordinal_509 大小写
/// 不敏感比对。
pub const FN_EXT_PARSER: u32 = 0x6f0e_bda0;
/// needle ① `GL_EXT_compiled_vertex_array`（串 VA 0x6f95fa7c；邻接
/// "glLockArraysEXT"/"glUnlockArraysEXT"）→命中置 [`GA_GL_CVA_FLAG`]，并取
/// wglGetProcAddress 两指针；消费端 [`FN_CVA_CONSUMER`] 尾条件锁
/// （读点 0x6f0f18aa/0x6f0f1b65）；弱 GL=跳过锁，绘路其余不变。
pub const STR_NEEDLE_CVA_VA: u32 = 0x6f95_fa7c;
/// needle ② `GL_ARB_multitexture`（串 VA 0x6f95fac0；邻接 34 个
/// glMultiTexCoord*/ActiveTexture 串）→`glGetIntegerv(0x84e2)` 置
/// [`GA_GL_TEXTURE_UNITS`]＋34 ARB 指针；**缺失→纹理单元降 1**。
pub const STR_NEEDLE_MT_VA: u32 = 0x6f95_fac0;
/// needle ③ `GL_EXT_bgra`（串 VA 0x6f95fe04）→[`GA_GL_BGRA`]：**存而静态
/// 零读点**（读点唯一=写点 0x6f0ebd8b）。
pub const STR_NEEDLE_BGRA_VA: u32 = 0x6f95_fe04;
/// needle ④ `GL_EXT_texture_edge_clamp`（串 VA 0x6f95fe10）→
/// [`GA_GL_EDGE_CLAMP`]：消费端 [`FN_GL_TEX_UPLOAD`] 读点 0x6f0eb6ba——
/// E-0046「wrap CLAMP/REPEAT + 0x812f CLAMP_TO_EDGE 扩展感知」能力位真身。
pub const STR_NEEDLE_CLAMP_VA: u32 = 0x6f95_fe10;
/// CVA 命中旗标 `DAT_6fbc5df8`。
pub const GA_GL_CVA_FLAG: u32 = 0x6fbc_5df8;
/// glLockArraysEXT 指针 `DAT_6fbc5dfc`。
pub const GA_GL_LOCK_ARRAYS: u32 = 0x6fbc_5dfc;
/// glUnlockArraysEXT 指针 `DAT_6fbc5e00`。
pub const GA_GL_UNLOCK_ARRAYS: u32 = 0x6fbc_5e00;
/// 纹理单元上限 `DAT_6fbc5e04`（multitexture 缺失时=1 降级）。
pub const GA_GL_TEXTURE_UNITS: u32 = 0x6fbc_5e04;
/// 34 个 ARB 函数指针块 `DAT_6fbc5e08..0x6fbc5e8c`。
pub const GA_GL_ARB_PTRS: u32 = 0x6fbc_5e08;
/// ARB 指针块终点（含）。
pub const GA_GL_ARB_PTRS_END: u32 = 0x6fbc_5e8c;
/// GL_MAX_TEXTURE_UNITS 枚举名（glGetIntegerv 实参 0x84e2）。
pub const GL_MAX_TEXTURE_UNITS: u32 = 0x84e2;
/// GL_EXT_bgra 存值 `DAT_6fbc5e90`（存而不比）。
pub const GA_GL_BGRA: u32 = 0x6fbc_5e90;
/// GL_EXT_texture_edge_clamp 存值 `DAT_6fbc5e94`（有真实消费端）。
pub const GA_GL_EDGE_CLAMP: u32 = 0x6fbc_5e94;
/// GL_VERSION sscanf 存值 `DAT_6fbc5df4`（全库唯一引用=写点 0x6f0ebb85，
/// **存而不比**——版本号不参与分支）。
pub const GA_GL_VERSION: u32 = 0x6fbc_5df4;
/// GL_VERSION 写点（唯一引用）。
pub const GL_VERSION_WRITE_SITE: u32 = 0x6f0e_bb85;
/// CVA 消费端 `FUN_6f0f17a0`（顶点数组批绘设置尾：旗标≠0→
/// `(*lock)(0,count)`=glLockArraysEXT）。
pub const FN_CVA_CONSUMER: u32 = 0x6f0f_17a0;
/// GL 纹理上传唯一入口 `FUN_6f0eb600`（E-0046；edge_clamp 读点
/// 0x6f0eb6ba 在体内）。
pub const FN_GL_TEX_UPLOAD: u32 = 0x6f0e_b600;
/// edge_clamp 读点（`FUN_6f0eb600` 体内）。
pub const EDGE_CLAMP_READ_SITE: u32 = 0x6f0e_b6ba;

/// GL 扩展名→能力面归类（四 needle 白名单；其余扩展不参与原版分支）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlExtensionEffect {
    /// GL_EXT_compiled_vertex_array：LockArrays 指针对＋批绘尾条件锁。
    CompiledVertexArrays,
    /// GL_ARB_multitexture：纹理单元上限＋34 ARB 指针（缺失→单元降 1）。
    Multitexture,
    /// GL_EXT_bgra：存而零读（静态无消费方）。
    BgraStoredUnread,
    /// GL_EXT_texture_edge_clamp：纹理上传 wrap 分支能力位（0x812f 真身）。
    TextureEdgeClamp,
}

/// 四 needle 归类（非白名单扩展→`None`=原版不分支）。
pub fn gl_extension_effect(name: &str) -> Option<GlExtensionEffect> {
    match name {
        "GL_EXT_compiled_vertex_array" => Some(GlExtensionEffect::CompiledVertexArrays),
        "GL_ARB_multitexture" => Some(GlExtensionEffect::Multitexture),
        "GL_EXT_bgra" => Some(GlExtensionEffect::BgraStoredUnread),
        "GL_EXT_texture_edge_clamp" => Some(GlExtensionEffect::TextureEdgeClamp),
        _ => None,
    }
}

/// 总装期纹理单元上限（`FUN_6f0e74e0` 取 `this[0x2b]=min(DAT_6fbc5e04,2)`，
/// E-0018 对合）。
pub fn texture_units_capped(units: u32) -> u32 {
    units.min(2)
}

// ---------------------------------------------------------------------------
// ⑦ 清屏色传入面（E-0142 事实C；E-0131 未决③ 的证据锚）
// ---------------------------------------------------------------------------

/// 清屏色转发体 `FUN_6f0e3790`（111B）：设备虚槽 15（`vt+0x3c`）单参转发。
pub const FN_CLEAR_RELAY: u32 = 0x6f0e_3790;
/// 清屏色转发虚槽号（15）与槽内偏移（0x3c）。
pub const CLEAR_SLOT: u32 = 15;
pub const CLEAR_SLOT_OFF: u32 = 0x3c;
/// 清屏色=0xff000000（不透明黑；callers=[`FN_ASSEMBLE`]/[`FN_RESTART`] 均传
/// 此值）。
pub const CLEAR_COLOR: u32 = 0xff00_0000;

// ---------------------------------------------------------------------------
// ⑧ 活档直读 API（测试/上层交叉锚用；Game.dll 1.27 基准）
// ---------------------------------------------------------------------------

/// D3D9 格式表活档读取（`DAT_6f95d930` 三 u32）。
pub fn read_d3d_format_table(image: &PeImage<'_>) -> Option<[u32; 3]> {
    let rva = image.va_to_rva(D3D_FORMAT_TABLE_VA)?;
    Some([
        image.read_u32(rva)?,
        image.read_u32(rva + 4)?,
        image.read_u32(rva + 8)?,
    ])
}

/// .rdata 串活档读取（按登记 VA 直读 C 串）。
pub fn read_str<'a>(image: &'a PeImage<'a>, va: u32, max: usize) -> Option<&'a str> {
    let rva = image.va_to_rva(va)?;
    image.cstr(rva, max)
}

// ---------------------------------------------------------------------------
// ⑨ 渲染状态脏队列（E-0106 事实①；E-0022 未决收口+两标签作废重挂）
// ---------------------------------------------------------------------------

/// 队列域走查体 `FUN_6f0e5270`：脏队列头四域布局见下列偏移。
pub const DIRTY_QUEUE_PROBE: u32 = 0x6f0e_5270;
/// 队列头 +0x24 = 容量。
pub const DIRTY_HEAD_CAPACITY: usize = 0x24;
/// 队列头 +0x28 = 计数（LIFO 出栈游标）。
pub const DIRTY_HEAD_COUNT: usize = 0x28;
/// 队列头 +0x2c = EGxRenderState 索引数组指针。
pub const DIRTY_HEAD_ARRAY: usize = 0x2c;
/// 队列头 +0x30 = 分配粒度。
pub const DIRTY_HEAD_GRANULARITY: usize = 0x30;
/// 队列扩容 `FUN_6f0e5f30`（Ordinal_405/401/403 三段）。
pub const DIRTY_GROW: u32 = 0x6f0e_5f30;
/// 容量向上取 2 幂 `FUN_6f0e4cc0`（登记例 5→8）。
pub const DIRTY_POW2_CEIL: u32 = 0x6f0e_4cc0;
/// 元素类型 RTTI 名串 VA（`.?AW4EGxRenderState@@`）。
pub const STATE_ENUM_NAME_VA: u32 = 0x6fb7_e3e8;
/// LIFO flush 体 `FUN_6f0e54f0`：计数递减出栈 idx；脏∧A≠B→虚调槽1
/// （`FUN_6f0ea310`）→ B←A → 清脏。
pub const DIRTY_FLUSH: u32 = 0x6f0e_54f0;
/// 槽1 体 `FUN_6f0ea310` = EF 渲染状态 apply（switch 五态，见
/// [`RenderStateOp`]）——OGL 派生表槽 1 同址。
pub const STATE_APPLY: u32 = 0x6f0e_a310;
/// A 栈（目标态）偏移 this+0x52c。
pub const A_STACK_OFF: usize = 0x52c;
/// A 栈槽步长 0x14（{d0@+0,d1@+4,d2@+8,?,脏标记@+0x10}）。
pub const A_SLOT_STRIDE: usize = 0x14;
/// A 栈槽内脏标记偏移。
pub const A_DIRTY_OFF: usize = 0x10;
/// A/B 栈槽数（EGxRenderState 五态）。
pub const STATE_SLOTS: usize = 5;
/// B 栈（影子）偏移 this+0x538（步长 0xc，{d0,d1,d2}）。
pub const B_STACK_OFF: usize = 0x538;
pub const B_SLOT_STRIDE: usize = 0xc;
/// flush 点四处：GL 初始态/场景刷新包装（ead80+ac20+aa60+eb230+54f0）/
/// 8 灯装配/`FUN_6f0ef910`。
pub const DIRTY_FLUSH_SITES: [u32; 4] = [0x6f0e_a500, 0x6f0e_aa30, 0x6f0e_f590, 0x6f0e_f910];

/// GL 常量（槽1 switch 内的立即数；语义名按标准 GL 头对照）。
pub const GL_POLYGON_OFFSET_FILL: u32 = 0x8037;
pub const GL_FRONT_AND_BACK: u32 = 0x0408;
pub const GL_AMBIENT_AND_DIFFUSE: u32 = 0x1602;
pub const GL_AMBIENT: u32 = 0x1600;
pub const GL_BLEND: u32 = 0x0ba1;
/// 槽1 态 0 的 polygonOffset 实参形状：`(f×−16.0, −1.0f)`。
pub const POLY_OFFSET_SLOPE_FACTOR: f32 = -16.0;
pub const POLY_OFFSET_UNITS: f32 = -1.0;

/// 槽1 switch 五态（E-0106 事实①；idx≥5 无登记）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RenderStateOp {
    /// 0：`glPolygonOffset(f×−16.0, −1.0f)`＋`GL_POLYGON_OFFSET_FILL` 开。
    PolygonOffset,
    /// 1：`glMaterialfv(GL_FRONT_AND_BACK, GL_AMBIENT_AND_DIFFUSE, RGBA u32×1/255)`。
    MaterialAmbientDiffuse,
    /// 2：同构 `GL_AMBIENT`。
    MaterialAmbient,
    /// 3：`GL_BLEND` 开关。
    BlendToggle,
    /// 4：空转。
    Noop,
}

/// 槽1 五态映射（越界 None——五态外无登记）。
pub fn render_state_op(idx: u32) -> Option<RenderStateOp> {
    match idx {
        0 => Some(RenderStateOp::PolygonOffset),
        1 => Some(RenderStateOp::MaterialAmbientDiffuse),
        2 => Some(RenderStateOp::MaterialAmbient),
        3 => Some(RenderStateOp::BlendToggle),
        4 => Some(RenderStateOp::Noop),
        _ => None,
    }
}

/// 容量向上取 2 幂（`FUN_6f0e4cc0`；登记例仅 5→8，其余输入不设断言）。
pub fn dirty_pow2_ceil(n: u32) -> u32 {
    n.next_power_of_two()
}

/// A 栈单槽投影（d0/d1/d2 + 脏标记）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StateSlot {
    pub d0: u32,
    pub d1: u32,
    pub d2: u32,
    pub dirty: bool,
}

/// B 栈影子初始化（`~A{d0,d1,d2}` 按位取反——**首刷必触发**：任何 A 值与
/// 其按位反必不相等）。
pub fn shadow_slots(a: &[StateSlot; STATE_SLOTS]) -> [[u32; 3]; STATE_SLOTS] {
    a.map(|s| [!s.d0, !s.d1, !s.d2])
}

/// LIFO flush 模型（`FUN_6f0e54f0`）：计数递减出栈 idx；槽脏 ∧ A≠B →
/// 虚调槽1（记录派发 idx）→ B←A → 清脏（出栈即清，无论是否派发）。
/// 返回派发序（LIFO=索引递减序）。
pub fn dirty_flush_lifo(
    a: &mut [StateSlot; STATE_SLOTS],
    b: &mut [[u32; 3]; STATE_SLOTS],
) -> Vec<u32> {
    let mut dispatched = Vec::new();
    for idx in (0..STATE_SLOTS).rev() {
        let slot = a[idx];
        let differs = b[idx] != [slot.d0, slot.d1, slot.d2];
        if slot.dirty && differs {
            dispatched.push(idx as u32);
            b[idx] = [slot.d0, slot.d1, slot.d2];
        }
        a[idx].dirty = false;
    }
    dispatched
}

// ---------------------------------------------------------------------------
// ⑩ gamma 换算链收尾（E-0106 事实②；E-0056/E-0018 时间源误标收口）
// ---------------------------------------------------------------------------

/// 引擎侧状态机分派器 `FUN_6f023310`（59 项跳表）。
pub const GAMMA_STATE_MACHINE: u32 = 0x6f02_3310;
/// 跳表基 `0x6f023844`（× `byte[0x6f0238bc]` 选择子，59 项全 .text）。
pub const GAMMA_JMP_TABLE: u32 = 0x6f02_3844;
pub const GAMMA_JMP_SELECTOR: u32 = 0x6f02_38bc;
pub const GAMMA_JMP_ENTRIES: usize = 59;
/// 状态 5 case VA（唯一调 gamma thunk 处；逐字节锚
/// `b8 64 00 00 00 …`，见测试）。
pub const GAMMA_CASE5_VA: u32 = 0x6f02_34af;
/// 状态 5 内 `call 0x6f0e3310` 站点（rel32=785958）。
pub const GAMMA_CASE5_CALL_VA: u32 = 0x6f02_34e5;
/// gamma 公开 thunk `FUN_6f0e3310`：`[DAT_6fbc5420→*→+0x1c](arg,0)`=
/// 派生槽 7。
pub const GAMMA_PUBLIC_THUNK: u32 = 0x6f0e_3310;
/// 派生槽 7 体 `FUN_6f0e7750`（epsilon 门＋ramp pow＋SetDeviceGammaRamp
/// `this+0x57c`；ramp 指数实参未决）。
pub const GAMMA_APPLY_BODY: u32 = 0x6f0e_7750;
/// gamma 缓存字段 `this+0xd8`：getter `FUN_6f0e5000`=`return *(float*)
/// (this+0xd8)`；存值器 [`GAMMA_SETTER`] 同字段（基表槽 7）。
pub const GAMMA_FIELD_OFF: usize = 0xd8;
pub const GAMMA_GETTER: u32 = 0x6f0e_5000;
pub const GAMMA_SETTER: u32 = 0x6f0e_50a0;
/// SetDeviceGammaRamp 缓冲字段 `this+0x57c`（对象化复核未决沿留）。
pub const GAMMA_RAMP_OFF: usize = 0x57c;
/// 第二应用体 `FUN_6f0ec0d0`：epsilon 门＋能力位 `this+0x594&0x20000`＋
/// `FUN_6f0e51f0()==0` 门 → 经 `this+0x584` 对象虚表槽 21（vt+0x54）落
/// ramp（非 USER32 直调）。
pub const GAMMA_SECOND_BODY: u32 = 0x6f0e_c0d0;
pub const GAMMA_SECOND_OBJ_OFF: usize = 0x584;
pub const GAMMA_SECOND_OBJ_VT_OFF: u32 = 0x54;
pub const GAMMA_CAP_FIELD_OFF: usize = 0x594;
pub const GAMMA_CAP_BIT: u32 = 0x2_0000;
pub const GAMMA_CAP_QUERY: u32 = 0x6f0e_51f0;
/// 运行期重应用四点（读 `FUN_6f0e5000` 缓存→再调槽 7）：WM_SETFOCUS（主窗
/// wndproc case 7 三守卫后）/模式切换/8 灯装配/BlizPlay TAB（强制 1.0f+
/// force=1）。
pub const GAMMA_REAPPLY_SITES: [u32; 4] = [0x6f0e_7e50, 0x6f0e_7670, 0x6f0e_f590, 0x6f0e_c940];
/// 换算式常量：除数 100.0f（位型 0x42c80000）/加数 0.0f/int→double 修正表
/// `{0.0, 2^32}`。
pub const GAMMA_DIVISOR_VA: u32 = 0x6f95_17b8;
pub const GAMMA_DIVISOR_BITS: u32 = 0x42c8_0000;
pub const GAMMA_ADD_VA: u32 = 0x6f95_17bc;
pub const GAMMA_INT_DOUBLE_FIX_VA: u32 = 0x6f95_17c0;

/// gamma 换算（状态 5 case 字节定案式）：`gamma_f=(100−arg)/100.0f`
/// （偏好原值域 0..100；默认 30→0.7）。与 `prefs` 应用分发的同源公式
/// （E-0106 同一证据面）交叉，不复制其分发语义。
pub fn gamma_convert(arg: i32) -> f32 {
    (100 - arg) as f32 / 100.0f32
}

// ---------------------------------------------------------------------------
// ⑪ CGxDevice 基表锚 + OGL 派生表全量（E-0106 事实③+col-vtable 机械 dump）
// ---------------------------------------------------------------------------

/// CGxDevice 基表 VA（45 槽；表头 -4 COL）。
pub const CGX_BASE_VTABLE_VA: u32 = 0x6f95_d738;
pub const CGX_BASE_SLOTS: usize = 45;
/// 基表 COL VA（signature 0/offset 0/td [`CGX_BASE_TD_VA`]）。
pub const CGX_BASE_COL_VA: u32 = 0x6fa7_081c;
/// 基表 TD VA（+8 名串 `.?AVCGxDevice@@`）。
pub const CGX_BASE_TD_VA: u32 = 0x6fb7_e454;
pub const CGX_BASE_TD_NAME: &str = ".?AVCGxDevice@@";
/// 基表槽 3 = `FUN_6f0e4f10`（E-0018 总装前置）。
pub const CGX_BASE_SLOT3_ASSEMBLE_PRE: u32 = 0x6f0e_4f10;
/// 基表槽 7 = [`GAMMA_SETTER`]（`FUN_6f0e50a0` gamma 存值——E-0056 第三
/// xref 0x6f95d754 落位；基表存值/派生槽 7 应用分工）。
///
/// 基表槽 17 = `FUN_6f0e65a0`（帧调度，E-0018 消费槽的接口定位）。
pub const CGX_BASE_SLOT17_FRAME_SCHED: u32 = 0x6f0e_65a0;
/// 基表表尾内嵌串（槽后非 COL）。
pub const CGX_BASE_TAIL_STRING: &str = "CGxDevice\\CGxDevice.cpp";

/// CGxDeviceOpenGl 派生表 VA（45 槽全量 dump；col-vtable 摘要机械提取）。
pub const OGL_COL_VA: u32 = 0x6fa7_08f8;
pub const OGL_TD_VA: u32 = 0x6fb7_e4a0;
pub const OGL_TD_NAME: &str = ".?AVCGxDeviceOpenGl@@";
/// OGL 表尾内嵌串 VA（表尾 0x6f95da14 起）。
pub const OGL_TAIL_STRING_VA: u32 = 0x6f95_da14;

/// OGL 派生表 45 槽（槽值=VA；锚位注记见 doc 注释，逐槽语义未决①）。
///
/// 锚位（与既有常量同址交叉）：槽0=[`FN_GL_TEX_UPLOAD`]、槽1=[`STATE_APPLY`]、
/// 槽3=[`FN_ASSEMBLE_BODY`]、槽5=[`FN_MODE_RETRY`]、槽7=[`GAMMA_APPLY_BODY`]、
/// 槽15=清屏色转发落点（[`CLEAR_SLOT`]）、槽17=`0x6f0f0cc0`（帧呈现循环，
/// wglSwapLayerBuffers——与基表槽17 帧调度 [`CGX_BASE_SLOT17_FRAME_SCHED`]
/// 分工：基类调度/派生呈现）。
pub const OGL_VTABLE_SLOTS: [u32; 45] = [
    0x6f0e_b600, // 0  GL 纹理上传唯一入口（E-0112/E-0046）
    0x6f0e_a310, // 1  EF 渲染状态 apply（槽1 switch 五态）
    0x6f0e_88d0, // 2
    0x6f0e_74e0, // 3  设备总装（=FN_ASSEMBLE_BODY）
    0x6f0e_7600, // 4
    0x6f0e_7670, // 5  模式重切换体（=FN_MODE_RETRY）
    0x6f0e_7650, // 6
    0x6f0e_7750, // 7  gamma 应用（派生覆写；基表槽7=存值器）
    0x6f0e_7880, // 8
    0x6f0e_78a0, // 9
    0x6f0e_50d0, // 10
    0x6f0e_5010, // 11
    0x6f0f_0a70, // 12
    0x6f0e_7440, // 13
    0x6f0f_0a30, // 14
    0x6f0e_66f0, // 15 清屏色转发落点（虚槽 15）
    0x6f0f_0bf0, // 16
    0x6f0f_0cc0, // 17 帧呈现循环（wglSwapLayerBuffers+截图分支）
    0x6f0f_11d0, // 18
    0x6f0f_1100, // 19
    0x6f0f_11b0, // 20
    0x6f0f_12c0, // 21
    0x6f0e_70e0, // 22
    0x6f0f_1150, // 23
    0x6f0e_7050, // 24
    0x6f0e_7030, // 25
    0x6f0f_17a0, // 26
    0x6f0f_18d0, // 27
    0x6f0f_1750, // 28
    0x6f0f_1a30, // 29
    0x6f0f_1b60, // 30
    0x6f0f_1910, // 31
    0x6f0f_1a40, // 32
    0x6f0e_5690, // 33
    0x6f0e_5660, // 34
    0x6f0e_5760, // 35
    0x6f0e_5140, // 36
    0x6f0e_57e0, // 37
    0x6f0e_5840, // 38
    0x6f0e_5970, // 39
    0x6f0e_5990, // 40
    0x6f0e_5980, // 41
    0x6f0e_bab0, // 42
    0x6f0e_bb00, // 43
    0x6f0e_8970, // 44
];

/// OGL 派生表活档读取（45×u32）。
pub fn read_ogl_vtable_slots(image: &PeImage<'_>) -> Option<[u32; 45]> {
    let mut out = [0u32; 45];
    let base = image.va_to_rva(GL_VTABLE_VA)?;
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = image.read_u32(base + (i * 4) as u32)?;
    }
    Some(out)
}

/// CGxDevice 基表单槽活档读取。
pub fn read_cgx_base_slot(image: &PeImage<'_>, slot: usize) -> Option<u32> {
    let rva = image.va_to_rva(CGX_BASE_VTABLE_VA)?;
    image.read_u32(rva + (slot * 4) as u32)
}
