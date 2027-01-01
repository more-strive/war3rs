mod dota_identity {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/common/dota_identity.rs"
    ));
}
use dota_identity::DOTA_SHA256;

fn assert_dota_identity(map: &Path) {
    let hash = sha256_file(map).unwrap();
    assert!(DOTA_SHA256.contains(&hash.as_str()), "DotA SHA-256: {hash}");
}

include!("../menu_sale.rs");
include!("../local_ready_tests.rs");

#[path = "../minimal_local_map_tests.rs"]
mod minimal_local_map_tests;
use war3::game_session::{PlayRequest, PLAY_REQUEST_GATE_BIT};
use war3::loader::installroot::sha256_file;
use war3::menuflow::PlayHandoff;

use super::*;

/// Assemble the world before injecting synthetic session records or player slots.
fn launch_without_local_session(
    args: &Args,
    root: &Path,
    map: &str,
    handoff: Option<PlayHandoff>,
    hosted_window: bool,
) -> Result<WorldLaunch, i32> {
    let mut stepper = WorldAssemblyStepper::new(
        args.clone(), root.to_path_buf(), map.to_owned(), handoff, hosted_window,
    );
    stepper.step()?;
    stepper.local_match = None;
    finish_synchronous(stepper)
}

fn assert_cliff_textures(ground: &GeosetFaceCpu) {
    // E-0231a 6f76ee40、E-0130：检查实际发给 GPU 的两种地形集贴图。
    for (name, expected) in [
        (
            "Cliff0",
            "78582602ad624ad15a536b12a5247930b678f686a4bb90b48c1ff1f73369b554",
        ),
        (
            "Cliff1",
            "299c166fdfc6796d5d40aca04bcb084a83a29c785da97b2882a6b9bfe8f01ebd",
        ),
    ] {
        let path = format!(r"ReplaceableTextures\Cliff\{name}.blp");
        let texture = ground
            .payloads
            .iter()
            .find(|p| p.blp_path.eq_ignore_ascii_case(&path))
            .expect("cliff material");
        let mut hash = war3::loader::installroot::Sha256::new();
        hash.update(&texture.rgba);
        assert_eq!(
            war3::loader::installroot::hex_lower(&hash.finalize()),
            expected,
            "{path}"
        );
    }
}

#[test]
fn dota_scene_entry_parity() {
    use war3::render::world_scene::InstanceDomain;
    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    let root = corpus.join("WarcraftIIIFrozenThrone");
    let map = corpus.join("DotA v6.83d.w3x");
    if install_root_missing(&root).is_some() || !map.is_file() {
        assert_ne!(
            std::env::var("WAR3_REQUIRE_DOTA_CORPUS").as_deref(),
            Ok("1")
        );
        eprintln!("skip-with-reason: missing DotA corpus");
        return;
    }
    let sample = |local_slot, menu: bool| {
        let handoff = menu.then(|| PlayHandoff {
            request: PlayRequest {
                map_path: map.clone(),
                flags: PLAY_REQUEST_GATE_BIT,
                game_type_flags: 0,
            },
            adv_flags: 0,
            multiplayer: false,
        });
        let args = Args {
            local_slot,
            ..Args::default()
        };
        let mut launch =
            launch_without_local_session(&args, &root, map.to_str().unwrap(), handoff, true)
                .expect("DotA launch");
        let ground = launch.geoset_face.as_ref().expect("terrain");
        assert_cliff_textures(ground);
        let chain = launch.driver.chain_mut();
        chain.set_camera_ground_z(ground.ground_z.clone());
        chain.camera_step_dt(0.0);
        let cam = chain.camera_state().unwrap();
        let normal = super::super::game_camera::from_state(cam, 800.0, 600.0);
        let wide = super::super::game_camera::from_state(cam, 1280.0, 720.0);
        assert_eq!(normal.view, wide.view);
        assert_ne!(normal.proj, wide.proj);
        let snapshot = chain.world_state();
        let mut scene = launch.world_scene.expect("scene");
        scene.update_script_units(&snapshot.script_units, |path| {
            launch.hud.read_texture_bytes(path)
        });
        let imported_path = "war3mapImported\\final_export.mdx";
        let imported = scene
            .models()
            .iter()
            .find(|model| model.path.eq_ignore_ascii_case(imported_path))
            .and_then(|model| model.face.as_ref())
            .expect("map import reaches model assembly");
        let glow_path = "SharedModels\\TeamGlow00.tga";
        let glow = imported
            .mesh
            .texture_paths
            .iter()
            .position(|path| path.eq_ignore_ascii_case(glow_path))
            .expect("imported model retains named glow slot");
        assert!(!imported
            .tex_failed
            .iter()
            .any(|path| path.eq_ignore_ascii_case(glow_path)));
        let payload = &imported.textures[glow];
        assert!(payload.width > 1 && payload.height > 1);
        let mut counts = [0usize; 4];
        for (id, _, _) in scene.draw_instances() {
            let i = match scene.instances()[id].domain {
                InstanceDomain::DooDestructable => 0,
                InstanceDomain::DooDoodad => 1,
                InstanceDomain::DooMapObject => 2,
                InstanceDomain::ScriptUnit => 3,
                InstanceDomain::GroundEffect => continue,
            };
            counts[i] += 1;
        }
        eprintln!(
            "slot={local_slot} menu={menu} target={:?} draws={counts:?}",
            normal.scene.at
        );
        assert!(counts[0] > 0 && counts[1] > 0 && counts[3] > 0);
        assert_eq!(counts[2], 266, "继承与指定模型的地图装饰");
        (normal.scene.at, normal.view_proj, wide.view_proj, counts)
    };
    let targets = [1, 7].map(|slot| {
        let direct = sample(slot, false);
        assert_eq!(direct, sample(slot, true), "slot {slot}");
        direct.0
    });
    // E-0323 OPENING-A：config 将槽 1、7 分配给同坐标的起点 0、5。
    assert_eq!(targets[0], targets[1]);
}

fn check_console(launch: &mut WorldLaunch, skin: &str) {
    let prefix = format!("ui\\console\\{skin}\\{skin}uitile");
    // 五分辨率（CONSOLE-FINAL-AUDIT-W 2026-12-22 增补 1024×768＝4:3 恒等
    // 定标档）：真路径 first_frame→append_map→cache.refresh→纹理解码
    // dims 门逐档实跑。
    for (width, height) in [(1920, 1080), (1024, 768), (800, 600)] {
        launch.hud.resize_viewport(width, height);
        let (mut list, stats) = launch.hud.first_frame();
        let count = list.quads.len();
        launch.hud_cache.append_map(&launch.hud, &mut list);
        assert_eq!(list.quads.len(), count + 1);
        let tile = &list.quads[count];
        let [l, t, r, b] = tile.dst;
        let hit = |p| launch.hud_cache.map_uv(&launch.hud, p);
        let center = [(l + r) / 2., (t + b) / 2.];
        assert_eq!(hit([l, t]), Some([0., 1.]));
        assert_eq!(hit([r, b]), Some([1., 0.]));
        for (point, expected) in [
            (center, [0.5, 0.5]),
            ([l + (r - l) * 0.25, t + (b - t) * 0.75], [0.25, 0.25]),
        ] {
            let [u, v] = hit(point).unwrap();
            assert!((u - expected[0]).abs() < 1e-6 && (v - expected[1]).abs() < 1e-6);
        }
        for p in [[l - 1., t], [r + 1., b], [l, t - 1.], [r, b + 1.]] {
            assert_eq!(hit(p), None);
        }
        assert_eq!(HudTextureCache::default().map_uv(&launch.hud, center), None);
        let x = width as f32 / 800.;
        let y = height as f32 / 600.;
        for (got, want) in tile
            .dst
            .into_iter()
            .zip([9.375 * x, 455. * y, 148.75 * x, 593.125 * y])
        {
            assert!((got - want).abs() < 0.01, "{:?}", tile.dst);
        }
        launch.hud_cache.refresh(&mut launch.hud, &list);
        let (w, h, data) = &launch.hud_cache.entries[tile.texture as usize];
        assert!(*w > 1 && *h > 1 && data.len() == (*w * *h * 4) as usize);

        assert!(stats.missing_textures.is_empty(), "{stats:?}");
        let mut tiles: Vec<_> = list
            .quads
            .iter()
            .filter(|q| {
                list.textures[q.texture as usize]
                    .to_ascii_lowercase()
                    .starts_with(&prefix)
                    && (q.dst[3] - height as f32).abs() < 0.01
            })
            .map(|q| q.dst)
            .collect();
        tiles.sort_by(|a, b| a[0].total_cmp(&b[0]));
        assert_eq!(tiles.len(), 4, "{skin}: {tiles:?} {:?}", list.textures);
        let mut edge = 0.0;
        for rect in &tiles {
            assert!(
                (rect[0] - edge).abs() < 0.01 && rect[2] > rect[0],
                "{skin}: {tiles:?}"
            );
            edge = rect[2];
        }
        assert!((edge - width as f32).abs() < 0.01, "{skin}: {tiles:?}");
    }
}

#[test]
fn dota_menu_play_submits_twelve_taverns_to_the_scene() {
    use war3::jass::slot_kind;
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};
    use war3::world_runtime::unit_attrs::unit_flags_5c;

    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    let root = corpus.join("WarcraftIIIFrozenThrone");
    let map = corpus.join("DotA v6.83d.w3x");
    if let Some(missing) =
        install_root_missing(&root).or_else(|| (!map.is_file()).then(|| map.display().to_string()))
    {
        assert!(
            std::env::var_os("WAR3_REQUIRE_DOTA_CORPUS").as_deref()
                != Some(std::ffi::OsStr::new("1")),
            "missing DotA corpus: {}",
            missing
        );
        eprintln!("skip-with-reason: missing {missing}");
        return;
    }
    assert_dota_identity(&map);
    let handoff = PlayHandoff {
        request: PlayRequest {
            map_path: map.clone(),
            flags: PLAY_REQUEST_GATE_BIT,
            game_type_flags: 0,
        },
        adv_flags: 0,
        multiplayer: false,
    };
    // 走 phase::advance_menu 真正消费的逐步入口，避免同步包装补装数据掩盖漏接。
    let mut stepper = WorldAssemblyStepper::new(
        Args::default(),
        root,
        map.to_str().unwrap().to_owned(),
        Some(handoff),
        true,
    );
    let mut launch = loop {
        if let WorldAssemblyStep::Ready(world) = stepper.step().expect("menu Play") {
            break world;
        }
    };
    let fog = launch.driver.chain().minimap_fog_grid().expect("map fog");
    assert_eq!((fog.width, fog.height, fog.stride), (128, 128, 128));
    assert_eq!((fog.origin_x, fog.origin_y), (-8192.0, -8192.0));
    assert_eq!((fog.inv_cell_x, fog.inv_cell_y), (1.0 / 128.0, 1.0 / 128.0));
    assert_eq!(fog.world_to_cell(8191.0, 8191.0), (127, 127));
    for (id, name) in [
        (b"n008", b"BuildingShadowSmall".as_slice()),
        (b"e00R", b"ShadowAncientProtector"),
        (b"u00M", b"ShadowZiggurat"),
    ] {
        assert_eq!(
            launch.driver.chain().structure_shadow_type_fields(id),
            (true, Some(name))
        );
        let core = &launch.driver.chain_mut().script_exec_mut().unwrap().core;
        let mut units = core
            .units()
            .values()
            .filter(|unit| unit.unit_id.to_be_bytes() == *id)
            .peekable();
        assert!(
            units.peek().is_some(),
            "expected a placed unit of type {id:?}"
        );
        for unit in units {
            assert_ne!(unit.flags_5c & unit_flags_5c::STRUCTURE, 0, "{id:?}");
            assert_eq!(
                unit.flags_5c & unit_flags_5c::ROOTED != 0,
                id == b"e00R",
                "{id:?}"
            );
        }
    }
    assert_eq!(
        launch.driver.chain().structure_shadow_type_fields(b"hfoo"),
        (false, None)
    );
    let shadow = &stepper
        .terrain_face
        .as_ref()
        .expect("terrain face")
        .shadow_pixels;
    assert!(shadow.loaded());
    assert_eq!(shadow.dimensions(), (512, 512));
    assert_eq!(
        shadow
            .bytes()
            .iter()
            .filter(|&&pixel| pixel & 1 != 0)
            .count(),
        21792,
    );
    let active_shadow = launch.driver.chain().structure_shadow_pixels().unwrap();
    assert_eq!(active_shadow.dimensions(), shadow.dimensions());
    assert!(active_shadow
        .bytes()
        .iter()
        .zip(shadow.bytes())
        .all(|(active, base)| (active ^ base) & 0x11 == 0));
    assert!(active_shadow.bytes().iter().any(|pixel| pixel & 0x0e != 0));
    check_console(&mut launch, "nightelf");
    let snapshot = launch.driver.chain().world_state();
    let ground = launch.geoset_face.as_ref().expect("terrain draw list");
    let last_ground_slot = ground
        .geoset
        .blocks
        .iter()
        .flat_map(|b| std::iter::once(b.slot).chain(b.entries.iter().map(|e| e.slot)))
        .max()
        .unwrap();
    let cliffs: Vec<_> = ground
        .geoset
        .emissions
        .iter()
        .filter(|e| e.slot > last_ground_slot)
        .collect();
    assert_eq!(cliffs.len(), 2233, "E-0300 DotA cliff face audit count");
    assert!(cliffs.iter().all(|e| e.fmt == 2 && e.index_count > 0));
    // 特殊格谓词（FUN_6f72d060 四路真算，E-0300 增补十 E／十一 B）：
    // DotA 2312 格不入地面游程带（崖/斜坡格），cliff 带模型单独呈现。
    assert_eq!(
        ground.geoset.special_cell_count, 2312,
        "DotA special cells excluded from ground geoset"
    );
    if let Some(geoset) = &launch.geoset_face {
        launch
            .driver
            .chain_mut()
            .set_camera_ground_z(geoset.ground_z.clone());
    }
    launch.driver.chain_mut().camera_step_dt(0.0);
    let camera = launch.driver.chain().camera_state().unwrap();
    assert_eq!(camera.target_position()[..2], [-6990.0, 6840.0]);
    let m = super::super::game_camera::from_state(camera, 800.0, 600.0).view_proj;
    super::super::command_card::check_tavern_cards(&mut launch, &m, &snapshot);
    let mut scene = launch.world_scene.expect("world scene");
    let lane = launch.driver.chain_mut().script_exec_mut().unwrap();
    let mut daynight = lane.core.fx_env().daynight.clone();
    assert_eq!(
        (daynight.light.blend_mul_398, daynight.light.blend_div_39c),
        (60.0, 24.0)
    );
    let terrain_path = daynight.light.day_slot.as_ref().unwrap().path.clone();
    let unit_path = &daynight.light.night_slot.as_ref().unwrap().path;
    assert!(terrain_path.ends_with("DNCFelwoodTerrain.mdl"));
    assert!(unit_path.ends_with("DNCFelwoodUnit.mdl"));
    // Felwood Stand [333,60333). The midnight color key is BGR in the MDX.
    daynight.time_of_day = 0.0;
    scene.sync_daynight_lights(&daynight, |p| launch.hud.read_bytes(p));
    assert_eq!(
        scene.daynight_light_errors().collect::<Vec<_>>(),
        Vec::<&str>::new()
    );
    let [midnight] = scene.terrain_lights().unwrap() else {
        panic!("terrain light count")
    };
    let midnight = *midnight;
    let [unit_midnight] = scene.unit_lights().unwrap() else {
        panic!("unit light count")
    };
    assert_eq!(midnight.diffuse, [60. / 255., 168. / 255., 151. / 255.]);
    assert_eq!(midnight.ambient_scale, 0.25);
    assert_eq!(unit_midnight.ambient_scale, 0.4);

    for hour in [6.25, 12.0] {
        daynight.time_of_day = hour;
        scene.sync_daynight_lights(&daynight, |p| panic!("unexpected reload {p}"));
        let terrain_light = scene.terrain_lights().unwrap()[0];
        let unit_light = scene.unit_lights().unwrap()[0];
        assert_eq!(terrain_light.diffuse, [253. / 255.; 3]);
        assert_eq!(terrain_light.ambient, unit_light.ambient);
        assert_ne!(terrain_light.ambient, midnight.ambient);
        assert_eq!(
            (terrain_light.ambient_scale, unit_light.ambient_scale),
            (0.25, 0.4)
        );
    }
    daynight.time_of_day = 24.0;
    daynight.set_day_night_models(Some(&terrain_path), None);
    let mut reloaded = Vec::new();
    scene.sync_daynight_lights(&daynight, |p| {
        reloaded.push(p.to_owned());
        launch.hud.read_bytes(p)
    });
    assert_eq!(reloaded, [terrain_path.replace(".mdl", ".mdx")]);
    assert_eq!(scene.terrain_lights().unwrap(), [midnight]);

    let count_tinted = |obj: [u8; 4], rgb: Option<[u8; 3]>| {
        scene
            .draw_instances()
            .filter(|&(instance, model, _)| {
                scene.instances()[instance].obj_id == obj && scene.models()[model].tint == rgb
            })
            .count()
    };
    assert_eq!(count_tinted(*b"ATtr", Some([190; 3])), 2061);
    assert_eq!(count_tinted(*b"D00B", Some([60; 3])), 227);
    // All three D009 variations share the overridden Faerie Fire model path.
    assert_eq!(count_tinted(*b"D009", None), 7);
    assert_eq!(count_tinted(*b"D009", Some([0, 255, 0])), 6);
    assert_eq!(count_tinted(*b"D009", Some([0, 0, 255])), 4);
    assert!(scene.models().iter().any(|tinted| {
        tinted.tint == Some([60; 3])
            && scene
                .models()
                .iter()
                .any(|plain| plain.path == tinted.path && plain.tint.is_none())
    }));
    scene.update_script_units(&snapshot.script_units, |path| {
        launch.hud.read_texture_bytes(path)
    });
    let mut placements: Vec<_> = scene
        .draw_instances()
        .filter_map(|(instance, model, transform)| {
            let path = &scene.models()[model].path;
            path.eq_ignore_ascii_case(r"buildings\other\Tavern\Tavern.mdx")
                .then(|| {
                    let [x, y, z] = transform.translation;
                    let clip =
                        [0, 1, 2, 3].map(|i| m[i] * x + m[i + 4] * y + m[i + 8] * z + m[i + 12]);
                    let [cx, cy, cz, w] = clip;
                    assert!(
                        w > 0.0 && cx.abs() <= w && cy.abs() <= w && 0.0 <= cz && cz <= w,
                        "tavern origin {x},{y},{z} outside opening frustum: {clip:?}"
                    );
                    assert_eq!(transform.scale, [0.7; 3], "UnitUI modelScale");
                    let team = scene.instances()[instance].team.expect("tavern color");
                    (x as i32, y as i32, team)
                })
        })
        .collect();
    placements.sort_unstable();
    let expected: Vec<_> = [-7360, -7168, -6848, -6656]
        .into_iter()
        .flat_map(|x| {
            let colors = if x < -7000 { [1, 6, 0] } else { [9, 10, 11] };
            [6464, 6784, 7104]
                .into_iter()
                .zip(colors)
                .map(move |(y, team)| (x, y, team))
        })
        .collect();
    assert_eq!(
        placements, expected,
        "E-0323 OPENING-A B, actual drawable tavern placements and team colors"
    );

    let cover_index = |list: &war3::render::frameui::DrawList| {
        list.textures.iter().position(|path| {
            path.to_ascii_lowercase()
                .ends_with("uitile-inventorycover.blp")
        })
    };
    // 开局选集＝本地槽能量圈（E-0328 初始选择；可选旗创建期供给＝产品
    // 缺省承载〔R525 落码·E-0278 R529 定谳④勘正后重述＝引擎创建链尾站
    // no-op·真供给沿留⑤〕，`SelectUnit` 过门，main 一清一加入表并投影）。
    // 空选遮盖断言改用显式清空快照（引擎空点清选的等价输入，非引擎运行
    // 态断言）。
    assert_eq!(
        snapshot.selection.len(),
        1,
        "DotA opening selection＝本地槽能量圈（可选旗创建期供给）"
    );
    assert!(snapshot.selection_from_script, "开局选集来自脚本选表");
    let mut empty_snapshot = snapshot.clone();
    empty_snapshot.selection.clear();
    empty_snapshot.selection_from_script = false;
    launch.hud.apply_world(&empty_snapshot, None);
    let (empty, stats) = launch.hud.first_frame();
    assert!(stats.missing_textures.is_empty(), "{stats:?}");
    let texture = cover_index(&empty).expect("resolved empty selection cover");
    let cover = empty
        .quads
        .iter()
        .find(|quad| quad.texture as usize == texture)
        .expect("empty selection cover quad");
    for (actual, expected) in cover.dst.into_iter().zip([472.0, 425.0, 600.0, 600.0]) {
        assert!((actual - expected).abs() < 0.001, "{:?}", cover.dst);
    }
    assert_eq!(cover.uv, [0.31640625, 0.0, 1.0, 1.0]);

    let mut selected = empty_snapshot.clone();
    let tavern = snapshot
        .script_units
        .units
        .iter()
        .find(|unit| unit.obj_id == *b"n008")
        .expect("map tavern");
    selected.selection.push(tavern.entity);
    selected.selection_from_script = true;
    launch.hud.apply_world(&selected, None);
    assert!(cover_index(&launch.hud.first_frame().0).is_none());

    launch.hud.apply_world(&empty_snapshot, None);
    let (cleared, _) = launch.hud.first_frame();
    assert_eq!(cover_index(&cleared), Some(texture));

    let mut recolored = snapshot.script_units.clone();
    recolored
        .units
        .iter_mut()
        .find(|unit| unit.entity == tavern.entity)
        .unwrap()
        .team_color = Some(9);
    let instance = scene.instance_of(tavern.entity).unwrap();
    let model_before = scene.instances()[instance].model.unwrap();
    let diff = scene.update_script_units(&recolored, |path| launch.hud.read_texture_bytes(path));
    let recolored = &scene.instances()[instance];
    assert_eq!(diff.moved, 0);
    assert_eq!(recolored.team, Some(9));
    assert_ne!(recolored.model, Some(model_before));

    let chain = launch.driver.chain_mut();
    let fog = &mut chain
        .script_exec_mut()
        .unwrap()
        .core
        .camera_fog_mut()
        .fog_map;
    fog.reset_planes(0, 1);
    chain.install_script_lane(Vec::new(), Vec::new()).unwrap();
    assert_eq!(
        chain.structure_shadow_pixels().unwrap().bytes(),
        shadow.bytes()
    );
    let fog = chain.minimap_fog_grid().unwrap();
    assert_eq!((fog.width, fog.height, fog.stride), (128, 128, 128));
    assert!(fog.masked_plane.iter().all(|&value| value == 0xffff));
    assert!(fog.visible_plane.iter().all(|&value| value == 0));
    let integer = |value| Slot {
        kind: slot_kind::INTEGER,
        value,
    };
    let zero = Slot {
        kind: slot_kind::REAL,
        value: 0,
    };
    let player = chain
        .script_exec_mut()
        .unwrap()
        .core
        .try_call("Player", &[integer(0)])
        .unwrap();
    for (id, structure, rooted, expected_samples) in [
        (b"n008", 1, false, 24),
        (b"e00R", 1, true, 46),
        (b"u00M", 1, false, 57),
        (b"hfoo", 0, false, 0),
        (b"zZZZ", 0, false, 0),
    ] {
        let before = chain.structure_shadow_pixels().unwrap().bytes().to_vec();
        let core = &mut chain.script_exec_mut().unwrap().core;
        let unit = core
            .try_call(
                "CreateUnit",
                &[player, integer(i32::from_be_bytes(*id)), zero, zero, zero],
            )
            .unwrap();
        assert_eq!(
            core.units()[&unit.value].flags_5c & unit_flags_5c::ROOTED != 0,
            rooted,
            "{id:?}"
        );
        let actual = core.try_call("IsUnitType", &[unit, integer(2)]).unwrap();
        assert_eq!(actual.value, structure, "{id:?}");
        let overlapping_unit = if id == b"n008" {
            let loc = core.try_call("Location", &[zero, zero]).unwrap();
            Some(
                core.try_call(
                    "CreateUnitAtLoc",
                    &[player, integer(i32::from_be_bytes(*id)), loc, zero],
                )
                .unwrap(),
            )
        } else {
            None
        };
        let copies = 1 + u8::from(overlapping_unit.is_some());
        let after = chain.structure_shadow_pixels().unwrap().bytes();
        let mut changed = 0;
        for (&old, &new) in before.iter().zip(after) {
            if old != new {
                assert_eq!(old & 0x11, new & 0x11);
                assert_eq!((new >> 1) & 7, ((old >> 1) & 7) + copies);
                changed += 1;
            }
        }
        assert_eq!(changed, expected_samples, "{id:?}");
        let shown = after.to_vec();
        let visibility = |show| Slot {
            kind: slot_kind::BOOLEAN,
            value: i32::from(show),
        };
        let mut hidden_shadow = None;
        match id {
            b"n008" => {
                for show in [false, false, true, true, false] {
                    chain
                        .script_exec_mut()
                        .unwrap()
                        .core
                        .try_call("ShowUnit", &[unit, visibility(show)])
                        .unwrap();
                    let pixels = chain.structure_shadow_pixels().unwrap().bytes();
                    if show {
                        assert_eq!(pixels, shown);
                    } else if let Some(hidden) = &hidden_shadow {
                        assert_eq!(pixels, hidden);
                    } else {
                        let mut count = 0;
                        for (&old, &new) in before.iter().zip(pixels) {
                            if old != new {
                                assert_eq!(old & 0x11, new & 0x11);
                                assert_eq!((new >> 1) & 7, ((old >> 1) & 7) + 1);
                                count += 1;
                            }
                        }
                        assert_eq!(count, 24);
                        hidden_shadow = Some(pixels.to_vec());
                    }
                }
            }
            b"u00M" | b"hfoo" => {
                let core = &mut chain.script_exec_mut().unwrap().core;
                if id == b"u00M" {
                    let flags = core.units()[&unit.value].flags_5c;
                    core.set_unit_flags_5c(unit.value, flags | unit_flags_5c::DECAY_GUARD_100);
                }
                core.try_call("ShowUnit", &[unit, visibility(false)]).unwrap();
                assert_eq!(chain.structure_shadow_pixels().unwrap().bytes(), shown);
            }
            _ => {}
        }

        chain
            .script_exec_mut()
            .unwrap()
            .core
            .try_call("RemoveUnit", &[unit])
            .unwrap();
        if let Some(overlapping_unit) = overlapping_unit {
            let remaining = chain.structure_shadow_pixels().unwrap().bytes().to_vec();
            assert_eq!(remaining, hidden_shadow.unwrap());
            chain
                .script_exec_mut()
                .unwrap()
                .core
                .try_call("RemoveUnit", &[unit])
                .unwrap();
            assert_eq!(chain.structure_shadow_pixels().unwrap().bytes(), remaining);
            chain
                .script_exec_mut()
                .unwrap()
                .core
                .try_call("RemoveUnit", &[overlapping_unit])
                .unwrap();
        }
        assert_eq!(chain.structure_shadow_pixels().unwrap().bytes(), before);
    }
}

// 世界展示序列选序＋GEOA 实例路可见度门验收（E-0274 ③④ 门接线 +
// E-0306 匹配核选序 + E-0336 出生→站立终态静态承载；hud-consolefix
// R329 沿留②兑现）：真图场景逐焦点模型断言选序与门效果——酒馆
// Portrait 板隐、MoonWell/HuntersHall/Ziggurat 主体在 Stand 域可见
// （Birth-first 模型免「出生帧冻结全隐」）、全场景零整件消失。
#[test]
fn dota_world_display_sequence_gates_geoa_hidden_parts() {
    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    let root = corpus.join("WarcraftIIIFrozenThrone");
    let map = corpus.join("DotA v6.83d.w3x");
    if let Some(missing) =
        install_root_missing(&root).or_else(|| (!map.is_file()).then(|| map.display().to_string()))
    {
        assert!(
            std::env::var_os("WAR3_REQUIRE_DOTA_CORPUS").as_deref()
                != Some(std::ffi::OsStr::new("1")),
            "missing DotA corpus: {}",
            missing
        );
        eprintln!("skip-with-reason: missing {missing}");
        return;
    }
    let handoff = PlayHandoff {
        request: PlayRequest {
            map_path: map.clone(),
            flags: PLAY_REQUEST_GATE_BIT,
            game_type_flags: 0,
        },
        adv_flags: 0,
        multiplayer: false,
    };
    let mut launch = launch_without_local_session(
        &Args {
            local_slot: 7,
            ..Args::default()
        },
        &root,
        map.to_str().unwrap(),
        Some(handoff),
        true,
    )
    .unwrap_or_else(|code| panic!("DotA menu Play failed with exit code {code}"));
    check_console(&mut launch, "undead");
    let snapshot = launch.driver.chain().world_state();
    let mut scene = launch.world_scene.expect("world scene");
    scene.update_script_units(&snapshot.script_units, |path| {
        launch.hud.read_texture_bytes(path)
    });

    // E-0336 扎根增补。验证真实创建载荷、实例骨骼与共享网格的可见域。
    use war3::world_runtime::unit_anim::{
        present::{AnimUnit, UnitAnimHost},
        UnitMedia,
    };
    let init = launch.driver.chain().unit_init_table().unwrap();
    let tower_ids = [*b"e00R", *b"e011", *b"e00S", *b"e019"];
    for id in tower_ids {
        assert!(init.birth_init_for(u32::from_be_bytes(id)).rooted, "{id:?}");
    }
    // Aro1 与非首槽 Aro2 同样指向 Aroo，普通塔不应改变形态。
    assert!(init.is_rooted(u32::from_be_bytes(*b"eaoe")));
    assert!(init.is_rooted(u32::from_be_bytes(*b"etrp")));
    assert!(!init.birth_init_for(u32::from_be_bytes(*b"u00M")).rooted);
    let mut towers = Vec::new();
    for u in snapshot
        .script_units
        .units
        .iter()
        .filter(|u| tower_ids.contains(&u.obj_id))
    {
        let inst = &scene.instances()[scene.instance_of(u.entity).unwrap()];
        let model = &scene.models()[inst.model.unwrap()];
        let seq = model.display_sequence().unwrap();
        assert_eq!(seq, 11);
        let face = model.face.as_ref().unwrap();
        for (gs, rooted) in [(5, true), (6, true), (7, false), (12, false)] {
            assert!(face.mesh.part_geoset.contains(&gs));
            for (part, &id) in face.mesh.part_geoset.iter().enumerate() {
                if id == gs {
                    let alpha = &face.mesh.geoset_alpha;
                    assert_eq!(alpha.visible(part, 0, 0, &[]), !rooted, "Stand gs{gs}");
                    assert_eq!(alpha.visible(part, seq, 0, &[]), rooted, "Root gs{gs}");
                }
            }
        }
        towers.push(AnimUnit {
            entity: u.entity,
            handle: u.handle,
            media: Some(std::rc::Rc::new(UnitMedia::from_model(&face.model))),
        });
    }
    assert!(!towers.is_empty());
    let attrs = launch.driver.chain_mut().unit_attrs_mut().unwrap();
    let mut host = UnitAnimHost::new();
    host.step(&towers, attrs, 0);
    for tower in &towers {
        let anim = &mut host.get_mut(tower.handle).unwrap().anim;
        assert_eq!(anim.tags(), &[4, 11]);
        assert_eq!(anim.render_sample_input().unwrap().seq, 11);
        let calls = anim.take_slot_calls();
        let tail = &calls[calls.len() - 3..];
        assert_eq!(
            tail.iter()
                .map(|s| (s.slot, s.tag, s.flag, s.mode))
                .collect::<Vec<_>>(),
            [(0x8c, 0, 0x200, 1), (0x90, 4, 0, 1), (0x8c, 4, 0, 0)]
        );
    }
    host.step(&towers, attrs, 16);
    for tower in &towers {
        let anim = &mut host.get_mut(tower.handle).unwrap().anim;
        assert!(anim.take_slot_calls().is_empty());
    }

    // 逐唯一模型：选序＋(选序, 帧0) 门下的隐件集。
    let audit: Vec<(String, usize, usize, Vec<usize>)> = scene
        .models()
        .iter()
        .filter_map(|m| {
            let face = m.face.as_ref()?;
            let seq = m.display_sequence()?;
            let table = &face.mesh.geoset_alpha;
            let hidden: Vec<usize> = (0..face.mesh.parts.len())
                .filter(|&p| !table.visible(p, seq, 0, &[]))
                .collect();
            Some((face.path.clone(), face.mesh.parts.len(), seq, hidden))
        })
        .collect();
    assert!(!audit.is_empty(), "world scene has models");

    // 焦点模型选序锚（E-0306 匹配核：主词 stand；登记序首个 Stand 变体）。
    let seq_of = |suffix: &str| {
        audit
            .iter()
            .find(|(p, ..)| p.ends_with(suffix))
            .map(|(_, _, seq, _)| *seq)
            .unwrap_or_else(|| panic!("model {suffix} absent from scene"))
    };
    assert_eq!(seq_of(r"Tavern\Tavern.mdx"), 0, "Tavern Stand 1=seq0");
    assert_eq!(seq_of(r"MoonWell\MoonWell.mdx"), 2, "MoonWell Stand=seq2");
    assert_eq!(
        seq_of(r"HuntersHall\HuntersHall.mdx"),
        1,
        "HuntersHall Stand=seq1"
    );
    assert_eq!(seq_of(r"Ziggurat\Ziggurat.mdx"), 1, "Ziggurat Stand=seq1");

    // 门效果锚：酒馆 Portrait 板（gs0 双层材质→parts 0/1，层0 TeamColor 槽巨板＋层1
    // 贴图层）在 Stand 1 隐藏（KGAO 键 0:[0.0] 按 geoset 门控两层部件——E-0274 ③④
    // 帧字节 0 不进绘制集），其余件可见。部件数＝逐层出部件（每 geoset 层数，见 mesh）。
    for (path, parts, seq, hidden) in &audit {
        if path.ends_with(r"Tavern\Tavern.mdx") {
            assert_eq!(*parts, 7, "5 geoset：gs0/gs1 各两层→7 部件");
            assert_eq!(
                hidden,
                &[0, 1],
                "tavern portrait board（gs0 两层）hidden at Stand 1"
            );
        }
    }
    // Birth-first 模型在 Stand 域的主体可见性（域内无键＝缺省 255）：
    // MoonWell 全件可见；Ziggurat 仅 P0（全序列隐藏件）隐；
    // HuntersHall 主体 P0..P2 可见；双层 geoset 的两层部件同隐同现。
    for (path, parts, seq, hidden) in &audit {
        match path {
            p if p.ends_with(r"MoonWell\MoonWell.mdx") => {
                assert_eq!(*parts, 4, "3 geoset：gs1 两层→4 部件");
                // P2 = Portrait-only part (Stand-domain start key 136667:[0.0],
                // same class as tavern P0); body P0/P1 keyless in Stand = default 255.
                assert_eq!(hidden, &[3], "moonwell body visible at Stand");
            }
            p if p.ends_with(r"Ziggurat\Ziggurat.mdx") => {
                assert_eq!(*parts, 12, "10 geoset：gs2/gs3 各两层→12 部件");
                // P1/P2 = body (Stand-domain keyless = default 255);
                // P0 + P3..P9 = upgrade/portrait/attack variant parts, all
                // keyed 0 at the Stand domain start (66667:[0.0]); gs3 两层→parts 4/5。
                assert_eq!(
                    hidden,
                    &[0, 4, 5, 6, 7, 8, 9, 10, 11],
                    "ziggurat body visible at Stand"
                );
            }
            p if p.ends_with(r"HuntersHall\HuntersHall.mdx") => {
                assert_eq!(*parts, 8, "7 geoset：gs0 两层→8 部件");
                assert_eq!(hidden, &[4, 5, 6, 7], "huntershall body visible at Stand");
            }
            _ => {}
        }
    }
    // 全场景零整件消失：任一模型在展示序列帧 0 下不得全件隐藏。
    for (path, parts, _seq, hidden) in &audit {
        assert!(
            *parts == 0 || hidden.len() < *parts,
            "whole-model vanish at display sequence: {path} {hidden:?}/{parts}"
        );
    }
}
