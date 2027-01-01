//! cliff 带 w44⑧ 消费验收（W9 写码窗；E-0300 增补九 F 节 1–5 纯消费；零新 REA job）。
//!
//! 证据契约=`crates/war3/src/render/terrain_fog_mask.rs`／`terrain_cliff_shadow.rs`／
//! `terrain_cliff_draw.rs` 模块文档；预期值＝探针机械生成（不手算）：
//! - `vectors.rs`＝外部生成器 `.local/w9/gen_vectors.py` 直接调用已登记手写模型
//!   `evidence/parsers/e0300-w44g-models.py`（增补九 K8：以可执行式为准）产出：合成输入按
//!   `e0300-w44g-compare.py`／`-compare2.py` 的同种子随机序列复现（＝探针对拍节 I2 的同一批输入），
//!   摘要钉值逐行解析自 `evidence/summaries/e0300-w44g-cliffskirt-probe.txt`。
//! - 三图向量＝同摘要 I3（门=0 调用 2405／3182／2192 次零事件）。
//!
//! 验收面：
//! 1. FogOfWar 四表 LUT 20 行 sha256（I1）与色源打包（摘要 D 节元组→I1 dword）；
//! 2. 脏块遍历 84 矩形、纹理脏矩形并集 16 步、迷雾填充 12 例、GL 上传参数 2048 例、迷雾贴图创建 4 组、
//!    纯色纹理 6 色、行变换 2 例；
//! 3. 块级槽 UV·索引·节点 UV 40 块（格 640、特殊格 200）、块级 quad 源 15 轮；
//! 4. 回退门 32768 例、脏位分派 184 例、投影 pass 编排 8 组、cliff 纹理面事件骨架 20 例；
//! 5. 裙边空操作：三图调用数＝I3，零设备事件；bit0 支全序清位与 `replace-upload=off`；
//! 6. 类型纹理旗标位命名、缺省纯色桶色、逐块灯色取点、mode→GL 枚举表、格式 (0,2)／(0,3)；
//! 7. 注册表处置（四项销案、`ShadowProjection` 改述）。
//!
//! 边界声明：以上为掩码贴图**数据面**与设备**调用边界**的等价验证；投影 pass／回退绘制的设备状态
//! 已按 E-0300 增补十 A/B 落站（`terrain_cliff_glstate`／`terrain_cliff_fallback`，验收见
//! `render_terrain_cliff_stategl`）。本套件仍只到调用序，不宣称帧内像素（归 J6 他机）。

mod common;
#[path = "render_terrain_cliff_shadow/vectors.rs"]
mod vectors;

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use common::sha256;
use war3::assetflow::AssetFlow;
use war3::mapload::{parse_w3e_terrain, MapArchive};
use war3::render::terrain_cliff_band::{
    build_cliff_band, geom_text, CliffBand, CliffBandCtx, CliffBlock, CliffEntry, GeomStage,
};
use war3::render::terrain_cliff_device::{
    boundary_events, default_bucket_color, event_text, light_point, mode_to_gl,
    solid_texture_flags, solid_texture_gl_pixels, texture_flag_bits, BoundaryEvent, DeviceCall,
    VertexStream, BUCKET_ALPHA_TABLE, BUCKET_COLOR_TABLE, CTX_150_TERMESH, CTX_95C_WIRE_CLASS,
    FORMAT_STATIC, LAYOUT_INTERLEAVED_COLOR, LAYOUT_POS_NRM_UV0, LIGHT_CELL_KIND, MODE_GL_TABLE,
    SKIRT_GATE_VA, SKIRT_GATE_VALUE, VT_SLOT_BIND_BLOCK, VT_SLOT_BIND_DEVICE_BUFFER, VT_SLOT_DRAW,
    VT_SLOT_EMIT, VT_SLOT_END_BATCH, VT_SLOT_FORMAT_A, VT_SLOT_FORMAT_B, VT_SLOT_RECORD,
    VT_SLOT_SUBMIT_END,
};
use war3::render::terrain_cliff_draw::{
    cliff_entry_calls, cliff_face_plan, cliff_pass_calls, plan_counts, plan_text,
    shadow_pass_calls, shadow_projection_plan, DrawPass,
};
use war3::render::terrain_cliff_model::{CliffGeoset, DrawGroup, TextureKey, TextureSlot};
use war3::render::terrain_cliff_shadow::{
    block_quad_positions, block_rect, block_slot_uv, conv_gate, dispatch_bit0, dispatch_table,
    fallback_gate, node_uv, shadow_pass_plan, visible_gate, Bit0Inputs, Bit0Outcome, ReplaceUpload,
    AUDIT_REPLACE_UPLOAD, CTX_FLAGS_CTOR, FLAG_FALLBACK, FLAG_INVISIBLE, FLAG_PROJECTION_PASS,
    FN_AFTER_QUAD, FN_BLOCK_QUAD, FN_CELL_ASSEMBLY, FN_NORMAL_RECT, FN_NORMAL_REFRESH,
    FN_OVERLAY_MESH, FN_REPLACE_BLOCK, FN_REPLACE_UPLOAD, FN_SLOT_UV, MASK_BLOCK_UNITS,
    MASK_OFFSET, MASK_SCALE, THUNK_CELL_ASSEMBLY, THUNK_OVERLAY_MESH, THUNK_SLOT_UV,
};
use war3::render::terrain_cliff_types::{CliffTypesTable, CLIFF_TYPES_SLK_PATH};
use war3::render::terrain_fog_lut::{
    fog_lut_bytes, fog_table, FogDepth, FogLutSet, FogOfWarColors, FogTable, FOG_SCALE_16BPP,
    FOG_SCALE_32BPP, TABLE0_START_COLOR, TABLE2_START_COLOR,
};
use war3::render::terrain_fog_mask::{
    dirty_blocks_for_rect, fill_mask, row_convert_argb4, row_convert_rgba8, tex_dirty_union,
    tex_upload_params, FillResult, MaskSet, FN_TEXTURE_CALLBACK, GL_CLAMP, GL_CLAMP_TO_EDGE,
    GL_LINEAR, GL_NEAREST, GL_RGBA, GL_UNSIGNED_BYTE, IFMT_TABLE, MAG_TABLE, MASK_SIZE, MIN_TABLE,
};
use war3::render::terrain_geoset::{block_grid, GeosetUnsupported, GEOSET_UNSUPPORTED};
use war3::render::terrain_model_load::load_terrain_models;
use war3::render::terrain_normal::{full_z_pass, loadtail_normal_pass, CornerRecordLoad};
use war3::render::terrain_water_geom::MISCDATA_PATH;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const DOTA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/DotA v6.83d.w3x"
);
const CASCADE: [&str; 4] = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"];
const LAYER_CAP: u8 = 15;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Vec<u8> {
    assert!(s.len().is_multiple_of(2));
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).expect("十六进制"))
        .collect()
}

fn u32le(v: &[u32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn skip_env(reason: &str) {
    eprintln!("SKIP_ENV: {reason}（本测试空转绿）");
}

// ── 1. FogOfWar 色源与四表 LUT（I1 的 20 行） ──

#[test]
fn fog_lut_20_rows_match_probe_i1() {
    let c = FogOfWarColors::MISCDATA_LOCAL;
    let fields = [
        ("FoggedTerrain", c.fogged_terrain),
        ("BoundaryTerrain", c.boundary_terrain),
        ("FoggedBoundaryTerrain", c.fogged_boundary_terrain),
        ("FoggedObject", c.fogged_object),
        ("BoundaryObject", c.boundary_object),
        ("FoggedBoundaryObject", c.fogged_boundary_object),
        ("DarkMaskedTerrain", c.dark_masked_terrain),
        ("DarkMaskedObject", c.dark_masked_object),
        ("BlackMaskedTerrain", c.black_masked_terrain),
        ("BlackMaskedObject", c.black_masked_object),
    ];
    assert_eq!(fields, vectors::LUT_COLORS);
    // FUN_6f701d50：逐值取低字节，第 1 值落字节 3 ⇒ 0xAARRGGBB、INI 元组序 (A,R,G,B)。
    for (k, tuple) in vectors::LUT_TUPLES {
        let dword = fields.iter().find(|(n, _)| *n == k).unwrap().1;
        assert_eq!(
            FogOfWarColors::pack([
                u32::from(tuple[0]),
                u32::from(tuple[1]),
                u32::from(tuple[2]),
                u32::from(tuple[3])
            ]),
            dword,
            "{k}"
        );
    }
    for row in &vectors::LUT_ROWS {
        let start0 = if row.start_zero {
            0
        } else {
            TABLE2_START_COLOR
        };
        assert_eq!(TABLE0_START_COLOR, 0, "表 0 起点色 BSS 盘面 0");
        assert_eq!(
            fog_table(
                &c,
                FogTable::from_index(row.table).expect("表号"),
                row.dark,
                start0
            ),
            [row.a, row.b, row.c],
            "表 {} 的三元组",
            row.table
        );
        let depth = if row.bpp16 {
            FogDepth::Argb4
        } else {
            FogDepth::Rgba8
        };
        let bytes = fog_lut_bytes(depth, row.a, row.b, row.c);
        assert_eq!(bytes.len(), if row.bpp16 { 512 } else { 1024 });
        assert_eq!(
            hex(&sha256(&bytes)),
            row.sha,
            "表 {} {}bpp",
            row.table,
            if row.bpp16 { 16 } else { 32 }
        );
    }
    // 四表集合与内联 512 项（表 0∥表 1＝填充体所读）。
    let luts = FogLutSet::build(&c, TABLE0_START_COLOR);
    let inline = luts.inline_rgba();
    assert_eq!(inline.len(), 512);
    assert_eq!(&inline[..256], luts.rgba(0));
    assert_eq!(&inline[256..], luts.rgba(1));
    assert_eq!(luts.inline_argb4().len(), 512);
    // E-0300 增补十五 §D.3 核修：原版 0x6fa4d4d8 = 0x3e19999a (0.15f)，见
    // evidence/summaries/e0300-w44g-cliffskirt-probe.txt L1354/L9263/L9346
    // （W9 初落码与本处断言曾手误漏 1 位十六进制写为 0x3e19_99a）。
    assert_eq!(
        (FOG_SCALE_16BPP.to_bits(), FOG_SCALE_32BPP.to_bits()),
        (0x3e19_999a, 0x3fa0_0000)
    );
    assert_eq!(
        (FogDepth::Argb4.row_bytes(), FogDepth::Rgba8.row_bytes()),
        (0x20, 0x40)
    );
    assert_eq!(
        (
            FogDepth::Argb4.texture_flags(),
            FogDepth::Rgba8.texture_flags()
        ),
        (0x21, 0x01)
    );
    assert_eq!(MASK_SIZE, 16);
}

#[test]
fn fog_lut_reads_effective_miscdata() {
    if !CASCADE.iter().all(|n| Path::new(CORPUS).join(n).is_file()) {
        skip_env("缺安装档");
        return;
    }
    let mut assets = asset_flow().expect("安装档生效链");
    let bytes = assets.read_asset(MISCDATA_PATH).expect("生效 UI MiscData");
    assert_eq!(bytes.len(), 9954);
    assert_eq!(
        hex(&sha256(&bytes)),
        "d097d3cbb4a03719a97591900b45ab42fdb847385819c3d5e7dd7b47d7d9b516"
    );
    assert_eq!(
        FogOfWarColors::from_miscdata(&bytes),
        FogOfWarColors::MISCDATA_LOCAL
    );
}

#[test]
fn fog_lut_reads_indexed_channels_and_preserves_zero_defaults() {
    let colors = FogOfWarColors::from_miscdata(
        b"[fOgOfWaR]\r\nFoggedTerrain=-1,0x110,0179,'ABCDE',99\r\n\
          BoundaryObject=256,+17,\r\nFoggedObject=2147483648,-2147483649,0,'AB'\r\n\
          FoggedBoundaryObject=0,0,'AB,9\r\n",
    );
    assert_eq!(colors.fogged_terrain, 0xff10_0f44);
    assert_eq!(colors.boundary_object, 0x0011_0000);
    assert_eq!(colors.fogged_object, 0xff00_0042);
    assert_eq!(colors.fogged_boundary_object, 0x0000_4209);
    assert_eq!(colors.dark_masked_terrain, 0);
    assert_eq!(
        FogOfWarColors::from_miscdata(b"[Water]\nFoggedTerrain=1,2,3,4"),
        FogOfWarColors::from_miscdata(b"")
    );
}

// ── 2. 标脏／填充／GL 上传参数 ──

#[test]
fn dirty_blocks_84_rects_match_model() {
    for case in &vectors::DIRTY_CASES {
        let got = dirty_blocks_for_rect(case.rect, case.bw << 2);
        assert_eq!(got.len(), case.count, "矩形 {:?}×{}", case.rect, case.bw);
        assert_eq!(
            hex(&sha256(&u32le(
                got.iter().map(|&v| v as u32).collect::<Vec<_>>().as_slice()
            ))),
            case.sha,
            "矩形 {:?}×{}",
            case.rect,
            case.bw
        );
        if !case.expect.is_empty() {
            assert_eq!(got, case.expect, "矩形 {:?}", case.rect);
        }
    }
}

#[test]
fn tex_dirty_union_16_steps_match_model() {
    // 初态 (需渲旗, x0, y0, x1, y1)=(0,0,0,0,0)，幅面 16×16；矩形空（a≥c ∨ b≥d）⇒ 整幅。
    let mut state = [0i32; 5];
    for (step, want) in vectors::TEX_DIRTY_STEPS
        .iter()
        .zip(vectors::TEX_DIRTY_AFTER)
    {
        let empty = step[0] >= step[2] || step[1] >= step[3];
        let next = tex_dirty_union(state, if empty { None } else { Some(*step) }, (16, 16));
        assert_eq!(next, want, "步 {:?}", step);
        state = next;
    }
    // FUN_6f7424c0：记录标脏恒整幅 (0,0,16,16)＋需渲旗。
    let mut set = MaskSet::new();
    set.rebuild(&[(0, 0), (1, 0), (2, 0)], 0);
    assert_eq!(set.len(), 3);
    for rec in &set.records {
        assert!(!rec.texture.needs_render);
        assert_eq!(rec.texture.dirty, None);
    }
    set.mark_block(1);
    assert!(set.records[1].texture.needs_render);
    assert_eq!(set.records[1].texture.dirty, Some([0, 0, 16, 16]));
    assert!(!set.records[0].texture.needs_render);
    set.mark_all();
    assert!(set.records.iter().all(|r| r.texture.needs_render));
    let hit = set.mark_rect([16, 32, 48, 64], 193);
    assert_eq!(hit, dirty_blocks_for_rect([16, 32, 48, 64], 193));
}

#[test]
fn fog_fill_12_cases_match_model() {
    for case in &vectors::FILL_CASES {
        let depth = if case.setting != 0 {
            FogDepth::Argb4
        } else {
            FogDepth::Rgba8
        };
        let lut32: Vec<u32> = unhex(case.lut32)
            .chunks_exact(4)
            .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
            .collect();
        let lut16: Vec<u16> = unhex(case.lut16)
            .chunks_exact(2)
            .map(|b| u16::from_le_bytes(b.try_into().unwrap()))
            .collect();
        let (grid, window) = (unhex(case.grid), unhex(case.dirty));
        let w: (i32, i32, i32, i32) = (
            case.window.0 as i32,
            case.window.1 as i32,
            case.window.2 as i32,
            case.window.3 as i32,
        );
        let got = fill_mask(
            depth,
            &lut32,
            &lut16,
            &grid,
            &window,
            case.w,
            w,
            case.block,
            case.boundary != 0,
            false,
        )
        .expect("域内");
        assert_eq!(got.row_bytes, case.row_bytes, "行字节");
        let want = unhex(case.pixels);
        assert_eq!(
            got.pixels.as_deref(),
            Some(want.as_slice()),
            "例 setting={} boundary={}",
            case.setting,
            case.boundary
        );
        // 构建旗 ctx+0x298≠0：填充体早退——只报行字节，暂存区不动。
        let early = fill_mask(
            depth,
            &lut32,
            &lut16,
            &grid,
            &window,
            case.w,
            w,
            case.block,
            case.boundary != 0,
            true,
        )
        .expect("域内");
        assert_eq!(early.row_bytes, case.row_bytes);
        assert!(early.pixels.is_none());
    }
    // 创建期上传空白像素：暂存区首次为零（32bpp 1024B／16bpp 512B）。
    assert_eq!(FillResult::blank_pixels(FogDepth::Rgba8).len(), 1024);
    assert_eq!(FillResult::blank_pixels(FogDepth::Argb4).len(), 512);
}

#[test]
fn tex_upload_params_2048_cases_match_model() {
    let mut stream = Vec::new();
    for lod in [0, 2] {
        for ext in [false, true] {
            for cap in [false, true] {
                for fl in 0..0x40u32 {
                    for (w, h) in [(64u32, 32u32), (16, 16), (1, 1), (5, 3)] {
                        let sel = if fl & 0x20 != 0 { 1 } else { 0 };
                        let ww = if sel != 0 { 64 } else { w };
                        let p = tex_upload_params(fl, ww, h, sel, ext, cap, lod).expect("上传参数");
                        stream.extend_from_slice(&u32le(&[
                            p.mag,
                            p.min,
                            p.wrap_s,
                            p.wrap_t,
                            p.levels.len() as u32,
                        ]));
                        for (lv, rl) in p.levels.iter().zip(&p.row_length) {
                            stream.extend_from_slice(&u32le(&[
                                lv.level,
                                lv.internal,
                                lv.width,
                                lv.height,
                                *rl,
                            ]));
                        }
                    }
                }
            }
        }
    }
    assert_eq!(hex(&sha256(&stream)), vectors::TEX_PARAMS_SHA);
    for s in &vectors::GL_SAMPLES {
        let p =
            tex_upload_params(s.flags, s.w, s.h, s.sel, s.ext, s.cap16, s.lod).expect("上传参数");
        let mut flat = vec![p.mag, p.min, p.wrap_s, p.wrap_t, p.levels.len() as u32];
        for lv in &p.levels {
            flat.extend_from_slice(&[lv.level, lv.internal, lv.width, lv.height]);
        }
        assert_eq!(flat, s.params, "旗标 0x{:02x}", s.flags);
    }
    for (setting, ext, tips, img, flags) in vectors::MASK_CREATE {
        let mut set = MaskSet::new();
        set.rebuild(&[(1, 1), (2, 1), (3, 1)], u32::from(setting));
        assert_eq!(set.len(), 3);
        assert_eq!(
            set.records
                .iter()
                .map(|r| (r.col, r.row))
                .collect::<Vec<_>>(),
            [(1, 1), (2, 1), (3, 1)]
        );
        for rec in &set.records {
            let t = &rec.texture;
            assert_eq!((t.width, t.height), (16, 16));
            assert_eq!(t.format, u32::from(setting != 0));
            assert_eq!(t.flags, flags, "旗标 1|(设置&1)<<5");
            assert_eq!(t.callback, FN_TEXTURE_CALLBACK);
            assert!(!t.needs_render, "创建期上传后需渲旗清 0");
            assert!(t.created_blank);
            // 能力位门开（探针设备缺省 cap16=1）：32bpp 内部格式＝GL_RGBA、16bpp＝IFMT[1]=RGBA4。
            let p = tex_upload_params(t.flags, t.width, t.height, t.format, ext != 0, true, 0)
                .expect("上传参数");
            assert_eq!([p.mag, p.min, p.wrap_s, p.wrap_t], tips);
            assert_eq!(p.levels.len(), 1, "单层");
            let lv = &p.levels[0];
            assert_eq!((lv.internal, lv.width, lv.height), (img.0, img.1, img.2));
            assert_eq!(
                (GL_RGBA, GL_UNSIGNED_BYTE, GL_LINEAR, GL_NEAREST),
                (0x1908, 0x1401, 0x2601, 0x2600)
            );
            assert_eq!(
                (MAG_TABLE, MIN_TABLE),
                (
                    [0x2600, 0x2601, 0x2601, 0x2601],
                    [0x2600, 0x2601, 0x2701, 0x2703]
                )
            );
            assert_eq!(IFMT_TABLE, [0x8058, 0x8056, 0x8057, 0x8050]);
            assert_eq!((GL_CLAMP, GL_CLAMP_TO_EDGE), (0x2900, 0x812f));
        }
    }
    for (color, pixel) in vectors::SOLID_PIXELS {
        assert_eq!(
            hex(&solid_texture_gl_pixels(
                u32::from_str_radix(color, 16).unwrap()
            )),
            pixel
        );
    }
    let (a_in, a_out, _) = vectors::ROWCONV[0];
    let (b_in, b_out, _) = vectors::ROWCONV[1];
    assert_eq!(hex(&row_convert_rgba8(&unhex(a_in), 1, 1, 1)), a_out);
    // 登记读数取两像素输出的前 4 字节（8421→40201080）；全 8 字节＝模型全输出 4020108040201080。
    let b16 = row_convert_argb4(&unhex(b_in), 2, 1);
    assert_eq!(hex(&b16[..4]), b_out);
    assert_eq!(hex(&b16), "4020108040201080");
}

// ── 3. 块级 quad 源与块级槽 UV／索引／节点 UV ──

#[test]
fn block_slot_uv_and_node_uv_40_blocks_match_model() {
    let mut cells = 0usize;
    let mut special_cells = 0usize;
    for case in &vectors::UV_CASES {
        let rect = block_rect(case.w, case.h, case.col, case.row);
        let special: HashSet<(u32, u32)> = case.special.iter().copied().collect();
        let got = block_slot_uv(rect, &|c, r| special.contains(&(c, r)));
        let uv_bits: Vec<u32> = got
            .uvs
            .iter()
            .flat_map(|p| p.iter().map(|f| f.to_bits()))
            .collect();
        assert_eq!(
            uv_bits, case.uvs,
            "块 ({},{}) {}×{}",
            case.col, case.row, case.w, case.h
        );
        assert_eq!(
            got.indices, case.idx,
            "块 ({},{}) 非特殊格索引",
            case.col, case.row
        );
        assert_eq!(got.indices.len() / 6 + special.len(), 16, "特殊格不入索引");
        cells += 16;
        special_cells += special.len();
        let origin = [
            f32::from_bits(case.origin[0]),
            f32::from_bits(case.origin[1]),
        ];
        for (nd, want) in case.nodes.iter().zip(case.node_uvs) {
            let got: Vec<u32> = nd
                .chunks_exact(3)
                .flat_map(|p| {
                    node_uv(
                        [
                            f32::from_bits(p[0]),
                            f32::from_bits(p[1]),
                            f32::from_bits(p[2]),
                        ],
                        origin,
                    )
                    .iter()
                    .map(|f| f.to_bits())
                    .collect::<Vec<_>>()
                })
                .collect();
            assert_eq!(got, *want, "块 ({},{}) 节点 UV", case.col, case.row);
        }
    }
    assert_eq!(
        (cells, special_cells),
        (640, 200),
        "I2「格 640、特殊格 200」"
    );
    assert_eq!(
        (
            MASK_SCALE.to_bits(),
            MASK_OFFSET.to_bits(),
            MASK_BLOCK_UNITS.to_bits()
        ),
        (0x3f70_0000, 0x3d20_0000, 0x4400_0000)
    );
    // FUN_6f725030：块格域钳 ctx+0xb4/0xb8（格数）。
    assert_eq!(block_rect(193 - 1, 97 - 1, 47, 0), (188, 192, 0, 4));
    assert_eq!(block_rect(12, 9, 1, 0), (4, 8, 0, 4));
    assert_eq!(block_rect(5, 6, 0, 0), (0, 4, 0, 4));
}

#[test]
fn block_quad_15_rounds_match_model() {
    for case in &vectors::QUAD_CASES {
        let raw = unhex(case.recs);
        assert_eq!(raw.len(), case.nrec * 24);
        let records: Vec<CornerRecordLoad> = raw
            .chunks_exact(24)
            .map(|b| CornerRecordLoad {
                rec0: u32::from_le_bytes(b[0..4].try_into().unwrap()),
                rec1: u32::from_le_bytes(b[4..8].try_into().unwrap()),
                byte8: b[8],
                byte9: b[9],
                byte10: b[10],
                flags12: 0,
            })
            .collect();
        let normals: Vec<[f32; 3]> = raw
            .chunks_exact(24)
            .map(|b| {
                [
                    f32::from_bits(u32::from_le_bytes(b[12..16].try_into().unwrap())),
                    f32::from_bits(u32::from_le_bytes(b[16..20].try_into().unwrap())),
                    f32::from_bits(u32::from_le_bytes(b[20..24].try_into().unwrap())),
                ]
            })
            .collect();
        assert_eq!(records.len(), (case.w as usize + 1) * (case.h as usize + 1));
        let z_full = full_z_pass(&records, case.w as usize + 1, LAYER_CAP);
        let (pos, nrm) = block_quad_positions(
            &records,
            &z_full,
            &normals,
            case.w as usize + 1,
            block_rect(case.w, case.h, case.col, case.row),
        );
        assert_eq!(
            pos.len(),
            64,
            "{}×{} 块 ({},{})",
            case.w,
            case.h,
            case.col,
            case.row
        );
        let pb: Vec<u32> = pos
            .iter()
            .flat_map(|v| v.iter().map(|f| f.to_bits()))
            .collect();
        let nb: Vec<u32> = nrm
            .iter()
            .flat_map(|v| v.iter().map(|f| f.to_bits()))
            .collect();
        let wb: Vec<u32> = unhex(case.pos)
            .chunks_exact(4)
            .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
            .collect();
        let wnb: Vec<u32> = unhex(case.nrm)
            .chunks_exact(4)
            .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
            .collect();
        assert_eq!(
            pb, wb,
            "位置位型 {}×{} 块 ({},{})",
            case.w, case.h, case.col, case.row
        );
        assert_eq!(
            nb, wnb,
            "法线位型 {}×{} 块 ({},{})",
            case.w, case.h, case.col, case.row
        );
    }
}

// ── 4. 回退门／脏位分派／投影 pass 编排／cliff 纹理面事件骨架 ──

#[test]
fn fallback_gate_32768_cases_match_model() {
    let mut stream = Vec::with_capacity(32768);
    for lf in [false, true] {
        for sub in 0..4u32 {
            for objc in 0..2u32 {
                for f in 0..0x800u32 {
                    stream.push(u8::from(fallback_gate(f, sub, objc == 0, lf)));
                }
            }
        }
    }
    assert_eq!(stream.len(), 32768);
    assert_eq!(hex(&sha256(&stream)), vectors::FALLBACK_SHA);
    for (f, sub, class_match, lf, want) in vectors::FALLBACK_SAMPLES {
        assert_eq!(
            fallback_gate(f, sub, class_match, lf),
            want,
            "旗 0x{f:03x} 子模式 {sub}"
        );
    }
}

#[test]
fn dispatch_table_184_cases_match_model() {
    let mut stream = Vec::new();
    for dirty in vectors::DISPATCH_DIRTY {
        for f4e in 0..4u8 {
            for lf in [false, true] {
                let (calls, after) = dispatch_table(dirty, f4e & 2 != 0, lf);
                stream.extend_from_slice(&u32le(&calls));
                stream.extend_from_slice(&after.to_le_bytes());
            }
        }
    }
    assert_eq!(hex(&sha256(&stream)), vectors::DISPATCH_SHA);
    for case in &vectors::DISPATCH_BIT0 {
        let (calls, after) = dispatch_table(case.dirty, case.gate_bit1, case.load);
        assert_eq!(calls, case.calls, "脏位 0x{:04x}", case.dirty);
        assert_eq!(after, case.after, "脏位 0x{:04x}", case.dirty);
    }
    // bit0 支序＝741770→73f750→718400→7160f0→7178d0（后三经尾跳 thunk），随后清 bit0。
    let (calls, after) = dispatch_table(0x0001, true, false);
    assert_eq!(
        calls,
        [
            FN_NORMAL_REFRESH,
            FN_REPLACE_BLOCK,
            FN_SLOT_UV,
            FN_CELL_ASSEMBLY,
            FN_OVERLAY_MESH
        ]
    );
    assert_eq!(after, 0);
    assert_eq!(
        (THUNK_SLOT_UV, THUNK_CELL_ASSEMBLY, THUNK_OVERLAY_MESH),
        (0x6f74_24b0, 0x6f74_0df0, 0x6f74_1b90)
    );
    assert_eq!(AUDIT_REPLACE_UPLOAD, "off");
}

/// 投影 pass 编排 8 组（`e0300-w44g-compare2.py::sec_fog_pass`：旗 0x80/0x100/0x8000×投影旗×回退旗×
/// 回退模式；事件骨架 kinds、发射顶点数、elements (mode,count) 逐项＝登记判读）。
#[test]
fn shadow_pass_orchestration_8_groups() {
    let band = shadow_band_fixture();
    let want_kinds: [&str; 22] = [
        "fmt_a",
        "fmt_b",
        "bind_block",
        "aux",
        "emit",
        "elements",
        "draw",
        "submit_end",
        "end_batch",
        "emit",
        "elements",
        "draw",
        "submit_end",
        "elements",
        "draw",
        "submit_end",
        "end_batch",
        "emit",
        "elements",
        "draw",
        "submit_end",
        "end_batch",
    ];
    // (旗, 投影旗 a, 回退旗 b, 回退模式 c, 期望回退调用, pass 是否执行)
    for (flags, a, b, c, want_fb, want_pass) in [
        (0x7d91u16, 1u32, 1u32, 0u32, Some((0, 0)), true),
        (0x7d91, 1, 1, 2, Some((0, 2)), true),
        (0x7d91, 0, 1, 0, Some((0, 0)), false),
        (0x7d91, 1, 0, 0, None, true),
        (0x7c91, 1, 1, 0, None, true),
        (0xfd91, 1, 1, 0, Some((0, 0)), true),
        (0x7d91 & !0x80, 1, 1, 0, None, false),
        (0xfd91 & !0x80, 1, 1, 0, None, false),
    ] {
        let plan = shadow_pass_plan(flags, a != 0, b != 0, c, &[Some(0)], &[6]);
        assert_eq!(plan.fallback, want_fb, "旗 0x{flags:04x}");
        assert_eq!(plan.blocks.len() > 0, want_pass, "旗 0x{flags:04x}");
        if !want_pass {
            continue;
        }
        let calls = shadow_pass_calls(&band, &plan, &[4]);
        let events = boundary_events(&calls);
        let kinds: Vec<&str> = events.iter().map(event_kind).collect();
        assert_eq!(kinds, want_kinds, "旗 0x{flags:04x}");
        let emits: Vec<u32> = events
            .iter()
            .filter_map(|e| match e {
                BoundaryEvent::Emit(n) => Some(*n),
                _ => None,
            })
            .collect();
        assert_eq!(emits, [4, 3, 2]);
        let elements: Vec<(u32, u32)> = events
            .iter()
            .filter_map(|e| match e {
                BoundaryEvent::Elements(m, n) => Some((*m, *n)),
                _ => None,
            })
            .collect();
        assert_eq!(elements, [(3, 6), (3, 3), (4, 3), (3, 3)]);
        let streams: Vec<VertexStream> = calls
            .iter()
            .filter_map(|c| match c {
                DeviceCall::EmitVertexStream(s) => Some(*s),
                _ => None,
            })
            .collect();
        assert_eq!(streams.len(), 3);
        for s in &streams {
            assert_eq!(
                (
                    s.pos_stride,
                    s.nrm_stride,
                    s.color_stride,
                    s.skin_stride,
                    s.uv0_stride,
                    s.uv1_stride
                ),
                (12, 12, 0, 0, 8, 0)
            );
        }
        assert_eq!(streams[0].count, 4, "块级 quad 段在节点段之前");
        let binds: Vec<(u32, u32, u32)> = calls
            .iter()
            .filter_map(|c| match c {
                DeviceCall::BindShadowTexture {
                    block,
                    state,
                    blend,
                } => Some((*block as u32, *state, *blend)),
                _ => None,
            })
            .collect();
        assert_eq!(
            binds,
            [(0, 0, 2)],
            "绑定 [[块+0x78]+8] 于级 0、fmt 2——每块一次"
        );
        let fmts: Vec<(u32, u32)> = calls
            .iter()
            .filter_map(|c| match c {
                DeviceCall::SetVertexFormat(f) => Some((f.skin, f.layout)),
                _ => None,
            })
            .collect();
        assert_eq!(
            fmts,
            [(FORMAT_STATIC, LAYOUT_POS_NRM_UV0)],
            "格式 (0,2) 每块一次"
        );
    }
    // 块[0]==−1（无块级槽）⇒ FUN_6f737500 即返：零调用。
    let plan = shadow_pass_plan(0x7d91, true, false, 0, &[None], &[0]);
    assert!(plan.blocks[0].early_return);
    assert!(boundary_events(&shadow_pass_calls(&band, &plan, &[0])).is_empty());
    // 块+0x80==0 ⇒ 无块级 quad 段（直接节点段）。
    let plan = shadow_pass_plan(0x7d91, true, false, 0, &[Some(0)], &[0]);
    assert!(!plan.blocks[0].quad_segment);
    let kinds: Vec<&str> = boundary_events(&shadow_pass_calls(&band, &plan, &[4]))
        .iter()
        .map(event_kind)
        .collect();
    assert_eq!(
        &kinds[..6],
        ["fmt_a", "fmt_b", "bind_block", "aux", "emit", "elements"]
    );
    assert_eq!(CTX_FLAGS_CTOR, 0x7d91);
    assert!(visible_gate(0x7d91) && visible_gate(0xfd91) && !visible_gate(0x7d90));
    assert!(!conv_gate(0x7d91) && conv_gate(0x7d51) && !conv_gate(0xfd51));
    assert_eq!(
        (FLAG_PROJECTION_PASS, FLAG_FALLBACK, FLAG_INVISIBLE),
        (0x80, 0x100, 0x8000)
    );
}

fn event_kind(e: &BoundaryEvent) -> &'static str {
    match e {
        BoundaryEvent::FormatA(_) => "fmt_a",
        BoundaryEvent::FormatB(_) => "fmt_b",
        BoundaryEvent::BindBlock => "bind_block",
        BoundaryEvent::AuxReset => "aux",
        BoundaryEvent::Emit(_) => "emit",
        BoundaryEvent::Elements(_, _) => "elements",
        BoundaryEvent::Draw => "draw",
        BoundaryEvent::SubmitEnd => "submit_end",
        BoundaryEvent::EndBatch => "end_batch",
        BoundaryEvent::BindBuffer(_) => "bind_buffer",
        BoundaryEvent::SelectLightCell { .. } => "light",
    }
}

/// 单块带夹具（`sec_fog_pass` 同形：quad 4 顶点／6 索引；节点 1＝3 顶点 2 组 (3,3),(4,3)；
/// 节点 2＝2 顶点 1 组 (3,3)）。
fn shadow_band_fixture() -> CliffBand {
    fn node(nv: usize, groups: &[(u32, u32)]) -> CliffGeoset {
        CliffGeoset {
            material_index: 0,
            positions: vec![[0.0; 3]; nv],
            working: vec![[0.0; 3]; nv],
            normals: vec![[0.0, 0.0, 1.0]; nv],
            groups: groups
                .iter()
                .map(|&(mode, count)| DrawGroup {
                    mode,
                    count,
                    indices: vec![0; count as usize],
                })
                .collect(),
            textures: vec![TextureSlot {
                path: String::new(),
                key: TextureKey::DefaultBucket,
                replaceable_id: 0xb,
                uv_set: 0,
                uvs: vec![[0.0; 2]; nv],
            }],
        }
    }
    let e0 = CliffEntry::new_hl(0, 0, 0, 0, "A.mdl", vec![node(3, &[(3, 3), (4, 3)])]);
    let e1 = CliffEntry::new_letter(0, 1, 0, "B.mdl", vec![node(2, &[(3, 3)])]);
    CliffBand {
        blocks: vec![CliffBlock {
            col: 0,
            row: 0,
            bounds: (0, 4, 0, 4),
            entries: vec![e0, e1],
            dirty: 0,
            gate: 2,
        }],
        ..CliffBand::default()
    }
}

/// cliff 纹理面事件骨架（`sec_cliff_face` 的 ctx+0x150=0∧conv=0 例＝未上传支）。
#[test]
fn cliff_face_event_skeleton_20_cases_match_model() {
    for case in &vectors::FACE_CASES {
        let nodes: Vec<CliffGeoset> = case
            .nodes
            .iter()
            .map(|n| CliffGeoset {
                material_index: 0,
                positions: vec![[0.0; 3]; n.nv as usize],
                working: vec![[0.0; 3]; n.nv as usize],
                normals: vec![[0.0, 0.0, 1.0]; n.nv as usize],
                groups: n
                    .groups
                    .iter()
                    .map(|&(mode, count)| DrawGroup {
                        mode,
                        count,
                        indices: vec![0; count as usize],
                    })
                    .collect(),
                textures: (0..n.slots)
                    .map(|_| TextureSlot {
                        path: String::new(),
                        key: TextureKey::DefaultBucket,
                        replaceable_id: 0xb,
                        uv_set: 0,
                        // UV 指针为 0 ⇔ 槽 UV 数组空（FUN_6f0e35b0 置空规则：步长一并清 0）。
                        uvs: if n.has_uv {
                            vec![[0.0; 2]; n.nv as usize]
                        } else {
                            Vec::new()
                        },
                    })
                    .collect(),
            })
            .collect();
        let text = event_text(&boundary_events(&cliff_entry_calls(&nodes)));
        assert_eq!(text, case.events, "节点 {:?}", case.nodes);
        // 发射实参：置空规则（UV 指针 0 ⇒ 步长 0）。
        for (nd, spec) in nodes.iter().zip(case.nodes) {
            for slot in &nd.textures {
                let s = VertexStream::cliff(spec.nv, !slot.uvs.is_empty());
                assert_eq!(
                    (
                        s.count,
                        s.pos_stride,
                        s.nrm_stride,
                        s.color_stride,
                        s.skin_stride,
                        s.uv0_stride,
                        s.uv1_stride
                    ),
                    (
                        spec.nv,
                        12,
                        12,
                        0,
                        0,
                        u32::from(!slot.uvs.is_empty()) * 8,
                        0
                    )
                );
            }
        }
    }
    assert_eq!(
        (
            SKIRT_GATE_VA,
            SKIRT_GATE_VALUE,
            CTX_150_TERMESH,
            CTX_95C_WIRE_CLASS
        ),
        (0x6fb6_a5f0, 0, 0, -1)
    );
    assert_eq!(
        (
            VT_SLOT_FORMAT_A,
            VT_SLOT_FORMAT_B,
            VT_SLOT_EMIT,
            VT_SLOT_RECORD,
            VT_SLOT_DRAW,
            VT_SLOT_SUBMIT_END,
            VT_SLOT_END_BATCH,
            VT_SLOT_BIND_BLOCK,
            VT_SLOT_BIND_DEVICE_BUFFER
        ),
        (0x60, 0x64, 0x68, 0x6c, 0x70, 0x74, 0x78, 0x98, 0xa0)
    );
}

// ── 6. 类型纹理／缺省桶色／灯格取点／mode→GL／格式语义 ──

#[test]
fn type_texture_flags_bucket_color_and_light_point() {
    // 旗标 0x11 位命名（F5）。
    let b = texture_flag_bits(0x11);
    assert_eq!(
        (b.filter, b.s_repeat, b.t_repeat, b.single_layer, b.bpp16),
        (1, false, false, true, false)
    );
    assert_eq!(b.filter, (0x11 & 3) as u8);
    for t in 0..16u32 {
        assert_eq!(
            war3::render::terrain_cliff_band::type_texture_flags(t),
            0x11
        );
    }
    // 旗标→GL 采样参数：LINEAR／LINEAR、S/T 钳、单层。
    let p = tex_upload_params(0x11, 512, 256, 0, false, false, 0).expect("上传参数");
    assert_eq!(
        [p.mag, p.min, p.wrap_s, p.wrap_t],
        [GL_LINEAR, GL_LINEAR, GL_CLAMP, GL_CLAMP]
    );
    assert_eq!(p.levels.len(), 1);
    assert_eq!((p.levels[0].width, p.levels[0].height), (512, 256));
    // 缺省纯色桶：色表[c] 的字节 2＝R、1＝G、0＝B，字节 3 换 α 表[t] ⇒ 0xAARRGGBB。
    assert_eq!(BUCKET_COLOR_TABLE.len(), 22);
    assert_eq!(BUCKET_ALPHA_TABLE, [0x40, 0x80, 0xc0, 0xff]);
    assert_eq!(BUCKET_COLOR_TABLE[2], 0x00ff_0000);
    assert_eq!(BUCKET_COLOR_TABLE[0xc], 0x0080_80ff);
    assert_eq!(default_bucket_color(2, 3), Some(0xffff_0000));
    assert_eq!(default_bucket_color(0xc, 3), Some(0xff80_80ff));
    assert_eq!(default_bucket_color(4, 0), Some(0x4000_00ff));
    assert_eq!(default_bucket_color(20, 3), Some(0xff6f_2583));
    assert_eq!(default_bucket_color(22, 3), None, "色类越出 22 项表");
    // 纯色纹理 8×8、旗标 (色&~0x3e)|1；像素＝色 dword 经行变换（字节 0↔2 交换）⇒ GL R＝位 16..23。
    for (color, pixel) in vectors::SOLID_PIXELS {
        let color = u32::from_str_radix(color, 16).unwrap();
        assert_eq!(solid_texture_flags(color), (color & !0x3e) | 1);
        assert_eq!(hex(&solid_texture_gl_pixels(color)), pixel);
    }
    assert_eq!(
        solid_texture_flags(0xffff_0000),
        0xffff_0001,
        "(色&~0x3e)|1：α 位原样保留"
    );
    // 逐块灯色取点（D9）：(块+0x38+256.0, 块+0x3c+256.0, (块+0x44+块+0x40)·0.5)。
    for (f, want) in vectors::LIGHT_POINTS {
        let got = light_point(
            (f32::from_bits(f[0]), f32::from_bits(f[1])),
            (f32::from_bits(f[2]), f32::from_bits(f[3])),
        );
        let got: Vec<u32> = got.iter().map(|v| v.to_bits()).collect();
        assert_eq!(got, want);
    }
    assert_eq!(LIGHT_CELL_KIND, 8);
    // 内部 mode→GL 枚举表 DAT_6fb66d8c=[0,1,3,4,5,6,0]。
    assert_eq!(MODE_GL_TABLE, [0, 1, 3, 4, 5, 6, 0]);
    assert_eq!(
        (0..7).map(mode_to_gl).collect::<Vec<Option<u32>>>(),
        [
            Some(0),
            Some(1),
            Some(3),
            Some(4),
            Some(5),
            Some(6),
            Some(0)
        ]
    );
    assert_eq!(mode_to_gl(7), None);
    assert_eq!(LAYOUT_INTERLEAVED_COLOR, 3);
}

// ── 7. 注册表处置（G 销案表） ──

#[test]
fn geoset_unsupported_registry_w44h() {
    // W13 销案 11→9；W15 销案 9→8；W19-W 增补十四 D 销案 ConvPath/InlineEntryBand/TileVariantFlagSource (8→5)。
    assert_eq!(GEOSET_UNSUPPORTED.len(), 5);
    // w44⑧、w44⑫ 与 w44⑭ 销案项：证据串不再出现。
    for gone in [
        "E-0300 增补八 E 节仍缺①",
        "E-0300 增补八 E 节仍缺③",
        "E-0300 增补八 E 节仍缺⑤⑥",
        "E-0300 增补八 E 节仍缺⑦⑧",
        "6f0c44a0",
        "余=+0x154/+0x158 装载写方",
        "余水体每块网格几何",
    ] {
        assert!(
            !GEOSET_UNSUPPORTED
                .iter()
                .any(|v| v.evidence().contains(gone)),
            "已销案项残留：{gone}"
        );
    }
    // ShadowProjection 改述：数据面＋静态 GL 站已落码闭合，残余仅 J6 他机像素。
    let sp = GEOSET_UNSUPPORTED
        .iter()
        .find(|&&v| v == GeosetUnsupported::ShadowProjection)
        .expect("ShadowProjection 在册");
    let e = sp.evidence();
    assert!(
        e.contains("数据面已落") && e.contains("GL 站") && e.contains("J6"),
        "{e}"
    );
    assert!(!e.contains("仍缺②④"), "{e}");
    // 既有项不动（增补十四 D 销案 3 项后保留 4 项＋ShadowProjection＝5 项）。
    for keep in [
        GeosetUnsupported::NoGroundGateWriter,
        GeosetUnsupported::UvParamRuntime,
        GeosetUnsupported::SortedListPath,
        GeosetUnsupported::VisibilityOrder,
    ] {
        assert!(GEOSET_UNSUPPORTED.contains(&keep), "{keep:?}");
    }
    for u in GEOSET_UNSUPPORTED {
        assert!(!u.evidence().is_empty());
    }
}

// ── 5. 三图：裙边空操作与 bit0 支全序 ──

/// 三图夹具维（w44f 摘要 map_archive 行与 w44⑥ 套件钉值同源）；调用数取 `vectors::SKIRT_CALLS`（I3）。
struct MapPin {
    label: &'static str,
    map: Option<&'static str>,
    file: Option<&'static str>,
    dims: (u32, u32),
    origin: (f32, f32),
    /// 块表维（`block_grid`）⇒ 掩码贴图记录数（FUN_6f72abd0 每块一条）。
    mask_blocks: (u32, u32),
}

const MAPS: &[MapPin] = &[
    MapPin {
        label: "(2)BootyBay.w3m",
        map: Some("(2)BootyBay.w3m"),
        file: None,
        dims: (193, 97),
        origin: (-12544.0, -6400.0),
        mask_blocks: (48, 24),
    },
    MapPin {
        label: "(4)LostTemple.w3m",
        map: Some("(4)LostTemple.w3m"),
        file: None,
        dims: (161, 161),
        origin: (-9984.0, -10496.0),
        mask_blocks: (40, 40),
    },
    MapPin {
        label: "DotA v6.83d.w3x",
        map: None,
        file: Some(DOTA),
        dims: (129, 129),
        origin: (-8192.0, -8192.0),
        mask_blocks: (32, 32),
    },
];

fn corpus_ready() -> bool {
    Path::new(CORPUS).join("war3.mpq").exists()
}

fn map_blob(name: &str) -> Option<Vec<u8>> {
    for archive_name in CASCADE {
        let src = Path::new(CORPUS).join(archive_name);
        let Ok(mut archive) = war3::mpq::Archive::open(&src) else {
            continue;
        };
        let crypt = war3::mpq::CryptTable::new();
        if let Ok(blob) = archive.read_file(&crypt, name.as_bytes()) {
            return Some(blob);
        }
    }
    None
}

fn map_w3e(blob: &[u8], tag: &str) -> Option<Vec<u8>> {
    // 临时地图名带原子序号：套件内两个语料测试并行时不同名（同名=写/删竞速假红）。
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("w44h_{}_{seq}_{tag}.map", std::process::id()));
    std::fs::write(&tmp, blob).ok()?;
    let mut map = MapArchive::open(&tmp).ok()?;
    let raw = map.read(b"war3map.w3e").ok();
    let _ = std::fs::remove_file(&tmp);
    raw
}

fn asset_flow() -> Option<AssetFlow> {
    let paths = CASCADE
        .iter()
        .map(|n| Path::new(CORPUS).join(n))
        .collect::<Vec<PathBuf>>();
    AssetFlow::open(&paths).ok()
}

struct MapBand {
    band: CliffBand,
    records: Vec<CornerRecordLoad>,
    normals: Vec<[f32; 3]>,
    z_full: Vec<f32>,
    width: usize,
    height: usize,
    origin: (f32, f32),
}

fn build_map_band(
    pin: &MapPin,
    flow: &mut AssetFlow,
    cliff_types: &CliffTypesTable,
) -> Option<MapBand> {
    let blob = match (pin.map, pin.file) {
        (Some(name), _) => map_blob(name),
        (None, Some(path)) => std::fs::read(path).ok(),
        _ => unreachable!(),
    }?;
    let raw = map_w3e(&blob, "map")?;
    let parsed = parse_w3e_terrain(&raw).ok()?;
    assert_eq!((parsed.width, parsed.height), pin.dims, "{}", pin.label);
    let refs = cliff_types.ref_rows(&parsed.ref_ids).ok()?;
    let (a, b) = parsed.tail10?;
    let origin = (f32::from_bits(a), f32::from_bits(b));
    assert_eq!(origin, pin.origin, "{} 原点", pin.label);
    let width = parsed.width as usize;
    let records = parsed
        .tiles
        .iter()
        .enumerate()
        .map(|(i, t)| CornerRecordLoad::from_w3e(i as u32, parsed.width, t, origin))
        .collect::<Vec<_>>();
    let normals = loadtail_normal_pass(&records, width, parsed.height as usize, LAYER_CAP);
    let ctx = CliffBandCtx::new(
        &records,
        &normals,
        parsed.width,
        parsed.height,
        origin,
        u32::from(LAYER_CAP),
    )
    .ok()?;
    let (scan, pool, _cache) = load_terrain_models(
        &records,
        parsed.width,
        parsed.height,
        &refs,
        LAYER_CAP,
        &mut |p: &str| flow.read_asset(p),
    );
    assert!(scan.issues.is_empty(), "{} 装载链结构化拒须空", pin.label);
    let band = build_cliff_band(&ctx, &scan, &pool, &refs, &mut |p: &str| flow.read_asset(p));
    let z_full = full_z_pass(&records, width, LAYER_CAP);
    Some(MapBand {
        band,
        records,
        normals,
        z_full,
        width,
        height: parsed.height as usize,
        origin,
    })
}

/// 门=0：裙边体对每个条目恒早退（零设备事件、零分配）；W12-2（增补十一 B.5，`FUN_6f72d1d0`
/// 4-角/格勘正）独立探针重钉三图块／调用数／顶点数为 `(444,2413,51531) / (592,3212,65652) /
/// (387,2233,47772)`（旧 1-角/格 `vectors::SKIRT_CALLS` = `(442,2405,51275) / (586,3182,64702) /
/// (378,2192,46490)` 作废）。
const SKIRT_CALLS_W12_2: [(u32, u32, u32); 3] =
    [(444, 2413, 51531), (592, 3212, 65652), (387, 2233, 47772)];

#[test]
fn three_maps_skirt_gate0_zero_events() {
    if !corpus_ready() || !Path::new(DOTA).exists() {
        skip_env("缺安装根或基准语料");
        return;
    }
    let Some(mut flow) = asset_flow() else {
        skip_env("AssetFlow 开档失败");
        return;
    };
    let cslk = flow
        .read_asset(CLIFF_TYPES_SLK_PATH)
        .expect("CliffTypes.slk");
    let cliff_types = CliffTypesTable::parse(&cslk).expect("CliffTypes 解析");
    assert_eq!(vectors::SKIRT_CALLS.len(), SKIRT_CALLS_W12_2.len());
    for (pin, (blocks, calls, _vertices)) in MAPS.iter().zip(SKIRT_CALLS_W12_2) {
        let Some(m) = build_map_band(pin, &mut flow, &cliff_types) else {
            panic!("{} 语料缺失", pin.label);
        };
        assert_eq!(m.band.blocks.len(), blocks as usize, "{} 块", pin.label);
        // 块表＝全部地形块 ⇒ 掩码贴图记录数（Booty Bay＝w41 SCENE-GEOSET blocks=1152）。
        let grid = block_grid(m.width as u32, m.height as u32);
        assert_eq!(grid, pin.mask_blocks, "{} 块表维", pin.label);
        let all_blocks: Vec<(u32, u32)> = (0..grid.1)
            .flat_map(|r| (0..grid.0).map(move |c| (c, r)))
            .collect();
        let mut masks = MaskSet::new();
        masks.rebuild(&all_blocks, 0);
        assert_eq!(
            masks.len(),
            (grid.0 * grid.1) as usize,
            "{} 掩码贴图块数",
            pin.label
        );
        if pin.label == "(2)BootyBay.w3m" {
            assert_eq!(masks.len(), 1152);
        }
        // 全量重建：先拆卸再逐块建（记录数随块表变）。
        masks.rebuild(&all_blocks[..3], 1);
        assert_eq!(masks.len(), 3);
        assert_eq!(masks.records[0].texture.flags, 0x21);
        // 裙边：每条目一次调用、门值 0、零设备事件。
        let face = cliff_face_plan(&m.band);
        let skirt_calls = face
            .iter()
            .filter(|op| {
                matches!(
                    op,
                    war3::render::terrain_cliff_draw::CliffDrawOp::Skirt { gate: 0, .. }
                )
            })
            .count();
        assert_eq!(skirt_calls, calls as usize, "{} 门=0 调用数", pin.label);
        assert_eq!(
            m.band.entries().count(),
            calls as usize,
            "{} 条目数",
            pin.label
        );
        let text = plan_text(&face, DrawPass::CliffFace);
        assert_eq!(
            text.matches("U skirt ").count(),
            calls as usize,
            "{} w44f 规范形站点行",
            pin.label
        );
        // 设备调用边界：事件只来自条目（格式／绑定／发射／绘制／结束批）与逐块灯色，裙边零贡献。
        let light_calls = m.band.blocks.len();
        let dev_calls = cliff_pass_calls(&m.band, &|_, _| [0.0; 3]);
        let events = boundary_events(&dev_calls);
        let count = |k: &str| events.iter().filter(|e| event_kind(e) == k).count();
        let stats = m.band.stats;
        assert_eq!(
            count("fmt_a"),
            calls as usize,
            "{} fmt_a＝条目数",
            pin.label
        );
        assert_eq!(count("fmt_b"), calls as usize);
        assert_eq!(count("light"), light_calls, "{} 逐块灯色", pin.label);
        assert_eq!(count("emit"), count("end_batch"));
        assert_eq!(count("bind_buffer"), 0, "已上传支不落（ctx+0x150≡0）");
        assert!(count("emit") <= stats.nodes as usize);
        // 每次绑定＝绑定块＋辅助纹理级复位 2 事件；每次绘制＝记参＋绘制＋提交 3 事件。
        assert_eq!(
            events.len(),
            count("fmt_a")
                + count("fmt_b")
                + 2 * count("bind_block")
                + count("emit")
                + 3 * count("elements")
                + count("end_batch")
                + count("light"),
            "{} 无裙边及其它来源的事件",
            pin.label
        );
        // 阴影投影：节点段计数与 w44f 规范形不变（数据面见 shadow_pass_*）。
        let shadow = shadow_projection_plan(&m.band);
        let sc = plan_counts(&shadow);
        assert_eq!(
            (sc.emits, sc.draws),
            (calls, calls),
            "{} 阴影投影节点段",
            pin.label
        );
    }
}

/// bit0 支全序（FUN_6f721a50→741770→73f750→718400→7160f0→7178d0→清 bit0）：
/// 三图逐块重放置后几何逐位不变、脏位清零、上传段恒 off。
#[test]
fn three_maps_bit0_full_order_clears_bit() {
    if !corpus_ready() || !Path::new(DOTA).exists() {
        skip_env("缺安装根或基准语料");
        return;
    }
    let Some(mut flow) = asset_flow() else {
        skip_env("AssetFlow 开档失败");
        return;
    };
    let cslk = flow
        .read_asset(CLIFF_TYPES_SLK_PATH)
        .expect("CliffTypes.slk");
    let cliff_types = CliffTypesTable::parse(&cslk).expect("CliffTypes 解析");
    let before = geom_text(&CliffBand::default(), GeomStage::Final);
    assert!(before.is_empty());
    for pin in MAPS {
        let Some(m) = build_map_band(pin, &mut flow, &cliff_types) else {
            panic!("{} 语料缺失", pin.label);
        };
        let final_text = geom_text(&m.band, GeomStage::Final);
        let mut band = m.band.clone();
        let mut normals = m.normals.clone();
        let mut quads = 0usize;
        let mut slot_indices = 0usize;
        for block in &mut band.blocks {
            block.dirty |= 1;
            block.gate |= 2;
            let outcome = dispatch_bit0(
                &m.records,
                &mut normals,
                m.width,
                m.height,
                m.origin,
                LAYER_CAP,
                block,
                Bit0Inputs {
                    z_full: &m.z_full,
                    // 特殊格谓词 FUN_6f72d060：声明输入＝全 false（同 Geoset 面）。
                    is_special: &|_, _| false,
                    // 块原点 块+0x38/+0x3c 写方未在库：声明输入（本测不钉节点 UV 值）。
                    block_origin: [0.0, 0.0],
                    run_entry_slots: &[],
                    inline_slot: None,
                },
            )
            .expect("bit0 支");
            let post = match outcome {
                Bit0Outcome::Done(post) => post,
                other => panic!("{} bit0 支须 Done：{other:?}", pin.label),
            };
            assert_eq!(
                post.calls,
                [
                    FN_NORMAL_REFRESH,
                    FN_NORMAL_RECT,
                    FN_BLOCK_QUAD,
                    FN_AFTER_QUAD,
                    FN_REPLACE_BLOCK,
                    FN_REPLACE_UPLOAD,
                    FN_SLOT_UV,
                    FN_CELL_ASSEMBLY,
                    FN_OVERLAY_MESH
                ],
                "{} bit0 支调用序",
                pin.label
            );
            assert_eq!(post.upload, ReplaceUpload::Off, "{} ctx+0x150≡0", pin.label);
            assert_eq!(post.replaced as usize, block.entries.len());
            assert_eq!(block.dirty & 1, 0, "{} bit0 清位", pin.label);
            quads += post.quad.0.len();
            slot_indices += post.slot_uv.indices.len();
        }
        assert_eq!(
            geom_text(&band, GeomStage::Final),
            final_text,
            "{} 旗=0 重放置后几何逐位不变",
            pin.label
        );
        assert_eq!(
            normals, m.normals,
            "{} 法线流刷新在静态地形上为恒等",
            pin.label
        );
        // 全 4×4 块：quad 64 顶点、索引 96（无特殊格）——带内块全为整块（W、H 为 4 的倍数）。
        assert_eq!(quads, band.blocks.len() * 64, "{} quad 顶点", pin.label);
        assert_eq!(
            slot_indices,
            band.blocks.len() * 96,
            "{} 块级索引",
            pin.label
        );
    }
}

/// bit0 支全序（合成 5×5 角点、单块）：级联计数、特殊格索引、门与 0x8000 支。
#[test]
fn bit0_full_order_synthetic() {
    // 5×5 角点：x9=256+列、y10=256+行、h14=0。
    let records: Vec<CornerRecordLoad> = (0..25)
        .map(|i| {
            let (r, c) = (i / 5, i % 5);
            CornerRecordLoad {
                rec0: ((256 + c as u32) << 23) | ((256 + r as u32) << 14),
                rec1: i,
                byte8: 0,
                byte9: 0,
                byte10: 0,
                flags12: 0,
            }
        })
        .collect();
    let width = 5usize;
    let mut normals = loadtail_normal_pass(&records, width, 5, LAYER_CAP);
    let normals0 = normals.clone();
    let z_full = full_z_pass(&records, width, LAYER_CAP);
    let node = CliffGeoset {
        material_index: 0,
        positions: vec![[64.0, 64.0, 0.0]; 4],
        working: vec![[0.0; 3]; 4],
        normals: vec![[0.0, 0.0, 1.0]; 4],
        groups: vec![DrawGroup {
            mode: 3,
            count: 6,
            indices: vec![0, 1, 2, 2, 1, 3],
        }],
        textures: vec![TextureSlot {
            path: String::new(),
            key: TextureKey::DefaultBucket,
            replaceable_id: 0xb,
            uv_set: 0,
            uvs: vec![[0.0; 2]; 4],
        }],
    };
    let entry = CliffEntry::new_hl(0, 0, 0, 0, "A.mdl", vec![node]);
    let fresh = || CliffBand {
        blocks: vec![CliffBlock {
            col: 0,
            row: 0,
            bounds: (0, 4, 0, 4),
            entries: vec![entry.clone()],
            dirty: 1,
            gate: 3,
        }],
        ..CliffBand::default()
    };
    let mut dispatch =
        |band: &mut CliffBand, slots: &[Option<u32>], inline: Option<u32>, special: bool| {
            dispatch_bit0(
                &records,
                &mut normals,
                width,
                5,
                (0.0, 0.0),
                LAYER_CAP,
                &mut band.blocks[0],
                Bit0Inputs {
                    z_full: &z_full,
                    is_special: &|c, r| special && (c, r) == (1, 1),
                    block_origin: [0.0, 0.0],
                    run_entry_slots: slots,
                    inline_slot: inline,
                },
            )
            .expect("bit0 支")
        };
    // 全序：调用序、清位、quad 64 顶点、索引 96、级联（2 条目槽 + 内联槽）。
    let mut band = fresh();
    let post = match dispatch(&mut band, &[Some(0), None], Some(3), false) {
        Bit0Outcome::Done(post) => post,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        post.calls,
        [
            FN_NORMAL_REFRESH,
            FN_NORMAL_RECT,
            FN_BLOCK_QUAD,
            FN_AFTER_QUAD,
            FN_REPLACE_BLOCK,
            FN_REPLACE_UPLOAD,
            FN_SLOT_UV,
            FN_CELL_ASSEMBLY,
            FN_OVERLAY_MESH
        ]
    );
    assert_eq!(band.blocks[0].dirty, 0);
    assert_eq!(post.upload, ReplaceUpload::Off);
    assert_eq!(post.replaced, 1);
    assert_eq!(post.refreshed_normals, 9, "5×5 角点的内角 3×3");
    assert_eq!((post.quad.0.len(), post.quad.1.len()), (64, 64));
    assert_eq!(
        (post.slot_uv.uvs.len(), post.slot_uv.indices.len()),
        (64, 96)
    );
    assert_eq!((post.cascade.copies, post.cascade.uploads), (2, 2));
    assert_eq!(post.node_uvs.len(), 1);
    assert_eq!(post.node_uvs[0].len(), 4);
    // quad 位置＝位域解码（x＝128×列、y＝128×行；h14=0、层 0 ⇒ z＝(4096−6144)−256＝−2304）；
    // 角序 TL,TR,BL,BR、行主序。
    assert_eq!(post.quad.0[0], [0.0, 0.0, -2304.0]);
    assert_eq!(post.quad.0[1], [128.0, 0.0, -2304.0]);
    assert_eq!(post.quad.0[2], [0.0, 128.0, -2304.0]);
    assert_eq!(post.quad.0[4], [128.0, 0.0, -2304.0]);
    // 特殊格 (1,1)：索引少 6、UV 顶点数不变。
    let mut band = fresh();
    let post = match dispatch(&mut band, &[], None, true) {
        Bit0Outcome::Done(post) => post,
        other => panic!("{other:?}"),
    };
    assert_eq!(post.slot_uv.indices.len(), 90);
    assert_eq!(post.slot_uv.uvs.len(), 64);
    assert_eq!((post.cascade.copies, post.cascade.uploads), (0, 0));
    assert_eq!(post.dirty_after, 0);
    // 入口门 bit1=0：无动作、脏位不动。
    let mut band = fresh();
    band.blocks[0].gate = 1;
    assert_eq!(dispatch(&mut band, &[], None, false), Bit0Outcome::Inactive);
    assert_eq!(band.blocks[0].dirty, 1);
    // bit0 未置位：无动作。
    let mut band = fresh();
    band.blocks[0].dirty = 0;
    assert_eq!(dispatch(&mut band, &[], None, false), Bit0Outcome::Inactive);
    // 0x8000 整体重建支：另体（FUN_6f721680 链），不在本契约内。
    let mut band = fresh();
    band.blocks[0].dirty = 0x8001;
    assert_eq!(
        dispatch(&mut band, &[], None, false),
        Bit0Outcome::FullRebuild
    );
    assert_eq!(band.blocks[0].dirty, 0x8001);
    assert_eq!(normals, normals0, "平地法线流刷新为恒等");
}
