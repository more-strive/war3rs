# BATTLE-CARRY4-EV 任务记录（battle 台账 R534·2026-12-18）

## 目标

battle 线取证窗（轮询调度派出·GLM-5.3-Flash·新窗非死窗接替）。面路由＝battle 台账 R533 节（BATTLE-CARRYCHK3-EV 落库 69b41696）沿留移交第一未闭件①「ai+0x2d0 旗 dword bit8=0x100 语义名（写站/读站谱按需）」闭合。纯取证零码：零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 crates；全量未跑（多窗口令）。

## 对账与取号

- 开工 fetch：HEAD=69b41696＝调度基点零前移；台账真身末节现读 R533＝R534 零占＝取 R534。
- 基准哈希：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a 动前实跑一致。
- 他窗在途件（git status：menu-parity-ledger/confirm.rs/p0_pages 测试/EVIDENCE.md/e0246/tr-glue/menu-confirmfix 记录＝menu/glue 域窗）零触碰零卷入。

## 证据 ID 与查库

- **E-0330（AI 域）既档命中（语义名零重证）**：docs/evidence/e0330.md:102＝CAiPlayer+0x2d0 16 枚标志位表「0x000100 GroupTimedLife」（AI3 刀定谳⑴）；e0330:58＝初值 0x00080181＝0x80000|0x100|0x80|0x1（slot==12 中立为 0）；e0330:42＝CAiPlayer::Init @0x6f89ca20/Create @0x6f89a440 点名；e0330:169＝bit20/0x100000 运行门既档；e0330:61＝[0x6fbf1854] 当前 AI 线程全局既档。
- **e0330 摘要既档**：evidence/summaries/e0330-ai-natives-static.txt:118 A063「reg=0x6f8932a7 fn=0x6f890a90 GroupTimedLife (B)V [common.ai]」；e0330-ai-natives-emu.txt:43 C07「GroupTimedLife toggles +0x2d0 bit 0x100: set=0x100, clr=0x0」PASS；e0330-drive-emu.txt:97 N33「0x6f890a90 空上下文无守卫陷阱 @0x6f890a9c」；e0330 Q1「Stub 0x6f70a0c0 == 33 c0 c3／语法检查器 0x6f6f5d00 binds 1291/1291」。
- **E-0211 既档**：e0211-natives.txt:2400＝native 1223 号 GroupTimedLife 表登记 0x6f70a0c0（语法检查器域形）。
- **空洞成立**：FUN_6f890a90 own-body 全库零在档（仅站级 A063/C07/N33）；FUN_6f8944e0/FUN_6f8944d0 全库零在档；CAiPlayer::Init extent 机器钉零在档；全库 [reg+0x2d0] imm32 站谱零在档——本刀四件新取证。
- 产品码对合（旁证·零触碰）：crates/war3/src/world_runtime/ai/player.rs FLAG_BITS[7]=0x100 GroupTimedLife；crates/war3/src/script_runtime/ai_natives/flags.rs SIMPLE_FLAG_SETTERS[7]；crates/war3/src/jass/native_table.rs:1202 登记地址 0x6f70a0c0。

## 定谳（六面·详见 e0278.md 增补注记四）

1. **语义名＝GroupTimedLife（三重对合）＝R533 沿留①闭合**：e0330:102 表＋C07 真字节既档＋产品码 FLAG_BITS[7] 同值。R533 读站 0x6f8a1d23 门语义＝「GroupTimedLife 旗置位→FUN_6f8a1cb0 AI guard 指派/回收核走 attack-captain 让位支」。
2. **FUN_6f890a90 own-body 全转录**［0x6f890a90,0x6f890acd) 61B/19 条＝AI VM GroupTimedLife 真实现：[0x6fbf1854]+0x2c CAgentPtr 取 ai（**无 null 守卫**＝N33 陷阱 @0x6f890a9c 精确对合）→arg 开关 or/and 0x100（站对 A）→双出口。caller＝E8/E9 恰 0＋dword 恰 1（注册 imm 场 0x6f8932a3＝A063 join）＝纯注册绑定面。
3. **FUN_6f8944e0 新登记**［0x6f8944e0,0x6f894505) 37B/10 条＝thiscall 直传型 bit8 开关 setter（双出口无缝续体·第一 ret 假界形态）＋FUN_6f8944d0 16B 掩码参数化 or 原语＝两体三通道零引用＝静态零引用死码候选（带界·族面活形对照 FUN_6f894510＝0x20 SetGroupsFlee null 线程守卫型）。
4. **CAiPlayer::Init extent 补钉**［0x6f89ca20,0x6f89cba6) 390B/85 条＝mov [esi+0x2d0],0→cmp eax,0xc（slot==12 中立）je 跳过→or 0x80181（含 bit8 默认置位）＝e0330:58 既档机器逐字 join。
5. **全库站谱**＝[reg+0x2d0] imm32 形（81/F7/C7）恰 79 站（逐站起点核验全过·零桥教训 152）＝AI 带 69＋带外 10（CUnit+0x2d0 UberSplat 域等既档域归属）＝bit8 面 {or 恰 2/and 恰 2/test 恰 1/or 0x80181 恰 1} 站谱全闭＋0x894 带 16 枚开关站对全景（e0330:102 表站级印证）＋bit20 第二写对 {0x6f89fde9/fdf7} 新读数。
6. **0x6f70a0c0 空桩身份精化**＝语法检查器 0x6f6f5d00 统一空桩（33 c0 c3 字节复钉）＝非 AI VM 真实现＝产品码 native_table.rs 登记地址归语法检查器域形注记（消费归写码窗）。

## 资源/REA 依赖

零 REA job（零桥 capstone＋PE 直读通道）；源数据＝testdata/WarcraftIIIFrozenThrone/Game.dll 真字节；工具＝capstone（python -I）。

## 实现范围

- 新件：evidence/parsers/probe_battle_carry4_ev.py（探针）、evidence/summaries/battle-carry4-ev.txt（摘要 6965B 纯 LF）、.zcode/plans/battle-carry4-ev-20261218.md（本记录）。
- 共享档增量（BLOBFILE 自 HEAD 真身·纯 LF 守恒·显式 --base）：docs/evidence/e0278.md 增补注记四（尾追加）、.zcode/plans/battle-parity-ledger.md R534 节（尾追加·节序断言 R533<R534）、docs/tracks/tr-battle.md 前沿行 R534 置顶（动态锚「已取证（battle R533」行 1:1 前插）。
- crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰（evidence_index_format 不适用）；工作件留 .local/battle-carry4-ev/ 不入仓。

## 验证结果

- probe_battle_carry4_ev.py：**150/150 SELF-CHECK ALL PASS**。--write 双跑＋--check 复跑同哈希 sha256 176547d36a6b0427b374e8bf58c93310f846af3e8113e8c4a411c86d4ae8201f（6965 字节纯 LF）。
- 自检红一笔＝全自身面机器读数为准修正（0x6f890acd 邻体头误读：尾后垫 cc×3、序言 0x55 实在 0x6f890ad0），非证据面缺陷。
- 纯取证零码＝cargo 门不适用；全量未跑（多窗口令）。

## 未决项（沿留移交 R535 起）

1. bit20 域第二写对 {0x6f89fde9 or/0x6f89fdf7 and} 宿主语义（0x6f89f 带·AI 域按需）。
2. FUN_6f8a4580 体级／FUN_6f675d20 体级／FUN_6f5f2f40 caller 面／FUN_6f633860 体级／FUN_6f677ef0 余六 caller 宿主（R533 沿留②–⑥承转原样）。
3. 链关支 ai=0 可达性（运行期面·禁自取）。
4. R529 沿留②–⑤原样。
5. 产品码 native_table.rs 登记地址归语法检查器域形注记——消费归写码窗（本窗零 crates）。
