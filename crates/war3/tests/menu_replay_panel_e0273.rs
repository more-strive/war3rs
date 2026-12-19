//! E-0273 增补·MENU-MAPLIST10-EV（menu 台账 R512）×增补·MENU-MAPLIST11-EV（R515）
//! 消费刀集成回归（2026-12-20 MENU-REPLAYPANEL-W·menu 台账 R516）：CReplayPanel
//! 帧建主体消费面模型层（`glue::gameui::replay_panel`）三方对拍。
//!
//! 权威契约：
//! - `docs/evidence/e0273.md` 增补·MENU-MAPLIST10-EV（slot9 帧建主体八段语义·勘正两笔）
//!   ＋增补·MENU-MAPLIST11-EV（slot9 钩调用契约＋创建路径＋观察者九臂＋分态贴图原语＋
//!   覆写全表）。
//! - 验收入口（R515 可写刀行）＝`probe_menu_maplist10_ev.py`／`probe_menu_maplist11_ev.py`
//!   复跑对拍——本套件消费其确定性摘要与探针钉值（机械源），不凭转写值落码。
//!
//! 期望值源＝摘要件 `evidence/summaries/menu-maplist10-ev.txt`（488/488）／
//! `menu-maplist11-ev.txt`（376/376）＋探针身份钉＋Game.dll 字节直读复算。
//! 钉值机械引用／模型逐句转录；消费窗零 REA job。
//!
//! 语料门：`testdata/WarcraftIIIFrozenThrone` 缺失＝skip-with-reason。

#![allow(dead_code)]

mod common;

use common::sha256;
use std::path::Path;
use war3::glue::gameui::replay_panel as rp;
use war3::pe::PeImage;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const EVIDENCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../evidence");
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

/// 摘要身份钉（LF 归一 sha256＝e0273.md 两节登记值）。
const SUMMARY10: &str = "summaries/menu-maplist10-ev.txt";
const SUMMARY10_SHA256: &str = "08f6f7724bc7e9b5d5f6f6f79407b6fee8d731d94b591f8831c7563376fac097";
const SUMMARY11: &str = "summaries/menu-maplist11-ev.txt";
const SUMMARY11_SHA256: &str = "50bb933bbe9c44bdee7df21f2ab33a977f7723b33f0b330b76f81c0d877230a3";
/// 探针身份钉（e0273.md 两节登记值）。
const PROBE10: &str = "parsers/probe_menu_maplist10_ev.py";
const PROBE10_SHA256: &str = "43b8211045a3fc9dbd6f47a7f08f685a3ec466d7d17c8ddec0dd1a1100a71b2e";
const PROBE11: &str = "parsers/probe_menu_maplist11_ev.py";
const PROBE11_SHA256: &str = "e42c1df3f52865c67a85fc97dfceef2c61a0ab1a3c8b950a4f9041572e06bcdd";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_lf(b: &[u8]) -> String {
    let mut lf = b.to_vec();
    lf.retain(|&c| c != b'\r');
    hex(&sha256(&lf))
}

fn read(rel: &str) -> Vec<u8> {
    let p = Path::new(EVIDENCE).join(rel);
    std::fs::read(&p)
        .unwrap_or_else(|e| panic!("证据件缺失（语料门不静默绿）：{} — {}", p.display(), e))
}

fn read_text(rel: &str) -> String {
    String::from_utf8(read(rel)).expect("证据件 UTF-8")
}

fn corpus_present() -> bool {
    Path::new(INSTALL).join("Game.dll").is_file()
}

fn game_image() -> PeImage<'static> {
    let path = Path::new(INSTALL).join("Game.dll");
    let data = std::fs::read(&path).expect("Game.dll 读取失败");
    assert_eq!(hex(&sha256(&data)), GAME_DLL_SHA256, "Game.dll 身份门");
    let leaked: &'static [u8] = Box::leak(data.into_boxed_slice());
    PeImage::parse(leaked).expect("PE 解析")
}

fn read_at(image: &PeImage<'_>, va: u32, len: usize) -> Vec<u8> {
    let rva = image
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#x} 无映射"));
    image
        .read(rva, len)
        .unwrap_or_else(|| panic!("读 {va:#x}+{len} 失败"))
        .to_vec()
}

// ─────────────────────────
// S1 摘要/探针身份钉（验收入口母本）
// ─────────────────────────

#[test]
fn s1_summary_and_probe_identity_pins() {
    assert_eq!(
        sha256_lf(&read(SUMMARY10)),
        SUMMARY10_SHA256,
        "摘要身份钉 {SUMMARY10}"
    );
    assert_eq!(
        sha256_lf(&read(SUMMARY11)),
        SUMMARY11_SHA256,
        "摘要身份钉 {SUMMARY11}"
    );
    assert_eq!(
        sha256_lf(&read(PROBE10)),
        PROBE10_SHA256,
        "探针身份钉 {PROBE10}"
    );
    assert_eq!(
        sha256_lf(&read(PROBE11)),
        PROBE11_SHA256,
        "探针身份钉 {PROBE11}"
    );
    let s10 = read_text(SUMMARY10);
    let s11 = read_text(SUMMARY11);
    assert!(s10.contains("488"), "MAPLIST10 checks=488 行（验收入口）");
    assert!(s11.contains("376"), "MAPLIST11 checks=376 行（验收入口）");
}

// ─────────────────────────
// S2 Game.dll 字节锚（模型体身份复算）
// ─────────────────────────

#[test]
fn s2_body_sha_and_registry_and_stub_anchors() {
    if !corpus_present() {
        println!("SKIP menu_replay_panel_e0273 S2: corpus missing ({INSTALL})");
        return;
    }
    let image = game_image();
    // slot9 帧建主体 1278B sha。
    let slot9_len = (rp::SLOT9_BODY_END - rp::SLOT9_BODY) as usize;
    assert_eq!(slot9_len, 1278, "slot9 体字节数");
    let slot9 = read_at(&image, rp::SLOT9_BODY, slot9_len);
    assert_eq!(
        hex(&sha256(&slot9)),
        rp::SLOT9_BODY_SHA256,
        "slot9 体 sha256（MAPLIST10 钉）"
    );
    // 观察者分派体 368B sha。
    let obs_len = (rp::OBSERVER_DISPATCH_END - rp::OBSERVER_DISPATCH) as usize;
    assert_eq!(obs_len, 368, "观察者体字节数");
    let obs = read_at(&image, rp::OBSERVER_DISPATCH, obs_len);
    assert_eq!(
        hex(&sha256(&obs)),
        rp::OBSERVER_BODY_SHA256,
        "观察者体 sha256（MAPLIST11 钉）"
    );
    // 注册表条目三元组 {名指针, 工厂 fn, 0}。
    let entry = read_at(&image, rp::REGISTRY_ENTRY, 12);
    let dw: Vec<u32> = entry
        .chunks_exact(4)
        .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    assert_eq!(dw[0], rp::REGISTRY_NAME_PTR, "注册表名串指针");
    assert_eq!(dw[1], rp::FACTORY_WRAPPER, "注册表工厂 fn＝包装体");
    assert_eq!(dw[2], 0, "注册表尾域＝0");
    // 缺省桩 mov eax,1; ret 8 八字节。
    let stub = read_at(&image, rp::HOOK_DEFAULT_STUB, 8);
    assert_eq!(hex(&stub), "b801000000c20800", "CSimpleFrame::slot9 缺省桩");
    // ctor 站 E8 rel32 靶＝PANEL_CTOR。
    let call = read_at(&image, rp::PANEL_CTOR_CALL_SITE, 5);
    assert_eq!(call[0], 0xE8, "ctor 站首字节 E8");
    let rel = i32::from_le_bytes([call[1], call[2], call[3], call[4]]);
    let target = (rp::PANEL_CTOR_CALL_SITE + 5) as i64 + rel as i64;
    assert_eq!(
        target,
        rp::PANEL_CTOR as i64,
        "ctor 站 rel32 靶＝FUN_6f383b90"
    );
    // 钩检查站∈工厂体界（站字节非 cc 垫）。
    assert!(
        rp::HOOK_CALL_SITE >= rp::FRAME_FACTORY && rp::HOOK_CALL_SITE < rp::FRAME_FACTORY_END,
        "0x6f09084d∈工厂体界"
    );
    assert_ne!(read_at(&image, rp::HOOK_CALL_SITE, 1)[0], 0xCC, "钩站非垫");
    // 观察者跳表 9 dword 值域∈体界（臂段/派发段内）。
    let jt = read_at(&image, rp::OBSERVER_JUMP_TABLE, 36);
    for (i, c) in jt.chunks_exact(4).enumerate() {
        let v = u32::from_le_bytes([c[0], c[1], c[2], c[3]]);
        assert!(
            v >= rp::OBSERVER_DISPATCH && v < rp::OBSERVER_DISPATCH_END,
            "跳表[{i}]={v:#x} 越体界"
        );
    }
}

// ─────────────────────────
// S3 模型↔摘要文本对拍（needle 逐字自摘要行复制）
// ─────────────────────────

#[test]
fn s3_model_tokens_present_in_summaries() {
    let s10 = read_text(SUMMARY10);
    let s11 = read_text(SUMMARY11);
    // MAPLIST10：四钮参数表首尾行＋布点＋常量＋RTTI/缺省桩＋事件码族界。
    for needle in [
        "钮 0：行 105·事件码 0xe0064·[esi+0x134]·常态图标 ReplayPauseIcon@0x6f993c20",
        "钮 3：行 132·事件码 0xe0067·[esi+0x140]·常态图标 ReplayRestartIcon@0x6f993cf4",
        "REPLAY_TOOLTIP_RESTART@0x6f993d24",
        "0x6f0bd8a0(钮,锚6,面板,锚6,x=(float)k×0.0346f,y=0.003f,1)",
        "[0x6f956678]=0.001f",
        "[0x6f994e94]=0.0346f",
        "vtable 0x6f993b34 27 槽＝对 CSimpleFrame 基表 0x6f95c8a4 仅覆写 slot2/slot9",
        "CSimpleFrame::slot9 缺省＝0x6f0b9650 mov eax,1; ret 8（bool 钩）",
        "0xe0068 体内与 ctor 零引用",
        "ebx=[[0x6fbe4238]+0x34]{+0x10≠0 ∨ +0x14≠0}",
        "置态 0x6f0bbe10(框,ebx)／",
        "0x6f7c0480(&[esi+0x15c],0xe006b,obs,1,0.3f)",
    ] {
        assert!(s10.contains(needle), "MAPLIST10 needle 缺：{needle}");
    }
    // MAPLIST11：钩契约/工厂/注册表/九臂/分态贴图/覆写全表。
    for needle in [
        "体界＝[0x6f3a0660,0x6f3a07d0) 368B＝派发段 [0x6f3a0660,0x6f3a0698) 20 条＋臂段 [0x6f3a0698,0x6f3a07ac) 89 条＋跳表 9×dword [0x6f3a07ac,0x6f3a07d0)",
        "idx=[event+8]−0xe0064→(unsigned)idx>8→default→jmp [idx*4+0x6f3a07ac]",
        "FUN_6f3a5480(panel=观察者−0x124)＝暂停切换体 26 条",
        "call FUN_6f350070(this=CGameUI)＝加速直调包装 28 条·E8 恰 1（事件 0xa0084",
        "FUN_6f1c9940(game,0,1,1,1)（重开请求体",
        "0xe0068 → default（无动作返 1·零引用）",
        "槽=[panel+0x17c+4*idx]（12 槽表）",
        "'%02d:%02d:%02d\\n'",
        "FUN_6f3a7300(panel,1)＝迷雾开关切换体 52 条",
        "FUN_6f3a7490(panel)＝回放计时刷新体 82 条·E8 恰 1",
        "FUN_6f3a73b0(panel,1)＝相机开关切换体 26 条",
        "ecx=[this+0x158+4*state]（分态子帧）非空→0x6f0c11e0(子帧,名,0)",
        "CSimpleTexture ctor 0x6f0bfbd0(0,2,1)",
        "0x6f0bd750(贴图,钮,1) 锚点对装配",
        "0x6f0bbb40(钮,state,贴图) 存态",
        "CReplayPanel＝[0x6f397660,0x6f397b5e) ret_cc2 n=329",
    ] {
        assert!(s11.contains(needle), "MAPLIST11 needle 缺：{needle}");
    }
}

// ─────────────────────────
// S4 创建路径/工厂契约模型↔摘要对拍＋单源 join
// ─────────────────────────

#[test]
fn s4_creation_path_and_factory_join() {
    let s11 = read_text(SUMMARY11);
    // 创建路径 needle（惰建代理/门/存槽/getter/注册表/包装）。
    for needle in [
        "FUN_6f0907f0 [0x6f0907f0,0x6f090873)",
        "帧->vt[9](透传栈参 esi, &局部串 [ebp-4])←站 0x6f09084d",
        "返 0→帧->vt[2](1) 析构·xor eax·ret 4",
        "门空返 0＝帧工厂即刻析构返 NULL·惰建代理透传 NULL·CCommandBar 存 NULL·零重试",
        "[CCommandBar+0x15c]=帧或 NULL",
        "getter FUN_6f355620＝[this+0x3c8]→[+0x15c]",
        ".data 0x6fb698e8",
        "new(0x1AC,'CReplayP",
        "0x6f98b7fc 'SimpleReplayPanel'",
    ] {
        assert!(
            s11.contains(needle),
            "MAPLIST11 创建路径 needle 缺：{needle}"
        );
    }
    // 单源 join：UI_FACTORY_TABLE 既有行（不复制值）。
    assert_eq!(
        rp::registry_factory_join(),
        Some(rp::FACTORY_WRAPPER),
        "UI_FACTORY_TABLE SimpleReplayPanel 行＝工厂包装"
    );
    // 模型常量↔摘要数值（字节锚之外的语义面）。
    assert_eq!(rp::CREATION_GATE, 0x6f30e9a0);
    assert_eq!(rp::PANEL_GETTER, 0x6f355620);
    assert_eq!(rp::CCMD_BAR_SLOT_OFF, 0x15c);
    assert_eq!(rp::CCMD_BAR_BACK_REF_OFF, 0x3c8);
    assert_eq!(rp::STATE_SUBFRAME_BASE_OFF, 0x158);
    assert_eq!(rp::OFF_OBSERVER_EMBED, 0x124);
    assert_eq!(rp::OBSERVER_VTABLE, 0x6f993ba4);
}

// ─────────────────────────
// S5 纯函数向量（集成侧复跑 lib 内建测关键支＋格式串字面）
// ─────────────────────────

#[test]
fn s5_pure_function_vectors() {
    // tick 换算（引擎序·非边界向量）。
    assert_eq!(rp::tick_hms(500), (0, 0, 1), "500ms→1s（+0.5 取整）");
    assert_eq!(rp::tick_hms(499), (0, 0, 0));
    assert_eq!(rp::tick_hms(3_599_999), (1, 0, 0));
    // 速度标签两支。
    assert_eq!(rp::speed_label(2, 1), "2X");
    assert_eq!(rp::speed_label(2, 3), "2/3X");
    // 计时格式串尾随换行（0x6f993db4 机读）。
    assert_eq!(rp::TICK_FORMAT, "%02d:%02d:%02d\n");
    // 分派界检下溢支。
    assert_eq!(rp::dispatch_index(0xe0063), None);
    assert_eq!(rp::dispatch_index(0xe0069), Some(5));
    // 布点向位。
    let (x3, y3) = rp::button_pos(3);
    assert_eq!(x3.to_bits(), (3f32 * 0.0346f32).to_bits());
    assert_eq!(y3.to_bits(), 0.003f32.to_bits());
}
