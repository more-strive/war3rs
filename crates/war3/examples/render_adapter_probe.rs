//! 适配器可用性归因探针（E-0107 / E-0131 未决② harness 工具面，examples 载体）。
//!
//! 机械事实输出，无头可跑：逐后端（vulkan/dx12/gl/all）枚举适配器 +
//! force_fallback（软件/WARP 路径）+ 常规请求，逐行打印。不创建窗口、
//! 不创建 surface（surface 兼容性归 [`war3::render::shell`] 真机路径）。
//!
//! 归因背景（2026-11-12 本机实测，登记于 docs/evidence/e0107.md 收口注记）：
//! wgpu dx12 后端 `Dx12Compiler::Auto` 先 LoadLibrary("dxcompiler.dll")——
//! PATH 上 Windows Kits 10.0.19041.0 的旧版 dxcompiler.dll 加载成功但
//! `DxcCreateInstance`(IDxcCompiler3) 返回 E_NOINTERFACE(0x80004002)，
//! dx12 后端整体初始化失败 → WARP（仅存在于 DX12）不可枚举 →
//! render_e0135×3（硬门 DeviceType::Cpu）NotFound。PATH 剥离 Windows Kits
//! 后 FXC 兜底 → WARP="Microsoft Basic Render Driver"（DeviceType::Cpu）
//! 可枚举——E-0131 未决②（WARP→DeviceType 映射真值）随之闭合。

fn main() {
    let backends: &[(&str, war3::render::wgpu::Backends)] = &[
        ("vulkan", war3::render::wgpu::Backends::VULKAN),
        ("dx12", war3::render::wgpu::Backends::DX12),
        ("gl", war3::render::wgpu::Backends::GL),
        ("all", war3::render::wgpu::Backends::all()),
    ];

    println!("# wgpu adapter probe（机械事实；每后端 enumerate/force_fallback/normal）");

    for (name, mask) in backends {
        let instance = war3::render::wgpu::Instance::new(
            war3::render::wgpu::InstanceDescriptor::new_without_display_handle(),
        );
        let adapters = war3::render::pollster::block_on(instance.enumerate_adapters(*mask));
        println!("backend={name} enumerated={}", adapters.len());
        for a in &adapters {
            println!("  enumerate info={:?}", a.get_info());
        }

        for (label, force) in [("force_fallback", true), ("normal", false)] {
            match war3::render::pollster::block_on(instance.request_adapter(
                &war3::render::wgpu::RequestAdapterOptions {
                    power_preference: war3::render::wgpu::PowerPreference::None,
                    force_fallback_adapter: force,
                    compatible_surface: None,
                    apply_limit_buckets: false,
                },
            )) {
                Ok(a) => println!("backend={name} request={label} ok info={:?}", a.get_info()),
                Err(e) => println!("backend={name} request={label} err={e:?}"),
            }
        }
    }
    println!("# done");
}
