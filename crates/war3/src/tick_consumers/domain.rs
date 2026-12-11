//! 三事件下游消费者·TimerDomain 定时器域 impl（插入/堆弹出/单次点火/族步进/重基/环耗尽；
//! E-0231 增补 TIMER-EV2/EV3/EV4；2026-12-11 自 `mod.rs` 外移）。
//!
//! 双编译域约束：`tests/tick_runtime_e0231.rs` 以 `#[path]` 本地编译本模块树，本文件**不得新增**
//! `crate::` 依赖（仅经 `super::*` 消费父层既有导入）。

use super::*;

impl TimerDomain {
    /// 插入面（注册面未开=模型/宿主显式输入；二元堆 sift-up 保持堆序——
    /// `FUN_6f032650` 同形：ucomiss due 平键＋序号 sbb tiebreak＝TIMER-EV2 ②
    /// fire 收集契约「平局=序号」）。
    pub fn insert(&mut self, family: usize, node: TimerNode) {
        let heap = &mut self.families[family].heap;
        heap.push(node);
        let mut i = heap.len() - 1;
        while i > 0 {
            let parent = (i - 1) / 2;
            if heap_less(&heap[i], &heap[parent]) {
                heap.swap(i, parent);
                i = parent;
            } else {
                break;
            }
        }
    }

    /// 弹出体（FUN_6f031fc0 族四变体同形）：pop+sift-down。
    fn heap_pop(heap: &mut Vec<TimerNode>) -> Option<TimerNode> {
        if heap.is_empty() {
            return None;
        }
        let top = heap[0];
        let last = heap.pop().expect("非空");
        if !heap.is_empty() {
            heap[0] = last;
            let mut i = 0;
            loop {
                let l = 2 * i + 1;
                let r = l + 1;
                let mut m = i;
                if l < heap.len() && heap_less(&heap[l], &heap[m]) {
                    m = l;
                }
                if r < heap.len() && heap_less(&heap[r], &heap[m]) {
                    m = r;
                }
                if m == i {
                    break;
                }
                heap.swap(i, m);
                i = m;
            }
        }
        Some(top)
    }

    /// fire 体四变体（FUN_6f0370f0 族）：使能门→回调形状→周期位（重臂返）
    /// →否则单发入自由链。返回值第二元＝重臂/延展节点（收割体在 fire 体回调
    /// 内即时重装填——TIMER-EV2 ② 同收割可重弹）。
    ///
    /// 分层链态机（TIMER-EV2 ⑥ slot3 `0x6f043b70`＋TIMER-EV3 ②⑥＋**TIMER-EV4
    /// G2 / H1 / EM4a·EM4b 位钉**）：
    /// - armed 档位节点（`bit4=1`）：`0x6f043bcb` `add word[+0x16],si`（`si=0xffff`）
    ///   先行递减：
    ///   - 臂A（`≠0`）：层间翻转早退无分发，泛形重臂 `due=soft_add(due, period)`，
    ///     `tier_remaining_016=Some(remaining)`；
    ///   - 臂D（`==0 ∧ mod<0`）：`0x6f043be4 jb 0x6f043c20` 直达分发面——
    ///     - 周期支（EM4b）：`0x6f043c5b` 重装 `word[+0x16]←word[+0x14]`、bit4 回置
    ///       （`ext+0x10=0x12`）、`FUN_6f043670` 重插 `amount=120.0f`（`0x42F00000`），
    ///       `tier_remaining_016=Some(chain.base_014)`；
    ///     - 非周期支（EM4a）：调 `FUN_6f0434f0` 清 `[+0xc]/[+8]/[+0x10]&=~6`、置
    ///       node `0x10000`、owner 净 −1、**零触 `word[+0x16]` 与 bit4** ⇒ 终态
    ///       `word[+0x16]==0`（`tier_remaining_016=Some(0)`，旧 TIMER-W4 `None` 占位
    ///       退役）；
    ///   - 臂B（`==0 ∧ mod≥0`）：末层延展子节点 `amount=max(mod, 1e-4f)`，旧节点
    ///     离队→free，`tier_remaining_016=Some(0)`。
    /// - 非 armed（`bit4=0`）：跳过 `0x6f043bcb` 直入 `0x6f043c20` 分发面——
    ///   - 臂C（周期且 `base_014≠0`）：`word[+0x16]←word[+0x14]`＋bit4 回置＋重插
    ///     `due=soft_add(due, 120.0)`，`tier_remaining_016=Some(chain.base_014)`；
    ///   - 非周期（延展后实 fire 或非分层臂D `bit4=0`）：`0x6f043bcb` 未执行且
    ///     `FUN_6f0434f0` 零触 `word[+0x16]` ⇒ `tier_remaining_016=None`（零写）；
    /// - 泛形（`tier=None`，非分层）：`word[+0x16]` 全程零触（`tier_remaining_016=None`），
    ///   周期重臂 `due=soft_add(due, period)`，单发入自由链。
    fn fire_one(&mut self, node: TimerNode, epoch_044: u32) -> (FireReport, Option<TimerNode>) {
        let seq = node.seq_014;
        let due = node.due_04;
        if !node_enabled(&node) {
            // 使能门不过：不 fire。回收位形未证=不猜（既不重臂也不入链）。
            return (
                FireReport {
                    callback: None,
                    rearmed: false,
                    freed_to_freelist: false,
                    seq,
                    due,
                    epoch_044,
                    tier_flip: false,
                    tier_extend_child: false,
                    tier_remaining_016: None,
                },
                None,
            );
        }
        self.fires += 1;
        if let Some(chain) = node.tier {
            if chain.armed_bit4 {
                let remaining = chain.remaining_016.wrapping_sub(1);
                if remaining != 0 {
                    // 臂A（层间翻转）：泛形重臂（due=堆钟+120）＋相位同步。
                    let mut n = node;
                    n.tier = Some(TimerTierChain {
                        remaining_016: remaining,
                        ..chain
                    });
                    n.due_04 = soft_add(due, n.period);
                    return (
                        FireReport {
                            callback: Some(node.callback),
                            rearmed: true,
                            freed_to_freelist: false,
                            seq,
                            due,
                            epoch_044,
                            tier_flip: true,
                            tier_extend_child: false,
                            tier_remaining_016: Some(remaining),
                        },
                        Some(n),
                    );
                }
                // 分层臂D（TIMER-EV4 G2 / H1 / EM4a·EM4b 位钉）：入口 0x6f043bcb
                // 已将 word[+0x16] 减至 0；mod<0 经 0x6f043be4 jb 直达 0x6f043c20
                // 分发面（零延展）。
                if chain.mod_018 < 0.0 {
                    if node_is_periodic(&node) {
                        // EM4b 臂D 周期终态：0x6f043c5b word[+0x16]←word[+0x14]、
                        // bit4 回置（ext+0x10=0x12）、FUN_6f043670 重插 amount=120.0f。
                        let mut n = node;
                        n.due_04 = soft_add(due, 120.0);
                        n.period = 120.0;
                        n.tier = Some(TimerTierChain {
                            remaining_016: chain.base_014,
                            armed_bit4: true,
                            ..chain
                        });
                        return (
                            FireReport {
                                callback: Some(node.callback),
                                rearmed: true,
                                freed_to_freelist: false,
                                seq,
                                due,
                                epoch_044,
                                tier_flip: false,
                                tier_extend_child: false,
                                tier_remaining_016: Some(chain.base_014),
                            },
                            Some(n),
                        );
                    }
                    // EM4a 臂D 非周期终态：FUN_6f0434f0 清 [+0xc]/[+8]/[+0x10]&=~6、
                    // 置 node 离队旗、owner 净 −1、零触 word[+0x16] 与 bit4 ⇒ 终态=0。
                    self.free_list_count += 1;
                    return (
                        FireReport {
                            callback: Some(node.callback),
                            rearmed: false,
                            freed_to_freelist: true,
                            seq,
                            due,
                            epoch_044,
                            tier_flip: false,
                            tier_extend_child: false,
                            tier_remaining_016: Some(0),
                        },
                        None,
                    );
                }
                // 臂B（末层延展）：mod≥0 → amount=max(mod, eps=1e-4f)，重插 child
                // （armed_bit4=false）＋旧节点撤（0x10000）→free。
                let amount = if chain.mod_018 > TIMER_REARM_EPS {
                    chain.mod_018
                } else {
                    TIMER_REARM_EPS
                };
                let mut child = node;
                child.due_04 = soft_add(due, amount);
                child.period = chain.mod_018; // node+8=延展量（FUN_6f043670 第3参落点）
                child.tier = Some(TimerTierChain {
                    remaining_016: 0,
                    armed_bit4: false,
                    ..chain
                });
                return (
                    FireReport {
                        callback: Some(node.callback),
                        rearmed: false,
                        freed_to_freelist: true,
                        seq,
                        due,
                        epoch_044,
                        tier_flip: true,
                        tier_extend_child: true,
                        tier_remaining_016: Some(0),
                    },
                    Some(child),
                );
            }
            // bit4==0（延展后实 fire 或非分层 bit4=0）：跳过 0x6f043bcb，直入 0x6f043c20。
            if node_is_periodic(&node) && chain.base_014 != 0 {
                // 臂C（周期重装）：word[+0x16]←word[+0x14]＋bit4＋重插 due=堆钟+120。
                let mut n = node;
                n.due_04 = soft_add(due, 120.0);
                n.period = 120.0;
                n.tier = Some(TimerTierChain {
                    remaining_016: chain.base_014,
                    armed_bit4: true,
                    ..chain
                });
                return (
                    FireReport {
                        callback: Some(node.callback),
                        rearmed: true,
                        freed_to_freelist: false,
                        seq,
                        due,
                        epoch_044,
                        tier_flip: false,
                        tier_extend_child: false,
                        tier_remaining_016: Some(chain.base_014),
                    },
                    Some(n),
                );
            }
            if !node_is_periodic(&node) {
                // 非周期实 fire（含非分层 bit4=0）：0x6f043bcb 未执行且 FUN_6f0434f0
                // 零触 word[+0x16] ⇒ tier_remaining_016=None（保持原值零写）。
                self.free_list_count += 1;
                return (
                    FireReport {
                        callback: Some(node.callback),
                        rearmed: false,
                        freed_to_freelist: true,
                        seq,
                        due,
                        epoch_044,
                        tier_flip: false,
                        tier_extend_child: false,
                        tier_remaining_016: None,
                    },
                    None,
                );
            }
            // bit4==0 且 base_014==0 的非分层周期节点：落入下方泛形周期臂（word16 零触）。
        }
        if node_is_periodic(&node) {
            let mut n = node;
            n.due_04 = soft_add(due, n.period);
            (
                FireReport {
                    callback: Some(node.callback),
                    rearmed: true,
                    freed_to_freelist: false,
                    seq,
                    due,
                    epoch_044,
                    tier_flip: false,
                    tier_extend_child: false,
                    tier_remaining_016: None,
                },
                Some(n),
            )
        } else {
            self.free_list_count += 1;
            (
                FireReport {
                    callback: Some(node.callback),
                    rearmed: false,
                    freed_to_freelist: true,
                    seq,
                    due,
                    epoch_044,
                    tier_flip: false,
                    tier_extend_child: false,
                    tier_remaining_016: None,
                },
                None,
            )
        }
    }

    /// 族步进（供给包装）：`src_048`=值源 `[族+0x48]` 读数供给。
    ///
    /// 供给包装对位（TIMER-EV2 ①＋TIMER-W4 F3/F4＋TIMER-EV4 G1/E1）：引擎
    /// `FUN_6f036e70` 的 `dt` 为调用方显式参，`[堆+0x48]` 为固定 300.0f 纪元回绕
    /// 周期（CRT `0x6f001bf0`→`[0x6fbb8268]`→`FUN_6f02c790` 初装；四微壳
    /// `0x6f036da0..dd0` 全 DLL `.reloc` 六通道全零＝死模板定性）。
    /// **产品「dt=值源刷新差分」＝产品供给规则确认非引擎算子**：有上次读数
    /// 则 `dt=src_048−prev`，首步对齐 `dt=src_048−now_040`。显式 `dt` 走
    /// [`Self::step_family_with_dt`]（EM2/T6 对拍入口）。
    pub fn step_family(
        &mut self,
        family: usize,
        paused_bit_04c: bool,
        src_048: f32,
    ) -> FamilyStepReport {
        let dt = match self.last_refresh_048[family] {
            Some(prev) => src_048 - prev,
            None => src_048 - self.families[family].now_040,
        };
        self.last_refresh_048[family] = Some(src_048);
        self.step_family_with_dt(family, paused_bit_04c, src_048, dt)
    }

    /// 族步进·**收割窗执行形**（GAME-TICK-W R226＋AI-REDRESS-W R224 移交消化
    /// ——候选 A＝引擎真值形）：与 [`Self::step_family_with_dt`] 同一步进核，
    /// 唯一差异＝**每弹即调 `exec`**（族1 handler 在收割循环内执行——
    /// TIMER-EV2 ②「收割体在 fire 体回调内即时重装填——同收割可重弹」：
    /// handler 重排/新订节点即时入堆，被同支重基平移（推进支）或同收割重弹
    /// （due≤阈值）。R224 根源裁决＝W3「收集先于执行」建模分歧使 handler 窗
    /// 重排节点逃逸重基平移＝下一 tick 永不到期）。`exec` 签名交还
    /// `&mut TimerDomain`＝回调内可订堆（执行域经活域换入/换出承载 VM 面）；
    /// per-fire 堆钟等位（emu E3「fire 窗堆钟=被弹节点 due」）由回调方承载。
    pub fn step_family_with_exec(
        &mut self,
        family: usize,
        paused_bit_04c: bool,
        src_048: f32,
        dt: f32,
        exec: &mut dyn FnMut(&mut TimerDomain, &FireReport),
    ) -> FamilyStepReport {
        self.step_family_impl(family, paused_bit_04c, src_048, dt, exec)
    }

    /// 族步进核＝`FUN_6f036e70(ecx=&dt, edx=族)` 全形（E-0231 增补
    /// （TIMER-ELAPSED-EV）② T6 ＋ TIMER-EV2 ② ＋ **TIMER-EV4 G1 / EM2 300s 纪元
    /// 回绕两段收割夹重基全序闭合**；四族 `0x6f036e70/6f10/6fb0/7050` 100% 同构）：
    ///
    /// - 暂停门 `byte[族+0x4c]&1` → `eax=1` **零步进零 fire 且 `+0x40` 不写**
    ///   （`0x6f036e79` jne 直跳尾；emu T6a）；
    /// - `cand = soft_add([族+0x40], dt)`（`0x6f0529d0` 软浮点加核）；
    /// - `src_048 <= cand` → **推进支（跨纪元全序六步）**：
    ///   1. `carry = soft_sub(cand, src_048)`＋ε 门 `[0x6fb59470]`（`WALKER_TOL_BITS`
    ///      `= 0x3556bf95 ≈ 8e-7`），`carry_abs < ε` 冲 `+0.0f`（`[0x6fbb81d4]`，EM2c）；
    ///   2. `[族+0x40] ← src_048`（`0x6f036ee7`）；
    ///   3. **收割①** `collect_and_fire(family, src_048)`（`0x6f036eea`，旧纪元 `due ≤ src_048`）；
    ///   4. **重基** [`Self::rebase_family`]（`0x6f036ef1`，剩余节点 `due ← soft_sub(due, src_048)`
    ///      ＋ `[族+0x44]++` 纪元跨越计数）；
    ///   5. `[族+0x40] ← carry`（`0x6f036efb`，新纪元局部余差）；
    ///   6. **收割②** `collect_and_fire(family, carry)`（`0x6f036efe`，新纪元平移域 `due ≤ carry`，
    ///      合并两趟 `fired`；周期 `≤ dt` 节点可同帧跨纪元双发——EM2a 位级）；
    /// - `src_048 > cand` → **空转支**：`[族+0x40] ← cand`，单趟 `collect_and_fire(family, cand)`
    ///   （`0x6f036efe` 恰 1 次，EM2b / T6b）。
    pub fn step_family_with_dt(
        &mut self,
        family: usize,
        paused_bit_04c: bool,
        src_048: f32,
        dt: f32,
    ) -> FamilyStepReport {
        let mut no_exec: &mut dyn FnMut(&mut TimerDomain, &FireReport) = &mut |_, _| {};
        self.step_family_impl(family, paused_bit_04c, src_048, dt, &mut no_exec)
    }

    /// 步进核本体（[`Self::step_family_with_dt`] 与 [`Self::step_family_with_exec`]
    /// 单一源；`exec`＝每弹收割窗回调——[`Self::step_family_with_exec`] 文档）。
    fn step_family_impl(
        &mut self,
        family: usize,
        paused_bit_04c: bool,
        src_048: f32,
        dt: f32,
        exec: &mut dyn FnMut(&mut TimerDomain, &FireReport),
    ) -> FamilyStepReport {
        if paused_bit_04c {
            return FamilyStepReport {
                fired: Vec::new(),
                pair_6f035100_calls: 0,
                pair_6f034f90_calls: 0,
            };
        }
        let cand = soft_add(self.families[family].now_040, dt);
        let (fired, pair_1, pair_2) = if src_048 <= cand {
            // ① 推进支余差与 ε 冲零门（0x6f036ec0..ee2，comiss/cmova [0x6fbb81d4]）。
            let mut carry = soft_sub(cand, src_048);
            let carry_abs = f32::from_bits(soft_sub(carry, 0.0).to_bits() & 0x7fff_ffff);
            if f32::from_bits(WALKER_TOL_BITS) > carry_abs {
                carry = 0.0; // [0x6fbb81d4]=+0.0f
            }
            // ② [族+0x40] ← 值源（0x6f036ee7）。
            self.families[family].now_040 = src_048;
            // ③ 收割①（0x6f036eea，旧纪元 due <= 值源）。
            let mut fired = self.collect_and_fire_exec(family, src_048, exec);
            // ④ 重基（0x6f036ef1：剩余节点 due -= 值源 ＋ 纪元跨越计数 +1）。
            self.rebase_family(family, src_048);
            // ⑤ [族+0x40] ← carry（0x6f036efb，新纪元余差）。
            self.families[family].now_040 = carry;
            // ⑥ 收割②（0x6f036efe，新纪元平移域 due <= carry；合并两趟 fired）。
            fired.extend(self.collect_and_fire_exec(family, carry, exec));
            (fired, 2, 1)
        } else {
            // 空转支：尾推 cand（0x6f036efb 同站）；单收割基=cand（0x6f036efe 恰 1 次）。
            self.families[family].now_040 = cand;
            let fired = self.collect_and_fire_exec(family, cand, exec);
            (fired, 1, 0)
        };
        FamilyStepReport {
            fired,
            pair_6f035100_calls: pair_1,
            pair_6f034f90_calls: pair_2,
        }
    }

    /// 到期收割＋fire＝`FUN_6f035100` 收割体全形（TIMER-EV2 ② static C3 转录
    /// ＋emu E3 位级；T3-2a）。弹根循环比较基＝**进入快照**（`threshold`=
    /// 推进支收割①值源／收割② carry／空转支 cand——`step_family_with_dt` 传参），
    /// 出环门 `comiss 快照,due; jb 出`＝due>快照退；每弹即时 [`Self::fire_one`]
    /// ＋**收割窗回调 `exec`**（候选 A＝引擎形：TIMER-EV2 ②「收割体在 fire 体
    /// 回调内即时重装填——同收割可重弹」——handler 重排节点即时入堆、可被本
    /// 收割再弹／被同支重基平移）＋重臂/延展节点重装填（可被本收割再弹——引擎
    /// 同形）；收尾快照恢复＋尾写由步进核既有形承载。fire 序=堆序沿守；
    /// 平局=序号（[`Self::insert`] `FUN_6f032650` 同形）。
    fn collect_and_fire_exec(
        &mut self,
        family: usize,
        threshold: f32,
        exec: &mut dyn FnMut(&mut TimerDomain, &FireReport),
    ) -> Vec<FireReport> {
        let epoch_044 = self.families[family].tick_count_044;
        let mut fired = Vec::new();
        loop {
            let top_due = self.families[family].heap.first().map(|n| n.due_04);
            let Some(top_due) = top_due else { break };
            if top_due > threshold {
                break;
            }
            let node = Self::heap_pop(&mut self.families[family].heap).expect("首元素恒在");
            let (report, rearm) = self.fire_one(node, epoch_044);
            // 收割窗回调（候选 A）：fire 体回调形状（事实J「使能门→回调形状→
            // 周期位」——回调先于重臂装填＝引擎序）。
            exec(self, &report);
            if let Some(n) = rearm {
                self.insert(family, n);
            }
            fired.push(report);
        }
        fired
    }

    /// 重基体 `FUN_6f034f90` 全形（TIMER-EV3 ③ EM2 ＋ **TIMER-EV4 G1 / EM2 主链
    /// 正式挂接**）：对堆内全部剩余节点执行 `node.due_04 = soft_sub(node.due_04,
    /// value_src)`（纯标量平移不触堆序、`count` 不变），并伴生 `[堆+0x44]++`
    /// （纪元跨越计数递增）。返回平移节点数。
    ///
    /// 本面现由 [`Self::step_family_with_dt`] 推进支在收割①与收割②之间直接调用
    /// （`0x6f036ef1` 站），同时保留 `pub` 供独立对拍与宿主显式调用。
    pub fn rebase_family(&mut self, family: usize, value_src: f32) -> usize {
        let heap = &mut self.families[family].heap;
        for node in heap.iter_mut() {
            node.due_04 = soft_sub(node.due_04, value_src);
        }
        self.families[family].tick_count_044 += 1;
        heap.len()
    }

    /// 堆级弹环（E-0231 增补（WSIM-EV4）§WS13 族1 堆级释放形——重建冲刷
    /// `FUN_6f035f30` 第五趟：族1 两队**不走查壳**（0x6f0325c0 零调用），堆
    /// 对象销毁前以自身钟 `[堆+0x40]` 跑弹环 `FUN_6f035100`）。收割核与
    /// [`Self::collect_and_fire_exec`] 同源（进入快照=自身钟；重臂节点重插
    /// 同主链形——`due'=due+period>钟` 出环收敛）；无步进无重基。
    pub fn ring_drain_at_local_clock(&mut self, family: usize) -> Vec<FireReport> {
        let clock = self.families[family].now_040;
        self.collect_and_fire_exec(family, clock, &mut |_, _| {})
    }
}
