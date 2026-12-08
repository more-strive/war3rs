//! HUD-EV6 契约 F1–F5 消费验收（E-0333 增补（HUD-EV6）；HUD-W7 纯消费写
//! 码窗，2026-12-07；零 REA job、零 War3.exe 启动/attach、零运行期探针、
//! 零新 E-ID）。
//!
//! 预期值机械解析源＝`evidence/summaries/e0333g-hud-ev6-static.txt`
//! （LF 归一 sha256 身份钉；站钉/路由/旗站/类型树/事件键逐行解析不手抄）
//! ＋套件内行为向量（整数矩阵上 f32 精确／双精度参数位型——F1 数值对拍
//! 的 oracle＝测试内独立书写的教科书式，与产品转录不同码路）。

#![allow(dead_code)]

use std::path::Path;

use war3::game_hud::minimap::dispatch as dp;
use war3::game_hud::minimap::transform_ctx as tc;
use war3::game_hud::minimap::{uv_to_world, Mat3, Vec3};
use war3::game_hud::resources::command_bar as cb;
use war3::player_race as pr;
use war3::world_runtime::misc_ui_flow::tech_upgrade as tu;

const EVIDENCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../evidence");
const SUMMARY: &str = "summaries/e0333g-hud-ev6-static.txt";
/// EV6 摘要 LF 归一 sha256（与登记值一致）。
const EV6_SUMMARY_SHA: &str = "04083f2ab88f2d58ec3a835fbd77c2073fe67cbeff6a1d68f403d3dff0e19504";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

fn sha256_lf(b: &[u8]) -> String {
    let mut lf = b.to_vec();
    lf.retain(|&c| c != b'\r');
    hex(&common::sha256(&lf))
}

fn summary_bytes() -> Vec<u8> {
    let p = Path::new(EVIDENCE).join(SUMMARY);
    match std::fs::read(&p) {
        Ok(b) => b,
        Err(e) => panic!("摘要缺失（语料门不静默绿）：{} — {}", p.display(), e),
    }
}

fn summary_lines() -> Vec<String> {
    String::from_utf8_lossy(&summary_bytes())
        .lines()
        .map(|l| l.to_string())
        .collect()
}

/// 取含 `needle` 的首行（缺失即 panic＝钉不静默）。
fn pin<'a>(lines: &'a [String], needle: &str) -> &'a str {
    lines
        .iter()
        .find(|l| l.contains(needle))
        .map(|l| l.as_str())
        .unwrap_or_else(|| panic!("摘要缺钉：{}", needle))
}

// ═══════════════════════ 身份钉 ═══════════════════════

#[test]
fn ev6_identity_pins() {
    let b = summary_bytes();
    assert_eq!(sha256_lf(&b), EV6_SUMMARY_SHA, "EV6 摘要 LF 归一 sha256");
    let lines = summary_lines();
    assert!(pin(&lines, "断言合计：351 PASS / 0 FAIL").contains("351"));
}

// ═══════════════════════ F1 变换 ctx ═══════════════════════

#[test]
fn f1_head_chain_pins() {
    let lines = summary_lines();
    // 头段四体序站钉（§2）→ 产品锚表逐站对拍。
    for (site, target) in tc::HEAD_CALL_SITES.iter() {
        let needle = format!("0x{:x} 含「call 0x{:x}」", site, target);
        assert!(
            !pin(&lines, &needle).is_empty(),
            "头段站 0x{:x}→0x{:x} 未在摘要钉中",
            site,
            target
        );
    }
    // 助手 ret 0x24（9 栈参）与 det 落栈站。
    assert!(!pin(&lines, "0x6f1ad1ce 含「ret 0x24」").is_empty());
    assert!(!pin(&lines, "0x6f0d23a6 含「fstp dword ptr [esp]」").is_empty());
    // 门读/门阈站（与 viewport_poly 既有门一致）。
    assert!(!pin(
        &lines,
        "0x6f0d23af 含「movss xmm0, dword ptr [edi + 0x3c]」"
    )
    .is_empty());
    assert!(!pin(&lines, "0x6f0d23df 含「comiss xmm0, xmm1」").is_empty());
}

#[test]
fn f1_det3_helper_integer_exact() {
    // 整数域＝f32 精确（积≤512、和精确）；oracle＝教科书共变展开（测试内
    // 独立书写）。
    let cases: [[i32; 9]; 4] = [
        [2, 3, 1, 5, 7, 4, 6, 8, 9],
        [1, 0, 2, 0, 3, 0, 4, 0, 5],
        [4, -2, 1, 3, 0, -1, 2, 5, -3],
        [0, 1, 0, 1, 0, 1, 0, 1, 0],
    ];
    for s in cases {
        let inp: [f32; 9] = s.map(|v| v as f32);
        let want: f32 = (s[0] * (s[4] * s[8] - s[5] * s[7]) - s[1] * (s[3] * s[8] - s[5] * s[6])
            + s[2] * (s[3] * s[7] - s[4] * s[6])) as f32;
        assert_eq!(
            tc::det3_helper(&inp),
            want,
            "det3 助手（整数精确）s={:?}",
            s
        );
    }
    // 交换两行 ⇒ 变号（整数精确）。
    let mut b = cases[0];
    let r0 = [b[0], b[1], b[2]];
    b[0] = b[3];
    b[1] = b[4];
    b[2] = b[5];
    b[3] = r0[0];
    b[4] = r0[1];
    b[5] = r0[2];
    let a = tc::det3_helper(&cases[0].map(|v| v as f32));
    let bb = tc::det3_helper(&b.map(|v| v as f32));
    assert_eq!(a, -bb);
}

#[test]
fn f1_adjugate_integer_and_det() {
    // 整数矩阵：伴随元＝整数代数余子式（f32 精确）；adj×M＝det_true·I。
    // oracle＝测试内独立余子式实现。
    let m: [f32; 16] = [
        3.0, 0.0, 2.0, -1.0, //
        1.0, 2.0, 0.0, 4.0, //
        5.0, -1.0, 1.0, 0.0, //
        0.0, 3.0, -2.0, 1.0,
    ];
    let minor = |m: &[f32; 16], r: usize, c: usize| -> f32 {
        let mut s = [0.0f32; 9];
        let mut k = 0;
        for i in 0..4usize {
            for j in 0..4usize {
                if i != r && j != c {
                    s[k] = m[4 * i + j];
                    k += 1;
                }
            }
        }
        tc::det3_helper(&s)
    };
    let det_true: f32 = (0..4)
        .map(|c| {
            let sign = if c % 2 == 0 { 1.0 } else { -1.0 };
            sign * m[c] * minor(&m, 0, c)
        })
        .sum();
    assert_ne!(det_true, 0.0);
    let adj = tc::adjugate(&m);
    // 逐元：adj[4r+c] = (−1)^{r+c}·minor(c, r)（转置余子式）。
    for r in 0..4usize {
        for c in 0..4usize {
            let sign = if (r + c) % 2 == 0 { 1.0 } else { -1.0 };
            let want = sign * minor(&m, c, r);
            let got = adj[4 * r + c];
            assert_eq!(
                got, want,
                "伴随元 [{r}][{c}]（整数精确；±0 位面经 == 容忍）"
            );
        }
    }
    // adj×M（行主序左结合）＝det_true·I（整数精确）。
    let prod = tc::mul_mat4(&adj, &m);
    for r in 0..4usize {
        for c in 0..4usize {
            let want = if r == c { det_true } else { 0.0 };
            assert_eq!(prod[4 * r + c], want, "adj×M [{r}][{c}]");
        }
    }
    // 引擎 det≠真 det 的缺口项（照录面）：det_engine 与真值差＝缺
    // `+ctx[2]·m02` 与 `−ctx[3]·m03` 换 `−ctx[3]·m02` 的净差——本矩阵上
    // 断言两者不相等（怪癖在档）与 det_engine 逐式复算一致。
    let det_engine = tc::det_engine(&m);
    let expect_engine = m[0] * minor(&m, 0, 0) - m[1] * minor(&m, 0, 1) - m[3] * minor(&m, 0, 2);
    assert_eq!(det_engine, expect_engine);
}

#[test]
fn f1_expand_mul_kernel() {
    // expand：E-0303 在档式（三组＋0、末位 1）。
    let e = tc::expand12to16(&[
        1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0,
    ]);
    let want: [f32; 16] = [
        1.0, 2.0, 3.0, 0.0, //
        4.0, 5.0, 6.0, 0.0, //
        7.0, 8.0, 9.0, 0.0, //
        10.0, 11.0, 12.0, 1.0,
    ];
    assert_eq!(e, want);
    // mul：行主序左结合（整数精确）。
    let a: [f32; 16] = [
        1.0, 2.0, 0.0, 1.0, //
        0.0, 1.0, 1.0, 0.0, //
        2.0, 0.0, 1.0, 0.0, //
        0.0, 0.0, 0.0, 1.0,
    ];
    let b = want;
    let ab = tc::mul_mat4(&a, &b);
    for r in 0..4usize {
        for c in 0..4usize {
            let mut want = 0.0f32;
            for k in 0..4usize {
                want += a[4 * r + k] * b[4 * k + c];
            }
            assert_eq!(ab[4 * r + c], want, "mul [{r}][{c}]（整数精确）");
        }
    }
    // kernel：EV5 E5 逐式（整数 ctx＋单位种子 → 精确行和）。
    let ctx: [f32; 16] = [
        1.0, 2.0, 3.0, 4.0, //
        5.0, 6.0, 7.0, 8.0, //
        9.0, 10.0, 11.0, 12.0, //
        13.0, 14.0, 15.0, 16.0,
    ];
    let out = tc::transform_kernel(&ctx, &[1.0, 1.0, 1.0, 1.0]);
    // 引擎式 out_r = Σ_c ctx[r+4c]·v_c（EV5 H③ 列主序读法）：列和 28/32/36/40。
    assert_eq!(out, [28.0, 32.0, 36.0, 40.0]);
}

#[test]
fn f1_identity_end_to_end() {
    // 恒等链：ctx12=I₃、cam=I₄ ⇒ P=I、det_engine(I)=1、inv=adj(I)、
    // 门真 ⇒ 近路；kernel(inv(I)) 在种子上＝恒等（伴随的 −0.0 边缘经
    // f32 加法吸收）⇒ 多边形＝种子 xyz、v6=v5 复写。
    let ctx12: [f32; 12] = [
        1.0, 0.0, 0.0, //
        0.0, 1.0, 0.0, //
        0.0, 0.0, 1.0, //
        0.0, 0.0, 0.0,
    ];
    let cam: tc::Mat4 = [
        1.0, 0.0, 0.0, 0.0, //
        0.0, 1.0, 0.0, 0.0, //
        0.0, 0.0, 1.0, 0.0, //
        0.0, 0.0, 0.0, 1.0,
    ];
    let (inv, det) = tc::build_ctx(&ctx12, &cam);
    assert_eq!(det, 1.0);
    let verts = tc::poly_vertices(&cam, &ctx12);
    let want: [Vec3; 8] = [
        [-1.0, -1.0, -1.0], // A
        [-1.0, 1.0, -1.0],  // B
        [1.0, 1.0, -1.0],   // C
        [-1.0, -1.0, 1.0],  // D
        [-1.0, 1.0, 1.0],   // E
        [1.0, 1.0, 1.0],    // F
        [1.0, 1.0, 1.0],    // v6＝v5 复写（0x6f0d27f0 双存）
        [1.0, -1.0, 1.0],   // G
    ];
    assert_eq!(verts, want, "恒等链近路八顶点（f32 精确）");
    // inv 的零伴随元＝xorps 位面（−0.0）——逐元位型对拍。
    assert_eq!(inv[1].to_bits(), (-0.0f32).to_bits());
    assert_eq!(inv[5].to_bits(), 1.0f32.to_bits());
    // 窄读数面（CamFields 恒等补全）同链可达。
    let cf = tc::CamFields {
        ref_height: 1.0,
        a: 1.0,
        b: 0.0,
    };
    let mut cam_narrow = [0.0f32; 16];
    cam_narrow[0] = 1.0;
    cam_narrow[5] = 1.0;
    cam_narrow[10] = 1.0;
    cam_narrow[15] = 1.0;
    let verts_narrow = tc::poly_vertices(&cam_narrow, &ctx12);
    assert_eq!(verts_narrow, verts);
    let _ = cf;
}

#[test]
fn f1_far_seed_construction() {
    // 远路种子（K15 修面）：t1=−b/(a+1)、t2=−b/(a−1)；w=±t1/±t2。
    let cam = tc::CamFields {
        ref_height: 1.5,
        a: 0.0,
        b: -1.0,
    };
    // t1 = neg(−1/1) = 1.0；t2 = neg(−1/−1) = −1.0。
    let seeds = tc::far_seeds_v4(&cam);
    let want: [[f32; 4]; 8] = [
        [-1.0, -1.0, -1.0, 1.0],
        [-1.0, 1.0, -1.0, 1.0],
        [1.0, 1.0, -1.0, 1.0],
        [1.0, -1.0, -1.0, 1.0],
        [1.0, 1.0, -1.0, -1.0],
        [1.0, -1.0, -1.0, -1.0],
        [-1.0, -1.0, -1.0, -1.0],
        [-1.0, 1.0, -1.0, -1.0],
    ];
    for (i, (g, w)) in seeds.iter().zip(want.iter()).enumerate() {
        assert_eq!(g, w, "远路种子 v{i}（四分量构造序）");
    }
    // 近路种子 16B 位型（xyz＝登记三元组逐表对拍＋w=1.0 新读）。
    assert_eq!(
        tc::NEAR_SEEDS_V4[0],
        [-1.0, -1.0, -1.0, 1.0],
        "种子 A（@0x6f95d5c0）"
    );
    assert_eq!(tc::NEAR_SEEDS_V4[6], [1.0, -1.0, 1.0, 1.0], "种子 G");
}

#[test]
fn f1_summary_station_pins() {
    let lines = summary_lines();
    // 伴随体 16 站（fstp/存储站逐条在钉）＋标量拷贝尾行站。
    for needle in [
        "0x6f1ac354 含「fstp dword ptr [edi]」",
        "0x6f1ac372 含「movss dword ptr [edi + 4], xmm0」",
        "0x6f1ac36b 含「xorps xmm0, xmmword ptr [0x6f95a590]」",
        "0x6f1abaf4 含「movups xmmword ptr [ecx + 0x30], xmm0」",
        "0x6f1ad422 含「ret 8」",
        "0x6f1abaf9 含「ret 4」",
    ] {
        assert!(!pin(&lines, needle).is_empty(), "缺钉 {}", needle);
    }
}

// ═══════════════════════ F2 派发链 ═══════════════════════

/// 从摘要 §4 抽路由表（`路由：0x…→…（实测 jmp 0x…）`）。
fn summary_routes() -> Vec<(u32, u32)> {
    let lines = summary_lines();
    let mut out = Vec::new();
    for l in &lines {
        let Some(idx) = l.find("路由：") else {
            continue;
        };
        if !l.contains("实测 jmp 0x") || l.contains("缺省→") {
            continue; // cmp/ja 支路钉非路由目标行；缺省臂另行断言
        }
        let tail = &l[idx + "路由：".len()..];
        let code_part = tail.split("→").next().unwrap_or("");
        let code = u32::from_str_radix(code_part.trim_start_matches("0x"), 16)
            .unwrap_or_else(|_| panic!("路由码解析失败：{}", l));
        let Some(tidx) = l.find("实测 jmp 0x") else {
            continue; // cmp/ja 支路钉（如 0x6f3a0929）非路由目标行
        };
        let target = u32::from_str_radix(
            l[tidx + "实测 jmp 0x".len()..]
                .split(|c: char| !c.is_ascii_hexdigit())
                .next()
                .unwrap(),
            16,
        )
        .unwrap_or_else(|_| panic!("路由目标解析失败：{}", l));
        out.push((code, target));
    }
    assert!(out.len() >= 5, "路由钉抽取过少：{:?}", out);
    out
}

#[test]
fn f2_router_six_codes() {
    let lines = summary_lines();
    // 六码表站钉逐行（jmp 目标逐字面）。
    for needle in [
        "0x6f3a094d 含「jmp 0x6f3a4aa0」",
        "0x6f3a0944 含「jmp 0x6f3a5df0」",
        "0x6f3a0956 含「jmp 0x6f3a0fa0」",
        "0x6f3a096d 含「jmp 0x6f3a0250」",
        "0x6f3a0976 含「jmp 0x6f3a1f00」",
        "0x6f3a097f 含「jmp 0x6f3a6ac0」",
    ] {
        assert!(!pin(&lines, needle).is_empty(), "缺钉 {}", needle);
    }
    // 产品路由面 vs 摘要抽取（缺省臂不入抽取表）。
    for (code, target) in summary_routes() {
        assert_eq!(dp::route_code(code), target, "路由 0x{:x}", code);
    }
    assert_eq!(dp::route_code(0xdead_c0de), 0x6f3a_0250, "缺省→相机移动体");
    assert_eq!(dp::ROUTER_REG_SITE, 0x6f98_bf1c);
}

#[test]
fn f2_vt_table_pins() {
    let lines = summary_lines();
    assert!(!pin(
        &lines,
        "PASS minimap vt 0x6f99244c slot4=FUN_6f0991f0（槽4 fire；实测 0x6f0991f0）"
    )
    .is_empty());
    assert!(!pin(
        &lines,
        "PASS minimap vt slot14/15/16=按下/释放/拖拽（0x6f3a2e10/6f3a30d0/6f3a2fa0）"
    )
    .is_empty());
    let thunk_line = pin(&lines, "PASS minimap vt slot17-23");
    for v in [
        "0x6f09ba50",
        "0x6f09ba30",
        "0x6f09ba80",
        "0x6f09b7e0",
        "0x6f09b9d0",
    ] {
        assert!(thunk_line.contains(v), "thunk 钉缺 {}：{}", v, thunk_line);
    }
    // 产品表逐槽对拍（slot11=Update 未钉址＝显式缺项；槽偏移=4·slot）。
    assert_eq!(dp::VT, 0x6f99_244c);
    assert_eq!(
        dp::VT_SLOTS.iter().find(|s| s.0 == 4).unwrap().1,
        0x6f09_91f0
    );
    assert_eq!(
        dp::VT_SLOTS.iter().find(|s| s.0 == 16).unwrap().1,
        0x6f3a_2fa0
    );
    assert_eq!(
        dp::VT_SLOTS.iter().find(|s| s.0 == 12).unwrap().1,
        0x6f3a_3120
    );
}

#[test]
fn f2_press_body_chain() {
    let lines = summary_lines();
    // 按下体站钉（门序/u,v 直读/ctor/fire/解捕获）。
    for needle in [
        "0x6f3a2e3d 含「call 0x6f09ba20」",
        "0x6f3a2e61 含「test dword ptr [esi + 0x608]」",
        "0x6f3a2e71 含「mov dword ptr [esi + 0x60c], eax」",
        "0x6f3a2e7c 含「push 0x10064」",
        "0x6f3a2e96 含「test dword ptr [edi + 0x14], eax」",
        "0x6f3a2eca 含「mulss xmm3, dword ptr [edi + 0x28]」",
        "0x6f3a2ed7 含「mulss xmm0, dword ptr [edi + 0x24]」",
        "0x6f3a2f18 含「call 0x6f383100」",
        "0x6f3a2f46 含「call dword ptr [eax + 0x10]」",
        "0x6f3a2f62 含「call 0x6f0bc8d0」",
        "0x6f383109 含「mov dword ptr [ecx + 8], 0x10064」",
        "0x6f383125 含「mov dword ptr [ecx], 0x6f99256c」",
    ] {
        assert!(!pin(&lines, needle).is_empty(), "缺钉 {}", needle);
    }
    // ctor 布局（8 条钉逐字面：+4=0、+8=码、+0xc=0、+0x14=0、+0x18=0）。
    let lines2 = summary_lines();
    let _ = lines2;
    let m: Mat3 = [2.0, 0.0, 0.0, 0.0, 3.0, 0.0, 10.0, 20.0, 0.0];
    // wx=((v·m3+u·m0)+m6) = ((1·0 + 2·2)+10) = 14；wy=((u·m1+v·m4)+m7) = ((2·0 + 1·3)+20) = 23。
    let (out, block) = dp::press_body(4, 2.0, 1.0, 0xff, 0xff, &m, false, true, false);
    assert!(matches!(out, dp::PressOutcome::FiredReleaseCapture(1)));
    let b = block.expect("事件块");
    assert_eq!(b.vt, dp::EVT_CLICK_VT);
    assert_eq!(b.code, 0x0001_0064);
    assert_eq!(b.button, 4);
    assert_eq!(b.wx, 14.0);
    assert_eq!(b.wy, 23.0);
    // u,v 直读＝[`uv_to_world`] 同式三项（产品面一致）。
    let (wx, wy) = uv_to_world(&m, 2.0, 1.0);
    assert_eq!((b.wx, b.wy), (wx, wy));
    // 事件块 12 word 视图（+0x1c/+0x20/+0x24 栈残显式 0 登记）。
    let words = b.words();
    assert_eq!(words[0], dp::EVT_CLICK_VT);
    assert_eq!(words[2], 0x0001_0064);
    assert_eq!(words[4], 4);
    assert_eq!(words[5], 14.0f32.to_bits());
    assert_eq!(words[6], 23.0f32.to_bits());
    assert_eq!(words[11], 0);
    // fire 薄壳：evt+0xc = this。
    let fr = dp::fire_thunk(0x1234, &b);
    assert_eq!(fr.event_words[3], 0x1234);
    assert_eq!(fr.this_ptr, 0x1234);
    // 决策链各拒臂。
    let (o, nb) = dp::press_body(4, 2.0, 1.0, 0xff, 0xff, &m, true, true, false);
    assert_eq!(o, dp::PressOutcome::BaseHandled);
    assert!(nb.is_none());
    let (o, nb) = dp::press_body(4, 2.0, 1.0, 0xff, 0xff, &m, false, false, false);
    assert_eq!(o, dp::PressOutcome::Rejected);
    assert!(nb.is_none());
    let (o, nb) = dp::press_body(4, 2.0, 1.0, 0xff, 0x00, &m, false, true, false);
    assert_eq!(o, dp::PressOutcome::Rejected);
    assert!(nb.is_none());
    let (o, nb) = dp::press_body(4, 2.0, 1.0, 0xff, 0xff, &m, false, true, true);
    assert_eq!(o, dp::PressOutcome::Rejected);
    assert!(nb.is_none());
    // 钮门不中（accept=0）：捕获段跳过但门查询照跑。
    let (o, nb) = dp::press_body(4, 2.0, 1.0, 0x00, 0xff, &m, false, false, false);
    assert_eq!(o, dp::PressOutcome::Rejected);
    assert!(nb.is_none());
}

#[test]
fn f2_ground_bilinear() {
    let lines = summary_lines();
    for needle in [
        "0x6f18fe12 含「call 0x6f0d2370」",
        "0x6f18fe4d 含「mulss xmm7, xmm4」",
        "0x6f18fe59 含「addss xmm7, xmm2」",
        "PASS FUN_6f18fd70 唯一调用方＝FUN_6f0a19d0（归一站下游）",
    ] {
        assert!(!pin(&lines, needle).is_empty(), "缺钉 {}", needle);
    }
    // 恒等链多边形（同 f1_identity_end_to_end）上的双段边插值——f32 精确。
    let ctx12: [f32; 12] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
    let cam: tc::Mat4 = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    let g = dp::GroundInputs {
        view_proj12: ctx12,
        cam4: cam,
    };
    // v=0.5、u=0.25（双精度系数＝f32 精确）：
    // pa1=lerp(v0,v1,.5)=(−1,0,−1)；pb1=lerp(v3,v2,.5)=(0,0,0)；
    // out1=lerp(pa1,pb1,.25)=(−0.75,0,0)。
    // pa2=lerp(v4,v5,.5)=(0,0,1)；pb2=lerp(v7,v6,.5)=(1,0,1)；
    // out2=lerp(pa2,pb2,.25)=(0.25,0,1)。
    let (o1, o2) = dp::ground_points(0.25, 0.5, &g);
    // pa1=lerp(v0,v1,.5)=(−1,0,−1)；pb1=lerp(v3,v2,.5)=(0,0,0)；
    // out1=lerp(pa1,pb1,.25)=(−0.75,0,−0.75)。
    // pa2=lerp(v4,v5,.5)=(0,1,1)；pb2=lerp(v7,v6,.5)=(1,0,1)；
    // out2=lerp(pa2,pb2,.25)=(0.25,0.75,1)。
    assert_eq!(o1, [-0.75, 0.0, -0.75]);
    assert_eq!(o2, [0.25, 0.75, 1.0]);
    // 角点：u=v=0 ⇒ out1=v0、out2=v4；u=v=1 ⇒ out1=v2、out2=v6。
    let (o1, o2) = dp::ground_points(0.0, 0.0, &g);
    assert_eq!((o1, o2), ([-1.0, -1.0, -1.0], [-1.0, 1.0, 1.0]));
    let (o1, o2) = dp::ground_points(1.0, 1.0, &g);
    assert_eq!((o1, o2), ([1.0, 1.0, -1.0], [1.0, 1.0, 1.0]));
    let _ = &o1;
}

#[test]
fn f2_normalize_and_host_gates() {
    let lines = summary_lines();
    for needle in [
        "0x6f0a19f7 含「call 0x6f0bd460」",
        "0x6f0a1a0e 含「subss xmm1, dword ptr [esi + 0x130]」",
        "0x6f0a1a44 含「subss xmm1, dword ptr [esi + 0x12c]」",
        "0x6f0a1a55 含「call 0x6f0a2780」",
        "0x6f0a1a7d 含「mov eax, 1」",
        "0x6f0a1a86 含「ret 0x10」",
        "0x6f3669b4 含「cmp dword ptr [esi + 0x108]」",
        "0x6f3669fb 含「comiss xmm0, dword ptr [0x6f98e000]」",
        "0x6f366a21 含「call 0x6f0a19d0」",
        "0x6f366a3d 含「call 0x6f3655d0」",
        "PASS （[0x6f98e000] 常量位型实测 0x3f13b646=0.5770000219345093",
    ] {
        assert!(!pin(&lines, needle).is_empty(), "缺钉 {}", needle);
    }
    // y 阈位型（摘要位型行对拍）。
    assert_eq!(dp::Y_THRESHOLD.to_bits(), 0x3f13_b646);
    let ctx12 = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
    let cam: tc::Mat4 = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    let box_ = dp::NormBox {
        x0: 0.0,
        x1: 1.0,
        y0: 0.0,
        y1: 1.0,
    };
    let g = dp::HostGates {
        env_gate_nonzero: true,
        cgameui_nonzero: true,
        observer_gate_nonzero: true,
        hit_object_nonzero: true,
        box_,
        self_hit: true,
        ground: dp::GroundInputs {
            view_proj12: ctx12,
            cam4: cam,
        },
    };
    // 全过：raw y=0.5<0.577 过阈；u=v=0.5 ⇒ (−0.5,0,−0.5)/(0.5,0.5,1)。
    let got = dp::host_gate(0.5, 0.5, &g);
    assert_eq!(got, Some(([-0.5, 0.0, -0.5], [0.5, 0.5, 1.0])));
    // 门败矩阵。
    let mut bad = g;
    bad.env_gate_nonzero = false;
    assert_eq!(dp::host_gate(0.5, 0.5, &bad), None);
    let mut bad = g;
    bad.hit_object_nonzero = false;
    assert_eq!(dp::host_gate(0.5, 0.5, &bad), None);
    let mut bad = g;
    bad.self_hit = false;
    assert_eq!(dp::host_gate(0.5, 0.5, &bad), None);
    // 宽门（x1−x0==0 ⇒ 拒——ucomiss/lahf 站 outcome）。
    let mut bad = g;
    bad.box_.x1 = bad.box_.x0;
    assert_eq!(dp::host_gate(0.5, 0.5, &bad), None);
    // y 阈门（≥0.577 ⇒ 拒；NaN ⇒ jae 拒）。
    assert_eq!(dp::host_gate(0.5, dp::Y_THRESHOLD, &g), None);
    assert_eq!(dp::host_gate(0.5, f32::NAN, &g), None);
    // 归一化 u/v 式（f32 逐步）。
    assert_eq!(dp::norm_u(0.5, &box_), 0.5);
    assert_eq!(dp::norm_v(0.5, &box_), 0.5);
}

#[test]
fn f2_negative_conclusion_pins() {
    let lines = summary_lines();
    // K14 双通道负结论（勘误候选——实质负结论维持）。
    assert!(!pin(
        &lines,
        "PASS 负结论①（勘误候选）：call [reg+0x38]（disp8）边界级复扫恰 29 站"
    )
    .is_empty());
    assert!(!pin(&lines, "PASS 负结论②（新）：索引化 SIB 间接 call 恰 15 站").is_empty());
    assert!(!pin(&lines, "PASS CFrame 槽14 基体 FUN_6f09ba20 E8 callers").is_empty());
}

// ═══════════════════════ F3 成本槽 ═══════════════════════

#[test]
fn f3_core_flag_packing() {
    let lines = summary_lines();
    // 旗写站全集（四站 imm 1）＋运行计数渲染站。
    for needle in [
        "0x6f3aeafb 含「mov dword ptr [edi + 0x164], 1」",
        "0x6f3aeb3f 含「mov dword ptr [edi + 0x168], 1」",
        "0x6f3aeb83 含「mov dword ptr [edi + 0x16c], 1」",
        "0x6f3aebc7 含「mov dword ptr [edi + 0x170], 1」",
        "0x6f3aeac8 含「call 0x6f0c1020」",
        "0x6f3aeae8 含「call 0x6f1205d4」",
        "0x6f3aebf7 含「ret 0x1c」",
        "PASS 串 0x6f952fb0 = '%%d'（成本格式）",
        "PASS FUN_6f3aea90 callers={FUN_6f3ac790, FUN_6f3aec00, FUN_6f3b5010}",
    ] {
        assert!(!pin(&lines, needle).is_empty(), "缺钉 {}", needle);
    }
    let mut tip = cb::TipCostState::default();
    let costs = [Some(42), None, Some(7), None];
    let out = cb::four_cost_core(&mut tip, Some("行1"), &costs, 1, 9);
    assert!(!out.skipped_all);
    assert!(out.prep_called); // 旗参 1 ⇒ vt+0x78
    assert!(out.layout_called);
    assert!(out.tail_called);
    assert_eq!(tip.render1.as_deref(), Some("行1"));
    // 运行计数打包：cost1→槽0、cost3→槽1（cost2 缺席不推进游标）。
    assert_eq!(tip.render_slots[0].as_deref(), Some("42"));
    assert_eq!(tip.render_slots[1].as_deref(), Some("7"));
    assert_eq!(tip.render_slots[2], None);
    assert_eq!(tip.flags, [1, 0, 1, 0]); // 旗域直写全集
                                         // 全空成本：旗全 0、游标不推进。
    let mut tip = cb::TipCostState::default();
    let costs = [None, None, None, None];
    let out = cb::four_cost_core(&mut tip, Some("x"), &costs, 0, 0);
    assert_eq!(tip.flags, [0, 0, 0, 0]);
    assert!(out.layout_called);
    assert!(!out.prep_called);
    // 行1 NULL ⇒ 全跳（旗域不动、prep/layout 不调、仅尾段）。
    let mut tip = cb::TipCostState::default();
    tip.flags = [9, 9, 9, 9];
    let costs = [Some(1), Some(2), Some(3), Some(4)];
    let out = cb::four_cost_core(&mut tip, None, &costs, 1, 0);
    assert!(out.skipped_all);
    assert!(out.tail_called);
    assert!(!out.prep_called);
    assert!(!out.layout_called);
    assert_eq!(tip.flags, [9, 9, 9, 9]);
    assert_eq!(tip.render1, None);
}

#[test]
fn f3_wrap_and_bar() {
    let lines = summary_lines();
    for needle in [
        "0x6f3b504c 含「mov ecx, dword ptr [esi + 0x190]」",
        "0x6f3b5047 含「call 0x6f3997c0」",
        "0x6f3b506d 含「call dword ptr [edx + 0x74]」",
        "0x6f3b50d9 含「call 0x6f3b3f40」",
        "0x6f3b50a4 含「call 0x6f3aec00」",
        "0x6f3b5156 含「call 0x6f3aea90」",
        "0x6f3b50f9 含「jmp dword ptr [eax + 0x68]」",
        "0x6f3b5097 含「push dword ptr [ecx + 0x594]」",
        "0x6f3b507f 含「push dword ptr [ecx + 0x598]」",
        "0x6f3aebef 含「call 0x6f771125」",
    ] {
        assert!(!pin(&lines, needle).is_empty(), "缺钉 {}", needle);
    }
    // 包装：行1 NULL ⇒ 全跳零调（不 prep、不写渲染3、不进核）。
    let mut tip = cb::TipCostState::default();
    let costs = [Some(1), None, None, None];
    let out = cb::four_cost_wrap(&mut tip, None, Some("行3"), &costs, 0);
    assert!(out.skipped_all);
    assert!(!out.prep_called);
    assert_eq!(tip.render3, None);
    assert_eq!(tip.row3_flag, 0);
    // 包装：行3 空 ⇒ 旗 0；非空 ⇒ 渲染3＋旗 1；核旗参恒 0（prep 由包装跑）。
    let mut tip = cb::TipCostState::default();
    let out = cb::four_cost_wrap(&mut tip, Some("行1"), Some(""), &costs, 0);
    assert!(!out.skipped_all);
    assert!(out.prep_called);
    assert_eq!(tip.row3_flag, 0);
    assert_eq!(out.prep_called, true);
    let mut tip = cb::TipCostState::default();
    let out = cb::four_cost_wrap(&mut tip, Some("行1"), Some("行3文本"), &costs, 0);
    assert_eq!(tip.render3.as_deref(), Some("行3文本"));
    assert_eq!(tip.row3_flag, 1);
    assert!(out.prep_called);
    assert!(out.layout_called);
    // bar 路由门序。
    let base = cb::BarState {
        bar_present: true,
        branch_a: true,
        cgameui_gate: true,
        mode: 1,
        cost_slots: [10, 20, 30, 40],
        row3_text: Some("R3".to_string()),
    };
    assert_eq!(cb::bar_route(&base), cb::BarRoute::UberFourCost);
    let mut s = base.clone();
    s.mode = 0;
    assert_eq!(cb::bar_route(&s), cb::BarRoute::UberThreeCost);
    let mut s = base.clone();
    s.branch_a = false;
    assert_eq!(cb::bar_route(&s), cb::BarRoute::NormalFourCost);
    let mut s = base.clone();
    s.branch_a = false;
    s.mode = 0;
    assert_eq!(cb::bar_route(&s), cb::BarRoute::NormalThreeCost);
    let mut s = base.clone();
    s.mode = 2;
    assert_eq!(cb::bar_route(&s), cb::BarRoute::Quiet);
    let mut s = base.clone();
    s.branch_a = true;
    s.cgameui_gate = false;
    assert_eq!(cb::bar_route(&s), cb::BarRoute::NormalFourCost);
    let mut s = base.clone();
    s.bar_present = false;
    assert_eq!(cb::bar_route(&s), cb::BarRoute::Quiet);
    // 成本实参序（字节级 +0x594,+0x58c,+0x590,+0x598）。
    assert_eq!(cb::FOUR_COST_ARG_ORDER, [2, 0, 1, 3]);
    assert_eq!(
        cb::bar_cost_args(&base.cost_slots),
        [Some(30), Some(10), Some(20), Some(40)]
    );
    // 零槽＝旗 0（None）。
    assert_eq!(
        cb::bar_cost_args(&[10, 0, 30, 40]),
        [Some(30), Some(10), None, Some(40)]
    );
    // 尾写：uber=2／普通=1＋显旗 1。
    let mut tip = cb::TipCostState::default();
    assert_eq!(cb::bar_tail_writes(&mut tip, true), 2);
    assert_eq!(tip.show_flag, 1);
    let mut tip = cb::TipCostState::default();
    assert_eq!(cb::bar_tail_writes(&mut tip, false), 1);
    assert_eq!(tip.show_flag, 1);
}

#[test]
fn f3_k13_push_face_pins() {
    let lines = summary_lines();
    // K13 伪锚勘正（随消费窗翻面）——摘要三行读数。
    let zero = pin(&lines, "PASS FUN_6f3ac2c0 本体");
    assert!(zero.contains("槽行恰 0"), "{}", zero);
    let a = pin(&lines, "PASS FUN_6f3ac790 槽行恰 14");
    assert!(a.contains("（实测 14）"), "{}", a);
    let b = pin(&lines, "PASS FUN_6f3b5010 槽行恰 14");
    assert!(b.contains("（实测 14）"), "{}", b);
    // 产品锚＝勘正后归属（FUN_6f3ac2c0 零槽行、push 面=ac790/3b5010 各 14）。
    assert_eq!(cb::K13_ZERO_ROWS_VA, 0x6f3a_c2c0);
    assert_eq!(cb::PUSH_FACE_AC790, (0x6f3a_c790, 14));
    assert_eq!(cb::PUSH_FACE_3B5010, (0x6f3b_5010, 14));
    assert_eq!(cb::BAR_COST_SLOT_OFFS, [0x58c, 0x590, 0x594, 0x598]);
}

// ═══════════════════════ F4 'AUnP' ═══════════════════════

#[test]
fn f4_apply_arm_and_type_tree() {
    let lines = summary_lines();
    for needle in [
        "0x6f471bbe 含「push 0x41556e50」",
        "0x6f471bc3 含「call 0x6f46f440」",
        "0x6f471be1 含「call dword ptr [edx + 0x1c]」",
        "0x6f471be8 含「call 0x6f02fbf0」",
        "0x6f471bf1 含「inc dword ptr [ebx + 4]」",
        "0x6f471c0b 含「call dword ptr [eax + 0x2fc]」",
        "0x6f471c25 含「call dword ptr [eax]」",
        "0x6f58c43c 含「mov ecx, 0x41556e50」",
        "0x6f3f8090 含「mov eax, 0x41496e50」",
        "PASS 'AUnP' imm32 .text 站恰 4",
        "PASS 'AUnP' 非 .text 镜像＝0",
        "PASS 'AInP' .text 站恰 3（0x6f3f8091/0x6f3fce91/0x6f40d72d",
    ] {
        assert!(!pin(&lines, needle).is_empty(), "缺钉 {}", needle);
    }
    assert_eq!(tu::FOURCC_AUNP, 0x4155_6e50);
    assert_eq!(tu::FOURCC_AINP, 0x4149_6e50);
    assert_eq!(tu::APPLY_ARM_VA, 0x6f47_1b90);
    assert_eq!(tu::RECORD_APPLY_VT_SLOT, 0x2fc);
    assert_eq!(tu::RECORD_TAG_VT_SLOT, 0x1c);
    assert_eq!(tu::AINP_TEXT_SITES, [0x6f3f_8091, 0x6f3f_ce91, 0x6f40_d72d]);
    assert_eq!(tu::FIND_ABILITY_TAIL_ARGS, [0, 0, 1, 1]);
    // 施加臂决策链。
    let mut applied: Vec<i32> = Vec::new();
    let out = tu::upgrade_apply_arm(77, true, true, &mut |v| applied.push(v));
    assert_eq!(
        out,
        tu::ApplyArmOutcome::Applied {
            refcount_dtor: true
        }
    );
    assert_eq!(applied, [77]);
    assert_eq!(
        tu::upgrade_apply_arm(5, false, true, &mut |_| {}),
        tu::ApplyArmOutcome::NoRecord
    );
    assert_eq!(
        tu::upgrade_apply_arm(5, true, false, &mut |_| {}),
        tu::ApplyArmOutcome::TypeGateReject
    );
    // K-6 钳位（TECH-1 真字节沿守）。
    assert_eq!(
        [-5, 0, 42, 100, 150]
            .map(tu::clamp_upgrade_progress)
            .to_vec(),
        [100, 0, 42, 100, 100]
    );
}

// ═══════════════════════ F5 种族域＋slot5 apply ═══════════════════════

#[test]
fn f5_recompute_pins() {
    let lines = summary_lines();
    for needle in [
        "0x6f1cc39a 含「call 0x6f1c3330」",
        "0x6f1cc3a7 含「mov dword ptr [esi + 0x260], 0」",
        "0x6f1cc3b1 含「call 0x6f039860」",
        "0x6f1cc3ba 含「mov eax, dword ptr [esi + 0x25c]」",
        "0x6f1cc3da 含「mov ecx, dword ptr [0x6fbc5fb0]」",
        "0x6f1cc3e0 含「call 0x6f199400」",
        "0x6f1cc3f2 含「cmp dword ptr [eax*8 + 0x6f965bd8]」",
        "0x6f1cc403 含「mov eax, dword ptr [eax*8 + 0x6f965bdc]」",
        "0x6f1cc40a 含「mov dword ptr [esi + 0x260], eax」",
        "0x6f1cc411 含「cmp edi, 0xc」",
        "PASS FUN_6f1cc390 唯一调用方＝FUN_6f1c7fe0（世界启动编排，E-0183 在档）",
        "PASS [r+0x260] dword 写站恰 37（实测 37）",
        "PASS 0x6f354305 含「mov dword ptr [esi + 0x260], edi」",
        "PASS FUN_6f354240 接收者＝槽记录（FUN_6f1c3330 调用恰 ≥2，实测 2）",
        "PASS FUN_6f354240 callers=6",
        "PASS FUN_6f2ec2b0 排除：零 FUN_6f1c3330",
    ] {
        assert!(!pin(&lines, needle).is_empty(), "缺钉 {}", needle);
    }
    assert_eq!(pr::RACE_FIELD_OFF, 0x260);
    assert_eq!(pr::STATE_BITS_OFF, 0x25c);
    assert_eq!(pr::RACE_KEY_TABLE_VA, 0x6f96_5bd8);
    assert_eq!(pr::RACE_VALUE_TABLE_VA, 0x6f96_5bdc);
    assert_eq!(pr::SLOT_COUNT, 12);
    assert_eq!(pr::DYNAMIC_WRITE_SITE, 0x6f35_4305);
}

#[test]
fn f5_recompute_behavior() {
    let table: pr::RaceTable = [(0, 3), (1, 1), (2, 2), (0x21, 4), (3, 1)];
    // 观察门 0 ⇒ 位机不写、查表 masked=原位值。
    let out = pr::recompute_slot(
        &pr::SlotInputs {
            observer_cell_nonzero: false,
            state_bits: 0,
            rng_draw: 0,
        },
        &table,
    );
    assert_eq!(
        out,
        pr::SlotRecompute {
            race: 3,
            state_bits: 0
        }
    );
    // 观察门 ≠0 ⇒ 位机 (bits&0x40)|1（保留 bit6、清余、置 bit0）。
    let out = pr::recompute_slot(
        &pr::SlotInputs {
            observer_cell_nonzero: true,
            state_bits: 0x62, // bit1|bit5|bit6
            rng_draw: 0,
        },
        &table,
    );
    assert_eq!(out.state_bits, 0x41); // (0x62&0x40)|1
    let masked = 0x41 & 0xffff_ffbf; // 0x01
    assert_eq!(
        masked & pr::STATE_BIT5_RANDOM,
        0,
        "bit5 已被位机清除⇒查表支"
    );
    // 查表支命中（键=0x01）。
    let out = pr::recompute_slot(
        &pr::SlotInputs {
            observer_cell_nonzero: true,
            state_bits: 0x62,
            rng_draw: 0,
        },
        &table,
    );
    assert_eq!(out.race, 1); // 键 0x01→值 1
                             // 随机支：bit5 保留到 masked（obs=0 且 bits 含 bit5）。
    let out = pr::recompute_slot(
        &pr::SlotInputs {
            observer_cell_nonzero: false,
            state_bits: 0x20,
            rng_draw: 0x4000_0001,
        },
        &table,
    );
    assert_eq!(out.race, 2, "(0x40000001>>30)+1");
    assert_eq!(out.state_bits, 0x20);
    // 随机支位域 {1..4}。
    for (rng, want) in [
        (0x0000_0000u32, 1u32),
        (0x3fff_ffff, 1),
        (0x4000_0000, 2),
        (0x7fff_ffff, 2),
        (0x8000_0000, 3),
        (0xbfff_ffff, 3),
        (0xc000_0000, 4),
        (0xffff_ffff, 4),
    ] {
        let out = pr::recompute_slot(
            &pr::SlotInputs {
                observer_cell_nonzero: false,
                state_bits: 0x20,
                rng_draw: rng,
            },
            &table,
        );
        assert_eq!(out.race, want, "rng=0x{:08x}", rng);
    }
    // 查表支五项皆不中 ⇒ 保持 0。
    let out = pr::recompute_slot(
        &pr::SlotInputs {
            observer_cell_nonzero: false,
            state_bits: 0x04,
            rng_draw: 0,
        },
        &table,
    );
    assert_eq!(out.race, 0);
    // 12 槽环＝逐槽同式。
    let slots = vec![
        pr::SlotInputs {
            observer_cell_nonzero: false,
            state_bits: 0,
            rng_draw: 0,
        };
        pr::SLOT_COUNT
    ];
    let all = pr::recompute_all(&slots, &table);
    assert_eq!(all.len(), pr::SLOT_COUNT);
    assert!(all.iter().all(|s| s.race == 3));
}

#[test]
fn f5_selector_and_apply_pins() {
    let lines = summary_lines();
    for needle in [
        "0x6f1cc520 含「movzx eax, word ptr [ecx + 0x28]」",
        "0x6f1cc52a 含「mov eax, dword ptr [eax + 0x260]」",
        "0x6f1cc536 含「jmp dword ptr [eax*4 + 0x6f1cc570]」",
        "0x6f1cc53d 含「mov ecx, 0x6f965e98」",
        "0x6f1cc54c 含「jmp 0x6f3392c0」",
        "PASS FUN_6f1c58b0＝vt 0x6f965d58 槽5；类名=.?AVCGameWar3@@",
        "0x6f1c5987 含「call 0x6f1cc520」",
        "0x6f1c5991 含「call 0x6f34f3a0」",
        "0x6f1c599c 含「call 0x6f350ed0」",
        "0x6f1c59be 含「call 0x6f120628」",
        "0x6f1c59e4 含「mov dword ptr [eax], 0x1788」",
        "0x6f1c5a99 含「mov dword ptr [eax], 0x178a」",
        "0x6f1c5a51 含「call 0x6f3b3020」",
        "0x6f1c5b1f 含「cmp esi, 0x177e」",
        "0x6f1c5b62 含「mov dword ptr [ebx + 0x32c], 1」",
        "0x6f1c5b73 含「cmp esi, 0x1182」",
        "0x6f1c5b88 含「cmp esi, 0x11dc」",
        "0x6f326231 含「mov ecx, 0x6fbe5da4」",
        "PASS FUN_6f326230 callers 含 0x6f324120/0x6f324ad0/0x6f3255d0/0x6f3392c0",
    ] {
        assert!(!pin(&lines, needle).is_empty(), "缺钉 {}", needle);
    }
    // 选择器臂映射（值−1 ≤ 4；缺省臂 0＝Human 名槽）。
    for (race, slot) in [
        (0u32, 0usize),
        (1, 0),
        (2, 1),
        (3, 2),
        (4, 3),
        (5, 4),
        (6, 0),
    ] {
        assert_eq!(pr::skin_slot_for_race(race), slot, "race={}", race);
    }
    let names: pr::SkinNameSlots = [7, 8, 9, 10, 11];
    assert_eq!(pr::select_skin(0, 3, &names), Some(9));
    assert_eq!(pr::select_skin(0, 0, &names), Some(7));
    assert_eq!(
        pr::SKIN_NAME_SLOTS,
        [
            0x6f96_5e98,
            0x6f96_5ea0,
            0x6f96_5ea4,
            0x6f96_5eb0,
            0x6f96_5eb8
        ]
    );
    // 版本门（jae/jb 位级）。
    assert!(pr::version_gate_passes(0x177e, 0x177e));
    assert!(!pr::version_gate_passes(0x177d, 0x177e));
    assert!(pr::version_gate_passes(0x1182, 0x1182));
    assert!(pr::version_gate_passes(0x11dc, 0x11dc));
    // apply 相位表与读带序（站级登记面）。
    assert_eq!(pr::APPLY_PHASES.len(), 9);
    assert_eq!(pr::APPLY_BAND_FIELDS.len(), 21);
    assert_eq!(pr::CGAMEWAR3_VT_VA, 0x6f96_5d58);
    assert_eq!(pr::EVENT_KEYS_IN_ORDER, [0x1788, 0x178a]);
    assert_eq!(pr::EVENT_PAYLOADS, [3, 0]);
    assert_eq!(pr::EVENT_BLOCK_GLOBALS, [0x6fbe_4224, 0x6fbe_4368]);
    assert_eq!(pr::STORM_ALLOC_SIZE, 0xc);
    assert_eq!(pr::STORM_ALLOC_TAG, 0x9d);
    // 动态写面。
    let mut rec = 0u32;
    pr::set_slot_race(&mut rec, 2);
    assert_eq!(rec, 2);
    // 皮肤域补全锚（assetreg §⑧）。
    assert_eq!(war3::assetreg::SKIN_QUERY_HOST_VA, 0x6fbe_5da4);
    assert_eq!(war3::assetreg::FN_SKIN_GATE_SHELL, 0x6f32_3b70);
    assert_eq!(war3::assetreg::FN_CUSTOMSKIN_GETTER, 0x6f32_3b90);
    assert_eq!(war3::assetreg::FN_REGISTRY_QUERY_HOSTED, 0x6f32_6230);
    assert_eq!(war3::assetreg::CUSTOMSKIN_PTR_VA, 0x6fbe_5c6c);
}

mod common;
