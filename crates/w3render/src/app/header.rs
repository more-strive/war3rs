//! UpperButtonBarFrame geometry from UI/FrameDef/UI/UpperButtonBar.fdf.
//! Panels are not implemented yet, so these labels use the FDF disabled color.
use bevy::prelude::*;

use super::layout;

#[derive(Component)]
struct HeaderBar;
#[derive(Component)]
pub(super) struct HeaderButton;
#[derive(Component)]
pub(super) struct HeaderButtonSkin {
    normal: Handle<Image>,
    pushed: Handle<Image>,
    highlight: Handle<Image>,
}

pub(super) fn attach_texture(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    texture: &w3formats::blp::Texture,
    buttons: impl Iterator<Item = Entity>,
) {
    let normal = images.add(crop(texture, 0.0, 0.171875));
    let pushed = images.add(crop(texture, 0.25, 0.421875));
    let highlight = images.add(crop(texture, 0.75, 0.921875));
    for entity in buttons {
        commands.entity(entity).insert((
            ImageNode {
                image: normal.clone(),
                image_mode: NodeImageMode::Stretch,
                ..default()
            },
            BackgroundColor(Color::WHITE),
            Interaction::None,
            HeaderButtonSkin {
                normal: normal.clone(),
                pushed: pushed.clone(),
                highlight: highlight.clone(),
            },
        ));
    }
}

fn crop(texture: &w3formats::blp::Texture, v0: f32, v1: f32) -> Image {
    let width = (texture.width as f32 * 0.6640625).round() as usize;
    let y0 = (texture.height as f32 * v0).round() as usize;
    let y1 = (texture.height as f32 * v1).round() as usize;
    let stride = texture.width as usize * 4;
    let rgba = (y0..y1)
        .flat_map(|y| {
            texture.rgba[y * stride..y * stride + width * 4]
                .iter()
                .copied()
        })
        .collect();
    super::tex::image_from_texture(&w3formats::blp::Texture {
        width: width as u32,
        height: (y1 - y0) as u32,
        rgba,
    })
}

pub(super) fn refresh(
    mut buttons: Query<
        (&Interaction, &HeaderButtonSkin, &Children, &mut ImageNode),
        With<HeaderButton>,
    >,
    mut colors: Query<&mut TextColor>,
) {
    for (interaction, skin, children, mut image) in &mut buttons {
        let (handle, color) = match *interaction {
            Interaction::Pressed => (&skin.pushed, Color::WHITE),
            Interaction::Hovered => (&skin.highlight, Color::srgb(1.0, 0.83, 0.07)),
            Interaction::None => (&skin.normal, Color::WHITE),
        };
        image.image = handle.clone();
        for child in children.iter() {
            if let Ok(mut text_color) = colors.get_mut(child) {
                text_color.0 = color;
            }
        }
    }
}

pub(super) fn spawn(commands: &mut Commands) {
    commands
        .spawn((
            HeaderBar,
            Node {
                position_type: PositionType::Absolute,
                left: layout::x(0.002),
                top: Val::Px(0.0),
                height: layout::y(0.022),
                ..default()
            },
        ))
        .with_children(|bar| {
            for label in ["Quests (F9)", "Menu (F10)", "Allies (F11)", "Chat (F12)"] {
                bar.spawn((
                    HeaderButton,
                    Interaction::None,
                    Node {
                        width: layout::x(0.085),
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
                            font_size: FontSize::Vh(layout::y_pct(0.01)),
                            ..default()
                        },
                        TextColor(Color::srgb(0.4, 0.4, 0.4)),
                    ));
                });
            }
        });
}
