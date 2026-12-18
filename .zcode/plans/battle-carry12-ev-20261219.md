# BATTLE-CARRY12-EV 任务记录（2026-12-19·battle 台账 R549）

## 目标与身份

- 任务书＝R548 沿留移交（R549 起·按需域窗）①③主面：①D1 0x6f478460 直调站宿主 own-body＋域语义名；③C6 esi 类归属直证＋slot64 广播实参 (ebx,edi) 逐对机器钉。②0x6f056e20＝E-0141 既档零动作；④0x6f052b50 按需余力；③C5 callee 族 9 件＋R545③承原样不自取。
- 本窗＝ZCode 派工体系窗（GLM-5.3-Flash），battle 线取证窗（纯取证零码）。前身＝BATTLE-CARRY11-EV 世系（sess_4ece8ee1·续棒 2/2 满退休＝非死窗接替·无在途稿·R548 落库 f4c790f82）。
- Game.dll sha256 e04d1716…0c3a 动前实跑一致（testdata\WarcraftIIIFrozenThrone\Game.dll）。

## 开工对账与取号

- fetch 后 origin/main==HEAD==75604c3f8 零新提交（调度基点同值）；台账末节现读 R548 零占＝取 R549。
- 查库先行：0x6f4800c5/0x6f88dc2a/0x6f478460/0x6f651510/0x6f677900/0x6f4791b0 六址两形＋全历史增补节检索（docs/evidence/ 全文＋evidence/summaries/）＝两站宿主 own-body、0x6f478460 语义名、C6 esi 归属全零在档＝空洞成立。
- **④0x6f052b50 查库反转引用即闭**＝e0264 L588「FUN_6f052b50 bsr 前导零计数体 29B/13 条」own-body extent 在档＋e0231 L1405「NLZ＝FUN_6f052b50 bsr 逐指令对合」＝零动作不自取。
- 盘面在途件＝他窗（menu 域 e246x）零触碰零卷入；班中基点零前移（与本窗上一轮检查同值）。
- 前身窗核态：任务书给 sess_4ece8ee1 短 id，ListSessions 按惯例未直查（续棒满退休注记在台账 R548 节与提交消息双档·落库句「R547 沿留移交④主面就此闭合」在 HEAD 可见＝产出已落库零接棒吸收）。

## 证据 ID 与资源/REA 依赖

- 消费既档：e0278（R545 C1..C10/R546②⑤⑥/R547②⑤⑥/R548④）、e0264（g4 slot64 (0,4) 形＋L588 0x6f052b50 own-body）、e0258-harvest-rtti.txt（CAbility 基类 vt 0x6f9957ec slot64=0x6f40ee20）、e0340 增补十五①（0x6f47 带域精化＝attack/ability 订单域＋6f47ff50(target,0,0) 形）、e0278:1518 定谳①②（FUN_6f6608c0 同形走查＋0x6f044150 返回 [agent+0x54] CAbility 族 RTTI join＋同计数门 [rec+0x3c]）、e0239（slot7 tag getter）、e0213（CUnit vt slot64=0x6f6515f0）、e0223ev86-tracks.txt（FUN_6f47ff50∈fp=0x194 域普查行）、e0278:1551（[0x6fbf1854] AI VM 当前线程邻域）。
- 零 REA job；零桥 capstone＋PE 直读（evidence/parsers/probe_battle_carry12_ev.py＋.local/battle-carry12-ev/{recon.py,build_probe12.py}）。

## 实现范围（定谳摘要·全为取证登记，零行为代码）

- **H1 FUN_6f47ff50 own-body [0x6f47ff50,0x6f4809fb) 2731B/768 条**＝订单域能力订单发起核（e0340 增补十五①既档 callee 闭环）＝D1 站语境 [esi+0x1e8](0x6f4800b6)→call 0x6f478460(0x6f4800c5)→非零臂 [obj+0x6c/0x70] 句柄对→0x6f044150×3→0x6f1b9690 借出；rets {0x6f48006c/0x6f4809f8 ret 0xc}；caller 4 站 3 宿主（0x6f4764be∈FUN_6f4763f0 新登记 344B／0x6f4766a7∈FUN_6f4765f0 e0340 既档 715B 零漂移·6f47ff50(target,0,0) 形机器对合／0x6f480caa+0x6f480ce8∈FUN_6f480c70 新登记 364B）；census E8 恰 4/E9 0/dword 0。
- **H2 FUN_6f88dc20 own-body [0x6f88dc20,0x6f88dc45) 37B/11 条**＝AI 带孪生前置门＝mov ecx,[ecx+0x1e8]（C1 FUN_6f651510 同槽同形序言·非 55 thunk＝cc 环绕回扫取真入口）→call 0x6f478460(0x6f88dc2a)→双支 mov eax,1 恒 1 返回＋非零臂 inc [0x6fbf185c]（AI VM 带邻域槽·槽语义沿留）；rets 双裸 ret；census E8 0/E9 0/dword 恰 1 @0x6f89138a .text＝imm 场引用＝指针注册形非死码（lesson 135 族）。
- **域语义名定谳＝0x6f478460＝CAbility 订单记录前置布尔门**＝this=[unit+0x1e8] 槽解出物（C1 尾跳/H1 显门/H2 孪生计数门三通道同槽域·dword 0＝非虚槽）；门＝[rec+0x3c]>0（同计数门·e0278:1518 定谳① join）∧ [rec+0x20]&0x180000（bit19|bit20·+0x20 旗字＝6f6608c0 写站 or [esi+0x20],2 同域 join＋e0340 0x6f47 带 +0x20 位测族 join；位语义名沿留）。
- **C6 esi 类归属直证＝CAbility 族订单记录**＝esi=0x6f044150 返回值即被调对象（mov eax,[esi]＋mov ecx,esi）＝6f6608c0 定谳②(b)/①同形 join；CAbility 族 vt slot64 实读 0x6f40ee20（CAbilityMove vt 0x6fa34fd8＋CAbility 基类 vt 0x6f9957ec e0258 既档双读数）≠CUnit slot64 0x6f6515f0（全节 dword 恰 1＝唯一 vt 归属 .?AVCUnit@@·COL 0x6fac2c58/TD 0x6fbadc1c 实读）＝**R546/R547『C6 slot64 语义按 CUnit 表既档 join』读法勘正候选成立**（槽偏移 +0x100 同值跨类·历史节原文不回改·本节正引）。
- **广播实参逐对机器钉**＝push edi(0x6f677934)/push ebx(0x6f677935)/call [eax+0x100](0x6f677936)＝(arg1,arg2)=(ebx,edi)=[ebp+8]/[ebp+0xc]＝C6.(arg1,arg2) 原样透传＝纯转发广播体；caller 9 站 8 宿主 containment 表（0x6f8a4966∈FUN_6f8a48b0＝A11 584B 零漂移 join；FUN_6f8a8500/0x6f8ad370 内 push 0xd000f/call 0x6f8ad6e0＝C5 族既档 callee 订单键通知形 caller 语境新钉）；C6 own-body 零漂移复钉（sha e441daad…e6bd/census E8 9/E9 0/dword 0 恒等）。

## 未决项（沿留移交·R550 起·按需域窗）

1. H1 census 新见 callee own-body 族（0x6f89cd80×5/0x6f46f440×6/0x6f667a20×2/0x6f651440×2/0x6f5df170×2/0x6f67c450×2/0x6f5dd920/0x6f470b20/0x6f470b80/0x6f47b120/0x6f47be00/0x6f47bea0/0x6f66e630/0x6f66eb20/0x6f66ea60/0x6f66ecd0/0x6f57b6b0/0x6f398f40/0x6f3f82a0/0x6f1e7af0×2/0x6f64d7f0/0x6f67e4b0/0x6f038ae0·查库后按需）。
2. 新登记宿主 own-body：FUN_6f4763f0（344B/126）/FUN_6f480c70（364B/143）/FUN_6f480a00（624B/194·census E8 1 @0x6f47d062）（0x6f47 域窗按需）。
3. H2 [0x6fbf185c] 计数器槽域语义＋imm 场 0x6f89138a 宿主指令语境（AI VM 域窗按需）。
4. CAbility 族 slot64 实现体 FUN_6f40ee20 own-body（0x6f40 域窗按需·e0258 既档表槽读数 join）。
5. C6 caller 宿主 own-body（FUN_6f651270/6f6512b0/6f67dc40/6f8a34b0/6f8a8500/6f8ad370·A11/6f8a85a0 既档不重复·查库后按需）。
6. 0x6f4791b0 caller 谱 14 站宿主谱（e0340 既档体·按需）。
7. 承原样：R546③ C5 callee 族 9 件（含 0x6f8ad6e0 own-body）＋R545③。
8. 0x6f478460 的 +0x20 旗字 bit19|bit20 位语义名（域语义已闭合·位语义沿留）。

## 验证结果（实际输出）

- probe_battle_carry12_ev.py：首跑 builder 生成侧自检红一笔全自身面修正（S-H1.e0340_form 字节窗长度 12→15＝lesson 137 钉值自查配方·期望串逐字节对 recon dump 复核非期望值缺陷）→**92/92 SELF-CHECK ALL PASS**。
- --write 双跑均 92/92 EXIT=0＋--check 复跑 CHECK SAME 同哈希 sha256＝822e6f52eaaf194af3fca05342554dc3ec4a64157c508e2f1a389301e9800abc（摘要 battle-carry12-ev.txt 3240B 纯 LF·SEQ 3 体 815 条全元组对拍＋census 全表断言＋slot64 全表普查＋caller 宿主 containment 13 站断言）。
- 纯取证零码：crates/ 零触碰·零 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 unicorn/执行台·cargo 门不适用·**全量未跑（多窗口令）**。

## 账目

- docs/evidence/e0278.md（注记增补·BLOBFILE 自 75604c3f8 HEAD blob 纯 LF 尾追加·显式 --base）＋台账 R549 节（同款）＋docs/tracks/tr-battle.md（前沿 R549 置顶·R548 降次位·动态锚第一条前沿行 1:1 前插·LF blob 行级编辑）＋evidence/parsers/probe_battle_carry12_ev.py＋evidence/summaries/battle-carry12-ev.txt 两新件＋本任务记录新件＝crates/ 零触碰＝他窗在途件（probe_e246x_hotkeychain_ev.py/e246x-hotkeychain.txt·menu 域）零触碰零卷入＝工作件留 .local/battle-carry12-ev/ 不入仓。

## 消化续笔（2026-12-19·接棒窗 BATTLE-CARRY13-EV）

- 本窗续棒一（R550）留盘完成稿（三共享档 b-blob＋probe_battle_carry12b_ev.py＋battle-carry12b-ev.txt·05:56-05:57 落盘未提交）由接棒窗 BATTLE-CARRY13-EV 按死窗留盘件消化规程收编落库＝核验三件全过（probe --check 54/54 复跑＋摘要 --write 双跑同哈希 6379eb10…15bc＋三 b-blob 对 HEAD=802aad909 纯前缀/行级插入结构核验）＝台账 R550 节含消化注记＝本窗若复活拾取此续笔＝零触碰收班（勿重复提交勿重做勿再动三共享档）＝核转通知已由接棒窗 SendToSession 发出＝本窗世系＝开工基点 75604c3f8→R549 落库 39f921a8e（05:33）→续棒一稿（05:56-05:57）→判挂起待批·稿由接棒窗消化。
