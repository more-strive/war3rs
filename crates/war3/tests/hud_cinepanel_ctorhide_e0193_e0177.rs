//! HUD CinematicPanel ctor 期隐藏公开契约与真档字节锚套件（2026-12-12
//! WORLD-BLANK 定因窗；零 REA job——字节面直读 Game.dll＋行为面消费在库证据）。
//!
//! 权威面：
//! - `docs/evidence/e0193.md` 事实B（CGameUI ctor 直建表；CinematicPanel
//!   建帧站 0x6f34b3aa＝`FUN_6f0909c0` 按名建帧、名串 0x6f98b618）；
//! - `docs/evidence/e0177.md` 极性定谳（`vt+0xd0`=CFrame 槽52 隐藏、
//!   `vt+0xd4`=槽53 显示）；
//! - `evidence/summaries/hud-cinepanel-ctorhide.txt`（14/14 PASS 双跑同哈希
//!   `5bab3712…25c3c`：A 身份/B 建帧→隐藏字节链/C 线性解码零分支零门/
//!   D ctor 体 vt+0xd0·vt+0xd4 普查/E CinematicPanel.fdf 生效档语料面）；
//!   模型来源＝`evidence/parsers/probe_hud_cinepanel_ctorhide.py`；
//! - 产品承载＝`hudframes::CGAMEUI_CTOR_HIDE`（权威表）＋`game_hud::
//!   FIRST_FRAME_CTOR_HIDDEN`（发射集交集投影，模块单测互证）。
//!
//! 钉值机械引用：字节期望值机械摘自摘要 B/C 节，不取自本实现输出。

mod common;

use std::path::Path;

use common::sha256;
use war3::game_hud::{HudAssetContext, HudRuntime};
use war3::pe::PeImage;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const EVIDENCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../evidence");
const DOTA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/DotA v6.83d.w3x"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const SUMMARY_SHA256: &str = "5bab371208c9270ffd4688d21d85af545bd873f46c79a52b33dfdbb8ad625c3c";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn sha256_lf(bytes: &[u8]) -> String {
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    hex(&sha256(&lf))
}

/// 摘要身份钉：`--write/--check` 双跑逐字节同哈希（LF 归一）。
#[test]
fn summary_identity_pin() {
    let p = Path::new(EVIDENCE).join("summaries/hud-cinepanel-ctorhide.txt");
    let raw = std::fs::read(&p).unwrap_or_else(|e| panic!("读 {p:?}: {e}"));
    assert_eq!(sha256_lf(&raw), SUMMARY_SHA256, "摘要 LF 归一 sha256");
    let text = String::from_utf8(raw).expect("utf8");
    assert!(
        text.contains("合计 PASS=14 FAIL=0 SKIP=0"),
        "摘要合计行（14/14 PASS）"
    );
    for tok in [
        "b918b6986f",
        "e81156d4ff",
        "898700040000",
        "8b8f000400008b01ff90d0000000",
    ] {
        assert!(text.contains(tok), "摘要字节链 token {tok}");
    }
}

/// ctor 建帧→隐藏字节链（摘要 A/B/C 节钉值；Game.dll sha 门）。
#[test]
fn ctor_build_then_hide_byte_anchors() {
    let dll_path = Path::new(CORPUS).join("Game.dll");
    let raw = std::fs::read(&dll_path).expect("read Game.dll");
    assert_eq!(hex(&sha256(&raw)), GAME_DLL_SHA256, "基准哈希（档头）");
    let pe = PeImage::parse(&raw).expect("parse Game.dll");
    let read_at = |va: u32, n: usize| -> Vec<u8> {
        let rva = pe
            .va_to_rva(va)
            .unwrap_or_else(|| panic!("VA {va:#x} below image base"));
        pe.read(rva, n)
            .unwrap_or_else(|| panic!("RVA {rva:#x} unmapped"))
            .to_vec()
    };
    // B1 名串（CinematicPanel NUL 终止）。
    assert_eq!(read_at(0x6f98_b618, 15), b"CinematicPanel\0", "名串");
    // B2 mov ecx,0x6f98b618。
    assert_eq!(
        read_at(0x6f34_b3a5, 5),
        [0xb9, 0x18, 0xb6, 0x98, 0x6f],
        "mov ecx,名串"
    );
    // B3 call 按名建帧 FUN_6f0909c0（E8 rel32 机械解码目标）。
    let call = read_at(0x6f34_b3aa, 5);
    assert_eq!(call[0], 0xe8, "E8 操作码");
    let rel = i32::from_le_bytes([call[1], call[2], call[3], call[4]]);
    assert_eq!(
        0x6f34_b3aau32.wrapping_add(5).wrapping_add_signed(rel),
        0x6f09_09c0,
        "call 目标=FUN_6f0909c0（按名建帧）"
    );
    // B4 mov [edi+0x400],eax（slot 0x100 dword 索引）。
    assert_eq!(
        read_at(0x6f34_b3b4, 6),
        [0x89, 0x87, 0x00, 0x04, 0x00, 0x00],
        "mov [edi+0x400],eax"
    );
    // B5 隐藏站三指令链：读槽→读虚表→call [eax+0xd0]（E-0177 极性=隐藏）。
    assert_eq!(
        read_at(0x6f34_b3e8, 14),
        [
            0x8b, 0x8f, 0x00, 0x04, 0x00, 0x00, // mov ecx,[edi+0x400]
            0x8b, 0x01, // mov eax,[ecx]
            0xff, 0x90, 0xd0, 0x00, 0x00, 0x00, // call dword ptr [eax+0xd0]
        ],
        "vt+0xd0 隐藏站（0x6f34b3f0）"
    );
    // 产品权威表行与字节链同源（slot/name/hide_site join）。
    let row = &war3::hudframes::CGAMEUI_CTOR_HIDE[0];
    assert_eq!(row.slot, 0x100);
    assert_eq!(row.name, "CinematicPanel");
    assert_eq!(row.hide_site, 0x6f34_b3f0);
}

/// 产品行为面：bind ⇒ ctor 隐藏态（首帧零 quad）→显式显示（vt+0xd4 语义）
/// ⇒ 18 quads/4 纹理 → 显式隐藏 ⇒ 逐位回基线。
#[test]
fn product_bind_hidden_show_hide_cycle() {
    let map = Path::new(DOTA);
    assert!(map.exists(), "缺基准语料 DotA v6.83d.w3x");
    let session = match war3::game_session::LoadSession::new(
        map,
        war3::game_session::LoadPolicy {
            base_files: &["war3map.w3i"],
        },
    )
    .run()
    {
        war3::game_session::StartOutcome::Started(s) => s,
        other => panic!("DotA 会话链应 Started：{other:?}"),
    };
    let mut rt = HudRuntime::bind(&session, HudAssetContext::new(CORPUS)).expect("HUD 绑定");
    let (base_list, base_stats) = rt.first_frame();
    assert_eq!(
        base_stats.ctor_hidden,
        vec!["CinematicPanel"],
        "ctor 隐藏成员（FIRST_FRAME_CTOR_HIDDEN）"
    );
    assert!(!rt.cinematic_panel_visible(), "隐藏位在身（flags_c 位0）");
    assert_eq!(
        base_stats.quads, 12,
        "首帧 quad（CAM-CONSOLE 控制台基线 12；面板九宫不发射——WORLD-BLANK 定因照旧）"
    );
    assert_eq!(base_list.textures.len(), 7, "首帧纹理=控制台 7 键");
    // 显式显示输入面（产品路径零调用点——触发源未取证；结构验收）。
    rt.apply_cinematic_visibility(true);
    let (shown_list, shown_stats) = rt.first_frame();
    assert!(rt.cinematic_panel_visible());
    assert_eq!(
        shown_stats.quads, 30,
        "控制台基线 12+2×9 九宫（E-0223 CornerSize 勘误；CAM-CONSOLE 勘正）"
    );
    assert_eq!(shown_list.quads.len(), 30);
    assert_eq!(shown_list.textures.len(), 11, "控制台 7 键+四裸名皮肤键");
    // 显式隐藏 ⇒ 逐位回基线。
    rt.apply_cinematic_visibility(false);
    let (back_list, back_stats) = rt.first_frame();
    assert_eq!(back_list, base_list, "隐藏恢复逐位同基线");
    assert_eq!(back_stats, base_stats);
}
