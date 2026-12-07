//! E-0336 增补（UANIM-EV4）消费验收·第二刀（UANIM-W5 纯消费写码窗，2026-12-07；对局线——零 REA
//! job、零 War3.exe 启动／attach、零运行期探针）。
//!
//! 权威面＝`docs/evidence/e0336.md`「增补（UANIM-EV4）」§(二)（宿主侧死亡站链——时序前置）／
//! §(五)（swim 三站触发形）／§(六)（init 块真值）＋ `docs/evidence/e0247.md` 增补三/四
//! （FUN_6f65ab50 恰 2 E8 方＝FUN_6f5c8a80(0,0) 与 FUN_6f65c480@0x6f65c51a (1,1)）。
//! 验收输入/预期一律**机械解析**（不手抄）：
//! - `evidence/summaries/e0336d-unitanim-ev4-static.txt`（LF 归一 sha256 钉身份）：v3 体 dump
//!   行（FUN_6f67a860 三入口／FUN_6f666d50 0x142 支／FUN_6f631570 极性／FUN_6f115350 写形／
//!   FUN_6f668680 臂）＋行 1379 选择子 64 项全表逐项解析；
//! - 跳转表 5 项 byte→N 映射＝零桥直读 Game.dll 闭表（本机 `.local/uanim-w5-jumptable-read.py`
//!   不入仓；结果登记 e0336.md 消费注记三——摘要线性扫「74」＝错位边界伪影）。

mod common;

use std::path::{Path, PathBuf};

use war3::entity_store::DeathGateOutcome;
use war3::world_runtime::attack_chain::{
    execute_attack, AttackCycleState, AttackExecuteInputs, AttackOutcome, AttackTargetFace,
    DeathAnimChannel, DeathProcessInputs, DeathProcessOp, EffectAssemblyInputs, MissInputs,
    WeaponSlotInputs,
};
use war3::world_runtime::receive_damage::{
    DamageModifier, GamePlaySource, ReceiveDamageInputs, RuntimeGlobals, UnitDamageState,
};
use war3::world_runtime::unit_anim::lifecycle::{DeathTransitionInputs, MSG_0XD015A, MSG_DEATH};
use war3::world_runtime::unit_anim::switch::{
    movement_record_apply_slot, side_type_selector, swim_gate_query, SideInitSources, UnitSide,
    FN_CONTAINER_FLAG_QUERY, FN_SIDE_INIT_TYPE_ENTRY, FN_SWIM_GATE_QUERY, FN_SWIM_NATIVE_ARM,
    SELECTOR_BYTE_TO_N, SWIM_ENTRIES_6F67A860, TYPE_SELECTOR_JUMP_VA, TYPE_SELECTOR_TABLE,
    TYPE_SELECTOR_TABLE_VA,
};
use war3::world_runtime::unit_anim::{media as media_mod, UnitAnim, UnitMedia};
use war3::world_runtime::unit_decay::DecayUnitState;

const STATIC: &str = "evidence/summaries/e0336d-unitanim-ev4-static.txt";
/// e0336d 摘要 LF 归一 sha256（UANIM-EV4 登记件；e0336.md 增补节）。
const STATIC_SHA256_LF: &str = "ed57273aa71c3c2f6a8c37eecea8299a859e11a4decd847316621001935358eb";

// ─────────────────────────
// 文本装载小工具（battle_unit_anim_e0336b 同式）
// ─────────────────────────

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_lf(bytes: &[u8]) -> String {
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    hex(&common::sha256(&lf))
}

static TEXT: std::sync::OnceLock<String> = std::sync::OnceLock::new();

fn static_summary() -> &'static str {
    TEXT.get_or_init(|| {
        let bytes = std::fs::read(repo_root().join(STATIC))
            .unwrap_or_else(|e| panic!("read {STATIC}: {e}"));
        String::from_utf8(bytes)
            .unwrap_or_else(|e| panic!("utf8 {STATIC}: {e}"))
            .replace('\r', "")
    })
}

/// 摘要体 dump 行身份（机械锚——行原文逐字节含）。
fn assert_dump_line(line: &str) {
    assert!(
        static_summary().contains(line),
        "e0336d 摘要缺 dump 行：{line}"
    );
}

// ─────────────────────────
// 夹具（e0336b/e0257 机械同形）
// ─────────────────────────

fn media_of(seqs: &[(&str, u32, u32, bool)]) -> UnitMedia {
    UnitMedia {
        seqs: seqs
            .iter()
            .map(|(n, s, e, nl)| media_mod::UnitSeqMeta::new(n, *s, *e, *nl, 0.0))
            .collect(),
        global_durs: Vec::new(),
    }
}

fn def_media() -> UnitMedia {
    media_of(&[
        ("birth", 0, 3300, true),
        ("death", 3300, 5900, true),
        ("decay flesh", 5900, 11000, true),
        ("dissipate", 11000, 13000, true),
        ("stand", 13000, 16000, false),
        ("walk", 16000, 21000, false),
        ("attack", 21000, 24000, true),
    ])
}

const ATTACKER: u32 = 0x11;
const TARGET: u32 = 0x22;

struct Gp;
impl GamePlaySource for Gp {
    fn custom_table_present(&self) -> bool {
        false
    }
    fn custom_read(&self, _: &str, _: u32) -> Option<f32> {
        None
    }
    fn default_read(&self, _: &str, _: u32) -> Option<f32> {
        Some(1.0)
    }
}

fn weapon() -> WeaponSlotInputs {
    WeaponSlotInputs {
        dice: 2,
        sides: 6,
        plus_a: 1.0,
        plus_b: 0.0,
        weapon_type: 1,
        weapon_sound: 0x0a,
    }
}

fn target_face(life: f32) -> AttackTargetFace {
    AttackTargetFace {
        handle: TARGET,
        damage: UnitDamageState::new(
            0,
            0,
            0,
            5.0,
            0,
            0xffff_ffff,
            0xffff_ffff,
            war3::world_runtime::receive_damage::LifeStat::new(life, 0.0, 30.0),
        ),
        decay: DecayUnitState::default(),
    }
}

fn death_inputs() -> DeathProcessInputs {
    DeathProcessInputs {
        dying: TARGET,
        killer: Some(ATTACKER),
        flags_0x19: 0x800,
        bounty_gold: 7,
        bounty_stat_current: 100,
        dying_order_queue: 2,
    }
}

fn execute_inputs<'a>(
    weapon: &'a WeaponSlotInputs,
    death_anim: Option<DeathAnimChannel<'a>>,
) -> AttackExecuteInputs<'a> {
    AttackExecuteInputs {
        attacker: ATTACKER,
        ranged_bit: false,
        masks_closed: false,
        walker_target: Some(TARGET),
        ability_flag_0x200: false,
        weapon,
        weapon_index: 0,
        miss: MissInputs::default(),
        missile_flag: true,
        apply_gate_open: true,
        effect_band_handled: false,
        effect: EffectAssemblyInputs::default(),
        death: death_inputs(),
        death_anim,
    }
}

/// 致死一击全参装配（draw=0xFFFFFFFF→掷算 amount 11→life 10−11→Died；e0257 T6 同形）。
fn lethal_run(
    inputs: AttackExecuteInputs<'_>,
    target: &mut AttackTargetFace,
) -> Vec<DeathProcessOp> {
    let mut globals = RuntimeGlobals::new(1.0);
    let mut empty: [&mut dyn DamageModifier; 0] = [];
    let mut rd = ReceiveDamageInputs::none();
    rd.attack_flag = true;
    let mut inputs = inputs;
    let report = execute_attack(
        &mut inputs,
        &AttackCycleState::default(),
        Some(target),
        &mut globals,
        &Gp,
        &rd,
        &mut empty,
        &mut std::iter::repeat(0xffff_ffffu64),
    );
    assert!(
        matches!(
            report.outcome,
            AttackOutcome::Hit {
                death: DeathGateOutcome::Died,
                ..
            }
        ),
        "致死前置"
    );
    report.death.expect("致死 ⇒ 死亡站产出").ops
}

// ═══════════════════════════
// 身份钉＋体 dump 机械锚
// ═══════════════════════════

#[test]
fn summary_identity_and_byte_gates() {
    assert_eq!(
        sha256_lf(static_summary().as_bytes()),
        STATIC_SHA256_LF,
        "e0336d 摘要身份"
    );
    // FUN_6f666d50 0x142 支（查询≠0 置／==0 清——站窗 0x6f666e80..b0）。
    assert_dump_line("6f666e89  call 0x6f631570");
    assert_dump_line("6f666e92  or dword ptr [esi + 0x280], 0x20");
    assert_dump_line("6f666e9b  and dword ptr [esi + 0x280], 0xffffffdf");
    // FUN_6f67a860 三入口族（条件置／清／置）。
    assert_dump_line("6f67a863  cmp dword ptr [ebp + 8], 0");
    assert_dump_line("6f67a869  or dword ptr [ecx + 0x280], 0x20");
    assert_dump_line("6f67a874  and dword ptr [ecx + 0x280], 0xffffffdf");
    assert_dump_line("6f67a880  or dword ptr [ecx + 0x280], 0x20");
    // FUN_6f655820 进入形＝native 臂尾跳。
    assert_dump_line("6f1db107  jmp 0x6f655820");
    // FUN_6f631570 极性（返 1 ⇔ 首查询≠0 ∧ 次查询==0——体 dump 权威；§(五) prose 反极性
    // ＝勘误候选）。
    assert_dump_line("6f631594  test esi, esi");
    assert_dump_line("6f63159b  jne 0x6f6315a6");
    assert_dump_line("6f63159d  mov eax, 1");
    // FUN_6f115350 写形＋FUN_6f668680 臂。
    assert_dump_line("6f11536f  shl ecx, 0x1e");
    assert_dump_line("6f115372  and eax, 0x3fffffff");
    assert_dump_line("6f668694  mov eax, 6");
    assert_dump_line("6f66869a  mov eax, 4");
    assert_dump_line("6f6686a0  mov eax, 2");
    // 初始化链站序（[unit+0x1fc]←块+0x6c）。
    assert_dump_line("6f66cda7  mov eax, dword ptr [esi + 0x6c]");
    assert_dump_line("6f66cdac  mov dword ptr [ebx + 0x1fc], eax");
}

// ═══════════════════════════
// ③ 选择子链（FUN_6f668680 全模型＋FUN_6f115350 写形）
// ═══════════════════════════

#[test]
fn selector_table_mechanical_parse() {
    // 64 项 byte 表逐项机械解析（摘要行「选择子表=…」）。
    let line = static_summary()
        .lines()
        .find(|l| l.trim_start().starts_with("选择子表="))
        .expect("e0336d 摘要缺选择子表行");
    let body = line.trim_start().trim_start_matches("选择子表=").trim();
    let parsed: Vec<u8> = body
        .split_whitespace()
        .map(|t| t.parse::<u8>().unwrap_or_else(|e| panic!("token {t}: {e}")))
        .collect();
    assert_eq!(parsed.len(), 64, "64 项");
    assert_eq!(parsed, TYPE_SELECTOR_TABLE, "表逐项全等（直读与摘要双源）");
    // 身份钉。
    assert_eq!(TYPE_SELECTOR_TABLE_VA, 0x6f66_86c0);
    assert_eq!(TYPE_SELECTOR_JUMP_VA, 0x6f66_86ac);
    // 跳转表 5 项＝零桥直读闭表（.local/uanim-w5-jumptable-read.py；消费注记三登记）——
    // entry = {a6, 94, 9a, a0, a6} ⇒ byte→N＝[0, 6, 4, 2, 0]。
    assert_eq!(
        SELECTOR_BYTE_TO_N,
        [0, 6, 4, 2, 0],
        "byte→N（0x6f6686a6/94/9a/a0/a6）"
    );
    // 链身份钉（R141 §(六) 站序全链）。
    assert_eq!(FN_SIDE_INIT_TYPE_ENTRY, 0x6f65_b3c0);
    assert_eq!(FN_CONTAINER_FLAG_QUERY, 0x6f03_0eb0);
}

#[test]
fn side_type_selector_vectors() {
    // 门：项 0／越界（>64）⇒ N=0（dec 后 cmp 0x3f ja）。
    assert_eq!(side_type_selector(0), 0);
    assert_eq!(side_type_selector(65), 0);
    // idx=entry−1 → byte → N：idx0=0→N0、idx1=1→N6、idx2=4→N0、idx15=2→N4、idx31=3→N2。
    assert_eq!(side_type_selector(1), 0);
    assert_eq!(side_type_selector(2), 6);
    assert_eq!(side_type_selector(3), 0);
    assert_eq!(side_type_selector(4), 0);
    assert_eq!(side_type_selector(5), 0);
    assert_eq!(side_type_selector(16), 4, "id15→byte2→N4（摘要锚）");
    assert_eq!(side_type_selector(17), 0);
    assert_eq!(side_type_selector(32), 2, "id31→byte3→N2（摘要锚）");
    assert_eq!(side_type_selector(64), 0, "idx63=byte0→N0");
}

#[test]
fn movement_record_apply_slot_vectors() {
    // FUN_6f115350 写形：[rec+0x88] = (old&0x3fffffff) | ((slot&0xff)<<30)。
    assert_eq!(
        movement_record_apply_slot(0x1234_5678, 1),
        0x5234_5678,
        "slot1→0x40000000"
    );
    assert_eq!(
        movement_record_apply_slot(0x1234_5678, 2),
        0x9234_5678,
        "slot2→0x80000000"
    );
    assert_eq!(
        movement_record_apply_slot(0x1234_5678, 3),
        0xd234_5678,
        "slot3→0xc0000000"
    );
    // x86 `shl ecx,0x1e` 值截断（u32 语义）：slot4<<30＝0 ⇒ 高 2 位清零、低 30 位保形。
    assert_eq!(movement_record_apply_slot(0x1234_5678, 4), 0x1234_5678);
    // slot 掩码 &0xff：0xff<<30 截断＝0xc0000000。
    assert_eq!(movement_record_apply_slot(0, 0xff), 0xc000_0000);
    // 低 30 位保形（&0x3fffffff 先清旧高位）。
    assert_eq!(movement_record_apply_slot(0xffff_ffff, 1), 0x7fff_ffff);
    // N>>1 槽直通（FUN_6f03f510 shr eax,1）：N=4 ⇒ slot=2 ⇒ 0x80000000。
    assert_eq!(movement_record_apply_slot(0, 4 >> 1), 0x8000_0000);
}

// ═══════════════════════════
// ② swim 三站形＋查询组合
// ═══════════════════════════

#[test]
fn swim_gate_query_polarity_and_wiring() {
    // FUN_6f631570 组合（体 dump 权威）：返 1 ⇔ 旗2查询≠0 ∧ 旗0x40查询==0。
    assert!(swim_gate_query(true, false));
    assert!(!swim_gate_query(true, true), "次查询≠0 ⇒ 0");
    assert!(!swim_gate_query(false, false), "首查询==0 ⇒ 0");
    assert!(!swim_gate_query(false, true));
    assert_eq!(FN_SWIM_GATE_QUERY, 0x6f63_1570);
    assert_eq!(FN_SWIM_NATIVE_ARM, 0x6f1d_b100);
    assert_eq!(
        SWIM_ENTRIES_6F67A860,
        [0x6f67_a860, 0x6f67_a874, 0x6f67_a880]
    );
    // 每读出触发形接线：组合读数→0x142 支置/清 bit5。
    let mut side = UnitSide::default();
    side.f280 = 0x1ff;
    assert!(side.swim_readout_write(true, false), "门真");
    assert_eq!(side.f280 & 0x20, 0x20, "查询≠0 ⇒ 置 bit5");
    let mut side2 = UnitSide::default();
    side2.f280 = 0x1ff;
    assert!(!side2.swim_readout_write(false, false), "门假");
    // 清支＝`and 0xffffffdf`：掩码不含 bit5 ⇒ 保留；清 0xDF 各位。
    assert_eq!(side2.f280 & 0x20, 0x20, "清支掩码不含 bit5 ⇒ 保留");
    assert_eq!(side2.f280 & 0xdf, 0, "清支清 0xDF 各位");
}

// ═══════════════════════════
// ③ apply_side_init 填真＋缺省零登记
// ═══════════════════════════

#[test]
fn side_init_block_6c_true_value_and_default_zero() {
    // 真值面：块+0x6c＝FUN_6f65b3c0(记录) 类型表项（显式输入）→[unit+0x1fc]。
    let mut side = UnitSide::default();
    side.apply_side_init(&SideInitSources {
        block_184: 1.5,
        block_188: 2.5,
        block_6c: 0x1f,
        bit4_set: true,
    });
    assert_eq!(side.f1fc, 0x1f, "+0x1fc←块+0x6c 真值（R141 §(六)）");
    assert_eq!(side.f2f8, 1.5);
    assert_eq!(side.f2fc, 2.5);
    // 缺省零＝**登记面近似非真值**（R141 定谳：块+0x184/0x188＝帧栈残留拷贝、+0x6c 真值
    // 待显式供给——缺省面行为登记）。
    let mut side0 = UnitSide::default();
    side0.apply_side_init(&SideInitSources::default());
    assert_eq!(side0.f1fc, 0, "缺省零＝近似（登记面）");
    assert_eq!(side0.f2f8, 0.0);
    assert_eq!(side0.f2fc, 0.0);
    assert_eq!(side0.f280 & 0x10, 0);
}

// ═══════════════════════════
// ① execute 缝隙（死亡站通道 Some＝转移前置／None＝纯七步）
// ═══════════════════════════

#[test]
fn execute_seam_none_keeps_plain_seven_steps() {
    let w = weapon();
    let mut t = target_face(10.0);
    let inputs = execute_inputs(&w, None);
    let ops = lethal_run(inputs, &mut t);
    // None 通道＝既有形：无转移行，ops[0]＝①停单。
    assert!(!ops
        .iter()
        .any(|o| matches!(o, DeathProcessOp::DeathTransitionDispatched { .. })));
    assert!(matches!(
        ops.first(),
        Some(DeathProcessOp::HaltOrders { .. })
    ));
    assert!(matches!(
        ops.last(),
        Some(DeathProcessOp::EmitUnitDeath { .. })
    ));
}

#[test]
fn execute_seam_some_transition_precedes_seven_steps() {
    let md = def_media();
    let mut anim = UnitAnim::new(&md, 0);
    anim.side.f1fc = 0x20;
    // 调用方镜像＝死亡前旗域（转移站先于七步）。
    let mut flags_5c = 0x320u32;
    let w = weapon();
    let mut t = target_face(10.0);
    let inputs = execute_inputs(
        &w,
        Some(DeathAnimChannel {
            anim: &mut anim,
            media: &md,
            flags_5c: &mut flags_5c,
            f60_bit6: false,
            ext: DeathTransitionInputs {
                fn_6f46f040: 0,
                fn_6f631570: 1,
                fn_6f1e7af0: 0,
            },
        }),
    );
    let ops = lethal_run(inputs, &mut t);
    // 引擎时序（R141 §(二)）：ops[0]＝转移（前置）、EmitUnitDeath（⑦）＝末行。
    let Some(DeathProcessOp::DeathTransitionDispatched { outcome }) = ops.first() else {
        panic!("首行＝死亡转移");
    };
    assert!(matches!(
        ops.last(),
        Some(DeathProcessOp::EmitUnitDeath { .. })
    ));
    // (1,1) 形：arg1≠0 ⇒ 尾投 0xD0155；arg0≠0 ⇒ 树内无 655ee0/6607d0 记录。
    assert_eq!(
        outcome.delivered.last(),
        Some(&MSG_DEATH),
        "(1,1) 尾投死亡消息"
    );
    assert!(outcome.delivered.contains(&MSG_0XD015A));
    assert_eq!(
        flags_5c & 0x1000,
        0x1000,
        "f1fc=0x20∧FUN_6f631570=1 ⇒ flash 位"
    );
    // 七步状态面照常落位（转移前置不扰动七步）。
    assert_eq!(t.damage.life.value_78, 0.0);
    assert_eq!(t.damage.flags_0x5c, 0x320);
}
