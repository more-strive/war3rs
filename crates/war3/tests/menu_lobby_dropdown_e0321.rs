//! 屏 11 `GameChatroom` 大厅下拉菜单对版验收套件（2026-12-14 用户报障「下拉的 options 不对」
//! 修复窗；纯消费零新取证）。
//!
//! 证据面：
//! - 种族位码↔族名：`PlayerSlot.fdf` `RacePopupMenuMenu` 静态 `MenuItem` 文件序 ×
//!   `FUN_6f298560`/`FUN_6f29cd20` 选项序↔位码表（E-0277 事实②／E-0321 Q2-E5）× 载入屏
//!   字节表 `0x6f2e8ad4`（E-0287D 事实⑱）三源闭合；
//! - 内嵌 `CMenu` 三族模板：`StandardPopupMenuMenuTemplate`（`MenuItemHeight`/`MenuBorder`/
//!   `MenuTextHighlightColor`）× `CMenu::Layout`（E-0315 事实④）× `OpenMenu` 钉宽；
//! - `CTeamColorMenu` 族：槽55 浮点域（E-0287 事实②）× `FUN_6f29eac0`（E-0321 增补 Q3）；
//! - 电脑槽队伍下拉观战项排除：`FUN_6f298ec0`（`[+0x184]∈{2,3,4}` 清零两参）。
//!
//! 期望值一律由语料/证据式独立推导，不取实现输出。
//! - T1：FDF `MenuItem` 文件序 ↔ `RACE_MENU_KEYS` ↔ 载入屏字节表闭包；
//! - T2：`.w3i` 玩家 race 枚举 → 槽记录位码（合成 w3i 四族＋真语料 DotA v6.83d）；
//! - T3：真语料点击链五组弹窗两族分型几何（`CMenu::Layout` 式 vs 槽55 高度式）；
//! - T4：电脑槽队伍下拉不含观战/裁判项（人类槽在大厅开观战/裁判时含）。

mod common;

use std::path::{Path, PathBuf};

use war3::fdf::cframe::{def_node_from_tree, FrameArena};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::slot55::loading_row_content::race_code_to_key;
use war3::fdf::tree::Definitions;
use war3::fdf::value::ValueFaces;
use war3::glue::mapinfo::parse_map_lobby_meta;
use war3::glue::teamsetup::{
    race_code_of_option, race_menu_index, teamcolor_menu_height_ui, RACE_MENU_KEYS,
    TEAM_OBSERVER_SENTINEL,
};
use war3::loader::installroot::open_install_root_default;
use war3::mapload::wts::WtsTable;
use war3::menuflow::lan::subscreen::SubScreenInstance;
use war3::menuflow::lan::teamsetup_ui::{
    compute_teamsetup_layout, PopupFace, SlotPopupKind, TeamSetupStrings, TeamSetupUiState,
    TEAMCOLOR_MENU_BACKDROP_FRAME,
};
use war3::menuflow::lan::LanChatroomState;
use war3::mpq::chain::{ArchiveChain, OpenedFile};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const DOTA_MAP: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/DotA v6.83d.w3x"
);
/// `PlayerSlot.fdf`（`War3xLocal.mpq`）sha256——语料身份锚。
const PLAYERSLOT_FDF_SHA256: &str =
    "b11458c7a831873ea85f7713e10886164ef068ef30d0e60b68cc203b05348be3";

const HOST: LayoutRect = LayoutRect {
    c: [0.0, 0.0, 600.0, 800.0],
};
const UI_SCALE: f32 = 1000.0;

fn read_mpq(chain: &mut ArchiveChain, gamedir: &Path, name: &str) -> Vec<u8> {
    let OpenedFile::ArchiveHit {
        filerec: Some(fid), ..
    } = chain
        .open_file(name.as_bytes(), 0, gamedir)
        .expect("open_file")
    else {
        panic!("missing archive file {name}");
    };
    let size = chain.files[fid].block.as_ref().unwrap().entry.real_size as usize;
    let mut buf = vec![0u8; size];
    let mut done = 0;
    while done < size {
        let n = chain
            .read_file_rec(fid, done as u64, &mut buf[done..])
            .unwrap();
        assert!(n > 0);
        done += n;
    }
    buf
}

/// 花括号配平截取 `Frame "TYPE" "NAME"` 定义块（含嵌套子帧）。
fn frame_block<'a>(text: &'a str, frame_type: &str, name: &str) -> &'a str {
    let head = format!("Frame \"{frame_type}\" \"{name}\"");
    let start = text
        .find(&head)
        .unwrap_or_else(|| panic!("语料应含 {head}"));
    let mut depth = 0usize;
    let mut end = start;
    for (off, ch) in text[start..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    end = start + off + 1;
                    break;
                }
            }
            _ => {}
        }
    }
    &text[start..end]
}

/// 块内 `Key "A", "B", …` 的首值引号串序列（按行序）。
fn quoted_values(block: &str, key: &str) -> Vec<String> {
    block
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            let rest = line.strip_prefix(key)?.trim_start();
            if !rest.starts_with('"') {
                return None;
            }
            let first = &rest[1..];
            Some(first[..first.find('"').unwrap()].to_string())
        })
        .collect()
}

/// 块内 `Key a b c …` 的数值序列（取该键首现行）。
fn numeric_values(block: &str, key: &str) -> Vec<f32> {
    block
        .lines()
        .find_map(|line| {
            let line = line.trim().trim_end_matches(',');
            let rest = line.strip_prefix(key)?.trim_start();
            if rest.starts_with('"') || rest.is_empty() {
                return None;
            }
            Some(
                rest.split_whitespace()
                    .map(|t| t.trim_end_matches(',').parse::<f32>().unwrap())
                    .collect(),
            )
        })
        .unwrap_or_else(|| panic!("块内应有数值属性 {key}"))
}

/// 最小 TFT `war3map.w3i`（ver=25）构造器：仅玩家 race 枚举可变（本套件只消费
/// `parse_map_lobby_meta` 的初始槽位推导体）。
fn build_w3i(player_races: &[u32]) -> Vec<u8> {
    fn cstr(b: &mut Vec<u8>, s: &str) {
        b.extend_from_slice(s.as_bytes());
        b.push(0);
    }
    let mut b = Vec::new();
    b.extend_from_slice(&25u32.to_le_bytes()); // format version (TFT)
    b.extend_from_slice(&1u32.to_le_bytes()); // saves
    b.extend_from_slice(&6059u32.to_le_bytes()); // editor version
    for s in ["m", "a", "d", "s"] {
        cstr(&mut b, s); // name / author / desc / suggested players
    }
    b.extend_from_slice(&[0u8; 32]); // camera bounds
    b.extend_from_slice(&[0u8; 16]); // camera complements
    b.extend_from_slice(&128u32.to_le_bytes()); // playable width
    b.extend_from_slice(&128u32.to_le_bytes()); // playable height
    b.extend_from_slice(&0x20u32.to_le_bytes()); // flags: fixed player settings
    b.push(b'L'); // tileset
    b.extend_from_slice(&(-1i32).to_le_bytes()); // loading screen idx
    for _ in 0..4 {
        cstr(&mut b, ""); // loading model / text / title / subtitle
    }
    b.extend_from_slice(&0u32.to_le_bytes()); // game data set
    for _ in 0..4 {
        cstr(&mut b, ""); // prologue path / text / title / subtitle
    }
    b.extend_from_slice(&[0u8; 20]); // fog
    b.extend_from_slice(&0u32.to_le_bytes()); // weather
    cstr(&mut b, ""); // sound env
    b.push(0); // light env
    b.extend_from_slice(&[0u8; 4]); // water tint
    b.extend_from_slice(&(player_races.len() as u32).to_le_bytes());
    for (i, &race) in player_races.iter().enumerate() {
        b.extend_from_slice(&((i + 1) as u32).to_le_bytes()); // player number
        b.extend_from_slice(&1u32.to_le_bytes()); // type = human
        b.extend_from_slice(&race.to_le_bytes()); // race
        b.extend_from_slice(&0u32.to_le_bytes()); // fixed start
        cstr(&mut b, "P"); // name
        b.extend_from_slice(&0f32.to_le_bytes()); // start x
        b.extend_from_slice(&0f32.to_le_bytes()); // start y
        b.extend_from_slice(&0u32.to_le_bytes()); // ally low
        b.extend_from_slice(&0u32.to_le_bytes()); // ally high
    }
    b.extend_from_slice(&0u32.to_le_bytes()); // forces count
    b
}

fn corpus_available() -> bool {
    Path::new(CORPUS).join("War3xLocal.mpq").exists()
}

/// 真语料夹具：安装根＋FDF 编译器＋屏 11 `GameChatroom` 树＋`PlayerSlot` 模板行内控件矩形求取。
struct Fixture {
    chain: ArchiveChain,
    #[allow(dead_code)]
    gamedir: PathBuf,
    chat: LanChatroomState,
    game: war3::fdf::tree::FrameTree,
    game_arena: FrameArena,
    game_root: war3::fdf::cframe::FrameId,
    ts_px: [f32; 4],
}

impl Fixture {
    fn open() -> Self {
        let root = Path::new(CORPUS);
        assert!(
            root.join("War3xLocal.mpq").exists(),
            "语料根缺席 ({CORPUS})"
        );
        let gamedir_str = format!("{}\\", root.canonicalize().unwrap().to_string_lossy());
        let mut chain = ArchiveChain::new();
        let opened = open_install_root_default(&gamedir_str, &mut chain).expect("打开安装根");
        let gamedir = PathBuf::from(opened.root.base());

        let game_dll_bytes = std::fs::read(gamedir.join("Game.dll")).expect("读取 Game.dll");
        let pe = war3::pe::PeImage::parse(&game_dll_bytes).expect("解析 Game.dll");
        let dfa = Dfa::from_pe(&pe).expect("解析 FDF DFA");
        let faces = ValueFaces::from_pe(&pe).expect("解析 FDF ValueFaces");
        let toc = String::from_utf8_lossy(&read_mpq(
            &mut chain,
            &gamedir,
            "UI\\FrameDef\\FrameDef.toc",
        ))
        .into_owned();
        let mut paths: Vec<String> = toc.split_whitespace().map(str::to_owned).collect();
        for extra in [
            "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
            "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
            "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
        ] {
            paths.push(extra.to_string());
        }
        let defs = Definitions::load(paths, |p| {
            Ok::<Vec<u8>, std::io::Error>(read_mpq(&mut chain, &gamedir, p))
        })
        .expect("装载 FDF 定义");
        let compiler = defs.compiler().expect("构造 TreeCompiler");
        let strings = compiler.strings().expect("串域");
        let resolve = |k: &str| {
            strings
                .resolve(k)
                .map(str::to_string)
                .unwrap_or_else(|_| k.to_string())
        };

        let mut chat = LanChatroomState::default();
        chat.teamsetup_ui = TeamSetupUiState::build(&compiler, &dfa, &faces, &resolve);
        assert!(
            chat.teamsetup_ui.template.is_some(),
            "真语料下 PlayerSlot.fdf 必须成功编译"
        );
        chat.open_hosted("%s's Game", "玩家测试", None, None, 0x648, 1, 8);
        assert_eq!(chat.slots.len(), 2);

        let game = compiler
            .build("GameChatroom", &dfa, &faces)
            .expect("编译 GameChatroom");
        let game_def = def_node_from_tree(&game, game.root());
        let mut game_arena = FrameArena::new();
        let game_root = game_arena.build_from_defs(&game_def);
        let ov = war3::render::frameui::WidgetRenderOverlay::default();
        let rects = war3::render::frameui::layout_px_rects_with_widgets(
            &game_arena,
            &game,
            game_root,
            HOST,
            UI_SCALE,
            &ov,
        );
        let ts_px = rects
            .iter()
            .find_map(|&(fid, r)| {
                (game_arena.body(fid).fdf_name.as_deref() == Some("TeamSetupContainer"))
                    .then_some(r)
            })
            .expect("GameChatroom 应含 TeamSetupContainer");
        Self {
            chain,
            gamedir,
            chat,
            game,
            game_arena,
            game_root,
            ts_px,
        }
    }

    /// `PlayerSlot` 模板子帧在宿主像素空间的矩形（`row`＝行矩形，`name`＝控件帧名）。
    fn control_rect(&self, row: [f32; 4], name: &str) -> [f32; 4] {
        let tmpl = self.chat.teamsetup_ui.template.as_ref().unwrap();
        let p_def = def_node_from_tree(tmpl, tmpl.root());
        let mut p_arena = FrameArena::new();
        let p_root = p_arena.build_from_defs(&p_def);
        let ov = war3::render::frameui::WidgetRenderOverlay::default();
        let p_rects = war3::render::frameui::layout_px_rects_with_widgets(
            &p_arena,
            tmpl,
            p_root,
            SubScreenInstance::root_rect(row, HOST),
            UI_SCALE,
            &ov,
        );
        let r = p_rects
            .iter()
            .find_map(|&(fid, r)| {
                (p_arena.body(fid).fdf_name.as_deref() == Some(name)).then_some(r)
            })
            .unwrap_or_else(|| panic!("PlayerSlot 应含 {name}"));
        [row[0] + r[0], row[1] + r[1], row[0] + r[2], row[1] + r[3]]
    }

    fn rows(&self) -> Vec<[f32; 4]> {
        compute_teamsetup_layout(
            self.ts_px,
            UI_SCALE,
            &self.chat.slots,
            self.chat.map_lobby_meta.as_ref(),
            &self.chat.teamsetup_ui.strings,
        )
        .rows
        .into_iter()
        .map(|r| r.rect_px)
        .collect()
    }

    /// 点击宿主像素坐标并返回展开的弹窗（未展开即 panic）。
    fn press_popup(
        &mut self,
        x: f32,
        y: f32,
    ) -> war3::menuflow::lan::teamsetup_ui::ActiveSlotPopup {
        let (handled, mut_kind) = self.chat.handle_mouse_press_ex(
            &self.game_arena,
            &self.game,
            self.game_root,
            HOST,
            UI_SCALE,
            x,
            y,
        );
        assert!(handled);
        assert_eq!(
            mut_kind,
            Some(war3::menuflow::lan::teamsetup_ui::SlotMutation::VisualOnly)
        );
        self.chat
            .teamsetup_ui
            .active_popup
            .clone()
            .unwrap_or_else(|| panic!("点击 ({x},{y}) 应展开弹窗"))
    }

    /// 点击容器外关闭弹窗。
    fn close_popup(&mut self) {
        let _ = self.chat.handle_mouse_press_ex(
            &self.game_arena,
            &self.game,
            self.game_root,
            HOST,
            UI_SCALE,
            2.0,
            2.0,
        );
        assert!(
            self.chat.teamsetup_ui.active_popup.is_none(),
            "弹窗应已关闭"
        );
    }
}

/// T1：FDF `RacePopupMenuMenu` 静态 `MenuItem` 文件序 ↔ `RACE_MENU_KEYS` ↔ 载入屏字节表三源闭合。
#[test]
fn t1_race_menu_order_closes_across_three_sources() {
    // 产品缺省英文串表序（无 FDF 单测回退路径）。
    let defaults = TeamSetupStrings::default();
    let want = ["Random", "Human", "Orc", "Undead", "Night Elf"];
    for (i, w) in want.iter().enumerate() {
        assert_eq!(defaults.race_items[i], *w, "缺省 race_items[{i}]");
    }
    // 选项序↔位码往返（FUN_6f298560 × FUN_6f29cd20 数值表不变）。
    for opt in 0..5u32 {
        assert_eq!(
            race_menu_index(race_code_of_option(opt) as u8),
            opt as usize,
            "选项 {opt} 往返"
        );
    }

    if !corpus_available() {
        println!("SKIP t1 语料段: 语料根缺席 ({CORPUS})");
        return;
    }
    let root = Path::new(CORPUS);
    let gamedir_str = format!("{}\\", root.canonicalize().unwrap().to_string_lossy());
    let mut chain = ArchiveChain::new();
    let opened = open_install_root_default(&gamedir_str, &mut chain).expect("打开安装根");
    let gamedir = PathBuf::from(opened.root.base());
    let fdf = read_mpq(&mut chain, &gamedir, "UI\\FrameDef\\Glue\\PlayerSlot.fdf");
    let digest: String = common::sha256(&fdf)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(digest, PLAYERSLOT_FDF_SHA256, "PlayerSlot.fdf 语料身份");
    let text = String::from_utf8_lossy(&fdf).into_owned();
    let race_block = frame_block(&text, "MENU", "RacePopupMenuMenu");
    let items = quoted_values(race_block, "MenuItem");
    assert_eq!(
        items,
        vec!["RANDOM", "HUMAN", "ORC", "UNDEAD", "NIGHT_ELF"],
        "RacePopupMenuMenu MenuItem 文件序"
    );
    assert_eq!(RACE_MENU_KEYS.as_slice(), items.as_slice());
    // 载入屏字节表（E-0287D 事实⑱）独立单源：位码→族名键。
    for code in [1u8, 2, 4, 8, 0x20, 0x41, 0x48, 0x60] {
        assert_eq!(
            RACE_MENU_KEYS[race_menu_index(code)],
            race_code_to_key(code as u32),
            "位码 {code:#x}"
        );
    }
}

/// T2：`.w3i` 玩家 race 枚举（1=Human, 2=Orc, 3=Undead, 4=NightElf）→ 槽记录位码
/// （1/2/8/4）；真语料 DotA v6.83d：近卫（w3i race 4）＝4、天灾（race 3）＝8，下拉标题族名对应。
#[test]
fn t2_w3i_race_enum_maps_to_slot_race_codes() {
    let w3i = build_w3i(&[1, 2, 3, 4]);
    let meta = parse_map_lobby_meta(&w3i, None).expect("应解析出 MapLobbyMeta");
    assert!(meta.fixed_player_settings);
    let races: Vec<u8> = meta.initial_slots.iter().map(|s| s.race).collect();
    assert_eq!(races, vec![1, 2, 8, 4], "w3i race 枚举→位码");

    if !Path::new(DOTA_MAP).exists() {
        println!("SKIP t2 DotA 段: 地图缺席 ({DOTA_MAP})");
        return;
    }
    let mut arc = war3::mapload::MapArchive::open(Path::new(DOTA_MAP)).expect("打开 DotA v6.83d");
    let w3i = arc.read(b"war3map.w3i").expect("war3map.w3i");
    let wts = arc.read(b"war3map.wts").ok().map(|b| WtsTable::parse(&b));
    let meta = parse_map_lobby_meta(&w3i, wts.as_ref()).expect("DotA lobby meta");
    assert!(meta.is_custom_forces && meta.fixed_player_settings);
    assert_eq!(meta.team_count, 2);
    assert_eq!(meta.initial_slots.len(), 10);
    let strings = TeamSetupStrings::default();
    for rec in &meta.initial_slots {
        let want = match rec.team {
            0 => (4u8, "Night Elf"), // The Sentinel（近卫＝暗夜）
            1 => (8u8, "Undead"),    // The Scourge（天灾＝不死）
            other => panic!("非预期队伍 {other}"),
        };
        assert_eq!(rec.race, want.0, "队伍 {} 槽位码", rec.team);
        assert_eq!(
            strings.race_items[race_menu_index(rec.race)],
            want.1,
            "队伍 {} 下拉标题族名",
            rec.team
        );
    }
}

/// T3：真语料点击链——五组弹窗两族分型：内嵌 `CMenu` 三族几何＝`CMenu::Layout` 式
/// （模板 `MenuItemHeight`/`MenuBorder`、`OpenMenu` 钉宽＝下拉钮宽）；`CTeamColorMenu` 族
/// ＝槽55 高度式。模板常量由语料块独立读出后再钉字面值。
#[test]
fn t3_click_chain_two_popup_families_geometry() {
    if !corpus_available() {
        println!("SKIP t3: 语料根缺席 ({CORPUS})");
        return;
    }
    let mut fx = Fixture::open();
    let ui = &fx.chat.teamsetup_ui;
    assert!(matches!(ui.active_popup, None), "初始无展开弹窗");
    // 两族模板均编译在位。
    assert_eq!(
        {
            let mut keys: Vec<&str> = ui.cmenu_styles.keys().copied().collect();
            keys.sort_unstable();
            keys
        },
        vec!["HandicapMenu", "NameMenu", "RaceMenu"]
    );
    assert!(ui.teamcolor_menu.is_some(), "TeamColorMenu 模板须编译");

    // 语料模板常量（StandardPopupMenuMenuTemplate）。
    let fdf = read_mpq(
        &mut fx.chain,
        &fx.gamedir,
        "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
    );
    let text = String::from_utf8_lossy(&fdf).into_owned();
    let tpl = frame_block(&text, "MENU", "StandardPopupMenuMenuTemplate");
    let item_height = numeric_values(tpl, "MenuItemHeight")[0];
    let border = numeric_values(tpl, "MenuBorder")[0];
    let hl = numeric_values(tpl, "MenuTextHighlightColor");
    assert_eq!(item_height, 0.014);
    assert_eq!(border, 0.009);
    assert_eq!(hl, vec![0.99, 0.827, 0.0705, 1.0]);
    let byte = |c: f32| (c * 255.0) as u32 & 0xFF;
    let highlight_argb = byte(hl[3]) << 24 | byte(hl[0]) << 16 | byte(hl[1]) << 8 | byte(hl[2]);
    assert_eq!(highlight_argb, 0xFF_FC_D2_11);

    fx.chat.slots[1].slot_status = 0; // 房主可经 NameMenu 改槽 1 槽态
    let rows = fx.rows();
    assert_eq!(rows.len(), 2);

    for (row, control, kind, n, cmenu) in [
        (1usize, "NameMenu", SlotPopupKind::Name, 5usize, true),
        (0, "RaceMenu", SlotPopupKind::Race, 5, true),
        (0, "HandicapMenu", SlotPopupKind::Handicap, 6, true),
        (0, "TeamButton", SlotPopupKind::Team, 2, false),
        (0, "ColorButton", SlotPopupKind::Color, 12, false),
    ] {
        let btn = fx.control_rect(rows[row], control);
        let popup = fx.press_popup((btn[0] + btn[2]) * 0.5, (btn[1] + btn[3]) * 0.5);
        assert_eq!(popup.kind, kind, "{control}");
        assert_eq!(popup.slot_idx, row, "{control}");
        assert_eq!(popup.item_pxs.len(), n, "{control} 条目数");
        let m = popup.menu_px;
        let btn_w = btn[2] - btn[0];
        // 翻向门下方容得下 ⇒ 紧贴下拉钮底沿向下展开；宽＝钮宽。
        assert!((m[1] - btn[3]).abs() < 1e-3, "{control} 弹窗顶沿应贴钮底沿");
        assert!(
            (m[2] - m[0] - btn_w).abs() < 1e-3,
            "{control} 弹窗宽 {m:?} 应等于钮宽 {btn_w}"
        );
        if cmenu {
            // H = n × MenuItemHeight + 2 × MenuBorder（CMenu::Layout）。
            let want_h = (n as f32 * item_height + 2.0 * border) * UI_SCALE;
            assert!(
                (m[3] - m[1] - want_h).abs() < 1e-3,
                "{control} 弹窗高 {}≠{want_h}",
                m[3] - m[1]
            );
            let face = match &popup.face {
                PopupFace::CMenu(f) => f,
                other => panic!("{control} 应为内嵌 CMenu 族，实得 {other:?}"),
            };
            assert_eq!(
                face.backdrop_frame.as_deref(),
                Some("StandardPopupMenuMenuBackdropTemplate")
            );
            assert_eq!(face.highlight_argb, highlight_argb);
            assert_eq!(
                face.item_font_height, 0.0,
                "MenuFontHeight 未设＝父链模板字号"
            );
            let border_px = border * UI_SCALE;
            let ih_px = item_height * UI_SCALE;
            for (i, &ir) in popup.item_pxs.iter().enumerate() {
                let want_top = m[1] + border_px + i as f32 * ih_px;
                assert!(
                    (ir[1] - want_top).abs() < 1e-3,
                    "{control} 条目 {i} 纵向位置"
                );
                assert!(
                    (ir[3] - ir[1] - ih_px).abs() < 1e-3,
                    "{control} 条目 {i} 高"
                );
                assert!(
                    (ir[0] - (m[0] + border_px)).abs() < 1e-3,
                    "{control} 条目 {i} 左沿"
                );
                assert!(
                    (ir[2] - (m[2] - border_px)).abs() < 1e-3,
                    "{control} 条目 {i} 右沿"
                );
            }
        } else {
            let face = match &popup.face {
                PopupFace::TeamColor(f) => f,
                other => panic!("{control} 应为 TeamColor 族，实得 {other:?}"),
            };
            assert_eq!(
                face.backdrop_frame.as_deref(),
                Some(TEAMCOLOR_MENU_BACKDROP_FRAME)
            );
            let want_h = teamcolor_menu_height_ui(n as u32) * UI_SCALE;
            assert!((m[3] - m[1] - want_h).abs() < 0.05, "{control} 弹窗高");
            // 条目高 13px、上内缩 8px、底余量 10.5px（E-0287 事实②）。
            for (i, &ir) in popup.item_pxs.iter().enumerate() {
                assert!((ir[3] - ir[1] - 13.0).abs() < 1e-3, "{control} 条目 {i} 高");
                assert!((ir[1] - (m[1] + 8.0 + i as f32 * 13.0)).abs() < 1e-3);
            }
            let last = popup.item_pxs[n - 1];
            assert!((m[3] - last[3] - 10.5).abs() < 0.05, "{control} 底部余量");
            // 宽＝触发钮矩形宽（`FUN_6f29eac0`；`0.08f` 仅无矩形时回退）：颜色钮 0.04 的
            // 弹窗即 40px——旧承载 `max(钮宽, 0.08)` 撑到 80px（负钉）。
            assert_eq!(
                btn_w,
                if kind == SlotPopupKind::Color {
                    40.0
                } else {
                    80.0
                }
            );
            if kind == SlotPopupKind::Color {
                assert!(
                    (m[2] - m[0] - 40.0).abs() < 1e-3,
                    "颜色弹窗宽不得被回退值撑大"
                );
            }
        }
        // 结构性：弹窗不越出宿主。
        assert!(
            m[1] >= 0.0 && m[3] <= HOST.c[2] - HOST.c[0] + 1e-3,
            "{control} {m:?}"
        );
        fx.close_popup();
    }
}

/// T4：`FUN_6f298ec0`——电脑槽（`[+0x184]∈{2,3,4}`）的队伍下拉不含观战/裁判项；
/// 人类槽与空槽在大厅开观战/裁判时含该项。
#[test]
fn t4_computer_slot_team_popup_excludes_observer() {
    if !corpus_available() {
        println!("SKIP t4: 语料根缺席 ({CORPUS})");
        return;
    }
    let mut fx = Fixture::open();
    // 大厅旗：观战开（(adv & 0x30) == 0x20）。
    fx.chat.adv_flags = (0x648 & !0x30) | 0x20;
    let rows = fx.rows();
    let team_btn = fx.control_rect(rows[1], "TeamButton");
    let team_cx = (team_btn[0] + team_btn[2]) * 0.5;
    let team_cy = (team_btn[1] + team_btn[3]) * 0.5;
    let strings = fx.chat.teamsetup_ui.strings.clone();

    // 电脑槽（Computer Normal：status 2 / is_comp 1 / ai 1）。
    {
        let s = &mut fx.chat.slots[1];
        s.slot_status = 2;
        s.is_computer = 1;
        s.ai_difficulty = 1;
        s.player_id = 0;
    }
    let popup = fx.press_popup(team_cx, team_cy);
    assert_eq!(popup.kind, SlotPopupKind::Team);
    assert_eq!(popup.team_values, vec![0, 1], "电脑槽队伍下拉不得含观战项");
    assert_eq!(popup.labels.len(), 2);
    fx.close_popup();

    // 三档电脑逐一核。
    for ai in [0u8, 1, 2] {
        let s = &mut fx.chat.slots[1];
        s.slot_status = 2;
        s.is_computer = 1;
        s.ai_difficulty = ai;
        let popup = fx.press_popup(team_cx, team_cy);
        assert_eq!(popup.team_values, vec![0, 1], "电脑档 {ai}");
        fx.close_popup();
    }

    // 空槽按显隐矩阵（`FUN_6f29cfe0`）只有名称钮——人类槽（name_idx=-1）才带队伍钮：
    // 房主自己的槽（行 0）核人类槽含观战项。
    {
        let s = &mut fx.chat.slots[1];
        s.slot_status = 0;
        s.is_computer = 0;
        s.ai_difficulty = 0;
    }
    let host_btn = fx.control_rect(rows[0], "TeamButton");
    let host_cx = (host_btn[0] + host_btn[2]) * 0.5;
    let host_cy = (host_btn[1] + host_btn[3]) * 0.5;
    let popup = fx.press_popup(host_cx, host_cy);
    assert_eq!(popup.slot_idx, 0);
    assert_eq!(popup.team_values, vec![0, 1, TEAM_OBSERVER_SENTINEL]);
    assert_eq!(popup.labels[2], strings.observer);
    fx.close_popup();

    // 裁判旗（0x400000）：人类槽含裁判项，电脑槽仍不含。
    fx.chat.adv_flags = 0x648 | 0x4000_00;
    let popup = fx.press_popup(host_cx, host_cy);
    assert_eq!(popup.team_values, vec![0, 1, TEAM_OBSERVER_SENTINEL]);
    assert_eq!(popup.labels[2], strings.referee);
    fx.close_popup();
    {
        let s = &mut fx.chat.slots[1];
        s.slot_status = 2;
        s.is_computer = 1;
        s.ai_difficulty = 2;
    }
    let popup = fx.press_popup(team_cx, team_cy);
    assert_eq!(popup.slot_idx, 1);
    assert_eq!(
        popup.team_values,
        vec![0, 1],
        "电脑槽（裁判旗）不得含裁判项"
    );
    fx.close_popup();
}
