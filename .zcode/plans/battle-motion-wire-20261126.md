# J 窗任务记录：对局线·整合窗——运动链装配期挂接（2026-11-26）

- 窗口：J（第三批派工 `parallel-development-prompts-20261126b.md`「J：对局线·整合窗」）。纯消费写码，零 REA job、零 War3.exe 启动、零 attach。
- 目标：单位进入世界单位集合的同一个站就进入运动链；对局入口不靠任何手工挂接（R35 登记「真实对局里运动链为空」的接线面）。
- 证据 ID：E-0250（增补四 C1／事实A·B·C·K·L·Q；消费注记三／四「登记给整合窗」「沿留」）、E-0253（U-B6 落世界站、U-D3 世界读侧、U-D1/U-D2/U-D3-a 沿留）、E-0229（objdb `umvs` 与有效定义读法）、E-0241（units.doo 解析面）、E-0264（停单面）、E-0268（Booty Bay 格原点旁证）。只读引用：e0257.md:75/99/169/583、e0281.md:64-67、e0247.md:51。
- 资源/REA 依赖：零 job、零桥。全部依据=入库证据档＋当前源码。本窗未读 Game.dll 盘面、未跑任何探针。

## 1. 开工核对

- 公共纪律：`war3rs-window-common-prompt.md` 存在，已完整读并照做；二级索引 `INDEX-battle.md` 已读。
- `git fetch`：**TLS 连接错误**（`unexpected eof while reading`，网络侧），开工起连续 5 次失败。本地 `origin/main`＝HEAD＝`ad0a5eae`（R35 落码提交＝任务书快照 HEAD）。任务书引用的 R34 `c6ec93ff`／R35 `ad0a5eae`、E-0250 与各文件在当前 main 可见。收尾前重试，结果记在 §9。
- 开工 `git status --porcelain`：仅 `?? .zcode/plans/parallel-development-prompts-20261126b.md`（派工文件，不碰）。开工后他窗在途出现：` M docs/evidence/e0250.md`（T1 认领块 3 行）、` M docs/evidence/e0300.md`（T2）、三个取证窗任务记录未跟踪——**均不碰**；本窗对 `e0250.md` 只在文末追加，提交内容＝HEAD blob＋仅本窗增量。
- 目标二进制（sha256sum 实测）：War3.exe `487622df…e0f2`、Game.dll `e04d1716…0c3a`，均吻合。
- 必读已读：AGENTS.md／docs/PROJECT.md／docs/EVIDENCE.md／docs/TRACKS.md／docs/COLLABORATION.md；e0250.md 全文；R34／R35 任务记录；对局台账 R34／R35；派工文件第三批 J／T1 两段。
- 行尾实测（`git ls-files --eol`＋CR 字节计数）：e0250.md／EVIDENCE.md／TRACKS.md／对局台账工作区与 HEAD 均纯 LF。

## 2. 任务书与现状的出入（以证据档与源码为准）

1. **挂接接口零调用方属实**，另加一条：`UnitCommandRuntime::remove_unit` 同样在 `src/` 零调用方（E-0264 停单承载从未被触发）。
2. **「doo 放置记录与脚本创建单位的坐标」——R35 的 e2e 只取了脚本单位**（`TickExecCore::units()` 行 `x/y`）。doo 放置单位在产品里不是世界单位集成员：`world_prelude` 把 `war3map.doo` 物化成**静态审计实例**，`EntitySnapshot::is_operational_units` 恒 false（world_prelude 边界 2／world_entry 边界 2「实体永不入 tick」红线，测试 `world_entry_e0231.rs:639` 锁死）；`units.doo` 只有解析器（E-0241），E-0253 拿它当脚本序的 oracle（61 记录＝2 sloc＋59 单位同图同值），没有物化站。⇒ 没有可挂的「进入世界单位集合」的站，本刀不挂（见 §3 ①），登记未接项。
3. **验收「世界里可移动单位数＝运动链里单位数」**：本刀把全部活性世界单位挂进运动链（位置单一源须对全部世界单位可答；运动组件对无移动能力单位是否存在未证＝T1 ②）。审计行给四个数：`world_units`＝`chain_units`、`world_movable`＝`chain_movable`，两组相等。
4. **「产品现有的保守掩码」**：产品的掩码位形只有两种——`UnitOrderMasks::default()`（`0xffffffff` 对，门关，引擎关断位形）与 `open(a,b)`（值＝调用方显式供给）。本刀的工程承载＝可移动单位用开门位形、不可移动／速度未解单位用产品既有的关断位形（§3 ③）。
5. **脚本侧点单 native 未实现**：`IssuePointOrder*` 在 `tick_exec` 无实现（只有 `IssueImmediateOrder`／`IssueTargetOrder` 记录面）。任务书 D「脚本的移动订单经既有正式入口」在产品里当前不可达，本刀不扩面（tick_exec 非本刀文件面），登记。

## 3. 查库：四个挂接输入逐项证据出处（写码前）

| 输入 | 证据出处 | 产品读面（复用） | 处置 |
|---|---|---|---|
| ① 位置·脚本单位 | E-0253 消费注记二（U-B6，e0253.md:206）：`create_unit_world` 落世界站，放置事实五域 handle/owner/x/y/face＝E-0250 C1 契约级；E-0253 消费注记三（U-D3，e0253.md:229）。引擎侧＝位置提供者 `+0x70/+0x74`（E-0250 事实B；增补三事实R 修正为帧对齐外插） | `TickExecCore::units()` 行 `x/y`（R35 e2e 同一面）；实体锚＝`world_entity_of` | **接** |
| ① 位置·doo 放置 | E-0241＝`war3mapUnits.doo` 解析器；E-0229 增补十三／E-0231 刀6＝`war3map.doo`→静态实例 | `world_prelude` 实体快照（静态审计） | **不接**：非世界单位集成员、无物化站；引擎侧 doo→CUnit 创建站未取证 |
| ① 位置·provider 初始锚 | 单位创建时提供者初始锚怎样写＝未登记事实 | — | 挂接位＝放置事实；T1 ② 对照表出后对拍 |
| ② 速度 | E-0229 事实W-1（e0229.md:378）：UnitMetaData `umvs→spd/UnitBalance/int`；E-0250 事实C：`[unit+0x70]`＝基础速度、`[unit+0x78]`＝当前速度，objdb 侧来源＝E-0229 `umvs` | `UnitObjDb::standard_field`（R35 e2e 同式）＋`effective_field`（E-0229 事实X-1/U-1：标准值→地图修改 last-wins） | **接**；钳制对不施加（下行） |
| ② 速度·钳制 | 钳制对 `DAT_6fbec450..46c`、变体选择 `FUN_6f66ea60(owner,0)`、升级下限 `DAT_6fbeb5cc`／上限 `DAT_6fbeb5c8`＝运行期值（E-0250 V6 他机输入） | — | **未闭**：`umvs` 原值直供，登记 |
| ③ 订单掩码 | E-0250 事实A/C1：门 `[unit+0x1e0]&[unit+0x1dc]!=0xffffffff`（`0xffffffff`＝关），称「掩码对」；事实K＝订单 id 全集，不含掩码值；事实J：第三对 `+0x38/+0x3c`。E-0210＝命令域（泵/wire/发送带），无 CUnit 字段初值。e0257.md:75/99/169 把同一对读作「能力链非空」（`FUN_6f044150` 能力 walker 的链非空判定）——与「掩码对」读法并存未裁定。CUnit 初始化器 `FUN_6f66c930`（e0281.md:64-67 槽 `+0x1ac`；e0257.md:583 写站）对这对字段的初值＝未登记事实 | 产品 `UnitOrderMasks` 两种位形 | **取不到真值→工程承载**（§2-4）；T1 ② 在补 |
| ③ 死亡旗 | `[unit+0x5c]` bit8＝死亡门（E-0250 事实K：`0xd0004` 死亡门；e0247.md:51：ReceiveDamage 首门）；E-0269f：bit16 STRUCTURE／bit30 HERO 排除位。新建单位的 `+0x5c` 初值＝未登记事实 | `UnitRecord.flags_5c`（产品 `[unit+0x5c]` 承载面；缺省 0，写方＝objdb 集成 U-D1 沿留，唯一写面＝宿主注入 `set_unit_flags_5c`） | **接产品承载面现值**（缺省 0＝存活位形）；初值真值 T1 ② |
| ④ 地图域下界 | E-0250 事实L／事实Q：`[Agile+0x6c/0x70]`＝宿主单例 `DAT_6fbb82bc` 所指对象两字段的运行期读（「Agile」见于 15 个证据档）；取值来源未证。旁证非直证：E-0268（e0268.md:121）Booty Bay 地形格原点 `(x+12544)×1/128`／`(y+6400)×1/128`——V-M8 夹具拿它当 `map_lo`，但「Agile 下界＝地形格原点」的等同关系未证，本刀**不据此填值** | `MotionChainCells::default`（`map_lo=(0,0)`） | **不填**；缺省 0＝占位，审计行明示；T1 ① 在补 |
| cells | E-0250 增补四契约 C1（事实U 七 cell 静态初值） | `UnitCommandRuntime::new` 的缺省 cell 组 | **不调 `set_motion_cells`**（缺省即静态初值；p5 仍显式） |
| 域面 | — | `MotionDomainFace` | **不调 `set_motion_domain_face`**（None＝缺席零修正）：产品入口无域面装配面——`WalkabilityGrid` 只有测试夹具构造，`MotionDomainFace` 的阈链／贴墙偏移对／编队旗＝N8／运行期显式读数 |

## 4. 源码定站

- **世界单位集**＝脚本序活性集（`TickExecCore::units()` 非_removed 行；tick_exec 档头「产品世界单位＝本表非 removed 行」）。成员变化的唯一站＝`TickExecCore::create_unit_world`（E-0211Y／E-0253 §3）与 `RemoveUnit`（置_removed 旗）。
- `create_unit_world` 在 `TickExecDomain` 内，拿不到链侧的 `UnitCommandRuntime`；链侧能在「脚本刚跑完」处观测单位集的站有三个：`WorldEntryChain::script_run_named` 尾（〈init〉／config／main／宿主具名推进——`script_boot_config`、`script_run_main`、game_client `run_main_at_world_start`、war3_game 三站全经此）、帧内脚本 tick 钩 `ChainHostBridge::script_game_tick`（`on_game_tick` 之后）、`frame` 帧首（兜住宿主在帧间经显式推进面造／删单位）。
- 处置＝**对账式挂接**（`motion_wire::reconcile`，幂等）：活性集里不在链内的单位→`attach_unit`；挂接面自挂、现已不在活性集的单位→`remove_unit`（E-0264 停单面既有承载）。已在链内的单位不重挂（`attach_unit` 是整体覆写，重挂会把走动过的单位拉回放置事实）。
- 运动链键＝落世界实体锚 `EntityId::get()`（与 R35 e2e、`select_entity`→选择快照→CGroup 广播的成员键同一键空间）。

## 5. 证据契约与产品承载（写码前登记）

| 项 | 证据 | 产品承载 | 工程承载／未闭 |
|---|---|---|---|
| 挂接站 | 源码定站（§4）；E-0253 U-B6 | `world_runtime/motion_wire.rs`：`reconcile` | 引擎侧＝单位创建时组件初始化，未证（T1 ②） |
| 位置 | E-0250 C1；E-0253 U-B6 | `attach_unit(x=rec.x, y=rec.y)` | provider 初始锚写方未证 |
| 速度 | E-0229 `umvs`；E-0250 事实C | `UnitSpeedTable`：标准值全量＋会话 `.w3u` 覆盖（`effective_field`） | 钳制对未证不施加 |
| 订单掩码 | 无真值 | 可移动（`umvs>0`）→开门位形常量；其余→`UnitOrderMasks::default()` | **工程承载**，代码注记写明 |
| 死亡旗 | E-0250 事实K bit8 | `rec.flags_5c` 现值 | 初值未证 |
| 移除 | E-0264（vt+0x98 停单／`FUN_6f24bec0` 订单队列移除） | `remove_unit` | 死亡触发站未接线（§7-3） |
| 地图域下界 | 未证 | 产品缺省 | 占位＋审计行 |
| cells／域面 | 增补四 C1／— | 产品缺省／None | 见 §3 |

## 6. 验收输入／预期（预登记）

- **V-W1 零手工挂接 e2e**（新文件 `tests/motion_wire_e0250.rs`；真图 Booty Bay，沿 `b8_open` 装配开到开跑站；库侧输入经 game_client 同一站 `assemble_prelude(&db,&families)` 供给）：开跑站后 `world_units>0` 且 `world_units==chain_units`、`world_movable==chain_movable>0`、`speed_unresolved==0`；`chain.unit_position(unit)==Some([rec.x,rec.y])`（全程未调 `attach_unit`／`set_*`）；审计两行在档，第二行含「占位」。
- **V-W2 位移与到达**：单选玩家 0 首个 `umvs>0` 单位→`submit_unit_order`（0x11，wire 22B）→`flush_outbox`→帧驱动→逐帧位置＝起点＋方向·速度·t（容差 2.0）→到达点 `(0, sy−32)`（**占位**：x 被缺省下界 0 钳，y 减余量 32.0）→冻结；journal 含 `Intake{Accepted}`／`LoaderApplied`／`DueTargetPrestep`／`ArrivalDetached`。
- **V-W3 后续创建与移除**（自定义脚本叠加真图会话）：具名运行站创建→入链；同站创建即移除→从未入链；帧内（timer 回调）创建→该帧后入链；帧内移除已挂接单位→`UnitRemoved` 行＋速度清零＋位置冻结；每站后 `world_units==chain_units`。
- **V-W4 入口零手工挂接回归锁**：两个 bin 源码与本 e2e 源码不含 `.attach_unit(`／`.set_motion_cells(`／`.set_motion_domain_face(`／`.set_unit_speed(`／`.remove_unit(`／`.set_cells(` 调用形。
- **V-W5 既有向量全保持**：V-M1..V-M8、R35 的 27 个新增向量（`motion_truth_e0250` 19、`motion_angle` 模块内 7、`b8_motion_position_chain_real_map` 1）零改动通过；`melee_parity_e2e_b8.rs` 本刀不改。

## 7. 位置消费方核对表（任务书 C）与未接项

### C. `WorldEntryChain::unit_position` 注记称「JASS 查询／实体快照／呈现接口共此一面」——逐个核对

`unit_position(` 在 `src/` **零调用方**（只有 `melee_parity_e2e_b8`／`motion_chain_e0250` 两个测试文件在调）。下列消费方当前全部读 `UnitRecord.x/y`（CreateUnit 实参＝放置事实），不读运动链 provider：

| 消费方 | 读点 | 读的是 |
|---|---|---|
| JASS 查询 | `tick_exec.rs:3712/3721`（GetUnitX／GetUnitY）、`:3732`（GetUnitLoc） | `UnitRecord.x/y` |
| JASS 枚举 | `tick_exec.rs:1943-1944`、`:2029-2030`（GroupEnumUnitsInRange 族） | `UnitRecord.x/y` |
| 实体快照 | `world_state::script_units_face`（world_state.rs:229-252，U-D3） | `UnitRecord.x/y`（档头注「＝位置提供者现行值承载」，实际是创建事实） |
| HUD | `game_hud/data.rs:369`（经 `snapshot.script_units`） | 同上 |
| 呈现 | `game_client/main.rs:1344/1778` 世界场景脚本单位面差分（经 `world_state().script_units`）；`render/world_scene.rs` 消费 `ScriptUnitsFace` | 同上 |
| 前置快照 | `world_prelude` doo 实体 | 静态放置面（非世界单位集） |

本刀不改它们（任务书 C）。后果如实：单位经运动链走动后，上表各面读到的仍是放置事实。

### 未接项

1. **doo 放置单位**不入运动链（§2-2）。接入其物化站时沿用同一挂接面。
2. **死亡→停单未接线**：脚本单位记录面没有死亡标记（`flags_5c` bit8 无写方；`TickExecDomain::emit_unit_death` 不标记记录），`remove_unit` 的死亡触发站无从观测。移除（`RemoveUnit`）已接。
3. **地图域下界占位**：缺省 `(0,0)`，负坐标目标被钳到 0。T1 ① 出真值后补一小刀（`map_lo_x/y` 供给＋审计行翻「已供给」）。
4. **速度钳制对**未施加；`umvs` 缺行的单位速度＝0（审计 `speed_unresolved`）。
5. **订单掩码与死亡旗初值**＝工程承载，T1 ② 对照表出后对拍。
6. **域面缺席**：目标修正／环回退／编队布点零修正（与 R35 同）。
7. **脚本侧点单 native**（`IssuePointOrder*`）未实现，脚本移动订单在产品里不可达。
8. **位置单一源未贯通**：§7.C 表各面仍读放置事实。
9. **bin 侧审计行打印**：审计两行经 `WorldEntryChain::motion_wire_audit_lines()` 给出；两个 bin 不在本刀文件面，未加打印（各一行）。
10. **速度表供给晚于挂接**（宿主在单位落世界之后才供给对象库）：速度回填；未加载过订单的可移动单位重挂换开门掩码，其余掩码留关断（审计可见）。
11. **对账成本未在大图上测**：对账在每个带车道的 GameTick 子步跑一次（`script_game_tick` 钩后）＋帧首＋具名运行尾，每次按单位数线性并建一次链内快照；Booty Bay 71 单位无感，数千单位的图未测，必要时再加「单位集版本号」短路。

## 8. 实现范围

**新文件**

- `crates/war3/src/world_runtime/motion_wire.rs`：`FIELD_UMVS`／`ENGINEERING_OPEN_MASKS` 常量；`UnitSpeedTable::from_objdb`（标准值全量＋会话 `.w3u` 覆盖）；`MotionWireState`（速度表＋自挂账＋累计计数）；`reconcile`（对账式挂接）；`MotionWireAudit`／`audit`／`audit_lines`；模块内 6 测。
- `crates/war3/tests/motion_wire_e0250.rs`：4 测（§6 的 V-W1..V-W4＋对象库晚供给）。

**改动**

- `world_runtime.rs`：`pub mod motion_wire;` 声明一段。
- `world_runtime/motion_chain.rs`：`UnitCommandRuntime` 增两个只读面 `unit_rows`／`domain_face_present`（挂接对账与审计所需；未改任何既有签名）。
- `world_entry.rs`（只动装配段与运动接口段）：模块头接缝条；`WorldEntryChain` 增 `motion_wire` 字段；`script_run_named` 尾对账；私有 `wire_motion_units`；公开 `install_unit_object_db`／`motion_wire_audit`／`motion_wire_audit_lines`；`assemble_prelude` 同站供给速度表；`frame` 帧首对账＋`ChainHostBridge` 增 `motion_wire` 字段＋`script_game_tick` 钩后对账；`Debug` 增审计摘要；接口段注记（`unit_commands_mut`／`set_motion_cells`／`set_motion_domain_face`／`unit_position`，及 `submit_unit_order` 里陈旧的「此处尚未接入消费带」一句）。

**未改**：`tick_exec.rs`、`worldstart.rs`（世界启动编排内没有单位创建站，无需接线行）、两个 bin、`melee_parity_e2e_b8.rs`、`attack_*.rs`／e0257.md／`render/`／`menuflow/`。

## 9. 验证结果（只认 `./war3rs.ps1 test`／`build` 实际输出；日志在 `.local/j-motion-wire-20261126/`）

- **全量 test 门**（`war3rs.ps1 test`＝`cargo test --workspace`）：**exit 0，297 结果块全 ok，3036 passed／0 failed／0 ignored**，零 LNK1104，Doc-tests war3 块 0/0/0 通过。跑了两遍，读数相同：①2026-11-26 23:51–23:55（`full-test.log`，代码终态前两处小修之前）；②**待提交树终跑** 2026-11-27 00:01:26–00:05:56（`final-test.log`，账目四件与两处小修之后；`status_before_final.txt`／`status_after_final.txt` 逐行一致）。基线 R35＝296 块 3026；增量＋1 块＋10 测＝本窗新增（e2e 4＋模块内 6）。
- **全量 build 门**（`war3rs.ps1 build`＝`cargo build --workspace --release`）：**exit 0**（`full-build.log`：`Finished release … in 25.64s`；待提交树复跑 `final-build.log`：exit 0，零重编）。
- **本窗套件读数**：motion_wire_e0250 4/0、melee_parity_e2e_b8 4/0（R35 对照未改动仍过）、motion_truth_e0250 19/0、motion_chain_e0250 3/0、motion_g_e0284 10/0、unit_cmdexec_e0250 6/0、evidence_index_format 5/0。
- **e2e 实测**（`e2e_run4.log`／`e2e_run5.log`）：审计行 `world_units=71 world_movable=61 chain_units=71 chain_movable=61 speed_source=umvs(836+0) speed_unresolved=0 … attached=71`＋占位行；真图零手工挂接 `frames=1739 dist=8256.1 speed=190 max_err=0.1074 arrival=[0.0, 1536.0]`（与 R35 手工挂接对照逐数相同）；晚供给回填后 `frames=1739 max_err=0.1084`；对局中移除 `tick_frame=20 doomed_at_tick=[328.2, 297.7]`。
- **环境与佐证**：主目录直跑；`crates/` 下只含本窗改动（`status_before_full.txt`／`status_after_full.txt`：唯一差异＝他窗新增探针文件 `evidence/parsers/probe_e0302_corner_death_pose.py`）。
- **静态检查**：`cargo check --workspace --all-targets` exit 0、0 error；本窗文件零警告（余 13 条为其它文件基线）；rustfmt：`motion_wire.rs`／`motion_wire_e0250.rs`／`motion_chain.rs` 干净，`world_runtime.rs`（含子模块递归检查）零差异，`world_entry.rs` 只余 3 处 HEAD 既有未格式化行（非本窗，未动）。
- 零 REA job、零 War3.exe 启动、零 attach。
- **边界**：以上证明的是「按在库证据与工程承载接线的产品代码在既有与新增向量上自洽」，不是原版功能完成——地图域下界、订单掩码、死亡旗初值不是引擎值；位置单一源未贯通；doo 放置单位与死亡脱钩未接（§7）。

## 10. 实录

- `git fetch` 自开工起全程 TLS 握手失败；HEAD＝`ad0a5eae`＝最后一次成功拉到的 `origin/main`。push 结果见收尾报告。
- 查库时用 `cut -c`／收尾时用 `tail -c` 截中文行，整段显示成乱码／抛解码错各一次——读中文片段用 Read 或 python 切片（记忆里早有这条，仍犯）。
- `rustfmt` 对带 `mod x;` 声明的文件会递归格式化全部子模块：`world_runtime.rs` 只能 `--check`；基线是否干净要在原路径核，拷到 `.local` 会因解析不到子模块直接报错。
- e2e 三处测试侧错（均非产品缺陷）：`usize×i32`；只读引用上取 `script_exec_mut`；晚供给场景前 4 帧已让运动域时钟走过，逐帧期望式须用相对 Δt 与帧号参数。
- **「59」是 E-0253 中途停点口径**：完整 main 后世界单位集＝71（CreateAllUnits 59＋StartingUnits 12，`melee_world_units_e0253.rs:738` 早有钉值）。差点把 59 当钉值写进断言；`b8_run` 注释「Booty 59」同属陈旧叙述。
- 一次 Edit 把无意义的占位文字误写进 `assemble_prelude`，当场改回并 grep 确认零残留。
- 晚供给回填里的「重挂换开门位形」只对 pristine 单位做（记录缺省且静止）；已接过立即单的只回填速度、掩码留关断——`attach_unit` 是整体覆写，重挂有状态损失面。
