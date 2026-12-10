# MENU-TABNAV-W 任务记录（菜单线纯消费写码窗，2026-12-11，R179）

## 目标

MENU-FOCUS3-W（R178，b4a08b12）沿留明示下一刀消费：TabFocusNext/TabFocusPush
运行期 Tab 环导航落产品 Tab 臂（E-0325 增补八事实㉙ TabFocusNext 串通道
token 0x1d6／handler FUN_6f074130＝E-0069 #16；TabFocusPush def+0xb4→
FUN_6f0998e0 装键盘焦点上下文＝D1b/D2e/D4）＋TabFocusNext 帧名解析面（语料
机械对合；沿留3「def 域存储 disp 与运行期消费未展开」边界内按串语义＋移交
语义承载）。零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、
零视觉判读。

## 基准与号位

- War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`／
  Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
  certutil 实跑一致。
- 台账末节实读 R178（MENU-FOCUS3-W），本窗顺延认领 **R179**。
- 哨兵 `python -I scripts/window_stage.py sentinel --fix`＝clean。

## 证据 ID 与依赖（查库命中即引，零重复取证）

- E-0325 增补八事实㉙（TabFocus 四 token 真通道；D1b/D2e/D2f/D2g/D4；
  E1 语料普查 Next 145/25、Push 16/11、Current 0）＋沿留3（TabFocusNext
  名串 def 域存储 disp 与运行期消费未展开＝触发链边界）＋增补一
  （SLASHCHATBOX ChatEditBox＝TabFocusDefault; TabFocusNext "StartGameButton"
  语料行）；摘要 `evidence/summaries/e0325j-refocus-defocus-ev.txt`
  （105/105 PASS，18,490 B）。
- E-0069 事实③（带名属性注册全表；#16 行＝FRAME 0x1d6 TabFocusNext
  handler 0x6f074130，摘要 `evidence/summaries/e0069-named-attr-map.txt`）。
- E-0085 §五联表 0x6f074130 行（FrameStyle/CursorSprite/ToolTip/LayerStyle/
  TabFocusNext 五 token；STRSET 站族 0x6f075c80/0x6f075ea0/0x6f075ee0＋
  RD_STRING 0x6f07f9c0＝名串存储语义；摘要
  `evidence/summaries/e0085-value-semantics.txt`）。
- E-0061 键盘焦点全模型（FUN_6f09cca0 焦点移交＝旧 +0xb0 失焦／候选 +0xac
  试接／DAT_6fbb9d98 单焦点槽；FUN_6f09a670 TABFOCUSNODE 双索引插入；
  FUN_6f09c8c0 Tab 序号重排；FUN_6f0998e0 +0xb0|=0x10 装上下文闭环）。
- E-0083③（token-switch-set；TabFocus 族 token 派发 FUN_6f073ee0）。
- R177/R178 先例（域B bit7 普查／TabFocusDefault enter 链对合承载形；
  `menuflow/mouse/focus2_tests.rs`／`focus3_tests.rs`）。

## 对账结论

- 产品 Tab 臂现状＝`feed_face(KeyFace::Tab)`→`rt.tab_key`（glue/evtrt
  E-0094 win32 域转录：焦点门→修饰键路由→sibling_walk/list_focus_step→
  槽67 焦点传播，作用于 ScreenRuntime control_set 域）——对 menuflow 编辑
  框焦点面（`EditBoxState.focused`：屏 4 `NewProfileEditBox`／屏 8
  `PlayerNameEditBox`／屏 11 `ChatEditBox`）零联动＝Tab 不移编辑框焦点；
  FDF 域 TabFocusNext/Push 属性零解析零消费＝差距面。
- `window/pump/uidispatch.rs` `tab_focus_gate`＝E-0094 win32 分发器域焦点门
  trait 法（FUN_6f14b050 形），menuflow 不消费——R178 沿留所述「产品 Tab 臂
  uidispatch::tab_focus_gate 接线」按产品实际臂位＝`feed_face` Tab 分支落码
  （原版 Tab 键在 FDF 帧域的运行期触发链＝沿留3 未展开域，见下边界）。
- 语料机械解析（原始 FDF 文件解析＝证据源；仓内 `fdf::parse`，R178 先例）：
  menuflow 屏域 12 档 Next 合计 **50 对**／Push 合计 **5 处**（屏根）；E1
  全域对合算式 50+67(BN 族)+28(EscMenu 三件)=145 ✓、5+3+8=16 ✓。
  「编辑框出发」对恰 3：屏 4 `NewProfileEditBox→AddProfileButton`（十二帧环
  首边）／屏 8 `PlayerNameEditBox→LoadButton`／屏 11 `ChatEditBox→
  StartGameButton`；三行目标帧全为按钮。
- 环形状关键钉：屏 11 三帧环（ChatEditBox→StartGameButton→CancelButton→
  回环）；屏 4 十二帧环（…→CancelButton→ProfileButton→NewProfileEditBox
  回环）；屏 10/13/14/6 OK↔Cancel 互指；屏 2 五按钮链；屏 12 SaveReplay
  环段（SaveReplayCancelButton→SaveReplayFileEditBox 回环）。

## 证据契约（产品承载面）

- FDF 域 Tab 环臂＝**对合承载**（R178 TabFocusDefault enter 链同形）：Tab
  按下（无修饰键）→当前聚焦编辑框按 Next 声明移交＝旧焦点失焦（E-0061
  FUN_6f09cca0 旧 +0xb0 失焦面）；三行目标帧全为按钮＝产品无编辑框焦点态
  字段＝零新焦点写（R178 屏 9/10 一致承载先例）。移交后互斥门＝不再落
  E-0094 域步进（两域互斥＝工程接线声明）。
- 「按钮→编辑框」环回边（屏 11 CancelButton→ChatEditBox／屏 4
  ProfileButton→NewProfileEditBox／屏 12 SaveReplay 回环）出发帧＝按钮＝
  产品无按钮焦点面＝**不可承载域**（登记不造；编辑框未聚焦时 Tab 落既有
  rt.tab_key，编辑框焦点面零变化）。
- Shift 反向遍历＝FDF 域无在档证据＝**不造**（E-0102 口径；修饰键按下落
  E-0094 域既有转录面——该域 Shift=backward 有档）。
- TabFocusPush＝**声明面登记＋零行为**（运行期切换时序＝增补七沿留4/5 域
  沿留；`TAB_FOCUS_PUSH_HOSTS` 五行声明表＋测试钉消费）。
- **显式未决边界**：Tab 键在 FDF 帧域的运行期触发链（键→环遍历→串解析→
  FUN_6f09cca0）＝增补八沿留3 未展开域——产品按串语义（环数据源在档）＋
  移交语义（E-0061 在档）对合承载，触发点接线＝工程声明（R178 屏侧广播
  落点沿留注记同形）；TabFocusNext def 域存储 disp（STRSET 落点）未逐站钉
  ＝产品不逐 disp 钉（沿留3 原样移交取证窗）。

## 实现范围（文件域五件）

1. 新 `crates/war3/src/menuflow/tabnav.rs`（85 行 LF）：证据契约头四段式；
   `EDITBOX_TAB_NEXT` 三行表（语料机械解析钉值）＋`editbox_next_target`
   查表；`TAB_FOCUS_PUSH_HOSTS` 五行声明表（`allow(dead_code)`＝声明面
   登记常量有意保留，evtctx 先例）。
2. `crates/war3/src/menuflow.rs`：挂 `pub mod tabnav`。
3. `crates/war3/src/menuflow/runtime.rs`（CRLF 守恒）：新增
   `MenuRuntime::tab_handover_editbox`（屏 4/8/11 编辑框聚焦门＋表对合
   debug_assert 守门＋移交失焦＋TAB-NAV 诊断行）；`feed_face` KeyFace::Tab
   分支接线（无修饰键＋承接→不落 rt.tab_key；否则 E-0094 域既有面原样）。
4. `crates/war3/src/menuflow/mouse.rs`（CRLF 守恒）：挂
   `mod focus4_tests`。
5. 新 `crates/war3/src/menuflow/mouse/focus4_tests.rs`（menu_focus4_e0325
   面，768 行 LF）：T0–T8 九测。

零 render/、零 world_runtime/tick/ai、零 camstate/font/soundinfo、零
glue/（evtrt/dispatch 域零触碰）、零 evidence/ 证据档、零 dist/.local
出包面（探索探针 `.local/menu-tabnav-w/` 不入仓）、零 menu_resolution_*、
零两份 loadchain-accept 任务记录、零 menu-lobby-textx 任务记录（外部窗）；
他窗在途件（editbox.rs/ai 系/tick_exec 系/e0061/e0064/e0294/e0313q/e0323
系 job）零触碰零卷入。EVIDENCE.md/TRACKS.md/tr-glue.md 不在本窗文件域
（索引 token 与轨道行归收班窗，R168/R174/R178 先例）。

## 验证（定向；全量未跑〔多窗口令 2026-12-05〕）

- 新套件 `menuflow::mouse::focus4_tests`：默认档 **8/8**（t0–t6/t8；t7
  fontraster 门测）、fontraster 档 **9/9**（含 t7 屏 4 真测叠层命中前置）。
- 同域 lib `menuflow::`：默认档 **123/123**（R178 基数 115＋本窗 8 账合）、
  fontraster 档 **130/130**（121＋9 账合）。
- 外部十套件默认档 **79/79**（e0315 6／teamsetup 6／subscreen 19／
  lmcreate 6／chat_hist 12／lan 8／lan_ingame 5／input_scrollbar 4／
  scrollbar_e0325h 6／scrollbar_ev12 7）＋fontraster 档差值补跑 lmcreate
  **7/7**＋chat_hist **13/13**⇒十套件 fontraster 口径 **81/81**。
- `glue::textarea` **11/11**（屏 11 聊天域同域回归）。
- `cargo check -p war3 --features render,fontraster --lib --bin
  menu_preview` **EXIT=0**（27 告警＝R178 基线全 HEAD 既有；班中一次
  TAB_FOCUS_PUSH_HOSTS never-used 告警按声明面常量 `allow(dead_code)`
  收敛后回 27）。
- 触及五件 rustfmt --check 全绿（幂等）＋行尾守恒（runtime/mouse/menuflow
  三件纯 CRLF 守恒——rustfmt 重写翻 LF 已按 wstage-eol-guard 配方复原；
  tabnav/focus4_tests 两新件纯 LF）。

### 班中修正实录

- 首跑编译红：KeyFace/InputReadings 测试模导入缺（`use crate::glue::evtrt::KeyFace`
  ＋`use crate::menuflow::runtime::InputReadings` 补）；t0 三红＝锚串误抄
  （E-0069 详情档无 TabFocusNext 逐 token 行／无 0x6f074130——该行只在
  e0069 摘要表；按摘要字节改正＋详情档改钉 事实③ 族派发句）；t7 红＝屏 4
  编辑框初始焦点不在位（装配态 focused=false）→focus2_tests T3 同形前置
  （真测叠层 `editbox_rect_px_xy`＋点击命中获焦）＋fontraster cfg 门；
  fontraster 档编译红＝center helper 随重写丢失→局部补回；rustfmt 归一后
  三 CRLF 件翻 LF→按配方复原（mouse.rs 无格式 diff 未被重写＝行尾自守）。
  修正后全绿如上。

## 沿留移交

- Tab 键 FDF 帧域运行期触发链（沿留3 原样）与 TabFocusNext def 域存储
  disp（STRSET 落点）＝归取证窗。
- 「按钮→编辑框」环回边与环上按钮态步进＝产品按钮焦点面建模（按钮焦点态
  视觉/激活面无在档取证＝登记不造；后续取证窗若立按钮焦点面契约再消费）。
- Shift 反向遍历（FDF 域）＝无在档证据，沿留不造；E-0094 域 Shift=backward
  转录面原样（两域不混用）。
- TabFocusPush 运行期切换时序（装上下文/拆除恢复）＝增补七沿留4/5 域沿留
  原样（声明面已登记）。
- ui_dispatch（win32 域）Tab 修饰键路由与 menuflow FDF 环臂两域互斥门＝
  工程接线声明（原版两域关系未取证——若后续证据立跨域链再收）。
- 屏 12 SaveReplay 环段/屏 2 五链/屏 3 弹窗 ConfirmOK↔ConfirmCancel 环＝
  产品对应屏无编辑框焦点面在环＝零承载域（语料事实已钉，行为零改动）。
