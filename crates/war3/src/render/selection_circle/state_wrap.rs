//! 态值包装 `FUN_6f6a0b10(unit, a, b)` 调用序（E-0264 增补节 ⑤；执行台 §5 调用序逐项）与 CUnit vt+0x88
//! 包装 `FUN_6f653150`（＝态值包装＋`FUN_6f67a100(unit,-1)`——尾调为三圈重定标非释放，
//! 增补四 B 定谳）。
//!
//! `FUN_6f6a0b10`（`esi=unit`）：`a==0` 全跳；`b≠0`→`vt+0x98(unit)`；`vt+0x64(unit, 0x6f765130)`（cdecl，
//! 实参留栈）→`FUN_6f187220([unit+0x28], 链值)`→`FUN_6f35a2f0`→`FUN_6f6a7730`→`FUN_6f6a7760`→
//! `FUN_6f6a7700`（三体调用前**不重置 ecx**——this＝`FUN_6f35a2f0` 返回时的 ecx 留存值）→
//! `FUN_6f33def0([unit+0x28], a, 6 累积栈参)`→`vt+0x64(unit, movzx byte[unit+0x24])`→
//! `FUN_6f6a1200(unit, 链值)`→`vt+0x8c(unit, 4, 0, 0)`（st0 弹掉）→`FUN_6f1870f0([unit+0x28], 5)`。
//!
//! 七跳链与 E-0279 增补⑤ 死亡音链（[`crate::soundinfo::death_sound`]）同址；vt+0x8c 真态设体
//! `FUN_6f67bb90` 的转录在 [`crate::world_runtime::unit_anim`]（`UnitAnim::slot_8c`），本模块只锚地址。

/// 态值包装（FUN_6f6a0b10）。
pub const FN_STATE_WRAP: u32 = 0x6f6a_0b10;
/// CUnit vt+0x88 包装（FUN_6f653150——E-0279 增补⑤ 死亡音发射入口）。
pub const FN_VT88_WRAPPER: u32 = 0x6f65_3150;
/// vt+0x8c 真态设体（FUN_6f67bb90：态值域 `unit+0x2e0`）。
pub const FN_STATE_SETTER: u32 = 0x6f67_bb90;
/// 真态设体的通知体（FUN_6f6a0ae0(unit,&[unit+0x2e0],[unit+0x2d8],b)）。
pub const FN_STATE_NOTIFY: u32 = 0x6f6a_0ae0;
/// vt+0x88 包装尾调（FUN_6f67a100：三圈**重定标**非释放——E-0264 增补四 B 定谳；
/// 标识符沿旧名）。
pub const FN_WRAP_TAIL: u32 = 0x6f67_a100;
/// 包装内五体链＋六栈参漏斗（出现序）。
pub const WRAP_CHAIN: [u32; 6] = [
    0x6f18_7220,
    0x6f35_a2f0,
    0x6f6a_7730,
    0x6f6a_7760,
    0x6f6a_7700,
    0x6f33_def0,
];
/// 单位步进体（FUN_6f6a1200）。
pub const FN_UNIT_STEP: u32 = 0x6f6a_1200;
/// 末调（FUN_6f1870f0：edx=5）。
pub const FN_NOTIFY_TAIL: u32 = 0x6f18_70f0;

/// `[unit+0x28]` 容器。
pub const UNIT_FIELD_CONTAINER: u32 = 0x28;
/// `[unit+0x24]` 字节（第二读 `vt+0x64` 实参，零扩展）。
pub const UNIT_FIELD_BYTE_24: u32 = 0x24;
/// `[unit+0x2d8]` 标签计数（真态设体第三实参）。
pub const UNIT_FIELD_TAG_COUNT: u32 = 0x2d8;
/// `[unit+0x2e0]` 态值（真态设体写入位）。
pub const UNIT_FIELD_STATE_TAG: u32 = 0x2e0;

/// 首读 `vt+0x64` 实参（`push 0x6f765130`）。
pub const VT64_ARG_FIRST: u32 = 0x6f76_5130;
/// CUnit vt 槽：`vt+0x64`。
pub const SLOT_VT64: u32 = 0x64;
/// CUnit vt 槽：`vt+0x88`（态值包装）。
pub const SLOT_VT88: u32 = 0x88;
/// CUnit vt 槽：`vt+0x8c`（真态设体）。
pub const SLOT_VT8C: u32 = 0x8c;
/// CUnit vt 槽：`vt+0x98`。
pub const SLOT_VT98: u32 = 0x98;
/// `vt+0x8c` 的态标签实参（`push 4`）。
pub const WRAP_STATE_TAG: u32 = 4;
/// 末调 edx（`mov edx,5`）。
pub const WRAP_NOTIFY_EDX: u32 = 5;
/// vt+0x88 包装尾调实参（`push -1`）。
pub const WRAP_FREE_ARG: i32 = -1;

/// 调用点寄存器留存（仅 ecx——thiscall 的 this 与被调体留存值的穿线面）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CallRegs {
    /// 调用时的 ecx。
    pub ecx: u32,
}

/// 包装读到的单位字段（显式供给）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StateWrapUnit {
    /// `[unit+0x28]`。
    pub container: u32,
    /// `byte [unit+0x24]`。
    pub byte_24: u8,
}

/// 包装的被调面（`regs.ecx`＝调用时的 this；被调体可改写 ecx 以表达其留存值）。
pub trait StateWrapIo {
    /// `vt+0x98(unit)`。
    fn vt98(&mut self, regs: &mut CallRegs, unit: u32) -> u32;
    /// `vt+0x64(unit, arg)`（cdecl：实参留栈，由后续六栈参漏斗／单位步进体回收）。
    fn vt64(&mut self, regs: &mut CallRegs, unit: u32, arg: u32) -> u32;
    /// `FUN_6f187220(this=[unit+0x28], 链值)`。
    fn f187220(&mut self, regs: &mut CallRegs, r1: u32) -> u32;
    /// `FUN_6f35a2f0(this=前体返回值)`。
    fn f35a2f0(&mut self, regs: &mut CallRegs) -> u32;
    /// `FUN_6f6a7730(链值)`（this＝ecx 留存值）。
    fn f6a7730(&mut self, regs: &mut CallRegs, arg: u32) -> u32;
    /// `FUN_6f6a7760(链值)`。
    fn f6a7760(&mut self, regs: &mut CallRegs, arg: u32) -> u32;
    /// `FUN_6f6a7700(链值)`。
    fn f6a7700(&mut self, regs: &mut CallRegs, arg: u32) -> u32;
    /// `FUN_6f33def0(this=[unit+0x28], edx=a, 6 栈参)`（`ret 0x18`）。
    fn f33def0(&mut self, regs: &mut CallRegs, edx: u32, stack: [u32; 6]) -> u32;
    /// `FUN_6f6a1200(this=unit, 2 栈参)`（`ret 8`）。
    fn f6a1200(&mut self, regs: &mut CallRegs, stack: [u32; 2]) -> u32;
    /// `vt+0x8c(unit, a, b, c)`（thiscall；返回 st0——包装内 `fstp st(0)` 弹掉）。
    fn vt8c(&mut self, regs: &mut CallRegs, unit: u32, a: u32, b: u32, c: u32) -> f32;
    /// `FUN_6f1870f0(this=[unit+0x28], edx)`。
    fn f1870f0(&mut self, regs: &mut CallRegs, edx: u32) -> u32;
    /// `FUN_6f67a100(unit, arg)`（vt+0x88 包装尾调；三圈重定标，非释放——增补四 B）。
    fn circle_free(&mut self, regs: &mut CallRegs, unit: u32, arg: i32);
}

/// 态值包装 `FUN_6f6a0b10(unit, a, b)`。
pub fn state_wrap(unit: u32, u: &StateWrapUnit, a: u32, b: u32, io: &mut impl StateWrapIo) {
    // 6f6a0b13 cmp [ebp+8],0；6f6a0b1a je → a=0 全跳
    if a == 0 {
        return;
    }
    let mut regs = CallRegs { ecx: unit };
    // 6f6a0b1c cmp [ebp+0xc],0；6f6a0b24 call [eax+0x98]
    if b != 0 {
        io.vt98(&mut regs, unit);
    }
    // 6f6a0b2e push 0x6f765130；6f6a0b33 call [eax+0x64]
    let r1 = io.vt64(&mut regs, unit, VT64_ARG_FIRST);
    // 6f6a0b36 mov ecx,[esi+0x28]；6f6a0b39 push eax；6f6a0b3a call 0x6f187220
    regs.ecx = u.container;
    let r2 = io.f187220(&mut regs, r1);
    // 6f6a0b3f mov ecx,eax；6f6a0b41 call 0x6f35a2f0
    regs.ecx = r2;
    let r3 = io.f35a2f0(&mut regs);
    // 6f6a0b46/4c/52 push eax；6f6a0b47/4d/53 call（本体不重置 ecx）
    let r4 = io.f6a7730(&mut regs, r3);
    let r5 = io.f6a7760(&mut regs, r4);
    let r6 = io.f6a7700(&mut regs, r5);
    // 6f6a0b58 mov edx,[ebp+8]；6f6a0b5b mov ecx,[esi+0x28]；6f6a0b5e push eax；6f6a0b5f call 0x6f33def0
    regs.ecx = u.container;
    io.f33def0(&mut regs, a, [r6, r5, r4, r3, r1, VT64_ARG_FIRST]);
    // 6f6a0b64 movzx eax,byte [esi+0x24]；6f6a0b6a push eax；6f6a0b6d call [eax+0x64]
    let byte_24 = u32::from(u.byte_24);
    let r7 = io.vt64(&mut regs, unit, byte_24);
    // 6f6a0b70 push eax；6f6a0b71 mov ecx,esi；6f6a0b73 call 0x6f6a1200
    regs.ecx = unit;
    io.f6a1200(&mut regs, [r7, byte_24]);
    // 6f6a0b7c/7e/80 push 0/0/4；6f6a0b88 call eax（vt+0x8c）；6f6a0b92 fstp st(0)
    let _ = io.vt8c(&mut regs, unit, WRAP_STATE_TAG, 0, 0);
    // 6f6a0b8a mov ecx,[esi+0x28]；6f6a0b8d mov edx,5；6f6a0b94 call 0x6f1870f0
    regs.ecx = u.container;
    io.f1870f0(&mut regs, WRAP_NOTIFY_EDX);
}

/// CUnit vt+0x88 包装 `FUN_6f653150(unit, a, b)`＝态值包装＋`FUN_6f67a100(unit,-1)`。
pub fn slot88(unit: u32, u: &StateWrapUnit, a: u32, b: u32, io: &mut impl StateWrapIo) {
    // 6f653154/6f653159 push b/a；6f65315c call 0x6f6a0b10
    state_wrap(unit, u, a, b, io);
    // 6f653161 push -1；6f653163 mov ecx,esi；6f653165 call 0x6f67a100
    let mut regs = CallRegs { ecx: unit };
    io.circle_free(&mut regs, unit, WRAP_FREE_ARG);
}
