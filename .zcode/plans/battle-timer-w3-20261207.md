# battle-timer-w3（2026-12-07/08 对局线纯消费写码窗：TIMER-EV2 契约五件消费，台账 R169）

## 目标

消费 `docs/evidence/e0231.md`「增补（TIMER-EV2 2026-12-07 纯取证窗 R165）」交付的落码契约
五件（供给包装对位／fire 收集实现契约／分层钟公式四件／soft_add 三面差异向量／登记键值
承载），文件面＝`tick_exec/native/timers.rs`＋定时器 step 域触及件
（`tick_consumers.rs`／`world_runtime/player_trig_geom/timer_unit.rs`／
`script_runtime/tick_exec/runtime.rs`／`script_runtime/player_trig_geom_natives.rs`＋
勘误波及件 `world_state.rs`／`world_runtime/ai/timer.rs`）＋`jass_tick_exec_e0211_e0231`
套件扩展。纯消费零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID。

## 证据 ID 与依赖

- **E-0231 增补（TIMER-EV2，R165，提交 dc76b0ef）**：五件契约全部机械解析自该节＋
  `evidence/summaries/e0231-timerev2-static.txt`（73,119 B，sha256 d7177417…cb090a6910，
  C3/F/D/E/H 组转录）＋`evidence/summaries/e0231-timerev2-emu.txt`（5,512 B，sha256
  19efa45b…bf74b38ce，E1/E2/E2b/E3/E6 位级钉）。
- 查库命中即引（零重复取证）：TIMER-ELAPSED-EV 节（R143 勘误二/三＋步进体 T6 全形）＋
  TIMER-W2 消费注记（R154 落码面）＋E-0211 增补Q（FUN_6f0370f0/FUN_6f036450）＋E-0330
  fmod 核（soft_fmod=FUN_6f053df0）＋E-0250 事实O（软浮点 ABI）＋E-0292（CTimerWar3 vt）。
- 产品承载现面：`tick_consumers.rs` step_family_with_dt（R154 全形）／
  `tick_exec/native/timers.rs` timer_elapsed_e0231／`timer_unit.rs` TimerExtRecord／
  `runtime.rs` execute_family1_fire 登记写站。

## 证据契约（写码前锁定；预期全机械解析自双摘要，不手抄数值面）

### T3-1 供给包装对位（契约 1：宿主B 透传／宿主A 常量 dt）

- 证据：TIMER-EV2 ①——唯一直调方 FUN_6f0325c0 步进微壳（`mov edx,ecx; mov ecx,[ebp+8];
  call FUN_6f036e70; ret 4`＝(ecx=&dt, edx=堆) 透传）；微壳 3 站上游＝宿主B FUN_6f02efc0
  常规档步进（`[族+0x38]==0` 门、edx=[族+0x40]=堆0 指针、ecx=&dt 入口透传）＋宿主A
  FUN_6f02eef0 分层档步进（`[族+0x3c]==0` 门、ecx=&0x6fbb82d4 常量 dt〔BSS 零 .text 写站
  ＝运行期值源沿留〕、while 循环 `FUN_6f0528b0(t−dt)` ja 回环）；[族+0x40]/[族+0x44]＝
  堆对象指针精化（FUN_6f031ce0 装载两枚 0x54 字节堆对象：堆0 `[堆0+0x4c]|=0x1000`／堆1；
  堆布局 +0x10=data/+0x20=计数/+0x40=时刻/+0x48=值源/+0x4c=暂停/+0x50=序号）。
- 落码：`tick_consumers` 模块头与 VA 注记精化（0x6f02efc0=宿主B 常规档步进／0x6f02eef0=
  宿主A 分层档步进〔旧读「到期批处理」精化〕／0x6fbb82d4=常量 dt 指针〔旧读「族列表头 B」
  精化〕＋FUN_6f0325c0 微壳锚）；`TimerFamilyState`/`step_family` doc 对位注记＝引擎 dt
  为调用方显式参，产品「dt=值源刷新差分」＝产品供给规则确认非引擎算子。
- 验收：T6 全形向量（`timer_step_body_full_form_e0231`）断言沿守零变化（纯注记对位）；
  新增 VA 锚断言（0x6f0325c0／堆布局偏移表注记）。

### T3-2 fire 收集实现契约（契约 2：收割临时推进＋恢复形／平局=序号 sift-up）

- 证据：TIMER-EV2 ②③＋static C3 组全转录——FUN_6f035100 收割体：弹根循环（比较基=
  进入快照 [ebp-4]＝推进支语境=值源〔0x6f036ee7 先写〕／空转支语境=cand〔0x6f036efb 先写〕；
  `comiss 快照,due; jb 出`＝due≤快照弹出）→每弹 `[堆+0x40]←被弹节点 due`（0x6f035130 临时
  推进）→`[node+0x10] bit16 清`→FUN_6f0370f0 fire→收尾 `[堆+0x40]←快照恢复`（0x6f035147）；
  emu E3＝fire 窗堆钟=被弹节点 due（9.5／9.8999996 ±1ulp 弹链位型）、尾=快照 10.0 恢复、
  计数 3→1。FUN_6f036450 周期重臂＝新 due=FUN_6f0529d0(堆钟, node+8)＝soft_add(被弹 due,
  timeout)（emu E6＝19.5=9.5+10.0 位级 0x419C0000——周期 due 链=旧 due+timeout 精确累加）。
  平局=序号比较（FUN_6f032650 sift-up ucomiss+序号 sbb；产品 heap_less due→seq 同形沿守）。
  FUN_6f034f90 重基体 data[0] 值域沿留＝不建模。
- 落码：
  a) `collect_and_fire` 重构＝收割形：单循环 pop→fire_one（即时返回重臂/延展节点）→同循环
     insert（引擎 fire 体回调内重装填可同收割重弹）；比较基=进入快照——**空转支收集基由
     值源改为 cand（勘正）**、推进支=值源沿旧；收割窗内 `now_040` 不回写（快照恢复+尾写按
     `step_family_with_dt` 既有形）。
  b) 泛形周期重臂 due＝`soft_add(node.due_04, node.period)`（旧 `threshold+period` 退役——
     「fire 晚一步进增量」差异面证否对合：空转支零 fire）。
  c) handler 执行窗堆钟＝执行域 per-fire 等位：`on_game_tick` 逐 fire 置
     `families[family].now_040=f.due`（临时推进），窗后恢复步进核尾值（推进支=余差/空转支=
     cand——`0x6f036efb` 尾写）；handler 内 TimerStart/TimerGetElapsed 的族钟读数基=精确 due
     （emu E3；TIMER-W2 ③「读数差定谳」消费闭合）。
  d) 建模面注记：产品收集先于 handler 执行＝handler 内新注册节点不参与同收割重弹（引擎可
     以——产品架构面登记沿留）。
- 验收输入/预期：
  - emu E3 等位：堆=[due 9.5(seq A), due 9.9(seq B)]、进入快照 10.0 → 推进支步进 fire 报告
    序=[9.5, 9.9]、执行窗 now_040 逐 fire=被弹 due、窗后=尾值（carry 冲零/cand）。
  - emu E6 等位：periodic 节点 due 9.5 period 10.0 → 重臂 due bits=0x419C0000（19.5）。
  - 空转支弹出基=cand：due∈(cand, 值源] 节点→空转支零 fire；后续帧 cand 追上后 fire。
  - 波及翻面（同域期望按证据翻）：`periodic_trigger_rearm_and_condition_evaluates` r2 零
    fire（旧 1）/r3 两 fire 序=[t1(due 0.04), t2(due≈0.041)]、hits 终值 2（旧 3）；
    `timer_start_fires_handler_through_game_tick` 单发推迟一帧（0.06 帧 cand=0.03<0.05 零
    fire、0.2 帧 cand≈0.17 fire）；`gate_pause_and_non_jass_families` 902 节点帧移 1.2
    （cand 追上 0.61）；`expired_timer_registration_write_station_e0231` 到期帧 0.06→0.09。

### T3-3 分层钟公式四件（契约 3：slot4／slot6／注册装填／延展实站）

- 证据：TIMER-EV2 ⑥④＋static F 组转录＋emu E2/E2b：
  - slot4=0x6f0433f0（elapsed getter）：`[this+0xc]==0`→`*out=[0x6fbb81d4]`（未启动 0.0f）；
    word[+0x14]==0→尾臂基类 0x6f0433c0；≠0→**elapsed＝N×120.0f＋[Ext+0x18]**（三层流水线
    FUN_6f053b90 int→f32→FUN_6f0527e0 ×120→FUN_6f0529d0 加；emu E2＝250.0 bits 0x437A0000，
    N=2/mod=10）。
  - slot6=0x6f043900（remaining getter）主臂（word[+0x16]≠0）：**remaining＝(N−1)×120.0f＋
    (due−堆钟)＋[Ext+0x18]**（同款流水线；emu E2＝280.0 bits 0x437A0000，N=2/due=250/堆钟=
    100/mod=10）；word[+0x16]==0→尾臂基类（due−堆钟＝产品既有 running 支同形）。
  - 注册装填（emu E2b 0x6f0430d0 真跑）：word[+0x14]=word[+0x16]=trunc(timeout)/120（idiv，
    word 截断 16 位）；[Ext+0x18]=FUN_6f053df0(timeout,120)（fmod 核 12ulp 域，≈9.99999）；
    **node+4＝due＝堆钟+120（档位翻转点——非堆钟+timeout）**；node+8＝120（档步长落点）；
    node+0x1c＝键 0x80204；旗 bit4=0x10、node+0x10=0x20001（bit16 注册在队＋bit0）。
  - 延展实站＝0x6f043b70 slot3 fire 体（word[+0x16] 写站实族=0x6f0430d0 mov cx＋0x6f043b70
    add si/mov cx＋0x6f055800 族外域；**FUN_6f043260＝堆内重插原语（新 due=堆钟+第3参、无
    word[+0x16] 操作）＝E2「重挂延展」勘正候选**）：armed 节点 fire→`add word[+0x16],si`
    （si=0xffff 逐层递减）≠0→早退（无 9828 写无 handler 通知；旧节点经 FUN_6f0370f0 后检
    bit0=1/bit16=0→FUN_6f036450 泛形重臂 due+=120）；==0→mod>0（comiss jb 面=mod<0 不可达）
    →清 bit4＋撤旧节点（`or [node+0x10],0x10000`）＋FUN_6f043260 重插 due=堆钟+mod（mod==0
    →[0x6fb59394] eps 钳——eps 值域沿留，产品承载 0.0 登记面）；非 armed 实 fire→0x6f043c20
    9828 写＋bit1（Extended 周期位）→word14≠0→word[+0x16]←word[+0x14] 重装＋bit4＋撤旧＋
    重插 due=堆钟+120；word14==0→跳过（非分层周期经 FUN_6f0370f0 后检 FUN_6f036450 泛形重
    臂）；bit1==0→FUN_6f0434f0 撤布防＋free。
  - R144 沿留「word[+0x38]≠0 位级」消费对齐＝CTimerWar3+0x38 即 Extended word[+0x14]
    （TIMER-ELAPSED-EV 勘误二；产品=TimerExtRecord 分层字段承载）。
- 落码：
  a) `TimerNode` 新增 `tier: Option<TimerTierChain>{base_014, remaining_016, mod_018,
     armed_bit4}`（节点随行链态；引擎链态在 Extended 对象旗面＝产品节点随行等位注记）。
  b) `timer_start_e0231` 增 tier 参：TimerStart 通道分层臂（N=`soft_f32_to_i32(timeout)/120`
     idiv 形 ≠0→tier 装填＋due=`soft_add(now,120.0)`＋period=120.0；N==0→due=
     `soft_add(now,timeout)`——0x6f0430d0∈FUN_6f0529d0 调用方全域）；TriggerRegisterTimerEvent
     通道＝沿旧面（注册算术未及证据，不猜）。
  c) `fire_one` 分层状态机（armed 逐层递减 wrapping（add si 形）→tier_flip 报告（callback
     形状 Some、分发/9828 抑制）→≠0 泛形重臂 due=soft_add(due,period=120)；==0→延展子节点
     （amount=mod／mod==0 0.0〔eps 沿留〕、due=soft_add(due,amount)、armed=false、period=mod、
     seq 沿承〔引擎 [族+0x50]++ 新 seq＝产品 target 映射沿承注记〕、旧节点 freed＋目标映射
     传递）；非 armed 实 fire→periodic 重装链节点（due=soft_add(due,120)、word16←base、
     armed=true、period=120）/非周期 freed（撤布防 face）。
  d) `TimerExtRecord` 增分层字段（tier_base_014/tier_remaining_016/tier_mod_018）＋slot4/
     slot6 分层公式法（`soft_mul(int_to_f32(N),120)`→`soft_add` 流水线；slot6 门=word16≠0、
     slot4 门=word14≠0——各自尾臂=基类形）；`on_timer_start` 装填（due_time=档位翻转点）。
  e) `on_game_tick` per-fire `rec.due_time=f.due` 同步（链首 due 跟随）＋tier_flip 抑制 9828
     登记写与分发（execute_family1_fire 早退）。
- 验收输入/预期（emu 位级）：
  - E2 等位：slot4(N=2,mod=10)=250.0 bits 0x437A0000；slot6(N=2,due=250,堆钟=100,mod=10)=
    280.0 bits 0x437A0000。
  - E2b 装填等位：timeout=250→N=2、mod=soft_fmod(250.0,120.0)（≈9.99999 位型 0x411FFFF6）、
    due=堆钟+120、period(+8)=120.0、旗面 armed=true。
  - 链行为向量：timeout=250 单发（clock 0 注册）→tier1 翻转（due 120）无 handler→tier2
    翻转（due 240）无 handler→延展子节点 due=240+soft_fmod(250,120)≈250 实 fire（handler
    恰一次）；periodic=真→实 fire 后 word16=2 重装再循环。

### T3-4 soft_add 三面差异向量（契约 4：FUN_6f0529d0 全域标定消费）

- 证据：TIMER-EV2 ⑧＋emu E1（14 向量）：**+0.0+(−0.0)=−0.0／(−0.0)+0.0=+0.0 序不对称**
  （IEEE 两者=+0）；**0.1+0.2=0x3E999999**（截断式少 1ulp——IEEE 0x3E99999A）；**FLT_MAX×2=
  NaN 0x7FFFFFFF**（IEEE=+inf 0x7F800000）；常规域（5.25+1.0=6.25 等）IEEE 同值；精确抵消
  2.5−2.5=+0.0。调用方 130 站/73 函数泛域软加核身份确认（含 FUN_6f036e70/FUN_6f036450/
  0x6f0430d0/0x6f043b70）。
- 落码：产品 `soft_addsub` 核对＝**零改动**（三面已复刻：`ea==0→return 对侧位型` 分支天然
  序不对称；25 位符号有效数窗截断天然 1ulp；指数进位饱和=NaN 形）＋测试向量钉。
- 验收：新测试逐位断言 emu E1 三面＋常规锚（5.25+1.0=6.25 bits 0x40C80000；0.1+0.2 bits
  0x3E999999；FLT_MAX×2 bits 0x7FFFFFFF；±0 序组；2.5−2.5=+0.0）。

### T3-5 登记键值承载（契约 5：ExpiredTimerRegistration 修正候选落定）

- 证据：TIMER-EV2 ④⑤：node+0x1c＝键 0x80204（TimerStart 通道事件键，emu E2b 真跑位级
  0x00080204）；slot3 fire 体 0x6f043c20/25 写 [0x6fb59828]=node+0x1c／[0x6fb59830]=Extended；
  档位翻转早退（0x6f043cee）无此写。
- 落码：`ExpiredTimerRegistration.expiry_value_01c: Option<f32>`→`Option<u32>`（dword 键
  承载——TimerStart 通道实 fire=Some(TIMER_SELF_SUBSCRIPTION_KEY_E0231)=0x80204；tier_flip
  不写）；`runtime.rs` 写站＋结构 doc 精化。
- 验收：`expired_timer_registration_write_station_e0231`（帧移 0.09）断言 Some(0x80204)。

## 未决项（沿留，不在本窗）

- [堆+0x48] 值源维护链（间接寻址域）／[族+0x60] bit6 置站／FUN_6f034f90 data[0] 值域与
  sift 链 1ulp（0x6f031fc0 余段）／slot3 fire 体 FUN_6f0434f0 撤布防深体／0x6f043cac 体级／
  宿主A/B 上游（世界帧驱动侧）／0x6fbb82d4 运行期写方／FloatMini 句柄域宿主链／LoadGame
  恢复真链／0x6f036d80 四微壳 setter vt 槽归属／0x6fb59394 eps 值域（延展 mod==0 钳）。
- 产品建模面登记：handler 内新注册节点不参与同收割重弹（收集先于执行架构面）；延展子节点
  seq 沿承（引擎新 seq [族+0x50]++——target 映射等价注记）；触发器通道注册算术沿旧面。

## 实现范围

触及件：`tick_consumers.rs`（va 注记/TimerNode.tier/FireReport.tier_flip+tier_extend_child/
collect_and_fire 收割形/step_family_with_dt 空转支基/timer_start_e0231 tier 参/
ExpiredTimerRegistration 键值）／`native/timers.rs`（TimerStart 臂 tier 装填）／
`player_trig_geom/timer_unit.rs`（TimerExtRecord 分层字段+公式法+on_timer_start）／
`player_trig_geom_natives.rs`（sync 签名）／`tick_exec/runtime.rs`（执行窗时钟/9828 键值/
tier_flip 早退/due 同步）／`world_state.rs`＋`ai/timer.rs`＋`tests/tick_runtime_e0231.rs`
（tier: None 机械波及）／`tests/jass_tick_exec_e0211_e0231.rs`（期望翻面＋T3-2..T3-5 新测）。

## 验证结果（聚焦口径，全量未跑——多窗口令 2026-12-05）

- **jass_tick_exec_e0211_e0231 30/30**（23 既有沿守/翻面＋7 新测：supply 锚/收割 E3
  等位/执行窗时钟/周期重臂 E6/空转支基/分层钟四件/soft_add 三面）＋同域六套件
  （trigger_journal 5／tick_runtime 33／save_restore 8／battle_fmod 9／AI G12 11／
  worldclock 13）＋lib 内嵌 938/938＝**八组 1047 测 0 红 EXIT=0**。
- 验证环境＝**隔离树**（`git archive HEAD=428c1f97`＋本窗十三件叠加、独立 target、
  testdata Junction）——主目录班中他窗（HUD-W7 game_hud 中途态）挡共享 lib 编译
  （R142/SAVELD-W2 先例）；早前主目录 `cargo check -p war3 --all-targets` EXIT=0
  （HUD-W7 破坏前实跑）＋iso 树 `cargo check -p war3 --all-targets` EXIT=0。
- 基点说明：开工 HEAD=87d87cb1（台账末节 R166）→班中他窗 BLIGHT-W3 落 R167、
  Q8B-EV3 落 R168、HEAD 前移至 428c1f97；**`git diff 87d87cb1..HEAD -- 本窗十三件`
  ＝空**（零牵动，工作树 M 全为本窗改动）→验证数以 428c1f97 基隔离树实跑为准；
  台账号位按先落保号实取 **R169**（R167/R168 已被他窗落库）。
- rustfmt 十三触及件（三 CRLF 工作树件——runtime.rs／player_trig_geom_natives.rs／
  trigger_journal 测试——格式化后行尾恢复，`git ls-files --eol` 终检 w/ 形不变）；
  fmt 后八组复跑同 1047/0 红。
- 勘误波及翻面（同域期望按证据翻，逐处引用 emu 钉）：空转支收割基=值源→cand
  （TIMER-EV2 ②）使 fire 帧距按 chasing 形平移——periodic 用例（r2 零 fire/r3 两
  fire 序翻转/hits 终值 3→2）、timer_start_fires 单发推迟一帧、gate_pause 902 节点
  推迟、expired 登记帧 0.06→0.09、trigger_journal 三测（journal_full_chain 帧
  0.05→0.12、replay 带 0.06/0.07→0.10〔A#2 同收割排空如实钉〕、gate_pause 放行帧
  0.5→0.6）、tick_runtime 两测重臂钉 4.0/2.075→3.0/2.0（emu E6 形）；
  **save_restore 锁步精确升级**＝TIMER-W2「fire 阈值=值源故偏移不受影响」登记面
  前提被 TIMER-EV2 ②（弹出基=cand）证伪→`last_refresh_048` 差分供给暂态随存档
  承载（wire byte 存在旗+float；产品自建观测面非引擎字段＝⑨定谳沿注）＝恢复侧
  cand 轨迹与连续侧全同→族钟偏移「有界 ≤0.2」断言升级为**逐位相等**。
