//! E-0131 S0 渲染切片无头单测（feature=render，`required-features` 门控）。
//!
//! 验收口径（ADR-0002 审定点②）：事件流对拍为主面 + 帧哈希仅存在性——
//! S0 空循环的「帧存在性/节奏」= 状态机帧号单调推进断言；逐位帧哈希自 S1 起。
//! 真机开窗路径（EventLoop/surface/实帧）无头不可自动化，未决登记见
//! `docs/evidence/e0131.md`（E-0107 harness 接管），本文件不伪造。

use std::collections::HashMap;
use war3::prefs::{RegistryStore, RuntimePreferences, Selector, SubKey, ValueKind, ENTRY_DATA};
use war3::render::{
    clamp_surface_extent, derive_present_mode, derive_surface_config, derive_window_plan,
    read_display_truth, select_adapter_index, AdapterInfo, Backend, CompositeAlphaMode, DeviceType,
    DisplayTruth, LoopCommand, LoopEvent, PresentLoop, PresentMode, SurfaceColorSpace,
    TextureFormat, TextureUsages, WindowMode, PREF_ID_ADAPTER, PREF_ID_COLORDEPTH, PREF_ID_REFRESH,
    PREF_ID_RESHEIGHT, PREF_ID_RESWIDTH, WINDOW_TITLE,
};

/// 偏好 id 锚：显示五项 id 0..4（物理序即 id，E-0036）+ E-0005 六锚默认值。
#[test]
fn pref_id_anchors_match_e0005_truth_table() {
    let anchors: [(u32, &str, &str); 6] = [
        (0, "reswidth", "800"),
        (1, "resheight", "600"),
        (2, "colordepth", "16"),
        (3, "adapter", "0"),
        (4, "refreshrate", "75"),
        (5, "gamma", "30"),
    ];
    for (id, name, default) in anchors {
        let entry = &ENTRY_DATA[id as usize];
        assert_eq!(entry.name, name, "id {id} 名称锚");
        assert_eq!(entry.default, default, "{name} 默认值锚（E-0005 blob 对）");
        assert_eq!(entry.subkey, SubKey::Video, "{name} 子键锚");
        assert_eq!(entry.kind, ValueKind::Int, "{name} 值类型锚");
    }
    assert_eq!(PREF_ID_RESWIDTH, 0);
    assert_eq!(PREF_ID_RESHEIGHT, 1);
    assert_eq!(PREF_ID_COLORDEPTH, 2);
    assert_eq!(PREF_ID_ADAPTER, 3);
    assert_eq!(PREF_ID_REFRESH, 4);
}

/// 内存注册表后端（注入面回放；hive/根前缀未证，只回放键值对形状）。
#[derive(Default)]
struct MemStore {
    ints: HashMap<(String, String), i32>,
    texts: HashMap<(String, String), String>,
}

impl MemStore {
    fn set_int(&mut self, key: &str, value: &str, data: i32) {
        self.ints.insert((key.to_string(), value.to_string()), data);
    }
}

impl RegistryStore for MemStore {
    fn read_int(&mut self, key: &str, value: &str) -> Option<i32> {
        self.ints
            .get(&(key.to_string(), value.to_string()))
            .copied()
    }
    fn read_text(&mut self, key: &str, value: &str) -> Option<String> {
        self.texts
            .get(&(key.to_string(), value.to_string()))
            .cloned()
    }
    fn write_int(&mut self, _key: &str, _value: &str, _data: i32) -> bool {
        false
    }
    fn write_text(&mut self, _key: &str, _value: &str, _data: &str) -> bool {
        false
    }
}

/// 默认真值回放（E-0005 六锚）→ 双支窗口计划逐字段断言。
#[test]
fn default_truth_replays_e0005_anchors() {
    let mut prefs = RuntimePreferences::new();
    let truth = read_display_truth(&mut prefs);
    assert_eq!(
        truth,
        DisplayTruth {
            res_width: 800,
            res_height: 600,
            color_depth: 16,
            adapter: 0,
            refresh_rate: 75,
        }
    );
    // 未命中物化默认并回存（E-0032 FUN_6f023ed0 语义可见性）。
    assert_eq!(prefs.cached_int(PREF_ID_RESWIDTH), Some(800));
    assert_eq!(prefs.cached_int(PREF_ID_REFRESH), Some(75));

    let fullscreen = derive_window_plan(&truth, WindowMode::Fullscreen);
    assert_eq!(fullscreen.mode, WindowMode::Fullscreen);
    assert_eq!(fullscreen.title, WINDOW_TITLE);
    assert_eq!(fullscreen.title, "Warcraft III"); // E-0078 两支同值
    assert_eq!(fullscreen.fullscreen_size, Some((800, 600)));
    assert_eq!(fullscreen.windowed_inner_size, None); // CW_USEDEFAULT×4 语义（E-0012）
    assert_eq!(fullscreen.refresh_hz, 75);
    assert_eq!(fullscreen.color_depth, 16);
    assert_eq!(fullscreen.adapter_pref, 0);

    let windowed = derive_window_plan(&truth, WindowMode::Windowed);
    assert_eq!(windowed.fullscreen_size, None);
    assert_eq!(windowed.windowed_inner_size, None); // 窗口化支初始尺寸交 OS，宽高经 Resized 回流
    assert_eq!(windowed.refresh_hz, 75);
    assert_eq!(windowed.title, "Warcraft III");
}

/// 注册表覆盖真值回放：注入面 → prefs 产品面 → 推导随动（零硬编码证明）。
#[test]
fn registry_override_replays_through_prefs_surface() {
    let mut store = MemStore::default();
    // 键名走产品面构造（E-0032/E-0036："Warcraft III" + 子键），不手拼。
    let video_key = ENTRY_DATA[PREF_ID_RESWIDTH as usize].registry_key();
    store.set_int(&video_key, "reswidth", 1280);
    store.set_int(&video_key, "resheight", 1024);
    store.set_int(&video_key, "colordepth", 32);
    store.set_int(&video_key, "refreshrate", 60);
    let mut prefs = RuntimePreferences::new();
    prefs
        .load_from_registry(&mut store, Selector::All)
        .expect("All 选择器合法");
    let truth = read_display_truth(&mut prefs);
    assert_eq!(truth.res_width, 1280);
    assert_eq!(truth.res_height, 1024);
    assert_eq!(truth.color_depth, 32);
    assert_eq!(truth.refresh_rate, 60);
    // 未覆盖项保持默认真值（adapter=0，E-0005 锚）。
    assert_eq!(truth.adapter, 0);

    let plan = derive_window_plan(&truth, WindowMode::Fullscreen);
    assert_eq!(plan.fullscreen_size, Some((1280, 1024)));
    assert_eq!(plan.refresh_hz, 60);
    assert_eq!(plan.color_depth, 32);
}

/// surface 配置推导逐字段 + 0 尺寸钳位（最小化窗口事件）。
#[test]
fn surface_config_derivation_and_clamp() {
    let config = derive_surface_config(
        800,
        600,
        TextureFormat::Bgra8Unorm,
        PresentMode::Fifo,
        CompositeAlphaMode::Opaque,
    );
    assert_eq!(config.width, 800);
    assert_eq!(config.height, 600);
    assert_eq!(config.format, TextureFormat::Bgra8Unorm);
    assert_eq!(config.present_mode, PresentMode::Fifo);
    assert_eq!(config.alpha_mode, CompositeAlphaMode::Opaque);
    assert_eq!(config.color_space, SurfaceColorSpace::Auto);
    assert_eq!(config.desired_maximum_frame_latency, 2);
    assert!(config.view_formats.is_empty());
    assert!(config.usage.contains(TextureUsages::RENDER_ATTACHMENT));

    let clamped = derive_surface_config(
        0,
        0,
        TextureFormat::Bgra8Unorm,
        PresentMode::Fifo,
        CompositeAlphaMode::Opaque,
    );
    assert_eq!((clamped.width, clamped.height), (1, 1));
    assert_eq!(clamp_surface_extent(0, 4800), (1, 4800));
    assert_eq!(clamp_surface_extent(1280, 0), (1280, 1));
}

/// 呈现模式防御序：Fifo→Mailbox→Immediate→首列；空列 None。
#[test]
fn present_mode_precedence() {
    assert_eq!(
        derive_present_mode(&[
            PresentMode::Immediate,
            PresentMode::Mailbox,
            PresentMode::Fifo,
        ]),
        Some(PresentMode::Fifo)
    );
    assert_eq!(
        derive_present_mode(&[PresentMode::Immediate, PresentMode::Mailbox]),
        Some(PresentMode::Mailbox)
    );
    assert_eq!(
        derive_present_mode(&[PresentMode::Immediate]),
        Some(PresentMode::Immediate)
    );
    // 非 trio 成员兜底 = 首列（FifoRelaxed/Auto* 防御路径）。
    assert_eq!(
        derive_present_mode(&[PresentMode::FifoRelaxed]),
        Some(PresentMode::FifoRelaxed)
    );
    assert_eq!(derive_present_mode(&[]), None);
}

/// 事件流对拍主面：全生命周期命令序列精确断言（含优雅关闭与终态吞噬）。
#[test]
fn present_loop_event_stream_contract() {
    let mut machine = PresentLoop::new();
    assert_eq!(machine.frame_index(), 0);
    assert!(!machine.is_exited());

    // 启动：开泵。
    assert_eq!(
        machine.on_event(LoopEvent::Started),
        vec![LoopCommand::RequestRedraw]
    );
    // 首次尺寸回流：重配 + 重绘。
    assert_eq!(
        machine.on_event(LoopEvent::Resized {
            width: 800,
            height: 600
        }),
        vec![
            LoopCommand::ReconfigureSurface {
                width: 800,
                height: 600
            },
            LoopCommand::RequestRedraw,
        ]
    );
    // 同尺寸事件：不重复重配。
    assert_eq!(
        machine.on_event(LoopEvent::Resized {
            width: 800,
            height: 600
        }),
        vec![]
    );

    // 呈现环：Redraw → Present(帧号) → Presented → 帧号+1 → 再泵。
    assert_eq!(
        machine.on_event(LoopEvent::RedrawReady),
        vec![LoopCommand::PresentFrame { frame_index: 0 }]
    );
    assert_eq!(
        machine.on_event(LoopEvent::FramePresented),
        vec![LoopCommand::RequestRedraw]
    );
    assert_eq!(machine.frame_index(), 1);
    assert_eq!(
        machine.on_event(LoopEvent::RedrawReady),
        vec![LoopCommand::PresentFrame { frame_index: 1 }]
    );
    assert_eq!(
        machine.on_event(LoopEvent::FramePresented),
        vec![LoopCommand::RequestRedraw]
    );
    assert_eq!(machine.frame_index(), 2); // 存在性/节奏位：单调不回退

    // 尺寸变化：重配随动。
    assert_eq!(
        machine.on_event(LoopEvent::Resized {
            width: 640,
            height: 480
        }),
        vec![
            LoopCommand::ReconfigureSurface {
                width: 640,
                height: 480
            },
            LoopCommand::RequestRedraw,
        ]
    );

    // 挂起：停泵（不呈现、不推进、不重绘）。
    assert_eq!(machine.on_event(LoopEvent::Suspended), vec![]);
    assert_eq!(machine.on_event(LoopEvent::RedrawReady), vec![]);
    assert_eq!(machine.on_event(LoopEvent::FramePresented), vec![]);
    // 恢复：再泵。
    assert_eq!(
        machine.on_event(LoopEvent::Resumed),
        vec![LoopCommand::RequestRedraw]
    );
    assert_eq!(machine.frame_index(), 2);

    // 优雅关闭：Exit 后终态吞噬一切事件。
    assert_eq!(
        machine.on_event(LoopEvent::CloseRequested),
        vec![LoopCommand::Exit]
    );
    assert!(machine.is_exited());
    let tail = [
        LoopEvent::Started,
        LoopEvent::Resumed,
        LoopEvent::Resized {
            width: 1,
            height: 1,
        },
        LoopEvent::RedrawReady,
        LoopEvent::FramePresented,
        LoopEvent::Suspended,
        LoopEvent::CloseRequested,
    ];
    for event in tail {
        assert_eq!(
            machine.on_event(event),
            vec![],
            "终态后事件必须被吞噬：{event:?}"
        );
    }
    assert_eq!(machine.frame_index(), 2, "终态后帧号不动");
}

/// 重复 Started / Running 期 Resumed 不重复开泵（幂等面）。
#[test]
fn started_and_resume_idempotence() {
    let mut machine = PresentLoop::new();
    assert_eq!(
        machine.on_event(LoopEvent::Started),
        vec![LoopCommand::RequestRedraw]
    );
    assert_eq!(machine.on_event(LoopEvent::Started), vec![]);
    assert_eq!(machine.on_event(LoopEvent::Resumed), vec![]);
}

/// 未收尺寸前 Redraw 静默等待（不可呈现面）。
#[test]
fn redraw_before_first_resize_is_silent() {
    let mut machine = PresentLoop::new();
    machine.on_event(LoopEvent::Started);
    assert_eq!(machine.on_event(LoopEvent::RedrawReady), vec![]);
}

/// 软件适配器优先策略（ADR-0002 §3）：Cpu 优先于枚举序，无 Cpu 取首列，空 None，同优先级稳定。
#[test]
fn adapter_policy_prefers_software_adapter() {
    fn info(name: &str, device_type: DeviceType) -> AdapterInfo {
        AdapterInfo {
            name: name.to_string(),
            vendor: 0,
            device: 0,
            device_type,
            device_pci_bus_id: String::new(),
            driver: String::new(),
            driver_info: String::new(),
            backend: Backend::Dx12,
            subgroup_min_size: 0,
            subgroup_max_size: 0,
            transient_saves_memory: None,
            limit_bucket: None,
        }
    }
    // WARP 类（软件）在枚举后位仍被优先（确定性要求，ADR-0002 §3）。
    let hardware_first = vec![
        info("NVIDIA GeForce RTX", DeviceType::DiscreteGpu),
        info("Microsoft Basic Render Driver", DeviceType::Cpu),
    ];
    assert_eq!(select_adapter_index(&hardware_first), Some(1));
    // 无软件适配器：枚举首列。
    let only_hardware = vec![
        info("AMD Radeon", DeviceType::DiscreteGpu),
        info("Intel Iris Xe", DeviceType::IntegratedGpu),
    ];
    assert_eq!(select_adapter_index(&only_hardware), Some(0));
    // 空：None。
    let empty: Vec<AdapterInfo> = Vec::new();
    assert_eq!(select_adapter_index(&empty), None);
    // 同优先级：稳定序。
    let two_software = vec![
        info("WARP-A", DeviceType::Cpu),
        info("WARP-B", DeviceType::Cpu),
    ];
    assert_eq!(select_adapter_index(&two_software), Some(0));
}
