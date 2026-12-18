//! 鼠标镜头平移（屏幕边缘滚动＋中键拖拽）：产品显式输入承载。
//!
//! # 证据链与沿守
//!
//! - **速度基**＝[`SPEED_BASE`]（R346⑥ PE 直读 `[0x6f951ea8/1eac]` 3000.0f，
//!   与 [`super::key_scroll`] 同一单一源）；速度因子缺省 1.0＝显式输入
//!   （`[cam+0x500]` 读数沿留，同 key_scroll 沿守 1）。
//! - **六门路由**＝[`super::edge_pan_drive::scroll_arm_route`] 单一源；供给表
//!   [`ScrollGateSupply`] 缺省面同 key_scroll（in_game 由调用方按会话相位
//!   覆写）。
//! - **边缘方向语义**＝产品显式输入：屏幕左缘→X−、右缘→X+、上缘→Y+、
//!   下缘→Y−（与 [`super::key_scroll::KEY_AXIS_DELTA`] 业务名同向，屏幕上方
//!   对应世界 +Y）。引擎边缘滚动的方向码写站/像素检测＝R346⑨a 运行期沿留，
//!   本面不冒充引擎真值；带宽 [`EDGE_BAND_PX`] 同属产品显式输入。
//! - **中键拖拽**＝`camstate::drag_scroll` 模型语义（E-0340 增补：抓取地形
//!   随光标、目标点反向平移）的显式输入承载：`FUN_6f0d2370` 体级未逐
//!   （R410 U1）＝不冒充其捕获视基，改用相机帧 `view_proj` 逆矩阵反投影到
//!   捕获地面 z 平面；相机投影公式单一源＝既有 `game_camera::from_state`
//!   （E-0254/E-0295/E-0323 消费面）。拖拽每帧增量＝`base − new_world`，
//!   写回 [`crate::world_entry::WorldEntryChain::camera_scroll_step`]。
//! - **不施加边界钳制**：与 key_scroll 同（钳制由相机读面既有链施加）。

use super::edge_pan_drive::{scroll_arm_route, ScrollArmRoute, SPEED_BASE};
use super::key_scroll::ScrollGateSupply;
use crate::render::model3d::Mat4;

/// 屏幕边缘滚动带宽（客户区物理像素；产品显式输入——非引擎读数）。
pub const EDGE_BAND_PX: f32 = 16.0;

/// 中键拖拽会话快照（按下首帧捕获：视投影逆矩阵＋地面 z 平面＋抓取世界点）。
#[derive(Debug, Clone, Copy, PartialEq)]
struct DragSession {
    view_proj_inv: Mat4,
    z_plane: f32,
    base: [f32; 3],
}

/// 鼠标镜头平移状态机（事件镜像→逐帧位移；纯状态零平台依赖）。
#[derive(Debug, Clone, Default)]
pub struct MousePanState {
    cursor: Option<[f32; 2]>,
    middle_down: bool,
    dragging: bool,
    drag: Option<DragSession>,
}

impl MousePanState {
    /// 光标移动（客户区物理像素）。
    pub fn on_cursor_moved(&mut self, x: f32, y: f32) {
        self.cursor = Some([x, y]);
    }

    /// 光标离开客户区（边缘滚动停；进行中的拖拽保基等待回入）。
    pub fn on_cursor_left(&mut self) {
        self.cursor = None;
    }

    /// 焦点变化（失焦＝清光标并取消拖拽）。
    pub fn on_focus(&mut self, focused: bool) {
        if !focused {
            self.cancel_drag();
            self.cursor = None;
        }
    }

    /// 中键按下/释放（`pressed`＝winit `ElementState::Pressed`）。
    pub fn on_middle_button(&mut self, pressed: bool) {
        if pressed {
            if !self.middle_down {
                // 新手势：清旧会话，下一帧按当前相机重新捕获。
                self.drag = None;
                self.dragging = false;
            }
            self.middle_down = true;
        } else {
            self.middle_down = false;
            self.drag = None;
            self.dragging = false;
        }
    }

    /// 取消拖拽（模态菜单/失焦/相位门关）。
    pub fn cancel_drag(&mut self) {
        self.middle_down = false;
        self.dragging = false;
        self.drag = None;
    }

    /// 当前是否在拖拽。
    pub fn is_dragging(&self) -> bool {
        self.dragging
    }

    /// 当前光标读数（用于诊断/测试）。
    pub fn cursor(&self) -> Option<[f32; 2]> {
        self.cursor
    }

    /// 按下首帧捕获拖拽会话：`view_proj`＝当前相机帧视图投影（wgpu NDC
    /// z∈[0,1]），`z_plane`＝抓取地面 z。未按下/已在拖拽/光标或矩阵无效＝
    /// false（不建立会话）。
    pub fn begin_drag(&mut self, view_proj: &Mat4, z_plane: f32, viewport: [f32; 2]) -> bool {
        if !self.middle_down || self.dragging {
            return false;
        }
        let Some(cursor) = self.cursor else {
            return false;
        };
        let Some(view_proj_inv) = mat4_invert(view_proj) else {
            return false;
        };
        let Some(base) = unproject_ground(&view_proj_inv, viewport, cursor, z_plane) else {
            return false;
        };
        self.drag = Some(DragSession {
            view_proj_inv,
            z_plane,
            base,
        });
        self.dragging = true;
        true
    }

    /// 本帧拖拽位移 `(dx, dy)`（世界单位）：抓取点随光标、目标点反向平移；
    /// 内部更新抓取基（增量语义）。六门路由经 `gates`；未拖拽/光标缺席/门败
    /// ＝零位移（门败时仍更新基，避免恢复瞬间跳变）。
    pub fn drag_delta(&mut self, viewport: [f32; 2], gates: &ScrollGateSupply) -> [f32; 2] {
        if !self.dragging {
            return [0.0, 0.0];
        }
        let Some(cursor) = self.cursor else {
            return [0.0, 0.0];
        };
        let Some(session) = self.drag.as_mut() else {
            return [0.0, 0.0];
        };
        let Some(new_world) =
            unproject_ground(&session.view_proj_inv, viewport, cursor, session.z_plane)
        else {
            return [0.0, 0.0];
        };
        let delta = [
            session.base[0] - new_world[0],
            session.base[1] - new_world[1],
        ];
        session.base = new_world;
        if scroll_arm_route(true, &gates.gates()) != ScrollArmRoute::Apply {
            return [0.0, 0.0];
        }
        delta
    }

    /// 本帧边缘滚动位移 `(dx, dy)`：光标落在客户区边缘带内→对应轴 ±1
    /// （双角双轴独立分量，不归一）；× [`SPEED_BASE`] × `speed` × `dt`。
    /// 拖拽中/中键按住/光标缺席/零尺寸/非正 dt/门败＝零位移。
    pub fn edge_delta(
        &self,
        viewport: [f32; 2],
        gates: &ScrollGateSupply,
        speed: f32,
        dt: f32,
    ) -> [f32; 2] {
        if self.dragging || self.middle_down {
            return [0.0, 0.0];
        }
        let Some([x, y]) = self.cursor else {
            return [0.0, 0.0];
        };
        let [w, h] = viewport;
        if !(w > 0.0 && h > 0.0 && dt > 0.0 && speed.is_finite() && dt.is_finite()) {
            return [0.0, 0.0];
        }
        if !(x.is_finite() && y.is_finite()) || x < 0.0 || y < 0.0 || x > w || y > h {
            return [0.0, 0.0];
        }
        let mut ax = 0.0f32;
        let mut ay = 0.0f32;
        if x <= EDGE_BAND_PX {
            ax = -1.0;
        } else if x >= w - EDGE_BAND_PX {
            ax = 1.0;
        }
        if y <= EDGE_BAND_PX {
            ay = 1.0;
        } else if y >= h - EDGE_BAND_PX {
            ay = -1.0;
        }
        if ax == 0.0 && ay == 0.0 {
            return [0.0, 0.0];
        }
        if scroll_arm_route(true, &gates.gates()) != ScrollArmRoute::Apply {
            return [0.0, 0.0];
        }
        let scale = SPEED_BASE * speed * dt;
        [ax * scale, ay * scale]
    }
}

/// 列主序 4×4 矩阵求逆（余子式展开；奇异/近奇异＝None）。
pub fn mat4_invert(m: &Mat4) -> Option<Mat4> {
    // 转行主序便于余子式书写：a[行][列] = m[列*4 + 行]。
    let a = [
        [m[0], m[4], m[8], m[12]],
        [m[1], m[5], m[9], m[13]],
        [m[2], m[6], m[10], m[14]],
        [m[3], m[7], m[11], m[15]],
    ];
    let det3 = |b: [[f32; 3]; 3]| -> f32 {
        b[0][0] * (b[1][1] * b[2][2] - b[1][2] * b[2][1])
            - b[0][1] * (b[1][0] * b[2][2] - b[1][2] * b[2][0])
            + b[0][2] * (b[1][0] * b[2][1] - b[1][1] * b[2][0])
    };
    let minor = |row: usize, col: usize| -> f32 {
        let mut b = [[0.0f32; 3]; 3];
        let mut rr = 0;
        for r in 0..4 {
            if r == row {
                continue;
            }
            let mut cc = 0;
            for c in 0..4 {
                if c == col {
                    continue;
                }
                b[rr][cc] = a[r][c];
                cc += 1;
            }
            rr += 1;
        }
        det3(b)
    };
    let cofactor = |r: usize, c: usize| -> f32 {
        let m = minor(r, c);
        if (r + c) % 2 == 0 {
            m
        } else {
            -m
        }
    };
    let det = a[0][0] * cofactor(0, 0)
        + a[0][1] * cofactor(0, 1)
        + a[0][2] * cofactor(0, 2)
        + a[0][3] * cofactor(0, 3);
    if !det.is_finite() || det.abs() < 1e-12 {
        return None;
    }
    let inv_det = 1.0 / det;
    let mut out = [0.0f32; 16];
    for r in 0..4 {
        for c in 0..4 {
            // inv[c][r] = cofactor(r, c) / det（转置伴随）。
            out[r * 4 + c] = cofactor(r, c) * inv_det;
        }
    }
    Some(out)
}

/// 列主序矩阵 × 齐次向量。
fn mat4_transform(m: &Mat4, v: [f32; 4]) -> [f32; 4] {
    let mut out = [0.0f32; 4];
    for (r, slot) in out.iter_mut().enumerate() {
        *slot = m[r] * v[0] + m[4 + r] * v[1] + m[8 + r] * v[2] + m[12 + r] * v[3];
    }
    out
}

fn unproject_ndc(view_proj_inv: &Mat4, nx: f32, ny: f32, nz: f32) -> Option<[f32; 3]> {
    let p = mat4_transform(view_proj_inv, [nx, ny, nz, 1.0]);
    if p[3].abs() < 1e-12 {
        return None;
    }
    Some([p[0] / p[3], p[1] / p[3], p[2] / p[3]])
}

/// 视投影逆矩阵反投影光标到水平面 `z_plane`：NDC 映射
/// `nx=2u−1`、`ny=1−2v`（客户区左上原点、屏幕 y 向下→NDC y 向上），
/// 近平面 NDC z=0/远平面 z=1（wgpu 裁剪域，`ndc_z_unit_range` 产物）。
pub fn unproject_ground(
    view_proj_inv: &Mat4,
    viewport: [f32; 2],
    cursor: [f32; 2],
    z_plane: f32,
) -> Option<[f32; 3]> {
    let [w, h] = viewport;
    if !(w > 0.0 && h > 0.0) {
        return None;
    }
    let [cx, cy] = cursor;
    if !(cx.is_finite() && cy.is_finite() && z_plane.is_finite()) {
        return None;
    }
    let nx = 2.0 * (cx / w) - 1.0;
    let ny = 1.0 - 2.0 * (cy / h);
    let near = unproject_ndc(view_proj_inv, nx, ny, 0.0)?;
    let far = unproject_ndc(view_proj_inv, nx, ny, 1.0)?;
    let dz = far[2] - near[2];
    if !dz.is_finite() || dz.abs() < 1e-9 {
        return None;
    }
    let t = (z_plane - near[2]) / dz;
    if !t.is_finite() {
        return None;
    }
    Some([
        near[0] + (far[0] - near[0]) * t,
        near[1] + (far[1] - near[1]) * t,
        z_plane,
    ])
}
