use super::*;

/// 表达式求值结果落点：调用表达式=槽 0（NodeCall 不分配寄存器——0x15/0x16
/// 返回值→槽 0 与父节点 a=0 写链闭合），其余=分配的寄存器。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Place {
    Reg(u8),
    Slot0,
}

/// 二元发射的右操作数层级（[`Parser::emit_binary`] 内部派发）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BinLevel {
    Add,
    Mul,
    Primary,
}

/// `FUN_6f053b90`＝截断式 `i32→f32` 位型转换（E-0211 `e0211s-op17` / E-0250
/// `softfloat::int_to_f32` / E-0328 `M-I2R` 同源转录；本模块为 `#[path]` 零
/// crate 依赖双编译，故自持同形实现）。向零截断、无 IEEE 偶舍入：
/// `0→0x0000_0000`；非零取 `|v|` 前导零 `nlz`、按 `nlz−8` 移位、`& 0x7fffff`
/// 截断、指数 `(0x9e−nlz)<<23 | sign`。
fn int_to_f32_bits(v: i32) -> u32 {
    if v == 0 {
        return 0;
    }
    let sign = (v as u32) & 0x8000_0000;
    let abs = v.wrapping_abs() as u32;
    let nlz = abs.leading_zeros() as i32;
    let shifted = if nlz < 8 {
        abs >> (8 - nlz)
    } else {
        abs << (nlz - 8)
    };
    let exp = (0x9e - nlz) as u32;
    (exp << 23) | (shifted & 0x007f_ffff) | sign
}

impl Parser<'_> {
    /// 递归识别仅由整数字面量、一元 `-` 与纯括号分组构成的原子表达式；
    /// 仅匹配 `Tok::Int`，不触碰 `Tok::Real` / `null` / 标识符 / 调用。
    /// 负号按引擎 `NodeUMinus`（`0x25` 整型 `wrapping_neg`）先于 `FUN_6f053b90`
    /// 求值：故 `-0` 得 `0`（`+0.0f`）、`i32::MIN` 保持 `-2^31`。
    fn match_int_literal_atom(&self, pos: usize) -> Option<(i32, usize)> {
        match self.toks.get(pos).map(|t| &t.0)? {
            Tok::Int(v) => Some((*v, pos + 1)),
            Tok::Op1('-') => {
                let (v, next) = self.match_int_literal_atom(pos + 1)?;
                Some((v.wrapping_neg(), next))
            }
            Tok::Op1('(') => {
                let (v, next) = self.match_int_literal_atom(pos + 1)?;
                if matches!(self.toks.get(next).map(|t| &t.0), Some(Tok::Op1(')'))) {
                    Some((v, next + 1))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// 若 `self.pos` 处恰好为完整整数字面量表达式（其后不接二元运算符），返回
    /// `(整数值, 结束位置)`；否则返回 `None` 以原样走通用表达式解析（保护 `1 + 2`
    /// 等二元表达式左操作数不被单独改型）。
    fn try_match_int_literal_expr(&self) -> Option<(i32, usize)> {
        let (v, next) = self.match_int_literal_atom(self.pos)?;
        let continues = matches!(
            self.toks.get(next).map(|t| &t.0),
            Some(Tok::Kw("and" | "or", _))
                | Some(Tok::Op2(_))
                | Some(Tok::Op1(
                    '+' | '-' | '*' | '/' | '%' | '<' | '>' | '=' | '!' | '&' | '|'
                ))
        );
        if continues {
            None
        } else {
            Some((v, next))
        }
    }

    /// 赋值／初值右值求值（E-0211 增补K⑥ `FUN_6f7ebc30` `case 5|10`：`real` 与
    /// `real array` 接受 `integer` 并插入转换；原版经 `NodeCast` `FUN_6f7e9510`
    /// 发射 `0x17`→`FUN_6f053b90`，本侧对整数字面量在编译期按
    /// `FUN_6f053b90` 逐位折叠为 `OP_LITERAL KIND_REAL`，
    /// 与原版运行期槽态 `{kind: 5, value: int_to_f32_bits(v)}` 等价且零改 VM）。
    pub(super) fn parse_rhs_expr(
        &mut self,
        target_kind: Option<u8>,
    ) -> Result<Result<Place, ()>, CompileError> {
        if target_kind == Some(KIND_REAL) {
            if let Some((v, next_pos)) = self.try_match_int_literal_expr() {
                self.pos = next_pos;
                let r = self.alloc();
                self.emit(OP_LITERAL, r, KIND_REAL, 0, int_to_f32_bits(v));
                return Ok(Ok(Place::Reg(r)));
            }
        }
        self.parse_expr()
    }

    /// 表达式入口＝or 级（优先级 or < and < 一元〔not/负〕；比较/算术二元
    /// =K② 界外——语句位由 [`Self::consume_binary_tail`] 消费并记录）。
    /// Ok(Err(()))=界外表达式（调用方记录）；Err(CompileError)=确定性语法错。
    pub(super) fn parse_expr(&mut self) -> Result<Result<Place, ()>, CompileError> {
        let mut acc = self.parse_and()?;
        while matches!(self.peek(), Some(Tok::Kw("or", _))) {
            self.pos += 1;
            acc = self.emit_shortcircuit(acc, false)?;
        }
        Ok(acc)
    }

    /// and 级（`a and b and c` 左结合——LR 左assoc 树形同构）。
    fn parse_and(&mut self) -> Result<Result<Place, ()>, CompileError> {
        let mut acc = self.parse_not()?;
        while matches!(self.peek(), Some(Tok::Kw("and", _))) {
            self.pos += 1;
            acc = self.emit_shortcircuit(acc, true)?;
        }
        Ok(acc)
    }

    /// 短路 and/or 发射（FUN_6f7e91d0〔and〕/FUN_6f7e9bf0〔or〕转录）。
    /// 调用点=已消费 `and`/`or`、左操作数已求值。发射序：
    /// 〔左已在调用方求值〕`s1=ctr++`；`0x2a|0x29,a=左reg,imm=s1`→释左→
    /// 〔右求值〕本节点 reg=右 reg；`s2=ctr++`；`0x2b,imm=s2`；`0x28,imm=s1`；
    /// `0x0c,a=reg,b=8,imm=0|1`；`0x28,imm=s2`。左假/真短路：右不求值、
    /// 字面量直落结果 reg。任一侧界外→Err（语句位统一记录；发射体回滚随
    /// 函数 doom）。
    fn emit_shortcircuit(
        &mut self,
        acc: Result<Place, ()>,
        is_and: bool,
    ) -> Result<Result<Place, ()>, CompileError> {
        let left_a = match acc {
            Ok(Place::Reg(r)) => Some(r),
            Ok(Place::Slot0) => Some(0),
            Err(()) => None,
        };
        // s1 分配在左求值后、跳转前（引擎序）。
        let s1 = self.jump_slots;
        self.jump_slots += 1;
        if let Some(a) = left_a {
            self.emit(if is_and { OP_JZ } else { OP_JNZ }, a, 0, 0, s1);
            if a != 0 {
                self.free(a);
            }
        }
        let right = self.parse_not()?;
        Ok(match (acc, right) {
            (Ok(_), Ok(rp)) => {
                // 本节点 reg=右 reg（引擎 `this->+0x1c = child24->+0x1c`）。
                let ra = match rp {
                    Place::Reg(r) => r,
                    Place::Slot0 => 0,
                };
                // s2 分配在右求值后（引擎序）。
                let s2 = self.jump_slots;
                self.jump_slots += 1;
                self.emit(OP_JMP, 0, 0, 0, s2);
                self.emit(OP_MARK_SLOT, 0, 0, 0, s1);
                // 短路侧字面量：and→false(0)/or→true(1)，型 8 落结果 reg。
                self.emit(OP_LITERAL, ra, KIND_BOOLEAN, 0, u32::from(!is_and));
                self.emit(OP_MARK_SLOT, 0, 0, 0, s2);
                Ok(rp)
            }
            _ => Err(()),
        })
    }

    /// not 级（优先级 or<and<**not**<比较<加减<乘除模<一元负——`not a == b`
    /// =not(a==b)；JASS 语法形）。发射=0x26 原位（a080 样板+getter 0x26）。
    fn parse_not(&mut self) -> Result<Result<Place, ()>, CompileError> {
        if matches!(self.peek(), Some(Tok::Kw("not", _))) {
            self.pos += 1;
            let place = self.parse_not()?;
            match place {
                Ok(Place::Reg(r)) => {
                    self.emit(OP_NOT, r, 0, 0, 0);
                    Ok(Ok(Place::Reg(r)))
                }
                Ok(Place::Slot0) => {
                    self.emit(OP_NOT, 0, 0, 0, 0);
                    Ok(Ok(Place::Slot0))
                }
                Err(()) => Ok(Err(())),
            }
        } else {
            self.parse_cmp()
        }
    }

    /// 比较级（==/!=/<=/>=/</>——全左结合；op 码=getter 常量表）。
    fn parse_cmp(&mut self) -> Result<Result<Place, ()>, CompileError> {
        let mut acc = self.parse_add()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Op2("==")) => OP_EQ,
                Some(Tok::Op2("!=")) => OP_NE,
                Some(Tok::Op2("<=")) => OP_LE,
                Some(Tok::Op2(">=")) => OP_GE,
                Some(Tok::Op1('<')) => OP_LT,
                Some(Tok::Op1('>')) => OP_GT,
                _ => break,
            };
            self.pos += 1;
            acc = self.emit_binary(acc, op, BinLevel::Add)?;
        }
        Ok(acc)
    }

    /// 加减级。
    fn parse_add(&mut self) -> Result<Result<Place, ()>, CompileError> {
        let mut acc = self.parse_mul()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Op1('+')) => OP_ADD,
                Some(Tok::Op1('-')) => OP_SUB,
                _ => break,
            };
            self.pos += 1;
            acc = self.emit_binary(acc, op, BinLevel::Mul)?;
        }
        Ok(acc)
    }

    /// 乘除模级。
    fn parse_mul(&mut self) -> Result<Result<Place, ()>, CompileError> {
        let mut acc = self.parse_primary()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Op1('*')) => OP_MUL,
                Some(Tok::Op1('/')) => OP_DIV,
                Some(Tok::Op1('%')) => OP_MOD,
                _ => break,
            };
            self.pos += 1;
            acc = self.emit_binary(acc, op, BinLevel::Primary)?;
        }
        Ok(acc)
    }

    /// 二元发射（FUN_6f7e9300 转录）。调用点=已消费运算符、左已求值。
    /// 发射序：`0x13,a=左reg`〔压〕→释左→〔右求值〕alloc 新 reg→
    /// `0x14,a=新reg`〔弹=左值〕→`{op, a=新, b=新, c=右reg}`→释右；
    /// 结果 reg=新 reg（父消费方释放）。任一侧界外→Err（0x13/0x14/发射
    /// 全跳过——函数 doom 回滚收口）。
    fn emit_binary(
        &mut self,
        left: Result<Place, ()>,
        op: u8,
        level: BinLevel,
    ) -> Result<Result<Place, ()>, CompileError> {
        let left_a = match left {
            Ok(Place::Reg(r)) => Some(r),
            Ok(Place::Slot0) => Some(0),
            Err(()) => None,
        };
        if let Some(a) = left_a {
            self.emit(OP_PUSH_ARG, a, 0, 0, 0);
            if a != 0 {
                self.free(a);
            }
        }
        let right = match level {
            BinLevel::Add => self.parse_add()?,
            BinLevel::Mul => self.parse_mul()?,
            BinLevel::Primary => self.parse_primary()?,
        };
        Ok(match (left, right) {
            (Ok(_), Ok(rp)) => {
                let new = self.alloc();
                self.emit(OP_POP_ARG, new, 0, 0, 0);
                let ra = match rp {
                    Place::Reg(r) => r,
                    Place::Slot0 => 0,
                };
                self.emit(op, new, new, ra, 0);
                if ra != 0 {
                    self.free(ra);
                }
                Ok(Place::Reg(new))
            }
            _ => Err(()),
        })
    }

    /// 一元/主表达式级（字面量/标识符/调用/一元负/`function` 引用）。
    fn parse_primary(&mut self) -> Result<Result<Place, ()>, CompileError> {
        let line = self.line();
        match self.peek().cloned() {
            Some(Tok::Int(v)) => {
                self.pos += 1;
                let r = self.alloc();
                self.emit(OP_LITERAL, r, KIND_INTEGER, 0, v as u32);
                Ok(Ok(Place::Reg(r)))
            }
            Some(Tok::Real(v)) => {
                self.pos += 1;
                let r = self.alloc();
                self.emit(OP_LITERAL, r, KIND_REAL, 0, v.to_bits());
                Ok(Ok(Place::Reg(r)))
            }
            Some(Tok::Str(s)) => {
                self.pos += 1;
                let sym = self.symref(&s);
                let r = self.alloc();
                self.emit(OP_LITERAL, r, KIND_STRING, 0, sym);
                Ok(Ok(Place::Reg(r)))
            }
            Some(Tok::Kw("true", _)) | Some(Tok::Kw("false", _)) => {
                let v = matches!(self.peek(), Some(Tok::Kw("true", _)));
                self.pos += 1;
                let r = self.alloc();
                self.emit(OP_LITERAL, r, KIND_BOOLEAN, 0, u32::from(v));
                Ok(Ok(Place::Reg(r)))
            }
            Some(Tok::Kw("null", _)) => {
                self.pos += 1;
                let r = self.alloc();
                // null 基型 id=2（E-0211 增补K⑥ §2/§5①：NodeNull 构造器基值
                // +0x10=2，发射器 FUN_6f7e9b80=0x0c,b=*(byte*)(+0x10)——引擎
                // 唯一「读节点型」发射体）。旧 b=0 → 槽型 0 → 0x13 压栈门
                // FUN_6f7f30c0 committed==0→码 6（Booty Bay main
                // ForceEnumPlayers(null) 实参停点根因）。有意偏差登记（K⑥ §7⑦）：
                // 引擎编译期在 call 语境注入形参 id（7/3/…），本侧恒发 2——
                // 门（2≠0 过）/编组（'H' 值 0 透传/'C' 不配对传 0）/0x1a 比较
                // 值等/0x11 重铸四消费路径逐条等价，非逐字节对等。
                self.emit(OP_LITERAL, r, KIND_NULL, 0, 0);
                Ok(Ok(Place::Reg(r)))
            }
            Some(Tok::Op1('-')) => {
                self.pos += 1;
                let place = self.parse_primary()?;
                match place {
                    Ok(Place::Reg(r)) => {
                        self.emit(OP_NEG, r, 0, 0, 0);
                        Ok(Ok(Place::Reg(r)))
                    }
                    Ok(Place::Slot0) => {
                        self.emit(OP_NEG, 0, 0, 0, 0);
                        Ok(Ok(Place::Slot0))
                    }
                    Err(()) => Ok(Err(())),
                }
            }
            Some(Tok::Kw("function", _)) => {
                // `function F` 代码引用表达式（增补M：发射体 FUN_6f7e9130
                // 转录——alloc reg；`0x0f{a=reg, b=节点+0x10 字节, imm=symref}`；
                // b=记录位〔装载遍/解释器 0x0f 臂均不消费——产品=0〕；
                // 解释器臂装 slot[a]={型:3, 值:FuncAddr 进入字}）。
                self.pos += 1;
                let name = self.ident()?;
                let sym = self.symref(&name);
                let r = self.alloc();
                self.emit(OP_CODE_REF, r, 0, 0, sym);
                Ok(Ok(Place::Reg(r)))
            }
            Some(Tok::Op1('(')) => {
                // 括号分组（LR 文法层——42 构造器表无括号节点=纯分组，
                // 内表达式按其节点序发射，引擎语义下 `(e)` ≡ `e`）。内表达式
                // 界外或括号内二元尾→平衡消费到 `)` 后界外返回。
                self.pos += 1;
                let inner = self.parse_expr()?;
                match inner {
                    Ok(place) if self.eat_op1(')') => Ok(Ok(place)),
                    _ => {
                        self.consume_to_close_paren();
                        Ok(Err(()))
                    }
                }
            }
            Some(Tok::Ident(name)) => {
                self.pos += 1;
                if matches!(self.peek(), Some(Tok::Op1('('))) {
                    self.pos += 1;
                    let (argc, _ok) = self.parse_args(&name, "调用实参表达式", FN_CALL, line)?;
                    let sym = self.symref(&name);
                    if (self.opts.is_native)(&name) {
                        self.emit(OP_NATIVE_CALL, 0, 0, 0, sym);
                        Ok(Ok(Place::Slot0))
                    } else {
                        self.emit(OP_JASS_CALL, 0, 0, 0, sym);
                        if argc != 0 {
                            self.emit(OP_POP_ARGS, argc, 0, 0, 0);
                        }
                        Ok(Ok(Place::Slot0))
                    }
                } else if matches!(self.peek(), Some(Tok::Op1('['))) {
                    // 数组元素读（增补O——FUN_6f7ea0e0 数组支转录：索引子
                    // codegen→alloc 目的 reg→`0x10{a=目的, b=索引reg,
                    // c=声明型}, imm=symref`）。
                    self.pos += 1;
                    let idx = self.parse_expr()?;
                    if !self.eat_op1(']') {
                        self.note_unsupported(
                            line,
                            "数组元素读下标",
                            FN_VAR,
                            format!("`{name}[…]`"),
                        );
                        return Ok(Err(()));
                    }
                    let kind = self
                        .locals
                        .get(&name)
                        .copied()
                        .or_else(|| self.globals.get(&name).map(|(k, _)| *k))
                        .unwrap_or(0);
                    let sym = self.symref(&name);
                    match idx {
                        Ok(Place::Reg(ir)) => {
                            let dst = self.alloc();
                            self.emit(OP_ARRAY_READ, dst, ir, kind, sym);
                            if ir != 0 {
                                self.free(ir);
                            }
                            Ok(Ok(Place::Reg(dst)))
                        }
                        Ok(Place::Slot0) => {
                            let dst = self.alloc();
                            self.emit(OP_ARRAY_READ, dst, 0, kind, sym);
                            Ok(Ok(Place::Reg(dst)))
                        }
                        Err(()) => {
                            self.note_unsupported(
                                line,
                                "数组元素读下标",
                                FN_VAR,
                                format!("`{name}[…]`"),
                            );
                            Ok(Err(()))
                        }
                    }
                } else {
                    // 变量读：局部优先全局回落（0x0e 臂双查同序）。
                    let kind = self
                        .locals
                        .get(&name)
                        .copied()
                        .or_else(|| self.globals.get(&name).map(|(k, _)| *k));
                    let sym = self.symref(&name);
                    let r = self.alloc();
                    self.emit(OP_VAR_READ, r, kind.unwrap_or(0), 0, sym);
                    Ok(Ok(Place::Reg(r)))
                }
            }
            _ => {
                // 界外表达式形态（二元运算头等）：消费本 token；交调用方记录。
                if self.bump().is_none() {
                    return Err(CompileError::Parse {
                        line,
                        what: format!("{}: 表达式意外终止", self.file),
                    });
                }
                Ok(Err(()))
            }
        }
    }

    /// 界外实参消费：到本调用层的 `)` 或 `,` 止（保守平衡括号）。
    fn skip_to_call_end(&mut self) {
        let mut depth = 0i32;
        while let Some(t) = self.peek() {
            match t {
                Tok::Op1('(') => depth += 1,
                Tok::Op1(')') => {
                    if depth == 0 {
                        return;
                    }
                    depth -= 1;
                }
                Tok::Op1(',') if depth == 0 => return,
                Tok::Kw("set", _)
                | Tok::Kw("call", _)
                | Tok::Kw("return", _)
                | Tok::Kw("endfunction", _) => return,
                _ => {}
            }
            self.pos += 1;
        }
    }

    /// 括号内界外残余消费：平衡到本层 `)`（含之）；EOF 容忍（调用方已
    /// 界外返回，语句级消费继续）。
    fn consume_to_close_paren(&mut self) {
        let mut depth = 0i32;
        while let Some(t) = self.peek() {
            match t {
                Tok::Op1('(') => depth += 1,
                Tok::Op1(')') => {
                    if depth == 0 {
                        self.pos += 1;
                        return;
                    }
                    depth -= 1;
                }
                _ => {}
            }
            self.pos += 1;
        }
    }

    /// 表达式成功求值后的二元运算尾（`a op b`=界外——NodeAdd 族 vt+8 桩
    /// 未定位）：消费运算符+右操作数到边界；返回 true=已消费（调用方记录
    /// CompileUnsupported 并回滚所在函数/语句）。
    pub(super) fn consume_binary_tail(&mut self, stmt_scope: bool) -> bool {
        let is_bin = matches!(
            self.peek(),
            Some(Tok::Op1(c)) if matches!(c, '+' | '-' | '*' | '/' | '%' | '<' | '>' | '=' | '!' | '&' | '|')
        ) || matches!(self.peek(), Some(Tok::Op2(_)));
        if !is_bin {
            return false;
        }
        self.pos += 1;
        if stmt_scope {
            self.skip_statement();
        } else {
            self.skip_to_call_end();
        }
        true
    }

    /// 语句头/域尾止（函数体内跳过界外语句）。**遇关键字即停**——结构字
    /// （array/boolean/then/else 等）同为下一构造的起点，停集不全会把
    /// globals 尾段整吞（`trigger array X` 实测坑）；**表达式内运算关键字
    /// 例外**（true/false/null 值字面——`set a[i] = true` 尾部实测；and/or/
    /// not——`return f(…) == … and …` 比较尾消费实测：停在那里会留悬垂
    /// token，语句位再遇=确定性语法错假阳；五者均不能起语句，消费安全）。
    pub(super) fn skip_statement(&mut self) {
        while let Some(t) = self.peek() {
            if matches!(
                t,
                Tok::Kw(k, _)
                    if !matches!(
                        *k,
                        "true" | "false" | "null" | "and" | "or" | "not"
                    )
            ) {
                return;
            }
            self.pos += 1;
        }
    }

    /// 实参表（含界外元素→false）。返回（argc, ok）。
    pub(super) fn parse_args(
        &mut self,
        callee: &str,
        what: &'static str,
        anchor: u32,
        line: usize,
    ) -> Result<(u8, bool), CompileError> {
        // 已消费 `(`；解析到 `)`。
        let mut ok = true;
        let mut argc: u8 = 0;
        if !self.eat_op1(')') {
            loop {
                let wants_real = self
                    .real_params
                    .get(callee)
                    .and_then(|params| params.get(argc as usize))
                    .copied()
                    .unwrap_or(false);
                let fold = wants_real && self.try_match_int_literal_expr().is_some();
                // E-0211 K⑥. Fold integer literals and coerce other argument
                // values at the push site, while their evaluated slot is live.
                let value = if fold {
                    self.parse_rhs_expr(Some(KIND_REAL))?
                } else {
                    self.parse_expr()?
                };
                match value {
                    Ok(Place::Reg(r)) => {
                        if wants_real && !fold {
                            self.emit(0x17, r, 0, 0, 0);
                        }
                        self.emit(OP_PUSH_ARG, r, 0, 0, 0);
                        self.free(r);
                        if self.consume_binary_tail(false) {
                            ok = false;
                        }
                    }
                    Ok(Place::Slot0) => {
                        if wants_real {
                            self.emit(0x17, 0, 0, 0, 0);
                        }
                        self.emit(OP_PUSH_ARG, 0, 0, 0, 0);
                        if self.consume_binary_tail(false) {
                            ok = false;
                        }
                    }
                    Err(()) => {
                        self.skip_to_call_end();
                        ok = false;
                    }
                }
                argc = argc.wrapping_add(1);
                if self.eat_op1(',') {
                    continue;
                }
                self.expect_op1(')')?;
                break;
            }
        }
        if !ok {
            self.note_unsupported(line, what, anchor, "实参含界外表达式".into());
        }
        Ok((argc, ok))
    }
}
