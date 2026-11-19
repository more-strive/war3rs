# menu-settings-resource-pipeline 2026-11-19（菜单功能与原版资源管线窗）

## 目标

在 `D:/code/GameCode/war3rs`（worktree `war3rs-w33`，detach 基 `e73c319d`）内让客户端菜单
通过**正常键鼠入口**完成启动、导航、设置、单人模式选择、地图选择、存档与录像选择、返回与
退出，并用本机原版安装语料验证资源读取、覆盖顺序与解析结果。纯消费已登记证据，零新 REA
job；发现空洞即登记（缺失分支/地址/资源字段 + 所需验收输入），继续走证据齐备路径。

优先级：①设置（Options）交互闭合 → ②逐页（SP/Campaign/CustomCampaign/Skirmish/
LoadSaved/ViewReplay+Loading 调用链）→ ③弹窗模态、按钮禁用、退出、LAN 成功/失败。

## 开工基线与核对（本窗实测）

- `main` = `e73c319d`；`python -I scripts/window_stage.py sentinel --fix` → `SENTINEL: clean (index == HEAD tree)`。
- worktree `D:/code/GameCode/war3rs-w33`（detach），`testdata` Junction（`LinkType=Junction`
  已验），`CARGO_TARGET_DIR=/d/code/GameCode/war3rs-w33/target`。
- 二进制哈希（实测 `sha256sum`）：`War3.exe 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、
  `Game.dll e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`——
  与 `docs/EVIDENCE.md` 基准表、`tests/baseline_corpus_audit.rs` 常量逐项一致。
- 已检索 `docs/evidence/`、`evidence/summaries/`、`evidence/raw/` 既有结果，未发现本窗
  需要的新取证动作；下文契约全部引用已登记 ID。

## P1 设置交互证据契约（写码前置，2026-11-19）

### 适用条件

`game_client` 无 `--map`（菜单相位）与 `menu_preview` 共用 `war3::menuflow`；Options 屏
=screen 3（`COptionsMenu`/`OptionsMenu`/槽3 `0x6f296850`/槽55 `0x6f2902c0`）；偏好后端
`--prefs-store memory`（隔离，零真注册表副作用）。

### 消费面 → 证据

| 消费面 | 证据 ID | 代码承载 |
|---|---|---|
| 构建尾初值装载（32 序 + vt10c 5 槽） | E-0289⑤（`FUN_6f295030`；`OPTIONS_INIT_SEQUENCE`/`OPTIONS_INIT_VT10C_SLOTS`） | `glue/evtrt/opttabs.rs::apply_options_prefs_init` + `menuflow/assemble.rs::apply_options_init_at_build` |
| 编辑写集/回滚集 | E-0121④（写集 8 项 {0x1a,0x1b,0x1c,0x1d,0x1e,5,9,10}；回滚集 14 项） | `glue/cases.rs::OPTIONS_PREF_WRITE_SET`/`OPTIONS_PREF_ROLLBACK_SET` |
| case↔偏好 id 对 | E-0121④ + E-0120 事实④（case6→0x1a…case0xe→{9,10}） | `glue/evtrt.rs::dispatch_options` |
| 复选/滑值初值 kind | E-0289⑤（`PrefsInitKind::{Checkbox,Slider,ListSelect,Text,QuadVolume}`） | `opttabs.rs` 全表 |
| OK=写偏好+音频+清 SUSPEND+延迟 `+0x180=2` | E-0120①③ + E-0121② | `evtrt.rs::options_ok` |
| Cancel=重读存储+刷新（条件重读）+同尾段 | E-0121④ + `FUN_6f295c20` 体尾 | `evtrt.rs::options_cancel` |
| 三子页 tab 切换（三段相位 0xf→0x12→0x11） | E-0120② + E-0167①② + E-0166 槽3 注册对 Gameplay=0/Video=1/Sound=2 | `opttabs.rs::OptionsTabs::select/timer` |
| 编辑事件通道族（键 `0x400c0064` 直发） | E-0102 事实③ + E-0120 事实④ | 本窗新增 `glue/evtrt/optsedit.rs` |
| 鼠标命中→case（布局矩形∧槽55 注册集） | E-0244 事实⑦ + E-0174 + E-0222 | `menuflow/mouse.rs::consume_click` |
| 落盘/读回（save 面 + 全量装载） | E-0036 save 面 + E-0005/E-0032 读链 | `menuflow/runtime.rs::save_prefs`、`assemble.rs::load_prefs` |

### 输入

1. **标签切换（真坐标）**：`MOUSE-CANDIDATES screen=3` 实测矩形中心——GameplayButton
   `[594,127,773,158]`→(683,142)、VideoButton `[594,186,773,217]`→(683,201)、
   SoundButton `[594,245,773,276]`→(683,260)；OKButton `[605,478,773,510]`→(689,494)、
   CancelButton `[605,530,773,561]`→(689,545)。
2. **控件编辑（通道载荷）**：`0x400c0064` 直发族 case 号 + 值——复选 case 0x06/0x08/0x0b
   （→pref 0x1a/0x1c/0x1e，Checkbox 归一二值）、滑值 case 0x07/0x09/0x0c
   （→pref 0x1b/0x1d/5）、三态 case 0x0e（→pref 9,10 对）。
3. **确认/取消（真坐标）**：上述 OKButton/CancelButton 中心点。

### 预期状态序与副作用（本窗验收口径）

```
[构建]  OPTIONS-PREFS-INIT events=38 writes=29 flips=9 seq=32 vt10c=5（读 store→控件态 ok_values）
进入3   OPTIONS-PREFS-REINIT（再次读 store→控件态；见未决⑤）
编辑    ControlEdited{screen:3,case,id,value} → PrefApplied{id}（**零 PrefWritten/零落盘**）
OK      PrefWritten{id,value}×写集∩ok_values → PrefApplied → AudioCall{OPTIONS_OK_AUDIO,2}
        → 清 SUSPEND → DelayedWrite{screen:3,value:2} → case0x16 → SetScreen(2)
        → 批尾 PREF-SAVED id=… store=memory（落盘边沿）
Cancel  RollbackRead{id,stored,reapplied}×回滚集 → 控件态回写=stored → UiRefreshed
        → 界内：AudioCall{…,2}+清 SUSPEND+DelayedWrite{screen:3,value:2} → 切回 2
        → **零 PREF-SAVED**（编辑不进注册表）
重进3   OPTIONS-PREFS-REINIT 值 = 落盘值（OK 后=用户编辑值；Cancel 后=原存储值）
```

### 已登记未决（本窗不猜，行为面按注明口径承载）

1. **控件名→偏好 id 对表缺失**：`fdf::slot55::BIND_TABLES` 12 屏不含 Options（E-0166 表集），
   E-0120 未决③「设备族 `FUN_6f023310` 4140B 体设备枚举结构未逐字段」——因此复选框/滑条
   **无法**由坐标命中映射到偏好 id。本窗编辑输入面 = 通道事件（case+值，即原版控件自身向
   槽3 投递的形态），坐标命中仅覆盖已注册按钮（tab/OK/Cancel）。所需验收输入：Options 三
   子页控件名表或控件集构造序（E-0166 同形槽55 表）。
2. **case6/8/0xb 语义两处表述不一**：E-0120 摘要记「设备列表刷新族（偏好**读**）」，E-0121④
   记「写集含 0x1a/0x1c/0x1e」。本窗按「编辑只改控件缓存，OK 统一刷盘」承载——依据
   Cancel=重读存储放弃修改（E-0121④）这一语义约束；若编辑即落盘则 Cancel 不可恢复。
3. **滑条范围/步长未登记**：仅初值读数（0x1b=40/0x1d=100/5=30），不做钳制/量化，原样承载。
4. **case0x0e 三态**：`{9,10}` 两值来源（视频模式 id/色深派生，E-0120 case13 `FUN_6f298630`
   未逐句）——本窗以 `Pair(a,b)` 显式载荷承载，不推断派生式。
5. **重进读回的对接口径**：原版按需构造屏（构建尾装载初值，E-0289⑤），本窗装配为
   16 屏单趟构建 → 以「切入 screen 3 时重走初值装载」对接，登记为工程承载，不宣称等同原
   版构造时机。

## P2/P3 契约草案（本窗后续阶段填写实测行）

- SP/Campaign/CustomCampaign/Skirmish/LoadSaved/ViewReplay：case 表在 `glue/cases/*`；
  返回目标经 `DelayedWrite`/`direct_switch`；模式字段 `this+0x2c0`（E-0122⑤）。逐页矩阵
  分「构建 / 正常入口可达 / 操作可完成 / 返回可用」四列。
- Loading：`glue/loadingpump::LoadingScreenRt`（E-0270/E-0271）——队列推进（case0 pow2）、
  完成事件（case2）、失败返回（slot168==4 早退）。
- 弹窗：`glue/qrmodal`+`GlueMgr::show/close_war3_dialog`（E-0246②③）；BN 禁用门
  `E-0296`（`outA=0x13`）；LAN 成败 `E-0271`（`LanGate`）。

## 改动范围（本窗可写）

`crates/war3/src/glue/evtrt.rs`、`crates/war3/src/glue/evtrt/optsedit.rs`（新）、
`crates/war3/src/menuflow.rs`、`crates/war3/src/menuflow/{assemble,runtime,mouse}.rs`、
`crates/war3/tests/game_client_menu*.rs`、本档 + 交付记录。不动 `docs/EVIDENCE.md` 事实行。

## P1 实施结果（设置交互闭合）

代码面（全部消费 E-0289⑤/E-0120/E-0121④/E-0166，无新取证）：

| 面 | 落点 | 行为 |
|---|---|---|
| 控件编辑通道 | `glue/evtrt/optsedit.rs`（新，含单测 5）+ `EventRuntime::options_control_edit` | case↔偏好 id 对表（0x06→0x1a…0x0c→5；0x0e→{9,10} 对载荷）；复选归一二值；通道外 case/错形=拒绝 |
| 编辑副作用 | `dispatch_options` 0x06..0x0e 改 `apply_pref_only` | 控件态 + 运行期应用，**零注册表写/零落盘**（Cancel 可恢复前提） |
| 取消恢复 | `options_cancel` 条件重读后 `ok_values[id]=stored` | 控件态回存储值（E-0121④「条件重读」落点） |
| 重进读回 | `MenuRuntime::enter_options_controls` + `assemble::reapply_options_init` | 切入 screen 3 → `PREF-RELOADED`（后端全量重载）→ `OPTIONS-PREFS-REINIT`（重走 32 序+vt10c） |
| 隔离后端断言面 | `MenuRuntime::stored_int` | 绕缓存直读后端（键映射=保存侧 `static_entry` 同源） |

验收（实测）：

- 单测 `menuflow::tests::options_tab_switch_from_mouse_input`：真坐标点 Gameplay/Video/Sound
  → case 0/1/2 + `tab_seq.selected_tab`；tab 音效 `AUDIO_APPLY(0)` 在案。
- 单测 `options_edit_ok_persist_and_reenter_readback`：初值 0x1a=1/0x1b=40 → 编辑 0x1a=0、
  0x1b=55（`ControlEdited`+`PrefApplied`，**零 `PrefWritten`/零落盘**）→ OK → `PrefWritten`×写集
  → `stored_int(0x1a)=0`、`stored_int(0x1b)=55` → 回 MM → 重进 → 控件态=落盘值。
- 单测 `options_edit_cancel_discards_and_zero_store`：已落盘 0x1a=0 → 改 1 → Cancel →
  `RollbackRead{id:0x1a,stored:0,reapplied:true}` + 控件态回 0 + 落盘仍 0 + 尾段切回 MM。
- 单测 `options_edit_channel_rejects_out_of_domain`：MM 屏/OK case/错形载荷=拒收且零状态变更。
- 子进程 `game_client_menu_mouse::options_tab_ok_mouse_chain_persists_write_set`（`--prefs-store
  memory`）：真鼠标序 → `MOUSE-CLICK-FIRED screen=3 case=0x2 SoundButton` → `PREF-SAVED id=5/26/27/28/29/30
  store=memory` → `delayed-options-0x180` 回 MM，终态 `final-current=2`。
- 子进程 `options_cancel_mouse_chain_writes_nothing`：Cancel → 同目标切回且 **零 `PREF-SAVED`**。

## P2 实施结果（逐页导航 / 装载页）

**接线缺口与修复**：扩屏 5..15 的槽3 分发此前只落 `Recorded`（无路由副作用），
已按既有分工接入 `GlueMgr::route_case`（`evtrt::dispatch_case` 新臂，`ROUTE_SCREENS` 域），
并补 CustomCampaign Cancel 直切（`CUSTOM_CAMPAIGN_CANCEL_CASE`=`FUN_6f2e41c0(4)`）。

逐页验收矩阵（实测；✅=通过，⛔=证据未登记/依赖缺，行为如实不冒充）：

| 屏 | 构建 | 正常入口可达 | 操作可完成 | 返回可用 |
|---|---|---|---|---|
| 0 Title | ✅ | boot 直入 | ✅ Tab/Esc | ✅ →2 |
| 1 Loading | ✅ | ⛔ 装载请求方链未建模 | ✅ 泵三分支（队列/预算/完成） | ⛔ 同上 |
| 2 MainMenu | ✅ | Title case1 | ✅ 六钮（BN gate 禁用） | ✅ 退出链/进屏 |
| 3 Options | ✅ | MM case4 | ✅ tab/编辑/OK | ✅ Cancel→2 |
| 4 SinglePlayer | ✅ | MM case0 | ✅ 五模式钮 | ✅ Cancel→2 |
| 5 Skirmish | ✅ | SP case3（case0x1a 消费） | ✅ AdvOpt/MapInfo 命中；Play 装载体未开 | ⛔ Cancel 体 `FUN_6f2c8cd0`(249B) 目标未登记 |
| 6 CustomCampaign | ✅ | SP case4 | ✅ OK 列表装载登记 | ✅ Cancel→4（新接线） |
| 7 Campaign | ✅ | SP case0 | ✅ 难度/场景 case 登记 | ⛔ BackButton 体内 SetScreen 未登记 |
| 8 LMJoin | ✅ | ⛔ 依赖 LAN 会话事件族（P3 Pending） | 部分（按钮注册在案） | ⛔ 同左 |
| 9 LMCreate | ✅ | 由 8 → CreateButton（阻塞同 8） | ✅ Cancel→8 已接线 | ✅（若可达） |
| 10 LMLoad | ✅ | 阻塞同 8/9 | ✅ case1 延迟写 8 / case7 消费 | ✅（若可达） |
| 11 GameChatroom | ✅ | 阻塞同 8 | 部分（StartGame/Cancel 注册在案） | ⛔ |
| 12 ScoreScreen | ✅ | 对局退场链（P3） | ✅ 保存录像/OK 注册在案 | ⛔ |
| 13 ViewReplay | ✅ | SP case2 | ✅ OK 装载准备登记 | ✅ Cancel→4 |
| 14 LoadSaved | ✅ | SP case1 | ✅ OK 存档装载登记 | ✅ Cancel→4 |
| 15 BattleNetMain | ✅ | ⛔ BN 连接链（`SUSPEND|=1`+注册链形状级） | ⛔ | ⛔ |

单测：`page_matrix_mode_entries_reach_targets`（五模式各达目标屏）、
`page_matrix_returns_are_routed_or_registered`（三页直切 + SP Cancel + 两页未证目标如实停留）。

**装载页（`LoadingScreenRt`）**：接入 `MenuRuntime.loading`（切入 screen 1 懒建）+
`loading_enqueue`/`pump_loading_tick`/`loading_complete` 三入口，驱动既有
`pump_case0/1/2`；单测 `loading_screen_chain_queue_budget_completion` 覆盖队列 1→2→4、
预算等待、耗尽满标度+完成、`+0x168==4` 早退失败支、完成体直达单投。**阻塞**：
①装载请求方链（`FUN_6f2d8880` 9 参族/地图与存档装载）未建模 → 用户无已证路径走到装载屏；
②槽55 预算文本源（任务/地图名串）未接线，`budget` 以空集 basis=3.0 承载；
③`+0x1e4`/`+0x168`/`FUN_6f30e910()` 写方未证 → 显式输入。

## P3 实施结果（弹窗/禁用/退出/LAN）

- 弹窗模态：既有 `mouse_dialog_modal_blocks_and_rewalk` 通过（屏隐藏期鼠标零路由、键面仅
  ESC/回车回投，E-0246/E-0272）；本窗未改其面。
- BN 禁用：既有 `menu_bn_gate_disables_buttons` 通过（E-0296 `outA=0x13`）。
- 退出链：既有 `menu_exit_button_requests_exit` / `menu_exit_chain_via_keyboard_quits` 通过。
- LAN 两支（新测 `lan_button_failure_and_success_branches`）：失败=`DialogStackPushed`+
  `LanSessionGen{attached:false}`+`NetEventDelivered{screen:2,case:0x15,kind:5}`，停留 MM；
  成功（门显式 Attached）=挂接支、无失败投递、停留本屏。**未决**：逐网络消息→事件号映射
  =E-0271 未决①（P3 Pending）→ LAN 成功后的进屏链不在本窗。

## 原版资源来源与覆盖回归（新测 `tests/menu_resource_provenance.rs`）

走真安装语料基线链（`assemble_baseline`，覆盖键序断言 `{8,3,1,0}`）：

| 逻辑路径 | 胜出包 key | 字节 | sha256（实读） | 关键解析字段 |
|---|---|---|---|---|
| `UI\FrameDef\Glue\OptionsMenu.fdf` | 8 (War3Patch) | 27371 | `9fbd1b7013d0d33b22989cdf89034b7361bdae08dcffb584a062cefd9d27fe85` | 帧名 OptionsMenu/GameplayButton/VideoButton/SoundButton/OKButton/CancelButton |
| `UI\FrameDef\Glue\MainMenu.fdf` | 3 (War3xLocal) | 20075 | `aad3950a1e7195b5a8f94e010b7fe6f47aa896707bb55461002bd796c12b0f65` | MainMenuFrame/SinglePlayerButton/OptionsButton/WarCraftIIILogo |
| `UI\Glues\MainMenu\WarCraftIIILogo_exp\WarCraftIIILogo_exp.mdx` | 1 (War3x) | 1820 | `578245c64bc103b4fc2f9cf1b2ae6104935584a91a88d7f03874c63cf9537800` | geosets=1/verts=4/indices=6/sequences=4 |
| `Fonts\FRIZQT__.TTF` | 0 (war3.mpq) | 62316 | `8f798feb09a0e9dc97daf0a54b52a9a1a7b4cf7103fcb2aa1566ab36ac4dc41c` | magic=0x00010000（TrueType） |

转换规则记录：Logo 走 war3skins `MainMenuLogo_V1`→`.mdl` 路径改写 `.mdx`（E-0183/E-0233）；
FDF 胜出档为 War3Patch 覆盖版（E-0007 散档行 24700/20014 与胜出版 27371/20075 差异=正常
覆盖差异，故本测以胜出档实读为准并打印，不钉散档值）。

## 未决证据（本窗登记，需后续取证输入）

1. **Options 控件名→偏好 id 对表**：`fdf::slot55::BIND_TABLES` 12 屏不含 Options（E-0166）；
   E-0120 未决③ 设备枚举体未逐字段。所需输入=Options 三子页控件名/控件集构造序表。
   （本窗编辑输入面=通道事件 case+值，不做坐标命中映射。）
2. **case6/8/0xb 语义表述冲突**（E-0120「偏好读」vs E-0121④「写集」）：本窗按「编辑只改
   控件缓存、OK 统一刷盘」承载；反证需要 case 体逐句写侧目的地址。
3. **Campaign BackButton（case0）体内 SetScreen 目标**：`FUN_6f2ec5e0`/`FUN_6f2ebb80`
   （0x40c 分叉）未逐；所需输入=两体伪码或退场族调用点。
4. **Skirmish Cancel 体 `FUN_6f2c8cd0`（249B）语义未开**（E-0123 摘要仅大小注记）。
5. **SP 入场布防 0x1a 一次性**：先有键面/其它输入消费布防后，模式钮只写 `+0x2c0` 不切屏
   （`MODE-FIELD-WRITTEN` 停留）。E-0270 未决①「点击后是否重布防」正指此面；本窗不猜，
   如实停留。所需输入=case0x15/0x16 分发触发源或按钮侧布防证据。
6. **装载屏入口链与预算文本源**（见 P2 阻塞三项）。
7. **LAN 成功支后继消息族**（E-0271 未决①）。

## 验证结果

**开发期**：每次改动后对 `war3` crate 跑 `cargo check`（含 `--all-targets` 与
`--features render,fontraster,win32,harness`），逐段通过；新增 `optsedit`/`menuflow`/
`evtrt`/`screenmgr` 面与四支测试编译零错误，遗留 8 条 `war3` lib 既有 warning（`hover`/
`pressed` 未用参数、`entity_model_source` 的 `cap`、`motion_chain::live_entry_of`、
`unit_decay`/`production` 的常量命名 4 条），本窗未新增 warning 面。

**收尾 1：`./war3rs.ps1 test`**（PowerShell 工具执行，`CARGO_TARGET_DIR` 指本窗私有 target）

- 脚本走 `Start-Process -NoNewWindow` 直连控制台，故另以同一条 `cargo test --workspace`
  重定向落档统计（命令等价，退出码 0）：`target` 命中缓存后 2m46s。
- 套件数 276；`test result: ok` × 276，`FAILED` 0 次、`failures:` 段落 0 个。
- 用例合计：**2781 passed / 0 failed / 0 ignored**；其中 `war3` lib 单测 593 条
  （26.77s）全绿。
- 本窗四支新测在册并全绿：`menu_resource_provenance`（1）、`game_client_menu_mouse`
  （9，含两条件子进程测）、`preview_runtime_e0008_e0094`（7）、`menuflow`/`evtrt` 单测。
- 跳过项：无 `#[ignore]`；`tests/common` 未被引用处仅有 `dead_code` warning，不影响用例。

**收尾 2：`./war3rs.ps1 build`**

- `cargo build --workspace --release` 首跑 `Finished release profile [optimized +
  debuginfo] target(s) in 1m 46s`；复核跑 `in 0.52s`，`BUILD_EXIT=0`。
- 产物：`war3` lib（8 warnings，同开发期基线）+ `war3-recorder`；无 error。

**回归修复记录**（本窗内自产改动引起、已改回绿）：`evtrt::tests::options_device_family_pref_write`
（编辑不再落盘的新语义）、`evtrt::tests::extended_cases_note_carries_table_semantics`
（扩屏槽3 改判 `CaseRouted`）、`preview_runtime_e0008_e0094::preview_bnet_main_activation_routes_cases`
（同）——三处均为断言随生产面更新，非放宽。
