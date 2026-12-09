//! 屏 22 行内容语义（E-0287 增补二 MENU-E0287-EV2 事实⑰⑱⑲ 消费；写码窗
//! MENU-E0287B-W，2026-12-09）。
//!
//! ①定位：玩家槽带逐行内容四件——名字链（懒名/AI 基名/可用宽分档+截断）、
//! 种族码→文案键跳表、队色下标式、等级源（记录行 0 成员分表 +0x32）与 Level
//! 帧显隐臂（含 Name 重锚 dx 两值）。填装编排（三趟/标题行/高度推进）在
//! [`super::loading_band_fill`]，本模块只承载单行内容纯核。
//!
//! ②证据锚：E-0287 增补二（`docs/evidence/e0287.md`）；摘要
//! `evidence/summaries/e0287ev2-band-residues.txt` §3（race 19 组码→键）、§4
//! （QB4-01..06 队色下标）、§6a/§6e（懒名/AI 支）、§7（lvl 捕获）；单源复用＝
//! `glue::lansession::lmjoin_sel_e0331::fit_text_ellipsis`（FUN_6f2a2540，
//! E-0331 Q11）、`world_runtime::misc_ui_flow::save_path::path_basename`
//! （FUN_6f154050，E-0319 增补 Q8B-EV5/E-0317 对合）、
//! `super::ready_route::convert_ready_identifier`（FUN_6f30e020）。
//!
//! ③机械转录：常量位钉与分支序逐条按体级证据——种族字节表 `0x6f2e8ad4`+跳表
//! `0x6f2e8abc`（(code&~0x40)−1∈[0,0x1f]，越域→UNKNOWN，bit6=扩展位屏蔽）；
//! 队色 `[player+0x264]`≠−1 优先否则槽号、槽≥0x10→队色数−1、否则 %队色数
//! （`FUN_6f324c90`/`0x6fbe6184`/`0x6fbe6194`）；懒名=`PLAYER` 键文案＋
//! Storm!#578(`" %d"`,槽+1) 拼接（`FUN_6f24a890`，签名勘误候选 ret 4 不影响
//! 语义）；Level 臂（`FUN_6f2e88e0`）：≠0→槽53 显+`"%d"` 文本+Name 点3←Level
//! 点5 dx=0.005（0x3b4ccccd），==0→槽52 隐+Name 点3←行点3 dx=0.025
//! （0x3cc49ba6）。
//!
//! ④未决：可用宽分档的 Level 显示支度量构成（slot6 实测+fsubr 0.181875 组合
//! 体）未逐句——0.168 常量（0x6f98637c）按档承载，度量对
//! `FUN_6f0999d0/6f0999b0` 显式输入沿留；队色 override≠−1 且槽≥0x10 组合无
//! 向量（QB4 只证 override=−1 支），按契约语序先判槽≥0x10；队色数=0 与转换
//! miss(0xff) 落 0/高位表 miss 语义（查不到=0）在档。

use std::collections::BTreeMap;

use super::ready_route::{convert_ready_identifier, PumpRecordHashRow};
use crate::glue::lansession::lmjoin_sel_e0331::fit_text_ellipsis;
use crate::world_runtime::misc_ui_flow::save_path::path_basename;

// ─────────────────────────
// l10n 键名（VA 锚：TEAM_FORMAT=0x6f979fac、COLON_REFEREES=0x6f984f08、
// COLON_OBSERVERS=0x6f979f9c、REFEREE=0x6f979ca0、OBSERVER=0x6f979ca8、
// PLAYER=事实⑲ 懒名键；生效档语料值见摘要 §0）
// ─────────────────────────

/// 标题行模板键（`Storm!#578(buf,0x40,键文案,队号+1)` 的格式源）。
pub const KEY_TEAM_FORMAT: &str = "TEAM_FORMAT";
/// 裁判趟标题键（`FUN_6f2eb0a0` 0x6f2eb3ab）。
pub const KEY_COLON_REFEREES: &str = "COLON_REFEREES";
/// 观察者趟标题键（`FUN_6f2eb0a0` 0x6f2eb46d）。
pub const KEY_COLON_OBSERVERS: &str = "COLON_OBSERVERS";
/// 裁判行名键（`FUN_6f2ddcc0` 0x6f2dddeb，出缓冲容量 0x40——括号值=容量勘误）。
pub const KEY_REFEREE: &str = "REFEREE";
/// 观察者行名键（`FUN_6f2ddcc0` 0x6f2dde01）。
pub const KEY_OBSERVER: &str = "OBSERVER";
/// 懒名键（`FUN_6f24a890`；E-0333 C3 同串）。
pub const KEY_PLAYER: &str = "PLAYER";

// ─────────────────────────
// 名字链（事实⑲）
// ─────────────────────────

/// 懒名＝`PLAYER` 键文案＋Storm!#578(`" %d"`,槽+1)（#503 拼接）。
///
/// `player_text`＝`PLAYER` 键的生效档文案（语料「玩家」）；`slot`＝会话槽号。
pub fn lazy_player_name(player_text: &str, slot: u8) -> String {
    format!("{} {}", player_text, u16::from(slot) + 1)
}

/// AI 名支：管理器在场 ∧ 脚本记录查得（0x120 步长/键==槽/标志 bit2/串非空，
/// 查找站 `FUN_6f287680`）→ 路径取基名（`FUN_6f154050` 末 `\`/`/` 后段），
/// 名字源切本地缓冲。`None`＝任一门不过（名字源保持懒名支）。
pub fn ai_display_name(script_path: Option<&str>) -> Option<String> {
    script_path.map(|p| path_basename(p, 0x104))
}

/// Name 帧可用宽两档（`FUN_6f2e8970` 分档）：Level 隐藏=`0.181875`
/// （0x6f986380=0x3e3a3d71），Level 显示=`0.168`（0x6f98637c=0x3e2c0831）。
pub const NAME_WIDTH_LEVEL_HIDDEN: f32 = f32::from_bits(0x3e3a_3d71);
pub const NAME_WIDTH_LEVEL_SHOWN: f32 = f32::from_bits(0x3e2c_0831);

pub fn name_available_width(level_hidden: bool) -> f32 {
    if level_hidden {
        NAME_WIDTH_LEVEL_HIDDEN
    } else {
        NAME_WIDTH_LEVEL_SHOWN
    }
}

/// 名字截断装配（`FUN_6f2e8970` 尾：可用宽→`FUN_6f2a2540(名,Name 帧,max_w,
/// font_h,dst,0x104)`→SetText）。单源=`fit_text_ellipsis`（E-0331 Q11）；
/// `advance`＝单码点渲染宽（原版字形宽累加环，产品显式输入接缝，见该单源
/// 头注）。
pub fn fit_name_to_frame(name: &str, max_w: f32, advance: &dyn Fn(char) -> f32) -> String {
    fit_text_ellipsis(name, max_w, 0x104, advance)
}

// ─────────────────────────
// 种族码→文案键（事实⑱）
// ─────────────────────────

/// 跳表出参→键名（`0x6f2e8abc` 六支；键 VA 0x6f97acec..0x6f97ad08/0x6f979cb4）。
pub const RACE_JUMP_KEYS: [&str; 6] = ["HUMAN", "ORC", "NIGHT_ELF", "UNDEAD", "RANDOM", "UNKNOWN"];

/// 字节表 `0x6f2e8ad4`（32 项）：下标=(code&~0x40)−1，值=跳表支号；仅
/// {0→0,1→1,3→2,7→3,0x1f→4} 非末支，余全 5（UNKNOWN）。
pub const RACE_BYTE_TABLE: [u8; 0x20] = {
    let mut t = [5u8; 0x20];
    t[0x00] = 0; // HUMAN（码 1）
    t[0x01] = 1; // ORC（码 2）
    t[0x03] = 2; // NIGHT_ELF（码 4）
    t[0x07] = 3; // UNDEAD（码 8）
    t[0x1f] = 4; // RANDOM（码 0x20）
    t
};

/// 种族码→文案键（`FUN_6f2e8a40`：`(code&~0x40)−1`∈[0,0x1f] 查字节表→跳表；
/// 越域→UNKNOWN；bit6=扩展位屏蔽，0x41→HUMAN）。
pub fn race_code_to_key(code: u32) -> &'static str {
    let idx = (code & 0xffff_ffbf).wrapping_sub(1);
    if idx > 0x1f {
        return RACE_JUMP_KEYS[5];
    }
    RACE_JUMP_KEYS[RACE_BYTE_TABLE[idx as usize] as usize]
}

// ─────────────────────────
// 队色下标（事实⑱）
// ─────────────────────────

/// 队色下标（`FUN_6f324c90`：`[player+0x264]`≠−1 优先否则槽号；槽≥0x10→
/// 队色数−1；否则 %队色数 → `&[0x6fbe6194][idx]`）。
///
/// 队色数=0 的产品守卫返回 0（原版 div 零除未向量，不建模故障面）。
pub fn team_color_index(slot: u32, color_override: i32, color_count: u32) -> u32 {
    if color_count == 0 {
        return 0;
    }
    if slot >= 0x10 {
        return color_count - 1;
    }
    let base = if color_override != -1 {
        color_override as u32
    } else {
        slot
    };
    base % color_count
}

// ─────────────────────────
// 等级源与 Level 帧（事实⑰⑱）
// ─────────────────────────

/// 记录行成员分表（`FUN_6f30c230` 查找面）：键<0x80 走 `[rec+0x2c/+0x30]`
/// 表、≥0x80 屏 0x7f 走 `[rec+0x3c/+0x40]` 表；成员 `+0x32`=等级字节。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MemberTable {
    /// 键<0x80 段（键→成员 +0x32）。
    pub low: BTreeMap<u8, u8>,
    /// 键≥0x80 段（键&0x7f→成员 +0x32）。
    pub high: BTreeMap<u8, u8>,
}

impl MemberTable {
    /// 低段表构造（§7 `make_member_row` 键<0x80 形态）。
    pub fn from_low(map: &[(u8, u8)]) -> Self {
        Self {
            low: map.iter().copied().collect(),
            high: BTreeMap::new(),
        }
    }
}

/// 成员分表查等级（`FUN_6f30c230`：查不到=0）。
pub fn level_from_row(table: &MemberTable, key: u8) -> u8 {
    if key < 0x80 {
        table.low.get(&key).copied().unwrap_or(0)
    } else {
        table.high.get(&(key & 0x7f)).copied().unwrap_or(0)
    }
}

/// 等级源全链（`FUN_6f30dec0`：标识→槽号转换〔记录行 0 哈希〕→**记录行 0**
/// 成员分表→`+0x32` 出参；查不到=0）。
pub fn level_query(member_row0: &MemberTable, hash_row0: &PumpRecordHashRow, slot: u8) -> u8 {
    level_from_row(member_row0, convert_ready_identifier(hash_row0, slot))
}

/// Level 帧显隐臂（`FUN_6f2e88e0`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LevelArm {
    /// ≠0：槽53（vt+0xd4）显＋`"%d"` 文本（`FUN_6f0aa0e0`）。
    Shown,
    /// ==0：槽52（vt+0xd0）隐。
    Hidden,
}

/// 有等级重锚 dx＝0.005（0x3b4ccccd；Name 点3←Level 点5）。
pub const LEVEL_REANCHOR_DX_WITH: f32 = f32::from_bits(0x3b4c_cccd);
/// 无等级重锚 dx＝0.025（0x3cc49ba6；Name 点3←行点3）。
pub const LEVEL_REANCHOR_DX_WITHOUT: f32 = f32::from_bits(0x3cc4_9ba6);

/// Level 臂求值（返回臂与 Name 重锚 dx；裁判/观察者行以 0 入＝隐藏臂）。
pub fn apply_level_state(level: u8) -> (LevelArm, f32) {
    if level != 0 {
        (LevelArm::Shown, LEVEL_REANCHOR_DX_WITH)
    } else {
        (LevelArm::Hidden, LEVEL_REANCHOR_DX_WITHOUT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// §3 十九组码→键（期望值逐条取自探针字面）。
    #[test]
    fn race_vectors() {
        let cases: [(u32, &str); 19] = [
            (0, "UNKNOWN"),
            (1, "HUMAN"),
            (2, "ORC"),
            (3, "UNKNOWN"),
            (4, "NIGHT_ELF"),
            (5, "UNKNOWN"),
            (6, "UNKNOWN"),
            (7, "UNKNOWN"),
            (8, "UNDEAD"),
            (9, "UNKNOWN"),
            (0x10, "UNKNOWN"),
            (0x1f, "UNKNOWN"),
            (0x20, "RANDOM"),
            (0x30, "UNKNOWN"),
            (0x41, "HUMAN"),
            (0x48, "UNDEAD"),
            (0x60, "RANDOM"),
            (0x24, "UNKNOWN"),
            (0x100, "UNKNOWN"),
        ];
        for (code, want) in cases {
            assert_eq!(race_code_to_key(code), want, "code={code:#x}");
        }
    }

    /// §4 QB4-01..06（队色数=4；期望值取自探针字面）。
    #[test]
    fn color_vectors() {
        assert_eq!(team_color_index(0, -1, 4), 0, "QB4-01");
        assert_eq!(team_color_index(5, -1, 4), 1, "QB4-02");
        assert_eq!(team_color_index(0, 2, 4), 2, "QB4-03");
        assert_eq!(team_color_index(3, 7, 4), 3, "QB4-04");
        assert_eq!(team_color_index(0x10, -1, 4), 3, "QB4-05");
        assert_eq!(team_color_index(0x11, -1, 4), 3, "QB4-06");
    }

    /// 懒名（§6a `玩家 1`）＋位钉常量＋Level 臂 dx。
    #[test]
    fn name_and_level_pins() {
        assert_eq!(lazy_player_name("玩家", 0), "玩家 1");
        assert_eq!(NAME_WIDTH_LEVEL_HIDDEN.to_bits(), 0x3e3a_3d71, "0.181875");
        assert_eq!(NAME_WIDTH_LEVEL_SHOWN.to_bits(), 0x3e2c_0831, "0.168");
        assert_eq!(name_available_width(true).to_bits(), 0x3e3a_3d71);
        assert_eq!(name_available_width(false).to_bits(), 0x3e2c_0831);
        assert_eq!(LEVEL_REANCHOR_DX_WITH.to_bits(), 0x3b4c_cccd, "0.005");
        assert_eq!(LEVEL_REANCHOR_DX_WITHOUT.to_bits(), 0x3cc4_9ba6, "0.025");
        assert_eq!(
            apply_level_state(3),
            (LevelArm::Shown, LEVEL_REANCHOR_DX_WITH)
        );
        assert_eq!(
            apply_level_state(0),
            (LevelArm::Hidden, LEVEL_REANCHOR_DX_WITHOUT)
        );
    }

    /// 等级源链（§7 S1 `lvl=[3]`：恒等转换→member[0]=3；miss=0xff→高位表
    /// miss=0）。
    #[test]
    fn level_chain() {
        let member = MemberTable::from_low(&[(0, 3), (1, 4), (2, 5)]);
        let empty_row0 = PumpRecordHashRow::uninitialized(true);
        assert_eq!(level_query(&member, &empty_row0, 0), 3);
        assert_eq!(level_query(&member, &empty_row0, 1), 4);
        assert_eq!(level_query(&member, &empty_row0, 9), 0, "查不到=0");
        let rec1 = PumpRecordHashRow::initialized(true, &[(0, 3), (1, 5), (2, 7)]);
        assert_eq!(
            level_query(&member, &rec1, 0),
            0,
            "转换(0)=3→member[3] miss"
        );
        let nosession = PumpRecordHashRow::uninitialized(false);
        assert_eq!(level_query(&member, &nosession, 0), 0, "无会话→0xff→0");
    }

    /// AI 基名支（E-0319 语义单源；路径捕获与源切换的值面对合）。
    #[test]
    fn ai_basename() {
        assert_eq!(
            ai_display_name(Some("Maps\\AI\\imple.ai")).as_deref(),
            Some("imple.ai")
        );
        assert_eq!(
            ai_display_name(Some("plain.ai")).as_deref(),
            Some("plain.ai")
        );
        assert_eq!(ai_display_name(None), None);
    }
}
