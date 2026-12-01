# 菜单写码窗 M9（2026-12-01）：角层按屏序列消费刀（屏 2 Birth→Stand 接续＋正交域 UI 0.8×0.6＋三处过时注记定夺）——任务记录

日期：2026-12-01。窗口：菜单写码窗 M9（纯消费：只认已登记证据；零 REA job、零 War3.exe 启动／attach、零视觉判读；menu_preview 自产程序可运行）。任务书＝M9 派工（消费 `docs/evidence/e0306.md` 增补节「消费契约（定稿）」第 1–7 条＋「M9 写码窗入口」）。用户报缺陷＝主菜单「按钮的背景色不连贯＋黑框」（第 74 轮定谳＝角层面板缺失＋正交域误读）。

写码纪律：本记录「证据契约」「验收输入／预期」两节先于任何 `crates/` 改动落笔；先红后绿。

## 开工核对

- HEAD：`ebc6d457`＝origin/main（fetch 后同值）；工作树仅六份未跟踪派工档（他窗件，不碰）。台账末节＝菜单台账第 75 节（M8）；TR-RENDER 前沿①载「角层按屏序列可落码＝M9 写码入口」——未被先行消费。
- 目标身份：Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（实测相符）。本窗零 REA job（全部证据在库）；零 War3.exe。
- 语料：`testdata/WarcraftIIIFrozenThrone`（TopRightPanel-Expansion.mdx＝War3Patch.mpq、TopLeftPanel-Expansion.mdx＝War3x.mpq）。
- 共享 REA 桥：未动（零 job）。
- 项目记忆 `war3rs-window-common-prompt` 在档照做；二级索引 INDEX-menu／INDEX-worldrender 已读。

## 证据 ID、资源与依赖

- **权威面**：`docs/evidence/e0306.md` 增补节（2026-12-01 M8）——「消费契约（定稿）」1–7 条、事实⑫–⑱、相抵回写；正文事实②（坐标域 UI 0.8×0.6）、事实③（胶合词表 26 词）、事实⑧（三层装载请求 {2}/{2,4}）、事实⑩（主菜单进场两连发）、事实⑭（请求体语义）、事实⑮（Birth→Stand 队列接续）、事实⑯（接续回调门）。z 向＝`e0304.md` 增补六 事实㊳（NDC z=−z/500，模型 z 越大越近）。矩阵形勘正落定＝`e0233.md`「勘误候选落定注记」（2026-12-01：候选形 `ortho(0,0.8,0,0.6, 500, −500)`）。注记勘正方向＝`e0303.md` 第 946 行消费注记（spritelayers.rs 注记族）＋`e0233.md` 增补节「产品过时注记」（window.rs／model3d.rs 注记族）。
- **被裁定作废的读法（不作前提）**：「恒 SEQS[0]=Death 尾帧」限 Background 模型（E-0302 勘正落定）；「角层域 [0,1]²」（E-0233 消费注记四勘误落定）；E-0304 契约 v5 第 5 条（裁定不成立）。
- **摘要读数**：`evidence/summaries/e0306b-wordtable-emu.txt`（79/79）——D4（分词表）、D5（大小写不敏感）、D6（壳换表四例）、F1–F5（请求矩阵与队列接续）、G2–G4（核登记与接续门）。
- **REA 依赖**：无。**语料测试先例**：`crates/war3/tests/menu_corner_layers_e0306.rs`（文件域事实锁，本窗沿用其装载/身份断言形）。
- **接续门屏机制侧**（[glue+0x184] 预挂宿主＝FUN_6f29e8f0 屏机制侧流程）**未证不接**——M8 事实⑯ 明示「预挂由屏机制侧完成（宿主流程归属不在本窗范围）」；本窗只落请求/队列原语与屏 2 进场两连发，不落回调触发面。

## 目标与实现范围

1. **请求／队列原语（通用形）**（契约 3/4）：胶合词表＋分词 id 集（D4/D5）；请求匹配（候选＝id 集⊆请求集）；旗 bit0 0=替换/1=入队（F2）；环记录 +4=请求首 id、命中=媒体序列号；队头播完（非循环命界）推进、队列空＝当前序列钳尾保持（F5/事实⑮）。多命中归属＝选序体 FUN_6f1a2f40 权重抽取算法未逐——**Ambiguous 结构化承载**（登记未决，不预设先/后优先，F3 只证「抽取归属由执行给出」）。
2. **屏 2 接线**（契约 1/2）：角层（TopLeft/TopRight）装载请求 {2} 旗 0（契约 1，命中裸 Stand）；每次进入屏 2 发进场对 {mainmenu,birth} 旗 0（替换）→{mainmenu,stand} 旗 1（入队）——MainMenu Birth [2500,3500] 播 1 s 接 MainMenu Stand [3667,4667] 播 1 s 后钳尾保持（两序列 nonLooping=1）。其余屏＝事实⑱ 90 站表铺底**不接**（离开屏 2 不发屏词请求——登记范围边界）。
3. **角层正交域改述**（契约 5）：`ortho_e0233(0,0.8,0,0.6, 500, −500)`＋`ndc_z_unit_range`（wgpu [0,1] 裁剪体适配——bg 路同面注记）；z 行与引擎帧站逐值同（E-0304 事实㊳）。
4. **GEOA 可见集随序列切换**（契约 6）：活动序列改由请求队列头驱动（现行恒 SEQS[0]）；采样核不重复造（`geoset_anim` 区间内采样现行同口径）。
5. **三处过时注记定夺**：`menuflow/window.rs` 角层 ortho 注／`render/model3d.rs` 合成站 z 域注（含 `LAYER_DEFAULT_HOST_RECT_E0295`／`ortho_e0233` 文档）／`glue/spritelayers.rs` alpha／(个数,旗) 注记族（按 e0303 第 946 行勘正方向＋e0233 事实②勘误）。
6. **不碰**：背景模型（Background 层序列、光照、雾）、对局实体路径（`ModelMesh::build`/通用 `render_animated`）、`render/terrain_*`、`world_runtime/`、`world_entry.rs`、`blp/`。

## 文件面

`crates/war3/src/glue/seqreq.rs`（新：词表/分词/匹配/队列）、`crates/war3/src/glue.rs`（mod 声明）、`crates/war3/src/menuflow/cornerseq.rs`（新：角层按屏序列运行态＋屏 2 进场）、`crates/war3/src/menuflow.rs`（mod 声明）、`crates/war3/src/menuflow/window.rs`（角层接线＋Model3dState 序列切换＋ortho＋注记）、`crates/war3/src/menuflow/assemble.rs`（角层 id 集表装配）、`crates/war3/src/menuflow/runtime.rs`（CornerModelAssembly 增 seq_id_sets 字段）、`crates/war3/src/render/model3d.rs`（`set_active_sequence`＋GeosetAlphaTable 序列名带＋注记）、`crates/war3/src/render/geoset_anim.rs`（序列名表带＋文档）。测试：`crates/war3/tests/menu_corner_seq_e0306.rs`（新）。

## 证据契约（写码前落笔）

- **C1 请求形**：`request(ids, flag)`（契约 3）：候选＝序列 id 集⊆请求 id 集（事实⑭）；旗 bit0 0=替换当前（队列深→1）/1=入队（F2）；零匹配＝不改队列（e0304 事实㊴ 执行读数）；返回选中序列时长（秒）＝区间长/1000（e0304.md 时长读数 Death=0.667 同式）。环记录：+4＝请求首 id、命中列表＝媒体序列号（事实⑭）。
- **C2 词表**：26 词→id 恰按事实③（birth=0…maincancelpanel=0x19）；分词＝按空格拆序列名、逐词大小写不敏感命中词表（D4/D5）；词未命中⇒该序列 id 集不可解析⇒永不入选（D4 空表对照形态的推广）。
- **C3 队列接续**（事实⑮/F4/F5）：首绘选队头；非循环队头播完→队头推进→再绘选新队头；队列空⇒钳尾保持（不推进不重播）。
- **C4 屏 2 进场**（事实⑩/契约 2）：进入屏 2 沿上发 {6,0} 旗 0→{6,2} 旗 1（恰两连发）； boot 直达屏 2 亦算一次进入（A4 运行期实证：boot 缺省入屏 2）。
- **C5 装载请求**（事实⑧/契约 1）：角层装载 {2} 旗 0 命中裸 Stand（媒体序号 3）；按「胶合词表命中」直接建模（不实现壳与双表——契约 1 明示）。
- **C6 正交域**（契约 5/E-0304 事实㊳/e0233 落定注记）：角层 MVP＝`ndc_z_unit_range(ortho_e0233(0, 0.8, 0, 0.6, 500, −500))`；z 行＝引擎帧站（NDC z=−z/500）；x/y 行与引擎合成映射一致（e0233「x,y 的合成映射与之一致」）；背景与对局路径矩阵零触碰。
- **C7 活动序列**：渲染器活动序列由 `set_active_sequence` 显式给（角层＝队列头；背景＝恒 0 不变——E-0302 勘正范围）；GEOA 门沿同一活动序列采样（契约 6）。
- **C8 接续门不接**：回调触发面（[glue+0x184] 预挂宿主）未证——不实现，登记沿留（事实⑯）。
- **C9 注记定夺**：三处注记按 e0233.md「产品过时注记」＋e0303.md 第 946 行勘正方向改写；`ortho_e0233`「两条 z 约定并存」改「合成站（被帧站覆盖）与帧站两站」；`BACKGROUND_ALPHA` 族改「帧步长钳制使能／上限（秒）、读者＝槽 11、钳后量不进模型批」；`(个数,旗)` 记法替换「精灵态位」；「Color 偏好 RGB 读」标注第 70 轮作废（实为 [MenuZFog] 雾装载链，e0233 事实②勘误）。

## 验收输入／预期（写码前落笔；值全出自摘要/证据档读数或语料，不手抄推导）

| 编号 | 输入 | 预期 |
|---|---|---|
| T1 词表 | `GLUE_WORD_TABLE` | 26 词恰按事实③（birth=0、death=1、stand=2、morph=3、alternate=4、found=5、mainmenu=6、…、realmselection=0x18、maincancelpanel=0x19） |
| T2 分词（D4 表） | `sequence_id_set` | "MainMenu Birth"→[6,0]；"MainMenu Stand"→[6,2]；"MainMenu Death"→[6,1]；"Stand Alternate"→[2,4]；"Death"→[1]；"Birth"→[0]；"Stand"→[2]；"Options RealmSelection"→[23,24]；词表外词→None；大小写两形同值（D5） |
| T3 匹配（F1/F3） | TopRight 语料 id 集×请求 | {6,0}→Unique(4)；{6,2}→Unique(5)；{2}→Unique(3)〔Stand Alternate 差 alternate 落选〕；{2,4}→Unique(1)〔最大基数〕；{1}→Unique(0)；{0}→Unique(2)；{24,0,2}→Ambiguous([7,8])〔同基数并列〕；{0x19}→NoMatch |
| T4 队列（F2/F5） | 空队列 submit | {6,0} 旗 0⇒depth 1 head=4、记录 first_id=6；{6,2} 旗 1⇒depth 2 head=4；pop⇒head=5 depth 1；再 pop⇒None（钳尾保持）；旗 1 首发⇒depth 2；零匹配⇒队列不变 |
| T5 语料接续 | 两面板语料 id 集 | 装载 {2}→Stand(3)；进场 {6,0}f0→Birth(4)→{6,2}f1→[Birth,Stand]；播完推进→Stand(5)；区间长 Birth=1000ms、Stand=1000ms、nonLooping=1 |
| T6 GEOA 可见集（验收 a） | 产品 `GeosetAlphaTable`×语料 | TopRight：seq=MainMenu Birth/Stand（帧内中点/钳尾）⇒可见 17 件含 {2,3,4,5,6,8}；seq=裸 Stand(3)⇒11 件 {0,1,9,10,11,12,13,20,21,22,23}；TopLeft：MainMenu 序列⇒7 件 {0..6} |
| T7 正交矩阵（验收 b＋E-0233 深度读数） | `ndc_z_unit_range(ortho_e0233(0,0.8,0,0.6,500,−500))` | x：0.785→屏宽 98.125%、0.800→100%；y：0→NDC −1、0.6→+1；深度（(NDC+1)/2）：z=497.9→0.00210、z=498.0→0.00200、z=498.6→0.00140（e0233 增补节执行读数逐值）；z 越大深度越小（近） |
| T8 屏 2 进场沿 | `CornerLayerSeq::frame_step` 屏序列 None→2→3→2 | 首次 2⇒Switch(4)（Birth）；3⇒Keep；再回 2⇒再发（Switch(4)）；queued 播完⇒Switch(5) |

先红：T1–T8 在落码前不可编译（API 缺席）＝先红；语料门缺失＝skip-with-reason（沿 menu_corner_layers_e0306 先例）。

## 窗口路径验收（E-0306 草案验收 (a)(b)(c)）

- (a) 稳态（t≥2 s，Stand 钳尾）TopRight 可见集 17 件、含 G[02]–G[06]/G[08]；TopLeft 7 件——T6 语料级机械核＋窗口路径日志行核。
- (b) 右缘竖条 G[01]（模型 x∈[0.785,0.800]）落屏宽 98.1–100%——窗口路径稳态帧逐列分类扫描核（灰金属竖条右缘贴 800 px）。
- (c) 分类图：按钮之间不再为 L（面板连续）——64×36 格分类图（E-0306 事实① cmp74 同法）核右带连续性；对照=改前包稳态帧同法。
- 改前基线包＝`dist/menu-preview/menu_preview.exe` sha256 `dc0a81890dd99e15319a075002b6e7361d424772b91cec7da1d5713d94839c5e`（M4 第 71 轮包）——落码前先取 t=0 与 t≈3 s 离屏帧。
- 参考中央 4:3 裁剪读数：参考图（`.local/run-menu-preview-20261120/reference-user.png`）与用户原版截图均已不在本机（双机拓扑＋收尾清理）——**本机不可做**，登记沿留归他机/用户手动；本窗以改前/改后帧差分＋(b)(c) 机械核替代。

## 未决项（开工即登记）

1. 多命中抽取归属：选序体 FUN_6f1a2f40 的权重抽取算法未逐——Ambiguous 结构化承载（F3 只证语料 rarity 全 0 时抽中 Stand Alternate 一例，不归纳规则）。所需输入输出＝FUN_6f1a2f40 体级逐指令＋多命中执行读数。
2. 接续门屏机制侧：[glue+0x184] 预挂宿主（FUN_6f29e8f0 调用方流程）未证——回调触发面不落码（C8）。
3. 其余屏的按屏请求编排：事实⑱ 90 站表铺底在库，逐屏消费归后续写码窗（本窗只接屏 2）。
4. 参考帧对拍：参考图与用户截图不在本机（上述）——归他机或用户手动。
5. 非循环播完的队尾推进在「队列深 1→0」后精灵序列字终态（F5 只证 2→1）——产品按「钳尾保持」承载（事实⑮ 结论句），零差异面登记。
6. **候选基数规则**（落码新增，2026-12-01）：纯子集被 F2 环记录命中列表 `[4]` 证伪，落码取「子集＋最大基数」；事实⑭「`{2,4}` 双命中」叙述与之互斥。定谳所需输入＝`FUN_6f182ce0`／`FUN_6f1828e0` 体级逐指令，或执行台打印请求 `{6,0}`／`{2,4}` 的**完整候选列表**（非仅选中项）。等价读法「请求集 ⊆ 自身 id 集＋取最小基数」在本语料全部真实请求上与本条不可区分，不预设。

## 实现记录（落码后回填）

**落码面**（本次全部为消费，零新取证）：

1. `crates/war3/src/glue/seqreq.rs`（新，216→230 行）：`GLUE_WORD_TABLE`（事实③ 26 词）、`sequence_id_set`（D4 分词集＋大小写不敏感，词未命中⇒None）、`match_sequences`（`SeqMatch::{NoMatch,Unique,Ambiguous}`）、`SequenceQueue`（`submit` 旗 0 替换/旗 1 入队、`pop_finished` 队头推进、`records` 环记录带 `+4`＝请求首 id／命中＝媒体序列号）、`SubmitOutcome`。
2. `crates/war3/src/menuflow/cornerseq.rs`（新，141→150 行）：`CornerLayerSeq`（装载请求 `{2}` 旗 0 → 屏 2 进场 `{6,0}` 旗 0 ＋ `{6,2}` 旗 1 → 队头播完推进；`frame_step(screen, head_ended)` 返回 `FrameAction::{Keep,Switch}`）、`sequence_id_sets(&MdlxModel)`。
3. `crates/war3/src/menuflow/window.rs`：`Model3dState::switch_sequence`（`set_active_sequence`＋序列钟 `reset_at_phase_with_globals(…,0,…)`＋当帧重写姿态）、`Model3dState::new` 增 `initial_sequence`、`MenuApp.corner_seq` 带、每帧 `frame_step`→`Switch`、角层正交改 `ndc_z_unit_range(ortho_e0233(0,0.8,0,0.6,500,−500))`、`CORNER-ORTHO` 行改述、角层 ortho 注记改述。
4. `crates/war3/src/render/model3d.rs`：`Model3dRenderer::set_active_sequence`／`active_sequence`；`LAYER_DEFAULT_HOST_RECT_E0295`、`ortho_e0233`、`set_view_proj` 三处注记按 E-0306 契约 5／E-0304 事实㊳ 改述（「两条 z 约定并存」→「合成站被帧站覆盖」）。
5. `crates/war3/src/render/geoset_anim.rs`：模块头「序列选择=装载不选⇒SEQS[0]」范围收窄为**限背景模型**（E-0302 勘正落定）。
6. `crates/war3/src/glue/spritelayers.rs`：`FN_ALPHA_SETTER`／`BACKGROUND_ALPHA`／`BACKGROUND_COLOR_PREF_KEY`／`BACKGROUND_GATE_ARGS_ON`／`CORNER_STATE_ARGS`／`state_args`／`SpriteLayerFrame.alpha`／`color_pref` 注记族按 E-0303 第 70 轮＋E-0304 增补六 勘正（「alpha」→帧步长钳制使能/上限；「Color 偏好 RGB 读」标注作废；「精灵态位」→（个数,旗）序列请求栈参）。
7. `crates/war3/src/menuflow/assemble.rs`／`runtime.rs`：`CornerModelAssembly.seq_id_sets` 装配；`menuflow.rs`／`glue/mod.rs` 模块声明。
8. 测试 `crates/war3/tests/menu_corner_seq_e0306.rs`（新，7 例）。

**落码时按打印读数勘定的一处（契约外的必要收窄，非新取证）**：事实⑭「候选＝自身 id 集 ⊆ 请求 id 集」的纯子集读法被摘要 F2 的**环记录命中列表**证伪——请求 `{6,0}` 下裸 `Birth`[0] 也是子集，纯子集应双命中，而 F2 打印 `ids=[MainMenu Birth]`（单条）。改按「子集且取**最大基数**」落码后四条打印读数全部复现（`{6,0}`→4／`{6,2}`→5／`{2}`→3／`{2,4}`→1，时长 1.000／1.000／0.166／0.334 s）。事实⑭「`{stand,alternate}` 双命中」的叙述与本条互斥（同一纯子集读法下 `{6,0}` 亦应双命中），以打印读数为准、叙述登记未决（见档「未决」与消费注记）。

## 验证结果（实际输出；日志在 `.local/menu-corner-seq-20261201/`）

- **先红后绿**：落码前 T1–T8 不可编译（API 缺席）＝红；落码后 `menu_corner_seq_e0306` **7/7 绿**（`gate-cargo.log` 内该块 `running 7 tests` 全 ok）。落码中四次红→绿：T2 断言单边化（`(c[0]/c[3]+1)/2 - pct < 1e-5` 在 x=0.800 时恒过→改 `((…)-pct).abs() < 1e-5`）；T3 纯子集读法被 F2 环记录证伪（见「落码时按打印读数勘定」）；T7 深度二次换算（`ndc_z_unit_range` 已映满 [0,1]→改直读 `c[2]/c[3]`）；T4 深 1 弹出（改深 ≤1 返回 `None`，钳尾保持）。
- **编译**：`cargo check --workspace --all-targets` EXIT=0（`check3.log`，增量 1.41 s）。
- **全量门**：同参落盘 `cargo test --workspace > gate-cargo.log` → **EXIT=0，316 块 3203 passed／0 failed／0 ignored**。`./war3rs.ps1 test` 本体经 `Start-Process -NoNewWindow` 直写控制台，输出不可重定向（`gate-test.log` 0 字节；`gate-test-76.log` 仅脚本头尾 24 KB 无 test result），故正式数以同参落盘为准（本窗登记）。
- **基线对照**：317 块 3187/0/0（w44⑧ 收班门）出自隔离树基点 `839fe885`；本机 main 头 `ebc6d457` 已并入 w44⑧ 等他人块，块数与用例数不可逐块比——本窗以实跑 316／3203 为准。
- **窗口路径日志**（终包 `logs_final1.txt`，两层逐行可辨——本窗补 `layer=` 标识即为可辨）：
  - 装载：`SEQ-REQUEST layer=GlueSpriteLayerTopLeft|TopRight stage=load ids=[2] flag=0 … head=Some(3)`
  - 进场：`stage=mm-entry ids=[6, 0] flag=0 … head=Some(4) / ids=[6, 2] flag=1 … head=Some(4) depth=2`
  - 接续：`SEQ-CONTINUE layer=… from=Some(4) to=Some(5) depth=1`（两层各一行）
  - 正交：`CORNER-ORTHO layer=… z=[500,-500]→NDC−z/500 domain=[0,0.8]x[0,0.6] UI`
- **像素面**（离屏 800×600 PrintWindow 稳态帧；改前＝`readout/before_steady_a.t4_41.bgr`〔M4 包 `dc0a8189…`〕，改后＝`readout/final1.t13_00.bgr`〔终包〕；读数落盘 `readout-final.log`）：
  - **(c) 按钮间隙 luma**：29.4／85.4／89.9／102.9 → **92.7／93.6／98.1／111.0**（极差 73.5→18.3）；四隙 chroma 9.5／11.0／11.3／14.6 → 18.8／12.4／12.8／16.2（≤24 仍 gray-metal 档，无一格判 L）。按钮本体 y 带 luma 20.9／20.0／17.5／16.8 **逐位同**；btn5（y 498–522）14.7→12.4 略降（下角饰重排面，非按钮本体）——「按钮背景色不连贯」已消。
  - **(b) 右缘竖条**：x≥782（97.8% 屏宽）起列均值 RGB 24–48、chroma ≤3.4，直至 x=798（99.8%）仍低彩度灰（改前同列 (139,148,168) 系背景透出）——落屏宽 98.0–100%。
  - **(a) 可见集**：17 件（TopRight，含 G[02]–G[06]/G[08]）／7 件（TopLeft）／11 件（裸 Stand）由语料级机械核 T6 证；窗口路径按上述日志行核序列（不重复造像素级 geoset 计数）。
  - **全帧**：均 RGB (114.8,120.0,143.0)→(111.0,115.1,137.1)；bright 109,198→114,195；差分 >8＝128,521 px（26.78%），按 100 px 带 `[21393,13779,13045,13420,9826,17940,16763,22355]`——**差分不集中右侧 UI 带**：正交域由 [0,1]² 改 UI 0.8×0.6 会整体重排全部角层件（左缘条＋左右下角饰），非仅面板出现；此偏离任务书预期（「变化应集中右侧 UI 带」），如实登记不作掩饰。
  - 终包帧与验收帧 `readout/after3.t13_00.bgr` 差分 4,121 px（0.86%），限角层动画相位采样点差（Birth/Stand 相位），非内容差。
- **参考中央 4:3 裁剪读数**：参考图与用户原版截图不在本机（开工核对已登记）——**未做**，归他机／用户手动；本窗以改前/改后差分＋(a)(b)(c) 机械核替代。
- **残留偏暗**：右缘下部 y∈[460,560] 仍偏暗（改前同区亦暗，列均值含暗区致 `bar_columns` 的 ≥500 行判据返回空、改以 `barscan` 逐列剖面替代），未归因——未决沿留。

## 收班

- **提交**：`3cb870fa`（码＋测试＋登记 16 件：`glue/seqreq.rs`、`glue/{mod,spritelayers}.rs`、`menuflow/cornerseq.rs`、`menuflow.rs`、`menuflow/{assemble,runtime,window}.rs`、`render/{model3d,geoset_anim}.rs`、`tests/menu_corner_seq_e0306.rs`、`docs/evidence/e0306.md`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、菜单台账、本记录）。共享文档三份按 HEAD 字节构造增量 blob（`.local/menu-corner-seq-20261201/mk_blob.py`）：`EVIDENCE.md` 只含 E-0306 行（他窗 E-0250 行未入库）、`TRACKS.md` 只含第 37／140 行（他窗 TR-BATTLE 五行与插入行未入库）、`e0306.md` 为文末追加；提交后 `SKIP-WORKTREE-SYNC` 保留他窗在途编辑（盘面不动）。回读校验：本笔对 `docs/EVIDENCE.md` 差异恰 `-337 +337`、对 `docs/TRACKS.md` 恰 `-37 +37`／`-140 +140`、对 `e0306.md` 恰 +15 行。
- **推送**：`ebc6d457..3cb870fa` → `origin/main`（本窗独占写码面，推送不动他窗在途文件）。
- **终包**：提交后 `package-milestone` run1 EXIT=1（`previous=ab61365f…`〔改码期包〕→`current=21f51ab8…`；清单 `source-commit` 随提交变，预期）→ run2 EXIT=0 `REPRO previous=21f51ab8… current=21f51ab8… result=match`；`dist/menu-preview/menu_preview.exe` sha256 **`21f51ab89b26646bccaaa589c84e27826f32e65c7b918ffb2884bc783a3c6501`**，`manifest.txt` `source-commit=3cb870fad8ed493688245985733429cfe7f558bd`。
- **终包复验**（`readout/final2.t13_00.bgr`）：(c) 四隙 luma 92.8／93.6／98.1／111.0、按钮本体四行逐位同改前；(b) x≥782 列 RGB 24–47、chroma ≤3.4（与改码期帧 `final1` 逐列同）；全帧均 RGB (111.0,115.1,136.7)。终包帧对改前 125,580 px（26.16%）、对改码期帧 `final1` 19,143 px（3.99%，动画相位采样点差，限中带）。
- **出包环境注记**：`cargo fetch` 会拉 `windows_x86_64_gnullvm 0.53.1`（非本目标链）且本机代理对 rsproxy 返 504——改用 `CARGO_NET_OFFLINE=true` 出包（依赖缓存齐备，release 全量 1m48s），run1/run2 同参同哈希，不受网络抖动影响。
- **产物留存**：`.local/menu-corner-seq-20261201/`（驱动与读数脚本、`gate-cargo.log`、`pack-commit-run{1,2}.log`、`readout-final.log`、代表帧 `before_steady_*`／`after3.t13_00`／`final1.t13_00`／`final2.t13_00`）；`mk_blob.py`＝共享文档增量提交形（后续窗可直接复用）。
- **下一窗入口**：用户目测终包（`dist/menu-preview/menu_preview.exe`）；写码窗候选＝其余屏按屏序列编排（事实⑱ 逐屏消费）／接续门屏机制侧；取证窗候选＝候选基数规则定谳、选序体权重抽取（`FUN_6f1a2f40`）、退场站。
