//! 玩家域（身份/经济/结盟/槽位——玩家 16 槽的数据面）。
//!
//! 第十八刀。选型是全量普查驱动的：真图剩余桩面按密度排，
//! 玩家域合计 ~1100 调用（SetPlayerAbilityAvailable×468 / SetPlayerState×178 /
//! IsUnitEnemy×166 / IsUnitAlly×143 / GetPlayerState×122 / SetPlayerAlliance×91 /
//! ConvertPlayerColor×74 / IsPlayerAlly×63 / SetPlayerTeam×58 …）且**全 VM 侧零
//! sim 依赖**——出兵验收（"模式选择/出兵"）的最后一环：DotA 开局即
//! `SetPlayerState(GOLD, 4375/人数)`（war3map.j:8438），对局判据半数是
//! IsUnitEnemy/Ally。
//!
//! 第二十七刀（ADR-0009 落地）：GetLocalPlayer **规范视点槽**——单份规范
//! VM 里它返回宿主注入的固定槽（`Interp::set_local_player`，默认 0，越界
//! 钳 15），是初始化参数而非运行态：不进逐 tick 世界哈希（同 RNG 种子
//! 纪律），换视点 = 换初始化参数的另一次规范执行。普查实证 war3map.j
//! 319 处用法全在 UI 面 + 43 处宿主同步门（==WO），零模拟态喂入——定界
//! 全文见 docs/adr/0009。
//!
//! 语义锁（语料实证，patch_common.j）：
//! - 四个 Convert 族签名：ConvertPlayerState(:104)/ConvertAllianceType(:100)/
//!   ConvertPlayerColor(:127)/ConvertPlayerSlotState(:128)——玩家域常量
//!   （PLAYER_STATE_* 18 个 :381-404、ALLIANCE_* 10 个 :195-204、
//!   PLAYER_COLOR_* 12 个 :170-181、SLOT_STATE 3 个 :353-355）零特判全真；
//! - SetPlayerState/GetPlayerState 整数状态槽；SetPlayerAlliance/
//!   GetPlayerAlliance 有向旗标（source→other×码）。
//!
//! **假设而非实证**（记此处待定案，待探针地图定案）：
//! - **Convert 族 memo（同码同柄）**：与 events 域 fresh+记账不同——本域
//!   getter（GetPlayerColor/GetPlayerSlotState）要回**常量句柄本体**，
//!   `GetPlayerColor(p) == PLAYER_COLOR_BLUE` 惯用法才成立；
//! - ally 判据 = `自身 || source 对 target 的 ALLIANCE_PASSIVE(0) 位`
//!   （方向：视角玩家→对方，社区共识；真图主矩阵 war3map.j:8374-8405 对
//!   全 12 玩家铺满 PASSIVE 位，纯旗标模型对 DotA 成立）；IsPlayerEnemy/
//!   IsUnitEnemy 为其否定；
//! - 默认值：team 0、color=槽号、name="Player N"、slot_state=PLAYING(1)、
//!   states 全 0（DotA 读 `GetPlayerState(OBSERVER)!=0` 走非观察者分支，
//!   war3map.j:8323——零值恰合 12 人局）；
//! - SetPlayerAbilityAvailable 写侧记账（1.26 无 getter，M5 技能门接线时
//!   消费）；状态码表 0..=16 与 25（:381-404），越界读 0 写弃；
//! - slot_state 无 native 写入面（引擎内部态）——宿主注入面已备（2.6）：
//!   `Interp::set_player_slot_state`（PLAYER_SLOT_STATE 码 0..=2；初始化
//!   参数/会话事件纪律，不进 tick 哈希，越界槽 no-op）；GetPlayerId 同批
//!   出桩（回槽号，坏柄 → 0——零值桩时代恒 0，全图玩家身份归一）。

use std::collections::HashMap;
use std::rc::Rc;

use crate::value::{Handle, Value, PLAYER_BASE};
use crate::ExecError;

/// 玩家槽数（句柄 PLAYER_BASE..=PLAYER_BASE+15）
const PLAYERS: usize = super::PLAYER_SLOTS;
/// PLAYER_STATE 码表上界（码 0..=16 与 25，:381-404）
const STATE_CODES: usize = 26;
/// ALLIANCE 码数（ALLIANCE_PASSIVE..SHARED_VISION_FORCED = 0..=9，:195-204）
const ALLIANCE_CODES: usize = 10;
/// PASSIVE 位 = IsPlayerAlly 判据位
const ALLIANCE_PASSIVE: usize = 0;
/// 槽位状态默认 PLAYING（:354）
const SLOT_PLAYING: i32 = 1;
/// 控制器默认 USER（common.j:286-291 的 0 值）
const CONTROL_USER: i32 = 0;

pub(crate) struct PlayerSlot {
    team: i32,
    color: i32,
    name: Rc<str>,
    slot_state: i32,
    /// 控制器码（MapControl：0=USER..5=NONE，common.j:286-291）——
    /// 默认 USER；2.6 真值（会话槽推导）后续经宿主面接入
    controller: i32,
    /// 整数状态槽（GOLD=1/LUMBER=2/OBSERVER=11/…）
    states: [i32; STATE_CODES],
    /// 技能可用性写侧记账（abilid, avail）——无 getter，M5 消费
    abilities: Vec<(i32, bool)>,
    /// 科技上限（techid → max——SetPlayerTechMaxAllowed 写侧记账；
    /// 未设 = 0 假设档，-1 无限哨兵原样记账不特判）
    tech_max: Vec<(i32, i32)>,
    /// 已研究等级（techid → level——Add 累加/Set 直写，Count 读回）
    tech_researched: Vec<(i32, i32)>,
}

/// 玩家槽位状态（宿主注入面，2.6：会话开局布局 → GetPlayerSlotState
/// 真值；码 = ConvertPlayerSlotState 实参，common.j:353-355）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotState {
    Empty,
    Playing,
    Left,
}

impl SlotState {
    pub fn code(self) -> i32 {
        match self {
            SlotState::Empty => 0,
            SlotState::Playing => 1,
            SlotState::Left => 2,
        }
    }

    /// 码→枚举（宿主读回面，2.6 收官）：会话台账（w3server SessionSlots）
    /// 的 i32 码换算进本枚举再经 `set_player_slot_state` 注入。未知码钳
    /// 默认 Playing——与未注入默认同答（宿主喂怪码得到可预期值，不特判）
    pub fn from_code(code: i32) -> Self {
        match code {
            0 => SlotState::Empty,
            2 => SlotState::Left,
            _ => SlotState::Playing,
        }
    }
}

/// 玩家控制器（宿主注入面，2.6；码 = ConvertMapControl 实参，
/// common.j:286-291）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerControl {
    User,
    Computer,
    Rescuable,
    Neutral,
    Creep,
    None,
}

impl PlayerControl {
    pub fn code(self) -> i32 {
        match self {
            PlayerControl::User => 0,
            PlayerControl::Computer => 1,
            PlayerControl::Rescuable => 2,
            PlayerControl::Neutral => 3,
            PlayerControl::Creep => 4,
            PlayerControl::None => 5,
        }
    }

    /// 码→枚举（宿主读回面，2.6 收官）：同 [`SlotState::from_code`]——
    /// 未知码钳默认 User（与未注入默认同答）
    pub fn from_code(code: i32) -> Self {
        match code {
            1 => PlayerControl::Computer,
            2 => PlayerControl::Rescuable,
            3 => PlayerControl::Neutral,
            4 => PlayerControl::Creep,
            5 => PlayerControl::None,
            _ => PlayerControl::User,
        }
    }
}

/// 玩家表：16 槽身位 + 有向结盟矩阵 + Convert 族 memo。
/// 全 HashMap 只做单键读写，永不迭代（确定性纪律）
pub(crate) struct PlayerTable {
    slots: Vec<PlayerSlot>,
    /// [source][target][alliance 码] 有向旗标，默认全 false
    alliances: Vec<[[bool; ALLIANCE_CODES]; PLAYERS]>,
    /// 规范视点槽（ADR-0009）：GetLocalPlayer 的答案——初始化参数，
    /// 不进逐 tick 世界哈希（同 RNG 种子纪律）
    local: usize,
    /// Convert 族 memo：码→柄（同码同柄，== 惯用法）与反查柄→码
    state_h: HashMap<i32, u32>,
    state_c: HashMap<u32, i32>,
    alliance_h: HashMap<i32, u32>,
    alliance_c: HashMap<u32, i32>,
    color_h: HashMap<i32, u32>,
    color_c: HashMap<u32, i32>,
    slot_h: HashMap<i32, u32>,
    control_h: HashMap<i32, u32>,
    control_c: HashMap<u32, i32>,
}

impl PlayerTable {
    pub(crate) fn ability_available(&self, player: Handle, ability: i32) -> bool {
        self.slot_of(player).is_some_and(|s| {
            self.slots[s]
                .abilities
                .iter()
                .find(|(a, _)| *a == ability)
                .is_none_or(|(_, available)| *available)
        })
    }
    pub(crate) fn new() -> Self {
        let slots = (0..PLAYERS as i32)
            .map(|i| PlayerSlot {
                team: 0,
                color: i,
                name: Rc::from(format!("Player {i}").as_str()),
                slot_state: SLOT_PLAYING,
                controller: CONTROL_USER,
                states: [0; STATE_CODES],
                abilities: Vec::new(),
                tech_max: Vec::new(),
                tech_researched: Vec::new(),
            })
            .collect();
        Self {
            slots,
            alliances: vec![[[false; ALLIANCE_CODES]; PLAYERS]; PLAYERS],
            local: 0,
            state_h: HashMap::new(),
            state_c: HashMap::new(),
            alliance_h: HashMap::new(),
            alliance_c: HashMap::new(),
            color_h: HashMap::new(),
            color_c: HashMap::new(),
            slot_h: HashMap::new(),
            control_h: HashMap::new(),
            control_c: HashMap::new(),
        }
    }

    /// 宿主注入规范视点槽（ADR-0009）：越界钳到末位有效槽
    pub(crate) fn set_local(&mut self, slot: usize) {
        self.local = slot.min(PLAYERS - 1);
    }

    /// 宿主注入槽位状态真值（2.6）：越界槽 no-op；码原样入表
    /// （PLAYER_SLOT_STATE_* 0..=2，GetPlayerSlotState 的 memo 对任意码
    /// 都产常量句柄——宿主喂怪码时会得到稳定可 == 的新柄，不特判）
    pub(crate) fn set_slot_state(&mut self, slot: usize, state: i32) {
        if slot < PLAYERS {
            self.slots[slot].slot_state = state;
        }
    }

    /// 控制器真值注入（2.6 宿主面，五十六刀 controller 字段的写入口）：
    /// 越界槽 no-op；码原样入表（ConvertMapControl memo 对任意码稳定）
    pub(crate) fn set_controller(&mut self, slot: usize, code: i32) {
        if slot < PLAYERS {
            self.slots[slot].controller = code;
        }
    }

    /// 槽位状态码读回（宿主观测面，2.6 收官；越界槽答默认 PLAYING）
    pub(crate) fn slot_state_code(&self, slot: usize) -> i32 {
        self.slots.get(slot).map_or(SLOT_PLAYING, |s| s.slot_state)
    }

    /// 控制器码读回（宿主观测面，2.6 收官——SetPlayerController 写侧
    /// 回灌的观测点；越界槽答默认 USER）
    pub(crate) fn controller_code(&self, slot: usize) -> i32 {
        self.slots.get(slot).map_or(CONTROL_USER, |s| s.controller)
    }

    /// 槽号（越界/非玩家柄 → None）
    /// 玩家金币读（GOLD 槽[码 1]——引擎购买的查扣面；无此玩家 None）。
    /// 单源在 [`Self::resources_of_slot`]（W5 资源下行后金读与四元读同表）
    pub(crate) fn gold_of(&self, p: Handle) -> Option<i32> {
        self.slot_of(p)
            .and_then(|s| self.resources_of_slot(s).map(|(gold, ..)| gold))
    }

    /// 玩家资源四元读（W5 资源下行数据链）：槽 → (金, 木, 用粮, 粮仓)。
    /// PlayerState 码 1/2/3/4 同表（引擎购买、脚本赏金与 `SetPlayerState`
    /// 的合成观测面）；越界槽如实 None
    pub(crate) fn resources_of_slot(&self, slot: usize) -> Option<(i32, i32, i32, i32)> {
        const GOLD: usize = 1;
        const LUMBER: usize = 2;
        const FOOD_USED: usize = 3;
        const FOOD_CAP: usize = 4;
        let s = self.slots.get(slot)?;
        Some((
            s.states[GOLD],
            s.states[LUMBER],
            s.states[FOOD_USED],
            s.states[FOOD_CAP],
        ))
    }

    /// 玩家金币增减（负数扣；引擎购买与脚本赏金共用）
    pub(crate) fn adjust_gold(&mut self, p: Handle, delta: i32) {
        const GOLD: usize = 1;
        if let Some(s) = self.slot_of(p) {
            self.slots[s].states[GOLD] += delta;
        }
    }

    pub(crate) fn slot_of(&self, p: Handle) -> Option<usize> {
        (p.0 >= PLAYER_BASE)
            .then(|| (p.0 - PLAYER_BASE) as usize)
            .filter(|&i| i < PLAYERS)
    }

    /// Convert memo 查询
    pub(crate) fn memo_of(&self, fam: &str, code: i32) -> Option<Handle> {
        let m = match fam {
            "PlayerState" => &self.state_h,
            "AllianceType" => &self.alliance_h,
            "PlayerColor" => &self.color_h,
            "MapControl" => &self.control_h,
            _ => &self.slot_h,
        };
        m.get(&code).map(|&h| Handle(h))
    }

    /// Convert memo 写入（新柄双向记账）
    pub(crate) fn memo_put(&mut self, fam: &str, code: i32, h: Handle) {
        match fam {
            "PlayerState" => {
                self.state_h.insert(code, h.0);
                self.state_c.insert(h.0, code);
            }
            "AllianceType" => {
                self.alliance_h.insert(code, h.0);
                self.alliance_c.insert(h.0, code);
            }
            "PlayerColor" => {
                self.color_h.insert(code, h.0);
                self.color_c.insert(h.0, code);
            }
            "MapControl" => {
                self.control_h.insert(code, h.0);
                self.control_c.insert(h.0, code);
            }
            _ => {
                self.slot_h.insert(code, h.0);
            }
        }
    }

    /// Convert 反查：柄→码（参数解码）
    fn code_of(&self, fam: &str, h: Handle) -> Option<i32> {
        let m = match fam {
            "PlayerState" => &self.state_c,
            "AllianceType" => &self.alliance_c,
            "MapControl" => &self.control_c,
            _ => &self.color_c,
        };
        m.get(&h.0).copied()
    }

    /// ally 判据：自身 || source→target 的 PASSIVE 位
    pub(crate) fn is_ally(&self, source: Handle, target: Handle) -> bool {
        match (self.slot_of(source), self.slot_of(target)) {
            (Some(s), Some(t)) => s == t || self.alliances[s][t][ALLIANCE_PASSIVE],
            _ => false,
        }
    }
}

impl crate::Interp<'_> {
    /// ADR-0009 规范 UI 的收件槽；不可据此推断其他玩家的本地 UI。
    pub fn local_player_slot(&self) -> u8 {
        self.players.local as u8
    }
}

impl Default for PlayerTable {
    fn default() -> Self {
        Self::new()
    }
}

/// 命中玩家域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    // 整参直取 Value::Int——as_num() 经 f32 会吞大整数低位（SetPlayer-
    // AbilityAvailable 的 fourcc 能力码是实害点；第三十二刀批量修正）
    let int = |i: usize| match args.get(i) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    };
    let r = |v: Value| Some(Ok(v));
    match name {
        // —— Convert 族（memo：同码同柄，getter 回常量本体）——
        "ConvertPlayerState"
        | "ConvertAllianceType"
        | "ConvertPlayerColor"
        | "ConvertPlayerSlotState"
        | "ConvertMapControl" => {
            let code = int(0);
            let fam = &name["Convert".len()..];
            let h = match it.players.memo_of(fam, code) {
                Some(h) => h,
                None => {
                    let h = it.alloc_handle();
                    it.players.memo_put(fam, code, h);
                    h
                }
            };
            r(Value::Handle(h))
        }
        // —— 状态槽（整数值；越界码读 0 写弃）——
        "GetPlayerState" => {
            let code = handle(1).and_then(|h| it.players.code_of("PlayerState", h));
            let v = match (handle(0), code) {
                (Some(p), Some(c)) if c >= 0 && (c as usize) < STATE_CODES => it
                    .players
                    .slot_of(p)
                    .map_or(0, |s| it.players.slots[s].states[c as usize]),
                _ => 0,
            };
            r(Value::Int(v))
        }
        "SetPlayerState" => {
            if let (Some(p), Some(c)) = (
                handle(0),
                handle(1).and_then(|h| it.players.code_of("PlayerState", h)),
            ) {
                if c >= 0 && (c as usize) < STATE_CODES {
                    if let Some(s) = it.players.slot_of(p) {
                        it.players.slots[s].states[c as usize] = int(2);
                    }
                }
            }
            r(Value::Null)
        }
        // —— 结盟（有向旗标 source→target×码）——
        "GetPlayerAlliance" => {
            let code = handle(2).and_then(|h| it.players.code_of("AllianceType", h));
            let v = match (handle(0), handle(1), code) {
                (Some(s), Some(o), Some(c)) if c >= 0 && (c as usize) < ALLIANCE_CODES => it
                    .players
                    .slot_of(s)
                    .zip(it.players.slot_of(o))
                    .is_some_and(|(a, b)| it.players.alliances[a][b][c as usize]),
                _ => false,
            };
            r(Value::Bool(v))
        }
        "SetPlayerAlliance" => {
            if let (Some(s), Some(o), Some(c)) = (
                handle(0),
                handle(1),
                handle(2).and_then(|h| it.players.code_of("AllianceType", h)),
            ) {
                if c >= 0 && (c as usize) < ALLIANCE_CODES {
                    if let Some((a, b)) = it.players.slot_of(s).zip(it.players.slot_of(o)) {
                        it.players.alliances[a][b][c as usize] =
                            args.get(3).is_some_and(Value::as_bool);
                    }
                }
            }
            r(Value::Null)
        }
        // —— 关系判据（ally = 自身 || PASSIVE 位；enemy 为否定）——
        "IsPlayerAlly" => r(Value::Bool(match (handle(0), handle(1)) {
            (Some(a), Some(b)) => it.players.is_ally(a, b),
            _ => false,
        })),
        "IsPlayerEnemy" => r(Value::Bool(match (handle(0), handle(1)) {
            (Some(a), Some(b)) => !it.players.is_ally(a, b),
            _ => true,
        })),
        "IsUnitAlly" => r(Value::Bool(match (handle(0), handle(1)) {
            (Some(u), Some(p)) => it
                .units
                .get(u)
                .is_some_and(|un| it.players.is_ally(un.owner, p)),
            _ => false,
        })),
        "IsUnitEnemy" => r(Value::Bool(match (handle(0), handle(1)) {
            (Some(u), Some(p)) => it
                .units
                .get(u)
                .is_none_or(|un| !it.players.is_ally(un.owner, p)),
            _ => true,
        })),
        // —— 视点（ADR-0009 规范视点槽：宿主注入、默认槽 0、稳定柄）——
        "GetLocalPlayer" => r(Value::Handle(Handle(PLAYER_BASE + it.players.local as u32))),
        // —— 队伍 / 颜色 / 名字 / 槽位 ——
        "GetPlayerId" => r(Value::Int(
            handle(0)
                .and_then(|p| it.players.slot_of(p))
                .map_or(0, |s| s as i32),
        )),
        "GetPlayerTeam" => r(Value::Int(
            handle(0)
                .and_then(|p| it.players.slot_of(p))
                .map_or(0, |s| it.players.slots[s].team),
        )),
        "SetPlayerTeam" => {
            if let Some(s) = handle(0).and_then(|p| it.players.slot_of(p)) {
                it.players.slots[s].team = int(1);
            }
            r(Value::Null)
        }
        "GetPlayerColor" => {
            let code = handle(0)
                .and_then(|p| it.players.slot_of(p))
                .map_or(0, |s| it.players.slots[s].color);
            let h = match it.players.memo_of("PlayerColor", code) {
                Some(h) => h,
                None => {
                    let h = it.alloc_handle();
                    it.players.memo_put("PlayerColor", code, h);
                    h
                }
            };
            r(Value::Handle(h))
        }
        "SetPlayerColor" => {
            if let Some(s) = handle(0).and_then(|p| it.players.slot_of(p)) {
                let code = handle(1).and_then(|h| it.players.code_of("PlayerColor", h));
                if let Some(c) = code {
                    it.players.slots[s].color = c;
                }
            }
            r(Value::Null)
        }
        "GetPlayerSlotState" => {
            let code = handle(0)
                .and_then(|p| it.players.slot_of(p))
                .map_or(SLOT_PLAYING, |s| it.players.slots[s].slot_state);
            let h = match it.players.memo_of("PlayerSlotState", code) {
                Some(h) => h,
                None => {
                    let h = it.alloc_handle();
                    it.players.memo_put("PlayerSlotState", code, h);
                    h
                }
            };
            r(Value::Handle(h))
        }
        "GetPlayerName" => {
            let n = handle(0)
                .and_then(|p| it.players.slot_of(p))
                .map_or_else(|| Rc::from(""), |s| it.players.slots[s].name.clone());
            r(Value::Str(n))
        }
        // —— 控制器（2.6 第一砖，五十六刀）：memo 回常量本体——
        // `GetPlayerController(p) == MAP_CONTROL_USER` 惯用法由此成立
        // （默认 USER；null/越界玩家答 USER 同防御值）
        "GetPlayerController" => {
            let code = handle(0)
                .and_then(|p| it.players.slot_of(p))
                .map_or(0, |s| it.players.slots[s].controller);
            let h = match it.players.memo_of("MapControl", code) {
                Some(h) => h,
                None => {
                    let h = it.alloc_handle();
                    it.players.memo_put("MapControl", code, h);
                    h
                }
            };
            r(Value::Handle(h))
        }
        "SetPlayerController" => {
            if let Some(s) = handle(0).and_then(|p| it.players.slot_of(p)) {
                if let Some(c) = handle(1).and_then(|h| it.players.code_of("MapControl", h)) {
                    it.players.slots[s].controller = c;
                }
            }
            r(Value::Null)
        }
        "SetPlayerName" => {
            if let Some(s) = handle(0).and_then(|p| it.players.slot_of(p)) {
                if let Some(Value::Str(n)) = args.get(1) {
                    it.players.slots[s].name = n.clone();
                }
            }
            r(Value::Null)
        }
        // —— 技能可用性（写侧记账，无 getter，M5 消费）——
        "SetPlayerAbilityAvailable" => {
            if let Some(s) = handle(0).and_then(|p| it.players.slot_of(p)) {
                let abil = int(1);
                let avail = args.get(2).is_some_and(Value::as_bool);
                let slot = &mut it.players.slots[s];
                match slot.abilities.iter_mut().find(|(a, _)| *a == abil) {
                    Some(e) => e.1 = avail,
                    None => slot.abilities.push((abil, avail)),
                }
            }
            r(Value::Null)
        }
        // —— 科技族（constant native 六件，生效版探针实证；specificonly
        // 假设档忽略——通族折算未接记源码；坏柄 setter 空转/答默认）——
        "SetPlayerTechMaxAllowed" => {
            if let Some(s) = handle(0).and_then(|p| it.players.slot_of(p)) {
                let (tech, max) = (int(1), int(2));
                let slot = &mut it.players.slots[s];
                match slot.tech_max.iter_mut().find(|(t, _)| *t == tech) {
                    Some(e) => e.1 = max,
                    None => slot.tech_max.push((tech, max)),
                }
            }
            r(Value::Null)
        }
        "GetPlayerTechMaxAllowed" => r(Value::Int(
            handle(0)
                .and_then(|p| it.players.slot_of(p))
                .and_then(|s| {
                    it.players.slots[s]
                        .tech_max
                        .iter()
                        .find(|(t, _)| *t == int(1))
                })
                .map_or(0, |(_, m)| *m), // 未设答 0（假设档记源码）
        )),
        "AddPlayerTechResearched" => {
            if let Some(s) = handle(0).and_then(|p| it.players.slot_of(p)) {
                let (tech, add) = (int(1), int(2).max(0));
                let slot = &mut it.players.slots[s];
                match slot.tech_researched.iter_mut().find(|(t, _)| *t == tech) {
                    Some(e) => e.1 += add,
                    None => slot.tech_researched.push((tech, add)),
                }
            }
            r(Value::Null)
        }
        "SetPlayerTechResearched" => {
            if let Some(s) = handle(0).and_then(|p| it.players.slot_of(p)) {
                let (tech, lvl) = (int(1), int(2).max(0));
                let slot = &mut it.players.slots[s];
                match slot.tech_researched.iter_mut().find(|(t, _)| *t == tech) {
                    Some(e) => e.1 = lvl,
                    None => slot.tech_researched.push((tech, lvl)),
                }
            }
            r(Value::Null)
        }
        "GetPlayerTechResearched" => r(Value::Bool(
            handle(0)
                .and_then(|p| it.players.slot_of(p))
                .is_some_and(|s| {
                    it.players.slots[s]
                        .tech_researched
                        .iter()
                        .any(|(t, l)| *t == int(1) && *l > 0)
                }),
        )),
        "GetPlayerTechCount" => r(Value::Int(
            handle(0)
                .and_then(|p| it.players.slot_of(p))
                .and_then(|s| {
                    it.players.slots[s]
                        .tech_researched
                        .iter()
                        .find(|(t, _)| *t == int(1))
                })
                .map_or(0, |(_, l)| *l),
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
