# MENU-SCROLLBTN-W 任务记录（菜单线纯消费写码窗，2026-12-10；菜单台账 R167）

## 目标

消费 E-0325 增补六（MENU-EV12 纯取证，提交 69e42b4d，R166）屏 11 `ChatScrollBar`
沿留四项清账的可落码定谳面——R165（MENU-CHAT-SCROLLBAR-W）遗留的增/减钮
`unplaced` 缺位、按钮点击 token 语义、按住自动重复、滚轮/键盘滚动臂按证据落码。

## 号位与基点

- 台账末节实读 **R166**（MENU-EV12 纯取证），本窗认领 **R167**。
- 基准身份核对（本机 testdata/WarcraftIIIFrozenThrone）：
  - `War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2` ✓
  - `Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` ✓
- 开窗时点 HEAD＝`69e42b4d`（增补六落库提交）；工作树他窗在途改动（Cargo.toml／
  bin/game_client／render/*／.zcode/plans/loadchain-*）零触碰。
- 零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 证据 ID 与查库复引（命中即引用，零重证）

- **权威面**：`docs/evidence/e0325.md` 增补六（事实⑯–㉑＋勘误候选＋沿留五条）；
  验收向量 `evidence/summaries/e0325h-scrollbar-ev.txt`（**219 PASS / 0 FAIL**，
  20,137 B，sha256 `6bff7380d31833ff70bc5b401fdf0e1baceb0f3e39c937a1aca417699f0ec111`，
  `--write`/`--check` 双跑逐字节同；探针 `evidence/parsers/probe_e0325h_scrollbar_ev.py`
  sha256 `a149a2e9…5ca9`）。
- **消费基**（R165 交付）：e0325.md 消费注记七（C-SB-1..5；`glue/textarea/scrollbar.rs`
  ＋`menuflow/lan/chat_area.rs` ＋套件 `menu_chat_scrollbar_e0325h` 6/6）。
- **查库复引**（不重证）：E-0315③（CSlider 布局槽/`FUN_6f0ab140` vt[69] 公式/拇指拖拽
  `FUN_6f0ab260`/0x40100064）；E-0169（0x40090067 注册对/域A/B 位表/谓词 `FUN_6f0be360`/
  `FUN_6f0be380`）；E-0102（0x40090064 全库普查/注册原语）；E-0104①（事件 +8=case 写回，
  单源 `glue::evtchain::fire_chain`/`window::observer::walk`）；E-0244（槽14/15/16=
  `FUN_6f0bec20/6f0bedf0/6f0bedb0`、fire 三体 `FUN_6f0be3a0/6f0be470/6f0be3e0`，产品单源
  `glue::mousehit`）；E-0322④（`[ev+0x2c]`=滚轮 delta、delta>0 上滚）；E-0333（槽表）；
  E-0325 增补三/四/五全档（ctor/apply/滚到底/子件施加/头插序机制）。
- **既有产品单源复用**（不另写第二式）：`glue::mousehit`（`CCONTROL_SLOT14_PRESS`/
  `SLOT15_CLICK`/`SLOT16_DRAG`、`FN_FIRE_CLICK`/`FN_NOTIFY_RELEASE`/`FN_DRAG_EVENT`、
  `EVENT_CLICK`/`EVENT_RELEASE_NOTIFY`/`EVENT_DRAG`）；`glue::evtchain::targets::FAMILY_ROUTER`
  （＝注册原语 `FUN_6f0bf020` 同址）；`glue::widgets::SliderState::thumb_offset`（拇指公式）。

## 证据契约（站址/输入/预期值机械摘自 e0325h 摘要与增补六正文）

### C-SB2-1 滚动条态扩展（㉑＋B4–B6）

`ScrollBarState`（`+0x20c` 子帧布局对象）增字段，全部站址/位型机械钉：

| 字段 | 原版槽 | ctor/屏 11 终态 | 证据行 |
|---|---|---|---|
| `axis: u32` | `+0x1e4` 轴门（0=水平/≠0=垂直） | 1（CTextArea ctor 直写，站 0x6f0b582c） | I9／C3 |
| `step_size: f32` | `+0x1f8` step_size（E-0315③） | **1.0f 直写站 0x6f0b58ae**（CSlider ctor 缺省 `0x3c23d70a`=0.01f） | I16／I4 |
| `repeat_accum: f32` | `+0x204` 重复累计 | 0 | B4 |
| `repeat_threshold: f32` | `+0x208` 重复门限 | `0x3e000000`=0.125f | B5 |
| `armed: bool` | `+0x20c` 武装旗 | 0（false） | B6 |

CScrollBar ctor（`FUN_6f0ab630`）终态＝CSlider ctor 缺省（axis 0／step 0.01f／lower 0
[I2]／upper 1.0f [I3]）＋B4–B6 三槽；CTextArea ctor 滚动条段
`[0x6f0b5815,0x6f0b58e6)` 终态＝axis 1＋定位站＋拇指＋宽 0.03 [I12]＋lower 0 [I13]＋
upper 1.0 [I14]＋`SetPosition(1.0,1)`→pos 1.0 [I15]＋step 1.0 [I16]＋旗 0x200＋双注册
[I18/I19]＋隐藏 [I20]。产品 `ScrollBarState::new()`＝后者（内嵌滚动条 ctor 终态，既有
口径不变）。

### C-SB2-2 增/减钮定位（⑯；C1–C13；V1/V2）

- 定位站 `FUN_6f0abbc0` `[0x6f0abbc0,0x6f0abc87)`：先清两钮锚（`FUN_6f0bcb50`×2，旗 1，
  C1/C2）→轴门 `cmp [+0x1e4],0`（C3）→每钮一次 `FUN_6f0bd8a0` SetPoint（C9），
  **偏移恒 (0,0)**、相对帧＝滚动条自身布局 `[edi+0xb4]`：
  - 垂直（≠0）：钮 A/inc `SetPoint(1 TOP←滚动条 1 TOP, 0, 0, 1)`（C7）；
    钮 B/dec `SetPoint(7 BOTTOM←7 BOTTOM, 0, 0, 1)`（C8）。
  - 水平（0）：钮 A `SetPoint(5 RIGHT←5 RIGHT, 0, 0, 1)`（C4/C5）；
    钮 B `SetPoint(3 LEFT←3 LEFT, 0, 0, 1)`（C6）。
- 重跑触发三态：ctor 尾站（0x6f0ab7cc，B26）／apply[13] 轴写回
  `[+0x1e4]←[def+0x1c0]` 后（0x6f093dd7，D5/D6）／轴 setter `FUN_6f0954c0`
  （`[+0x1e4]←arg`→定位站→slot66，0x6f0954cf，C10–C12）；全库直调恰 6（C13）。
- **slot66（`vt+0x108`）CScrollBar=CSlider=`FUN_6f0ab550` 共享＝只重排拇指**（A10）——
  值变化/滚动不触碰两钮；两钮几何只随定位站三态变化。
- 锚点 id：TOP=1、LEFT=3、RIGHT=5、BOTTOM=7；点锚＝点中心对齐（拇指 BOTTOM 锚同制，
  e0325f/R165 既档承载）。
- 几何承载（UI y-up `{c0,c1,c2,c3}`）：垂直 inc＝顶带 `{c0=c2−h, c2=c2, x=滚动条中心
  ±w/2}`；垂直 dec＝底带 `{c0=c0, c2=c0+h, x 同}`；水平 inc＝右带 `{c3=c3, c1=c3−w,
  y=中心±h/2}`；水平 dec＝左带 `{c1=c1, c3=c1+w, y 同}`。

### C-SB2-3 点击 token 语义（⑰⑱；B11/B13–B17/B21–B25；E 节；G1–G14；V3/V6）

- token 族：**inc=0x40110064**（值+step）、**dec=0x40110065**（值−step）、
  **0x40110066**（撤武装/释放通知共用，两钮同 token）。token 只经注册链进入事件域、
  fire 侧零写站（J8–J10：imm 0x40110064/65 各恰 2 站＝ctor 注册＋slot3 比较、
  0x40110066 恰 3 站）；观察者收到前按桶表项 token 写回 `[事件+8]`（E-0104①，
  单源 `glue::evtchain::fire_chain`/`window::observer::walk`）。
- 注册（每钮三件）：`FUN_6f0bf020(0x40110064/65, this, 1)`（桶 0x40090064，E1/E2）＋
  `FUN_6f0bf100(0x40110066, this, 1)`（桶 0x40090065，E3–E5）＋
  `FUN_6f0bf290(0, this, 1)`（桶 0x4009006b，E9/E10）；每钮域B |= 2|4|0x80
  （B13–B15/B25 同形）。
- 相位门控（域B=2|4|0x80 ⇒ 单击＝恰好一步）：槽14 `FUN_6f0bec20` 域B bit1(mask 2)
  置位→按下即 fire 0x40090064（F2–F4）；槽15 `FUN_6f0bedf0` 域B bit2(mask 4)→释放
  fire 0x40090065＝0x40110066 通知（F8/F9）、域B bit1 非置才走常规释放点击（F11）
  ⇒两钮释放路径不发 0x40090064；槽16 拖跟 `FUN_6f0bedb0`→0x40090067（F14）。
- 接收站 slot3 `FUN_6f0aba60` 分派 `[事件+8]`（G1–G14）：
  - `0x40110064`→`SetPosition([+0x1f4]+[+0x1f8], notify=1)`＋武装 `FUN_6f0abd00`；
  - `0x40110065`→`SetPosition(−step, 1)`＋武装；
  - 事件号 0→自身 `vt+0x4c`（槽19 基座 `FUN_6f0beea0`→`FUN_6f0be530` 0x4009006b
    转发，G4/G5/E18/E22）；
  - `0x40110066`→`FUN_6f0ab860` 撤武装（G14）；
  - default→尾跳 `FUN_6f0ab260` 拇指拖拽（G7，E-0315③ 既档）。
- 键盘伴生：钮 ctor 自注册 `vt+8(0x40060064, 0x40060064)`（B29）→钮 slot3
  `FUN_6f0aac60` 键 0x20 Space/0x201 Enter 或 0x40090069→槽59→fire 0x40090064
  （F16–F18）＝键盘 Space/Enter 也能步进。

### C-SB2-4 按住自动重复（⑱；G15–G32；V4）

- 武装 `FUN_6f0abd00`：`[+0x20c]=1`＋`[+0x204]=0`（G15/G16；直调恰 2＝slot3 两臂，
  F20）。
- 重复体 `FUN_6f0abd20(dt)`：`armed==0` 早退（G17）→`acc=[+0x204]+dt`（G18）→
  `acc≤[+0x208](0.125f)` 存储早退（G19/G20）→否则 `acc−=0.125` 存储（G21）→方向判
  `FUN_6f0be360([+0x1fc], 4)`（域A bit2=pressed，槽14 所置；G22–G24）：钮 A 按住→
  值+step（G25），否则值−step（G26）→`SetPosition(new, notify=1)`（G27）。
- 泵＝slot11（`vt+0x2c`）`FUN_6f0abb20`：基座更新门 `FUN_6f0a3680`（e0325f 既档）为真
  →每帧 `FUN_6f0abd20(dt)`（G30–G32）——按住≥0.125s 后每 0.125s 一步。
- 撤武装 `FUN_6f0ab860`：`FUN_6f0abd20(this, 0.0)`＋`[+0x20c]=0`（G28/G29；直调恰 2
  ＝slot11＋自身，F19）——tick(0.0) 恒不过门（acc≤threshold 早退），撤武装不触发步进。

### C-SB2-5 滚轮与键盘滚动臂（⑲⑳；H1–H35；V5）

- CTextArea slot3 `FUN_6f0b6000` 头 `[0x6f0b6000,0x6f0b6041)`：`edx=[事件+8]`（H1）；
  非零 `==0x40100064`→`[+0x220]=1` 重填标（H3/H4）；零（滚轮/转发）→`[事件+0x2c]`
  delta（H5，E-0322④ 语义）`<0`→`FUN_6f0b6430`、`≥0`→`FUN_6f0b6460`（H6/H7）。
- `FUN_6f0b6430` `[0x6f0b6430,0x6f0b6454)`：目标 `[this+0x20c]`→`SetPosition(
  [+0x1f4]−[+0x1f8], 1)`＝下滚一行（H8–H12）；`FUN_6f0b6460` 对称 +step（H13–H15）。
  聊天滚动条 step=1.0 ⇒ 一步一行（I16）。
- 滚轮两路同一臂：滚轮悬停滚动条→自身 slot3 事件 0→`vt+0x4c` 转发（含 `+0x2c` 域，
  E16）→CTextArea token=0 收（ctor `FUN_6f0bf290(0, ta, 1)`，I19）→同一滚轮臂。
- 键盘臂 `FUN_6f0b6070`（slot3 邻带独立体）：键码 `[事件+0x10]−0x205` 跳表
  `0x6f0b60e4` 九项（H24–H35）：`0x205`↑→+step 上滚一行、`0x207`↓→−step 下滚一行、
  `0x20a` Home→位=上限（顶/最旧）、`0x20b` End→位=下限（底/最新）、`0x20c` PgUp→
  位+行框数、`0x20d` PgDn→位−行框数、`0x206/0x208/0x209`→ret 0；滚动交互小体
  `FUN_6f0b63b0`（位−行框数）／`FUN_6f0b63f0`（位+行框数）／`FUN_6f0b6490`（位=下限）
  ／`FUN_6f0b64b0`（位=上限）皆尾调 `SetPosition(…, notify=1)`（增补四事实⑤＋H16–H19）。

### C-SB2-6 发射侧布点（⑯ 消费；R165 C-SB-5 承续）

- `emit_chat_scrollbar_parts` 增/减钮矩形＝C-SB2-2 定位核（轴取运行期
  `ScrollBarState::axis`；钮宽/高自 FDF 件节点读，零写死）；**R165 `unplaced` 缺位面
  撤销**（⑯ 定谳闭合：`ScrollBarParts::unplaced_buttons()` 退役）。
- 发射序＝背板（9 quad）→dec→inc→拇指（拇指最后＝置顶）。**此序为承载推定**：
  头插序机制（R165 C-SB-5「后建先画」）＋滚动条内子件 ctor 创建序拇指→inc→dec
  （B9/B19：CSlider ctor 先建拇指、CScrollBar ctor 后建两钮）⇒ 后建先画、拇指最后；
  **滚动条内子件绘制序原版未逐证**——登记注记（见沿留 6）。
- 显隐门不变：`+0x20c` 隐藏（短历史）＝子件零发射；按钮随滚动条同显隐。

## 实现范围

- `crates/war3/src/glue/textarea/anchors.rs`：增补六锚段（站址/槽位/锚点 id/token 族/
  位掩码/键码基）。
- `crates/war3/src/glue/textarea.rs`：`ScrollBarState` 增五字段＋ctor 终态更新；
  `TextAreaState` 增 slot3 臂／自动重复泵／滚轮臂／键盘臂四个转录面。
- `crates/war3/src/glue/textarea/scrollbar.rs`：档头④缺位面翻面闭合；slot3 分派枚举／
  武装/撤武装/重复体算术核／两钮定位纯核。
- `crates/war3/src/menuflow/lan/chat_area.rs`：发射侧布点＋`ChatScrollBarEmit.buttons`
  替换 `unplaced`。
- `crates/war3/tests/menu_chat_scrollbar_e0325h.rs`：T1/T2 `unplaced` 断言随承载更新。
- `crates/war3/tests/menu_chat_scrollbar_ev12.rs`（新）：增补六验收向量套件。
- 登记：e0325.md 消费注记八＋EVIDENCE.md E-0325 行 token＋TRACKS.md 台账末节索引菜单行
  R166→R167＋菜单台账 R167 节＋本记录。

**零触碰**：`menuflow.rs`（E-0338 在途持有）、`render/`、`bin/game_client/`、
`Cargo.toml`（SPLAT-W5 在途持有）、e0313 域、`menu_resolution_*`、`font/markup.rs`、
`render/frameui`（仅调用）。

## 验收向量（交新套件；期望全部源自 e0325h 摘要字节钉，零运行期）

- V1 垂直（axis≠0）：inc `[+0x1fc]` `SetPoint(1 TOP←1 TOP, 0, 0, 1)`、dec `[+0x200]`
  `SetPoint(7 BOTTOM←7 BOTTOM, 0, 0, 1)`；slot66 只动拇指。
- V2 水平（axis=0）：inc `SetPoint(5 RIGHT←5 RIGHT, 0, 0, 1)`、dec `SetPoint(3 LEFT←3
  LEFT, 0, 0, 1)`。
- V3 单击：inc→`SetPosition(+step, notify=1)`＋武装；dec→−step 同武装；通知
  0x40100064→CTextArea `+0x220=1`；释放 0x40110066→撤武装。
- V4 按住：泵每帧 `repeat_tick(dt)`，`+0x204` 累计过 0.125f 减门限重发 ±step（方向＝
  钮 A 域A bit2 仍按住?+−）；释放 tick(0.0)＋撤武装（不过门不步进）。
- V5 滚轮（事件号 0，`+0x2c` delta）：delta<0→−step 下滚一行；delta≥0→+step 上滚；
  键盘 0x205/0x207/0x20a/0x20b/0x20c/0x20d 六臂＋0x206/0x208/0x209 no-op。
- V6 相位：两钮域B=2|4|0x80→按下即 fire（bit1）、释放只 fire 0x40090065（bit2）。
- V7（语料）：屏 11 真档发射含两钮——px 矩形 inc `[460.5, 453.125, 475.5, 468.125]`、
  dec `[460.5, 532.5, 475.5, 547.5]`（宿主矩形 `[459.75, 453.125, 476.25, 547.5]`、
  钮 15×15 px、中心 x=468）；纹理表＋DownArrow/UpArrow。

## 验证结果（实际输出；全量未跑〔多窗口令 2026-12-05〕）

执行通道＝`.local/run_test_temp.sh`（本机 `target/` 下测试二进制 CreateProcess 返回 5
既有环境注记；`cargo test --no-run` 取 exe 复制 `%TEMP%` 执行）：

| 套件 | 结果 | 备注 |
|---|---|---|
| `menu_chat_scrollbar_ev12`（新） | **7 passed; 0 failed**（3.0s）EXIT=0 | T0 摘要身份钉／T1 锚段站址钉／T2 V3·V6／T3 V4／T4 V5／T5 ㉑／T6 V7 真语料 |
| `menu_chat_scrollbar_e0325h`（更新） | **6 passed; 0 failed**（3.0s）EXIT=0 | T1 placed/T2 quad 12＋纹理表五件/T5 布点在场随承载 |
| `menu_chat_hist_e0325` | **13 passed; 0 failed**（3.0s）EXIT=0 | 同域回归（未触面零变化） |
| `menu_lan_e0325` | **8 passed; 0 failed** | 同域回归 |
| `menu_lan_subscreen_e0331` | **19 passed; 0 failed**（5.2s） | 同域回归 |
| `evidence_index_format` | **6 passed; 0 failed**（0.01s）EXIT=0 | 登记后实跑（首轮 E-0325 开发列整格 105>100 红＝按纪律裁旧段迁 e0325.md「索引行迁移」节后绿） |
| lib 过滤 `textarea`/`scrollbar`/`chat_area` | **11/11、4/4、2/2** 全绿 | `target/debug/build/war3/*/out/` 通道 |
| `cargo check -p war3 --features render,fontraster --lib --bin menu_preview` | **EXIT=0**（13.7s） | 触及件零新增告警（余警告均他域存量） |

- rustfmt：触及六件单文件二跑幂等（sha256 全等）＋行尾守恒（六件全 LF、bareLF=0；
  登记五件 EVIDENCE/TRACKS 纯 CRLF 395/78、e0325.md/台账/任务记录纯 LF）。
- 调试注记：新套件首轮三红均为测试件自身笔误（t3 实参序 `base_update` 误填 false／
  t6 段闭包空产物与 `RowSegment.bytes` 形／UI 期望两处轴序），模型面零改；一次 Git
  Bash heredoc 反斜杠半化命中既有坑（`UI\Widgets` 五处）＝独立 python 修复脚本单次
  确定性替换，脚本 `.local/fix_ev12_backslash.py` 已删。
- **原版一致性未验收**（零 War3.exe；屏上像素面归真机窗）。

## 沿留（登记不写）

1. **runtime 实时输入接线**：屏 11 鼠标命中→钮相位域→slot3 token、滚轮泵侧投递
   （`FUN_6f05a310` case 表 wheel 类臂未定位＝增补六沿留 2）——登记移交读数：转录面
   已就位（`TextAreaState::scrollbar_slot3`/`scrollbar_repeat_pump`/`wheel_scroll`/
   `keyboard_scroll`），接线归后续菜单输入窗（`menuflow/runtime.rs` 屏 11 段，非本窗
   文件域）。
2. `FUN_6f0abbc0` 直调方 `0x6f0acec7`/`0x6f0b4484` 函数身份（增补六沿留 1）。
3. `FUN_6f0b64b0` 屏带 4 站（`0x6f2b99f1/0x6f2e8517/0x6f3945f6/0x6f394659`）屏侧归属
   （沿留 3）；`FUN_6f30c950` 静态死体候选与屏 11 聊天事件生产方（沿留 4）；
   `FUN_6f0b64d0`/MaxLines 域既有沿留（沿留 5）。
4. **滚动条内子件绘制序未逐证**（C-SB2-6 承载推定＝头插序＋ctor 创建序）；拇指与两钮
   端带重叠区的置顶面按推定序承载。
5. 拇指公式用全滑条长（E-0315③/R165 既档）；按钮带与拇指行程的相削面原版无独立证据，
   不另裁。
