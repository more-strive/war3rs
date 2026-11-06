//! HUD 控制台真图抽取：游戏目录 MPQ 里的 `HumanUITile04`（背板条带）
//! 与 `human-transport-slot`（格子金边框）解码直传。
//!
//! 只做「捞图」不做「加工」——裁剪/平铺/挂载在 w3render 客户端侧
//! （与装载屏同一分工：宿主解图，客户端摆挂，w3render 不碰 w3mpq）。

use std::path::Path;

use w3mpq::{Archive, VirtualFileSystem as _};

use super::open_cascade;

/// 控制台拉伸段（原生 64×512）
const TILE_PATH: &str = "UI\\Console\\Human\\HumanUITile04.blp";

/// 格子框（原生 64×64）：技能/物品格与头像框的金边框。原版运输装载格
/// 件——1.26 的 fdf 集里没有命令按钮框（FrameDef.toc 全集实证，
/// CommandButton 模板为引擎内置），Widgets\Console 全目录 107 张仅此
/// 一件真实格子框，风格同族（金边环 + 软角 + alpha224 黑垫）
const SLOT_FRAME_PATH: &str = "UI\\Widgets\\Console\\Human\\human-transport-slot.blp";

/// 从级联抽控制台贴图。级联开不了/档不存在/解码失败都 `None`——
/// HUD 命令栏回退色块（美术增益不是门槛）。
#[allow(dead_code)] // bin 侧 render.rs 的 watch_run 是唯一消费者（lib 目标不见它）——sound_probe 同款记档
pub(crate) fn console_tile(game: &Path) -> Option<w3formats::blp::Texture> {
    let arcs: Vec<Archive> = open_cascade(game).ok()?;
    // 级联倒序 = 覆盖优先（sound_probe 同款读法）
    let bytes = arcs
        .iter()
        .rev()
        .find_map(|a| a.read_file(TILE_PATH).ok())?;
    w3formats::blp::Blp::parse(&bytes).ok()?.decode(0).ok()
}

/// 从级联抽格子框。缺席 = None（格子回退程序色块边框，与背板独立降级）。
#[allow(dead_code)] // 同 console_tile 记档
pub(crate) fn slot_frame(game: &Path) -> Option<w3formats::blp::Texture> {
    let arcs: Vec<Archive> = open_cascade(game).ok()?;
    let bytes = arcs
        .iter()
        .rev()
        .find_map(|a| a.read_file(SLOT_FRAME_PATH).ok())?;
    w3formats::blp::Blp::parse(&bytes).ok()?.decode(0).ok()
}

/// 控制台皮肤整装（背板 Tile04 + 格子框，两件独立降级）：背板是皮的
/// 必要件（无背板不出皮），框是增强件（缺席保持无框——框失败不连坐）。
#[cfg(feature = "window")] // bin 侧 render.rs 的 watch_run（window 门）是唯一消费者
#[allow(dead_code)] // lib 目标含 window 特性时也见不到 mod render（console_tile 同款记档）
pub(crate) fn console_skin(game: &Path) -> Option<w3render::app::ConsoleSkin> {
    let skin = w3render::app::ConsoleSkin::new(console_tile(game)?)?;
    Some(match slot_frame(game) {
        Some(frame) => skin.with_slot_frame(frame),
        None => skin,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
