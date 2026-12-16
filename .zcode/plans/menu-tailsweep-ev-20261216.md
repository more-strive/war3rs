# MENU-TAILSWEEP-EV 任务记录（menu 台账 R439·2026-12-16）

## 目标

menu 台账 R438 沿留移交（R439 起）第一未闭件＝e0287 域「行帧 slot7 业务名」（增补 W 沿留①·登记路由 E-0059 槽语义表扩展）＋R438 沿留②稳态件核转；纯文档对账＋零桥 capstone 取证（桥冷＝驱动未运行·不投 REA job）。

## 证据 ID 与资源依赖

- 消费既档：E-0287 增补 W3/X（FUN_6f2998f0 站级）/E-0315 事实②③（布局次表 sub[6]/sub[7]=GetWidth/GetHeight·CTextFrame 覆写 0x6f0a9770）/E-0140 事实②（CLayoutFrame 槽6/7 宽高 getter·+0x58/+0x5c/+0x60 字段图）/E-0321 Q2（FUN_6f2998f0 排布双路 y−=slot_height）/e0287 事实⑭＋C-E0287B-2（布局次表 slot7·推进式）/E-0177（显隐极性）/E-0059 事实①②④＋摘要 L28-30（主表 57 槽基线·slot28/29 当前屏全局·槽6/7/8 体未取证）/e0111 事实①（CTextFrame 主/次表 0x6f95b050/0x6f95b164）。
- 新取证（零桥）：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（探针 S0 断言）；CTextFrame/CPlayerSlot/CGlueMgr 三主表 slot6/7/8 条目、CPlayerSlot ctor FUN_6f288f00 双表写站、CLayoutFrame 次表 slot7 条目与 GetHeight 基体、三封装/三换装体全形、FUN_6f2998f0 站级 17 钉、E8 普查。

## 定谳（细节落 docs/evidence/e0287.md 增补 Y＋docs/evidence/e0059.md 增补）

- **沿留①闭合＝源表重归因**：W3 slot7 float 调用站 0x6f299d94/0x6f299ed9 的 [eax] 源＝[行帧+0xb4] 嵌入 CLayoutFrame 次表指针（`add esi,0xb4` 站 0x6f299d4e/0x6f299e93 先行），非主 vftable；次表 slot7＝GetHeight（CPlayerSlot 次+0x1c=0x6f0bcdf0／CTextFrame 次+0x1c=0x6f0a9770＝E-0315/E-0140 既档命名 join·零新名）；fsubr＝行推进几何（E-0321 Q2 join）。CPlayerSlot ctor 双表写站新钉（0x6f288f14 主表 0x6f979b94／0x6f288f1c 次表 0x6f979c7c）。
- **勘误候选⑭（成立）**：W3 四站 [行帧+0] 主表归属对 0x6f299d8d/0x6f299ed2 两站误归；0x6f299d3c/0x6f299db4 主表 slot53/52 维持（hide 臂入口＝je 0x6f299ab3·esi=行帧）。W3 原文零改动。
- **勘误候选⑮（成立·归 e0059 域）**：E-0059 摘要 slot6/7/8「薄转发」表述→真形＝切换转发器（cmp [ebp+8],0→=0 支 cmove 换入（全局==this→转发 0）／≠0 支原样→call 本体→ret 4）。
- **E-0059 未决③顺带闭合**：主表槽6/7/8 封装对（0x6f09ca30/0x6f09d000/0x6f09cf10·三表条目全等）→FUN_6f09c9f0/cfd0/cee0 全局接管者换装体（0x6fbb9d88/90/94·邻槽对 {29/28,37/36,40/39}·体① call 新者槽28＋侧清 [0x6fbb9e18]＝当前屏接管者 join；体②③尾跳新者槽36/39）；E8 三体各恰 1 站封装内＋三封装零直调站＝纯虚分派面；通道②③（0x6fbb9d90/94）身份未决。

## 实现范围

零码（crates/ 零触碰）。新增：evidence/parsers/probe_menu_tailsweep_ev.py＋evidence/summaries/menu-tailsweep-ev.txt；e0287.md 增补 Y；e0059.md 增补；menu 台账 R439 节；tr-prefs.md 前沿行 R439 1:1 替换；本任务记录。EVIDENCE.md/TRACKS.md 索引 token 零触碰；他窗在途件零触碰零卷入。

## 验证结果

- 探针 evidence/parsers/probe_menu_tailsweep_ev.py：**45/45 PASS**（--write 双跑＋--check 复跑同文本；摘要 sha256 a0572d397fffd550efa48fd12d927334f06069891d8d68e6b84f51cde4fd8cab）。自检红两轮 4 笔全自身钉值笔误（摘要混入 mode 行／0x6f0a9770 小端 97 误写 a9／"REFE" 字节序／SIB 0x98=×4 缩址误写 ×2 形）逐笔真字节修正＝「自检红先核自己钉值」先例续证。
- 纯取证零 crates（cargo 门不适用）；**全量未跑（多窗口令）**；evidence_index_format 未跑（EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰）。

## 未决项

- [核+0] 读方谱半开放维持（R438 裁定·稳态·静态未见）。
- R425 沿留③④：体 0x6f2872a0 全形·cap==1 业务语义／FUN_6f2822d0 count 比对 eax 语义（零桥可闭·e0287 域·下一棒）。
- R425 沿留⑥⑦⑧⑨接转链原样（⑧已由 R425 翻案销案）。
- 新增：0x6fbb9d90/0x6fbb9d94 通道身份（消费侧·按需）。

## 对账注记

- fetch 后 HEAD 08ed6afe→班中 battle/render 域多笔先落（55c4889d/60121ae6/5130259e/fc21599e/9ce8bae3/bfbda30e）——diff 实证零触本窗四档；台账真身末节现读 R438 顺延取号 R439 零撞号。
- 前窗 PREFS-ROWFRAME-EV（sess_50ace54e）ListSessions 多路搜索未命中＝第 2 次续棒上限老化卸出，无复活撞车；其产出（R437/R438）均在库。
- 本机零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台。

## 续跑令收口（2026-12-16 深夜·R440 刀）

### 对账裁定（调度续跑令）

- 调度令前提「本机该面未见落库提交·他机同名刀 MENU-TAILSWEEP-EV 已落库 c20c75b9」＝快照竞速误判：**c20c75b9 即本窗（本机会话）R439 刀**——commit 时刻 2026-12-16 22:09:34 +0800、七文件（e0287 增补 Y／e0059 增补／台账 R439 节／tr-prefs R439 前沿行／探针 probe_menu_tailsweep_ev.py／摘要 menu-tailsweep-ev.txt／本任务记录）全为本会话产出，与调度所述「R439·R438 沿留①行帧 slot7 业务名闭合＋勘误候选⑭⑮成立＋E-0059 未决③顺带闭合」逐项一致＝**零重复落库**（「idle 无落库」快照撞落库瞬间形态·重发无害由窗口现读自消化）。
- fetch 现读＝origin/main=bb61b0de（班中 worldrender R129/R130·battle R426–R428 多笔先落·均零触本窗三档）；台账真身末节现读 R439（本窗刀）在库·沿留②未被消费。

### 续跑刀（R440＝R439 沿留②＝R425 沿留③④闭合·e0287 增补 Z）

- **Z1（R425 沿留④闭）**＝FUN_6f2822d0 [0x6f2822d0,0x6f282325) 85B 全形：站 0x6f2822e5 `cmp [esi+0x1c],eax` 的 **eax＝谓词 FUN_6f282b20 布尔返回值（该支恒 0）⇒count==0 空带判**；谓词链＝FUN_6f282b20 11B＝call FUN_6f2820b0（`mov eax,[ecx+0xc]` 读对局型）→neg/sbb/inc＝布尔化(==0)⇒**对局型 arg==0→整体直退零清空**；空带跳过 Ordinal_402 释放与三清 {+0x18/+0x1c/+0x20}·恒清 [+0x24]/[+0x29 cap]。
- **Z2（R425 沿留③闭）**＝FUN_6f2872a0 [0x6f2872a0,0x6f28745f) 447B 175 条全形＝**CTeamSetup 记录块→NGS 9B 槽带整带应用体**：cap==1∧记录数==2 前奏＝bit1 记录 dword0==0 时 record[0]/record[bit1] 首 dword 互换（带序号借用修正）；bit0 首记录 dword0→FUN_6f281ea0(0,dword0)→**FUN_6f282ea0＝9B 带记录复制原语**（base+idx*9 步距·src[+2]==2 状态门）；team 1..11 FUN_6f2864c0(1,0,1,team) 重置形；首空闲 team 扫描；逐记录申请族 {6f2864c0/6f286670(team 或 0xc 哨兵)/6f286030/6f286260/6f286190}＝**五原语全对合 E-0321 消费注记四**；记录域图 {+0 带序号/+4 team/+8 race/+0xc team 判定/+0x10 handicap/+0x14 flags/+0x18}·bit0/bit1 业务名沿留。

### 验证结果（R440 刀）

- 探针 evidence/parsers/probe_menu_tailsweep_ev2.py：**78/78 PASS**（--write 双跑＋--check 复跑同文本；摘要 evidence/summaries/menu-tailsweep-ev2.txt sha256 fe66f559bce778ba38e8ab51292a89ed9bb1f640b95648453b4f66d5ea3ed8b0）。自检红一轮 2 笔全自身钉值缺陷（reset_push 读长 12B 应 9B／wrap call 站址 0x6f281eab 误写 EA8）逐笔真字节修正。
- 纯取证零 crates（cargo 门不适用）；**全量未跑（多窗口令）**；evidence_index_format 未跑（EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰）。

### 未决项（R441 起）

- CTeamSetup 记录块生产方（[this+0x120] 0x120 步长记录谁写·bit0/bit1 旗业务名·[rec+0x18] 域名·cap==1 的带容量生产条件）＝槽带域按需。
- FUN_6f282ea0 尾段（9 字节拷贝环全形·FUN_6f282ae0/FUN_6f281ba0 门体）＝带域按需。
- FUN_6f2872a0 caller 谱＝应用触发语境（按需）。
- R439 沿留③④（R425 沿留⑥⑦⑧⑨接转链／0x6fbb9d90·94 通道身份）原样接转。

## 终棒收口（2026-12-16 深夜·调度第 2 次续跑令）

- **对账裁定（维持）**＝调度令前提「本机未见落库·他机同名刀已落库 c20c75b9」系快照竞速误判：**c20c75b9（R439 刀）与 3a44610b（R440 续跑刀）均为本窗（本机会话）产出且均已推达 origin/main**——fetch 现读 HEAD=origin/main=1358a306（班中他窗 render/asset 两笔先落·零触本窗档）；台账真身末节现读 R440（本窗刀·R441 未被占）；本任务记录「对账裁定（调度续跑令）」节与「续跑刀（R440）」节已随 3a44610b 在库＝本窗零重复落库、无需再提交对账裁定。
- **余件核验（按终棒令「确无该刀未覆盖的未闭余件」口径）**＝e0287/e0059 域内上轮令的条件项（R425 沿留③④）已由 R440 闭合（e0287 增补 Z·Z1 count==0 空带判／Z2 FUN_6f2872a0 全形正名）；现读 R440 沿留移交（R441 起）四件＝①CTeamSetup 记录块生产方（生产方大面·超出本刀范围·槽带域按需）②FUN_6f282ea0 尾段（按需）③FUN_6f2872a0 caller 谱（按需）④R439 沿留③④接转链/0x6fbb9d90·94 通道身份（稳态/按需）＝**均为按需/新面件·非本刀未覆盖余项**＝按终棒令「勿再展开新取证面」零展开。
- **收口形态**＝本节为纯文档注记（零取证零码零探针零 crates·共享档零触碰＝仅本任务记录追加·BLOBFILE 自提交一刻 HEAD 真身构造·显式 --base）＝本窗自 R439 起两刀（c20c75b9/3a44610b）＋本收口节为全部产出＝MENU-TAILSWEEP-EV 就此收班。
