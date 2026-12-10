# MENU-FOCUS2-W 焦点舞步模型推广消费写码窗（R177，2026-12-10）

## 目标

R174 CHATFOCUS-W（屏 11）修复屏 11 后登记移交的同类面推广消费：屏 3（Options 视频选项）与屏 4（单人档案板）按下路径的 `set_focused(hit)`/未命中失焦粗模型改焦点舞步形；TeamSetup 真控件族按下支粗模型注记升级定谳。纯消费零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 对账读证与逐屏证据适用域判定

查库命中即引（零新 REA job）：

- **E-0244④**（`docs/evidence/e0244.md` 事实④）：CControl 槽14 基座门 `0x6f0bec20`（钮掩码∩接受钮集∧未按住∧使能）→置域A(4)＋**焦点舞步** `FUN_6f09cca0`（锁门→旧焦点槽44→候选槽43 试接→过门写 `DAT_6fbb9d98`）；CSimpleFrame 槽14 `0x6f0b9b50`＝rect 自测（无子命中无舞步）；CScreenFrame 槽14-24 thunk 族尾跳 fire 重派发。＝**屏根/空白处按下零焦点写的静态依据**（屏类无关）。
- **E-0325 增补六事实㉓**（`docs/evidence/e0325.md`，e0325i 摘要承载）：焦点移交 `FUN_6f09cca0` 唯一写站；**槽43 试接 `0x6f0beed0` 体级**＝谓词对 `FUN_6f0be360(this,1)`（域A bit0）→未置跳改派＋`FUN_6f0be380(this,0x80)`（域B bit7）→置位跳改派；接受路＝域A|=2＋ret 1；改派路＝环侧表走查查得帧移交（查得身份沿留）。**域缺省＝CControl 基 ctor `FUN_6f0bddc0`：域A bit0 全控件缺省 1（站 `0x6f0bde98`）＋域B 清 0**。**域B bit7 置位站普查恰三类＝CSlider ctor 拇指（`0x6f0aaf41`）＋滑条自身（`0x6f0aaf86`）／CScrollBar ctor inc+dec（恰 2 站）／屏 11 ChatTextArea（slot55 实例级站 `0x6f2bcea5-b0`）**；CTextArea 类级 ctor 零域B 写。编辑框族槽43＝覆写 `0x6f0afb20`（基试接前置＋过门 ret 1——接受门与基同）。＝**舞步判定屏类无关静态链的推广依据**（本刀核心）。
- **E-0325 增补八①④**（`docs/evidence/e0325.md`，e0325j 摘要承载）：改派查找对＝全局焦点环容器侧表走查（谓词 `(+0xb0)&3==0` 首中即返）；TabFocus 语料普查＝Default 34 处/24 档（含 OptionsMenu）、Current 0 处。
- **E-0169③④**（`docs/evidence/e0169.md`）：域A bit0=焦点位（ctor 缺省 1）、bit1=active（按下获焦 set）；域B bit7=模态/锁定位（**焦点获取阻断门：`FUN_6f0bec20`/`0x6f0beed0`；CSlider/CScrollBar ctor 初始位**）。
- FDF 语料逐屏核：屏 3/4/TeamSetup 控件族无域B bit7 置位站（普查恰三类外＝全部槽43 试接接受）；R175 增补八 TabFocus 普查佐证屏内控件均入焦点环。

判定结论：

| 面 | 按下路径证据适用域 | 判定 |
|---|---|---|
| 屏 3 空白处 | E-0244④ 屏根链（屏类无关） | 粗模型 `blur_editbox()` 相抵→**改零焦点写** |
| 屏 3 Slider/CheckBox/Popup 命中 | E-0169④ ctor 站普查＋增补六事实㉓ | 焦点移交（Slider ctor bit7 走改派路查得帧移交）→编辑框失焦＝blur 方向一致→**保留＋注记升级** |
| 屏 3 注册按钮命中（widget 层外） | 同上（按钮 ctor 无 bit7） | **consume_click 屏 3 支新增 blur 承载**（相位近似注记） |
| 屏 4 空白处 | E-0244④ 屏根链 | 粗模型 `set_focused(false)` 相抵→**改零焦点写** |
| 屏 4 Add/Delete/SelectProfileButton/列表行命中 | E-0169④（CButtonFrame/CListBoxItem ctor 无 bit7） | **consume_click 屏 4 支新增失焦承载** |
| TeamSetup 真控件族命中（屏 11） | E-0169④（按钮/下拉 ctor 无 bit7）→舞步→焦点移交→ChatEditBox 失焦 | 粗模型 `set_focused(false)` **定谳与舞步形对合**→行为零改动＋注记升级 |
| 屏 8 LMJoin 空白失焦（`lan.rs` handle_mouse_press_xy L206） | 同屏 4 相抵 | **不在本窗屏域→零改动，登记移交**（既有屏 8 测试保持绿＝行为未动） |
| 屏 3 下拉展开态菜单项点击 | 菜单项选择是否舞步未取证（CMenu 槽3 链 FUN_6f09c6f0 焦点效应无在档证据） | **不接线，登记移交取证窗** |
| 屏 3 confirm 弹窗/模态拦截 | 已有承载 | 不动 |

## 实现范围

1. `crates/war3/src/menuflow/options_widgets.rs`：①`handle_mouse_press_impl` 非命中支撤销 `self.blur_editbox()`＝零焦点写（R169「屏 3 空白处点击焦点面」粗模型撤销，舞步形注记）；②Slider/CheckBox/Popup 三命中支 `blur_focused_editbox` 站舞步对合注记升级（各引证据锚）；③新增 `pub(super) blur_editbox_for_control_click`（consume_click 承载接口，相位近似注记）。
2. `crates/war3/src/menuflow/sp_profile.rs`：`handle_press_at` 未命中支撤销 `set_focused(false)`＝零焦点写（doc 改写引证据链）；内部测试 `press_focuses_inside_and_blurs_outside`→`press_focuses_inside_and_keeps_outside` 按证据改写。
3. `crates/war3/src/menuflow/mouse.rs`：①`consume_click` cur==3 支尾新增注册控件命中→`blur_editbox_for_control_click`（舞步形按钮/列表行支注记：普查恰三类外全部试接接受；相位近似＝槽14 按下舞步以 click 配对承载，单响等价；press 坐标命中判定＝drag-out 对合；空白处 HIT-MISS 提前返回零焦点写不在本支）；②cur==4 新支 `sp_profile.edit.set_focused(false)`（同证据面注记）；③头注与屏 4 Some(4) 臂注释勘正（R169「屏 3/4 归各自窗」句随本窗消费作废）；④`mod focus2_tests;` 挂载。
4. `crates/war3/src/menuflow/lan.rs`：TeamSetup 真控件命中支 `set_focused(false)` 注记升级＝舞步对合定谳（行为零改动；R174 沿留「TeamSetup 真控件族按下焦点舞步归属」清账）。
5. `crates/war3/src/menuflow/window.rs`：屏 4 窗口键入链测试 T5b「框外点击失焦」按舞步证据改写（焦点保持⇒键入照常消费）＋T6 期望值同步。
6. 新 lib 测试模 `crates/war3/src/menuflow/mouse/focus2_tests.rs`（menu_focus2_e0325 面）5 测：T0 证据身份钉（e0325i 摘要 11,981 B/140 PASS＋K9a/K9b/K6a 锚＋e0325.md 域A ctor 缺省/bit7 置位站恰三类/谓词极性锚＋e0244.md 舞步段/屏根链锚＋e0169.md 域B bit7 阻断门锚）＋T1 屏 3 空白处零焦点写（获焦→空白→保持→键入照常）＋T2 屏 3 CancelButton 命中（consume_click 支）→失焦＋T3（fontraster 门）屏 4 空白处零焦点写＋键入＋T4（fontraster 门）屏 4 AddProfileButton 命中→失焦。

## 消费锚与资源/REA 依赖

零新 REA job；证据全在库（上节清单）。真 MPQ 语料（testdata 基准语料，War3.exe 487622df…/Game.dll e04d1716… 开工 certutil 实跑一致）驱动产品缝（assemble_with_display_modes 装配屏 3/4，`widget_rects` 带控件叠层求解——屏 3 须 `options_widgets` 叠层、屏 4 须真测叠层〔E-0315 C1/R124 定谳〕）。

## 班中修正实录（如实记录）

- focus2_tests 首跑 2/5 三红：①屏 3/4 布局矩形须带控件叠层解出（`layout_px_rects_xy` 无叠层时控件矩形缺表）→`widget_rects` helper 改带叠层；②blank_point 误把屏根全屏矩形计为「命中障碍」（屏根恰是零焦点写语义本体）→排除全域覆盖矩形；③`&MenuRuntime` 签名与 `build_render_overlay_xy(&mut self)` 冲突→helper 改 `&mut`。修正后 5/5。
- window.rs 屏 4 键入链 1 红（T5b 旧「框外失焦」断言）→按证据改写＋T6 期望值同步→113/113。
- 四件 rustfmt 真差异（本窗新增段折行等）实改归一；options_widgets 两行既有行（use 位置/ResolutionMenu chain 折行）随触及件整体归一。rustfmt 临时目录判别假阳性（mod 解析失败假 DIFF）判别过程在案。

## 验证（定向；全量未跑〔多窗口令 2026-12-05〕）

- 新套件 focus2_tests **5/5**（.local/run_test_temp.sh 同形 /tmp 复制通道，fontraster 档 T3/T4 在跑）。
- lib 过滤：`menuflow::mouse::` **17/17**（chat_focus 6＋focus2 5＋scrollbar_input 4＋resolution 2）、`menuflow::` **113/113**（R174 读 108＋本窗 5）、`glue::textarea` **11/11**、`press_focuses_inside_and_keeps_outside` 1/1。
- 外部同域十套件 **81/81**：menu_options_widgets_e0315 6/6、menu_chatroom_teamsetup_e0321 6/6、menu_lan_subscreen_e0331 19/19、menu_lmcreate_widgets_e0325 7/7、menu_chat_hist_e0325 13/13、menu_lan_e0325 8/8、menu_lan_ingame_e0325 5/5、menu_input_scrollbar_e0325 4/4、menu_chat_scrollbar_e0325h 6/6、menu_chat_scrollbar_ev12 7/7。
- `cargo check -p war3 --features render,fontraster --lib --bin menu_preview` EXIT=0（27 告警全数 HEAD 既有）。
- 触及六件 rustfmt 幂等（--check 全绿）＋行尾守恒：options_widgets.rs/mouse.rs/window.rs/lan.rs 纯 CRLF 守恒（lan.rs 2704＝落码前 2697＋注记 7 行；rustfmt 翻 LF 两件已按 wstage-eol-guard 配方复原）、sp_profile.rs/focus2_tests.rs 纯 LF。

## 未决项与沿留移交

- **屏 8 LMJoin 空白失焦粗模型**（`lan.rs` handle_mouse_press_xy 尾支 `set_focused(false)`）：同舞步证据相抵，不在本窗屏域——归屏 8 各自窗注记＋落码（R169/R174 同类移交义务）。
- 改派路查得帧身份（环侧表走查查得帧＝增补八沿留）：屏 3 Slider/改派支「查得帧移交」的产品承载窄化＝编辑框失焦，未建模焦点落点。
- 屏 3 下拉展开态菜单项点击焦点面：菜单项选择是否触发舞步无在档证据（CMenu 槽3 链 FUN_6f09c6f0 焦点效应未取证）——登记移交取证窗。
- TeamSetup 5 组控件命中点无产品级单源布点函数：本套件未加 TeamSetup 命中向量（避免坐标猜测），行为零改动由 menu_chatroom_teamsetup_e0321 回归守。
- TabFocusDefault 初始激活写站接线（增补八④消费移交）、9d94 类域归属（增补八③）：在档移交后续窗。
- 全量未跑（多窗口令 2026-12-05）。

## 号位与账目

台账末节实读 R175（MENU-EV14），任务书载 R175/R176（PKG-W14）在途未落，本窗取 **R177** 并在号位行注明错开（实读有变按实读顺延）。账目＝台账 R177 节（LF 追加）＋任务记录本件。触及文件面七件＝src 五（options_widgets/sp_profile/mouse/window/lan）＋新测试模 focus2_tests＋台账；EVIDENCE.md/TRACKS.md/tr-glue.md 不在本窗文件域（索引 token 与轨道行归收班窗，沿 R168/R170/R174 先例）；零 evidence/ 证据档、零 render/、零 world_runtime/、零 dist/.local 出包面、零 menu_resolution_*、零两份 loadchain-accept 任务记录；他窗在途件（editbox.rs/ai 系/native_ledger 等 M 遗留）零触碰零卷入。
