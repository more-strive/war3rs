//! 块明文记录外层（0x1e/0x1f 帧链、命令批次与校验）与回放读侧流走查（typed 分派与装载组）。

// ===== 块明文记录外层（E-0219 事实②；刀13） =====

/// 泵驱动对（0x6f3098d0 case 0x1e/0x1f → FUN_6f310c80(store, slot, 0/1)）。
pub const SUBCODE_TIME_EVENT: u8 = 0x1e;
pub const SUBCODE_TIME_SLOT: u8 = 0x1f;

/// 外层记录帧头：`[子码 byte][0x1e/0x1f：载荷字节数 N u16 LE][载荷 N 字节]`
/// （刀16 定谳）。仅 0x1e/0x1f 帧带 N 域；其余子码帧头 1B，载荷定界=
/// typed 读器族（E-0219 增补 typed 全表，[`typed_body_len`]）不在本结构。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordHead {
    pub subcode: u8,
    /// 仅 0x1e/0x1f 帧：紧随子码的 u16 = 载荷字节数 N。
    ///
    /// 刀16 勘正：刀13 曾释为「时间增量 ms」——写侧 FUN_6f311750 的
    /// FUN_6f04e050(param_2) 实写 CDataStore vt+0x24 回写的长度值（指针值写入
    /// 不成立，唯一自洽读法）；读侧 FUN_6f30bac0 asm（0x6f30bfa2..0x6f30c031）
    /// FUN_6f04d420 读 u16 → FUN_6f04d5d0 读 N 字节 → FUN_6f30b940 参数 3=N。
    /// 非时间量。
    pub payload_len: Option<u16>,
}

impl RecordHead {
    /// 在块明文 `pos` 处读帧头（子码+载荷字节数 N）。不校验载荷、不推进。
    pub fn read_at(block: &[u8], pos: usize) -> Option<Self> {
        let subcode = *block.get(pos)?;
        let payload_len = match subcode {
            SUBCODE_TIME_EVENT | SUBCODE_TIME_SLOT => Some(u16::from_le_bytes(
                block.get(pos + 1..pos + 3)?.try_into().ok()?,
            )),
            _ => None,
        };
        Some(Self {
            subcode,
            payload_len,
        })
    }

    /// 帧头字节宽（1 或 3）。
    pub fn head_len(&self) -> usize {
        if self.payload_len.is_some() {
            3
        } else {
            1
        }
    }
}

// ===== 块明文记录载荷（E-0219 未决① 刀16 定谳） =====

/// 0x1e/0x1f 帧载荷（bac0 定谳文法：帧头后紧跟 N u16 → N 字节记录体）。
///
/// 记录体入链（FUN_6f30fbb0）：{+8 数据指针, +0xc 长=N, +0x10 分配量,
/// +0x14 slot, +0x15 本机泵旗标}；ade0 校验和按记录体整段计算。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordPayload<'a> {
    /// 载荷字节数 N（=RecordHead::payload_len）。
    pub len: u16,
    /// 载荷 N 字节（记录体）。
    pub bytes: &'a [u8],
}

impl<'a> RecordPayload<'a> {
    /// 在块明文 `head_pos` 处（帧头已定位）读载荷并返回 `(载荷, 下一帧位置)`。
    /// 载荷截断（N 越界）= None（引擎侧：bac0 记数穷尽即止流，+0x62c=end+1）。
    pub fn read_at(block: &'a [u8], head_pos: usize) -> Option<(Self, usize)> {
        let head = RecordHead::read_at(block, head_pos)?;
        let n = head.payload_len? as usize;
        let start = head_pos + head.head_len();
        let bytes = block.get(start..start.checked_add(n)?)?;
        Some((
            Self {
                len: n as u16,
                bytes,
            },
            start + n,
        ))
    }
}

/// 泵批次（FUN_6f3086a0 asm 定谳的记录体内层文法）：
/// `[发送者键 byte][命令流长 u16 LE][命令流 len 字节]`——批次共 3+len 字节，
/// 命令流首字节=子码（逐 case 体=E-0210 泵域，不属本解析面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandBatch<'a> {
    /// 批次头 byte0（FUN_6f30c590 以此查发送者，记录 +0x36 交叉）。
    pub sender_key: u8,
    /// 命令流字节数（u16 @批次 +1..+3）。
    pub len: u16,
    /// 命令流（首字节=子码；逐 case 体不解析）。
    pub commands: &'a [u8],
}

/// 迭代记录体内的泵批次：`pos` 起读一批，返回 `(批次, 下一位置)`。
///
/// 截断批次（头部/命令流不足）= None——引擎侧泵循环顶部探测（vt+0x18 调用，
/// 非零即退）对不完整批次静默容忍（真档 0x1f 空 N=2 记录 `6d 00` 即此形态：
/// len 域不齐 → 批次跳过 → 记录体无命令流，ade0 校验仍按整段计算）。
pub fn next_batch(payload: &[u8], pos: usize) -> Option<(CommandBatch<'_>, usize)> {
    let rest = payload.get(pos..)?;
    if rest.len() < 3 {
        return None;
    }
    let sender_key = rest[0];
    let len = u16::from_le_bytes([rest[1], rest[2]]) as usize;
    let commands = rest.get(3..3 + len)?;
    Some((
        CommandBatch {
            sender_key,
            len: len as u16,
            commands,
        },
        pos + 3 + len,
    ))
}

/// 0x7a2d 字节折叠原语（ade0 0x1e/0x1f 校验链的核心混合：
/// `(b * 0x7a2d) ^ b`，b 为零扩字节值，u32 算术）。
pub fn mix7a2d(b: u8) -> u32 {
    (u32::from(b) * 0x7a2d) ^ u32::from(b)
}

/// 0x1e/0x1f 记录校验值（FUN_6f30ade0 LAB_6f30aeb2 逐字转录，E-0212 rotate3
/// 同算法族）：
///
/// 1. `acc=0`；记录体按 dword 小端逐块 `acc = rotl32(acc ^ dword, 3)`
///    （`len>>2` 次）；
/// 2. 尾字节（`len&3` 个）`acc = (acc ^ b) << 3 | acc >> 29`——伪码原形高位
///    取 `acc` 自身；因 `b≤0xff` 不触位 29..31，与 `rotl32(acc ^ b, 3)` 代数
///    等价（探针向量 D' 钉定）；
/// 3. 校验值 = `子码 + Σ mix7a2d(acc 四字节)`（b3,b2,b1,b0）。
///
/// 门控（ade0 体，运行期域）：记录 slot<0x40、记录 +0x15 旗标与 env+0x610
/// 本机槽位形匹配、`env+0x278 > 3`（对局态）、`env+0x173c==0 ∨
/// +0x1744+slot*4 != 0`（逐槽记录使能）；param_1!=0 时校验值再按
/// [`checksum_fold_running`] 折进运行链 `env+0x227c`。
pub fn time_event_checksum(subcode: u8, payload: &[u8]) -> u32 {
    let mut acc: u32 = 0;
    let n_dword = payload.len() >> 2;
    for chunk in payload[..n_dword * 4].chunks_exact(4) {
        let d = u32::from_le_bytes(chunk.try_into().expect("chunks_exact(4) 4B"));
        acc = (acc ^ d).rotate_left(3);
    }
    for &b in &payload[n_dword * 4..] {
        // 伪码原形：(acc ^ b) << 3 | acc >> 29（== rotl3(acc^b)，见函数注）。
        acc = (acc ^ u32::from(b)).wrapping_shl(3) | acc.wrapping_shr(29);
    }
    let mut v = u32::from(subcode);
    for s in (0..32).step_by(8).rev() {
        v = v.wrapping_add(mix7a2d((acc >> s) as u8));
    }
    v
}

/// 校验值折叠进运行链（ade0 param_1!=0 支，`env+0x227c`）：
/// `running += Σ mix7a2d(value 四字节)`。
pub fn checksum_fold_running(running: u32, value: u32) -> u32 {
    let mut total = running;
    for s in (0..32).step_by(8).rev() {
        total = total.wrapping_add(mix7a2d((value >> s) as u8));
    }
    total
}

/// 0x1e/0x1f 帧链走查（bac0 文法）：从 `pos` 起逐帧（帧头+载荷），
/// 返回全部 `(帧头, 载荷, 帧尾位置)`；遇非 0x1e/0x1f 子码（schema 域）或
/// 截断即止。bac0 的 0x1f 续链/0x1e 断链语义属泵驱动域（循环旗标=(子码==0x1f)）
/// 不在此复刻。
pub fn walk_frames(block: &[u8], pos: usize) -> Vec<(RecordHead, RecordPayload<'_>, usize)> {
    let mut out = Vec::new();
    let mut cur = pos;
    while let Some(head) = RecordHead::read_at(block, cur) {
        if head.payload_len.is_none() {
            break;
        }
        let Some((payload, next)) = RecordPayload::read_at(block, cur) else {
            break;
        };
        out.push((head, payload, next));
        cur = next;
    }
    out
}

// ===== 回放读侧流走查（E-0219 定谳①+增补 typed 分派 × E-0230 增补4 跨块连续） =====
// ===== 2026-11-16 P2 录像回放刀；2026-11-19 w36 判读刀极性勘误+typed 全流解锁 ========

/// 回放流走查止步（结构化；引擎侧=止流/域外，**非错误**）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackStop {
    /// 帧头（子码+N u16）/载荷/typed 体在流尾截断或 cap 越限（bac0 止流形：
    /// 读原语置游标=end+1〔`env+0x62c = env+0x628+1`——截断与 blob/cstr
    /// cap 越限同哨兵〕；真档尾截尾 {2,3}B=0x1f 帧头前缀=记录中段截断，
    /// E-0230 增补4——残量在未落盘的下一块缓冲）。
    Truncated { offset: usize },
}

impl std::fmt::Display for PlaybackStop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Truncated { offset } => write!(f, "记录在流尾截断（偏移 {offset:#x}）"),
        }
    }
}

/// 装载组单帧（bac0 帧路装链记录 `[子码][N u16][载荷 N]` 的走查投影）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamFrame<'a> {
    /// 外层帧头（子码+载荷长 N）。
    pub head: RecordHead,
    /// 载荷（记录体）。
    pub payload: &'a [u8],
    /// 记录校验值（[`time_event_checksum`]——ade0 0x1e/0x1f 校验链值，
    /// 审计面；运行链折叠 `env+0x227c` 的门控=运行期域，走查器不自动折）。
    pub checksum: u32,
    /// 帧头起点（全流偏移）。
    pub offset: usize,
}

/// 非帧类型记录（bac0 typed 分派装载；E-0219 增补 typed 全表）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypedRecord {
    /// 子码（0x10/0x16/0x17/0x19/0x1a/0x1b/0x1c/0x20/0x21/0x22/0x23/0x2f
    /// 或 default 域 <0x10/>0x31）。
    pub subcode: u8,
    /// 记录起点（全流偏移，含子码字节）。
    pub offset: usize,
    /// 消费字节数（含子码；default 分支=1——FUN_6f30e9c0 玩家态清理无体）。
    pub len: usize,
}

/// 装载组（bac0 一次调用装载的记录集；E-0219 增补极性勘误：循环旗标
/// =(子码==0x1f)，**装完一条 0x1f 含尾即退出装载循环；0x1e 与一切非 0x1f
/// 记录续读**——原「0x1f 续链/0x1e 断链」倒置）。组内记录序=流序；
/// 走查侧（ade0）在处理完一条 0x1e 或 0x1f 后 break（0x1e 留链）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadGroup<'a> {
    /// 0x1e/0x1f 帧（命令帧）。
    pub frames: Vec<StreamFrame<'a>>,
    /// 非帧 typed 记录（0x22 缓存回声/0x10 游戏创建/…；走查分派=98d0 域，
    /// 本结构只承载定界与审计）。
    pub others: Vec<TypedRecord>,
    /// 组尾全流偏移（下一组起点=末记录尾；止步时=止步位置原样）。
    pub end: usize,
    /// 止步原因（None=组以 0x1f 含尾退出或流尽自然收尾）。
    pub stop: Option<PlaybackStop>,
}

/// typed 读器族读取结果（bac0 typed 分派；见 [`typed_body_len`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TypedRead {
    /// 体消费字节数（含子码字节）。
    Len(usize),
    /// default 分支：仅消费子码 1B（FUN_6f30e9c0）。
    DefaultSkip,
    /// 止流（截断/cap 越限——EOF 哨兵）。
    Stop,
}

/// cstr 读原语定界（6f04dcb0）：NUL 含消费；cap 内无 NUL（或流先尽）=止流。
fn cstr_len(stream: &[u8], pos: usize, cap: usize) -> Option<usize> {
    let end = (pos + cap).min(stream.len());
    stream
        .get(pos..end)?
        .iter()
        .position(|&b| b == 0)
        .map(|i| i + 1)
}

/// blob 读原语定界（6f83d410/6f83d4b0 族）：`[len u8][len 字节]`，len>cap=止流。
fn blob_u8_len(stream: &[u8], pos: usize, cap: u8) -> Option<usize> {
    let len = *stream.get(pos)? as usize;
    if len > cap as usize {
        return None;
    }
    stream.get(pos + 1..pos + 1 + len).map(|_| 1 + len)
}

/// 字节字段定界与固定布局投影共用 6f83e290 的字段顺序。
pub(crate) struct GameCreateBody<'a> {
    pub kind: u32,
    pub pid: u8,
    descriptor_strings: [&'a [u8]; 3],
    descriptor_tail: &'a [u8],
    pub flags: u32,
    pub len: usize,
}

impl<'a> GameCreateBody<'a> {
    /// 读一个 0x10 记录体前缀。最后的会话标识只参与记录定界。
    pub fn read(body: &'a [u8]) -> Option<Self> {
        let kind = u32::from_le_bytes(body.get(..4)?.try_into().ok()?);
        let pid = *body.get(4)?;
        let name_end = 5 + cstr_len(body, 5, 16)?;
        let game_name = name_end + blob_u8_len(body, name_end, 8)?;
        let password = game_name + cstr_len(body, game_name, 32)?;
        let stat_string = password + cstr_len(body, password, 16)?;
        let tail = stat_string + cstr_len(body, stat_string, 128)?;
        let words = body.get(tail..tail + 12)?;
        Some(Self {
            kind,
            pid,
            descriptor_strings: [
                &body[game_name..password],
                &body[password..stat_string],
                &body[stat_string..tail],
            ],
            descriptor_tail: &words[..8],
            flags: u32::from_le_bytes(words[4..8].try_into().ok()?),
            len: tail + words.len(),
        })
    }

    /// 6f83e840 的 0xb8 字节描述符。未序列化的字段空隙以零表示。
    pub fn descriptor(&self) -> [u8; 0xb8] {
        let mut bytes = [0; 0xb8];
        for (offset, field) in [0, 0x20, 0x30].into_iter().zip(self.descriptor_strings) {
            bytes[offset..offset + field.len()].copy_from_slice(field);
        }
        bytes[0xb0..].copy_from_slice(self.descriptor_tail);
        bytes
    }
}

/// blob 读原语定界（6f22f880/6f83d500 族）：`[len u16 LE][len 字节]`，len>cap=止流。
fn blob_u16_len(stream: &[u8], pos: usize, cap: u16) -> Option<usize> {
    let b = stream.get(pos..pos + 2)?;
    let len = u16::from_le_bytes([b[0], b[1]]) as usize;
    if len > cap as usize {
        return None;
    }
    stream.get(pos + 2..pos + 2 + len).map(|_| 2 + len)
}

/// 计数头定界（6f83d8b0/6f83d930/6f83d680 计数读器族）：
/// `[n u8]`，n>cap=止流；返回 (头跨距, n)。
fn count_header(stream: &[u8], pos: usize, cap: u8) -> Option<(usize, usize)> {
    let n = *stream.get(pos)? as usize;
    (n <= cap as usize).then_some((1, n))
}

/// 0x30 元素扫描（6f83eaa0：blob≤0x60 + 6f83d680(0x10)=`[m u8≤0x10][m 字节]`）。
fn elements_0x30_len(stream: &[u8], pos: usize, n: usize) -> Option<usize> {
    let mut cur = pos;
    for _ in 0..n {
        let blob = blob_u8_len(stream, cur, 0x60)?;
        let (hdr, m) = count_header(stream, cur + blob, 0x10)?;
        stream.get(cur + blob + hdr..cur + blob + hdr + m)?;
        cur += blob + hdr + m;
    }
    Some(cur - pos)
}

/// 0x31 元素扫描（6f83eac0：`[byte][dword][dword]`=9B 定长）。
fn elements_0x31_len(stream: &[u8], pos: usize, n: usize) -> Option<usize> {
    let end = pos.checked_add(n.checked_mul(9)?)?;
    stream.get(pos..end).map(|_| end - pos)
}

/// bac0 typed 分派单记录定界（E-0219 增补 typed 全表；跳表 0x6f30c0fc 索引
/// subcode-0x10∈[0,0x21]，体级读器逐型定谳——摘要
/// `evidence/summaries/e0219h-typed-dispatch.txt` 二节）。
///
/// 读原语：dword=6f04d4f0（4B）/byte=6f04d3b0/cstr=6f04dcb0（NUL 含消费或
/// cap 封顶=EOF 哨兵）/blob=读 len（u8/u16）→cap 校验→读 len 字节。
/// 返回值不含子码字节（[`TypedRead::Len`] 为**体+子码**合计——调用方直接
/// 推进游标）。
fn typed_read(stream: &[u8], pos: usize, subcode: u8) -> TypedRead {
    // pos=子码后一字节；流先尽（连子码都读不到）由调用方先行处理。
    let p = pos + 1;
    let rd = |n: usize| -> Option<usize> { stream.get(p..p + n).map(|_| n) };
    let body = match subcode {
        // 0x10（6f83e290）：
        // [dword][byte][cstr≤16][blob≤8][cstr≤32][cstr≤16][cstr≤128][dword×3]
        0x10 => GameCreateBody::read(&stream[p..]).map(|record| record.len),
        // 0x16（6f83e450）：[byte][cstr≤16][blob≤8][dword]
        0x16 => cstr_len(stream, p + 1, 16)
            .and_then(|n| blob_u8_len(stream, p + 1 + n, 8).map(|m| n + m))
            .and_then(|n| rd4(stream, p + 1 + n).map(|m| n + m))
            .map(|n| 1 + n),
        // 0x17（6f83e480）：[dword][byte][dword][dword]（12B 体）
        0x17 => rd(4 + 1 + 4 + 4),
        // 0x19（6f83e400→6f22f880）：[u16 L≤0x80][L 字节]
        0x19 => blob_u16_len(stream, p, 0x80),
        // 0x1a/0x1b/0x1c（6f83e280/410/3f0）：[dword]
        0x1a | 0x1b | 0x1c => rd(4),
        // 0x20（6f83e420→6f83d500）：[byte][u16 L≤0x100][L 字节]
        0x20 => blob_u16_len(stream, p + 1, 0x100).map(|n| 1 + n),
        // 0x21（6f83e540）：[byte][byte]
        0x21 => rd(2),
        // 0x22（6f83e780→6f83d4b0）：[len u8≤0x60][len 字节]（缓存回声 blob）
        0x22 => blob_u8_len(stream, p, 0x60),
        // 0x23（6f83e790）：[dword][blob≤0x60][cnt u8≤0x10][cnt 字节]
        0x23 => blob_u8_len(stream, p + 4, 0x60)
            .and_then(|n| {
                let cnt = *stream.get(p + 4 + n)? as usize;
                (cnt <= 0x10)
                    .then(|| stream.get(p + 5 + n..p + 5 + n + cnt).map(|_| cnt))
                    .flatten()
                    .map(|c| n + 1 + c)
            })
            .map(|n| 4 + n),
        // 0x2f（6f83e670）：[dword][dword]
        0x2f => rd(4 + 4),
        // 0x30（6f83e690→6f83d8b0(0x10)，E-0219 增补二 u8 收口）：
        // [dword][dword][n u8≤0x10][n×{blob≤0x60+[m u8≤0x10][m bytes]}]
        0x30 => rd(8).and_then(|n| {
            let (hdr, cnt) = count_header(stream, p + n, 0x10)?;
            let elems = elements_0x30_len(stream, p + n + hdr, cnt)?;
            Some(n + hdr + elems)
        }),
        // 0x31（6f83e6c0→6f83d930(0x10)）：[dword][n u8≤0x10]
        // [n×{[byte][dword][dword]}]（元素=9B 定长）
        0x31 => rd(4).and_then(|n| {
            let (hdr, cnt) = count_header(stream, p + n, 0x10)?;
            let elems = elements_0x31_len(stream, p + n + hdr, cnt)?;
            Some(n + hdr + elems)
        }),
        // default（<0x10 或 >0x31）：消费子码 1B+FUN_6f30e9c0（玩家态清理）。
        _ => return TypedRead::DefaultSkip,
    };
    match body {
        Some(n) => TypedRead::Len(n + 1), // +1=子码字节
        None => TypedRead::Stop,
    }
}

/// dword 定界助手（6f04d4f0）。
fn rd4(stream: &[u8], pos: usize) -> Option<usize> {
    stream.get(pos..pos + 4).map(|_| 4)
}

/// 从全流明文 `pos` 起装载下一组（bac0 装载循环产品面，E-0219 增补极性）：
/// 逐记录 typed 分派（帧路 0x1e/0x1f=`[子码][N u16 LE][载荷 N]`，其余
/// typed 读器族逐型定界），**装完一条 0x1f（含尾）退出**；0x1e 与一切非
/// 0x1f 记录续读；止流（截断/cap 越限）即止——已装载记录保留在组内
///（typed 全表完备——无未证子码面）。
pub fn next_load_group(stream: &[u8], pos: usize) -> LoadGroup<'_> {
    let mut frames = Vec::new();
    let mut others = Vec::new();
    let mut cur = pos;
    let mut stop = None;
    loop {
        let Some(&subcode) = stream.get(cur) else {
            break; // 流尽（pos==len 或空流）
        };
        if subcode == SUBCODE_TIME_EVENT || subcode == SUBCODE_TIME_SLOT {
            // 帧路（判读① 维持）：帧头 3B（子码+N u16）+载荷 N，不足即止流
            //（bac0 end+1 形）。
            let Some(head) = RecordHead::read_at(stream, cur) else {
                stop = Some(PlaybackStop::Truncated { offset: cur });
                break;
            };
            let n = head.payload_len.expect("0x1e/0x1f 帧头必带 N 域") as usize;
            let Some(payload) = stream.get(cur + head.head_len()..cur + head.head_len() + n) else {
                stop = Some(PlaybackStop::Truncated { offset: cur });
                break;
            };
            frames.push(StreamFrame {
                head,
                payload,
                checksum: time_event_checksum(subcode, payload),
                offset: cur,
            });
            cur += head.head_len() + n;
            if subcode == SUBCODE_TIME_SLOT {
                break; // 0x1f 含尾退出（E-0219 增补极性勘误）
            }
            // 0x1e 续读（留链——ade0 走查侧才在 0x1e/0x1f 后 break）
            continue;
        }
        match typed_read(stream, cur, subcode) {
            TypedRead::Len(len) => {
                others.push(TypedRecord {
                    subcode,
                    offset: cur,
                    len,
                });
                cur += len;
            }
            TypedRead::DefaultSkip => {
                others.push(TypedRecord {
                    subcode,
                    offset: cur,
                    len: 1,
                });
                cur += 1;
            }
            TypedRead::Stop => {
                stop = Some(PlaybackStop::Truncated { offset: cur });
                break;
            }
        }
    }
    LoadGroup {
        frames,
        others,
        end: cur,
        stop,
    }
}
