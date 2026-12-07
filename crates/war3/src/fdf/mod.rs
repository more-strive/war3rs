//! FDF（Frame Definition）结构解析——P0 产品切片。
//!
//! 证据锚：docs/EVIDENCE.md E-0010（66 档语料全量归纳，文法缺口 0/模板未闭合 0）、
//! E-0014（Game.dll 词法/分发机制）、E-0016/0019（帧型注册与创建管线）。
//! 本模块实现**结构层**：语句/块/继承/值形状；属性语义（1179 名）与逐 token
//! 处理器行为未取证（E-0019 未决），故值一律保留字面，不解释。
//! 文法（E-0010 §顶层/块内归纳）：
//! ```text
//! 文档   := 语句*
//! 语句   := IncludeFile STR [,]
//!        | Frame STR STR [继承] 块
//!        | (Texture|String) STR [继承] 块
//!        | StringList 块
//! 继承   := INHERITS [WITHCHILDREN] STR
//! 块     := { 条目* }
//! 条目   := Layer STR 块 | Frame 语句体 | (Texture|String) [STR] [继承] 块
//!        | 属性（IDENT 值列表，逗号分隔，旗标=无值）
//! ```

pub mod apply;
pub mod cframe;
pub mod dfa;
pub mod fields;
/// 帧体标志位常量（无 `render` 门：`glue`/`menuflow` 直接消费）。
pub mod frameflags;
pub mod frontend;
pub mod instantiate;
pub mod layout;
pub mod lexer;
pub mod native;
pub mod registry;
pub mod slot55;
pub mod tree;
pub mod value;

use lexer::Token;

/// 解析错误（文件行号 + 消息）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub message: String,
}

fn err(line: usize, message: impl Into<String>) -> ParseError {
    ParseError {
        line,
        message: message.into(),
    }
}

/// 属性值（字面保留，语义不解释——E-0019 未决）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Str(String),
    Num(String),
    Ident(String),
}

/// INHERITS 子句（E-0010 语料；WITHCHILDREN 差异语义未取证）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inherits {
    pub template: String,
    pub with_children: bool,
}

/// Frame 声明（类型串不校验注册面——语料 23 型/注册 32 型/GLUE 变体并存，E-0016）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameDecl {
    pub kind: String,
    pub name: String,
    pub inherits: Option<Inherits>,
    pub body: Block,
}

/// Texture/String 模板或嵌套元素（嵌套时名可省，语料实证）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElementKind {
    Texture,
    String,
}

impl ElementKind {
    fn as_str(self) -> &'static str {
        match self {
            ElementKind::Texture => "Texture",
            ElementKind::String => "String",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElementDecl {
    pub kind: ElementKind,
    pub name: Option<String>,
    pub inherits: Option<Inherits>,
    pub body: Block,
}

/// 块内条目。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    /// Layer "名" { … } 命名层容器（SimpleInfoPanel/ReplayPanel 实证）。
    Layer {
        name: String,
        body: Block,
    },
    Frame(FrameDecl),
    Element(ElementDecl),
    /// 属性/旗标：值列表（旗标为空表）。值间逗号分隔（SetPoint 五值形态）。
    Property {
        name: String,
        values: Vec<Value>,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Block {
    pub entries: Vec<Entry>,
}

/// StringList 条目：标识符 + 值（语料形状为单个串）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StringListEntry {
    pub ident: String,
    pub values: Vec<Value>,
}

/// 顶层语句。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stmt {
    IncludeFile { path: String },
    Frame(FrameDecl),
    Template(ElementDecl),
    StringList(Vec<StringListEntry>),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Document {
    pub stmts: Vec<Stmt>,
}

struct Parser {
    toks: Vec<(Token, usize)>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.toks.get(self.pos).map(|(t, _)| t)
    }

    fn line(&self) -> usize {
        self.toks
            .get(self.pos)
            .or_else(|| self.toks.last())
            .map(|(_, l)| *l)
            .unwrap_or(0)
    }

    fn bump(&mut self) -> Token {
        let t = self.toks[self.pos].0.clone();
        self.pos += 1;
        t
    }

    fn eat_comma(&mut self) {
        if matches!(self.peek(), Some(Token::Comma)) {
            self.pos += 1;
        }
    }

    fn expect_str(&mut self, what: &str) -> Result<String, ParseError> {
        match self.peek() {
            Some(Token::Str(s)) => {
                let s = s.clone();
                self.pos += 1;
                Ok(s)
            }
            other => Err(err(self.line(), format!("期望串({what})，遇 {other:?}"))),
        }
    }

    fn expect_lbrace(&mut self) -> Result<(), ParseError> {
        match self.peek() {
            Some(Token::LBrace) => {
                self.pos += 1;
                Ok(())
            }
            other => Err(err(self.line(), format!("期望 {{，遇 {other:?}"))),
        }
    }

    /// [INHERITS [WITHCHILDREN] STR]
    fn parse_inherits(&mut self) -> Result<Option<Inherits>, ParseError> {
        if !matches!(self.peek(), Some(Token::Ident(id)) if id == "INHERITS") {
            return Ok(None);
        }
        self.pos += 1;
        let with_children = if matches!(self.peek(), Some(Token::Ident(id)) if id == "WITHCHILDREN")
        {
            self.pos += 1;
            true
        } else {
            false
        };
        let template = self.expect_str("INHERITS 模板名")?;
        Ok(Some(Inherits {
            template,
            with_children,
        }))
    }

    /// Frame STR STR [继承] 块
    fn parse_frame(&mut self) -> Result<FrameDecl, ParseError> {
        self.pos += 1; // Frame
        let kind = self.expect_str("Frame 类型")?;
        let name = self.expect_str("Frame 名")?;
        let inherits = self.parse_inherits()?;
        let body = self.parse_block()?;
        Ok(FrameDecl {
            kind,
            name,
            inherits,
            body,
        })
    }

    /// (Texture|String) [STR] [继承] 块（顶层有名，嵌套可省名）
    fn parse_element(&mut self, top_level: bool) -> Result<ElementDecl, ParseError> {
        let kind = match self.bump() {
            Token::Ident(id) if id == "Texture" => ElementKind::Texture,
            Token::Ident(id) if id == "String" => ElementKind::String,
            t => return Err(err(self.line(), format!("期望 Texture/String，遇 {t:?}"))),
        };
        let name = match self.peek() {
            Some(Token::Str(_)) => Some(self.expect_str("元素名")?),
            _ => None,
        };
        if top_level && name.is_none() {
            return Err(err(self.line(), "顶层 Texture/String 必须有名（语料实证）"));
        }
        let inherits = self.parse_inherits()?;
        let body = self.parse_block()?;
        Ok(ElementDecl {
            kind,
            name,
            inherits,
            body,
        })
    }

    /// { 条目* }
    fn parse_block(&mut self) -> Result<Block, ParseError> {
        self.expect_lbrace()?;
        let mut entries = Vec::new();
        loop {
            match self.peek().cloned() {
                None => return Err(err(self.line(), "块未闭合")),
                Some(Token::RBrace) => {
                    self.pos += 1;
                    return Ok(Block { entries });
                }
                Some(Token::Ident(id)) if id == "Layer" => {
                    self.pos += 1;
                    let name = self.expect_str("Layer 名")?;
                    let body = self.parse_block()?;
                    entries.push(Entry::Layer { name, body });
                }
                Some(Token::Ident(id)) if id == "Frame" => {
                    entries.push(Entry::Frame(self.parse_frame()?));
                }
                Some(Token::Ident(id)) if id == "Texture" || id == "String" => {
                    entries.push(Entry::Element(self.parse_element(false)?));
                }
                Some(Token::Ident(name)) => {
                    let stmt_line = self.line();
                    self.pos += 1;
                    let values = self.parse_values(stmt_line)?;
                    entries.push(Entry::Property { name, values });
                }
                other => {
                    return Err(err(self.line(), format!("块内期望条目，遇 {other:?}")));
                }
            }
        }
    }

    /// 属性值列表。**行纪律规则**（语料实证）：一条语句占一行，值间与句尾均以
    /// `,` 分隔；语句边界 = 换行后的 token（1031 处「逗号后标识符」全在同行的
    /// SetPoint 锚点值实证，E-0010 语料 + 本轮扫描）。Game.dll 原解析器为 token
    /// 流驱动（行无关），本规则与其在语料面等价（测试锚定），全等价待处理器
    /// 注册表取证（E-0019 未决）。
    fn parse_values(&mut self, stmt_line: usize) -> Result<Vec<Value>, ParseError> {
        let mut values = Vec::new();
        loop {
            // 换行后的 token 属于下一条语句
            if let Some((_, l)) = self.toks.get(self.pos) {
                if *l > stmt_line {
                    return Ok(values);
                }
            } else {
                return Ok(values);
            }
            match self.peek().cloned() {
                Some(Token::Comma) => {
                    self.pos += 1;
                    // 逗号后换行/`}`/`{` → 语句结束；同行则继续读下一值
                    match self.toks.get(self.pos) {
                        None => return Ok(values),
                        Some((_, l)) if *l > stmt_line => return Ok(values),
                        Some((Token::LBrace, _)) | Some((Token::RBrace, _)) => return Ok(values),
                        _ => continue,
                    }
                }
                Some(Token::LBrace) | Some(Token::RBrace) | None => return Ok(values),
                Some(Token::Str(s)) => {
                    self.pos += 1;
                    values.push(Value::Str(s));
                }
                Some(Token::Num(n)) => {
                    self.pos += 1;
                    values.push(Value::Num(n));
                }
                Some(Token::Ident(id)) => {
                    // 值位标识符（枚举实参，如 Anchor TOPLEFT 的 TOPLEFT）
                    self.pos += 1;
                    values.push(Value::Ident(id));
                }
            }
        }
    }

    fn parse_document(&mut self) -> Result<Document, ParseError> {
        let mut stmts = Vec::new();
        loop {
            match self.peek().cloned() {
                None => return Ok(Document { stmts }),
                Some(Token::Ident(id)) if id == "IncludeFile" => {
                    self.pos += 1;
                    let path = self.expect_str("IncludeFile 路径")?;
                    self.eat_comma();
                    stmts.push(Stmt::IncludeFile { path });
                }
                Some(Token::Ident(id)) if id == "Frame" => {
                    stmts.push(Stmt::Frame(self.parse_frame()?));
                }
                Some(Token::Ident(id)) if id == "Texture" || id == "String" => {
                    stmts.push(Stmt::Template(self.parse_element(true)?));
                }
                Some(Token::Ident(id)) if id == "StringList" => {
                    self.pos += 1;
                    let entries = self.parse_string_list()?;
                    stmts.push(Stmt::StringList(entries));
                }
                Some(other) => {
                    return Err(err(self.line(), format!("顶层期望语句，遇 {other:?}")));
                }
            }
        }
    }

    fn parse_string_list(&mut self) -> Result<Vec<StringListEntry>, ParseError> {
        self.expect_lbrace()?;
        let mut entries = Vec::new();
        loop {
            match self.peek().cloned() {
                None => return Err(err(self.line(), "StringList 未闭合")),
                Some(Token::RBrace) => {
                    self.pos += 1;
                    return Ok(entries);
                }
                Some(Token::Ident(ident)) => {
                    let stmt_line = self.line();
                    self.pos += 1;
                    let values = self.parse_values(stmt_line)?;
                    entries.push(StringListEntry { ident, values });
                }
                other => {
                    return Err(err(self.line(), format!("StringList 条目异常 {other:?}")));
                }
            }
        }
    }
}

/// 解析一份 FDF 文档（文本原样，BOM 自动剥离）。
pub fn parse(text: &str) -> Result<Document, ParseError> {
    let toks = lexer::tokenize(text).map_err(|e| err(e.line, format!("词法错误 {:?}", e.ch)))?;
    let mut p = Parser { toks, pos: 0 };
    p.parse_document()
}

impl ElementDecl {
    pub fn kind_name(&self) -> &'static str {
        self.kind.as_str()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 语料实文形状（E-0010 §二摘录）。
    #[test]
    fn parses_dialogwar3_shape() {
        let text = concat!(
            "// -- INCLUDE FILES\n",
            "IncludeFile \"UI\\FrameDef\\Glue\\StandardTemplates.fdf\",\n",
            "Frame \"DIALOG\" \"DialogWar3\" {\n",
            "    Height 0.2,\n",
            "    Width 0.35,\n",
            "    DialogBackdrop \"DialogBackdrop\",\n",
            "    Frame \"BACKDROP\" \"DialogBackdrop\" {\n",
            "        UseActiveContext,\n",
            "    }\n",
            "}\n",
        );
        let doc = parse(text).unwrap();
        assert_eq!(doc.stmts.len(), 2);
        match &doc.stmts[1] {
            Stmt::Frame(f) => {
                assert_eq!(f.kind, "DIALOG");
                assert_eq!(f.name, "DialogWar3");
                assert!(f.inherits.is_none());
                // Height/Width/DialogBackdrop 三属性 + 嵌套 Frame = 4 条目
                assert_eq!(f.body.entries.len(), 4);
            }
            other => panic!("形态不符 {other:?}"),
        }
    }

    /// INHERITS/WITHCHILDREN/SetPoint 多值（ListBoxWar3.fdf 实文形状）。
    #[test]
    fn parses_inherits_and_setpoint() {
        let text = concat!(
            "Frame \"CONTROL\" \"ListBoxWar3\" {\n",
            "    Frame \"SCROLLBAR\" \"ListScrollBar\" INHERITS WITHCHILDREN \"T\" {\n",
            "        SetPoint TOPRIGHT, \"ListBoxWar3\", TOPRIGHT, 0.0, 0.0,\n",
            "    }\n",
            "}\n",
        );
        let doc = parse(text).unwrap();
        match &doc.stmts[0] {
            Stmt::Frame(f) => match &f.body.entries[0] {
                Entry::Frame(nested) => {
                    let inh = nested.inherits.as_ref().unwrap();
                    assert_eq!(inh.template, "T");
                    assert!(inh.with_children);
                    match &nested.body.entries[0] {
                        Entry::Property { name, values } => {
                            assert_eq!(name, "SetPoint");
                            assert_eq!(values.len(), 5);
                            assert_eq!(values[0], Value::Ident("TOPRIGHT".into()));
                            assert_eq!(values[4], Value::Num("0.0".into()));
                        }
                        other => panic!("{other:?}"),
                    }
                }
                other => panic!("{other:?}"),
            },
            other => panic!("{other:?}"),
        }
    }

    /// 顶层 Texture/String 模板与 StringList（ResourceBar/GlobalStrings 形状）。
    #[test]
    fn parses_templates_and_stringlist() {
        let text = concat!(
            "Texture \"ResourceBarIconTemplate\" {\n",
            "    Width 0.01640625,\n",
            "}\n",
            "StringList {\n",
            "    ACCEPT \"接受\",\n",
            "}\n",
        );
        let doc = parse(text).unwrap();
        assert!(matches!(doc.stmts[0], Stmt::Template(_)));
        match &doc.stmts[1] {
            Stmt::StringList(entries) => {
                assert_eq!(entries[0].ident, "ACCEPT");
                assert_eq!(entries[0].values, vec![Value::Str("接受".into())]);
            }
            other => panic!("{other:?}"),
        }
    }

    /// 嵌套无名 Texture INHERITS（ResourceBar.fdf 实文形状）。
    #[test]
    fn parses_nested_inherit_element() {
        let text = concat!(
            "Frame \"SIMPLEFRAME\" \"F\" {\n",
            "    Texture INHERITS \"ResourceBarIconTemplate\" {\n",
            "        Anchor TOPLEFT, 0.0000, -0.003125,\n",
            "        File \"GoldIcon\",\n",
            "    }\n",
            "}\n",
        );
        let doc = parse(text).unwrap();
        match &doc.stmts[0] {
            Stmt::Frame(f) => match &f.body.entries[0] {
                Entry::Element(e) => {
                    assert_eq!(e.name, None);
                    assert_eq!(
                        e.inherits.as_ref().unwrap().template,
                        "ResourceBarIconTemplate"
                    );
                }
                other => panic!("{other:?}"),
            },
            other => panic!("{other:?}"),
        }
    }
}
