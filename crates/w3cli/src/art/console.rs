//! HUD 控制台真图抽取：游戏目录 MPQ 里的 `HumanUITile04`（背板条带）、
//! `human-transport-slot`（格子金边框）与 `HumanUITile01`（小地图块）
//! 解码直传。
//!
//! 只做「捞图」不做「加工」——裁剪/平铺/挂载在 w3render 客户端侧
//! （与装载屏同一分工：宿主解图，客户端摆挂，w3render 不碰 w3mpq）。

use std::path::Path;

use w3mpq::{Archive, VirtualFileSystem as _};

use super::open_cascade;

/// 控制台拉伸段（原生 64×512）
const TILE_PATH: &str = "UI\\Console\\Human\\HumanUITile04.blp";

/// 小地图块（原生 512×512）：ConsoleUI.fdf 里 Tile01 底带锚
/// BOTTOMLEFT——即小地图所在块（石垛顶梁 + 左墙 + 透明腔，实拍兽人
/// UI 左下角对证；腔内由引擎画地形，真图侧只取框料）
const MM_TILE_PATH: &str = "UI\\Console\\Human\\HumanUITile01.blp";

/// 格子框（原生 64×64）：技能/物品格与头像框的金边框。原版运输装载格
/// 件——1.26 的 fdf 集里没有命令按钮框（FrameDef.toc 全集实证，
/// CommandButton 模板为引擎内置），Widgets\Console 全目录 107 张仅此
/// 一件真实格子框，风格同族（金边环 + 软角 + alpha224 黑垫）
const SLOT_FRAME_PATH: &str = "UI\\Widgets\\Console\\Human\\human-transport-slot.blp";

/// 级联倒序取档解 BLP（覆盖优先，sound_probe 同款读法）：级联开不了/
/// 档不存在/解码失败都 `None`——美术增益不是门槛，各调用方独立降级
fn pick(game: &Path, path: &str) -> Option<w3formats::blp::Texture> {
    let arcs: Vec<Archive> = open_cascade(game).ok()?;
    let bytes = arcs.iter().rev().find_map(|a| a.read_file(path).ok())?;
    w3formats::blp::Blp::parse(&bytes).ok()?.decode(0).ok()
}

/// 从级联抽控制台贴图。缺席 = None——HUD 命令栏回退色块。
#[allow(dead_code)] // bin 侧 render.rs 的 watch_run 是唯一消费者（lib 目标不见它）——sound_probe 同款记档
pub(crate) fn console_tile(game: &Path) -> Option<w3formats::blp::Texture> {
    pick(game, TILE_PATH)
}

/// 从级联抽格子框。缺席 = None（格子回退程序色块边框，与背板独立降级）。
#[allow(dead_code)] // 同 console_tile 记档
pub(crate) fn slot_frame(game: &Path) -> Option<w3formats::blp::Texture> {
    pick(game, SLOT_FRAME_PATH)
}

/// 从级联抽小地图块。缺席 = None（小地图回退程序色块边框，独立降级）。
#[allow(dead_code)] // 同 console_tile 记档
pub(crate) fn minimap_frame(game: &Path) -> Option<w3formats::blp::Texture> {
    pick(game, MM_TILE_PATH)
}

/// 控制台皮肤整装（背板 Tile04 + 格子框 + 小地图框，三件独立降级）：
/// 背板是皮的必要件（无背板不出皮），两框是增强件（缺席保持现状——
/// 框失败不连坐）。小地图框并入此处组装（而非 render.rs 接线）——
/// render.rs 是 3D 单位窗占用面，本刀零改它。
#[cfg(feature = "window")] // bin 侧 render.rs 的 watch_run（window 门）是唯一消费者
#[allow(dead_code)] // lib 目标含 window 特性时也见不到 mod render（console_tile 同款记档）
pub(crate) fn console_skin(game: &Path) -> Option<w3render::app::ConsoleSkin> {
    let skin = w3render::app::ConsoleSkin::new(console_tile(game)?)?;
    let archives = open_cascade(game).ok()?;
    let header_layout =
        super::fdf::load_with_includes(&archives, "UI\\FrameDef\\UI\\UpperButtonBar.fdf")
            .ok()
            .and_then(|entries| w3formats::fdf::layout::upper_button_bar(&entries).ok());
    let resource_layout =
        super::fdf::load_with_includes(&archives, "UI\\FrameDef\\UI\\ResourceBar.fdf")
            .ok()
            .and_then(|entries| w3formats::fdf::layout::resource_bar(&entries).ok());
    let skin = match pick(
        game,
        "UI\\Widgets\\Console\\Human\\human-console-buttonstates2.blp",
    ) {
        Some(texture) => skin.with_header_button(texture),
        None => skin,
    };
    let skin = skin.with_resource_icons([
        pick(game, "UI\\Feedback\\Resources\\ResourceGold.blp"),
        pick(game, "UI\\Feedback\\Resources\\ResourceLumber.blp"),
        pick(game, "UI\\Feedback\\Resources\\ResourceSupply.blp"),
    ]);
    let skin = match header_layout {
        Some(layout) => skin.with_header_layout(layout),
        None => skin,
    };
    let skin = match resource_layout {
        Some(layout) => skin.with_resource_layout(layout),
        None => skin,
    };
    let skin = match native_pieces(game) {
        Some(pieces) => skin.with_native_layout(pieces),
        None => skin,
    };
    let skin = match slot_frame(game) {
        Some(frame) => skin.with_slot_frame(frame),
        None => skin,
    };
    Some(match minimap_frame(game) {
        Some(frame) => skin.with_minimap_frame(frame),
        None => skin,
    })
}

#[cfg(feature = "window")]
fn native_pieces(game: &Path) -> Option<Vec<w3render::app::ConsolePiece>> {
    let archives = open_cascade(game).ok()?;
    let tree = super::fdf::load_with_includes(&archives, "UI\\FrameDef\\UI\\ConsoleUI.fdf").ok()?;
    let layouts = w3formats::fdf::layout::console_textures(&tree).ok()?;
    layouts
        .into_iter()
        .map(|layout| {
            let index = layout.file.strip_prefix("ConsoleTexture")?;
            let path = format!("UI\\Console\\Human\\HumanUITile{index}.blp");
            let texture = pick(game, &path)?;
            Some(w3render::app::ConsolePiece { layout, texture })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "window")]
    #[test]
    fn native_console_layout_from_real_install() {
        let dir = game_dir().expect("native layout validation requires installation");
        let pieces = native_pieces(&dir).expect("ConsoleUI and all four textures must load");
        assert_eq!(pieces.len(), 9);
        assert_eq!(pieces[0].layout.size, [0.256, 0.032]);
        assert_eq!(pieces[5].layout.size, [0.256, 0.176]);
        assert_eq!(pieces[8].texture.width, 64);
    }

    #[cfg(feature = "window")]
    #[test]
    fn top_bar_layouts_load_from_effective_mpq() {
        let Some(dir) = game_dir() else { return };
        let archives = open_cascade(&dir).unwrap();
        let header = super::super::fdf::load_with_includes(
            &archives,
            "UI\\FrameDef\\UI\\UpperButtonBar.fdf",
        )
        .unwrap();
        let header = w3formats::fdf::layout::upper_button_bar(&header).unwrap();
        assert_eq!(header.size, [0.34, 0.022]);
        assert_eq!(header.buttons.len(), 4);
        let resources =
            super::super::fdf::load_with_includes(&archives, "UI\\FrameDef\\UI\\ResourceBar.fdf")
                .unwrap();
        let resources = w3formats::fdf::layout::resource_bar(&resources).unwrap();
        assert_eq!(resources.icon_size, [0.01640625; 2]);
        assert_eq!(resources.cells[0].text_top, 0.003125);
        assert!(console_skin(&dir).is_some());
    }

    fn game_dir() -> Option<std::path::PathBuf> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../testdata/WarcraftIIIFrozenThrone");
        dir.is_dir().then_some(dir)
    }

    /// 真档级联：HumanUITile04 解出原生 64×512（w3render 挂载侧的
    /// 裁剪平铺吃这个尺寸，异形由 `ConsoleSkin::new` 拦）
    #[test]
    fn console_tile_from_real_install() {
        let Some(dir) = game_dir() else {
            eprintln!("跳过：缺游戏安装目录");
            return;
        };
        let tex = console_tile(&dir).expect("war3.mpq 应含 HumanUITile04");
        assert_eq!((tex.width, tex.height), (64, 512));
    }

    /// 真档级联：transport-slot 解出原生 64×64（w3render 框闸吃这个
    /// 尺寸；金边环 + alpha224 黑垫结构——挂载侧按原版层级直接铺用）
    #[test]
    fn slot_frame_from_real_install() {
        let Some(dir) = game_dir() else {
            eprintln!("跳过：缺游戏安装目录");
            return;
        };
        let tex = slot_frame(&dir).expect("war3.mpq 应含 human-transport-slot");
        assert_eq!((tex.width, tex.height), (64, 64));
    }

    /// 真档级联：HumanUITile01 解出原生 512×512（w3render 环拼闸吃这个
    /// 尺寸——石垛顶梁/左墙/透明腔的源几何全按 512 坐标系锁定）
    #[test]
    fn minimap_frame_from_real_install() {
        let Some(dir) = game_dir() else {
            eprintln!("跳过：缺游戏安装目录");
            return;
        };
        let tex = minimap_frame(&dir).expect("war3.mpq 应含 HumanUITile01");
        assert_eq!((tex.width, tex.height), (512, 512));
    }
}
