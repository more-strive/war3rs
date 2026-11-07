//! 崖面规划（S6 地形支柱第二刀）：w3e 层结构 → 崖面 tile 清单（纯逻辑）。
//!
//! 规则三源定案（HiveWE `update_cliff_meshes` + `TerrainArt\CliffTypes.slk`
//! + 本机 MPQ 实证，2026-11-07）：
//! - **崖 tile** = 四角层高不全等（`compute_cliff_flags` 同规）；
//! - **形状** = 四角层高相对最小值的字母（`'A'+Δ`），角序 **tl,tr,br,bl**
//!   ——模型文件名主键（`Doodads\Terrain\Cliffs\Cliffs{形}{变体}.mdx`，
//!   DotA 的 64 种形状〔字母 A..C〕恰为 war3.mpq 全集）；
//! - **跳过坡道口**（四角全 ramp 旗标且层型**非对角**——与
//!   `Terrain::z_world_at` 半层抬升同判据的 entrance）：地面 quad 照画
//!   （坡面由层项 + 半层抬升表达）；对角型坡道 tile（bl==tr 且 tl==br）
//!   HiveWE 反而**摆崖面模型**（ACAC 族角块），本刀同语义；
//! - **跳过 romp**（坡道过渡条）——HiveWE 在这些 tile 摆 `CliffTrans`
//!   模型并抑制地面；本刀不画 CliffTrans，romp tile 保持地面插值坡；
//! - **贴图** = bl 角的悬崖纹理 nibble（`layer_cliff` 高 4 位）索引地图
//!   `cliff_tilesets` → CliffTypes.slk 行的 `texDir\texFile`——崖面模型
//!   **零 TEXS**，贴图由地图侧外绑（引擎可替换纹理族，DotA：
//!   CCgr→Cliff1 / CCdi→Cliff0）；
//! - **刚体变换**：世界位 = tile 西南角 + `rot(−90°)·v.xy`、
//!   `z = (基准层−2)×128 + v.z`（HiveWE cliff.vert 同式：vOffset.z =
//!   `min−2`，模型顶点单位即世界单位）。
//!
//! 地面抑制与崖面清单出自同一份 [`plan`]——两侧（画崖面 / 挖地面）由
//! 同一纯函数保证永不漂移。

use w3formats::w3e::{tp_flag, Terrain};

/// 一个需要摆崖面模型的 tile
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CliffTile {
    pub col: usize,
    pub row: usize,
    /// 形状名 4 字符（'A'+Δ层，角序 tl,tr,br,bl）——模型文件名主键
    pub shape: [u8; 4],
    /// bl 角的变体原始值（装载时按该形状可用变体数夹取）
    pub variation_raw: u8,
    /// bl 角的悬崖纹理 nibble（装载时按 cliff_tilesets 长度夹取）
    pub texture_ix: u8,
    /// 四角最小层高——模型世界 z = (base−2)×128
    pub base_layer: u8,
}

/// 全图崖面规划：崖面清单 + 地面抑制位图（tile 主序，(width−1)×(height−1)，
/// `suppress[row*(width−1)+col]`——true = 该 tile 的地面 quad 让位给崖面
/// 模型顶面，不画）
#[derive(Debug, Clone, Default)]
pub struct CliffPlan {
    pub tiles: Vec<CliffTile>,
    pub suppress: Vec<bool>,
}

/// 角点层高（行主序直取）
fn layer(t: &Terrain, col: usize, row: usize) -> u8 {
    t.cells[row * t.width + col].layer_height()
}

/// 该 tile 是否坡道口（HiveWE `is_corner_ramp_entrance` 同规）：四角全带
/// ramp 旗标**且**层型非对角（bl==tr 且 tl==br 的对角型不是口——那种
/// tile 反而摆崖面模型）。与 `Terrain::z_world_at` 的半层抬升判据同一条
/// ——两处语义必须一起动
fn is_ramp_entrance(t: &Terrain, col: usize, row: usize) -> bool {
    let corners = [
        t.cell(col, row),
        t.cell(col + 1, row),
        t.cell(col, row + 1),
        t.cell(col + 1, row + 1),
    ];
    if !corners.iter().all(|c| c.flags() & tp_flag::RAMP != 0) {
        return false;
    }
    let layers = corners.map(|c| c.layer_height());
    !(layers[0] == layers[3] && layers[1] == layers[2])
}

/// 坡道过渡条（romp）覆盖的角位图。HiveWE 摆 CliffTrans 的两型检测的
/// **判据半边**（本刀不摆过渡模型，只要它的「此角不归崖面管」）：
/// 南北向条 = 六角（bl,tl,ttl / br,tr,ttr）两列旗标各自全同且两列相反、
/// 且 `tl == min(bl, ttl)`、`tr == min(br, ttr)`（坡拱中点恰取两端低的
/// 最小层）；东西向条镜像。条 tile 的 bl,tl（或 bl,br）角被打上 romp
/// 标——角跨 tile 共享，所以先全图扫条再判角
fn romp_corners(t: &Terrain) -> Vec<bool> {
    let (w, h) = (t.width, t.height);
    let mut romp = vec![false; w * h];
    let ramp = |c: usize, r: usize| t.cells[r * w + c].is_ramp();
    for col in 0..w - 1 {
        for row in 0..h - 1 {
            // 南北向条：本 tile 与北侧 tile 组成 1×2 条带
            if row + 2 < h {
                let (bl, br, tl, tr) = (
                    layer(t, col, row),
                    layer(t, col + 1, row),
                    layer(t, col, row + 1),
                    layer(t, col + 1, row + 1),
                );
                let (ttl, ttr) = (layer(t, col, row + 2), layer(t, col + 1, row + 2));
                if tl == bl.min(ttl)
                    && tr == br.min(ttr)
                    && ramp(col, row) == ramp(col, row + 1)
                    && ramp(col, row + 1) == ramp(col, row + 2)
                    && ramp(col + 1, row) == ramp(col + 1, row + 1)
                    && ramp(col + 1, row + 1) == ramp(col + 1, row + 2)
                    && ramp(col, row) != ramp(col + 1, row)
                {
                    romp[row * w + col] = true;
                    romp[(row + 1) * w + col] = true;
                }
            }
            // 东西向条：本 tile 与东侧 tile 组成 2×1 条带
            if col + 2 < w {
                let (bl, br, tl, tr) = (
                    layer(t, col, row),
                    layer(t, col + 1, row),
                    layer(t, col, row + 1),
                    layer(t, col + 1, row + 1),
                );
                let (brr, trr) = (layer(t, col + 2, row), layer(t, col + 2, row + 1));
                if br == bl.min(brr)
                    && tr == tl.min(trr)
                    && ramp(col, row) == ramp(col + 1, row)
                    && ramp(col + 1, row) == ramp(col + 2, row)
                    && ramp(col, row + 1) == ramp(col + 1, row + 1)
                    && ramp(col + 1, row + 1) == ramp(col + 2, row + 1)
                    && ramp(col, row) != ramp(col, row + 1)
                {
                    romp[row * w + col] = true;
                    romp[row * w + col + 1] = true;
                }
            }
        }
    }
    romp
}

/// 全图崖面规划（规则见模块注释）
pub fn plan(t: &Terrain) -> CliffPlan {
    let (w, h) = (t.width, t.height);
    let romp = romp_corners(t);
    let mut out = CliffPlan {
        suppress: vec![false; (w - 1) * (h - 1)],
        tiles: Vec::new(),
    };
    for row in 0..h - 1 {
        for col in 0..w - 1 {
            let (bl, br, tl, tr) = (
                layer(t, col, row),
                layer(t, col + 1, row),
                layer(t, col, row + 1),
                layer(t, col + 1, row + 1),
            );
            // 非崖 tile（四角同层）：地面照画
            if bl == br && bl == tl && bl == tr {
                continue;
            }
            // 坡道口：地面 quad 照画（半层抬升已把坡面接顺）
            if is_ramp_entrance(t, col, row) {
                continue;
            }
            // romp 角（坡道过渡条覆盖的角）：不摆崖面，地面插值坡保留
            if romp[row * w + col] {
                continue;
            }
            let cell_bl = t.cell(col, row);
            let base = bl.min(br).min(tl).min(tr);
            let shape = [
                b'A' + (tl - base),
                b'A' + (tr - base),
                b'A' + (br - base),
                b'A' + (bl - base),
            ];
            // 层差存在则归一化后必非 AAAA——防御性兜底（HiveWE 同款 continue）
            if shape == *b"AAAA" {
                continue;
            }
            out.suppress[row * (w - 1) + col] = true;
            out.tiles.push(CliffTile {
                col,
                row,
                shape,
                variation_raw: cell_bl.cliff_variation(),
                texture_ix: cell_bl.cliff_texture(),
                base_layer: base,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use w3formats::w3e::{Terrain, TilePoint};

    fn tp(layer: u8, ramp: bool) -> TilePoint {
        TilePoint {
            ground_height: 0x2000,
            water_raw: 0,
            texture_flags: if ramp { tp_flag::RAMP } else { 0 },
            variations: 0,
            layer_cliff: layer,
        }
    }

    /// 层/坡道由闭包给的平地网格（层 2 = 零层基准）
    fn plain(w: usize, h: usize, f: impl Fn(usize, usize) -> (u8, bool)) -> Terrain {
        Terrain {
            format_version: 11,
            base_tileset: b'C',
            custom_tileset: false,
            ground_tilesets: vec![*b"Cdrt"],
            cliff_tilesets: vec![*b"CCdi"],
            width: w,
            height: h,
            offset_left: 0.0,
            offset_bottom: 0.0,
            cells: (0..h * w)
                .map(|i| {
                    let (c, r) = (i % w, i / w);
                    let (l, ramp) = f(c, r);
                    tp(l, ramp)
                })
                .collect(),
        }
    }

    #[test]
    fn flat_map_has_no_cliffs() {
        let t = plain(4, 4, |_, _| (2, false));
        let p = plan(&t);
        assert!(p.tiles.is_empty());
        assert!(p.suppress.iter().all(|s| !s));
    }

    /// 北侧抬一层（Δ=1）：过渡 tile 形状 = BBAA（tl,tr 高——角序 tl,tr,br,bl）
    #[test]
    fn shape_orders_corners_tl_tr_br_bl() {
        let t = plain(3, 3, |_, r| if r >= 2 { (3, false) } else { (2, false) });
        let p = plan(&t);
        assert_eq!(p.tiles.len(), 2, "3×3 网格、北行抬高 → 过渡行两个崖 tile");
        // 北行高 → tl,tr 为 B、br,bl 为 A：形状 BBAA（角序 tl,tr,br,bl——
        // DotA 真图同款北向崖 BBAA 族 144 个的合成最小例）
        assert!(p.tiles.iter().all(|c| c.shape == *b"BBAA"));
        assert!(p.tiles.iter().all(|c| c.row == 1));
        // tile 行主序宽 2：过渡行两个 tile 的下标 [2, 3]
        assert!(p.suppress[2..4].iter().all(|s| *s));
        // 基准层 = 低角层 2 → 模型 z = (2−2)×128 = 0
        assert!(p.tiles.iter().all(|c| c.base_layer == 2));
    }

    /// 坡道口（四角全 ramp、行/列分裂的 entrance）不摆崖面、不抑制地面
    #[test]
    fn straight_ramp_entrance_is_skipped() {
        // tile(1,1) 四角：南行 (1,1),(2,1)=2r 低、北行 (1,2),(2,2)=3r 高
        // ——行分裂（bl==br、tl==tr）= entrance（与半层抬升同判据）
        let t = plain(3, 3, |_, r| {
            if r == 1 || r == 2 {
                (if r == 2 { 3 } else { 2 }, true)
            } else {
                (2, false)
            }
        });
        let p = plan(&t);
        assert!(
            !p.suppress[3],
            "坡道口 tile (1,1) 不抑制地面（行分裂 entrance；tile 宽 2 → 下标 3）"
        );
        assert!(
            !p.tiles.iter().any(|c| c.col == 1 && c.row == 1),
            "坡道口不摆崖面"
        );
    }

    /// 对角型坡道 tile（四角全 ramp、bl==tr 且 tl==br）反而**摆崖面模型**
    /// （HiveWE 同语义：对角角块由 ACAC 族崖面模型表达）
    #[test]
    fn diagonal_ramp_gets_a_cliff_mesh() {
        // tile(1,1) 四角：(1,1)=4r,(2,1)=2r,(1,2)=2r,(2,2)=4r → bl==tr、tl==br
        let t = plain(3, 3, |c, r| {
            if (c == 1 && r == 1) || (c == 2 && r == 2) {
                (4, true)
            } else if (c == 2 && r == 1) || (c == 1 && r == 2) {
                (2, true)
            } else {
                (2, false)
            }
        });
        let p = plan(&t);
        let c = p
            .tiles
            .iter()
            .find(|c| c.col == 1 && c.row == 1)
            .expect("对角型坡道 tile 要摆崖面");
        // base=2：tl=2→A、tr=4→C、br=2→A、bl=4→C
        assert_eq!(c.shape, *b"ACAC");
        assert!(p.suppress[3], "对角型坡道抑制地面（崖面接管）");
    }

    /// 南北向坡道条（西列三角全 ramp、东列全不 ramp、坡拱层型）：
    /// 条覆盖的 bl 角所在 tile 不出崖面（romp 让位给过渡条/插值坡）
    #[test]
    fn vertical_ramp_strip_is_romp() {
        // 西列 c=1 层 [2,2,2] 全 ramp；东列 c=2 层 [3,2,2] 全不 ramp：
        // tile(1,0)：bl=2r br=3 tl=2r tr=2 →
        //   tl==min(bl,ttl)=2 ✓ 且 tr==min(br,ttr)=min(3,2)=2 ✓ → 成条，
        //   romp 落 (1,0)、(1,1) 西列角
        // 该 tile 四角层 {2,3,2,2} 本是崖 tile，但 bl 角被 romp 覆盖 → 跳过
        let t = plain(3, 3, |c, r| {
            if c == 1 {
                ([2u8, 2, 2][r], true)
            } else if c == 2 {
                ([3u8, 2, 2][r], false)
            } else {
                (2, false)
            }
        });
        let p = plan(&t);
        assert!(
            !p.tiles.iter().any(|c| c.col == 1 && c.row == 0),
            "romp 覆盖角所在的崖 tile 不摆崖面"
        );
        assert!(!p.suppress[1], "tile (1,0)：下标 1");
        // 东邻 tile(2,0) 不存在（3 宽网格 tile 到 1）——列 2 的角没被条
        // 覆盖，tile(1,1)（四角全 2）非崖。全图应只剩……零崖面
        assert!(p.tiles.is_empty(), "此网格唯一的崖 tile 被 romp 吃掉");
    }

    /// 变体/贴图取 bl 角字段；层差 2 的角给字母 C
    #[test]
    fn fields_come_from_bl_corner() {
        let mut t = plain(3, 3, |_, r| if r >= 2 { (4, false) } else { (2, false) });
        // bl 角 (1,1)：变体 3（高 3 位）、纹理 nibble 1
        // bl 角 (col 1, row 1) 的行主序下标：width + 1
        let i = t.width + 1;
        t.cells[i].variations = 3 << 5;
        t.cells[i].layer_cliff = (1 << 4) | (t.cells[i].layer_cliff & 0x0F);
        let p = plan(&t);
        let c = p.tiles.iter().find(|c| c.col == 1 && c.row == 1).unwrap();
        assert_eq!(c.variation_raw, 3);
        assert_eq!(c.texture_ix, 1);
        // Δ=2（层 4 vs 2）→ 北角 C、南角 A：形状 CCAA（角序 tl,tr,br,bl）
        assert_eq!(c.shape, *b"CCAA");
        assert_eq!(c.base_layer, 2);
    }
}
