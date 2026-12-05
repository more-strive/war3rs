# 菜单·编辑框光标刀（M-CARET-W，2026-12-05）——光标高度＋闪烁

用户回执（2026-12-05）：「菜单创建游戏的输入框的竖线超出输入框的高度了，而且没有像 input 那样闪」。
屏＝局域网「创建游戏」所在页（屏 8 `LocalMultiplayerJoin` 的 `PlayerNameEditBox`；同族：屏 11 `ChatEditBox`、屏 3 `GamePortEditBox`）。

## 目标

- 光标＝原版 `CEditBox` 光标帧 `+0x258` 的产品承载：`CTextFrame` 以主文字同字体画 `'|'` 字形，
  纵向以文本容器中线居中、横向＝容器左沿＋光标前缀真测宽；
- 光标闪烁＝槽 11 `FUN_6f0afbe0` 每帧推进的转录（周期 0.5 s 翻转一次显隐），焦点进入/离开/点击三相齐备。

## 证据 ID（查库先行，全部既有在库；本刀零 REA job、零 War3.exe）

| 面 | 证据 | 落点 |
| --- | --- | --- |
| 闪烁每帧推进 | **E-0108d** raw `evidence/raw/out-20261111084901-e108d-popupedit-yqlf.json`（`ev_1606677a…`）`FUN_6f0afbe0`（`CGlueEditBoxWar3` 槽 11）；摘要 `evidence/summaries/e0108-ctrl-family.txt` L122 | `+0x248` 使能非 0 → `+0x244 += dt`；周期 `+0x240 <= 累加` → `累加 -= 周期`，若仍 `>= 周期` → `累加 = 0`；随后翻转光标帧显隐 |
| 点击（抬起） | 同上 `FUN_6f0afac0`（槽 15）；摘要 L124 | 光标帧显；`+0x244 = 0`；`+0x248 = (0.0 < +0x240)` |
| 焦点进入/离开 | **E-0169c** raw `out-20261112015556-e0169c-callers-zb6n.json` `FUN_6f0b0260(编辑框, on)` | on：置 `0x20` 位、`(vt+0x20)(1)`、光标帧显、`+0x244=0`、`+0x248=(周期>0)`；off：清位 2/`0x20`、光标帧隐、`+0x248=0` |
| 槽 11 基体 | **E-0277g** raw `out-20261118130619-e277g-ctitle-draw-e8sm.json` `FUN_6f0a3680(dt,…)` | 基体返 0（帧不在更新面）→ 槽 11 直接返 0，不推进 |
| 周期值 | 本窗零桥直读基线 `Game.dll`（sha256 `e04d1716…` 核符）ctor `FUN_6f0ae290`：`0x6f0ae3a4: C7 86 40 02 00 00 00 00 00 3F` → `[this+0x240] = 0x3f000000`（**0.5f**）；`0x6f0ae3ae` `[+0x244]=0`；`0x6f0ae3b8` `[+0x248]=0` | 登记时入 e0315 增补段（字节门） |
| 光标帧身份 | **E-0334**（M-TEXT-EV 在途登记件，本刀开工时未入库）事实①：`+0x258`＝`CTextFrame`（vt `0x6f95b050`，父＝容器 `+0x250`），文本 `'|'`，主色 `0xFFFFFFFF`，JustV=1，ctor 后隐藏 | 转录为产品光标出字描述 |
| 光标帧锚 | E-0334 事实①(d)：ctor/`UpdateTextInset` 置 `+0x258` LEFT(3)←容器 LEFT(3) 零偏移；槽 66 每轮 `SetPoint(LEFT←容器 LEFT, x=w, y=0)`，`w`＝`FUN_6f17fb90(柄(+0x254), text[0..cursor), 旗标 0xC000)` | x＝容器左沿＋前缀单行宽 |
| 单锚纵向派生 | **E-0222** 事实②六求值器：仅 LEFT 槽有锚 → 首行边＝中行＋h/2、末行边＝中行−h/2 | 光标帧以容器中线居中（产品 `SlotQuadEval` 引擎直接求解，不手推） |
| 帧尺寸 | **E-0315** 事实①：`CTextFrame::sub[6/7]` 自适应＝单行宽／行数×行高 | 光标帧高＝一行行高 |
| 容器矩形 | E-0315 事实⑤＋E-0334 事实①(c)(d)：容器 TOPLEFT←自身 `(ix+b, −b)`、BOTTOMRIGHT←自身 `(−b, b+iy)` | 编辑框矩形按边距内缩 |
| 字体 | E-0334 C1/C6：`+0x254` 柄/字号 0 → 父链尽 → 缺省档槽 0（`SLOT_EFFECTIVE_SCALE` 0.012）；光标帧 `+0x258` 父链同源 | 三处编辑框同取缺省档 |
| 光标色 | E-0334 事实②：`EditCursorColor` → `+0x258` 主色；语料三件均 `1.0 1.0 1.0` | 白 |

## 现状复现（无头读数，屏 8，host 800×600，`ui_scale=1000`）

- `PlayerNameEditBox` 矩形 `[26.25, 88.0, 396.25, 128.0]`（高 40px；容器＝按 0.009 边框内缩 `[35.25, 97.0, 387.25, 119.0]`）；
- 现产品光标＝实心矩形 `[77.25, 92.0, 78.75, 124.0]`（宽 1.5px、**高 32px**，`lan.rs::editbox_caret_rect` 硬编码 `r[1]+4..r[3]-4`），
  同框文字行高仅 11px（旧 LAN 动态文字通用字号 0.011）→ 光标比文字高近 3 倍、几乎撑满整框＝用户所指「竖线超出」；
- x＝`pad + 字符数×7.0`（硬编码每字 7px，与真实字形步进无关）；无任何闪烁逻辑；`editbox_caret` 零测试锚。

## 证据契约（写码前定）

- **K1 状态机**（`glue::widgets::EditBoxState`）：新增 `blink_acc`(`+0x244`)、`blink_enabled`(`+0x248`)、`caret_visible`（光标帧 `+0xb0` 位 1 的反）；
  `set_focused(on)`＝`FUN_6f0b0260`；`caret_click()`＝槽 15；`tick(dt)`＝槽 11（使能门→累加→周期比较→双减钳 0→翻转，返回是否翻转）。
  周期常量 `EDITBOX_CARET_BLINK_PERIOD_SECS = 0.5`（ctor `0x3f000000`）。
- **K2 几何**：光标帧矩形＝`SlotQuadEval{slots[3]=LEFT←容器 LEFT (前缀宽px, 0)，宽＝`'|'` 单行宽，高＝行高，scale=1}` 在 px 域的解；
  出字＝`text_markup_quads_e0224_anchored("|", px_h, 0, Left, Middle, …)`，裁切到容器矩形（容器＝`CScrollFrame` 裁切容器）。
- **K3 接线**：`WidgetRenderOverlay.editbox_caret` 由 `Option<[f32;4]>`（实心矩形）改为 `Option<EditBoxCaretOverlay>`（前缀／容器矩形／字号／色）；
  走查器不再发实心 quad，由文字发射站出字形；三处编辑框（屏 8/11/3）同一通道。
- **K4 泵**：`MenuRuntime::pump_editbox_caret(dt)` 每帧 tick 当前屏编辑框；翻转→`refresh()`（窗口主循环＋headless 脚本帧界 25ms）。
- **K5 主文字同源**：屏 8/11 编辑框正文字号由 LAN 动态文字通用 0.011 改取缺省档 0.012（与光标同源常量）、旗标取 `+0x254` 的 0x3008、
  矩形取容器矩形——否则光标与正文不同字体/不同步进（证据：光标帧与主文字帧父链同源）。

## 未决项（沿留，不猜）

1. **槽 66 滚动算术**（光标越出容器视口时的容器滚动，E-0108 槽 66 行「选区滚动算术…钳入 +0x94 件 +0x168..+0x17c 视口」）未逐体——
   现承载＝光标字形裁切到容器矩形（不越界绘出），正文不裁切/不滚动；归 M-TEXT-2（编辑框出字面）。
2. **屏 3 `GamePortEditBox` 正文未出字**（M-TEXT-W 未决①③沿留）——本刀只换其光标；归 M-TEXT-2。
3. **E-0334 未决③**：真实屏根帧是否自设字体未取证——缺省档 0.012 以「根帧柄/字号皆 0」为前提。
4. **`FUN_6f0a3680` 的 dt 钳位**（`+0x1a4≠0` 时钳入 `[0, +0x1a8]`）：`+0x1a4/+0x1a8` 写方未取证，本刀按 ctor 缺省（不钳）承载，仅负 dt 取 0。
5. **`options_widgets.rs` 读 `EditTextInset` 属性名**：E-0334 勘误候选 6 已证属性名＝`EditTextOffset`——未改（三处语料编辑框均无此属性，零读数影响），归 M-TEXT-2。
6. **E-0108 摘要勘误候选**：槽 11 行「子件按 `+0x2c&3`」——基线 asm `0x6f0afc5b: F6 81 B0 00 00 00 03`＝`test byte [光标帧+0xb0], 3`（Ghidra 解引用伪影）；登记时写入。
7. **槽 15（抬起）未接线**：槽 15 体已转录为 `EditBoxState::caret_click`（仅单测覆盖）；抬起事件到帧的路由条件（哪一帧收 MOUSE_UP）库内无证据，
   查 `docs/evidence/` 零命中——未接。可观测主效应（光标立显＋相位归零）已由按下槽 14 → `FUN_6f0b0260(1)` 覆盖；
   差异只在「按住 ≥0.5s 后抬起」时相位重启一处。
8. **`FUN_6f0b0260(on)` 的 `(vt+0x20)(1)`**（槽 8，字节 `0x6f0b0273: 8B 06 8B CE 6A 01 FF 50 20`）未转录——产品以 `focused` 旗标承载域 A `0x20` 位，槽 8 副作用未取证。
9. **光标帧文字旗标块未取证**（`+0x258` 的 `+0x1f0`）：出字按旗标 0 承载（单个 `|` 居串尾按字面计，E-0334 事实⑦ 解析器返码 4——禁色/禁行断位对其无作用）。
10. **正文出字面沿留**（归 M-TEXT-2）：屏 3 `GamePortEditBox` 正文未出字；屏 8/11 正文按容器矩形＋块心对齐出字（单行时与原版 `+0x254` 自适应帧等价），长文本折行/滚动未取证。

## 实现范围

- `crates/war3/src/glue/widgets.rs`：K1（状态机＋容器矩形）。
- `crates/war3/src/render/frameui/widgets.rs`＋`walk.rs`＋新 `render/frameui/editbox.rs`：K2/K3（光标出字描述＋帧求解＋字形发射）。
- `crates/war3/src/menuflow/lan.rs`、`options_widgets.rs`、`runtime.rs`、`assemble.rs`、`mouse.rs`：K3/K4/K5 接线
  （泵挂在既有每帧入口 `MenuRuntime::pump_case_timers`——窗口主循环与 headless 脚本帧界本就调用，故未动 `menuflow.rs`/`window.rs`）。
- 新套件 `crates/war3/tests/menu_editbox_caret_e0315.rs`；crate 内端到端 `menuflow::lan::tests::e2e_t7`。
- **实现中补发现的缺口（K3 补条）**：编辑框聚焦/失焦可发生在**未被消费**的鼠标按下上（点在编辑框外的空白处；屏 3/8/11 三处落回路径均不重走画面）→
  状态里光标已隐而画面残留旧光标 quad（`fontraster` 档 e2e_t7 暴露；默认档无字形看不出）。原版光标帧 `vt+0xd0`/`vt+0xd4` 隐显即标脏重绘；
  产品补单一收口：`refresh()` 末记 `frame_caret_visible`，`mouse::feed_button` 路由后 `MenuRuntime::sync_caret_visual()` 核对一次（变了才重走）。
- 资源/REA 依赖：零 REA job、零 War3.exe；零桥直读基线 `Game.dll`（sha256 `e04d1716…` 核符，脚本 `.local/editbox-caret-20261205/`）；
  语料 `testdata/WarcraftIIIFrozenThrone`（`war3.mpq` FDF＋`Fonts\FRIZQT__.TTF`/`dfst-m3u.ttf` 哈希锚）。

## 验证结果

## 验证结果（定向口径——全量未跑，多窗口令 2026-12-05）

- **新套件 `crates/war3/tests/menu_editbox_caret_e0315.rs`**：
  - 默认档 **8/8**：T1 `Game.dll` 哈希＋闪烁链 19 处字节门；T2 状态机定向向量；T3 2 万步对伪码参考模型随机对拍（累加器逐位相等）；
    T4 六求值器 px 域解≡UI 域解（4 种 scale）＋`'|'` 字形 quad 随前缀推进＋容器裁切＋隐藏态；T5 真语料屏 8/11/3 叠层
    （光标帧四沿在编辑框内、高＝一行行高 12px、容器＝0.009 内缩；焦点/闪烁隐相/失焦不出光标）＋光标色。
  - `fontraster` 档 **9/9**（＋T6 真字体：光标帧左沿＝正文行尾笔位〔逐字 advance 截断累加独立复算〕、`|` 位图＝帧左沿＋左承载、
    位图在行格内、与正文同格、整体在编辑框内）。
- **crate 内端到端 `menuflow::lan::tests::e2e_t7`**：默认档／`fontraster` 档各 1/1——入屏即聚焦光标立显；泵 0.25+0.25 s 翻隐并重走画面
  （`visual_epoch` 递增）；再 0.5 s 翻显；点空白处失焦后泵 2 s 不推进；点回编辑框立显归零、0.5 s 再翻隐；`fontraster` 门内画面载体
  可见相容器内恰一个 `'|'` quad、隐相/失焦零。
- **同域定向回归**（`menu_lan_e0325`／`menu_lan_subscreen_e0331`／`menu_options_widgets_e0315`／`menu_text_emission_e0315`／
  `font_cellplace_e0150`＋新套件，6 个二进制）：默认档 **45 过／0 败**；`fontraster` 档 **57 过／0 败**。
- **lib 单测过滤** `menuflow::`／`render::frameui`／`glue::widgets::`：默认档 **61 过／0 败**；`fontraster` 档 **62 过／0 败**。
- **`cargo check -p war3 --all-targets`**：默认档、`fontraster` 档均零错误；指向本刀文件的编译告警零（runtime.rs 余 5 条为既有默认档未用变量）。
  clippy 非门禁（`war3rs.ps1 test`＝`cargo test --workspace`），仅参考：两份新文件零发现。
- **开发中暴露并修的缺口**：见「实现范围」K3 补条（失焦残留光标）。
- **过程留痕**：首轮 4 败全是测试预期写错（参考模型初态、相对矩形单位域、`|c` 色码 8 位十六进制、取矩形须带自适应叠层）；
  真字体档再修两处测试假设（字形左承载、`|` 与 `l` 位图不同底）；端到端首败为误调内层 `EventRuntime::pump_case_timers`。
  中途共享库被他窗在途改动（`game_hud/backdrop/text_color.rs` const fn）阻断约 10 分钟，未碰其文件，恢复后续跑。
- **未取得／未做**：全量 `./war3rs.ps1 test`／`build` 未跑（多窗口令）；发布包与用户目测回执未做；原版运行期对拍未做（本机禁令）。
