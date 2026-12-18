# 任务记录：RENDER-SDB2-EV（render worldrender 台账 R198·纯取证零码）

- **窗口身份**：war3rs 仓库（D:\code\GameCode\war3rs，分支 main）render 线取证窗，轮询调度派出，模型 GLM-5.3-Flash。本窗＝ZCode 派工体系窗。世系：SIFLD/D40TWINS/SDBTAIL 前窗均满棒收班退休，本窗新窗接续其沿留余面＝非死窗接替，无在途稿。
- **开工基点**：HEAD=8eeb82d4（BATTLE-GTLNOTE-W R536·fetch 后零前移·origin/main 同步一致）。

## 目标

任务书面路由＝worldrender 台账 R196 节沿留移交自第二未闭件起现读顺延（沿留①已被 RENDER-SDBTAIL-EV R197 消费）。现读定谳：R196 沿留②＝e0302 桶表域窗、③＝写方域窗（域让不自取），**④＝R194 沿留⑤「三处同族姊妹体（查重/分配/登记变体·按需）」＝第一未闭非域让件＝本窗面**。R196 沿留未尽，不落 R195 节。

## 证据 ID 与资源/REA 依赖

- **E-0300**（docs/evidence/e0300.md）：增补六十（R194＝主体三体 FUN_6f6de9d0/FUN_6f6dc320/FUN_6f6dcae0 own-body·容器域 {+0x24 掩码,+0x1c 桶表}·桶 stride 0xc·Storm!590/509/403/507 thunk 表·工厂 G 站序）、增补六十二（R196＝粒度解析「孪生对」6f6c6b50/6f6c6b90）、增补六十三（R197＝FUN_6f6c0970 搬移构造体·邻体 0x6f6c0a80 候选注记）。
- **R190 既档**（e0300.md 增补五十七一带）：FUN_6f6caa50 变体拼名行定位链·0x6fa52bb0="%s_%d"·FUN_6f6deb20 站级点名（体级不转录）。
- **storm590-hostsweep 摘要**：0x6f6cb7e0 host AGREE 行（0x6f6cb89a）。
- **w44 contract2 带摘要**（evidence/summaries/e0300-w44-contract2-bands.txt）：FUN_6f6dcc90 注册表登记既档 join。
- **源数据**：真字节 Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（动前实跑一致）。零 REA job（零桥 capstone＋PE 直读·复用 probe_e0324_doodad_audio_static 的 load_pe/va2off）。

## 查库先行（空洞成立）

0x6f6dea40 族／0x6f6dc370／0x6f6dcb40 与 FUN_ 三形全库检索（docs/＋evidence/summaries/＋crates/）：仅 R194 增补六十站级邻体注记（「同族姊妹不转录」）＋R190 增补 6f6deb20 站级点名在档，own-body 体级零在档＝空洞成立。crates/ 零引用。

## 定谳面（落 docs/evidence/e0300.md 增补六十四）

1. **查重族三体 own-body**：
   - FUN_6f6dea50 [0x6f6dea50,0x6f6dea9d) 77B/36 双出口 ret 8＝哈希直传·int 键值查重变体（体内零 call·[节点+0x14]==*键值指针 解引用比对·步进 [桶0+节点+4] 偏移寻址既档形）。77B 体序列 .text 恰 **17 字节恒等实例**（0x6f02..0x6f75 分布）＝16/17 零引用死码候选（本实例在内；活 1＝0x6f0352a0←0x6f02fc98）。
   - FUN_6f6deaa0 [0x6f6deaa0,0x6f6deb12) 114B/50 三出口 ret 4＝哈希+strcmp 变体（FUN_6f12070c·0x7fffffff cap）。.text 唯一。caller 恰 1 站 0x6f6cb82a→宿主 FUN_6f6cb7e0 [0x6f6cb7e0,0x6f6cb90d) 301B（storm590-hostsweep 既档 AGREE·同宿主 0x6f6cb8ac 调桶插入 0x6f6d5040＝get-or-create 形）。
   - FUN_6f6deb20 [0x6f6deb20,0x6f6deb92) 114B/50＝**主体 6f6de9d0 指令级归一孪生**（mnemonic/size 序列恒等·字节差恰 4B 全落两 call rel32 站址伪差·真差 0）。caller 恰 2 站 {0x6f6caaa9→FUN_6f6caa50 203B〔R190 既档链·"%s_%d"·站区间包含核验补立〕／0x6f6cab6a→FUN_6f6cab20 181B〔新·"INDEX_%04d" 0x6fa52bb8 新读〕}＝两宿主同形 get-or-create（各调 0x6f6dcc90 既档注册表登记）·站语境 pins＝**命中取 [节点+0x18] 载荷**（桶节点布局 {+0 哈希,+4 链域,+0x14 键域,+0x18 载荷} 族协议补形）。
2. **勘正一笔**＝R194「邻体 0x6f6dea40」实为主体 ret 4 imm16 场字节（c2 04 00 @0x6f6dea3f）·真身序言 0x6f6dea50（+0x10·勘正候选归 R194 归属窗·历史节原文不回改）。
3. **FUN_6f6dc370 [0x6f6dc370,0x6f6dc3b3) 67B/32 stride 0x64 分配变体**＝与主体 6f6dc320 mnemonic/size 序列恒等·字节差恰 4B＝真差恰 3 {stride 0x32→0x64＋gran 6f6c6b90→6f6c6bd0＋grow 6f6dfd10→0x6f6dfdb0}·三通道零＝死码候选。
4. **FUN_6f6dcb40 [0x6f6dcb40,0x6f6dcb62) 34B/15 纯插入登记变体**＝栈参形非 thiscall (哈希,键值指针,参A,参B) ret 0x10·桶插入 0x6f6d4fa0 独立三参形→[节点]=哈希·[节点+0x14]=*键值指针＝零哈希零释放零串复制（int 键域·与 A1 成对）·三通道零＝死码候选（桶插入 callee 活·他站 0x6f6d1782 直调）。
5. **三族 caller 谱**＝分配族 12 实例（步长谱 {0x32,0x64×2,8,0x41,0x16c,0x25c,0x150,0x1a0,0x144,0x6c,0x108}）活 4 死 8／登记族 15 实例（{83B/94B} 对×桶实例＋最小体）活 2 死 13／桶插入 callee 族 8 实例逐对复验＝每容器一套 桶插入→登记→查重 闭环（桶插入 own-body 归 e0302 域窗）。
6. **粒度解析族补钉**＝57B 体 .text 恰 **83 实例**（字节恒等·全二进制分布）＝R196「孪生对 6f6c6b50/6f6c6b90」读法扩认（历史节不回改）。

## 实现范围

纯取证零码：探针 `evidence/parsers/probe_render_sdb2_ev.py`＋摘要 `evidence/summaries/render-sdb2-ev.txt` 两新件＋e0300.md 增补六十四节＋台账 R198 节＋tr-render.md 前沿行（第 198 轮置顶·R197 降前序）＋本任务记录。crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰；他窗在途件（MENU-KEYNAME-EV ?? 留盘件、battle 线共享档 M 件伪影）零触碰零卷入。工作件留 .local/render-sdb2-ev/（explore*.py/build_blobs.py/三 blob 件）不入仓。

## 未决项（沿留移交·第 199 轮起）

②R194 沿留①FUN_6f6d4f00＋惰建/rehash/vt+4 节点形（e0302 桶表域窗承原样·本刀桶插入族 caller 谱为其补面）③R194 沿留④条目记录 {+0xb8 来源}/{+0xcc..+0xf8 尾块}写方（写方域窗承原样）⑤R192 沿留①③–⑦承原样⑥R193 节沿留②–④承原样⑦R191 沿留②–⑤＋R190 沿留③–⑦（6f6deb20 半本刀闭合·FUN_6f6caa50 own-body 仍沿留）＋E-0229 承原样＋R197 新增按需 +0xb7 承原样＝新增按需＝①A 族界外三件 own-body（0x6f6deba0/0x6f6dec00 95B 间接比对对＋0x6f6dec60 266B/0x6f6ded70 309B 多串比对体）②宿主 own-body（FUN_6f6cab20 181B INDEX_ 行定位候选＋FUN_6f6caa50 203B 承转）③分配族活例宿主归属（0x6f6e8487/0x6f6e8639/0x6f6d8119·0x25c/0x1a0/0x144 记录类型语义）④A2 宿主 FUN_6f6cb7e0 own-body。

## 验证结果（实际输出）

- `python -I evidence/parsers/probe_render_sdb2_ev.py`：**TOTAL 31  PASS 31  FAIL 0**（一次钉成零自检红；SEQ 五段 183 条 capstone 机器解码零手抄·关键站钉值 90+ 笔断言）。
- `--write` 双跑＋`--check` 复跑：同哈希 sha256 `50d116979ebd11b1606b71c97d3a1a417716f6c52979719d2e574e90d9717385`（摘要 22213B 纯 LF）。
- 同域回归 --check：probe_render_sifld2_ev（23248ca4…）／probe_render_sdbtail_ev（01a8c545…）／probe_render_sifld_ev（12902bfa…）／probe_render_sifld3_ev（f0994e70…）四支全 SAME＝零污染（哈希与台账 R192/R194/R196/R197 记载一致）。
- 纯取证零码＝cargo 门不适用；**全量未跑（多窗口令）**。

## 收班

落库后收班不自任接续〔落库即补位制〕。提交后核对远端、git status 复核无本窗残留。

## 续棒 1/2（2026-12-18 晚·调度续棒令·台账 R199）

- **面路由**＝R198 节沿留「新增按需」①＝A 族界外三件 own-body（0x6f6deba0/0x6f6dec00 95B 分发对＋0x6f6dec60 粗分类体＋0x6f6ded70 细分类体）。开工基点 HEAD=fd342e37（MENU-DLGBTN-EV R475）·台账末节现读 R198＝取 R199＝班中撞号让号（原取 R199 被 RENDER-SDBHOST-EV 先落库 9293d9a5 保号＝其接 R198 沿留②宿主 own-body·与本窗面①互列避雷零交集·本窗改取 R200）＋基点前移 fd342e37→9293d9a5 三笔（SDBHOST R199／MENU-SCRIPTDLG R476／BATTLE-FLAG1 R540）＝查库空洞成立（四地址仅 R198 沿留自引在档）。
- **定谳面（e0300.md 增补六十六）**＝95B 分发对（vt slot5 [eax+0x14] 间接虚调取名 kind {1,3}→旗分流 E3/E4＋cookie 尾 0x6f771125 e0099 既档·无缝邻接单 cc 界·真差恰 1＝kind 实参·双死码候选）＋粗分类体 266B/87（11 比对块·playable 四族原 id·余 7·未中 −1）＋细分类体 309B/104（null→7·id 表与 E-0250 增补二十七既档 race 表十名全等机械断言·unknown 编码分叉注记·未中 0）＝11 串表机器读（human/orc/undead/nightelf/demon/creeps/critters/other/commoner/naga/unknown＝种族名族）＝95B 分发模板族 4 实例谱 {kind 1/3/0xd/0x22}（E1/E2 死·F1=0x6f6c5710 kind0xd 死码链·F2=0x6f6e6930 kind0x22 活经 IsOther←0x6f6c7 带两站）＋27B 谓词层 {IsCreeps/IsCritters 死·IsOther 活}＝模板实例死活并存第五批＋措辞精化 FUN_6f12070c=SStrCmpI（R320 D7 既档正名·R198「strcmp thunk」精化候选·历史节不回改）。
- **证据 ID 与依赖**＝E-0300 增补六十五（本刀新钉）＋既档 join＝E-0250 增补二十七（WSIM-EV31' R320·race 表 0x6fb69fb8＋FUN_6f668de0 null→7 表驱动分类器＋SStrCmpI 正名）＋e0340 UpgradeData 带＋e0099 cookie 尾＋R198 增补六十四（A 族三变体/桶节点布局）＋R194 增补六十（Storm!509/590 thunk 表）。零 REA job·Game.dll sha256 动前实跑一致。
- **验证结果（实际输出）**＝probe_render_sdb2b_ev.py **28/28 PASS**（自检红四笔全自身面修正：je 推导元组错位／idmap bytes-str 键型／tail 块 id 未归并／E1↔E2 差集手算漏第二支 cookie 尾 rel32——机器读数为准）＝--write 双跑＋--check 同哈希 `cad3089cb229ff5d4b6b9e72b767963cf04969cc5fd3cef14eb8c8dff2427012`（摘要 24403B 纯 LF·SEQ 九段 341 条机器解码）＝同域回归 sdb2/sifld2 两支 --check 全 SAME＝纯取证零码·cargo 门不适用·**全量未跑（多窗口令）**。
- **未决项（第 201 轮起）**＝①vt slot5 取名体（虚调目标·kind {1,3,0xd,0x22} 语义与 vt 对象类属＝归类域窗）②IsOther 上游两站宿主（0x6f6c7aeb 宿主无 cc 界走查沿留＋0x6f6c7cf0 267B own-body）③0x6f6c9f20 312B own-body（体级按需）④E3/E4 与 FUN_6f668de0 表驱动分类器消费面拓扑（race id 消费域·归其域窗）；R198/R194/R192/R193/R191/R190/E-0229/+0xb7 沿留承原样。
- **收班**＝落库后不自任接续〔落库即补位制·本会话续棒 1/2〕。

## 续棒 2/2（2026-12-18 深夜·调度续棒令·台账 R202·撞号让号＝原取 R201/增补六十七被 RENDER-SDBHOST2-EV 先落库 5115d4c3 保号〔其接 R199 沿留·与本窗面零触及〕·本窗改取 R202/增补六十八）

- **面路由**＝R200 节沿留移交现读顺延：②③⑤⑥⑦域窗件不自取·新增按需①归类域窗/④归其域窗不自取＝**②IsOther 上游两站宿主＋③0x6f6c9f20 312B own-body 拼刀**·与 R199（SDBHOST）姊妹窗面零交集自核（其沿留新增件全在 0x6f6cf/0x6f6d0/0x6f6d1 带）。开工基点 HEAD=2b07972d·台账末节现读 R200＝取 R201＝班中撞号让号（原取 R201/增补六十七被 RENDER-SDBHOST2-EV 先落库保号·其接 R199 沿留·与本窗面零触及·本窗改取 R202/增补六十八）＋基点前移 2b07972d→5115d4c3＝查库空洞成立（三地址仅 R200 沿留自引在档）。
- **定谳面（e0300.md 增补六十八）**＝宿主定谳勘正＝0x6f6c7aeb 真宿主＝FUN_6f6c7a70（非标序言 56 8b f1＋无缝前邻 0x6f6c7a00 双重漏检＝cc≥2＋558bec 回扫失效·线性可达回退定谳＝R199 勘正⑤教训族新例）＋FUN_6f6c7a70 own-body（274B/101 SEH 过滤随机选取体·谓词链 IsOther==0∧0x6f6d5220==0∧0x6f6ca690≠0∧[ebp+8] 通配/等值门∧0x6f6d3500→候选集→0x6f704ee0 e0314 既档随机选一→Storm!403 释放→返柄/0·死码候选）＋FUN_6f6c7cf0 own-body（267B/99 SEH 谓词极性互补孪生＝IsOther≠0∧0x6f6d5220≠0∧0x6f6ca690==0∧0x6f6dbc30 门∧0x6f6d3500([ebp+8])＝互补对分过滤器·死码候选）＋FUN_6f6c9f20 own-body（312B 含跳表数据∈extent·建筑死亡音效键选串体：F2 取族 id→跳表四 playable→Death{Human|Orc|Undead|NightElf}{Large|Small}Building 九串按浮点门 cmove 择串→Storm!501 拷入；nightelf Walking 旗特例；miss 支 kind 0x20 取名＋"%sDeath" 拼装·死码候选）＝无缝邻接校验和体 FUN_6f6c7a00 112B（[esi+0x198] 脏旗门＋rol3 滚动哈希·E8 恰 1 站 0x6f68a9a7∈0x6f68a 带＝R320 upgdb 邻接·活面·extent+census 级）＋kind 0x20 透传 thunk FUN_6f6e69b0 23B（F 带第五变体·kind 谱 {1,3,0xd,0x22,0x20}）＋死码链延伸四件机器断言（0x6f6cd980/0x6f6dbc30 唯一 caller∈A/C·0x6f6ca690/0x6f6d3500 caller 恰=孪生对）＋0x6f6d5220 caller 谱 5 站（三死站＋两活站沿留）。
- **证据 ID 与依赖**＝E-0300 增补六十七（本刀新钉）＋既档 join＝R200 增补六十六（F2/IsOther/谓词层/kind 谱）＋R199 增补六十五（勘正⑤同形）＋e0314（0x6f704ee0）＋e0331（Storm!501）＋e0281/e0331（sprintf 族）＋e0099（cookie 尾）＋R320（0x6f17bc20 0x68a 带）。零 REA job·Game.dll sha256 动前实跑一致。
- **验证结果（实际输出）**＝probe_render_sdb2c_ev.py **22/22 PASS**（自检红十笔全自身面机器读数为准修正：B/C 尾偏移垫形／A 线性解码含跳表数据伪指令 103 vs 码区 93／pin off-by-one 0x6f6c9fe3／capstone 6a ff 渲染 −1／条数 101/99／切片 [3:9]→[3:6] 两处；另有 f-string 残片语法红一笔与 heredoc 反斜杠吞字静默失配两笔＝工具通道坑非探针逻辑·改 Edit 工具直改收口）＝--write 双跑＋--check 同哈希 `400175a65daa6c749290cf5ae261f64e68992c6ad94322f0a1b7bbaf2d13368f`（摘要 22419B 纯 LF·SEQ 三段 293 条机器解码）＝同域回归 sdb2b/sdb2 两支 --check 全 SAME＝纯取证零码·cargo 门不适用·**全量未跑（多窗口令）**。
- **未决项（第 203 轮起）**＝①0x6f6d5220 余两站宿主（0x6f6d0b0c/0x6f6d51eb）②0x6f6d65a5 宿主（kind 0x20 上游）③0x6f6c7a00 校验和体 own-body（体级沿留）④死码链 callee own-body（0x6f6cd980/0x6f6dbc30/0x6f6ca690/0x6f6d3500·域窗按需）；既有沿留全部承原样。
- **收班**＝落库后不自任接续〔落库即补位制·本会话续棒 2/2 满＝调度换新窗〕。
