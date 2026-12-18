# 任务记录：RENDER-SDBHOST8-EV（render worldrender 线·2026-12-19）

## 世系与形态（死窗接替消化窗）
- **前身窗＝RENDER-SDBHOST7-EV（sess_5496c536）判死**：updatedAt 停滞逾 75 分（19:00Z 后零活动）＋产出未落库（git log 零命中）＝判死三证齐；其任务记录全文收编进本记录（下文「实现范围／未决项／验证结果」主体即其稿，逐节保留原读数），本窗为消化核验＋共享档落库层。
- **留盘三件处置**＝①`evidence/parsers/probe_render_sdbhost7_ev.py`＋②`evidence/summaries/render-sdbhost7-ev.txt` 按死窗留盘件消化规程收编落库（**件名沿用死窗件名＝件名口径注记**，台账 R208 节头同注记）；③其任务记录 `.zcode/plans/render-sdbhost7-ev-20261219.md` 内容并入本记录后原件删除（世系见本节）。

## 目标
消化前身窗完成稿并落库：worldrender 台账 R207 节沿留移交①②③（纯取证零码窗·SDBHOST 世系接替）：①三大体余段 SEQ（c6540/fe390/014d0·另批成段）②零在档 callee own-body 26 件清单③全局域余量业务名与写方（五单例＋0x6fbedaa8 带＋CImVector 带＋0x6fbed44c profile 带）。④死码候选七件运行期判别归他机不自取；⑤E-0134 域窗复核余力按需（承原样）。

## 消化核验三件（接替窗实跑·全过）
1. **探针 --check 复跑**＝`python -I evidence/parsers/probe_render_sdbhost7_ev.py --check` → **TOTAL 145 PASS 145 FAIL 0、CHECK: SAME、EXIT=0**（探针自带 Game.dll sha256 自检站 S0 同跑过）。
2. **摘要哈希全等**＝盘面 `render-sdbhost7-ev.txt` sha256＝b482e07659b11fa33679927b9964be7fe6f2b9ec4a6dc191d18bd78ce7074f87（56301B·CR=0 纯 LF）＝与前身窗记录所载哈希逐字节全等。
3. **与台账面零冲突**＝勘正候选八笔全为「机器读数为准·历史节原文不回改」候选形；R207 沿留①②③面的既有登记（extent/宿主面）零回改，仅余段 SEQ 兑现与称谓精化按先例落增补节。

## 对账与号位
- 开工 fetch：TLS 瞬态一次，until 换路重试成功；接替窗开工基点 HEAD=64cbbdda7（origin/main 同值零前移；blob 构造与提交均钉此基，构造后重 fetch 复核零漂移）。
- 前身窗班中基点前移两笔＝645185ace（TESTVEC-SYNC-W 轮 91·audio 域五件）＋64cbbdda7（MENU-RUNAWAY-EV R486·menu 域五件）＝与其五件（e0300.md/worldrender 台账/tr-render/探针/摘要）零交集〔前身窗记录已核证，本窗复核成立〕。
- 台账末节现读＝R207（2633–2638 行）零占＝取 R208（前身窗记录自记 R208 零落库＝节号随稿收编无撞）；tr-render 前沿行现读＝R207 行现文（1:1 动态锚前插）。
- 避让清单核对：MENU-RUNAWAY2-EV（glue）/BATTLE-CARRY11-EV（battle）同批并行窗现跑，本窗六件与其文件面零触碰；SEAM-DEV（ff7c6420）与 Codex 窗文件零触碰；盘面其余归属不明改动零（git status 现读＝仅前身窗三件）。

## 证据 ID 与资源/REA 依赖（承前身窗稿）
- 消费既档：E-0300 增补七十一/七十二/七十三（R205/R206/R207 三棒·SDBHOST 世系）、E-0134（704ee0 18 条随机原语/704e90 thunk join）、E-0278 R542（f771234 已消费剔除）、E-0264（profile 带转发壳/域）、E-0259/E-0323（雾旗）、E-0298（分块/显示模式/三缓冲）、E-0333（像素缓冲族）、E-0046（TGA/BLP 装载器·PDB 锚）、E-0281（键查族）、E-0250（CPathingFootprint）、E-0321（WorldEditArt 双基域）、R201 既档（6f719180）。
- 零 REA job（全程零桥 capstone＋PE 直读·探针复用 probe_e0324_doodad_audio_static 的 load_pe/va2off）；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 unicorn/执行台；零 crates 触碰。
- Game.dll sha256 动前实跑核对（本窗复核）＝e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（testdata\WarcraftIIIFrozenThrone\）一致。

## 实现范围（取证面·承前身窗稿）
- ①三大体余段 SEQ＝c6540 [0x6f6c6622,0x6f6c6862) 149 条／fe390 [0x6f6fe4d4,0x6f6fe6cb) 165 条／014d0 [0x6f701544,0x6f701608) 59 条＝三体拆段全 SEQ 闭（65+149/97+165/36+59＝214/262/95 全形）。
- ②零在档 callee own-body 25 体转录（extents/counts/census/pins/宿主表全机器读；0f771234 已消费剔除）＋FUN_6f7326e0 own-body 473B/165 新登记沿留（32820＝体内无缝分派块勘正）。
- ③全域域余量＝五单例＋0x6fbedaa8 带＋CImVector 对＋**0x6fbeda80 第六域新发现（图像装载缓存名域）**＋0x6fbed44c profile 带＝dw census＋dw_host 指令区间包含归类＋COL→RTTI 业务名走查＋关键写方站（6f7073e0/6f709ec0/6f709f30/6f703b90/0x6f94c630 静态种子站）。
- 勘正候选八笔（机器读数为准·历史节原文不回改·详情见 e0300.md 增补七十四）：①c6540 余段起点重同步（0x6f6c6620→0x6f6c6622）②fe390 余段起点重同步（0x6f6fe4d0→0x6f6fe4d4）③0f771234 已消费剔除④c9f0 非 gcd＝粒度对齐 SetCount⑤0d0af0 非「链表 init」＝4×4 单位矩阵初值化⑥32820 宿主面＝FUN_6f7326e0 体内无缝分派块⑦「.rdata 指针带」节表归属＝0x6f94xxxx ∈ .text⑧CImVector 带称谓精化＝两枚结构体对＋'.?AVCImVector@NTempest@@' RTTI 坐实。

## 未决项（沿留移交·第 209 轮起·按需域窗·承前身窗稿＋摘要 [J] 节）
1. FUN_6f7326e0 own-body 全走查（473B/165 真界已钉·SEQ 沿留）。
2. 零在档宿主/新 callee own-body＝6f7073e0 双 MetaDB 拆卸器/6f709f30+6f709ec0+6f701b70+6f7020b0 profile 带域/6f703b90 色表带域/6f7078b0 CImVector 域/6f7190a0+6f719230 三基带读者域/装载域宿主带（6f721020/6f727fd0/6f770450/6f335e90/6f707b40/6f7082b0/6f72ef80/6f72f200/6f7554f0/6f6e90d0/6f6edc20/6f6edd30/6f6ede80/6f6e9510/6f6ecf00/6f6fe930/6f6d0090/6f6d5300/6f6ddd80/6f6cd2f0/6f6961c0）＋6f8d2a80/6f912a80 push imm32 引用域宿主。
3. 新 callee own-body＝0f6bfd30 MetaDB 装载器/0f6cb5e0 键真查器/0f197830/0f6f30c0/0f6efab0/0f6f3510/0f6ebd30/0f75c320/0f75d630/0f754de0/0f1a7240/0f0d0960/0f0d08d0/0f7216e0/0f7213c0/0f746fd0/0f73ede0（多数有 e-ID 语义 join）。
4. 0x6fbeda80 静态种子节点 0x6fa56f98 语义（[0x6fa56f98]=0x6f6ef870 函数指针形）。
5. 死码候选七件运行期判别归他机（承原样）；E-0134 域窗复核两记法（承原样）；R207 沿留④⑤＋R202②③⑤⑥⑦＋R194①③④/R192①③–⑦/R193②–④/R191②–⑤＋R190③–⑦＋E-0229＋R197 +0xb7＋R200 新增按需①④承原样。

## 验证结果（实际输出）
- **消化核验（接替窗实跑）**＝探针 --check 复跑 145/145 PASS、CHECK: SAME、摘要哈希 b482e076…f87 全等（三件全过，详见上文）。
- **前身窗验证记录（承其稿）**＝探针直跑 TOTAL 145 PASS 145 FAIL 0（EXIT=0）；--write 双跑均 145/145，摘要 56301B 纯 LF（CR=0）同件；自检红两轮全自身面修正（R22 pins 站址手抄笔误 0x6f0d6ddd→0x6f0d6dde；R7d census 通道误读＝dw 双站 0x6f8d2a87/0x6f912a87 实为 push imm32 地址引用站〔ctx `68 50 e8 73 6f` 机器读·非 E9〕）。
- 纯取证零码＝cargo 门不适用（EVIDENCE.md/TRACKS.md 索引 token 零触碰＝evidence_index_format 不适用）。
- **全量未跑（多窗口令）**。

## 账目
- `docs/evidence/e0300.md`（增补七十四节·BLOBFILE 自 64cbbdda7 HEAD blob 纯 CRLF 形尾追加·CR 守恒断言内置·显式 --base）
- `.zcode/plans/worldrender-parity-ledger.md`（R208 节·blob 纯 LF 尾追加·显式 --base）
- `docs/tracks/tr-render.md`（前沿 R208 置顶·R207 降次位·动态锚 1:1 前插·blob 纯 LF）
- `evidence/parsers/probe_render_sdbhost7_ev.py`＋`evidence/summaries/render-sdbhost7-ev.txt`（前身窗留盘件收编·件名沿用）
- 本任务记录新件（前身窗记录原件删除＝收编注记）
- crates/ 零触碰＝他窗在途件零触碰零卷入＝工作件留 `.local/render-sdbhost8-ev/`（blob 构造件＋build_blobs.py）不入仓。
