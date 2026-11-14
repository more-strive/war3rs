//! game_session 对象数据接线验收（E-0229 增补四/五/六 消费，纯消费零新取证）。
//!
//! 刀面：war3map.w3u/w3a/w3d/w3b 等对象数据 → [`war3::game_session::MapObjectData`]
//! 七槽只读模型（描述符表扩展名单一源；缺档=静默跳过=事实A12；在档=辅对门
//! 双假设裁决——门按对象库类型=e0229 消费注记二语料发现）。
//!
//! **只读边界断言面**：会话持有原始双表（原版/修改），不合并、不派生单位/
//! 技能行为（apply/合入相 Unsupported 在册——本文件无任何行为推断断言）。
//!
//! 语料门：war3.mpq（Human01 战役图=w3u 唯一语料档 / Booty Bay 对战图=0/7
//! 全缺席矩阵）缺失即 panic（基准必在）；DotA v6.83d.w3x（三对象档）缺失走
//! skip-with-reason 门，不充绿。

use std::path::{Path, PathBuf};

use war3::game_session::{
    LoadPolicy, MapObjectData, ObjectDataOutcome, ObjectDataSlot, StartOutcome, Transition,
};
use war3::mpq::{Archive, CryptTable};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 最小装载政策（只锁恒必需的 w3i；对象数据与基文件政策分立——七槽全探查
/// 无条件执行，缺档静默跳过=事实A12）。
static MIN_POLICY_FILES: &[&str] = &["war3map.w3i"];

fn min_policy() -> LoadPolicy {
    LoadPolicy {
        base_files: MIN_POLICY_FILES,
    }
}

/// war3.mpq 档内地图提取到临时盘（与 game_session_pause_play 同法）。
fn extract_map(inner: &str, tag: &str) -> PathBuf {
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = CryptTable::new();
    let blob = archive
        .read_file(&crypt, inner.as_bytes())
        .unwrap_or_else(|e| panic!("{inner} 提取失败: {e}"));
    let tmp = std::env::temp_dir().join(format!("game_session_objdata_{tag}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

fn dota_path() -> PathBuf {
    let p = Path::new(CORPUS).join("../DotA v6.83d.w3x");
    if !p.exists() {
        // skip-with-reason 门（语料在他机时；不充绿——见文件头注记）。
        eprintln!(
            "SKIP game_session_objdata：缺语料 DotA v6.83d.w3x（{}）",
            p.display()
        );
        // 返回不存在路径会让会话以 MapNotFound 失败——改由调用方 skip。
    }
    p
}

fn run_session(path: &Path, policy: LoadPolicy) -> war3::game_session::GameSession {
    match war3::game_session::LoadSession::new(path, policy).run() {
        StartOutcome::Started(s) => s,
        other => panic!("应成功入会话（{}），得 {other:?}", path.display()),
    }
}

/// 七槽表序=描述符表（objdata::DESCRIPTOR_RECORDS 单一源投影）。
const SEVEN_EXTS: [&str; 7] = [".w3u", ".w3t", ".w3a", ".w3h", ".w3q", ".w3b", ".w3d"];

fn assert_slot_order(od: &MapObjectData) {
    let exts: Vec<&str> = od.slots.iter().map(|s| s.ext).collect();
    assert_eq!(exts, SEVEN_EXTS, "七槽表序=描述符表");
    for s in &od.slots {
        assert_eq!(s.name, format!("war3map{}", s.ext), "槽名拼装");
    }
}

/// Human01（ROC 战役图）：w3u 唯一在档槽（gate=false/11+28 钉值），其余六槽
/// 缺席；转换记录恰一条 ObjectDataRead。
#[test]
fn human01_session_object_data() {
    let tmp = extract_map("Maps\\Campaign\\Human01.w3m", "human01");
    let session = run_session(&tmp, min_policy());
    let _ = std::fs::remove_file(&tmp);

    let od = session.object_data();
    assert_slot_order(od);
    assert_eq!(od.present_count(), 1, "Human01 对象档在档矩阵 1/7");
    // w3u 槽（语料钉值：v1/原版 11+修改 28/门关）。
    let w3u = od.loaded(".w3u").expect("w3u 应装载");
    assert_eq!(w3u.version, 1);
    assert_eq!((w3u.original.len(), w3u.custom.len()), (11, 28));
    match &od.slot(".w3u").unwrap().outcome {
        ObjectDataOutcome::Loaded {
            extended,
            gate_indifferent,
            ..
        } => {
            assert!(!*extended, "Human01 w3u 门关（语料钉值）");
            assert!(!*gate_indifferent);
        }
        other => panic!("w3u 槽应 Loaded，得 {other:?}"),
    }
    assert_eq!(
        od.slot(".w3u").unwrap().bytes_len,
        Some(2490),
        "Human01 w3u 2490B"
    );
    // 其余六槽=缺档静默跳过（非失败）。
    for ext in SEVEN_EXTS.iter().filter(|e| **e != ".w3u") {
        let slot = od.slot(ext).expect("槽在位");
        assert!(
            matches!(slot.outcome, ObjectDataOutcome::Absent),
            "{ext} 应缺档"
        );
        assert!(slot.bytes_len.is_none());
        assert!(od.loaded(ext).is_none());
    }
    // 转换记录：恰一条 ObjectDataRead（w3u）。
    let reads: Vec<&Transition> = session
        .transitions()
        .iter()
        .filter(|t| matches!(t, Transition::ObjectDataRead { .. }))
        .collect();
    assert_eq!(reads.len(), 1, "恰一条对象数据转换");
    assert_eq!(
        reads[0],
        &Transition::ObjectDataRead {
            ext: ".w3u",
            len: 2490
        }
    );
    // 只读边界：会话不因对象数据派生行为（相位/退出态不受影响）。
    assert_eq!(session.phase(), war3::glue::ingame::Phase::WaitWorld);
}

/// DotA（TFT v2）：三对象档在档（w3b 关 2+8 / w3d 开 29+4 / w3a 开 1364+0，
/// 修改表可空=语料事实）；w3u/w3t/w3h/w3q 缺席。
#[test]
fn dota_session_object_data() {
    let p = dota_path();
    if !p.exists() {
        eprintln!("SKIP dota_session_object_data（缺语料，不充绿）");
        return;
    }
    let session = run_session(&p, min_policy());
    let od = session.object_data();
    assert_slot_order(od);
    assert_eq!(od.present_count(), 3, "DotA 对象档在档矩阵 3/7");
    let expect: [(&str, bool, usize, usize); 3] = [
        (".w3b", false, 2, 8),
        (".w3d", true, 29, 4),
        (".w3a", true, 1364, 0),
    ];
    for (ext, gate, orig, custom) in expect {
        let file = od.loaded(ext).unwrap_or_else(|| panic!("{ext} 应装载"));
        assert_eq!(file.version, 2, "{ext} TFT 版本");
        assert_eq!(
            (file.original.len(), file.custom.len()),
            (orig, custom),
            "{ext} 双表钉值"
        );
        match &od.slot(ext).unwrap().outcome {
            ObjectDataOutcome::Loaded { extended, .. } => {
                assert_eq!(*extended, gate, "{ext} 门形态（语料钉值）");
            }
            other => panic!("{ext} 槽应 Loaded，得 {other:?}"),
        }
    }
    for ext in [".w3u", ".w3t", ".w3h", ".w3q"] {
        assert!(
            matches!(od.slot(ext).unwrap().outcome, ObjectDataOutcome::Absent),
            "{ext} 应缺档"
        );
    }
    // 转换记录：恰三条（在档序=描述符表序 .w3a→.w3b→.w3d）。
    let reads: Vec<&Transition> = session
        .transitions()
        .iter()
        .filter(|t| matches!(t, Transition::ObjectDataRead { .. }))
        .collect();
    let exts: Vec<&str> = reads
        .iter()
        .map(|t| match t {
            Transition::ObjectDataRead { ext, .. } => *ext,
            _ => unreachable!(),
        })
        .collect();
    assert_eq!(exts, vec![".w3a", ".w3b", ".w3d"], "在档序=描述符表序");
}

/// Monolith（TFT 官方样例图，刀2 语料扩展）：w3u+w3t+w3a 三族并存装载
/// （w3t 首会话级语料；三族门=关/关/开——族间同图门不一致的会话面实证）。
#[test]
fn monolith_session_three_families() {
    let src = Path::new(CORPUS).join("War3x.mpq");
    assert!(src.exists(), "缺基准语料 War3x.mpq");
    let mut archive = Archive::open(&src).expect("War3x.mpq 打开失败");
    let crypt = CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(4)Monolith.w3x")
        .expect("Monolith 提取失败");
    let tmp = std::env::temp_dir().join("game_session_objdata_monolith.w3x");
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let session = run_session(&tmp, min_policy());
    let _ = std::fs::remove_file(&tmp);

    let od = session.object_data();
    assert_slot_order(od);
    assert_eq!(od.present_count(), 3, "Monolith 对象档在档矩阵 3/7");
    // 三族钉值（w3u 38+34 关 / w3t 0+1 关 / w3a 2+7 开，ver=1）。
    let expect: [(&str, bool, usize, usize); 3] = [
        (".w3u", false, 38, 34),
        (".w3t", false, 0, 1),
        (".w3a", true, 2, 7),
    ];
    for (ext, gate, orig, custom) in expect {
        let file = od.loaded(ext).unwrap_or_else(|| panic!("{ext} 应装载"));
        assert_eq!(file.version, 1, "{ext} ver=1（TFT 样例图 v1）");
        assert_eq!(
            (file.original.len(), file.custom.len()),
            (orig, custom),
            "{ext} 双表钉值"
        );
        match &od.slot(ext).unwrap().outcome {
            ObjectDataOutcome::Loaded { extended, .. } => {
                assert_eq!(*extended, gate, "{ext} 门形态（语料钉值）");
            }
            other => panic!("{ext} 槽应 Loaded，得 {other:?}"),
        }
    }
    // w3t 族内容抽查：唯一自定义记录（物品）fourCC 可打印+有修改条目。
    let w3t = od.loaded(".w3t").unwrap();
    assert_eq!(w3t.custom.len(), 1);
    let rec = &w3t.custom[0];
    for ch in rec.obj_id.to_le_bytes() {
        assert!(
            ch.is_ascii_graphic(),
            "w3t objId 非四字符：{:#x}",
            rec.obj_id
        );
    }
    assert!(!rec.mods.is_empty(), "w3t 自定义物品应有修改条目");
    // 其余四槽缺档。
    for ext in [".w3h", ".w3q", ".w3b", ".w3d"] {
        assert!(
            matches!(od.slot(ext).unwrap().outcome, ObjectDataOutcome::Absent),
            "{ext} 应缺档"
        );
    }
    // 转换序=描述符表序（.w3u→.w3a；.w3t 在表位 2 前于 .w3a）。
    let exts: Vec<&str> = session
        .transitions()
        .iter()
        .filter_map(|t| match t {
            Transition::ObjectDataRead { ext, .. } => Some(*ext),
            _ => None,
        })
        .collect();
    assert_eq!(exts, vec![".w3u", ".w3t", ".w3a"], "在档序=描述符表序");
}

/// Booty Bay（ROC 对战图）：对象档 0/7——七槽全 Absent、零转换、present_count 0
/// （默认政策全链回归兼查：接线不动既有装载面）。
#[test]
fn booty_bay_session_all_absent() {
    let tmp = extract_map("(2)BootyBay.w3m", "booty");
    let session = run_session(&tmp, LoadPolicy::default());
    let _ = std::fs::remove_file(&tmp);
    let od = session.object_data();
    assert_slot_order(od);
    assert_eq!(od.present_count(), 0);
    assert!(od
        .slots
        .iter()
        .all(|s| matches!(s.outcome, ObjectDataOutcome::Absent)));
    assert!(session
        .transitions()
        .iter()
        .all(|t| !matches!(t, Transition::ObjectDataRead { .. })));
    // 默认政策回归面：地形/脚本仍在（接线零破坏）。
    assert!(session.terrain().is_some());
    assert!(session.script().is_some());
}

/// 纯槽位面（无档案依赖）：缺档/在档成功/在档损坏三态 + 门未钉扩展名裁决兜底。
#[test]
fn object_slot_outcomes_pure() {
    // 缺档。
    let absent = ObjectDataSlot::absent(".w3q");
    assert_eq!(absent.ext, ".w3q");
    assert_eq!(absent.name, "war3map.w3q");
    assert!(matches!(absent.outcome, ObjectDataOutcome::Absent));

    // 在档成功（合成最小档 12B；.w3t 门未钉=语料零样本，族格式统一由 auto 兜）。
    let bytes: Vec<u8> = [0u32, 0, 0].iter().flat_map(|v| v.to_le_bytes()).collect();
    let slot = ObjectDataSlot::present(".w3t", &bytes);
    assert_eq!(slot.bytes_len, Some(12));
    match slot.outcome {
        ObjectDataOutcome::Loaded {
            extended,
            gate_indifferent,
            file,
        } => {
            assert!(gate_indifferent, "零修改条目同构形");
            assert!(!extended);
            assert_eq!(
                (file.version, file.original.len(), file.custom.len()),
                (0, 0, 0)
            );
        }
        other => panic!("应 Loaded，得 {other:?}"),
    }

    // 在档损坏（真档前缀截断）：结构化错误保留槽位（不弃装不猜测）。
    let mut truncated = Vec::new();
    truncated.extend_from_slice(&1u32.to_le_bytes());
    truncated.extend_from_slice(&1u32.to_le_bytes()); // count_a=1 后 EOF
    let slot = ObjectDataSlot::present(".w3u", &truncated);
    assert_eq!(slot.bytes_len, Some(8));
    match slot.outcome {
        ObjectDataOutcome::ParseFailed(e) => {
            assert!(e.consumed <= 8);
            assert!(!e.reason.is_empty());
        }
        other => panic!("应 ParseFailed，得 {other:?}"),
    }
}
