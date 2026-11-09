//! Native FDF console layers; UV cropping happens once at startup.
use super::super::tex::image_from_texture;
use bevy::prelude::*;
use w3formats::{
    blp::Texture,
    fdf::layout::{Anchor, TextureLayout},
};

pub struct ConsolePiece {
    pub layout: TextureLayout,
    pub texture: Texture,
}

#[derive(Component)]
struct NativeConsoleTexture;

pub(super) fn mount(commands: &mut Commands, images: &mut Assets<Image>, pieces: &[ConsolePiece]) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            ZIndex(-2),
        ))
        .with_children(|root| {
            for piece in pieces {
                let l = &piece.layout;
                let [u0, u1, v0, v1] = l.uv;
                let t = &piece.texture;
                let x0 = (u0 * t.width as f32).round() as u32;
                let x1 = (u1 * t.width as f32).round() as u32;
                let y0 = (v0 * t.height as f32).round() as u32;
                let y1 = (v1 * t.height as f32).round() as u32;
                if x1 <= x0 || y1 <= y0 || x1 > t.width || y1 > t.height {
                    continue;
                }
                let mut rgba = Vec::new();
                for y in y0..y1 {
                    let start = ((y * t.width + x0) * 4) as usize;
                    rgba.extend_from_slice(&t.rgba[start..start + ((x1 - x0) * 4) as usize]);
                }
                let cropped = Texture {
                    width: x1 - x0,
                    height: y1 - y0,
                    rgba,
                };
                let mut node = Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(l.size[0] / 0.8 * 100.0),
                    height: Val::Percent(l.size[1] / 0.6 * 100.0),
                    ..default()
                };
                match l.anchor {
                    Anchor::TopLeft | Anchor::BottomLeft => {
                        node.left = Val::Percent(l.offset[0] / 0.8 * 100.0)
                    }
                    Anchor::TopRight | Anchor::BottomRight => {
                        node.right = Val::Percent(-l.offset[0] / 0.8 * 100.0)
                    }
                }
                match l.anchor {
                    Anchor::TopLeft | Anchor::TopRight => {
                        node.top = Val::Percent(-l.offset[1] / 0.6 * 100.0)
                    }
                    Anchor::BottomLeft | Anchor::BottomRight => {
                        node.bottom = Val::Percent(l.offset[1] / 0.6 * 100.0)
                    }
                }
                root.spawn((
                    NativeConsoleTexture,
                    node,
                    ImageNode {
                        image: images.add(image_from_texture(&cropped)),
                        // FDF explicitly defines both dimensions. Auto preserves
                        // source aspect ratio and letterboxes widescreen pieces.
                        image_mode: NodeImageMode::Stretch,
                        ..default()
                    },
                ));
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_piece_uses_fdf_crop_and_edge_anchor() {
        let mut world = World::new();
        let mut images = Assets::<Image>::default();
        let piece = ConsolePiece {
            layout: TextureLayout {
                file: "ConsoleTexture04".into(),
                size: [0.032, 0.176],
                uv: [0.0, 1.0, 0.5, 1.0],
                anchor: Anchor::BottomRight,
                offset: [-0.032, 0.0],
                alpha_mode: Some("ALPHAKEY".into()),
            },
            texture: Texture {
                width: 2,
                height: 2,
                rgba: vec![1, 2, 3, 255, 4, 5, 6, 255, 7, 8, 9, 0, 10, 11, 12, 255],
            },
        };
        mount(&mut world.commands(), &mut images, &[piece]);
        world.flush();
        let mut query = world.query_filtered::<(&Node, &ImageNode), With<NativeConsoleTexture>>();
        let (node, image) = query.single(&world).unwrap();
        assert!(matches!(node.right, Val::Percent(v) if (v - 4.0).abs() < 0.00001));
        assert_eq!(node.bottom, Val::Percent(0.0));
        assert!(matches!(image.image_mode, NodeImageMode::Stretch));
        let texture = images.get(&image.image).unwrap();
        assert_eq!(texture.size(), UVec2::new(2, 1));
        assert_eq!(
            texture.data.as_deref().unwrap(),
            &[7, 8, 9, 0, 10, 11, 12, 255]
        );
    }
}
