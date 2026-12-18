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

## 第 209 轮续棒（2026-12-19·R208 沿留①②③闭合）
### 目标与号位
调度续棒令（R208 沿留①②③主面·④死码候选归他机·⑤⑥承原样）＝开工基点 HEAD=5cd23a09c（BATTLE-CARRY11-EV R546·battle 域零交集）＝fetch 后 origin 同值＝台账末节现读 R208 零占＝取 R209＝班中基点前移两笔 4e2ce5baa（MENU-RUNAWAY2-EV R487·menu 域）＋471112cac（BATTLE-CARRY11-EV 续棒 R547·battle 域）＝与本窗三共享档（e0300/worldrender 台账/tr-render）零交集逐笔核证（两提交 file list 直读＋三档两基 blob 恒等断言 SAME）＝blob 免重建·--base 换 471112cac 提交＝盘面他窗在途件（MENU-RUNAWAY2 两件 ??·后被其窗 R487 收走）零触碰零卷入。

### 证据 ID 与资源/REA 依赖
- 消费既档：e0300 增补七十一～七十四（SDBHOST 世系四棒）＋R160 SKIRT（721020 拆卸链体）＋R184 DLGHOST（727fd0）＋e0213 REALIZE（72f200）＋e0340（6d0090/6cb5e0 表查调用形）＋e0134（719230 行装载体＋6fe930 Q3 tile_dim）＋e0321（709f30 初始化表 56 项）＋e0298（7216e0/7213c0/746fd0）＋e0281（6cd2f0/701b70）＋e0212（6e90d0 伪码摘录）＋e0250g（1a7240）＋e0278 R542（771234 thunk）＝零重证。
- 零 REA job（全程零桥 capstone＋PE 直读·探针/侦察复用 probe_e0324 的 load_pe/va2off）；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 unicorn/执行台；零 crates 触碰。
- Game.dll sha256 动前实跑核对＝e04d1716…0c3a 一致（探针 S0 站同跑）。

### 查库先行与实现范围
- 查库先行＝R208 沿留②清单 31 址＋③清单 17 址两形（FUN_/0x）全库 grep＋own-body extent 形精查（libsearch.py·1514 档语料）＝**②反转 5 件引用即闭**（0x6f721020/0x6f727fd0/0x6f72f200/0x6f6d0090/0x6f719230＝跨域消费逃逸族·五域）＋**③反转 1 件**（0x6f73ede0＝w44g 摘要既档）＝实做 43 件（①1 SEQ＋②26 体＋③16 体）＋复钉 6 件。
- ①FUN_6f7326e0 own-body 全走查＝SEQ 165 条全转录＋四复钉（extent/整流锚 d5d83070…/census E8 恰 2/无缝分派块边界 0x6f73281c 前字节 75f25ec3）＋五 callee 站 join。
- ②26 体转录＝profile 带域五件（7073e0 711B/193 双 MetaDB 单例拆卸器全形＋709f30/709ec0/701b70/7020b0）＋703b90 色表带＋7078b0 654B/216＋7190a0＋770450＋装载域宿主带 14 件＋像装域三件（census 三通道零）＝extents/census/pins/body_sha 全机器读。
- ③16 体 callee＝bfd30/cb5e0（E8=16）/197830 5B/2 薄壳/f30c0/efab0/f3510/ebd30/75c320/75d630（E8=14）/754de0 554B/208/0d0960/0d08d0（各 E8=1 单 caller 闭环）/7216e0/7213c0 697B/199/746fd0/1a7240。
- 复钉六件＝在档读数零漂移（extent 端点/条数/体 sha 三对拍·73ede0 与 w44g 摘要 9f1578a5c09e3a86 前缀逐字节对拍）。
- 勘正候选四笔（机器读数为准·历史节原文不回改）：③e0340 6d0090 端点 −1 笔误＝真尾 0x6f6d01fc；④R206「0x6f6f719230」多前缀笔误＝真起点 0x6f719230（633B/213 恒等复钉）；⑤R208 R7d dw 双站语义闭合＝EH funclet 宿主对 6f8d2a80/6f912a80（尾跳 771234 thunk＋push 73e850 桶链原语为 EH 回调）；查库反转登记＝假阴性族五＋1 件。

### 验证结果（实际输出）
- 探针 `python -I evidence/parsers/probe_render_sdbhost8_ev.py`：**TOTAL 190 PASS 190 FAIL 0**（EXIT=0）＝首跑自检红零（builder 生成器侧四笔语法/参数修正＝R1 emit 拼接/TARGET_SET 双括号/漏 H1/rb 长度参数——均非期望值缺陷·期望值全为 recon_out.json 侦察读数直拷＝零手抄）。
- `--write` 双跑：均 190/190 EXIT=0，摘要 `evidence/summaries/render-sdbhost8-ev.txt` 29035B 纯 LF（CR=0·468 行）同件。
- `--check` 复跑：**CHECK: SAME**，摘要 sha256＝1913a570ce71b20c8fe15b837b35329665ac478143dd0ceee6cfda8f6f4a8ed0。
- 纯取证零码＝cargo 门不适用（EVIDENCE.md/TRACKS.md 索引 token 零触碰＝evidence_index_format 不适用）。
- **全量未跑（多窗口令）**。

### 账目（第 209 轮节）
- `docs/evidence/e0300.md`（增补七十五节·BLOBFILE 自 471112cac HEAD blob〔构造基 5cd23a09c 三档 blob 恒等零交集免重建〕纯 CRLF 形尾追加·CR 守恒断言内置·显式 --base）
- `.zcode/plans/worldrender-parity-ledger.md`（R209 节·blob 纯 LF·显式 --base）
- `docs/tracks/tr-render.md`（前沿 R209 置顶·R208 降次位·动态锚 1:1 前插）
- `evidence/parsers/probe_render_sdbhost8_ev.py`＋`evidence/summaries/render-sdbhost8-ev.txt` 两新件
- 本任务记录续笔
- crates/ 零触碰＝他窗在途件零触碰零卷入＝工作件留 `.local/render-sdbhost9-ev/`（recon/build/查库脚本＋跑批输出）不入仓。

### 未决项（沿留移交·第 210 轮起·按需域窗）
1. 6f6e90d0 伪码全形与机器转录差对面（e0212 摘录 vs 本刀 466B/134 全形）。
2. 6f335e90 menu 域宿主 814B/225 深走查；6f7078b0 654B/216 CImVector 域宿主深走查。
3. 7013e0/7026f0/6fe9d0 尾五连站余三 callee（e0300 既档站级·own-body 按需）；6d5300 dw 四场语义（e0340 域窗）。
4. 承原样：R208 沿留④⑤⑥＋R202②③⑤⑥⑦＋R194①③④/R192①③–⑦/R193②–④/R191②–⑤＋R190③–⑦＋E-0229＋R197 +0xb7＋R200 新增按需①④＝**R208 沿留①②③就此闭合**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：台账 R209 节「R208 沿留①②③就此闭合」句。

## 第 210 轮续棒（2026-12-19·R209 沿留①②③④闭合·本会话续棒 2/2 满＝末棒）
### 目标与号位
调度续棒令（R209 沿留①②③④主面·⑤6d5300 归 e0340 域窗不自取·承原样件不自取）＝开工基点 HEAD=7362903a（本会话 R209 落库点·fetch 后 origin 同值零前移）＝台账末节现读 R209 零占＝取 R210＝班中基点前移一笔 f4c790f82（BATTLE-CARRY11-EV 续棒·battle 域七件）＝与本窗三共享档零交集（三档两基 blob 恒等断言 SAME）＝blob 免重建·--base 换 f4c790f82＝盘面他窗在途件零触碰零卷入＝sentinel clean。

### 证据 ID 与资源/REA 依赖
- 消费既档：e0300 增补七十一～七十五（SDBHOST 世系五棒）＋e0212（6e90d0 伪码摘录＝差对面本刀闭合）＋E-0046（501/506 族/f0640）＋R207 C3 014d0（常量同址）＋R208 C16/C20/R21（c9f0/0d20d0 站 join）＋SKIRT23 D7（7026f0 caller）＋e0300 计时带（7026f0 三域）＋R208 第六域（6fbeda80）＝零重证。
- 零 REA job（全程零桥 capstone＋PE 直读）；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 unicorn/执行台；零 crates 触碰。
- Game.dll sha256 动前实跑核对＝e04d1716…0c3a 一致（探针 S0 站同跑）。

### 查库先行与实现范围
- 查库先行＝六址两形全库检索＋own-body extent 形精查＝**④反转 1 件**（0x6f7026f0＝e0300/SKIRT23 既档 55B/12 WEUTimer 带释放清零体·单名漏检族）＝②③两体 extent 本世系 R209 既钉（SEQ 零在档＝深走查空洞成立）＝①e0212 伪码摘录既档（差对面成立）＝实做三体 SEQ 全转录 575 条＋两新 callee＋复钉一件。
- ①FUN_6f6e90d0 伪码差对面＝SEQ 134 全转录＋五点对合（'Map.tga'@0x6fa56d74/'Preview.tga'@0x6fa56d7c／Ordinal_288＝jmp [0x6f94e720] IAT thunk＋绑定 0x80000120＝#288 机器闭环／501/506 族 join／缓冲界记法差 260 vs 0x218·0x114／少参伪影）＝**业务名定谳＝地图小预览纹理装载体**。
- ②FUN_6f335e90 深走查＝SEQ 225 全转录＋**队色/选圈纹理带装载器**（TeamColors/TeamGlow fmt '%s%02u'@0x6f98b200 双带重建倒环＋ColorIndex{Player,Ally,Creep,Enemy} 四键 0f02a380→0x6fbe62f0/f4/f8/fc＋SelectionCircle Color{Friend,Neutral,Enemy} 三键 0f02a260→0x6fbe61a4/a8/ac＋CImVector 临时释放臂 0x6fb7dfec tag·14 串址机器读）。
- ③FUN_6f7078b0 深走查＝SEQ 216 全转录＋**CImVector 图像重缩放合成执行体**六段全形（调色板展开 14a300→c9f0 站 0x6f707987→0d20d0 站 0x6f7079b2→6ef4e0 alpha 臂/6ef3a0 区域写臂→逐像素三通道插值 255.0f@0x6f956ab0/1.0f@0x6f950d8c＝R207 014d0 同址 join→14fbd0/14fb80 双提交臂）。
- ④尾五连站余 callee＝0x6f7013e0/0x6f6fe9d0 13B/4×2 惰建壳对（{0x6fbedb30/0x6fbeda80}·callee 6f6ef7e0/6f6ef750 零在档新登记沿留）＋复钉 0x6f7026f0 55B/12 零漂移＝**尾五连站五 callee 全部单 caller＝FUN_6f702650 既档聚合体机器对合＝五 callee 面全闭**。

### 验证结果（实际输出）
- 探针 `python -I evidence/parsers/probe_render_sdbhost10_ev.py`：**TOTAL 44 PASS 44 FAIL 0**（EXIT=0）＝首跑自检红零（builder 生成器侧修正五笔＝SMALLS/BODIES 解包/HEAD 模板 % 转义/rn int 化/叙述端点三笔对齐机器读数——均非期望值缺陷·期望值全为 recon2_out.json 直拷＝零手抄）。
- `--write` 双跑：均 44/44 EXIT=0，摘要 `evidence/summaries/render-sdbhost10-ev.txt` 35036B 纯 LF（CR=0）同件。
- `--check` 复跑：**CHECK: SAME**，摘要 sha256＝45f9d8e12840b4be34c26ae29bd56ed237e603e9450db6058173680600147239。
- 纯取证零码＝cargo 门不适用；**全量未跑（多窗口令）**。

### 账目（第 210 轮节）
- `docs/evidence/e0300.md`（增补七十六节·BLOBFILE 自 f4c790f82 HEAD blob〔构造基 7362903a 三档 blob 恒等零交集免重建〕纯 CRLF 形尾追加·CR 守恒断言内置·显式 --base）
- `.zcode/plans/worldrender-parity-ledger.md`（R210 节·blob 纯 LF·显式 --base）
- `docs/tracks/tr-render.md`（前沿 R210 置顶·R209 降次位·动态锚 1:1 前插）
- `evidence/parsers/probe_render_sdbhost10_ev.py`＋`evidence/summaries/render-sdbhost10-ev.txt` 两新件
- 本任务记录续笔
- crates/ 零触碰＝他窗在途件零触碰零卷入＝工作件留 `.local/render-sdbhost10-ev/` 不入仓。

### 未决项（沿留移交·第 211 轮起·按需域窗）
1. B2 三组带出参域语义（0x6fbe6180/98/618c 三带消费方＝menu 域窗）。
2. B3 八 callee own-body（3ae8f0/14a300/14b180/6ef4e0/6ef3a0/14d570/14fbd0/14fb80·查库后按需）；D1/D2 callee 6f6ef7e0/6f6ef750 own-body；B1 callee 6f6ef6b0/6f6ee3d0 own-body。
3. 承原样：R209 沿留⑤＋R208 沿留④⑤⑥＋R202②③⑤⑥⑦＋R194①③④/R192①③–⑦/R193②–④/R191②–⑤＋R190③–⑦＋E-0229＋R197 +0xb7＋R200 新增按需①④＝**R209 沿留①②③④就此闭合**·本刀落库即收班不自任接续〔落库即补位制·末棒＝调度换新窗〕＝调度检索锚：台账 R210 节「R209 沿留①②③④就此闭合」句。
