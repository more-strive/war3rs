# INPUT-EV3 窗任务记录：E-0335 对局输入与命令链增补（2026-12-06）

- 窗口身份：对局线纯取证窗（补位十四）。任务书＝`.zcode/plans/parallel-development-prompts-20261205c.md`「预备任务书 › INPUT-EV3」。权威契约＝`docs/evidence/e0335.md` 文末 INPUT-W 消费注记「沿留」八条。
- 开工基线：HEAD=`6dc6d35c`（收班时 HEAD 前移：419061ad（M-TEXT-3）→ea097361（菜单台账勘正）→R114 FXENV-EV2 落库——共享文档全走 HEAD blob 重建，取数基守卫＝零 crates/ 触碰不需重取数）。Game.dll sha256 `e04d1716…0c3a` 核符；uc_emu32 --selftest 10/10；sentinel clean。
- 探针（零 REA job、零 War3.exe 启动/attach、零 crates/ 行为码）：
  - `evidence/parsers/probe_e0335c_input_ev3_static.py` → `evidence/summaries/e0335c-input-ev3-static.txt`（**107/107**，sha256 `742927e8b32ace8f9f021ebe097d17d502320908894112fee8cd1017ec0ee634`）
  - `evidence/parsers/probe_e0335c_input_ev3_emu.py` → `evidence/summaries/e0335c-input-ev3-emu.txt`（**22/22**，sha256 `c76b641bbb6d69819dfea0e9cc5a44c3b0ec0fb355884c41a08ad6786d8f4e1b`）
  - 双件 --write 双跑同哈希＋--check 逐字节一致；探索脚本留 `.local/input-ev3-20261206/`（不入仓）。

## 八问处置（详证见 e0335.md「增补（INPUT-EV3）」）

- **Q1 注入站（收窄不闭）**：已闭至「slot14 解光标类==1→0x1a0065 事件 ctor 0x6f35edb0→wf.slot4 走查（obj=CGameUI）→CGameUI slot3 FUN_6f3519c0 使能门→[CGameUI+0x1b4] handler 转发（FUN_6f356ac0 唯一写站族＋存档栈 0x6f34cd50）→模式 0x1a0065 臂→0x6f3a0f50 注入体→FUN_6f34f760 栈顶→**直调 slot3（实参=事件指针，不走 0x6f09b470 转发）**」。CCommandButton slot23/24/28＝tooltip 路定性（CToolTipWar3/CUberToolTipWar3）；vt[12]＝fan-out 子通知（0x6f39a4c0 逐句：FUN_6f18ed70(子对象;0,0,0)）。**沿留＝栈顶对象身份与触发码 fire 站**。
- **Q2 三全局写站全集（双通道）**：9d80×2（含新发现 FUN_6f09ddf0 条件清）、9d8c×3（FUN_6f09cf40 setter＝slot34/35 通知对）、9d90×3、9d94×2、9d88×2（FUN_6f09c9f0 setter＝slot28/29 通知对——**勘误候选：本档「slot6/7 包装 0x6f09c9f0」定性**）。
- **Q3 slot5 链（闭）**：E8 恰 12 站全表（CButtonFrame/CCheckBox ctor＋CGameUI ctor 六自注册＋ctor→wf.slot2 虚调 0x1a0066/67＋wf ctor 四注册 obj=CGameUI）；模式对象不入链；走查体逐句（**命中续走不即停；[事件+8]＝node+0xc 注册码改写；死节点摘链门＝走查深度计数 byte0==1 仅顶层——0x6f0566c0 inc/0x6f0562d0 dec**）；[0x6fbb9d8c] 时机＝FUN_6f09cf40 setter 收窄。
- **Q4**：比较器 0x6f373160 全录＋真字节 5 向量（**a.d²>b.d²→+1，否则含相等/NaN→−1 永不返 0**）——pickup.rs SortStability 显式输入按此真值由下一写码窗收口；深判 0x6f3655d0 结构面（惰性初始化/五站判定/求和环），逐句沿留。
- **Q5 FUN_6f373c00 逐句（闭）**：门族/收集三体/四路主分支/容量两体/**预算 0xc 消费点（pByte==3→预算:=0xc→min→FUN_6f1cb860，真字节 0x6f37433f..352）**/快照输出。
- **Q6 广播子链**：FUN_6f0996a0＝[vt+0xb4] 自调＋[this+0x1c] 环形子链先序递归（node{+8=next,+0xc=child}）；广播目标=DAT_6fbb9d88（FUN_6f09c9f0）；**AddChild 构建站沿留**。
- **Q7 观察者对（库内为主）**：E-0231/E-0250 在档维持；本班负结论＝CNetData ctor 零 [x+0xc]/[x+0x18] 写站＋FUN_6f301c60 哨兵初始化——安装站沿留。
- **Q8 普查表（CAbility 家族全表机械扫描）**：基 +0x340＝jmp [vt+0x318] no-op 桩、+0x344＝裸 ret；覆写族＝Spell 0x6f3ea1e0（+0x314 门→+0x378 施法槽；+0x348 vs +0x308 同码续招）、Aura 0x6f3e1640（FUN_6f654a10→vt+0x320→FUN_6f654740→0xdd 折返）、InProgress 0x6f405140（mov eax,1;ret）等全表；92 基写站复现恰 92。**「构造订单→0x6f674540」粒度部分交付**（0x6f674540 E8 恰 14 站、五站∈按下/释放带；[+0x378] 槽体逐句＝沿留，U-S7 维持）。

## 验证

- 双探针裸跑＋--write 双跑同哈希＋--check 逐字节一致（上列 sha256）。
- `evidence_index_format`＝隔离树（git archive HEAD `ea097361`＋本窗四 blob 叠置，独立 target，testdata Junction）＝**5/5，EXIT=0**（实际输出 test result: ok. 5 passed; 0 failed；首跑红＝增补 token 51 字超 50——缩短为「注入链·写站·深度计数·预算0xc·+0x340普查（12-06）」后绿；首跑红读数留档：列内容_开发增补单段上限 panic）。
- **全量未跑（多窗口令 2026-12-05）**；本窗零 crates/ 触碰。
- MENU-EV3（e0244 勘误）收班时未在 HEAD 见其落库——本班按 e0335.md 现载口径引用并注明待其定谳（生效序 80＞90＞8c 口径维持）。

## 收班

- 主提交＝**6b62b54c**（files changed=9 回读核对：EVIDENCE 1 换 1／TRACKS 6 换 6〔挂号行/索引行/前沿句三处各 1 换 1＋行内两处〕／台账 R115 节 8＋／e0335.md 81＋／双探针 249＋333 新增／双摘要 28＋110 新增／任务记录新增；共享文档 PATH=BLOBFILE 提交后盘面核＝四件 disk==blob 字节一致〔EVIDENCE/TRACKS CR=1 混合形、台账与 e0335 纯 LF〕——本窗无 SKIP-WORKTREE-SYNC 残留）。
- 隔离树已清（testdata Junction 先摘、零重解析点残留核 0 后 rm）；探索脚本与反汇编工作稿留 `.local/input-ev3-20261206/`（不入仓）。

## 账目

- `docs/evidence/e0335.md` 文末「增补（INPUT-EV3）」节（INPUT-W 消费注记原文未动）＋EVIDENCE E-0335 行增补 token＋TRACKS 三处（TR-BATTLE 挂号行/台账末节索引对局行/前沿句）＋台账 **R115** 节（开工时末节 R113→收班时 R114 FXENV-EV2 先落，按先落保号顺延）——共享文档全走 HEAD blob（PATH=BLOBFILE）。
- 零新 E-ID（预占 E-0337 未用；E-0336 在库末号维持）。
