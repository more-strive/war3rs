# SPLAT-STRIP-W15 任务记录（2026-12-12，世界渲染线纯消费写码窗，台账 w44 第 81 轮）

## 目标

消费 65b4803b（SPLAT-STRIP-EV12，世界渲染台账第 80 轮）增补 EV12 定谳面到
lightning_strip/family_vt 承载（以 docs/evidence/e0313.md 增补（SPLAT-STRIP-EV12）现文
为唯一权威面，任务书概要仅导航）。注记级零行为改动；零新 REA job 零新 E-ID；
证据不闭合项登记未决项不写猜测回退。

## 开工对账（现读为准）

- 动前 certutil 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。
- 开工 HEAD `0ce7ec2f`（MENU-W15 落库后）；git status 盘面 M 件＝windowed.rs＋
  terrain_overlay/plan.rs＋cam-finish-brief 新件＝CAM 窗域在途，零触碰零卷入；
  任务书快照所列并行窗（AUDIO-W14/MENU-W15/WSIM-W18/compiler 系）班中已收口落库，
  触及件与本窗七件零交集。
- tr-render 前沿实读＝第 80 轮 EV12 65b4803b＝任务书快照一致；台账末节实读第 80 轮节
  ＝顺延认领第 81 轮（班中无撞号）。
- e0313.md 增补（SPLAT-STRIP-EV12）节（2147–2192 行）现文全读；末节后无消费注记廿九
  ＝EV12 未被消费非核转窗，不触发降级交付。
- 产品现文核读：lightning_strip.rs（274 CRLF）③ EV11 消费段＋④ 余额句＋ABSENT_FACES
  条 6「＝写通核覆盖 604/631 站（95%），余量＝27 个 1 站对沿留（运行期对拍可一并
  覆盖）」在位＝EV12 清账对象在位；family_vt.rs（497 CRLF）E13am 块已有 EV11 §A/§B/§C。
- 零 REA job（桥未触碰）；零 War3.exe 启动/attach；零运行期探针；零视觉判读；
  零 unicorn/执行台。

## 证据 ID 与依赖

- 消费：E-0313 增补（SPLAT-STRIP-EV12）§A/§B/§C（定谳面）＋§D/§E（维持核登记面）；
  摘要 `evidence/summaries/e0313y-splatstrip-ev12-static.txt` 27/27，sha256
  `0734235034dc494318869770f3866502d4c0a6c39c6f807444dbd1e07adfab7a`；job/raw 各一件
  在档（`evidence/jobs/e0313y-splatstrip-ev12-a.json`／raw `4b7dfbbc…ad35`）。
- 查库命中即引零重证：EV8 job j raw（站清单源）／EV10 G5.2＋EV11 G1（105 对/631/352
  配对源双复现）／EV11 G4.4（singles 口径＝JOB24＋≥2 站 callee 双排除）／EV11 G4.5
  （门族 FUN_6f6773f0/0x6f64bfb0/0x6f209f40）／EV8 §C（FUN_6f6b1660 param_2 缩放系数
  实参形）／EV10 §B（'whOA'＝CAbilityHealingWave／'msAA'＝E-0310 在库承载）／
  E-0267（未决⑥现读）／EV9 §B（s10 值域谱句）。
- 零新 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 实现范围（注记级零行为改动）

1. `crates/war3/src/render/lightning_strip.rs`（274→297 CRLF 守恒）：模块头 ③ 追加
   EV12 消费段（〔§A〕§H3 静态全闭销案＝27 个 1 站对逐体写通核 0＋覆盖 631/631
   （100%）＝EV11 余量句销案＋广义交叉核 dat_param＝配对槽 27/27 全等＋真写通 0；
   〔§B〕值传播 5 体 6 处＝0.0f 值拷贝＋转递面沿留＋门族第三枚 0x6f6053c0；〔§D〕
   EV10 §F 余额维持核；〔§E〕CEventTimerEvent 域归属现读维持）；④ 余额句三助手句加
   「EV12 §D 维持」注；缺席登记面范围句扩 EV12 §A–§F＋余额改 EV12 §F；ABSENT_FACES
   条 6 改写＝旧「余量＝27 个 1 站对沿留（运行期对拍可一并覆盖）」句销案→631/631
   （100%）静态全闭销案句（残余＝运行期对拍面 §I.5 归他机）＋值传播/转递面登记＋
   门族第三枚（面数 7 维持；旧 95% 句以积累句形式保留＝W14 先例，历史测试断言
   零改动续绿）。
2. `crates/war3/src/render/lightning_strip/family_vt.rs`（497→526 CRLF 守恒）：E13am
   块注记升级——EV12 §A/§B/§C 三段（singles 推导＋27 体写通核 0＋100% 全闭；广义
   交叉核 dat_param 全等＋值传播 reg=eax 形＋读形用法面＋转递面；门族第三枚分支门
   比较读形＋门族累计四枚）；登记面不接线尾句原样。
3. `crates/war3/tests/render_splat_strip_e0313.rs`（6644→6775 行 LF 守恒〔fmt 归一后
   终值〕，58→59 测试）：头部族谱/轮次/权威面/验收向量/探针清单扩 EV12；`SUM_Y`
   常量；`absent_faces_declared` resolved 清单增补「余量＝27 个 1 站对沿留（运行期
   对拍可一并覆盖）」（EV12 §A 清账销案）；新增 `ev12_h3_full_closure_verdicts`
   （断言全取 EV12 权威面原文：摘要身份/计数 27/零 FAIL/G0 基线/G2.1 singles 推导/
   G3.4 job 全在档/G4.1 写通核 0/G5.1–G5.3 广义交叉核三行/G6.1 门族第三枚/G7.1·G7.4
   维持核/G8.1 覆盖 631/631 行/详情档 §A/§B/§C 九锚/产品 ABSENT_FACES 四锚/面数 7
   维持）。
4. `docs/evidence/e0313.md`（2192→2198 行纯 LF 守恒）：消费注记廿九纯追加（消费范围/
   机械对拍/验证/下一刀四段）。
5. `docs/tracks/tr-render.md`（13 行纯 LF 维持）：前沿行整行替换＝第 81 轮置顶＋第 80
   轮降前序＋落注括注前插（「本段下一刀＝EV12 登记面注记级对齐候选已由第 81 轮
   SPLAT-STRIP-W15 消费落注…」）＋第 79 轮以远前序原样。
6. `.zcode/plans/worldrender-parity-ledger.md`（1681→1687 CRLF 守恒）：第 81 轮节纯
   追加（头部段＋任务与号位＋消费面＋登记面＋沿留移交五段）。
7. 补丁脚本留 `.local/splatstrip-w15/` 不入仓（patch_code/patch_test/patch_shared/
   fix_tr＋logs；patch_shared 首跑 e0313 基点断言红＝自己算术笔误 2146→2192 当场改钉，
   自检红先核自己钉值先例）。

## 未决项（登记不取证）

- EV12 §F 沿留原样接转：EV10 §F 余额维持（三助手 0x6f435a90/6f44b210/6f459cf0 运行期
  触达面归能力域窗〔死码候选不裁〕／'msAA'/'whOA' 归能力域窗〔'whOA' 已具名
  CAbilityHealingWave；E-0310 系后续窗消费〕／EV8 §I 余项原样〔§H2＝E-0267 未决⑥归
  E-0267 域窗／§H4／§I.5 他机对拍／§I.6 驱动窗〕／s10 N 量纲运行期面维持〔§I.5 对拍
  观察归他机〕）；CEventTimerEvent 域后续消费归事件域窗；§H3 运行期对拍面（§I.5 归
  他机）；值传播面/转递面域窗按需消费（登记面已闭合）。
- 本窗零新增未决：消费面全为 EV12 已定谳登记面，注记级落注零行为改动。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- `cargo check -p war3 --lib` EXIT=0（15.90s；构建锁排队正常）零告警。
- 套件 `render_splat_strip_e0313`：**58→59/59 全绿**（新增 ev12_h3_full_closure_verdicts；
  实际输出 `test result: ok. 59 passed; 0 failed`，EXIT=0；隔离通道
  `.local/run_test_temp.sh`＝--features render,fontraster，exe 拷 /tmp 执行 cwd=项目根）。
- 同域回归：battle_fx_env_e0313 8/8＋battle_fx_env_e0313b 8/8＋battle_fx_env_e0313c
  6/6＋battle_fx_env_e0313d 12/12＋battle_fx_env_e0313e 7/7（41/41）＋
  render_splat_e0300 16/16＋evidence_index_format 6/6 全绿零回归。
- rustfmt 触及三件：lightning_strip.rs/family_vt.rs 首跑 --check 幂等 CLEAN；测试件
  首跑红＝手写长行折行与 rustfmt 规则差·当场应用归一后复查幂等 CLEAN·LF 保持
  （6774→6775 行）。
- 行尾守恒：lightning_strip.rs 纯 CRLF 274→297／family_vt.rs 纯 CRLF 497→526／测试件
  纯 LF 6644→6775〔fmt 归一后终值〕／e0313.md 纯 LF 2192→2198／台账纯 CRLF
  1681→1687／tr-render 纯 LF 13 行维持（bare CR/CRLF 交叉均 0）。
- EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；他窗在途件零触碰零卷入。

## 沿留移交（第 82 轮起）

EV12 §F 沿留原样接转＝EV10 §F 余额维持（三助手运行期触达面归能力域窗／'msAA'/'whOA'
归能力域窗／EV8 §I 余项原样〔§H2＝E-0267 未决⑥／§H4／§I.5 他机对拍／§I.6 驱动窗〕／
s10 N 量纲运行期面维持）＋CEventTimerEvent 域后续消费归事件域窗＋§H3 运行期对拍面
（§I.5 归他机）＋值传播面/转递面域窗按需消费（登记面已闭合）。
