//! Bevy 窗口：把 [`crate::scene::Scene`] 搬上屏幕。
//!
//! # 为什么这一层这么薄
//!
//! 所有几何、剔除、飘字生命周期都在 [`crate::scene`] 里算完了，
//! 这里只做三件事：**收帧 → 调 `Renderer::update` → 把结果同步成 ECS 实体**。
//! 好处是窗口里看到的东西和 headless 出的 PNG 逐像素同源，
//! 画面不对时能立刻判断是"推导错了"还是"上屏错了"。
//!
//! # 模块布局（§4.1 按职责拆分）
//!
//! - 本文件：组装（`run`/`setup`/`auto_shot`）与共享状态（`Viewer`/标记组件）
//! - [`sync`]：收帧推进 + 实体/HUD/相机逐帧同步 + 诊断
//! - [`hud`]：底部命令栏（技能/物品占位格 + 自家英雄信息 + 链路状态行）
//! - [`console`]：HUD 控制台真图背板（HumanUITile04 拼条带垫在命令栏 zone 下）
//! - [`layout`]：FDF 画布（0.8×0.6）→ 视口单位的唯一换算入口与角锚点求解
//! - [`loading`]：装载屏覆盖层（w3i 五字段首渲染；首帧到达后淡出）
//! - [`minimap`]：左下角小地图（地形缩略 + 实体点 + 相机视野框 + 点击路由换算）
//! - [`input`]：键鼠输入与命令上行（真人右键与 `--demo` 同一条发送路径）
//! - [`chat`]：聊天输入框（Enter 开 → 打字 → Enter 发 `Order::Chat`）
//! - [`tex`]：RGBA→Bevy 的贴图/颜色桥与共用资源
//!
//! # 线程边界
//!
//! 网络在别的线程（tokio），Bevy 在主线程，两者只通过 `std::sync::mpsc` 交接。
//! 所以这里既不需要 async，也不需要给 Bevy 塞 tokio runtime——
//! `Client`/`ServerMsg` 在另一侧，本 crate 连 `w3net` 都不依赖。

use std::sync::mpsc::{Receiver, Sender};

use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

use w3proto::{ClientView, EntityId, Order, PlayerId, ServerMsg};

use crate::camera::Camera;
use crate::scene::{Renderer, Scene};
use crate::terrain::TerrainImage;

mod aim;
mod audio;
mod chat;
mod console;
mod damage_text;
mod fps;
mod fx;
mod gameover;
mod header;
mod hero_page;
mod hover;
mod hud;
mod icons;
mod input;
mod layout;
mod loading;
mod marquee;
mod minimap;
mod models;
mod name_tip;
mod scoreboard;
mod select_input;
mod shop;
mod sync;
pub(crate) mod terrain3d; // W7 GPU 地形窗口面：供给 + boot + 3D 档系统族
pub(crate) mod tex; // RGBA→Bevy 桥：viewer（地图漫游窗）与 app 子树共用

pub use crate::input::CastQuery;
use aim::{refresh_aim, spawn_aim_ring};
pub use audio::{AckEvent, SoundData, SoundHooks, SoundProbe, SoundSink, SoundState};
use chat::{chat_input, refresh_chat, refresh_chat_log};
pub use console::{ConsolePiece, ConsoleSkin};
use fps::refresh_fps_title;
use gameover::{refresh_game_over, spawn_game_over_panel};
use hover::{refresh_hover_ring, spawn_hover_ring};
use hud::{
    refresh_bar, refresh_cooldowns, refresh_item_cooldowns, refresh_mana_gate, refresh_resources,
    refresh_tooltip, spawn_command_bar, spawn_resource_bar, LinkProbeRes,
};
pub use hud::{LinkNote, LinkProbe};
pub use icons::IconProbe;
pub use input::CastRangeProbe;
pub use input::CastShapeProbe;
use input::{demo_driver, handle_input};
use marquee::{refresh_marquee_rect, spawn_marquee_rect};
use select_input::handle_selection;
// 供给类型在 scene::model::impostor（默认档——宿主装载层无窗口依赖），
// 这里给 w3game/w3cli 一个与 IconProbe 系并列的便捷出口
pub use crate::scene::model::impostor::{FxSupply, ModelProbe, ModelSupply};
// W7 GPU 地形：供给 + 装饰物供给形态（宿主装载层用）
#[cfg(feature = "window")]
pub use crate::terrain3d::gpu::{PropInstance, PropModel};
pub use hud::{ItemTextProbe, ItemTip};
use minimap::{refresh_minimap, spawn_minimap};
pub use name_tip::NameProbe;
use name_tip::{refresh_name_tip, spawn_name_tip};
use sync::{pump_frames, sync_camera, sync_units, trace, update_hud};
pub use terrain3d::Terrain3dSupply;
use tex::{circle_image, image_from_rgba, image_from_texture, ArtTex, CircleTex};

/// 上屏参数
pub struct WatchConfig {
    pub viewport: [f32; 2],
    pub title: String,
    /// CJK UI 字体（W6b）：TTF 原始字节——`Some` 时在 Bevy 默认字体句柄
    /// 哨兵处覆写资产（全部 `TextFont` 零改动全局生效）；`None` = 内置
    /// 字体（全 ASCII，211 先例）。宿主装配（提取/装载/一行接线）归
    /// w3cli `fonts` 模块
    pub font: Option<std::sync::Arc<[u8]>>,
    /// 初始缩放（缺省用 [`Camera::DEFAULT_SCALE`]）
    pub scale: Option<f32>,
    /// 自己是谁（HUD 显示用）。观察位传 None——HUD 落到现成的 "spectator" 分支
    pub player: Option<PlayerId>,
    /// 自己的英雄（相机跟随/开局选中/输入拦截的锚点）。观察位传 None：
    /// 下游全部已是 Option 路径（无金描边、无开局选中、不发命令）
    pub hero: Option<EntityId>,
    pub tick_rate: u32,
    /// 无人值守验收：开窗 `at` 秒后截图到 `path`，随即退出。
    ///
    /// 存在的理由是"窗口画得对不对"没法靠 CI 断言——把截图落盘后
    /// 人（或另一个程序）可以拿它和 headless 出的帧比对。
    pub shot: Option<ShotPlan>,
    /// 无人值守演示：没有人在键盘前时，用它证明"输入 → 命令 → 服务器 → 画面"
    /// 这条链路是通的（`--shot` 拍下来的画面里能同时看到选中圆盘、落点标记、
    /// 英雄真的动了）。走的是与真实鼠标**同一批函数**，不是专用捷径。
    pub demo: bool,
    /// 链路状态探针（4.1 会话 UX）：命令栏右区显示 online / reconnecting /
    /// LOST。宿主壳（w3game）把自家桥状态映射成 [`LinkNote`] 注入；
    /// `None`（如无网络的地图漫游窗）= 不显示链路行。
    pub link: Option<LinkProbe>,
    /// HUD 图标探针（美术链）：`(4CC, 等级)` → 解码好的 BLP 贴图。抽取与
    /// 查表在宿主外（w3cli 的 art 层，本 crate 不碰 w3mpq/w3objdata）；
    /// `None`（未传 `--art`）= 技能/物品格回退 4CC 文本占位
    pub icons: Option<IconProbe>,
    /// 瞄准形态探针（真人操作链）：技能/物品 4CC → 单位目标还是点目标。
    /// 判定数据（objdata targets 位）在宿主侧读取——本 crate 无目录依赖；
    /// `None` = 全部按点目标布防（缺数据降级，服务端语义闸兜底）
    pub cast_shapes: Option<CastShapeProbe>,
    /// AoE 范围探针（S6-W3 瞄准）：`(查询, 等级)` → 作用范围世界单位。
    /// `None` = Point 形不画范围圈（只换准星光标，降级不阻断）
    pub cast_ranges: Option<CastRangeProbe>,
    /// 装载屏（w3i 五字段的渲染成品）：开窗期全屏覆盖，首帧到达后淡出。
    /// 贴图与 TRIGSTR 解析都在宿主完成（见 [`crate::loading`]）；
    /// `None` = 无装载屏（老行为，直进对局）
    pub loading: Option<crate::loading::LoadingScreen>,
    /// 事件声钩子（轨道⑨ A3c）：选中/连点/发令/新单位 → 宿主探针解析样本
    /// → 宿主出声端。`None` = 静默窗口（未传 `--art` 或无音频设备时宿主自决）
    pub sounds: Option<SoundHooks>,
    /// HUD 控制台背板（美术链）：宿主抽出的原生 HumanUITile04（64×512），
    /// 裁剪平铺在 [`console`] 挂载侧。`None` = 命令栏保持半透明色块
    pub console: Option<ConsoleSkin>,
    /// 单位名字探针（227 余量②/S4）：rawcode → 名。宿主（w3cli render 侧）
    /// 从 objdata names 侧表注入；`None`（未传 `--art`）= hover 回退 4CC 码
    pub names: Option<NameProbe>,
    /// 物品文本探针（270 消费半边）：4CC → 名称/悬停说明（264 ItemStrings
    /// 数据面）。宿主快照注入；`None` = 物品格 hover 回退 4CC（同款降级）
    pub items: Option<ItemTextProbe>,
    /// 单位 3D 模型供给（R3 收官）：kind 档种子 + rawcode 惰性探针，宿主
    /// （w3cli `watch_models` 层）装载。`None`（未传 `--models`）= 全 2D
    /// 精灵路径，行为与本刀之前逐位一致——美术是增益不是门槛
    pub models: Option<ModelSupply>,
    /// 地形高程（R3）：impostor 落地高度 ground_z 用，宿主从 `--map` 的
    /// w3e 直传；`None`（无图漫游窗）= 模型层不启用
    pub terrain: Option<std::sync::Arc<w3formats::w3e::Terrain>>,
    /// GPU 3D 地形（W7 / ADR-0016 c 路线）：`Some` = 窗口走斜视 3D 档
    /// （双相机 + 网格地形 + 动态水面/岸浪/装饰物），`None` = 全 2D 精灵
    /// 路径，行为与本刀之前逐位一致。宿主（w3cli `watch_terrain3d` 层）
    /// 装载贴图页/水帧/岸浪模型/装饰物 MDX；缺件降级不阻断
    pub terrain3d: Option<Terrain3dSupply>,
}

/// 截图计划
#[derive(Debug, Clone)]
pub struct ShotPlan {
    pub at: f32,
    pub path: std::path::PathBuf,
}

/// 与网络线程共享的通道 + 纯逻辑状态。**非 Send**，用 NonSend 资源挂进 App。
pub(crate) struct Viewer {
    frames: Receiver<ServerMsg>,
    /// 上行命令通道：网络线程每轮取空，自己按 ack_tick 打包发出
    orders: Sender<Vec<Order>>,
    view: ClientView,
    renderer: Renderer,
    scene: Option<Scene>,
    /// 距上一帧的秒数（超过 1s 视为断流，trace 里看得见）
    since_frame: f32,
    /// 最近一条上行命令的可读描述 + 已显示时长（秒）。
    /// 命令要下一个 tick 才生效，这段空窗必须给出反馈，否则玩家会重复点。
    note: Option<(String, f32)>,
    /// 已发出的命令批数（HUD 诊断用：它应该随着点击增长）
    orders_sent: u32,
    /// 上一次看到的拒绝计数（用来判断"有没有新的拒绝"）
    seen_rejects: u32,
    /// 商店面板打开的店（None = 关闭）——点击商店实体打开（商店面 v1）
    shop_open: Option<w3proto::EntityId>,
    /// 计分板面板开关（Tab；162 刀）
    scoreboard_open: bool,
    /// 英雄属性页开关（S6 UI·内容半边；O 键——原版路径=点头像，
    /// 入口半边挂 HUD 布局窗落库后的针脚）
    hero_page_open: bool,
    /// 聊天输入框状态（None = 关）。开时键盘归打字（`chat_input` 在
    /// `handle_input` 之前吃事件 + typing 门跳过热键段），鼠标照旧
    chat: Option<crate::chat::ChatBuf>,
    /// 是否在跑无人值守演示
    demo: bool,
    /// 演示已经跑了多久 / 进行到第几步
    demo_t: f32,
    demo_stage: u8,
    /// 下一次重发演示命令的时刻（秒）
    demo_next: f32,
    /// 演示目标在两个路点之间切换
    demo_dir: f32,
    shot: Option<ShotPlan>,
    /// 截图后的计时（等文件真正落盘再退出）
    shot_done_at: Option<f32>,
    elapsed: f32,
    /// A 键攻击移动布防（2.3 玩家侧）：布防后下一次左键 = 攻击移动落点令，
    /// 右键/Esc/发令即解除。RTS 惯例的"A-点击"
    attack_move_armed: bool,
    /// M 键移动布防（S6 热键收口：原版 M targeting）：布防后下一次左键 =
    /// 强制移动落点令（点中敌单位也照走）。与 attack_move 互斥单选
    move_armed: bool,
    /// 施法/用物品布防（真人操作链）：QWER/1-6 布防，下一次左键落令
    /// （Unit 形点空地不落、布防保持），右键/Esc 解除
    cast_armed: Option<crate::input::CastArm>,
    /// 物品拖拽态（S6-W3 客户端半边）：按下物品格记录，位移超阈值 =
    /// 拖拽成立（撤布防），松手三态裁决（`cast::item_drag_release`）。
    /// None = 无拖拽（观战位无面板不进态）
    item_drag: Option<crate::input::ItemDrag>,
    /// 瞄准形态探针（真人操作链）：`None` = 热键布防全按点目标降级
    cast_shapes: Option<CastShapeProbe>,
    /// AoE 范围探针（S6-W3）：布防态 Point 形范围圈半径来源
    cast_ranges: Option<CastRangeProbe>,
    /// 装载屏运行时状态（spawn 数据 + 已显示秒数）；None = 无/已收场
    loading: Option<loading::LoadingState>,
    /// 单位 3D 模型运行时（R3）：`None` = 全 2D 路径
    models: Option<models::ModelRt>,
    /// 事件特效运行时（278）：无供给 = 空转（零特效，不炸）
    fx: fx::FxState,
    /// 伤害数字运行时（S6-W5 余量）：Damage 事件瞬态表（fx 同构消费面）
    damage: damage_text::DamageTextState,
    /// 位置插值台账（284）：20Hz→渲染率平滑——纯显示层
    interp: sync::Interp,
    /// 框选拖拽（S6-W1）：[按下点, 当前点]（物理像素）；None = 无拖拽。
    /// 左键抬起结算：位移 < [`crate::selection::MARQUEE_DRAG_PX`] 按点击
    /// （含 Shift/Ctrl 加减选、双击同类），否则框选己方单位
    marquee: Option<[[f32; 2]; 2]>,
    /// 编队表（S6-W1）：Ctrl+数字 建队 / Shift+Ctrl+数字 加队 / 数字召回
    /// （1-9/0 → 槽 0..=9；数字键由此从物品让位——物品走小键盘）
    groups: Box<crate::selection::Groups>,
    /// 上次点选 (单位, 时刻)：双击同类窗口判定（elapsed 域）
    last_click: Option<(w3proto::EntityId, f32)>,
    /// 面板命中（W2a 拆分刀）：handle_input 每帧写入「minimap/shop/HUD 格
    /// 任一命中」三 bool 的或；select_input::handle_selection 同帧读取做
    /// 点击分流——两系统唯一的跨系统交接
    panel_hit: bool,
    /// 小地图攻击警报台账（警报刀）：己方受击 ping + gen 去重钟
    alerts: Vec<minimap::AlertPing>,
    alerts_gen: u32,
    /// GPU 3D 地形供给（boot_3d 在 Startup 吃掉）；`None` = 2D 档
    t3d_supply: Option<terrain3d::Terrain3dSupply>,
    /// 3D 档运行时（boot_3d 建静态网格后落座）；`None` = 2D 档
    t3d: Option<terrain3d::Terrain3dRt>,
}

/// 标记：所有由场景推导出来的实体，每帧整体重建
#[derive(Component)]
struct UnitSprite;

/// 标记：地形底图（只建一次）
#[derive(Component)]
struct TerrainSprite;

/// 左上角状态栏（第一行：对局状态）
#[derive(Component)]
struct HudLine;

/// 左上角状态栏（第二行：选中/命令/拒绝）
#[derive(Component)]
struct HudNote;

/// 起窗口并阻塞到退出。`frames` 由网络线程喂，`orders` 反向送出。
/// `art` 是 `(类别, 阵营, 贴图)` 清单——由 CLI 从游戏 MPQ 解出，渲染层本身
/// 不碰 MPQ（保持它只依赖 w3formats 的分层约束）
pub fn run(
    cfg: WatchConfig,
    terrain: TerrainImage,
    art: Vec<(w3proto::EntityKind, u8, w3formats::blp::Texture)>,
    frames: Receiver<ServerMsg>,
    orders: Sender<Vec<Order>>,
) {
    let viewport = cfg.viewport;
    let mut renderer = Renderer::from_image(terrain, viewport);
    for (kind, team, tex) in art {
        renderer.set_art(kind, team, tex);
    }
    // R3 模型层：供给在场才建运行时（None = 全 2D 路径，逐位不变）
    // 单位层与事件特效（278）共用一份供给：fx 先摘走再 move 给单位层；
    // 供给缺席 = 两者全降级（2D 单位 + 零特效）
    let (model_rt, fx_state) = match cfg.models {
        Some(mut supply) => {
            let fx_state = fx::FxState::boot(std::mem::take(&mut supply.fx));
            (Some(models::boot(supply, cfg.terrain)), fx_state)
        }
        None => (None, fx::FxState::default()),
    };
    renderer.hero = cfg.hero;
    renderer.me = cfg.player;
    // 一进游戏就选中自己的英雄：这是 RTS 惯例，也让 HUD 第二行一开就有内容
    // （观察位没有英雄，开局无选中——HUD 相应段留空，不炸）
    renderer.selection = cfg.hero.into_iter().collect();
    if let Some(s) = cfg.scale {
        renderer.camera.scale = s.clamp(Camera::MIN_SCALE, Camera::MAX_SCALE);
    }
    // W7 GPU 地形：供给在场 = 窗口走斜视 3D 档。先给场景层换投影
    // （project3/贴地反投影/可见域扩展），再供给进 Viewer 等 boot_3d 消费
    let t3d_supply = cfg.terrain3d;
    if let Some(s) = &t3d_supply {
        renderer.enable_oblique(std::sync::Arc::new(
            crate::scene::HeightField::from_terrain(&s.terrain),
        ));
    }
    let three_d = t3d_supply.is_some();

    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: cfg.title.clone(),
            resolution: bevy::window::WindowResolution::new(viewport[0] as u32, viewport[1] as u32),
            ..default()
        }),
        ..default()
    }));
    // CJK 字体（W6b）：Some 时在默认字体句柄哨兵处覆写资产（bevy_text
    // 内置 FiraMono 被真 TTF 顶替）——全部 `TextFont::default()` 零改动
    // 全局生效；坏字节在此被 Font 校验拒收 → 保持内置（None 语义）
    if let Some(bytes) = &cfg.font {
        let mut fonts = app
            .world_mut()
            .resource_mut::<bevy::asset::Assets<bevy::text::Font>>();
        fonts
            .insert(
                bevy::asset::AssetId::<bevy::text::Font>::default(),
                bevy::text::Font::from_bytes(bytes.to_vec()),
            )
            .expect("默认字体哨兵必在场（bevy_text default_font 特性默认开）");
    }
    // 标题栏 FPS 计（客户端调试）：原始标题存在资源里，0.5s 节流重拼
    app.insert_resource(fps::FpsTitle::new(cfg.title.clone()));
    app.insert_non_send(Viewer {
        frames,
        orders,
        view: ClientView::new(),
        renderer,
        scene: None,
        since_frame: 0.0,
        note: None,
        orders_sent: 0,
        seen_rejects: 0,
        demo: cfg.demo,
        demo_t: 0.0,
        demo_stage: 0,
        demo_next: 0.0,
        demo_dir: 1.0,
        shot: cfg.shot,
        shot_done_at: None,
        elapsed: 0.0,
        attack_move_armed: false,
        cast_armed: None,
        item_drag: None,
        move_armed: false,
        cast_shapes: cfg.cast_shapes,
        cast_ranges: cfg.cast_ranges,
        models: model_rt,
        fx: fx_state,
        damage: damage_text::DamageTextState::default(),
        interp: sync::Interp::new(1.0 / cfg.tick_rate.max(1) as f32),
        marquee: None,
        groups: Box::default(),
        last_click: None,
        panel_hit: false,
        alerts: Vec::new(),
        alerts_gen: 0,
        shop_open: None,
        scoreboard_open: false,
        hero_page_open: false,
        chat: None,
        t3d_supply,
        t3d: None,
        loading: cfg
            .loading
            .filter(|s| {
                !(s.images.is_empty()
                    && s.title.is_empty()
                    && s.subtitle.is_empty()
                    && s.text.is_empty())
            })
            .map(|screen| loading::LoadingState { screen, held: 0.0 }),
    })
    .insert_resource(audio::SoundState::new(cfg.sounds));
    // Startup 链：3D 档把 2D 悬停/瞄准圈两个 Startup 挂载换成 boot_3d
    // （双相机 + 静态网格 + 3D 贴花圈；setup 里相应跳过 Camera2d/TerrainSprite）
    if three_d {
        app.add_systems(
            Startup,
            (
                setup,
                console::attach_console_skin,
                spawn_name_tip,
                terrain3d::boot_3d,
                spawn_marquee_rect,
                spawn_game_over_panel,
            )
                .chain(),
        );
    } else {
        app.add_systems(
            Startup,
            (
                setup,
                console::attach_console_skin,
                spawn_name_tip,
                spawn_hover_ring,
                spawn_aim_ring,
                spawn_marquee_rect,
                spawn_game_over_panel,
            )
                .chain(),
        );
    }
    // Update 主链（Bevy 元组上限 20）：3D 档换 sync_units/sync_camera、
    // 悬停圈出链外，事件特效（fx::sync_fx——圆影窗在途文件）不注册，
    // fx 板 3D 化记 ADR-0016 余量
    if three_d {
        app.add_systems(
            Update,
            (
                chat_input,
                handle_input,
                pump_frames,
                terrain3d::sync_units_3d,
                update_hud,
                refresh_bar,
                refresh_tooltip,
                shop::refresh_shop,
                scoreboard::refresh_scoreboard,
                refresh_chat,
                refresh_chat_log,
                refresh_minimap,
                refresh_name_tip,
                terrain3d::advance_water,
                terrain3d::sync_camera_3d,
                trace,
                demo_driver,
                loading::refresh_loading,
                auto_shot,
            )
                .chain(),
        );
        // 链外单挂（主链 20 上限）：装饰物重烘——死亡签名变化才动网格
        app.add_systems(
            Update,
            terrain3d::refresh_props_3d.after(terrain3d::sync_units_3d),
        );
    } else {
        app.add_systems(
            Update,
            (
                // chat_input 必须在 handle_input 之前：同帧先吃 Enter/Esc，
                // typing 门才看得到最新开/关状态
                chat_input,
                handle_input,
                pump_frames,
                sync_units,
                fx::sync_fx,
                update_hud,
                refresh_bar,
                refresh_tooltip,
                shop::refresh_shop,
                scoreboard::refresh_scoreboard,
                refresh_chat,
                refresh_chat_log,
                refresh_minimap,
                refresh_name_tip,
                refresh_hover_ring,
                sync_camera,
                trace,
                demo_driver,
                loading::refresh_loading,
                auto_shot,
            )
                .chain(),
        );
    }
    // 框选矩形刷新：链外单挂（Update 链已到 Bevy 元组上限 20）——只读
    // viewer.marquee 的 UI 显隐，与链内系统无数据交接，仅需晚于
    // handle_input（同帧看到最新拖拽点）
    // 选择接线（W2a 拆分刀）：编队/左键全生命周期/F1——链外单挂，
    // 同帧晚于 handle_input（读 panel_hit）
    app.add_systems(Update, hero_page::refresh_hero_page.after(pump_frames));
    app.add_systems(Update, handle_selection.after(handle_input));
    // FPS 读数链外单挂：无依赖无顺序约束，2D/3D 两档共用
    app.add_systems(Update, refresh_fps_title);
    app.add_systems(Update, header::refresh);
    // 学技「+」角标显隐（W2a）：读 panel 余量/槽码——链外单挂同款约束
    app.add_systems(Update, hud::refresh_learn_badges.after(handle_input));
    app.add_systems(Update, refresh_marquee_rect.after(handle_input));
    // 终局画面显隐（W6a）：view.winner 驱动——链外单挂同款约束
    app.add_systems(Update, refresh_game_over);
    // 伤害数字 v1（S6-W5 余量）：advance 在 pump_frames 内落表，链外单挂
    // 同帧刷新；UI 文本面 3D/2D 双档同挂（scene.entity 投影两档都对，
    // 不同于 fx 板的 3D 缺席——那是贴图/impostor 面的事）
    app.add_systems(Update, damage_text::refresh_damage_text.after(pump_frames));
    // 瞄准圈 + 准星光标：链外单挂（同 marquee 约束），只读布防态与光标；
    // 3D 档换贴花版（同一批 Viewer 状态），悬停圈 3D 版同款挂法
    if three_d {
        app.add_systems(Update, terrain3d::refresh_aim_3d.after(handle_input));
        app.add_systems(Update, terrain3d::refresh_hover_3d.after(handle_input));
    } else {
        app.add_systems(Update, refresh_aim.after(handle_input));
    }
    // 资源栏刷新（S6-W5 客户端半边）：同 marquee 链外单挂（Update 元组
    // 链满 20 的 W1 约束延续）；独立 UI 系统无顺序依赖
    app.add_systems(
        Update,
        (
            refresh_resources,
            refresh_cooldowns,
            refresh_item_cooldowns,
            refresh_mana_gate,
        ),
    );
    // 链路探针资源：注入过才显示链路行（无网络的漫游窗没有）
    if let Some(link) = cfg.link.clone() {
        app.insert_resource(LinkProbeRes(link));
    }
    // HUD 图标缓存（美术链）：探针缺席 → 格子回退 4CC 文本
    app.insert_resource(icons::IconCache::new(cfg.icons));
    // HUD 控制台背板（美术链）：皮缺席 → 命令栏回退色块
    if let Some(skin) = cfg.console {
        app.insert_resource(console::ConsoleSkinRes(skin));
    }
    // 单位名字探针（227 余量②）：缺席 → hover 回退 4CC 码
    app.insert_resource(name_tip::NameProbeRes(cfg.names));
    // 物品文本探针（270 消费半边）：缺席 → 物品格 hover 回退 4CC
    if let Some(probe) = cfg.items {
        app.insert_resource(hud::ItemTextProbeRes(probe));
    }
    app.run();
}

/// 到点截图并退出。截图是异步落盘的，所以拍完再等半秒才 exit——
/// 直接退会把还没写完的文件截断成 0 字节。
fn auto_shot(
    mut viewer: NonSendMut<Viewer>,
    time: Res<Time>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    viewer.elapsed += time.delta_secs();

    if let Some(at) = viewer.shot_done_at {
        if viewer.elapsed - at > 0.6 {
            exit.write(AppExit::Success);
        }
        return;
    }
    let Some(plan) = viewer.shot.clone() else {
        return;
    };
    if viewer.elapsed < plan.at {
        return;
    }
    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(plan.path));
    viewer.shot_done_at = Some(viewer.elapsed);
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    viewer: NonSend<Viewer>,
    skin: Option<Res<console::ConsoleSkinRes>>,
) {
    // 3D 档：Camera2d 退居 UI 像素层（boot_3d 里另起 identity 投影的
    // 2D 相机接 UI），世界渲染交给 Camera3d——此处不再挂默认 2D 相机
    if viewer.t3d_supply.is_none() {
        commands.spawn(Camera2d);
    }
    commands.insert_resource(CircleTex(images.add(circle_image(64))));
    // 单位美术：一次性把美术表转成句柄（顺序即 Scene::arts 的下标序）
    commands.insert_resource(ArtTex(
        viewer
            .renderer
            .arts()
            .values()
            .map(|t| images.add(image_from_texture(t)))
            .collect(),
    ));
    // 商店面板（商店面 v1）：贴右缘、初始隐藏，refresh_shop 驱动
    shop::spawn_shop_panel(&mut commands);
    // 技能 tooltip 面板（tooltip 刀）：HUD 上方左侧，refresh_tooltip 驱动
    hud::spawn_tooltip(&mut commands);
    // 计分板面板（162 刀）：居中、Tab 开关
    scoreboard::spawn_scoreboard_panel(&mut commands);
    // 英雄属性页（S6 UI·内容半边）：屏幕左中、O 键开关
    hero_page::spawn_hero_page_panel(&mut commands);
    // 聊天输入行（真人聊天链窗口面）：命令栏正上方，Enter 开关
    chat::spawn_chat_line(&mut commands);
    chat::spawn_chat_log(&mut commands);
    // HUD：一行等宽字。用绝对定位贴在左上角，不参与相机变换
    commands.spawn((
        HudLine,
        Text::new("connecting..."),
        TextFont {
            font_size: FontSize::Px(15.0),
            ..default()
        },
        TextColor(Color::srgb(0.92, 0.92, 0.88)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(8.0),
            left: Val::Px(10.0),
            ..default()
        },
    ));
    commands.spawn((
        HudNote,
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(14.0),
            ..default()
        },
        TextColor(Color::srgba(0.80, 0.86, 0.78, 0.95)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(28.0),
            left: Val::Px(10.0),
            ..default()
        },
    ));
    // 底部命令栏（3.14）：技能/物品占位格 + 自家英雄信息 + 链路状态行，
    // 热键提示收进栏内右区（顶替原先单独的一行底部提示文本）
    spawn_command_bar(&mut commands);
    // 资源栏（S6-W5 客户端半边）：右上金/木/粮行——数据缺席整行隐藏
    spawn_resource_bar(
        &mut commands,
        skin.as_ref().and_then(|s| s.0.resource_layout.as_ref()),
    );
    header::spawn(
        &mut commands,
        skin.as_ref().and_then(|s| s.0.header_layout.as_ref()),
    );
    let t = &viewer.renderer.terrain;
    let handle = images.add(image_from_rgba(t));
    // 小地图（3.14 余量）：同一张烘焙图再挂一份小尺寸
    spawn_minimap(&mut commands, handle.clone());
    // 3D 档：地形不再走 2D 烘焙 Sprite（boot_3d 已上真网格），
    // 但烘焙图本身仍要留一份给小地图
    let center = t.bounds.center();
    if viewer.t3d_supply.is_none() {
        commands.spawn((
            TerrainSprite,
            Sprite {
                image: handle,
                custom_size: Some(Vec2::new(t.bounds.width(), t.bounds.height())),
                ..default()
            },
            // 远在实体之后
            Transform::from_xyz(center[0], center[1], -100.0),
        ));
    }
    // 装载屏（w3i 五字段首渲染）：压轴 spawn，盖住 HUD 与一切
    // （run 构造 Viewer 时已滤掉全空数据——这里 Some 即有内容）
    if let Some(state) = &viewer.loading {
        loading::spawn_loading_screen(&mut commands, &mut images, &state.screen);
    }
}
