//! 适配器选择策略（ADR-0002 §3 无头确定性面，纯函数）。
//!
//! - **策略依据**：ADR-0002 §3「渲染端跑 wgpu WARP 软件适配器保证确定性」——
//!   S0 演示壳优先软件适配器（wgpu `DeviceType::Cpu`：文档语义即
//!   "often a software rasterizer"，WARP/SwiftShader/llvmpipe 类）。
//! - **与原版行为不混淆**：原版「偏好 adapter 项选择显示适配器」（E-0005
//!   表项 id 3）是另一面，其枚举/选择语义未取证；真值只记录在
//!   [`crate::render::params::WindowPlan::adapter_pref`]，本策略不冒充原版行为。
//! - **未决**：WARP 在 wgpu dx12 枚举下的 `DeviceType` 实际映射值未经真机
//!   验证（无法无头断言），归 E-0107 harness 真机探针确认。

/// 从适配器信息列表中选出演示壳适配器：`DeviceType::Cpu`（软件/WARP 类）
/// 优先于枚举序；无 Cpu 时取枚举首列；空列表返回 `None`。
///
/// 同优先级保持输入序（枚举序稳定 → 选择稳定，确定性要求）。
pub fn select_adapter_index(infos: &[wgpu::AdapterInfo]) -> Option<usize> {
    if let Some(pos) = infos
        .iter()
        .position(|info| info.device_type == wgpu::DeviceType::Cpu)
    {
        return Some(pos);
    }
    infos.first().map(|_| 0)
}
