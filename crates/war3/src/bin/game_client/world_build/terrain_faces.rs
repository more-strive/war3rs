//! 地形、覆盖层、水面和悬崖等场景面装配。

use std::path::Path;

use war3::assetflow::AssetFlow;
use war3::render::game_frame::TerrainFace;
use war3::render::terrain_mesh::TileLayout;
use war3::render::terrain_overlay::OverlayFace;

use super::super::terrain::{
    build_cliff_band_audit, build_cliff_model_audit, build_geoset_cpu, build_splat_strip_face,
    build_water_face,
};
use super::WorldAssemblyStepper;

impl WorldAssemblyStepper {
    pub(super) fn step_2_terrain_and_overlay(&mut self) {
        let map = &self.map;

        // 2.5 场景 CPU 面（真实地图首帧：地形层+已证模型层；2026-11-16 渲染链窗，
        //     render::game_frame 消费——E-0212 刀15×E-0235）。结构化行+显式降级
        //     （装配失败=HUD-only 帧契约合法缺席，工程承载非原版行为声明）；
        //     缺省模型=显式声明已证语料档（PROVEN_MODEL_MPQ_PATH，E-0235 锚二）
        //     ——非真实对局实体驱动（U-ER-1 未证沿留，不冒充对局内容）。
        let terrain_face = match TerrainFace::from_map_file(Path::new(&map), TileLayout::RowMajor) {
            Ok(t) => {
                println!(
                    "SCENE-TERRAIN version={} tileset={} w={} h={} tiles={} verts={} indices={}",
                    t.data.version,
                    t.data.tileset_letter as char,
                    t.data.width,
                    t.data.height,
                    t.data.tile_count(),
                    t.mesh.vertices.len(),
                    t.mesh.indices.len(),
                );
                let (width, height) = t.shadow_pixels.dimensions();
                println!(
                    "SCENE-TERRAIN-SHADOW width={width} height={height} loaded={}",
                    t.shadow_pixels.loaded(),
                );
                // 原点诊断（CAM-STAY 2026-12-12：tail10 语义 UNPROVEN〔w3e.rs 注册〕
                // ——f32 位形与地图世界矩形数值化在案，供相机 target 对域）。
                if let Some((a, b)) = t.data.tail10 {
                    let (ox, oy) = (f32::from_bits(a), f32::from_bits(b));
                    let cell = 128.0_f32;
                    let (w, h) = (
                        (t.data.width as f32 - 1.0) * cell,
                        (t.data.height as f32 - 1.0) * cell,
                    );
                    println!(
                    "SCENE-TERRAIN-ORIGIN bits=({a:#x},{b:#x}) f32=({ox},{oy}) world-rect=x[{ox:.0}..{:.0}] y[{oy:.0}..{:.0}] (corner+w/h)",
                    ox + w,
                    oy + h
                );
                } else {
                    println!("SCENE-TERRAIN-ORIGIN absent (v<=10)");
                }
                Some(t)
            }
            Err(e) => {
                println!("SCENE-TERRAIN-FAILED reason={e} fallback=HUD-only");
                None
            }
        };
        // 2.5b 覆盖层 CPU 面（OVL-FP-SWITCH-W'' 2026-12-14 切换＝引擎装载期
        //     空面：E-0298 事实⑧「装载期无填充站」＋增补三 §5 定谳；R314
        //     ground14 洗源退役；覆盖承载=放置域 from_coverage 戳记面。
        //     None=地图/维度缺席→诊断地形回退，结构化行显式降级非静默）。
        let overlay_face = match OverlayFace::from_map_file(Path::new(&map)) {
            Some(o) => {
                println!(
                    "SCENE-OVERLAY subgrid={}x{} buckets={} indices={}",
                    o.subgrid.width,
                    o.subgrid.height,
                    o.mesh
                        .tile_buckets
                        .iter()
                        .filter(|&&b| (b as usize)
                            < war3::render::terrain_overlay::OVERLAY_BUCKET_COUNT)
                        .collect::<std::collections::BTreeSet<_>>()
                        .len(),
                    o.mesh.index_count(),
                );
                Some(o)
            }
            None => {
                println!("SCENE-OVERLAY-ABSENT reason=no-wpm-or-dims fallback=diagnostic-terrain");
                None
            }
        };
        // 2.5c 地面游程带 CPU 面（w42 第②轮 W3 入口；E-0300 增补三 J/增补四
        //     契约+第①轮逐角坐标真值链；w44② 契约 2 高 nibble 重建落地）。声明
        //     输入（注册表口径）：特殊格=∅/变体旗=载荷宽>高/P=64/tile 表=双路径。
        //     纹理=Terrain.slk dir/file→BLP（E-0252 ①链，覆盖序级联）；纹理不
        //     完整=结构化失败（不白垫）。诊断编码退役：geoset 缺席/失败不回落
        //     诊断管线（SCENE-GEOSET-UNRESOLVED 显式行）。
        self.terrain_face = terrain_face;
        self.overlay_face = overlay_face;
    }

    pub(super) fn step_3_water_face(&mut self) {
        // 只装配一次。水、地面及悬崖的同名资源均从当前地图的挂载链读取。
        let tileset = self
            .session
            .as_ref()
            .expect("stage 0 已建 session")
            .metadata()
            .w3i_tileset;
        self.terrain_assets = match AssetFlow::open_terrain(&self.root, tileset) {
            Ok(flow) => Some(flow),
            Err(e) => {
                println!("SCENE-TERRAIN-ASSETS-UNRESOLVED error={e}");
                None
            }
        };
        let terrain_face = &self.terrain_face;
        // 水体桥面（R318 WATERWIRE：地形面在场即装配；无水角/缺行=空槽如实锚行）。
        self.water_face = match (terrain_face.as_ref(), self.terrain_assets.as_mut()) {
            (Some(t), Some(flow)) => {
                let f = build_water_face(t, &mut |p| flow.read_asset(p));
                println!("{}", f.anchor);
                Some(f)
            }
            _ => None,
        };
    }

    pub(super) fn step_4_geoset_face(&mut self) {
        let water_height = self.water_face.as_ref().and_then(|face| face.layer_height);
        let terrain_face = &self.terrain_face;
        self.geoset_face = match (terrain_face.as_ref(), self.terrain_assets.as_mut()) {
            (Some(t), Some(flow)) => match build_geoset_cpu(t, water_height, &mut |p| flow.read_asset(p)) {
                Ok(f) => {
                    println!(
                        "SCENE-GEOSET blocks={} slots={} emissions={} ground_textures={} cells={}x{} p={} rebuild=refs{},nonE{} declared=special{},flagsW>H,p64,letter-path,cap15",
                        f.geoset.blocks.len(),
                        f.geoset.slots.len(),
                        f.geoset.emissions.len(),
                        f.payloads.len(),
                        f.geoset.cell_cols,
                        f.geoset.cell_rows,
                        f.geoset.p,
                        f.rebuild_refs,
                        f.rebuild_corners,
                        f.geoset.special_cell_count,
                    );
                    Some(f)
                }
                Err(e) => {
                    println!("SCENE-GEOSET-UNRESOLVED reason={e}");
                    None
                }
            },
            (None, _) => {
                println!("SCENE-GEOSET-UNRESOLVED reason=no-terrain-face");
                None
            }
            (_, None) => {
                println!("SCENE-GEOSET-UNRESOLVED reason=no-asset-flow");
                None
            }
        };
    }

    pub(super) fn step_5_cliff_and_splat(&mut self) {
        let terrain_face = &self.terrain_face;
        // 2.5d cliff 过渡/水面斜坡模型装载链＋装配审计（w44④；E-0300 增补二 H/五 R·S/
        //     六 Q/七 T×E-0235 对账消费）：只到「请求名＋池内解析产物＋模型对象侧契约」；
        //     放置·变换·吸附·发射序自 w44⑥ 起由 2.5e（SCENE-CLIFFBAND 行）承载。
        {
            let outcome = match (terrain_face.as_ref(), self.terrain_assets.as_mut()) {
                (Some(t), Some(flow)) => {
                    build_cliff_model_audit(t, &mut |p| flow.read_asset(p)).map(|a| a.line())
                }
                (None, _) => Err("no-terrain-face".to_string()),
                (_, None) => Err("no-asset-flow".to_string()),
            };
            match outcome {
                Ok(line) => println!("SCENE-CLIFFMODEL {line}"),
                Err(reason) => println!("SCENE-CLIFFMODEL-UNRESOLVED reason={reason}"),
            }
        }
        // 2.5e cliff 带（H/L 码路）／字母码路带的放置·变换·吸附·发射序审计（w44⑥；E-0300
        //     增补八 E 节 1–8；w44⑧ 增补九 F 节扩列）：条目→放置→变换→吸附→类型纹理→设备调用
        //     边界上的发射序。主体接入地形绘制，ShadowProjection 仍只输出审计。
        {
            let outcome = match (terrain_face.as_ref(), self.terrain_assets.as_mut()) {
                (Some(t), Some(flow)) => build_cliff_band_audit(
                    t,
                    &mut |p| flow.read_asset(p),
                    self.geoset_face.as_mut(),
                ),
                (None, _) => Err("no-terrain-face".to_string()),
                (_, None) => Err("no-asset-flow".to_string()),
            };
            match outcome {
                Ok(line) => println!("SCENE-CLIFFBAND {line}"),
                Err(reason) => println!("SCENE-CLIFFBAND-UNRESOLVED reason={reason}"),
            }
        }
        // 2.5f splat 条带桥面（E-0300 增补十六 §D/§E 消费·SPLAT-W5b）：w3e→角记录→
        //     渲染网格（角高=FUN_6f727a80(rec,7)、x_min/y_min=w3e 头两 f32）；SCENE-
        //     SPLATGRID 行=真档机械锚（与增补十六 §E 四图锚同式对拍面）。结构化失败
        //     行显式降级（条带池照常装配=空网格域）。
        let splat_face = match terrain_face.as_ref() {
            Some(t) => match build_splat_strip_face(t) {
                Ok(f) => {
                    println!("SCENE-SPLATGRID {}", f.anchor_line);
                    Some(f)
                }
                Err(e) => {
                    println!("SCENE-SPLATGRID-UNRESOLVED reason={e}");
                    None
                }
            },
            None => {
                println!("SCENE-SPLATGRID-UNRESOLVED reason=no-terrain-face");
                None
            }
        };
        self.terrain_assets = None;
        self.splat_face = splat_face;
    }
}
