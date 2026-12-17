# BATTLE-FLAGBIT-EV 任务记录（battle 台账 R460，2026-12-17）

## 目标

续棒令第六刀（R459 落库 8749ca9e 后自任接续）：battle 台账末节 R459 沿留①＝**FUN_6f10c440 阈值比较双支旗站全形**（精化 R459「tween 注册站」记法）。纯取证零码零 REA job（零桥 capstone PE 直读）。

## 对账与取号

- fetch 后 HEAD=origin/main=c2aad82d（battle 台账末节仍 R459）＝**取号 R460 零撞号**。
- 查库先行：FUN_6f10c440 全库零在档＝空洞成立＝零桥 capstone 补证。

## 定谳要点（详 docs/evidence/e0213.md 增补五节）

**FUN_6f10c440 [0x6f10c440,0x6f10c491) 81B·双支 ret 4＝阈值比较双支旗站**（精化 R459「tween 注册站」记法——阈值判别旗面·非 tween 注册）：第二参解引 float vs [0x6fb59478] 阈值常量（comiss/jb 门@0x6f10c451）——≥支＝`or [this+0x4c],0x10000`＋域对象（[ecx+0x1c]）`[+0x10]|=1`＋FUN_6f109e40(0,0x6fbc5fcc 常量槽址) 通知 ret；<支＝`and [this+0x4c],0xfffeffff` 清位＋域对象 `[+0x10]&=~1`＋FUN_6f109e40(0,值指针 edx) 通知 ret——置位/清位双支＋通知分发（与 R459 §E1 FUN_6f10c8c0 臂4 汇合点对合＝阈值判别旗面·FUN_6f109e40 通知站 callee 面沿留）。

## 消费契约

相机滚动 tween 域产品对拍：FUN_6f10c440＝阈值旗站（置位/清位 bit0x10000＋通知分发）——[0x6fb59478] 阈值常量数值域＝运行期按需。

## 未决项

FUN_6f109e40 通知站 callee 面体级＝按需；[0x6fb59478] 阈值常量与 [0x6fbc5fcc] 常量槽址数值域＝运行期/按需；FUN_6f0d2370 体级＝R453/R455 沿留③原样；R346⑨b/c 运行期件原样。

## 实现范围

纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰。新增件：evidence/parsers/probe_battle_flagbit_ev.py、evidence/summaries/battle-flagbit-ev.txt、.zcode/plans/battle-flagbit-ev-20261217.md（本件）。共享档增量（BLOBFILE 自 HEAD blob c2aad82d 纯 LF·显式 --base）：docs/evidence/e0213.md（增补五·+9 行）、.zcode/plans/battle-parity-ledger.md（R460 节·+8 行）、docs/tracks/tr-battle.md（R460 前沿行置顶·+1 行）。工作件留 .local/battle-settleval-ev/ 不入仓。

## 验证结果（实际输出）

- 探针：`python -I evidence/parsers/probe_battle_flagbit_ev.py` → **TOTAL 9 checks: 9 PASS / 0 FAIL**；`--write` 双跑＋`--check` 复跑同哈希 sha256 `ed39275269ce0f666d36803789945b75c66dcc89e463604ad1ba61864cefac61`。
- 自检红一轮 1 笔自身检查式缺陷（extent 窗 ret 三字节跨窗四度复发＝窗=体长+3 恒等式）修正，机器读数为准，钉值零改动。
- cargo 面不适用（纯取证零 crates）；全量未跑（多窗口令）。
- 行尾守恒：三共享档 BLOBFILE 纯 LF 增量（+9/+8/+1），UTF-8 合法＋尾字节完整，显式 --base，提交前重 fetch。
