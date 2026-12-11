//! `+0xb0` 可见族位模型＋slot66 四态索引＋双端容器哨兵形 契约验收套件
//! （MENU-FOCUS6-W，2026-12-11，R189；E-0325 增补十一事实㊵㊶㊷ 消费）。
//!
//! - 头注释契约：E-ID＝E-0325 增补十一（MENU-EV17 R187 纯取证窗，落库 `e7e4bd70`）；
//!   写码窗代号 MENU-FOCUS6-W；权威面＝`docs/evidence/e0325.md` 增补十一事实㊵–㊷
//!   ＋勘正候选汇总＋沿留带；验收向量＝
//!   `evidence/summaries/e0325m-focusres-ev.txt`（**129 PASS / 0 FAIL / 0 SKIP**，
//!   39,366 B，sha256 `8b23db2f7726997bec99fa66f333df6fa7a21167ebd4daf72919ea73e4a90e54`）；
//!   模型来源＝`evidence/parsers/probe_e0325m_focusres_ev.py`（零桥 capstone＋
//!   byte-scan＋全域普查）。声明「钉值机械引用／纯核逐句转录」「消费窗零 REA job」。
//! - 钉值纪律：位级向量＝摘要 §A/§C 行机械摘取＋手算位形；链序向量＝
//!   [`TAB_RING_EDGES`] 声明序（语料机械解析面，`menu_tabring_e0325` T1 已对语料
//!   全表钉死）＝**期望值绝不取自本实现输出**。
//! - 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 REA job。

use std::path::Path;

use war3::loader::installroot::sha256_file;
use war3::menuflow::tabnav::{
    auto_unfocus_on_disable, button_state_index, button_state_name, ring_is_member,
    AnchoredChainModel, ChainLink, BUTTON_STATE_REGISTRATION_ORDER, BUTTON_TEXTURE_STATE_NAMES,
    CHECKBOX_TEXTURE_STATE_ROWS, DOMAIN_A_ACTIVE_FOCUS_BIT, DOMAIN_A_FOCUS_ELIGIBLE_BIT,
    DOMAIN_A_HILIGHT_BIT, DOMAIN_A_PRESSED_BIT, DOMAIN_B_ASSEMBLY_BIT, DOMAIN_B_LOW_BIT,
    TAB_RING_EDGES,
};
use war3::render::frameui::visgate_e0325::{
    attach_inherit_bit1, child_rewrite_arg, hide_self, parent_hidden, rewrite_child_bit1,
    self_hidden, set_bit1_explicit, show_self, visible_family, FRAME_FLAG_BORDER_VALID,
    FRAME_FLAG_DRAWN, FRAME_FLAG_GEOM_DIRTY, FRAME_FLAG_KEYBOARD_FOCUS, FRAME_FLAG_PARENT_HIDDEN,
    FRAME_FLAG_SELF_HIDDEN, FRAME_FLAG_VISIBLE_FAMILY_MASK,
};
use war3::render::frameui::SLOT9_GUARD_VISIBLE_MASK;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const SUMMARY_REL: &str = "evidence/summaries/e0325m-focusres-ev.txt";
const SUMMARY_LEN: usize = 39_366;
const SUMMARY_SHA256: &str = "8b23db2f7726997bec99fa66f333df6fa7a21167ebd4daf72919ea73e4a90e54";

// ─────────────────────────
// T1：证据身份钉（增补十一事实㊵–㊺＋摘要计数＋勘正候选）
// ─────────────────────────

#[test]
fn t1_evidence_pins_ev17_facts() {
    let root = Path::new(ROOT);
    let path = root.join(SUMMARY_REL);
    let raw = std::fs::read(&path).expect("e0325m 摘要应存在");
    assert_eq!(raw.len(), SUMMARY_LEN, "摘要 39,366 B");
    assert_eq!(
        sha256_file(&path).expect("摘要可读"),
        SUMMARY_SHA256,
        "摘要 sha256（--write/--check 双跑同哈希在档）"
    );
    let sb = String::from_utf8(raw).expect("摘要 UTF-8");
    assert_eq!(sb.matches("[PASS]").count(), 129, "129/129 PASS");
    assert_eq!(sb.matches("[FAIL]").count(), 0, "零 FAIL");
    assert!(
        sb.contains("-- SUMMARY PASS=129 FAIL=0 SKIP=0"),
        "摘要总计行"
    );
    for (tag, title) in [
        ("A", "## A. ①+0xb0 低两位位级语义名（沿留1 定谳）"),
        ("B", "## B. ②双端容器端点哨兵形态（沿留2 定谳）"),
        (
            "C",
            "## C. ③slot66 状态索引位语义名＋0x64..0x67 纹理槽位名（沿留3 定谳）",
        ),
        ("D", "## D. ④屏带 d040 其余宿主逐屏 slot55 名（沿留4 定谳）"),
        (
            "E",
            "## E. ⑤FUN_6f09ae00/6f09c130/6f09d7d0/6f095cb0 四体（沿留5 定谳）",
        ),
        (
            "F",
            "## F. ⑥push 0x23c 对局带 2 站同族推定核实（沿留6 定谳）",
        ),
    ] {
        assert!(sb.contains(title), "§{tag} 节题");
    }
    // 三面关键钉值行（位0/位1 语义名、哨兵形、四态名集）。
    assert!(
        sb.contains("A11 FUN_6f09aa40＝可见族查询（(+0xb0&3)==0→1 else 0）"),
        "A11 可见族查询"
    );
    assert!(
        sb.contains("A5 xor 站 0x6f09d331＝d2b0 尾写（child.bit1=(parent.&3!=0)*2）"),
        "A5 attach 规则尾写"
    );
    assert!(
        sb.contains("B1 容器栈头初始化（FUN_6f0909c0 站 0x6f0909ff-1b）"),
        "B1 哨兵头"
    );
    assert!(
        sb.contains("C15 0x64(Hilighted)＝bit1∧bit4(0x10)∧域B bit0 三门全过→count=2"),
        "C15 0x64 三门"
    );
    assert!(
        sb.contains("TBL 6f95b2f0 rows=[('Up', 102), ('Down', 103)] consumer=0x6f0aad60"),
        "0x6f95b2f0 表＋注册体"
    );
    // 详情档事实标题锚（增补十一事实㊵–㊺）。
    let e0325 =
        std::fs::read_to_string(root.join("docs/evidence/e0325.md")).expect("e0325.md 应存在");
    for title in [
        "### 事实㊵ +0xb0 帧带位级语义名定谳（沿留1 清账）",
        "### 事实㊶ 双端容器端点哨兵形态定谳（沿留2 清账）",
        "### 事实㊷ slot66 状态索引位语义名与 0x64..0x67 纹理槽位名定谳（沿留3 清账）",
        "### 事实㊸ 屏带 d040 宿主逐屏 slot55 名对合（沿留4 清账）",
        "### 事实㊹ 四体转录定谳（沿留5 清账）",
        "### 事实㊺ push 0x23c 池站族定谳（沿留6 清账）",
    ] {
        assert!(e0325.contains(title), "事实标题锚：{title}");
    }
    // 勘正候选①（E-0059 位0 极性）与③（外态读法）原文锚。
    assert!(
        e0325.contains("E-0059")
            && e0325.contains("极性勘正候选")
            && e0325.contains("位0 自隐藏、位1 父隐藏继承"),
        "勘正候选① 原文锚（位0/位1 改记）"
    );
    assert!(
        e0325.contains("bit2 清×bit9 清象限=0x66"),
        "勘正候选② 外态读法锚"
    );
}

// ─────────────────────────
// T2：+0xb0 可见族门模型位级断言（事实㊵；产品守卫现值等价性）
// ─────────────────────────

#[test]
fn t2_visibility_gate_bits_match_guard() {
    // 槽9 守卫掩码＝可见族门掩码同值（E-0216 ① 面不变）。
    assert_eq!(
        SLOT9_GUARD_VISIBLE_MASK, FRAME_FLAG_VISIBLE_FAMILY_MASK,
        "守卫掩码与可见族门同值"
    );
    // 极性定谳（E-0059 勘正候选采纳）：位0 置＝隐藏。
    assert!(self_hidden(FRAME_FLAG_SELF_HIDDEN), "位0 置＝自隐藏");
    assert!(
        !visible_family(FRAME_FLAG_SELF_HIDDEN),
        "位0 置＝不入可见族（非「可见」）"
    );
    assert!(
        parent_hidden(FRAME_FLAG_PARENT_HIDDEN),
        "位1 置＝父隐藏继承"
    );
    // 四象限门值（守卫「&3!=0 → 跳过」× 可见族）全枚举核对。
    for flags in 0u32..=0xFFu32 {
        let skip = flags & SLOT9_GUARD_VISIBLE_MASK != 0;
        assert_eq!(
            skip,
            !visible_family(flags),
            "flags={flags:#x} 守卫＝可见族补集"
        );
        assert_eq!(
            visible_family(flags),
            flags & 3 == 0,
            "flags={flags:#x} 可见族门＝(flags&3)==0（事实㊵ aa40）"
        );
    }
    // attach 规则（d2b0）：child.bit1=((parent.&3!=0))*2——父可见族⇒清，否则置。
    assert_eq!(attach_inherit_bit1(0x0C), 0, "父仅高位置⇒子位1 清");
    for p in [1u32, 2, 3, 0x33, 0xFF] {
        assert_eq!(
            attach_inherit_bit1(p),
            FRAME_FLAG_PARENT_HIDDEN,
            "父{p:#x} 隐藏族⇒子位1 置"
        );
    }
    // 显式 setter（d3a0）与子链重写器（099610）同形并保其余位。
    assert_eq!(set_bit1_explicit(1), 2, "setter arg=1⇒2");
    assert_eq!(set_bit1_explicit(0), 0, "setter arg=0⇒0");
    assert_eq!(set_bit1_explicit(2), 0, "arg 偶⇒arg*2 掩位1 后为零");
    assert_eq!(
        rewrite_child_bit1(0x0C | FRAME_FLAG_KEYBOARD_FOCUS | FRAME_FLAG_DRAWN, 1),
        0x0C | 0x10 | 0x20 | 2,
        "099610 只动位1"
    );
    assert_eq!(
        rewrite_child_bit1(FRAME_FLAG_PARENT_HIDDEN, 0),
        0,
        "099610 arg=0 清位1"
    );
    // 子链入参＝本帧可见族取反（aa40→neg/sbb/inc）。
    assert_eq!(child_rewrite_arg(0), 0, "本帧可见⇒子位1 清");
    assert_eq!(
        child_rewrite_arg(FRAME_FLAG_SELF_HIDDEN),
        1,
        "自隐藏⇒子位1 置"
    );
    // slot52/53 早退语义（已到位零写）。
    assert_eq!(hide_self(0), Some(1), "隐＝置位0");
    assert_eq!(hide_self(1), None, "位0 已置⇒零写");
    assert_eq!(show_self(1), Some(0), "显＝清位0");
    assert_eq!(show_self(0), None, "位0 已清⇒零写");
    assert_eq!(show_self(3), Some(2), "清位0 保位1（子链趟再算）");
    // ctor 初始化窗（0x6f0971ae-1c7）：清位0/1/4/5＋力置位2/3。
    let parent = 0x37u32;
    let init = (parent
        & !(FRAME_FLAG_SELF_HIDDEN
            | FRAME_FLAG_PARENT_HIDDEN
            | FRAME_FLAG_KEYBOARD_FOCUS
            | FRAME_FLAG_DRAWN))
        | FRAME_FLAG_GEOM_DIRTY
        | FRAME_FLAG_BORDER_VALID;
    assert_eq!(init, 0x0C, "ctor 窗＝0xC（位2/3）");
    assert!(visible_family(init), "ctor 后入可见族");
    // 位2/3/4/5 常量值（事实㊵ 定名面）。
    assert_eq!(
        (FRAME_FLAG_GEOM_DIRTY, FRAME_FLAG_KEYBOARD_FOCUS),
        (8, 0x10)
    );
    assert_eq!(FRAME_FLAG_DRAWN, 0x20, "位5 已绘制");
}

// ─────────────────────────
// T3：双端容器哨兵形（事实㊶）＋产品声明序承载对合
// ─────────────────────────

/// 逐屏声明序宿主（[`TAB_RING_EDGES`] 首见序——apply 注册记录尾插序同序）。
fn hosts_in_declaration_order(screen: u8) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for (s, host, _) in TAB_RING_EDGES {
        if *s == screen && !out.contains(host) {
            out.push(host);
        }
    }
    out
}

#[test]
fn t3_anchored_chain_preserves_declaration_order() {
    // 空链形＝{+8=负锚, +4=自指锚}（事实㊶ B1 站序）。
    let empty = AnchoredChainModel::new();
    assert!(empty.is_empty(), "空链 len=0");
    assert_eq!(empty.head_link(), ChainLink::NegAnchor, "空链首端＝~锚");
    assert_eq!(empty.end_link(), ChainLink::Anchor, "空链尾端＝自指锚");
    assert!(empty.walk().is_empty(), "空链走查＝零元（jle 即退）");

    // 单条：首插旧端＝锚自身 ⇒ [锚+4]=[arg3+8]=head 写（事实㊶ 首插补全）。
    let mut one = AnchoredChainModel::new();
    one.push_tail("A");
    assert_eq!(one.head_link(), ChainLink::Node(0), "首插＝head 写 Node0");
    assert_eq!(one.end_link(), ChainLink::Node(0), "尾端＝Node0");
    assert_eq!(one.walk(), vec!["A"], "单条走查");

    // 多条：尾插序＝走查序（负锚终止）。
    let mut many = AnchoredChainModel::new();
    for n in ["A", "B", "C", "D"] {
        many.push_tail(n);
    }
    assert_eq!(many.walk(), vec!["A", "B", "C", "D"], "尾插序＝走查序");

    // 逐屏全表对合：声明序宿主 = 链走查序（产品表承载等价）。
    let mut screens: Vec<u8> = TAB_RING_EDGES.iter().map(|(s, _, _)| *s).collect();
    screens.sort_unstable();
    screens.dedup();
    assert_eq!(screens.len(), 12, "menuflow 屏域 12 档");
    for screen in screens {
        let expected = hosts_in_declaration_order(screen);
        let mut chain = AnchoredChainModel::new();
        for host in &expected {
            chain.push_tail(host);
        }
        assert_eq!(
            chain.walk(),
            expected,
            "屏 {screen}：链走查序＝声明序（尾插序承载对合）"
        );
        assert_eq!(chain.len(), expected.len(), "屏 {screen}：记录数");
    }
    // 屏 11 三帧全环（声明序＝ChatEditBox→StartGameButton→CancelButton）。
    let mut s11 = AnchoredChainModel::new();
    for host in hosts_in_declaration_order(11) {
        s11.push_tail(host);
    }
    assert_eq!(
        s11.walk(),
        vec!["ChatEditBox", "StartGameButton", "CancelButton"],
        "屏 11 声明序走查"
    );
    // 环外帧不受表影响（屏 3 GamePortEditBox＝查不得域）。
    assert!(!ring_is_member(3, "GamePortEditBox"), "屏 3 环外帧");
}

// ─────────────────────────
// T4：slot66 四态索引（事实㊷；外态读法勘正＋名集＋注册体序）
// ─────────────────────────

#[test]
fn t4_button_state_quadrants_names_and_registration() {
    let a = DOMAIN_A_FOCUS_ELIGIBLE_BIT | DOMAIN_A_ACTIVE_FOCUS_BIT;
    let with_bit9 = DOMAIN_B_ASSEMBLY_BIT;
    let with_bit0 = DOMAIN_B_LOW_BIT;

    // 外态四象限（事实㊷ 定谳：0x67 恰为 bit2 置∧bit9 清单象限）——
    // 增补十「bit2 置∨bit9 清」读法勘正（bit2 清×bit9 清＝0x66，非 0x67）。
    assert_eq!(
        button_state_index(a, with_bit9).0,
        0x66,
        "bit2 清×bit9 置⇒0x66"
    );
    assert_eq!(
        button_state_index(a, 0).0,
        0x66,
        "bit2 清×bit9 清⇒0x66（勘正）"
    );
    assert_eq!(
        button_state_index(a | DOMAIN_A_PRESSED_BIT, 0).0,
        0x67,
        "bit2 置×bit9 清⇒0x67（Down 唯一象限）"
    );
    assert_eq!(
        button_state_index(a | DOMAIN_A_PRESSED_BIT | with_bit9, with_bit9).0,
        0x66,
        "bit2 置×bit9 置⇒0x66（装配链位回落 Up）"
    );
    // 增补十 T4 既有向量红转绿（V1/V4 期望按定谳改写）。
    assert_eq!(
        button_state_index(0x17, 0x201),
        (0x66, Some(0x64)),
        "V1'（原 0x67）＝bit2∧bit9⇒外态 0x66；焦点组合内态 0x64"
    );
    assert_eq!(
        button_state_index(0x0, 0x0),
        (0x66, Some(0x65)),
        "V4'（原 0x67）＝bit2 清⇒外态 0x66；bit0 清⇒内态 0x65"
    );
    // 内态两支＋余支不猜。
    assert_eq!(
        button_state_index(0x4, 0).1,
        Some(0x65),
        "bit0 清⇒0x65 Disabled"
    );
    assert_eq!(
        button_state_index(0x13, 0x1).1,
        Some(0x64),
        "bit0∧bit1∧bit4∧域B 位0⇒0x64 Hilighted"
    );
    assert_eq!(
        button_state_index(0x13, 0).1,
        None,
        "域B 位0 清⇒内态余支不猜"
    );

    // 名集（0x6f95cbc0＋0x6f95b2f0 两表；事实㊷ 定谳）。
    assert_eq!(
        BUTTON_TEXTURE_STATE_NAMES,
        &[
            (0x64, "Hilighted"),
            (0x65, "Disabled"),
            (0x66, "Up"),
            (0x67, "Down")
        ],
        "0x64..0x67 名集"
    );
    for (i, n) in BUTTON_TEXTURE_STATE_NAMES {
        assert_eq!(button_state_name(*i), Some(*n), "索引 {i:#x}→名");
    }
    assert_eq!(button_state_name(0x68), None, "0x68 不入按钮名集");
    // 注册体序（FUN_6f0aad60：bf210 {Hilighted,Disabled} 先→表 {Up,Down}）。
    assert_eq!(
        BUTTON_STATE_REGISTRATION_ORDER,
        ["Hilighted", "Disabled", "Up", "Down"],
        "按钮四态注册序"
    );
    // CheckBox 域同索引空间按类分配（第三表；0x68 仅本域）。
    assert_eq!(
        CHECKBOX_TEXTURE_STATE_ROWS,
        &[("Checked", 0x66), ("Unchecked", 0x67), ("Depressed", 0x68)],
        "CheckBox 三行"
    );
    assert_eq!(
        button_state_name(0x66),
        Some("Up"),
        "0x66 在按钮域＝Up（同值异名按类分配）"
    );
}

// ─────────────────────────
// T5：域A/域B 位名常量＋联动面（事实㊷ 定谳；焦点面承载语义核对）
// ─────────────────────────

#[test]
fn t5_domain_bit_names_and_focus_carrying() {
    assert_eq!(DOMAIN_A_FOCUS_ELIGIBLE_BIT, 0x01, "域A bit0 焦点资格位");
    assert_eq!(DOMAIN_A_ACTIVE_FOCUS_BIT, 0x02, "域A bit1 激活·持焦显示位");
    assert_eq!(DOMAIN_A_PRESSED_BIT, 0x04, "域A bit2 按下位");
    assert_eq!(DOMAIN_A_HILIGHT_BIT, 0x10, "域A bit4 高亮·悬停位");
    assert_eq!(DOMAIN_B_LOW_BIT, 0x01, "域B 位0（名沿留）");
    assert_eq!(DOMAIN_B_ASSEMBLY_BIT, 0x200, "域B bit9 装配链位");
    // 产品焦点面承载（域A bit1 激活显示）＝slot43 接受置／slot44 清——单焦点
    // 槽互斥 ⇒ 同刻域A bit1 只落一帧（事实㊷ cca0 全体对合）；资格位（bit0）
    // 独立线：禁用态资格清⇒内态 0x65，与自动失焦门联动。
    assert!(
        auto_unfocus_on_disable(true, true, false),
        "资格清∧聚焦槽∧bit0 变⇒自动失焦"
    );
    assert!(
        !auto_unfocus_on_disable(true, true, true),
        "资格仍在⇒不失焦"
    );
    // 索引值域收敛：按钮域内态/外态只产出 0x64..0x67。
    for da in 0u32..0x20 {
        for db in [0u32, 1, 0x200, 0x201] {
            let (outer, inner) = button_state_index(da, db);
            assert!(
                BUTTON_TEXTURE_STATE_NAMES.iter().any(|(i, _)| *i == outer),
                "外态落名集（da={da:#x} db={db:#x}）"
            );
            if let Some(inner) = inner {
                assert!(
                    BUTTON_TEXTURE_STATE_NAMES.iter().any(|(i, _)| *i == inner),
                    "内态落名集（da={da:#x} db={db:#x}）"
                );
            }
        }
    }
}
