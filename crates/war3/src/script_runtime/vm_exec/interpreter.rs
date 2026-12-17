//! 指令解码与指令流解释器（臂级语义与 `script_runtime::stream_vm` 逐条对齐，锚同引）。

use super::*;

// ===== 执行帧/解释器 =====

/// 单条指令（双字解码：word0 先、word1 后；与装载遍取指序同形）。
#[derive(Debug, Clone, Copy)]
struct Instr {
    op: u8,
    a: u8,
    b: u8,
    c: u8,
    imm: u32,
}

impl Instr {
    fn decode(word0: u32, word1: u32) -> Instr {
        Instr {
            op: (word0 >> 24) as u8,
            a: ((word0 >> 16) & 0xff) as u8,
            b: ((word0 >> 8) & 0xff) as u8,
            c: (word0 & 0xff) as u8,
            imm: word1,
        }
    }
}

/// 独立域执行的最小解释器（槽数组 256/pc=字下标/帧栈；op 预算=派发条数）。
pub(super) struct Vm<'a> {
    program: &'a VmProgram<'a>,
    domain: &'a mut VmExecDomain,
    slots: Vec<Slot>,
    pc: usize,
    dispatched: u32,
    frames: Vec<Frame>,
}

impl<'a> Vm<'a> {
    pub(super) fn new(
        program: &'a VmProgram<'a>,
        domain: &'a mut VmExecDomain,
        entry_word: usize,
    ) -> Self {
        Vm {
            program,
            domain,
            slots: vec![zero_slot(); 256],
            pc: entry_word,
            dispatched: 0,
            frames: vec![Frame::boundary_frame()],
        }
    }

    fn fetch(&mut self) -> Result<Instr, VmError> {
        let pair = self
            .program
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
        match self
            .program
            .jump_table
            .get(slot as usize)
            .copied()
            .flatten()
        {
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

    fn name_of(&self, symref: u32) -> Option<&str> {
        self.program
            .symbol_names
            .get(symref as usize)
            .map(|s| s.as_str())
    }

    /// 串槽 id→内容（字面量域=symref 侧表、运行期域=域串堆；增补R）。
    fn string_text(&self, id: i32) -> Option<String> {
        if id >= RUNTIME_STRING_BASE {
            self.domain.strings.get(id).map(str::to_string)
        } else {
            self.name_of(id as u32).map(str::to_string)
        }
    }

    pub(super) fn run(mut self, op_limit: u32) -> Result<VmExit, VmError> {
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
                OP_LITERAL => {
                    // 字面量装槽：slot[a]={型=b, 值=word1}（串型=symref 直载）。
                    self.slots[a] = Slot {
                        kind: i.b,
                        value: i.imm as i32,
                    };
                }
                OP_COPY => self.slots[a] = self.slots[b],
                OP_BOOL_AND => self.slots[a] = bool_slot(vb != 0 && vc != 0),
                OP_BOOL_OR => self.slots[a] = bool_slot(vb != 0 || vc != 0),
                OP_EQ | OP_NE => {
                    // ==/!=：按 kind[b] 分派（real=容差 0.001f/串=id 等价/
                    // boolean=非零等价/其余=整值直比）。
                    let eq = match kb {
                        slot_kind::REAL => {
                            let (fb, fc) = (f32::from_bits(vb as u32), f32::from_bits(vc as u32));
                            (fb - fc).abs() < REAL_EQ_EPSILON
                        }
                        slot_kind::STRING => vb == vc,
                        slot_kind::BOOLEAN => (vb != 0) == (vc != 0),
                        _ => vb == vc,
                    };
                    self.slots[a] = bool_slot(if i.op == OP_EQ { eq } else { !eq });
                }
                OP_LE | OP_GE | OP_LT | OP_GT => {
                    // <=/>=/</>：kind[b]==4 整比，否则浮直比。
                    let res = if kb == slot_kind::INTEGER {
                        match i.op {
                            OP_LE => vb <= vc,
                            OP_GE => vc <= vb,
                            OP_LT => vb < vc,
                            _ => vc < vb,
                        }
                    } else {
                        let (fb, fc) = (f32::from_bits(vb as u32), f32::from_bits(vc as u32));
                        match i.op {
                            OP_LE => fb <= fc,
                            OP_GE => fc <= fb,
                            OP_LT => fb < fc,
                            _ => fc < fb,
                        }
                    };
                    self.slots[a] = bool_slot(res);
                }
                OP_ADD => {
                    // 加：kind[b]∈{4,5} 按 kind[c]（4=整加/5=软加=IEEE 同
                    // 语义）；6+6=串拼接（字面量域优先+串堆 intern——增补R）；
                    // 余=不存。
                    if kb == slot_kind::INTEGER || kb == slot_kind::REAL {
                        match kc {
                            slot_kind::INTEGER => {
                                self.slots[a] = Slot {
                                    kind: kb,
                                    value: vc.wrapping_add(vb),
                                };
                            }
                            slot_kind::REAL => {
                                self.slots[a] = Slot {
                                    kind: kb,
                                    value: (f32::from_bits(vb as u32) + f32::from_bits(vc as u32))
                                        .to_bits()
                                        as i32,
                                };
                            }
                            _ => {}
                        }
                    } else if kb == slot_kind::STRING && kc == slot_kind::STRING {
                        let b_text = self.string_text(vb);
                        let c_text = self.string_text(vc);
                        let (Some(b_text), Some(c_text)) = (b_text, c_text) else {
                            return Err(VmError::UnresolvedSymbol {
                                op: i.op,
                                symref: a as u32,
                            });
                        };
                        let combined = format!("{b_text}{c_text}");
                        let literal = self
                            .program
                            .symbol_names
                            .iter()
                            .position(|n| n == &combined)
                            .map(|idx| idx as i32);
                        let id = literal.unwrap_or_else(|| self.domain.strings.intern(&combined));
                        self.slots[a] = Slot {
                            kind: slot_kind::STRING,
                            value: id,
                        };
                    }
                }
                OP_SUB => match kc {
                    // 减：按 kind[c]（4=整减/5=软减=符号翻转后软加）；余=不存。
                    slot_kind::INTEGER => {
                        self.slots[a] = Slot {
                            kind: kb,
                            value: vb.wrapping_sub(vc),
                        };
                    }
                    slot_kind::REAL => {
                        self.slots[a] = Slot {
                            kind: kb,
                            value: (f32::from_bits(vb as u32) - f32::from_bits(vc as u32)).to_bits()
                                as i32,
                        };
                    }
                    _ => {}
                },
                OP_MUL => {
                    // 乘：4=整乘/5=软乘/余=值 0（结果型恒=kind[b]）。
                    let value = match kc {
                        slot_kind::INTEGER => vb.wrapping_mul(vc),
                        slot_kind::REAL => {
                            (f32::from_bits(vb as u32) * f32::from_bits(vc as u32)).to_bits() as i32
                        }
                        _ => 0,
                    };
                    self.slots[a] = Slot { kind: kb, value };
                }
                OP_DIV => {
                    // 除：4=除数 0→返回码 7；5=除数 0.0→7，位同→恰 1.0f，
                    // 否则 b×近似倒数(c)（表法位保留——增补N）；余=值 0。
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
                            if vb == vc {
                                0x3f80_0000u32 as i32
                            } else {
                                let r = recip_approx(vc as u32);
                                (f32::from_bits(vb as u32) * f32::from_bits(r)).to_bits() as i32
                            }
                        }
                        _ => 0,
                    };
                    self.slots[a] = Slot { kind: kb, value };
                }
                OP_MOD => {
                    // 模：仅整型且模数非 0；余（含模数 0）=值 0（与除零不
                    // 对称——如实转录）。
                    let value = if kc == slot_kind::INTEGER && vc != 0 {
                        vb.wrapping_rem(vc)
                    } else {
                        0
                    };
                    self.slots[a] = Slot { kind: kb, value };
                }
                OP_NEG => {
                    // 取负（a 槽原位）：4=负/5=符号位异或。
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
                OP_NOT => {
                    // 逻辑非（a 槽原位）：值<1→1（型不动）。
                    let s = self.slots[a];
                    self.slots[a] = Slot {
                        kind: s.kind,
                        value: i32::from(s.value < 1),
                    };
                }
                OP_RETURN => {
                    // 返回：边界帧→整次运行完成（返回值=槽 0）；否则弹帧+
                    // 自调用方栈弹返回地址槽→pc=值（增补L）。
                    let boundary = self.frames.last().is_some_and(|f| f.boundary);
                    if boundary {
                        return Ok(self.exit(EXIT_COMPLETED, Some(self.slots[0].value)));
                    }
                    self.frames.pop();
                    let ret = match self.frames.last_mut() {
                        Some(caller) => caller.arg_stack.pop(),
                        None => return Ok(self.exit(EXIT_COMPLETED, Some(self.slots[0].value))),
                    };
                    match ret {
                        Some(slot) => {
                            self.pc = slot.value as usize;
                        }
                        None => return Ok(self.exit(EXIT_COMPLETED, Some(self.slots[0].value))),
                    }
                }
                OP_JNZ => {
                    if self.slots[a].value != 0 {
                        self.jump_to(i.imm)?;
                    }
                }
                OP_JZ => {
                    if self.slots[a].value == 0 {
                        self.jump_to(i.imm)?;
                    }
                }
                OP_JMP_CASE2 | OP_JMP => self.jump_to(i.imm)?,
                OP_DECL_LOCAL | OP_DECL_ARRAY | OP_DECL_GLOBAL => {
                    // 变量声明：{a=声明型, word1=symref}；未初始化直至写。
                    // 局部落当前帧表；全局落域全局表。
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
                        array: None,
                    };
                    if i.op == OP_DECL_GLOBAL {
                        self.domain.globals.insert(name, cell);
                    } else {
                        let Some(frame) = self.frames.last_mut() else {
                            return Ok(self.exit(EXIT_ERROR, None));
                        };
                        frame.locals.insert(name, cell);
                    }
                }
                OP_DECL_PARAM => {
                    // 形参声明：{a=型, b=栈距, imm=symref}；值=调用方帧实参栈
                    // `[depth−b]`（返回地址槽在栈顶故 b 含其计数）；声明落
                    // 当前帧局部表（初始化=真）。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let n = self.frames.len();
                    let value = if n >= 2 {
                        let caller = &self.frames[n - 2];
                        let idx = caller.arg_stack.len().wrapping_sub(b);
                        match caller.arg_stack.get(idx) {
                            Some(slot) => slot.value,
                            None => return Ok(self.exit(EXIT_ERROR, None)),
                        }
                    } else {
                        return Ok(self.exit(EXIT_ERROR, None));
                    };
                    let Some(frame) = self.frames.last_mut() else {
                        return Ok(self.exit(EXIT_ERROR, None));
                    };
                    frame.locals.insert(
                        name,
                        VarCell {
                            kind: i.a,
                            value,
                            initialized: true,
                            array: None,
                        },
                    );
                }
                OP_POP_ARGS => {
                    // 弹 a 个实参（当前帧实参栈截断——0x16 恢复后调用方自清）。
                    let Some(frame) = self.frames.last_mut() else {
                        return Ok(self.exit(EXIT_ERROR, None));
                    };
                    let keep = frame.arg_stack.len().saturating_sub(a);
                    frame.arg_stack.truncate(keep);
                }
                OP_VAR_READ => {
                    // 变量读：局部优先全局回落；未初始化/名不在任一表→码 6。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let cell = self
                        .frames
                        .last()
                        .and_then(|f| f.locals.get(&name))
                        .or_else(|| self.domain.globals.get(&name))
                        .cloned();
                    match cell {
                        Some(cell) if cell.initialized => {
                            self.slots[a] = Slot {
                                kind: i.b,
                                value: cell.value,
                            };
                        }
                        _ => return Ok(self.exit(EXIT_ERROR, None)),
                    }
                }
                OP_VAR_WRITE => {
                    // 变量写：node←slot a 值（局部先查，未在局部=全局）。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let value = self.slots[a].value;
                    let in_locals = self
                        .frames
                        .last()
                        .is_some_and(|f| f.locals.contains_key(&name));
                    if in_locals {
                        let Some(frame) = self.frames.last_mut() else {
                            return Ok(self.exit(EXIT_ERROR, None));
                        };
                        let Some(cell) = frame.locals.get_mut(&name) else {
                            return Ok(self.exit(EXIT_ERROR, None));
                        };
                        cell.value = value;
                        cell.initialized = true;
                    } else {
                        let cell = self.domain.globals.entry(name).or_insert_with(|| VarCell {
                            kind: 0,
                            value: 0,
                            initialized: false,
                            array: None,
                        });
                        cell.value = value;
                        cell.initialized = true;
                    }
                }
                OP_ARRAY_READ => {
                    // 数组元素读：symref→变量双查；存储 null→值 0；越界→0；
                    // slot[a]={型=c, 值}（增补O）。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let cell = self
                        .frames
                        .last()
                        .and_then(|f| f.locals.get(&name))
                        .or_else(|| self.domain.globals.get(&name));
                    let value = match cell {
                        Some(cell) => match &cell.array {
                            Some(arr) => {
                                arr.get(self.slots[b].value as usize).copied().unwrap_or(0)
                            }
                            None => 0,
                        },
                        None => return Ok(self.exit(EXIT_ERROR, None)),
                    };
                    self.slots[a] = Slot { kind: i.c, value };
                }
                OP_ARRAY_WRITE => {
                    // 数组元素写：a=索引槽 b=值槽（J3 摘要勘误后对合形）；
                    // 惰性生长存储（增补O）。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let idx = self.slots[a].value as usize;
                    let value = self.slots[b].value;
                    let in_locals = self
                        .frames
                        .last()
                        .is_some_and(|f| f.locals.contains_key(&name));
                    if in_locals {
                        let Some(frame) = self.frames.last_mut() else {
                            return Ok(self.exit(EXIT_ERROR, None));
                        };
                        let Some(cell) = frame.locals.get_mut(&name) else {
                            return Ok(self.exit(EXIT_ERROR, None));
                        };
                        let arr = cell.array.get_or_insert_with(Vec::new);
                        if idx >= arr.len() {
                            arr.resize(idx + 1, 0);
                        }
                        arr[idx] = value;
                    } else {
                        let cell = self.domain.globals.entry(name).or_insert_with(|| VarCell {
                            kind: 0,
                            value: 0,
                            initialized: false,
                            array: None,
                        });
                        let arr = cell.array.get_or_insert_with(Vec::new);
                        if idx >= arr.len() {
                            arr.resize(idx + 1, 0);
                        }
                        arr[idx] = value;
                    }
                }
                OP_PUSH_ARG => {
                    // 实参压栈（槽 a；型 0=未初始化→码 6）。
                    if self.slots[a].kind == 0 {
                        return Ok(self.exit(EXIT_ERROR, None));
                    }
                    let Some(frame) = self.frames.last_mut() else {
                        return Ok(self.exit(EXIT_ERROR, None));
                    };
                    frame.arg_stack.push(self.slots[a]);
                }
                OP_POP_ARG => {
                    // 形参出栈到槽 a（当前帧循环栈）。
                    let popped = self.frames.last_mut().and_then(|f| f.arg_stack.pop());
                    match popped {
                        Some(s) => self.slots[a] = s,
                        None => return Ok(self.exit(EXIT_ERROR, None)),
                    }
                }
                OP_CODE_REF => {
                    // 函数引用装槽：slot[a]={型:3, 值=FuncAddr 进入字}（增补M）。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let Some(target) = self
                        .program
                        .funcs
                        .iter()
                        .find(|f| f.name.as_deref() == Some(name.as_str()))
                    else {
                        return Err(VmError::UnknownFunction { name });
                    };
                    self.slots[a] = Slot {
                        kind: slot_kind::CODE,
                        value: target.entry_word as i32,
                    };
                }
                OP_JASS_CALL => {
                    // JASS 函数调用（FUN_6f7f1810 形）：返回地址槽压当前帧
                    // 实参栈；新帧（非边界）入栈；pc=进入字；槽 0=共享返回
                    // 寄存器（增补L）。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let Some(target) = self
                        .program
                        .funcs
                        .iter()
                        .find(|f| f.name.as_deref() == Some(name.as_str()))
                    else {
                        return Err(VmError::UnknownFunction { name });
                    };
                    let ret_slot = Slot {
                        kind: 1,
                        value: self.pc as i32,
                    };
                    if let Some(frame) = self.frames.last_mut() {
                        frame.arg_stack.push(ret_slot);
                    }
                    self.frames.push(Frame::call_frame());
                    self.pc = target.entry_word;
                }
                OP_NATIVE_CALL => {
                    // native 调用：word1=symref→名→注册面（argc/返回槽型）；
                    // 实参自栈顶弹 argc 个；返回值→槽 0；无重入排空面
                    // （触发器域不在此分派）。
                    let Some(name) = self.name_of(i.imm).map(|s| s.to_string()) else {
                        return Err(VmError::UnresolvedSymbol {
                            op: i.op,
                            symref: i.imm,
                        });
                    };
                    let Some(spec) = native_spec(&name) else {
                        return Err(VmError::NativeUnsupported {
                            name,
                            what: WHAT_NOT_IN_SURFACE,
                            anchor: 0,
                        });
                    };
                    let argc = spec.argc as usize;
                    let arg_source = match self.frames.last_mut() {
                        Some(frame) => &mut frame.arg_stack,
                        None => return Ok(self.exit(EXIT_ERROR, None)),
                    };
                    let start = arg_source.len().saturating_sub(argc);
                    let args: Vec<Slot> = arg_source.split_off(start);
                    let value = match spec.imp {
                        NativeImpl::Unsupported(what) => {
                            return Err(VmError::NativeUnsupported {
                                name: spec.name.to_string(),
                                what,
                                anchor: spec.va,
                            });
                        }
                        // FUN_6f1e27a0→FUN_6f1e6ec0=`return param_1`（恒等）。
                        NativeImpl::GetHandleId => int_arg(&args, 0),
                        // 增补T：块界 44 体全恒等——枚举句柄值=实参整值原样。
                        NativeImpl::ConvertIdentity => int_arg(&args, 0),
                        // 增补U：池对象+注册——产品=GROUP_HANDLE_BASE 起序。
                        NativeImpl::CreateGroup => {
                            let h = self.domain.next_group_handle;
                            self.domain.next_group_handle += 1;
                            h
                        }
                        // 增补V：同槽幂等=基+index 稳定句柄。
                        NativeImpl::Player => PLAYER_HANDLE_BASE.wrapping_add(int_arg(&args, 0)),
                        NativeImpl::SetMapName => {
                            self.domain.map_host.name_id = Some(int_arg(&args, 0));
                            0
                        }
                        NativeImpl::SetMapDescription => {
                            self.domain.map_host.description_id = Some(int_arg(&args, 0));
                            0
                        }
                        NativeImpl::SetPlayers => {
                            self.domain.map_host.players = Some(int_arg(&args, 0));
                            0
                        }
                        NativeImpl::SetTeams => {
                            self.domain.map_host.teams = Some(int_arg(&args, 0));
                            0
                        }
                        NativeImpl::SetGamePlacement => {
                            self.domain.map_host.placement = Some(int_arg(&args, 0) & 0xff);
                            0
                        }
                        NativeImpl::DefineStartLocation => {
                            self.domain.map_host.start_locations.insert(
                                int_arg(&args, 0),
                                StartLocationRecord {
                                    x: real_arg(&args, 1),
                                    y: real_arg(&args, 2),
                                    defined: true,
                                },
                            );
                            0
                        }
                        NativeImpl::GetCameraMargin => {
                            self.domain
                                .camera_margins
                                .margin(int_arg(&args, 0))
                                .to_bits() as i32
                        }
                        NativeImpl::SetCameraBounds => {
                            let mut bounds = [0.0f32; 8];
                            for (k, bv) in bounds.iter_mut().enumerate() {
                                *bv = real_arg(&args, k);
                            }
                            self.domain.presentation.camera_bounds = Some(bounds);
                            0
                        }
                        NativeImpl::SetDayNightModels => {
                            if self.domain.game_ui_alive {
                                self.domain.presentation.day_model_id = Some(int_arg(&args, 0));
                                self.domain.presentation.night_model_id = Some(int_arg(&args, 1));
                            }
                            0
                        }
                        NativeImpl::SetMapMusic => {
                            let random = args.get(1).map(|s| s.value != 0).unwrap_or(false);
                            let fade_bits = if random {
                                0xFFFF_FFFF
                            } else {
                                args.get(2).map(|s| s.value as u32).unwrap_or(0)
                            };
                            self.domain.presentation.music = Some(MapMusicState {
                                music_id: int_arg(&args, 0),
                                random,
                                fade_bits,
                            });
                            0
                        }
                    };
                    self.slots[0] = Slot {
                        kind: spec.ret,
                        value,
                    };
                }
                0x17 => {
                    let slot = &mut self.slots[i.a as usize];
                    if slot.kind == 4 {
                        slot.value =
                            crate::math::softfloat::int_to_f32(slot.value).to_bits() as i32;
                        slot.kind = 5;
                    }
                }
                op if engine_has_arm(op) => {
                    return Err(VmError::UnsupportedOp {
                        op,
                        anchor: FN_INTERPRETER,
                        what: "引擎有臂而解释器未转录",
                    });
                }
                // 引擎 switch 无该臂=直落空操作（0x03 头/0x04 声明域终止字/
                // 0x09/0x0a type 记录/0x28 跳转槽标记等）。
                _ => {}
            }
        }
    }
}

fn int_arg(args: &[Slot], idx: usize) -> i32 {
    args.get(idx).map(|s| s.value).unwrap_or(0)
}

fn real_arg(args: &[Slot], idx: usize) -> f32 {
    args.get(idx)
        .map(|s| f32::from_bits(s.value as u32))
        .unwrap_or(0.0)
}
