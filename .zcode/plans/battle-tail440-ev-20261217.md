# 任务记录：BATTLE-TAIL440-EV（battle 台账 R441）

## 目标

battle 台账 R439 后现读顺延取证窗。开工对账后任务面裁定＝R440 节（SPELLSLOT-EV）沿留移交①G1 余量体级优先五体：`0x6f56e3f0`（AHtb/ANfb 发射体）＋`0x6f56ea20`（弹道核）＋`0x6f5b74b0`（AUdc 体）＋`0x6f56e410`（AHtc/AOws 体）＋`0x6f56da80`（AUfn 体）体级转录＋caller 站复核＋勘正候选四（调用方向存疑）体级裁定。纯取证零码；增量一律写 e0310.md（增补六）。

## 证据 ID 与资源/REA 依赖

- 底座：E-0310（docs/evidence/e0310.md 增补五＝R440 沿留清单与勘正候选四原文；消费注记三/四＝G1/G3 地址清单出处）；E-0169（行 307 未决清单＝三体与发射体沿留原样）；E-0313 批 raw `out-20261211120649-e0313u-splatstrip-ev8-f-9f1u.json`（FUN_6f4c53e0 伪码在库）；raw `out-20261115004306-e0234a-shadow-vt-discovery-et34.json`（procedure_callees：`0x6f56ea20→{0x6f56e3b0,0x6f56e3d0,0x6f56e3f0}`）。
- 查库（2026-12-17 开工）：五体全库零体级转录（SPECEFF3 消费注记四全库 raw 2461 份扫描已证 27 目标体零在库伪码）；本刀为空洞补证，非重复取证。
- 目标二进制：`testdata/WarcraftIIIFrozenThrone/Game.dll`（sha256 基准 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，探针 S0 断言）。
- 取证通道：零桥 capstone（桥冷判活见验证节；零 REA job）；函数边界沿 probe_e0250e_bodies.py 规则。

## 未决项

- R440 沿留①的八类余量（AOsh/AUcs/AOcl/AEbl/AHwe/AOsf/Ablo/Aply 地址见 G1 清单）未取，留沿留。
- R440 沿留②G0 46 类清单探针化登记、③0x6f4af500/0x6f4c53e0 体级、④vt+0x430 三挂 Buff 体＋vt+0x42c 取值器：未取，留沿留。
- R440 沿留⑤G3 执行向量＝运行期类，本机禁启动/attach，不自取；⑥槽族语义勘正①归属裁定＝归 E-0313 域窗，不自取。

## 实现范围

- **七体体级转录**（发射体 `0x6f56e3f0` 30B/13 条／弹道核 `0x6f56ea20` 523B/152 条 ret 8／薄壳孪生对 `0x6f56e3b0`/`0x6f56e3d0` 各 17B/7 条／AUdc `0x6f5b74b0` 573B/165 条／AHtc·AOws `0x6f56e410` 235B/71 条／AUfn `0x6f56da80` 208B/85 条）：extent/指令数/全字节 sha256/关键站（mnemonic+op_str+字节数）逐体钉值；逐指令文本留 `.local/battle-tail440-ev/body_*.txt`（不入仓）。
- **caller 站普查**（E8/E9 双码全 .text）：弹道核恰 3 站（0x6f56e3b8/0x6f56e3d8/0x6f56e404，全落本窗转录体内）；六体零直调站。
- **勘正候选四裁定**：调用方向＝薄壳对/发射体→弹道核单向成立；raw 2026-11-15 `procedure_callees(0x6f56ea20)={e3b0,e3d0,e3f0}` 与真字节相抵留查。
- **vtable 槽 10 项验证**（Q3 表 AHtb/ANfb/AUdc/AHtc/AOws/AUfn 各槽＋vt+0x434 共用槽＋vt+0x430 两槽）全 OK。
- **新登记面**：AUdc 判定表 `0x6fa17dc4=[-1,1,0,1,-1,0,-1,0]` 实证；`'Misc'`(0x6f951b14)/`'EtherealHealBonus'`(0x6f9c934c) 串键；dt 位掩码 `[ebp-0x88]=0x40000`；BSS 四槽（0x6fbb81dc/0x6fbb81d8/0x6fbb823c/0x6fbb81d4）形态钉；0x6fa4a5d4=0xfffe7961（movd→cvtdq2ps 源）；六新 callee 面（0x6f770120/0x6f580c90/0x6f66e870/0x6f67c450/0x6f5cbbc0/0x6f5c6520）。
- **账目**：e0310.md 增补六＋认领行（BLOBFILE 自落位前一刻 HEAD blob 纯 LF·显式 --base）；台账 R441 节（同）；tr-battle.md 前沿行 R441 置顶（1:1 锚替换·同）；探针/摘要两新件；本任务记录。
- 零 `crates/` 改动、零 REA job（桥冷＝零桥 capstone 通道）、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 验证结果

- 探针 `evidence/parsers/probe_battle_tail440_ev.py`：**135 PASS / 0 FAIL**；`--write` 双跑同哈希＋`--check` 复跑 `CHECK SAME`；摘要 `evidence/summaries/battle-tail440-ev.txt` 8,433B 纯 LF，sha256 `1c88359fca6060b8c994ecdc2dbe7cdf7ea78219d75517d3eb2c9b81aa8aac61`。
- 基准哈希核符：Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（开工独立核验＋探针 S0 断言双通道）。
- 自检红一轮 13 笔全自身 nbytes 配比缺陷（push imm32=5 非 6×4／a1 寻址=5 非 6×3／cvtdq2ps=3／c785 全形=10 非 11／push imm8=2）逐笔真字节修正＝「自检红先核自己钉值」先例续证。
- REA 桥：`--status`＝驱动未运行、队列 42＝零桥 capstone 通道（零 REA job）。
- 全量未跑〔多窗口令〕；纯取证零 crates（cargo 门不适用）。

## 接续刀节：BATTLE-TAIL442-EV（battle 台账 R442，同窗自任接续）

### 目标

R441 刀落库（09463f8e 已推）后，同域沿留①G1 余量八类可独立闭合且避让核过（ListSessions battle 面全 idle·DOTA-TRIG-W 在 JASS 写码域零交集），按任务书自任接续条款续做一刀：**G1 余量八类 12 地址体级转录＋caller 普查**。取号 R442（台账真身 HEAD blob 末节现读 R441）。

### 证据 ID 与资源/REA 依赖

- 底座：E-0310 增补六（R441 刀沿留清单与勘正候选四）、Q3 表八类行、E-0264⑦（0x6f634b40 采样器）、E-0309（DataA/B/C 取值体三列）、E-0310（Unit_FindAbility）。
- 查库：12 体全库零在库体级转录＝空洞补证非重证。
- 取证通道：零桥 capstone（零 REA job）；基点＝落位前一刻 HEAD 09463f8e。

### 实现范围

- **12 体体级转录**：AOsh/AUcs 薄壳 0x6f4eda00（20B/8 条 ret 8）＋目标点版 0x6f4edac0（80B/34 条 ret 4）＋直线波核 0x6f4efba0（1060B/326 条 ret 0xc·五列取值＋栈对象 0x6f952f7c＋vt+0x42c 站＋call [eax+0x430] 挂 Buff 站）／AOcl 0x6f4ac2e0（158B/57 条·[+0x124]=0＋跳链核双站）＋跳链核 0x6f4c4d00（659B/215 条 ret 0xc·系数 BSS＋vt+0x42c 双站＋0.25f）／AEbl 0x6f4abe80（139B/52 条·0x6f634b40 采样＋vt+0x180 瞬移＋bit23＋视野）／AHwe 0x6f56f460（271B/99 条·召唤循环＋vt+0x3e4 限时）／AOsf 0x6f4efa60（319B/115 条·'BOsf' 清理＋DataB·同构双形对拍）＋'BOsf' 取值器 0x6f4f7de0（6B）／Ablo 0x6f4ac020（184B/72 条·施加站）＋施加原语 0x6f49c530（120B/51 条 ret 0x14·GetOrAdd 通用形）／Aply 0x6f612f50（213B/84 条·幻象位瞬杀／vt+0x43c 变形）。
- **caller 普查**（E8/E9 双码）：波核 4 站（2 IN＋2 落未转录邻体 0x6f4eda20..0x6f4edac0）；跳链核 3 站（AOcl 双站＋外站 0x6f4c5474＝0x6f4c53e0 邻域候选）；施加原语 2 站；'BOsf' 8 站宽复用；AHwe 1 外站（raw callee 0x6f613920 邻域互证）；六体零直调。
- **两新勘正候选**：②'BOsf' 体系常量取值器非清除体（清除语义在调用侧 0x6f02f230(ID, 0x6f509560 函数指针)）；③0x6f49c530 系通用 GetOrAdd 能力施加原语非嗜血专用（语义泛化）；④勘正候选四 Ablo 行裁定＝Ablo 体→原语单向·raw 相抵同 R441 候选四形态。
- **vtable 槽 10 项验证**全 OK＝Q3 表八类槽值对上。
- **账目**：e0310.md 增补七＋认领行；台账 R442 节；tr-battle 前沿行 R442 置顶；探针/摘要两新件；本任务记录接续刀节。
- 零 `crates/` 改动、零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

### 验证结果

- 探针 `evidence/parsers/probe_battle_tail442_ev.py`：**180 PASS / 0 FAIL**；`--write` 双跑同哈希＋`--check` 复跑 `CHECK SAME`；摘要 `evidence/summaries/battle-tail442-ev.txt` 12,007B 纯 LF，sha256 `46305c487719061557a01697f9cdb2ace3bc5704c3eaf402aab267084cc68350`。
- 自检红两轮 15→6 笔全自身 nbytes 配比缺陷（81/0＋disp8 全形=7／ucomiss＋disp32=7／push imm32=5／a1=5）逐笔真字节修正＝「自检红先核自己钉值」先例续证。
- 全量未跑〔多窗口令〕；纯取证零 crates（cargo 门不适用）。

## 接续刀节二：BATTLE-TAIL443-EV（battle 台账 R443，调度续棒令接续）

### 目标

调度续棒令接续：R442 落库后接续沿留第一未闭件。对账＝fetch 后 HEAD `94b9e2a8`（CASTSHOP 落库·零触碰三共享档）；台账真身（HEAD blob）末节现读 R442＝取号 **R443** 零撞号；ListSessions battle 面无同面在跑（TRIG idle／LANE unknown 在 DotA 写码域零交集）。面＝R442 沿留①（e0310.md 增补七沿留移交原文核实非悬空）＝vt+0x430 三挂 Buff 体＋vt+0x42c 逐类取值器本体。

**增量归属裁定**：效果槽族仍属 E-0310 域（U-S20 表 2 语境·R440 起四刀同域）＝续写 e0310.md 增补八；续棒令模板句「增量一律写 e0213.md」按域归属勘正，在此注明。

### 证据 ID 与资源/REA 依赖

- 底座：E-0310 增补五/六/七（沿留链与勘正候选二/三/四/新②③④）；E-0310 增补三 Q3 表（17 代表类 vtable 地址）；E-0309（DataC/DataD 取值体）；E-0310（Unit_FindAbility·CanCommitEffect vt+0x394 定谳）。
- 查库：11 体全库零在库体级转录＝空洞补证非重证。
- 取证通道：零桥 capstone（零 REA job）；基点＝落位前一刻 HEAD 94b9e2a8。

### 实现范围

- **三挂 Buff 体体级**：AHtc 0x6f562000（307B/118 条 ret 4·DataC/DataD xor 取负减速＝Q3 表承载·ID 工厂 0x6f57b8f0·既有 vt+0x358／新造 vt+0x324+0x354）；AOws 0x6f561d10（258B/101 条·0x6f511f10·vt+0x360/0x358）；AUfn 0x6f561b30（229B/93 条·0x6f4b8db0·vt+0x360/0x35c）＝**四体四形槽位矩阵＝vt+0x354/358/35c/360 能力施加四连槽族**（与 R442 ablo_apply 同构双形对拍）。
- **vt+0x42c 逐类取值器本体群**：微体六枚（ANfb=0x100／AUfn=0x200／AHtb=AHtc+AOws=0x8000 字节级同构／AUdc=AHhb=1 同构）＋AOcl xor 零＋Ablo 唯一非微体（bit20 门＋事件订阅 **0xd01c2 新事件码首钉**·0x6f043700 原语＋0x6fb593a0 表）。
- **槽值表 16 类**＋vtable 短界观察（ANfb/AUdc/AEbl 部分槽位读 RTTI 类名串＝越界形态）＋AHbz vt+0x42c=CanCommitEffect 继承基类槽。
- **新勘正候选⑤**：AUfn 0x40 参数被微体忽略＝实落 0x685690 第 4 参，dt 位掩码第 2 参＝vt+0x42c 返值 0x200（消费注记三勘正候选二续证）。
- **caller 普查**：11 体全零直调站。
- **账目**：e0310.md 增补八＋认领行；台账 R443 节；tr-battle 前沿行 R443 置顶；探针/摘要两新件；本任务记录接续刀节二。
- 零 `crates/` 改动、零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

### 验证结果

- 探针 `evidence/parsers/probe_battle_tail443_ev.py`：**121 PASS / 0 FAIL**；`--write` 双跑同哈希＋`--check` 复跑 `CHECK SAME`；摘要 `evidence/summaries/battle-tail443-ev.txt` 6,897B 纯 LF，sha256 `6b6c509000611d0142cb1a9f3f3a8a5b5e8191d53f2fc4661c59cead822a4381`。
- 自检红一轮 2 笔全自身 nbytes 配比缺陷（push imm32=5 非 6·同坑三现）逐笔真字节修正。
- 全量未跑〔多窗口令〕；纯取证零 crates（cargo 门不适用）。
