//! E-0250 增补五「落码契约 C11／C12／C15／C16」消费验收（B4 写码窗，2026-11-30；
//! 纯消费零新 job）。
//!
//! 证据＝`docs/evidence/e0250.md` 增补五（事实 Z／AA／AE）；asm 权威＝
//! `evidence/summaries/e0250g-agile-asm.txt`（sha256 `d5402eb2…6a5f`，探针
//! `probe_e0250g_agile.py` 只读复跑同哈希）。**位型期望值一律从该产物机械解析**
//! （六节 T(n) 推导行、12.2 软开方锚、12.3 缩放向量、12.4 世界↔provider 位型），
//! 不手算、不手抄。
//!
//! 任务记录 `.zcode/plans/battle-motion-mapdomain-20261130.md` §5（V-MD-01..10／12）。
//! 入口级验收（V-MD-11：审计行、真图挂接）在 `motion_wire_e0250`。
//!
//! 适用范围（勘正候选 15）：本文件对拍的步进/缩放/到期链各体＝**弹道／驱动体的
//! 运动步进**（施加核静态可达面只在弹道族），不是引擎单位行走的还原口径——
//! 单位行走在路径带（CLrPath 族），未取证。

use std::path::Path;

use war3::game_session::{self, LoadPolicy, StartOutcome};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::world_runtime::motion_chain::{map_domain_clamp, MotionChainCells, UnitCommandRuntime};
use war3::world_runtime::motion_convert::{
    grow_exp5, provider_to_world, provider_to_world_axis, world_to_provider, world_to_provider_axis,
};
use war3::world_runtime::motion_dispatch::{
    detach_sched_e040, vt48_dispatch, ListenerRecord, Vt48Outcome, ENTRY_FLAG_SUPPRESS,
    KEY_FOLLOW_UP_EJP,
};
use war3::world_runtime::motion_exec::{
    clamp_bits, ClockNode, EntrySlot, MotionCells, MotionComp, MotionProvider, MotionQueue,
    QueueEntry,
};
use war3::world_runtime::motion_mapdomain::{
    clamp_axis, corner_coords, corner_to_world, rect_of_terrain, MapDomainRect, TerrainRectInput,
    CELL_CORNER_OFFSET_BITS, TERRAIN_RECORD_STRIDE,
};
use war3::world_runtime::motion_provider::{AccelOutcome, NODE_FLAG_BIT29};
use war3::world_runtime::motion_scale::{rcp_sqrt, scale_to_cap};
use war3::world_runtime::motion_wire::supply_map_domain;
use war3::world_runtime::softfloat::{soft_add, soft_mul, soft_rcp, soft_sqrt, soft_sub};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 在库机器产物（十二节＝验收向量；六节尾＝T(n) 推导行）。
const PRODUCT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0250g-agile-asm.txt"
);

const ZERO_NODE: ClockNode = ClockNode {
    anchor: 0.0,
    anchor_frame: 0,
    rate: 0.0,
};

fn product() -> String {
    std::fs::read_to_string(PRODUCT).expect("在库产物 e0250g-agile-asm.txt 可读")
}

/// 产物一节：自 `begin` 行之后起到 `end` 行之前。
fn section<'a>(text: &'a str, begin: &str, end: &str) -> Vec<&'a str> {
    let mut lines = text.lines().skip_while(|l| !l.starts_with(begin));
    assert!(lines.next().is_some(), "产物缺节首行 {begin}");
    lines.take_while(|l| !l.starts_with(end)).collect()
}

/// 行内全部 8 位十六进制 token（按出现序）。
fn hex_tokens(line: &str) -> Vec<u32> {
    let b = line.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 10 <= b.len() {
        if b[i] == b'0' && b[i + 1] == b'x' && b[i + 2..i + 10].iter().all(u8::is_ascii_hexdigit) {
            let s = std::str::from_utf8(&b[i + 2..i + 10]).unwrap();
            out.push(u32::from_str_radix(s, 16).unwrap());
            i += 10;
        } else {
            i += 1;
        }
    }
    out
}

/// `前缀` 之后的十进制浮点（止于首个非数字字符）。
fn number_after<'a>(line: &'a str, prefix: &str) -> &'a str {
    let rest = line
        .split_once(prefix)
        .unwrap_or_else(|| panic!("行内无 {prefix:?}：{line}"))
        .1
        .trim_start();
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e')))
        .unwrap_or(rest.len());
    &rest[..end]
}

/// Booty Bay 的地图域矩形（E-0250 增补五事实Z 期望；位型＝产物六节 T(n) 行）。
const BOOTY: [u32; 4] = [0xc644_0000, 0xc5c8_0000, 0x463c_0000, 0x45b8_0000];

fn booty_rect() -> MapDomainRect {
    MapDomainRect {
        x_min: f32::from_bits(BOOTY[0]),
        y_min: f32::from_bits(BOOTY[1]),
        x_max: f32::from_bits(BOOTY[2]),
        y_max: f32::from_bits(BOOTY[3]),
    }
}

fn booty_terrain() -> TerrainRectInput {
    TerrainRectInput {
        width: 193,
        height: 97,
        origin: Some((-12544.0, -6400.0)),
    }
}

// ===== C11 地图域矩形来源 =====

/// V-MD-02：`T(n)`＝FUN_6f7203e0 逐位（`bits=(n|0x11e00)<<14` 再软加常量 C）——
/// 与产物六节六条推导行逐位相等；n=0..511 全域＝128·(n−256)；两种位构造逐位相等。
#[test]
fn c11_corner_to_world_matches_product_derivation() {
    assert_eq!(CELL_CORNER_OFFSET_BITS, 0xc7c0_0000, "常量 C=Float(−98304)");
    assert_eq!(TERRAIN_RECORD_STRIDE, 0x1c, "地形点表记录步长");
    let text = product();
    let rows: Vec<&str> = text
        .lines()
        .filter(|l| l.trim_start().starts_with("T("))
        .collect();
    assert_eq!(
        rows.len(),
        6,
        "产物六节 T(n) 行数（0/158/206/350/302/511）：{rows:?}"
    );
    let mut derived = [u32::MAX; 6];
    for (i, row) in rows.iter().enumerate() {
        let n: u32 = number_after(row, "T(").parse().unwrap();
        let hex = hex_tokens(row);
        assert_eq!(hex.len(), 3, "{row}");
        let [bits, c, result] = [hex[0], hex[1], hex[2]];
        assert_eq!(c, CELL_CORNER_OFFSET_BITS, "+C 列＝常量 C：{row}");
        assert_eq!(
            ((n | 0x11e00) << 14) & 0xffff_ffff,
            bits,
            "bits=(n|0x11e00)<<14：{row}"
        );
        assert_eq!(corner_to_world(n).to_bits(), result, "T({n})：{row}");
        assert_eq!(
            soft_add(f32::from_bits(bits), f32::from_bits(c)).to_bits(),
            result,
            "软加：{row}"
        );
        derived[i] = n;
    }
    derived.sort_unstable();
    assert_eq!(derived, [0, 158, 206, 302, 350, 511], "六条推导行的 n");
    for n in 0u32..512 {
        assert_eq!(((n | 0x11e00) << 14) & 0xffff_ffff, (n << 14) | 0x4780_0000);
        let t = corner_to_world(n);
        assert_eq!(t, 128.0 * (n as f32 - 256.0), "T({n})=128·(n−256)");
        // 整数域：位型即精确整数的 f32。
        assert_eq!(t, t.trunc(), "T({n}) 为整数");
    }
    // 契约锚（事实Z）：T(158)=−12544、T(206)=−6400、T(350)=12032、T(302)=5888。
    for (n, bits) in [
        (158, BOOTY[0]),
        (206, BOOTY[1]),
        (350, BOOTY[2]),
        (302, BOOTY[3]),
    ] {
        assert_eq!(corner_to_world(n).to_bits(), bits, "T({n})");
    }
}

/// V-MD-01：矩形来源＝地形点表首／末记录角坐标（FUN_6f724e60→FUN_6f02f680 头段）。
/// Booty Bay（宽 193 高 97、原点 (−12544,−6400)＝在库锚值 E-0249/E-0268/E-0298）
/// → 首角 (158,206)、末角 (350,302) → `(−12544,−6400)…(12032,5888)`；钳制上界
/// `(12000,5856)`。原点缺席／零尺寸→None（不伪造）。
#[test]
fn c11_rect_from_terrain_corner_coords() {
    assert_eq!(corner_coords(0, 0, (-12544.0, -6400.0)), [158, 206]);
    assert_eq!(corner_coords(192, 96, (-12544.0, -6400.0)), [350, 302]);
    let rect = rect_of_terrain(193, 97, Some((-12544.0, -6400.0))).expect("Booty Bay 矩形");
    assert_eq!(
        [
            rect.x_min.to_bits(),
            rect.y_min.to_bits(),
            rect.x_max.to_bits(),
            rect.y_max.to_bits()
        ],
        BOOTY,
        "x_min=T(Xfirst)、y_min=T(Yfirst)、x_max=T(Xlast)、y_max=T(Ylast)"
    );
    assert_eq!(rect, booty_rect());
    // 钳制上界＝soft_sub(max, 余量 32.0)。
    assert_eq!(soft_sub(rect.x_max, 32.0), 12000.0);
    assert_eq!(soft_sub(rect.y_max, 32.0), 5856.0);
    // 缺席形：原点缺席（w3e v≤10）／零尺寸。
    assert_eq!(rect_of_terrain(193, 97, None), None);
    assert_eq!(rect_of_terrain(0, 97, Some((-12544.0, -6400.0))), None);
    assert_eq!(rect_of_terrain(193, 0, Some((-12544.0, -6400.0))), None);
    // 1×1：首＝末记录。
    let one = rect_of_terrain(1, 1, Some((-12544.0, -6400.0))).unwrap();
    assert_eq!(
        (one.x_min, one.y_min, one.x_max, one.y_max),
        (-12544.0, -6400.0, -12544.0, -6400.0)
    );
}

/// V-MD-03：地图域钳制 FUN_6f02f150——`hi=soft_sub(max,余量)`、
/// `v=(min>v)?min:(v>hi?hi:v)`（COMISS 正向式：NaN 两支皆不入）。
#[test]
fn c11_clamp_is_fun_6f02f150() {
    let mut cells = MotionChainCells {
        map_lo_x: booty_rect().x_min,
        map_lo_y: booty_rect().y_min,
        map_hi_x: Some(booty_rect().x_max),
        map_hi_y: Some(booty_rect().y_max),
        ..Default::default()
    };
    assert_eq!(cells.map_margin, 32.0, "余量静态初值（增补四事实U）");
    // 界内不变（不再「两轴各减余量」）。
    assert_eq!(map_domain_clamp([500.0, 700.0], &cells), [500.0, 700.0]);
    assert_eq!(
        map_domain_clamp([-8256.0, 1568.0], &cells),
        [-8256.0, 1568.0]
    );
    // 恰等于下界／恰等于上界：不变。
    assert_eq!(
        map_domain_clamp([-12544.0, -6400.0], &cells),
        [-12544.0, -6400.0]
    );
    assert_eq!(
        map_domain_clamp([12000.0, 5856.0], &cells),
        [12000.0, 5856.0]
    );
    // 低于下界→下界；高于上界→上界（max−余量）。
    assert_eq!(
        map_domain_clamp([-20000.0, -7000.0], &cells),
        [-12544.0, -6400.0]
    );
    assert_eq!(
        map_domain_clamp([20000.0, 7000.0], &cells),
        [12000.0, 5856.0]
    );
    assert_eq!(
        map_domain_clamp([12000.5, 5856.5], &cells),
        [12000.0, 5856.0]
    );
    // NaN 原样（无序比较两支皆不入）。
    assert!(map_domain_clamp([f32::NAN, 700.0], &cells)[0].is_nan());
    assert!(map_domain_clamp([500.0, f32::NAN], &cells)[1].is_nan());
    // 余量 0：上界＝max。
    cells.map_margin = 0.0;
    assert_eq!(
        map_domain_clamp([12032.0, 5888.0], &cells),
        [12032.0, 5888.0]
    );
    assert_eq!(
        map_domain_clamp([12033.0, 5889.0], &cells),
        [12032.0, 5888.0]
    );
    // 上界未供给：不钳上界（产品态，引擎无对应——审计行明示）。
    cells.map_hi_x = None;
    cells.map_hi_y = None;
    assert_eq!(
        map_domain_clamp([20000.0, 7000.0], &cells),
        [20000.0, 7000.0]
    );
    assert_eq!(
        map_domain_clamp([-20000.0, -7000.0], &cells),
        [-12544.0, -6400.0]
    );
    // 单轴式。
    assert_eq!(clamp_axis(500.0, -12544.0, Some(12032.0), 32.0), 500.0);
    assert_eq!(clamp_axis(-1.0e9, -12544.0, Some(12032.0), 32.0), -12544.0);
    assert_eq!(clamp_axis(1.0e9, -12544.0, Some(12032.0), 32.0), 12000.0);
    assert_eq!(clamp_axis(1.0e9, -12544.0, None, 32.0), 1.0e9);
    assert!(clamp_axis(f32::NAN, -12544.0, Some(12032.0), 32.0).is_nan());
}

/// V-MD-04：真图独立读数——Booty Bay 经装载会话取地形摘要（宽高＋头部原点）→
/// 同一矩形（与 V-MD-01 的合成输入互证）。
#[test]
fn c11_rect_from_real_map_session() {
    let src = Path::new(CORPUS).join("war3.mpq");
    if !src.exists() {
        eprintln!("SKIP_ENV 语料缺席：war3.mpq");
        return;
    }
    let mut archive = Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join(format!("motion_mapdomain_{}.w3m", std::process::id()));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let out = game_session::LoadSession::new(&tmp, LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    let session = match out {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    };
    let terrain = session.terrain().expect("会话地形摘要在场");
    assert_eq!((terrain.width, terrain.height), (193, 97), "E-0249 宽高锚");
    let origin = terrain.origin.expect("w3e v11 头部原点在场");
    assert_eq!(
        (f32::from_bits(origin.0), f32::from_bits(origin.1)),
        (-12544.0, -6400.0),
        "E-0268 地形原点锚"
    );
    let input = TerrainRectInput::from_bits(terrain.width, terrain.height, terrain.origin);
    assert_eq!(input, booty_terrain());
    assert_eq!(
        rect_of_terrain(input.width, input.height, input.origin),
        Some(booty_rect())
    );
}

/// V-MD-05（render 门内）：记录 dword0 角坐标＝render 面装载形态记录
/// `CornerRecordLoad::from_w3e` 的 `rec0>>23`／`(rec0>>14)&0x1ff` 提取——同一
/// 打包式（FUN_6f733490 循环内）两处承载逐位同值。对局线不依赖 render 特性门，
/// 故独立承载；本测试锁两者相等（含 X9/Y10 越 9 位域的混叠形）。
#[cfg(feature = "render")]
#[test]
fn c11_corner_coords_match_render_face() {
    use war3::mapload::w3e::W3eTileV11;
    use war3::render::terrain_normal::CornerRecordLoad;

    let tiles = [
        W3eTileV11 {
            short_a: 0x2000,
            short_b: 0,
            flag_byte: 0,
            byte9: 0,
            byte10: 0,
        },
        W3eTileV11 {
            short_a: 0x3fff,
            short_b: 0x7fff,
            flag_byte: 0xf0,
            byte9: 0x48,
            byte10: 0x0f,
        },
    ];
    // (宽, 高, 原点)：Booty Bay 锚；原点 (0,0) 的 300×300（X9/Y10 越 511 → 混叠）；
    // 非 128 网格原点；大负原点。
    let cases: [(u32, u32, (f32, f32)); 5] = [
        (193, 97, (-12544.0, -6400.0)),
        (300, 300, (0.0, 0.0)),
        (7, 5, (100.5, -33.25)),
        (4, 4, (-98304.0, -98304.0)),
        (3, 257, (0.0, 0.0)),
    ];
    let mut compared = 0usize;
    for (w, h, origin) in cases {
        for idx in 0..w * h {
            let (row, col) = (idx / w, idx % w);
            let mine = corner_coords(col, row, origin);
            let tile = &tiles[(idx % tiles.len() as u32) as usize];
            let rec0 = CornerRecordLoad::from_w3e(idx, w, tile, origin).rec0;
            assert_eq!(
                mine,
                [rec0 >> 23, (rec0 >> 14) & 0x1ff],
                "idx={idx} col={col} row={row} origin={origin:?}"
            );
            compared += 1;
        }
    }
    assert!(compared > 90_000, "对拍点数={compared}");
}

// ===== C12 世界域↔provider 域换算（事实AA） =====

/// V-MD-06：产物 12.4 全表机械对拍——十个世界点 W2P 位型、`P2W(W2P(w))==w`
/// 往返逐位；十一条边界行（W2P 六指令／P2W 五指令位型）。
#[test]
fn c12_world_provider_bits_match_product_12_4() {
    let text = product();
    let sec = section(&text, "---- 12.4", "---- 12.5");
    let mut world_points = 0;
    let mut boundaries = 0;
    for line in &sec {
        if let Some(rest) = line.trim_start().strip_prefix("下界 T(") {
            // 下界 T(158)=-12544.0，w=-8256.0：w−lo=0x… → provider 0x… → 回 0x…
            let (n, rest) = rest.split_once(')').unwrap();
            let n: u32 = n.parse().unwrap();
            let lo = f32::from_bits(corner_to_world(n).to_bits());
            let w: f32 = number_after(rest, "w=").parse().unwrap();
            let hex = hex_tokens(line);
            assert_eq!(hex.len(), 3, "{line}");
            let [sub, provider, back] = [hex[0], hex[1], hex[2]];
            assert_eq!(soft_sub(w, lo).to_bits(), sub, "w−lo：{line}");
            assert_eq!(
                world_to_provider_axis(w, lo).to_bits(),
                provider,
                "W2P：{line}"
            );
            assert_eq!(
                provider_to_world_axis(f32::from_bits(provider), lo).to_bits(),
                back,
                "P2W：{line}"
            );
            assert_eq!(back, w.to_bits(), "往返逐位回到 w：{line}");
            world_points += 1;
        } else if line.trim_start().starts_with("边界：") {
            let hex = hex_tokens(line);
            assert_eq!(hex.len(), 3, "{line}");
            let [sub, w2p, p2w] = [hex[0], hex[1], hex[2]];
            assert_eq!(
                clamp_bits(f32::from_bits(sub)).to_bits(),
                w2p,
                "W2P 六指令：{line}"
            );
            assert_eq!(grow_exp5(w2p), p2w, "P2W 五指令（只 ×32）：{line}");
            boundaries += 1;
        }
    }
    assert_eq!(world_points, 10, "产物 12.4 世界点行数");
    assert_eq!(boundaries, 11, "产物 12.4 边界行数");
    // 契约文字锚（事实AA／C12）：R35 e2e 起点 → provider (134, 249)。
    let lo = [-12544.0f32, -6400.0];
    assert_eq!(
        world_to_provider([-8256.0, 1568.0], lo).map(f32::to_bits),
        [0x4306_0000, 0x4379_0000]
    );
    assert_eq!(
        provider_to_world([134.0, 249.0], lo).map(f32::to_bits),
        [(-8256.0f32).to_bits(), 1568.0f32.to_bits()]
    );
    // 位型域钉值：极小负值段 [0x80000000,0x83000000) 也冲零（六指令直录，非
    // 「位型≥0x03000000」的无符号读法）。
    assert_eq!(grow_exp5(0x8000_0000), 0x8000_0000, "指数域 0 原样");
    assert_eq!(grow_exp5(0x0080_0000), 0x0300_0000, "指数域 +5");
}

// ===== C15 缩放支（事实AE.1） =====

/// V-MD-08：软开方族在库转录（`softfloat::soft_sqrt`＝FUN_6f054290、
/// `isqrt32`＝FUN_6f054340）对产物 12.2 锚逐位；`rcp_sqrt`＝FUN_6f054380。
#[test]
fn c15_soft_sqrt_anchors_match_product_12_2() {
    let text = product();
    let sec = section(&text, "---- 12.2", "---- 12.3");
    let mut anchors = 0;
    for line in &sec {
        let Some(rest) = line.trim_start().strip_prefix("sqrt(") else {
            continue;
        };
        let (lit, rest) = rest.split_once(')').unwrap();
        let v = lit.parse::<f64>().unwrap() as f32;
        let hex = hex_tokens(rest);
        assert_eq!(hex.len(), 1, "{line}");
        assert_eq!(soft_sqrt(v).to_bits(), hex[0], "sqrt({lit})：{line}");
        anchors += 1;
    }
    assert_eq!(anchors, 11, "产物 12.2 锚行数");
    // 契约文字锚：sqrt(2)=0x3FB504F3、sqrt(25)=0x40A0008C。
    assert_eq!(soft_sqrt(2.0).to_bits(), 0x3fb5_04f3);
    assert_eq!(soft_sqrt(25.0).to_bits(), 0x40a0_008c);
    // FUN_6f054380：*dst=rcp(sqrt(*src))——在全部锚点上与式的构成逐位相等；
    // 精确平方处由在库 rcp 钉值给出（rcp(1)=1、rcp(2)=0.5，`softfloat` 模块内测）。
    for v in [0.0f32, -4.0, 1.0, 2.0, 4.0, 9.0, 25.0, 0.25, 36100.0] {
        assert_eq!(
            rcp_sqrt(v).to_bits(),
            soft_rcp(soft_sqrt(v)).to_bits(),
            "rcp(sqrt({v}))"
        );
    }
    assert_eq!(rcp_sqrt(1.0).to_bits(), 0x3f80_0000, "rcp(sqrt(1))=rcp(1)");
    assert_eq!(rcp_sqrt(4.0).to_bits(), 0x3f00_0000, "rcp(sqrt(4))=rcp(2)");
}

/// V-MD-07：产物 12.3 八行机械对拍——`|v|²`、`k`、`v'x`、`v'y` 四位型逐行相等。
/// 产品加法按 asm＝`FUN_6f0529d0` 软加（探针模型在「和可精确表示」处取 IEEE）。
#[test]
fn c15_scale_to_cap_matches_product_12_3() {
    let text = product();
    let sec = section(&text, "---- 12.3", "---- 12.4");
    let mut rows = 0;
    for line in &sec {
        let Some(rest) = line.trim_start().strip_prefix('(') else {
            continue;
        };
        let (args, rest) = rest.split_once(')').unwrap();
        let mut it = args.split(',');
        // 表头行 `(vx,vy,cap)` 不是向量（第三段无 `cap=` 前缀），跳过。
        let (Ok(vx), Ok(vy), Some(Ok(cap))) = (
            it.next().unwrap().parse::<f64>(),
            it.next().unwrap().parse::<f64>(),
            it.next()
                .and_then(|c| c.strip_prefix("cap="))
                .map(|c| c.parse::<f64>()),
        ) else {
            continue;
        };
        let (vx, vy, cap) = (vx as f32, vy as f32, cap as f32);
        let hex = hex_tokens(rest);
        assert_eq!(hex.len(), 4, "{line}");
        let out = scale_to_cap([vx, vy], cap);
        assert_eq!(out.mag_sq.to_bits(), hex[0], "|v|²：{line}");
        assert_eq!(out.k.to_bits(), hex[1], "k：{line}");
        assert_eq!(out.scaled[0].to_bits(), hex[2], "v'x：{line}");
        assert_eq!(out.scaled[1].to_bits(), hex[3], "v'y：{line}");
        // 式的构成：k=cap·rcp(软开方(软加(vx²,vy²)))。
        let k = soft_mul(
            cap,
            soft_rcp(soft_sqrt(soft_add(soft_mul(vx, vx), soft_mul(vy, vy)))),
        );
        assert_eq!(k.to_bits(), hex[1], "k 的式：{line}");
        rows += 1;
    }
    assert_eq!(rows, 8, "产物 12.3 向量行数");
    // 契约文字锚（C15）。
    let a = scale_to_cap([3.0, 4.0], 2.5);
    assert_eq!(
        (a.k.to_bits(), a.scaled[0].to_bits(), a.scaled[1].to_bits()),
        (0x3eff_ff21, 0x3fbf_ff58, 0x3fff_ff21)
    );
    let b = scale_to_cap([52.2, 0.0], 5.0);
    assert_eq!(
        (b.k.to_bits(), b.scaled[0].to_bits()),
        (0x3dc4_2b06, 0x409f_ffe4)
    );
    assert_eq!(scale_to_cap([1.0, 1.0], 1.0).k.to_bits(), 0x3f35_04f5);
    // cap=0：k=0 → v'={0,0}（软乘指数域零→0）；NaN 速度不缩放由 ce30 门负责。
    let z = scale_to_cap([3.0, 4.0], 0.0);
    assert_eq!(z.scaled, [0.0, 0.0]);
}

/// V-MD-09：ce30（FUN_6f10ce30）超限支经 FUN_6f10c3c0 写缩放后速度；
/// 6c690 的 `|v|>cap` 支＝零增量再锚定后由 ce30 缩放到上限（旧「速度不变」
/// 是缩放未闭时的承载，C15 撤）。
#[test]
fn c15_ce30_scales_velocity_to_cap() {
    let cells = MotionCells::default();
    // 超限：delta 后速度 (6,4)（cap=1）→ 缩放值＝scale_to_cap((6,4),1)。
    let mut p = MotionProvider::new(0.0, 0, [1.0, 2.0], [1.0, 4.0]);
    p.cap_88 = 1.0;
    let expect = scale_to_cap([6.0, 4.0], 1.0).scaled;
    assert_eq!(
        p.accel_increment([5.0, 0.0], false, &cells),
        AccelOutcome::ScaledToCap
    );
    assert_eq!(p.vel.map(f32::to_bits), expect.map(f32::to_bits));
    assert_eq!(p.node_flags_40, NODE_FLAG_BIT29, "cap>零元 → bit29 置");
    assert_eq!(p.vt50_notify_count, 0, "flag=0 不通知");
    assert_eq!(p.pos, [1.0, 2.0], "ce30 不写位置");
    // cap≤零元 且速度非零 → 缩放到 0。
    let mut q = MotionProvider::new(0.0, 0, [0.0, 0.0], [0.0, 0.0]);
    q.cap_88 = cells.zero_cell;
    assert_eq!(
        q.accel_increment([0.5, 0.0], false, &cells),
        AccelOutcome::ScaledToCap
    );
    assert_eq!(q.vel, [0.0, 0.0]);
    assert_eq!(q.node_flags_40 & NODE_FLAG_BIT29, 0, "cap≤零元 → 清 bit29");
    // 6c690：[prov+0x88]=cap；|v|>cap → 零增量 bf30 → ce30 缩放。
    let mut r = MotionProvider::new(0.0, 0, [5.0, 0.0], [3.0, 4.0]);
    let exceeded = r.set_cap_6c690(4.0, &ZERO_NODE, &cells);
    assert!(exceeded.exceeded);
    assert_eq!(exceeded.accel, Some(AccelOutcome::ScaledToCap));
    assert_eq!(
        r.vel.map(f32::to_bits),
        scale_to_cap([3.0, 4.0], 4.0).scaled.map(f32::to_bits),
        "速度被缩放到上限"
    );
    assert_eq!(r.cap_88, 4.0);
    assert_eq!(r.node_flags_40, NODE_FLAG_BIT29, "cap>零元 → bit29 置");
    assert_eq!(r.writes.len(), 1, "bf30 先再锚定");
    // |v|<cap → 不触发。
    let mut s = MotionProvider::new(0.0, 0, [0.0, 0.0], [3.0, 0.0]);
    assert!(!s.set_cap_6c690(4.0, &ZERO_NODE, &cells).exceeded);
    assert_eq!(s.vel, [3.0, 0.0]);
    assert!(s.writes.is_empty());
    // cap=FLT_MAX 时对有限速度不可达（三连缺省位形）：速度 1e18（v²=2e36 在
    // f32 域内，软开方≈1.41e18≪FLT_MAX）。
    let mut t = MotionProvider::new(0.0, 0, [0.0, 0.0], [0.0, 0.0]);
    t.cap_88 = f32::from_bits(war3::world_runtime::motion_values::FLT_MAX_CELL_BITS);
    assert_eq!(
        t.accel_increment([1.0e18, 1.0e18], false, &cells),
        AccelOutcome::WithinCap
    );
}

// ===== C16 'e~jp' 到期消费第二支（事实AE.2） =====

fn listener_record(code: u32) -> ListenerRecord {
    ListenerRecord {
        comp_word_c: 0x11,
        comp_word_10: 0x22,
        code,
        provider_present: true,
        zero_10_14: [0, 0],
        zero_20: 0,
        neg1_24_28: [u32::MAX; 2],
    }
}

/// V-MD-10：`FUN_6f120440` 第二支（`entry≠[comp+0x1c]`）——`code=[entry+0x1c]`；
/// `FUN_6f11e040`（ECX 仍＝comp）摘 `[comp+0x20]` 槽条目并置抑制位、清槽；
/// `FUN_6f1204b0(comp,code)`：监听者缺席→不发；在场→一条记录（八字段＝
/// `{comp+0xc, comp+0x10, code, provider, 0, 0, −1, −1}`，另 asm 写站 +0x20=0）。
/// 通知不写位（provider 写序零新增）。
#[test]
fn c16_ejp_second_branch_detaches_and_notifies() {
    let cells = MotionCells::default();
    // 定时条目 → 预步：惰建 'e~jp' 后续请求条目（comp+0x20）。
    let mut q = MotionQueue::default();
    q.last = 10.0;
    let mut comp = MotionComp::default();
    let s = q.re_arm_timer(None, 7, 5.0);
    comp.timer_entry = Some(s);
    let fired = q.walk(5.0, &cells);
    assert_eq!(fired.len(), 1);
    let mut prov = MotionProvider::new(10.0, 3, [0.0, 0.0], [2.0, 0.0]);
    let Vt48Outcome::Prestep(pre) = vt48_dispatch(
        &fired[0],
        7,
        &mut comp,
        Some(&mut prov),
        &mut q,
        &ClockNode {
            anchor: 15.0,
            anchor_frame: 9,
            rate: 0.0,
        },
        &cells,
    ) else {
        panic!("定时条目走预步")
    };
    let fs = pre.follow_up_created.expect("comp+0x20 空→惰建");
    assert_eq!(comp.sched_entry, Some(fs));
    let e = q.entry_by_serial(fs).unwrap();
    assert_eq!(
        (e.slot, e.argc, e.comp),
        (EntrySlot::Sched, KEY_FOLLOW_UP_EJP, 7)
    );

    // 链内真实流：'e~jp' 条目自身到期（已被 walker 弹出）——第二支摘的是 comp
    // 自己的 +0x20 槽；该条目已不在队，抑制位标记落在池节点（零队列效果）。
    let s2 = q.re_arm_timer(None, 7, 5.0);
    comp.timer_entry = Some(s2);
    let fired2 = q.walk(0.025, &cells);
    assert_eq!(fired2.len(), 1);
    assert_eq!(fired2[0].serial, fs);
    assert!(q.entry_by_serial(fs).is_none(), "到期条目已出队");
    let writes_before = prov.writes.len();
    let out = vt48_dispatch(
        &fired2[0],
        7,
        &mut comp,
        Some(&mut prov),
        &mut q,
        &ZERO_NODE,
        &cells,
    );
    assert_eq!(
        out,
        Vt48Outcome::DetachNotify {
            detached: Some(fs),
            notify: None,
        },
        "监听者缺席：只摘链"
    );
    assert_eq!(comp.sched_entry, None, "FUN_6f11e040 清 comp+0x20 槽");
    assert_eq!(comp.timer_entry, Some(s2), "定时槽不动");
    assert_eq!(prov.writes.len(), writes_before, "通知不写位");
    assert_eq!(prov.listener_notify_count, 0);

    // 槽内条目仍在队时第二支触发（非定时条目到期）：在队条目置抑制位 0x10000、
    // 槽清；监听者在场（[prov+0x30] 非空）→一条记录，码取自条目 +0x1c。
    let s3 = q.request_follow_up(7, 0.0, KEY_FOLLOW_UP_EJP);
    comp.sched_entry = Some(s3);
    comp.word_c = 0x11;
    comp.word_10 = 0x22;
    prov.listener_present = true;
    let entry = QueueEntry {
        due: 1.0,
        interval: 1.0,
        serial: 999,
        comp: 7,
        argc: 0x6070_656f,
        flags: 0,
        slot: EntrySlot::Sched,
    };
    let out = vt48_dispatch(
        &entry,
        7,
        &mut comp,
        Some(&mut prov),
        &mut q,
        &ZERO_NODE,
        &cells,
    );
    assert_eq!(
        out,
        Vt48Outcome::DetachNotify {
            detached: Some(s3),
            notify: Some(listener_record(0x6070_656f)),
        }
    );
    assert_eq!(comp.sched_entry, None);
    assert_eq!(
        q.entry_by_serial(s3).map(|e| e.flags & ENTRY_FLAG_SUPPRESS),
        Some(ENTRY_FLAG_SUPPRESS),
        "在队条目置抑制位"
    );
    assert_eq!(prov.listener_notify_count, 1);
    assert_eq!(prov.writes.len(), writes_before, "通知不写位");
    // 槽已空：FUN_6f11e040 零效果；通知照发（记录仍在）。码＝'e~jp' 键。
    let ejp = QueueEntry {
        argc: KEY_FOLLOW_UP_EJP,
        ..entry
    };
    let out = vt48_dispatch(
        &ejp,
        7,
        &mut comp,
        Some(&mut prov),
        &mut q,
        &ZERO_NODE,
        &cells,
    );
    assert_eq!(
        out,
        Vt48Outcome::DetachNotify {
            detached: None,
            notify: Some(listener_record(KEY_FOLLOW_UP_EJP)),
        }
    );
    assert_eq!(prov.listener_notify_count, 2);
    assert_eq!(detach_sched_e040(&mut comp, &mut q), None, "槽已空");
    // provider 缺席（FUN_6f11ef20 返空）：摘链照做、不通知。
    let s4 = q.request_follow_up(7, 0.0, KEY_FOLLOW_UP_EJP);
    comp.sched_entry = Some(s4);
    let out = vt48_dispatch(&ejp, 7, &mut comp, None, &mut q, &ZERO_NODE, &cells);
    assert_eq!(
        out,
        Vt48Outcome::DetachNotify {
            detached: Some(s4),
            notify: None
        }
    );
    assert_eq!(comp.sched_entry, None);
    assert_eq!(prov.listener_notify_count, 2, "provider 缺席不计通知");
}

// ===== C13 地图域对账供给 =====

/// V-MD-12：供给对账式——与链内现值不同才写；地形缺席不写；宿主整体覆写
/// cell 组后下一次对账重新供给。
#[test]
fn c13_map_domain_supply_is_reconciling() {
    let mut rt = UnitCommandRuntime::new();
    assert_eq!(rt.map_domain(), None, "缺省：未供给");
    assert!(!supply_map_domain(&mut rt, None), "地形缺席不写");
    assert_eq!(rt.map_domain(), None);
    assert!(!supply_map_domain(
        &mut rt,
        Some(TerrainRectInput {
            origin: None,
            ..booty_terrain()
        })
    ));
    assert!(
        supply_map_domain(&mut rt, Some(booty_terrain())),
        "首次写入"
    );
    assert_eq!(rt.map_domain(), Some(booty_rect()));
    let cells = *rt.cells();
    assert_eq!((cells.map_lo_x, cells.map_lo_y), (-12544.0, -6400.0));
    assert_eq!(
        (cells.map_hi_x, cells.map_hi_y),
        (Some(12032.0), Some(5888.0))
    );
    assert!(
        !supply_map_domain(&mut rt, Some(booty_terrain())),
        "幂等：同值不重写"
    );
    assert!(!supply_map_domain(&mut rt, None), "地形缺席保持现值");
    assert_eq!(rt.map_domain(), Some(booty_rect()));
    // 静态 cell 不受供给影响。
    assert_eq!(cells.map_margin, 32.0);
    assert_eq!(
        cells.p4,
        f32::from_bits(war3::world_runtime::motion_values::CELL_P4_BITS)
    );
    // 宿主整体覆写 cell 组（set_cells 含地图域字段）→ 下一次对账重新供给。
    rt.set_cells(MotionChainCells {
        p4: 1.0,
        ..Default::default()
    });
    assert_eq!(rt.map_domain(), None);
    assert!(supply_map_domain(&mut rt, Some(booty_terrain())));
    assert_eq!(rt.cells().p4, 1.0, "只写地图域四字段，其余 cell 保持");
    // 挂接位＝放置事实过地图域钳制（放置链①；邻位搜索／碰撞调整未取证）。
    assert_eq!(
        rt.placement_clamp([-8256.0, 1568.0]),
        [-8256.0, 1568.0],
        "起点不被钳制"
    );
    assert_eq!(rt.placement_clamp([-20000.0, 500.0]), [-12544.0, 500.0]);
    assert_eq!(rt.placement_clamp([0.0, 9999.0]), [0.0, 5856.0]);
}
