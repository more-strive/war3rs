//! Typed ConsoleUI texture layout; coordinates remain in native FDF units.
use super::Entry;
use crate::{FormatError, Result};

/// Original FDF canvas: 0.8 x 0.6 is the full viewport (800x600 reference).
/// Rendering layers convert through this constant instead of repeating it.
pub const CANVAS: [f32; 2] = [0.8, 0.6];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}
#[derive(Debug, Clone, PartialEq)]
pub struct TextureLayout {
    pub file: String,
    pub size: [f32; 2],
    /// left, right, top, bottom (FDF order, not an XY rectangle).
    pub uv: [f32; 4],
    pub anchor: Anchor,
    pub offset: [f32; 2],
    pub alpha_mode: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HeaderBarLayout {
    pub size: [f32; 2],
    pub button_size: [f32; 2],
    pub first_button_offset: [f32; 2],
    pub buttons: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResourceCellLayout {
    pub icon_offset: [f32; 2],
    pub text_right: f32,
    /// Positive distance down from the parent top edge.
    pub text_top: f32,
    pub icon_file: String,
    pub text_name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResourceBarLayout {
    pub size: [f32; 2],
    pub icon_size: [f32; 2],
    pub text_height: f32,
    pub cells: Vec<ResourceCellLayout>,
    pub upkeep_text_right: Option<f32>,
}
impl TextureLayout {
    /// Resolve into a top-left-origin rectangle in the supplied FDF canvas.
    /// No widescreen scaling policy is assumed here.
    pub fn rect(&self, canvas: [f32; 2]) -> [f32; 4] {
        let [w, h] = self.size;
        let [dx, dy] = self.offset;
        let x = match self.anchor {
            Anchor::TopLeft | Anchor::BottomLeft => dx,
            Anchor::TopRight | Anchor::BottomRight => canvas[0] + dx - w,
        };
        let y = match self.anchor {
            Anchor::TopLeft | Anchor::TopRight => -dy,
            Anchor::BottomLeft | Anchor::BottomRight => canvas[1] - dy - h,
        };
        [x, y, x + w, y + h]
    }
}

/// Read ConsoleUI's texture declarations, rejecting unsupported anchors rather
/// than silently placing artwork at a guessed location.
pub fn console_textures(entries: &[Entry]) -> Result<Vec<TextureLayout>> {
    let frame = entries
        .iter()
        .find(|e| e.values.as_slice() == ["Frame", "SIMPLEFRAME", "ConsoleUI"])
        .ok_or_else(|| FormatError::Invalid("ConsoleUI frame missing".into()))?;
    let children = frame
        .children
        .as_ref()
        .ok_or_else(|| FormatError::Invalid("ConsoleUI block missing".into()))?;
    children
        .iter()
        .filter(|e| e.values.as_slice() == ["Texture"])
        .map(texture)
        .collect()
}

pub fn upper_button_bar(entries: &[Entry]) -> Result<HeaderBarLayout> {
    let entries = super::super::fdf::resolve_inheritance(entries);
    let root = entries
        .iter()
        .find(|e| e.values.as_slice() == ["Frame", "SIMPLEFRAME", "UpperButtonBarFrame"])
        .ok_or_else(|| FormatError::Invalid("UpperButtonBarFrame missing".into()))?;
    let children = root
        .children
        .as_deref()
        .ok_or_else(|| FormatError::Invalid("UpperButtonBarFrame block missing".into()))?;
    let size = [
        number(field(root, "Width")?)?,
        number(field(root, "Height")?)?,
    ];
    let template = entries
        .iter()
        .find(|e| e.values.as_slice() == ["Frame", "SIMPLEBUTTON", "UpperButtonBarButtonTemplate"])
        .ok_or_else(|| FormatError::Invalid("UpperButtonBarButtonTemplate missing".into()))?;
    let button_size = [
        number(field(template, "Width")?)?,
        number(field(template, "Height")?)?,
    ];
    let buttons: Vec<&Entry> = children
        .iter()
        .filter(|e| {
            e.values.first().map(String::as_str) == Some("Frame")
                && e.values.get(1).map(String::as_str) == Some("SIMPLEBUTTON")
                && e.values.get(2).map(String::as_str) != Some("UpperButtonBarButtonTemplate")
        })
        .collect();
    if buttons.is_empty() {
        return Err(FormatError::Invalid(
            "UpperButtonBar buttons missing".into(),
        ));
    }
    let first = field_values(buttons[0], "SetPoint")?;
    let first_button_offset = [
        number(
            first
                .get(first.len().saturating_sub(2))
                .ok_or_else(|| FormatError::Invalid("SetPoint x missing".into()))?,
        )?,
        number(
            first
                .last()
                .ok_or_else(|| FormatError::Invalid("SetPoint y missing".into()))?,
        )?,
    ];
    Ok(HeaderBarLayout {
        size,
        button_size,
        first_button_offset,
        buttons: buttons
            .into_iter()
            .filter_map(|e| e.values.get(2).cloned())
            .collect(),
    })
}

pub fn resource_bar(entries: &[Entry]) -> Result<ResourceBarLayout> {
    let entries = super::super::fdf::resolve_inheritance(entries);
    let root = entries
        .iter()
        .find(|e| e.values.as_slice() == ["Frame", "SIMPLEFRAME", "ResourceBarFrame"])
        .ok_or_else(|| FormatError::Invalid("ResourceBarFrame missing".into()))?;
    let children = root
        .children
        .as_deref()
        .ok_or_else(|| FormatError::Invalid("ResourceBarFrame block missing".into()))?;
    let size = [
        number(field(root, "Width")?)?,
        number(field(root, "Height")?)?,
    ];
    let icon_template = entries
        .iter()
        .find(|e| e.values.as_slice() == ["Texture", "ResourceBarIconTemplate"])
        .ok_or_else(|| FormatError::Invalid("ResourceBar icon template missing".into()))?;
    let icon_size = [
        number(field(icon_template, "Width")?)?,
        number(field(icon_template, "Height")?)?,
    ];
    let text_height = entries
        .iter()
        .find(|e| {
            e.values.first().map(String::as_str) == Some("String")
                && e.values.get(1).map(String::as_str) == Some("ResourceBarTextTemplate")
        })
        .and_then(|e| field(e, "Height").ok())
        .map(|value| number(value))
        .transpose()?
        .unwrap_or(icon_size[1]);
    let mut cells = Vec::new();
    for child in children {
        if child.values.first().map(String::as_str) != Some("Texture") {
            continue;
        }
        let anchor = field_values(child, "Anchor")?;
        if anchor.first().map(String::as_str) != Some("TOPLEFT") {
            continue;
        }
        let file = field(child, "File")?.to_owned();
        let text_name = match file.as_str() {
            "GoldIcon" => "ResourceBarGoldText",
            "LumberIcon" => "ResourceBarLumberText",
            "SupplyIcon" => "ResourceBarSupplyText",
            _ => continue,
        };
        let text = children
            .iter()
            .find(|e| e.values.get(1).map(String::as_str) == Some(text_name))
            .ok_or_else(|| FormatError::Invalid(format!("{text_name} missing")))?;
        let text_anchor = field_values(text, "Anchor")?;
        if text_anchor.first().map(String::as_str) != Some("TOPRIGHT") {
            return Err(FormatError::Invalid(format!(
                "{text_name} anchor is not TOPRIGHT"
            )));
        }
        cells.push(ResourceCellLayout {
            icon_offset: [
                number(
                    anchor
                        .get(1)
                        .ok_or_else(|| FormatError::Invalid("icon x missing".into()))?,
                )?,
                number(
                    anchor
                        .get(2)
                        .ok_or_else(|| FormatError::Invalid("icon y missing".into()))?,
                )?,
            ],
            text_right: -number(
                text_anchor
                    .get(1)
                    .ok_or_else(|| FormatError::Invalid("text right missing".into()))?,
            )?,
            text_top: -number(
                text_anchor
                    .get(2)
                    .ok_or_else(|| FormatError::Invalid("text y missing".into()))?,
            )?,
            icon_file: file,
            text_name: text_name.to_owned(),
        });
    }
    if cells.len() != 3 {
        return Err(FormatError::Invalid(
            "ResourceBar requires three resource cells".into(),
        ));
    }
    let upkeep_text_right = children
        .iter()
        .find(|e| e.values.get(1).map(String::as_str) == Some("ResourceBarUpkeepText"))
        .and_then(|e| field_values(e, "Anchor").ok())
        .and_then(|v| v.get(1).and_then(|x| number(x).ok()).map(|x| -x));
    Ok(ResourceBarLayout {
        size,
        icon_size,
        text_height,
        cells,
        upkeep_text_right,
    })
}

fn field<'a>(entry: &'a Entry, key: &str) -> Result<&'a String> {
    field_values(entry, key)?
        .first()
        .ok_or_else(|| FormatError::Invalid(format!("{key} value missing")))
}

fn field_values<'a>(entry: &'a Entry, key: &str) -> Result<&'a [String]> {
    entry
        .children
        .as_deref()
        .and_then(|children| {
            children
                .iter()
                .find(|e| e.values.first().map(String::as_str) == Some(key))
        })
        .map(|e| &e.values[1..])
        .ok_or_else(|| FormatError::Invalid(format!("{key} missing")))
}

fn number(value: &str) -> Result<f32> {
    value
        .parse()
        .map_err(|_| FormatError::Invalid(format!("invalid FDF number: {value}")))
}
fn texture(entry: &Entry) -> Result<TextureLayout> {
    let children = entry
        .children
        .as_ref()
        .ok_or_else(|| FormatError::Invalid("Texture block missing".into()))?;
    let field = |key: &str| -> Result<&[String]> {
        children
            .iter()
            .find(|e| e.values.first().is_some_and(|v| v == key))
            .map(|e| &e.values[1..])
            .ok_or_else(|| FormatError::Invalid(format!("Texture {key} missing")))
    };
    let number = |s: &str| -> Result<f32> {
        let n: f32 = s
            .parse()
            .map_err(|_| FormatError::Invalid(format!("invalid FDF number: {s}")))?;
        if !n.is_finite() {
            return Err(FormatError::Invalid("non-finite FDF number".into()));
        }
        Ok(n)
    };
    let numbers = |key: &str, count: usize| -> Result<Vec<f32>> {
        let values = field(key)?;
        if values.len() != count {
            return Err(FormatError::Invalid(format!("invalid {key} arity")));
        }
        values.iter().map(|v| number(v)).collect()
    };
    let file = field("File")?;
    if file.len() != 1 {
        return Err(FormatError::Invalid("invalid File arity".into()));
    }
    let size = [numbers("Width", 1)?[0], numbers("Height", 1)?[0]];
    if size.iter().any(|v| *v < 0.0) {
        return Err(FormatError::Invalid("negative FDF size".into()));
    }
    let uv = numbers("TexCoord", 4)?;
    let a = field("Anchor")?;
    if a.len() != 3 {
        return Err(FormatError::Invalid("invalid Anchor arity".into()));
    }
    let anchor = match a[0].as_str() {
        "TOPLEFT" => Anchor::TopLeft,
        "TOPRIGHT" => Anchor::TopRight,
        "BOTTOMLEFT" => Anchor::BottomLeft,
        "BOTTOMRIGHT" => Anchor::BottomRight,
        _ => {
            return Err(FormatError::Invalid(format!(
                "unsupported ConsoleUI anchor: {}",
                a[0]
            )))
        }
    };
    Ok(TextureLayout {
        file: file[0].clone(),
        size,
        uv: [uv[0], uv[1], uv[2], uv[3]],
        anchor,
        offset: [number(&a[1])?, number(&a[2])?],
        alpha_mode: children
            .iter()
            .find(|e| e.values.first().is_some_and(|v| v == "AlphaMode"))
            .and_then(|e| e.values.get(1))
            .cloned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resolves_bottom_right_with_upward_offset() {
        let source = r#"Frame "SIMPLEFRAME" "ConsoleUI" { Texture { File "ConsoleTexture04", Width 0.032, Height 0.176, TexCoord 0,1,0.3125,1, Anchor BOTTOMRIGHT,-0.032,0.01, } }"#;
        let textures = console_textures(&super::super::parse(source).unwrap()).unwrap();
        let r = textures[0].rect([0.8, 0.6]);
        for (actual, expected) in r.into_iter().zip([0.736, 0.414, 0.768, 0.590]) {
            assert!((actual - expected).abs() < 0.00001);
        }
        assert!(console_textures(
            &super::super::parse(&source.replace("0.032, Height", "NaN, Height")).unwrap()
        )
        .is_err());
    }

    #[test]
    fn parses_upper_button_bar_geometry_and_order() {
        let source = r#"
            Frame "SIMPLEBUTTON" "UpperButtonBarButtonTemplate" { Width 0.085, Height 0.022, }
            Frame "SIMPLEFRAME" "UpperButtonBarFrame" {
                Width 0.34, Height 0.022,
                Frame "SIMPLEBUTTON" "UpperButtonBarQuestsButton" INHERITS "UpperButtonBarButtonTemplate" {
                    SetPoint TOPLEFT, "UpperButtonBarFrame", TOPLEFT, 0.002, 0,
                }
                Frame "SIMPLEBUTTON" "UpperButtonBarMenuButton" INHERITS "UpperButtonBarButtonTemplate" {
                    SetPoint LEFT, "UpperButtonBarQuestsButton", RIGHT, 0, 0,
                }
                Frame "SIMPLEBUTTON" "UpperButtonBarAlliesButton" INHERITS "UpperButtonBarButtonTemplate" {
                    SetPoint LEFT, "UpperButtonBarMenuButton", RIGHT, 0, 0,
                }
                Frame "SIMPLEBUTTON" "UpperButtonBarChatButton" INHERITS "UpperButtonBarButtonTemplate" {
                    SetPoint LEFT, "UpperButtonBarAlliesButton", RIGHT, 0, 0,
                }
            }
        "#;
        let entries = super::super::parse(source).unwrap();
        let layout = upper_button_bar(&entries).unwrap();
        assert_eq!(layout.size, [0.34, 0.022]);
        assert_eq!(layout.button_size, [0.085, 0.022]);
        assert_eq!(layout.first_button_offset, [0.002, 0.0]);
        assert_eq!(
            layout.buttons,
            [
                "UpperButtonBarQuestsButton",
                "UpperButtonBarMenuButton",
                "UpperButtonBarAlliesButton",
                "UpperButtonBarChatButton"
            ]
        );
    }

    #[test]
    fn parses_resource_bar_cells_and_upkeep_slot() {
        let source = r#"
            Texture "ResourceBarIconTemplate" { Width 0.01640625, Height 0.01640625, }
            String "ResourceBarTextTemplate" { Font "MasterFont", 0.01, Height 0.01640625, }
            Frame "SIMPLEFRAME" "ResourceBarFrame" {
                Width 0.33828125, Height 0.0218,
                Texture INHERITS "ResourceBarIconTemplate" {
                    Anchor TOPLEFT, 0.0, -0.003125, File "GoldIcon",
                }
                String "ResourceBarGoldText" INHERITS "ResourceBarTextTemplate" {
                    Anchor TOPRIGHT, -0.26484375, -0.003125,
                }
                Texture INHERITS "ResourceBarIconTemplate" {
                    Anchor TOPLEFT, 0.0859375, -0.003125, File "LumberIcon",
                }
                String "ResourceBarLumberText" INHERITS "ResourceBarTextTemplate" {
                    Anchor TOPRIGHT, -0.178125, -0.003125,
                }
                Texture INHERITS "ResourceBarIconTemplate" {
                    Anchor TOPLEFT, 0.17265625, -0.003125, File "SupplyIcon",
                }
                String "ResourceBarSupplyText" INHERITS "ResourceBarTextTemplate" {
                    Anchor TOPRIGHT, -0.09140625, -0.003125,
                }
                String "ResourceBarUpkeepText" {
                    Anchor TOPRIGHT, -0.003125, -0.003125,
                }
            }
        "#;
        let entries = super::super::parse(source).unwrap();
        let layout = resource_bar(&entries).unwrap();
        assert_eq!(layout.size, [0.33828125, 0.0218]);
        assert_eq!(layout.icon_size, [0.01640625, 0.01640625]);
        assert_eq!(layout.text_height, 0.01640625);
        assert_eq!(layout.cells.len(), 3);
        assert_eq!(layout.cells[0].icon_offset, [0.0, -0.003125]);
        assert_eq!(layout.cells[0].text_right, 0.26484375);
        assert_eq!(layout.upkeep_text_right, Some(0.003125));
    }
}
