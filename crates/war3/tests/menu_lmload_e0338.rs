//! 读档局装载链登记面＋屏 11 `StartGame` 交接门 契约验收套件
//! （LMLOAD-W，2026-12-11，R190；E-0338 增补 LMLOAD-EV 消费）。
//!
//! - 头注释契约：E-ID＝E-0338 增补 LMLOAD-EV（LMLOAD-EV 纯取证窗，菜单台账 R188，
//!   落库 `800964c2`）；写码窗代号 LMLOAD-W；权威面＝`docs/evidence/e0338.md`
//!   「增补（LMLOAD-EV 2026-12-11 …）」①–③＋未决项；验收向量＝
//!   `evidence/summaries/e0338ev4-lmload-ev.txt`（**110/110 PASS**，7,862 B，
//!   sha256 `226a1d8e…5658c`）；模型来源＝`evidence/parsers/probe_e0338ev4_lmload_ev.py`
//!   （零桥 capstone 脚手架）。声明「钉值机械引用」「消费窗零 REA job」。
//! - 钉值纪律：全部期望值＝摘要 S1–S8 行机械摘取（地址/常量/序），**绝不取自本实现
//!   输出**；产品常量与本表逐值对合，摘要行同时复读＝三方交叉核。
//! - 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 REA job。

use std::path::Path;

use war3::loader::installroot::sha256_file;
use war3::menuflow::lan::LanChatroomState;
use war3::menuflow::lmload_e0338::{
    start_handoff_allowed, start_handoff_source, LanHostEntryForm, StartGameGateStep,
    CONTINUATION_ARMS, CONTINUATION_CSAVEGAME_CTOR, CONTINUATION_ONLINE_SETUP_REGISTER,
    CONTINUATION_SESSION_ASSEMBLY, CONTINUATION_SKELETON_INSNS, CONTINUATION_TAIL,
    CONTINUATION_UNREGISTER, LAN_HOST_ENTRY_FORMS, LM_LOAD_DELAYED_SWITCH,
    LM_LOAD_DELAYED_SWITCH_ARG, LM_LOAD_DIRECT_CALL_SITE, LM_LOAD_ENTRY, LM_LOAD_ENTRY_CALLER,
    LM_LOAD_FAIL_VT_SLOT, LM_LOAD_FLAGS_LITERAL, LM_LOAD_MODE_ARG, LM_LOAD_NOTIFY_REGISTER,
    LM_LOAD_PLAYER_NAME_PREF, LM_LOAD_PRESENCE_FIELD, LM_LOAD_PRESENCE_GATES,
    LM_LOAD_RETURN_SCREEN_VALUE, LM_LOAD_RETURN_SCREEN_WRITER, LM_LOAD_RETURN_SCREEN_WRITE_SITE,
    LM_LOAD_SAVE_PREP, LM_LOAD_SELECTED_NAME_GETTER, LM_LOAD_SESSION_EXIT, LM_LOAD_SESSION_FIELDS,
    LM_LOAD_SESSION_OBJECT_FIELD, LM_LOAD_TAIL, LOAD_REQUEST_FILL_CALLEES,
    LOAD_REQUEST_FILL_FORK_INDEX, LOAD_REQUEST_FILL_INSNS, LOAD_REQUEST_FILL_NOTIFY_KEY,
    LOAD_REQUEST_FILL_RET_BYTES, LOAD_REQUEST_FILL_RET_OFFSETS, LOAD_REQUEST_FILL_SESSION_TAG,
    LOAD_REQUEST_FILL_SITES, LOAD_REQUEST_FILL_STRIDE, PRODUCT_UNWIRED_FILL_VAS,
    PRODUCT_WIRED_FILL_VA, SAVED_GAME_FLAGS_LITERAL, START_GAME_ARM, START_GAME_GATE_FIELD_GETTER,
    START_GAME_GATE_ORDER, START_GAME_HIDE_PANEL_VT_SLOT, START_GAME_ILLEGAL_POPUP_ARGS,
    START_GAME_LATCH_FIELD, START_GAME_LATCH_NOTIFY, START_GAME_NET_SLOT_GATE,
    START_GAME_NONE_MAGIC, START_GAME_POPUP, START_GAME_PROVIDER_FORWARD, START_GAME_RECORD_STRIDE,
    START_GAME_REFEREE_TEAM, START_GAME_ROSTER_GETTER, START_GAME_ROSTER_OCCUPIED,
    START_GAME_ROSTER_OCCUPIED_INDEX, START_GAME_ROSTER_STRIDE, START_GAME_ROSTER_TEAM_INDEX,
    START_GAME_SLOT_GATE_FIELDS, START_GAME_STRING_FETCH, START_GAME_TAIL,
    START_GAME_TEAMSETUP_CLEAR, START_GAME_TEAMSETUP_FIELDS, START_GAME_TEAMSETUP_GETTER,
    START_HANDOFF_RETURN_SCREENS,
};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const SUMMARY_REL: &str = "evidence/summaries/e0338ev4-lmload-ev.txt";
const SUMMARY_LEN: usize = 7_862;
const SUMMARY_SHA256: &str = "226a1d8e6923db3d11c1760c1505ce0a57cb3981dc9244749e5e0498b935658c";
const DOC_REL: &str = "docs/evidence/e0338.md";

fn summary() -> String {
    let path = Path::new(ROOT).join(SUMMARY_REL);
    let raw = std::fs::read(&path).expect("e0338ev4 摘要应存在");
    String::from_utf8(raw).expect("摘要 UTF-8")
}

fn assert_line(sb: &str, needle: &str) {
    assert!(sb.lines().any(|l| l == needle), "摘要应有整行：{needle}");
}

// ─────────────────────────
// T1：证据身份钉（摘要计数/哈希＋S1–S8 节题＋关键钉值行）
// ─────────────────────────

#[test]
fn t1_evidence_identity_and_section_headers() {
    let path = Path::new(ROOT).join(SUMMARY_REL);
    let raw = std::fs::read(&path).expect("e0338ev4 摘要应存在");
    assert_eq!(raw.len(), SUMMARY_LEN, "摘要 7,862 B");
    assert_eq!(
        sha256_file(&path).expect("摘要可读"),
        SUMMARY_SHA256,
        "摘要 sha256（--write/--check 双跑同哈希在档）"
    );
    let sb = String::from_utf8(raw).expect("摘要 UTF-8");
    assert_eq!(sb.matches("[PASS]").count(), 110, "110 PASS");
    assert_eq!(sb.matches("[FAIL]").count(), 0, "零 FAIL");
    assert_line(&sb, "断言 110/110 PASS");
    assert!(
        sb.starts_with("========================================================================"),
        "摘要横幅"
    );
    for title in [
        "── S1 FUN_6f2d8880 族四址克隆（0xF0 步进；唯一分叉＝尾通知送达码）──",
        "── S2 续臂孪生对（LS case3 / VR case4 / Skirmish 0xd）──",
        "── S3 LAN 读档局入口＝LMLoad case0 FUN_6f2cd2e0（直调 FUN_6f283320 flags=0x200）──",
        "── S4 LMLoad case3 FUN_6f2d4120＝DAT_6fb69028=0xa 来源 ──",
        "── S5 会话装载执行体 FUN_6f282fc0：存档局支/常规图支分叉 ──",
        "── S6 GameChatroom StartGame 臂 FUN_6f2dc570（零填充零会话生成）──",
        "── S7 小体五件＋退房第一跳＋网络槽门＋存档名安装 ──",
        "── S8 callers 全表（raw e0338e 九组）──",
    ] {
        assert_line(&sb, title);
    }
    // 关键定谳行（三面：四址族唯一分叉／LAN 直调形／StartGame 零填充）。
    assert_line(
        &sb,
        "[PASS] S1.FUN_6f2d8970.fork-imm  @0x6f2d8a2a mov edx,13 期望 13(Skirmish Play(case11))",
    );
    assert_line(
        &sb,
        "[PASS] S3.flags-0x200-literal  FUN_6f283320 call@0x6f2cd3df 实参块含 push 0x200",
    );
    assert_line(&sb, "[PASS] S6.no-f283320  本臂零会话装配零填充族调用");
    assert_line(&sb, "[PASS] S6.no-eda0-e610  本臂零通知零会话生成");
    // 详情档增补节题（权威面存在）。
    let doc = std::fs::read_to_string(Path::new(ROOT).join(DOC_REL)).expect("e0338.md 可读");
    assert!(
        doc.contains("## 增补（LMLOAD-EV 2026-12-11 读档局装载链纯取证窗"),
        "详情档增补节题"
    );
}

// ─────────────────────────
// T2：S1 四址填充克隆族（0xF0 步进／体形／尾序／唯一分叉）
// ─────────────────────────

#[test]
fn t2_fill_family_four_sites_and_tail_shape() {
    let sb = summary();
    assert_eq!(LOAD_REQUEST_FILL_STRIDE, 0xF0, "入口步进");
    assert_eq!(LOAD_REQUEST_FILL_INSNS, 81, "每体 81 条");
    assert_eq!(LOAD_REQUEST_FILL_RET_OFFSETS, [20, 29, 80], "ret 下标");
    assert_eq!(LOAD_REQUEST_FILL_RET_BYTES, 0x24, "ret 0x24");
    assert_eq!(LOAD_REQUEST_FILL_CALLEES, 8, "跨体共享被调 n=8");
    assert_eq!(LOAD_REQUEST_FILL_FORK_INDEX, 69, "归一唯一分叉下标");
    assert_eq!(
        LOAD_REQUEST_FILL_NOTIFY_KEY, 0x40090064,
        "尾通知键＝屏 slot3 通道"
    );
    assert_eq!(LOAD_REQUEST_FILL_SESSION_TAG, 0x4c4f4f50, "'LOOP' 会话 tag");

    let expect: [(u32, u32, u32, &str); 4] = [
        (0x6f2d8790, 0x6f2d884a, 3, "LoadSaved 屏 14 case0"),
        (
            0x6f2d8880,
            0x6f2d893a,
            0x14,
            "MainMenu case5 Credits／case6 测试图",
        ),
        (0x6f2d8970, 0x6f2d8a2a, 0x0d, "Skirmish Play case11"),
        (0x6f2d8a60, 0x6f2d8b1a, 4, "ViewReplay 屏 13 case0"),
    ];
    assert_eq!(LOAD_REQUEST_FILL_SITES.len(), 4, "恰四址");
    for (site, (va, fork, code, owner)) in LOAD_REQUEST_FILL_SITES.iter().zip(expect) {
        assert_eq!(site.va, va, "体入口 {owner}");
        assert_eq!(site.fork_site, fork, "尾通知站 {owner}");
        assert_eq!(site.delivery_code, code, "送达码 {owner}");
        assert_eq!(site.owner, owner, "属主 {owner}");
    }
    // 步进序自洽：相邻差 0xF0（S1.stride 行同值）。
    for w in LOAD_REQUEST_FILL_SITES.windows(2) {
        assert_eq!(w[1].va - w[0].va, 0xF0, "0xF0 步进");
    }
    assert_line(
        &sb,
        "[PASS] S1.stride-0xF0  0x6f2d8790 -> 0x6f2d8880 -> 0x6f2d8970 -> 0x6f2d8a60",
    );
    // 四体 insn-count 行（81 条／ret 下标 [20, 29, 80]）。
    for va in [
        "FUN_6f2d8790",
        "FUN_6f2d8880",
        "FUN_6f2d8970",
        "FUN_6f2d8a60",
    ] {
        assert_line(
            &sb,
            &format!("[PASS] S1.{va}.insn-count  81 条 ret@[20, 29, 80]"),
        );
        assert_line(
            &sb,
            &format!("[PASS] S1.{va}.tail  eda0×1 e610×1 xor=True ret24=True"),
        );
    }
    assert_line(&sb, "[PASS] S1.callee-sets-equal  n=8");
    // 产品对合：唯一接线＝Skirmish Play 形（0x6f2d8970），三姊妹形未接线。
    assert_eq!(PRODUCT_WIRED_FILL_VA, 0x6f2d8970, "产品已接线填充体");
    assert_eq!(
        PRODUCT_UNWIRED_FILL_VAS,
        [0x6f2d8790, 0x6f2d8880, 0x6f2d8a60],
        "未接线姊妹形（屏 14／主菜单／屏 13）"
    );
    for va in PRODUCT_UNWIRED_FILL_VAS {
        assert!(
            LOAD_REQUEST_FILL_SITES.iter().any(|s| s.va == va),
            "{va:#x} 属四址族"
        );
    }
}

// ─────────────────────────
// T3：S2 续臂三体（骨架全等＋四站 edx 常量差＋存档支 0x200）
// ─────────────────────────

#[test]
fn t3_continuation_arms_skeleton_and_mode_consts() {
    let sb = summary();
    assert_eq!(CONTINUATION_SKELETON_INSNS, 202, "三体骨架 202 条");
    let expect: [(u32, u32, &str); 3] = [
        (0x6f2cb820, 4, "LoadSaved case3"),
        (0x6f2cc180, 5, "ViewReplay case4"),
        (0x6f2cc4b0, 0x0e, "Skirmish case0xd"),
    ];
    assert_eq!(CONTINUATION_ARMS.len(), 3);
    for (arm, (va, mode, owner)) in CONTINUATION_ARMS.iter().zip(expect) {
        assert_eq!(arm.va, va, "臂体 {owner}");
        assert_eq!(arm.mode_edx, mode, "edx 常量 {owner}");
        assert_eq!(arm.owner, owner);
    }
    // 三臂常量互异（S2：唯一差＝edx 立即数）。
    let mut modes: Vec<u32> = CONTINUATION_ARMS.iter().map(|a| a.mode_edx).collect();
    modes.sort_unstable();
    modes.dedup();
    assert_eq!(modes, vec![4, 5, 0x0e], "edx 常量 4/5/0xe");
    assert_eq!(SAVED_GAME_FLAGS_LITERAL, 0x200, "存档支 flags");
    assert_eq!(CONTINUATION_CSAVEGAME_CTOR, 0x6f1bb0f0, "CSaveGame 构造");
    assert_eq!(
        CONTINUATION_ONLINE_SETUP_REGISTER, 0x6f22fb40,
        "联机 GameSetup 注册"
    );
    assert_eq!(CONTINUATION_SESSION_ASSEMBLY, 0x6f283320, "会话装配面");
    assert_eq!(CONTINUATION_UNREGISTER, 0x6f30fa20, "注销原语");
    assert_eq!(CONTINUATION_TAIL, 0x6f1bd940, "臂尾收尾");
    assert_line(&sb, "[PASS] S2.twin-LS-vs-Skirmish-skeleton  202 vs 202 条");
    assert_line(
        &sb,
        "[PASS] S2.arm-edx-const-4station  LS 站常量×4=['edx, 4', 'edx, 4', 'edx, 4', 'edx, 4']（VR=5 Skirmish=0xe＝FUN_6f283320 edx 实参）",
    );
    assert_line(
        &sb,
        "[PASS] S2.arm-call-CSaveGame 构造  CSaveGame 构造=0x6f1bb0f0 in 12 calls",
    );
    assert_line(
        &sb,
        "[PASS] S2.arm-call-联机 GameSetup 注册  联机 GameSetup 注册=0x6f22fb40 in 12 calls",
    );
}

// ─────────────────────────
// T4：S3 LAN 读档局入口直调形＋S4 return_screen=10 来源
// ─────────────────────────

#[test]
fn t4_lan_load_entry_direct_call_form() {
    let sb = summary();
    assert_eq!(LM_LOAD_ENTRY, 0x6f2cd2e0, "屏 10 case0 入口");
    assert_eq!(LM_LOAD_ENTRY_CALLER, 0x6f2d22f0, "唯一 caller");
    assert_eq!(LM_LOAD_DIRECT_CALL_SITE, 0x6f2cd3df, "直调 call 站");
    assert_eq!(LM_LOAD_FLAGS_LITERAL, 0x200, "flags 字面");
    assert_eq!(LM_LOAD_MODE_ARG, 0x0c, "第三实参");
    assert_eq!(LM_LOAD_SESSION_OBJECT_FIELD, 0x168, "存档会话对象字段");
    assert_eq!(LM_LOAD_PRESENCE_FIELD, 0x400, "在场门字段");
    assert_eq!(
        LM_LOAD_PRESENCE_GATES,
        [0x6f2cd38a, 0x6f2cd3a3],
        "在场门两站"
    );
    assert_eq!(
        LM_LOAD_SESSION_FIELDS,
        [0x3e4, 0x379, 0x37c, 0x404],
        "直调实参取自会话对象"
    );
    assert_eq!(LM_LOAD_FAIL_VT_SLOT, 0x12c, "败支槽 75");
    assert_eq!(LM_LOAD_SELECTED_NAME_GETTER, 0x6f29bf10, "选中名 getter");
    assert_eq!(
        LM_LOAD_SAVE_PREP, 0x6f2c5980,
        "存档装载准备（新洞，体未取）"
    );
    assert_eq!(LM_LOAD_PLAYER_NAME_PREF, 0x41, "偏好玩家名");
    assert_eq!(LM_LOAD_NOTIFY_REGISTER, 0x6f30eda0, "双注册体");
    assert_eq!(LM_LOAD_TAIL, 0x6f771125, "尾体");

    // 孪生形对表：两形差 flags 与会话字段源（S3 定谳）。
    assert_eq!(LAN_HOST_ENTRY_FORMS.len(), 2);
    let create: LanHostEntryForm = LAN_HOST_ENTRY_FORMS[0];
    let load: LanHostEntryForm = LAN_HOST_ENTRY_FORMS[1];
    assert_eq!(create.va, 0x6f2cd000, "LMCreate Play 主路");
    assert_eq!(create.flags, 1, "创房 flags=1");
    assert_eq!(load.va, 0x6f2cd2e0, "LMLoad 直调形");
    assert_eq!(load.flags, 0x200, "读档 flags=0x200");
    assert_ne!(create.flags, load.flags, "两形差 flags");
    assert_eq!(load.product_arm, "(10,0) LMLoad OK");
    // 「不经 FUN_6f2d8880 族」＝读档入口地址与四址族互不重叠。
    for site in LOAD_REQUEST_FILL_SITES {
        assert_ne!(site.va, LM_LOAD_ENTRY, "读档入口不属填充族");
        assert_ne!(site.fork_site, LM_LOAD_DIRECT_CALL_SITE);
    }
    assert_line(
        &sb,
        "[PASS] S3.call-存档装载准备(洞登记)  存档装载准备(洞登记)=0x6f2c5980",
    );
    assert_line(&sb, "[PASS] S3.gate-0x400  […+0x400] 在场门站×2");
    assert_line(&sb, "[PASS] S3.double-register  FUN_6f30eda0×2");
    assert_line(&sb, "[PASS] S8.callers-0x6f2cd2e0  ['0x6f2d22f0']");

    // S4：return_screen=10 的来源（DAT_6fb69028=0xa 写站＋延迟切屏 0xb）。
    assert_eq!(LM_LOAD_RETURN_SCREEN_WRITER, 0x6f2d4120);
    assert_eq!(LM_LOAD_RETURN_SCREEN_WRITE_SITE, 0x6f2d41dc);
    assert_eq!(LM_LOAD_RETURN_SCREEN_VALUE, 0x0a, "DAT_6fb69028=0xa");
    assert_eq!(LM_LOAD_SESSION_EXIT, 0x6f30ecd0);
    assert_eq!(LM_LOAD_DELAYED_SWITCH, 0x6f2e4410);
    assert_eq!(LM_LOAD_DELAYED_SWITCH_ARG, 0x0b, "延迟切屏进屏 11");
    assert_line(&sb, "[PASS] S4.dat6fb69028=0xa  站@0x6f2d41dc");
    assert_line(&sb, "[PASS] S4.e4410-0xb");

    // 产品承载：`consume_return_screen` 读的正是本值（10→回屏 10；消费后哨兵 0x11）。
    let mut chat = LanChatroomState::default();
    chat.return_screen = LM_LOAD_RETURN_SCREEN_VALUE;
    assert_eq!(chat.consume_return_screen(), 10, "读档源退房回屏 10");
    assert_eq!(chat.return_screen, 0x11, "消费后哨兵");
}

// ─────────────────────────
// T5：S6 StartGame 臂收口＋屏 11 交接门（两源同交接）
// ─────────────────────────

#[test]
fn t5_start_game_arm_gate_order_and_handoff_gate() {
    let sb = summary();
    assert_eq!(START_GAME_ARM, 0x6f2dc570, "StartGame 臂");
    assert_eq!(START_GAME_NET_SLOT_GATE, 0x6f30e890, "网络槽门");
    assert_eq!(START_GAME_NONE_MAGIC, 0x4e4f4e45, "NONE 哨兵");
    assert_eq!(START_GAME_RECORD_STRIDE, 0x304, "玩家记录 stride");
    assert_eq!(START_GAME_SLOT_GATE_FIELDS, [0x278, 0x28c], "槽域字段");
    assert_eq!(START_GAME_TEAMSETUP_GETTER, 0x6f2821e0);
    assert_eq!(START_GAME_ROSTER_GETTER, 0x6f287280, "记录组 getter");
    assert_eq!(START_GAME_GATE_FIELD_GETTER, 0x6f2820b0, "门域 getter");
    assert_eq!(START_GAME_ROSTER_STRIDE, 9, "9 字节步长");
    assert_eq!(START_GAME_ROSTER_OCCUPIED_INDEX, 2, "[+2] 占用");
    assert_eq!(START_GAME_ROSTER_TEAM_INDEX, 4, "[+4] 队伍");
    assert_eq!(START_GAME_ROSTER_OCCUPIED, 2, "[+2]==2");
    assert_eq!(START_GAME_REFEREE_TEAM, 0x0c, "裁判队 0xc");
    assert_eq!(START_GAME_STRING_FETCH, 0x6f090b00, "非法支取串");
    assert_eq!(START_GAME_POPUP, 0x6f29e8f0, "弹窗体");
    assert_eq!(
        START_GAME_ILLEGAL_POPUP_ARGS,
        [0, 0, 0, 4, 0],
        "非法阵容弹窗（末参与地图门 (0,0,0,4,1) 分立）"
    );
    assert_eq!(START_GAME_HIDE_PANEL_VT_SLOT, 0x10c, "合法支隐面板槽");
    assert_eq!(START_GAME_LATCH_NOTIFY, 0x6f30d5c0, "+0x610 latch 通知");
    assert_eq!(START_GAME_LATCH_FIELD, 0x610);
    assert_eq!(
        START_GAME_PROVIDER_FORWARD, 0x6f83fa30,
        "provider-0xe 转发族头"
    );
    assert_eq!(START_GAME_TEAMSETUP_CLEAR, [0x6f286d40, 0x6f286d60]);
    assert_eq!(START_GAME_TEAMSETUP_FIELDS, [0x34, 0x38]);
    assert_eq!(START_GAME_TAIL, 0x6f771125);

    // 门序表＝S6 转录序（首项网络槽门、尾项臂尾，非法弹窗在合法支之前）。
    let vas: Vec<u32> = START_GAME_GATE_ORDER
        .iter()
        .map(|s: &StartGameGateStep| s.va)
        .collect();
    assert_eq!(
        vas,
        vec![
            0x6f30e890, 0x6f2821e0, 0x6f287280, 0x6f2820b0, 0x6f090b00, 0x6f29e8f0, 0x6f30d5c0,
            0x6f286d40, 0x6f286d60, 0x6f771125
        ],
        "S6 门序"
    );
    assert!(
        !vas.contains(&0x6f283320) && !vas.contains(&0x6f30eda0) && !vas.contains(&0x6f30e610),
        "本臂零会话装配/零通知/零会话生成（S6 no-f283320/no-eda0-e610）"
    );
    assert_line(&sb, "[PASS] S6.walk-stride-9  9 字节步长走查站在体");
    assert_line(
        &sb,
        "[PASS] S6.byte-slots-2-4  占用字节 [+2]==2／队伍字节 [+4] 读站在体",
    );
    assert_line(&sb, "[PASS] S6.vt+0x10c-hide  隐面板虚调站在体");
    assert_line(
        &sb,
        "[PASS] S7.6f30e890-stride-0x304  玩家记录 stride 0x304",
    );
    assert_line(
        &sb,
        "[PASS] S7.6f30d5c0-tail-je-6f83fa30  尾跳 0x6f83fa30（provider-0xe 转发族头 mov ecx,0xe；Ghidra 伪码名 FUN_6f84ed30=归属伪影登记）",
    );

    // 产品交接门（本刀行为面）：create/load 两源同交接，来源标签分立。
    assert_eq!(START_HANDOFF_RETURN_SCREENS, [8, 10]);
    assert!(start_handoff_allowed(8), "创房/加入源交接");
    assert!(start_handoff_allowed(10), "读档源交接（S6 不分叉）");
    for rs in [0u8, 1, 9, 11, 0x11, 0xff] {
        assert!(
            !start_handoff_allowed(rs),
            "return_screen={rs:#x} 非本臂可达态"
        );
    }
    assert_eq!(start_handoff_source(8), "lan-chatroom-start");
    assert_eq!(start_handoff_source(10), "lan-chatroom-start-load");
}
