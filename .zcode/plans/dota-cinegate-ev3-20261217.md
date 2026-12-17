# DOTA-CINEGATE-EV3 任务记录（2026-12-17·battle 台账 R474·续棒取证窗＝R472 沿留①②③闭合）

## 目标

续棒令（深夜拆小批）：R472 沿留按需件自判挑 1–2 件——自判＝**①FUN_6f3afbb0 own-body＋③FUN_6f057790 杀柄体＋②SetText 内业顺带**。零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读。

## 查库（空洞/销案判定）

- ①FUN_6f3afbb0 own-body 未档（e0209 L206 臂面「绑帧直调(this+0x1b4,0,0)（27B）」既档）＝空洞成立。
- ③FUN_6f057790 语境既档（e0162「拆除 FUN_6f7c0420=FUN_6f057790 杀柄+tag 复位」＋e0279「杀柄」）＝own-body extent 未档＝小空洞。
- ②FUN_6f1206e2＝**Storm!Ordinal_506 strlen thunk 既档（e0333）＝销案面**；FUN_6f0a94b0 own-body 未档＝小空洞；6f0aa19e 置空支＝SetText 体内分支（R472 own-body 已含起点）＝支级内容未转录。
- **既有普查勘正候选**：e0340 L55 记 FUN_6f7c0420「E8/E9 入站 71 站」vs R472 套件钉值 62+10=72＝差 1。

## 取证范围（零桥探针四段）

1. **E1 FUN_6f3afbb0 own-body** [0x6f3afbb0,0x6f3afc61) 177B/62 条 ret 0xc·cookie 0x6fb6a774＝[+0x1a8] 槽门→FRAME_FETCH（FUN_6f0a3300——cmdbar_bind 常量同源 join）→FUN_6f3a78d0 内业（沿留）；caller 谱＝E8 恰 2 {0x6f39f8c0（R472 evt1 臂）/0x6f3b34b9∈FUN_6f3b3370 SetCineScene 分派体（R471 containment）}/E9/imm32 零＝两站全落过场域。
2. **E2 FUN_6f057790 own-body** [0x6f057790,0x6f057816) 134B/53 条 ret＝FUN_6f04efb0 柄查→and edi,7→0x6fbb8820/0x6fbb8888（E-0129 sink 桶既档）→FUN_6f157840＋清环＝CEventTimer 杀柄原语；caller E8 恰 33/E9 零。
3. **E3 SetText 内业**：6f1206e2=Ordinal_506 strlen thunk **销案**（`ff 25` IAT 形字节复钉）；FUN_6f0a94b0 [0x6f0a94b0,0x6f0a9556) 166B/46 条 ret 4（0x100 缓冲分配→arg 门→FUN_6f1205ce 释放→[+0x1e8]=0）；置空支 0x6f0aa19e 起 26 条（push 1→6f0a94b0＋三标志 [+0x22c]/[+0x230]/[+0x224]=1〔c7 86 10B 形〕＋FUN_6f0a9440 沿留）。
4. **E4 入站复验**：FUN_6f7c0420＝E8 62＋E9 10＝**合计 72**（e0340 记 71＝勘正候选登记）。

## 定谳

①CinematicPanel@1 臂 callee own-body extent 补钉（caller 两站全落过场域）＝R472 沿留①闭合；②CEventTimer 杀柄原语定谳＝R472 沿留③闭合；③SetText 内业 extent 补钉＋置空支支级闭合（6f1206e2 销案）＝R472 沿留②闭合；④e0340 71→72 勘正候选登记。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_e0328_cinegate_ev3.py`：**36 PASS / 0 FAIL**。
- `--write` 双跑同哈希 sha256 `ea34e380f6012b2feca12abf71d03bf1e15343929cdd799be9669bd9cebdb479`（摘要 857B 纯 LF）；`--check` PASS 36 FAIL 0。
- 自检红六轮全自身面：capstone `ret` 尾空格；生成器解包 `d` 变量名；**逐索引 eq 循环坑**（多轮索引错位后全改 contains 断言免疫索引——本窗最重要配方）；摘要 `cnt` 变量残留；尾核句号差。机器读数为准钉值零改动。
- 纯取证零 crates（cargo 门不适用）；全量不适用。

## 对账与取号

- 初 fetch 后台账末节现读 R472＝初取 R473；班中重 fetch OS-PKT-UPSTREAM-EV 先落库占 R473（69fc8c13＝R469 沿留① os_pkt 上游定义面·e0313 域与本窗 e0328 零交集）＝**撞号让号改取 R474**（全量改号回放·台账末节现读 R473）。
- crates/ 零触碰；e0333.md 零触碰；他窗在途件零触碰；共享档增量走 HEAD blob 真身构造（BLOBFILE·显式 --base·提交前重 fetch）。

## 账目

docs/evidence/e0328.md（增补三节·盘面 w/lf 直追加）＋battle 台账 R473 节＋docs/tracks/tr-battle.md（前沿行 R473 置顶）＋evidence/parsers/probe_e0328_cinegate_ev3.py＋evidence/summaries/e0328-cinegate-ev3.txt＋本记录新件＝EVIDENCE.md/TRACKS.md 索引 token 零触碰＝工作件留 .local/dota-cinegate-ev3/ 不入仓。
