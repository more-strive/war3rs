# MENU-INPUT-W（2026-12-10）屏 11 ChatScrollBar runtime 实时输入接线 纯消费写码窗

菜单台账 **R169**（撞号让号存证＝台账号 R168 被 LOADCHAIN-EV2 取证窗 df915a36 先落库占用，按先提交保号惯例本窗让号取 R169）；E-0325 增补六消费续刀（R167/MENU-SCROLLBTN-W 登记移交两件全量）。零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。基点 HEAD `e26c119f`（R167 落库提交）。

## 目标

消费 R167（消费注记八）登记移交两件：①屏 11 `ChatScrollBar` runtime 实时输入到达链（转录面 `scrollbar_slot3`/`scrollbar_repeat_pump`/`wheel_scroll`/`keyboard_scroll` 已在库，缺 runtime 侧相位/滚轮/泵站接线）；②`menuflow/runtime.rs` 屏 11 段「增/减钮不发射」陈旧注释更正。预期值全机械取自在库证据。

## 开工核对

- `AGENTS.md`/`docs/PROJECT.md`/`docs/EVIDENCE.md`/`docs/TRACKS.md`/`docs/tracks/tr-glue.md`/`docs/CONVENTIONS.md`/`docs/COLLABORATION.md` 已读；二级索引 `INDEX-menu.md` 已读（含 MENU-EV12 R166 行）。
- 基准身份：`testdata/WarcraftIIIFrozenThrone/War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`Game.dll` `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 实测逐字一致（EVIDENCE.md 基准表）。
- 台账末节实读 **R167**（MENU-SCROLLBTN-W）→ 本窗认领 R168；落库时撞号（台账 R168 被 LOADCHAIN-EV2 df915a36 19:39:37 先落，本窗 cffe6f6e 19:43:50 后落）→按先提交保号惯例让号 **R169**。

## 查库定位结论（零 REA job；命中即引）

1. **滚轮泵侧生产站翻面＝在库**（R167 沿留 2「未定位」勘正为查库缺口）：
   - `FUN_6f05a310` case12 `FUN_6f05a0e0`＝滚轮臂（float 增量+坐标）→`FUN_6f05ae90` 投递原语（consume-stop sink 链）——**E-0244 事实①**（job a 体级收口，`evidence/summaries/ev-p1-mousehit.txt` 第 46 行锚）、**E-0273 未决④闭**（组节点{型 DAT_6fbb8900/标志 DAT_6fbb88f4/坐标 FUN_6f05a50/增量 float}）、**E-0277「滚动泵链全序（静态面）」**三处在档。
   - **边界**：E-0277 同处明记 **sink＝运行期注册域沿留**（接收帧如何成为滚轮 sink 未证）＝本窗屏级路由工程承载的边界依据。
2. **鼠标相位→slot3 到达链（全在库）**：E-0244 事实③（0x400500c8 族 c8=按下→三级目标链〔MENU-EV3 勘误序 capture→active→takeover〕→目标槽14；抬起→槽15；capture 语义＝按下目标持有释放）＋事实④（CControl 槽14/15/16=0x6f0bec20/0x6f0bedf0/0x6f0bedb0）＋E-0325 增补六事实⑰（增/减钮域B=2|4|0x80 ⇒ 按下即触发〔fire 0x40090064 站 0x6f0bed7a→token 写回 [事件+8]〕＋释放通知〔0x40090065 站 0x6f0bee34→token 0x40110066〕）。
3. **键盘臂到达链未证（不接线）**：`FUN_6f0b6070`＝CTextArea 主虚表槽 21（e0325e 摘要「主虚表槽 0/3/21」）；0x4006006x 族→键码查找/当前对象→槽21 通用链在 E-0244 事实③，但屏 11 ChatEditBox 持焦下 ChatTextArea 成为键目标的焦点域路径无在档证据——转录面 `keyboard_scroll`（ev12 T4 已测）维持，**登记移交取证窗**（不猜测不硬接）。

## 证据契约（接线逐件→在库锚）

| 件 | 在库锚 | 机械转录 |
|---|---|---|
| W1 按下→slot3 token | 增补六⑰+E-0244③④ | inc/dec 布点命中→`scrollbar_slot3(0x40110064/65)`＝±step＋武装（按下即触发，单击恰一步） |
| W1 释放→撤武装 | 增补六⑰⑱+E-0244③ capture | token 0x40110066→`scrollbar_slot3` ReleaseNotify 臂；释放位置不回测 |
| W1 焦点丢失撤防 | E-0174 WM_ACTIVATE→掩码清 | 登记清＋`disarm`（续行为＝运行期沿留，撤武装为最小承载） |
| W2 重复泵 | 增补六⑱（slot11 `FUN_6f0abb20`/`FUN_6f0abd20` 0.125f/方向判 `FUN_6f0be360([+0x1fc],4)`） | `pump_chat_scrollbar_repeat(dt, base_update=true, inc_pressed)` 挂 `pump_case_timers` caret 泵同站 |
| W3 滚轮投递 | E-0244①/E-0273④/E-0277（泵 case12）×增补六⑲⑳（接收两路同臂）×E-0322④（`[ev+0x2c]`、>0 上滚） | `feed_wheel` 屏 11 臂→`wheel_scroll(delta)`；屏级路由（宿主通道无光标位＋sink 注册域沿留） |
| W4 注释更正 | 增补六事实⑯（布点发射已落码，R167） | runtime.rs 屏 11 段注释改现势＋scrollbar.rs 档头④移交项改已落码态 |
| （不接线）键盘 | 通用链在档、焦点域路径未证 | 登记移交，零码 |

## 实现范围（触及八件）

1. `menuflow/lan/chat_area.rs`：emit 布点环抽 `scrollbar_button_rects_ui` 单源；新增 pub `chat_scrollbar_button_rects_px`（emit `buttons` UI→px 映射＝发射与命中恒一致）；档头注记续刀面。
2. `menuflow/lan.rs`：`LanChatroomState.chat_scrollbar_pressed`（pub(super) 相位域 owner）＋`handle_mouse_press_ex_xy` 布点命中臂＋`consume_chat_scrollbar_release`＋`cancel_chat_scrollbar_press`。
3. `menuflow/mouse.rs`：屏 11 释放前置消费臂（editbox 臂后）＋`feed_wheel` 屏 11 臂＋`feed_focus_lost` 撤防＋测试模块声明。
4. `menuflow/mouse/scrollbar_input_tests.rs`（新）：全缝四测。
5. `menuflow/runtime.rs`：`chat_scrollbar_pump_prev_secs` 字段＋`pump_chat_scrollbar_repeat`＋`pump_case_timers` 挂站＋W4 注释更正。
6. `menuflow/assemble.rs`：字段初始化一行（接线所需）。
7. `glue/textarea/scrollbar.rs`：档头④移交项②改「已落码（R169）＋键盘臂不接线移交」。
8. `tests/menu_input_scrollbar_e0325.rs`（新）：外部四测。

零触碰：`render/`（SPLAT-STRIP-W 在途）、`render/frameui/editbox.rs` 与 `text.rs`（他窗格式化遗留 M 不卷入）、`docs/evidence/` e0325 系之外证据档、`menu_resolution_*`、两份 loadchain-accept 任务记录（他窗遗留）、`Cargo.toml`。

## 验证结果（定向；**全量未跑（多窗口令 2026-12-05）**）

- 新外部套件 `menu_input_scrollbar_e0325`：**4 passed; 0 failed**（`.local/run_test_temp.sh` 通道；T0/T2/T3 真语料断言全执行，无 SKIP）。
- 新内部 lib `menuflow::mouse::scrollbar_input_tests`：**4 passed; 0 failed**（lib temp 复制通道；首版红＝空历史 refresh 经 `scroll_fill` (true,false) 支翻隐藏——改真状态机路径 12 行 `apply_def`+`frame_update` 溢出态后全绿）。
- 同域回归：`menu_chat_scrollbar_e0325h` **6/6**、`menu_chat_scrollbar_ev12` **7/7**、`menu_chat_hist_e0325` **13/13**、`menu_lan_e0325` **8/8**、`menu_lan_subscreen_e0331` **19/19**。
- lib 过滤回归：`menuflow::`（**102**/0）、`textarea::`（**11**/0）、`chat_area`（**3**/0）。
- `cargo check -p war3 --features render,fontraster --lib --tests --bin menu_preview`：EXIT=0 零 error；触及件告警核查＝`lan.rs:53`（cfg(test) 用导入，HEAD 既有）/`runtime.rs:132,276`（FontRuntime 可见性，既有）/`runtime.rs:3255,4357`（unused_mut MENU-EV10 既档代码，HEAD 既有）——**零新增**。
- 触及八件 rustfmt `--check` 幂等；行尾守恒＝`assemble/lan/mouse/runtime` CRLF 守恒（rustfmt 一跑翻 LF 后按守卫配方恢复并复跑确认）、`chat_area/scrollbar` LF 守恒、新件纯 LF bareCR=0。

## 移交沿留

1. **键盘臂到达链**（取证窗）：0x4006006x 族→焦点域（查找链 DAT_6fbb9d7c→9d98→9d88→9d94）下屏 11 ChatTextArea 槽 21 的到达条件；转录面在库已测。
2. **sink 注册域**（E-0277 既有沿留，本窗屏级路由承载其边界）：滚轮事件 sink（观察者注册/命中域）运行期构建面。
3. 增补六沿留 1/3/4/5 维持（`FUN_6f0abbc0` 直调方两站归属、`FUN_6f0b64b0` 屏带 4 站、`FUN_6f30c950` 静态死体候选、MaxLines 域）。
4. 滚动条内子件绘制序（R167 C-SB2-6 承载推定）维持。

## 账目

e0325.md 消费注记九（LF，插于索引行迁移节前）＋索引行迁移一行＋EVIDENCE.md E-0325 行开发 token（CRLF 行内，新列 99 字）＋TRACKS.md 台账末节索引菜单行（167→169，随让号更正提交改号）＋台账 R169 节（LF 追加）＋本任务记录。提交走 `scripts/window_stage.py commit` 仅本窗文件。

> 勘误注记（调度令 2026-12-10）：本窗原认领台账 R168；班中 LOADCHAIN-EV2 取证窗先落 R168 节提交 df915a36（19:39:37），本窗落库 cffe6f6e（19:43:50）在后——按先落保号惯例让号改 R169（先落保号 LOADCHAIN-EV2）。改号已随 378bedec 落库（台账节头/TRACKS 行/代码注释头联动），本行为调度令补记尾部勘误注记。
