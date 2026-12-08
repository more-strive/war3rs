# SP4-LEFTPANEL-W 屏 4 单人战役左面板背景框消费写码窗（2026-12-08，菜单台账 R124）

## 目标

用户回执（2026-12-08，附截图）：「单人模式左侧还是没有背景框啊」——屏 4（SinglePlayerMenu）
左侧 ProfilePanel 文字全部悬空，右侧按钮面板正常。诊断定谳＋落码修复＋产物级读数复核。

## 证据 ID 与查库命中（零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）

- **E-0315 C1**（WidgetRenderOverlay/自适应求解器契约，`crates/war3/src/render/frameui/widgets.rs`
  档头与 `adaptive()` 构造体）——消费核心：CTextFrame 自适应宽高求解须 solver 带
  `enable_adaptive_text` 叠层；测量回调缺席＝内置确定性估测回退。
- **资源解析（本窗抽件，非新证）**：`War3xLocal.mpq` `UI\FrameDef\Glue\SinglePlayerMenu.fdf`
  （10,184 B；读法=共享桥 `probe_e0166_bind55.read_effective`，EFF_CHAIN 8>3>1>0）——
  `ProfilePanel` 子树：`SinglePlayerProfileText`（StandardTitleTextTemplate）/`ProfileMessage`
  （StandardSmallTextTemplate）/`ProfileAddText`（StandardInfoTextTemplate）/
  `NewProfileEditBox`（StandardEditBoxTemplate）/三枚 `StandardMenuSmallButtonBaseBackdrop`
  石台（`AddProfileBackdrop`/`DeleteProfileBackdrop`/`SelectProfileBackdrop`，均
  `BackdropMirrored`，模板 `BackdropBlendAll`＋`BackdropBackground=
  UI\Widgets\Glues\GlueScreen-Button1-SmallBorder.blp`，StandardTemplates.fdf 42,243 B 在档）＋
  `StandardEditBoxBackdrop`（bnet-inputbox-back/border）。三枚石台中仅 `SelectProfileBackdrop`
  锚在根帧（`SetPoint TOPLEFT,"SinglePlayerMenu",TOPLEFT,0.207,-0.370`），其余全挂在
  自适应文字帧锚链上。
- 查库命中即引：E-0315 C1–C5、E-0334（文字面）、E-0317 C2/C4、E-0166（bind55 读法）；
  零重复取证。

## 根因定谳（探针两路对照，隔离树 HEAD=cd425e6c）

- `MenuRuntime::refresh`（`crates/war3/src/menuflow/runtime.rs`）的 `widget_overlay` 分支只覆盖
  屏 3（Options）/8/11（LAN）/5/6/9/10/13/14（列表屏）；**屏 4 落 `None`** ⇒
  `walk_and_load_with_widgets` 走 `walk_screen_with_state_pub`（无 widgets 求解器）。
- StandardTitleTextTemplate 族无显式宽高 ⇒ 求解器无自适应模式时标题帧布局未解 ⇒ 整条
  锚链（ProfileMessage→ProfileAddText→NewProfileEditBox→ProfileListText→
  ProfileListContainer→Add/DeleteProfileBackdrop）SlotQuadEval 哨兵不入表 ⇒
  帧级 quad（三枚石台＋编辑框背板）零发射。
- 文字出字走独立 TEXT 发射通道（自带自适应），故用户截图「文字在、背景框不在」。
- 探针读数（`boot_screen Some(4)` 直开与屏 2 点 `SinglePlayerButton`→`delayed-main-0x250`
  泵过渡两路一致；`layout_px_rects` vs `layout_px_rects_with_widgets` 对照）：
  - 无 widgets：`SelectProfileBackdrop [207,370,367,420]` 唯一幸存（锚根），
    ProfilePanel 其余九件 RECT 全 NONE；`slot.list` 左区 quad 仅 Select 石台＋钮一组。
  - 带 widgets（`enable_adaptive_text=true`，无测量器）：链全解——
    `SinglePlayerProfileText [26.2,109,207.7,124]`/`ProfileMessage [26.2,129,301.2,179]`/
    `ProfileAddText [26.2,184,301.2,197]`/`ProfileListText [26.2,248,301.2,261]`/
    `AddProfileBackdrop [207.2,193,367.2,243]`/`DeleteProfileBackdrop [26.2,370,186.2,420]`/
    `SelectProfileBackdrop [207,370,367,420]`/`DeleteProfileButton [34.2,383,113.2,406]`。
- 排除项：`BackdropMirrored` 在档支持（`render/frameui/border.rs:314`）；四张背板贴图
  均在生效链（Button1-SmallBorder 175,946 B=bnt-inputbox-back 12,102 B 等逐件 read_effective
  OK）；包龄=R123 当日包非陈旧；台账无既往「屏 4 背景框」刀面（LAN R100–101/选项 R105
  的饰框刀不覆盖本屏）。

## 实现范围（`crates/war3/src/menuflow/runtime.rs` 单文件，+155 行）

- **落码（15 行）**：`refresh()` `widget_overlay` 链新增 `cur == 4` 臂——
  `WidgetRenderOverlay::adaptive(text_measurer…handle().0)`（fontraster 真测）／
  `adaptive(None)`（非 fontraster 降级，估测回退仍解链）。他屏零波及（分支屏号门）。
- **验收套件（新，134 行）**：`menuflow::runtime::tests::
  sp4_profile_panel_backdrops_walk_with_adaptive_overlay`——屏 2 点 SP 钮→泵→refresh，
  动态求取四件承载矩形（不自抄坐标），断言三枚石台背景 quad（texture=SmallBorder、
  dst±1px 对位）与编辑框背板 quad（bnet-inputbox-back、与编辑框矩形相交）在列。
- **先红后绿双证**（隔离树）：撤 15 行修复＝红
  「DeleteProfileBackdrop 石台背景 quad 缺失（dst 期待 [26.25,370,186.25,420]）」；
  带修复＝绿。

## 验证结果（聚焦口径，全量未跑〔多窗口令 2026-12-05〕）

- `cargo check -p war3` 0 error；rustfmt 单文件幂等（--check rc=0），CRLF 守恒
  （i/crlf w/crlf，rustfmt 污染 LF 已按配方还原）。
- 隔离树（HEAD=cd425e6c＋本刀 runtime.rs）：lib `menuflow::` **65/65**（含新测）；
  同域集成 `menu_lmcreate_widgets_e0325` 6/6、`menu_lan_subscreen_e0331` 19/19、
  `menu_all_screens_seq_e0306` 5/5、`menu_s9rows_consume_e0169` 7/7、
  `menu_editbox_caret_e0315` 8/8、`menu_campaign_scroll_e0322` 5/5。
- 主目录 lib 测试目标含他窗在途红（`turnsync.rs` `KEY_SAVE_COMPLETE` 迁移中）——
  本窗未触碰，定向验证全部走隔离树。
- **产物级离屏驱动读数**（配方=R104；两跑全程 `on_screen=0`，机械墨迹/均值非观感）：
  - 基线＝现发布包 `e30ad3a9…`（源 1baae3dd）：`delete_pad=(r141.4,g142.9,b163.2,ink0.993)`
    `add_pad=(r176.0,g180.2,b230.0,ink0.996)` `select_pad=(r71.7,g75.9,b92.2,ink0.619)`
    `editbox=(r167.5,g168.2,b194.5,ink1.000)`——三区域悬空（场景底色透出）。
  - 修复版＝隔离树 release（源=本刀）：`delete_pad=(r85.7,g87.4,b107.5,ink0.622)`
    `add_pad=(r106.2,g108.7,b147.7,ink0.625)` `select_pad=(r71.7,g75.9,b92.2,ink0.619，
    零变化=已渲染件不受影响)` `editbox=(r87.8,g87.8,b98.4,ink0.610)`——四区域全翻转，
    石台/背板暗色片元落位；`TEXTURE-LOADING-MISS` 两跑均 0；
    两跑 `SCREEN-SWITCHED from=2 to=4 path=delayed-main-0x250` 一致。
- 语料门：`SKIP`（无语料环境）为合法退出。

## 未决项 / 沿留

- 屏 2/7/15 等其余 None-overlay 屏未动（本刀屏号门 scoping）；若他屏出现同类
  「自适应锚链背景缺失」面，按同法逐屏取证消费。
- ProfilePanel 的 `ProfileListContainer` 档案列表行渲染（原版 Save\Profile 枚举出列表）
  与 `AddProfileBackdrop` 上编辑框交互行为面不在本刀范围（屏 4 交互面另窗）。
- 左面板角层模型（TopLeft 层 `FUN_6f2af430` 档案板开关）为 3D 模型面，与 FDF 石台
  正交；屏 4 角层编排已在档（cornerseq M12 落库），本窗未复验其运行期画面。

## 登记

- 台账 R124 节＋EVIDENCE E-0315 行增补 token「消费注记五（12-08 屏4档案板链详见档）」＋
  `docs/evidence/e0315.md` 消费注记五节＋TRACKS 台账末节索引菜单行（123→124）
  ＋本任务记录。出包接续＝第 125 轮（本刀提交为源）。
