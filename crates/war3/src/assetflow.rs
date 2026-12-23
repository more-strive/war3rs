//! 资产链接入（E-0157 认领刀·线三子窗）：绑定 `mpq::Archive` 内容源 →
//! 版本化名解析（`"%s_V%d"` 消费契约）→ BLP 解码输出 → 精灵/背景可消费的
//! 解码像素输出面。
//!
//! 证据链（全部为在库已登记证据的只读消费，零 REA job）：
//! - E-0157/E-0159/E-0160：注册表运行期对象模型（`assetreg::RegistryHost`
//!   §⑧——宿主/桶/节点 {+4 hash, +0x18 名, +0x1c intern 值串}、负缓存、
//!   CustomSkin 域门、双池 bit22 谓词、安装点三站）；
//! - E-0156 ②/E-0096 ③：内容生产者 = `[Skins]` 装载器 FUN_6f32a2b0
//!   （"Skins" 键枚举皮肤名 + **恒注册 "Default"**；注册表 = 名→intern
//!   值串映射）；
//! - E-0183 ①：映射链 = FDF 裸名 → war3skins.txt 键 → 皮肤值路径 →
//!   `[Skins]` 装载器 → 版本化名注册表（war3skins 键空间 = 注册表名空间）；
//! - E-0160 ④：`CampaignFile_V%d` 版本化名双文件（读侧 ctor 链）；
//! - E-0008/E-0029：`"%s_V%d"` 版本化名格式（`glue::versioned_name`）；
//! - E-0026/E-0055：profile 文法（`profile::parse`）与覆盖域；
//! - E-0006/E-0043/E-0007/E-0110：MPQ 抽取面（`mpq::Archive`；完整覆盖链
//!   产品 = `mpq::chain`，本模块按优先级序逐源试查的简化绑定）；
//! - E-0051/E-0057/E-0045/E-0046：BLP1 双路解码（`blp` 公共 API 消费）。
//!
//! **绑定声明**（本模块对未证粒度的接缝，逐处标注，不冒充原版内部断言）：
//! 1. **哈希注入**：Ordinal_590 算法未证（E-0149 仅登记调用目标
//!    `assetreg::HASH_CALL_TARGET`）——节内寻桶哈希由注入函数给定，只影响
//!    桶分布、不影响模型语义（E-0159 事实⑤语义与具体哈希无关）。
//! 2. **节→域映射**：E-0156/E-0096 登记到「[Skins] 键集=注册表内容来源 +
//!    恒注册 Default」粒度；节级作用域未字节证实。语料形态（War3Patch.mpq
//!    `UI\war3skins.txt`：[Main] 仅 "Skins" 键；[Human]/[Orc]/[NightElf]/
//!    [Undead] 种族节；**[Default] 节 360 键含 CampaignFile_V1/GlueMusic_V1**
//!    ）与「[Default] 节 = 缺省域内容、种族节 = CustomSkin 域内容」绑定
//!    一致——按此绑定落码，未证处已标注。
//! 3. **覆盖序**：多源试查按构造优先级序（首源优先）；完整覆盖序产品面 =
//!    `mpq::chain`（E-0044/E-0110），本模块不重复实现链序。
//!
//! **边界**：cinematic 请求链运行期实验归 P0 收口班 e0159 面（本模块零
//! 运行期实验）；模型装载深层（assetreg §⑤ 装载四体）沿留；负缓存**写入**
//! 方 = 播放核装载失败路径（assetreg §②）不属本流——本流对注册表只读
//! 查询 + 内容安装（[Skins] 生产者侧）。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::assetreg::{resolve_name, CustomSkinGate, NodeQuery, RegistryHost, ResolveOutcome};
use crate::blp::{self, Header, Mip, Pixels};
use crate::glue::versioned_name;
use crate::mpq::{Archive, CryptTable};
use crate::profile;

/// 资产流错误（每变体锚定证据事实/绑定声明）。
#[derive(Debug)]
pub enum AssetFlowError {
    /// 档打开/抽取失败（`mpq::Archive` 透传）。
    Archive(std::io::Error),
    /// 注册表解析 miss（含负条目判据——解析器两段全 miss，E-0147 §①）。
    NameMiss(String),
    /// 值串存在但资产不在任何内容源（E-0093 查档 miss 哨兵路径同形——
    /// E-0183 ①：皮肤系统缺失键走查档 miss）。
    AssetNotInArchive { name: String },
    /// BLP 头解析/解码失败（`blp::BlpError` 透传，E-0051/E-0057）。
    Blp(blp::BlpError),
}

impl std::fmt::Display for AssetFlowError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Archive(e) => write!(f, "内容源访问失败: {e}"),
            Self::NameMiss(n) => write!(f, "注册表名解析 miss: {n}"),
            Self::AssetNotInArchive { name } => write!(f, "值串资产不在内容源: {name}"),
            Self::Blp(e) => write!(f, "BLP 解码失败: {e}"),
        }
    }
}

impl std::error::Error for AssetFlowError {}

/// 音频资源读取错误（缺失/解码失败二分——音频资源池消费面，E-0237 错误面
/// 的读取侧承接）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SoundReadError {
    /// 名不在任何内容源（逐源 `Archive::find` 未命中）。
    Missing(String),
    /// 在档但抽取/多法链解码失败（`read_file` 错误串透传——含归档缺陷扇区，
    /// E-0237 事实⑤ `GhoulWarcry1.wav` 末扇区形）。
    Decode { name: String, detail: String },
}

impl std::fmt::Display for SoundReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing(n) => write!(f, "音频资源不在内容源: {n}"),
            Self::Decode { name, detail } => write!(f, "音频资源解码失败: {name}: {detail}"),
        }
    }
}

impl std::error::Error for SoundReadError {}

/// war3skins.txt 解析产物（`profile::parse` 复用，E-0026/E-0055 文法）。
#[derive(Debug, Clone, Default)]
pub struct SkinsContent {
    /// `[Main]` "Skins" 键值序（逗号切分，FUN_6f18bde0 形——profile 解析器
    /// 原生多值）。`[Skins]` 装载器枚举源（E-0096 ③）。
    pub skins_list: Vec<String>,
    /// 节名 → 键值对序（值取首值原样；路径值不含逗号——逗号仅出现在
    /// "Skins" 枚举键）。
    pub sections: Vec<(String, Vec<(String, String)>)>,
}

/// 解析 war3skins 文本（UTF-8 透明处理；`profile::parse` 行文法原样消费）。
pub fn parse_skins_content(bytes: &[u8]) -> SkinsContent {
    let doc = profile::parse(bytes);
    let mut out = SkinsContent::default();
    for section in doc.sections() {
        let mut pairs = Vec::new();
        for entry in section.entries() {
            let first = match entry.values.first() {
                Some(v) => v.clone(),
                None => continue,
            };
            if entry.key == "Skins" {
                // 逗号切分由 profile 解析器完成（FUN_6f18bde0 形多值）。
                for v in &entry.values {
                    out.skins_list.push(v.clone());
                }
                continue;
            }
            pairs.push((entry.key.clone(), first));
        }
        out.sections.push((section.name.clone(), pairs));
    }
    out
}

/// 解码像素输出面（精灵/背景可消费）：宽高 + 通道字节（`Pixels::bytes()`；
/// 4 B/px BGRA 或 2 B/px 16 位——`Pixels` 变体自带格式，E-0051/E-0057）。
#[derive(Debug, Clone)]
pub struct DecodedSurface {
    pub width: u32,
    pub height: u32,
    pub pixels: Pixels,
}

impl DecodedSurface {
    /// 通道字节面。
    pub fn bytes(&self) -> &[u8] {
        self.pixels.bytes()
    }
}

/// 资产流：内容源绑定 + 版本化名注册表（`assetreg::RegistryHost` §⑧ 模型）
/// + BLP 解码输出。
pub struct AssetFlow {
    /// 内容源（**构造序 = 优先级序，首源优先**；覆盖序绑定声明见模块头）。
    sources: Vec<Archive>,
    crypt: CryptTable,
    /// 缺省域注册表（[Default] 节内容；恒注册 Default 面，E-0096 ③）。
    default_domain: RegistryHost,
    /// CustomSkin 域表（种族节内容；域门 = `active_skin`）。
    skin_domains: BTreeMap<String, RegistryHost>,
    /// 活动皮肤（`None` = 域门关 [`CustomSkinGate::Closed`]）。
    active_skin: Option<String>,
    /// 皮肤名清单（"Skins" 键枚举 + 恒注册 "Default"）。
    skins_list: Vec<String>,
    /// 节内寻桶哈希注入（Ordinal_590 未证——绑定声明 1）。
    hasher: Box<dyn Fn(&str) -> u32>,
    /// 惰性扩容桶数（容量策略未证，构造给定；E-0159 事实⑤同注）。
    rehash_bucket_count: usize,
}

impl AssetFlow {
    /// 打开内容源（构造序 = 优先级序）。至少一源。
    pub fn open(paths: &[PathBuf]) -> std::io::Result<Self> {
        assert!(!paths.is_empty(), "至少一个内容源");
        let mut sources = Vec::with_capacity(paths.len());
        for p in paths {
            sources.push(Archive::open(p)?);
        }
        Ok(Self {
            sources,
            crypt: CryptTable::new(),
            default_domain: RegistryHost::uninit(64),
            skin_domains: BTreeMap::new(),
            active_skin: None,
            skins_list: Vec::new(),
            hasher: Box::new(fnv1a),
            rehash_bucket_count: 64,
        })
    }

    /// 对局地形资源。E-0231a 6f76ee40 按 w3i +0x444 拼 "%c.mpq"，
    /// Storm!293 的键 6 排在 Patch(8) 与 Local(3) 之间（E-0044、E-0130）。
    /// 挂载失败不撤下已有卷。每次装配使用独立的源表，切图时不保留上张图的卷。
    pub fn open_terrain(root: &Path, tileset: Option<u8>) -> std::io::Result<Self> {
        let paths = crate::objdb::EFFECTIVE_CHAIN.map(|name| root.join(name));
        let mut flow = Self::open(&paths)?;
        let Some(letter) = tileset else {
            return Ok(flow);
        };
        let mut name = *b"_.mpq";
        name[0] = letter;
        for (parent, path) in flow.sources.iter().zip(&paths) {
            let Some((_, index)) = parent.find(&flow.crypt, &name) else {
                continue;
            };
            let Some(block) = parent.block_table.get(index as usize) else {
                break;
            };
            // E-0098 0x22bdb..22ceb：嵌套卷共享父文件，以未压缩块起点为基址。
            if block.exists() && block.flags & 0x1_ff00 == 0 {
                if let Ok(archive) = Archive::open_at(path, u64::from(block.offset)) {
                    flow.sources.insert(1, archive);
                }
            }
            break;
        }
        Ok(flow)
    }

    /// 替换哈希注入（Ordinal_590 算法未证——注入面即绑定声明 1）。
    pub fn with_hasher(mut self, hasher: Box<dyn Fn(&str) -> u32>) -> Self {
        self.hasher = hasher;
        self
    }

    /// 设置惰性扩容桶数（容量策略未证——E-0159 事实⑤，调用方给定）。
    pub fn with_rehash_buckets(mut self, buckets: usize) -> Self {
        assert!(buckets > 0 && buckets.is_power_of_two());
        self.rehash_bucket_count = buckets;
        self.default_domain = RegistryHost::uninit(buckets);
        self
    }

    fn hash(&self, name: &str) -> u32 {
        (self.hasher)(name)
    }

    /// `[Skins]` 内容生产者绑定（E-0156 ② 键集→值串 + E-0096 ③ 恒注册
    /// Default + E-0183 ① 键空间=名空间）：
    /// - `[Default]` 节逐键装入缺省域（`RegistryHost::write_value` 契约 =
    ///   `FN_NODE_VALUE_WRITER` 节点值写入面）；
    /// - 种族节逐键装入对应 CustomSkin 域；
    /// - "Skins" 键值序 + 恒注册 "Default" 构成皮肤清单（枚举源 E-0096 ③）。
    ///
    /// **皮肤名节点**（枚举产物 Orc/Human/…）的值串写方未证（FUN_6f18af20
    /// 回调注册链未开，E-0096 ③）——本绑定只登记名清单、不向注册表冒充值。
    /// 返回安装键数（缺省域 + 各皮肤域合计）。
    pub fn install_skins_content(&mut self, war3skins: &[u8]) -> usize {
        let content = parse_skins_content(war3skins);
        self.skins_list = content.skins_list;
        if !self.skins_list.iter().any(|s| s == "Default") {
            self.skins_list.push("Default".to_string()); // 恒注册（E-0096 ③）
        }
        self.default_domain = RegistryHost::uninit(self.rehash_bucket_count);
        self.skin_domains.clear();
        let mut installed = 0usize;
        for (section, pairs) in content.sections {
            for (key, value) in pairs {
                let hash = self.hash(&key);
                if section == "Default" {
                    self.default_domain.write_value(hash, &key, Some(value));
                } else {
                    let host = self
                        .skin_domains
                        .entry(section.clone())
                        .or_insert_with(|| RegistryHost::uninit(self.rehash_bucket_count));
                    host.write_value(hash, &key, Some(value));
                }
                installed += 1;
            }
        }
        installed
    }

    /// 设置活动皮肤（CustomSkin 域门：`Some` = 门开
    /// [`CustomSkinGate::Open`]；`None` = 门关）。未登记皮肤名不改变门态
    /// （域表无该节 = 域查询恒 miss 的等价形态）。
    pub fn set_active_skin(&mut self, skin: Option<&str>) {
        self.active_skin = skin.map(str::to_string);
    }

    /// 活动皮肤名。
    pub fn active_skin(&self) -> Option<&str> {
        self.active_skin.as_deref()
    }

    /// 皮肤名清单（"Skins" 枚举 + 恒注册 Default）。
    pub fn skins_list(&self) -> &[String] {
        &self.skins_list
    }

    /// 解析器门序消费（[`resolve_name`]）：域门 → 域查询 → 注册表查询
    /// （+0x1c 非零判据）→ 二段缺省域。本绑定中注册表与缺省域同为
    /// `[Default]` 内容（绑定声明 2），两段同查询一次。
    pub fn resolve(&self, name: &str) -> ResolveOutcome {
        let hash = self.hash(name);
        let gate = match &self.active_skin {
            Some(_) => CustomSkinGate::Open,
            None => CustomSkinGate::Closed,
        };
        let customskin_hit = match &self.active_skin {
            Some(skin) => match self.skin_domains.get(skin) {
                Some(host) => match host.query(hash, name) {
                    NodeQuery::Hit(v) => Some(Some(v)),
                    _ => Some(None),
                },
                None => Some(None),
            },
            None => None,
        };
        let registry_hit = self.default_domain.query(hash, name);
        let default_domain_hit = self.default_domain.query(hash, name);
        resolve_name(gate, customskin_hit, registry_hit, default_domain_hit)
    }

    /// 版本化名解析（`"%s_V%d"` 消费契约——E-0008/E-0029 格式串 +
    /// E-0160 ④ CampaignFile_V%d 读侧 + E-0129 ④ 屏乐再版本化）。
    /// `version` 原样透传（`DAT_6fb592f0` 运行期值未证——E-0160 未决③沿留，
    /// 不替调用方解释 ROC/TFT）。
    pub fn resolve_versioned(&self, base: &str, version: u32) -> ResolveOutcome {
        self.resolve(&versioned_name(base, version))
    }

    /// 命中便捷形：解析成功返值串，miss 返 [`AssetFlowError::NameMiss`]。
    pub fn resolve_hit(&self, name: &str) -> Result<String, AssetFlowError> {
        match self.resolve(name) {
            ResolveOutcome::Hit(v) => Ok(v),
            ResolveOutcome::Miss => Err(AssetFlowError::NameMiss(name.to_string())),
        }
    }

    /// 值串变体切分（`;` 分隔——war3skins.txt 语料注释行原文
    /// "// Note: List music files separated by a ';'"；E-0129 ④ 变体枚举的
    /// 消费粒度）。空串段剔除。
    pub fn split_variants(value: &str) -> Vec<&str> {
        value.split(';').filter(|s| !s.is_empty()).collect()
    }

    /// 逐源试查（首源优先；覆盖序绑定声明见模块头）。
    pub fn read_asset(&mut self, name: &str) -> std::io::Result<Vec<u8>> {
        let mut last = None;
        for archive in &mut self.sources {
            match archive.read_file(&self.crypt, name.as_bytes()) {
                Ok(data) => return Ok(data),
                Err(e) => last = Some(e),
            }
        }
        Err(last.unwrap_or_else(|| std::io::Error::other("无内容源")))
    }

    /// 音频资源分类读取（音频资源池消费面）：逐源 `find` 先行——名不在任何
    /// 内容源 = [`SoundReadError::Missing`]；在档但抽取/多法链解码失败 =
    /// [`SoundReadError::Decode`]（错误串透传，含 E-0237 归档缺陷扇区面）。
    /// 与 [`Self::read_asset`] 同首源优先序，仅错误面二分不同。
    pub fn read_sound(&mut self, name: &str) -> Result<Vec<u8>, SoundReadError> {
        for archive in &mut self.sources {
            if archive.find(&self.crypt, name.as_bytes()).is_some() {
                return archive
                    .read_file(&self.crypt, name.as_bytes())
                    .map_err(|e| SoundReadError::Decode {
                        name: name.to_string(),
                        detail: e.to_string(),
                    });
            }
        }
        Err(SoundReadError::Missing(name.to_string()))
    }

    /// 解析 → 抽档 → BLP 解码 → 像素输出面（mip 0）。
    pub fn decode_blp(&mut self, name: &str, mip: u32) -> Result<DecodedSurface, AssetFlowError> {
        let data = self.read_asset(name).map_err(AssetFlowError::Archive)?;
        decode_blp_bytes(&data, mip).map_err(AssetFlowError::Blp)
    }

    /// 注册表命中 → 抽档 → 解码（全链：名 → 值串路径 → 像素面）。
    pub fn decode_by_name(
        &mut self,
        name: &str,
        mip: u32,
    ) -> Result<DecodedSurface, AssetFlowError> {
        let path = self.resolve_hit(name)?;
        match self.read_asset(&path) {
            Ok(data) => decode_blp_bytes(&data, mip).map_err(AssetFlowError::Blp),
            Err(_) => Err(AssetFlowError::AssetNotInArchive { name: path }),
        }
    }

    /// 注册表命中 → 资产在档性检查（E-0160 ④ CampaignFile_V%d 双文件/
    /// E-0151 case2 `Ordinal_289` 在档检查的流侧对应）。值串按变体切分逐个
    /// 检查（值串 = `;` 变体列——语料注释行格式；E-0129 ④ 变体枚举消费
    /// 粒度），任一变体在档即 `true`。
    pub fn asset_present(&mut self, name: &str) -> Result<bool, AssetFlowError> {
        let value = self.resolve_hit(name)?;
        for variant in Self::split_variants(&value) {
            for archive in &mut self.sources {
                if archive.read_file(&self.crypt, variant.as_bytes()).is_ok() {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}

/// BLP 字节解码（`blp` 公共 API 消费：type!=1 → JPEG 路
/// [`blp::decode_jpeg_mip`]；type==1 → 调色板路 [`blp::decode_palette_mip`]，
/// E-0051/E-0057 分路判据）。
pub fn decode_blp_bytes(data: &[u8], mip: u32) -> Result<DecodedSurface, blp::BlpError> {
    let header = Header::parse(data)?;
    let Mip {
        level: _,
        width,
        height,
        pixels,
    } = if header.kind != 1 {
        blp::decode_jpeg_mip(data, mip)?
    } else {
        blp::decode_palette_mip(data, mip)?
    };
    Ok(DecodedSurface {
        width,
        height,
        pixels,
    })
}

/// 绑定注入哈希（FNV-1a 32 位）：**非 Ordinal_590**（算法未证）——仅作
/// 模型寻桶的确定性哈希（绑定声明 1）。产品侧替换须经取证。
pub fn fnv1a(s: &str) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for b in s.as_bytes() {
        h ^= u32::from(*b);
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// 语料定位（testdata 基准语料；开发/测试用，不入库不随包——成品资产策略）。
pub fn corpus_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone")
        .join(name)
}
