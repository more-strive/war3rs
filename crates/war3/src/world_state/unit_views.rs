//! 从脚本执行域投影单位实例、状态、属性和能力。

use std::collections::BTreeMap;

use crate::script_runtime::tick_exec::TickExecCore;
use crate::world_entities::EntityId;

/// 当前执行域已记录的单位状态。缺少的字段与真实零值分开承载。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct UnitVitals {
    pub life: Option<f32>,
    pub max_life: Option<f32>,
    pub mana: Option<f32>,
    pub max_mana: Option<f32>,
}

/// 单位运行期能力投影行（CMD-CARD-W 2026-12-22；`spell_abilities` 活记录
/// 单行——`CAbility` 面最小承载，命令卡计划消费）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitAbilityFace {
    /// 能力 id（fourCC 大端位型——spell 域 `fourcc()` 同形）。
    pub id: u32,
    /// 运行期等级（0-based+1＝`GetUnitAbilityLevel` 口径）。
    pub level: i32,
    /// 隐藏位（`flags_20` bit5 清零＝非隐藏；`ABIL_FLAG_HIDDEN_SRC`）。
    pub hidden: bool,
}

/// 投影单位运行期能力面（`TickExecCore` 活记录现算——链表序；先例=
/// `script_units_face` 同窗现算口径）。缺容器记录=空面；隐藏位=
/// `flags_20` bit5（E-0310 `ABIL_FLAG_HIDDEN_SRC`）；等级=`get_level`+1。
pub fn unit_abilities_face(core: &TickExecCore, handle: i32) -> Vec<UnitAbilityFace> {
    core.spell_abilities_of(handle)
        .map(|entry| {
            entry
                .list
                .iter()
                .map(|abil| UnitAbilityFace {
                    id: abil.id_34,
                    level: crate::world_runtime::spell::ability::get_level(Some(abil)),
                    hidden: abil.flags_20
                        & crate::world_runtime::spell::ability::ABIL_FLAG_HIDDEN_SRC
                        != 0,
                })
                .collect()
        })
        .unwrap_or_default()
}

impl UnitVitals {
    pub(crate) fn from_states(states: &BTreeMap<i32, f32>) -> Option<Self> {
        let get = |id| states.get(&id).copied().filter(|value| value.is_finite());
        let values = Self {
            life: get(0),
            max_life: get(1),
            mana: get(2),
            max_mana: get(3),
        };
        (values != Self::default()).then_some(values)
    }
}

/// 选中单位运行期属性面（SELINFO-PORTRAIT-W，2026-12-21；HUD 消费投影——
/// 先例=`selected_unit_vitals` 同窗供域）。
///
/// 值源＝脚本车道活记录：无敌/名字覆写＝`unit_attrs` 记录域（E-0318 U4
/// `SetUnitInvulnerable`→record.invulnerable／U6 名字覆写域）；英雄域＝
/// `UnitRecord::hero`（E-0308 H1）经 `hero::attrs::get_hero_{str,agi,int}`
/// 总值面（base+trunc(lv×plus)，E-0308 Q3 转录原样复用）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitRuntimeFace {
    /// 单位 +0x5c 原始标志，供 E-0333 单选详情分派读取。
    pub flags_5c: u32,
    /// `SetUnitInvulnerable` 运行期旗（E-0318 U4；缺记录=false＝缺省面）。
    pub invulnerable: bool,
    /// `SetUnitName` 覆写（E-0318 U6 记录域；None=无覆写）。
    pub name_override: Option<String>,
    /// 英雄域（E-0308；非英雄/缺记录=None）。
    pub hero: Option<UnitHeroFace>,
}

/// 英雄运行期读面（E-0308 Q3 总值；等级＝GetHeroLevel 语义 level_0based+1）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnitHeroFace {
    /// 英雄等级（1 起）。
    pub level: i32,
    /// 力量总值（base+成长，`get_hero_str` 同核）。
    pub strength: i32,
    /// 敏捷总值。
    pub agility: i32,
    /// 智力总值。
    pub intellect: i32,
    /// 主属性（1=STR 2=INT 3=AGI 序数承载——HeroState +0xcc 域序）。
    pub primary: UnitPrimaryAttr,
}

/// 英雄主属性枚举（`PrimaryAttr` 的 Copy 投影；序=HeroState +0xcc 域）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum UnitPrimaryAttr {
    #[default]
    Str,
    Int,
    Agi,
}

impl From<crate::world_runtime::hero::PrimaryAttr> for UnitPrimaryAttr {
    fn from(v: crate::world_runtime::hero::PrimaryAttr) -> Self {
        match v {
            crate::world_runtime::hero::PrimaryAttr::Str => UnitPrimaryAttr::Str,
            crate::world_runtime::hero::PrimaryAttr::Int => UnitPrimaryAttr::Int,
            crate::world_runtime::hero::PrimaryAttr::Agi => UnitPrimaryAttr::Agi,
        }
    }
}

/// 投影单位运行期属性面（SELINFO-PORTRAIT-W；`TickExecCore` 活记录现算，
/// 先例=`script_units_face` 同窗现算口径）。缺单位记录=`None`；英雄域按
/// `UnitRecord::hero` 在场性；无敌/名字覆写按 `unit_attrs` 记录在场性
/// （缺记录=缺省面 false/None——`SetUnitInvulnerable` 未施加之缺省语义）。
pub fn unit_runtime_face(core: &TickExecCore, handle: i32) -> Option<UnitRuntimeFace> {
    use crate::world_runtime::hero::attrs as hero_attrs;
    let rec = core.units().get(&handle)?;
    let hero = rec.hero.as_ref().map(|h| UnitHeroFace {
        level: h.level_0based + 1,
        strength: hero_attrs::get_hero_str(h, true, hero_attrs::HeroAttrBonuses::default()),
        agility: hero_attrs::get_hero_agi(h, true, hero_attrs::HeroAttrBonuses::default()),
        intellect: hero_attrs::get_hero_int(h, true, hero_attrs::HeroAttrBonuses::default()),
        primary: UnitPrimaryAttr::from(h.primary_attr),
    });
    let attrs = core.unit_attrs().record(handle);
    Some(UnitRuntimeFace {
        flags_5c: rec.flags_5c,
        invulnerable: attrs.is_some_and(|r| r.invulnerable),
        name_override: attrs.and_then(|r| r.unit_name_override.clone()),
        hero,
    })
}

// ===== 脚本单位世界读面（E-0253 U-D3 接线，2026-11-17；纯消费零新 job） =====

/// 一行脚本单位世界读面（活性集成员）。
///
/// 四域值源=**单一数据源 [`TickExecCore::units`] 活记录**（非
/// `ScriptUnitFacts` 创建快照——读侧现算联锚，结构性免疫失同步）：
/// 身份 obj_id=fourCC be（=unit+0x30 类型 id 位型，E-0253 §3 GetUnitTypeId）
/// /owner（=玩家槽）/x/y（＝位置读穿函数 [`TickExecCore::unit_position`]：
/// 接过行走订单的单位由单位行走链 provider 现位实时算——E-0250 增补六 C20；
/// 其余回退记录的放置事实，逐位不变）/face（度）。
/// 生命/速度/模板域**不携带**（U-D1+states 键义未证——不补默认行为）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScriptUnitFace {
    /// 落世界实体锚（`TickExecCore::world_store` ScriptUnit 实例）。
    pub entity: EntityId,
    /// JASS unit 句柄（CreateUnit 产物，UNIT_HANDLE_BASE 域）。
    pub handle: i32,
    /// 对象 id（fourCC big-endian 字节）。
    pub obj_id: [u8; 4],
    /// owner 玩家槽。
    pub owner: i32,
    /// 显式 SetUnitColor 覆盖（E-0318 U6）。
    pub team_color: Option<i32>,
    /// 世界坐标 x。
    pub x: f32,
    /// 世界坐标 y。
    pub y: f32,
    /// 朝向（度）。
    pub face: f32,
}

/// 脚本单位世界读面（一次快照的投影集）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScriptUnitsFace {
    /// 活性集（removed 旗行口径=产品世界单位，E-0253 注记二；句柄升序=
    /// `units` BTreeMap 迭代序）。
    pub units: Box<[ScriptUnitFace]>,
    /// 落世界账本全量（含 removed——`world_store().len()`；活性差=移除面
    /// 在册审计，U-D2 移除写方沿留不猜语义）。
    pub ledger: usize,
}

impl ScriptUnitsFace {
    /// 空面（车道未安装/零单位）。
    pub fn empty() -> Self {
        Self::default()
    }
}

/// 投影脚本单位世界读面（活性集活记录联锚；纯读零克隆仓）。
///
/// 单一数据源=[`TickExecCore::units`] 活记录：每句柄（升序）取记录行
/// （removed 旗过滤=活性集）联 [`TickExecCore::world_entity_of`] 锚成行。
/// 每次调用现算——无帧间持久副本（「只复制启动快照后失同步」结构性免疫）。
/// 句柄缺锚（不可达：create_unit_world 两写同体）=防御跳过不 panic。
pub fn script_units_face(core: &TickExecCore) -> ScriptUnitsFace {
    let mut units = Vec::new();
    for (&h, rec) in core.units() {
        if rec.removed {
            continue;
        }
        let Some(entity) = core.world_entity_of(h) else {
            continue;
        };
        // 位置读穿（E-0250 增补六 C20）：HUD／世界场景经本面随动。
        let p = core.unit_position(h).unwrap_or([rec.x, rec.y]);
        units.push(ScriptUnitFace {
            entity,
            handle: h,
            obj_id: rec.unit_id.to_be_bytes(),
            owner: rec.owner,
            team_color: core
                .unit_attrs()
                .record(h)
                .and_then(|attrs| attrs.team_color),
            x: p[0],
            y: p[1],
            face: rec.face,
        });
    }
    ScriptUnitsFace {
        units: units.into_boxed_slice(),
        ledger: core.world_store().len(),
    }
}
