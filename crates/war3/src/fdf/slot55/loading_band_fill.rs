//! 屏 22 玩家槽带填装编排（E-0287 增补二 MENU-E0287-EV2 事实⑭⑰⑱ 消费＝落码
//! 合同 C-E0287B-1/2；写码窗 MENU-E0287B-W，2026-12-09）。
//!
//! ①定位：带构造体 `FUN_6f2eb0a0` 的可证全序——构造头预留（计数+0xc）、
//! TEAM_FORMAT 模板装载（旗判定之前）、分档旗、三趟（普通按活跃队伍升序分组＋
//! 每队首行前标题／裁判趟 `COLON_REFEREES`／观察者趟 `COLON_OBSERVERS`）、
//! 标题行发射体逐句（`FUN_6f2ddef0`：字高/设色/内缩/SetText/锚/`y-=h; acc+=h`
//! 无扣减）、逐行内容装配（等级/名字链/种族/队色）与行高推进（`h-0.001875`）、
//! 容器高 setter（`FUN_6f0bd7c0` 直写 +0x5c）。行帧创建/四站绑定/锚力学沿用
//! [`super::loading_band::LoadingBand::append_row`]。
//!
//! ②证据锚：E-0287 增补二（`docs/evidence/e0287.md` 事实⑭⑰⑱）；摘要
//! `evidence/summaries/e0287ev2-band-residues.txt` §5（标题发射体 y/acc/内缩/
//! 旗位）、§7（S1–S8 七场景行序/标题序/键流/fmt 流/等级位/高亮/累计高）；
//! 增补 E（2026-12-12 MENU-EV20，R199）＝本体的四通道普查定谳（事实㉑：
//! E8 恰 1 站＝CLoading ctor 近战路门臂 [`super::loading_targets::BAND_CTOR`]
//! 唯一生产站 0x6f2bd92b——产品接线＝`glue::loadingpump::
//! attach_band_filled_gated` R200）＋装载屏槽带行初值显示面链（③链：读
//! CGameState 槽表 [`super::loading_targets::GS_SLOT_GETTER`]＝`[GS+0x58+i*4]`
//! ，槽记录域 +0x268∈{0,1}/+0x270/+0x278/+0x25c/+0x264 在档＝[`SlotRecord`]
//! 字段注记源，行发射 `FUN_6f2ddcc0` 逐句已转录）；摘要
//! `evidence/summaries/menu-ev20-slotband-census.txt`（9/9 PASS）；
//! 单源复用＝[`crate::fdf::layout::extent`]（slot7 scale×factor，FUN_6f0bcdf0，
//! E-0140②）、[`crate::fdf::layout::text_extent_e0315`]（CTextFrame 自适应高，
//! E-0315①③）、[`super::loading_row_content`] 全族、[`super::loading_band`] 带侧。
//!
//! ③机械转录：旗=（state==1 对局人数≠活跃队伍数）∨（观察者数>1）〔事实⑰〕；
//! TEAM_FORMAT 模板装载在旗判定之前（§7.S1 keys[0]＝TEAM_FORMAT，旗=0 亦装载
//! 而无标题）；标题行=每趟一次性（旗=1 才发射；普通趟「每队首行前」
//! `Storm!#578(模板文案, 队号+1)`——模板已装载不重查键〔§7.S5 keys 单出〕；
//! 裁判/观察者趟标题键文案直出）；懒名链先行（PLAYER 键＋`" %d"`(槽+1)），
//! AI 支随后切名字源〔§7.S7 keys 仍含 PLAYER；事实⑲〕；裁判/观察者行不查
//! 等级（调用只压 3 参，Level 走隐藏臂）；种族键单列
//! [`FilledRow::race_key`]（§7 keys 捕获=探针 6f2e8a40 捕获钩旁路查串站的
//! 钩面对合口径）；行高推进 `y-=h-0.001875; acc+=h-0.001875`（真体 SSE）、
//! 标题行无扣减；容器高=`FUN_6f0bd7c0([容器+0xb4 布局域], 累计高)`（+0x5c 直写
//! ＋失效入环）。
//!
//! ④未决：flag=0 且存在裁判/观察者时裁判/观察者趟是否出行的场景无向量（§7
//! 场景全 flag=1）——按趟分类独立于旗承载并登记；就绪向量 0x100 量子不建模
//! （Rust Vec 承载）；标题行字高真机渲染值归 harness（语料 0.013 在档）。

use crate::fdf::cframe::targets::TEXTFRAME_CTOR_VT;
use crate::fdf::cframe::{targets as cftargets, DefNode, FrameArena};
use crate::fdf::layout::{extent, text_extent_e0315};

use super::loading_band::{
    binding_station_def, BandEvent, BandPass, LoadingBand, PlayerRecord, ROW_SPACING,
};
use super::loading_row_content::{
    ai_display_name, apply_level_state, fit_name_to_frame, lazy_player_name, level_query,
    name_available_width, race_code_to_key, team_color_index, LevelArm, MemberTable,
    KEY_COLON_OBSERVERS, KEY_COLON_REFEREES, KEY_OBSERVER, KEY_PLAYER, KEY_REFEREE,
    KEY_TEAM_FORMAT,
};
use super::ready_route::PumpRecordHashRow;

/// `LoadingPlayerSlot` 根声明高（生效档 `Loading.fdf`，增补二事实⑭ 复钉）。
pub const LOADING_PLAYER_SLOT_HEIGHT: f32 = 0.032;
/// 标题行字高源＝`[FontHeights] LoadingTeamHeader`（生效档语料值；真机渲染值
/// 归 harness——EV2 沿留⑥）。
pub const LOADING_TEAM_HEADER_HEIGHT: f32 = 0.013;
/// 行间距扣减常量（`0x6f986360`＝0x001875）。
pub const ROW_GAP: f32 = ROW_SPACING;
/// 容器高 setter 锚（`FUN_6f0bd7c0`＝+0x5c 直写+失效入环；带尾接收者=容器帧
/// +0xb4 布局域，0x6f2eb4bd-4dd）。
pub const CONTAINER_HEIGHT_SETTER: u32 = 0x6f0b_d7c0;

/// 标题行样式钉值（`FUN_6f2ddef0` 真体写站，摘要 §5.insets/§5.flags）：
/// ARGB=ff000000、内缩 {+0.001,−0.001}＝0x3a83126f/0xba83126f
/// （`FUN_6f0a9390`）、文本旗位 0xC（`FUN_6f0a93e0(8)`‖旗位 4）。
pub const TITLE_TEXT_ARGB: u32 = 0xff00_0000;
pub const TITLE_INSET_POSITIVE: u32 = 0x3a83_126f;
pub const TITLE_INSET_NEGATIVE: u32 = 0xba83_126f;
pub const TITLE_FLAG_BITS: u32 = 0xC;
/// 标题行字体基键（`FUN_6f02a2f0` ECX 基键 `[0x6fb68fb8]`）与字高键 VA。
pub const FONT_HEIGHTS_BASE_KEY: &str = "FontHeights";
pub const LOADING_TEAM_HEADER_KEY_VA: u32 = 0x6f98_4f18;
/// 标题设色基键（`FUN_6f324ad0` ECX=MasterFont）。
pub const TITLE_COLOR_BASE_KEY: &str = "MasterFont";

// ─────────────────────────
// 输入面（宿主会话侧显式输入）
// ─────────────────────────

/// 槽记录输入（`FUN_6f2eb0a0` 清点/分档读域；对应原版 `[host+0x58+i*4]` 槽
/// 记录）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotRecord {
    /// `+0x30` 玩家 id（＝行粗键＝就绪流元素）。
    pub player_id: u8,
    /// `+0x270` 槽状态（==1 计对局人数；E-0245 §5/§D 原值域）。
    pub state: u32,
    /// `+0x268==1`：建时即就绪高亮。
    pub ready_at_build: bool,
    /// `+0x278` 队伍号（GetPlayerTeam，E-0327 A5.2）。
    pub team: u32,
    /// 观察者格（`FUN_6f039860(rec+0xf0)`≠0＝PLAYER_STATE 观察者格）。
    pub observer: bool,
    /// 裁判旗（`FUN_6f249330`＝`[player+0x2a8]` 纯读）。
    pub referee: bool,
    /// `+0x25c` 种族码（填装时按 `&~0x40` 屏蔽后传键表——S6a 捕获位型）。
    pub race_code: u32,
    /// `+0x264` 队色覆盖（−1＝无覆盖）。
    pub color_override: i32,
    /// AI 脚本档路径（`FUN_6f287680` 按槽查得的记录路径；`None`＝查无）。
    pub ai_script_path: Option<String>,
}

impl SlotRecord {
    pub fn new(player_id: u8) -> Self {
        Self {
            player_id,
            state: 1,
            ready_at_build: false,
            team: 0,
            observer: false,
            referee: false,
            race_code: 1,
            color_override: -1,
            ai_script_path: None,
        }
    }

    pub fn state(mut self, state: u32) -> Self {
        self.state = state;
        self
    }

    pub fn ready_at_build(mut self, ready: bool) -> Self {
        self.ready_at_build = ready;
        self
    }

    pub fn team(mut self, team: u32) -> Self {
        self.team = team;
        self
    }

    pub fn observer(mut self, observer: bool) -> Self {
        self.observer = observer;
        self
    }

    pub fn referee(mut self, referee: bool) -> Self {
        self.referee = referee;
        self
    }

    pub fn race(mut self, race: u32) -> Self {
        self.race_code = race;
        self
    }

    pub fn color_override(mut self, color: i32) -> Self {
        self.color_override = color;
        self
    }

    pub fn ai_path(mut self, path: &str) -> Self {
        self.ai_script_path = Some(path.to_string());
        self
    }
}

/// 活跃队伍表（`[host+0x9c]` 容量／`[host+0xa0]+i*0x10` 表项 +4≠0＝在场）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamTable {
    pub capacity: u32,
    /// 12 槽在场位（表项 +4≠0）。
    pub present: [bool; 12],
}

impl TeamTable {
    /// 前 `n` 队在场形（§7 `reset_state` 同构）。
    pub fn first_n(capacity: u32, present_count: usize) -> Self {
        let mut present = [false; 12];
        for (i, p) in present.iter_mut().enumerate() {
            *p = i < present_count;
        }
        Self { capacity, present }
    }

    pub fn is_present(&self, team: u32) -> bool {
        (team as usize) < 12 && self.present[team as usize]
    }
}

/// 会话槽表（`[host+0x58+i*4]`；`None`＝空槽）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotTable {
    pub slots: [Option<SlotRecord>; 12],
}

impl SlotTable {
    pub fn empty() -> Self {
        Self {
            slots: Default::default(),
        }
    }

    pub fn set(&mut self, slot: usize, record: SlotRecord) {
        assert!(slot < 12, "槽号 0..12（+0x58 槽表容量）");
        self.slots[slot] = Some(record);
    }

    pub fn get(&self, slot: usize) -> Option<&SlotRecord> {
        self.slots.get(slot).and_then(|s| s.as_ref())
    }

    /// 活跃迭代（槽号升序）。
    fn iter_active(&self) -> impl Iterator<Item = &SlotRecord> {
        self.slots.iter().filter_map(|s| s.as_ref())
    }
}

/// 分档旗输入外层（`FUN_6f2eb0a0` 清点面）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BandLobby {
    pub teams: TeamTable,
    pub slots: SlotTable,
    /// 记录行 0 成员分表（等级源；事实⑰ `FUN_6f30dec0`）。
    pub member_row0: MemberTable,
    /// 记录行 0 泵记录哈希（等级链转换输入；§7 未初始化行=恒等）。
    pub hash_row0: PumpRecordHashRow,
    /// AI 管理器会话态门（`FUN_6f2877b0`≠0）。
    pub ai_manager_present: bool,
}

/// 布局参数（高度度量域——桩参数化高度为推进算术的输入，非期望值来源，
/// 摘要承接注记同口径）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BandFillParams {
    /// 行帧布局 scale（`+0x60`）。
    pub row_scale: f32,
    /// 行帧高因子（`+0x5c`；`LoadingPlayerSlot` 根 Height 0.032）。
    pub row_height_factor: f32,
    /// 标题帧布局 scale（`+0x60`）。
    pub title_scale: f32,
    /// 标题字高（`[FontHeights] LoadingTeamHeader` 语料 0.013；CTextFrame
    /// 自适应高的文本测量值——E-0315③）。
    pub title_font_height: f32,
}

impl Default for BandFillParams {
    fn default() -> Self {
        Self {
            row_scale: 1.0,
            row_height_factor: LOADING_PLAYER_SLOT_HEIGHT,
            title_scale: 1.0,
            title_font_height: LOADING_TEAM_HEADER_HEIGHT,
        }
    }
}

impl BandFillParams {
    /// 行高＝布局次表 slot7（`FUN_6f0bcdf0`＝scale(+0x60)×高因子(+0x5c)）。
    pub fn row_height(&self) -> f32 {
        extent(self.row_scale, self.row_height_factor)
    }

    /// 标题高＝CTextFrame slot7 自适应（`FUN_6f0a9770`；代码建帧无声明高→
    /// 文本测量值，空/零→1e-7 兜底＝E-0315①③）。
    pub fn title_height(&self) -> f32 {
        text_extent_e0315(self.title_scale, None, Some(self.title_font_height))
    }
}

// ─────────────────────────
// 产出面
// ─────────────────────────

/// 标题行出处（事实⑰ 三趟标题键族）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitleSource {
    /// 普通趟每队首行前（`TEAM_FORMAT` 格式化队号+1）。
    TeamFormat { team: u32 },
    /// 裁判趟一次性标题。
    ColonReferees,
    /// 观察者趟一次性标题。
    ColonObservers,
}

/// 标题行（`FUN_6f2ddef0` 发射体产出；`CaptionFrame`＝0x240 CTextFrame）。
#[derive(Debug, Clone, PartialEq)]
pub struct TitleRow {
    pub source: TitleSource,
    /// l10n 键（TEAM_FORMAT／COLON_REFEREES／COLON_OBSERVERS）。
    pub key: &'static str,
    /// SetText 文本（TEAM_FORMAT 支=格式化后）。
    pub text: String,
    /// 锚 y 实参（推进前值；`FUN_6f0bd8a0(0,容器+0xb4,0,0,y,1)`）。
    pub y_before: f32,
    /// `y-=h` 后值。
    pub y_after: f32,
    /// 本次高（slot7 自适应；无 0.001875 扣减）。
    pub height: f32,
}

/// 行名字出处（事实⑲ 名字链；懒名链先行、AI 支切源）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameSource {
    /// 懒名（`PLAYER`＋`" %d"`(槽+1)）。
    Lazy { slot: u8 },
    /// AI 基名（懒名链先行已查 PLAYER，管理器∧脚本记录→`FUN_6f154050` 切源）。
    AiBasename { path: String },
}

/// 一行填装产出（内容语义；帧/绑定面在 [`super::loading_band::LoadingSlotRow`]）。
#[derive(Debug, Clone, PartialEq)]
pub struct FilledRow {
    pub player_id: u8,
    pub pass: BandPass,
    /// 种族键（`&~0x40` 屏蔽后查表；裁判/观察者行=`None`——不走种族键表）。
    pub race_key: Option<&'static str>,
    /// 种族屏蔽码（`FUN_6f2ddcc0` 传 `FUN_6f2e8a40` 的实参＝`+0x25c`&~0x40；
    /// §6a/§7 race 捕获位型；裁判/观察者行=`None`）。
    pub race_code_masked: Option<u32>,
    /// 种族键文案／裁判·观察者行行名键文案（Race 帧文本站 `FUN_6f2e8b00`）。
    pub race_text: Option<String>,
    /// 队色下标（`None`＝裁判/观察者行不走队色）。
    pub color_index: Option<u32>,
    /// 等级（记录行 0 成员分表 `+0x32`；裁判/观察者行=0——不查）。
    pub level: u8,
    pub level_arm: LevelArm,
    /// Name 重锚 dx（`FUN_6f2e88e0` 尾两值）。
    pub reanchor_dx: f32,
    /// Name 帧文本（懒名/AI 基名→可用宽截断后）。
    pub name: String,
    pub name_source: NameSource,
    /// 行 l10n 键流（对合 §7 keys 捕获；种族键单列 `race_key`——钩面口径见
    /// 模块头③）。
    pub key_flow: Vec<&'static str>,
    /// Storm!#578 应用记录（模板文本, 实参）——懒名支 `" %d"`(槽+1)。
    pub fmt: Vec<(String, u32)>,
    /// 锚 y 实参（推进前值）。
    pub y_before: f32,
    pub y_after: f32,
    pub height: f32,
}

/// 填装总产出。
#[derive(Debug, Clone, PartialEq)]
pub struct FillReport {
    /// 分档旗（事实⑰）。
    pub flag: bool,
    pub titles: Vec<TitleRow>,
    pub rows: Vec<FilledRow>,
    /// 场景级 l10n 键流（TEAM_FORMAT 装载在旗判定之前＋标题键＋行键流）。
    pub keys_flow: Vec<&'static str>,
    /// 场景级 Storm!#578 流（模板文本, 实参；标题=模板×队号+1、行=懒名支）。
    pub fmt_flow: Vec<(String, u32)>,
    /// 累计高（标题行 h 无扣减＋行 h−0.001875）。
    pub height_acc: f32,
    /// 容器高 setter 实参（`FUN_6f0bd7c0`＝height_acc 同值）。
    pub container_height: f32,
    /// 带侧事件（构造预留/RowCreated/SubframeBound/…全序）。
    pub band_events: Vec<BandEvent>,
}

// ─────────────────────────
// 填装编排（FUN_6f2eb0a0 全序）
// ─────────────────────────

/// 分档旗（事实⑰：`(对局人数≠活跃队伍数) ∨ (观察者>1)`；对局人数=槽状态
/// `+0x270==1` 计数，活跃队伍数=队伍表在场位计数，观察者=`FUN_6f039860`≠0
/// 计数）。
pub fn band_flag(lobby: &BandLobby) -> bool {
    let players = lobby.slots.iter_active().filter(|r| r.state == 1).count();
    let teams = lobby.teams.present.iter().filter(|p| **p).count();
    let observers = lobby.slots.iter_active().filter(|r| r.observer).count();
    players != teams || observers > 1
}

/// 填装全序（TEAM_FORMAT 装载→构造预留→旗→三趟→容器高 setter）。
///
/// `l10n`＝`FUN_6f090b00` 同形查表（键→生效档文案；`None`＝键不在档）；`advance`
/// ＝单码点渲染宽（截断单源接缝，见
/// [`super::loading_row_content::fit_name_to_frame`]）。
pub fn fill_band(
    arena: &mut FrameArena,
    band: &mut LoadingBand,
    lobby: &BandLobby,
    params: &BandFillParams,
    l10n: &dyn Fn(&str) -> Option<String>,
    advance: &dyn Fn(char) -> f32,
) -> FillReport {
    let flag = band_flag(lobby);
    let mut titles = Vec::new();
    let mut rows = Vec::new();
    let mut band_events = Vec::new();
    let mut keys_flow = Vec::new();
    let mut fmt_flow = Vec::new();
    // TEAM_FORMAT 模板装载在旗判定之前（§7.S1 keys[0]＝TEAM_FORMAT，旗=0 亦
    // 装载而无标题；模板由标题站格式化复用不重查键——§7.S5 keys 单出）。
    keys_flow.push(KEY_TEAM_FORMAT);
    let team_format_text = l10n(KEY_TEAM_FORMAT).unwrap_or_default();
    // 带构造头（FUN_6f2eb0a0 首段：三元清零→目标=计数+0xc 预留；§7.S8）。
    if let Some(ev) = band.construction_reserve() {
        band_events.push(ev);
    }
    let title_h = params.title_height();
    let row_h = params.row_height();
    let mut y = band.y;
    let mut acc = band.height_acc;

    // ── 趟①：普通趟（¬referee ∧ ¬observer），按活跃队伍升序分组；旗=1 时
    //    每队首行前发射 TEAM_FORMAT 标题（事实⑰：旗=0 标题行全无）。
    for team in 0..12u32 {
        if !lobby.teams.is_present(team) {
            continue;
        }
        let members: Vec<&SlotRecord> = lobby
            .slots
            .iter_active()
            .filter(|r| !r.referee && !r.observer && r.team == team)
            .collect();
        if members.is_empty() {
            continue;
        }
        let mut first_of_team = true;
        for rec in members {
            if flag && first_of_team {
                let text = storm_snprintf_d(&team_format_text, team + 1);
                fmt_flow.push((team_format_text.clone(), team + 1));
                let t = emit_title(
                    arena,
                    band,
                    &mut y,
                    &mut acc,
                    title_h,
                    TitleSource::TeamFormat { team },
                    KEY_TEAM_FORMAT,
                    text,
                );
                titles.push(t);
            }
            first_of_team = false;
            let (fr, evs) = fill_row(
                arena,
                band,
                lobby,
                l10n,
                advance,
                rec,
                BandPass::Ordinary,
                level_query(&lobby.member_row0, &lobby.hash_row0, rec.player_id),
                &mut y,
                &mut acc,
                row_h,
                &mut keys_flow,
                &mut fmt_flow,
            );
            rows.push(fr);
            band_events.extend(evs);
        }
    }
    // ── 趟②：裁判趟（`+0x2a8`≠0；存在才发射 COLON_REFEREES 标题；行不查
    //    等级——param_4=栈残 0→Level 隐藏臂）。
    let referees: Vec<&SlotRecord> = lobby.slots.iter_active().filter(|r| r.referee).collect();
    if !referees.is_empty() {
        if flag {
            keys_flow.push(KEY_COLON_REFEREES);
            let text = l10n(KEY_COLON_REFEREES).unwrap_or_default();
            let t = emit_title(
                arena,
                band,
                &mut y,
                &mut acc,
                title_h,
                TitleSource::ColonReferees,
                KEY_COLON_REFEREES,
                text,
            );
            titles.push(t);
        }
        for rec in referees {
            let (fr, evs) = fill_row(
                arena,
                band,
                lobby,
                l10n,
                advance,
                rec,
                BandPass::Referee,
                0,
                &mut y,
                &mut acc,
                row_h,
                &mut keys_flow,
                &mut fmt_flow,
            );
            rows.push(fr);
            band_events.extend(evs);
        }
    }
    // ── 趟③：观察者趟（cell≠0 且非裁判——裁判已在趟②）。
    let observers: Vec<&SlotRecord> = lobby
        .slots
        .iter_active()
        .filter(|r| r.observer && !r.referee)
        .collect();
    if !observers.is_empty() {
        if flag {
            keys_flow.push(KEY_COLON_OBSERVERS);
            let text = l10n(KEY_COLON_OBSERVERS).unwrap_or_default();
            let t = emit_title(
                arena,
                band,
                &mut y,
                &mut acc,
                title_h,
                TitleSource::ColonObservers,
                KEY_COLON_OBSERVERS,
                text,
            );
            titles.push(t);
        }
        for rec in observers {
            let (fr, evs) = fill_row(
                arena,
                band,
                lobby,
                l10n,
                advance,
                rec,
                BandPass::Observer,
                0,
                &mut y,
                &mut acc,
                row_h,
                &mut keys_flow,
                &mut fmt_flow,
            );
            rows.push(fr);
            band_events.extend(evs);
        }
    }
    // ── 尾段：容器高度 setter（FUN_6f0bd7c0 直写 +0x5c＋失效入环；带尾以
    //    容器帧+0xb4 布局域为接收者、累计高为实参，0x6f2eb4bd-4dd）。
    band.y = y;
    band.height_acc = acc;
    FillReport {
        flag,
        titles,
        rows,
        keys_flow,
        fmt_flow,
        height_acc: acc,
        container_height: acc,
        band_events,
    }
}

/// 标题行发射（`FUN_6f2ddef0` 逐句的产品承载）：0x240 CTextFrame 建帧→字高
/// （FontHeights[LoadingTeamHeader]）→设色（MasterFont 基键）→内缩/旗位/ARGB
/// 钉值（[`TITLE_TEXT_ARGB`] 族）→SetText→锚(0,容器+0xb4,0,0,y,1)→
/// `y-=h; acc+=h`（无 0.001875 扣减——S1.hdr_no18175）。
///
/// 帧/文本样式为 CTextFrame 字段写站，产品以常量钉档（§5），帧树侧建入
/// `container` 子帧（无名——发射体不查名）。
#[allow(clippy::too_many_arguments)]
fn emit_title(
    arena: &mut FrameArena,
    band: &mut LoadingBand,
    y: &mut f32,
    acc: &mut f32,
    height: f32,
    source: TitleSource,
    key: &'static str,
    text: String,
) -> TitleRow {
    let container = band.container();
    // 标题帧（FUN_6f0a9560：0x240 分配→CTextFrame ctor；无名）。
    let frame = arena.frame_new(
        container,
        0,
        0,
        TEXTFRAME_CTOR_VT,
        cftargets::CFRAME_VT_SUB,
        None,
    );
    arena.body_mut(frame).fdf_kind = Some("CTextFrame".to_string());
    let y_before = *y;
    *y -= height;
    *acc += height;
    TitleRow {
        source,
        key,
        text,
        y_before,
        y_after: *y,
        height,
    }
}

/// 单行填装（`FUN_6f2ddcc0` 内容序＋[`LoadingBand::append_row`] 帧序）：id→
/// Level 臂（param_4）→名字链（懒名链先行→AI 切源→可用宽截断）→门分支
/// （种族+队色｜行名键）→建时就绪→锚/推进。
///
/// `keys_flow`/`fmt_flow`＝场景级捕获流（FUN_6f090b00 站序／Storm!#578 应用
/// 序；种族键不进键流——钩面口径见模块头③）。
///
/// 公开形＝§6 直调承载（`FUN_6f2ddcc0(ecx=带, param_4=显式等级)`；§7 编排走
/// [`fill_band`]，等级由 [`level_query`] 供给、裁判/观察者趟恒 0）。
#[allow(clippy::too_many_arguments)]
pub fn fill_row(
    arena: &mut FrameArena,
    band: &mut LoadingBand,
    lobby: &BandLobby,
    l10n: &dyn Fn(&str) -> Option<String>,
    advance: &dyn Fn(char) -> f32,
    rec: &SlotRecord,
    pass: BandPass,
    level: u8,
    y: &mut f32,
    acc: &mut f32,
    row_h: f32,
    keys_flow: &mut Vec<&'static str>,
    fmt_flow: &mut Vec<(String, u32)>,
) -> (FilledRow, Vec<BandEvent>) {
    let mut key_flow = Vec::new();
    let mut fmt = Vec::new();
    // 等级臂（裁判/观察者行 param_4=0→隐藏臂）。
    let (level_arm, reanchor_dx) = apply_level_state(level);
    // 名字链：懒名链先行（PLAYER 键＋`" %d"`(槽+1)——§7.S7 AI 在场仍查），
    // AI 支随后切名字源（事实⑲）。
    key_flow.push(KEY_PLAYER);
    let player_text = l10n(KEY_PLAYER).unwrap_or_default();
    let lazy_fmt = (" %d".to_string(), u32::from(rec.player_id) + 1);
    fmt.push(lazy_fmt.clone());
    fmt_flow.push(lazy_fmt);
    let (mut resolved, name_source) = match rec.ai_script_path.as_deref() {
        Some(path) if lobby.ai_manager_present => {
            let base = ai_display_name(Some(path)).unwrap_or_default();
            (
                base,
                NameSource::AiBasename {
                    path: path.to_string(),
                },
            )
        }
        _ => (
            lazy_player_name(&player_text, rec.player_id),
            NameSource::Lazy {
                slot: rec.player_id,
            },
        ),
    };
    keys_flow.push(KEY_PLAYER);
    // Name 帧可用宽分档＋截断（Level 显示→0.168／隐藏→0.181875）。
    let level_hidden = level_arm == LevelArm::Hidden;
    resolved = fit_name_to_frame(&resolved, name_available_width(level_hidden), advance);
    // 门分支：普通行=种族键＋队色；裁判/观察者行=行名键（Race 帧文本站）。
    let mut race_key = None;
    let mut race_code_masked = None;
    let race_text: Option<String>;
    let mut color_index = None;
    if !rec.referee && !rec.observer {
        let masked = rec.race_code & 0xffff_ffbf;
        let key = race_code_to_key(masked);
        race_key = Some(key);
        race_code_masked = Some(masked);
        race_text = l10n(key);
        color_index = Some(team_color_index(
            u32::from(rec.player_id),
            rec.color_override,
            12,
        ));
    } else if rec.referee {
        key_flow.push(KEY_REFEREE);
        keys_flow.push(KEY_REFEREE);
        race_text = l10n(KEY_REFEREE);
    } else {
        key_flow.push(KEY_OBSERVER);
        keys_flow.push(KEY_OBSERVER);
        race_text = l10n(KEY_OBSERVER);
    }
    // 帧序（append_row 全序：建行/绑定/隐/建时就绪/锚/推进）。
    let record = PlayerRecord::new(rec.player_id).ready_at_build(rec.ready_at_build);
    let y_before = *y;
    // 标题行发射只推进本地 y/acc——append_row 前先回同步带域（同一累计域）。
    band.y = *y;
    band.height_acc = *acc;
    let evs = band.append_row(arena, pass, &record, row_h);
    *y = band.y;
    *acc = band.height_acc;
    let fr = FilledRow {
        player_id: rec.player_id,
        pass,
        race_key,
        race_code_masked,
        race_text,
        color_index,
        level,
        level_arm,
        reanchor_dx,
        name: resolved,
        name_source,
        key_flow,
        fmt,
        y_before,
        y_after: *y,
        height: row_h,
    };
    (fr, evs)
}

/// Storm!#578 十进制格式化（`%d` 全替换；语料模板「队伍%d」单占位）。
fn storm_snprintf_d(template: &str, arg: u32) -> String {
    template.replace("%d", &arg.to_string())
}

/// 行子树投影再导出（缺 FDF 源时的同构投影；供调用方选型）。
pub fn fill_binding_station_def() -> DefNode {
    binding_station_def()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fdf::cframe::FrameArena;

    /// 旗式三分量（事实⑰）。
    #[test]
    fn flag_formula() {
        let base = |teams: TeamTable, slots: SlotTable| BandLobby {
            teams,
            slots,
            member_row0: MemberTable::default(),
            hash_row0: PumpRecordHashRow::uninitialized(true),
            ai_manager_present: false,
        };
        // S1：1 人 1 队 → 旗=0。
        let mut s = SlotTable::empty();
        s.set(0, SlotRecord::new(0).team(0));
        assert!(!band_flag(&base(TeamTable::first_n(1, 1), s)));
        // S3：观察者 2 → 旗=1。
        let mut s = SlotTable::empty();
        s.set(0, SlotRecord::new(0));
        s.set(1, SlotRecord::new(1).observer(true));
        s.set(2, SlotRecord::new(2).observer(true));
        assert!(band_flag(&base(TeamTable::first_n(1, 1), s)));
        // S4：2 人 1 队（含裁判——裁判计入对局人数）→ 旗=1。
        let mut s = SlotTable::empty();
        s.set(0, SlotRecord::new(0));
        s.set(1, SlotRecord::new(1).referee(true));
        assert!(band_flag(&base(TeamTable::first_n(1, 1), s)));
    }

    /// Storm!#578 十进制格式化。
    #[test]
    fn snprintf_pin() {
        assert_eq!(storm_snprintf_d("队伍%d", 1), "队伍1");
        assert_eq!(storm_snprintf_d(" %d", 7), " 7");
    }

    /// 帧容器（构造预留/绑定面）冒烟。
    #[test]
    fn construction_reserve_once() {
        let mut arena = FrameArena::new();
        let c = arena.frame_new(
            None,
            0,
            0,
            cftargets::CFRAME_VT_MAIN,
            cftargets::CFRAME_VT_SUB,
            None,
        );
        let mut band = LoadingBand::new(Some(c));
        assert_eq!(
            band.construction_reserve(),
            Some(BandEvent::ConstructionReserved { target: 0xc }),
            "§7.S8：首建预留一站（计数+0xc）"
        );
        assert_eq!(band.construction_reserve(), None, "容量已达标不重复预留");
    }

    /// 标题样式钉值（§5.insets/§5.flags）。
    #[test]
    fn title_style_pins() {
        assert_eq!(TITLE_TEXT_ARGB, 0xff00_0000);
        assert_eq!(TITLE_INSET_POSITIVE, 0x3a83_126f, "+0.001");
        assert_eq!(TITLE_INSET_NEGATIVE, 0xba83_126f, "−0.001");
        assert_eq!(TITLE_FLAG_BITS, 0xC);
        assert_eq!(LOADING_TEAM_HEADER_KEY_VA, 0x6f98_4f18);
    }
}
