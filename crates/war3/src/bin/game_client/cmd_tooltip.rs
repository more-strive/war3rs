//! 命令按钮 tooltip 数据与帧构建（DOTA-CMDBAR-INTERACT-W，2026-12-21）。
//!
//! # 数据源（全部本地语料，零硬编码英雄/价格/条件）
//! - 名称/描述/热键：`Units\{Campaign,Human,Orc,Undead,NightElf,Neutral}UnitStrings.txt`
//!   （安装生效链＋地图包覆盖档；键：`Name`/`Tip`/`Ubertip`/`UberTip`/
//!   `Description`/`Hotkey`）。
//! - 使用条件：同名 `*UnitFunc.txt` 的 `Requires`/`Requires1`/`Requires2`。
//! - 费用/库存：`Units\UnitBalance.slk`（[`super::cmd_prices`]；`Goldcost`/
//!   `Lumbercost`/`Foodcost`/`StockMax` 等）。
//! - 字符串占位：地图包 `war3map.wts`（`TRIGSTR_*` 展开）。
//! - Profile 多值（E-0055/E-0095/E-0227：`FUN_6f18bde0` 逗号切分＋双引号
//!   感知、一键多值保序）：单位 `Name`/`Tip`/`Ubertip`/`Hotkey` 等展示域取
//!   首个值；真档 `Hmbr UberTip` 行含后续逗号引号段（Mountain King 残段），
//!   只展示首段原文，不把残段拼进弹窗。
//! - 字号：`UI\MiscUI.txt` `[FontHeights]` `ToolTipName`/`ToolTipDesc`/
//!   `ToolTipCost`（缺键回退 War3Patch 语料值 0.011，见 E-0334 面）。
//!
//! # 行映射（产品契约；引擎行1/行2/行3 与字段绑定体未转录＝未决项）
//! - 行1（render1 白，标题）＝`Name`（缺→`Tip`→对象 id）。
//! - 行2（render2 灰）＝条件串（`Requires*` 以 `", "` 连接）；无条件时若
//!   `Tip` 与标题不同则用 `Tip`（如建筑 `Tip=Build Tavern`）。
//! - 行3（render3 白，utip 旗）＝`Ubertip`/`UberTip`（缺→`Description`）。
//! - 费用格＝`[Goldcost, Lumbercost, 0]`（`TipFrame::row_set` 第三成本参
//!   不转发；食物/库存只作元数据透出与日志，不入成本行——未决）。
//! - 热键：`Hotkey` 键非空优先；否则解析 `Tip`/`Ubertip` 中
//!   `|cffffcc00X|r` 色标内单 ASCII 字母数字（如 halt `Tip=Build
//!   |cffffcc00A|rltar of Kings` → `A`）。

use std::collections::BTreeMap;
use std::path::Path;
use war3::font::misc_ui::MiscUiConfig;
use war3::game_hud::resources::tooltip_frame::TipFrame;
use war3::mapload::wts::WtsTable;
use war3::objtxt::TxtObjectTable;

/// 回退字号（War3Patch `UI\MiscUI.txt` `[FontHeights]`：ToolTipName/
/// ToolTipDesc/ToolTipCost 均 0.011；读不到有效档时兜底）。
pub const DEFAULT_TIP_FONT_HEIGHT: f32 = 0.011;

const STRINGS_INSTALL: [&str; 6] = [
    "Units\\HumanUnitStrings.txt",
    "Units\\OrcUnitStrings.txt",
    "Units\\NightElfUnitStrings.txt",
    "Units\\UndeadUnitStrings.txt",
    "Units\\NeutralUnitStrings.txt",
    "Units\\CampaignUnitStrings.txt",
];
const STRINGS_MAP: [&str; 6] = [
    "Units\\CampaignUnitStrings.txt",
    "Units\\HumanUnitStrings.txt",
    "Units\\OrcUnitStrings.txt",
    "Units\\UndeadUnitStrings.txt",
    "Units\\NightElfUnitStrings.txt",
    "Units\\NeutralUnitStrings.txt",
];
const FUNC_INSTALL: [&str; 6] = [
    "Units\\CustomUnitFunc.txt",
    "Units\\HumanUnitFunc.txt",
    "Units\\OrcUnitFunc.txt",
    "Units\\NightElfUnitFunc.txt",
    "Units\\UndeadUnitFunc.txt",
    "Units\\NeutralUnitFunc.txt",
];
const FUNC_MAP: [&str; 6] = [
    "Units\\CampaignUnitFunc.txt",
    "Units\\HumanUnitFunc.txt",
    "Units\\OrcUnitFunc.txt",
    "Units\\UndeadUnitFunc.txt",
    "Units\\NightElfUnitFunc.txt",
    "Units\\NeutralUnitFunc.txt",
];

/// 三行字号（`UI\MiscUI.txt` `[FontHeights]`；缺键回退
/// [`DEFAULT_TIP_FONT_HEIGHT`]）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TipHeights {
    pub name: f32,
    pub desc: f32,
    pub cost: f32,
}

impl Default for TipHeights {
    fn default() -> Self {
        Self {
            name: DEFAULT_TIP_FONT_HEIGHT,
            desc: DEFAULT_TIP_FONT_HEIGHT,
            cost: DEFAULT_TIP_FONT_HEIGHT,
        }
    }
}

/// 单个命令对象解析出的 tooltip 文本（清洗后的展示串；空串=缺）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UnitTipText {
    /// 标题（`Name`，缺→`Tip`）。
    pub name: String,
    /// `Tip` 原文（清洗后）。
    pub tip: String,
    /// 扩展描述（`Ubertip`/`UberTip`/`Description`）。
    pub ubertip: String,
    /// 热键单字符（`Hotkey` 键或色标标出字母）。
    pub hotkey: Option<char>,
    /// 使用条件（Func `Requires*` 以 `", "` 连接）。
    pub conditions: String,
}

/// tooltip 数据包（命令卡窗持有；装载一次）。
#[derive(Debug, Clone)]
pub struct CommandTipData {
    pub strings: TxtObjectTable,
    command_strings: TxtObjectTable,
    pub funcs: TxtObjectTable,
    pub wts: WtsTable,
    pub costs: TxtObjectTable,
    pub heights: TipHeights,
    /// 能力 Profile 并档（CMD-CARD-W 2026-12-22：Func/Strings 八族安装链
    /// ＋地图包覆盖档 merge——能力格 tooltip/热键域；缺席=空表如实）。
    pub ability_profile: TxtObjectTable,
}

impl CommandTipData {
    /// 装载全部本地语料（安装生效链＋地图包）。任何档缺失＝该面空，不 panic。
    pub fn load(root: &Path, map: &str) -> Self {
        let mut strings = TxtObjectTable::new();
        let mut funcs = TxtObjectTable::new();
        let mut chain_eff = war3::objdb::EffectChain::open(root).ok();
        let command_strings = chain_eff
            .as_mut()
            .and_then(|chain| chain.read_effective(br"Units\CommandStrings.txt"))
            .and_then(|hit| war3::objtxt::parse_txt_object_table(&hit.bytes).ok())
            .unwrap_or_default();
        for name in STRINGS_INSTALL {
            if let Some(hit) = chain_eff
                .as_mut()
                .and_then(|c| c.read_effective(name.as_bytes()))
            {
                if let Ok(t) = war3::objtxt::parse_txt_object_table(&hit.bytes) {
                    strings.merge(t);
                }
            }
        }
        for name in FUNC_INSTALL {
            if let Some(hit) = chain_eff
                .as_mut()
                .and_then(|c| c.read_effective(name.as_bytes()))
            {
                if let Ok(t) = war3::objtxt::parse_txt_object_table(&hit.bytes) {
                    funcs.merge(t);
                }
            }
        }
        let mut wts = WtsTable::default();
        let mut archive = war3::mapload::MapArchive::open(Path::new(map)).ok();
        if let Some(arc) = archive.as_mut() {
            for name in STRINGS_MAP {
                if let Ok(bytes) = arc.read(name.as_bytes()) {
                    if let Ok(t) = war3::objtxt::parse_txt_object_table(&bytes) {
                        strings.merge(t);
                    }
                }
            }
            for name in FUNC_MAP {
                if let Ok(bytes) = arc.read(name.as_bytes()) {
                    if let Ok(t) = war3::objtxt::parse_txt_object_table(&bytes) {
                        funcs.merge(t);
                    }
                }
            }
            if let Ok(bytes) = arc.read(b"war3map.wts") {
                wts = WtsTable::parse(&bytes);
            }
        }
        let (costs, _, _) = super::cmd_prices::load_balance_table(root, map);
        let heights = load_tip_heights(root);
        let (ability_profile, ability_bands) = war3::objability::load_ability_profile(root, map);
        if ability_bands > 0 {
            println!(
                "CMD-TIP-ABILITY bands={ability_bands} sections={} (CMD-CARD-W)",
                ability_profile.ids().count()
            );
        } else {
            println!("CMD-TIP-ABILITY absent (CMD-CARD-W)");
        }
        Self {
            strings,
            command_strings,
            funcs,
            wts,
            costs,
            heights,
            ability_profile,
        }
    }

    /// 解析对象 id 的 tooltip 文本（大小写不敏感节/键查找；值去引号＋
    /// TRIGSTR 展开＋trim）。
    pub fn tip_text(&self, id: &str) -> UnitTipText {
        let get_string = |aliases: &[&str]| -> String {
            for alias in aliases {
                if let Some(raw) = field_ci(&self.strings, id, alias) {
                    let cleaned = self.clean_profile_value(&raw);
                    if !cleaned.is_empty() {
                        return cleaned;
                    }
                }
            }
            String::new()
        };
        let get = |table: &TxtObjectTable, aliases: &[&str]| -> String {
            for alias in aliases {
                if let Some(raw) = field_ci(table, id, alias) {
                    let cleaned = self.clean(&raw);
                    if !cleaned.is_empty() {
                        return cleaned;
                    }
                }
            }
            String::new()
        };
        let name_field = get_string(&["Name"]);
        let tip = get_string(&["Tip"]);
        let name = if !name_field.is_empty() {
            name_field
        } else {
            tip.clone()
        };
        let ubertip = get_string(&["Ubertip", "Description"]);
        // Func 侧条件：Requires/Requires1/Requires2（按名序拼接去重）。
        let mut conds: Vec<String> = Vec::new();
        for key in ["Requires", "Requires1", "Requires2"] {
            let v = get(&self.funcs, &[key]);
            if !v.is_empty() && !conds.contains(&v) {
                conds.push(v);
            }
        }
        let conditions = conds.join(", ");
        let hotkey = unit_hotkey(&self.strings, &self.wts, id);
        UnitTipText {
            name,
            tip,
            ubertip,
            hotkey,
            conditions,
        }
    }

    /// 值清洗：trim → 去首尾成对双引号 → TRIGSTR 展开 → trim。
    fn clean(&self, raw: &str) -> String {
        let s = strip_quotes(raw.trim());
        let s = self.wts.expand_in_place(s);
        strip_quotes(s.trim()).trim().to_string()
    }

    /// Profile 多值清洗：按引号感知逗号拆分取首值，再做 [`Self::clean`]。
    fn clean_profile_value(&self, raw: &str) -> String {
        let first = first_profile_element(raw);
        self.clean(&first)
    }

    /// 热键是否匹配（大小写不敏感单字符）。
    pub fn hotkey_matches(&self, id: &str, key: char) -> bool {
        match self.tip_text(id).hotkey {
            Some(h) => key.is_ascii() && h.eq_ignore_ascii_case(&key),
            None => false,
        }
    }

    /// 能力 id 的 tooltip 文本（CMD-CARD-W 2026-12-22；能力 Profile 并档
    /// ——Name/Tip（级 0 元素）/Ubertip（级 0 元素）/Hotkey；TRIGSTR 展开
    /// 同 [`Self::clean`] 语义。缺席面=空串如实）。节查取由
    /// `war3::objability` alias→code 回落链承载不了（此处表已并档＝单节
    /// 查取；alias 节名即 id 原样）。
    pub fn ability_tip_text(&self, id: &str) -> UnitTipText {
        let get_el = |key: &str| -> String {
            field_ci(&self.ability_profile, id, key)
                .map(|raw| {
                    // 逐级逗号表（引号感知拆分）取级 0 元素后清洗。
                    let first = first_profile_element(&raw);
                    self.clean(&first)
                })
                .unwrap_or_default()
        };
        let name_field = get_el("Name");
        let tip = get_el("Tip");
        let name = if !name_field.is_empty() {
            name_field
        } else {
            tip.clone()
        };
        let ubertip = get_el("Ubertip");
        let hotkey = field_ci(&self.ability_profile, id, "Hotkey")
            .and_then(|raw| {
                let v = self.clean(&raw);
                v.chars().find(|c| c.is_ascii_alphanumeric()).filter(|_| {
                    v.chars().count() == 1 || v.chars().all(|c| c.is_ascii_alphanumeric())
                })
            })
            .or_else(|| {
                for key in ["Tip", "Ubertip"] {
                    if let Some(raw) = field_ci(&self.ability_profile, id, key) {
                        let first = first_profile_element(&raw);
                        if let Some(c) = markup_hotkey(&self.clean(&first)) {
                            return Some(c);
                        }
                    }
                }
                None
            });
        UnitTipText {
            name,
            tip,
            ubertip,
            hotkey,
            conditions: String::new(),
        }
    }

    /// 能力 id 热键匹配（大小写不敏感单字符； [`Self::ability_tip_text`]
    /// 面）。
    pub fn ability_hotkey_matches(&self, id: &str, key: char) -> bool {
        match self.ability_tip_text(id).hotkey {
            Some(h) => key.is_ascii() && h.eq_ignore_ascii_case(&key),
            None => false,
        }
    }

    /// Installed command profile selected by the ID registered in the command card.
    fn builtin_tip_text(&self, id: &str) -> Option<UnitTipText> {
        let get = |key| {
            field_ci(&self.command_strings, id, key)
                .map(|raw| self.clean_profile_value(&raw))
                .unwrap_or_default()
        };
        let tip = get("Tip");
        let ubertip = get("Ubertip");
        if tip.is_empty() && ubertip.is_empty() {
            return None;
        }
        Some(UnitTipText {
            name: tip.clone(),
            tip,
            ubertip,
            hotkey: unit_hotkey(&self.command_strings, &self.wts, id),
            conditions: String::new(),
        })
    }
}

/// tooltip 帧构建产物。
#[derive(Debug, Clone)]
pub struct CommandTip {
    pub id: String,
    pub text: UnitTipText,
    pub gold: i32,
    pub lumber: i32,
    pub food: i32,
    pub stock_max: Option<i32>,
    pub line1: String,
    pub line2: Option<String>,
    pub line3: Option<String>,
    pub frame: TipFrame,
}

/// 构建命令按钮 tooltip 帧（`TipFrame::construct`→设格高→`row_set`→
/// 显旗；`row_set` 内已调 `final_layout` 定宽高）。无任何文本→`None`。
pub fn build_tip_frame(data: &CommandTipData, id: &str) -> Option<CommandTip> {
    let text = data.tip_text(id);
    let line1 = if !text.name.is_empty() {
        text.name.clone()
    } else {
        id.to_string()
    };
    let line2 = if !text.conditions.is_empty() {
        Some(text.conditions.clone())
    } else if !text.tip.is_empty() && text.tip != line1 {
        Some(text.tip.clone())
    } else {
        None
    };
    let line3 = if !text.ubertip.is_empty() {
        Some(text.ubertip.clone())
    } else {
        None
    };
    if line1.is_empty() && line2.is_none() && line3.is_none() {
        return None;
    }
    let (gold, lumber) = super::cmd_prices::gold_lumber(&data.costs, id);
    let food = super::cmd_prices::numeric_key(&data.costs, id, "Foodcost").unwrap_or(0);
    let stock_max = super::cmd_prices::numeric_key(&data.costs, id, "StockMax");
    let mut frame = TipFrame::construct(0, 0).0;
    frame.render1.height = data.heights.name;
    frame.render2.height = data.heights.desc;
    frame.render3.height = data.heights.desc;
    for cell in &mut frame.costs {
        cell.height = data.heights.cost;
    }
    // 测宽未钉（emission 缺口 render1_wrap_width_unpinned）：显式 0 →
    // final_layout 取 MIN_WIDTH 下限。
    frame.render1.width_measure = 0.0;
    let mut layout_ops = Vec::new();
    frame.row_set(
        Some(line1.as_bytes()),
        line2.as_deref().map(str::as_bytes),
        line3.as_deref().map(str::as_bytes),
        [gold, lumber, 0],
        0,
        &mut layout_ops,
    );
    frame.show_flag = 1;
    Some(CommandTip {
        id: id.to_string(),
        text,
        gold,
        lumber,
        food,
        stock_max,
        line1,
        line2,
        line3,
        frame,
    })
}

/// 构建能力按钮 tooltip 帧（CMD-CARD-W 2026-12-22；[`build_tip_frame`]
/// 帧形同源——文本源=能力 Profile 并档；费用格=零（能力法力费成本行绑
/// 定体未转录＝沿留，本面不冒充））。
pub fn build_ability_tip_frame(data: &CommandTipData, id: &str) -> Option<CommandTip> {
    build_uncosted_tip_frame(data, id, data.ability_tip_text(id))
}

pub fn build_builtin_tip_frame(data: &CommandTipData, id: &str) -> Option<CommandTip> {
    build_uncosted_tip_frame(data, id, data.builtin_tip_text(id)?)
}

fn build_uncosted_tip_frame(
    data: &CommandTipData,
    id: &str,
    text: UnitTipText,
) -> Option<CommandTip> {
    let line1 = if !text.name.is_empty() {
        text.name.clone()
    } else {
        id.to_string()
    };
    let line2 = if !text.tip.is_empty() && text.tip != line1 {
        Some(text.tip.clone())
    } else {
        None
    };
    let line3 = if !text.ubertip.is_empty() {
        Some(text.ubertip.clone())
    } else {
        None
    };
    if line1.is_empty() && line2.is_none() && line3.is_none() {
        return None;
    }
    let mut frame = TipFrame::construct(0, 0).0;
    frame.render1.height = data.heights.name;
    frame.render2.height = data.heights.desc;
    frame.render3.height = data.heights.desc;
    for cell in &mut frame.costs {
        cell.height = data.heights.cost;
    }
    frame.render1.width_measure = 0.0;
    let mut layout_ops = Vec::new();
    frame.row_set(
        Some(line1.as_bytes()),
        line2.as_deref().map(str::as_bytes),
        line3.as_deref().map(str::as_bytes),
        [0, 0, 0],
        0,
        &mut layout_ops,
    );
    frame.show_flag = 1;
    Some(CommandTip {
        id: id.to_string(),
        text,
        gold: 0,
        lumber: 0,
        food: 0,
        stock_max: None,
        line1,
        line2,
        line3,
        frame,
    })
}

/// `[FontHeights] ToolTipName/ToolTipDesc/ToolTipCost`（缺/非正回退
/// 0.011）。
fn load_tip_heights(root: &Path) -> TipHeights {
    let Ok(mut chain) = war3::objdb::EffectChain::open(root) else {
        return TipHeights::default();
    };
    let (_, cfg) = MiscUiConfig::from_effective_chain(&mut chain);
    let pick = |key: &str| -> f32 {
        cfg.font_height(key)
            .filter(|h| *h > 0.0)
            .unwrap_or(DEFAULT_TIP_FONT_HEIGHT)
    };
    TipHeights {
        name: pick("ToolTipName"),
        desc: pick("ToolTipDesc"),
        cost: pick("ToolTipCost"),
    }
}

/// 去首尾成对双引号（仅一对；不处理转义引号——语料值形为 `"..."`）。
fn strip_quotes(s: &str) -> &str {
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        &s[1..s.len() - 1]
    } else {
        s
    }
}

/// Profile 值切分（`FUN_6f18bde0`，引号感知逗号）取首个值。
fn first_profile_element(raw: &str) -> String {
    war3::objability::split_profile_elements(raw)
        .into_iter()
        .next()
        .unwrap_or_default()
}

/// 大小写不敏感节/键字段读取（返回原始值，未清洗；节不存在 None）。
fn field_ci(table: &TxtObjectTable, id: &str, key: &str) -> Option<String> {
    let exact = table.section(id);
    let sec: &BTreeMap<String, String> = match exact {
        Some(sec) => sec,
        None => {
            let found_id = table.ids().find(|k| k.eq_ignore_ascii_case(id))?;
            table.section(found_id)?
        }
    };
    sec.iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, v)| v.clone())
}

/// 热键提取：`Hotkey` 键（清洗后取首个 ASCII 字母数字）→ 否则解析
/// `Tip`/`Ubertip` 的 `|cffffcc00X|r` 色标内单字母数字。
fn unit_hotkey(table: &TxtObjectTable, wts: &WtsTable, id: &str) -> Option<char> {
    let clean = |raw: &str| -> String {
        let first = first_profile_element(raw);
        let s = strip_quotes(first.trim());
        let s = wts.expand_in_place(s);
        strip_quotes(s.trim()).trim().to_string()
    };
    if let Some(raw) = field_ci(table, id, "Hotkey") {
        let v = clean(&raw);
        if let Some(c) = v
            .chars()
            .find(|c| c.is_ascii_alphanumeric())
            .filter(|_| v.chars().count() == 1 || v.chars().all(|c| c.is_ascii_alphanumeric()))
        {
            return Some(c);
        }
    }
    for key in ["Tip", "Ubertip", "Name"] {
        let Some(raw) = field_ci(table, id, key) else {
            continue;
        };
        let v = clean(&raw);
        if let Some(c) = markup_hotkey(&v) {
            return Some(c);
        }
    }
    None
}

/// 解析 `|cRRGGBB...X...|r` 色标：首段单 ASCII 字母数字（忽略大小写色码前缀
/// `|c` 与 8 位十六进制）。返回首个合法单字符。
pub fn markup_hotkey(s: &str) -> Option<char> {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i + 2 < bytes.len() {
        if bytes[i] == b'|' && (bytes[i + 1] == b'c' || bytes[i + 1] == b'C') {
            // 跳过 |c + 8 hex。
            let start = i + 2 + 8;
            if start < bytes.len() {
                if let Some(rel_end) = s[start..].find("|r") {
                    let inner = &s[start..start + rel_end];
                    let chars: Vec<char> = inner.chars().collect();
                    if chars.len() == 1 && chars[0].is_ascii_alphanumeric() {
                        return Some(chars[0]);
                    }
                    i = start + rel_end + 2;
                    continue;
                }
            }
        }
        i += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synth_table(pairs: &[(&str, &str, &str)]) -> TxtObjectTable {
        let mut t = TxtObjectTable::new();
        for &(id, k, v) in pairs {
            t.set(id, k, v);
        }
        t
    }

    fn data_with(
        strings: TxtObjectTable,
        funcs: TxtObjectTable,
        costs: TxtObjectTable,
    ) -> CommandTipData {
        CommandTipData {
            strings,
            command_strings: TxtObjectTable::new(),
            funcs,
            wts: WtsTable::default(),
            costs,
            ability_profile: Default::default(),
            heights: TipHeights::default(),
        }
    }

    #[test]
    fn markup_hotkey_extracts_single_colored_letter() {
        assert_eq!(markup_hotkey("Build |cffffcc00A|rltar of Kings"), Some('A'));
        assert_eq!(markup_hotkey("|cFFFFCC00q|rty"), Some('q'));
        assert_eq!(markup_hotkey("plain text"), None);
        assert_eq!(markup_hotkey("|cffffcc00AB|r"), None);
    }

    #[test]
    fn case_insensitive_fields_and_uber_tip_variant() {
        let strings = synth_table(&[
            ("Hmbr", "Name", "\"Lord of Olympus\""),
            ("Hmbr", "Tip", "\"Lord of Olympus\""),
            ("Hmbr", "Hotkey", ""),
            ("Hmbr", "UberTip", "\"Long description\""),
            ("halt", "Hotkey", "A"),
            ("halt", "Tip", "Build |cffffcc00A|rltar of Kings"),
        ]);
        let functions = synth_table(&[
            ("Hmbr", "Requires", "Altar of Kings, Blacksmith"),
            ("Hmbr", "Requires1", "Altar of Kings, Blacksmith"),
        ]);
        let costs = synth_table(&[("Hmbr", "Goldcost", "250"), ("Hmbr", "Lumbercost", "0")]);
        let data = data_with(strings, functions, costs);
        let t = data.tip_text("Hmbr");
        assert_eq!(t.name, "Lord of Olympus");
        assert_eq!(t.ubertip, "Long description");
        assert_eq!(t.conditions, "Altar of Kings, Blacksmith");
        assert_eq!(t.hotkey, None);
        let tip = build_tip_frame(&data, "Hmbr").expect("帧可建");
        assert_eq!(tip.line1, "Lord of Olympus");
        assert_eq!(tip.line2.as_deref(), Some("Altar of Kings, Blacksmith"));
        assert_eq!(tip.line3.as_deref(), Some("Long description"));
        assert_eq!((tip.gold, tip.lumber), (250, 0));
        assert_eq!(tip.frame.show_flag, 1);
        assert_eq!(
            tip.frame.render1.text(),
            Some(b"Lord of Olympus".as_slice())
        );
        assert_eq!(
            tip.frame.render2.text(),
            Some(b"Altar of Kings, Blacksmith".as_slice())
        );
        assert_eq!(
            tip.frame.render3.text(),
            Some(b"Long description".as_slice())
        );
        assert_eq!(tip.frame.costs[0].text(), Some(b"250".as_slice()));
        assert_eq!(tip.frame.costs[1].text(), None, "木价 0 不写成本格");
        assert!(tip.frame.width > 0.0 && tip.frame.height > 0.0);
        assert!(data.hotkey_matches("halt", 'a'));
        assert!(data.hotkey_matches("halt", 'A'));
        assert!(!data.hotkey_matches("halt", 'b'));
        // 大小写不敏感对象 id 查找。
        assert!(data.hotkey_matches("HALT", 'a'));
    }

    #[test]
    fn no_text_uses_id_title_and_tip_fallback_line2() {
        let strings = synth_table(&[
            ("n008", "Name", "\"Tavern\""),
            ("n008", "Tip", "Build Tavern"),
            ("n008", "Description", "Allows you to hire heroes."),
        ]);
        let data = data_with(strings, TxtObjectTable::new(), TxtObjectTable::new());
        let tip = build_tip_frame(&data, "n008").expect("帧可建");
        assert_eq!(tip.line1, "Tavern");
        assert_eq!(tip.line2.as_deref(), Some("Build Tavern"));
        assert_eq!(tip.line3.as_deref(), Some("Allows you to hire heroes."));
        assert_eq!(tip.frame.costs[0].text(), None, "无价不写成本格");
        // 全缺对象退化为 id 标题（仍可显示）。
        let tip = build_tip_frame(&data, "XXXX").expect("退化为 id");
        assert_eq!(tip.line1, "XXXX");
        assert!(tip.line2.is_none());
        assert!(tip.line3.is_none());
    }

    #[test]
    fn multi_value_profile_tooltip_uses_first_element() {
        let strings = synth_table(&[
            ("Hmbr", "Name", "\"Lord of Olympus\""),
            (
                "Hmbr",
                "UberTip",
                "\"Once a deity, master of storms.\",\" adept at offensive combat\",\" Thunder Clap\"",
            ),
            ("hfoo", "Hotkey", "\"Q\",\"W\""),
        ]);
        let data = data_with(strings, TxtObjectTable::new(), TxtObjectTable::new());
        let t = data.tip_text("Hmbr");
        assert_eq!(t.name, "Lord of Olympus");
        assert_eq!(
            t.ubertip, "Once a deity, master of storms.",
            "Profile 逗号多值只取首段，引号内逗号保留"
        );
        assert!(!t.ubertip.contains("adept at offensive combat"));
        assert!(!t.ubertip.contains("Thunder Clap"));
        assert_eq!(data.tip_text("hfoo").hotkey, Some('Q'));
    }

    #[test]
    fn trigstr_is_expanded() {
        let strings = synth_table(&[("hfoo", "Name", "\"TRIGSTR_100\"")]);
        let mut data = data_with(strings, TxtObjectTable::new(), TxtObjectTable::new());
        data.wts = WtsTable::parse(b"STRING 100\r\n{\r\nHero of the Storm\r\n}\r\n");
        let t = data.tip_text("hfoo");
        assert_eq!(t.name, "Hero of the Storm");
    }
}
