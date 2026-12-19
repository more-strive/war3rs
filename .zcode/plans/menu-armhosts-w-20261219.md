# MENU-ARMHOSTS-W 任务记录（2026-12-19）＝glue 台账消费落码刀：CGameUI vt[3] 键事件分发 33 臂宿主全谱模型层（E-0246 批 w 可写刀）

窗口：ZCode 派工体系窗（非 Codex）·glue 线写码窗·轮询调度派出·模型 GLM-5.3-Flash。
任务书基点：HEAD=1dae4c206（SDBHOST11 R217 勘正笔已落库；MENU-CGAMEUI-W R492＝3ac54bf14 已收班）。台账取号 **R493**（menu-parity-ledger.md）。

## 1 目标

消费 tr-glue 第二把写码刀「CGameUI vt[3] 键事件分发 33 臂宿主全谱模型层（E-0246 批 w 新挂〔未消费〕）」＝glue 域分发模型层契约件
＋契约套件；按证据钉值建验收向量，逐条可对拍 `evidence/parsers/probe_e246w_armhosts_ev.py`（282 断言）与
`probe_e246v_runaway_ev.py` S2（分发体 P1 176 条／跳表 33 项／P3 49 条）。

**范围外不取**：A 段 CGameState 查询族与 SEH 面（`FUN_6f351690` 真体 215 条行为）；语义名族（R488 未闭项只登记不硬造名）；
各臂宿主 own-body 的行为转录（30 体 911 条／四体 741 条 SEQ 留在探针＝按臂消费时再取证/落码）；`FUN_6f33b050`（批 w S4＝id0 链 callee，非分发臂）。

## 2 开工对账（2026-12-19 实跑）

- `git fetch` 后 HEAD==origin/main==1dae4c206，零前移；`git status --porcelain` 空（盘面无他窗在途件）。
- tr-glue 可写刀行（`docs/tracks/tr-glue.md` L6）现文仍标「CGameUI vt[3] 键事件分发 33 臂宿主全谱模型层（E-0246 批 w 新挂〔未消费〕…）」
  ＝**零被消费**；`docs/evidence/e0246.md` 批 w 节无消费注记（末节＝消费注记·批 v，其⑦明记本刀「维持未消费＝下一窗」）。
- 代码内既有消费点核查（`git grep`）：分发体 0x6f3519c0 仅三处锚常量（`cmd_observer::va::FN_KEY_DISPATCHER`／
  `game_input::handler_stack::CGAMEUI_SLOT3_DISPATCH`／`glue::gameui::cine_state::targets::VT3_DISPATCHER`），无 id→臂宿主表、无路由模型；
  臂宿地址命中均为他域单点锚（`camstate::pause_hosts::HUB`＝0x6f351d50／`handler_stack::CGAMEUI_KEY_DISPATCH_ARM`＝0x6f3520f0／
  `audio.rs` StaticStation host 0x6f3515c0／`cmd_observer::va::FN_DISPATCH_BODY`＝0x6f354240）＝本刀面未落码。
- 台账末节现读 **R492**（`.zcode/plans/menu-parity-ledger.md` 203 个 `## R\d+` 节·最大占用号 492·blob 纯 LF）＝取 **R493** 零撞号
  （`git log --all --oneline -S"R493"` 待提交前复核）。
- 任务记录件名 `.zcode/plans/menu-armhosts-w-20261219.md` 零在档。
- Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（侦察脚本与套件身份门实跑一致）。
- 行尾判形（`git ls-files --eol`＋HEAD blob 数 CR）：menu 台账 i/lf w/lf（CR=0）；e0246.md i/lf w/lf（CR=0）；tr-glue.md i/lf w/lf（CR=0）；
  docs/EVIDENCE.md i/mixed w/mixed（CR=397／LF=398＝CRLF 行 397＋LF 行 1；E-0246 行带 CR＝逐行保留原行尾）。

## 3 证据 ID 与资源／REA 依赖

零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。消费面全为在档证据：

| 证据 | 节／断言 | 摘要件（file sha256·LF 归一） |
|---|---|---|
| E-0246 批 w | 事实①跳表 33 臂全解＋id→臂宿主主表 33 靶全唯一；事实②30 臂宿主 own-body 族（extent／SEQ／ret 站／E8 census／尾垫／进入通道）；事实④特支/域臂四体 own-body；勘正候选四笔 | `evidence/summaries/e246w-armhosts.txt` d9c58949a584c5408c7f1c577db175f8fe8f690414cecbb17364a52cc4eb7594（summary digest ea758430…602a2） |
| E-0246 批 v | 事实②FUN_6f3519c0＝CGameUI vt[3] 分发体（P1 0x22C/176 条＋跳表 33 项＋P3 0xD2/49 条·直接 E8 callers 全零·界检三档） | `evidence/summaries/e246v-runaway.txt` d39a5383319b9999b59ff3cae9e7bd294d23250e74b4702c7327a13c4c5e8c79 |
| E-0246 批 x | id10/11 直调方宿主对 own-body（`FUN_6f350070`／`FUN_6f34e550`·唯一 call＝0x6f3500c9→0x6f3535c0／0x6f34e5a9→0x6f353560） | `evidence/summaries/e246x-hotkeychain.txt` 60d64702a367eff94c14a828a52126103f21cc2b8e5d4c55d6b1f1527c06b3cb |
| E-0246 批 y | `FUN_6f352790` 进入通道（E8 恰 0＋E9 恰 1 站 0x6f351be7＝0x40060066 域臂） | `evidence/summaries/e246y-frontline2.txt`（档内登记值） |
| E-0335（join） | 转发门块既有模型＝`game_input::handler_stack::slot3_gate`（使能门 `[CGameUI+0x1ac]==0→返 0`→`[CGameUI+0x1b4]`→`vt+0xc` 尾跳）＋键分发主臂锚 0x6f3520f0 | — |
| E-0213（join） | 编排中枢 `FUN_6f351d50` 既有模型＝`camstate::pause_hosts::HUB`（this=CGameUI） | — |
| E-0231（join） | 观察者→暂停/恢复站分发体 `FUN_6f354240`＝`cmd_observer::va::FN_DISPATCH_BODY`（头注：跳表 case 3/0xc/5/4 四臂调之） | — |
| E-0279（join） | `audio.rs` StaticStation（site 0x6f35164b·host 0x6f3515c0·label InGameChatWhat） | — |

## 4 证据契约（写码前定稿）

- **EC1 分发体身份**：CGameUI 主 vt `0x6f98c3ec` vt[3]＝`FUN_6f3519c0`；extent [0x6f3519c0,0x6f351d42)＝P1 [0x6f3519c0,0x6f351bec) 0x22C/176 条
  （体 sha256 7c69732840862aaa9a2c8ec37fdf4bb83645e9664a35fcae68143dfb6471e3e0）＋跳表 `0x6f351bec` 33 项×4B [0x6f351bec,0x6f351c70)
  （tbl[33] 位 0x6f351c70 非代码指针＝表恰 33 项）＋P3 [0x6f351c70,0x6f351d42) 0xD2/49 条（体 sha256 30bcb9573153b2ca7a45191e70106a394914e71514a0f8153e20656100e4760b）·尾垫 14cc；
  分发体直接 E8 callers 全零（纯 vt[3] 虚调间接面）。〔批 v S2〕
- **EC2 进入序**：`mov edx,[ebp+8]`（事件指针）→`mov eax,[edx+8]`（事件码）→界检三档：`cmp eax,0x10065; ja 0x6f351b18`（域臂段）／
  `cmp eax,0x10064; jae 0x6f351b93`（转发门块）／`cmp eax,0x20; ja 0x6f351bd1`（返 1）／`jmp dword ptr [eax*4+0x6f351bec]`。
  入臂前 44 条零 ECX 写＝**ECX=this=CGameUI 全程保持**。〔批 v S2·P1 SEQ idx 0..10〕
- **EC3 跳表与臂**：跳表 33 项＝臂块 [0x6f3519ef,0x6f351b18) 33 个起点集的**双射**（stride 9B）；每臂＝
  `mov [ebp+8],edx; pop ebp; jmp rel32`（`89 55 08 5D E9 rel32`·E9 站＝臂起+4·栈参回写事件指针原值）；臂尾 E9 靶＝**id→臂宿主主表**
  （33 靶全唯一·e0260 dump switch case 全集对拍）。臂块按**地址序**排布（id k 的臂块序＝(tbl[k]−0x6f3519ef)/9≠k）。〔批 v JUMPTBL／批 w ARM_TGT〕
- **EC4 路由决策树**（P1 SEQ idx 110..175＝域臂段，全部为对 eax 的无符号 cmp/jcc）：
  - `{0x10064,0x10065}`（界检 jae）→转发门块；`0x21..0x10063`→返 1。
  - 域臂段（>0x10065）：`0x1a0068`→门块；`0x5006e`→门块；`(0x50065,0x5006e)`→返 1；`[0x50064,0x50065]`→门块；
    `[0x10066,0x30063]`→返 1；`[0x30064,0x30067]`→门块；`(0x30067,0x50064)`→返 1；`(0x5006e,0x1a0064)` 内：`[0x1a0064,0x1a0065]`→门块、
    `[0x5006f,0xf0100]`→返 1、`[0xf0101,0xf0102]`→门块、`[0xf0103,0x1a0063]`→返 1。
  - `(0x1a0068,…)`：`0x40060064`→尾跳 `0x6f3520f0`；`0x40040065`→尾跳 `0x6f351d50`；`0x400500c9`→门块；其余 ≤0x40060064 返 1；
    `0x40060066`→尾跳 `0x6f352790`；`0x40060067`→尾跳 `0x6f3512d0`；≥`0x40060068` 返 1。
  - 返 1 块＝`mov eax,1; pop ebp; ret 4`（站 0x6f351bd1）。
  **批 v「三档界检 {0..0x20 跳表/0x10064·0x10065 特支/>0x10065 域臂}」之「特支」两码机读落点＝转发门块 0x6f351b93**（非四体臂）；
  四体臂的宿主码是 0x40040065／0x40060064（特支）与 0x40060066／0x40060067（域臂）〔批 w S3 标签〕。
- **EC5 转发门块**（0x6f351b93..0x6f351bb2；8 类码共入：上列 7 个区间/点＋界检两码）：`cmp [ecx+0x1ac],0; jne 0x6f351ba2`→
  （等）`xor eax,eax; pop ebp; ret 4`（返 0）；`mov ecx,[ecx+0x1b4]; test ecx,ecx; je 返 1`→`mov eax,[ecx]; mov [ebp+8],edx;
  pop ebp; jmp [eax+0xc]`（handler vt slot3 尾跳·实参＝事件指针）。读域＝`glue::gameui::domain::RESUME_VISIBILITY`（+0x1ac·E-0213）
  ＝`handler_stack::CGAMEUI_ENABLED_FIELD`；`domain::MODAL_CURRENT`（+0x1b4·E-0177）＝`handler_stack::CGAMEUI_HANDLER_FIELD`。
  行为模型（状态相关）＝E-0335 既有 `handler_stack::slot3_gate`——**本刀不复制**（`game_input→glue` 已有依赖，glue 侧反向引用成环），
  只在契约套件做等价对拍。
- **EC6 30 体 own-body**（批 w S2＝id 1..0x20 除 id28）：逐体 extent／条数／体 sha256／ret 站表／体内 E8 census（站→靶）／尾垫 int3／
  进入通道（全 .text `E8 rel32`→体起 直调站表＝`E8C`；`E9 rel32`→体起＝恰自身臂站 `E9C`）。
  **28/30 体 E8 直调恰 0＝纯跳表派发面**；速度观察者双体各 1 直调方：id10←站 0x6f3500c9∈`FUN_6f350070`、id11←站 0x6f34e5a9∈`FUN_6f34e550`
  〔批 x S2 直调包装对〕；30 体合计 **911 条**。〔批 w 事实②〕
- **EC7 特支/域臂四体 own-body**（批 w S3）：`0x40040065`→`0x6f351d50` [0x6f351d50,0x6f351ebf) 0x16F/113 条·ret 2 站·E8 17 站·尾垫 1cc；
  `0x40060064`→`0x6f3520f0` [0x6f3520f0,0x6f35274d) 0x65D/462 条·ret 18 站·E8 53 站·尾垫 0cc；`0x40060066`→`0x6f352790`
  [0x6f352790,0x6f3527fd) 0x6D/43 条·ret 2 站·E8 2 站·尾垫 3cc；`0x40060067`→`0x6f3512d0` [0x6f3512d0,0x6f35147d) 0x1AD/123 条·
  ret 4 站·E8 14 站·尾垫 0cc；四体合计 **741 条**。进入＝分发体域臂段尾跳（`0x6f352790`＝E8 恰 0＋E9 恰 1 站 0x6f351be7〔批 y S1〕）。
- **EC8 已闭三臂**（批 v／批 w S1b）：id0→`FUN_6f351690` 真体 [0x6f351690,0x6f351974) 0x2E4/215 条·sha a87be4df48ddffc502c445e0242f0b7eadf6713205a964e4228ce6a74571b3e7·
  尾垫 12cc·体内 E8 30 站（`F690_E8`）；id28→P3 处理块（EC1）；id30→`0x6f351980` 处理桩 [0x6f351980,0x6f3519ba) 0x3A/16 条·
  sha 7b447b13ba288ed0f473779f74492cb73d59fa037103f537230dd318937a1636·ret 4@0x6f3519b7·尾垫 6cc·零 E8（R492 已落 `cine_state`）。
- **EC9 上行衔接**：批 w 勘正②「[0x180] 域机三站宿主精化＝id30 桩」已由 R492 消费；本刀对 `cine_state::targets` const join
  （vt 基／分发体／跳表基与上界／id0 真体界／id30 桩界），不重写已落域机。

## 5 验收向量（期望值取自证据原文／Game.dll 字节·非本实现输出）

| 向量 | 输入 | 预期 | 来源 |
|---|---|---|---|
| V1 摘要身份 | 批 v／w／x 摘要件 | LF 归一 sha256＝§3 登记值 | e0246.md 各批验收行 |
| V2 分发体逐条 | P1 SEQ 176 元组 | 受限解码器自 Game.dll `0x6f3519c0` 逐条解码＝元组逐条恒等；总长 0x22C 止于 0x6f351bec；得站址表 | 批 v S2 |
| V3 站址锚 | 站址表 | `cmp eax,0x1a0065`@0x6f351b57／`cmp [ecx+0x1ac],0`@0x6f351b93／`mov ecx,[ecx+0x1b4]`@0x6f351ba2／`jmp [eax+0xc]`@0x6f351bb2（＝handler_stack 四锚）；`cmp eax,0x1a0068`@0x6f351b18＝臂块尾（0x6f3519ef+33×9） | E-0335 Q1＋EC3 算术 |
| V4 跳表 | Game.dll dwords @0x6f351bec×33 | ＝JUMPTBL＝`ARMS[i].arm`；33 项＝臂块起点集；臂 9B 字节形 `89 55 08 5D E9 rel32`；E9 靶＝ARM_TGT＝`ARMS[i].host`；33 靶全唯一 | 批 v／批 w S1 |
| V5 路由 | 全部 cmp 立即数 ±2、33 个 id、四体码、u32 边界、LCG 随机 4096 | SEQ 解释器（站址表上执行 cmp/jcc 无符号语义）结局＝`route(code)` | EC2／EC4 |
| V6 门块等价 | 路由＝HandlerForward 的全部码×{使能,handler}四状态 | 解释器结局 {Ret0,Ret1,Forward}＝`handler_stack::slot3_gate` {Disabled,NoHandler,Forwarded} | EC5／E-0335 |
| V7 30 体 | 探针 `B_NN*` 六件＋PASS 行 | extent／条数／sha／ret 站／E8 census／尾垫／E8C／E9C＝`HOST_BODIES`；二进制：体字节 sha256·CC 垫·E8 rel32 靶·ret 字节（C3/C2）·全 .text E8/E9 census | 批 w S2 |
| V8 四体 | 探针 `C_*`＋PASS 行 | 同 V7＝`SPECIAL_HOSTS`；尾跳站 E9→宿主；`0x6f352790` E8 恰 0＋E9 恰 [0x6f351be7] | 批 w S3／批 y S1 |
| V9 已闭三臂 | — | `ARMS[0/28/30]` 与 `cine_state::targets` const join（编译期）；二进制 sha／垫／E9 恰 1 | EC8 |
| V10 汇总恒等 | — | Σ30 体条数＝911；四体＝113+462+43+123＝741；纯跳表体＝28；有直调方＝{10,11}；SEQ 五段 215+16+911+741+71=1954 | 批 w 验收行 |
| V11 跨表 join | — | 调 `cmd_observer::va::FN_DISPATCH_BODY` 的臂＝{3,4,5,0xc}；`camstate::pause_hosts::HUB.va`＝0x40040065 宿主；`handler_stack::CGAMEUI_KEY_DISPATCH_ARM`＝0x40060064 宿主；audio InGameChatWhat 站∈id1 calls；`gameui::domain` 两域＝`handler_stack` 两域常量；`cine_state::reaches_id30` ⟺ `route(0x1e)`＝Arm(30) | 既有产品面对拍 |

## 6 实现范围

- 新 `crates/war3/src/glue/gameui/vt3_dispatch.rs`（`glue::gameui::vt3_dispatch`＝分发模型层：`targets` 锚／`code` 码域／`Vt3Route`＋`route`／
  查表 accessor／编译期 const join 断言）；新 `crates/war3/src/glue/gameui/vt3_dispatch/hosts.rs`（登记表：`ARMS` 33／`HOST_BODIES` 30／
  `ID0_HOST_CALLS` 30／`SPECIAL_HOSTS` 4——生成器 `.local/menu-armhosts-w/gen_hosts_rs.py` 自探针源机械产出零手抄，不入仓）；
  `glue/gameui.rs` 仅加 `pub mod vt3_dispatch;`＋头注两行。
- 新 `crates/war3/tests/gameui_vt3_dispatch_e0246w.rs`（契约套件）。
- 账目四档：`docs/evidence/e0246.md` 消费注记·批 w／台账 R493 节／`docs/tracks/tr-glue.md` 可写刀行翻「落码待验」＋置顶前沿行／
  `docs/EVIDENCE.md` E-0246 开发行追加一段。

### 写码窗留痕（先查再写·公共项目录与既有实现对账）

- 查 `docs/CONVENTIONS.md` §1：无命中公共原语（本刀零浮点/MPQ/布局/控件状态/测试辅助面；`tests/common::sha256` 命中＝复用）；§2 骨架照
  「文件头 `//!` 四段式」＋「单源原则（跨表事实 const join／closure 测试钉死）」；§3 测试件模板照 `tests/gameui_cine_state_e0246v.rs`
  （摘要 LF 归一 sha256 身份钉＋探针 SEQ 列表文本机械解析＋Game.dll 字节锚）。
- **复用单源（const join·编译期断言）**：vt 基／分发体／跳表基与上界／id0 真体界／id30 桩界＝`crate::glue::gameui::cine_state::targets`
  （其自身 join `cmd_observer::va::{CGAMEUI_VTABLE,FN_KEY_DISPATCHER}`）；0x40040065 宿主＝`crate::camstate::pause_hosts::HUB.va`
  （E-0213 既有正身·`glue→camstate` 既有依赖〔`glue/ingame.rs`〕·`camstate→glue` 零引用＝无环）；转发门块两读域＝`gameui::domain::
  {RESUME_VISIBILITY,MODAL_CURRENT}`。
- **需独立实现的证据差异**：id→臂宿主 33 项主表、30 体＋四体登记、事件码→去向的路由决策树，全 crates 零在档；既有三处 0x6f3519c0 锚常量
  都只是单点 VA，无表无路由。
- **不能复用（依赖向）**：`game_input::handler_stack::slot3_gate`（转发门块行为）——`game_input→glue` 已有 13 处引用（route/queue/source/
  winit_host/worldframe），glue 侧反向引用成环＝行为模型不复制，套件侧等价对拍（同 R492 对 `game_hud` 的处置）。
- **查过未命中**：`gamemain::insn_len`（`pub(crate)`·「只覆盖本函数实际出现的形态」·不含 `3D/2D` 累加器立即数形·集成套件不可达）
  ＝套件内自备受限解码器（仅分发体 P1 的 20 种指令形），以 V2 总长/条数＋V3 四站独立锚校验。
- **范围外候选（不抽不改·记供归属窗）**：①`handler_stack.rs` 头注把转发门块系于「0x1a0065 站段」，机读为 8 类码共入（含界检两码
  0x10064/0x10065 与 0x400500c9〔`game_hud::frame_slot14` DragRelease 码〕）——模型行为不变、注记面可补；②`glue::gameui::domain`
  两域（+0x1ac「ResumeB 显隐读域」／+0x1b4「当前模态菜单」）与 `handler_stack` 两域常量同字段异名（单域双名）——归属窗可择一 const join。

## 7 未决项／UNPROVEN（不猜·登记面）

- **U1 语义名族沿留**（R488 沿留）：30 臂宿主的业务语义名除在档 join（id1 聊天 handler〔e0335/e0279〕／id10·11 速度增减观察者〔e0231〕／
  id3·4·5·0xc 调 `FUN_6f354240`〔e0333g/e0231〕／id16·18 定时器句柄配对〔e0340〕／id19·20 退场路〔e0340〕／id31 0x40060067 带〔e0210d18〕）
  外不命名；登记表行注只引探针 PASS 行 join 标签原文。
- **U2 行为不建模**：各宿主 own-body（911＋741＋215 条 SEQ）的逐句行为、A 段 CGameState 查询族与 SEH 面——归按臂消费刀。
- **U3 `FUN_6f33b050`**（批 w S4·71 条）＝id0 链 callee 非分发臂，本刀不入表。
- **U4 已闭三臂的 ret 站／体内 census 登记深度**：id0 仅登记 E8 30 站（`F690_E8`），ret 站址在档未钉；id28（P3）E8 站址未钉
  （SEQ 仅 1 处 `call 0x6f354fc0`）；id30 ret 站 0x6f3519b7 已钉＝沿 `cine_state::targets`。
- **U5 批 v「特支」措辞精化**：`{0x10064,0x10065}` 落转发门块（EC4）——事实不改，措辞面记消费注记。
- **U6 运行期面**：分发体的实际事件码到达谱、handler 链上的转发到达率——归他机运行期取证。

## 8 验证结果（2026-12-19 实跑；日志 `.local/menu-armhosts-w/log/`，不入仓）

- 新套件 `cargo test --workspace --test gameui_vt3_dispatch_e0246w` → **11 passed; 0 failed; 0 ignored**（EXIT=0；
  无 skip-with-reason＝Game.dll 在场、字节锚与 census 实跑）。11 测＝summary_identity_pins／dispatcher_p1_seq_matches_game_dll／
  jump_table_and_arms_match_binary／route_matches_seq_interpreter／handler_forward_equals_slot3_gate／host_bodies_match_probe_and_binary／
  special_hosts_match_probe_and_binary／closed_arms_join_cine_state_and_binary／table_totals_match_probe_counts／
  cross_table_joins_with_existing_models／pass_lines_carry_registry_anchors（V1–V11 全覆盖）。
  首编译红与首跑红（5 过 6 红）全为**测试侧自抄错**，产品模块与证据件零改动：①受限解码器返回元组多余占位／`as` 误代 `*`
  ②`audio` 静态站表路径（`click_stations` 非 `strings`）③局部变量 `text` 遮蔽同名取件函数 ④元组列表项带引号未剥
  ⑤解释器 `mov` 支未推进 pc（空转 512 轮）⑥锚行「臂块 [0x6f3519ef,0x6f351b18)」在批 w 摘要而非批 v ⑦`SpecialHost::jmp_site`
  是字段非方法——期望值全来自探针原文与 Game.dll 字节，无一取自本实现输出。
- 同域回归（与上一条同一 cargo 调用·`--no-fail-fast`·14 套件；`Compiling war3` ×1 无整库重编）：battle_hud_cine_gate_r468 5/0；
  battle_hud_e0333d 18/0；battle_input_e0335c 10/0；cam_drag_scroll_e0340 12/0；cam_edge_pan_drive_e0213 12/0；camstate_e0213 16/0；
  game_session_live_e0206_e0213 8/0（首跑 1 过 7 红＝本机 `%TEMP%` 根写拒绝环境红〔`临时容器写盘: PermissionDenied`〕·
  `TMP`/`TEMP` 指项目子目录复跑即绿）；gameover_e0177 10/0；gameui_cine_state_e0246v 13/0；gameui_e0165 8/0；
  hudframes_cgameui_e0193 3/0；ingame_lifecycle_e0213_e0177 11/0 → 回归合计 **126/0**。
- `cargo test --workspace --test evidence_index_format` → 5 passed; 1 failed——唯一红＝`列内容_开发增补整格上限`：
  **E-0264 开发列整格 119 字超 100＝HEAD 既存红**（与 R482／R492 记录同判例，归 E-0264 域窗零代修）。本刀 E-0246
  开发行追加后＝三段 41／17／24 字·整格 83 字（单段 ≤45、整格 ≤100 均过；整格测按行序遍历，E-0246 先于 E-0264）。
- `cargo check -p war3 --lib` → Finished（EXIT=0，零 warning）。
- rustfmt：`rustfmt --edition 2021` 施加于 `glue/gameui/vt3_dispatch.rs`／`tests/gameui_vt3_dispatch_e0246w.rs` 后
  `--check` 零 diff；`glue/gameui/vt3_dispatch/hosts.rs` 由生成器直接产出 rustfmt 稳定形（`--check` 零 diff）；
  `rustfmt --check --edition 2021 crates/war3/src/glue/gameui.rs`（含子模块递归）零 diff（盘面 CRLF 871/871 保持＝autocrlf
  检出形，入库按 LF）；`tests/common/` 零触碰。
- 生成器 `python -I .local/menu-armhosts-w/gen_hosts_rs.py --check` → CHECK SAME（幂等）。
- **全量未跑（多窗口令）**：`./war3rs.ps1 test`／`build` 未执行。

## 9 收尾

- 基点：开工与提交前两次 `git fetch` 后 HEAD==origin/main==1dae4c206（零前移）；四共享档 blob 自该 HEAD 构造（显式 `--base`），
  EVIDENCE.md 走 `window_stage index-row` 单行替换保行尾。
- 台账取号 **R493**：提交前 pickaxe 复核＝「R493」仅见于 R492 节「沿留移交（第 493 轮起」句，非节头＝零撞号。
- 盘面他窗在途件：收尾时 `?? evidence/parsers/probe_render_sdbhost18_ev.py`（RENDER-SDBHOST12-EV 窗在途件）＝零触碰零卷入。
- 工作件留 `.local/menu-armhosts-w/`（`gen_hosts_rs.py` 生成器／`dispatch_addrs.py` 侦察／`log/`／`tmp/`／`blob/`）不入仓。
- 本刀落库即收班，不自任接续（落库即补位制）。
