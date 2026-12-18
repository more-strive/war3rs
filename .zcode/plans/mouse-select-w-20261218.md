# MOUSE-SELECT-W 任务记录（battle 台账 R525·用户报障消费写码窗；2026-12-18）

## 目标

用户报障：「现在鼠标进入游戏后，没有根据阵容进行重新渲染，还有点击效果」。定因＝对局窗口内鼠标点选→选集→HUD 重渲染整链在产品未接线（`.zcode/plans/unit-selection-info-command-audit-20261216.md` 登记的「窗口点选」断点：`WorldEntryChain::select_entity`/`clear_selection` 零调用点）＋根闸＝单位可选旗无运行期供给（E-0328 缺口 C／E-0278 12-17 第四刀注记提请裁定）。用户当面三选一裁定**方向 1**：落创建链可选旗供给（引擎等价、非全局放开）＋点选整链接线。消费落码窗：零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 证据 ID

全部在库引用，零新取证：

- **E-0278 12-17 第四刀注记**（docs/evidence/e0278.md 尾）：写方＝CUnit::SetSelectable `FUN_6f67a8c0`（CUnit vftable 0x6fa4a704 slot+0xA0；参数非 0 `or [esi+0x20],2` @0x6f67a8cc／0 `and [esi+0x20],0xfffffffd` @0x6f67a8d5）；置位向量＝创建链 `FUN_6f65a140→FUN_6f88e130` 尾段 `push 1; call FUN_6f6608c0(unit,1)`（站 0x6f88e1e0/e2，门 `[unit+0x5c]&4==0`、`&0x100==0`）；FUN_6f6608c0 flag≠0 支 `or [esi+0x20],2` @0x6f6608ee（emu 旗写=2 既钉）。
- **E-0328 §2.1／12-17 注记**：`SelectUnit` 加选门读位＝`byte[unit+0x20] & 2`；缺口 C 登记（本刀闭合供给面）。
- **E-0335 Q2/Q3/Q4**：点选链 c9 按下臂 `0x6f3a4fe0→FUN_6f373690→FUN_6f37a620`（投影→dist²→近优先→可选门取最近）＋`FUN_6f379120` 应用＋光标缓存域 `DAT_6fbb9e04/0c`；比较器 0x6f373160 真值（INPUT-EV3 Q4 A1–A5）＝`game_input::pickup` 纯核单一源复用。
- **E-0340 增补十五/十六**：`FUN_6f377400` 单击选入双臂（kind1 门链含 `[+0x20]&2`）＝可选门既档互证；`FUN_6f375ca0` CSelectMode 键臂（清选链/单击选入）。
- **E-0313 增补 INPUT-FHDRV-EV2**：世界拾取结果域 `{NoHit(0),SpriteHit(1),TerrainHit(2)}`；射线深判 `FUN_6f3655d0` 深体＝e0333 未决⑦沿留（产品候选集＝半径截断显式承载声明面）。
- **E-0250 增补六 C20**：`unit_position` 读穿单一源；**E-0254/E-0295/E-0323**：相机投影矩阵单源＝bin `game_camera::from_state`（既有）；**E-0333 选中态**（selection.rs 详情帧/肖像/命令格）经既有 `apply_world` 链随选集重渲染。

基准哈希：Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（在档引用沿两摘要所记；本窗纯消费不读二进制）。DotA 样本 `f7bbaad8…2140c`（套件哈希门）。

## 资源/REA 依赖

零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。套件输入＝安装根 Game.dll＋四 MPQ＋DotA 样本（`WAR3_REQUIRE_DOTA_CORPUS=1` 严格门），台架 `tests/dota_lane/mod.rs` 既有。

## 实现范围（crates 五源件改＋两新件＋测试七件）

1. **`script_runtime/tick_exec/records.rs`**：`UnitRecord` 新字段 `flags_20: u32`＝`byte[unit+0x20]` 首字段旗标域（bit1=可选旗〔E-0328 §2.1 读方＋第四刀写方〕；bit0=IsUnitHidden〔E-0264/E-0259 既档读方，写方沿留〕）。**承载域勘正**：旧 `class_bits_248 & 2`＝非同域站位（+0x248 分类位域）退役——`class_bits_248` 回归纯分类域。
2. **`script_runtime/tick_exec/state.rs`**：
   - `create_unit_world` 尾段创建链置位＝净效果承载：门 `flags_5c & 4 == 0 && flags_5c & 0x100 == 0` → `flags_20 |= 2`（FUN_6f88e130 尾段站 0x6f88e1e0/e2；掩码对 `[+0x1dc/1e0]` 迭代细节＝沿留，产品落净效果）。
   - 新 `set_unit_selectable(unit, on)`＝SetSelectable `FUN_6f67a8c0` 产品面（宿主/测试显式供给形；vt+0x190/0x6f35a200 副作用＝沿留注记）。
   - `unit_selectable_flag` 改读 `flags_20 & 2`（注释承载勘正）。
3. **`world_entry/pick.rs` 新件**（＋`world_entry.rs` mod 声明与 `pub use {project_world_to_screen, PICK_RADIUS_PX}`）：
   - `project_world_to_screen(view_proj, viewport, world) -> Option<[f32;2]>`＝世界点→客户区像素（列主序；w>0 门＋NDC z∈[0,1] 门＋视口内门；y 翻转与 `camstate::mouse_pan::unproject_ground` 互逆同向——R522 既有显式承载面）。
   - `WorldEntryChain::pick_script_unit_at(cursor, view_proj, viewport, radius_px) -> Option<EntityId>`＝活性脚本单位→投影→`game_input::pickup::pick_nearest`（E-0335 Q4 纯核单一源复用；可选门＝`flags_20 & 2`；`SortStability::Stable` 显式输入——引擎 qsort 0x6f881240 稳定性未取证）→半径截断。
   - `PICK_RADIUS_PX = 24.0`＝产品显式输入（引擎候选集＝射线深判命中集、深体＝e0333 未决⑦沿留，无半径域——**非引擎射线等价声明**）。
4. **`bin/game_client/windowed.rs`**：`window_event` 左键按下臂（在局∧非模态 F10 门）→`world_left_click`：当前相机帧（`game_camera::from_state` 单源）＋`last_cursor` 客户域物理像素→拾取→`select_entity`（命中）/`clear_selection`（空点＝引擎空快照应用宿主 0x6f372a90 的产品等价）→`WORLD-SELECT` 结构化单行。HUD 选中态呈现（详情帧/肖像/命令格清理/空选遮盖）经既有 `apply_world` 链随选集变化逐帧重渲染＝用户报障「没有根据选中重新渲染」的承接面。
5. **测试七件**：
   - 两处 `#[ignore]` 验收位翻面：`dota_initial_selection_e0328::dota_local_slot_selection_is_own_ncop_circle`、`dota_tavern_select_e0328::dota_tavern_selection_via_select_unit`（后者断言改成员资格形——开局能量圈同链经 main 一清一加入表）。
   - 注入站迁移四件：`battle_misc_ui_flow_e0328_bridge`／`battle_boolexpr_e0211/filter_stations`／`world_entry_script_e0231`／`dota_tavern_select_e0328` 的 `set_unit_class_bits(x,2)` 可选旗注入→`set_unit_selectable(x,true)`（承载域勘正联动；分类位测试 0x3/0x800/0x4/0x10|0x40 等非可选旗面零触碰）。
   - `dota_tavern_select_e0328::dota_tavern_selection_records_given_selectable_flag` 改先 `ClearSelection`（引擎点选＝换选语义）再 `SelectUnit`；酒馆可选旗改创建链供给（显式注入退役）。
   - 新增 `dota_tavern_select_e0328::dota_window_pick_selects_tavern_at_cursor`＝拾取端到端（会话带地形 boot——缺口 A 修复面：无地形时负坐标钳 0、四座酒馆同叠退化；投影阵＝平移缩放阵 z 行清零测试承载）：中心命中酒馆/写选集 host 语义/SetSelectable(false) 清位拒/半径外 None 四向量。
   - 新套件 `tests/world_pick_projection_e0335.rs` 3 测＝投影纯函数向量（NDC y 翻转/近远平面/视口外/零尺寸门/平移阵中心化/半径世界当量）——**独立集成套件承载**（lib test 门被既有红阻塞，见验证段）。
   - `bin world_build::dota_menu_play_submits_twelve_taverns_to_the_scene` 开局选集断言适配＝`selection.len()==1 ∧ selection_from_script`（可选旗供给后 main 一清一加生效）；空选遮盖断言改显式清空快照输入（引擎空点清选等价，非引擎运行态断言）。

## 验证结果（实际输出；全量未跑〔多窗口令〕）

- `cargo check -p war3` EXIT=0；`cargo check -p war3 --bin game_client --features render,fontraster,win32` EXIT=0 零警告（班中 HEAD 前移 eb5a818c 后终态复验 EXIT=0）。
- 新套件 `world_pick_projection_e0335` **3 passed / 0 failed**。
- `dota_tavern_select_e0328` **5/5**（含翻面验收位＋拾取端到端＋换选记录链）；`dota_initial_selection_e0328` **4/4**（翻面验收位 `dota_local_slot_selection_is_own_ncop_circle` 绿）；`battle_misc_ui_flow_e0328` **35/0**；`game_client` bin **15/0**（含真图启动链两测适配后绿）。
- rustfmt：两新件 CLEAN；触及件中 `world_entry.rs`（孤立文件假阳＝mod 解析失败）与 `windowed.rs`（HEAD 既有偏差一处＝R522 落库形 886 行 `edge_delta` 换行、非本窗段零代修）按现状维持；其余触及件全 CLEAN。
- **HEAD 既有红定界（stash 基线复核，零代修）**：①`--lib` cfg(test) 24 错全在 `game_hud/cmdbar_emit_core.rs`（R521 自记「lib 内建未跑」面）；②`battle_boolexpr_e0211` 编译 3 错＝`shell.rs` NativeBridge 缺 `intern_string/runtime_string_text`＋`VmSession` 无 `strings` 字段（252e4346 12-17 改 stream_vm/vm_exec 未同步该测试壳；本刀 filter_stations 迁移待套件修复后随域回归）；③`world_entry_script_e0231` 两测红（`bin_script_lane_double_run` words 钉值 45222→46870＝252e4346 实参转换旧钉失效同源；`script_selection_reaches_hud...` 同号跨仓断言）——stash 基线同红实锤，非本窗引入。
- 严格语料：酒馆/初始选两套件在 `WAR3_REQUIRE_DOTA_CORPUS` 门内实跑绿（主目录语料在场）。

## 未决项（沿留移交 R526 起）

1. **FUN_6f6608c0 承载域归属勘正候选**＝按第四刀静态读数（FUN_6f044150 解出 CSelectable/CUnit 本体＝与加选门同一基类字段）落单位域；E-0278 §Q5/JGAP-Q5-W 的 `ability_flags_20`（guard.rs）承载**零触碰**——归属复核归 E-0278/E-0328 取证窗（e0278 同日注记登记）。
2. 射线深判 `FUN_6f3655d0` 深体（e0333 未决⑦）＝产品候选集半径截断的引擎等价面；双击循选/shift 加选（FUN_6f377400 kind1 双臂语义）/框选 0x1a0068/右键订单 `FUN_6f3a62a0` 域＝各自沿留。
3. 点击反馈纵深：点击确认音（E-0213 unit_ack 接线＋AudioDirector 对局窗装配）、选圈 GPU 发射（E-0264 SPLAT-W2 frame3d 域）、命令卡内容装配（E-0333 CMD-BAR 链 HUD 发射＋售表装载）＝各自域可写刀。
4. `Enable*Select` CGameUI 门链（`[+0x290..2a4]`）产品门未承载＝沿留；CTargetMode 换持与预选高亮（R353 域）＝沿留。
5. 前置实体（war3map.doo 静态审计对象）非可操作单位＝不入候选（MODEL_DECLARATIONS 既有边界维持）。
6. lib 内建投影向量＝已移 `world_pick_projection_e0335` 独立套件承载（lib test 门修复后无回迁义务）。
7. R521/R522 及更早沿留原样。

## 对账与取号

开工基点 HEAD=origin/main=8809fff7＝台账末节现读 R523＝初取 **R524**；班中他窗连环落库（CMDBAR-GATE3-EV/R524＋RENDER-TXTNORM-EV/R188＋AUDIO-OPENCHAIN-EV/R83＋RENDER-TXTNORM2-EV/R189＋MENU-BTNKEY-EV/R466 五笔·均零 crates 与本窗文件面零交集）＝提交前重 fetch＝台账真身末节现读 **R524**＝**让号改取 R525**（先落库保号、后到让号；全量改号回放）。共享档 BLOBFILE 全部自落位前一刻 HEAD（eb5a818c）blob 真身构造·显式 `--base`·提交前重 fetch。他窗在途件零触碰零代修零卷入（含 HEAD 既有红三面）。
