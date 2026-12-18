# DOTA-CMDBAR2-W 任务记录（battle 台账 R528·MOUSE-SELECT-W 同会话续刀；2026-12-18）

## 目标

用户报障前半句「没有根据**阵容**进行重新渲染」的完整兑现＝**选中酒馆后命令卡 12 格显示可售英雄阵容**（MOUSE-SELECT-W 已接点选链，命令卡呈现面此刀补齐）。消费落码窗：零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 证据 ID

- **E-0323 OPENING-A 事实 B**（docs/evidence/e0323.md 表＋摘要 `e0323-opening-camera-a.txt`）：L130–L141 十二酒馆 `Sellunits` 清单**逐字**（n008＝`Hmbr,Hjai,H004,Hblm,N00B,N0EG,H00A,Emoo,Emns,H00S,N01A,E02J` 12 项…）；MEMBERS L15＝**地图包内** `Units\NeutralUnitFunc.txt` 40,471B/sha256 `4cee965a…`（本窗真档读数逐位核符）；L482＝`Art=ReplaceableTextures\CommandButtons\BTNTavern.blp`（酒馆自身图标键）。
- **本窗真档读数**（临时探针读数，探针定稿前删）：DotA 地图包内档＝ini 风格 `[对象 id]` 节＋`Key=Value` 行（207 节）；`war3skins.txt [Default]`（War3Patch.mpq 43,953B＝tip 链覆盖序生效档）＝`DefaultButton=ReplaceableTextures\CommandButtons\BTNTemp.blp`；`BTNTemp.blp`＝war3.mpq 7,229B 覆盖序第三档命中；安装根基档（War3Patch.mpq 88,531B）**无 n008 节**＝地图修改对象只在地图包覆盖档＝叠加覆盖序取证面。
- **E-0333 CMD-BAR-EV3**（ctor 几何 12 格＝`command_cell_rects`/`command_bar_rect` 已落码）＋**B4k**（`DefaultButton`@0x6f98b228 键串＋兜底链＝cmdbar_icon 在档）＋**E-0256 增补十一**（`register_sell_ability` 登记面——头注指名「登记方＝HUD 命令卡窗/宿主显式输入」＝本刀兑现）。
- 基准哈希：Game.dll `e04d1716…0c3a`（在档沿引；纯消费零读二进制）。DotA 样本 `f7bbaad8…2140c`。

## 实现范围

1. **新件 `crates/war3/src/objtxt.rs`**（txt 定义档解析域）＝ini 风格 `[id]` 节×`Key=Value` 行解析（`//` 注释/空行/首 `=` 拆分/节外行结构化错误）＋`sell_table(id)`（逗号拆→fourCC 大端位型 i32 矢量——`UnitRecord::unit_id` 同构先例 `TAVERN_N008`）＋`art(id)`＋`merge`（后表覆写＝叠加覆盖序显式输入）。lib.rs +1 mod。
2. **`world_entry.rs`** 两面：`register_sell_tables(&TxtObjectTable)`（活性脚本单位 unit_id→表查→按句柄登记/覆盖·幂等·返登记数；车道缺席 0 如实）＋`sell_ability_for_entity(entity)`（HUD 数据面查取）。
3. **`game_hud/selection.rs`**：`command_cell_quads(texture)`＝产品等价发射面（ctor 几何单源×已绑定显示格过滤；门＝在局相位）。**产品等价声明**＝upper_button_draw/tip quads 同型先例；内容写边四消费体体级沿留（R467）不冒充。图标形态＝**DefaultButton 兜底承载**（B4k 兜底链在档 join；可售英雄真图标源＝地图无 w3u＝自定义 id Art 无源＝w3u 域沿留登记，缺席不猜）。
4. **`bin world_build.rs`**：`launch_world` Ready 臂＝地图包读 `Units\NeutralUnitFunc.txt`→objtxt 解析→`register_sell_tables`（`SELL-TABLE source=map sections_registered=N` 结构化行；缺席/解析错/重开败三支结构化行）。
5. **`bin windowed.rs`**：帧内选集首实体→`sell_ability_for_entity`→`bind_command_cells`（槽序→record=可售单位 id＝购买订单 id 承载；apply_world 目标变化沿先清格→每帧重绑幂等）＋`command_cell_quads` 发射（兜底纹理 `BTNTemp.blp` 路径挂载 list.textures——TIP_TEX_NAMES 同位先例 append-only 表恒等）＋`CMDBAR-CELLS bound=N/quads=N` 两结构化行（一次性门）。
6. **新套件 `tests/objtxt_table_e0323.rs`** 4 测：①DotA 真档 n008 12 项逐项＝摘要 L130 逐字＋n0GJ 8 项＋40,471B size 钉＋n008 Art；②十二酒馆 Sellunits 计数＝事实 B 表（零槽断言）；③安装根基档 88,531B 无 n008＝覆盖序面；④合成向量（值含等号/解析错/merge/兜底键真值形态）。语料门 `WAR3_REQUIRE_DOTA_CORPUS`。

## 验证结果（实际输出；全量未跑〔多窗口令〕）

- `cargo check -p war3` EXIT=0；`cargo check --bin game_client`（render,fontraster,win32）EXIT=0 零警。
- 新套件 `objtxt_table_e0323` **4/4**（DotA 真档语料门全绿——严格语料在场）。
- 定向回归：dota_tavern_select_e0328 **5/5**＋dota_initial_selection_e0328 **4/4**＋battle_misc_ui_flow_e0328 **35/0**＋world_pick_projection_e0335 **3/3**＋objtxt_table **4/4**＋hud_selection_state_e0333 **3/3**＋game_hud_world_e0209 **3/3**＋game_client bin **15/0**。
- rustfmt 触及件 CLEAN（objtxt/套件/selection/windowed/world_build；lib.rs/world_entry.rs 归一后幂等）。
- HEAD 既有红三面（--lib cmdbar_emit_core／boolexpr shell／world_entry_script 两测）沿 MOUSE-SELECT-W R525 定界零代修。
- 窗口画面未逐像素对照（真机面沿留）；离屏 quad 计数断言承载。

## 未决项（沿留移交 R529 起）

1. 命令格**真图标源**＝可售英雄 Art 读侧（DotA 地图无 w3u＝自定义 id 无 w3u 源；引擎按钮图标装配链证据面）＝w3u 解析域/取证窗。
2. 命令格**点击→购买订单**上游接线（`execute_purchase` 既有产品面；单价显式输入缺口＝DotA 英雄实价待单位数据面）＋订单/目标类型/可用性/冷却数据供给＝购买执行域窗。
3. 命令格 hover tooltip（E-0333 tip 链命令按钮域＝E-0244 沿留）＝tip 域窗。
4. 安装根基档×地图覆盖档**叠加合并装载序**（txt 定义档多档 merge 真值序）＝引擎 txt 装载语义取证窗（本刀 merge＝显式输入承载）。
5. R525/R521 及更早沿留原样。

## 对账与取号

开工基点＝本会话前刀 R525 落库 b9db7b9b 后＝fetch HEAD 前移至 422a0597（RENDER-TXTNORM3-EV R190）＝班中他窗连环落库（MENU-BTNCLICK2-EV/R469〔撞号让号先例照录〕＋RENDER-TXTNORM3-EV/R190＋e0300 勘正笔＋CMD-EMIT3-W/R526——**其沿留移交注记「让号改取 R526＝新套件件名沿调度快照号 r525 不改」＝R525 号已被 CMD-EMIT3 套件件名占用**）＝提交前重 fetch 台账真身末节现读 **R526**＝R527 探针件（probe_e0333_defsup_r527.py）已在盘面 ??＝在途窗占号中＝**本窗改取 R528**。共享档 blob 自落位前一刻 HEAD blob 真身构造·显式 --base·提交前重 fetch。他窗在途件（first_frame/encode/mod/terrain_geoset_gpu/gpu/tick_exec 六 M＋probe_battle_carrychk/probe_render_d1tail 两 ??）零触碰零卷入。
