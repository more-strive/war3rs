# SPLAT-STRIP-W13 任务记录（2026-12-12，世界渲染线纯消费写码窗，台账 w44 第 77 轮）

## 目标

消费 e22b3bb4（SPLAT-STRIP-EV10，世界渲染台账第 76 轮）增补 EV10 定谳面到
lightning_strip/family_vt 承载（以 docs/evidence/e0313.md 增补（SPLAT-STRIP-EV10）现文
为唯一权威面，任务书概要仅导航）。注记级为主，零新 REA job 零新 E-ID，零行为改动；
证据不闭合项登记未决项不写猜测回退。

## 开工对账（现读为准）

- 动前 sha256sum 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。
- `python -I scripts/window_stage.py sentinel --fix`＝clean（开工 HEAD e22b3bb4）。
- tr-render 前沿实读＝第 76 轮 EV10 e22b3bb4＝任务书快照一致，零转窗顺延。
- e0313.md 增补（SPLAT-STRIP-EV10）节（2045–2085 行）现文全读；末节后无消费注记廿七
  ＝EV10 未被消费非核转窗，不触发 R218/R202 降级交付；认领第 77 轮。
- 产品现文核读：lightning_strip.rs（233 行纯 CRLF）④余额句与 ABSENT_FACES 条 6 仍载
  「s35 A 组 5 站 esi/edi 语义弱证比较消费面沿留（EV9 §E.2 归属窗裁）」＝EV10 首项清账
  对象在位；family_vt.rs（439 行纯 CRLF）E13am 块已有 E13as–E13av（EV9 消费）。
- 班中他窗在途件实读零卷入：WSIM-W14（motion_cluster/motion_footprint/battle 台账/
  tr-battle/e0340/e0250/e0256/e0219/e0261/e0193/e0209/e0323 M 件＋wsim-w14 新件）/
  CAM-EV3（cam-ev3 系新件＋cam-finish-brief）——均不在本窗触及面。

## 证据 ID 与依赖

- 消费：E-0313 增补（SPLAT-STRIP-EV10）§A–§F（摘要
  `evidence/summaries/e0313w-splatstrip-ev10-static.txt` 31/31，sha256
  `4842a960…713f`；job/raw 两件在档）。
- 查库命中即引零重证：E-0231（FUN_6f0380b0 引用句柄槽安装原语＝TRef 型签门同形底座）/
  E-0278（DialogCreate 序列同形底座）/E-0292（FUN_6f02fbf0 分配检查+引用计数交换赋值）/
  E-0310（'msAA' 0x4141736d 在库承载）/E-0213（FUN_6f043700 首参＝周期块址签名对合锚）/
  EV8 §9（xrefs 3653/442 operand-hit 对合源）/W12 grep 产品侧零 s35 体长锚实证。
- 零新 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 实现范围（注记级零行为改动）

1. `crates/war3/src/render/lightning_strip.rs`（233→255 行纯 CRLF 守恒）：模块头 ③
   追加 EV10 消费段（E13aw s35 A 组 5 站消费面定谳＝TRef 型签门获取形＝FUN_6f02fbf0
   edx 实参消费〔EV9 §E.2 销案〕＋五宿主归属 0x6f4c6e10 两表 slot271＋E13ax s35 体长
   记法裁定 54B/20 条＋E13ay EV8 §H3 抽核定谳登记面）；④ 余额句改写（旧「esi/edi 语义
   弱证沿留」句销案→正名句＋三助手运行期触达面沿留归能力域窗〔EV10 §F〕）；
   显式缺席登记面范围句扩 E13aw–E13ay＋余额＝EV8 §I＋EV9 §E＋EV10 §F 沿留；
   ABSENT_FACES 条 6 改写（正名句＋三助手沿留＋EV8 §H3 抽核定谳/余量沿留句；面数 7 不变）。
2. `crates/war3/src/render/lightning_strip/family_vt.rs`（439→470 行纯 CRLF 守恒）：
   E13am 块注记升级——追加 E13aw（五站同构窗＋edx/ecx 实参语义＋五宿主 COL 锚归属＋
   CAbility 域归属＋'whOA'＝CAbilityHealingWave 归能力域窗注记）/E13ax（s35 体 54B/20 条
   裁定＝EV8 过扫粘连记法勘误体例）/E13ay（operand-hit 3586/416＋直压站 105 对/631 站＋
   抽核 24 体零写通含 FUN_6f6773f0 门保护早退体＋覆盖 73%＋签名对合锚四件＋余量沿留）
   三段；登记面不接线尾句原样。
3. `crates/war3/tests/render_splat_strip_e0313.rs`（6325→6480 行纯 LF 守恒，56→57 测试）：
   头部权威面/轮次/验收向量/探针清单扩 EV10；`SUM_W` 常量；`absent_faces_declared`
   resolved 清单增补「s35 A 组 5 站 esi/edi 语义弱证比较消费面沿留」（EV10 §A 清账销案）；
   EV9 套件尾 ABSENT_FACES 断言改销案向；新增 `ev10_e13aw_e13ay_verdicts`（断言全取
   EV10 权威面原文：摘要身份/计数/G0–G6 关键行/详情档八锚/ABSENT_FACES 正名句与
   §H3 登记句/面数 7 维持）。
4. `docs/evidence/e0313.md`（2085→2091 行纯 LF 守恒）：消费注记廿七纯追加（消费范围/
   机械对拍/验证/下一刀四段）。
5. `.zcode/plans/worldrender-parity-ledger.md`（1657→1663 行纯 CRLF 守恒）：第 77 轮节
   纯追加（任务与号位/消费面/登记面/沿留移交四段）。
6. `docs/tracks/tr-render.md`（13 行纯 LF 维持）：前沿行两段式整行替换＝第 77 轮置顶＋
   第 76 轮降前序＋消费注记（定谳面已消费、沿留面原样）＋其余前序原样。
7. 补丁脚本留 `.local/splatstrip-w13/` 不入仓（patch_code/patch_test/patch_docs/
   patch_tracks 四件）。

## 未决项（登记不取证）

- EV10 §F 沿留移交原样接转下一取证窗：§H3 长尾 callee＋352 窗未解直压站（全量闭合归
  后续取证窗或运行期对拍）；三助手 0x6f435a90/0x6f44b210/0x6f459cf0 运行期触达面归
  能力域窗或运行期面；'msAA'/'whOA' 归能力域窗（'whOA' 已具名 CAbilityHealingWave）；
  0x6f7c–0x7d·0x81 域类身份细裁归相应域窗；EV8 §I 余项原样（§H2＝E-0267 未决⑥／
  §H4／§I.5 他机对拍／§I.6 驱动窗）；s10 N 量纲运行期面维持（EV9 §I.5 对拍观察）。
- 本窗零新增未决：产品侧零 s35 体长锚（W12 已 grep 实证）＝E13ax 无写码改动候选。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- 定向套件 `render_splat_strip_e0313`：56→57/57 全绿（新增 ev10_e13aw_e13ay_verdicts；
  测试件按通道硬约束拷 `%LOCALAPPDATA%\Temp\` 子目录执行，cwd=项目根；实际输出
  test result ok）。
- `cargo check -p war3 --lib` EXIT=0 零告警。
- rustfmt --check 触及三件幂等 EXIT=0。
- 行尾守恒：lightning_strip.rs 纯 CRLF 233→255／family_vt.rs 纯 CRLF 439→470／
  测试件纯 LF 6325→6480／e0313.md 纯 LF 2085→2091／台账纯 CRLF 1657→1663／
  tr-render 纯 LF 13 行维持（bare CR/CRLF 交叉均 0）。
- EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；他窗在途件零触碰零卷入。
