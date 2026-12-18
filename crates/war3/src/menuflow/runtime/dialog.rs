//! DialogWar3 的宿主布局。绘制和按钮命中使用同一对话框矩形。

use crate::fdf::layout::{LayoutRect, UiScale};
use crate::fdf::tree::FrameTree;
use crate::render::{DrawList, DrawQuad, SOLID_WHITE_TEX_KEY, UI_TEXTURE_FLAGS_BASE};

/// E-0209：DIALOG 内建背板以 SetAllPoints 填充对话框。
pub(in crate::menuflow) fn bind_backdrop(tree: &mut FrameTree) {
    let root = tree.root();
    let backdrop = tree
        .node(root)
        .and_then(|node| crate::render::frameui::widgets::node_str_prop(node, "DialogBackdrop"))
        .and_then(|name| tree.named(name).find(|node| node.parent == Some(root)))
        .map(|node| node.id);
    if let Some(node) = backdrop.and_then(|id| tree.node_mut(id)) {
        node.layout.set_all_points = true;
    }
}

/// E-0178：自身中心锚到宿主中心。E-0246、E-0331：设置文案后按文字高写窗高。
pub(in crate::menuflow) fn bounds(
    tree: &FrameTree,
    host: LayoutRect,
    scale: UiScale,
) -> Option<(LayoutRect, [f32; 2])> {
    let root = tree.node(tree.root())?;
    let text = tree.named("DialogText").next()?;
    let width = root.layout.width? as f32 * scale.x;
    let height = crate::dialog::face::dialog_scale(text.layout.height? as f32) * scale.y;
    let center_x = (host.c[1] + host.c[3]) * 0.5;
    let center_y = (host.c[0] + host.c[2]) * 0.5;
    let rect = LayoutRect {
        c: [
            center_y - height * 0.5,
            center_x - width * 0.5,
            center_y + height * 0.5,
            center_x + width * 0.5,
        ],
    };
    Some((rect, [rect.c[1] - host.c[1], host.c[2] - rect.c[2]]))
}

/// E-0178：CDialogWar3 投影到整屏的 0xaa000000 遮罩先于对话框显示。
pub(super) fn add_scrim(list: &mut DrawList, host: LayoutRect) {
    let texture = list.textures.len() as u32;
    list.textures.push(SOLID_WHITE_TEX_KEY.to_owned());
    list.texture_flags.push(UI_TEXTURE_FLAGS_BASE);
    list.quads.insert(
        0,
        DrawQuad {
            dst: [0.0, 0.0, host.c[3] - host.c[1], host.c[2] - host.c[0]],
            uv: [0.0, 0.0, 1.0, 1.0],
            uv_corners: None,
            texture,
            color: [0.0, 0.0, 0.0, 170.0 / 255.0],
            frame_alpha: 1.0,
            z: None,
        },
    );
}
