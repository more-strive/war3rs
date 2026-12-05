# UPRES-W 任务记录（2026-12-05 开工，2026-12-06 收班）

- **窗口身份**：UPRES-W 纯消费写码窗（世界渲染线——消费 `docs/evidence/e0264.md`「增补：UPRES-EV 取证窗」节已定谳项 ②④⑤⑦⑧⑨⑩；零 REA job、零 War3.exe 启动/attach）。任务书＝`.zcode/plans/parallel-development-prompts-20261205c.md`「补位记录 › 补位一」〈UPRES-W〉。
- **开工基线**：
  - 开工 `git log -3 --oneline` 已跑（HEAD=`e4eac14d`）；会话中途他窗落库（UANIM-2：`81752543`／`47076e40`／`8d5d77ab`——`render/world_scene*`、`frame3d.rs`、`unit_anim/**`、`unit_attrs/**` 等，均非本窗文件面；共享文档 EVIDENCE/TRACKS/matrix 各自改了 E-0332/R104 行）。
  - **中途基点前移（2026-12-06）**：主线自 `8d5d77ab` 起又落 `ccf5be0c`（M-TEXT-2）／`ebc5265d`（HUD-W）等——`crates/` 共 29 文件、全在他窗文件面（game_hud／frameui／menuflow／glue），与本窗文件面零重叠。按「换基须整树」纪律：摘 `testdata` Junction（`cmd rmdir`＋`dir /S /AL` 零重解析点）→删旧树→`git archive d5d8787a` 重建→重挂 Junction（`Game.dll` sha256 复核 `e04d1716…`）。**定向验证全在重建树上实跑**；早期取红／转绿跑在 `8d5d77ab` 基树，仅作过程记录。
  - AGENTS.md 用户令段已重读（「多窗口开发不要全量跑」2026-12-05 令在库 `07ec75a9`——本窗只跑定向套件＋`cargo check --workspace --all-targets`）。
  - 目标二进制实测 sha256：`testdata/WarcraftIIIFrozenThrone/Game.dll`＝`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（只读辅助件 `dump_funcs.py` 逐跑断言；新套件 `game_dll()` 在场即核同一值）。
  - `python -I scripts/window_stage.py sentinel --fix`：clean（index == HEAD tree）。
  - 本机替代句已照办（`war3rs-window-common-prompt` 不在）：公共纪律以 AGENTS.md／docs/COLLABORATION.md／evidence/README.md／docs/EVIDENCE.md「登记格式」为准；本机记忆七份已读（parallel-window-coordination-gotchas／shared-doc-blob-eol-window-stage-trap／war3rs-window-m-test-race-traps／python-heredoc-edit-gotchas／reread-agents-orders-land-mid-session／brief-verify-list-item-by-item／isolated-tree-verify-traps），另读 `e0264-upres-ev-knife`。
  - 工场：`.local/upres-w-20261205/`（隔离树 `tree/`＝`git archive`＋`testdata` Junction；独立 `target/`；只读辅助件 `dump_funcs.py`／`mech_consts.py`／`mech_bytes.py`／`splice_bytes.py`／`run_suite.sh`／`run2.sh`／`crlf_norm.py`／`acc/*.py`；不入库）。
- **目标**：按 e0264.md 增补节把已定谳七项落成可执行转录——(a) 选圈半径乘链；(b) 玩家→TeamColor 索引站＋观察关系四色域＋双纹理槽；(c) 影名键定谳注记；(d) UberSplat 叠层句柄门序；(e) 分档链全式；(f) Tokenizer vt／SelectionCircle 普查锚入档＋CUnit vt 槽位勘误＋态值包装调用序。
- **证据 ID**：E-0264（面①–⑤、消费注记二、UPRES-EV 增补节）；上游只引不重取——E-0262 事实⑦（SelectionCircle 串 xref 39 站旧口径）、E-0310（CCommandBar 记录侧，本刀未触及）、E-0235（模型 22 臂，GEOA 未决③边界）、E-0095（ProfileInternal 原语 `FUN_6f18aff0/6f18b030/6f18afb0`）、E-0157（皮肤系统／`FUN_6f324ad0` 基名）、E-0332／E-0333（外观定义表族 `FUN_6f327020`：'portraitModelPath' [+0x38]／'uberSplat' [+0x48]／'shadow' [+0x4c]／'scaleFactor' [+0x54]；查表本体＝E-0333 H21 归 HUD-W）、E-0265（vt+0x88 早期勘误、`FUN_6f67bb90` 真设体）、E-0279 增补⑤（`FUN_6f653150` 七跳链锚＝`soundinfo::death_sound::CHAIN`）、E-0254（`FUN_6f666d50` 目标点原语）、E-0257（`0x6fbe4238=CGameState`）；消费中对读另引 E-0328（`FUN_6f1c4fe0`＝Player(cand) ALLIANCE_PASSIVE 位测试）、E-0213（`game+0x58+idx*4` 槽记录域）、E-0194（`[0x6fbe61ec]`＝TeamColor 面板当前对象）。
- **资源/REA 依赖**：零 REA job。验收向量＝`evidence/summaries/e0264b-emu.txt`（sha256 `2043292d00a01a110a0248aa2b883ed40d10e540092ed48161b66c413f9bdb27`）与 `evidence/summaries/e0264b-static.txt`（sha256 `b0464bdc136ecf5725a40bf44791f03da7ca24cebc0ed14654df76474d33a92d`），两值本窗实测复核＝UPRES-EV 任务记录登记值；新套件加载两摘要时断言同一对 sha256（LF 归一）。转录依据＝`evidence/parsers/probe_e0264b_{static,emu}.py`（未改、未重跑写盘）。控制流核对＝只读辅助件 `dump_funcs.py` 以既有 `Bin` 解析器（`probe_e0333_hudres_static`）线性解码 `probe_e0264b_static.py` `WHOLE_EXP` 已钉函数体，**17 体整函数钉（条数＋sha256 前 16）逐体 MATCH、零 MISMATCH**，指令流落 `.local/upres-w-20261205/pinned_funcs.txt`（下文 K1／D1–D7 所引指令地址逐条对该转储复核）。语料＝`testdata/WarcraftIIIFrozenThrone/Game.dll`（字节门，缺席即 skip-with-reason）。
- **实现范围**（文件面）：
  - `crates/war3/src/render/selection_circle.rs`（改写：`CircleShape{tier,variant}`、`shape_for(scale_x, scale_y, &ShapeProfile, local)`、`ShowInput{…, scale:[f32;2], profile}`；原 `thresholds: &[f32]` 字段撤除——唯一消费者＝既有套件，已同步）＋新子模块 `render/selection_circle/{anchors,radius,tiers,state_wrap}.rs`；
  - `crates/war3/src/render/team_colors.rs`（模块声明＋头注）＋新子模块 `render/team_colors/player_index.rs`；
  - `crates/war3/src/render/unit_shadow.rs`（⑩ 两锚常量＋读体注记更正＋头注）＋新子模块 `render/unit_shadow/ubersplat.rs`；
  - 新套件 `crates/war3/tests/battle_upres_e0264.rs`＋`tests/upres_e0264/{support,pinned_bytes,radius,color,splat_shadow,state_wrap,anchors_tiers}.rs`（24 项）；既有 `tests/selection_circle_e0264.rs` 按 K1 改向（逐处注明依据）；`tests/team_shadow_e0264.rs` 无受影响锚、零改动。
  - 不碰清单照任务书（`render/world_scene*`、`frame3d.rs`、`entity_render.rs`、`model3d*`、`world_runtime/unit_anim/**`、`world_runtime/unit_attrs/**`、`bin/game_client/*`、`game_hud/**`、`hudframes/**`、`menuflow/**`、`glue/widgets.rs`、`render/frameui*`、`render/terrain_*`、`render/anima/**`）——零改动。
  - 外观定义字段值（scaleFactor／uberSplat／shadow）一律显式输入；E-0333 H21（HUD-W）的查表本体与未提交文件零引用。

## 证据契约（写码前先落；逐项验收输入/预期）

| 项 | 契约（e0264.md 增补节原句的落法） | 验收来源 |
|---|---|---|
| (a) ② | `半径＝f32((GEAR·外观定义['scaleFactor'].+0x54)×2)`；查表未命中系数 1.0（`fld1`）；GEAR＝`FUN_6f02a2f0('SelectionCircle','ScaleFactor',0)` 双源 getter＝显式输入 | emu §1 定向 6 行（gear·scale·源→f32 小端字节）＋「23 例」计数 |
| (b) ④ | `FUN_6f324c90(slot)`：slot≥0x10→[0x6fbe6184]−1；game 缺／槽记录缺／[记录+0x264]==−1→slot 本身（落码后按 D6 细化：该支亦落取余）；否则 mod。消费链 `FUN_6f31f0d0(idx,fallback)` 回退门＋四关系色域→`FUN_6f339390` 双纹理槽（槽 1／槽 2） | emu §2 11 例（探针 `sec_coloridx` cases 表机械解析）＋§2 式句常量；四色域地址＝e0264.md ④ 句 |
| (c) ⑩ | 影名＝外观定义表键 `'shadow'@0x6f98a958` 节点 `+0x4c` | 静态探针 STRS 表（串↔VA）＋Game.dll 串字节门 |
| (d) ⑦ | `FUN_6f65a0f0`：清旧→'uberSplat' 节点+0x48 门→目标点→创建→写 unit+0x2d0；配置缺→只清旧 | emu §4 PASS 句（0xBEEF0001／实参 1／{1,2,3}） |
| (e) ⑨ | max(scaleX,scaleY)→'NumSizes' 档数→逐档 'Size%02d' 阈值首超即档→'Texture%s%02d'（Dotted 实参）→安装；档值与纹理名显式输入 | 静态 §11 两 PASS 句＋STRS 格式串字节门；循环语义＝已钉函数体指令流（见下「勘误候选 K1」） |
| (f) ⑧⑤ | Tokenizer vt=0x6f98a548 单槽 dtor `FUN_6f31e790`；SelectionCircle 串 45 站／31 宿主；CUnit vt 槽 +0x88=FUN_6f653150（态值包装）／+0x8c=FUN_6f67bb90（真设体，态值域 unit+0x2e0）；`FUN_6f6a0b10` 调用序 | 静态 §2／§5／§6 PASS 行机械解析＋Game.dll 虚表/RTTI/dword 引用字节门；emu §5 调用序 PASS 句 |

## 消费窗读数（自已钉函数体字节；与增补节叙述对读）

以下均为「已钉函数体（整函数钉 MATCH）的指令流直读」，不投 job、不改探针；与增补节叙述的出入逐条标注（K1 为对既有**产品转录**的勘误候选——增补节 ⑨ 句字面无误；D1／D5／D7 为对增补节句或探针表的勘误候选，归取证窗）。全文落 `e0264.md` 消费注记三。

- **K1（勘误候选——既有产品转录方向读反）**：`FUN_6f703a70` 分档循环＝`6f703b02 movss xmm0,[ebp-0x218]`（阈值 `Size%02d`）→`6f703b0a comiss xmm0,[ebp-0x210]`（`max(scaleX,scaleY)`）→`6f703b11 ja 6f703b1a`（**阈值 > m 即档**）→`6f703b14 cmp esi,edi; jl`（`i < 档数−1`，末档恒缺省 `档数−1`，`6f703ac2 lea edi,[eax-1]`）。既有 `selection_circle::shape_for`（w25 R3 消费刀）写成 `m > 阈值`＋降序示意表——与字节方向相反，且任何表序都不等价（例：阈值 20/40/80、m=10 ⇒ 引擎档 0；旧式任何表都得不出档 0 与档 2 同时正确）。证据句「阈值首超即档」字面与字节一致。**本刀按字节改向**（产品＋既有套件向量，逐处注明依据）；执行台对拍未做（本窗零取证）——登记给取证窗：`FUN_6f703a70` 分档比较方向 `uc_emu32` 向量。
- **D1**：`FUN_6f31f0d0` 回退门比增补节 ④ 句多两道——`6f31f0fe test ebx,ebx; je`（game 缺→fallback）与 `6f31f10d cmp esi,0x10; jae`（本机槽 ≥0x10→fallback）；本机槽取自 `u16[game+0x28]`（`6f31f106 movzx esi, word ptr [ebx+0x28]`，增补节写「取本机槽 FUN_6f32df50」——`FUN_6f32df50` 实为对**本机槽记录**的调用（`6f31f120`，结果非零才进扫描），本机槽号读在 `game+0x28`）。
- **D2**：观察者扫描形状＝`for i in 0..0xc`（`6f31f14b cmp esi,0xc; jb`），命中条件＝`FUN_6f1c4fe0(game, idx, i)≠0 ∧ FUN_6f1c4fe0(game, i, idx)≠0`（两次调用实参对调：`6f31f130 push esi; push edi` 与 `6f31f13d push edi; push esi`），命中→`FUN_6f324c90(i)`（`6f31f163`）；扫描前置门＝`FUN_6f32df50(本机槽记录)≠0`（`6f31f127 je 6f31f153` 跳过扫描）。
- **D3**：`FUN_6f6a0b10` 内第二读 `vt+0x64` 实参＝`movzx eax, byte ptr [esi+0x24]`（`6f6a0b64`，字节零扩展；增补节写 `[u+0x24]`）；`FUN_35a2f0` 之后三体 `FUN_6a7730/6a7760/6a7700` 调用前本体**不重置 ecx**（`6f6a0b3f mov ecx,eax` 后仅 `6f6a0b41 call 0x6f35a2f0`，其后直落 `push/call`）——其 this＝`FUN_35a2f0` 返回时的 ecx 留存值（执行台替身不改 ecx，故记为链值 r1；真体是否保全 ecx 未证）。
- **D4**：`FUN_6f326810`／`FUN_6f326210` 查表未命中（`test eax,eax; je`）时返回 0（空值），命中取 `[eax+0x48]`／`[eax+0x4c]`；`FUN_6f65a0f0` 的门是 `test edi,edi`（**返回值非零**，未命中与字段 0 同归「只清旧」）。
- **D5（增补节一句与字节有出入——未落码，登记给取证窗）**：增补节 ④ 末「变体 FUN_6f3266d0（经 FUN_6f324c90 直接取 TeamColor[i]，FUN_6f3266e0=unit→FUN_6f324c90 壳）」——已钉字节：`FUN_6f3266d0` 体首为 `call 0x6f31f0d0`（非 `FUN_6f324c90`），再 `[0x6fbe6188][eax*4]`；`FUN_6f3266e0` 为 `call 0x6f324c90` 后以结果作 edx 尾跳 `FUN_6f3266d0`（ecx 穿线来源未读）。两变体入参语义未落码，仅留地址锚 `player_index::FN_VARIANT_RESOLVE_TO_NAME`／`FN_VARIANT_SLOT_TO_NAME`。
- **D6**：`FUN_6f324c90`「槽本身」支——`6f324cbf mov eax, esi`（game 缺／槽记录缺／记录色 −1 三路汇合）直落 `6f324cc1 xor edx,edx; div [0x6fbe6184]`，结果＝`槽 mod 族计数`；摘要句「→slot」在族计数 16 下同值。族计数 0 且走该支＝引擎 div 零（#DE，不在建模集）——产品 `team_color_index` 以断言显式拒绝（套件 `color_index_emu_cases` 末段）。
- **D7（静态探针 CITES 表——探针未改，登记给取证窗）**：`probe_e0264b_static.py` 的 CITES 表记 `(0x6F3393AD,"push 1")`；该表无消费者，且地址偏 2——真 `push 1`＝`0x6f3393ab`（`0x6f3393ad`＝`lea esi,[eax*4]`）。套件字节门按真地址钉。

## 未决项与洞登记（地址＋所需输入输出；不投 job、不猜值）

| # | 洞／沿留 | 地址／范围 | 所需输入→输出 | 本刀处置 |
|---|---|---|---|---|
| 1 | 槽记录判据体未读 | `FUN_6f32df50` | 输入＝槽记录指针（`[game+0x58+idx*4]` 解引用）→输出＝非零判据的来源字段 | `resolve_color_index` 在本机槽记录缺时返 `None`；扫描前置门取视图 `SlotRecord::local_flag`（显式输入） |
| 2 | 两变体入参语义（D5） | `FUN_6f3266d0`／`FUN_6f3266e0` | 两体逐句＋`6f3266e0` 的 ecx 来源→TeamColor 名变体的调用契约 | 仅地址锚 |
| 3 | Profile 管理器初装与盘上源文件 | `[0x6fbed44c]`；`[SelectionCircle]` 节 | 初始化体与源文件路径→`NumSizes`／`Size%02d`／`Texture%s%02d` 真值 | `ShapeProfile{num_sizes,sizes}` 显式输入，不造缺省值 |
| 4 | 分档链调用站实参 | `FUN_6f703a70` 调用方 | scaleX／scaleY／Dotted 实参（param_2）的构造→逐单位形状 | `shape_for(scale_x, scale_y, &ShapeProfile, local)` 显式输入 |
| 5 | 清旧体 | `FUN_6f677720` | 体逐句→叠层释放／可见性门语义 | 替身 IO `UberSplatIo::clear_old(unit)` |
| 6 | 态值包装链八体真体语义 | `FUN_6f187220`／`6f35a2f0`／`6a7730`／`6a7760`／`6a7700`／`33def0`／`6a1200`／`1870f0` | 逐体 I/O 契约；`FUN_35a2f0` 是否保全 ecx（D3） | 替身 IO `StateWrapIo` 只记序 |
| 7 | SelectionCircle 键族逐站语义 | 45 站／31 宿主（`anchors::SELECTIONCIRCLE_CENSUS_HOSTS`） | 逐站键名与消费面→选圈数据表全貌 | 仅普查锚（站数／宿主／五宿主站数，Game.dll 字节门） |
| 8 | 六全局写方（运行期值） | `[0x6fbe6184]` 族计数、`[0x6fbe61ec]` 面板当前对象、`[0x6fbe62f0..62fc]` 四域值 | 初始化体／写站→运行期真值 | `ColorIndexEnv` 六字段显式输入 |
| 9 | GEAR 双源真值 | `FUN_6f02a2f0('SelectionCircle','ScaleFactor',0)` | 注册表／Profile 文档两侧真值（E-0157 域） | `gear` 显式输入 |
| 10 | 本刀勘误候选的对拍／裁决 | K1 执行台对拍；D1 措辞；D5 句出入；D7 探针表 | 取证窗 `uc_emu32` 向量＋增补节句／探针表勘误 | 已落 `e0264.md` 消费注记三，归取证窗 |
| 11 | 不在本刀的已定谳／未定位项 | ⑥属性提供者发布体（已定谳未消费）；①血条发射体、③GEOA 施加体（未定位维持） | — | 不造占位 |

## 接线点登记（屏上接线不在本刀——文件面 UANIM-2 在途）

| 接线点 | 产品入口 | 所需输入（显式） | 输出／落点 | 缺口 |
|---|---|---|---|---|
| W1 选圈显示 | `selection_circle::shape_for`→`SelectionCircles::show(ShowInput)` | `gear`（GEAR 双源 getter）；`appearance_54`（外观定义 'scaleFactor' 节点 +0x54，查表＝E-0333 H21）；`scale:[f32;2]`；`profile: ShapeProfile`；`local: bool`（Dotted 实参） | `CircleShape{tier,variant}`→`size_key()`／`texture_key()`→既有语料查找 | 洞 #3／#4／#9 |
| W2 选圈半径 | `radius::selection_radius(gear, appearance_54)` | 同上 `gear`／`appearance_54` | f32 半径（圆几何缩放输入） | 洞 #9；查表本体 |
| W3 队色纹理槽 | `player_index::apply_team_textures(&TeamColorAssembly, idx, fallback, &ColorIndexEnv)` | 总装产物（既有 `assemble`）；`idx`／`fallback`；`ColorIndexEnv`（族计数、面板当前对象、四域值、game 视图：本机槽／槽记录色与判据／`FUN_6f1c4fe0` 命中对） | `TeamTextureSlots{index, team_color, team_glow}`→模型纹理槽 1／2（`FUN_6f186f40` 域） | 洞 #1／#2／#8 |
| W4 态值包装 | `state_wrap::state_wrap`／`slot88`（替身 IO trait） | `StateWrapUnit{[u+0x28] 容器, [u+0x24] 字节}`；`a`／`b` | 调用序（`vt+0x8c(4,0,0)`、`FUN_1870f0(容器,5)`）与态值域 `[unit+0x2e0]`（`FN_STATE_SETTER`） | 洞 #6 |
| W5 UberSplat 叠层 | `ubersplat::refresh(unit, cfg_value, &mut slot_2d0, io)` | `cfg_value`（外观定义 'uberSplat' 节点 +0x48，查表＝E-0333 H21）；当前句柄 | `[unit+0x2d0]`＝新柄；IO＝清旧／目标点（E-0254）／创建 | 洞 #5；刷新体 `FUN_6f65a0f0` 的调用节奏 |

## 验证结果（定向口径；**全量未跑——多窗口令**）

- **取红**（隔离树基 `8d5d77ab`＋套件，`log_red.txt`）：`cargo test --test battle_upres_e0264` `EXIT=101`、编译错 19 条——17 条＝产品缺失（模块／函数不存在），2 条＝底座自身缺陷（测试侧生命周期标注，当场修）。
- **转绿过程**（同基树）：`log_green1` 8 条测试侧编译错（漏导入／路径／类型）→`log_green2` 12 过 12 败——12 败逐条审毕**全在测试侧**（互盟扫描场景取了本机↔idx 对、`team_color_index` 取余期望值、摘要句 FUN 令牌数、PASS 句 `/6f667b40` 简写无前缀、探针首处 `gm + 0x28` 非数组基、RTTI 名内联于 TD+8 等），产品零改动→`log_green8` 24/24。带 `--nocapture` 复跑留证：`E0264 Game.dll present: sha256 OK, 13187048 bytes`、`E0264 pinned bytes 229 rows in 14 host bodies`（字节门非空过）。
- **定向验证（隔离树＝`git archive d5d8787a`＋本窗文件面＋`testdata` Junction、独立 target；`run_suite.sh --no-fail-fast`）**——逐二进制实数：

  | 二进制 | 过/败 | | 二进制 | 过/败 |
  |---|---|---|---|---|
  | `battle_upres_e0264`（新） | 24/0 | | `model_palette_e0260` | 5/0 |
  | `selection_circle_e0264` | 2/0 | | `render_w19_ribb_geoset_prefs` | 6/0 |
  | `team_shadow_e0264` | 8/0 | | `render_shore_light_ribb_w17` | 5/0 |
  | `world_scene_e0249` | 5/0 | | `render_terrain_w13_e0300` | 7/0 |
  | `world_scene_e0281` | 4/0 | | `render_world_hud_combined` | 4/0 |
  | `world_scene_threemaps_e0282` | 2/0 | | `evidence_index_format` | 5/0 |
  | `entity_render_e0235` | 9/0 | | **合计 14 个二进制** | **95/0** |
  | `entity_model_binding_e0229_e0235` | 9/0 | | | |

  任务书点名 13 套件逐项勾对齐全；域套件按 grep 取全＝触及三模块的测试二进制仅 `selection_circle_e0264`／`team_shadow_e0264`（其余命中为 `new`／`clear` 类通用名或任务板状态的同名字段 `team_colors`，非本域）。另 lib 单测 `render::selection_circle` 过滤 3/3（`log_h5`）；`cargo check --workspace --all-targets` `EXIT=0` 零错（1m23s；警告均既有、本窗文件面零警告，`log_h4`）。驱动误调一次如实记：旧脚本无 lib 模式时把 `lib` 当测试名（`log_h3` `EXIT=101`＝`no test target named lib`，非测试红），随后以 `run2.sh lib` 模式实跑得上述 3/3。
- **最终文档态复验**（五份文档 blob 同步进隔离树后，`log_final1`）：`battle_upres_e0264` 24/0、`evidence_index_format` 5/0（对含本窗 E-0264 行增量的 EVIDENCE blob 实跑：334 行对 334 头、开发列单段 41 字、增补列各段 ≤41 字）、`selection_circle_e0264` 2/0。
- **格式与行尾**：19 个触及源文件单文件 `rustfmt --edition 2021 --check` 全过；盘面行尾统一 CRLF（blob 仍 LF）。
- **主目录触及面 `cargo check`**（主工作树＝HEAD＋各窗在途＋本窗文件）：`cargo check -p war3 --lib --test battle_upres_e0264 --test selection_circle_e0264 --test team_shadow_e0264` `EXIT=0` 零错（17.98s；`log_maincheck.txt`）；20 条 lib 警告全在他窗文件（`attack_chain/supplement_one.rs`、`menuflow/runtime.rs`、`unit_decay.rs` 等），本窗文件面零警告。
- **全量未跑（多窗口令）**：未跑 `./war3rs.ps1 test`／`build`、`cargo test --workspace`。

## 账目落点与收班核对

- `docs/evidence/e0264.md` 文末「消费注记三」（落码面／K1／D1–D7／槽位勘误入档／沿留与洞／验收）——盘面按字节追加、保持 LF。
- `.zcode/plans/worldrender-parity-ledger.md` 文末「w44 第⑳轮（2026-12-06）＝消费刀：…」。
- `docs/EVIDENCE.md` E-0264 行：开发列＋增补 token（不新增行、计数头不动）——HEAD blob＋仅本窗增量（`PATH=BLOBFILE`；HEAD blob 混合行尾逐行保留）。
- `docs/TRACKS.md` 三处：「台账末节索引」世界渲染行末节句前置第⑳轮／TR-BATTLE 节新增「已落码（世界渲染台账 w44 第⑳轮…）」一项／TR-RENDER·TR-ASSET「前沿与下一入口」各一句；对局行（轨道总览 TR-BATTLE 行）不动——HEAD blob＋仅本窗增量（唯一 CRLF 行保留，CR 字节数不变）。
- `docs/matrix.md` 单位呈现链行：开发列同步＋消费注记三摘要——HEAD blob＋仅本窗增量。
- 本记录。提交号不自引，以 `git log -- .zcode/plans/worldrender-upres-consume-20261205.md` 为准。
- 收班核对清单：重读 AGENTS.md 用户令段＋`git log -3 --oneline`→`python -I scripts/window_stage.py sentinel --fix`→按当时 HEAD 重建五份文档 blob→`python -I scripts/window_stage.py commit`（源文件按路径；五份文档 `路径=blob文件`；不用 `git add -A`／裸 `git commit`）→`git show --stat` 回读核对文件数与零卷入→摘 Junction（`cmd //c rmdir …\tree\testdata`＋`dir /S /AL` 零重解析点）后清隔离树，保留 `.local/upres-w-20261205/` 日志与辅助件。
