# DOTA-CINEGATE-EV22 任务记录（2026-12-18·续棒第二刀）

## 目标
续棒令取 **R499 沿留④＝vt slot21 静态分派靶 FUN_6f038da0 own-body**（按需小刀形·与本刀 R499 同形续接）。fetch 后 HEAD=origin/main=dc7120b3（R499 本刀）＝台账真身末节现读 R499＝初取 **R500**；构造期班中他窗（DOTA-CINEGATE-EV20 续棒＝EV19 世系窗）先落库 **R500**（1bc96c4a＝闭 R499 沿留① FUN_6f185d80 230 行全转录·其沿留移交③明注「FUN_6f038da0＝EV21 续棒窗在办（调度路由·本窗未取）」＝本窗面被点名保留未被消费）＝按「先落库保号、后到让号」**让号改取 R501**·e0328 节号顺延增补二十三（其增补二十二已被其刀占用）·重 fetch 后 HEAD=origin/main=1bc96c4a＝取 R501 零撞号。刀名谱顺延 EV22。

**查库勘正（本刀核心对账）**：R499「slot21 静态分派靶＝0x6f038da0 零在档新钉」中「零在档」系**0x 地址形检索假阴性**（当时只 grep FUN_ 前缀形——单名检索假阴性坑在档未照做两形检索）。0x 形在档三主证：e0178 槽表「| 21 | 0x6f038da0 | 观察者链遍历广播（FUN_6f04d4f0 循环+FUN_6f037be0+虚调 vt+8）」提名＋evidence/summaries/blight-ev2-static.txt 全 64 条 dump＋e0178-bridge.txt Ghidra 伪码；0x 形全库 23 档在档。勘正笔按「历史节原文不回改」先例留 R499 原文，本刀与台账 R500 节用勘正后口径。own-body extent/逐句/caller 谱/vt 落位谱仍零在档＝本刀为**复钉＋增量谱**（body 本体按既档引用不重证·机器复验对拍既档 dump）。

## 证据 ID 与依赖
- 闭合：R499 沿留④（dc7120b3·本窗前刀）→R500。
- 既档 join：e0178（CAgent 槽表 slot21 提名＋slot15 基体 0x6f038c60 row）、blight-ev2-static（全 64 条 dump·同 extent/同尾读数）、e0178-bridge（Ghidra 伪码 SEH 形）、e0213（slot15 模型装载家族形）、e0210/R493（FUN_6f04d4f0 read dword 既档族）、e0094/e0108（vt 槽2=FUN_6f056af0 注册体既档·本体 vt[8] 静态靶 join）。
- 零桥取证：capstone＋PE 直读（Game.dll sha256 e04d1716…0c3a 探针 S0 门）；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 实现范围（纯取证零码）
- extent 复钉＝[0x6f038da0,0x6f038e4b) 171B/64 条 ret 0xc＝SEH 形（handler 0x6f8b0010＋cookie 0x6fb6a774）＋尾后 5B 0xCC＋次体序言＝与 blight-ev2 既档 dump 同读数机械复验。
- own-body 语义链逐句＝CAgent slot21 基体字节级坐实：FUN_6f04d4f0 读计数 N→环 N 次（动态界）：FUN_6f037be0 链遍历出参（edx 出参形）＋FUN_6f04d4f0 读值覆写 [ebp+8] 槽位＋this.vt[8] 三参分派（arg1=偏移参透传/arg2=读值/arg3=节点）→尾对象引用减门（dec [esi+4]→虚槽 0 释放）→ret 0xc。
- caller 谱（新面）＝E8/E9/imm32 恰 0＝vt-only 纯分派体。
- vt 落位谱（新面）＝全文件 dword 恰 1077 处全落 .rdata＝去重恰 1077 个不同 vt 表·全部恰 +0x54 slot21 零例外（基带 0x6f950bd0..0x6fa6a834）＝CWar3Image vt+0x54 在谱复验。
- 账目＝e0328.md 增补二十三节＋台账 R501 节＋tr-battle.md 前沿行 R501 置顶（其 R500 行降前序）＋探针/摘要两新件＋本任务记录；EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件零触碰零卷入。

## 未决项（沿留移交 R502 起）
①FUN_6f186820 五站宿主域 own-body＝按需②FUN_6f186820 own-body 逐句 622B＝另批③slot14 对偶 FUN_6f6a1170 own-body＝按需④13 caller 宿主 own-body 谱＝另批按需⑤FUN_6f037be0 链遍历出参体 own-body＝按需⑥R500（他窗）沿留①②④⑥承原样。注：FUN_6f185d80 895B own-body 已由他窗 R500（1bc96c4a）全量转录闭合＝引用即闭。

## 验证结果
探针 `evidence/parsers/probe_e0328_cinegate_ev22.py` **61 PASS / 0 FAIL**（S0＋E1 extent/SEH/尾填充＋E2 逐句站表 38＋E3 caller 三通道＋E4 落位谱 6＋J1 六断言四档既档 join）＝`--write` 双跑＋`--check` 复跑 EXIT=0＝摘要 sha256 `7fa6ea17878640802e58557a8da6528bcfb6287dfe7f48514b15d8a5adc8684c`（2300B 纯 LF）＝自检红两笔均自身面（尾后 cc 填充 10B 期望被机器读数勘正为 5B＋次体序言／勘正对象断言串漏粗体标记＝机器读数为准钉值修正）。纯取证零 crates（cargo 门不适用）；**全量未跑（多窗口令）**。
