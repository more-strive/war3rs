//! txt 定义档解析域（ini 风格对象表：`[对象 id]` 节＋`Key=Value` 行）。
//!
//! # ① 定位
//!
//! 安装根与地图包内的 `Units\*Func.txt` 族（NeutralUnitFunc.txt/
//! StandardUnitFunc.txt/CustomUnitFunc.txt 等）＝WC3 标准 txt 定义档——
//! 产品六标准带只装载 .slk（`objdb::UNIT_FAMILY_BANDS`），txt 族解析面由
//! 本模块承载（首个消费者＝酒馆售表装载：`Sellunits` 列→
//! [`crate::script_runtime::tick_exec::SellUnitsAbility`] 登记）。
//!
//! # ② 证据锚（真档机械读数＋E-0323 摘要钉值；零 REA job）
//!
//! - **真档格式**（本窗读数探针：DotA v6.83d.w3x 内嵌 MPQ →
//!   `Units\NeutralUnitFunc.txt` 40,471B＝e0323-opening-camera-a.txt
//!   MEMBERS L15 size/sha 钉值 `4cee965a…`）：首部 `//` 注释行；`[HERO]`
//!   特节；对象节＝`[对象 id]`（如 `[n008]`）；节内行＝`Key=Value`
//!   （`Art=ReplaceableTextures\CommandButtons\BTNTavern.blp`）；空行分隔。
//!   全档 207 节。
//! - **Sellunits 值形**（e0323 摘要 L130–L141 逐字＋真档对拍）＝逗号分隔
//!   4CC 单位 id 串（`Sellunits=Hmbr,Hjai,H004,Hblm,N00B,N0EG,H00A,Emoo,`
//!   `Emns,H00S,N01A,E02J`＝n008 12 项；n0GJ 8 项）。
//! - **war3skins.txt [Default]**（War3Patch.mpq 43,953B＝tip 链覆盖序生效
//!   档，B4k `DefaultButton`@0x6f98b228 键串既档 join）：`DefaultButton=`
//!   `ReplaceableTextures\CommandButtons\BTNTemp.blp`＝命令卡图标兜底键真值
//!   （消费侧＝cmdbar_icon::DEFAULT_BUTTON_KEY 产品面）。
//!
//! # ③ 机械/语义转录说明
//!
//! 行式扫描：`//` 开头＝注释跳；`[` 开头且 `]` 结尾＝节头（id=括内原样，
//! 大小写保留——DotA 自定义 id 大小写敏感：`n008`≠`N008`＝E-0323 事实 B
//! 表原样）；首个 `=` 拆 Key/Value（Value 含后续所有 `=` 原样）；空行跳；
//! 跳过 UTF-8 BOM（`CommandStrings.txt` 真档首节带 BOM）。重复节头＝行并回当前节（真档 207 节无重复
//! ＝防御承载）。`sell_table` 解析：`Sellunits` 值按 `,` 拆→每段 trim→
//! 4 字节 ASCII→`i32::from(u32::from_be_bytes)`＝fourCC 大端位型（与
//! `UnitRecord::unit_id` 位型同构——DotA id 常量先例 `TAVERN_N008=
//! 0x6e_30_30_38`）；空段跳过（真档无空段＝防御承载）。
//!
//! # ④ 显式未决/UNPROVEN 边界
//!
//! - **txt 定义档叠加覆盖序**（安装根基档＋地图包覆盖档的字段级 merge；
//!   引擎多档叠加装载序）未取证——DotA 场景地图档自足（n008 全字段在
//!   地图档内＝真档读数），产品通道＝调用方按优先序喂档、后表覆写前表
//!   （[`TxtObjectTable::merge`]；单档直读＝结构化缺席如实）。
//! - 键名大小写语义（引擎查取大小写不敏感形态）未取证——产品按原样
//!   精确匹配承载（`Sellunits`/`Art` 真档键名原样）。
//! - `Value` 尾缀形态（真档无引号/转义）＝原样承载，无引号语义。

use std::collections::BTreeMap;
use std::path::Path;

use crate::mapload::MapArchive;
use crate::objdb::EffectChain;

/// Load the unit Func and Strings tables shared by the HUD and JASS.
/// Keep the client merge order from E-0323 and R532: effective installation
/// members first, then map members. The full original-engine merge order is open.
pub fn load_unit_profile(root: &Path, map: Option<&mut MapArchive>) -> (TxtObjectTable, usize) {
    let mut table = TxtObjectTable::new();
    let mut bands_loaded = 0;
    let mut merge = |bytes: &[u8]| {
        if let Ok(parsed) = parse_txt_object_table(bytes) {
            table.merge(parsed);
            bands_loaded += 1;
        }
    };
    if let Ok(mut install) = EffectChain::open(root) {
        for member in [
            r"Units\CustomUnitFunc.txt",
            r"Units\HumanUnitFunc.txt",
            r"Units\OrcUnitFunc.txt",
            r"Units\NightElfUnitFunc.txt",
            r"Units\UndeadUnitFunc.txt",
            r"Units\NeutralUnitFunc.txt",
            r"Units\HumanUnitStrings.txt",
            r"Units\OrcUnitStrings.txt",
            r"Units\NightElfUnitStrings.txt",
            r"Units\UndeadUnitStrings.txt",
            r"Units\NeutralUnitStrings.txt",
            r"Units\CampaignUnitStrings.txt",
        ] {
            if let Some(hit) = install.read_effective(member.as_bytes()) {
                merge(&hit.bytes);
            }
        }
    }
    if let Some(map) = map {
        for member in [
            r"Units\CampaignUnitFunc.txt",
            r"Units\HumanUnitFunc.txt",
            r"Units\OrcUnitFunc.txt",
            r"Units\UndeadUnitFunc.txt",
            r"Units\NightElfUnitFunc.txt",
            r"Units\NeutralUnitFunc.txt",
            r"Units\CampaignUnitStrings.txt",
            r"Units\HumanUnitStrings.txt",
            r"Units\OrcUnitStrings.txt",
            r"Units\UndeadUnitStrings.txt",
            r"Units\NightElfUnitStrings.txt",
            r"Units\NeutralUnitStrings.txt",
        ] {
            if let Ok(bytes) = map.read(member.as_bytes()) {
                merge(&bytes);
            }
        }
    }
    (table, bands_loaded)
}

/// txt 定义档解析错误（域前缀惯例；行号随行报）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxtTableError {
    /// 出错行号（1 起）。
    pub line: usize,
    /// 原因（结构化短句）。
    pub what: String,
}

/// txt 定义档表（`[对象 id]` 节×`Key=Value` 行；BTreeMap 有序承载）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TxtObjectTable {
    sections: BTreeMap<String, BTreeMap<String, String>>,
}

impl TxtObjectTable {
    /// 空表。
    pub fn new() -> Self {
        Self::default()
    }

    /// 对象 id 集合（节序＝文档序）。
    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.sections.keys().map(String::as_str)
    }

    /// 节查取（id 原样精确匹配）。
    pub fn section(&self, id: &str) -> Option<&BTreeMap<String, String>> {
        self.sections.get(id)
    }

    /// 键查取（节内 `Key` 原样精确匹配）。
    pub fn get(&self, id: &str, key: &str) -> Option<&str> {
        self.sections.get(id)?.get(key).map(String::as_str)
    }

    /// 后表覆写前表（键级覆盖；叠加覆盖序语义＝显式输入，见模块头④）。
    pub fn merge(&mut self, later: TxtObjectTable) {
        for (id, fields) in later.sections {
            self.sections.entry(id).or_default().extend(fields);
        }
    }

    /// 单键写入（节不存在则建节；覆盖既有键）——SLK 列值并入合并表
    /// 的写入面（例如 `Units\UnitBalance.slk` 的 `goldcost`→`Goldcost`；
    /// 与 [`Self::merge`] 同一后表覆写前表语义）。
    pub fn set(&mut self, id: &str, key: &str, value: &str) {
        self.sections
            .entry(id.to_owned())
            .or_default()
            .insert(key.to_owned(), value.to_owned());
    }

    /// `Sellunits` 售表解析（逗号分隔 4CC→fourCC 大端位型 i32 矢量；
    /// 缺键/空值＝None；空段跳过＝防御承载）。
    pub fn sell_table(&self, id: &str) -> Option<Vec<i32>> {
        let raw = self.get(id, "Sellunits")?;
        let mut out = Vec::new();
        for seg in raw.split(',') {
            let seg = seg.trim();
            let b = seg.as_bytes();
            if b.len() != 4 {
                continue;
            }
            out.push(u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as i32);
        }
        Some(out)
    }

    /// `Art` 图标路径（原样；缺席＝None）。
    pub fn art(&self, id: &str) -> Option<&str> {
        self.get(id, "Art")
    }
}

/// ini 风格 txt 定义档解析（模块头③行式规则；字节输入，ASCII 假设＝
/// 真档读数；非 UTF-8 字节＝结构化错误如实不丢字）。
pub fn parse_txt_object_table(bytes: &[u8]) -> Result<TxtObjectTable, TxtTableError> {
    let text = std::str::from_utf8(bytes).map_err(|e| TxtTableError {
        line: 0,
        what: format!("非 UTF-8 字节：{e}"),
    })?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut table = TxtObjectTable::default();
    let mut current: Option<String> = None;
    for (no, raw) in text.lines().enumerate() {
        let line = raw.trim_end_matches('\r');
        let line = line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if line.starts_with('[') {
            if !line.ends_with(']') || line.len() < 3 {
                return Err(TxtTableError {
                    line: no + 1,
                    what: format!("节头形态异常：{line}"),
                });
            }
            let id = &line[1..line.len() - 1];
            current = Some(id.to_string());
            table.sections.entry(id.to_string()).or_default();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return Err(TxtTableError {
                line: no + 1,
                what: format!("非 Key=Value 行：{line}"),
            });
        };
        let Some(id) = &current else {
            return Err(TxtTableError {
                line: no + 1,
                what: format!("节外键值行：{line}"),
            });
        };
        table
            .sections
            .get_mut(id)
            .expect("节头已建（current 从节头置位）")
            .insert(key.to_string(), value.to_string());
    }
    Ok(table)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 合成向量（全环境）：节头/键值/注释/空行/多节/值含等号。
    #[test]
    fn parses_ini_style_sections() {
        let bytes = b"// header comment\n\
                      [HERO]\n\
                      DependencyOr=Hamg,Hblm=1,2\n\
                      \n\
                      [n008]\n\
                      Art=ReplaceableTextures\\CommandButtons\\BTNTavern.blp\n\
                      Sellunits=Hmbr,Hjai,H004\n";
        let t = parse_txt_object_table(bytes).expect("合成档解析");
        assert_eq!(
            t.art("n008"),
            Some("ReplaceableTextures\\CommandButtons\\BTNTavern.blp")
        );
        let sell = t.sell_table("n008").expect("售表在");
        assert_eq!(sell.len(), 3);
        assert_eq!(sell[0], u32::from_be_bytes(*b"Hmbr") as i32);
        assert_eq!(sell[2], u32::from_be_bytes(*b"H004") as i32);
        // 值含等号＝首个 = 拆分，右侧原样。
        assert_eq!(t.get("HERO", "DependencyOr"), Some("Hamg,Hblm=1,2"));
        assert!(t.sell_table("HERO").is_none(), "无 Sellunits 键＝None");
    }

    #[test]
    fn malformed_inputs_are_structured_errors() {
        // 非节头括号行。
        let e = parse_txt_object_table(b"[abc").expect_err("结构化错误");
        assert_eq!(e.line, 1);
        // 节外键值行。
        let e = parse_txt_object_table(b"Art=x\n").expect_err("结构化错误");
        assert_eq!(e.line, 1);
        // 非 UTF-8。
        assert!(parse_txt_object_table(&[0xff, 0xfe]).is_err());
    }

    #[test]
    fn merge_overrides_later_keys() {
        let mut base = parse_txt_object_table(b"[n008]\nArt=a.blp\n").unwrap();
        let later = parse_txt_object_table(b"[n008]\nArt=b.blp\n[nw2l]\nX=1\n").unwrap();
        base.merge(later);
        assert_eq!(base.art("n008"), Some("b.blp"));
        assert_eq!(base.get("nw2l", "X"), Some("1"));
    }

    #[test]
    fn set_creates_section_and_overwrites_key() {
        let mut table = TxtObjectTable::new();
        table.set("Hmbr", "Goldcost", "425");
        table.set("Hmbr", "Goldcost", "250");
        table.set("Hmbr", "Lumbercost", "0");
        assert_eq!(table.get("Hmbr", "Goldcost"), Some("250"));
        assert_eq!(table.get("Hmbr", "Lumbercost"), Some("0"));
        assert_eq!(table.ids().collect::<Vec<_>>(), vec!["Hmbr"]);
    }
}
