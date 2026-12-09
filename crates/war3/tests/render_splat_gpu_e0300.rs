//! SPLAT-W5 验收套件（E-0300 增补十五 SPLAT-EV2 落码契约 S-EV2-1/2/3＋D.1/D.2/D.3 消费·
//! 2026-12-08 w44㉞；零新 REA job、零 War3.exe 启动/attach、零视觉模型/OCR）。
//!
//! 权威面：`docs/evidence/e0300.md`「增补十五（SPLAT-EV2）」§A–§E。
//! 验收向量（全部机械解析自下列两份摘要，绝不取自本实现输出）：
//! - `evidence/summaries/e0300-splat-ev-static.txt`（34/34 PASS，LF sha256 `f339d77d…57c7`）
//! - `evidence/summaries/e0300-splat-ev-emu.txt`（17/17 PASS，LF sha256 `dd0685a1…15b2`）
//! 模型来源：`evidence/parsers/probe_e0300_splat_ev_{static,emu}.py`。

#![allow(dead_code)]

use std::path::PathBuf;

use war3::render::frame3d::{
    Frame3d, Frame3dError, ModelSlot, RenderFrame, TerrainLayer, WorldModelDraw, WorldModels,
};
use war3::render::frame_splat::{SplatFrame, SplatStation};
use war3::render::frameui::DrawList;
use war3::render::model3d::{
    mat_mul, ndc_z_unit_range, MeshPart, Model3dRenderer, ModelMesh, SceneCamera, TexturePayload,
};
use war3::render::model_shading::{EngineLight, LightKind, SceneFog};
use war3::render::splat_draw::{SplatColorInputs, SplatDraw};
use war3::render::splat_pass::{
    bgra_dword_to_rgba_bytes, compose_splat_fragment, pack_splat_vertices,
    splat_sampler_descriptor, splat_texture_cache_flags_match, splat_texture_flags,
    splat_texture_path, GlFogCall, GlFogState, GlFogSync, SplatGpuInputs, GL_FOG_MODE_LINEAR,
    GL_GEQUAL, INV255_BITS, SPLAT_ALPHA_REF_BITS, SPLAT_VERTEX_STRIDE,
};
use war3::render::terrain_cliff_fallback::{
    constant_color, vertex_color, vertex_fill, walk, AoeTargetIndicator, FallbackObject,
    FallbackRegistry, ForceRefreshBoundaryError, AOE_CURSOR_Z_OFFSET, AOE_INDICATOR_CALLERS,
    BUILD_GHOST_CALLERS, CLASS_MARKER_2, CLASS_MARKER_5, CLASS_SELECTION_CIRCLE, CLASS_SHADOW,
    CLASS_UBERSPLAT, CURSOR_TRACK_CALLERS, FN_VIEWPORT_ENTER, FN_VIEWPORT_LEAVE,
    SHADOW_IMAGE_COLOR_LOCAL, SLOT_ACTIVE, SLOT_FOG, SLOT_GATE_40, SLOT_MARKED, SLOT_SHOWN,
    SLOT_SUB200, SLOT_VISIBLE, SLOT_WATER_ALPHA, VERTEX_FILL_STATIONS, WALKER_ONLY_CALLER,
};
use war3::render::terrain_cliff_model::TextureKey;
use war3::render::terrain_fog_lut::{
    fow_vertex_color, FogDepth, FogLutSet, FogOfWarColors, FowLookupGrid, TABLE0_START_COLOR,
};
use war3::render::ubersplat_mgr::{
    CTerrainUberSplats, UberSplatCreateParams, UberSplatRecord, UberSplatState, DT_MIN_BITS,
    MGR_ACCESS_STATIONS, TICK_SCALE_BITS, TIME_EPS_BITS,
};
use war3::render::{headless_instance, pollster, select_adapter_index, wgpu};

const STATIC_SUMMARY_REL: &str = "evidence/summaries/e0300-splat-ev-static.txt";
const EMU_SUMMARY_REL: &str = "evidence/summaries/e0300-splat-ev-emu.txt";
const STATIC_SHA256_LF: &str = "f339d77df50981a787e7f39ac8ddd350f450c4779d0487ec8e289170af2857c7";
const EMU_SHA256_LF: &str = "dd0685a19bb664193ffb808b65fb0aac9edcd3fb7cfb8e91c5843e81723e15b2";
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

/// 最小纯 std SHA-256（用于摘要文件 LF 归一完整性校验，零外部依赖）。
fn sha256_hex(data: &[u8]) -> String {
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
    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (slot, delta) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *slot = slot.wrapping_add(delta);
        }
    }
    let mut out = String::with_capacity(64);
    for word in h {
        out.push_str(&format!("{word:08x}"));
    }
    out
}

fn load_pinned(rel: &str, expected_sha256_lf: &str) -> String {
    let raw = std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("读取 {rel}: {e}"));
    let lf = String::from_utf8(raw)
        .expect("摘要非 UTF-8")
        .replace("\r\n", "\n");
    let got = sha256_hex(lf.as_bytes());
    assert_eq!(got, expected_sha256_lf, "{rel} LF 归一 sha256 钉失配");
    lf
}

fn line_after<'a>(summary: &'a str, needle: &str) -> &'a str {
    let line = summary
        .lines()
        .find(|l| l.starts_with("[PASS] ") && l.contains(needle))
        .unwrap_or_else(|| panic!("摘要缺行: {needle}"));
    line.split_once("  ")
        .map(|(_, d)| d)
        .unwrap_or_else(|| panic!("行缺 detail 分隔双空格: {line}"))
}

fn parse_u32_hex(tok: &str) -> u32 {
    let s = tok
        .trim()
        .trim_matches(|c| c == '\'' || c == '"' || c == ',' || c == ')' || c == ']' || c == '(');
    let hex = s
        .strip_prefix("0x")
        .or_else(|| s.strip_prefix("0X"))
        .unwrap_or_else(|| panic!("非十六进制 token: {tok:?}"));
    u32::from_str_radix(hex, 16).unwrap_or_else(|e| panic!("hex 解析失败 {tok:?}: {e}"))
}

fn parse_i32_list(detail: &str, key: &str) -> Vec<i32> {
    let rest = detail
        .split_once(key)
        .unwrap_or_else(|| panic!("缺键 {key} 于 {detail}"))
        .1;
    let body = rest
        .strip_prefix('[')
        .unwrap_or_else(|| panic!("缺 [ 于 {rest}"))
        .split_once(']')
        .unwrap_or_else(|| panic!("缺 ] 于 {rest}"))
        .0;
    body.split(',')
        .map(|p| {
            p.trim()
                .parse::<i32>()
                .unwrap_or_else(|e| panic!("i32 失败 {p:?}: {e}"))
        })
        .collect()
}

fn parse_hex_list(detail: &str, key: &str) -> Vec<u32> {
    let rest = detail
        .split_once(key)
        .unwrap_or_else(|| panic!("缺键 {key} 于 {detail}"))
        .1;
    let body = rest
        .strip_prefix('[')
        .unwrap_or_else(|| panic!("缺 [ 于 {rest}"))
        .split_once(']')
        .unwrap_or_else(|| panic!("缺 ] 于 {rest}"))
        .0;
    body.split(',').map(parse_u32_hex).collect()
}

fn parse_kv_hex(detail: &str, key: &str) -> u32 {
    let rest = detail
        .split_once(key)
        .unwrap_or_else(|| panic!("缺键 {key} 于 {detail}"))
        .1;
    let tok = rest
        .split(|c: char| c.is_whitespace() || c == '(' || c == ')' || c == ',')
        .next()
        .unwrap();
    parse_u32_hex(tok)
}

fn parse_kv_u32(detail: &str, key: &str) -> u32 {
    let rest = detail
        .split_once(key)
        .unwrap_or_else(|| panic!("缺键 {key} 于 {detail}"))
        .1;
    let tok = rest
        .split(|c: char| c.is_whitespace() || c == ',' || c == ')')
        .next()
        .unwrap();
    tok.parse::<u32>()
        .unwrap_or_else(|e| panic!("u32 失败 {tok:?} (key={key}): {e}"))
}

// ── 1. 摘要完整性与计数三方交叉核 ──

#[test]
fn ev2_summaries_sha256_and_counts() {
    let st = load_pinned(STATIC_SUMMARY_REL, STATIC_SHA256_LF);
    let emu = load_pinned(EMU_SUMMARY_REL, EMU_SHA256_LF);
    assert!(st.starts_with(&format!("sha256 {GAME_DLL_SHA256}\n")));
    assert!(emu.starts_with(&format!("sha256 {GAME_DLL_SHA256}\n")));
    let st_pass = st.lines().filter(|l| l.starts_with("[PASS] ")).count();
    let emu_pass = emu.lines().filter(|l| l.starts_with("[PASS] ")).count();
    assert_eq!(st_pass, 34);
    assert_eq!(emu_pass, 17);
    assert!(st.lines().any(|l| l == "-- PASS=34 FAIL=0"));
    assert!(emu.lines().any(|l| l == "-- PASS=17 FAIL=0"));
}

// ── 2. 契约 S-EV2-1：CTerrainUberSplats 管理器＋站 19 色刷（A1–A8 / E1–E3） ──

#[test]
fn ev2_s1_ubersplat_create_advance_brush_finish_reset() {
    let st = load_pinned(STATIC_SUMMARY_REL, STATIC_SHA256_LF);
    let emu = load_pinned(EMU_SUMMARY_REL, EMU_SHA256_LF);

    // 静态锚机械核对
    let a6 = line_after(&st, "A6 帧推进链严格分治");
    assert_eq!(DT_MIN_BITS, parse_kv_hex(a6, "dt_min="));
    assert_eq!(TICK_SCALE_BITS, parse_kv_hex(a6, "scale="));
    let a7 = line_after(&st, "A7 FUN_6f7290b0 0x50B初始化");
    assert_eq!(TIME_EPS_BITS, parse_kv_hex(a7, "eps="));
    let a8 = line_after(&st, "A8 FUN_6f7276d0 全镜像12站");
    assert_eq!(MGR_ACCESS_STATIONS.len() as u32, parse_kv_u32(a8, "count="));

    // E1a：正常三段建站
    let e1a = line_after(&emu, "E1a FUN_6f7290b0");
    let want_d0 = parse_i32_list(e1a, "d0=");
    let want_d1 = parse_i32_list(e1a, "d1=");
    let mut reg = FallbackRegistry::new();
    let mut mgr = CTerrainUberSplats::new();
    let mut install = |file: &str, _ty: u32| Some(TextureKey::Path(file.to_string()));
    let h0 = mgr
        .create(
            &UberSplatCreateParams {
                pos: [128.0, 256.0, 0.0],
                radius: 64.0,
                start_color: 0x0010_2030,
                mid_color: 0xff40_6080,
                end_color: 0x0000_0000,
                birth_time: 1.0,
                pause_time: 2.0,
                decay_time: 0.5,
                file: "splat.blp",
            },
            &mut reg,
            &mut install,
        )
        .expect("E1a 建站成功");
    let r0 = mgr.get(h0).unwrap();
    assert_eq!(
        (r0.birth_ticks, r0.pause_ticks, r0.decay_ticks),
        (256, 512, 128)
    );
    assert_eq!(r0.total_ticks, 896);
    assert_eq!(r0.delta0.to_vec(), want_d0, "E1a d0 机械对拍");
    assert_eq!(r0.delta1.to_vec(), want_d1, "E1a d1 机械对拍");
    let s0 = reg.slot(r0.slot.unwrap()).unwrap();
    assert_eq!(s0.class, CLASS_UBERSPLAT);
    assert_eq!(s0.size_xy, [128.0, 128.0]);
    assert_eq!(s0.origin_xy, [64.0, 64.0]);

    // E1b：birth=0 ∧ pause=0 → 初态 state=1, paused=1, total=256
    let e1b = line_after(&emu, "E1b FUN_6f7290b0");
    let h1 = mgr
        .create(
            &UberSplatCreateParams {
                pos: [128.0, 256.0, 0.0],
                radius: 32.0,
                start_color: 0xffff_ffff,
                mid_color: 0xff80_8080,
                end_color: 0x0000_0000,
                birth_time: 0.0,
                pause_time: 0.0,
                decay_time: 1.0,
                file: "splat.blp",
            },
            &mut reg,
            &mut install,
        )
        .expect("E1b 建站成功");
    let r1 = mgr.get(h1).unwrap();
    assert_eq!(r1.state.as_u32(), parse_kv_u32(e1b, "state="));
    assert_eq!(u32::from(r1.paused), parse_kv_u32(e1b, "paused="));
    assert_eq!(r1.total_ticks, parse_kv_u32(e1b, "total="));

    // E2：站 19 逆序色刷（跳过 dead 槽 3→2→1→0；零脏位/零时间推进）
    let e2 = line_after(&emu, "E2 FUN_6f7376b0");
    let e2_want = parse_hex_list(e2, "want=");
    assert_eq!(e2_want.len(), 3);
    let mut reg2 = FallbackRegistry::new();
    for _ in 0..3 {
        let idx = reg2
            .create_slot(
                CLASS_UBERSPLAT,
                "s.blp",
                [128.0, 128.0],
                [64.0, 64.0],
                [0.0; 3],
                &mut install,
            )
            .unwrap();
        let s = reg2.slot_mut(idx).unwrap();
        s.flags = SLOT_ACTIVE | SLOT_SHOWN; // 0x03，无脏位
        s.color = 0x1111_1111;
    }
    let mk_rec =
        |slot: Option<usize>, state: UberSplatState, elapsed: u32, c0: u32, c1: u32, c2: u32| {
            UberSplatRecord {
                elapsed,
                total_ticks: 256 + 512 + 128,
                delta0: war3::render::ubersplat_mgr::color_deltas(c0, c1),
                delta1: war3::render::ubersplat_mgr::color_deltas(c1, c2),
                slot,
                start_color: c0,
                mid_color: c1,
                end_color: c2,
                birth_ticks: 256,
                pause_ticks: 512,
                decay_ticks: 128,
                paused: false,
                state,
            }
        };
    let mut mgr2 = CTerrainUberSplats::new();
    mgr2.push_record(mk_rec(
        Some(0),
        UberSplatState::Birth,
        128,
        0x0010_2030,
        0xff40_6080,
        0,
    ));
    mgr2.push_record(mk_rec(
        Some(1),
        UberSplatState::Pause,
        400,
        0x0010_2030,
        0xcc55_6677,
        0,
    ));
    mgr2.push_record(mk_rec(
        Some(2),
        UberSplatState::Decay,
        832,
        0x0010_2030,
        0xff40_6080,
        0x0010_2030,
    ));
    mgr2.push_record(mk_rec(None, UberSplatState::Birth, 64, 0, 0xffff_ffff, 0));
    // 门关：零写
    assert!(mgr2.station19_prepare(false, &mut reg2).is_empty());
    assert_eq!(reg2.slot(0).unwrap().color, 0x1111_1111);
    // 门开：逆序写槽 2→1→0，flags 与 elapsed 全未动
    let writes = mgr2.station19_prepare(true, &mut reg2);
    assert_eq!(
        writes,
        vec![(2, e2_want[0]), (1, e2_want[1]), (0, e2_want[2])],
        "E2 逆序写入轨迹机械对拍"
    );
    for k in 0..3 {
        assert_eq!(reg2.slot(k).unwrap().flags, 0x03, "站 19 色刷零脏位");
    }
    assert_eq!(
        (
            mgr2.get(0).unwrap().elapsed,
            mgr2.get(1).unwrap().elapsed,
            mgr2.get(2).unwrap().elapsed
        ),
        (128, 400, 832),
        "站 19 色刷零时间推进"
    );

    // E3a：dt == 1/256.0f 早退
    let e3a = line_after(&emu, "E3a FUN_6f73ec80");
    let mut rec_a = mk_rec(Some(0), UberSplatState::Birth, 10, 0, 0xffff_ffff, 0);
    let ret_a = rec_a.advance(f32::from_bits(DT_MIN_BITS), &mut reg2);
    assert_eq!(u32::from(ret_a), parse_kv_u32(e3a, "ret="));
    assert_eq!(rec_a.elapsed, parse_kv_u32(e3a, "el="));

    // E3b：大 dt=3.5s 同帧级联销毁 0 号入空闲栈 + paused 1 号冻结
    let e3b = line_after(&emu, "E3b FUN_6f7426d0");
    let mut reg3 = FallbackRegistry::new();
    let s_b = reg3
        .create_slot(
            CLASS_UBERSPLAT,
            "b.blp",
            [64.0; 2],
            [32.0; 2],
            [0.0; 3],
            &mut install,
        )
        .unwrap();
    let s_c = reg3
        .create_slot(
            CLASS_UBERSPLAT,
            "c.blp",
            [64.0; 2],
            [32.0; 2],
            [0.0; 3],
            &mut install,
        )
        .unwrap();
    // 装饰静态 UberSplat（直调 create_slot 不入管理器，模拟 FUN_6f74de40）
    let s_doodad = reg3
        .create_slot(
            CLASS_UBERSPLAT,
            "doodad.blp",
            [64.0; 2],
            [32.0; 2],
            [0.0; 3],
            &mut install,
        )
        .unwrap();
    let mut mgr3 = CTerrainUberSplats::new();
    mgr3.push_record(mk_rec(
        Some(s_b),
        UberSplatState::Birth,
        0,
        0,
        0xffff_ffff,
        0,
    ));
    let mut rec_c = mk_rec(Some(s_c), UberSplatState::Pause, 256, 0, 0xffff_ffff, 0);
    rec_c.pause_ticks = 0;
    rec_c.total_ticks = 256 + 128;
    rec_c.paused = true;
    mgr3.push_record(rec_c);
    let expired = mgr3.advance(3.5, &mut reg3);
    assert_eq!(expired, vec![(0, s_b)]);
    assert!(reg3.slot(s_b).is_none(), "0 号槽已由 FUN_6f736750 释放");
    assert_eq!(mgr3.get(0).unwrap().slot, None);
    assert_eq!(mgr3.get(0).unwrap().elapsed, 0);
    assert_eq!(
        mgr3.free_stack().len() as u32,
        parse_kv_u32(e3b, "freecnt=")
    );
    assert_eq!(mgr3.free_stack()[0] as u32, parse_kv_u32(e3b, "free[0]="));
    assert_eq!(
        mgr3.get(1).unwrap().state.as_u32(),
        parse_kv_u32(e3b, "c_state=")
    );
    assert_eq!(mgr3.get(1).unwrap().elapsed, 256, "paused 冻结于 birth");
    assert!(
        reg3.slot(s_doodad).is_some(),
        "静态装饰 UberSplat 不受管理器影响"
    );

    // E3c：Finish birth 中途冻结＋重算 delta1＋置 state=2/paused=0/elapsed=768
    let e3c = line_after(&emu, "E3c FUN_6f73eb00");
    let mut rec_f = mk_rec(
        Some(s_c),
        UberSplatState::Birth,
        128,
        0x0010_2030,
        0xff40_6080,
        0,
    );
    rec_f.paused = true;
    rec_f.finish();
    assert_eq!(rec_f.mid_color, parse_kv_hex(e3c, "frozen="));
    assert_eq!(rec_f.delta1.to_vec(), parse_i32_list(e3c, "d1="));
    assert_eq!(rec_f.elapsed, parse_kv_u32(e3c, "el="));
    assert_eq!(rec_f.state, UberSplatState::Decay);
    assert!(!rec_f.paused);

    // Reset 三态落位＋Destroy 压栈＋Create 弹栈复用
    rec_f.elapsed = 820;
    rec_f.reset();
    assert_eq!(rec_f.elapsed, 768);
    rec_f.state = UberSplatState::Pause;
    rec_f.elapsed = 500;
    rec_f.reset();
    assert_eq!(rec_f.elapsed, 256);
    rec_f.state = UberSplatState::Birth;
    rec_f.elapsed = 99;
    rec_f.reset();
    assert_eq!(rec_f.elapsed, 0);
    // Destroy 1 号后再次 create 应弹栈复用句柄 1（LIFO）
    assert!(mgr3.destroy(1, &mut reg3));
    assert_eq!(mgr3.free_stack(), &[0, 1]);
    let reused = mgr3
        .create(
            &UberSplatCreateParams {
                pos: [0.0; 3],
                radius: 32.0,
                start_color: 0xffff_ffff,
                mid_color: 0xffff_ffff,
                end_color: 0,
                birth_time: 0.5,
                pause_time: 0.5,
                decay_time: 0.5,
                file: "reused.blp",
            },
            &mut reg3,
            &mut install,
        )
        .unwrap();
    assert_eq!(reused, 1, "空闲栈 LIFO 优先复用句柄 1");
}

// ── 3. 契约 S-EV2-2：站 21 AOE 目标指示圈强刷边界（B1–B6 / E4） ──

#[test]
fn ev2_s2_station21_aoe_force_refresh_boundary() {
    let st = load_pinned(STATIC_SUMMARY_REL, STATIC_SHA256_LF);
    let emu = load_pinned(EMU_SUMMARY_REL, EMU_SHA256_LF);

    // B1–B6 静态站址机械核对
    assert!(line_after(&st, "B1 FUN_6f740f10").contains("0x6f7373e7"));
    assert!(line_after(&st, "B1 FUN_6f740f10").contains("0x6f7414e9"));
    assert_eq!(VERTEX_FILL_STATIONS, [0x6f73_73e7, 0x6f74_14e9]);
    assert!(line_after(&st, "B4 FUN_6f7414b0").contains(&format!("0x{WALKER_ONLY_CALLER:08x}")));
    let b5_d7 = line_after(&st, "B5 FUN_6f36d700");
    assert_eq!(
        AOE_INDICATOR_CALLERS.to_vec(),
        parse_hex_list(b5_d7, "d700_callers=")
    );
    let b5_d8 = line_after(&st, "B5 FUN_6f36d870");
    assert_eq!(
        BUILD_GHOST_CALLERS.to_vec(),
        parse_hex_list(b5_d8, "d870_callers=")
    );
    let b5_vt = line_after(&st, "B5 视口进出虚槽写+0x2fc");
    assert_eq!(FN_VIEWPORT_ENTER, parse_kv_hex(b5_vt, "vt_enter="));
    assert_eq!(FN_VIEWPORT_LEAVE, parse_kv_hex(b5_vt, "vt_leave="));
    let b6 = line_after(&st, "B6 FUN_6f368d60");
    assert_eq!(
        CURSOR_TRACK_CALLERS.to_vec(),
        parse_hex_list(b6, "8d60_callers=")
    );
    assert_eq!(AOE_CURSOR_Z_OFFSET, 10.0);

    // E4：class 5 槽 flags=0x9 (active|dirty, bit1=0 hidden, bit2=0 invisible) 无条件强刷且不清 bit3
    let e4 = line_after(&emu, "E4 FUN_6f7373d0");
    let want_flags_after = parse_kv_hex(e4, "flags_after=");
    assert_eq!(want_flags_after, 0x9);

    let grid = flat_grid(8, 8, -512.0, -512.0);
    let mut reg = FallbackRegistry::new();
    let mut install = |file: &str, _ty: u32| Some(TextureKey::Path(file.to_string()));
    let idx = reg
        .create_slot(
            CLASS_MARKER_5,
            "ReplaceableTextures\\Splats\\AuraRune9b.blp",
            [128.0, 128.0],
            [64.0, 64.0],
            [0.0, 0.0, 0.0],
            &mut install,
        )
        .unwrap();
    reg.slot_mut(idx).unwrap().flags = SLOT_ACTIVE | SLOT_MARKED; // 0x09

    // 前六站严禁调用 force_refresh_station21
    for forbidden in [
        SplatStation::UberSplatClass4,
        SplatStation::ShadowFallbackSub1,
        SplatStation::MarkerClass2,
        SplatStation::MarkerClass3,
        SplatStation::ShadowFallbackSub2Water,
        SplatStation::SelectionClass1,
    ] {
        assert_eq!(
            walk::force_refresh_station21(forbidden, true, Some(idx), &mut reg, &grid, None, None),
            Err(ForceRefreshBoundaryError::NotStation21 { station: forbidden })
        );
    }
    assert_eq!(
        reg.slot(idx).unwrap().positions[0],
        [0.0, 0.0, 0.0],
        "被拒前六站零填充副作用"
    );

    // 站 21 门关／槽缺
    assert_eq!(
        walk::force_refresh_station21(
            SplatStation::SingleSlot,
            false,
            Some(idx),
            &mut reg,
            &grid,
            None,
            None
        ),
        Err(ForceRefreshBoundaryError::GateDisabled)
    );
    assert_eq!(
        walk::force_refresh_station21(
            SplatStation::SingleSlot,
            true,
            None,
            &mut reg,
            &grid,
            None,
            None
        ),
        Err(ForceRefreshBoundaryError::SlotMissing)
    );

    // 站 21 门开：无视 bit1=0/bit2=0 执行填充，且严格不清除 bit3 (flags_after == 0x9)
    assert_eq!(
        walk::force_refresh_station21(
            SplatStation::SingleSlot,
            true,
            Some(idx),
            &mut reg,
            &grid,
            None,
            None
        ),
        Ok(idx)
    );
    assert_eq!(
        reg.slot(idx).unwrap().flags,
        want_flags_after,
        "E4 站 21 强刷后 flags 精确保持 0x9（不清 bit3）"
    );
    assert_ne!(
        reg.slot(idx).unwrap().bounds.x0,
        reg.slot(idx).unwrap().bounds.x1
    );

    // AoeTargetIndicator 生命周期：进 AOE→视口进出→光标追踪 z+10→建筑幽灵互斥清 +0x300
    let mut aoe = AoeTargetIndicator::new();
    assert!(!aoe.should_draw_station21());
    let s_aoe = aoe
        .enter_aoe_mode(
            &mut reg,
            "aoe.blp",
            256.0,
            [0.0, 0.0, 0.0],
            true,
            &mut install,
        )
        .unwrap();
    assert!(aoe.should_draw_station21());
    assert_eq!(reg.slot(s_aoe).unwrap().class, CLASS_MARKER_5);
    assert_ne!(reg.slot(s_aoe).unwrap().flags & SLOT_SUB200, 0);
    assert_eq!(reg.slot(s_aoe).unwrap().flags & SLOT_WATER_ALPHA, 0);
    aoe.on_viewport_leave();
    assert!(!aoe.should_draw_station21());
    aoe.on_viewport_enter(true);
    assert!(aoe.should_draw_station21());
    assert!(aoe.track_cursor(&mut reg, [12.0, 24.0, 5.0]));
    assert_eq!(reg.slot(s_aoe).unwrap().pos, [12.0, 24.0, 15.0]);
    assert!(aoe.mark_frame_start_bit5(&mut reg));
    aoe.enter_build_ghost_mode(&mut reg);
    assert!(aoe.build_ghost_active);
    assert_eq!(aoe.aoe_slot, None);
    assert!(reg.slot(s_aoe).is_none(), "建筑幽灵互斥释放 +0x300 槽");
}

// ── 4. 契约 S-EV2-3 纯语义核对拍（C1–C5 / E5–E10 / D.1） ──

#[test]
fn ev2_s3_gaps_e5_to_e10_pure_models() {
    let st = load_pinned(STATIC_SUMMARY_REL, STATIC_SHA256_LF);
    let emu = load_pinned(EMU_SUMMARY_REL, EMU_SHA256_LF);

    // E5a/E5b：6 类纹理 flags + 缓存键低 6 位匹配 + 采样器
    let e5a = line_after(&emu, "E5a FUN_6f73ca20");
    assert!(e5a.contains("('foo.blp', '0x2', 1, 1)"));
    for c in 0..6u32 {
        let fl = splat_texture_flags(c);
        assert_eq!(fl, if c == 4 { 0x02 } else { 0x01 });
        let desc = splat_sampler_descriptor(c);
        assert_eq!(desc.address_mode_u, wgpu::AddressMode::ClampToEdge);
        assert_eq!(desc.address_mode_v, wgpu::AddressMode::ClampToEdge);
        assert_eq!(desc.mag_filter, wgpu::FilterMode::Linear);
        assert_eq!(desc.min_filter, wgpu::FilterMode::Linear);
        assert_eq!(desc.mipmap_filter, wgpu::MipmapFilterMode::Nearest);
        assert_eq!(desc.lod_max_clamp, if c == 4 { 32.0 } else { 0.0 });
    }
    assert_eq!(
        splat_texture_path(0, "foo.blp"),
        "ReplaceableTextures\\Shadows\\foo.blp"
    );
    assert_eq!(splat_texture_path(1, "foo.blp"), "foo.blp");
    let e5b = line_after(&emu, "E5b FUN_6f1964a0");
    assert_ne!(parse_kv_hex(e5b, "hit1="), 0);
    assert_eq!(parse_kv_hex(e5b, "hit2="), 0);
    assert!(splat_texture_cache_flags_match(0x01, 0xdead_bec1));
    assert!(!splat_texture_cache_flags_match(0x01, 0x02));

    // C5 + E6b：alpha test 阈值 0x3c808081 + GL_GEQUAL(0x206)
    let c5 = line_after(&st, "C5 缺口⑤ alpha test");
    assert_eq!(INV255_BITS, parse_kv_hex(c5, "inv255="));
    assert_eq!(SPLAT_ALPHA_REF_BITS, parse_kv_hex(c5, "alpha_ref="));
    let e6b = line_after(&emu, "E6b FUN_6f0eb230");
    assert!(e6b.contains(&format!("0x{GL_GEQUAL:x}")));
    assert!(e6b.contains(&format!("0x{SPLAT_ALPHA_REF_BITS:08x}")));
    assert!(
        compose_splat_fragment(
            [0.0; 3],
            [0.0, 0.0, 1.0],
            0x03ff_ffff,
            [1.0; 4],
            false,
            false,
            &[],
            None,
            1.0
        )
        .is_none(),
        "alpha=3/255 < 0x3c808081 必被 discard"
    );
    assert!(
        compose_splat_fragment(
            [0.0; 3],
            [0.0, 0.0, 1.0],
            0x04ff_ffff,
            [1.0; 4],
            false,
            false,
            &[],
            None,
            1.0
        )
        .is_some(),
        "alpha=4/255 >= 0x3c808081 保留"
    );

    // E7a/E7b：BGRA→RGBA 洗牌对拍（逐顶点 stride=4 & 单常量 stride=0）
    let e7a = line_after(&emu, "E7a 逐顶点色");
    let want_pv_hex = e7a.strip_prefix("bytes=").unwrap().trim();
    let e7b = line_after(&emu, "E7b 单常量色");
    let want_cc_hex = e7b.strip_prefix("bytes=").unwrap().trim();
    let mut obj = FallbackObject {
        class: CLASS_SELECTION_CIRCLE,
        flags: SLOT_ACTIVE | SLOT_SHOWN | SLOT_VISIBLE,
        texture: Some(TextureKey::DefaultBucket),
        color: 0xaa10_2030,
        vertex_count: 3,
        positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        normals: vec![[0.0, 0.0, 1.0]; 3],
        uvs: vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
        color_count: 3,
        vertex_colors: vec![0x1122_3344, 0xaa55_6677, 0xff80_4020],
        index_count: 3,
        indices: vec![0, 1, 2],
        ..FallbackObject::default()
    };
    let d_pv = SplatDraw::from_slot(7, 0, &obj, SplatColorInputs::default()).unwrap();
    let packed_pv = pack_splat_vertices(&d_pv);
    assert_eq!(packed_pv.len(), 3 * SPLAT_VERTEX_STRIDE as usize);
    let mut got_pv_hex = String::new();
    for i in 0..3 {
        let base = i * SPLAT_VERTEX_STRIDE as usize + 24;
        for &b in &packed_pv[base..base + 4] {
            got_pv_hex.push_str(&format!("{b:02x}"));
        }
    }
    assert_eq!(got_pv_hex, want_pv_hex, "E7a 逐顶点 BGRA→RGBA 洗牌字节钉");
    obj.color_count = 0; // 常量色 stride=0
    let d_cc = SplatDraw::from_slot(7, 0, &obj, SplatColorInputs::default()).unwrap();
    let packed_cc = pack_splat_vertices(&d_cc);
    let mut got_cc_hex = String::new();
    for i in 0..3 {
        let base = i * SPLAT_VERTEX_STRIDE as usize + 24;
        for &b in &packed_cc[base..base + 4] {
            got_cc_hex.push_str(&format!("{b:02x}"));
        }
    }
    assert_eq!(got_cc_hex, want_cc_hex, "E7b 单常量色铺满 BGRA→RGBA 字节钉");
    assert_eq!(
        bgra_dword_to_rgba_bytes(0x1122_3344),
        [0x22, 0x33, 0x44, 0x11]
    );

    // E8：逐顶点 FOW LUT 查色 5 景对拍
    let e8 = line_after(&emu, "E8 FUN_6f725d90");
    let e8_want = parse_hex_list(e8, "got=");
    assert_eq!(e8_want.len(), 5);
    let luts = FogLutSet::build(&FogOfWarColors::MISCDATA_LOCAL, TABLE0_START_COLOR);
    let mut fow = FowLookupGrid::from_lut_set(4, 4, 0.0, 0.0, &luts, false, FogDepth::Rgba8);
    fow.corner_flags[1 * 5 + 2] = 0x40;
    fow.fog_grid[1 * 4 + 1] = 0x80;
    fow.fog_grid[1 * 4 + 2] = 0x40;
    fow.table3_rgba[0x40] = 0xff20_2030;
    fow.table2_argb4[0x80] = 0xa5c3;
    let c1 = fow_vertex_color(&fow, [192.0, 192.0, 0.0]);
    let c2 = fow_vertex_color(&fow, [320.0, 192.0, 0.0]);
    fow.fow_enabled = false;
    let c3 = fow_vertex_color(&fow, [192.0, 192.0, 0.0]);
    fow.fow_enabled = true;
    fow.depth = FogDepth::Argb4;
    let c4 = fow_vertex_color(&fow, [192.0, 192.0, 0.0]);
    fow.depth = FogDepth::Rgba8;
    let c5 = fow_vertex_color(&fow, [9999.0, 9999.0, 0.0]);
    assert_eq!(
        vec![c1, c2, c3, c4, c5],
        e8_want,
        "E8 五景 FOW 查色机械对拍"
    );

    // E9：D.1 重大勘误（FUN_6f7261d0 影常量色 = slot.color × ShadowImageColor）
    let e9 = line_after(&emu, "E9 FUN_6f7261d0");
    let g1_want = parse_kv_hex(e9, "g1=");
    let g2_want = parse_kv_hex(e9, "g2=");
    assert_eq!(
        constant_color::constant_color(0xff80_4020, CLASS_SHADOW, SHADOW_IMAGE_COLOR_LOCAL),
        g1_want,
        "E9 g1"
    );
    assert_eq!(
        constant_color::constant_color(0xff80_4020, CLASS_SHADOW, 0xaa80_4020),
        g2_want,
        "E9 g2"
    );

    // E10：硬件 GL_FOG 差量同步首跑五发＋次跑幂等零发
    let e10 = line_after(&emu, "E10 FUN_6f0eac20");
    assert_eq!(parse_kv_u32(e10, "p2_len="), 0);
    let mut sync = GlFogSync::new(GlFogState {
        style: 1,
        start: 20000.0,
        end: 50000.0,
        density: 0.0,
        color_argb: 0,
    });
    let desired = GlFogState {
        style: 0,
        start: 3000.0,
        end: 5000.0,
        density: 0.5,
        color_argb: 0xff10_2030,
    };
    let p1 = sync.sync(&desired);
    assert_eq!(p1.len(), 5);
    assert_eq!(p1[0], GlFogCall::FogMode(GL_FOG_MODE_LINEAR));
    assert_eq!(p1[1], GlFogCall::FogStart(3000.0));
    assert_eq!(p1[2], GlFogCall::FogEnd(5000.0));
    assert_eq!(p1[3], GlFogCall::FogDensity(0.5));
    match p1[4] {
        GlFogCall::FogColor([r, g, b, a]) => {
            let inv = f32::from_bits(INV255_BITS);
            assert_eq!(r.to_bits(), (16.0_f32 * inv).to_bits());
            assert_eq!(g.to_bits(), (32.0_f32 * inv).to_bits());
            assert_eq!(b.to_bits(), (48.0_f32 * inv).to_bits());
            assert_eq!(a.to_bits(), (255.0_f32 * inv).to_bits());
        }
        ref other => panic!("期望 FogColor, got {other:?}"),
    }
    assert!(sync.sync(&desired).is_empty(), "E10 次跑幂等零发");
}

// ── 5. WARP 正常 Frame3d::render_frame 真像素实测 ──

const W: u32 = 64;
const H: u32 = 64;
const CLEAR: wgpu::Color = wgpu::Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 1.0,
};

fn warp_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = headless_instance();
    let adapters = pollster::block_on(instance.enumerate_adapters(wgpu::Backends::all()));
    let infos: Vec<_> = adapters.iter().map(|a| a.get_info()).collect();
    let idx = select_adapter_index(&infos)?;
    let adapter = adapters.into_iter().nth(idx)?;
    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()
}

fn make_target(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
) -> (wgpu::Texture, wgpu::TextureView) {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("splat-w5-target"),
        size: wgpu::Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    (tex, view)
}

fn make_solid_tex(device: &wgpu::Device, queue: &wgpu::Queue, rgba: [u8; 4]) -> wgpu::Texture {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("splat-w5-solid"),
        size: wgpu::Extent3d {
            width: 4,
            height: 4,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let data: Vec<u8> = std::iter::repeat_n(rgba, 16).flatten().collect();
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &data,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(16),
            rows_per_image: Some(4),
        },
        wgpu::Extent3d {
            width: 4,
            height: 4,
            depth_or_array_layers: 1,
        },
    );
    tex
}

fn readback_rgba(device: &wgpu::Device, queue: &wgpu::Queue, tex: &wgpu::Texture) -> Vec<u8> {
    let bpr = (W * 4).next_multiple_of(256);
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("splat-w5-rb"),
        size: u64::from(bpr * H),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    enc.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bpr),
                rows_per_image: Some(H),
            },
        },
        wgpu::Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(enc.finish()));
    let slice = buf.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    rx.recv().unwrap().unwrap();
    let data = slice.get_mapped_range().unwrap();
    let mut out = Vec::with_capacity((W * H * 4) as usize);
    for y in 0..H as usize {
        let off = y * bpr as usize;
        out.extend_from_slice(&data[off..off + (W * 4) as usize]);
    }
    drop(data);
    buf.unmap();
    out
}

fn center_px(fb: &[u8]) -> [u8; 4] {
    let idx = ((H / 2) * W + (W / 2)) as usize * 4;
    [fb[idx], fb[idx + 1], fb[idx + 2], fb[idx + 3]]
}

fn flat_grid(cols: u32, rows: u32, x_min: f32, y_min: f32) -> vertex_fill::TerrainGrid {
    let corners = vec![
        vertex_fill::TerrainCorner {
            height: 0.0,
            water_bits: 0,
            special: 0,
            normal: [0.0, 0.0, 1.0],
        };
        (rows as usize + 1) * (cols as usize + 1)
    ];
    vertex_fill::TerrainGrid {
        cols,
        rows,
        x_min,
        y_min,
        corners,
    }
}

/// 俯视正交矩阵（列主序）：世界 x,y ∈ [-128, 128] → NDC [-1, 1]；
/// 世界 z ∈ [0, 100] 映射到深度 [0.9, 0.1]（越高越近，CCW 绕序朝 +Z 为正面）。
fn top_down_ortho() -> [f32; 16] {
    // x' = x / 128; y' = y / 128; z' = 0.9 - z * 0.008; w' = 1.0
    [
        1.0 / 128.0,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0 / 128.0,
        0.0,
        0.0,
        0.0,
        0.0,
        -0.008,
        0.0,
        0.0,
        0.0,
        0.9,
        1.0,
    ]
}

fn make_occluder_model(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    format: wgpu::TextureFormat,
    z: f32,
) -> Model3dRenderer {
    // 盖满整个 [-128, 128]^2 的不透明灰矩形（处于 z 平面）
    let mesh = ModelMesh {
        vertices: vec![
            [-128.0, -128.0, z, 0.0, 0.0],
            [128.0, -128.0, z, 1.0, 0.0],
            [128.0, 128.0, z, 1.0, 1.0],
            [-128.0, 128.0, z, 0.0, 1.0],
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        parts: vec![MeshPart {
            index_range: (0, 6),
            texture_slot: Some(0),
            texture_wrap: 3,
            filter_mode: 0,
            menu_material: Default::default(),
        }],
        texture_paths: vec!["occluder.blp".to_string()],
        ..Default::default()
    };
    let cam = SceneCamera {
        eye: [0.0, 0.0, 100.0],
        at: [0.0, 0.0, 0.0],
        fov: 1.0,
        near: 1.0,
        far: 500.0,
    };
    let tex = TexturePayload {
        width: 2,
        height: 2,
        rgba: [100u8, 100, 100, 255].repeat(4),
    };
    Model3dRenderer::new(device, queue, format, &mesh, &cam, &[tex])
}

#[test]
fn ev2_warp_frame3d_splat_gpu_pass_real_pixels() {
    let Some((device, queue)) = warp_device() else {
        eprintln!("SKIP_ENV: 无可用 WARP/GPU 适配器");
        return;
    };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let (target, view) = make_target(&device, format);
    let mut f3d = Frame3d::new(&device, &queue, format);
    let empty_hud = DrawList::default();
    let hud_tex: Vec<wgpu::Texture> = vec![];
    let grid = flat_grid(8, 8, -512.0, -512.0);
    let vp = top_down_ortho();

    // 确定性测试纹理
    let tex_white = make_solid_tex(&device, &queue, [255, 255, 255, 255]);
    let tex_alpha3 = make_solid_tex(&device, &queue, [255, 0, 0, 3]);
    let tex_alpha4 = make_solid_tex(&device, &queue, [255, 0, 0, 4]);
    let key_white = TextureKey::Path("white.blp".to_string());
    let key_a3 = TextureKey::Path("a3.blp".to_string());
    let key_a4 = TextureKey::Path("a4.blp".to_string());

    // 1) 基线：splats: None 零退化（纯清屏色）
    let out_none = f3d
        .render_frame(
            &device,
            &queue,
            &view,
            RenderFrame::hud_only(&empty_hud, &hud_tex),
            CLEAR,
        )
        .expect("无叠层帧");
    assert_eq!(out_none.splat_gpu_draws, 0);
    let fb_none = readback_rgba(&device, &queue, &target);
    assert_eq!(center_px(&fb_none), [0, 0, 0, 255]);

    // 2) 选圈 class 1 常量色实绘 + 前置缺纹理拒绝 + 双跑确定性
    let mut reg = FallbackRegistry::new();
    let mut install = |file: &str, _ty: u32| Some(TextureKey::Path(file.to_string()));
    let s1 = reg
        .create_slot(
            CLASS_SELECTION_CIRCLE,
            "white.blp",
            [256.0, 256.0],
            [128.0, 128.0],
            [0.0, 0.0, 0.0],
            &mut install,
        )
        .unwrap();
    reg.slot_mut(s1).unwrap().color = 0xff40_80c0; // R=0x40, G=0x80, B=0xc0, A=0xff
    reg.slot_mut(s1).unwrap().flags |= SLOT_GATE_40;
    let wi = walk::WalkInputs {
        view: walk::SplatView {
            x0: -512.0,
            y0: -512.0,
            x1: 512.0,
            y1: 512.0,
        },
        grid: &grid,
        water_level: None,
        color: vertex_color::ColorInputs {
            shadow_image_color: SHADOW_IMAGE_COLOR_LOCAL,
            fog_at: &|_| 0xffff_ffff,
            water_lut_at: &|_| 0xffff_ffff,
        },
        block_visible: &|_| true,
        frustum: &|_| true,
    };
    walk::refresh(&mut reg, &wi);

    // 2a) gpu: None → 零 GPU 呈现，与 splats: None 逐位相同
    let out_cpu_only = f3d
        .render_frame(
            &device,
            &queue,
            &view,
            RenderFrame {
                terrain: TerrainLayer::None,
                model: ModelSlot::Absent,
                world_models: None,
                model_anim_ms: None,
                hud: &empty_hud,
                hud_textures: &hud_tex,
                camera: None,
                splats: Some(SplatFrame {
                    registry: &reg,
                    load_flag: false,
                    ubersplat_gate: false,
                    shadow_fallback_gate: false,
                    class3_enabled: false,
                    single_slot: None,
                    single_slot_enabled: false,
                    colors: SplatColorInputs::LOCAL_MISCDATA,
                    gpu: None,
                }),
            },
            CLEAR,
        )
        .expect("仅 CPU 提交帧");
    assert_eq!(out_cpu_only.splat_gpu_draws, 0);
    assert_eq!(readback_rgba(&device, &queue, &target), fb_none);

    // 2b) gpu: Some 缺纹理 → 前置结构化拒绝 SplatTextureMissing
    let err = f3d
        .render_frame(
            &device,
            &queue,
            &view,
            RenderFrame {
                terrain: TerrainLayer::None,
                model: ModelSlot::Absent,
                world_models: None,
                model_anim_ms: None,
                hud: &empty_hud,
                hud_textures: &hud_tex,
                camera: None,
                splats: Some(SplatFrame {
                    registry: &reg,
                    load_flag: false,
                    ubersplat_gate: false,
                    shadow_fallback_gate: false,
                    class3_enabled: false,
                    single_slot: None,
                    single_slot_enabled: false,
                    colors: SplatColorInputs::LOCAL_MISCDATA,
                    gpu: Some(SplatGpuInputs {
                        view_proj: vp,
                        textures: &[],
                        fog: None,
                        lights: &[],
                        light_origin: [0.0; 3],
                    }),
                }),
            },
            CLEAR,
        )
        .unwrap_err();
    assert_eq!(
        err,
        Frame3dError::SplatTextureMissing {
            layer: 7,
            slot: s1,
            texture: key_white.clone(),
        }
    );

    // 2c) 正常实绘选圈真像素 + 双跑逐位一致
    let tex_map = [(key_white.clone(), &tex_white)];
    let run_s1 = |f3d: &mut Frame3d| {
        let out = f3d
            .render_frame(
                &device,
                &queue,
                &view,
                RenderFrame {
                    terrain: TerrainLayer::None,
                    model: ModelSlot::Absent,
                    world_models: None,
                    model_anim_ms: None,
                    hud: &empty_hud,
                    hud_textures: &hud_tex,
                    camera: None,
                    splats: Some(SplatFrame {
                        registry: &reg,
                        load_flag: false,
                        ubersplat_gate: false,
                        shadow_fallback_gate: false,
                        class3_enabled: false,
                        single_slot: None,
                        single_slot_enabled: false,
                        colors: SplatColorInputs::LOCAL_MISCDATA,
                        gpu: Some(SplatGpuInputs {
                            view_proj: vp,
                            textures: &tex_map,
                            fog: None,
                            lights: &[],
                            light_origin: [0.0; 3],
                        }),
                    }),
                },
                CLEAR,
            )
            .expect("选圈 GPU 实绘");
        assert_eq!(out.splat_gpu_draws, 1);
        readback_rgba(&device, &queue, &target)
    };
    let fb_s1_a = run_s1(&mut f3d);
    let fb_s1_b = run_s1(&mut f3d);
    assert_eq!(fb_s1_a, fb_s1_b, "WARP 双跑逐位确定");
    assert_ne!(fb_s1_a, fb_none, "叠层 GPU pass 真实改变像素");
    let px = center_px(&fb_s1_a);
    assert!(
        (px[0] as i32 - 0x40).abs() <= 1
            && (px[1] as i32 - 0x80).abs() <= 1
            && (px[2] as i32 - 0xc0).abs() <= 1
            && px[3] == 255,
        "选圈中心像素应匹配 BGRA→RGBA 洗牌常量色 [0x40,0x80,0xc0,0xff]，实得 {px:?}"
    );

    // 3) 硬件 GL_FOG 真像素：正交 clip.w=1.0 落入 [0.0, 2.0] 中点 ⇒ f=0.5 混蓝色雾 [0,0,1]
    let fog_blue = SceneFog {
        mode: 0,
        start: 0.0,
        end: 2.0,
        density: 0.5,
        color: [0.0, 0.0, 1.0],
    };
    let out_fog = f3d
        .render_frame(
            &device,
            &queue,
            &view,
            RenderFrame {
                terrain: TerrainLayer::None,
                model: ModelSlot::Absent,
                world_models: None,
                model_anim_ms: None,
                hud: &empty_hud,
                hud_textures: &hud_tex,
                camera: None,
                splats: Some(SplatFrame {
                    registry: &reg,
                    load_flag: false,
                    ubersplat_gate: false,
                    shadow_fallback_gate: false,
                    class3_enabled: false,
                    single_slot: None,
                    single_slot_enabled: false,
                    colors: SplatColorInputs::LOCAL_MISCDATA,
                    gpu: Some(SplatGpuInputs {
                        view_proj: vp,
                        textures: &tex_map,
                        fog: Some(fog_blue),
                        lights: &[],
                        light_origin: [0.0; 3],
                    }),
                }),
            },
            CLEAR,
        )
        .expect("带雾实绘");
    assert_eq!(out_fog.splat_gpu_draws, 1);
    let px_fog = center_px(&readback_rgba(&device, &queue, &target));
    // f=0.5: R≈0x20, G≈0x40, B≈0x60+0x80=0xe0
    assert!(
        (px_fog[0] as i32 - 0x20).abs() <= 2
            && (px_fog[1] as i32 - 0x40).abs() <= 2
            && (px_fog[2] as i32 - 0xe0).abs() <= 2,
        "硬件 GL_FOG 50% 蓝雾混合失配，实得 {px_fog:?}"
    );

    // 4) Alpha test 0x3c808081 (GL_GEQUAL 4/255) 临界 discard 真像素
    let mut reg_alpha = FallbackRegistry::new();
    let sa3 = reg_alpha
        .create_slot(
            CLASS_SELECTION_CIRCLE,
            "a3.blp",
            [256.0, 256.0],
            [128.0, 128.0],
            [0.0; 3],
            &mut install,
        )
        .unwrap();
    reg_alpha.slot_mut(sa3).unwrap().flags |= SLOT_GATE_40;
    walk::refresh(&mut reg_alpha, &wi);
    let map_a3 = [(key_a3.clone(), &tex_alpha3)];
    f3d.render_frame(
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::None,
            model: ModelSlot::Absent,
            world_models: None,
            model_anim_ms: None,
            hud: &empty_hud,
            hud_textures: &hud_tex,
            camera: None,
            splats: Some(SplatFrame {
                registry: &reg_alpha,
                load_flag: false,
                ubersplat_gate: false,
                shadow_fallback_gate: false,
                class3_enabled: false,
                single_slot: None,
                single_slot_enabled: false,
                colors: SplatColorInputs::LOCAL_MISCDATA,
                gpu: Some(SplatGpuInputs {
                    view_proj: vp,
                    textures: &map_a3,
                    fog: None,
                    lights: &[],
                    light_origin: [0.0; 3],
                }),
            }),
        },
        CLEAR,
    )
    .expect("alpha=3 实绘");
    assert_eq!(
        center_px(&readback_rgba(&device, &queue, &target)),
        [0, 0, 0, 255],
        "alpha=3/255 必须被片元 discard，保持清屏黑"
    );

    reg_alpha.slot_mut(sa3).unwrap().texture = Some(key_a4.clone());
    let map_a4 = [(key_a4.clone(), &tex_alpha4)];
    f3d.render_frame(
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::None,
            model: ModelSlot::Absent,
            world_models: None,
            model_anim_ms: None,
            hud: &empty_hud,
            hud_textures: &hud_tex,
            camera: None,
            splats: Some(SplatFrame {
                registry: &reg_alpha,
                load_flag: false,
                ubersplat_gate: false,
                shadow_fallback_gate: false,
                class3_enabled: false,
                single_slot: None,
                single_slot_enabled: false,
                colors: SplatColorInputs::LOCAL_MISCDATA,
                gpu: Some(SplatGpuInputs {
                    view_proj: vp,
                    textures: &map_a4,
                    fog: None,
                    lights: &[],
                    light_origin: [0.0; 3],
                }),
            }),
        },
        CLEAR,
    )
    .expect("alpha=4 实绘");
    let px_a4 = center_px(&readback_rgba(&device, &queue, &target));
    assert!(
        px_a4[0] >= 3,
        "alpha=4/255 通过 GEQUAL(0x3c808081) 与黑底混合出红色通道 ≥3，实得 {px_a4:?}"
    );

    // 5) class 4 UberSplat 站 19 色刷 + Lighting ON 真像素（无灯黑 vs 方向白灯亮）
    let mut reg_u = FallbackRegistry::new();
    let mut mgr_u = CTerrainUberSplats::new();
    let hu = mgr_u
        .create(
            &UberSplatCreateParams {
                pos: [0.0; 3],
                radius: 128.0,
                start_color: 0xff00_0000,
                mid_color: 0xff00_c864, // R=0, G=200, B=100, A=255
                end_color: 0,
                birth_time: 0.0,
                pause_time: 0.0,
                decay_time: 1.0,
                file: "white.blp",
            },
            &mut reg_u,
            &mut install,
        )
        .unwrap();
    mgr_u.set_render_always(hu, true, &mut reg_u);
    walk::refresh(&mut reg_u, &wi);
    mgr_u.station19_prepare(true, &mut reg_u);
    // 无灯：GL_LIGHT_MODEL_AMBIENT 恒黑 → RGB=0
    f3d.render_frame(
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::None,
            model: ModelSlot::Absent,
            world_models: None,
            model_anim_ms: None,
            hud: &empty_hud,
            hud_textures: &hud_tex,
            camera: None,
            splats: Some(SplatFrame {
                registry: &reg_u,
                load_flag: false,
                ubersplat_gate: true,
                shadow_fallback_gate: false,
                class3_enabled: false,
                single_slot: None,
                single_slot_enabled: false,
                colors: SplatColorInputs::LOCAL_MISCDATA,
                gpu: Some(SplatGpuInputs {
                    view_proj: vp,
                    textures: &tex_map,
                    fog: None,
                    lights: &[],
                    light_origin: [0.0; 3],
                }),
            }),
        },
        wgpu::Color {
            r: 0.5,
            g: 0.5,
            b: 0.5,
            a: 1.0,
        },
    )
    .expect("UberSplat 无灯实绘");
    assert_eq!(
        center_px(&readback_rgba(&device, &queue, &target)),
        [0, 0, 0, 255],
        "class 4 Lighting ON 无灯覆盖灰底成黑（GL_COLOR_MATERIAL + 恒黑环境光）"
    );
    // 加自上而下方向白光（方向 [0,0,-1] → to_light=[0,0,1]，法线 [0,0,1] → ndl=1）
    let sun = [EngineLight {
        enabled: true,
        kind: LightKind::Directional,
        pos: [0.0, 0.0, -1.0],
        diffuse: [1.0, 1.0, 1.0],
        diffuse_scale: 1.0,
        ambient: [0.0, 0.0, 0.0],
        ambient_scale: 0.0,
    }];
    f3d.render_frame(
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::None,
            model: ModelSlot::Absent,
            world_models: None,
            model_anim_ms: None,
            hud: &empty_hud,
            hud_textures: &hud_tex,
            camera: None,
            splats: Some(SplatFrame {
                registry: &reg_u,
                load_flag: false,
                ubersplat_gate: true,
                shadow_fallback_gate: false,
                class3_enabled: false,
                single_slot: None,
                single_slot_enabled: false,
                colors: SplatColorInputs::LOCAL_MISCDATA,
                gpu: Some(SplatGpuInputs {
                    view_proj: vp,
                    textures: &tex_map,
                    fog: None,
                    lights: &sun,
                    light_origin: [0.0; 3],
                }),
            }),
        },
        CLEAR,
    )
    .expect("UberSplat 有灯实绘");
    let px_lit = center_px(&readback_rgba(&device, &queue, &target));
    assert!(
        px_lit[0] <= 1
            && (px_lit[1] as i32 - 200).abs() <= 1
            && (px_lit[2] as i32 - 100).abs() <= 1,
        "class 4 受方向白光应呈现 mid_color [0,200,100]，实得 {px_lit:?}"
    );

    // 6) 逐顶点 FOW (E8) + D.1 影常量色真像素
    let luts = FogLutSet::build(&FogOfWarColors::MISCDATA_LOCAL, TABLE0_START_COLOR);
    let mut fow = FowLookupGrid::from_lut_set(8, 8, -512.0, -512.0, &luts, false, FogDepth::Rgba8);
    // 全图设 fog=0x80 → 表 2[0x80]=0xff404060
    fow.fog_grid.fill(0x80);
    let mut reg_fow = FallbackRegistry::new();
    let sf = reg_fow
        .create_slot(
            CLASS_SHADOW,
            "white.blp",
            [256.0, 256.0],
            [128.0, 128.0],
            [0.0; 3],
            &mut install,
        )
        .unwrap();
    let s_ref = reg_fow.slot_mut(sf).unwrap();
    s_ref.color = 0xffff_ffff;
    s_ref.flags |= SLOT_GATE_40 | SLOT_FOG | SLOT_WATER_ALPHA;
    let wi_fow = walk::WalkInputs {
        view: wi.view,
        grid: &grid,
        water_level: None,
        color: vertex_color::ColorInputs {
            shadow_image_color: 0xffff_ffff,
            fog_at: &|p| fow_vertex_color(&fow, p),
            water_lut_at: &|_| 0xffff_ffff,
        },
        block_visible: &|_| true,
        frustum: &|_| true,
    };
    walk::refresh(&mut reg_fow, &wi_fow);
    f3d.render_frame(
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::None,
            model: ModelSlot::Absent,
            world_models: None,
            model_anim_ms: None,
            hud: &empty_hud,
            hud_textures: &hud_tex,
            camera: None,
            splats: Some(SplatFrame {
                registry: &reg_fow,
                load_flag: false,
                ubersplat_gate: false,
                shadow_fallback_gate: true,
                class3_enabled: false,
                single_slot: None,
                single_slot_enabled: false,
                colors: SplatColorInputs::new(0xffff_ffff),
                gpu: Some(SplatGpuInputs {
                    view_proj: vp,
                    textures: &tex_map,
                    fog: None,
                    lights: &[],
                    light_origin: [0.0; 3],
                }),
            }),
        },
        CLEAR,
    )
    .expect("FOW 逐顶点影实绘");
    let px_fow = center_px(&readback_rgba(&device, &queue, &target));
    assert!(
        (px_fow[0] as i32 - 0x40).abs() <= 1
            && (px_fow[1] as i32 - 0x40).abs() <= 1
            && (px_fow[2] as i32 - 0x60).abs() <= 1,
        "E8 FOW 逐顶点查色表 2[0x80]=0xff404060 真像素失配，实得 {px_fow:?}"
    );

    // 7) 深度测试 LEQUAL (class 1) 被遮挡 vs ALWAYS (class 2) 穿透遮挡真像素
    // 遮挡模型位于 z=50（更近：ndc_z = 0.9 - 0.4 = 0.5），叠层位于 z≈3/0（更远：ndc_z ≈ 0.876/0.9）
    let mut occ = [make_occluder_model(&device, &queue, format, 50.0)];
    let ident: [f32; 16] = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    let draws_occ = [WorldModelDraw {
        renderer: 0,
        world: ident,
    }];
    // 先取仅遮挡模型颜色
    f3d.render_frame(
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::None,
            model: ModelSlot::Absent,
            world_models: Some(WorldModels {
                renderers: &mut occ,
                draws: &draws_occ,
                view_proj: vp,
                anim_ms: None,
                particles: None,
            }),
            model_anim_ms: None,
            hud: &empty_hud,
            hud_textures: &hud_tex,
            camera: None,
            splats: None,
        },
        CLEAR,
    )
    .expect("仅遮挡模型");
    let px_occ = center_px(&readback_rgba(&device, &queue, &target));
    assert!(px_occ[0] > 50, "遮挡模型应非黑，实得 {px_occ:?}");

    // 7a) 后方 class 1 (LEQUAL) 被遮挡，中心像素与遮挡模型相同
    f3d.render_frame(
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::None,
            model: ModelSlot::Absent,
            world_models: Some(WorldModels {
                renderers: &mut occ,
                draws: &draws_occ,
                view_proj: vp,
                anim_ms: None,
                particles: None,
            }),
            model_anim_ms: None,
            hud: &empty_hud,
            hud_textures: &hud_tex,
            camera: None,
            splats: Some(SplatFrame {
                registry: &reg, // s1: class 1 (LEQUAL), z=3.0 < 50.0
                load_flag: false,
                ubersplat_gate: false,
                shadow_fallback_gate: false,
                class3_enabled: false,
                single_slot: None,
                single_slot_enabled: false,
                colors: SplatColorInputs::LOCAL_MISCDATA,
                gpu: Some(SplatGpuInputs {
                    view_proj: vp,
                    textures: &tex_map,
                    fog: None,
                    lights: &[],
                    light_origin: [0.0; 3],
                }),
            }),
        },
        CLEAR,
    )
    .expect("LEQUAL 遮挡测试");
    assert_eq!(
        center_px(&readback_rgba(&device, &queue, &target)),
        px_occ,
        "class 1 (LEQUAL) 在 z=3 位于遮挡体 z=50 之后，必须被深度测试剔除"
    );

    // 7b) 后方 class 2 (ALWAYS) 穿透遮挡体绘出红色 [0xff, 0x00, 0x00]
    let mut reg_m2 = FallbackRegistry::new();
    let sm2 = reg_m2
        .create_slot(
            CLASS_MARKER_2,
            "white.blp",
            [256.0, 256.0],
            [128.0, 128.0],
            [0.0; 3],
            &mut install,
        )
        .unwrap();
    reg_m2.slot_mut(sm2).unwrap().color = 0xffff_0000;
    reg_m2.slot_mut(sm2).unwrap().flags |= SLOT_GATE_40;
    walk::refresh(&mut reg_m2, &wi);
    f3d.render_frame(
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::None,
            model: ModelSlot::Absent,
            world_models: Some(WorldModels {
                renderers: &mut occ,
                draws: &draws_occ,
                view_proj: vp,
                anim_ms: None,
                particles: None,
            }),
            model_anim_ms: None,
            hud: &empty_hud,
            hud_textures: &hud_tex,
            camera: None,
            splats: Some(SplatFrame {
                registry: &reg_m2,
                load_flag: false,
                ubersplat_gate: false,
                shadow_fallback_gate: false,
                class3_enabled: false,
                single_slot: None,
                single_slot_enabled: false,
                colors: SplatColorInputs::LOCAL_MISCDATA,
                gpu: Some(SplatGpuInputs {
                    view_proj: vp,
                    textures: &tex_map,
                    fog: None,
                    lights: &[],
                    light_origin: [0.0; 3],
                }),
            }),
        },
        CLEAR,
    )
    .expect("ALWAYS 穿透测试");
    let px_always = center_px(&readback_rgba(&device, &queue, &target));
    assert_eq!(
        px_always,
        [255, 0, 0, 255],
        "class 2 (ALWAYS) 必须穿透 z=50 遮挡体覆盖中心为纯红"
    );
    let _ = (mat_mul, ndc_z_unit_range);
}
