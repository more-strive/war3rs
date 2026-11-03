//! # w3jass
//!
//! JASS 脚本前端：词法 → 语法 → AST → 类型检查。
//!
//! 验收基准是官方语料（TFT 安装 war3.mpq 的 `Scripts\common.j` / `Blizzard.j` /
//! `common.ai` / `demo.ai`）——**生产级 JASS 必须零诊断通过**（语法 + 语义两层），
//! 统计数锁定在 [`tests/real_scripts`]。方言按 pjass 语义对齐（1.26），
//! 后续字节码 / VM 都以这里的 AST 为输入。
//!
//! 设计约束：**零依赖**（诊断与 AST 都是自有类型），不绑定任何工具链细节。

pub mod ast;
pub mod lexer;
pub mod parser;
pub mod tycheck;

pub use ast::{
    BinOp, Decl, Expr, ExprKind, FuncDecl, GlobalDecl, LocalDecl, NativeDecl, Param, Program,
    Signature, Stats, Stmt, TypeDecl, UnOp,
};
pub use lexer::{Spanned, Tok};
pub use parser::parse;
pub use tycheck::check;

/// 一条诊断（词法/语法错误）。行号 1 起；0 = 无法定位
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub line: u32,
    pub msg: String,
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "第 {} 行：{}", self.line, self.msg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lexer_token_kinds() {
        let toks = lexer::lex("set x = 'A000' // c\nif x <= 4.5").unwrap();
        assert_eq!(
            toks.iter().map(|s| &s.tok).collect::<Vec<_>>(),
            vec![
                &Tok::KwSet,
                &Tok::Ident("x".into()),
                &Tok::Assign,
                &Tok::FourCC(*b"A000"),
                &Tok::KwIf,
                &Tok::Ident("x".into()),
                &Tok::Le,
                &Tok::Real(4.5),
            ]
        );
    }

    #[test]
    fn lexer_lines_and_strings() {
        let toks = lexer::lex("a\nb \"x\\\"y\" c").unwrap();
        assert_eq!(toks[0].line, 1);
        assert_eq!(toks[1].line, 2);
        assert_eq!(toks[2].line, 2);
        assert!(matches!(&toks[2].tok, Tok::Str(s) if s == "x\"y"));
        // 注释里的任何符号都不产出
        let toks = lexer::lex("a // \"未闭合也没关系\nb").unwrap();
        assert_eq!(toks.len(), 2);
    }

    #[test]
    fn lexer_rejects_bad_input() {
        assert!(lexer::lex("a 'AB").is_err()); // 字符码未闭合
        assert!(lexer::lex("a $zz").is_err()); // $ 后非十六进制
        assert!(lexer::lex("a @ b").is_err()); // 非法字符
    }

    #[test]
    fn real_and_hex_forms() {
        let t = |src: &str| lexer::lex(src).unwrap().remove(0).tok;
        assert_eq!(t("42"), Tok::Int(42));
        assert_eq!(t("$FF"), Tok::Int(255));
        assert_eq!(t("0x10"), Tok::Int(16));
        assert_eq!(t("4."), Tok::Real(4.0));
        assert_eq!(t("0.08"), Tok::Real(0.08));
        // 省前导零实数（DotA war3map.j 实证：TriggerRegisterTimerEvent(t,.1,true)）
        assert_eq!(t(".1"), Tok::Real(0.1));
        assert_eq!(t(".05"), Tok::Real(0.05));
        assert_eq!(t(".0"), Tok::Real(0.0));
        // 孤立点仍是非法字符
        assert!(lexer::lex("a . b").is_err());
    }
}
