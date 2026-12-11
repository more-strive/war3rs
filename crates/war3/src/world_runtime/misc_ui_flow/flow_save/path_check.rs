//! 对局流程·路径检查器 C25（`FUN_6f1e2580`；E-0319 增补 Q8B-EV4/Q8C；2026-12-11 自 `flow_save.rs` 外移；
//! `super::save_path::` 随下沉一层改 `super::super::save_path::`）。

// ===== C25：路径检查器 FUN_6f1e2580 参旗语义（E-0319 增补 Q8B-EV4 §①）=====
// 473B/132 条 cdecl `ret 0x10`：ecx=源路径／edx=目的缓冲；栈参 p1=[ebp+8]=容量、
// p2=[ebp+0xc]=尾反斜杠旗、p3=[ebp+0x14]=规范化对象源旗、p4=[ebp+0x10]=存在性检查旗。
// 六站参元组旗语义重解读（Q8C B8 元组）随定谳落码。

/// 六站路径检查容量实参（p1=`[ebp+8]`，恒 0x104）。
pub const PATH_CHECK_CAP: u32 = 0x104;

/// 检查器本体危险串自检两道体序（EV4 §①：FUN_6f81915a edx=`0x6f9670d0` `":"` →
/// `0x6f962f38` `".."`，命中即拒）。EV4 定谳＝检查器本体自含两道——EV2 A5「危险串属
/// SaveGame 预检非检查器」并叙再勘候选（归归属窗复核；拒面行为两读法一致）。
pub const PATH_CHECK_DANGER_ORDER: [(&str, u32); 2] = [(":", 0x6f967_0d0), ("..", 0x6f962_f38)];

/// FUN_6f1e2580 参旗语义（`ret 0x10` 四栈参；寄存器对 ecx=源/edx=目的）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PathCheckFlags {
    /// p1=`[ebp+8]` 终拷容量（FUN_6f120634 cap）。
    pub capacity: u32,
    /// p2=`[ebp+0xc]` 尾反斜杠旗（≠0：strlen<0x103∧末字符≠0x5c→补 `\`）。
    pub trailing_backslash: bool,
    /// p3=`[ebp+0x14]` 规范化对象源旗（≠0 终拷源=规范化对象）。
    pub normalized_source: bool,
    /// p4=`[ebp+0x10]` 存在性检查旗（≠0：存在性双形查询，0→拒）。
    pub existence_check: bool,
}

/// 六站参元组表 `(native 名, (p2,p3,p4))`；p1 恒 [`PATH_CHECK_CAP`]。EV4 §① 六站
/// 重解读：LoadGame＝规范化对象源、无尾反斜杠、无存在性；SaveGameExists/Copy＝原始
/// 缓冲源＋存在性；Remove/Rename#1＝尾反斜杠（目录形）＋规范化＋存在性；SaveGame＝
/// 全零（存在性归后续 FUN_6f1cabf0 存档链）。
pub const PATH_CHECK_SITE_FLAGS: [(&str, [bool; 3]); 7] = [
    ("LoadGame", [false, true, false]),
    ("SaveGameExists", [false, false, true]),
    ("RemoveSaveDirectory", [true, true, true]),
    ("RenameSaveDirectory#1", [true, true, true]),
    ("RenameSaveDirectory#2", [true, false, true]),
    ("SaveGame", [false, false, false]),
    ("CopySaveGame", [false, false, true]), // ×2 站（src/dst 各一）同参
];

/// p3 终拷源选择（`&buf-0x20c`／`&buf-0x108` 两缓冲，EV4 §① 体序⑧）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathCheckDestSource {
    /// p3≠0：FUN_6f153f60(&buf-0x20c,0x104)＋FUN_6f12063a 装的规范化对象。
    NormalizedObject,
    /// p3==0：FUN_6f2a2070 规范化后的中间缓冲。
    IntermediateBuffer,
}

/// FUN_6f1e2580 决策结果（体序＝EV4 §① 十站＋EV5 §⑤⑥ C35/C36 闭合：消除 Q8B-W3
/// `ExistenceUnresolved` 占位与 `relative_base` 显式输入占位）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathCheckOutcome {
    /// null/空串拒（`mov byte ptr [edi],0`＋eax=0；0x6f1e273d 站）。
    NullOrEmpty,
    /// 危险串自检命中（两道，体序 [`PATH_CHECK_DANGER_ORDER`]；写 `dest[0]=0`＋eax=0）。
    DangerLiteral(&'static str),
    /// p4 存在性对偶查询返 0（`FUN_6f156550` 目录／`FUN_6f156850` 非目录文件经
    /// `FUN_6f156c60`→`GetFileAttributesA`；`neg/sbb/inc` 布尔→0→eax=0 拒；注意此时
    /// 跳转 `0x6f1e2740` 不清 `dest[0]`）。
    ExistenceFail {
        /// 选中的存在性查询体 VA（`0x6f156550` 或 `0x6f156850`）。
        probe_va: u32,
        /// 传入存在性查询体的 `&buf-0x20c` 路径。
        probed_path: String,
        /// p3 选出的已拷入 `dest` 的路径（`0x6f1e2740` 出口保留）。
        dest_path: String,
    },
    /// 全过 eax=1（0x6f1e2726）；终拷源＝p3 选源，携带 C36 五体规范化三段产物。
    Accepted {
        /// p3 选终拷源。
        dest_source: PathCheckDestSource,
        /// 按 `p1` 容量截断拷入 `dest` 的最终路径。
        dest_path: String,
        /// C36 规范化链三段产物（`&buf-0x518` / `&buf-0x108` / `&buf-0x20c`）。
        normalized: super::super::save_path::NormalizedSavePaths,
    },
}

/// p4 存在性查询双形选择：p2≠0→FUN_6f156550（目录存在）；p2==0→FUN_6f156850（非目录文件存在）。
/// 两体已由 Q8B-EV5 G5（C35）体级闭合，见 [`super::super::save_path::existence_dual_eval`]。
pub fn existence_probe_select(trailing_backslash: bool) -> u32 {
    if trailing_backslash {
        super::super::save_path::FN_DIR_EXISTS
    } else {
        super::super::save_path::FN_FILE_EXISTS
    }
}

/// FUN_6f1e2580 体序决策转录（EV4 §①＋EV5 §⑤⑥ C35/C36 全链闭合）：
/// ①null/空串拒（`dest[0]=0`）→②危险串自检两道（先 `":"` 后 `".."`，`dest[0]=0`）→
/// ③④⑤⑥⑦经 C36 五体纯核 [`super::super::save_path::normalize_save_path`] 联算（`Storm!#501` 拷源
/// →`FUN_6f1e77e0` bit3 补基门→`FUN_6f1c2ec0`/`[CGameState+0x30]+0x24` 地图源→`FUN_6f154050`
/// basename→`FUN_6f1fb720` 剥扩展→`CustomSaves\<stem>\<src>`→`FUN_6f2a2070` Save 三分支→
/// `p2` 尾反斜杠→`FUN_6f153f60`+`Storm!#503` 装 `&buf-0x20c`）→⑧`p3` 选终拷源并按 `p1`
/// 容量拷入 `dest`→⑨`p4≠0` 对 `&buf-0x20c` 经 C35 对偶核
/// [`super::super::save_path::existence_dual_eval`]（`FUN_6f156550`/`FUN_6f156850`→`FUN_6f156c60`→
/// `GetFileAttributesA`）实判→全过 eax=1。
pub fn path_check_walk(
    source: Option<&str>,
    flags: PathCheckFlags,
    norm_ctx: &super::super::save_path::PathNormContext<'_>,
    get_file_attributes: impl FnOnce(&str) -> u32,
) -> PathCheckOutcome {
    // ①null/空串拒（0x6f1e273d：dest[0]=0，eax=0）。
    let Some(src) = source.filter(|s| !s.is_empty()) else {
        return PathCheckOutcome::NullOrEmpty;
    };
    // ②危险串自检两道（先 ":" 后 ".."；命中即拒，dest[0]=0，eax=0）。
    for (lit, _) in PATH_CHECK_DANGER_ORDER {
        if src.contains(lit) {
            return PathCheckOutcome::DangerLiteral(lit);
        }
    }
    // ③④⑤⑥⑦：C36 路径规范化链五体联算。
    let normalized =
        super::super::save_path::normalize_save_path(src, flags.trailing_backslash, norm_ctx);
    // ⑧：p3 选终拷源（&buf-0x20c 或 &buf-0x108），按 p1 容量经 Storm!#501 拷入 dest。
    let (dest_source, chosen_src) = if flags.normalized_source {
        (
            PathCheckDestSource::NormalizedObject,
            normalized.full_20c.as_str(),
        )
    } else {
        (
            PathCheckDestSource::IntermediateBuffer,
            normalized.intermediate_108.as_str(),
        )
    };
    let dest_path = super::super::save_path::storm_copy_cap(chosen_src, flags.capacity as usize);
    // ⑨：p4≠0 存在性对偶查询（0x6f1e2707：恒传入 &buf-0x20c）。
    if flags.existence_check {
        let probe_va = existence_probe_select(flags.trailing_backslash);
        let ok = super::super::save_path::existence_dual_eval(
            flags.trailing_backslash,
            Some(normalized.full_20c.as_str()),
            get_file_attributes,
        );
        if !ok {
            return PathCheckOutcome::ExistenceFail {
                probe_va,
                probed_path: normalized.full_20c,
                dest_path,
            };
        }
    }
    PathCheckOutcome::Accepted {
        dest_source,
        dest_path,
        normalized,
    }
}

pub use super::super::save_path::{
    custom_saves_gate, dir_exists_eval, existence_dual_eval, file_exists_eval, format_save_root,
    get_file_attributes_wrap, normalize_save_path, path_basename, path_format_literals,
    storm_copy_cap, storm_pack_cap, strip_extension_inplace, FileAttributesResult,
    NormalizedSavePaths, OverrideMapPathBuffer, PathNormContext, SaveRootBranch,
    CUSTOM_SAVES_FLAG_BIT, DAT_OVERRIDE_MAP_PATH_VA, FILE_ATTRIBUTE_DIRECTORY, FN_BASENAME,
    FN_CUSTOM_SAVES_GATE, FN_DIR_EXISTS, FN_FILE_EXISTS, FN_GET_FILE_ATTRIBUTES,
    FN_OVERRIDE_MAP_PATH_GET, FN_OVERRIDE_MAP_PATH_SET, FN_PROFILE_NAME_GET, FN_SAVE_ROOT_FORMAT,
    FN_STRIP_EXTENSION_INPLACE, FN_WORK_DIR_PREFIX, IAT_GET_FILE_ATTRIBUTES_A,
    INVALID_FILE_ATTRIBUTES, NULL_PATH_ASSERT_CODE, PATH_BUF_CAP, STORM_IAT_STUBS,
};
