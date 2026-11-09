//! UpperButtonBarFrame geometry from UI/FrameDef/UI/UpperButtonBar.fdf.
//! Panels are not implemented yet, so these labels use the FDF disabled color.
use bevy::prelude::*;

#[derive(Component)]
struct HeaderBar;
#[derive(Component)]
pub(super) struct HeaderButton;

pub(super) fn attach_texture(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    texture: &w3formats::blp::Texture,
    buttons: impl Iterator<Item = Entity>,
) {
    // Disabled background UV from UpperButtonBar.fdf.
    let w = (texture.width as f32 * 0.6640625).round() as usize;
    let y0 = texture.height as usize / 2;
    let y1 = (texture.height as f32 * 0.671875).round() as usize;
    let stride = texture.width as usize * 4;
    if w == 0 || y1 <= y0 || texture.rgba.len() < stride * texture.height as usize {
        return;
    }
    let rgba = (y0..y1)
        .flat_map(|y| texture.rgba[y * stride..y * stride + w * 4].iter().copied())
        .collect();
    let image = images.add(super::tex::image_from_texture(&w3formats::blp::Texture {
        width: w as u32,
        height: (y1 - y0) as u32,
        rgba,
    }));
    for entity in buttons {
        commands.entity(entity).insert((
            ImageNode {
                image: image.clone(),
                image_mode: NodeImageMode::Stretch,
                ..default()
            },
            BackgroundColor(Color::WHITE),
        ));
    }
}

pub(super) fn spawn(commands: &mut Commands) {
    commands
        .spawn((
            HeaderBar,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Vw(0.002 / 0.8 * 100.0),
                top: Val::Px(0.0),
                height: Val::Vh(0.022 / 0.6 * 100.0),
                ..default()
            },
        ))
        .with_children(|bar| {
            for label in ["Quests (F9)", "Menu (F10)", "Allies (F11)", "Chat (F12)"] {
                bar.spawn((
                    HeaderButton,
                    Node {
                        width: Val::Vw(0.085 / 0.8 * 100.0),
                        height: Val::Percent(100.0),
                        flex_shrink: 0.0,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.04, 0.04, 0.04, 0.65)),
                ))
                .with_children(|button| {
                    button.spawn((
                        Text::new(label),
                        TextFont {
                            font_size: FontSize::Vh(0.01 / 0.6 * 100.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.4, 0.4, 0.4)),
                    ));
                });
            }
        });
}
