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
}
