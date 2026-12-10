# 屏 11 ChatEditBox 点击聚焦（2026-12-10）

## 目标与认领

承接预览包 R160 的屏 11 聚焦报障。开工 HEAD `e9241161`，屏 3 分辨率刀已独立提交。盘面 `lan.rs` 有标明本任务的临时诊断，另有两个分辨率窗口未跟踪测试。任务范围为屏 11 聊天编辑框的布局、鼠标焦点及生产键入验证。

## 证据契约与依赖

- 本机两份二进制 SHA-256 与基准一致。`War3.exe` `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`，`Game.dll` `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- E-0325 C5、增补三事实①及增补五事实⑮。`0x6f2bcd60` 建屏，`0x6f2bce06/0b` 经 `FUN_6f09ef40` 查名建 `ChatEditBox`，`0x6f2bce17` 写 `+0x200`，`0x6f2bce80/90/a0` 绑定 Enter case 5、ESC case 4、字节帽 `0xfe`。非空文本走 `0x6f2dc3e0`，清框并回显 `|CFFFED312%s:|R %s`。字体由槽 55 同一次 face 解析供两框，字号键分别为 `ChatroomChatEditBox=0.015`、`ChatroomTextArea=0.011`。复用 `e0325e-chatroom-textarea.txt`、`e0325g-chatwrap-ev.txt` 及其静态探针。
- E-0331 Q7/C4，`e0331-mapinfo-layout-stmts.txt`。`GameChatroom` 是两个聊天帧的屏根。`TeamSetup`、`MapInfoPane`、`AdvancedOptionsDisplay` 另建子屏，经 `FUN_6f0bd750` 填各自容器，命中与绘制都取同一客户区宿主。
- E-0244 ④与 E-0315 ⑤/C5。`CSlashChatBox` 槽 14 `0x6f0afa70` 先调用基座 `FUN_6f0bec20`，接受才调用 `FUN_6f0b0260(1)` 并记录坐标。槽 15 走同钮抬起，`0x6f0af3b0` 和 `0x6f0af7b0` 分别接字符与编辑键。复读 `e108d-popupedit-yqlf`、`e0169c-callers-zb6n`、`ev-p1-mousehit-d-walker-2dal`、`ev-p1-mousehit-e-routers-psxp` 的 `content[].text` JSON → `normalized_result`。
- 覆盖按 `War3.mpq → War3x.mpq → War3xLocal.mpq → War3Patch.mpq` 后档胜。用在库 `probe_e0334_menu_text_fonts_emu.read_any` / `probe_e0325e_chatroom_textarea` 复核胜出资源。`War3xLocal.mpq` SHA-256 `973f32a69d4f4587eb386b85cf4a672be2e86e78e06307a4023b9d695094f86e`。`UI\FrameDef\Glue\GameChatroom.fdf` 为 3520 B，SHA-256 `7e804da84514766625f0f36898dedf21e30ed899a793907a208d3e465521a3fd`。同目录 `StandardTemplates.fdf` 为 42243 B，SHA-256 `5abcba7ab502e5bb5f703eb6e6428aa557f675a4e626049b56fbf256c0c3d73a`。
- `GameChatroom` 根用 `SetAllPoints`。`ChatTextArea` 左上锚屏根 `(+0.014375, −0.453125)`，高 `0.094375`。`ChatEditBox` 类型 `SLASHCHATBOX`，宽 `0.469375`，左上锚文本区左下 `(−0.003125, +0.000625)`。`WITHCHILDREN StandardEditBoxTemplate` 继承高 `0.04`、`EditBorderSize 0.009`、白光标及 `StandardEditBoxBackdrop`。焦点字段为 `TabFocusDefault`、`TabFocusNext "StartGameButton"`。现有求解器的 X 定标为 `W/0.8`，Y 定标为 `H/0.6`，Y 转左上原点的客户区物理像素。

## 验收输入与预期

- 重放 R160 的框外代表点 `(191,336)`，结构化记录原始事件、视口钳制、根帧、绘制背板范围、命中矩形和焦点。再从生产绘制矩形选框内点，普通鼠标移入、左键按下及抬起应获得并保留焦点，不触发普通按钮。8:6 及不等比视口分别核对原始 FDF 推导矩形。
- 经窗口共用键入路由输入 `gl hfx`、退格及 Enter。断言文本 `gl hf`、屏 11 case 5、发送后清框及带发送者的回显。框外点击后键入不改变编辑内容。框内按下应与同钮抬起配对，框外点击仍走原有路由。

## 未决与边界

原版运行期一致性仍待独立验收。槽 14/15 对插入位置和选区的精确映射沿留编辑器输入域，现有点击定位到文本末尾。屏 3 见 `menu-resolution-popup-e0337-w.md`，聊天断行见 `menu-chatwrap-w-20261210.md`，`ChatScrollBar` 交 E-0325 增补五事实⑬的消费窗，`TeamSetup` 见 `menu-chatroom-teamsetup-20261208.md`，联网传输见 `lan-net-e0325-20261203.md`。

## 首个分歧与实现范围

- 当前源码基线从屏 2 的鼠标入口经 8、9 到 11。`feed_move` 使用客户区物理像素，经视口钳制后直接供命中。`GameChatroom` 的根覆盖宿主全域。背板边框绘制指令的外包矩形、鼠标布局表中 `ChatEditBox` 的矩形及 FDF 独立推导三者一致。800×600 按分轴约 `(1000,1000)`，矩形 `[11.25,546.875,480.625,586.875]`。1280×720 按 `(1600,1200)`，矩形 `[18,656.25,769,704.25]`。依次记录 `(191,336)` 失焦、`(245,566)` 获焦、`(305,403)` 失焦、`(393,680)` 获焦。
- R160 的五点扫带在框外，故在坐标与帧矩形交会时即分歧。R160 二进制实跑也确认 `(193,336)` 未发送，框内 `(245,566)` 能输入并发送，但报一次 `release-without-press`。源码基线同样重现，两档均各报一次，扩展回归仅因该断言失败。
- 屏 11 汇合重复的编辑框命中代码，沿用现有可见布局矩形及宿主。框内左键按下聚焦并记下归属，左键抬起由编辑框接收并按槽 15 重启光标闪烁。客户区失焦、开房和加入时清理待抬起状态。保留结构化 `CHAT-EDIT-PRESS` / `CHAT-EDIT-RELEASE`，日志省略用户输入内容。`window.rs` 只调整原有键入函数可见性，供同路回归调用。

## 实跑结果

- 静态复核 `probe_e0325e_chatroom_textarea.py --check` 98 PASS、0 FAIL、0 SKIP，增补五 `probe_e0325g_chatwrap_ev.py --check` 输出 `CHECK OK`。从四份在库 REA 原始输出读出七条非空伪代码，摘录在 `.local/chat-focus-e0325-w/rea-readout.log`。
- R160 预览包 SHA-256 `5a841be2df671c6a191f2d56ff2a05e43e36630336212fb0654af31042e315ec`，新构建自产预览 SHA-256 `c5e918c08181a4c0aca9f1798c9807562bd0b3e5e0ed3a1312b07c28e8dcafd2`。窗口驱动向两者投递 Windows 鼠标及键入事件。驱动首档客户区坐标 `400×300` 映射到产品 `800×600`，例如投递 `(96,168)` 后收到 `(193,336)`，投递 `(122,283)` 后收到 `(245,566)`。拉伸后客户区 `640×360` 对应产品实读 `1280×721`，投递 `(152,202)` 收到 `(305,404)`，投递 `(196,340)` 收到 `(393,680)`，焦点和矩形均符合当时宿主。修订版回显 `ab`、`cd` 两条，框外测试串未发送，孤立抬起 0 次。两次预览退出码均 0。驱动与日志见 `.local/chat-focus-e0325-w/{drive_events.py,r160-driver.log,r160-events.log,fixed-driver.log,fixed-events.log}`。
- 生产路由回归 `e2e_t5_chatroom_chat_echo_start_and_escape` 1/1。两档点击均核对焦点、光标及绘制背板，窗口键入路由收到 `gl hfx` 后退格至 `gl hf`，捕获 `Dispatched { screen: 11, case: 5 }`，输入框清空且历史出现格式化回显。见 `baseline-test.log` 和 `production-final.log`。
- `cargo check -p war3 --features render,fontraster,win32 --lib --bin menu_preview` EXIT=0。相同特性的 `menu_lan_e0325` 8/8、`menu_lan_subscreen_e0331` 19/19、`menu_chat_hist_e0325` 13/13、`evidence_index_format` 6/6。见 `.local/chat-focus-e0325-w/{check-final,regressions-final}.log`。
- 全量未跑（多窗口令）。零新 REA job、零 `War3.exe` 启动或 attach、零视觉模型和 OCR。验证对象为 R160 原包、当前源码构建的自产预览及定向回归。
