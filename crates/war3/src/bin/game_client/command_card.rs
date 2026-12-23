//! 酒馆命令卡。E-0323 OPENING-A 的 Sellunits 和 R530/R532 的 Art 合并表，
//! E-0333 命令栏几何与换选清空。复用 HUD 命中格顺序，不改变购买与可售规则。
//!
//! CMD-CARD-W（2026-12-22）通用化：bind 不再以销售能力缺席早退——无销售
//! 能力对象（能量圈/普通单位/英雄/建筑）走通用能力计划面
//! [`war3::game_hud::cmdbar_cards`]（uabi/uhab→按钮域→格子），销售格恒胜
//! （任务令五：通用刷新不得覆盖销售格）。图标提交按计划条目（能力 `aart`
/// ／销售单位 `Art`），缺图标仍走 DefaultButton 兜底链。
use super::frame_run::HudTextureCache;
use std::path::Path;
use war3::game_hud::cmdbar_cards::{plan_generic_cells, CardCell, CardPlanInput, CardSource};
use war3::game_hud::selection::COMMAND_CELLS;
use war3::game_hud::HudRuntime;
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

/// 通用命令卡能力数据面装载（CMD-CARD-W 2026-12-22）：能力对象库
/// （AbilityData.slk 地图覆盖带＋AbilityMetaData）＋能力 Profile txt
/// （Func/Strings 八族安装链＋地图包覆盖档 merge，[`war3::objability::
/// load_ability_profile`] 单一源）。缺档跳过＝真档缺席如实。返回装载档数
/// （结构化行）。
pub(super) fn install_ability_tables(chain: &mut WorldEntryChain, root: &Path, map: &str) {
    let mut chain_eff = war3::objdb::EffectChain::open(root).ok();
    let db = chain_eff
        .as_mut()
        .and_then(|c| war3::objability::AbilityObjDb::load_effective(c, Some(Path::new(map))).ok());
    match db {
        Some(db) => {
            let rows = db.band().dims().1;
            let overlay_rows = db.overlay().map(|o| o.dims().1);
            chain.set_ability_db(std::sync::Arc::new(db));
            println!(
                "CMD-ABILITY-DB loaded rows={rows} overlay_rows={overlay_rows:?} (CMD-CARD-W)"
            );
        }
        None => println!("CMD-ABILITY-DB absent (CMD-CARD-W)"),
    }
    let (profile, loaded) = war3::objability::load_ability_profile(root, map);
    if loaded > 0 {
        println!(
            "CMD-ABILITY-PROFILE bands={loaded} sections={}",
            profile.ids().count()
        );
        chain.set_ability_profile(profile);
    } else {
        println!("CMD-ABILITY-PROFILE absent (CMD-CARD-W)");
    }
}

/// 选中实体行（句柄＋obj_id；非脚本实体=None）。
fn selected_face(snapshot: &WorldStateSnapshot) -> Option<&war3::world_state::ScriptUnitFace> {
    let seller = *snapshot.selection.first()?;
    snapshot
        .script_units
        .units
        .iter()
        .find(|u| u.entity == seller)
}

/// 在 apply_world 同步当帧选集后调用。销售格恒胜（DOTA-CMDBAR2-W 契约）；
/// 通用能力格按 [`plan_generic_cells`]（CMD-CARD-W：uabi/uhab→按钮域→
/// 格子，能量圈/普通单位/英雄/建筑通用——无销售能力不再早退）。能量圈
/// ncop abilList 真档 9 能力（地图包 `Units\UnitAbilities.slk` 行＝
/// `A14J,Asud,A0K5,A14C,A14D,A0HU,A0HX,A04R,Avul`——P2-CARD-W 探针
/// `.local/p2-card-w/probe_ncop_cells.py` 独立复读；早前「abilList=
/// `Avul` 无图标/按钮位＝零钮」注＝安装带提取件单格误读，R655 已勘正
/// 、本窗修注释），按钮域六钮（五 abilList＋脚本运行期新增 A141）＝
/// [`check_tavern_cards`] 开局逐格钉值。返回（生效格数, 全计划）。
pub(super) fn bind(
    hud: &mut HudRuntime,
    chain: &WorldEntryChain,
    snapshot: &WorldStateSnapshot,
) -> (usize, Vec<(usize, CardCell)>) {
    if !snapshot.hud.phase.is_in_game() {
        return (0, Vec::new());
    }
    let mut cells: Vec<(usize, CardCell)> = Vec::new();
    let mut occupied: Vec<usize> = Vec::new();
    if let Some(seller) = snapshot.selection.first().copied() {
        if let Some(ability) = chain.sell_ability_for_entity(seller) {
            for (i, &id) in ability
                .sell_table
                .iter()
                .take(COMMAND_CELLS)
                .enumerate()
                .filter(|&(_, &id)| id != 0)
            {
                let bytes = id.to_be_bytes();
                let id_str = String::from_utf8_lossy(&bytes).to_string();
                let art = chain
                    .txt_tables()
                    .and_then(|t| t.art(&id_str))
                    .map(str::to_string);
                let hotkey = chain
                    .txt_tables()
                    .and_then(|t| t.get(&id_str, "Hotkey"))
                    .and_then(|v| v.trim().as_bytes().first().copied())
                    .filter(|&b| b.is_ascii_alphanumeric());
                occupied.push(i);
                cells.push((
                    i,
                    CardCell::Sell {
                        unit_id: id as u32,
                        art,
                        hotkey,
                    },
                ));
            }
        }
    }
    if let Some(face) = selected_face(snapshot) {
        let empty = Vec::new();
        let runtime = snapshot
            .selected_unit_abilities
            .get(&face.handle)
            .unwrap_or(&empty);
        let plan = plan_generic_cells(
            &CardPlanInput {
                obj_id: &face.obj_id,
                unit_db: chain.unit_obj_db(),
                ability_db: chain.ability_db(),
                ability_profile: chain.ability_profile(),
                runtime,
            },
            &occupied,
        );
        cells.extend(plan);
    }
    cells.sort_by_key(|(cell, _)| *cell);
    let records: Vec<(usize, u32)> = cells.iter().map(|(c, cell)| (*c, cell.record())).collect();
    let bound = hud.bind_command_cells(&records);
    (bound, cells)
}

/// 只追加本帧命中格的贴图，保持原 DrawList 下标。图标＝计划条目（能力
/// `aart`／销售单位 `Art`）；缺计划/缺 Art 沿用 DefaultButton。
pub(super) fn append_icons(
    hud: &HudRuntime,
    plan: &[(usize, CardCell)],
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
    for (cell, (hit, _binding)) in view
        .command_hits
        .iter()
        .zip(view.command_bindings)
        .enumerate()
    {
        if hit.is_none() {
            continue;
        }
        let art = plan
            .iter()
            .find(|(c, _)| c == &cell)
            .and_then(|(_, entry)| entry.art());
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
    let (bound, plan) = bind(hud, chain, opening);
    // 开局面有两条合法入口态（本窗裁决）：①无选择态（menu_sale 清选后
    // 进清扫＝「无选择」状态）——零钮零绑定零命中；②开局选中态
    // （world_build 快照＝脚本选表能量圈 ncop，E-0328 开局选集；R529
    // 可选旗供给）——R655 通用化后无销售能力不再早退，旧断言
    // `bound==0` 编码通用化前行为已失效；R655 后 bound=6 非绑定污染
    // （`bind_command_cells` 先清十二格再绑＝FUN_6f38f300 清理契约），
    // 六格来自通用计划真档读数（本窗探针独立复读：地图包
    // UnitAbilities.slk ncop 行 abilList=`A14J,Asud,A0K5,A14C,A14D,A0HU,
    // A0HX,A04R,Avul` 九能力；按钮域五钮全在地图包 Campaign 档＋脚本
    // 运行期新增 A141＝RuntimeAdded；订单 id＝ORDER_TABLE E-0310 单源；
    // A14J/A04R/Avul 仅 Name、Asud 仅 Art 无 Buttonpos＝零钮）。
    // P2-CARD-W 勘正：按真档逐格钉值（非把 0 改 6 了事——格位/来源/
    // 订单/热键/图标全钉）。
    let opening_expect: [(&str, usize, Option<u32>, Option<u8>, &str, CardSource); 6] = [
        (
            "A141",
            3,
            Some(0xD0114),
            Some(b'F'),
            "BTNGlyph",
            CardSource::RuntimeAdded,
        ),
        (
            "A0HU",
            7,
            Some(0xD007F),
            Some(b'Z'),
            "BTNPendantOfMana",
            CardSource::UnitAbilList,
        ),
        (
            "A14D",
            8,
            Some(0xD0117),
            Some(b'A'),
            "BTNLoad",
            CardSource::UnitAbilList,
        ),
        (
            "A14C",
            9,
            Some(0xD0116),
            Some(b'D'),
            "BTNUnLoad",
            CardSource::UnitAbilList,
        ),
        (
            "A0K5",
            10,
            Some(0xD0265),
            Some(b'B'),
            "BTNEngineeringUpgrade",
            CardSource::UnitAbilList,
        ),
        (
            "A0HX",
            11,
            Some(0xD0080),
            Some(b'U'),
            "BTNPendantOfEnergy",
            CardSource::UnitAbilList,
        ),
    ];
    let view = hud.selection_view().expect("开局面选集视图");
    if opening.selection.is_empty() {
        // ①无选择入口态：十二格零绑定零命中（bind 空选返 0＋
        // command_button_bounds 空选全 None）。
        assert_eq!(bound, 0, "无选择入口＝零钮");
        assert!(plan.is_empty(), "无选择入口＝空计划");
        assert!(
            view.command_bindings.iter().all(Option::is_none),
            "无选择入口残绑定"
        );
        assert!(
            view.command_hits.iter().all(Option::is_none),
            "无选择入口残命中"
        );
    } else {
        // ②开局选中态：能量圈六钮逐格。
        assert_eq!(bound, 6, "开局能量圈六钮（真档按钮域）");
        assert_eq!(plan.len(), 6, "开局计划恰六钮（无按钮域四能力不上卡）");
        let seller = opening.selection.first().copied().expect("选集非空");
        let face = opening
            .script_units
            .units
            .iter()
            .find(|u| u.entity == seller)
            .expect("开局选中＝脚本实体行");
        assert_eq!(face.obj_id, *b"ncop", "开局选中＝能量圈类型（E-0328 选集）");
        assert_eq!(view.entity, Some(seller), "开局选中＝脚本选表首实体");
        let mut opening_cells = Vec::with_capacity(6);
        for (cell, entry) in &plan {
            let CardCell::Ability(a) = entry else {
                panic!("开局条目全为能力变体（ncop 无 Sellunits＝无销售格），得 {entry:?}");
            };
            opening_cells.push((*cell, a.id));
            let want = opening_expect
                .iter()
                .find(|(id, ..)| id.as_bytes() == a.id.to_be_bytes())
                .unwrap_or_else(|| {
                    panic!(
                        "开局能力越集 {}",
                        String::from_utf8_lossy(&a.id.to_be_bytes())
                    )
                });
            assert_eq!(*cell, want.1, "{} 格位", want.0);
            assert_eq!(a.order_id, want.2, "{} 订单 id", want.0);
            assert_eq!(a.hotkey, want.3, "{} 热键", want.0);
            assert_eq!(a.source, want.5, "{} 能力源", want.0);
            let art = a.art.as_deref().expect("开局六钮恒有 aart（showable 门）");
            assert!(
                art.ends_with(&format!("{}.blp", want.4)),
                "{} 图标 {art}",
                want.0
            );
        }
        opening_cells.sort_unstable();
        let want_cells: Vec<(usize, u32)> = opening_expect
            .iter()
            .map(|(id, cell, ..)| {
                let b = id.as_bytes();
                (*cell, u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
            })
            .collect();
        assert_eq!(opening_cells, want_cells, "开局六钮（格,id）真集");
        // 未覆盖格（0–2/4–6）无绑定。
        for i in 0..COMMAND_CELLS {
            let bound_here = opening_expect.iter().any(|(_, cell, ..)| cell == &i);
            assert_eq!(
                view.command_bindings[i].is_some(),
                bound_here,
                "开局格 {i} 绑定态"
            );
        }
        // 开局逐格图标与命中：六格真图标（alpha 非零）＋格中心命中＝格号。
        let (mut list, _) = hud.first_frame();
        let start = list.quads.len();
        let (count, icons) = append_icons(hud, &plan, &mut list);
        assert_eq!(count, 6, "开局发射格数");
        assert_eq!(icons, count, "开局真图标（六钮恒有 Art＝无兜底）");
        cache.refresh(hud, &list);
        for (i, (_, cell, _, _, _, _)) in opening_expect.iter().enumerate() {
            let quad = &list.quads[start + i];
            let [x0, y0, x1, y1] = quad.dst;
            assert_eq!(
                hud.command_button_at([(x0 + x1) / 2.0, (y0 + y1) / 2.0]),
                Some(*cell),
                "开局格 {cell} 命中"
            );
            let texture = quad.texture as usize;
            let (w, h, pixels) = &cache.entries[texture];
            assert!(
                pixels.chunks_exact(4).any(|p| p[3] != 0),
                "开局 {} 透明",
                opening_expect[i].0
            );
            assert!(
                *w > 1 && *h > 1,
                "开局 {}: {}",
                opening_expect[i].0,
                list.textures[texture]
            );
        }
    }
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
        let (bound, plan) = bind(hud, chain, &selected);
        assert_eq!(bound, expected.len(), "{id} bind");
        assert_eq!(plan.len(), expected.len(), "{id} 计划恰售表（通用段零钮）");
        let view = hud.selection_view().unwrap();
        assert_eq!(view.entity, Some(shop.entity), "{id}");
        // 旧格清理＋通用空余格（P2-CARD-W 增）：换选沿 bind 先清十二格
        // （FUN_6f38f300 契约）——售表未覆盖格必须无绑定无命中；残格即
        // 清空失效。通用段零钮＝真档读数（酒馆 abilList Ane2 (0,0) 恒被
        // 售表格 0 占用、Asud 有 Art 无按钮位、Avul 无图标）。首馆 n008
        // 十二格全占＝开局六能力格（3/7/8/9/10/11）全被销售记录替换；
        // 不足十二格的馆（8/6/5/9/4 项）直接钉空余格。
        for i in expected.len()..COMMAND_CELLS {
            assert!(view.command_bindings[i].is_none(), "{id} 残格 slot {i}");
            assert!(view.command_hits[i].is_none(), "{id} 残命中 slot {i}");
        }
        let (mut list, _) = hud.first_frame();
        let start = list.quads.len();
        let (count, icons) = append_icons(hud, &plan, &mut list);
        assert_eq!(count, expected.len(), "{id} draw");
        assert_eq!(icons, count, "{id} Art");
        cache.refresh(hud, &list);
        for (i, hero) in expected.iter().enumerate() {
            assert_eq!(
                view.command_bindings[i].unwrap().to_be_bytes(),
                hero.as_bytes(),
                "{id} slot {i}"
            );
            // 计划条目＝销售变体（通用能力不侵占酒馆售表格——任务令五）。
            match &plan[i].1 {
                CardCell::Sell { unit_id, .. } => {
                    assert_eq!(unit_id.to_be_bytes(), hero.as_bytes(), "{id} slot {i} kind");
                }
                CardCell::Ability(_) => panic!("{id} slot {i} 非销售条目"),
            }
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
    let (bound, plan) = bind(hud, chain, &cleared);
    assert_eq!(bound, 0);
    assert!(plan.is_empty());
    // 清选无残留（P2-CARD-W 增）：十二格绑定/命中全空。
    if let Some(view) = hud.selection_view() {
        assert!(
            view.command_bindings.iter().all(Option::is_none),
            "清选残绑定"
        );
        assert!(view.command_hits.iter().all(Option::is_none), "清选残命中");
    }
    assert!(hud.command_button_bounds().iter().all(Option::is_none));
}
