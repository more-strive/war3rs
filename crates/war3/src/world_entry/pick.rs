//! 对局窗口点选拾取（E-0335 Q4 点选谓词的产品接线面＋E-0313 世界拾取
//! 结果域；2026-12-18 用户报障「鼠标进入游戏后没有选中重渲染/点击效果」
//! 消费落码窗——可选旗供给同刀，见 `tick_exec::records::UnitRecord::
//! flags_20`）。
//!
//! # ①定位
//!
//! 把 [`crate::game_input::pickup::pick_nearest`]（E-0335 Q4 纯核单一源）
//! 接到窗口化客户端的「光标→相机→脚本单位」读面：命中→
//! [`WorldEntryChain::select_entity`]、空点→[`WorldEntryChain::
//! clear_selection`]；HUD 选中态呈现（`game_hud::selection`）经既有
//! `apply_world` 链随选集变化重渲染。
//!
//! # ②证据锚（全部在库，零新取证）
//!
//! - **点选谓词**：`FUN_6f37a620`＝投影→`dist²=(y−cursor_y)²+(x−cursor_x)²`
//!   →近优先排序→逐个可选门取最近（E-0335 Q4；比较器 `0x6f373160` 真值
//!   ＝INPUT-EV3 Q4 A1–A5——纯核单一源 [`crate::game_input::pickup`] 复用，
//!   零复制）。
//! - **可选门**：`byte[unit+0x20] & 2`（E-0328 §2.1 加选门读位；E-0278 R529
//!   定谳③机器复钉 `test byte ptr [esi+0x20],2` @0x6f1f3d6e；E-0340
//!   `FUN_6f377400` kind1 门链同位）。运行期供给＝产品创建期缺省（R525 落码·
//!   R529 定谳④勘正＝引擎创建链尾站 `FUN_6f6608c0(unit,1)` 走订单记录链
//!   no-op·真供给机制＝R529 沿留⑤未取证）＋`SetSelectable`（`FUN_6f67a8c0`
//!   ＝CUnit vt slot40 写方·R529 定谳③）。
//! - **位置投影**：引擎＝unit `vt+0xe0(out;0,-1,0)` 屏幕投影（E-0335 Q4）；
//!   产品读面＝E-0250 增补六 C20 `unit_position`（现行 x/y）＋地面 z＝相机
//!   域采样器（E-0323 增补节 ⑤ 九点核供给链，`camera_fog().camera.ground_z`）
//!   ；相机投影矩阵单一源＝`game_camera::from_state`（E-0254/E-0295/E-0323
//!   消费面，调用方供给）。
//! - **光标屏幕坐标**：引擎＝`DAT_6fbb9e04/0c` 缓存域（E-0335 Q3 ca 臂）；
//!   产品＝winit 客户域物理像素（`WinitInputHost::last_cursor`/事件坐标）。
//! - **写选集**：引擎 c9 按下臂 `0x6f3a4fe0→FUN_6f373690→FUN_6f379120`
//!   应用（E-0335 Q2/Q3；E-0340 `FUN_6f377400` 单击选入双臂）；产品＝
//!   [`WorldEntryChain::select_entity`]／[`WorldEntryChain::clear_selection`]
//!   模型层簿记（引擎选择状态数组域未逐句＝E-0210 未决④沿守）。
//!
//! # ③产品等价声明（显式输入域，不冒充引擎读数）
//!
//! - **候选集**：引擎＝射线深判 `FUN_6f3655d0` 命中集（深体 1191 条＝e0333
//!   未决⑦沿留，网格查询族未建模）；产品＝视口内脚本单位投影＋近选半径
//!   [`PICK_RADIUS_PX`] 截断——非引擎射线等价，显式承载。
//! - **等距序**：[`crate::game_input::pickup::SortStability::Stable`] 显式
//!   输入（引擎 qsort `0x6f881240` 稳定性未取证＝INPUT-EV3 Q4 沿留）。
//! - **空点清选**：引擎空快照应用宿主 `0x6f372a90`（E-0335 Q3 六宿主表）
//!   的产品等价；精确臂链沿留。
//!
//! # ④未决/沿留（不猜不造）
//!
//! 双击循选／shift 加选（`FUN_6f377400` kind1 双臂语义）、框选（0x1a0068
//! 拖选）、右键订单（`FUN_6f3a62a0` 分派域）、命令卡按钮命中
//! （`FUN_6f3a5530`）、CTargetMode 换持与预选高亮（R353 域）、点击确认音
//! （E-0213 `unit_ack` 接线）、选圈 GPU 发射（E-0264 SPLAT-W2 frame3d 域）
//! ＝各自域沿留。前置实体（war3map.doo 静态审计对象）非可操作单位＝不入
//! 候选（`MODEL_DECLARATIONS` 既有边界）。

use super::*;

use crate::game_input::pickup::{pick_nearest, PickupUnit, SortStability};
use crate::world_entities::EntityId;

/// 点选近选半径（客户区物理像素；产品显式输入——引擎候选集＝射线深判命中
/// 集〔`FUN_6f3655d0` 深体＝e0333 未决⑦沿留〕无半径域，本面以屏幕近选截断
/// 承载，非引擎射线等价）。
pub const PICK_RADIUS_PX: f32 = 24.0;

/// 世界点→客户区屏幕像素（列主序 `view_proj`×视口；NDC 映射与
/// `camstate::mouse_pan::unproject_ground` 互逆同向：屏幕 y 向下→NDC y
/// 向上、wgpu NDC z∈[0,1]）。`w<=0`＝相机后方＝None；投影出视口＝None
/// （引擎候选＝射线命中必在视口内的产品等价门）。
pub fn project_world_to_screen(
    view_proj: &[f32; 16],
    viewport: [f32; 2],
    world: [f32; 3],
) -> Option<[f32; 2]> {
    let [w, h] = viewport;
    if !(w > 0.0 && h > 0.0) {
        return None;
    }
    let clip = [
        view_proj[0] * world[0] + view_proj[4] * world[1] + view_proj[8] * world[2] + view_proj[12],
        view_proj[1] * world[0] + view_proj[5] * world[1] + view_proj[9] * world[2] + view_proj[13],
        view_proj[2] * world[0]
            + view_proj[6] * world[1]
            + view_proj[10] * world[2]
            + view_proj[14],
        view_proj[3] * world[0]
            + view_proj[7] * world[1]
            + view_proj[11] * world[2]
            + view_proj[15],
    ];
    if !(clip[3] > 0.0 && clip[3].is_finite()) {
        return None;
    }
    let ndc = [clip[0] / clip[3], clip[1] / clip[3], clip[2] / clip[3]];
    if !(ndc[2] >= 0.0 && ndc[2] <= 1.0) {
        return None;
    }
    let px = [(ndc[0] + 1.0) * 0.5 * w, (1.0 - ndc[1]) * 0.5 * h];
    (px[0] >= 0.0 && px[0] <= w && px[1] >= 0.0 && px[1] <= h).then_some(px)
}

impl WorldEntryChain {
    /// 光标近选拾取（E-0335 Q4 产品接线面）：活性脚本单位→投影→
    /// [`pick_nearest`]（可选门＋近优先）→半径截断。命中返实体；空返 None
    /// （调用方＝空点清选）。`view_proj`＝当前相机帧（调用方经
    /// `game_camera::from_state` 单源）；地面 z 取相机域采样器（缺席＝0.0
    /// 承载——车道未供给地形时如实用 0，非引擎读数）。
    pub fn pick_script_unit_at(
        &self,
        cursor: [f32; 2],
        view_proj: &[f32; 16],
        viewport: [f32; 2],
        radius_px: f32,
    ) -> Option<EntityId> {
        if !(radius_px.is_finite() && radius_px > 0.0) {
            return None;
        }
        let Some(lane) = self.script.as_ref() else {
            return None;
        };
        let core = &lane.domain.core;
        let ground_z = core
            .camera_fog()
            .camera
            .ground_z
            .as_ref()
            .map(|s| move |x: f32, y: f32| (s.0)(x, y));
        let mut id_to_entity = Vec::new();
        let mut candidates = Vec::new();
        for (&handle, rec) in core.units() {
            if rec.removed {
                continue;
            }
            let Some(entity) = core.world_entity_of(handle) else {
                continue;
            };
            let p = core.unit_position(handle).unwrap_or([rec.x, rec.y]);
            let z = ground_z.as_ref().map_or(0.0, |g| g(p[0], p[1]));
            let Some(proj) = project_world_to_screen(view_proj, viewport, [p[0], p[1], z]) else {
                continue;
            };
            id_to_entity.push((entity.get(), entity));
            candidates.push(PickupUnit {
                id: entity.get(),
                proj: (proj[0], proj[1]),
                selectable: rec.flags_20 & 2 != 0,
            });
        }
        if candidates.is_empty() {
            return None;
        }
        // 等距序＝Stable 显式输入（引擎 qsort 稳定性未取证＝沿留）；可选门
        // ＝记录位（E-0328 §2.1 读位）。
        let scan = pick_nearest(&candidates, (cursor[0], cursor[1]), SortStability::Stable);
        let hit = scan.nearest?;
        let radius_sq = radius_px * radius_px;
        (hit.dist_sq <= radius_sq).then(|| {
            id_to_entity
                .iter()
                .find(|(id, _)| *id == hit.id)
                .map(|(_, entity)| *entity)
                .expect("候选表自洽：pick_nearest 返回值来自候选集")
        })
    }
}
