//! 相机跟随 pan 直连整合（双击组唤回命中→FUN_6f34dae0 门链→PanCameraTo
//! 产品面直连）：R583 沿留③「camstate 域消费面·drag_scroll 式」消费落码
//! （BATTLE-CAMFOLLOW-W 2026-12-20；纯消费零 REA job）＋R589 续深两面
//! （BATTLE-FOLLOWHIT-W2＝S3 命中支 host 挂接＋FUN_6f666d50 位置读产品
//! 供给；纯消费零 REA job）。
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
//! R589（BATTLE-FOLLOWHIT-W2）续深两面＝R585 消费注记三十二 UNPROVEN②③
//! 兑现：③[`follow_unit_position`]＝FUN_6f34dae0 内部位置读产品供给
//! （实体域位置查询·显式输入沿 R583 契约——门链单源过才读·读段直译
//! [`ManagerTargetCache::refresh`]）；②[`recall_hit_follow`]＝S3 命中支
//! 产品 host（dbl_hit→主单位门两级→③供给→pan 直连·事件管线侧挂接，
//! `RecallFlowOutcome.dbl_hit` 生产侧首个消费方）。
//!
//! # 证据锚
//!
//! - `docs/evidence/e0340.md:564`＝FUN_6f34dae0（146B/9blk）对象位置→
//!   相机跟随体：target 门 FUN_6f343250([CGameUI+0x254]) 零→param_1
//!   {+0xc,+0x10} FUN_6f037350 句柄体→[h+0xc]=='lga+'（E-0319 join）∧
//!   [h+0x20]==0→vt+0x100(0,4)→FUN_6f666d50(·,&out,0) 位置读（E-0254
//!   事实D join）→getter（FUN_6f34da20）→FUN_6f346440；同段
//!   FUN_6f34daa0（64B/3blk）＝PanCameraTo 核心（同尾提交）；
//! - `evidence/parsers/_dump/e0260/0x6f376360.c` L185-205＝S3 命中支
//!   机读序（dbl 命中门→FUN_6f272380()≠0→FUN_6f037810()≠0→
//!   FUN_6f34dae0(ECX=主单位)→[this+0xc]=0xffffffff 复位无条件）；
//!   `evidence/summaries/e0213-camera.txt` raw f L1207-1229＝
//!   FUN_6f34dae0 伪码全形（vt+0x100(0,4) 在 param_1·666d50 force=0）；
//! - `docs/evidence/e0328.md` R583 消费注记＝门链/消费面单源承载契约＋
//!   沿留③「相机跟随 pan 实际直连（camstate 消费面·drag_scroll 式）＝
//!   整合窗」（R585 兑现）＋沿留⑤（运行期整合沿留）；
//! - `docs/evidence/e0340.md` R585 消费注记三十二（UNPROVEN②③＝R589
//!   兑现面）＋R586 增补（UNPROVEN①两瞬移面体级闭合·产品承载按 R583
//!   契约不替换）；
//! - `cam_mgr::FN_PAN_INSTANT`（0x6f34_4420）＋E-0213 P2 摄像机刀
//!   [`GameCamera::pan_instant`] 转录面（常速 3000 u/s·dist<0.001 即时
//!   落位 vec z=0）；
//! - E-0254 事实D＝FUN_6f666d50 位置读体级（[`super::camera::
//!   ManagerTargetCache`] 直译已落·2026-11-18 消费注记三）——单位位置
//!   显式输入不重证。
//!
//! # 机械转录
//!
//! 门链与主单位门零复制（join [`crate::game_input::ctrlgroup`] 单源，
//! R583 已落）；直连面只做回调绑定，不重转录门序、不重转录 pan 原语。
//!
//! # UNPROVEN 边界（沿留不猜补）
//!
//! 1. ~~两瞬移面差异~~＝R586（cb4336931）体级闭合（pan=产品定速 3000
//!    tween / pos=引擎立即落位＋脏旗通知）；产品承载按 R583 契约
//!    pan_instant 不替换（裁定由证据支撑）。
//! 2. 运行期接线真身＝R583 沿留⑤「FUN_6f30df40 读数实际接线＝运行期
//!    整合」域归运行期/后续窗（本模块 [`recall_hit_follow`]＝模型层
//!    host，R585 UNPROVEN② 模型半边兑现·运行期半边沿留）。
//! 3. ~~位置读产品供给~~＝R589 [`follow_unit_position`] 兑现（读段
//!    force=0＋z 支沿留＝提交面两 float）。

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
    /// `FUN_6f272380`＝主单位 getter（6B 槽取·S3 命中支第一级门；
    /// dump `evidence/parsers/_dump/e0260/0x6f376360.c` L188 机读·
    /// `game_input::ctrlgroup::RECALL_KEY_CALLERS` join＝全镜像 45 callers）。
    pub const FN_MAIN_UNIT_GETTER: u32 = 0x6f27_2380;
    /// `FUN_6f037810`＝'+agl' 有效门（S3 命中支第二级门·dump L191 机读；
    /// 值同 [`crate::game_hud::coccup::IS_LIVE_AGILE_VA`] join）。
    pub const FN_MAIN_UNIT_VALID: u32 = 0x6f03_7810;
}

// ===== 直连驱动（join game_input::ctrlgroup 单源零复制） =====

use super::camera::{GameCamera, ManagerDomainRead, ManagerTargetCache, PanOutcome};
use crate::game_input::ctrlgroup::{
    camera_follow_gate, camera_follow_on_hit, CameraFollowGateReadings,
};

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

// ===== 位置读产品供给（R585 沿留③·R586 沿留⑤「666d50 位置读供给＝写码面」） =====

/// FUN_6f34dae0 内部位置读产品供给（实体域位置查询·显式输入沿 R583 契约
/// ——R585 沿留③/R586 沿留⑤兑现）。
///
/// 原体序（e0340:564＋e0213-camera raw f L1215-1226 机读）：五门全过才进
/// 读段；`FUN_6f666d50(&out, 0)`（force=0）读出 (x,y,z) 12B；提交面
/// [`FN_CAM_COMMIT`] 只收 (x,y) 两 float（z 支沿留＝[`GameCamera::
/// pan_instant`] 无 z 支）。产品化＝门链判定 join [`camera_follow_gate`]
/// 单源（原体门败早退＝读不发生）＋读段直译 [`ManagerTargetCache::
/// refresh`]（E-0254 事实D 消费已落·`d` 显式注入＝域读面抽象，产品侧
/// 无隐藏全局）。门败返 `None`；门过返 `Some((x, y))`。
pub fn follow_unit_position<D: ManagerDomainRead>(
    gate: &CameraFollowGateReadings,
    mgr: &mut ManagerTargetCache,
    domain: &mut D,
) -> Option<(f32, f32)> {
    if !camera_follow_gate(gate) {
        // 原体门败早退（raw f L1216-1222 复合条件任一败＝零读零提交）。
        return None;
    }
    let [x, y, _z] = mgr.refresh(domain, false);
    Some((x, y))
}

// ===== 双击命中→相机跟随产品 host（R585 沿留②·事件管线侧挂接） =====

/// S3 命中支主单位门读数（dump `evidence/parsers/_dump/e0260/
/// 0x6f376360.c` L188-192 机读两级：`FUN_6f272380()≠0` ∧
/// `FUN_6f037810()≠0`——读数显式承载，产品不建模 CSelectMode 对象账）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecallHitMainUnitReadings {
    /// 主单位 getter 非空（`iVar4 = FUN_6f272380(); if (iVar4 != 0)`）。
    pub main_unit_present: bool,
    /// '+agl' 有效门（`iVar8 = FUN_6f037810(); if (iVar8 != 0)`）。
    pub main_unit_valid: bool,
}

/// 双击命中→相机跟随产品 host（dbl_hit→[`follow_pan_on_hit`] 事件管线
/// 侧挂接——R585 沿留②「运行期接线（产品 host 侧 dbl_hit→驱动调用）」
/// 模型层兑现；FUN_6f30df40 读数实际接线＝运行期整合沿留）。
///
/// 序保真（dump L185-205 机读）：`dbl_hit`（[`crate::game_input::
/// ctrlgroup::RecallFlowOutcome::dbl_hit`]·R583 `note` 承载命中判定与
/// 复位）→主单位门两级→位置读供给 [`follow_unit_position`]（原体读段
/// 在门后·读先于 pan）→[`follow_pan_on_hit`]（五门单源复判→pan 直连）。
/// 主单位门败/门链败＝零读零 pan `fired=false`；复位时序＝R583 note 已
/// 在 `recall_flow` 内承载（机读序复位在跟随后的差异沿 R583 消费注记
/// 登记·行为等价：复位只写双击账两字段、跟随不读该账）。
pub fn recall_hit_follow<D: ManagerDomainRead>(
    dbl_hit: bool,
    main: &RecallHitMainUnitReadings,
    gate: &CameraFollowGateReadings,
    mgr: &mut ManagerTargetCache,
    domain: &mut D,
    cam: &mut GameCamera,
) -> CameraFollowApply {
    if !dbl_hit || !main.main_unit_present || !main.main_unit_valid {
        return CameraFollowApply {
            fired: false,
            pan: None,
        };
    }
    let unit_pos = follow_unit_position(gate, mgr, domain);
    follow_pan_on_hit(true, gate, unit_pos, cam)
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

    // ===== R589：位置读供给＋S3 命中支 host =====

    /// 域读面注入（[`ManagerDomainRead`]·camstate_e0213 MockDomain 同型）。
    struct MockDomain {
        base: [f32; 2],
        requery_xy: [f32; 2],
        requery_z: f32,
        calls: u32,
    }

    impl Default for MockDomain {
        fn default() -> Self {
            MockDomain {
                base: [0.0; 2],
                requery_xy: [0.0; 2],
                requery_z: 0.0,
                calls: 0,
            }
        }
    }

    impl ManagerDomainRead for MockDomain {
        fn base_point(&mut self, out: &mut [f32; 2]) {
            *out = self.base;
            self.calls += 1;
        }
        fn width(&mut self, _out: &mut f32) {
            self.calls += 1;
        }
        fn requery_target(&mut self, xy: &mut [f32; 2], _flag: &mut u32) -> f32 {
            *xy = self.requery_xy;
            self.calls += 1;
            self.requery_z
        }
        fn playable(&mut self, _x: f32, _y: f32) -> bool {
            self.calls += 1;
            true
        }
        fn state_block(&mut self, _block: &mut [u32; 9], _x: f32) {
            self.calls += 1;
        }
    }

    /// 位置读供给：门败＝零读 None（原体早退序）；门过＝读段直译返 (x,y)。
    #[test]
    fn position_supply_gated_and_read() {
        let full = full_gate();
        // 门败（逐门翻转）＝None＋域零调用。
        for k in 0..5 {
            let mut g = full;
            match k {
                0 => g.camera_present = false,
                1 => g.handle_resolved = false,
                2 => g.is_live_agile = false,
                3 => g.obj_active = false,
                _ => g.vt100_nonzero = false,
            }
            let mut mgr = ManagerTargetCache::new();
            let mut d = MockDomain::default();
            let pos = follow_unit_position(&g, &mut mgr, &mut d);
            assert!(pos.is_none(), "第 {k} 门翻转＝读不发生（原体早退）");
            assert_eq!(d.calls, 0, "第 {k} 门翻转＝域零调用");
        }
        // 门过＋疑变支：重查值供 (x,y)（z 支沿留＝提交面两 float）。
        let mut mgr = ManagerTargetCache::new();
        let mut d = MockDomain {
            base: [100.0, 200.0],
            requery_xy: [3100.0, 200.0],
            requery_z: 7.5,
            ..Default::default()
        };
        let pos = follow_unit_position(&full, &mut mgr, &mut d);
        assert_eq!(
            pos,
            Some((3100.0, 200.0)),
            "首刷疑变支＝重查值 (x,y)（FUN_6f666d50(&out,0) force=0）"
        );
        assert!(d.calls >= 3, "读段触发域调用面（base/width/requery≥）");
    }

    /// S3 命中支 host：主单位门两级翻转＝零读零 pan（序保真）；全过＝读
    /// 先于 pan（Motion 向量）。
    #[test]
    fn recall_hit_follow_order_and_vector() {
        let full = full_gate();
        let main = RecallHitMainUnitReadings {
            main_unit_present: true,
            main_unit_valid: true,
        };
        // 主单位门败（两读数逐门）＝域零调用＋零 pan。
        for (name, m) in [
            (
                "present",
                RecallHitMainUnitReadings {
                    main_unit_present: false,
                    main_unit_valid: true,
                },
            ),
            (
                "valid",
                RecallHitMainUnitReadings {
                    main_unit_present: true,
                    main_unit_valid: false,
                },
            ),
        ] {
            let mut mgr = ManagerTargetCache::new();
            let mut d = MockDomain {
                base: [3000.0, 200.0],
                requery_xy: [3100.0, 200.0],
                ..Default::default()
            };
            let mut cam = cam100();
            let apply = recall_hit_follow(true, &m, &full, &mut mgr, &mut d, &mut cam);
            assert!(!apply.fired, "主单位门 {name} 败＝不触发");
            assert!(apply.pan.is_none(), "主单位门 {name} 败＝零施加");
            assert_eq!(
                d.calls, 0,
                "主单位门 {name} 败＝读不发生（dump L188-192 序）"
            );
            assert_eq!(cam.position, [100.0, 200.0, 0.0], "零写入");
        }
        // dbl_hit=false＝零读零 pan。
        let mut mgr = ManagerTargetCache::new();
        let mut d = MockDomain::default();
        let mut cam = cam100();
        let apply = recall_hit_follow(false, &main, &full, &mut mgr, &mut d, &mut cam);
        assert!(
            !apply.fired && apply.pan.is_none() && d.calls == 0,
            "未命中＝零读零 pan"
        );
        // 全过＝读先于 pan：疑变重查 (3100,200)→pan Motion dist=3000→1.0s。
        let mut mgr = ManagerTargetCache::new();
        let mut d = MockDomain {
            base: [100.0, 200.0],
            requery_xy: [3100.0, 200.0],
            ..Default::default()
        };
        let mut cam = cam100();
        let apply = recall_hit_follow(true, &main, &full, &mut mgr, &mut d, &mut cam);
        assert!(apply.fired, "全门过＝触发");
        assert_eq!(
            apply.pan,
            Some(PanOutcome::Motion {
                duration_ms_per_s: 1.0,
                with_z: false,
            }),
            "dist=3000→duration=1.0（FUN_6f344420 速度基 3000 u/s）"
        );
        assert!(d.calls >= 3, "读段先于 pan 发生");
    }

    /// VA 带新钉两值＋跨域 join（IS_LIVE_AGILE_VA／RECALL_KEY_CALLERS）。
    #[test]
    fn va_band_main_unit_pins_and_joins() {
        assert_eq!(
            follow_va::FN_MAIN_UNIT_GETTER,
            0x6f27_2380,
            "主单位 getter FUN_6f272380（dump L188）"
        );
        assert_eq!(
            follow_va::FN_MAIN_UNIT_VALID,
            0x6f03_7810,
            "有效门 FUN_6f037810（dump L191）"
        );
        assert_eq!(
            follow_va::FN_MAIN_UNIT_VALID,
            crate::game_hud::coccup::IS_LIVE_AGILE_VA,
            "'+agl' 有效门＝coccup 带同址 join"
        );
        assert!(
            crate::game_input::ctrlgroup::RECALL_KEY_CALLERS
                .iter()
                .any(|(name, callers)| *name == "0x6f272380" && *callers == 45),
            "主单位 getter＝ctrlgroup RECALL_KEY_CALLERS join（45 callers）"
        );
    }
}
