//! 胶合层序列请求／队列原语（E-0306 原文＋增补节＋增补二「全非联机屏角层序列编排消费契约（定稿）」第 1 条，
//! 2026-12-01 菜单写码窗 M12；纯消费零新取证）。
//!
//! 2026-12-07 架构刀 R2：自 `glue/seqreq.rs` 迁入本层，**内容零改动**（只加本注）。
//! 原因＝`world_runtime`/`script_runtime` 消费它，留在 `glue` 会让模拟层反向依赖
//! UI 容器层。R2 第二刀已删旧路径（`glue::seqreq::*` 不再是模块，两处对齐见
//! `.zcode/plans/refactor-arch-20261207.md`）。
//!
//! 证据契约（全部在库；机械验收向量出自 `evidence/summaries/e0306c-screens-seq-emu.txt` B/C/D 节）：
//! - **词表**（事实③）：`FUN_6f335320` 26 词登记表 [`GLUE_WORD_TABLE`]。
//! - **分词与排序**（事实⑲ B1）：`FUN_6f18e410` 遇首个词表外词即止环并保留已解前缀；
//!   `FUN_6f1a16d0` 经 `qsort`＋`FUN_6f1a1f70` 按无符号 32 位升序排序（勘正 F1）。
//! - **匹配核**（事实⑲ B1–B3）：`FUN_6f1828e0` 打分（`req[j]` 置位 `1<<(n-1-j)`，未命中且 `bit31==0` 计 `extra`）＋
//!   `FUN_6f182ce0` `(mask,-extra)` 最大化＋主词 `req[0]` 必中门＋精确门 `exact=flag&4`＋`FUN_6f1818b0` 同非高位词表过滤。
//! - **权重与选序**（事实⑳ C1–C5）：`FUN_6f7852b0` 原地换算 `weight = 1.0f / (float)pow(2.0, rarity)`；
//!   全局 RNG `0x6fbe4044`（CRT `0x6f005600` 种子 `0x53705269` `"SpRi"` → `[0x53705269, 0x387c2070]`，
//!   查表 `0x6f964e48` 256 B）＋`FUN_6f1a2f40`（`r∈[0,sum)` 严格 `weight > r`，全 0 落尾）＋`FUN_6f1a2300`（`flag&0x30`）；
//!   彻底移除 `SeqMatch::Ambiguous` 占位。
//! - **队列终态与循环对照**（事实㉑ D1–D3）：非循环 `depth<=1` 播完不弹空、队头 flags 置 `0x1000000` 滞留标保持当前序列；
//!   下次 `flag&3` 入队见标自动弹旧切新；循环队头播完置待初始化重抽，旧队尾循环下 `flag=1` 拒入、`flag&2` 放行；
//!   请求返回值取首候选 `cands[0]` 时长。

use crate::model::MdlxModel;
use crate::script_runtime::jass_rng::TableRng;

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

/// 请求旗：替换当前记录（`flag & 3 == 0`，事实⑭/㉑）。
pub const FLAG_REPLACE: u32 = 0;
/// 请求旗 bit0：入队（事实⑭/F2）。
pub const FLAG_ENQUEUE: u32 = 1;
/// 请求旗 bit1：循环队尾下放行入队（事实㉑ D3：`flag=3`）。
pub const FLAG_FORCE_LOOP_ENQUEUE: u32 = 2;
/// 请求旗 bit2：精确门（事实⑲：`best_mask == (1<<n)-1 && best_extra == 0`）。
pub const FLAG_EXACT: u32 = 4;
/// 请求旗 bit4：仅保留最大权重候选（事实⑳ `FUN_6f1a2300`）。
pub const FLAG_MAX_WEIGHT: u32 = 0x10;
/// 请求旗 bit5：仅保留最小权重候选（事实⑳ `FUN_6f1a2300`）。
pub const FLAG_MIN_WEIGHT: u32 = 0x20;

/// 环记录保留的请求旗掩码（事实⑭：`flag & 0xfc0`）。
pub const RECORD_FLAG_MASK: u32 = 0x0fc0;
/// 非循环 `depth <= 1` 播完滞留标（事实㉑ `FUN_6f183970@0x6f1839e8`）。
pub const RECORD_FLAG_COMPLETED_HOLD: u32 = 0x0100_0000;

/// CRT 静态初始化 `0x6f005600` 注入的全局 RNG 种子（`"SpRi"`，事实⑳ C2/C3）。
pub const SPRITE_RNG_SEED: u32 = 0x5370_5269;

// 全局 RNG 的随机表＝单源 `crate::script_runtime::jass_rng::RNG_TABLE`
// （`Game.dll@0x6f964e48`，64 × u32 = 256 B，sha256 `ab809fa1…129f` 机械直提）；
// 初始化与步进核＝`TableRng`（`FUN_6f1ae7e0` / `FUN_6f199400`）。

/// 序列名→胶合词表 id 集（事实⑲ B1：`FUN_6f18e410`＋`FUN_6f1a1f70`）。
///
/// 按 `b" \t\r\n\",;"` 分词、逐词大小写不敏感查 [`GLUE_WORD_TABLE`]：
/// 遇首个词表外词即止环并保留已解前缀（前缀为空返 `None`），最终按无符号 32 位升序排序（勘正 F1）。
pub fn sequence_id_set(name: &str) -> Option<Vec<u32>> {
    let mut ids = Vec::new();
    for word in name.split(|c: char| matches!(c, ' ' | '\t' | '\r' | '\n' | '"' | ',' | ';')) {
        if word.is_empty() {
            continue;
        }
        let lowered = word.to_ascii_lowercase();
        let Some((_, id)) = GLUE_WORD_TABLE.iter().find(|(w, _)| *w == lowered) else {
            break;
        };
        ids.push(*id);
    }
    if ids.is_empty() {
        return None;
    }
    ids.sort_unstable();
    Some(ids)
}

/// 单序列打分（事实⑲ `FUN_6f1828e0`）：返回 `(mask, extra)`。
///
/// 请求首词 `req_ids[0]` 占最高位 `1 << (n - 1)`；未命中且 `(wid & 0x8000_0000) == 0` 计入 `extra`。
pub fn score_sequence(seq_ids: &[u32], req_ids: &[u32]) -> (u32, u32) {
    let n = req_ids.len();
    if n == 0 || n > 32 {
        return (0, 0);
    }
    let mut mask = 0u32;
    let mut extra = 0u32;
    for &wid in seq_ids {
        let mut hit = false;
        for (j, &rid) in req_ids.iter().enumerate() {
            if wid == rid {
                mask |= 1u32 << (n - 1 - j);
                hit = true;
            }
        }
        if !hit && (wid & 0x8000_0000) == 0 {
            extra = extra.saturating_add(1);
        }
    }
    (mask, extra)
}

/// 同非高位词表比较（事实⑲ `FUN_6f1818b0`）：忽略 `bit31 == 1` 修饰词，要求非高位词序列完全相等。
pub fn same_nonhi_words(a: &[u32], c: &[u32]) -> bool {
    if a.is_empty() && c.is_empty() {
        return true;
    }
    if a.is_empty() || c.is_empty() {
        return false;
    }
    let mut i = 0usize;
    while i < a.len() && i < c.len() {
        if (a[i] | c[i]) & 0x8000_0000 != 0 {
            break;
        }
        if a[i] != c[i] {
            return false;
        }
        i += 1;
    }
    if i < a.len() && (a[i] & 0x8000_0000) == 0 {
        return false;
    }
    if i < c.len() && (c[i] & 0x8000_0000) == 0 {
        return false;
    }
    true
}

/// 全表最优候选筛选（事实⑲ `FUN_6f182ce0`）：
/// `(mask, -extra)` 字典序最大化 → 主词 `req[0]` 必中门 → `exact` 精确门 → `FUN_6f1818b0` 同分异词剔除。
pub fn match_candidates(
    id_sets: &[Option<Vec<u32>>],
    request_ids: &[u32],
    exact: bool,
) -> Vec<usize> {
    let n = request_ids.len();
    if n == 0 || n > 32 {
        return Vec::new();
    }
    let top_bit = 1u32 << (n - 1);
    let full_mask = if n == 32 { u32::MAX } else { (1u32 << n) - 1 };

    let mut best_mask = 0u32;
    let mut best_extra = u32::MAX;
    let mut out: Vec<usize> = Vec::new();
    for (idx, opt) in id_sets.iter().enumerate() {
        let sids = opt.as_deref().unwrap_or(&[]);
        let (mask, extra) = score_sequence(sids, request_ids);
        if mask == best_mask && extra == best_extra {
            out.push(idx);
        } else if mask > best_mask || (mask == best_mask && extra < best_extra) {
            best_mask = mask;
            best_extra = extra;
            out.clear();
            out.push(idx);
        }
    }
    if out.is_empty() || (best_mask & top_bit) == 0 {
        return Vec::new();
    }
    if exact && (best_mask != full_mask || best_extra != 0) {
        return Vec::new();
    }
    let base = id_sets[out[0]].as_deref().unwrap_or(&[]);
    let mut k = 1usize;
    while k < out.len() {
        let cur = id_sets[out[k]].as_deref().unwrap_or(&[]);
        if same_nonhi_words(base, cur) {
            k += 1;
        } else {
            out.swap_remove(k);
        }
    }
    out
}

/// 运行时权重换算（事实⑳ `FUN_6f7852b0@0x6f785330–0x6f785367`）：
/// `weight = 1.0f / (float)pow(2.0, (double)rarity)`（`rarity = 0.0` ⇒ `1.0f`）。
pub fn rarity_to_weight(rarity: f32) -> f32 {
    let denom = 2.0_f64.powf(f64::from(rarity)) as f32;
    1.0_f32 / denom
}

/// 极端权重过滤（事实⑳ `FUN_6f1a2300`）：
/// `flag & 0x10` 仅保留最大权重候选；否则 `flag & 0x20` 仅保留最小权重候选（初值 `1.0f`）。
pub fn filter_by_weight_flag(candidates: &mut Vec<usize>, weights: &[f32], flag: u32) {
    if candidates.is_empty() || (flag & (FLAG_MAX_WEIGHT | FLAG_MIN_WEIGHT)) == 0 {
        return;
    }
    let pick_max = (flag & FLAG_MAX_WEIGHT) != 0;
    let mut target = if pick_max { 0.0_f32 } else { 1.0_f32 };
    for &c in candidates.iter().rev() {
        let w = weights[c];
        if pick_max {
            if !(target > w) {
                target = w;
            }
        } else if !(w > target) {
            target = w;
        }
    }
    let mut i = 0usize;
    while i < candidates.len() {
        let w = weights[candidates[i]];
        if w == target {
            i += 1;
        } else {
            candidates.swap_remove(i);
        }
    }
}

/// 全局精灵选序 RNG（事实⑳：`0x6fbe4044`，CRT `0x6f005600` 种子 `0x53705269` `"SpRi"`）——
/// 核＝随机表核单源 [`TableRng`]。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpriteRng {
    core: TableRng,
}

impl Default for SpriteRng {
    fn default() -> Self {
        Self::from_seed(SPRITE_RNG_SEED)
    }
}

impl SpriteRng {
    /// 按 `FUN_6f1ae7e0` 初始化 `[state0, state1]`（种子 `0x53705269` ⇒ `[0x53705269, 0x387c2070]`）。
    pub fn from_seed(seed: u32) -> Self {
        Self {
            core: TableRng::from_seed(seed),
        }
    }

    /// 以既知两字状态构造（新增接口，不改旧行为；E-0332 F1 位级向量的入态对拍面——
    /// `value`／`index_word` 同 [`Self::state`] 两字序）。
    pub fn from_state(value: u32, index_word: u32) -> Self {
        Self {
            core: TableRng::from_state(value, index_word),
        }
    }

    /// 内部 64 位状态读出（审计/对拍面）。
    pub fn state(&self) -> [u32; 2] {
        [self.core.value, self.core.index_word]
    }

    /// 步进一次产出 32 位随机数（`FUN_6f199400`）。
    pub fn next_u32(&mut self) -> u32 {
        self.core.next_u32()
    }

    /// `[0, 1)` 浮点抽样（`FUN_6f1b8600`：低 23 位尾数拼 `[1,2)` 减 `1.0f`）。
    pub fn next_unit_f32(&mut self) -> f32 {
        let bits = (self.next_u32() & 0x007f_ffff) | 0x3f80_0000;
        f32::from_bits(bits) - 1.0_f32
    }

    /// 多命中加权选序体（事实⑳ `FUN_6f1a2f40`）：
    /// 权重和 `sum` → `r ∈ [0, sum)` → 首遇严格 `weight > r` 返回，全 0 落尾候选。
    pub fn select_candidate(&mut self, candidates: &[usize], weights: &[f32]) -> Option<usize> {
        if candidates.is_empty() {
            return None;
        }
        let mut total = 0.0_f32;
        for &c in candidates {
            total += weights[c];
        }
        let mut rv = self.next_unit_f32() * total;
        let mut last = candidates[0];
        for &c in candidates {
            last = c;
            let w = weights[c];
            if w > rv {
                return Some(c);
            }
            rv -= w;
        }
        Some(last)
    }
}

/// 单条媒体序列元数据（`FUN_6f1a16d0`＋`FUN_6f7852b0` 运行时视图）。
#[derive(Debug, Clone, PartialEq)]
pub struct MediaSeqMeta {
    pub ids: Option<Vec<u32>>,
    pub weight: f32,
    pub duration_sec: f32,
    pub non_looping: bool,
}

impl MediaSeqMeta {
    /// 从已解析的 `MdlxModel` 构造逐序列元数据（ids 升序排序、weight=`2^-rarity`、时长秒）。
    pub fn from_model(model: &MdlxModel) -> Vec<Self> {
        model
            .sequences
            .iter()
            .map(|s| Self {
                ids: sequence_id_set(&s.name),
                weight: rarity_to_weight(s.rarity),
                duration_sec: s.interval.1.saturating_sub(s.interval.0) as f32 / 1000.0,
                non_looping: s.non_looping != 0,
            })
            .collect()
    }
}

/// 一条环记录（事实⑭/㉑布局）：`flags`（含 `0x0fc0` 与 `0x1000000` 滞留标）、
/// `first_id`（+4＝槽 8 通知值）、候选媒体序列号列表。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeqRequestRecord {
    pub flags: u32,
    pub first_id: u32,
    pub candidates: Vec<usize>,
}

/// 一次序列请求的提交结果（消除 `Ambiguous` 占位，事实⑳㉑）。
#[derive(Debug, Clone, PartialEq)]
pub enum SubmitOutcome {
    /// 零匹配：队列不变（返回时长 0.0）。
    NoMatch,
    /// 替换或入队已受理（或循环旧队尾下 `flag=1` 拒入）：返回首候选时长（秒）。
    Submitted {
        flag: u32,
        first_id: u32,
        first_candidate: usize,
        duration_sec: f32,
        enqueued: bool,
    },
}

/// 队尾推进体 `FUN_6f183970` 的结束结果（事实㉑）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueueEndOutcome {
    /// 队列空：无操作。
    Empty,
    /// 非循环 `depth > 1`：已弹出旧队头并置 `active_seq = None`（待下帧初始化新队头）。
    Advanced,
    /// 非循环 `depth <= 1`：不弹空队列，队头 flags 置位 `0x1000000` 滞留标，保持当前序列。
    CompletedHold,
    /// 循环序列（`non_looping == false`）：不弹队列，置 `active_seq = None`（待下帧重抽）。
    LoopReselect,
}

/// 胶合序列记录队列（事实⑭⑮⑳㉑：`FUN_6f186590`／`FUN_6f183a30`／`FUN_6f183970`）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SequenceQueue {
    records: Vec<SeqRequestRecord>,
    /// 当前活动媒体序列号；`None` 对应引擎 `sw == 0xfffe`（待初始化态）。
    active_seq: Option<usize>,
}

impl SequenceQueue {
    pub fn new() -> Self {
        Self::default()
    }

    /// 提交一次序列请求（`FUN_6f186590` 完整语义，事实⑲⑳㉑）。
    pub fn submit(
        &mut self,
        request_ids: &[u32],
        flag: u32,
        meta: &[MediaSeqMeta],
        _rng: &mut SpriteRng,
    ) -> SubmitOutcome {
        let clean_flag = flag & 0x00ff_ffff;
        let first_id = request_ids.first().copied().unwrap_or(0);
        // 0x6f1865b5..0x6f1865f4：查旧队尾记录首候选是否循环（!non_looping）。
        let old_tail_looping = self
            .records
            .last()
            .and_then(|r| r.candidates.first().copied())
            .and_then(|idx| meta.get(idx))
            .is_some_and(|m| !m.non_looping);
        // 0x6f1865f7..0x6f186622：查旧队头是否带 0x1000000 滞留标。
        let old_head_held = self
            .records
            .first()
            .is_some_and(|r| (r.flags & RECORD_FLAG_COMPLETED_HOLD) != 0);

        let id_sets: Vec<Option<Vec<u32>>> = meta.iter().map(|m| m.ids.clone()).collect();
        let mut cands = match_candidates(&id_sets, request_ids, (clean_flag & FLAG_EXACT) != 0);
        if cands.is_empty() {
            return SubmitOutcome::NoMatch;
        }
        if (clean_flag & (FLAG_MAX_WEIGHT | FLAG_MIN_WEIGHT)) != 0 {
            let weights: Vec<f32> = meta.iter().map(|m| m.weight).collect();
            filter_by_weight_flag(&mut cands, &weights, clean_flag);
            if cands.is_empty() {
                return SubmitOutcome::NoMatch;
            }
        }
        // 0x6f1866fc..0x6f186719：请求返回值恒取首候选 out_vec[0] 时长。
        let first_candidate = cands[0];
        let duration_sec = meta
            .get(first_candidate)
            .map(|m| m.duration_sec)
            .unwrap_or(0.0);

        let record = SeqRequestRecord {
            flags: clean_flag & RECORD_FLAG_MASK,
            first_id,
            candidates: cands,
        };

        let mut enqueued = true;
        if (clean_flag & 3) == FLAG_REPLACE {
            // 替换当前记录（栈深→1，sw=0xfffe）。
            self.records.clear();
            self.records.push(record);
            self.active_seq = None;
        } else {
            // 入队（flag & 3 != 0）。
            self.records.push(record);
            if old_head_held {
                // 0x6f186723..0x6f186752：旧队头带 0x1000000 滞留标 → 弹旧队头并置 sw=0xfffe。
                self.records.remove(0);
                self.active_seq = None;
            }
            if old_tail_looping && (clean_flag & FLAG_FORCE_LOOP_ENQUEUE) == 0 {
                // 0x6f186758..0x6f18676e：旧队尾为循环且未置 bit1 → 弹掉刚入队的新记录（拒入）。
                self.records.pop();
                enqueued = false;
            }
        }

        SubmitOutcome::Submitted {
            flag: clean_flag,
            first_id,
            first_candidate,
            duration_sec,
            enqueued,
        }
    }

    /// 绘制侧序列初始化（`FUN_6f183a30`）：若 `active_seq` 为 `None`（`0xfffe`）且队非空，
    /// 经 `FUN_6f1a2f40` 从队头候选按权重抽取写入 `active_seq`。
    pub fn resolve_active(&mut self, meta: &[MediaSeqMeta], rng: &mut SpriteRng) -> Option<usize> {
        if let Some(seq) = self.active_seq {
            return Some(seq);
        }
        let head = self.records.first()?;
        let weights: Vec<f32> = meta.iter().map(|m| m.weight).collect();
        let chosen = rng.select_candidate(&head.candidates, &weights)?;
        self.active_seq = Some(chosen);
        Some(chosen)
    }

    /// 当前活动媒体序列号（`None` 对应 `0xfffe` 待初始化态）。
    pub fn active_seq(&self) -> Option<usize> {
        self.active_seq
    }

    /// 队头当前序列号（若已初始化则返回活动号，否则回退首候选）。
    pub fn head(&self) -> Option<usize> {
        self.active_seq.or_else(|| {
            self.records
                .first()
                .and_then(|r| r.candidates.first().copied())
        })
    }

    /// 队列深（记录条数）。
    pub fn depth(&self) -> usize {
        self.records.len()
    }

    /// 环记录带。
    pub fn records(&self) -> &[SeqRequestRecord] {
        &self.records
    }

    /// 队头播完推进（事实㉑ `FUN_6f183970`）。
    pub fn on_sequence_ended(&mut self, meta: &[MediaSeqMeta]) -> QueueEndOutcome {
        let Some((cur_idx, head_flags)) = self.records.first().map(|h| {
            (
                self.active_seq
                    .or_else(|| h.candidates.first().copied())
                    .unwrap_or(0),
                h.flags,
            )
        }) else {
            return QueueEndOutcome::Empty;
        };
        let non_looping =
            meta.get(cur_idx).map(|m| m.non_looping).unwrap_or(true) && (head_flags & 0x400) == 0;
        if non_looping {
            if self.records.len() > 1 {
                self.records.remove(0);
                self.active_seq = None;
                QueueEndOutcome::Advanced
            } else {
                self.records[0].flags |= RECORD_FLAG_COMPLETED_HOLD;
                QueueEndOutcome::CompletedHold
            }
        } else {
            self.active_seq = None;
            QueueEndOutcome::LoopReselect
        }
    }
}
