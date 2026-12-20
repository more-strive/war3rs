# RENDER-LOCKDEEP3-EV 任务记录（render 台账 R253·纯取证零码·本会话续棒二末次·2026-12-20）

## 目标
R252 节沿留移交②③兑现（Os 对象池读方域谱）：
②0x6fbdac30 事件池/0x6fbdcc30 偏移表/0x6fbe0c30 容量三元组读方域谱；③[0x6fb684cc] worker 上限读方谱。
不取（承原样）：沿留①（余件）④⑤⑥（域窗/承原样）⑦（运行期他机）。

## 查库结论（认领归属·如实登记）
**②③读方主面既档＝引用即闭**：R244 q2lease 摘要已钉 lock_enter_L2 0x6f158610 与转发体 0x6f1584e0（[0x6fb684cc] 自旋重试计→耗尽 WaitForSingleObject）；R245 q2lease2 摘要已钉槽位获取体 0x6f1579b0 与慢路径修复体 0x6f158000（[0x6fbe0c40] dec/xadd＋[0x6fbe0c30] inc 取 seq&0x7ff＋[0x6fbdcc30] xchg 等待槽 0=得＋自旋 [0x6fb684cc]）；R252 惰建写方 0x6f1580a0。本轮口径＝**25 站域谱机读普查＋逐站归容＋既档 join 复钉＋余量新宿主定谳（非新发现语义）**。

## 实现范围（取证产出）
1. **②读方域谱 25 站全归容**：0x6fbdac30 2 站／0x6fbdcc30 4 站／0x6fbe0c30 5 站／0x6fbe0c38 3 站／0x6fbe0c40 4 站／0x6fb684cc 7 站；归容器＝最近 cc 墙候选＋span 宣称拒绝假墙候选＋站所在指令字面引用 target 双闸；22 站机读＋2 站 R244 正向 containment join（0x6f1584f1/0x6f158532∈0x6f1584e0，线性归容器 imm 嵌 0xCC 假墙未中如实登记）；新宿主仅池拆卸体一件，余全 R244/R245/R252 既档 join 零漂移。
2. **②-新 池拆卸体 0x6f157cd0**（128B/39 ret_true_pad 全 SEQ）＝CloseHandle [0x6f94e15c]×1024 清事件池＋等待槽表/三容量阵清零（0x2000 步进 10 槽）＋尾 call 0x6f174cf0；caller E8 恰 1 站 0x6f1581d2∈0x6f1581c0 计数弹出体（36B/8 全 SEQ＝e0328『dec→0→FUN_6f157cd0』既档逐位 join）＝**池生命周期对称闭环 {计数 0→1→0x6f1580a0 惰建｜计数→0→0x6f1581c0→0x6f157cd0 拆卸}**。
3. **联发现闭链 0x6f174cf0**（17B/6 ret_cc15）＝**[0x6fbe3a2c] 模块槽 FreeLibrary 门**（读→je 空槽→FreeLibrary [0x6f94e164]）＝与 0x6f174d10 LoadLibraryA 装载门成对＝TryEnterCriticalSection 动态分发域三件全钉（装载/分发垫/卸载）＝**R250 沿留④收窄二（拆装对全钉·运行期值承原样）**；caller E8 恰 1 站 0x6f157d44∈0x6f157cd0。
4. **③/勘正候选**：[0x6fb684cc] 读方域＝自旋重试计上限（R244 既档语义·写方唯惰建体 {1,2500}）；勘正候选注记＝R244『0x6f158784 32B 小体』落线性体 0x6f158710 [0x6f158710,+148) span 内＝0x6f158784 或为 jcc 直跳进入入口（线性吞并形）＝归域窗裁定零代修；四既档宿主 extent 复钉零漂移（103/157/185/165B）。

## 未决项（沿留移交 R254 起）
①0x6f158784 双入口裁定（勘正候选归域窗）②0x6f158710 体逐支读法（shape 带界）③四既档宿主 callee 谱余件④'Engine %x' 真宿主逐支（EvtSched 域窗）⑤⑥承原样⑦运行期件（池生命周期时序·[0x6fbe3a28]/[0x6fbe3a2c] 实际值·他机）。

## 验证结果（实际输出）
- 探针 evidence/parsers/probe_render_lockdeep3_ev.py **128/128 SELF-CHECK ALL PASS**；--write 双跑＋--check 复跑同哈希 sha256 **0b7c66d958ca57883e44a0053b64250fc56e24f413c5bc7ae5fb444703d8fb3e**（摘要 render-lockdeep3-ev.txt 7036B 纯 LF·探针 sha256 f15b98047ed399b84843216b35eebe35f7b37f2b147403f0bb36d913a8c8b811 28548B）。PIN=builder .local/lockdeep3-ev-r253/{recon4·4b·4c·gen_probe3} 机械读数注入零手抄；生成期自检红四笔全检查侧（off_of 谓词全等形／w80a0 站偏移 disp 字节误当指令起点改通用 span 包含＋操作数字面引用双闸／shape_seq 终止 va 未推进 nxt／ax 助手随模板替换裁掉补回），机器读数为准零 PIN 值改动。
- evidence_index_format（E-0291 行触及·受保护 swap 跑法·恢复 IDENTICAL）：**6 passed 0 failed**（EXIT=0）。
- 四档 blob 构造断言全绿（CR 守恒／恰一行差／cell 152→157·锁面四五合并＋尾 token／前沿行未触区恒等／注记二十七零占用）。
- 全量未跑〔多窗口令〕。

## 对账与世系
- 开工 fetch HEAD==origin/main==a4d19ba7e；班中基点前移一笔 {bd954bc96＝BATTLE-SLOT5DEEP-EV battle R593·与本面零行为交集}＝四 blob 换新基重建＋索引测试复跑。
- 台账末节现读第252轮＝取 R253（零占用）；注记二十七零命中（全档最大二十六·AUDIO-JASSCLR 轮 96 未落库＝先落库保号）；件名谱 lockdeep3 零占用。
- 前身＝本会话 RENDER-LOCKDEEP2-EV R252 已落库 a4d19ba7e 收班（idle 非判死·同会话续棒）。
- 盘面他窗在途件（sdbhost20 两 M／audio-hitcc M／q2sub ??／audio-regchain2 ??＝AUDIO-JASSCLR 在跑／battle-abilact ??＝BATTLE-ABILACT 在跑）零触碰零卷入。
- e0291.md 同档异列（AUDIO 声域节与本窗租约锁面节）：BLOBFILE 显式 --base＝bd954bc96·落库前重 fetch。

## 账目
docs/evidence/e0291.md（注记二十七·BLOBFILE 等号形）＋.zcode/plans/worldrender-parity-ledger.md（R253 节·同款）＋docs/tracks/tr-render.md（前沿 R253 置顶 1:1 前插·同款）＋docs/EVIDENCE.md（E-0291 行增补列段合并「锁面纵深四五（R251/252）」＋尾 token「；锁面纵深六（R253）」＝格 152→157≤160·BLOBFILE 等号形）＋evidence/parsers/probe_render_lockdeep3_ev.py＋evidence/summaries/render-lockdeep3-ev.txt（两新件·PATH=blobfile 等号形）＋本任务记录（工作树形）。工作件留 .local/lockdeep3-ev-r253/ 不入仓。crates/ 零触碰。
