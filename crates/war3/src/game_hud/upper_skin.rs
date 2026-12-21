//! E-0337 EV2 CCustomSkinData + E-0333 C2 (FUN_6f6e8230 → FUN_6f090d60).
//! Map FrameDef is the profile table A. The installed TOC supplies B. Only
//! resource bar texture statements consume CustomSkin here (E-0183/E-0209).
//! No campaign overlay or inferred values for absent player states.

use super::HudRuntime;
use crate::fdf::{self, tree::StringDomain, Document, Stmt, StringListEntry, Value};
use crate::mapload::{MapArchive, wts::WtsTable};
use crate::profile;

#[derive(Default)]
pub(super) struct UpperSkin {
    strings: Document,
    wts: WtsTable,
    icons: Vec<(String, String)>,
}

impl UpperSkin {
    fn parse(bytes: &[u8], wts: &WtsTable) -> Self {
        let profile = profile::parse(bytes);
        let mut skin = Self::default();
        if let Some(section) = profile.section("FrameDef") {
            let entries = section.entries().iter().map(|e| StringListEntry {
                ident: e.key.clone(),
                values: vec![Value::Str(wts.expand_in_place(&e.values.join(",")))],
            }).collect();
            skin.strings.stmts.push(Stmt::StringList(entries));
        }
        if let Some(section) = profile.section("CustomSkin") {
            for key in ["GoldIcon", "LumberIcon", "SupplyIcon"] {
                if let Some(path) = section.value(key, 0).filter(|p| !p.is_empty()) {
                    let path = if path.contains('.') { path.to_owned() } else { format!("{path}.blp") };
                    skin.icons.push((format!("{key}.blp"), path));
                }
            }
        }
        skin
    }

    pub(super) fn apply_icons(&self, textures: &mut [String]) {
        for texture in textures {
            if let Some((_, path)) = self.icons.iter().find(|(key, _)| key.eq_ignore_ascii_case(texture)) {
                texture.clone_from(path);
            }
        }
    }
}

impl HudRuntime {
    /// Called once per map, before any texture indices are cached.
    pub fn load_upper_skin(&mut self, path: &std::path::Path) {
        self.upper_skin = UpperSkin::default();
        self.indicator.frame = self.load_indicator_frame();
        let Ok(mut map) = MapArchive::open(path) else {return};
        let wts = map.read(b"war3map.wts").ok().map(|b| WtsTable::parse(&b)).unwrap_or_default();
        if let Ok(bytes) = map.read(b"war3mapSkin.txt") {
            self.upper_skin = UpperSkin::parse(&bytes, &wts);
        }
        self.upper_skin.wts = wts;
    }

    /// E-0311: TRIGSTR expansion occurs when the native writes the value.
    /// Move the current map table before main can create quests or boards.
    pub fn install_board_strings(&mut self, boards: &mut crate::world_runtime::quest_board::QuestBoardState) {
        boards.wts = std::mem::take(&mut self.upper_skin.wts).into_entries();
    }

    /// Both ordinary text and hover text must use the same pair of domains.
    pub fn upper_string_domains(&mut self) -> Option<(StringDomain, StringDomain)> {
        let mut docs = Vec::new();
        for file in [r"UI\FrameDef\GlobalStrings.fdf", r"UI\FrameDef\InfoPanelStrings.fdf"] {
            let bytes = self.read_bytes(file).ok()?;
            docs.push(fdf::parse(std::str::from_utf8(&bytes).ok()?).ok()?);
        }
        // E-0246: an empty profile value falls through to B. Do not delete
        // the installed entry or replace an absent key with a made-up label.
        Some((StringDomain::from_documents([&self.upper_skin.strings]).ok()?,
            StringDomain::from_documents(docs.iter()).ok()?))
    }
}
