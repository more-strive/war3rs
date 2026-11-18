# 真实运行差距评估

日期：2026-11-18。冻结基线：`50618d1a`。目标：判断距离真实地图持续游玩、完整客户端一致性验收的差距，区分库内局部实现、正式入口接线与原版运行期验证。

## 口径与依赖

- 独立检出：`D:/code/GameCode/war3rs-assess-20261118`；testdata Junction 引用主树，独立 `CARGO_TARGET_DIR`。主树有真实暂存意图与多窗修改，哨兵未重置；本轮不采用其在途改动、不修改其 index。
- 直接计算目标 SHA-256：War3.exe=`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`；Game.dll=`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。均与 EVIDENCE 相符。
- 入口：AGENTS、PROJECT、EVIDENCE、TRACKS、COLLABORATION、README、matrix；消费 E-0211/0213/0216/0217/0229/0231/0235/0240/0244/0247/0249/0250/0252–0269 的相关详情及落码注记。
- 原始复核：`evidence/summaries/ev-p3-arm_master.txt` 的 19 job 血缘；解析 `evidence/raw/out-20261118014354-job-1etx.json` 内 `content[].text` JSON 的 `normalized_result`，Game.dll digest 一致，0x6f1e2110/0x6f1e2dc0 分别完整返回 48/64 字节。本轮不新增任何原版行为结论、不投 REA job。
- 资源输入：安装根四 MPQ 生效覆盖链、内嵌 Booty Bay / Plunder Isle / Lost Temple 的 JASS 与 Units.doo；现有测试核对脚本来源、字节数、链哈希以及 doo 单位 type/x/y/rotation。E-0268 地面 pass 证据与当前纹理测试边界共同约束外观声明。
- 实现范围：只新增评估记录与仓库外 canvas；零行为代码更改。所有结论以冻结版本为准。

## 结论

当前处于“真实资源和地图脚本可执行、局部模拟原语已有实现”的 P1/P2 整合阶段，尚未具备真实地图持续游玩的完整闭环。初始化链已有实质进步，下一关键门槛是把玩家输入、单位命令、持续模拟、世界实体、相机和呈现接成同一条可验链。

不提供总体完成度百分比。测试数量、具名 native 臂数量、main 完成码与客户端全部功能的一致性分母不同，不能互换。

## 已经跨过的门槛

1. MPQ 覆盖链、地图载入、三文件 JASS 编译、config、main、触发器与计时器执行已有正式入口和测试。Booty Bay 与 Plunder Isle 的 main 完成码 1 已进入冻结代码断言；README 中 uninit-slot 停点过时。
2. E-0269 零条件 TriggerEvaluate/ConditionalTriggerExecute 链已激活。世界成型测试在显式玩家槽/种族/版本供给下断言 Booty 71 单位、Plunder 87 单位；其中地图预置单位分别 59/75，与 doo oracle 对拍。不能将 71/87 理解为所有种族、AI、玩家配置都已正确。
3. 正式入口有 headless 帧预算、窗口输入归一化、命令泵、HUD 更新、GPU 离屏/Surface 呈现和退出链。最小脚本触发器能在 GameTick 执行。
4. 运动步进、订单验证、伤害/死亡、生产门序、人口、迷雾、渲染矩阵等已有局部可执行模型。它们的存在不代表都已接入正式对局 tick。

## 阻断真实游玩的差距

### A. 场景还不是世界实体驱动

- `src/bin/game_client/main.rs` 的正式渲染两路仍构造 `TerrainLayer::Diagnostic`、固定 `PROVEN_MODEL_MPQ_PATH` 模型、`camera: None`。
- `render/entity_binding.rs` 的 EntityDriven 模型路径返回 Unresolved；玩家颜色、变体、实体状态到动画序列仍有未闭边。
- 库内纹理/矩阵/合帧 GPU==CPU oracle 验证了指定输入下的管线结果。`render_world_hud_combined` 明确使用逐 tile 一像素编码及合成 HUD quad，不能作为原版世界画面完成证明。
- E-0268 仍保留 tile BLP 实际消费站、世界基矩阵生产方、法线写方等残留。本轮不会以通用相机或纹理方案补猜。
- 影响：地图中已登记的 71/87 个单位，并不会自动成为正式窗口中对应的全部可见、可选、可动画对象。
- 通过条件：每个实际实体的来源、资源路径、世界变换、队伍色、动画状态与相机投影都可追溯；正式入口按世界快照逐帧呈现，验收覆盖遮挡、地形高度与实体增删。

### B. 输入到单位动作仍有断口

- 输入采集和部分会话命令已有接线；选择模型和订单编码也已存在。
- `world_order.rs` 明示编码→缓冲→记录链→泵 fire 为止；`world_runtime/unit_orders` 是独立接单/Pending 接口。
- `world_entry::submit_unit_order`、GAME_TICK 表中的 movement/pathing 仍保留执行 Pending；`motion_exec` 的队列/walker/步进为局部核，0xd019c 实参供给层及关联行为域未闭。
- 可走性/路径验证/编队布点存在，不等于可产出并持续执行绕障路径。
- 通过条件：真实客户端输入选择单位→点地→命令入队→tick 改位→碰撞/绕障/停止/替换→HUD 与模型同帧同步，零手动位置改写、零直调 apply_step 替代命令。

### C. RTS 经济与战斗尚未形成连续循环

- 伤害/死亡与攻击掷算已有局部实现；GAME_TICK 的 combat-damage 消费点仍 Unsupported。两者并不矛盾：缺的是自动目标/攻击时序/弹道/命中/受伤/死亡之间的产品接线和剩余证据。
- 生产有验价、扣账、人口与科技原语；真扣账时机、队列推进、完成释放仍未闭；E-0258 采集链登记未开发。
- 迷雾核心有格域写核，单位视野、共享视野、渲染更新仍未闭。
- AI 消费点 Unsupported，melee 传递闭包仍包含未实现的 AI/native 分支。
- 通过条件：采集→资源变化→建造/训练→可操作单位→交战→死亡/事件→胜负，在同一真实地图持续运行，并覆盖中断/取消/暂停和双方配置。

### D. 脚本初始化通过不等于运行期地图兼容

- Lost Temple 冻结测试仍明确在 `NewSoundEnvironment@0x6f1f15b0` 结构化停止，早于完整世界创建。
- melee 闭包分母为 116 个 native；具名臂仅是入口存在，null/域门、显式输入、部分 IsUnitType 臂仍会拒绝。注册完整不等于语义完整。
- 本轮复跑冻结版现有闭包审计得到 **Armed=82 / TableUnsupported=34 / NotInTable=0**（E-0269 刀10 文记 80/36 是更早时点，刀11 已新增读侧臂）。这是空参桥探针的分类结果，Armed 含域内拒绝，不换算语义支持率。
- ForGroup 当前集合扫描不等于原版 CProximityMap 的空间枚举顺序；非 null filter、回调上下文、RNG 初态和不同分支均需分别验收。
- 手工注入玩家槽/种族/版本得到的单位账本测试，与正式入口从地图和会话自然供给这些值是两道验收。
- 通过条件：三图真实配置无需测试注入完成初始化，再以事件触发覆盖 116 闭包中的可达运行期分支；域外 native 仍结构化报告，不能用 no-op 换取完成码。

### E. 完整客户端仍有独立的大块范围

- game_client 菜单装配仅首批 [0,2,3,4]；menu_preview 更多屏支持域不能当作正式入口已具备。
- 默认构建未启用 fontraster，菜单会打印 TEXT-EMIT-SKIPPED；音频编排使用 NullBackend；3D 菜单背景等仍有接线待办。
- 地图选择/配置→装载→游玩→结算→主菜单的自然导航，还需完整闭环验收。
- 存档容器、落盘链、录像读侧模型已经存在；当前全世界状态保存/恢复与持续回放一致性尚无完整客户端验收。战役、其他模式、联网客户端表面、异常路径同属 P3，不能因最小 melee 打通而省略。
- package 在 P4 前明确拒绝成品出包；现有里程碑包范围只是主菜单预览。

## 建议推进顺序与验收输入

1. **固定一张真实 melee 图做纵向闭环**：Booty Bay 双玩家固定配置；先让正式入口自然供给玩家槽/种族/版本，保留当前三文件来源和单位账本 oracle。记录当前结构化拒绝列表。
2. **世界实体与呈现同源**：关闭固定示例模型承载的验收口径，完成实体资源绑定、世界相机与地形消费链后，以字段、矩阵、事件和帧字节做机械比对。
3. **一条单位操作命令贯穿全程**：选择、点地、绕障、停止与重下令；补证供给边后接运动 tick。验收看逐帧位置、订单队列和事件，而非“泵 tick 数增加”。
4. **接通基本经济/战斗/胜负**：采集、训练、攻击、死亡、结算各一条完整循环；再扩种族、技能、物品、AI、迷雾与地图类型。
5. **客户端全面一致性**：页面、声音、存读档、录像、战役/联网客户端边界、异常及配置组合；最后 P4 打包验收。

这些是验收优先级，不是允许缩减立项范围。证据缺口与纯接线缺口应分开排期；没有闭合依据的边仍走查库→取证→登记。

## 本轮验证与未决

- 冻结版本执行 `./war3rs.ps1 test`，独立 target，**实际退出码 0**（终端会话 56849，完成至 Doc-tests war3，零失败退出）。其中 `game_client_script` 7/7、索引格式 5/5 的输出已直接回读；不以历史台账数代替本次总数。PowerShell 外层重定向未捕获内部 Start-Process 继承输出，`D:/code/GameCode/war3rs-assess-20261118-test.log` 为 0 字节，不能冒充完整测试日志；验证依据为本轮工具会话的真实输出及退出码。未执行 release build，无编译代码改动。
- 现有 `game_client_script` 第二图测试单独复跑，Plunder Isle 子进程 EXIT=0；`SCRIPT-CONFIG ok code=1`、`SCRIPT-MAIN ok code=1`、`GATE-OPENED state=GAME_STATE_PLAYING`；8 帧 / 21 game_ticks / 1 次离屏呈现 / inputs_pushed=0 / live_violations=0。**PLAYABILITY playable=false closed=4 pending=3 unsupported=2 gaps=9**；模型路径为固定 HeroArchMage。日志 `D:/code/GameCode/war3rs-assess-20261118-entry.log`。这是显式 --open-gate 的帧推进，既不证明自然开局，也不证明单位运动或真实 Live。
- 上述 gaps=9 为代码审计清单条目数，部分叙述晚于证据已陈旧（例如清单已说明 GameReady 触发边闭合，却仍归入缺口列表）；不能将其当成当前剩余任务数量。当前断口按实现调用点与最新证据交叉判断。
- 现有 melee 闭包审计复跑成功，82/34/0；完整 34 名名单见 `D:/code/GameCode/war3rs-assess-20261118-native-audit.log`，包括 AI、采集相关 blight、物品、目标订单、胜负/对话框及若干事件读侧等分支。
- 未启动原版 War3.exe、未 attach、未使用截图/视觉识别、未做原版运行期对拍。本轮没有性能、帧率、手感和音画一致性结论。
- 默认 test/build 特性不覆盖 fontraster、win32、harness 的全部产品路径；测试绿也不表示原版一致性已验收。
- 不新增整体百分比或工期承诺；缺少按完整客户端行为分支计量的分母，也缺少可支持估时的剩余取证工作量。
