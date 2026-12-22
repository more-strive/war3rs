# 真实地图初始化与玩家资源同步

## 契约与范围

- E-0211 J3、E-0212、E-0231、E-0338。沿已登记的 `config`、世界装配、`main`、GameStart/GameReady 和 GameTick 次序核查。完成码 1 只证明站返回，延迟触发与定时器另收实测。菜单交接和直接入口分测，缺失事件生产者留档。
- E-0245 §6、E-0255 §2–3、E-0333 H1/H4。脚本与购买现有 `TickExecCore.player_states` 维持唯一写源。世界帧快照保留原编码、玩家槽和字段缺席，HUD 从同帧读取。已写零与缺格须可区分。保留本地已知查询缺格的显示口径和观察门；不写默认值回世界。
- E-0328 SELL、E-0256、E-0311、E-0313、E-0337。检查价格扣款、任务/多面板、昼夜与资源覆盖的现有接口；范围外和证据缺口留档。本轮归属为世界资源快照、HUD 供给、脚本入口诊断与定向测试；不碰销售规则、三维和底部控制台。

## 输入身份

- `testdata/WarcraftIIIFrozenThrone/War3.exe` SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`。
- `testdata/WarcraftIIIFrozenThrone/Game.dll` SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- `testdata/DotA v6.83d.w3x` SHA-256 `f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c`。安装脚本按 War3Patch → War3xLocal → War3x → war3 查找，地图档优先。第三段走 `scripts\war3map.j` 回落。复用 `ChainScriptStore`。

## 资源写入勘正

`SetPlayerState` 黄金和木材存入的是 32 位乘以 10 后的值。E-0245 §6 的摘要只写上限，原始结果 `evidence/raw/out-20261116152958-ev-p2-initbase-callees-xt6p.json` 中 `FUN_6f1cbea0`（见 `evidence/summaries/ev-p2-initbase-bodies.txt`）还明确显示无符号上界比较和 `~(value >> 31) & 10000000`，因此负编码值归零。当前带符号比较漏此边界。定向输入为正值、超过上限、负值和乘法回绕为负。预计黄金和木材写入读回均遵循证据，其他状态延续原规则。`PlayerStateWritten` 是内部审计记录，记录脚本实参和编码结果。

## 定位结果

- `config` 安装前先跑 1/1 全局初始化，完成码 1、执行 1,638 条指令。`main` 在世界装配后完成，完成码 1、执行 193,591 条指令，低于 300,000 的上限（E-0211 J3）。编译器本图 1,002 条记录全为 `native 形参声明`。该项是编译记录分类，运行时覆盖以实际回调结果为准。`main` 后登记 1,123 次、170 个触发器，其中 35 个 TimerEvent 登记，49 个 Timer 对象中 3 个已经启动。
- 菜单 `PlayHandoff` 最小装载策略的会话快照为 `no-source`，直接装载为 `scanned`。两路均由 `ChainScriptStore` 走 `scripts\war3map.j` 回落，使用同一编译单元和世界启动链。两方菜单各打 201 帧，`WorldInitialized`、游戏时间 0ms、金格缺失、木格写入 0。直接路径的已有客户端各打 241 帧，默认 0 个 GameTick，显式 `--open-gate --timer-clock ts` 时各 720 个 GameTick。默认菜单和直接路径缺少实际 GameReady 输入，`timer_gate_38` 默认也没有时间供给。E-0231 的 `0x1b` / `0x1c` 分别锚定 GameStart 与 GameReady 消费站，E-0338 G2/G3 中装载屏通知 `0x4009007e` 属 GameStart。证据没有给出可在当前菜单/直接入口替代真实 GameReady 记录的条件与数据。
- 显式走时定向测试推进到 390ms 游戏时间。78 个 GameTick，族一到期 49 次（TimerStart 1 次、TimerEvent 48 次），回调动作 3 次，测试窗口内无动作错误或条件结构化拒。地图脚本静态站数为 SetPlayerState 178、AdjustPlayerStateBJ 11、GetPlayerState 139、TriggerRegisterPlayerStateEvent 0。赋值日志确认槽 1/7 均在 `main` 写木材和已用人口为 0，延迟回调写木材实参 -18175317 和已用人口 40。E-0245 的编码钳制后木材存值为 0。黄金、人口上限和人口上限天花板仍缺格。此前负木材显示源自 setter，HUD 显示零无法证明黄金初始化。
- `TickExecCore.player_states` 的编码格由 `PlayerStateSnapshot` 随世界帧采样，`session_hud::domain_snapshot` 复用该帧，`station_value` 为本地缺格提供 E-0255 getter 的显示值且保留缺席诊断。`stations::read_frames` 继续使用现有文本、图标与布局供给。购买路径从同一活值表扣款。真实地图槽 1/7 在显式开跑和余额输入下，订单前后 `GetPlayerState`、快照、HUD 文本一致。对槽余额未改变，旧帧数据保持当帧值。生产业务销售路径未改。
- 地图名来自归档头。`war3mapSkin.txt` 的本地化维护费槽产出版本文本，木材和人口图标按地图配置进入 DrawList。地图 `war3mapMisc.txt` 加载了 UpkeepUsage，未提供 FoodCeiling。受控回归覆盖昼夜读数推进、暂停与恢复读数以及图标/上栏 DrawList 结构。短窗无活动多面板，未验证地图统计、正常动态黄金奖励、版本语义的一般映射和 `PauseGame` 驱动世界暂停。`PauseGame` 当前只记录 `misc_ui_flow.flow.paused`。PlayerStateEvent 现有登记臂不代表变化通知已接通。
- 槽 1/7 可分别作为本地玩家启动，`GetLocalPlayer` 与该槽句柄一致。E-0245 未决④的会话槽状态供给仍空，`GetPlayerSlotState` 与 Force 枚举因此走现有缺省。`GetGameTypeSelected` 同样缺宿主供值。未证明这些缺口与黄金/模式分支的充分因果，未外推其他阵营规则。E-0328 普通开局记录中的 `IsUnitInRegion` 缺口仍可在购买后的独立区域进入调用复现。

## 验证与提交边界

- 使用严格真实语料，定向测试实际结果 `game_client_dota_entry_e0211` 1/1、`dota_tick_e0231` 1/1、`game_hud_session_e0255` 7/7、`dota_purchase_e0256_e0328` 4/4。`initbase_four_family_containers` 通过，所在套件 39/40，唯一失败是单位创建 `flags_20` 旧钉值。`dota_trig_callbacks_e0211` 1/5，四处失败保留了旧短窗计数（含此前错误的 0.1ms 周期和其中性野怪计数）。新的走时断言读取实际延迟资源写入，仍覆盖时钟步进、动作活性及计数。
- 本轮世界快照及 HUD 接线构建的 `top_hud_dota_play` 和默认 `dota_menu_sale_from_cursor` 各通过 1/1。随后增量构建的库检查通过，客户端检查被小地图在途变更阻挡（`minimap_content.rs` E0599、`windowed.rs` E0502）。同次构建产生的目标测试可执行件在严格语料下逐个运行，结果如上。日志见 `.local/dota-init-resources/`。
- 世界快照结构与窗口接线的部分增量已随并行提交 `87556423c` 落库，经核对保留原提交。收尾提交只含本窗剩余改动。全量未跑（多窗口令）。无新 REA job、未运行原版、未使用截图判读、未打包、未推送。
