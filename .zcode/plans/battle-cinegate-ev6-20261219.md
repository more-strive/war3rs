# 任务记录：BATTLE-CINEGATE-EV6（battle 台账 R577·纯取证零码）

## 目标

消费 battle 台账 R574 节「沿留移交」五件（R575 起·按需域窗）：①0x6f34d500 AttackNotify 域体深面（逐支语义＋caller 0x6f3585e7 所在体）②三孤儿宿主业务名（0x6f1efcf0/0x6f3aa414/0x6f34e100）③FUN_6f39b830/FUN_6f39e490 查建对 own-body ④0x6f3769e4/0x6f3585e7 所在体业务名 ⑤cdf0 callee 九件业务名。落档＝docs/evidence/e0328.md 增补五十二节＋台账 R577 节＋tr-battle 前沿行＋E-0328 行增补 token＋探针/摘要两新件。

## 证据 ID 与资源/REA 依赖

- 母本：docs/evidence/e0328.md（增补四十九 R574 既钉面＋增补四十一~五十一各节 join 面）。
- 既档 join：e0311（LeaderboardAddItem/TRIGSTR/lb 解/懒建）、e0264（'lga+' tag 门族/slot28 FUN_6f3abb40 同门/'Acar' 4CC getter）、e0213（'glag' 族/CSelectMode slot3 路由器/0x40060064 双臂/FUN_6f34f3a0 CGameUI getter E-0177 锚）、e0262（DefineControlGroup UI 写方）、e0333（FUN_6f0bf8d0 显隐极性）、e0169（GetOrAdd 4CC/规格取值）、E-0164/e0164（TSTimerPriority 堆 RemoveAt）、e0291（DeleteCS IAT 转发）、e0278（FUN_6f771b16 ehvec 正名/C2）、e0340＋carry15（FUN_6f34d500 真界勘正 848B/261·T1n 死码候选）、parallel-ev-damage 摘要（FUN_6f3585d0 通知语义）、e0328-cinegate-ev37/ev38 摘要（census 六宿主/caller 谱/0x6f38f9d0 域）。
- 零 REA job（零桥 capstone＋PE 直读通道）；目标二进制 Game.dll sha256 e04d1716…0c3a 动前实跑一致（探针 S0）。

## 未决项（沿留移交 R578 起·按需域窗）

①FUN_6f376360 DefineControlGroup 写方 746 条 SEQ 全展开（大体拆段）②FUN_6f67dc40 伤害管线体 486 条逐支语义（MagicImmunesResistDamage/EtherealDamageBonusAlly 臂）③0x6f3aa414 所在类名/vt 归属（静态不收敛维持·血条域窗）④0x6fbe349c 锁单元全域消费谱＋0x6f157790/0x6f158e90 域窗 ⑤FUN_6f3998d0/FUN_6f3b02f0 容器族原语域窗。另：0x6fa4a824（67dc40 .rdata 引用站）COL 回扫 400 槽未命中＝表身份不裁。

## 实现范围（纯取证零码·零 crates）

1. **勘正笔（面①）**：R574『0x6f34d500 871B/270』＝缝合假界——机械复验真界 [0x6f34d500,0x6f34d850) 848B/261（sha 与 e0340/carry15 逐字对合）；根因＝T1n（FUN_6f34d850 23B/9·'AttackNotifyDelay' setter 薄壳）起头 `56 52` 非标序言不在白名单→默认 walk 无缝续走吞并；探针内复现 270 条假界作根因机证。历史节原文不回改，本节登记。
2. **面①caller 面**：FUN_6f3585d0 30B/14 SEQ 全钉＝CGameUI AttackNotify 转发薄壳（FUN_6f34f3a0 CGameUI getter→双门→thiscall d500）；caller 恰 1＝0x6f67de25∈FUN_6f67dc40 1498B/486 伤害管线体（串锚 MagicImmunesResistDamage/EtherealDamageBonusAlly 机读）。
3. **面②三孤儿业务名**：0x6f1efcf0＝LeaderboardAddItem（e0311 join 机证＋native 注册序列机读双通道：站 0x6f1ee2cb `mov ecx,0x6f1efcf0`→FUN_6f7e3710·名串 'LeaderboardAddItem'＋签名 '(Hleaderboard;SIHplayer;)V' 实读；TRIGSTR 站 0x6f1efd27 在体坐实）；0x6f34e100＝CGameUI+0x3dc 转发薄壳→0x6f38f9d0（ev37/ev38 bit8 门域 join）；0x6f3aa414＝血条管理器域 scale 分级臂（'lga+'(0x2b61676c) tag 门＋活性门＋census bit8 门＋e0264 slot28 FUN_6f3abb40 同门族对合；类名静态不收敛维持；档内读法 'glag'〔e0213〕/'lga+'〔e0264〕双记·字节值为准）。
4. **面③查建对**：FUN_6f39b830 85B/36＝桶阵列初始化（态哨兵 4＋自指对＋取反补码）；FUN_6f39e490 137B/53＝键查取（链走查＋满载 FUN_6f3998d0 再散列 554B/208）；FUN_6f3b02f0 245B/97 容器扩容原语新钉；双 caller 站 ∈ FUN_6f39c350 extent（R574 既钉复钉）。
5. **面④所在体**：0x6f3769e4∈FUN_6f376360 2454B/746＝DefineControlGroup UI 写方（e0262/e0213 join）；callers 三站两域全解（0x6f3757c7∈FUN_6f3756a0 CSelectMode slot3 路由器复钉 360B/150；0x6f3a206d∈FUN_6f3a1f30 357B 对合；0x6f3a1cf8∈FUN_6f3a1cb0 83B/31 适配壳新钉 SEQ）；0x6f3585e7∈FUN_6f3585d0（面①）。
6. **面⑤九件名**：'delete' 判空释放包装（6f04ef70）＋RTTI tag 三件链清空环（EvtHandler/EvtMessage/EvtKeyDown·tag 0x6fb7b7b0/b7cc/b7e8 机读首钉）＋TSTimerPriority 堆 RemoveAt（E-0164 join·23 站带域机证）＋'delete' 释放原语（R569 join）＋DeleteCS IAT 转发（e0291 join）＋ehvec dtor iterator（e0278 join）＋EvtSched 全局锁单元 dtor（FUN_6f159670 191B/61：BSS 锁单元 0x6fbe349c 机证→FUN_6f157790 75B/30 惰建锁+EnterCS→1024×16B ehvec 析构（FUN_6f158e90 52B/21 双链摘链原语·函数指针通道）→'delete' 释放→LeaveCS）。cdf0 E8 callee 集合机械导出恰九件。

## 撞号与基点

调度基点 572c9fc6d＝fetch 零前移；班中基点前移多笔＋**两度撞号让号**（初取 R575/增补五十被 CINEWIRE-EV5 续棒 885bea5e0 先落库保号→改取 R576；再被 CINEWIRE 续棒二 a3fd977cb 先落库保号→改取 R577/增补五十二）。两棒消费面（R573/R575 沿留）与本窗五件零交集。落档构造基 189e7c6d7（四 blob 自 HEAD 真身构造·显式 --base·提交前重 fetch 核对）。

## 验证结果

- 探针 evidence/parsers/probe_e0328_cinegate_ev40.py **195 PASS / 0 FAIL**（S0＋S1 IAT/BSS＋E1~E5 面断言＋E6 26 档 provenance token join）；`--write` 双跑＋`--check` 复跑三跑同哈希 sha256 a8cb2a0418deeca2ff2b45a9d02e0649ddc4443fc6ff3003faeb7f3b3b8f92a3（摘要 6804B 纯 LF；探针 sha256 ba2f1e0d7983dc3bfa0cd16b59fbfece392804d0600f20fca1373155a531ef6f 187084B）。SEQ 块 builder（pins40.json 机械源·占位符单点注入）零手抄。
- 生成期自检红族全检查侧（机器读数为准改模板零钉值改动）：JSON true/false 注入未转 True/False＝NameError；heredoc 补丁反斜杠折半→模板裸 NUL 一处（fix 脚本字节复原——heredoc 坑再犯，补丁一律 Write 落文件）；裸 ret 尾空格两侧不归一＝strip 对拍；callee 元组 vs JSON 列表类型差＝list() 包裹；串锚 push 站址误当串 VA 复读＝整体 body_strs 对拍（R574 新坑①复发形）。
- evidence_index_format：落 blob 后跑（读数见收班笔）。
- 全量未跑（多窗口令）；纯取证零 crates 零 cargo 面。
- 盘面他窗在途件（sdbhost20 两 M）零触碰零卷入；工作件留 .local/battle-cinegate-ev6-r574/ 不入仓。
