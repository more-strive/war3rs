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

use war3::render::terrain_cliff_device::DeviceCall;
use war3::render::terrain_cliff_fallback::{
    constant_color, fallback_calls, index_body, vertex_fill, FallbackObject, FallbackRegistry,
    CLASS_SHADOW, CLONE_FLAGS, CREATE_FLAGS, FN_CLONE_APPEND, FN_CONSTANT_COLOR, FN_CREATE_SLOT,
    FN_FALLBACK, FN_FALLBACK_DRAW, FN_INDEX_BODY, FN_MAGIC_MUL, FN_POSITION_SETTER,
    FN_TEXTURE_CLONE, FN_TEXTURE_DESTROY, FN_TEXTURE_INSTALL, FN_VERTEX_FILL, GRID_COEF, GRID_STEP,
    INDEX_BODY_STATIONS, SLOT_ACTIVE, SLOT_CONST_HEIGHT, SLOT_MARKED, SLOT_SHOWN, SLOT_STRIDE,
    SLOT_SUB200, SPECIAL_Z, SUBDIV_COEF, VERTEX_FILL_STATIONS, WATER_BITS_BASE, WATER_BITS_MASK,
    WATER_LIFT, WATER_SUB, Z_TABLE, Z_TABLE_ADDR,
};
use war3::render::terrain_cliff_glstate::{CLASS_FMT, CLASS_STATE};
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
    vertex_fill::fill(&mut slot, &grid, None);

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
    vertex_fill::fill(&mut slot, &grid, None);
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
    vertex_fill::fill(&mut slot, &grid, Some(level));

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
    vertex_fill::fill(&mut slot, &grid, None);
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
        constant_color::constant_color(0xff0000ff, 1, 0xff808080, 0xdead_beef),
        val,
        "常量色值（非影支直返 [槽+0x48]）"
    );

    // V6b：影支＝edx 链载基色 × 雾（真字节值）；非影支原色直返
    let want_shadow = kv_hex(
        &value_of(&emu, "V6b FUN_6f7261d0 影支 常量色×雾（真字节）"),
        "want ",
    );
    let got_direct = kv_hex(&value_of(&emu, "V6b FUN_6f7261d0 非影支 原色直返"), "got ");
    assert_eq!(
        constant_color::constant_color(0xff0000ff, 0, 0xff808080, 0xff0000ff),
        want_shadow,
        "影支 magic 除法（edx 链载字节事实显式入参）"
    );
    assert_eq!(
        constant_color::constant_color(0xff0000ff, 1, 0xff808080, 0xff0000ff),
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

/// SPLAT-W2 边界登记（走查器／逐顶点色体＝下一刀面；本套件只锚静态行存在）。
#[test]
fn splat_w2_boundary_registered() {
    let st = static_summary();
    pass_present(&st, "S16 FUN_6f741330");
    pass_present(&st, "S18 走查器");
    assert_eq!(CLASS_SHADOW, 0);
}
