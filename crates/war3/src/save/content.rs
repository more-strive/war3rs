//! 存档内容层（P2 存档恢复刀面，2026-11-16；纯消费——容器层=既有产品件，
//! 原语/字段锚=E-0210/E-0211/E-0231/E-0160，详见 `.zcode/plans/
//! plan-save-restore-20261116.md`）。
//!
//! 分层边界（**不把内部 Rust 快照当作原版存档格式**）：
//! - 容器层（[`super`]：块流 8B `NetGameStore::ChunkHeader` + zlib 流 + 64 位
//!   字节偏移，E-0067/76/80/81/82/92/119）零重写，[`write_savegame`]/
//!   [`read_savegame`] 只做串接；
//! - 原语层：写读十原语的 LE/IEEE 语义转录（体级 VA 见 [`prim_va`]，
//!   E-0210）；
//! - 面层：[`SavegameContent`] 五面 **wire 模型**——字段本身=引擎偏移
//!   evidenced（触发器六字段序=E-0211 槽 18 体级；Timer 节点/族偏移=E-0231
//!   事实J；会话记录九域=E-0231 事实F/E-0213 面③），**分段帧与各面字段集合
//!   编排=模型层**（原版内容域帧未开档——E-0119 未决⑤，不发明魔数不冒充
//!   .w3z 等价物）；未证语义一律 raw 承载（见 [`SAVEGAME_PENDING`]）。
//!
//! 引擎态⇄wire 面的映射（捕获/恢复）在 [`crate::world_state`]——本文件不
//! import 引擎模型，保持 wire 纯度。

use super::{
    crc32, ChunkHeader, ChunkStream, ReadSession, SaveArchiveRead, SaveReadError, WriteSession,
};

// ── 子模块注记：存档内容层按职责分文件承载（2026-12-11 第三轮拆分班）——
// faces（写读字节流原语/五面 wire 模型/blight 与触发器存档面）、codec（内容编解码/adler32/zlib 存储流）、
// archive（存档档级读写与分块/会话档读取）、profile（存档路径族写方）；
// `prim_va` 单源内联 mod 与错误类型留根；对外路径经 glob 再导出零变更 ──
mod archive;
mod codec;
mod faces;
mod profile;

pub use archive::*;
pub use codec::*;
pub use faces::*;
pub use profile::*;

// ---------------------------------------------------------------------------
// 写读原语 VA 锚（E-0210 事实①〔读原语定案〕+ 新事实⑤〔写原语面补全〕；
// E-0229 事实G-1/E-0178 复核同体族）
// ---------------------------------------------------------------------------

/// 内容层写读原语函数地址带（每件锚定 E-0210 在档 VA）。
pub mod prim_va {
    /// 写 byte（`FUN_6f04dfa0`）。
    pub const FN_WRITE_BYTE: u32 = 0x6f04_dfa0;
    /// 写 word（`FUN_6f04e050`）。
    pub const FN_WRITE_WORD: u32 = 0x6f04_e050;
    /// 写 dword（`FUN_6f04e1d0`——触发器槽 18 六字段同体，E-0211）。
    pub const FN_WRITE_DWORD: u32 = 0x6f04_e1d0;
    /// 写 dword 变体（`FUN_6f04e0b0`）。
    pub const FN_WRITE_DWORD_ALT: u32 = 0x6f04_e0b0;
    /// 写 float（`FUN_6f0527d0`，IEEE）。
    pub const FN_WRITE_FLOAT: u32 = 0x6f05_27d0;
    /// 写 C 串含 NUL（`FUN_6f04ea50`）。
    pub const FN_WRITE_CSTRING: u32 = 0x6f04_ea50;
    /// 读 byte（`FUN_6f04d3b0`）。
    pub const FN_READ_BYTE: u32 = 0x6f04_d3b0;
    /// 读 word（`FUN_6f04d420`）。
    pub const FN_READ_WORD: u32 = 0x6f04_d420;
    /// 读 dword（`FUN_6f04d4f0`：`stream_ensure(4)`→copy→pos+4）。
    pub const FN_READ_DWORD: u32 = 0x6f04_d4f0;
    /// 读 u32 出参形（`FUN_6f04d490`，48B/20 条 `ret 4`；E-0210/E-0319 EV4·EV5）。
    pub const FN_READ_U32_OUT: u32 = 0x6f04_d490;
    /// 读限长 C 串（`FUN_6f04dcb0`，如 `0x100`/`0x800`；E-0319 EV4·EV5）。
    pub const FN_READ_CSTRING_BOUNDED: u32 = 0x6f04_dcb0;
    /// 写 u32 值形（`FUN_6f04e110`；`FUN_6f1fd040` 写 `CampaignDataReg+0x44`；E-0319 EV5）。
    pub const FN_WRITE_U32_VAL: u32 = 0x6f04_e110;
    /// 按偏移回填 u32（`FUN_6f04edf0`；`FUN_6f1fd040` 回填计数；E-0319 EV5）。
    pub const FN_PATCH_U32_AT: u32 = 0x6f04_edf0;
    /// store 存档版本号 getter（`FUN_6f2f20e0`，7B/2 条：`mov eax,[ecx+0x238]; ret`；E-0319 EV5）。
    pub const FN_STORE_GET_VERSION: u32 = 0x6f2f_20e0;
    /// 读 float（`FUN_6f0527b0`，32B/18 条经 `FUN_6f04d490` 读 4B 位型写入 `*edx`）。
    pub const FN_READ_FLOAT: u32 = 0x6f05_27b0;
}

/// 内容层错误（读侧；截断面=stream_ensure 语义结构化）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentError {
    /// 流不足（`stream_ensure(n)` 拒绝；E-0210 读 dword 体语义）。
    Truncated {
        /// 需要字节数。
        need: usize,
        /// 缺口处内容偏移。
        at: usize,
    },
    /// cstring 至流尾未见 NUL。
    UnterminatedString {
        /// 起始内容偏移。
        at: usize,
    },
    /// 解码完成后仍有残余字节（严格 EOF——模型帧闭合门）。
    Trailing {
        /// 残余字节数。
        count: usize,
    },
    /// Timer 回调形状 wire 值域外（0/1/2 之外）。
    TimerCallbackKind {
        /// wire 原值。
        got: u32,
    },
    /// 族计数 ≠4（E-0231 事实J 四族）。
    FamilyCount {
        /// wire 原值。
        got: u32,
    },
}

/// 存档读总错（容器层+内容层）。
#[derive(Debug, Clone, PartialEq)]
pub enum SavegameError {
    /// 容器层（块流/zlib）。
    Container(SaveReadError),
    /// 内容层。
    Content(ContentError),
}

impl From<SaveReadError> for SavegameError {
    fn from(e: SaveReadError) -> Self {
        Self::Container(e)
    }
}

impl From<ContentError> for SavegameError {
    fn from(e: ContentError) -> Self {
        Self::Content(e)
    }
}

// ---------------------------------------------------------------------------
// WireWriter / WireReader（E-0210 原语语义：LE/IEEE/cstring-NUL）
