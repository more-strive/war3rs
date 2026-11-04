//! parser 回归（原内嵌测试随 §4.1 拆分迁出，行为零变化）。

use super::*;

fn parse_ok(src: &str) -> Program {
    parse(src).unwrap_or_else(|e| panic!("{e:?}"))
}

#[test]
fn full_feature_smoke() {
    let p = parse_ok(
        r#"
type myhandle extends handle

constant native ConvertRace takes integer i returns race

globals
integer g_top = $FF
constant real PI = 3.14
integer array g_buf
endglobals

function Sum takes integer n, integer acc returns integer
local integer i = 0
loop
    exitwhen i >= n
    set acc = acc + i
    set i = i + 1
endloop
return acc
endfunction

function UseAll takes nothing returns nothing
local integer fourcc = 'AHwe'
local real half = 4. - 3.5
if fourcc == 0x41487765 and half > 0. then
    call BJDebugMsg("sum=" + I2S(Sum(3, 0)))
elseif not (half < 0.) then
    debug call Print("nope")
else
    set g_buf[0] = -1
endif
endfunction
"#,
    );
    let s = p.stats();
    assert_eq!((s.types, s.natives, s.functions, s.globals), (1, 1, 2, 3));
    // 逐形态抽检
    match &p.decls[2] {
        Decl::Globals(g) => {
            assert!(g[0].init.is_some());
            assert!(g[1].constant);
            assert!(g[2].array);
        }
        _ => panic!("decls[2] 应是 globals"),
    }
    match &p.decls[3] {
        Decl::Function(f) => {
            assert_eq!(f.sig.params.len(), 2);
            assert!(f.body.iter().any(|s| matches!(s, Stmt::Loop(_))));
            assert_eq!(f.locals.len(), 1);
        }
        _ => panic!("decls[3] 应是 function"),
    }
    match &p.decls[4] {
        Decl::Function(f) => {
            // 局部变量在 body 之前收进 locals，body[0] 直接是 if
            assert_eq!(f.locals.len(), 2);
            match &f.body[0] {
                Stmt::If(i) => {
                    assert_eq!(i.else_ifs.len(), 1);
                    assert!(!i.else_.is_empty());
                }
                s => panic!("body[0] 应是 if，实为 {s:?}"),
            }
        }
        _ => panic!("decls[4] 应是 function"),
    }
}

#[test]
fn precedence_matches_pjass() {
    // or < and < cmp < add < mul < unary
    let p = parse_ok("function F takes nothing returns boolean\nreturn not 1 * 2 + 3 == 4 and 5 > 2 or false\nendfunction");
    match &p.decls[0] {
        Decl::Function(f) => match &f.body[0] {
            Stmt::Return {
                value:
                    Some(Expr {
                        kind: ExprKind::Binary { op: BinOp::Or, .. },
                        ..
                    }),
                ..
            } => {}
            other => panic!("顶层应为 or，实为 {other:?}"),
        },
        _ => panic!(),
    }
}

#[test]
fn fourcc_and_hex_values() {
    let p = parse_ok("function F takes nothing returns integer\nreturn 'AB'\nendfunction");
    match &p.decls[0] {
        Decl::Function(f) => match &f.body[0] {
            Stmt::Return {
                value:
                    Some(Expr {
                        kind: ExprKind::FourCC(code),
                        ..
                    }),
                ..
            } => {
                assert_eq!(code, &[b'A', b'B', 0, 0]);
            }
            other => panic!("{other:?}"),
        },
        _ => panic!(),
    }
}

#[test]
fn syntax_errors_report_lines() {
    let e =
        parse("function F takes nothing returns nothing\n    set = 3\nendfunction").unwrap_err();
    assert!(e.iter().any(|d| d.line == 2), "{e:?}");
    // 未闭合的 globals 报行号
    let e = parse("globals\n    integer x\n").unwrap_err();
    assert!(!e.is_empty());
}

#[test]
fn bare_return_and_null() {
    // demo.ai:152 的真实写法：return 后行注释，下一行照常是语句
    let p = parse_ok(
        "function F takes nothing returns nothing\n    local integer i = null\nreturn //out of date\ncall Foo()\nendfunction",
    );
    match &p.decls[0] {
        Decl::Function(f) => {
            assert!(matches!(
                &f.locals[0].init,
                Some(Expr {
                    kind: ExprKind::Null,
                    ..
                })
            ));
            assert!(matches!(&f.body[0], Stmt::Return { value: None, .. }));
            assert!(matches!(&f.body[1], Stmt::Call(_)));
        }
        _ => panic!(),
    }
}

#[test]
fn takes_nothing_returns_nothing_roundtrip() {
    let p = parse_ok("native noop takes nothing returns nothing");
    match &p.decls[0] {
        Decl::Native(n) => {
            assert!(n.sig.params.is_empty());
            assert!(n.sig.returns.is_none());
            assert!(!n.constant);
        }
        _ => panic!(),
    }
}
