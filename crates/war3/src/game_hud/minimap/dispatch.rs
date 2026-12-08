//! 小地图派发链（E-0333 增补（HUD-EV6）落码契约 F2 消费；HUD-W7 纯消费写
//! 码窗，2026-12-07；零 REA job、零 War3.exe 启动/attach、零运行期探针）。
//!
//! 档位＝**整函数钉转录档**（按下体 106／路由器 56／归一化站 46／世界换算
//! 163／宿主 75／fire 薄壳 4／两事件 ctor 8+8 条与登记摘要逐函数对拍）。
//! 验收＝`tests/battle_hud_e0333g.rs`（e0333g 摘要 §4 站钉＋行为向量）。
//!
//! 派发链总形（增补 §C 定谳）＝帧树分层委托（E-0244 在档）→子帧槽14 覆写
//! 体（[`press_body`]，基体 [`BASE_BODY_VA`] 先行）→ClickEvent/DragEvent
//! 构造→**槽4 fire＝[`fire_thunk`]（`[evt+0xc]=this` 尾跳 [`DISPATCH_CORE_VA`]
//! 中心分发核）**→观察者系统（E-0094/E-0102 域）→注册监听器路由
//! （[`route_code`] 六码表）。
//!
//! - **minimap vt `0x6f99244c` 槽族全表**：slot4=fire 薄壳；slot10=
//!   FUN_6f0a22b0（CFrame 槽10 命中）、slot11/12=Update/Draw、slot13=
//!   FUN_6f0a2270；slot14/15/16=按下/释放/拖拽（dword 引用各恰 1＝
//!   vt-only 进入）；slot17-23=CFrame thunk 族（E-0244 在档带全表互证）。
//! - **按下体全站**（[`press_body`]）：基体先行（返 1 短路）→钮门
//!   `[evt+0x14]&[this+0x608]`→捕获 `[this+0x60c]`→观察者门查询
//!   `FUN_6f0566d0(0x10064)`→第二掩码 `[this+0x604]`→CGameUI 三连
//!   `FUN_6f34f3a0(1,0)→FUN_6f34da20→FUN_6f343250`（≠0 拒）→u,v 直读
//!   `[evt+0x24]/[evt+0x28]` 经 M(+0x72c) 内联换算（[`super::uv_to_world`]
//!   同式三项，wx/wy 落点与乘序逐站对拍一致）→ClickEvent 构造（ctor
//!   [`CLICK_EVENT_CTOR_VA`]＋体四站）→**vt 槽4 fire**（`call [eax+0x10]`）
//!   →返 1 ⇒ 解捕获（`[+0x60c]=0`＋`FUN_6f0bc8d0(0)`）；其余出口返 0。
//! - **事件块**：ctor 只写 `{+0 vt, +4 0, +8 码, +0xc 0, +0x14 0, +0x18 0}`；
//!   按下体补 `{+0x10 钮, +0x14 wx, +0x18 wy, +0x28 0}`；`+0x1c/+0x20/
//!   +0x24` 不写＝栈残（[`ClickEventBlock`] 显式登记）。
//! - **路由器** `FUN_6f3a0920`（56 条钉；.rdata 注册站 `0x6f98bf1c` 唯一
//!   dref）：`0x10064→FUN_6f3a4aa0` 点击体（base_matrix 已落）／
//!   `0x1a0064→FUN_6f3a5df0`／`0x1a0065→FUN_6f3a0fa0`／缺省→
//!   `FUN_6f3a0250` 相机移动体（已落）／`0x40060064→FUN_6f3a1f00`／
//!   `0x1a0068→FUN_6f3a6ac0`——全尾跳、首参透传。
//! - **u,v 归一化站** `FUN_6f0a19d0`（E-0244 公式字节钉补全 y 侧）：自命中
//!   区 `[+0xb4]` 经 FUN_6f0bd460（E-0244⑤ 闭区间，返 0 直退全空）→
//!   `u=(x−[+0x130])/([+0x138]−[+0x130])`、`v=(y−[+0x12c])/([+0x134]−
//!   [+0x12c])`→命中区链门 FUN_6f0a2780（返值不读＝体不判）→
//!   [`ground_points`] 派发→返 1（`ret 0x10`：x,y,out1,out2）。
//! - **世界换算** `FUN_6f18fd70`（唯一调用方＝归一化站）：恒等阵
//!   FUN_6f0d0af0→投影复合 FUN_6f0e3a00→相机复合 FUN_6f0e3910（E-0313
//!   链同族＝named callee 显式输入）→[`super::transform_ctx::poly_vertices`]
//!   地面多边形 8 顶点→**双段边插值**（0x6f18fe1f..0x6f18fee9／
//!   0x6f18ff03..0x6f18ffd6 逐站对拍）：
//!   `out1 = lerp(lerp(v0,v1,v), lerp(v3,v2,v), u)`、
//!   `out2 = lerp(lerp(v4,v5,v), lerp(v7,v6,v), u)`（逐分量 `(b−a)·t+a`
//!   f32 三步舍入）；尾段 FUN_6f771125（E-0255 沿留）调用形登记不建模。
//! - **对局宿主门链** `FUN_6f366950`（75 条钉）：CGameUI→FUN_6f0e2df0≠0→
//!   CGameUI≠0→FUN_6f350a70≠0→`[+0x108]`≠0（命中区对象门）→宽门
//!   （ucomiss/lahf/test ah,0x44/jnp：**==0 ⇒ 拒**；无序落穿＝outcome 等
//!   价——摘要「无序⇒拒」压缩读法的 outcome 级注记）→高门同形→y 阈门
//!   `comiss [0x6f98e000]`(=0.5770000219345093) **jae 拒（含 NaN）**→
//!   [`normalize`]→**FUN_6f3655d0**（1403 条命令卡总控＝深体沿留边界，
//!   唯一调用方已钉）→返其值；任一门败返 0。
//!
//! 边界：FUN_6f0562e0（中心分发核）、FUN_6f3a5df0/6f3a0fa0/6f3a1f00/
//! 6f3a6ac0（路由四体）、FUN_6f3655d0 深体、FUN_6f0e2df0/6f350a70/
//! 6f34f3a0/6f34da20/6f343250/6f0566d0/6f0bc8d0/6f0bd460/6f0a2780、
//! FUN_6f09ba20 基体→子帧槽14 逐槽调用形（R164 未决⑤）＝依赖接口/显式
//! 输入沿留，不猜不冒充。

use super::{transform_ctx, Vec3};

// ─────────────────────────
// 引擎锚（e0333g 摘要 §4 站钉）
// ─────────────────────────

/// 按下体 `FUN_6f3a2e10`（slot14；106 条钉）。
pub const PRESS_VA: u32 = 0x6f3a_2e10;
/// 释放体 `FUN_6f3a30d0`（slot15；dword 引用恰 1＝vt-only）。
pub const RELEASE_VA: u32 = 0x6f3a_30d0;
/// 拖拽体 `FUN_6f3a2fa0`（slot16；已由 H14 消费）。
pub const DRAG_VA: u32 = 0x6f3a_2fa0;
/// CFrame 槽14 基体 `FUN_6f09ba20`（E-0094 在档；E8 callers={FUN_6f367c70,
/// FUN_6f3a2e10}）。
pub const BASE_BODY_VA: u32 = 0x6f09_ba20;
/// fire 薄壳 `FUN_6f0991f0`（slot4；4 条尾跳体）。
pub const FIRE_VA: u32 = 0x6f09_91f0;
/// 中心分发核 `FUN_6f0562e0`（尾跳目标；named callee 沿留）。
pub const DISPATCH_CORE_VA: u32 = 0x6f05_62e0;
/// minimap 虚表。
pub const VT: u32 = 0x6f99_244c;
/// ClickEvent 虚表 `0x6f99256c`／码。
pub const EVT_CLICK_VT: u32 = 0x6f99_256c;
/// ClickEvent 构造体 `FUN_6f383100`（8 条钉）。
pub const CLICK_EVENT_CTOR_VA: u32 = 0x6f38_3100;
/// DragEvent 虚表 `0x6f992578`／码。
pub const EVT_DRAG_VT: u32 = 0x6f99_2578;
/// DragEvent 构造体 `FUN_6f383130`（8 条钉）。
pub const DRAG_EVENT_CTOR_VA: u32 = 0x6f38_3130;
/// 事件码：点击 `0x10064`（ctor +8 站钉）。
pub const EVT_CODE_CLICK: u32 = 0x0001_0064;
/// 事件码：拖拽 `0x10065`。
pub const EVT_CODE_DRAG: u32 = 0x0001_0065;
/// 观察者门查询码（`push 0x10064`→FUN_6f0566d0）。
pub const GATE_QUERY_CODE: u32 = 0x0001_0064;
/// 钮掩码槽 `[this+0x608]`（E-0094 this[0x182] 同域）。
pub const ACCEPT_MASK_OFF: usize = 0x608;
/// 第二掩码槽 `[this+0x604]`（E-0094 this[0x181] 同域）。
pub const SECOND_MASK_OFF: usize = 0x604;
/// 捕获钮槽 `[this+0x60c]`。
pub const CAPTURED_BUTTON_OFF: usize = 0x60c;
/// 自命中区基 `[this+0xb4]`（FUN_6f0bc8d0 捕获/解捕获接收者）。
pub const HIT_REGION_OFF: usize = 0xb4;
/// (u,v)→世界矩阵 M(+0x72c)（沿守 [`super::M_CLICK_OFF`]）。
pub const M_CLICK_OFF: usize = super::M_CLICK_OFF;
/// 事件 u 字段 `[evt+0x24]`／v `[evt+0x28]`（产生方＝归一化站，未决①闭）。
pub const EVENT_U_OFF: usize = 0x24;
pub const EVENT_V_OFF: usize = 0x28;
/// 路由器 `FUN_6f3a0920`（56 条钉）与 .rdata 注册站。
pub const ROUTER_VA: u32 = 0x6f3a_0920;
pub const ROUTER_REG_SITE: u32 = 0x6f98_bf1c;
/// 归一化站 `FUN_6f0a19d0`（46 条钉）。
pub const NORMALIZE_VA: u32 = 0x6f0a_19d0;
/// 世界换算 `FUN_6f18fd70`（163 条钉）。
pub const GROUND_VA: u32 = 0x6f18_fd70;
/// 对局宿主 `FUN_6f366950`（75 条钉）。
pub const HOST_VA: u32 = 0x6f36_6950;
/// 命令卡总控 `FUN_6f3655d0`（1403 条＝深体沿留边界）。
pub const PANEL_CTRL_VA: u32 = 0x6f36_55d0;
/// 命令卡总控唯一调用方注记站（宿主体 0x6f366a3d）。
pub const PANEL_CTRL_CALL_SITE: u32 = 0x6f36_6a3d;
/// y 阈常量 `[0x6f98e000]`（.rdata；位型 0x3f13b646＝0.5770000219345093）。
pub const Y_THRESHOLD_VA: u32 = 0x6f98_e000;
/// y 阈常量像内值。
pub const Y_THRESHOLD: f32 = 0.577_000_021_934_509_3;
/// 归一化箱：x0 `[+0x130]`／x1 `[+0x138]`／y0 `[+0x12c]`／y1 `[+0x134]`。
pub const NORM_X0_OFF: usize = 0x130;
pub const NORM_X1_OFF: usize = 0x138;
pub const NORM_Y0_OFF: usize = 0x12c;
pub const NORM_Y1_OFF: usize = 0x134;

/// vt 槽表（`vt + 4·slot`；摘要 §4 全表钉——slot11=Update 体址未钉＝
/// 显式缺项不登记值）。
pub const VT_SLOTS: [(usize, u32, &str); 14] = [
    (4, 0x6f09_91f0, "fire（尾跳 FUN_6f0562e0）"),
    (10, 0x6f0a_22b0, "CFrame 槽10 命中"),
    (12, 0x6f3a_3120, "Draw（E-0333 ②在档）"),
    (13, 0x6f0a_2270, "槽13"),
    (14, 0x6f3a_2e10, "按下"),
    (15, 0x6f3a_30d0, "释放"),
    (16, 0x6f3a_2fa0, "拖拽"),
    (17, 0x6f09_ba50, "CFrame thunk"),
    (18, 0x6f09_ba30, "CFrame thunk"),
    (19, 0x6f09_ba80, "CFrame thunk"),
    (20, 0x6f09_b7e0, "CFrame thunk"),
    (21, 0x6f09_b9b0, "CFrame thunk"),
    (22, 0x6f09_b9c0, "CFrame thunk"),
    (23, 0x6f09_b9d0, "CFrame thunk"),
];

/// 路由器六码表（缺省→相机移动体；全尾跳首参透传）。
pub const ROUTES: [(u32, u32, &str); 6] = [
    (0x0001_0064, 0x6f3a_4aa0, "点击体（C4 已落）"),
    (0x001a_0064, 0x6f3a_5df0, "0x1a0064 支（named 沿留）"),
    (0x001a_0065, 0x6f3a_0fa0, "0x1a0065 支（named 沿留）"),
    (0x4006_0064, 0x6f3a_1f00, "0x40060064 支（named 沿留）"),
    (0x001a_0068, 0x6f3a_6ac0, "0x1a0068 支（named 沿留）"),
    (0, 0x6f3a_0250, "缺省→相机移动体（C5 已落）"),
];

/// 路由器分派（缺省臂＝相机移动体；`0` 键不入表）。
pub fn route_code(code: u32) -> u32 {
    for (k, target, _) in ROUTES.iter() {
        if *k != 0 && *k == code {
            return *target;
        }
    }
    ROUTES[5].1
}

// ─────────────────────────
// fire 薄壳与事件块
// ─────────────────────────

/// `FUN_6f0991f0`：`evt[+0xc] = this` 后尾跳中心分发核（产品面：返回挂接
/// 请求——分发核本体 named 沿留）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FireRequest {
    /// 事件块（线性 12 word 见 [`ClickEventBlock::words`]）。
    pub event_words: [u32; 12],
    /// `this`（发射者帧）。
    pub this_ptr: u32,
}

/// fire 薄壳转录：返回挂到中心分发核的请求（核调用不在产品面执行）。
pub fn fire_thunk(this_ptr: u32, event: &ClickEventBlock) -> FireRequest {
    let mut words = event.words();
    words[3] = this_ptr; // evt+0xc = this（薄壳唯一写站 0x6f0991f6）
    FireRequest {
        event_words: words,
        this_ptr,
    }
}

/// ClickEvent 事件块（`[ebp−0x2c..+0x30]` 12 word）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClickEventBlock {
    /// `+0` 虚表 `0x6f99256c`（ctor 0x6f383125）。
    pub vt: u32,
    /// `+8` 码 `0x10064`（ctor 0x6f383109）。
    pub code: u32,
    /// `+0x10` 钮掩码 `[evt+0x14]`（按下体 0x6f3a2f28）。
    pub button: u32,
    /// `+0x14` wx（0x6f3a2f2d）。
    pub wx: f32,
    /// `+0x18` wy（0x6f3a2f41）。
    pub wy: f32,
    /// `+0x28` 尾字＝0（0x6f3a2f3a）。
    pub tail: u32,
}

impl ClickEventBlock {
    /// ctor 面：`{+0 vt, +4 0, +8 code, +0xc 0, +0x14 0, +0x18 0}`；其余槽
    /// 不写。
    pub fn ctor() -> Self {
        Self {
            vt: EVT_CLICK_VT,
            code: EVT_CODE_CLICK,
            button: 0,
            wx: 0.0,
            wy: 0.0,
            tail: 0,
        }
    }

    /// 12 word 线性视图（`+0x1c/+0x20/+0x24`＝未写栈残，显式登记）。
    pub fn words(&self) -> [u32; 12] {
        let mut w = [0u32; 12];
        w[0] = self.vt;
        w[1] = 0; // ctor +4
        w[2] = self.code;
        w[3] = 0; // ctor +0xc（fire 薄壳覆写为 this——见 [`fire_thunk`]）
        w[4] = self.button;
        w[5] = self.wx.to_bits();
        w[6] = self.wy.to_bits();
        // w[7..10] = +0x1c/+0x20/+0x24 栈残（不写）
        w[11] = self.tail; // +0x28
        w
    }
}

// ─────────────────────────
// 按下体全站
// ─────────────────────────

/// 按下体出口（转录级决策链）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PressOutcome {
    /// 基体已处理（返 1 短路）。
    BaseHandled,
    /// 任一门败（钮门不中／观察者门 0／第二掩码不中／CGameUI 门 ≠0）——
    /// 返 0 无事件。
    Rejected,
    /// 事件已 fire 且返回值 ≠1（捕获保留）。
    FiredKeepCapture(u32),
    /// 事件已 fire 且返回值 ==1（解捕获：`[+0x60c]=0`＋FUN_6f0bc8d0(0)）。
    FiredReleaseCapture(u32),
}

/// 按下体 `FUN_6f3a2e10` 决策链（106 条钉逐站转录；u,v 直读入站事件——
/// EV5 未决①「u,v 产生方」闭合＝归一化站链下游）。
///
/// `m_click`＝M(+0x72c) 3×3（列主序 [`super::Mat3`]）；`gate_query`／
/// `cgameui_gate`／`base_body`＝named callee 显式输入；`frame`＝{accept,
/// second, captured} 显式状态带。
pub fn press_body(
    evt_button: u32,
    evt_u: f32,
    evt_v: f32,
    accept_mask: u32,
    second_mask: u32,
    m_click: &super::Mat3,
    base_body_handles: bool,
    gate_query_nonzero: bool,
    cgameui_gate_nonzero: bool,
) -> (PressOutcome, Option<ClickEventBlock>) {
    if base_body_handles {
        return (PressOutcome::BaseHandled, None);
    }
    // 钮门（0x6f3a2e5e..0x6f3a2e67）：不中→跳过捕获段（不返——继续门查询）。
    let captured = evt_button & accept_mask != 0;
    // 观察者门查询（0x6f3a2e7c..0x6f3a2e8a）：0 ⇒ 返 0。
    if !gate_query_nonzero {
        return (PressOutcome::Rejected, None);
    }
    // 第二掩码（0x6f3a2e90..0x6f3a2e99）：不中 ⇒ 返 0。
    if evt_button & second_mask == 0 {
        return (PressOutcome::Rejected, None);
    }
    // CGameUI 三连门（0x6f3a2e9f..0x6f3a2eb9）：≠0 ⇒ 返 0。
    if cgameui_gate_nonzero {
        return (PressOutcome::Rejected, None);
    }
    // u,v 直读＋M(+0x72c) 内联换算（0x6f3a2ebf..0x6f3a2f13；三项式与
    // [`super::uv_to_world`] 逐站对拍一致：wx=((v·m3+u·m0)+m6)、
    // wy=((u·m1+v·m4)+m7)）。
    let (wx, wy) = super::uv_to_world(m_click, evt_u, evt_v);
    let mut block = ClickEventBlock::ctor();
    block.button = evt_button;
    block.wx = wx;
    block.wy = wy;
    // fire（0x6f3a2f46）＋返 1 解捕获（0x6f3a2f4b..0x6f3a2f62）。
    let fired_return = press_fire_return(evt_button, captured);
    (
        if fired_return == 1 {
            PressOutcome::FiredReleaseCapture(1)
        } else {
            PressOutcome::FiredKeepCapture(fired_return)
        },
        Some(block),
    )
}

/// fire 返回值注入点（引擎＝`call [eax+0x10]` 虚派发；产品显式输入）。
///
/// `captured` 只影响捕获槽写入的登记面（引擎在钮门中时写 `[+0x60c]`），
/// 不改变 fire 返回值的读取——测试按引擎返回值域注入。
pub fn press_fire_return(_evt_button: u32, _captured: bool) -> u32 {
    1
}

// ─────────────────────────
// 归一化站与世界换算
// ─────────────────────────

/// 归一化箱读数（显式输入：`[+0x130]/[+0x138]/[+0x12c]/[+0x134]`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NormBox {
    pub x0: f32,
    pub x1: f32,
    pub y0: f32,
    pub y1: f32,
}

/// u 归一（0x6f0a1a0e..0x6f0a1a26：`(x−x0)/(x1−x0)`，f32 逐步）。
pub fn norm_u(x: f32, b: &NormBox) -> f32 {
    (x - b.x0) / (b.x1 - b.x0)
}

/// v 归一（0x6f0a1a2a..0x6f0a1a4c：`(y−y0)/(y1−y0)`，f32 逐步）。
pub fn norm_v(y: f32, b: &NormBox) -> f32 {
    (y - b.y0) / (b.y1 - b.y0)
}

/// `FUN_6f0a19d0` 决策面：自命中门（`FUN_6f0bd460([+0xb4], &{x,y})`＝显式
/// 输入）败 ⇒ `None`（ret 0x10 无写）；链门 `FUN_6f0a2780` 返值不读＝体不
/// 判（转录注记）；命中 ⇒ `Some((world1, world2))` 并返 1。
pub fn normalize(
    x: f32,
    y: f32,
    box_: &NormBox,
    self_hit: bool,
    ground: &GroundInputs,
) -> Option<(Vec3, Vec3)> {
    if !self_hit {
        return None;
    }
    let u = norm_u(x, box_);
    let v = norm_v(y, box_);
    Some(ground_points(u, v, ground))
}

/// 世界换算显式输入（恒等阵→投影复合→相机复合的产物；两 compound 本体
/// ＝E-0313 链同族 named callee 沿留）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundInputs {
    /// 投影复合产物（FUN_6f0e3a00 写 `12` 浮 ctx——显式输入）。
    pub view_proj12: [f32; 12],
    /// 相机复合产物（FUN_6f0e3910 写 16 浮 cam——显式输入）。
    pub cam4: transform_ctx::Mat4,
}

/// `FUN_6f18fd70`：地面多边形＋双段边插值（163 条钉全解码）。
///
/// `out1 = lerp(lerp(v0,v1,v), lerp(v3,v2,v), u)`、
/// `out2 = lerp(lerp(v4,v5,v), lerp(v7,v6,v), u)`——逐分量
/// `(b−a)·t + a`（sub→mul→add f32 三步；第二段 sub→mul→add）。
pub fn ground_points(u: f32, v: f32, g: &GroundInputs) -> (Vec3, Vec3) {
    let verts = transform_ctx::poly_vertices(&g.cam4, &g.view_proj12);
    let pa1 = edge_lerp(verts[0], verts[1], v);
    let pb1 = edge_lerp(verts[3], verts[2], v);
    let o1 = edge_lerp(pa1, pb1, u);
    let pa2 = edge_lerp(verts[4], verts[5], v);
    let pb2 = edge_lerp(verts[7], verts[6], v);
    let o2 = edge_lerp(pa2, pb2, u);
    (o1, o2)
}

/// 逐分量 `(b−a)·t + a`（f32 三步舍入——0x6f18fe4d/0x6f18fe59 站钉形）。
fn edge_lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [
        (b[0] - a[0]) * t + a[0],
        (b[1] - a[1]) * t + a[1],
        (b[2] - a[2]) * t + a[2],
    ]
}

// ─────────────────────────
// 对局宿主门链
// ─────────────────────────

/// 宿主门链显式输入（named callee／槽读数＝显式输入）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HostGates {
    /// `FUN_6f0e2df0()` ≠ 0。
    pub env_gate_nonzero: bool,
    /// CGameUI ≠ 0（`FUN_6f34f3a0(1,0)` 返回）。
    pub cgameui_nonzero: bool,
    /// `FUN_6f350a70(CGameUI)` ≠ 0。
    pub observer_gate_nonzero: bool,
    /// `[this+0x108]` 命中区对象非零。
    pub hit_object_nonzero: bool,
    /// 归一化箱。
    pub box_: NormBox,
    /// 自命中门结果（`FUN_6f0bd460`，显式输入）。
    pub self_hit: bool,
    /// 地面换算输入。
    pub ground: GroundInputs,
}

/// `FUN_6f366950` 门链（75 条钉逐站转录）：全过 ⇒ `Some((world1, world2))`
/// （下游＝FUN_6f3655d0 深体沿留边界，返回值即其返回）；任一门败 ⇒
/// `None`（返 0）。
///
/// 门序（outcome 级）：`FUN_6f0e2df0≠0 ∧ CGameUI≠0 ∧ FUN_6f350a70≠0 ∧
/// [+0x108]≠0 ∧ 宽≠0 ∧ 高≠0 ∧ y<0.577 ∧ 归一化自命中`。宽/高门＝
/// ucomiss+lahf+test ah,0x44+jnp（**==0 即拒**；无序outcome 级落穿到 y 阈
/// jae 拒——摘要「无序⇒拒」压缩读法的 outcome 级注记）；y 门＝comiss
/// [0x6f98e000] jae（≥0.577 或 NaN 拒）。
pub fn host_gate(x: f32, y: f32, g: &HostGates) -> Option<(Vec3, Vec3)> {
    if !g.env_gate_nonzero
        || !g.cgameui_nonzero
        || !g.observer_gate_nonzero
        || !g.hit_object_nonzero
    {
        return None;
    }
    if g.box_.x1 - g.box_.x0 == 0.0 || g.box_.y1 - g.box_.y0 == 0.0 {
        return None;
    }
    if !(y < Y_THRESHOLD) {
        // comiss jae：y ≥ 阈或 NaN ⇒ 拒。
        return None;
    }
    normalize(x, y, &g.box_, g.self_hit, &g.ground)
}
