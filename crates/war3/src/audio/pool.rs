// ---------------------------------------------------------------------------
// § 音频资源池（E-0237 × E-0029/E-0129 消费刀）：MPQ 解码产物（多法链
// Huffman/ADPCM，`mpq::CHAIN_ORDER`）→ 池装载驻留 → 查找/播放契约。
//
// **模型边界（逐处锚定）**：
// - 池 = 原版引擎侧「Storm 文件读」阶段的消费侧镜像——原版 Miles 经
//   `_AIL_set_file_callbacks` 挂 Storm 四钩子读档（E-0129 事实⑧），装载失败
//   = 引擎侧 open 失败 → 无播放；本池对装载失败同型（不播 + 显式错误）。
// - 同名单次装载驻留 = E-0129 事实⑨ SND 哈希查重表（`DAT_6fbe61e0`）+ 事实⑤
//   HSOUND 池的消费侧镜像；驻留含字节（HSOUND 池持样本数据同型）。
// - 内容摘要 FNV-1a 64 位 = **自产验证摘要**（与 E-0237 测试锚同算法），
//   非原版算法声明——headless「资源哈希」断言面。
// - WAV 头字段（声道/采样率/位深/data 长）全部机械取自 RIFF 头字节，
//   **非听感推断**；循环点、音量、播放顺序不在池面（无证据不猜——
//   循环帧 flags|0x408 面 E-0129 事实⑥既有承载）。
// - 真机声音验证（设备输出/混音实参）归 TR-HARNESS 单独登记；headless
//   只验证事件序与资源哈希。
// ---------------------------------------------------------------------------

use std::collections::BTreeMap;

use crate::assetflow::{AssetFlow, SoundReadError};

use super::{select_variant_core, VariantMode};

/// 音频内容源（资源池读取面）。产品实现 = [`AssetFlow::read_sound`]
/// （逐源 find 先行的缺失/解码失败二分）；测试实现 = 内存映射源。
pub trait SoundSource {
    /// 名 → 解码后文件字节（E-0237 多法链经 `mpq::Archive::read_file` 出）。
    fn read_sound(&mut self, name: &str) -> Result<Vec<u8>, SoundReadError>;
}

impl SoundSource for AssetFlow {
    fn read_sound(&mut self, name: &str) -> Result<Vec<u8>, SoundReadError> {
        AssetFlow::read_sound(self, name)
    }
}

impl<F> SoundSource for F
where
    F: FnMut(&str) -> Result<Vec<u8>, SoundReadError>,
{
    fn read_sound(&mut self, name: &str) -> Result<Vec<u8>, SoundReadError> {
        self(name)
    }
}

/// RIFF/WAVE 头解析产物（字段全取自文件头字节——非听感推断）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WavFormat {
    /// 格式 tag（1=PCM；其余原样登记不猜——语料全量 PCM，E-0237 事实⑤ A1/A2 面）。
    pub format_tag: u16,
    /// 声道数（fmt 块 +2）。
    pub channels: u16,
    /// 采样率 Hz（fmt 块 +4）。
    pub sample_rate_hz: u32,
    /// 位深（fmt 块 +14）。
    pub bits_per_sample: u16,
    /// data 载荷文件内偏移。
    pub data_offset: usize,
    /// data 载荷长。
    pub data_len: usize,
}

/// RIFF/WAVE 头解析（机械规则，不猜原始解析器行为）：
/// - 块体以**文件实长**为界（真档存在 RIFF 头声明与块声明不一致的容器——
///   如 `PeasantDeath.wav`：data 声明超出 RIFF 头容器值 + 尾随非块区 76 B；
///   按块声明取载荷、以实长判截断）；
/// - fmt 与 data 双得即停（data 后尾随区不解析——载荷域已闭合）；
/// - 非 RIFF/WAVE、块截断、缺 fmt/缺 data 显式错误串。调用方仅对 RIFF 起头
///   字节调用——非 RIFF 归 [`SoundKind::Opaque`]。
pub fn parse_wav(data: &[u8]) -> Result<WavFormat, String> {
    if data.len() < 12 || &data[0..4] != b"RIFF" {
        return Err("非 RIFF 容器".to_string());
    }
    if &data[8..12] != b"WAVE" {
        return Err("RIFF 非 WAVE 形".to_string());
    }
    let mut fmt: Option<WavFormat> = None;
    let mut data_chunk: Option<(usize, usize)> = None;
    let mut pos = 12usize;
    while pos + 8 <= data.len() {
        let id = &data[pos..pos + 4];
        let size = u32::from_le_bytes([data[pos + 4], data[pos + 5], data[pos + 6], data[pos + 7]])
            as usize;
        let body = pos + 8;
        if body + size > data.len() {
            return Err(format!(
                "块 '{:?}' 截断（声明 {size} 超出文件）",
                &data[pos..pos + 4]
            ));
        }
        if id == b"fmt " {
            if size < 16 {
                return Err("fmt 块不足 16 字节".to_string());
            }
            fmt = Some(WavFormat {
                format_tag: u16::from_le_bytes([data[body], data[body + 1]]),
                channels: u16::from_le_bytes([data[body + 2], data[body + 3]]),
                sample_rate_hz: u32::from_le_bytes([
                    data[body + 4],
                    data[body + 5],
                    data[body + 6],
                    data[body + 7],
                ]),
                bits_per_sample: u16::from_le_bytes([data[body + 14], data[body + 15]]),
                data_offset: 0,
                data_len: 0,
            });
        } else if id == b"data" {
            data_chunk = Some((body, size));
        }
        if fmt.is_some() && data_chunk.is_some() {
            break; // 载荷域闭合：尾随区不解析
        }
        pos = body + size + (size & 1); // 块字对齐（奇长补 1）
    }
    let mut wav = fmt.ok_or_else(|| "缺 fmt 块".to_string())?;
    let (off, len) = data_chunk.ok_or_else(|| "缺 data 块".to_string())?;
    wav.data_offset = off;
    wav.data_len = len;
    Ok(wav)
}

/// 池装载产物形态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundKind {
    /// RIFF/WAVE：头字段机械解析（[`parse_wav`]）。
    Wav(WavFormat),
    /// 非 RIFF 载荷（mp3 等）：**不解析**（Miles ASI 解码域 `_AIL_decompress_ASI`
    /// ——E-0129 事实⑧），字节+摘要承载；前 4 字节登记识别面（如 `ID3\x03`）。
    Opaque { lead4: [u8; 4] },
}

/// 自产内容摘要（FNV-1a 64 位；E-0237 测试锚同算法）——headless「资源哈希」
/// 断言面，**非原版算法**（原版查重哈希 = E-0129 事实⑨ 0xc 步进桶表语义，
/// 算法未逐体，池以名做查重键）。
pub fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// 池驻留资源（E-0129 事实⑤ HSOUND 池驻留模型的消费侧镜像：装载一次、
/// 字节驻留；同名单次读取 = 事实⑨ SND 哈希查重面）。
#[derive(Debug, Clone, PartialEq)]
pub struct PooledSound {
    /// 装载名（变体选择/解析产物）。
    pub name: String,
    /// 内容摘要（[`fnv1a_64`]）。
    pub fnv1a_64: u64,
    /// 文件总长（字节）。
    pub byte_len: usize,
    /// 形态（WAV 头字段或非 RIFF 识别面）。
    pub kind: SoundKind,
    /// 解码后文件字节（E-0237 多法链产物；真设备后端消费面）。
    pub bytes: Vec<u8>,
}

/// 音频资源池错误面（三态显式，不静默）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AudioPoolError {
    /// 名不在任何内容源（逐源 find 未命中；含注册表 miss 统一归本面的
    /// 池消费视角口径——查找链两段 miss 与档内 miss 同为「资源缺失」）。
    Missing(String),
    /// 在档但 MPQ 抽取/多法链解码失败（E-0237 错误面透传；含归档缺陷扇区
    /// `GhoulWarcry1.wav` 末扇区形——**E-0237 未决④ 本刀定谳：消费面不容忍
    /// 缺陷扇区，显式报错不做拼接猜测**）。
    Decode { name: String, detail: String },
    /// RIFF 起头但容器畸形（缺 fmt/缺 data/块截断——[`parse_wav`] 错误串）。
    Format { name: String, detail: String },
}

impl std::fmt::Display for AudioPoolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing(n) => write!(f, "音频资源缺失: {n}"),
            Self::Decode { name, detail } => write!(f, "音频资源解码失败: {name}: {detail}"),
            Self::Format { name, detail } => write!(f, "音频资源格式错误: {name}: {detail}"),
        }
    }
}

impl std::error::Error for AudioPoolError {}

/// 音频资源池：名 → 单次装载驻留（查重面）+ 三错误面显式。
#[derive(Debug, Default, Clone)]
pub struct AudioPool {
    entries: BTreeMap<String, PooledSound>,
    /// 装载计数（命中不增——查重面断言：同名单次读取）。
    pub loads: usize,
    /// 变体尾序号记忆（E-0280：声音对象 `+0x70` 域镜像——标签 → 上次播放
    /// 索引，-1 = 无/越界即败复位；零变体不写）。池=声音对象表的消费侧
    /// 镜像（事实⑨/⑤），记忆随池驻留。
    pub variant_last: BTreeMap<String, i32>,
}

impl AudioPool {
    pub fn new() -> Self {
        Self::default()
    }

    /// E-0280 池面变体选择：[`select_variant_core`] + 尾序号记忆写回
    /// （含显式越界即败的 -1 复位；零变体零即退不写记忆）。返回
    /// `(Some(选中索引), 新 last)`；调用方以变体表项组装装载名。
    pub fn pick_variant(
        &mut self,
        label: &str,
        count: usize,
        mode: VariantMode,
        mut rand: impl FnMut() -> u32,
    ) -> (Option<usize>, i32) {
        let (idx, last) = select_variant_core(
            count,
            *self.variant_last.get(label).unwrap_or(&-1),
            mode,
            &mut rand,
        );
        if count != 0 {
            self.variant_last.insert(label.to_string(), last);
        }
        (idx, last)
    }

    /// 装载（命中即复用——同名单次读取，E-0129 事实⑨ 查重面镜像）。
    /// 读取失败/容器畸形 → 显式错误**不入池**（下次装载重试读取）。
    pub fn load<S: SoundSource + ?Sized>(
        &mut self,
        source: &mut S,
        name: &str,
    ) -> Result<&PooledSound, AudioPoolError> {
        if self.entries.contains_key(name) {
            return Ok(self.entries.get(name).expect("contains_key 已核"));
        }
        let bytes = source.read_sound(name).map_err(|e| match e {
            SoundReadError::Missing(n) => AudioPoolError::Missing(n),
            SoundReadError::Decode { name, detail } => AudioPoolError::Decode { name, detail },
        })?;
        let kind = if bytes.starts_with(b"RIFF") {
            SoundKind::Wav(parse_wav(&bytes).map_err(|detail| AudioPoolError::Format {
                name: name.to_string(),
                detail,
            })?)
        } else {
            let mut lead4 = [0u8; 4];
            let n = bytes.len().min(4);
            lead4[..n].copy_from_slice(&bytes[..n]);
            SoundKind::Opaque { lead4 }
        };
        let pooled = PooledSound {
            name: name.to_string(),
            fnv1a_64: fnv1a_64(&bytes),
            byte_len: bytes.len(),
            kind,
            bytes,
        };
        self.loads += 1;
        self.entries.insert(name.to_string(), pooled);
        Ok(self.entries.get(name).expect("刚插入"))
    }

    /// 已装载资源查询（只读）。
    pub fn get(&self, name: &str) -> Option<&PooledSound> {
        self.entries.get(name)
    }
}
