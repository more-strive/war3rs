# P1 客户端窗口输入面——game_client 输入环接线（2026-11-16）

## 目标

P1 启动与前端基础链之窗口宿主输入刀：正式客户端入口 `game_client` 的
**键盘/鼠标/修饰键/焦点/重复输入采集与路由**（当前 windowed 模式明示
「不接游戏键义路由，E-0174 归属窗沿留」=本刀认领面）+ 窗口模式选择器
（全屏/窗口化，E-0139 已证选择器）接线。**不宣称可玩**（PLAYABILITY 恒假
不动）；未证输入分支=结构化注记（Unknown/Noted），零伪造命令。

## 查库与认领核对（先查库后动刀）

- e0174.md 尾认领块=2026-11-16 input_ring 班（已收班 7b2ec187），沿留明示
  「winit 鼠标/滚轮宿主适配（归未来 winit 入口窗）+ Win32Ring 来源的宿主
  采集接线」——前者即本刀，后者=win32 泵运行期面沿留（真机域，本刀不触）。
- game_client.rs:1101 注记「键盘/鼠标等游戏输入路由不接（E-0174 归属窗
  沿留）」——归属窗=本刀，无他窗在途（git log + TRACKS TR-WIN 认领空）。
- matrix.md §3 行 138「焦点与输入优先级」未决项含「winit 鼠标适配」=本刀
  收口项。
- 零新 REA job（纯消费写码窗）；查库无「窗口化/全屏选择器」空洞——E-0139
  已闭合（fullscreen_select 产品面在库）。

## 证据契约（消费证据全为既有 E-ID）

| 面 | 证据 | 消费方式 |
|---|---|---|
| 引擎输入回调逐消息表（掩码门/键码门/双模式移动/滚轮/焦点对/关闭） | E-0174 D7（+e0174 消费注记 input_wndproc/source 已落码） | 宿主域构造器全经 `mouse_button_gate`/`key_gate`/`normalize_ring` 同源表，零复制 |
| winit 键事件形状（repeat 旗标/VK 宿主转写） | E-0174（input_ring 消费注记） | `WinitKeyInput`→`winit_key` 既有面复用 |
| 修饰键=消费期活读（GetKeyState 高位带） | E-0117④ | `ModifierSnapshot` 快照=宿主供给 bool 化（winit ModifiersChanged/KeyboardInput 旗标），不参门序判定 |
| 鼠标无会话命令面（反证） | E-0101⑥ | 鼠标/滚轮/字符/IME/焦点族→`InputEvent::Unknown` 结构化去向注记（`no_session_note` 单一源） |
| ESC 键域=0x200 键码域帧族（非 VK 域） | E-0167⑥/E-0146 | ESC 经 VK 域=NoSessionCommand 注记，不造映射 |
| 激活链 press→release→click→暂停命令对 | E-0094④/E-0213 面② | 激活门读数=宿主显式输入（默认 blocked=本入口无 glue 焦点面；`--activate-gate open`=诊断注入，--open-gate 同纪律） |
| 全屏/窗口化分支选择器（"Gfx Fullscreen" 基值默认 1+命令行翻转） | E-0139/E-0142（devchain::backend::fullscreen_select） | `--fullscreen`/`--window` 开关（原版开关 7/8 同名语义）；基值=证据默认 1（活注册表读数沿留=E-0036 hive/前缀未证） |
| 偏好→模式最近邻匹配（距离平方最小+adapter 硬谓词） | E-0139（devchain::nearest_mode） | 全屏支：winit 显示器 VideoMode 枚举→`ModeRecord`→nearest_mode 选中→`Fullscreen::Exclusive` |
| 窗口化支 CW_USEDEFAULT×4（偏好宽高不经初始尺寸） | E-0012/E-0078/E-0131 | 窗口化支窗口创建零改动（现状即契约） |
| 泵/记录后端双轨（Recording/Win32） | E-0104/E-0174 消费注记 | 窗口层记录后端测试=RecordingPump/EngineWndprocIo 记录实现驱动 wndproc 环↔winit 适配等价对拍 |
| 发送门读数缺省 | FrameInput::tick 既有缺省=SendGateReadings::OPEN | 沿用（帧驱动缺省口径不动） |

### 边界（勿越）

1. **WM_CHAR/IME 族不适配**：环载体=`sext16(lParam)` 字面（e0174 未决②，
   非字符码），winit 无该域；IME 族门控字段 wparam/lparam 不可复原——
   `WINIT_UNADAPTED_FAMILIES` 常量表注记，不造面。
2. **鼠标 Δ+回中模式不造**：双模式门=引擎运行期读数（DAT_6fbdaa10），winit
   只有绝对客户坐标面——MouseMove 恒 absolute=true（宿主域能力边界注记）。
3. **滚轮单位换算=公开 SDK 域**：winit LineDelta(±1.0/档)×120（WHEEL_DELTA
   公开常量）→ WM delta；PixelDelta=不支持（计数不伪造）。
4. **激活门读数不猜**：默认 blocked（flags 0x40 拦，E-0094④ 门面）；open=
   显式 CLI 诊断注入（war3_game --open-gate 先例）。
5. **Win32Ring 运行期接线沿留**（win32 泵+真 wndproc 实窗）：真机域，本刀
   只做 Recording 记录后端等价对拍。
6. game_client 结构根**不因此刀变可玩**：PLAYABILITY/未决清单零改动。

## 验收输入/预期（无头自动化）

1. **lib 测 `client_input_winit_e0174`**（render 门）：
   - 窗口层记录后端等价对拍：RecordingIo 驱动 `engine_input_wndproc`
     （WM_LBUTTONDOWN/RBUTTON/MBUTTON/XBUTTON1/2、MOUSEMOVE 绝对、
     MOUSEWHEEL、WM_CLOSE、WM_ACTIVATE+WM_ACTIVATEAPP 对）→ RingLog16 记录
     →`normalize_ring` ↔ winit 宿主构造器输出逐字段相等（mask/坐标/delta/
     idle_gate/方向）。
   - `WinitInputHost`：winit WindowEvent 值序列（键盘 press/repeat/release、
     修饰键、鼠标、移动、LineDelta 滚轮、Focused 失活、CloseRequested）→
     环内 NormalizedInput 断言+unrouted 计数（未映射键零伪造）。
   - headless 输入序列（Booty Bay 真档+FrameDriver 全链，input_ring 测试
     先例）：focus→move→L down/up→wheel→Space down/up（gate=OPEN）→
     断言 ToggleSubmitted(Pause)+session paused；再 Space down/up→Unpause；
     鼠标/滚轮行=Noted 注记零命令。
2. **子进程测 `game_client_entry` 增例**：
   - `--headless --input-script "@1:key:0x0d:down;@2:key:0x0d:up"
     --activate-gate open --frames 8`→exit 0+SUMMARY 含 inputs_pushed=2/
     pause_outbound=1；
   - 缺省 gate（blocked）同脚本→pause_outbound=0（ActivateBlocked 注记）；
   - `--input-script` 坏 token→ARG-ERROR exit 2。
3. 回归：input_ring/game_input 域套件+frame_driver+game_client_entry 全绿；
   `cargo check -p war3`（默认）零新警；rustfmt 触及文件。

## 真机验证登记（headless 不可替代，归 TR-HARNESS/他机）

- T1 实窗输入序列：winit 实窗口键鼠序列→帧驱动命令流与无头对拍。
- T2 独占全屏试探：`Fullscreen::Exclusive` 实切换+最近邻选中档位实录。
- T3 Win32Ring 运行期接线：win32 泵+引擎 wndproc 挂真窗（E-0104 未决④族）。

## 未决项（不伪造清单）

- U-A WM_CHAR/IME winit 不适配（见表 WinT_UNADAPTED；e0174 未决②同族）。
- U-B "Gfx Fullscreen" 活注册表读数（E-0036 hive/根前缀未证）→基值=1。
- U-C 激活门读数=无 glue 焦点面（blocked 默认）；T2/T1 真机三项见上。
- U-D ESC→对局面板链键码域 0x200（E-0167⑥）——VK 域不造映射（沿留）。

## 实现范围（刀面）

- `crates/war3/src/game_input/source.rs`：宿主域构造器追加段
  （HostMouseButton+host_mouse_button/host_mouse_move/host_wheel/
  host_focus/host_close+WINIT_UNADAPTED_FAMILIES）。
- `crates/war3/src/game_input/winit_host.rs`：新（`#[cfg(feature="render")]`）
  ——vk_of/鼠标映射/WinitInputHost（on_window_event+frame 装配+审计计数）。
- `crates/war3/src/game_input.rs`：模块声明一行。
- `crates/war3/src/bin/game_client.rs`：window_event 输入接线+headless
  `--input-script`+`--fullscreen/--window`+`--activate-gate`+SUMMARY 增字段。
- `crates/war3/Cargo.toml`：`[[test]] client_input_winit_e0174
  required-features=["render"]` 一段。
- `crates/war3/tests/client_input_winit_e0174.rs`（新）+
  `tests/game_client_entry.rs`（增例）。
- 登记：e0174.md 消费注记+EVIDENCE E-0174 行开发列+TRACKS TR-WIN 行+
  matrix 行 138 未决项划线。

## 验证结果（收口回填，实际输出）

- 新测：`client_input_winit_e0174` **7/7**（鼠标八键族等价+捕获面/移动滚轮关闭等价/焦点对状态等价/键核修饰键双写+未映射计数/vk_of 面孔表/映射核+帧装配/headless 输入序列全链〔Booty Bay：blocked 门 ActivateBlocked 零命令→open 门暂停命令对→噪声帧全 Noted→再激活恢复〕）；`game_client_entry` **7/7**（+3：open 门 `inputs_pushed=4 pause_outbound=2 input_notes=2`/blocked 门 `pause_outbound=0`/坏 token 码 2）。
- 同域回归 9 套件 **102 测全绿**：input_ring 4+input_cmdqueue 18+input_stamped_tickread 11+game_input 23+frame_driver 9+window_input_wndproc 15+window_pump_backend 8+client_input 7+game_client_entry 7。
- `cargo test --lib game_input` 2/2；`cargo check -p war3`（默认）0 警告；触及文件 rustfmt（--edition 2021）clean；`cargo check --bin game_client` 0 警告。
- `evidence_index_format`：本刀 E-0174 行过（列上限测全过）；工作树现存红=**他窗在途 E-0236 行**（状态列非枚举段「五面收口」），非本刀 hunk——提交不含该行，HEAD 不受影响。
- 实现期证据精化一则：**X 键族（0x20B/0x20C）lParam HIWORD=XBUTTON1/2 指示位非 y 坐标**（公开 SDK）——宿主构造器 f3=指示位、入队字面与 wndproc 同位形（等价对拍钉死）；连带修正 vk_of 数字键 VK（'5'→0x35 非 5，公开 SDK 恒等域）。

## 收口

- 提交面：`game_input/source.rs`（宿主域构造器追加段）+`game_input/winit_host.rs`（新）+`game_input.rs`（模块声明+re-export）+`bin/game_client.rs`（输入接线+CLI 四开关+SUMMARY 记账）+`Cargo.toml`（[[test]] 一段）+两测试档+`docs/evidence/e0174.md`（消费注记）+EVIDENCE/TRACKS/matrix 三行（共享文件外科式暂存=仅本刀 hunk）+本计划档。
- 共享文件他窗在途（不碰不代提交）：EVIDENCE E-0236 行/E-0182 行、TRACKS TR-FONT 两 hunk、matrix 行 24/26 区段、e0182.md、e0236.md、job-e0236*/probe_e0182*（E-0236 字体窗+E-0182/0211s 取证窗）。
