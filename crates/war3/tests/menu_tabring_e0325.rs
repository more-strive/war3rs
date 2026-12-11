//! Tab 环声明边全表↔语料机械对合＋按钮状态索引/自动失焦门纯核 契约验收套件
//! （MENU-FOCUS5-W，2026-12-11，R184；E-0325 增补十事实㉟–㊴＋沿留带 消费）。
//!
//! - 头注释契约：E-ID＝E-0325 增补十（MENU-EV16 R182 纯取证窗）；写码窗代号
//!   MENU-FOCUS5-W；权威面＝`docs/evidence/e0325.md` 增补十事实㉟–㊴＋沿留带；
//!   验收向量＝`evidence/summaries/e0325l-tabring-ev.txt`（**52 PASS / 0 FAIL /
//!   0 SKIP**，14,630 B，sha256 `e5e3c1b5fe22bdea439efe9f8c84e1a63f7e69f7df226e
//!   46802a257725441480`）；模型来源＝`evidence/parsers/probe_e0325l_tabring_ev.py`
//!   （零桥 capstone＋byte-scan＋全带线性普查）。声明「钉值机械引用／纯核逐句
//!   转录」「消费窗零 REA job」。
//! - 钉值纪律：`TAB_RING_EDGES` 50 对＝语料机械解析（本套件 T1 以库内同源
//!   `fdf::parse` 对语料逐屏全表机械对合——期望值＝原始 FDF 文件，绝不取自
//!   本实现输出）；纯核向量＝摘要 §B/§D 行机械摘取＋位形手算。
//! - 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 REA job；语料缺失
//!   ＝skip-with-reason。
//! - **R189（MENU-FOCUS6-W）勘正**：本套件 T4 外态向量 V1/V4 期望值随 E-0325
//!   增补十一事实㊷ 定谳改写（`0x67` 恰为「bit2 置∧bit9 清」单象限；bit2 清⇒
//!   `0x66`）——增补十事实㊳「bit2 置∨bit9 清→0x67」读法为勘正候选，产品核
//!   `tabnav::button_state_index` 同刀勘正；新位级/名集/哨兵形断言归
//!   `menu_focusvis_e0325`（R189 新套件）。

use std::path::Path;

use war3::fdf::{Block, Document, Entry, Stmt, Value};
use war3::menuflow::tabnav::{
    auto_unfocus_on_disable, button_state_index, editbox_next_target, ring_is_member, ring_next,
    walk_declared_ring, EDITBOX_TAB_NEXT, TAB_FOCUS_PUSH_HOSTS, TAB_RING_EDGES,
};
use war3::mpq::{crypt::CryptTable, Archive};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const SUMMARY_REL: &str = "evidence/summaries/e0325l-tabring-ev.txt";
const SUMMARY_LEN: usize = 14_630;
const SUMMARY_SHA256: &str = "e5e3c1b5fe22bdea439efe9f8c84e1a63f7e69f7df226e46802a257725441480";

// ─────────────────────────
// 最小 sha256（套件内自带，menu_lmcreate_widgets_e0325 先例）
// ─────────────────────────
fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bitlen = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, word) in chunk.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes(word.try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ ((!v[4]) & v[6]);
            let t1 = v[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v[7] = v[6];
            v[6] = v[5];
            v[5] = v[4];
            v[4] = v[3].wrapping_add(t1);
            v[3] = v[2];
            v[2] = v[1];
            v[1] = v[0];
            v[0] = t1.wrapping_add(t2);
        }
        for (hi, vi) in h.iter_mut().zip(v) {
            *hi = hi.wrapping_add(vi);
        }
    }
    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

// ─────────────────────────
// 语料机械解析（原始 FDF＝证据源；TabFocusNext 逐对收集＝focus4_tests 同面）
// ─────────────────────────
fn corpus_tabfocus_pairs(mpq: &str, fdf_path: &str) -> Option<Vec<(String, String)>> {
    let p = Path::new(CORPUS).join(mpq);
    if !p.is_file() {
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&p).expect("MPQ open");
    let raw = arch
        .read_file(&crypt, fdf_path.as_bytes())
        .unwrap_or_else(|e| panic!("read {fdf_path} from {mpq}: {e:?}"));
    let text = String::from_utf8(raw).expect("FDF UTF-8");
    let doc: Document =
        war3::fdf::parse(&text).unwrap_or_else(|e| panic!("parse {fdf_path}: {e:?}"));
    fn walk(block: &Block, stack: &mut Vec<String>, out: &mut Vec<(String, String)>) {
        for e in &block.entries {
            match e {
                Entry::Frame(f) => {
                    stack.push(f.name.clone());
                    walk(&f.body, stack, out);
                    stack.pop();
                }
                Entry::Layer { body, .. } => walk(body, stack, out),
                Entry::Element(el) => walk(&el.body, stack, out),
                Entry::Property { name, values } if name == "TabFocusNext" => {
                    let host = stack.last().cloned().unwrap_or_default();
                    let target = values
                        .first()
                        .map(|v| match v {
                            Value::Str(s) => s.clone(),
                            other => format!("{other:?}"),
                        })
                        .unwrap_or_default();
                    out.push((host, target));
                }
                Entry::Property { .. } => {}
            }
        }
    }
    let mut out = Vec::new();
    for s in &doc.stmts {
        match s {
            Stmt::Frame(f) => {
                let mut stack = vec![f.name.clone()];
                walk(&f.body, &mut stack, &mut out);
            }
            Stmt::Template(el) => {
                let mut stack = Vec::new();
                walk(&el.body, &mut stack, &mut out);
            }
            _ => {}
        }
    }
    Some(out)
}

const SCREEN_FILES: &[(&str, u8, &str)] = &[
    ("War3xLocal.mpq", 2, "UI\\FrameDef\\Glue\\MainMenu.fdf"),
    ("War3Patch.mpq", 3, "UI\\FrameDef\\Glue\\OptionsMenu.fdf"),
    (
        "War3xLocal.mpq",
        4,
        "UI\\FrameDef\\Glue\\SinglePlayerMenu.fdf",
    ),
    ("War3Patch.mpq", 5, "UI\\FrameDef\\Glue\\Skirmish.fdf"),
    (
        "War3xLocal.mpq",
        6,
        "UI\\FrameDef\\Glue\\CustomCampaignMenu.fdf",
    ),
    (
        "War3Patch.mpq",
        8,
        "UI\\FrameDef\\Glue\\LocalMultiplayerJoin.fdf",
    ),
    (
        "War3Patch.mpq",
        9,
        "UI\\FrameDef\\Glue\\LocalMultiplayerCreate.fdf",
    ),
    (
        "War3Patch.mpq",
        10,
        "UI\\FrameDef\\Glue\\LocalMultiplayerLoad.fdf",
    ),
    ("War3xLocal.mpq", 11, "UI\\FrameDef\\Glue\\GameChatroom.fdf"),
    ("War3xLocal.mpq", 12, "UI\\FrameDef\\Glue\\ScoreScreen.fdf"),
    (
        "War3Patch.mpq",
        13,
        "UI\\FrameDef\\Glue\\LoadSavedGameScreen.fdf",
    ),
    (
        "War3Patch.mpq",
        14,
        "UI\\FrameDef\\Glue\\ViewReplayScreen.fdf",
    ),
];

// ─────────────────────────
// T0：证据身份钉（摘要 sha256＋计数＋事实锚）
// ─────────────────────────

#[test]
fn t0_evidence_identity_pins() {
    let raw = std::fs::read(Path::new(ROOT).join(SUMMARY_REL)).expect("摘要应存在");
    assert_eq!(raw.len(), SUMMARY_LEN, "摘要 14,630 B");
    let got = sha256(&raw);
    let got_hex: String = got.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(
        got_hex, SUMMARY_SHA256,
        "摘要 sha256（--write/--check 双跑同哈希）"
    );
    let sb = String::from_utf8(raw).expect("摘要 UTF-8");
    assert_eq!(sb.matches("[PASS]").count(), 52, "52 PASS");
    assert_eq!(sb.matches("[FAIL]").count(), 0, "0 FAIL");
    let e0325 = std::fs::read_to_string(Path::new(ROOT).join("docs/evidence/e0325.md")).unwrap();
    for anchor in [
        "### 事实㉟ TabFocusNext 注册记录链消费者＝FUN_6f091430 解析站",
        "### 事实㊱ 环边插入原语与环构建五路（TABFOCUSNODE 写入时机全链，沿留4 静态面定谳）",
        "### 事实㊳ 按钮焦点态通知链与状态索引（R179「无在档取证＝登记不造」面补证闭合）",
        "### 事实㊴ Shift 反向遍历（FDF 域）销案核（R179 沿留清账）",
        "### 沿留（带界）",
    ] {
        assert!(e0325.contains(anchor), "e0325.md 增补十锚：{anchor}");
    }
}

// ─────────────────────────
// T1：TAB_RING_EDGES ↔ 语料逐屏全表机械对合（50 对；语料序＝表序）
// ─────────────────────────

#[test]
fn t1_ring_edges_match_corpus_all_screens() {
    let mut total = 0usize;
    for &(mpq, screen, fdf) in SCREEN_FILES {
        let Some(pairs) = corpus_tabfocus_pairs(mpq, fdf) else {
            println!("SKIP_ENV missing {mpq}");
            return;
        };
        let table: Vec<(&str, &str)> = TAB_RING_EDGES
            .iter()
            .filter(|(s, _, _)| *s == screen)
            .map(|(_, h, t)| (*h, *t))
            .collect();
        assert_eq!(
            table.len(),
            pairs.len(),
            "屏 {screen} 表行数＝语料对数（{fdf}）"
        );
        for (i, ((host, target), (chost, ctarget))) in table.iter().zip(pairs.iter()).enumerate() {
            assert_eq!(host, chost, "屏 {screen} 对 {i} 宿主裸名（语料路径末段）");
            assert_eq!(target, ctarget, "屏 {screen} 对 {i} 目标帧名");
        }
        total += pairs.len();
    }
    assert_eq!(total, 50, "menuflow 屏域 12 档合计 50 对（E1 attribution）");
    assert_eq!(TAB_RING_EDGES.len(), 50, "表行合计 50");
}

// ─────────────────────────
// T2：EDITBOX_TAB_NEXT 编辑框出发行视图（子集对合＋查表两支）
// ─────────────────────────

#[test]
fn t2_editbox_view_subset_and_lookup() {
    assert_eq!(EDITBOX_TAB_NEXT.len(), 3, "编辑框出发行恰三");
    for (screen, host, target) in EDITBOX_TAB_NEXT {
        assert!(
            TAB_RING_EDGES
                .iter()
                .any(|(s, h, t)| s == screen && h == host && t == target),
            "行 ({screen}, {host}, {target}) ∈ TAB_RING_EDGES（子集对合）"
        );
        assert!(
            !target.contains("EditBox"),
            "三行目标帧全非编辑框（R179 承载域注记维持）"
        );
        assert_eq!(
            editbox_next_target(*screen, host),
            Some(*target),
            "editbox_next_target 命中支（{host}）"
        );
    }
    assert_eq!(
        editbox_next_target(3, "GamePortEditBox"),
        None,
        "查表未命中支（屏 3 环全按钮）"
    );
    assert_eq!(
        editbox_next_target(8, "CancelButton"),
        None,
        "查表未命中支（宿主不匹配）"
    );
}

// ─────────────────────────
// T3：walk_declared_ring 纯核向量（c8c0 步进序承载＋cb0 终止条件对合）
// ─────────────────────────

#[test]
fn t3_walk_declared_ring_vectors() {
    // 屏 11 三帧声明全环（回边 CancelButton→ChatEditBox＝R179 登记闭合）。
    let (seq, closed) = walk_declared_ring(11, "ChatEditBox");
    assert_eq!(
        seq,
        vec!["ChatEditBox", "StartGameButton", "CancelButton"],
        "屏 11 全环步进序"
    );
    assert!(closed, "屏 11＝声明全环（回起点终止＝9cb0 终止条件对合）");
    // 屏 4 十一帧声明全环（11 对闭链＝11 帧；旧注「十二帧」勘正面＝本窗对账）。
    let (seq4, closed4) = walk_declared_ring(4, "NewProfileEditBox");
    assert_eq!(seq4.len(), 11, "屏 4 十一帧环");
    assert_eq!(seq4[0], "NewProfileEditBox", "屏 4 环首＝编辑框");
    assert_eq!(seq4[10], "ProfileButton", "屏 4 环尾＝回边宿主");
    assert!(closed4, "屏 4＝声明全环");
    // 屏 8 五帧开链（CancelButton 无声明出边＝默认环边沿留4 域）。
    let (seq8, closed8) = walk_declared_ring(8, "PlayerNameEditBox");
    assert_eq!(
        seq8,
        vec![
            "PlayerNameEditBox",
            "LoadButton",
            "CreateButton",
            "JoinButton",
            "CancelButton"
        ],
        "屏 8 开链步进序"
    );
    assert!(!closed8, "屏 8＝开链（链端＝默认环边沿留域）");
    // 屏 3 两分量：OptionsMenu 五链开链＋ConfirmDialog 互指环。
    let (seq3a, closed3a) = walk_declared_ring(3, "GameplayButton");
    assert_eq!(
        seq3a,
        vec![
            "GameplayButton",
            "VideoButton",
            "SoundButton",
            "OKButton",
            "CancelButton"
        ],
        "屏 3 OptionsMenu 链步进序"
    );
    assert!(!closed3a, "屏 3 OptionsMenu＝开链");
    let (seq3b, closed3b) = walk_declared_ring(3, "ConfirmOKButton");
    assert_eq!(
        seq3b,
        vec!["ConfirmOKButton", "ConfirmCancelButton"],
        "屏 3 ConfirmDialog 环步进序"
    );
    assert!(closed3b, "屏 3 ConfirmDialog＝互指全环");
    // 屏 10 互指环＋屏 12 SaveReplay 段全环（含编辑框成员）。
    let (seq10, closed10) = walk_declared_ring(10, "OKButton");
    assert_eq!(seq10, vec!["OKButton", "CancelButton"], "屏 10 互指环");
    assert!(closed10, "屏 10＝全环");
    let (seq12, closed12) = walk_declared_ring(12, "SaveReplaySaveButton");
    assert_eq!(
        seq12,
        vec![
            "SaveReplaySaveButton",
            "SaveReplayDeleteButton",
            "SaveReplayCancelButton",
            "SaveReplayFileEditBox"
        ],
        "屏 12 SaveReplay 段步进序（编辑框在环＝产品屏 12 零承载域登记）"
    );
    assert!(closed12, "屏 12 SaveReplay 段＝全环");
    // 屏 5 分支形（双入边同指向 CreateGameButton＝无出边开链）。
    let (seq5, closed5) = walk_declared_ring(5, "MapInfoButton");
    assert_eq!(
        seq5,
        vec!["MapInfoButton", "CreateGameButton"],
        "屏 5 分支形步进序"
    );
    assert!(!closed5, "屏 5＝分支开链");
    // 成员资格两支：环外帧（屏 3 GamePortEditBox）＝查不得域；入边目标（屏 8
    // CancelButton＝开链端）＝成员。
    assert!(
        !ring_is_member(3, "GamePortEditBox"),
        "屏 3 GamePortEditBox＝环外帧"
    );
    assert!(
        ring_is_member(8, "CancelButton"),
        "屏 8 CancelButton＝成员（入边目标）"
    );
    assert_eq!(
        ring_next(8, "CancelButton"),
        None,
        "屏 8 CancelButton＝无声明出边"
    );
}

// ─────────────────────────
// T4：按钮状态索引选择器＋自动失焦门纯核向量（事实㊳ §D 行机械摘取＋位形
// 手算——期望值不取自实现输出）
// ─────────────────────────

#[test]
fn t4_button_state_index_and_auto_unfocus_vectors() {
    // 外态（**MENU-FOCUS6-W R189 按 E-0325 增补十一事实㊷ 定谳勘正**）：`0x67`
    // 恰为「bit2 置 ∧ bit9 清」单象限，其余三相（含 bit2 清×bit9 清）皆 `0x66`
    // ——增补十旧读法「bit2 置∨bit9 清→0x67」为勘正候选，V1/V3/V4 期望随定谳改写
    // （红转绿记录见套件 `menu_focusvis_e0325` T4 与任务档）。内态 D9 不变：
    // bit0 清→0x65；bit0∧bit1∧bit4∧域B bit0→0x64；余支未钉＝None。
    // V1 焦点组合：a=0x17（bit0|1|2|4）b=0x201（bit9|bit0）＝(0x66, 0x64)
    // （bit2 与 bit9 同置⇒装配链位回落 Up）。
    assert_eq!(
        button_state_index(0x17, 0x201),
        (0x66, Some(0x64)),
        "V1 焦点组合（bit2∧bit9⇒外态 0x66；焦点组合⇒内态 0x64）"
    );
    // V2 内 0x66 形：a=0x13（bit0|1|4，bit2 清）b=0x200（bit9 置，bit0 清）
    // ＝(0x66, None)（内态余支未钉）。
    assert_eq!(
        button_state_index(0x13, 0x200),
        (0x66, None),
        "V2 外态 0x66（bit2 清∧bit9 置）；内态余支未钉"
    );
    // V3 禁用：a=0x4（bit2 置，bit0 清）b=0x200（bit9 置）＝(0x66, 0x65)
    // 〔R189 勘正：bit2 与 bit9 同置⇒外态回落 Up 0x66〕；禁用内态 0x65。
    assert_eq!(
        button_state_index(0x4, 0x200),
        (0x66, Some(0x65)),
        "V3 禁用（bit2∧bit9⇒外态 0x66；bit0 清→内态 0x65）"
    );
    // V4 域B 零态：a=0x0 b=0x0＝(0x66, 0x65)（bit2 清⇒外态 0x66〔R189 勘正：
    // 旧「bit9 清→0x67」读法作废〕；bit0 清⇒内态 0x65）。
    assert_eq!(
        button_state_index(0x0, 0x0),
        (0x66, Some(0x65)),
        "V4 bit2 清⇒外态 0x66；禁用⇒内态 0x65"
    );
    // V5 非焦点组合：a=0x1（bit0 置，bit1/bit4 清）b=0x200＝(0x66, None)。
    assert_eq!(
        button_state_index(0x1, 0x200),
        (0x66, None),
        "V5 非焦点组合（内态余支未钉）"
    );
    // 自动失焦门 D5：bit0 变 ∧ 单焦点槽==this ∧ be360(this,1)==0（使能位清）
    // →true；余三支 false。
    assert!(
        auto_unfocus_on_disable(true, true, false),
        "V6 使能位变化∧聚焦槽∧现值禁用＝自动失焦"
    );
    assert!(
        !auto_unfocus_on_disable(true, true, true),
        "V7 现值使能＝门不过"
    );
    assert!(
        !auto_unfocus_on_disable(false, true, false),
        "V8 bit0 未变＝门不过"
    );
    assert!(
        !auto_unfocus_on_disable(true, false, false),
        "V9 非聚焦槽＝门不过"
    );
}

// ─────────────────────────
// T5：TAB_FOCUS_PUSH_HOSTS 语料对合（R179 面维持；事实㊱ 路三声明面）
// ─────────────────────────

#[test]
fn t5_push_hosts_match_corpus() {
    assert_eq!(TAB_FOCUS_PUSH_HOSTS.len(), 5, "Push 宿主恰五");
    let corpus: &[(&str, &str, &str)] = &[
        (
            "War3Patch.mpq",
            "UI\\FrameDef\\Glue\\Skirmish.fdf",
            "Skirmish",
        ),
        (
            "War3Patch.mpq",
            "UI\\FrameDef\\Glue\\LoadSavedGameScreen.fdf",
            "LoadSavedGameScreen",
        ),
        (
            "War3Patch.mpq",
            "UI\\FrameDef\\Glue\\ViewReplayScreen.fdf",
            "ViewReplayScreen",
        ),
        (
            "War3xLocal.mpq",
            "UI\\FrameDef\\Glue\\CustomCampaignMenu.fdf",
            "CustomCampaignMenu",
        ),
        (
            "War3Patch.mpq",
            "UI\\FrameDef\\Glue\\LocalMultiplayerJoin.fdf",
            "LocalMultiplayerJoin",
        ),
    ];
    for (mpq, fdf, host) in corpus {
        let p = Path::new(CORPUS).join(mpq);
        if !p.is_file() {
            println!("SKIP_ENV missing {mpq}");
            return;
        }
        let crypt = CryptTable::new();
        let mut arch = Archive::open(&p).expect("MPQ open");
        let raw = arch
            .read_file(&crypt, fdf.as_bytes())
            .unwrap_or_else(|e| panic!("read {fdf}: {e:?}"));
        let text = String::from_utf8(raw).expect("FDF UTF-8");
        let doc: Document = war3::fdf::parse(&text).unwrap_or_else(|e| panic!("parse: {e:?}"));
        let mut has_push = false;
        for s in &doc.stmts {
            if let Stmt::Frame(f) = s {
                if f.name == *host {
                    has_push = f.body.entries.iter().any(
                        |e| matches!(e, Entry::Property { name, .. } if name == "TabFocusPush"),
                    );
                }
            }
        }
        assert!(has_push, "语料含 Push 宿主 {host}（屏根声明）");
        assert!(
            TAB_FOCUS_PUSH_HOSTS.iter().any(|(_, h)| h == host),
            "表含 {host}"
        );
    }
}
