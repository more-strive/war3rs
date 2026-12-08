//! 世界帧输入态机（E-0335 Q3 slot9/10/11/12＋门翻转体 0x6f34ebd0 消费；纯核
//! 状态机——域偏移按 raw 写站承载，宿主读数显式供给）。
//!
//! # 证据链（E-0335 Q3；锚常量单一源=[`super::layout_anchors`]）
//!
//! - **slot10=FUN_6f3683f0**（逐鼠标事件世界拾取）：`[事件+0x24/0x28]` 坐标→
//!   FUN_6f0bd460 rect（E-0244 事实⑤ 同体）→**拾取门 `[wf+0x1c4]≠0 ∨
//!   [wf+0x390]≥0.12`**→FUN_6f36ec40；调用方=帧树递归分发 0x6f0996e0。
//! - **slot11=FUN_6f368480**（鼠标状态更新）：**节流累积复位 `[wf+0x390]+=
//!   [wf+0x23c]`、`[wf+0x23c]=0`**＋FUN_6f35ebe0/0x6f30d610/0x6f186d60（时间
//!   槽对，E-0332 S5.1/5.2 同款）＋经 `[wf+0x19c]→[+0x34]`＝本机玩家
//!   CSelectionWar3 刷 UI（选容器 UI 刷新边）。
//! - **slot9=0x6f099210**（帧基「鼠标状态更新」序列）：连调 `[vt+0x2c]`→
//!   `[vt+0x30]`→`[vt+0x34]`（slot11→slot12→slot13）。
//! - **门翻转体 0x6f34ebd0**（E-0328 Enable*Select 三旗邻体，ret 0xc）两向写：
//!   `arg0≠0→[wf+0x1c0]=0＋FUN_6f36c240＋[wf+0x1c4]=1`（开）；
//!   `arg0==0→FUN_6f36c240＋[wf+0x1b4] 非零则 call [eax+0x28]（取消框选形）
//!   ＋[wf+0x1c0]=1＋[CGameUI+0x1ac]=0`（关）。
//!
//! - **slot10 单次分派**（[`world_pickup_dispatch`]；窗口=E-0313 增补 FHDRV-EV3 §A
//!   0x6f3683f0–0x6f368478 逐字，摘要 `e0313g-fhdrv-ev2-static.txt` §3）：
//!   事件坐标[+0x24/+0x28]→L2 布局矩形查询（`lea ecx,[esi+0xb4]`＋FUN_6f0bd460，
//!   站 0x6f36841c）→L3 节流门（0x6f368421/42c/434/43b）→放行才 FUN_6f36ec40
//!   （0x6f368457）→L4 尾段矩形自测 FUN_6f0a22b0（0x6f368461）→返回 EDI。
//!
//! # 返回值顺序与「三查询 OR」勘误（不改他档原文）
//!
//! - 序：①首个矩形查询结果进 EDI（0x6f368428 `mov edi,eax`）；②节流门放行后
//!   0x6f36845c `mov edi,eax` 把 FUN_6f36ec40 返值**覆盖**到 EDI；③末段
//!   FUN_6f0a22b0 非零时 0x6f368468 `mov ecx,1`＋0x6f36846d `cmovne edi,ecx`
//!   再把 EDI 置 1；④0x6f368470 `mov eax,edi` / `ret 4`。
//! - **勘误**：E-0313 §A 与 FHDRV-EV3 摘要 §1 的「三查询 OR」概述不合字节——
//!   窗口内无任何 `or` 写回，L3 是整寄存器覆盖、L4 只在非零时强制置 1。净效果
//!   恰为 `pickup≠0 ∨ rect_hit`，只因 L4 与 L2 判**同一**矩形谓词（同
//!   `[wf+0xb4]`、同点），L4 非零 ⇔ L2 非零；但「门开放且拾取返 0 覆盖首个
//!   矩形命中」是真实中间态，故 [`WorldPickupOutcome::edi_after_pickup`] 显式
//!   保留覆盖后的值。
//!
//! # 边界（未证不实现）
//!
//! - `[wf+0x1c0]`/`[wf+0x1c4]`/`[CGameUI+0x1ac]` 的业务语义未证（域偏移按
//!   raw 写站承载；开向写 c4=1、关向**不写 c4**——raw 只证两向已列写站）。
//! - slot10 的 FUN_6f36ec40 拾取内层深体不归本窗（含第三写站 0x6f36ef68 与
//!   缓存坐标第二臂 FUN_6f36f210）＝显式回调；FUN_6f0a22b0 深体其余门位亦未
//!   转录＝显式回调，[`cframe_slot10_rect_self_test`] 只承载已证的「同点同矩形
//!   再判」形状。
//! - slot12 的 21 光标形状逐形语义不在本刀（kind 清单在 E-0335 文本、消费面
//!   未闭）——只落门与序列。
//! - 取消框选调用 `[eax+0x28]`＝slot10（E-0328 取消框选槽，模式族 vt[10] 同
//!   槽位域）——对象与模式链接线未闭，记录为布尔边不建模调用。

use super::layout_anchors::wf_slots;
use crate::glue::mousehit::{rect_contains, HitRect};

/// 节流门限（[wf+0x390]≥0.12 秒；slot10 拾取门第二支）。
pub const THROTTLE_GATE_SECS: f32 = 0.12;

/// 世界帧输入域状态（被追踪域的显式承载面——读数/写入全经本结构，不冒充
/// 引擎实例；各域语义注记见模块头边界）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WorldFrameInputState {
    /// `[wf+0x1c0]`（门翻转体两向写站域；业务语义未证，按域承载）。
    pub f1c0: u32,
    /// `[wf+0x1c4]`（slot10 拾取门标志；开向写 1）。
    pub f1c4: u32,
    /// `[wf+0x1b4]`（关向取消框选对象域；非零→取消框选调用边）。
    pub f1b4: u32,
    /// `[wf+0x19c]`（slot11 刷 UI 边的选容器指针域——本机玩家 CSelectionWar3）。
    pub f19c: u32,
    /// `[wf+0x23c]`（节流步进累加域）。
    pub throttle_step: f32,
    /// `[wf+0x390]`（节流累积域；slot10 第二支门限读数）。
    pub throttle_acc: f32,
    /// `[CGameUI+0x1ac]`（关向写 0；业务语义未证）。
    pub cgameui_f1ac: u32,
}

/// slot10 拾取门（FUN_6f3683f0 门段）：`[wf+0x1c4]≠0 ∨ [wf+0x390]≥0.12`。
///
/// 站 0x6f368421 `cmp [esi+0x1c4],0` / 0x6f368434 `comiss xmm0,[0x6f98dffc]`
/// ＋0x6f36843b `jb 0x6f36845e`：`<` 才跳过，等值放行；**NaN 无序时 CF=1 故
/// `jb` 取跳**（跳过拾取）——与 `>=` 在 NaN 下同为假，语义对合。
pub fn world_pickup_gate(s: &WorldFrameInputState) -> bool {
    s.f1c4 != 0 || s.throttle_acc >= THROTTLE_GATE_SECS
}

// ─────────────────────────
// slot10 世界拾取单次分派（0x6f3683f0）
// ─────────────────────────

/// 事件坐标（`[事件+0x24]`=u／`[事件+0x28]`=v；站 0x6f368401/40b）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldPickupPoint {
    pub u: f32,
    pub v: f32,
}

/// wf 布局子对象矩形门（`[wf+0xb4]`）：`valid`=`[+0xb4]+0x54`（E-0297 事实㉓：
/// 已求值且与屏有交），`rect`=`[+0x48,+0x50]×[+0x44,+0x4c]` 闭区间。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldPickupRectGate {
    pub valid: bool,
    pub rect: HitRect,
}

impl WorldPickupRectGate {
    /// L2 矩形谓词（FUN_6f0bd460）：`[+0x54]` 门→闭区间包含（E-0244 事实⑤）。
    pub fn hit(&self, p: WorldPickupPoint) -> bool {
        self.valid && rect_contains(&self.rect, p.u, p.v)
    }
}

/// 尾段矩形自测壳（FUN_6f0a22b0＝CFrame 槽10）的**已证形状**：`add ecx,0xb4`
/// →FUN_6f0bd460，即对同一点、同一矩形再判一次（E-0297 事实㉓／E-0244 事实⑤）。
/// 深体其余门位未转录——需要差异语义时由调用方换回调。
pub fn cframe_slot10_rect_self_test(p: WorldPickupPoint, gate: &WorldPickupRectGate) -> u32 {
    gate.hit(p) as u32
}

/// slot10 站序（审计；[`world_pickup_dispatch`] 逐站记录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldPickupStep {
    /// L2：布局矩形查询（0x6f36841c）。
    LayoutRect,
    /// L3：节流门（0x6f368421/42c/434/43b）。
    ThrottleGate,
    /// L3：世界拾取内层 FUN_6f36ec40（0x6f368457；仅门放行）。
    Pickup,
    /// L4：尾段矩形自测 FUN_6f0a22b0（0x6f368461；恒调用）。
    TailRect,
}

/// 单次分派结果（含 EDI 中间态——覆盖路径可审计）。
#[derive(Debug, Clone, PartialEq)]
pub struct WorldPickupOutcome {
    /// L2 首个矩形查询结果（进 EDI，站 0x6f368428）。
    pub rect_hit: bool,
    /// L3 节流门放行（0x6f368421/43b）。
    pub gate_open: bool,
    /// FUN_6f36ec40 返值（`None`＝门未开未调用）。
    pub pickup_result: Option<u32>,
    /// 覆盖后 EDI（0x6f36845c；门未开＝rect_hit 原值）。
    pub edi_after_pickup: u32,
    /// L4 尾查询返值（0x6f368461）。
    pub tail_rect_result: u32,
    /// 最终返回值（0x6f368470 `mov eax,edi`）。
    pub result: u32,
    /// 实际站序（门未开时无 [`WorldPickupStep::Pickup`]）。
    pub steps: Vec<WorldPickupStep>,
}

/// slot10 单次分派入口（FUN_6f3683f0）：事件坐标＋矩形门＋三查询站序。
///
/// 站序固定＝`LayoutRect→ThrottleGate[→Pickup]→TailRect`；`pickup`＝世界拾取
/// 内层（FUN_6f36ec40，深体不归本窗），`tail_rect_self_test`＝尾段矩形自测
/// （FUN_6f0a22b0；缺省用 [`cframe_slot10_rect_self_test`]）。
pub fn world_pickup_dispatch<P, T>(
    s: &WorldFrameInputState,
    point: WorldPickupPoint,
    gate: WorldPickupRectGate,
    mut pickup: P,
    mut tail_rect_self_test: T,
) -> WorldPickupOutcome
where
    P: FnMut(WorldPickupPoint) -> u32,
    T: FnMut(WorldPickupPoint, &WorldPickupRectGate) -> u32,
{
    let mut steps = Vec::with_capacity(4);
    steps.push(WorldPickupStep::LayoutRect);
    let rect_hit = gate.hit(point);
    let mut edi = u32::from(rect_hit);

    steps.push(WorldPickupStep::ThrottleGate);
    let gate_open = world_pickup_gate(s);

    let mut pickup_result = None;
    if gate_open {
        steps.push(WorldPickupStep::Pickup);
        let r = pickup(point);
        // 站 0x6f36845c `mov edi,eax`：整寄存器覆盖（非 OR）。
        edi = r;
        pickup_result = Some(r);
    }
    let edi_after_pickup = edi;

    steps.push(WorldPickupStep::TailRect);
    let tail_rect_result = tail_rect_self_test(point, &gate);
    if tail_rect_result != 0 {
        // 站 0x6f368468 `mov ecx,1`＋0x6f36846d `cmovne edi,ecx`。
        edi = 1;
    }

    WorldPickupOutcome {
        rect_hit,
        gate_open,
        pickup_result,
        edi_after_pickup,
        tail_rect_result,
        result: edi,
        steps,
    }
}

/// slot11 节流累积复位（FUN_6f368480 门段）：`acc += step; step = 0`；
/// 返回复位后累积值。
pub fn throttle_reset(s: &mut WorldFrameInputState) -> f32 {
    s.throttle_acc += s.throttle_step;
    s.throttle_step = 0.0;
    s.throttle_acc
}

/// slot11 选容器 UI 刷新边读数（FUN_6f368480：经 `[wf+0x19c]→[+0x34]`）——
/// 非空即有本机玩家 CSelectionWar3 刷 UI 边（对象/接线域未闭，布尔承载）。
pub fn selection_ui_refresh_pending(s: &WorldFrameInputState) -> bool {
    s.f19c != 0
}

/// slot9 连调序（帧基 0x6f099210：`[vt+0x2c]→[vt+0x30]→[vt+0x34]`＝
/// slot11→slot12→slot13）。
pub const SLOT9_CALL_SEQ: [u32; 3] = [0x2c, 0x30, 0x34];

/// 门翻转方向（arg0 两向）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateFlip {
    /// `arg0≠0`＝开。
    Enable,
    /// `arg0==0`＝关。
    Disable,
}

/// 门翻转执行记录（两向已证写站的逐站账；审计面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GateFlipRecord {
    /// helper FUN_6f36c240 调用（两向皆调）。
    pub helper_called: bool,
    /// `[wf+0x1c0]` 写值（两向各写：开=0 / 关=1）。
    pub f1c0_write: Option<u32>,
    /// `[wf+0x1c4]` 写值（仅开向写 1；关向 raw 无写站=不写）。
    pub f1c4_write: Option<u32>,
    /// 取消框选调用边（仅关向：`[wf+0x1b4]≠0 → call [eax+0x28]`）。
    pub cancel_boxselect_called: bool,
    /// `[CGameUI+0x1ac]` 写值（仅关向写 0）。
    pub cgameui_f1ac_write: Option<u32>,
}

/// 门翻转体 0x6f34ebd0 两向写（E-0328 Enable*Select 邻体逐句转录）。
pub fn gate_flip(s: &mut WorldFrameInputState, dir: GateFlip) -> GateFlipRecord {
    match dir {
        GateFlip::Enable => {
            s.f1c0 = 0;
            s.f1c4 = 1;
            GateFlipRecord {
                helper_called: true,
                f1c0_write: Some(0),
                f1c4_write: Some(1),
                cancel_boxselect_called: false,
                cgameui_f1ac_write: None,
            }
        }
        GateFlip::Disable => {
            let cancel = s.f1b4 != 0;
            s.f1c0 = 1;
            s.cgameui_f1ac = 0;
            GateFlipRecord {
                helper_called: true,
                f1c0_write: Some(1),
                f1c4_write: None,
                cancel_boxselect_called: cancel,
                cgameui_f1ac_write: Some(0),
            }
        }
    }
}

/// 门翻转体 VA（引 [`wf_slots::FN_GATE_FLIP`] 单一源——本模块零复制）。
pub const FN_GATE_FLIP: u32 = wf_slots::FN_GATE_FLIP;

#[cfg(test)]
mod tests {
    use super::*;

    /// slot10 拾取门两支（[wf+0x1c4]≠0 ∨ acc≥0.12）。
    #[test]
    fn pickup_gate_two_arms() {
        let mut s = WorldFrameInputState::default();
        assert!(!world_pickup_gate(&s), "两支皆空");
        s.throttle_acc = 0.11;
        assert!(!world_pickup_gate(&s), "累积未达门限");
        s.throttle_acc = THROTTLE_GATE_SECS;
        assert!(world_pickup_gate(&s), "累积达 0.12");
        s.throttle_acc = 0.0;
        s.f1c4 = 1;
        assert!(world_pickup_gate(&s), "c4 标志支");
    }

    /// slot11 节流累积复位（acc+=step; step=0）与刷 UI 边。
    #[test]
    fn throttle_accum_reset() {
        let mut s = WorldFrameInputState {
            throttle_acc: 0.05,
            throttle_step: 0.08,
            f19c: 7,
            ..Default::default()
        };
        assert_eq!(throttle_reset(&mut s), 0.13);
        assert_eq!(s.throttle_step, 0.0);
        assert_eq!(s.throttle_acc, 0.13);
        assert!(selection_ui_refresh_pending(&s));
        s.f19c = 0;
        assert!(!selection_ui_refresh_pending(&s));
        // 复位后门限对拍：0.05+0.08=0.13≥0.12 → 门开（与 54 断言摘要
        // 「0.12s 节流门」口径一致）。
        assert!(world_pickup_gate(&s));
    }

    /// 门翻转两向写站（开={c0=0,c4=1}；关={helper,取消边,c0=1,1ac=0}）。
    #[test]
    fn gate_flip_two_direction_writes() {
        let mut s = WorldFrameInputState {
            f1b4: 9,
            ..Default::default()
        };
        let rec = gate_flip(&mut s, GateFlip::Enable);
        assert_eq!(rec.f1c0_write, Some(0));
        assert_eq!(rec.f1c4_write, Some(1));
        assert!(!rec.cancel_boxselect_called);
        assert_eq!(s.f1c0, 0);
        assert_eq!(s.f1c4, 1);
        let rec2 = gate_flip(&mut s, GateFlip::Disable);
        assert_eq!(rec2.f1c0_write, Some(1));
        assert_eq!(rec2.f1c4_write, None, "关向无 c4 写站（raw 只证两向已列）");
        assert!(rec2.cancel_boxselect_called, "f1b4≠0 → 取消框选边");
        assert_eq!(rec2.cgameui_f1ac_write, Some(0));
        assert_eq!(s.f1c0, 1);
        assert_eq!(s.cgameui_f1ac, 0);
        // f1b4 空→无取消边。
        s.f1b4 = 0;
        let rec3 = gate_flip(&mut s, GateFlip::Disable);
        assert!(!rec3.cancel_boxselect_called);
    }

    /// slot9 连调序与锚单一源（vt 偏移序=slot11→12→13）。
    #[test]
    fn slot9_sequence_and_anchors() {
        assert_eq!(SLOT9_CALL_SEQ, [0x2c, 0x30, 0x34]);
        assert_eq!(FN_GATE_FLIP, wf_slots::FN_GATE_FLIP);
        assert_eq!(FN_GATE_FLIP, 0x6f34_ebd0);
        // slot 序与 vt 偏移换算对合（slot n=vt+4n）。
        assert_eq!(wf_slots::SLOT10_WORLD_PICKUP, 0x6f36_83f0);
        assert_eq!(wf_slots::SLOT11_STATE_UPDATE, 0x6f36_8480);
    }

    fn gate_full() -> WorldPickupRectGate {
        WorldPickupRectGate {
            valid: true,
            rect: HitRect {
                x0: 0.0,
                x1: 1.0,
                y0: 0.0,
                y1: 1.0,
            },
        }
    }

    /// 站序＋覆盖路径：门开＋拾取返 0 ⇒ 覆盖首矩形命中，尾查询再置 1。
    #[test]
    fn dispatch_overwrite_then_tail_restore() {
        let s = WorldFrameInputState {
            f1c4: 1,
            ..Default::default()
        };
        let p = WorldPickupPoint { u: 0.25, v: 0.75 };
        let out = world_pickup_dispatch(
            &s,
            p,
            gate_full(),
            |pt| {
                assert_eq!(pt, p);
                0
            },
            cframe_slot10_rect_self_test,
        );
        assert!(out.rect_hit);
        assert!(out.gate_open);
        assert_eq!(out.pickup_result, Some(0));
        assert_eq!(out.edi_after_pickup, 0, "0x6f36845c 覆盖非 OR");
        assert_eq!(out.tail_rect_result, 1);
        assert_eq!(out.result, 1);
        assert_eq!(
            out.steps,
            vec![
                WorldPickupStep::LayoutRect,
                WorldPickupStep::ThrottleGate,
                WorldPickupStep::Pickup,
                WorldPickupStep::TailRect
            ]
        );
    }

    /// NaN 无序（comiss CF=1 ⇒ jb 跳过）与门未开不调拾取。
    #[test]
    fn dispatch_nan_and_closed_gate() {
        let s = WorldFrameInputState {
            throttle_acc: f32::NAN,
            ..Default::default()
        };
        let p = WorldPickupPoint { u: 0.5, v: 0.5 };
        let out = world_pickup_dispatch(
            &s,
            p,
            gate_full(),
            |_| panic!("NaN 门限不应调用拾取"),
            cframe_slot10_rect_self_test,
        );
        assert!(!out.gate_open);
        assert_eq!(out.pickup_result, None);
        assert_eq!(out.edi_after_pickup, 1, "门未开保留矩形查询值");
        assert_eq!(out.result, 1);
        assert_eq!(out.steps.len(), 3);
    }
}
