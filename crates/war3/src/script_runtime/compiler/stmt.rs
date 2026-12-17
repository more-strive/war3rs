use super::*;

impl Parser<'_> {
    /// 函数体到 `endfunction`。返回体是否全子集（false=有界外——调用方回滚）。
    pub(super) fn parse_body(&mut self) -> Result<bool, CompileError> {
        let ok = self.parse_stmts(&["endfunction"])?;
        self.expect_kw("endfunction")?;
        Ok(ok)
    }

    /// 语句块到 `stops` 任一关键字（**不消费**——调用方按形态分派）。
    /// 返回块是否全子集（false=有界外）。
    fn parse_stmts(&mut self, stops: &[&str]) -> Result<bool, CompileError> {
        let mut supported = true;
        loop {
            let line = self.line();
            match self.peek().cloned() {
                None => {
                    return Err(CompileError::Parse {
                        line,
                        what: format!("{}: 语句块未终结（期望 {stops:?}）", self.file),
                    })
                }
                Some(Tok::Kw(k, _)) if stops.contains(&k) => return Ok(supported),
                Some(Tok::Kw("debug", _)) => {
                    self.pos += 1;
                    self.note_unsupported(
                        line,
                        "debug 语句前缀",
                        FN_EMIT,
                        "NodeDebug 未取证".into(),
                    );
                    self.skip_statement();
                    supported = false;
                }
                Some(Tok::Kw("local", _)) => {
                    self.pos += 1;
                    let tyname = self.type_name()?;
                    let is_array = if matches!(self.peek(), Some(Tok::Kw("array", _))) {
                        self.pos += 1;
                        true
                    } else {
                        false
                    };
                    let name = self.ident()?;
                    if is_array {
                        // `local T array n`（增补O：0x06 声明——NodeLocal 变量
                        // 节点 vt+0x14 取 op 0x06；数组性=运行期惰性存储，
                        // 节点形与标量同〔解释器 case 6/7 同臂〕）。
                        let Some(kind) = self.types.get(&tyname).copied() else {
                            return Err(CompileError::Parse {
                                line,
                                what: format!("{}: 未知局部类型 {tyname}", self.file),
                            });
                        };
                        let sym = self.symref(&name);
                        self.emit(OP_DECL_ARRAY, kind, 0, 0, sym);
                        self.locals.insert(name.clone(), kind);
                        continue;
                    }
                    let Some(kind) = self.types.get(&tyname).copied() else {
                        return Err(CompileError::Parse {
                            line,
                            what: format!("{}: 未知局部类型 {tyname}", self.file),
                        });
                    };
                    let sym = self.symref(&name);
                    self.emit(OP_DECL_LOCAL, kind, 0, 0, sym);
                    self.locals.insert(name.clone(), kind);
                    if self.eat_op1('=') {
                        // 初值 null 矩阵门（同 set 位——K⑥ §5②：local 声明
                        // 初值走同一 Set 检查面；integer/real/boolean←null=
                        // 引擎编译错 0x28）。
                        let rhs_null_lit = matches!(self.peek(), Some(Tok::Kw("null", _)));
                        let rhs_pos = self.pos;
                        let ok;
                        match self.parse_rhs_expr(Some(kind))? {
                            Ok(Place::Reg(r)) => {
                                if rhs_null_lit
                                    && self.pos == rhs_pos + 1
                                    && matches!(kind, KIND_INTEGER | KIND_REAL | KIND_BOOLEAN)
                                {
                                    return Err(CompileError::Parse {
                                        line,
                                        what: format!(
                                            "{}: local {tyname} {name} = null：Set 矩阵拒绝（声明型 {kind} 无 null 兼容——引擎编译错 0x28，E-0211 增补K⑥ §5②/FUN_6f7ebc30）",
                                            self.file
                                        ),
                                    });
                                }
                                self.emit(OP_VAR_WRITE, r, 0, 0, sym);
                                self.free(r);
                                ok = !self.consume_binary_tail(true);
                            }
                            Ok(Place::Slot0) => {
                                self.emit(OP_VAR_WRITE, 0, 0, 0, sym);
                                ok = !self.consume_binary_tail(true);
                            }
                            Err(()) => {
                                self.skip_statement();
                                ok = false;
                            }
                        }
                        if !ok {
                            self.note_unsupported(
                                line,
                                "局部初值表达式",
                                FN_LOCAL,
                                format!("`local {tyname} {name} = …`"),
                            );
                            supported = false;
                        }
                    }
                }
                Some(Tok::Kw("set", _)) => {
                    self.pos += 1;
                    let name = self.ident()?;
                    if matches!(self.peek(), Some(Tok::Op1('['))) {
                        // 数组元素赋值（增补O——FUN_6f7e9e10 数组支转录：
                        // 索引 codegen→`0x13,压`→释→值 codegen→alloc 新 reg
                        // →`0x14,弹=索引`→`0x12{a=新, b=值reg}, imm=symref`
                        // →释值）。
                        self.pos += 1;
                        let idx = self.parse_expr()?;
                        if !self.eat_op1(']') {
                            self.note_unsupported(
                                line,
                                "数组元素赋值下标",
                                FN_SET,
                                format!("`set {name}[…]`"),
                            );
                            self.skip_statement();
                            supported = false;
                            continue;
                        }
                        let idx_a = match idx {
                            Ok(Place::Reg(r)) => Some(r),
                            Ok(Place::Slot0) => Some(0),
                            Err(()) => None,
                        };
                        if let Some(ir) = idx_a {
                            self.emit(OP_PUSH_ARG, ir, 0, 0, 0);
                            if ir != 0 {
                                self.free(ir);
                            }
                        }
                        if !self.eat_op1('=') {
                            return Err(CompileError::Parse {
                                line,
                                what: format!(
                                    "{}: 数组赋值缺 `=`，见 {:?}",
                                    self.file,
                                    self.peek()
                                ),
                            });
                        }
                        let decl_kind = self
                            .locals
                            .get(&name)
                            .copied()
                            .or_else(|| self.globals.get(&name).map(|(k, _)| *k));
                        let ok;
                        match self.parse_rhs_expr(decl_kind)? {
                            Ok(Place::Reg(vr)) => {
                                let new = self.alloc();
                                self.emit(OP_POP_ARG, new, 0, 0, 0);
                                let sym = self.symref(&name);
                                self.emit(OP_ARRAY_WRITE, new, vr, 0, sym);
                                if vr != 0 {
                                    self.free(vr);
                                }
                                // 索引弹回寄存器=本语句私有临时（`0x14` 弹出→
                                // `0x12` 的 a 操作数），写出后即死——随语句释放。
                                // 不释则单函数内每条 `set a[i]=…` 漏 1 位，256 位图
                                // 耗尽后 [`Parser::alloc`] 游标环不终止（DotA
                                // v6.83d `scripts\war3map.j` 单函数数千条数组赋值
                                // 实测挂死）。
                                self.free(new);
                                ok = !self.consume_binary_tail(true);
                            }
                            Ok(Place::Slot0) => {
                                let new = self.alloc();
                                self.emit(OP_POP_ARG, new, 0, 0, 0);
                                let sym = self.symref(&name);
                                self.emit(OP_ARRAY_WRITE, new, 0, 0, sym);
                                self.free(new);
                                ok = !self.consume_binary_tail(true);
                            }
                            Err(()) => {
                                self.skip_statement();
                                ok = false;
                            }
                        }
                        if idx_a.is_none() || !ok {
                            self.note_unsupported(
                                line,
                                "数组元素赋值",
                                FN_SET,
                                format!("`set {name}[…]`"),
                            );
                            supported = false;
                        }
                        continue;
                    }
                    self.expect_op1('=')?;
                    // Set 矩阵门（E-0211 增补K⑥ §5②/u4 采 (a)=引擎同形）：
                    // RHS=孤 null 字面量 ∧ 声明型∈{integer(4)/real(5)/
                    // boolean(8)}→Set 检查体 FUN_6f7ebc30 矩阵拒绝（integer←
                    // 仅 4/real←{4,5}/boolean←仅 8——null 基型 2 非法=编译错
                    // 0x28〔体行为；表文案张力 K⑥ §7① 已登记归 E-0211 归属
                    // 窗〕）。code(3)/string(6)/handle 族（本侧=2，派生链经
                    // type 声明同值）←2 合法放行（§5② 合法集）。
                    let rhs_null_lit = matches!(self.peek(), Some(Tok::Kw("null", _)));
                    let rhs_pos = self.pos;
                    let decl_kind = self
                        .locals
                        .get(&name)
                        .copied()
                        .or_else(|| self.globals.get(&name).map(|(k, _)| *k));
                    let ok;
                    match self.parse_rhs_expr(decl_kind)? {
                        Ok(Place::Reg(r)) => {
                            if rhs_null_lit
                                && self.pos == rhs_pos + 1
                                && matches!(
                                    decl_kind,
                                    Some(KIND_INTEGER) | Some(KIND_REAL) | Some(KIND_BOOLEAN)
                                )
                            {
                                return Err(CompileError::Parse {
                                    line,
                                    what: format!(
                                        "{}: set {name} = null：Set 矩阵拒绝（声明型 {} 无 null 兼容——引擎编译错 0x28，E-0211 增补K⑥ §5②/FUN_6f7ebc30）",
                                        self.file,
                                        decl_kind.unwrap_or(0)
                                    ),
                                });
                            }
                            let sym = self.symref(&name);
                            self.emit(OP_VAR_WRITE, r, 0, 0, sym);
                            self.free(r);
                            ok = !self.consume_binary_tail(true);
                        }
                        Ok(Place::Slot0) => {
                            let sym = self.symref(&name);
                            self.emit(OP_VAR_WRITE, 0, 0, 0, sym);
                            ok = !self.consume_binary_tail(true);
                        }
                        Err(()) => {
                            self.skip_statement();
                            ok = false;
                        }
                    }
                    if !ok {
                        self.note_unsupported(
                            line,
                            "set 右值表达式",
                            FN_SET,
                            format!("`set {name} = …`"),
                        );
                        supported = false;
                    }
                }
                Some(Tok::Kw("call", _)) => {
                    self.pos += 1;
                    let name = self.ident()?;
                    self.expect_op1('(')?;
                    let (argc, ok) = self.parse_args(&name, "call 实参表达式", FN_CALL, line)?;
                    let sym = self.symref(&name);
                    if (self.opts.is_native)(&name) {
                        self.emit(OP_NATIVE_CALL, 0, 0, 0, sym);
                    } else {
                        self.emit(OP_JASS_CALL, 0, 0, 0, sym);
                        if argc != 0 {
                            self.emit(OP_POP_ARGS, argc, 0, 0, 0);
                        }
                    }
                    supported &= ok;
                }
                Some(Tok::Kw("return", _)) => {
                    self.pos += 1;
                    // 裸 return 判定=下一 token 非表达式头（嵌套块尾
                    // else/elseif/endif/endloop 均为裸——NodeReturn 旗标 1/2
                    // 的 parse 期区分）。
                    let expr_starter = matches!(
                        self.peek(),
                        Some(Tok::Ident(_))
                            | Some(Tok::Int(_))
                            | Some(Tok::Real(_))
                            | Some(Tok::Str(_))
                            | Some(Tok::Op1('-'))
                            | Some(Tok::Op1('('))
                            | Some(Tok::Kw("true", _))
                            | Some(Tok::Kw("false", _))
                            | Some(Tok::Kw("null", _))
                            | Some(Tok::Kw("not", _))
                            | Some(Tok::Kw("function", _))
                    );
                    if !expr_starter {
                        self.emit(OP_RETURN, 0, 0, 0, 0);
                        continue;
                    }
                    let ok;
                    match self.parse_expr()? {
                        Ok(Place::Reg(r)) => {
                            self.emit(OP_COPY, 0, r, 0, 0);
                            self.free(r);
                            self.emit(OP_RETURN, 0, 0, 0, 0);
                            ok = !self.consume_binary_tail(true);
                        }
                        Ok(Place::Slot0) => {
                            self.emit(OP_RETURN, 0, 0, 0, 0);
                            ok = !self.consume_binary_tail(true);
                        }
                        Err(()) => {
                            self.skip_statement();
                            ok = false;
                        }
                    }
                    if !ok {
                        self.note_unsupported(
                            line,
                            "return 表达式",
                            FN_RETURN,
                            "`return …`".into(),
                        );
                        supported = false;
                    }
                }
                Some(Tok::Kw("if", _)) => {
                    self.pos += 1;
                    supported &= self.parse_if(line)?;
                }
                Some(Tok::Kw("loop", _)) => {
                    self.pos += 1;
                    // FUN_6f7e9a50：s=ctr,ctr+=2；压 exit 槽 s+1（FUN_6f7eb300）
                    // →顶标 `0x28,s`→体→回跳 `0x2b,s`→出口标 `0x28,s+1`→弹深。
                    let s = self.jump_slots;
                    self.jump_slots += 2;
                    self.loop_exits.push(s + 1);
                    self.emit(OP_MARK_SLOT, 0, 0, 0, s);
                    let ok = self.parse_stmts(&["endloop"])?;
                    self.expect_kw("endloop")?;
                    self.emit(OP_JMP, 0, 0, 0, s);
                    self.emit(OP_MARK_SLOT, 0, 0, 0, s + 1);
                    self.loop_exits.pop();
                    supported &= ok;
                }
                Some(Tok::Kw("exitwhen", _)) => {
                    self.pos += 1;
                    let cond = self.parse_expr()?;
                    let bin_tail = self.consume_binary_tail(true);
                    // FUN_6f7e9650：目标=环栈 `[depth-1]`（编译期绑定内层环；
                    // 栈底读取=引擎 UB 未取证——产品面结构化拒绝）。
                    let Some(&exit_slot) = self.loop_exits.last() else {
                        return Err(CompileError::Parse {
                            line,
                            what: format!(
                                "{}: exitwhen 无包围 loop（引擎侧环栈底读取未取证）",
                                self.file
                            ),
                        });
                    };
                    match cond {
                        Ok(Place::Reg(r)) => {
                            self.emit(OP_JNZ, r, 0, 0, exit_slot);
                            if r != 0 {
                                self.free(r);
                            }
                        }
                        Ok(Place::Slot0) => {
                            self.emit(OP_JNZ, 0, 0, 0, exit_slot);
                        }
                        Err(()) => supported = false,
                    }
                    if bin_tail {
                        self.note_unsupported(
                            line,
                            "exitwhen 条件表达式",
                            FN_EXITWHEN,
                            "二元运算界外（K② 发射桩未定位）".into(),
                        );
                        supported = false;
                    }
                }
                Some(Tok::Kw(k, _)) => {
                    // 结构性关键字落语句位（then/else/elseif/endif/endloop 残余
                    // ——if/loop 已消费其合法位，此处=确定性语法错）。
                    return Err(CompileError::Parse {
                        line,
                        what: format!("{}: 语句位意外关键字 `{k}`（期望 {stops:?}）", self.file),
                    });
                }
                other => {
                    return Err(CompileError::Parse {
                        line,
                        what: format!("{}: 期望语句，见 {:?}", self.file, other),
                    })
                }
            }
        }
    }

    /// `if` 语句（FUN_6f7e9920 转录；`if`/`elseif` 关键字已由调用方消费——
    /// elseif=else 位嵌套同形〔引擎 else 子=NodeIf〕）。返回体是否全子集。
    fn parse_if(&mut self, if_line: usize) -> Result<bool, CompileError> {
        let mut supported = true;
        // 条件（or 级）+二元尾消费（K② 界外→语句边界）。
        let cond = self.parse_expr()?;
        let bin_tail = self.consume_binary_tail(true);
        self.expect_kw("then")?;
        let cond_a = match cond {
            Ok(Place::Reg(r)) => Some(r),
            Ok(Place::Slot0) => Some(0),
            Err(()) => None,
        };
        if bin_tail || cond_a.is_none() {
            supported = false;
        }
        // s=ctr,ctr+=2（引擎序：槽分配在跳转发射前）；cond==0→else 位。
        let s = self.jump_slots;
        self.jump_slots += 2;
        if let Some(a) = cond_a {
            self.emit(OP_JZ, a, 0, 0, s);
            if a != 0 {
                self.free(a);
            }
        }
        supported &= self.parse_stmts(&["elseif", "else", "endif"])?;
        if self.eat_kw("elseif") {
            // then 尾跳 end+else 位标（引擎序恒发）；else 位=嵌套 if。
            self.emit(OP_JMP, 0, 0, 0, s + 1);
            self.emit(OP_MARK_SLOT, 0, 0, 0, s);
            supported &= self.parse_if(self.line())?;
            self.emit(OP_MARK_SLOT, 0, 0, 0, s + 1);
        } else if self.eat_kw("else") {
            self.emit(OP_JMP, 0, 0, 0, s + 1);
            self.emit(OP_MARK_SLOT, 0, 0, 0, s);
            supported &= self.parse_stmts(&["endif"])?;
            self.expect_kw("endif")?;
            self.emit(OP_MARK_SLOT, 0, 0, 0, s + 1);
        } else {
            self.expect_kw("endif")?;
            // 无 else 支：引擎守卫=then||else 节点任一非零即发跳转结构——
            // 语料形（then 列表节点恒建）恒发；空 else 位=两相邻标。
            self.emit(OP_JMP, 0, 0, 0, s + 1);
            self.emit(OP_MARK_SLOT, 0, 0, 0, s);
            self.emit(OP_MARK_SLOT, 0, 0, 0, s + 1);
        }
        if bin_tail {
            self.note_unsupported(
                if_line,
                "if 条件表达式",
                FN_IF,
                "二元运算界外（K② 发射桩未定位）".into(),
            );
        }
        Ok(supported)
    }
}
