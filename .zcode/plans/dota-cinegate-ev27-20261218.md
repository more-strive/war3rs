# DOTA-CINEGATE-EV27 任务记录（2026-12-18·续棒第七刀）

## 目标
续棒令取 R508 沿留①＝FUN_6f7e2d20 own-body。fetch 后台账末节现读 **R508**（本窗前刀）＝取 **R509**·增补**三十一**零撞号。两形查库＝FUN_6f7e2d20 既档于 e0211（「工人 0x6f7e2d20（40B，job-e 汇编逐行）」＋TLS 槽 5＋FUN_6f7debe0 TSHashTable GetOrAdd＋0x6fbb8628 TLS 索引全局四既档同段）＋e0328（R508 节点原语站）/e0215/e0102（0x 形）＝own-body extent 补钉仍零在档（真洞·40B 尺寸已档而 extent/站表未钉）＝本刀为既档坐实＋extent＋caller 谱增量；件名核查 ev27 零冲突。

## 证据 ID 与依赖
- 闭合：R508 沿留①（本窗前刀）→R509。
- 既档 join：e0211（工人节/TLS 槽 5 会话表/FUN_6f7debe0 GetOrAdd 分发表族/注册器 FUN_6f7e3710 上游）、e0328（R508 站 0x6f7e373e＋extent [0x6f7e3710,0x6f7e3882)）、e0102（FUN_6f04efb0 0x 形既档）。
- 零桥取证：capstone＋PE 直读（Game.dll sha256 e04d1716…0c3a 探针 S0 门）；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 实现范围（纯取证零码）
- **FUN_6f7e2d20**＝[0x6f7e2d20,0x6f7e2d48) **40B/18 条 ret 8**＝55 8b ec（尾后 8B 0xCC 干净）＝TLS 会话表注册节点薄壳（e0211 工人节字节级坐实）：edi=ecx/esi=edx 出参对→FUN_6f04efb0(ecx=5)＝TLS 槽 5 会话表宿主取→FUN_6f7debe0(this=新节点, name, &out, fn, sig)＝TSHashTable GetOrAdd→ret 8 自弹双栈参（[ebp+8]=fn/[ebp+0xc]=sig＝R508 FUN_6f7e3710 栈形机器闭合）。
- **ABI 精化注记**＝e0211 工人节「EDI=ECX(fn)/ESI=EDX(name)」与唯一调用方机器读数有差＝FUN_6f7e3710（R508 逐句）实站 `mov ecx,edi`（ecx=name·edx=&out）＋ecx 原值 fn 与 sig 落栈参＝实 ABI (ecx=name, edx=&out, 栈=[fn,sig])＝精化注记登记·e0211 原文按「历史节原文不回改」先例保留。
- caller 谱＝E8 恰 1 {0x6f7e373e∈FUN_6f7e3710 域（R508 既档 extent 内·rel32 解码复验）}·E9/imm32 恰 0＝单一调用方闭环。
- 账目＝e0328.md 增补三十一节＋台账 R509 节＋tr-battle.md 前沿行 R509 置顶＋探针/摘要两新件＋本任务记录；EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件零触碰零卷入。

## 未决项（沿留移交 R510 起）
①FUN_6f7debe0 own-body（TSHashTable GetOrAdd·e0211 既档伪码深档）＝归 e0211 域窗按需②FUN_6f04efb0 TLS 宿主 own-body＝归 e0102/e0211 域窗按需③FUN_6f7e3710 七类型臂注册下游＝归 e0211 域窗按需④FUN_6f66a710 宿主 0x6f4d1072 回扫未达＝按需⑤FUN_6f4d0c60 own-body＝按需⑥R507/R508 沿留余项承原样。

## 验证结果
探针 `evidence/parsers/probe_e0328_cinegate_ev27.py` **30 PASS / 0 FAIL**（S0＋E1 extent/序言/尾填充/insns/SEQ 11＋E4 caller 三通道/域归属/rel32 解码＋J1 八断言四档既档 join）＝`--write` 双跑＋`--check` 复跑 EXIT=0＝摘要 sha256 `b7574982408fbf8df864a59424b3f048fa57dbe8b53958fb949cf0a849b8a26f`（1679B 纯 LF）＝首跑零自检红。纯取证零 crates（cargo 门不适用）；**全量未跑（多窗口令）**。
