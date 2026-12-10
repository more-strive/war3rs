# 屏 11 ChatEditBox 点击聚焦修复（CHATFOCUS-W，2026-12-10，台账 R174）

## 目标与认领

PKG-W13 R171 读数登记的用户可感知缺陷：屏 11 点击后 `CHAT-EDIT-PRESS point=(191,336) rect=[11.25,546.875,480.625,586.875] focused=false` 两包同况，且 editbox 带 ink 0——「聊天编辑框聚焦仍不可达」。本窗为菜单线纯消费写码窗：只消费在库证据定位断点并窄修，零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

- 号位：开窗时台账末节实读 R172（MENU-ORDER-W），任务书载 LOADCHAIN-EV3 认领 R173 在途未落，取 R174 并在号位行注明错开；班中 R173（07a12449）先落库，落库前末节实读 R173，实顺无跳号。
- 开窗 HEAD `80fed62d`；班中 `d0e0548f`（R172 号位勘正）、`07a12449`（R173）、`5aa0391a`（SPLAT-STRIP-W2）先落均不触本窗文件面。
- 基准身份核对：`testdata/WarcraftIIIFrozenThrone/` 下 `War3.exe` `487622df…`、`Game.dll` `e04d1716…` certutil 实跑一致。

## 对账结论

### 600aa752 诊断面（`.zcode/plans/menu-chat-focus-e0325-w.md`）

- 已落：框内左键按下聚焦（cursor 置尾）＋同钮抬起 `caret_click` 配对（`consume_chat_editbox_release`，位置不回测）；框外点击走原路由；`CHAT-EDIT-PRESS`/`CHAT-EDIT-RELEASE` 结构化诊断行；矩形三源一致（绘制背板外包＝鼠标布局表＝FDF 独立推导，800×600 `[11.25,546.875,480.625,586.875]`）。
- 残留即本窗断点：其验收期望「框外点击后键入不改变编辑内容」「(191,336) 失焦」按**命中即失焦**模型写死（`set_focused(hit)`），与在库舞步证据相抵（见下）——e2e_t5 旧断言本窗按证据改写。

### 增补七证据面（docs/evidence/e0325.md 事实㉒㉓＋evidence/summaries/e0325i-kbdraw-ev.txt 140/140）

- 焦点移交 `FUN_6f09cca0`＝唯一写站：锁门 `[0x6fbb9d9c]`→旧焦点槽44（vt+0xb0）→候选槽43 试接（vt+0xac）→过门写 `[0x6fbb9d98]`；**清焦站仅 `arg1==0`／`arg3==候选` 两支**。
- 槽43 试接 `0x6f0beed0`：域A bit0 ∧ 域B bit7 双谓词；接受＝域A|=2；**改派路＝FUN_6f099d50/9cb0（+0x3c FRAMENODE 聚合域走查）→FUN_6f09cca0(查得,…)→自拒 ret 0**。
- ★ChatTextArea 域B|=0x80（slot55 站 `0x6f2bcea5-b0`）＝焦点改派旗；inc/dec ctor 各 `push 0x80`（恰 2 站）；CTextArea ctor 零域B 写。
- 编辑框族：槽14 覆写 `0x6f0afa70`（基调用接受→`FUN_6f0b0260(1)` 弹层显隐）；槽43 全＝覆写 `0x6f0afb20`（基试接前置→过门弹层显隐＋`FUN_6f0af1e0`＋ret 1）；槽3 激活臂 `FUN_6f0af340`（0x40090069→域A(1) 门→`FUN_6f09cca0(this,1,0,0)` 自取焦点＋弹层显隐）。
- E-0244④：CControl 槽14 基座门（钮掩码∧未按住∧使能）→**置域A(4)＋焦点舞步**＝按下命中 CControl 即触发移交；CSimpleFrame 槽14 `0x6f0b9b50` 无舞步、CScreenFrame/CFrame 槽14-24＝thunk 族尾跳 fire（点击背景不变焦点）。
- 产品入屏初始焦已有：`LanChatroomState::default`/`enter_hosted`/`enter_joined` 均 `set_focused(true)`＝TabFocusDefault 承载（初始激活写站逐屏核＝增补七沿留3 续档）。

## 断点定位

`handle_mouse_press_ex_xy`（lan.rs）在命中判定后无条件 `set_focused(hit)`：框外一切按下（文本区/滚动条钮/背景）统一清焦。证据模型下只有「接受支」（命中 ChatEditBox）写焦点；文本区按下＝槽43 试接走改派路自拒（不清焦）；滚动条钮＝ctor bit7 同改派；背景＝无舞步不变焦点。R171 症状根因＝文本区点击清掉入屏初始焦 → 光标帧隐 → editbox 带 ink 0 且键入不再入框。

## 实现范围（窄修）

- `lan.rs`：`set_focused(hit)` → `if hit { set_focused(true) }`（接受支同时承载槽14 覆写弹层显隐＝`set_focused(true)` 含 caret_visible＋闪烁相位重启；非命中分支零焦点写）。消费返回值、按下登记、释放配对、滚动条相位零改动（守 R169 T3 `!handled` 断言与行为）。
- `lan.rs` `consume_chat_editbox_release` 注记补激活链锚（释放→点击门捕获校验→槽59→0x40090069→槽3 `FUN_6f0af340`）；行为不变。
- `mouse.rs`：feed_button 光标面对齐注记按舞步勘正；新增 `#[cfg(test)] mod chat_focus_tests`。
- e2e_t5（lan.rs 内 600aa752 所立）旧模型断言改写：文本区点击后 focused 保持＋`press KeyX` 入框＋Backspace 清基线，再框内点击断言接受支。
- 新套件 `menuflow/mouse/chat_focus_tests.rs`（menu_chat_focus_e0325 面）：T0 证据身份钉＋T1–T5 行为契约（见下）。

## 验证结果（定向；全量未跑（多窗口令 2026-12-05））

- 新套件 `chat_focus_tests` **6/6**（T0 身份钉＋T1 改派不清焦键入照常＋T2 框内接受/释放捕获配对＋T3 inc/dec 按下不清焦＋T4 无登记释放惰性＋T5 capture 单占用移交）。
- lib 过滤 `menuflow::` **108/108**（R172 读 102＋本窗 6）、`glue::textarea` **11/11**（lib 测试件 /tmp 复制通道）；班中一次红如实记录＝e2e_t5 锁旧失焦模型（`lan.rs:2151 assert !focused`），按证据改写断言后绿。
- 同域八套件（.local/run_test_temp.sh 隔离通道）：menu_chat_hist_e0325 **13/13**、menu_lan_e0325 **8/8**、menu_input_scrollbar_e0325 **4/4**、menu_chat_scrollbar_e0325h **6/6**、menu_chat_scrollbar_ev12 **7/7**、menu_lan_subscreen_e0331 **19/19**、menu_chatroom_teamsetup_e0321 **6/6**、menu_lan_ingame_e0325 **5/5**。
- `cargo check -p war3 --features render,fontraster --lib --bin menu_preview` EXIT=0（27 告警全数 HEAD 既有）。
- 触及三件 rustfmt 两轮幂等＋行尾守恒：lan.rs/mouse.rs 纯 CRLF 守恒（rustfmt 将 mouse.rs 翻 LF，按 `war3rs-wstage-eol-guard` 配方复原 CRLF 后复跑全绿）；新测试模纯 LF（与邻模 scrollbar_input_tests.rs 同形）。

## 未决与移交沿留

- **改派目标身份**：文本区改派路 `FUN_6f099d50/9cb0` 的 +0x3c FRAMENODE 聚合域走查查得帧＝增补七沿留1；本窗只锁「不清焦」侧，查得目标待取证窗逐帧核（若查得≠ChatEditBox，点击文本区后的焦点宿主语义须按实据再勘）。
- TeamSetup 真控件族按下焦点舞步归属：现 `set_focused(false)` 粗模型（按钮类 CControl 接受支方向性对，控件类成员未逐帧核）——归屏 11 子屏窗。
- 屏 3/4 未消费按下的焦点面（空白处点击）＝各自窗域（feed_button 注记已标）。
- 编辑框插字符定位精确映射（点击定光标到字符位）＝600aa752 沿留维持。
- TabFocusDefault 初始激活写站逐屏核＝增补七沿留3 续档。
- 证据面登记：本窗零新 E-ID、零 evidence/ 触碰；EVIDENCE.md/TRACKS.md/tr-glue.md 索引 token 归收班窗（R168/R170/R172 先例）。
