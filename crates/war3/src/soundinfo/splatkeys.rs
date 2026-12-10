//! 贴花名注册表（`TSHashTable<CSplatKeys>`）＋`Splats\SplatData` 装载＋SPL/FPT 臂音频切片
//! （E-0279 增补⑯② × 增补⑪ × E-0293①；AUDIO-W4 消费窗 2026-12-10）。
//!
//! ① 定位：SPL/FPT 事件臂（`FUN_6f7646d0`）以贴花名查询注册表取 `CSplatKeys` 节点，
//!    经 ext2（Sound 侧）判读送解析器 `FUN_6f33b210` 查 AnimLookups 标签——水面足迹
//!    族（AWBS/AWST）即此链。本模块交付：注册表行为面、SplatData 列映射勘正承载、
//!    臂音频切片可调入口（按「已触发事件」语义；装载模型不点火）。
//! ② 证据锚：`docs/evidence/e0279.md` 增补⑯②（宿主/节点/列映射勘正/缺省支/执行台①
//!    T1–T4）＋增补⑪（臂音频门/缺省节点）＋`evidence/summaries/e0279d-audio-ev4.txt`
//!    （135/135，sha256 `f129e03f…`）与 `evidence/summaries/e0279c-audio-ev3.txt`
//!    （174/174，`f429af34…`）＋`docs/evidence/e0293.md` 事实①（节点域归属/RTTI/
//!    缺省节点）。真档：`Splats\SplatData.slk`（War3x.mpq）。
//! ③ 机械转录：哈希＝FNV-1 32 位（执行台 T2/T3/T4 核：节点 `+8`＝`fnv(名)`，基
//!    `0x811c9dc5`、每字节异或后乘 `0x01000193`）；查询＝惰建早退→`哈希 & 掩码`→
//!    桶链扫描首个哈希相等节点（同构家族判读，见 ④）；`GetOrAdd`＝惰建（4 桶/掩码 3）
//!    →保桶检查→头插桶链；写方缺省支＝四域 0＋ext1="SUCK"/ext2="NULL" 注册在查询名下；
//!    ext 双 5 字符（`Ordinal_501(..,5)`＋装载拼装体 `strncpy cap 5`）；ext2 判读＝
//!    首 4 字节 dword 与 `'NULL'` 比较（`cmp [esi+0x35],'NULL'`）。
//! ④ 未决边界（不补猜）：
//!    - **扩容重分布体未 dump**（`FUN_6f765b80`）：触发条件按静态记录形态落码
//!      （链深>13 且掩码<0x1fff；原文「或」按 T2/T4 锚判读为上限门——T2 首插后仍
//!      4 桶/掩码 3），触发仅计数 [`SplatKeysRegistry::grow_requests`] 不重分布
//!      （显式不建模，见骨架显式拒绝面）；同构表 AnimLookups 的「链深>13」已记
//!      勘误候选（e0279.md 事件查表消费勘误①），本表阈值无执行级验证（T4 未越阈）
//!      ——测试不越阈。
//!    - **HASHKEY_STRI 比较策略未证**：查询按哈希相等即命中（同构家族 AnimLookups
//!      `FUN_6f3329f0` 同形）；是否再比名字串无向量（T4 异名全异哈希，不可区分）。
//!    - **四 dword 域语义未定谳**（E-0293 未决3：interval 对/ARGB 对字段名）——
//!      [`SplatKeysRegistry::write_loaded`] 以显式入参承载，装载侧真实取值归
//!      内容文件解析（未领）。
//!    - **FPT 使能门 `FUN_6f76e7d0` 真体条件未证**（执行台桩控门开/门关两形）——
//!      [`splat_audio_label`] 以显式布尔承载；门检位置未证（本实现前置，结果同为
//!      零送达）；就绪门/NULL 门双败序未证（本实现先就绪门）。
//!    - 事件名→贴花名的裁剪归分派器 `FUN_6f765130`（执行台以已裁名直调臂，
//!      `e0279c_bench_events.py` L139）；本模块入口收已裁名。

use crate::slk::parse_slk;

use super::animlookups::{parser_gate_open, AnimLookups};
use super::SoundInfoError;

// ===== 宿主/节点布局（增补⑯②＋E-0293①） =====

/// 注册表宿主 `0x6fbee0d4`（`TSHashTable<CSplatKeys,HASHKEY_STRI>`，RTTI 定谳）。
pub const REGISTRY_HOST: u32 = 0x6fbe_e0d4;
/// 宿主虚表（构造写 `[host+0]`）。
pub const HOST_VTABLE: u32 = 0x6fa5_a8e0;
/// 节点（`CSplatKeys`）虚表（RTTI `.?AUCSplatKeys@@`）。
pub const NODE_VTABLE: u32 = 0x6fa5_a8d0;
/// 节点哈希域偏移（`+8`；执行台核＝`fnv(名)`）。
pub const NODE_HASH_OFFSET: u32 = 0x8;
/// 节点 intern 名偏移（`+0x1c`；Storm `#507`）。
pub const NODE_NAME_OFFSET: u32 = 0x1c;
/// 节点四 dword 域偏移（`+0x20..+0x2c`；内容文件解析，E-0293①）。
pub const NODE_FIELDS_OFFSET: u32 = 0x20;
/// 节点 ext1（Water 侧）偏移（`+0x30`）。
pub const NODE_EXT1_OFFSET: u32 = 0x30;
/// 节点 ext2（Sound 侧）偏移（`+0x35`；臂音频门读此域）。
pub const NODE_EXT2_OFFSET: u32 = 0x35;
/// 节点记录 dword 偏移（`+0x3c`；0＝未就绪，臂返 0）。
pub const NODE_RECORD_OFFSET: u32 = 0x3c;
/// ext 宽度（`Ordinal_501(+0x30,ext1,5)`／`strncpy cap 5`）。
pub const EXT_CAP: usize = 5;

/// 装载记录 Water 列槽（`+0x74`；写方消费站 `0x6F763214`）。
pub const RECORD_WATER_SLOT: u32 = 0x74;
/// 装载记录 Sound 列槽（`+0x78`；写方消费站 `0x6F7631FE`）。**列映射勘正**
/// （增补⑯②）：SplatData 型 Sound→`+0x78`、Water→`+0x74` 各单槽——勘正增补⑪
/// 「Sound→0x74/0x78 双槽」读法（列映射体 edx→call→store 错位一格的解析伪影；
/// 与语料 hdr col29=Water/col30=Sound 互证）。
pub const RECORD_SOUND_SLOT: u32 = 0x78;

/// 缺省节点 ext1 串（Water 侧缺省，`0x6fa5a900`）。
pub const DEFAULT_WATER_EXT: &str = "SUCK";
/// 缺省节点 ext2 串（Sound 侧缺省，`0x6fa5a8f8`；恰为语料 Sound 众数）。
pub const DEFAULT_SOUND_EXT: &str = "NULL";

// ===== 机制体地址（增补⑯②） =====

/// 查询体 `FUN_6f76a410`（两调用站全在 SPL/FPT 臂）。
pub const FN_QUERY: u32 = 0x6f76_a410;
/// GetOrAdd `FUN_6f7682d0`（惰建→保桶→节点工厂→头插）。
pub const FN_GET_OR_ADD: u32 = 0x6f76_82d0;
/// GetOrCreate `FUN_6f769790`（哈希+intern；stpl.h 0xad7/0xad8）。
pub const FN_GET_OR_CREATE: u32 = 0x6f76_9790;
/// 写方 `FUN_6f762ef0`（成功段建节点+四域+双 ext+记录；miss 支缺省节点）。
pub const FN_WRITER: u32 = 0x6f76_2ef0;
/// 宿主惰建 `FUN_6f765610`（0x7cB 分配＋开 `Splats\SplatData`＋列映射）。
pub const FN_LAZY_HOST: u32 = 0x6f76_5610;
/// 惰建桶体 `FUN_6f767470`（4 桶/掩码 3）。
pub const FN_LAZY_BUCKETS: u32 = 0x6f76_7470;
/// 保桶体 `FUN_6f7690b0`（触发面）。
pub const FN_RESERVE: u32 = 0x6f76_90b0;
/// 扩容体 `FUN_6f765b80`（实参 `2n+2`；**体未 dump＝带界沿留**）。
pub const FN_GROW: u32 = 0x6f76_5b80;
/// 节点工厂 `FUN_6f767db0`（`Ordinal_401(0x40+名长)`）。
pub const FN_NODE_FACTORY: u32 = 0x6f76_7db0;
/// 列映射体 `FUN_6f766dc0`（SplatData/SpawnData 型三列族）。
pub const FN_COLUMN_MAPPER: u32 = 0x6f76_6dc0;
/// UberSplatData 列映射体 `FUN_6f766f90`（Sound→+0x58、EndA→+0x54——
/// 勘正增补⑪「0x54/0x58 双槽」；常量承载在 [`crate::world_runtime::fx_env::image_splat`]）。
pub const FN_UBER_COLUMN_MAPPER: u32 = 0x6f76_6f90;
/// 装载拼装体 `FUN_6f75f7f0`（ext1←Water 容器/ext2←Sound 容器，`strncpy cap 5`）。
pub const FN_ASSEMBLER: u32 = 0x6f75_f7f0;
/// 写方消费站包装 `0x6f17c1a0`（读记录槽）。
pub const FN_SLOT_WRAPPER: u32 = 0x6f17_c1a0;
/// `.slk`/`.db` 拼接开库体 `FUN_6f17c020`。
pub const FN_DB_OPEN: u32 = 0x6f17_c020;
/// `Splats\SplatData` 库名串 VA（无扩展名基串）。
pub const SPLATDATA_DBNAME_VA: u32 = 0x6fa5_a8b8;
/// `Splats\UberSplatData` 库名串 VA。
pub const UBERSPLATDATA_DBNAME_VA: u32 = 0x6fa5_2eac;
/// 静态初始化器（构造双通道其一）`0x6f018070`。
pub const FN_STATIC_CTOR: u32 = 0x6f01_8070;
/// CRT 动态初始化器（构造双通道其二）`0x6f94d090`。
pub const FN_CRT_CTOR: u32 = 0x6f94_d090;

// ===== SPL/FPT 臂（增补⑪） =====

/// SPL/FPT 臂 `FUN_6f7646d0`（ECX＝已裁贴花名，执行台直调形）。
pub const FN_ARM: u32 = 0x6f76_46d0;
/// 事件分派器 `FUN_6f765130`（魔数表 SPL/FPT→臂）。
pub const FN_DISPATCHER: u32 = 0x6f76_5130;
/// FPT 使能门 `FUN_6f76e7d0`（真体条件未证——显式输入承载）。
pub const FN_FPT_GATE: u32 = 0x6f76_e7d0;
/// 解析器 `FUN_6f33b210`（臂尾 `0x6f764aa4` 站；ECX=节点+0x35）。
pub const FN_RESOLVER: u32 = 0x6f33_b210;

// ===== 桶参（增补⑯②＋执行台 T2/T4） =====

/// 惰建桶数（掩码 3；T2 `t2:lazy-grow`）。
pub const BUCKET_COUNT_INITIAL: usize = 4;
/// 链深触发阈值（静态记录形态「链深缓存>13」；无执行级验证——见模块头 ④）。
pub const GROW_CHAIN_DEPTH: usize = 13;
/// 掩码上限（`0x1fff`＝8192 桶）。
pub const MASK_CAP: u32 = 0x1fff;
/// 扩容新桶数公式（`2n+2`；重分布序未验证）。
pub const GROW_NEW_BUCKETS: fn(usize) -> usize = |n| n * 2 + 2;

// ===== 真档语料（本窗核：War3x.mpq 覆盖序读取） =====

/// `Splats\SplatData.slk` 覆盖序路径。
pub const SPLAT_DATA_PATH: &str = "Splats\\SplatData.slk";
/// 胜出档（War3x.mpq；本窗直读实测）。
pub const SPLAT_DATA_ARCHIVE: &str = "War3x.mpq";
/// 胜出档 sha256（58314B）。
pub const SPLAT_DATA_SHA256: &str =
    "81129f0561581068742af79868cf19b5c2e8e45eb581b5ba926dbb3c7f02823d";
/// 数据行数（141；Sound 列 {NULL 114, AWBS 13, AWST 13, INIT 1}＝带音 26 条全水面足迹族）。
pub const SPLAT_DATA_ROWS: usize = 141;
/// 表头列序勘正互证：col29=Water、col30=Sound。
pub const SPLAT_DATA_HDR_WATER_COL: usize = 29;
pub const SPLAT_DATA_HDR_SOUND_COL: usize = 30;

/// FNV-1 32 位哈希（执行台 T2/T3/T4 核：节点 `+8`＝`fnv(名)`；基 `0x811c9dc5`、
/// 每字节异或后乘 `0x01000193`）。语料名全 ASCII——非 ASCII 字节形未证不猜。
pub fn fnv1(name: &str) -> u32 {
    let mut h = 0x811c_9dc5u32;
    for &b in name.as_bytes() {
        h = (h ^ u32::from(b)).wrapping_mul(0x0100_0193);
    }
    h
}

/// ext 5 字符承载（`Ordinal_501(..,5)`／装载拼装体 `strncpy cap 5`——超长截断）。
pub fn ext_cap5(value: &str) -> String {
    let bytes = value.as_bytes();
    if bytes.len() <= EXT_CAP {
        return value.to_string();
    }
    String::from_utf8_lossy(&bytes[..EXT_CAP]).into_owned()
}

/// ext2 音频缺席判读（`cmp [esi+0x35],'NULL'`——首 4 字节 dword 比较）。
fn sound_ext_is_null(ext2: &str) -> bool {
    let b = ext2.as_bytes();
    b.len() >= 4 && &b[..4] == &b"NULL"[..]
}

/// 一条注册表节点（`CSplatKeys` 消费面形；域偏移见常量族）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplatKeysNode {
    /// `+0x1c` intern 名（Storm `#507`）。
    pub name: String,
    /// `+8` 哈希（[`fnv1`]）。
    pub hash: u32,
    /// `+0x20..+0x2c` 四 dword（内容文件解析——**字段语义未定谳**，E-0293 未决3；
    /// 本模块以显式入参承载）。
    pub fields: [u32; 4],
    /// `+0x30` ext1（Water 侧，≤5 字节；缺省 "SUCK"）。
    pub ext1: String,
    /// `+0x35` ext2（Sound 侧，≤5 字节；缺省 "NULL"；臂音频门读此域）。
    pub ext2: String,
    /// `+0x3c` 记录 dword（0＝未就绪：臂返 0、不送解析器）。
    pub record: u32,
}

/// 贴花名注册表（`TSHashTable<CSplatKeys>` 行为面：惰建/GetOrAdd 头插/查询/写方两支）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplatKeysRegistry {
    /// 插入序节点。
    nodes: Vec<SplatKeysNode>,
    /// 逐桶链（头＝最近插入；桶数恒配合掩码 `len-1`）。
    chains: Vec<Vec<u32>>,
    /// 掩码 -1＝未惰建（查询早退，T2 `t2:empty-query-0`）。
    lazy: bool,
    /// 保桶触发次数（**扩容重分布不建模**——`FUN_6f765b80` 体未 dump，见模块头 ④）。
    grow_requests: usize,
}

impl Default for SplatKeysRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl SplatKeysRegistry {
    /// 新表＝掩码 -1 惰建态（构造双通道产物消费面：宿主域清空即此形）。
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            chains: Vec::new(),
            lazy: true,
            grow_requests: 0,
        }
    }

    /// 惰建（`FUN_6f767470`：4 桶/掩码 3；T2 `t2:lazy-grow`）。
    fn ensure_buckets(&mut self) {
        if self.lazy {
            self.chains = vec![Vec::new(); BUCKET_COUNT_INITIAL];
            self.lazy = false;
        }
    }

    /// 掩码（`len-1`；惰建态无掩码）。
    pub fn mask(&self) -> Option<u32> {
        if self.lazy {
            None
        } else {
            Some((self.chains.len() - 1) as u32)
        }
    }

    /// 桶数。
    pub fn bucket_count(&self) -> usize {
        self.chains.len()
    }

    /// 扩容请求计数（触发条件见 [`GROW_CHAIN_DEPTH`]／[`MASK_CAP`]；重分布不建模）。
    pub fn grow_requests(&self) -> usize {
        self.grow_requests
    }

    /// 节点数。
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// 最深桶链（保桶触发观测面）。
    pub fn max_chain_depth(&self) -> usize {
        self.chains.iter().map(Vec::len).max().unwrap_or(0)
    }

    /// 桶链走查（`(hash, name)` 链序；T4「桶链走查总数=节点数」观测面）。
    pub fn chain_walk(&self) -> Vec<(u32, &str)> {
        let mut out = Vec::new();
        for chain in &self.chains {
            for &i in chain {
                let n = &self.nodes[i as usize];
                out.push((n.hash, n.name.as_str()));
            }
        }
        out
    }

    /// 保桶检查（`FUN_6f7690b0`：链深>13 且掩码<0x1fff → 扩容请求；重分布不建模）。
    fn reserve_check(&mut self) {
        if self.max_chain_depth() > GROW_CHAIN_DEPTH && self.mask().unwrap_or(0) < MASK_CAP {
            self.grow_requests += 1;
        }
    }

    /// 查询（`FUN_6f76a410`：惰建早退 `None`→`哈希 & 掩码`→链扫首个哈希相等节点）。
    pub fn query(&self, name: &str) -> Option<&SplatKeysNode> {
        if self.lazy {
            return None;
        }
        let hash = fnv1(name);
        let chain = &self.chains[(hash as usize) & (self.chains.len() - 1)];
        chain
            .iter()
            .copied()
            .find(|&i| self.nodes[i as usize].hash == hash)
            .map(|i| &self.nodes[i as usize])
    }

    /// GetOrCreate（`FUN_6f769790` 哈希+intern＋`FUN_6f7682d0` GetOrAdd：
    /// 惰建→保桶检查→节点工厂→头插桶链）。
    fn get_or_create(&mut self, name: &str) -> usize {
        let hash = fnv1(name);
        if !self.lazy {
            let chain = &self.chains[(hash as usize) & (self.chains.len() - 1)];
            if let Some(i) = chain
                .iter()
                .copied()
                .find(|&i| self.nodes[i as usize].hash == hash)
            {
                return i as usize;
            }
        }
        self.ensure_buckets();
        self.reserve_check();
        let idx = self.nodes.len() as u32;
        self.nodes.push(SplatKeysNode {
            name: name.to_string(),
            hash,
            fields: [0; 4],
            ext1: String::new(),
            ext2: String::new(),
            record: 0,
        });
        let bucket = (hash as usize) & (self.chains.len() - 1);
        self.chains[bucket].insert(0, idx);
        idx as usize
    }

    /// 节点访问（插入下标）。
    pub fn node(&self, idx: usize) -> Option<&SplatKeysNode> {
        self.nodes.get(idx)
    }

    /// 节点可变访问（插入下标；写方参数面）。
    pub fn node_mut(&mut self, idx: usize) -> Option<&mut SplatKeysNode> {
        self.nodes.get_mut(idx)
    }

    /// 写方成功段参数面（`FUN_6f762ef0`：GetOrCreate 建节点＋四 dword＋双 ext＋记录；
    /// 四 dword 的装载侧真实取值＝内容文件解析（E-0293 未决3 未领），显式入参承载）。
    pub fn write_loaded(
        &mut self,
        name: &str,
        fields: [u32; 4],
        record: u32,
        water_ext: &str,
        sound_ext: &str,
    ) -> usize {
        let idx = self.get_or_create(name);
        if let Some(node) = self.nodes.get_mut(idx) {
            node.fields = fields;
            node.record = record;
            node.ext1 = ext_cap5(water_ext);
            node.ext2 = ext_cap5(sound_ext);
        }
        idx
    }

    /// 写方缺省支（`FUN_6f762ef0` miss：四域 0＋记录 0＋ext1="SUCK"/ext2="NULL"
    /// 注册在查询名下；T3 `t3:default-node`）。
    pub fn write_default(&mut self, name: &str) -> usize {
        let idx = self.get_or_create(name);
        if let Some(node) = self.nodes.get_mut(idx) {
            node.fields = [0; 4];
            node.record = 0;
            node.ext1 = DEFAULT_WATER_EXT.to_string();
            node.ext2 = DEFAULT_SOUND_EXT.to_string();
        }
        idx
    }
}

/// 一条 `Splats\SplatData.slk` 行的消费面（Name 键＋Water/Sound 列 cap5 承载）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplatDataRow {
    /// Name 列（注册表键；列映射体对 Name 列无槽写＝注册表键）。
    pub name: String,
    /// Water 列（→装载记录 `+0x74`→节点 ext1；cap5）。
    pub water_ext: String,
    /// Sound 列（→装载记录 `+0x78`→节点 ext2；cap5；"NULL"＝无音效变体）。
    pub sound_ext: String,
}

/// `Splats\SplatData.slk` 表（列名寻址；行序保留）。
#[derive(Debug, Clone, Default)]
pub struct SplatDataTable {
    rows: Vec<SplatDataRow>,
}

fn cell(doc: &crate::slk::SlkDoc<'_>, col: Option<usize>, row: usize) -> String {
    col.and_then(|c| doc.cell(c, row))
        .map(|c| String::from_utf8_lossy(c.value).into_owned())
        .unwrap_or_default()
}

impl SplatDataTable {
    /// 从档字节装载（列名寻址：Name 必备，Water/Sound 缺列＝空串；Name 空行跳过）。
    pub fn from_slk_bytes(bytes: &[u8]) -> Result<Self, SoundInfoError> {
        let doc = parse_slk(bytes).map_err(|e| SoundInfoError::Slk(e.to_string()))?;
        let (max_row, max_col) = doc.extent();
        let col_of = |name: &str| -> Option<usize> {
            (0..max_col).find(|&c| {
                doc.cell(c, 0)
                    .map(|v| String::from_utf8_lossy(v.value).eq_ignore_ascii_case(name))
                    .unwrap_or(false)
            })
        };
        let name_col = col_of("Name");
        let water_col = col_of("Water");
        let sound_col = col_of("Sound");
        if name_col.is_none() {
            return Err(SoundInfoError::MissingColumns("Name".to_string()));
        }
        let mut rows = Vec::new();
        for r in 1..=max_row {
            let name = cell(&doc, name_col, r);
            if name.is_empty() {
                continue;
            }
            rows.push(SplatDataRow {
                water_ext: ext_cap5(&cell(&doc, water_col, r)),
                sound_ext: ext_cap5(&cell(&doc, sound_col, r)),
                name,
            });
        }
        Ok(Self { rows })
    }

    /// 行数。
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// 空表。
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// 行清单（装载序）。
    pub fn rows(&self) -> &[SplatDataRow] {
        &self.rows
    }

    /// 按名取行。
    pub fn row(&self, name: &str) -> Option<&SplatDataRow> {
        self.rows.iter().find(|r| r.name == name)
    }
}

/// SPL/FPT 事件族（分派器 `FUN_6f765130` 魔数臂；FPT 臂另有使能门）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplatEventKind {
    /// `SPL` 臂。
    Spl,
    /// `FPT` 臂（`FUN_6f76e7d0` 使能门受检）。
    Fpt,
}

/// 一次臂音频切片的产物（门序即枚举序；命中标签交既有 `AudioDirector` 播放入口）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SplatAudioOutcome<'a> {
    /// 命中：AnimLookups 标签（如 AWBS→"BigWaterStep"）。
    Label(&'a str),
    /// FPT 使能门关（`FUN_6f76e7d0`；执行台「门关→零送达」）。
    FptGateClosed,
    /// 注册表查询 miss（惰建早退/异名；`FUN_6f76a410` 返 0）。
    NoNode,
    /// 节点未就绪（`+0x3c==0`→臂返 0；缺省支节点即此形）。
    NodeNotReady,
    /// 音频扩展缺席（ext2 首 4 字节=="NULL"→零调用解析器）。
    SoundExtNull,
    /// 解析器首字类别门拒（`'A'` 需位字 bit7 等；执行台「位字 0x7f→AWBS 拒」）。
    ParserGateRejected,
    /// AnimLookups 表外码（调而未送达；执行台 INIT 形）。
    UnknownCode,
}

/// SPL/FPT 臂音频切片（`FUN_6f7646d0` 尾消费面：查询→就绪门→"NULL" 门→首字门→查表）。
///
/// 入参：注册表、AnimLookups 表、事件族、**已裁贴花名**（分派器产物）、显式类别位字
/// （`DAT_6fb694a4`）、FPT 使能门态。**三门分立**：解析器首字门复用
/// [`parser_gate_open`]；b890 通道门与播放总门归 `animlookups::channel_gate`／
/// `AudioDirector`（不合并）。装载期**不调用**（禁止遍播贴花音）。
pub fn splat_audio_label<'a>(
    registry: &'a SplatKeysRegistry,
    table: &'a AnimLookups,
    kind: SplatEventKind,
    decal_name: &str,
    word: u32,
    fpt_gate_open: bool,
) -> SplatAudioOutcome<'a> {
    if kind == SplatEventKind::Fpt && !fpt_gate_open {
        return SplatAudioOutcome::FptGateClosed;
    }
    let Some(node) = registry.query(decal_name) else {
        return SplatAudioOutcome::NoNode;
    };
    if node.record == 0 {
        return SplatAudioOutcome::NodeNotReady;
    }
    if sound_ext_is_null(&node.ext2) {
        return SplatAudioOutcome::SoundExtNull;
    }
    let code = node.ext2.as_bytes();
    let first = code.first().copied().unwrap_or(b'\0');
    if !parser_gate_open(first, word) {
        return SplatAudioOutcome::ParserGateRejected;
    }
    let code = &node.ext2;
    match table.lookup(code) {
        Some(label) => SplatAudioOutcome::Label(label),
        None => SplatAudioOutcome::UnknownCode,
    }
}
