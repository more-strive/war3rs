//! E-0229 面2 消费刀（对象数据班·刀F3）：Skirmish Play→启动体深语义静态
//! 时序测试（`glue::cases` 第十三面追加段）。
//!
//! 断言面（逐项指认 docs/evidence/e0229.md 面2⑤⑥⑦⑧）：
//! - 表完整性：Play 链节点表拓扑序/旗标打包位表/请求字段族/通道键族普查表/
//!   CTestGameSetup switch 表/两 handler 布防面板/未决登记；
//! - 跨模块互证：启动段三锚=mapload::loadchain 同值（FN_START_BODY/
//!   FN_WORLD_START/FN_WORLD_INIT，防同址不同值漂移）；请求门 0x200 位=
//!   loadchain_flow::SESSION_GATE_BIT；E-0123 既有 SKIRMISH_CASES case0x0b
//! 行与 Play 链一致（Play=11→FUN_6f2da110）+ LMCreate Play 主路共用旗标
//!   打包器；game_session::LoadStage 七态与接点对照表逐行对合（Debug 名）；
//! - 活档字节锚（Game.dll e04d1716 哈希门后，路径/惯例同 assetflow_e0157）：
//!   键族 `mov ecx,imm32` 全量计数复算（15 键逐键+0x40090080 零命中）、
//!   FUN_6f2846e0 模式全局写站 `mov dword [0x6fb69028],2`、cb 三体 e8 直调
//!   站+push 三元组、FUN_6f2848d0 双引用站、尾面板/就绪门布防字节序、
//!   cb 注册宿主双送。

mod common;

use common::sha256;
use std::path::Path;
use war3::glue::cases::{
    self, channel_key_count, skirmish_play_chain_node, testgamesetup_mode_target, CB_B_VA, CB_C_VA,
    CB_REG_CB_KEY, CB_REG_SELF_KEY, CB_TRIPLE, CHANNEL_KEY_CENSUS, CTESTGAMESETUP_MODES, FN_CB_A,
    FN_CB_REG_HOST_GLUE, FN_CB_REG_HOST_SELFSEND, FN_SESSION_LAUNCH_HOST, FN_SESSION_NOTIFY,
    FN_SESSION_SEND, FN_SKIRMISH_PLAY, FN_TESTGAMESETUP_MODE1, GAME_SESSION_STAGE_ANCHORS,
    GLOBAL_SCREEN_REQUEST_VA, LAUNCH_PANEL_ARMING, LAUNCH_PANEL_GATE_SITE, MODE1_GAME_MODE_VALUE,
    MODE1_GAME_MODE_WRITE_SITE, MODE1_NOTIFY_KEY, MODE1_NOTIFY_VALUE, PLAY_FLAG_GROUP_BITS,
    PLAY_FLAG_OBSERVER_MAP, PLAY_FLAG_PACKER_CALLERS, PLAY_FLAG_SPEED_MAP, PLAY_REQUEST_FIELDS,
    PLAY_REQUEST_GATE_BIT, PLAY_REQUEST_PATH_CAP, READY_GATE_ARMING, READY_GATE_OPENER,
    SESSION_SEND_CALLERS, SKIRMISH_CASES, SKIRMISH_PLAY_CHAIN, SKIRMISH_PLAY_PENDING,
    START_BODY_SEND_SITES,
};
use war3::mapload::loadchain;
use war3::pe::PeImage;

const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn game_dll() -> Vec<u8> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone/Game.dll");
    std::fs::read(&p).unwrap_or_else(|e| panic!("Game.dll 读取失败: {e}"))
}

/// 语料身份门（动前核哈希；后续字节锚测试共用）。
#[test]
fn corpus_identity_gate() {
    let data = game_dll();
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与登记不符"
    );
}

// ---------------------------------------------------------------------------
// ① Play 链节点表拓扑 + 跨模块锚互证（mapload::loadchain）
// ---------------------------------------------------------------------------

#[test]
fn play_chain_topology_and_mapload_interlock() {
    assert_eq!(SKIRMISH_PLAY_CHAIN.len(), 10, "⑧ 静态链十站");
    assert_eq!(SKIRMISH_PLAY_CHAIN[0].0, cases::DISPATCH_SKIRMISH);
    assert_eq!(SKIRMISH_PLAY_CHAIN[0].0, 0x6f2d_2ec0, "CSkirmish 槽3");
    assert_eq!(SKIRMISH_PLAY_CHAIN[1].0, FN_SKIRMISH_PLAY);
    assert_eq!(
        SKIRMISH_PLAY_CHAIN[2].0, 0x6f2d_8970,
        "FUN_6f2d8970 请求填充"
    );
    assert_eq!(SKIRMISH_PLAY_CHAIN[3].0, FN_SESSION_NOTIFY);
    assert_eq!(SKIRMISH_PLAY_CHAIN[4].0, FN_SESSION_SEND);
    assert_eq!(
        SKIRMISH_PLAY_CHAIN[5].0, 0x6f28_4680,
        "cb 三体首站（未定义区）"
    );
    assert_eq!(SKIRMISH_PLAY_CHAIN[6].0, FN_SESSION_LAUNCH_HOST);

    // 启动段三锚：与 mapload::loadchain 同值互证（不重复定义同址不同值）。
    assert_eq!(SKIRMISH_PLAY_CHAIN[7].0, loadchain::FN_START_BODY);
    assert_eq!(SKIRMISH_PLAY_CHAIN[8].0, loadchain::FN_WORLD_START);
    assert_eq!(SKIRMISH_PLAY_CHAIN[9].0, loadchain::FN_WORLD_INIT);
    assert_eq!(loadchain::FN_START_BODY, 0x6f28_48d0, "mapload 锚②启动体");
    assert_eq!(loadchain::FN_WORLD_START, 0x6f1c_5bb0, "mapload A2-8");
    assert_eq!(loadchain::FN_WORLD_INIT, 0x6f76e960, "mapload A2-9");

    // 链上站 VA 全非零且互异（站标识唯一）。
    let vas: Vec<u32> = SKIRMISH_PLAY_CHAIN.iter().map(|n| n.0).collect();
    assert!(vas.iter().all(|v| *v != 0));
    let mut uniq = vas.clone();
    uniq.sort_unstable();
    uniq.dedup();
    assert_eq!(uniq.len(), vas.len(), "链站 VA 互异");

    // 按 VA 查行。
    assert!(skirmish_play_chain_node(loadchain::FN_START_BODY).is_some());
    assert!(skirmish_play_chain_node(0x1234_5678).is_none());
}

#[test]
fn e0123_play_case_interlock() {
    // E-0123 既有 case 行：Play=11（case0x0b）→FUN_6f2da110，与 E-0229 互证。
    assert_eq!(FN_SKIRMISH_PLAY, 0x6f2d_a110);
    let play = cases::skirmish_case(0x0b).expect("case0x0b");
    assert_eq!(play.code, 11, "Play 事件号 11");
    assert_eq!(
        play.handler_va, FN_SKIRMISH_PLAY,
        "case0x0b handler=Play 处理器"
    );
    assert_eq!(
        play.source,
        cases::CaseSource::Fdf("PlayGameButton"),
        "FDF 注册名"
    );
    assert_eq!(play.confidence, cases::Confidence::Definite);
    // SKIRMISH_CASES 既有 15 case 不改（追加段零触碰回归）。
    assert_eq!(SKIRMISH_CASES.len(), 15);
    // 旗标打包器 callers：Skirmish Play + LMCreate Play 主路共用（E-0229 ⑤）。
    assert_eq!(
        PLAY_FLAG_PACKER_CALLERS,
        [0x6f2c_d000, 0x6f2c_d6f0, 0x6f2d_a110]
    );
    let lm_play = cases::lm_create_case(0x00).expect("LMCreate case0 PlayButton");
    assert_eq!(
        lm_play.handler_va, PLAY_FLAG_PACKER_CALLERS[0],
        "LMCreate Play 主路 FUN_6f2cd000 在打包器 callers 首位"
    );
    // FUN_6f30ed20 callers 18 站含启动体与编排宿主（E-0229 ⑥ 普查）。
    assert_eq!(SESSION_SEND_CALLERS.len(), 18);
    assert!(SESSION_SEND_CALLERS.contains(&loadchain::FN_START_BODY));
    assert!(SESSION_SEND_CALLERS.contains(&FN_SESSION_LAUNCH_HOST));
    assert!(SESSION_SEND_CALLERS.contains(&FN_CB_REG_HOST_GLUE));
    assert!(SESSION_SEND_CALLERS.contains(&FN_CB_REG_HOST_SELFSEND));
}

// ---------------------------------------------------------------------------
// ② 旗标打包位表 + 请求字段族（⑤ 转录）
// ---------------------------------------------------------------------------

#[test]
fn flag_packer_and_request_field_tables() {
    // 组位五连读：互异。
    let mut bits: Vec<u32> = PLAY_FLAG_GROUP_BITS.to_vec();
    bits.sort_unstable();
    bits.dedup();
    assert_eq!(bits.len(), 5, "组位互异");
    // 速度门三档 / 观察者四型：键互异、值互异。
    for (m, n) in [
        (&PLAY_FLAG_SPEED_MAP as &[(u32, u32)], 3u32),
        (&PLAY_FLAG_OBSERVER_MAP as &[(u32, u32)], 4),
    ] {
        assert_eq!(m.len() as u32, n);
        let mut ks: Vec<u32> = m.iter().map(|r| r.0).collect();
        ks.sort_unstable();
        ks.dedup();
        assert_eq!(ks.len() as u32, n, "档位键互异");
        let mut vs: Vec<u32> = m.iter().map(|r| r.1).collect();
        vs.sort_unstable();
        vs.dedup();
        assert_eq!(vs.len() as u32, n, "并入位互异");
    }
    assert_eq!(PLAY_FLAG_SPEED_MAP[2], (2, 0x400000), "第三速度档位");
    assert_eq!(PLAY_FLAG_OBSERVER_MAP[0], (0, 8));

    // 请求字段族：9 行、偏移升序、路径容量锚。
    assert_eq!(PLAY_REQUEST_FIELDS.len(), 9);
    let offs: Vec<u32> = PLAY_REQUEST_FIELDS.iter().map(|f| f.0).collect();
    let mut sorted = offs.clone();
    sorted.sort_unstable();
    assert_eq!(offs, sorted, "字段偏移升序");
    assert!(offs.contains(&0x14));
    assert_eq!(PLAY_REQUEST_PATH_CAP, 0x104, "路径缓冲 260B");
    // 请求门 0x200 位=mapload loadchain_flow 同位（E-0212 锚①同形面）。
    assert_eq!(
        PLAY_REQUEST_GATE_BIT,
        war3::mapload::loadchain_flow::SESSION_GATE_BIT
    );
}

// ---------------------------------------------------------------------------
// ③ 通道键族普查表（⑥；活档复算在 ⑦ 节）
// ---------------------------------------------------------------------------

#[test]
fn channel_key_census_table() {
    assert_eq!(
        CHANNEL_KEY_CENSUS.len(),
        15,
        "15 键在列（0x40090080 零命中）"
    );
    let mut last = 0u32;
    for (k, c) in CHANNEL_KEY_CENSUS {
        assert!((0x4009_0072..=0x4009_0081).contains(&k), "键域 {k:#x}");
        assert!(k > last, "键升序");
        assert!(c > 0, "在列键计数非零");
        last = k;
    }
    assert_eq!(channel_key_count(0x4009_0080), 0, "0x40090080 零命中");
    assert_eq!(channel_key_count(0x4009_0078), 29);
    assert_eq!(channel_key_count(0x4009_007d), 31);
    assert_eq!(channel_key_count(0x4009_0081), 29);
    let total: u32 = CHANNEL_KEY_CENSUS.iter().map(|(_, c)| c).sum();
    assert_eq!(total, 238, "普查总计");
    // 布防表面消费的键全部在普查域内非零。
    for key in [
        LAUNCH_PANEL_ARMING.iter().map(|r| r.0).collect::<Vec<_>>(),
        READY_GATE_ARMING.iter().map(|r| r.1).collect::<Vec<_>>(),
        vec![CB_REG_SELF_KEY, CB_REG_CB_KEY, MODE1_NOTIFY_KEY],
    ]
    .concat()
    {
        assert!(channel_key_count(key) > 0, "键 {key:#x} 普查非零");
    }
}

// ---------------------------------------------------------------------------
// ④ CTestGameSetup switch 表 + 模式 1 设置体（⑦）
// ---------------------------------------------------------------------------

#[test]
fn testgamesetup_switch_tables() {
    let modes: Vec<u32> = CTESTGAMESETUP_MODES.iter().map(|m| m.0).collect();
    assert_eq!(modes, (0..=5u32).collect::<Vec<_>>(), "六支 0..5 连续");
    assert_eq!(
        testgamesetup_mode_target(1),
        Some(FN_TESTGAMESETUP_MODE1),
        "switch[1]→模式 1 设置体"
    );
    assert_eq!(FN_TESTGAMESETUP_MODE1, 0x6f28_46e0);
    assert_eq!(FN_CB_A, 0x6f28_4590);
    // 模式全局写值=2——E-0123 GAME_MODE_WRITE_POINTS MainMenu 行同值（同址族）。
    assert_eq!(MODE1_GAME_MODE_VALUE, cases::GAME_MODE_WRITE_POINTS[0].2);
    assert_eq!(GLOBAL_SCREEN_REQUEST_VA, 0x6fb6_9028, "游戏模式全局同址");
    assert_eq!(MODE1_NOTIFY_KEY, 0x4009_0081);
    assert_eq!(MODE1_NOTIFY_VALUE, 5);
    // 姊妹 switch 器形状级计数。
    assert_eq!(cases::NETGLUE_GAMESETUP_RELAY_COUNT, 10);
    assert_eq!(cases::NETGLUE_TEAMGAMESETUP_RELAY_COUNT, 4);
    assert_eq!(cases::FN_NETGLUE_GAMESETUP_SWITCH, 0x6f28_43d0);
    assert_eq!(cases::FN_NETGLUE_TEAMGAMESETUP_SWITCH, 0x6f28_4470);
}

// ---------------------------------------------------------------------------
// ⑤ 两 handler 布防面板 + 未决登记（⑥⑦）
// ---------------------------------------------------------------------------

#[test]
fn arming_panels_shape() {
    // 尾面板：键 7e 恰两行（param_2 二选一），==0 支=启动体。
    let key7e: Vec<_> = LAUNCH_PANEL_ARMING
        .iter()
        .filter(|r| r.0 == 0x4009_007e)
        .collect();
    assert_eq!(key7e.len(), 2, "键 0x4009007e 两行");
    assert!(
        key7e.iter().any(|r| r.1 && r.2 == 0x6f28_4f90),
        "≠0 支 FUN_6f284f90"
    );
    assert!(
        key7e
            .iter()
            .any(|r| !r.1 && r.2 == loadchain::FN_START_BODY),
        "==0 支启动体"
    );
    for key in [0x4009_0079u32, 0x4009_007a] {
        assert_eq!(
            LAUNCH_PANEL_ARMING.iter().filter(|r| r.0 == key).count(),
            2,
            "键 {key:#x} 两支各一送"
        );
    }
    assert_eq!(LAUNCH_PANEL_GATE_SITE, 0x6f28_5956, "85 db 74 6e 门站");

    // 就绪门：e0229 三连=3 行 true，第四送=本刀字节复核增补（false）。
    assert_eq!(READY_GATE_ARMING.len(), 4);
    assert_eq!(
        READY_GATE_ARMING.iter().filter(|r| r.2).count(),
        3,
        "三连在列"
    );
    let extra = READY_GATE_ARMING.iter().find(|r| !r.2).expect("增补行");
    assert_eq!(
        (extra.0, extra.1),
        (0x6f28_4f90, 0x4009_007e),
        "第四送 FUN_6f284f90@7e"
    );
    // 自注册行 handler=体自身。
    assert!(READY_GATE_ARMING
        .iter()
        .any(|r| r.0 == READY_GATE_OPENER && r.1 == 0x4009_0081));
    // cb 注册宿主键位。
    assert_eq!((CB_REG_SELF_KEY, CB_REG_CB_KEY), (0x4009_0072, 0x4009_0078));
    assert_eq!((CB_B_VA, CB_C_VA), (0x6f28_4730, 0x6f28_4790));
    // cb 三体：call 站与 push 三元组 {3,3,5}。
    assert_eq!(CB_TRIPLE[0], (0x6f28_4680, 0x6f28_46d0, (1, 1, 3)));
    assert_eq!(CB_TRIPLE[1], (0x6f28_4740, 0x6f28_4780, (0, 0, 3)));
    assert_eq!(CB_TRIPLE[2], (0x6f28_47a0, 0x6f28_47e0, (1, 0, 5)));
}

#[test]
fn pending_items_registered() {
    assert_eq!(SKIRMISH_PLAY_PENDING.len(), 5);
    let joined = SKIRMISH_PLAY_PENDING.join("\n");
    assert!(joined.contains("未决4"), "通道接收端派发环登记");
    assert!(joined.contains("未决5"), "cb 实参源登记");
    assert!(joined.contains("未决6"), "twin handlers 登记");
    assert!(joined.contains("运行期时序"), "运行期面登记");
    assert!(joined.contains("第四送"), "就绪门第四送归属窗复核登记");
}

// ---------------------------------------------------------------------------
// ⑥ game_session 装载触发接点对照（结构对合，不改 game_session）
// ---------------------------------------------------------------------------

#[test]
fn game_session_stage_junction() {
    use war3::game_session::LoadStage;
    let stages = [
        LoadStage::Locate,
        LoadStage::Open,
        LoadStage::ReadInfo,
        LoadStage::Checksums,
        LoadStage::ReadTerrain,
        LoadStage::ReadScript,
        LoadStage::CreateSession,
    ];
    assert_eq!(GAME_SESSION_STAGE_ANCHORS.len(), stages.len(), "七态全覆盖");
    for (row, stage) in GAME_SESSION_STAGE_ANCHORS.iter().zip(stages) {
        assert_eq!(row.0, format!("{stage:?}"), "LoadStage 名对合");
    }
    // 无引擎锚行（产品面）恰 ReadScript 一行。
    let no_anchor: Vec<_> = GAME_SESSION_STAGE_ANCHORS
        .iter()
        .filter(|r| r.1 == 0)
        .collect();
    assert_eq!(no_anchor.len(), 1);
    assert_eq!(no_anchor[0].0, "ReadScript");
    // 锚值与 mapload 互证。
    let by = |name: &str| {
        GAME_SESSION_STAGE_ANCHORS
            .iter()
            .find(|r| r.0 == name)
            .unwrap()
            .1
    };
    assert_eq!(by("Locate"), loadchain::FN_START_BODY, "Locate=锚②启动体");
    assert_eq!(by("Checksums"), loadchain::FN_ROTATE_HASH_ORCH);
    assert_eq!(by("ReadTerrain"), war3::mapload::w3e_engine::FN_LOAD);
    assert_eq!(by("CreateSession"), loadchain::FN_WORLD_INIT);
}

// ---------------------------------------------------------------------------
// ⑦ 活档字节锚（Game.dll e04d1716；PeImage 零桥直读，惯例同 dialog_e0178）
// ---------------------------------------------------------------------------

struct Text<'a> {
    base: u32,
    data: &'a [u8],
}

impl<'a> Text<'a> {
    fn load(data: &'a [u8]) -> Self {
        let pe = PeImage::parse(data).expect("PE parse");
        let sec = pe.section(".text").expect(".text");
        let blob = pe
            .read(sec.virtual_address, sec.raw_size as usize)
            .expect(".text 字节");
        Text {
            base: pe.image_base() + sec.virtual_address,
            data: blob,
        }
    }
    /// VA 处字节。
    fn at(&self, va: u32, len: usize) -> &[u8] {
        let i = (va - self.base) as usize;
        &self.data[i..i + len]
    }
    /// `mov r32,imm32`（opcode 0xb8+r）全 .text 站点。
    fn imm32_sites(&self, opcode: u8, imm: u32) -> Vec<u32> {
        let pat = [
            opcode,
            imm as u8,
            (imm >> 8) as u8,
            (imm >> 16) as u8,
            (imm >> 24) as u8,
        ];
        let mut out = Vec::new();
        let mut i = 0;
        while i + 5 <= self.data.len() {
            if &self.data[i..i + 5] == pat.as_slice() {
                out.push(self.base + i as u32);
            }
            i += 1;
        }
        out
    }
    /// e8 rel32 直调 target 的全部站点。
    fn e8_sites(&self, target: u32) -> Vec<u32> {
        let mut out = Vec::new();
        for i in 0..self.data.len().saturating_sub(5) {
            if self.data[i] != 0xe8 {
                continue;
            }
            let rel = i32::from_le_bytes(self.data[i + 1..i + 5].try_into().unwrap());
            let site = self.base + i as u32;
            if site.wrapping_add(5).wrapping_add(rel as u32) == target {
                out.push(site);
            }
        }
        out
    }
}

#[test]
fn byte_channel_key_census_full() {
    let data = game_dll();
    let text = Text::load(&data);
    // 全量复算（非抽查）：15 键逐键计数与普查表全等。
    for (key, expect) in CHANNEL_KEY_CENSUS {
        let sites = text.imm32_sites(0xb9, key); // mov ecx,imm32
        assert_eq!(
            sites.len() as u32,
            expect,
            "键 {key:#x} mov ecx 站计数实测 {}",
            sites.len()
        );
    }
    // 0x40090080 零命中（普查未列）。
    assert!(text.imm32_sites(0xb9, 0x4009_0080).is_empty());
}

#[test]
fn byte_mode1_body_and_write_site() {
    let data = game_dll();
    let text = Text::load(&data);
    // 写站字节：c7 05 <0x6fb69028> 02 00 00 00 @0x6f2846f6（体内）。
    assert!(
        MODE1_GAME_MODE_WRITE_SITE > FN_TESTGAMESETUP_MODE1,
        "写站在 FUN_6f2846e0 体内"
    );
    let mut want = vec![0xc7, 0x05];
    want.extend_from_slice(&GLOBAL_SCREEN_REQUEST_VA.to_le_bytes());
    want.extend_from_slice(&MODE1_GAME_MODE_VALUE.to_le_bytes());
    assert_eq!(
        text.at(MODE1_GAME_MODE_WRITE_SITE, want.len()),
        want.as_slice(),
        "mov dword [0x6fb69028],2 写站字节"
    );
    // 通知对：mov edx,5 + mov ecx,0x40090081 体内连形（值 5 通知）。
    let region = text.at(FN_TESTGAMESETUP_MODE1, 0x40);
    let mut mov_edx_5 = vec![0xba];
    mov_edx_5.extend_from_slice(&MODE1_NOTIFY_VALUE.to_le_bytes());
    assert!(
        region
            .windows(mov_edx_5.len())
            .any(|w| w == mov_edx_5.as_slice()),
        "mov edx,5 在体内"
    );
    let mut mov_ecx_key = vec![0xb9];
    mov_ecx_key.extend_from_slice(&MODE1_NOTIFY_KEY.to_le_bytes());
    assert!(
        region
            .windows(mov_ecx_key.len())
            .any(|w| w == mov_ecx_key.as_slice()),
        "mov ecx,0x40090081 在体内"
    );
}

#[test]
fn byte_cb_triple_calls() {
    let data = game_dll();
    let text = Text::load(&data);
    // e8 直调 FUN_6f2856d0 三站=cb 三体 call 站（E-0229 ⑥/⑦ xrefs 复核）。
    let mut sites = text.e8_sites(FN_SESSION_LAUNCH_HOST);
    sites.sort_unstable();
    let mut expect: Vec<u32> = CB_TRIPLE.iter().map(|r| r.1).collect();
    expect.sort_unstable();
    assert_eq!(sites, expect, "FUN_6f2856d0 e8 直调站恰三体尾");
    // push 三元组：call 站前 -16/-14/-12 为 6a a1 / 6a a2 / 6a mode。
    for (start, call, (a1, a2, mode)) in CB_TRIPLE {
        assert!(call > start, "call 站在体区间内");
        assert_eq!(
            text.at(call - 16, 2),
            [0x6a, a1 as u8],
            "{start:#x} push a1"
        );
        assert_eq!(
            text.at(call - 14, 2),
            [0x6a, a2 as u8],
            "{start:#x} push a2"
        );
        assert_eq!(
            text.at(call - 12, 2),
            [0x6a, mode as u8],
            "{start:#x} push mode"
        );
    }
}

#[test]
fn byte_start_body_send_sites() {
    let data = game_dll();
    let text = Text::load(&data);
    // FUN_6f2848d0 引用站=mov edx,imm32 恰两站（无 dword 取址/函数指针表）。
    let mut sites = text.imm32_sites(0xba, loadchain::FN_START_BODY);
    sites.sort_unstable();
    assert_eq!(sites, START_BODY_SEND_SITES.to_vec(), "启动体发送值引用站");
}

#[test]
fn byte_launch_panel_sequence() {
    let data = game_dll();
    let text = Text::load(&data);
    // 门字节：85 db 74 6e（变量非零才装面板）。
    assert_eq!(text.at(LAUNCH_PANEL_GATE_SITE, 4), [0x85, 0xdb, 0x74, 0x6e]);
    // 面板窗（门站前后 0x60）：六处理器 mov edx 站按表序严格递增（≠0 支
    // 先装、==0 支后装、L2 汇合尾装）；随后键 7e 装载。
    let lo = LAUNCH_PANEL_GATE_SITE - 0x10;
    let hi = LAUNCH_PANEL_GATE_SITE + 0x60;
    let mut last = 0u32;
    for (key, nonzero, handler, _) in LAUNCH_PANEL_ARMING {
        let sites: Vec<u32> = text
            .imm32_sites(0xba, handler)
            .into_iter()
            .filter(|s| (*s >= lo) && (*s < hi))
            .collect();
        assert_eq!(
            sites.len(),
            1,
            "处理器 {handler:#x}（键 {key:#x} 支 {nonzero}）面板窗内恰一站"
        );
        assert!(sites[0] > last, "布防站字节序=表序（{handler:#x}）");
        last = sites[0];
        let key_sites: Vec<u32> = text
            .imm32_sites(0xb9, key)
            .into_iter()
            .filter(|s| (*s >= lo) && (*s < hi))
            .collect();
        assert!(!key_sites.is_empty(), "键 {key:#x} 面板窗内装载");
    }
    // ==0 支启动体 edx 站先于键 7e 装载站（L2 汇合发送形）。
    let body_edx = text
        .imm32_sites(0xba, loadchain::FN_START_BODY)
        .into_iter()
        .find(|s| (*s >= lo) && (*s < hi))
        .expect("启动体 edx 站在面板窗内");
    let key7e = text
        .imm32_sites(0xb9, 0x4009_007e)
        .into_iter()
        .find(|s| (*s >= lo) && (*s < hi))
        .expect("键 7e 站在面板窗内");
    assert!(body_edx < key7e, "edx 装载先于键装载（L2 形）");
}

#[test]
fn byte_ready_gate_sends() {
    let data = game_dll();
    let text = Text::load(&data);
    // 就绪门四送：`ba <handler> b9 <key>` 十字节连形，站序=表序。
    let lo = READY_GATE_OPENER;
    let hi = lo + 0x80;
    let mut last = 0u32;
    for (handler, key, _) in READY_GATE_ARMING {
        let mut pat = vec![0xba];
        pat.extend_from_slice(&handler.to_le_bytes());
        pat.push(0xb9);
        pat.extend_from_slice(&key.to_le_bytes());
        let sites: Vec<u32> = (0..text.data.len().saturating_sub(pat.len()))
            .filter(|i| {
                let va = text.base + *i as u32;
                va >= lo && va < hi && &text.data[*i..*i + pat.len()] == pat.as_slice()
            })
            .map(|i| text.base + i as u32)
            .collect();
        assert_eq!(sites.len(), 1, "处理器 {handler:#x}@键 {key:#x} 连形恰一站");
        assert!(sites[0] > last, "四送站序=表序");
        last = sites[0];
    }
}

#[test]
fn byte_cb_reg_hosts() {
    let data = game_dll();
    let text = Text::load(&data);
    // FUN_6f283430：cb-B 双送（两站 mov edx,cb-B + 两站 mov ecx,0x40090078）。
    let glue = text
        .imm32_sites(0xba, CB_B_VA)
        .into_iter()
        .filter(|s| (*s >= FN_CB_REG_HOST_GLUE) && (*s < FN_CB_REG_HOST_GLUE + 0x90))
        .count();
    assert_eq!(glue, 2, "cb-B 双送");
    let key78 = text
        .imm32_sites(0xb9, CB_REG_CB_KEY)
        .into_iter()
        .filter(|s| (*s >= FN_CB_REG_HOST_GLUE) && (*s < FN_CB_REG_HOST_GLUE + 0x90))
        .count();
    assert_eq!(key78, 2, "键 0x40090078 双装载");
    // FUN_6f283dc0：自送（edx=self+ecx=0x40090072 连形）+ cb-C 送（连形键 78）。
    for (handler, key) in [
        (FN_CB_REG_HOST_SELFSEND, CB_REG_SELF_KEY),
        (CB_C_VA, CB_REG_CB_KEY),
    ] {
        let mut pat = vec![0xba];
        pat.extend_from_slice(&handler.to_le_bytes());
        pat.push(0xb9);
        pat.extend_from_slice(&key.to_le_bytes());
        let hit = (0..text.data.len().saturating_sub(pat.len())).any(|i| {
            let va = text.base + i as u32;
            va >= FN_CB_REG_HOST_SELFSEND
                && va < FN_CB_REG_HOST_SELFSEND + 0x60
                && &text.data[i..i + pat.len()] == pat.as_slice()
        });
        assert!(hit, "宿主 FUN_6f283dc0 内 {handler:#x}@{key:#x} 连形");
    }
}
