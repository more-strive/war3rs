//! 酒馆命令卡。E-0323 OPENING-A 的 Sellunits 和 R530/R532 的 Art 合并表，
//! E-0333 命令栏几何与换选清空。复用 HUD 命中格顺序，不改变购买与可售规则。
use super::frame_run::HudTextureCache;
use std::path::Path;
use war3::game_hud::{selection::COMMAND_CELLS, HudRuntime};
use war3::render::frameui::DrawList;
use war3::world_entry::WorldEntryChain;
use war3::world_state::WorldStateSnapshot;

pub(super) fn install_sell_tables(
    chain: &mut WorldEntryChain,
    root: &Path,
    map: &str,
) -> HudTextureCache {
    // 酒馆售表装载（DOTA-CMDBAR2-W 2026-12-18 续 DOTA-CMDBAR3-W：
    // 六种族 txt 定义档覆盖序＋地图包覆盖档 merge——装载序显式
    // 声明承载＝Custom→Human→Orc→NightElf→Undead→Neutral→地图包
    // 后表覆写；真值序＝沿留④）。Sellunits 值形＝e0323 摘要
    // L130–L141 逐字＋本窗真档读数；登记方＝purchase.rs 头注
    // 指名的「HUD 命令卡窗/宿主」。表同时作命令卡图标 Art 查取
    // 数据源（DOTA-CMDBAR3-W：种族分档标准英雄 Art 真值——
    // Hblm=BTNHeroBloodElfPrince/Oshd=BTNShadowHunter/Ulic=
    // BTNLichVersion2〔War3Patch 覆盖序〕/Ntin=BTNHeroTinker
    // 本窗读数）。全缺＝结构化缺席如实（零登记不猜）。
    //
    // SELINFO-PORTRAIT-W（2026-12-21）续刀：Profile 串带合入——
    // `*UnitStrings.txt`（MetaData `unam`/`upro` 等 Profile 带载体）同表
    // merge（键域与 Func 档互斥：Name/Hotkey vs Art/Sellunits），地图档
    // 仍后表覆写（DotA 英雄/酒馆/能量圈名=地图串档覆盖安装链——真档读数
    // [Hmbr] "Lord of Olympus"/[n008] "Intelligence (Sentinel - 1)"/
    // [ncop] "Circle of Power"）。TRIGSTR 原样透出（e0229 沿留维持）。
    let mut table = war3::objtxt::TxtObjectTable::new();
    let mut bands_loaded = 0usize;
    let mut chain_eff = war3::objdb::EffectChain::open(root).ok();
    for name in [
        "Units\\CustomUnitFunc.txt",
        "Units\\HumanUnitFunc.txt",
        "Units\\OrcUnitFunc.txt",
        "Units\\NightElfUnitFunc.txt",
        "Units\\UndeadUnitFunc.txt",
        "Units\\NeutralUnitFunc.txt",
        "Units\\HumanUnitStrings.txt",
        "Units\\OrcUnitStrings.txt",
        "Units\\NightElfUnitStrings.txt",
        "Units\\UndeadUnitStrings.txt",
        "Units\\NeutralUnitStrings.txt",
        "Units\\CampaignUnitStrings.txt",
    ] {
        let Some(hit) = chain_eff
            .as_mut()
            .and_then(|c| c.read_effective(name.as_bytes()))
        else {
            continue;
        };
        if let Ok(t) = war3::objtxt::parse_txt_object_table(&hit.bytes) {
            table.merge(t);
            bands_loaded += 1;
        }
    }
    // 地图包覆盖档并入（DOTA-CMDBAR3-W 沿留⑤勘正·R532）：DotA
    // 包自嵌全量数据档（本窗真档读数：Campaign 53,399B/Human
    // 107,012B/Orc 18,665B/Undead 26,733B/NightElf 38,361B/
    // Neutral 40,471B〔E-0323 MEMBERS L15 核符〕）——十二售出 id
    // 的 `Art=` 分落包内 Campaign/Human/NightElf/Neutral 覆盖档
    // 且**覆写安装根链值**（Hmbr=BTNAvatar≠安装 BTNHeroMountainKing/
    // Emoo=BTNDryad≠BTNPriestessOfTheMoon/Hblm=BTNHeroArchMage≠
    // BTNHeroBloodElfPrince；自定义 id H004/H00A/H00S/N01A 仅包
    // 内 Campaign 档有节）——只并入 Neutral 一档＝八 id 图标错/
    // 落兜底。逐档并入在后表（覆写安装带）；包内顺序＝显式声明
    // （Campaign→Human→Orc→Undead→NightElf→Neutral 尾）＝id 跨
    // 档无交集语料下序不敏感（真值序＝沿留④）。
    let mut archive = war3::mapload::MapArchive::open(Path::new(map)).ok();
    if let Some(map_arc) = archive.as_mut() {
        for name in [
            "Units\\CampaignUnitFunc.txt",
            "Units\\HumanUnitFunc.txt",
            "Units\\OrcUnitFunc.txt",
            "Units\\UndeadUnitFunc.txt",
            "Units\\NightElfUnitFunc.txt",
            "Units\\NeutralUnitFunc.txt",
            "Units\\CampaignUnitStrings.txt",
            "Units\\HumanUnitStrings.txt",
            "Units\\OrcUnitStrings.txt",
            "Units\\UndeadUnitStrings.txt",
            "Units\\NightElfUnitStrings.txt",
            "Units\\NeutralUnitStrings.txt",
        ] {
            if let Ok(bytes) = map_arc.read(name.as_bytes()) {
                if let Ok(t) = war3::objtxt::parse_txt_object_table(&bytes) {
                    table.merge(t);
                    bands_loaded += 1;
                }
            }
        }
    }
    let cache = HudTextureCache::with_map_assets(archive, &table);
    if bands_loaded > 0 {
        let n = chain.register_sell_tables(&table);
        chain.set_txt_tables(table);
        println!("SELL-TABLE bands={bands_loaded} sections_registered={n}");
    } else {
        println!("SELL-TABLE absent");
    }
    cache
}

/// 在 apply_world 同步当帧选集后调用。无售表时不覆盖其他类型的命令栏。
pub(super) fn bind(
    hud: &mut HudRuntime,
    chain: &WorldEntryChain,
    snapshot: &WorldStateSnapshot,
) -> usize {
    if !snapshot.hud.phase.is_in_game() {
        return 0;
    }
    let Some(&seller) = snapshot.selection.first() else {
        return 0;
    };
    let Some(ability) = chain.sell_ability_for_entity(seller) else {
        return 0;
    };
    let cells: Vec<_> = ability
        .sell_table
        .iter()
        .take(COMMAND_CELLS)
        .enumerate()
        .filter(|&(_, &id)| id != 0)
        .map(|(i, &id)| (i, id as u32))
        .collect();
    hud.bind_command_cells(&cells)
}

/// 只追加本帧命中格的贴图，保持原 DrawList 下标。缺 Art 沿用 DefaultButton。
pub(super) fn append_icons(
    hud: &HudRuntime,
    chain: &WorldEntryChain,
    list: &mut DrawList,
) -> (usize, usize) {
    const DEFAULT_BUTTON: &str = r"ReplaceableTextures\CommandButtons\BTNTemp.blp";
    if !hud.command_button_bounds().iter().any(Option::is_some) {
        return (0, 0);
    }
    let Some(view) = hud.selection_view() else {
        return (0, 0);
    };
    let mut textures = Vec::with_capacity(COMMAND_CELLS);
    let mut true_icons = 0;
    for (hit, binding) in view.command_hits.iter().zip(view.command_bindings) {
        if hit.is_none() {
            continue;
        }
        let art = binding.and_then(|id| {
            let bytes = id.to_be_bytes();
            chain.txt_tables()?.art(std::str::from_utf8(&bytes).ok()?)
        });
        true_icons += usize::from(art.is_some());
        let path = art.unwrap_or(DEFAULT_BUTTON);
        let index = list
            .textures
            .iter()
            .position(|t| t == path)
            .unwrap_or_else(|| {
                list.textures.push(path.to_owned());
                list.texture_flags.push(0x11);
                list.texture_modes.push(0);
                list.textures.len() - 1
            });
        textures.push(index as u32);
    }
    let quads = hud.command_cell_quads(&textures);
    let count = quads.len();
    list.quads.extend(quads);
    (count, true_icons)
}

#[cfg(test)]
/// E-0323 OPENING-A L130–141：复用屏幕投影和窗口选集，覆盖换选第一帧。
pub(super) fn check_tavern_cards(
    launch: &mut super::world_build::WorldLaunch,
    view_proj: &[f32; 16],
    opening: &war3::world_state::WorldStateSnapshot,
) {
    use war3::world_entry::{project_world_to_screen, PICK_RADIUS_PX};
    let viewport = [800.0, 600.0];
    let height = &launch.geoset_face.as_ref().unwrap().ground_z;
    let cache = &mut launch.hud_cache;
    let hud = &mut launch.hud;
    let chain = launch.driver.chain_mut();
    hud.apply_world(opening, chain.prelude().map(|p| &p.entities));
    assert_eq!(bind(hud, chain, opening), 0);
    let rows = include_str!("../../../../../evidence/summaries/e0323-opening-camera-a.txt");
    let mut tested = 0;
    let mut slots = 0;
    for row in rows
        .lines()
        .filter(|l| l.starts_with("NEUTRAL ") && l.contains("sellunits=Sellunits="))
    {
        let id = row.split_whitespace().nth(1).unwrap();
        let expected: Vec<_> = row
            .split_once("sellunits=Sellunits=")
            .unwrap()
            .1
            .trim()
            .split(',')
            .collect();
        let shop = opening
            .script_units
            .units
            .iter()
            .find(|u| u.obj_id == id.as_bytes())
            .unwrap_or_else(|| panic!("missing {id}"));
        let world = [shop.x, shop.y, height(shop.x, shop.y)];
        let cursor = project_world_to_screen(view_proj, viewport, world)
            .expect("visible tavern")
            .map(f32::round);
        let picked = chain.pick_script_unit_at(cursor, view_proj, viewport, PICK_RADIUS_PX);
        assert_eq!(picked, Some(shop.entity), "{id} pick");
        assert!(chain.select_entity(picked.unwrap()));
        let selected = chain.world_state();
        let ability = chain
            .sell_ability_for_entity(shop.entity)
            .unwrap_or_else(|| panic!("missing sell table for {id}"));
        assert_eq!(ability.sell_table.len(), expected.len(), "{id}");
        hud.apply_world(&selected, chain.prelude().map(|p| &p.entities));
        assert_eq!(bind(hud, chain, &selected), expected.len(), "{id} bind");
        let view = hud.selection_view().unwrap();
        assert_eq!(view.entity, Some(shop.entity), "{id}");
        let (mut list, _) = hud.first_frame();
        let start = list.quads.len();
        let (count, icons) = append_icons(hud, chain, &mut list);
        assert_eq!(count, expected.len(), "{id} draw");
        assert_eq!(icons, count, "{id} Art");
        cache.refresh(hud, &list);
        for (i, hero) in expected.iter().enumerate() {
            assert_eq!(
                view.command_bindings[i].unwrap().to_be_bytes(),
                hero.as_bytes(),
                "{id} slot {i}"
            );
            let quad = &list.quads[start + i];
            let [x0, y0, x1, y1] = quad.dst;
            assert_eq!(
                hud.command_button_at([(x0 + x1) / 2.0, (y0 + y1) / 2.0]),
                Some(i)
            );
            let texture = quad.texture as usize;
            let (w, h, pixels) = &cache.entries[texture];
            assert!(
                pixels.chunks_exact(4).any(|p| p[3] != 0),
                "{id} {hero} transparent"
            );
            slots += 1;
            assert!(*w > 1 && *h > 1, "{id} {hero}: {}", list.textures[texture]);
        }
        tested += 1;
    }
    assert_eq!((tested, slots), (12, 112));
    chain.clear_selection();
    let cleared = chain.world_state();
    hud.apply_world(&cleared, chain.prelude().map(|p| &p.entities));
    assert_eq!(bind(hud, chain, &cleared), 0);
    assert!(hud.command_button_bounds().iter().all(Option::is_none));
}
