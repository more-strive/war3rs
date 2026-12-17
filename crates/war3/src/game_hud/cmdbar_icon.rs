//! 命令卡按钮图标装载链（E-0335 增补二（HUD-PRESENT-EV2，2026-12-14·对局
//! 台账 R343）B4k/l 消费；HUD-PRESENT-W2 纯消费写码窗 R344；零 REA job、
//! 零 War3.exe 启动/attach、零运行期探针）。
//!
//! 证据锚（`docs/evidence/e0335.md`「增补二」节 B4k/l；验收向量＝
//! `evidence/summaries/e0333n-hud-present-ev2.txt` B4k/B4l 行；模型来源＝
//! ev60-b raw 伪码＋零桥 capstone 逐站对拍）：
//! - **[`ICON_LOAD_VA`] `FUN_6f336dd0`（277B）＝双槽图标装载**（ecx=this、
//!   edx=图标路径）：
//!   - **正常槽 [`SLOT_NORMAL`]=0x15**：`FUN_6f6fe6d0(path,0,1)` GPU 加载 →
//!     败 → `FUN_6f324ad0("DefaultButton",0,1)` 皮肤键兜底重载（仍败 → 跳过
//!     该槽）；成 → `FUN_6f0a3300(0x15)` 取渲染对象 → `FUN_6f186f40(handle)`
//!     绑替换纹理槽 0x15 → `FUN_6f04f1a0()` 释放句柄。
//!   - **禁用槽 [`SLOT_DISABLED`]=0x16**：基名截取（`FUN_6f12067c` 找 `'\\'`
//!     =0x5c，败再找 `'/'`=0x2f；命中 +1 得基名，否则全路径）→
//!     `FUN_6f324ad0("CommandButtonDisabledArtPath", dir)` 取禁用前缀目录 →
//!     `Ordinal_578`/`FUN_6f1205d4(buf,0x104,"%sDIS%s",dir,base)` 拼
//!     `DISBTN*` 路径（缓冲 0x104B）→ 同上加载/兜底 → 绑槽 0x16。
//! - **键串直证（探针 B4k/l）**：`DefaultButton`@0x6f98b228、
//!   `CommandButtonDisabledArtPath`@0x6f98b238、`%sDIS%s`@0x6f98b258——三串
//!   体内直引各恰 1 站。
//!
//! 转录口径：站序与键串逐句；GPU 纹理加载原语 `FUN_6f6fe6d0`/渲染对象取用
//! `FUN_6f0a3300`/绑定 `FUN_6f186f40`/释放 `FUN_6f04f1a0`＝显式输入（设备域
//! named callee 沿留，模型只承载路径构造与槽绑定决策链）。路径拼接 = 上游
//! `Ordinal_578` snprintf 形（C 运行时域）；`%sDIS%s` 两实参序 = (dir, base)
//! （asm push 序 0x6f336e72..0x6f336e83）。验收＝`tests/battle_hud_e0333n.rs`。

/// 图标装载体 `FUN_6f336dd0`。
pub const ICON_LOAD_VA: u32 = 0x6f33_6dd0;
/// 替换纹理槽：正常 0x15／禁用 0x16。
pub const SLOT_NORMAL: u32 = 0x15;
pub const SLOT_DISABLED: u32 = 0x16;
/// 皮肤兜底键／禁用目录键／路径格式串。
pub const DEFAULT_BUTTON_KEY: &str = "DefaultButton";
pub const DISABLED_ART_PATH_KEY: &str = "CommandButtonDisabledArtPath";
pub const DISABLED_FORMAT: &str = "%sDIS%s";
/// 禁用路径缓冲字节量。
pub const DISABLED_PATH_BUF: u32 = 0x104;
/// 基名截取分隔符（先 `'\\'` 后 `'/'`；asm 0x6f336e44/0x6f336e52）。
pub const SEP_BACKSLASH: u8 = 0x5c;
pub const SEP_SLASH: u8 = 0x2f;

/// 图标装载输入（纹理域原语＝显式输入；`None`＝加载败）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct IconLoadInputs {
    /// 正常路径加载结果（`FUN_6f6fe6d0(path,0,1)` 出参）。
    pub normal_handle: Option<u32>,
    /// DefaultButton 兜底加载结果（`FUN_6f324ad0(DEFAULT_BUTTON_KEY)` 后重载）。
    pub normal_fallback_handle: Option<u32>,
    /// 禁用路径（模型预拼或调用方给）加载结果。
    pub disabled_handle: Option<u32>,
    pub disabled_fallback_handle: Option<u32>,
}

/// 单槽装载决策（`slot_load` 内层逐句）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotBind {
    /// 加载成 → `FUN_6f0a3300(slot)` → `FUN_6f186f40(handle)` 绑槽 → 释放。
    Bound(u32),
    /// 两路全败 → 跳槽（无绑定）。
    Skipped,
}

/// 单槽决策链（`FUN_6f6fe6d0` → 败兜底 `DefaultButton` → 绑定/释放；
/// `slot`＝目标替换纹理槽号，由调用方语义承载）。
pub fn slot_load(primary: Option<u32>, fallback: Option<u32>, _slot: u32) -> SlotBind {
    match primary.or(fallback) {
        Some(h) => SlotBind::Bound(h),
        None => SlotBind::Skipped,
    }
}

/// 基名截取（asm 0x6f336e44..0x6f336e64 逐句）：先找 `'\\'`，败再找 `'/'`；
/// 命中 → 基名 = 命中位 +1 起；全败 → 全路径。
pub fn base_name(path: &str) -> &str {
    if let Some(i) = path.rfind(SEP_BACKSLASH as char) {
        return &path[i + 1..];
    }
    if let Some(i) = path.rfind(SEP_SLASH as char) {
        return &path[i + 1..];
    }
    path
}

/// 禁用路径拼接（`%sDIS%s`，实参序 (dir, base)；缓冲 0x104 截断语义＝
/// C snprintf 截断——模型按 usize 无限拼，调用方按 [`DISABLED_PATH_BUF`]
/// 自裁）。
pub fn disabled_path(dir: &str, base: &str) -> String {
    format!("{dir}DIS{base}")
}

/// 双槽装载站序（[`ICON_LOAD_VA`] 逐句；`dir`＝`CommandButtonDisabledArtPath`
/// 解析出参（显式输入）。返回 (正常槽决策, 禁用槽决策, 拼接路径)）。
pub fn load_chain(path: &str, dir: &str, inputs: &IconLoadInputs) -> (SlotBind, SlotBind, String) {
    let normal = slot_load(
        inputs.normal_handle,
        inputs.normal_fallback_handle,
        SLOT_NORMAL,
    );
    let base = base_name(path);
    let dp = disabled_path(dir, base);
    let disabled = slot_load(
        inputs.disabled_handle,
        inputs.disabled_fallback_handle,
        SLOT_DISABLED,
    );
    (normal, disabled, dp)
}
