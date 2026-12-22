//! 能力对象数据面（通用命令卡数据源第一刀，2026-12-22；纯消费零新 REA job）。
//!
//! # ① 定位
//!
//! 能力 id → [`AbilityCardFields`]（命令卡按钮生成消费：图标/按钮位/热键/
//! 等级/法力/冷却/目标类型/订单名）。查询机制＝[`crate::objdb`] 同一
//! MetaData 驱动 machinery 的能力域实例（单源复用＝`StdBand`/`MetaTable`/
//! `lexical_value`/`QueryError`；能力域载荷不同：单标准带 AbilityData＋
//! AbilityMetaData＋txt Profile 双源）。
//!
//! # ② 证据锚（原版文件解析数据＋既档在库；查库命中零重复取证）
//!
//! - **CAbilityDB 0x6f6bf400＝`Units\AbilityData`＋键 `alias`**（e0229 增补
//!   §7 事实：DB ctor 体级全表）；**`Units\AbilityMetaData` 装载器
//!   FUN_6f6bf480**（e0229 事实W-1 九基名串各恰一引用站；语料全 War3Patch
//!   胜出，AbilityMetaData 216,026B／748 行／26 列＝e0310 登记钉
//!   sha `42249bc5…`）。
//! - **AbilityData.slk 95 列**（e0229 标准带列名实证：alias 键/DataA1..I4/
//!   levels；行键＝列 0 alias **非** code 列——e0310 S1 教训承）。安装档
//!   828,693B sha `ddc36080…`（e0310 登记钉）。
//! - **Profile 双源**（AbilityMetaData slk 列＝`Profile` 的 fourCC 本窗机械
//!   读数，`.local/cmdcard-w` 语料探针）：`aart`→Profile/Art（icon·index 0）、
//!   `abpx`/`abpy`→Profile/Buttonpos（index 0/1）、`aubx`/`auby`→Profile/
//!   UnButtonpos（index 0/1）、`ahky`→Profile/Hotkey（char·Strings 侧）、
//!   `atp1`/`aut1`→Profile/Tip·Untip（repeat=3·index 0）、`anam`→Profile/
//!   Name、`aord`→Profile/Order（E-0310 Q4 订单名域）；SLK 侧 `alev`→
//!   AbilityData/levels、`amcs1`→Cost1、`acdn1`→Cool1、`atar1`→targs1。
//!   **节键形真档读数**：Func 节＝`Art=`/`Buttonpos=0,2`/`Order=defend`
//!   （map_HumanAbilityFunc [Adef]）；Strings 节＝`Name=`/`Tip=|cffffcc00D|
//!   refend`/`Hotkey=C`（map_HumanAbilityStrings [AHtc]——热键在 Strings 侧）。
//! - **Profile txt 带域**（本窗真档在档读数）：Common/Campaign/Item/Human/
//!   Orc/NightElf/Undead/Neutral 各 `AbilityFunc.txt`＋`AbilityStrings.txt`
//!   ——安装生效链命中全八族（Common 3,476B..Neutral 113,144B）。地图包
//!   同名档整档替换安装带值（DotA 真档：Campaign 134,665B/Human 105,964B/
//!   Neutral 196,599B 等）；`CustomAbilityFunc.txt`/裸名 `AbilityFunc.txt`
//!   安装链与地图包**均缺**＝真档缺席，不入带列。
//! - **地图覆盖带**（DotA 真档读数）：包自嵌 `Units\AbilityData.slk`
//!   1,247,984B（4,374 行）＝**alias 键覆盖带**（行在档=行胜出、缺行回落
//!   安装带——真档负证：包内 **`AHtc` 无 X1 alias 行**〔`K"AHtc"` 全为
//!   X2 code 引用〕而 DotA 英雄 heroAbilList 恒用标准 AHtc id；整档替换
//!   语义下 AHtc 面全失＝负证。SMLoadCustomSLK 0x6f33a0b2 装
//!   载站=e0229 §⑥ 在档；行内格级 merge vs 行级替换真值序沿留）；
//!   **包无 `Units\AbilityMetaData.slk`**（真档缺席读数，与 UnitMetaData
//!   同形）⇒ MetaData 恒安装生效链。
//! - **订单名→id 单源**＝`world_runtime::spell::order_table::ORDER_TABLE`
//!   （E-0310 Q4；Game.dll 0x6f46a570 真字节 348 条）——`Order=` 串查 id。
//!
//! # ③ 机械/语义转录说明
//!
//! - MetaData 驱动 fourCC（**LE 键形**——objdb `MetaTable::load` 同构；与
//!   spell 域 `fourcc()` 大端位型互为字节反转＝objinfo 头注「两域键形不同」
//!   在档事实）→（带,列,type,index）解析；Profile 命中改走 txt 表
//!   （[`Self::profile_field`]），SLK 查询走 [`Self::standard_field`]。
//! - **Profile index 拆分**＝引号感知逗号拆分取第 `index` 元（Buttonpos
//!   `"0,2"` 双元素/Tip 逐级逗号表；引号内逗号不拆——真档 Ubertip 值含
//!   `"<Adef,DataA1>..%"` 引号内逗号＝机械事实）。index=-1 原样承载。
//! - 节查取序＝**alias 节优先、缺键回落 code 节**（实例覆写胜基类缺省；
//!   code 列＝AbilityData/`code` 列）。alias==code 时回落退化为单查。
//!   引擎 alias/code 双节回落序真值＝沿留（本序＝显式声明承载）。
//! - Profile txt 装载序＝调用方按 [`ABILITY_PROFILE_INSTALL`]＋地图包同名
//!   档后表覆写（[`ABILITY_PROFILE_MAP`] 序；真值序＝沿留④同形——DotA
//!   语料 id 跨档实测无交集下序不敏感）。
//! - `Unset`=格缺（引擎缺失默认值块不复制）；未知对象＝单带 `has_row` 全
//!   缺（[`QueryError::UnknownObject`] 同形，带域=AbilityData）。
//!
//! # ④ 显式未决/UNPROVEN 边界
//!
//! - 引擎 Profile 多档叠加的**真值装载序**未取证（安装八族序＋地图包相对
//!   序＝显式声明；真值序沿留——DotA 真档跨档键级实测无交集）。
//! - alias→code 节回落序与引擎 profile 查取体体级未取证＝显式声明承载。
//! - `Unart`/`Unbuttonpos`（未激活态图标/按钮位）与 `Researchart`/
//!   `Researchbuttonpos`（学习面板域）只登记不消费（状态机沿留）。
//! - 引号感知逗号拆分对引擎解析器的字节级等价性＝词法面推断（真档样张
//!   全过）；引擎解析体内级沿留。
//! - 能力域地图修改面（war3map.w3a）不入本面（E-0310 装载链域）——本面
//!   恒标准值（`effective_field` applied=None 结构化如实）。

use crate::objdb::{lexical_value, FieldValue, MetaTable, OwnedCell, QueryError, StdBand};
use crate::objtxt::TxtObjectTable;
use std::path::Path;

/// 四字 ASCII→MetaData LE 键形（objinfo `cc` 同构；模块头「两域键形」注）。
const fn cc(s: &str) -> u32 {
    let b = s.as_bytes();
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

/// 地图覆盖档胜出档位（objdb `MAP_BAND_WINNER` 同值口径＝链长下标）。
const MAP_BAND_WINNER: usize = crate::objdb::EFFECTIVE_CHAIN.len();

/// 能力族标准带（e0229 §7：CAbilityDB 单带；键列 alias）。
pub const ABILITY_FAMILY_BANDS: [(&str, &str); 1] = [("AbilityData", "Units\\AbilityData")];

/// 查询带域（=标准带单带；全缺判定域）。
pub const ABILITY_QUERY_BANDS: [&str; 1] = ["AbilityData"];

/// AbilityMetaData 基名（装载器锚=事实W-1 FUN_6f6bf480）。
pub const ABILITY_META_BASE: &str = "Units\\AbilityMetaData";

/// Profile txt 安装链序（后表覆写前表；真值序＝沿留，见模块头④）。
pub const ABILITY_PROFILE_INSTALL: [&str; 16] = [
    "Units\\CommonAbilityFunc.txt",
    "Units\\CampaignAbilityFunc.txt",
    "Units\\ItemAbilityFunc.txt",
    "Units\\HumanAbilityFunc.txt",
    "Units\\OrcAbilityFunc.txt",
    "Units\\NightElfAbilityFunc.txt",
    "Units\\UndeadAbilityFunc.txt",
    "Units\\NeutralAbilityFunc.txt",
    "Units\\CommonAbilityStrings.txt",
    "Units\\CampaignAbilityStrings.txt",
    "Units\\ItemAbilityStrings.txt",
    "Units\\HumanAbilityStrings.txt",
    "Units\\OrcAbilityStrings.txt",
    "Units\\NightElfAbilityStrings.txt",
    "Units\\UndeadAbilityStrings.txt",
    "Units\\NeutralAbilityStrings.txt",
];

/// 地图包覆盖档序（后表覆写；同名成员缺档＝跳过）。DotA 真档包内无
/// CustomAbilityFunc/裸名 AbilityFunc 族＝不在列（真档缺席读数）。
pub const ABILITY_PROFILE_MAP: [&str; 16] = [
    "Units\\CommonAbilityFunc.txt",
    "Units\\CampaignAbilityFunc.txt",
    "Units\\ItemAbilityFunc.txt",
    "Units\\HumanAbilityFunc.txt",
    "Units\\OrcAbilityFunc.txt",
    "Units\\UndeadAbilityFunc.txt",
    "Units\\NightElfAbilityFunc.txt",
    "Units\\NeutralAbilityFunc.txt",
    "Units\\CommonAbilityStrings.txt",
    "Units\\CampaignAbilityStrings.txt",
    "Units\\ItemAbilityStrings.txt",
    "Units\\HumanAbilityStrings.txt",
    "Units\\OrcAbilityStrings.txt",
    "Units\\UndeadAbilityStrings.txt",
    "Units\\NightElfAbilityStrings.txt",
    "Units\\NeutralAbilityStrings.txt",
];

/// Profile txt 装载（安装生效链＋地图包覆盖档后表覆写；单面单一源——
/// 调用方=命令卡窗/测试）。缺档跳过＝真档缺席如实。返回并档与装载档数。
pub fn load_ability_profile(root: &Path, map: &str) -> (TxtObjectTable, usize) {
    let mut table = TxtObjectTable::new();
    let mut loaded = 0usize;
    let mut chain_eff = crate::objdb::EffectChain::open(root).ok();
    for name in ABILITY_PROFILE_INSTALL {
        let Some(hit) = chain_eff
            .as_mut()
            .and_then(|c| c.read_effective(name.as_bytes()))
        else {
            continue;
        };
        if let Ok(t) = crate::objtxt::parse_txt_object_table(&hit.bytes) {
            table.merge(t);
            loaded += 1;
        }
    }
    let mut archive = crate::mapload::MapArchive::open(Path::new(map)).ok();
    if let Some(arc) = archive.as_mut() {
        for name in ABILITY_PROFILE_MAP {
            if let Ok(bytes) = arc.read(name.as_bytes()) {
                if let Ok(t) = crate::objtxt::parse_txt_object_table(&bytes) {
                    table.merge(t);
                    loaded += 1;
                }
            }
        }
    }
    (table, loaded)
}

/// 能力族对象库（安装标准带＋地图覆盖带＋AbilityMetaData）。
pub struct AbilityObjDb {
    band: StdBand,
    /// 地图覆盖带（alias 行在档=行胜出；None=地图包无覆盖档）。
    overlay: Option<StdBand>,
    meta: MetaTable,
    /// alias→code（AbilityData/`code` 列；覆盖带优先、安装带补——Profile
    /// 节回落键）。
    code_of: HashMap4,
}

/// alias→code 四字映射（BTreeMap 有序承载；键=alias 四字，值=code 四字）。
#[derive(Debug, Clone, Default)]
struct HashMap4(std::collections::BTreeMap<[u8; 4], [u8; 4]>);

impl HashMap4 {
    fn get(&self, k: &[u8]) -> Option<[u8; 4]> {
        let mut key = [0u8; 4];
        for (i, b) in k.iter().take(4).enumerate() {
            key[i] = *b;
        }
        self.0.get(&key).copied()
    }
    fn insert(&mut self, k: &[u8], v: [u8; 4]) {
        let mut key = [0u8; 4];
        for (i, b) in k.iter().take(4).enumerate() {
            key[i] = *b;
        }
        self.0.insert(key, v);
    }
}

impl AbilityObjDb {
    /// 从生效链装载（安装带恒装载＝回退域；`map` 在档且包内
    /// `Units\AbilityData.slk` 在＝**alias 键覆盖带**（overlay：行在档=
    /// 行胜出、缺格回落安装带——DotA 真档实证：包自嵌档 4,374 行
    /// **缺标准行 `AHtc` alias**〔本窗读数：包内 `K"AHtc"` 仅 X2 code
    /// 引用、X1 alias 无〕而 DotA 英雄 heroAbilList 恒用标准 AHtc id，
    /// 整档替换语义下 AHtc 面全失＝负证；覆盖带逐 alias 替换＝承载，
    /// 行内格级 merge vs 行级替换真值序沿留）。MetaData 恒安装生效链
    /// （包无 Units\AbilityMetaData.slk＝真档缺席读数）。
    pub fn load_effective(
        chain: &mut crate::objdb::EffectChain,
        map: Option<&Path>,
    ) -> std::io::Result<Self> {
        let mut map_archive = Vec::new();
        if let Some(p) = map {
            match crate::mapload::MapArchive::open(p) {
                Ok(a) => map_archive.push(a),
                Err(e) => {
                    return Err(std::io::Error::other(format!(
                        "地图包打开失败（{}）：{e}",
                        p.display()
                    )))
                }
            }
        }
        let (_, base) = ABILITY_FAMILY_BANDS[0];
        let member = format!("{base}.slk");
        let band = Self::load_chain_band(chain, &member)?;
        let overlay =
            if let Some(arc) = map_archive.first_mut() {
                let member_bytes = member.as_bytes();
                if arc.contains(member_bytes) {
                    let bytes = arc.read(member_bytes).map_err(|e| {
                        std::io::Error::other(format!("地图 {member} 读取失败: {e}"))
                    })?;
                    Some(StdBand::load(base, MAP_BAND_WINNER, &bytes).map_err(|e| {
                        std::io::Error::other(format!("地图 {member} 解析失败: {e}"))
                    })?)
                } else {
                    None
                }
            } else {
                None
            };
        let meta_name = format!("{ABILITY_META_BASE}.slk");
        let Some(hit) = chain.read_effective(meta_name.as_bytes()) else {
            return Err(std::io::Error::other(format!("MetaData 缺档: {meta_name}")));
        };
        let meta = MetaTable::load(ABILITY_META_BASE, hit.winner, &hit.bytes)
            .map_err(|e| std::io::Error::other(format!("{meta_name} 解析失败: {e}")))?;
        // alias→code 装载期读齐（`code` 列；覆盖带行优先、安装带行补；
        // 四字 ASCII 值才登记）。
        let mut code_of = HashMap4::default();
        let mut collect_code = |band: &StdBand| {
            for key in band.row_keys() {
                let Some(code) = band.cell(key, b"code") else {
                    continue;
                };
                if code.value.len() == 4 && code_of.get(key).is_none() {
                    code_of.insert(
                        key,
                        [code.value[0], code.value[1], code.value[2], code.value[3]],
                    );
                }
            }
        };
        if let Some(overlay) = overlay.as_ref() {
            collect_code(overlay);
        }
        collect_code(&band);
        Ok(AbilityObjDb {
            band,
            overlay,
            meta,
            code_of,
        })
    }

    fn load_chain_band(
        chain: &mut crate::objdb::EffectChain,
        member: &str,
    ) -> std::io::Result<StdBand> {
        let Some(hit) = chain.read_effective(member.as_bytes()) else {
            return Err(std::io::Error::other(format!("标准带缺档: {member}")));
        };
        StdBand::load(ABILITY_FAMILY_BANDS[0].1, hit.winner, &hit.bytes)
            .map_err(|e| std::io::Error::other(format!("{member} 解析失败: {e}")))
    }

    /// alias 行单格（覆盖带行在档=行胜出〔缺格回落安装带〕；安装带补）。
    fn cell_of(&self, ability_id: &[u8], col: &[u8]) -> Option<OwnedCell> {
        if let Some(overlay) = self.overlay.as_ref() {
            if overlay.has_row(ability_id) {
                if let Some(c) = overlay.cell(ability_id, col) {
                    return Some(OwnedCell {
                        value: c.value.clone(),
                        quoted: c.quoted,
                    });
                }
            }
        }
        self.band.cell(ability_id, col).map(|c| OwnedCell {
            value: c.value.clone(),
            quoted: c.quoted,
        })
    }

    /// alias 行在档判定（覆盖带∨安装带）。
    fn has_row(&self, ability_id: &[u8]) -> bool {
        self.overlay.as_ref().is_some_and(|o| o.has_row(ability_id))
            || self.band.has_row(ability_id)
    }

    /// MetaData 解析（fourCC→（带名 Option，列，type，index）；None=Profile
    /// 虚带——调用方分流 [`Self::profile_field`]）。未知 fourCC＝
    /// [`QueryError::UnknownField`]。
    fn resolve_field(
        &self,
        fourcc: u32,
    ) -> Result<(Option<Vec<u8>>, Vec<u8>, Vec<u8>, i32), QueryError> {
        let f = self
            .meta
            .field(fourcc)
            .ok_or(QueryError::UnknownField(fourcc))?;
        let slk = if f.slk.as_ref() == b"Profile" {
            None
        } else {
            Some(f.slk.as_ref().to_vec())
        };
        Ok((slk, f.field.to_vec(), f.typ.to_vec(), f.index))
    }

    /// 标准值查询（行=alias、列=MetaData field；SLK 带域）。Profile 字段
    /// ＝[`QueryError::ProfileBand`]（分流 [`Self::profile_field`]）。
    pub fn standard_field(&self, ability_id: &[u8], fourcc: u32) -> Result<FieldValue, QueryError> {
        let (slk, col, typ, _index) = self.resolve_field(fourcc)?;
        let Some(slk) = slk else {
            return Err(QueryError::ProfileBand);
        };
        if slk.as_slice() != ABILITY_QUERY_BANDS[0].as_bytes() {
            return Err(QueryError::BandNotLoaded(slk.into_boxed_slice()));
        }
        match self.cell_of(ability_id, &col) {
            Some(cell) => Ok(lexical_value(&cell, &typ)),
            None => {
                if !self.has_row(ability_id) {
                    Err(self.unknown_object(ability_id))
                } else {
                    Ok(FieldValue::Unset)
                }
            }
        }
    }

    /// 逐级标准值查询（level 1 起的列名后缀形：MetaData field 词干＋
    /// 级号——`amcs`→`Cost1..Cost4`/`acdn`→`Cool1..`/`atar`→`targs1..`/
    /// `DataA..` 等＝AbilityData 95 列真档列名读数；直接列先查，缺格
    /// 回落后缀形）。其余同 [`Self::standard_field`]。
    pub fn standard_field_level(
        &self,
        ability_id: &[u8],
        fourcc: u32,
        level: u32,
    ) -> Result<FieldValue, QueryError> {
        let direct = self.standard_field(ability_id, fourcc)?;
        if !matches!(direct, FieldValue::Unset) {
            return Ok(direct);
        }
        let (slk, col, typ, _index) = self.resolve_field(fourcc)?;
        if slk.is_none() {
            return Ok(direct);
        }
        let mut col = col;
        col.extend(level.to_string().into_bytes());
        match self.cell_of(ability_id, &col) {
            Some(cell) => Ok(lexical_value(&cell, &typ)),
            None => Ok(direct),
        }
    }

    /// 有效定义查询（能力域地图修改面不入本面——模块头④；恒标准值、
    /// applied=None 结构化如实）。
    pub fn effective_field(
        &self,
        ability_id: &[u8],
        fourcc: u32,
    ) -> Result<crate::objdb::EffectiveField, QueryError> {
        let standard = self.standard_field(ability_id, fourcc)?;
        Ok(crate::objdb::EffectiveField {
            value: standard.clone(),
            standard,
            applied: None,
        })
    }

    /// Profile 虚带查询（txt 表；节序=alias 节优先、缺键回落 code 节）。
    /// 命中按 MetaData index 拆分（引号感知逗号；index<0 原样）。值恒 Str
    /// （txt 词法面；数值读在消费侧）。未命中＝Unset。
    pub fn profile_field(
        &self,
        ability_id: &[u8],
        fourcc: u32,
        profile: &TxtObjectTable,
    ) -> Result<FieldValue, QueryError> {
        let (slk, col, _typ, index) = self.resolve_field(fourcc)?;
        if let Some(slk) = slk {
            return Err(QueryError::BandNotLoaded(slk.into_boxed_slice()));
        }
        let Ok(key) = std::str::from_utf8(&col) else {
            return Ok(FieldValue::Unset);
        };
        let Ok(alias) = std::str::from_utf8(ability_id) else {
            return Ok(FieldValue::Unset);
        };
        // alias 节优先，缺键回落 code 节（模块头③声明序）。
        let raw = match profile.get(alias, key) {
            Some(v) => Some(v.to_string()),
            None => {
                let code = self.code_of.get(ability_id);
                match code.and_then(|c| std::str::from_utf8(&c).ok().map(str::to_string)) {
                    Some(code) if code != alias => profile.get(&code, key).map(str::to_string),
                    _ => None,
                }
            }
        };
        let Some(raw) = raw else {
            return Ok(FieldValue::Unset);
        };
        if index < 0 {
            return Ok(FieldValue::Str(raw.into_bytes().into_boxed_slice()));
        }
        let parts = split_profile_elements(&raw);
        Ok(match parts.into_iter().nth(index as usize) {
            Some(v) => FieldValue::Str(v.into_bytes().into_boxed_slice()),
            None => FieldValue::Unset,
        })
    }

    /// 单格原始词（测试/审计面；绕 MetaData——列名直查；覆盖带行胜出序
    /// 同 [`Self::cell_of`]）。
    pub fn raw_cell(&self, ability_id: &[u8], col: &[u8]) -> Option<OwnedCell> {
        self.cell_of(ability_id, col)
    }

    /// 安装标准带访问（测试/审计面；覆盖带经 [`Self::raw_cell`] 生效序）。
    pub fn band(&self) -> &StdBand {
        &self.band
    }

    /// 地图覆盖带访问（测试/审计面；None=无覆盖档）。
    pub fn overlay(&self) -> Option<&StdBand> {
        self.overlay.as_ref()
    }

    /// MetaData 访问（测试/审计面）。
    pub fn meta(&self) -> &MetaTable {
        &self.meta
    }

    fn unknown_object(&self, ability_id: &[u8]) -> QueryError {
        let mut id = [0u8; 4];
        for (i, b) in ability_id.iter().take(4).enumerate() {
            id[i] = *b;
        }
        QueryError::UnknownObject {
            id,
            missing_bands: ABILITY_QUERY_BANDS.iter().copied().collect(),
        }
    }

    /// 能力按钮显示域读面（命令卡消费单源；每 fourCC 一次 Profile/SLK 查询
    /// ——字段域=模块头②锚表）。
    pub fn card_fields(&self, ability_id: &[u8], profile: &TxtObjectTable) -> AbilityCardFields {
        let p = |fourcc: u32| -> Option<String> {
            match self.profile_field(ability_id, fourcc, profile) {
                Ok(FieldValue::Str(b)) => String::from_utf8(b.to_vec()).ok(),
                _ => None,
            }
        };
        let i = |fourcc: u32| -> Option<i32> {
            match self.standard_field(ability_id, fourcc) {
                Ok(FieldValue::Int(v)) => Some(v),
                Ok(FieldValue::Real(r)) => Some(r as i32),
                Ok(FieldValue::Str(b)) => std::str::from_utf8(&b)
                    .ok()
                    .and_then(|s| s.trim().parse().ok()),
                _ => None,
            }
        };
        let f = |fourcc: u32| -> Option<f32> {
            match self.standard_field_level(ability_id, fourcc, 1) {
                Ok(FieldValue::Int(v)) => Some(v as f32),
                Ok(FieldValue::Real(v)) => Some(v),
                Ok(FieldValue::Str(b)) => std::str::from_utf8(&b)
                    .ok()
                    .and_then(|s| s.trim_start().parse().ok()),
                _ => None,
            }
        };
        let s1 = |fourcc: u32| -> Option<String> {
            match self.standard_field_level(ability_id, fourcc, 1) {
                Ok(FieldValue::Str(b)) => String::from_utf8(b.to_vec()).ok(),
                _ => None,
            }
        };
        let button = || -> Option<(i32, i32)> {
            let x = p(cc("abpx")).and_then(|v| v.trim().parse().ok());
            let y = p(cc("abpy")).and_then(|v| v.trim().parse().ok());
            match (x, y) {
                (Some(x), Some(y)) => Some((x, y)),
                _ => None,
            }
        };
        AbilityCardFields {
            art: p(cc("aart")).filter(|v| !v.is_empty()),
            button: button(),
            hotkey: p(cc("ahky"))
                .and_then(|v| v.trim().as_bytes().first().copied())
                .filter(|&b| b.is_ascii_alphanumeric()),
            tip: p(cc("atp1")),
            ubertip: p(cc("aub1")),
            name: p(cc("anam")),
            order_name: p(cc("aord")).filter(|v| !v.is_empty()),
            levels: i(cc("alev")),
            cost1: f(cc("amcs")),
            cool1: f(cc("acdn")),
            targs1: s1(cc("atar")),
        }
    }
}

/// 引号感知逗号拆分（Profile index 元素承载；`"…,…"` 内逗号不拆——真档
/// Ubertip 值含引号内逗号＝机械事实）。空段保留；级数越界＝Unset（消费侧
/// None）。
pub fn split_profile_elements(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for c in raw.chars() {
        match c {
            '"' => {
                in_quotes = !in_quotes;
                cur.push(c);
            }
            ',' if !in_quotes => out.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    out.push(cur);
    out
}

/// 能力按钮显示域（一次解析快照；None=格缺/Unset）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AbilityCardFields {
    /// `aart` Profile/Art（icon；空串=无图标——Avul 真档缺席同形）。
    pub art: Option<String>,
    /// `abpx`/`abpy` Profile/Buttonpos（列,行；命令卡 4 列×3 行域内才显）。
    pub button: Option<(i32, i32)>,
    /// `ahky` Profile/Hotkey（单 ASCII 字母数字；空/非字母数字=无热键）。
    pub hotkey: Option<u8>,
    /// `atp1` Profile/Tip（级 0 元素）。
    pub tip: Option<String>,
    /// `aut1` Profile/Untip（级 0 元素）。
    pub ubertip: Option<String>,
    /// `anam` Profile/Name（Strings 侧；缺席=None）。
    pub name: Option<String>,
    /// `aord` Profile/Order（订单名；`ORDER_TABLE` 查 id）。
    pub order_name: Option<String>,
    /// `alev` AbilityData/levels。
    pub levels: Option<i32>,
    /// `amcs1` AbilityData/Cost1（级 1 法力）。
    pub cost1: Option<f32>,
    /// `acdn1` AbilityData/Cool1（级 1 冷却）。
    pub cool1: Option<f32>,
    /// `atar1` AbilityData/targs1（目标类型词表原样；空/`_`＝无目标型）。
    pub targs1: Option<String>,
}

impl AbilityCardFields {
    /// 按钮可见门（图标在＋按钮位在 4×3 域内；Avul 真档缺席同形——无图标
    /// 或越界按钮位＝不显）。
    pub fn showable(&self) -> bool {
        self.art.is_some()
            && self
                .button
                .is_some_and(|(x, y)| (0..4).contains(&x) && (0..3).contains(&y))
    }

    /// 命令格下标（`y*4+x`；行序自上而下、列序自左而右——与
    /// `game_hud::selection::command_cell_rects` 网格同源）。`showable()` 假
    /// 才有值。
    pub fn cell(&self) -> Option<usize> {
        let (x, y) = self.button?;
        if !(0..4).contains(&x) || !(0..3).contains(&y) {
            return None;
        }
        Some((y * 4 + x) as usize)
    }

    /// 目标型（targs 词表非空且非 `_`——点/目标订单面；真档 Aatk 行
    /// `air,ground,friend,self,vuln,invu`／Avul 行 `_` 同形机械事实）。
    pub fn has_targets(&self) -> bool {
        match self.targs1.as_deref() {
            None => false,
            Some(v) => {
                let t = v.trim();
                !t.is_empty() && t != "_"
            }
        }
    }
}
