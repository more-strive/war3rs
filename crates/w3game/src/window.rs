//! 实时窗口客户端（`window` 特性）：网络桥 + 地形烘焙 + Bevy 上屏的组装入口。
//!
//! 这一层刻意薄——所有窗口内逻辑（相机跟随、输入、HUD）都在 `w3render::app`，
//! 这里只负责把「连接 → 会话参数 → 底图 → 美术表 → app::run」按顺序接起来。

use w3formats::blp::Texture;
use w3proto::EntityKind;
use w3render::app::{self, LinkNote, ShotPlan, WatchConfig};

use crate::bridge::LinkStatus;

/// 窗口客户端参数。会话参数（player/hero/tick_rate）由握手填，不在此列。
pub struct WatchArgs {
    /// 客户端本地公开地图资源与归档指纹；不含服务端模拟状态。
    pub map: Option<(u64, w3formats::w3e::Terrain)>,
    pub addr: String,
    pub name: String,
    pub viewport: [f32; 2],
    pub scale: Option<f32>,
    /// 无人值守验收：开窗 `at` 秒后截图到 `path` 并退出
    pub shot: Option<ShotPlan>,
    /// 无人值守演示：自动选中英雄并发一条命令，验证输入→命令→服务器→画面
    pub demo: bool,
    /// 以观察位加入：全量无迷雾、不可发命令（HUD 显示 spectator，无开局选中）
    pub spectate: bool,
    /// CLI 预烘焙的成品底图（[ART3D R7]）：`--art`+`--map` 双全时由 w3cli
    /// `bake_with_art` 产出直传——本 crate 不碰 MPQ 的分层约束保持。
    /// 缺席回退内置烘焙（`terrain::resolve_watch_image` 三档），美术是增益
    /// 不是门槛（ADR-0002）。
    ///
    /// [ART3D R7]: ../../docs/ART3D.md
    pub terrain_image: Option<w3render::TerrainImage>,
    /// GPU 3D 地形供给（ADR-0016/W7）：宿主（w3cli watch_terrain3d 层）装载
    /// 瓦片/水/岸浪/装饰物全链素材；缺席 = 平面 2D 档逐位保持。
    pub terrain3d: Option<w3render::app::Terrain3dSupply>,
}

/// 连服务器并开窗口，阻塞至窗口关闭。
///
/// 美术表由调用方装载（资产抽取在工具层 w3cli，本 crate 不依赖 w3mpq）；
/// 缺席时单位以色块呈现，降级不阻断。
// 探针族逐参透传（Icon/CastShape/Sound/Console/Name 各自独立可选，
// 束进结构体的收益抵不过逐调用点再长一层解包——hud.rs 同款注解）
#[allow(clippy::too_many_arguments)]
pub fn run_watch(
    args: WatchArgs,
    art: Vec<(EntityKind, u8, Texture)>,
    icons: Option<w3render::app::IconProbe>,
    cast_shapes: Option<w3render::app::CastShapeProbe>,
    // AoE 范围探针（S6-W3 瞄准）：缺席 = Point 形不画范围圈只换准星
    cast_ranges: Option<w3render::app::CastRangeProbe>,
    // 装载屏（w3i 五字段的渲染成品）走参数而非 WatchArgs 字段：
    // 宿主（w3cli render 侧）装载地图时顺手提取，构造 WatchArgs 的
    // 调用方（main.rs）不必逐字段跟着长
    loading: Option<w3render::LoadingScreen>,
    sound_probe: Option<w3render::app::SoundProbe>,
    // HUD 控制台背板（美术链）：宿主抽出的原生 HumanUITile04——裁剪
    // 平铺在 w3render 挂载侧（同装载屏的「宿主解图、客户端摆挂」分工）
    console: Option<w3render::app::ConsoleSkin>,
    // 单位名字探针（227 余量②/S4）：rawcode→名，宿主从 objdata names
    // 侧表注入；缺席 = hover 回退 4CC 码（IconProbe 同款降级）
    names: Option<w3render::app::NameProbe>,
    // 单位 3D 模型供给（R3 收官）：kind 档种子 + rawcode 惰性探针，宿主
    // （w3cli watch_models 层）装载；缺席 = 单位全走 2D 精灵路径
    models: Option<w3render::app::ModelSupply>,
    // 物品文本探针（270 消费半边）：4CC → 名称/悬停说明，宿主从 objdata
    // item_strings 侧表快照注入；缺席 = 物品格 hover 回退 4CC
    items: Option<w3render::app::ItemTextProbe>,
) -> Result<(), Box<dyn std::error::Error>> {
    let bridge = if args.spectate {
        crate::bridge::NetBridge::connect_spectate(&args.addr, &args.name)?
    } else {
        crate::bridge::NetBridge::connect(&args.addr, &args.name)?
    };
    let meta = bridge.meta;
    let spect = meta.spectator;
    w3proto::validate_map(meta.map_hash, args.map.as_ref().map(|(hash, _)| *hash))?;
    if spect {
        println!(
            "已加入   : 观察位 {}（{}Hz，服务器 {}）",
            meta.player, meta.tick_rate, args.addr
        );
    } else {
        println!(
            "已加入   : 玩家 {} / 英雄 {} / {}Hz（服务器 {}）",
            meta.player,
            meta.hero
                .map_or_else(|| "待选人".into(), |id| id.to_string()),
            meta.tick_rate,
            args.addr
        );
    }

    // 底图三档（R7）：CLI 预烘焙成品直传 > 图内 w3e 程序配色 > 内置合成
    // 竞技场——回退与旧行为逐位一致（terrain.rs 单测锁）
    let prebaked = args.terrain_image.is_some();
    let img =
        crate::terrain::resolve_watch_image(args.map.as_ref().map(|(_, t)| t), args.terrain_image);
    let source = if prebaked {
        "预烘焙真贴图"
    } else {
        "内置烘焙"
    };
    println!(
        "地形     : {}×{} 像素（{source}），范围 {:.0}×{:.0} 世界单位",
        img.width,
        img.height,
        img.bounds.width(),
        img.bounds.height()
    );
    // GPU 3D 档（W7）：底图退居小地图，主画面走斜视相机 + 真网格
    if args.terrain3d.is_some() {
        println!("地形档   : GPU 3D（斜视相机/崖面/动态水面/岸浪/装饰物）");
    }
    println!("操作     : WASD/方向键平移 · 滚轮缩放 · 左键选中 · 右键移动/攻击 · 空格停止 · F 跟随 · QWER 施法 / 1-6 用物品 · Esc 退出");

    // 链路状态探针（4.1 会话 UX）：把桥的 LinkStatus 映射成 UI 语义——
    // w3render 不依赖 w3game，两边在这一个闭包里握手。要在 bridge.frames
    // 被 move 进 app::run 之前取走（探针只借共享状态句柄，不碰通道）
    let status = bridge.link_status_fn();
    let link: app::LinkProbe = std::sync::Arc::new(move || match status() {
        LinkStatus::Online { .. } => LinkNote::Online,
        LinkStatus::Connecting => LinkNote::Connecting,
        LinkStatus::Reconnecting { attempt } => LinkNote::Reconnecting(attempt),
        LinkStatus::Abandoned => LinkNote::Abandoned,
    });

    // 事件声（A3c，`audio` 特性）：Speaker 住专用线程（rodio 输出流 !Send，
    // 进不了 bevy 资源）——宿主 `SoundSink` 经通道递活儿；开机提示音随
    // 线程启动播（A2 冒烟延续，链路活性自证）。无设备/缺探针都静默降级。
    #[cfg(feature = "audio")]
    let sounds = {
        let worker = crate::audio::spawn_sound_worker();
        match (worker, sound_probe) {
            (Some(tx), Some(probe)) => {
                let tx = std::sync::Arc::new(tx);
                println!("音频     : 事件声已接线（开机提示音为链路冒烟）");
                Some(w3render::app::SoundHooks {
                    probe,
                    sink: std::sync::Arc::new(move |d: &w3render::app::SoundData| {
                        let _ = tx.lock().map(|t| {
                            t.send(crate::audio::PlayJob {
                                samples: d.samples.clone(),
                                rate: d.sample_rate,
                                channels: d.channels,
                                volume: d.volume,
                                pan: d.pan,
                            })
                        });
                    }),
                })
            }
            (Some(_), None) => {
                println!("音频     : 出声可用，未传 --art，事件声静默");
                None
            }
            (None, _) => {
                println!("音频     : 无输出设备，静默运行");
                None
            }
        }
    };
    #[cfg(not(feature = "audio"))]
    let sounds = {
        let _ = &sound_probe;
        None
    };

    app::run(
        WatchConfig {
            viewport: args.viewport,
            title: if spect {
                format!("war3rs — 观察位 {}", meta.player)
            } else {
                format!(
                    "war3rs — 玩家 {}（英雄 {}）",
                    meta.player,
                    meta.hero
                        .map_or_else(|| "待选人".into(), |id| id.to_string())
                )
            },
            scale: args.scale,
            // 观察位无我方身份：HUD 落到 spectator 分支，无金描边/开局选中
            player: if spect { None } else { Some(meta.player) },
            hero: meta.hero,
            tick_rate: meta.tick_rate,
            shot: args.shot,
            demo: args.demo,
            link: Some(link),
            // HUD 图标探针（美术链）：宿主（w3cli render 侧）装载，缺席 =
            // 技能/物品格回退 4CC 文本
            icons,
            // 瞄准形态探针（真人操作链）：缺席 = 布防全按点目标降级
            cast_shapes,
            cast_ranges,
            // 装载屏：w3i 五字段的渲染成品（贴图/文本全在 w3cli 解好）
            loading,
            // 事件声钩子（A3c）：None = 静默窗口
            sounds,
            // HUD 控制台背板：None = 命令栏回退色块
            console,
            // 单位名字探针：None = hover 回退 4CC 码
            names,
            // 单位 3D 模型供给（R3）：None = 全 2D 精灵路径（逐位保持旧行为）
            models,
            items,
            // 地形高程（R3 ground_z）：w3e 直传（Arc 共享，烘焙底图之外
            // 的第二份消费——两档各自独立降级）
            terrain: args
                .map
                .as_ref()
                .map(|(_, t)| std::sync::Arc::new(t.clone())),
            // CJK 字体槽（W6b）：None = 内置字体（全 ASCII）。宿主装配
            // （w3cli fonts 模块装载→WatchArgs 透传）归 main 面空窗后跟随
            font: None,
            // GPU 3D 地形供给（W7）：None = 平面 2D 档逐位保持
            terrain3d: args.terrain3d,
        },
        img,
        art,
        bridge.frames,
        bridge.orders,
    );
    Ok(())
}
