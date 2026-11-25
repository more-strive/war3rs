//! 按名取串原语域模型（`glue::getstr`——FUN_6f090b00 消费，E-0246 事实①）。
//!
//! 证据（纯消费零新 REA job）：
//! - **原语**（E-0246 事实①）：`get_string(key@ECX, dest@EDX, size@栈)`；
//!   `RET 4`（单栈参）；key/dest/size 三非空门→`dest[0]=0`（先清空）→
//!   **主表 0x6fbb9cd4 查**（STRINGHASHNODE：Ordinal_590 哈希+Ordinal_508
//!   strcmp 复核）→ miss 或值空（+0x1c==0）**再查回退表 0x6fbb9cac**→
//!   命中 `strncpy(dest, 节点+0x1c, size)` 返 1；任一门失败返 0（dest 已
//!   清空）。
//! - **域填充者**：FDF StringList 装载体 `FUN_6f060bd0`+scope 插入
//!   0x6f06a3ef/45c+惰建 0x6f090d8f——语料侧 `UI\FrameDef\GlobalStrings.fdf`
//!   /`NetworkStrings.fdf`/`DateStrings.fdf`（E-0011 861 条域同族；
//!   **e0294 事实④ 三档语料锚**＝[`STRLIST_CORPUS`]——生效档均 War3Patch
//!   胜出、UTF-8 BOM、zh-CN 值面带 |C 色标）。
//! - **双表内容归属未证**（E-0246 未决②——哪张装哪些档）：`main`/
//!   `fallback` 由调用方指派；查找序只在键冲突时影响结果。
//!
//! 站点键取串（[`fetch_text_for`]）桥接 [`crate::glue::popupface::
//! FETCH_SITES`] 行键——失败面（如 LMJoin c0 的 NETERROR_*
//! NOPLAYERNAMESPECIFIED）可取真实文案进 [`crate::dialog::face`] 显示。

use crate::fdf::tree::StringDomain;

/// 取串双表（主表 0x6fbb9cd4→回退表 0x6fbb9cac）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetStringTables {
    main: std::collections::BTreeMap<String, String>,
    fallback: std::collections::BTreeMap<String, String>,
}

impl GetStringTables {
    /// 从 FDF 文档域构建（`StringDomain::from_documents`——E-0111 承载；
    /// 主/回退指派序=调用方〔未决②〕）。
    pub fn from_domains(main: &StringDomain, fallback: &StringDomain) -> Self {
        Self {
            main: main.entries().clone(),
            fallback: fallback.entries().clone(),
        }
    }

    /// 双表回退查取（事实①语义：主表 miss 或值空→回退表；命中拷
    /// `strncpy(dest, 值, size)`——模型=截 `buf_size-1` 字符〔strncpy
    /// 上限语义，NUL 细分未证注记〕；miss=`None`——dest 先清空面由调用
    /// 方承载）。
    pub fn get(&self, key: &str, buf_size: usize) -> Option<String> {
        let hit = self
            .main
            .get(key)
            .filter(|v| !v.is_empty())
            .or_else(|| self.fallback.get(key).filter(|v| !v.is_empty()))?;
        if buf_size == 0 {
            return Some(String::new());
        }
        Some(hit.chars().take(buf_size - 1).collect())
    }

    /// 主表容量（审计面）。
    pub fn len_main(&self) -> usize {
        self.main.len()
    }

    /// 回退表容量（审计面）。
    pub fn len_fallback(&self) -> usize {
        self.fallback.len()
    }
}

/// 站点键取串（[`crate::glue::popupface::FETCH_SITES`] 行键序——首命中
/// 键；行无钉键/全 miss=`None`：键未 dump 行=E-0246 §B 覆盖面之外的
/// 如实缺省）。
pub fn fetch_text_for(
    tables: &GetStringTables,
    screen: u8,
    case: Option<u32>,
    buf_size: u32,
) -> Option<String> {
    let site = crate::glue::popupface::outcome_at(screen, case)?;
    for key in site.keys {
        if let Some(text) = tables.get(key, buf_size as usize) {
            return Some(text);
        }
    }
    None
}

// ─────────────────────────────────────────────────────────────────────────────
// 三档语料锚（e0294 事实④：glue 屏 UI StringList zh-CN 串档——生效链
// War3Patch 胜出〔E-0130 8>3>1>0〕；FDF StringList 装载带 E-0111 域→
// 本模块双表消费）
// ─────────────────────────────────────────────────────────────────────────────

/// 一档 UI StringList 语料锚（e0294 事实④ 表行逐值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StrListCorpusAnchor {
    /// MPQ 内路径。
    pub path: &'static str,
    /// 胜出档（三档均 War3Patch.mpq——基档 war3.mpq 被覆盖）。
    pub archive: &'static str,
    /// 字节长。
    pub bytes: u64,
    /// sha256（十六进制小写）。
    pub sha256: &'static str,
    /// 键数（probe 格式名提取**下界**；装载器口径含尾/异形——Global/Network
    /// 装载器数为 929/200〔E-0246 追记四〕）。
    pub keys_probe_lower_bound: usize,
    /// CJK 字数（probe 口径）。
    pub cjk_chars: usize,
}

/// glue 屏三档语料锚（e0294 事实④：GlobalStrings 头注释自述「strings used
/// through out the glue screens and in-game ui」——glue 屏中文串源语料=本
/// 三档；值面带 `|Cffffffff` 色标〔E-0111 修饰文法域语料实证〕）。
pub const STRLIST_CORPUS: [StrListCorpusAnchor; 3] = [
    StrListCorpusAnchor {
        path: "UI\\FrameDef\\GlobalStrings.fdf",
        archive: "War3Patch.mpq",
        bytes: 69_972,
        sha256: "8f15e34c8b05a915daa4c3f55c5e00b5eaae6f5a792992a88056ab09bd9552d7",
        keys_probe_lower_bound: 924,
        cjk_chars: 8249,
    },
    StrListCorpusAnchor {
        path: "UI\\FrameDef\\NetworkStrings.fdf",
        archive: "War3Patch.mpq",
        bytes: 23_199,
        sha256: "79a97f8720106f006e9f8ba8108ade78732fe44b92a01a3ffdfdc1a6bbd89a47",
        keys_probe_lower_bound: 195,
        cjk_chars: 3762,
    },
    StrListCorpusAnchor {
        path: "UI\\FrameDef\\DateStrings.fdf",
        archive: "War3Patch.mpq",
        bytes: 861,
        sha256: "8763854008e42dede5e390c48ff9136e31ab48e12af066b941913f112f11e722",
        keys_probe_lower_bound: 19,
        cjk_chars: 47,
    },
];

/// 三档 UTF-8 BOM（EF BB BF——zh-CN 值面）。
pub const STRLIST_CORPUS_BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];

/// 三档 CJK 总字数（probe 口径——zh-CN 串档语料面成立判据）。
pub const STRLIST_CORPUS_CJK_TOTAL: usize = 12_058;

#[cfg(test)]
mod tests {
    use super::*;

    fn domain(pairs: &[(&str, &str)]) -> StringDomain {
        let fdf_body: String = pairs
            .iter()
            .map(|(k, v)| format!("    {} \"{}\",\n", k, v))
            .collect();
        let fdf = format!("StringList {{\n{}}}\n", fdf_body);
        let doc = crate::fdf::parse(&fdf).expect("FDF 解析");
        StringDomain::from_documents(std::iter::once(&doc)).expect("域构建")
    }

    /// 双表回退+值空回退+截断+miss 四面（合成域）。
    #[test]
    fn tables_get_semantics() {
        // 空值条目在 StringDomain 构建时已丢（E-0111）——主表 miss 路径承载
        // 「值空→回退」面（引擎 +0x1c==0 语义在 get 内）。
        let main = domain(&[("A", "main-a"), ("SHARED", "main-x")]);
        let fallback = domain(&[("B", "fb-b"), ("EMPTY", "fb-e")]);
        let tables = GetStringTables::from_domains(&main, &fallback);
        assert_eq!(tables.get("A", 64).as_deref(), Some("main-a"), "主表命中");
        assert_eq!(tables.get("B", 64).as_deref(), Some("fb-b"), "回退表命中");
        assert_eq!(
            tables.get("EMPTY", 64).as_deref(),
            Some("fb-e"),
            "主表 miss（引擎值空同路）→回退（+0x1c==0 语义）"
        );
        assert_eq!(tables.get("MISSING", 64), None, "双表 miss=None");
        // strncpy 截断：buf_size-1 字符。
        assert_eq!(tables.get("A", 4).as_deref(), Some("mai"));
        assert_eq!(tables.get("A", 0).as_deref(), Some(""), "零容量=空串");
        assert_eq!(tables.len_main(), 2);
        assert_eq!(tables.len_fallback(), 2);
    }

    /// 站点桥接：LMJ c0 行键 NETERROR_NOPLAYERNAMESPECIFIED（合成域）。
    #[test]
    fn fetch_text_for_site_bridge() {
        let main = domain(&[("NETERROR_NOPLAYERNAMESPECIFIED", "请输入玩家名。")]);
        let tables = GetStringTables::from_domains(&main, &Default::default());
        assert_eq!(
            fetch_text_for(&tables, 8, Some(0x00), 0x200).as_deref(),
            Some("请输入玩家名。")
        );
        // 无钉键行（MM c5）→ None（键未 dump 面）。
        assert_eq!(fetch_text_for(&tables, 2, Some(0x05), 0x200), None);
        // 无站点行 → None。
        assert_eq!(fetch_text_for(&tables, 2, Some(0x00), 0x200), None);
    }
}
