//! 指令流最小解释器（E-0211 增补J3 消费；FUN_6f7f1a20 臂级转录）。
//!
//! **操作数约定（逐臂对读伪码定谳）**：`word0 = op<<24 | a<<16 | b<<8 | c`，
//! `a`（引擎 `pbVar2[2]`）=目的/主槽，`b`（`pbVar2[1]`）与 `c`（`pbVar2[0]`）
//! =操作数槽——三地址形 `a = b op c`；一元与条件跳转作用于 `a` 槽。
//!
//! **只实现臂级证据闭合的 opcode**（全集见
//! `evidence/summaries/e0211j-execchain.txt` §4）：字面量装槽 0x0c
//! （`slot[a]={型=b, 值=word1}`；串型走 intern 助手未取）、槽拷贝 0x0d、
//! 布尔 and/or 0x18/0x19、相等 0x1a/0x1b（按 `kind[b]` 分派：bool=非零
//! 等价，real/串臂助手未取，**其余型=整值直比**）、序比较 0x1c..0x1f
//! （`kind[b]==4` 整比，否则浮直比——四臂无助手）、算术 0x20..0x24
//! （按 **`kind[c]`** 分派、结果型取 `kind[b]`；0x23 除数 0→**返回码 7**，
//! 0x24 模数 0→值 0 的不对称如实转录）、取负/非 0x25/0x26（a 槽原位）、
//! 返回 0x27（返回值=帧槽 0 值）、跳转 0x02/0x2b 与条件跳转 0x29/0x2a
//! （目标=装载遍 pc 表〔槽号→字下标〕）。
//!
//! **引擎 switch 无 default**：未列臂的 opcode 直落=空操作（0x04 声明域
//! 终止字、0x28 参数记录在函数入口起跑时即如此穿过）。本模块区分两类：
//! 引擎无臂→空操作（[`engine_has_arm`] 为假）；引擎有臂而本模块未转录→
//! [`VmError::UnsupportedOp`]（变量声明/读写族 0x05..0x08/0x0e/0x11、
//! 数组读写 0x10/0x12、函数引用 0x0f、实参/形参栈 0x0b/0x13/0x14、native
//! 调用 0x15、JASS 函数调用 0x16、0x17 与 real/串助手臂——符号编码 J3-①、
//! 帧/变量表模型 J3-⑥ 未决）。
//!
//! op 预算=派发条数（主环 `while 计数 < instance+0x44`；300000=引擎硬编码
//! 调用值），耗尽→返回码 [`crate::jass::EXIT_OP_LIMIT`]。帧栈模型未决
//! （J3-⑥）——单帧执行（FUN_6f7f2940 每次运行前压一帧，最小面同形）。

use crate::jass::stream::{Instr, LoadedStream, OP_END};
use crate::jass::{slot_kind, EXIT_COMPLETED, EXIT_DIV_BY_ZERO, EXIT_OP_LIMIT, FN_INTERPRETER};

/// 值槽（Instance 256×0x28B 数组元素的产品面。引擎元素三字段：+0x18
/// 已提交型〔读侧〕/+0x1c 型〔写侧，解释器先写〕/+0x20 值；FUN_6f7ec660
/// 存值时把 +0x1c 提交到 +0x18——两相写提交后二者恒等，产品以〔型, 值〕
/// 二元承载。值宽 32 位，real 以 f32 位型承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    pub kind: u8,
    pub value: i32,
}

impl Slot {
    /// real 槽取浮值（位型解释）。
    pub fn as_f32(self) -> f32 {
        f32::from_bits(self.value as u32)
    }
}

/// 解释器退出（返回码域=FUN_6f7f1a20 实测）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VmExit {
    pub code: u32,
    /// 返回值（0x27 臂=帧槽 0 值；引擎写 *out 参数）。
    pub return_value: Option<i32>,
    /// 已派发条数（op 预算对账面）。
    pub dispatched: u32,
}

/// 执行错误（非引擎返回码的产品面失败）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VmError {
    /// 引擎有臂而本模块未转录（锚=引擎函数/助手 VA；语义未取证不伪造）。
    UnsupportedOp {
        op: u8,
        anchor: u32,
        what: &'static str,
    },
    /// 跳转目标槽无 pc 表项（装载遍记录缺失——引擎侧为表内旧值，
    /// 产品面显式失败）。
    JumpTargetMissing { slot: u32 },
    /// 体内撞 0x01（装载遍终止字；解释器无该臂——引擎侧直落继续取指即
    /// 越出流界，产品面显式失败）。
    EndInStream { word: usize },
    /// pc 越出双字指令边界（流截断）。
    Truncated { word: usize },
}

/// 引擎解释器 switch 的 case 集（FUN_6f7f1a20 伪码全表）。
pub const fn engine_has_arm(op: u8) -> bool {
    matches!(op, 0x02 | 0x05..=0x08 | 0x0b..=0x27 | 0x29..=0x2b)
}

fn bool_slot(v: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(v),
    }
}

fn unsupported(op: u8, anchor: u32, what: &'static str) -> VmError {
    VmError::UnsupportedOp { op, anchor, what }
}

/// 最小解释器：单帧、槽数组、pc（字下标）。
pub struct StreamVm<'a> {
    words: &'a [u32],
    loaded: &'a LoadedStream,
    slots: Vec<Slot>,
    pc: usize,
    dispatched: u32,
}

impl<'a> StreamVm<'a> {
    /// 从函数入口起跑（FUN_6f7f2940 尾参=节点+0x18 入口的产品面；入口=
    /// 0x03 头后的声明域首字）。
    pub fn new(words: &'a [u32], loaded: &'a LoadedStream, entry_word: usize) -> Self {
        // 槽域：引擎寻址 (r+2)*0x28+{0x18,0x1c,0x20}——+2 是 Instance 数组
        // 基对齐（0x50=2*0x28），操作数值即槽下标。
        StreamVm {
            words,
            loaded,
            slots: vec![Slot { kind: 0, value: 0 }; 256],
            pc: entry_word,
            dispatched: 0,
        }
    }

    /// 预置槽（测试/装配面；装槽族未转录，外部按臂语义供给）。
    pub fn set_slot(&mut self, r: u8, kind: u8, value: i32) {
        self.slots[r as usize] = Slot { kind, value };
    }

    /// 读槽（对账面）。
    pub fn slot(&self, r: u8) -> Slot {
        self.slots[r as usize]
    }

    fn fetch(&mut self) -> Result<Instr, VmError> {
        let pair = self
            .words
            .get(self.pc..self.pc + 2)
            .and_then(|p| p.split_first().map(|(a, rest)| (*a, rest[0])));
        match pair {
            Some((w0, w1)) => {
                self.pc += 2;
                Ok(Instr::decode(w0, w1))
            }
            None => Err(VmError::Truncated { word: self.pc }),
        }
    }

    fn jump_to(&mut self, slot: u32) -> Result<(), VmError> {
        match self.loaded.jump_table.get(slot as usize).copied().flatten() {
            Some(word) => {
                self.pc = word;
                Ok(())
            }
            None => Err(VmError::JumpTargetMissing { slot }),
        }
    }

    fn exit(&self, code: u32, return_value: Option<i32>) -> VmExit {
        VmExit {
            code,
            return_value,
            dispatched: self.dispatched,
        }
    }

    /// 运行至退出（op 预算=派发条数上限，引擎 instance+0x44 同位）。
    pub fn run(&mut self, op_limit: u32) -> Result<VmExit, VmError> {
        loop {
            if self.dispatched >= op_limit {
                return Ok(self.exit(EXIT_OP_LIMIT, None));
            }
            let i = self.fetch()?;
            self.dispatched += 1;
            let (a, b, c) = (i.a as usize, i.b as usize, i.c as usize);
            let (kb, vb) = (self.slots[b].kind, self.slots[b].value);
            let (kc, vc) = (self.slots[c].kind, self.slots[c].value);
            match i.op {
                OP_END => return Err(VmError::EndInStream { word: self.pc - 2 }),
                0x0c => {
                    // 字面量装槽：slot[a] = {型=b, 值=word1}；型 6（串）走
                    // 符号解析+FUN_6f7f1540 intern（体未取）。
                    if i.b == slot_kind::STRING {
                        return Err(unsupported(
                            i.op,
                            0x6f7f_1540,
                            "串字面量 intern 臂（FUN_6f7e04a0/6f7f1540 体未取）",
                        ));
                    }
                    self.slots[a] = Slot {
                        kind: i.b,
                        value: i.imm as i32,
                    };
                }
                // 槽拷贝：三字段从 b 槽到 a 槽。
                0x0d => self.slots[a] = self.slots[b],
                // 布尔 and：双非零判定（b==0 ∨ c==0 → 0）。
                0x18 => self.slots[a] = bool_slot(vb != 0 && vc != 0),
                // 布尔 or：双零判定（b==0 ∧ c==0 → 0）。
                0x19 => self.slots[a] = bool_slot(vb != 0 || vc != 0),
                0x1a | 0x1b => {
                    // ==/!=：按 kind[b] 分派（5=FUN_6f03f960；6=串引用
                    // FUN_6f7eda90+FUN_6f050c90；8=非零等价；他=整值直比）。
                    let eq = match kb {
                        slot_kind::REAL => {
                            return Err(unsupported(
                                i.op,
                                0x6f03_f960,
                                "real 相等比较臂（FUN_6f03f960 体未取）",
                            ))
                        }
                        slot_kind::STRING => {
                            return Err(unsupported(
                                i.op,
                                0x6f05_0c90,
                                "串相等比较臂（FUN_6f7eda90/6f050c90 体未取）",
                            ))
                        }
                        slot_kind::BOOLEAN => (vb != 0) == (vc != 0),
                        _ => vb == vc,
                    };
                    self.slots[a] = bool_slot(if i.op == 0x1a { eq } else { !eq });
                }
                0x1c..=0x1f => {
                    // <=/>=/</>：kind[b]==4 整比，否则浮直比（四臂无助手；
                    // 0x1c: b<=c；0x1d: c<=b；0x1e: b<c；0x1f: c<b）。
                    let res = if kb == slot_kind::INTEGER {
                        match i.op {
                            0x1c => vb <= vc,
                            0x1d => vc <= vb,
                            0x1e => vb < vc,
                            _ => vc < vb,
                        }
                    } else {
                        let (fb, fc) = (f32::from_bits(vb as u32), f32::from_bits(vc as u32));
                        match i.op {
                            0x1c => fb <= fc,
                            0x1d => fc <= fb,
                            0x1e => fb < fc,
                            _ => fc < fb,
                        }
                    };
                    self.slots[a] = bool_slot(res);
                }
                0x20 => {
                    // 加：kind[b]∈{4,5} 时按 kind[c]：4=整加（结果型=
                    // kind[b]）、5=FUN_6f0529d0；否则 6+6=串拼接；余=不存。
                    if kb == slot_kind::INTEGER || kb == slot_kind::REAL {
                        match kc {
                            slot_kind::INTEGER => {
                                self.slots[a] = Slot {
                                    kind: kb,
                                    value: vc.wrapping_add(vb),
                                };
                            }
                            slot_kind::REAL => {
                                return Err(unsupported(
                                    i.op,
                                    0x6f05_29d0,
                                    "加 real 臂（FUN_6f0529d0 体未取）",
                                ))
                            }
                            _ => {}
                        }
                    } else if kb == slot_kind::STRING && kc == slot_kind::STRING {
                        return Err(unsupported(
                            i.op,
                            0x6f05_0660,
                            "串拼接臂（FUN_6f050660/6f050d30 体未取）",
                        ));
                    }
                }
                0x21 => match kc {
                    // 减：按 kind[c]；4=整减（b-c，结果型=kind[b]）、
                    // 5=FUN_6f0528b0；余=不存。
                    slot_kind::INTEGER => {
                        self.slots[a] = Slot {
                            kind: kb,
                            value: vb.wrapping_sub(vc),
                        };
                    }
                    slot_kind::REAL => {
                        return Err(unsupported(
                            i.op,
                            0x6f05_28b0,
                            "减 real 臂（FUN_6f0528b0 体未取）",
                        ))
                    }
                    _ => {}
                },
                0x22 => {
                    // 乘：按 kind[c]；4=整乘、5=FUN_6f0527e0、余=值 0
                    // （结果型恒=kind[b]）。
                    let value = match kc {
                        slot_kind::INTEGER => vb.wrapping_mul(vc),
                        slot_kind::REAL => {
                            return Err(unsupported(
                                i.op,
                                0x6f05_27e0,
                                "乘 real 臂（FUN_6f0527e0 体未取）",
                            ))
                        }
                        _ => 0,
                    };
                    self.slots[a] = Slot { kind: kb, value };
                }
                0x23 => {
                    // 除：按 kind[c]；4=除数 0→返回码 7，否则整除；5=除数
                    // ==DAT_6fbb81d4（.data BSS 尾运行期置值，除零除数
                    // 〔0.0f 推定〕）→7（判定先行），否则 FUN_6f052af0；
                    // 余=值 0（结果型恒=kind[b]）。
                    let value = match kc {
                        slot_kind::INTEGER => {
                            if vc == 0 {
                                return Ok(self.exit(EXIT_DIV_BY_ZERO, None));
                            }
                            vb.wrapping_div(vc)
                        }
                        slot_kind::REAL => {
                            if f32::from_bits(vc as u32) == 0.0f32 {
                                return Ok(self.exit(EXIT_DIV_BY_ZERO, None));
                            }
                            return Err(unsupported(
                                i.op,
                                0x6f05_2af0,
                                "除 real 臂（FUN_6f052af0 体未取；除零判定已先行）",
                            ));
                        }
                        _ => 0,
                    };
                    self.slots[a] = Slot { kind: kb, value };
                }
                0x24 => {
                    // 模：仅 kind[c]==4 且模数非 0；余（含模数 0）=值 0
                    // （与 0x23 除零→7 不对称；结果型恒=kind[b]）。
                    let value = if kc == slot_kind::INTEGER && vc != 0 {
                        vb.wrapping_rem(vc)
                    } else {
                        0
                    };
                    self.slots[a] = Slot { kind: kb, value };
                }
                0x25 => {
                    // 取负（a 槽原位）：4=负；5=符号位异或 0x80000000。
                    let s = self.slots[a];
                    let value = match s.kind {
                        slot_kind::INTEGER => s.value.wrapping_neg(),
                        slot_kind::REAL => (s.value as u32 ^ 0x8000_0000) as i32,
                        _ => s.value,
                    };
                    self.slots[a] = Slot {
                        kind: s.kind,
                        value,
                    };
                }
                0x26 => {
                    // 逻辑非（a 槽原位）：值<1→1（型不动）。
                    let s = self.slots[a];
                    self.slots[a] = Slot {
                        kind: s.kind,
                        value: i32::from(s.value < 1),
                    };
                }
                // 返回：返回值=帧槽 0 值（inst+0x70；帧 +0xb8 有返回旗标
                // =J3-⑥，最小面恒取槽 0）。
                0x27 => return Ok(self.exit(EXIT_COMPLETED, Some(self.slots[0].value))),
                0x29 => {
                    // 条件跳转：a 槽值非 0→跳 word1 槽号。
                    if self.slots[a].value != 0 {
                        self.jump_to(i.imm)?;
                    }
                }
                0x2a => {
                    // 条件跳转：a 槽值==0→跳。
                    if self.slots[a].value == 0 {
                        self.jump_to(i.imm)?;
                    }
                }
                // 无条件跳转（case 2 与 0x2b 同臂）。
                0x02 | 0x2b => self.jump_to(i.imm)?,
                op if engine_has_arm(op) => {
                    return Err(unsupported(
                        op,
                        FN_INTERPRETER,
                        "引擎有臂未转录（装载/装槽/全局写/调用/循环族——证据未闭合）",
                    ));
                }
                // 引擎 switch 无该臂=直落空操作（0x04 声明域终止字、0x28
                // 参数记录等）。
                _ => {}
            }
        }
    }
}
