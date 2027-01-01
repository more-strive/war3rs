//! E-0269 §5/§6 消费刀验收：组枚举链（GroupEnumUnitsInRange/ForGroup/
//! GetEnumUnit/DestroyGroup）+RNG 双 native+SquareRoot。
//!
//! 证据契约（消费输入/预期；RNG 三面 2026-12-04 按换核重钉——E-0253 增补二，
//! 预期值取 `evidence/summaries/e0328-um18-rng-emu.txt` 执行通道）：
//! - RNG 核 `FUN_6f199400`＝对 `0x6f964e48` 随机表（64 词）的字节偏移读法＋
//!   `FUN_6f1ae7e0` 初始化（原「元素下标读法＋272 dword 表」已作废）——自指
//!   状态 {1, 0x040c181c} 前 8 步 value 钉值＝执行 E2「产品自指钉状态」行；
//!   index_word 逐钉＝回绕计数器算术（与表读法无关，原钉沿用）；零态 {0,0}
//!   ＝init(0)，首步 0x16be8aa9（执行 E2 seed 0）；
//! - GetRandomInt（增补二·6）：a==b→a（不步进）；否则
//!   `a+((u64)r×(span+1)>>32)`，基址恒为首参、span＝按有符号大小择一的无符号差；
//!   自指状态 (1,10)×6＝执行 E5「产品自指钉」行；
//! - GetRandomReal（增补二·6）：退化门 |*a−*b|<2.0e-7（0x3456bf95）→返 *a
//!   （不步进）；主路径 `soft_add(*a, soft_mul(span, soft_add(frac, −1.0f)))`
//!   （frac=(rand&0x7fffff)|0x3f800000）；自指状态 (3,5)＝执行 E6；
//! - SquareRoot：|x|≥6.4e-5（0x3a83126f 位比较）∧x≥0→soft_sqrt 同值；
//!   负/小→0.0；
//! - 枚举链（§5）：CreateGroup→GroupEnumUnitsInRange(null filter)→半径
//!   含闭收集（AGILE 活性=removed 旗行跳过）→ForGroup 计划登记→宿主
//!   drive_forgroup 逐成员压槽 10/run entry/弹→回调内 GetEnumUnit=成员
//!   句柄→DestroyGroup 回收。

#![allow(dead_code)]

use war3::script_runtime::compiler;

use war3::jass::stream::load_stream;
use war3::script_runtime::boot::{self, CompiledProgram};
use war3::script_runtime::compiler::{compile_unit, CompileOptions, SourceFile};
use war3::script_runtime::jass_rng::JassRng;
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::{TickExecCore, TickExecDomain, TriggerJournalOp};
use war3::world_runtime::softfloat;

fn i(v: i32) -> Slot {
    Slot {
        kind: 'I' as u8,
        value: v,
    }
}

fn r(v: f32) -> Slot {
    Slot {
        kind: 'R' as u8,
        value: v.to_bits() as i32,
    }
}

fn ret(v: Slot) -> i32 {
    v.value
}

fn retf(v: Slot) -> f32 {
    f32::from_bits(v.value as u32)
}

// ===== 1) RNG 步进位级（FUN_6f199400 字节偏移读法；执行通道 E2） =====

#[test]
fn rng_step_sequence_bits() {
    let mut rng = JassRng::new(1, 0x040c_181c);
    // 真字节（e0328-um18-rng-emu.txt 执行 E2「产品自指钉状态」行）：8 步值。
    // index_word＝回绕计数器算术：四索引 4/12/24/28 起步，第一步全部读址 0，
    // 此后各按模数递减。
    let expect: [(i32, u32); 8] = [
        (0x06cd_cbde_u32 as i32, 0x0000_0000),
        (0x1d8c_5687_u32 as i32, 0xb8c8_d4d8),
        (0xc107_943e_u32 as i32, 0xb4bc_bcbc),
        (0xb8ad_a13e_u32 as i32, 0xb0b0_a4a0),
        (0x728b_2ebd, 0xaca4_8c84),
        (0x96dd_0362_u32 as i32, 0xa898_7468),
        (0xe4d4_12ac_u32 as i32, 0xa48c_5c4c),
        (0xa2ea_0640_u32 as i32, 0xa080_4430),
    ];
    for (step, (value, iw)) in expect.iter().enumerate() {
        let got = rng.next();
        assert_eq!(got, *value, "step {step} value");
        assert_eq!(rng.index_word(), *iw, "step {step} index_word");
    }
    // 零态 {0,0}＝init(0)：首步真字节 0x16be8aa9（执行 E2 seed 0）；四计数器
    // 全下溢回卷 → 0xb8c8d4d8（＝执行 E7「SetRandomSeed(0)」行索引字）。
    let mut zero = JassRng::new(0, 0);
    assert_eq!(zero.next() as u32, 0x16be_8aa9, "init(0) 首步真字节");
    assert_eq!(zero.index_word(), 0xb8c8_d4d8);
}

// ===== 2) GetRandomInt 桥级（asm 终值装配） =====

#[test]
fn get_random_int_bridge() {
    let mut core = TickExecCore::new();
    core.set_rng_state(1, 0x040c_181c);
    // 真字节（执行 E5「产品自指钉」行）：span=|10−1|=9，INC→10，a+(r*10)>>32。
    let expect = [1i32, 2, 8, 8, 5, 6];
    for (n, want) in expect.iter().enumerate() {
        let got = ret(core.try_call("GetRandomInt", &[i(1), i(10)]).expect("在档"));
        assert_eq!(got, *want, "step {n}");
    }
    // low==high 直返（asm CMP/JNZ 首臂——无 RNG 步进）。
    let before = core.rng_debug_value();
    assert_eq!(
        ret(core.try_call("GetRandomInt", &[i(7), i(7)]).expect("在档")),
        7
    );
    assert_eq!(core.rng_debug_value(), before, "等值臂不步进");
    // 反序实参：基址恒为首参（增补二·6——(10,1) 值域 [10,19]，非「双序含
    // 端点 [low,high]」）；同种子同 rand，两值差＝span 9。
    core.set_rng_state(1, 0x040c_181c);
    let hi = ret(core.try_call("GetRandomInt", &[i(10), i(1)]).expect("在档"));
    core.set_rng_state(1, 0x040c_181c);
    let lo = ret(core.try_call("GetRandomInt", &[i(1), i(10)]).expect("在档"));
    assert_eq!(
        hi - lo,
        9,
        "span=|high−low| 同种子同 rand，基准=param_1（差=span）"
    );
    assert!((10..=19).contains(&hi), "倒序值域 [10,19]：{hi}");
}

// ===== 3) GetRandomReal 桥级（退化门+asm 装配机械对拍） =====

#[test]
fn get_random_real_bridge() {
    let mut core = TickExecCore::new();
    // 退化门：|*low−*high|<2.0e-7（0x3456bf95）→ 返 *low（不步进 RNG）。
    core.set_rng_state(1, 0x040c_181c);
    let before = core.rng_debug_value();
    let v = retf(
        core.try_call("GetRandomReal", &[r(3.0), r(3.0_f32 + 1e-8)])
            .expect("在档"),
    );
    assert_eq!(v.to_bits(), 3.0_f32.to_bits(), "退化门返 *low 位型");
    assert_eq!(core.rng_debug_value(), before, "退化门不步进");
    // 主路径：真字节 0x4086e5ef（执行 E6「产品自指钉」行）＋装配链机械对拍
    // （增补二·6：u=soft_add(frac, [0x6fbb81d0]=−1.0f)，再 soft_mul(span,u)，
    // 再 soft_add(*a,·)）。
    core.set_rng_state(1, 0x040c_181c);
    let got = retf(
        core.try_call("GetRandomReal", &[r(3.0), r(5.0)])
            .expect("在档"),
    );
    assert_eq!(got.to_bits(), 0x4086_e5ef, "真字节位型");
    let mut oracle = JassRng::new(1, 0x040c_181c);
    let rand = oracle.next() as u32;
    let span = softfloat::soft_sub(5.0, 3.0);
    let frac = f32::from_bits((rand & 0x7f_ffff) | 0x3f80_0000);
    let want = softfloat::soft_add(
        3.0,
        softfloat::soft_mul(span, softfloat::soft_add(frac, -1.0)),
    );
    assert_eq!(got.to_bits(), want.to_bits(), "主路径装配链位级");
}

// ===== 4) SquareRoot 桥级（|x| 门+x≥0→soft_sqrt） =====

#[test]
fn square_root_bridge() {
    let mut core = TickExecCore::new();
    // 正常域：soft_sqrt 同值（位级）。阈=0x3a83126f≈1.0e-3（e0253 §7
    // 「≈6.4e-5」近似标注与位值不符——以 read_bytes 位值为准，勘正候选）。
    for x in [1.0e-3_f32, 0.01, 1.0, 2.0, 100.0, 1e6] {
        let got = retf(core.try_call("SquareRoot", &[r(x)]).expect("在档"));
        assert_eq!(got.to_bits(), softfloat::soft_sqrt(x).to_bits(), "x={x}");
    }
    // 负→0.0f；|x|<阈（含 0 与 6.4e-5 档）→0.0f。
    for x in [-1.0_f32, -6.4e-5, 0.0, 1e-8, -100.0, 6.4e-5, 9.9e-4] {
        let got = retf(core.try_call("SquareRoot", &[r(x)]).expect("在档"));
        assert_eq!(got.to_bits(), 0.0_f32.to_bits(), "x={x}");
    }
}

// ===== 5) 枚举链 e2e（半径含闭+活性+回调槽 10+回收） =====

struct Assembled<'a> {
    loaded: war3::jass::stream::LoadedStream,
    words: &'a [u32],
    symbols: &'a [String],
}

impl Assembled<'_> {
    fn program(&self) -> CompiledProgram<'_> {
        CompiledProgram {
            words: self.words,
            loaded: &self.loaded,
            symbol_names: self.symbols,
        }
    }
}

fn assemble<'a>(out: &'a compiler::CompileOutput) -> Assembled<'a> {
    let loaded =
        load_stream(&out.words, &|k| out.symbol_names.get(k as usize).cloned()).expect("装载遍");
    Assembled {
        loaded,
        words: &out.words,
        symbols: &out.symbol_names,
    }
}

fn boot_domain(program: &CompiledProgram<'_>) -> TickExecDomain {
    let mut domain = TickExecDomain::new();
    let out = domain.run_named(program, "<init>");
    assert!(matches!(out, boot::RunOutcome::Ran { .. }), "{out:?}");
    domain
}

fn run_fn(domain: &mut TickExecDomain, program: &CompiledProgram<'_>, name: &str) {
    match domain.run_named(program, name) {
        boot::RunOutcome::Ran { result, .. } => result.expect("vm err"),
        other => panic!("{other:?}"),
    };
}

const U_ID: i32 = 0x6866_6f6f; // 'hfoo'
const PLAYER_BASE: i32 = 0x3000_0000; // PLAYER_HANDLE_BASE

#[test]
fn group_enum_forgroup_e2e() {
    let src = "\ntype group extends handle
type boolexpr extends handle
type unit extends handle
type player extends handle
globals
    integer g_count = 0
    integer g_first = 0
    integer g_second = 0
endglobals
function cb takes nothing returns nothing
    set g_count = g_count + 1
    if g_count == 1 then
        set g_first = GetHandleId(GetEnumUnit())
    else
        set g_second = GetHandleId(GetEnumUnit())
    endif
endfunction
function enumrun takes nothing returns nothing
    local group g = CreateGroup()
    call GroupEnumUnitsInRange(g, 0.0, 0.0, 500.0, null)
    call ForGroup(g, function cb)
    call DestroyGroup(g)
endfunction
";
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    let out = compile_unit(
        &[SourceFile {
            name: "t.j",
            text: src,
        }],
        &opts,
    )
    .unwrap();
    assert!(out.unsupported.is_empty(), "{:?}", out.unsupported);
    let asm = assemble(&out);
    let program = asm.program();
    let mut domain = boot_domain(&program);

    // 预置四单位：圈内两个（含边界恰 500.0）、圈外一个、圈内但已移除一个。
    let u0 = ret(domain
        .core
        .try_call(
            "CreateUnit",
            &[i(PLAYER_BASE), i(U_ID), r(0.0), r(0.0), r(0.0)],
        )
        .unwrap());
    // 边界恰 500.0（300²+400²=500²）——含闭断言锚。
    let u1 = ret(domain
        .core
        .try_call(
            "CreateUnit",
            &[i(PLAYER_BASE), i(U_ID), r(300.0), r(400.0), r(0.0)],
        )
        .unwrap());
    let _far = ret(domain
        .core
        .try_call(
            "CreateUnit",
            &[i(PLAYER_BASE), i(U_ID), r(3000.0), r(0.0), r(0.0)],
        )
        .unwrap());
    let u3 = ret(domain
        .core
        .try_call(
            "CreateUnit",
            &[i(PLAYER_BASE), i(U_ID), r(100.0), r(0.0), r(0.0)],
        )
        .unwrap());
    domain.core.try_call("RemoveUnit", &[i(u3)]).unwrap();

    run_fn(&mut domain, &program, "enumrun");

    // 计划登记（native 层零同步执行——宿主排空形）。
    let planned: Vec<(i32, u32, i32)> = domain
        .core
        .trigger_journal()
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::ForGroupPlanned {
                group,
                entry,
                members,
            } => Some((*group, *entry, *members)),
            _ => None,
        })
        .collect();
    assert_eq!(planned.len(), 1, "单计划");
    assert_eq!(
        planned[0].2, 2,
        "快照=圈内活性 2（边界恰 500 含闭+移除跳过）"
    );
    let enumed: Vec<(i32, i32)> = domain
        .core
        .trigger_journal()
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::GroupEnumCollected { group, count, .. } => Some((*group, *count)),
            _ => None,
        })
        .collect();
    assert_eq!(enumed, vec![(planned[0].0, 2)], "枚举收集对账");

    // 排空：回调内 GetEnumUnit=成员句柄（ctx 槽 10）。
    let runs = domain.drive_forgroup(&program);
    assert_eq!(runs.len(), 2, "两成员各一跳");
    let g_count = domain.global("g_count").unwrap().value;
    assert_eq!(g_count, 2, "回调两跳");
    let mut pair = vec![
        domain.global("g_first").unwrap().value,
        domain.global("g_second").unwrap().value,
    ];
    let mut want = vec![u0, u1];
    pair.sort();
    want.sort();
    assert_eq!(pair, want, "回调 GetEnumUnit=成员句柄");
    assert_eq!(domain.core.ctx_slot10(), None, "排空后槽 10 已弹");
    // DestroyGroup=延迟关系解除请求登记（E-0292 勘误对齐 w36 R16）：
    // 组容器不立即除名（真回收=请求泵沿留）——成员仍在+旗标置位。
    assert!(
        domain.core.group_members(planned[0].0).is_some(),
        "已请求组仍命中（泵未跑行为）"
    );
    assert!(domain.core.groups()[&planned[0].0].destroy_requested);
}

// ===== 6) 非 boolexpr 族 filter＝置空全收（旧锚改注） =====

/// **旧锚改注（E-0211 增补Z C7／§E6，2026-12-05）**：原断言「非空 filter 必拒
/// @0x6f1e6960」是 P② 沿留面——组枚举参数落位体 `FUN_6f222c60` 对过滤式做
/// is-a 'bExp' 门，非 boolexpr 族句柄即置空（逐单位回调按空过滤式＝全过），
/// 不拒。裸句柄 0x1234 非 boolexpr 族→不拒、空场全收 0；含叶过滤式的结构化拒
/// （锚＝各原生体）见 `battle_boolexpr_e0211::c7_filter_in_arm_enum`。
#[test]
fn group_enum_non_boolexpr_filter_cleared() {
    let mut core = TickExecCore::new();
    let g = ret(core.try_call("CreateGroup", &[]).unwrap());
    core.try_call(
        "GroupEnumUnitsInRange",
        &[i(g), r(0.0), r(0.0), r(100.0), i(0x1234)],
    )
    .expect("非 boolexpr 族 filter 不拒");
    let counts: Vec<i32> = core
        .trigger_journal()
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::GroupEnumCollected { group, count, .. } if *group == g => {
                Some(*count)
            }
            _ => None,
        })
        .collect();
    assert_eq!(counts, vec![0], "置空过滤式＝空场全收 0");
}

// ===== 7) Sin/Cos 位级（E-0269 增补段：主臂 asm+6f052f30+表+定标；2026-12-01 B6 勘正） =====

/// 锚值＝**引擎真实字节**：`evidence/parsers/probe_e0269_trig_emu.py`（unicorn
/// 直调 `FUN_6f054090`／`FUN_6f0535a0`；产物 `evidence/summaries/e0269-trig-emu.txt`
/// 「Rust 锚点表」节逐行机械誊入，26 点）。前五点是本测 2026-11-18 的既有输入——
/// 旧锚值出自与实现同源误读的 Python oracle（sin(1.0) 记 `3f590763`＝0.84963，
/// 引擎真值 `3f576ad1`＝0.84147）；`jass_math::sin_cos_core` 的两处转录错
/// （插值参 `0x0101`→`0x01010101`、偶象限斜率差方向）随 E-0269 增补段勘正。
#[test]
fn sin_cos_bit_anchors() {
    let anchors: [(f32, u32, u32); 26] = [
        (f32::from_bits(0x3f000000), 0x3ef577e6, 0x3f60a912), // 0.5
        (f32::from_bits(0x3f800000), 0x3f576ad1, 0x3f0a50f7), // 1.0
        (f32::from_bits(0x40000000), 0x3f68c797, 0xbed511ae), // 2.0
        (f32::from_bits(0xbf333333), 0xbf24eb2a, 0x3f43ccea), // -0.7
        (f32::from_bits(0x00000000), 0x00000000, 0x3f7fffff), // 0.0
        (f32::from_bits(0x3f490fdb), 0x3f3504f3, 0x3f3504f3), // π/4
        (f32::from_bits(0x3fc90fdb), 0x3f7fffff, 0x30000000), // π/2
        (f32::from_bits(0x4016cbe4), 0x3f3504f3, 0xbf3504f3), // 3π/4
        (f32::from_bits(0x40490fdb), 0x30000000, 0xbf7fffff), // π
        (f32::from_bits(0x407b53d1), 0xbf3504f3, 0xbf3504f3), // 5π/4
        (f32::from_bits(0x4096cbe4), 0xbf7fffff, 0xb0000000), // 3π/2
        (f32::from_bits(0x40afeddf), 0xbf3504f3, 0x3f3504f3), // 7π/4
        (f32::from_bits(0x40c90fdb), 0xb0000000, 0x3f7fffff), // 2π
        (f32::from_bits(0xbf800000), 0xbf576a9a, 0x3f0a514c), // -1.0
        (f32::from_bits(0xc0000000), 0xbf68c7c1, 0xbed510f7), // -2.0
        (f32::from_bits(0x40400000), 0x3e1080eb, 0xbf7d7029), // 3.0
        (f32::from_bits(0x40800000), 0xbf41bde4, 0xbf275510), // 4.0
        (f32::from_bits(0x40a00000), 0xbf757c04, 0x3e913c54), // 5.0
        (f32::from_bits(0x40c00000), 0xbe8f0f7c, 0x3f75cdb5), // 6.0
        (f32::from_bits(0x42c80000), 0xbf01a157, 0x3f5cc0d2), // 100.0
        (f32::from_bits(0xc2c80000), 0x3f01a1ae, 0x3f5cc09f), // -100.0
        (f32::from_bits(0xbfc90fdb), 0xbf7fffff, 0x36c9d800), // -π/2
        (f32::from_bits(0x3bacaff7), 0x3bacad05, 0x3f7fff12), // E-0250 增补六 C19 直线帧 1 朝向邻点
        (f32::from_bits(0x3ba82a56), 0x3ba82465, 0x3f7fff1e), // C19 角度钉值邻点
        (f32::from_bits(0x3f3dc78a), 0x3f2cde0d, 0x3f3cd1cf), // C19 转向帧 5 朝向邻点
        (f32::from_bits(0x3b5a1a93), 0x3b5a0384, 0x3f7fffa0), // C19 渐升帧 1 朝向邻点
    ];
    let mut core = TickExecCore::new();
    for (x, sin_bits, cos_bits) in anchors {
        let sv = retf(core.try_call("Sin", &[r(x)]).expect("在档"));
        let cv = retf(core.try_call("Cos", &[r(x)]).expect("在档"));
        assert_eq!(sv.to_bits(), sin_bits, "sin({x})");
        assert_eq!(cv.to_bits(), cos_bits, "cos({x})");
    }
}

// ===== 8) IsUnitType/IsPlayerObserver 桥级（E-0269 增补段） =====

#[test]
fn is_unit_type_and_observer_bridge() {
    let mut core = TickExecCore::new();
    let u = ret(core
        .try_call(
            "CreateUnit",
            &[i(0x3000_0000), i(U_ID), r(0.0), r(0.0), r(0.0)],
        )
        .unwrap());
    // 缺省旗标域全清：case3/case4 false；case 0x19/0x1a（域 0）false。
    for ut in [3i32, 4, 0x19, 0x1a] {
        let v = ret(core.try_call("IsUnitType", &[i(u), i(ut)]).expect("在档"));
        assert_eq!(v, 0, "缺省 ut={ut}");
    }
    // 旗标置位（域值=写方沿留，桥级直注旗标域测试面）。
    core.set_unit_type_flags(u, 0x5); // bit0|bit2 → &2=0（false）/&0xd=非 0（true）
    assert_eq!(ret(core.try_call("IsUnitType", &[i(u), i(3)]).unwrap()), 0);
    assert_eq!(ret(core.try_call("IsUnitType", &[i(u), i(4)]).unwrap()), 1);
    // null unit →false；未落码臂=结构化拒。
    assert_eq!(ret(core.try_call("IsUnitType", &[i(0), i(4)]).unwrap()), 0);
    assert!(
        core.try_call("IsUnitType", &[i(u), i(5)]).is_err(),
        "case5 专体未档"
    );
    // IsPlayerObserver：解析门（域外句柄→false）+缺省非观察者。
    assert_eq!(
        ret(core
            .try_call("IsPlayerObserver", &[i(0x3000_0000)])
            .unwrap()),
        0,
        "缺省非观察者"
    );
    assert_eq!(
        ret(core
            .try_call("IsPlayerObserver", &[i(0x1234_5678)])
            .unwrap()),
        0,
        "域外句柄→false"
    );
    core.set_player_observer(0, true);
    assert_eq!(
        ret(core
            .try_call("IsPlayerObserver", &[i(0x3000_0000)])
            .unwrap()),
        1
    );
}

// ===== 9) GetTrainedUnit/GetSoldUnit 键匹配读（E-0269 §8 字节直读） =====

#[test]
fn trained_sold_unit_key_match_read() {
    let mut core = TickExecCore::new();
    // 键缺席→0（不匹配臂返 0——非结构化拒）。
    assert_eq!(ret(core.try_call("GetTrainedUnit", &[]).unwrap()), 0);
    assert_eq!(ret(core.try_call("GetSoldUnit", &[]).unwrap()), 0);
    // TRAIN_FINISH 键窗：GetTrainedUnit=源、GetSoldUnit=0（异键）。
    core.set_event_ctx(0x80222, 0x8000_1234_u32 as i32);
    assert_eq!(
        ret(core.try_call("GetTrainedUnit", &[]).unwrap()),
        0x8000_1234_u32 as i32
    );
    assert_eq!(ret(core.try_call("GetSoldUnit", &[]).unwrap()), 0);
    // SELL 键窗：镜像。
    core.set_event_ctx(0x8030d, 0x8000_5678_u32 as i32);
    assert_eq!(
        ret(core.try_call("GetSoldUnit", &[]).unwrap()),
        0x8000_5678_u32 as i32
    );
    assert_eq!(ret(core.try_call("GetTrainedUnit", &[]).unwrap()), 0);
}

fn domain_loc_flag(core: &mut TickExecCore, loc: i32) -> bool {
    core.locations()
        .get(&loc)
        .map(|r| r.destroy_requested)
        .unwrap_or(false)
}

// ===== 10) RemoveLocation 容器回收（E-0269 §8 vt+0x5c 槽族第四成员） =====

#[test]
fn remove_location_recycles_container() {
    let mut core = TickExecCore::new();
    // 经 DefineStartLocation+GetStartLocationLoc 造 location（E-0253 面）。
    core.try_call("DefineStartLocation", &[i(1), r(8448.0), r(2048.0)])
        .expect("在档");
    let loc = ret(core.try_call("GetStartLocationLoc", &[i(1)]).expect("在档"));
    // 读侧对偶在档（GetLocationX）；回收后读侧 miss→0（容器口径）。
    assert_eq!(
        retf(core.try_call("GetLocationX", &[i(loc)]).expect("在档")),
        8448.0
    );
    core.try_call("RemoveLocation", &[i(loc)]).expect("在档");
    // E-0292 勘误对齐（w36 R16）：RemoveLocation=延迟关系解除请求登记——
    // location 容器不立即除名（真回收=请求泵沿留）；已请求后读侧仍命中
    // =泵未跑行为+旗标置位（幂等静默再请求不变）。
    assert_eq!(
        retf(core.try_call("GetLocationX", &[i(loc)]).expect("在档")),
        8448.0,
        "已请求 location 读侧仍命中（泵未跑行为）"
    );
    assert!(domain_loc_flag(&mut core, loc));
    // miss 静默（引擎 nullgate）+重复请求幂等。
    core.try_call("RemoveLocation", &[i(loc)])
        .expect("在档（静默）");
}

// ===== 11) GetEnumPlayer=ctx 槽 11 读回（E-0269 补记三 字节直读） =====

#[test]
fn get_enum_player_slot11_readback() {
    let mut core = TickExecCore::new();
    assert_eq!(
        ret(core.try_call("GetEnumPlayer", &[]).unwrap()),
        0,
        "缺省 0"
    );
    core.set_ctx_slot11(0x3000_0005);
    assert_eq!(
        ret(core.try_call("GetEnumPlayer", &[]).unwrap()),
        0x3000_0005
    );
}

// ===== 9) Atan2 全链（E-0269 增补段补证：或门零门/中间层/比值核+DAT=1.0） =====

#[test]
fn atan2_native_chain_semantics() {
    use std::f32::consts::PI;
    let mut core = TickExecCore::new();
    let atan2 = |core: &mut TickExecCore, y: f32, x: f32| {
        retf(core.try_call("Atan2", &[r(y), r(x)]).expect("在档"))
    };
    // 象限族语义锚（引擎软浮点≈1e-6 档——容差 0.001；DAT_6fbb81d8 运行期
    // 1.0f 假设经八点数值机械证明=Padé[3/2] 域归约复原，见任务档）。
    let cases: [(f32, f32, f32); 8] = [
        (1.0, 1.0, PI / 4.0),
        (2.0, 1.0, 1.107_148_7),
        (1.0, -1.0, PI * 3.0 / 4.0),
        (-1.0, 1.0, -PI / 4.0),
        (-1.0, -1.0, -PI * 3.0 / 4.0),
        (1.0, 0.0, PI / 2.0),
        (0.5, 1.0, 0.463_647_6),
        (0.0, 1.0, 0.0),
    ];
    for (y, x, want) in cases {
        let got = atan2(&mut core, y, x);
        assert!((got - want).abs() < 0.001, "atan2({y},{x})={got} vs {want}");
    }
    // 零门：双输入 |·|<阈（≈1.0e-3）→0.0f 位型。
    assert_eq!(atan2(&mut core, 1e-4, 1e-4).to_bits(), 0);
    // y 符号翻号位级：同 (|k|,x) 异 y 号→位差 0x80000000。
    let a = atan2(&mut core, 2.0, 1.0).to_bits();
    let b = atan2(&mut core, -2.0, 1.0).to_bits();
    assert_eq!(a ^ b, 0x8000_0000, "y 翻号");
    // x<0 折 π：(|k|,−|x|)=π−(|k|,|x|)。
    let c = atan2(&mut core, 2.0, -1.0);
    let d = atan2(&mut core, 2.0, 1.0);
    assert!((c - (PI - d)).abs() < 0.001, "x<0 折 π");
}

// ===== 12) IsUnitType 全谱补臂（E-0269f 十五体批：hero/structure/分类组） =====

#[test]
fn is_unit_type_hero_structure_classification() {
    let mut core = TickExecCore::new();
    // HERO：obj_id 首字母大写（'Hfoo'）∧ bit30==0。
    let hero = ret(core
        .try_call(
            "CreateUnit",
            &[i(0x3000_0000), i(0x4866_6f6f), r(0.0), r(0.0), r(0.0)], // 'Hfoo'
        )
        .unwrap());
    assert_eq!(
        ret(core.try_call("IsUnitType", &[i(hero), i(0)]).unwrap()),
        1
    );
    core.set_unit_flags_5c(hero, 0x4000_0000);
    assert_eq!(
        ret(core.try_call("IsUnitType", &[i(hero), i(0)]).unwrap()),
        0
    );
    core.set_unit_flags_5c(hero, 0);
    // 小写首字母（'hfoo'）→非 hero。
    let peon = ret(core
        .try_call(
            "CreateUnit",
            &[i(0x3000_0000), i(0x6866_6f6f), r(0.0), r(0.0), r(0.0)],
        )
        .unwrap());
    assert_eq!(
        ret(core.try_call("IsUnitType", &[i(peon), i(0)]).unwrap()),
        0
    );
    // STRUCTURE（case2）：无对象库时，创建原版建筑类型也没有 bit16 来源。
    let ziggurat = ret(core
        .try_call(
            "CreateUnit",
            &[
                i(0x3000_0000),
                i(i32::from_be_bytes(*b"uzig")),
                r(0.0),
                r(0.0),
                r(0.0),
            ],
        )
        .unwrap());
    assert_eq!(
        ret(core.try_call("IsUnitType", &[i(ziggurat), i(2)]).unwrap()),
        0
    );
    assert_eq!(
        ret(core.try_call("IsUnitType", &[i(hero), i(2)]).unwrap()),
        0
    );
    core.set_unit_flags_5c(hero, 0x1_0000);
    assert_eq!(
        ret(core.try_call("IsUnitType", &[i(hero), i(2)]).unwrap()),
        1
    );
    core.set_unit_flags_5c(hero, 0);
    // 分类组（case 9/10/14..20）：表 0x6f966448 映射位测。
    core.set_unit_class_bits(hero, 0x3);
    assert_eq!(
        ret(core.try_call("IsUnitType", &[i(hero), i(9)]).unwrap()),
        1
    );
    assert_eq!(
        ret(core.try_call("IsUnitType", &[i(hero), i(14)]).unwrap()),
        1
    );
    assert_eq!(
        ret(core.try_call("IsUnitType", &[i(hero), i(10)]).unwrap()),
        0
    );
    assert_eq!(
        ret(core.try_call("IsUnitType", &[i(hero), i(20)]).unwrap()),
        0
    );
    core.set_unit_class_bits(hero, 0x800);
    assert_eq!(
        ret(core.try_call("IsUnitType", &[i(hero), i(20)]).unwrap()),
        1
    );
    core.set_unit_class_bits(hero, 0);
    // DEAD（case 1）：+0x5c bit8 选择性（E-0247 ⑥／E-0318 R444 世界态写面）。
    core.set_unit_flags_5c(hero, 0x100);
    assert_eq!(
        ret(core.try_call("IsUnitType", &[i(hero), i(1)]).unwrap()),
        1,
        "仅 bit8→DEAD=1"
    );
    for flags in [0u32, 0x200, 0x20] {
        core.set_unit_flags_5c(hero, flags);
        assert_eq!(
            ret(core.try_call("IsUnitType", &[i(hero), i(1)]).unwrap()),
            0,
            "flags={flags:#x}→DEAD=0"
        );
    }
    core.set_unit_flags_5c(hero, 0);
    // 走查族臂维持结构化拒（体在档、结构未集成）。
    for ut in [5i32, 0xb, 0x15] {
        assert!(
            core.try_call("IsUnitType", &[i(hero), i(ut)]).is_err(),
            "case {ut} 应拒"
        );
    }
}

// ===== 13) 事件源读侧三 native（E-0269 补记七 字节直读） =====

#[test]
fn event_source_reader_trio() {
    let mut core = TickExecCore::new();
    // GetTriggerPlayer：空槽=0（改锚 2026-12-06，依据=E-0211 增补Z-2 §F6.gettp2
    // 真字节：FUN_6f26b670(vm,3) 槽 3 读顶、计数 0 分支返 0——旧注「缺席=结构化拒」
    // 作废）；注入=读回（F6.gettp 读顶）。
    assert_eq!(
        ret(core.try_call("GetTriggerPlayer", &[]).unwrap()),
        0,
        "空槽读顶返 0（Z-2§5 F6.gettp2）"
    );
    core.set_ctx_slot3(0x3000_0002);
    assert_eq!(
        ret(core.try_call("GetTriggerPlayer", &[]).unwrap()),
        0x3000_0002
    );
    // GetDyingUnit：死亡双桶 {0x80214,0x80235} 匹配→源；否则 0。
    assert_eq!(ret(core.try_call("GetDyingUnit", &[]).unwrap()), 0);
    core.set_event_ctx(0x80214, 0x8000_1111_u32 as i32);
    assert_eq!(
        ret(core.try_call("GetDyingUnit", &[]).unwrap()),
        0x8000_1111_u32 as i32
    );
    core.set_event_ctx(0x80235, 0x8000_2222_u32 as i32);
    assert_eq!(
        ret(core.try_call("GetDyingUnit", &[]).unwrap()),
        0x8000_2222_u32 as i32
    );
    core.set_event_ctx(0x80222, 0x8000_3333_u32 as i32);
    assert_eq!(
        ret(core.try_call("GetDyingUnit", &[]).unwrap()),
        0,
        "非死亡键"
    );
    // GetKillingUnit：死亡双桶键＋ctx killer 句柄（E-0318 R444/R447）→句柄，
    // 无 killer／无效句柄／非死亡键→0（非拒）。
    core.set_event_ctx(0x80214, 0x8000_1111_u32 as i32);
    core.set_event_ctx_killer(Some(0x8000_4444_u32 as i32));
    assert_eq!(
        ret(core.try_call("GetKillingUnit", &[]).unwrap()),
        0x8000_4444_u32 as i32
    );
    core.set_event_ctx(0x80235, 0x8000_2222_u32 as i32);
    assert_eq!(
        ret(core.try_call("GetKillingUnit", &[]).unwrap()),
        0x8000_4444_u32 as i32,
        "0x80235 死亡键同读 killer"
    );
    core.set_event_ctx_killer(None);
    assert_eq!(
        ret(core.try_call("GetKillingUnit", &[]).unwrap()),
        0,
        "无 killer→0 非拒"
    );
    core.set_event_ctx_killer(Some(0));
    assert_eq!(
        ret(core.try_call("GetKillingUnit", &[]).unwrap()),
        0,
        "无效 killer→0"
    );
    core.set_event_ctx_killer(Some(0x8000_4444_u32 as i32));
    core.set_event_ctx(0x80222, 0x8000_3333_u32 as i32);
    assert_eq!(
        ret(core.try_call("GetKillingUnit", &[]).unwrap()),
        0,
        "非死亡键→0"
    );
}

// ===== 14) 构造双读+GetPlayerName 门（E-0269 补记八 字节直读） =====

#[test]
fn construction_readers_and_player_name_gate() {
    let mut core = TickExecCore::new();
    // 缺席键→0。
    assert_eq!(
        ret(core.try_call("GetConstructingStructure", &[]).unwrap()),
        0
    );
    assert_eq!(ret(core.try_call("GetCancelledStructure", &[]).unwrap()), 0);
    // 构造键 0x8021a→GetConstructingStructure=源、GetCancelledStructure=0。
    core.set_event_ctx(0x8021a, 0x8000_4444_u32 as i32);
    assert_eq!(
        ret(core.try_call("GetConstructingStructure", &[]).unwrap()),
        0x8000_4444_u32 as i32
    );
    assert_eq!(ret(core.try_call("GetCancelledStructure", &[]).unwrap()), 0);
    // 取消键 0x8021b/0x80240→GetCancelledStructure=源。
    core.set_event_ctx(0x8021b, 0x8000_5555_u32 as i32);
    assert_eq!(
        ret(core.try_call("GetConstructingStructure", &[]).unwrap()),
        0
    );
    assert_eq!(
        ret(core.try_call("GetCancelledStructure", &[]).unwrap()),
        0x8000_5555_u32 as i32
    );
    core.set_event_ctx(0x80240, 0x8000_6666_u32 as i32);
    assert_eq!(
        ret(core.try_call("GetCancelledStructure", &[]).unwrap()),
        0x8000_6666_u32 as i32
    );
    // E-0269 补记八：域外→0。域内按 E-0327 A5 已接入的名字槽验证读写。
    assert_eq!(
        ret(core.try_call("GetPlayerName", &[i(0x1234_5678)]).unwrap()),
        0
    );
    core.set_literal_strings(&[String::new(), "Arthas".to_string()]);
    let player = i(0x3000_0000);
    let name = Slot {
        kind: war3::jass::slot_kind::STRING,
        value: 1,
    };
    core.try_call("SetPlayerName", &[player, name]).unwrap();
    let got = core.try_call("GetPlayerName", &[player]).unwrap();
    assert_eq!((got.kind, got.value), (name.kind, name.value));
    assert_eq!(
        core.player_trig_geom().players.slot_or_default(0).name,
        "Arthas"
    );
    core.try_call("SetPlayerName", &[player, Slot { value: 0, ..name }])
        .unwrap();
    assert_eq!(ret(core.try_call("GetPlayerName", &[player]).unwrap()), 0);
    assert!(core
        .player_trig_geom()
        .players
        .slot_or_default(0)
        .name
        .is_empty());
}

// ===== 15) Force 族补臂（E-0269 补记九：ForceClear/OfPlayer/ForForce） =====

#[test]
fn force_family_arms_e0269i() {
    let mut src = "type group extends handle
type boolexpr extends handle
type unit extends handle
type player extends handle
type force extends handle
globals
    integer g_count = 0
    integer g_first = 0
endglobals
function cb takes nothing returns nothing
    set g_count = g_count + 1
    if g_count == 1 then
        set g_first = GetHandleId(GetEnumPlayer())
    endif
endfunction
function forcerun takes nothing returns nothing
    local force f = CreateForce()
    call ForceAddPlayer(f, Player(0))
    call ForceAddPlayer(f, Player(1))
    call ForceAddPlayer(f, Player(2))
    call ForceClear(f)
    call ForceAddPlayer(f, Player(1))
    call ForForce(f, function cb)
endfunction
"
    .to_string();
    let _ = &mut src;
    // 桥级直驱（脚本面经 compile；此处直注 force+计划驱动）。
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    let out = compile_unit(
        &[SourceFile {
            name: "t.j",
            text: &src,
        }],
        &opts,
    )
    .unwrap();
    assert!(out.unsupported.is_empty(), "{:?}", out.unsupported);
    let asm = assemble(&out);
    let program = asm.program();
    let mut domain = boot_domain(&program);
    // 预置玩家 0/1/2 名下单位各一（owner 过滤锚）。
    let c0 = ret(domain
        .core
        .try_call(
            "CreateUnit",
            &[i(0x3000_0000), i(U_ID), r(0.0), r(0.0), r(0.0)],
        )
        .unwrap());
    let _ = ret(domain
        .core
        .try_call(
            "CreateUnit",
            &[i(0x3000_0001), i(U_ID), r(0.0), r(0.0), r(0.0)],
        )
        .unwrap());
    run_fn(&mut domain, &program, "forcerun");
    // 掩码断言：ForceClear 后唯槽 1（clear→add(1)）。
    let planned: Vec<i32> = domain
        .core
        .trigger_journal()
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::ForGroupPlanned { members, .. } => Some(*members),
            _ => None,
        })
        .collect();
    assert_eq!(planned, vec![1], "ForceClear 清零后唯槽 1");
    assert!(domain.drive_forforce(&program).is_empty());
    assert_eq!(domain.global("g_count").unwrap().value, 1);
    // GetEnumPlayer=成员玩家句柄（槽 11）。
    assert_eq!(
        domain.global("g_first").unwrap().value,
        0x3000_0001_u32 as i32
    );
    let _ = c0;
}

// ===== 16) PauseTimer 到期抑制（E-0269 补记十：核体在档+产品接线） =====

#[test]
fn pause_timer_suppresses_handler_fire() {
    // 变体 A（对照）：TimerStart 0.05s→泵 0.03/0.06→handler fire（全局写）。
    let src = "\
type timer extends handle
globals
    timer g_t = null
    integer g_fired = 0
endglobals
function cb takes nothing returns nothing
    set g_fired = g_fired + 1
endfunction
function arm takes nothing returns nothing
    set g_t = CreateTimer()
    call TimerStart(g_t, 0.05, false, function cb)
endfunction
function pauseit takes nothing returns nothing
    call PauseTimer(g_t)
endfunction
";
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    // A：不暂停→fire。
    {
        let out = compile_unit(
            &[SourceFile {
                name: "t.j",
                text: &src,
            }],
            &opts,
        )
        .unwrap();
        assert!(out.unsupported.is_empty(), "{:?}", out.unsupported);
        let asm = assemble(&out);
        let program = asm.program();
        let mut domain = boot_domain(&program);
        run_fn(&mut domain, &program, "arm");
        let _ = domain.on_game_tick(&program, true, false, 0.03);
        let r = domain.on_game_tick(&program, true, false, 0.06);
        let fired = r.fires.iter().any(|f| !f.action_runs.is_empty());
        assert!(fired, "对照变体应 fire");
        assert_eq!(domain.global("g_fired").unwrap().value, 1);
    }
    // B：PauseTimer 到期前→handler 抑制（paused 旗——观察面=零 fire 零执行）。
    {
        let out = compile_unit(
            &[SourceFile {
                name: "t.j",
                text: &src,
            }],
            &opts,
        )
        .unwrap();
        let asm = assemble(&out);
        let program = asm.program();
        let mut domain = boot_domain(&program);
        run_fn(&mut domain, &program, "arm");
        run_fn(&mut domain, &program, "pauseit");
        let _ = domain.on_game_tick(&program, true, false, 0.03);
        let r = domain.on_game_tick(&program, true, false, 0.06);
        let executed = r.fires.iter().any(|f| !f.action_runs.is_empty());
        assert!(!executed, "暂停后 handler 不得执行");
        assert_eq!(domain.global("g_fired").unwrap().value, 0);
    }
}

// ===== 17) ForGroup 回调边界：回调内销毁/嵌套计划/槽恢复+无效句柄 =====

/// 回调内 `DestroyGroup(外层组)`：快照收集 FUN_6f275d90 在 ForGroup 计划
/// 时已拷贝成员链——引擎快照语义，迭代不受销毁影响，两成员必跑。
/// 嵌套 ForGroup：计划入队尾，外层计划排空后由宿主循环续排（
/// **实现注记**：引擎 native 内同步驱动嵌套，本产品因回调需宿主 program
/// 帧不可重入而延后——嵌套回调相对外层回调余下语句的时序差异沿留）。
#[test]
fn forgroup_callback_edges_nested_destroy_slot_restore() {
    let src = "\ntype group extends handle
type unit extends handle
globals
    integer g_outer = 0
    integer g_inner = 0
    integer g_after = 0
    group g_out = null
endglobals
function inner_cb takes nothing returns nothing
    set g_inner = g_inner + 1
endfunction
function outer_cb takes nothing returns nothing
    local group inner
    set g_outer = g_outer + 1
    call DestroyGroup(g_out)
    set inner = CreateGroup()
    call GroupEnumUnitsInRange(inner, 0.0, 0.0, 10.0, null)
    call ForGroup(inner, function inner_cb)
    set g_after = GetHandleId(GetEnumUnit())
    call DestroyGroup(inner)
endfunction
function nestedrun takes nothing returns nothing
    set g_out = CreateGroup()
    call GroupEnumUnitsInRange(g_out, 0.0, 0.0, 500.0, null)
    call ForGroup(g_out, function outer_cb)
endfunction
";
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    let out = compile_unit(
        &[SourceFile {
            name: "t.j",
            text: src,
        }],
        &opts,
    )
    .unwrap();
    assert!(out.unsupported.is_empty(), "{:?}", out.unsupported);
    let asm = assemble(&out);
    let program = asm.program();
    let mut domain = boot_domain(&program);
    let u0 = ret(domain
        .core
        .try_call(
            "CreateUnit",
            &[i(PLAYER_BASE), i(U_ID), r(0.0), r(0.0), r(0.0)],
        )
        .unwrap());
    let u1 = ret(domain
        .core
        .try_call(
            "CreateUnit",
            &[i(PLAYER_BASE), i(U_ID), r(1.0), r(0.0), r(0.0)],
        )
        .unwrap());
    let _far = ret(domain
        .core
        .try_call(
            "CreateUnit",
            &[i(PLAYER_BASE), i(U_ID), r(3000.0), r(0.0), r(0.0)],
        )
        .unwrap());
    run_fn(&mut domain, &program, "nestedrun");
    // 排空前=仅外层计划（嵌套 ForGroup 在回调内被调，排空时才登记）。
    let runs = domain.drive_forgroup(&program);
    assert_eq!(runs.len(), 6, "外层 2+内层 2+2");
    // 计划：外层 1+回内各 1（外成员两跳各排一内层计划）——入队尾。
    let planned: Vec<(i32, i32)> = domain
        .core
        .trigger_journal()
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::ForGroupPlanned { group, members, .. } => Some((*group, *members)),
            _ => None,
        })
        .collect();
    assert_eq!(planned.len(), 3, "外层+两内层计划");
    assert_eq!(planned[0].1, 2, "外层快照=圈内两员");
    assert_eq!((planned[1].1, planned[2].1), (2, 2), "内层各两员");
    // 销毁不影响快照：外层回调两跳全跑（第二跳 DestroyGroup 已 miss）。
    assert_eq!(domain.global("g_outer").unwrap().value, 2);
    assert_eq!(domain.global("g_inner").unwrap().value, 4);
    // 排空序=外层成员先于嵌套计划（入队尾）——成员序钉值。
    let seq: Vec<(i32, i32)> = runs.iter().map(|r| (r.group, r.member)).collect();
    assert_eq!((seq[0].1, seq[1].1), (u0, u1), "外层成员按句柄升序先跑");
    assert!(
        seq[2..].iter().all(|(g, _)| *g != planned[0].0),
        "嵌套计划在后"
    );
    // 槽 10 恢复：排空后弹出；外层回调余下语句读 GetEnumUnit 面保持外层
    // 成员（嵌套延后执行，回调内不串槽）——末跳外层成员=u1。
    assert_eq!(
        domain.global("g_after").unwrap().value,
        u1,
        "回调内槽 10 保持外层"
    );
    assert_eq!(domain.core.ctx_slot10(), None, "排空后槽 10 已弹");
}

/// 无效句柄：组门/force 门 miss 一律静默（FUN_6f1cfb10/FUN_6f1cf750
/// miss→静默，E-0253/E-0269 体级），不压槽不建计划不 panic。
#[test]
fn forgroup_invalid_handles_silent() {
    let mut core = TickExecCore::new();
    let bad = 0x7fff_0001;
    core.try_call("ForGroup", &[i(bad), i(0)])
        .expect("组门 miss 静默");
    core.try_call(
        "GroupEnumUnitsInRange",
        &[i(bad), r(0.0), r(0.0), r(100.0), i(0)],
    )
    .expect("组门 miss 静默");
    core.try_call("DestroyGroup", &[i(bad)])
        .expect("回收 miss 静默");
    let g = ret(core.try_call("CreateGroup", &[]).expect("在档"));
    core.try_call("ForForce", &[i(g), i(0)])
        .expect("force 门 miss 静默");
    assert_eq!(core.ctx_slot10(), None, "无效组不压槽 10");
    assert_eq!(core.ctx_slot11(), None, "无效 force 不压槽 11");
    // 空组成员计划=登记零跑（members=0）。
    core.try_call("ForGroup", &[i(g), i(0)]).expect("空组在档");
    let planned: Vec<i32> = core
        .trigger_journal()
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::ForGroupPlanned { members, .. } => Some(*members),
            _ => None,
        })
        .collect();
    assert_eq!(planned, vec![0], "空组计划 members=0");
}
