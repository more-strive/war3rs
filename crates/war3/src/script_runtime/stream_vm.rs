//! 指令流最小解释器（E-0211 增补J3/K 消费；FUN_6f7f1a20 臂级转录）。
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
//! [`VmError::UnsupportedOp`]（数组声明/读写 0x08/0x10/0x12、函数引用 0x0f、
//! JASS 函数调用 0x16〔帧栈模型 J3-⑥ 未决〕、0x17 与 real/串助手臂）。
//!
//! **增补K 扩臂**（`evidence/summaries/e0211k-compilerchain.txt`——发射体
//! 与解释器对读）：变量声明 0x05/0x06（局部）/0x07（全局）`{a=型,
//! word1=symref}`（FUN_6f7e2c30 建节点 {名,型,值 0}——未初始化直至写）、
//! 变量读 0x0e（双查局部优先全局；未初始化→**返回码 6**）、变量写 0x11
//! （`node←slots[a]`）、实参压栈 0x13（`型==0`→返回码 6）/形参出栈 0x14/
//! 弹参 0x0b、**native 调用 0x15**（word1=symref→名→[`NativeBridge`]
//! 取 argc/返回型；实参自参数栈弹出；返回值→**槽 0**——FUN_6f7ef590 编组
//! 与 FUN_6f7e9450 发射对合；让出旗标 inst+0x34/+0x3c→返 3/4 未建模）。
//! **变量域模型**：局部=按名帧内表（引擎=帧 +0x94 内嵌 ScriptDataTable），
//! 全局=[`VmSession`] 跨函数共享（引擎=Instance +0x285c）——键=symref 经
//! resolver 解出的**名**；解析失败→[`VmError::UnresolvedSymbol`]（产品面
//! 结构化；引擎侧名查失败路径未取证）。重定义（0x05 先探后建的探针用途）
//! 未取证——产品=覆盖插入。
//!
//! op 预算=派发条数（主环 `while 计数 < instance+0x44`；300000=引擎硬编码
//! 调用值），耗尽→返回码 [`crate::jass::EXIT_OP_LIMIT`]。帧栈模型未决
//! （J3-⑥）——单帧执行（FUN_6f7f2940 每次运行前压一帧，最小面同形）。

use std::collections::BTreeMap;

use crate::jass::stream::{Instr, LoadedStream, OP_END};
use crate::jass::{
    slot_kind, EXIT_COMPLETED, EXIT_DIV_BY_ZERO, EXIT_ERROR, EXIT_OP_LIMIT, FN_INTERPRETER,
};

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
    /// symref 解析失败（装载侧 resolver 无该 id——产品面结构化）。
    UnresolvedSymbol { op: u8, symref: u32 },
    /// 0x15 native 名不在桥注册表（引擎侧 FUN_6f7e2fe0 查空路径未取证）。
    NativeUnknown { name: String },
    /// 0x15 无桥（native 调用面未接线）。
    NativeBridgeMissing { name: String },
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

// ===== 增补K：变量域/native 桥/会话 =====

/// 变量单元（引擎节点 {+0x18 已提交型〔0=未初始化〕,+0x20 值}的产品面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VarCell {
    /// 声明型（0x05/0x06/0x07 的 a 域）。
    pub kind: u8,
    pub value: i32,
    /// 引擎 +0x18==0 ⇒ 0x0e 读→返回码 6。
    pub initialized: bool,
}

/// native 调用桥（产品面：引擎 FUN_6f7ef590 按 callee {+0x20 参数数,+0x38
/// 返回型} 编组 cdecl 直调——本机禁跑，产品以宿主回调承载）。
pub trait NativeBridge {
    /// 名→（argc, 返回型码）。产品侧由 NATIVE_TABLE+sig 解析供给。
    fn info(&self, name: &str) -> Option<(u8, u8)>;
    /// 调用（args=自参数栈弹出的 argc 个值）；返回值（含型）→槽 0。
    fn call(&mut self, name: &str, args: &[Slot]) -> Slot;
}

/// 跨函数执行会话：全局变量表（Instance +0x285c 同位）+native 桥。
pub struct VmSession<'h> {
    pub globals: BTreeMap<String, VarCell>,
    pub bridge: Option<&'h mut dyn NativeBridge>,
}

impl<'h> VmSession<'h> {
    pub fn new() -> Self {
        VmSession {
            globals: BTreeMap::new(),
            bridge: None,
        }
    }

    pub fn with_bridge(bridge: &'h mut dyn NativeBridge) -> Self {
        VmSession {
            globals: BTreeMap::new(),
            bridge: Some(bridge),
        }
    }
}

impl Default for VmSession<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// 最小解释器：单帧、槽数组、pc（字下标）。增补K：局部变量表+参数栈+
/// symref 侧表+共享会话（全局表/native 桥）。
pub struct StreamVm<'a, 's, 'h> {
    words: &'a [u32],
    loaded: &'a LoadedStream,
    slots: Vec<Slot>,
    pc: usize,
    dispatched: u32,
    /// symref id→名（编译器 symbol_names 侧表）。
    symbol_names: Option<&'a [String]>,
    /// 帧内局部表（引擎=帧 +0x94 内嵌 ScriptDataTable）。
    locals: BTreeMap<String, VarCell>,
    /// 实参栈（0x13 压/0x15·0x0b 弹——引擎=帧 +0x8c 循环栈同位）。
    arg_stack: Vec<Slot>,
    /// 跨函数会话（全局表+native 桥；'s=本次借用，'h=桥内在期）。
    session: Option<&'s mut VmSession<'h>>,
}

impl<'a, 's, 'h> StreamVm<'a, 's, 'h> {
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
            symbol_names: None,
            locals: BTreeMap::new(),
            arg_stack: Vec::new(),
            session: None,
        }
    }

    /// 接 symref 侧表（编译器产物；缺省=符号解析失败面）。
    pub fn with_symbols(mut self, names: &'a [String]) -> Self {
        self.symbol_names = Some(names);
        self
    }

    /// 接执行会话（全局表+native 桥）。
    pub fn with_session(mut self, session: &'s mut VmSession<'h>) -> Self {
        self.session = Some(session);
        self
    }

    fn name_of(&self, symref: u32) -> Option<&str> {
        self.symbol_names
            .and_then(|n| n.get(symref as usize))
            .map(|s| s.as_str())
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
                    // 字面量装槽：slot[a] = {型=b, 值=word1}。型 6（串）=
                    // symref 直载（发射侧 NodeString FUN_6f7e9fe0 定谳 imm=
                    // intern symref；引擎运行期经 FUN_6f7f1540 intern——体
                    // 未取，产品承载面=symref id，串比较语义不在本面）。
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
                0x05 | 0x06 | 0x07 => {
                    // 变量声明：0x05/0x06 局部（0x05 引擎先 FUN_6f7e5820 探
                    // 存在——探针用途未取证，产品=覆盖插入）/0x07 全局；
                    // {a=声明型, word1=symref}；FUN_6f7e2c30 建 {名,型,值 0}
                    // ——未初始化直至写。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let cell = VarCell {
                        kind: i.a,
                        value: 0,
                        initialized: false,
                    };
                    if i.op == 0x07 {
                        let Some(session) = self.session.as_deref_mut() else {
                            return Err(VmError::NativeBridgeMissing {
                                name: format!("全局表会话缺位：{name}"),
                            });
                        };
                        session.globals.insert(name, cell);
                    } else {
                        self.locals.insert(name, cell);
                    }
                }
                0x0b => {
                    // 弹 a 个实参（frame+0x8c -= a）。
                    let keep = self.arg_stack.len().saturating_sub(a);
                    self.arg_stack.truncate(keep);
                }
                0x0e => {
                    // 变量读：局部优先全局回落；未初始化（+0x18==0）→码 6；
                    // 名不在任一表=引擎 null 解引用面——产品并轨码 6。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let cell = self.locals.get(&name).copied().or_else(|| {
                        self.session
                            .as_deref()
                            .and_then(|s| s.globals.get(&name))
                            .copied()
                    });
                    match cell {
                        Some(c) if c.initialized => {
                            self.slots[a] = Slot {
                                kind: i.b,
                                value: c.value,
                            };
                        }
                        _ => return Ok(self.exit(EXIT_ERROR, None)),
                    }
                }
                0x11 => {
                    // 变量写：node ← slot a 值（型适配域=句柄特例未取证）。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let value = self.slots[a].value;
                    if let Some(cell) = self.locals.get_mut(&name) {
                        cell.value = value;
                        cell.initialized = true;
                    } else if let Some(session) = self.session.as_deref_mut() {
                        let cell = session.globals.entry(name).or_insert(VarCell {
                            kind: 0,
                            value: 0,
                            initialized: false,
                        });
                        cell.value = value;
                        cell.initialized = true;
                    } else {
                        return Err(VmError::NativeBridgeMissing {
                            name: format!("变量写无会话：{name}"),
                        });
                    }
                }
                0x13 => {
                    // 实参压栈（槽 a；FUN_6f7f30c0 槽有效性检查==0→码 6——
                    // 两相写模型下型 0=未初始化）。
                    if self.slots[a].kind == 0 {
                        return Ok(self.exit(EXIT_ERROR, None));
                    }
                    self.arg_stack.push(self.slots[a]);
                }
                0x14 => {
                    // 形参出栈到槽 a。
                    match self.arg_stack.pop() {
                        Some(s) => self.slots[a] = s,
                        None => return Ok(self.exit(EXIT_ERROR, None)),
                    }
                }
                0x15 => {
                    // native 调用：word1=symref→名→桥查 argc/返回型；实参
                    // 自栈顶弹 argc 个；返回值→槽 0（型=桥注册返回型）。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let Some(session) = self.session.as_deref_mut() else {
                        return Err(VmError::NativeBridgeMissing { name });
                    };
                    let Some((argc, ret_kind)) = session
                        .bridge
                        .as_deref()
                        .and_then(|b| b.info(&name))
                        .map(|(ac, rk)| (ac as usize, rk))
                    else {
                        return Err(VmError::NativeUnknown { name });
                    };
                    let start = self.arg_stack.len().saturating_sub(argc);
                    let args: Vec<Slot> = self.arg_stack.split_off(start);
                    let ret = match session.bridge.as_deref_mut() {
                        Some(b) => b.call(&name, &args),
                        None => return Err(VmError::NativeBridgeMissing { name }),
                    };
                    self.slots[0] = Slot {
                        kind: ret_kind,
                        value: ret.value,
                    };
                }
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
