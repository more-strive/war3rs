//! (f) ⑤ 态值包装 `FUN_6f6a0b10(unit, a, b)` 调用序（执行台 §5）＋CUnit vt 槽位勘误
//! （`FUN_6f653150` 实占 vt+0x88＝态值包装＋`FUN_6f67a100(unit,-1)`；vt+0x8c＝真态设体
//! `FUN_6f67bb90`，态值域 `unit+0x2e0`）。
//!
//! 预期来源：探针 `sec_state` 的期望序 `want` 表（零值亦全量比对——执行台比对时剔零，零实参由
//! 字节门 `push 0/push 0/push 4` 锁）、替身返回值表（`v64`/`v98`/`v8c` 与 `mk(name, argc, ret)` 八体）、
//! `u+0x24`/`u+0x28` 写值与 `A`；emu §5 两行式句；详情档 ⑤ 句。

use super::support::*;
use war3::render::selection_circle::state_wrap::{
    self as sw, CallRegs, StateWrapIo, StateWrapUnit,
};
use war3::soundinfo::death_sound;

/// 替身记序（探针同纪律：`mk` 体记 `(名, ecx, 前 argc 个栈参)`；`v64` 记实参；`v8c` 记三实参）。
#[derive(Default)]
struct WrapMock {
    log: Vec<(String, Vec<u32>)>,
    mk: Vec<(u32, String, usize, u32)>,
    v64_ret: u32,
}

impl WrapMock {
    fn mk_call(&mut self, name: &str, regs: &CallRegs, stack: &[u32]) -> u32 {
        let (argc, ret) = self
            .mk
            .iter()
            .find(|(_, n, _, _)| n == name)
            .map(|(_, _, argc, ret)| (*argc, *ret))
            .unwrap_or_else(|| panic!("探针无 `{name}` 替身"));
        let mut vals = vec![regs.ecx];
        vals.extend_from_slice(&stack[..argc]);
        self.log.push((name.to_string(), vals));
        ret
    }
}

/// 探针 `sec_state` rig 常量：`(u+0x24 字节值, a, v64 替身返回值, 八体替身表)`。
fn rig(src: &str) -> (u8, u32, u32, Vec<(u32, String, usize, u32)>) {
    let mk = mk_table(src);
    assert_eq!(mk.len(), 8, "探针八体替身：{mk:?}");
    (
        hex_after(src, "rig.w32(u + 0x24, ") as u8,
        hex_after(src, "A = "),
        hex_after(src, "(\"v64\", m.r32(ab))), ("),
        mk,
    )
}

fn mock(src: &str) -> WrapMock {
    let (_, _, v64_ret, mk) = rig(src);
    WrapMock {
        mk,
        v64_ret,
        ..Default::default()
    }
}

fn unit_of(src: &str) -> (StateWrapUnit, u32) {
    let (byte_24, a, _, _) = rig(src);
    (
        StateWrapUnit {
            container: CONT,
            byte_24,
        },
        a,
    )
}

impl StateWrapIo for WrapMock {
    fn vt98(&mut self, _regs: &mut CallRegs, _unit: u32) -> u32 {
        self.log.push(("v98".to_string(), Vec::new()));
        0
    }

    fn vt64(&mut self, _regs: &mut CallRegs, _unit: u32, arg: u32) -> u32 {
        self.log.push(("v64".to_string(), vec![arg]));
        self.v64_ret
    }

    fn f187220(&mut self, regs: &mut CallRegs, r1: u32) -> u32 {
        self.mk_call("187220", regs, &[r1])
    }

    fn f35a2f0(&mut self, regs: &mut CallRegs) -> u32 {
        self.mk_call("35a2f0", regs, &[])
    }

    fn f6a7730(&mut self, regs: &mut CallRegs, arg: u32) -> u32 {
        self.mk_call("6a7730", regs, &[arg])
    }

    fn f6a7760(&mut self, regs: &mut CallRegs, arg: u32) -> u32 {
        self.mk_call("6a7760", regs, &[arg])
    }

    fn f6a7700(&mut self, regs: &mut CallRegs, arg: u32) -> u32 {
        self.mk_call("6a7700", regs, &[arg])
    }

    fn f33def0(&mut self, regs: &mut CallRegs, _edx: u32, stack: [u32; 6]) -> u32 {
        self.mk_call("33def0", regs, &stack)
    }

    fn f6a1200(&mut self, regs: &mut CallRegs, stack: [u32; 2]) -> u32 {
        self.mk_call("6a1200", regs, &stack)
    }

    fn vt8c(&mut self, _regs: &mut CallRegs, _unit: u32, a: u32, b: u32, c: u32) -> f32 {
        self.log.push(("v8c".to_string(), vec![a, b, c]));
        0.0
    }

    fn f1870f0(&mut self, regs: &mut CallRegs, _edx: u32) -> u32 {
        self.mk_call("1870f0", regs, &[])
    }

    fn circle_free(&mut self, _regs: &mut CallRegs, unit: u32, arg: i32) {
        self.log
            .push(("circle_free".to_string(), vec![unit, arg as u32]));
    }
}

/// 探针 `sec_state` 的期望序（符号 `cont`/`u` 代以测试常数）。
const CONT: u32 = 0x1111_0000;
const U: u32 = 0x2222_0000;

fn want_log(src: &str) -> Vec<(String, Vec<u32>)> {
    tuple_table(src, "want")
        .iter()
        .map(|t| {
            let mut it = t.iter();
            let name = it.next().unwrap().clone();
            let vals = it
                .map(|f| match f.as_str() {
                    "cont" => CONT,
                    "u" => U,
                    other => parse_int(other) as u32,
                })
                .collect();
            (name, vals)
        })
        .collect()
}

#[test]
fn state_wrap_call_order() {
    let src = probe_section(probe_emu_src(), "state");
    let want = want_log(src);
    let names: Vec<&str> = want.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        names,
        [
            "v64", "187220", "35a2f0", "6a7730", "6a7760", "6a7700", "33def0", "v64", "6a1200",
            "v8c", "1870f0",
        ]
    );
    // 探针 rig 常量：u+0x28=容器、u+0x24=字节值（与产品字段偏移对合）；a=A；v64 替身返回值。
    assert_eq!(
        all_hex_after(src, "rig.w32(u + 0x"),
        [sw::UNIT_FIELD_CONTAINER, sw::UNIT_FIELD_BYTE_24]
    );
    let (unit, a) = unit_of(src);

    // a=A, b=0：主序全量逐项（含零实参）。
    let mut m = mock(src);
    sw::state_wrap(U, &unit, a, 0, &mut m);
    assert_eq!(m.log, want);

    // a=A, b=1：先 vt+0x98，再主序。
    let mut m = mock(src);
    sw::state_wrap(U, &unit, a, 1, &mut m);
    let mut with98 = vec![("v98".to_string(), Vec::new())];
    with98.extend(want.clone());
    assert_eq!(m.log, with98);

    // a=0：全跳（a 判定先于 b）。
    let mut m = mock(src);
    sw::state_wrap(U, &unit, 0, 0, &mut m);
    assert!(m.log.is_empty());
    sw::state_wrap(U, &unit, 0, 1, &mut m);
    assert!(m.log.is_empty(), "a=0 先于 b 判定");
}

#[test]
fn slot88_wrapper_adds_circle_free() {
    // vt+0x88 包装 `FUN_6f653150`＝态值包装(a,b)＋`FUN_6f67a100(unit,-1)`（字节门 6f65315c/6f653161/6f653165）。
    let src = probe_section(probe_emu_src(), "state");
    let want = want_log(src);
    let (unit, a) = unit_of(src);
    let mut m = mock(src);
    sw::slot88(U, &unit, a, 0, &mut m);
    let mut expected = want;
    expected.push(("circle_free".to_string(), vec![U, sw::WRAP_FREE_ARG as u32]));
    assert_eq!(m.log, expected);
}

#[test]
fn state_wrap_chain_cross_checks() {
    // 与 E-0279 增补⑤ 死亡音七跳链（独立转录）逐址对合。
    assert_eq!(sw::FN_VT88_WRAPPER, death_sound::ENTRY);
    let mut chain = vec![sw::FN_STATE_WRAP];
    chain.extend(sw::WRAP_CHAIN);
    assert_eq!(chain, death_sound::CHAIN.to_vec());

    // 详情档 ⑤ 句：十六处体地址分段对合／字段偏移／三常量。前六＝槽位勘误句（653150 两见：
    // 「实占 +0x88」与旧表「+0x8c=FUN_653150」；+0x8c 真设体）＋包装句（态值包装＋圆释放尾段）
    // ＋包装体引语；中六＝链值栈参链；尾四＝步进体／通知尾段／真设体引语／通知体。
    let line = detail_line("- **⑤vt+0x8c 态值帧域映射定谳");
    let fns = fn_addrs(line);
    assert_eq!(fns.len(), 16, "{fns:#010x?}");
    assert_eq!(
        &fns[..6],
        &[
            sw::FN_VT88_WRAPPER,
            sw::FN_VT88_WRAPPER,
            sw::FN_STATE_SETTER,
            sw::FN_STATE_WRAP,
            sw::FN_WRAP_TAIL,
            sw::FN_STATE_WRAP,
        ]
    );
    assert_eq!(fns[6..12], sw::WRAP_CHAIN);
    assert_eq!(
        &fns[12..],
        &[
            sw::FN_UNIT_STEP,
            sw::FN_NOTIFY_TAIL,
            sw::FN_STATE_SETTER,
            sw::FN_STATE_NOTIFY,
        ]
    );
    assert_eq!(sw::VT64_ARG_FIRST, hex_after(line, "vt+0x64("));
    assert_eq!(sw::WRAP_STATE_TAG as i64, dec_after(line, "vt+0x8c("));
    assert_eq!(
        sw::WRAP_NOTIFY_EDX as i64,
        dec_after(line, "FUN_1870f0([u+0x28],")
    );
    assert_eq!(sw::UNIT_FIELD_CONTAINER, hex_after(line, "[u+0x"));
    assert_eq!(sw::UNIT_FIELD_BYTE_24, hex_after(line, "vt+0x64([u+0x"));
    assert_eq!(
        sw::WRAP_FREE_ARG,
        dec_after(line, "FUN_6f67a100(unit,") as i32
    );
    assert_eq!(sw::UNIT_FIELD_STATE_TAG, hex_after(line, "[unit+0x"));
    assert_eq!(sw::UNIT_FIELD_TAG_COUNT, hex_after(line, "[unit+0x2e0],"));
    assert!(line.contains("**态值域＝unit+0x2e0**"));
    // 槽位勘误句（原文三处并合）：653150 实占 CUnit vt+0x88；旧表「+0x8c=FUN_653150」标注
    // 「槽位勘误」；+0x8c＝FUN_6f67bb90（真态设体）。旧表引语用六位体名、真设体用八位体名。
    assert!(
        line.contains(&format!("实占 **CUnit vt+{:#04x}**", sw::SLOT_VT88)),
        "{line}"
    );
    assert!(line.contains(&format!(
        "「+0x{:02x}=FUN_{:06x}」槽位勘误",
        sw::SLOT_VT8C,
        sw::FN_VT88_WRAPPER & 0xff_ffff
    )));
    assert!(line.contains(&format!(
        "+0x{:02x}=FUN_{:08x} ",
        sw::SLOT_VT8C,
        sw::FN_STATE_SETTER
    )));

    // emu §5 两行式句：体地址序与「a=0→全跳」。
    let l1 = line_with(emu(), "b≠0→vt+0x98；vt+0x64(0x6f765130)→");
    let l2 = line_with(emu(), "FUN_6f33def0(容器,a,链值)→vt+0x64([u+0x24])→");
    let mut body = sw::WRAP_CHAIN.to_vec();
    body.extend([sw::FN_UNIT_STEP, sw::FN_NOTIFY_TAIL]);
    assert_eq!(fn_addrs(&format!("{l1}\n{l2}")), body);
    assert_eq!(
        fn_addrs(line_with(emu(), "§5 态值包装 ")),
        [sw::FN_STATE_WRAP]
    );
    assert!(l2.contains("a=0→全跳"));
    let pass = emu_pass("a=0 全跳；b≠0 先 vt+0x98；主序 ");
    assert!(pass.contains("v8c(4,0,0)→1870f0(容器,5)"));
}
