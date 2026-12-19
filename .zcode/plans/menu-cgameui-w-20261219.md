# MENU-CGAMEUI-W 任务记录（2026-12-19）＝glue 台账消费落码刀：CGameUI [0x180] 电影场景模式域机（E-0246 批 v 可写刀）

窗口：ZCode 派工体系窗（非 Codex）·glue 线写码窗·轮询调度派出·模型 GLM-5.3-Flash。
任务书基点：HEAD=97d53f408（MENU-CALLHOST-EV 落库 R491 后）。台账取号 **R492**（menu-parity-ledger.md）。

## 1 目标

消费 tr-glue 可写刀「CGameUI [0x180] 电影场景模式域机（E-0246 批 v 新挂〔未消费〕）」＝glue 域纯状态机＋契约套件；
按证据钉值建验收向量，逐条可对拍 `evidence/parsers/probe_e246v_runaway_ev.py` S2b／`probe_e246w_armhosts_ev.py` S1b／
`probe_e246s_naming_ev.py` S3-乙 断言。

**范围外不取**：A 段 CGameState 查询族与 SEH 面（FUN_6f351690 真体 215 条行为）；第二把写码刀
「CGameUI vt[3] 键事件分发 33 臂宿主全谱模型层（E-0246 批 w 新挂〔未消费〕）」——留待本窗收班后的下一窗。

## 2 开工对账（2026-12-19 实跑）

- `git fetch` 后 HEAD==origin/main==97d53f408，零前移。盘面仅 `?? evidence/parsers/probe_render_sdbhost16_ev.py`
  （RENDER-SDBHOST11-EV 窗在途件）＝零触碰零卷入。
- tr-glue 可写刀行（`docs/tracks/tr-glue.md` L7）现文仍标「E-0246 批 v 新挂〔未消费〕」＝**零被消费**；
  `docs/evidence/e0246.md` 批 v 节无消费注记；`git grep` 代码内 0x6f351980／0x6f351a01／0x6f351a05 零命中＝id30 桩面未落码。
- 台账末节现读 **R491**（`.zcode/plans/menu-parity-ledger.md` 202 个 `## R\d+` 节·最大占用号 491·纯 LF 尾带 LF）；
  R492 仅在 R491 节「沿留移交（R492 起…」句内出现，非节头＝取 **R492** 零撞号（battle 台账 R492＝62b6c9837 属对局线另一本）。
- 任务记录件名 `.zcode/plans/menu-cgameui-w-20261219.md` 零在档。
- Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（套件身份门实跑）。
- 行尾判形（`git ls-files --eol`）：menu 台账 i/lf w/lf；e0246.md i/lf w/lf；tr-glue.md i/lf w/lf；
  docs/EVIDENCE.md i/mixed w/mixed（逐行保留原行尾·单行字节级替换）；docs/CONVENTIONS.md i/lf w/lf。

## 3 证据 ID 与资源／REA 依赖

零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。消费面全为在档证据：

| 证据 | 节／断言 | 摘要件（file sha256·LF 归一） |
|---|---|---|
| E-0246 批 v | 事实② FUN_6f351690 this 归属机器闭＝CGameUI vt[3] 分发体 id0 臂；S2 分发体 P1 176 条＋跳表 33 项 | `evidence/summaries/e246v-runaway.txt` d39a5383319b9999b59ff3cae9e7bd294d23250e74b4702c7327a13c4c5e8c79 |
| E-0246 批 w | 事实①＋S1b：id0x1e 处理桩 0x6f351980 独立体 16 条（sha 7b447b13…1636）＋三站归属精化（勘正②） | `evidence/summaries/e246w-armhosts.txt` d9c58949a584c5408c7f1c577db175f8fe8f690414cecbb17364a52cc4eb7594 |
| E-0246 批 x | 事实④ id30 桩域机语义＝[CGameUI+0x180] 值域全谱 {1,2,3,4} | `evidence/summaries/e246x-hotkeychain.txt` 60d64702a367eff94c14a828a52126103f21cc2b8e5d4c55d6b1f1527c06b3cb |
| E-0246 批 t | 事实⑤ [CGameUI+0x180]／[+0x3f4]／[+0x400]／[+0x28c] 四字节域 | `evidence/summaries/e246t-domains.txt` f61599dfa2f2f702d2f14404360414e5983a176174f2180044a09393a883da7c |
| E-0246 批 u | 事实③ 三件 [+0x180] 写站宿主 own-body（FUN_6f356480 四写站 SEQ 262 条） | `evidence/summaries/e246u-callees.txt` 3e4423ef314e161d3a6de1864b195d10ac5cd0f7ac2234ac6be3acc3da2bc46f |
| E-0246 批 s | 事实③乙 FUN_6f355ef0＝SetCinematicScene 后端（61 条·[CGameUI+0x180]∈{1,3} 模式门双通道） | `evidence/summaries/e246s-naming.txt` f11cc378e36d64519776c4efca5ec01cade1fde7ebadacd9d492dc5f539e40ae |
| E-0328（join） | ShowInterface 值域 {1=fadeout,2=fadein,3=hidden,4=shown}（`world_runtime::misc_ui_flow::INTERFACE_*` 既有单源） | — |
| E-0333（join） | `game_hud::portrait::busy::load_trigger`＝0x6f355ef0 既有模型（[0x180]∈{1,3} ⇒ BranchLoad） | — |
| E-0193（join） | `[CGameUI+0x400]`＝slot 0x100 'CinematicPanel'（`hudframes::cgameui::CGAMEUI_CTOR_FRAMES`／`CGAMEUI_CTOR_HIDE`） | — |
| E-0177（join） | 帧显隐极性 `vt+0xd4`（槽53）=显、`vt+0xd0`（槽52）=隐 | — |

## 4 证据契约（写码前定稿）

- **EC1 进入链**：CGameUI 主 vt `0x6f98c3ec` vt[3]＝`0x6f3519c0`（事件分发体）；分发体 `mov edx,[ebp+8]`（事件指针）→`mov eax,[edx+8]`（事件 id）
  →`cmp eax,0x10065/ja`→`cmp eax,0x10064/jae`→`cmp eax,0x20/ja`→`jmp [eax*4+0x6f351bec]`（33 项跳表）；id 0x1e→tbl[30]＝`0x6f351a01`
  →臂 `mov [ebp+8],edx; pop ebp; jmp 0x6f351980`（E9 站 `0x6f351a05`）；入臂前 44 条零 ECX 写＝**ECX=this=CGameUI 全程保持**；
  全 .text E9→0x6f351980 恰 1 站、E8→恰 0。〔批 v S2／批 w S1〕
- **EC2 id30 桩** `0x6f351980` [0x6f351980,0x6f3519ba) 16 条·体 sha256 7b447b13ba288ed0f473779f74492cb73d59fa037103f537230dd318937a1636·ret 4@`0x6f3519b7`·垫 6cc：
  `xor eax,eax`／`cmp [ecx+0x180],2`（站 0x6f351982）／`push esi`／`mov esi,[ecx+0x400]`（站 0x6f35198a）／`sete al`／`add eax,3`／
  `mov dl,[esi+0xac]`／`mov [ecx+0x180],eax`（站 0x6f35199c）／`cmp dl,0xff`／`jae 0x6f3519b1`／`mov eax,[esi]`／`mov ecx,esi`／
  `call [eax+0xd0]`（站 0x6f3519ab）／`mov eax,1`／`pop esi`／`ret 4`。
  语义（指令级）：`new = (mode == 2) + 3`——**态 2 → 4，否则 → 3**（`sete al`＝相等置 1；任务书只写「eax∈{3,4}」，映射由指令语义定）；
  写回**先于**门与虚调；`dl`＝`[CGameUI+0x400]` 帧对象 `+0xac` 字节；`dl != 0xff`（`jae` 无符号）→ 对 `[CGameUI+0x400]` 调 `vt+0xd0`
  （槽52＝隐·E-0177 极性）；两支恒返 1；`ret 4` 清 1 栈参（臂 `mov [ebp+8],edx` 回写的正是事件指针原值）。〔批 w S1b〕
- **EC3 宿主归属精化（批 w 勘正②）**：`[ecx+0x180]`／`[ecx+0x400]` 三站 0x6f351982/98a/99c 属 **id0x1e 处理桩**，不在 FUN_6f351690 真体
  [0x6f351690,0x6f351974)（215 条·sha a87be4df…b3e7·尾垫 12cc）；真体零 `[+0x180]` 访问；CGameUI 域归属与 ECX=this 不变。
- **EC4 值域（单域双名对账）**：`[CGameUI+0x180]`＝E-0246 批 t⑤/x④「电影场景模式状态机域」＝E-0328「界面态」`interface_state`——同一字段。
  写方全集（在档）：ctor 清零 `0x6f349ff7`→0；ShowInterface `FUN_6f356480` 四写站 `0x6f356503`→2／`0x6f3565cd`→4／`0x6f3567a3`→1／`0x6f35686a`→3；
  id30 桩 `0x6f35199c`→{3,4}。值域全谱 {1,2,3,4}＝`INTERFACE_FADEOUT=1`／`INTERFACE_FADEIN=2`／`INTERFACE_HIDDEN=3`／`INTERFACE_SHOWN=4`。
  读方全集（在档）：ShowInterface 入口补间取消门 ∈{1,2}；id30 桩 `==2`；SetCinematicScene 后端 ∈{1,3}。
- **EC5 SetCinematicScene 后端** `FUN_6f355ef0`〔0xCA/61 条·ret 0x18·caller 恰 1＝`0x6f1f48a9`∈`FUN_6f1f4860`（JASS `SetCinematicScene (IHplayercolor;SSRR)V` wrapper）〕：
  `mov eax,[esi+0x180]`（站 0x6f355ef6）→`cmp eax,1`（0x6f355efc）／`cmp eax,3`（0x6f355f01）双 `je 0x6f355f7e`＝**旁路臂**
  （`mov ecx,[esi+0x400]`（站 0x6f355f86）→`0x6f3b3370` 七栈参）；否则**常路**：arg1≠0→`mov ecx,[esi+0x3f4]`（站 0x6f355f15）→`0x6f3afd10`→
  `mov eax,[esi+0x28c]`（站 0x6f355f34）惰读偏好 0x21→`0x6f357690`（站 0x6f355f74）。通道体级归 battle HUD 域（`busy.rs` op 面）。
- **EC6 CinematicPanel 身份**：`[CGameUI+0x400]`＝slot 0x100 帧 'CinematicPanel'（ctor `0x6f34b3a5 mov ecx,0x6f98b618`／`0x6f34b3aa call 0x6f0909c0`／
  `0x6f34b3b4 mov [edi+0x400],eax`）＝批 t⑤「旁路字幕帧（ctor 写站 0x6f34b3b4＋帧创建站 0x6f34b3aa）」逐址对合；ctor 期建完即隐 `vt+0xd0`（0x6f34b3f0）。

## 5 验收向量（期望值取自证据原文·非本实现输出）

| 向量 | 输入 | 预期 | 来源 |
|---|---|---|---|
| V1 id30 转移 | mode ∈ {0,1,2,3,4,5,−1} | new ∈ {3,3,4,3,3,3,3}（仅 2→4） | EC2 `sete al; add eax,3` |
| V2 门 | byte[+0xac] ∈ {00,01,7f,80,fe,ff} | applied ＝ byte≠0xff | EC2 `cmp dl,0xff; jae` |
| V3 序 | 任意 | journal＝[ModeWrite{old,new}]→（门过）[PanelVtD0]；ret 恒 1 | EC2 指令序 |
| V4 通道 | mode ∈ 0..=5 | Bypass ⟺ mode∈{1,3} | EC5 |
| V5 进入 | id ∈ {0,0x1d,0x1e,0x1f,0x20,0x21,0x10064} | 恰 id==0x1e 且 ≤0x20 | EC1 |
| V6 等价 | — | `busy::load_trigger` 首 op＝BranchLoad ⟺ V4 Bypass；`CinematicUiState::show_interface` 四组合＝EC4 四写站值 | 既有产品面对拍 |
| V7 二进制钉 | Game.dll | 三站字节 `83b98001000002`／`8bb100040000`／`898180010000`·桩体 sha·12cc/6cc 垫·臂字节·tbl[30]·vt[3] | 批 w S1b／批 v S2 |

## 6 实现范围

- 新 `crates/war3/src/glue/gameui/cine_state.rs`（`glue::gameui::cine_state`＝CGameUI 界面态域机纯状态机：targets 锚／domain 偏移／
  id30 臂 op journal／SetCinematicScene 通道门／进入链判据）；`glue/gameui.rs` 仅加 `pub mod cine_state;`＋头注一行。
- 新 `crates/war3/tests/gameui_cine_state_e0246v.rs`（契约套件）。
- 账目四档：`docs/evidence/e0246.md` 消费注记·批 v 落码／台账 R492 节／`docs/tracks/tr-glue.md` 可写刀行翻「落码待验」＋置顶前沿行／
  `docs/EVIDENCE.md` E-0246 开发行。

### 写码窗留痕（先查再写·公共项目录与既有实现对账）

- 查 `docs/CONVENTIONS.md` §1：无命中公共原语（本刀零浮点/MPQ/布局/控件状态面）；§2 骨架照「文件头 `//!` 四段式」＋「显式拒绝面」；
  §3 测试件模板照 `tests/battle_hud_e0333h.rs`（摘要 LF 归一 sha256 身份钉＋探针 SEQ 列表文本机械解析）与 `tests/hudframes_cgameui_e0193.rs`
  （`war3::pe::PeImage` Game.dll 字节锚·`tests/common::sha256`）。
- **复用单源（const join）**：值域四态＝`crate::world_runtime::misc_ui_flow::{INTERFACE_FADEIN,INTERFACE_HIDDEN,INTERFACE_SHOWN}`
  （E-0328 既有正身·不复制）；vt 基／分发体 VA＝`crate::cmd_observer::va::{CGAMEUI_VTABLE,FN_KEY_DISPATCHER}`。
  依赖向核：`world_runtime→glue` 0 引用、`cmd_observer→glue` 0 引用＝新增 `glue→world_runtime`／`glue→cmd_observer` 无环；
  **不**在模块内引用 `game_hud`（`game_hud→glue` 14 引用＝会成环）——`game_hud::cine_gate::FRAME_SLOT_400`／`portrait::busy::CGAMEUI_*`
  的等价关系改在契约套件里机械钉死。
- **需独立实现的证据差异**：id30 桩 16 条（0x6f351980）全 crates 零在档（`git grep 351980/351a01/351a05` 零命中）＝新面；
  `game_hud::portrait::busy::load_trigger` 只以 op 面（BranchLoad/ShellTail）承载 0x6f355ef0，无「通道」纯谓词，也无 id30 转移。
- **范围外候选（不抽不改·记供归属窗）**：①`game_hud/portrait/busy.rs::load_trigger` 内联门 `ui.mode == 1 || ui.mode == 3` 与本刀
  `cine_state::set_cinematic_scene_channel` 等价（契约套件对拍）——battle HUD 归属窗可改为 const join 消费；②`glue/gameui.rs::DOMAINS`
  （15 域表）未收 `+0x180`——入表会动 `tests/gameui_e0165.rs` 的 15 项钉值清单（E-0165 域窗件）＝不在本刀动。

## 7 未决项／UNPROVEN（不猜·登记面）

- **U1 id30 事件源语义未证**：事件 id 0x1e 的注册方与触发条件在档未定（批 w 沿留④「id30 桩业务语义名」）。**观察（候选·不升格）**：
  批 u SEQ_6f356480 两 fade 支各有一处 `push 0x1e; push esi; push ecx; …; push [esi+0x400]; call {0x6f3225f0|0x6f3222b0}`——以 esi=CGameUI
  为观察者对帧 [+0x400] 注册的 0x1e 号补间事件，与 id30 桩「态 2→4／其余→3」的补间完成语义同向；注册原语 0x6f3225f0/0x6f3222b0 own-body 未逐句＝不落行为。
- **U2** CinematicPanel `+0xac` 字节字段语义与 `FUN_6f09ca50(帧,a,b)` 写面未证（批 u ④ 未列该体）。
- **U3** id0 臂宿主 FUN_6f351690 真体 215 条（CGameState 查询族／SEH／0x6f399630 模型串路径）行为不建模＝任务书范围外。
- **U4** SetCinematicScene 两写通道体（0x6f3afd10／0x6f3b3370／0x6f357690／0x6f023ed0）体级＝battle HUD 域 `busy.rs` op 面，本刀不重复。
- **U5 勘正候选（归 battle HUD 域窗裁定·本刀零代修）**：批 u SEQ_6f356480 显示 **隐藏支（态 3）** 对 `[+0x400]` 调 `vt+0xd4`（显）、
  **显示支（态 4）** 对 `[+0x400]` 调 `vt+0xd0`（隐）；id30 桩态→4 时亦对 `[+0x400]` 调 `vt+0xd0`。而 `game_hud::cine_gate::gate_first_frame`
  把 `INTERFACE_SHOWN(4)`→`FirstFrameGate::Emit`→`apply_cinematic_visibility(true)`（CinematicPanel 显）、`INTERFACE_HIDDEN(3)`→Suppress（隐）
  ＝与体级机器读数**方向相反**（E-0328 原文「fade≤0→[+0x180]=3＋…＋`+0x400 vt+0xd4`」自证）。`cine_gate::show_interface_ops` 隐藏支 journal
  已含 `FrameVt{0x400,0xd4}`，显示支 journal 无 `[+0x400] vt+0xd0`（以 `FrameShowTrio{3}` 计数承载）。
- **U6** ShowInterface 入口补间取消门 {1,2} 与四写站的行为模型归 battle HUD 域（`cine_gate::show_interface_ops`）；本刀只在契约套件做值域对拍。
- **U7** 第二把刀「CGameUI vt[3] 键事件分发 33 臂宿主全谱模型层」（E-0246 批 w 可写刀）本轮不动，留下一窗。

## 8 验证结果（2026-12-19 实跑；日志 `.local/menu-cgameui-w/log/`，不入仓）

- 新套件 `cargo test --workspace --test gameui_cine_state_e0246v` → **13 passed; 0 failed; 0 ignored**（EXIT=0；
  无 skip-with-reason＝Game.dll 在场、字节锚三测实跑）。首跑 6 过 7 红→逐轮收敛至 13/13：红因全为**测试侧**
  解析器自抄错（①SEQ 元组分隔符 `", "` 含两侧引号 ②简写地址 `98a` 须按十六进制读 ③名串读长 16→14＋NUL
  ④臂块按地址序排布〔id k 的臂块下标＝(tbl[k]−臂块首址)/9，非 k〕⑤字符串列表引号形 `'…'`／`"…"` ⑥行内地址
  切片误计 `[esi+0x180]` 的 0x180 ⑦负 rel32 强转 u32 溢出），产品模块与证据件零改动——期望值全来自证据原文
  与 SEQ 机械解码，无一取自本实现输出。
- 同域回归（与上一条同一 cargo 调用，共 9 套件；`Compiling war3` ×1 无整库重编）：battle_hud_cine_gate_r468 5/0；
  battle_hud_e0333d 18/0；cam_edge_pan_drive_e0213 12/0；game_session_live_e0206_e0213 8/0；gameover_e0177 10/0;
  gameui_e0165 8/0；hudframes_cgameui_e0193 3/0；ingame_lifecycle_e0213_e0177 11/0 → 回归合计 **75/0**。
- `cargo check -p war3 --lib` → Finished（EXIT=0，零 warning）。
- rustfmt：`rustfmt --edition 2021 crates/war3/src/glue/gameui/cine_state.rs`、`… tests/gameui_cine_state_e0246v.rs`
  施加后 `--check` 零 diff；`rustfmt --check --edition 2021 crates/war3/src/glue/gameui.rs` 零 diff（盘面 CRLF
  867/867 保持＝autocrlf 检出形，入库按 LF）；`tests/common/` 零触碰。
- `cargo test --workspace --test evidence_index_format` → 5 passed; 1 failed——唯一红＝`列内容_开发增补整格上限`：
  **E-0264 开发列整格 119 字超 100＝HEAD 既存红**（与 R482 记录同判例，归 E-0264 域窗零代修）。本刀 E-0246
  开发行＝两段 41／17 字·整格 58 字：单段上限测（全行遍历）全绿；整格测按行序遍历，E-0246 先于 E-0264 已过。
- **全量未跑（多窗口令）**：`./war3rs.ps1 test`／`build` 未执行。

## 9 收尾

- 班中基点前移一笔 b931702b5（RENDER-SDBHOST11-EV render 台账 R216）——与本窗四共享档及 crates 零交集；
  四共享档 blob 自提交前一刻 HEAD 出发构造（显式 `--base`），EVIDENCE.md 走 `window_stage index-row` 单行替换保行尾。
- 盘面他窗在途件：开工时 `?? evidence/parsers/probe_render_sdbhost16_ev.py`（已由其窗落库 b931702b5）、
  收尾时 `?? evidence/parsers/probe_battle_carry14_ev.py`（battle 窗在途件）＝零触碰零卷入。
- 第二把刀「CGameUI vt[3] 键事件分发 33 臂宿主全谱模型层」（E-0246 批 w 可写刀）**未取**＝留下一窗。
