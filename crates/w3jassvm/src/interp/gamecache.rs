//! gamecache 域——任务级两级字符串键值容器（1.26 生效版 31 native）。
//!
//! 选型：ADR-0009 排队刀——DotA 宿主同步链的下半边（上半边 GetLocalPlayer
//! 同日落地）：`if GetLocalPlayer()==WO then Store…` + 全端 `SyncStored*`
//! 的收敛惯用法（war3map.j 43 处 Sync 无一例外挂此门）。语义分层与
//! hashtable 域同构（单槽单值型抹除 / 异型读默认 / Have 型盲），键从
//! (int,int) 换 (missionKey,key) 双字符串。
//!
//! 真语料证据（patch_common.j:1796-1832）：
//! - **SyncStored×5 全部返 nothing**（社区资料常写成返值——生效版没有）；
//! - StoreInteger/Real/Boolean 返 nothing，**StoreUnit/StoreString 返
//!   boolean**；SaveGameCache 返 boolean；
//! - GetStored 族注释明证：「Will return 0 if the specified value's data
//!   is not found in the cache」——缺键答类型默认不是错误。
//!
//! 语义决策（ADR-0009 决策 5 + hashtable 域同规）：
//! - **SyncStored×5 = no-op 退化**：单规范执行里值已在唯一缓存，「全端
//!   收敛」平凡成立（多端推异值即 desync 的引擎契约在单执行里不存在）；
//! - ReloadGameCachesFromDisk / SaveGameCache：规范执行**无磁盘持久化**，
//!   Reload 恒 true、Save 在缓存活时 true（假设档——宿主落盘属 4.x 运营面）；
//! - InitGameCache(campaignFile) 记账文件名不读盘。
//!
//! **假设而非实证**（记此处待定案，待探针地图定案）：
//! - 单槽单值型抹除：每 (mission, key) 槽只存最后一个值，跨类型后存覆盖
//!   （StoreInteger 后同键 StoreString → GetStoredInteger 答 0）；
//! - 异型读取答类型默认（Int 0 / Real 0.0 / Bool false / Str "" / Unit
//!   null）；int→real 不隐转；
//! - HaveStored×5 型盲（只看槽有值）；FlushStored×5 整槽移除型盲
//!   （typed flush 与整槽移除在单槽模型下仅差「先异型存后 typed flush」
//!   一种序列，引擎真值未证）；
//! - 存 null unit 原样入槽（Have 答 true、GetStoredUnit 答 null）；
//! - null/悬挂 cache：写臂 no-op（boolean 臂答 false），读臂答类型默认。
//!
//! 确定性：容器只按键读写永不遍历（Flush 的 retain 是删除，顺序不可观测）。

use std::collections::HashMap;
use std::rc::Rc;

use crate::value::{Handle, Value};
use crate::ExecError;

/// 单个缓存：(missionKey, key) → 值。只按键读写，无序依赖
type Cache = HashMap<(Rc<str>, Rc<str>), Value>;

/// gamecache 句柄表：句柄 → 缓存
pub(crate) struct GameCaches {
    caches: HashMap<u32, Cache>,
}

impl GameCaches {
    pub(crate) fn new() -> Self {
        Self {
            caches: HashMap::new(),
        }
    }

    pub(crate) fn create(&mut self, h: Handle) {
        self.caches.insert(h.0, HashMap::new());
    }

    /// 存入（后存覆盖，跨类型同规）。缓存不在（null/悬挂）→ false
    fn store(&mut self, h: Handle, m: &Rc<str>, k: &Rc<str>, v: Value) -> bool {
        match self.caches.get_mut(&h.0) {
            Some(c) => {
                c.insert((Rc::clone(m), Rc::clone(k)), v);
                true
            }
            None => false,
        }
    }

    fn load(&self, h: Handle, m: &Rc<str>, k: &Rc<str>) -> Option<&Value> {
        self.caches
            .get(&h.0)
            .and_then(|c| c.get(&(Rc::clone(m), Rc::clone(k))))
    }

    fn have(&self, h: Handle, m: &Rc<str>, k: &Rc<str>) -> bool {
        self.load(h, m, k).is_some()
    }

    /// FlushStoredMission：清该任务下全部键（retain 是删除，顺序不可观测）
    fn flush_mission(&mut self, h: Handle, m: &Rc<str>) {
        if let Some(c) = self.caches.get_mut(&h.0) {
            c.retain(|(mk, _), _| mk.as_ref() != m.as_ref());
        }
    }
}

impl Default for GameCaches {
    fn default() -> Self {
        Self::new()
    }
}

/// 双字符串键提取（i=missionKey、i+1=key；null/错型答 None → 该调用空转）
fn key_pair(args: &[Value], i: usize) -> Option<(Rc<str>, Rc<str>)> {
    let m = match args.get(i) {
        Some(Value::Str(s)) => Rc::clone(s),
        _ => return None,
    };
    let k = match args.get(i + 1) {
        Some(Value::Str(s)) => Rc::clone(s),
        _ => return None,
    };
    Some((m, k))
}

/// 命中 gamecache 域 native → Some；None = 不是本域的，交给下一层分发
#[allow(clippy::too_many_lines)]
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let r = |v: Value| Some(Ok(v));
    let val = |i: usize| args.get(i).cloned().unwrap_or(Value::Null);
    match name {
        // ———— 建档/落盘：无磁盘持久化（假设档见模块注释）————
        "InitGameCache" => {
            let h = it.alloc_handle();
            it.gamecache.create(h);
            r(Value::Handle(h))
        }
        "SaveGameCache" => r(Value::Bool(handle(0).is_some_and(|h| {
            it.gamecache.caches.contains_key(&h.0)
        }))),
        "ReloadGameCachesFromDisk" => r(Value::Bool(true)),
        // ———— 存族：Integer/Real/Boolean 返 nothing；Unit/String 返 boolean ————
        "StoreInteger" | "StoreReal" | "StoreBoolean" => {
            if let (Some(h), Some((m, k))) = (handle(0), key_pair(args, 1)) {
                it.gamecache.store(h, &m, &k, val(3));
            }
            r(Value::Null)
        }
        "StoreUnit" | "StoreString" => {
            let ok = match (handle(0), key_pair(args, 1)) {
                (Some(h), Some((m, k))) => it.gamecache.store(h, &m, &k, val(3)),
                _ => false,
            };
            r(Value::Bool(ok))
        }
        // ———— 同步族：单规范执行 no-op 退化（ADR-0009 决策 5）————
        "SyncStoredInteger" | "SyncStoredReal" | "SyncStoredBoolean" | "SyncStoredUnit"
        | "SyncStoredString" => r(Value::Null),
        // ———— 存在族：型盲（只看槽有值）————
        "HaveStoredInteger" | "HaveStoredReal" | "HaveStoredBoolean" | "HaveStoredUnit"
        | "HaveStoredString" => {
            let v = matches!(
                (handle(0), key_pair(args, 1)),
                (Some(h), Some((ref m, ref k))) if it.gamecache.have(h, m, k)
            );
            r(Value::Bool(v))
        }
        // ———— 读族：缺键/异型答类型默认（语料注释实证「not found → 0」）————
        "GetStoredInteger" | "GetStoredReal" | "GetStoredBoolean" | "GetStoredString"
        | "GetStoredUnit" => {
            let v = match (handle(0), key_pair(args, 1)) {
                (Some(h), Some((m, k))) => match it.gamecache.load(h, &m, &k) {
                    Some(Value::Int(v)) if name == "GetStoredInteger" => Value::Int(*v),
                    Some(Value::Real(v)) if name == "GetStoredReal" => Value::Real(*v),
                    Some(Value::Bool(v)) if name == "GetStoredBoolean" => Value::Bool(*v),
                    Some(Value::Str(s)) if name == "GetStoredString" => Value::Str(Rc::clone(s)),
                    Some(Value::Handle(h2)) if name == "GetStoredUnit" => Value::Handle(*h2),
                    // 缺键 / 异型 → 类型默认（int→real 不隐转）
                    _ => match name {
                        "GetStoredInteger" => Value::Int(0),
                        "GetStoredReal" => Value::Real(0.0),
                        "GetStoredBoolean" => Value::Bool(false),
                        "GetStoredString" => Value::Str("".into()),
                        _ => Value::Null,
                    },
                },
                _ => match name {
                    "GetStoredInteger" => Value::Int(0),
                    "GetStoredReal" => Value::Real(0.0),
                    "GetStoredBoolean" => Value::Bool(false),
                    "GetStoredString" => Value::Str("".into()),
                    _ => Value::Null,
                },
            };
            r(v)
        }
        // ———— 冲洗族：整表 / 按任务 / 按槽（型盲整槽移除，假设档）————
        "FlushGameCache" => {
            if let Some(h) = handle(0) {
                if let Some(c) = it.gamecache.caches.get_mut(&h.0) {
                    c.clear();
                }
            }
            r(Value::Null)
        }
        "FlushStoredMission" => {
            if let (Some(h), Some(Value::Str(m))) = (handle(0), args.get(1)) {
                it.gamecache.flush_mission(h, m);
            }
            r(Value::Null)
        }
        "FlushStoredInteger" | "FlushStoredReal" | "FlushStoredBoolean" | "FlushStoredUnit"
        | "FlushStoredString" => {
            if let (Some(h), Some((m, k))) = (handle(0), key_pair(args, 1)) {
                if let Some(c) = it.gamecache.caches.get_mut(&h.0) {
                    c.remove(&(Rc::clone(&m), Rc::clone(&k)));
                }
            }
            r(Value::Null)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
