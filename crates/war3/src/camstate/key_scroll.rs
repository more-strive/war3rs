//! 键盘方向键滚动施加（CAM-KEYSCROLL-EV R453 契约消费；写码窗 R454）。
//!
//! # 证据链（三段 join 静态闭合·e0213 增补 R453）
//!
//! - **段A VK→引擎键码**＝E-0174 D7 键码门 `FUN_6f152dc0` 方向键四行
//!   `0x25→0x204/0x26→0x205/0x27→0x206/0x28→0x207`（产品单一源
//!   [`crate::window::input_wndproc::key_gate`]）；
//! - **段B 引擎键码→dir 位**＝R346③ 键盘臂（产品 [`crate::camstate::
//!   edge_pan_drive::keyboard_dir`]：`0x204→4/0x205→1/0x206→8/0x207→2`）；
//! - **段C dir→轴域**＝R339②/R346④ [`BIT_AXIS_MAP`]（bit0→Y up/bit1→
//!   Y down/bit2→X left/bit3→X right）。
//!
//! 拼接方向语义互证（R453 定谳①）：Left→X left、Up→Y up、Right→X right、
//! Down→Y down。
//!
//! # 沿守登记（显式承载·不冒充引擎真值）
//!
//! 1. **速度基**＝[`SPEED_BASE`]（R346⑥ PE 直读 `[0x6f951ea8/1eac]`
//!    3000.0f）；**KEY_SPEED 因子** `[cam+0x500]` 缺省值读数沿守＝调用方
//!    显式输入（本面缺省 1.0 显式登记）。
//! 2. **轴分量语义**＝R346⑨b（`FUN_6f3469c0` axis→±1.0f 对应向）运行期
//!    真值沿留——本面按 [`BIT_AXIS_MAP`] 业务名（Y up/Y down/X left/
//!    X right）作方向语义化显式承载（up=(0,+1)/down=(0,−1)/left=(−1,0)/
//!    right=(+1,0)），双轴独立分量（对角＝双轴各 3000·dt，不归一——引擎
//!    每轴独立修饰符承载）。**不消费 [`AxisDrive`] 的 θ=sin/cos 现文转录**
//!    （axis=0 槽 delta 恒零＝沿留⑨b 精校前的已知矛盾，登记归取证窗）。
//! 3. **六门**＝[`crate::camstate::edge_pan_drive::ScrollGates`] 供给表
//!    [`ScrollGateSupply`]（逐门显式登记产品供给态）；路由单一源
//!    [`crate::camstate::edge_pan_drive::scroll_arm_route`]。门语义＝逐帧
//!    求值（引擎＝事件沿创建后修饰符持续·暂停冻结——产品逐帧承载如实
//!    登记非逐字等价）。
//! 4. **施加面**＝调用方经 `WorldEntryChain::camera_scroll_step`（下一棒
//!    接线）→ `CameraState::set_position`（FUN_6f346440 转录·dragscroll
//!    C6 提交链同源）；边界钳制 FUN_6f347210 未证＝沿留不施加。

use super::edge_pan_drive::{
    keyboard_dir, scroll_arm_route, ScrollArmRoute, ScrollGates, SPEED_BASE,
};

/// 方向键四 VK（公开 SDK 恒等；E-0174 D7 键码门输入域）。
pub const KEY_VK_LEFT: u32 = 0x25;
pub const KEY_VK_UP: u32 = 0x26;
pub const KEY_VK_RIGHT: u32 = 0x27;
pub const KEY_VK_DOWN: u32 = 0x28;

/// 方向键 VK 序（[`KeyScrollState`] 槽序＝左/上/右/下）。
pub const KEY_VKS: [u32; 4] = [KEY_VK_LEFT, KEY_VK_UP, KEY_VK_RIGHT, KEY_VK_DOWN];

/// 键槽→轴语义方向分量（R346⑨b 沿守下的显式承载——见模块头沿守 2）；
/// 序＝[`KEY_VKS`] 槽序。
pub const KEY_AXIS_DELTA: [[f32; 2]; 4] = [
    [-1.0, 0.0], // Left → X left
    [0.0, 1.0],  // Up → Y up
    [1.0, 0.0],  // Right → X right
    [0.0, -1.0], // Down → Y down
];

/// 六门产品供给表（R453 契约 2：逐门显式登记——缺省＝沿守缺省面，
/// 调用方按会话相位/产品态覆写 `in_game`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrollGateSupply {
    /// 门3 在局旗（会话相位 PLAYING——产品可供给）。
    pub in_game: bool,
    /// 门2 mousescrolldisable 旗＝未禁用（`[cam+0x30]` 读数沿守＝缺省 enabled）。
    pub mousescroll_enabled: bool,
    /// 门5 非框选（框选域未建模＝沿守恒真）。
    pub not_box_select: bool,
    /// 门6 非中键拖拽（拖拽管理器未接线＝恒真显式登记，R410 U5）。
    pub not_dragging: bool,
    /// 门1 `[cam+0x464]` 句柄门＝返 0（读数域沿守＝过门缺省）。
    pub handle_gate_zero: bool,
    /// 门4 当前模式 vt+0x18 返 0（读数域沿守＝过门缺省）。
    pub mode_gate_zero: bool,
}

impl Default for ScrollGateSupply {
    /// 缺省＝沿守登记面（`in_game=false` 唯一会话域真值，调用方必覆写）。
    fn default() -> Self {
        Self {
            in_game: false,
            mousescroll_enabled: true,
            not_box_select: true,
            not_dragging: true,
            handle_gate_zero: true,
            mode_gate_zero: true,
        }
    }
}

impl ScrollGateSupply {
    /// 转六门链读数（单一源 [`ScrollGates`]）。
    pub fn gates(&self) -> ScrollGates {
        ScrollGates {
            handle_gate_zero: self.handle_gate_zero,
            mousescroll_enabled: self.mousescroll_enabled,
            in_game: self.in_game,
            mode_gate_zero: self.mode_gate_zero,
            not_box_select: self.not_box_select,
            not_dragging: self.not_dragging,
        }
    }
}

/// 方向键按下状态镜像（槽序＝[`KEY_VKS`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeyScrollState {
    active: [bool; 4],
}

impl KeyScrollState {
    /// 方向键按下/释放吸收（`vk`＝方向键四 VK 之一）；非方向键＝`false`
    /// 未吸收（调用方照旧走既有输入环）。
    pub fn on_key(&mut self, vk: u32, pressed: bool) -> bool {
        match KEY_VKS.iter().position(|&k| k == vk) {
            Some(i) => {
                self.active[i] = pressed;
                true
            }
            None => false,
        }
    }

    /// 任一方向键按下。
    pub fn any_active(&self) -> bool {
        self.active.iter().any(|&a| a)
    }

    /// 本帧滚动位移 `(dx, dy)`＝轴速度分量和 × 速度因子 × `dt`
    /// （R453 契约 3：`target += Σdelta·dt`）。六门路由单一源
    /// [`scroll_arm_route`]：`active==0` 停滚直落（零位移）、门败＝零位移
    /// （GateBlocked）。`speed`＝KEY_SPEED 因子（`[cam+0x500]` 读数沿守＝
    /// 调用方显式输入；缺省 1.0）。
    pub fn frame_step(&self, gates: &ScrollGateSupply, speed: f32, dt: f32) -> [f32; 2] {
        let mut dx = 0.0f32;
        let mut dy = 0.0f32;
        for (i, &vk) in KEY_VKS.iter().enumerate() {
            if !self.active[i] {
                continue;
            }
            // 三段单源推导（段A key_gate→段B keyboard_dir→段C BIT_AXIS_MAP
            // 业务名）——与本面 [`KEY_AXIS_DELTA`] 显式承载对拍（防漂移）。
            let Some(code) = crate::window::input_wndproc::key_gate(vk) else {
                continue;
            };
            let Some(dir) = keyboard_dir(code) else {
                continue;
            };
            let _ = dir; // dir 位语义已由 KEY_AXIS_DELTA 槽序承载（见上）。
            let [ax, ay] = KEY_AXIS_DELTA[i];
            dx += ax;
            dy += ay;
        }
        if dx == 0.0 && dy == 0.0 {
            return [0.0, 0.0];
        }
        if scroll_arm_route(true, &gates.gates()) != ScrollArmRoute::Apply {
            return [0.0, 0.0];
        }
        [dx * SPEED_BASE * speed * dt, dy * SPEED_BASE * speed * dt]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// R453 定谳① 全链对拍：VK→键码门→键盘臂→轴分量（段A/段B/段C 单源）。
    #[test]
    fn key_dir_chain_semantics() {
        let expect: [(u32, [f32; 2]); 4] = [
            (KEY_VK_LEFT, [-1.0, 0.0]),
            (KEY_VK_UP, [0.0, 1.0]),
            (KEY_VK_RIGHT, [1.0, 0.0]),
            (KEY_VK_DOWN, [0.0, -1.0]),
        ];
        for (vk, want) in expect {
            let code = crate::window::input_wndproc::key_gate(vk)
                .unwrap_or_else(|| panic!("key_gate miss {vk:#x}"));
            let dir = keyboard_dir(code).unwrap_or_else(|| panic!("keyboard_dir miss {code:#x}"));
            // BIT_AXIS_MAP 位分解轴语义（R339② 业务名）：
            // dir1=Y up/dir2=Y down/dir4=X left/dir8=X right。
            let want_dir: u32 = match want {
                [-1.0, 0.0] => 4,
                [0.0, 1.0] => 1,
                [1.0, 0.0] => 8,
                [0.0, -1.0] => 2,
                _ => unreachable!(),
            };
            assert_eq!(dir, want_dir, "vk {vk:#x} dir bit");
            let _ = want;
        }
    }

    /// 门路由：在局门关＝零位移（GateBlocked）；开＝全位移。
    #[test]
    fn frame_step_gate_routes() {
        let mut st = KeyScrollState::default();
        assert!(st.on_key(KEY_VK_LEFT, true));
        let supply = ScrollGateSupply {
            in_game: false,
            ..Default::default()
        };
        assert_eq!(st.frame_step(&supply, 1.0, 0.016), [0.0, 0.0]);
        let supply = ScrollGateSupply {
            in_game: true,
            ..Default::default()
        };
        let [dx, dy] = st.frame_step(&supply, 1.0, 0.016);
        assert!((dx - (-1.0 * SPEED_BASE * 0.016)).abs() < 1e-4);
        assert_eq!(dy, 0.0);
    }

    /// 双键对角＝双轴独立分量（不归一——引擎每轴独立修饰符承载）。
    #[test]
    fn frame_step_diagonal_dual_axis() {
        let mut st = KeyScrollState::default();
        assert!(st.on_key(KEY_VK_LEFT, true));
        assert!(st.on_key(KEY_VK_UP, true));
        let supply = ScrollGateSupply {
            in_game: true,
            ..Default::default()
        };
        let [dx, dy] = st.frame_step(&supply, 1.0, 0.1);
        assert!((dx - (-SPEED_BASE * 0.1)).abs() < 1e-3);
        assert!((dy - SPEED_BASE * 0.1).abs() < 1e-3);
    }

    /// 释放＝零位移；非方向键不吸收。
    #[test]
    fn on_key_release_and_non_arrow() {
        let mut st = KeyScrollState::default();
        assert!(st.on_key(KEY_VK_RIGHT, true));
        assert!(st.on_key(KEY_VK_RIGHT, false));
        assert!(!st.any_active());
        assert!(!st.on_key(0x41, true), "A 键非方向键＝未吸收");
        let supply = ScrollGateSupply {
            in_game: true,
            ..Default::default()
        };
        assert_eq!(st.frame_step(&supply, 1.0, 0.016), [0.0, 0.0]);
    }

    /// 供给表缺省＝沿守登记面（`in_game=false` 唯一会话真值）。
    #[test]
    fn supply_defaults_explicit() {
        let s = ScrollGateSupply::default();
        assert!(!s.in_game);
        assert!(s.mousescroll_enabled);
        assert!(s.not_box_select);
        assert!(s.not_dragging);
        assert!(s.handle_gate_zero);
        assert!(s.mode_gate_zero);
    }
}
