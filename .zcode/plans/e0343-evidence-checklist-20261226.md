# E-0343 续取证清单（R668-H4）：0x1b 体缺与 `6f84cb60` 置位源

编制日期 2026-12-26。本清单由 E-0343 纯取证窗（R668，`docs/evidence/e0342.md` 增补 H 事实 H2/H4、未决 H-2/H-4；任务记录 `.zcode/plans/e0343-upstream-matrix-20261226.md`）整理，**只整理取证项、本窗不投 REA job、不运行原版、不写行为码**。目标=batch 补齐 0x1b producer 链体级缺口与 `6f84cb60` 相关置位源，闭合 H-4（并推进 H-2、E-0231 增补廿一未决①），供下一取证窗直接照单投 job。

## 0. 已核实的库状态（2479 份 `evidence/raw/*.json` 扫描）

| 地址 | 角色 | 体 | callers | 依据 raw（sha256 前缀） |
|---|---|---|---|---|
| `FUN_6f84cb60` | kind `0x1b` 壳（0x1b builder） | **缺** | `['0x6f850810']` | `out-20261212180725-ev29-b-5wu8.json`（`cdd7e77b…8971`）；`6f850ab0` 45 callers 含之（`out-20261226031739-e0342s-ready-producer-closure-bvth.json`，`3b6fa1c1…229d`）；E-0341 E9-① `0x1b→(6f84cb60,6f850810)` |
| `FUN_6f84c1c0` | kind `0x10` 壳（0x10 builder 发送原语） | **缺** | `['0x6f8504b0']` | 同上两份 raw；E-0341 E9-① `0x10→(6f84c1c0,6f8504b0)` |
| `FUN_6f83e290` | `6f3098d0` 段 A 0x10/0x15 typed 解析原语（写 `local_98`/`local_1e4`/`local_1e8`） | **缺** | 未查 | `out-20261112084150-e0214-f-record-pump-fbz1.json`（`db114188…02f7`）L72/L137 直引 |
| `FUN_6f83e410` | 跳表统一解析原语（E-0231 增补廿一） | **缺** | 未查 | `docs/evidence/e0231.md` L651 |
| `FUN_6f84f9f0` / `FUN_6f310e40` | 借出站取 DataStore / ParseError 宿主 | **缺** | `6f84c9a0` 等 | `out-20261226031739…`；`out-20261113124458-e0210g-hashgate-ycdt.json` |
| `FUN_6f850810` | 0x1b wrapper，体全形 `FUN_6f84cb60(0x1b,&param_1)` | 已闭（94B） | `['0x6f860100']` | `out-20261212034307-ev22b-display-face-pldu.json`（`58139389…ab43`）、`out-20261212192818-ev30-b-wrappercallers-defp.json`（`ccec76af…31b`） |
| `FUN_6f860100` | NetClient cb2 op 0x0b 收包体（`6f8533e0` 解码→`[node+0x130]<6`→`6f850810(1)`） | 已闭（803B） | **未查** | `out-20261212033902-ev22a-countdown-net-b29j.json`（`0cddc414…b33a`） |
| `FUN_6f84c9a0` | 0x1c 同族壳（参照模板：`6f84f9f0`＋`CDataStore::vftable`＋`6f850ab0`） | 已闭（1002B） | `['0x6f850780']` | `out-20261226031739…` |
| `FUN_6f850ab0` | EvtSched 投递（`local_14=param_1(type)`、`6f0578d0(&local_18,0x14)`） | 已闭（499B） | **45 壳全谱**（含 `6f84cb60`/`6f84c1c0`/`6f84c9a0`） | `out-20261213083408-ev42-e-dispatch-callsites-khy9.json`（`669f27e0…ea92`）、`out-20261226031739…` |
| `FUN_6f30b8c0` / `6f30b940` / `6f30fbb0` | 槽 0x18 回调→记录构造（写 `byte[+0x14]=type`、`byte[+0x15]=param_5=1`） | 已闭 | — | `out-20261114140608-e0231n-tickconsumers-9jdy.json`（`24f2acaf…01c1`）、`out-20261224085402-a2-queue-producers-036a.json`（`a6df65ef…7403`） |
| `FUN_6f3098d0` | 记录分发（段 A `local_98 & 0x100` latch；case 0x1b 段 A/B） | 已闭（20759B） | `['0x6f30ade0']` | `out-20261112084150-e0214-f-record-pump-fbz1.json`（`db114188…02f7`） |
| `FUN_6f311f50` | 会话复位清位（`[env+0x1c74]=0`、`[env+0x610]=0`；B3-3 唯一写方） | 已闭（3358B；三址重复解出） | `['0x6f30d640','0x6f310380']`（**已闭，见 A3-4**） | `out-20261114140608-e0231n-tickconsumers-9jdy.json`、`out-20261114140922-e0231o-handlers-d6rk.json`（`0f03d79f…96c8`）、`out-20261225052018-job_e0342l_more-ig3i.json`（`fc3f52b0…8423`） |
| `FUN_6f30f560` / `6f30eda0` / `6f311ae0` / `6f2bd430` | `0x4009007e` 通知通道（同键异通道，非本清单） | 已闭 | — | E-0342 事实5、E-0338 G2 |

## 1. 清单 A：0x1b 链体缺（按优先级）

每条的「预期产出」是投 job 后必须取得的字段；空返回、`isError`、反编译失败一律标「未取得」，不写猜测回退。

| 编号 | 地址（工具与参数） | 待答问题 | 验收谓词 / 交叉校验 |
|---|---|---|---|
| **A1 (P0)** | `FUN_6f84cb60`：`procedure_decompile(0x6f84cb60)` ＋ `procedure_assembly(0x6f84cb60)` ＋ `procedure_callers(0x6f84cb60)` | 0x1b 壳如何构包、是否有 writer 将 `&param_1` 的 4B 写出、是否直调 `FUN_6f850ab0(0x1b,&store)` | ①体含 `call FUN_6f850ab0` 且第一参 `0x1b`；②体含 `FUN_6f84f9f0` 或等价借出站＋`CDataStore::vftable`；③体含 `param_1` 指向字节的 writer 站（如 `6f04dfa0`/`6f04e050`）；④`procedure_callers` 仍为 `['0x6f850810']`；⑤与 E-0341 E9-① `0x1b→(6f84cb60,6f850810)` 及 45 壳表对合 |
| **A2 (P0)** | `FUN_6f84c1c0`：`procedure_decompile` ＋ `procedure_assembly` ＋ `procedure_callers` | 0x10 壳是否同模板，是否构成 0x1b 的兄弟证据（用于校验 A1 模板而非替答 A1） | ①体含 `call FUN_6f850ab0` 且第一参 `0x10`；②载荷字段与 `6f8504b0` 装配 `{u32,u8,4dword,len<9+name≤8,u32[0x2e],u32}` 对合（E-0341 事实E14-②）；③`procedure_callers` 仍为 `['0x6f8504b0']` |
| **A3 (P1)** | `FUN_6f83e290` 与 `FUN_6f83e410`：`procedure_decompile` ＋ `procedure_callers`；对 `6f83e290` 另取 `procedure_assembly`；附 `FUN_6f2f20e0` 伪码（`[env+0xac4]` 值源）；`procedure_callers(0x6f311f50)` **已在库闭合（A3-4 / B3-3，不另投）** | `local_98 & 0x100` 的**置位源**：0x100 位在 typed 解析体哪一指令置位、来自载荷哪一字段、是否同时写 `local_1e4`/`local_1e8`；`6f83e410` 是否为跳表统一解析入口；`[env+0xac4]` 的 `FUN_6f2f20e0()>>0x1f` 语义 | ①体中出现对 `0x100` 的 `or`/`mov` 置位或 `LEA` 结果写回 caller 栈 `EBP-0x94`；②与 `6f3098d0` `0x6f309b10`/`0x6f309bab`、`FUN_6f30d140` 三处调用形及跳表 `6f83e410` 对合；③闭合 E-0231 增补廿一未决①、`docs/evidence/e0231.md` L652 的「0x100 置位源未定位」；④L82/L148 写方全表见 **B3 补表**；⑤清位触发序已由 **A3-4 `procedure_callers(0x6f311f50)`** 对合（无需另投） |
| **A4 (P2)** | `FUN_6f84f9f0`、`FUN_6f310e40`：`procedure_decompile` | 借出站 DataStore 的来源/回收语义；ParseError 宿主是否真为 `6f310e40`（E-0231 L651 记 `6f310e40`，E-0342 H1 记 `6f02e300`） | 与 `6f84c9a0` 已闭体 `FUN_6f84f9f0(&local_14,local_24+3)`＋`EngineNet#Recycled#Event#Data` 审计串对合；澄清 `6f310e40` 与 `6f02e300` 的分工 |

**同族参照（不必重取）**：`FUN_6f84c9a0`（0x1c，`out-20261226031739…`，1002B）已给 45 壳中一枚的完整模板：`FUN_6f84f9f0` 借出→`CDataStore::vftable` 装栈对象→空载荷审计→`FUN_6f850ab0(param_1,&store)`→`FUN_6f04de90` 回收；E-0341 E14-③ 另给 `{0x18,0x27,0x28,0x2a}` 四壳同模板＋writer `6f83f0d0`/`6f83f100`/`6f83f120`/`6f83f130` 写法。A1/A2 取回后按此模板逐帧对拍，不预设同形。

## 2. 清单 B：`FUN_6f84cb60` 的置位源（三义分列）

### B1 调用/触发置位源（谁把 `6f84cb60` 激活）

| 项 | 已知（已闭） | 待取（REA） | 验收 |
|---|---|---|---|
| B1-1 `&1` 载荷参数 | `FUN_6f860100` 内 `FUN_6f850810(1)`（`out-20261212033902…`，常量 1）；`FUN_6f850810` 体 `FUN_6f84cb60(0x1b,&param_1)`（`out-20261212034307…`）；即运行期 0x1b 记录的 4B `kind=1` 来自 `6f860100` 的实参 1 | 无（静态已闭） | A1 体核对该地址是否真被 writer 写出 4B |
| B1-2 `[node+0x130] < 6` 门与写方 | `6f860100` 门体已闭；`[node+0x130]` 计数>=6 返 1 不投递 | `procedure_callers(0x6f860100)`；`procedure_decompile(0x6f8533e0)`（cb2 解码）；cb2 分派表→`6f860100` 的调用站与 `[node+0x130]` 自增写方 | 判明本地单机 Skirmish／`-loadfile` 哪个 loopback/本地派发触发 cb2 op 0x0b；闭合 H-2 |
| B1-3 门 `[*(param_1+0x80) & 0x100000]` 置位源 | `6f860100` 中该位为真才 `6f864b80()`，与 `6f850810(1)` 并列 | 字节全 .text 检索 `or [x+0x80],0x100000`／`0x00100000` 站，并取所属体 | 与 `[node+0x130]` 计数族、菜单 Play/`-loadfile` 两路输入对合 |

### B2 记录标志位置位源（`6f84cb60 → 6f850ab0 → 队列` 路径上的字节）

| 标志 | 已闭置位源 | 待核 |
|---|---|---|
| `byte[rec+0x14]` = type `0x1b` | `6f30b8c0`（槽 0x18 回调）取 `in_ECX+4` 的 `type`（<0x40 否则 `0xff`）→ `6f30b940(param_1)` → `6f30fbb0` 写 `*(char*)(iVar1+0x14)=param_1` | A1 体确认壳传给 `6f850ab0` 的第一参确为 `0x1b`（不是 `6f850810` 之外的别值） |
| `byte[rec+0x15]` = 泵旗 `1` | `6f30b8c0` 尾调用 `6f30b940(...,1)` 常量 `param_5=1` → `6f30fbb0` 写 `*(byte*)(iVar1+0x15)=param_5`（运行期 `type 27 flag=1` 对合） | 无（静态已闭）；A1 仅核 `6f84cb60` 不另置该字节 |
| `byte[rec+0x14]` 高≥0x40 归一 | `6f3098d0` 头 `type>0x3f→0x32`；`6f30b8c0` `>=0x40→0xff` | 无 |

### B3 消费侧 `0x100` latch 置位源（E-0342 H-4 明列未决）＋ L82/L148 写方全表

`FUN_6f3098d0` 段 A 伪码 L72/L82/L137/L148–L152 对应汇编站点（raw `out-20261119121327-e0219i-u9u8-z8c4.json` / `out-20261116084210-e0231n3-live-close-callsite-m5s5.json` 的 `procedure_assembly`，`ESI=env`；E-0231 L652 的 `EBP-0x94` 即 asm `[EBP + 0xffffff6c]`）：

**B3-1 `local_98`（`[EBP-0x94]`）的读站与写方**

| 方向 | 站点 | 指令 / 语义 | 状态 |
|---|---|---|---|
| 读（0x15 支＝L82） | `0x6f309b4d` | `TEST dword ptr [EBP + 0xffffff6c], 0x100` → 真 `0x6f309b63: JMP 0x6f309c07`，假 `0x6f309b5d: JZ 0x6f309c16` | 已闭 |
| 读（0x10 支＝L148） | `0x6f309be9` | `TEST dword ptr [EBP + 0xffffff6c], 0x100` → 真进 `0x6f309bfb` 覆写 `[env+0x1c74]` 后落 `0x6f309c07`，假 `0x6f309bf9: JZ 0x6f309c16` | 已闭 |
| 写（0x15 支） | `0x6f309b10: CALL 0x6f83e290`（`ECX=&local_14`） | typed 解析填 `local_98`、`local_1e4`/`local_1e8`；`6f3098d0` 全 1343 行汇编中 `[EBP-0x94]` **仅两处 TEST、无直接 MOV**，故 0x100 位由 `6f83e290` 经上下文写回 | **体缺（A3 P1）** |
| 写（0x10 支） | `0x6f309bab: CALL 0x6f83e290`（`ECX=&local_14`） | 同上 | **体缺（A3 P1）** |
| 第三已知调用方（参照，非 latch 本体） | `FUN_6f30d140`：`FUN_6f83e290()`（`out-20261112082425-e0213h-pausebodies-setters-9tvr.json`） | `local_12d[0]=='\x10'` 支 typed 读 0x10 后 0x2e dword 拷 `[env+0x96c]`→`FUN_6f306da0(1,...)` | 体已闭；`6f83e290` 体仍缺 |

**B3-2 L82/L148 分支内的写站（逐指令）**

| 分支 | 站点 | 写操作 | 值源 |
|---|---|---|---|
| 0x15（L82 前） | `0x6f309b3c` | `MOV [ESI+0x610], 0x0` | 常量 0（清本机槽） |
| 0x15（L82 后） | `0x6f309b48: CALL 0x6f30cd70` → `0x6f309b57` | `MOV [ESI+0x1c74], EAX` | `FUN_6f30cd70()`（POOL/NONE→0，否则 1） |
| 0x10（L148 前） | `0x6f309bca` | `MOV [ESI+0x610], 0x0` | 常量 0 |
| 0x10（L148 后） | `0x6f309bc2: MOV EAX,[ESI+0x2288]`；POOL(`0x4c4f4f50`)/NONE(`0x4e4f4e45`)→xor EAX 否则 `LEA EAX,[EDI+1]` → `0x6f309bf3` | `MOV [ESI+0x1c74], EAX` | tag `[env+0x2288]` 判别（0 或 1） |
| 0x10 且 `0x100` 真 | `0x6f309bfb: MOV EAX,[ESI+0xac4]` → `0x6f309c01` | `MOV [ESI+0x1c74], EAX` | `[env+0xac4]`（见 B3-3） |
| L82/L148 真支汇合 `LAB_6f309c07` | `0x6f309c07`；`0x6f309c11`；`0x6f309c16` | `MOV [ESI+0x610], 0x1`；`MOV EDI, 0x1`（切槽 1）；`MOV [EBP-0x1e0], 0`（`local_1e4=0`） | 常量 1/1/0 |
| 假支 `LAB_6f309c16` | 跳过 `0x6f309c07` | 不置 `[env+0x610]=1`，保持已清 0 | — |

**B3-3 `[env+0x610]` / `[env+0x1c74]` / `[env+0xac4]` 全库写方（伪码＋汇编双扫）**

| 目标 | 写方 | 站点/值 | 依据 raw |
|---|---|---|---|
| `[env+0xac4]` | `FUN_6f30d140` | `0x6f30d1bc: CALL 0x6f2f20e0` → `0x6f30d1c1: SHR EAX,0x1f` → `0x6f30d1cb: MOV [ESI+0xac4],EAX`（伪码 `uVar3 >> 0x1f`，即 `FUN_6f2f20e0()` 返回值符号位 0/1；同体 `0x6f30d1a3` 写 `[env+0x968]=uVar3&0x7fffffff`） | `out-20261225052018-job_e0342l_more-ig3i.json`（asm）、`out-20261112082425-e0213h-pausebodies-setters-9tvr.json`（伪码） |
| `[env+0x610]`、`[env+0x1c74]` | `FUN_6f3098d0` | B3-2 全部 5 写站（0/1/POOL-NONE 判别/`6f30cd70`/`[env+0xac4]`）；`out-20261225053858-job_e0342m_net-nbnk.json` 以 `0x6f309c46` 为址解出同一段 latch 伪码＝**同体重复解出、不另计写方** | `out-20261112084150-e0214-f-record-pump-fbz1.json`、`out-20261119121327-e0219i-u9u8-z8c4.json` |
| `[env+0x610]`、`[env+0x1c74]` | `FUN_6f311f50(int)`（会话复位清位） | `FUN_6f311d30()`＋`[env+0x1c74]=0`（L43）＋`[env+0x610]=0`（L96）；同一 3358B 伪码在 `0x6f311f50`/`0x6f3120b0`/`0x6f312160` 三址重复解出，**唯一写方**；`procedure_callers(0x6f311f50)=['0x6f30d640','0x6f310380']` 已闭，触发序见 **A3-4** | `out-20261114140608-e0231n-tickconsumers-9jdy.json`、`out-20261224093227-d-stream-fill-iy1i.json`、`out-20261114140922-e0231o-handlers-d6rk.json` |
| 读侧（非写方，列明防误挂） | `FUN_6f30f560()`、`6f30ff55`/`6f30ff3a`（时钟门）、`6f3098d0` `0x6f309959/0x6f309963`/`0x6f30a8de`、case 0x1b 段 A `slot=(byte[rec+0x15]!=0)?[env+0x610]:0` | 读 `[env+0x610]` | E-0231 L656、E-0342 H1/H2 |
| 排除（非 env 同源，未证不并） | `0x6f103d60`（`iVar3+0x610=0`，IPSE ctor）、`0x6f7b5850`（`in_ECX+0x610=local_114`，ev52-b 主机侧 RSA arms） | 偏移同名但宿主对象未证为 env | `out-20261115092106-e0231ac-ipse-ctor-zau5.json`、`out-20261214000518-ev52-b-host-rsa-arms1-26w0.json` |
| 相邻置位源（不重复取） | `[env+0xbe4]` = `FUN_6f3098d0` case 0x1b 段 A `FUN_6f3128d0(1)`（slot==0，0→1）；`[env+0x1c6c]`、`[env+0xad0..0xad4]` 均在 case 0x1b 段 A/B 内 | 见 E-0342 H2 | E-0342 H2 |

**A3-4 `procedure_callers(0x6f311f50)`（库内已闭，无需另投）**

| 项 | 内容 |
|---|---|
| 工具与参数 | `procedure_callers(procedure='0x6f311f50')` |
| 依据 raw（sha256） | `out-20261114140922-e0231o-handlers-d6rk.json`（`0f03d79f…96c8`）；`out-20261225052018-job_e0342l_more-ig3i.json`（`fc3f52b0…8423`）；两次同 `evidence_id=ev_176c3b09…3591`、subject Game.dll `e04d1716…0c3a` |
| 返回 | `['0x6f30d640', '0x6f310380']`（仅此两处调用方） |
| 调用方 1：`FUN_6f30d640(void)`（EvtSched 拆除） | `FUN_6f04efb0()`→`FUN_6f311f50(0)`→`FUN_6f311f50(1)`→`FUN_6f30d6f0()`→`FUN_6f058060(0,0xffffffff)`×3→`Ordinal_403(...,"delete",0xffffffff,0)`→清 `[iVar2+0x10]+8=0`→`thunk_FUN_6f160390()`；raw `out-20261114052401-e0231h-pump-invokers-czo2.json`（`19910fdc…c8ac3`） |
| 调用方 2：`FUN_6f310380(void)`（0x17 回调，`6f3098d0` case 0x17 `FUN_6f2f7df0(...,FUN_6f310380)`，E-0342 H2） | L68–L69：`if (*(int*)(iVar11+0x2d8)==0) FUN_6f311f50(iVar6);`（按槽 `iVar6`，与 `[env+0x610]` 比较）；L70–L84 若 `[slot*0x304+0x278]==0` 转 `iVar6=2` 并构造 `CNetEventGameLeave::vftable`／`0x40090081` 通知；raw `out-20261224093227-d-stream-fill-iy1i.json`（`e2c6afbe…e0a7f6`） |
| 与 B3-2 的对合 | `[env+0x610]`/`[env+0x1c74]` 清位由此二站触发：拆除时按槽 0→1 逐槽清；0x17 回调在 `[rec+0x2d8]==0` 时按槽清。与 0x10/0x15 段 A 的 latch 置位（`LAB_6f309c07`）及 `FUN_6f311f50` 体内 `[env+0x1c74]=0`/`[env+0x610]=0` 组成完整清/置对；清位触发序**已闭合**，不列待投 |

**A3 仍待补（投 job 项）**：①`FUN_6f83e290` 体——`[EBP-0x94]` 的 `0x100` 置位指令/载荷字段；②`FUN_6f83e410` 跳表统一解析入口；③`FUN_6f2f20e0` 语义（定 `[env+0xac4]` 符号位来源）；④核 `0x6f7b5850` 是否 env 宿主（若否则永久排除）。

**禁止误挂**：运行期 `type 1`（`CNetEventConnect`）记录跳表回调为 0（`6f2f6870(...,0,0,...)`），不写 state，也不是 `0x100` latch 的写方。

## 3. 投 job 规程与登记要求（移交取证窗执行）

1. 开工核 `testdata/WarcraftIIIFrozenThrone/Game.dll` SHA-256 = `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`；`War3.exe` = `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`。
2. 复用 `D:/tools/rea-snapshots/rea-job.mjs` 与当前 Game.dll 会话/共享 spool：**首项 `open_binary(Game.dll)` + `snapshot_path=game127.snapshot`**；不切换他窗目标、不启新冷桥、不停共享进程。
3. 按「一个子系统面一次铺满」批量投：A1＋A2＋A3＋A4＋B1-2/B1-3 同批（约 10–13 个 procedure_decompile/callers/assembly 调用，含 `6f84cb60`、`6f84c1c0`、`6f83e290`、`6f83e410`、`6f84f9f0`、`6f310e40`、`6f860100`、`6f8533e0`，A3 补项 `6f2f20e0` 伪码；`procedure_callers(0x6f311f50)` 已在库闭合见 A3-4，不另投；及 `[node+0x130]`/`[param_1+0x80]&0x100000` 写方检索），避免逐函数付取证开销。
4. 原 job 入 `evidence/jobs/`、原名 raw 入 `evidence/raw/`（登记 sha256）；按 `evidence/README.md` 写版本化解析器于 `evidence/parsers/`，`--write`/`--check` 双跑同哈希，摘要入 `evidence/summaries/` 并登记原输入与摘要哈希；解析 `content[].text` JSON 与 `normalized_result`。
5. 登记去向：闭合 `docs/evidence/e0342.md` 增补 H 未决 **H-4**（并更新增补 H 事实 H1/H2 对应未决引用）、推进 **H-2** 与 `docs/evidence/e0231.md` 增补廿一未决①；`docs/EVIDENCE.md` 若改 E-0342 行须遵守标题 ≤56、开发/增补单段 ≤45/50 且整格 ≤100/160，并跑 `cargo test -p war3 --test evidence_index_format`。

## 4. 闭合后对产品窗的解锁判据

- A1＋B1-2 闭合 → 可判定 `push_command_record(0x1b,[1u32],slot0,false)` 是否可由本地 producer 替换；若 `6f84cb60` writer 证实 4B `kind=1` 且 `6f850ab0(0x1b)` 成立，则产品侧 0x1b 记录源改为按真实触发序供给（仍需两路入口分别验证）。
- A3 闭合 → 可判定 `local_98 & 0x100` 的载荷条件，明确 `[env+0x610]` latch 与 `[env+0x1c74]` 的输入来源；H-1（本地 `2→0→1` 的 state=1 写方）是否由 0x10/0x15 记录写亦随之收敛。
- A2 闭合 → 0x10 记录面字段与 FAKE 站 `6f30d7a0` 的逐字段对合可定谳，确认诊断注入 `0x10` 可撤/降级后不留字段缺口。

## 5. 验证与适用范围

本清单为纯文档整理，零 crates 改动、零新 REA job、零原版运行/探针、零视觉判读；无需 `cargo check`／`evidence_index_format`（未改 `docs/EVIDENCE.md`）。**全量未跑（多窗口令 2026-12-05）**。清单中「已闭」引用均来自上表所列在库 raw 与 E-0231/E-0341/E-0342/E-0338 既有登记，结论可逐项回溯原始输入。
