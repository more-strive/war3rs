# 任务记录：BATTLE-FOLLOWHIT-W（对账核转窗·零行为改动收班）

日期：2026-12-20。窗口：battle 线写码窗（ZCode 派工体系窗·GLM-5.3-Flash），调度基点 HEAD=3ef5fb247。
本窗即 R590 节（BATTLE-FOLLOWHIT-W2）「接替判死窗 sess_1b301502」所指前身窗本尊：W2 开工判死核态
「零提交零落库零留盘件·无继承件」与本窗在 W2 落库前的实态相符（本窗彼时仅在读档阶段，零写盘）；
本窗续跑复活后按任务书「开工第一步·对账」协议执行，命中即引用即闭。

## 目标（原任务面）

battle 台账 R585 节（BATTLE-CAMFOLLOW-W·2ae1409ee）沿留移交②③消费落码：
② dbl_hit→follow_pan_on_hit 产品 host 挂接（事件管线侧接线）；
③ FUN_6f666d50 位置读产品供给（实体域位置查询·显式输入沿 R583 契约）。

## 对账结论（已被并行窗消费·命中即闭）

台账现读末节链：R585（本任务面出处）→R586（CASTDIFF-EV·cb4336931，闭 R585 沿留①两瞬移面取证）
→R588（CAMDEEP-EV，闭 R586 沿留①②④八体取证）→R589（INPUTEV4）→**R590（BATTLE-FOLLOWHIT-W2）＝
本窗任务面 ②③ 已完整消费落码**（其节明记「R585 沿留②③（＋R586 沿留⑤）就此闭合（运行期半边承
原样）」）→R591（INPUTEV5）→R592（ABILACT-EV）→R593（SLOT5DEEP-EV，现末节）。

R590 落码实态机械核验（全部命中·零缺口）：
- `crates/war3/src/camstate/cam_follow.rs` 符号 5 项 grep 命中：`FN_MAIN_UNIT_GETTER` 0x6f27_2380、
  `FN_MAIN_UNIT_VALID` 0x6f03_7810、`follow_unit_position`（③供给：五门 join＋
  `ManagerTargetCache::refresh(d,false)` force=0）、`RecallHitMainUnitReadings`、`recall_hit_follow`
  （②host：dump `evidence/parsers/_dump/e0260/0x6f376360.c` L185-205 机读序保真）；模块头 UNPROVEN③
  划线闭合注记在档。
- `crates/war3/tests/cam_followhit_e0340_e0328.rs` 在库（7 个 `#[test]`）。
- HEAD blob 四账目档 containment 计数：`docs/evidence/e0340.md` 含「消费注记三十三」1、
  `docs/tracks/tr-battle.md` 含 R590 行 2、`docs/EVIDENCE.md` E-0340 行含「FOLLOWHIT-W2」token 1、
  本台账 R590 节在档。
- 套件实跑（本机·语料 sha256 e04d1716…0c3a 门过）：`cam_followhit_e0340_e0328` **7 passed 0 failed**；
  lib 模块过滤 `cam_follow` **9 passed 0 failed**——与 R590 申报读数逐项相合。
- 全量未跑（多窗口令 2026-12-05）。

## 余项核查（R590 沿留移交逐项归域）

① 运行期接线真身（FUN_6f30df40 读数实际接线）＝运行期他机承原样——本窗红线（运行期验证不落）不自取；
② FUN_6f272380 own-body、③ vt+0x100(0,4) 语义业务名、④ 666d50 z 支深面＝取证面（写码窗零新 REA job，
归取证窗）；⑤ R588 沿留＝CAMDEEP 续棒窗面；⑥ R589 沿留＝INPUTEV4 其窗面。R585 沿留①已由 R586 闭。
**归本窗余项＝零**。

## 证据 ID 与依赖

E-0340（e0340.md:564 FUN_6f34dae0 门链＋消费注记三十二/三十三）、e0260 dump S3 命中支（L185-205）、
e0328.md R583 消费注记（契约源）、E-0254 事实D（FUN_6f666d50）、e0231（FUN_6f30df40 语义）、
台账 R585/R586/R588/R589/R590/R593 各节、tr-battle 前沿 R590 行。零 REA job（写码窗纪律）。
Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a 动前实跑一致。

## 实现范围

零行为改动：零 crates 触碰、零共享档（EVIDENCE/tr-battle/e0340/台账）触碰、零新 REA job、零运行期探针。
本记录为唯一落库件（对账核转检索锚随提交消息）。

## 未决项

无归本窗未决。R590 沿留①–⑥按其节归域承原样。

## 收尾

盘面自产残留清理：本窗读档期临时件 .local_gh.txt/.local_fh.txt/.local_fh2.txt/.local/followhit-w-recon-tmp
删除；他窗在途件（e0271.md M·audio-regchain/sdbhost20 M·flapwalk/slot5deep2 未跟踪件·q2sub ?? 残留）
零触碰零卷入。
