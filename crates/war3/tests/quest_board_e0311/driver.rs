//! E-0311 驱动小工具（`battle_quest_board_e0311` 子模块）：探针 `m.call` 游标、观察值登记与
//! 「观察名集＝探针预期名集、逐名按 32 位位型归一比较」的收口。

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

use super::harness::{norm, Env, Py};
use super::probe::{Call, Expected};

/// 探针 `m.call` 调用点游标（单段运行体内，源序；VA 不符即驱动与探针漂移）。
pub struct Cursor<'a> {
    calls: &'a [Call],
    pos: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(calls: &'a [Call]) -> Self {
        Cursor { calls, pos: 0 }
    }
    fn peek(&self, va: u32) -> &Call {
        let c = self
            .calls
            .get(self.pos)
            .unwrap_or_else(|| panic!("驱动多读：探针 L0x{va:X} 调用点已尽"));
        assert_eq!(
            c.va, va,
            "驱动与探针调用序漂移：探针 L{} 期望 0x{va:X}，实为 0x{:X}",
            c.line, c.va
        );
        c
    }
    /// 读实参并前进。
    pub fn take(&mut self, va: u32, env: &Env) -> Vec<Py> {
        let a = self.peek(va).args(env);
        self.pos += 1;
        a
    }
    /// 只读实参（循环体调用点在循环内反复读）。
    pub fn peek_args(&self, va: u32, env: &Env) -> Vec<Py> {
        self.peek(va).args(env)
    }
    /// 前进一格。
    pub fn advance(&mut self) {
        self.pos += 1;
    }
    /// 断言下一个调用点的 VA 并跳过（rig 构造/辅助函数体等无产品对应的调用）。
    pub fn skip(&mut self, va: u32) {
        self.peek(va);
        self.pos += 1;
    }
    pub fn done(&self) -> bool {
        self.pos == self.calls.len()
    }
}

pub type Got = BTreeMap<String, Py>;

pub fn rec(got: &mut Got, name: &str, v: Py) {
    assert!(
        got.insert(name.to_string(), v).is_none(),
        "驱动重复登记 {name}"
    );
}

pub fn ints(values: &[u32]) -> Py {
    Py::List(values.iter().map(|v| Py::i(*v as i64)).collect())
}

/// (u32 位型, …) 元组。
pub fn tup(values: &[Py]) -> Py {
    Py::Tuple(values.to_vec())
}

/// `Option` 观测：`None`／`Some(值)`。
pub fn opt(v: Option<Py>) -> Py {
    v.unwrap_or(Py::None)
}

/// 名集相等＋逐名归一比较；任一失败即 panic 并列出全部不一致项。
pub fn compare(section: &str, got: &Got, expected: &[Expected]) {
    let mut exp: BTreeMap<String, (Py, usize)> = BTreeMap::new();
    for e in expected {
        assert!(
            exp.insert(e.name.clone(), (e.exp.clone(), e.line))
                .is_none(),
            "{section}: 探针检查名重复 {}",
            e.name
        );
    }
    let got_names: BTreeSet<&String> = got.keys().collect();
    let exp_names: BTreeSet<&String> = exp.keys().collect();
    let missing: Vec<&String> = exp_names.difference(&got_names).copied().collect();
    let extra: Vec<&String> = got_names.difference(&exp_names).copied().collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "{section}: 驱动观察名集 ≠ 探针预期名集；未观察={missing:?} 多出={extra:?}"
    );
    let mut bad = Vec::new();
    for (name, (e, line)) in &exp {
        let g = &got[name];
        if norm(g) != norm(e) {
            bad.push(format!("  {name}（探针 L{line}）：got={g:?} exp={e:?}"));
        }
    }
    assert!(
        bad.is_empty(),
        "{section}: 对拍不一致 {} 项\n{}",
        bad.len(),
        bad.join("\n")
    );
    eprintln!(
        "E0311 {section}: {}/{} 组一致",
        expected.len(),
        expected.len()
    );
}
