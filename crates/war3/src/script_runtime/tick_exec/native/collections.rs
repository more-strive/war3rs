//! 组、玩家组、过滤器、矩形和位置句柄的 native。

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::trigger_host::{BoolExpr, TriggerHost};
use crate::world_runtime::boolexpr::{self, ExprNode, ExprRealm, LeafOutcome};
use crate::world_runtime::unit_attrs::{UnitBoundaryEvent, CTX_FILTER_SLOT};

use super::super::{
    FilterFuncRecord, ForceRecord, ForforcePlan, ForgroupPlan, GroupRecord, RectRecord,
    TriggerJournalOp, PLAYER_HANDLE_BASE,
};
use super::nested::{CallKind, EnumStation, Gate};
use super::{
    handle_arg, handle_slot, null_slot, player_slot_of, real_arg, unsupported, TickExecCore,
};

/// E-0211 Z-2 §4 F5: scan live membership and restore slot 11 across nested calls.
#[derive(Debug)]
struct ForForceStation {
    plan: ForforcePlan,
    saved: Option<i32>,
}

impl EnumStation for ForForceStation {
    fn name(&self) -> &str {
        "ForForce"
    }

    fn anchor(&self) -> u32 {
        0x6f1e0c30
    }

    fn before(&mut self, core: &mut TickExecCore, slot: i32) -> Gate {
        if self.plan.contains_slot(core, slot) {
            Gate::Next
        } else {
            Gate::Skip
        }
    }

    fn enter(&mut self, core: &mut TickExecCore, slot: i32) {
        self.saved = core.ctx_slot11.replace(PLAYER_HANDLE_BASE + slot);
    }

    fn leave(&mut self, core: &mut TickExecCore) {
        core.ctx_slot11 = self.saved.take();
    }

    fn act(
        &mut self,
        _core: &mut TickExecCore,
        _slot: i32,
    ) -> Result<Option<u32>, NativeUnsupported> {
        Ok(Some(self.plan.entry))
    }

    fn action_kind(&self, slot: i32) -> CallKind {
        CallKind::ForceMember {
            force: self.plan.force,
            member: PLAYER_HANDLE_BASE + slot,
        }
    }

    fn finish(
        self: Box<Self>,
        _core: &mut TickExecCore,
        _kept: Vec<i32>,
    ) -> Result<Slot, NativeUnsupported> {
        Ok(null_slot())
    }
}

/// native 臂内过滤式求值（VM 在场；E-0211 增补Z C7／Z6）。
impl ExprRealm for TickExecCore {
    fn boolexpr_node(&self, handle: i32) -> Option<ExprNode> {
        self.host.boolexpr_node(handle)
    }

    /// 叶须同步调 JASS 过滤函数——一次性判定路径无 VM 在场＝结构化停（拒因与
    /// 宿主层同源；VM 在场的臂内路径经 [`super::nested`] 的 `ArmRealm` 续体）。
    /// 空码叶＝即时 `InnerCodeEmpty`（C9——无 VM 调用、偏差①计 0：
    /// `Filter(null)` 过滤式全拒即由此自然得出）。
    fn eval_leaf(&mut self, code: u32) -> Result<LeafOutcome, boolexpr::EvalBlocked> {
        if code == 0 {
            return Ok(LeafOutcome::InnerCodeEmpty);
        }
        Err(TriggerHost::leaf_blocked())
    }
}

impl TickExecCore {
    /// 枚举过滤式的一次性臂内判定（各 filter 站共用；E-0211 增补Z C7／Z6——
    /// U5 消费 2026-12-05）。句柄经 is-a `bExp` 门（组枚举＝`FUN_6f222c60`；力枚举
    /// 核＝`0x6f211290` 首段「以 'bExp' 校验」〔E-0328 Q2〕）——不可达／非 `bExp`
    /// 族＝**置空**（`None`＝无过滤＝全过）；可解析树经 `boolexpr::eval_expr` 精确
    /// 求值（`Some(Ok(v))`——无叶树如 `And(null,null)`＝假）；**含叶**＝须逐被枚举物
    /// 压槽（单位 7／玩家 8／可破坏物 9／物品 0xe）后同步调 JASS 过滤函数——
    /// VM 在场时各站转逐候选续体站（[`Self::filter_in_arm`]），无 VM 在场时＝
    /// 结构化停（拒因／锚由调用方按其原生体口径包装）。
    pub(crate) fn filter_verdict_in_arm(
        &mut self,
        filter: i32,
    ) -> Option<Result<bool, boolexpr::EvalBlocked>> {
        self.host.boolexpr_node(filter)?;
        Some(boolexpr::eval_expr(self, filter).map(|v| v != 0))
    }

    /// 过滤式的臂内判定→站内分流（E-0211 增补Z C7／Z6）：置空／无叶＝一次性判定
    /// （逐候选等价——叶-free 树与被枚举物无关）；含叶＝VM 不在场结构化停（拒因＝
    /// 叶位；锚由调用方按原生体包装）／VM 在场逐候选续体（[`Self::enum_start_in_arm`]，
    /// 未接项 U1 的枚举面）。**仅当候选非空才调**（引擎逐候选才调过滤式）。
    pub(crate) fn filter_in_arm(&mut self, filter: i32) -> FilterVerdict {
        match self.filter_verdict_in_arm(filter) {
            None => FilterVerdict::Once(true),
            Some(Ok(v)) => FilterVerdict::Once(v),
            Some(Err(e)) => {
                if self.vm_attended() {
                    FilterVerdict::PerCandidate
                } else {
                    FilterVerdict::Blocked(e)
                }
            }
        }
    }
}

/// 过滤式的臂内判定结果（站内分流用）。
#[derive(Debug, Clone, Copy)]
pub(crate) enum FilterVerdict {
    /// 置空／无叶：一次性判定（全过或全否）。
    Once(bool),
    /// 含叶、VM 不在场：结构化停。
    Blocked(boolexpr::EvalBlocked),
    /// 含叶、VM 在场：逐候选续体。
    PerCandidate,
}

/// 组枚举站的收尾形。
#[derive(Debug, Clone, Copy)]
pub(crate) enum GroupFinish {
    /// `GroupEnumUnitsSelected`：玩家同步选表的组记录整写。
    Selected,
    /// 组属性域族：边界事件→成员整写。
    Members { boundary: &'static str },
    /// 本文件族：journal `GroupEnumCollected`→组记录整写。
    Collected { radius: f32 },
}

/// 组枚举站（九站共用；过滤槽 7＝`GetFilterUnit`——`ctx_push`／`ctx_pop(…, true)`）。
/// `*Counted`：先判上限（`cap != 0 && count >= cap`；上限 ≤0 不限）→压槽 7→过滤→
/// 组 contains 去重（命中不入计数）→计数→弹槽。
#[derive(Debug)]
pub(crate) struct GroupEnumStation {
    name: String,
    anchor: u32,
    g: i32,
    finish: GroupFinish,
    /// `*Counted`：上限（原值）与去重基线（调用时既有成员）。
    counted: Option<(i32, Vec<i32>)>,
    /// `*Counted` 已收录数。
    added: i32,
    /// 收尾后补 journal `GroupEnumCollected` 的半径（`…Counted` 两站）。
    radius: Option<f32>,
}

impl GroupEnumStation {
    pub(crate) fn new(name: &str, anchor: u32, g: i32, finish: GroupFinish) -> Self {
        GroupEnumStation {
            name: name.to_string(),
            anchor,
            g,
            finish,
            counted: None,
            added: 0,
            radius: None,
        }
    }

    /// `*Counted` 形（上限＋去重基线）。
    pub(crate) fn counted(mut self, count_limit: i32, base: Vec<i32>) -> Self {
        self.counted = Some((count_limit, base));
        self
    }

    /// 收尾后补 journal `GroupEnumCollected`（半径枚举两 Counted 站）。
    pub(crate) fn collected(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }
}

impl EnumStation for GroupEnumStation {
    fn name(&self) -> &str {
        &self.name
    }

    fn anchor(&self) -> u32 {
        self.anchor
    }

    fn before(&mut self, _core: &mut TickExecCore, _candidate: i32) -> Gate {
        match self.counted {
            Some((limit, _)) if limit > 0 && self.added >= limit => Gate::Stop,
            _ => Gate::Next,
        }
    }

    fn enter(&mut self, core: &mut TickExecCore, candidate: i32) {
        core.unit_attrs.ctx_push(CTX_FILTER_SLOT, candidate);
    }

    fn leave(&mut self, core: &mut TickExecCore) {
        core.unit_attrs.ctx_pop(CTX_FILTER_SLOT, true);
    }

    fn admit(&mut self, _core: &mut TickExecCore, candidate: i32) -> bool {
        let Some((_, base)) = &self.counted else {
            return true;
        };
        if base.contains(&candidate) {
            return false;
        }
        self.added += 1;
        true
    }

    fn finish(
        self: Box<Self>,
        core: &mut TickExecCore,
        kept: Vec<i32>,
    ) -> Result<Slot, NativeUnsupported> {
        match self.finish {
            GroupFinish::Selected => {
                if core.groups.contains_key(&self.g) {
                    core.group_replace_members(self.g, kept);
                }
            }
            GroupFinish::Members { boundary } => {
                // `*Counted`＝既有成员（去重基线）＋新收录；非计数站＝留集整写。
                let count_limit = self.counted.as_ref().map(|(l, _)| *l);
                let members = match self.counted {
                    Some((_, base)) => base.into_iter().chain(kept).collect(),
                    None => kept,
                };
                core.unit_attrs
                    .events
                    .push(UnitBoundaryEvent::GroupEnumBoundary {
                        group: self.g,
                        kind: boundary,
                        count_limit,
                    });
                core.group_replace_members(self.g, members);
                if let Some(radius) = self.radius {
                    core.journal_push(TriggerJournalOp::GroupEnumCollected {
                        group: self.g,
                        radius,
                        count: core.groups.get(&self.g).map_or(0, |grp| grp.members.len()) as i32,
                    });
                }
            }
            GroupFinish::Collected { radius } => {
                core.journal_push(TriggerJournalOp::GroupEnumCollected {
                    group: self.g,
                    radius,
                    count: kept.len() as i32,
                });
                core.group_replace_members(self.g, kept);
            }
        }
        Ok(null_slot())
    }
}

/// 力枚举站的收尾形。
#[derive(Debug, Clone, Copy)]
pub(crate) enum ForceFinish {
    /// `ForceEnumPlayers`：掩码整写＋计数 cell 写回（[force+0x40]＝F5.force
    /// 计数=3 对应面）。
    Mask,
    /// `ForceEnumPlayersCounted`：上限（无符号比较）＋计数写回。
    Counted { limit: u32 },
    /// `ForceEnumAllies`／`ForceEnumEnemies`：联盟门（参考玩家槽；取向）＋计数写回。
    Alliance { ref_slot: i32, allies: bool },
}

/// 力枚举站（四站共用；过滤槽 8＝`GetFilterPlayer`）。过滤前门：Counted 上限
/// （`cnt >= limit`）先于槽状态门（`[cand+0x270] == 0` 跳过、不调过滤式）——
/// 引擎核 `0x6f211290` 计数门逐迭代活读计数 cell、收满即断且其后下标零触
/// （F5.cap：cap=2 ⇒ 下标只探到 3；探针 max(PLAYER_GET)=3）。
#[derive(Debug)]
pub(crate) struct ForceEnumStation {
    name: String,
    anchor: u32,
    f: i32,
    finish: ForceFinish,
    /// 槽 8 复原值（入窗时记）。
    saved: Option<i32>,
    /// 已收录数。
    admitted: u32,
}

impl ForceEnumStation {
    pub(crate) fn new(name: &str, anchor: u32, f: i32, finish: ForceFinish) -> Self {
        ForceEnumStation {
            name: name.to_string(),
            anchor,
            f,
            finish,
            saved: None,
            admitted: 0,
        }
    }
}

impl EnumStation for ForceEnumStation {
    fn name(&self) -> &str {
        &self.name
    }

    fn anchor(&self) -> u32 {
        self.anchor
    }

    fn before(&mut self, core: &mut TickExecCore, candidate: i32) -> Gate {
        if matches!(self.finish, ForceFinish::Counted { limit } if self.admitted >= limit) {
            return Gate::Stop;
        }
        if core
            .map_host
            .slot_states
            .get(&candidate)
            .copied()
            .unwrap_or(0)
            == 0
        {
            Gate::Skip
        } else {
            Gate::Next
        }
    }

    fn enter(&mut self, core: &mut TickExecCore, candidate: i32) {
        let s = &mut core.player_trig_geom.triggers.event_ctx.slot8_filter_player;
        self.saved = Some(*s);
        *s = PLAYER_HANDLE_BASE.wrapping_add(candidate);
    }

    /// 逐候选活过滤指针（Z-2§4 F5.livefilter：引擎核逐迭代活读
    /// [force+0x38]——核入口持久化的 filter cell；写方＝枚举核入口自身
    /// 〔E-0328 核逐句 #1〕，JASS 可见改写＝同 force 嵌套枚举的入口持久化
    /// ——本站逐候选重读记录格承载）。仅 Mask/Counted 两臂启用（其 native
    /// 臂已做入口持久化）；Alliance 臂（world_aux.rs，本窗文件面外）无入口
    /// 持久化承载——沿帧捕获过滤＝「本次调用 filter」等价形，入口持久化＋
    /// 逐迭代活读登记为已取证未消费（消费注记Z-4）。
    fn station_filter(&mut self, core: &mut TickExecCore) -> Option<Option<i32>> {
        if matches!(self.finish, ForceFinish::Alliance { .. }) {
            return None;
        }
        Some(core.forces.get(&self.f).and_then(|r| r.filter))
    }

    fn leave(&mut self, core: &mut TickExecCore) {
        if let Some(saved) = self.saved.take() {
            core.player_trig_geom.triggers.event_ctx.slot8_filter_player = saved;
        }
    }

    fn admit(&mut self, core: &mut TickExecCore, candidate: i32) -> bool {
        if let ForceFinish::Alliance { ref_slot, allies } = self.finish {
            // 联盟方向：候选者对参考玩家的 ALLIANCE_PASSIVE(type 0) 位。
            let allied = (core.alliance_mask(candidate, 0) & (1u32 << (ref_slot & 31))) != 0;
            if allied != allies {
                return false;
            }
        }
        self.admitted += 1;
        true
    }

    fn finish(
        self: Box<Self>,
        core: &mut TickExecCore,
        kept: Vec<i32>,
    ) -> Result<Slot, NativeUnsupported> {
        let mask = kept.iter().fold(0u32, |m, &slot| m | (1u32 << (slot & 31)));
        match self.finish {
            ForceFinish::Mask => {
                if let Some(rec) = core.forces.get_mut(&self.f) {
                    rec.mask = mask;
                }
                // 计数 cell 写回（引擎＝入口清零＋逐收增量；产品＝收尾整写
                // ——无中段读方前提下等价，消费注记Z-4 有意口径）。
                core.player_trig_geom
                    .players
                    .force_counts
                    .insert(self.f, kept.len() as u32);
            }
            ForceFinish::Counted { .. } => {
                if let Some(rec) = core.forces.get_mut(&self.f) {
                    rec.mask = mask;
                    core.player_trig_geom
                        .players
                        .force_counts
                        .insert(self.f, kept.len() as u32);
                }
            }
            ForceFinish::Alliance { .. } => {
                if let Some(rec) = core.forces.get_mut(&self.f) {
                    rec.mask = mask;
                    rec.filter = None;
                }
                core.player_trig_geom
                    .players
                    .force_counts
                    .insert(self.f, kept.len() as u32);
            }
        }
        Ok(null_slot())
    }
}

impl TickExecCore {
    pub(super) fn call_collections(
        &mut self,
        name: &str,
        args: &[Slot],
    ) -> Option<Result<Slot, NativeUnsupported>> {
        Some(match name {
            // CreateGroup（E-0211 增补U 体读）：池对象+FUN_6f2651d0 注册——
            // 产品=新 group 句柄（组操作族未实现=结构化拒；blizzard.j 全局
            // 带 bj_lastCreatedGroup 消费）。
            "CreateGroup" => {
                let h = self.next_group_handle;
                self.next_group_handle += 1;
                // E-0269 §5 组域容器消费：句柄+空成员集（引擎=池对象+
                // FUN_6f2651d0 注册；blizzard.j 全局带 bj_lastCreatedGroup
                // 等消费）。
                self.groups.insert(h, GroupRecord::default());
                Ok(handle_slot(h))
            }
            // ——E-0269 §5 消费：组域枚举/回调/读回/回收 + RNG 双 native
            // +SquareRoot（E-0253 §7 契约+E-0269 §5/§6 机械）——
            // FUN_6f1e6960→FUN_6f211410：组门 FUN_6f1cfb10 miss→静默；
            // 过滤式经 FUN_6f222c60 的 is-a 'bExp' 门——null／不可达／非 bExp 族
            // ＝置空全收（E-0211 增补Z C7）；可解析树臂内精确求值；含叶＝VM 在场
            // 逐候选续体站、无 VM 在场结构化拒（E-0211 增补Z U1 闭合）。空间查询
            // FUN_6f02f3c0（CProximityMap）深体=E-0269 未决②沿留——产品=世界单位集
            // 线性扫描：AGILE 活性（removed 旗行=活性集口径）+2D 距离
            // 含闭。组重建=清旧收新（组代理掩码重建）。
            "GroupEnumUnitsInRange" => {
                let g = handle_arg(args, 0);
                let x = real_arg(args, 1);
                let y = real_arg(args, 2);
                let radius = real_arg(args, 3);
                let filter = handle_arg(args, 4);
                if !self.groups.contains_key(&g) {
                    return Some(Ok(null_slot()));
                }
                let r2 = radius * radius;
                let collect = |core: &mut TickExecCore| -> Vec<i32> {
                    core.units
                        .iter()
                        .filter(|(_, r)| !r.removed)
                        .filter(|(h, r)| {
                            // 位置经读穿函数取（增补六 C20）；不在提供者里回退放置事实。
                            let [ux, uy] = core.unit_position(**h).unwrap_or([r.x, r.y]);
                            let dx = ux - x;
                            let dy = uy - y;
                            dx * dx + dy * dy <= r2
                        })
                        .map(|(h, _)| *h)
                        .collect()
                };
                // 过滤式：置空／无叶＝一次性判定；含叶＝VM 在场逐候选续体（续体通道，
                // E-0211 增补Z U1）、不在场结构化拒。
                let members = match self.filter_in_arm(filter) {
                    FilterVerdict::Blocked(e) => {
                        return Some(Err(unsupported(name, e.what, 0x6f1e_6960)))
                    }
                    FilterVerdict::PerCandidate => {
                        let candidates = collect(self);
                        return Some(self.enum_start_in_arm(
                            Box::new(GroupEnumStation::new(
                                "GroupEnumUnitsInRange",
                                0x6f1e_6960,
                                g,
                                GroupFinish::Collected { radius },
                            )),
                            filter,
                            candidates,
                        ));
                    }
                    FilterVerdict::Once(pass) => {
                        let members = collect(self);
                        if pass {
                            members
                        } else {
                            Vec::new()
                        }
                    }
                };
                let count = members.len() as i32;
                self.journal_push(TriggerJournalOp::GroupEnumCollected {
                    group: g,
                    radius,
                    count,
                });
                self.groups.insert(
                    g,
                    GroupRecord {
                        members,
                        destroy_requested: false,
                    },
                );
                Ok(null_slot())
            }
            // FUN_6f1e0c50→FUN_6f2122a0：组门 miss→静默；code 存
            // [代理+0x3c]；FUN_6f2110e0(跳板,0xffffffff=全量) 快照收集
            // FUN_6f275d90（调用时快照——Z-2§4 F5.snap/C11）——产品=native
            // 层登记计划（宿主 drive_forgroup 排空：逐成员压槽 10→run
            // entry→弹；逐项活门=驱动时活性复检）。**断走门裁定（Z-2§4
            // F5.break0×E-0269 并立一致）**：走查核 0x6f2110e0 内部对回调
            // 返回值有「0 即断」门（探针直控桩实测），但原生 ForGroup 路径
            // 的回调恒为跳板 FUN_6f2123d0——体级定谳「恒返 1（不早退），
            // 非零错误走 FUN_6f7e3900 后仍恒返 1」（E-0269）⇒ 门在原生路径
            // 不可达；产品走查/跳板同体（run_entry 即跳板等位、无独立回调层
            // 可返 0）⇒ 无断走形＝全成员必执行（行为对拍相符，不改）。
            "ForGroup" => {
                let g = handle_arg(args, 0);
                let entry = args.get(1).map(|s| s.value as u32).unwrap_or(0);
                if !self.groups.contains_key(&g) {
                    return Some(Ok(null_slot()));
                }
                let snapshot = self
                    .groups
                    .get(&g)
                    .map(|r| r.members.clone())
                    .unwrap_or_default();
                self.journal_push(TriggerJournalOp::ForGroupPlanned {
                    group: g,
                    entry,
                    members: snapshot.len() as i32,
                });
                self.forgroup_pending.push(ForgroupPlan {
                    group: g,
                    entry,
                    snapshot,
                });
                Ok(null_slot())
            }
            // FUN_6f1e21b0（E-0269 §5 job f 字节直读 17B）：ctx 槽 10 读
            // 回（FUN_6f26b670(ctx,10)——GetExpiredTimer 槽 5 同族）；非
            // 枚举窗=0。
            "GetEnumUnit" => Ok(handle_slot(self.ctx_slot10.unwrap_or(0))),
            // GetEnumPlayer 0x6f1e2190（E-0269 增补段补记三 字节直读
            // 17B 同形）：ctx 槽 11 读回（FUN_6f26b670(ctx,11)）；非枚举
            // 窗=0。**E-0245 §5「压槽 8」与读侧 11 不对称=压侧读法待
            // ForForce 跳板体复核（勘误候选注记）**。
            "GetEnumPlayer" => Ok(handle_slot(self.ctx_slot11.unwrap_or(0))),
            // FUN_6f1e69d0（E-0253 §3/§7 薄包装形）：FUN_6f1d0010 loc 解析
            // →null→静默；解包 Location{+0x24=x,+0x28=y}→尾调 InRange
            // 主形（filter/count 预置同 native 层——非空 filter 同拒）。
            "GroupEnumUnitsInRangeOfLoc" => {
                let g = handle_arg(args, 0);
                let loc = handle_arg(args, 1);
                let radius = real_arg(args, 2);
                let filter = handle_arg(args, 3);
                let Some(rec) = self.locations.get(&loc) else {
                    return Some(Ok(null_slot()));
                };
                let (x, y) = (rec.x, rec.y);
                if !self.groups.contains_key(&g) {
                    return Some(Ok(null_slot()));
                }
                let r2 = radius * radius;
                let collect = |core: &mut TickExecCore| -> Vec<i32> {
                    core.units
                        .iter()
                        .filter(|(_, r)| !r.removed)
                        .filter(|(h, r)| {
                            // 位置经读穿函数取（增补六 C20）；不在提供者里回退放置事实。
                            let [ux, uy] = core.unit_position(**h).unwrap_or([r.x, r.y]);
                            let dx = ux - x;
                            let dy = uy - y;
                            dx * dx + dy * dy <= r2
                        })
                        .map(|(h, _)| *h)
                        .collect()
                };
                // 过滤式：置空／无叶＝一次性判定；含叶＝VM 在场逐候选续体（续体通道，
                // E-0211 增补Z U1）、不在场结构化拒。
                let members = match self.filter_in_arm(filter) {
                    FilterVerdict::Blocked(e) => {
                        return Some(Err(unsupported(name, e.what, 0x6f1e_69d0)))
                    }
                    FilterVerdict::PerCandidate => {
                        let candidates = collect(self);
                        return Some(self.enum_start_in_arm(
                            Box::new(GroupEnumStation::new(
                                "GroupEnumUnitsInRangeOfLoc",
                                0x6f1e_69d0,
                                g,
                                GroupFinish::Collected { radius },
                            )),
                            filter,
                            candidates,
                        ));
                    }
                    FilterVerdict::Once(pass) => {
                        let members = collect(self);
                        if pass {
                            members
                        } else {
                            Vec::new()
                        }
                    }
                };
                let count = members.len() as i32;
                self.journal_push(TriggerJournalOp::GroupEnumCollected {
                    group: g,
                    radius,
                    count,
                });
                self.groups.insert(
                    g,
                    GroupRecord {
                        members,
                        destroy_requested: false,
                    },
                );
                Ok(null_slot())
            }
            // FUN_6f1df640（E-0253 §7+E-0269 §8+E-0292 勘误对齐 w36 R16）：
            // vt+0x5c=延迟关系解除请求登记槽（槽族×4 共享——Rect/Force/
            // Group/Location 同槽23 0x6f0385d0→0x6f10a830 CSiRequest
            // <VPrRelation> 一次性幂等）——产品=置 destroy_requested 旗标，
            // 不立即除名容器（真回收=请求泵沿留未决①；已请求组后续
            // 枚举/ForGroup 仍命中=泵未跑行为）；miss→静默。
            "DestroyGroup" => {
                if let Some(rec) = self.groups.get_mut(&handle_arg(args, 0)) {
                    rec.destroy_requested = true;
                }
                Ok(null_slot())
            }
            // ForceClear 0x6f1e0cf0（E-0269 补记九 体级）：force 门
            // FUN_6f1cf750 miss→静默→**FUN_6f039900(0) 掩码清零**
            // （E-0245 同原语直证）；filter 域不清（体仅掩码写）。
            "ForceClear" => {
                if let Some(rec) = self.forces.get_mut(&handle_arg(args, 0)) {
                    rec.mask = 0;
                }
                Ok(null_slot())
            }
            // GroupEnumUnitsOfPlayer 0x6f1e6b10（E-0269 补记九 体级）：
            // group 门+player 门双解析 miss→静默；filter null 免疫（非
            // null=vt+0x78 界外拒——InRange 同策）；**FUN_6f2114c0
            // ([player+0x30]=槽字节, filter, 0xffffffff 全量)**=owner 位
            // 掩码枚举变体——产品=owner==slot 活性集扫描（集合语义一致
            // 面注记同 InRange）。
            "GroupEnumUnitsOfPlayer" => {
                let g = handle_arg(args, 0);
                let slot = player_slot_of(handle_arg(args, 1));
                let filter = handle_arg(args, 2);
                if !self.groups.contains_key(&g) {
                    return Some(Ok(null_slot()));
                }
                let Some(slot) = slot else {
                    return Some(Ok(null_slot()));
                };
                let collect = |core: &mut TickExecCore| -> Vec<i32> {
                    core.units
                        .iter()
                        .filter(|(_, r)| !r.removed && r.owner == slot)
                        .map(|(h, _)| *h)
                        .collect()
                };
                // 过滤式同 InRange（置空／无叶一次性判定；含叶＝VM 在场逐候选续体、
                // 不在场结构化拒）。
                let members = match self.filter_in_arm(filter) {
                    FilterVerdict::Blocked(e) => {
                        return Some(Err(unsupported(name, e.what, 0x6f1e_6b10)))
                    }
                    FilterVerdict::PerCandidate => {
                        let candidates = collect(self);
                        return Some(self.enum_start_in_arm(
                            Box::new(GroupEnumStation::new(
                                "GroupEnumUnitsOfPlayer",
                                0x6f1e_6b10,
                                g,
                                GroupFinish::Collected { radius: 0.0 },
                            )),
                            filter,
                            candidates,
                        ));
                    }
                    FilterVerdict::Once(pass) => {
                        let members = collect(self);
                        if pass {
                            members
                        } else {
                            Vec::new()
                        }
                    }
                };
                let count = members.len() as i32;
                self.journal_push(TriggerJournalOp::GroupEnumCollected {
                    group: g,
                    radius: 0.0,
                    count,
                });
                self.groups.insert(
                    g,
                    GroupRecord {
                        members,
                        destroy_requested: false,
                    },
                );
                Ok(null_slot())
            }
            // 0x6f1e0c30 → 0x6f2121a0: each callback completes before scanning
            // the next member, and the walk completes before the caller resumes.
            "ForForce" => {
                let f = handle_arg(args, 0);
                let entry = args.get(1).map(|s| s.value as u32).unwrap_or(0);
                let Some(rec) = self.forces.get(&f) else {
                    return Some(Ok(null_slot()));
                };
                let members = (rec.mask as u16).count_ones() as i32;
                self.journal_push(TriggerJournalOp::ForGroupPlanned {
                    group: f,
                    entry,
                    members,
                });
                let plan = ForforcePlan { force: f, entry };
                if self.vm_attended() {
                    if entry == 0 {
                        return Some(Ok(null_slot()));
                    }
                    let station = ForForceStation { plan, saved: None };
                    return Some(self.enum_start_in_arm(Box::new(station), 0, (0..16).collect()));
                }
                self.forforce_pending.push(plan);
                Ok(null_slot())
            }
            // RemoveLocation 0x6f1f2d80（E-0269 §8+E-0292 勘误对齐 w36
            // R16）：FUN_6f1d0010 门→vt+0x5c=延迟关系解除请求登记槽
            //（槽族×4 共享）——产品=置 destroy_requested 旗标不立即除名
            //（已请求 location 后续 GetLocationX/Y 仍命中=泵未跑行为）；
            // miss→静默。PauseTimer 0x6f1f1b00=FUN_6f2227f0 暂停核沿留
            // =结构化拒维持。
            "RemoveLocation" => {
                if let Some(rec) = self.locations.get_mut(&handle_arg(args, 0)) {
                    rec.destroy_requested = true;
                }
                Ok(null_slot())
            }

            // FUN_6f1ef590（RRRR→Hrect）：四输入解引→min/max 双对折叠（x 对
            // 与 y 对各自 min/max）→FUN_6f21a6f0(miny,minx,maxy,maxx) 直写
            // 四字段→FUN_6f2651d0(实例,0) 句柄注册。布局={+0x24 minY,
            // +0x28 minX, +0x2c maxY, +0x30 maxX}。
            "Rect" => {
                let (x1, y1, x2, y2) = (
                    real_arg(args, 0),
                    real_arg(args, 1),
                    real_arg(args, 2),
                    real_arg(args, 3),
                );
                let h = self.next_rect_handle;
                self.next_rect_handle = self.next_rect_handle.wrapping_add(1);
                self.rects.insert(
                    h,
                    RectRecord {
                        min_y: y1.min(y2),
                        min_x: x1.min(x2),
                        max_y: y1.max(y2),
                        max_x: x1.max(x2),
                        destroy_requested: false,
                    },
                );
                Ok(handle_slot(h))
            }
            // FUN_6f1e45f0/45d0/45b0/4590：解析→+0x24/+0x28/+0x2c/+0x30；
            // **解析失败四读恒返 0.0f**（read_bytes 定值）。
            "GetRectMinY" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self.rect_field(handle_arg(args, 0), 0).to_bits() as i32,
            }),
            "GetRectMinX" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self.rect_field(handle_arg(args, 0), 1).to_bits() as i32,
            }),
            "GetRectMaxY" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self.rect_field(handle_arg(args, 0), 2).to_bits() as i32,
            }),
            "GetRectMaxX" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self.rect_field(handle_arg(args, 0), 3).to_bits() as i32,
            }),
            // FUN_6f1ddfa0（()Hforce）：AGILE 实例借出链（E-0239 同链）→
            // FUN_6f2651d0(实例,0) 注册——产品=新 force 句柄。
            "CreateForce" => {
                let h = self.next_force_handle;
                self.next_force_handle = self.next_force_handle.wrapping_add(1);
                self.forces.insert(h, ForceRecord::default());
                Ok(handle_slot(h))
            }
            // FUN_6f1e0c70：force+玩家双解析门（任一失败静默）→
            // FUN_6f209e10：`mask |= 1<<(玩家槽&31)`——成员=force 联盟域
            // 代理 +0x78 位掩码。
            "ForceAddPlayer" => {
                if let (Some(rec), Some(slot)) = (
                    self.forces.get_mut(&handle_arg(args, 0)),
                    player_slot_of(handle_arg(args, 1)),
                ) {
                    rec.mask |= 1u32 << (slot & 31);
                }
                Ok(null_slot())
            }
            // FUN_6f1e0e50：同构→FUN_6f227050：`mask & ~(1<<槽)` 清位。
            "ForceRemovePlayer" => {
                if let (Some(rec), Some(slot)) = (
                    self.forces.get_mut(&handle_arg(args, 0)),
                    player_slot_of(handle_arg(args, 1)),
                ) {
                    rec.mask &= !(1u32 << (slot & 31));
                }
                Ok(null_slot())
            }
            // FUN_6f1e8140（Hplayer;Hforce)B：双解析门→FUN_6f21cd80 位测；
            // 失败返 0。
            "IsPlayerInForce" => {
                let v = match (
                    player_slot_of(handle_arg(args, 0)),
                    self.forces.get(&handle_arg(args, 1)),
                ) {
                    (Some(slot), Some(rec)) => (rec.mask & (1u32 << (slot & 31))) != 0,
                    _ => false,
                };
                Ok(Slot {
                    kind: slot_kind::BOOLEAN,
                    value: v as i32,
                })
            }
            // FUN_6f1e0d90（Hforce,Hboolexpr）：枚举重建核 FUN_6f211290：
            // ①入口三清——FUN_6f039900(0) 清掩码＋清计数、'bExp' 校验并持久化
            // filter 至 [force+0x38]（E-0328 Q2 核逐句 #1）；②过滤式经 is-a
            // 'bExp' 门——null／不可达／非 bExp 族＝置空（E-0211 增补Z C7；原
            // 「非空即拒」读法作废）；③[代理+0x3c] 预设门（沿留⑤）；④i∈0..11
            // 严格升序（`cmp edi,0xc; jb`——**中立槽 12..15 不探**，E-0328 勘注；
            // F5.force 活下标 0..11＝PLAYER_GET 12 次，Z-2§4）：**[player+0x270]
            // ≠0 槽状态门**→压槽 8→过滤器 vt+0x78 求值≠0→置位→弹槽 8（Z6）。
            // 可解析树臂内精确求值；含叶＝VM 在场逐候选续体站、无 VM 在场结构化
            // 拒（U1 闭合）。门序（F5.fe1..3）：力借用先于过滤借用——力句柄不
            // 解析⇒过滤式零调用；过滤借用返 0⇒置空全入；产品＝分类（只读树形、
            // 不调过滤函数）先于力门，无可观测差异——拒因先后为产品面，不改
            // （消费注记Z-4）。
            "ForceEnumPlayers" => {
                let f = handle_arg(args, 0);
                let filter = handle_arg(args, 1);
                match self.filter_in_arm(filter) {
                    FilterVerdict::Blocked(e) => Err(unsupported(name, e.what, 0x6f1e_0d90)),
                    FilterVerdict::PerCandidate => {
                        // 逐候选：力门先行（句柄不解析→静默、过滤式零调用——同核
                        // 外壳次序，E-0328 增补二 Q2；F5.fe1）→核入口三清→压槽 8
                        // →过滤→弹槽 8→置位。
                        if !self.forces.contains_key(&f) {
                            return Some(Ok(null_slot()));
                        }
                        let persisted = if filter != 0 && self.host.boolexpr_node(filter).is_some()
                        {
                            Some(filter)
                        } else {
                            None
                        };
                        if let Some(rec) = self.forces.get_mut(&f) {
                            rec.mask = 0;
                            rec.filter = persisted;
                        }
                        self.player_trig_geom.players.force_counts.insert(f, 0);
                        self.enum_start_in_arm(
                            Box::new(ForceEnumStation::new(
                                "ForceEnumPlayers",
                                0x6f1e_0d90,
                                f,
                                ForceFinish::Mask,
                            )),
                            filter,
                            (0..12i32).collect(),
                        )
                    }
                    FilterVerdict::Once(pass) => {
                        if let Some(rec) = self.forces.get_mut(&f) {
                            rec.mask = 0;
                            rec.filter = if filter != 0 && self.host.boolexpr_node(filter).is_some()
                            {
                                Some(filter)
                            } else {
                                None
                            };
                            let mut count = 0u32;
                            for i in 0..12i32 {
                                if pass
                                    && self.map_host.slot_states.get(&i).copied().unwrap_or(0) != 0
                                {
                                    rec.mask |= 1u32 << i;
                                    count += 1;
                                }
                            }
                            // 计数 cell（[force+0x40]）产品承载＝force_counts（E-0327
                            // 同格；F5.force 计数=3 对应面）。
                            self.player_trig_geom.players.force_counts.insert(f, count);
                        }
                        Ok(null_slot())
                    }
                }
            }
            // FUN_6f1e0720（C→Hfilterfunc）：FUN_6f266f90 解析核——[ctx+0x210]
            // code-id 哈希缓存查（E-0211S 同表第二次互证；hit=同 wrapper 节点
            // 复用）→新借出实例交换 node[6]+vt+0x7c(code_id) 装码→
            // FUN_6f2651d0(实例,0) 注册=**每次调用新句柄**。E-0211 增补Z Z5：
            // `Filter` 与 `Condition` 同建 CFilterFunc 叶——宿主对象域同登记
            // （可入 And/Or/Not；求值面=枚举过滤站）。
            "Filter" => {
                let code_id = handle_arg(args, 0);
                let node_seq = match self.filter_code_nodes.get(&code_id) {
                    Some(s) => *s,
                    None => {
                        let s = self.next_node_seq();
                        self.filter_code_nodes.insert(code_id, s);
                        s
                    }
                };
                let h = self.next_filter_handle;
                self.next_filter_handle = self.next_filter_handle.wrapping_add(1);
                self.filterfuncs
                    .insert(h, FilterFuncRecord { code_id, node_seq });
                self.host.attach_boolexpr(h, BoolExpr::Leaf(code_id as u32));
                Ok(handle_slot(h))
            }

            // FUN_6f1f0c10（RR→Hlocation）：AGILE 借出→{+0x24,+0x28} 写→
            // 注册（借出形第二实参=1）——产生侧单一源。
            "Location" => Ok(handle_slot(
                self.create_location(real_arg(args, 0), real_arg(args, 1)),
            )),
            // FUN_6f1e3240/6f1e3260：FUN_6f1d0010 门→[+0x24]/[+0x28]；
            // 解析失败恒返 0.0f（E-0253 §5 读侧定值）。
            "GetLocationX" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self
                    .location_of(handle_arg(args, 0))
                    .map(|l| l.x)
                    .unwrap_or(0.0)
                    .to_bits() as i32,
            }),
            "GetLocationY" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self
                    .location_of(handle_arg(args, 0))
                    .map(|l| l.y)
                    .unwrap_or(0.0)
                    .to_bits() as i32,
            }),

            // FUN_6f1df620/FUN_6f1f2dd0（E-0292 定谳＋R137 消费）：解析→
            // **vt+0x5c 槽**=延迟关系解除请求登记槽（DestroyTimer/DestroyTrigger/
            // DestroyGroup/RemoveLocation 同形）——CForce（vt 0x6f970610）/
            // CRectWar3（vt 0x6f970d94）槽23 直读 0x6f0385d0（e0290n 双读
            // d085036f）→薄壳代理桶查→真体 0x6f10a830 `[桶+0x20]==0` 幂等门
            // →CSiRequest<VPrRelation> 构造挂桶——产品=键命中置 destroy_requested
            // 一次性旗标（幂等静默），**不除名容器/不清成员掩码或边界**（已请求
            // 对象后续读侧仍命中=泵未跑行为；真回收=PrRelation 请求泵=E-0292
            // 未决①沿留）；miss（null/未知/跨域句柄）→静默 void。
            "DestroyForce" => {
                if let Some(rec) = self.forces.get_mut(&handle_arg(args, 0)) {
                    rec.destroy_requested = true;
                }
                Ok(null_slot())
            }
            "RemoveRect" => {
                if let Some(rec) = self.rects.get_mut(&handle_arg(args, 0)) {
                    rec.destroy_requested = true;
                }
                Ok(null_slot())
            }
            _ => return None,
        })
    }
}
