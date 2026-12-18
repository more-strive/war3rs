# 开始游戏界面缩放与左下角 FPS

## 目标与证据契约

- 加载后进入对局时，已最大化或拉伸的窗口用当前客户区尺寸布置 HUD、F10 菜单和按钮命中区。`game_client` 已使用实际交换链尺寸渲染，HUD 仍读取会话绑定时的 800×600。沿用 E-0297 / E-0313 的 `UiScale::from_host`，宽、高分别映射到 0.8、0.6 逻辑域。E-0167 `FUN_6f380050`、E-0192 `FUN_6f3b1ea0` 和 `UI\FrameDef\UI\EscMenuMainPanel.fdf` 提供对局面板和按钮锚点。
- 局域网开始游戏前的玩家槽和势力标题按 UI 高度投影。E-0321 Q2 `FUN_6f2998f0` 逐行按槽高推进，E-0287 增补 L/P 给出 `[FontHeights] ChatroomHeaders + 0.003`。去掉会在小窗口截断缩放的固定像素下限。
- 菜单和对局的可见 FPS 使用左下角锚点，依据本轮用户指认及菜单台账第 36 轮。按实呈帧数与经过时间更新。沿用 E-0224 `FUN_6f0d0310` / `FUN_6f0db0c0` 的字形度量和对齐机制。E-0333 的资源条 FPS/mem 站是另一套引擎契约，保留其模型与回归。

## 输入和验收

- 对局 HUD 使用真实 `EscMenuMainPanel.fdf`，在 800×600、1280×720、640×480 及恢复 800×600 时核对 F10 菜单和顶部菜单按钮，验证绘制及命中使用一致的坐标。零尺寸事件保留最近一次有效几何。
- 800×600 与 480×360 下，核对大厅槽行和标题的缩放比例。
- 以一秒 60 帧和两秒 90 帧核对 FPS 分别为 60 和 45。以不同宽高的真字体字形矩形核对 FPS 在左下区域。

## 依赖与未决

- `War3.exe` SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`，`Game.dll` SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，均与本机基准一致。生效 `War3Patch.mpq` SHA-256 `873825f51ea7213e6a62a40f52967036d6f980411d1f7d76172febe12723b53f`，覆盖序沿用 E-0130。对局菜单资源见 `evidence/summaries/e0167-fdf-panels.txt`，大厅排布见 `evidence/summaries/e0321b-teamsetup-ui.txt`。
- 复读已登记 `out-20261112014821-e0167b-escdlg-bodies-c9ss.json`、`out-20261112061106-e192a-esc-cases-d5eg.json`、`out-20261113044528-e0224a-ctextframe-params-7vev.json` 中 `content[].text` 的 `normalized_result`。装载屏 CLoading 依据 E-0165 B2，现有屏 1 的布局和背景使用实时客户区，本轮验证该入口的 FPS 锚点和切相位前后的尺寸衔接。
- 原版运行期像素对拍待验。本轮验证重建端窗口输入、布局与 FPS 输出。

## 验证结果

- `cargo check -p war3 --features "render fontraster win32" --bin game_client --bin menu_preview` 通过。
- 定向测试共 31 项通过。对局菜单 2 项，FPS 采样与加载屏字形落点 2 项，大厅队伍与玩家槽 5 项，对局 HUD 8 项，资源条 FPS/mem 契约 12 项，主菜单宿主缩放与加载屏推进各 1 项。测试使用本地 DotA 地图和安装档。
- 全量未跑（多窗口令）。
- 修复提交 `823b5dd9`。定向验证构建的客户端留在 `.local/start-game-window-layout-fps/game_client.exe`，SHA-256 `2c40d283ed8ad6311c5887b271ec8d3dc2c18eafd204dab1d7c39f8b1b5ed0dc`。菜单无头启动和 DotA 对局两帧冒烟均退出 0，对局冒烟走 WARP 离屏呈现。
- 本地预览打包首次遇到编译器临时目录权限问题，切换到本任务临时目录后 FreeType 重编通过。随后检测到共享工作区有其他窗口修改的 HUD 源，暂停发布，原预览包哈希仍为 `9861105a4430734d9caf7cedf9194e10cf744607a090ae8d7d75f061b59ef79c`。
