# TIMER-W5 写码窗：TIMER-EV4 落码契约 G1–G5 五件消费（对局台账 R198 实取）

- 日期：2026-12-08。窗口类型：纯消费写码窗（对局线）。
- 开工基线与号位史：开工 `HEAD = 3f9e7d0a`（对局台账末节 `R195`＝INPUT-FHDRV-EV2），初预认 `R196`；班中 `INPUT-W5`（`ced392e1`）先落保号 `R196`、`BLIGHT-W6`（`8b7d1fd4`）先落保号 `R197`，本窗两让顺延干净实取 **`R198`**（提交前重读最新 `HEAD` 核定，三共享档全走 BLOBFILE 字节构造）。
- 并行协作边界：与同批另五窗（`SPLAT-W5`、`MENU-FONT-W`、`UANIM-W7`、`BLIGHT-W6`、`INPUT-W5`）零文件面交集；本窗文件面严限 `crates/war3/src/tick_consumers.rs`（及同级拆分两子模块 `crates/war3/src/tick_consumers/{anchors,battle}.rs`）、`crates/war3/tests/{jass_tick_exec_e0211_e0231, tick_runtime_e0231, trigger_journal_e0211_e0231}.rs`、`docs/evidence/e0231.md`、本任务记录及提交时点 BLOBFILE 构造的三共享档（`docs/EVIDENCE.md`、`docs/TRACKS.md`、`.zcode/plans/battle-parity-ledger.md`）。

## 目标

纯消费 `docs/evidence/e0231.md` 增补（TIMER-EV4，R191）交付的落码契约 **G1–G5** 五件：
1. 将 300s 纪元重基与第二趟收割正式挂接进 `TimerDomain::step_family_with_dt` 推进支主链，并逐位对拍 EM2 双帧全序与 EM2c ε 冲零门；
2. 将臂D 末层 `mod<0` 的 `tier_remaining_016` 从 `None` 占位升格为引擎位钉（非周期 `Some(0)`、周期重装 `Some(chain.base_014)`＋`120.0f` 重插、非分层 `bit4=0` 保持 `None`），对拍 EM4；
3. 以 `crate::math::softfloat` 单源在测试内机械复跑 EM1 21 组定向＋500 组固定种子（`0x20261208`）＝521/521 零分歧，位钉 `9.9 - 10.0 = 0xBDCCCD00` 并销案旧注记「~51 ulp 位型分歧归取证域」；
4. 对拍 `soft_fmod(x, 120.0)` 整除域（14 点精确 `+0.0f`）、正域 `k·120±8ulp`（170 点零负）与负超时 `-130.0` 入分层臂D 位钉（EM3a/b/c）；
5. 在常量/头注中登记 G5 五件零行为静态定谳（CAgentField 体系不建模、不建行为面）。

## 证据 ID 与资源依赖（查库命中即引，零重复取证）

- 主证据：`docs/evidence/e0231.md` 增补（TIMER-EV4，R191，L1253–1396）。
- 摘要与探针（R191 在档，LF 归一 SHA-256 钉）：
  - `evidence/summaries/e0231-timerev4-static.txt`（17/17 PASS，LF sha256 `05db79927bc7b59fe05d3bc0aef5b7910cafaa6d46acea9dbc204200c9e769a7`）← `evidence/parsers/probe_e0231_timerev4_static.py`；
  - `evidence/summaries/e0231-timerev4-emu.txt`（13/13 PASS，LF sha256 `46b2dd2b7968dd121b8d61a0b7b87e4be7c70070094dfffa468f3342464b9491`）← `evidence/parsers/probe_e0231_timerev4_emu.py`。
- 目标二进制身份（在档核定）：`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- 公共单源复用（`docs/CONVENTIONS.md` §1）：`crate::math::softfloat::{soft_add, soft_f32_to_i32, soft_fmod, soft_sub}`（替换 `tick_consumers.rs` 旧转发路径 `crate::world_runtime::softfloat`；`tick_runtime_e0231.rs` 双编译根已有 `mod math::softfloat` 无需改桩）。
- 纯消费纪律：零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉推断；不建 worktree。

## 证据契约与验收输入/预期（写码前锁定）

1. **G1（主链 300s 纪元重基两段收割挂接）**：
   - 依据：`e0231-timerev4-static.txt` G1（四族 `0x6f036e70/6f10/6fb0/7050` call 序同构）＋`e0231-timerev4-emu.txt` EM2a/EM2b/EM2c。
   - 实现：`TimerDomain::step_family_with_dt` 推进支（`src_048 <= cand`）严格执行六步：①`carry = soft_sub(cand, src_048)`＋ε 门（`WALKER_TOL_BITS=0x3556bf95` 冲 `+0.0f`）→②`now_040 = src_048`→③收割① `collect_and_fire(family, src_048)`→④`rebase_family(family, src_048)`（堆内剩余节点 `due ← soft_sub(due, src_048)`＋`tick_count_044 += 1`，`tick_count_044` 标签精化为**纪元跨越计数**）→⑤`now_040 = carry`→⑥收割② `collect_and_fire(family, carry)` 并合并两趟 `fired`；`FireReport` 增 `epoch_044: u32` 记录回调当下纪元号。空转支保持单收割。
   - 验收输入/预期（机械解析自 `e0231-timerev4-emu.txt` EM2）：
     - EM2a 帧 1（初始 `now=295.0, epoch=0, src=300.0, dt=7.0`，节点 N1(1,298.0,单发)/N2(2,299.0,周期 2.5)/N3(3,300.5,单发)/N4(4,305.0,单发)）：`now=2.0`、`epoch=1`、余 2 节点（引擎含 data[0] 哨兵 `count=3`）、`soft_sub(N4.due, now)=3.0`；`fired` 恰 4 条逐位 `(seq, due_bits, epoch)` = `(1, 0x43950000, 0), (2, 0x43958000, 0), (3, 0x3F000000, 1), (2, 0x3FC00000, 1)`（N2 周期 2.5≤dt 7.0 同帧双发）；
     - EM2b 帧 2（`dt=4.0, src=300.0`→`cand=6.0<300.0` 空转支）：`now=6.0`、`epoch=1`、余 1 节点 N2 `due=6.5`（引擎 `count=2`）；`fired` 恰 2 条 `(2, 0x40800000, 1), (4, 0x40A00000, 1)`；
     - EM2c ε 冲零门（`now=1.0, epoch=0, src=1.0, dt=5e-7`）：`now.to_bits()==0x0000_0000`（`+0.0f`）且 `epoch==1`。
2. **G2（臂D `word[+0x16]` 终态位钉）**：
   - 依据：`e0231-timerev4-static.txt` H1 ＋ `e0231-timerev4-emu.txt` EM4a/EM4b。
   - 实现：`fire_one` 臂D（`armed_bit4=true`、`remaining 1→0`、`mod_018 < 0.0`）直达分发面（`0x6f043be4 jb 0x6f043c20`）：
     - 非周期终态（EM4a）：`tier_remaining_016: Some(0)`、`rearmed: false`、`freed_to_freelist: true`、`tier_flip: false`、`tier_extend_child: false`（`FUN_6f0434f0` 零触 word16/bit4，owner 净 −1）；
     - 周期终态（EM4b）：`tier_remaining_016: Some(chain.base_014)`、`rearmed: true`、`freed_to_freelist: false`、`tier_flip: false`、重插节点 `armed_bit4=true`、`remaining_016=chain.base_014`、`due=soft_add(due, 120.0)`、`period=120.0`；
     - 非分层臂D（`bit4=0`，含 `node.tier == None` 与 `armed_bit4 == false && !periodic`）：word16 全程零触，`tier_remaining_016: None`。
   - 验收输入/预期（机械解析 EM4a/EM4b）：EM4a `w14=3, w16=1→0, mod=-1.0` 非周期得 `Some(0)`、堆空、`free_list_count=1`；EM4b 同输入周期得 `Some(3)`、堆留 1 节点 `armed_bit4=true`/`remaining_016=3`/`due=soft_add(due,120.0)`（`0x42F00000`）；非分层 `bit4=0` 得 `None` 且不写 `TimerExtRecord.tier_remaining_016`。
3. **G3（软减 521 向量零分歧销案）**：
   - 依据：`e0231-timerev4-static.txt` F1 ＋ `e0231-timerev4-emu.txt` EM1a/EM1b。
   - 实现与验收：测试内用 `war3::math::softfloat::soft_sub`（即 `soft_addsub(a, b^0x80000000, true)`）机械复跑 EM1 21 组定向＋500 组 Python MT19937 固定种子 `0x20261208` 随机向量（与独立逐指令 `0x6f0528b0` 参照对拍）＝521/521 零分歧；位钉 `soft_sub(9.9, 10.0).to_bits() == 0xBDCCCD00`（小端 `00cdccbd`），更新 `jass_tick_exec_e0211_e0231.rs` 中旧注记「~51 ulp 位型分歧归取证域」并记录 TIMER-EV3 §③ L1126 抄错 `0xBDCCCCCD` 勘误（旧证原文不动）。
4. **G4（`soft_fmod` 整除域与负超时位钉）**：
   - 依据：`e0231-timerev4-static.txt` H2 ＋ `e0231-timerev4-emu.txt` EM3a/EM3b/EM3c。
   - 实现：`timer_start_e0231` 分层门对齐 `0x6f043133..0x6f043153`（`idiv 120`→16 位截断 `u16`→`movzx`→`!= 0`）。
   - 验收：EM3a `k∈{0..=10,100,-1,-2}` 14 点 `soft_fmod(k*120, 120).to_bits()==0x0000_0000`；EM3b `k=1..=10` ±8ulp 170 点全无符号位（`neg_count==0`）；EM3c `timer_start_e0231(0.0, -130.0, false, 1, false, true)` 得 `base_014==0xFFFF`、`remaining_016==0xFFFF`、`armed_bit4==true`、`mod_018.to_bits()==0xC120_0005`（负超时≤−120 非整倍入臂D）。
5. **G5（登记面五件零行为）**：
   - 依据：`e0231-timerev4-static.txt` A1–A5、B1–B2、C1–C2、D1–D2、E1、F1 ＋ `e0231-timerev4-emu.txt` EM5a/EM5b。
   - 实现：在 `crates/war3/src/tick_consumers/anchors.rs` 中以纯常量与头注登记五件（零行为、CAgentField 体系不建模）：①FloatMini 仅 1 槽勘正（`0x6f96fd80`/`0x6f2298f0`，紧邻 Integer COL `0x6fa75f88`）＋`0x6f043d80` CAgentField 19 类 `slot3`＋`NIpse::CRlAgent`(`0x6f952834`)/`CAgentBaseAbs`(`0x6f95288c`) `+0x58` `CDynTable`（含 B1/B2 翻案销案注记）；②`0x6f0444e0` CListener 4 类 `slot2` 清理链＋尾跳 `0x6f044500→0x6f043e10`（EM5b 静态可达）；③`0x6fbe40a8`(195R/1W@`0x6f02d620`∈`0x6f02d4d0`) 与 `0x6fbe40a4`(4W) 双槽写方域；④八微壳 `0x6f036da0..e10` 全 DLL `434,027` 项 `.reloc` 六通道全零死模板定性；⑤NLZ `FUN_6f052b50`＝`bsr` 逐指令对合。
   - 验收：测试锁定 G5 全组常量锚并与 `e0231-timerev4-static.txt` 机械解析值一致。
6. **既有测试旧断言波及核对**：
   - 逐处核对 G1/G2 波及的 `tick_runtime_e0231.rs`、`trigger_journal_e0211_e0231.rs`、`jass_tick_exec_e0211_e0231.rs` 旧断言（全为旧未挂接 `rebase_family` 导致的坐标未平移或臂D `None` 占位），逐处更新并附 G1/G2 证据注记。

## 实现范围

- `crates/war3/src/tick_consumers.rs`（G1/G2 落码、软浮点切 `crate::math::softfloat`、拆分 `mod anchors;` / `mod battle;` 并全量 `pub use` 保 API 兼容）
- `crates/war3/src/tick_consumers/anchors.rs`（原 `va` 锚表与族布局常量迁入＋G5 五件零行为登记常量/头注）
- `crates/war3/src/tick_consumers/battle.rs`（原 `BattleTickDomain` 自包含迁出，使 `tick_consumers.rs` 回落至千行以内）
- `crates/war3/tests/jass_tick_exec_e0211_e0231.rs`（G1–G5 新测试＋双摘要 LF sha256 机械钉与解析＋受 G1/G2 波及旧断言翻面注记）
- `crates/war3/tests/tick_runtime_e0231.rs`（受 G1 主链重基挂接波及的 2 处旧断言核对更新）
- `crates/war3/tests/trigger_journal_e0211_e0231.rs`（受 G1 主链重基挂接波及的 2 处旧断言核对更新）
- 账目：`docs/evidence/e0231.md`（消费注记二十二）＋三共享档 BLOBFILE 构造。

## 未决项（沿留归取证域／他机，本窗不猜不建）

- 跨调用 `[堆+0x48]` 值源写方运行期域（四微壳六通道全零为死模板，动态计算调用面维持不猜）；
- `CRlAgent` 事件遍历六路 `case1..5` 深体（已有 R194 `BLIGHT-EV6` 互馈推进，属 Agile/Ipse 域非定时器域）；
- `RangeListener` 内部范围对象族、`ProjectilePosition::slot3`、`AGILE_DATA` 16 枚 `AgileAgentQuery` 消费域、Ipse 队列旗组 `{+0x60,+0x108,+0x1b0}` 上游暂停调用方（交叉 E-0213）；
- `LoadGame` 族钟恢复真链（维持他机登记不取）；
- `TimerDomain` 宿主侧 `step_family` 供给模型与引擎固定 300.0f 纪元周期调用方式的跨帧适配（当前 `step_family_with_dt` 已完全 1:1 复刻引擎 `FUN_6f036e70`，`step_family` 保持供给包装语义）。

## 验证结果

- 构建缓存与隔离口径：`CARGO_TARGET_DIR=.local/timerw5-20261208/target`＋`CARGO_NET_OFFLINE=true`。因并行窗 `MENU-FONT-W` 当时在主工作树处于 `mapload/wts.rs`／`menuflow/options_widgets.rs`／`font/misc_ui.rs` 中间态（按多窗纪律严禁代修），以 `git archive HEAD`（基 `8b7d1fd4`，非 git worktree）展开至 `.local/timerw5-20261208/iso` 并仅覆写本窗 6 件 Rust 文件实跑验证（测试用临时 `testdata` 联接于 `finally` 块即时 `rmdir` 摘除，收尾清理 `iso` 目录）。
- 指定 6 项定向套件（实际输出，**112/112 PASS，0 FAIL**）：
  - `jass_tick_exec_e0211_e0231`：**40 passed; 0 failed**（35 既有沿守＋新 5：`timer_ev4_summary_pins_and_g5_anchors_e0231`、`timer_ev4_g1_epoch_rebase_two_pass_em2_e0231`、`timer_ev4_g2_arm_d_word16_em4_e0231`、`timer_ev4_g3_soft_sub_521_zero_diverge_em1_e0231`、`timer_ev4_g4_soft_fmod_divisible_and_neg_timeout_em3_e0231`）
  - `tick_runtime_e0231`：**33 passed; 0 failed**
  - `trigger_journal_e0211_e0231`：**5 passed; 0 failed**
  - `worldclock_e0231`：**13 passed; 0 failed**
  - `chain_live_e0231`：**10 passed; 0 failed**
  - `battle_state_e0211_e0231`：**11 passed; 0 failed**
- 邻接 4 项同域回归（排除 G1/G2 隐性波及，**35/35 PASS，0 FAIL**；10 套件合计 **147/147**）：
  - `battle_fmod_e0330`：**9 passed; 0 failed**
  - `save_restore_p2`：**8 passed; 0 failed**
  - `world_entry_e0231`：**10 passed; 0 failed**
  - `world_entry_script_e0231`：**8 passed; 0 failed**
- 静态检查与格式：
  - `cargo check -p war3 --lib`：EXIT=0（本窗 `tick_consumers/{mod,anchors,battle}.rs` 零错误零警告）；
  - 单文件 `rustfmt --edition 2021 --check`（本窗全部 6 件 Rust 文件）：EXIT=0 零差异；
  - `evidence_index_format`（对本窗 `EVIDENCE.md.blob` 实跑）：**5 passed; 0 failed**（EXIT=0）。
- **全量未跑（多窗口令 2026-12-05）**。
