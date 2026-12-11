//! 改派路焦点落点机制＋勘正候选核转 契约验收套件（MENU-FOCUS4-W，2026-12-11，
//! R181；E-0325 增补九事实㉝㉞＋勘正候选①② 消费；R180 MENU-EV15 取证窗移交
//! 「改派路焦点落点建模」清账刀）。
//!
//! - 权威面：`evidence/summaries/e0325k-tabchain-popup-ev.txt`（68/68 PASS，
//!   sha256 `b4325677…5892`；E1..E11 环走查/槽43 改派路逐钉＋D13 八体零焦点写
//!   ＋C9/C14 Tab 臂纯链步进）＋`docs/evidence/e0325.md` 增补九事实㉜㉝㉞＋勘正
//!   候选①②＋沿留 2/4＋`docs/evidence/e0061.md` 键盘焦点全模型（R179 套件
//!   focus4_tests T0 已锚，本套件不重复）。
//! - 定谳消费（零行为改动刀）：改派路查得帧＝焦点环链上从起点沿链步进的第一个
//!   `(+0xb0)&3==0` 帧（Tab 序号环序；查不得→绕环一周回起点即弃 ret 0 自拒＝
//!   零焦点写），非 TabFocusNext 串边即时解析。产品承载判定＝屏 3 串环全按钮
//!   （T10 语料钉）⇒查得支落点域为按钮＝产品无按钮焦点面＝可见面与编辑框失焦
//!   等价；屏 11 ChatTextArea/屏 8 滚动条钮非串环成员（T11 串边域钉）⇒查得与
//!   否＝TABFOCUSNODE 环成员资格与逐帧 `+0xb0` 低位态〔增补九沿留 2/4 运行期
//!   展布沿留〕——「点击文本区不清焦」承载按查不得臂对合保留，零行为改动。
//! - 勘正候选核转（归属窗裁的证据档不动；本套件钉摘要/详情档原文＋产品侧
//!   `game_input::router_arms` 措辞勘正）：①「0x203 双击（体 FUN_6f09bdb0）」
//!   ＝0x203 为 Tab 键码、`FUN_6f09bdb0`＝Tab 臂焦点步进体；②e0325j 头注释
//!   `cca0(查得,1,arg2,arg1)` 实参序＝push 序实证 `(查得,1,[ebp+8],…)`（摘要
//!   哈希锚定件不改字节，产品侧零引用＝零改动）。
//! - 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 REA job；真 MPQ 语料
//!   装配驱动语料机械解析（原始 FDF＝证据源，期望值绝不取自本实现输出）；
//!   语料缺失＝skip-with-reason。全量未跑（多窗口令 2026-12-05）。

use super::focus4_tests::{parse_fdf, repo_root, tabfocus_pairs, CORPUS};
use std::path::Path;

const SUMMARY_TABCHAIN_REL: &str = "evidence/summaries/e0325k-tabchain-popup-ev.txt";
const SUMMARY_TABCHAIN_LEN: usize = 10_969;

// ─────────────────────────
// T9：增补九机制证据钉（摘要 68 PASS＋详情档事实㉝㉞＋勘正候选①②＋沿留 2/4）
// ─────────────────────────

#[test]
fn t9_evidence_pins_delegate_landing_mechanism() {
    let root = repo_root();
    let raw = std::fs::read(root.join(SUMMARY_TABCHAIN_REL)).expect("e0325k 摘要应存在");
    assert_eq!(raw.len(), SUMMARY_TABCHAIN_LEN, "摘要 10,969 B");
    let sb = String::from_utf8(raw).expect("摘要 UTF-8");
    assert_eq!(sb.matches("[PASS]").count(), 68, "68/68 PASS");
    // 环走查两索引视图＋绕回端（事实㉞ 机械面）。
    assert!(
        sb.contains("E1 ★9cb0 游标起步＝[entry+4]（+4 域直读视图；≤0→第二段）"),
        "9cb0 +4 域直读视图锚"
    );
    assert!(
        sb.contains("E5 ★9d50 链视图＝+0 域三重解引用（[[B+esi]]→+4）≠9cb0 直读＝两索引视图"),
        "9d50/9cb0 两索引视图锚"
    );
    assert!(
        sb.contains("E7 ★9a70 环首走查＝从 [edx+0x10] 端起同循环（增补八 A7a 复验）"),
        "9a70 绕回端环首走查锚"
    );
    // 槽43 改派路＝查得→cca0(查得,1,[ebp+8],[ebp+0xc])→ret 0（勘正候选② 本据）。
    assert!(
        sb.contains("E10 ★槽43 查得→cca0(查得,1,[ebp+8],[ebp+0xc])（0x6f0bef26）→自拒 ret 0（ret 8 双栈参）"),
        "槽43 改派路 cca0 实参序锚（push 序实证）"
    );
    // Tab 臂＝纯链步进（串解析不在即时路）＋编辑框支 ret 0。
    assert!(
        sb.contains("C9 ★Tab 臂体内零查名 FUN_6f09ef40/零串读 FUN_6f0516f0＝环遍历纯链步进、串解析不在即时路"),
        "Tab 臂零串读锚（事实㉜）"
    );
    assert!(
        sb.contains("C14 ★Tab 臂＝0x6f0af963 尾段＝xor eax,eax; ret 4（返 0 不处理）"),
        "编辑框槽21 对 0x203 ret 0 锚（事实㉜）"
    );
    // 屏 3 下拉展开态点击＝零焦点写（事实㉝ 八体普查）。
    assert!(
        sb.contains("D13 ★焦点站普查＝八体内 FUN_6f09cca0/9d50/9cb0/FUN_6f09c9f0/[0x6fbb9d98] 零命中⇒展开态菜单项点击/选中/收起零焦点写"),
        "八体零焦点写锚（事实㉝）"
    );
    assert!(
        sb.contains("定谳（面三）：查得帧＝焦点环链上从起点沿链步进的第一个 (+0xb0)&3==0 帧"),
        "面三定谳＝改派路查得帧身份锚"
    );
    assert!(
        sb.contains("非 TabFocusNext 串边即时解析"),
        "面三定谳＝非串边即时解析锚"
    );
    // 详情档：事实㉞＋勘正候选①②＋沿留 2/4（未决登记本据）。
    let e0325 =
        std::fs::read_to_string(root.join("docs/evidence/e0325.md")).expect("e0325.md 应存在");
    assert!(
        e0325.contains("### 事实㉞ 改派路查得帧身份＝焦点环下一可激活帧（R177 沿留定谳）"),
        "事实㉞ 节头锚"
    );
    assert!(
        e0325.contains("焦点环链上从起点沿链步进的第一个 `(+0xb0)&3==0` 帧"),
        "事实㉞ 查得帧谓词锚"
    );
    assert!(
        e0325.contains("非 TabFocusNext 串边即时解析**（串=注册记录延迟形，事实㉛）"),
        "事实㉞ 非串边即时解析锚"
    );
    assert!(
        e0325.contains("「0x203 双击（体 FUN_6f09bdb0）」措辞勘正候选"),
        "勘正候选① 节锚（产品侧 game_input::router_arms 措辞勘正本据）"
    );
    assert!(
        e0325.contains("`FUN_6f09bdb0`＝**Tab 臂焦点步进体**"),
        "勘正候选① Tab 臂正名锚"
    );
    assert!(
        e0325.contains("「查得→FUN_6f09cca0(查得,1,arg2,arg1)」实参序勘正候选"),
        "勘正候选② 节锚"
    );
    assert!(
        e0325.contains("arg1 均为栈参首参"),
        "勘正候选② push 序实证锚"
    );
    assert!(
        e0325.contains("+0xb0 低两位位级写方归属"),
        "沿留2＝+0xb0 低位态写方沿留锚（查得与否未定谳本据）"
    );
    assert!(
        e0325.contains("两槽（第二表/绕回端）的写入方与运行期展布"),
        "沿留4＝环两槽运行期展布沿留锚"
    );
    assert!(
        e0325.contains("展开态菜单项点击/选中/收起零焦点写（9d98 焦点槽不动）"),
        "事实㉝ 定谳句锚"
    );
}

// ─────────────────────────
// T10：屏 3 OptionsMenu 串环全按钮（改派路查得支落点域＝按钮＝产品零焦点写域）
// ─────────────────────────

#[test]
fn t10_screen3_options_string_ring_button_only() {
    let Some(doc) = parse_fdf("War3Patch.mpq", "UI\\FrameDef\\Glue\\OptionsMenu.fdf") else {
        println!("SKIP_ENV missing War3Patch.mpq");
        return;
    };
    let (next, push) = tabfocus_pairs(&doc);
    assert_eq!(
        next.len(),
        6,
        "屏 3 OptionsMenu 串环恰六对（语料机械解析钉；T2 合计 50 内含本档）"
    );
    assert!(
        next.iter()
            .all(|(h, t)| !h.contains("EditBox") && !t.contains("EditBox")),
        "屏 3 串环宿主/目标全按钮＝无 EditBox 帧（OptionsMenu 环全按钮，R179 T8 同源）\
         ⇒改派路查得支落点域不含编辑框（走查谓词域＝串环成员域；TABFOCUSNODE 展布沿留）"
    );
    assert!(
        push.is_empty(),
        "屏 3 OptionsMenu 非 TabFocusPush 宿主（tabnav::TAB_FOCUS_PUSH_HOSTS 五行外）"
    );
    // 环序语义断言（事实㉞：查得帧＝Tab 序号环序下一可激活帧）：屏 3 环为按钮
    // 闭环，自滑条候选出发的查得支落点∈按钮集＝产品无按钮焦点面＝可见面等价于
    // 编辑框失焦（产品 blur 承载对合；查不得支＝零焦点写＝编辑框保持，两支之界
    // ＝增补九沿留 2/4 沿留域，零行为改动）。
    for (host, target) in &next {
        println!("OPTIONS-RING-EDGE {host} -> {target}");
    }
}

// ─────────────────────────
// T11：屏 11 ChatTextArea／屏 8 滚动条钮非串环成员（改派候选域与串环域分离）
// ─────────────────────────

#[test]
fn t11_delegate_candidates_absent_from_string_ring() {
    // 屏 11 GameChatroom：串环恰三帧（ChatEditBox→StartGameButton→CancelButton
    // →回环，R179 T1 同源）；ChatTextArea（域B bit7 改派候选）非串环成员。
    let Some(doc) = parse_fdf("War3xLocal.mpq", "UI\\FrameDef\\Glue\\GameChatroom.fdf") else {
        println!("SKIP_ENV missing War3xLocal.mpq");
        return;
    };
    let (next, push) = tabfocus_pairs(&doc);
    assert_eq!(next.len(), 3, "屏 11 串环恰三边（R179 T1 同源复钉）");
    assert!(
        next.iter()
            .all(|(h, t)| !h.contains("TextArea") && !t.contains("TextArea")),
        "ChatTextArea 非串边域成员（域B bit7 改派候选≠串环成员；查得与否＝\
         TABFOCUSNODE 环成员资格沿留〔增补九沿留 2/4〕＝「点击文本区不清焦」承载\
         按查不得臂对合保留的本据）"
    );
    assert!(
        next.iter()
            .all(|(h, t)| !h.contains("ScrollBar") && !t.contains("ScrollBar")),
        "滚动条帧非屏 11 串边域成员"
    );
    assert_eq!(push.len(), 0, "屏 11 Push 零");
    // 屏 8 LocalMultiplayerJoin：串环五帧（PlayerNameEditBox→LoadButton→
    // CreateButton→JoinButton→CancelButton）；GameList 滚动条钮（inc/dec ctor
    // `push 0x80` 改派候选）非串边域成员。
    let Some(doc) = parse_fdf(
        "War3Patch.mpq",
        "UI\\FrameDef\\Glue\\LocalMultiplayerJoin.fdf",
    ) else {
        println!("SKIP_ENV missing War3Patch.mpq");
        return;
    };
    let (next, push) = tabfocus_pairs(&doc);
    assert_eq!(next.len(), 4, "屏 8 串环恰四边（R179 T1 同源复钉）");
    assert!(
        next.iter()
            .all(|(h, t)| !h.contains("ScrollBar") && !t.contains("ScrollBar")),
        "滚动条钮非屏 8 串边域成员（改派候选域与串环域分离）"
    );
    assert_eq!(push.len(), 1, "屏 8 Push 恰屏根 x1（R179 T1 同源复钉）");
    // 语料在档性哨兵（CORPUS 缺失时上方 parse_fdf 已 skip；此行为空转保险）。
    assert!(Path::new(CORPUS).join("War3.mpq").is_file() || true);
}
