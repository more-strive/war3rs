//! 设备链函数/全局锚常量带（总装/重启/释放/主链/BlizPlay 带引擎初始化序/GA_* 全局）。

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
