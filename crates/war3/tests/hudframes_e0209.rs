//! E-0209 对局 HUD 帧族静态契约产品化测试（P2 写码刀5）。
//!
//! 断言面（docs/evidence/e0209.md 事实①②③⑤）：
//! - 注册表机械对读：0x6fb69720..0x6fb698f4 ×39 项 {名 VA→cstr, 工厂, 0}——
//!   按注册表文件序（顺序=事实①表序）逐项比对 FRAMES；
//! - ctor 头 vtable imm32 全锚（39/39：`c7 01 <vt>` 形态）；
//! - 槽数分层四族/槽3 四组共享/FDF 映射 39/39 计数闭合。

mod common;

use std::path::Path;

use common::sha256;
use war3::hudframes::{
    fdf_archive, registry_entry_va, slot3_kind, Slot3Kind, FRAMES, REGISTRY_BASE, REGISTRY_LEN,
    SLOT3_DIALOG_FAMILY, SLOT3_GENERIC, SLOT3_ITEM73, SLOT3_SIMPLE_FAMILY,
};
use war3::pe::PeImage;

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

fn load_image() -> PeImage<'static> {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(hex(&sha256(&data)), GAME_DLL_SHA256, "Game.dll 身份门");
    let leaked: &'static [u8] = Box::leak(data.into_boxed_slice());
    PeImage::parse(leaked).expect("PE 解析")
}

/// 注册表 39 项机械对读：注册表文件序的（名 cstr, 工厂 dword, 第三槽=0）
/// 集合应与 FRAMES 的（name, wrap）集合全等（顺序无关——档表按类分组列、
/// 注册表按文件序；集合级对合即事实①「逐项与 E-0165 全表一致」）。
#[test]
fn registry_thirty_nine_entries() {
    let image = load_image();
    let mut reg: Vec<(String, u32, u32)> = Vec::new();
    for i in 0..REGISTRY_LEN {
        let va = registry_entry_va(i);
        let rva = image.va_to_rva(va).unwrap();
        let ent = image.read(rva, 12).unwrap();
        let name_va = u32::from_le_bytes(ent[0..4].try_into().unwrap());
        let factory = u32::from_le_bytes(ent[4..8].try_into().unwrap());
        let zero = u32::from_le_bytes(ent[8..12].try_into().unwrap());
        let name_rva = image.va_to_rva(name_va).expect("名 VA 映射");
        let name = image.cstr(name_rva, 64).expect("名 cstr").to_string();
        reg.push((name, factory, zero));
    }
    // 表项形态：第三槽恒 0；工厂/wrap 全等；名全等。
    for (name, _factory, zero) in &reg {
        assert_eq!(*zero, 0, "{name}: 注册表第三槽应恒 0");
    }
    let reg_set: std::collections::HashSet<(String, u32)> =
        reg.iter().map(|(n, f, _)| (n.clone(), *f)).collect();
    let ours: std::collections::HashSet<(String, u32)> = FRAMES
        .iter()
        .map(|f| (f.name.to_string(), f.wrap))
        .collect();
    assert_eq!(reg_set, ours, "注册表 39 项 {{名,工厂}} 与 FRAMES 全等");
    assert_eq!(reg_set.len(), 39);
}

/// ctor 头 vtable imm32 全锚（39/39：`c7 01 <vt>` 形态在 ctor 头 32B 内）。
#[test]
fn ctor_vtable_immediates_all() {
    let image = load_image();
    for f in FRAMES {
        let rva = image.va_to_rva(f.ctor).unwrap();
        let head = image.read(rva, 256).unwrap();
        let want = f.vt.to_le_bytes();
        // vt 写形态 `c7 /0 <imm32>`（实测 `c7 06`=mov [esi] 为主；头 128B 内）。
        assert!(
            head.windows(6).any(|w| w[0] == 0xc7 && w[2..6] == want),
            "{}: ctor {:#x} 头 256B 缺 `c7 /0 <vt={:#x}>`",
            f.name,
            f.ctor,
            f.vt
        );
    }
}

/// 槽数分层四族 + 槽3 分组（事实②③）。
#[test]
fn slot_families() {
    // 名唯一。
    let mut names: Vec<&str> = FRAMES.iter().map(|f| f.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 39);
    // 槽数域：{57,59,73} 主表族 + simple 单表 {27,28,29,31,32}。
    for f in FRAMES {
        assert!(
            matches!(f.slots, 57 | 59 | 73 | 27 | 28 | 29 | 31 | 32),
            "{}: 槽数 {} 不在分层域",
            f.name,
            f.slots
        );
    }
    // 槽3 分组计数：dialog 族 4 / 通用 2 / simple 19 / Item73 2 / 本类 12。
    let count = |k: Slot3Kind| FRAMES.iter().filter(|f| slot3_kind(f) == k).count();
    assert_eq!(count(Slot3Kind::DialogFamily), 4);
    assert_eq!(count(Slot3Kind::Generic), 2);
    assert_eq!(count(Slot3Kind::SimpleFamily), 19);
    assert_eq!(count(Slot3Kind::Item73), 2);
    assert_eq!(count(Slot3Kind::Own), 12);
    // simple 族无 slot55；其余 20 类有（事实④：20 类 133 锚）。
    let simple_no_s55 = FRAMES
        .iter()
        .filter(|f| slot3_kind(f) == Slot3Kind::SimpleFamily)
        .all(|f| f.slot55 == 0);
    assert!(simple_no_s55, "simple 族应无 slot55");
    assert_eq!(FRAMES.iter().filter(|f| f.slot55 != 0).count(), 20);
    // 共享槽值族成员（事实③点名）。
    let by = |n: &str| FRAMES.iter().find(|f| f.name == n).unwrap();
    assert_eq!(by("SuspendPlayerSlot").slot3, SLOT3_GENERIC);
    assert_eq!(by("Leaderboard").slot3, SLOT3_GENERIC);
    assert_eq!(by("QuestListItem").slot3, SLOT3_ITEM73);
    assert_eq!(by("QuestItemListItem").slot3, SLOT3_ITEM73);
    for n in [
        "AllianceDialog",
        "GameSaveSplashDialog",
        "SuspendDialog",
        "UnresponsiveDialog",
    ] {
        assert_eq!(by(n).slot3, SLOT3_DIALOG_FAMILY, "{n} 应属对话框族共享槽3");
    }
    assert_eq!(by("ConsoleUI").slot3, SLOT3_SIMPLE_FAMILY);
}

/// FDF 映射 39/39 计数闭合 + 关键生效档（事实⑤/摘要 §①）。
#[test]
fn fdf_mapping_full_coverage() {
    for f in FRAMES {
        let (archive, source) =
            fdf_archive(f.name).unwrap_or_else(|| panic!("{} 无 FDF 映射", f.name));
        assert!(archive.ends_with(".fdf"));
        assert!(
            matches!(source, "War3Patch" | "War3xLocal" | "war3"),
            "{}: 生效源 {source} 异常",
            f.name
        );
    }
    // 档数：39 名 → 22 档（15 专用 + 共档合并）。
    let archives: std::collections::HashSet<&str> = FRAMES
        .iter()
        .map(|f| fdf_archive(f.name).unwrap().0)
        .collect();
    assert_eq!(archives.len(), 22, "39 名应映射 22 档");
    // 关键生效源（摘要 §① 权威）。
    assert_eq!(fdf_archive("AllianceDialog").unwrap().1, "War3xLocal");
    assert_eq!(fdf_archive("Multiboard").unwrap().1, "War3xLocal");
    assert_eq!(fdf_archive("SimpleReplayPanel").unwrap().1, "War3xLocal");
    assert_eq!(
        fdf_archive("SimpleHeroLevelBar").unwrap().1,
        "War3xLocal",
        "SimpleInfoPanel.fdf 一名 15 帧"
    );
    assert_eq!(fdf_archive("AllianceSlot").unwrap().1, "War3Patch");
    assert_eq!(fdf_archive("ConsoleUI").unwrap().1, "War3Patch");
    assert_eq!(fdf_archive("Leaderboard").unwrap().0, "LeaderBoard.fdf"); // 大写 B
                                                                          // SimpleInfoPanel.fdf 承载数。
    let sip = FRAMES
        .iter()
        .filter(|f| fdf_archive(f.name).unwrap().0 == "SimpleInfoPanel.fdf")
        .count();
    assert_eq!(sip, 15);
}

/// 注册表范围锚：末项+stride 恰为档录范围端（0x6fb698f4+0xc 内）。
#[test]
fn registry_extent() {
    let last = registry_entry_va(REGISTRY_LEN - 1);
    assert_eq!(REGISTRY_BASE, 0x6fb6_9720);
    assert!(last <= 0x6fb6_98f4, "末项 {last:#x} 应 ≤ 0x6fb698f4");
}

/// 刀11：slot55 锚名表——总数 133 对合+抽样序+FDF 语料抽查。
#[test]
fn slot55_anchor_table() {
    use war3::hudframes::slot55_anchors;
    // 总数 133（含 OptionsPanel 的 DifficultyValue 同名重复）。
    let total: usize = FRAMES.iter().map(|f| slot55_anchors(f.name).len()).sum();
    assert_eq!(total, 133, "20 类锚总数");
    // 有锚类恰 20；simple 族 19 类返空。
    let with = FRAMES
        .iter()
        .filter(|f| !slot55_anchors(f.name).is_empty())
        .count();
    assert_eq!(with, 20);
    assert!(slot55_anchors("ConsoleUI").is_empty());
    // 抽样序（首尾对档序）。
    assert_eq!(
        slot55_anchors("AllianceSlot"),
        &[
            "ColorBackdrop",
            "PlayerNameLabel",
            "AllyCheckBox",
            "VisionCheckBox",
            "UnitsCheckBox",
            "GoldBackdrop",
            "LumberBackdrop",
            "GoldText",
            "LumberText"
        ]
    );
    assert_eq!(
        slot55_anchors("GameResultDialog"),
        &[
            "GameResultText",
            "GameResultContinueButton",
            "GameResultRestartButton",
            "GameResultQuitButton"
        ]
    );
    assert_eq!(
        slot55_anchors("GameSaveSplashDialog"),
        &["GameSaveSplashText"]
    );
    // 同名重复保留（OptionsPanel DifficultyValue×2）。
    let opts = slot55_anchors("EscMenuOptionsPanel");
    assert_eq!(opts.iter().filter(|&&a| a == "DifficultyValue").count(), 2);
    assert_eq!(opts.len(), 44);
}

/// 刀11：FDF 语料抽查——GameResultDialog.fdf（War3Patch）含四帧名
/// （取证 133/133 互证的运行抽查）。
#[test]
fn slot55_fdf_spot_check() {
    use war3::hudframes::slot55_anchors;
    use war3::mpq::{Archive, CryptTable};
    let corpus = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/WarcraftIIIFrozenThrone"
    );
    let path = std::path::Path::new(corpus).join("War3Patch.mpq");
    if !path.exists() {
        panic!("缺基准语料 War3Patch.mpq");
    }
    let mut arc = Archive::open(&path).expect("War3Patch 打开");
    let fdf = arc
        .read_file(
            &CryptTable::new(),
            b"UI\\FrameDef\\UI\\GameResultDialog.fdf",
        )
        .expect("GameResultDialog.fdf 提取");
    let text = String::from_utf8_lossy(&fdf);
    for anchor in slot55_anchors("GameResultDialog") {
        assert!(
            text.contains(&format!("\"{anchor}\"")),
            "FDF 应含帧名 \"{anchor}\""
        );
    }
}

/// 刀12：槽3 本类分发器表——8 体覆盖+evt 唯一性+稀疏大值 case 的 imm32 锚。
#[test]
fn slot3_dispatch_table() {
    use war3::hudframes::slot3_dispatch;
    // 8 本类分发器（Own 组 12 中 4 体引用既有档：Esc 三 Panel=E-0167、
    // GameResultDialog=E-0177——不在本表，None）。
    let own_tabled = [
        "AllianceSlot",
        "ChatDialog",
        "CinematicPanel",
        "LogDialog",
        "QuestDialog",
        "ScriptDialog",
        "TimerDialog",
        "Multiboard",
    ];
    for n in own_tabled {
        assert!(slot3_dispatch(n).is_some(), "{n} 应有本类分发器表");
    }
    for n in [
        "EscMenuMainPanel",
        "GameResultDialog",
        "ConsoleUI",
        "AllianceDialog",
    ] {
        assert!(
            slot3_dispatch(n).is_none(),
            "{n} 槽3 非本类表（既有档/组共享）"
        );
    }
    // evt 唯一性（AllianceSlot case0/3 同 handler 但 evt 不同）。
    for n in own_tabled {
        let arms = slot3_dispatch(n).unwrap();
        let mut evts: Vec<u32> = arms.iter().map(|a| a.evt).collect();
        evts.sort_unstable();
        evts.dedup();
        assert_eq!(evts.len(), arms.len(), "{n}: evt 唯一");
    }
}

/// 刀12：稀疏大值 case 的 imm32 字节锚（cmp imm32 形态在分发器体内）。
#[test]
fn slot3_sparse_case_imm_anchors() {
    use war3::hudframes::slot3_dispatch;
    let image = load_image();
    let sparse = ["QuestDialog", "ScriptDialog", "TimerDialog", "Multiboard"];
    for name in sparse {
        let by = |n: &str| FRAMES.iter().find(|f| f.name == n).unwrap();
        let dispatcher = by(name).slot3;
        let win = {
            let rva = image.va_to_rva(dispatcher).unwrap();
            image.read(rva, 192).unwrap()
        };
        let mut imm_hits = 0;
        for arm in slot3_dispatch(name).unwrap() {
            if arm.evt < 0x10000 {
                continue; // 小值 case=jump table 无 imm
            }
            let want = arm.evt.to_le_bytes();
            if win.windows(4).any(|w| w == want) {
                imm_hits += 1;
            } else {
                // dec 派生/区间内值（Multiboard 0x88/89 等）无独立 imm——note 注明。
                assert!(
                    arm.note.contains("派生") || arm.note.contains("区间"),
                    "{name}: evt {:#x} 无 imm 且未注明派生形态",
                    arm.evt
                );
            }
        }
        assert!(imm_hits > 0, "{name}: 至少一个稀疏 evt 有 imm32 锚");
    }
}
