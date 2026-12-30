# 对局窗口职责拆分

## 认领与范围

- 基点 `516a16ad7`。认领 O-2 的 `crates/war3/src/bin/game_client/windowed.rs`，以及 `docs/CODE_AUDIT.md`、`docs/ARCHITECTURE_OPTIMIZATION.md` 的对应登记。窗口来源、`ClientApp` 状态、装配及收尾入口留在父模块，窗口输入、生命周期和逐帧呈现分入私有子模块。
- 已查 `docs/CONVENTIONS.md`。保留 `game_input::winit_host::WinitInputHost`、`camstate::MousePanState`、`game_hud::minimap::interaction::MinimapInputState`、`match_menu::MatchMenu`、`game_camera::from_state`、`render::window_gfx::WindowGfx` 和现有共享收尾链，按现有契约移动调用与证据注释。无新增公共代码或资源、REA 依赖。

## 基线与验收

- 安装目录 `testdata/WarcraftIIIFrozenThrone` 的 War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 已核对 E-0001。沿用 E-0012/E-0139 同窗交接及模式选择、E-0174 D7 输入缓存分流、E-0335 Q4 点选和原文件内各消费面的现有契约。相关光标证据原始路径和适用边界见 [上一轮记录](match-modal-cursor-20261230.md)。
- 以基点逐段比较迁移后的内容，核对同窗位置播种、模态输入消费、按键和小地图捕获事件顺序、`RedrawRequested`/`Moved` 帧重入闸、表面取得后推进帧及窗口释放顺序。保持 `phase.rs` 与 HUD 回归入口的调用路径。
- 验收使用默认和 `fontraster` 门下的 `game_client` 编译检查、帧节拍及重入闸、模态光标、DotA 酒馆装配、winit 输入、镜头和小地图捕获定向套件。待验证原版运行期与真实窗口交互，沿用上一轮未决证据边界。

## 实现与验证

- 入口 2236 → 420 行。`lifecycle.rs` 134 行，包含窗口生命周期与全屏模式选择。`input.rs` 810 行，包含 winit 事件分流、HUD/世界点选、小地图拖动、命令下发以及 tooltip 悬停状态。`frame.rs` 925 行，包含帧节拍、重入闸、相机日志、完整 `frame_once` 及其呈现调用。
- 对照基点逐段核对 16 个区域。旧文件导入区以外的每个非空行均纳入一次比对，差异限于模块壳、跨模块可见性和路径以及 rustfmt 格式。四个触及 Rust 文件的 `rustfmt --check` 通过。
- `cargo check --offline -p war3 --bin game_client` 和 `--features fontraster` 两种配置通过，各自既有警告仍为 12、3。`WAR3_REQUIRE_DOTA_CORPUS=1` 下，`game_client` 定向 7/7、`client_input_winit_e0174` 8/8、`game_client_dota_entry_e0211` 3/3、`hud_minimap_runtime_r652` 6/6。`cam_mouse_pan_e0213` 6/6。验证日志及迁移核对脚本见 `.local/game-client-windowed-modules-20261230/`。
- 全量未跑（多窗口令）。真实窗口交互和原版运行期尚未验证。
