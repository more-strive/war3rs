# BATTLE-CARRY6-EV 任务记录（battle 台账 R537·2026-12-18·本会话第 2 次续棒·两棒满换新窗）

## 目标

battle 线取证窗续棒（承 R535）。面路由＝R535 节沿留移交第一未闭件①「0x89f 微体带＋CCompAI ctor own-body 逐句（AI 域窗按需）」闭合——本窗即 battle 线 AI 域取证窗＝域内自取。纯取证零码：零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 crates；全量未跑（多窗口令）。

## 对账与取号

- 开工 fetch：HEAD==origin/main==2b869125（基点 dd3361ff→2b869125 前移＝BATTLE-GTLNOTE-W R536 落库＝消费 R534⑥ 注记·与本窗零 crates 零冲突）。
- 台账真身末节现读 R536＝R537 零占＝取 R537（正则通配读末节防跨百）。
- 基准哈希：Game.dll sha256 e04d1716…0c3a 动前实跑一致；盘面零残留。
- R536 触碰三共享档（台账/tr-battle/e0278）＝本刀 blob 自现 HEAD 真身构造天然含其行。

## 证据 ID 与查库

- 查库先行：CCompAI ctor 0x6f8969d0 own-body 逐句＋0x89f 微体带 7 体全库零在档（R535 仅 extent＋5 站钉）＝空洞成立。
- ctor callee 四名（0x6f055c90/0x6f3ca890/0x6f896860/0x6f51a500）全库零在档＝own-body 沿留。
- e0330 既档 join 面：:81 StopGathering 清 bit0／:102 16 枚表 bit0/bit6（0x80 SetCaptainChanges）／:104 CAiCaptain+0x6c 位表 CAPTAIN_FULL（0x0001）／:71 难度位（Create 写 0x8000/0x10000）／:56/57/59/174 ctor 字段域既档。

## 定谳（四面·详见 e0278.md 增补注记六）

1. **CCompAI ctor own-body 全转录** [0x6f8969d0,0x6f896ef6) 1318B/175 条（结构断言：call 恰 5／ret 恰 1／movdqu 恰 6／哨兵 0x6f95254c 写站恰 8／vt 双连 CAgent→CCompAI）＝体序：头 SEH（0x6f9411b5）→0x6f055c90 双 call（头站＋[edi+0x14] 子对象站）→基类链 vt 双连→字段初始化域→子对象 ctor 三站（[edi+0xa8]→0x6f3ca890／[edi+0x10c]→0x6f896860／[edi+0x250]→0x6f51a500）→CAgentPtr 组清零域→+0x2d0 清零（R535 既钉）→尾域清零→SEH 尾 ret。
2. **0x89f 微体带 7 体全转录**（101B/34 条）：0x6f89fe10 31B/10 条＝bit0 采集使能开关（直传型同构第三例·e0330:81/102 join）；0x6f89fe30 25B/10 条＝CAiCaptain+0x6c CAPTAIN_FULL 开关（e0330:104 join）；0x6f89fe50 11B/2 条＝MELEE_INSANE（0x10000）裸置位；0x6f89fe60 5B/2 条＝[+0x28] bit6 置位；0x6f89fe70 13B/6 条＝[+0x24] 直写；0x6f89fe80 11B/2 条＝MELEE_NEWBIE（0x8000）裸置位；0x6f89fe90 5B/2 条＝[+0x28] bit6 清位。难度位两面＝e0330:71 既档 join（Create 站 0x6f89a486/0x6f89a492 同 imm 值复钉对合）。
3. **整带死码候选族**＝7 体三通道（E8/E9/全节 dword）全恰 0＝VC6 未引用成员函数带第四批（R531②/R534③/R535② 先例同形）＝难度位写方活形唯一＝Create 内站＝0x6f89fe50/0x6f89fe80 不承载运行期写。
4. **域沿留**＝ctor callee 四名 own-body；[ecx+0x24]/[ecx+0x28] 偏移对象域归属（CAgent 层）。

## 资源/REA 依赖

零 REA job（零桥 capstone＋PE 直读）；源数据＝Game.dll 真字节；工具＝capstone（python -I）。

## 实现范围

- 新件：evidence/parsers/probe_battle_carry6_ev.py、evidence/summaries/battle-carry6-ev.txt（5231B 纯 LF）、.zcode/plans/battle-carry6-ev-20261218.md（本记录）。
- 共享档增量（BLOBFILE 自 HEAD 真身 2b869125·纯 LF 守恒·显式 --base）：e0278.md 增补注记六、台账 R537 节、tr-battle 前沿行 R537 置顶（动态锚「已落码（battle R536」第一前沿行 1:1 前插）。
- crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰；工作件留 .local/battle-carry4-ev/ 不入仓。

## 验证结果

- probe_battle_carry6_ev.py：**63/63 SELF-CHECK ALL PASS**。--write 双跑＋--check 复跑同哈希 sha256 1cf62c0297cf000649140ca0c85527aa79aebb4ae8ce70a367fbccf7f9412512（5231 字节纯 LF）。
- 自检红四笔＝全自身面机器读数为准修正：movdqu 实读恰 6 非恰 5／哨兵串实读恰 8 非恰 7（计数凭侦察窗部分读数）／0x6f89fe10/0x6f89fe30 两 extent 尾笔误（0x2d→0x2f／0x47→0x49）。
- 纯取证零码＝cargo 门不适用；全量未跑（多窗口令）。

## 未决项（沿留移交 R538 起）

1. ctor callee 四名 own-body（0x6f055c90 头+0x14 双站／0x6f3ca890／0x6f896860／0x6f51a500）＝AI 域窗按需。
2. [ecx+0x24]/[ecx+0x28] 偏移对象域归属（CAgent 层）。
3. FUN_6f8a4580 体级／FUN_6f675d20 体级／FUN_6f5f2f40 caller 面／FUN_6f633860 体级／FUN_6f677ef0 余六 caller 宿主（R533②–⑥承转原样）。
4. 链关支 ai=0 可达性（运行期面·禁自取）。
5. R529 沿留②–⑤原样。
