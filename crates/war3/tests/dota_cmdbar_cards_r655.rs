//! 通用命令卡能力源验收（CMD-CARD-W，2026-12-22；纯消费零新 REA job、零
//! War3.exe 启动/attach、零运行期探针、零视觉判读）。
//!
//! # 权威面
//!
//! - 能力数据＝**语料直读**（`Units\AbilityData.slk` 安装档＋DotA 地图包
//!   alias 覆盖带＋`Units\AbilityMetaData.slk`＋能力 Profile txt 八族
//!   Func/Strings 安装链＋地图包覆盖档）——期望值=本窗语料机械读数
//!   （`.local/cmdcard-w` 提取带探针：AHtb 安装 3 级/地图 4 级覆写、AHtc
//!   仅安装档 alias 行、Adef/AHtc/AIbk Profile 节真值），**非实现输出**。
//! - 订单 id/形状＝`ORDER_TABLE`/`KNOWN_FLAG_SITES`（E-0310 Q4/增补二
//!   真字节单源钉值）。
//! - 能量圈/单位面＝dota_lane 台架（语料门 skip-or-fail；选集=脚本选表
//!   投影）＋`UnitObjDb` uabi/uhab 真档读数。
//!
//! # 边界
//!
//! 订单形状未注册订单＝None（U-S7 沿留）按 `None` 断言；内置命令按钮面
//! （引擎常量域）零语料＝零按钮如实；不验屏上像素（发射 quad 组装归既有
//! 套件）。`--nocapture` 输出 `CMD-CARD` 行。

#![allow(dead_code)]

mod common;

#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

#[path = "dota_lane/mod.rs"]
mod dota_lane;

use std::path::{Path, PathBuf};

use dota_lane::{boot_dota_lane, open_tick_gate, push_frame, skip_or_fail, CORPUS, FRAME_MS};
use war3::game_hud::cmdbar_cards::{
    order_id_from_name, plan_generic_cells, CardPlanInput, CardSource,
};
use war3::objability::{load_ability_profile, split_profile_elements, AbilityObjDb};
use war3::objdb::{EffectChain, UnitObjDb};
use war3::world_state::UnitAbilityFace;

fn dota_map() -> PathBuf {
    Path::new(CORPUS).join("../DotA v6.83d.w3x")
}

fn ability_db() -> AbilityObjDb {
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("安装生效链");
    AbilityObjDb::load_effective(&mut chain, Some(&dota_map())).expect("能力对象库装载")
}

fn unit_db() -> UnitObjDb {
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("安装生效链");
    UnitObjDb::load_effective(&mut chain, Some(&dota_map())).expect("单位对象库装载")
}

fn ability_profile() -> war3::objtxt::TxtObjectTable {
    let (table, bands) = load_ability_profile(Path::new(CORPUS), dota_map().to_str().unwrap());
    assert!(
        bands >= 16,
        "能力 Profile txt 八族 Func+Strings 安装链＋地图包覆盖档应 ≥16 档，得 {bands}"
    );
    table
}

const fn cc(s: &str) -> u32 {
    let b = s.as_bytes();
    u32::from_be_bytes([b[0], b[1], b[2], b[3]])
}

/// MetaData fourCC LE 键形（objdb `MetaTable::load` 同构——与 [`cc`] 大端
/// 位型互为字节反转，两域键形不同＝在档事实）。
const fn cc_le(s: &str) -> u32 {
    let b = s.as_bytes();
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

// ─────────────────────────
// 覆盖带语义（alias 键行胜出·缺行回落安装带）
// ─────────────────────────

/// DotA 地图包覆盖带＝alias 键行胜出（AHtb 安装 3 级 Cost1=75 → 地图 4 级
/// Cost1=140 覆写——本窗两档真档读数）；`AHtc` 地图档无 alias 行（包内
/// `K"AHtc"` 全为 X2 code 引用＝真档负证）→ 回落安装档行（3 级 Cost1=90
/// Cool1=6）；DotA 自定义 `A06M`（code=AHtc）仅地图档在档 → 覆盖带行胜。
#[test]
fn corpus_overlay_semantics() {
    let db = ability_db();
    let (install_rows, install_cols) = db.band().dims();
    let (overlay_rows, _overlay_cols) = db
        .overlay()
        .expect("DotA 包自嵌 AbilityData.slk 应在档")
        .dims();
    assert!(
        (790..=810).contains(&install_rows),
        "安装档行键数 {install_rows}（e0310 登记 799 数据行域）"
    );
    assert_eq!(install_cols, 95, "安装档列数（e0229 95 列真档读数）");
    assert!(
        overlay_rows > install_rows,
        "DotA 覆盖带行数 {overlay_rows} 应多于安装带 {install_rows}"
    );
    let levels = |id: &str| db.standard_field(id.as_bytes(), cc_le("alev"));
    let cost1 = |id: &str| db.standard_field_level(id.as_bytes(), cc_le("amcs"), 1);
    let cool1 = |id: &str| db.standard_field_level(id.as_bytes(), cc_le("acdn"), 1);
    // AHtb：地图档覆写（4 级/Cost1=140/Cool1=8）≠安装档（3 级/75/9）。
    assert_eq!(
        levels("AHtb"),
        Ok(war3::objdb::FieldValue::Int(4)),
        "AHtb 地图级数"
    );
    assert_eq!(
        cost1("AHtb"),
        Ok(war3::objdb::FieldValue::Int(140)),
        "AHtb 地图 Cost1"
    );
    assert_eq!(
        cool1("AHtb"),
        Ok(war3::objdb::FieldValue::Real(8.0)),
        "AHtb 地图 Cool1"
    );
    // AHtc：地图档无 alias 行 → 安装档回落（3 级/90/6）。
    assert!(
        db.overlay()
            .expect("overlay")
            .cell(b"AHtc", b"alias")
            .is_none(),
        "AHtc 地图档无 alias 行（真档负证读数）"
    );
    assert_eq!(
        levels("AHtc"),
        Ok(war3::objdb::FieldValue::Int(3)),
        "AHtc 安装回落"
    );
    assert_eq!(
        cost1("AHtc"),
        Ok(war3::objdb::FieldValue::Int(90)),
        "AHtc 安装 Cost1"
    );
    assert_eq!(
        cool1("AHtc"),
        Ok(war3::objdb::FieldValue::Real(6.0)),
        "AHtc 安装 Cool1"
    );
    // A06M：DotA 自定义（code=AHtc）仅地图档在档 → 覆盖带行胜。
    assert_eq!(
        levels("A06M"),
        Ok(war3::objdb::FieldValue::Int(4)),
        "A06M 覆盖带行"
    );
    // targs1（`atar` 级 1 后缀列）：Adef 地图档行值。
    let adef_targs = db.standard_field_level(b"Adef", cc_le("atar"), 1);
    assert_eq!(
        adef_targs,
        Ok(war3::objdb::FieldValue::Str(
            "air,ground,structure,debris,neutral,enemy,ward,vuln,invu"
                .as_bytes()
                .into()
        )),
        "Adef targs1（地图档行）"
    );
}

// ─────────────────────────
// 按钮域真值钉（Profile 双源×MetaData 拆分）
// ─────────────────────────

/// Adef（Defend）真值钉：Art=BTNDefend.blp/Buttonpos=(0,2)/Hotkey=D/
/// Order=defend→0xD0057/Tip 色标/格 8（y=2 底行·x=0）；AHtc 真值钉：
/// BTNThunderclap.blp/(1,2)/Hotkey=C/thunderclap→0xD0080/级 3/Cost1=90/
/// Cool1=6/格 9（期望全 Profile/SLK 语料直读）。
#[test]
fn corpus_card_fields_pins() {
    let db = ability_db();
    let profile = ability_profile();
    let f = |id: &str| db.card_fields(id.as_bytes(), &profile);
    // Adef。
    let adef = f("Adef");
    assert_eq!(
        adef.art.as_deref(),
        Some("ReplaceableTextures\\CommandButtons\\BTNDefend.blp"),
        "Adef Art"
    );
    assert_eq!(adef.button, Some((0, 2)), "Adef Buttonpos");
    assert_eq!(adef.cell(), Some(8), "Adef 格=y*4+x");
    assert_eq!(adef.hotkey, Some(b'D'), "Adef Hotkey（Strings 节）");
    assert_eq!(adef.order_name.as_deref(), Some("defend"), "Adef Order 串");
    assert!(
        adef.tip.as_deref().is_some_and(|t| t.contains("efend")),
        "Adef Tip"
    );
    assert!(
        !adef.ubertip.as_deref().unwrap_or_default().is_empty(),
        "Adef Ubertip"
    );
    // AHtc。
    let ahtc = f("AHtc");
    assert_eq!(
        ahtc.art.as_deref(),
        Some("ReplaceableTextures\\CommandButtons\\BTNThunderclap.blp"),
        "AHtc Art"
    );
    assert_eq!(ahtc.button, Some((1, 2)), "AHtc Buttonpos");
    assert_eq!(ahtc.cell(), Some(9), "AHtc 格");
    assert_eq!(ahtc.hotkey, Some(b'C'), "AHtc Hotkey");
    assert_eq!(ahtc.levels, Some(3), "AHtc levels");
    assert_eq!(ahtc.cost1, Some(90.0), "AHtc Cost1");
    assert_eq!(ahtc.cool1, Some(6.0), "AHtc Cool1");
    // 无按钮域能力（真档缺席形）。
    assert!(
        f("Avul").art.is_none(),
        "Avul 无 Art 节＝无图标（能量圈零钮源）"
    );
    assert!(f("AInv").art.is_none(), "AInv 无 Art 节");
    // 有图标无按钮位（物品加成类）＝不显。
    let aiat = f("AIat");
    assert!(
        aiat.art.is_some(),
        "AIat Art 在档（map_ItemAbilityFunc [AIat]）"
    );
    assert_eq!(aiat.button, None, "AIat 无 Buttonpos 节＝不显");
    assert!(!aiat.showable(), "AIat showable=false");
}

/// 订单 id/形状（E-0310 Q4/增补二单源钉）：defend=0xD0057、thunderclap=
/// 0xD0080、blink=0xD0054（AIbk Order=blink 真档）；KNOWN_FLAG_SITES 已
/// 注册订单形状已知（move/patrol/attack=点单、stop/hold=立即），DotA 英
/// 雄技能订单（0xD0080）＝未注册＝None（U-S7 沿留面）。
#[test]
fn corpus_order_shape_pins() {
    assert_eq!(order_id_from_name("defend"), Some(0xD0057));
    assert_eq!(order_id_from_name("thunderclap"), Some(0xD0080));
    assert_eq!(order_id_from_name("blink"), Some(0xD022D));
    assert_eq!(order_id_from_name("creepdevour"), Some(0xD0117));
    assert_eq!(order_id_from_name("creepanimatedead"), Some(0xD0116));
    assert_eq!(order_id_from_name("charm"), Some(0xD0265));
    assert_eq!(
        order_id_from_name("bash"),
        None,
        "bash 不在 348 表＝零订单如实"
    );
    let shape = |oid: u32| -> Option<bool> {
        war3::world_runtime::spell::command_bar::KNOWN_FLAG_SITES
            .iter()
            .find(|(id, _)| id == &oid)
            .map(|(_, f)| f & war3::world_runtime::spell::command_bar::ORDER_FLAG_POINT != 0)
    };
    assert_eq!(shape(0xD0012), Some(true), "move=点单（旗 0x6）");
    assert_eq!(shape(0xD0016), Some(true), "patrol=点单");
    assert_eq!(shape(0xD000F), Some(true), "attack=点单（旗 0x28006→0x6）");
    assert_eq!(shape(0xD0004), Some(false), "stop=立即（旗 0x1）");
    assert_eq!(shape(0xD0019), Some(false), "holdposition=立即");
    assert_eq!(shape(0xD0080), None, "thunderclap 未注册＝形状未证");
}

/// Ubertip 级 0 元素（Profile index 拆分已在 [`AbilityObjDb::card_fields`]
/// 承载——真档 AHtc 三级逗号表取级 1 元素：含 DataA1 插值标记、不含级 2）。
#[test]
fn corpus_ubertip_level_split() {
    let db = ability_db();
    let profile = ability_profile();
    let ahtc = db.card_fields(b"AHtc", &profile);
    let l1 = ahtc.ubertip.as_ref().expect("AHtc Ubertip 在档");
    assert!(l1.contains("DataA1"), "级 1 元素含 DataA1 插值标记");
    assert!(
        !l1.contains("DataA2"),
        "级 1 元素不含级 2 标记（index 拆分）"
    );
    assert!(
        split_profile_elements("T1,T2,T3").len() == 3,
        "拆分原语三元素（引号感知拆分在 cmdbar_cards 单元测试）"
    );
}

// ─────────────────────────
// 计划面（能力源→格子·冲突裁决）
// ─────────────────────────

fn plan_for(
    obj_id: &[u8; 4],
    runtime: &[UnitAbilityFace],
    occupied: &[usize],
) -> Vec<(usize, war3::game_hud::cmdbar_cards::CardCell)> {
    let unit = unit_db();
    let db = ability_db();
    let profile = ability_profile();
    plan_generic_cells(
        &CardPlanInput {
            obj_id,
            unit_db: Some(&unit),
            ability_db: Some(&db),
            ability_profile: Some(&profile),
            runtime,
        },
        occupied,
    )
}

/// hfoo（真档 abilList=`Adef,Aihn`）：Adef 上卡格 8；Aihn（code=AInv 无
/// Art 节）＝零钮；来源=UnitAbilList。
#[test]
fn plan_hfoo_defend_button() {
    let plan = plan_for(b"hfoo", &[], &[]);
    assert_eq!(plan.len(), 1, "hfoo 计划＝Adef 单钮（Aihn 无图标）");
    let (cell, entry) = &plan[0];
    assert_eq!(*cell, 8, "Adef 格（Buttonpos 0,2）");
    match entry {
        war3::game_hud::cmdbar_cards::CardCell::Ability(a) => {
            assert_eq!(a.id, cc("Adef"));
            assert_eq!(a.source, CardSource::UnitAbilList);
            assert_eq!(a.order_id, Some(0xD0057), "Adef 订单 id");
            assert_eq!(a.hotkey, Some(b'D'));
            // 形状未注册（defend 不在 KNOWN_FLAG_SITES）＝None。
            assert_eq!(a.point_order, None, "defend 形状未证");
        }
        other => panic!("hfoo 计划应为能力条目，得 {other:?}"),
    }
}

/// ncop（DotA 开局能量圈）：**真档 abilList＝9 能力**（本窗真档读数：
/// 地图包 `Units\UnitAbilities.slk` ncop 行 `A14J,Asud,A0K5,A14C,A14D,
/// A0HU,A0HX,A04R,Avul`——首探针误读安装带提取件单格＝勘正）——按钮域
/// 在档五钮上卡：Pickup Items(A14D)/Drop Items(A14C)/Disassemble(A0K5)/
/// Leaver Freeze(A0HU)/Leaver Unfreeze(A0HX)；无按钮域五项零钮
/// （A14J/Asud〔有 Art 无 Buttonpos〕/A04R/Avul）＝**任务令「实际能力
/// 生成相应按钮」的真档验收形**。
#[test]
fn plan_ncop_circle_buttons_from_real_list() {
    let unit = unit_db();
    let abil_list = {
        let t = war3::objtxt::TxtObjectTable::new();
        let uabi = unit
            .field_with_profile(b"ncop", u32::from_le_bytes(*b"uabi"), &t)
            .expect("ncop uabi 查询");
        match uabi {
            war3::objdb::FieldValue::Str(b) => war3::game_hud::cmdbar_cards::parse_fourcc_list(
                &String::from_utf8(b.to_vec()).unwrap(),
            ),
            other => panic!("uabi 应为 Str，得 {other:?}"),
        }
    };
    assert_eq!(
        abil_list,
        vec![
            cc("A14J"),
            cc("Asud"),
            cc("A0K5"),
            cc("A14C"),
            cc("A14D"),
            cc("A0HU"),
            cc("A0HX"),
            cc("A04R"),
            cc("Avul"),
        ],
        "ncop abilList 真档读数（地图包行）"
    );
    let plan = plan_for(b"ncop", &[], &[]);
    let cells: Vec<(usize, u32)> = plan
        .iter()
        .map(|(c, e)| match e {
            war3::game_hud::cmdbar_cards::CardCell::Ability(a) => (*c, a.id),
            other => panic!("能力条目，得 {other:?}"),
        })
        .collect();
    assert_eq!(
        cells,
        vec![
            (7, cc("A0HU")),
            (8, cc("A14D")),
            (9, cc("A14C")),
            (10, cc("A0K5")),
            (11, cc("A0HX")),
        ],
        "能量圈五钮（Buttonpos 真档：A0HU 3,1／A14D 0,2／A14C 1,2／A0K5 2,2／A0HX 3,2）"
    );
    // 按钮域真值（Profile 真档）＋订单 id（ORDER_TABLE 单源）＋形状未注册。
    let pins = [
        (
            cc("A0HU"),
            Some("ReplaceableTextures\\CommandButtons\\BTNPendantOfMana.blp"),
            Some(b'Z'),
            Some(0xD007F),
        ),
        (
            cc("A14D"),
            Some("ReplaceableTextures\\CommandButtons\\BTNLoad.blp"),
            Some(b'A'),
            Some(0xD0117),
        ),
        (
            cc("A14C"),
            Some("ReplaceableTextures\\CommandButtons\\BTNUnLoad.blp"),
            Some(b'D'),
            Some(0xD0116),
        ),
        (
            cc("A0K5"),
            Some("ReplaceableTextures\\CommandButtons\\BTNEngineeringUpgrade.blp"),
            Some(b'B'),
            Some(0xD0265),
        ),
        (
            cc("A0HX"),
            Some("ReplaceableTextures\\CommandButtons\\BTNPendantOfEnergy.blp"),
            Some(b'U'),
            Some(0xD0080),
        ),
    ];
    for (i, (cell, entry)) in plan.iter().enumerate() {
        let (id, art, hotkey, order) = pins[i];
        match entry {
            war3::game_hud::cmdbar_cards::CardCell::Ability(a) => {
                assert_eq!(a.id, id, "cell {cell} id");
                assert_eq!(
                    a.art.as_deref(),
                    art,
                    "id {} Art",
                    String::from_utf8_lossy(&id.to_be_bytes())
                );
                assert_eq!(
                    a.hotkey,
                    hotkey,
                    "id {} Hotkey",
                    String::from_utf8_lossy(&id.to_be_bytes())
                );
                assert_eq!(
                    a.order_id,
                    order,
                    "id {} 订单",
                    String::from_utf8_lossy(&id.to_be_bytes())
                );
                assert_eq!(
                    a.point_order,
                    None,
                    "id {} 形状未注册（KNOWN_FLAG_SITES 域沿留）",
                    String::from_utf8_lossy(&id.to_be_bytes())
                );
                assert_eq!(a.source, CardSource::UnitAbilList);
            }
            other => panic!("能力条目，得 {other:?}"),
        }
    }
}

/// Hmbr（真档 heroAbilList=`AHtc,AHtb,AHbh,AHav`）：运行期缺记录＝学习门
/// 全关（E-0308 学习语义：未学=0 级不上卡）；运行期四级在档＝四钮
/// （AHtb 格 8/AHtc 9/AHbh 10/AHav 11——Buttonpos 真档读数）；销售占格
/// 先放＝AHtb 格被占→跳过（任务令五）。
#[test]
fn plan_hmbr_hero_gate_and_priority() {
    // 学习门：运行期空＝零钮。
    let plan = plan_for(b"Hmbr", &[], &[]);
    assert!(plan.is_empty(), "heroAbilList 未学＝零钮（学习门）");
    // 四级在档＝四钮。
    let runtime = vec![
        UnitAbilityFace {
            id: cc("AHtc"),
            level: 1,
            hidden: false,
        },
        UnitAbilityFace {
            id: cc("AHtb"),
            level: 1,
            hidden: false,
        },
        UnitAbilityFace {
            id: cc("AHbh"),
            level: 1,
            hidden: false,
        },
        UnitAbilityFace {
            id: cc("AHav"),
            level: 1,
            hidden: false,
        },
    ];
    let plan = plan_for(b"Hmbr", &runtime, &[]);
    let cells: Vec<(usize, u32)> = plan
        .iter()
        .map(|(c, e)| match e {
            war3::game_hud::cmdbar_cards::CardCell::Ability(a) => (*c, a.id),
            other => panic!("能力条目，得 {other:?}"),
        })
        .collect();
    assert_eq!(
        cells,
        vec![
            (8, cc("AHtb")),
            (9, cc("AHtc")),
            (10, cc("AHbh")),
            (11, cc("AHav")),
        ],
        "四钮格位（Buttonpos 真档）"
    );
    // 热键真值（Strings 节）。
    let hotkeys: Vec<Option<u8>> = plan
        .iter()
        .map(|(_, e)| match e {
            war3::game_hud::cmdbar_cards::CardCell::Ability(a) => a.hotkey,
            _ => None,
        })
        .collect();
    assert_eq!(
        hotkeys,
        vec![Some(b'T'), Some(b'C'), None, Some(b'V')],
        "AHtb/AHtc/AHbh/AHav Hotkey（Strings 节真档；AHbh 无 Hotkey 键；AHav=V DotA 覆写真档）"
    );
    // 订单 id（Func Order= 真档 × ORDER_TABLE 单源钉）：thunderbolt=
    // 0xD007F/thunderclap=0xD0080/bash 不在表＝None/avatar=0xD0076。
    let orders: Vec<Option<u32>> = plan
        .iter()
        .map(|(_, e)| match e {
            war3::game_hud::cmdbar_cards::CardCell::Ability(a) => a.order_id,
            _ => None,
        })
        .collect();
    assert_eq!(
        orders,
        vec![Some(0xD007F), Some(0xD0080), None, Some(0xD0076)],
        "四钮订单 id（ORDER_TABLE 单源）"
    );
    // 销售占格先放：格 9（AHtc 位）被占 → AHtc 跳过，余三钮保持。
    let plan = plan_for(b"Hmbr", &runtime, &[9]);
    let cells: Vec<usize> = plan.iter().map(|(c, _)| *c).collect();
    assert_eq!(cells, vec![8, 10, 11], "销售格恒胜（AHtc 跳过）");
}

/// 脚本运行期新增（不在 uabi/uhab）：AIbk（物品能力真档 Art+Buttonpos
/// (1,2)+Order=blink）运行期面在档即上卡（来源=RuntimeAdded）；隐藏位
/// 置位＝不显。
#[test]
fn plan_runtime_added_ability() {
    let runtime = vec![UnitAbilityFace {
        id: cc("AIbk"),
        level: 1,
        hidden: false,
    }];
    let plan = plan_for(b"Ec01", &runtime, &[]);
    assert_eq!(plan.len(), 1, "运行期新增上卡");
    match &plan[0].1 {
        war3::game_hud::cmdbar_cards::CardCell::Ability(a) => {
            assert_eq!(a.id, cc("AIbk"));
            assert_eq!(a.source, CardSource::RuntimeAdded);
            assert_eq!(
                a.art.as_deref(),
                Some("ReplaceableTextures\\CommandButtons\\BTNBlink.blp"),
                "AIbk Art 真档"
            );
            assert_eq!(
                a.order_id,
                Some(0xD022D),
                "AIbk blink 订单（ORDER_TABLE 单源）"
            );
            // blink 未注册（KNOWN_FLAG_SITES 无 0xD0054）＝形状 None。
            assert_eq!(a.point_order, None, "blink 形状未证");
        }
        other => panic!("能力条目，得 {other:?}"),
    }
    // 隐藏位＝不显。
    let hidden = vec![UnitAbilityFace {
        id: cc("AIbk"),
        level: 1,
        hidden: true,
    }];
    assert!(
        plan_for(b"Ec01", &hidden, &[]).is_empty(),
        "隐藏位运行期能力不上卡"
    );
}

// ─────────────────────────
// DotA 真档世界链（dota_lane 台架）
// ─────────────────────────

/// 开局能量圈世界链：脚本选表选中 ncop → 对象数据 uabi 真档贯通 →
/// 通用计划＝五钮真集（Pickup/Drop/Disassemble/Leaver Freeze/Unfreeze，
/// 格位真档）——**bind 数据链不再以销售能力缺席早退**（能量圈实际能力
/// 生成相应按钮＝任务令验收主形）。运行期能力投影存在性如实（车道
/// spell_abilities 记录域），计划格集不受其扰动（同 id 去重＋数据源
/// 优先）。
#[test]
fn dota_lane_circle_generic_bind_chain() {
    let booted = match boot_dota_lane() {
        Ok(b) => b,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    let mut chain = booted.chain;
    let mut host = booted.host;
    let unit = std::sync::Arc::new(unit_db());
    let db = std::sync::Arc::new(ability_db());
    let profile = ability_profile();
    chain.set_unit_obj_db(unit);
    chain.set_ability_db(db);
    chain.set_ability_profile(profile);
    open_tick_gate(&mut chain, &mut host);
    let mut selected = false;
    for i in 1..=60 {
        push_frame(&mut chain, &mut host, i * FRAME_MS);
        if !chain.world_state().selection.is_empty() {
            selected = true;
            break;
        }
    }
    assert!(selected, "走时窗内脚本选表非空（能量圈初选）");
    let snapshot = chain.world_state();
    println!(
        "CMD-CARD lane runtime_faces={:?}",
        snapshot
            .selected_unit_abilities
            .values()
            .flatten()
            .map(|f| String::from_utf8_lossy(&f.id.to_be_bytes()).to_string())
            .collect::<Vec<_>>()
    );
    // 通用计划＝六钮真集：数据源五钮（uabi 真档）＋脚本运行期新增 A141
    // （DotA 市区固守 Glyph——Campaign Func/Strings 真档 Art=BTNGlyph/
    // Buttonpos 3,0/Hotkey=F/Order=coldarrows）。
    let seller = *snapshot.selection.first().expect("选集非空");
    let face = snapshot
        .script_units
        .units
        .iter()
        .find(|u| u.entity == seller)
        .expect("能量圈脚本行");
    assert_eq!(face.obj_id, *b"ncop", "开局选中=能量圈类型");
    let plan = plan_generic_cells(
        &CardPlanInput {
            obj_id: &face.obj_id,
            unit_db: chain.unit_obj_db(),
            ability_db: chain.ability_db(),
            ability_profile: chain.ability_profile(),
            runtime: snapshot
                .selected_unit_abilities
                .get(&face.handle)
                .map(|v| v.as_slice())
                .unwrap_or(&[]),
        },
        &[],
    );
    let cells: Vec<(usize, u32)> = plan
        .iter()
        .map(|(c, e)| match e {
            war3::game_hud::cmdbar_cards::CardCell::Ability(a) => (*c, a.id),
            other => panic!("能力条目，得 {other:?}"),
        })
        .collect();
    assert_eq!(
        cells,
        vec![
            (3, cc("A141")),
            (7, cc("A0HU")),
            (8, cc("A14D")),
            (9, cc("A14C")),
            (10, cc("A0K5")),
            (11, cc("A0HX")),
        ],
        "能量圈六钮（真档 Buttonpos 格位——任务令验收主形；A141=脚本运行期新增源）"
    );
    // 运行期新增源标记（A141 不在 uabi/uhab＝RuntimeAdded）。
    match &plan[0].1 {
        war3::game_hud::cmdbar_cards::CardCell::Ability(a) => {
            assert_eq!(a.source, CardSource::RuntimeAdded, "A141 运行期新增源");
            assert_eq!(a.order_id, Some(0xD0114), "A141 coldarrows 订单");
            assert_eq!(a.hotkey, Some(b'F'), "A141 Hotkey（Campaign Strings 真档）");
        }
        other => panic!("能力条目，得 {other:?}"),
    }
    // 对象 id 查询贯通（uabi 真档读数沿）。
    let t = war3::objtxt::TxtObjectTable::new();
    let uabi = chain
        .unit_obj_db()
        .unwrap()
        .field_with_profile(b"ncop", u32::from_le_bytes(*b"uabi"), &t)
        .expect("ncop uabi");
    match uabi {
        war3::objdb::FieldValue::Str(b) => {
            assert_eq!(
                String::from_utf8(b.to_vec()).as_deref(),
                Ok("A14J,Asud,A0K5,A14C,A14D,A0HU,A0HX,A04R,Avul"),
                "ncop abilList 真档值（地图包行）"
            );
        }
        other => panic!("uabi 应为 Str，得 {other:?}"),
    }
}

/// 酒馆销售格恒胜（真档 n008 世界链）：换选酒馆 → 售表登记（安装链＋
/// 地图包覆盖档＝`install_sell_tables` 同源装载）→ 计划全为 Sell 变体
/// （通用刷新不覆盖销售格——任务令五）＋售表 12 项真档（e0323 摘要
/// L130–141）。
#[test]
fn dota_lane_tavern_sell_cells_survive() {
    let booted = match boot_dota_lane() {
        Ok(b) => b,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    let mut chain = booted.chain;
    let mut host = booted.host;
    let unit = std::sync::Arc::new(unit_db());
    let db = std::sync::Arc::new(ability_db());
    let profile = ability_profile();
    chain.set_unit_obj_db(unit);
    chain.set_ability_db(db);
    chain.set_ability_profile(profile);
    // 售表登记（安装链＋地图包覆盖档 merge＝`command_card::install_sell_
    // tables` 同源序——测试侧直装，单元 txt 表）。
    {
        let mut table = war3::objtxt::TxtObjectTable::new();
        let mut chain_eff = EffectChain::open(Path::new(CORPUS)).expect("安装生效链");
        for name in [
            "Units\\CustomUnitFunc.txt",
            "Units\\HumanUnitFunc.txt",
            "Units\\OrcUnitFunc.txt",
            "Units\\NightElfUnitFunc.txt",
            "Units\\UndeadUnitFunc.txt",
            "Units\\NeutralUnitFunc.txt",
            "Units\\HumanUnitStrings.txt",
            "Units\\OrcUnitStrings.txt",
            "Units\\NightElfUnitStrings.txt",
            "Units\\UndeadUnitStrings.txt",
            "Units\\NeutralUnitStrings.txt",
            "Units\\CampaignUnitStrings.txt",
        ] {
            if let Some(hit) = chain_eff.read_effective(name.as_bytes()) {
                if let Ok(t) = war3::objtxt::parse_txt_object_table(&hit.bytes) {
                    table.merge(t);
                }
            }
        }
        let mut archive = war3::mapload::MapArchive::open(&dota_map()).expect("地图包");
        for name in [
            "Units\\CampaignUnitFunc.txt",
            "Units\\HumanUnitFunc.txt",
            "Units\\OrcUnitFunc.txt",
            "Units\\UndeadUnitFunc.txt",
            "Units\\NightElfUnitFunc.txt",
            "Units\\NeutralUnitFunc.txt",
            "Units\\CampaignUnitStrings.txt",
            "Units\\HumanUnitStrings.txt",
            "Units\\OrcUnitStrings.txt",
            "Units\\UndeadUnitStrings.txt",
            "Units\\NightElfUnitStrings.txt",
            "Units\\NeutralUnitStrings.txt",
        ] {
            if let Ok(bytes) = archive.read(name.as_bytes()) {
                if let Ok(t) = war3::objtxt::parse_txt_object_table(&bytes) {
                    table.merge(t);
                }
            }
        }
        let registered = chain.register_sell_tables(&table);
        chain.set_txt_tables(table);
        assert!(registered > 0, "售表登记面贯通（酒馆族在册）");
    }
    open_tick_gate(&mut chain, &mut host);
    // 酒馆行（n008）世界选。
    let opening = chain.world_state();
    let tavern = opening
        .script_units
        .units
        .iter()
        .find(|u| u.obj_id == *b"n008")
        .expect("DotA 酒馆 n008 在活性集")
        .entity;
    assert!(chain.select_entity(tavern), "酒馆选集写入");
    let snapshot = chain.world_state();
    let ability = chain
        .sell_ability_for_entity(tavern)
        .expect("酒馆售表登记在册");
    // 售表占格（bind 同源：售表 12 项占满十二格）→ 通用段零钮＝销售格
    // 恒胜（任务令五）。
    let occupied: Vec<usize> = (0..ability.sell_table.len().min(12)).collect();
    let plan = plan_generic_cells(
        &CardPlanInput {
            obj_id: b"n008",
            unit_db: chain.unit_obj_db(),
            ability_db: chain.ability_db(),
            ability_profile: chain.ability_profile(),
            runtime: snapshot
                .selected_unit_abilities
                .get(&{
                    snapshot
                        .script_units
                        .units
                        .iter()
                        .find(|u| u.entity == tavern)
                        .expect("酒馆行")
                        .handle
                })
                .map(|v| v.as_slice())
                .unwrap_or(&[]),
        },
        &occupied,
    );
    assert!(plan.is_empty(), "酒馆通用段不侵占售表格（任务令五）");
    // 通用段数据面真档（无销售占格时）：n008 abilList=`Asud,Ane2,Avul`
    // （地图包行真档读数）——Ane2（Select Unit）有按钮域＝格 0 单钮；
    // Asud 有 Art 无 Buttonpos/Avul 全缺＝零钮。
    let free_plan = plan_generic_cells(
        &CardPlanInput {
            obj_id: b"n008",
            unit_db: chain.unit_obj_db(),
            ability_db: chain.ability_db(),
            ability_profile: chain.ability_profile(),
            runtime: &[],
        },
        &[],
    );
    let cells: Vec<(usize, u32)> = free_plan
        .iter()
        .map(|(c, e)| match e {
            war3::game_hud::cmdbar_cards::CardCell::Ability(a) => (*c, a.id),
            other => panic!("能力条目，得 {other:?}"),
        })
        .collect();
    assert_eq!(cells, vec![(0, cc("Ane2"))], "n008 通用段单钮（Ane2 真档）");
    // 售表长度真档（e0323 摘要 L130–141：n008=12 项）。
    assert_eq!(ability.sell_table.len(), 12, "n008 售表 12 项（真档）");
    let _ = snapshot;
}
