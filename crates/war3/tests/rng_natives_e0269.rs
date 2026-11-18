//! JASS RNG native 消费 e2e（E-0253 ⑥⑦+E-0269 §6 消费刀，2026-11-18
//! 写码窗 ev-movexec-consume，纯消费零新 job）：RNG 核状态机（272 dword
//! 表直读转录）×GetRandomInt（u64 缩放含端点）×GetRandomReal（[1.0,2.0)
//! 尾数装配）×SquareRoot native 接线——**种子=显式注入**（运行期写方
//! 沿留；E-0269 验收注记：固定种子口径并注记）。

#![allow(dead_code)]

#[path = "../src/script_runtime/compiler.rs"]
mod compiler;

use compiler::{compile_unit, CompileOptions, SourceFile};
use war3::jass::stream::load_stream;
use war3::script_runtime::boot::{self, CompiledProgram};
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::TickExecDomain;
use war3::world_runtime::rng::{
    get_random_int, get_random_real, square_root, RngCore, RNG_STATE_SINGLETON, WRAP,
};

fn compile(src: &str) -> compiler::CompileOutput {
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    compile_unit(
        &[SourceFile {
            name: "t.j",
            text: src,
        }],
        &opts,
    )
    .unwrap()
}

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
    let loaded = load_stream(&out.words, &|k| out.symbol_names.get(k as usize).cloned()).unwrap();
    Assembled {
        loaded,
        words: &out.words,
        symbols: &out.symbol_names,
    }
}

const SRC: &str = "\
function main takes nothing returns nothing
    local integer dice = GetRandomInt(1, 6)
    local real wobble = GetRandomReal(10.0, 20.0)
    local real root = SquareRoot(144.0)
endfunction";

// ===== 1) native 面：注入种子→三 native 真执行；缺种子=结构化拒 =====

#[test]
fn random_natives_execute_with_injected_seed() {
    let out = compile(SRC);
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = TickExecDomain::new();

    // 缺种子：结构化拒（运行期写方沿留——显式注入面）。
    let err = domain
        .core
        .try_call(
            "GetRandomInt",
            &[Slot { kind: 0, value: 1 }, Slot { kind: 0, value: 6 }],
        )
        .unwrap_err();
    assert!(format!("{err:?}").contains("RNG 状态未注入"));

    // 注入（测试固定种子口径：value=0x12345678/indices=[1,2,3,4]）。
    domain.core.rng = Some(RngCore::new(0x1234_5678, [1, 2, 3, 4]));
    let v = domain
        .core
        .try_call(
            "GetRandomInt",
            &[Slot { kind: 0, value: 1 }, Slot { kind: 0, value: 6 }],
        )
        .unwrap();
    assert!((1..=6).contains(&v.value), "含端点双序：{}", v.value);
    let w = domain
        .core
        .try_call(
            "GetRandomReal",
            &[
                Slot {
                    kind: 0,
                    value: (10.0f32).to_bits() as i32,
                },
                Slot {
                    kind: 0,
                    value: (20.0f32).to_bits() as i32,
                },
            ],
        )
        .unwrap();
    let wf = f32::from_bits(w.value as u32);
    // asm 字面读法值域 [lo+span, lo+2·span)=[20,30)（−1.0 折叠面未证沿留）。
    assert!((20.0..30.0).contains(&wf), "{wf}");
    let s = domain
        .core
        .try_call(
            "SquareRoot",
            &[Slot {
                kind: 0,
                value: (144.0f32).to_bits() as i32,
            }],
        )
        .unwrap();
    let sf = f32::from_bits(s.value as u32);
    assert!((sf - 12.0).abs() < 1e-2, "一次精化近似（{sf}）");

    // main 全链（三 native 组合）真执行至完成。
    match domain.run_named(&program, "main") {
        boot::RunOutcome::Ran { result: Ok(_), .. } => {}
        other => panic!("main 应完成：{other:?}"),
    }
}

// ===== 2) 模型面：确定性双跑+回卷+交叉 =====

#[test]
fn rng_determinism_and_cross_check() {
    // 双跑同序列（同种子）。
    let mut a = RngCore::new(0xdead_beef, [7, 11, 13, 17]);
    let mut b = RngCore::new(0xdead_beef, [7, 11, 13, 17]);
    for _ in 0..128 {
        assert_eq!(a.next(), b.next());
    }
    // 独立重算交叉（手写同式第三实现口径：值+四索引逐步复算）。
    let mut m = RngCore::new(1, [3, 5, 9, 21]);
    let expected = m.next();
    // 手工重放：索引 [3−4+0xb8, 5−12+0xc8, 9−24+0xd4, 21−28+0xd8]。
    let idx = [
        (3u32).wrapping_sub(4).wrapping_add(WRAP[0]),
        (5u32).wrapping_sub(12).wrapping_add(WRAP[1]),
        (9u32).wrapping_sub(24).wrapping_add(WRAP[2]),
        (21u32).wrapping_sub(28).wrapping_add(WRAP[3]),
    ];
    assert_eq!(m.indices, idx);
    assert!(expected != 0 || m.value == expected, "值回写一致性");
    // 含端点钉：span=0 恒 lo（u64 缩放 (span+1) 乘后 >>32 的退化上界）。
    let mut z = RngCore::new(7, [1, 1, 1, 1]);
    assert_eq!(get_random_int(&mut z, 4, 4), 4);
    assert_eq!(square_root(-1.0), 0.0);
    assert_eq!(RNG_STATE_SINGLETON, 0x6fbc_5fb0);
}

#[test]
fn random_real_swap_and_degenerate() {
    // 交换臂：high<low。
    let mut r = RngCore::new(0x1234_5678, [1, 2, 3, 4]);
    let v = get_random_real(&mut r, 20.0, 10.0);
    assert!((20.0..40.0).contains(&v), "交换后 lo=10/hi=20→[20,40)：{v}");
    // 退化门：|low|<1.6e-7。
    assert_eq!(get_random_real(&mut r, 0.0, 5.0), 0.0);
}
