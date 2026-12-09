# FHHOST-W 对局线纯消费写码窗：C-EV6-1..3 三件全量消费（E-0313 增补（FHDRV-EV6）·对局台账 R214 预认）

- **日期**：2026-12-09；**窗口类型**：纯消费写码窗（零 REA job、零新 E-ID、零新取证、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR）。
- **目标**：消费 `docs/evidence/e0313.md` 增补节「FHDRV-EV6·A–F 六节」（FHDRV-EV6 取证窗，提交 `3b2f62f9`）落码契约 **C-EV6-1..3 三件**（以档内 §D 契约定义为准）：C-EV6-1＝帧宿主 3 秒门域四槽承载（五槽站图落码）；C-EV6-2＝站参承载注记升级（涉行为处才落码、纯注记面不造码）；C-EV6-3＝挂接站注记升级（产品登记面，不接线）。
- **证据锚（查库先行、命中即引零重复取证）**：
  - `docs/evidence/e0313.md` 增补（FHDRV-EV6，R212）A–F 六节（契约定义 D 节）；消费注记三（FXENV-W4 R126）／四（FXHOST-W R127）／八（FHDRV-W R161）／九（FHDRV-W2 R185）／十二（INPUT-FHDRV-W R201）／十三（FHDRV-W3 R204）；
  - `evidence/summaries/e0313l-fhdrv-ev6-static.txt`（130/130，14,080 B，双跑同哈希 `31878a55991085535bca64099208dcb7dbefc561119788aea177ac532c5c67b2`；§1 挂接站／§2 五槽站图〔§2a 初态／§2b 帧头链／§2c ⑥／§2d ⑧／§2e ⑱／§2f ⑩／§2g FUN_6f346440／§2h +0x388 setter 族／§2i disp32 覆盖窗站点清单／§2j deposit 对拍锚〕／§3 站参钉）；探针 `evidence/parsers/probe_e0313l_fhdrv_ev6_static.py`（sha256 `0f720184…2d133` 开工复核一致）；
  - 在库 raw 复读（零重复取证）：`evidence/raw/out-20261207060830-e0313f-lightdom-a7rq.json` items＝`FUN_6f368480` 全伪码（帧头双累加在主支门前／⑥⑧⑱ 在 `FUN_6f0a2300` 返≠0 主支内／⑱ 清 `+900`＝0x384）；`evidence/summaries/e0313d-fxenv-ev4-static.txt` §2（帧宿主 24 站序）；e0313k §1c（deposit FUN_6f3617d0）；
  - 查库复用：E-0231 事实G（`tick_consumers::IdleUi` deposit 模型＝字节级同构、零改动）；E-0335 Q3／INPUT-W3（R146）`game_input::worldframe`（`THROTTLE_GATE_SECS`=0.12f 与 `world_pickup_gate` 纯核＝slot10 节流读者单源，本窗只引不复制）；产品基面＝FXHOST-W 臂体＋FHDRV-W（R161）walk 模型＋INPUT-FHDRV-W（R201）scene_sync＋FHDRV-W3（R204）链式承载。
- **目标二进制核对**：War3.exe `487622df…5e0f2`、Game.dll `e04d1716…0c3a`（testdata\WarcraftIIIFrozenThrone\，开工 sha256sum 实测与档头一致）。
- **文件面**：`crates/war3/src/world_entry/**`（新子模块 `world_entry/frame_host_gate.rs`＋`frame_walk.rs`/`drive.rs` 接线＋`world_entry.rs` 档面注记与字段）＋套件 `crates/war3/tests/world_entry_frame_host_gate_e0313.rs`（新）＋`world_entry_fxhost_e0231_e0313.rs`（面二十随证据闭合翻面）＋`docs/evidence/e0313.md` 消费注记（纯增量）。`world_runtime/fx_env/**`（FHDECAL-W 在途贴花域）、`tick_consumers/**`（deposit 同形面）、`game_input/**` 零触碰。
- **号位**：开工 HEAD=`3b2f62f9`（台账末节 R212＝FHDRV-EV6；班中前移 `a280b7b6`/`2ba847be`/`063c7af4` 三笔〔菜单 R156/平台轨/菜单 R157〕均不触对局台账）。FHDECAL-W（贴花复用表消费窗）落盘在途且任务记录自述认领 **R213**＋消费注记十四＝本窗顺延实取 **R214**＋消费注记**十五**（先落保号/后到让号，提交前重读台账末节核定）。
- **开工 git status 实读（e0313.md 归属）**：开工时 `docs/evidence/e0313.md` 工作树与 HEAD 一致（autocrlf 检出 CRLF 形，无内容差）＝FHDECAL-W 尚未落盘；本窗对该档只做纯增量（认领块尾追＋消费注记节尾追），blob 自提交时 HEAD 字节构造，他窗增量零触碰。

## 证据契约（写行为代码前落定；验收输入/预期）

### C-EV6-1（②帧宿主 3 秒门域四槽承载）
- **引擎面（EV6 §B＋摘要 §2＋a7rq raw 伪码）**：wf（=[CGameUI+0x3bc]）域五槽 `+0x380/+0x384/+0x388/+0x38c/+0x390`——
  - 初态：CGameUI ctor `FUN_6f349fa0` 0x6f34a238..0x6f34a266＝[CGameUI+0x380]=0／+0x388=0／**+0x384=0x6f95254c（CAgentTimer vt 常量形＝CGameUI 对象自身槽的类型化预埋，非 wf 域）**／+0x38c=0／+0x390=0；wf 装配体 `FUN_6f35efb0` 0x6f35f335..0x6f35f371＝[wf+0x37c]=0／+0x380=0／+0x384=0／**+0x388=1（装配即置位）**／+0x38c=0／+0x390=0／+0x394=0x7f800000（+inf）。
  - 帧头链（主支门 `FUN_6f0a2300` 之前＝每次槽 11 派发必走）：[+0x23c] 取出 0x6f3684af→[+0x390] 读 0x6f3684ba→addss 0x6f3684c5→dt23c 暂存 0x6f3684c9→[+0x23c] 清零 0x6f3684ce→**[+0x390] 累加写 0x6f3684d8**→…→[+0x380] 读 0x6f368548→dt23c 重载 addss 0x6f368552/57→**[+0x380] 累加写 0x6f36855f**→施加体 0x6f368577。
  - ⑥置旗臂（主支内，⑤天空站后、⑦槽 7 二读前）：`comiss [esi+0x380],[0x6f95fe7c]=3.0f`（0x6f3687d3，`40400000`）→**jbe（0x6f3687da）＝严格 > 极性**→`[esi+0x388]=1`（0x6f3687dc）。
  - ⑧定步臂：`cmp dword [esi+0x38c],0`（0x6f3687f8）→`FUN_6f76ef80(&X,8)`（0x6f36881e）→栈参 5.0f=`40a00000`（0x6f36882a）→`FUN_6f770670(&A,&B,5.0f)`（0x6f368837）＝环境总推进定步支。
  - ⑩消费臂（`FUN_6f368e90` 体内、三队迭代头 0x6f3691db 之前）：`cmp [esi+0x388],0`（0x6f368eeb 旗读门，体内零写站）；`cmp [esi+0x38c],0`（0x6f369044）→**`[esi+0x38c]=0` 清零站（0x6f369123）**＝请求消费即清（体内 +0x38c 写站恰 1）。
  - ⑱复位三连（主支内、⑰三体后、⑲前）：`cmp [esi+0x388],0`（0x6f368927）→je（0x6f36892e）→`[esi+0x388]=0`（0x6f368930）→`[esi+0x380]=0`（0x6f36893a）→**`[esi+0x384]=0`（0x6f368944）＝deposit 侧累计钟由帧宿主侧门复位**。
  - +0x38c 置位方 `FUN_6f346440`（384 B）：软浮和链（`FUN_6f0527e0`×3／`FUN_6f0529d0`×2／`FUN_6f054290`）→`comiss xmm0,[0x6fbb8288]`（0x6f346592）→jbe（0x6f34659b）→`FUN_6f34f3a0(0,0)`（0x6f3465a1）→`mov eax,[eax+0x3bc]`（0x6f3465aa）→`[eax+0x38c]=1`（0x6f3465b0）；E8 callers 恰 6。
  - +0x388 setter 族：`FUN_6f3593f0`（10 B）＝死码（全镜像零引用）；`FUN_6f359470`（46 B）＝`FUN_6f34f3a0(1,0)`（0x6f359476）→`FUN_6f3938c0`（0x6f359487）→wf 装载（0x6f35948c）→`[+0x388]=1`（0x6f359492），E8 caller 恰 1＝0x6f266dfa∈`FUN_6f266d70`（事件体，CEvent vt 0x6f952160）。
  - slot10 节流读者：`[wf+0x390]` 读（0x6f36842c）→`comiss [0x6f98dffc]=0.12f`（0x6f368434，`3df5c28f`）→jb（0x6f36843b）；拾取内层 `FUN_6f36ec40` 清零站 0x6f36ed71。
- **deposit 侧对拍（核形锁定零改动）**：`FUN_6f3617d0`＝addss [esi+0x384]（0x6f3617de）→comiss [0x6f95fe7c]（0x6f3617ee，jbe＝严格 >）→`[esi+0x384]=0`（0x6f361816）⇔ `tick_consumers::IdleUi::on_async_idle`（`period_accum_384`＋`THREE_SEC_THRESHOLD=3.0` 严格 >＋复位）——本窗只核形不改码；⑱ 对 +0x384 的清零经 `&mut IdleUi` 句柄在 ⑱ 臂补。
- **落码**：新子模块 `world_entry/frame_host_gate.rs`＝`FrameHostGateState{wf_380_acc, wf_388_flag, wf_38c_req, wf_390_async_clock}`（缺省＝wf 装配初态）＋帧内 journal＋累计计数；`anchors` VA/字节钉常量面＋五槽 disp32 覆盖窗站点表；接线＝`frame_walk.rs` 根槽 11 派发站内（帧头 390→380 双累加，在施加体尾段落账之前；臂体返回后、㉔ 清零前执行 ⑱）、`drive.rs` 臂闭包第三参加 `&mut FrameHostGateState`（⑥ 在③与⑦之间；⑧ 在⑦ 12B 写后、`scene_sync.run_batch()` 前；⑩ 两臂门在 `run_batch` 前）。
- **验收输入/预期**（套件 `world_entry_frame_host_gate_e0313.rs`；向量源＝摘要 §2 字节站与钉值）：
  1. 初态面：`FrameHostGateState::default()`＝380=0（位型 0）／388=1／38c=0／390=0（位型 0）；摘要 §2a 十二钉逐行在档（wf 装配 +0x388=1 字节 `c7868803000001000000`；CGameUI ctor +0x384 vt 常量形 `c787840300004c25956f`）。
  2. 帧头双累加：派发帧 dt23c=d 后 390=旧+d、380=旧+d（addss 位型；取可精确表示载荷 0.5/0.25/0.125，期望值手推）；门关帧两槽不动（随 dt23c 留存）。
  3. 严格 > 极性（⑥）：380=3.0（`40400000`）不置；380=nextUp(3.0)=`40400001` 置；380=`403fffff` 不置；NaN 不置（comiss 无序 CF=1→jbe 取跳）；+inf 置。
  4. ⑧门：38c=0 无臂事件；38c≠0 → 臂事件且 dt 位型=`40a00000`；有车道时环境总推进体（贴花链→闪电）按 5.0f 推进、池₁ TextTag（⑭ 独立站）不随本支推进。
  5. ⑩臂门与清零：388≠0 → 旗读门开（旗不被清＝体内零写站）；38c≠0 → 消费后 38c=0（清零站 0x6f369123）。
  6. ⑱复位三连：388≠0 → 388=0、380=0、`IdleUi.period_accum_384`=0；388=0 → 三槽不动。
  7. FUN_6f346440 置位链：(和,阈)＝(阈,阈) 不置（jbe）；(nextUp(阈),阈) 置；(NaN,阈) 不置；阈=NaN 不置。
  8. 事件臂 caller 唯一：`FUN_6f359470`→388=1；锚＝E8 caller 恰 1（0x6f266dfa）；`FUN_6f3593f0` 死码只登记（常量锚）。
  9. 机械锚：摘要身份 sha＋§2/§2i/§3i 钉行逐字↔产品锚常量（VA＋字节）；0.12f 位型 `3df5c28f`↔`game_input::worldframe::THROTTLE_GATE_SECS`；站点表 28 行全等。
  10. deposit 核形锁定：`THREE_SEC_THRESHOLD` 位型=`40400000`；`on_async_idle` 3.0 不回调／nextUp(3.0) 回调＋复位（直调既有公开面）。
  11. 链级 e2e：首派发帧 ⑱ 因装配旗=1 触发（旗/累加器/deposit 累加器三清）；其后累加 >3.0 帧 ⑥ 置旗→同帧 ⑱ 复位；slot10 读者（390≥0.12 开）与拾取内层清零后关。

### C-EV6-2（③站参承载注记升级）
- **引擎面（EV6 §C＋摘要 §3）**：[ebp-0x78]＝dt23c 暂存（0x6f3684c9）＝全部站参值源；⑤天空站（[+0x354]≠0 门 0x6f3687a7→`FUN_6f184f00(ecx=[+0x354],edx=inner,栈=(dt23c,0))` 0x6f3687c0→[+0x35c]=ret）；⑫昼站（0x6f36885e/868/873 无零门）；⑯夜站同形（0x6f3688cf→0x6f3688e4）；⑰三体（`FUN_6f3702a0(ecx=wf,dt23c)` 0x6f3688f6／`FUN_6f3b6600(ecx=[+0x254],dt23c)` 0x6f36890c／`FUN_6f3b8760(ecx=[+0x1a0],dt23c)` 0x6f368922）；⑳带三臂（环臂 0x6f36895a..0x6f36899c 步长 0x18→`FUN_6f0caa90(ecx=[wf+0x16c],栈=(项[+8],dt23c,inner,0))`；臂2 `test byte [wf+0x3ac],2` 0x6f3689b6→实参 [wf+0x588] 0x6f3689d9；臂3 [wf+0x58c]≠0 0x6f3689de→0x6f3689fd）；㉒ `FUN_6f369370(ecx=wf,栈=(dt23c,&[ebp-0x84]=inner))` 0x6f368a20＋尾随 `FUN_6f0a2aa0/6f0a2ae0(ecx=wf,栈=(0,0,dt23c))` 0x6f368a36/4c；`FUN_6f184f00` 壳体 29 B（`mov eax,[ecx]`→参重排→`call [vt+0xc]`→`ret 8`）；⑬⑭站参＝[+0x238]（0x6f368878/8aa）分野。
- **落码（纯注记面）**：`FrameHostFrameData.traversal_p1` 档面升级（「不建模」→「定谳承载注记」：站参＝dt23c；消费臂若建，按 `FUN_6f184f00` 透传形与 ⑳ 三臂门序转录）；drive.rs 臂体注释补 ⑳ 三臂门序与 ⑰ 参形；`FrameWalkEvent` 不扩（无消费臂＝不造码）。涉行为处＝零（产品无 ⑤⑫⑯⑰⑳㉒ 消费臂＝沿留）。

### C-EV6-3（①挂接站注记升级）
- **引擎面（EV6 §A＋摘要 §1）**：wrapper `FUN_6f09ca30` 32 B＝`cmp [ebp+8],0`→jne 直调 setter；arg==0：`mov eax,[0x6fbb9d88]`→`cmp eax,ecx; cmove eax,edx(0)`→setter ⇒ **slot6(this,arg)：arg≠0→become-root(this)；arg==0→现根==this 则清根否则无操作**；setter `FUN_6f09c9f0` 51 B＝旧≠根门→旧≠0 `call [旧 vt+0x74]`（slot29 停用）→`mov [0x6fbb9d88],esi`（0x6f09ca06 唯一写站）→新≠0 `call [新 vt+0x70]`（slot28 激活）→`mov [0x6fbb9e18],0`；E8 caller 恰 1；引用面纯虚表（.rdata 157 站＝130 槽位 6＋27 回溯未达；wf vt slot6 与渲染根 CLayer vt slot6 双钉同值 0x6f09ca30）；全 .text `call [reg+0x18]` 499／`jmp [reg+0x18]` 77；接收者三分类＝[x+0x3bc] wf 配对 0／[0x6fbb9d88] 根读配对 0／[x+0x1b4] 模式族 8 站（E-0335 Q1 五容器 7 锚站＝查询非 become-root，排除）。
- **落码（登记面不接线）**：`frame_walk.rs` 模块头 ④「become-root 挂接站静态未定位」条目升级为全量站枚举形带界＋wrapper 语义定谳；`world_entry.rs` `FrameWalkState` 档面同步；锚常量入 `frame_host_gate::anchors`（wrapper/setter/写站/枚举计数）。零臂域变化。

## 未决项（沿留登记，本窗零取证）
- 沿 EV6 §E 五项：①挂接站运行期值（[0x6fbb9d88] 身份＝只读探针域归他机/用户配合），两模型账面维持；②`FUN_6f346440` 的 [0x6fbb8288] 运行期阈与软浮和链六 callee 体级、其余五 caller 容器体级；③`FUN_6f3938c0`（[CGameUI+0x3c0] 域）体级、`FUN_6f266d70` 事件体上游与 CEvent 投递域衔接；④`FUN_6f369370` 体级、⑰三 callee 体级、⑳新两臂实参域业务名、`FUN_6f34bd40` 析构核 +0x380/+0x384 读面语义；⑤jmp 形 77 站逐站容器分类、lea 间接派生指针寻址未扫、.rdata 27 站 COL 回溯未达表身份。
- 本窗消费期新登：
  1. 主支门 `FUN_6f0a2300` 返≠0（[wf+0x108]≠0，写方未逐）＝⑥/⑧/⑱/⑩ 的进入前提；产品臂体在根槽 11 派发即执行（门开投影，沿 EV5 §C/FHDRV-W 先例）。
  2. `FUN_6f368e90` 旗读门（0x6f368eeb）与请求消费门（0x6f369044→0x6f369123）两臂内部体级未逐＝只落门读与清零形；清零站相对臂内控制流位置（臂内 vs 汇合点）摘要未钉——体内 +0x38c 写站恰 1，两读法终态同（请求在批同步后归零），臂体提前返回路径未证。
  3. `[+0x330]≠0`（⑩/⑮ 调用门）产品未单列（R201 接线：cgameui_present∧车道在场内 `run_batch`）。
  4. ⑧ 定步支 `FUN_6f76ef80(&X,8)`（0x6f36881e）体未逐＝不建模；`FUN_6f770670(&A,&B,…)` 前两实参消费体未逐（EV4 G 沿留）。
  5. `[wf+0x390]` 双承载登记：`game_input::worldframe::WorldFrameInputState{throttle_step,throttle_acc}`（INPUT-W3 R146 显式输入纯核，未接线）与 `FrameHostGateState.wf_390_async_clock`（本窗接线态）＝同一引擎槽的分立投影；门谓词单源＝`world_pickup_gate`（本窗只引不复制），累积式与 `throttle_reset` 同形由套件对拍锁。
  6. slot10 wf 类逐鼠标事件派发（`FUN_6f3683f0`）在 world_entry 侧未接线（R201：逐节点点测＝显式输入谓词）⇒ 拾取内层清零站 0x6f36ed71 只落写者面 `pick_inner_clear_clock_390`，无运行期调用方。

## 实现范围
- **C-EV6-1（唯一行为面）**：新子模块 `crates/war3/src/world_entry/frame_host_gate.rs`＝`FrameHostGateState{wf_380_acc, wf_388_flag, wf_38c_req, wf_390_async_clock}` 四槽＋`fixed_step_arms`/`reset_triples` 审计计数＋帧内 journal＋`anchors` 锚子模块（GATE_BYTE_PINS 52 条＋SLOT10_READER_PINS 4 条＋位型常量 3.0f/5.0f/0.12f/+inf＋置位方两体锚）＋`SLOT_SITE_SCAN`（摘要 §2i 26 行站点表）；方法面＝`head_advance_clock_390`/`head_advance_acc_380`（帧头双累加）／`flag_arm`（⑥ comiss+jbe 严格 >）／`fixed_step_arm`（⑧ 门读不清请求）／`batch_sync_arms`（⑩ 旗读只读＋请求消费即清）／`reset_triple_if_flagged`（⑱ 三连含 `IdleUi.period_accum_384=0`）／`set_request_38c`（FUN_6f346440 形）／`event_arm_set_flag_388`（FUN_6f359470 形）／`pick_inner_clear_clock_390`／`slot10_throttle_open`（引 `game_input::worldframe::world_pickup_gate` 单源）。接线＝`frame_walk.rs`（`FrameWalkState` 增 `gate` 字段、`WalkCtx` 增 `gate`、根槽 11 派发站内帧头双累加〔dt23c 取走后、施加体尾段落账前〕＋⑱〔臂体返回后、㉔ 帧尾清零前〕、臂闭包签名三参）；`drive.rs`（臂闭包第三参＝⑥ 槽读序后⑦前／⑧ 门读＋推进体直调 `image_splat.advance_ubersplats(5.0f)`+`lightning.advance(5.0f)`〔车道缺席＝门读照跑、无推进目标；`advance_frame` 单一源不动、池₁ TextTag=⑭ 不入〕／⑩ `batch_sync_arms`+`run_batch` 车道在场门内；臂体站序注记补全）；`world_entry.rs`（`mod frame_host_gate`＋`pub use`＋`FrameWalkState.gate` 字段/Default＋traversal_p1 站参承载注记＋档面挂接站升级）。deposit 侧 `tick_consumers::IdleUi` 零改动（核形锁定＝新套件面十一直调公开面对拍）。
- **C-EV6-2（档面）**：`world_entry.rs` `FrameHostFrameData.traversal_p1` 站参承载注记（dt23c 暂存链/⑤⑫⑯ 透传形/⑰ 参形/⑳ 三臂门序/㉒/⑬⑭ 分野）；`frame_walk.rs` 模块头 ④ 站参段；`drive.rs` 臂体站序注记。涉行为处零（产品消费臂未建＝沿留）。
- **C-EV6-3（登记面不接线）**：`frame_walk.rs` 新 `attach_site` 锚子模块（wrapper/setter/唯一写站/499+77 枚举/157=130+27/模式族 8/双 vt slot6＋ATTACH_BYTE_PINS 12 条）＋模块头 ④「挂接站静态未定位」升级全量站枚举形带界＋wrapper 语义定谳；`world_entry.rs` `FrameWalkState` 档面同步。
- **套件**：新建 `crates/war3/tests/world_entry_frame_host_gate_e0313.rs`（十三面，见验证结果）；`world_entry_fxhost_e0231_e0313.rs` 面二十前置 `wf_388_flag=0` 显式清旗（装配旗首帧 ⑱ 清 deposit 累加器的随证闭合）＋档头缺证边注记同步（⑧「门写方」→「置位体」表述）。
- **共享档**：`docs/evidence/e0313.md` 认领块尾追加＋消费注记十五（blob 自提交时 HEAD；工作树 FHDECAL-W 在途 M 零触碰）；`docs/EVIDENCE.md` E-0313 行开发 token；`docs/TRACKS.md` TR-BATTLE 链头 ⓪ R214 段；`.zcode/plans/battle-parity-ledger.md` R214 节——四件 BLOBFILE（EVIDENCE/TRACKS 纯 CRLF blob CR 守恒；e0313/台账纯 LF blob）；增量先落 `.local/fhhost-w/acct/` 再 `build_blobs.py` 机械拼装（锚 count==1＋roundtrip 断言、参数化 rev）。

## 验证结果
（聚焦口径；全量未跑〔多窗口令 2026-12-05〕）
- 新套件 `cargo test --workspace --test world_entry_frame_host_gate_e0313`＝**13/13 EXIT=0**（面一机械锚〔摘要 sha `31878a55…c67b2`＋§2 52 钉/§1 12 钉/§3i·3j 4 钉全等↔产品锚＋§2i 26 行全等＋机器解码↔位钉＋非钉行逐字〕／面二初态／面三帧头双累加＋throttle_reset 同形／面四⑥ 十二位型极性向量／面五⑧ 链级 5.0f 推进对拍〔贴花 1280+3 tick·闪电 uv·池₁ 同额〕／面六⑩／面七⑱／面八置位链十向量／面九事件臂＋死码锚／面十 slot10 读者＋内层清零／面十一 deposit 核形锁定／面十二链级 e2e〔装配旗首帧 ⑱→3.0 恰阈不过→3.5 过阈 ⑥→⑱→第二周期〕／面十三门关帧＋无车道；期望值＝摘要字节站机械解析＋IEEE 整数域判别 comiss_gt，绝不取实现输出）。
- **变异自证 6/6 杀伤**（`.local/fhhost-w/mutate.py`：⑥ 极性 >→>=／⑱ 不清 384／装配旗 1→0／置位链 >→>=／⑩ 不清请求／390 累加漏加——六突变全红，原字节 sha256 `764b3e02…` 复原核同）。
- fxhost `cargo test --workspace --test world_entry_fxhost_e0231_e0313`＝**27/27 EXIT=0**（面二十前置显式清旗随证闭合；基线改前 27/27 实跑在档 `.local/fhhost-w/test_baseline_fxhost.log`）。
- 同域回归 10 套件全绿 EXIT=0：`world_entry_e0231` 10/10＋`world_entry_script_e0231` 8/8＋`frame_driver_e0231` 9/9＋`entry_cmdqueue_e0231` 5/5＋`battle_input_fhdrv_e0313` 4/4＋`tick_runtime_e0231` 33/33＋`game_client_entry` 8/8＋`battle_fx_env_e0313b` 8/8＋`battle_fx_env_e0313c` 6/6＋`battle_fx_env_e0313d` 12/12（`.local/fhhost-w/test_samedomain{,2}.log`）。
- `cargo check -p war3 --all-targets` EXIT=0（触及件零新警告——唯一 fxhost `t1` unused 为 HEAD 既有基线同在）。
- rustfmt：触及件单文件 `--edition 2021` 格式化＋`--check` 全过（LF 四件直跑；world_entry.rs 与 fxhost 套件〔CRLF 检出形〕走 LF 副本 --check，fxhost 带完整 common 子模块副本）；fxhost 套件格式化后按行尾守卫配方恢复 CRLF（CR==LF 2625，diff +10/-1 纯本窗增量）。
- `cargo test --workspace --test evidence_index_format`＝5/5（工作树实跑，含他窗在途 M；blob 叠加隔离树复跑见下）。
- 共享档机械核验：四 blob `build_blobs.py` 锚 count==1＋roundtrip 断言全过（基点 `063c7af4` 运行时现取）；EVIDENCE blob CR 394==HEAD、TRACKS blob CR 261==HEAD（行内替换零增行）；e0313 blob +7576 B、台账 blob +5572 B 均 CR==0 纯 LF 增量。
- 未跑：全量门（多窗口令）。
