//! Interp 的观测/报告面（从 crate 根 interp.rs 按职责拆出，§4.1——
//! 根文件回归声明/门面/分发）。
//!
//! 只读快照与计数榜：全局读面、确定性快照、native 调用剖面
//! （`w3cli coverage` 报告的数据源）。墙钟只在报告侧，不进模拟。

use super::Interp;
use crate::value::Value;
use crate::InterpStats;

impl Interp<'_> {
    pub fn global(&self, name: &str) -> Option<&Value> {
        self.globals.get(name)
    }

    pub fn stats(&self) -> &InterpStats {
        &self.stats
    }

    pub fn fuel_remaining(&self) -> u64 {
        self.fuel
    }

    // ———— 观测快照（CLI/测试） ————

    /// 全局快照，按名排序（确定性测试：两次执行逐值比对）
    pub fn global_snapshot(&self) -> Vec<(String, Value)> {
        let mut v: Vec<_> = self
            .globals
            .iter()
            .map(|(k, val)| (k.clone(), val.clone()))
            .collect();
        v.sort_by(|a, b| a.0.cmp(&b.0));
        v
    }

    /// native 调用 top 榜（脚本行为面的观测）
    pub fn top_natives(&self, n: usize) -> Vec<(String, u64)> {
        let mut v: Vec<_> = self
            .natives
            .counts
            .iter()
            .map(|(k, c)| (k.clone(), *c))
            .collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v.truncate(n);
        v
    }

    /// 桩化 native 剖面（`w3cli coverage` 报告的"桩"侧）：落入分配桩/零值桩
    /// 的调用按次数降序。与 `top_natives`（全量）的差集即真实现集
    pub fn stub_natives(&self) -> Vec<(String, u64)> {
        let mut v: Vec<_> = self
            .natives
            .stubs
            .iter()
            .map(|(k, c)| (k.clone(), *c))
            .collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v
    }

    /// native 调用总量（真实现 + 桩合计；coverage 报告的分母）
    pub fn native_call_total(&self) -> u64 {
        self.natives.counts.values().sum()
    }
}
