# TIMER-W4 写码窗：TIMER-EV3 落码契约 F1–F6 六件消费（对局台账 R183 认领——班中让号后实取）

- 日期：2026-12-08。窗口类型：纯消费写码窗（对局线）。台账号位：**R183**（班中让号实取——开工 HEAD=6233232e 末节 R177 认领 R178，落账前重读 HEAD=e6a0be12 末节=R182：班中 HUD-EV8（R178 取证）／Q8B-EV4（R179 取证）／BLIGHT-EV5（R180 取证）／HUD-W9（R181 消费）／Q8B-W3（R182 消费）五窗相继先落保号；本窗 R178 认领未落任何提交＝让号干净，blob 构造前重读核定）。

## 目标

消费 `docs/evidence/e0231.md` 增补（TIMER-EV3，R177）交付的落码契约 **F1–F6** 六件，升级既有产品承载（R130/R154/R169 已落面），零重造。

## 证据 ID 与资源依赖（查库命中即引，零重复取证）

- 主证据：`docs/evidence/e0231.md` 增补（TIMER-EV3）节＋落码契约六条（L1187–1204）。
- 探针/摘要（R177 在档）：`evidence/parsers/probe_e0231_timerev3_{static,emu}.py`（40/40＋19/19 双跑同哈希）→`evidence/summaries/e0231-timerev3-{static,emu}.txt`（static sha256 a99729d8…／emu 164536d5…）。
- 查库命中即引：E-0327 §①（0x6fb593bc=0.1f＋CRT BSS 表）／E-0327 §⑤ D1／E-0310 §⑤（0x6fb59394=1e-4f）／E-0309 增补五（0x38d1b717）／E-0330 G2／TIMER-ELAPSED-EV／E-0253 增补二／E-0269／E-0239／E-0250 事实B。
- 产品现承载（升级对象）：`crates/war3/src/tick_consumers.rs`（TimerDomain/step_family_with_dt/fire_one/collect_and_fire/timer_start_e0231）＋`crates/war3/src/script_runtime/tick_exec/runtime.rs`（on_game_tick/execute_family1_fire）＋`crates/war3/src/script_runtime/tick_exec/native/timers.rs`（native 面/timer_elapsed_e0231）。
- 零 REA job、零 War3.exe 启动/attach、零运行期探针（纯消费令）。

## 证据契约与验收输入/预期（写码前锁定）

- **F1 重基真读法**：重基体 FUN_6f034f90＝`node.due←soft_sub(node.due, 值源)`（EMU2：12.5⊗10.0=2.5=0x40200000 位级；9.9⊗10.0=引擎软核直算位型；data[0] 哨兵 41414141 不变＝分配遗留槽消解）＋`[堆+0x44] tick++`（EMU2 预置 100→101＝重基体内部站）。
  - 产品动作：①`tick_count_044` 翻面——旧读「每步进调用 +1（含暂停帧）／纯产品观测面（引擎步进体无此累加）」勘正：引擎 [堆+0x44]++ 在重基体内＝推进支恰 +1、空转 0／暂停 0／门关 0（T6 pair2 钉＋EM2 位级）。产品 ++ 位置移至推进支（收割后＝重基体调用窗）。②新增 `rebase_family` 显式输入面（堆全节点 due←soft_sub(due,值源)＋tick++，EMU2 位型对拍）。③主链堆平移**不自动挂接**＝未决项（下一轮比较域自洽证据空洞，见未决）。
  - 验收：rebase_family 后堆节点 due 位型==soft_sub 原语直算；tick_count_044 暂停帧断言翻 0（4 处：jass_tick_exec×2、tick_runtime×1、trigger_journal×1）；门关/空转帧 0 维持；推进支 1 维持。
- **F2 堆序真语义**：due 最小堆＋due **相等**才序号（u32）tie-break（ucomiss+test ah,0x44+jnp 相等臂；不等臂 comiss+seta）＝MSVC 惯式；sift 纯指针搬移 due 位型零漂移；pop 返被弹旧根（EM3a 返 eax=旧根位型）。
  - 产品 heap_less/heap_pop 现读法核对：Rust f32 `!=`→IEEE 相等（含 ±0 相等）＝比较语义已合；swap 搬移位型零漂移已合；m==i stop 已合；返 top 原值已合＝**零行为改动，落对拍测试**。
  - 验收（EM3 三向量）：①1ulp 相异对（1.0 vs 0x3F800001）按 due 精确分序、升根位型零漂移、moving(2.0) 落次位；②due 相等→seq tie（seq7 升根、seq100 留位）；③moving(3.0)＜子(8.0)→stop 不换。ucomiss 无序面（NaN）＝产品域 soft 核不产 NaN＝注记登记不建模。
- **F3 值源链**：初装=堆 ctor FUN_6f02c790 `[堆+0x48]←*第1参`，值源初值=[0x6fbb8268]=**300.0f**（CRT thunk FUN_6f001bf0 edx=0x12c，EM7 位型 0x43960000）；维护=四微壳 0x6f036da0/db0/dc0/dd0 `[容器+0x44]←arg`（间接寻址形=[堆+0x48]；静态零引用带界＝运行期间接面）；钟槽旁族 0x6f036de0/df0/e00/e10 `[容器+0x40]←*arg`（指针形）同域注记。
  - 产品动作：值源=显式输入域登记非引擎写方建模（step_family 文档注记升级）＋va 锚表登记（CRT 双 thunk／四微壳／旁族／堆 ctor／值源 BSS 0x6fbb8268）＋常量位型钉（300.0f=0x43960000）。
  - 验收：锚/常量位型测试钉；产品 step_family 供给面注记含 F3 契约锚。
- **F4 宿主A 299 分块**：dt=[0x6fbb82d4]=**299.0f**（CRT FUN_6f001e20 edx=0x12b，EM6 位型 0x43958000）＝分层档块 dt；宿主A 全体=299 分块循环＋尾步进（EM8 t=600→微壳恰 3 调：&BSS×2（299.0/299.0）＋栈局部 &t=2.0）；宿主A/B 上游=GameTick/AsyncIdleTick 事件链＋三站显式配对步进（ecx=0x6fb593bc=**0.1f** 常量，E-0327 §①）。
  - 产品动作：产品当前无宿主A 分块消费位（on_game_tick 供给=值源读数显式输入）＝落注记＋常量锚＋位型钉；299 分块划分=显式输入域模拟测试（测试内以 299.0 常量+soft_sub 对拍 EM8 块序），不进产品库行为面。
  - 验收：299.0f/0.1f 位型钉＋EM8 显式域块序（299.0,299.0,2.0）对拍。
- **F5 eps=1e-4f 翻面**：[0x6fb59394] raw `17 b7 d1 38`＝1e-4f（0x38D1B717；TIMER-EV3 ②TIMER-W3 值域勘正钉）——产品 fire_one 末层延展 `mod==0→0.0 登记面` **翻面为 amount=max(mod, eps)**（EM5 三向量：0.0→1e-4f／5e-5→1e-4f 向上钳／2.0→2.0 不动；EM4b 端到端：new_due=soft_add(堆钟 0.0,1e-4f)=1e-4f 位型）。
  - 产品动作：常量 `TIMER_REARM_EPS_BITS=0x38D1_B717`／`TIMER_REARM_EPS=1e-4`；fire_one 末层延展面 amount 计算翻面；文档注记翻面（旧「值域沿留——产品承载 0.0 登记面」退役）。
  - 验收：EM5 三向量 amount 位型＋EM4b 端到端 new_due 位型（堆钟 0 域）＋EM5 due 域（50.0 堆钟⊗1e-4f=软核位型 0x4248001a）。
- **F6 fire 四臂行为面**：EMU4 四向量对拍 execute_family1_fire FireTarget::Timer 分支（EV2 ⑤ 写站读法维持＝0x6fb59828=node+0x1c 键／0x6fb59830=Extended，产品 ExpiredTimerRegistration 面不动）。
  - 臂A tier-flip（word16 2→1≠0）＝零延展零发火零登记（产品 tier_flip 早退面已承载＝对拍）；臂B 末层 mod==0→延展 amount=1e-4f＋离队旗落真节点＋ext bit4 清（F5 翻面后行为＋child armed_bit4=false 已有＝对拍）；臂C 直发周期→120 重装＋9828/30 写站＋引用计数净零（产品面已有＝对拍）；臂D 末层 mod<0→**jb 直发（无延展）＋清零 one-shot 撤布防＋free**（产品现缺此臂＝**新落**：fire_one 末层 mod_018<0 分支→callback 面＋freed_to_freelist＋tier_flip=false；word16 面未证＝tier_remaining_016=None 不猜）。
  - 验收：四臂 FireReport 面断言＋execute 层 registration 写站差异（A 不写／C·D 写 0x80204 键）。

## 未决项（取证域沿留，本窗不猜）

- 主链重基平移挂接：引擎收割后重基（due 相对化）的**下一轮比较域自洽**（值源域语义＝增量/绝对/混合）在档证据未覆盖——rebase_family 做显式输入面，不自动挂 step 主链。
- 臂D word[+0x16] 写面：EMU4d 未报 word16 处理＝产品 tier_remaining_016=None 不猜。
- TIMER-EV3 沿留五件（slot5 宿主对象身份／FUN_6f035f30 eax／0x6f044500 thunk 上游／0x6fbe40a8 写方域／LoadGame 他机／四微壳运行期调用者）＝取证域，不属本窗。

## 实现范围（文件白名单）

- `crates/war3/src/tick_consumers.rs`（F1 tick 翻面＋rebase_family＋F5 翻面＋F6 臂D＋F3/F4 锚与常量＋注记）
- `crates/war3/src/script_runtime/tick_exec/native/timers.rs`（触及面注记沿守——如 F3/F4 锚引用需要）
- `crates/war3/tests/jass_tick_exec_e0211_e0231.rs`（扩展＋暂停帧断言翻面）
- `crates/war3/tests/tick_runtime_e0231.rs`／`crates/war3/tests/trigger_journal_e0211_e0231.rs`（暂停帧断言翻面——F1 波及）
- 共享文档：docs/evidence/e0231.md（消费注记）＋docs/EVIDENCE.md（E-0231 行 token）＋docs/TRACKS.md（TR-BATTLE 段）＋.zcode/plans/battle-parity-ledger.md（R178 节，BLOBFILE 自 HEAD blob）

## 验证结果

- **定向＋同域（实际输出）**：`jass_tick_exec_e0211_e0231` **35 passed / 0 failed**（30 既有沿守＋新 5：rebase_true_read／heap_order_true_semantics／eps_and_fire_arms／value_source_and_block_dt／execute_arms_registration）；`tick_runtime_e0231` **33/33**；`trigger_journal_e0211_e0231` **5/5**；`save_restore_p2` **8/8**；`battle_fmod_e0330` **9/9**——exit=0 全绿（fmt 后复跑三件再绿）。
- `cargo check -p war3 --all-targets` EXIT=0（触及件零新警告；余警=他窗在途件既有基线族）。
- rustfmt 触及四件幂等（tick_consumers／jass_tick_exec／tick_runtime --check 绿；trigger_journal w/crlf 检出形 rustfmt 后按原行尾机械恢复 CRLF＋套件复跑绿）。
- **三红自纠实录**（首跑至全绿）：①臂B 向量 child 同收割重弹（引擎同形收割循环重装填）＝fires=2 断言翻面＋EM4b 位型经 child 直发 FireReport.due 承载；②EM5 向量阈值错置（堆钟 50 域 vs threshold 1.0）＝改推进支 src=60/cand=60 显式域；③execute 帧序两次实证重推（--nocapture 打印）：帧2=链2 末层延展（非翻转）、帧3=child2 直发＋链1 延展＋child1 重弹直发 fires=3、actions 全 0＝int(0) 传 entry=0 handler 缺席面（直发窗零执行、写站先行）＝断言改 due 序列承载弹序＋registration 帧后断言。
- **消费期发现（未决登记，非阻塞）**：软减核位型分歧面——EMU1/EMU2 在档 `soft_sub(9.9,10.0)=0xBDCCCCCD`（emu 真字节）与产品 E-0250 C3 截断式转录 `soft_addsub` 输出 `0xBDCCCD00` 差 ~51 ulp（对阶截断窗差异域）；12.5−10.0 同指数精确域两通道一致（0x40200000 位钉无分歧）。产品读法=软核单源对合（测试断言即 soft_sub 原语直算对合），引擎 emu 位型差归取证域沿留（0x6f0528b0 与 E-0250 转录对象的逐字节对拍归后续取证窗，纯消费窗不投 job）。
- LNK1104 风暴 12 轮（他窗构建竞争、名单每轮不同）＝`--no-run` 循环配方；jass_tick_exec exe 首轮已链成功后复用零重链；聚焦口径，**全量未跑（多窗口令 2026-12-05）**。
- `evidence_index_format` 实跑被他窗 menuflow 在途件编译错挡（`menuflow/runtime.rs:3895` 字符串 escape 错——菜单线窗 M 态中间态，非本窗文件面，按多窗纪律不代修）；等价承载＝按套件 `split_top_segments`（括号深度感知分段）＋列校验逻辑逐字复刻机械核 **FULL TABLE PASS**（本窗 E-0231 行 token 段 34 字≤45；全表开发/增补/标题列合规）。

## 号位史

开工（HEAD=6233232e PKG-R123；对局台账 HEAD blob=14e5c483 末节 R177）认领 **R178**；班中 HUD-EV8／Q8B-EV4／BLIGHT-EV5／HUD-W9／Q8B-W3 五窗相继先落保号 R178–R182（落账前重读 HEAD=e6a0be12 末节=182 核定），本窗认领未落任何提交＝让号干净，实取 **R183**。他窗在途件（glue/evtrt/timers.rs、menuflow 全家、mpq、render、ai、unit_anim 等十余件）零触碰零卷入。

## 未决项（交后续取证/写码窗）

1. **软减核位型分歧**：`0x6f0528b0`（TIMER-EV3 EMU1/EMU2 真字节）与产品 E-0250 C3 软核转录 `soft_addsub` 在 9.9−10.0 域差 ~51 ulp——需逐字节对拍定位（E-0250 家族内 0x6f0528b0 转录完整性／或 emu 探针向量注入面）。
2. **主链重基平移挂接**：收割后 due 相对化的下一轮比较域自洽（值源域语义）证据空洞——`rebase_family` 保持显式输入面，不自动挂 step 主链。
3. 臂D word[+0x16] 写面（EMU4d 未报＝产品 None 不猜）。
4. TIMER-EV3 沿留五件（slot5 宿主身份／FUN_6f035f30 eax／0x6f044500 thunk 上游／0x6fbe40a8 写方域／LoadGame 他机／四微壳运行期调用者）＝取证域维持。
