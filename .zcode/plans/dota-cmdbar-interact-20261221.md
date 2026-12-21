# DOTA-CMDBAR-INTERACT-W 任务记录（2026-12-21）

写码窗：对局右下角命令面板 / 酒馆选英雄 / 技能与物品栏交互链（本刀落命令面板内容、购买订单交互、tooltip 文本与资源门；肖像/信息栏/最小地图/控制台布局归他窗）。

基点：开工 HEAD=e6f3c78e0（R649 之上）；开发期间他窗 SELINFO-PORTRAIT-W 提交 15b5556ef（R650，账号自有提交）——本窗只提交本人负责文件；共享文件 `windowed.rs`/`world_build.rs` 自 HEAD+仅本窗增量构造 blob（见末节账目）。

证据契约（全部在库，零新 REA job、零 War3.exe 启动、零 visual/OCR）：

| 面 | 证据 | 消费 |
|---|---|---|
| 可负担门（vt+0x300 码） | E-0256 增补十一 `FUN_6f3dc780`：显示量＝存储/10；`< 金价 → 8`，`< 木价 → 9`，否则 0；金先于木 | `tick_exec::purchase::affordability_sell_gate`＋`WorldEntryChain::purchase_for_entity_gated` |
| 存储 ×10 约定 | E-0245 §6（`SetPlayerState`×10 / `GetPlayerState`÷10，state 1 金 2 木） | `TickExecCore::player_state` 读原始存储 ÷10；`charge_player` 扣款 ×10 |
| 购买站序/拒绝面 | E-0256 增补十/十一 `FUN_6f407f90` | 既有 `TickExecDomain::execute_purchase`（本窗不重写站序） |
| 地图 SLK 整档覆盖 | E-0323 OPENING-A B `unitui_for_map` 先例（地图档在档＝整档替换，缺＝安装生效链） | `cmd_prices::load_balance_table`（DotA UnitBalance 603,499B 稀疏全量导出，`Hmbr` 行仅 `goldcost=250`；不与安装档 100 木价合并） |
| 地图单位字符串/Func | DotA 地图包六档 `Units\*UnitStrings.txt` / `*UnitFunc.txt`（真档：`Hmbr Name="Lord of Olympus"`/`UberTip` 大写 T；`n008 Name="Intelligence (Sentinel - 1)"`/`Tip=Build Tavern`/`Description=Allows you to hire various Heroes.`） | `cmd_tooltip::CommandTipData::load`（安装链＋包内六档合并） |
| 提示字号 | E-0334 / War3Patch `UI\MiscUI.txt` `[FontHeights]` ToolTipName/ToolTipDesc/ToolTipCost=0.011 | `cmd_tooltip::load_tip_heights`（`MiscUiConfig::from_effective_chain`） |
| 提示帧行/成本/布局 | 既有 `TipFrame::construct`/`row_set`/`final_layout` | `cmd_tooltip::build_tip_frame` |
| 热键 | 单位字符串 `Hotkey` 键；`Tip` 色标 `|cffffcc00X|r`（首次出现单 ASCII 字母数字） | `cmd_tooltip::unit_hotkey`/`markup_hotkey`/`hotkey_matches` |
| 图标/售表/点击入口 | R532/E-0333 既有 `command_command_card`（他窗管辖，不改）＋`command_button_at` | 本窗只接线悬停/热键到 `purchase_for_entity_gated` |

实现范围（本窗负责文件）：

- `src/objtxt.rs`：`TxtObjectTable::set`（建节/覆写键）。
- `src/script_runtime/tick_exec/purchase.rs`：`SELL_GATE_GOLD_INSUFFICIENT=8`/`SELL_GATE_LUMBER_INSUFFICIENT=9`/`affordability_sell_gate`+单测。
- `src/script_runtime/tick_exec.rs`：重导出新增符号。
- `src/world_entry/commands.rs`：`WorldEntryChain::purchase_for_entity_gated`（实体→句柄→售表门→价表读价→本地槽资源门→`execute_purchase`；单位侧库存门未证不设）。
- `src/bin/game_client/cmd_prices.rs`（新）：`UnitBalance.slk` 列（goldcost/lumbercost/fused/stockMax/stockRegen/stockStart）读入 txt 键域；地图整档替换；`install_costs` 并链 `txt_tables`；`gold_lumber`/`numeric_key`。
- `src/bin/game_client/cmd_tooltip.rs`（新）：六档 Strings/Func 安装＋地图合并、`war3map.wts`、字号、`TipHeights`、`UnitTipText`、`build_tip_frame`、`CommandTip`；行映射产品契约（行1=Name→Tip→id；行2=条件串或与标题不同的 Tip；行3=Ubertip/Description）。
- `src/bin/game_client/main.rs`：`mod cmd_prices; mod cmd_tooltip;`；无头分支 WorldLaunch `cmd_data: _`。
- `src/bin/game_client/world_build.rs`：`WorldLaunch.cmd_data`；装配期 `install_costs` 并入售表表＋`CMD-COSTS`/`CMD-TIP-DATA` 日志。
- `src/bin/game_client/windowed.rs`：`ClientApp` 持 `cmd_data/command_hover/command_tip`；点击/热键共用 `run_command_purchase`→`purchase_for_entity_gated`（`CMDBAR-BUY ... source=click|hotkey ... gate_code=`）；帧内自由函数 `update_command_tooltip_state` 悬停命中→`build_tip_frame`→`EmissionInputs.tip` 发射（`CMD-TIP state=show|absent|clear`）；键盘单 ASCII 字母数字热键触发。
- `tests/dota_cmdbar_interact_r650.rs`（新）：真实语料价格/库存/字符串/字形/帧文本与资源门购买（金 249 拒码 8、木不足码 9、达价完成扣款产出归买家）。

复用符号：`TxtObjectTable`/`parse_txt_object_table`、`EffectChain::open/read_effective`、`MapArchive::open/read`、`WtsTable`、`MiscUiConfig`、`TipFrame`、`slk::parse_slk`、`unit_cost_from_table`、`PurchaseRequest/PurchaseReport/PurchaseOutcome/PurchaseRejection`、`TickExecDomain::execute_purchase`、`HudRuntime::command_button_at/selection_view`、`EmissionInputs.tip`。

测试结果（2026-12-21，定向套件；全量未跑〔多窗口令〕）：

- `cargo test --locked -p war3 --test dota_cmdbar_interact_r650 --features "render fontraster win32"`：9/9 通过（含 cmd_prices 3＋cmd_tooltip 4 单测＋2 真实语料套件）。
- `cargo test --locked -p war3 --test cmdbar_sell_art_r532 --test dota_purchase_e0256_e0328 --features "render fontraster win32"`：3/3＋4/4 通过（既有回归无回退）。
- `cargo check --locked -p war3 --bin game_client --features "render fontraster win32"`：通过。
- 环境：`WAR3_REQUIRE_DOTA_CORPUS=1`，TMP/TEMP 指 `.local/tmp`。
- 注：lib 单测目标因他窗在途其间的 `game_hud/tests.rs` 编译破坏一度不可跑；本窗新增门单测在 bin 目标与集成目标已跑绿。

未决项（证据不足，不造业务）：

1. 单位侧库存门（`StockMax/StockRegen/StockStart` 运行期扣减/恢复站 `FUN_6f3e80e0` 单位臂未转录）：只读入并显示/日志，不设拒绝门。
2. 引擎 tooltip 行1/行2/行3 与字段真实绑定（`Name`/`Tip`/`Ubertip`/条件串）未转录：当前行映射为产品契约，`render1.width_measure=0.0` 取 MIN_WIDTH 下限；第三/第四成本格（食物/库存图标）未钉，只入元数据与日志。
3. 购买成功后引擎是否自动选中新英雄未证（E-0328 状态矩阵）：产品不改选集/镜头；命令卡/选择刷新依赖下一帧世界快照。
4. 引擎取价体 `FUN_6f3e54f0` 对地图 SLK 的精确读源未转录：本窗以地图 UnitBalance 整档值供给并日志化。
5. 技能/物品栏交互（学习升级、目标选择、冷却/禁用态、翻页、6 格物品使用/拖拽交换）本刀仅复核既有数据面，未新增产品接线；待各面证据到档另刀。
6. 悬停像素发射与视觉效果依赖 `game_client` GPU 运行期（本机不启动 War3.exe；以数据帧与日志面核验）。

账目：本窗提交 `cmd_prices.rs`/`cmd_tooltip.rs`/`tests/dota_cmdbar_interact_r650.rs` 新件＋`main.rs`/`objtxt.rs`/`tick_exec.rs`/`purchase.rs`/`world_entry/commands.rs` 修改件＋共享 `windowed.rs`/`world_build.rs` 自 HEAD 仅本窗增量 blob＋本任务记录＋台账 R651＋tr-battle 前沿 R651。
