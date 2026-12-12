# EVIDENCE-INDEX-W6 任务记录（2026-12-12）

EVIDENCE 索引欠行补登窗（续 INDEX-W5 `c14a9b3b` 基线）。纯登记面：零 REA job、零新 E-ID、零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 目标

按「查库→登记」闭环把 W5 基线（c14a9b3b）之后落库的详情档增量回填 `docs/EVIDENCE.md` 索引行，并同步 `docs/TRACKS.md` 总览指针行。

## 开工对账

- 基准哈希动前 certutil 安全形实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。
- 哨兵 clean；`git fetch origin` 成功，本地领先 origin 零外来基。
- **班中基点前移四窗**（本窗开工对账与作业期间现读，均已收班落库）：`059ed7d1`（E-0340EV2 对局线纯取证窗）、`90961d10`（AUDIO-W9 音频消费窗）、`10f4727d`（WSIM-W9 对局消费窗）、`19ee850d`（AUDIO-W10 音频对账消费窗，轮 25；其提交明注「索引 token 归收班窗＝EVIDENCE-INDEX-W6 域零触碰」＝指定本窗登记）。任务书快照的「在途窗勿预登」三项（WSIM-W9/AUDIO-W9/E-0340EV2）全部转为已收班＝欠行判定以盘面 diff 终态为准，全数纳入补登。
- **冻结口径**：本窗欠行 sweep 收敛于 HEAD=19ee850d；其后再落库窗的 token 归下一登记窗（多窗高峰顺延惯例）。

## 欠行清单（判定链：`git diff c14a9b3b..HEAD -- docs/evidence/` 穷尽）

diff 命中三档零索引 token：e0231.md(+13)／e0279.md(+99)／e0340.md(+69)。任务书「已知欠」陈旧项按盘面校正（零重复补登）：

- battle R247 E-0340 新档行：W4 `f625f7b3` 已补（本窗零重复）。
- battle R248 WSIM-EV12（E-0231 WS32 系／E-0250 ε 勘误）：W5 `c14a9b3b` 已补（零重复）。
- menu R201 MENU-EV21（E-0277 增补注／E-0287 增补F）：W5 已补（零重复）；E-0338 未决 6 收口 token 依 W5 裁定维持零加（e0338.md 盘面零改动，其归属窗自理）。
- audio 轮 22 增补⑲／轮 23 增补⑳ token：已在 E-0279 格内（任务书「已知欠」项陈旧）。
- R249 WSIM-W9：本窗开工对账时仍为在途（e0231.md 盘面 M），按任务书勿预登；班中其收班落库（10f4727d）后即转为欠行纳入①。

实欠四 token＋TRACKS 指针三行：

1. **E-0231 开发列**：`WSIM-W/W2–W8` → `WSIM-W/W2–W9` 扩展（10f4727d 消费注记八＝WS31①-⑦＋WS32 定谳面消费落 world_sim_sub 注记/登记面）；同段 `TIMER-W5＝TIMER-EV4 契约五件消费落码` 剥 `（12-08）`（日期在档 e0231.md:1398 消费注记二十二节头）＝格 99→92（原格近顶 100 上限）。
2. **E-0279 开发列**：`AUDIO-W4消费SplatKeys` 并入消费落码组（轮 16 消费注记五＝SplatKeysRegistry 落码、soundinfo/splatkeys.rs 在档，并入「消费落码」组准确）＋新增 `AUDIO-W7/W8/W9/W10消费注记八-十一`（e12f8f19 消费注记九／90961d10 消费注记十／19ee850d 消费注记十一）＝格 93→89。
3. **E-0279 增补列**：新增 token `AUDIO-REG-FIX-W勘误注记一`（810c5b45＝EV8 摘要件补写定稿＋ChannelVolume 类型码数组 [3,4] UNPROVEN→定谳）；旧段裸 token 压缩（均先核在档可溯零信息损失）：EV6 `（12-12）` 剥（台账轮 20＋tr-audio 前沿在录）、⑲①-⑤／⑳①-⑥ 子范围剥（e0279.md 增补⑲①..⑤／⑳①..⑥ 节头在录）、`FUN_6f339390 callers 勘误` 去 `callers `（e0279.md:121 七宿主勘正在档）＝格 155→154。
4. **E-0340 增补列**：空 → `E-0340EV2 增补二＝位串域定名/morph 链/峰值链/0xa9/0xaa 消费链`（059ed7d1 e0340.md:93 增补二节头；登记日期 2026-12-12 与增补同日故不带日期）＝0→45。开发列维持 `未开发（0xa9/0xaa 命名面待消费；详见档）`（纯取证窗零 crates）。

TRACKS.md 指针同步三行：L45 TR-BATTLE 总览行前沿括注 R248/WSIM-EV12 → R250/E-0340EV2（tr-battle.md:60 前沿行现读已按 R250 重写）；L54 对局台账末节 R248 → R250（R249 WSIM-W9 随注）；L56 音频台账末节 轮 23 → 轮 25（AUDIO-W10；轮 24 AUDIO-W9 随注）。菜单行 R201 与台账真身对合零改动。

## 证据 ID 与依赖

- 消费边引用：E-0231（消费注记八，10f4727d）、E-0279（消费注记九 e12f8f19／勘误注记一 810c5b45／消费注记十 90961d10／消费注记十一 19ee850d）、E-0340（增补二 059ed7d1）。
- 台账真身：battle-parity-ledger.md 末节 R250／audio-asset-ledger.md 末节 轮 25／menu-parity-ledger.md 末节 R201。
- 零 REA 依赖（纯索引回填；事实面全部已在档）。

## 实现范围与账目

- `docs/EVIDENCE.md`：三行索引行整行内子串替换（L262/L310/L370），行数与「证据索引（338 条）」计数不动。
- `docs/TRACKS.md`：三行整行替换（L45/L54/L56）。
- 任务记录本件（新件 LF）；补丁脚本与输出留 `.local/evidence-index-w6-20261212/`（不入仓，W5 同配方）。
- 他窗在途件零触碰零卷入：menuflow 系／render walk·mod／tick_exec state.rs／game_client 系 M 件、未跟踪 plan-sess／poltest／menu-dota-start 件。

## 未决项

- 零新增未决。E-0338 未决 6 覆盖面复核候选维持 W5 登记（归 E-0338/E-0287 归属窗）。
- E-0231 增补列 159/160、E-0279 增补列 154/160 近顶：下一轮增补先按瘦身纪律迁段（归各归属窗）。
- HEAD=19ee850d 之后再落库窗（如班中续有）token 归下一登记窗。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- 补丁脚本 `.local/evidence-index-w6-20261212/patch_index_w6.py`（断言式：行级唯一命中＋整行 CRLF 保留＋回归锁同款计数预检）；dry-run 首跑抓红 3 笔全自身脚本笔误（预检取列错位 split[3]=状态列／`save()` 未定义 NameError／`join+'\n'` 致最末行 L397 认领行 `\r` 丢失），修正后 DRY-RUN PASS → `--apply` 落盘（AUDIO-W10 落库后按盘面终态 checkout 还原重做一轮，含 W10/轮 25 扩展）。
- `git diff --numstat`＝EVIDENCE.md 3/3＋TRACKS.md 3/3 纯整行替换零增删行；HEAD/WT 逐行字节比对差异行恰 [262,310,370]／[45,54,56]。
- 行尾守恒双查（脚本断言＋独立 python 复核）：EVIDENCE.md 397 CRLF/bare_LF=0/lone_CR=0、TRACKS.md 77 CRLF/bare_LF=0/lone_CR=0；`ls-files --eol` i/crlf w/crlf 双档；`git diff --check` trailing whitespace 旗＝CRLF 固有形走守卫⑤直通保形。
- 回归锁实跑：`cargo test -p war3 --test evidence_index_format --no-run` EXIT=0（工具链显式导出 D:/c-migrated 口径），exe 拷 `%TEMP%\evidence-index-w6\` 执行 cwd=项目根＝**6/6 全绿 0 failed**（0.06s；W10 扩展落盘后同 exe 复跑仍 6/6）。
- cargo check 不适用（纯登记窗零 crates 触碰）。
