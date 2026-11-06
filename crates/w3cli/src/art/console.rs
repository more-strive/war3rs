//! HUD 控制台背板抽取：游戏目录 MPQ 里的 `HumanUITile04` 解码直传。
//!
//! 只做「捞图」不做「加工」——裁剪/平铺/挂载在 w3render 客户端侧
//! （与装载屏同一分工：宿主解图，客户端摆挂，w3render 不碰 w3mpq）。

use std::path::Path;

use w3mpq::{Archive, VirtualFileSystem as _};

use super::open_cascade;

/// 控制台拉伸段（原生 64×512）
const TILE_PATH: &str = "UI\\Console\\Human\\HumanUITile04.blp";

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
}
