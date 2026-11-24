# 对局线写码窗 R29：门③臂勘正消费刀（E-0257 增补五落码）

窗口：对局线写码窗（对局台账 R29），2026-11-24。纯消费零新 REA job。

## 目标

已落码的 `attack_gate` 模型与 R28 asm 定谳不符（门③臂归一化实参错），按 E-0257 增补五修正
五项：③臂、④臂与六段空变体臂复活、0xcd 臂与咨询体实参、槽选择体四处接线、公共尾弹跳栈注记。

## 开工核对

- 基点：`git fetch` 后本地 main=origin/main=`24630e50`（ahead/behind 0/0）；任务书引用
  `d3ddbd4d`（E-0257 增补五）、`d5462495`（R27）均在 main 祖先链。
- 基准哈希实测：Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`、
  War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`——吻合 EVIDENCE 基准表。
- 入口文档已读：PROJECT/EVIDENCE/TRACKS（TR-BATTLE 节可写刀行=本刀）/e0257.md 全文/
  summaries/e0257k-atk-asm.txt/台账 R26..R28。
- 工具链：`HKCU\Environment` CARGO_HOME=`D:\c-migrated\.cargo`、RUSTUP_HOME=`D:\c-migrated\.rustup`；
  cargo/rustc 1.96.0（命令内显式 export，未裸跑 rustup）。构建目录=`target2`（24630e50 钉定）。
- 哨兵：`window_stage.py sentinel --fix` = clean。工作树唯一他窗在途改动=`.gitignore`
  （`target*/*` 归并，疑属 24630e50 的收尾），不碰不提交。

## 证据依赖（全部在库，零新 job）

| raw（`evidence/raw/`） | sha256 | 调用 | 函数 | 用途 |
|---|---|---|---|---|
| out-20261124043905-e0257m-atk-callsite-bodies-0x6z.json | 502e0963…f8369ea | #5 | FUN_6f68aa30 门体 asm（143 条） | 契约 C1–C3 |
| out-20261124042427-e0257k-atk-asm-8ypw.json | b30362c7…2b5851 | #1 | FUN_6f479450 槽选择体 asm（155 条） | 契约 C4 |
| 同上 | | #2 | FUN_6f3f6cc0 公共尾 asm | 契约 C5 |
| 同上 | | #9 / #10 | FUN_6f690dd0 / FUN_6f68a650 asm | 实参与 `RET n` 旁证（不转录） |
| out-20261119234609-e0257j-atk-gates-8bse.json | 900a5b56…（HEAD blob LF 形） | #0/#3/#4/#5 | 门体/位组装/发布体/归一化伪码 | R27 既有、本刀未改面的对照 |
| out-20261118013748-job-522c.json | — | #0 | FUN_6f47c060 槽有效体伪码 | oracle 钩子（本刀未改面） |

五份 e0257k..o raw 的 sha256 与 e0257.md 增补五登记值逐一吻合；全部 subject.digest=`e04d1716…`。

**门体伪码与 asm 的差异只有一处**：e0257j #0 伪码 `uVar1 = FUN_6f68c7b0(); uVar3 = in_ECX & uVar1;`
——归一化的 ECX 被 Ghidra 折叠不可见，R27 默认它是门掩码；asm `0x6f68aa69 MOV ECX,EDX` 证明
是 EDX 旗。其余各臂（含 0xcd 臂读 `uVar1`）伪码与 asm 一致。R26/R27 的「恒等⇒死码」负观察
全系于这一处默认。

## oracle 方法（预期值一律取解释器输出，不手算）

`.local/r29-attack-gate-consume-20261124/`：

- `x86emu_r29.py`：微型 x86 解释器，**直接执行 raw 里的两份 asm listing**（门体+槽选择体合成
  一个程序，选择体 `CALL 0x6f68aa30` 真跳进门体执行）。钩子=记录实参+按脚本值返回：归一化
  （八段 select 项由正则从 e0257j #5 伪码原文解析）、位组装/槽有效体（从伪码转录的 Python，
  本刀未改面）、其余被调。
- `selftest_r29.py`：40 项手算锚点全过（先证解释器可信）。
- `oracle_r29.py`：产出全部预期值（`oracle_out.txt`/`expected_r29.json`/`gen_r29.txt`）。

**实录**：本窗设计向量时手算位运算滑位 **9 次**（22-23 段两向量掩码对调、24-25 基码向量漏清
bit25、「旗含 0x400000」向量在 22-23 段先空、n(0x5a5a) 误补两段默认位、n(0x2000000) 高位错、
W1 两次与 W2 槽0 手配不成立），全部由解释器对照 asm 纠正。解释器**核心**（两份 listing 的指令解释）零错；其钩子侧另有
三处本窗转录/生成错误，由与 Rust 的逐场景轨迹对比钉出（见「验证结果·oracle 收敛」）。另查出
LCG 奇偶交替伪影
（乘数/加数皆奇⇒每轮首个抽取奇偶恒定，随机扫描须显式清掩码 bit0）。
独立性口径：门体/选择体控制流与归一化=独立于 Rust 转录；位组装/槽有效体的 Python 转录与
Rust 同出一份伪码（歧义处同判读），不构成独立复核——该两面本刀未改动。

## 证据契约（逐条对应刀面五项；地址=raw asm）

### C1 门③臂：归一化实参=EDX 旗

- `0x6f68aa69 MOV ECX,EDX` → `0x6f68aa6b CALL 6f68c7b0`（EAX=n(旗)）
- `0x6f68aa70 MOV ESI,EBX` → `0x6f68aa72 MOV [EBP+8],EAX`（**覆写门自身 p1 栈槽**）→
  `0x6f68aa75 AND ESI,EAX` ⇒ `uVar3 = 掩码 ∧ n(旗)`，n(旗) 驻 `[EBP+8]`。
- 全部段空测试（`0x6f68aa77/8f/ab1/ad9/ab17/ab5d/ab7c`）读 ESI；变体选择式读 EBX=原始掩码。

### C2 ④臂与六段空变体臂可达

- ④臂 `0x6f68aa77 TEST ESI,0x7fe; JZ`→`0x6f68aa7f..83 CALL 6f690dd0`（**ECX=EBX 原始掩码、
  EDX=EAX 即 n(旗)**），返值即门返值。n(旗) 的 0x7fe 段=旗自有位或默认 0xe，可缺掩码位 ⇒ 可达。
- 六变体=段空∧原始掩码判定位在：24-25→`0x74`（`0x6f68aaa2 AND EBX,0xffffffdc`+`0x98`）、
  20-21→`0x96`（`0x3a`+`0x5c`）、26-27→`0x9b`（无 AND，+`0x9c`）、22-23→`0x97`（`0x25`+`0x72`）、
  28-29→`0x9d`（`0x41`+`0x5c`）、30-31→`0x9e`（`0x42`+`0x5c`）。n(旗) 每段只保留旗自有位或
  单一默认位 ⇒ 段可空。
- 撤销 `ATTACK_GATE_DEAD_VARIANTS` 与「恒等⇒死码」码注/测试断言。

### C3 0xcd 臂与咨询体实参

- 0xcd 臂位测试=`0x6f68ab48 TEST dword ptr [EBP+8],0x400000`——`[EBP+8]` 已是 n(旗)。
- 走查体 ECX=`0x6f68ab3d MOV ECX,EAX`（EAX=门 p2，`0x6f68ab36` 装入）——R27 注「ECX 绑定
  未证」至此钉定。
- 咨询体=`0x6f68aafd PUSH [EBP+0x14]`、`0x6f68ab00 MOV EDX,EDI`、`0x6f68ab02 MOV ECX,EAX`
  （EAX 自 `0x6f68aa6b` 起未改写=n(旗)）、`PUSH [EBP+0x10]`、`PUSH [EBP+0xc]`、
  `0x6f68ab0a CALL 6f68a650` ⇒ `(ECX=n(旗), EDX=EDI〔p1 或 0xf 改写〕, 栈参=门的 p2,p3,p4)`；
  被调 `RET 0xc`（e0257k #10）。`0x6f68aafb JZ`：EDI==-1 不咨询。
- 咨询体首句 `(ECX&0x1f000)==0x1f000→返 0`（e0257k #10 `0x6f68a65a..6a6e`）——ECX 必须是
  n(旗) 的实际影响面：n(0) 段满即放行。

### C4 槽选择体四处接线（FUN_6f479450）

1. **位组装 ECX=目标、返值捕获**：`0x6f47947f MOV ESI,[EBP+8]`→`0x6f479482 MOV ECX,ESI`→
   `0x6f479484 CALL 6f691240`→`0x6f47948b MOV [EBP-0x20],EAX`；`[EBP-0x20]` 全程恒定，
   `0x6f479544`/`0x6f4795f1` 取作门 ECX。
2. **门 EDX=武器卡**：`0x6f47953d MOV EDX,[EDI+ESI*4+0x218]`；门栈参
   `0x6f47954a..550 PUSH -1,0,0,-1`→`0x6f479552 CALL 6f68aa30`。
3. **归一化 ECX=武器卡、返值 OR 累积**：`0x6f479529 MOV ECX,[EDI+ESI*4+0x218]`→
   `0x6f479530 CMP ECX,1`→`0x6f479535 INC [EBP-0xc]`→`0x6f479538 CALL 6f68c7b0`→
   `0x6f479547 OR [EBP-0x10],EAX`；**复查门 EDX=累积**：`0x6f4795ee MOV EDX,[EBP-0x10]`→
   `0x6f4795f1 MOV ECX,[EBP-0x20]`→`0x6f4795fc CALL 6f68aa30`→`0x6f479603 CMOVNZ EBX,EAX`。
4. **双旗 ECX=[this+0xf4+slot*4]**：`0x6f47959f MOV EBX,[EDI+ESI*4+0xf4]`（无条件）→
   `0x6f4795a8 MOV ECX,EBX`→`CALL 6f695270`／`0x6f4795c6 MOV ECX,EBX`→`CALL 6f6952b0`。

附带钉定：卡跳过集 `0x6f47950f..527`={0x80,1,0x40,0x100}；0x36/0xbc 存码后
`JMP 0x6f479568` 续循环；`0x6f47955b CMP EBX,EAX; CMOVL EAX,EBX`=**有符号** min，携带码=
单一寄存器 EBX（R27 模型 `best`/`carried` 两变量系伪码形，asm 为一）。

### C5 公共尾弹跳栈（FUN_6f3f6cc0）

- `RET 0xc` 三栈参；`0x6f3f6cd6 CALL 6f038ae0`（ECX=ESI 能力）；`0x6f3f6ce7 CALL 6f3f88b0`
  （ECX=能力、索引 0）。
- 四虚槽：`0x6f3f6cf2 CALL [EDX+0x2d0]`→r1；`0x6f3f6cfc PUSH EAX`→`0x6f3f6cfd CALL [EDX+0x2cc]`
  →r2；`0x6f3f6d03 PUSH EAX`（r2）→`0x6f3f6d06 PUSH ECX`→`0x6f3f6d07 PUSH ESP`→
  `0x6f3f6d0a CALL [EAX+0x2c4]`；`0x6f3f6d12 PUSH ECX`→`0x6f3f6d13 PUSH ESP`→
  `0x6f3f6d16 CALL [EAX+0x2c8]`。
- 发布尾调只显式压两个：`0x6f3f6d1c MOV ECX,[EBP+8]`、`0x6f3f6d1f MOV EDX,EBX`、
  `0x6f3f6d21/0x6f3f6d22 PUSH EDI`×2→`0x6f3f6d23 CALL 6f3ff2e0`。发布体被调侧 param_1/2=
  两次 `PUSH EDI`；param_3..6=紧邻其下的驻栈字=上述弹跳残留，非独立实参。
- **未证边界**：驻栈字↔param 的逐字对位取决于 vt+0x2cc/0x2c4/0x2c8 目标体的栈清理约定
  （四虚槽目标体沿留）。Ghidra 伪码 `FUN_6f3ff2e0(param_3,param_3,&uStack_24)` 是按 cdecl
  假设的渲染——R27「param_3=vt+0x2c8 出参地址」「调用侧只见 3 个压栈」「param_4..6 缺真值」
  均此伪影。

## 验收输入/预期（oracle 直算；`GATE_FULL=0xfff0_0ffe`，`LOW=0x1557`=脚本 FUN_6f690dd0 返值）

### V1 门体定向向量（raw=e0257m #5）——③臂三类+六变体+④臂+0xcd+咨询

| # | 掩码 | 旗 | 其余 | 预期 |
|---|---|---|---|---|
| a1 | FULL | 0 | | 0 |
| a2 | FULL&~0x3000000 | 0 | | 0x98 |
| a3 | (FULL&~0x3000000)\|0x2000000 | 0 | | 0x98（n(0) 无 bit25） |
| a4 | (FULL&~0x7fe)\|0x400 | 0 | r=LOW | LOW；`6f690dd0(ECX=0xfff00c00, EDX=0xfdd1f00e)` |
| a5 | FULL&~0x400000 | 0 | p2=0x3000,walk=1 | 0（n(0) 含 0x400000）；走查被咨询 |
| b1 | FULL&~0x2000000 | 0x2000000 | | **0x74** |
| b2 | FULL&~0x100000 | 0x100000 | | **0x96** |
| b3 | FULL&~0x4000000 | 0x4000000 | | **0x9b** |
| b4 | FULL&~0x800000 | 0x800000 | | **0x97** |
| b5 | FULL&~0x10000000 | 0x10000000 | | **0x9d** |
| b6 | FULL&~0x40000000 | 0x40000000 | | **0x9e** |
| c1 | (FULL&~0x7fe)\|0x200\|0x400 | 0x200 | r=LOW | 0（旗与掩码低位有交集） |
| c2 | (FULL&~0x7fe)\|0x400 | 0x200 | r=LOW | LOW；`6f690dd0(0xfff00c00, 0xfdd1f200)` |
| c3 | FULL | 0x2000000 | | 0（段内两位齐） |
| c4 | FULL | 1 | | 0xdd |
| d1 | FULL&~0x400000 | 0x800000 | p2=0x3000,walk=1 | **0xcd** |
| d2 | FULL | 0x400000 | p2=0x3000,walk=1 | 0（**旗含 0x400000**） |
| d3 | FULL&~0x400000 | 0x400000 | p2=0x3000,walk=1 | 0x72（22-23 段先空） |
| d4 | FULL&~0x400000 | 0x800000 | p2=0x3000,walk=0 | 0 |
| d5 | FULL&~0x400000 | 0x800000 | p2=0,walk=1 | 0；走查不被咨询 |
| e1 | FULL | 0x5a5a | p1=0,p2=0x3000,p3=0x1111,p4=0x2222,con=0x55 | 0x55；咨询`(ECX=0xfdd05a5a, EDX=0, [0x3000,0x1111,0x2222])` |
| e2 | FULL | 0x5a5a | p1=-1,p2=0x2000∧bit,p3,p4,con=0x55 | 0x55；咨询`EDX=0xf`，栈`[0x2000,0x1111,0x2222]` |
| e3 | FULL | 0x5a5a | p1=-1,p2=0x3000,con=0x55 | 0；不咨询、走查被咨询 |
| e4 | FULL&~0xc000000 | 0x5a5a | p1=0,p2=0,con=0x55 | 0x9c；不咨询 |
| e5 | FULL | 0x5a5a | p1=0,p2=0x3000,p3,p4,con=0 | 0；咨询+走查 |

### V2 门体随机扫描（p1=-1,p2=0；LCG 种子 20261124；4096 样本；掩码/旗清 bit0；r=LOW）

直方图：0×195、0x5c×972、0x72×237、**0x74×246、0x96×286、0x97×49、0x9b×71、0x9d×25、
0x9e×15**、0x98×1547、0x9c×389、④臂(LOW)×64。
FNV-1a(code, ④臂?,ECX,EDX, 咨询?,ECX,EDX,s0,s1,s2, 走查?) = **0x9eed88a0**（16512 字）。

全臂扫描（p1/p2/改写位/走查/咨询返值按位取；种子 20261125）：FNV-1a = **0xae802b10**
（19402 字）。

### V3 槽选择体四处接线（raw=e0257k #1）

- **W1 组装 ECX=目标**：目标非单位（`vt+0x114()=0x55d00106`、`[+0x20]&8=0`、`vt+0x13c()=0`
  ⇒ 掩码 0x55d00106），卡=[0x200, 2]，r=0x60 ⇒ 选中槽 1（ret 0/out 1）；journal：
  `BitsAssembled(0x55d00106)`、`Gate(0x55d00106, 0x200)→0x60`、`Gate(0x55d00106, 2)→0`。
- **W2 门 EDX=武器卡**：目标单位默认位串+[0x24c]=6（掩码 0x55900006），卡=[2, 0x2000000]，
  tft、[0x15c]=1、旗 A 设置开、f4=[4,0] ⇒ ret 0x36；`Gate(0x55900006, 2)→0`→旗 A(4) 触发；
  `Gate(0x55900006, 0x2000000)→0x74`。
- **W3 归一化 OR 累积/复查门 EDX=累积**：目标非单位 `vt+0x114()=0x55300006`，卡=[0x2000000,
  0x8000000] ⇒ `Normalize(0x2000000→0xfed1f00e)`、`Gate(…,0x2000000)→0x74`、
  `Normalize(0x8000000→0xf9d1f00e)`、`Gate(…,0x8000000)→0x9c`、复查
  `Gate(0x55300006, 0xffd1f00e)→0x72` ⇒ ret **0x72**（单卡复查只会得 0x74 或 0x9c）。
- **W4 双旗 ECX=[this+0xf4+slot*4]**：单位+[0x24c]=6，卡=[6,6]，tft、[0x15c]=[0x158]=1、
  两设置开、f4=[4,6] ⇒ ret 0xbc；`旗A(槽0,ecx=4)触发`、`旗A(槽1,ecx=6)未触发`、
  `旗B(槽1,ecx=6)触发`。
- 两站门栈参恒 `(-1,0,0,-1)`（解释器对每次门调用断言）。

### V4 脚本门码流 256 场景（重生：双旗 ECX 并为 f4 单抽；LCG 种子 20261123）

逐场景 (返回码, `*param_2`, 门调用数, 评估槽数) 表=`gen_r29.txt`；轨迹 FNV-1a=**0xb22a5436**。

### V5 真门随机对拍（选择体×门体一体解释；LCG 种子 20261124；4096 场景；r=LOW）

轨迹 FNV-1a=**0x1821b5e9**（59526 字）；产出 (ret,out)：(0,0)×158、(0,1)×195、0x72×55、
0x96×284、0x98×445、0x9c×92、0xbc×47、0xdd×2820；④臂触达 898 次；咨询/走查 0 次（栈参恒 -1,0）。

## 未决项（沿留，本刀不碰）

- 四虚槽目标体（vt+0x2c4/0x2c8/0x2cc/0x2d0）⇒ 驻栈字↔发布体 param_3..6 逐字对位未证。
- R28 所列 14 个 callee、FUN_6f6bd110 深剖面、0x6fbe4238 单例、'lga+' 对象域、unit 域
  vt+0x114/[+0x248]/[+0x24c] 写站。
- FUN_6f690dd0（④臂体，e0257k #9 asm 在库——纯寄存器、零 callee、码族 0x5e..0x67/0x78/
  0x89..0x93）与 FUN_6f68a650（咨询体，#10 asm 在库——依赖 0x6fbe4238 单例+6f1c4fe0/
  6f1ccfd0 两 callee）本刀**未转录**，仍以返值显式供给。
- 双旗 FUN_6f695270/6f6952b0 的按键读体 FUN_6f02a380 键参（寄存器不可见）。
- 第二选择体 FUN_6f479620/复合查询体 FUN_6f68abb0/快照薄壳 FUN_6f68acb0（R28 已录调用点，
  行为未落码）。

## 实现范围

- `crates/war3/src/world_runtime/attack_exec.rs`（武器槽选择域节）：`attack_gate` ③臂改正+
  `AttackGateInputs` 补 p3/p4、`AttackGateResult` 改 `low_enum`/`consult`/`consulted_470a60`；
  `WeaponGateCall`/`GateStackArgs`/`GateLowEnumArgs`/`GateConsultArgs` 新类型与常量锚
  `FN_GATE_LOW_ENUM`/`FN_GATE_CONSULT`；`weapon_slot_select`（真接门体）+`weapon_slot_select_with`
  （门体注入形）；`WeaponSlotSelectInputs` 改 `target: AttackBitsInputs`/`r_690dd0`，
  `WeaponSlotFace` 增 `field_f4`，`SelfFlagInputs` 撤 `ecx`；journal `BitsAssembled{mask}`/
  `Normalize{card,value}`/`Gate{call,code}`/`SelfFlagA·B{slot,ecx,tripped}`。
- `crates/war3/src/world_runtime/attack_chain.rs`：`ATTACK_GATE_DEAD_VARIANTS` 撤销、
  `ATTACK_GATE_CODES` 并入六变体（十三值）；`EffectTailInputs` 以 `publish_bounce` 替
  `publish_p3..p6`、增 `vt_2d0_out`/`vt_2cc_out`；`EffectAssemblyCall::TailVt2d0{out}`/
  `TailVt2cc{arg,out}`；`effect_tail` 与常量/节头注记按 asm 改正。
- `crates/war3/tests/attack_chain_e0257_e0247.rs`：G3 重导（8 测）、G6 重写（4 测）、G7/G8
  输入与调用序同步、r6 锚、模块头。
- 未动：FUN_6f690dd0/FUN_6f68a650 体（显式返值）；增补五沿留各件。

## 验证结果

- 定向：attack_chain_e0257_e0247 **41/41**；melee_parity_e2e_b8 **3/3**；evidence_index_format
  **5/5**。
- 全量：`powershell -NoProfile -ExecutionPolicy Bypass -File war3rs.ps1 test` = 2894 passed/0 failed/0 ignored（286 结果块全 ok、退出码 0；LNK1104 风暴下前两轮全量止于链接阶段零测试运行，经累计 57 轮 `cargo test --workspace --no-run` 预热后正式轮零 LNK1104）。
- oracle 收敛：修掉解释器侧三处自身错误后，脚本 256 场景轨迹 FNV=0xb22a5436、真门 4096 场景
  轨迹 FNV=0x1821b5e9，与 Rust 独立跑出的值逐位相同（V4/V5 两节即终值）。
- rustfmt：三个触及文件单文件格式化（`rustfmt --edition 2021 <file>`），盘面写为纯 LF。
- 提交基点复核：作业期间 HEAD 前移至 `5af67d97`（他窗 `scripts/window_stage.py` 行尾守卫一笔，
  仅动 `scripts/` 两文件，与本窗零交叠）；全量与三定向套件均在该 HEAD 上跑；共享文档
  （EVIDENCE/TRACKS/e0257/台账）相对 HEAD 的差异只含本窗增量；八个提交文件盘面与库内均为
  纯 LF（CR=0）。
