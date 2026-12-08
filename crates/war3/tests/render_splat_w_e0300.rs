//! SPLAT-W 消费刀验收（E-0300 增补（SPLAT-EV）A／B／C／F／G 节＋e0313 增补 A／B 节；
//! 世界渲染线写码窗 2026-12-06；纯消费零 REA job）。
//!
//! 证据契约＝`docs/evidence/e0300.md`「增补（SPLAT-EV）」A 建站／B 索引分配体／C 顶点填充／
//! F 绘制流钉与勘误候选①②／G 常量色核（D 走查器与 E 逐顶点色＝SPLAT-W2 面，本套件只取
//! V8 的填充输出锚 z0）；预期值全部由本套件**直接解析在档摘要**（引擎真字节执行台读数；
//! 不手抄）：
//! - `evidence/summaries/splat-ev-emu.txt` 17 检（V2a/V2b 索引体位级、V3 槽界六值、V4 恒高、
//!   V6 发射序与类号表镜像与常量色值、V6b 影/非影常量色、V7 建站字段/flags/纹理/位置/计数、
//!   V8 z0、V11 克隆 ret/flags/tex）；
//! - `evidence/summaries/splat-ev-static.txt` 84 检（S5 常量九组位级、S4 调用站、S17/S18
//!   绘制/索引/填充体 ASCII token）。
//!
//! 摘要无 `##` 节标题、逐行 `[PASS] 名  值`（名与值以两空格分隔）；解析写法＝行前缀定位＋
//! 值段小解析器（整数／十六进制／浮点／`[...]` 列表／元组，见下）。
//!
//! **oracle 口径**：探针 `evidence/parsers/probe_splat_ev_{emu,static}.py` 是转录依据；
//! emu 摘要对 V3/V5 只印槽界/单值锚、未印逐顶点位级——顶点流的逐位预期由本套件按探针
//! `v_fill` 的 want 式逐式转录重算（`oracle_*` 函数；f32 逐式与 x87 单舍入在向量语域等价：
//! 高度全为整值、水位中间量均为 0.5 倍数、uv 为单次正确舍入商）。探针替身清单（头注）为
//! 对拍口径：高度采样 0x6f727a80＝`fld dword [corner+0]` 镜像改写替身——产品以角记录
//! `+0` 高显式输入承载，**不把替身语义当引擎语义**（真体未消费，沿留登记）。
//!
//! 勘误采纳（F 节两处，增补十 B 原文不改）：①`FUN_6f0e35b0` 实参序 ECX=顶点数[obj+0x54]、
//! EDX=位置指针[obj+0x58]；②色分支 `[obj+0x84]==[obj+0x54]` ⇒ 逐顶点色 stride 4、否则
//! `FUN_6f7261d0` 单常量色 stride 0。槽界命名勘误（本套件按 V3 数据定谳）：+0x38＝zmin
//! （初 +inf）、+0x44＝zmax（初 −inf）——摘要行名的「zmax/zmin」与数据互换。

use war3::game_input::selection::{SelectionMember, SelectionSnapshot};
use war3::render::frame_splat::{
    SplatFrame, SplatStation, StationEmission, DISPATCH_FALLBACK_ARMS, FRAME_STATION_ORDER,
    LAYER_MARKER_CLASS2, LAYER_MARKER_CLASS3, LAYER_SELECTION_CLASS1, LAYER_SHADOW_FALLBACK_SUB1,
    LAYER_SHADOW_FALLBACK_SUB2_WATER, LAYER_SINGLE_SLOT, LAYER_UBERSPLAT_CLASS4,
};
use war3::render::selection_circle::{
    CircleColor, RelationColors, SelectionCircleConfig, SelectionCirclePool, SelectionCircles,
    ShapeProfile, ShowInput,
};
use war3::render::splat_draw::{SplatColorBand, SplatColorInputs, SplatDrawSkip, SplatSkipReason};
use war3::render::terrain_cliff_device::{DeviceCall, VertexFormat};
use war3::render::terrain_cliff_fallback::{
    constant_color, fallback_calls, index_body, vertex_color, vertex_fill, walk, FallbackObject,
    FallbackRegistry, CLASS_MARKER_2, CLASS_MARKER_3, CLASS_MARKER_5, CLASS_SELECTION_CIRCLE,
    CLASS_SHADOW, CLASS_UBERSPLAT, CLONE_FLAGS, CREATE_FLAGS, FN_AABB_OVERLAP, FN_BLOCK_NO,
    FN_CLONE_APPEND, FN_CONSTANT_COLOR, FN_CREATE_SLOT, FN_FALLBACK, FN_FALLBACK_DRAW, FN_FRUSTUM,
    FN_INDEX_BODY, FN_MAGIC_MUL, FN_POSITION_SETTER, FN_SINGLE_HANDLER, FN_SINGLE_SHELL,
    FN_SINGLE_SLOT_STATION, FN_TEXTURE_CLONE, FN_TEXTURE_DESTROY, FN_TEXTURE_INSTALL,
    FN_VERTEX_COLOR, FN_VERTEX_FILL, FN_WALKER, GRID_COEF, GRID_STEP, INDEX_BODY_STATIONS,
    SLOT_ACTIVE, SLOT_CONST_HEIGHT, SLOT_DOTTED, SLOT_FOG, SLOT_GATE_40, SLOT_MARKED, SLOT_SHOWN,
    SLOT_STRIDE, SLOT_SUB200, SLOT_VISIBLE, SLOT_WATER_ALPHA, SPECIAL_Z, SUBDIV_COEF,
    VERTEX_FILL_STATIONS, WALKER_ONLY_CALLER, WATER_BITS_BASE, WATER_BITS_MASK, WATER_LIFT,
    WATER_SUB, Z_TABLE, Z_TABLE_ADDR,
};
use war3::render::terrain_cliff_glstate::{
    DeviceState, GlCall, CLASS_FMT, CLASS_STATE, GL_ALWAYS, GL_LEQUAL, GL_LIGHTING,
};
use war3::render::terrain_cliff_model::TextureKey;

const SUMMARY_EMU: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/splat-ev-emu.txt"
);
const SUMMARY_STATIC: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/splat-ev-static.txt"
);

// ─────────────────────────
// 摘要解析小工具（逐行 `[PASS] 名  值`；名与值两空格分隔）
// ─────────────────────────

fn emu_summary() -> String {
    std::fs::read_to_string(SUMMARY_EMU)
        .unwrap_or_else(|e| panic!("摘要读入失败 {SUMMARY_EMU}: {e}"))
}

fn static_summary() -> String {
    std::fs::read_to_string(SUMMARY_STATIC)
        .unwrap_or_else(|e| panic!("摘要读入失败 {SUMMARY_STATIC}: {e}"))
}

/// `[PASS] {name}  ` 开头的行（值段两空格分隔）。
fn pass_line<'a>(text: &'a str, name: &str) -> &'a str {
    let needle = format!("[PASS] {name}  ");
    text.lines()
        .find(|l| l.starts_with(&needle))
        .unwrap_or_else(|| panic!("摘要缺行 [PASS] {name}"))
}

/// 行的值段（名后的两空格起）。
fn value_of(text: &str, name: &str) -> String {
    let line = pass_line(text, name);
    line.split_once("  ")
        .map(|(_, v)| v.trim().to_string())
        .unwrap_or_default()
}

/// `[PASS] {name}` 行存在（无值段锚）。
fn pass_present(text: &str, name: &str) {
    assert!(
        text.lines()
            .any(|l| l.starts_with(&format!("[PASS] {name}"))),
        "摘要缺行 [PASS] {name}"
    );
}

/// 值段中 `marker` 之后的十六进制（marker 后的间隔字符自动跳过——兼容 `key=0x..` 与
/// `got 0x.. want 0x..` 两种探针打印形）。
fn kv_hex(detail: &str, marker: &str) -> u32 {
    let pos = detail
        .find(marker)
        .unwrap_or_else(|| panic!("值段缺 {marker}: {detail}"));
    let rest = &detail[pos + marker.len()..];
    let start = rest
        .find(|c: char| c.is_ascii_hexdigit())
        .unwrap_or_else(|| panic!("{marker} 后无十六进制: {detail}"));
    let rest = &rest[start..];
    let end = rest
        .find(|c: char| !c.is_ascii_hexdigit() && c != 'x')
        .unwrap_or(rest.len());
    u32::from_str_radix(rest[..end].trim_start_matches("0x"), 16)
        .unwrap_or_else(|e| panic!("{marker} 解析失败: {e}"))
}

/// 值段中 `marker` 之后的浮点（兼容 `key=3.0` 与 `got 510.5 want 510.5` 两种打印形）。
fn kv_f32(detail: &str, marker: &str) -> f32 {
    let pos = detail
        .find(marker)
        .unwrap_or_else(|| panic!("值段缺 {marker}: {detail}"));
    let rest = &detail[pos + marker.len()..];
    let start = rest
        .find(|c: char| c.is_ascii_digit() || c == '-')
        .unwrap_or_else(|| panic!("{marker} 后无数字: {detail}"));
    let rest = &rest[start..];
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e'))
        .unwrap_or(rest.len());
    rest[..end]
        .parse()
        .unwrap_or_else(|e| panic!("{marker} 解析失败: {e}"))
}

/// 值段中 `marker` 之后的整数（兼容 `key=4` 与 `eax=0 count=1`）。
fn kv_int(detail: &str, marker: &str) -> i64 {
    let pos = detail
        .find(marker)
        .unwrap_or_else(|| panic!("值段缺 {marker}: {detail}"));
    let rest = &detail[pos + marker.len()..];
    let start = rest
        .find(|c: char| c.is_ascii_digit() || c == '-')
        .unwrap_or_else(|| panic!("{marker} 后无数字: {detail}"));
    let rest = &rest[start..];
    let end = rest
        .find(|c: char| !c.is_ascii_digit() && c != '-')
        .unwrap_or(rest.len());
    rest[..end]
        .parse()
        .unwrap_or_else(|e| panic!("{marker} 解析失败: {e}"))
}

/// `key=[a, b, ...]` 的整数列表（key 传空串＝值段本身是 `[...]`）。
fn kv_int_list(detail: &str, key: &str) -> Vec<i64> {
    let needle = if key.is_empty() {
        "[".to_string()
    } else {
        format!("{key}=[")
    };
    let pos = detail
        .find(&needle)
        .unwrap_or_else(|| panic!("值段缺 {needle}: {detail}"));
    let rest = &detail[pos + needle.len()..];
    let end = rest.find(']').unwrap_or_else(|| panic!("{key} 列表未闭合"));
    rest[..end]
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect()
}

/// `key=['a', 'b', ...]` 的字符串列表（key 传空串＝值段本身是 `[...]`）。
fn kv_str_list(detail: &str, key: &str) -> Vec<String> {
    let needle = if key.is_empty() {
        "[".to_string()
    } else {
        format!("{key}=[")
    };
    let pos = detail
        .find(&needle)
        .unwrap_or_else(|| panic!("值段缺 {needle}: {detail}"));
    let rest = &detail[pos + needle.len()..];
    let end = rest.find(']').unwrap_or_else(|| panic!("{key} 列表未闭合"));
    rest[..end]
        .split(',')
        .map(|s| s.trim().trim_matches('\'').to_string())
        .collect()
}

/// 值段里的首个 `[a, b, ...]` 浮点列表。
fn bracket_f32s(detail: &str) -> Vec<f32> {
    let start = detail
        .find('[')
        .unwrap_or_else(|| panic!("值段缺 [: {detail}"));
    let rest = &detail[start + 1..];
    let end = rest.find(']').unwrap_or_else(|| panic!("值段列表未闭合"));
    rest[..end]
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect()
}

/// 值段里的 `(a, b, ...)` 浮点元组（如 V3 槽界六值）。
fn paren_f32s(detail: &str) -> Vec<f32> {
    let start = detail
        .find('(')
        .unwrap_or_else(|| panic!("值段缺 (: {detail}"));
    let rest = &detail[start + 1..];
    let end = rest.find(')').unwrap_or_else(|| panic!("值段元组未闭合"));
    rest[..end]
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect()
}

/// 值段元组 `(a, b, ..., [x, y, z], c)`：先摘出方括号组再逗号切分（空位跳过）。
fn tuple_fields(detail: &str) -> (Vec<i64>, Vec<f32>) {
    let inner = detail
        .strip_prefix('(')
        .and_then(|d| d.strip_suffix(')'))
        .unwrap_or_else(|| panic!("值段非元组: {detail}"));
    let mut floats = Vec::new();
    let stripped;
    if let (Some(s), Some(e)) = (inner.find('['), inner.find(']')) {
        floats = inner[s + 1..e]
            .split(',')
            .filter_map(|x| x.trim().parse().ok())
            .collect();
        stripped = format!("{}{}", &inner[..s], &inner[e + 1..]);
    } else {
        stripped = inner.to_string();
    }
    let ints = stripped
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    (ints, floats)
}

// ─────────────────────────
// 探针 oracle 式转录（probe_splat_ev_emu.py v_fill／idx_pattern；位级口径）
// ─────────────────────────

/// `heights(R,C) = 16·((7R+3C)%13) − 96`（探针 V3/V5 公共网格）。
fn heights(r: i32, c: i32) -> f32 {
    16.0 * (((7 * r + 3 * c) % 13) as f32) - 96.0
}

/// 探针公共网格（16×16、原点 (−1024,−1024)、法线 (0,0,1)、水位位场 0；
/// `zero_heights=true`＝探针 v_walker（V8）的无 heights 形＝全 0）。
fn probe_grid(special_at: Option<(i32, i32)>, zero_heights: bool) -> vertex_fill::TerrainGrid {
    let (cols, rows) = (16u32, 16u32);
    let mut corners = Vec::with_capacity(((cols + 1) * (rows + 1)) as usize);
    for r in 0..=rows as i32 {
        for c in 0..=cols as i32 {
            corners.push(vertex_fill::TerrainCorner {
                height: if zero_heights { 0.0 } else { heights(r, c) },
                water_bits: 0,
                special: if special_at == Some((r, c)) { 8 } else { 0 },
                normal: [0.0, 0.0, 1.0],
            });
        }
    }
    vertex_fill::TerrainGrid {
        cols,
        rows,
        x_min: -1024.0,
        y_min: -1024.0,
        corners,
    }
}

/// 探针槽体（V3/V4/V5 公共形参：pos (−856,−876,500)、origin (40,20)、size (100,64)、
/// imageType 1）。
fn probe_slot(flags: u32, const_height: f32) -> FallbackObject {
    FallbackObject {
        class: 1,
        flags,
        const_height,
        pos: [-856.0, -876.0, 500.0],
        origin_xy: [40.0, 20.0],
        size_xy: [100.0, 64.0],
        ..FallbackObject::default()
    }
}

/// 探针 V3 顶点预期（probe v_fill 逐式转录）。
fn oracle_v3_vertex(
    grid: &vertex_fill::TerrainGrid,
    c0: i32,
    r0: i32,
    frac_x: f32,
    frac_y: f32,
    jr: i32,
    jc: i32,
) -> ([f32; 3], [f32; 2], [f32; 3]) {
    let col = c0 + jc;
    let row = r0 + jr;
    let cc = col.min(16);
    let rc = row.min(16);
    let corner = grid.corner(rc, cc);
    let ex = -1024.0f32 + col as f32 * GRID_STEP;
    let ey = -1024.0f32 + row as f32 * GRID_STEP;
    let mut z = heights(rc, cc);
    if corner.special & 8 != 0 {
        z += SPECIAL_Z;
    }
    z += Z_TABLE[1];
    let u = (jc as f32 * GRID_STEP) / 100.0 - frac_x / 100.0;
    let v = 1.0 + frac_y / 64.0 - (jr as f32 * GRID_STEP) / 64.0;
    ([ex, ey, z], [u, v], corner.normal)
}

/// 探针 V5 顶点 z 预期（probe v_fill 水上式逐式转录；level＝[waterinfo+0x108]）。
fn oracle_v5_z(
    grid: &vertex_fill::TerrainGrid,
    c0: i32,
    r0: i32,
    jr: i32,
    jc: i32,
    level: f32,
) -> f32 {
    let col = c0 + jc;
    let row = r0 + jr;
    let corner = grid.corner(row.min(16), col.min(16));
    let x = ((corner.water_bits >> 9) & WATER_BITS_MASK) | WATER_BITS_BASE;
    let wz = f32::from_bits(x) - WATER_SUB + level + WATER_LIFT;
    let zs = heights(row.min(16), col.min(16));
    if wz > zs {
        wz + Z_TABLE[1]
    } else {
        zs + Z_TABLE[1]
    }
}

/// cvttss2si 向零截断（oracle 用；向量语域无 NaN/溢出）。
fn trunc_toward_zero(x: f32) -> i32 {
    if x >= 0.0 {
        x as i32
    } else {
        -((-x) as i32)
    }
}

// ─────────────────────────
// 验收
// ─────────────────────────

/// 地址锚与常量位级（S4 调用站解析＋探针常量位型＋S5 静态表）。
#[test]
fn splat_w_anchors_and_static_pins() {
    let st = static_summary();
    assert_eq!(FN_CREATE_SLOT, 0x6f713250);
    assert_eq!(FN_INDEX_BODY, 0x6f7176c0);
    assert_eq!(FN_VERTEX_FILL, 0x6f740f10);
    assert_eq!(FN_CONSTANT_COLOR, 0x6f7261d0);
    assert_eq!(FN_MAGIC_MUL, 0x6f63e110);
    assert_eq!(FN_FALLBACK, 0x6f737400);
    assert_eq!(FN_FALLBACK_DRAW, 0x6f737310);
    assert_eq!(FN_TEXTURE_INSTALL, 0x6f73ca20);
    assert_eq!(FN_POSITION_SETTER, 0x6f73c910);
    assert_eq!(FN_CLONE_APPEND, 0x6f721e40);
    assert_eq!(FN_TEXTURE_CLONE, 0x6f04f200);
    assert_eq!(FN_TEXTURE_DESTROY, 0x6f04f1a0);
    assert_eq!(Z_TABLE_ADDR, 0x6fb6a680);
    assert_eq!(SLOT_STRIDE, 0xa0);

    // S4 调用站（机械解析）
    let idx_stations = kv_str_list(
        &value_of(
            &st,
            "S4 索引体 FUN_6f7176c0 三调用站（建站/克隆/尺寸 setter）",
        ),
        "",
    );
    assert_eq!(idx_stations.len(), 3, "索引体三站");
    for (i, s) in idx_stations.iter().enumerate() {
        let got = u32::from_str_radix(s.trim_start_matches("0x"), 16)
            .unwrap_or_else(|e| panic!("站解析失败: {e}"));
        assert_eq!(got, INDEX_BODY_STATIONS[i], "索引体站 {i}");
    }
    let fill_stations = kv_str_list(
        &value_of(&st, "S4 顶点填充 FUN_6f740f10 两调用站（走查器/单槽站）"),
        "",
    );
    assert_eq!(fill_stations.len(), 2, "填充两站");
    for (i, s) in fill_stations.iter().enumerate() {
        let got = u32::from_str_radix(s.trim_start_matches("0x"), 16)
            .unwrap_or_else(|e| panic!("站解析失败: {e}"));
        assert_eq!(got, VERTEX_FILL_STATIONS[i], "填充站 {i}");
    }

    // 常量位级（探针头常量＝转录依据；S5 静态行锚）
    assert_eq!(GRID_STEP.to_bits(), 0x4300_0000);
    assert_eq!(GRID_COEF.to_bits(), 0x3C00_0000);
    assert_eq!(SUBDIV_COEF.to_bits(), 0xBC00_0000);
    assert_eq!(SPECIAL_Z.to_bits(), 0x41A0_0000);
    assert_eq!(WATER_SUB.to_bits(), 0x45C0_0000);
    assert_eq!(WATER_LIFT.to_bits(), 0x4000_0000);
    assert_eq!(WATER_BITS_BASE, 0x4580_0000);
    assert_eq!(WATER_BITS_MASK, 0x007f_fe00);

    // S5 z 表位级（机械解析浮点→to_bits）
    let ztable = bracket_f32s(&value_of(&st, "S5 imageType z 抬升表 10 项"));
    assert_eq!(ztable.len(), 10);
    for (i, v) in ztable.iter().enumerate() {
        assert_eq!(v.to_bits(), Z_TABLE[i].to_bits(), "z 表位级 type={i}");
    }
    pass_present(&st, "S5 z 钳初值 ±inf");
    pass_present(&st, "S5 网格/细分系数");
    pass_present(&st, "S5 特殊格 z 抬升 20.0");
    pass_present(&st, "S5 槽色初值 0xffffffff");

    // S17/S18 ASCII token（byte 核过）
    assert!(st.contains("+0x84]==[+0x54]"), "S17 色分支判据 token");
    assert!(st.contains("6f7261d0 stride0"), "S17 常量色 stride token");
    assert!(
        st.contains("DrawIndexed(4,[+0x94],[+0x98])"),
        "S17 绘制 token"
    );
    assert!(st.contains("+0x28/+0x2c"), "S18 subdiv 站 token");
    assert!(st.contains("FUN_6f727a80(rec,7)"), "S18 采样 token");
    assert!(st.contains("[0x6fa59564]"), "S18 UV 系数 token");
}

/// (c) 索引/分配体 `FUN_6f7176c0`——V2a/V2b 位级（subdiv/顶点数/索引数/内容）。
#[test]
fn splat_w_index_body_v2() {
    let emu = emu_summary();
    for (name, size) in [
        ("V2a 索引体 subdiv/计数/内容", [256.0f32, 192.0f32]),
        ("V2b 索引体 subdiv/计数/内容", [100.0f32, 64.0f32]),
    ] {
        let detail = value_of(&emu, name);
        let sx = kv_int(&detail, "sx") as i32;
        let sy = kv_int(&detail, "sy") as i32;
        let n = kv_int(&detail, "n") as usize;
        let idx_head: Vec<u16> = kv_int_list(&detail, "idx")
            .iter()
            .map(|v| *v as u16)
            .collect();

        let mut slot = FallbackObject::default();
        slot.size_xy = size;
        index_body::build(&mut slot);
        assert_eq!(slot.subdiv_xy, [sx, sy], "{name} subdiv");
        assert_eq!(
            slot.vertex_count as i64,
            (sx as i64 + 1) * (sy as i64 + 1),
            "{name} 顶点数 (+0x54)"
        );
        assert_eq!(slot.index_count as i64, n as i64, "{name} 索引数 (+0x94)");
        assert_eq!(slot.indices.len(), n, "{name} 索引长度");
        assert_eq!(
            &slot.indices[..idx_head.len()],
            &idx_head[..],
            "{name} 索引头部"
        );
        // 全表与行模式自洽（行首 [rb,rb]、行尾 [rb+2W−1,rb+2W−1] 退化点；H−1 行 × (2W+2)）
        let w = (sx + 1) as usize;
        let mut want = Vec::with_capacity(n);
        let mut rb = 0usize;
        for _ in 0..sy {
            want.push(rb as u16);
            for c in 0..w {
                want.push((rb + c) as u16);
                want.push((rb + w + c) as u16);
            }
            want.push((rb + 2 * w - 1) as u16);
            rb += w;
        }
        assert_eq!(slot.indices, want, "{name} 全索引行模式");
        assert_eq!(want.len(), n, "{name} 行模式长度＝公式值");
    }
}

/// (d) 顶点填充 `FUN_6f740f10`——V3 贴地+特殊格+20+type 表+UV（9 顶点逐位 oracle）＋
/// V3 槽界六值（摘要机械解析）。
#[test]
fn splat_w_fill_v3() {
    let emu = emu_summary();
    let grid = probe_grid(Some((3, 3)), false);
    let mut slot = probe_slot(SLOT_SHOWN, 0.0);
    index_body::build(&mut slot);
    vertex_fill::fill(&mut slot, &grid, None, None);

    // 探针式 c0/r0/frac
    let px_ox = -856.0f32 - 40.0;
    let py_oy = -876.0f32 - 20.0;
    let c0 = trunc_toward_zero((px_ox - (-1024.0)) * GRID_COEF);
    let r0 = trunc_toward_zero((py_oy - (-1024.0)) * GRID_COEF);
    let frac_x = px_ox - (-1024.0f32 + c0 as f32 * GRID_STEP);
    let frac_y = py_oy - (-1024.0f32 + r0 as f32 * GRID_STEP);

    let (sx, sy) = (slot.subdiv_xy[0], slot.subdiv_xy[1]);
    assert_eq!((sx, sy), (2, 2));
    for jr in 0..=sy {
        for jc in 0..=sx {
            let i = (jr * (sx + 1) + jc) as usize;
            let (want_pos, want_uv, want_nrm) =
                oracle_v3_vertex(&grid, c0, r0, frac_x, frac_y, jr, jc);
            assert_eq!(slot.positions[i], want_pos, "V3 顶点 {i} 位置");
            assert_eq!(slot.uvs[i], want_uv, "V3 顶点 {i} UV");
            assert_eq!(slot.normals[i], want_nrm, "V3 顶点 {i} 法线");
        }
    }

    // 槽界（摘要元组＝槽序 +0x30/+0x34/+0x38/+0x3c/+0x40/+0x44；行内「zmax/zmin」名与
    // 数据互换——按位置比对：+0x38=顶点 z 最小、+0x44=最大）
    let bnd = paren_f32s(&value_of(
        &emu,
        "V3 槽界 +0x30..+0x44（x0/y0/zmax/x1/y1/zmin）",
    ));
    assert_eq!(bnd.len(), 6);
    let b = slot.bounds;
    assert_eq!(
        &[b.x0, b.y0, b.zmin, b.x1, b.y1, b.zmax][..],
        &bnd[..],
        "V3 槽界六值"
    );
    assert!(
        b.zmin <= b.zmax,
        "+0x38=zmin（V3 数据 −93）/ +0x44=zmax（83）"
    );
}

/// (d) V4 恒高支：z＝pos.z+constHeight+z 表（跳过采样/水上/特殊格三支）。
#[test]
fn splat_w_fill_v4_const_height() {
    let emu = emu_summary();
    let want = kv_f32(
        &value_of(&emu, "V4 恒高支 z=pos.z+constHeight+z表"),
        "want ",
    );
    let grid = probe_grid(Some((3, 3)), false);
    let mut slot = probe_slot(SLOT_SHOWN | SLOT_CONST_HEIGHT, 7.5); // bit4 恒高
    index_body::build(&mut slot);
    vertex_fill::fill(&mut slot, &grid, None, None);
    // 探针取首顶点 z（pos 数组 +8 字节处）
    assert_eq!(
        slot.positions[0][2], want,
        "V4 恒高 z（got={:?}）",
        slot.positions[0][2]
    );
}

/// (d) V5 水上抬升：max(water_z+2, 贴地)+type 表（bit9∧水层存在；9 顶点 z 逐位 oracle）。
#[test]
fn splat_w_fill_v5_water() {
    let emu = emu_summary();
    pass_present(&emu, "V5 水上抬升 max(water_z+2, 贴地)+type表");
    let grid = probe_grid(None, false);
    let mut slot = probe_slot(SLOT_SHOWN | SLOT_SUB200, 0.0); // bit9 水上
    index_body::build(&mut slot);
    let level = 500.0f32; // [waterinfo+0x108]
    vertex_fill::fill(&mut slot, &grid, Some(level), None);

    let px_ox = -856.0f32 - 40.0;
    let py_oy = -876.0f32 - 20.0;
    let c0 = trunc_toward_zero((px_ox - (-1024.0)) * GRID_COEF);
    let r0 = trunc_toward_zero((py_oy - (-1024.0)) * GRID_COEF);
    let (sx, sy) = (slot.subdiv_xy[0], slot.subdiv_xy[1]);
    for jr in 0..=sy {
        for jc in 0..=sx {
            let i = (jr * (sx + 1) + jc) as usize;
            let want = oracle_v5_z(&grid, c0, r0, jr, jc, level);
            assert_eq!(slot.positions[i][2], want, "V5 顶点 {i} z");
        }
    }
}

/// (d) V8 填充输出锚：净网格（全高 0）填充 z＝z 表值（摘要 z0=3.0；走查器本体＝SPLAT-W2）。
#[test]
fn splat_w_fill_clean_grid_v8_anchor() {
    let emu = emu_summary();
    let z0 = kv_f32(
        &value_of(&emu, "V8 走查器 脏→填充清脏/位2 置清按视域交叠"),
        "z0",
    );
    let grid = probe_grid(None, true);
    let mut slot = FallbackObject {
        class: 1,
        flags: SLOT_ACTIVE | SLOT_SHOWN | SLOT_MARKED,
        pos: [10.0, 10.0, 0.0],
        origin_xy: [0.0, 0.0],
        size_xy: [100.0, 64.0],
        ..FallbackObject::default()
    };
    index_body::build(&mut slot);
    vertex_fill::fill(&mut slot, &grid, None, None);
    assert_eq!(slot.positions[0][2], z0, "V8 z0（净网格填充＝z 表值）");
}

/// (a) V6 绘制流：发射序/类号表镜像/逐顶点 stride 4／常量色 stride 0 与值面（V6b）。
#[test]
fn splat_w_draw_v6() {
    let emu = emu_summary();
    // 类号表 state/fmt 镜像（12 项 state；fmt 全 2 由 F 节文字钉）
    let state_tbl: Vec<u32> = kv_int_list(&value_of(&emu, "V6 类号表 state/fmt 镜像"), "")
        .iter()
        .map(|v| *v as u32)
        .collect();
    assert_eq!(state_tbl, CLASS_STATE, "类号表 state 镜像");
    for v in CLASS_FMT.iter() {
        assert_eq!(*v, 2, "fmt 镜像 [2]×6");
    }

    // 发射序（摘要机械解析；DeviceCall::SetVertexFormat 打包 A/B 一对——
    // 摘要六名先验序独立断言，产品五调用序按「格式(0,3)→顶点流→绑定→绘制→结束」比对）
    let seq = kv_str_list(
        &value_of(&emu, "V6 绘制 逐顶点色支（序列/流/state/fmt/三角带）"),
        "",
    );
    assert_eq!(
        seq,
        [
            "SetVertexFormatA",
            "SetVertexFormatB",
            "VertexStream",
            "BindTexture",
            "DrawIndexed",
            "EndBatch"
        ],
        "V6 发射序（格式 A/B 对→顶点流→绑定→绘制→结束）"
    );

    // 逐顶点色支：色数==顶点数 ⇒ stride 4（勘误②）；发射序映射到 DeviceCall
    let mut obj = probe_slot(SLOT_SHOWN | 0x4, 0.0); // bit2 帧可视
    index_body::build(&mut obj);
    obj.color_count = obj.vertex_count;
    obj.texture = Some(TextureKey::Resolved("0x5a5a0042".to_string()));
    let calls = fallback_calls(&obj).unwrap();
    let names: Vec<&str> = calls
        .iter()
        .map(|c| match c {
            DeviceCall::SetVertexFormat(_) => "SetVertexFormat(A,B)",
            DeviceCall::EmitVertexStream(_) => "VertexStream",
            DeviceCall::BindTexture { .. } => "BindTexture",
            DeviceCall::DrawIndexed { .. } => "DrawIndexed",
            DeviceCall::EndBatch => "EndBatch",
            other => panic!("意外调用 {other:?}"),
        })
        .collect();
    assert_eq!(
        names,
        [
            "SetVertexFormat(A,B)",
            "VertexStream",
            "BindTexture",
            "DrawIndexed",
            "EndBatch"
        ],
        "DeviceCall 序＝V6 位级序（A/B 对打包为一调用）"
    );
    let DeviceCall::EmitVertexStream(s) = &calls[1] else {
        panic!("第 2 站应为顶点流");
    };
    assert_eq!(s.color_stride, 4, "逐顶点色 stride 4（色数==顶点数）");
    assert_eq!(s.count, obj.vertex_count, "ECX=顶点数 (+0x54)——勘误①");
    let DeviceCall::BindTexture { state, blend, .. } = &calls[2] else {
        panic!("第 3 站应为纹理绑定");
    };
    assert_eq!(
        (*state, *blend),
        (CLASS_STATE[1], 2u32),
        "state/fmt＝类号表下标 1"
    );

    // 常量色支：色数≠顶点数 ⇒ stride 0；值面＝FUN_6f7261d0 非影支（摘要 val=0xff0000ff）
    let val = kv_hex(
        &value_of(&emu, "V6 绘制 常量色支 stride0（imageType≠0 不乘雾）"),
        "val",
    );
    obj.color_count = obj.vertex_count + 1;
    let calls2 = fallback_calls(&obj).unwrap();
    let DeviceCall::EmitVertexStream(s2) = &calls2[1] else {
        panic!("第 2 站应为顶点流");
    };
    assert_eq!(s2.color_stride, 0, "常量色 stride 0");
    assert_eq!(
        constant_color::constant_color(0xff0000ff, 1, 0xff808080),
        val,
        "常量色值（非影支直返 [槽+0x48]）"
    );

    // V6b＋D.1 勘误：影支＝slot.color × ShadowImageColor（0x6f7261da lea edx,[esi+0x48]，
    // 退役虚假 chain_edx）；非影支原色直返
    let want_shadow = kv_hex(
        &value_of(&emu, "V6b FUN_6f7261d0 影支 常量色×雾（真字节）"),
        "want ",
    );
    let got_direct = kv_hex(&value_of(&emu, "V6b FUN_6f7261d0 非影支 原色直返"), "got ");
    assert_eq!(
        constant_color::constant_color(0xff0000ff, 0, 0xff808080),
        want_shadow,
        "影支 magic 除法（slot.color × ShadowImageColor）"
    );
    assert_eq!(
        constant_color::constant_color(0xff0000ff, 1, 0xff808080),
        got_direct,
        "非影支原色直返"
    );
    // magic 除法微测（探针 mul_oracle 注记常量：exact 多重精确、非 exact floor）
    assert_eq!(constant_color::magic_div_byte(128, 128), 64);
    assert_eq!(constant_color::magic_div_byte(255, 128), 128);
    assert_eq!(constant_color::magic_div_byte(64, 32), 8);
    assert_eq!(constant_color::magic_div_byte(48, 32), 6);
}

/// (b) V7 建站：字段/flags=0xb/纹理/位置/计数＋空槽复用＋装载败返 None（槽立复用）。
#[test]
fn splat_w_create_v7() {
    let emu = emu_summary();
    let detail = value_of(&emu, "V7 建站 字段/flags=0xb(1|2|8)/纹理/位置/计数");
    let (ints, floats) = tuple_fields(&detail);
    assert_eq!(ints.len(), 9, "V7 元组 9 标量");
    assert_eq!(floats.len(), 3, "V7 元组 pos 3 浮点");
    let sz_bits = [ints[0], ints[1], ints[2], ints[3]];
    let image_type = ints[4] as u32;
    let color = ints[5] as u32;
    let tex_handle = ints[6] as u32;
    let flags = ints[7] as u32;
    let count = ints[8];
    assert_eq!(image_type, 1);
    assert_eq!(color, 0xffff_ffff);
    assert_eq!(tex_handle, 0x5A5A_0000);
    assert_eq!(flags, 0xb);

    let mut reg = FallbackRegistry::new();
    let tex = TextureKey::Resolved(format!("handle:0x{tex_handle:08x}"));
    let mut install = |_file: &str, _image_type: u32| -> Option<TextureKey> {
        // 显式输入承载（安装替身口径：+0x4c＝0x5A5A0000+idx；前缀规则在安装侧）
        Some(tex.clone())
    };
    let idx = reg
        .create_slot(
            image_type,
            "TEXA",
            [100.0, 64.0],
            [50.0, 32.0],
            [10.0, 20.0, 30.0],
            &mut install,
        )
        .expect("建站成功");
    assert_eq!(idx, 0);
    let slot = reg.slot(0).unwrap();
    assert_eq!(slot.size_xy[0].to_bits() as i64, sz_bits[0], "size_x 位级");
    assert_eq!(slot.size_xy[1].to_bits() as i64, sz_bits[1], "size_y 位级");
    assert_eq!(
        slot.origin_xy[0].to_bits() as i64,
        sz_bits[2],
        "origin_x 位级"
    );
    assert_eq!(
        slot.origin_xy[1].to_bits() as i64,
        sz_bits[3],
        "origin_y 位级"
    );
    assert_eq!(slot.class, image_type);
    assert_eq!(slot.color, color);
    assert_eq!(slot.texture, Some(tex.clone()));
    assert_eq!(slot.flags, CREATE_FLAGS, "flags=0xb（1|2|8）");
    assert_eq!(
        slot.pos,
        [floats[0], floats[1], floats[2]],
        "pos（位置 setter）"
    );
    assert_eq!(reg.count() as i64, count, "计数 1");

    // 空槽复用（摘要 eax=0 count=1：槽 +4 写 2 清 active 后重建复用同槽——产品 freed 槽
    // （None）与 bit0=0 记录同扫）
    let reuse_detail = value_of(&emu, "V7 建站 空槽复用（bit0=0 扫描）");
    let reuse_idx = kv_int(&reuse_detail, "eax") as usize;
    let reuse_count = kv_int(&reuse_detail, "count");
    let freed = reg.remove(0).unwrap();
    assert_eq!(freed.flags & SLOT_ACTIVE, 0);
    let idx2 = reg
        .create_slot(
            image_type,
            "TEXA",
            [100.0, 64.0],
            [50.0, 32.0],
            [10.0, 20.0, 30.0],
            &mut install,
        )
        .expect("复用建站");
    assert_eq!(idx2, reuse_idx, "复用同槽");
    assert_eq!(reg.count() as i64, reuse_count, "计数不增");

    // 装载败：返 None、bit0 未置、槽立复用（A 节③）
    let mut reg2 = FallbackRegistry::new();
    let mut fail = |_file: &str, _t: u32| -> Option<TextureKey> { None };
    assert!(reg2
        .create_slot(
            0,
            "shadow.blp",
            [64.0, 64.0],
            [32.0, 32.0],
            [0.0; 3],
            &mut fail
        )
        .is_none());
    assert_eq!(reg2.count(), 1, "败站槽不压表");
    let s = reg2.slot(0).unwrap();
    assert_eq!(s.flags & SLOT_ACTIVE, 0, "bit0 未置");
    assert_eq!(s.texture, None, "+0x4c=0");
    let mut ok = |_file: &str, _t: u32| -> Option<TextureKey> {
        Some(TextureKey::Resolved("retry".to_string()))
    };
    assert_eq!(
        reg2.create_slot(
            0,
            "shadow.blp",
            [64.0, 64.0],
            [32.0, 32.0],
            [0.0; 3],
            &mut ok
        ),
        Some(0),
        "败站立复用"
    );
}

/// V11 克隆追加：几何重建同内容＋纹理同句柄＋flags|=9（ret/flags/tex 摘要机械解析）。
#[test]
fn splat_w_clone_v11() {
    let emu = emu_summary();
    let detail = value_of(&emu, "V11 克隆追加 几何重建同内容+纹理同句柄+flags|=9");
    let ret = kv_int(&detail, "ret") as usize;
    let flags = kv_hex(&detail, "flags");
    let tex = kv_hex(&detail, "tex");

    let mut reg = FallbackRegistry::new();
    let tex_key = TextureKey::Resolved(format!("handle:0x{tex:08x}"));
    let mut install = |_file: &str, _t: u32| -> Option<TextureKey> { Some(tex_key.clone()) };
    // 探针 V11：4 活动槽后克隆（ret=h0+1）——产品同构：无空槽时追加到尾
    for i in 0..ret {
        reg.create_slot(
            1,
            "TEXB",
            [100.0, 64.0],
            [50.0, 32.0],
            [10.0, 20.0, 30.0],
            &mut install,
        )
        .unwrap_or_else(|| panic!("建站 {i}"));
    }
    let src = reg.slot(ret - 1).unwrap().clone();
    let dst_idx = reg.clone_slot(ret - 1, tex_key.clone()).expect("克隆");
    assert_eq!(dst_idx, ret, "ret=h0+1（无空槽追加）");
    let dst = reg.slot(dst_idx).unwrap();
    assert_eq!(dst.flags, flags, "flags=0xb（0xb|9）");
    assert_eq!(dst.texture, Some(tex_key.clone()), "纹理同句柄");
    assert_eq!(dst.vertex_count, src.vertex_count, "几何重建同内容");
    assert_eq!(dst.index_count, src.index_count);
    assert_eq!(dst.indices, src.indices);
    assert_eq!(dst.positions, src.positions);
    assert_eq!(dst.uvs, src.uvs);
    assert_eq!(dst.normals, src.normals);
    assert_eq!(CLONE_FLAGS, SLOT_ACTIVE | SLOT_MARKED);
}

/// SPLAT-W 边界登记（走查器／逐顶点色体静态行——SPLAT-W2 已消费，本测试保持为锚）。
#[test]
fn splat_w2_boundary_registered() {
    let st = static_summary();
    pass_present(&st, "S16 FUN_6f741330");
    pass_present(&st, "S18 走查器");
    assert_eq!(CLASS_SHADOW, 0);
}

// ─────────────────────────
// SPLAT-W2（2026-12-07）：D 节走查器／E 节逐顶点色／e0268 增补 A/B 站序
// ─────────────────────────

/// D 节走查器地址锚与 S4b/S18 静态钉。
#[test]
fn splat_w2_walker_anchors() {
    let st = static_summary();
    assert_eq!(FN_WALKER, 0x6f7414b0);
    assert_eq!(FN_VERTEX_COLOR, 0x6f741330);
    assert_eq!(FN_AABB_OVERLAP, 0x6f6efef0);
    assert_eq!(FN_BLOCK_NO, 0x6f722b10);
    assert_eq!(FN_FRUSTUM, 0x6f6eff30);
    assert_eq!(FN_SINGLE_SLOT_STATION, 0x6f7373d0);
    assert_eq!(FN_SINGLE_SHELL, 0x6f76f190);
    assert_eq!(FN_SINGLE_HANDLER, 0x6f363289);
    // S4：走查器唯一调用方站（机械解析）
    let caller = kv_str_list(
        &value_of(
            &st,
            "S4 刷新走查器 FUN_6f7414b0 唯一调用方 6f714d10（每帧地形更新）",
        ),
        "",
    );
    assert_eq!(caller.len(), 1);
    assert_eq!(
        u32::from_str_radix(caller[0].trim_start_matches("0x"), 16).unwrap(),
        WALKER_ONLY_CALLER
    );
    assert_eq!(WALKER_ONLY_CALLER, 0x6f714d7b);
    // S4 填充两站（走查器站/单槽站序保持）
    let fill_stations = kv_str_list(
        &value_of(&st, "S4 顶点填充 FUN_6f740f10 两调用站（走查器/单槽站）"),
        "",
    );
    assert_eq!(fill_stations.len(), 2);
    // S4b 单槽站与薄壳静态行
    pass_present(
        &st,
        "S4b 单槽刷新+绘站位 FUN_6f7373d0（idx→槽；6f740f10+6f737310；ret 4）",
    );
    pass_present(
        &st,
        "S4b FUN_6f76f190 薄壳（push ecx=槽号；world→6f7373d0）唯一调用站 0x6f76f198",
    );
    // S18 走查器体 token（位1 清位4／填充清位3／矩形/块门/视锥；该行无独立值段）
    let line = st
        .lines()
        .find(|l| l.starts_with("[PASS] S18 走查器"))
        .expect("摘要缺 S18 走查器行");
    for token in ["6f6efef0", "+0x4e bit0", "6f6eff30"] {
        assert!(line.contains(token), "S18 走查器行缺 {token}: {line}");
    }
    // S16 逐顶点色体门 token（同形）
    let s16 = st
        .lines()
        .find(|l| l.starts_with("[PASS] S16 FUN_6f741330"))
        .expect("摘要缺 S16 行");
    assert!(s16.contains("bit7"), "S16 雾门 token");
    assert!(s16.contains("bit9"), "S16 水 alpha 门 token");
}

/// D 节走查器 V8 位级：三槽布线→f0/f1/f2 与 z0（摘要机械解析）＋块号/AABB 派生钉。
#[test]
fn splat_w2_walk_v8() {
    let emu = emu_summary();
    let detail = value_of(&emu, "V8 走查器 脏→填充清脏/位2 置清按视域交叠");
    let f0 = kv_hex(&detail, "f0");
    let f1 = kv_hex(&detail, "f1");
    let f2 = kv_hex(&detail, "f2");
    let z0 = kv_f32(&detail, "z0");

    let grid = probe_grid(None, true);
    let mk = |flags: u32| {
        let mut s = FallbackObject {
            class: 1,
            flags,
            pos: [10.0, 10.0, 0.0],
            origin_xy: [0.0; 2],
            size_xy: [100.0, 64.0],
            ..FallbackObject::default()
        };
        index_body::build(&mut s); // 探针预分配+索引（脏填充前提）
        s
    };
    let mut reg = FallbackRegistry::new();
    // 探针 V8：s0 脏+视内／s1 净+视外预设界／s2 净+已画（bit2 预置）
    let i0 = reg.clone_append(&mk(0));
    let i1 = reg.clone_append(&mk(0));
    let i2 = reg.clone_append(&mk(0));
    // 旗标按探针覆写（clone_append 的 |=9 由显式预设替代）
    reg.slot_mut(i0).unwrap().flags = SLOT_ACTIVE | SLOT_SHOWN | SLOT_MARKED;
    reg.slot_mut(i1).unwrap().flags = SLOT_ACTIVE | SLOT_SHOWN;
    reg.slot_mut(i2).unwrap().flags = SLOT_ACTIVE | SLOT_SHOWN | SLOT_VISIBLE;
    // 预设界框（s0 脏槽将被填充重算；s1/s2 保留预设）
    let in_view = war3::render::terrain_cliff_fallback::SplatBounds {
        x0: 10.0,
        y0: 10.0,
        zmin: 0.0,
        x1: 266.0,
        y1: 266.0,
        zmax: 0.0,
    };
    let out_view = war3::render::terrain_cliff_fallback::SplatBounds {
        x0: 5000.0,
        y0: 5000.0,
        zmin: 0.0,
        x1: 5256.0,
        y1: 5256.0,
        zmax: 0.0,
    };
    reg.slot_mut(i0).unwrap().bounds = in_view;
    reg.slot_mut(i1).unwrap().bounds = out_view;
    reg.slot_mut(i2).unwrap().bounds = in_view;

    let view = walk::SplatView {
        x0: -2000.0,
        y0: -2000.0,
        x1: 2000.0,
        y1: 2000.0,
    };
    let inputs = walk::WalkInputs {
        view,
        grid: &grid,
        water_level: None,
        color: vertex_color::ColorInputs {
            shadow_image_color: 0xff80_8080,
            fog_at: &|_| 0,
            water_lut_at: &|_| 0,
        },
        block_visible: &|b| b == 10, // 探针：仅块 10 可见
        frustum: &|_| true,          // 探针替身放行
    };
    walk::refresh(&mut reg, &inputs);

    assert_eq!(reg.slot(i0).unwrap().flags, f0, "s0 脏→填充清脏+可视位");
    assert_eq!(reg.slot(i1).unwrap().flags, f1, "s1 视外→清位2");
    assert_eq!(reg.slot(i2).unwrap().flags, f2, "s2 视内保持位2");
    assert_eq!(
        reg.slot(i0).unwrap().positions[0][2],
        z0,
        "s0 首顶点 z（净网格=z 表值）"
    );
    // 走查器序：s1 保持预设界框（净槽不填充）
    assert_eq!(reg.slot(i1).unwrap().bounds, out_view);
    // s0 填充后界框重算（pos(10,10)/origin(0,0)→c0=r0=8→(0,0)-(256,256)）
    let b0 = reg.slot(i0).unwrap().bounds;
    assert_eq!((b0.x0, b0.y0, b0.x1, b0.y1), (0.0, 0.0, 256.0, 256.0));

    // 块号派生钉（探针注释：FUN_6f722b10(10,10)→bx=by=2、idx=by*4+bx=10）
    assert_eq!(walk::block_no(&[10.0, 10.0, 0.0], &grid), 10);
    assert_eq!(
        walk::block_no(&[10.0 - 128.0, 10.0, 0.0], &grid),
        9,
        "bx=1→idx 9"
    );
    // 越界钳：远端坐标钳到 (cols−1)>>2=3（块列数 4）
    assert_eq!(walk::block_no(&[1.0e6, 1.0e6, 0.0], &grid), 3 * 4 + 3);
    // AABB（V8 行为钉：界框 5000..5256 对视域不交；10..266 交）
    assert!(!walk::aabb_overlap(&out_view, &view));
    assert!(walk::aabb_overlap(&in_view, &view));
}

/// 走查器体伪码路径产品扩向量（raw 体路径钉；探针未单列——可见转不可见／隐藏脏槽
/// 不动／脏+视外=填充发生但位2 清）。
#[test]
fn splat_w2_walk_transition_vectors() {
    let grid = probe_grid(None, true);
    let mk = |flags: u32| {
        let mut s = FallbackObject {
            class: 1,
            flags,
            pos: [10.0, 10.0, 0.0],
            origin_xy: [0.0; 2],
            size_xy: [100.0, 64.0],
            ..FallbackObject::default()
        };
        index_body::build(&mut s);
        s
    };
    let mut reg = FallbackRegistry::new();
    let v3 = reg.clone_append(&mk(0)); // 预置位2+视外 ⇒ 可见转不可见
    let v4 = reg.clone_append(&mk(0)); // 隐藏+脏 ⇒ 旗不动（不填充不清脏）
    let v5 = reg.clone_append(&mk(0)); // 脏+pos 视外 ⇒ 填充发生+位2 清
    let out_bounds = war3::render::terrain_cliff_fallback::SplatBounds {
        x0: 5000.0,
        y0: 5000.0,
        zmin: 0.0,
        x1: 5256.0,
        y1: 5256.0,
        zmax: 0.0,
    };
    let in_bounds = war3::render::terrain_cliff_fallback::SplatBounds {
        x0: 0.0,
        y0: 0.0,
        zmin: 0.0,
        x1: 256.0,
        y1: 256.0,
        zmax: 0.0,
    };
    reg.slot_mut(v3).unwrap().flags = SLOT_ACTIVE | SLOT_SHOWN | SLOT_VISIBLE;
    reg.slot_mut(v3).unwrap().bounds = out_bounds;
    reg.slot_mut(v4).unwrap().flags = SLOT_ACTIVE | SLOT_MARKED; // bit1 失（隐藏+脏）
    reg.slot_mut(v4).unwrap().bounds = in_bounds;
    // v5 走查器序＝先填充后 AABB——pos 本身须视外，填充重算的界框才保持视外
    // （引擎语义：脏槽以填充后的真实界框参与可见判定）
    reg.slot_mut(v5).unwrap().flags = SLOT_ACTIVE | SLOT_SHOWN | SLOT_MARKED;
    reg.slot_mut(v5).unwrap().pos = [10000.0, 10000.0, 0.0];

    let inputs = walk::WalkInputs {
        view: walk::SplatView {
            x0: -2000.0,
            y0: -2000.0,
            x1: 2000.0,
            y1: 2000.0,
        },
        grid: &grid,
        water_level: None,
        color: vertex_color::ColorInputs {
            shadow_image_color: 0xff80_8080,
            fog_at: &|_| 0,
            water_lut_at: &|_| 0,
        },
        block_visible: &|b| b == 10,
        frustum: &|_| true,
    };
    walk::refresh(&mut reg, &inputs);
    // 可见转不可见（体伪码 `and [esi+4],0xfffffffb` 路径）
    assert_eq!(
        reg.slot(v3).unwrap().flags,
        SLOT_ACTIVE | SLOT_SHOWN,
        "预置位2+视外 ⇒ 清位2"
    );
    // 隐藏+脏：bit1 失→清位2 跳（脏位保留、不填充——positions 保持索引体零填）
    assert_eq!(
        reg.slot(v4).unwrap().flags,
        SLOT_ACTIVE | SLOT_MARKED,
        "隐藏脏槽旗不动"
    );
    assert_eq!(
        reg.slot(v4).unwrap().positions[0],
        [0.0, 0.0, 0.0],
        "隐藏脏槽不填充"
    );
    // 脏+视外：填充发生（z=z 表值）且位2 清、脏位清
    assert_eq!(
        reg.slot(v5).unwrap().flags,
        SLOT_ACTIVE | SLOT_SHOWN,
        "脏+视外 ⇒ 填充+清脏+清位2"
    );
    assert_eq!(
        reg.slot(v5).unwrap().positions[0][2],
        Z_TABLE[1],
        "填充发生"
    );
}

/// E 节逐顶点色 V9（雾支）／V10（水上 alpha 支）——经填充尾调真流＋stride 4 联动。
#[test]
fn splat_w2_vertex_color_v9_v10() {
    let emu = emu_summary();
    let want_v9 = kv_hex(
        &value_of(&emu, "V9 逐顶点色 雾支（基色×雾替身全顶点）"),
        "want",
    );
    let want_v10 = kv_hex(
        &value_of(&emu, "V10 逐顶点色 水上 alpha=基α×LUTα/255"),
        "want",
    );

    // V9：flags 2|8|0x80|0x400、基色 0xFF203040、雾替身 0x60402020 → 全顶点 0x60080608
    let grid = probe_grid(None, true);
    let mut s9 = probe_slot(SLOT_SHOWN | SLOT_MARKED | SLOT_FOG | SLOT_WATER_ALPHA, 0.0);
    s9.color = 0xff20_3040;
    index_body::build(&mut s9);
    let fog_v = 0x6040_2020u32;
    let ci9 = vertex_color::ColorInputs {
        shadow_image_color: 0xff80_8080,
        fog_at: &|_| fog_v,
        water_lut_at: &|_| 0,
    };
    vertex_fill::fill(&mut s9, &grid, None, Some(&ci9)); // 真流＝填充尾调（探针 V9 同径）
    assert_eq!(s9.color_count, s9.vertex_count, "色计数=顶点数");
    assert!(
        s9.vertex_colors.iter().all(|&c| c == want_v9),
        "V9 全顶点 0x{want_v9:08x} got={:?}",
        &s9.vertex_colors[..3]
    );
    // 尾调后 [+0x84]==[+0x54] ⇒ 绘制色分支 stride 4（勘误②消费链自动生效）
    let mut draw = s9.clone();
    draw.flags |= SLOT_VISIBLE;
    draw.texture = Some(TextureKey::DefaultBucket);
    let calls9 = fallback_calls(&draw).unwrap();
    let DeviceCall::EmitVertexStream(st) = &calls9[1] else {
        panic!("第 2 站应为顶点流");
    };
    assert_eq!(st.color_stride, 4, "逐顶点色 stride 4");

    // V10：flags 2|8|0x200|0x400（无雾位）、LUT 替身 0x80102030 → 全顶点 0x80203040（仅 A 乘）
    let mut s10 = probe_slot(
        SLOT_SHOWN | SLOT_MARKED | SLOT_SUB200 | SLOT_WATER_ALPHA,
        0.0,
    );
    s10.color = 0xff20_3040;
    index_body::build(&mut s10);
    let lut_v = 0x8010_2030u32;
    let ci10 = vertex_color::ColorInputs {
        shadow_image_color: 0xff80_8080,
        fog_at: &|_| 0,
        water_lut_at: &|_| lut_v,
    };
    vertex_fill::fill(&mut s10, &grid, None, Some(&ci10));
    assert!(
        s10.vertex_colors.iter().all(|&c| c == want_v10),
        "V10 全顶点 0x{want_v10:08x} got={:?}",
        &s10.vertex_colors[..3]
    );
    // 位级分解：RGB 保持基色、A=0xFF×0x80/255=0x80
    let base = 0xff20_3040u32;
    let got = s10.vertex_colors[0];
    assert_eq!(got & 0x00ff_ffff, base & 0x00ff_ffff, "V10 RGB 保持");
    assert_eq!(got >> 24, 0x80, "V10 A=magic_div(0xFF,0x80)");
}

/// e0268 增补 A/B：帧层 21 站序（S2 机械解析）＋分派臂 case→(类,子模式)＋带发射清单。
#[test]
fn splat_w2_frame_station_order() {
    let st = static_summary();
    // S2 21 站层号序逐项
    let seq: Vec<i64> = kv_int_list(&value_of(&st, "S2 帧层发射序（6f3681c0 层号序）"), "");
    assert_eq!(seq.len(), 21, "S2 序 21 站");
    for (i, v) in seq.iter().enumerate() {
        assert_eq!(*v as u8, FRAME_STATION_ORDER[i], "S2 站 {i}：层号 {v}");
    }
    // S1 分派臂钉：影回退两臂（push 序）与 6f737400 类号臂值序 1/2/3/5
    pass_present(&st, "S1 case2 影回退臂 push{1,1,0}→6f737620(0,1,1)");
    pass_present(&st, "S1 case3 影回退臂 push{2,1,0}→6f737620(0,1,2)");
    let class_arms: Vec<Vec<String>> = st
        .lines()
        .filter(|l| l.starts_with("[PASS] S1 case→6f737400("))
        .map(|l| {
            let detail = l
                .split_once("  ")
                .map(|(_, v)| v.trim().to_string())
                .unwrap_or_default();
            kv_str_list(&detail, "")
        })
        .collect();
    assert_eq!(class_arms.len(), 4, "S1 四条 6f737400 类号臂");
    for (i, class) in [1u32, 2, 3, 5].iter().enumerate() {
        // 臂 push 序＝[push 0, push 类号, call 0x6f771060, …]（S1 值序）
        assert_eq!(
            class_arms[i][1],
            format!("push {class}"),
            "臂 {i} 应 push 类号 {class}: {:?}",
            class_arms[i]
        );
    }
    // 产品表与 S1 臂序一致（case→(类,子)）
    let cases: Vec<u8> = DISPATCH_FALLBACK_ARMS.iter().map(|a| a.0).collect();
    assert_eq!(cases, [2, 3, 9, 10, 11, 16], "叠层臂 case 序");
    assert_eq!(DISPATCH_FALLBACK_ARMS[0].1, CLASS_SHADOW);
    assert_eq!(DISPATCH_FALLBACK_ARMS[2].1, CLASS_SELECTION_CIRCLE);
    assert_eq!(DISPATCH_FALLBACK_ARMS[3].1, CLASS_MARKER_2);
    assert_eq!(DISPATCH_FALLBACK_ARMS[4].1, CLASS_MARKER_3);
    assert_eq!(
        DISPATCH_FALLBACK_ARMS[5].1, 5,
        "case16=类 5（无帧层站，如实登记）"
    );
    assert_eq!(DISPATCH_FALLBACK_ARMS[0].2, 1, "case2 子模式 1");
    assert_eq!(DISPATCH_FALLBACK_ARMS[1].2, 2, "case3 子模式 2 水上");

    // 带发射清单：五类槽各一（类 0 另备水上变体），全过门（ACTIVE|SHOWN|VISIBLE|0x40）
    let mk = |class: u32, extra: u32| FallbackObject {
        class,
        flags: SLOT_ACTIVE | SLOT_SHOWN | SLOT_VISIBLE | SLOT_GATE_40 | extra,
        texture: Some(TextureKey::DefaultBucket),
        vertex_count: 9,
        index_count: 36,
        color_count: 9,
        ..FallbackObject::default()
    };
    let mut reg = FallbackRegistry::new();
    let i4 = reg.clone_append(&mk(CLASS_UBERSPLAT, 0));
    let i0 = reg.clone_append(&mk(CLASS_SHADOW, 0));
    let i0w = reg.clone_append(&mk(CLASS_SHADOW, SLOT_SUB200));
    let i2 = reg.clone_append(&mk(CLASS_MARKER_2, 0));
    let i3 = reg.clone_append(&mk(CLASS_MARKER_3, 0));
    let i1 = reg.clone_append(&mk(CLASS_SELECTION_CIRCLE, 0));
    let frame = SplatFrame {
        registry: &reg,
        load_flag: false,
        ubersplat_gate: true,
        shadow_fallback_gate: true,
        class3_enabled: true,
        single_slot: Some(i4),
        single_slot_enabled: true,
        colors: SplatColorInputs::default(),
        gpu: None,
    };
    let em: StationEmission = frame.emission();
    assert_eq!(
        em,
        vec![
            (SplatStation::UberSplatClass4, vec![i4]),
            (SplatStation::ShadowFallbackSub1, vec![i0]),
            (SplatStation::MarkerClass2, vec![i2]),
            (SplatStation::MarkerClass3, vec![i3]),
            (SplatStation::ShadowFallbackSub2Water, vec![i0w]),
            (SplatStation::SelectionClass1, vec![i1]),
            (SplatStation::SingleSlot, vec![i4]),
        ],
        "叠层七站序（e0268 增补 B：19→3→8→17→4→7→21）"
    );
    // 门关变体：类 3 门关→整站缺席；UberSplat 门关→首站缺席；单槽门关→尾站缺席
    let gated = SplatFrame {
        registry: &reg,
        load_flag: false,
        ubersplat_gate: false,
        shadow_fallback_gate: true,
        class3_enabled: false,
        single_slot: None,
        single_slot_enabled: false,
        colors: SplatColorInputs::default(),
        gpu: None,
    };
    let em2 = gated.emission();
    assert_eq!(
        em2,
        vec![
            (SplatStation::ShadowFallbackSub1, vec![i0]),
            (SplatStation::MarkerClass2, vec![i2]),
            (SplatStation::ShadowFallbackSub2Water, vec![i0w]),
            (SplatStation::SelectionClass1, vec![i1]),
        ],
        "门关站整站缺席"
    );
}

/// 单槽站强刷半边：无条件填充（非脏也刷）＋空槽 false。
#[test]
fn splat_w2_force_refresh() {
    let grid = probe_grid(None, true);
    let mut reg = FallbackRegistry::new();
    let mut s = FallbackObject {
        class: 1,
        flags: SLOT_ACTIVE | SLOT_SHOWN | SLOT_VISIBLE, // 非脏
        pos: [10.0, 10.0, 0.0],
        origin_xy: [0.0; 2],
        size_xy: [100.0, 64.0],
        ..FallbackObject::default()
    };
    index_body::build(&mut s);
    let i0 = reg.clone_append(&s);
    let ci = vertex_color::ColorInputs {
        shadow_image_color: 0xff80_8080,
        fog_at: &|_| 0,
        water_lut_at: &|_| 0,
    };
    assert!(walk::force_refresh(&mut reg, i0, &grid, None, Some(&ci)));
    assert_eq!(
        reg.slot(i0).unwrap().positions[0][2],
        Z_TABLE[1],
        "强刷＝无条件填充（z 表值锚）"
    );
    assert!(
        !walk::force_refresh(&mut reg, 9, &grid, None, None),
        "空槽 false"
    );
    // bit10 槽强刷也走尾调
    let mut s10 = FallbackObject {
        class: 1,
        flags: SLOT_ACTIVE | SLOT_SHOWN | SLOT_WATER_ALPHA,
        pos: [10.0, 10.0, 0.0],
        origin_xy: [0.0; 2],
        size_xy: [100.0, 64.0],
        ..FallbackObject::default()
    };
    index_body::build(&mut s10);
    let i1 = reg.clone_append(&s10);
    assert!(walk::force_refresh(&mut reg, i1, &grid, None, Some(&ci)));
    assert_eq!(reg.slot(i1).unwrap().color_count, s10.vertex_count);
}

// ─────────────────────────
// SELPOOL-W：选圈类槽建站→走查器→站 7 发射（E-0264 面①生命周期×E-0300 增补（SPLAT-EV）
// A 建站契约×e0268 增补 A/B 站序；契约与未决边界＝render/selection_circle/pool.rs 模块头）
// ─────────────────────────

/// 语料形 `[SelectionCircle]` 配置（增补二 Q2 键值：NumSizes=3／Size00=100／Size01=300／
/// Size02 缺席；纹理 SelectionCircle{Small,Med,Large}{,Dotted}）。
fn selcfg() -> SelectionCircleConfig {
    let mut config = SelectionCircleConfig::default();
    config.num_sizes = 3;
    config.size_values = vec![(0, 100.0), (1, 300.0)];
    config.sizes = vec![100.0, 300.0, 0.0];
    for (i, name) in ["Small", "Med", "Large"].iter().enumerate() {
        config.textures.push((
            i as i32,
            format!("ReplaceableTextures\\Selection\\SelectionCircle{name}"),
        ));
        config.textures_dotted.push((
            i as i32,
            format!("ReplaceableTextures\\Selection\\SelectionCircle{name}Dotted"),
        ));
    }
    config
}

/// 池建槽（显式选择入口）→显式地形+可见输入走查器→站 7（选圈类 1）发射清单。
#[test]
fn selection_pool_slot_enters_station7() {
    let grid = probe_grid(None, true);
    let config = selcfg();
    let profile = ShapeProfile {
        num_sizes: config.num_sizes,
        sizes: &config.sizes,
    };
    let colors = RelationColors {
        friend: 0x0A11_2201,
        neutral: 0x0102_0304,
        enemy: 0x0506_0708,
    };
    let mut circles = SelectionCircles::new();
    let mut pool = SelectionCirclePool::new();
    let mut reg = FallbackRegistry::new();
    let files: std::cell::RefCell<Vec<String>> = std::cell::RefCell::new(Vec::new());
    let mut install = |file: &str, image_type: u32| -> Option<TextureKey> {
        assert_eq!(
            image_type, CLASS_SELECTION_CIRCLE,
            "建圈体 imageType=1 硬编码"
        );
        files.borrow_mut().push(file.to_string());
        Some(TextureKey::Path(file.to_string()))
    };

    // 选中两单位：1=本地 Plain（pos (10,10,0) 视内）/2=非本地 Dotted；size 100→m=100
    // 等值不取档→Size01=300 档 1=Med（增补二 Q2 语料分档走查）。
    let snap = SelectionSnapshot::from_members(&[SelectionMember(1), SelectionMember(2)]);
    pool.sync_selection(
        &mut reg,
        &mut circles,
        &snap,
        |u| ShowInput {
            gate_29c: true,
            gate_30e9a0_zero: true,
            friend_fallback_gate_18: false,
            local: u == 1,
            color: CircleColor::Neutral,
            size: [100.0, 100.0],
            pos: [10.0, 10.0, 0.0],
            profile,
        },
        |_| false,
        &config,
        &colors,
        &mut install,
    );
    assert_eq!(pool.slot_of(1), Some(0));
    assert_eq!(pool.slot_of(2), Some(1));
    assert_eq!(reg.slot(0).unwrap().flags, CREATE_FLAGS, "Plain 终态 0xb");
    assert_eq!(
        reg.slot(1).unwrap().flags,
        CREATE_FLAGS | SLOT_DOTTED,
        "Dotted bit8 置（零脏位）"
    );
    assert_eq!(
        files.borrow()[0],
        "ReplaceableTextures\\Selection\\SelectionCircleMed"
    );
    assert_eq!(
        files.borrow()[1],
        "ReplaceableTextures\\Selection\\SelectionCircleMedDotted"
    );

    // 显式地形（探针公共网格）＋可见输入走查器：脏槽填充＋位2 置（走查器六步）。
    let inputs = walk::WalkInputs {
        view: walk::SplatView {
            x0: -2000.0,
            y0: -2000.0,
            x1: 2000.0,
            y1: 2000.0,
        },
        grid: &grid,
        water_level: None,
        color: vertex_color::ColorInputs {
            shadow_image_color: 0xff80_8080,
            fog_at: &|_| 0,
            water_lut_at: &|_| 0,
        },
        block_visible: &|_| true,
        frustum: &|_| true,
    };
    walk::refresh(&mut reg, &inputs);
    assert_eq!(
        reg.slot(0).unwrap().flags,
        (CREATE_FLAGS & !SLOT_MARKED) | SLOT_VISIBLE,
        "走查器位2＝本帧可视＋清脏（帧前更新面）"
    );
    assert_eq!(
        reg.slot(0).unwrap().positions[0][2],
        Z_TABLE[1],
        "class 1 z 抬升＝z 表[1]=3.0（零高网格）"
    );

    // 站序（e0268 增补 B）：站 7（选圈类 1）含两槽——bit8 无门读者＝登记负观察（S8/S17）；
    // UberSplat/类 3/单槽站门关整站缺席；影回退两站/类 2 空站照运行。
    // load_flag＝`[0x6fbed448]` 回退门第二析取项（运行期值沿留＝显式输入；池出槽不带
    // 0x20/0x40——两旗运行期写方沿留，回退门第三析取项 `(f&0x40)∨load∨(f&0x20)` 以帧级
    // load 旗满足＝显式输入选择）。
    let frame = SplatFrame {
        registry: &reg,
        load_flag: true,
        ubersplat_gate: false,
        shadow_fallback_gate: true,
        class3_enabled: false,
        single_slot: None,
        single_slot_enabled: false,
        colors: SplatColorInputs::default(),
        gpu: None,
    };
    assert_eq!(
        frame.emission(),
        vec![
            (SplatStation::ShadowFallbackSub1, vec![]),
            (SplatStation::MarkerClass2, vec![]),
            (SplatStation::ShadowFallbackSub2Water, vec![]),
            (SplatStation::SelectionClass1, vec![0, 1]),
        ],
        "池建槽进入已登记选圈发射站（站序＝FRAME_STATION_ORDER 叠层段）"
    );
}

/// 显隐经走查器→站 7 的帧面消费（E-0264 增补四 A／F.V1）：取消＝bit1 清→走查器位2 清→
/// 站 7 缺席；重选未命中＝ColorNeutral＋bit1 复置→位2 复置→站 7 回列；重选命中＝零动作
/// →保持缺席。
#[test]
fn selection_pool_hide_show_walker_consumption() {
    let grid = probe_grid(None, true);
    let config = selcfg();
    let profile = ShapeProfile {
        num_sizes: config.num_sizes,
        sizes: &config.sizes,
    };
    let colors = RelationColors {
        friend: 0x0A11_2201,
        neutral: 0x0102_0304,
        enemy: 0x0506_0708,
    };
    let mut circles = SelectionCircles::new();
    let mut pool = SelectionCirclePool::new();
    let mut reg = FallbackRegistry::new();
    let mut install =
        |file: &str, _t: u32| -> Option<TextureKey> { Some(TextureKey::Path(file.to_string())) };
    let input = || ShowInput {
        gate_29c: true,
        gate_30e9a0_zero: true,
        friend_fallback_gate_18: false,
        local: true,
        color: CircleColor::Neutral,
        size: [100.0, 100.0],
        pos: [10.0, 10.0, 0.0],
        profile,
    };
    let one = SelectionSnapshot::from_members(&[SelectionMember(1)]);
    let none = SelectionSnapshot::from_members(&[]);
    let inputs = walk::WalkInputs {
        view: walk::SplatView {
            x0: -2000.0,
            y0: -2000.0,
            x1: 2000.0,
            y1: 2000.0,
        },
        grid: &grid,
        water_level: None,
        color: vertex_color::ColorInputs {
            shadow_image_color: 0xff80_8080,
            fog_at: &|_| 0,
            water_lut_at: &|_| 0,
        },
        block_visible: &|_| true,
        frustum: &|_| true,
    };
    let station = |reg: &FallbackRegistry| {
        SplatFrame {
            registry: reg,
            load_flag: true,
            ubersplat_gate: false,
            shadow_fallback_gate: true,
            class3_enabled: false,
            single_slot: None,
            single_slot_enabled: false,
            colors: SplatColorInputs::default(),
            gpu: None,
        }
        .emission()
        .into_iter()
        .find(|(s, _)| *s == SplatStation::SelectionClass1)
        .expect("站 7 照常运行")
        .1
    };

    // 建槽→走查→站 7 列槽 0（位2 置、脏位清）。
    pool.sync_selection(
        &mut reg,
        &mut circles,
        &one,
        |_| input(),
        |_| false,
        &config,
        &colors,
        &mut install,
    );
    walk::refresh(&mut reg, &inputs);
    assert_eq!(
        reg.slot(0).unwrap().flags,
        (CREATE_FLAGS & !SLOT_MARKED) | SLOT_VISIBLE
    );
    assert_eq!(station(&reg), vec![0]);

    // 取消：只清 bit1（位2 待走查器帧前更新）——关联/槽号保留。
    pool.sync_selection(
        &mut reg,
        &mut circles,
        &none,
        |_| input(),
        |_| false,
        &config,
        &colors,
        &mut install,
    );
    assert_eq!(pool.slot_of(1), Some(0));
    assert_eq!(
        reg.slot(0).unwrap().flags,
        SLOT_ACTIVE | SLOT_VISIBLE,
        "只清 bit1"
    );
    assert_eq!(station(&reg), vec![0], "同帧内位2 未刷新＝仍列");

    // 走查器帧前更新：bit1 清→②清位2→站 7 缺席（不重填充）。
    walk::refresh(&mut reg, &inputs);
    assert_eq!(reg.slot(0).unwrap().flags, SLOT_ACTIVE, "位2 随 bit1 清");
    assert_eq!(station(&reg), Vec::<usize>::new());
    assert_eq!(pool.slot_of(1), Some(0), "隐藏不释放");

    // 重选 + 选表命中：零动作——保持隐藏、站 7 仍缺席。
    pool.sync_selection(
        &mut reg,
        &mut circles,
        &one,
        |_| input(),
        |_| true,
        &config,
        &colors,
        &mut install,
    );
    assert_eq!(reg.slot(0).unwrap().flags, SLOT_ACTIVE, "命中→bit1 维持 0");
    walk::refresh(&mut reg, &inputs);
    assert_eq!(station(&reg), Vec::<usize>::new(), "命中零动作＝不出帧");

    // 重选 + 未命中：ColorNeutral 再上色＋bit1 复置→走查→站 7 回列。
    pool.sync_selection(
        &mut reg,
        &mut circles,
        &one,
        |_| input(),
        |_| false,
        &config,
        &colors,
        &mut install,
    );
    assert_eq!(reg.slot(0).unwrap().flags, SLOT_ACTIVE | SLOT_SHOWN);
    assert_eq!(reg.slot(0).unwrap().color, colors.neutral);
    walk::refresh(&mut reg, &inputs);
    assert_eq!(
        reg.slot(0).unwrap().flags,
        (CREATE_FLAGS & !SLOT_MARKED) | SLOT_VISIBLE
    );
    assert_eq!(station(&reg), vec![0]);
}

// ─────────────────────────
// SPLAT-W3：层 7／case 9／class 1 提交数据（E-0300 增补（SPLAT-EV）F/G×增补十 A/B；
// 契约与未闭状态＝render/splat_draw.rs 模块头）
// ─────────────────────────

/// 站 7 提交清单：池建两槽（Plain/Dotted）经走查器刷新→逐槽提交数据全字段
/// （层号 7／槽序／顶点索引数／色带／纹理身份／设备态）＋无纹理槽跳过。
#[test]
fn splat_w3_class1_submission() {
    let st = static_summary();
    let emu = emu_summary();
    let grid = probe_grid(None, true);
    let config = selcfg();
    let profile = ShapeProfile {
        num_sizes: config.num_sizes,
        sizes: &config.sizes,
    };
    let colors = RelationColors {
        friend: 0x0A11_2201,
        neutral: 0x0102_0304,
        enemy: 0x0506_0708,
    };
    let mut circles = SelectionCircles::new();
    let mut pool = SelectionCirclePool::new();
    let mut reg = FallbackRegistry::new();
    let mut install =
        |file: &str, _t: u32| -> Option<TextureKey> { Some(TextureKey::Path(file.to_string())) };
    let snap = SelectionSnapshot::from_members(&[SelectionMember(1), SelectionMember(2)]);
    pool.sync_selection(
        &mut reg,
        &mut circles,
        &snap,
        |u| ShowInput {
            gate_29c: true,
            gate_30e9a0_zero: true,
            friend_fallback_gate_18: false,
            local: u == 1,
            color: CircleColor::Neutral,
            size: [100.0, 100.0],
            pos: [10.0, 10.0, 0.0],
            profile,
        },
        |_| false,
        &config,
        &colors,
        &mut install,
    );
    // 空槽面：合法类 1 记录但纹理未装（+0x4c==0）——提交面须跳过而非造空提交。
    let mut bare = FallbackObject {
        class: CLASS_SELECTION_CIRCLE,
        flags: SLOT_ACTIVE | SLOT_SHOWN | SLOT_GATE_40,
        pos: [10.0, 10.0, 0.0],
        origin_xy: [50.0, 50.0],
        size_xy: [100.0, 100.0],
        ..FallbackObject::default()
    };
    index_body::build(&mut bare);
    let bare_idx = reg.clone_append(&bare);
    assert_eq!(bare_idx, 2, "追加在池两槽之后");

    // 帧前更新（走查器六步）：脏槽填充＋位2 置＋清脏。
    let inputs = walk::WalkInputs {
        view: walk::SplatView {
            x0: -2000.0,
            y0: -2000.0,
            x1: 2000.0,
            y1: 2000.0,
        },
        grid: &grid,
        water_level: None,
        color: vertex_color::ColorInputs {
            shadow_image_color: 0xff80_8080,
            fog_at: &|_| 0,
            water_lut_at: &|_| 0,
        },
        block_visible: &|_| true,
        frustum: &|_| true,
    };
    walk::refresh(&mut reg, &inputs);

    let frame = SplatFrame {
        registry: &reg,
        load_flag: true,
        ubersplat_gate: false,
        shadow_fallback_gate: true,
        class3_enabled: false,
        single_slot: None,
        single_slot_enabled: false,
        colors: SplatColorInputs::default(),
        gpu: None,
    };
    let sub = frame.submission();

    // 跳过面：无纹理槽不进提交（不静默造空提交）。
    assert_eq!(sub.skips.len(), 1, "仅裸槽被跳过");
    assert_eq!(sub.skips[0].slot, bare_idx);
    assert_eq!(sub.skips[0].layer, LAYER_SELECTION_CLASS1);
    assert_eq!(sub.skips[0].reason, SplatSkipReason::TextureMissing);

    // 槽序＝引擎逐槽序（槽下标升序）。
    assert_eq!(
        sub.draws.iter().map(|d| d.slot).collect::<Vec<_>>(),
        vec![0, 1],
        "槽序＝ctx+0x2cc 数组序"
    );
    // 几何计数（size 100 ⇒ subdiv=2 ⇒ 9 顶点／16 索引；V2b 位级 n=16）。
    let v2b: Vec<i64> = kv_int_list(&value_of(&emu, "V2b 索引体 subdiv/计数/内容"), "idx");
    assert_eq!(v2b.len(), 8, "V2b 索引前缀 8 项");
    let want_idx: Vec<u16> = v2b.iter().map(|v| *v as u16).collect();
    // 顶点 z 锚＝S5 z 表[1]（class 1 抬升 3.0）。
    let z1 = bracket_f32s(&value_of(&st, "S5 imageType z 抬升表 10 项"))[1];
    // UV 式（C 节）：pos(10,10)／origin(50,50)／size(100,100)／网格原点 −1024 ⇒
    // c0=r0=trunc(984×0.0078125)=7、x0=y0=−128、frac=88 ⇒ u=−frac/size、v=1+frac/size。
    let frac = 88.0f32;
    let (want_u, want_v) = (-frac / 100.0, 1.0 + frac / 100.0);
    for d in &sub.draws {
        assert_eq!(d.layer, 7, "层号＝e0268 增补 B 站 7（case9 选圈类 1）");
        assert_eq!(d.layer, LAYER_SELECTION_CLASS1);
        assert_eq!(d.class, CLASS_SELECTION_CIRCLE);
        assert_eq!(d.vertex_count(), 9, "subdiv 2×2 ⇒ (2+1)²=9 顶点");
        assert_eq!(d.index_count(), 16, "V2b n=16");
        assert_eq!(d.positions.len(), 9);
        assert_eq!(d.normals.len(), 9);
        assert_eq!(d.uvs.len(), 9);
        assert_eq!(d.indices.len(), 16);
        assert_eq!(&d.indices[..8], &want_idx[..], "索引内容＝V2b 行模式前缀");
        // 顶点流实参（V6 位级：位置 12B／法线 12B／UV 8B；常量色 stride 0）。
        assert_eq!(
            (
                d.stream.pos_stride,
                d.stream.nrm_stride,
                d.stream.color_stride,
                d.stream.uv0_stride
            ),
            (12, 12, 0, 8),
            "FUN_6f0e35b0 实参步长族"
        );
        assert_eq!(d.vertex_format, VertexFormat::FALLBACK, "格式 (0,3)");
        // 色带：无 bit10 ⇒ 常量色＝[+0x48]（class 1 非影支直返）＝ColorNeutral。
        assert_eq!(d.color_band, SplatColorBand::Constant(colors.neutral));
        assert_eq!(d.color_band.stride(), 0);
        assert!(d.vertex_colors.is_empty(), "常量色支无逐顶点色片");
        // 设备态（增补十 A/B class 1＝state 0x9）。
        let dev = d.device;
        assert_eq!((dev.state, dev.fmt, dev.blend), (0x9, 2, 2));
        assert!(!dev.lighting, "class 1 Lighting OFF");
        assert!(dev.fog, "class 1 Fog ON");
        assert!(dev.depth_lequal, "class 1 DepthFunc LEQUAL");
        assert!(!dev.depth_write, "回退类一律禁深写");
        assert!(dev.cull_face);
        assert!(dev.draw_buffer_back);
        assert_eq!(
            (dev.blend_src, dev.blend_dst),
            (0x302, 0x303),
            "BLEND_TABLE[2]"
        );
        assert_eq!(dev.alpha_ref, 4, "ALPHAREF_TABLE[2]=4");
        assert_eq!(dev.draw_mode, 4, "内部 mode 4＝GL_TRIANGLE_STRIP");
        // 几何内容：世界 128 网格吸附＋z 表[1]=3.0（零高网格）。
        for (i, p) in d.positions.iter().enumerate() {
            assert_eq!(p[0] % 128.0, 0.0, "顶点 {i} x 落在 128 网格线");
            assert_eq!(p[1] % 128.0, 0.0, "顶点 {i} y 落在 128 网格线");
            assert_eq!(p[2], z1, "顶点 {i} z＝z 表[1]（class 1）");
            assert_eq!(d.normals[i], [0.0, 0.0, 1.0], "法线＝角记录 +0x10 直拷");
        }
        assert!(
            (d.uvs[0][0] - want_u).abs() < 1e-6 && (d.uvs[0][1] - want_v).abs() < 1e-6,
            "首格 UV 按 C 节式（u={} v={}，实际 {:?}）",
            want_u,
            want_v,
            d.uvs[0]
        );
    }
    // 纹理身份（分档键：Plain→Med／Dotted→MedDotted）。
    assert_eq!(
        sub.draws[0].texture,
        &TextureKey::Path("ReplaceableTextures\\Selection\\SelectionCircleMed".to_string())
    );
    assert_eq!(
        sub.draws[1].texture,
        &TextureKey::Path("ReplaceableTextures\\Selection\\SelectionCircleMedDotted".to_string())
    );
    // 摘要（帧结果面同字段）。
    let sum = sub.draws[1].summary();
    assert_eq!(
        (sum.layer, sum.slot, sum.vertex_count, sum.index_count),
        (7, 1, 9, 16)
    );
    assert_eq!(sum.texture, sub.draws[1].texture.clone());
    assert_eq!(sum.color_band, SplatColorBand::Constant(colors.neutral));
}

// ─────────────────────────
// SPLAT-W4：其余六站（19/3/8/17/4/21）提交数据化全补齐（E-0300 增补十 A/B/E＋增补（SPLAT-EV）
// F/G/H×E-0268 增补 A/B；契约与未闭状态＝render/frame_splat.rs、render/splat_draw.rs 模块头）
// ─────────────────────────

/// 摘要 `0x` 十六进制值段小解析器（V6b 影常量色 want 钉）。
fn parse_hex_u32(tok: &str) -> u32 {
    u32::from_str_radix(tok.trim().trim_start_matches("0x"), 16).expect("hex u32")
}

/// 全七站提交数据化（19 UberSplat→3 影回退 sub1→8 类 2→17 类 3→4 影回退 sub2 水上→
/// 7 选圈类 1→21 单槽站）：校验层号子序列与分派臂表、逐站设备态与 GL 差量门序、
/// 影常量色（V6b）与水上逐顶点色（V10）、z 抬升表（S5）、单槽站绕过 iter_gate 及裸槽跳过。
#[test]
fn splat_w4_all_seven_stations_submission() {
    let st = static_summary();
    let emu = emu_summary();
    let grid = probe_grid(None, true);

    // 1. 站层号序必须是 S2 21 站序的严格子序列；from_layer 与 dispatch_case 双向闭合。
    let s2_order: Vec<u8> = kv_int_list(&value_of(&st, "S2 帧层发射序（6f3681c0 层号序）"), "")
        .into_iter()
        .map(|v| v as u8)
        .collect();
    let mut last_pos: Option<usize> = None;
    for station in SplatStation::ALL {
        let layer = station.layer();
        assert_eq!(SplatStation::from_layer(layer), Some(station));
        let pos = s2_order
            .iter()
            .position(|&x| x == layer)
            .expect("叠层站层号必在 S2 21 站序内");
        if let Some(prev) = last_pos {
            assert!(pos > prev, "站 {:?} 层号 {layer} 序位须晚于前站", station);
        }
        last_pos = Some(pos);
    }
    assert_eq!(
        SplatStation::ALL.map(SplatStation::layer),
        [
            LAYER_UBERSPLAT_CLASS4,
            LAYER_SHADOW_FALLBACK_SUB1,
            LAYER_MARKER_CLASS2,
            LAYER_MARKER_CLASS3,
            LAYER_SHADOW_FALLBACK_SUB2_WATER,
            LAYER_SELECTION_CLASS1,
            LAYER_SINGLE_SLOT,
        ]
    );
    assert_eq!(
        SplatStation::ALL.map(SplatStation::dispatch_case),
        [0x0e, 2, 0x0a, 0x0b, 3, 9, 0x0d]
    );
    assert_eq!(SplatStation::from_layer(14), None, "水带 14 非叠层七站");

    // 2. 机械解析摘要钉：V6 12 项类号表、S5 10 项 z 表、V6b 影常量色、V10 水上 alpha。
    let v6_states: Vec<u32> = kv_int_list(&value_of(&emu, "V6 类号表 state/fmt 镜像"), "")
        .into_iter()
        .map(|v| v as u32)
        .collect();
    assert_eq!(v6_states.len(), 12);
    let z_table = bracket_f32s(&value_of(&st, "S5 imageType z 抬升表 10 项"));
    let v6b_shadow_want = parse_hex_u32(
        value_of(&emu, "V6b FUN_6f7261d0 影支 常量色×雾（真字节）")
            .split_whitespace()
            .nth(3)
            .unwrap(),
    );
    assert_eq!(v6b_shadow_want, 0xff00_0080, "V6b 影支 want 钉");

    // 3. 按建站契约建立六类槽＋水上影双形态（PerVertex bit9|bit10 与 Constant bit9-only）
    //    ＋隐藏不可视的 class 5 单槽目标＋无纹理 class 4 跳过槽。
    let mut reg = FallbackRegistry::new();
    let mut install =
        |file: &str, _t: u32| -> Option<TextureKey> { Some(TextureKey::Path(file.to_string())) };
    let mut add =
        |reg: &mut FallbackRegistry, class: u32, file: &str, color: u32, extra_flags: u32| {
            let idx = reg
                .create_slot(
                    class,
                    file,
                    [100.0, 100.0],
                    [50.0, 50.0],
                    [10.0, 10.0, 0.0],
                    &mut install,
                )
                .expect("建站成功");
            let s = reg.slot_mut(idx).unwrap();
            s.color = color;
            s.flags |= extra_flags;
            idx
        };

    let i4 = add(
        &mut reg,
        CLASS_UBERSPLAT,
        "Splats\\Uber.blp",
        0xffaa_bbcc,
        SLOT_GATE_40,
    );
    let i0 = add(
        &mut reg,
        CLASS_SHADOW,
        "ShadowFlyer.blp",
        0xff00_00ff,
        SLOT_GATE_40,
    );
    let i2 = add(
        &mut reg,
        CLASS_MARKER_2,
        "Splats\\Mark2.blp",
        0xff22_3344,
        SLOT_GATE_40,
    );
    let i3 = add(
        &mut reg,
        CLASS_MARKER_3,
        "Splats\\Mark3.blp",
        0xff33_4455,
        SLOT_GATE_40,
    );
    let i0w_pv = add(
        &mut reg,
        CLASS_SHADOW,
        "ShadowWaterPv.blp",
        0xff00_00ff,
        SLOT_GATE_40 | SLOT_SUB200 | SLOT_WATER_ALPHA,
    );
    let i0w_const = add(
        &mut reg,
        CLASS_SHADOW,
        "ShadowWaterConst.blp",
        0xff99_8877,
        SLOT_GATE_40 | SLOT_SUB200,
    );
    let i1 = add(
        &mut reg,
        CLASS_SELECTION_CIRCLE,
        "ReplaceableTextures\\Selection\\SelectionCircleMed",
        0xff44_5566,
        SLOT_GATE_40,
    );
    // 站 21 单槽目标：class 5（无专属帧层），主动清 SLOT_SHOWN 且无 SLOT_GATE_40，
    // 经 walk::refresh 后位2=0（完全不通过 iter_gate），再用 walk::force_refresh 填充。
    let i5 = add(
        &mut reg,
        CLASS_MARKER_5,
        "Splats\\Single5.blp",
        0xff55_6677,
        0,
    );
    reg.slot_mut(i5).unwrap().flags &= !SLOT_SHOWN;

    // 站 19 跳过面：合法过门 class 4 槽但纹理未装（+0x4c==0）。
    let mut bare4 = FallbackObject {
        class: CLASS_UBERSPLAT,
        flags: SLOT_ACTIVE | SLOT_SHOWN | SLOT_GATE_40,
        pos: [10.0, 10.0, 0.0],
        origin_xy: [50.0, 50.0],
        size_xy: [100.0, 100.0],
        ..FallbackObject::default()
    };
    index_body::build(&mut bare4);
    let bare4_idx = reg.clone_append(&bare4);

    let color_inputs = vertex_color::ColorInputs {
        shadow_image_color: 0xff80_8080,
        fog_at: &|_| 0,
        water_lut_at: &|_| 0x8010_2030,
    };
    let walk_inputs = walk::WalkInputs {
        view: walk::SplatView {
            x0: -2000.0,
            y0: -2000.0,
            x1: 2000.0,
            y1: 2000.0,
        },
        grid: &grid,
        water_level: None,
        color: color_inputs,
        block_visible: &|_| true,
        frustum: &|_| true,
    };
    walk::refresh(&mut reg, &walk_inputs);
    assert_eq!(
        reg.slot(i5).unwrap().flags & SLOT_VISIBLE,
        0,
        "单槽目标隐藏⇒走查器不置 bit2"
    );
    assert!(walk::force_refresh(&mut reg, i5, &grid, None, None));

    // load_flag=false：前六站靠 SLOT_GATE_40 ∧ f&4；站 21 单槽目标无 0x40 无 f&4 仍直绘。
    let frame = SplatFrame {
        registry: &reg,
        load_flag: false,
        ubersplat_gate: true,
        shadow_fallback_gate: true,
        class3_enabled: true,
        single_slot: Some(i5),
        single_slot_enabled: true,
        colors: SplatColorInputs::new(0xff80_8080),
        gpu: None,
    };
    let sub = frame.submission();

    // 跳过面：仅站 19 无纹理裸槽。
    assert_eq!(
        sub.skips,
        vec![SplatDrawSkip {
            layer: LAYER_UBERSPLAT_CLASS4,
            slot: bare4_idx,
            reason: SplatSkipReason::TextureMissing,
        }]
    );

    // 发射序：19→3→8→17→4(×2)→7→21。
    assert_eq!(
        sub.draws
            .iter()
            .map(|d| (d.layer, d.slot, d.class))
            .collect::<Vec<_>>(),
        vec![
            (LAYER_UBERSPLAT_CLASS4, i4, CLASS_UBERSPLAT),
            (LAYER_SHADOW_FALLBACK_SUB1, i0, CLASS_SHADOW),
            (LAYER_MARKER_CLASS2, i2, CLASS_MARKER_2),
            (LAYER_MARKER_CLASS3, i3, CLASS_MARKER_3),
            (LAYER_SHADOW_FALLBACK_SUB2_WATER, i0w_pv, CLASS_SHADOW),
            (LAYER_SHADOW_FALLBACK_SUB2_WATER, i0w_const, CLASS_SHADOW),
            (LAYER_SELECTION_CLASS1, i1, CLASS_SELECTION_CIRCLE),
            (LAYER_SINGLE_SLOT, i5, CLASS_MARKER_5),
        ],
        "全七站提交序＝FRAME_STATION_ORDER 叠层段×站内槽下标升序"
    );

    // 逐条验证：设备态（对齐 V6 12 项表）、混合/alpha、图元、色带与步长、z 抬升（对齐 S5 表）。
    let want_colors = [
        SplatColorBand::Constant(0xffaa_bbcc), // 19: class 4 非影直返
        SplatColorBand::Constant(v6b_shadow_want), // 3: class 0 影支 0xff00_00ff × 0xff80_8080 = V6b
        SplatColorBand::Constant(0xff22_3344),     // 8: class 2 非影直返
        SplatColorBand::Constant(0xff33_4455),     // 17: class 3 非影直返
        SplatColorBand::PerVertex,                 // 4: class 0 水上 bit9|bit10 逐顶点
        // D.1 勘误：i0w_const 自身 slot.color=0xff99_8877 × 0xff80_8080 = 0xff4c_443b（非旧 chain_edx）
        SplatColorBand::Constant(0xff4c_443b), // 4: class 0 水上 bit9-only 影常量色
        SplatColorBand::Constant(0xff44_5566), // 7: class 1 选圈直返
        SplatColorBand::Constant(0xff55_6677), // 21: class 5 单槽直返
    ];
    for (k, d) in sub.draws.iter().enumerate() {
        let bit9 = reg.slot(d.slot).unwrap().bit9() as usize;
        let want_state = v6_states[d.class as usize + 6 * bit9];
        assert_eq!(
            d.device.state, want_state,
            "draw[{k}] layer {} state",
            d.layer
        );
        assert_eq!((d.device.fmt, d.device.blend), (2, 2));
        assert_eq!((d.device.blend_src, d.device.blend_dst), (0x302, 0x303));
        assert_eq!(d.device.alpha_ref, 4);
        assert_eq!(d.device.draw_mode, 4);
        assert_eq!(d.vertex_format, VertexFormat::FALLBACK);
        assert_eq!(d.vertex_count(), 9);
        assert_eq!(d.index_count(), 16);
        assert!(!d.device.depth_write, "回退全七站一律禁深写");
        assert!(d.device.fog && d.device.cull_face && d.device.draw_buffer_back);
        assert_eq!(
            d.device.lighting,
            d.class == CLASS_UBERSPLAT,
            "仅 class 4 UberSplat 保留 Lighting ON"
        );
        assert_eq!(
            d.device.depth_lequal,
            !matches!(d.class, CLASS_MARKER_2 | CLASS_MARKER_3 | CLASS_MARKER_5),
            "class 2/3/5 DepthFunc=ALWAYS，其余 LEQUAL"
        );
        assert_eq!(d.color_band, want_colors[k], "draw[{k}] 色带");
        assert_eq!(d.stream.color_stride, want_colors[k].stride());
        assert_eq!(
            d.positions[0][2], z_table[d.class as usize],
            "draw[{k}] z＝S5 z 表[class={}]",
            d.class
        );
    }
    // 水上逐顶点影（站 4 首槽）：基色＝V6b 影支 0xff000080，A 经 V10 LUT 0x80 乘⇒0x80000080。
    assert_eq!(sub.draws[4].vertex_colors.len(), 9);
    assert_eq!(sub.draws[4].vertex_colors[0], 0x8000_0080);

    // 增补十 A 差量门验证：从 DeviceState::fresh()（base=0x7f, record=0）按全七站序依次施加。
    let mut dev_state = DeviceState::fresh();
    let diffs: Vec<Vec<GlCall>> = sub
        .draws
        .iter()
        .map(|d| dev_state.apply_record(d.device.state))
        .collect();
    assert_eq!(
        diffs,
        vec![
            vec![GlCall::DepthMask(false)],     // 0 → 0x8 (层 19 UberSplat)
            vec![GlCall::Disable(GL_LIGHTING)], // 0x8 → 0x9 (层 3 影 sub1)
            vec![GlCall::DepthFunc(GL_ALWAYS)], // 0x9 → 0xd (层 8 类 2)
            vec![],                             // 0xd → 0xd (层 17 类 3 早退)
            vec![GlCall::DepthFunc(GL_LEQUAL)], // 0xd → 0x9 (层 4 水上影 pv)
            vec![],                             // 0x9 → 0x9 (层 4 水上影 const 早退)
            vec![],                             // 0x9 → 0x9 (层 7 选圈 早退)
            vec![GlCall::DepthFunc(GL_ALWAYS)], // 0x9 → 0xd (层 21 单槽 class 5)
        ],
        "全七站差量门 GL 调用链（FUN_6f0eaa60）"
    );
}

/// SPLAT-W4 站级门控与站 21 单槽异常跳过面：
/// - `ubersplat_gate=false` 关闭层 19（连同该站裸槽一并零 draw 零 skip）；
/// - `shadow_fallback_gate=false`（`FUN_6f737620` `ctx+0x970&0x100` 门）同时关闭层 3 与层 4；
/// - `class3_enabled=false` 关闭层 17；
/// - `single_slot_enabled=false` 或 `single_slot=None` 关闭层 21；
/// - 站 21 越界/已释放/未映射类号/缺纹理/空几何分别产出对应结构化 `SplatSkipReason`。
#[test]
fn splat_w4_station_gates_and_single_slot_skips() {
    let grid = probe_grid(None, true);
    let mut reg = FallbackRegistry::new();
    let mut install =
        |file: &str, _t: u32| -> Option<TextureKey> { Some(TextureKey::Path(file.to_string())) };
    let mut mk = |reg: &mut FallbackRegistry, class: u32, extra: u32| {
        let idx = reg
            .create_slot(
                class,
                "Splats\\Gate.blp",
                [100.0, 100.0],
                [50.0, 50.0],
                [10.0, 10.0, 0.0],
                &mut install,
            )
            .unwrap();
        reg.slot_mut(idx).unwrap().flags |= SLOT_GATE_40 | extra;
        idx
    };
    let _i4 = mk(&mut reg, CLASS_UBERSPLAT, 0);
    let _i0 = mk(&mut reg, CLASS_SHADOW, 0);
    let _i0w = mk(&mut reg, CLASS_SHADOW, SLOT_SUB200);
    let _i2 = mk(&mut reg, CLASS_MARKER_2, 0);
    let _i3 = mk(&mut reg, CLASS_MARKER_3, 0);
    let _i1 = mk(&mut reg, CLASS_SELECTION_CIRCLE, 0);
    // 站 19 无纹理裸槽：验证关门时跳过记录也不产出。
    let mut bare4 = FallbackObject {
        class: CLASS_UBERSPLAT,
        flags: SLOT_ACTIVE | SLOT_SHOWN | SLOT_GATE_40,
        pos: [10.0, 10.0, 0.0],
        origin_xy: [50.0, 50.0],
        size_xy: [100.0, 100.0],
        ..FallbackObject::default()
    };
    index_body::build(&mut bare4);
    let _bare4_idx = reg.clone_append(&bare4);

    let walk_inputs = walk::WalkInputs {
        view: walk::SplatView {
            x0: -2000.0,
            y0: -2000.0,
            x1: 2000.0,
            y1: 2000.0,
        },
        grid: &grid,
        water_level: None,
        color: vertex_color::ColorInputs {
            shadow_image_color: 0xff80_8080,
            fog_at: &|_| 0,
            water_lut_at: &|_| 0,
        },
        block_visible: &|_| true,
        frustum: &|_| true,
    };
    walk::refresh(&mut reg, &walk_inputs);

    // 1. 仅关 shadow_fallback_gate（FUN_6f737620 门）：层 3/4 双双缺席，其余五站照常。
    let no_shadow = SplatFrame {
        registry: &reg,
        load_flag: false,
        ubersplat_gate: true,
        shadow_fallback_gate: false,
        class3_enabled: true,
        single_slot: None,
        single_slot_enabled: false,
        colors: SplatColorInputs::default(),
        gpu: None,
    };
    assert_eq!(
        no_shadow
            .emission()
            .into_iter()
            .map(|(s, _)| s.layer())
            .collect::<Vec<_>>(),
        vec![
            LAYER_UBERSPLAT_CLASS4,
            LAYER_MARKER_CLASS2,
            LAYER_MARKER_CLASS3,
            LAYER_SELECTION_CLASS1,
        ],
        "shadow_fallback_gate=false 同时关闭层 3 与层 4"
    );
    assert_eq!(
        no_shadow
            .submission()
            .draws
            .iter()
            .map(|d| d.layer)
            .collect::<Vec<_>>(),
        vec![
            LAYER_UBERSPLAT_CLASS4,
            LAYER_MARKER_CLASS2,
            LAYER_MARKER_CLASS3,
            LAYER_SELECTION_CLASS1,
        ]
    );

    // 2. 全可选门关闭（19/3/17/4/21 均关）：仅无门站 8 与 7 出交，bare4 零跳过。
    let minimal = SplatFrame {
        registry: &reg,
        load_flag: false,
        ubersplat_gate: false,
        shadow_fallback_gate: false,
        class3_enabled: false,
        single_slot: Some(0),
        single_slot_enabled: false,
        colors: SplatColorInputs::default(),
        gpu: None,
    };
    let sub_min = minimal.submission();
    assert_eq!(
        sub_min.draws.iter().map(|d| d.layer).collect::<Vec<_>>(),
        vec![LAYER_MARKER_CLASS2, LAYER_SELECTION_CLASS1]
    );
    assert!(sub_min.skips.is_empty(), "层 19 门关⇒裸槽不入 skips");

    // 3. 站 21 单槽异常面：越界 / removed 空槽 / 类号越表 / 缺纹理 / 空几何。
    // （clone_append 会扫描并复用 None 空槽，故 remove 须置后以保持 removed_idx 为空槽）
    let mut bad_class = FallbackObject {
        class: 7,
        flags: SLOT_ACTIVE,
        texture: Some(TextureKey::DefaultBucket),
        ..FallbackObject::default()
    };
    index_body::build(&mut bad_class);
    let bad_class_idx = reg.clone_append(&bad_class);
    let empty_geom_idx = reg.clone_append(&FallbackObject {
        class: CLASS_MARKER_2,
        flags: SLOT_ACTIVE,
        texture: Some(TextureKey::DefaultBucket),
        ..FallbackObject::default()
    });
    let removed_idx = mk(&mut reg, CLASS_MARKER_2, 0);
    reg.remove(removed_idx);

    for (slot_idx, want_reason) in [
        (999usize, SplatSkipReason::Inactive),
        (removed_idx, SplatSkipReason::Inactive),
        (bad_class_idx, SplatSkipReason::ClassStateUnmapped),
        (_bare4_idx, SplatSkipReason::TextureMissing),
        (empty_geom_idx, SplatSkipReason::GeometryEmpty),
    ] {
        let f = SplatFrame {
            registry: &reg,
            load_flag: false,
            ubersplat_gate: false,
            shadow_fallback_gate: false,
            class3_enabled: false,
            single_slot: Some(slot_idx),
            single_slot_enabled: true,
            colors: SplatColorInputs::default(),
            gpu: None,
        };
        let sub = f.submission();
        assert_eq!(
            sub.skips,
            vec![SplatDrawSkip {
                layer: LAYER_SINGLE_SLOT,
                slot: slot_idx,
                reason: want_reason,
            }],
            "站 21 槽 {slot_idx} 跳过原因"
        );
    }
}
