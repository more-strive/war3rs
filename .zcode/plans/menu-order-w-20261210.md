# MENU-ORDER-W 任务记录（菜单线纯消费小刀窗，2026-12-10，台账 R172）

## 目标

消费 E-0325 增补七（MENU-EV13，R170，086c44cb 落库）两判定落码：

1. **①子件绘制序勘正落码**：`emit_chat_scrollbar_parts` 发射序按增补七事实㉔改
   「背板→拇指→inc→dec」（原 R167 序「背板→dec→inc→拇指」作废）。
2. **②键盘臂静态不可达定谳落码面**：`keyboard_scroll` 转录面标注屏 11 静态不可达
   （增补七事实㉒㉓）——产品注释/文档口径承载，代码保留不删（不拆不接），相关
   runtime 注记同步。

## 号位与基点

- 台账末节实读 R170（MENU-EV13）；任务书提示 PKG-W13 认领 R171 在途未落（开窗时点
  台账工作树实读干净、无 R171 落痕）——本窗取 **R172**，号位行注明与 R170/R171 错开；
  班中 R171 先落库（`448287c5`，PKG-W13 出包窗，20:41:54）⇒ 实落时序恰成
  R170→R171→R172 顺号无跳号。
- 开窗 HEAD 实读 `086c44cb`（增补七落库）；班中 `448287c5`（R171）与 `e0b0e80a`
  （SPLAT-STRIP-EV2，他窗，20:47:49）先落库——均不触本窗文件面，提交前按窗实读复核
  （提交时点 HEAD=`e0b0e80a`，本窗 `80fed62d` 落于 20:54:40）。
- 基准身份核对：`testdata/WarcraftIIIFrozenThrone/War3.exe` sha256 `487622dfee2dcdb9
  94fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`Game.dll` sha256
  `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（certutil 实跑，
  与增补七 G0 机械钉逐字一致）。
- 零 REA job、零新 E-ID、零 `War3.exe` 启动/attach、零运行期探针、零视觉判读。

## 证据契约（查库命中即引；判定与证据站址）

- 权威面＝`docs/evidence/e0325.md` 增补七（事实㉒–㉕）；摘要
  `evidence/summaries/e0325i-kbdraw-ev.txt` **140 PASS / 0 FAIL**（sha256
  `fbbbb4fbd96c4fdc20130fe429933413d9b8300146b1e230101453abbf965382`）；探针
  `evidence/parsers/probe_e0325i_kbdraw_ev.py`（sha256 `b10f01e7…5c76b`）。
- **①序判定的证据站址**（事实㉔）：
  - 槽9 基体 `FUN_6f099210` 四类共享无覆写（K4a）＝背板（自渲染族）先于全部子件：
    自渲染族槽11/12/13 `call [vt+0x2c/0x30/0x34]`（站 0x6f099446/44d/454，D1a–D1c）
    先于子链环（环头 0x6f09946d，D1d）；
  - 挂链 `FUN_6f098390`（SetParent 尾调站 0x6f09d305，D2）：空表标记别名
    `[M+4]≡[parent+0x1c]`（0x6f09844d-5b 逐指令，D3c/d）⇒ `[+0x1c]` 恒持最旧端，
    渲染环自 `[+0x1c]` 起（D1e/f）＝绘制序＝创建序；
  - 创建序＝拇指（CSlider ctor 0x6f0ab662）→inc（0x6f0ab6c4）→dec（0x6f0ab75b）
    （D5a）；三子件 ctor 实参全 `(owner,0,0)`（D4a–D4c，z 扫描不触发）；
  - 探针机械模拟对拍 D6＝`['thumb','inc','dec']`；★判定行 D7＝背板→拇指→inc→dec。
- **②不可达判定的证据站址**（事实㉒㉓）：
  - 到达链体级：主臂 `0x6f09b5f0`（K3a–K3l）＝getter `FUN_6f099b70`（9d7c＞9d98＞
    9d94/9d88，K1）→槽50/49（四类共享 `xor eax,eax; ret` 返 0 不短路，K4h/i）→
    键码查找 `FUN_6f099b30`（K2）→目标槽21 `call [vt+0x54]`（站 0x6f09b690，K3k）；
    CTextArea 槽21＝`0x6f0b6070` 四类唯一覆写（K4b）；
  - 焦点域：焦点移交唯一写站 `FUN_6f09cca0`（K5a–K5e）＋槽43 试接 `0x6f0beed0`
    域A bit0∧域B bit7 双谓词（K6a–K6e）——**ChatTextArea 域B|=0x80 站窗
    0x6f2bcea5-b0**（slot55 `[edi+0x1fc]`＝ChatTextArea 机械对拍 K10a/b/f）⇒ 焦点
    舞步对文本区恒走改派路不自取；
  - ChatTextArea 无 TabFocus FDF 属性（增补一语料：仅 ChatEditBox 有
    `TabFocusDefault; TabFocusNext "StartGameButton"`；TABFOCUSNODE 插入恰 4 站
    K15a）⇒ Tab 链不含文本区；
  - 模态哈希/键盘捕获无静态绑定站（运行期域沿留）⇒ 方向键/HOME/END/PgUp/PgDn 恒达
    ChatEditBox（槽21 覆写 `0x6f0af7b0` 键码−2 跳表＝E-0315⑤ 族）。
- 查库另引（不重证）：E-0244③④（键盘族/槽14/15/16）、E-0335（槽位调用序）、
  E-0094①（基槽21 fire 重派发）、E-0315⑤（编辑框键族）、E-0083③（TabFocus 族
  token）、E-0061（焦点全模型）、E-0174 D7（键码门）、e0325e/h 摘要。

## 实现范围（六件）

1. `crates/war3/src/menuflow/lan/chat_area.rs`——`emit_chat_scrollbar_parts` 发射序
   重排：滑块块前移至两钮前（背板→拇指→inc→dec）；`scrollbar_button_rects_ui` 序改
   `[&parts.inc, &parts.dec]`（布点序＝inc→dec，与发射序同）；档头增补六段标注勘正
   ＋新增补七段（事实㉔ 绘制序＋事实㉒㉓ 不可达）；`ChatScrollBarEmit.buttons` 字段
   注记改 inc→dec；`chat_scrollbar_button_rects_px` 注记同步。行为面＝纯序变更
   （纹理入表序/quad 序/buttons 列表序），布点矩形与命中面几何零变化。
2. `crates/war3/src/glue/textarea/scrollbar.rs`——档头②证据锚补增补七（e0325i 摘要
   140/140＋sha256）；④沿留①绘制序闭账（事实㉔ 定谳，R165 头插序推定作废）；④沿留
   ②键盘臂改「静态不可达定谳」（事实㉒㉓ 依据＋转录面保留不拆不接）；③④两沿留改
   事实㉕ 已闭态（宿主函数身份/屏带归属，宿主类名与逐屏语义沿留）。
3. `crates/war3/src/glue/textarea.rs`——`keyboard_scroll` 文档注增补七静态不可达
   定谳段（站址＋依据＋转录面保留边界＝he/BN 域 textarea 或未来证据推翻时按本链
   接线）；档头④2 注记同步（键盘臂不可达＋runtime 接线已落码态）。
4. `crates/war3/tests/menu_chat_scrollbar_e0325h.rs`——t2 纹理表序断言改
   「背板背景→边框→滑块→inc→dec」＋quad 索引断言改（quad[9]=拇指 tex2、quad[10]=inc
   tex3、quad[11]=dec tex4 末件）＋buttons 序断言改 [Inc,Dec]；t3 滑块 px 断言改按
   拇指矩形同值寻件（序无关，原 `quads.last()` 推定序失效）。
5. `crates/war3/tests/menu_chat_scrollbar_ev12.rs`——T6 布点序断言改（buttons[0]=inc
   want_inc_ui、buttons[1]=dec want_dec_ui）＋quad[9]=拇指/quad[10]=inc/quad[11]=dec
   末件＋纹理表五件序改；T4 横幅补屏 11 静态不可达注记（键盘臂＝纯转录面验收保留）。
6. `crates/war3/tests/menu_input_scrollbar_e0325.rs`——T2/T2 头注两处序注记改
   inc→dec（增补七事实㉔）。

不触碰：`render/`（SPLAT-STRIP-EV2 frameui 两件 M＝无主遗留，本窗不触同文件＝留树）、
`world_runtime/`、`dist/`、`.local/` 出包面、`evidence/`、`menu_resolution_*`、两份
loadchain-accept 任务记录。`lan.rs` 输入接线按 kind 匹配消费（序无关）零改动；
`runtime.rs` 屏 11 段注记无序断言/无陈旧键盘注记，零改动。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- `cargo check -p war3 --features render,fontraster --lib --bin menu_preview`
  **EXIT=0**（告警 27 条全数 HEAD 既有，触及文件零新增）。
- 序断言定向三套件（`.local/run_test_temp.sh` 隔离通道，本机 target 测试件
  CreateProcess 5 既有注记）：
  - `menu_chat_scrollbar_e0325h` **6 passed; 0 failed**（t3 首跑红＝`quads.last()`
    推定序残留，按拇指矩形同值寻件修正后绿）；
  - `menu_chat_scrollbar_ev12` **7 passed; 0 failed**；
  - `menu_input_scrollbar_e0325` **4 passed; 0 failed**。
- 同域回归：`menu_chat_hist_e0325` **13/13**、`menu_lan_e0325` **8/8**、
  `menu_chatroom_teamsetup_e0321` **6/6**、`menu_lan_subscreen_e0331` **19/19**、
  `menu_lan_ingame_e0325` **5/5**。
- lib 过滤（lib 测试件 /tmp 复制通道）：`menuflow::` **102/102**、`glue::textarea`
  **11/11**、`glue::` **218/218**。
- rustfmt 六件两轮幂等（`--check` 通过）；行尾守恒：六件 index/worktree 均
  `i/lf w/lf`（纯 LF 件守 LF，零 CRLF 件触碰）。
- sentinel：`python -I scripts/window_stage.py sentinel --fix` → `clean (index ==
  HEAD tree)`。

## 未决项（移交，不猜）

1. textarea 层行帧 vs 内嵌滚动条 z 序（增补七事实㉔ 沿留 4；`runtime.rs` 屏 11 段
   层序注记按现状承载不动）。
2. 模态哈希动态绑定/焦点切换时序/E-0244 未决① 游走体（运行期域，增补七沿留 5）。
3. ChatTextArea 改派目标身份（+0x3c id 聚合域）、CSlashChatBox 虚表位三候选、
   `FUN_6f09b960` 槽位、9d88/9d94 兜底语义（增补七沿留 1/2）、TabFocusDefault
   初始激活写站（沿留 3）。
4. 键盘臂 `keyboard_scroll` 转录面按静态不可达保留——he/BN 域 textarea 或未来证据
   推翻时按本链接线（不拆不接）。
