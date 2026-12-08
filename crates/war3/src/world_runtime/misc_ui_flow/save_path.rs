//! E-0319 增补 Q8B-EV5 §⑤⑥：存在性查询对偶（C35）与路径规范化链五体纯核（C36）
//! （2026-12-08 Q8B-W4 纯消费写码窗）。
//!
//! 证据锚：
//! - `docs/evidence/e0319.md` 增补（Q8B-EV5，R189，`6869918a`）G5/G6；
//! - `evidence/summaries/e0319q8e-ev5-static.txt`（G5/G6 段，52/52 PASS，sha256
//!   `722f9c9e2e8a06231ad667113b71470cab8021b849a5c9b8aca693ad9861b3e6`）；
//! - `evidence/summaries/e0319q8d-ev4-static.txt`（B1 段 `FUN_6f1e2580` 全体 132 条）；
//! - 查库引证：E-0316（`FUN_6f156850` 非 -1 且非纯目录位）、E-0317（`FUN_6f154050`
//!   裸文件名）、E-0320 ①（`FUN_6f2a2070` Save 三分支）。
//!
//! 机械转录说明：
//! - **C35**：`FUN_6f156550`（目录：`attr != -1 && (attr & 0x10) != 0`）与
//!   `FUN_6f156850`（非目录文件：`attr != -1 && (attr & 0x10) == 0`）32B/13 条严格对偶，
//!   共用 `FUN_6f156c60`（22B/9 条，`ecx==0`→`Storm!#465(0x57)` 返 0，非空调 IAT
//!   `0x6f94e194` `KERNEL32.dll!GetFileAttributesA`）——消除 Q8B-W3 `ExistenceUnresolved`
//!   沿留占位。
//! - **C36**：`FUN_6f1e77e0`（bit3 门，0 进 `CustomSaves`）＋`FUN_6f1c2ec0`/`FUN_6f1cb4e0`
//!   （`DAT_6fbe4240` cap `0x104` 覆盖地图路径源）＋`FUN_6f154050`（`Storm!#572` 取较右
//!   `\`/`/` 裸文件名）＋`FUN_6f1fb720`（`Storm!#506` 倒扫 `.` 止于 `\` 原地剥扩展——
//!   区别于 `world_aux::strip_extension` 的 `Storm!#570 strrchr('.')` 无 `\` 停点）＋
//!   `FUN_6f2a2070`（Save 三分支）＋11 枚 Storm IAT 桩表——消除 Q8B-W3 补基门/规范化链
//!   沿留显式输入。
//!
//! 显式未决边界：
//! - `FUN_6f153f60`（基础工作目录前缀原语，EV5 沿留维护「按需后补」）不猜测实现，经
//!   [`PathNormContext::work_dir_prefix`] 显式输入；
//! - 勘误候选 E-0219「`FUN_6f156850`=薄会话门」旧证原文不动，归归属窗复核。

// ===== C35：存在性查询对偶（G5：FUN_6f156550 / FUN_6f156850 / FUN_6f156c60）=====

/// 目录存在性查询体 `FUN_6f156550`（32B/13 条，`p2 != 0` 支：`test al, 0x10; je -> 0`）。
pub const FN_DIR_EXISTS: u32 = 0x6f15_6550;
/// 非目录文件存在性查询体 `FUN_6f156850`（32B/13 条，`p2 == 0` 支：`test al, 0x10; jne -> 0`）。
pub const FN_FILE_EXISTS: u32 = 0x6f15_6850;
/// 共同底体 `FUN_6f156c60`（22B/9 条：`ecx==0`→`Storm!#465(0x57)` 返 0，非空调
/// `GetFileAttributesA`）。
pub const FN_GET_FILE_ATTRIBUTES: u32 = 0x6f15_6c60;
/// PE IAT `0x6f94e194` = `KERNEL32.dll!GetFileAttributesA`。
pub const IAT_GET_FILE_ATTRIBUTES_A: u32 = 0x6f94_e194;
/// Win32 `INVALID_FILE_ATTRIBUTES`（`-1i32 as u32`；`cmp eax, -1; je -> 0`）。
pub const INVALID_FILE_ATTRIBUTES: u32 = 0xffff_ffff;
/// Win32 `FILE_ATTRIBUTE_DIRECTORY`（`test al, 0x10`）。
pub const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x10;
/// `FUN_6f156c60` null 指针断言码（`push 0x57; call 0x6f120622` = `Storm!#465`）。
pub const NULL_PATH_ASSERT_CODE: u32 = 0x57;

/// `FUN_6f156c60` 包装调用结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileAttributesResult {
    /// 返回属性值（null 支返 `0`，非空支透传 `GetFileAttributesA` 返回值）。
    pub attrs: u32,
    /// `ecx == 0` 时是否触发了 `Storm!#465(0x57)` 断言。
    pub asserted_null: bool,
}

/// `FUN_6f156c60`（22B/9 条）逐句转录：
/// `ecx == 0` → `Storm!#465(0x57)` 并返 `0`；非空 → 调 `KERNEL32.dll!GetFileAttributesA`。
pub fn get_file_attributes_wrap(
    path: Option<&str>,
    query_api: impl FnOnce(&str) -> u32,
) -> FileAttributesResult {
    match path {
        None => FileAttributesResult {
            attrs: 0,
            asserted_null: true,
        },
        Some(p) => FileAttributesResult {
            attrs: query_api(p),
            asserted_null: false,
        },
    }
}

/// `FUN_6f156550`（32B/13 条，目录存在性，`p2 != 0` 支）逐句转录：
/// null/空串 → `false`（不调底体）；`FUN_6f156c60 == -1` → `false`；
/// `test al, 0x10; je -> 0`（须置位目录属性）→ 其余 `true`。
pub fn dir_exists_eval(path: Option<&str>, query_api: impl FnOnce(&str) -> u32) -> bool {
    let Some(p) = path.filter(|s| !s.is_empty()) else {
        return false;
    };
    let attrs = get_file_attributes_wrap(Some(p), query_api).attrs;
    attrs != INVALID_FILE_ATTRIBUTES && (attrs & FILE_ATTRIBUTE_DIRECTORY) != 0
}

/// `FUN_6f156850`（32B/13 条，非目录文件存在性，`p2 == 0` 支）逐句转录：
/// null/空串 → `false`（不调底体）；`FUN_6f156c60 == -1` → `false`；
/// `test al, 0x10; jne -> 0`（须未置位目录属性）→ 其余 `true`。
/// 印证 E-0316 判读（与 `FUN_6f1e2580` 拒面写 `dest[0]=0` 串接：非法路径→空串→`false`）。
pub fn file_exists_eval(path: Option<&str>, query_api: impl FnOnce(&str) -> u32) -> bool {
    let Some(p) = path.filter(|s| !s.is_empty()) else {
        return false;
    };
    let attrs = get_file_attributes_wrap(Some(p), query_api).attrs;
    attrs != INVALID_FILE_ATTRIBUTES && (attrs & FILE_ATTRIBUTE_DIRECTORY) == 0
}

/// `FUN_6f1e2580` `p4 != 0` 存在性对偶分派：`p2 != 0` 走 `FUN_6f156550`（目录），
/// `p2 == 0` 走 `FUN_6f156850`（非目录文件）。
pub fn existence_dual_eval(
    trailing_backslash: bool,
    path: Option<&str>,
    query_api: impl FnOnce(&str) -> u32,
) -> bool {
    if trailing_backslash {
        dir_exists_eval(path, query_api)
    } else {
        file_exists_eval(path, query_api)
    }
}

// ===== C36：路径规范化链五体纯核（G6）＋ 11 枚 Storm IAT 桩表 =====

/// `CustomSaves` 补基门 `FUN_6f1e77e0`（27B/10 条：`[0x6fbe4238]==0→0`，否则测
/// `[[+0x30]+0x34] & 8`）。
pub const FN_CUSTOM_SAVES_GATE: u32 = 0x6f1e_77e0;
/// `[[CGameState+0x30]+0x34]` bit3（`0x08`：置位返 `true` 跳过 `CustomSaves`，清零返
/// `false` 进入 `CustomSaves` 补基支）。
pub const CUSTOM_SAVES_FLAG_BIT: u32 = 0x08;
/// 覆盖地图路径源 getter `FUN_6f1c2ec0`（17B/5 条：`DAT_6fbe4240[0]==0` `cmove` 返 0）。
pub const FN_OVERRIDE_MAP_PATH_GET: u32 = 0x6f1c_2ec0;
/// `DAT_6fbe4240` 唯一写方 `FUN_6f1cb4e0`（28B/9 条：null 清首字节，非空 `Storm!#501`
/// 拷入 cap `0x104`）。
pub const FN_OVERRIDE_MAP_PATH_SET: u32 = 0x6f1c_b4e0;
/// 覆盖地图路径全局缓冲地址 `DAT_6fbe4240`。
pub const DAT_OVERRIDE_MAP_PATH_VA: u32 = 0x6fbe_4240;
/// 覆盖地图路径与规范化缓冲容量（`0x104` = 260B，含终结 NUL）。
pub const PATH_BUF_CAP: usize = 0x104;
/// 裸文件名（basename）体 `FUN_6f154050`（72B/36 条 `ret 4`；E-0317 对合）。
pub const FN_BASENAME: u32 = 0x6f15_4050;
/// 原地剥离扩展名体 `FUN_6f1fb720`（40B/19 条；`Storm!#506` 倒扫 `.` 止于 `\`）。
pub const FN_STRIP_EXTENSION_INPLACE: u32 = 0x6f1f_b720;
/// Save 根目录三分支体 `FUN_6f2a2070`（156B/56 条 `ret 4`；E-0320 ① 对合）。
pub const FN_SAVE_ROOT_FORMAT: u32 = 0x6f2a_2070;
/// 活跃档案名读取体 `FUN_6f2154e0`（`FUN_6f2a2070` 档案支 `cap=0x104`）。
pub const FN_PROFILE_NAME_GET: u32 = 0x6f21_54e0;
/// 基础工作目录前缀原语 `FUN_6f153f60`（EV5 沿留按需后补——宿主显式输入面）。
pub const FN_WORK_DIR_PREFIX: u32 = 0x6f15_3f60;

/// 路径格式字面量直读表（EV5 G6 摘要行 821 逐字节钉）。
pub mod path_format_literals {
    /// 联机支格式串 `0x6f97b6dc`。
    pub const SAVE_MULTIPLAYER_FMT: (&str, u32) = ("Save\\Multiplayer\\%s", 0x6f97_b6dc);
    /// 活跃档案支格式串 `0x6f97b6f0`。
    pub const SAVE_PROFILE_FMT: (&str, u32) = ("Save\\%s\\%s", 0x6f97_b6f0);
    /// WorldEdit 回退支格式串 `0x6f97b6fc`。
    pub const SAVE_WORLDEDIT_FMT: (&str, u32) = ("Save\\WorldEdit\\%s", 0x6f97_b6fc);
    /// `CustomSaves` 子目录名 `0x6f9670d4`。
    pub const CUSTOM_SAVES_DIR: (&str, u32) = ("CustomSaves", 0x6f96_70d4);
    /// 三段拼装格式串 `0x6f9670e0`。
    pub const TRIPLE_JOIN_FMT: (&str, u32) = ("%s\\%s\\%s", 0x6f96_70e0);
}

/// EV5 G6 PE IAT 直解核验的 11 枚 `Storm.dll` 导入桩：`(桩 VA, IAT 槽 VA, Ordinal)`。
pub const STORM_IAT_STUBS: [(u32, u32, u32); 11] = [
    (0x6f12_05ce, 0x6f94_e5c8, 403), // SMemFree
    (0x6f12_05d4, 0x6f94_e5c4, 578), // SStrPrintf
    (0x6f12_0622, 0x6f94_e674, 465), // SErrSetLastError / assert
    (0x6f12_0628, 0x6f94_e678, 401), // SMemAlloc
    (0x6f12_0634, 0x6f94_e680, 501), // SStrCopy
    (0x6f12_063a, 0x6f94_e684, 503), // SStrPack
    (0x6f12_067c, 0x6f94_e6b0, 572), // SStrChrR
    (0x6f12_0682, 0x6f94_e6b4, 509), // SStrCmpI / SStrCmp
    (0x6f12_0688, 0x6f94_e6b8, 507), // SStrDupA
    (0x6f12_0694, 0x6f94_e6c0, 590), // SStrHash
    (0x6f12_06e2, 0x6f94_e750, 506), // SStrLen
];

/// 按 `Storm!#501`（`SStrCopy(dest, src, cap)`）语义截断拷贝：缓冲容 `cap` 字节含终结
/// NUL，最多保留 `cap - 1` 字节（按 UTF-8 字符边界安全回退）。
pub fn storm_copy_cap(src: &str, cap: usize) -> String {
    if cap <= 1 {
        return String::new();
    }
    let max_bytes = cap - 1;
    if src.len() <= max_bytes {
        return src.to_string();
    }
    let mut end = max_bytes;
    while end > 0 && !src.is_char_boundary(end) {
        end -= 1;
    }
    src[..end].to_string()
}

/// 按 `Storm!#503`（`SStrPack(dest, suffix, cap)`）语义在总容量 `cap`（含 NUL）内追加。
pub fn storm_pack_cap(base: &str, suffix: &str, cap: usize) -> String {
    let mut combined = storm_copy_cap(base, cap);
    if cap <= 1 || combined.len() >= cap - 1 {
        return combined;
    }
    let rem = (cap - 1) - combined.len();
    combined.push_str(&storm_copy_cap(suffix, rem + 1));
    combined
}

/// `FUN_6f1e77e0`（27B/10 条）逐句转录：
/// `CGameState == null` → `false`；否则 `([[CGameState+0x30]+0x34] & 8) != 0`
/// （`test byte [eax+0x34], 8; jbe -> 0`）。
/// 在 `FUN_6f1e2580` 中返 `false`（0）才进入 `CustomSaves` 补基支。
#[inline]
pub fn custom_saves_gate(game_state_present: bool, game_flags_34: u32) -> bool {
    game_state_present && (game_flags_34 & CUSTOM_SAVES_FLAG_BIT) != 0
}

/// 全局覆盖地图路径缓冲 `DAT_6fbe4240`（cap `0x104`）：
/// 写方 `FUN_6f1cb4e0`（null 清首字节，非空 `Storm!#501` 拷入）；
/// 读方 `FUN_6f1c2ec0`（首字节为 0 经 `cmove` 返 `None`，非空返 `Some`）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OverrideMapPathBuffer {
    buf: String,
}

impl OverrideMapPathBuffer {
    /// 新建空缓冲（`DAT_6fbe4240[0] == 0`）。
    pub fn new() -> Self {
        Self::default()
    }

    /// `FUN_6f1cb4e0(path)`：null 清首字节；非空按 `Storm!#501`（cap `0x104`）拷入。
    pub fn set(&mut self, path: Option<&str>) {
        match path {
            None => self.buf.clear(),
            Some(s) => self.buf = storm_copy_cap(s, PATH_BUF_CAP),
        }
    }

    /// `FUN_6f1c2ec0()`：首字节为 0 返 `None`，否则返缓冲内容。
    pub fn get(&self) -> Option<&str> {
        if self.buf.is_empty() {
            None
        } else {
            Some(self.buf.as_str())
        }
    }
}

/// `FUN_6f154050`（72B/36 条 `ret 4`；E-0317 对合）裸文件名提取逐句转录：
/// 先置 `*dest = 0`，分别经 `Storm!#572`（`SStrChrR`）找末 `'\\'`(`0x5c`) 与 `'/'`(`0x2f`)，
/// `cmova` 取较右指针，非空 `+1` 跳过分隔符后 `Storm!#501` 按 `cap` 拷入；无分隔符直拷原串。
pub fn path_basename(src: &str, cap: usize) -> String {
    if cap <= 1 {
        return String::new();
    }
    let last_bs = src.rfind('\\');
    let last_fs = src.rfind('/');
    let tail = match (last_bs, last_fs) {
        (Some(a), Some(b)) => &src[a.max(b) + 1..],
        (Some(a), None) => &src[a + 1..],
        (None, Some(b)) => &src[b + 1..],
        (None, None) => src,
    };
    storm_copy_cap(tail, cap)
}

/// `FUN_6f1fb720`（40B/19 条）原地剥离扩展名逐句转录：
/// `Storm!#506`（`SStrLen`）倒扫：遇 `'.'`(`0x2e`) 原地截断返回；先遇 `'\\'`(`0x5c`) 或到串头
/// 不变（**不**以 `'/'` 止步——严格按 `0x6f1fb738 cmp cl, 0x5c` 字节实现）。
pub fn strip_extension_inplace(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut i = bytes.len();
    while i > 0 {
        i -= 1;
        match bytes[i] {
            b'.' => return path[..i].to_string(),
            b'\\' => return path.to_string(),
            _ => {}
        }
    }
    path.to_string()
}

/// `FUN_6f2a2070` Save 根目录三分支命中项（E-0320 ① 字节对合）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveRootBranch {
    /// ①`FUN_6f30e910() != 0` → `Save\Multiplayer\%s`（`0x6f97b6dc`）。
    Multiplayer,
    /// ②`FUN_6f214220()->FUN_6f209810() != 0` → `FUN_6f2154e0(0x104)` → `Save\%s\%s`（`0x6f97b6f0`）。
    Profile,
    /// ③否则 → `Save\WorldEdit\%s`（`0x6f97b6fc`）。
    WorldEdit,
}

/// `FUN_6f2a2070`（156B/56 条 `ret 4`）Save 根目录三分支格式化逐句转录。
pub fn format_save_root(
    rel: &str,
    multiplayer_gate_e910: bool,
    active_profile: Option<&str>,
    cap: usize,
) -> (String, SaveRootBranch) {
    if multiplayer_gate_e910 {
        let formatted = format!("Save\\Multiplayer\\{rel}");
        return (storm_copy_cap(&formatted, cap), SaveRootBranch::Multiplayer);
    }
    if let Some(profile) = active_profile {
        let prof_capped = storm_copy_cap(profile, PATH_BUF_CAP);
        let formatted = format!("Save\\{prof_capped}\\{rel}");
        return (storm_copy_cap(&formatted, cap), SaveRootBranch::Profile);
    }
    let formatted = format!("Save\\WorldEdit\\{rel}");
    (storm_copy_cap(&formatted, cap), SaveRootBranch::WorldEdit)
}

/// `FUN_6f1e2580` 路径规范化链输入上下文（聚合 C36 五体所需全部已证状态，消除 Q8B-W3
/// `relative_base` 沿留占位；仅 `FUN_6f153f60` 基础工作目录前缀保留显式输入）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PathNormContext<'a> {
    /// `[0x6fbe4238] != 0`（`CGameState` 实例在场）。
    pub game_state_present: bool,
    /// `[[CGameState+0x30]+0x34]` 标志字（bit3=`0x8` 置位跳过 `CustomSaves`）。
    pub game_flags_34: u32,
    /// `FUN_6f1c2ec0()`（`DAT_6fbe4240` 覆盖地图路径；非空时优先于 `game_state_map_path`）。
    pub override_map_path: Option<&'a str>,
    /// `FUN_6f0516f0([CGameState+0x30]+0x24)` 地图路径串。
    pub game_state_map_path: Option<&'a str>,
    /// `FUN_6f30e910() != 0`（联机/非单机门）。
    pub multiplayer_gate_e910: bool,
    /// 活跃档案名（`FUN_6f214220()->FUN_6f209810() != 0` 时 `FUN_6f2154e0(0x104)` 产出；
    /// `None` 表示无活跃档案，落 `Save\WorldEdit\%s`）。
    pub active_profile: Option<&'a str>,
    /// `FUN_6f153f60(&buf-0x20c, 0x104)` 基础工作目录前缀（未展开原语显式输入，默认 `""`）。
    pub work_dir_prefix: &'a str,
}

/// `FUN_6f1e2580` 规范化链三段产物（对应栈帧 `&buf-0x518`、`&buf-0x108`、`&buf-0x20c`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedSavePaths {
    /// `&buf-0x518`：经 `FUN_6f1e77e0` 门后产出的相对路径（进 `CustomSaves` 时为
    /// `CustomSaves\<stem>\<src>`，否则为 `src`）。
    pub rebased_rel: String,
    /// `&buf-0x108`：经 `FUN_6f2a2070` 与 `p2` 尾反斜杠后的中间路径（`p3 == 0` 终拷源）。
    pub intermediate_108: String,
    /// `&buf-0x20c`：`FUN_6f153f60` 前缀经 `Storm!#503` 拼接 `&buf-0x108` 后的完整路径
    /// （`p3 != 0` 终拷源；`p4 != 0` 存在性对偶恒查此缓冲）。
    pub full_20c: String,
    /// `FUN_6f2a2070` 命中分支。
    pub root_branch: SaveRootBranch,
    /// 是否进入了 `FUN_6f1e77e0() == 0` 的 `CustomSaves` 补基支。
    pub entered_custom_saves: bool,
}

/// `FUN_6f1e2580` 规范化五体联算（`0x6f1e25d0..0x6f1e26e0`）：
/// ①`Storm!#501` 拷 `src` → ②`FUN_6f1e77e0==0` 进 `CustomSaves`（`FUN_6f1c2ec0` 优先于
/// `[CGameState+0x30]+0x24` → `FUN_6f154050` basename → `FUN_6f1fb720` 剥扩展 →
/// `%s\%s\%s` 拼 `CustomSaves\<stem>\<src>`）→ ③`FUN_6f2a2070` 拼 Save 根目录 →
/// ④`p2 != 0` 时 `len < 0x103 && !ends_with('\\')` 补 `\` → ⑤`FUN_6f153f60` + `Storm!#503`
/// 装入 `&buf-0x20c`。
pub fn normalize_save_path(
    src: &str,
    trailing_backslash: bool,
    ctx: &PathNormContext<'_>,
) -> NormalizedSavePaths {
    let mut rebased_rel = storm_copy_cap(src, PATH_BUF_CAP);
    let entered_custom_saves = !custom_saves_gate(ctx.game_state_present, ctx.game_flags_34);
    if entered_custom_saves {
        let map_src = ctx
            .override_map_path
            .filter(|s| !s.is_empty())
            .or(ctx.game_state_map_path)
            .unwrap_or("");
        let map_copy = storm_copy_cap(map_src, PATH_BUF_CAP);
        let base = path_basename(&map_copy, PATH_BUF_CAP);
        let stem = strip_extension_inplace(&base);
        let joined = format!("CustomSaves\\{stem}\\{src}");
        rebased_rel = storm_copy_cap(&joined, PATH_BUF_CAP);
    }

    let (mut intermediate_108, root_branch) = format_save_root(
        &rebased_rel,
        ctx.multiplayer_gate_e910,
        ctx.active_profile,
        PATH_BUF_CAP,
    );
    // 0x6f1e2680..0x6f1e26bd：p2 != 0，len < 0x103 且末字节 != 0x5c 时补 '\\'。
    if trailing_backslash
        && intermediate_108.len() < PATH_BUF_CAP - 1
        && !intermediate_108.ends_with('\\')
    {
        intermediate_108.push('\\');
    }

    let full_20c = storm_pack_cap(ctx.work_dir_prefix, &intermediate_108, PATH_BUF_CAP);

    NormalizedSavePaths {
        rebased_rel,
        intermediate_108,
        full_20c,
        root_branch,
        entered_custom_saves,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c35_existence_dual_and_attr_wrap() {
        // FUN_6f156c60 null 触发 Storm!#465(0x57) 并返 0。
        let r0 = get_file_attributes_wrap(None, |_| panic!("null 不调 GetFileAttributesA"));
        assert_eq!(r0.attrs, 0);
        assert!(r0.asserted_null);
        let r1 = get_file_attributes_wrap(Some("a"), |_| 0x20);
        assert_eq!(r1.attrs, 0x20);
        assert!(!r1.asserted_null);

        // null/空串双体均返 false 且不调 API。
        assert!(!dir_exists_eval(None, |_| panic!("null 早退")));
        assert!(!dir_exists_eval(Some(""), |_| panic!("空串早退")));
        assert!(!file_exists_eval(None, |_| panic!("null 早退")));
        assert!(!file_exists_eval(Some(""), |_| panic!("空串早退")));

        // INVALID_FILE_ATTRIBUTES (-1) 双体均返 false。
        assert!(!dir_exists_eval(Some("x"), |_| INVALID_FILE_ATTRIBUTES));
        assert!(!file_exists_eval(Some("x"), |_| INVALID_FILE_ATTRIBUTES));

        // 0x10 目录位严格对偶（含组合位 0x11=只读目录、0x20=归档文件、0=普通无位）。
        assert!(dir_exists_eval(Some("d"), |_| FILE_ATTRIBUTE_DIRECTORY));
        assert!(dir_exists_eval(Some("d"), |_| 0x11));
        assert!(!file_exists_eval(Some("d"), |_| FILE_ATTRIBUTE_DIRECTORY));
        assert!(!file_exists_eval(Some("d"), |_| 0x11));

        assert!(!dir_exists_eval(Some("f"), |_| 0x20));
        assert!(!dir_exists_eval(Some("f"), |_| 0));
        assert!(file_exists_eval(Some("f"), |_| 0x20));
        assert!(file_exists_eval(Some("f"), |_| 0));
    }

    #[test]
    fn c36_five_bodies_and_custom_saves_chain() {
        // FUN_6f1e77e0：CGameState 空或 bit3==0 返 false（进 CustomSaves）；bit3==1 返 true。
        assert!(!custom_saves_gate(false, 0x08));
        assert!(!custom_saves_gate(true, 0x00));
        assert!(!custom_saves_gate(true, 0xf7));
        assert!(custom_saves_gate(true, 0x08));

        // FUN_6f1c2ec0 / FUN_6f1cb4e0：DAT_6fbe4240 读写与 cap 0x104。
        let mut ov = OverrideMapPathBuffer::new();
        assert_eq!(ov.get(), None);
        ov.set(Some("Maps\\Custom\\MyMap.w3x"));
        assert_eq!(ov.get(), Some("Maps\\Custom\\MyMap.w3x"));
        ov.set(None);
        assert_eq!(ov.get(), None);

        // FUN_6f154050：取较右 '\\' / '/' 后裸文件名。
        assert_eq!(
            path_basename("Maps\\FrozenThrone/BootyBay.w3x", 0x104),
            "BootyBay.w3x"
        );
        assert_eq!(path_basename("a/b\\c.w3m", 0x104), "c.w3m");
        assert_eq!(path_basename("plain.w3x", 0x104), "plain.w3x");

        // FUN_6f1fb720：倒扫 '.' 止于 '\\'（不止于 '/'）。
        assert_eq!(strip_extension_inplace("BootyBay.w3x"), "BootyBay");
        assert_eq!(strip_extension_inplace("a.b.w3x"), "a.b");
        assert_eq!(strip_extension_inplace("dir.v1\\noext"), "dir.v1\\noext");
        assert_eq!(strip_extension_inplace("dir.v1/noext"), "dir");

        // FUN_6f2a2070 三分支＋CustomSaves 补基联算。
        let ctx_profile = PathNormContext {
            game_state_present: true,
            game_flags_34: 0, // bit3=0 -> 进 CustomSaves
            override_map_path: Some("Maps\\Download/Test.Map.w3x"),
            game_state_map_path: Some("Maps\\Fallback.w3m"),
            multiplayer_gate_e910: false,
            active_profile: Some("Hero"),
            work_dir_prefix: "C:\\War3\\",
        };
        let norm = normalize_save_path("slot1.w3z", false, &ctx_profile);
        assert!(norm.entered_custom_saves);
        assert_eq!(norm.rebased_rel, "CustomSaves\\Test.Map\\slot1.w3z");
        assert_eq!(norm.root_branch, SaveRootBranch::Profile);
        assert_eq!(
            norm.intermediate_108,
            "Save\\Hero\\CustomSaves\\Test.Map\\slot1.w3z"
        );
        assert_eq!(
            norm.full_20c,
            "C:\\War3\\Save\\Hero\\CustomSaves\\Test.Map\\slot1.w3z"
        );

        // bit3=1 跳过 CustomSaves；无档案落 WorldEdit；p2=true 补尾反斜杠。
        let ctx_we = PathNormContext {
            game_state_present: true,
            game_flags_34: CUSTOM_SAVES_FLAG_BIT,
            multiplayer_gate_e910: false,
            active_profile: None,
            work_dir_prefix: "",
            ..PathNormContext::default()
        };
        let norm_we = normalize_save_path("dir1", true, &ctx_we);
        assert!(!norm_we.entered_custom_saves);
        assert_eq!(norm_we.root_branch, SaveRootBranch::WorldEdit);
        assert_eq!(norm_we.intermediate_108, "Save\\WorldEdit\\dir1\\");

        // 联机门优先于档案支。
        let ctx_mp = PathNormContext {
            game_state_present: true,
            game_flags_34: CUSTOM_SAVES_FLAG_BIT,
            multiplayer_gate_e910: true,
            active_profile: Some("Ignored"),
            ..PathNormContext::default()
        };
        let norm_mp = normalize_save_path("mp.w3z", false, &ctx_mp);
        assert_eq!(norm_mp.root_branch, SaveRootBranch::Multiplayer);
        assert_eq!(norm_mp.intermediate_108, "Save\\Multiplayer\\mp.w3z");
    }
}
