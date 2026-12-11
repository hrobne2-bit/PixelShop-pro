//! Font Library Manager (DESIGN.md §16) and Saved Libraries (DESIGN.md §17).

use crate::brush::BrushConfig;
use crate::color::Oklch;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FontEntry {
    pub id: String,
    pub family: String,
    pub path: String,
    pub is_bundled: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrushPreset {
    pub id: String,
    pub name: String,
    pub config: BrushConfig,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SwatchPalette {
    pub id: String,
    pub name: String,
    pub colors: Vec<Oklch>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SavedLibraries {
    pub fonts: Vec<FontEntry>,
    pub brushes: Vec<BrushPreset>,
    pub palettes: Vec<SwatchPalette>,
}

impl SavedLibraries {
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn libraries_roundtrip_json() {
        let mut libs = SavedLibraries::default();
        libs.fonts.push(FontEntry {
            id: "inter".into(),
            family: "Inter".into(),
            path: "fonts/Inter.ttf".into(),
            is_bundled: true,
        });
        let json = libs.to_json().unwrap();
        let decoded = SavedLibraries::from_json(&json).unwrap();
        assert_eq!(decoded.fonts.len(), 1);
        assert_eq!(decoded.fonts[0].family, "Inter");
    }
}
