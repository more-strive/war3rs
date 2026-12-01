//! 胶合层序列请求／队列原语（E-0306 增补节「消费契约（定稿）」第 1/3/4 条消费，
//! 2026-12-01 菜单写码窗 M9；纯消费零新取证）。
//!
//! **证据契约（全部在库；本面只做机制承载）**：
//! - **词表**＝事实③：登记体 `FUN_6f335320` 26 次 `FUN_6f18e490(表, 词串, id)`
//!   （词串小写 NUL 界，.rdata `0x6f98a388..0x6f98a508`）；id 表逐词见
//!   [`GLUE_WORD_TABLE`]。
//! - **分词查找**＝摘要 D4/D5（真实 `FUN_6f18e410`×胶合表执行读数）：
//!   `MainMenu Birth`→[6,0]、`MainMenu Stand`→[6,2]、`Stand Alternate`→[2,4]、
//!   `Death`→[1]…；Storm#590（串哈希 a–z→大写）与 #509（`_strnicmp`）证名表
//!   匹配**大小写不敏感**；词未命中（如语料 `MultiplayerSubmenu`）⇒ 该序列
//!   id 集不可解析、不可经请求选中（D4 空表对照「首词即查无」的机制面）。
//!   分词集＝D1（`b" \t\r\n\",;"`——语料序列名只有空格界）。
//! - **请求匹配**＝事实⑭（真实 `FUN_6f186590`×语料 62 序列执行读数）：
//!   候选＝「自身 id 集 ⊆ 请求 id 集」的序列（`FUN_6f182ce0`/`FUN_6f1828e0`）；
//!   返回选中序列时长（秒，x87）；零匹配⇒返回 0.0、不改序列（E-0304 增补六
//!   事实㊴ 执行读数）。
//!   **候选收窄为「取最大基数」（2026-12-01 M9 落码时按读数勘定）**：纯子集
//!   读法下请求 `{6,0}` 应双命中 `Birth`[0] 与 `MainMenu Birth`[6,0]，但 F2 的
//!   环记录命中列表实测**只含 `[4]`**（MainMenu Birth，`q[0].ids == [MainMenu
//!   Birth]`）——纯子集被该打印读数值证伪。改按「id 集 ⊆ 请求集且基数最大」
//!   （最具体匹配）落码后四条读数全部复现：`{6,0}`→[4]（1.000 s）、
//!   `{6,2}`→[5]（1.000 s）、`{2}`→[3]（0.166 s）、`{2,4}`→[1]（0.334 s，
//!   Stand Alternate 基数 2 压过 Stand 的 1）。事实⑭「`{stand,alternate}`
//!   双命中」的叙述与本条互斥（同一纯子集读法下 `{6,0}` 亦应双命中，与 [4]
//!   矛盾），以打印读数为准、叙述登记为待勘（见档「相抵」节）。
//!   等价的另一读法（「请求集 ⊆ 自身 id 集」取最小基数）在本语料全部真实请求
//!   上与本条不可区分——未决登记，不预设。**多命中**（同基数并列）＝真实选序体
//!   `FUN_6f1a2f40` 按 SEQS rarity 权重抽取（语料全 0）——抽取算法未逐，
//!   [`SeqMatch::Ambiguous`] 结构化承载、**不预设先/后命中优先**（未决登记）。
//! - **旗位语义**＝事实⑭（栈参 `(个数, 旗)` 的旗 bit0）：**旗 0＝替换当前记录**
//!   （栈深 0→1；栈深 1 时保持 1）、**旗 1＝入队**（F2：进场旗 0 后再
//!   `mainmenu stand` 旗 1 ⇒ 栈深 2、队＝[Birth, Stand]）。旗 0 命中置
//!   待初始化字并通知槽 16／槽 8；旗 1 入队零通知——通知面是精灵实现域，
//!   本面只承载记录队列。
//! - **环记录布局**＝事实⑭（执行读数）：`+0`=旗（`请求旗&0xfc0`）、`+4`=请求
//!   首 id（槽 8 的通知值）、命中列表＝**媒体序列号**（MainMenu Birth＝序号 4
//!   ——序列号≠胶合 id）。
//! - **队列接续**＝事实⑮/F4/F5（真实 `FUN_6f183a30`/`FUN_6f183970` 链）：
//!   首绘从队头选序；非循环队头播完→队尾推进体弹队头→再绘选新队头
//!   （MainMenu Birth→MainMenu Stand 接续在真实队列体上成立）；队列空⇒
//!   当前序列钳尾保持（语料 62 序列 nonLooping=1，各播一遍）。
//! - **接续回调门**＝事实⑯（`FUN_6f2aebe0`；门＝`[+0x19c]≠0 ∧ ＝[+0x184] ∧
//!   [+0x1a0]≠0x11 ∧ ＝[+0x180]`）——**屏机制侧预挂字段宿主未证，本面不建模**
//!   （M8 明示「预挂由屏机制侧完成，宿主流程归属不在本窗范围」）。

/// 胶合词表（事实③：`FUN_6f335320` 登记序＝词串序，id 恰按登记）。
pub const GLUE_WORD_TABLE: [(&str, u32); 26] = [
    ("birth", 0),
    ("death", 1),
    ("stand", 2),
    ("morph", 3),
    ("alternate", 4),
    ("found", 5),
    ("mainmenu", 6),
    ("singleplayer", 7),
    ("singleplayerskirmish", 8),
    ("campaign", 9),
    ("multiplayer", 0xa),
    ("multiplayerpregamechat", 0xb),
    ("viewreplay", 0xc),
    ("battlenetchatroom", 0xd),
    ("battlenetcustom", 0xe),
    ("battlenetcustomcreate", 0xf),
    ("battlenetwelcome", 0x10),
    ("battlenetamm", 0x11),
    ("battlenetadvancedoptions", 0x12),
    ("battlenetchannel", 0x13),
    ("battlenetprofile", 0x14),
    ("battlenetteamchat", 0x15),
    ("battlenetuserlist", 0x16),
    ("options", 0x17),
    ("realmselection", 0x18),
    ("maincancelpanel", 0x19),
];

/// 请求旗 bit0：0=替换当前记录、1=入队（事实⑭/F2）。
pub const FLAG_REPLACE: u32 = 0;
pub const FLAG_ENQUEUE: u32 = 1;

/// 序列名→胶合词表 id 集（D4 分词查找消费形）：按分词集拆词（语料只有
/// 空格界）、逐词大小写不敏感查 [`GLUE_WORD_TABLE`]；任一词未命中⇒
/// `None`（该序列不可经请求选中）。id 序＝分词序（`MainMenu Birth`→[6,0]）。
pub fn sequence_id_set(name: &str) -> Option<Vec<u32>> {
    let mut ids = Vec::new();
    for word in name.split(|c: char| matches!(c, ' ' | '\t' | '\r' | '\n' | '"' | ',' | ';')) {
        if word.is_empty() {
            continue;
        }
        let lowered = word.to_ascii_lowercase();
        let hit = GLUE_WORD_TABLE
            .iter()
            .find(|(w, _)| *w == lowered)
            .map(|(_, id)| *id)?;
        ids.push(hit);
    }
    if ids.is_empty() {
        return None;
    }
    Some(ids)
}

/// 请求匹配结果（事实⑭）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeqMatch {
    /// 零匹配（返回 0.0、不改队列——E-0304 事实㊴ 执行读数）。
    NoMatch,
    /// 唯一候选（媒体序列号）。
    Unique(usize),
    /// 多候选（媒体序列号，按 SEQS 序）——选序体权重抽取未逐，
    /// 结构化承载不预设归属（未决登记）。
    Ambiguous(Vec<usize>),
}

/// 请求匹配：候选＝序列 id 集 ⊆ 请求 id 集（事实⑭），并在候选中只保留
/// **基数最大**者（最具体匹配——F2 环记录命中列表对 `{6,0}` 只留 MainMenu
/// Birth 的打印读数所定；见模块头注记「候选收窄」）。
pub fn match_sequences(id_sets: &[Option<Vec<u32>>], request_ids: &[u32]) -> SeqMatch {
    let mut hits: Vec<usize> = Vec::new();
    let mut best = 0usize;
    for (idx, set) in id_sets.iter().enumerate() {
        let Some(ids) = set else { continue };
        if !ids.iter().all(|id| request_ids.contains(id)) {
            continue;
        }
        if ids.len() > best {
            best = ids.len();
            hits.clear();
            hits.push(idx);
        } else if ids.len() == best {
            hits.push(idx);
        }
    }
    match hits.len() {
        0 => SeqMatch::NoMatch,
        1 => SeqMatch::Unique(hits[0]),
        _ => SeqMatch::Ambiguous(hits),
    }
}

/// 一条环记录（事实⑭ 布局的承载面）：旗、请求首 id（+4＝槽 8 通知值）、
/// 命中的媒体序列号。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeqRequestRecord {
    pub flag: u32,
    pub first_id: u32,
    /// 命中媒体序列号（≠胶合 id）。
    pub media_seq: usize,
}

/// 一次提交的落点（供调用方日志与时长取值）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubmitOutcome {
    /// 零匹配：队列不变（返回时长 0.0——E-0304 事实㊴）。
    NoMatch,
    /// 多命中：队列不变、候选登记（选序体抽取未决）。
    Ambiguous {
        first_id: u32,
        candidates: Vec<usize>,
    },
    /// 旗 0 替换／旗 1 入队成功；`head`=提交后的队头媒体序列号。
    Submitted {
        flag: u32,
        first_id: u32,
        head: Option<usize>,
    },
}

/// 胶合序列记录队列（事实⑭⑮）：旗 0 替换当前记录／旗 1 入队；队头＝当前
/// 播放序列；非循环队头播完（调用方判 [`Self::pop_finished`]）推进；
/// 队列空⇒当前序列钳尾保持（调用方不切即保持）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SequenceQueue {
    records: Vec<SeqRequestRecord>,
}

impl SequenceQueue {
    pub fn new() -> Self {
        Self::default()
    }

    /// 提交一次序列请求（契约 3）：先按事实⑭匹配，再按旗 bit0 落队列。
    /// `id_sets`＝逐媒体序列的胶合 id 集（[`sequence_id_set`] 产物带）。
    pub fn submit(
        &mut self,
        request_ids: &[u32],
        flag: u32,
        id_sets: &[Option<Vec<u32>>],
    ) -> SubmitOutcome {
        let first_id = request_ids.first().copied().unwrap_or(0);
        match match_sequences(id_sets, request_ids) {
            SeqMatch::NoMatch => SubmitOutcome::NoMatch,
            SeqMatch::Ambiguous(candidates) => SubmitOutcome::Ambiguous {
                first_id,
                candidates,
            },
            SeqMatch::Unique(media_seq) => {
                let record = SeqRequestRecord {
                    flag,
                    first_id,
                    media_seq,
                };
                if flag & 1 == FLAG_REPLACE {
                    // 旗 0＝替换当前记录（栈深→1，F2）。
                    self.records.clear();
                    self.records.push(record);
                } else {
                    // 旗 1＝入队（F2：队＝[Birth, Stand]）。
                    self.records.push(record);
                }
                SubmitOutcome::Submitted {
                    flag,
                    first_id,
                    head: self.head(),
                }
            }
        }
    }

    /// 队头媒体序列号（当前播放）。
    pub fn head(&self) -> Option<usize> {
        self.records.first().map(|r| r.media_seq)
    }

    /// 队列深（记录条数；F2 读数形 `depth`）。
    pub fn depth(&self) -> usize {
        self.records.len()
    }

    /// 环记录带（`+4`＝请求首 id、命中＝媒体序列号——事实⑭）。
    pub fn records(&self) -> &[SeqRequestRecord] {
        &self.records
    }

    /// 队尾推进（事实⑮ `FUN_6f183970` 消费形）：队头非循环播完（调用方以
    /// 序列钟停活位判定）后弹队头，返回新队头；队列深 ≤1 时**不推进**、返回
    /// `None`——当前序列钳尾保持（事实⑮ 结论句；F5 只读到 2→1）。
    pub fn pop_finished(&mut self) -> Option<usize> {
        if self.records.len() >= 2 {
            self.records.remove(0);
            self.head()
        } else {
            None
        }
    }
}
