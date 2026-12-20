//! E-0340:564＋E-0328（S3 命中支机读 dump）消费验收套件：双击组唤回命中→
//! 相机跟随产品 host（`recall_hit_follow`）＋FUN_6f666d50 位置读产品供给
//! （`follow_unit_position`）（BATTLE-FOLLOWHIT-W2 2026-12-20，battle 台账
//! R589；消费窗零 REA job）。
//!
//! 权威面：`docs/evidence/e0340.md:564`（FUN_6f34dae0 146B/9blk 门链五门
//! ＋FUN_6f666d50(&out,0)→getter→FUN_6f346440 两 float）；机读 dump
//! `evidence/parsers/_dump/e0260/0x6f376360.c` L185-205（S3 命中支精确序
//! ＝dbl 命中门→FUN_6f272380()≠0→FUN_6f037810()≠0→FUN_6f34dae0(ECX=主
//! 单位)→复位无条件）；`evidence/summaries/e0213-camera.txt` raw f
//! L1207-1229（FUN_6f34dae0 伪码全形·vt+0x100(0,4) 在 param_1·666d50
//! force=0）；`docs/evidence/e0254.md` 事实D（ManagerTargetCache 直译
//! 已落·2026-11-18 消费注记三）；`docs/evidence/e0328.md` R583 消费注记
//! ＋`docs/evidence/e0340.md` R585 消费注记三十二（UNPROVEN②③＝本刀
//! 兑现面）＋R586 增补（UNPROVEN①体级闭合承原样）。
//!
//! 验收向量＝dump/raw 钉行机械 containment＋门翻转矩阵（主单位门败＝域
//! 零调用零 pan·序保真）＋手算二元精确数值（dist=3000→duration=1.0·
//! velocity=[3000,0]；Settled 即时落位——f32 零舍入，任务记录
//! `.zcode/plans/battle-followhit-w2-20261220.md` §五钉定）；模型来源＝
//! `game_input/ctrlgroup.rs`（R583 单源）＋`camstate/cam_follow.rs`（本
//! 刀 host/供给）＋`camstate/camera.rs`（ManagerTargetCache/pan_instant
//! 转录）；钉值机械引用／消费窗零 REA job；零 War3.exe 启动/attach、零
//! 视觉判读、零取证探针。`--nocapture` 输出 `FOLLOWHIT` 行。

#![allow(dead_code)]

mod common;

use std::path::{Path, PathBuf};

use common::sha256;
use war3::camstate::{
    follow_unit_position, follow_va, recall_hit_follow, CameraFollowApply, GameCamera,
    ManagerDomainRead, ManagerTargetCache, PanMotion, PanOutcome, RecallHitMainUnitReadings,
};
use war3::game_input::ctrlgroup::{camera_follow_gate, CameraFollowGateReadings};
use war3::pe::PeImage;

const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo_root 解析")
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn load_game_dll() -> Option<PeImage<'static>> {
    let path = repo_root().join("testdata/WarcraftIIIFrozenThrone/Game.dll");
    if !path.exists() {
        eprintln!("SKIP_ENV: corpus missing: {}", path.display());
        return None;
    }
    let data = std::fs::read(&path).expect("Game.dll 读取失败");
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll sha256 身份门"
    );
    let leaked: &'static [u8] = Box::leak(data.into_boxed_slice());
    Some(PeImage::parse(leaked).expect("Game.dll PE 解析"))
}

fn full_gate() -> CameraFollowGateReadings {
    CameraFollowGateReadings {
        camera_present: true,
        handle_resolved: true,
        is_live_agile: true,
        obj_active: true,
        vt100_nonzero: true,
    }
}

fn full_main() -> RecallHitMainUnitReadings {
    RecallHitMainUnitReadings {
        main_unit_present: true,
        main_unit_valid: true,
    }
}

fn cam100() -> GameCamera {
    GameCamera::new([100.0, 200.0, 0.0], 0, 0, None)
}

/// 域读面注入（camstate_e0213 MockDomain 同型·计数调用面）。
#[derive(Default)]
struct MockDomain {
    base: [f32; 2],
    requery_xy: [f32; 2],
    requery_z: f32,
    calls: Vec<&'static str>,
}

impl ManagerDomainRead for MockDomain {
    fn base_point(&mut self, out: &mut [f32; 2]) {
        *out = self.base;
        self.calls.push("base");
    }
    fn width(&mut self, _out: &mut f32) {
        self.calls.push("width");
    }
    fn requery_target(&mut self, xy: &mut [f32; 2], _flag: &mut u32) -> f32 {
        *xy = self.requery_xy;
        self.calls.push("requery");
        self.requery_z
    }
    fn playable(&mut self, _x: f32, _y: f32) -> bool {
        self.calls.push("playable");
        true
    }
    fn state_block(&mut self, _block: &mut [u32; 9], _x: f32) {
        self.calls.push("state");
    }
}

// ===== §1 机读 dump oracle：S3 命中支精确序（0x6f376360.c L185-205） =====

/// dump 钉行机械 containment＋出现序：主单位门→有效门→跟随体→复位。
#[test]
fn s3_hit_branch_dump_oracle() {
    let path = repo_root().join("evidence/parsers/_dump/e0260/0x6f376360.c");
    if !path.exists() {
        eprintln!("SKIP_ENV: dump missing: {}", path.display());
        return;
    }
    let text = std::fs::read_to_string(&path).expect("dump 读取失败");
    // 钉行（机读 L185-205 逐条 containment·期望取自 dump 原文非实现输出）。
    for (tag, needle) in [
        ("dbl 命中门第一项", "iVar4 == *(int *)(in_ECX + 0xc)"),
        (
            "dbl 命中门第二项",
            "(float)local_28 < *(float *)(in_ECX + 0x10) + 0.5",
        ),
        ("主单位门", "iVar4 = FUN_6f272380();"),
        ("主单位门非空支", "if (iVar4 != 0) {"),
        ("有效门", "iVar8 = FUN_6f037810();"),
        ("有效门非空支", "if (iVar8 != 0) {"),
        ("跟随体调用", "FUN_6f34dae0();"),
        ("复位无条件", "*(undefined4 *)(in_ECX + 0xc) = 0xffffffff;"),
    ] {
        assert!(
            text.contains(needle),
            "FOLLOWHIT dump 钉行 [{tag}] containment 失败：{needle}"
        );
    }
    // 出现序（首次出现下标严格递增＝机读序·复位在跟随体后）。
    let idx = |n: &str| {
        text.find(n)
            .unwrap_or_else(|| panic!("FOLLOWHIT 序锚 {n} 缺席"))
    };
    let i1 = idx("iVar4 = FUN_6f272380();");
    let i2 = idx("iVar8 = FUN_6f037810();");
    let i3 = idx("FUN_6f34dae0();");
    let i4 = idx("*(undefined4 *)(in_ECX + 0xc) = 0xffffffff;");
    assert!(
        i1 < i2 && i2 < i3 && i3 < i4,
        "FOLLOWHIT dump 序＝主单位门({i1})<有效门({i2})<跟随体({i3})<复位({i4})"
    );
}

// ===== §2 FUN_6f34dae0 伪码 oracle（e0213-camera raw f L1207-1229） =====

/// 伪码钉行 containment：五门复合条件＋666d50 force=0＋提交两 float。
#[test]
fn follow_body_pseudocode_oracle() {
    let path = repo_root().join("evidence/summaries/e0213-camera.txt");
    if !path.exists() {
        eprintln!("SKIP_ENV: summary missing: {}", path.display());
        return;
    }
    let text = std::fs::read_to_string(&path).expect("summary 读取失败");
    for (tag, needle) in [
        ("target 门", "iVar1 = FUN_6f343250();"),
        ("句柄体", "iVar1 = FUN_6f037350(), iVar1 != 0"),
        ("'lga+' tag", "*(int *)(iVar1 + 0xc) == 0x2b61676c"),
        ("活性门", "*(int *)(iVar2 + 0x20) == 0"),
        ("vt+0x100(0,4)", "(*param_1 + 0x100))(0,4)"),
        ("位置读 force=0", "FUN_6f666d50(&local_10,0);"),
        ("getter", "FUN_6f34da20(local_10,local_c);"),
        ("提交", "FUN_6f346440(local_10,local_c);"),
    ] {
        assert!(
            text.contains(needle),
            "FOLLOWHIT raw f 钉行 [{tag}] containment 失败：{needle}"
        );
    }
}

// ===== §3 VA 带新钉＋跨域 join＋PE 节表映射 =====

#[test]
fn va_pins_joins_and_pe_mapping() {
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
        war3::game_hud::coccup::IS_LIVE_AGILE_VA,
        "'+agl' 有效门＝coccup 带同址 join"
    );
    assert!(
        war3::game_input::ctrlgroup::RECALL_KEY_CALLERS
            .iter()
            .any(|(name, callers)| *name == "0x6f272380" && *callers == 45),
        "主单位 getter＝RECALL_KEY_CALLERS join（全镜像 45 callers）"
    );
    let Some(pe) = load_game_dll() else {
        return;
    };
    for (name, va) in [
        ("FN_MAIN_UNIT_GETTER", follow_va::FN_MAIN_UNIT_GETTER),
        ("FN_MAIN_UNIT_VALID", follow_va::FN_MAIN_UNIT_VALID),
    ] {
        assert!(
            pe.va_to_rva(va).is_some(),
            "FOLLOWHIT 钉 {name}={va:#x} 在 Game.dll 节表映射在档"
        );
    }
}

// ===== §4 行为向量：位置读供给（门链过才读·z 支沿留两 float） =====

#[test]
fn position_supply_gate_matrix() {
    let full = full_gate();
    // 五门逐门翻转＝None＋域零调用（原体门败早退＝读不发生）。
    for (name, g) in [
        (
            "camera_present",
            CameraFollowGateReadings {
                camera_present: false,
                ..full
            },
        ),
        (
            "handle_resolved",
            CameraFollowGateReadings {
                handle_resolved: false,
                ..full
            },
        ),
        (
            "is_live_agile",
            CameraFollowGateReadings {
                is_live_agile: false,
                ..full
            },
        ),
        (
            "obj_active",
            CameraFollowGateReadings {
                obj_active: false,
                ..full
            },
        ),
        (
            "vt100_nonzero",
            CameraFollowGateReadings {
                vt100_nonzero: false,
                ..full
            },
        ),
    ] {
        let mut mgr = ManagerTargetCache::new();
        let mut d = MockDomain::default();
        let pos = follow_unit_position(&g, &mut mgr, &mut d);
        assert!(pos.is_none(), "FOLLOWHIT 门 {name} 翻转＝读不发生");
        assert!(d.calls.is_empty(), "FOLLOWHIT 门 {name} 翻转＝域零调用");
    }
    // 门过＋疑变支＝重查值 (x,y)（z=重查返值沿留不供）。
    let mut mgr = ManagerTargetCache::new();
    let mut d = MockDomain {
        base: [100.0, 200.0],
        requery_xy: [3100.0, 200.0],
        requery_z: 42.5,
        ..Default::default()
    };
    let pos = follow_unit_position(&full, &mut mgr, &mut d);
    assert_eq!(
        pos,
        Some((3100.0, 200.0)),
        "FOLLOWHIT 首刷疑变支＝重查值 (x,y)（FUN_6f666d50(&out,0) force=0）"
    );
    assert_eq!(
        d.calls,
        ["base", "width", "requery", "playable", "state"],
        "FOLLOWHIT 疑变支调用面＝事实D 刷新序"
    );
}

// ===== §5 行为向量：host 主单位门序保真（门败＝零读零 pan） =====

#[test]
fn host_main_gate_order_fidelity() {
    let full = full_gate();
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
        let mut d = MockDomain::default();
        let mut cam = cam100();
        let apply = recall_hit_follow(true, &m, &full, &mut mgr, &mut d, &mut cam);
        assert_eq!(
            apply,
            CameraFollowApply {
                fired: false,
                pan: None
            },
            "FOLLOWHIT 主单位门 {name} 败＝零触发零施加"
        );
        assert!(
            d.calls.is_empty(),
            "FOLLOWHIT 主单位门 {name} 败＝域零调用（dump L188-192 序保真·读只在门后）"
        );
    }
    // dbl_hit=false＝零读零 pan。
    let mut mgr = ManagerTargetCache::new();
    let mut d = MockDomain::default();
    let mut cam = cam100();
    let apply = recall_hit_follow(false, &full_main(), &full, &mut mgr, &mut d, &mut cam);
    assert!(!apply.fired, "FOLLOWHIT dbl_hit=false＝不触发");
    assert!(d.calls.is_empty(), "FOLLOWHIT dbl_hit=false＝零读");
}

// ===== §6 行为向量：全链 Motion/Settled 精确数值（读先于 pan） =====

#[test]
fn host_full_chain_motion_exact_vector() {
    let mut mgr = ManagerTargetCache::new();
    let mut d = MockDomain {
        base: [100.0, 200.0],
        requery_xy: [3100.0, 200.0],
        ..Default::default()
    };
    let mut cam = cam100();
    let apply = recall_hit_follow(true, &full_main(), &full_gate(), &mut mgr, &mut d, &mut cam);
    println!(
        "FOLLOWHIT motion fired={} pan={:?} motion={:?} calls={:?}",
        apply.fired,
        apply.pan,
        cam.pan_motion(),
        d.calls
    );
    assert!(apply.fired, "全门过＝触发（dump S3 命中支全过形）");
    assert_eq!(
        apply.pan,
        Some(PanOutcome::Motion {
            duration_ms_per_s: 1.0,
            with_z: false,
        }),
        "dist=3100-100=3000.0→duration=1.0（FUN_6f344420 速度基 3000 u/s）"
    );
    let m: PanMotion = cam.pan_motion().expect("Motion 支挂 +0x464 形");
    assert_eq!(
        m.velocity,
        [3000.0, 0.0],
        "velocity=dx·(1/duration)=[3000,0]"
    );
    assert_eq!(m.target, [3100.0, 200.0]);
    assert_eq!(m.elapsed, 0.0);
    assert_eq!(m.duration, 1.0);
    // 读先于 pan＝域调用面在触发前已发生（非空）。
    assert!(
        !d.calls.is_empty(),
        "FOLLOWHIT 读段先于 pan（FUN_6f34dae0 体内序）"
    );
}

#[test]
fn host_full_chain_settled_and_gate_flips() {
    // Settled：基点与重查同点→dist=0<0.001 即时落位 vec z=0。
    let mut mgr = ManagerTargetCache::new();
    let mut d = MockDomain {
        base: [100.0, 200.0],
        requery_xy: [100.0, 200.0],
        requery_z: 0.0,
        ..Default::default()
    };
    let mut cam = cam100();
    let apply = recall_hit_follow(true, &full_main(), &full_gate(), &mut mgr, &mut d, &mut cam);
    assert!(apply.fired);
    assert_eq!(
        apply.pan,
        Some(PanOutcome::Settled),
        "dist=0<0.001 即时落位"
    );
    assert_eq!(cam.position, [100.0, 200.0, 0.0], "vec z=0（raw 落位形）");
    assert!(cam.pan_motion().is_none());
    // 五门翻转经 host＝零触发（与 supplier 门矩阵同源·单源复判）。
    for k in 0..5 {
        let mut g = full_gate();
        match k {
            0 => g.camera_present = false,
            1 => g.handle_resolved = false,
            2 => g.is_live_agile = false,
            3 => g.obj_active = false,
            _ => g.vt100_nonzero = false,
        }
        let mut mgr = ManagerTargetCache::new();
        let mut d = MockDomain {
            base: [100.0, 200.0],
            requery_xy: [3100.0, 200.0],
            ..Default::default()
        };
        let mut cam = cam100();
        let apply = recall_hit_follow(true, &full_main(), &g, &mut mgr, &mut d, &mut cam);
        assert!(!apply.fired, "FOLLOWHIT 第 {k} 门翻转经 host＝零触发");
        assert!(apply.pan.is_none(), "FOLLOWHIT 第 {k} 门翻转＝零施加");
    }
    assert!(
        camera_follow_gate(&full_gate()),
        "单源 camera_follow_gate 全过形（join 断言）"
    );
}
