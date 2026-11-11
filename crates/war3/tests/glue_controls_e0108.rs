//! E-0108 证据检查：glue 控件族静态契约活档互证。
//!
//! 期望值取自 docs/evidence/e0108.md 事实①-⑤ 与摘要
//! `evidence/summaries/e0108-ctrl-family.txt`（§1 家族总表 / §2 派生表 / §4 槽位
//! 语义 / §5 行为横切面），不从实现输出倒推。语料缺失/任何一处活档字节与编入
//! 常量不符 = 测试红，不做跳过。

mod common;

use common::sha256;
use std::path::Path;
use war3::glue::controls::{
    baseline, behavior, event_key, read_derivation_table, ControlParent, Creation, BASE_CLASSES,
    CONTROL_FAMILY, DERIVATION_ROWS, DERIVATION_ROW_COUNT, SUB_TABLE_SLOTS,
};
use war3::glue::overrides::SLOT3_BASELINE_VA;
use war3::pe::PeImage;
use war3::rtti;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn load() -> Vec<u8> {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与登记不符"
    );
    data
}

/// ① 家族总表常量面（E-0108 事实①②③关键字段锚；期望值逐项取自摘要 §1）。
#[test]
fn family_table_matches_e0108_summary() {
    assert_eq!(CONTROL_FAMILY.len(), 8);

    let expect: [(
        &str,
        u32,
        u32,
        Option<u32>,
        Option<u32>,
        ControlParent,
        u32,
        u32,
    ); 8] = [
        // (class, main_vt, main_slots, sub_vt, size, parent, ctor, dtor)
        (
            "CGlueButtonWar3",
            0x6f97_5d40,
            68,
            Some(0x6f97_5e54),
            Some(0x1e8),
            ControlParent::ButtonFrame,
            0x6f28_8700,
            0x6f28_9930,
        ),
        (
            "CGlueTextButtonWar3",
            0x6f97_5e7c,
            68,
            Some(0x6f97_5f90),
            Some(0x1fc),
            ControlParent::TextButtonFrame,
            0x6f28_8800,
            0x6f28_9a30,
        ),
        (
            "CGlueCheckBoxWar3",
            0x6f97_7a44,
            68,
            Some(0x6f97_7b58),
            Some(0x1f0),
            ControlParent::CheckBox,
            0x6f28_8740,
            0x6f28_9970,
        ),
        (
            "CGluePopupMenuWar3",
            0x6f97_5fb8,
            68,
            Some(0x6f97_60cc),
            Some(0x1fc),
            ControlParent::PopupMenu,
            0x6f28_87c0,
            0x6f28_99f0,
        ),
        (
            "CGlueEditBoxWar3",
            0x6f97_60f4,
            69,
            Some(0x6f97_620c),
            Some(0x278),
            ControlParent::EditBox,
            0x6f28_8780,
            0x6f28_99b0,
        ),
        (
            "CGlueToolTipWar3",
            0x6f97_73b8,
            58,
            Some(0x6f97_74a4),
            None,
            ControlParent::Frame,
            0x6f28_8840,
            0x6f28_9a70,
        ),
        (
            "CSimpleGlueFrame",
            0x6f95_ce64,
            27,
            None,
            None,
            ControlParent::SimpleFrame,
            0x6f0c_1730,
            0x6f0c_17d0,
        ),
        (
            "CScreenFrame",
            0x6f95_d2e4,
            57,
            Some(0x6f95_d3cc),
            None,
            ControlParent::Frame,
            0x6f0c_9bf0,
            0x6f0c_9d20,
        ),
    ];
    for (c, e) in CONTROL_FAMILY.iter().zip(expect) {
        let (class, main_vt, main_slots, sub_vt, size, parent, ctor, dtor) = e;
        assert_eq!(c.class, class, "{class} 类名");
        assert_eq!(c.main_vt, main_vt, "{class} 主 vt");
        assert_eq!(c.main_slots, main_slots, "{class} 主表槽数");
        assert_eq!(c.sub_vt, sub_vt, "{class} 次表");
        assert_eq!(c.size, size, "{class} 对象大小（None=未决①不猜）");
        assert_eq!(c.parent, parent, "{class} 父类归族");
        assert_eq!(c.ctor_va, ctor, "{class} ctor");
        assert_eq!(c.dtor_va, dtor, "{class} dtor");
        assert_eq!(c.rtti, format!(".?AV{class}@@"), "{class} RTTI 修饰名");
    }

    // 覆写集锚（事实③全表抽全对照）
    let by_class = |name: &str| {
        CONTROL_FAMILY
            .iter()
            .find(|c| c.class == name)
            .unwrap_or_else(|| panic!("缺 {name}"))
    };
    assert_eq!(
        by_class("CGlueButtonWar3").overrides,
        &[1, 3, 10, 34, 35, 59, 62, 63, 66]
    );
    assert_eq!(
        by_class("CGlueTextButtonWar3").overrides,
        &[1, 3, 10, 34, 35, 59, 60, 62, 63, 66]
    );
    assert_eq!(
        by_class("CGlueCheckBoxWar3").overrides,
        &[1, 3, 27, 34, 35, 59, 62, 63, 66]
    );
    assert_eq!(
        by_class("CGluePopupMenuWar3").overrides,
        &[1, 3, 14, 21, 26, 27, 34, 35, 50, 60, 66]
    );
    assert_eq!(
        by_class("CGlueEditBoxWar3").overrides,
        &[
            1, 3, 11, 14, 15, 16, 20, 21, 22, 24, 25, 26, 27, 34, 35, 39, 40, 43, 44, 49, 60, 66,
            68
        ]
    );
    assert_eq!(by_class("CGlueToolTipWar3").overrides, &[1, 25, 57]);
    assert_eq!(
        by_class("CSimpleGlueFrame").overrides,
        &[0, 2, 5, 14, 20, 21, 23, 24, 25, 26]
    );
    assert_eq!(by_class("CScreenFrame").overrides, &[1, 11, 27, 28, 29]);

    // 行为横切锚（§5）：tooltip 串偏移/点击音/贴图表/缓存
    let b = by_class("CGlueButtonWar3");
    assert_eq!(b.tooltip_str_off, Some(0x1e4));
    assert_eq!(b.click_sound, Some(behavior::CLICK_SOUND));
    assert_eq!(b.texture_name_table, Some(0x6f95_b2f4));
    assert_eq!(b.texture_cache_global, Some(0x6fb_b9eb8));
    assert_eq!(by_class("CGlueTextButtonWar3").tooltip_str_off, Some(0x1f8));
    assert_eq!(by_class("CGlueCheckBoxWar3").tooltip_str_off, Some(0x1ec));
    assert_eq!(
        by_class("CGlueCheckBoxWar3").click_sound,
        Some(behavior::CHECK_SOUND)
    );
    assert_eq!(
        by_class("CGlueCheckBoxWar3").texture_name_table,
        Some(0x6f95_b848)
    );
    assert_eq!(
        by_class("CGlueCheckBoxWar3").texture_cache_global,
        Some(0x6fb_b9ebc)
    );
    assert_eq!(by_class("CGluePopupMenuWar3").tooltip_str_off, Some(0x1f8));
    assert_eq!(by_class("CGlueEditBoxWar3").tooltip_str_off, Some(0x274));

    // 事件键族（§5 类别键全集）
    assert_eq!(
        by_class("CGlueButtonWar3").event_keys,
        &[event_key::BUTTON_BASE_SELF, event_key::CONTROL_ACTIVATE]
    );
    assert_eq!(
        by_class("CGluePopupMenuWar3").event_keys,
        &[
            event_key::MENU_BASE,
            event_key::MENU_SELECT,
            event_key::MENU_OPEN,
            event_key::MENU_CLOSE,
            event_key::MENU_ITEM,
            event_key::POPUP_4013,
        ]
    );
    assert_eq!(
        by_class("CGlueEditBoxWar3").event_keys,
        &[event_key::CONTROL_ACTIVATE, event_key::EDITBOX_PAYLOAD]
    );
    assert_eq!(
        by_class("CScreenFrame").event_keys,
        &[event_key::SCREEN_PRE_RENDER]
    );
}

/// ② 创建路径锚（事实⑤）：派生表五控件工厂行 + ToolTip/SGF/CScreenFrame 调用点。
#[test]
fn creation_paths_match_e0108_fact5() {
    let by_class = |name: &str| {
        CONTROL_FAMILY
            .iter()
            .find(|c| c.class == name)
            .unwrap_or_else(|| panic!("缺 {name}"))
    };
    match &by_class("CGlueButtonWar3").creation {
        Creation::DerivationPlus {
            row,
            factory,
            second_caller,
        } => {
            assert_eq!(
                (*row, *factory, *second_caller),
                (0, 0x6f02_5f10, 0x6f29_3890)
            );
        }
        other => panic!("Button 创建路径形不符：{other:?}"),
    }
    let factories = [
        ("CGlueTextButtonWar3", 1usize, 0x6f02_5f90u32),
        ("CGlueCheckBoxWar3", 2, 0x6f02_6010),
        ("CGluePopupMenuWar3", 3, 0x6f02_6090),
        ("CGlueEditBoxWar3", 4, 0x6f02_6110),
    ];
    for (name, row, factory) in factories {
        match &by_class(name).creation {
            Creation::Derivation { row: r, factory: f } => {
                assert_eq!((*r, *f), (row, factory), "{name} 派生表行/工厂");
            }
            other => panic!("{name} 创建路径形不符：{other:?}"),
        }
    }
    assert_eq!(
        by_class("CGlueToolTipWar3").creation,
        Creation::Callers(&[behavior::TOOLTIP_START])
    );
    assert_eq!(
        by_class("CSimpleGlueFrame").creation,
        Creation::Callers(&[0x6f09_5cb0, 0x6f39_00a0, 0x6f39_01d0, 0x6f39_3530])
    );
    assert_eq!(
        by_class("CScreenFrame").creation,
        Creation::Callers(&[0x6f2a_78c0, 0x6f0c_9fa0, 0x6f34_9fa0])
    );

    // 派生表七行常量（§2；与 CONTROL_FAMILY 前 5 行交叉：工厂/大小/ctor 三字段互证）
    assert_eq!(DERIVATION_ROWS.len(), DERIVATION_ROW_COUNT);
    for (i, row) in DERIVATION_ROWS.iter().enumerate() {
        assert_eq!(row.name.len(), row.name.trim().len(), "row{i} 名无空白");
    }
    let names: Vec<&str> = DERIVATION_ROWS.iter().map(|r| r.name).collect();
    assert_eq!(
        names,
        vec![
            "GLUEBUTTON",
            "GLUETEXTBUTTON",
            "GLUECHECKBOX",
            "GLUEPOPUPMENU",
            "GLUEEDITBOX",
            "SLASHCHATBOX",
            "TIMERTEXT"
        ]
    );
    for (i, (row, contract)) in DERIVATION_ROWS
        .iter()
        .zip(CONTROL_FAMILY.iter().take(5))
        .enumerate()
    {
        match contract.creation {
            Creation::Derivation { row: r, factory }
            | Creation::DerivationPlus {
                row: r, factory, ..
            } => {
                assert_eq!(r, i, "GLUE 五控件派生表行序");
                assert_eq!(row.factory, factory, "row{i} 工厂两表一致");
            }
            _ => unreachable!("前 5 类必为派生表通道"),
        }
        assert_eq!(row.size, contract.size.unwrap(), "row{i} 大小两表一致");
        assert_eq!(row.ctor_va, contract.ctor_va, "row{i} ctor 两表一致");
    }
    // 后两行非八类成员（E-0030 派生表全量如实编入）
    assert_eq!(DERIVATION_ROWS[5].base, "EDITBOX");
    assert_eq!(DERIVATION_ROWS[6].base, "TEXT");
}

/// ③ 基类链与基线锚（事实①②）：六基类表 + CControl/CFrame/CSimpleFrame/CListBox 基线。
#[test]
fn base_chain_and_baselines_match_e0108() {
    let expect: [(&str, u32, u32); 6] = [
        ("CButtonFrame", 0x6f95_b318, 0x6f0a_aac0),
        ("CTextButtonFrame", 0x6f95_bf60, 0x6f0b_2010),
        ("CCheckBox", 0x6f95_b884, 0x6f0a_c180),
        ("CPopupMenu", 0x6f95_c358, 0x6f0b_37d0),
        ("CEditBox", 0x6f95_bcbc, 0x6f0a_e290),
        ("CSimpleFrame", 0x6f95_c8a4, 0x6f0b_8c00),
    ];
    assert_eq!(BASE_CLASSES.len(), 6);
    for (b, e) in BASE_CLASSES.iter().zip(expect) {
        assert_eq!((b.class, b.vtable_va, b.base_ctor_va), e);
    }
    // 归族查询闭环
    for c in &CONTROL_FAMILY {
        match c.parent {
            ControlParent::Frame => assert!(
                c.parent.base_class().is_none(),
                "{} CFrame 直系无基类表项",
                c.class
            ),
            p => {
                let bc = p.base_class().expect("基类表项");
                assert_eq!(bc.class.chars().next(), Some('C'));
            }
        }
    }
    // E-0052 未决③补锚：TEXTBUTTON/EDITBOX 运行时类（登记于 E-0108）
    assert!(BASE_CLASSES.iter().any(|b| b.class == "CTextButtonFrame"));
    assert!(BASE_CLASSES.iter().any(|b| b.class == "CEditBox"));

    assert_eq!(baseline::CCONTROL_VT, 0x6f95_cbf4);
    assert_eq!(baseline::CCONTROL_SLOTS, 68);
    assert_eq!(baseline::CFRAME_VT, 0x6f95_a760);
    assert_eq!(baseline::CFRAME_SLOTS, 57);
    assert_eq!(baseline::CSIMPLEFRAME_VT, 0x6f95_c8a4);
    assert_eq!(baseline::CSIMPLEFRAME_SLOTS, 27);
    assert_eq!(baseline::CLISTBOX_VT, 0x6f97_6390);
    assert_eq!(baseline::CLISTBOX_SLOTS, 95);
    // 槽3 基线与屏族（E-0064 overrides）同址对合
    assert_eq!(behavior::SLOT3_BASELINE, SLOT3_BASELINE_VA);
    assert_eq!(behavior::SLOT3_BASELINE, 0x6f09_b470);
}

/// ④ 活档互证：8 类主表 RTTI 链类名/覆写槽值落 .text/相邻表跨度自洽。
#[test]
fn family_vtables_rtti_live() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    for c in &CONTROL_FAMILY {
        let vt = rtti::read_vtable(&image, c.main_vt)
            .unwrap_or_else(|e| panic!("{} 主表读取失败：{e:?}", c.class));
        assert_eq!(vt.len(), c.main_slots as usize, "{} 主表槽数", c.class);
        // RTTI 链取 vt[-1]（MSVC 布局 COL 指针在槽 0 前；8/8 实证——read_vtable
        // 的表尾 locator 依赖相邻表形态，SGF 表尾邻非 COL，不用它断言类名）。
        let col_word = image
            .read_u32(image.va_to_rva(c.main_vt - 4).expect("vt[-1] 不在映射"))
            .expect("vt[-1] 读不出");
        let locator = rtti::read_locator(&image, col_word)
            .unwrap_or_else(|| panic!("{} vt[-1] 非本类 COL（0x{col_word:08x}）", c.class));
        assert_eq!(
            locator.type_descriptor.raw_name, c.rtti,
            "{} RTTI 修饰名",
            c.class
        );
        assert_eq!(
            rtti::demangle_class_name(locator.type_descriptor.raw_name),
            Some(c.class)
        );
        // 覆写槽值全部落 .text（事实③覆写体实锚）
        for &slot in c.overrides {
            let va = vt
                .slot(slot as usize)
                .unwrap_or_else(|| panic!("{} 槽{slot} 越界", c.class));
            assert!(
                rtti::is_code(&image, va),
                "{} 槽{slot}=0x{va:08x} 不在 .text",
                c.class
            );
        }
        // ctor/dtor/工厂/调用点全部落 .text
        assert!(rtti::is_code(&image, c.ctor_va), "{} ctor", c.class);
        assert!(rtti::is_code(&image, c.dtor_va), "{} dtor", c.class);
        match c.creation {
            Creation::Derivation { factory, .. } | Creation::DerivationPlus { factory, .. } => {
                assert!(rtti::is_code(&image, factory), "{} 工厂", c.class);
            }
            Creation::Callers(list) => {
                for &va in list {
                    assert!(rtti::is_code(&image, va), "{} 调用点 0x{va:08x}", c.class);
                }
            }
        }
    }

    // 相邻表跨度自洽（摘要 §1 布局：主表跨度=(槽数+1)*4 含 RTTI 指针槽；次表九槽族 0x28）
    let spans: [(u32, u32, u32); 10] = [
        // (from, to, expect_delta)
        (0x6f97_5d40, 0x6f97_5e54, 69 * 4), // Button 主 → Button 次
        (0x6f97_5e54, 0x6f97_5e7c, 10 * 4), // Button 次 → TextButton 主
        (0x6f97_5e7c, 0x6f97_5f90, 69 * 4), // TextButton 主 → 次
        (0x6f97_5f90, 0x6f97_5fb8, 10 * 4), // TextButton 次 → PopupMenu 主
        (0x6f97_5fb8, 0x6f97_60cc, 69 * 4), // PopupMenu 主 → 次
        (0x6f97_60cc, 0x6f97_60f4, 10 * 4), // PopupMenu 次 → EditBox 主
        (0x6f97_60f4, 0x6f97_620c, 70 * 4), // EditBox 主（69 槽）→ 次
        (0x6f97_73b8, 0x6f97_74a4, 59 * 4), // ToolTip 主（58 槽）→ 次
        (0x6f97_7a44, 0x6f97_7b58, 69 * 4), // CheckBox 主 → 次
        (0x6f95_d2e4, 0x6f95_d3cc, 58 * 4), // CScreenFrame 主（57 槽）→ 次
    ];
    for (from, to, expect) in spans {
        assert_eq!(to - from, expect, "表跨度 0x{from:08x}→0x{to:08x}");
    }

    // 次表：有编 VA 的七类各 9 槽（0xb4 多基九槽族；read_vtable 遇下一表 COL 止）。
    for c in &CONTROL_FAMILY {
        if let Some(sub) = c.sub_vt {
            let vt = rtti::read_vtable(&image, sub)
                .unwrap_or_else(|e| panic!("{} 次表读取失败：{e:?}", c.class));
            assert_eq!(vt.len(), SUB_TABLE_SLOTS as usize, "{} 次表槽数", c.class);
        }
    }
}

/// ⑤ 活档互证：基类链 RTTI + CControl 基线锚槽（槽2=注册原语/槽3=分发基线）。
#[test]
fn base_chain_rtti_and_ccontrol_slots_live() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    for b in &BASE_CLASSES {
        // RTTI 链取 vt[-1]（COL 在槽 0 前，MSVC 标准；基类表尾邻不保证是本类 COL）
        let col_word = image
            .read_u32(
                image
                    .va_to_rva(b.vtable_va - 4)
                    .expect("基类 vt[-1] 不在映射"),
            )
            .expect("基类 vt[-1] 读不出");
        let locator = rtti::read_locator(&image, col_word)
            .unwrap_or_else(|| panic!("{} vt[-1] 非本类 COL（0x{col_word:08x}）", b.class));
        let raw = locator.type_descriptor.raw_name;
        assert_eq!(
            rtti::demangle_class_name(raw),
            Some(b.class),
            "基类 RTTI 名（raw={raw}）"
        );
        assert!(rtti::is_code(&image, b.base_ctor_va), "{} 基构造", b.class);
    }

    // CControl 基线锚：槽2=FUN_6f056af0（E-0101/E-0115 观察者注册原语）、
    // 槽3=0x6f09b470（屏族/控件族同址分发基线）
    let ccontrol = rtti::read_vtable(&image, baseline::CCONTROL_VT).expect("CControl 表读取失败");
    assert_eq!(ccontrol.len(), baseline::CCONTROL_SLOTS as usize);
    assert_eq!(
        ccontrol.slot(2),
        Some(behavior::OBSERVER_REGISTER),
        "CControl 槽2=观察者注册原语"
    );
    assert_eq!(
        ccontrol.slot(3),
        Some(behavior::SLOT3_BASELINE),
        "CControl 槽3=事件分发器基线"
    );

    // 五控件基类父表 vs 控件主表：覆写槽外共享基值抽验（Button 槽59 点击音面
    // 摘要 §4 槽3 共享同址 0x6f0aac60——Button/TextButton 同体）
    let button_vt = rtti::read_vtable(&image, 0x6f97_5d40).expect("Button 主表");
    let text_vt = rtti::read_vtable(&image, 0x6f97_5e7c).expect("TextButton 主表");
    assert_eq!(button_vt.slot(3), Some(0x6f0a_ac60), "Button 槽3 覆写值");
    assert_eq!(
        text_vt.slot(3),
        Some(0x6f0a_ac60),
        "TextButton 槽3 与 Button 共享同址"
    );
    assert_eq!(button_vt.slot(59), Some(0x6f29_6000), "Button 槽59 覆写值");
    assert_eq!(button_vt.slot(62), Some(0x6f0a_ab80), "Button 槽62 覆写值");
    assert_eq!(button_vt.slot(63), Some(0x6f0a_ad60), "Button 槽63 覆写值");
}

/// ⑥ 活档互证：派生表七行复读全等（E-0030 数据面 × E-0108 工厂闭环第三源）。
#[test]
fn derivation_table_live_matches_constants() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    let rows = read_derivation_table(&image).expect("派生表读取失败");
    assert_eq!(rows.len(), DERIVATION_ROW_COUNT);
    for (i, (live, c)) in rows.iter().zip(DERIVATION_ROWS.iter()).enumerate() {
        assert_eq!(live.name, c.name, "row{i} 名");
        assert_eq!(live.base, c.base, "row{i} 基名");
        assert_eq!(live.factory, c.factory, "row{i} 工厂");
        assert_eq!(live.tail, 0, "row{i} 尾恒 0");
        assert!(
            rtti::is_code(&image, live.factory),
            "row{i} 工厂 0x{:08x} 不在 .text",
            live.factory
        );
    }
}
