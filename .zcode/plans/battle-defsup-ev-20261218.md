# 任务记录：BATTLE-DEFSUP-EV（battle 台账 R527·2026-12-18）

## 目标
消费 battle 台账 R526 节（CMD-EMIT3-W 落库 af6fe828）沿留移交（R528 起·原 R527 起）取证面①②＝FUN_6f696560/FUN_6f689d70 own-body（查/建容器体与建档体·EV13 未写面）＋0x6f68ee20 紧邻体全转录（R524 仅首录壳）。纯取证零码。

## 证据 ID 与依赖
- 消费：docs/evidence/e0333.md 增补 CMD-BAR-EV13（EV13 三事实＋未决①②）；e0257（R32 三步链摘要＋「不含 6f696560/6f689d70 等下层 callee 体级」显式排除面）；e0310（+0x54 CAbilityDefData* 惰性缓存业务义）；e0229（0x6fa4ddd4='CacheAbilityData'＋代码引用站 0x6f689ddd）；e0309（FUN_6f68fe20 软浮点＋SStrPrintf('%s%d') 形）；e0340（FUN_6f696330/FUN_6f690290/FUN_6f690b90/FUN_6f68bc10 四 callee 既档 join＋FUN_6f690420/6f690d20 七站族）；e0124/e0294/e0328（FUN_6f322c30 按名取字段族）；R465（FUN_6f7716ba memset 导入桩销案）；R391/E-0169（FUN_6f771125 cookie 核）；R520（FUN_6f04f160 DB 解析记名）。
- 源数据：真字节 Game.dll（sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a·探针 S0 断言）。
- 零 REA job（零桥 capstone＋PE 直读）·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 unicorn/执行台。

## 查库先行（空洞成立记录）
- FUN_6f696560/FUN_6f689d70：grep docs/evidence/＋evidence/summaries/ 两形检索——e0257.md 显式「不含…6f17a710/6f696560/6f689d70…等下层 callee 体级」；e0333 EV13 仅站级 join（0x6f68ee0b/0x6f68ee16）＝own-body 零在档。
- 0x6f68ee20：EV13 首录壳（72B/31 条·「own-body 全转录留沿留（本节只首录壳）」）＝全转录空洞成立。

## 实现范围（取证定谳面）
1. **FUN_6f696560 own-body 全转录**＝〔0x6f696560,0x6f6965b5) 85B/41 条·三出口 ret 8·首 ret 假界第三形态（命中支 0x6f6965ad 在 ret@0x6f6965aa 后·真界 cc×11 垫）·节点布局 {+0=哈希/+4=next 索引（数组下标形）/+0x14=键}·空容器门 [esi+0x24]==-1·桶 stride 12B·caller 恰 1 站 0x6f68ee0b·栈账闭环（FUN_6f17a710 bare ret→&键槽 leftover→ret 8 清双槽＝EV13「双通道同址」兑现）。
2. **0x6f68ee20 own-body 全转录**＝〔0x6f68ee20,0x6f68ee68) 72B/31 条·双出口 ret 4·EV13 首录壳闭合＋读法精化两笔（序言实 5B 补钉 push esi 站 0x6f68ee24；FUN_6f68fe20 实参形 (this=[eax+0x18], arg1=out, arg2=键)·EV13 单参记法精化）·caller 恰 1 站 0x6f632312＝三探针回退链中环（FUN_6f669910→本体→FUN_6f63a9b0·宿主候选 0x6f632280 线性域〔0x6f632280,0x6f6323b0)）。
3. **FUN_6f689d70 own-body 段拆**＝extent〔0x6f689d70,0x6f68a42d) 0x6BD=1725B/578 条·>1KB 拆段刀（零桥教训 140·段界取 call 站相界）＝段一 152B/55 条＋段二 146B/38 条＋真尾出口 19B/10 条全转录＋loop 域 475 条结构 census 机械枚举（SStrPrintf '%s%d' 站序 20 站/FUN_6f68fe20 15 站偏移谱/Cool 钳形支/callee 69 站→19 目标）·loop 域逐站转录沿留另批成段。caller 恰 1 站 0x6f68ee16。
4. **键名槽表数据面**＝0x6fb6a01c..0x6fb6a094 26 槽机器读数（DataA..DataI 九族键全表首录＋UnitID/BuffID/EfctID/version/checkDep/levels/reqLevel/levelSkip/priority/targs/Area/Cast/Cost/Dur/HeroDur/Cool/Rng）＋0x6f986290='%s%d'＋0x6fbb81d4=0.0f＋0x6fa4ddd4 复验。
5. 约定面：FUN_6f17a710 bare ret（cdecl）/FUN_6f695180 ret 0xc/FUN_6f689d70 cookie 核/尾垫与邻体序言全钉。

## 未决项（沿留移交 R528 起）
①FUN_6f689d70 loop 域逐站转录（另批成段·census 已钉）②七 callee own-body 零既档（FUN_6f695180/FUN_6f696330/FUN_6f697d60/FUN_6f68a470/FUN_6f696f10/FUN_6f68f1d0/FUN_6f68ee70·按需）③FUN_6f68fe20 返值体级语义（归 e0309 软浮点域窗）④0x6f632280 宿主 own-body＋FUN_6f669910/FUN_6f63a9b0 兄弟探针体（按需）⑤FUN_6f695180 第二 caller 0x6f695f4e 宿主域（按需）⑥EV13 未决③–⑥原样。

## 验证结果
- 探针 `evidence/parsers/probe_e0333_defsup_r527.py` **49/49 PASS**（首跑即绿·生成器期望表机械生成零手抄；调试期两笔自检红全自身面＝FE20 偏移解析正则尾操作数残留、'N' 字面量漏引号）。
- `--write` 双跑同哈希 sha256 `b340a98ecf19982951b2b9e9e15ac22f44bceb537fb00ace5f5f56acad87287b`＋`--check` 复跑 same=True（摘要 evidence/summaries/defsup-r527.txt 258 行纯 LF）。
- 同域回归四支 --check 全 SAME＝probe_e0333_cmdbar_gate_r520/probe_e0333_gate2_r523/probe_e0333_gate3_r524/probe_e0333_cmdbar_consumers_r470＝零污染。
- 纯取证零 crates＝cargo 门不适用（EVIDENCE.md/TRACKS.md 索引 token 零触碰）；**全量未跑〔多窗口令〕**。

## 对账
- 调度基点 HEAD=eb91a796＝fetch 后现读一致；台账真身末节现读 R526＝取 R527 零撞号。
- 避雷清单逐项核：BATTLE-CARRYCHK-EV 在飞窗（e0278 档·FUN_6f6608c0）零交集零占号；CMD-EMIT3-W 既落档（af6fe828）零回改；MENU-BTNCOL-EV 续棒在飞船（menu-parity-ledger.md/EVIDENCE.md/e0246.md/tr-glue.md M 件＋e246g 四新件）零触碰零卷入；用户手开窗（sess_a436fd63 render/battle 行为域）盘面件零触碰；沿留「归某域窗」件（vt+0x458/0x42c 槽语义等）零自取。
- 共享档增量全自现读 HEAD blob 构造（BLOBFILE·显式 --base·提交前重 fetch·行尾守恒：e0333/台账/tr-battle 纯 LF·尾追加终止符完整断言内置）。

## 文件面
- docs/evidence/e0333.md（增补 CMD-BAR-EV14 节·尾追加）
- .zcode/plans/battle-parity-ledger.md（R527 节·尾追加）
- docs/tracks/tr-battle.md（前沿行 R527 置顶·R526 降前序·1:1 前插）
- evidence/parsers/probe_e0333_defsup_r527.py＋evidence/summaries/defsup-r527.txt（两新件）
- 本记录（新件）
- crates/ 零触碰；EVIDENCE.md/TRACKS.md 零触碰；工作件（生成器 gen_probe.py＋模板 probe_template.py）留 .local/battle-defsup-ev/ 不入仓。
## 收班追记（班中连环事故与两笔订正·2026-12-18 深夜）
- **首笔落库**＝9712122b（台账 R527 节＋tr-battle R527 前沿行＋e0333 EV14＋探针/摘要/任务记录六件·基 a9993ce5）。
- **双线分叉**＝DOTA-CMDBAR2-W（R528 窗）同内容两笔：21a2e25a（基 9712122b·共享档 blob 陈旧构造＝静默回滚我台账节＋前沿行）与 2f4128e4（基 a9993ce5·先时点·整体回滚 e0333 至旧 blob 且不含我三新件）＝现 HEAD 走线B（a9993ce5→2f4128e4→…）＝线A（9712122b/21a2e25a）脱链（其内容全被线B 超集吸收＝零丢失）。
- **订正笔一**＝b5c8685b＝台账 R527 节＋tr-battle R527 前沿行恢复（自 21a2e25a HEAD blob 构造·节序 526→527→528·前沿序 R528→R527→R526 复原）＝CAS-FAIL 一次（HEAD 前移 2f4128e4·零交集换基重试即绿）。
- **订正笔二**＝ce2fa029＝e0333 CMD-BAR-EV14 节恢复（复用首笔 blob 构造）＋探针/摘要/任务记录三新件自 9712122b blob 字节恒等重落（工作树件被并行窗清扫＝自 blob 回查重写）＝远端对齐（origin/main＝ce2fa029 实证）。
- **教训在档**＝BLOBFILE 陈旧基盲区新增三形＝同窗内容双线重复落笔形／共享档回滚波及他窗已落库新件形（基树不含＝整件缺席非增量回退）／工作树新件被并行窗清扫形（重落前自查 ls-files＋blob 回查）；高滚动期收班 push 后仍须核远端对齐＋HEAD blob 终读。
- **本窗验证读数不变**＝探针 49/49 双跑同哈希 b340a98e…872b＋同域回归四支 SAME＝订正笔全部零内容改动（字节恒等恢复）。

