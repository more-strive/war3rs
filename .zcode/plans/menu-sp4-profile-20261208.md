# SP4-PROFILE-W 屏 4 单人菜单档案板交互消费写码窗（2026-12-08，菜单台账 R128）

## 目标

派工令：「在 D:\code\GameCode\war3rs 开发屏 4 SinglePlayerMenu 的档案板交互。参考基点为本地 main
bd8ce1ab。R124 已把三枚按钮石台和编辑框背板接上，档案板交互仍待消费。本窗优先打通
NewProfileEditBox 到 AddProfile、DeleteProfile 的已证实分支。」

即：把 `NewProfileEditBox`（`CEditBox`）的输入面与槽 55 已注册的 `AddProfileButton`（case 7）／
`DeleteProfileButton`（case 8）接到屏 4 的正常点击与事件分派路径上，只落**已证实分支**；
档案存储、确认后实际删除、档案行生成与 Select case 9/0x0d 按各自契约判定，缺证处留接口与未决。

## 开工核（身份与基点）

- 开工 HEAD `bd8ce1ab`（`git rev-parse --short HEAD`），工作树除他窗在途件（`render/*`、`lan.rs`、
  `window.rs` 等）外无本窗改动。
- `testdata/WarcraftIIIFrozenThrone/War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、
  `Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`——与
  `docs/EVIDENCE.md` 记载一致（本地复算核符）。
- 本窗纯消费：**零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉模型/OCR/截图推断**。

## 证据 ID 与查库命中（先查库后消费，命中即引）

| E-ID | 消费面 |
|---|---|
| E-0122 事实④ | 档案族：Add＝`FUN_6f2c7060`、Delete＝`FUN_6f2cdf80`（体级伪码在档；旧摘要「POPUP 0x200」措辞已按体级勘正为按名取串原语 `FUN_6f090b00(0x200)`，E-0246① 定谳） |
| E-0273 事实⑤ | 两体逐支：Add 空名支 `FUN_6f090b00(0x200)`＋`FUN_6f29e8f0(0x1c,this,0,4,1)`；已存在支全落空；建档支档案链＋`(+0x10c)(0)`＋`FUN_6f2ec6b0(1,1)`。Delete 取选中档→`Ordinal_578(buf,0x200,fmt,name@row+8)`→`FUN_6f29e8f0(0xe,this,2,4,1)`；空选中全落空 |
| E-0166 事实② | 槽 55 屏 4 三元组（Add=7/`+0x284`、Delete=8/`+0x288`、Select=9/`+0x28c`）＋编辑框初始化门内块（三事件注册站＋`FUN_6f0b05f0(0xf)`＋`FUN_6f0b0450(&DAT_6f950d90,1)`＋`[+0x204]=0`） |
| E-0315 事实⑤ Q5 | 通用 `CEditBox` 面：`SetMaxChars` 写 `+0x1f0`；槽 20 `FUN_6f0af3b0`→`FUN_6f0b0060` 字节门；槽 21 `FUN_6f0af7b0` 键表（0x200/0x201/0x202/0x209/0x204/0x206/0x20a/0x20b）；槽 11 光标 0.5s 闪烁；`UpdateTextInset` 容器内缩 |
| E-0334 事实②③ | `EditTextFrame` 通道把 TEXT 定义 `FontHeight 0.015` 写进 `+0x254`；`SinglePlayerMenu.fdf NewProfileEditBox`→`NewProfileEditBoxText` INHERITS `StandardEditBoxTextTemplate`（仅 INHERITS、无本地覆盖） |
| E-0246 事实①② | `FUN_6f29e8f0` 实参语义（p1 回投令牌／p2 回投屏／p3＝`FUN_6f29c500` 模板 {0,1,2,3}，2＝question／p4／p5≠0→`FUN_6f30ecd0`）；`FUN_6f090b00`＝按名取串原语（参数＝缓冲容量） |
| E-0008⑥ | `DAT_6f950d90`＝空串常量（`SetText` 实参源） |

原始输入（在库 raw，随查随读，无新 job）：

- `evidence/raw/out-20261112014252-e166a-bind55-fields-253c.json`（`content[].text` 内
  `normalized_result`）＝槽 55 屏 4 汇编：`0x6f2bfb54 MOV ECX,[EBX]`／`PUSH 1`／`PUSH EDI`／
  `PUSH 0xa`／`CALL 0x6f0b0130`；`PUSH 6`→`CALL 0x6f0b0170`；`PUSH 0xb`→`CALL 0x6f0b01b0`；
  `PUSH 0xf`→`CALL 0x6f0b05f0`；`PUSH 1`／`PUSH 0x6f950d90`→`CALL 0x6f0b0450`；
  `0x6f2bfb91 MOV dword ptr [EAX+0x204],0x0`。
- `evidence/raw/out-20261111084415-e121a-spcases-376d.json`＝`FUN_6f2c7060`／`FUN_6f2cdf80` 全文伪码。

资源面（生效档＝War3xLocal.mpq 覆盖序 8>3>1>0，E-0130）：

- `UI\FrameDef\Glue\SinglePlayerMenu.fdf` 10,184 B sha256 `d8bb12302f980782034c39416c06b262c64fa304e9282ff13b5b30337cf4480d`；
- `UI\FrameDef\Glue\StandardTemplates.fdf` 42,243 B sha256 `5abcba7ab502e5bb5f703eb6e6428aa557f675a4e626049b56fbf256c0c3d73a`；
- 本窗复核（`.local/sp-leftpanel-20261208/` 已解出件，哈希与 E-0166/E-0334 记载一致）：
  `NewProfileEditBox`＝`Height 0.04`／`Width 0.18`／`SetPoint TOPLEFT ProfileAddText BOTTOMLEFT 0 -0.001`／
  `TabFocusNext "AddProfileButton"`／`EditTextFrame "NewProfileEditBoxText"`，
  **无 `EditMaxChars`／`EditText`／`FontJustification*` 覆盖** ⇒ 15 字上限与空串初值来自槽 55 载体调用，
  字号 0.015 来自 `StandardEditBoxTextTemplate` 的 `FrameFont "MasterFont", 0.015`。

## 证据契约与验收预期（先写后落码）

- C1 编辑框态＝槽 55 两站实参：`max_chars=0xf`、`text=""`、`cursor=0`、未聚焦、`[+0x204]=0`；
  `border_size=0.009`（`EditBorderSize`）、`text_height=0.015`（`EditTextFrame` 通道）。
- C2 字符输入＝槽 20 字节门（`len+utf8 <= max_chars`）；未聚焦零消费。
- C3 编辑键＝槽 21 键表七键；ESC `0x200`＝失焦；回车 `0x201` **只登记读数不派发**（其登记事件
  0xa/0x6/0xb 语义未取证）。
- C4 Add（case 7）：空名→`AddNameEmpty{popup 0x1c/0/4/1, buf 0x200}`；已存在→`AddNameExists`（全落空）；
  新名→`AddAccepted{链, (+0x10c)(0) 实参, (1,1)}`。
- C5 Delete（case 8）：无选中→`DeleteNoSelection`（全落空）；有选中→`DeleteConfirm{name@row+8,
  popup 0xe/2/4/1, buf 0x200, text=None}`。
- C6 驱动＝真实点击（`mouse::feed_button` 按下→抬起）→槽 55 事件号→`dispatch_case`→`ActionEvent::Dispatched`
  →`pump_batch` 边沿→两体；**不得直调体函数**。
- C7 屏号守卫：`current != Some(4)` 或弹窗可见时字符/编辑键零消费、不落档。

## 落码

| 文件 | 内容 |
|---|---|
| `crates/war3/src/menuflow/sp_profile.rs`（新，518 行） | 屏 4 档案板运行态实体：`ProfileBoardState{edit: EditBoxState, field_204, directory, selected, add_button_enable_write, last_outcome, last_mode_notify, last_enter_engine_key}`；`new_name`／`handle_press_at`／`handle_char`／`handle_edit_key`／`add_from_edit`／`delete_from_selection`／`text_overlay`／`caret_overlay`；`ProfileBoardOutcome` 五支枚举；`editbox_rect_px`（自适应叠层布局取矩形）；档头四段（证据锚／机械-语义转录说明／八条未决）；内测 9 枚 |
| `crates/war3/src/menuflow/runtime.rs` | 新字段 `sp_profile: Option<...>`；`feed_profile_char`／`feed_profile_key`（屏 4＋弹窗门，含窗口层接线要求注记）；`pump_sp_profile(since)`（筛 `Dispatched{screen:4,case:0x07|0x08}` 逐 case 调两体，结构化审计行）；`pump_batch` 钩子；`pump_editbox_caret` 屏 4 臂；`caret_visible_now` 屏 4 臂；`refresh` 屏 4 叠层臂填 `editbox_text`／`editbox_caret`；crate 内测试模块新增 1 测＋6 个辅助件 |
| `crates/war3/src/menuflow/mouse.rs` | 屏 4 编辑框获焦臂（`handle_press_at`：框内获焦＋光标置尾并吃下按下；框外先失焦再落回常规按钮链）；`consume_click` 屏 4 改走自适应叠层布局（见下「关键机制发现」） |
| `crates/war3/src/menuflow/assemble.rs`／`menuflow.rs` | 装配 `sp_profile: Some(ProfileBoardState::default())`；`pub mod sp_profile;` |
| `crates/war3/src/glue/cases/single_player.rs` | 档案族证据常量段（`PopupArgs`／`PROFILE_ADD_POPUP{0x1c,0,4,1}`／`PROFILE_DELETE_POPUP{0xe,2,4,1}`／`PROFILE_STRING_BUFFER_SIZE=0x200`／两体 VA／`FN_PROFILE_*`／`PROFILE_ROW_NAME_OFFSET=8`／`PROFILE_ADD_CHAIN[5]`／`PROFILE_ADD_MODE_NOTIFY=(1,1)`／`PROFILE_ADD_BUTTON_ENABLE_WRITE=0`／`PROFILE_ADD_BUTTON_FIELD=0x284`／`PROFILE_EDIT_EVENT_BINDS[(0x6f0b0130,0xa),(0x6f0b0170,0x6),(0x6f0b01b0,0xb)]`／`PROFILE_EDIT_MAX_CHARS=0xf`／`PROFILE_EDIT_INITIAL_TEXT=""`／`PROFILE_EDIT_FIELD_204_VALUE=0`／两 Setter VA）；case 0x07/0x08 两行 summary 按体级反编译精化（去掉旧摘要误标的「POPUP 0x200」措辞） |

### 关键机制发现（本窗必须解决的前置阻塞）

1. **屏 4 不在 `route_case` 域**：`SUPPORTED_SCREENS` 含 4，但 `case_for_screen`/`route_case` 无屏 4 臂
   （`DISPATCH_SINGLE_PLAYER` 无 setscreen CALLERS 行）——屏 4 实际走 `glue/evtrt/dispatch.rs`
   `dispatch_single_player`，且 `dispatch()` 先 push `ActionEvent::Dispatched{screen,case}` 再进体，
   case 7/8 落 `other =>` 的 `Recorded` 臂。故消费面以 `Dispatched{screen:4,case:7|8}` 边沿驱动
   `pump_sp_profile`，**不改分派表**（分派语义未证处不造体）。
2. **点击候选域的求解面必须与 `refresh()` 同一源**（R124 推论）：`consume_click` 原用
   `layout_px_rects`（无自适应叠层），而屏 4 `ProfilePanel` 的 `StandardTitleTextTemplate` 族无显式宽高
   ⇒ 三枚按钮帧 RECT 缺表 ⇒ 首跑实测 `MOUSE-HIT-MISS screen=4 reason=no-registered-control-at-point`
   （Add 钮永远打不中）。落码＝`consume_click` 屏 4 臂改用 `layout_px_rects_with_widgets`＋真测叠层
   （与 `refresh` 的 `cur == 4` 臂同源）；他屏走原 `else` 分支零变化。
3. **编辑框出字走控件叠层同承载**：屏 4 叠层在 `refresh` 的 `cur == 4` 臂填充 `editbox_text`
   （`text_overlay`：字号 0.015、容器＝`UpdateTextInset` 内缩、旗标 0x3008/JustH Left/ctor 白、滚动承载=槽 66
   缺省种子）与 `editbox_caret`（`caret_overlay`：`'|'` 前缀＝`text[..cursor]`、`EditCursorColor`），
   由 `walk_and_load_with_widgets` 现有「光标站→主文字站」序发射——不另开直发站，避免双发。

### 落码期自纠三处

- **使能写语义不越证**：初版把 `(**[this+0x284]+0x10c)(0)` 派生为 `add_button_enabled=false`「禁用添加钮」。
  证据只给实参 `0`，`0` 的含义（禁用/使能）未取证（同族 `FUN_6f2dd2c0` 的「存在→0／不存在→1」只是类比）⇒
  改为 `add_button_enable_write: Option<u32>` **原样承载实参**，测试只断言「写入了 0」。
- **`delete()` 返回语义**：槽 21 `0x209` 在游标居尾时无改动 ⇒ 承载返 `false`（与屏 8
  `LanJoinState::handle_edit_key` 同形），初版测试误按 `true` 断言，改为 `false` 并在测试内注记依据。
- **`sp_profile` 字段文档粘连**：早前一次编辑把字段行与下方屏 9 字段的 `///` 注释放到同一行（编译不报，
  rustfmt --check 抓到）；已拆回并跑 rustfmt 复核。

## 验证结果（定向口径；全量未跑〔多窗口令 2026-12-05〕）

- `cargo check -p war3 --lib`：**EXIT=0**，22 warning（全为他窗在途件既有面；本窗 `feed_profile_char`/
  `feed_profile_key` 在窗口层接线前无调用方，按 `mouse.rs` 同形先例挂
  `#[cfg_attr(not(test), allow(dead_code))]`，不新增告警）。
- lib 单测 `menuflow::sp_profile`：**9/9**（槽 55 初始化钉值／字节门／槽 21 键表／Add 三支／Delete 两支／
  框内获焦与框外失焦）。
- lib 单测 `menuflow::runtime::tests`：**5/5**（含新测 `sp4_profile_board_editbox_add_delete_and_screen_guard`
  与 R124 的 `sp4_profile_panel_backdrops_walk_with_adaptive_overlay`）。
- 新测实跑审计链（`--nocapture` 实录）：屏 2 点 `SinglePlayerButton`→`SCREEN-SWITCHED from=2 to=4`→
  点编辑框获焦→喂 15 字节后第 16 字节拒→点 `AddProfileButton`→
  `MOUSE-CLICK-FIRED screen=4 case=0x7 name=AddProfileButton`／`CASE-DISPATCHED screen=4 case=0x7`／
  `PROFILE-ADD-ACCEPTED name="Hero" chain=[6f214220,6f209e60,6f229930,6f2de470,6f2f0f60]
  button_enable=0 mode_notify=(1, 1)`；后续 Delete 空选中/有选中、Add 已存在/空名四支按契约断言。
- 集成套件（本窗点名面）：`menu_sp_pages_e0320` **4/4**、`menu_editbox_caret_e0315` **8/8**。
- `--features fontraster` 档（本窗触及编辑框字体/光标承载）：定向 `sp4_profile_board` **1/1**。
- `rustfmt --edition 2021 --check`：`sp_profile.rs` 与 `runtime.rs` **零 diff**；`mouse.rs` 仅余三处他窗/既有
  缩进偏差（屏 8/9/11 臂，未触碰）。
- 证据索引格式锁（本窗对 `docs/EVIDENCE.md` 五行增补 token）：`evidence_index_format` **5/5**
  （`行序_id升序且唯一`／`列内容_开发增补单段上限`／`列内容_标题56状态枚举日期规范`／
  `表结构_连续无空行且行数与索引头计数一致`／`链接_格式与详情档在档`），提交后复跑确认五行 token
  未破字数与结构约束。
- 构建隔离：主目录 `target/` 被两笔他窗 `cargo test` 长任务持锁（`os error 5` 共享冲突），按 R124/R125
  先例本窗改用 `CARGO_TARGET_DIR=target/r127` 独立目录，只跑本窗定向目标，不上整树。

## 未决（显式保留，不造替身）

1. 编辑框三事件注册站（`0xa`/`0x6`/`0xb`）语义未取证 ⇒ 回车只登记读数不派发；
2. `[editbox+0x204]=0` 字段语义未取证 ⇒ 按实参原样承载（`field_204`）；
3. `FUN_6f0aedf0`（「新名域」）体未取证 ⇒ `new_name()` 取本屏编辑框正文为端口；
4. 两处取串（`FUN_6f090b00(0x200)`＋`Ordinal_578`）的本地化键未取证 ⇒ 显示文案 Pending
   （另：`popupface::outcome_at` **无屏 4 站点**，`request_popup(4, ..)` 现返 `None`＝请求不下发，如实留白）；
5. 档案行生成与选中档端口实装（`ProfileListContainer` ListBox 行、`FUN_6f291d50` 真身）⇒ 产品 `selected`
   恒 `None`＝Delete 走空选中支；
6. 确认后实际删除与落盘（E-0026 `ProfileInternal`）未接；
7. 屏 4 编辑框初始焦点（FDF 无 `TabFocus` 起始声明，运行期设焦站未取证）；
8. `(**[+0x284]+0x10c)(0)` 的 `0` 语义与屏 4 命中候选使能落面。

## 沿留（交后续窗）

- `menuflow/window.rs` 键入接线（归粒子偏好窗）：`KeyboardInput` 的 `matches!(current, Some(8|11))` 邻域扩
  `Some(4)`——先 `edit_engine_key_of(code)` 喂 `feed_profile_key`，再 `event.text` 逐字符喂 `feed_profile_char`；
  `Ime(Commit)` 分支同步扩。接口已按屏 8/11 孪生形状备好，本窗未触碰该文件。
- 屏 4 按钮 hover/pressed 高亮仍走 `update_pressed` 的无叠层矩形（装饰面；候选域已按叠层修正）。
- Select case 9／0x0d、Add 弹窗确认后的建档链（`FUN_6f214220` 族）与档案行渲染另窗。
