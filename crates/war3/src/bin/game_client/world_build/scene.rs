//! 场景实体定义域、帧驱动器和世界场景装配。

use std::num::NonZeroUsize;
use std::path::Path;

use war3::entity_store::DooFamilyBands;
use war3::frame_driver::FrameDriver;
use war3::objdb::{EffectChain, UnitObjDb};
use war3::render::entity_model_source::{DestructableModelTable, DoodadModelTable, UnitModelTable};
use war3::render::world_scene::WorldScene;
use war3::world_entry::WorldEntryChain;

use super::super::client_host::ClientHost;
use super::super::jass_gate_from_source;
use super::super::local_match::SESSION_SLOT;
use super::WorldAssemblyStepper;

impl WorldAssemblyStepper {
    pub(super) fn step_6_scene_domains(&mut self) {
        let root = &self.root;
        // 2.6 场景实体面输入（E-0249 面① 消费·2026-11-18 场景实体驱动链刀）：
        //     对象库+族带=prelude 定义域输入（结构化失败=场景缺席降级 HUD-only，
        //     既有降级口径；固定示例模型 PROVEN_MODEL_MPQ_PATH 承载就此退役——
        //     评估 A 面「场景非世界实体驱动」替代项撤除）。
        let scene_domains = match EffectChain::open(&root) {
            Ok(mut chain) => match (
                // 六带逐档地图覆盖装载（SELINFO-PORTRAIT-W：DotA 语料包自嵌
                // 全量数据档〔UnitBalance 603,499B/UnitUI 759,625B 真档读数〕
                // ——自定义行仅地图档在档；`unitui_for_map` 先例推广）。
                UnitObjDb::load_effective(&mut chain, Some(Path::new(&self.map))),
                DooFamilyBands::load(&mut chain),
            ) {
                (Ok(db), Ok(families)) => {
                    if self
                        .session
                        .as_ref()
                        .and_then(|s| s.object_data().loaded(".w3b"))
                        .is_some()
                    {
                        self.destructable_meta = chain
                            .read_effective(br"Units\DestructableMetaData.slk")
                            .and_then(|hit| {
                                war3::objdb::MetaTable::load(
                                    r"Units\DestructableMetaData",
                                    hit.winner,
                                    &hit.bytes,
                                )
                                .ok()
                            });
                    }
                    if self
                        .session
                        .as_ref()
                        .and_then(|s| s.object_data().loaded(".w3d"))
                        .is_some()
                    {
                        self.doodad_meta = chain
                            .read_effective(br"Doodads\DoodadMetaData.slk")
                            .and_then(|hit| {
                                war3::objdb::StdBand::load(
                                    r"Doodads\DoodadMetaData",
                                    hit.winner,
                                    &hit.bytes,
                                )
                                .ok()
                            });
                    }
                    Some((db, families))
                }
                _ => {
                    println!("SCENE-ENTITIES-FAILED stage=domains fallback=HUD-only");
                    None
                }
            },
            Err(e) => {
                println!("SCENE-ENTITIES-FAILED stage=chain reason={e} fallback=HUD-only");
                None
            }
        };
        self.scene_domains = scene_domains;
    }

    pub(super) fn step_7_world_scene(&mut self) {
        let args = &self.args;
        let players = self.players;
        let local_player_slot = self.local_player_slot();
        let session_slot = self
            .local_match
            .as_ref()
            .map_or(args.local_slot, |_| SESSION_SLOT);
        let session = self.session.take().expect("stage 0 已建 session");
        let hud = self.hud.as_mut().expect("stage 1 已建 hud");
        let terrain_face = &self.terrain_face;
        let scene_domains = self.scene_domains.take();

        // 3. 世界入口链+帧驱动器（采纳已装载会话；槽数=显式输入，未决⑧语境）。
        let slots_arg = if args.slots == 0 {
            players.max(1)
        } else {
            args.slots
        };
        let slots = NonZeroUsize::new(slots_arg).expect("slots>=1");
        let jass_source = session.script_runtime().source().cloned();
        let session_gate = jass_gate_from_source(jass_source.as_ref(), args.jass_gate_closed);
        println!(
            "JASS-GATE state={} ok={} slots={slots} local_slot={local_player_slot}",
            session_gate.1, session_gate.0
        );
        let mut chain = WorldEntryChain::new(session, slots, session_slot);
        chain.set_script_local_player_slot(local_player_slot);
        let mut driver = FrameDriver::new(
            chain,
            ClientHost {
                jass_gate: session_gate.0,
                rate_tier: args.rate_tier,
                credit_grants: args.credit,
                game_ticks_pumped: 0,
                hud_refreshes: 0,
                timer_clock: args.timer_clock,
                now_sec: 0.0,
                local_game_ready: Default::default(),
            },
        );

        // E-0336：main 创建单位时已需能力 code，与命令卡共用同一份生效库。
        super::super::command_card::install_ability_tables(
            driver.chain_mut(),
            &self.root,
            &self.map,
        );

        // 3.0 世界前置快照+场景实体物化（E-0249 面①×E-0229×E-0253 消费）：
        //     doo 放置面两段门→destructable 变体拼名→唯一模型装载（读档=HUD
        //     同一生效链）。模型装载失败=审计软记录（不白垫不冒充）；脚本单位
        //     面=帧循环内差分更新（run_* 路径）。
        let world_scene = scene_domains.and_then(|(db, families)| {
        let mut table = DestructableModelTable::from_band(families.destructable_band());
        if let (Some(map), Some(meta)) = (
            driver.chain().session().object_data().loaded(".w3b"),
            self.destructable_meta.take(),
        ) {
            table.bind_map_colors(map, &meta);
        }
        let mut doodad_table = DoodadModelTable::from_band(families.doodad_band());
        if let (Some(map), Some(meta)) = (
            driver.chain().session().object_data().loaded(".w3d"),
            self.doodad_meta.take(),
        ) {
            doodad_table.bind_map_models(map, &meta);
        }
        // 单位模型源=UnitObjDb UnitUI 带（E-0281 e0"file"）；地形 z=装配期
        // terrain_face 结构层物化（v≥11 原点双 float——E-0249 面②）。
        let map_path = driver.chain().session().saved_game().map_or(self.map.as_str(), |save| {
            save.install.map_path_installed.as_str()
        });
        // 第 6 步已按 self.map 装载生效表。仅存档指向另一张地图时重新查表。
        let db = std::sync::Arc::new(db);
        let unitui = if map_path == self.map {
            db.unitui_band().map(std::borrow::Cow::Borrowed)
        } else {
            match db.unitui_for_map(Path::new(map_path)) {
                Ok(band) => band,
                Err(e) => {
                    println!("SCENE-ENTITIES-FAILED stage=map-unitui reason={e} fallback=HUD-only");
                    return None;
                }
            }
        };
        let unit_table = unitui.as_deref().map(UnitModelTable::from_band);
        let mut map_assets = match war3::mapload::MapArchive::open(Path::new(map_path)) {
            Ok(archive) => Some(archive),
            Err(error) => {
                println!("SCENE-MAP-ASSETS-FAILED map={map_path:?} error={error}");
                None
            }
        };
        driver.chain_mut().set_unit_obj_db(db.clone());
        let chain = driver.chain_mut();
        chain.assemble_prelude(db.as_ref(), &families);
        if let Some(terrain) = terrain_face {
            chain.install_structure_shadows(&terrain.shadow_pixels, map_assets.as_mut(), |p| {
                hud.read_texture_bytes(p)
            });
        }
        let prelude = chain.prelude().expect("prelude assembled");
        let terrain_z = terrain_face
            .as_ref()
            .and_then(|t| war3::render::world_scene::TerrainZModel::from_terrain_data(&t.data));
        let mut scene = match (unit_table, terrain_z) {
            (Some(units), z) => WorldScene::from_prelude_with_map(
                prelude,
                &table,
                &doodad_table,
                &units,
                z,
                map_assets,
                |p| hud.read_texture_bytes(p),
            ),
            // UnitUI 带缺席=单位域装载失败（场景降级=HUD-only 契约同源）。
            (None, _) => {
                println!("SCENE-ENTITIES-FAILED stage=unitui fallback=HUD-only");
                return None;
            }
        };
        scene.set_team_input(12);
        if let Some(init) = driver.chain().unit_init_table() {
            scene.bind_unit_forms(init);
        }
        let stats = scene.stats();
        let audit = scene.audit();
        println!(
            "SCENE-ENTITIES placed={} instances={} models={}/{} drawable={} doodad={} mapobj={} script_units={} dead={} rand={} oob={} loadfail={} camera={}",
            audit.doo_placed,
            stats.instances,
            stats.models_loaded,
            stats.model_keys,
            stats.drawable,
            audit.doodad_domain,
            audit.map_object_domain,
            audit.script_unit_domain,
            audit.dead_state,
            audit.random_variant,
            audit.variant_out_of_range,
            audit.model_load_failed,
            if scene.scene_camera().is_some_and(|(_, c)| c) {
                "CAMS0"
            } else if scene.scene_camera().is_some() {
                "fallback"
            } else {
                "none"
            },
        );
        Some(scene)
    });
        self.driver = Some(driver);
        self.world_scene = world_scene;
        self.session_gate = session_gate;
    }
}
