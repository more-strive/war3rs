//! E-0173 证据检查：GLUE 变体注册消费路径（派生表 0x6f9517e8 读方→boot 注册→派发两层）。
//!
//! 期望值全部取自 docs/evidence/e0173.md（事实①读方/②注册器/③派发/④时机/⑤落链）；
//! 真档数据行取自 E-0030（Game.dll 派生表七行 + 主表 33 行，已由
//! tests/frametype_e0030.rs 独立钉死，此处作消费面锚），不从实现输出倒推。
//! 语料缺失=测试红，不跳过。
//!
//! 收口对齐（e0173.md）：E-0030 未决「派生表消费路径」定案——读方=装载链头
//! FUN_6f0280e0@0x6f028260→注册器 FUN_6f066bb0(表,7) boot 一次；FUN_6f07a930
//! 不走派生表（E-0019 复读定案）。E-0065 ⑦ `factory("GLUEBUTTON")=None` 之解：
//! GLUE 工厂不在 WRAPPERS/工厂层，走 IFD+0x100 换装（事实⑤）。
//! IFD+0x100 **读取侧**=E-0052 未决②，本刀不实现（沿留登记，不写猜测回退）。

mod common;

use common::sha256;
use std::path::Path;
use war3::fdf::registry::{
    install_channels, variant_targets as vt, TypeNameEntry, VariantDispatch, VariantEvent,
    VariantRegistry,
};
use war3::frametype::{FrameTypes, Resolved};
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

/// E-0030 派生表七行（表序=注册序；末字段全 0）。
const DERIVED_ROWS: [(&str, &str, u32); 7] = [
    ("GLUEBUTTON", "BUTTON", 0x6f025f10),
    ("GLUETEXTBUTTON", "TEXTBUTTON", 0x6f025f90),
    ("GLUECHECKBOX", "CHECKBOX", 0x6f026010),
    ("GLUEPOPUPMENU", "POPUPMENU", 0x6f026090),
    ("GLUEEDITBOX", "EDITBOX", 0x6f026110),
    ("SLASHCHATBOX", "EDITBOX", 0x6f025e00),
    ("TIMERTEXT", "TEXT", 0x6f025e90),
];

fn load() -> Vec<u8> {
    let path = Path::new(GAME_DLL);
    let data = std::fs::read(path).unwrap_or_else(|e| panic!("读不到 {}: {e}", path.display()));
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 摘要不符——证据基线已变，本测试的地址/取值前提失效"
    );
    data
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn frame_types(data: &[u8]) -> FrameTypes<'_> {
    let pe = PeImage::parse(data).expect("PE 解析");
    FrameTypes::parse(&pe).expect("帧类型注册表解析")
}

fn boot(data: &[u8]) -> VariantRegistry {
    let ft = frame_types(data);
    VariantRegistry::boot(&ft).expect("boot 变体注册")
}

/// 类型名表主表条目 →（槽位, 自有工厂）。
fn main_of(tnames: &[TypeNameEntry], name: &str) -> (usize, u32) {
    for e in tnames {
        if let TypeNameEntry::Main {
            name: n,
            index,
            factory_va,
        } = e
        {
            if n == name {
                return (*index, *factory_va);
            }
        }
    }
    panic!("主表 {name} 未入类型名表");
}

/// 类型名表派生条目 →（基型槽位, 基型工厂）。
fn derived_of(tnames: &[TypeNameEntry], name: &str) -> (usize, u32) {
    for e in tnames {
        if let TypeNameEntry::Derived {
            name: n,
            base_index,
            base_factory_va,
        } = e
        {
            if n == name {
                return (*base_index, *base_factory_va);
            }
        }
    }
    panic!("派生 {name} 未入类型名表");
}

/// 活档锚逐条钉死（e0173.md 事实①②③⑤ 原文地址/位值/消息串；转录错位即红）。
#[test]
fn anchor_constants_pinned() {
    // 事实①：装载链头/唯一读方指令位/记录数（edx=7）/静态派生表（ecx=0x6f9517e8）。
    assert_eq!(
        vt::BOOT_CALLER,
        0x6f0280e0,
        "装载链头 FUN_6f0280e0（事实①）"
    );
    assert_eq!(
        vt::BOOT_TABLE_OPERAND_SITE,
        0x6f028260,
        "唯一读方指令位（事实①）"
    );
    assert_eq!(vt::BOOT_RECORD_COUNT, 7, "mov edx,7（事实①）");
    assert_eq!(
        vt::STATIC_DERIVED_TABLE,
        war3::frametype::DERIVED_TABLE_VA,
        "mov ecx,0x6f9517e8 == E-0030 派生表基址（事实①×E-0030）"
    );
    assert_eq!(vt::STATIC_DERIVED_TABLE, 0x6f9517e8);
    // 事实②：注册器双胎/主表幂等注册器/两运行时表/节点偏移/消息串。
    assert_eq!(
        vt::REGISTRAR_LIVE,
        0x6f066bb0,
        "活注册器（事实②，唯一 caller=装载链头）"
    );
    assert_eq!(vt::REGISTRAR_DEAD, 0x6f066ac0, "死胎（callers 空，事实②）");
    assert_eq!(
        vt::MAIN_TABLE_REGISTRAR,
        0x6f07a930,
        "FUN_6f07a930（事实②首调/事实④）"
    );
    assert_eq!(
        vt::TYPE_NAME_TABLE,
        0x6fbb9094,
        "类型名表 DAT_6fbb9094（事实②步2）"
    );
    assert_eq!(
        vt::RUNTIME_DERIVED_TABLE,
        0x6fbb8994,
        "GetOrAdd 目标（事实②步4）"
    );
    assert_eq!(
        vt::RUNTIME_DERIVED_BUCKETS,
        0x6fbb89b0,
        "桶全局（+0x1c，事实②步4）"
    );
    assert_eq!(
        vt::RUNTIME_DERIVED_MASK,
        0x6fbb89b8,
        "掩码全局（+0x24，事实②步4）"
    );
    assert_eq!(
        vt::NODE_OFF_BASE_HASH,
        0x18,
        "node+0x18 基名哈希（事实②步5）"
    );
    assert_eq!(
        vt::NODE_OFF_DERIVED_FACTORY,
        0x1c,
        "node+0x1c 活通道（事实②差异行）"
    );
    assert_eq!(
        vt::NODE_OFF_RECORD3,
        0x24,
        "node+0x24=record[3]（事实②步5）"
    );
    assert_eq!(
        vt::NODE_OFF_DEAD_CHANNEL,
        0x20,
        "死胎通道 node+0x20（事实②差异行）"
    );
    assert_eq!(
        vt::WARN_DUPLICATE_HANDLER,
        "Warning, handler for frame type \"%s\" already exists!",
        "重复告警串@0x6f9569d8（事实②步3）"
    );
    assert_eq!(
        vt::ERR_NO_HANDLERS,
        "Error, no handlers provided!",
        "空表错串@0x6f9569b8（事实②步3）"
    );
    // 事实③：派发体/四调用方/按槽工厂调用体/位域门/装入偏移/全 miss 串。
    assert_eq!(vt::DISPATCH, 0x6f07a990, "派发体 FUN_6f07a990（事实③）");
    assert_eq!(
        vt::DISPATCH_CALLERS,
        [0x6f07c2b0, 0x6f06e990, 0x6f071410, 0x6f070bb0],
        "四创建链共用派发（事实③ callers 恰四）"
    );
    assert_eq!(
        vt::SLOT_FACTORY_CALL,
        0x6f078a00,
        "FUN_6f078a00 按槽调静态工厂（事实③轮1/2）"
    );
    assert_eq!(vt::BIT_GLUE_CHANNEL, 0x2, "TEST AL,0x2（事实③轮2 后处理）");
    assert_eq!(
        vt::BIT_ALT_CHANNEL,
        0x8000000,
        "TEST EAX,0x8000000（事实③轮2 否则分支）"
    );
    assert_eq!(
        vt::IFD_OFF_GLUE_FACTORY,
        0x100,
        "[IFD+0x100]=node+0x1c（事实③/⑤）"
    );
    assert_eq!(
        vt::IFD_OFF_ALT_CHANNEL,
        0x12c,
        "[IFD+0x12c]=node+0x20（事实③）"
    );
    assert_eq!(
        vt::ALT_CHANNEL_VALUE,
        0,
        "活注册器不写 node+0x20→该通道恒 0（事实③字节级事实）"
    );
    assert_eq!(
        vt::IFD_OFF_TYPE_BITS,
        0x48,
        "后处理只读创建体+0x48 位域（事实③/未决①）"
    );
    assert_eq!(
        vt::ERR_UNRECOGNIZED,
        "(%s//%d) Error, unrecognized frametype \"%s\"!",
        "全 miss 串@0x6f957f74（事实③轮3，E-0053 在档互证）"
    );
    assert_eq!(
        vt::ERR_BASE_NOT_IN_MAIN_VA,
        0x6f957fa4,
        "基名不在主表错误串址（事实③；内容未转录，模型不可达）"
    );
    // 事实⑤：IFD+0x2c 类型 id 读位（属性循环 puVar2[0xb]；0x430 行面属
    // framedef::ATTR_ROW_SIZE 已有锚，此处不重复）。
    assert_eq!(vt::IFD_OFF_TYPE_ID, 0x2c, "IFD+0x2c 类型 id（事实⑤）");
}

/// boot 一次装载（事实①②④）：类型名表 40=33+7、派生条目指**基型**工厂、
/// 运行时派生表 7 节点（node+0x24=record[3] 恒 0）、事件序=主表注册在前。
#[test]
fn boot_forty_type_names_seven_nodes() {
    let data = load();
    let ft = frame_types(&data);
    let reg = VariantRegistry::boot(&ft).expect("boot 变体注册");

    // 事实②步2：7 派生名也入类型名表，40 条=33+7。
    let tnames = reg.type_names();
    assert_eq!(tnames.len(), 40, "类型名表 40 条（事实②步2）");
    let main_n = tnames
        .iter()
        .filter(|e| matches!(e, TypeNameEntry::Main { .. }))
        .count();
    let derived_n = tnames
        .iter()
        .filter(|e| matches!(e, TypeNameEntry::Derived { .. }))
        .count();
    assert_eq!((main_n, derived_n), (33, 7), "33 主 + 7 派生（事实②步2）");

    // 主表条目：槽序/名/自有工厂（E-0030 主表行）。
    for t in ft.types() {
        let (index, factory_va) = main_of(tnames, t.name);
        assert_eq!(index, t.index, "{} 槽位", t.name);
        assert_eq!(factory_va, t.factory_va, "{} 自有工厂", t.name);
    }

    // 派生条目：指向**基型**工厂（node[7]，事实②步2），非派生工厂。
    for (name, base, derived_factory) in DERIVED_ROWS {
        let (base_index, base_factory_va) = derived_of(tnames, name);
        let bt = ft
            .get(base)
            .unwrap_or_else(|| panic!("基名 {base} 不在主表"));
        assert_eq!(base_index, bt.index, "{name} 基型槽位");
        assert_eq!(base_factory_va, bt.factory_va, "{name} 条目指基型工厂");
        assert_ne!(base_factory_va, derived_factory, "{name} 不得指派生工厂");
    }
    // 派生名与主表名不相交（40 条=33+7 为不重不漏计数）。
    for (name, _, _) in DERIVED_ROWS {
        assert!(ft.get(name).is_none(), "{name} 不得同时在主表");
    }

    // 事实②步4/5：运行时派生表 7 节点，表序=静态表序，node+0x24=record[3]=0。
    let nodes = reg.derived();
    assert_eq!(
        nodes.len(),
        vt::BOOT_RECORD_COUNT,
        "派生节点数=装载点记录数（事实①）"
    );
    for (i, (name, base, factory)) in DERIVED_ROWS.iter().enumerate() {
        assert_eq!(nodes[i].name, *name, "第 {i} 节点名（表序=注册序）");
        assert_eq!(nodes[i].base, *base, "第 {i} 节点基名（node+0x18 承载）");
        assert_eq!(
            nodes[i].factory_va, *factory,
            "第 {i} 节点派生工厂（node+0x1c）"
        );
        assert_eq!(
            nodes[i].record3, 0,
            "第 {i} 节点 record[3]（node+0x24，活档恒 0）"
        );
    }

    // 事件序（事实②注册器体：首调 FUN_6f07a930→逐记录；事实①：先于一切 FDF 解析）。
    let log = reg.log();
    assert!(matches!(log[0], VariantEvent::MainTableRegistered));
    for (i, (name, base, _)) in DERIVED_ROWS.iter().enumerate() {
        match &log[1 + i] {
            VariantEvent::VariantAdded { name: n, base: b } => {
                assert_eq!(
                    (n.as_str(), b.as_str()),
                    (*name, *base),
                    "第 {i} 条建入事件序"
                );
            }
            other => panic!("log[{}] 应为建入事件，遇 {other:?}", 1 + i),
        }
    }
    assert_eq!(log.len(), 8, "boot 事件总数=1 主表 + 7 建入");
    assert_eq!(
        reg.main_reg_count(),
        1,
        "FUN_6f07a930 计数（boot 注册器首调，事实②④）"
    );
}

/// 派发两层（事实③⑤）：主表直接命中→静态工厂；主表 miss→派生兜底→
/// **基型**工厂建 IFD、类型 id=基型槽位；全 miss→unrecognized。
#[test]
fn dispatch_main_then_derived_fallback() {
    let data = load();
    let ft = frame_types(&data);
    let reg = VariantRegistry::boot(&ft).expect("boot 变体注册");

    // 轮1：主表直接命中（FUN_6f078a00 按槽调静态工厂建 IFD）。
    match reg.dispatch("BUTTON") {
        VariantDispatch::MainHit { index, factory_va } => {
            assert_eq!(index, 3, "BUTTON 主表槽位（E-0016/E-0030）");
            assert_eq!(factory_va, 0x6f077720, "BUTTON 静态工厂");
        }
        other => panic!("BUTTON 应主表直接命中，遇 {other:?}"),
    }

    // 轮2：派生兜底逐行——基型工厂建 IFD、类型 id=基型（事实⑤：属性派发
    // 0x430 行/INHERITS APPLY 全走基型谱系）；变体工厂在节点 node+0x1c，
    // 经位域门装入 IFD+0x100（见 install_channels_bit_gate_order）。
    for (name, base, derived_factory) in DERIVED_ROWS {
        match reg.dispatch(name) {
            VariantDispatch::DerivedFallback {
                base_index,
                base_factory_va,
                node,
            } => {
                let bt = ft
                    .get(base)
                    .unwrap_or_else(|| panic!("基名 {base} 不在主表"));
                assert_eq!(base_index, bt.index, "{name} 类型 id=基型槽位（事实⑤）");
                assert_eq!(
                    base_factory_va, bt.factory_va,
                    "{name} 基型工厂建 IFD（事实③轮2）"
                );
                assert_eq!(
                    node.factory_va, derived_factory,
                    "{name} 派生工厂=node+0x1c"
                );
                assert_eq!(node.name, name);
                assert_eq!(node.base, base);
            }
            other => panic!("{name} 应派生兜底，遇 {other:?}"),
        }
    }
    // 无 GLUE 前缀两变体同走兜底（E-0030 命名勘误：仅 5 条=GLUE+基名）。
    assert!(matches!(
        reg.dispatch("SLASHCHATBOX"),
        VariantDispatch::DerivedFallback { .. }
    ));
    assert!(matches!(
        reg.dispatch("TIMERTEXT"),
        VariantDispatch::DerivedFallback { .. }
    ));
    // 硬锚抽查两条（E-0030 主表行）：GLUEBUTTON→BUTTON(3, 0x6f077720)、
    // TIMERTEXT→TEXT(6, 0x6f0777b0)。
    match reg.dispatch("GLUEBUTTON") {
        VariantDispatch::DerivedFallback {
            base_index,
            base_factory_va,
            ..
        } => {
            assert_eq!((base_index, base_factory_va), (3, 0x6f077720));
        }
        other => panic!("GLUEBUTTON 应派生兜底，遇 {other:?}"),
    }
    match reg.dispatch("TIMERTEXT") {
        VariantDispatch::DerivedFallback {
            base_index,
            base_factory_va,
            ..
        } => {
            assert_eq!((base_index, base_factory_va), (6, 0x6f0777b0));
        }
        other => panic!("TIMERTEXT 应派生兜底，遇 {other:?}"),
    }

    // 轮3：全 miss（精确比对，大小写不折叠——Ordinal_590 哈希未证，先例同
    // frametype::resolve 契约）。错误串形态钉 0x6f957f74 原文。
    for miss in ["NOPE", "", "gluebutton", "GLUE"] {
        assert!(
            matches!(reg.dispatch(miss), VariantDispatch::Unrecognized),
            "{miss} 应全 miss"
        );
    }

    // 与 E-0030 resolve 的一致性（同表同序）：dispatch 兜底命中的行 == resolve
    // 派生命中行的基名/工厂逐字段。
    for (name, base, factory) in DERIVED_ROWS {
        match ft.resolve(name) {
            Some(Resolved::Derived(d)) => {
                assert_eq!((d.name, d.base, d.factory_va), (name, base, factory));
            }
            other => panic!("resolve({name}) 应派生命中，遇 {other:?}"),
        }
    }

    // E-0065 ⑦ 收口对齐：GLUE 工厂不在工厂层 33 型（factory("GLUEBUTTON")=None），
    // 由本面派生兜底+IFD+0x100 换装承载（事实⑤之解）。
    assert!(war3::framedef::factory("GLUEBUTTON").is_none());
    for (name, _, _) in DERIVED_ROWS {
        assert!(
            war3::framedef::factory(name).is_none(),
            "{name} 不得出现在工厂层 33 型"
        );
    }
}

/// 位域门装入规则（事实③轮2 后处理）：TEST AL,0x2 在前命中→IFD+0x100←node+0x1c；
/// 否则 TEST EAX,0x8000000 命中→IFD+0x12c←node+0x20（活注册器恒不写→恒 0）。
///
/// 逐型 +0x48 位取值表未证（e0173.md 未决①，IFD ctor 带归 E-0051 刀面）——
/// 此处仅以合成位值验证**规则机制**，不宣称任何真实型的位取值。
#[test]
fn install_channels_bit_gate_order() {
    let data = load();
    let reg = boot(&data);
    let node = reg.find_derived("GLUEBUTTON").expect("GLUEBUTTON 节点在档");

    // 位 0x2 命中：Glue 工厂装入 IFD+0x100（=node+0x1c 派生工厂）。
    let r = install_channels(0x2, node);
    assert_eq!(r.glue_factory, Some(node.factory_va));
    assert_eq!(r.alt_factory, None);
    // 位 0x8000000（位 0x2 未命中）：+0x12c 通道 ← node+0x20 恒 0。
    let r = install_channels(0x8000000, node);
    assert_eq!(r.glue_factory, None);
    assert_eq!(
        r.alt_factory,
        Some(vt::ALT_CHANNEL_VALUE),
        "node+0x20 恒 0（事实③）"
    );
    // 双位同置：位 0x2 优先（「否则」分支结构）。
    let r = install_channels(0x2 | 0x8000000, node);
    assert_eq!(r.glue_factory, Some(node.factory_va));
    assert_eq!(r.alt_factory, None, "位 0x2 命中则不走 +0x12c 通道");
    // 零位：两通道皆不装。
    let r = install_channels(0, node);
    assert_eq!(r.glue_factory, None);
    assert_eq!(r.alt_factory, None);
}

/// 时机（事实④）：boot 一次后，逐装载会话只做主表幂等重建（FUN_6f066590
/// 头调 FUN_6f07a930），**派生表不重走**（只在 FUN_6f0280e0 一次）。
#[test]
fn reload_main_idempotent_derived_once() {
    let data = load();
    let mut reg = boot(&data);
    let before_names: Vec<TypeNameEntry> = reg.type_names().to_vec();
    let before_derived = reg.derived().to_vec();

    reg.reload_main();
    assert_eq!(
        reg.main_reg_count(),
        2,
        "FUN_6f07a930 计数=boot 首调+装载会话头"
    );
    assert_eq!(
        reg.type_names(),
        before_names.as_slice(),
        "主表幂等重建=状态不变"
    );
    assert_eq!(
        reg.derived(),
        before_derived.as_slice(),
        "派生表不重走（事实④）"
    );
    // 事件面：仅一条主表注册，无新建入/告警。
    assert_eq!(reg.log().len(), 9);
    assert!(matches!(
        reg.log().last(),
        Some(VariantEvent::MainTableRegistered)
    ));

    // 再一次装载会话同形（幂等）。
    reg.reload_main();
    assert_eq!(reg.main_reg_count(), 3);
    assert_eq!(reg.derived().len(), 7);
}

/// 注册器查重（事实②步3）：运行时派生表同名→告警 0x6f9569d8 串。
/// 告警后的处置（跳过/覆盖）未证——模型取不动作（不动既有节点、不建入），
/// 现实路径 boot 一次不触发；此测试钉「告警+状态不变」契约。
#[test]
fn duplicate_warning_no_state_change() {
    let data = load();
    let mut reg = boot(&data);
    let before_names: Vec<TypeNameEntry> = reg.type_names().to_vec();
    let before_derived = reg.derived().to_vec();

    reg.register_derived_record("GLUEBUTTON", "BUTTON", 0x6f025f10, 0)
        .expect("重复记录参数本身合法");
    assert!(matches!(
        reg.log().last(),
        Some(VariantEvent::DuplicateHandlerWarned { name }) if name == "GLUEBUTTON"
    ));
    assert_eq!(
        reg.type_names(),
        before_names.as_slice(),
        "告警后不动类型名表（处置未证→不动作）"
    );
    assert_eq!(reg.derived(), before_derived.as_slice(), "告警后不动派生表");
}

/// 基名不在主表→形态自校拒绝（E-0030 `DerivedBaseUnknown` 先例同款；
/// 原版 FUN_6f078c70 失败面未证=沿留，真实档结构性不可达）。
#[test]
fn base_not_in_main_self_check() {
    let data = load();
    let mut reg = boot(&data);
    let before_derived = reg.derived().to_vec();

    let err = reg
        .register_derived_record("XVAR", "NOSUCHBASE", 0x6f025f10, 0)
        .expect_err("基名不在主表必须拒绝");
    assert_eq!(
        err,
        war3::fdf::registry::VariantError::BaseNotInMain {
            base: "NOSUCHBASE".into()
        }
    );
    assert_eq!(reg.derived(), before_derived.as_slice(), "拒绝后状态不变");
    // 主表名可作基名（主表 33 型闭包）。
    reg.register_derived_record("XVAR", "TEXT", 0x6f025e90, 0)
        .expect("主表内基名应通过");
    assert_eq!(reg.derived().len(), 8, "新记录建入");
    // 新建入节点 record[3] 原样承载（不解释语义）。
    assert_eq!(reg.derived()[7].record3, 0);
}
