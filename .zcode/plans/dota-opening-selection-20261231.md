# DotA 开局脚本与选人联验

## 目标及证据契约

同基准样本与哈希见 [酒馆购买任务](dota-hero-selection-20261231.md)。先接通已有证据覆盖的 `ForForce` 同步回调，再用 DotA 真实槽带验证 `main → Z91` 的发金和酒馆消费。正式入口尚无可用的 DotA 同轮槽带、会话参与者位及装载完成调用对照（E-0342 K2/K3/N、E-0344 P5）。

- E-0211 Z-2 §4 F5、E-0269 补记九，`evidence/summaries/e0211-boolexpr-static.txt` S8b 和 `evidence/summaries/e0211-boolexpr-ev2-emu.txt` F5。`0x6f1e0c30 → 0x6f2121a0` 校验力对象和回调，掩码按位活读，压槽 `0xb` 后同步调码，再复原槽并继续走查。复用 `native/nested.rs::EnumFrame`、`EnumStation` 与 `stream_vm.rs::settle_native`，继续以 `ForGroupMemberRun` 记录执行结果。保留无 VM 的 `TickExecDomain::drive_forforce` 显式接口。
- E-0342 N 的 `evidence/experiments/e0342n-dota-replay-start.hex`，解压摘录字节 152 起为 `0x19`，长度字段 97，带玩家槽序 `[1,2,3,4,5,7,8,9,10,11]`。复用 `decode_slot_record_band` 和 `WorldEntryChain::install_slot_record_band`，在真实地图 `main` 前输入该局数据。录像只有槽 1 的人类和槽 7 的电脑，占用限作为回归输入。E-0287 的固定设置旗及 E-0342 K 的重建链尚不足以指认两入口的实际占用。
- DotA `scripts\war3map.j` 的 `TAI → ForForce(..., T9I)` 要在同次调用内返回计数。`Z91` 仅给 PLAYING 且 USER 的槽发 `4375 / 队内计数`，木材为零。联验核对槽 1 自然余额、槽 7 与空槽不发金，并用自然余额按酒馆命令格购买。回归覆盖掩码走查、内外回调上下文，以及原有双阵营受控购买。

## 验证结果

- `cargo check -p war3 --bin game_client` 通过。`battle_boolexpr_e0211` 93 项、`jass_enum_rng_e0269` 19 项、`dota_gold_branch` 2 项均通过。回调走查验证执行顺序、活读成员和嵌套恢复。
- `WAR3_REQUIRE_DOTA_CORPUS=1` 下 `dota_menu_sale_from_cursor` 通过。历史槽带输入后，槽 1 获得 4375 金、0 木，空槽 2 和电脑槽 7 没有发金。测试开启开局门后断言 `PLAYING` 及走时，再用自然余额通过酒馆命令格购买，核对扣款、英雄登记、即时选中、镜头目标以及下一帧 HUD 和绘制清单。原有双阵营受控余额路径也通过。
- `dota_purchase_e0256_e0328` 4 项、`dota_buy_hero_e0328` 8 项、`region_fire_e0267` 6 项、`local_ready_product_entries_three_maps` 5 项通过，共 138 项定向测试，0 失败、0 忽略。全量未跑（多窗口令）。

## 正式入口历史缺口与闭合边界

E-0342 O、E-0344 P5 接通 Skirmish Play 和 `--map` 装载等待及 Space 确认。窗口回放从空偏好主菜单选图、Play、按 Space、按光标购买 `Hmbr`，金币 4375→4300。按 M 点地后按 S，后续位置稳定。复现日志 `.local/dota-window-menu-20261231.log`。原版首个装载完成调用的虚槽及完整玩法仍沿留。

## 正式入口接线契约（E-0342 O、E-0344 P5）

两条入口均按已登记的 DotA 固定势力布局建带。复用 `glue::mapinfo::parse_map_lobby_meta` 的 W3I 玩家色、队伍掩码和种族转换、`GameSetupSlots::rebuild` 的顺序和反查表、LOOP 的创建/倒计时及 `WorldEntryChain::install_slot_record_band`。只占首位人类玩家 1，其他声明保持开放空位。原版态 3 的普通索引 1 用于本机命令与槽带对账，保留两人普通地图的填充索引与电脑尾臂。原版覆写指令暂未定位，承载限定于已采样的本地开局链。

复用 `LoadingScreenRt` 的零延迟等待臂、`pump_case2` 与 `LocalMatchLoading::report`。等待门成立前按键无效，等待时钟为零；窗口 Space 按下经 0x23/0x08/0x1c 只完成一次。无头通过既有输入脚本注入真实按键边沿。验收两入口先达记录态 3，再按 Space 达态 4 并走时，核对槽 1 自然发金、酒馆命令格消费、英雄选中及后续玩家操作。第一完成调用的具体原版虚槽仍未决。

## 正式对局定时器契约（E-0342 C2/C3、E-0231 事实 G/J）

`evidence/experiments/e0342c-rt-menuplay-dota.jsonl.gz` 的态 4 样本中，管理器 +0x38=0，`env+0x1c70` 为 12025/30225 毫秒时主堆 +0x40 为 12.02398/30.22093 秒。执行侧复用 `WorldClock::game_ms_1c70`、`WorldTickHost` 与 `TickExecDomain::on_game_tick`，在已激活本地对局的每次 GameTick 以累计游戏时间驱动现有差分入口。原版装载时的显式 0.1 秒调用独立留证，不叠加到对局子步。验收用两正式入口在装载等待时守住零堆钟，进入态 4 后比较主堆钟与同帧游戏时钟。保留 `--timer-clock ts` 的显式帧时间输入。原版事件载荷的完整供给站及装载期堆更换未决。

## 窗口移动命令契约

- E-0310 增补二事实三、四、七，`FUN_6f5e0ea0` 的 R3aa 原始结果注册移动 `0xd0012/6`、停止 `0xd0004/1`、保持原位 `0xd0019/1`。只接现有运动链接受的三种命令。巡逻来回、攻击与右键 smart 下游仍需闭合。
- 按 E-0130 安装档覆盖序读取 `Units\CommandFunc.txt`（war3.mpq，1161 字节，sha256 `66c24a00a54ae75786e8df97cbe315aad6fd14b637b693fe6001495098835a82`）、`Units\CommandStrings.txt`（War3Patch.mpq，15586 字节，sha256 `733cdbd8b9083d79026825d379aa0c797cd5d7e81e97245427eb090aa27e5f97`，首节前有 UTF-8 BOM）、`UI\war3skins.txt`（War3Patch.mpq，43953 字节，sha256 `53cedda87d59c6d27ad2d30680d37faa410d37e9917c00b21d473cce9eed70c7`）。机械读数使用 `probe_e0130_mpq_effective.Arch`、`probe_e0308_hero_static.read_mpq_file`。三组 `Buttonpos/Hotkey/Art` 分别为 `0,0/M/CommandMove`、`1,0/S/CommandStop`、`2,0/H/CommandHoldPosition`。
- 复用 `HudRuntime::read_bytes`、`objtxt::parse_txt_object_table`、`HudRuntime::probe_texture_presence`（含 AssetFlow 皮肤映射）、`KNOWN_FLAG_SITES` 点单位、`UnitCommandRuntime` 已装配速度与移除态、原命令卡格/命中以及立即单与待目标单入口。仅主选为本地槽、运动链已挂正速单位时呈现，属于当前产品控制域承载。售表仍优先，内置命令与普通能力冲突的完整原版注册序、共享控制授权、移动目标单位臂和取消子面板沿留。
- 验收正式入口购买后，移动格出现在第 0 格，解析真实图标与 M，停止及保持原位分别出现在第 1、2 格。窗口点移动或按 M，再点地面，核对同一英雄坐标随后变化，停止命令核对位移结束。能量圈和酒馆, 切选和清选的原命令格断言继续成立。

0x10 消费契约。E-0210 刀18 / E-0335 命令对象布局的订单 id 为 `values[1]`（对象 +0x1c）。E-0250 事实 I/J 及 2026-12-03 名值勘误把立即单广播挂在 `FUN_6f2163f0 → FUN_6f680540`，stop 为 0xd0004、holdposition 为 0xd0019。当前 0x10 只审计而 0x11 会下发。把两种已支持的立即单接入同一有序消费带，按已有活性与接受门裁决，在接受后复用弹道链和行走链的复位站。未知立即单仍只计数。验收移动未到点时下发停止，下一批之后坐标保持，另核对未改动的 0x11 和跨类型先后。

## 空偏好首次进入地图列表

E-0320 Q2 证据中 `FUN_6f29e5b0(0)` 装配 `Maps\\` 根并置 `+0x23c=1`。E-0169 增补的 `list-anchor-w4-slot71chain.txt` Q3 给出 `FUN_6f297fd0` 消费该旗后调用 `FUN_6f2a1500`。E-0316 Q1 和 E-0317 Q1 保留空偏好返成功与不自动选中。屏 5 入场复用 `SkirmishMapBrowser::init_mode` 与 `reload_current` 投影首轮枚举，现有偏好非空时仍走既有装载。验收空偏好入场可见地图列表，未选时 Play 仍被门拒，手选真图后 Play 走装载。未复刻独立控件槽 11 泵。

## 自然首波验收输入

固定 E-0342 O/E-0344 P5 的正式 `--map` 路径，按 Space 完成并按宿主帧时推进，不显式运行 JASS 函数。E-0328 的真图脚本 `R02` 在 15 秒被调度，`VU2` 启动 `OL`（普通模式默认 `BL=90`，长度 91 秒），同注册轮询 `IU2` 的 0.25 秒周期。观察自然触发的 `TriggerExecute(ZG)`、`SPO` 生成 24 个普通兵与 30 秒周期注册。显式 `SPO` 测试执行计数为 0，另含 6 个攻城兵。运行时首次 `ZG` 的执行计数及到期时刻须通过真图核对。

## 内置移动命令悬停

E-0310 事实七、E-0334 命令提示布局。生效档 `War3Patch.mpq:Units\CommandStrings.txt` 的 `CmdMove`、`CmdStop`、`CmdHoldPos` 各有 `Tip/Ubertip/Hotkey`。用 `CardCell::Builtin.name` 选择节，复用 `cmd_tooltip` 的 Profile 首值清洗、零费用提示框和既有 hover 命中。验收命令栏三格产生相应文本、快捷键与说明，酒馆提示沿用单位数据，技能提示沿用能力数据。缺节时无提示。

## 攻击订单执行缺口

真图首波 24 道 attack 点单已按 E-0310 R4 构造保留原坐标的无 widget `COrderTarget`。E-0250 事实 J 的 `CAbilityMove` 点单支持集包含 `0xd000f`。E-0257 事实 A 同时给出 `CAbilityAttack` 自己的 `0x6f481720` 和 `0x6f478ce0`，现有摘要只钉其槽与个别调用点。E-0340 增补十五、十六和 `battle-carry14-ev.txt` 给出攻击发起、重定和内部点子单 `0xd016c`，未把首次无 widget 的下发与这些体连成一条可消费的链。取证窗核对普通与目标攻击收到后的分派、点单是否保留攻击语义、移动子单和目标搜索条件。写码窗先继续已证的命令提示和位置通知接线。

## 首波订单定位

正式 `--map` 路径在 106005 游戏毫秒生成 24 个普通兵。107010 毫秒采样时，24 个单位仍在生成点，`immediate_orders/target_orders` 均空，VM 动作和条件无结构化拒。脚本 `SPO` 仅造兵及设能力等级。六路首段由源码 97312–97391 各三块 `TriggerRegisterEnterRegion` 绑定到 `S3O/S6O/S8O/SAO/SCO/SEO`，通过 `IssuePointOrderLoc` 向塔位发 attack 点单。真图首波出生点落在上述注册矩形内。E-0250 原始反汇编 `e0250g-agile-asm.txt` 的 `0x6f66d950` 调用写位置并通知。现有 `notify_initial_region_position` 仅在酒馆购买尾调用，`CreateUnit/CreateUnitAtLoc` 还缺 VM 内通知源。后续须在其现有嵌套 VM 通道内供给过滤与触发上下文，接着按 E-0310/E-0250 接通点订单提交和攻击行为。

## JASS 创建同步区域通知

本轮重新核对 War3.exe 487622df…e0f2、Game.dll e04d1716…0c3a、安装根 DotA f7bbaad8…2140c。E-0250 G 原始记录 L2905–2924 给出创建尾读现位及 0x6f66d94d 压通知 1，E-0267 §4/§6 给出区域检测和注册节点，E-0263 §3 给出槽 7 的过滤回调。复用 `ProximityMap`、`detect_cell_change`、区域脚本注册行及现有 VM 续体泵。`CreateUnit` 和 `CreateUnitAtLoc` 成功后，用最终已有位置检测初次 enter。VM 每个区域先逐注册求过滤，在事件窗内依次点火并运行通过的触发器动作，完成后原路恢复槽。无 VM 的宿主显式创建仍由宿主供给通知。过滤、条件及动作读取分别使用现有槽约定，嵌套创建返回后外层上下文恢复。

验收用定向脚本覆盖入区、区外、两创建入口、过滤拒绝、条件/动作上槽、嵌套及返回前同步副作用。正式真图验收先保留自然首波 24 个单位和时点，并核对首段路由给单位的 attack 类型点单。点单传递坐标和运动链、后续换路/索敌及攻击承伤需后续单独验收。出生位置邻位搜索和重叠区原版链序仍沿用当前初始位置通知边界。

## 普通点订单坐标与提交

区域回归 7 项通过。真图 24 个首波单位都调用了点订单入口，当时记录为 `(0,true)`。正式脚本域缺 `OrderTable::install_static_table`，旧 `IssuePointOrder*` 桥也从未读地点。E-0250 K 和 E-0310 事实五、六及 `e0310-e0309-e0308-e0247-closure.txt` R4/L 向量给出查名、Loc 空返 0、读取 `[loc+0x24/+0x28]` 与共用核。复用 `issue_pt_core`、`RuntimeGates`、`loc_xy` 及 `OrderQueue`，在提交时保留 `CtorArgs`。真实旗标 `move=6` 与 `attack=0x28006` 应生成无 widget 的 `COrderTarget` 并返真，未注册旗标的订单可提交且返假。验收覆盖原样坐标、无效地点、未命中名字、返回值与提交的区别。真图用 `BI/CI/DI` 脚本地点核对首波每只兵的目标坐标。攻击追击与自动选敌站另行消费。

## 正式对局行走区域通知

E-0267 §4–6 `6f11c150` 由位置更新触发，旧格 leave 后新格 enter，共同区域去重。E-0231 WS16/18 提供已有 `world_to_region_cell`。复用 `MotionWireState` 单位挂接对照、`TickExecCore::unit_position`、`ProximityMap`、`detect_cell_change` 及 `emit_script_region_event`。正式对局的行走批前后采样在走单位，跨格时按当前脚本区域表投影旧新格并发射。保留显式宿主区域钩。验收无显式宿主空间表时实际行走产生进入、离开及脚本过滤动作，同格和重叠保留区不重复发射。行走批内的逐 provider 写方回调时机及跨单位原版通知序沿留。

定向 `motion_wire_e0250` 8 项、`region_fire_e0267` 7 项通过。新回归使用世界帧的默认区域供给，从地图脚本读取区域与过滤器，核对四段行走与脚本事件顺序。全量未跑（多窗口令）。日志 `.local/dota-walk-regions-20261231.log`。

## 脚本普通移动点单交接

E-0310 R4 的普通点单产出订单对象，E-0250 H/J/K、AD 给出移动编号 `0xd0012`、接受站与行走请求入队。成功提交的移动点单随单位句柄保存待交接记录，对账挂接后送入已有 `consume_point_command_with_walk`，沿原运动接入门与路径。待交接记录仅消费一次，保持此前脚本订单记录供审计。验收在真实世界帧下执行 JASS 普通点单，移动跨区并触发前述回归。通用队头替换与完成记账沿留。

## 首波攻击点单行军契约

已核 War3.exe、Game.dll、DotA 样本哈希与本记录前述三值一致。E-0257 增补八的 `e0257-attack-order-dispatch.txt` 给出零扩展空 widget 的 `0xd000f → 0x6f47d250 → 0xd016b → 0x6f5e2440 → 0x6f03e790`。在现有点单交接带加入 `ORDER_ATTACK`，沿 `motion_chain::intake::consume_point_command_with_walk` 的受理、路径修正、移动能力及速度门，将已有 XY 送入 `UnitWalkRuntime::issue_move`，外层记录与交接审计仍为 attack。后续区域回调重新下发时复用同一 provider 复位。验收从正式 `--map` 自然生成 24 个普通兵，记录初次位置，核对 24 个无 widget 的首段 attack 目标，再核对行军中的真实位置和当前订单。目标攻击、索敌、到达后的攻击状态、队列替换与失败通知留在后续契约。
### 验证与命令卡接线

真图 `dota_local_ready_natural_first_wave` 1/1 通过。105000 游戏毫秒无小兵，106005 毫秒生成 24 个，107010 毫秒 24 个都已离开首采位置并保留 attack 当前单。`motion_wire_e0250` 与 `battle_spell_e0310` 各 8/8。全量未跑（多窗口令）。

E-0310 事实七及安装档机械复读（`.local/dota-combat-fields-20261231.log`）确认 `CmdAttack` 的 `Buttonpos=3,0`、`Art=CommandAttack`、`Hotkey=A` 及提示。E-0257 增补八确认点单及 widget 单分派。静态命令卡从生效 `UnitWeapons.weapsOn` 读取武器槽，复用对象库字段解析、`HudRuntime` Profile 与皮肤映射、命令卡命中、`KNOWN_FLAG_SITES` 和 0x11 点单入口。验收真图购买后的命令格内容、按钮命中和对空地发 `0xd000f` 后的实际位移。运行期禁用位和目标单位交互另行核对。

`dota_menu_sale_from_cursor` 1/1 通过。真图 `Hmbr` 命令格显示 `BTNAttack.blp`，命中后可发攻击点单，英雄由 `[-6564.2676,-6810.2246]` 向目标方向走至 `[-6497.8945,-6810.239]`。日志 `.local/dota-hero-attack-20261231.log`。全量未跑（多窗口令）。

## JASS 目标订单契约

E-0310 事实五及增补二 R4g/R4q/R4r，E-0278 面⑦：`IssueTargetOrder@0x6f1e96a0` 先经 `0x6f1f1900` 查名。ById `0x6f1e96c0` 解析单位和 widget，经 `vt+0x64` 取归属槽，再进 `0x6f1e9710`。复用 `issue_tgt_core`、`RuntimeGates` 和 `OrderQueue`。使用单位现行坐标，成功提交保留构造对象的实值 widget 或降级点；未知名与无效目标返假。验收用名称和整数签名核对有效订单、明确拒绝无效输入，以及真图 `GetUnitCurrentOrder` 所读的下发结果。E-0257 增补八的追击与承伤单独接线，目标订单待交接需保留 widget。原版 0x12 弱引用供给与可破坏物坐标通道仍待核查。

## 已指定单位的追击

E-0257 增补八原始指令摘要中的 `0x6f47d58c` 目标子单和 `0x6f03e3a0` 范围复验。首轮接唯一启用武器的单位，按有效 `.w3u`/`UnitWeapons` 的 `uaen` 和 `ua1r/ua2r` 供给射程，有限值取至少 32。通过既有行走站追踪单位当前坐标，进范围走 `reset_station`，移动途中保留目标句柄。重复步保留有效路径，目标离开上次瞄点范围后更新。目标移除、死亡、替换点单和停走取消。E-0318 `is_unit_in_range_xy` 为现有 XY 判定，碰撞与高度范围扩展仍待细化。E-0335 的本地选集逐员下发先接已证执行入口，0x12 弱引用及同步发送仍沿留。验收用真图英雄从射程外发目标单、靠近停在正射程、停走后无需继续追；再用普通用户窗口拾取敌方单位下发同一订单。
## 对局生命读取与追击回归

E-0314 Q4/T4、E-0240 三入口及 E-0333 HUD-EV8 共用 CUnit `vt+0x12c` 的现行生命。复读 `e0314-terrain-widget-static.txt` 与 `e0314-terrain-widget-emu.txt` 后，单位 `GetWidgetLife` 从现有 `UnitRecord.states[0]` 读取，物品与可破坏物沿用已有组件。对带明确生命上限的单位，`SetWidgetLife` 和 `SetUnitState(...,0,...)` 均消费 E-0240 的 `life_set`，并从同一状态读回。缺上限时保留脚本显式供给，生命差报触发、初始生命及原版英雄衍生属性待接。验收使用显式生命记录验证两个读侧、写侧夹取及无效句柄。追击验证继续使用 E-0257 增补八与原真图 `Hmbr` 标本，目标经标准点令走出射程后恢复追击，再以接受的点单及移除目标验证取消。


追击及生命读写定向回归通过。`dota_firstattack_e0328` 6 项、`battle_terrain_widget_e0314` 9 项、`battle_unit_attrs_e0318` 8 项。全量未跑（多窗口令）。日志 `.local/dota-pursuit-life-20261231.log`。

## 脚本停止命令契约

E-0310 R4、E-0250 事实 K 与 WSIM-EV13 给出名称入口 `0x6f1e9080` 查名后进入整数入口 `0x6f1e90a0`，两者共用 `0x6f1e90d0` 的接受门及构造提交。复用 `spell_natives::resolve` 名查、`can_issue_immediate`、`issue_gate`、`CtorArgs::imm` 和已接通的 `consume_immediate_command_with_walk`。只将通过门的 Stop/Hold 交给世界行为链。验收有实位移的目标追击中，以两种签名中断且原位保持，接收后仍能重新下 attack 单；未知名和移除单位不下单。原始行 `e0310-e0309-e0308-e0247-closure.txt` 的 R4 及 E-0257 攻击分派摘要用于分别钉命令门与目标追击。其他立即指令的能力效果和通用队列逐项完成沿留。

## 玩家单位目标单定向验收

脚本停止与驻守通过 dota_firstattack_e0328 6/6、battle_spell_e0310 8/8、jass_tick_exec_e0211_e0231 40/40，game_client 定向 cargo check 通过。日志 .local/dota-script-stop-20261231.log、.local/dota-script-stop-check-20261231.log。全量未跑（多窗口令）。

复用 E-0335 Q4 的 game_camera::from_state、project_world_to_screen 和 pick_script_unit_at，及 E-0257 增补八的 issue_local_attack_target 与追击执行接口。验收在正式菜单购入 Hmbr 后，于可通行的正射程外放置一只真图兵型测试目标，使用相机地形采样投影取光标。下单后核对目标句柄与英雄位移，发玩家 Stop 后核对同一英雄位置保持。测试目标经 JASS 测试供给，0x12 弱引用及窗口输入回放仍待验。

E-0240 班 H 原始伪码 245–283 核对：夹取操作留在局部量，末尾与伤害包重读取大。E-0257 掷算摘要及 battle-carry13b-ev 的初始化 thunk 将同一原版地址钉为 1.0。承伤套件仍显式注入不同 cap，后续生产供给应使用真值并核对杀伤类型等输入，现轮不改测试配置。英雄创建最大生命沿留 E-0308 消费注记的安装调用空洞。

玩家目标单回归在正式菜单入口复现拒单。E-0335 本地命令验收与正式装载的槽带样本表明，env+0x610 是网络会话槽 0，同局地图玩家槽为 1。所有权与命令卡沿用 script_local_player_slot，保持会话槽用于装载与命令泵。验收正式菜单及 --map 两条入口均让槽 1 真英雄下达目标单。

真图 `dota_menu_sale_from_cursor` 1/1 通过。正式菜单与 `--map` 两路均验证追击，英雄由 `[-6497.8945,-6810.239]` 移至 `[-6409.398,-6810.2246]`，通过 `push_frame_audited` 回送 Stop 后位置保持。日志 `.local/dota-player-target-20261231.log`。`cargo check -p war3 --features 'render fontraster win32'` 通过，现有两个未使用项警告。全量未跑（多窗口令）。

## 目标对象命令载荷

E-0210 详情「目标对象命令的线格式勘正」逐体对合接收 e 和发送 d18，四种命令各保留父体读写序，`0x12/0x13/0x14/0x15` 载荷应为 30/38/43/51 B。复用 `netcmd::wire::payload`、已有编解码及命令流解析。验收给出含非零字对、雾区字节和浮点尾的定值向量，后接一个 Stop 子码验证流游标。所需资源为已核基准 Game.dll 的两份 REA 原始结果，无新取证。创建对象引用和本地目标单的同步入队另行消费。

`netcmd_e0210` 11/11、`netcmd_pump_e0210_e0178` 5/5、`netcmd_pump_slots_e0210` 6/6 通过。日志 `.local/dota-target-wire-20261231.log`。全量未跑（多窗口令）。

## 正式对局承伤配置

E-0240 班 J，原始 `out-20261116141957-parallel-ev-damage-20261116_j-field-f9pa.json` 及对应摘要。查询 `0x6f02a4b0` 以键是否命中决定是否回落。自定义键命中后，`0x6f0221d0 → 0x6f6d1bf0 → 0x6f18b070` 的出参预置零，索引越界保持零。复用 `profile::parse`、`Section::values`、`GamePlaySource` 和 `gameplay_constant`。沿 `script_bootstrap::load_hero_misc_texts` 读取生效安装档 `War3Patch.mpq:Units\MiscGame.txt` 和 `war3mapMisc.txt`，与英雄常量同在 main 前安装。两档 SHA-256 见 `.local/dota-damage-misc-20261231.log`。验收正式 DotA 入口可读 `DefenseArmor=0.06`、`DamageBonusNormal[2]=1.25`、缺键为零，并用两组不同长度的键验证覆盖键无索引时读零。非法数串的原版转换等价性沿留。

下一步落血依赖 E-0229 的 `uhpm → UnitBalance.HP` 以及 CUnit 初始化对位。已核 `0x6f66cd0c/0x6f66cd1b` 的属性参数是 `unit+0xb8`，E-0308 最大生命 getter `0x6f667b40` 使用 `unit+0x98`，分别核对其初始化站。英雄上限还须消费 `0x6f50b930` 安装序。受伤事件与实际扣血需在同一调用内衔接，并在通知回调后读当前生命。

承伤配置的正式真图首波验收 1/1 通过，日志 `.local/dota-gameplay-misc-20261231.log`。

## 非英雄出生生命契约

E-0229 `uhpm → UnitBalance.HP` 与 E-0250 G/H 创建段对位。静态复读 `evidence/parsers/probe_e0229_unit_spawn_life.py` 固定 Game.dll e04d1716…0c3a。`0x6f6699a6` 比对 `HP` 后读类型节点 `+0x80`，与加载 `0x6f64f4d0` 及创建 getter `0x6f64d4fb` 相合。`0x6f64d530` 从玩家 `+0x29c` 取 E-0327 handicap，软乘后经 `0x6f054060` 加 `0.5f` 并向下取整。`0x6f65aee4/e7` 将同一值填描述块 `+0x3c/+0x38`，`0x6f6350d0/de` 先调上限虚槽 `+0x144`，再调现行值 `+0x124`。现行值入口负数钳零，两个 setter 指向 CUnit `+0x98`。

复用 `UnitObjDb::standard_field/effective_field`、运动域已有标准带与地图对象投影、`PlayerExtStore::get_handicap`、`soft_mul/soft_add` 和 `set_unit_widget_life`。在 `create_unit_world` 公共站初始化非英雄生命，因而脚本区域通知及售卖回调读取到出生值。对象库在脚本车道安装前到位、安装后到位及重装时都供给后续创建。验收真图 24 只首波兵的 HP 对照有效 UnitBalance 样本，并覆盖普通兵父类继承与创建时的非 1.0 handicap。英雄衍生生命仍待 E-0308 安装器对位，出生后改变玩家 handicap 的单位回调为独立面。

定向 dota_local_ready_natural_first_wave 1/1 通过：106005 毫秒自然生成 24 只兵，107010 毫秒均在行军，当前生命与上限分别符合 700/550/300/475 的类型对照。u002 在 1.5 handicap 下出生值为 713，脚本车道重装后同样成立。对象库晚装分支暂无专门的出生生命验收。motion_wire_e0250 8/8 通过，覆盖共用对象投影的运动与碰撞调用。静态脚本通过 24 个指令钉位及常量核对。cargo check -p war3 --features 'render fontraster win32' 通过，保留两个既有警告。全量未跑（多窗口令）。日志为 .local/dota-spawn-life-20261231.log、.local/dota-spawn-life-check-20261231.log、.local/dota-spawn-life-motion-20261231.log。
