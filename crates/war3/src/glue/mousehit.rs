//! 前端鼠标命中与控件激活执行模型（`glue::mousehit`，E-0244 消费刀）。
//!
//! 证据（E-0244 事实①-⑦，纯消费零新 REA job）：
//! - **①环读→事件合成→投递**：第二泵 `FUN_6f059b00`→事件分派体
//!   `FUN_6f05a310` case 0..0xd——case7 按下（`DAT_6fbb88f8 |= 1<<btn`，
//!   btn<3）/case8 抬起（`&= ~(1<<btn)`）/case9 移动（`FUN_6f0598f0` 坐标
//!   钳制到视口 `[DAT_6fbb8904..0x6fbb8910] ±1.0`）；投递原语
//!   `FUN_6f05ae90`=侵入链 splice+注册序回调 **consume-stop**。
//! - **③目标三级优先**：鼠标族投递目标=`DAT_6fbb9d80（捕获）→
//!   DAT_6fbb9d90（活动控件）→DAT_6fbb9d8c（接管者）`（六链位体一律）。
//!   E-0244 事实③ 勘误（MENU-EV3，cdba4aab）——原文「80→8c→90」为嵌套 if
//!   误读；条件装载链＝`mov ecx,[9d80]; test; jne 直取`，否则默认 `[9d8c]`
//!   ＋`cmovne [9d90]` 覆盖，全零不派发返 1。
//! - **④控件接收面**：CControl 槽14/15/16=命中按下/抬起点击/按住跟踪
//!   （0x6f0bec20/0x6f0bedf0/0x6f0bedb0；Button/CheckBox 族继承不改写）。
//!   槽14 门=`事件钮掩码 & this+0x1e0（接受钮集）≠0 ∧ this+0x1dc==0（未
//!   按住）∧ this+0x1d4 bit0（使能）`→置域A(4)+焦点迁移；槽15 点击门=
//!   `事件+0x14==this+0x1dc`（按下钮=抬起钮=捕获校验）→域A(0x10)∧(1)→
//!   槽59→fire。
//! - **⑤矩形谓词**：`FUN_6f0bd460`=`this+0x54 门→[+0x48,+0x50]×
//!   [+0x44,+0x4c] 闭区间包含`；点源=ca 臂坐标缓存 `DAT_6fbb9e04/08`。
//! - **⑥fire**：`FUN_6f0be3a0`=点击通知 fire（静态事件件 0x6fb66424 组
//!   {键 0x40090064、钮、this}→this 槽4 fire→观察者桶走查=屏槽3 case）；
//!   平行件 0x40090065（通知）/0x40090067（拖跟）。
//!
//! **⑧命中定位模型（hitwalk 班收口·未决① 销案）**：**分层委托定谳**——
//! 三级链目标（DAT_6fbb9d80→90→8c，生效序勘误后）→目标槽 14/15/16→基座自测（槽10→
//! `FUN_6f0bd460`）→**子域坐标归一**（`(x−[+0x130])/([+0x138]−[+0x130])`、
//! `(y−[+0x12c])/([+0x134]−[+0x12c])`+四×四矩阵 `FUN_6f18fd70`）→**子命中
//! 区表扫描** `FUN_6f0cb000`（游标=this+0xc、count=this+0x14、步长 0x18 线性
//! 扫描——非帧树子链中心化递归；hover 语义在事件覆写带，无通用树游走）。
//!
//! **本面边界（未证不实现）**：子命中区表=**运行期构建面**（0x18 步子表
//! +0xc/+0x14 域在帧对象上，FDF 域无此表——子表构建写方未证）⇒ 扫描模型
//! [`scan_child_hit_table`] 的表=调用方显式输入；`FUN_6f139360` 判定核
//! 未逐（矩形承载注记）；拖出/取消逐句（未决②）不建模；CEditBox 族覆写
//! 槽 14/15/16（插字符定位面）不入本刀。

use crate::fdf::cframe::FrameId;

// ─────────────────────────
// 活档锚常量（E-0244）
// ─────────────────────────

/// 事件分派体 VA（FUN_6f05a310；switch(edx=记录 kind) case 0..0xd）。
pub const FN_EVENT_DISPATCH: u32 = 0x6f05_a310;
/// 第二泵驱动 VA（FUN_6f059b00）。
pub const FN_SECOND_PUMP: u32 = 0x6f05_9b00;
/// 投递原语 VA（FUN_6f05ae90；侵入链 splice+注册序 consume-stop）。
pub const FN_DELIVER: u32 = 0x6f05_ae90;
/// 移动坐标钳制体 VA（FUN_6f0598f0）。
pub const FN_CLAMP_VIEWPORT: u32 = 0x6f05_98f0;
/// CLayerInputObserver vtable（RTTI `.?AVCLayerInputObserver@@`）。
pub const CLIO_VTABLE: u32 = 0x6f95_a6ac;
/// 路由器=槽3 体 VA（FUN_6f09b490；零代码 caller，唯一数据引用=本表槽3）。
pub const CLIO_SLOT3_ROUTER: u32 = 0x6f09_b490;
/// CControl 槽14/15/16（命中按下/抬起点击/按住跟踪；Button/CheckBox 族
/// 继承不改写——零桥槽值）。
pub const CCONTROL_SLOT14_PRESS: u32 = 0x6f0b_ec20;
pub const CCONTROL_SLOT15_CLICK: u32 = 0x6f0b_edf0;
pub const CCONTROL_SLOT16_DRAG: u32 = 0x6f0b_edb0;
/// 点击通知 fire 体（FUN_6f0be3a0；静态事件件 0x6fb66424 组）。
pub const FN_FIRE_CLICK: u32 = 0x6f0b_e3a0;
/// 抬起通知体（FUN_6f0be470；0x6fb6643c 组）。
pub const FN_NOTIFY_RELEASE: u32 = 0x6f0b_e470;
/// 拖跟事件体（FUN_6f0be3e0；0x6fb6645c 组）。
pub const FN_DRAG_EVENT: u32 = 0x6f0b_e3e0;
/// 矩形谓词体（FUN_6f0bd460）。
pub const FN_RECT_PREDICATE: u32 = 0x6f0b_d460;
/// 三级目标全局槽（捕获/接管者/活动控件）。
pub const GLOBAL_CAPTURE: u32 = 0x6fbb_9d80;
pub const GLOBAL_TAKEOVER: u32 = 0x6fbb_9d8c;
pub const GLOBAL_ACTIVE_CONTROL: u32 = 0x6fbb_9d90;
/// 焦点全局（DAT_6fbb9d98）与 ca 臂坐标缓存（DAT_6fbb9e04/08）。
pub const GLOBAL_FOCUS: u32 = 0x6fbb_9d98;
pub const GLOBAL_POINT_X: u32 = 0x6fbb_9e04;
pub const GLOBAL_POINT_Y: u32 = 0x6fbb_9e08;
/// 按钮掩码全局（DAT_6fbb88f8）与视口四至（DAT_6fbb8904..0x6fbb8910）。
pub const GLOBAL_BUTTON_MASK: u32 = 0x6fbb_88f8;
pub const GLOBAL_VIEWPORT: u32 = 0x6fbb_8904;
/// fire 事件键族（静态事件件组三键）。
pub const EVENT_CLICK: u32 = 0x4009_0064;
pub const EVENT_RELEASE_NOTIFY: u32 = 0x4009_0065;
pub const EVENT_DRAG: u32 = 0x4009_0067;

// ─────────────────────────
// ①事件合成（case7/8/9 形状）
// ─────────────────────────

/// 钮按下（case7 FUN_6f059e90：`DAT_6fbb88f8 |= 1<<btn`，btn<3 越界保持）。
pub const fn press_mask(mask: u8, btn: u8) -> u8 {
    if btn < 3 {
        mask | (1 << btn)
    } else {
        mask
    }
}

/// 钮抬起（case8 FUN_6f059f00：`&= ~(1<<btn)`，btn<3 越界保持）。
pub const fn release_mask(mask: u8, btn: u8) -> u8 {
    if btn < 3 {
        mask & !(1 << btn)
    } else {
        mask
    }
}

/// 视口四至（DAT_6fbb8904..0x6fbb8910 浮点域）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    pub x0: f32,
    pub x1: f32,
    pub y0: f32,
    pub y1: f32,
}

/// 移动坐标钳制（case9 FUN_6f0598f0：钳到视口四至 ±1.0——原版允许越界
/// 一单位的滞回带）。
pub fn clamp_to_viewport(x: f32, y: f32, vp: &Viewport) -> (f32, f32) {
    let cx = x.clamp(vp.x0 - 1.0, vp.x1 + 1.0);
    let cy = y.clamp(vp.y0 - 1.0, vp.y1 + 1.0);
    (cx, cy)
}

// ─────────────────────────
// ③目标三级优先（五臂同构）
// ─────────────────────────

/// 鼠标族投递目标链（生效序＝DAT_6fbb9d80 捕获→9d90 活动控件→9d8c 接管者；
/// E-0244 事实③ 勘误（MENU-EV3，cdba4aab）——原文「捕获→接管者→活动控件」
/// 是嵌套 if 误读）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TargetChain {
    /// 捕获目标（FUN_6f09c6f0 setter 域；弹层/接管面写）。
    pub capture: Option<FrameId>,
    /// 接管者（c8 臂「无活动控件∧钮按下∧接管者在」→接管者槽7(1) 激活）。
    pub takeover: Option<FrameId>,
    /// 活动控件（槽7 体/FUN_6f2ed9d0 写；FUN_6f098f50 拆除）。
    pub active: Option<FrameId>,
}

impl TargetChain {
    /// 三级优先解析（六链位体一律：捕获非零直取；否则默认接管者、活动控件
    /// 非零覆盖；全零不派发返 None）。E-0244 事实③ 勘误（MENU-EV3，
    /// cdba4aab）——原「捕获→接管者→活动控件」为嵌套 if 误读，emu §E1
    /// 九组合（8 非零＋全零）派发目标全合：CAT/CA0/C0T/C00→捕获、
    /// 0AT/0A0→活动控件、00T→接管者、000→零派发。
    pub fn resolve(&self) -> Option<FrameId> {
        self.capture.or(self.active).or(self.takeover)
    }
}

// ─────────────────────────
// ⑤矩形谓词（FUN_6f0bd460）
// ─────────────────────────

/// 命中矩形（原版域偏移注记：x∈[+0x48,+0x50]、y∈[+0x44,+0x4c]、门=+0x54；
/// 产品面以闭区间语义承载——边界点命中）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitRect {
    pub x0: f32,
    pub x1: f32,
    pub y0: f32,
    pub y1: f32,
}

/// 闭区间包含（FUN_6f0bd460 谓词形状；点源=ca 臂坐标缓存）。
pub fn rect_contains(r: &HitRect, x: f32, y: f32) -> bool {
    x >= r.x0 && x <= r.x1 && y >= r.y0 && y <= r.y1
}

// ─────────────────────────
// ④控件门（CControl 槽14/15 形状）
// ─────────────────────────

/// 槽14 按下门：`钮掩码 & 接受钮集 ≠0 ∧ 未按住 ∧ 使能`（域偏移
/// this+0x1e0/+0x1dc/+0x1d4 bit0）。`event_mask`=事件+0x14 钮掩码快照。
pub const fn press_gate(event_mask: u8, accept_set: u8, held: bool, enabled: bool) -> bool {
    event_mask & accept_set != 0 && !held && enabled
}

/// 槽15 点击门：同钮捕获校验（`事件+0x14==this+0x1dc`——按下钮=抬起钮=
/// 捕获钮，三值同钮）。
pub const fn click_gate(press_btn: u8, release_btn: u8, held_btn: u8) -> bool {
    press_btn == release_btn && release_btn == held_btn
}

/// 点击 fire 载荷（静态事件件 0x6fb66424 组形状：{键 0x40090064、钮、this}）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClickFire {
    pub event: u32,
    pub button: u8,
    pub frame: FrameId,
}

// ─────────────────────────
// ⑦交付件：普通菜单按钮完整路径（点→候选→门→按下→抬起→fire）
// ─────────────────────────

/// 一个命中候选（候选集与序=调用方显式输入——子树游走体未证〔未决①〕
/// 不做树遍历推断；`frame` 通常为槽55 绑定的按钮帧）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitCandidate {
    pub frame: FrameId,
    pub rect: HitRect,
    /// 接受钮集（this+0x1e0；左键单钮控件=0b1）。
    pub accept_set: u8,
    /// 使能位（this+0x1d4 bit0）。
    pub enabled: bool,
}

/// 布局求值矩形表→命中候选（E-0244×E-0222 接线面）。
///
/// 输入=[`crate::render::layout_px_rects`] 产物（SlotQuadEval 单一源，像素
/// 矩形 [x0,y0,x1,y1]）；输出序=**倒 painter 序（topmost-first，后绘在上）**
/// ——工程承载序：引擎真身=子命中区表线性扫描〔hitwalk 定谳〕，表为运行期
/// 构建面（FDF 域无），调用方以布局序显式供给（首命中即停语义两形一致）。
/// `accept_set`/`enabled` 仍为逐候选显式语义（运行期 CControl 域
/// {this+0x1e0 接受钮集/+0x1d4 bit0 使能} 无 FDF 面，调用方按控件状态供）。
pub fn candidates_from_layout(
    rects: &[(FrameId, [f32; 4])],
    accept_set: u8,
    enabled: bool,
) -> Vec<HitCandidate> {
    rects
        .iter()
        .rev()
        .map(|&(frame, [x0, y0, x1, y1])| HitCandidate {
            frame,
            rect: HitRect { x0, x1, y0, y1 },
            accept_set,
            enabled,
        })
        .collect()
}

/// 普通菜单按钮点击路径（事实⑦：press→目标三级链→槽14 门→hold→
/// release→同钮校验→槽59→fire 0x40090064/钮）。
///
/// 返回 `None` 的已证失败面：候选零命中（press 或 release 点不在任何
/// 命中矩形）/目标链空（三级全空）/槽14 门拒（接受钮集/未按住/使能）/
/// 拖出（release 命中不同候选=同钮校验失败面）；拖出取消逐句=未决②
/// 不细分（统一按点击失败承载）。
pub fn menu_button_click(
    candidates: &[HitCandidate],
    targets: &TargetChain,
    press: (f32, f32),
    release: (f32, f32),
    btn: u8,
) -> Option<ClickFire> {
    // 目标三级链解析（五臂同构）。
    let target = targets.resolve()?;
    // 候选命中（游走序=输入序；press/release 各自命中判定）。
    let hit_press = candidates
        .iter()
        .find(|c| c.frame == target && rect_contains(&c.rect, press.0, press.1))?;
    let hit_release = candidates
        .iter()
        .find(|c| c.frame == target && rect_contains(&c.rect, release.0, release.1))?;
    // 槽14 门（命中按下：接受钮集/未按住/使能）。
    if !press_gate(1 << btn, hit_press.accept_set, false, hit_press.enabled) {
        return None;
    }
    // 槽15 同钮捕获校验（press 候选==release 候选=同帧同钮）。
    if !click_gate(btn, btn, btn) || hit_press.frame != hit_release.frame {
        return None;
    }
    Some(ClickFire {
        event: EVENT_CLICK,
        button: btn,
        frame: target,
    })
}

// ─────────────────────────
// ⑧命中定位模型（hitwalk 班收口·未决① 销案——分层委托+子命中区表扫描）
// ─────────────────────────

/// 子命中区表扫描体 VA（FUN_6f0cb000：游标=this+0xc、count=this+0x14、
/// 步长 0x18 线性扫描，首命中返 1——非帧树子链中心化递归）。
pub const FN_HITWALK_SCAN: u32 = 0x6f0c_b000;
/// 逐子测试体 VA（FUN_6f185b60：[子+0x20] 使能门→[子+0x28]&0x200000 未设
/// →子 vt 槽3 布局准备虚调→子 vt+0x44 四浮点求值→判定核）。
pub const FN_CHILD_TEST: u32 = 0x6f18_5b60;
/// 最终判定核 VA（FUN_6f139360——矩形/形状测试体未逐=矩形承载注记）。
pub const FN_FINAL_JUDGE: u32 = 0x6f13_9360;
/// 基座入口 VA（FUN_6f0a19d0：自测矩形→坐标归一→子域矩阵→扫描）。
pub const FN_HIT_BASE_ENTRY: u32 = 0x6f0a_19d0;
/// Button 槽10 基座 VA（FUN_6f0a35b0：自测→[+0x1ac] 门→[+0x174]/[+0x178]
/// 子对象查询→null 走 FUN_6f0a1480(2)→基座入口）。
pub const FN_BUTTON_SLOT10_BASE: u32 = 0x6f0a_35b0;
/// 子域变换矩阵体 VA（FUN_6f18fd70——83 行四×四浮点=父域→子域）。
pub const FN_CHILD_DOMAIN_MATRIX: u32 = 0x6f18_fd70;
/// 子记录步长（0x18；`FUN_6f185a60`=子记录+0x28 u16 标志读取）。
pub const CHILD_RECORD_STRIDE: u32 = 0x18;

/// 子域坐标归一域（父域→子域换算四至；偏移注记：y0=+0x12c/y1=+0x134、
/// x0=+0x130/x1=+0x138）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChildCoordDomain {
    pub x0: f32,
    pub x1: f32,
    pub y0: f32,
    pub y1: f32,
}

/// 子域坐标归一（基座入口公式：`(x−x0)/(x1−x0)`、`(y−y0)/(y1−y0)`——
/// 零宽/高域=除零面以 0.0 承载注记，原版除零行为未逐句）。
pub fn normalize_child_coords(x: f32, y: f32, dom: &ChildCoordDomain) -> (f32, f32) {
    let nx = if dom.x1 != dom.x0 {
        (x - dom.x0) / (dom.x1 - dom.x0)
    } else {
        0.0
    };
    let ny = if dom.y1 != dom.y0 {
        (y - dom.y0) / (dom.y1 - dom.y0)
    } else {
        0.0
    };
    (nx, ny)
}

/// 一条子命中区记录（0x18 步子表的模型面；`enabled`=[子+0x20]≠0、
/// `blocked`=+0x28 &0x200000 已设、`flags`=&param_3 标志门、`rect`=判定核
/// 矩形承载）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChildHitRecord {
    pub enabled: bool,
    pub blocked: bool,
    pub flags: u32,
    pub rect: HitRect,
}

/// 子命中区表扫描（FUN_6f0cb000 形状：线性序、逐子标志门→子测试、
/// **首命中即返**——`scan_flags`=param_3 标志（`子标志 & scan_flags==0`
/// 才测））。判定核=矩形承载注记（FUN_6f139360 未逐）；布局准备虚调
/// （子 vt 槽3）=记录面不模拟。
///
/// 表为**运行期构建面**（FDF 域无 0x18 步子表——构建写方未证）⇒ 调用方
/// 显式输入；hover 语义（DAT_6fbb9d90 更新）在事件覆写带，不入本面。
pub fn scan_child_hit_table(
    records: &[ChildHitRecord],
    x: f32,
    y: f32,
    scan_flags: u32,
) -> Option<usize> {
    records.iter().position(|r| {
        r.enabled && !r.blocked && (r.flags & scan_flags) == 0 && rect_contains(&r.rect, x, y)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(n: u32) -> FrameId {
        FrameId(n)
    }

    /// 钮掩码形状（case7/8）：置位/清位/越界保持。
    #[test]
    fn mask_press_release_shapes() {
        assert_eq!(press_mask(0b00, 0), 0b01);
        assert_eq!(press_mask(0b01, 1), 0b11);
        assert_eq!(release_mask(0b11, 0), 0b10);
        assert_eq!(press_mask(0b01, 3), 0b01, "btn<3 越界保持");
        assert_eq!(release_mask(0b01, 5), 0b01);
    }

    /// 视口钳制（±1.0 滞回带）。
    #[test]
    fn viewport_clamp_band() {
        let vp = Viewport {
            x0: 0.0,
            x1: 800.0,
            y0: 0.0,
            y1: 600.0,
        };
        assert_eq!(clamp_to_viewport(400.0, 300.0, &vp), (400.0, 300.0));
        assert_eq!(clamp_to_viewport(-5.0, 300.0, &vp), (-1.0, 300.0));
        assert_eq!(clamp_to_viewport(900.0, 700.0, &vp), (801.0, 601.0));
    }

    /// 矩形谓词闭区间（边界点命中）。
    #[test]
    fn rect_predicate_closed_interval() {
        let r = HitRect {
            x0: 10.0,
            x1: 20.0,
            y0: 30.0,
            y1: 40.0,
        };
        assert!(rect_contains(&r, 10.0, 30.0), "左上角闭区间命中");
        assert!(rect_contains(&r, 20.0, 40.0), "右下角闭区间命中");
        assert!(!rect_contains(&r, 9.99, 35.0));
        assert!(!rect_contains(&r, 15.0, 40.01));
    }

    /// 布局矩形→候选：倒 painter 序（topmost-first）+矩形分量映射。
    #[test]
    fn candidates_from_layout_order_and_mapping() {
        let rects = [
            (frame(1), [0.0, 0.0, 100.0, 50.0]),  // 先绘（底）
            (frame(2), [10.0, 10.0, 60.0, 40.0]), // 后绘（上）
        ];
        let cands = candidates_from_layout(&rects, 0b1, true);
        assert_eq!(cands.len(), 2);
        // 倒序：后绘（上）在前。
        assert_eq!(cands[0].frame, frame(2));
        assert_eq!(
            cands[0].rect,
            HitRect {
                x0: 10.0,
                x1: 60.0,
                y0: 10.0,
                y1: 40.0
            }
        );
        assert_eq!(cands[1].frame, frame(1));
        assert_eq!(cands[0].accept_set, 0b1);
        assert!(cands[0].enabled);
        // 重叠点位+目标=topmost 帧：成火帧=目标帧（候选序服务调用方派生
        // 目标的场景——topmost-first 即由此消费）。
        let targets = TargetChain {
            active: Some(frame(2)),
            ..Default::default()
        };
        assert_eq!(
            menu_button_click(&cands, &targets, (30.0, 20.0), (30.0, 20.0), 0)
                .expect("重叠区命中")
                .frame,
            frame(2)
        );
    }

    /// 三级目标优先（E-0244 事实③ 勘误·MENU-EV3：捕获＞活动控件＞接管者；
    /// 全空=None＝零派发）。九组合全表＝emu §E1 第 7–10 行四 helper 网格
    /// 交叉一致的派发目标（机械解析自摘要——生成器
    /// `.local/menu-misc-w1/gen_tables.py`，不手抄）。
    #[test]
    fn target_chain_priority() {
        // 组合串=C(capture)A(active)T(takeover) 在位；目标=CAP/ACT/TAKE/零派发。
        const E1_GRID: [(&str, &str); 8] = [
            ("CAT", "CAP"),
            ("CA0", "CAP"),
            ("C0T", "CAP"),
            ("C00", "CAP"),
            ("0AT", "ACT"),
            ("0A0", "ACT"),
            ("00T", "TAKE"),
            ("000", "零派发"),
        ];
        let f1 = frame(1);
        let f2 = frame(2);
        let f3 = frame(3);
        let cap = Some(f1);
        let act = Some(f3);
        let take = Some(f2);
        for (combo, want) in E1_GRID {
            let chain = TargetChain {
                capture: if combo.contains('C') { cap } else { None },
                active: if combo.contains('A') { act } else { None },
                takeover: if combo.contains('T') { take } else { None },
            };
            let got = chain.resolve();
            let want = match want {
                "CAP" => cap,
                "ACT" => act,
                "TAKE" => take,
                _ => None,
            };
            assert_eq!(got, want, "组合 {combo} 派发目标");
        }
        // 缺省链（全空）＝零派发。
        assert_eq!(TargetChain::default().resolve(), None, "全零零派发");
    }

    /// 槽14/15 门形状。
    #[test]
    fn control_gates() {
        assert!(press_gate(0b1, 0b1, false, true));
        assert!(!press_gate(0b10, 0b1, false, true), "接受钮集不含");
        assert!(!press_gate(0b1, 0b1, true, true), "已按住");
        assert!(!press_gate(0b1, 0b1, false, false), "未使能");
        assert!(click_gate(0, 0, 0));
        assert!(!click_gate(0, 1, 0), "抬起钮≠按下钮");
        assert!(!click_gate(0, 0, 1), "捕获钮≠按下钮");
    }

    /// hitwalk 模型（未决① 销案消费）：坐标归一公式+扫描门语义。
    #[test]
    fn hitwalk_normalize_and_scan() {
        // 坐标归一：域内/域外/零宽除零承载。
        let dom = ChildCoordDomain {
            x0: 100.0,
            x1: 200.0,
            y0: 50.0,
            y1: 100.0,
        };
        assert_eq!(normalize_child_coords(150.0, 75.0, &dom), (0.5, 0.5));
        assert_eq!(normalize_child_coords(100.0, 50.0, &dom), (0.0, 0.0));
        assert_eq!(
            normalize_child_coords(250.0, 25.0, &dom),
            (1.5, -0.5),
            "域外线性外推"
        );
        let degenerate = ChildCoordDomain {
            x0: 5.0,
            x1: 5.0,
            y0: 0.0,
            y1: 10.0,
        };
        assert_eq!(
            normalize_child_coords(7.0, 5.0, &degenerate).0,
            0.0,
            "零宽=0.0 承载"
        );
        // 扫描门：使能/未阻断/标志门/首命中即返。
        let mk = |enabled: bool, blocked: bool, flags: u32, r: HitRect| ChildHitRecord {
            enabled,
            blocked,
            flags,
            rect: r,
        };
        let full = HitRect {
            x0: 0.0,
            x1: 10.0,
            y0: 0.0,
            y1: 10.0,
        };
        let records = [
            mk(false, false, 0, full),   // 未使能跳过
            mk(true, true, 0, full),     // 阻断（0x200000）跳过
            mk(true, false, 0b10, full), // 标志门（scan_flags=0b10 → &≠0 跳过）
            mk(true, false, 0, full),    // 命中（首命中即返=索引 3）
            mk(true, false, 0, full),    // 后项不再测
        ];
        assert_eq!(scan_child_hit_table(&records, 5.0, 5.0, 0b10), Some(3));
        assert_eq!(
            scan_child_hit_table(&records, 50.0, 50.0, 0b10),
            None,
            "全 miss"
        );
        // 全门通过+首命中（scan_flags=0：标志 0b10 也过）。
        assert_eq!(scan_child_hit_table(&records, 5.0, 5.0, 0), Some(2));
        // 锚常量域。
        assert_eq!(FN_HITWALK_SCAN, 0x6f0c_b000);
        assert_eq!(FN_CHILD_TEST, 0x6f18_5b60);
        assert_eq!(FN_FINAL_JUDGE, 0x6f13_9360);
        assert_eq!(FN_HIT_BASE_ENTRY, 0x6f0a_19d0);
        assert_eq!(FN_BUTTON_SLOT10_BASE, 0x6f0a_35b0);
        assert_eq!(FN_CHILD_DOMAIN_MATRIX, 0x6f18_fd70);
        assert_eq!(CHILD_RECORD_STRIDE, 0x18);
    }

    /// 完整路径四态：成火/零命中/门拒/拖出。
    #[test]
    fn menu_button_click_four_outcomes() {
        let f = frame(7);
        let cands = [HitCandidate {
            frame: f,
            rect: HitRect {
                x0: 0.0,
                x1: 100.0,
                y0: 0.0,
                y1: 50.0,
            },
            accept_set: 0b1,
            enabled: true,
        }];
        let targets = TargetChain {
            active: Some(f),
            ..Default::default()
        };
        // 成火：press/release 同矩形同钮。
        assert_eq!(
            menu_button_click(&cands, &targets, (50.0, 25.0), (60.0, 30.0), 0),
            Some(ClickFire {
                event: EVENT_CLICK,
                button: 0,
                frame: f
            })
        );
        // 零命中：press 出矩形。
        assert_eq!(
            menu_button_click(&cands, &targets, (500.0, 25.0), (60.0, 30.0), 0),
            None
        );
        // 门拒：未使能。
        let disabled = [HitCandidate {
            enabled: false,
            ..cands[0]
        }];
        assert_eq!(
            menu_button_click(&disabled, &targets, (50.0, 25.0), (60.0, 30.0), 0),
            None
        );
        // 拖出：release 出矩形（同帧约束失败面——取消逐句未决②承载）。
        assert_eq!(
            menu_button_click(&cands, &targets, (50.0, 25.0), (500.0, 25.0), 0),
            None
        );
        // 目标链空。
        assert_eq!(
            menu_button_click(
                &cands,
                &TargetChain::default(),
                (50.0, 25.0),
                (60.0, 30.0),
                0
            ),
            None
        );
    }
}
