//! 相机跟随 pan 直连整合（双击组唤回命中→FUN_6f34dae0 门链→PanCameraTo
//! 产品面直连）：R583 沿留③「camstate 域消费面·drag_scroll 式」消费落码
//! （BATTLE-CAMFOLLOW-W 2026-12-20；纯消费零 REA job）。
//!
//! # 定位
//!
//! `game_input::ctrlgroup` 的跟随决策单源（[`camera_follow_on_hit`]＝
//! FUN_6f34dae0 五门链产品化·R583 落）在本域闭合成产品面直连：pan 回调
//! 形在此绑定到 [`GameCamera::pan_instant`]（`FUN_6f344420` 转录·
//! PanCameraTo 产品面 `cam_mgr::FN_PAN_INSTANT` 同址）——门链过→单位
//! 位置显式输入→pan 即施，不再留未绑定回调。先例＝[`super::drag_scroll`]
//! `slot3_dispatch`（camstate 域 join game_input 单源零复制）。
//!
//! # 证据锚
//!
//! - `docs/evidence/e0340.md:564`＝FUN_6f34dae0（146B/9blk）对象位置→
//!   相机跟随体：target 门 FUN_6f343250([CGameUI+0x254]) 零→param_1
//!   {+0xc,+0x10} FUN_6f037350 句柄体→[h+0xc]=='lga+'（E-0319 join）∧
//!   [h+0x20]==0→vt+0x100(0,4)→FUN_6f666d50(·,&out,0) 位置读（E-0254
//!   事实D join）→getter（FUN_6f34da20）→FUN_6f346440；同段
//!   FUN_6f34daa0（64B/3blk）＝PanCameraTo 核心（同尾提交）；
//! - `docs/evidence/e0328.md` R583 消费注记＝门链/消费面单源承载契约＋
//!   沿留③「相机跟随 pan 实际直连（camstate 消费面·drag_scroll 式）＝
//!   整合窗」（本刀任务面）；
//! - `cam_mgr::FN_PAN_INSTANT`（0x6f34_4420）＋E-0213 P2 摄像机刀
//!   [`GameCamera::pan_instant`] 转录面（常速 3000 u/s·dist<0.001 即时
//!   落位 vec z=0）；
//! - E-0254 事实D＝FUN_6f666d50 位置读体级（[`super::camera::
//!   ManagerTargetCache`] 消费）——单位位置显式输入不重证。
//!
//! # 机械转录
//!
//! 门链与主单位门零复制（join [`crate::game_input::ctrlgroup`] 单源，
//! R583 已落）；直连面只做回调绑定，不重转录门序、不重转录 pan 原语。
//!
//! # UNPROVEN 边界（沿留不猜补）
//!
//! 1. 引擎跟随尾提交原语＝FUN_6f346440（getter→提交·e0340:564）与产品
//!    承载 PanCameraTo 产品面 FUN_6f344420（R583 契约既定）＝两瞬移面
//!    差异登记沿留（尾原语体级转录归取证窗；本整合按 R583 契约承载，
//!    不猜测替换）。
//! 2. 运行期接线（产品 host 侧 dbl_hit→本驱动调用）＝R583 沿留⑤
//!    「FUN_6f30df40 读数实际接线＝运行期整合」域，归后续窗；本刀＝
//!    模型层直连。
//! 3. FUN_6f666d50 位置读的产品供给（实体域位置查询）不在本面（显式
//!    输入——R583 `camera_follow_on_hit` 契约原样）。

// ===== VA 常量带（e0340:564 门链＋cam_mgr join；测试侧跨带恒等 assert） =====

/// 函数与站址带（模块名 `follow_va` 避让同域 `drag_va`/`edge_pan::va`
/// 先例同型）。
pub mod follow_va {
    /// `FUN_6f34dae0`＝对象位置→相机跟随体（146B/9blk；e0340:564）。
    pub const FN_FOLLOW_BODY: u32 = 0x6f34_dae0;
    /// `FUN_6f34daa0`＝PanCameraTo 核心（64B/3blk；e0340:564——与跟随体
    /// 同尾 getter→FUN_6f346440 提交）。
    pub const FN_PAN_CORE: u32 = 0x6f34_daa0;
    /// `FUN_6f343250`＝[CGameUI+0x254] target 门 getter（e0340:564）。
    pub const FN_TARGET_GETTER: u32 = 0x6f34_3250;
    /// `FUN_6f037350`＝句柄解析体（e0340:564）。
    pub const FN_HANDLE_RESOLVE: u32 = 0x6f03_7350;
    /// `FUN_6f666d50`＝位置读（E-0254 事实D 体级在档；e0340:564 join）。
    pub const FN_POS_READ: u32 = 0x6f66_6d50;
    /// `FUN_6f34da20`＝[CGameUI+0x254] 相机管理器 getter（值同
    /// [`super::cam_mgr::FN_MGR_GETTER`] join）。
    pub const FN_CAM_GETTER: u32 = 0x6f34_da20;
    /// `FUN_6f346440`＝相机提交（值同 [`super::cam_mgr::FN_POSITION`] join；
    /// e0340:564 跟随体/PanCameraTo 核心共尾）。
    pub const FN_CAM_COMMIT: u32 = 0x6f34_6440;
    /// `FUN_6f344420`＝PanCameraTo 瞬移（值同
    /// [`super::cam_mgr::FN_PAN_INSTANT`] join；直连施加面＝本模块 pan
    /// 绑定原语）。
    pub const FN_PAN_INSTANT: u32 = 0x6f34_4420;
}

// ===== 直连驱动（join game_input::ctrlgroup 单源零复制） =====

use super::camera::{GameCamera, PanOutcome};
use crate::game_input::ctrlgroup::{camera_follow_on_hit, CameraFollowGateReadings};

/// 相机跟随施加记录（直连面审计载荷）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraFollowApply {
    /// 跟随已触发（＝[`camera_follow_on_hit`] 返回＝pan 已施加）。
    pub fired: bool,
    /// pan 施加读数（`None`＝hit 败/门链败/位置缺席未施加）。
    pub pan: Option<PanOutcome>,
}

/// 双击命中相机跟随 pan 直连（FUN_6f34dae0 门链消费→PanCameraTo 产品面
/// 直连·R583 沿留③兑现）：门链与主单位门判定＝[`camera_follow_on_hit`]
/// 单源零复制（R583 已落·回调形契约保留）；pan 闭包在此绑定
/// [`GameCamera::pan_instant`]（`FUN_6f344420`＝PanCameraTo 产品面
/// `cam_mgr::FN_PAN_INSTANT` 同址；z=0 无 z 支＝单位位置 2D 显式输入）。
/// 返 [`CameraFollowApply`]（`fired`=true＝跟随已触发）。
pub fn follow_pan_on_hit(
    hit: bool,
    gate: &CameraFollowGateReadings,
    unit_pos: Option<(f32, f32)>,
    cam: &mut GameCamera,
) -> CameraFollowApply {
    let mut pan = None;
    let fired = camera_follow_on_hit(hit, gate, unit_pos, &mut |x, y| {
        pan = Some(cam.pan_instant(x, y, 0.0, false));
        true
    });
    CameraFollowApply { fired, pan }
}

#[cfg(test)]
mod tests {
    use super::follow_va;
    use super::*;

    /// 五门全真读数（e0340:564 五门产品化缺省命中形）。
    fn full_gate() -> CameraFollowGateReadings {
        CameraFollowGateReadings {
            camera_present: true,
            handle_resolved: true,
            is_live_agile: true,
            obj_active: true,
            vt100_nonzero: true,
        }
    }

    fn cam100() -> GameCamera {
        GameCamera::new([100.0, 200.0, 0.0], 0, 0, None)
    }

    #[test]
    fn motion_branch_exact_vector() {
        let mut cam = cam100();
        let apply = follow_pan_on_hit(true, &full_gate(), Some((3100.0, 200.0)), &mut cam);
        assert!(apply.fired, "门链全过＋命中＝触发");
        assert_eq!(
            apply.pan,
            Some(PanOutcome::Motion {
                duration_ms_per_s: 1.0,
                with_z: false,
            }),
            "dist=3000→duration=1.0（FUN_6f344420 速度基 3000 u/s）"
        );
        let m = cam.pan_motion().expect("Motion 支挂 +0x464 形");
        assert_eq!(m.velocity, [3000.0, 0.0], "velocity=dx/duration");
        assert_eq!(m.target, [3100.0, 200.0]);
        assert_eq!(m.elapsed, 0.0);
        assert_eq!(m.duration, 1.0);
    }

    #[test]
    fn settled_branch_zero_dist() {
        let mut cam = cam100();
        let apply = follow_pan_on_hit(true, &full_gate(), Some((100.0, 200.0)), &mut cam);
        assert!(apply.fired);
        assert_eq!(
            apply.pan,
            Some(PanOutcome::Settled),
            "dist=0<0.001 即时落位"
        );
        assert_eq!(cam.position, [100.0, 200.0, 0.0], "vec z=0（raw 落位形）");
        assert!(cam.pan_motion().is_none());
    }

    #[test]
    fn gate_flips_block_pan() {
        let base = full_gate();
        let flips: [(&str, CameraFollowGateReadings); 5] = [
            (
                "camera_present",
                CameraFollowGateReadings {
                    camera_present: false,
                    ..base
                },
            ),
            (
                "handle_resolved",
                CameraFollowGateReadings {
                    handle_resolved: false,
                    ..base
                },
            ),
            (
                "is_live_agile",
                CameraFollowGateReadings {
                    is_live_agile: false,
                    ..base
                },
            ),
            (
                "obj_active",
                CameraFollowGateReadings {
                    obj_active: false,
                    ..base
                },
            ),
            (
                "vt100_nonzero",
                CameraFollowGateReadings {
                    vt100_nonzero: false,
                    ..base
                },
            ),
        ];
        for (name, gate) in flips {
            let mut cam = cam100();
            let apply = follow_pan_on_hit(true, &gate, Some((3100.0, 200.0)), &mut cam);
            assert!(!apply.fired, "第 {name} 门翻转＝败");
            assert!(apply.pan.is_none(), "第 {name} 门翻转＝零施加");
            assert_eq!(cam.position, [100.0, 200.0, 0.0], "第 {name} 门＝零写入");
            assert!(cam.pan_motion().is_none(), "第 {name} 门＝零挂运动");
        }
    }

    #[test]
    fn miss_and_absent_position_block() {
        let mut cam = cam100();
        let apply = follow_pan_on_hit(false, &full_gate(), Some((3100.0, 200.0)), &mut cam);
        assert!(!apply.fired, "hit=false＝不触发");
        assert!(apply.pan.is_none());
        assert_eq!(cam.position, [100.0, 200.0, 0.0]);

        let mut cam2 = cam100();
        let apply2 = follow_pan_on_hit(true, &full_gate(), None, &mut cam2);
        assert!(!apply2.fired, "unit_pos=None＝主单位门败形如实 false");
        assert!(apply2.pan.is_none());
        assert_eq!(cam2.position, [100.0, 200.0, 0.0]);
    }

    #[test]
    fn single_source_identity_join() {
        let gate = full_gate();
        let mut via_driver = cam100();
        let apply = follow_pan_on_hit(true, &gate, Some((3100.0, 200.0)), &mut via_driver);
        let mut manual = cam100();
        let mut manual_pan = None;
        let manual_fired = camera_follow_on_hit(true, &gate, Some((3100.0, 200.0)), &mut |x, y| {
            manual_pan = Some(manual.pan_instant(x, y, 0.0, false));
            true
        });
        assert_eq!(apply.fired, manual_fired);
        assert_eq!(apply.pan, manual_pan);
        assert_eq!(
            via_driver, manual,
            "driver 与手工组合＝同源行为恒等（零复制）"
        );
    }

    #[test]
    fn va_band_pins_and_joins() {
        assert_eq!(follow_va::FN_FOLLOW_BODY, 0x6f34_dae0, "e0340:564 跟随体");
        assert_eq!(
            follow_va::FN_PAN_CORE,
            0x6f34_daa0,
            "e0340:564 PanCameraTo 核心"
        );
        assert_eq!(follow_va::FN_TARGET_GETTER, 0x6f34_3250, "target 门 getter");
        assert_eq!(follow_va::FN_HANDLE_RESOLVE, 0x6f03_7350, "句柄解析体");
        assert_eq!(follow_va::FN_POS_READ, 0x6f66_6d50, "E-0254 事实D 位置读");
        assert_eq!(
            follow_va::FN_CAM_GETTER,
            crate::camstate::cam_mgr::FN_MGR_GETTER,
            "相机 getter 跨带 join"
        );
        assert_eq!(
            follow_va::FN_CAM_COMMIT,
            crate::camstate::cam_mgr::FN_POSITION,
            "相机提交跨带 join"
        );
        assert_eq!(
            follow_va::FN_PAN_INSTANT,
            crate::camstate::cam_mgr::FN_PAN_INSTANT,
            "PanCameraTo 产品面跨带 join"
        );
    }
}
