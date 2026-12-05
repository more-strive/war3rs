# HUD-W2 任务记录：E-0333 增补（HUD-EV2）落码契约 C1–C6 与勘误候选 K6／K7 消费（tooltip 四盖构建／维护文案真键名／观察者路／小地图基矩阵·点击·相机移动／肖像装载链与 'lga+' 解析）

- 窗口：HUD-W2（纯消费写码窗，对局线；派工档 `.zcode/plans/parallel-development-prompts-20261205c.md` 第十二批·补位九）
- 开工：2026-12-06；零 REA job、零 War3.exe 启动／attach、零探针与摘要改动
- 状态：**已收班**（五段 A–E 同窗落码合为一刀提交；可选段 F 未做——§13／§14 证据未闭面同前，登记沿留）

## 一、目标

逐字消费 `docs/evidence/e0333.md`「增补（HUD-EV2，…对局台账 R107）」节的落码契约 **C1–C6** 与勘误候选 **K6／K7**，接上 HUD-W（对局台账 R106，提交 `ebc5265d`）留下的未接项。五段：

- (A) C2＋K7 维护文案真键名——四键构造与缺键回退；`FUN_6f090b00` A 表优先 B 回退；接入 `upkeep::text_plan` 查表闭包；解除 HUD-W 的 H3 源码红线（改「键名恰为 C2 四键族」正面断言）。
- (B) C1 tooltip 四盖构建体——分派／公共门／四支／税率链／尾段；与 `stations::tooltip_rebuild` 触发条件衔接。
- (C) C3 观察者路——`FUN_6f24a890` 玩家名惰建→`FUN_6f2a2540` 截断；与 HUD-W `observer_name_text` 并入。
- (D) C4＋K6＋C5 小地图——基矩阵五项式＋整链壳＋合成段乘序（K6）＋点击体＋相机移动体。
- (E) C6 肖像——装载链九步＋`'lga+'` 池双表＋三字段域＋相机通道回调＋选择→脏链（只落调用序与字节门）。

不在本刀（证据未闭，不造占位）：屏上发射（tooltip 帧本体、建帧体 `FUN_6f397b60`、格式文本写站 `FUN_6f0c1020`）、小地图 u,v 产生方与派发者／`FUN_6f0d2370` 转录／Draw 调用序／绘制管线、肖像条几何／变体查询体内部／`+0x260` 忙位写方、阈值表两源注册表身份、`[0x6fbb8248]` 与税率缺省表运行期取值（⑦配方只写不执行）。

## 二、开工核对

- `git log`：开工时 HEAD=`62c27715`（INPUT-W R110 已落）→`f240f54c`（ATTRPUB-W R109）→`d968a28c`（UPRES-W w44⑳）。任务书原文「开工时 HEAD 末节 R108」已过时：对局台账现末节＝R110（本刀新节＝R111）。收班前 HEAD 又前移（菜单出包窗三笔纯文档 `a66657ee`→`cef87ccb`→`673976fe`）——共享文档按 HEAD blob 重建差量处置（见九）。
- 工作树在途件（只读不碰）：`docs/EVIDENCE.md`（他窗在途底稿）、`docs/evidence/{e0262,e0310}.md`、`tests/common/native_ledger.rs`（他窗取证窗）；`menuflow/**`、`render/frameui/**`（菜单消费窗）；`world_runtime/unit_anim/**`（UANIM 窗）。与本窗文件面零交集；提交时逐件核不卷入。
- 目标二进制：Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（三 emu 摘要首行 `[PASS] Game.dll sha256 = 基线`；套件身份钉＋字节门读档逐跑校验）。
- 三 emu 探针 `--check` 与在档摘要逐字节一致：tooltip-emu OK／minimap-emu OK／portrait-emu OK（套件身份钉另以 LF 归一 sha256 六摘要逐字节校验＝`evidence_identity` 测）。
- 六摘要 LF 归一 sha256（身份钉，E-0333 增补节表）：tooltip-emu `513ce136…c816beaa6`、tooltip-static `bd47b89f…fbcd70140`、minimap-emu `006c5518…985815b488`、minimap-static `67b1c85d…36209694b84d8`、portrait-emu `8f74bcb8…18fe8`、portrait-static `57513383…2e970c`。
- **文档侧计数张力（登记不裁改）**：增补节表 tooltip-static 行写「148/148」，在档摘要尾行＝「断言 146/146」——套件尾行钉取 146（身份钉以摘要字节为准）；归属取证窗勘酌。

## 三、证据 ID 与依赖

| 证据 | 用途 | 本窗关系 |
| --- | --- | --- |
| E-0333 增补节（HUD-EV2，R107 `3466dde8`）＋三 emu 摘要＋三 static 摘要＋六探针 | C1–C6 契约、K6／K7、未决①–⑨、⑦配方 | 唯一被消费面 |
| E-0333 原面 H1–H21（HUD-W 已落，R106 `ebc5265d`） | 增量基座（read_chain／food_cap／upkeep／stations／minimap 三叶／portrait 软浮点·SetUnit 复用） | 只引不改行为 |
| E-0209／E-0255／E-0264（UPRES-EV 收窄指针）／E-0314 | 上游对局 HUD/肖像域 | 只引不重取 |
| E-0279 增补⑤（句柄链同族）／E-0259④（状态位域同域） | C6 三字段域归属的域锚 | 只引 |
| E-0294 事实④（GlobalStrings 语料锚）／E-0246 事实①（getstr 双表） | C2 键值语料与查表序既有面 | 只引；`glue/getstr.rs` 只消费不改（查表序核验一致，见六） |
| E-0130（MPQ 链序）／E-0011（FDF 域） | 语料生效档背景（测试域构建同 getstr 例） | 只引 |

资源／REA 依赖：无新 job；无新资源解析（键值原文取 static §6 逐字节钉的语料面）。

## 四、证据契约（写码前先立；落点＝`crates/war3/tests/battle_hud_e0333b.rs`）

| 契约 | 要点 | 验收 | 落点 |
| --- | --- | --- | --- |
| C1 | 四盖分派（+0x134/+0x138/+0x13c/+0x140）；门（tooltip 帧空／本机槽记录空 ⇒ 全静）；黄金/木材支（格 /10＋`'%s %d'`＋UBERTIP 行3、行2=NULL）；食物支（`'%s %s%d/%d%s'`＋超载色；行3＝UBERTIP_SUPPLY〔0x6f3ac773 字节引证〕）；维护支（档文案＋两税行＋INFO/WOOD 环三停）；税率链（十元缓存＋乘数＝显式输入）；尾段（7 栈参、空缓冲⇒NULL、`[tip+0x90]=1`、`[bar+0x158]=1`、`[bar+0x15c]=盖`） | tooltip-emu §1–§4＋static §2/§3 | `game_hud/resources/tooltip.rs` |
| C2 | 四键构造（档 0/1→NONE、2→LOW、3→HIGH、≥4→`sprintf(buf,0x104,"UPKEEP_HIGH%d",档−2)`）与回退（HIGH＋`" %d"`）；`FUN_6f090b00` A 优先 B 回退＋查表序 | tooltip-emu §5＋static §2/§6 | `game_hud/resources/tooltip_keys.rs` |
| C3 | `FUN_6f24a890` 惰建（名字域空 ⇒ PLAYER＋`" %d"`×(槽+1)）→`FUN_6f2a2540` 截断 | tooltip-emu §6 | `game_hud/resources/tooltip.rs` |
| C4 | `FUN_6f1a85a0` 五项式（float32 逐步舍入）；`FUN_6f1a9110`＝基×(1.0f/f)；`FUN_6f0d3340` 壳 op 序；**6f1a8330 体未转录＝基显式输入** | minimap-emu §1–§2＋static §1/§3 | `game_hud/minimap/base_matrix.rs` |
| K6 | 合成段乘序四式＋操作数链 19 站——只有字节级定谳：落乘序式与钉值，不造预期值 | minimap-static §2 | 同上 |
| C5 | 点击体（`[evt+0x10]==1` ⇒ 拾取；恒跑刷新链）与相机移动体（0x10065→PanCameraTo 返 1；0x50064→尾跳返 1；否则 0） | minimap-emu §3–§4＋static §3 | 同上 |
| C6 | 装载链九步（路径 0 全静）；`FUN_6f037350` 池双表；相机回调通道 6／5（op 面）；选择→脏链（调用序与字节门：E8 30／dword 1@0x6f98c418／2 站） | portrait-emu §1–§2＋static §1–§3 | `game_hud/portrait/{load_chain,handle_pool}.rs` |

## 五、范围与红线（照任务书）

- 只消费带对拍断言的结论——「线索级」「静态读数」「未对拍」不落行为码；合成段只有字节级定谳＝落乘序式与钉值、不造预期值。
- 不碰清单（全部未触，`git status` 逐件核）：`glue/**`、`fdf/**`、`render/**`、`menuflow/**`、`render/frameui/**`、`font/**`、`game_input.rs` 与 `game_input/**`、`world_runtime/**`、`hudframes/**`、`script_runtime/**`。
- `bin/game_client/session_hud.rs`：**终态零 diff（未触）**——该文件现消费 `resource_readout`／`game_result_code`；C1–C6 皆为纯核模型，屏上帧承载仍缺（无接线点），接线归下一刀（披露于此）。
- 屏上发射一律不造帧／quad；运行期取值只写配方不执行。
- 共享文档他窗在途改动只读不碰；提交走 HEAD＋仅本窗增量 blob（EVIDENCE.md 用 PATH=BLOBFILE）。

## 六、实现范围

- **新子模块五件**：`game_hud/resources/tooltip_keys.rs`（四键族 `key_name`＋`L10n{a,b}` 双表 `lookup`＋`LookupQuery` 查表序记录＋`texts` 闭包产品面）；`game_hud/resources/tooltip.rs`（`build` 四盖构建＋`cover_branch` 分派＋四支＋`tier_text` 引擎形单轮文案面＋`observer_name` 惰建＋`sprintf`〔%d/%s/%% 严格面〕＋`TooltipOp` 调用记录）；`game_hud/minimap/base_matrix.rs`（`CameraState`／`scalar_f` 五项式／`basis_scaled`／`base_matrix` 壳＋`BaseOp`、`Slot`／`MUL_CHAIN` 五步乘链／`composite`（K6）／`click_body`／`camera_move`＋两 op 面）；`game_hud/portrait/load_chain.rs`（`LoadChainOp` 九步＋`load_chain`）；`game_hud/portrait/handle_pool.rs`（`HandlePool`／`resolve`＋`CamCbOp`／`camera_cb6/5`＋选择→脏链与 Detail 分派/图标锚常量）。
- **接线（既有文件只加声明行与改注）**：`resources.rs`（两声明行＋「本窗未消费」句改「HUD-W2 已消费＝tooltip/tooltip_keys」）；`minimap.rs`（声明行＋阻塞分支句改注＋验收句加 b 套件）；`portrait.rs`（两声明行＋阻塞分支句改注）；`upkeep.rs`（键名面句改「已接入 tooltip_keys」＋两模型一致性句）；`stations.rs`（tooltip 构建体句改「构建面＝super::tooltip」两处）。行为零改动（改动前 lib 全测基线不变——`game_hud_session_e0255` 6/6 等）。
- **测试**：新套件 `crates/war3/tests/battle_hud_e0333b.rs`（12 测）＋`battle_hud_e0333b_pins.rs`（字节钉表，`cite_hud2.py` 本地工场生成——复用 `probe_e0333_hudres_static.Bin` 同解码例读真字节；勿手改）；`battle_hud_e0333.rs` 只改被 C2 过时化的三处（头注占位标签句／H3 末段红线断言→正面断言／`tooltip_keys` import），逐处注明依据。
- **C2 查表序对拍（只消费不改 glue）**：`glue::getstr::GetStringTables` 主表 `0x6fbb9cd4` 优先（miss 或值空）→回退表 `0x6fbb9cac`＝增补 A→B 同表同序（E-0246 事实①）；套件文本逐值对拍四例（A 命中／HIGH／B 独有键／双 miss）＋B 独有键键序两查断言。A／B 串表**内容归属**＝E-0246 未决②维持——产品 `L10n{a,b}` 两域显式输入，不指派内容。
- **`FUN_6f037350` 负路槽值定谳（消费中发现的措辞张力）**：增补节「负路槽==−2 ⇒ 0——两路极性相反」的措辞指汇编分支极性（低路 `cmp slot,−2; je 续行`、负路 `cmp slot,−2; jne 归零`），**行为面两路同向：槽值≠−2 ⇒ 0**。本窗按 47 条整函数钉体逐句本地解码复核（`cite_hud2.py` 同基建，零新 job——钉体已在库）；emu §2 七例全合；产品两路同式；套件加 emu 未覆盖注例（负路槽≠−2 ⇒ 0）。
- **C4 有意口径**：`FUN_6f1a8330` 基构建体（68 条整钉）体未转录——`base_matrix` 以基构建体显式输入承载；emu §2 整链黑盒向量（4 例首元 %.6g）在档不复现（没有执行台向量的不造预期值）；`scalar_f` 对独立 oracle（探针 m_scalar 逐式转录）12 例逐位。
- **K6 处置**：`MUL_CHAIN` 五步乘链常量（①M(0x6c0)×M(0x678)→暂存、②M(0x6e4)×①→+0x72c、③M(0x69c)×M(0x708)→+0x750、④M(0x654)×③→+0x774、**⑤S×M(0x708)→+0x798**）＋`composite` marker 矩阵对拍（乘序写反必红）；操作数链 19 站字节钉（SITE_PINS）；无执行台向量不造预期值。
- 本窗自纠（测试先红后绿实录）：红＝锚解析七处（`quoted` 尾引号锚式／`；实测`与`（实测`两变体／b'' vs '' 两体／档 4 附加键值锚）＋E8/dword 扫描 VA 域换算（`sec.virtual_address` 是 RVA，VA=base+RVA）＋`camera_cases` 多吞一层 `[`＋`DETAIL_PUSHES` 元组型别＋identity 缩写哈希只 tooltip-static 有＋`DETAIL_PUSHES` 宿主域补 `FUN_6f352bf0` 整函数域＋`sprintf` 抽查首条实为 WOOD 支——逐处修正后 12/12。

## 七、未决与登记（证据洞；不投 job、不猜值）

1. **屏上发射全支**：tooltip 帧本体／资源条四文本帧承载（建帧体 `FUN_6f397b60` 产品化）／格式文本写站 `FUN_6f0c1020` 契约——本刀模型只产文本、色值与调用记录，不造帧。`session_hud` 无接线点（零 diff，披露于五）。
2. 小地图：u,v 产生方与布局帧树派发者；`FUN_6f0d2370` 转录与裁剪语义（308 条钉在库）；Draw 调用序执行台；地形图/单位点/视野遮罩绘制管线。`world_aux::MinimapState::ping` 的矩阵输入来源仍无证据闭合——未接（沿守 HUD-W 处置）。
3. 肖像：肖像文本刷新门与条几何；变体查询体（`FUN_6f57b710`→`FUN_6f46f440` 内部）；SetUnit `+0x260` 忙位写方；通道读 `FUN_6f18ead0` 语义（op 面承载）。相机回调的变体键使用面＝op 记录（通道 5 覆盖缺省 `[esi+0x30]`）。
4. 税率运行期值：`[0x6fbb8248]` 与两缺省表 `0x6fbb80e8/0x6fbb8110`——⑦配方只写不执行（本窗零 War3.exe、零 attach）；产品＝显式输入。
5. 阈值表两源 A／B 的注册表对象身份（H2／H3 沿留）；行选择子 `[0x6fb592f0]` 上游已证未转录（`FUN_6f029470` 链在库，模型仍取显式输入）。
6. A／B 串表内容归属（哪些键入 profile 键域、哪些入 FrameDef.toc 串档）＝E-0246 未决②维持。
7. E-0333 §13 显隐臂／§14 对话框刷新（可选段 F）——本刀未消费（前五段落定后余力不足；证据面同 HUD-W 处置）。
8. 文档侧计数张力：增补节表 tooltip-static「148/148」vs 摘要尾行「146/146」——登记于任务记录二、消费注记二；归属取证窗。
9. 合成段 S 对角块布局（`[+0x20c,+0x210,ebp−0x78,ebp−0x4c]×256.0` 8 字节步距）只有字节引证——产品以 `CompositeInput::s` 显式输入承载，不落构造式；`FUN_6f1a8330` 体转录沿留（整函数钉在库）。
10. 世界血条发射体（E-0264 未决①）不在本窗范围。

## 八、验证结果（定向口径；全量未跑——2026-12-05 12:15 用户令「多窗口开发不要全量跑」）

隔离树＝`.local/hud-w2-20261206/tree/`（`git archive 62c27715`＋本窗文件＋docs 增量＋EVIDENCE.md HEAD-blob 重建件＋testdata Junction＋独立 `CARGO_TARGET_DIR=.local/hud-w2-20261206/target`＋`CARGO_NET_OFFLINE`；收班摘 Junction 再删树）。日志 `.local/hud-w2-20261206/*.log/.out`（不入库）。

- 新套件 `battle_hud_e0333b`：**12/12**（identity／c2_key_names／c2_tier_text／c1_tooltip_builder／c3_observer_name／c4_base_matrix／c5_click_and_camera_move／k6_composite／c6_load_chain／c6_handle_pool／c6_camera_callbacks／static_byte_gates）。主目录首跑即红后逐处修正（六自纠实录见六），隔离树终态 12/12。
- 旧套件 `battle_hud_e0333`：**28/28**（红线断言改写后）。
- 任务书点名回归清单（原样抄，逐项勾对；隔离树批跑读数）：
  - [x] game_hud_e0209 — 8 passed
  - [x] game_hud_render_e0209 — 2 passed
  - [x] game_hud_session_e0255 — 6 passed
  - [x] game_hud_world_e0209 — 3 passed
  - [x] hud_backdrop_e0255 — 6 passed（含 result_code_projection_wiring）
  - [x] hud_slot3_events_e0209 — 5 passed
  - [x] slot3_events_e0209 — 13 passed
  - [x] hudframes_e0209 — 13 passed
  - [x] hudframes_cgameui_e0193 — 3 passed
  - [x] hudframes_slot3_runtime_e0209 — 15 passed
  - [x] render_world_hud_combined — 4 passed
  - [x] render_game_frame — 4 passed
  - [x] game_host_chain_e0212_e0209 — 5 passed
  - [x] game_session_pause_play_e0213_e0229 — 8 passed
  - [x] world_state_e0212_e0229_e0231 — 5 passed
  - [x] economy_harvest_e0256_e0258 — 17 passed
  - [x] entry_cmdqueue_e0231 — 5 passed
  - [x] world_read_units_e0253 — 5 passed
  - [x] native_coverage_audit_e0211 — 15 passed（单跑 `--test-threads=1`；**纯 HEAD 基线对照＝两表 260 行逐行相同**（`audit-base.out` vs `audit-mytree.out`，清理编译噪声后 diff 仅计时行）；基线树＝`tree-base/` 同法 archive HEAD＋Junction）
  - [x] evidence_index_format — 5 passed（EVIDENCE.md 为 HEAD blob＋本窗 E-0333 行增量置入隔离树 docs 后复跑；首版开发列 59 字超 45——按「索引行列字数纪律」缩短为 `落码待验（H1–H21＋C1–C6 全落 game_hud；battle R111）`（44 字）后 5/5）
- grep 取全：`tests/` 内引用 `game_hud`／`session_hud` 的套件集＝12 件，全在点名清单与本刀两套件内（`comm` 差集为空）；`minimap::`／`portrait::`／`game_hud::` 引用补查同——无额外套件。
- lib 单测 `cargo test -p war3 --lib game_hud::`：**19 passed／0 failed**。
- `cargo check --workspace --all-targets`：**零错**（CHECK_EXIT=0）；日志指向本窗文件的告警 0（既有告警为 HEAD 旧代码行：drive.rs `EXIT_COMPLETED`／attack_chain 补一 doc comment 等，与本窗 diff 块无交集）。
- rustfmt：13 个触及文件单文件 `rustfmt --edition 2021`；行尾按字节核——12 件纯 LF、`resources.rs` 纯 CRLF（autocrlf 检出形，HEAD blob 纯 LF；提交走 window_stage 行尾守卫规则②归一 LF 入库）。
- **全量未跑（多窗口令）**：`./war3rs.ps1 test`／`build`、`cargo test --workspace` 均未执行。

## 九、账目

- `docs/evidence/e0333.md` 文末追加「消费注记二（2026-12-06 HUD-W2 纯消费写码窗；对局台账 R111）」（逐条落点 C1–C6／红线解除 K7 处置／glue 对拍／`FUN_6f037350` 负路槽值定谳／沿留／新观察〔含 148vs146 计数张力〕／验证；HUD-W 的消费注记原文不改）。
- 对局台账 `.zcode/plans/battle-parity-ledger.md` 文末追加 R111 节（开工时末节 R110；收班时重读末节无新增，R111 号未被他窗占用）。
- `docs/TRACKS.md` 四处（TR-BATTLE 行 ⓪ R111 句插最前＋R107 尾句余量改注／台账末节索引对局行 R111 句按号降序插 R110 句前／前沿与下一入口行句首 ⓪ 当前前沿改 R111 段、旧 R110 段保留并注「已由 R111 消费」）。**中途他窗推进处置**：菜单出包窗三笔纯文档落库后，盘面 TRACKS 成为旧基底（缺其 R112 行）——按「自 HEAD blob 重建＋仅本窗增量」重建（其四锚点在 HEAD 版逐一仍在、count=1 复核后重放四编辑），diff 收敛为 3 行对。
- `docs/EVIDENCE.md`：只动 E-0333 行开发列（`落码待验（H1–H21＋C1–C6 全落 game_hud；battle R111）`，44 字合规）——盘面为他窗在途底稿不动，提交走 PATH=BLOBFILE（HEAD blob＋本窗行增量预构建）。
- `docs/matrix.md` 对局 HUD 动态面行（C1–C6 消费句＋开发列 R106/R111＋沿留句改「已由 R111 消费（消费注记二）」）。
- `README.md`：对局线无现成 E-0333 句可同步（第 12 行为既有「HUD 已有实现」泛句）——未动（登记）。
- 提交走 `scripts/window_stage.py commit -F <消息文件>`（sentinel `--fix` 先行；临时 index＋plumbing；EVIDENCE.md 用 `PATH=BLOBFILE`）。
