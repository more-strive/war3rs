# 任务记录：BATTLE-OVERRIDECENSUS-EV（battle 台账 R601·纯取证零码·续棒刀）

## 目标

13:28 续棒令受理面：92 派生类 +0x340/+0x344 覆写体（逐能力动作）与「UI 点击→触发码事件注入站」体级取证（E-0335 域）。对账注记＝令面「R600 节沿留移交①」系节号错引（R600 沿留①＝0x6f2877f0 own-body 本窗沿留非本刀面）——按令面文本溯源＝E-0335 主档沿留行（L85/L134）原文，如实注记于台账节头。主体已被消费（Q8 三型 +0x340＝INPUT-W3 L236 落码／Spell +0x344＝INPUT-EV4 L402 闭／注入链闭环＝INPUT-EV3 L138）；本窗铺残余空洞＝census 名单未穷尽＋独立覆写体 extent/形态＋分派体 own-body。

## 证据 ID 与资源依赖

- 证据档：docs/evidence/e0335.md（E-0335 域·本刀增补 OVR-CENSUS-EV 节）
- 既档引用（查库先行·零新 REA job）：e0335 L85/L134 沿留行＋L156/L157 注入站链＋L161/L211/L226/L239 末跳沿留＋L202-206 INPUT-EV3 普查＋L236 INPUT-W3 消费注记＋L402 INPUT-EV4 +0x344 闭合＋e0340 C⑥（CDragScroll 恰四臂）＋e0335:77（92 基写站/基表八槽族）
- 源数据：Game.dll sha256 e04d1716…0c3a 静态（动前实跑一致）；零 War3.exe 启动、零 attach、零运行期探针、零视觉判读、零 unicorn/执行台
- 工作件：.local/battle-overridecensus-ev-r601/（recon1-10·pin 103KB·probe_template·gen_probe·append×3·build_blob·blob×4·msg·日志）不入仓

## 实现范围（落档不落码）

1. **RTTI 全族 census**：TD `.?AVCAbility*` 493→COL sig==0 严格校验→strict vtable 491（slot0..5 全 .text 假阳剔除）→slot208/209（+0x340/+0x344）全谱＝spell340 221／base340 55／aura340 6／inprog340 3／spell344 217／base344 56／noncode 36+38／非平凡(code:体)行 220——**L206「Spell 族 10 列名『等』＝名单未穷尽」就此穷尽＝221 类全名单机读落档**＋L206 定名覆写余表 12 行全复现＋92 基写站恰 92 复现
2. **slot 值三分型**：五型既档体（EV3/EV4 逐位 join 零漂移·六体全 SEQ 复核）／基表 210 槽复用形（0x6f0562e0×12+0x6f056300·Couple/Awaken 族继承 slot4/5 模式族转发＝e0335:77 形状 join）／真新体 134 种全 walk（短体 ≤64B 65 种全 SEQ 逐句＋长体 69 种 extent/sha/count/头 6 条钉）
3. **高频新体语义钉**：Morph 族 0x6f52fdd0×14（8B 尾跳 [eax+0x378] 施法启动槽直通·无 [eax+0x314] 门＝Spell 无门变体）；Modal 族对 {0x6f6111b0×37·0x6f610f40×36} 同目标 0x62f7b0 thunk＝s340/s344 同体；Aura 族 +0x344 对称体 0x6f3f6ae0×15（push 0+[ecx+0x50]→0x6f3f6c10）
4. **勘误候选（原文不回改·归属窗复核）**：L206「NeutralRegenLife 0x6fa8b164」＝机读 .rdata 零区占位非代码（head8 全零）＝noncode 分型（36 行同族：Harvest 族 s344 0x6fa8bc1c/0x6fa8be50 同谱）；CAbilityHarvest s344=0x47776f4c（ASCII 'LogG'）＝表长估计子对象边界假阳
5. **注入站 slot3 分派体三体 own-body 全 SEQ**：CSignalMode 0x6f3a0920 100B/33 jmp+cc(12)（臂序 L156 join）／CTargetMode 0x6f3a09b0 205B/66 seamless（六臂 L156 join）／CDragScroll 0x6f39fcd0 77B/28 jmp+cc(3)（e0340 C⑥ join 复核）＝e0335:161「slot3 体逐句」分派体面闭合；栈顶对象身份静态边界注记（运行期 handler·候选族三模式对象类·RTTI 名单他机承原样）

## 未决项（沿留移交 R602 起·按需域窗）

①长体 69 种 own-body 逐句②0x6f62f7b0（Modal 同目标 thunk 尾）体级③0x6f3f6c10（Aura 344 载荷体）体级④热键字符→触发码换算体＋聊天互斥门写方（L161 承原样）⑤栈顶对象 RTTI 名单（他机承原样）⑥[+0x378] 施法启动槽逐句（e0310 U-S7 承原样）＋R600 沿留①-⑤承原样

## 验证结果

- 探针 evidence/parsers/probe_e0335_overridecensus_ev.py **26/26 SELF-CHECK ALL PASS**；`--write` 双跑＋`--check` 复跑同哈希：摘要 evidence/summaries/e0335-overridecensus-ev.txt sha256 63ad13e3092efbea310577ffcd7bfd83826499ed9d4c11328630a41d262d72b5（纯 LF 4015B）；探针 sha256 5d6f28fa798231cb08802f906879530c3963c20a2d8319a07a9065b941117374（120060B）
- PIN=builder（recon10→probe_template PIN 机械注入）零手抄；生成期自检红两笔全检查侧（①RTTI 反查假阳 490→COL sig==0＋slot0..5 全 .text 严格校验收敛②recon10 walk2 漏 rstrip＝裸 ret 尾空格 PIN/探针对拍红·builder 侧修正）＝机器读数零 PIN 值改动
- 触及 docs/EVIDENCE.md：evidence_index_format 复跑（读数见下）＝全量未跑〔多窗口令〕
- blob 断言：四共享档 blob 自新基现读重建全断言过（E-0335 行 OLD 锚现基逐字节复验＝POOLGET 窗行级编辑未波及本行）

## 对账

- 续棒令受理；第一刀 R600（e7bd7ebb7）已落库推远＝调度「未见落库提交」快照陈旧由现读自消化（faff7b13d 核转笔先例同形）
- 开工 fetch HEAD==origin/main==4355fc197；班中基点前移一笔 {eba559724 AUDIO-POOLGET-EV audio 轮 102·触 EVIDENCE.md E-0291 行＝与本面 E-0335 行行级不相交}＝blob 自新基现读重建·显式 --base〔形态⑰〕
- 台账末节现读 R600＝取 R601（「## R601」HEAD 零占用＝R600 沿留指针文本非节头占用如实区分）；件名谱 overridecensus 零占用（仅本窗自产两件）
- 同轮 BATTLE-TAKERPROT-W 写码窗（可写刀⑨＝9d8c 接管者协议·ABILACT-EV 面）与本面不同域；台账轮号撞号预案按先落库保号
- 盘面他窗在途件（sdbhost20 两 M／audio-hitcc M／render-sdbhost20 M／q2sub 残留／poolget 系新件）零触碰零卷入；crates/ 零触碰；sentinel clean

## 落库件

docs/evidence/e0335.md（OVR-CENSUS-EV 节·BLOBFILE）＋.zcode/plans/battle-parity-ledger.md（R601 节·BLOBFILE）＋docs/tracks/tr-battle.md（前沿 R601 置顶·BLOBFILE）＋docs/EVIDENCE.md（E-0335 行 cell5 瘦身＋尾 token·BLOBFILE）＋evidence/parsers/probe_e0335_overridecensus_ev.py（PATH=blobfile）＋evidence/summaries/e0335-overridecensus-ev.txt（PATH=blobfile）＋本任务记录（工作树形）

**E-0335 主档沿留行「92 派生类 +0x340/+0x344 覆写体＋注入站」就此闭合（落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕
