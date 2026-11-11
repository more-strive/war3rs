//! E-0065 证据检查：帧定义体系三层静态面 × 活档互证。
//!
//! 期望值取自 docs/EVIDENCE.md E-0052（工厂/包装/RTTI 三层映射）、E-0053（施加 33 槽 +
//! 层级树 32 边 + 逐型拷贝集）、E-0054（四委派边）、E-0050H/E-0027（施加分发表），
//! 不从实现输出倒推。静态表与冻结 Game.dll 双向校验：注册表（E-0030 读取面）与
//! 施加分发表 `0x6fb66028` 活档逐值互证——转录错位即红。语料缺失=测试红，不跳过。

mod common;

use common::sha256;
use std::path::Path;
use war3::framedef::{
    ancestor_chain, apply_slot, factory, wrapper_for, EdgeShape, APPLY, APPLY_TABLE_TERMINATOR,
    APPLY_TABLE_VA, DEFAULT_FACTORY_VA, FACTORIES, IFD_CTOR_BAND, RUNTIME_CTOR_BAND,
    TYPES_WITHOUT_WRAPPER, WRAPPERS,
};
use war3::frametype::FrameTypes;
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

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

/// ① 注册表工厂层 33 项 × 活档注册表（E-0030 读取面）逐槽互证：
/// 名、工厂址、槽序全等；默认工厂锚。
#[test]
fn factories_match_live_registry() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    let reg = FrameTypes::parse(&pe).expect("注册表解析");
    let types = reg.types();
    assert_eq!(types.len(), FACTORIES.len(), "33 型");

    for (i, f) in FACTORIES.iter().enumerate() {
        let t = &types[i];
        assert_eq!(f.slot as usize, i, "槽位自洽");
        assert_eq!(f.name, t.name, "第 {i} 槽类型名与活档注册表不等");
        assert_eq!(
            f.factory_va, t.factory_va,
            "{} 工厂址与活档注册表不等（静态转录 vs E-0030 读取面）",
            f.name
        );
    }
    assert_eq!(
        DEFAULT_FACTORY_VA,
        reg.default_factory_va(),
        "默认工厂 0x6f073bc0"
    );
}

/// ② 施加层 33 槽值 × 活档分发表 `0x6fb66028` 逐值互证 + 槽 33 终哨 0x1bf。
#[test]
fn apply_table_anchors_live_dispatch_table() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    let read_u32 = |va: u32| -> u32 {
        let rva = pe.va_to_rva(va).expect("VA 不在映像内");
        pe.read_u32(rva).expect("读 u32")
    };
    for (i, a) in APPLY.iter().enumerate() {
        let live = read_u32(APPLY_TABLE_VA + i as u32 * 4);
        assert_eq!(
            a.fn_va, live,
            "{} 施加槽 PTR_FUN_6fb66028[{i}] 与活档分发表不等",
            a.name
        );
    }
    assert_eq!(
        read_u32(APPLY_TABLE_VA + 33 * 4),
        APPLY_TABLE_TERMINATOR,
        "槽 33 终哨 0x1bf（E-0050H）"
    );
}

/// ③ 层级树不变量：33 节点 32 边单根 BASE、无环、全达、四尾派发边恰为 E-0054 四委派边。
#[test]
fn hierarchy_tree_invariants() {
    assert_eq!(APPLY.len(), 33);
    let roots: Vec<_> = APPLY.iter().filter(|a| a.parent.is_none()).collect();
    assert_eq!(roots.len(), 1, "单根");
    assert_eq!(roots[0].name, "BASE");

    let edges: Vec<_> = APPLY.iter().filter_map(|a| a.parent).collect();
    assert_eq!(edges.len(), 32, "32 边");

    // 无环 + 全达 BASE：每型的基链都终止于 BASE 且不超 33 步。
    for a in &APPLY {
        let chain = ancestor_chain(a.name).expect("基链");
        assert!(chain.len() <= 33, "{} 基链超长（环）", a.name);
        assert_eq!(*chain.last().unwrap(), "BASE", "{} 基链未达 BASE", a.name);
        assert_eq!(*chain.first().unwrap(), a.name);
    }
    // 深度锚：TEXTBUTTON 深 5（BASE←FRAME←SPRITE←CONTROL←BUTTON←TEXTBUTTON）。
    assert_eq!(
        ancestor_chain("TEXTBUTTON").unwrap(),
        vec!["TEXTBUTTON", "BUTTON", "CONTROL", "SPRITE", "FRAME", "BASE"]
    );
    // SIMPLE 子树经 SIMPLEFRAME 直挂 BASE（E-0053 树）。
    assert_eq!(
        ancestor_chain("SIMPLECHECKBOX").unwrap(),
        vec!["SIMPLECHECKBOX", "SIMPLEBUTTON", "SIMPLEFRAME", "BASE"]
    );

    // 四尾派发边恰为 E-0054 四委派边（形状逐一相符）。
    let tails: Vec<_> = APPLY
        .iter()
        .filter_map(|a| a.parent.map(|(p, s)| (a.name, p, s)))
        .filter(|(_, _, s)| *s != EdgeShape::Call)
        .collect();
    assert_eq!(tails.len(), 4, "恰四条尾派发边，实得 {tails:?}");
    assert!(tails.contains(&("BUTTON", "CONTROL", EdgeShape::TailJne)));
    assert!(tails.contains(&("RADIOGROUP", "CONTROL", EdgeShape::TailJne)));
    assert!(tails.contains(&("SIMPLETOP", "FRAME", EdgeShape::TailJne)));
    assert!(tails.contains(&("LISTBOX", "CONTROL", EdgeShape::TailJmp)));

    // 纯委派三槽（零自有拷贝零 helper，13B 守卫委派体）；LISTBOX 尾跳前有自有拷贝非纯委派。
    for name in ["BUTTON", "RADIOGROUP", "SIMPLETOP"] {
        assert!(
            apply_slot(name).unwrap().is_pure_delegate(),
            "{name} 应为纯委派"
        );
    }
    assert!(!apply_slot("LISTBOX").unwrap().is_pure_delegate());
}

/// ④ 类型 id 线索：判别实参==槽位 id；IFDFile.cpp 行号集合=={0x155..0x1b5 步进 3}；
/// 注册序与源码行序恰三处相邻倒挂（SPRITE/MESSAGE、MESSAGE/TEXT、LISTBOX/STATUSBAR）。
#[test]
fn type_id_line_and_ifd_lines() {
    for f in &FACTORIES {
        assert_eq!(f.discriminant, f.slot, "{} 判别实参应==槽位 id", f.name);
    }
    let mut lines: Vec<u32> = FACTORIES.iter().map(|f| f.ifd_line).collect();
    lines.sort_unstable();
    let expect: Vec<u32> = (0..33).map(|i| 0x155 + 3 * i).collect();
    assert_eq!(
        lines, expect,
        "IFDFile.cpp 行号集合 0x155..=0x1b5 步进 3 恰 33 值"
    );

    let inversions: Vec<(&str, &str)> = FACTORIES
        .windows(2)
        .filter(|w| w[0].ifd_line > w[1].ifd_line)
        .map(|w| (w[0].name, w[1].name))
        .collect();
    assert_eq!(
        inversions,
        vec![
            ("SPRITE", "MESSAGE"),
            ("MESSAGE", "TEXT"),
            ("LISTBOX", "STATUSBAR")
        ],
        "注册序与行序倒挂恰三对（E-0052 事实①）"
    );
}

/// ⑤ 分配包装层：25 项 ↔ 25 型 RTTI 命名层双射、8 无包装型恰为登记名单、
/// 两层构造带不相交零交集、行号 48..133 步进 3 缺口 {54,60,90}。
#[test]
fn wrapper_mapping_and_bands() {
    assert_eq!(WRAPPERS.len(), 25);

    // 双射：每包装的型在 33 注册型内且不重复；补集恰为 8 无包装型。
    let mut wrapped: Vec<&str> = WRAPPERS.iter().map(|w| w.type_name).collect();
    wrapped.sort_unstable();
    let mut sorted_no_wrapper = TYPES_WITHOUT_WRAPPER.to_vec();
    sorted_no_wrapper.sort_unstable();
    let mut all: Vec<&str> = wrapped.clone();
    all.extend(sorted_no_wrapper);
    all.sort_unstable();
    let mut registry_names: Vec<&str> = FACTORIES.iter().map(|f| f.name).collect();
    registry_names.sort_unstable();
    assert_eq!(all, registry_names, "25 包装 + 8 无包装 == 33 注册型");
    wrapped.dedup();
    assert_eq!(wrapped.len(), 25, "包装型不重复");

    // RTTI 类名 ↔ 类型名命名层双射（E-0052 事实⑥口径：剥 C 前缀后全等，
    // 或再剥 Frame 后缀相等——后者是容忍分支，如 CSpriteFrame→SPRITE；
    // CSimpleFrame→SIMPLEFRAME 属全等分支，Frame 是型名本体不剥）。
    for w in &WRAPPERS {
        let base = w.rtti_class.strip_prefix('C').unwrap_or(w.rtti_class);
        let direct = base.to_ascii_uppercase();
        let stripped = base.trim_end_matches("Frame").to_ascii_uppercase();
        assert!(
            direct == w.type_name || stripped == w.type_name,
            "{} 的 RTTI 类名 {} 双射失败",
            w.type_name,
            w.rtti_class
        );
    }

    // 两层构造带不相交、零交集（E-0052 事实①）。
    assert!(IFD_CTOR_BAND.1 <= RUNTIME_CTOR_BAND.0, "两层构造带应不相交");
    for f in &FACTORIES {
        assert!(
            IFD_CTOR_BAND.0 <= f.ctor_va && f.ctor_va < IFD_CTOR_BAND.1,
            "{} IFD 构造目标 0x{:x} 越带",
            f.name,
            f.ctor_va
        );
    }
    for w in &WRAPPERS {
        assert!(
            RUNTIME_CTOR_BAND.0 <= w.ctor_va && w.ctor_va < RUNTIME_CTOR_BAND.1,
            "{} 包装构造目标 0x{:x} 越带",
            w.type_name,
            w.ctor_va
        );
        assert!(
            FACTORIES.iter().all(|f| f.ctor_va != w.ctor_va),
            "{} 构造目标与工厂层交集非空",
            w.type_name
        );
    }

    // 行号域：48..133、升序唯一、三处登记缺口 54/60/90 不在列
    // （表内另有 96 与 117→121 段差，E-0052 未列入缺口清单，如实不作公式断言）。
    let mut lines: Vec<u32> = WRAPPERS.iter().map(|w| w.line).collect();
    lines.sort_unstable();
    let before = lines.len();
    lines.dedup();
    assert_eq!(lines.len(), before, "行号唯一");
    assert_eq!(*lines.first().unwrap(), 48);
    assert_eq!(*lines.last().unwrap(), 133);
    for gap in [54, 60, 90] {
        assert!(!lines.contains(&gap), "缺口 {gap} 不应有分配体（E-0052）");
    }

    // 尺寸界与 SIMPLETOP 离群（E-0019 未决闭合：0x8fc = CSimpleTop）。
    let sizes: Vec<u32> = WRAPPERS.iter().map(|w| w.size).collect();
    assert_eq!(*sizes.iter().min().unwrap(), 0x124);
    assert_eq!(*sizes.iter().max().unwrap(), 0x8fc);
    assert_eq!(wrapper_for("SIMPLETOP").unwrap().size, 0x8fc);
    assert_eq!(wrapper_for("SIMPLETOP").unwrap().rtti_class, "CSimpleTop");
}

/// ⑥ 拷贝集逐槽转录锚：总对数、代表槽逐偏移、helper 计数形态、纯拷贝带 helper=0 槽存在。
#[test]
fn copy_sets_transcribed() {
    // 总对数 123（25 个有拷贝槽合计；8 槽零拷贝——含 BASE 克隆链宿主与纯委派三槽）。
    let total: usize = APPLY.iter().map(|a| a.plain_copies.len()).sum();
    assert_eq!(total, 123, "无条件拷贝对总数");
    let zero_copy: Vec<&str> = APPLY
        .iter()
        .filter(|a| a.plain_copies.is_empty())
        .map(|a| a.name)
        .collect();
    assert_eq!(
        zero_copy,
        vec![
            "BASE",
            "BUTTON",
            "SCROLLBAR",
            "RADIOGROUP",
            "MODEL",
            "DIALOG",
            "SIMPLETOP",
            "SIMPLESTATUSBAR"
        ],
        "零拷贝槽恰 8 个（注册序）"
    );

    // 代表槽逐偏移（E-0053 摘要逐槽拷贝集）。
    assert_eq!(
        apply_slot("FRAME").unwrap().plain_copies,
        &[0x50, 0x54, 0x58, 0x80, 0x84, 0x88, 0x8c, 0x90, 0x94, 0x9c, 0xc4, 0xd4]
    );
    assert_eq!(apply_slot("FRAME").unwrap().plain_copies.len(), 12);
    assert_eq!(apply_slot("TEXT").unwrap().plain_copies.len(), 14);
    assert_eq!(
        apply_slot("SPRITE").unwrap().plain_copies,
        &[0x110, 0x114, 0x118]
    );
    assert_eq!(
        apply_slot("LISTBOX").unwrap().plain_copies,
        &[0x1b8, 0x1bc, 0x1c0, 0x1c4]
    );

    // 每槽偏移升序无重复（转录防错位自检）。
    for a in &APPLY {
        let mut sorted = a.plain_copies.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted, a.plain_copies, "{} 拷贝偏移应升序无重复", a.name);
    }

    // helper 计数形态锚（守卫/采纳不必 1:1——SPRITE 2/1、HIGHLIGHT 2/1；CONTROL 7/7）。
    let c = apply_slot("CONTROL").unwrap();
    assert_eq!((c.guard_calls, c.adopt_calls), (7, 7));
    let s = apply_slot("SPRITE").unwrap();
    assert_eq!((s.guard_calls, s.adopt_calls), (2, 1));
    let h = apply_slot("HIGHLIGHT").unwrap();
    assert_eq!((h.guard_calls, h.adopt_calls), (2, 1));
    let sf = apply_slot("SIMPLEFRAME").unwrap();
    assert_eq!(
        (sf.adopt_calls, sf.point_set_calls, sf.other_calls),
        (2, 2, 14),
        "SIMPLEFRAME 冷块两段体 helper 聚集"
    );
    let f = apply_slot("FRAME").unwrap();
    assert_eq!(
        (f.adopt_calls, f.point_set_calls),
        (3, 2),
        "FRAME 两点设置对"
    );

    // 全体 adopt 计数总和（33 槽被调形态转录总量锚：19 槽有采纳，合计 44）。
    let adopts: usize = APPLY.iter().map(|a| a.adopt_calls).sum();
    assert_eq!(adopts, 44, "引用计数采纳调用总数");
    assert_eq!(
        APPLY.iter().filter(|a| a.adopt_calls > 0).count(),
        19,
        "有采纳调用的槽数"
    );
}

/// API 冒烟：三类查询入口与基链方向。
#[test]
fn lookup_api_smoke() {
    assert_eq!(factory("LISTBOX").unwrap().ifd_size, 0x1d8);
    assert_eq!(factory("BASE").unwrap().ifd_line, 0x155);
    assert!(
        factory("GLUEBUTTON").is_none(),
        "派生名不在工厂层（走派生表，E-0030 面）"
    );
    assert!(wrapper_for("TEXT").is_none(), "TEXT 属无包装 8 型");
    assert_eq!(apply_slot("BASE").unwrap().fn_va, 0x6f06_e990);
    assert_eq!(apply_slot("SIMPLEMESSAGEFRAME").unwrap().fn_va, 0x6f08_e5c0);
}
