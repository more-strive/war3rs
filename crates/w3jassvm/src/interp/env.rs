//! 环境记账域（2.5 余量）：全局环境写的 VM 侧记账。
//!
//! [`SetWaterBaseColor`]（common.j 实证：integer ×4 非 real——0..255 分量）
//! 是纯表现层全局，无读回 native、无模拟耦合——消费方是渲染/客户端壳，
//! 3.9 接显示时的契约同 multiboard：**记账态测试直断**（无脚本侧读回面）。

use crate::value::Value;
use crate::ExecError;

/// 环境记账态（初始全 0 = 未设置记档——默认水色属渲染层常识，VM 不伪造）
pub(crate) struct EnvState {
    pub(crate) water_base_color: [i32; 4],
}

impl EnvState {
    pub(crate) fn new() -> Self {
        Self {
            water_base_color: [0; 4],
        }
    }
}

impl Default for EnvState {
    fn default() -> Self {
        Self::new()
    }
}

/// 命中环境域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    // 整参直取 Value::Int（四分量 0..255 无大整数险，纪律统一仍走直取）
    let int = |i: usize| match args.get(i) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    };
    match name {
        "SetWaterBaseColor" => {
            it.env.water_base_color = [int(0), int(1), int(2), int(3)];
            Some(Ok(Value::Null))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
