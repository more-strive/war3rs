//! 帧宿主 3 秒门域四槽验收（E-0313 增补（FHDRV-EV6，R212）落码契约 C-EV6-1..3
//! 消费；FHHOST-W 2026-12-09 纯消费写码窗——零 REA job、零新 E-ID、零 War3.exe）。
//!
//! 权威面＝`docs/evidence/e0313.md` 增补（FHDRV-EV6）§A–§D；验收向量＝
//! `evidence/summaries/e0313l-fhdrv-ev6-static.txt`（130/130，LF sha256 `31878a55…c67b2`）
//! §1（挂接站）／§2a–§2j（五槽站图）／§3i·§3j（slot10 节流读者与拾取内层清零）。
//! 模型来源＝探针 `evidence/parsers/probe_e0313l_fhdrv_ev6_static.py`；**期望值＝摘要
//! 字节站与钉值的机械解析（VA＋字节逐条对产品锚常量）＋IEEE 整数域判别，绝不取自
//! 本实现输出**；消费窗零 REA job。
//!
//! 面（每证据节一横幅一测试）：
//! - 面一：摘要身份钉＋§2/§1/§3i·3j 字节钉全集↔产品锚常量＋§2i 五槽站点表 26 行
//!   全等＋立即数/disp32/jcc 机器解码↔常量位钉（C-EV6-1/3 登记面）；
//! - 面二：初态面（wf 装配 +0x388=1 装配即置旗）；
//! - 面三：帧头双累加（+0x390→+0x380 同一 dt23c 值源）＋与 game_input 侧
//!   `throttle_reset` 同形对拍（[wf+0x390] 双承载登记面）；
//! - 面四：⑥ 严格 >3.0f 极性（comiss+jbe：≤3.0／NaN 不置）；
//! - 面五：⑧ 定步臂门＋环境总推进体 5.0f（贴花链→闪电；池₁ TextTag＝⑭ 独立站不入）；
//! - 面六：⑩ 两臂门（旗读门只读／请求消费即清）；
//! - 面七：⑱ 复位三连（388/380/384）；
//! - 面八：FUN_6f346440 置位链（软浮和 vs 全局阈 comiss+jbe）；
//! - 面九：事件臂置旗（caller 唯一）＋死码 setter 登记；
//! - 面十：slot10 节流读者（门谓词单源 game_input）＋拾取内层清零；
//! - 面十一：deposit 侧核形锁定（IdleUi 既有模型面零改动——位型/极性/复位）；
//! - 面十二：链级 e2e（装配旗首帧 ⑱→稳态严格 > 过阈帧 ⑥→⑱；两侧同帧过阈时
//!   deposit 先溢出复位）；
//! - 面十三：链级门关帧四槽不动＋dt23c 留存、恢复派发追溯累加；无车道帧 ⑩ 不达。
//!
//! 语料门：war3.mpq（Booty Bay 真档链）缺失即 panic（基准必在）。

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

mod common;

use war3::game_input::worldframe::{self, WorldFrameInputState};
use war3::game_session::{self, LoadPolicy, StartOutcome};
use war3::netsession::DESCRIPTOR_DWORDS;
use war3::tick_consumers::{IdleUi, THREE_SEC_THRESHOLD};
use war3::tick_runtime::WorldTickHost;
use war3::world_entry::{
    frame_host_gate_anchors as ga, root_attach_site as ra, FrameHostGateEvent, FrameHostGateState,
    WorldEntryChain, FIXED_STEP_5F, SLOT_SITE_SCAN, WALKER_ROOT_FLAGS_CONVENTION, WALK_FLAG_LATCH,
    WALK_FLAG_STATE_MASK,
};
use war3::world_runtime::fx_env::image_splat::UberSplatDataRow;
use war3::world_runtime::fx_env::lightning::LightningDataRow;
use war3::worldclock::PAYLOAD_SCALE;
use war3::worldstart::WorldStartHost;

use FrameHostGateEvent::{
    Acc380Advanced, BatchSyncArms, Clock390Advanced, FixedStepArm, FlagArm, ResetTriple,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const REPO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const SUMMARY: &str = "evidence/summaries/e0313l-fhdrv-ev6-static.txt";
/// FHDRV-EV6 静态摘要身份钉（纯 LF；2026-12-09 sha256sum 原字节实算＝双跑同哈希，
/// R212 取证窗登记值）。
const EV6_SUMMARY_SHA: &str = "31878a55991085535bca64099208dcb7dbefc561119788aea177ac532c5c67b2";

fn read_ev(rel: &str) -> Vec<u8> {
    std::fs::read(format!("{REPO}/{rel}")).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

// ── 摘要机械解析（期望值全取自在库证据）──

/// 一条字节钉（`[pin] 0xVA = 字节  # 注释`）及其所在节/小节。
struct Pin {
    section: u8,
    sub: String,
    va: u32,
    bytes: String,
}

fn parse_pins(s: &str) -> Vec<Pin> {
    let mut out = Vec::new();
    let (mut section, mut sub) = (0u8, String::new());
    for line in s.lines() {
        if let Some(rest) = line.strip_prefix("== §") {
            section = rest.chars().next().unwrap().to_digit(10).unwrap() as u8;
            continue;
        }
        if let Some(rest) = line.strip_prefix("-- ") {
            sub = rest.split(' ').next().unwrap_or("").to_string();
            continue;
        }
        if let Some(rest) = line.trim_start().strip_prefix("[pin] 0x") {
            let (va_s, tail) = rest.split_once(" = ").expect("钉行 `VA = 字节`");
            let bytes = tail.split("  #").next().unwrap().trim().to_string();
            out.push(Pin {
                section,
                sub: sub.clone(),
                va: u32::from_str_radix(va_s, 16).unwrap(),
                bytes,
            });
        }
    }
    out
}

/// §2i 站点表一行（容器, 槽偏移, disp32 窗站址集）。
fn parse_site_scan(s: &str) -> Vec<(u32, u32, Vec<u32>)> {
    s.lines()
        .filter_map(|l| {
            let rest = l.trim_start().strip_prefix("容器 0x")?;
            let (c, tail) = rest.split_once(" 槽 +0x")?;
            let (slot, tail) = tail.split_once(" 站 ")?;
            let (_n, sites) = tail.split_once("：")?;
            // 站清单形如 `0xVA(R mov) 0xVA(W cmp)`——访问形注释自带空格，先剥去
            // 括号注再按空白切分站址。
            let mut bare = String::new();
            let mut depth = 0usize;
            for ch in sites.chars() {
                match ch {
                    '(' => depth += 1,
                    ')' => depth = depth.saturating_sub(1),
                    _ if depth == 0 => bare.push(ch),
                    _ => {}
                }
            }
            let vas = bare
                .split_whitespace()
                .map(|tok| u32::from_str_radix(tok.trim_start_matches("0x"), 16).unwrap())
                .collect();
            Some((
                u32::from_str_radix(c, 16).unwrap(),
                u32::from_str_radix(slot, 16).unwrap(),
                vas,
            ))
        })
        .collect()
}

fn parse_hex(bytes_hex: &str) -> Vec<u8> {
    assert!(bytes_hex.len() % 2 == 0, "偶数位十六进制");
    (0..bytes_hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&bytes_hex[i..i + 2], 16).unwrap())
        .collect()
}

fn le_u32(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(b[off..off + 4].try_into().unwrap())
}

/// `comiss xmm,[基准]` 后**不过 jbe** 的整数域判别（独立于浮点比较）：任一 NaN
/// 无序（CF=ZF=1→jbe 取跳）、负数对正基准、位型序≤正基准——三者全走 jbe。
fn comiss_gt(bits: u32, ref_bits: u32) -> bool {
    let (mag, rmag) = (bits & 0x7fff_ffff, ref_bits & 0x7fff_ffff);
    if mag > 0x7f80_0000 || rmag > 0x7f80_0000 {
        return false;
    }
    if bits & 0x8000_0000 != 0 {
        return false;
    }
    if ref_bits & 0x8000_0000 != 0 {
        return true;
    }
    mag > rmag
}

// ── 链级夹具（world_entry_fxhost_e0231_e0313 同法）──

fn booty_path(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join(format!("fhhost_gate_booty_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

fn loaded_session(tag: &str) -> game_session::GameSession {
    let tmp = booty_path(tag);
    let out = game_session::LoadSession::new(&tmp, LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    match out {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    }
}

fn mk_chain(tag: &str) -> WorldEntryChain {
    WorldEntryChain::new(loaded_session(tag), NonZeroUsize::new(2).unwrap(), 1)
}

/// 合并 host：worldstart 全门放行（rate=0 档＝每 turn 3 子步 15ms）＋tick 宿主信用
/// 25/步；`consumer_gates`＝事实G 消费者门读数（CGameUI 在场）。
#[derive(Default)]
struct FullHost {
    consumer_gates: bool,
}

impl WorldStartHost for FullHost {
    fn world_init(&mut self) -> bool {
        true
    }
    fn gate_flag(&mut self) -> bool {
        true
    }
    fn session_switch_reset(&mut self) -> bool {
        true
    }
    fn gate_0x104(&mut self) -> bool {
        true
    }
    fn mapset_ready(&mut self) -> bool {
        true
    }
    fn jass_session(&mut self, _arg: u32, _extras_ok: bool) -> bool {
        true
    }
    fn rate_idx_param(&mut self) -> u32 {
        0
    }
    fn probe_0210a0(&mut self) -> bool {
        true
    }
    fn cgameui_present(&mut self) -> bool {
        true
    }
    fn in_game_mode(&mut self) -> bool {
        true
    }
    fn gfx_adapter_ok(&mut self) -> bool {
        true
    }
    fn has_pending_result(&mut self) -> bool {
        false
    }
}

impl WorldTickHost for FullHost {
    fn can_pause(&mut self, _who: u8) -> bool {
        true
    }
    fn command_chain_step(&mut self) -> Option<i32> {
        Some(25)
    }
    fn cgameui_present(&mut self) -> bool {
        self.consumer_gates
    }
    fn idle_second_hop_armed(&mut self) -> bool {
        self.consumer_gates
    }
    fn cgameui_258_zero(&mut self) -> bool {
        self.consumer_gates
    }
    fn timer_batch_gate_3c(&mut self) -> bool {
        self.consumer_gates
    }
    fn timer_gate_38(&mut self) -> bool {
        self.consumer_gates
    }
    fn command_pump(&mut self, _event: war3::worldclock::ClockEvent) {}
    fn hud_refresh(&mut self, _cause: war3::tick_runtime::HudRefreshCause) {}
}

fn open_gate(chain: &mut WorldEntryChain, host: &mut FullHost) {
    let desc = [0u32; DESCRIPTOR_DWORDS];
    assert!(chain.net_join(host, 0, 1, true, &desc, 1, 7).unwrap());
    assert!(chain.net_event_state3(host, 0, 1).unwrap());
    assert!(chain.net_event_playing(host, 0, 1).unwrap());
}

/// 就绪链（begin_world→开跑链→三键 handler 注册→信用 25；CGameUI 在场门开）。
fn armed_chain(tag: &str) -> (WorldEntryChain, FullHost) {
    let mut chain = mk_chain(tag);
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    (chain, host)
}

fn install_empty_lane(chain: &mut WorldEntryChain) {
    chain
        .install_script_lane(Vec::new(), Vec::new())
        .expect("空字流车道装载");
}

/// fx 环境观测件：TextTag（age）＋闪电（uv_phase，TCS=2.0）＋贴花（birth=60.0s、
/// pause=0、decay=2.0s）。
fn seed_fx_observables(chain: &mut WorldEntryChain) -> (i32, i32, i32) {
    let domain = chain.script_exec_mut().expect("车道在");
    let fx = domain.core.fx_env_mut();
    let tt = fx.texttags.create_text_tag();
    assert!(tt != 0, "池未满");
    fx.lightning.table.insert_row(LightningDataRow {
        name: "FHHOST".to_string(),
        comment: String::new(),
        dir: String::new(),
        file: String::new(),
        texture_path: None,
        avg_seg_len: 20.0,
        width: 3.0,
        color: 0xFFFF_FFFF,
        noise_scale: 0.5,
        tex_coord_scale: 2.0,
        duration: 3.0,
        valid: true,
    });
    let lt = fx.lightning.add_lightning_ex(
        Some("FHHOST"),
        false,
        0.0,
        0.0,
        0.0,
        100.0,
        0.0,
        0.0,
        |_, _| true,
    );
    assert!(lt != 0);
    fx.image_splat.ubersplat_table.insert_row(UberSplatDataRow {
        name: "FHHOST".to_string(),
        comment: String::new(),
        dir: String::new(),
        file: String::new(),
        texture_path: String::new(),
        scale: 2.0,
        // birth=60.0s（15360 tick）——5.0f 定步＋idle dt 仍在相位 0 内，读数只反映
        // 推进量、不触及暂停/衰减支（贴花域内部相位机不在本面断言域）。
        birth_time: 60.0,
        pause_time: 0.0,
        decay: 2.0,
        blend_mode: 0,
        start_color: 0xFFFF_FFFF,
        middle_color: 0xFFFF_FFFF,
        end_color: 0xFFFF_FFFF,
        sound: String::new(),
    });
    let ub = fx
        .image_splat
        .create_ubersplat(0.0, 0.0, "FHHOST", 255, 255, 255, 255, false, false);
    assert!(ub >= 0);
    (tt, lt, ub)
}

/// 闪电 uv_phase 一步（每帧体 ①：f32 和 addss 先行→CRT fmod f64 域→as f32）。
fn uv_phase_step(dt: f32, phase: f32) -> f32 {
    (f64::from(dt + phase) % f64::from(2.0f32)) as f32
}

/// 贴花相位 tick（`trunc(dt×256)`）。
fn uber_tick(dt: f32) -> i32 {
    war3::world_runtime::fx_env::cvttss2si_i32(dt * 256.0f32)
}

/// AsyncIdleTick 载荷（worldclock 机械同式 `|Δms|×0.001f`）。
fn async_payload(delta_ms: i32) -> f32 {
    ((delta_ms.unsigned_abs() as f64) as f32) * PAYLOAD_SCALE
}

/// 泵步 IdleTick 载荷（RATE_TABLE[0]=3 子步×5ms=15ms）。
fn idle_dt_15ms() -> f32 {
    15.0f32 * PAYLOAD_SCALE
}

// ===== 面一：摘要机械锚（§2/§1/§3i·3j 字节钉全集＋§2i 站点表＋机器解码） =====

#[test]
fn ev6_evidence_anchors_parse_from_library() {
    let summary = read_ev(SUMMARY);
    assert_eq!(
        hex(&common::sha256(&summary)),
        EV6_SUMMARY_SHA,
        "EV6 摘要 sha"
    );
    let s = String::from_utf8(summary).expect("摘要 utf-8");
    let pins = parse_pins(&s);

    let set = |sec: u8, subs: Option<&[&str]>| -> Vec<(u32, String)> {
        pins.iter()
            .filter(|p| p.section == sec && subs.is_none_or(|ss| ss.contains(&p.sub.as_str())))
            .map(|p| (p.va, p.bytes.clone()))
            .collect()
    };
    let to_pairs = |c: &[(u32, &str)]| {
        c.iter()
            .map(|(v, b)| (*v, b.to_string()))
            .collect::<Vec<_>>()
    };

    // §2 五槽站图字节钉 52 条全等（顺序即摘要序）。
    assert_eq!(
        set(2, None),
        to_pairs(&ga::GATE_BYTE_PINS),
        "§2a–§2j 字节钉全集"
    );
    assert_eq!(ga::GATE_BYTE_PINS.len(), 52);
    // §3i/§3j slot10 节流门三钉＋拾取内层清零。
    assert_eq!(
        set(3, Some(&["3i", "3j"])),
        to_pairs(&ga::SLOT10_READER_PINS)
    );
    // §1 挂接站（wrapper/setter/vt slot6）12 条。
    assert_eq!(
        set(1, None),
        to_pairs(&ra::ATTACH_BYTE_PINS),
        "§1 字节钉全集"
    );

    // §2i 五槽 disp32 覆盖窗站点表 26 行逐行全等。
    let scan = parse_site_scan(&s);
    assert_eq!(scan.len(), 26, "§2i 行数");
    assert_eq!(scan.len(), SLOT_SITE_SCAN.len());
    for ((c, o, sites), (pc, po, psites)) in scan.iter().zip(SLOT_SITE_SCAN.iter()) {
        assert_eq!(
            (*c, *o, sites.clone()),
            (*pc, *po, psites.to_vec()),
            "§2i 行（0x{c:x} +0x{o:x}）"
        );
    }

    // 机器解码↔产品常量位钉（立即数/disp32/操作码全自摘要字节）。
    let pin = |va: u32| -> Vec<u8> {
        let p = pins
            .iter()
            .find(|p| p.va == va)
            .unwrap_or_else(|| panic!("缺钉 0x{va:x}"));
        parse_hex(&p.bytes)
    };
    let p = pin(0x6f35_f353);
    assert_eq!(le_u32(&p, 2), 0x388);
    assert_eq!(le_u32(&p, 6), 1, "wf 装配 [+0x388]=1（装配即置旗）");
    let p = pin(0x6f34_a24c);
    assert_eq!(le_u32(&p, 2), 0x384);
    assert_eq!(
        le_u32(&p, 6),
        ga::CGAMEUI_CTOR_384_CAGENT_TIMER_VT,
        "CGameUI ctor +0x384 vt 常量形"
    );
    for (va, slot) in [
        (0x6f34_a238u32, 0x380u32),
        (0x6f34_a242, 0x388),
        (0x6f34_a256, 0x38c),
        (0x6f34_a260, 0x390),
        (0x6f35_f33f, 0x380),
        (0x6f35_f349, 0x384),
        (0x6f35_f35d, 0x38c),
        (0x6f35_f367, 0x390),
    ] {
        let p = pin(va);
        assert_eq!(le_u32(&p, 2), slot);
        assert_eq!(le_u32(&p, 6), 0, "零初态站 0x{va:x}");
    }
    let p = pin(0x6f35_f371);
    assert_eq!(le_u32(&p, 2), 0x394);
    assert_eq!(le_u32(&p, 6), ga::INF_BITS, "[+0x394]=+inf 初值");
    let p = pin(0x6f36_882a);
    assert_eq!(p[0], 0xc7);
    assert_eq!(le_u32(&p, 3), ga::FIXED_STEP_5F_BITS, "⑧ 栈参 5.0f");
    assert_eq!(le_u32(&pin(0x6f36_87d3), 3), ga::DAT_THREE_SEC_F);
    assert_eq!(
        le_u32(&pin(0x6f36_17ee), 3),
        ga::DAT_THREE_SEC_F,
        "deposit 溢出门同址"
    );
    assert_eq!(le_u32(&pin(0x6f36_8434), 3), ga::DAT_THROTTLE_012_F);
    assert_eq!(le_u32(&pin(0x6f34_6592), 3), ga::DAT_REQUEST_THRESHOLD);
    // jcc 操作码＝极性钉：jbe(0x76) 严格 >；jb(0x72)；je(0x74)；jne(0x75)。
    for (va, opcode, why) in [
        (0x6f36_87dau32, 0x76u8, "⑥ jbe"),
        (0x6f34_659b, 0x76, "FUN_6f346440 jbe"),
        (0x6f36_843b, 0x72, "slot10 jb"),
        (0x6f36_892e, 0x74, "⑱ je"),
        (0x6f09_ca37, 0x75, "wrapper jne"),
    ] {
        assert_eq!(pin(va)[0], opcode, "{why}");
    }
    assert_eq!(
        pin(0x6f09_ca40),
        vec![0x3b, 0xc1, 0x0f, 0x44, 0xc2],
        "wrapper cmp eax,ecx; cmove eax,edx（现根==this→0）"
    );
    for (va, off) in [(0x6f09_ca39u32, 1usize), (0x6f09_c9f3, 2), (0x6f09_ca06, 2)] {
        assert_eq!(le_u32(&pin(va), off), ra::DAT_ROOT, "根槽寻址 0x{va:x}");
    }
    let p = pin(0x6f09_ca17);
    assert_eq!(le_u32(&p, 6), 0, "setter 尾清块 dt [0x6fbb9e18]=0");
    for va in [0x6f98_dce8u32, 0x6f95_a5d8] {
        assert_eq!(
            le_u32(&pin(va), 0),
            ra::FN_SLOT6_WRAPPER,
            "vt slot6 值＝包装体"
        );
    }
    let p = pin(0x6f35_93f0);
    assert_eq!(
        (p[0], p[1], le_u32(&p, 2), le_u32(&p, 6)),
        (0xc7, 0x81, 0x388, 1),
        "死码 setter [ecx+0x388]=1"
    );
    for (va, slot) in [(0x6f34_65b0u32, 0x38cu32), (0x6f35_9492, 0x388)] {
        let p = pin(va);
        assert_eq!((le_u32(&p, 2), le_u32(&p, 6)), (slot, 1), "置位站 0x{va:x}");
    }
    // 事件体 CEvent vt 常量站（[ebp-0x2c]）。
    assert_eq!(le_u32(&pin(0x6f26_6dce), 3), ga::CEVENT_VT);

    // 位型常量与既有单源对拍。
    assert_eq!(FIXED_STEP_5F.to_bits(), ga::FIXED_STEP_5F_BITS);
    assert_eq!(THREE_SEC_THRESHOLD.to_bits(), ga::THREE_SEC_F_BITS);
    assert_eq!(
        THREE_SEC_THRESHOLD.to_bits(),
        0x4040_0000,
        "3.0f 位型（e0313d §2 同钉）"
    );
    assert_eq!(
        worldframe::THROTTLE_GATE_SECS.to_bits(),
        ga::THROTTLE_012_F_BITS,
        "0.12f 位型（slot10 节流门；game_input 单源）"
    );

    // 枚举计数与体界非钉行（逐字）。
    for (frag, why) in [
        ("checks: 130 / 130", "探针自检"),
        (
            "call [reg+0x18] 权威解码站恰 499；jmp [reg+0x18] 恰 77",
            "全 .text 站枚举",
        ),
        (".rdata dword=157", "wrapper 纯虚表面"),
        ("{'?': 27, '6': 130}", ".rdata 槽位分布"),
        (
            "模式族域站=8；[x+0x3bc] wf 装载配对站=0；[0x6fbb9d88] 根读配对站=0",
            "接收者三分类",
        ),
        ("体界 [0x6f09ca30, 0x6f09ca50) 体长=32 B", "wrapper 体界"),
        ("体界 [0x6f09c9f0, 0x6f09ca23) 体长=51 B", "setter 体界"),
        ("setter E8 callers 恰 1：0x6f09ca47", "setter caller 唯一"),
        ("体界 [0x6f346440, 0x6f3465c0) 体长=384 B", "FUN_6f346440 体界"),
        (
            "FUN_6f346440 E8 callers 恰 6：0x6f1f423a 0x6f343dc0 0x6f344250 0x6f34dad6 0x6f34db65 0x6f37c611",
            "请求置位体六 caller",
        ),
        ("FUN_6f359470 E8 callers 恰 1：0x6f266dfa", "事件臂 caller 唯一"),
        (
            "FUN_6f770670 帧内站 0x6f368830..0x6f368840 恰 1：0x6f368837",
            "⑧ 定步支帧内唯一站",
        ),
    ] {
        assert!(s.contains(frag), "{why}: {frag}");
    }
    assert_eq!(ra::TEXT_CALL_SLOT6_SITES, 499);
    assert_eq!(ra::TEXT_JMP_SLOT6_SITES, 77);
    assert_eq!(ra::RDATA_DWORD_SITES, 157);
    assert_eq!(ra::RDATA_SLOT6_SITES, 130);
    assert_eq!(
        ra::RDATA_DWORD_SITES - ra::RDATA_SLOT6_SITES,
        27,
        "COL 回溯未达"
    );
    assert_eq!(ra::MODE_FAMILY_SITES, 8);
    assert_eq!((ra::WF_PAIR_SITES, ra::ROOT_READ_PAIR_SITES), (0, 0));
    assert_eq!(ga::REQUEST_SETTER_E8_CALLERS.len(), 6);
    assert_eq!(ga::REQUEST_SETTER_E8_CALLERS[0], 0x6f1f_423a);
    assert_eq!(ga::REQUEST_SETTER_E8_CALLERS[5], 0x6f37_c611);
    assert_eq!(ga::FN_REQUEST_SETTER_38C, 0x6f34_6440);
    assert_eq!(ga::EVENT_ARM_E8_CALLER, 0x6f26_6dfa);
    assert_eq!(ra::FN_SLOT6_WRAPPER, 0x6f09_ca30);
    assert_eq!(ra::FN_ROOT_SETTER, 0x6f09_c9f0);
    assert_eq!(ra::SITE_ROOT_WRITE, 0x6f09_ca06);
    assert_eq!(ra::ROOT_SETTER_E8_CALLER, 0x6f09_ca47);
}

// ===== 面二：初态面（wf 装配初态＝缺省） =====

#[test]
fn gate_assembled_initial_state() {
    let g = FrameHostGateState::default();
    assert_eq!(g, FrameHostGateState::assembled(), "缺省＝wf 装配初态");
    assert_eq!(g.wf_380_acc.to_bits(), 0, "[+0x380]=0");
    assert_eq!(g.wf_388_flag, 1, "[+0x388]=1 装配即置旗（0x6f35f353）");
    assert_eq!(g.wf_38c_req, 0, "[+0x38c]=0");
    assert_eq!(g.wf_390_async_clock.to_bits(), 0, "[+0x390]=0");
    assert_eq!((g.fixed_step_arms, g.reset_triples), (0, 0));
    assert!(g.journal().is_empty());
    // 链构造即装配态（走查状态缺省携带；未驱动帧 journal 空）。
    let (mut chain, _host) = armed_chain("gate_init");
    let g = chain.frame_host_gate().clone();
    assert_eq!(
        (
            g.wf_388_flag,
            g.wf_380_acc.to_bits(),
            g.wf_390_async_clock.to_bits(),
            g.wf_38c_req,
        ),
        (1, 0, 0, 0)
    );
    assert!(chain.frame_host_gate_journal().is_empty());
}

// ===== 面三：帧头双累加＋throttle_reset 同形对拍 =====

/// dt23c 暂存值源同一：+0x390 与 +0x380 逐帧同量累加；journal 两槽成对。
#[test]
fn head_double_accumulation_and_throttle_reset_isomorphism() {
    let mut g = FrameHostGateState::default();
    g.begin_frame();
    for dt in [0.5f32, 0.25, 0.125, 0.0] {
        let c = g.head_advance_clock_390(dt);
        let a = g.head_advance_acc_380(dt);
        assert_eq!(c.to_bits(), a.to_bits(), "两槽同一 dt23c 值源（dt={dt}）");
    }
    assert_eq!(
        g.wf_390_async_clock.to_bits(),
        0x3f60_0000,
        "0.5+0.25+0.125=0.875 位型"
    );
    assert_eq!(g.wf_380_acc.to_bits(), 0x3f60_0000);
    let j = g.journal().to_vec();
    assert_eq!(j.len(), 8, "每次累加一条 journal（两槽×4）");
    for (i, pair) in j.chunks(2).enumerate() {
        let Clock390Advanced { dt23c, after: c } = pair[0] else {
            panic!("奇数位应为 Clock390Advanced")
        };
        let Acc380Advanced {
            dt23c: dt2,
            after: a,
        } = pair[1]
        else {
            panic!("偶数位应为 Acc380Advanced")
        };
        assert_eq!(dt23c.to_bits(), dt2.to_bits());
        assert_eq!(c.to_bits(), a.to_bits(), "第 {} 步两槽同步", i + 1);
    }
    // addss 位型细节：+0.0 加 -0.0 保持 +0.0（IEEE 最近偶数舍入）。
    let mut z = FrameHostGateState::default();
    z.head_advance_clock_390(-0.0);
    assert_eq!(z.wf_390_async_clock.to_bits(), 0, "(+0.0)+(-0.0)=+0.0");
    // 与 game_input 侧 throttle_reset（`acc += step; step = 0`）逐步同形。
    let mut w = WorldFrameInputState::default();
    let mut iso = FrameHostGateState::default();
    for step in [0.03f32, 0.06, 0.4, 0.125, 0.0] {
        w.throttle_step = step;
        worldframe::throttle_reset(&mut w);
        iso.head_advance_clock_390(step);
        assert_eq!(
            w.throttle_acc.to_bits(),
            iso.wf_390_async_clock.to_bits(),
            "[wf+0x390] 双承载同形（step={step}）"
        );
    }
}

// ===== 面四：⑥ 严格 >3.0f 极性 =====

#[test]
fn flag_arm_strict_greater_polarity() {
    // 位型向量（期望＝整数域判别 comiss_gt）。
    for bits in [
        0x4040_0000u32, // 3.0
        0x4040_0001,    // nextUp(3.0)
        0x403f_ffff,    // prevDown(3.0)
        0x0000_0000,    // +0.0
        0x8000_0000,    // -0.0
        0xc040_0000,    // -3.0
        0x7f80_0000,    // +inf
        0xff80_0000,    // -inf
        0x7fc0_0000,    // qNaN
        0xffc0_0000,    // -NaN
        0x4049_999a,    // 3.2
        0x3f00_0000,    // 0.5
    ] {
        let mut g = FrameHostGateState::assembled();
        g.wf_388_flag = 0;
        g.wf_380_acc = f32::from_bits(bits);
        g.begin_frame();
        let expected = comiss_gt(bits, ga::THREE_SEC_F_BITS);
        assert_eq!(g.flag_arm(), expected, "acc 位型 0x{bits:08x}");
        assert_eq!(
            g.wf_388_flag,
            u32::from(expected),
            "置旗＝写 1，不置＝保持 0"
        );
        assert_eq!(
            g.journal().len(),
            1,
            "⑥ 每次一条 journal（acc 位型 0x{bits:08x}）"
        );
        let FlagArm { acc_380, set } = g.journal()[0] else {
            panic!("应为 FlagArm")
        };
        assert_eq!(acc_380.to_bits(), bits, "journal 记读数位型（NaN 按位比）");
        assert_eq!(set, expected);
        // 已置旗不覆盖（同值直写 1）。
        g.wf_388_flag = 1;
        g.begin_frame();
        g.flag_arm();
        assert_eq!(g.wf_388_flag, 1, "旗已置＝同值直写");
    }
    // 逐帧累加到位：3×1.0 恰 3.0 不置（严格 >）；第 4 帧过阈置旗。
    let mut g = FrameHostGateState::assembled();
    g.wf_388_flag = 0;
    for _ in 0..3 {
        g.head_advance_acc_380(1.0);
        g.flag_arm();
    }
    assert_eq!(g.wf_388_flag, 0, "3×1.0=3.0 恰阈不置（jbe）");
    g.head_advance_acc_380(1.0);
    assert!(g.flag_arm());
    assert_eq!(g.wf_388_flag, 1, "4×1.0=4.0>3.0 置旗");
}

// ===== 面五：⑧ 定步臂门＋环境总推进体 5.0f =====

#[test]
fn fixed_step_arm_gate_and_env_advance_without_texttag() {
    // 纯核门读：请求在则臂开（不在本站清）；批同步消费后闭。
    let mut g = FrameHostGateState::assembled();
    g.wf_388_flag = 0;
    g.begin_frame();
    assert!(!g.fixed_step_arm());
    assert!(g.journal().is_empty(), "门关无 journal");
    assert!(g.set_request_38c(2.0, 1.0), "和>阈 置请求");
    assert!(g.fixed_step_arm());
    assert_eq!(g.wf_38c_req, 1, "⑧ 不清请求（清零站在 ⑩）");
    assert!(g.fixed_step_arm(), "请求未消费＝每帧门开");
    assert_eq!(g.fixed_step_arms, 2);
    assert_eq!(g.journal(), &[FixedStepArm, FixedStepArm]);
    assert_eq!(g.batch_sync_arms(), (false, true), "旗 0／请求 1→消费清零");
    assert_eq!(g.wf_38c_req, 0);
    assert!(!g.fixed_step_arm());
    assert_eq!(g.fixed_step_arms, 2, "消费后门关不计数");

    // 链级：请求置位帧 ⑧ 环境总推进体按 5.0f 推进（贴花链→闪电），池₁ TextTag
    // （⑭ 独立站 dt=[+0x238]）不入本支；对照链（无请求）只走 ⑬→⑭ 的 idle dt。
    let (mut a, mut host_a) = armed_chain("fxd_a");
    install_empty_lane(&mut a);
    let (tt_a, lt_a, ub_a) = seed_fx_observables(&mut a);
    assert!(a.frame_host_gate().set_request_38c(1.0, 0.5));
    let (mut b, mut host_b) = armed_chain("fxd_b");
    install_empty_lane(&mut b);
    let (tt_b, lt_b, ub_b) = seed_fx_observables(&mut b);

    a.frame(&mut host_a, 30).expect("请求帧");
    b.frame(&mut host_b, 30).expect("对照帧");

    let dt = idle_dt_15ms();
    let fxa = a.script_exec_mut().unwrap().core.fx_env();
    let fxb = b.script_exec_mut().unwrap().core.fx_env();
    assert_eq!(
        fxa.texttags.get(tt_a).unwrap().age.to_bits(),
        fxb.texttags.get(tt_b).unwrap().age.to_bits(),
        "池₁ TextTag 两链同额（5.0f 不入）"
    );
    assert_eq!(fxa.texttags.get(tt_a).unwrap().age.to_bits(), dt.to_bits());
    assert_eq!(
        fxa.lightning.get(lt_a).unwrap().uv_phase.to_bits(),
        uv_phase_step(dt, uv_phase_step(FIXED_STEP_5F, 0.0)).to_bits(),
        "闪电：5.0f 先行再 idle dt"
    );
    assert_eq!(
        fxb.lightning.get(lt_b).unwrap().uv_phase.to_bits(),
        uv_phase_step(dt, 0.0).to_bits(),
        "对照：仅 idle dt"
    );
    // 贴花：定步 5.0f＝trunc(5.0×256)=1280 tick，再 ⑬ idle dt 3 tick——birth=60.0s
    // 仍在相位 0，读数＝纯推进量 1283；对照链只有 idle dt（3 tick）。
    let ua = fxa.image_splat.ubersplat(ub_a).unwrap();
    assert_eq!(
        (ua.phase_4c, ua.phase_start_tick),
        (0, uber_tick(FIXED_STEP_5F) + uber_tick(dt))
    );
    let ub = fxb.image_splat.ubersplat(ub_b).unwrap();
    assert_eq!((ub.phase_4c, ub.phase_start_tick), (0, uber_tick(dt)));
    assert_eq!(uber_tick(FIXED_STEP_5F), 1280);

    // 请求消费（⑩）＋journal 站序（⑥→⑧→⑩；⑱ 因装配旗触发）。
    let p30 = async_payload(30);
    let g = a.frame_host_gate().clone();
    assert_eq!((g.wf_38c_req, g.fixed_step_arms), (0, 1));
    assert_eq!(
        g.journal(),
        &[
            Clock390Advanced {
                dt23c: p30,
                after: p30,
            },
            Acc380Advanced {
                dt23c: p30,
                after: p30,
            },
            FlagArm {
                acc_380: p30,
                set: false,
            },
            FixedStepArm,
            BatchSyncArms {
                flag_arm: true,
                request_consumed: true,
            },
            ResetTriple {
                acc_380_before: p30,
                accum_384_before: p30,
            },
        ]
    );
    // 下一帧无请求：定步臂不再触发，TextTag 照常 +idle dt。
    a.frame(&mut host_a, 60).expect("帧 2");
    assert!(!a.frame_host_gate_journal().contains(&FixedStepArm));
    assert_eq!(a.frame_host_gate().fixed_step_arms, 1);
    let age2 = dt + dt;
    assert_eq!(
        a.script_exec_mut()
            .unwrap()
            .core
            .fx_env()
            .texttags
            .get(tt_a)
            .unwrap()
            .age
            .to_bits(),
        age2.to_bits()
    );
}

// ===== 面六：⑩ 两臂门（旗读门只读／请求消费即清） =====

#[test]
fn batch_sync_arms_flag_read_and_request_consume() {
    let mut g = FrameHostGateState::assembled(); // 装配旗=1
    g.set_request_38c(2.0, 1.0); // 请求=1
    g.begin_frame();
    assert_eq!(g.batch_sync_arms(), (true, true));
    assert_eq!(
        (g.wf_388_flag, g.wf_38c_req),
        (1, 0),
        "旗读门只读（体内零写站）；请求消费即清（0x6f369123）"
    );
    assert_eq!(
        g.journal(),
        &[BatchSyncArms {
            flag_arm: true,
            request_consumed: true
        }]
    );
    assert_eq!(g.batch_sync_arms(), (true, false), "请求已清＝不重复消费");
    g.wf_388_flag = 0;
    assert_eq!(g.batch_sync_arms(), (false, false));
}

// ===== 面七：⑱ 复位三连（388/380/384） =====

#[test]
fn reset_triple_clears_flag_acc_and_deposit_accum() {
    let mut u = IdleUi::default();
    for _ in 0..2 {
        u.on_async_idle(1.25, false, 0);
    }
    assert_eq!(u.period_accum_384.to_bits(), 2.5f32.to_bits());
    let mut g = FrameHostGateState::assembled();
    g.wf_380_acc = 3.5;
    g.begin_frame();
    assert!(g.reset_triple_if_flagged(&mut u));
    assert_eq!(
        (g.wf_388_flag, g.wf_380_acc.to_bits(), g.reset_triples),
        (0, 0, 1)
    );
    assert_eq!(u.period_accum_384.to_bits(), 0, "0x6f368944 [+0x384]=0");
    assert_eq!(u.three_sec_callbacks, 0, "⑱ 清零不触发 deposit 回调");
    assert_eq!(
        g.journal(),
        &[ResetTriple {
            acc_380_before: 3.5,
            accum_384_before: 2.5
        }]
    );
    assert!(!g.reset_triple_if_flagged(&mut u), "旗已清＝je 跳过");
    u.on_async_idle(0.75, false, 0);
    g.wf_380_acc = 9.0;
    assert!(!g.reset_triple_if_flagged(&mut u), "旗 0＝三槽不动");
    assert_eq!(
        (
            g.wf_380_acc.to_bits(),
            u.period_accum_384.to_bits(),
            g.reset_triples
        ),
        (9.0f32.to_bits(), 0.75f32.to_bits(), 1)
    );
}

// ===== 面八：FUN_6f346440 置位链（软浮和 vs 全局阈 comiss+jbe） =====

#[test]
fn request_setter_comiss_threshold_polarity() {
    const T: u32 = 0x4040_0000; // 阈取 3.0f 位型作向量（阈本身＝显式输入）
    for (sum_bits, thr_bits) in [
        (T, T),
        (T + 1, T),
        (T - 1, T),
        (0x7fc0_0000, T), // NaN 和
        (T, 0x7fc0_0000), // NaN 阈
        (0x0000_0000, T),
        (0x8000_0000, T),
        (0x4049_999a, T), // 3.2
        (0x7f80_0000, T), // +inf
        (0xc040_0000, T), // -3.0
    ] {
        let mut g = FrameHostGateState::assembled();
        g.wf_38c_req = 0;
        let expected = comiss_gt(sum_bits, thr_bits);
        assert_eq!(
            g.set_request_38c(f32::from_bits(sum_bits), f32::from_bits(thr_bits)),
            expected,
            "和 0x{sum_bits:08x} 阈 0x{thr_bits:08x}"
        );
        assert_eq!(
            g.wf_38c_req,
            u32::from(expected),
            "过门写 1／jbe 不置保持 0"
        );
    }
    // 已置请求不被 jbe 支清除。
    let mut g = FrameHostGateState::assembled();
    g.wf_38c_req = 1;
    assert!(!g.set_request_38c(0.0, 5.0));
    assert_eq!(g.wf_38c_req, 1);
}

// ===== 面九：事件臂置旗（caller 唯一）＋死码 setter 登记 =====

#[test]
fn event_arm_sets_flag_and_dead_setter_anchor() {
    let mut g = FrameHostGateState::assembled();
    g.reset_triple_if_flagged(&mut IdleUi::default());
    assert_eq!(g.wf_388_flag, 0);
    g.begin_frame();
    g.event_arm_set_flag_388();
    assert_eq!(g.wf_388_flag, 1, "FUN_6f359470 [+0x388]=1 @0x6f359492");
    g.event_arm_set_flag_388();
    assert_eq!(g.wf_388_flag, 1, "幂等（直写 1）");
    assert!(
        g.journal().is_empty(),
        "事件臂＝显式置旗站，不入帧内 journal"
    );
    assert_eq!(ga::EVENT_ARM_E8_CALLER, 0x6f26_6dfa);
    assert_eq!(ga::FN_EVENT_BODY, 0x6f26_6d70);
    assert_eq!(ga::CEVENT_VT, 0x6f95_2160);
    assert_eq!(ga::FN_FLAG_SETTER_DEAD_388, 0x6f35_93f0);
    assert_eq!(ga::FN_FLAG_SETTER_EVENT_ARM, 0x6f35_9470);
    // 置旗后下一派发帧 ⑱ 复位（事件臂旗与 ⑥ 旗同槽同复位路径）。
    let (mut chain, mut host) = armed_chain("evt_arm");
    chain.frame(&mut host, 500).expect("装配旗帧");
    assert_eq!(chain.frame_host_gate().wf_388_flag, 0);
    chain.frame_host_gate().event_arm_set_flag_388();
    chain.frame(&mut host, 1000).expect("事件臂旗帧");
    let g = chain.frame_host_gate().clone();
    assert_eq!(
        (g.wf_388_flag, g.wf_380_acc.to_bits(), g.reset_triples),
        (0, 0, 2)
    );
    assert_eq!(chain.hud_face().idle.period_accum_384.to_bits(), 0);
    assert!(matches!(g.journal().last(), Some(ResetTriple { .. })));
}

// ===== 面十：slot10 节流读者＋拾取内层清零 =====

#[test]
fn slot10_throttle_reader_and_pick_inner_clear() {
    let mut g = FrameHostGateState::assembled();
    // (钟位型, [wf+0x1c4]) → 门开；期望逐条手推（jb：<0.12 才跳过，NaN 无序亦跳）。
    for (bits, f1c4, expect) in [
        (0x0000_0000u32, 0u32, false),
        (0x3df5_c28e, 0, false), // prevDown(0.12)
        (0x3df5_c28f, 0, true),  // 0.12 等值放行
        (0x3df5_c290, 0, true),
        (0x3f00_0000, 0, true),  // 0.5
        (0x7fc0_0000, 0, false), // NaN：CF=1→jb 取跳
        (0x0000_0000, 1, true),  // c4 标志支
    ] {
        g.wf_390_async_clock = f32::from_bits(bits);
        assert_eq!(
            g.slot10_throttle_open(f1c4),
            expect,
            "钟 0x{bits:08x} c4={f1c4}"
        );
        let mut w = WorldFrameInputState::default();
        w.f1c4 = f1c4;
        w.throttle_acc = f32::from_bits(bits);
        assert_eq!(
            g.slot10_throttle_open(f1c4),
            worldframe::world_pickup_gate(&w),
            "门谓词单源（game_input）"
        );
    }
    // 拾取内层清零站 0x6f36ed71：钟归零→门关。
    g.pick_inner_clear_clock_390();
    assert_eq!(g.wf_390_async_clock.to_bits(), 0, "[+0x390]=0");
    assert!(!g.slot10_throttle_open(0));
}

// ===== 面十一：deposit 侧核形锁定（IdleUi 既有模型面零改动） =====

#[test]
fn deposit_side_shape_lock_unchanged() {
    assert_eq!(
        THREE_SEC_THRESHOLD.to_bits(),
        ga::THREE_SEC_F_BITS,
        "3.0f 位型"
    );
    let mut u = IdleUi::default();
    for _ in 0..3 {
        let r = u.on_async_idle(1.0, false, 7);
        assert!(!r.three_sec_callback);
    }
    assert_eq!(
        u.period_accum_384.to_bits(),
        3.0f32.to_bits(),
        "3×1.0 恰 3.0"
    );
    let r = u.on_async_idle(0.0, false, 7);
    assert!(!r.three_sec_callback, "恰阈不回调（jbe＝严格 >）");
    assert_eq!(r.three_sec_arg_028, 0, "未触发＝实参零值");
    assert_eq!(u.period_accum_384.to_bits(), 3.0f32.to_bits());
    u.period_accum_384 = f32::from_bits(0x4040_0001);
    let r = u.on_async_idle(0.0, false, 0x1234);
    assert!(r.three_sec_callback, "nextUp(3.0) 回调");
    assert_eq!(r.three_sec_arg_028, 0x1234);
    assert_eq!(u.period_accum_384.to_bits(), 0, "溢出复位 0x6f361816");
    assert_eq!(u.three_sec_callbacks, 1);
    u.period_accum_384 = f32::from_bits(0x7fc0_0000);
    let r = u.on_async_idle(0.5, false, 0);
    assert!(!r.three_sec_callback, "NaN 不回调");
    assert!(u.period_accum_384.is_nan());
}

// ===== 面十二：链级 e2e（装配旗首帧 ⑱→稳态严格 > 过阈帧 ⑥→⑱） =====

#[test]
fn chain_level_assembly_flag_first_frame_and_steady_overflow() {
    let (mut chain, mut host) = armed_chain("e2e");
    install_empty_lane(&mut chain);
    let half = async_payload(500);
    assert_eq!(
        half.to_bits(),
        0.5f32.to_bits(),
        "500ms 载荷恰 0.5（可精确表示）"
    );

    // 帧 1：装配旗=1→⑱ 复位三连（清旗/累加器/deposit 累加器）。
    chain.frame(&mut host, 500).expect("帧 1");
    let g = chain.frame_host_gate().clone();
    assert_eq!(
        (
            g.wf_388_flag,
            g.wf_380_acc.to_bits(),
            g.wf_390_async_clock.to_bits()
        ),
        (0, 0, half.to_bits())
    );
    assert_eq!(g.reset_triples, 1);
    assert_eq!(
        chain.hud_face().idle.period_accum_384.to_bits(),
        0,
        "⑱ 清 deposit 累加器"
    );
    assert_eq!(chain.hud_face().idle.three_sec_callbacks, 0);
    assert_eq!(
        g.journal(),
        &[
            Clock390Advanced {
                dt23c: half,
                after: half
            },
            Acc380Advanced {
                dt23c: half,
                after: half
            },
            FlagArm {
                acc_380: half,
                set: false
            },
            BatchSyncArms {
                flag_arm: true,
                request_consumed: false
            },
            ResetTriple {
                acc_380_before: half,
                accum_384_before: half
            },
        ]
    );

    // 帧 2..7：两侧同量累加（帧 7 恰 3.0＝严格 > 不过阈）。
    for i in 2..=7u32 {
        chain.frame(&mut host, (i * 500) as i32).expect("累加帧");
        let acc = ((i - 1) as f32) * 0.5;
        let g = chain.frame_host_gate().clone();
        assert_eq!(g.wf_380_acc.to_bits(), acc.to_bits(), "帧 {i} [+0x380]");
        assert_eq!(g.wf_390_async_clock.to_bits(), ((i as f32) * 0.5).to_bits());
        assert_eq!(g.wf_388_flag, 0);
        assert_eq!(g.reset_triples, 1);
        assert_eq!(
            chain.hud_face().idle.period_accum_384.to_bits(),
            acc.to_bits()
        );
        assert_eq!(chain.hud_face().idle.three_sec_callbacks, 0);
    }
    assert_eq!(
        chain.frame_host_gate_journal(),
        &[
            Clock390Advanced {
                dt23c: half,
                after: 3.5
            },
            Acc380Advanced {
                dt23c: half,
                after: 3.0
            },
            FlagArm {
                acc_380: 3.0,
                set: false
            },
            BatchSyncArms {
                flag_arm: false,
                request_consumed: false
            }
        ],
        "帧 7：6×0.5=3.0 恰阈——两侧均不过"
    );

    // 帧 8：两侧同帧过阈——deposit 先溢出（回调+复位），帧宿主 ⑥ 置旗→⑱。
    chain.frame(&mut host, 4000).expect("过阈帧");
    let g = chain.frame_host_gate().clone();
    assert_eq!(
        (g.wf_388_flag, g.wf_380_acc.to_bits(), g.reset_triples),
        (0, 0, 2)
    );
    assert_eq!(
        chain.hud_face().idle.three_sec_callbacks,
        1,
        "deposit 溢出回调一次"
    );
    assert_eq!(chain.hud_face().idle.period_accum_384.to_bits(), 0);
    assert_eq!(
        g.journal(),
        &[
            Clock390Advanced {
                dt23c: half,
                after: 4.0
            },
            Acc380Advanced {
                dt23c: half,
                after: 3.5
            },
            FlagArm {
                acc_380: 3.5,
                set: true
            },
            BatchSyncArms {
                flag_arm: true,
                request_consumed: false
            },
            ResetTriple {
                acc_380_before: 3.5,
                accum_384_before: 0.0
            }
        ],
        "deposit 先溢出复位→⑱ 读到 0"
    );

    // 帧 9..15：第二周期；帧 15 再过阈。
    for i in 9..=15u32 {
        chain
            .frame(&mut host, (i * 500) as i32)
            .expect("第二周期帧");
        let over = i == 15;
        let acc = if over { 0.0 } else { ((i - 8) as f32) * 0.5 };
        let g = chain.frame_host_gate().clone();
        assert_eq!(g.wf_380_acc.to_bits(), acc.to_bits(), "帧 {i} [+0x380]");
        assert_eq!(
            chain.hud_face().idle.period_accum_384.to_bits(),
            acc.to_bits()
        );
        assert_eq!(
            chain.hud_face().idle.three_sec_callbacks,
            u32::from(over) + 1
        );
        assert_eq!(g.reset_triples, if over { 3 } else { 2 });
    }
    // 帧 16：新周期起点。
    chain.frame(&mut host, 8000).expect("帧 16");
    let g = chain.frame_host_gate().clone();
    assert_eq!(
        (
            g.wf_388_flag,
            g.wf_380_acc.to_bits(),
            g.wf_390_async_clock.to_bits()
        ),
        (0, 0.5f32.to_bits(), 8.0f32.to_bits())
    );
    assert_eq!(
        chain.hud_face().idle.period_accum_384.to_bits(),
        0.5f32.to_bits()
    );
    assert_eq!(chain.hud_face().idle.three_sec_callbacks, 2);
    assert_eq!(g.fixed_step_arms, 0, "全程无请求＝定步臂零触发");
}

// ===== 面十三：链级门关帧四槽不动＋无车道帧 ⑩ 不达 =====

#[test]
fn chain_level_gate_closed_frames_keep_slots_and_no_lane_skips_batch() {
    let (mut chain, mut host) = armed_chain("gate_closed");
    let half = async_payload(500);
    assert_eq!(half.to_bits(), 0.5f32.to_bits(), "500ms 载荷恰 0.5");
    chain.frame_walk_state().root.flags_b0 = WALK_FLAG_STATE_MASK | WALK_FLAG_LATCH;
    chain.frame_host_gate().set_request_38c(1.0, 0.5);

    // 门关帧 1–2：帧宿主体不达＝四槽不动、journal 空、dt23c 留存。
    chain.frame(&mut host, 500).expect("门关帧 1");
    chain.frame(&mut host, 1000).expect("门关帧 2");
    let g = chain.frame_host_gate().clone();
    assert_eq!(
        (
            g.wf_388_flag,
            g.wf_380_acc.to_bits(),
            g.wf_390_async_clock.to_bits(),
            g.wf_38c_req,
        ),
        (1, 0, 0, 1),
        "门关帧四槽不动（装配旗/请求保持）"
    );
    assert!(g.journal().is_empty(), "门关帧不走查＝journal 空");
    assert_eq!(
        chain.hud_face().idle.async_secs_23c.to_bits(),
        1.0f32.to_bits(),
        "dt23c 留存"
    );

    // 恢复派发帧 3：追溯取走 1.5（留存 1.0＋本帧 0.5）双槽累加；无车道＝⑩ 不达
    // （请求不被消费、无 BatchSyncArms 事件），⑥/⑱/⑧ 门读照跑。
    chain.frame_walk_state().root.flags_b0 = WALKER_ROOT_FLAGS_CONVENTION;
    chain.frame(&mut host, 1500).expect("派发帧 3");
    let g = chain.frame_host_gate().clone();
    assert_eq!(chain.hud_face().idle.async_secs_23c.to_bits(), 0);
    assert_eq!(g.wf_390_async_clock.to_bits(), 1.5f32.to_bits());
    assert_eq!(g.reset_triples, 1);
    assert_eq!(g.wf_38c_req, 1, "无车道＝FUN_6f368e90 不达，请求不消费");
    assert_eq!(g.fixed_step_arms, 1, "⑧ 门读无车道分支");
    assert_eq!(
        g.journal(),
        &[
            Clock390Advanced {
                dt23c: 1.5,
                after: 1.5
            },
            Acc380Advanced {
                dt23c: 1.5,
                after: 1.5
            },
            FlagArm {
                acc_380: 1.5,
                set: false
            },
            FixedStepArm,
            ResetTriple {
                acc_380_before: 1.5,
                accum_384_before: 1.5
            },
        ]
    );
    assert_eq!((g.wf_388_flag, g.wf_380_acc.to_bits()), (0, 0));
    assert_eq!(chain.hud_face().idle.period_accum_384.to_bits(), 0);
}
