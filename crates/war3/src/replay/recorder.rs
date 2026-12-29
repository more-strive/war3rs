//! 记录侧编排器（E-0214 事实③ 记录链五步序 × E-0219 外层格式写序）。

use super::*;

// ===== 记录侧编排（刀C；E-0214 事实③ 记录链五步序 × E-0219 外层格式写序） =====

//
// 证据链（全部在库，零新取证）：
// - E-0214 事实③：泵带触发点 FUN_6f3098d0 命令类型字节 *(param_1+0x14)==0x1b
//   （玩家离开族）∧ 记录态 +0x278==1 → FUN_6f2f3000("TempReplay.w3g", 魔数,
//   0x1b, 0x17ab|旗标)——网络侧自动开录；编排=FUN_6f2f1980(0x800,1) ctor →
//   FUN_6f2f3050 开档（游标初值 0x44=头先行）→ FUN_6f2f3000 写 {+0x230 魔数,
//   +0x234 版本, +0x238 构建} → FUN_6f2f2a80 逐块追加 → FUN_6f2f2c40 头落盘
//   （Ordinal_401(0x44)）→ FUN_6f2f3170 分片冲刷（≤0x8000 mode 3）；记录终点
//   FUN_6f311f50(0) → FUN_6f3122c0：TempReplay → "Replay\LastReplay.w3g" 落位
//   + FUN_6f3128d0(0)=SetRecordState(0) + 复位块。
// - E-0219 定谳①/②：外层帧写序三原语 FUN_6f311750（6f04dfa0 子码 byte →
//   6f04e050 N u16 LE → 6f04e350 载荷 N 字节）；载荷内层=泵批次链
//   [发送者键 byte][命令流长 u16 LE][命令流]（FUN_6f3086a0 asm 定谳）。
//
// 产品边界（UNPROVEN 显式在册，不写猜测字节）：
// 1. 块界驱动站点未证（FUN_6f2f2a80 静态调用方=0，E-0214 未决①），但**块宽
//    已由语料定案**（E-0230 增补3：三档原版 TempReplay 全部块 usize=8192 满块；
//    记录期块界=明文满 8192 即封、残量缓冲不落盘；帧可跨界切半——runA2 0x1f
//    帧头/runA3 0x22 记录体切半实证）——产品面=8192 阈值**自动封块**
//    （[`RECORD_BLOCK_WIDTH`]，含帧跨界切半）+ 显式 `seal_block`（提前封，
//    调用方定界）+ 收尾残量自动成尾块（真档尾块部分量形态：LastReplay blk1
//    3360/8192<块宽）。
// 2. deflate 压缩泵（FUN_6f78a4a0）无产品实现——本 Recorder 只产存储态块
//    （usize==csize 读侧合法，FUN_6f2240 usize≥csize 允许），压缩块沿留。
// 3. 块 0（游戏信息块，子码 0x00-0x1d 族）格式未证（E-0219 未决③）——Recorder
//    只写 0x1e/0x1f 命令帧块，不伪造游戏信息块；其余子码帧体 schema 未证
//    （E-0219 UNPROVEN u2）→ 写入门拒绝。
// 4. 逐 tick 记录驱动/真档对拍/运行期观察=K4 他机（E-0214 环境阻塞#3）。
// 5. 分片冲刷（FUN_6f2f3170 ≤0x8000 mode 3）为异步写线程冲刷面——同步模型下
//    落盘已即时，仅保留全序占位（SlicesFlushed 步）。

use std::fs::{self, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// 记录链触发命令（FUN_6f3098d0 命令类型字节 ==0x1b 玩家离开族；∧ 记录态
/// +0x278==1 才开录）。
pub const RECORD_START_COMMAND: u8 = 0x1b;
/// 记录块宽（明文字节；E-0230 增补3 语料定案：三档原版 TempReplay 全部块
/// usize=8192 满块，尾块部分量只在收尾出现——记录期块界=明文满 8192 即封、
/// 残量缓冲不落盘）。块界**驱动站点**静态未锚（E-0214 未决①）——产品面=
/// 固定阈值自动封块，与真档满块形态对合；真档压缩态块 csize<usize，本模型
/// 存储态 csize==usize（deflate 泵沿留，见模块尾边界 2）。
pub const RECORD_BLOCK_WIDTH: usize = 8192;
/// 开录档名（FUN_6f2f3000 参数 1，字面 @0x6fb69450）。
pub const TEMP_REPLAY_FILE: &str = "TempReplay.w3g";
/// 终点落位相对路径（FUN_6f3122c0 落点串族 "Replay\LastReplay.w3g"）。
pub const LAST_REPLAY_RELPATH: &str = "Replay\\LastReplay.w3g";
/// 落位目录/文件名分量（路径拼装用；证据串见 [`LAST_REPLAY_RELPATH`]）。
pub const LAST_REPLAY_DIR: &str = "Replay";
pub const LAST_REPLAY_NAME: &str = "LastReplay.w3g";

/// 记录链五步静态全序的阶段留痕（序=E-0214 事实③ 编排序）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordPhase {
    /// ①命令 0x1b 触发（FUN_6f3098d0 门：命令字节==0x1b ∧ 记录态==1）。
    Triggered,
    /// ②开录 TempReplay.w3g（FUN_6f2f1980 ctor → FUN_6f2f3050 游标初值 0x44
    /// 头先行 → FUN_6f2f3000 写 {魔数, 版本, 构建} 进 store 对象）。
    TempOpened { temp_path: Option<PathBuf> },
    /// ③块追加（FUN_6f2f2a80：目录项双 crc16+数据；存储态块）。
    BlockAppended { index: usize, bytes: usize },
    /// ④头落盘（FUN_6f2f2c40，Ordinal_401(0x44)——头域终值 pos/块数/展开合计）。
    HeaderFlushed { data_pos: u32 },
    /// ④′分片冲刷（FUN_6f2f3170 ≤0x8000 mode 3——同步模型已即时落盘，占位）。
    SlicesFlushed,
    /// ⑤落位 Replay\LastReplay.w3g + SetRecordState(0)+复位块（FUN_6f3122c0）。
    Placed { blocks: usize, bytes: usize },
}

/// Recorder 状态机（记录态门的产品面：+0x278 记录旗标 ↔ Idle/Recording；
/// SetRecordState(0) → Finalized 一次性终态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecorderState {
    /// 未开录（记录态 0）。
    Idle,
    /// 记录中（记录态 1，FUN_6f3098d0 门右支）。
    Recording,
    /// 已落位（FUN_6f3122c0 终点带后；本实例一次性，不回卷）。
    Finalized,
}

/// 记录侧错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordError {
    /// 触发门不中：命令字节 != 0x1b（FUN_6f3098d0 门左支=不开录）。
    NotTriggerCommand(u8),
    /// 状态机违例（当前态；各 API 期望态见契约注）。
    State(RecorderState),
    /// 帧子码写序未证（E-0219 UNPROVEN u2：仅 0x1e/0x1f 帧文法定谳）。
    UnprovenFrame(u8),
    /// 外层帧 N 域（u16）越界。
    PayloadTooLarge(usize),
    /// 批次命令流 len 域（u16）越界。
    BatchTooLarge(usize),
    /// 空块封块（csize 非零门，FUN_6f2240/FUN_6f2f2a80）。
    EmptyBlock,
    /// 块数据超目录项 csize/usize 字段宽（u16）。
    BlockTooLarge(usize),
    /// 落盘 IO 失败。
    Io(String),
    /// typed 记录体构造违例（cap 越限/内嵌 NUL/子码域外——E-0219 增补
    /// typed 全表写侧对偶的门面）。
    InvalidTypedBody(&'static str),
}

impl std::fmt::Display for RecordError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotTriggerCommand(c) => {
                write!(f, "非开录触发命令 0x1b（得 {c:#x}）")
            }
            Self::State(s) => write!(f, "记录状态机违例（当前 {s:?}）"),
            Self::InvalidTypedBody(what) => {
                write!(f, "typed 记录体违例（{what}）")
            }
            Self::UnprovenFrame(c) => {
                write!(f, "子码 {c:#x} 帧写序未证（仅 0x1e/0x1f）")
            }
            Self::PayloadTooLarge(n) => write!(f, "载荷 {n} 超 N 域 u16"),
            Self::BatchTooLarge(n) => write!(f, "命令流 {n} 超 len 域 u16"),
            Self::EmptyBlock => write!(f, "空块封块"),
            Self::BlockTooLarge(n) => write!(f, "块 {n} 超 csize/usize 域 u16"),
            Self::Io(e) => write!(f, "落盘 IO：{e}"),
        }
    }
}

impl std::error::Error for RecordError {}

/// 泵批次写入输入（命令流字节作为输入，命令域解析归 netcmd/E-0210 面不在此消费）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatchInput<'a> {
    /// 批次头 byte0（FUN_6f30c590 以此查发送者）。
    pub sender_key: u8,
    /// 命令流（首字节=子码；逐 case 体不解析）。
    pub commands: &'a [u8],
}

/// 收尾产物（头落盘序产出=LastReplay 内容；严格读侧可直接解析）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordOutcome {
    /// 终态容器字节（=头落盘后的 TempReplay 内容=落位的 LastReplay 内容）。
    pub bytes: Vec<u8>,
    /// 头终值快照（闭环校验用）。
    pub header: W3gHeader,
    /// 封块数（含收尾残块）。
    pub blocks: usize,
    /// TempReplay.w3g 落盘路径（纯内存=None；已迁出至 LastReplay）。
    pub temp_path: Option<PathBuf>,
    /// Replay\LastReplay.w3g 落位路径（纯内存=None）。
    pub last_replay_path: Option<PathBuf>,
}

/// 块 0 游戏创建记录（0x10）体输入（E-0219 增补 typed 全表写侧对偶——
/// 读器 6f83e290 定谳的 11 域；字段名=证据锚定位名〔引擎业务名未逐域
/// 定名〕，真档 runA 对拍值见 e0219h-typed-dispatch.txt 四节）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameCreateInfo<'a> {
    /// 域 1（dword；真档=1）。
    pub dword1: u32,
    /// 域 2（byte；真档=1）。
    pub byte1: u8,
    /// 域 3（cstr≤16；真档="WorldEdit"）。
    pub str1: &'a str,
    /// 域 4（blob≤8：[len u8][data]；真档 len=1 `00`）。
    pub blob4: &'a [u8],
    /// 域 5（cstr≤32；真档=中文名 27B）。
    pub str5: &'a str,
    /// 域 6（cstr≤16；真档=空串）。
    pub str6: &'a str,
    /// 域 7（cstr≤128；真档=79B 设置串）。
    pub str7: &'a str,
    /// 域 8/9/10（dword×3；真档=12/9/0x0135f758）。
    pub dword8: u32,
    pub dword9: u32,
    pub dword10: u32,
}

/// `6f83ee70` 的变长记录体。设置串按原始字节处理。
pub(crate) fn encode_game_create_body(
    kind: u32,
    pid: u8,
    player_name: &[u8],
    player_data: &[u8],
    [game_name, password, stat_string]: [&[u8]; 3],
    tail_words: [u32; 3],
) -> Result<Vec<u8>, RecordError> {
    let mut body = Vec::new();
    body.extend_from_slice(&kind.to_le_bytes());
    body.push(pid);
    record_write_cstr(&mut body, player_name, 16)?;
    record_write_blob8(&mut body, player_data)?;
    record_write_cstr(&mut body, game_name, 32)?;
    record_write_cstr(&mut body, password, 16)?;
    record_write_cstr(&mut body, stat_string, 128)?;
    for word in tail_words {
        body.extend_from_slice(&word.to_le_bytes());
    }
    Ok(body)
}

/// cstr 写入（6f04dcb0 读侧对偶：NUL 含消费；内嵌 NUL/cap 越限=违例）。
fn record_write_cstr(out: &mut Vec<u8>, bytes: &[u8], cap: usize) -> Result<(), RecordError> {
    if bytes.contains(&0) {
        return Err(RecordError::InvalidTypedBody("cstr 内嵌 NUL"));
    }
    if bytes.len() + 1 > cap {
        return Err(RecordError::InvalidTypedBody("cstr cap 越限"));
    }
    out.extend_from_slice(bytes);
    out.push(0);
    Ok(())
}

/// blob≤8 写入（6f83d410 对偶：[len u8][data]，len>cap=违例）。
fn record_write_blob8(out: &mut Vec<u8>, data: &[u8]) -> Result<(), RecordError> {
    if data.len() > 8 {
        return Err(RecordError::InvalidTypedBody("blob8 越限"));
    }
    out.push(data.len() as u8);
    out.extend_from_slice(data);
    Ok(())
}

/// E-0219 定谳① 写序原语①：子码 byte（FUN_6f04dfa0）。
fn record_write_subcode(out: &mut Vec<u8>, subcode: u8) {
    out.push(subcode);
}

/// E-0219 定谳① 写序原语②：N u16 LE（FUN_6f04e050——刀16 定谳：实写值为
/// 载荷字节数 N）。
fn record_write_len_u16(out: &mut Vec<u8>, n: u16) {
    out.extend_from_slice(&n.to_le_bytes());
}

/// E-0219 定谳① 写序原语③：载荷 N 字节（FUN_6f04e350）。
fn record_write_payload(out: &mut Vec<u8>, payload: &[u8]) {
    out.extend_from_slice(payload);
}

/// 存储态块目录项（FUN_6f2f2a80 写侧：csize=usize=len；entry_crc16=fold16
/// (crc32(校验 u32 置 0 的 8B 目录项))、data_crc16=fold16(crc32(数据))——
/// 与 [`W3gBuilder`] 逐块落盘序同一算式，块追加时即席计算）。
fn stored_entry_bytes(data: &[u8]) -> [u8; 8] {
    let mut entry = [0u8; 8];
    let n = data.len() as u16; // 调用方已保证 ≤u16::MAX（BlockTooLarge 门）
    entry[0..2].copy_from_slice(&n.to_le_bytes());
    entry[2..4].copy_from_slice(&n.to_le_bytes());
    let entry_crc16 = fold16(crc32(&entry));
    let data_crc16 = fold16(crc32(data));
    let chk = ((data_crc16 as u32) << 16) | entry_crc16 as u32;
    entry[4..8].copy_from_slice(&chk.to_le_bytes());
    entry
}

fn record_io_err(e: std::io::Error) -> RecordError {
    RecordError::Io(e.to_string())
}

/// 录像记录编排器：E-0214 事实③ 记录链五步静态全序的产品面。
///
/// 内部即用 [`W3gBuilder`]（头落盘序复用刀10 既有面）；序列化三层=纯内存
/// （帧流→存储态块→容器字节）+ 可选落盘原语（`begin` 传 `Some(dir)` 时：
/// 开录建 `dir/TempReplay.w3g`〔头空间预留 0x44B〕→ 逐封块追加 → 收尾头回写
/// → 落位 `dir/Replay/LastReplay.w3g`）。
///
/// 全序（`steps` 留痕可断言）：
/// [`RecordPhase::Triggered`] → [`RecordPhase::TempOpened`] →
/// [`RecordPhase::BlockAppended`]×n → [`RecordPhase::HeaderFlushed`] →
/// [`RecordPhase::SlicesFlushed`] → [`RecordPhase::Placed`]。
#[derive(Debug)]
pub struct Recorder {
    state: RecorderState,
    dir: Option<PathBuf>,
    magic: u32,
    builder: W3gBuilder,
    /// 当前块累积（外层帧字节流；块界=调用方显式封）。
    current: Vec<u8>,
    sealed: usize,
    steps: Vec<RecordPhase>,
}

impl Default for Recorder {
    fn default() -> Self {
        Self::new()
    }
}

impl Recorder {
    pub fn new() -> Self {
        Recorder {
            state: RecorderState::Idle,
            dir: None,
            magic: 0,
            builder: W3gBuilder::new(),
            current: Vec::new(),
            sealed: 0,
            steps: Vec::new(),
        }
    }

    pub fn state(&self) -> RecorderState {
        self.state
    }

    /// 五步序留痕（静态全序断言面）。
    pub fn steps(&self) -> &[RecordPhase] {
        &self.steps
    }

    /// 已封块数。
    pub fn block_count(&self) -> usize {
        self.sealed
    }

    /// 当前块累积字节数。
    pub fn current_len(&self) -> usize {
        self.current.len()
    }

    /// 步骤①②③：开录。门=触发命令字节 ==0x1b（FUN_6f3098d0；不中即不开录，
    /// 与引擎左支同形）+ 状态门 Idle→Recording。
    ///
    /// `dir`=开录基目录（None=纯内存；Some 则 TempReplay.w3g 建于其下，证据
    /// 面为相对名〔游戏 CWD〕，产品面显式给基目录）。`build_flag`=+0x1c74 非零
    /// 支（`0x17ab|0x8000_0000`，事实③；真档 LastReplay 实测 0x800017ab）。
    pub fn begin(
        &mut self,
        dir: Option<&Path>,
        command: u8,
        magic: u32,
        build_flag: bool,
    ) -> Result<(), RecordError> {
        if self.state != RecorderState::Idle {
            return Err(RecordError::State(self.state));
        }
        if command != RECORD_START_COMMAND {
            return Err(RecordError::NotTriggerCommand(command));
        }
        // FUN_6f2f3050 开档：游标初值 0x44=头先行的直接字节证据——先落 0x44B
        // 头空间（内容为 store 对象域，头落盘在收尾）。
        let temp_path = dir.map(|d| d.to_path_buf().join(TEMP_REPLAY_FILE));
        if let Some(p) = &temp_path {
            let mut f = fs::File::create(p).map_err(record_io_err)?;
            f.write_all(&[0u8; 0x44]).map_err(record_io_err)?;
        }
        // FUN_6f2f3000：{+0x230 魔数, +0x234 版本 0x1b, +0x238 构建} 进 store
        // 对象（版本/构建常量由 W3gBuilder 头落盘序写）。
        self.magic = magic;
        let mut builder = W3gBuilder::new();
        builder.build_flag(build_flag);
        self.builder = builder;
        self.dir = dir.map(|d| d.to_path_buf());
        self.state = RecorderState::Recording;
        self.steps.push(RecordPhase::Triggered);
        self.steps.push(RecordPhase::TempOpened { temp_path });
        Ok(())
    }

    /// 步骤③（帧级）：外层帧写入（E-0219 定谳① 写序三原语：子码 byte →
    /// N u16 LE → 载荷 N 字节），累积进当前块；累积跨 [`RECORD_BLOCK_WIDTH`]
    /// 即**自动封满块**（E-0230 增补3：明文满 8192 即封——帧可跨界切半，
    /// 真档 runA2 0x1f 帧头/runA3 记录体切半实证；残量留缓冲不落盘）。
    ///
    /// 仅收 0x1e/0x1f 帧（帧路文法）；其余子码 typed 文法已全表闭合
    /// （E-0219 增补+增补二）——非帧记录走专用写方（如 0x22 回声=
    /// [`Recorder::push_round_hash`]），不经本门（保持帧路单一入口）。
    pub fn push_frame(&mut self, subcode: u8, payload: &[u8]) -> Result<(), RecordError> {
        if self.state != RecorderState::Recording {
            return Err(RecordError::State(self.state));
        }
        if subcode != SUBCODE_TIME_EVENT && subcode != SUBCODE_TIME_SLOT {
            return Err(RecordError::UnprovenFrame(subcode));
        }
        let n = u16::try_from(payload.len())
            .map_err(|_| RecordError::PayloadTooLarge(payload.len()))?;
        record_write_subcode(&mut self.current, subcode);
        record_write_len_u16(&mut self.current, n);
        record_write_payload(&mut self.current, payload);
        // 块宽自动封（8192≤u16 域，无尺寸门；块界驱动站点未证〔E-0214 未决①〕
        // → 固定阈值承载，E-0230 增补3 语料形态）。
        while self.current.len() >= RECORD_BLOCK_WIDTH {
            self.seal_bytes(RECORD_BLOCK_WIDTH)?;
        }
        Ok(())
    }

    /// 步骤③（typed 前缀·0x10）：游戏创建记录写入（真档块 0 首记录——
    /// E-0219 增补 typed 全表：[dword][byte][cstr≤16][blob≤8][cstr≤32]
    /// [cstr≤16][cstr≤128][dword×3]；读侧 6f83e290 对偶）。
    pub fn push_game_create(&mut self, info: &GameCreateInfo<'_>) -> Result<(), RecordError> {
        if self.state != RecorderState::Recording {
            return Err(RecordError::State(self.state));
        }
        let body = encode_game_create_body(
            info.dword1,
            info.byte1,
            info.str1.as_bytes(),
            info.blob4,
            [
                info.str5.as_bytes(),
                info.str6.as_bytes(),
                info.str7.as_bytes(),
            ],
            [info.dword8, info.dword9, info.dword10],
        )?;
        record_write_subcode(&mut self.current, 0x10);
        self.current.extend_from_slice(&body);
        while self.current.len() >= RECORD_BLOCK_WIDTH {
            self.seal_bytes(RECORD_BLOCK_WIDTH)?;
        }
        Ok(())
    }

    /// 步骤③（typed 前缀·0x19）：槽位设置 blob 记录（[u16 L≤0x80][L 字节]；
    /// 读侧 6f22f880 对偶——真档块 0 第二记录，79B 槽位数据）。
    pub fn push_slot_blob(&mut self, data: &[u8]) -> Result<(), RecordError> {
        if self.state != RecorderState::Recording {
            return Err(RecordError::State(self.state));
        }
        if data.len() > 0x80 {
            return Err(RecordError::InvalidTypedBody("0x19 blob cap 越限"));
        }
        record_write_subcode(&mut self.current, 0x19);
        record_write_len_u16(&mut self.current, data.len() as u16);
        record_write_payload(&mut self.current, data);
        while self.current.len() >= RECORD_BLOCK_WIDTH {
            self.seal_bytes(RECORD_BLOCK_WIDTH)?;
        }
        Ok(())
    }

    /// 步骤③（typed 前缀·0x1a/0x1b/0x1c）：dword 记录（读侧 6f83e280/
    /// 410/3f0 对偶——真档块 0 三连记 dword=1）。
    pub fn push_typed_dword(&mut self, subcode: u8, value: u32) -> Result<(), RecordError> {
        if self.state != RecorderState::Recording {
            return Err(RecordError::State(self.state));
        }
        if !matches!(subcode, 0x1a | 0x1b | 0x1c) {
            return Err(RecordError::InvalidTypedBody("dword 记录子码域外"));
        }
        record_write_subcode(&mut self.current, subcode);
        record_write_payload(&mut self.current, &value.to_le_bytes());
        while self.current.len() >= RECORD_BLOCK_WIDTH {
            self.seal_bytes(RECORD_BLOCK_WIDTH)?;
        }
        Ok(())
    }

    /// 步骤③（0x22 回声）：回合哈希记录写入（E-0219 增补二 u9 定谳：引擎
    /// 在 0x1f 帧处理后以 CDataStoreCache<97> 写 [env+0x1c64] dword → 读回
    /// {len=4,data} → FUN_6f2feb10(0x22, blob) 落 `[0x22][04][hash LE]`）。
    /// 哈希值=宿主显式供给（引擎 FUN_6f3130c0 五项 rotl3 折叠=运行期域：
    /// env+0x1c70〔0x2f8≠0 时 6f3071d0 覆写〕/6f025d00 枚举折叠^0x17ab/
    /// DAT_6fbe40a4+0x40·+0x50/6f3131a0 RNG 项——公式在档 e0219.md 增补二）。
    /// 真档对齐：逐 0x1f 帧后跟 0x22 记录（E-0230 增补6 主流形态）。
    pub fn push_round_hash(&mut self, hash: u32) -> Result<(), RecordError> {
        if self.state != RecorderState::Recording {
            return Err(RecordError::State(self.state));
        }
        record_write_subcode(&mut self.current, 0x22);
        self.current.push(4);
        self.current.extend_from_slice(&hash.to_le_bytes());
        // 块宽自动封（同 push_frame）。
        while self.current.len() >= RECORD_BLOCK_WIDTH {
            self.seal_bytes(RECORD_BLOCK_WIDTH)?;
        }
        Ok(())
    }
    /// 步骤③（批次级）：泵批次链帧——载荷=批次链拼接（每批 [发送者键 byte]
    /// [命令流长 u16 LE][命令流]，E-0219 定谳②；读侧 `next_batch` 逐批消费）。
    /// 命令流字节作为输入，命令域不解析（netcmd/E-0210 面）。
    pub fn push_command_batch(
        &mut self,
        subcode: u8,
        batches: &[BatchInput<'_>],
    ) -> Result<(), RecordError> {
        let mut payload = Vec::new();
        for b in batches {
            let len = u16::try_from(b.commands.len())
                .map_err(|_| RecordError::BatchTooLarge(b.commands.len()))?;
            payload.push(b.sender_key);
            payload.extend_from_slice(&len.to_le_bytes());
            payload.extend_from_slice(b.commands);
        }
        self.push_frame(subcode, &payload)
    }

    /// 步骤③（块级）：封块——当前帧流累积全部成一个存储态块（FUN_6f2f2a80：
    /// 目录项双 crc16+数据）。提前封块面（块界驱动站点未证〔E-0214 未决①〕→
    /// 调用方显式定界）；满块自动封见 [`Self::push_frame`]；返回块序号。
    pub fn seal_block(&mut self) -> Result<usize, RecordError> {
        if self.state != RecorderState::Recording {
            return Err(RecordError::State(self.state));
        }
        if self.current.is_empty() {
            return Err(RecordError::EmptyBlock);
        }
        if self.current.len() > u16::MAX as usize {
            return Err(RecordError::BlockTooLarge(self.current.len()));
        }
        self.seal_bytes(self.current.len())
    }

    /// 封块内核：取当前帧流**前 `take` 字节**成块（目录项双 crc16+数据+落盘
    /// 追加），余量留缓冲。`take` 由调用方保证 >0 ∧ ≤u16 域 ∧ ≤current.len()
    /// （[`seal_block`] 门后全量；[`push_frame`] 自动封恒
    /// [`RECORD_BLOCK_WIDTH`]≤u16 域）。跨界切半形态=真档实证（E-0230 增补4：
    /// 块=zlib 压缩分段非记录边界，0x1f 帧头/0x22 记录体切半跨界）。
    fn seal_bytes(&mut self, take: usize) -> Result<usize, RecordError> {
        debug_assert!(take > 0 && take <= self.current.len() && take <= u16::MAX as usize);
        // 异步写 mode 0（目录项）/1（数据）的同步模型：追加即落。
        if let Some(dir) = self.dir.as_ref() {
            let entry = stored_entry_bytes(&self.current[..take]);
            let mut f = OpenOptions::new()
                .append(true)
                .open(dir.join(TEMP_REPLAY_FILE))
                .map_err(record_io_err)?;
            f.write_all(&entry).map_err(record_io_err)?;
            f.write_all(&self.current[..take]).map_err(record_io_err)?;
        }
        let block: Vec<u8> = self.current.drain(..take).collect();
        self.builder.push_stored(&block);
        let index = self.sealed;
        let bytes = block.len();
        self.sealed += 1;
        self.steps.push(RecordPhase::BlockAppended { index, bytes });
        Ok(index)
    }

    /// 步骤④④′⑤：收尾——残量自动成尾块（真档尾块部分量形态：LastReplay
    /// blk1 3360/8192）→ 头落盘（FUN_6f2f2c40）→ 分片冲刷占位（FUN_6f2f3170）
    /// → 落位 Replay\LastReplay.w3g + SetRecordState(0)+复位块（FUN_6f3122c0）。
    ///
    /// 引擎终点带挂于 CNetData 会话末段（FUN_6f311f50(0)）；产品面显式收口。
    /// 产物经严格读侧 [`parse`] 自检（不合法即 [`RecordError::Io`]——编程错误面）。
    pub fn finish(&mut self) -> Result<RecordOutcome, RecordError> {
        if self.state != RecorderState::Recording {
            return Err(RecordError::State(self.state));
        }
        if !self.current.is_empty() {
            self.seal_block()?;
        }
        // ④ 头落盘：W3gBuilder 既有头落盘序（游标 0x44 先行 → 终值头
        // {pos=尾位置, 展开量合计, 块数, 魔数/版本/构建} + CRC 清零窗）。
        let bytes = self.builder.build(self.magic);
        if let Some(dir) = self.dir.as_ref() {
            let temp = dir.join(TEMP_REPLAY_FILE);
            let mut f = OpenOptions::new()
                .write(true)
                .open(&temp)
                .map_err(record_io_err)?;
            let flen = f.metadata().map_err(record_io_err)?.len();
            if flen != bytes.len() as u64 {
                return Err(RecordError::Io(format!(
                    "TempReplay 长度不符：盘 {flen} vs 内存 {}",
                    bytes.len()
                )));
            }
            f.seek(SeekFrom::Start(0)).map_err(record_io_err)?;
            f.write_all(&bytes[..0x44]).map_err(record_io_err)?;
        }
        // 严格读侧自检（收尾产物必须全门通过）。
        let replay = parse(&bytes).map_err(|e| RecordError::Io(format!("收尾自检失败：{e}")))?;
        self.steps.push(RecordPhase::HeaderFlushed {
            data_pos: replay.header.data_pos,
        });
        self.steps.push(RecordPhase::SlicesFlushed);
        // ⑤ 落位：TempReplay → Replay\LastReplay.w3g（既有则覆盖——真机每局
        // 重写 LastReplay 形态）。
        let last_replay_path = match self.dir.as_ref() {
            None => None,
            Some(dir) => {
                let p = dir.join(LAST_REPLAY_DIR).join(LAST_REPLAY_NAME);
                fs::create_dir_all(p.parent().expect("两段 join 必有父")).map_err(record_io_err)?;
                if p.exists() {
                    fs::remove_file(&p).map_err(record_io_err)?;
                }
                fs::rename(dir.join(TEMP_REPLAY_FILE), &p).map_err(record_io_err)?;
                Some(p)
            }
        };
        self.steps.push(RecordPhase::Placed {
            blocks: self.sealed,
            bytes: bytes.len(),
        });
        self.state = RecorderState::Finalized;
        // 复位块（FUN_6f3122c0 终点带）；Finalized 一次性，builder 不复用。
        self.builder = W3gBuilder::new();
        Ok(RecordOutcome {
            bytes,
            header: replay.header,
            blocks: self.sealed,
            temp_path: self.dir.as_ref().map(|d| d.join(TEMP_REPLAY_FILE)),
            last_replay_path,
        })
    }
}
