//! w3render —— 渲染层
//!
//! 三层结构，**每层都能单独替换**：
//!
//! | 层 | 模块 | 依赖 | 用途 |
//! |---|---|---|---|
//! | 相机/几何 | [`camera`] | 无 | 世界↔屏幕、剔除、跟随夹取 |
//! | 底图 | [`terrain`] | w3formats | w3e → RGBA 位图 |
//! | 底图美术 | [`terrain_art`] | w3formats | Terrain.slk + 地形 BLP → 变体库 |
//! | 场景 | [`scene`] | w3proto | ClientView → 绘制清单 |
//! | 输入 | [`input`] | 无 | 屏幕点击 → 选中 / 命令（纯几何，可单测） |
//! | 聊天输入 | [`chat`] | 无 | 按键 → 缓冲 → `Order::Chat`（纯状态机，可单测） |
//! | 软件光栅 | [`raster`] | 无 | 绘制清单 → RGBA（headless/CI 出图） |
//! | 窗口 | `app` | bevy（特性 `window`） | 同一份绘制清单上屏 |
//!
//! 关键取舍：**软件光栅化和 Bevy 消费的是同一个 [`scene::Scene`]**。
//! 只写 Bevy 的话，渲染正确性就只能靠人眼看窗口——CI 里没有窗口。
//! 现在同一条推导路径既能出 PNG 做逐像素回归，又能上屏，
//! 两边不一致时说明是绘制端的问题，范围立刻缩小一半。
//!
//! # 依赖纪律
//!
//! 本 crate **不依赖 `w3sim` / `w3server`**。客户端的画面只能来自
//! 服务器按可见性过滤后的 `ClientView`——渲染层连"偷偷查一下真实世界"的
//! 代码路径都没有。这条约束在 CI 里用 cargo tree 检查（见 ci.yml）。

#![deny(unsafe_code)]

pub mod camera;
pub mod cast;
pub mod chat;
pub mod cliff_art;
pub mod color;
pub mod input;
pub mod loading;
pub mod model;
pub mod raster;
pub mod scene;
pub mod selection;
pub mod shore;
pub mod sound;
pub mod terrain;
pub mod terrain3d;
pub mod terrain_art;
pub mod water_art;

#[cfg(feature = "window")]
pub mod app;
#[cfg(feature = "window")]
pub mod viewer;

pub use camera::{Bounds, Camera, Oblique};
pub use color::Rgba;
pub use loading::{LoadingImage, LoadingScreen};
pub use raster::Raster;
pub use scene::{FloatText, Marker, MarkerKind, Renderer, Scene, Sprite};
pub use terrain::{bake, bake_with_art, BakeOptions, TerrainImage};
pub use terrain3d::render as render_terrain3d;
pub use terrain_art::{MissReason, TileArt};
pub use water_art::{WaterArt, WaterMiss};
