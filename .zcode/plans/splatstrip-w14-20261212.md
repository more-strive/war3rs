# SPLAT-STRIP-W14 任务记录（2026-12-12，世界渲染线纯消费写码窗，台账 w44 第 79 轮）

## 目标

消费 e9a833ad（SPLAT-STRIP-EV11，世界渲染台账第 78 轮）增补 EV11 定谳面到
lightning_strip/family_vt 承载（以 docs/evidence/e0313.md 增补（SPLAT-STRIP-EV11）现文
为唯一权威面，任务书概要仅导航）。注记级零行为改动；零新 REA job 零新 E-ID；
证据不闭合项登记未决项不写猜测回退。

## 开工对账（现读为准）

- 动前 certutil 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。
- `python -I scripts/window_stage.py sentinel --fix`＝clean（开工 HEAD cf88db85）。
- tr-render 前沿实读＝第 78 轮 EV11 e9a833ad＝任务书快照一致；台账末节实读第 78 轮
  ＝顺延认领第 79 轮（班中无撞号）。
- e0313.md 增补（SPLAT-STRIP-EV11）节（2092–2140 行）现文全读；末节后无消费注记廿八
  ＝EV11 未被消费非核转窗，不触发降级交付。
- 产品现文核读：lightning_strip.rs（254 CRLF）③ EV10 消费段＋④ 余额句＋ABSENT_FACES
  条 6「余量＝长尾 callee＋352 窗未解直压站沿留…（EV10 §F.1）」在位＝EV11 清账对象
  在位；family_vt.rs（469 CRLF）E13am 块已有 E13aw–E13ay（EV10 消费）。
- 班中他窗在途件实读零卷入：battle EV17 消费窗（objdb/unit_attrs 系/motion_cluster/
  e0250/e0340 M 件）／CAM 窗（world_build.rs/cam-finish-brief＋班中新增 terrain.rs/
  windowed.rs M 件）／compiler 窗（script_runtime/compiler 系四件）／audio 取证窗
  （audio-asset-ledger/tr-audio/e0221/audio-ev11 系新件）／menu 取证窗（班中 ev18/ev25
  系 evidence 新件）——均不在本窗触及面，零触碰零卷入。

## 证据 ID 与依赖

- 消费：E-0313 增补（SPLAT-STRIP-EV11）§A/§B/§C（摘要
  `evidence/summaries/e0313x-splatstrip-ev11-static.txt` 20/20，sha256 `5034441c…3c0a`；
  job/raw 各一件在档）。
- 查库命中即引零重证：E-0213（FUN_6f043700 首参＝周期块址＝长尾最高频 37 站 callee
  对合锚）／EV8 §C（FUN_6f6b1660 param_2＝缩放系数实参形互证）／EV8 §9（operand-hit
  3586/416 对合源）／EV10 G5.2（105 对/631/352 配对源）／E-0267（未决⑥现读）／
  EV9 §B（s10 值域谱句）。
- 零新 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 实现范围（注记级零行为改动）

1. `crates/war3/src/render/lightning_strip.rs`（254→274 CRLF 守恒）：模块头 ③ 追加
   EV11 消费段（〔EV11 §A〕§H3 长尾 37 体零写通＋regex (?!=) 记法精化＋G5.4 勘正
   定谳＋门族扩员 0x6f64bfb0/0x6f209f40＋覆盖 604/631 95%＋27 个 1 站对沿留；
   〔§B〕352 站分类闭合＝间呼 343 32 形谱＋jmp 前向 8＋jmp 回边 1＋尾跳 9 站同体；
   〔§C〕CEventTimerEvent 域归属＝产品不建模·后续归事件域窗）；④ 余额句三助手句加
   「EV11 §D 维持」注；缺席登记面范围句扩 EV11 §A–§G＋余额改 EV11 §D–§G；
   ABSENT_FACES 条 6 改写＝旧「余量＝长尾 callee＋352 窗未解直压站沿留归后续取证窗
   或运行期对拍（EV10 §F.1）」句销案→长尾清账 95%＋27 个 1 站对沿留＋352 分类闭合
   ＋CEventTimerEvent 域归属（面数 7 维持）。
2. `crates/war3/src/render/lightning_strip/family_vt.rs`（469→497 CRLF 守恒）：E13am
   块注记升级——EV11 §A/§B/§C 三段（长尾写通核/记法精化/门族扩员＋间呼形谱/尾跳
   同体/COL-TD join 域身份＋三松散站盲区）；登记面不接线尾句原样。
3. `crates/war3/tests/render_splat_strip_e0313.rs`（6488→6644 行 LF 守恒，57→58 测试）：
   头部权威面/轮次/验收向量/探针清单扩 EV11；`SUM_X` 常量；`absent_faces_declared`
   resolved 清单增补「长尾 callee＋352 窗未解直压站沿留归后续取证窗或运行期对拍
   （EV10 §F.1）」（EV11 §A/§B 清账销案）；新增 `ev11_h3_tail_352_verdicts`（断言全取
   EV11 权威面原文：摘要身份/计数 20/零 FAIL/G0 基线/G1 复现双行/G2 分类三行＋形谱
   计数行/G3 尾跳同体双行/G4 零写通＋95%＋门族三行/G5 域身份＋盲区双行/G6 维持行/
   详情档 §A/§B/§C 八锚/产品 ABSENT_FACES 四锚/面数 7 维持）。
4. `docs/evidence/e0313.md`（2140→2146 行纯 LF 守恒）：消费注记廿八纯追加（消费范围/
   机械对拍/验证/下一刀四段）。
5. `docs/tracks/tr-render.md`（13 行纯 LF 维持）：前沿行整行替换＝第 79 轮置顶＋第 78
   轮降前序＋消费注记前插（「本段下一刀＝EV11 登记面注记级对齐候选已由第 79 轮消费
   落注…」）＋第 77 轮以远前序原样。
6. `.zcode/plans/worldrender-parity-ledger.md`（1670→1676 CRLF 守恒）：第 79 轮节纯追加
   （任务与号位/消费面/登记面/沿留移交四段）。
7. 补丁脚本留 `.local/splatstrip-w14/` 不入仓（patch_code/patch_docs/dedup_fv/fix_tr77
   ＋logs）。

## 未决项（登记不取证）

- EV11 新余量沿留原样接转：§H3 长尾 27 个 1 站对（登记面余量，运行期对拍可一并
  覆盖）；三助手 0x6f435a90/6f44b210/6f459cf0 运行期触达面归能力域窗；'msAA'/'whOA'
  归能力域窗（'whOA' 已具名 CAbilityHealingWave）；EV8 §I 余项原样（§H2＝E-0267
  未决⑥／§H4／§I.5 他机对拍／§I.6 驱动窗）；s10 N 量纲运行期面；CEventTimerEvent
  域后续消费归事件域窗。
- 本窗零新增未决：消费面全为 EV11 已定谳登记面，注记级落注零行为改动。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- `cargo check -p war3 --lib` EXIT=0（17.31s；构建锁排队正常）零告警。
- 套件 `render_splat_strip_e0313`：**57→58/58 全绿**（新增 ev11_h3_tail_352_verdicts；
  实际输出 `test result: ok. 58 passed; 0 failed`，EXIT=0；首轮 fmt 前 58/58＋fmt 归一后
  终读 58/58；隔离通道 .local/run_test_temp.sh＝--features render,fontraster，exe 拷
  /tmp 执行 cwd=项目根）。
- 同域回归：battle_fx_env_e0313 8/8＋battle_fx_env_e0313b 8/8＋battle_fx_env_e0313c
  6/6＋battle_fx_env_e0313d 12/12＋battle_fx_env_e0313e 7/7（41/41）＋
  render_splat_e0300 16/16 全绿零回归＋evidence_index_format（e0313.md 廿八注记追加
  后索引纪律零回归）。
- rustfmt 触及三件：lightning_strip.rs/family_vt.rs 首跑 --check 幂等 CLEAN；测试件首跑
  红＝手写长行折行与 rustfmt 规则差·当场应用归一后复查幂等 CLEAN·LF 保持
  （6631→6644 行）。
- 行尾守恒（bare CR/CRLF 交叉均 0）：lightning_strip.rs 纯 CRLF 254→274／family_vt.rs
  纯 CRLF 469→497／测试件纯 LF 6488→6644／e0313.md 纯 LF 2140→2146／台账纯 CRLF
  1670→1676／tr-render 纯 LF 13 行维持。
- EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；他窗在途件零触碰零卷入。

## 沿留移交（第 80 轮起）

EV11 新余量＝§H3 长尾 27 个 1 站对（登记面余量·运行期对拍可一并覆盖）＋EV10 §F 余额
维持（三助手运行期触达面归能力域窗／'msAA'/'whOA' 归能力域窗／EV8 §I 余项原样／
s10 N 量纲运行期面维持）＋CEventTimerEvent 域后续消费归事件域窗。
