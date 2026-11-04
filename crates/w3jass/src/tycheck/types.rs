//! 类型宇宙（对应 pjass 的 g* 系列）：六个原语 + 用户 `type X extends Y`
//! 子树 + 哨兵 null/any/none。仅供 tycheck 子树消费（`pub(super)` 面）。

use std::collections::HashMap;

/// 类型 id。0..=8 内建/哨兵，16 起用户 type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Ty(pub(super) u32);

pub(super) const TY_INTEGER: Ty = Ty(0);
pub(super) const TY_REAL: Ty = Ty(1);
pub(super) const TY_BOOLEAN: Ty = Ty(2);
pub(super) const TY_STRING: Ty = Ty(3);
pub(super) const TY_CODE: Ty = Ty(4);
pub(super) const TY_HANDLE: Ty = Ty(5);
pub(super) const TY_NULL: Ty = Ty(6);
pub(super) const TY_ANY: Ty = Ty(7);
/// 被污染型（pjass gNone）：出过错后静默放行，不级联
pub(super) const TY_NONE: Ty = Ty(8);
pub(super) const TY_FIRST_USER: u32 = 9;

pub(super) struct TypeTable {
    /// 索引即类型 id；哨兵的父为 None
    parents: Vec<Option<Ty>>,
    /// 诊断消息用名字
    names: Vec<String>,
    index: HashMap<String, Ty>,
}

impl TypeTable {
    pub(super) fn new() -> Self {
        let mut t = TypeTable {
            parents: Vec::new(),
            names: Vec::new(),
            index: HashMap::new(),
        };
        for name in ["integer", "real", "boolean", "string", "code", "handle"] {
            let id = Ty(t.parents.len() as u32);
            t.parents.push(None);
            t.names.push(name.into());
            t.index.insert(name.into(), id);
        }
        // 哨兵 null/any/none（不可被声明，不入 index）
        for name in ["null", "any", "none"] {
            t.parents.push(None);
            t.names.push(name.into());
        }
        debug_assert_eq!(t.parents.len(), TY_FIRST_USER as usize);
        t
    }

    pub(super) fn declare(&mut self, name: &str, parent: Ty) -> Ty {
        let id = Ty(self.parents.len() as u32);
        self.parents.push(Some(parent));
        self.names.push(name.into());
        self.index.insert(name.into(), id);
        id
    }

    pub(super) fn get(&self, name: &str) -> Option<Ty> {
        self.index.get(name).copied()
    }

    pub(super) fn name(&self, t: Ty) -> &str {
        self.names
            .get(t.0 as usize)
            .map(String::as_str)
            .unwrap_or("?")
    }

    /// 沿 extends 链走到根（pjass getPrimitiveAncestor）
    pub(super) fn primitive(&self, t: Ty) -> Ty {
        let mut cur = t;
        while let Some(p) = self.parents[cur.0 as usize] {
            cur = p;
        }
        cur
    }

    /// to 是否在 from 的祖先链上（pjass isDerivedFrom：子→父方向兼容）
    pub(super) fn derived_from(&self, from: Ty, to: Ty) -> bool {
        let mut cur = Some(from);
        while let Some(c) = cur {
            if c == to {
                return true;
            }
            cur = self.parents[c.0 as usize];
        }
        false
    }
}

impl Default for TypeTable {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone)]
pub(super) struct VarInfo {
    pub(super) ty: Ty,
    pub(super) is_array: bool,
    pub(super) constant: bool,
}

#[derive(Clone)]
pub(super) struct FuncSig {
    pub(super) params: Vec<Ty>,
    /// None = returns nothing
    pub(super) ret: Option<Ty>,
}
