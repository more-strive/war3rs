//! 选择提交原语 FUN_6f373c00 逐句模型（E-0335 INPUT-EV3 Q5 消费，2026-12-07
//! INPUT-W3；纯核——控制流与预算 0xc 消费点逐句转录；引擎谓词与 TRefCnt＝
//! 显式输入，不冒充对象域）。
//!
//! # 证据链（INPUT-EV3 Q5；dump 全文转录＋static 摘要 Q5 节 12 断言）
//!
//! - dump＝`evidence/parsers/_dump/e0260/0x6f373c00.c`（465 行；签名
//!   `(slot, snap{+0 cap,+1 count,+2 arr,+3 gran}, pByte 结果, pFlag, 预算,
//!   pFlag2, arg7, arg8, arg9)`）；上游原初记事＝E-0262 事实③「12-现数多选
//!   预算」对合（调用方传预算、pByte==3 路强制 0xc）。
//! - **门族旗域记法注记**：dump `piVar5[0x92]` 为 `int*` 索引＝字节 +0x248；
//!   e0335.md 转述「[unit+0x92]&0x200」记法歧义（同档混合 [+0x20] 字节记法
//!   与 [obj+8] dword 槽记法）。模型谓词＝显式输入布尔（[`MemberFacts`]），
//!   不落字节偏移；换算核归取证窗。
//! - **'lga+' 门站**＝0x6f373c7f（`81 78 0C 6C 67 61 2B`＝`cmp dword [eax+0xc],
//!   'lga+'`；权威面＝探针源 `probe_e0335c_input_ev3_static.py` L200
//!   `bytes_at(0x6F373C7F, 7)` 真字节读取（107/107 自检含此断言）＋
//!   e0335.md 增补节原文同值——static 摘要行 L78 标签「0x6f373c7e」为
//!   标签笔误（bytes_at 实参为准），登记注记）。
//! - **路 2/路 3 无缓冲写入**＝dump 直读（聚集对 `FUN_6f24a530`+`FUN_6f1bde60`
//!   调用、收集缓冲 local_40 不涨）→预算点 `min(预算,0)=0`、快照输出空——
//!   控制流如实承载，业务语义不解读（dump 参数显示不全＝Ghidra 推断签名
//!   不准在档先例，两抽象「收集三体/聚集对」承载）。
//! - **大环两形差异**（dump L178/L237 分形）：==0 形遍 1＝owner 直比＋门族
//!   全零门；≠0 形遍 1＝仅 owner 直比；==0 形遍 2＝FUN_6f651540＋门族全零门；
//!   ≠0 形遍 2＝仅 FUN_6f651540＋逐员容量保障（`FUN_6f1bf980` gran→补至
//!   倍数→`FUN_6f1c8d30`；站 0x6f373dfc/0x6f37414e 恰 2）。
//! - **kind 写序**：初写（步 4）＝`(pFlag∧slot_query)?1:3`；路 1 收尾覆写
//!   ＝`(pFlag∧primary_valid)?1:3`；路 2/路 3 尾写＝`pFlag?1:3`（dump L346，
//!   不考虑 slot_query）；大环形 A 覆写门＝`primary_valid ∨ (arg9==0 ∧
//!   container_subflag) → 3`（dump L179）；大环形 B/零路不覆写（零路尾写 3，
//!   dump L395）。
//!
//! # 边界（未证不实现）
//!
//! - `FUN_6f1cb860(min)`＝提交数原语（站 0x6f374359 恰 1；体内业务未逐）——
//!   模型只记录 submitted 值。
//! - 换持「出参容器旧值」段（dump L142-154）＝容器对象未在模型域（宿主
//!   TRefCnt 回调面承载净效果；容器旧值换持序＝审计注记）。
//! - FUN_6f272370/380 计数体、FUN_6f037350 句柄解析、FUN_6f651540 slot 查询、
//!   FUN_6f66e460/ea60 门体、FUN_6f1ccf30 owner 判定＝引擎侧体未逐（本档
//!   dump 只见调用站）——读数全为显式输入。
//! - gran 读数（`FUN_6f1bf980` 返回）＝调用方投影 [`CommitInputs::gran`]；
//!   gran==0（未查询读数）时模型不对齐（`1%0` 语义未证＝登记）。

use super::selection::{COMMIT_KIND_FORCE_BUDGET, SEL_BUDGET};

// ─────────────────────────
// 锚（static 摘要 Q5 节机械行；测试逐项对拍）
// ─────────────────────────

/// 'lga+' 门站（0x6f373c7f `81 78 0C 6C 67 61 2B`；探针 bytes_at 实参＋
/// 档面原文同值——摘要行标签 0x6f373c7e 为笔误，模块头注记）。
pub const LGA_GATE_SITE: u32 = 0x6f37_3c7f;
/// `'lga+'` 容器旗（`[obj+0xc]==0x2b61676c`；dump L65）。
pub const LGA_TAG: u32 = 0x2b61_676c;
/// `[obj+0x20]==0` 门站（0x6f373c94 `83 7A 20 00`）。
pub const PRIMARY_ZERO_GATE_SITE: u32 = 0x6f37_3c94;
/// 门族体 VA（`FUN_6f66e460`/`FUN_6f66ea60`；体内恰 5 站各自清单见测试）。
pub const FN_GATE_A: u32 = 0x6f66_e460;
pub const FN_GATE_B: u32 = 0x6f66_ea60;
/// slot 查询体（`FUN_6f651540`；体内恰 6 站）。
pub const FN_SLOT_QUERY: u32 = 0x6f65_1540;
/// 容量粒度查询体（`FUN_6f1bf980`；站 0x6f373dfc/0x6f37414e）。
pub const FN_GRAN_QUERY: u32 = 0x6f1b_f980;
/// 容量保障体（`FUN_6f1c8d30`；站 0x6f373e1b/0x6f374167）。
pub const FN_CAPACITY_ENSURE: u32 = 0x6f1c_8d30;
/// 提交数原语（`FUN_6f1cb860`；站 0x6f374359 恰 1）。
pub const FN_SUBMIT_COUNT: u32 = 0x6f1c_b860;
/// 收集三体（出参容器→`FUN_6f667470`→`[vt+0x1c]`→`FUN_6f02fbf0`）。
pub const FN_COLLECT_OUT: u32 = 0x6f24_a530;
pub const FN_COLLECT_MID: u32 = 0x6f66_7470;
pub const FN_COLLECT_TAIL: u32 = 0x6f02_fbf0;
/// 聚集对第二体（`FUN_6f1bde60`＝同组聚集）。
pub const FN_AGGREGATE: u32 = 0x6f1b_de60;
/// 预算点站族（`cmp byte [ecx],3`→`mov edx,0xc`→`cmove`→`cmovl`→提交）。
pub const BUDGET_CMP_SITE: u32 = 0x6f37_433f;
pub const BUDGET_MOV_SITE: u32 = 0x6f37_4342;
pub const BUDGET_CMOVE_SITE: u32 = 0x6f37_434d;
pub const BUDGET_CMOVL_SITE: u32 = 0x6f37_4352;
pub const BUDGET_SUBMIT_SITE: u32 = 0x6f37_4359;

// ─────────────────────────
// 显式输入面
// ─────────────────────────

/// 快照成员判定事实（宿主显式输入；成员序＝快照 arr 序——引擎逐成员谓词
/// 的读数投影，偏移不落产品域见模块头注记）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MemberFacts {
    /// 预扫环 owner 匹配：`FUN_6f1ccf30(vt+0xec(slot), slot)≠0`。
    pub owner_match: bool,
    /// 大环形 B 遍 1 直比：`vt+0xec(slot)==slot`（无 FUN_6f1ccf30 包装）。
    pub owner_slot_eq: bool,
    /// 门族任一命中：`FUN_6f66e460(1)≠0 ∨ FUN_6f66ea60(1)≠0 ∨ 旗域&0x200≠0`。
    pub gate_hit: bool,
    /// 子群旗：`[m+0x20]&0x4000≠0`（路 3 环与预扫旗计数共用）。
    pub subflag_4000: bool,
    /// 同键/同组域相等：`[m+0x30]==主[+0x30]`（路 1 dword 槽 [0xc] 与路 2
    /// 字节 +0x30 系 dump 两记法同址）。
    pub key_eq_primary: bool,
    /// 收集三体尾判：`FUN_6f02fbf0()≠0`（collect 路的收集有效性；false→
    /// 收集对象=0＝空）。
    pub valid_after_check: bool,
}

/// 带判定的快照成员（arr 序一项）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommitMember {
    /// 对象 id（引擎=CUnit 指针；模型不透明承载）。
    pub id: u32,
    pub facts: MemberFacts,
}

/// 槽侧读数（FUN_6f272370/380 计数与句柄解析 FUN_6f037350 的投影；
/// pflag2 只选计数体——模型只承载读数）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SlotValidBits {
    /// 主对象有效位（local_1c）：句柄解析≠0 ∧ 'lga+' 门 ∧ `[+0x20]==0` ∧
    /// 门族任一。
    pub primary_valid: bool,
    /// slot 查询位（local_2c）：容器在 ∧ `FUN_6f651540(slot)≠0`。
    pub slot_query: bool,
    /// 容器子群旗（local_30）：`[容器+0x20]&0x4000`。
    pub container_subflag: bool,
    /// 句柄解析主对象（local_24 读数投影；路 1 pflag∧primary_valid 换用，
    /// 否则=arr[0]）。
    pub primary_obj: u32,
    /// 主对象收集三体尾判（路 1 collect 段 `FUN_6f02fbf0()≠0`）。
    pub primary_check: bool,
}

/// TRefCnt 回调面（显式承载——快照旧 arr 逐项释放/收集 retain；本地缓冲
/// 释放段＝引擎侧对称操作，模型按 collected 终值对拍承载；
/// [`super::ability_button::KeyTableRefs`] 先例同形）。
pub trait CommitRefs {
    fn retain(&mut self, obj: u32);
    fn release(&mut self, obj: u32);
}

/// 提交输入（dump 九参的产品面投影；arg7/8/9＝dump L160/L178/L176 直比）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommitInputs<'a> {
    pub slot: u32,
    pub members: &'a [CommitMember],
    pub valid: SlotValidBits,
    /// param_4≠0。
    pub pflag: bool,
    /// param_6≠0（选 FUN_6f272380，否则 FUN_6f272370——计数体选择已折叠进
    /// [`SlotValidBits`] 读数）。
    pub pflag2: bool,
    /// param_7≠0（路 1 其余环旁路门）。
    pub arg7: bool,
    /// param_8≠0（大环形 B 判）。
    pub arg8: bool,
    /// param_9≠0（大环入口旁路）。
    pub arg9: bool,
    /// param_5 调用方预算。
    pub budget: u32,
    /// gran 查询读数（`FUN_6f1bf980` 返回；0=未查询读数）。
    pub gran: u32,
}

/// 提交路径（dump 分支结构面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitPath {
    /// owner 匹配数==门通数（路 1）。
    GateMatchAll,
    /// owner 匹配数==子群旗数（路 2；无缓冲写入）。
    SubflagMatchAll,
    /// 门通≠0 ∧ 旗数≠0 ∧ owner==门通+旗数（路 3；无缓冲写入）。
    DisjointSum,
    /// 大环两遍（param_9≠0 或全不匹配）；`param8_zero`=形 A。
    BroadSweep { param8_zero: bool },
    /// owner 匹配数==0：容量保障＋首成员收集（kind=3）。
    FirstMember,
}

/// 提交裁决输出。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitReport {
    /// `*param_3` 终值（1/3）。
    pub kind_byte: u8,
    /// 预算点 cmove 后预算（pByte==3→[`SEL_BUDGET`]）。
    pub budget_effective: u32,
    /// `FUN_6f1cb860` 实参＝min(预算, 收集数)。
    pub submitted: u32,
    /// 收集缓冲序（collect 路写入；空=聚集路〔路 2/3〕）。
    pub collected: Vec<u32>,
    /// 聚集对调用对象序（FUN_6f24a530+FUN_6f1bde60；审计面）。
    pub aggregated: Vec<u32>,
    /// 大环遍 1 就地清空的快照槽（释放置 0 序）。
    pub cleared_slots: Vec<u32>,
    /// 容量保障调用序（`FUN_6f1bf980`/`FUN_6f1c8d30` 事件审计）。
    pub capacity_events: Vec<u32>,
    /// 快照输出四槽（arr=收集序前 submitted 项）。
    pub out: CommitSnapshot,
    pub path: CommitPath,
}

/// 快照输出（dump L422-444 四槽 {cap,count,arr,gran}）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommitSnapshot {
    pub cap: u32,
    pub count: u32,
    pub arr: Vec<u32>,
    pub gran: u32,
}

// ─────────────────────────
// 逐句模型
// ─────────────────────────

/// 容量保障两体（dump L352-358 零路 / L266-276 大环形 B 遍 2 同形）：
/// `FUN_6f1bf980(需要量)`=gran 读数→`需要量 % gran≠0 → 补至倍数`→
/// `FUN_6f1c8d30(容量)`。返回保障量；gran==0（未查询读数）时返回原值
/// （`%0` 语义未证＝登记）。
pub fn ensure_capacity(need: u32, gran: u32, events: &mut Vec<u32>) -> u32 {
    events.push(FN_GRAN_QUERY);
    let mut cap = need;
    if gran != 0 && need % gran != 0 {
        cap = need + (gran - need % gran);
    }
    events.push(FN_CAPACITY_ENSURE);
    cap
}

/// 提交原语逐句（体地址＝[`super::selection::FN_SELECTION_COMMIT`] 同址
/// 单一源）。`None`＝count==0 早退（dump L43-45：不写 pByte 直接返回）。
pub fn commit(inputs: &CommitInputs, refs: &mut dyn CommitRefs) -> Option<CommitReport> {
    let count = inputs.members.len() as u32;
    if count == 0 {
        return None; // 步 1：snap.count==0 → return（无 kind 写）
    }
    let v = inputs.valid;
    let mut kind = if inputs.pflag && v.slot_query {
        1u8
    } else {
        3u8
    }; // 步 4 初写
       // 步 3 预扫环：owner 匹配 → 门族命中→门通计数，否则旗位→旗计数。
    let mut gate_count = 0u32;
    let mut subflag_count = 0u32;
    let mut owner_count = 0u32;
    for m in inputs.members {
        if m.facts.owner_match {
            owner_count += 1;
            if m.facts.gate_hit {
                gate_count += 1;
            } else if m.facts.subflag_4000 {
                subflag_count += 1;
            }
        }
    }
    let mut st = SweepState {
        collected: Vec::new(),
        aggregated: Vec::new(),
        cleared_slots: Vec::new(),
        capacity_events: Vec::new(),
        gran: inputs.gran,
        path: CommitPath::FirstMember,
    };
    // 主对象选择（路 1）：pflag≠0 ∧ primary_valid → 句柄解析对象，否则 arr[0]。
    let primary = if inputs.pflag && v.primary_valid {
        v.primary_obj
    } else {
        inputs.members[0].id
    };

    if owner_count != 0 {
        if owner_count == gate_count {
            // 路 1（dump L124-173）：主对象收集三体→换持→其余环聚集。
            let chosen = if v.primary_check { primary } else { 0 };
            if chosen != 0 {
                st.collected.push(chosen);
                refs.retain(chosen);
            }
            for m in inputs.members {
                if m.id == 0 || m.id == primary {
                    continue;
                }
                // 其余环条件：arg7≠0 ∨ (slot 查询≠0 ∧ 门族≠0 ∧ 同键域相等)。
                let take =
                    inputs.arg7 || (v.slot_query && m.facts.gate_hit && m.facts.key_eq_primary);
                if take {
                    st.aggregated.push(m.id);
                }
            }
            // 收尾覆写：pflag≠0 ∧ primary_valid≠0 → 1，否则 3（dump L170）。
            kind = if inputs.pflag && v.primary_valid {
                1
            } else {
                3
            };
            st.path = CommitPath::GateMatchAll;
            return Some(finish(inputs, refs, kind, st));
        }
        if inputs.arg9 {
            // 大环（旁路入口，dump L176）。
            broad_sweep(inputs, refs, v, &mut st, &mut kind);
            st.path = CommitPath::BroadSweep {
                param8_zero: !inputs.arg8,
            };
            return Some(finish(inputs, refs, kind, st));
        }
        if owner_count == subflag_count {
            // 路 2（dump L311-330）：首成员聚集＋同组环聚集；无缓冲写入。
            let first = inputs.members[0].id;
            st.aggregated.push(first);
            for m in inputs.members {
                if m.id == 0 || m.id == first {
                    continue;
                }
                let take = v.slot_query && m.facts.subflag_4000 && m.facts.key_eq_primary;
                if take {
                    st.aggregated.push(m.id);
                }
            }
            kind = if inputs.pflag { 1 } else { 3 }; // dump L346
            st.path = CommitPath::SubflagMatchAll;
            return Some(finish(inputs, refs, kind, st));
        }
        if gate_count != 0 && subflag_count != 0 && owner_count == gate_count + subflag_count {
            // 路 3（dump L332-345）：旗位环聚集；无缓冲写入。
            for m in inputs.members {
                let take = m.id != 0 && v.slot_query && m.facts.subflag_4000;
                if take {
                    st.aggregated.push(m.id);
                }
            }
            kind = if inputs.pflag { 1 } else { 3 };
            st.path = CommitPath::DisjointSum;
            return Some(finish(inputs, refs, kind, st));
        }
        // 全不匹配 → 大环（dump L332 goto）。
        broad_sweep(inputs, refs, v, &mut st, &mut kind);
        st.path = CommitPath::BroadSweep {
            param8_zero: !inputs.arg8,
        };
        return Some(finish(inputs, refs, kind, st));
    }
    // 零路（dump L351-395）：容量保障（FUN_6f1bf980(1)→gran→补→FUN_6f1c8d30）
    // ＋首成员收集三体＋kind=3。
    let _ = ensure_capacity(1, st.gran, &mut st.capacity_events);
    let first = inputs.members[0];
    let chosen = if first.facts.valid_after_check {
        first.id
    } else {
        0
    };
    if chosen != 0 {
        st.collected.push(chosen);
        refs.retain(chosen);
    }
    st.path = CommitPath::FirstMember;
    Some(finish(inputs, refs, 3, st))
}

/// 大环内部积累面。
struct SweepState {
    collected: Vec<u32>,
    aggregated: Vec<u32>,
    cleared_slots: Vec<u32>,
    capacity_events: Vec<u32>,
    gran: u32,
    path: CommitPath,
}

impl Default for SweepState {
    fn default() -> Self {
        SweepState {
            collected: Vec::new(),
            aggregated: Vec::new(),
            cleared_slots: Vec::new(),
            capacity_events: Vec::new(),
            gran: 0,
            path: CommitPath::FirstMember,
        }
    }
}

/// 大环两遍（dump LAB_6f3740a2；形 A=param_8==0 / 形 B=param_8≠0；kind 覆写
/// 门仅形 A——`primary_valid ∨ (arg9==0 ∧ container_subflag) → 3`）。
fn broad_sweep(
    inputs: &CommitInputs,
    refs: &mut dyn CommitRefs,
    v: SlotValidBits,
    st: &mut SweepState,
    kind: &mut u8,
) {
    if !inputs.arg8 {
        // 形 A（dump L178-235）。
        if v.primary_valid || (!inputs.arg9 && v.container_subflag) {
            *kind = 3;
        }
        // 遍 1：owner 直比 ∧ 门族全零 → 聚集＋快照槽释放置 0。
        for m in inputs.members {
            if m.id != 0 && m.facts.owner_slot_eq && !m.facts.gate_hit {
                st.aggregated.push(m.id);
                refs.release(m.id);
                st.cleared_slots.push(m.id);
            }
        }
        // 遍 2：slot 查询≠0 ∧ 门族全零 ∧ 收集三体有效 → 换持入缓冲。
        if v.slot_query {
            for m in inputs.members {
                if m.id != 0 && !m.facts.gate_hit && m.facts.valid_after_check {
                    st.collected.push(m.id);
                    refs.retain(m.id);
                }
            }
        }
    } else {
        // 形 B（dump L237-307）：遍 1 仅 owner 直比；遍 2 仅 slot 查询＋逐员
        // 容量保障（FUN_6f1bf980(需要量)→gran→补至倍数→FUN_6f1c8d30）。
        for m in inputs.members {
            if m.id != 0 && m.facts.owner_slot_eq {
                st.aggregated.push(m.id);
                refs.release(m.id);
                st.cleared_slots.push(m.id);
            }
        }
        if v.slot_query {
            for m in inputs.members {
                if m.id != 0 && m.facts.valid_after_check {
                    let need = st.collected.len() as u32 + 1;
                    let _ = ensure_capacity(need, st.gran, &mut st.capacity_events);
                    st.collected.push(m.id);
                    refs.retain(m.id);
                }
            }
        }
    }
}

/// 预算点＋快照输出（dump LAB_6f37433f..L461）。
fn finish(
    inputs: &CommitInputs,
    refs: &mut dyn CommitRefs,
    kind: u8,
    st: SweepState,
) -> CommitReport {
    // 步 8 预算 0xc 消费点：pByte==3 → 预算:=0xc（cmove）；submitted=min（cmovl）。
    let budget_effective = if kind == COMMIT_KIND_FORCE_BUDGET {
        SEL_BUDGET
    } else {
        inputs.budget
    };
    let submitted = budget_effective.min(st.collected.len() as u32);
    // 步 9 快照输出：旧 arr 逐项释放→cap 槽=submitted→重分配→逐项 retain
    // 拷贝→count 槽→gran 槽=local_38。
    for m in inputs.members {
        if m.id != 0 {
            refs.release(m.id);
        }
    }
    let arr: Vec<u32> = st.collected[..submitted as usize].to_vec();
    for a in &arr {
        refs.retain(*a);
    }
    CommitReport {
        kind_byte: kind,
        budget_effective,
        submitted,
        collected: st.collected,
        aggregated: st.aggregated,
        cleared_slots: st.cleared_slots,
        capacity_events: st.capacity_events,
        out: CommitSnapshot {
            cap: submitted,
            count: submitted,
            arr,
            gran: st.gran,
        },
        path: st.path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Tally {
        retained: Vec<u32>,
        released: Vec<u32>,
    }
    impl CommitRefs for Tally {
        fn retain(&mut self, obj: u32) {
            self.retained.push(obj);
        }
        fn release(&mut self, obj: u32) {
            self.released.push(obj);
        }
    }

    fn m(id: u32, f: MemberFacts) -> CommitMember {
        CommitMember { id, facts: f }
    }

    /// 全门族命中成员（owner 匹配＋收集有效）。
    fn f_gate() -> MemberFacts {
        MemberFacts {
            owner_match: true,
            gate_hit: true,
            valid_after_check: true,
            ..MemberFacts::default()
        }
    }

    fn base<'a>(members: &'a [CommitMember]) -> CommitInputs<'a> {
        CommitInputs {
            slot: 0,
            members,
            valid: SlotValidBits::default(),
            pflag: false,
            pflag2: false,
            arg7: false,
            arg8: false,
            arg9: false,
            budget: 0,
            gran: 0,
        }
    }

    /// 形状级：早退 None；零路 kind=3、预算强制 0xc、收集首成员。
    #[test]
    fn commit_shape_early_and_first_member() {
        let mut t = Tally::default();
        let empty = base(&[]);
        assert!(commit(&empty, &mut t).is_none(), "count==0 → None");
        // 零路：owner_count==0（全不 owner 匹配）→首成员收集三体。
        let solo = [m(
            7,
            MemberFacts {
                valid_after_check: true,
                ..MemberFacts::default()
            },
        )];
        let inp = CommitInputs {
            budget: 4,
            ..base(&solo)
        };
        let r = commit(&inp, &mut t).expect("非早退");
        assert_eq!(r.path, CommitPath::FirstMember);
        assert_eq!(r.kind_byte, 3, "零路尾写 3（dump L395）");
        assert_eq!(r.budget_effective, SEL_BUDGET, "kind==3 → 预算强制 0xc");
        assert_eq!(r.collected, vec![7]);
        assert_eq!(r.submitted, 1, "min(0xc, 收集数 1)");
        assert_eq!(r.out.arr, vec![7]);
        // retain 两次＝两个持有点的如实投影：收集换持（本地缓冲）＋快照
        // 输出逐项 +1（dump L434-437）；本地缓冲释放段＝引擎侧对称操作
        // （净效果＝快照 arr 持有 1）。
        assert_eq!(t.retained, vec![7, 7]);
        assert_eq!(t.released, vec![7], "旧 arr 逐项释放");
        assert_eq!(
            r.capacity_events,
            vec![FN_GRAN_QUERY, FN_CAPACITY_ENSURE],
            "零路容量保障两体调用序"
        );
    }

    /// 形状级：路 1（owner==门通）kind=1、预算透传、聚集环 arg7 旁路。
    #[test]
    fn commit_shape_gate_match_all() {
        let mut t = Tally::default();
        let members = [
            m(1, f_gate()),
            m(2, f_gate()),
            m(
                3,
                MemberFacts {
                    owner_match: false,
                    ..f_gate()
                },
            ),
        ];
        let inp = CommitInputs {
            valid: SlotValidBits {
                primary_valid: true,
                slot_query: true,
                primary_obj: 1,
                primary_check: true,
                ..SlotValidBits::default()
            },
            pflag: true,
            budget: 8,
            arg7: true,
            ..base(&members)
        };
        let r = commit(&inp, &mut t).expect("非早退");
        assert_eq!(r.path, CommitPath::GateMatchAll);
        assert_eq!(r.kind_byte, 1, "pflag∧primary_valid → 1");
        assert_eq!(r.budget_effective, 8, "kind≠3 → 预算透传");
        assert_eq!(r.collected, vec![1], "主对象=句柄解析对象（primary_obj）");
        // arg7≠0＝其余环旁路门（dump L160：`param_7 != 0 ||`）——不看
        // owner 匹配、全收（只跳主对象）＝[2,3]。
        assert_eq!(r.aggregated, vec![2, 3], "arg7 旁路全收（跳过主对象）");
        assert_eq!(r.submitted, 1, "min(8, 收集数 1)");
    }

    /// 形状级：路 2（owner==旗数）无缓冲写入→submitted=0、快照空。
    #[test]
    fn commit_shape_subflag_no_buffer() {
        let mut t = Tally::default();
        let members = [
            m(
                1,
                MemberFacts {
                    owner_match: true,
                    subflag_4000: true,
                    ..MemberFacts::default()
                },
            ),
            m(
                2,
                MemberFacts {
                    owner_match: true,
                    subflag_4000: true,
                    key_eq_primary: true,
                    ..MemberFacts::default()
                },
            ),
        ];
        let inp = CommitInputs {
            valid: SlotValidBits {
                slot_query: true,
                ..SlotValidBits::default()
            },
            pflag: true,
            budget: 8,
            ..base(&members)
        };
        let r = commit(&inp, &mut t).expect("非早退");
        assert_eq!(r.path, CommitPath::SubflagMatchAll);
        assert_eq!(r.kind_byte, 1, "pflag → 1（dump L346 不考虑 slot_query）");
        assert!(r.collected.is_empty(), "路 2 无缓冲写入（dump 直读）");
        assert_eq!(r.aggregated, vec![1, 2], "首成员＋同组环聚集");
        assert_eq!(r.submitted, 0, "min(预算, 收集数 0)＝0");
        assert!(r.out.arr.is_empty(), "快照输出空");
    }

    /// 形状级：大环形 A kind 覆写门与遍 1 清槽；形 B 逐员容量保障。
    /// 预扫面＝owner_match:true∧gate_hit:false（owner 匹配但门族不中→
    /// 不匹配三路→大环）；遍 1 直比面＝owner_slot_eq 独立承载。
    #[test]
    fn commit_shape_broad_sweep_two_forms() {
        let mut t = Tally::default();
        // 形 A（arg8=false）：遍 1＝owner 直比∧门族全零→聚集＋清槽；kind 覆写门。
        let sweep = MemberFacts {
            owner_match: true,
            owner_slot_eq: true,
            ..MemberFacts::default()
        };
        let a_members = [
            m(1, sweep),
            m(
                2,
                MemberFacts {
                    owner_match: true,
                    owner_slot_eq: true,
                    valid_after_check: true,
                    ..MemberFacts::default()
                },
            ),
        ];
        let inp_a = CommitInputs {
            valid: SlotValidBits {
                primary_valid: true,
                slot_query: true,
                ..SlotValidBits::default()
            },
            arg9: true,
            budget: 4,
            ..base(&a_members)
        };
        let r = commit(&inp_a, &mut t).expect("非早退");
        assert_eq!(r.path, CommitPath::BroadSweep { param8_zero: true });
        assert_eq!(r.kind_byte, 3, "形 A 覆写门：primary_valid → 3");
        assert_eq!(
            r.cleared_slots,
            vec![1, 2],
            "遍 1＝直比∧门族全零（两员都中）"
        );
        assert_eq!(r.collected, vec![2], "遍 2＝slot 查询∧门族全零∧收集有效");

        // 形 B（arg8=true）：遍 1 仅直比；遍 2 仅 slot 查询＋逐员容量保障。
        let mut t2 = Tally::default();
        let b_members = [
            m(1, sweep),
            m(
                2,
                MemberFacts {
                    owner_match: true,
                    valid_after_check: true,
                    ..MemberFacts::default()
                },
            ),
            m(
                3,
                MemberFacts {
                    owner_match: true,
                    valid_after_check: true,
                    ..MemberFacts::default()
                },
            ),
        ];
        let inp_b = CommitInputs {
            valid: SlotValidBits {
                slot_query: true,
                ..SlotValidBits::default()
            },
            arg8: true,
            arg9: true,
            budget: 0xc,
            gran: 2,
            ..base(&b_members)
        };
        let r2 = commit(&inp_b, &mut t2).expect("非早退");
        assert_eq!(r2.path, CommitPath::BroadSweep { param8_zero: false });
        assert_eq!(r2.kind_byte, 3, "初写保持（pflag=false→3；形 B 不覆写）");
        assert_eq!(
            r2.cleared_slots,
            vec![1],
            "形 B 遍 1 仅直比（2/3 无 owner_slot_eq）"
        );
        assert_eq!(r2.collected, vec![2, 3], "形 B 遍 2 仅 slot 查询＋收集有效");
        assert_eq!(r2.submitted, 2, "min(0xc, 2)");
        // 逐员容量保障：need=1（2%2=0 不补）、need=2（3%2=1→补至 4）。
        assert_eq!(
            r2.capacity_events,
            vec![
                FN_GRAN_QUERY,
                FN_CAPACITY_ENSURE,
                FN_GRAN_QUERY,
                FN_CAPACITY_ENSURE
            ]
        );
    }
}
