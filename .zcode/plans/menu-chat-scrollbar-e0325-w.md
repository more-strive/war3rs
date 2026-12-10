# MENU-CHAT-SCROLLBAR-W：屏 11 `ChatScrollBar` 子件与滑块锚消费窗（2026-12-10）

## 目标

消费 E-0325 增补五事实⑬（洞③⑤闭合），实现屏 11 `GameChatroom` `ChatTextArea` 的
`ChatScrollBar` 子件绑定（继承 `StandardScrollBarTemplate` 的背景/增钮/减钮/滑块四件）、
滑块垂直 BOTTOM 锚重排与 SetPosition 通知到 `+0x220` 重填行的绘制面，把已证子件接入
屏 11 现有绘制列表。聊天断行与续行组串（消费注记五）已落码，本刀用现有聊天追加入口
造足行数，独立验收。菜单台账 R165。

## 证据 ID 与依赖（纯消费，零新 REA job、零 War3.exe、零 attach）

- E-0325 增补五事实⑬（`docs/evidence/e0325.md`；摘要
  `evidence/summaries/e0325g-chatwrap-ev.txt` 97/97 PASS、sha256 `bd94f5b6…0d783`；
  探针 `evidence/parsers/probe_e0325g_chatwrap_ev.py`）。
- 真档语料：`UI\FrameDef\Glue\GameChatroom.fdf`（War3xLocal，sha256 `7e804da8…a3fd`）
  `TextAreaScrollBar "ChatScrollBar"`＋空体 `Frame "SCROLLBAR" "ChatScrollBar" INHERITS
  WITHCHILDREN "StandardScrollBarTemplate"`；`UI\FrameDef\Glue\StandardTemplates.fdf`
  （sha256 `5abcba7a…d73a`）`StandardScrollBarTemplate`＝`Width 0.0165`＋
  `SliderLayoutVertical`＋`ControlBackdrop "StandardScrollBarBackdrop"`＋
  `ScrollBarIncButtonFrame "StandardScrollBarIncButton"`（0.015×0.015，UpArrow）＋
  `ScrollBarDecButtonFrame "StandardScrollBarDecButton"`（0.015×0.015，DownArrow）＋
  `SliderThumbButtonFrame "StandardThumbButton"`（0.01×0.01，ScrollBarKnob）。
- 查库交叉命中（引用不重证）：E-0315③（CSlider Thumb 公式 `vt[69] 0x6f0ab140`／
  `slot66 0x6f0ab550`／`FUN_6f0ab060` 0x40100064）；E-0325 增补三事实③（内嵌
  `CScrollFrame +0x20c` ctor 终态）、增补四事实①⑤⑥（`scroll_rect` 施锚/滚到底填行/
  绑定趟）；E-0223（背板九宫与 `ControlBackdrop` 绑定面几何、CButtonFrame 背板绘制）；
  E-0053 事实⑥（WITHCHILDREN 克隆）；E-0333（vt+0x108 槽表）；E-0169（CScrollBar
  ctor 类身份）。

## 证据契约（C-SB-1..5）

- C-SB-1 四件绑定：屏 11 生效 FDF 树 `ChatScrollBar` 节点→`ControlBackdrop`
  /`ScrollBarIncButtonFrame`/`ScrollBarDecButtonFrame`/`SliderThumbButtonFrame` 四属性
  指向同名子定义（`StandardScrollBarBackdrop` / `StandardScrollBarIncButton` /
  `StandardScrollBarDecButton` / `StandardThumbButton`）；按钮/背景纹理经其
  `ControlBackdrop` 背板子帧 `BackdropBackground` 解析（UpArrow/DownArrow/ScrollBarKnob/
  Scrollbar-BackdropBackground+BackdropBorder）。
- C-SB-2 滚动条矩形：`scroll_rect`（增补四事实①）：`SetHeight(内高)`＋
  `TOPRIGHT←文本区 TOPRIGHT(−Inset,−Inset)`、宽＝绑定子帧施加宽（屏 11 0.0165）——
  背景帧几何取宿主滚动条矩形（E-0223④⑥）。
- C-SB-3 滑块锚：`vt[69]` `t=(pos−lower)/(upper−lower)`、
  `pos=(滚动条高−滑块高)×t`；`slot66` 垂直 `SetPoint(BOTTOM=7←slider BOTTOM, 0, pos)`
  （`+0x1e4` 轴门＝`SliderLayoutVertical`）——滑块 0.01×0.01、底边中点对齐。
- C-SB-4 通知：`set_scroll_position` 钳 `[lower,upper]` 写位→`vt+0x108` 重排→通知非零
  经 `FUN_6f0ab060` 发 `0x40100064`→`FUN_6f0b6000` `[+0x220]=1`（重填行标，一次）；
  无通知路径不置 `+0x220`。ctor 双注册两事件：`FUN_6f0ab340(0x40100064,this,1)`＋
  `FUN_6f0bf290(0,this,1)`（后者绑 `0x4009006b` GameListDelete，非滚动通知）。
- C-SB-5 显隐与层序：`+0x20c` 子帧显示/隐藏随滚到底/填行（短历史隐藏、溢出显示）；
  子件接入屏 11 绘制列表位置＝文本行之前（`ChatTextArea` 子链头插序＝后建滚动条先画），
  每子件每次发射至多一次（不重复）。

## 实现范围

- `crates/war3/src/glue/textarea/scrollbar.rs`（新）：四件绑定（`ScrollBarParts::bind`）、
  `ScrollBarPart`、`thumb_offset_ui`（委托 `glue::widgets::SliderState::thumb_offset` 单源）、
  `thumb_anchor_rect_ui`（垂直 BOTTOM 锚）。
- `crates/war3/src/glue/textarea.rs`：模块挂接；`ScrollBarState::thumb_offset`；
  `set_scroll_position` 通知真语义＋`on_global_event`（0x40100064 → `+0x220=1`）。
- `crates/war3/src/glue/textarea/anchors.rs`：增补五事实⑬锚（事件/槽/子件属性名）。
- `crates/war3/src/menuflow/lan/chat_area.rs`：`emit_chat_scrollbar_parts`（背景九宫＋
  滑块；显隐门；未定位按钮显式返回）。
- `crates/war3/src/menuflow/runtime.rs`：屏 11 聊天区域绘制小段接线（纹理入表＋补缺＋
  层序）。
- `crates/war3/tests/menu_chat_scrollbar_e0325h.rs`（新）：真档继承四件、短历史隐藏/
  溢出显示、上中下锚、通知/无通知、最终列表无重复子件。

## 未决（登记移交，不写猜测）

1. **增/减钮运行期定位站未取证**：FDF 模板 `StandardScrollBarIncButton`/
   `StandardScrollBarDecButton` 只有 0.015×0.015 尺寸、无 SetPoint；`CScrollBar`
   ctor `FUN_6f0ab630` 与 `slot66` 对两钮的 SetPoint 布点站未在库 → 本刀绑定其名字/
   尺寸/纹理源但不发射 quad（不猜位置）。缺口具体站＝`FUN_6f0ab630` 体内（内嵌
   `+0x1e4/+0x1ec/+0x1f0/+0x1f8` 初值五站）与 `FUN_6f0ab550`（只处理拇指）。
2. **按钮点击/滚轮/自动重复**：`IncButton` 0x40090067/0x40090064 点击链、滚轮与
   按住自动重复站未取证 → 零实现，登记事件站（`FUN_6f0ab630` 挂接
   `0x40090067` 拖拽跟踪回 this；CTextArea 侧 `0x40100064` 已接）。
3. `FUN_6f0b6430` 次级臂（事件 `+0x2c<0`）体未转录 → `on_global_event` 只处理
   `0x40100064`，其余返回 false。
4. 滚动条帧 `+0x1f8`（E-0315③ aspect）与 `FUN_6f0b64d0` 等既有沿留维持。

## 验证计划（定向；全量未跑〔多窗口令 2026-12-05〕）

- `menu_chat_scrollbar_e0325h`（新，语料缺→skip-with-reason）。
- `menu_chat_hist_e0325`、`menu_lan_e0325`、`menu_lan_subscreen_e0331`。
- `cargo check -p war3 --features render,fontraster --lib --bin menu_preview`。
- `evidence_index_format`（动索引后）。

## 实跑结果（2026-12-10）

- **新套件 `menu_chat_scrollbar_e0325h` 6/6**：
  - T0 摘要身份钉 20,345 B／LF 归一 sha256 `bd94f5b6…0d783`／`[PASS]` 97／C 节与 G 节标题在档；
  - T1 真档继承四件：`GameChatroom` 树 `ChatScrollBar` 空体只承模板 `Width 0.0165`、
    无 Height/SetPoint；四件名/尺寸/纹理源逐项（背板 0.008 角＋0.004 内缩＋EdgeFile、
    增/减钮 0.015×0.015 Up/DownArrow、滑块 0.01×0.01 ScrollBarKnob）、四节点互异、
    `unplaced_buttons()`＝Inc/Dec；`StandardTemplates.fdf` 42,243 B／sha256 `5abcba7a…d73a`；
  - T2 短历史（`visible=false`）零发射但绑定与矩形可读；溢出（12 行→upper 4）10 quad＝
    背景 9（1 背景片＋8 九宫）＋滑块 1；`scroll_rect` 与单源复算同值；背景片内缩 4 px、
    平铺 uv>1；滑块 dst `[463, 537.5, 473, 547.5]`；
  - T3 pos 0/中/上限锚：偏移 0／0.0421875／0.084375，端点贴边、水平居中 ±0.005、
    px 面顶档 y `[453.125, 463.125]`；`set_scroll_position` 钳制后不变式维持；
  - T4 锚 12 件（ctor 0x6f0b56e0／scrollbar ctor 0x6f0ab630／SetPosition 0x6f0ab3b0／
    双注册 0x6f0ab340＋0x6f0bf290／发射 0x6f0ab060／全局事件槽 0x6f0b6000／slot66
    0x6f0ab550／vt69 0x6f0ab140／两事件／两锚）；`0x40100064` 一次重填、帧更新消费、
    再通知再置一次；`notify=false` 不置标零审计；`0x4009006b` 判假不进本槽；
  - T5 四件（含滚动条自身）布局矩形全部不可解＝通用走查不发射（重复子件结构性排除）；
    发射面纹理表去重、下标全有效、滑块 quad 唯一、背景片唯一。
- **同域定向**：`menu_chat_hist_e0325` 13/13（含 fontraster 门 T8）、`menu_lan_e0325` 8/8、
  `menu_lan_subscreen_e0331` 19/19、`evidence_index_format` 6/6。
- **编译**：`cargo check -p war3 --features render,fontraster --lib --bin menu_preview`
  EXIT=0；本刀文件零新增告警（`scrollbar.rs` 一处 `unused_mut` 自查修正；残余告警全落
  他窗在途/既有文件，含他窗 `lan.rs` 的 `layout_px_rects_with_widgets` 未用导入）。
- **机械注记（本机执行环境，非本刀代码差异）**：本机 `target/` 下测试二进制
  CreateProcess 返回 5（拒绝访问），既有已绿套件（`menu_chat_hist_e0325`、
  `evidence_index_format`）复跑同现 ⇒ 定向跑改走 `cargo test --no-run` 取 exe →
  复制 `%TEMP%` 执行（cwd 保持项目根；`CARGO_MANIFEST_DIR` 编译期已钉），
  工具落 `.local/run_test_temp.sh`。
- **全量未跑（多窗口令 2026-12-05）**。
- **交付**：生产绘制入口＝`crates/war3/src/menuflow/lan/chat_area.rs::emit_chat_scrollbar_parts`
  （屏 11 接线在 `crates/war3/src/menuflow/runtime.rs` 屏 11 段 `deferred_scrollbar`）；
  子件模型＝`crates/war3/src/glue/textarea/scrollbar.rs`。

