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

#[cfg(test)]
mod tests {
    //! UpperSkin 解析域单测（E-0337 EV2 A 地图域＋E-0246 空值回退；零语料、
    //! 内存构造 profile/WTS 档，预期值全部机械取自被测解析规则与在档常量）。
    use super::*;
    use crate::glue::getstr::GetStringTables;

    /// 内存构造 `war3map.wts` 形串表（`STRING <id> { body }`；`WtsTable::parse`
    /// 状态机直读，同 E-0211 增补V 装载体口径）。
    fn wts(entries: &[(i32, &str)]) -> WtsTable {
        let mut body = String::new();
        for (id, text) in entries {
            body.push_str(&format!("STRING {id} {{\n{text}\n}}\n"));
        }
        WtsTable::parse(body.as_bytes())
    }

    fn installed_domain(entries: &[(&str, &str)]) -> StringDomain {
        let mut doc = fdf::Document::default();
        doc.stmts.push(fdf::Stmt::StringList(
            entries
                .iter()
                .map(|(k, v)| fdf::StringListEntry {
                    ident: (*k).to_owned(),
                    values: vec![fdf::Value::Str((*v).to_owned())],
                })
                .collect(),
        ));
        StringDomain::from_documents([&doc]).unwrap()
    }

    /// `[FrameDef]` 同名键覆盖进入地图域；`TRIGSTR_n` 按地图 WTS 写面展开；
    /// 缺键保持缺席（0x6f096ac0 miss 原样返回，不编造标签）。
    #[test]
    fn frame_def_entries_expand_trigstr_and_cover_installed_keys() {
        let skin = UpperSkin::parse(
            b"[FrameDef]\r\nKEY_QUESTS=TRIGSTR_500\r\nKEY_ONLY_MAP=MAP_LABEL\r\n",
            &wts(&[(500, "\u{4efb}\u{52a1}\u{6807}\u{7b7e}")]),
        );
        let a = StringDomain::from_documents([&skin.strings]).unwrap();
        assert_eq!(a.resolve("KEY_QUESTS"), Ok("\u{4efb}\u{52a1}\u{6807}\u{7b7e}"));
        assert_eq!(a.resolve("KEY_ONLY_MAP"), Ok("MAP_LABEL"));
        assert_eq!(a.resolve("KEY_MISSING"), Ok("KEY_MISSING"));
    }

    /// E-0246：`[FrameDef]` 空值不遮蔽安装档（from_documents 空值跳过），
    /// 非空地图键照常覆盖安装档；两域经 `GetStringTables::from_domains` 同对
    /// 供给（普通文本与悬停文本同源，`upper_string_domains` 契约）。
    #[test]
    fn frame_def_empty_value_falls_through_to_installed_domain() {
        let skin = UpperSkin::parse(
            b"[FrameDef]\r\nKEY_EMPTY=\r\nKEY_MAP=MAP\r\n",
            &WtsTable::default(),
        );
        let a = StringDomain::from_documents([&skin.strings]).unwrap();
        let b = installed_domain(&[("KEY_EMPTY", "INSTALLED"), ("KEY_MAP", "INSTALLED_MAP")]);
        let tables = GetStringTables::from_domains(&a, &b);
        assert_eq!(tables.get("KEY_EMPTY", 64).as_deref(), Some("INSTALLED"));
        assert_eq!(tables.get("KEY_MAP", 64).as_deref(), Some("MAP"));
        assert_eq!(tables.get("KEY_MISSING", 64), None);
    }

    /// `[CustomSkin]` 只取三图标键：未知键忽略、空值忽略；路径无 `.` 补
    /// `.blp`、已有 `.`（含任意扩展）原样保留（E-0337 EV2 A 覆盖面）。
    #[test]
    fn custom_skin_reads_only_known_icon_keys_with_blp_suffix_rule() {
        let skin = UpperSkin::parse(
            concat!(
                "[CustomSkin]\r\n",
                "GoldIcon=ui/gold.blp\r\n",
                "LumberIcon=lumber\r\n",
                "SupplyIcon=\r\n",
                "FoodIcon=ignored\r\n",
                "HeroIcon=a.b.c\r\n",
            )
            .as_bytes(),
            &WtsTable::default(),
        );
        assert_eq!(
            skin.icons,
            vec![
                ("GoldIcon.blp".to_owned(), "ui/gold.blp".to_owned()),
                ("LumberIcon.blp".to_owned(), "lumber.blp".to_owned()),
            ]
        );
    }

    /// `apply_icons` 纹理 basename 大小写不敏感匹配（`eq_ignore_ascii_case`），
    /// 未命中纹理原样保留。
    #[test]
    fn apply_icons_matches_texture_names_case_insensitively() {
        let skin = UpperSkin::parse(
            b"[CustomSkin]\r\nLumberIcon=map/lumber.blp\r\n",
            &WtsTable::default(),
        );
        let mut textures = vec!["LumberIcon.BLP".to_owned(), "Other.blp".to_owned()];
        skin.apply_icons(&mut textures);
        assert_eq!(textures[0], "map/lumber.blp");
        assert_eq!(textures[1], "Other.blp");
    }

    /// 空档、缺 `[FrameDef]`、缺 `[CustomSkin]`：得空默认不 panic；地图域
    /// 为空文档时全部键走安装档回退。
    #[test]
    fn empty_or_partial_skin_files_degrade_to_defaults() {
        for bytes in [
            &b""[..],
            &b"[OtherSection]\r\nKEY_X=1\r\n"[..],
            &b"[FrameDef]\r\nKEY_Q=MAP_ONLY\r\n"[..],
        ] {
            let skin = UpperSkin::parse(bytes, &WtsTable::default());
            assert!(skin.icons.is_empty(), "{bytes:?} 无 CustomSkin ⇒ 零图标覆盖");
            let a = StringDomain::from_documents([&skin.strings]).unwrap();
            let b = installed_domain(&[("KEY_Q", "FALLBACK")]);
            let tables = GetStringTables::from_domains(&a, &b);
            assert_eq!(
                tables.get("KEY_Q", 64).as_deref(),
                if bytes.starts_with(b"[FrameDef]") {
                    Some("MAP_ONLY")
                } else {
                    Some("FALLBACK")
                }
            );
        }
    }
}
