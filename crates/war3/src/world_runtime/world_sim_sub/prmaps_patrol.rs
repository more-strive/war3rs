//! WS4／族4（PrMaps Optimizer）fire 业务一跳＝按平铺 id 的实体句柄链
//! LRU/代数巡检（定谳四；E-0231 增补（WSIM-EV）§WS4＋WS8 分发器全形，R222
//! WSIM-W 纯消费写码窗——`FUN_6f0fa7b0` 86 条＋`FUN_6f0fa210` 16 条＋
//! `FUN_6f0fa680` 50 条逐指令转录纯核）。
//!
//! asm 权威＝`evidence/summaries/e0231-wsimsub-ev-static.txt` §D.1
//! （`0x6f0fa7b0..0x6f0fa8be` 86 条全文）＋§D.2（`0x6f0fa210..0x6f0fa23b`
//! 16 条全文）＋`evidence/summaries/e0231-wsimsub2-ev-static.txt` §D
//! （`0x6f0fa680..0x6f0fa715` 50 条全文，WSIM-EV2/R220）；语义行＝
//! `docs/evidence/e0231.md` §WS4＋§WS8。测试对拍向量全部由该三节逐指令机械
//! 推导（测试注释逐步标注指令址）。
//!
//! **调用链（WS3 全链表族4 臂，WS8 全形闭合）**：GameTick 门体
//! `FUN_6f02efc0` → 族4 壳 `FUN_6f032620` → 步进 `FUN_6f037050` → fire
//! `FUN_6f0371e0` → 直调 [`FN_FAMILY4_DISPATCHER`]（id 位集分发器：代计数
//! 回绕守卫 `[+0xb4]>0x7fffffff→0`→组环 `[+0xa8]`×位图 `[+0x98]`→逐置位位
//! `call FUN_6f0fa7b0(组<<5|位)`@0x6f0fa6e8→走查后逐 dword 位图清零＝
//! **一次性变更旗语义**）＝本模块 [`PrMapsPatrol::dispatch_dirty_tiles`]→
//! [`PrMapsPatrol::patrol_flat_id`]。**勘自产（§WS8）**：R219 §D.3「
//! `FUN_6f0fa680` 全镜像零直接 call 站」＝产物范围截断伪影，WS8 全文重钉
//! （族4 fire 直调在案）。
//!
//! **字段面（this=`FUN_6f0fa7b0`/`FUN_6f0fa680` ECX＝PrMaps Optimizer 域记录）**：
//! `[this+0x28]` per-id 槽头数组（下标=平铺 id；低 24 位=链头）、
//! `[this+0x78]` 节点表（stride 8：word=`tag<<24|next24`、extra=实体指针）、
//! `[this+0x98]` tile id 变更位图（组号×dword）、`[this+0xa8]` 组数、
//! `[this+0xac]` LRU 末 id、`[this+0xb0]` 计数、`[this+0xb4]` 现行代数；
//! 实体面（句柄解析=显式输入）：`[ent+0x38]` 代数（-1=退役标记）、
//! `[ent+0x3c]` 引用计数（退役判定按低 24 位掩码读、递减为全 32 位）；
//! **退役/回收面**＝实体 `vt` 槽 +0x10 间接虚调（`FUN_6f0fa210` 内，arg 0）
//! ——产品=调用形状计数，不执行实体回收。
//!
//! **语义行（§WS4＋§WS8）**：tag 0x02000000=无实体 extra=0／0x01000000=实体
//! 对象 extra=[+4]；摘链=xor 链改写＋LRU 末 id 置换＋计数 --＋实体引用 --；
//! 实体代数对 +0x38/+0x3c：gen≠-1∧gen≠现行代→**不摘链**、复检后重验
//! `[esi+0x38]=现行代`；否则摘链并经 `FUN_6f0fa210` 复检（`[+0x38]==-1∧
//! [+0x3c]&0xffffff==0`→退役虚调）；族4＝PrMaps 优化器消费 **tile id 变更
//! 旗→实体句柄链巡检**（§WS8；E-0267 注册侧互链）。
//!
//! 适用范围（§WS5）：静态字节级转录；不含运行期行为、CSiRequest 节点分配池
//! 逐参、族4 巡检×E-0267 注册侧接缝（rect→空间写）。零执行域接线（族4 fire
//! 到本核的驱动＝后续整合窗）。

use std::collections::BTreeMap;

/// 族4 fire 直调回调（id 位集分发器；WS8 50 条全转录＝本模块
/// [`PrMapsPatrol::dispatch_dirty_tiles`]）。
pub const FN_FAMILY4_DISPATCHER: u32 = 0x6f0fa680;
/// 族4 巡检体（本模块转录对象；分发器体 0x6f0fa6e8 恰一站调用它）。
pub const FN_FLAT_ID_PATROL: u32 = 0x6f0fa7b0;
/// 实体复检/退役访问器（本模块 [`PatrolEntities::live_check_fa210`] 转录对象）。
pub const FN_ENTITY_LIVE_CHECK: u32 = 0x6f0fa210;
/// 巡检体在分发器内的唯一调用站（EV2 摘要 §D＋R219 §D.3 双面）。
pub const SITE_DISPATCHER_CALL_PATROL: u32 = 0x6f0fa6e8;

/// 节点 tag：无实体（extra=0）。
pub const TAG_NO_ENTITY: u32 = 0x0200_0000;
/// 节点 tag：实体对象（extra=[node+4]=实体句柄）。
pub const TAG_ENTITY: u32 = 0x0100_0000;
/// 链终止 id（空链头/链尾）。
pub const CHAIN_END: u32 = 0x00ff_ffff;

/// 巡检节点表条目（stride 8；§D.1 0x6f0fa7fc..0x6f0fa813 读式）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PatrolNode {
    /// `[node+0]`＝`tag<<24 | next24`。
    pub word: u32,
    /// `[node+4]` extra（无实体节点=0；实体节点=实体句柄承载）。
    pub extra: u32,
}

impl PatrolNode {
    /// 实体节点构造（tag=0x01000000）。
    pub fn entity(next: u32, extra: u32) -> Self {
        Self {
            word: TAG_ENTITY | next,
            extra,
        }
    }
    /// 无实体节点构造（tag=0x02000000，extra=0）。
    pub fn bare(next: u32) -> Self {
        Self {
            word: TAG_NO_ENTITY | next,
            extra: 0,
        }
    }
}

/// 实体字段观察面（引擎实体对象 `[ent+0x38]`/`[ent+0x3c]` 两字段的显式输入
/// 承载＋退役虚调形状计数——产品不执行实体回收）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PatrolEntities {
    /// 句柄→(代数 `[ent+0x38]`, 引用 `[ent+0x3c]`) 表（显式输入）。
    pub table: BTreeMap<u32, (i32, u32)>,
    /// 实体 vt 槽 +0x10 间接虚调（退役/回收面）累计调用形状数。
    pub retire_vt10_calls: u32,
}

/// `FUN_6f0fa210` 复检结局（§D.2 三分支）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveCheckOutcome {
    /// `[ent+0x38]!=-1`（0x6f0fa21c 返 1＝存活）。
    Live,
    /// `[ent+0x38]==-1` 且 `[ent+0x3c]&0xffffff!=0`（0x6f0fa225 jne→返 0，
    /// **不虚调**）。
    DeadQuiet,
    /// `[ent+0x38]==-1` 且掩码为 0（0x6f0fa232 `call [eax+0x10]` 退役虚调已
    /// 触发，返 0）。
    RetiredCalled,
}

impl LiveCheckOutcome {
    /// 引擎返回值面（1=存活）。
    pub fn is_live(self) -> bool {
        matches!(self, LiveCheckOutcome::Live)
    }
}

impl PatrolEntities {
    /// `FUN_6f0fa210` 逐指令转录（§D.2 16 条；ECX=this〔体未读〕，`[ebp+8]`=
    /// 实体字段值）：
    /// - 0x6f0fa216 `cmp [ecx+0x38],-1` ≠-1 → 0x6f0fa21c `mov eax,1` 返 1；
    /// - ==-1 时 0x6f0fa225 `test [ecx+0x3c],0xffffff` ≠0 → 0x6f0fa235
    ///   返 0（不虚调＝[`LiveCheckOutcome::DeadQuiet`]）；
    /// - ==-1 且掩码为 0 → 0x6f0fa22e `mov eax,[ecx]`（vt）、`push 0`、
    ///   0x6f0fa232 `call [eax+0x10]`＝**退役/回收虚调**（产品=形状计数，
    ///   [`LiveCheckOutcome::RetiredCalled`]），返 0。
    pub fn live_check_fa210(&mut self, gen_038: i32, refs_03c: u32) -> LiveCheckOutcome {
        if gen_038 != -1 {
            return LiveCheckOutcome::Live;
        }
        if refs_03c & 0xff_ffff == 0 {
            self.retire_vt10_calls += 1;
            return LiveCheckOutcome::RetiredCalled;
        }
        LiveCheckOutcome::DeadQuiet
    }
}

/// PrMaps Optimizer 域巡检记录（`FUN_6f0fa7b0`/`FUN_6f0fa680` ECX 对象的可
/// 执行子集——字段名=引擎偏移注记）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PrMapsPatrol {
    /// `[this+0x28]` per-id 槽头数组（下标=平铺 id；低 24 位=链头节点 id，
    /// 0xffffff=空）。
    pub slot_heads_028: Vec<u32>,
    /// `[this+0x78]` 节点表（下标=节点 id；word 低 24 位=next）。
    pub nodes_078: Vec<PatrolNode>,
    /// `[this+0x98]` tile id 变更位图（下标=组号；每 dword 一组 32 位）。
    pub bitmap_098: Vec<u32>,
    /// `[this+0xa8]` 组数（位图 dword 数；分发器组环上界）。
    pub group_count_0a8: u32,
    /// `[this+0xac]` LRU 末 id。
    pub lru_last_0ac: u32,
    /// `[this+0xb0]` 计数。
    pub count_0b0: u32,
    /// `[this+0xb4]` 现行代数（每巡检入口 ++；**链空早退不经此站**；分发器
    /// 入口回绕守卫 `>0x7fffffff→0`）。
    pub gen_0b4: u32,
}

/// 巡检输入错误（结构化拒绝——不猜缺域行为）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatrolError {
    /// 平铺 id 超出 `[this+0x28]` 槽头数组界。
    FlatIdOutOfRange(u32),
    /// 节点 id 超出 `[this+0x78]` 节点表界。
    NodeOutOfRange(u32),
    /// 节点 extra 实体句柄不在显式输入表。
    UnknownEntity(u32),
    /// 组号超出 `[this+0x98]` 位图界。
    GroupOutOfRange(u32),
}

/// 单节点机械结局。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PatrolVisit {
    /// 节点 id（链走序）。
    pub id: u32,
    /// 节点 tag（word 高 8 位）。
    pub tag: u32,
    /// 摘链（gen==-1／gen==现行代／无实体 tag 三支）。
    pub unlinked: bool,
    /// 陈代挂起（gen≠-1∧gen≠现行代：不摘链，复检后代数重验）。
    pub stale_gen_hold: bool,
}

/// 一次巡检的可观察报告。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PatrolReport {
    /// 逐节点机械结局（链走序）。
    pub visits: Vec<PatrolVisit>,
    /// 代数重验写变实体（旧 gen≠现行代且复检存活→`[ent+0x38]=现行代`；
    /// 值未变的写不录——报告只记可观察变化）。
    pub gen_refreshed: Vec<u32>,
    /// 退役虚调触发实体（`FUN_6f0fa210` 内 vt+0x10 调用形状；序=发生序）。
    pub retired: Vec<u32>,
}

/// 一次分发器调用（[`PrMapsPatrol::dispatch_dirty_tiles`]）的可观察报告。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DispatchReport {
    /// 巡检调用序（平铺 id＝组<<5|位, 该 id 的巡检报告）。
    pub patrolled: Vec<(u32, PatrolReport)>,
    /// 走查后清零的位图组数（一次性变更旗消费；位图 dword 原为 0 的组不计）。
    pub groups_cleared: u32,
    /// 代计数回绕守卫触发（0x6f0fa695 `[+0xb4]>0x7fffffff→0`）。
    pub gen_wrapped: bool,
}

impl PrMapsPatrol {
    /// `FUN_6f0fa7b0`（ECX=this，`[ebp+8]`=平铺 id；RET 4）逐指令转录。
    ///
    /// 逐段指令锚（§D.1）：0x6f0fa7c2 读槽头→0x6f0fa7c8 掩 24 位→
    /// 0x6f0fa7d1 空链早退（**不经 0x6f0fa7dd，代数不 ++**）→0x6f0fa7dd
    /// `[this+0xb4]++`→0x6f0fa7e3 prev 初值 0xffffff→0x6f0fa7f6 链走循环
    /// （节点表基每轮重读 0x6f0fa7f6；word/extra 读式 0x6f0fa7fc..0x6f0fa819；
    /// 实体支 0x6f0fa822..0x6f0fa832；摘链支 0x6f0fa834..0x6f0fa88f；复检站
    /// 0x6f0fa892..0x6f0fa8a4；链推进 0x6f0fa8a7..0x6f0fa8af）。
    pub fn patrol_flat_id(
        &mut self,
        flat_id: u32,
        ents: &mut PatrolEntities,
    ) -> Result<PatrolReport, PatrolError> {
        let mut report = PatrolReport::default();
        // 0x6f0fa7bf..0x6f0fa7ce：edx=[ebx+0x28]、ecx=[edx+eax*4]、[ebp-8]=&槽头。
        let head_slot = *self
            .slot_heads_028
            .get(flat_id as usize)
            .ok_or(PatrolError::FlatIdOutOfRange(flat_id))?;
        let mut cur = head_slot & 0xff_ffff; // 0x6f0fa7c8 and ecx,0xffffff
        if cur == CHAIN_END {
            // 0x6f0fa7d1 cmp / 0x6f0fa7d7 je 0x6f0fa8b7：空链早退（ret 4）。
            return Ok(report);
        }
        // 0x6f0fa7dd inc [ebx+0xb4]；0x6f0fa7e8→[ebp-0x10]=现行代数。
        self.gen_0b4 += 1;
        let cur_gen = self.gen_0b4;
        // 0x6f0fa7e3 mov edx,0xffffff→0x6f0fa7ef [ebp-4]=prev（未摘链前驱；
        // 0xffffff=无→补丁槽头）。
        let mut prev: u32 = CHAIN_END;
        loop {
            // 0x6f0fa7f6 esi=[ebx+0x78]（每轮重读）；0x6f0fa7fc edi=[esi+ecx*8]。
            let node = *self
                .nodes_078
                .get(cur as usize)
                .ok_or(PatrolError::NodeOutOfRange(cur))?;
            let tag = node.word & 0xff00_0000; // 0x6f0fa801 and eax,0xff000000
            let next = node.word & 0xff_ffff; // 0x6f0fa806 and edi,0xffffff
                                              // 0x6f0fa80c cmp eax,0x2000000 / je 0x6f0fa819（xor esi,esi＝extra=0）
                                              // ／0x6f0fa813 esi=[esi+ecx*8+4]（extra=[node+4]）。
            let extra = if tag == TAG_NO_ENTITY { 0 } else { node.extra };
            let mut unlinked = false;
            let mut stale_hold = false;
            if tag == TAG_ENTITY {
                // 0x6f0fa822 eax=[esi+0x38]（实体代数；本站只读代数，引用数
                // [esi+0x3c] 后置站各自重取）。
                let &(egen, _) = ents
                    .table
                    .get(&extra)
                    .ok_or(PatrolError::UnknownEntity(extra))?;
                if egen != -1 && egen != cur_gen as i32 {
                    // 0x6f0fa82f [ebp-4]=ecx；jmp 0x6f0fa892（复检站；不摘链）。
                    prev = cur;
                    stale_hold = true;
                } else {
                    // gen==-1（0x6f0fa828 je）或 gen==现行代（0x6f0fa82d je）→
                    // 0x6f0fa834 摘链支。
                    self.unlink_segment(flat_id, prev, cur, next);
                    unlinked = true;
                }
            } else {
                // 0x6f0fa820 jne 0x6f0fa834：非实体 tag 直达摘链支。
                self.unlink_segment(flat_id, prev, cur, next);
                unlinked = true;
            }
            if unlinked {
                // 0x6f0fa88b test esi,esi / je 0x6f0fa8a7：无实体→跳过引用减
                // 与复检；有实体→0x6f0fa88f dec [esi+0x3c] 后入复检站。
                if extra != 0 {
                    // 0x6f0fa88f dec dword ptr [esi+0x3c]：全 32 位递减（回绕语义
                    // ——退役判定另按低 24 位掩码），先减后复检。
                    let &(egen, erefs) = ents.table.get(&extra).expect("实体支已验在场");
                    let refs_dec = erefs.wrapping_sub(1);
                    let live = ents.live_check_fa210(egen, refs_dec);
                    ents.table.get_mut(&extra).expect("同上").1 = refs_dec;
                    Self::after_live_check(ents, extra, live, cur_gen, &mut report, false);
                }
            } else {
                // 0x6f0fa892 复检站（陈代支直达；引用不减）。
                let &(egen, erefs) = ents.table.get(&extra).expect("陈代支已验在场");
                let live = ents.live_check_fa210(egen, erefs);
                Self::after_live_check(ents, extra, live, cur_gen, &mut report, true);
            }
            report.visits.push(PatrolVisit {
                id: cur,
                tag,
                unlinked,
                stale_gen_hold: stale_hold,
            });
            // 0x6f0fa8a7 mov ecx,edi；0x6f0fa8a9 cmp edi,0xffffff；0x6f0fa8af
            // jne 0x6f0fa7f6（链走）；否则 pop edi/esi/ebx; ret 4。
            if next == CHAIN_END {
                break;
            }
            cur = next;
        }
        Ok(report)
    }

    /// 复检站后置（0x6f0fa89d..0x6f0fa8a4）：复检存活→`[esi+0x38]=现行代`
    /// （写变才录报告）；退役虚调触发（[`LiveCheckOutcome::RetiredCalled`]）
    /// →报告 retired（静默死亡 [`LiveCheckOutcome::DeadQuiet`] 不录）。
    fn after_live_check(
        ents: &mut PatrolEntities,
        extra: u32,
        outcome: LiveCheckOutcome,
        cur_gen: u32,
        report: &mut PatrolReport,
        was_stale_hold: bool,
    ) {
        if outcome.is_live() {
            let slot = ents.table.get_mut(&extra).expect("复检前已验在场");
            if slot.0 != cur_gen as i32 {
                slot.0 = cur_gen as i32;
                if was_stale_hold {
                    report.gen_refreshed.push(extra);
                }
            }
        } else if outcome == LiveCheckOutcome::RetiredCalled {
            report.retired.push(extra);
        }
    }

    /// 摘链段（0x6f0fa834..0x6f0fa885）：前驱补丁＋xor 链改写＋LRU 对置换。
    fn unlink_segment(&mut self, flat_id: u32, prev: u32, cur: u32, next: u32) {
        if prev != CHAIN_END {
            // 0x6f0fa83c..0x6f0fa84f：nodes[prev] 低 24 位 ← next（tag 位保留）。
            let p = &mut self.nodes_078[prev as usize];
            p.word = (p.word & 0xff00_0000) | next;
        } else {
            // 0x6f0fa851..0x6f0fa860：槽头（0x6f0fa7ce 入口存址）现值低 24 位 ← next。
            let h = &mut self.slot_heads_028[flat_id as usize];
            *h = (*h & 0xff00_0000) | next;
        }
        // 0x6f0fa86b..0x6f0fa879：word ^= ((word ^ [ebx+0xac]) & 0xffffff)
        // （等价：低 24 位 ← LRU 末 id 低 24 位，tag 高位不动——按原式转录）。
        let lru = self.lru_last_0ac;
        let n = &mut self.nodes_078[cur as usize];
        n.word ^= (n.word ^ lru) & 0xff_ffff;
        // 0x6f0fa87c dec dword ptr [ebx+0xb0]（全 32 位回绕）；0x6f0fa885
        // [ebx+0xac]=ecx。
        self.count_0b0 = self.count_0b0.wrapping_sub(1);
        self.lru_last_0ac = cur;
    }

    /// `FUN_6f0fa680`（ECX=this；RET 无栈参）逐指令转录（EV2 摘要 §D 50 条
    /// ＋§WS8 全形）——族4 tile id 变更旗消费：组环×位图逐置位位巡检＋走查后
    /// 位图清零（一次性变更旗语义）。
    ///
    /// 逐段指令锚：0x6f0fa689 回绕守卫（`cmp [edi+0xb4],0x7fffffff`；jbe 跳过
    /// →0x6f0fa695 `[edi+0xb4]=0`）→0x6f0fa69f ecx=[edi+0xa8]（组数；0→
    /// 0x6f0fa6af je 直达尾段 ret）→0x6f0fa6c0 组环（ebx=[edi+0x98] 位图基每
    /// 轮重读、0x6f0fa6cd `[ebp-8]=&位图[组号]`）→0x6f0fa6d5 位图 dword==0
    /// 跳该组→0x6f0fa6d9 esi=组号<<5→0x6f0fa6e0 位环（test bl,1→0x6f0fa6e5
    /// push esi／0x6f0fa6e8 `call FUN_6f0fa7b0`＝平铺 id=组<<5|位；0x6f0fa6ed
    /// inc esi／0x6f0fa6ee shr ebx,1／0x6f0fa6f0 jne 回环）→0x6f0fa6f2..fb
    /// 位图[组号]=0（走查后清零）→0x6f0fa705..70c 组号++／jb 组环。
    ///
    /// 产品误差面：引擎对巡检体无错误通道（直接读内存）；本转录在
    /// [`PatrolError`] 命中时**中止剩余组**并上抛（结构化拒绝——调用方持态
    /// 重试，未走查组位图不清＝旗保持，语义等价「该批未消费」）。
    pub fn dispatch_dirty_tiles(
        &mut self,
        ents: &mut PatrolEntities,
    ) -> Result<DispatchReport, PatrolError> {
        let mut out = DispatchReport::default();
        // 0x6f0fa689..0x6f0fa695：代计数回绕守卫（无符号比较）。
        if self.gen_0b4 > 0x7fff_ffff {
            self.gen_0b4 = 0;
            out.gen_wrapped = true;
        }
        let groups = self.group_count_0a8; // 0x6f0fa69f
        let mut group: u32 = 0; // 0x6f0fa6aa [ebp-4]=0
        while group < groups {
            // 0x6f0fa6c0..0x6f0fa6d0：位图基每轮重读＋dword 读。
            let bits = *self
                .bitmap_098
                .get(group as usize)
                .ok_or(PatrolError::GroupOutOfRange(group))?;
            if bits != 0 {
                // 0x6f0fa6d7..0x6f0fa6d9：esi=组号<<5。
                let mut id = group << 5;
                let mut rest = bits;
                loop {
                    // 0x6f0fa6e0 test bl,1；置位→0x6f0fa6e5 push／0x6f0fa6e8 call。
                    if rest & 1 != 0 {
                        let report = self.patrol_flat_id(id, ents)?;
                        out.patrolled.push((id, report));
                    }
                    // 0x6f0fa6ed inc esi；0x6f0fa6ee shr ebx,1；0x6f0fa6f0 jne 位环。
                    id += 1;
                    rest >>= 1;
                    if rest == 0 {
                        break;
                    }
                }
                // 0x6f0fa6f2..0x6f0fa6fb：走查后位图[组号]=0（一次性变更旗）。
                self.bitmap_098[group as usize] = 0;
                out.groups_cleared += 1;
            }
            // 0x6f0fa705..0x6f0fa70c：组号++／组环。
            group += 1;
        }
        Ok(out)
    }
}
