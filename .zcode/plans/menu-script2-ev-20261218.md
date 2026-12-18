# 任务记录：MENU-SCRIPT2-EV（glue·menu 台账 R476 后·纯取证零码）

- **窗口身份**：war3rs 主目录（D:\code\GameCode\war3rs，分支 main）glue/menu 线取证窗，调度派出，GLM-5.3-Flash。世系＝SCRIPTDLG 前窗（MENU-COCREG-EV 世系·KEYNAME→COCREG→SCRIPTDLG 三棒·满 2 续棒退休）新窗接续其沿留＝非死窗接替。
- **开工基点**：任务书快照 HEAD=2b07972d；fetch 后现读 HEAD=dd4d8493（BATTLE-FLAG1-EV 消化笔·battle 线·与本窗三共享档零交集）。menu 台账真身末节现读 **R476**（3a5f700a MENU-SCRIPTDLG-EV·批 l）＝本窗取号 **R477**。
- **目标**：消费 R476 沿留移交①「FUN_6f051310 串赋值原语/FUN_6f354ba0 容器重分配/FUN_6f3560d0 收缩/FUN_6f356ac0/FUN_6f0bd630 布局原语五件体级（本刀 extent 已钉 0x58B/0xcbB/0x93B/0x12aB/未钉·按需域窗）」＝ScriptDialog/TimerDialog 显示链底层原语 own-body 残面闭合。

## 对账与避雷

- **在飞稿避让（关键）**：盘面 ?? 件 `evidence/parsers/probe_e246m_stackargs_ev.py`＋`evidence/summaries/e246m-stackargs.txt`（py mtime 23:00:45/txt 23:00:59·pickaxe 全库零落库）＝**MENU-DLGBTN-EV 窗（sess_944e46da）在飞稿＝e0246 批 m「FUN_6f094510 栈参 p1/p2/p3 语义」＝R472③ 装载上下文域**。窗态 idle 但 updatedAt 晚于稿件 mtime＝停轮候棒活窗。**本窗零触碰零收编批 m 面与其两件**；R472③＝其在飞消费中。批号避 m 取 **n**；两窗同落 e0246.md＋menu 台账＋tr-glue.md 三共享档＝互列避雷（各自只改本窗行/追加本窗节·落库前重 fetch）。
- **面路由**：R476 沿留①顺延第一未闭件。查库先行分裂核：
  - FUN_6f356ac0＝**查库命中即闭**（e0209 C3「显帧原语 FUN_6f356ac0 体级 298B/27 块」＋e0213 增补⑥「头段补全 explore8 余体缺口 0x6f356ac0..0x6f356b3e 闭合」）＝不重取，台账核转。
  - FUN_6f051310＝身份/语义/字节锚在档（e0061 RCString::assign 身份·e0085 活档字节锚〔序言/释旧链/ret 4〕·e0255 STRSET 槽写原语定谳〔[this+8] 槽指针·param=0→空串哨兵 &PTR_vftable_6fb5984c·param≠0→FUN_6f0510b0 intern+引用计数++〕）＝残面仅 SEQ 全形机械转录＋关键站字节钉。
  - FUN_6f0bd630＝e0140 插环体语义定案在档（param≠0∧槽1 虚调非 0→惰性跳过·否则摘出头插 PTR_LOOP_6fb6641c 失效环·变基 DAT_6fb66418）＋callers 全景 50+＝残面 extent 新钉＋SEQ 全形＋关键站复钉。
  - FUN_6f354ba0/FUN_6f3560d0＝仅批 l 沿留自引（e0246 批 l）＝**own-body 真空洞**，全形新取。
- **R476 沿留③**「限时文本 HUD 写对 FUN_6f34f3a0/6f357640 体级」（glue 域）＝本刀余量视情况；⑥④其余沿留原样承交。

## 证据 ID 与依赖

- 既有档：E-0209（C3/C4 显帧原语）、E-0213（⑥头段补全）、E-0085（RCString 字节锚）、E-0255（STRSET 定谳）、E-0061（RCString::assign 身份）、E-0140（0bd630 插环体+callers 全景）、E-0017/e0169（0bd630 调用形）、e0246 批 l（extent 四钉来源）、e0278⑤（链路点名）。
- 源数据：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（动前实跑一致 ✓ 2026-12-18）。零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates。
- 探针（拟）：evidence/parsers/probe_e246n_scriptprims_ev.py；摘要 evidence/summaries/e246n-scriptprims.txt。

## 未决项（开工时）

- FUN_6f34f3a0 单例访问器身份已在档（e0213 对账销案表·WSIM-EV19·424 callers）；R476 沿留③「写对」体级若本刀余量不足则原样沿留。
- FUN_6f356ac0 若本刀需引用其对拍，以 e0209 C3 原文为准。

## 验证口径

多窗口令：纯取证零码＝cargo 门不适用（索引 token 零触碰）；探针双跑同哈希＋--check 复跑；全量未跑如实注明。

## 验证结果（收班回填）

- **探针**＝`python -I evidence/parsers/probe_e246n_scriptprims_ev.py` → **78/78 PASS**，三跑同哈希（摘要 `evidence/summaries/e246n-scriptprims.txt` 10150B 纯 LF·file sha256 `ac0e5d2ab099c0e069cfc603cec82535b26f0260a0a45ba1fac5ecd2bd9c53d6` 三跑恒等）。SEQ 四段 82+67+37+44 条 mnemonic/op 全元组逐条对拍＋四件体字节 sha256 整流锚。自检红四笔全自身面钉值缺陷修正（jbe 站址串位 0x6f3560de→0x6f3560e0／imm32 场址 0x6f051333→0x6f051334＝`c7 46 08` 三字节前缀／push edi 站 0x6f0bd659→0x6f0bd658／S5 界断言条件自误）——机器读数为准。
- **cargo 门不适用**（纯取证零码·EVIDENCE.md/TRACKS.md 索引 token 零触碰＝evidence_index_format 不适用）。**全量未跑（多窗口令）**。
- **班中事件**＝DLGBTN 窗连环两棒落库（a0991a8d R477 批 m／0c7b11df R478 批 p）＝撞号连环两让（原取 R477→改 R478→再改 **R479**）·其两棒面均 0x6f09 装载域与本窗面零交集·其沿留③④两度「R476①②③承原样」确认本面未被消费；档内批号谱 j,k,l,m,p＝批 n 空缺＝本窗批 n 合法（乱序共存＝批 j/k 先例）。
- **落库**＝04ec6bb5（6 件 513 insertions 零删除）＝三共享档 BLOBFILE 自 0c7b11df HEAD blob 纯 LF 追加（台账 R479 节＋e0246 批 n 节＋tr-glue 前沿 R479 置顶 R478 降次位）＋探针/摘要/任务记录三新件；落库读回核验全过（台账末节 R479＋锚句在档／e0246 批 n 追加＋m/p 保留 CR=0／glue 前沿次序 R479→R478／工作树三档同步 CR=0）；push 0c7b11df..04ec6bb5（TLS 瞬态一次重试后成功·退出码核）；git status --porcelain 复核零本窗残留。

## 续棒一（2026-12-18·R480＝386e14de）

- **面路由**＝R479 沿留①顺延第一未闭件「354ba0 余两站宿主 own-body（cc 块 0x6f35107a/0xAA·0x6f355686/0x4e）」＝台账末节现读 R479 零占取 R480·批号顺延 p→q。开工基点 ad15bd01（班中前移两笔 TEAMHDR 文档笔/RENDER-SDBHOST3 R203·零交集）；盘面 battle 窗 ?? 件族（BATTLE-CARRY8-EV 在飞·避雷清单点名）零触碰零卷入。
- **定谳**＝cc 块起点≠函数起点实测（真体起 0x6f351080＝非标序言 56 形 6cc 垫前导／0x6f355690＝10cc 垫前导＝R479 无缝邻接盲区声明定谳）；FUN_6f351080 容器 append 空槽分配器（0x50/37·push_back 双出口·354ba0 站 0x6f3510ae 宿主）＋FUN_6f355690 容器 reserve（0x44/32·ret 8·arg2 旗门·站 0x6f3556c9 宿主）＋同块邻体 FUN_6f3510d0 串句柄带 setter（Storm!403/507 对＝R199 join 形）/FUN_6f351130 查名 setter 变体（Storm!694 前站）＋FUN_6f34d9a0 步长规整器 extent 新钉（0x39/21·[ecx+0xc]=0x40 上限钳写站＝3560d0 读侧写侧对合·E8 恰 3 站全录）＋FUN_6f350850 哈希桶查找＋MRU 链 extent 复钉（0x9C/64·vt+4 虚调·摘插段与 0bd630 同形·E8 恰 2 站）＝三体死码候选 E8+E9+dword 三通道全零（两宿主本身零引用·归他机）。
- **验证结果**＝probe_e246q_appendsites_ev.py **53/53 PASS 三跑同哈希**（摘要 e246q-appendsites.txt 7273B 纯 LF·file sha256 7f9ab366e063846e522d92ec57bc2cef3fdfc31490bc590221ce60482e5bcb20 恒等·SEQ 六段 224 条全元组＋五体字节 sha256 整流锚）；自检红三笔全自身面钉值缺陷（S2 垫 8→12/S3 垫 3→1/S4 垫 10→12＋S3/S5 占位恒真断言换真值体哈希）——机器读数为准。cargo 门不适用（索引 token 零触碰）；**全量未跑（多窗口令）**。
- **落库**＝386e14de（5 件）＝三共享档 BLOBFILE 自 ad15bd01 HEAD blob 纯 LF 追加（台账 R480 节＋e0246 批 q 节＋tr-glue 前沿 R480 置顶 R479 降次位）＋探针/摘要两新件；落库读回核验全过（台账末节 R480＋锚句在档／e0246 批 q 追加 n/p 保留 CR=0／glue 前沿 R480→R479／工作树同步）；push ad15bd01..386e14de；本棒收班 git status 复核＝仅 battle 窗在途 ?? 件（零本窗残留）。本会话续棒 1/2。

## 续棒二（2026-12-18·R481＝669974ff·本会话 2/2 满收班）

- **面路由**＝R480 沿留③「e0278⑤ 面②限时文本 HUD 写对 FUN_6f34f3a0/6f357640 体级」（调度点名）＝台账末节现读 R480 零占取 R481·批号顺延 q→r。开工基点 ee3dd977（班中前移两笔 RENDER-SDB3 R204/BATTLE-CARRY8 R541·零址重叠）；盘面 battle 窗在途 M 三件（battle 台账/e0278/tr-battle）＝**批 r 落 e0246.md 定案（e0278 在途 M 档避让·本世系批谱承载·面②原文在 e0278⑤ 为记录承载边界·本批为其体级闭合）**。
- **定谳**＝FUN_6f34f3a0 own-body 新钉（0x86/44 条裸 ret＝CGameUI 单例惰建 getter：SEH/cookie·单例槽 [0x6fbe6350]·ecx 惰建旗→0x6f120628 alloc 0x454B→0x6f349fa0 ctor〔E-0177 join〕／edx 销毁旗→槽置 0／eax 隐式返回＝e0213 销案表 WSIM-EV19 体级残面闭合·E8 恰 478 站＝「424 callers」精确化勘正候选）＋FUN_6f357640 own-body 新钉（0x4B/26 条 ret 0x14＝357580(x,y) 锚定+357690 主写·arg5 按址槽站＝e0278 面②『JASS real 按址传』机器坐实·E8 恰 3 站＝**面②双 native 三站全 join**）＋FUN_6f357580 extent 新钉（0xB7/47·视口坐标变换 vt+0x10 四 float 出参+四常量线性变换+尾 SetPoint 0x6f0bd8a0〔E-0177 join〕锚模式 7）＋FUN_6f357690 extent 新钉（0x111/85·0x408 栈：空串门双支/RGBA {ff,cc,ac,12}/0x6f1205d4 格式化/[CGameUI+0x3e8] vt+0x6c 帧写 arg6 按址 real/0x6f38d3c0 失效通知/尾 cookie 0x6f771125〔R200 join〕）＝四件 dword 全节零。
- **验证结果**＝probe_e246r_timedtext_ev.py **58/58 PASS 四跑同哈希**（摘要 e246r-timedtext.txt 7730B 纯 LF·file sha256 28942c02e4e8700165468893c9bbc26b7c21b1b14a47502397d7c8a6b8f621d1 恒等·SEQ 四段 202 条全元组＋两体字节 sha256 整流锚）；自检红一笔（S5 站域假设错＝双 native 各一前段站+ToPlayer 体内第二站）——机器读数为准。cargo 门不适用；**全量未跑（多窗口令）**。
- **落库**＝669974ff（5 件）＝三共享档 BLOBFILE 自 ee3dd977 追加（台账 R481 节＋e0246 批 r 节＋tr-glue 前沿 R481 置顶）＋探针/摘要两新件；读回核验全过（台账末节 R481＋锚句/e0246 批 r 追加 q 保留 CR=0/glue 前沿 R481→R480）；push ee3dd977..669974ff；收班复核＝盘面仅 battle 窗在途 M 三件（零本窗残留）。**本会话续棒 2/2 满＝收班退休·调度换新窗**。
