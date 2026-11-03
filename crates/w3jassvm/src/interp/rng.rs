//! 确定性 RNG 域——脚本随机数的唯一种子流。
//!
//! 第 2.2 刀（前移为 1.0 的修复）。真图 GetRandomInt×108 / GetRandomReal×68
//! 调用点；零值桩下 GetRandomInt 恒返 0，DotA 的 R1O（war3map.j:23598，
//! 「掷骰直到与上次不同」助手）在全局数组首值 0 上死循环——燃料探针实证
//! 749 万次调用烧穿 30M 燃料（w3cli e2e 第二波挂起的根因），本刀即解。
//!
//! 语义（社区文档共识）：
//! - `GetRandomInt(lo, hi)` = 闭区间 [lo, hi] 均匀整数；
//! - `GetRandomReal(lo, hi)` = [lo, hi] 均匀实数（实现取 [lo, hi)，端点
//!   hi 命中概率 2^-24 量级，实用无差——记假设档）；
//! - `SetRandomSeed(seed)` 重置种子流（真图 0 调用点；测试/宿主用）。
//!
//! **假设而非实证**（记此处待探针地图定案）：
//! - 原版 War3 的 PRNG 精确算法未逆向——先用 splitmix64（纯 u64 位运算：
//!   §5.5 禁超越函数天然合规、无 rand 依赖、统计性质优良）。parity 需要
//!   时换算法只动 [`Rng::next_u64`]，本域语义面（区间/种子重置）不动。
//! - lo > hi 交换后照常（引擎真值未证，对称处理最不意外）。
//! - 默认种子固定：同脚本同结果（确定性纪律，与 handle 计数器同规）。
//!   对局级种子同步走 SetRandomSeed（宿主将来把 w3replay 头部的种子喂
//!   进来——录像/重连可复现的前提；RNG 状态属初始化参数，不进逐 tick
//!   世界哈希，与 VM 其余容器状态同等待遇）。

use crate::value::Value;
use crate::ExecError;

/// 默认种子（黄金分割常数，任意非零奇常数皆可；固定 = 确定性）
const DEFAULT_SEED: u64 = 0x9E37_79B9_7F4A_7C15;

/// 种子流状态（splitmix64：状态递增 + 三轮混合，短小且分布优良）
pub(crate) struct Rng {
    state: u64,
}

impl Rng {
    pub(crate) fn new() -> Self {
        Self {
            state: DEFAULT_SEED,
        }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// [lo, hi] 闭区间整数（lo > hi 已由调用侧交换）
    fn int_in(&mut self, lo: i32, hi: i32) -> i32 {
        let span = (hi as i64 - lo as i64) as u64 + 1; // ≤ 2^32，u64 宽裕
        (lo as i64 + (self.next_u64() % span) as i64) as i32 // 截断 = i32 回绕语义
    }

    /// [lo, hi) 实数（高 24 位做 f32 均匀源，乘常数缩放免除法）
    fn real_in(&mut self, lo: f32, hi: f32) -> f32 {
        let u = (self.next_u64() >> 40) as f32 * (1.0 / 16777216.0);
        lo + (hi - lo) * u
    }
}

impl Default for Rng {
    fn default() -> Self {
        Self::new()
    }
}

/// 命中 RNG 域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let int = |i: usize| match args.get(i) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    };
    let real = |i: usize| args.get(i).map_or(0.0, Value::as_num);
    match name {
        "GetRandomInt" => {
            let (lo, hi) = (int(0), int(1));
            // lo > hi 交换（假设档，见模块注释）
            let v = if lo <= hi {
                it.rng.int_in(lo, hi)
            } else {
                it.rng.int_in(hi, lo)
            };
            Some(Ok(Value::Int(v)))
        }
        "GetRandomReal" => {
            let (lo, hi) = (real(0), real(1));
            let v = if lo <= hi {
                it.rng.real_in(lo, hi)
            } else {
                it.rng.real_in(hi, lo)
            };
            Some(Ok(Value::Real(v)))
        }
        "SetRandomSeed" => {
            it.rng.state = int(0) as u32 as u64; // i32 位型保留（符号位入流）
            Some(Ok(Value::Null))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
