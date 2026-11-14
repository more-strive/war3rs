//! 后端/模式选择簇（BackendKind/backend_select/fullscreen/swtnl/ModeChoice/nearest_mode/缓存保留/GDI·D3D 受纳/format bpp）。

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
