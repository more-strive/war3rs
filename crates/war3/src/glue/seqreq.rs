//! 胶合层序列请求／队列原语（E-0306 原文＋增补节＋增补二「全非联机屏角层序列编排消费契约（定稿）」第 1 条，
//! 2026-12-01 菜单写码窗 M12；纯消费零新取证）。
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

/// 全局 RNG 查表 `Game.dll@0x6f964e48`（64 × u32 = 256 B，sha256 `ab809fa1…129f` 机械直提）。
pub const SPRITE_RNG_TABLE: [u32; 64] = [
    0x9927_148e,
    0x08c7_aafd,
    0x1f3e_e6d5,
    0xda55_bbf6,
    0x6a4a_a075,
    0xff97_bde8,
    0x9fbc_9bde,
    0x46a1_8a81,
    0x63e3_0b6e,
    0x5d6c_7a76,
    0xca69_d388,
    0x25b9_47c3,
    0x3fa2_ab83,
    0xba7c_41a6,
    0x0195_ace5,
    0xc109_cf7e,
    0x7170_62d9,
    0x0205_db8d,
    0x54ef_8724,
    0x3037_d4c6,
    0x7bcb_1bd0,
    0xecd8_e4b8,
    0xdcad_ce49,
    0xc494_a913,
    0x0dae_398f,
    0x0edd_5218,
    0x85f5_fa78,
    0x6daf_d258,
    0x3b53_b2a4,
    0xbe50_a551,
    0x11f4_2dfc,
    0xf116_9848,
    0x663d_df86,
    0x2f2e_445e,
    0x176b_0736,
    0xb64c_298b,
    0xe75f_89e2,
    0xe121_a7cd,
    0xed65_c94d,
    0x239c_eefe,
    0x04b7_7d33,
    0x402a_9a9e,
    0xf35b_10b3,
    0x921c_7782,
    0x571e_4e20,
    0x8c06_7222,
    0xfb73_2c67,
    0xbf0a_c259,
    0x0cf9_5c79,
    0x6812_1a28,
    0x4219_3474,
    0xf884_c0b1,
    0x9d15_f038,
    0x6f3a_f260,
    0x91eb_90b4,
    0x6135_7f1d,
    0x5603_325a,
    0x932b_c5a3,
    0x434b_0f80,
    0x3ce0_a8f7,
    0x2664_d196,
    0x4fcc_45d7,
    0xb5e9_b0c8,
    0xea31_d600,
];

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

/// 全局精灵选序 RNG（事实⑳：`0x6fbe4044`，CRT `0x6f005600` 种子 `0x53705269` `"SpRi"`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpriteRng {
    state: [u32; 2],
}

impl Default for SpriteRng {
    fn default() -> Self {
        Self::from_seed(SPRITE_RNG_SEED)
    }
}

impl SpriteRng {
    /// 按 `FUN_6f1ae7e0` 初始化 `[state0, state1]`（种子 `0x53705269` ⇒ `[0x53705269, 0x387c2070]`）。
    pub fn from_seed(seed: u32) -> Self {
        let c_esi = seed % 0x3b;
        let c_ecx = seed % 0x3d;
        let c_mid = seed % 0x35;
        let q4 = (((0xae4c_415du64 * u64::from(seed)) >> 32) >> 5) as u32;
        let a4 = q4.wrapping_mul(17).wrapping_add(seed);
        let s1 = (c_esi << 10) | (c_ecx << 2) | (c_mid << 18) | (a4 << 26);
        Self { state: [seed, s1] }
    }

    /// 内部 64 位状态读出（审计/对拍面）。
    pub fn state(&self) -> [u32; 2] {
        self.state
    }

    fn read_table_u32(byte_off: u32) -> u32 {
        let idx = (byte_off as usize) >> 2;
        let rem = (byte_off as usize) & 3;
        if rem == 0 {
            return SPRITE_RNG_TABLE[idx & 63];
        }
        let lo = SPRITE_RNG_TABLE[idx & 63].to_le_bytes();
        let hi = SPRITE_RNG_TABLE[(idx + 1) & 63].to_le_bytes();
        let mut buf = [0u8; 4];
        for k in 0..4 {
            let p = rem + k;
            buf[k] = if p < 4 { lo[p] } else { hi[p - 4] };
        }
        u32::from_le_bytes(buf)
    }

    /// 步进一次产出 32 位随机数（`FUN_6f199400`）。
    pub fn next_u32(&mut self) -> u32 {
        let v = self.state[1];
        let mut ecx = (v >> 24) & 0xff;
        let mut edx = (v >> 16) & 0xff;
        let mut esi = (v >> 8) & 0xff;
        let mut edi = v & 0xff;
        ecx = ecx
            .wrapping_sub(4)
            .wrapping_add(if ecx < 4 { 0xbc } else { 0 });
        edx = edx
            .wrapping_sub(0x0c)
            .wrapping_add(if edx < 0x0c { 0xd4 } else { 0 });
        esi = esi
            .wrapping_sub(0x18)
            .wrapping_add(if esi < 0x18 { 0xec } else { 0 });
        edi = edi
            .wrapping_sub(0x1c)
            .wrapping_add(if edi < 0x1c { 0xf4 } else { 0 });
        let mix = Self::read_table_u32(esi).rotate_left(3)
            ^ Self::read_table_u32(edx).rotate_left(2)
            ^ Self::read_table_u32(edi)
            ^ Self::read_table_u32(ecx).rotate_left(1);
        self.state[0] = self.state[0].wrapping_add(mix);
        self.state[1] = (ecx << 24) | (edx << 16) | (esi << 8) | edi;
        self.state[0]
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
