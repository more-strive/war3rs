//! 通用命令卡计划面（CMD-CARD-W 通用命令卡窗，2026-12-22；纯消费零新
//! REA job 零视觉判读）。
//!
//! # ① 定位
//!
//! 选中实体 → 命令卡十二格计划 [`plan_generic_cells`]（纯函数）：能力源
//! 装配→按钮域解析→格子分配→冲突裁决。消费方＝`bin/game_client/
//! command_card.rs::bind`（HUD 命令格绑定）＋点击/热键分发；与销售模块
//! 协作接口＝[`CardCell`]（Sell 变体走既有购买链，Ability 变体走订单
//! 下发链 `world_order::UnitOrder`）。
//!
//! # ② 证据锚（查库命中零重复取证）
//!
//! - **能力源域**：`uabi`（UnitAbilities/abilList）＋`uhab`（heroAbilList）
//!   ——MetaData 映射本窗机械读数（uabi Y89/uhab Y91；`.local/cmdcard-w`）
//!   ，查询单源＝`UnitObjDb::field_with_profile`（`abilityList` type→Str
//!   词法承载）。**脚本动态添加**＝`TickExecCore.spell_abilities`（E-0310
//!   S2 `Unit_AddAbility_core` 头插容器）经 `world_state::UnitAbilityFace`
//!   投影（显式输入）。
//! - **按钮域**：`abpx`/`abpy`（Profile/Buttonpos index 0/1；`"0,2"` 真档
//!   值形）→ 4 列×3 行域（`abpx` maxVal=3/`abpy` maxVal=2＝MetaData 真档
//!   读数＝E-0333 CMD-BAR-EV3 ctor 12 格同形）；`aart` 图标；`ahky` 热键。
//!   无图标或越界＝不显（Avul 真档缺席同形——能量圈零钮＝正确行为）。
//! - **订单域**：`aord`→Profile/Order 串→`ORDER_TABLE`（E-0310 Q4 真字节
//!   348 条）查 id；订单形状＝`KNOWN_FLAG_SITES`（E-0310 真字节旗标表）
//!   bit1（0x2=POINT）单源——`Some(true)`=点单 `UnitOrder::point_order`
//!   （0x11）、`Some(false)`=立即 `UnitOrder::Basic`（0x10·订单 id 域
//!   [+0x1c]＝E-0335 命令对象布局在档）；未注册订单＝`None`（引擎
//!   vt+0x308 取值器域＝U-S7 沿留）＝形状未证不派发（targs 词表与订单
//!   形状无映射——真档反证：Adef targs 非空而 Defend=立即开关、Amov
//!   targs=`_` 而 Move=点单，本窗机械读数）。
//! - **格子几何**＝`selection::COMMAND_CELLS`（ctor 4×3；行序自上而下、
//!   列序自左而右——[`selection::command_cell_rects`] 呈现/命中同源）。
//! - **学习门**＝E-0308 技能学习（SelectHeroSkill→等级；未学=0 不上卡）
//!   ——heroAbilList 项按运行期等级门（缺记录=0 级=不显）。
//!
//! # ③ 冲突裁决（任务令五：来源与优先级）
//!
//! 1. **销售格恒胜**：调用方先放销售格（`Sell` 变体占格）并把已占格序作
//!    `occupied` 传入——酒馆售表（E-0323 OPENING-A 单源）在通用刷新中
//!    不被覆盖。
//! 2. **通用能力按源序首者胜**：abilList→heroAbilList→运行期新增，同格
//!    先到先得、后续跳过（引擎同格双按钮注册序真值＝沿留；首者胜＝
//!    `spell::command_bar::OrderTypeTable`「首次注册者胜」同形承载）。
//! 3. **同列表内去重**：重复能力 id 只计一次（首现）。
//!
//! # ④ 显式未决/UNPROVEN 边界
//!
//! - 引擎能力枚举主链（选中→bar 读选中单位→能力枚举→按钮内容）＝R423
//!   沿留①——本面为**数据面等价承载**（E-0333 CMD-BAR-EV* 装配链五环在
//!   档；枚举序/同格冲突真值序沿留）。
//! - 运行期新增能力显隐门＝引擎 `UnitAddAbility` 初始等级/显隐语义
//!   （U-S 域沿留）——本面按非隐藏（`flags_20` bit5 清）承载，等级域
//!   显式输入原样透出。
//! - 学习面板（技能菜单）/物品命令（背包 6 格）不入本面（域沿留）。
//! - 内置移动命令由 `cmdbar_movement` 消费 CommandFunc/CommandStrings。

use super::selection::COMMAND_CELLS;
use crate::objability::AbilityObjDb;
use crate::objdb::{FieldValue, UnitObjDb};
use crate::objtxt::TxtObjectTable;
use crate::world_state::UnitAbilityFace;

/// 订单名→id（E-0310 Q4 静态表单源；首匹配）。
pub fn order_id_from_name(name: &str) -> Option<u32> {
    crate::world_runtime::spell::order_table::ORDER_TABLE
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, id)| *id)
}

/// 计划格（一格一变体；record＝HUD 绑定位型 `u32::from_be_bytes(id)`）。
#[derive(Debug, Clone, PartialEq)]
pub enum CardCell {
    /// 销售（酒馆售表项；点击/热键走既有购买链）。
    Sell {
        /// 可售单位 id（fourCC 大端位型）。
        unit_id: u32,
        /// 单位 txt 带图标路径（`Art` 键真档值；缺席=调用方 DefaultButton
        /// 兜底链）。
        art: Option<String>,
        /// 单位 `Hotkey` 键（txt Profile；键直读，色标解析归 tooltip 域）。
        hotkey: Option<u8>,
    },
    /// 通用能力按钮（点击/热键走订单下发链）。
    Ability(CardAbility),
    /// 引擎注册的命令，以订单 id 作为 HUD 绑定记录。
    Builtin {
        name: &'static str,
        order_id: u32,
        art: Option<String>,
        hotkey: Option<u8>,
    },
}

/// 通用能力按钮域。
#[derive(Debug, Clone, PartialEq)]
pub struct CardAbility {
    /// 能力 id（fourCC 大端位型——spell 域 `fourcc()` 同形）。
    pub id: u32,
    /// `aart` 图标路径（Some=真图标；计划内恒 Some——showable 门）。
    pub art: Option<String>,
    /// `ahky` 热键（单 ASCII 字母数字）。
    pub hotkey: Option<u8>,
    /// `aord`→订单 id（`ORDER_TABLE` 未命中=None＝零订单如实）。
    pub order_id: Option<u32>,
    /// 订单形状（`Some(true)`=点单 0x11／`Some(false)`=立即 0x10——
    /// **E-0310 `KNOWN_FLAG_SITES` 真字节旗标 bit1（0x2=POINT）单源**；
    /// `None`=未注册订单（引擎 vt+0x308 取值器域＝U-S7 沿留）＝形状未证
    /// 不派发——消费侧结构化不派发如实，不猜 targs 词表）。
    pub point_order: Option<bool>,
    /// 对象数据最大等级（`alev`）。
    pub levels: i32,
    /// 运行期等级（运行期记录存在=0-based+1；缺席=0——heroAbilList 门同源）。
    pub level: i32,
    /// 级 1 法力（`amcs` Cost1；展示域）。
    pub cost: Option<f32>,
    /// 级 1 冷却（`acdn` Cool1；展示域）。
    pub cooldown: Option<f32>,
    /// 能力源。
    pub source: CardSource,
}

/// 能力源（冲突裁决序＝枚举序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardSource {
    /// 单位对象数据 abilList。
    UnitAbilList,
    /// 单位对象数据 heroAbilList（学习门）。
    HeroAbilList,
    /// 脚本运行期新增（不在两数据列表）。
    RuntimeAdded,
}

impl CardCell {
    /// HUD 绑定记录位型（`bind_command_cells` 消费面）。
    pub fn record(&self) -> u32 {
        match self {
            CardCell::Sell { unit_id, .. } => *unit_id,
            CardCell::Ability(a) => a.id,
            CardCell::Builtin { order_id, .. } => *order_id,
        }
    }
    /// 图标路径（能力 `aart`／销售单位 `Art`；均缺席=None＝调用方兜底）。
    pub fn art(&self) -> Option<&str> {
        match self {
            CardCell::Sell { art, .. } | CardCell::Builtin { art, .. } => art.as_deref(),
            CardCell::Ability(a) => a.art.as_deref(),
        }
    }
    /// 热键字符。
    pub fn hotkey(&self) -> Option<u8> {
        match self {
            CardCell::Sell { hotkey, .. } | CardCell::Builtin { hotkey, .. } => *hotkey,
            CardCell::Ability(a) => a.hotkey,
        }
    }
}

/// E-0310: registered order flags determine whether the button arms a point order.
pub fn order_targets_point(order_id: u32) -> Option<bool> {
    use crate::world_runtime::spell::command_bar::{KNOWN_FLAG_SITES, ORDER_FLAG_POINT};
    KNOWN_FLAG_SITES
        .iter()
        .find(|(id, _)| *id == order_id)
        .map(|(_, flags)| flags & ORDER_FLAG_POINT != 0)
}

/// 逗号分隔 fourCC 列表解析（`abilList` 真档值形——`Sellunits` 同形分隔；
/// 空段跳过＝防御承载；非 4 字节段跳过）。
pub fn parse_fourcc_list(raw: &str) -> Vec<u32> {
    let mut out = Vec::new();
    for seg in raw.split(',') {
        let seg = seg.trim();
        let b = seg.as_bytes();
        if b.len() != 4 {
            continue;
        }
        out.push(u32::from_be_bytes([b[0], b[1], b[2], b[3]]));
    }
    out
}

/// 单位能力列表读（`uabi`/`uhab`；缺席＝空表如实）。值形＝逗号分隔
/// fourCC 串（真档 ncop=`Avul`/hfoo=`Adef,Aihn`/Hmbr heroAbilList=
/// `AHtc,AHtb,AHbh,AHav` 本窗读数）。uabi/uhab 走 SLK 带（Profile 虚表
/// 不参与——空表占位）。
fn unit_ability_lists(obj_id: &[u8; 4], db: &UnitObjDb) -> (Vec<u32>, Vec<u32>) {
    let read = |fourcc: u32| -> Vec<u32> {
        match db.field_with_profile(obj_id, fourcc, &TxtObjectTable::new()) {
            Ok(FieldValue::Str(b)) => std::str::from_utf8(&b)
                .map(parse_fourcc_list)
                .unwrap_or_default(),
            _ => Vec::new(),
        }
    };
    (
        read(u32::from_le_bytes(*b"uabi")),
        read(u32::from_le_bytes(*b"uhab")),
    )
}

/// 计划入参（命令格计划一次装配）。
pub struct CardPlanInput<'a> {
    /// 选中实体对象 id（fourCC 大端字节）。
    pub obj_id: &'a [u8; 4],
    /// 单位对象库（uabi/uhab 查询；None=空面如实）。
    pub unit_db: Option<&'a UnitObjDb>,
    /// 能力对象库（按钮域解析；None=通用段空）。
    pub ability_db: Option<&'a AbilityObjDb>,
    /// 能力 Profile txt（并档；None=通用段空）。
    pub ability_profile: Option<&'a TxtObjectTable>,
    /// 运行期能力投影（spell_abilities 面；缺记录=空面）。
    pub runtime: &'a [UnitAbilityFace],
}

/// 单能力入格裁决（源序逐项；首者胜占格）。
#[allow(clippy::too_many_arguments)]
fn try_place(
    db: &AbilityObjDb,
    profile: &TxtObjectTable,
    id: u32,
    source: CardSource,
    hero_gate: bool,
    runtime: &[UnitAbilityFace],
    taken: &mut Vec<usize>,
    seen: &mut Vec<u32>,
    plan: &mut Vec<(usize, CardCell)>,
) {
    if seen.contains(&id) {
        return;
    }
    seen.push(id);
    let bytes = id.to_be_bytes();
    let fields = db.card_fields(&bytes, profile);
    let order_id = fields.order_name.as_deref().and_then(order_id_from_name);
    let levels = fields.levels.unwrap_or(0);
    if !fields.showable() {
        return;
    }
    let face = runtime.iter().find(|f| f.id == id);
    let level = face.map(|f| f.level).unwrap_or(0);
    // 学习门：heroAbilList 项按运行期等级（缺记录=0=不显；E-0308 学习
    // 语义门）。abilList/运行期新增无门（非隐藏即显——模块头④注）。
    if hero_gate && level <= 0 {
        return;
    }
    if face.is_some_and(|f| f.hidden) {
        return;
    }
    let Some(cell) = fields.cell() else {
        return;
    };
    if cell >= COMMAND_CELLS || taken.contains(&cell) {
        return;
    }
    taken.push(cell);
    // 订单形状（E-0310 KNOWN_FLAG_SITES 真字节旗标 bit1 单源；未注册订单
    // ＝None 不派发——模块头④/字段注）。
    let point_order = order_id.and_then(order_targets_point);
    plan.push((
        cell,
        CardCell::Ability(CardAbility {
            id,
            art: fields.art,
            hotkey: fields.hotkey,
            order_id,
            point_order,
            levels,
            level,
            cost: fields.cost1,
            cooldown: fields.cool1,
            source,
        }),
    ));
}

/// 通用命令卡计划（纯函数）：`occupied`=销售已占格（先放恒胜）；通用
/// 能力按源序（abilList→heroAbilList→运行期新增）解析按钮域、`showable()`
/// 门、学习门、首者胜占格。返回**通用段**（按格升序；调用方与销售段
/// 拼装）。缺能力库/Profile＝空段如实。
pub fn plan_generic_cells(input: &CardPlanInput<'_>, occupied: &[usize]) -> Vec<(usize, CardCell)> {
    let mut plan: Vec<(usize, CardCell)> = Vec::new();
    let (Some(db), Some(profile)) = (input.ability_db, input.ability_profile) else {
        return plan;
    };
    let mut taken: Vec<usize> = occupied.to_vec();
    let mut seen: Vec<u32> = Vec::new();
    let (abil_list, hero_list) = match input.unit_db {
        Some(unit_db) => unit_ability_lists(input.obj_id, unit_db),
        None => (Vec::new(), Vec::new()),
    };
    for &id in &abil_list {
        try_place(
            db,
            profile,
            id,
            CardSource::UnitAbilList,
            false,
            input.runtime,
            &mut taken,
            &mut seen,
            &mut plan,
        );
    }
    for &id in &hero_list {
        try_place(
            db,
            profile,
            id,
            CardSource::HeroAbilList,
            true,
            input.runtime,
            &mut taken,
            &mut seen,
            &mut plan,
        );
    }
    for face in input.runtime {
        let in_data = abil_list.contains(&face.id) || hero_list.contains(&face.id);
        if in_data {
            continue;
        }
        try_place(
            db,
            profile,
            face.id,
            CardSource::RuntimeAdded,
            false,
            input.runtime,
            &mut taken,
            &mut seen,
            &mut plan,
        );
    }
    plan.sort_by_key(|(cell, _)| *cell);
    plan
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::objability::{split_profile_elements, AbilityCardFields};

    /// fourCC 列表解析（真档值形）。
    #[test]
    fn parses_fourcc_lists() {
        assert_eq!(
            parse_fourcc_list("Avul"),
            vec![u32::from_be_bytes(*b"Avul")]
        );
        let v = parse_fourcc_list("Adef,Aihn");
        assert_eq!(v.len(), 2);
        assert_eq!(v[1], u32::from_be_bytes(*b"Aihn"));
        // 空串/空段/短段跳过。
        assert!(parse_fourcc_list("").is_empty());
        assert_eq!(parse_fourcc_list("Abc,,Ab").len(), 0);
    }

    /// 格子域门（showable/cell 与 4×3 域）。
    #[test]
    fn fields_cell_domain() {
        let mut f = AbilityCardFields {
            art: Some("x.blp".into()),
            button: Some((3, 2)),
            ..Default::default()
        };
        assert_eq!(f.cell(), Some(11));
        f.button = Some((4, 0));
        assert!(!f.showable(), "x 越界");
        f.button = Some((0, 3));
        assert!(!f.showable(), "y 越界");
        f.button = Some((0, 0));
        f.art = None;
        assert!(!f.showable(), "无图标");
    }

    /// 目标型门（targs 词表真档值形）。
    #[test]
    fn fields_targets_gate() {
        let mut f = AbilityCardFields::default();
        assert!(!f.has_targets(), "缺席=无目标");
        f.targs1 = Some("_".into());
        assert!(!f.has_targets(), "占位下划线");
        f.targs1 = Some("air,ground,enemy,neutral".into());
        assert!(f.has_targets());
    }

    /// 引号感知逗号拆分（真档 Ubertip 值形：引号内逗号不拆）。
    #[test]
    fn splits_quoted_elements() {
        let v = split_profile_elements(r#"a,"b,c",d"#);
        assert_eq!(v, vec!["a", "\"b,c\"", "d"]);
        let tip = split_profile_elements("Thunder |cffffcc00C|rlap - [|cffffcc00Level 1|r],T2,T3");
        assert_eq!(tip.len(), 3);
    }

    /// 订单名查 id（静态单源锚值——E-0310 登记钉）。
    #[test]
    fn order_ids_resolve() {
        assert_eq!(order_id_from_name("defend"), Some(0xD0057));
        assert_eq!(order_id_from_name("thunderclap"), Some(0xD0080));
        assert_eq!(order_id_from_name("move"), Some(0xD0012));
        assert_eq!(order_id_from_name("no_such_order"), None);
    }
}
