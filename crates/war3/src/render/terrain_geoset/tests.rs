use super::*;

/// 合成角网格：位置 `(x, y, 100)`、法线 +z、tile 字节 `0xe0|nibble`、变体 1。
fn synth(cols: u32, rows: u32, tile_byte: Vec<u8>, layer_byte: Vec<u8>) -> CornerGrid {
    let n = (cols * rows) as usize;
    CornerGrid::new(
        cols,
        rows,
        tile_byte,
        vec![1; n],
        layer_byte,
        (0..n)
            .map(|i| {
                [
                    (i % cols as usize) as f32,
                    (i / cols as usize) as f32,
                    100.0,
                ]
            })
            .collect(),
        vec![[0.0, 0.0, 1.0]; n],
    )
    .unwrap()
}

/// FUN_6f7433d0 四支（高 nibble 域/0xe 回落/0xf 哨兵/高 nibble 0）。
#[test]
fn corner_tile_number_branches() {
    assert_eq!(corner_tile_number(0x35), 3, "高 nibble=cliff tile 表下标");
    assert_eq!(corner_tile_number(0xe5), 5, "0xe 普通角标记→低 nibble");
    assert_eq!(corner_tile_number(0xf0), 0xf, "0xf0 哨兵");
    assert_eq!(corner_tile_number(0x0c), 0, "高 nibble 0→0");
}

/// FUN_6f71e7e0：升序/掩码位/首层覆写（bit0）/去重。
#[test]
fn cell_layers_sorts_masks_and_first_layer_override() {
    // (TL,TR,BL,BR)=(2,0,2,0)：升序 [0,0,2,2]→层 0=tile 0（计算掩码 TR+BR=
    // 0x5，首层覆写 0xf）、层 1=tile 2（TL+BL=0xa）。
    assert_eq!(
        cell_layers([2, 0, 2, 0], 0b0001),
        vec![
            SortableTile {
                tile: 0,
                mask: 0xf,
                variant: 1
            },
            SortableTile {
                tile: 2,
                mask: 0b1010,
                variant: 1
            },
        ]
    );
    // bit0 清→首层掩码 0（仍入表）。
    let ls = cell_layers([2, 0, 2, 0], 0b0010);
    assert_eq!(
        ls,
        vec![
            SortableTile {
                tile: 0,
                mask: 0,
                variant: 2
            },
            SortableTile {
                tile: 2,
                mask: 0b1010,
                variant: 2
            },
        ]
    );
    // 单 tile 格：一层；变体位取 &0x1f（0x3d→0x1d，bit0 置→0xf）。
    assert_eq!(
        cell_layers([7, 7, 7, 7], 0x3d),
        vec![SortableTile {
            tile: 7,
            mask: 0xf,
            variant: 0x1d
        }]
    );
    // 四角全异：四层；首层=最小号（覆写 0xf），其余掩码=各角位。
    let ls = cell_layers([9, 3, 5, 1], 1);
    let tiles: Vec<u8> = ls.iter().map(|t| t.tile).collect();
    let masks: Vec<u8> = ls.iter().map(|t| t.mask).collect();
    assert_eq!(tiles, vec![1, 3, 5, 9]);
    assert_eq!(masks, vec![0xf, 0b0001, 0b1000, 0b0010]);
}

/// E-0300 J6：行主序输入，逐一检查全部非空、非整格的过渡图块。
#[test]
fn transition_masks_follow_grid_coordinates() {
    for mask in 1..15 {
        let corners = [2, 1, 8, 4].map(|bit| u8::from(mask & bit != 0));
        let layers = cell_layers(corners, 0);
        assert_eq!(layers[1].mask, mask, "{corners:?}");
    }
}

/// FUN_6f715510 全支。
#[test]
fn variant_flags_all_branches() {
    // F∈{0xf,0}：v%18∈0..15→v|0x200|0x100；0x10→0xf|0x100；0x11→0|0x100。
    assert_eq!(apply_variant_flags(0xf, 5), 0x305);
    assert_eq!(apply_variant_flags(0, 5), 0x305);
    assert_eq!(apply_variant_flags(0xf, 16), 0x10f);
    assert_eq!(apply_variant_flags(0, 52), 0x10f, "52%18=16");
    assert_eq!(apply_variant_flags(0, 35), 0x100, "35%18=17");
    // 部分掩码：仅 |0x100。
    assert_eq!(apply_variant_flags(0b0110, 5), 0x106);
}

/// UV 公式手算（P=64）：底 tile 0xf 无变体旗；V 镜像序（TL 位得 dy=1）；
/// 变体旗只改变 U 分母及 U 半区偏移。
#[test]
fn uv_formula_pinned() {
    let p = 64;
    // TL 位（UV 角序表下标 2→(dx,dy)=(0,1)）。
    assert_eq!(uv_u(p, 0xf, 0), 193.0 / 256.0);
    assert_eq!(uv_v(p, 0xf, 1), 255.0 / 256.0);
    // BR 位（下标 1→(1,0)）。
    assert_eq!(uv_u(p, 0xf, 1), 255.0 / 256.0);
    assert_eq!(uv_v(p, 0xf, 0), 193.0 / 256.0);
    // F=5|0x200|0x100（右半 cell v=5→列 1 行 1）：U 分母 512、U 偏移 4P。
    let f = 0x305;
    assert_eq!(uv_u(p, f, 0), 321.0 / 512.0);
    assert_eq!(uv_u(p, f, 1), 383.0 / 512.0);
    assert_eq!(uv_v(p, f, 0), 65.0 / 256.0);
    assert_eq!(uv_v(p, f, 1), 127.0 / 256.0);
    // F=0x10f（左半全格）：U 分母 512、无半区偏移。
    assert_eq!(uv_u(p, 0x10f, 0), 193.0 / 512.0);
    assert_eq!(uv_v(p, 0x10f, 1), 255.0 / 256.0);
    // 移位：P=0x40>>2=16→分母 64/128。
    assert_eq!(uv_u(16, 0xf, 0), 49.0 / 64.0);
    assert_eq!(uv_u(16, 0x305, 0), (16.0 + 64.0 + 1.0) / 128.0);
    assert_eq!(uv_v(16, 0x305, 0), 17.0 / 64.0);
}

/// FUN_6f7431c0 字典序。
#[test]
fn cell_info_compare_lexicographic() {
    let mk = |layer, tile_no, texture, x, y| CellInfo {
        layer,
        tile_no,
        texture,
        x,
        y,
        flags: 0,
    };
    assert_eq!(
        compare_cell_info(
            &mk(0, 4, CellTexture::Tile(4), 3, 1),
            &mk(1, 0, CellTexture::Tile(0), 0, 0)
        ),
        std::cmp::Ordering::Less
    );
    assert_eq!(
        compare_cell_info(
            &mk(0, 4, CellTexture::Tile(4), 3, 1),
            &mk(0, 5, CellTexture::Tile(5), 0, 0)
        ),
        std::cmp::Ordering::Less
    );
    assert_eq!(
        compare_cell_info(
            &mk(0, 0, CellTexture::Tile(2), 0, 0),
            &mk(0, 0, CellTexture::Tile(1), 9, 9)
        ),
        std::cmp::Ordering::Greater
    );
    assert_eq!(
        compare_cell_info(
            &mk(0, 0, CellTexture::Tile(1), 2, 0),
            &mk(0, 0, CellTexture::Tile(1), 0, 9)
        ),
        std::cmp::Ordering::Greater
    );
    assert_eq!(
        compare_cell_info(
            &mk(0, 0, CellTexture::Tile(1), 0, 2),
            &mk(0, 0, CellTexture::Tile(1), 0, 9)
        ),
        std::cmp::Ordering::Less
    );
}

/// FUN_6f72cf30 水格：三邻角层号任一不等；非邻角不计；越界格=false。
#[test]
fn water_cell_predicate() {
    let n = 9;
    let flat = synth(3, 3, vec![0xe0; n], vec![0; n]);
    assert!(!cell_is_water(&flat, 0, 0));
    let with = |layers: [u8; 9]| synth(3, 3, vec![0xe0; n], layers.to_vec());
    // 下标 row×3+col：(1,1)=4、(0,1)=3、(1,0)=1、(2,2)=8。
    assert!(
        cell_is_water(&with([0, 0, 0, 0, 1, 0, 0, 0, 0]), 0, 0),
        "(1,1)"
    );
    assert!(
        cell_is_water(&with([0, 0, 0, 1, 0, 0, 0, 0, 0]), 0, 0),
        "(0,1)"
    );
    assert!(
        cell_is_water(&with([0, 1, 0, 0, 0, 0, 0, 0, 0]), 0, 0),
        "(1,0)"
    );
    assert!(
        !cell_is_water(&with([0, 0, 0, 0, 0, 0, 0, 0, 1]), 0, 0),
        "(2,2) 非邻"
    );
    // 层号只取低 nibble：0x11 与 1 同层。
    assert!(
        !cell_is_water(&with([0x11, 1, 0, 1, 1, 0, 0, 0, 0]), 0, 0),
        "0x11 与 1 同层"
    );
    assert!(!cell_is_water(&flat, 2, 2), "越界格");
}

/// FUN_6f725030 块格域+块表维。
#[test]
fn block_bounds_and_grid() {
    assert_eq!(block_bounds(193, 97, 0, 0), (0, 4, 0, 4));
    assert_eq!(block_bounds(193, 97, 47, 23), (188, 192, 92, 96));
    assert_eq!(block_grid(193, 97), (48, 24));
    assert_eq!(block_grid(191, 97), (48, 24), "190 格→48 块（末块 2 格宽）");
    assert_eq!(block_bounds(191, 97, 47, 0), (188, 190, 0, 4));
}

/// FUN_6f740ac0 顶点序+FUN_6f72a230 整矩形索引；FUN_6f718400 块级 UV/索引
/// （特殊格免索引但顶点基址照前进）。
#[test]
fn block_slot_layout_pinned() {
    let g = synth(5, 5, vec![0xe0; 25], vec![0; 25]);
    let slot = block_positions(&g, (0, 4, 0, 4));
    assert_eq!(slot.vertex_count(), 64);
    assert_eq!(slot.index_count(), 96);
    // 首格四角=(0,0),(1,0),(0,1),(1,1)（TL,TR,BL,BR）。
    for (c, (x, y)) in [(0, 0), (1, 0), (0, 1), (1, 1)].into_iter().enumerate() {
        assert_eq!(slot.positions[c], [x as f32, y as f32, 100.0]);
        assert_eq!(slot.normals[c], [0.0, 0.0, 1.0]);
    }
    // 第二行首格（y=1）=顶点 16。
    assert_eq!(slot.positions[16], [0.0, 1.0, 100.0]);
    assert_eq!(&slot.indices[..12], &[0, 1, 2, 2, 1, 3, 4, 5, 6, 6, 5, 7]);
    assert_eq!(&slot.indices[90..], &[60, 61, 62, 62, 61, 63]);
    // 块级 UV：顶点序 (U0,V0),(U1,V0),(U1,V1),(U0,V1)——与位置角序非一一对应。
    let (uv, index) = block_level_uv((0, 4, 0, 4), &|_, _| false);
    assert_eq!(uv.len(), 64);
    assert_eq!(uv[0], [0.039_062_5, 0.039_062_5]);
    assert_eq!(uv[1], [0.273_437_5, 0.039_062_5]);
    assert_eq!(uv[2], [0.273_437_5, 0.273_437_5]);
    assert_eq!(uv[3], [0.039_062_5, 0.273_437_5]);
    assert_eq!(index.len(), 96);
    // 特殊格 (1,0)：无索引；(2,0) 顶点基址=8。
    let (uv2, index2) = block_level_uv((0, 4, 0, 4), &|x, y| (x, y) == (1, 0));
    assert_eq!(uv2, uv, "UV 与特殊格无关");
    assert_eq!(&index2[..12], &[0, 1, 2, 2, 1, 3, 8, 9, 10, 10, 9, 11]);
    assert_eq!(index2.len(), 90);
}

/// FUN_6f718400 尾段 cliff 节点 UV。
#[test]
fn cliff_node_uv_formula() {
    assert_eq!(
        cliff_node_uv([512.0, 256.0, 0.0], [0.0, 0.0]),
        [0.976_562_5, 0.507_812_5]
    );
    assert_eq!(
        cliff_node_uv([0.0, 0.0, 0.0], [0.0, 0.0]),
        [0.039_062_5, 0.039_062_5]
    );
}

/// FUN_6f741610 交织字节序（32B/顶点={位置,法线,UV}）。
#[test]
fn upload_interleave_bytes() {
    let slot = SlotGeoset {
        positions: vec![[1.0, 2.0, 3.0]],
        normals: vec![[0.0, 0.0, 1.0]],
        uvs: vec![[0.25, 0.75]],
        indices: vec![0],
    };
    let bytes = slot.upload_interleave();
    assert_eq!(bytes.len(), GEOSET_VERTEX_STRIDE);
    let word = |i: usize| f32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap());
    assert_eq!(
        (0..8).map(word).collect::<Vec<_>>(),
        vec![1.0, 2.0, 3.0, 0.0, 0.0, 1.0, 0.25, 0.75]
    );
}

/// Unsupported 注册表全量+证据指针非空（w44② 契约 2 落码销案后 12 项；w44⑥
/// 增补八 E 节落码销案 CliffBand/WaterBand、新登 5 项→15；w44⑧ 增补九 G 销案表销案
/// CliffSkirt／CliffReplacePost／CliffDevicePath／CliffTypeTexture→11；w44⑫ W13 按
/// 增补十一 F.5 销案 BindBlockB08／LayerTableLoad、改述 ShadowProjection／LayerRingBand→9；
/// w44⑭ W15 按增补十二 D 销案 LayerRingBand→8；w44⑱ W19-W 按增补十四 D 销案
/// ConvPath／InlineEntryBand／TileVariantFlagSource→5）。
#[test]
fn unsupported_registry_pinned() {
    assert_eq!(GEOSET_UNSUPPORTED.len(), 5);
    for u in GEOSET_UNSUPPORTED {
        assert!(!u.evidence().is_empty());
    }
    // w44⑧、w44⑫、w44⑭ 与 w44⑱ 销案项不再在册。
    for gone in [
        "E-0300 增补八 E 节仍缺①",
        "E-0300 增补八 E 节仍缺③",
        "E-0300 增补八 E 节仍缺⑤⑥",
        "E-0300 增补八 E 节仍缺⑦⑧",
        "6f0c44a0",
        "余=+0x154/+0x158 装载写方",
        "余水体每块网格几何",
        "FUN_6f705120 conv",
        "FUN_6f73ee20",
        "余=出参数值命名",
    ] {
        assert!(
            !GEOSET_UNSUPPORTED
                .iter()
                .any(|v| v.evidence().contains(gone)),
            "已销案项残留：{gone}"
        );
    }
    // ShadowProjection 改述：W10/W11 静态 GL 站已闭合、残余仅 J6 他机像素。
    assert!(GEOSET_UNSUPPORTED.contains(&GeosetUnsupported::ShadowProjection));
    assert!(GEOSET_UNSUPPORTED
        .iter()
        .any(|v| *v == GeosetUnsupported::ShadowProjection
            && v.evidence().contains("GL 站")
            && v.evidence().contains("J6")));
    // w43① 增补五销案项不再在册（SlotNormalFill/TileTableLetterPath/
    // CliffTypeHeight/WaterGeom）。
    for gone in [
        "增补四未决①",
        "增补四未决②",
        "增补四未决③",
        "增补四未决④",
        "增补四 L：'S' 三档",
        "增补四 M：展开序钉",
    ] {
        assert!(
            !GEOSET_UNSUPPORTED
                .iter()
                .any(|v| v.evidence().contains(gone)),
            "已销案项残留：{gone}"
        );
    }
}

/// 8×8 角点（7×7 格=2×2 块，末块 3×3）合成构建：游程分组/线性序/索引/UV/
/// 发射 fmt 序/槽拷贝逐项手算。tile 布局：角 tile 5 ⟺ (x≥4 ∧ y≥3) ∨
/// (x,y)=(3,3)；格 (2,2) 为特殊格（不入游程）。
#[test]
fn build_small_geoset_pinned() {
    let (cols, rows) = (8u32, 8u32);
    let mut tile = vec![0xe4u8; 64];
    for y in 3..8 {
        for x in 4..8 {
            tile[(y * cols + x) as usize] = 0xe5;
        }
    }
    tile[(3 * cols + 3) as usize] = 0xe5;
    let g = synth(cols, rows, tile, vec![0; 64]);
    let tiles: Vec<GroundTileRow> = (0..6u8)
        .map(|i| GroundTileRow {
            id: [b'T', b'0' + i, 0, 0],
            variant_flag: false,
        })
        .collect();
    let mut special = vec![false; 49];
    special[2 * 7 + 2] = true; // 格 (2,2)
    let input = GeosetBuildInput {
        grid: &g,
        tiles: &tiles,
        special_cells: &special,
        uv_shift: 0,
    };
    let geo = build_terrain_geoset(&input).expect("构建");
    assert_eq!((geo.cell_cols, geo.cell_rows), (7, 7));
    assert_eq!(geo.p, 64);
    assert_eq!(geo.special_cell_count, 1);
    assert_eq!(geo.blocks.len(), 4);
    assert_eq!((geo.blocks[2].col, geo.blocks[2].row), (0, 1));
    assert_eq!(geo.blocks[3].bounds, (4, 7, 4, 7), "末块 3×3");
    // 块 0（[0,4)²）：非特殊格 15=12 全 4 格+3 过渡格 (3,2)/(2,3)/(3,3)。
    // 排序序（层→tile 号→纹理→x→y）⇒ 游程 1=层 0 tile 4（15 格）、
    // 游程 2=层 1 tile 5（3 格）。
    let b0 = &geo.blocks[0];
    assert_eq!(b0.bounds, (0, 4, 0, 4));
    assert_eq!(b0.entries.len(), 2);
    let (e0, e1) = (&b0.entries[0], &b0.entries[1]);
    assert_eq!(
        (e0.texture, e0.tile_no, e0.cells.len()),
        (CellTexture::Tile(4), 4, 15)
    );
    assert_eq!((e1.texture, e1.tile_no), (CellTexture::Tile(5), 5));
    // 游程内序=比较体键 (…,x,y)：先 x 后 y（非行主序）。
    assert_eq!(
        e0.cells,
        vec![
            (0, 0),
            (0, 1),
            (0, 2),
            (0, 3),
            (1, 0),
            (1, 1),
            (1, 2),
            (1, 3),
            (2, 0),
            (2, 1),
            (2, 3),
            (3, 0),
            (3, 1),
            (3, 2),
            (3, 3)
        ]
    );
    assert_eq!(
        e0.linear,
        vec![0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 14, 3, 7, 11, 15]
    );
    assert_eq!(e1.cells, vec![(2, 3), (3, 2), (3, 3)]);
    assert_eq!(e1.linear, vec![14, 11, 15]);
    // 底层 F=0xf（首层覆写；四角 UV=(TL,TR,BL,BR)）。
    let s0 = &geo.slots[e0.slot as usize];
    assert_eq!(s0.vertex_count(), 60);
    assert_eq!(&s0.indices[..12], &[0, 1, 2, 2, 1, 3, 4, 5, 6, 6, 5, 7]);
    assert_eq!(&s0.indices[84..], &[56, 57, 58, 58, 57, 59], "末格=(3,3)");
    let full = [
        [193.0 / 256.0, 255.0 / 256.0],
        [255.0 / 256.0, 255.0 / 256.0],
        [193.0 / 256.0, 193.0 / 256.0],
        [255.0 / 256.0, 193.0 / 256.0],
    ];
    for cell in 0..15 {
        assert_eq!(&s0.uvs[cell * 4..cell * 4 + 4], &full[..], "格 {cell}");
    }
    // 过渡层掩码（角位：bit1=TL/bit0=TR/bit3=BL/bit2=BR）：
    //   (2,3)：角 TL=4,TR=5,BL=4,BR=4→tile 5=TR=0b0001；
    //   (3,2)：TL=4,TR=4,BL=5,BR=5→tile 5=BL|BR=0b1100；
    //   (3,3)：TL=5,TR=5,BL=4,BR=5→tile 5=TL|TR|BR=0b0111（底 tile 4=BL）。
    let s1 = &geo.slots[e1.slot as usize];
    assert_eq!(
        &s1.indices,
        &[0, 1, 2, 2, 1, 3, 4, 5, 6, 6, 5, 7, 8, 9, 10, 10, 9, 11]
    );
    // 顶点 UV=(U(dx,dy)=(0,1),(1,1),(0,0),(1,0))。
    assert_eq!(s1.uvs[0], [65.0 / 256.0, 63.0 / 256.0], "(2,3) F=0b0001");
    assert_eq!(s1.uvs[2], [65.0 / 256.0, 1.0 / 256.0]);
    assert_eq!(s1.uvs[3], [127.0 / 256.0, 1.0 / 256.0]);
    assert_eq!(s1.uvs[4], [1.0 / 256.0, 255.0 / 256.0], "(3,2) F=0b1100");
    assert_eq!(
        s1.uvs[5],
        [63.0 / 256.0, 255.0 / 256.0],
        "(3,2) TR 位：列 0 的 d=1 内缩 −1"
    );
    assert_eq!(s1.uvs[8], [193.0 / 256.0, 127.0 / 256.0], "(3,3) F=0b0111");
    assert_eq!(s1.uvs[11], [255.0 / 256.0, 65.0 / 256.0]);
    // FUN_6f740cb0：条目槽位置=块级槽 linear[j]×4+c。
    let blk = &geo.slots[b0.slot as usize];
    assert_eq!(blk.vertex_count(), 64);
    assert_eq!(blk.index_count(), 96, "块级整矩形索引不筛特殊格");
    assert_eq!(b0.water_index_count, 90, "块级索引筛特殊格（15×6）");
    assert_eq!(s1.positions[0], [2.0, 3.0, 100.0], "(2,3) TL");
    assert_eq!(s1.positions[4], [3.0, 2.0, 100.0], "(3,2) TL");
    assert_eq!(s1.positions[5], [4.0, 2.0, 100.0], "(3,2) TR");
    assert_eq!(s1.positions[11], [4.0, 4.0, 100.0], "(3,3) BR");
    assert_eq!(s1.positions[4], blk.positions[11 * 4]);
    assert_eq!(s0.positions[40], [2.0, 3.0, 100.0], "e0 第 10 格=(2,3)");
    assert_eq!(s0.positions[44], [3.0, 0.0, 100.0], "e0 第 11 格=(3,0)");
    assert_eq!(s0.normals[0], [0.0, 0.0, 1.0]);
    // 发射 fmt 序：首条目 0/后续 2；mode=3/stat=0。
    let b0_em: Vec<_> = geo.emissions.iter().filter(|e| e.block == 0).collect();
    assert_eq!(b0_em.iter().map(|e| e.fmt).collect::<Vec<_>>(), vec![0, 2]);
    assert!(b0_em.iter().all(|e| e.mode == 3 && e.stat == 0));
    assert_eq!((b0_em[0].index_count, b0_em[0].vertex_count), (90, 60));
    assert_eq!((b0_em[1].index_count, b0_em[1].vertex_count), (18, 12));
    // 余块：块 1=tile 4（9 格）+tile 5（6 格——**层 0 的单 tile 5 格与层 1 的
    // 过渡格排序后相邻同纹理→并为一游程**：分组只看纹理连续相等，与层号
    // 无关）；块 2=tile 4（9 格）+tile 5（x=3 列三格——右缘角 x=4 为
    // tile 5）；块 3=单游程 tile 5（9 格）。
    let counts: Vec<usize> = geo.blocks.iter().map(|b| b.entries.len()).collect();
    assert_eq!(counts, vec![2, 2, 2, 1]);
    assert_eq!(geo.emissions.len(), 7);
    assert_eq!(geo.slots.len(), 4 + 7, "块级槽+条目槽");
    //   块 1 条目 0=tile 4 层 0（9 格，含过渡格的底层）；条目 1=tile 5
    //   （层 0 的 y=3 行三格+层 1 的 y=2 行三格；w=3）。
    assert_eq!(geo.blocks[1].entries[0].cells.len(), 9);
    assert_eq!(
        geo.blocks[1].entries[0].linear,
        vec![0, 3, 6, 1, 4, 7, 2, 5, 8]
    );
    assert_eq!(
        geo.blocks[1].entries[1].cells,
        vec![(4, 3), (5, 3), (6, 3), (4, 2), (5, 2), (6, 2)]
    );
    assert_eq!(geo.blocks[1].entries[1].linear, vec![9, 10, 11, 6, 7, 8]);
    assert_eq!(geo.blocks[2].entries[1].cells, vec![(3, 4), (3, 5), (3, 6)]);
    assert_eq!(
        geo.blocks[2].entries[1].linear,
        vec![3, 7, 11],
        "x0=0,y0=4,w=4"
    );
    assert_eq!(
        geo.blocks[3].entries[0].linear,
        vec![0, 3, 6, 1, 4, 7, 2, 5, 8],
        "w=3 先 x 后 y"
    );
}

/// 构建错误面：特殊格谓词长度。
#[test]
fn build_rejects_special_len() {
    let g = synth(3, 3, vec![0xe0; 9], vec![0; 9]);
    let tiles = [GroundTileRow {
        id: *b"T000",
        variant_flag: false,
    }];
    let err = build_terrain_geoset(&GeosetBuildInput {
        grid: &g,
        tiles: &tiles,
        special_cells: &[false; 3],
        uv_shift: 0,
    })
    .unwrap_err();
    assert_eq!(err, GeosetBuildError::SpecialLen { got: 3, expect: 4 });
}

/// 角网格不变量。
#[test]
fn corner_grid_invariants() {
    assert_eq!(
        CornerGrid::new(1, 1, vec![], vec![], vec![], vec![], vec![]).unwrap_err(),
        CornerGridError::DimsTooSmall { cols: 1, rows: 1 }
    );
    assert_eq!(
        CornerGrid::new(
            2,
            2,
            vec![0; 3],
            vec![0; 4],
            vec![0; 4],
            vec![[0.0; 3]; 4],
            vec![[0.0; 3]; 4]
        )
        .unwrap_err(),
        CornerGridError::LenMismatch {
            field: "tile_byte",
            got: 3,
            expect: 4
        }
    );
}
