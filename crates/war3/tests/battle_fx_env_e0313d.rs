//! E-0313 增补（FXENV-EV3）落码契约 **E11（勘后）** 验收套件
//! （2026-12-07 E11-W 光照读数接线纯消费写码窗；零 REA job、零 War3.exe 启动/attach）。
//!
//! 权威面：`docs/evidence/e0313.md`「增补（FXENV-EV2）」F 节＋「增补（FXENV-EV3）」
//! C 节（勘误定谳＝EV2 F 节与 G 表 E11 行两操作数互换：`out=([light+0x398]×T)÷
//! [light+0x39c]`）＋F 节契约表 E11 行；验收向量：
//! `evidence/summaries/e0313c-fxenv-ev3-emu.txt` L 节（A1–A3/B/C＝本窗 5 检；
//! Q5/S2/F/U/M 非本窗面）＋`evidence/summaries/e0313b-fxenv-ev2-static.txt` §1 与
//! `evidence/summaries/e0313c-fxenv-ev3-static.txt` §1/§4 作字节钉文档锚。
//! 模型＝探针 `evidence/parsers/probe_e0313c_fxenv_ev3_emu.py` L 节真字节直跑读数
//! （L.A 软乘/软除＝产品 `softfloat` 位级转录；L.B 合成槽表；L.C 直拷）；
//! 摘要钉值字面量逐条机械引用；消费窗零 REA job、零新 E-ID。

#![allow(dead_code)]

mod common;

use war3::world_runtime::fx_env::daynight::{
    DayNightState, LightColormapObject, LightSlotHost, LightSlotRecord, LIGHT_BLEND_DIV_OFF,
    LIGHT_BLEND_MUL_OFF, LIGHT_COLORMAP_OBJ_OFF, LIGHT_SLOT_HOST_OFF, LIGHT_SLOT_INDEX,
    LIGHT_SLOT_SNAPSHOT_OFF, LIGHT_SLOT_TABLE_OFF, LIGHT_SNAPSHOT_OFF, SLOT_GATE_REFRESH,
    SLOT_GATE_VT8,
};
use war3::world_runtime::fx_env::FxEnvState;
use war3::world_runtime::softfloat::{soft_div, soft_mul};

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_evidence(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

/// emu 摘要 L 节五条 PASS 行复读（向量字面量机械引用前置门）。
fn assert_summary_lines(emu: &str) {
    assert!(
        emu.contains("L.A1 a=+0x398=2 b=+0x39c=3 T=0.5 → 0x3eaaaaab"),
        "L.A1 摘要行在档"
    );
    assert!(
        emu.contains("L.A2 a=7 b=3 T=0.5 → 0x3f955555"),
        "L.A2 摘要行在档"
    );
    assert!(
        emu.contains("L.A3-t0 T=0 → 0x00000000"),
        "L.A3-t0 摘要行在档"
    );
    assert!(
        emu.contains("L.B 槽 edx=8 [srec+0x1c] 12B 快照透传（真字节三体直跑）"),
        "L.B 摘要行在档"
    );
    assert!(emu.contains("L.C [+0x18c] 12B 直拷"), "L.C 摘要行在档");
}

fn emu_summary() -> String {
    String::from_utf8_lossy(&read_evidence(
        "evidence/summaries/e0313c-fxenv-ev3-emu.txt",
    ))
    .into_owned()
}

/// 状态构造：比例槽 `a=[light+0x398]`、`b=[light+0x39c]`、`T=time_of_day`（格 2 入口）。
fn light_state(a: f32, b: f32, t: f32) -> DayNightState {
    let mut s = DayNightState::new();
    s.light.blend_mul_398 = a;
    s.light.blend_div_39c = b;
    s.time_of_day = t;
    s
}

/// ulp 位距（L 节「|Δ|≤4 ulp＝软除 LUT 谱 §S」口径）。
fn ulp_diff(a: f32, b: f32) -> u32 {
    a.to_bits().abs_diff(b.to_bits())
}

// ═══════════════ E11 A：FUN_6f36ea90 比例读数（emu L.A1–A3）═══════════════

/// L.A1/L.A2/L.A3 位型＋勘误操作数序方向钉（EV3 C 节：字节流 soft_mul(edx=&[+0x398],
/// 栈=&T)→soft_div(edx=&乘积, 栈=&[+0x39c])；站 0x6f36ead5/0x6f36eadf）。
#[test]
fn e11_a_ratio_operands_and_vectors() {
    let emu = emu_summary();
    assert_summary_lines(&emu);

    // L.A1 a=2 b=3 T=0.5 → 0x3eaaaaab（|Δ|≤4 ulp vs IEEE 1/3＝软除 LUT 谱 §S）
    let v = light_state(2.0, 3.0, 0.5).read_light_day_blend();
    assert_eq!(
        v.to_bits(),
        0x3EAA_AAAB,
        "L.A1（引擎真字节 0x3eaaaaab；FUN_6f36ea90 勘后读式）"
    );
    let ieee = 2.0f32 * 0.5f32 / 3.0f32;
    assert!(
        ulp_diff(v, ieee) <= 4,
        "L.A1 |Δ|≤4 ulp（got bits {:#010x} vs IEEE {ieee}）",
        v.to_bits()
    );

    // L.A2 a=7 b=3 T=0.5 → 0x3f955555
    let v = light_state(7.0, 3.0, 0.5).read_light_day_blend();
    assert_eq!(v.to_bits(), 0x3F95_5555, "L.A2（引擎真字节 0x3f955555）");
    let ieee = 7.0f32 * 0.5f32 / 3.0f32;
    assert!(
        ulp_diff(v, ieee) <= 4,
        "L.A2 |Δ|≤4 ulp（got bits {:#010x} vs IEEE {ieee}）",
        v.to_bits()
    );

    // L.A3-t0 T=0 → 0x00000000
    let v = light_state(2.0, 3.0, 0.0).read_light_day_blend();
    assert_eq!(v.to_bits(), 0x0000_0000, "L.A3-t0（引擎真字节 0x00000000）");

    // 勘误方向钉：EV2 F 节误读形 (T×[+0x39c])÷[+0x398] 必须给出不同位型
    let wrong = soft_div(soft_mul(0.5, 3.0), 2.0); // (T×b)÷a＝误读形
    assert_eq!(wrong.to_bits(), 0x3F40_0000, "误读形 (0.5×3)÷2＝0.75");
    assert_ne!(
        wrong.to_bits(),
        0x3EAA_AAAB,
        "勘后序 ([+0x398]×T)÷[+0x39c]；两形可区分＝方向锁"
    );

    // 偏移钉（探针 light 0x3A8 缓冲 +0x398/+0x39c 装填）
    assert_eq!(LIGHT_BLEND_MUL_OFF, 0x398);
    assert_eq!(LIGHT_BLEND_DIV_OFF, 0x39c);
}

// ═══════════════ E11 B：FUN_6f362650 槽查询链（emu L.B）═══════════════

/// L.B 合成槽表装配（探针：obj=[light+0x19c]、[obj+0x34]=inner、[inner+0x10]=表、
/// 表[edx=8]=记录、[rec+0x0d] 门、[rec+0x1c] 12B 快照）。
fn colormap_with_slot(gate: u8, snapshot: [f32; 3]) -> LightColormapObject {
    let mut table: Vec<Option<LightSlotRecord>> = vec![None; LIGHT_SLOT_INDEX + 2];
    table[LIGHT_SLOT_INDEX] = Some(LightSlotRecord { gate, snapshot });
    LightColormapObject {
        slot_host: Some(LightSlotHost { slot_table: table }),
    }
}

/// L.B：槽 edx=8 的 `[rec+0x1c]` 12B 快照透传（合成槽表 {1.5,−2.25,3.75}）＋
/// 槽选址＝表[8]（邻槽 canary 不串位；push 的 3 不参与选址）。
#[test]
fn e11_b_slot_chain_12b_passthrough() {
    let emu = emu_summary();
    assert_summary_lines(&emu);

    let mut s = DayNightState::new();
    s.light.colormap_obj_19c = Some(colormap_with_slot(0, [1.5, -2.25, 3.75]));
    let got = s.read_light_colormap_slot().expect("槽 8 在表");
    assert_eq!(got[0].to_bits(), 1.5f32.to_bits(), "L.B 字 1（引擎 1.5）");
    assert_eq!(
        got[1].to_bits(),
        (-2.25f32).to_bits(),
        "L.B 字 2（引擎 −2.25）"
    );
    assert_eq!(got[2].to_bits(), 3.75f32.to_bits(), "L.B 字 3（引擎 3.75）");
    assert_eq!(
        s.light.colormap_refresh_dispatches, 0,
        "bit4 清＝无刷新分派"
    );
    assert_eq!(s.light.last_colormap_refresh_arm, None);

    // 槽选址＝表[8]：邻槽 canary 不得串位
    let mut s = DayNightState::new();
    let mut table: Vec<Option<LightSlotRecord>> = vec![None; LIGHT_SLOT_INDEX + 3];
    table[LIGHT_SLOT_INDEX - 1] = Some(LightSlotRecord {
        gate: 0,
        snapshot: [7.0, 7.0, 7.0],
    });
    table[LIGHT_SLOT_INDEX] = Some(LightSlotRecord {
        gate: 0,
        snapshot: [1.5, -2.25, 3.75],
    });
    table[LIGHT_SLOT_INDEX + 1] = Some(LightSlotRecord {
        gate: 0,
        snapshot: [8.0, 8.0, 8.0],
    });
    s.light.colormap_obj_19c = Some(LightColormapObject {
        slot_host: Some(LightSlotHost { slot_table: table }),
    });
    let got = s.read_light_colormap_slot().expect("槽 8 在表");
    assert_eq!(got, [1.5, -2.25, 3.75], "仅表[8] 出参；邻槽 canary 不串位");

    // 链偏移钉（探针合成槽表各级偏移）
    assert_eq!(LIGHT_COLORMAP_OBJ_OFF, 0x19c);
    assert_eq!(LIGHT_SLOT_HOST_OFF, 0x34);
    assert_eq!(LIGHT_SLOT_TABLE_OFF, 0x10);
    assert_eq!(LIGHT_SLOT_INDEX, 8);
    assert_eq!(LIGHT_SLOT_SNAPSHOT_OFF, 0x1c);
}

/// 刷新门：bit4 置＝读数前分派（臂＝bit2 选 `vt+8`/清 `vt+4`）；回调体未取证＝
/// 产品只记分派审计、不造快照重算（快照维持显式输入）。
#[test]
fn e11_b_refresh_gate_audit_no_recompute() {
    // bit4 置、bit2 清 → 臂 vt+4
    let mut s = DayNightState::new();
    s.light.colormap_obj_19c = Some(colormap_with_slot(SLOT_GATE_REFRESH, [1.5, -2.25, 3.75]));
    let got = s
        .read_light_colormap_slot()
        .expect("槽 8 在表（门置位不改选址）");
    assert_eq!(
        got,
        [1.5, -2.25, 3.75],
        "回调体未取证＝快照维持显式输入（不造重算）"
    );
    assert_eq!(s.light.colormap_refresh_dispatches, 1, "bit4 置＝分派 1 次");
    assert_eq!(s.light.last_colormap_refresh_arm, Some(4), "bit2 清＝vt+4");

    // bit4|bit2 → 臂 vt+8
    let mut s = DayNightState::new();
    s.light.colormap_obj_19c = Some(colormap_with_slot(
        SLOT_GATE_REFRESH | SLOT_GATE_VT8,
        [0.0; 3],
    ));
    let _ = s.read_light_colormap_slot();
    assert_eq!(s.light.colormap_refresh_dispatches, 1);
    assert_eq!(s.light.last_colormap_refresh_arm, Some(8), "bit2 置＝vt+8");

    // bit2 独置（bit4 清）＝门未开、无分派
    let mut s = DayNightState::new();
    s.light.colormap_obj_19c = Some(colormap_with_slot(SLOT_GATE_VT8, [1.0, 2.0, 3.0]));
    let got = s.read_light_colormap_slot().expect("槽 8 在表");
    assert_eq!(got, [1.0, 2.0, 3.0]);
    assert_eq!(s.light.colormap_refresh_dispatches, 0, "bit4 清＝无分派");
    assert_eq!(s.light.last_colormap_refresh_arm, None, "臂审计不动");
}

/// 产品显式安全边：obj/host 缺、表越界、槽空 → `None`（引擎 null 路径未取证＝登记，
/// 不猜崩溃面；沿 U-5 显式安全口径）。
#[test]
fn e11_b_missing_chain_edges_return_none() {
    // [light+0x19c] 未装
    let mut s = DayNightState::new();
    assert_eq!(s.read_light_colormap_slot(), None, "obj 缺＝None");
    // [obj+0x34] 未装
    let mut s = DayNightState::new();
    s.light.colormap_obj_19c = Some(LightColormapObject { slot_host: None });
    assert_eq!(s.read_light_colormap_slot(), None, "host 缺＝None");
    // 表长度 < 9 ＝ 槽 8 越界
    let mut s = DayNightState::new();
    s.light.colormap_obj_19c = Some(LightColormapObject {
        slot_host: Some(LightSlotHost {
            slot_table: vec![None; LIGHT_SLOT_INDEX],
        }),
    });
    assert_eq!(s.read_light_colormap_slot(), None, "表越界＝None");
    // 表[8] 空项
    let mut s = DayNightState::new();
    s.light.colormap_obj_19c = Some(LightColormapObject {
        slot_host: Some(LightSlotHost {
            slot_table: vec![None; LIGHT_SLOT_INDEX + 1],
        }),
    });
    assert_eq!(s.read_light_colormap_slot(), None, "槽 8 空项＝None");
}

// ═══════════════ E11 C：FUN_6f36ea70 快照直拷（emu L.C）═══════════════

#[test]
fn e11_c_snapshot_direct_copy() {
    let emu = emu_summary();
    assert_summary_lines(&emu);

    let mut s = DayNightState::new();
    s.light.snapshot_18c = [9.0, 8.0, 7.0];
    let got = s.read_light_snapshot();
    assert_eq!(got[0].to_bits(), 9.0f32.to_bits(), "L.C 字 1（引擎 9.0）");
    assert_eq!(got[1].to_bits(), 8.0f32.to_bits(), "L.C 字 2（引擎 8.0）");
    assert_eq!(got[2].to_bits(), 7.0f32.to_bits(), "L.C 字 3（引擎 7.0）");
    assert_eq!(LIGHT_SNAPSHOT_OFF, 0x18c);
}

/// 入口联动：三读数可经 `FxEnvState.daynight` 到达（渲染提交边界消费入口形状）＋
/// 零态行为钉＝`soft_div(0,0)` 位相等臂（引擎同字节路径 0/0→1.0 位钉）。
#[test]
fn e11_fx_env_entry_zero_state_behavior() {
    let mut fx = FxEnvState::default();
    assert_eq!(
        fx.daynight.read_light_day_blend().to_bits(),
        0x3F80_0000,
        "零态（T=0、[+0x398]=0）读数走 soft_div 位相等臂→1.0（引擎同路径位钉）"
    );
    assert_eq!(
        fx.daynight.read_light_colormap_slot(),
        None,
        "零态色表未装＝None"
    );
    assert_eq!(fx.daynight.read_light_snapshot(), [0.0; 3], "零态快照");
}
