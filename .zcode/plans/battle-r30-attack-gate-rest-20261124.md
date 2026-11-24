# 对局线写码窗 R30：攻击允许门余面写码（E-0257 增补五余面——门尾两体转录+门其余四调用站）

窗口：对局线写码窗（对局台账 R30），2026-11-24。纯消费零新 REA job。承接 R29 收班建议「下一刀=写码」。

## 目标

把 R29 沿留的两块在库未落码面写完：

1. **门尾两体**：④臂体 `FUN_6f690dd0`（全闭）+ ⑦臂关系咨询体 `FUN_6f68a650`（至两检查结果显式）。
2. **门其余四调用站宿主**：第二选择体 `FUN_6f479620`／快照体 `FUN_6f685560`／复合查询体
   `FUN_6f68abb0`／薄壳 `FUN_6f68acb0`。

闭后攻击允许查询面自调用站至门尾只剩库内无体被调的显式输入。

## 开工核对

- 基点：`git fetch` 后 HEAD=origin/main=`83c27ac4`（R29 落位），ahead/behind 0/0。
- Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 实测吻合；哨兵 clean。
- 作业期间他窗落三笔纯文档提交（`ef9de063` E-0300 增补五、`d02ca15b` E-0295 注记六、`b3d5775f` 菜单
  台账补记）——提交前复核 HEAD=origin/main=`b3d5775f`；域内文件（attack_exec/attack_chain/测试/e0257.md/
  TRACKS/台账）自 `83c27ac4` 无人动过。
- 工作树他窗在途改动=`.gitignore`，不碰不提交。

## 先查库（命中引用，不重复取证）

| 地址 | 既有定谳 | 出处 |
|---|---|---|
| `DAT_6fbe4238` | 全局对象单例（两检查的 ECX；静态零） | E-0109/0124/0126/0132/0138/0147 多处互证 |
| `FUN_6f02fbf0` | AGILE is-derived 判定（记忆化） | E-0197/E-0215/E-0239 |
| `FUN_6f03b720` | 位置提供者展开（out[0]=x/out[1]=y） | E-0250/E-0253；`camstate.rs` 注记同体 |
| `FUN_6f46f440` | 能力记录 GetOrAdd | E-0257 事实A |
| `FUN_6f667470`/`FUN_6f691240`/`FUN_6f68c7b0`/`FUN_6f47c060` | R27/R29 已落码 | 本仓 |
| `6f1c4fe0`/`6f1ccfd0`/`6f63a8d0`/`6f53b6f0`/`6f52b590`/`6f1b9690` | **库内无体**（只在别处调用点出现）——按地址命名、显式输入，不发明语义 | jobs=0 |

## 证据依赖（全部在库，零新 job）

| raw（`evidence/raw/`） | 调用 | 函数 | asm 条数 |
|---|---|---|---|
| out-20261124042427-e0257k-atk-asm-8ypw.json（b30362c7…） | #9 | FUN_6f690dd0 门④臂低段枚举体 | 101 |
| 同上 | #10 | FUN_6f68a650 门⑦臂关系咨询体 | 109 |
| 同上 | #3 | 七体批伪码（含上两体） | — |
| out-20261124043905-e0257m-atk-callsite-bodies-0x6z.json（502e0963…） | #1 | FUN_6f479620 第二选择体 | 109 |
| 同上 | #2 | FUN_6f68abb0 复合查询体 | 95 |
| 同上 | #3 | FUN_6f685560 快照体 | 77 |
| 同上 | #0 | 四簇宿主批伪码 | — |
| out-20261124044140-e0257n-atk-gate6-yzow.json（238934c4…） | #2 / #1 | FUN_6f68acb0 薄壳 asm / 伪码 | 14 |

判读摘要=`evidence/summaries/e0257k-atk-asm.txt` 三·6/7 与五节（R28）。asm 与伪码逐体交叉核对过。

## 摘要判读勘正（oracle 从 raw 直算）

1. **R28 摘要三·7「码族 {0x84..0x88} 或 0x100（对应位置位时覆写）」笔误**：选择式
   `(-(cond) & 0xffffff7b) + 0x85` 在条件成立时项消失，返回 **0**（非 0x100）。咨询体 33×12
   穷举矩阵返回码只有 0 与 0x84..0x88，无 0x100——对应位置位=放行，与它其余放行路径一致。
   按 0x100 建模会把「放行」做成失败码。
2. R28 摘要三·6 掩码侧 bit1/bit2 码：`0x89+(EDX&6≠0)` 与 `0x89+2·(EDX&6≠0)`——即 bit1 为
   0x89/0x8a、bit2 为 0x89/0x8b 两值（摘要行文易读成单值）。
3. `[obj+0x33]`（位组装首字母）= `[obj+0x30]` 双字的最高字节（同一内存）：R27 的
   `AttackBitsInputs.byte_20` 字段名与其文档「[obj+0x20]」均错——实际读 `*(byte*)(obj+8)`
   （e0257j #3 伪码原文 `*(byte *)(in_ECX + 8) & 8`）。**本刀改名 `byte_08` 并改文档**。

## oracle 方法（预期值一律取解释器输出，不手算）

`.local/r30-attack-gate-rest-20261124/`（R29 解释器不动，以扩展模块并入新 listing）：

- `x86emu_r30.py`：在 `../r29-attack-gate-consume-20261124/x86emu_r29.py` 上并入六份 listing
  （门尾两体+四宿主），门体/槽选择体沿用 R29 的 listing；门尾两体由 R29 的脚本钩子改为**被解释**；
  库内无体被调挂脚本钩子并记录实参。新增 `FS:[..]` 段前缀解析（SEH 帧链按普通内存）与入口观察器。
- `oracle_r30.py` → `oracle_out_r30.txt` / `expected_r30.json` / `gen_vectors_rust.txt`（定向向量
  逐字序列的 Rust 字面量，由 `splice_test_literals.py` 机械拼入测试，不手抄）。
- **回归**（D 节）：R29 旧 oracle（门尾=脚本钩子）vs R30（门尾真解释）同流 4096 样本——
  非④臂 4032 个逐样本同码、④臂触达集合一致（64 个）；R29 脚本门码流 256 场景哈希不变。
- 定稿前四补（均因发现输入面/对照面缺口）：查询体三处接线点入输入面（自身 `[+0x60]&1` 读数、走查
  返值、自身句柄——此前恒 0/空）、撤出体不读不写的 `param_1` 引用计数；W1..W4 接线向量与门体
  34 向量的轨迹哈希并入；定向向量字序列导出；低段枚举体补定向位型。

## 证据契约（地址=raw asm）

### C1 门④臂体 FUN_6f690dd0（e0257k #9）——纯寄存器，`ECX=原始掩码`、`EDX=n(旗)`，裸 RET

- `EDX &= 0x7fe`（0x6f690dd0）后：
  - `==2`：`ECX&8==0` → `ECX&0x10 ? 0x8d : 0x5e`（0x6f690ddb..f6）；否则落 0x8c。
  - `4/8/0x10/0x20/0x40/0x80/0x100/0x200/0x400` → `0x5f/0x60/0x61/0x62/0x63/0x64/0x65/0x66/0x67`。
  - `0x48`、`0xc8` → `0x78`（0x6f690e5a..e6b）。
  - 其余（多单例位）：`EDX &= 6`（0x6f690e6d）后按 ECX 低位枚举——`CL&2` → `0x89+(EDX≠0)`；
    `CL&4` → `0x89+2·(EDX≠0)`；`CL&8`→0x8c；`0x10`→0x8d；`0x20`→0x8e；`0x40`→0x8f；
    `(char)ECX<0`（bit7）→0x90；`0x100`→0x91；`0x200`→0x92；`ECX&0x400`→0x93 否则 **0**。

### C2 门⑦臂关系咨询体 FUN_6f68a650（e0257k #10）——`RET 0xc`，ECX=n(旗)、EDX=EDI、3 栈参

- 调用形（门内 0x6f68aafd..0x6f68ab0a）：`(p1,p2,p3) = (门 p2, 门 p3, 门 p4)`。
- 序：`(ECX&0x1f000)==0x1f000 → 0`（0x6f68a65a..a66e，段满放行=常态）→ `p2==0`：`EDI=p3`，
  `EDI==-1 → 0`（0x6f68a682）；否则 `EDI = p2->vt+0xec()`（调用指令 0x6f68a691）→
  `p1!=0 ∧ p1==p2` → `(ECX&0x1000)?0:0x85`（0x6f68a6a7..c3）→
  `EDX==EDI` → `(ECX&0x2000)?0:0x84`（0x6f68a6c6..e6）→
  `6f1c4fe0(ECX=[0x6fbe4238], EDI, EDX)`：`==0 → (ECX&0x10000)?0:0x88`（0x6f68a6e9..716）→
  `6f1ccfd0(同)`：`!=0 → (ECX&0x4000)?0:0x86`（0x6f68a719..748）；否则 `(ECX&0x8000)?0:0x87`。
- 显式输入：`p2->vt+0xec()` 返值、两检查返值（体不在库）。

### C3 第二选择体 FUN_6f479620（e0257m #1）——thiscall+2 栈参，`RET 0x8`

- 掩码=`[param_1+4]`（0x6f47965c，预组装域；**无位组装调用、无 TFT 自目标双旗**）。
- 槽循环与 FUN_6f479450 同构：有效体→走查阶梯→卡跳过集→`INC [EBP+8]`（评估计数，复用
  param_1 槽）→`n(卡)` OR 累积（0x6f4796d3）→门(ECX=掩码, EDX=卡, -1,0,0,-1)（0x6f4796de）。
- 门=0 → `*param_2=slot`、返 0（0x6f47971b）；门≠0 → `min(携带,门码)`（有符号，0x6f4796e7）。
- 槽尽（0x6f4796f8..74b）：`*param_2=-1`；评估数==1→携码；==0→0xdd；否则复查门
  (ECX=掩码, EDX=OR 累积)≠0 则覆写携码。

### C4 快照体 FUN_6f685560（e0257m #3）——`ECX=out`、`param_1=unit`，`RET 0x4`；SEH 帧

- `vt+0xb8(&v)` → 位置提供者（0x6f685595）→ `6f03b720(提供者, &v)`（0x6f68559d）。
- 写序：`out+0 = [unit+0x30]`（0x6f6855a7）→ `out+0xc = unit->vt+0xec()`（0x6f6855ab）→
  `out+4 = FUN_6f691240(unit)`（0x6f6855b6）→ `out+0x10/+0x14 = v.x/v.y`（0x6f6855c3/c9）。
- 类型门：`6f02fbf0(ECX=unit->vt+0x1c(), EDX=FUN_6f667470())`（0x6f6855d2..e5）≠0 →
  `INC [unit+4]`（0x6f6855f3）→ `out+8 = [unit+0x248]`；否则 `out+8 = 0`（0x6f685601..60b）。
- 引用释放（0x6f685612..61b）：类型门过则 `DEC [unit+4]`，归零 → `unit->vt[0]()`。

### C5 复合查询体 FUN_6f68abb0（e0257m #2）——`ECX=unit`、`EDX=旗`、2 栈参，`RET 0x8`

- `type = unit->vt+0x1c()`（0x6f68abc2）。
- 早退域 = `(旗&0x800)==0 ∧ [unit+0x20]&1`（0x6f68abc5..bda）：
  `type != FUN_6f63a8d0()` ∨ `param_1==0` ∨ `(param_1+0x20)&1` → 错误对象路径
  （0x6f68ac22）：`6f1b9690(ECX=&槽, unit)` 写出对象 → `obj!=0 ∧ (obj+0x5c)&0x10` → 0xa9，否则 0xaa；
  `obj!=0`：`DEC [obj+4]` 归零 → `obj->vt[0]()`。
  否则：`6f53b6f0(0,0,1,1)` → 记录 → `6f46f440(param_1, 记录)`：空 → 0xaa；
  `6f52b590(记录, unit)`：==0 → 0xaa；≠0 → 主路。
- 主路（0x6f68ac5a..ac94）：`mask = FUN_6f691240(unit)`；`type==FUN_6f667470()` →
  `p1 = unit->vt+0xec()`（0x6f68ac7b）、`p2 = unit`，否则 `p1 = -1`、`p2 = 0`；
  **门 `(ECX=mask, EDX=旗透传, p1, p2, param_1, param_2)`**（压栈序 0x6f68ac86..ac93），返值即返。

### C6 薄壳 FUN_6f68acb0（e0257n #2）——`ECX=ctx`、`EDX=旗`、2 栈参，`RET 0x8`

- `EAX=-1`；`[ctx+4] 低字节 & 0x1e ≠ 0` → `EAX=[ctx+0xc]`（0x6f68acb3..bc）。
- 门 `(ECX=[ctx+4], EDX=透传, p1=EAX, p2=0, p3=param_1, p4=param_2)`（0x6f68acbf..ccb）。

## 验收输入/预期（oracle 直算；`FULL=0xfff0_0ffe`；FNV=逐 u32 小端四字节的 FNV-1a）

### V1 低段枚举体穷举（C1）

ECX bits 0..10 全型（2048）× EDX 低段 25 型，行主序：FNV(code 序列)=**0x351bea55**（51200 字）。
直方图：0×26、0x5e×512、0x5f..0x67 各×2048、0x78×4096、0x8a×13312、0x8b×6656、0x8c×4352、
0x8d×2176、0x8e×832、0x8f×416、0x90×208、0x91×104、0x92×52、0x93×26。
定向：ECX=0 单例 `0xe→0`、`2→0x5e`、`4→0x5f`、…、`0x200→0x66`、`0x400→0x67`、`0x48/0xc8→0x78`；
掩码单位、EDX=0x7fe：`0x2→0x8a`、`0x4→0x8b`、`0x8→0x8c`…`0x400→0x93`；位型 0x2 看掩码 bit3/bit4
（`(0x10,2)→0x8d`、`(8,2)→0x8c`、`(0x18,2)→0x8c`）；`(2,0x12)→0x8a`、`(0x10,0x12)→0x8d`。

### V2 咨询体分臂矩阵（C2）

ECX 段 12..16 全型 32 + 全 1，×12 臂（33×12 码表入测试）；逐例「[code]+事件序列」
FNV=**0xa2e345af**（4911 字）。码直方图：0×236、0x84×32、0x85×32、0x86×32、0x87×16、0x88×48
——**无 0x100**。定向：`ecx=0` 臂1→0x85、臂2→0x84、臂3→0x88、臂4→0x87、臂5→0x86；位置位→0；
`ecx=0x1f000` 全臂→0 且零事件。臂1（p1==p2）仍先调 `p2->vt+0xec()`。

### V3 门体向量重导（raw e0257m #5；门尾真解释）——34 行，轨迹合 FNV=**0x982a4bba**（235 字）

| # | 掩码 | 旗 | 其余 | 预期 |
|---|---|---|---|---|
| a4 | (FULL&~0x7fe)\|0x400 | 0 | | **0x93**；`6f690dd0(0xfff00c00, 0xfdd1f00e)` |
| c2 | (FULL&~0x7fe)\|0x400 | 0x200 | | **0x66**；`6f690dd0(0xfff00c00, 0xfdd1f200)` |
| e1 | FULL | 0x5a5a | p1=0,p2=0x3000,p3=0x1111,p4=0x2222；vt_ec{3000:0xec1,1111:0xec2} | 0x88；咨询`(0xfdd05a5a,0,0x3000,0x1111,0x2222)`→`vt+0xec(0x1111)=0xec2`→检查一(0xec2,0,=0) |
| e2 | FULL | 0x5a5a | p1=-1,p2=0x2000∧改写位 | 0x88；咨询 EDX=0xf |
| e5 | FULL | 0x2000 | p1=p2=p3=0x3000,p4=0x2222；vt_ec{3000:0xec1} | 0x85（自比较臂，bit12 清） |
| e6 | 同上 | 0x1000 | 同上 | 0（bit12 在）→续行走查(0x3000,0) |
| e7 | FULL | 0x2000 | p1=0xec2,p2=0,p3=0x1111；vt_ec{1111:0xec2} | 0（同效果面臂，bit13 在） |
| e8 | FULL | 0x4000 | 同上 | 0x84 |
| e9 | FULL | 0x1000 | p1=7,p2=0x3000,p3=0x1111；检查一=0 | 0x88 |
| e10 | FULL | 0x10000 | 检查一=0 | 0 |
| e11 | FULL | 0x1000 | 检查一=1,检查二=0 | 0x87 |
| e12 | FULL | 0x8000 | 同上 | 0 |
| e13 | FULL | 0x1000 | 检查一=1,检查二=1 | 0x86 |
| e14 | FULL | 0x4000 | 同上 | 0 |

其余 R29 向量（a1..a3、a5、b1..b6、c1、c3、c4、d1..d5、e3、e4）码值不变。

### V4 门体随机扫描（门尾真解释）

- D1（p1=-1,p2=0；种子 20261124；4096 样本）：FNV=**0x5e64af28**（16512 字）；直方图
  0×195、0x5c×972、0x62/0x63/0x64/0x65/0x66/0x67 各×4、0x72×237、0x74×246、0x89×40、
  0x96×286、0x97×49、0x98×1547、0x9b×71、0x9c×389、0x9d×25、0x9e×15。
- D2 全臂（种子 20261125；位映射=`scan_b2_args`，p3 随 y bit12 取 0x3000/0x1111）：FNV=**0x99a1b73b**
  （19402 字）；臂触达 低段枚举 384、走查 201、咨询 450、`vt+0xec` 428、检查一 150、检查二 83；
  0xcd×12、0xdd×4。

### V5 槽选择体 FUN_6f479450 重导（R29 两条流+四处接线向量）

脚本门码流 256（种子 20261123）FNV=**0xb22a5436**（不变）；真门 4096（R29 生成器同种子）
FNV=**0xe9fe34d5**（59526 字）；W1..W4 四向量 FNV=**0xdb9b48ff**（116 字）——**W1 槽0 ④臂真码
0x66**（R29 以脚本 0x60 占位），W2..W4 不变。

### V6 第二选择体 FUN_6f479620

- 七向量逐字（V1..V7）：V1 选中槽0；V2 `(0x66,0)`→选中槽1；V3 `0x74`、`0x9c`、复查
  `0xffd1f00e→0x72`；V4 仅槽1 评估→0xdd；V5 零评估→0xdd；V6 `0x66`、`0x67`、复查→0x89；
  V7 走查非空∧卡∈跳过集→0xdd。
- 脚本门码流 256（种子 20261126）FNV=**0xb226237f**（2614 字）；真门 4096（种子 20261127）
  FNV=**0xaf2ba0fb**（42893 字）。

### V7 快照体 FUN_6f685560

五向量逐字（S1 is-derived→`out+8=[unit+0x248]`、计数净零；S2 非 is-derived→`out+8=0`；S3 计数
0→释放；S4 0xffffffff→回绕不释放；S5 类型非单位∧is-derived）；随机 2048（种子 20261128）：
FNV=**0x7a46d1b2**（55790 字）；释放调用 247 次。

### V8 复合查询体 FUN_6f68abb0

- 十五向量逐字（Q1..Q14，含 Q12b）：主路两条；早退域三条（类型≠常量→0xaa 计数 3→2／`param_1==0`
  ∧对象 bit4→0xa9∧归零释放／`(param_1+0x20)&1`∧对象空→0xaa）；记录检查前置三条；类型非单位→
  `(mask, 旗, -1, 0, param_1, param_2)`→0x9c；检查一败→0x88；**改写位经宿主**（效果面=-1 ∧
  `[unit+0x60]&1`→咨询 EDX=0xf）；**0xcd 经宿主**（门 param_2=unit≠0 ∧ 走查=1；同形走查=0→0）；
  错误对象在位未走错误路径→不动其计数；记录检查过→主路。
- 随机 4096（种子 20261129）：FNV=**0x6023396f**（70046 字）。

### V9 薄壳 FUN_6f68acb0

三向量逐字（H1 `[ctx+4]=0x55900006, [ctx+0xc]=0xec9, 旗 6`→门 `(0x55900006, 6, 0xec9, 0, param_1,
param_2)`→0；H2 `[ctx+4]=0x55900100`（低字节 &0x1e==0）→p1=-1、咨询不调→④臂 0x91；H3 `param_1=0`）；
随机 2048（种子 20261130）：FNV=**0x98da0c51**（28600 字）。

## 未决项（沿留，本刀不碰）

- 库内无体被调（显式输入）：`6f1c4fe0`/`6f1ccfd0`（两检查，ECX=0x6fbe4238 单例）、
  `6f63a8d0`（类型常量）、`6f53b6f0`（记录构造）、`6f46f440`/`6f52b590`、`6f1b9690`（错误对象）、
  `6f02fbf0`（is-derived）、`6f03b720`、`vt+0xb8/0xec/0`。
- 四宿主为独立函数体，未接入上层调用方（调用方接线不在本刀）。
- R29 沿留不变：四虚槽目标体与驻栈字对位、unit 域写站、`FUN_6f6bd110` 深剖面、R28 所列其余。

## 实现范围

- `crates/war3/src/world_runtime/attack_gate_tail.rs`（新）：`gate_low_enum`（FUN_6f690dd0 全闭）/
  `gate_consult`（FUN_6f68a650，至两检查结果显式）+五锚常量+两单元测。
- `crates/war3/src/world_runtime/attack_exec.rs`：门④/⑦臂改真调；`AttackGateInputs` 撤两脚本返值
  `r_68a650/r_690dd0`、增 `consult: GateConsultSide`；`AttackGateResult.consult: Option<GateConsultCall>`；
  `AttackBitsInputs.byte_20`→`byte_08`（R27 命名/文档勘正）；`WeaponSlotSelectInputs.r_690dd0` 撤销、
  `WeaponGateCall::gate_inputs()` 无参；门尾类型/常量移入门尾模块并自 `attack_exec` 再导出（R29 的
  `attack_exec::` 路径保持可用）；`weapon_card_in_set` 提为 `pub(crate)`。
- `crates/war3/src/world_runtime/attack_gate_hosts.rs`（新）：`HostGateCall`/`ConsultChecks`；第二选择体
  `context_slot_select(_with)`+`ContextSlotSelectInputs/Op/GateCall/Report`；快照体
  `attack_context_snapshot`+`SnapshotInputs/Op/Report`+`AttackContextSnapshot`；复合查询体 `attack_query`
  +`AttackQueryInputs/Op/Report`；薄壳 `snapshot_gate`+`SnapshotGateInputs/Report`；九个地址锚。
- `crates/war3/src/world_runtime.rs`：登记 `attack_gate_tail`/`attack_gate_hosts` 两模块。
- 测试：`crates/war3/tests/attack_gate_e0257.rs`（新，16 测）；`crates/war3/tests/attack_chain_e0257_e0247.rs`
  同步（41 测——门尾真接、哨兵撤销、扫描段/真门流/W1 预期值重导）。
- 未做：库内无体被调一律显式输入（结构化未支持保持）；四宿主未接上层调用方。

## 验证结果

- 定向：`cargo test -p war3 --test attack_chain_e0257_e0247` **41 passed/0 failed**；
  `--test attack_gate_e0257` **16/0**；`--test melee_parity_e2e_b8` 3/0；`--test evidence_index_format` 5/0；
  `cargo test -p war3 --lib attack_gate_tail` 2/0。
- 全量：`powershell -NoProfile -ExecutionPolicy Bypass -File war3rs.ps1 test` **2912 passed/0 failed/0 ignored**
  （287 结果块全 ok、退出码 0；LNK1104 风暴下 41 轮 `cargo test --workspace --no-run` 预热后正式轮零
  LNK1104，22:26:54–22:34:52。首次启动在第 2 轮时为落两处文档注释修订主动中止，源码定稿后重启）。
- 警告：`war3` (lib) 14 条=既有（本窗触及文件零新增）；新测试套件零警告。
- 红过三轮（均非实现问题，逐条钉出后修复）：
  1. D2 全臂扫描 Rust `(384,450,184,11,4)` 对 oracle `(384,450,201,12,4)`——测试侧 `p3` 仍留 R29 常量
     `0x1111`（oracle 位映射里随 y bit12 取 0x3000/0x1111，自比较臂靠它触发）；两侧逐样本 dump 4096 行
     逐行全等后钉出，改回位映射即绿。**实现零错**。
  2. 新套件编译错两轮：矩阵表双逗号（拼表脚本缺陷）、切片字面量外层 `&` 致各行长度推断冲突。
  3. 库首编 `..i.checks` 函数更新语法跨类型——改 `ConsultChecks::side()`。

## 实录（本窗自身错误，供后来窗参考）

- 宿主首稿把查询体门 param_2（自身句柄）写成返回 0 的占位；注释两处地址标错（效果面读取误标咨询体
  0x6f68ab7b，实 0x6f68ac7b；`vt+0xec` 调用指令 0x6f68a691 误标取 vtable 的 0x6f68a68d）——写完逐条对
  raw asm 四份 listing 全量核过才改正。**转录完成后必须对着 listing 逐地址复核注释**。
- oracle 初稿三处输入面缺口：查询体的自身 `[+0x60]&1` 读数与走查返值恒 0（0xcd 经宿主、改写位经宿主
  两条路径不可达）、自身句柄未建模；另把体不读不写的 `param_1` 引用计数放进了字序。接线点覆盖要逐个
  宿主问「门的四个栈参各由谁供」。
- 新测试文件首稿写入损坏（整份错位残片）——当即作废，改为分段写入+表类字面量由脚本从 oracle 输出机械
  拼入（`splice_test_literals.py`），拼入脚本自身两处缺陷（双逗号、收尾断言过宽）由编译/干跑钉出。
- **收班后自查（同日夜）**：①本档「下一刀」与 TRACKS 两行曾把「结构化未支持」段写成「注记三」，实为消费注记四，已改。②R30 沿用 R28 摘要把 `6f1b9690` 命名为「错误对象」——无证据；库内伪码（c-apply-rslz #0 items[7]）显示它是类型校验的单位引用获取体。行为转录不受影响，命名与建模勘正归 R31（见 e0257.md 注记六末条）。教训：**摘要里的域语义叫法不能直接当命名依据——给一个体起名前先在 evidence/raw 里 grep 该地址有没有伪码**。
- `grep -c $'\r'` 在 Git Bash 下不可靠（空模式匹配全部行，计数恒等于行数）——行尾一律按字节数
  （`bytes.count(b"\r\n")`）；`cut -c` 会截断多字节字符致整段输出乱码，读中文文档用 Read。

## 下一刀

**写码（零新 job）**：e0257k #4..#8 五体 asm 在库未转录——FUN_6f3f6a00（基体 B′，case 3/8 的
`[this+0x20]&0x200` 置位支）、FUN_6f3f88b0（默认弹道艺术串解析）、FUN_6f3fa750（记录表取条目）、
FUN_6f66edb0（发布体坐标合成）、FUN_6f038ae0（owner 回退原语）——对应 R27 效果装配族
（`assemble_effect`/`effect_tail`/`effect_publish`）的「结构化未支持」各缝（消费注记四）。其后=取证班
（四虚槽目标体与栈清理约定、unit 域 vt+0x114/[+0x248]/[+0x24c] 写站）。
