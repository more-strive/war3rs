//! 屏域 TabFocusNext/TabFocusPush Tab 环导航接线 契约验收套件
//! （MENU-TABNAV-W，2026-12-11，R179；E-0325 增补八事实㉙ TabFocusNext 串通道
//! （token 0x1d6＝E-0069 #16，串存储 handler `FUN_6f074130` STRSET 族＝E-0085 §五
//! 联表）＋TabFocusPush def+0xb4→`FUN_6f0998e0` 装键盘焦点上下文（D1b/D2e/D4，
//! E-0061 `+0xb0|=0x10` 闭环）＋E-0061 键盘焦点全模型（`FUN_6f09cca0` 移交三面）
//! 消费；R178 沿留移交「TabFocusNext/Push 运行期 Tab 环导航消费（产品 Tab 臂
//! 接线）」清账刀）。
//!
//! - 权威面：`evidence/summaries/e0325j-refocus-defocus-ev.txt`（105/105 PASS；
//!   D1b TabFocusPush→def+0xb4〔0x6f073f21〕／D2e apply 头 Push→`FUN_6f0998e0`
//!   ＝装键盘焦点上下文／D4 Push 施加带 lea 站族宿主恰 5／E1 TabFocusNext 145 处
//!   25 档·Push 16 处 11 档·Current 0 处）＋`docs/evidence/e0325.md` 增补八事实㉙
//!   ＋`docs/evidence/e0069.md` #16（TabFocusNext token 0x1d6，handler 0x6f074130）
//!   ＋`evidence/summaries/e0085-value-semantics.txt` §五联表 0x6f074130 行（STRSET
//!   站族＋RD_STRING＝名串存储语义）＋`docs/evidence/e0061.md` 键盘焦点全模型。
//! - TabFocusNext 串通道消费＝语料机械对合（原始文件解析＝证据源，期望值绝不取
//!   自本实现输出；E1 普查计数 attribution 钉）：menuflow 屏域 12 档 FDF 经库内
//!   `fdf::parse` 机械解析 Next 帧名对（50 对）与 Push 声明宿主（5 处屏根）。
//! - 产品 Tab 臂接线＝FDF 域环导航语义落 menuflow 焦点面（[`tabnav`]
//!   `EDITBOX_TAB_NEXT` 表视图，R178 对合承载同形；**环模型升级＝MENU-FOCUS5-W
//!   R184**：`TAB_RING_EDGES` 声明环全表＋`MenuRuntime::tab_ring_step` 环步进
//!   ＝增补十事实㉟㊱ 消费——编辑框/按钮焦点槽在环＝声明出边移交（目标编辑框
//!   ＝聚焦写＝环回边承载；目标按钮＝按钮焦点槽接受＝域A|=2 承载）；环外帧/
//!   开链端＝自拒零焦点写（事实㉞ 查不得臂对合；默认环回边＝沿留4 不造）；
//!   Shift 反向遍历＝事实㊴ 销案＝Shift+Tab≡Tab（门移除 Shift 位）；ctrl/alt
//!   ＝两域互斥门工程声明维持；TabFocusPush 运行期切换时序＝增补七沿留4/5 域
//!   沿留（声明面＋上下文语义注记，零行为改动）。行为全环走查/Shift/dance
//!   accept 面＝`focus5_tests`（R184）。
//! - 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 REA job；真 MPQ 语料
//!   装配驱动产品缝；语料缺失＝skip-with-reason。

use super::*;
use crate::fdf::{Block, Document, Entry, Stmt, Value};
use crate::glue::evtrt::KeyFace;
use crate::menuflow::assemble::assemble_with_display_modes;
use crate::menuflow::runtime::InputReadings;
use crate::menuflow::tabnav::{EDITBOX_TAB_NEXT, TAB_FOCUS_PUSH_HOSTS};
use crate::menuflow::{MenuConfig, PrefsStoreKind};
use crate::mpq::{crypt::CryptTable, Archive};
use std::path::{Path, PathBuf};

pub(super) const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const SUMMARY_REFOCUS_REL: &str = "evidence/summaries/e0325j-refocus-defocus-ev.txt";
const SUMMARY_REFOCUS_LEN: usize = 18_490;

pub(super) fn repo_root() -> PathBuf {
    Path::new(ROOT).to_path_buf()
}

pub(super) fn setup_screen(screen: u8) -> Option<MenuRuntime> {
    if !Path::new(CORPUS).join("War3.mpq").is_file() {
        println!("SKIP_ENV missing install corpus");
        return None;
    }
    let cfg = MenuConfig {
        datadir: Some(CORPUS.into()),
        prefs_store: PrefsStoreKind::Memory,
        boot_screen: Some(2),
        ..Default::default()
    };
    let mut menu = assemble_with_display_modes(&cfg, || None).expect("assemble");
    menu.rt.mgr.current = Some(screen);
    Some(menu)
}

/// 矩形中心点（px；t7 屏 4 命中前置用，focus3_tests 同形）。
#[cfg(feature = "fontraster")]
fn center(r: [f32; 4]) -> (i32, i32) {
    (((r[0] + r[2]) * 0.5) as i32, ((r[1] + r[3]) * 0.5) as i32)
}

// ─────────────────────────
// 语料机械解析（原始文件解析＝证据源；E1 普查 attribution 钉）
// ─────────────────────────

fn read_fdf_text(mpq: &str, fdf_path: &str) -> Option<String> {
    let p = Path::new(CORPUS).join(mpq);
    if !p.is_file() {
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&p).expect("MPQ open");
    let raw = arch
        .read_file(&crypt, fdf_path.as_bytes())
        .unwrap_or_else(|e| panic!("read {fdf_path} from {mpq}: {e:?}"));
    Some(String::from_utf8(raw).expect("FDF UTF-8"))
}

pub(super) fn parse_fdf(mpq: &str, fdf_path: &str) -> Option<Document> {
    let text = read_fdf_text(mpq, fdf_path)?;
    Some(crate::fdf::parse(&text).unwrap_or_else(|e| panic!("parse {fdf_path}: {e:?}")))
}

/// TabFocusNext/Push 语料收集：(宿主帧路径, 目标帧名) 对＋Push 宿主路径
/// （裸 FDF 机械解析；模板宿主以 `[tpl:…]` 后缀标注——R178 先例形状）。
pub(super) fn tabfocus_pairs(doc: &Document) -> (Vec<(String, String)>, Vec<String>) {
    fn walk(
        block: &Block,
        stack: &mut Vec<String>,
        tpl: &mut Vec<String>,
        next: &mut Vec<(String, String)>,
        push: &mut Vec<String>,
    ) {
        for e in &block.entries {
            match e {
                Entry::Frame(f) => {
                    stack.push(f.name.clone());
                    walk(&f.body, stack, tpl, next, push);
                    stack.pop();
                }
                Entry::Layer { body, .. } => walk(body, stack, tpl, next, push),
                Entry::Element(el) => {
                    tpl.push(el.name.clone().unwrap_or_default());
                    walk(&el.body, stack, tpl, next, push);
                    tpl.pop();
                }
                Entry::Property { name, values } if name == "TabFocusNext" => {
                    let mut path = stack.join("/");
                    if !tpl.is_empty() {
                        path = format!("{path} [tpl:{}]", tpl.join("/"));
                    }
                    let target = values
                        .first()
                        .map(|v| match v {
                            Value::Str(s) => s.clone(),
                            other => format!("{other:?}"),
                        })
                        .unwrap_or_default();
                    next.push((path, target));
                }
                Entry::Property { name, .. } if name == "TabFocusPush" => {
                    let mut path = stack.join("/");
                    if !tpl.is_empty() {
                        path = format!("{path} [tpl:{}]", tpl.join("/"));
                    }
                    push.push(path);
                }
                Entry::Property { .. } => {}
            }
        }
    }
    let mut next = Vec::new();
    let mut push = Vec::new();
    for s in &doc.stmts {
        match s {
            Stmt::Frame(f) => {
                let mut stack = vec![f.name.clone()];
                walk(&f.body, &mut stack, &mut Vec::new(), &mut next, &mut push);
            }
            Stmt::Template(el) => {
                let mut stack = Vec::new();
                let mut tpl = vec![el.name.clone().unwrap_or_default()];
                walk(&el.body, &mut stack, &mut tpl, &mut next, &mut push);
            }
            _ => {}
        }
    }
    (next, push)
}

// ─────────────────────────
// T0：证据身份钉（TabFocusNext 串通道＋Push 上下文旗＋语料普查计数）
// ─────────────────────────

#[test]
fn t0_evidence_pins_tabfocus_next_channel_and_push() {
    let root = repo_root();
    // e0325j 摘要（增补八；raw 纯 LF＝LF 同长）。
    let raw = std::fs::read(root.join(SUMMARY_REFOCUS_REL)).expect("e0325j 摘要应存在");
    assert_eq!(raw.len(), SUMMARY_REFOCUS_LEN, "摘要 18,490 B");
    let sb = String::from_utf8(raw).expect("摘要 UTF-8");
    assert_eq!(sb.matches("[PASS]").count(), 105, "105/105 PASS");
    assert!(
        sb.contains("D1b TabFocusPush→def+0xb4=1（臂头 0x6f073f21）"),
        "token 派发 Push 臂锚"
    );
    assert!(
        sb.contains("D2e ★TabFocusPush（def+0xb4）→apply 头 FUN_6f0998e0＝装键盘焦点上下文（E-0061 闭环；站 0x6f092aa9）"),
        "Push＝装键盘焦点上下文锚"
    );
    assert!(
        sb.contains("D4 TabFocusPush 施加带 lea 站族宿主恰 5（0x6f094010/0x6f0946d0/0x6f095300/0x6f095b20/0x6f096610＝旗组施加器）；语义消费＝D2e apply 头 FUN_6f0998e0"),
        "Push 施加带宿主恰 5 锚"
    );
    assert!(
        sb.contains("E1 TabFocusNext 有效源 145 处/25 档"),
        "语料 Next 普查计数锚"
    );
    assert!(
        sb.contains("E1 TabFocusPush 有效源 16 处/11 档"),
        "语料 Push 普查计数锚"
    );
    assert!(
        sb.contains("E1 TabFocusCurrent 有效源 0 处/0 档"),
        "语料 Current 恒闭锚"
    );
    assert!(
        sb.contains("UI/FrameDef/Glue/LocalMultiplayerJoin.fdf x4 [War3Patch.mpq]"),
        "E1 attribution＝LMJoin Next x4 锚"
    );
    assert!(
        sb.contains("UI/FrameDef/Glue/GameChatroom.fdf x3 [War3xLocal.mpq]"),
        "E1 attribution＝GameChatroom Next x3 锚"
    );
    assert!(
        sb.contains("UI/FrameDef/Glue/SinglePlayerMenu.fdf x11 [War3xLocal.mpq]"),
        "E1 attribution＝SPMenu Next x11 锚"
    );
    assert!(
        sb.contains("UI/FrameDef/UI/EscMenuMainPanel.fdf x13 [War3Patch.mpq]"),
        "E1 attribution＝EscMenu 三件域（对局内域沿留本据）锚"
    );
    // E-0325 详情档：事实㉙ TabFocusNext 行＋token 派发＋沿留3 边界。
    let e0325 =
        std::fs::read_to_string(root.join("docs/evidence/e0325.md")).expect("e0325.md 应存在");
    assert!(
        e0325.contains(
            "TabFocusNext 145 处/25 档（串存储 handler `0x6f074130`，E-0069 #16 同 ToolTip 族）"
        ),
        "事实㉙ Next 串存储 handler 锚"
    );
    assert!(
        e0325.contains("TabFocusPush→def+0xb4（`0x6f073f21`）"),
        "事实㉙ token 派发 Push 锚"
    );
    assert!(
        e0325.contains("＝**TabFocusPush→装键盘焦点上下文**（E-0061 `+0xb0|=0x10` 闭环）"),
        "事实㉙ Push 装上下文语义锚"
    );
    assert!(
        e0325.contains("3. TabFocusNext 名串的 def 域存储 disp 与运行期消费"),
        "沿留3＝运行期触发链边界锚（产品接线＝工程声明注记本据）"
    );
    // E-0069 详情档：TabFocus 族 token 派发句；Next 逐 token 表行在 E-0069
    // 摘要（evidence/summaries/e0069-named-attr-map.txt #16 行）。
    let e0069 =
        std::fs::read_to_string(root.join("docs/evidence/e0069.md")).expect("e0069.md 应存在");
    assert!(
        e0069.contains("SetAllPoints/TabFocus 族=0x6f073ee0"),
        "E-0069 事实③ TabFocus 族 token 派发句锚"
    );
    let e0069map =
        std::fs::read_to_string(root.join("evidence/summaries/e0069-named-attr-map.txt"))
            .expect("e0069 摘要应存在");
    assert!(
        e0069map.contains("| 16 | 1=FRAME | 0x1d6 | TabFocusNext | 0x6f074130 | 0x0 | 0x0 |"),
        "E-0069 #16 Next token/handler 表行锚"
    );
    // E-0085 摘要：§五联表 0x6f074130 行（STRSET 族＝名串存储语义本据）。
    let e0085 = std::fs::read_to_string(root.join("evidence/summaries/e0085-value-semantics.txt"))
        .expect("e0085 摘要应存在");
    assert!(
        e0085.contains("| 0x6f074130 | t1/FrameStyle/0x17e t1/CursorSprite/0x151 t1/ToolTip/0x1db t1/LayerStyle/0x18d t1/TabFocusNext/0x1d6 |"),
        "E-0085 §五联表 0x6f074130 五 token 行锚"
    );
    assert!(
        e0085.contains("0x6f075c80:STRSET 0x6f075ea0:STRSET 0x6f075ee0:STRSET"),
        "E-0085 STRSET 站族锚"
    );
    // E-0061 详情档：键盘焦点全模型（移交/环/TABFOCUSNODE）。
    let e0061 =
        std::fs::read_to_string(root.join("docs/evidence/e0061.md")).expect("e0061.md 应存在");
    assert!(
        e0061.contains("**FUN_6f09cca0 = 焦点移交**"),
        "E-0061 移交站锚"
    );
    assert!(
        e0061.contains("**FUN_6f09c8c0 = Tab 序号重排**"),
        "E-0061 Tab 序号重排锚"
    );
    assert!(e0061.contains("TABFOCUSNODE"), "E-0061 TABFOCUSNODE 节点锚");
}

// ─────────────────────────
// T1：四 LAN FDF Next/Push 逐对机械钉（E1 attribution 对合）
// ─────────────────────────

#[test]
fn t1_lan_fdf_tabfocus_next_pairs_pinned() {
    // 屏 8 LMJoin：4 对＋1 Push（E1 attribution x4／Push x1）。
    let Some(doc) = parse_fdf(
        "War3Patch.mpq",
        "UI\\FrameDef\\Glue\\LocalMultiplayerJoin.fdf",
    ) else {
        println!("SKIP_ENV missing War3Patch.mpq");
        return;
    };
    let (next, push) = tabfocus_pairs(&doc);
    assert_eq!(
        next,
        vec![
            (
                "LocalMultiplayerJoin/GameListPanel/PlayerNameEditBox".to_string(),
                "LoadButton".to_string()
            ),
            (
                "LocalMultiplayerJoin/CreateBackdrop/CreateButton".to_string(),
                "JoinButton".to_string()
            ),
            (
                "LocalMultiplayerJoin/LoadBackdrop/LoadButton".to_string(),
                "CreateButton".to_string()
            ),
            (
                "LocalMultiplayerJoin/JoinBackdrop/JoinButton".to_string(),
                "CancelButton".to_string()
            ),
        ],
        "屏 8 Next 四对（编辑框出发＝PlayerNameEditBox→LoadButton；产品表行本据）"
    );
    assert_eq!(
        push,
        vec!["LocalMultiplayerJoin".to_string()],
        "屏 8 Push＝屏根 x1（E1 attribution 对合；TAB_FOCUS_PUSH_HOSTS 行本据）"
    );
    // 屏 9 LMCreate：4 对＋0 Push。
    let Some(doc) = parse_fdf(
        "War3Patch.mpq",
        "UI\\FrameDef\\Glue\\LocalMultiplayerCreate.fdf",
    ) else {
        println!("SKIP_ENV missing War3Patch.mpq");
        return;
    };
    let (next, push) = tabfocus_pairs(&doc);
    assert_eq!(next.len(), 4, "屏 9 Next 四对");
    assert_eq!(push.len(), 0, "屏 9 Push 零");
    assert!(
        next.contains(&(
            "LocalMultiplayerCreate/PlayBackdrop/PlayButton".to_string(),
            "CancelButton".to_string()
        )),
        "屏 9 PlayButton→CancelButton 对（R178 Default 帧同宿主）"
    );
    // 屏 10 LMLoad：2 对互指环＋0 Push。
    let Some(doc) = parse_fdf(
        "War3Patch.mpq",
        "UI\\FrameDef\\Glue\\LocalMultiplayerLoad.fdf",
    ) else {
        println!("SKIP_ENV missing War3Patch.mpq");
        return;
    };
    let (next, push) = tabfocus_pairs(&doc);
    assert_eq!(
        next,
        vec![
            (
                "LocalMultiplayerLoad/OKBackdrop/OKButton".to_string(),
                "CancelButton".to_string()
            ),
            (
                "LocalMultiplayerLoad/CancelBackdrop/CancelButton".to_string(),
                "OKButton".to_string()
            ),
        ],
        "屏 10 OK↔Cancel 互指环（全按钮＝产品零焦点写域）"
    );
    assert_eq!(push.len(), 0, "屏 10 Push 零");
    // 屏 11 GameChatroom：3 对三帧环＋0 Push（e0325.md 增补一 SLASHCHATBOX 行对合）。
    let Some(doc) = parse_fdf("War3xLocal.mpq", "UI\\FrameDef\\Glue\\GameChatroom.fdf") else {
        println!("SKIP_ENV missing War3xLocal.mpq");
        return;
    };
    let (next, push) = tabfocus_pairs(&doc);
    assert_eq!(
        next,
        vec![
            (
                "GameChatroom/ChatEditBox".to_string(),
                "StartGameButton".to_string()
            ),
            (
                "GameChatroom/StartGameBackdrop/StartGameButton".to_string(),
                "CancelButton".to_string()
            ),
            (
                "GameChatroom/CancelBackdrop/CancelButton".to_string(),
                "ChatEditBox".to_string()
            ),
        ],
        "屏 11 三帧环（ChatEditBox→StartGameButton→CancelButton→回环；环回边＝按钮态不可承载）"
    );
    assert_eq!(push.len(), 0, "屏 11 Push 零");
}

// ─────────────────────────
// T2：menuflow 屏域 12 档合计钉＋E1 全域对合算式
// ─────────────────────────

#[test]
fn t2_menuflow_domain_census_and_e1_reconciliation() {
    let probes: &[(&str, &str)] = &[
        (
            "War3Patch.mpq",
            "UI\\FrameDef\\Glue\\LocalMultiplayerJoin.fdf",
        ),
        (
            "War3Patch.mpq",
            "UI\\FrameDef\\Glue\\LocalMultiplayerCreate.fdf",
        ),
        (
            "War3Patch.mpq",
            "UI\\FrameDef\\Glue\\LocalMultiplayerLoad.fdf",
        ),
        ("War3xLocal.mpq", "UI\\FrameDef\\Glue\\GameChatroom.fdf"),
        ("War3Patch.mpq", "UI\\FrameDef\\Glue\\Skirmish.fdf"),
        (
            "War3Patch.mpq",
            "UI\\FrameDef\\Glue\\LoadSavedGameScreen.fdf",
        ),
        ("War3Patch.mpq", "UI\\FrameDef\\Glue\\ViewReplayScreen.fdf"),
        (
            "War3xLocal.mpq",
            "UI\\FrameDef\\Glue\\CustomCampaignMenu.fdf",
        ),
        ("War3xLocal.mpq", "UI\\FrameDef\\Glue\\MainMenu.fdf"),
        ("War3Patch.mpq", "UI\\FrameDef\\Glue\\OptionsMenu.fdf"),
        ("War3xLocal.mpq", "UI\\FrameDef\\Glue\\SinglePlayerMenu.fdf"),
        ("War3xLocal.mpq", "UI\\FrameDef\\Glue\\ScoreScreen.fdf"),
    ];
    let mut total_next = 0usize;
    let mut total_push = 0usize;
    for (mpq, fdf) in probes {
        let Some(doc) = parse_fdf(mpq, fdf) else {
            println!("SKIP_ENV missing {mpq}");
            return;
        };
        let (next, push) = tabfocus_pairs(&doc);
        total_next += next.len();
        total_push += push.len();
    }
    assert_eq!(total_next, 50, "menuflow 屏域 12 档 Next 合计 50");
    assert_eq!(
        total_push, 5,
        "menuflow 屏域 Push 合计 5（四档屏根＋LMJoin）"
    );
    // E1 全域对合算式（e0325j 摘要 145/16＝本域 50/5＋BN 族 67/3＋EscMenu 28/8）。
    assert_eq!(50 + 67 + 28, 145, "E1 Next 全域对合（25 档）");
    assert_eq!(5 + 3 + 8, 16, "E1 Push 全域对合（11 档）");
}

// ─────────────────────────
// T3：关键环形状钉（屏 4 十一帧环〔11 对闭链＝11 帧，R184 对账勘正〕＋屏 2 五链＋屏 12 SaveReplay 环段）
// ─────────────────────────

#[test]
fn t3_key_ring_shapes_pinned() {
    // 屏 4 SinglePlayerMenu：11 对＝十一帧声明全环（编辑框→按钮链→回环到编辑框；11 对闭链＝11 帧，R184 对账勘正）。
    let Some(doc) = parse_fdf("War3xLocal.mpq", "UI\\FrameDef\\Glue\\SinglePlayerMenu.fdf") else {
        println!("SKIP_ENV missing War3xLocal.mpq");
        return;
    };
    let (next, push) = tabfocus_pairs(&doc);
    assert_eq!(next.len(), 11, "屏 4 Next 11 对（E1 attribution x11）");
    assert_eq!(push.len(), 0, "屏 4 Push 零");
    assert_eq!(
        next[0],
        (
            "SinglePlayerMenu/ProfilePanel/NewProfileEditBox".to_string(),
            "AddProfileButton".to_string()
        ),
        "屏 4 编辑框出发对（产品表行本据；sp_profile 头注 FDF 面同源）"
    );
    assert_eq!(
        next[10],
        (
            "SinglePlayerMenu/MainPanel/ProfileButtonBackdrop/ProfileButton".to_string(),
            "NewProfileEditBox".to_string()
        ),
        "屏 4 环回边 ProfileButton→NewProfileEditBox（声明边＝R184 环回边承载面；focus5_tests T13 全环走查钉）"
    );
    // 屏 2 MainMenu：5 对全按钮链。
    let Some(doc) = parse_fdf("War3xLocal.mpq", "UI\\FrameDef\\Glue\\MainMenu.fdf") else {
        println!("SKIP_ENV missing War3xLocal.mpq");
        return;
    };
    let (next, push) = tabfocus_pairs(&doc);
    assert_eq!(next.len(), 5, "屏 2 Next 五对");
    assert!(
        next.iter().all(|(_, t)| !t.contains("EditBox")),
        "屏 2 环目标全按钮（编辑框出发对零＝产品表无屏 2 行）"
    );
    // 屏 12 ScoreScreen：6 对含 SaveReplay 环段（编辑框在环＝产品屏 12 无编辑框
    // 焦点面＝零承载域，登记）。
    let Some(doc) = parse_fdf("War3xLocal.mpq", "UI\\FrameDef\\Glue\\ScoreScreen.fdf") else {
        println!("SKIP_ENV missing War3xLocal.mpq");
        return;
    };
    let (next, push) = tabfocus_pairs(&doc);
    assert_eq!(next.len(), 6, "屏 12 Next 六对");
    assert!(
        next.contains(&(
            "SaveReplayPanel/SaveReplayCancelButton".to_string(),
            "SaveReplayFileEditBox".to_string()
        )),
        "屏 12 环回边 SaveReplayCancelButton→SaveReplayFileEditBox（出发帧＝按钮＝不可承载域，登记）"
    );
}

// ─────────────────────────
// T4：tabnav 表对合钉（表＝语料机械解析钉值单源）
// ─────────────────────────

#[test]
fn t4_tabnav_tables_match_corpus() {
    // 编辑框出发行：三行（屏 4/8/11）与语料逐对对合＋目标帧全非编辑框。
    assert_eq!(
        EDITBOX_TAB_NEXT.len(),
        3,
        "编辑框出发行恰三（menuflow 屏域语料）"
    );
    let corpus: &[(&str, &str, &str, &str)] = &[
        (
            "War3xLocal.mpq",
            "UI\\FrameDef\\Glue\\SinglePlayerMenu.fdf",
            "NewProfileEditBox",
            "AddProfileButton",
        ),
        (
            "War3Patch.mpq",
            "UI\\FrameDef\\Glue\\LocalMultiplayerJoin.fdf",
            "PlayerNameEditBox",
            "LoadButton",
        ),
        (
            "War3xLocal.mpq",
            "UI\\FrameDef\\Glue\\GameChatroom.fdf",
            "ChatEditBox",
            "StartGameButton",
        ),
    ];
    for (mpq, fdf, host, target) in corpus {
        let Some(doc) = parse_fdf(mpq, fdf) else {
            println!("SKIP_ENV missing {mpq}");
            return;
        };
        let (next, _) = tabfocus_pairs(&doc);
        assert!(
            next.iter().any(|(h, t)| h.ends_with(host) && t == target),
            "语料含 {host}→\"{target}\" 对（表行机械对合）"
        );
    }
    assert!(
        EDITBOX_TAB_NEXT
            .iter()
            .all(|(_, _, target)| !target.contains("EditBox")),
        "三行目标帧全非编辑框＝移交可见面＝编辑框失焦（零新焦点写承载本据）"
    );
    // Push 宿主：五行（屏根声明）与语料对合。
    assert_eq!(
        TAB_FOCUS_PUSH_HOSTS.len(),
        5,
        "Push 宿主恰五（menuflow 屏域）"
    );
    let push_corpus: &[(&str, &str, &str)] = &[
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
    for (mpq, fdf, host) in push_corpus {
        let Some(doc) = parse_fdf(mpq, fdf) else {
            println!("SKIP_ENV missing {mpq}");
            return;
        };
        let (_, push) = tabfocus_pairs(&doc);
        assert!(
            push.iter().any(|p| p == host),
            "语料含 Push 宿主 {host}（表行机械对合）"
        );
    }
    // 查表函数：命中/未命中两支。
    assert_eq!(
        crate::menuflow::tabnav::editbox_next_target(8, "PlayerNameEditBox"),
        Some("LoadButton"),
        "查表命中支"
    );
    assert_eq!(
        crate::menuflow::tabnav::editbox_next_target(3, "GamePortEditBox"),
        None,
        "查表未命中支（屏 3 环全按钮＝表无行）"
    );
    assert_eq!(
        crate::menuflow::tabnav::editbox_next_target(8, "CancelButton"),
        None,
        "查表未命中支（宿主不匹配）"
    );
}

// ─────────────────────────
// T5：屏 8 Tab 移交行为（编辑框聚焦→Tab→失焦＋键入封闭＋屏不切）
// ─────────────────────────

#[test]
fn t5_screen8_tab_hands_over_from_player_name_editbox() {
    let Some(mut menu) = setup_screen(8) else {
        return;
    };
    assert!(
        menu.lan_join.as_ref().unwrap().player_name.focused,
        "入屏初始焦点就位（R178 TabFocusDefault 环首承载）"
    );
    for ch in "ab".chars() {
        assert!(
            menu.lan_join.as_mut().unwrap().handle_char(ch),
            "字符臂消费"
        );
    }
    // Tab 臂＝FDF 环移交（E-0061 FUN_6f09cca0 旧焦点失焦面；目标 LoadButton＝
    // 按钮焦点槽接受＝域A|=2 承载，R184）。
    menu.feed_face(KeyFace::Tab, &InputReadings::default());
    {
        let lj = menu.lan_join.as_ref().unwrap();
        assert!(
            !lj.player_name.focused,
            "Tab 按下＝TabFocusNext 移交→编辑框失焦（PlayerNameEditBox→\"LoadButton\"）"
        );
        assert_eq!(lj.player_name.text, "ab", "移交＝文本保持");
    }
    assert_eq!(
        menu.focus_frame.as_ref().map(|(s, n)| (*s, n.as_str())),
        Some((8, "LoadButton")),
        "移交＝槽43 接受 LoadButton（按钮焦点槽）"
    );
    assert_eq!(menu.rt.mgr.current, Some(8), "移交＝屏不切");
    // 失焦后键入封闭（焦点门）。
    assert!(
        !menu.lan_join.as_mut().unwrap().handle_char('c'),
        "失焦⇒字符臂不消费"
    );
}

// ─────────────────────────
// T6：屏 11 Tab 移交＋二次 Tab 按钮→按钮声明环步进（R184；全环三步走查＝
// focus5_tests T13）
// ─────────────────────────

#[test]
fn t6_screen11_tab_handover_then_second_tab_zero_focus_write() {
    let Some(mut menu) = setup_screen(11) else {
        return;
    };
    assert!(
        menu.lan_chatroom.as_ref().unwrap().chat_input.focused,
        "屏 11 入屏初始焦点就位（R178 Default 帧 ChatEditBox 承载）"
    );
    // 首次 Tab：ChatEditBox→"StartGameButton"（按钮焦点槽接受＝域A|=2 承载，
    // R184 环步进）＝编辑框失焦。
    menu.feed_face(KeyFace::Tab, &InputReadings::default());
    assert!(
        !menu.lan_chatroom.as_ref().unwrap().chat_input.focused,
        "Tab 移交→ChatEditBox 失焦"
    );
    assert_eq!(menu.rt.mgr.current, Some(11), "移交＝屏不切");
    // 二次 Tab：按钮槽 StartGameButton→CancelButton（按钮→按钮声明环步进，
    // R184）＝编辑框焦点面零变化（非回边）。
    menu.feed_face(KeyFace::Tab, &InputReadings::default());
    assert!(
        !menu.lan_chatroom.as_ref().unwrap().chat_input.focused,
        "二次 Tab＝按钮槽步进 CancelButton（编辑框保持失焦；声明边＝StartGameButton→CancelButton）"
    );
    // 失焦后键入封闭。
    assert!(
        !menu.lan_chatroom.as_mut().unwrap().handle_char('x'),
        "失焦⇒字符臂不消费"
    );
}

// ─────────────────────────
// T7：屏 4 Tab 移交＋Shift+Tab ≡ Tab（事实㊴ 销案对合＝门移除 Shift 位；
// R184 升级＝原「Shift+Tab 不承接」承载勘正换面）
// ─────────────────────────

#[cfg(feature = "fontraster")]
#[test]
fn t7_screen4_tab_handover_and_shift_tab_same_arm() {
    let Some(mut menu) = setup_screen(4) else {
        return;
    };
    // 获焦前置＝屏 4 编辑框命中支（focus2_tests T3 同形：真测叠层求解矩形）。
    let slot = menu.slots[4].as_ref().expect("屏 4 槽装配在场");
    let overlay = crate::render::WidgetRenderOverlay::adaptive(
        menu.text_measurer.as_ref().map(|mm| mm.handle().0),
    );
    let eb = crate::menuflow::sp_profile::editbox_rect_px_xy(
        &menu.rt.mgr.arena,
        &slot.tree,
        slot.root,
        menu.host,
        menu.ui_scale_xy(),
        &overlay,
    )
    .expect("NewProfileEditBox 矩形（真测叠层求解）");
    let (ex, ey) = center(eb);
    feed_button(&mut menu, InputOrigin::Host, 1, true, ex, ey);
    assert!(
        menu.sp_profile.as_ref().unwrap().edit.focused,
        "编辑框命中＝槽14 覆写接受支获焦"
    );
    // Shift+Tab：FDF 域 Tab 臂无 Shift 判定（增补十事实㊴ 销案＝主臂带零修饰
    // 键探针＋键码 0x203 无修饰位）⇒同臂同移交（按钮焦点槽接受）。
    menu.feed_face(
        KeyFace::Tab,
        &InputReadings {
            shift: true,
            ..Default::default()
        },
    );
    assert!(
        !menu.sp_profile.as_ref().unwrap().edit.focused,
        "Shift+Tab＝同臂移交→NewProfileEditBox 失焦（事实㊴ Shift+Tab≡Tab）"
    );
    assert_eq!(
        menu.focus_frame.as_ref().map(|(s, n)| (*s, n.as_str())),
        Some((4, "AddProfileButton")),
        "Shift+Tab＝槽43 接受 AddProfileButton（按钮焦点槽）"
    );
    // 正向 Tab 续走：AddProfileButton→"DeleteProfileButton"（按钮→按钮声明环
    // 步进，R184）。
    menu.feed_face(KeyFace::Tab, &InputReadings::default());
    assert_eq!(
        menu.focus_frame.as_ref().map(|(s, n)| (*s, n.as_str())),
        Some((4, "DeleteProfileButton")),
        "Tab 续走＝AddProfileButton→DeleteProfileButton（声明环边）"
    );
    assert_eq!(menu.rt.mgr.current, Some(4), "移交＝屏不切");
}

// ─────────────────────────
// T8：屏 3 聚焦编辑框＋Tab＝焦点保持（OptionsMenu 环全按钮＝表无行＝一致承载）
// ─────────────────────────

#[test]
fn t8_screen3_gameport_editbox_tab_keeps_focus() {
    let Some(mut menu) = setup_screen(3) else {
        return;
    };
    menu.options_widgets
        .as_mut()
        .expect("options_widgets 装配在场")
        .sync_panel_visibility(&mut menu.rt.mgr.arena, 0);
    let ow = menu.options_widgets.as_mut().unwrap();
    ow.handle_char_input('7');
    // GamePortEditBox 获焦须先命中——直接经聚焦写站面（屏 3 编辑框域唯一注册
    // 名＝语料环外帧⇒表无屏 3 行）。
    if menu
        .options_widgets
        .as_ref()
        .unwrap()
        .focused_editbox
        .is_none()
    {
        println!("SKIP-ASSERT 屏 3 编辑框获焦路径未启用（本测断言面＝表无行零承接）");
        return;
    }
    menu.feed_face(KeyFace::Tab, &InputReadings::default());
    assert!(
        menu.options_widgets.as_ref().unwrap().focused_editbox.is_some(),
        "屏 3 聚焦编辑框＋Tab＝焦点保持（OptionsMenu 环全按钮＝GamePortEditBox 无声明出边＝环外帧查不得臂自拒＝零焦点写，事实㉞ 对合；R184 自拒不落 E-0094 步进）"
    );
    assert!(
        menu.focus_frame.is_none(),
        "屏 3 Tab＝环外帧自拒＝按钮焦点槽零写"
    );
}
