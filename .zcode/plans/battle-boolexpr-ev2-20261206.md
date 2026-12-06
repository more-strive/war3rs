# BOOLEXPR-EV2 任务记录（2026-12-06 收班，对局线·纯取证·断电接手第三会话）

> 本文件随窗推进改写；「验证结果」只认命令实际输出。全量未跑（2026-12-05 用户令：多窗口开发不跑全量）。

## 目标

BOOLEXPR-EV2 窗（任务书 `.zcode/plans/parallel-development-prompts-20261205c.md`「预备任务书 › BOOLEXPR-EV2」）：
承接 E-0211 增补Z（R97）与两消费窗（R99/R101）移交的沿留，把布尔表达式／触发器求值域推到可定谳——
Q1 解析核 FUN_6f266f90 与条件表增删（解锁 U2/U3）、Q2 枚举走查形（B-新①②）、Q3 臂内 fire 源上下文槽面、
Q4 串线写监视（U-VE-1/U-VE-2）、Q5 余项（沿留②③④⑥⑧，取到哪算哪）。零 `crates/` 行为码、零 REA job、
零 War3.exe 启动/attach；通道＝零桥 uc_emu32 真字节执行台。

## 开工核对

- 接手核对：`git log -3`＝HEAD `7d58a267`（与任务书交接单一致）；盘面在途件＝菜单/E-0336 等他窗文件（只读不碰）。
  Game.dll sha256 由探针 F0.sha 断言＝`e04d1716…d0c3a` 在档一致。
- 前任在途件：`evidence/parsers/probe_e0211_boolexpr_ev2_emu.py`（1466 行，未提交）＋草稿转储
  `.local/boolexpr-ev2-20261205/`（70 件，照用）；摘要不存在。复跑（不带 --write）＝自检与探针均 65/69，
  败 4 条：`F5.livefilter`、`F5.livegate`、`F6.cmpfloat`、`F8.ctx`——与交接单一致。
- 定谳（详「坑实录」）：F5 两条＝**台架 bug**（模型预期正确）；F6/F8 两条＝**预期写错**（引擎行为以真字节为准改预期）。
  逐条先分清归属、以真字节读数与 asm 为准，未改台架凑预期、未改预期凑台架。
- 台账号位：末节 R111（HUD-W2 已落）；UANIM-3 接手窗同日也会追加——先落提交保号、后到让号。
  EVIDENCE 末号 E-0336、预占号 E-0337（本班不占——纯增补无新面，登记前核 `git show HEAD:docs/EVIDENCE.md` 末号仍 334 条）。

## 证据 ID 与依赖

- 主证据：E-0211 增补Z-2（本窗登记，e0211.md 文末）；消费注记Z/Z-2、增补Z 原文零改。
- 在档引用不重取：增补Z（Z1–Z9、C1–C8、沿留①–⑧）、E-0239（类型注册）、E-0242（VariableEvent/GameStateEvent
  源侧链＋U-VE 定义）、E-0269 §2–§5（ctor 表/kind 域）、E-0327/E-0328（选择与力枚举 natives 门序）、
  E-0101（fire 起源链）、E-0210（命令域）。
- 产物：`evidence/parsers/probe_e0211_boolexpr_ev2_emu.py`
  （sha256 `e5daa47a38f654556bc2dd093a4b480dfb60fec18158f86e604ff374f32af6d0`）＋
  `evidence/summaries/e0211-boolexpr-ev2-emu.txt`（14 095 B，sha256
  `e74380b1b548d7880fdb9d5dcb9ab3e1c93eddd739cc5d30e67e091d631bd595`，双跑同哈希＋--check 逐字节一致）。

## 逐问结论速览（详见 e0211.md 增补Z-2 各节）

- **Q1/U2**：`Condition(null)`/`Filter(null)` 建非空 CFilterFunc（哈希键直查无零特判）＋挂 'hdlr' J〔+0x24]=0；
  空码叶求值＝调码体直返 1 不写出参 ⇒ EAX=同帧 [ebp-8] 栈残留（先真叶则继承其出参）——建非空实例定谳，
  残留面＝未定义（F1/F2）。沿留⑤ 闭。
- **Q1/U3＋沿留⑦**：折算环＝活走查非快照：臂内头插（FUN_6f278820）即入走查、删未访（FUN_6f27b890）即跳、
  删自身/整表清（FUN_6f278e90）沿 +4 读空终止；哨兵双链由增删体正常维护（F3 五向）。沿留⑦ 闭。
- **Q1/沿留③**：FUN_6f1bfac0 状态臂＝1/6 释放置空 retstr、2 ⇒ FUN_6f18cb00(0x6f966000, 状态+1)、0 不释放、
  深度回拨恒跑（F4）。语义名与 JASS 布尔位型未取——收窄不闭。
- **Q2/B-新①**：组走查 0x6f2110e0＝调用时快照＋逐项句柄表 −2 活门＋回调 0 断走＋快照条目逐项释放；
  力核＝活下标＋逐迭代活读 [force+0x38] 过滤指针＋cap 活读＋入口经 cell 清零；ForForce＝活掩码位走查（F5）。
- **Q2/B-新②**：ForceEnumPlayers 0x6f1e0d90 门序＝力借用 0x6f1cf750 先于过滤借用 0x6f1cec10；
  力不解析⇒过滤借用零触；尾经 0x6f211270→0x6f211290（F5.fe1..3）。字节定谳。
- **Q3**：分发站 0x6f27b0b0 压槽 2/4/5/6、**不压 3**；压槽 3 的仅激发核 0x6f245080（this+MINT(a2)）与
  PEVT 通知 0x6f25ef50（通用族 CTX_P→播放器；特族槽 7→0→3）；GetTriggerPlayer＝槽 3 读顶、空槽返 0
  ⇒ **臂内 fire 目标读 GetTriggerPlayer＝0**（产品审计「ctx 槽 3 缺席」拒面定源）。比较核六 op 跳表与双 ε
  位型钉值：EQ=1 ⟺ |a−b|<2.0000000234e-07、NE=1 ⟺ |a−b|≥0.001（含等）；INT2F 转换站位型（F6）。
- **Q4/U-VE-1**：回调B 对 ECX=0 无零分支（RELEASE(vm,0) 直传）；回调A null 键＝Storm #590 以 0 键串
  （真 Storm 读零页＝运行期沿守）→ #509 miss → 零路由零写、出口同形 EAX=0；回调A 出口净效果＝ret 8 等价
  （4 推 3 弹失衡实证）；0x12 四切片（前置释放旧值/后置持有新值/case 0x11 与新键=pair A 名查）（F7）。
  **U-VE-2**：INT2F 0x6f053b90 位型定谳（F6.int2f）。0x12 通知后续体泵时位仍未取证（披露⑤沿守）。
- **Q5/沿留⑥**：SLOT8 0x6f279450＝双站 FUN_6f043dd0(thiscall ECX=cell：t+0x48/t+0x64；栈参 seq/out/&local/0)；
  内层 FUN_6f0f26e0(ecx=out, blob, 0)/FUN_6f0f25d0(ecx=out, seq, 1, [blob+8])——内层 ECX=out 非 cell
  （体未读，字节级通道）；blob 模板两站异 +0xc=2/1；EAX=基+2（F8）。沿留⑥ 闭。
- **未取得（如实留）**：沿留②（q 缓存粒度——探针未覆盖，FUN_6f03a760/0x6f03a780 仅反汇编读数未对拍不升契约）、
  沿留④（43 站）、沿留⑧（内建触发器挂接链）、沿留③ 语义名、0x12 泵时位。

## 未决项

- 沿留①②④⑧原样（见上）；沿留③收窄不闭；0x12 泵时位沿消费注记Z-2 披露⑤。
- 消费窗入口：增补契约 C9–C12（e0211.md 增补Z-2；承 C1–C8 续编、他档同号不通用）——U2/U3 结构化拒可解、
  B-新①②产品候选可定形、臂内 fire 槽 3 审计面可改判。
- e0242.md 文末收窄段：U-VE-1 两半边＋U-VE-2 定谳登记（原文未决②等不动）。

## 坑实录（断电接手＋四败项定谳过程）

1. **探针 CLI 无位置参数**：交接单写「不带 --write 复跑」——探针 Game.dll 路径是内建常量，带位置参数
   `testdata/...` 会 argparse 报错退出 0（usage 行）。复跑须裸跑。
2. **F5.livefilter＝台架 stale mask_obj**：trace `p1,p2,p2` 已对而掩码检查败——根因＝V3 里
   `set_int(force+0x24, 0)` 给 cell **换挂了新 IntMini**，检查仍读 V1 期解析的旧对象（其 +0x78 是 V2 残值
   0x0A）。asm 双证模型正确：力核入口 `FUN_6f039900(force+0x24, 0)` 走 cell 清零（p_q2a.txt 0x6f21129d）、
   走查环逐迭代活读 `[ebx+0x38]`（0x6f211367）＝活过滤指针。修法＝set_int 后按 cell 现挂句柄重解 mask_obj。
   附带勘正：F5.force/fe2 两处消息文本「掩码=0x2AA」系笔误，实钉 0x2A（{1,3,5}）。
3. **F5.livegate＝台架 gcb_n 未复位**：`_group_cb` 的臂内副效按 `gcb_n==1` 触发，但 gcb_n 跨 run 累计——
   V5a 三次回调后 V5b 的 `side=(1, kill_b)` 永不再触发，kill_b 根本没跑，B 表项未清 ⇒ 三项全访。asm 证明
   −2 门真实存在（f_batch4.txt 0x6f21117a 低路径/0x6f211197 高路径 `cmp [eax+ecx*8], -2`/`jne skip`）。
   修法＝V5b 前 `r.gcb_n = 0`（同 V4 对 vm_calls 的先例）。
4. **F6.cmpfloat＝预期算术错**：前任预期「1e-4≥ε1 ⇒ NE=1」，但 F0 已字节钉 ε1=0.001（0x3A83126F）——
   1e-4=0.0001 **小于** 0.001，NE=0 才对（实测 ne=0 即引擎正确）。跳表（0x6f1e0618 六项）与臂解码双证：
   EQ 臂 05bb＝`comiss ε2,|diff|; jbe→0`（严格 <）、NE 臂 055e＝`comiss ε1,|diff|; ja→0`（≥ 含等）。
   重写向量时先跑边界实测（dbg_f6_boundary.py）：软浮点减 0x6f0528b0 对 0.002−0.001 精确 ⇒ |diff|==ε1
   ⇒ NE=1（含等实证）；新增 EQ 上界例 2.5e-7→0。
5. **F8.ctx＝模型把内层调用形读错**：前任预期 `FUN_6f26e0(ctx=cell, blob, 0)`（两站 cell=+0x48/+0x64），
   实测四个内层调用的 ECX 全＝out 参数。先误判「dump 与 emu 矛盾」，实际是我自己字节长算错（`FF 75 14`
   是 3 字节非 4）——f_q5.txt dump 本身正确；用 site hook 在 call 站点读活寄存器（dbg_f8_ecx.py）＋
   capstone 重解码（dbg_f8_decode.py）定谳：FUN_6f043dd0(thiscall ECX=cell) 体内 `mov ecx,edi`＝out
   转传内层，cell 体未读（27 条零 ECX 读）。改预期为真形，并加双站 site hook 钉 cell（station ECX）。
6. **ε2 十进制渲染勘误**：F0 消息写「2.0000023e-07」，struct 精确解码 0x3456BF95＝2.0000000233721948e-07
   （与 E-0242 登记一致）——位型钉值本身没错，消息渲染错，已改（连带摘要重写重哈希）。
7. **git show 中文过管道会 mojibake**（GBK 终端）：读共享文档 HEAD blob 用 python
   `subprocess+decode('utf-8')` 落 .local 再读，不走 bash 管道直出。
8. **断电接手纪律**：前任结论只有写进探针源码与注释的部分才算数——四败项逐条以「真字节读数＋asm」重取
   定谳后才改；.local 草稿转储（70 件）照用不重取。

## 验证结果（实际输出）

- `python -I evidence/parsers/probe_e0211_boolexpr_ev2_emu.py`（裸跑）→ `-- 自检 69/69 PASS`、`-- 探针 69/69 PASS`。
- `--write`×2 → 两跑摘要 sha256 同为 `e74380b1b548d7880fdb9d5dcb9ab3e1c93eddd739cc5d30e67e091d631bd595`
  （14 095 B）；`--check` → `-- --check 逐字节一致`。
- `cargo test -p war3 --test evidence_index_format`：**权威验证＝隔离树**——`git archive HEAD`＋本窗
  EVIDENCE blob 置入 `docs/EVIDENCE.md`（sha256 核对一致）＋独立 fresh target
  （`.local/boolexpr-ev2-20261206/target`），实际输出：
  `test 表结构_连续无空行且行数与索引头计数一致 ... ok`／`列内容_标题56状态枚举日期规范 ... ok`／
  `行序_id升序且唯一 ... ok`／`列内容_开发增补单段上限 ... ok`／`链接_格式与详情档在档 ... ok`；
  **test result: ok. 5 passed; 0 failed**（增补 token 在 ≤50 字纪律内）。
  主目录旁证尝试：工作树 EVIDENCE.md＝他窗在途底稿（非本窗 blob——即便编过测的也是错误对象），实跑
  6 分钟未完成（在编他窗在途源）后停跑；**坑实录补记**：TaskStop 杀主目录 cargo 会给共享 `target/` 留
  半成品编译件（cargo 指纹自愈重编，邻窗若遇莫名链接错先疑此）。**全量未跑（多窗口令）**；本窗零
  `crates/` 触碰，无定向套件义务。

## 收班

- 账目：e0211.md 增补Z-2 节＋EVIDENCE.md E-0211 行增补 token（HEAD blob 重建＋仅本窗增量）＋e0242.md 文末
  收窄段＋TRACKS.md 三处（TR-BATTLE 挂号句/台账末节索引对局行/前沿句首⓪，HEAD blob 重建）＋对局台账 R112 节
  （收班前重读末节=R111，先落提交保号）＋本任务记录。
- **基点中移（如实记）**：本窗开工基 `7d58a267`，收班前 WRES-EV 窗落库 `043ee278`（动 EVIDENCE 三行＋TRACKS
  五处）——EVIDENCE/TRACKS 两 blob 首建时点已在 `043ee278` 之后（两轮构建字节全同＝同基），提交前重验
  「blob 对 HEAD 仅本窗增量」（EVIDENCE 2 行/TRACKS 6 行 diff）与隔离树取数基（archive 含 WRES-EV 件）；
  隔离树 5/5 所测即提交字节。台账/e0211/e0242 未被他窗触及（diff 复核仅本窗增量）。
- **账目补丁（编排窗核账补项）**：30b0d8e1 给 e0242.md 追加了收窄节但 EVIDENCE.md 的 E-0242 行漏配增补 token（任务书「产出」清单漏列、按「撞面」段「确有收窄的 E-0242 行」应动）——补笔提交：E-0242 行增补列追加「E-0211增补Z-2收窄U-VE-1/U-VE-2（12-06）」（33 字≤50；自 HEAD blob 重建、仅改本行、PATH=BLOBFILE）；evidence_index_format 隔离树 5/5（warm target，所测即提交字节）。
- 零 REA job、零 War3.exe 启动/attach、零探针通道；`crates/` 零触碰；他窗在途件只读不碰。
- 诊断脚本留 `.local/boolexpr-ev2-20261206/`（dbg_f8_ecx.py/dbg_f8_decode.py/dbg_f6_boundary.py——外部工作区，
  不入仓）；`.local/boolexpr-ev2-20261205/` 前任草稿转储原样保留。
