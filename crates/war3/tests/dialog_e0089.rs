//! E-0089 证据检查：glue 通用对话框族静态面（E-0084 消费产品化，Game.dll `.rdata`）。
//!
//! 期望值取自 E-0084 自足摘要 `evidence/summaries/e0083-dialog-family.txt`（双跑同哈希）
//! 与 E-0089 登记（CGameOverMenu vt 勘误的活档裁决），不从实现输出倒推。
//! 语料缺失=测试红，不做跳过。

mod common;

use common::sha256;
use std::path::Path;
use war3::dialog::{find, verify_generator, verify_generators, verify_registry, verify_row};
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
/// E-0084 自足摘要（勘误裁决的登记面）。
const E0084_SUMMARY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0083-dialog-family.txt"
);
/// E-0002 RTTI 类名全表（独立抽取互证面）。
const E0002_RTTI_NAMES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0002-rtti-all-classes.txt"
);

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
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

/// 脚本域组 17 类逐行活档互证（TD 名/COL 链/vt-4 回指/offset/槽数）。
#[test]
fn script_domain_registry_verifies_live() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    assert_eq!(verify_registry(&pe).expect("全注册表活档校验"), 34);
    assert_eq!(war3::dialog::SCRIPT_DOMAIN.len(), 17);
    for row in war3::dialog::SCRIPT_DOMAIN.iter() {
        verify_row(&pe, row).unwrap_or_else(|e| panic!("{} 活档校验失败：{e:?}", row.name));
    }
    // 槽数锚（E-0084 §1）。
    assert_eq!(find("CScriptDialogWar3").unwrap().slots, 32);
    assert_eq!(find("CTimerDialogWar3").unwrap().slots, 31);
    assert_eq!(find("CDialogButtonEventReg").unwrap().slots, 30);
    assert_eq!(find("CAllianceEventReg").unwrap().slots, 32);
    assert_eq!(find("CDialogEvent").unwrap().slots, 2);
    // 非多态根：CQuestNode 无 COL、无 vtable（TD 仅被嵌套引用）。
    let node = find("CQuestNode").unwrap();
    assert_eq!((node.col_va, node.vt_va, node.slots), (0, 0, 0));
    assert_eq!(node.raw_name, ".?AUCQuestNode@@");
}

/// 对局内组 12 类逐行活档互证；8 类带 +0xb4 次 9 槽表（同名 COL、offset=0xb4）。
#[test]
fn in_game_registry_verifies_live() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    assert_eq!(war3::dialog::IN_GAME.len(), 12);
    for row in war3::dialog::IN_GAME.iter() {
        verify_row(&pe, row).unwrap_or_else(|e| panic!("{} 活档校验失败：{e:?}", row.name));
    }
    let with_secondary: Vec<&str> = war3::dialog::IN_GAME
        .iter()
        .filter(|r| r.secondary.is_some())
        .map(|r| r.name)
        .collect();
    assert_eq!(
        with_secondary,
        vec![
            "CSuspendDialog",
            "CUnresponsiveDialog",
            "CSuspendPlayerSlot",
            "CGameResultDialog",
            "CChatDialog",
            "CLogDialog",
            "CChatEditBar",
            "CChatEditBox",
        ],
        "次表 8 对名单与 E-0084 §1 不符"
    );
    for row in war3::dialog::IN_GAME.iter() {
        if let Some(sec) = row.secondary {
            assert_eq!(sec.col_offset, 0xb4, "{} 次表 offset", row.name);
            assert_eq!(sec.slots, 9, "{} 次表槽数", row.name);
        }
    }
    // 槽数锚（E-0084 §1）。
    assert_eq!(find("CChatEditBox").unwrap().slots, 69);
    assert_eq!(find("CChatEditBar").unwrap().slots, 62);
    assert_eq!(find("CSuspendPlayerSlot").unwrap().slots, 57);
}

/// 共享基族 5 类活档互证（E-0084 §6b）。
#[test]
fn shared_bases_verify_live() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    for row in war3::dialog::SHARED_BASES.iter() {
        verify_row(&pe, row).unwrap_or_else(|e| panic!("{} 活档校验失败：{e:?}", row.name));
    }
    let expect = [
        ("CAgent", 24),
        ("CVariableEventReg", 31),
        ("RCString", 2),
        ("Integer", 6),
        ("FloatMini", 1),
    ];
    for (name, slots) in expect {
        assert_eq!(find(name).unwrap().slots, slots, "{name} 槽数");
    }
}

/// **CGameOverMenu vt 勘误裁决（E-0089）**：E-0084 详情档事实① 的
/// 「CGameOverMenu 0x6f98fb4c」系转录笔误——活档字节与本条自足摘要一致：
/// CGameOverMenu→0x6f990d20、CChatMode→0x6f98fb4c。
#[test]
fn gameovermenu_vtable_adjudication() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    let over = find("CGameOverMenu").unwrap();
    let mode = find("CChatMode").unwrap();
    // 登记值来自摘要；活档链（vt-4→COL→TD 名）在 verify_row 里已把两对配对钉死。
    assert_eq!(over.vt_va, 0x6f99_0d20);
    assert_eq!(over.col_va, 0x6fa8_7c88);
    assert_eq!(mode.vt_va, 0x6f98_fb4c);
    assert_eq!(mode.col_va, 0x6fa8_7be0);
    verify_row(&pe, over).expect("CGameOverMenu 链");
    verify_row(&pe, mode).expect("CChatMode 链");
    // 两表互不串位：vt-4 回指各归各。
    let over_back = pe.read_u32(pe.va_to_rva(over.vt_va - 4).unwrap()).unwrap();
    let mode_back = pe.read_u32(pe.va_to_rva(mode.vt_va - 4).unwrap()).unwrap();
    assert_eq!(over_back, over.col_va);
    assert_eq!(mode_back, mode.col_va);
    assert_ne!(over_back, mode_back);

    // 裁决来源锚：E-0084 自足摘要两行原文。
    let summary = std::fs::read_to_string(E0084_SUMMARY)
        .unwrap_or_else(|e| panic!("读不到 {E0084_SUMMARY}: {e}"));
    assert!(
        summary
            .lines()
            .any(|l| l.contains("CGameOverMenu") && l.contains("vt 0x6f990d20")),
        "摘要缺 CGameOverMenu→0x6f990d20 行"
    );
    assert!(
        summary
            .lines()
            .any(|l| l.contains("CChatMode") && l.contains("vt 0x6f98fb4c")),
        "摘要缺 CChatMode→0x6f98fb4c 行"
    );
}

/// InstanceGenerator×TInstanceAllocator 10 对活档互证 + 工厂 7 函数域（E-0084 事实④）。
#[test]
fn generator_pairs_verify_live() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    assert_eq!(verify_generators(&pe).expect("生成器对活档校验"), 10);
    // 生成器对类名全部落在脚本域组注册行内（两层包装的服务对象）。
    for pair in war3::dialog::GENERATOR_PAIRS.iter() {
        verify_generator(&pe, pair)
            .unwrap_or_else(|e| panic!("{} 生成器对失败：{e:?}", pair.class));
        let target = find(pair.class).expect("生成器目标类应在注册表内");
        assert_eq!(target.group, war3::dialog::Group::Script);
    }
    // 工厂 7 函数域（0x6f1fdca0..=0x6f1fdf80，全调 FUN_6f04d0a0——调用关系是伪码转录，
    // 活档只验落 .text）。
    assert_eq!(war3::dialog::GENERATOR_FACTORIES.len(), 7);
    for va in war3::dialog::GENERATOR_FACTORIES {
        assert!(
            (0x6f1f_dca0..=0x6f1f_df80).contains(&va),
            "工厂 {va:#x} 越域"
        );
        assert!(war3::rtti::is_code(&pe, va), "工厂 {va:#x} 不在 .text");
    }
    assert!(war3::rtti::is_code(&pe, war3::dialog::REGISTRY_INSERT_VA));
}

/// E-0012 勘误消费：0x6f97c508 六槽表实为 CAdManager 第二 vtable（vt-4=有效 COL）；
/// 表尾 0x6f97c520 的 CDialogWar3.h 串只是 .rdata 邻接巧合。
#[test]
fn admanager_second_table_e0012_reversal() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    let vt = war3::rtti::read_vtable(&pe, war3::dialog::ADMANAGER_SECOND_VT_VA).expect("读表");
    assert_eq!(
        vt.slots,
        war3::dialog::ADMANAGER_SECOND_SLOTS.to_vec(),
        "六槽内容"
    );
    assert_eq!(vt.terminator_va, 0x6f97_c520, "表尾指针地址");
    // vt-4 回指 = 有效 CAdManager 定位器（sig=0 off=0）。
    let col = war3::dialog::locator_before(&pe, war3::dialog::ADMANAGER_SECOND_VT_VA)
        .expect("vt-4 应为有效 COL（E-0084 事实②翻案）");
    assert_eq!(col.type_descriptor.class_name, Some("CAdManager"));
    assert_eq!((col.signature, col.offset), (0, 0));
    assert_eq!(col.va, war3::dialog::ADMANAGER_SECOND_COL_VA);
    // 邻接巧合锚：表尾是 CDialogWar3.h 路径串，不是 RTTI 结构。
    let tail = pe
        .cstr(pe.va_to_rva(vt.terminator_va).unwrap(), 128)
        .unwrap();
    assert!(tail.starts_with("d:\\buildserver\\"), "表尾串：{tail}");
    assert!(
        tail.ends_with("glue\\CDialogWar3.h"),
        "表尾串应为 CDialogWar3.h 路径：{tail}"
    );
}

/// CDialogWar3 装配入口锚（E-0084 事实②：真实构造/装配入口 0x6f28fcf0）。
#[test]
fn cdialogwar3_assembly_anchor() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    let pdb = pe
        .cstr(
            pe.va_to_rva(war3::dialog::CDIALOG_WAR3_PDB_STRING_VA)
                .unwrap(),
            160,
        )
        .expect("PDB 串");
    assert!(pdb.contains("BuildServer"), "PDB 串：{pdb}");
    assert!(
        pdb.ends_with("Glue/CDialogWar3.cpp"),
        "PDB 串应以 Glue/CDialogWar3.cpp 结尾：{pdb}"
    );
    assert!(war3::rtti::is_code(
        &pe,
        war3::dialog::CDIALOG_WAR3_ASSEMBLY_VA
    ));
    assert_eq!(war3::dialog::CDIALOG_WAR3_KEY_CALLS.len(), 10);
    for call in war3::dialog::CDIALOG_WAR3_KEY_CALLS {
        assert!(
            war3::rtti::is_code(&pe, call),
            "关键调用 {call:#x} 不在 .text"
        );
    }
}

/// 写入点归属与内嵌成员转录面：writers 全落 .text；空名单仅限 CRT 桩带/非多态/共享基族；
/// 内嵌类型名全部是注册表在册类。
#[test]
fn writers_and_embedded_consistency() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    let no_writers = ["CDialogEvent", "CQuestNode"]; // CRT 桩带 / 非多态根
    for row in war3::dialog::all_rows() {
        for va in row.writers {
            assert!(
                war3::rtti::is_code(&pe, *va),
                "{} writer {va:#x} 不在 .text",
                row.name
            );
        }
        match row.group {
            war3::dialog::Group::SharedBase => assert!(row.writers.is_empty()),
            _ => {
                let expect_empty = no_writers.contains(&row.name);
                assert_eq!(
                    row.writers.is_empty(),
                    expect_empty,
                    "{} writers 空名单状态与 E-0084 e83a 归属不符",
                    row.name
                );
            }
        }
        for (_, ty) in row.embedded {
            assert!(find(ty).is_some(), "{} 内嵌类型 {ty} 不在注册表", row.name);
        }
    }
    // 内嵌偏移锚（E-0084 事实①/e83b）。
    assert_eq!(
        find("CDialogButton").unwrap().embedded,
        &[(0x24, "RCString")]
    );
    assert_eq!(
        find("CQuest").unwrap().embedded,
        &[(0x34, "RCString"), (0x40, "RCString"), (0x4c, "RCString")]
    );
    assert_eq!(find("CQuestItem").unwrap().embedded, &[(0x28, "RCString")]);
    assert_eq!(find("CAlliances").unwrap().embedded, &[(0x24, "Integer")]);
    assert_eq!(
        find("CAllianceEventReg").unwrap().embedded,
        &[(0x38, "FloatMini")]
    );
}

/// 34 类修饰名与 E-0002 RTTI 全表互证（Ghidra 侧抽取 vs 本实现 PE 解析）。
#[test]
fn raw_names_match_e0002_rtti_dump() {
    let data = load();
    let _pe = PeImage::parse(&data).expect("PE");
    let names = std::fs::read_to_string(E0002_RTTI_NAMES)
        .unwrap_or_else(|e| panic!("读不到 {E0002_RTTI_NAMES}: {e}"));
    for row in war3::dialog::all_rows() {
        assert!(
            names.lines().any(|l| l.trim() == row.raw_name),
            "{}（{}）不在 E-0002 RTTI 全表",
            row.name,
            row.raw_name
        );
    }
}
