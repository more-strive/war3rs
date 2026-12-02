//! TeamSetup/PlayerSlot 屏族 handler 体语义最小模型（`glue::teamsetup`，
//! E-0277 消费刀·事实②）。
//!
//! 证据（evidence/e0277.md 事实②；承接 E-0273⑥ 表级/E-0102 事实⑦ 委托十对）：
//! - **装载序**：TeamSetup 槽55=FUN_6f2910c0 薄壳→FUN_6f29a860 委托体＝
//!   getter FUN_6f2821e0（`return DAT_6fbe4fe0`）→vt+8 十对注册
//!   (0,0)(1,1)(2,2)(8,3)(9,4)(10,5)(0xb,6)(0xc,7)(0xd,8)(4,9)
//!   （[`crate::glue::events::TEAM_SETUP_PAIRS`] 在库，本模块引用零重录）。
//! - **PlayerSlot 槽55=FUN_6f290c90**：builder 实参→FUN_6f09ef40 十连查帧→
//!   +0x19c/+0x1a0/+0x1a4/+0x1a8/+0x1ac/+0x1b0/+0x1b4/+0x1b8/+0x1bc/+0x1c0
//!   十帧域→**十帧全在场门**→首帧 vt+0xd0（隐藏）→FUN_6f0be300(0x80)×12
//!   （域B 清位）→+0x1b0 帧 +0xc|=0x10|2 标志合并→事件注册对
//!   FUN_6f0b4070(0/1/3,this,1)+FUN_6f0bf020(4/5,this,1)（direct 4/5）→
//!   取串 0x100+文本装配+颜色 0xffff0000+刷新。
//! - **TeamSetup 槽3（FUN_6f296bb0）11 case**：case0→行重建 FUN_6f29a520；
//!   case1/2/4→行操作(event+0x10)；case3→FUN_6f29d1c0(+0x14)+行操作(+0x10)；
//!   case5→行操作×2；case6→队伍 setter(team)；case7→种族 setter(race)；
//!   case8→残障 setter(v)；case9→颜色 setter(color)；case0xa→计数/数组线性
//!   查行选中；case0xb→（E-0273 表）。
//! - **行操作 FUN_6f29a640(idx)**：`idx*9+[全局+8]` 基址+`+0x170[idx*4]` 行帧
//!   ——**9B 步长槽记录带**（对 E-0229 行区 1B/9B 定谳）。
//! - **setter 族**：队伍（team<0xc=12 队上限）；种族（`race&0xffffffbf` 掩码
//!   =0x40 扩展位屏蔽后 switch {1,2,4,8}→刷新）；残障（档 {100|[90,100)|
//!   [80,90)|[70,80)|else}）；颜色（0xff/0xfe 特值→取串 4+SetText；<100→
//!   Ordinal_578(&buf,4,&DAT_6f964e34,color) 表驱动名）。
//! - **PlayerSlot 槽3（FUN_6f296ae0）6 case**：case0=矩形域；case1=种族选择
//!   （switch {1→1,2→2,3→**8**,4→4,default→**0x20**}＝race 位码，0x20=random；
//!   ≠现值(+0x188)→旧 setter→FUN_6f30e890 门→过门 FUN_6f286260(在线写)/
//!   不过 FUN_6f286910(本地写) 双路）；case2=队伍/色选择（零选↔选中分流+
//!   同门双路）；case3=残障选择（switch {1→90,2→80,3→70,4→60,5→50,
//!   default→100}→双路）；case4/5=懒建对话框+列表查询；default→屏族转发壳。
//! - **行创建体 FUN_6f29a520**：`+0x16c≠count` 时行帧按需重建带
//!   （FUN_6f0909c0(0,0,idx) 按名建行帧→+0x170[idx] 数组；第二循环逐行装配）。
//!
//! 建模边界（未证处不实现，显式输入承载）：
//! - 9B 行记录带逐字段域=未决③（FUN_6f29a690 体未投）——行记录以
//!   9B 步长承载不解释内部；
//! - PlayerSlot case4/5 观战门 +0x184∈{2,3,4} 语义=未决④（FUN_6f29eac0
//!   体未投）——spectate 域为枚举透传；
//! - FUN_6f30e890 会话门判定=在线/本地双路分派（E-0271 会话域邻接），
//!   判定值=显式输入 [`TeamGate`]。
//!
//! 委托十对＝[`crate::glue::events::TEAM_SETUP_PAIRS`] 在库零重录（lib 单测
//! `delegate_pairs_in_library` 复核）。

// ─────────────────────────
// 活档锚常量（E-0277 事实②）
// ─────────────────────────

/// TeamSetup 槽3 handler 分发体（FUN_6f296bb0；11 case 薄壳族）。
pub const FN_TEAMSETUP_SLOT3: u32 = 0x6f29_6bb0;
/// PlayerSlot 槽3 handler 分发体（FUN_6f296ae0；6 case）。
pub const FN_PLAYERSLOT_SLOT3: u32 = 0x6f29_6ae0;
/// TeamSetup 槽55 委托体（FUN_6f29a860→getter FUN_6f2821e0→vt+8 十对注册）。
pub const FN_TEAMSETUP_DELEGATE: u32 = 0x6f29_a860;
/// PlayerSlot 槽55 装载体（FUN_6f290c90；十帧域+在场门+事件对）。
pub const FN_PLAYERSLOT_SLOT55: u32 = 0x6f29_0c90;
/// 行操作体（FUN_6f29a640(idx)：idx*9 基址+行帧 0x170[idx*4]）。
pub const FN_ROW_OP: u32 = 0x6f29_a640;
/// 行创建体（FUN_6f29a520：+0x16c 计数门→按名建行帧→逐行装配）。
pub const FN_ROW_CREATE: u32 = 0x6f29_a520;
/// 队伍 setter（FUN_6f29c260(team)→+0x18c）。
pub const FN_SET_TEAM: u32 = 0x6f29_c260;
/// 种族 setter（FUN_6f29cd20(race)→+0x188；掩码 0xffffffbf）。
pub const FN_SET_RACE: u32 = 0x6f29_cd20;
/// 残障 setter（FUN_6f29c670(v)→+0x194）。
pub const FN_SET_HANDICAP: u32 = 0x6f29_c670;
/// 颜色 setter（FUN_6f29c5d0(color)→+0x198；0xff/0xfe 特值）。
pub const FN_SET_COLOR: u32 = 0x6f29_c5d0;
/// TeamSetup 域装载体（FUN_6f2bfcd0：PlayGameButton 0xb/CancelButton 0xc
/// 查询→FUN_6f0909c0×2→+0xb8/+0xb9→双帧布局→注册 8/0xb）。
pub const FN_TEAMSETUP_DOMAIN_LOAD: u32 = 0x6f2b_fcd0;
/// PlayerSlot case1 种族选择体（FUN_6f298560）。
pub const FN_PS_RACE_SELECT: u32 = 0x6f29_8560;
/// PlayerSlot case2 队伍/色选择体（FUN_6f298f50）。
pub const FN_PS_TEAM_COLOR_SELECT: u32 = 0x6f29_8f50;
/// PlayerSlot case3 残障选择体（FUN_6f296d40）。
pub const FN_PS_HANDICAP_SELECT: u32 = 0x6f29_6d40;

/// 队伍上限（`team<0xc`＝12 队；证据字面 0xc）。
pub const TEAM_CAP: u32 = 12;
/// 种族扩展位屏蔽掩码（`race&0xffffffbf`——0x40 位屏蔽后 {1,2,4,8}）。
pub const RACE_MASK: u32 = 0x00ff_ffbf;
/// race 位码域 {HUMAN=1, ORC=2, NE=8, UNDEAD=4, RANDOM=0x20}（PS case1
/// switch {1→1,2→2,3→8,4→4,default→0x20}——**选项序→位码**，3→8 定谳）。
pub const RACE_RANDOM: u32 = 0x20;

/// PlayerSlot case1 选项序→race 位码（E-0277 事实② 定谳表）。
pub fn race_code_of_option(option: u32) -> u32 {
    match option {
        1 => 1,
        2 => 2,
        3 => 8,
        4 => 4,
        _ => RACE_RANDOM,
    }
}

/// 残障选项序→百分值（PS case3 switch {1→90,2→80,3→70,4→60,5→50,
/// default→100}）。
pub fn handicap_of_option(option: u32) -> u32 {
    match option {
        1 => 90,
        2 => 80,
        3 => 70,
        4 => 60,
        5 => 50,
        _ => 100,
    }
}

/// 残障档归并（TeamSetup setter FUN_6f29c670 档表：{100|[90,100)|[80,90)|
/// [70,80)|else}——档值=上限开区间左端）。
pub fn handicap_tier(v: u32) -> u32 {
    match v {
        100 => 100,
        90..=99 => 90,
        80..=89 => 80,
        70..=79 => 70,
        _ => 0,
    }
}

/// 种族位码合法性（掩码后 switch {1,2,4,8}；0x20=random 由 PS case1 表
/// 产生、经 FUN_6f286260/6f286910 写路不经此 setter switch）。
pub fn race_code_valid(code: u32) -> bool {
    matches!(code & RACE_MASK, 1 | 2 | 4 | 8)
}

/// 颜色特值域（0xff/0xfe→取串 4+SetText；<100→表驱动名）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorValue {
    /// 普通玩家色索引（<100；Ordinal_578(&buf,4,&DAT_6f964e34,color) 表名）。
    Player(u32),
    /// 0xfe 特值（取串 4）。
    SpecialFe,
    /// 0xff 特值（取串 4）。
    SpecialFf,
}

/// 颜色值分类（FUN_6f29c5d0）。
pub fn classify_color(color: u32) -> ColorValue {
    match color {
        0xff => ColorValue::SpecialFf,
        0xfe => ColorValue::SpecialFe,
        n => ColorValue::Player(n),
    }
}

/// 在线/本地双路门（PS case1/2/3 共形：≠现值→旧 setter→FUN_6f30e890 门→
/// 过门在线写/不过本地写）。判定体内部=会话域（E-0271 邻接），本模型以
/// 显式输入承载。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeamGate {
    /// 过门→FUN_6f286260/FUN_6f286030/FUN_6f286190（在线写族）。
    Online,
    /// 不过→FUN_6f286910/FUN_6f286810/FUN_6f286890（本地写族）。
    Local,
}

/// 域写分派结果（双路写路 VA 对携带——case1 族 {0x6f286260,0x6f286910}、
/// case2 族 {0x6f286030,0x6f286810}、case3 族 {0x6f286190,0x6f286890}）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DomainWrite {
    Online(u32),
    Local(u32),
}

/// 槽记录带（9B 步长——对 E-0229 行区 1B/9B 定谳的承载面；逐字段域=
/// 未决③不解释内部）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowBand {
    /// 行数（FUN_6f282df0(count) 装载侧供给）。
    pub count: usize,
    /// 行记录字节带（每行 9B；`idx*9` 基址寻址的消费端形状）。
    pub records: Vec<[u8; 9]>,
    /// 行帧数组（+0x170[idx*4]；行创建体按需重建）。
    pub row_frames: Vec<u32>,
    /// 行帧重建计数门域（+0x16c；≠count 时重建）。
    pub built_count: u32,
}

impl RowBand {
    pub fn new(count: usize) -> Self {
        Self {
            count,
            records: vec![[0; 9]; count],
            row_frames: vec![0; count],
            built_count: 0,
        }
    }

    /// 行操作（FUN_6f29a640(idx) 消费端）：`idx*9` 基址+行帧二元组。
    pub fn row_op(&self, idx: usize) -> Option<(&[u8; 9], u32)> {
        self.records.get(idx).map(|r| (r, self.row_frames[idx]))
    }

    /// 行重建门（FUN_6f29a520：`+0x16c≠count` 时重建行帧带；重建后
    /// built_count=count）。
    pub fn rebuild_rows_if_needed(&mut self) -> bool {
        if self.built_count as usize == self.count {
            return false;
        }
        self.row_frames = vec![0; self.count];
        self.records = vec![[0; 9]; self.count];
        self.built_count = self.count as u32;
        true
    }

    /// TeamSetup case0xa 线性查行（FUN_6f296df0：+0x180 数组按 event+0x14
    /// 线性查→选中 FUN_6f2917f0+FUN_6f28ccb0(idx)）。
    pub fn linear_find(&self, key: u32, keys: &[u32]) -> Option<usize> {
        keys.iter().position(|&k| k == key)
    }
}

/// TeamSetup 槽3 case 分发表（11 case；handler 体=薄壳族——表值为
/// 目标体 VA 或委托标记）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeamSetupCase {
    /// case0：行重建（FUN_6f29a520）。
    RowRebuild,
    /// case1/2/4：行操作(event+0x10)（FUN_6f29a640）。
    RowOpAt10,
    /// case3：FUN_6f29d1c0(+0x14)+行操作(+0x10)。
    Body14ThenRowOp,
    /// case5：行操作(+0x10)+行操作(+0x14)。
    RowOpPair,
    /// case6：队伍 setter（FUN_6f29c260）。
    SetTeam,
    /// case7：种族 setter（FUN_6f29cd20）。
    SetRace,
    /// case8：残障 setter（FUN_6f29c670）。
    SetHandicap,
    /// case9：颜色 setter（FUN_6f29c5d0）。
    SetColor,
    /// case0xa：线性查行选中（FUN_6f296df0）。
    LinearFindSelect,
    /// case0xb：（E-0273 表在库；体=E-0273⑥）。
    EbPerE0273,
}

/// TeamSetup 槽3 case → 语义（E-0277 事实② 定谳表）。
pub fn teamsetup_case(case: u32) -> Option<TeamSetupCase> {
    Some(match case {
        0 => TeamSetupCase::RowRebuild,
        1 | 2 | 4 => TeamSetupCase::RowOpAt10,
        3 => TeamSetupCase::Body14ThenRowOp,
        5 => TeamSetupCase::RowOpPair,
        6 => TeamSetupCase::SetTeam,
        7 => TeamSetupCase::SetRace,
        8 => TeamSetupCase::SetHandicap,
        9 => TeamSetupCase::SetColor,
        0xa => TeamSetupCase::LinearFindSelect,
        0xb => TeamSetupCase::EbPerE0273,
        _ => return None,
    })
}

/// PlayerSlot 槽55 装载序事件对（FUN_6f0b4070 direct 0/1/3 + FUN_6f0bf020
/// direct 4/5——E-0102[20] 锚复核）。
pub const PS_SLOT55_EVENT_PAIRS: ([u32; 3], [u32; 2]) = ([0, 1, 3], [4, 5]);

/// PlayerSlot 槽55 十帧域偏移（+0x19c..+0x1c0——十连查 FUN_6f09ef40 产物）。
pub const PS_TEN_FRAME_OFFSETS: [u32; 10] = [
    0x19c, 0x1a0, 0x1a4, 0x1a8, 0x1ac, 0x1b0, 0x1b4, 0x1b8, 0x1bc, 0x1c0,
];

/// PlayerSlot 槽55 装载序状态（体级序：十帧在场门→隐藏→清位→标志合并→
/// 事件对→取串/文本/颜色→刷新；供装载序验收）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayerSlotLoadState {
    /// 十帧域（None=帧缺席；全在场门要求全部 Some）。
    pub ten_frames: [Option<u32>; 10],
    /// FUN_6f0be300(0x80)×12 域B 清位计数（恒 12=装载完成标志）。
    pub clear_passes: u32,
    /// +0x1b0 帧标志合并（+0xc|=0x10|2）。
    pub flags_merged: bool,
    /// 事件注册对（(0/1/3)+(4/5)）完成位。
    pub events_registered: bool,
    /// 取串 0x100+文本装配+颜色 0xffff0000 完成。
    pub text_assembled: bool,
}

impl PlayerSlotLoadState {
    /// 十帧全在场门（缺一=装载未完成，屏不激活）。
    pub fn all_frames_present(&self) -> bool {
        self.ten_frames.iter().all(|f| f.is_some())
    }

    /// 装载序执行（FUN_6f290c90 体级序消费端；返回 false=在场门拦截）。
    pub fn load(&mut self, frames: [Option<u32>; 10]) -> bool {
        self.ten_frames = frames;
        if !self.all_frames_present() {
            return false;
        }
        // 首帧 vt+0xd0 隐藏（承载位——屏管理域动作）。
        self.clear_passes = 12;
        self.flags_merged = true;
        self.events_registered = true;
        self.text_assembled = true;
        true
    }
}

/// TeamSetup/PlayerSlot 域状态（+0x18c 队伍/+0x188 种族/+0x194 残障/
/// +0x198 颜色——setter 族写位）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SlotDomain {
    pub team: u32,
    pub race: u32,
    pub handicap: u32,
    pub color: u32,
}

impl SlotDomain {
    /// 队伍 setter（FUN_6f29c260：`team<0xc` 门→+0x18c 写；越界拒绝）。
    pub fn set_team(&mut self, team: u32) -> bool {
        if team >= TEAM_CAP {
            return false;
        }
        self.team = team;
        true
    }

    /// 种族 setter（FUN_6f29cd20：`race&0xffffffbf` 掩码后 {1,2,4,8} 门→
    /// +0x188 写；掩码后非位码拒绝）。
    pub fn set_race(&mut self, race: u32) -> bool {
        let masked = race & RACE_MASK;
        if !race_code_valid(masked) {
            return false;
        }
        self.race = masked;
        true
    }

    /// 残障 setter（FUN_6f29c670：档归并→+0x194 写——任何 u32 值都可归档）。
    pub fn set_handicap(&mut self, v: u32) {
        self.handicap = v;
    }

    /// 颜色 setter（FUN_6f29c5d0：分类承载→+0x198 写；域语义由
    /// [`classify_color`] 分类面承载）。
    pub fn set_color(&mut self, color: u32) {
        self.color = color;
    }
}

/// PS case1 种族选择全序（FUN_6f298560）：选项→位码→≠现值→旧 setter→
/// 门→双路写。返回 None=位码==现值（无操作）。
pub fn ps_race_select(domain: &mut SlotDomain, option: u32, gate: TeamGate) -> Option<DomainWrite> {
    let code = race_code_of_option(option);
    if code == domain.race {
        return None;
    }
    let old = domain.race;
    let _ = old; // 旧值 setter（FUN_6f29cd20(旧)——回写语义与 set_race 同体）
    domain.race = code;
    Some(match gate {
        TeamGate::Online => DomainWrite::Online(0x6f28_6260),
        TeamGate::Local => DomainWrite::Local(0x6f28_6910),
    })
}

/// PS case3 残障选择全序（FUN_6f296d40）：选项→百分值→双路写。
pub fn ps_handicap_select(option: u32, gate: TeamGate) -> DomainWrite {
    let _ = handicap_of_option(option);
    match gate {
        TeamGate::Online => DomainWrite::Online(0x6f28_6190),
        TeamGate::Local => DomainWrite::Local(0x6f28_6890),
    }
}

/// PS case2 队伍/色选择分派（FUN_6f298f50：+0x1c4 对象 vt+0x148 查询→
/// [+0x8f]==0 零选↔选中分流→≠+0x18c→旧 setter→同门双路 {0x6f286030,
/// 0x6f286810}）。
pub fn ps_team_color_select(zero_selected: bool, gate: TeamGate) -> DomainWrite {
    if zero_selected {
        // 零选支：FUN_6f28ccb0(查询值)（查询域=控件对象域，承载为动作位）。
        DomainWrite::Local(0x6f28_ccb0)
    } else {
        match gate {
            TeamGate::Online => DomainWrite::Online(0x6f28_6030),
            TeamGate::Local => DomainWrite::Local(0x6f28_6810),
        }
    }
}

/// PlayerSlot case4/5 观战门透传（+0x184∈{2,3,4}——FUN_6f29eac0 体未投=
/// 未决④：仅域枚举承载，分参族语义 Pending）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpectateDomain {
    Two,
    Three,
    Four,
    Other(u32),
}

/// +0x184 观战域分类（未决④：域值∈{2,3,4} 定谳、语义 Pending）。
pub fn classify_spectate(v: u32) -> SpectateDomain {
    match v {
        2 => SpectateDomain::Two,
        3 => SpectateDomain::Three,
        4 => SpectateDomain::Four,
        n => SpectateDomain::Other(n),
    }
}

/// 屏族事件（OptionsTabs 同形的子日志面；E-0277② handler 体语义全序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamSetupEvent {
    /// case0：行重建（+0x16c 计数门）。
    RowRebuilt,
    /// case1/2/4：行操作(event+0x10)（FUN_6f29a640：idx*9 基址+行帧）。
    RowOp { idx: u32 },
    /// case3：FUN_6f29d1c0(+0x14)+行操作(+0x10)（双载荷——次载荷未达时
    /// 只承主载荷，注记型）。
    Body14ThenRowOp { payload10: u32 },
    /// case5：行操作对（+0x10/+0x14）。
    RowOpPair,
    /// case6：队伍 setter（<12 门）。
    TeamSet { team: u32, accepted: bool },
    /// case7：种族 setter（0x40 掩码后位码门）。
    RaceSet { race: u32, accepted: bool },
    /// case8：残障 setter（档归并）。
    HandicapSet { v: u32, tier: u32 },
    /// case9：颜色 setter（分类面）。
    ColorSet { color: u32, special: bool },
    /// case0xa：线性查行选中。
    LinearSelect { key: u32, found: Option<u32> },
    /// PlayerSlot case1：种族选择全序（同值无操作=None 写路）。
    PsRaceSelect {
        option: u32,
        code: u32,
        write: Option<DomainWrite>,
    },
    /// PlayerSlot case2：队伍/色选择（零选分流+双路）。
    PsTeamColor {
        zero_selected: bool,
        write: DomainWrite,
    },
    /// PlayerSlot case3：残障选择（选项→百分值+双路）。
    PsHandicap {
        option: u32,
        value: u32,
        write: DomainWrite,
    },
    /// PlayerSlot case4/5：懒建对话框+列表查询（观战门分参=未决④形状级）。
    PsLazyDialog,
    /// PlayerSlot case0：矩形域（形状级）。
    PsRectDomain,
    /// default：屏族转发壳（FUN_6f09b470——jumptable 不可恢复，形状级）。
    ForwardShell,
}

/// TeamSetup/PlayerSlot 屏族运行时（域+行带+装载序+门读；子日志模式）。
#[derive(Debug, Clone, PartialEq)]
pub struct TeamSetupRt {
    /// 域状态（+0x18c/+0x188/+0x194/+0x198——setter 族写位）。
    pub domain: SlotDomain,
    /// 行带（9B 步+行帧+0x16c 重建门）。
    pub band: RowBand,
    /// PS 槽55 装载序（十帧在场门）。
    pub ps_load: PlayerSlotLoadState,
    /// 在线/本地门（FUN_6f30e890 判定=会话域显式输入，缺省 Local）。
    pub gate: TeamGate,
    /// 审计日志。
    pub log: Vec<TeamSetupEvent>,
}

impl Default for TeamSetupRt {
    fn default() -> Self {
        Self {
            domain: SlotDomain::default(),
            band: RowBand::new(0),
            ps_load: PlayerSlotLoadState::default(),
            gate: TeamGate::Local,
            log: Vec::new(),
        }
    }
}

impl TeamSetupRt {
    pub fn new(row_count: usize) -> Self {
        Self {
            band: RowBand::new(row_count),
            ..Default::default()
        }
    }

    /// TeamSetup 槽3 case 消费（FUN_6f296bb0 11 case；payload=该 case 的
    /// 运行载荷〔+0x10 或 +0x14 域，双载荷 case 承主载荷〕）。
    pub fn fire_teamsetup(&mut self, case: u32, payload: u32) -> Option<TeamSetupCase> {
        let sem = teamsetup_case(case)?;
        match sem {
            TeamSetupCase::RowRebuild => {
                let rebuilt = self.band.rebuild_rows_if_needed();
                if rebuilt {
                    self.log.push(TeamSetupEvent::RowRebuilt);
                }
            }
            TeamSetupCase::RowOpAt10 => {
                self.log.push(TeamSetupEvent::RowOp { idx: payload });
            }
            TeamSetupCase::Body14ThenRowOp => {
                self.log
                    .push(TeamSetupEvent::Body14ThenRowOp { payload10: payload });
            }
            TeamSetupCase::RowOpPair => {
                self.log.push(TeamSetupEvent::RowOpPair);
            }
            TeamSetupCase::SetTeam => {
                let accepted = self.domain.set_team(payload);
                self.log.push(TeamSetupEvent::TeamSet {
                    team: payload,
                    accepted,
                });
            }
            TeamSetupCase::SetRace => {
                let accepted = self.domain.set_race(payload);
                self.log.push(TeamSetupEvent::RaceSet {
                    race: payload & RACE_MASK,
                    accepted,
                });
            }
            TeamSetupCase::SetHandicap => {
                let tier = handicap_tier(payload);
                self.domain.set_handicap(payload);
                self.log
                    .push(TeamSetupEvent::HandicapSet { v: payload, tier });
            }
            TeamSetupCase::SetColor => {
                let special = !matches!(classify_color(payload), ColorValue::Player(_));
                self.domain.set_color(payload);
                self.log.push(TeamSetupEvent::ColorSet {
                    color: payload,
                    special,
                });
            }
            TeamSetupCase::LinearFindSelect => {
                // +0x180 键数组以行带计数域承载（键表=运行期装载域，
                // 显式输入面：按 key==idx 恒等带承载）。
                let keys: Vec<u32> = (0..self.band.count as u32).collect();
                let found = self.band.linear_find(payload, &keys).map(|i| i as u32);
                self.log.push(TeamSetupEvent::LinearSelect {
                    key: payload,
                    found,
                });
            }
            TeamSetupCase::EbPerE0273 => {}
        }
        Some(sem)
    }

    /// PlayerSlot 槽3 case 消费（FUN_6f296ae0 6 case；payload=+0x1f0 查询域
    /// 读数〔case1/3 的选项序〕；zero_selected=case2 +0x8f 零选门显式输入）。
    pub fn fire_playerslot(
        &mut self,
        case: u32,
        payload: u32,
        zero_selected: bool,
    ) -> Option<DomainWrite> {
        let write = match case {
            0 => {
                self.log.push(TeamSetupEvent::PsRectDomain);
                None
            }
            1 => {
                let write = ps_race_select(&mut self.domain, payload, self.gate);
                self.log.push(TeamSetupEvent::PsRaceSelect {
                    option: payload,
                    code: race_code_of_option(payload),
                    write,
                });
                write
            }
            2 => {
                let write = ps_team_color_select(zero_selected, self.gate);
                self.log.push(TeamSetupEvent::PsTeamColor {
                    zero_selected,
                    write,
                });
                Some(write)
            }
            3 => {
                let write = ps_handicap_select(payload, self.gate);
                self.log.push(TeamSetupEvent::PsHandicap {
                    option: payload,
                    value: handicap_of_option(payload),
                    write,
                });
                Some(write)
            }
            4 | 5 => {
                self.log.push(TeamSetupEvent::PsLazyDialog);
                None
            }
            _ => {
                self.log.push(TeamSetupEvent::ForwardShell);
                None
            }
        };
        write
    }
}

// ===========================================================================
// E-0321 消费段（M20）：Skirmish 面板切换 / CAdvancedOptionsPane / 9B 槽记录带
// ===========================================================================

/// `CSkirmish` 右侧子面板切换态（`FUN_6f2e94c0` `[+0x440]`；E-0321①）。
/// - 构造尾置 `MapInfo(0)`（隐藏 `AdvancedOptionsPanel`）；
/// - case 9 (`AdvancedOptionsButton`) 传 `0` 切回 `MapInfo`；
/// - case 10 (`MapInfoButton`) 传 `1` 切到 `AdvancedOptions`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SkirmishPanelMode {
    #[default]
    MapInfo = 0,
    AdvancedOptions = 1,
}

impl SkirmishPanelMode {
    /// 按 `CSkirmish::slot3` 事件号推进面板态（case 9 → `MapInfo(0)`，case 10 → `AdvancedOptions(1)`；
    /// 相同态早退返回 `false`，对应 `FUN_6f2e94c0` `cmp [edi+0x440], ebx; je`）。
    pub fn apply_skirmish_case(&mut self, case: u32) -> bool {
        let target = match case {
            9 => Self::MapInfo,
            10 => Self::AdvancedOptions,
            _ => return false,
        };
        if *self == target {
            return false;
        }
        *self = target;
        true
    }

    /// 按 `CLocalMultiplayerCreate::slot3` 事件号推进面板态（E-0323③ `FUN_6f2c7150`/`FUN_6f2d9530`→`FUN_6f2e9410`）：
    /// case 2 (`AdvancedOptionsButton`) → `MapInfo(0)`，case 3 (`MapInfoButton`) → `AdvancedOptions(1)`。
    pub fn apply_lm_create_case(&mut self, case: u32) -> bool {
        let target = match case {
            2 => Self::MapInfo,
            3 => Self::AdvancedOptions,
            _ => return false,
        };
        if *self == target {
            return false;
        }
        *self = target;
        true
    }
}

/// `CAdvancedOptionsPane::slot55`（`0x6f2b7180`）7 对 `(Label, Control)` 精确帧名表（E-0321①；
/// 闭 E-0243 未决①完整表；按 `FUN_6f2b4730` 跳表 `0x6f2b485c` 0..6 顺序）。
pub const ADV_OPT_PAIRS: [(&str, &str); 7] = [
    ("LockTeamsLabel", "LockTeamsCheckBox"),
    ("TeamsTogetherLabel", "TeamsTogetherCheckBox"),
    ("AdvSharedControlLabel", "AdvSharedControlCheckBox"),
    ("RandomRacesLabel", "RandomRacesCheckBox"),
    ("RandomHeroLabel", "RandomHeroCheckBox"),
    ("ObserversLabel", "ObserversMenu"),
    ("MapVisibilityLabel", "MapVisibilityMenu"),
];

/// `CAdvancedOptionsPane` 初始默认旗标位掩码（`FUN_6f2e5de0` `push 0x648; call FUN_6f2e76b0`；
/// `0x600 LockTeams | 0x40 TeamsTogether | 0x8 MapVisibility=Default`；E-0321①）。
pub const ADV_OPT_DEFAULT_FLAGS: u32 = 0x0648;

/// `CAdvancedOptionsPane` 7 对控件运行态（`slot55` 绑定 / `FUN_6f2b4730` 使能 / `FUN_6f2c1510` 旗标打包；
/// E-0321①，勘正 E-0229⑤：`+0x198 = ObserversMenu`, `+0x19c = MapVisibilityMenu`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdvancedOptionsState {
    /// Pair 0: `LockTeamsCheckBox` (`+0x184` → bit `0x600`).
    pub lock_teams: bool,
    /// Pair 1: `TeamsTogetherCheckBox` (`+0x188` → bit `0x40`).
    pub teams_together: bool,
    /// Pair 2: `AdvSharedControlCheckBox` (`+0x18c` → bit `0x10000`).
    pub adv_shared_control: bool,
    /// Pair 3: `RandomRacesCheckBox` (`+0x190` → bit `0x40000`).
    pub random_races: bool,
    /// Pair 4: `RandomHeroCheckBox` (`+0x194` → bit `0x20000`).
    pub random_hero: bool,
    /// Pair 5: `ObserversMenu` (`+0x198`, `0→0x30 / 1→0x20 / 2→0x400000`).
    pub observers_menu: u32,
    /// Pair 6: `MapVisibilityMenu` (`+0x19c`, `0→0x8 / 1→0x1 / 2→0x2 / 3→0x4`).
    pub map_visibility_menu: u32,
    /// 7 对控件使能位（`FUN_6f2b4730(idx, enabled)`）。
    pub pair_enabled: [bool; 7],
}

impl Default for AdvancedOptionsState {
    fn default() -> Self {
        Self::from_flags(ADV_OPT_DEFAULT_FLAGS)
    }
}

impl AdvancedOptionsState {
    /// 从旗标位掩码反解 7 控件初值（对应 `FUN_6f2e5de0`→`FUN_6f2e76b0(0x648)`）。
    pub fn from_flags(flags: u32) -> Self {
        let observers_menu = if (flags & 0x0040_0000) != 0 {
            2
        } else if (flags & 0x30) == 0x20 {
            1
        } else {
            0
        };
        let map_visibility_menu = if (flags & 0x1) != 0 {
            1
        } else if (flags & 0x2) != 0 {
            2
        } else if (flags & 0x4) != 0 {
            3
        } else {
            0
        };
        Self {
            lock_teams: (flags & 0x0600) == 0x0600,
            teams_together: (flags & 0x0040) != 0,
            adv_shared_control: (flags & 0x0001_0000) != 0,
            random_races: (flags & 0x0004_0000) != 0,
            random_hero: (flags & 0x0002_0000) != 0,
            observers_menu,
            map_visibility_menu,
            pair_enabled: [true; 7],
        }
    }

    /// `CSkirmish::slot55`（`0x6f2bff14..0x6f2bff31`）初始化形：默认旗标 `0x648` 并禁用
    /// Pair 5（`Observers`）与 Pair 3（`RandomRaces`）。
    pub fn for_skirmish() -> Self {
        let mut s = Self::from_flags(ADV_OPT_DEFAULT_FLAGS);
        s.set_pair_enabled(5, false);
        s.set_pair_enabled(3, false);
        s
    }

    /// `CLocalMultiplayerCreate::slot55`（`0x6f2bda90`；E-0323③）初始化形：默认旗标 `0x648`、
    /// **零调用 `FUN_6f2b4730`，7 对控件全启用**（与 Skirmish 禁用 3/5 不同）。
    pub fn for_lm_create() -> Self {
        Self::from_flags(ADV_OPT_DEFAULT_FLAGS)
    }

    /// `FUN_6f2b4730(idx, enabled)`：成对设置 `(Label, Control)` 使能位，`idx >= 7` 越界早退。
    pub fn set_pair_enabled(&mut self, idx: usize, enabled: bool) -> bool {
        if let Some(slot) = self.pair_enabled.get_mut(idx) {
            *slot = enabled;
            true
        } else {
            false
        }
    }

    /// `FUN_6f2c1510` 旗标打包器（精确逐位复现 E-0321 Q1-E6..E9）。
    pub fn pack_flags(&self) -> u32 {
        let mut out = 0u32;
        if self.lock_teams {
            out |= 0x0600;
        }
        if self.teams_together {
            out |= 0x0040;
        }
        if self.adv_shared_control {
            out |= 0x0001_0000;
        }
        if self.random_races {
            out |= 0x0004_0000;
        }
        if self.random_hero {
            out |= 0x0002_0000;
        }
        match self.observers_menu {
            0 => out |= 0x0030,
            1 => out |= 0x0020,
            2 => out |= 0x0040_0000,
            _ => {}
        }
        match self.map_visibility_menu {
            0 => out |= 0x8,
            1 => out |= 0x1,
            2 => out |= 0x2,
            3 => out |= 0x4,
            _ => {}
        }
        out
    }
}

/// `CPlayerSlot::slot55`（`0x6f290c90`）10 帧精确名称与对象偏移（E-0321②）。
pub const PS_TEN_FRAME_NAMES: [(&str, u32); 10] = [
    ("DownloadValue", 0x19c),
    ("NameMenu", 0x1a0),
    ("RaceMenu", 0x1a4),
    ("TeamButton", 0x1a8),
    ("TeamButtonArrow", 0x1ac),
    ("TeamButtonTitle", 0x1b0),
    ("ColorButton", 0x1b4),
    ("ColorButtonValue", 0x1b8),
    ("ColorButtonArrow", 0x1bc),
    ("HandicapMenu", 0x1c0),
];

/// `rec[4] == 0x0c`（12）：观战/裁判特值哨兵（`FUN_6f29a690` / `FUN_6f29d1c0`；E-0321②）。
pub const TEAM_OBSERVER_SENTINEL: u8 = 0x0c;

/// `CTeamSetup` 9 字节槽记录带逐字段解码结果（`FUN_6f29a690`；E-0321②，闭 E-0277 未决③）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotRecord9B {
    /// `rec[0]`：玩家 id（在线名查询入参）。
    pub player_id: u8,
    /// `rec[1]`：下载进度百分比（`0xff=UNKNOWN`, `0xfe=ERROR`, `<100="%u"`, `>=100=""`；`FUN_6f29c5d0`）。
    pub download_percent: u8,
    /// `rec[2]`：槽状态（0=Open, 1=Closed, 2=Occupied）。
    pub slot_status: u8,
    /// `rec[3]`：是否电脑控制（0=人类, 1=电脑）。
    pub is_computer: u8,
    /// `rec[4]`：队伍号（`<team_count`，特值 `0x0c` = Observer/Referee；`FUN_6f29d1c0`）。
    pub team: u8,
    /// `rec[5]`：阵营颜色索引（`0..11`；`FUN_6f29c260`）。
    pub color: u8,
    /// `rec[6]`：种族位码（`1=Human, 2=Orc, 4=Undead, 8=NightElf, 0x20=Random, |0x40`；`FUN_6f29cd20`）。
    pub race: u8,
    /// `rec[7]`：AI 难度（0=Easy, 1=Normal, 2=Insane）。
    pub ai_difficulty: u8,
    /// `rec[8]`：残障百分比（50..=100；`FUN_6f29c670`）。
    pub handicap: u8,
}

impl SlotRecord9B {
    /// 从 9 字节原始槽记录解码（`idx*9` 带，E-0321②）。
    pub const fn decode(raw: [u8; 9]) -> Self {
        Self {
            player_id: raw[0],
            download_percent: raw[1],
            slot_status: raw[2],
            is_computer: raw[3],
            team: raw[4],
            color: raw[5],
            race: raw[6],
            ai_difficulty: raw[7],
            handicap: raw[8],
        }
    }

    /// 编码回 9 字节记录。
    pub const fn encode(self) -> [u8; 9] {
        [
            self.player_id,
            self.download_percent,
            self.slot_status,
            self.is_computer,
            self.team,
            self.color,
            self.race,
            self.ai_difficulty,
            self.handicap,
        ]
    }

    /// 是否观战/裁判槽（`rec[4] == 0x0c` 时 `FUN_6f29a690` 跳过 color/race/handicap setter，
    /// 走清隐三连 `FUN_6f29c2a0`/`FUN_6f29cde0`/`FUN_6f29c710`）。
    pub const fn is_observer_slot(self) -> bool {
        self.team == TEAM_OBSERVER_SENTINEL
    }
}

/// `FUN_6f29c5d0` 精化语义（E-0321②，精化 E-0277②）：实为 `DownloadValue (+0x19c)` setter。
/// 返回对应 UI 串表键或数字文本：`0xff→"FILEPROGRESS_UNKNOWN"`、`0xfe→"FILEPROGRESS_ERROR"`、
/// `<100→"%u"`、`>=100→""`。
pub fn format_download_progress(percent: u8) -> String {
    match percent {
        0xff => "FILEPROGRESS_UNKNOWN".to_string(),
        0xfe => "FILEPROGRESS_ERROR".to_string(),
        0..=99 => percent.to_string(),
        _ => String::new(),
    }
}

/// `FUN_6f29d1c0` 精化语义（E-0321②，精化 E-0277②）：实为 `TeamButtonTitle (+0x1b0)` setter。
/// `team == 0x0c` 返回 `Some("REFEREE" | "OBSERVER")`；`team < team_count` 返回 `Some("<team_word> <team+1>")`；
/// 其余越界忽略返回 `None`。
pub fn format_team_label(
    team: u8,
    team_count: u8,
    team_word: &str,
    is_referee: bool,
) -> Option<String> {
    if team == TEAM_OBSERVER_SENTINEL {
        return Some(if is_referee { "REFEREE" } else { "OBSERVER" }.to_string());
    }
    if team < team_count {
        Some(format!("{team_word} {}", team as u32 + 1))
    } else {
        None
    }
}

/// `FUN_6f29c260` 精化语义（E-0321②，精化 E-0277②）：实为 `ColorButtonValue (+0x1b8)` setter，仅 `<12` 合法。
pub const fn is_valid_color(color: u8) -> bool {
    color < 12
}

/// `FUN_6f29cd20` 精确菜单下标映射（`race & ~0x40` → `1→1 Human, 2→2 Orc, 8→3 NightElf, 4→4 Undead, else→0 Random`；E-0321 Q2-E5）。
pub const fn race_menu_index(race: u8) -> usize {
    match race & !0x40 {
        1 => 1,
        2 => 2,
        8 => 3,
        4 => 4,
        _ => 0,
    }
}

/// `FUN_6f29c670` 精确菜单下标映射（`100→0, 90..=99→1, 80..=89→2, 70..=79→3, 60..=69→4, _→5`；
/// E-0321 Q2-E6，精化 E-0277② `[60,69]→4, <60→5`）。
pub const fn handicap_menu_index(v: u8) -> usize {
    match v {
        100 => 0,
        90..=99 => 1,
        80..=89 => 2,
        70..=79 => 3,
        60..=69 => 4,
        _ => 5,
    }
}

/// `FUN_6f29eac0` 观战门下拉条目构造（E-0321②，闭 E-0277 未决④）：
/// 生成 `team_count` 项 `"<team_word> 1..=N"`，当 `has_obs == true` 时末尾追加 `"REFEREE"` 或 `"OBSERVER"`。
pub fn team_popup_entries(
    team_count: u8,
    team_word: &str,
    has_obs: bool,
    is_referee: bool,
) -> Vec<String> {
    let mut out = Vec::with_capacity(team_count as usize + usize::from(has_obs));
    for i in 0..team_count {
        out.push(format!("{team_word} {}", i as u32 + 1));
    }
    if has_obs {
        out.push(if is_referee { "REFEREE" } else { "OBSERVER" }.to_string());
    }
    out
}

pub use crate::glue::slot_perm::{
    player_slot_control_enabled, player_slot_control_mask, PlayerSlotControl, SlotPermissionContext,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glue::events::TEAM_SETUP_PAIRS;

    /// 选项序→race 位码定谳表（3→8 为关键锚——选项 3=Night Elf→位码 8）。
    #[test]
    fn race_option_table() {
        assert_eq!(race_code_of_option(1), 1);
        assert_eq!(race_code_of_option(2), 2);
        assert_eq!(race_code_of_option(3), 8, "选项 3→位码 8（定谳锚）");
        assert_eq!(race_code_of_option(4), 4);
        assert_eq!(race_code_of_option(0), RACE_RANDOM);
        assert_eq!(race_code_of_option(5), RACE_RANDOM, "default→0x20");
    }

    /// 残障选项表+档归并。
    #[test]
    fn handicap_tables() {
        assert_eq!(handicap_of_option(1), 90);
        assert_eq!(handicap_of_option(5), 50);
        assert_eq!(handicap_of_option(9), 100, "default→100");
        assert_eq!(handicap_tier(100), 100);
        assert_eq!(handicap_tier(95), 90);
        assert_eq!(handicap_tier(85), 80);
        assert_eq!(handicap_tier(75), 70);
        assert_eq!(handicap_tier(60), 0, "else 档");
    }

    /// 种族 setter 掩码门（0x40 扩展位屏蔽；非位码拒绝）。
    #[test]
    fn race_setter_mask() {
        let mut d = SlotDomain::default();
        assert!(d.set_race(1));
        assert!(d.set_race(0x41), "0x41&mask=1 过门");
        assert_eq!(d.race, 1);
        assert!(!d.set_race(3), "3 非位码拒绝");
        assert!(!d.set_race(0x20), "0x20 掩码后=0x20 非 {{1,2,4,8}} 拒绝");
    }

    /// 队伍 12 上限门。
    #[test]
    fn team_cap_gate() {
        let mut d = SlotDomain::default();
        assert!(d.set_team(11));
        assert!(!d.set_team(12), "team<0xc 门（12 拒绝）");
    }

    /// 颜色特值分类。
    #[test]
    fn color_specials() {
        assert_eq!(classify_color(0xff), ColorValue::SpecialFf);
        assert_eq!(classify_color(0xfe), ColorValue::SpecialFe);
        assert_eq!(classify_color(42), ColorValue::Player(42));
    }

    /// 行带 9B 步长+重建门+线性查行。
    #[test]
    fn row_band_shapes() {
        let mut band = RowBand::new(4);
        assert!(band.rebuild_rows_if_needed(), "+0x16c≠count→重建");
        assert!(!band.rebuild_rows_if_needed(), "已对齐不再重建");
        assert_eq!(band.records.len(), 4);
        assert!(band.row_op(3).is_some());
        assert!(band.row_op(4).is_none());
        assert_eq!(band.linear_find(7, &[3, 5, 7, 9]), Some(2));
        assert_eq!(band.linear_find(8, &[3, 5, 7, 9]), None);
    }

    /// PS case1 全序：同值无操作/异值双路。
    #[test]
    fn ps_race_select_paths() {
        let mut d = SlotDomain::default();
        d.set_race(1);
        assert_eq!(
            ps_race_select(&mut d, 1, TeamGate::Online),
            None,
            "==现值无操作"
        );
        assert_eq!(
            ps_race_select(&mut d, 3, TeamGate::Online),
            Some(DomainWrite::Online(0x6f28_6260)),
            "3→8 在线写"
        );
        assert_eq!(d.race, 8);
        assert_eq!(
            ps_race_select(&mut d, 4, TeamGate::Local),
            Some(DomainWrite::Local(0x6f28_6910))
        );
    }

    /// PS 槽55 装载序：在场门拦截/全序完成。
    #[test]
    fn ps_slot55_load_gate() {
        let mut st = PlayerSlotLoadState::default();
        let mut frames = [None; 10];
        assert!(!st.load(frames), "全缺席拦截");
        frames[0] = Some(0x1000);
        assert!(!st.load(frames), "九缺席拦截");
        for f in frames.iter_mut() {
            *f = Some(0x1000);
        }
        assert!(st.load(frames));
        assert_eq!(st.clear_passes, 12, "FUN_6f0be300(0x80)×12");
        assert!(st.flags_merged && st.events_registered && st.text_assembled);
    }

    /// 委托十对引用在库（events::TEAM_SETUP_PAIRS 零重录复核）。
    #[test]
    fn delegate_pairs_in_library() {
        assert_eq!(TEAM_SETUP_PAIRS.len(), 10);
        assert_eq!(TEAM_SETUP_PAIRS[3], (8, 3));
        assert_eq!(TEAM_SETUP_PAIRS[9], (4, 9));
    }

    /// TeamSetup case 表全覆盖（11 case）。
    #[test]
    fn teamsetup_case_table() {
        for c in 0..=0xb {
            assert!(teamsetup_case(c).is_some(), "case {c} 在表");
        }
        assert!(teamsetup_case(0xc).is_none());
        assert_eq!(teamsetup_case(6), Some(TeamSetupCase::SetTeam));
    }
}
