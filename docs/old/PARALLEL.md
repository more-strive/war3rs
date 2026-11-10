# 多窗口并行开发协调板

日期：2026-11-04 ｜ 配套：[ROADMAP.md](ROADMAP.md)（做什么）、ARCHITECTURE.md §7（里程碑）

同一工作区、同一 `main`，不用 worktree。多窗口（人/agent 会话）并行开发时，
**本文档是唯一的占用登记处**：新窗口进场先读 ROADMAP.md 定方向，再来这里
认领轨道、查占用、避开在途文件面。每完成一刀，回写占用表与 ROADMAP 状态列。

---

## 一、铁律（防互踩的九条）

1. **先认领后开工**：动代码前的第一个动作 = 在下方「占用表」加一行。
   占用即独占该刀的文件面；未认领就动别人的文件面 = 冲突全责。
2. **按文件提交**：只 `git add <明确文件>`；**禁止 `git add -A` / `git add .` /
   `git commit -a`**——会把别的窗口的半成品卷进自己的提交。
3. **一刀一提交，快进快出**：延续既有纪律；落刀即提交即释放占用。
   半成品须过夜时，占用表状态改「挂起」并注明进度。
4. **共享缝错峰**：下列文件是多轨道都要小改的缝，改前先 `git diff <文件>`
   确认无未提交改动，有则等对方提交后再动：
   - `w3jassvm/src/interp.rs`（每个域刀都加 mod/dispatch/field 三处）
   - `w3jassvm/src/interp/sim.rs`（`SimBackend` trait——跨层刀的合缝）
   - `w3objdata/src/lib.rs`、根 `Cargo.toml`、`docs/ROADMAP.md`
5. **测试按 crate 圈定**：占用表上还有别人的活刀时，只跑
   `cargo test -p <自己的 crate>`；全仓测试只在占用表清空（或只剩自己）时跑。
6. **冲突即停手**：发现文件内容突变、或编译错误不属于自己改动——停手，
   查占用表与对方窗口对齐；**不要覆盖**。
7. **进场闸与未认领不动工**（2026-11-05 五窗并发事故后增）：占用表 🔨 行
   ≥4 时新窗口**不进场**——等某刀落库，或挑完全空闲的线（⑤ 文档/⑥ 基建）；
   连只读探针/考古也要先登记「探针中」行再动——否则后续窗口按无人占用
   选了同刀，冲突全责归探针方（暴击 probe_crit 先例）。
8. **提交审计（防扫行）**：标准工具 = `python scripts/board_stage.py --file
   <板> --keep <自有刀号/标记> [--drop <他窗特征>] --apply`——过滤 + 暂存 +
   **内置审计**（staged 板行必须恰为自有标记行，否则 FAIL 非零退出；keep
   优先级高于 drop，自伤回归有自测）。手写过滤仍可但须 `git diff --cached`
   **逐行核对**，
   出现非本刀内容立即 `git restore --staged` 重做过滤；同刀补记同样要过滤。
   板行/共享段常被他窗在途改写——按「含自有刀号标记的 hunk」过滤后
   `git apply --cached`（外科式暂存，115 刀 hunk 级先例）。历史事故：
   R5.2 扫入他窗认领行、补记反扫两窗 ✅ 行——受害方须补记，责任归扫入方。
9. **号位与挂起格式**：提交前 `git log --oneline -5` 核号；被插队即守卫式
   amend 改号（136 先例）或落库后勘误提交（4e459d0 先例）——候选号只是
   占位，**以提交序为准**。挂起行必须三件套：**进度**（已完成未提交的文件
   清单）+ **剩余** + **恢复条件**（等谁落库）——缺一不可，恢复者据此接力。

本文档自身是共享文件，但各窗口只增删自己在占用表里的那一行，冲突面极小。

⚠ **幽灵探针件警示（2026-11-07 03:5x 板面巡检记档，零号不占大号）**：`w3cli/tests/probe_chat_solo.rs`（聊天 scripted 广播探针，214/235 疑案族）自 02:54 起在树 3 小时+，无占用行、无进展笔——铁律 7 要求探针先登记「探针中」行。原窗若弃刀请删件收面；若挂起请补三件套行。**后续窗认领聊天/广播面（w3cli tests）前先核此件归属**——无主探针件是多窗清理事故的温床（21:39 testdata 误删先例同源）。

## 二、轨道分类（按 crate 文件面分组，结构稳定）

| 轨道 | 内容 | 文件面 | 依赖/互斥 |
|---|---|---|---|
| ① jassvm 域刀线 | 2.4 英雄属性、2.5 写侧地形、2.6 玩家槽位、multiboard/leaderboard 记账刀、gamecache 域候选 | `w3jassvm/src/interp/`（每刀以新域文件为主，壳三行） | 各刀相互独立；壳缝见铁律 4 |
| ② w3sim 模拟线 | 3.2 战斗 v1、3.6 减免/PRD（排 3.2 后）、3.7 寻路挤压、3.8 迷雾 | `crates/w3sim/` | 与轨道①几乎零重叠；**与⑦共享命令/施法管线，互斥协调** |
| ③ 客户端壳线 | 3.9 w3game 组装（render+input+net 客户端） | `w3render/`、`w3net/`、新 crate、根 `Cargo.toml`(+1 行)、`w3cli/` | 完全独立，随时可开工 |
| ④ 对象数据线 | UnitWeapons 接线 ✅（309 刀 targ 列真值——classify ATTACKS_* 全码数据源齐）、AbilityData 消费面（喂 3.3/3.6）、Profile/Misc TXT 余量 | `w3objdata/`（新文件为主，lib.rs 缝） | 供数给②⑦；自身独立 |
| ⑤ 文档/决策线 | 文档同步杂务：ROADMAP 状态列回写、ARCHITECTURE 随刀同步（先例第五十三刀）、ADR 随实现刀立项（下一号 0011；0007 PRNG / 0008 AST 已闭，原 §9 #3 随 0008 落定） | `docs/adr/`、`docs/*.md` | 零代码冲突；⚠ ROADMAP 在铁律 4 缝清单、ARCHITECTURE/PARALLEL 实为共享板——动手前 `git diff` 错峰 |
| ⑥ 基建线 | fuzz（w3formats/w3mpq/w3proto 解析器）、§4.1 体量门禁、clippy、泄漏测试保绿 | 解析器 crate、`fuzz/` | 与 VM/模拟主线不相交 |
| ⑦ 跨层宽刀区 | 2.3 命令族（VM+桥+sim 三层）、3.3 技能管线、3.4 物品/背包、3.5 英雄循环（依赖 2.4）、2.6 若走 server 协同 | 跨 `w3jassvm`+`w3bridge`+`w3sim`（+`w3server`） | **独占多轨道文件面：认领时占用表须基本空旷，且与②错峰** |
| ⑧ 美术/3D 渲染线 | MDX 解析 + 3D 地形/模型/骨骼动画（[ART3D.md](ART3D.md)）；R0–R2 零协议依赖，R3 起等 §5 契约（动作码/umdl 两处已落，实体 rawcode 待定） | 新 `crates/w3assets/`、`w3render/src/{model,scene/model}/`、`w3cli/src/{mdx,blp}.rs`、根 `Cargo.toml`(+1 行) | 与①④几乎无关；**R3 须与协议线（EntityState）和轨道④（umdl 字段）错峰** |
| ⑨ 声音线 | WAV/MP3 解析 + w3mpq 压缩缺口（Huffman/ADPCM）+ window 出声 + 事件接线（[AUDIO.md](AUDIO.md)）；A0–A2 零协议依赖 | 新 `crates/w3audio/`、`w3cli/src/audio.rs`、`w3mpq/src/{decompress.rs,adpcm.rs(新)}`、根 `Cargo.toml`(+1 行) | 与主线零冲突；A1 碰 `w3mpq/decompress.rs`（轨道⑥基建面，占用表核对面）；A3 起与 ③ w3render app 面协调 |
| ⑩ 单人可玩线 | 单人组局（bot 驱动器）/酒馆点击 UI/商店目录数据源/验收重定义（[SOLO.md](SOLO.md)） | `w3cli/src/solo.rs`（新）、`w3cli/src/{cli,main}.rs`、`w3cli/tests/serve_map_solo.rs`（新）；S2 起扩 `w3render/src/app/*` | S1 与在途各刀零重叠（不碰 w3proto/w3server/w3bridge/w3jassvm）；S2 起与 ③ w3render app 面错峰 |
| ⑪ 玩法完备线 | 三支柱之外的引擎侧玩法硬缺口：可破坏物（树）全链、地面物品世界化、物品 CD 记账、信使（[GAMEPLAY.md](GAMEPLAY.md)，2026-11-07 立项）。G1（objdata+jassvm 纯域）零协议可即开；G2 撞 w3sim 核心面与 ⑦ 错峰（且阻塞于 entity/world 双红拆分）、G3 撞 ⑧ MDX 渲染面、G4 撞 ⑩ app 交互面 | `w3objdata/**`、`w3jassvm/src/interp/destruct.rs`(新)+壳缝；G2 起扩 `w3sim/**`+`w3proto`+`w3render` | 供机制件给全轨（吃树/掉落是规则件非观感件）；假设档走 ADR-0015 三岔口 |

选刀原则（延续 ROADMAP）：真图调用密度优先、语义 > 数字；跨层宽刀宁可串行
也不与其他轨并行——历史上第十九刀这类五件套就是单人单线落的。

## 三、占用表（活表——各窗口只维护自己那行）

> **✅ 历史行已档案化（第二百七十二刀，2026-11-07）**：已落行与历史
> 记档段全量迁 [parallel/archive.md](parallel/archive.md)（原序原样——
> 旧文档「详见占用表 ✅ 行」的引用由该档承接）。占用表只留 🔨 在途 /
> ⏸ 挂起 / ⚠ 阻塞行；**落库窗口翻 ✅ 后连行删或迁档，不再留活表**。

| 窗口 | 轨道/刀 | 状态 | 占用文件面 | 起 |
|---|---|---|---|---|
| 本窗（Codex·客户端重写基线） | ⑤ 完整客户端优先，编辑器/服务端后置。进度：范围、阶段/退出条件与代码审计已写；REA 首批复核完成，设备状态缓存/混合测试与 U/V 寻址有新证据，CLayer/MainMenu 入口已定位；fmt/双档 clippy 通过。未提交原因：workspace test 被 sound_table_corpus 的 GhoulWarcry1.wav ADPCM 读取失败挡住，未改源码绕过。下一步：沿 ADR-0021 的层虚表/纹理状态写入继续闭合 MDX 映射，采集画面/性能基线后做 GPU 纵向链 | ⏸ 挂起（文档待提交，C0 待续） | AGENTS.md/CLAUDE.md、ARCHITECTURE.md、README.md、docs/ROADMAP.md、docs/CLIENT_REWRITE.md(新)、docs/adr/0020-client-first-rewrite.md(新)、docs/adr/0021-client-contract-revalidation.md(新)、docs/adr/0019 与 CLIENT_RENDER_PARITY 复核注；探针在 D:/tools/rea-snapshots，热桥保留 | 2026-11-10 |
| 本窗（ZCode·物品槽勘察窗，本会话） | ④+⑥ **物品槽族勘察——⚠ 阻塞定案（2026-11-07，探针件已删·铁律 7）**：勘察主体受阻于**语料缺口**——testdata/replays 两真局（NEVERMORE 49 万字节/愤怒小仙儿 3.6MB，4.3 PARSE_LOCKS 的回归锚）**本地缺席且不在分发 manifest**（5a46f10 清单五资产=地图+四 MPQ，无 w3g）。**连带影响**：w3g_driver 锁表测试现静默空转（「无语料门禁空转绿」已知坑再显形——4.3 反漂移骨干现无锚）。小样本代跑（本机安装目录 LastReplay.w3g 7.5KB/183 动作，2026-11-06 真局）结果：0x12×66 全带 0x000D0003 smart 命令、ability A2ZO×1/Usyl×1、**零物品令**、0x6B×12——不足定案，但探针方法全链验证可行（walk_actions 时间线 + item_id 族谱拆分〔0x000D_NNNN 数值 vs A/I/其他 4CC〕+ 10min 窗切分）。**移交**：① 语料窗/分发责任人把两局 replays 补进 manifest（共 4.1MB）+ fetch 拉回本机；② 语料归位后重跑本勘察（方法留档于本行：探针 ~90 行，w3replay/tests 单件零依赖，重写成本低）；③ 在此之前「物品槽族翻译」保持阻塞记档，勿凭单样本假设定案 | ⚠ 阻塞（外部：语料分发） | docs 板行（探针已删） | 2026-11-07 |
ea-demo）；结论带地址/伪代码与语料锁交叉后落 ADR-0015 | 🔨 在途（探针中） | docs 板行+ADR-0015（探针脚本在 D:	ools
ea-demo，零仓库代码面） | 2026-11-08 |
| 本窗（ZCode·TOC 资源图刀窗） | ②UI 对齐·UI_PARITY_PLAN 阶段 2 收尾：TOC 驱动全量资源图——w3formats 新 fdf/toc.rs 解析 TOC（以 .w3cli-out/fdf 真档为语义底本）+ fdf.rs 门面 re-export；新例程 w3mpq/examples/toc_resources.rs 做 TOC→级联 FDF→资源声明全量展开（fdf_extract.rs 保持不动，避开素材勘察窗构建竞态）；内联 fixture 测试锁 TOC 语义；零 w3render/docs 面 | 🔨 在途 | crates/w3formats/src/fdf.rs、crates/w3formats/src/fdf/toc.rs(新)、crates/w3formats/tests/、crates/w3mpq/examples/toc_resources.rs(新) | 2026-11-09 |
| 本窗（ZCode·UI 坐标证据窗） | ⑤UI 对齐·阶段 3 原版侧定案（板面空闲清单点名列；已读 0015-ui-layout-evidence）：REA 走 D:\tools\rea-snapshots\rea-job.mjs 常驻 spool（唯一任务名，不动他窗会话）定案四问——①header 三构造（CResourceBar=0x6f383c30/CUpperButtonBar=0x6f3852f0/CInfoBar=0x6f380f40）根框挂载坐标链 ②宽屏/DPI 原版换算与根框尺寸轴（+0x58/+0x5c 语义）③父框动态切换；结论落新档 docs/adr/0018-ui-root-frame-and-scaling.md（不碰 0015 族，避开相机滚轮窗面），带地址/伪代码与边界 | 🔨 在途（探针中） | docs/adr/0018-ui-root-frame-and-scaling.md(新)+板行；探针脚本在 D:\tools（零仓库代码面） | 2026-11-09 |
| 本窗（ZCode·UI 素材勘察窗） | ⑤UI 对齐·阶段 5/6/7/9 素材面勘察（三岔口=素材本体查 MPQ）：时间指示器/命令卡按钮框/物品栏边框/原版字体四族——沿 war3→war3x→war3xlocal→War3Patch 级联查 FDF/skin/TOC 定有效素材与消费方，提取到 .w3cli-out（本地忽略，不提交素材），清单回写 UI_PARITY_PLAN 素材勘察节；零代码/零 adr 面 | 🔨 在途（勘察中） | docs/UI_PARITY_PLAN.md+板行；提取物在 .w3cli-out（零代码面） | 2026-11-09 |




## 四、当前占用下的安全起步清单

> **2026-11-09 战况快照 IV（346 全窗停摆收尾刀；三刷已被停摆收尾过期——
> 旧 2026-11-04 清单仍留档其下勿按其认领）**：
> - **🔨 活窗面谱（进场先核归属）**：**全窗停摆**（2026-11-09 12:12 最后一笔
>   =UI 坐标窗空登记，346 收尾刀清面）——树枚举+破物读族已代落（346）｜
>   FDF 已落（59a6a8e）｜model-binding 已落（b09d616）｜GPU R8 弃刀迁档｜
>   **G6 信使线收官**（329→340 六刀；余量挂档）。
> - **巡检基线 IV**：file_size 2/2 绿〔345〕｜fmt/clippy 全绿（含停摆窗 fmt
>   扫面收口）｜**test 80/81：唯一红 = w3audio sound_table_corpus
>   GhoulWarcry1 读出错——本机 war3.mpq 为首锚坏尾档（AUDIO §4.4「唯一真坏档」），
>   226 刀「纯净版二换」未同步本机（testdata 不跨机），白名单按纯净档清空故本机
>   恒红 1 条；绿判据以纯净语料机为准，归语料分发桶（同 replays 缺席）**｜
>   w3replay testkit swap/drop 两臂 + w3server HeroPanel 四件已零号止血
>   （31fde70 同形复发）｜号位在案勘误：e6159ce=335（自号 334）、4a610da=343
>   （自号 342）——勿 rewrite。
> - **face-blocked 余量（勿硬抢）**：施法声（动作码不带技能 4CC——proto 动作码
>   扩档跨层刀）｜警报声（缺 race 下行）｜信使专 UI/F10（app 面）｜圆影贴坡
>   （terrain3d 无主自留地）｜**普攻杀树第二段已解锁**（playback 等门随 346
>   止血解除）。
> - **空闲可即开**：GPU R8 透明层黑面片（原窗弃刀可重认）｜UI 坐标基础
>   （UI_PARITY_PLAN 阶段 3——原窗空登记已清，重认先看 0015-ui-layout-evidence）｜
>   风摆已落（TXAN 同批）——雾方程等真机证据（ADR-0015 实拍）｜⑥ fuzz 真语料
>   （仍阻塞于 replays 语料分发）｜⑤ 文档杂务。

（2026-11-04 战况：占用表清空、全部文件面释放——多窗开工最好时点。推荐波次一 3–4 窗，互不相交）
- **⑦ 3.3 技能/buff 语义**（jassvm+bridge+w3sim 三层）：M5 关键路径头号——
  ability 记账（十五刀）+ 施法五相位管道（十六刀）已就绪纯消费侧，含 PRD 与
  UnitUseItem×3 留桩；占用表现空旷，恰合轨道表 ⑦ 的认领条件。
- **④ 对象数据刀群**（`w3objdata`，lib.rs 缝）：AbilityData 消费面（喂 3.3/3.6）、
  attack-2 档（ua2z/udp2 同链）、Misc.txt（XP 门槛表喂 2.4 残余/3.5、护甲公式参数
  校准 3.6a）、ItemData 名册（喂 3.4）、ucol 数据侧（喂 3.7v2）——可与 ⑦ 并行
  供数；桥侧 3 行接线腿（ucol/projectile_speed 真值）留给下一个占桥者随刀
  带走（Profile 刀先例）。
- **4.3 剩余·上半 + ⑥ fuzz 真语料**（`w3replay`/`w3fuzz`）：动作负载逐 id 长度
  推断表（驱动器前置，纯解析面零冲突）+ w3g 靶种子换 `testdata/replays` 真局。
- **⑥ 横切**：§4.1 豁免表只减不增审计 / 泄漏测试保绿巡检；M1 viewer 余量
  （`w3render`，完全独立轨道）有意者可认领。
- ⚠ 错峰提示：① 类小刀（EnumItemsInRect、XP_THRESHOLD 换表、2.5 写侧地形）与
  ⑦ 的 `interp.rs` 壳撞，排 3.3 后；w3sim 单轨（3.8/3.7v2/3.5 的 sim 腿）与 ⑦ 错峰；
  **2.6 玩家槽位真值在 M5 关键路径上**（GetPlayerId×2818 恒 0 堵 10 人局语义，
  gamecache 泵配槽也等它的 with_local_player 透传），排 3.3 落库后。
- ⚠ **window 门控暗口**（2026-11-09 三实证，88fd0ce 记档；ARCHITECTURE
  §6.9 守门员）：动 w3render `window` feature 面（`app/` 全树）或改被其
  穷举匹配的枚举（`Order` 等）的刀，默认门禁编不到该面——提交前加跑
  `cargo clippy -p w3render --features window --all-targets -- -D warnings`；
  c62345f `depth_write` 落库红即此暗口裸奔实证（GPU 窗收口前主树 window
  档仍红，验证走冻结 worktree 隔离法——88fd0ce/327 同款）。
- ⚠ **LNK1104 轮换红 = IDE rust-analyzer 抢 target**（2026-11-09 346 收尾刀
  实证）：全量门禁 link.exe 批量 LNK1104「无法打开 exe」且**每次失败集合轮换**、
  事后文件不存在、另见 incremental 会话锁删除 os error 5——真身是 VS Code
  rust-analyzer（8:49 起常驻）与 cargo 抢同一 target（记忆里「对方窗口也在跑
  cargo」的 IDE 形态；编辑落盘还会唤醒 RA 复查加剧竞态）。处置：`cargo test
  --workspace -j 1 --no-run` 串行把链接收口（收敛即 0 错），再正常 `cargo test
  --workspace`（执行不重链）；勿盲加 Defender 排除（本例无隔离记录，AV 非凶手）。

## 五、提交后回写清单（每刀三件事）

1. 删自己在占用表里的行——**✅ 行不留活表**（272 刀档案化新规）：
   落库即删行，或迁 `docs/parallel/archive.md`（要点长/想让后人考古的）。
2. ROADMAP.md 对应条目状态列更新（路线图自己的规矩）。
3. 若动了缝文件或新增 crate：检查本文档轨道表是否需要同步。

---

⚠ **file_size_limit 破窗归因与修复（99 刀窗发现 → 123 刀闭，2026-11-05）**：
`w3jassvm/src/interp/sim.rs` 915 行、`w3bridge/src/game/tests.rs` 1186 行
> 800 硬上限——**119 刀（658d7e0 哨卫真视圈接线）落库树推破**（其圈定门禁
`cargo test -p w3jassvm`/`-p w3bridge` 不含 w3cli 侧的 gate 测试，漏防）。
**第一百二十三刀已按职责拆模块**：sim.rs → 门面 + wire/backend/native/hooks/api
（全部 ≤265）；game/tests.rs → 壳 + 7 测试域文件（全部 ≤285）。公共路径与
测试名零改动，`file_size_limit` 2/2 转绿——全仓 `--workspace` 门禁自此无
此红污染。教训：**拆分刀的认领行必须带 `w3cli/tests/file_size_limit.rs`
验证**，否则圈定门禁仍可能漏防（本案同型第二次）。

**同型第三次（282 刀窗发现，2026-11-07，待认领）**：940ccf4（278 刀
order-id 直连）把 `w3jassvm/src/interp/sim/tests.rs` 推至 839 行 >800 硬
上限——圈定门禁 `-p w3jassvm`/`-p w3objdata` 不含 w3cli 侧 gate，漏防
再现。file_size_limit 现红；拆分刀认领行必须带
`w3cli/tests/file_size_limit.rs` 验证（123 刀先例）。
**底表行键大小写怪癖族——`resolve_base` 系统性缺口（303 刀窗探针发现，
2026-11-08；✅ 已收口=306 刀）**：unitUI/UnitData/UnitBalance 三底表都有
首字母大写行族（`Hpal`/`Hamg`/`Emoo`/`Edem`~`Etyr` 等英雄行）——引擎查行
大小写不敏感（圣骑士游戏内有完整 UI/影数据），而 `resolve_base` 的 keyed
精确匹配对跨来源查行（wire rawcode/w3u 父本）全表失效。306 收口：
`keyed_row`（精确命中优先+ASCII-case 回退）接进 resolve_base 单咽喉，
`unit_shadow` 简化回 meta 统一机器，`tests/keyed_row_casing.rs` 锁三表
无 case 碰撞组+怪癖族在册。**余量**：`unit_catalog` 目录键保持表内原文
casing（"Hpal"），跨源按小写 id 查目录的另一阶缺口未动（桥侧 spawn 查表
遇怪癖族需同款回退，另刀）；abilities/items 底表同族跨源失配未探。
**选择圈 1.25×半高——第三常量 ✅ 已收口（307 刀）**：`unit_selection_radius`
（meta ucol×ussc 统一机器；**建筑族让位**——htow 176×6.3=1108 与游戏内观感
不符，scale 列是建筑模型放大系数，公式存疑归 #1b，消费面视觉回退）+
ModelSupply `selection_r` 探针 + sync 选中盘真径（视觉回退保 UI 在场）。
**余量**：hover/aim 环仍视觉基不随动（ADR 未定案 hover 语义）；2D raster
 compose 路径仍启发式（数据通道入 scene 时同改）；圈径最终像素归实拍。

## 六、事故与勘误

**f89e1d7（303 刀）审计后 commit 前被改 index——hud.rs 卷入 + PARALLEL
掉出（2026-11-08 勘误，36 条「staged 件被他窗裸 commit 卷走」的镜像首案：
我这回是「他窗在我审计与 commit 的间隙改 index」）**：本窗
board_stage 外科暂存 PARALLEL + add 自有件后，`--cached --name-status`
审计恰 14 件（含 PARALLEL、不含 hud.rs）；**两次 Bash 调用的间隙**里
他窗操作了 index（HUD 窗 add 了其 `app/hud.rs` 在途件 + 有窗
restore/改写了 PARALLEL 暂存）——裸 commit 实体=12 代码件+hud.rs+
archive.md，PARALLEL 掉出，提交信息「PARALLEL…走外科 keep 303」与实体
错配。下游代价：卷入的 hud.rs 半成品把 w3render 编译炸出，W7 窗
9a0e8c1（bring GPU terrain window path to a compiling state）代修收口；
PARALLEL §五 待认领注由 306 刀补录（闭注形态）。**加固**：36 条的
「暂存→审计→commit 单链」纪律自此含镜像向——审计与 commit 必须
同一 Bash 调用（本刀 306 即单链执行），中间哪怕只读命令都不跑。

**f356f3e（278 刀 docs 回写）顺带卷入两窗板行（2026-11-07，8723cd2 同型
第五案——docs 面变体）**：本窗删自己 278 板行后 `git add docs/PARALLEL.md`
直接 commit，**add 与 commit 之间 HUD 真图窗·续四（minimap 矩形腔）与
3D 特效窗（事件特效 v1）刚进场写入各自登记行**——整文件 add 把两行一并
带入。事后核：内容是完整登记行非半成品（两窗登记态原样入库），工作树
与 HEAD 一致、板面流转无碍；两窗落刀删行即自愈。与 8723cd2 的差异：
pathspec 已限定（`-- docs/PARALLEL.md`）、坏在**整文件 add 本身**——
板面热文件上「Edit 自己行 → add 整文件」的窗口期足够他窗写行。
**加固配方**：板面竞速期（占用表有同候行时）docs 回写沿用
board_stage.py / 外科 hunk 或 hash-object 直写，整文件 add 前必须
重 `git diff <板>` 核增量恰为自己的行（记忆既有纪律的再实证）。

**8723cd2（第二百二十二刀）整 index 卷入音频窗在途件（2026-11-06）**：本窗
git add 自己三件 + 外科 PARALLEL 后 commit，**index 里还躺着音频窗已
`git add` 未 commit 的 `w3audio/{src/pcm.rs,tests/sound_table_corpus.rs}`**
（两窗同刻操作，六十二刀同型第四案）——commit 消费整个 index 把它们一并
带入。事后核：`cargo check -p w3audio --all-targets` 绿（对方暂存的是完整
态非半成品，提交树无恙）；内容归属音频窗，其刀落库时按「已在 8723cd2」
记档即可。**根治配方（此后为多窗纪律）**：竞速期 commit 一律
`git commit -m "…" -- <自己的路径清单>`（pathspec 限定提交面，index 里
他窗暂存件进不来）；commit 前 `git diff --cached --stat` 必须**全量核**
（不是只看自己刚 add 的——本窗恰恰核了却只盯着自己的三件+PARALLEL，
没意识到 w3audio 两行也在表里）。

**第六十二刀（3.11a `Order::Cast` 施法指令全链）归属勘误（2026-11-04）**——
本刀代码（`w3sim` Cast 变体 + `ApplyError::CastRejected`、`w3proto` tag 5 /
tag 9、`w3server` 双向换算与 ingest 目标闸、`w3replay` 两处换算臂、`w3render`
两臂、ROADMAP 快照与波次表）**被 a28db20（六十一刀提交 2/2）连索引一并卷走**：
两窗同刻操作，本窗 `git add` 之后、`git commit` 之前对方落刀，其提交吃掉了
暂存区。内容在库、验证在案，**只丢档不丢码**；按「历史不改」纪律不 rewrite，
特征记于此。

**教训（与 d700b5c 同型，第二次）**：`git add` 与 `git commit` 必须是一个
原子序列——中间不要跑 `cargo fmt`/`clippy`/`test`（本窗正是被 fmt 后的重跑
拖出了窗口）。要么先跑完门禁再 add，要么 add 后立刻 commit；两窗同刻时
`git status` 的 `M ` 列（已暂存）随时可能被别人提交吃掉。

**38 件「幽灵 M」（status 报改、diff 零字节）（2026-11-07）**：凌晨
03:46:57-58 一批工具把 38 个工作树文件批量重写为 LF 字节（`fmt --all`
扫行同型；另有 1 件 04:08）。本仓 `core.autocrlf=true` 且 HEAD blob 皆
LF——归一后内容与 HEAD 完全一致（单文件 `git diff` 零字节、`--numstat`
仅 7 件有真差），但工作树字节≠checkout 形态（autocrlf 下应 CRLF）→
stat 缓存失配，status 长报 M 且**不自愈**（"LF will be replaced by CRLF"
警告即此态）。**判定法**：M 计数 ≫ numstat 行数 → 逐件 `git diff --quiet`
通过者即幽灵。**根治配方（零侵入，此后为纪律）**：`git add` 幽灵件清单
——写入与 HEAD **同 hash blob** 仅刷 stat 缓存；实测 add 单件即级联刷新
全 index，38 件一次转净。磁盘字节不动、`git diff --cached` 零内容变化、
不卷他窗在途件；**勿用 checkout/restore 清幽灵**（会重写热树文件字节）。
**清前必分类**：清完所剩 M 才是真 diff，归占用表各活刀处置。复发面：
autocrlf=true 下批量 fmt 还会再触发；根治 `.gitattributes` 换行策略待
正式提案（勿擅动）。


