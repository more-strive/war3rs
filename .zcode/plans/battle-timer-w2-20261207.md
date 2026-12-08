# TIMER-W2：R144 定时器域消费接口落码（纯消费写码窗，2026-12-07）

## 目标

消费 `docs/evidence/e0231.md` 增补（TIMER-ELAPSED-EV，R144，提交 f80d4155）交付的消费接口五件：

1. **①FUN_6f215560 暂停支真核**：暂停/未启动支 `*out←[this+0x50]` 单条 dword 直拷（0x6f215584..0x6f21558d，零算术零钳零位转换；运行支门=[this+0x30]≠0∧[node+0x12]bit0==0→转发 Extended vt+0x18 slot6）——产品 `timer_elapsed_e0231`（TIMER-ELAPSED-W R130 落）按证据精化（doc 钉深体，代码形状核吻合）。
2. **②TimerGetRemaining 勘误消费**：E-0327 D1.2 勘误＝被调实 **0x6f215560**（0x6f1f8f9a call 字节级；「0x6f215570」＝体内中段 test [eax+0x12],1 指令第 2 字节非入口）——产品 `world_runtime/player_trig_geom/timer_unit.rs:113` 的 VA 注记订正＋勘误 VA 常量化。
3. **③step_family 补 dt 加法＋余差尾写**（emu T6 位级定谳＝按定谳消费）：FUN_6f036e70(ecx=&dt, edx=族) 全形＝cand=[族+0x40]+dt（FUN_6f0529d0 软定点加核）；值源≤cand→推进支（+0x40←值源 @0x6f036ee7→族对 FUN_6f035100→FUN_6f034f90→尾 +0x40←cand−值源 余差 @0x6f036efb，ε 门 [0x6fb59470]=0x3556bf95 冲零）；值源>cand→空转支（尾 +0x40←cand）；暂停门 byte[族+0x4c]&1→eax=1 **零步进零 fire 且 +0x40 不写**（emu T6a）。产品 step_family「推进 [0x40]=[0x48]」（事实J 旧读法）按 emu 钉改。
4. **④CAgentTimerExtended／FloatMini 建模精确化**：CTimerWar3+0x24 内嵌类＝CAgentTimerExtended（vt=0x6f952aa0，13 槽，RTTI 自证）非 CAgentTimer（0x6f95254c=基表）；slot4/6 真实 getter＝Extended 版 0x6f0433f0/0x6f043900，word[+0x38]==0（ctor 0x6f2016b9 初装）域尾臂直调 CAgentTimer 版 0x6f0433c0/0x6f0438c0＝JGAP-EV 读形成立面；FloatMini 两枚（vt=0x6f96fd80：+0x44/+0x48=timeout、+0x4c/+0x50=paused_remaining）——TimerExtRecord 字段注记＋VA 常量。
5. **⑤未启动 elapsed＝−0.0f 位型面＋Extended slot3 fire 全局登记写站**：未启动三读数 remaining/timeout=0.0f（位级 0x00000000）、elapsed=soft_sub(0,0)=**−0.0f（0x80000000）**（emu T2 钉；产品软核 soft_addsub ea==0→return bbits 位级已自然复刻）；Extended 槽3 fire 体（0x6f043b70）@0x6f043c20/25 写 [0x6fb59828]=到期值(node+0x1c)/[0x6fb59830]=Extended＝「当前到期定时器」全局登记写站（读方沿留；node+0x1c 语义全形沿留＝显式输入）。

## 证据 ID 与依赖

- 主证据：E-0231 增补（TIMER-ELAPSED-EV）节（e0231.md L733-823）＋摘要 `evidence/summaries/e0231-timerelapsed-ev-static.txt`（sha256 c16eaabe…fffeee94，45/45）＋`e0231-timerelapsed-ev-emu.txt`（sha256 c609a30e…f5f46f9，29/29）——班前双哈希复核吻合。
- 查库命中即引（零重复取证）：E-0327 D1.1/D1.2/D1.3（e0327.md §⑤）；E-0211 Timer native 五体（CreateTimer/TimerStart/GetExpiredTimer/TimerGetElapsed/DestroyTimer 定谳）；E-0269 补记十（PauseTimer 核 FUN_6f2227f0→FUN_6f215560(&out)→[+0x4c] FloatMini vt 槽0）；**ε 常量**＝E-0250 钉 DAT_6fb59470=0x3556bf95（e0250.md L307/328/482；产品单源 `motion_values::WALKER_TOL_BITS`——公共项复用，零新取证）；事实J＋timerdomain §8 勘正（e0231.md L187）；E-0292（CTimerWar3 vt=0x6f971174）。
- 零 REA job、零 War3.exe 启动/attach、零运行期探针（纯消费）。

## 产品现承载（查库定位）

- `script_runtime/tick_exec/native/timers.rs`：timer_elapsed_e0231（FUN_6f2148d0 核 R130 落）＋Timer 五名 native 臂。
- `tick_consumers.rs`：TimerDomain::step_family（L423，事实J 旧读法）＋TimerNode/TimerFamilyState/timer_start_e0231。
- `tick_runtime.rs:321`（形状车道）＋`script_runtime/tick_exec/runtime.rs:204`（执行车道）：step_family 调用方。
- `world_runtime/player_trig_geom/timer_unit.rs`：TimerExtRecord（+0x48/+0x50 字段映射、remaining()/elapsed() 对拍面、0x6f215570 勘误锚）。
- `script_runtime/player_trig_geom_natives/timer_unit.rs:24`：TimerGetRemaining native 臂（r.remaining(now) 透传——VA 面在 native_table 0x6f1f8f80，正确）。

## 本窗文件面（含勘误波及面）

- `crates/war3/src/tick_consumers.rs`（step 域核）
- `crates/war3/src/world_state.rs`（TimerDomain 回填字面量——last_refresh 新字段波及，仅一行）
- `crates/war3/src/script_runtime/tick_exec/native/timers.rs`（①⑤）
- `crates/war3/src/script_runtime/tick_exec/runtime.rs`（⑤b 写站）
- `crates/war3/src/world_runtime/player_trig_geom/timer_unit.rs`（②④）
- `crates/war3/tests/jass_tick_exec_e0211_e0231.rs`（套件扩展）
- 勘误波及的同域回归期望修正（按证据翻面，逐处引用 emu 钉）：`tests/trigger_journal_e0211_e0231.rs` 等（跑后定）

他窗在途（开工 git status 复核零重叠）：HUD-EV5（e0333 面）、E0211-EV3（e0211/e0242）、UANIM-W5（attack_chain/unit_anim）、JGAP-EV Q6（player_trig_geom mod.rs+blight_core+native_coverage_audit）、Q8b（save/content.rs 等五件）。**本窗零触碰以上文件**；`player_trig_geom/timer_unit.rs` 与在途的 `player_trig_geom/mod.rs` 分属不同文件。

## 证据契约（写码前钉死；验收输入/预期全部机械解析自两摘要）

### 契约 T-1：step_family 全形（③；emu T6 三向）

- **ABI**：`step_family_with_dt(family, paused, src_048, dt)`＝FUN_6f036e70(ecx=&dt, edx=族) 直模型；`step_family(family, paused, src_048)`＝供给包装（dt=值源每步刷新差分：Some(prev)→src−prev、None→src−now_040 对齐步；差分=产品供给规则非引擎算子，引擎 +0x48 写方与调用方均未证＝沿留注记）。
- **T6a 暂停**：输入 paused=true → 返回空报告、pair (0,0)、`now_040` **不变**（emu：+0x40=5.25 不变、零 fire、eax=1）。
- **T6b 空转支**：now_040=5.25、dt=1.0、src=10.0（10.0>cand 6.25）→ `now_040←6.25`（位级 6.25）、pair=(1,0)、零 FUN_6f034f90 位 fire。
- **T6b2 加法语义**：同上 dt=0.5 → `now_040←5.75`（bits 0x41100000＝摘要 T6b2 钉 0000b840 小端）。
- **T6c 推进支**：now_040=5.25、dt=1.0、src=3.0（3.0≤cand 6.25）→ 终值 `now_040←3.25`（bits 0x40500000＝摘要 T6c 钉 00005040 小端）、pair=(2,1)、fire 阈值=值源 3.0。
- **ε 冲零**：carry=soft_sub(cand,src)；`|soft_sub(carry,0)|<8.00000009e-07`（WALKER_TOL_BITS=0x3556bf95，E-0250 钉）→ carry←+0.0f。
- **tick_count_044**：产品观察计数（每 step_family 调用 +1，含暂停帧——引擎步进体无此累加、引擎 +0x44=分层档当前时刻〔TIMER-ELAPSED-EV 单例布局〕＝注记勘误，行为保持产品观测面）。

### 契约 T-2：未启动三读数位型（⑤a；emu T2）

- CreateTimer 后未 TimerStart：TimerGetRemaining 位级 0x00000000、TimerGetTimeout 位级 0x00000000、TimerGetElapsed 位级 **0x80000000（−0.0f）**（产品 soft_sub(0.0,0.0)=soft_addsub(0,0x80000000) ea==0→from_bits(bbits)=0x80000000——数学核对＋测试位钉）。

### 契约 T-3：暂停支真核（①；static A 组）

- FUN_6f215560 全体 21 条：运行支门=[edx+0x30]≠0∧test byte[eax+0x12],1==0→call [this+0x24]vt+0x18(&out)；暂停/未启动支 `mov ecx,[edx+0x50]; mov [eax],ecx`（0x6f215584..58d）——产品 timer_elapsed_e0231 暂停支=rec.paused_remaining 裸读（零算术零钳）＋外层 soft_sub(timeout, ·)＝FUN_6f2148d0 暂停支 [+0x48]−*out 同形。doc 钉深体＋A4 断言文案。

### 契约 T-4：TimerGetRemaining 勘误锚（②）

- `TIMER_GET_REMAINING_NATIVE=0x6f1f8f80`、`TIMER_GET_REMAINING_CORE=0x6f215560`（0x6f1f8f9a call 字节级；0x6f215570=体内中段＝勘误候选成立）——timer_unit.rs 注记订正＋常量＋套件断言（机械解析自 static 摘要 A6/A7）。

### 契约 T-5：类建模常量（④；static B 组）

- `CTIMERWAR3_VT=0x6f971174`（ctor 终表写站 0x6f20168e）、`CAGENT_TIMER_EXTENDED_VT=0x6f952aa0`（RTTI .?AVCAgentTimerExtended@@，13 槽）、`CAGENT_TIMER_BASE_VT=0x6f95254c`、`FLOATMINI_VT=0x6f96fd80`（RTTI .?AVFloatMini@@）、`EXTENDED_SLOT4_GETTER=0x6f0433f0`/`EXTENDED_SLOT6_GETTER=0x6f043900`/`BASE_SLOT4_GETTER=0x6f0433c0`/`BASE_SLOT6_GETTER=0x6f0438c0`（word[+0x38]==0 ctor 初装域尾臂直调＝B8/B10/B11）。

### 契约 T-6：Extended slot3 fire 全局登记写站（⑤b；static E1）

- `ExpiredTimerRegistration { expiry_value_01c: Option<f32>, extended_handle: i32 }`——[0x6fb59828]=到期值(node+0x1c)（语义全形沿留＝显式输入 None）、[0x6fb59830]=Extended（产品=定时器句柄承载）；写站=执行域车道 family1 fire 的 FireTarget::Timer 分支（TimerStart 通道＝Extended 槽3 体宿主）；形状车道无目标映射＝不写（登记）；读方（GetExpiredTimer 非槽5 通道）沿留。

## 未决项／沿留（登记不猜）

- 引擎 FUN_6f036e70 调用方与 [族+0x48] 写方（dt/值源供给链上游）——产品以「dt=值源刷新差分」承载＋沿留注记。
- FUN_6f035100/FUN_6f034f90 族对内部职责分工（弹出成员归属）——产品 fire 收集挂族对调用位（推进支=②位阈值=值源；空转支=尾公共段位阈值=cand），沿留。
- 推进支 handler 执行窗：引擎=族对调用内（[+0x40]=值源）；产品=步进核返回后（[+0x40]=尾值）——读数差≤一个步进增量＝登记沿留。
- node+0x1c 到期值语义全形（FUN_6f043670 第2参）＝沿留→ExpiredTimerRegistration.expiry_value_01c=None 缺省。
- TimerExtRecord running 支 `.max(0.0)` 钳位＝E-0327 D1.2/D1.5 对拍约定承载（TIMER-ELAPSED-W 注记沿守），引擎体零钳形＝勘误候选归 E-0327 归属窗。
- Extended 分层钟臂（word[+0x38]≠0）位级、FloatMini 类全形、FUN_6f0529d0 全域标定、0x6fb59828/30 读方＝既有沿留不动。

## 实现范围（实际落码）

- `tick_consumers.rs`：`step_family_with_dt`（FUN_6f036e70 直模型——T6a 暂停门零步进零 fire
  且 +0x40 不写／cand=soft_add／推进支 ε 冲零余差尾写·族对 (2,1)／空转支 cand 尾推·族对
  (1,0)）；`step_family` 三参签名保持＝差分供给包装（族级 last_refresh_048；首步对齐）；fire
  收集两支同阈值=值源（e0231.md:187 沿守）；FamilyStepReport 增族对观测字段；TimerDomain 增
  last_refresh_048 暂态字段；TimerFamilyState 注记勘误（+0x44=分层档当前时刻）；新增
  ExpiredTimerRegistration 类型。
- `script_runtime/tick_exec/native/timers.rs`：timer_elapsed_e0231——FUN_6f215560 暂停支深体
  doc 钉＋**CreateTimer 产物未 TimerStart 改走 ctor 初值面**（soft_sub(0,0)=−0.0f 位型，emu
  T1/T2；原 timer_ext miss 早退 +0.0f＝非引擎形）。
- `script_runtime/tick_exec.rs`：TickExecCore 增 expired_timer_registration 字段（构造器 None）。
- `script_runtime/tick_exec/runtime.rs`：execute_family1_fire 的 FireTarget::Timer 分支写全局
  登记写站（⑤b；触发器/AI 通道不写）。
- `world_runtime/player_trig_geom/timer_unit.rs`：VA 常量组十枚（②勘误锚 0x6f215560＋④类建模
  vt/getter 组）＋TimerExtRecord 注记精确化（FloatMini 值域映射；.max(0.0) 对拍钳沿守注记）。
- `world_state.rs`：TimerDomain 回填 last_refresh_048=[None;4]（恢复侧对齐步，登记面）。
- 测试：`jass_tick_exec_e0211_e0231.rs` 新三测（T6 全形向量／T2·T3 位型＋勘误锚＋常量组／登记
  写站）＋暂停帧期望翻面（T6a）＋periodic 用例到期序按族钟 chasing due 基翻面；`trigger_journal`
  暂停帧 T6a 翻面；`tick_runtime_e0231` 步进核期望余差形＋暂停帧不写＋双编译根 world_runtime/math
  桩（#[path] E0433）；`save_restore_p2` last_refresh 暂态比较归一＋锁步行为面比较（族钟对齐支
  偏移登记面）。

## 验证结果

- **定向套件（主目录共享 target 班中实跑）**：`jass_tick_exec_e0211_e0231` **23/23**（扩展三测：
  timer_step_body_full_form_e0231〔T6a 暂停不写/T6b 空转 6.25/T6b2 加法 0x40B80000/T6c 余差
  0x40500000·族对 (2,1)/ε 冲零正零/差分供给双向量〕；timer_unstarted_bits_and_anchors_e0231
  〔T2 remaining/timeout=0x00000000·elapsed=0x80000000；T3 remaining 4.25=0x40880000·elapsed
  5.75=0x40B80000；勘误锚 0x6f1f8f80/0x6f215560；常量组八枚〕；
  expired_timer_registration_write_station_e0231〔写站落档＋触发器通道不覆写〕；首跑两红＝
  ctor 初值面缺〔+0.0 非引擎形，按 emu T1/T2 当轮改〕＋T3 位型期望笔误 0x41880000→0x40880000
  〔摘要 00008840 小端对合〕）；`trigger_journal_e0211_e0231` 5/5（暂停帧 T6a 翻面）；
  `tick_runtime_e0231` 33/33（步进核余差形＋暂停帧不写＋双编译根 world_runtime/math 桩）；
  `battle_state_e0211_e0231` 11/11；`save_restore_p2` 8/8；`game_client_ai_g12_e0330` 11/11；
  `worldclock_e0231` 13/13；`battle_fmod_e0330` 9/9；`melee_e0278` 11/11；`melee_stopmap_e0269`
  4/4；lib 内嵌 **984/984**。
- **cargo check --workspace --all-targets** EXIT=0 零错误（主目录班中跑）。
- **rustfmt**：十触及件单文件 --edition 2021 clean；行尾逐件保持（CRLF 三件 tick_exec.rs/
  tick_exec/runtime.rs/trigger_journal；LF 七件）；fmt 后 jass/tick_runtime 复跑零漂移。
- **隔离树复核**（git archive HEAD=ab47abdc＋本窗十文件、独立 target、testdata Junction）：十套件
  **128 测 0 红**、EXIT=0、冷构建 3m26s——主目录班中他窗在途（HUD-W6 emission 域 cost_rects
  中间态破 game_client bin＝R142 先例）不采信主目录数出正式数。
- LNK1104 风暴＝多窗共享盘面链接竞争（--no-run 六轮名单滚动不收敛＋定向套件逐轮重试收敛），
  非本窗归因，如实登记。
- **聚焦口径，全量未跑（多窗口令 2026-12-05）**。
