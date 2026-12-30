# 对局模态菜单光标同步

## 认领与复用

- 基线 `aca81c9b7`。认领 `game_client` 对局窗口在模态分流时的光标镜像与 DotA HUD 定向回归。已核查输入和 HUD 近邻任务，沿用 `battle-top-hud-20261221.md` 的模态拦截契约。
- 已查 `docs/CONVENTIONS.md`。复用 `MatchMenu::on_event`、`WinitInputHost::{on_window_event,set_cursor_position}`、`MousePanState::{on_cursor_moved,on_cursor_left}` 和 `top_hud_dota_play` 的真档夹具。架构 O-2 涉及窗口呈现文件，本次仅将窗口输入采集和模态判定归入可独立驱动的函数。

## 证据与验收契约

- 安装目录 `testdata/WarcraftIIIFrozenThrone`，SHA-256 已核对 E-0001。War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`，Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- E-0174 D7。`FUN_6f153710` 的绝对移动支调用 `ScreenToClient`，经 `FUN_6f153df0` 写 `DAT_6fbdab80/84/88`。核对 `evidence/raw/out-20261111133254-e142c-key-strings-13hk.json` 与 `evidence/raw/out-20261112030824-e0174e-msg-gates-0iss.json` 的 `content[].text.normalized_result`。宿主坐标缓存应在菜单消费事件时更新。输入环继续接受现有分流放行的事件。
- E-0335 Q4。`FUN_6f37a620` 读取拾取器 `[this+0x90/0x94]` 的光标缓存，支持首击取当前坐标的契约。E-0209 C4、E-0333 沿用上栏同钮按放和模态拦截。E-0192 case 8 的 `FUN_6f3a59d0` 为退场族，已核对 `evidence/raw/out-20261112061106-e192a-esc-cases-d5eg.json` 的对应 batch 项。测试从既有 `HudRuntime` 读取上栏和 ESC 按钮的客户区矩形，无新增资源入口或 REA 依赖。
- 上栏打开菜单后，将光标移到返回按钮，按放关闭，随后不移动即左击。输入序列仅含正常世界输入，首击携带返回按钮处的当前客户区坐标，镜头读相同位置。模态内离窗清镜头光标，后续回入以新坐标更新。保持小地图捕获与键鼠滚动状态在模态下的取消逻辑。
- 未决项为原版缓存失效时机、真实窗口关闭模态后的运行期对拍。离窗只影响现有镜头光标有效性，输入宿主继续采用最近移动位置的契约。

## 实现与验证

- `windowed::collect_window_input` 保留模态输入环门控。被菜单消费的移动执行位置写入，移动和离窗都同步镜头光标。小地图业务和拖拽仍经原窗口路由。复用 DotA 真档 HUD 的槽 1/7 串联上栏开菜单、模态移动、返回按钮、关后首击及模态离窗再回入。
- 旧路由回归实测失败，首击携带打开按钮处 `(129, 10)`，预期返回按钮处 `(400, 384)`。修复后测得首击位置与镜头镜像更新，模态移动、点击、离窗及回入事件未入对局输入环。
- `cargo check --offline -p war3 --bin game_client` 通过，仍有既有警告。定向测试 23/23 通过（DotA 真档 HUD 1，MatchMenu 2，窗口输入 8，镜头 6，小地图捕获 6）。日志在 `.local/match-modal-cursor-20261230/`。
- 全量未跑（多窗口令）。真实窗口交互及原版运行期尚未验证。
