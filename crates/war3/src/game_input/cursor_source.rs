//! 光标屏幕 xy 源链契约（E-0213 增补⑥⑧·CAM-EDGE-EV R335 消费，CAM-EDGE-W
//! 2026-12-14；消费窗零 REA job）。
//!
//! # 定位
//!
//! 光标屏幕 xy 主通道＝**消息泵逐消息喂入（非轮询）**：WndProc `FUN_6f153710`
//! （1313B）WM_MOUSEMOVE(0x200)→GetCursorPos+ScreenToClient→`FUN_6f153650`
//! 鼠标喂入（14 站全在 WndProc 体）→`FUN_6f153df0` 三写缓存
//! （`DAT_6fbdab80/84/88`=EDX[0]/EDX[1]/ECX）；按钮族 0x201-0x20c→
//! SetCapture/ReleaseCapture＋`DAT_6fbdaa30` 位累加；0x20a 滚轮直喂；
//! 0x215（WM_CAPTURECHANGED）→GetCursorPos 回喂；`DAT_6fbdaa10!=0` 捕获支→
//! 相对位移（−`DAT_6fbdab8c/90`）+`FUN_6f152ca0`。
//!
//! # 证据锚
//!
//! - `docs/evidence/e0213.md` 增补⑥⑧（CAM-EDGE-EV R335）；
//! - `evidence/summaries/cam-edge-ev-20261214.txt` S1/S2/S8 站面表
//!   （sha256 `79ba26ee…763a5`）；
//! - join＝E-0130 光标面（IAT 槽锚；ClipCursor 辅助体 FUN_6f0e2e90）、
//!   E-0174 D7（[`super::route`] 焦点三效果：WM_ACTIVATE→`DAT_6fbdaa30`
//!   掩码清/WM_CAPTURECHANGED 守卫面）、E-0335（modes ca 臂 `DAT_6fbb9e04/0c`
//!   读点）。
//!
//! # 机械转录
//!
//! [`CursorFeed`]=消息喂入→缓存三写模型（位置映射承载：三写槽位=EDX[0]/
//! EDX[1]/ECX 传参序）；[`message_route`]=WndProc 消息路由表；捕获支=
//! 相对位移减法＋SetCursorPos 用户体。
//!
//! # UNPROVEN 边界
//!
//! 1. 缓存三写（`DAT_6fbdab80/84/88`）的**逐槽语义**（x/y/保留？）未逐字段
//!    定谳——模型按传参位置映射承载，不猜业务名。
//! 2. `0x6f772xxx` 五 IAT 邻接簇（0x6f772dd2..0x6f772e8c）：R335 沿留、
//!    班中 CAM-EDGE-EV2B R336 已销案＝FF25 导入跳板表 130 桩（零代码体）。
//! 3. **边缘判定生产体不在鼠标缓存消费面**（⑧负结论，七通道之一）——相机/
//!    平移域零读者=[`MOUSE_CACHE_READER_FAMILIES`]。
//! 4. `DAT_6fbede80`（光标世界 xy）11 push 站全消费形零直写（WRES-EV 六通道
//!    合议维持）；运行期写方（经指针实参）归他机。
//! 5. WndProc 逐消息深解其余面（0x201-0x20c 逐钮位值、滚轮载荷）沿留——
//!    devchain 锚「FUN_6f153710 逐消息面归泵面窗」本窗只落 ⑥ 已证路由面。

// ===== VA 面（E-0213 增补⑥；S1/S8 表） =====

/// WndProc/光标链函数带（测试侧 E8/站面对拍锚）。
pub mod va {
    /// 引擎泵 WndProc 体（1313B；devchain 锚同址）。
    pub const FN_WNDPROC: u32 = 0x6f15_3710;
    /// 鼠标喂入（14 站全在 WndProc 体；S8 census）。
    pub const FN_MOUSE_FEED: u32 = 0x6f15_3650;
    /// 移后缓存三写体（E8 恰 3 callers）。
    pub const FN_CACHE_WRITE: u32 = 0x6f15_3df0;
    /// SetCursorPos 用户体（捕获支尾调；85B）。
    pub const FN_SET_CURSOR_POS_USER: u32 = 0x6f15_2ca0;
    /// GetCursorPos 用户体（78B；S1 站 0x6f1534ac 宿主）。
    pub const FN_GETCURSOR_USER_78B: u32 = 0x6f15_3490;
    /// 63B 体（S1 站 0x6f153585 宿主）。
    pub const FN_63B: u32 = 0x6f15_3550;
    /// 54B 体（S1 站 0x6f153dde 宿主）。
    pub const FN_54B: u32 = 0x6f15_3db0;
    /// 113B 体（S1 站 0x6f14b119 宿主）。
    pub const FN_113B: u32 = 0x6f14_b100;
    /// 42B 体（S1 站 0x6f14d5d2 宿主）。
    pub const FN_42B: u32 = 0x6f14_d5c0;
    /// ClipCursor 辅助体（E-0056 锚 0x6f0e2f1f=call 操作码位；S1 站
    /// 0x6f0e2f21=操作数位）。
    pub const FN_CLIPCURSOR_HELPER: u32 = 0x6f0e_2e90;
    /// GetCursorPos IAT 槽（user32）。
    pub const IAT_GETCURSORPOS: u32 = 0x6f94_e7f8;
    /// SetCursorPos IAT 槽（user32）。
    pub const IAT_SETCURSORPOS: u32 = 0x6f94_e7f4;
}

/// GetCursorPos IAT 全 .text 站面（恰 7；S1——站=操作数位约定）。
pub const GETCURSORPOS_STATIONS: [u32; 7] = [
    0x6f0e_2f21,
    0x6f14_b119,
    0x6f14_d5d2,
    0x6f15_34ac,
    0x6f15_3a10,
    0x6f15_3af9,
    0x6f77_2dd8,
];
/// SetCursorPos IAT 全 .text 站面（恰 5；S1；0x6f772dd2=未析簇沿留）。
pub const SETCURSORPOS_STATIONS: [u32; 5] = [
    0x6f0e_2f31,
    0x6f15_2ce3,
    0x6f15_3585,
    0x6f15_3dde,
    0x6f77_2dd2,
];
/// WndProc 体 `FUN_6f153650` 喂入站（恰 14，全 ∈FUN_6f153710；S8 census）。
pub const WNDPROC_FEED_STATIONS: [u32; 14] = [
    0x6f15_3745,
    0x6f15_3772,
    0x6f15_37d6,
    0x6f15_3868,
    0x6f15_38b8,
    0x6f15_393b,
    0x6f15_39c5,
    0x6f15_39f7,
    0x6f15_3a4b,
    0x6f15_3a72,
    0x6f15_3ab9,
    0x6f15_3b14,
    0x6f15_3bc6,
    0x6f15_3c0c,
];
/// `FUN_6f153df0` 缓存三写体 caller census（E8 恰 3；S8）。
pub const CACHE_WRITE_CALLERS: [u32; 3] = [0x6f15_34c0, 0x6f15_356e, 0x6f15_3a7c];

// ===== 缓存带（E-0213 增补⑥⑧） =====

/// 光标缓存带地址。
pub mod cache {
    /// 三写缓存槽 0（`FUN_6f153df0` EDX[0]；逐槽业务语义未定谳沿留）。
    pub const DAT_CACHE0_6FBDAB80: u32 = 0x6fbd_ab80;
    /// 三写缓存槽 1（EDX[1]）。
    pub const DAT_CACHE1_6FBDAB84: u32 = 0x6fbd_ab84;
    /// 三写缓存槽 2（ECX）。
    pub const DAT_CACHE2_6FBDAB88: u32 = 0x6fbd_ab88;
    /// 捕获支相对位移基准 x（`−DAT_6fbdab8c`）。
    pub const DAT_REL_X_6FBDAB8C: u32 = 0x6fbd_ab8c;
    /// 捕获支相对位移基准 y（`−DAT_6fbdab90`）。
    pub const DAT_REL_Y_6FBDAB90: u32 = 0x6fbd_ab90;
    /// 按键位累加掩码（WM_ACTIVATE→清零=E-0174 D7 join，route.rs 同址）。
    pub const DAT_BUTTON_MASK_6FBDAA30: u32 = 0x6fbd_aa30;
    /// 捕获支门（`!=0`→相对位移+`FUN_6f152ca0`）。
    pub const DAT_CAPTURE_6FBDAA10: u32 = 0x6fbd_aa10;
    /// 鼠标缓存 x（hover/pick 域读点；modes.rs ca 臂同源）。
    pub const MOUSE_CACHE_X_6FBB9E04: u32 = 0x6fbb_9e04;
    /// 鼠标缓存 y。
    pub const MOUSE_CACHE_Y_6FBB9E08: u32 = 0x6fbb_9e08;
    /// 鼠标缓存 z。
    pub const MOUSE_CACHE_Z_6FBB9E0C: u32 = 0x6fbb_9e0c;
    /// 光标世界 xy 块（11 push 站全消费形零直写＝WRES-EV 六通道合议维持）。
    pub const DAT_CURSOR_WORLD_6FBEDE80: u32 = 0x6fbe_de80;
}

// ===== WndProc 消息路由表（E-0213 增补⑥已证面） =====

/// WndProc 消息路由（⑥已证面；逐钮位值/滚轮载荷深解沿留）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageRoute {
    /// WM_MOUSEMOVE(0x200)：GetCursorPos+ScreenToClient→`FUN_6f153650`
    /// 喂入+`FUN_6f153df0` 三写缓存。
    MouseMove,
    /// 0x201-0x20c 按钮族：SetCapture/ReleaseCapture＋`DAT_6fbdaa30` 位累加。
    ButtonFamily,
    /// 0x20a 滚轮直喂。
    Wheel,
    /// 0x215（WM_CAPTURECHANGED）→GetCursorPos 回喂（route.rs 焦点面 join：
    /// 守卫==0→掩码清为本链同址另一效果）。
    CaptureChangedRefeed,
}

/// 消息→路由查表（⑥已证面；未列=WndProc 其余臂沿留）。
pub fn message_route(wm: u32) -> Option<MessageRoute> {
    match wm {
        0x200 => Some(MessageRoute::MouseMove),
        0x20a => Some(MessageRoute::Wheel),
        0x215 => Some(MessageRoute::CaptureChangedRefeed),
        0x201..=0x20c => Some(MessageRoute::ButtonFamily),
        _ => None,
    }
}

/// WM_MOUSEMOVE 键值。
pub const WM_MOUSEMOVE: u32 = 0x200;
/// WM_MOUSEWHEEL 键值（按钮族带内直喂臂）。
pub const WM_MOUSEWHEEL: u32 = 0x20a;
/// WM_CAPTURECHANGED 键值（回喂臂；route.rs 守卫面同址）。
pub const WM_CAPTURECHANGED: u32 = 0x215;
/// 按钮族带界（0x201-0x20c；SetCapture/ReleaseCapture+位累加）。
pub const BUTTON_FAMILY: std::ops::RangeInclusive<u32> = 0x201..=0x20c;

// ===== 喂入模型（消息泵逐消息→缓存三写；位置映射承载） =====

/// 光标喂入缓存镜像（`DAT_6fbdab80/84/88` 三写槽；位置映射＝`FUN_6f153df0`
/// 传参序 EDX[0]/EDX[1]/ECX——逐槽业务语义未定谳，不猜）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CursorFeed {
    /// 三写缓存槽值镜像。
    pub cache: [i32; 3],
}

impl CursorFeed {
    /// WM_MOUSEMOVE 喂入步：`FUN_6f153650(x,y,0)`→`FUN_6f153df0` 三写。
    ///
    /// `vals`＝三写传参序（EDX[0]/EDX[1]/ECX；显式输入承载——ScreenToClient
    /// 换算面与三槽语义未逐字段定谳沿留）。
    pub fn feed_mouse_move(&mut self, vals: [i32; 3]) -> [i32; 3] {
        self.cache = vals;
        self.cache
    }

    /// 捕获支相对位移（`DAT_6fbdaa10!=0`）：`cur − DAT_6fbdab8c/90` 基准读数
    /// →尾调 `FUN_6f152ca0`（SetCursorPos 用户体；回写归宿主）。
    pub fn capture_relative(cur: (i32, i32), saved: (i32, i32)) -> (i32, i32) {
        (cur.0 - saved.0, cur.1 - saved.1)
    }
}

// ===== 鼠标缓存读者族（⑧负结论：相机/平移域零读者） =====

/// `DAT_6fbb9e04/08/0c` 读者族归类（⑧；20/5/14 站全消费域——**边缘判定
/// 生产体不在鼠标缓存消费面**＝七通道排除之一，与
/// [`crate::camstate::PRODUCER_EXCLUSIONS`]③同源）。
pub const MOUSE_CACHE_READER_FAMILIES: [(&str, &[&str]); 4] = [
    (
        "访问器原语",
        &[
            "FUN_6f364ac0(34B x87 st0 读出)",
            "FUN_6f364af0(34B x87 st0 读出)",
            "FUN_6f099a50(31B 12B 拷贝出参)",
        ],
    ),
    (
        "hover/pick 域",
        &[
            "FUN_6f3645e0(光标类判定→FUN_6f1b9690)",
            "FUN_6f364960",
            "FUN_6f372f10(582B)",
            "FUN_6f37a900(5498B)",
            "FUN_6f37be80(框选投影器=CAM-EV3)",
            "FUN_6f373690(点选拾取核=e0335)",
            "FUN_6f36d700",
            "FUN_6f36d5c0",
            "FUN_6f3c2a90(CBuildMode=e0262)",
        ],
    ),
    (
        "frameui 域",
        &["FUN_6f0b3240", "FUN_6f0b3c40", "FUN_6f0b3e60"],
    ),
    ("路由器", &["FUN_6f09b490", "FUN_6f099a50"]),
];

/// 相机/平移域零读者负结论（⑧；产品侧承载注=modes.rs ca 臂读点同源标注）。
pub const CAMERA_DOMAIN_ZERO_READERS: &str =
    "DAT_6fbb9e04/08/0c 读者族=访问器原语/hover-pick/frameui/路由器四域——相机平移域零读者（e0213 增补⑧）";
