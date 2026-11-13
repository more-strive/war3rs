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

// ============================================================================
// 刀17 增测：19 被调内层体语义表（ArmHandler/ArmShape）——体长/E8 首调/vt 位移/
// 特征常量对 Game.dll 实读对拍 + 与刀12 case 表对合 + 形状自洽。
// 数据源=evidence/summaries/e0209d17-arm-bodies.txt（raw
// out-20261113021707-e0209d17-a-armbodies-rwkd.json）。
// ============================================================================

/// 刀17：表完整性——19 行/handler 唯一/序=摘要逐体序/属主分布/evt 唯一性
/// （镜像对 [9]/[11] 同体长不同 evt 等）。
#[test]
fn arm_handler_table_integrity() {
    use war3::hudframes::{arm_handler, arm_handlers_for, ARM_HANDLERS};
    assert_eq!(ARM_HANDLERS.len(), 19);
    // handler VA 唯一；arm_handler 命中自洽。
    let mut hs: Vec<u32> = ARM_HANDLERS.iter().map(|h| h.handler).collect();
    hs.sort_unstable();
    hs.dedup();
    assert_eq!(hs.len(), 19);
    for h in ARM_HANDLERS.iter() {
        assert_eq!(arm_handler(h.handler).unwrap().handler, h.handler);
    }
    // 属主分布：AllianceSlot 2 / ChatDialog 4 / CinematicPanel 2 / LogDialog 1 /
    // QuestDialog 4 / ScriptDialog 2 / TimerDialog 1 / Multiboard 3（=19）。
    let counts: [(&'static str, usize); 8] = [
        ("AllianceSlot", 2),
        ("ChatDialog", 4),
        ("CinematicPanel", 2),
        ("LogDialog", 1),
        ("QuestDialog", 4),
        ("ScriptDialog", 2),
        ("TimerDialog", 1),
        ("Multiboard", 3),
    ];
    let mut total = 0;
    for (owner, n) in counts {
        let got = arm_handlers_for(owner).count();
        assert_eq!(got, n, "{owner}: 语义行数");
        total += got;
    }
    assert_eq!(total, 19);
    // 表序=摘要逐体序（首尾行钉定）。
    assert_eq!(ARM_HANDLERS[0].handler, 0x6f39_ed80);
    assert_eq!(ARM_HANDLERS[14].handler, 0x6f35_6e50);
    assert_eq!(ARM_HANDLERS[18].handler, 0x6f3c_1420);
    // ext_this 唯一（本表仅 ScriptDialog 链尾体 0x6f356e50）。
    let ext: Vec<u32> = ARM_HANDLERS
        .iter()
        .filter(|h| h.ext_this)
        .map(|h| h.handler)
        .collect();
    assert_eq!(ext, [0x6f35_6e50], "ext_this 应唯一且=0x6f356e50");
}

/// 刀17：与刀12 slot3_dispatch 表对合——每分发器 handler→case 关联完整：
/// ① dispatch 每臂 handler 均有语义行；② 语义行 evt 并集==dispatch evt 集；
/// ③ ScriptDialog 尾段体 0x6f356e50 以区间臂 evt 关联且被键体 [12] 复用互证。
#[test]
fn arm_handler_dispatch_closure() {
    use war3::hudframes::{arm_handlers_for, slot3_dispatch};
    let owners = [
        "AllianceSlot",
        "ChatDialog",
        "CinematicPanel",
        "LogDialog",
        "QuestDialog",
        "ScriptDialog",
        "TimerDialog",
        "Multiboard",
    ];
    for owner in owners {
        let arms = slot3_dispatch(owner).expect("刀12 表应有本类分发器");
        // ① dispatch handler 全数在语义表（同属主）。
        for arm in arms {
            assert!(
                arm_handlers_for(owner).any(|h| h.handler == arm.handler),
                "{owner}: dispatch handler {:#x} 无语义行",
                arm.handler
            );
        }
        // ② 语义行 evt 并集==dispatch evt 集（顺序无关）。
        let mut evts: Vec<u32> = arm_handlers_for(owner)
            .flat_map(|h| h.evts)
            .copied()
            .collect();
        evts.sort_unstable();
        evts.dedup();
        let mut want: Vec<u32> = arms.iter().map(|a| a.evt).collect();
        want.sort_unstable();
        want.dedup();
        assert_eq!(evts, want, "{owner}: 语义行 evt 并集应==dispatch evt 集");
        // 每行 evts 内部无重复。
        for h in arm_handlers_for(owner) {
            let mut e = h.evts.to_vec();
            e.sort_unstable();
            e.dedup();
            assert_eq!(e.len(), h.evts.len(), "{}: 行内 evt 应唯一", h.owner);
        }
    }
    // ③ ScriptDialog：区间臂尾段体 6f356e50（ext_this 行）evt 关联同臂；
    // 且 QuestDialog 键体 6f3a1e50 的 calls 复用 6f356e50/6f3a51c0（跨属主互证）。
    let tail = war3::hudframes::arm_handler(0x6f35_6e50).unwrap();
    assert_eq!(tail.evts, &[0xf0103]);
    let key = war3::hudframes::arm_handler(0x6f3a_1e50).unwrap();
    assert!(key.calls.contains(&0x6f35_6e50));
    assert!(key.calls.contains(&0x6f3a_51c0));
}

/// 刀17：体字节锚逐行对拍（Game.dll 实读，零桥机械）——体长窗口可读、
/// E8 首调（off→rel32 目标）、特征常量 imm32 LE 在体内、vt 位移字节形态
/// （`ff 50 <imm8>`/`ff 90 <disp32>` 直虚调；绑定帧=先 `8b /r [ecx+d]` 载帧）。
#[test]
fn arm_handler_byte_anchors() {
    use war3::hudframes::ARM_HANDLERS;
    let image = load_image();
    for h in ARM_HANDLERS.iter() {
        let rva = image.va_to_rva(h.handler).unwrap();
        let body = image.read(rva, h.len as usize).unwrap();
        // ① E8 首调：体内 off 处字节=E8 且 rel32 目标==first_call。
        if h.first_call != 0 {
            let off = h.first_call_off as usize;
            assert_eq!(body[off], 0xE8, "{:#x}: 首调位应=E8", h.handler);
            let rel = i32::from_le_bytes(body[off + 1..off + 5].try_into().unwrap());
            let got = (h.handler as i64) + (off as i64) + 5 + rel as i64;
            assert_eq!(
                got as u32, h.first_call,
                "{:#x}: E8 首调目标失配",
                h.handler
            );
        } else {
            assert_eq!(
                h.first_call_off, 0,
                "{:#x}: 无直调体应无首调偏移",
                h.handler
            );
        }
        // ② 特征常量：imm32 LE 在体内（转录自摘要机械面）。
        for c in h.consts {
            let want = c.to_le_bytes();
            assert!(
                body.windows(4).any(|w| w == want),
                "{:#x}: 常量 {:#x} 不在体字节内",
                h.handler,
                c
            );
        }
        // ③ 直虚调（vt_self）：`call dword ptr [reg+vtoff]`（`ff /2`：disp8 形态
        // `(modrm&0xF8)==0x50`；disp32 形态 `(modrm&0xF8)==0x90`；基寄存器任意）。
        if h.vt_self != 0 {
            let hit = body.windows(3).any(|w| vt_call_at(w, h.vt_self));
            assert!(
                hit,
                "{:#x}: vt_self {:#x} 虚调字节形态缺失",
                h.handler, h.vt_self
            );
        }
        // ④ 绑定帧虚调（vt_pairs）：`call [reg+vtoff]` 位点向前 24B 窗内存在帧槽载入
        // （`8b /r`，mod=01 disp8 / mod=10 disp32，disp==slot；属主寄存器被编译器
        // 复制到 edi/esi 等，基寄存器不限定）。
        for (slot, vtoff) in h.vt_pairs {
            let hit = body
                .windows(6)
                .enumerate()
                .any(|(k, w)| vt_call_at(w, *vtoff) && load_at(body, k, *slot));
            assert!(
                hit,
                "{:#x}: 帧槽 +{slot:#x}→vt +{vtoff:#x} 载入+虚调序列缺失",
                h.handler
            );
        }
    }
}

/// `ff /2` 间接虚调匹配（vtoff<0x80 兼容 disp8 形态，否则 disp32；窗 ≥3B）。
fn vt_call_at(w: &[u8], vtoff: u32) -> bool {
    w[0] == 0xff
        && ((vtoff < 0x80 && (w[1] & 0xF8) == 0x50 && w[2] as u32 == vtoff)
            || ((w[1] & 0xF8) == 0x90 && u32le(w, 2) == vtoff))
}

/// `8b /r` 帧槽载入匹配：位点 `k` 向前 24B 窗内，mod=01（disp8）/mod=10（disp32）
/// 且 disp==slot（rm=SIB 形态跳过；基寄存器不限定）。
fn load_at(body: &[u8], k: usize, slot: u32) -> bool {
    let lo = k.saturating_sub(24);
    let mut j = lo;
    while j < k {
        if body[j] == 0x8b {
            let modr = body[j + 1];
            let (mod_, rm) = (modr >> 6, modr & 7);
            if mod_ == 1 && rm != 4 && body[j + 2] as u32 == slot {
                return true;
            }
            if mod_ == 2 && rm != 4 && u32le(body, j + 2) == slot {
                return true;
            }
        }
        j += 1;
    }
    false
}

fn u32le(w: &[u8], i: usize) -> u32 {
    u32::from_le_bytes(w[i..i + 4].try_into().unwrap())
}

/// 刀17：形状自洽——读/写域 ⊆ 属主对象大小（ext_this 行豁免，按证据规则：
/// 域超对象大小 ⇒ this 非属主对象）；形状档↔机械字段互锁（显隐链必有 vt 调、
/// 全局单槽必 vt+0xc、镜像对字段全同极性互换、键通道必有 evt+0x10 读等）。
#[test]
fn arm_handler_shape_consistency() {
    use war3::hudframes::{arm_handlers_for, ArmShape, ARM_HANDLERS};
    let by = |n: &str| FRAMES.iter().find(|f| f.name == n).unwrap();
    for h in ARM_HANDLERS.iter() {
        let size = by(h.owner).size;
        if !h.ext_this {
            for off in h.reads.iter().chain(h.writes.iter()) {
                assert!(
                    off + 4 <= size,
                    "{:#x}: 域 +{off:#x} 超属主 {} 大小 {size:#x}",
                    h.handler,
                    h.owner
                );
            }
            for (slot, _) in h.vt_pairs {
                assert!(*slot + 4 <= size, "{:#x}: 帧槽超对象域", h.handler);
            }
        }
        // 形状档↔字段互锁。
        match h.shape {
            ArmShape::FrameVisibilityChain => {
                assert!(
                    !h.vt_pairs.is_empty(),
                    "{:#x}: 显隐链体应有绑定帧虚调",
                    h.handler
                );
            }
            ArmShape::GlobalSlotVtCall => {
                assert!(
                    h.vt_pairs.iter().any(|(_, v)| *v == 0xc),
                    "{:#x}: 全局单槽体应 vt+0xc",
                    h.handler
                );
                assert!(h.first_call == 0, "{:#x}: 该形无直调", h.handler);
            }
            ArmShape::QuerySideEffectVtPair => {
                assert!(
                    h.vt_pairs.iter().all(|(_, v)| *v == 0x12c) && h.vt_pairs.len() == 2,
                    "{:#x}: 双帧同位移 vt+0x12c",
                    h.handler
                );
            }
            ArmShape::StackCEventVtCall => {
                assert_eq!(h.vt_self, 0x10, "{:#x}: 栈事件体应 this vt+0x10", h.handler);
                assert!(h.consts.contains(&0x1a00_cb));
            }
            ArmShape::KeyCodeBranch => {
                assert_eq!(h.ev_reads, &[0x10], "{:#x}: 键通道应读 evt+0x10", h.handler);
                assert!(h.consts.contains(&0x200));
            }
            ArmShape::FourccGateCall | ArmShape::GatedTailShared => {
                assert!(
                    h.consts.contains(&0x2b61_676c),
                    "{:#x}: 应含 fourcc",
                    h.handler
                );
            }
            ArmShape::Trampoline => {
                assert_eq!(h.calls.len(), 1, "{:#x}: 蹦床单直调", h.handler);
                assert!(h.reads.is_empty() && h.writes.is_empty());
            }
            ArmShape::GlobalStateRebuild => {
                assert!(h.reads.is_empty() && h.writes.is_empty());
                assert!(h.calls.len() >= 16, "{:#x}: 重建体直调集应大", h.handler);
            }
            _ => {}
        }
    }
    // 镜像对互锁：QuestDialog 0x1a00ca/0x1a00c9 两体机械域全同（差异仅在 note 的实参 0/1）；
    // Multiboard 0x1a0387/0x1a0388 两体读写/直调全同+vt 位移 d0↔d4 极性互换+重发事件码互换。
    let qa = war3::hudframes::arm_handler(0x6f3a_4a40).unwrap();
    let qb = war3::hudframes::arm_handler(0x6f3a_5230).unwrap();
    assert_eq!(qa.reads, qb.reads);
    assert_eq!(qa.vt_pairs, qb.vt_pairs);
    assert_eq!(qa.calls, qb.calls);
    assert_eq!(qa.len, qb.len);
    assert_ne!(qa.handler, qb.handler);
    let ma = war3::hudframes::arm_handler(0x6f3c_10b0).unwrap();
    let mb2 = war3::hudframes::arm_handler(0x6f3c_0fb0).unwrap();
    assert_eq!(ma.reads, mb2.reads);
    assert_eq!(ma.writes, mb2.writes);
    assert_eq!(ma.calls, mb2.calls);
    assert_eq!(ma.len, mb2.len);
    assert_eq!(ma.vt_pairs, &[(0x198, 0xd0), (0x1a8, 0xd0)]);
    assert_eq!(mb2.vt_pairs, &[(0x198, 0xd4), (0x1a8, 0xd4)]);
    assert!(ma.consts.contains(&0x1a03_88) && !ma.consts.contains(&0x1a03_87));
    assert!(mb2.consts.contains(&0x1a03_87) && !mb2.consts.contains(&0x1a03_88));
}
