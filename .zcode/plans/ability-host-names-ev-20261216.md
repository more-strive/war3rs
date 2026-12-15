# 任务记录：ABILITY-HOST-NAMES-EV 0x6f56b6f0 与 0x6f573b10 宿主体业务名取证窗（menu 台账 R416）

- 日期：2026-12-16；模型：GLM-5.3-Flash；纯取证零码·零 REA job〔零桥 capstone 通道〕·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 unicorn/执行台。
- 调度基点 HEAD=2ba66a1b＝fetch 同点；班中他窗三笔落库（dc8c18bf/7b33c0a4＝CTARGET-NAMES-EV R395/R396 battle 台账·d43c110e＝PAGEBIND-FIRE-EV menu 台账 R415）＝与本窗共享档交集仅 menu 台账（BLOBFILE 自新 HEAD 重造消化）＝**R415 已被 PAGEBIND-FIRE-EV 先落＝本窗让号取 R416**；落库基点以提交一刻 HEAD 现读＋显式 --base。

## 目标

menu 台账 R413 沿留移交照录的 R408 沿留④：给 0x6f56b6f0 与 0x6f573b10 两体定业务名（间接链上游），途径＝在库 join（RTTI COL/TD、串锚、调用者语境、同类已定名体同形比对）；有直接证据才定名，没有就登记不可定谳并写明查过通道。R405 'BuildingAnchor/BuildingAngle' 归属已撤回（R408），不重复。

## 证据 ID 与依赖

- 消费/引用：E-0169（本档主体·增补六/七/八 三节为任务面在库基线）、E-0250 L471/L1689（0x6f661060 SEH 通用对象枚举查询／0x6f46f440 GetOrAdd）、E-0313 L1685/L2169（0x6f667a80 单位有效性门全转录）、E-0310 L405/L414/L419/L420（Spell Shield 拦截／AHtb/ANfb 弹道行／0x6f56a7f0「自身 AOE 扫圆/范围伤害」）、E-0240 L39（0x6f685690 WidgetDamageData 单一构造源）、e0264 L553/e0340 L62（0x6f48a960 CAgentTimer 货运基 ctor·14 站全 ability 域）、e0002 RTTI 全类表（CMissileThunderBolt/…Two/CAbilityThunderBolt/CAbilityCreepThunderBolt 在册）、render-occup-w2-owner（0x6f044150 handle-pair-resolve 称谓）、e0340 L62（ability 域四宿主）。
- 资源：testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 e04d1716…0c3a＝探针内断言双跑核符）；War3.exe 零触碰。
- 产出 E-ID：E-0169 增补九（本窗登记节）。

## 定谳（详见 docs/evidence/e0169.md 增补九）

1. **0x6f56b6f0 真入口勘正至 0x6f56b690＝CMissileThunderBolt vt 0x6fa02a10 slot47（vt+0xbc）**——R408 起点 0x6f56b6f0 仍为体内分支目标（0x6f56b6ee 33c0 后 eb05）；唯一 .rdata 安装 0x6fa02acc；extent [0x6f56b690,0x6f56b7c3) 307B。业务名＝CMissileThunderBolt slot47＝弹体命中/终局处理（owner[+0xa0] 句柄对解析→门→Spell Shield[+0xac/+0xb0] 拦截即 slot42 终局；目标[+0x2c/+0x30] 解析→owner 过滤→'BPSE'（0x42505345）GetOrAdd→0x6f3cdc00 就地构造→能力 slot216／替身 0x6f483a10→slot214→0x6f46e090；E-0310 AHtb/ANfb 弹道宿主类族）。
2. **0x6f573b10（壳 0x6f573c10）＝0x6f56a7f0 的逐目标枚举回调**——壳勘正（0x6f573c02＝CC 垫起点·壳真起点 0x6f573c10 15B）；壳 .text imm 站 0x6f56a868∈fn 0x6f56a7f0＝0x6f661060 第 1 栈参注册；**fn 0x6f56a7f0＝四能力类（CAbilityFrostNova/ThunderClap/Stomp/CreepThunderClap）vt slot269（vt+0x434）共用＝E-0310「自身 AOE 扫圆/范围伤害」安装面补齐**；record 0x44B=17 dword·record[0]=ability；业务名＝AOE 扫圆逐目标施加回调。
3. **勘正候选三件（登记不翻原文·针对 R408③）**：①真入口/虚槽安装（0x6f56b690 零 E8 但有 .rdata 安装＝「零引用间接面」负结论仅对错误起点成立）②壳起点与零引用翻正（壳有唯一 .text imm 站）③**本体被调集误归**＝R408 所列 12 体 E8 站全在 [0x6f573b10,0x6f573c1f) 之外；本体真被调集={0x6f654740,0x6f3f7410,0x6f038ae0,0x6f685690,0x6f667a80}；12 体正面归属＝邻域工厂簇（0x6f573c40→CAbilityBuildQueue 工厂＋0x6f3cb090 基构造／0x6f573cd0→CAbilityCargo 工厂＋0x6f3cac90 基构造／0x6f573d60 第三工厂＋0x6f555200·0x6f04d150=tag 工厂原语）。另 E-0313 门「edi==0→0」输入寄存器记法→ecx（体首 push edi; mov edi,ecx）＝记法级候选（语义不变）。

## 实现范围

纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰（归收班窗）；他窗在途件（盘面 M 十四件与未跟踪件）零触碰零代修零卷入。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_ability_host_names_ev.py：首跑 78 checks FAIL=5（全自身钉值缺陷：ret 解码窗带 CC 二指令／门钉 7B 误写 6B／prologue 钉 7B 误用 11B 比较／memset 序 push-lea-push-push 误记 push-push／3B 指令配 4B 读）＝逐笔对真字节修正；二跑 **TOTAL 78 checks, FAIL=0**；`--write` 双跑＋`--check` 复跑同哈希 **a514d1242c5e075e4840f7d278972abbe8b415657e41d164abf774d261575a2b**（摘要 evidence/summaries/ability-host-names-ev.txt 自足含三体全转录＋0x6f46f440 观测段）。
- Game.dll sha256 基准断言在探针内双跑核符。
- 三份 BLOBFILE（e0169 增补九／台账 R416 节／tr-glue 前沿行）自 HEAD blob d43c110e 纯 LF 拼装，拼装后逐份验 CR-free＋节位/插入位。
- 全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）。

## 未决项（沿留移交，R417 起）

①0x6f661060 十一栈参逐参语义与跳表各臂（E-0250 沿留⑩维持·本窗不深取）②slot47 两句柄对（+0x2c/+0x30 vs +0xa0/+0xa4）施法者/目标域归属（E-0250 延迟对象 +0xa0=目标 bind 同型推定·运行期他机）③0x6f654740/0x6f3ede60/0x6f3f6920/0x6f3f7410/0x6f483a10/0x6f46e090/0x6f3cdc00 七协作体业务名④0x6f573d60 第三工厂族 COL 与 0x6f555200 类名⑤0x6f511f20/0x6f511f30（0x42424152/0x42707276）四CC读法与用途＋R415 沿留①–⑥·R414 沿留④⑤·R413 沿留⑤·FUN_6f280690 逐支（E-0266 未决②）原样照录。

## 账目

docs/evidence/e0169.md（增补九·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/menu-parity-ledger.md（R416 节·BLOBFILE 同口径）＋docs/tracks/tr-glue.md（前沿行 R416 插入·BLOBFILE）＋evidence/parsers/probe_ability_host_names_ev.py＋evidence/summaries/ability-host-names-ev.txt（两新件）＋本任务记录＝工作件留 .local/ability-host-names-ev/ 不入仓。
