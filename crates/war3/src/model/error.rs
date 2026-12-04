//! MDLX 容器和分节解析错误。

use std::fmt;

/// 解析错误（装载头/分节错误面语义等价承载；原版串含讹拼在库不复制）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MdlxError {
    /// 「File is not a binary model file.」——魔数门。
    NotBinaryModel,
    /// 节长越界（「Section length was greater than bytes remaining…」）。
    SectionLengthOverrun {
        tag: u32,
        offset: usize,
        length: u32,
    },
    /// 尾越界（「MDLFile overran total file size.」）。
    FileOverrun {
        end: usize,
        total: usize,
    },
    /// 截断（头/标记+长度不足 8B）。
    Truncated {
        offset: usize,
    },
    InvalidVersLength {
        length: u32,
    },
    InvalidModlLength {
        length: u32,
    },
    NonIntegralSequences {
        length: u32,
    },
    NonIntegralGlobalSequences {
        length: u32,
    },
    NonIntegralTextures {
        length: u32,
    },
    /// 键轨读体返 0（「Could not read scale/trans/rot keys in gen object.」
    /// 族：节余量<8/count==0/步长×count 越节余量）。
    GenObjectKeyRead {
        subtag: u32,
        offset: usize,
    },
    /// gen 子块消费越节点总长（「Genobject keys」）。
    GenObjectKeysOverrun {
        tag: u32,
        offset: usize,
    },
    /// 节累计越节长（「…section overran read buffer.」族；BONE 尾计入）。
    GenObjectSectionOverrun {
        tag: u32,
        offset: usize,
    },
    /// 相机键轨读体返 0（「Error reading translation/target translation/
    /// roll/visibility keys in camera section.」族）。
    CameraKeyRead {
        subtag: u32,
        offset: usize,
    },
    /// 相机子块消费越记录长（「Camera」）。
    CameraOverrun {
        offset: usize,
    },
    /// 光源键轨读体返 0（「Error reading light color/intensity/attenstart/
    /// attenend keys.」族）。
    LightKeyRead {
        subtag: u32,
        offset: usize,
    },
    /// 粒子发射器 2 键轨读体返 0（「Error reading … portion of
    /// ParticleEmitter2.」族）。
    Emitter2KeyRead {
        subtag: u32,
        offset: usize,
    },
    /// SNDS 整除门（「Invalid SNDX section detected in model --
    /// nonintegral number of sounds.」原版 SNDX 讹拼在库）。
    NonIntegralSounds {
        length: u32,
    },
}

impl fmt::Display for MdlxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MdlxError::NotBinaryModel => write!(f, "File is not a binary model file."),
            MdlxError::SectionLengthOverrun { tag, offset, length } => write!(
                f,
                "Section length was greater than bytes remaining in file. tag=0x{tag:08x} offset={offset} length={length}"
            ),
            MdlxError::FileOverrun { end, total } => {
                write!(f, "MDLFile overran total file size. end={end} total={total}")
            }
            MdlxError::Truncated { offset } => write!(f, "truncated at offset {offset}"),
            MdlxError::InvalidVersLength { length } => {
                write!(f, "Invalid VERX section detected in model. length={length}")
            }
            MdlxError::InvalidModlLength { length } => {
                write!(f, "Invalid MODX section detected in model. length={length}")
            }
            MdlxError::NonIntegralSequences { length } => write!(
                f,
                "Invalid SEQX section detected in model -- nonintegral number of sequences. length={length}"
            ),
            MdlxError::NonIntegralGlobalSequences { length } => write!(
                f,
                "Invalid GLBX section detected in model -- nonintegral number of global sequences. length={length}"
            ),
            MdlxError::NonIntegralTextures { length } => write!(
                f,
                "Invalid TXTX section detected in model -- nonintegral number of textures. length={length}"
            ),
            MdlxError::GenObjectKeyRead { subtag, offset } => write!(
                f,
                "Could not read gen object keys. subtag=0x{subtag:08x} offset={offset}"
            ),
            MdlxError::GenObjectKeysOverrun { tag, offset } => write!(
                f,
                "Genobject keys (node length overrun). tag=0x{tag:08x} offset={offset}"
            ),
            MdlxError::GenObjectSectionOverrun { tag, offset } => write!(
                f,
                "gen object section overran read buffer. tag=0x{tag:08x} offset={offset}"
            ),
            MdlxError::CameraKeyRead { subtag, offset } => write!(
                f,
                "Error reading keys in camera section. subtag=0x{subtag:08x} offset={offset}"
            ),
            MdlxError::CameraOverrun { offset } => {
                write!(f, "Camera (record length overrun). offset={offset}")
            }
            MdlxError::LightKeyRead { subtag, offset } => write!(
                f,
                "Error reading light keys. subtag=0x{subtag:08x} offset={offset}"
            ),
            MdlxError::Emitter2KeyRead { subtag, offset } => write!(
                f,
                "Error reading ParticleEmitter2 portion. subtag=0x{subtag:08x} offset={offset}"
            ),
            MdlxError::NonIntegralSounds { length } => write!(
                f,
                "Invalid SNDX section detected in model -- nonintegral number of sounds. length={length}"
            ),
        }
    }
}

impl std::error::Error for MdlxError {}
