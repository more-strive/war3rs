# 任务记录：UNIT-ATTR-AEGM-W 对局线消费裁决窗（2026-12-09）

写码＋裁决混合窗（件④裁决不落＝纯文档；件⑤可落＝落码接线）。零 REA job、零新 E-ID、
零 War3.exe 启动/attach、零运行期探针、零视觉判读；主目录开发，不建 worktree。

台账轮次：对局台账 **R209**（任务书指定；开工 HEAD=`1b9a9202`→班中 `2d851152`（菜单）与
`821af5c1`（UNIT-CREATE-W＝对局台账 **R207**）相继落库。R207 已在 `e0336.md` 落消费注记六
（沿留②③指针），故本窗对 R199 沿留④⑤的注记＝**消费注记七**。提交前重读台账末节核定：
末节≥R209 则让号顺延）。

## 目标

裁决并消费对局台账 R199（UANIM-W7，`docs/evidence/e0336.md` 消费注记五）沿留两条
（台账实文 L3734 ④⑤，上游＝R190 UANIM-EV6 面② 31 站普查）：

- **④「`'Aegm'` 条件 (4,0,1) 与 CAbilityExhume (2,0x200,1)（归对应技能域）」**：
  查库定位技能域 E-ID，核对产品技能条件面实况，裁决可落面或裁决不落。
- **⑤「`UnitAttrState`（不在本窗文件面）直调无尾站并行队列字段与 `TickExecCore`
  直接持有 `UnitInitTable` 接线（当前经 `set_init_table`/`mark_direct_birth_stand`/
  `mark_creation_station_from_init_table` 承载）」**：查库定位域证据与产品对应面，
  裁决并行队列字段与直接持有语义的承载缺口，可落则落码接线。

两件相互独立，分别裁决。

## 开工核对

- `git fetch`：远端 main＝本地 HEAD＝`1b9a9202`（开工）／班中前移至 `821af5c1`。
- 目标二进制：`War3.exe` sha256 `487622df…5e0f2`、`Game.dll` sha256 `e04d1716…0c3a` 双匹配。
- 工作树现存量实读判归属：menuflow/**、glue/{maplist,teamsetup,evtrt}/**、font/**（菜单窗在途）、
  e0336.md/台账/e0278.md/e0300.md 工作树 M＝**陈旧基删除形**（缺 R207/R208 增量的旧检出，
  非本窗面）；本窗自身提交一律 BLOBFILE 自提交时 HEAD 字节构造。
- 必读：war3rs-window-common-prompt／AGENTS.md／PROJECT.md／EVIDENCE.md／TRACKS.md／
  CONVENTIONS.md／COLLABORATION.md／INDEX-battle.md 已读；台账 R199/R190/R207 节实文已读。

## 证据 ID 与资源/REA 依赖（全部在库，零重复取证）

| 件 | 证据 | 在库位置 |
|---|---|---|
| ④ 两异形后继字节钉 | E-0336 增补（UANIM-EV6）面② F2-7（`0x6f52cf6f` 12B `6a016a006a048b808c000000`／`0x6f5b9536` 15B `6a0168000200006a028b808c000000`） | `evidence/summaries/e0336e-uanim-ev6-static.txt` L144/L155/L167/L178；sha256 `50ff93f7…ce6e` |
| ④ 31 站普查 | E-0336 增补（UANIM-EV6）面② F2-5/F2-6/F2-8（`[10] FUN_6f52ce40` 上游 `FUN_6f532140@0x6f53214d`、`[22] FUN_6f5b94b0`＝`CAbilityExhume::vt+0x428` RTTI `0x6fa28350`） | 同上＋`docs/evidence/e0336.md` L386–388 |
| ④ 两效应体现状 | 库内仅普查级：EV4 体头窗 ≤14 ins（`FUN_6f5b94b0` 0x126 B／`FUN_6f52ce40` 0x9a B 宿主界）；无全函数转录、无键链、无上游 `FUN_6f532140` 语义 | `evidence/summaries/e0336d-unitanim-ev4-static.txt` L12/L19/L1429–1443 |
| ④ `'Aegm'` 技能域 | E-0258 增补一（`'Awha'`+`'Aegm'`：`EntangledMine::vt+0x2f4 (0x6f528100)` 三门校验 `race==4/type=='ewsp'/same_owner`、共用 5 槽周期直入账——**采集域**，非动画条件臂域） | `docs/evidence/e0258.md` L393/L430/L445/L454 |
| ④ Exhume 技能域 | E-0278（`CAbilityExhume` 仅 RTTI/槽位引用级）；e0336 L388 压缩叙述「隐身→死→加 'flesh'→`vt[0x8c](2,0x200,1)`」 | `docs/evidence/e0278.md` L1381 |
| ⑤ 直调站分流 | E-0336 增补（UANIM-EV6）面② C-EV6-2（`RestoreUnit 0x6f227d92` 直调无尾站、严禁 `create_station`） | `docs/evidence/e0336.md` L385/L389 |
| ⑤ 无尾站真字节 | E3-2（深 2 `[(0x200,0,[0]),(0,4,[4])]`、首帧 `birth(0)`） | `evidence/summaries/e0336e-uanim-ev6-emu.txt` L38/L40；sha256 `90a3f6a1…caa7` |
| ⑤ SLK init 块 | E-0336 增补（UANIM-EV6）面⑤ C-EV6-5＋E4-1（hfoo/nmrl/zzzz 五 getter 真字节） | `docs/evidence/e0336.md` L409–418；emu L43–46 |
| ⑤ 并列队列先例 | E-0332 消费注记二（birth_stand_pending＝并列生命周期请求队列，非 AnimRequest 族）；`UnitAttrState::birth_stand_pending` 承载 | `e0332.md` 消费注记二；`unit_attrs/mod.rs` L673 |
| ⑤ 链级供给先例 | E-0330 G12（`set_ai_script_source` 链级供给＋`install_script_lane` 自动绑定）；运动链速度表同站供给（`assemble_prelude` 兼 `install_unit_object_db`） | `world_entry/script.rs` L187–198；`world_entry.rs` L884–888 |
| ⑤ 目标二进制 | Game.dll sha256 `e04d1716…0c3a`（摘要钉内同值） | 两摘要 E0 行 |

**REA 依赖：零**（纯消费窗；共享桥全程未触碰）。

## 查库定谳

### ④ `'Aegm'` 条件 `(4,0,1)` 与 `CAbilityExhume` `(2,0x200,1)`——**裁决不落码**

三条独立判据（任一即不落，本窗三条全中）：

1. **证据不闭合（效应体无转录）**：EV6 F2-7 只钉了两处 `vt[0x8c]` 调用站的**三实参字节**
   （`[10]` `0x6f52cf6f`＝`push 1;push 0;push 4`→`mov eax,[eax+0x8c]`；`[22]` `0x6f5b9536`＝
   `push 1;push 0x200;push 2`→`mov eax,[eax+0x8c]`）与宿主 CFG 定界（`FUN_6f52ce40`
   0x9a B／`FUN_6f5b94b0` 0x126 B）；两体自身的全函数语义（`[ebp+0xc]≠0` 条件支的判定源、
   Exhume「隐身→死→加 'flesh'」各步的键链与消息序、上游 `FUN_6f532140` 的调用语境）在库
   均无转录——EV4 只有体头窗 ≤14 ins。动画请求参数之外的**整段效应面**（含各步的动画
   请求序）无从逐位落码。
2. **产品无承载（写了即死码或需先造技能域宿主）**：全仓 grep——`'Aegm'` 只有采集域纯核
   （`harvest/possessed_mine.rs`：`PossessedGoldMineState::new_entangled`/`can_harvest_…`
   零生产调用方，E-0258 H2 面为纯核落码）；`CAbilityExhume` 零承载（无能力实例域、无
   ExhumeCorpse 施法链）；对局技能施法域 `world_runtime/spell/` 只有订单表词条
   （`entangle` 等订单 id），无这两具效应体的触发宿主。动画条件臂的消费者＝技能效应链
   本体，该本体不在产品。
3. **域路由正确（沿留原句「归对应技能域」仍成立）**：`'Aegm'` 臂域＝缠绕金矿技能效果链
   （E-0258 增补一已闭采集侧，动画侧未闭）；Exhume 臂域＝UD 腐朽技能效果链（E-0278 仅
   RTTI 级）。两域取证归属＝技能域取证窗，非本窗文件面。

**处置＝纯文档收班**：`e0336.md` 消费注记七登记 ④ 裁决不落＋沿留改述为**带触发条件沿留**
（T1＝技能域取证窗闭两效应体级转录＋条件判定源＋Exhume 消息序键链；T2＝产品技能实例域
承载落地到可挂接面）。两条件满足后方可按当轮证据出契约落码。无勘误候选（沿留原句参数
`(4,0,1)`/`(2,0x200,1)` 与 F2-7 字节钉逐参一致）。

### ⑤ 直调无尾站并行队列字段＋`TickExecCore` 直接持有 `UnitInitTable`——**可落（落码接线）**

**证据闭合**：EV6 面② C-EV6-2（直调站分流语义＋`RestoreUnit` 站址）＋E3-2 真字节
（深 2／首帧 birth(0)）＋面⑤ C-EV6-5（SLK 五列链＋miss 语义）＋E-0332 消费注记二
（并列队列先例）。**产品缺口实况（逐面核实）**：

- `UnitAttrState` 只有包装路径 `birth_stand_pending`；**直调无尾站并行队列字段不存在**——
  `UnitAnimHost::mark_direct_birth_stand(_for_type)` 全仓零生产调用方（唯一调用方＝
  `battle_unit_anim_e0336d` 测试），即 `RestoreUnit` 造出的单位在生产车道**完全没有**
  出生→站立链（约等于把引擎 E3-2 组 B 行为落成了「零请求」，与沿留⑤要接的语义相反面）。
- `TickExecCore` **不持有** `UnitInitTable`：`set_init_table`/`register_unit_type`/
  `mark_creation_station_from_init_table` 亦零生产调用方；生产 `mark_creation_station`
  登记缺省零载荷——C-EV6-5「退役缺省零」只落在单测级，生产车道实际仍跑零 init 块。
- 消费通道在场：`UnitAnimHost::take_requests(&mut UnitAttrState)` 每呈现帧被
  `UnitPoseLayer::step`（`render/world_scene/pose.rs`）调用（`game_client` headless/windowed
  两 bin 均已接线 `driver.chain_mut().unit_attrs_mut()`），取用口现成——补登记侧与消费侧
  即通。

**落码面**（`unit_anim/**` 与 `unit_attrs/**`、`tick_exec.rs`、`units.rs`、`q5_q6.rs`、
`world_entry{,.rs,/script.rs}` 均无他窗在途；R207 已收口 tick_exec 树）：

### 证据契约（写码前定稿）

| # | 契约 | 锚 |
|---|---|---|
| C-AS-1 | `UnitAttrState` 增设 `direct_birth_stand_pending: BTreeMap<i32, UnitBirthStandPending>` 并行队列（载荷与包装队列同形＝`UnitBirthInit` 包装；句柄升序、取走即清、同句柄重登记覆盖——镜像 `birth_stand_pending` 三语义） | R199 沿留⑤＋E-0332 消费注记二（并列队列）＋EV6 C-EV6-2 |
| C-AS-2 | `RestoreUnit` 臂（`0x6f227d20@0x6f227d92` 直调无尾站）登记进直调队列（`TickExecCore::mark_direct_birth_station(h)`）；**绝不**触碰 `birth_stand_pending`/`create_station` | EV6 面② C-EV6-2 |
| C-AS-3 | `UnitAnimHost::take_requests` 消费直调队列：已挂接未施加→`request_birth_stand(&media, true)`（保持深 2、首帧 `birth(0)`＝E3-2）；媒体缺席→`birth_stand_dropped`；未挂接→`direct_birth_stand_deferred` 暂存至首次挂接 | EV6 面②/④＋E3-2 |
| C-AS-4 | `TickExecCore` 直接持有 `Option<UnitInitTable>`（`install_unit_init_table` 幂等覆盖＋`unit_init_table()` 只读视图——宿主供给面，先例 `install_hero_misc`） | EV6 面⑤ C-EV6-5＋消费注记五沿留⑤ |
| C-AS-5 | `mark_creation_station` 登记载荷自 SLK 类型表按单位型别填充（hfoo/nmrl 真值＝E4 真字节；未命中 `'zzzz'`→`0`/`0.0f`＝F5-3；**表未安装→缺省零**＝现状保守形不回退）——包装路径 5 站全量生效（`CreateUnit`/`AtLoc`/ByName×2/`PlaceRandomUnit`/BlightedGoldmine 同走此单点） | EV6 面⑤ C-EV6-5＋面② F2-1 |
| C-AS-6 | 链级供给：`WorldEntryChain::install_unit_init_table`（链级字段＋车道在场即刻绑定）＋`install_script_lane` 自动绑定（车道重装不丢——`set_ai_script_source` G12 同形）＋供给站=`assemble_prelude`（与运动链速度表同站、不新增供给阶段；`UnitInitTable::from_objdb` 标准带；会话 `.w3u` 覆写按 init_slk 契约留上层显式录入） | world_entry 模块头接缝先例＋C-EV6-5 |
| C-AS-7 | 直调队列载荷同 C-AS-5 口径（已装表按型别填真值，缺表/未命中退缺省零） | C-EV6-2＋C-EV6-5 |

### 验收输入/预期（新套件 `battle_unit_anim_e0336e`；期望全出自在库摘要与 E4 真字节，不取自实现输出）

- V0 摘要身份：两份 EV6 摘要 LF 归一 sha256 双钉＋Game.dll sha256（同 e0336d T0 口径）。
- V1（C-AS-1/2）：`RestoreUnit` 全流（`InitGameCache`→`StoreUnit`→`RestoreUnit`，配方同
  `battle_unit_anim_e0336d::c_ev6_2`）→ `restored≠0`；`birth_stand_pending` 不含；
  `direct_birth_stand_pending` 恰含；`take_direct_birth_stand_pending()` 取走即清。
- V2（C-AS-3）：直调登记→宿主未挂接先暂存（零施加）；`sync` 挂接后 `take_requests` 施加
  ——`take_slot_calls()==[(8C,0,0,0),(90,4,0,0),(8C,0,0x200,1),(90,4,0,1)]`（无尾站）；
  `advance(0)` 首帧 `seq()==Some(0)`（birth(0)＝E3-2）；媒体缺席单位→`birth_stand_dropped`
  计数。
- V3（C-AS-4/5）：合成 SLK 三带（hfoo/nmrl 行值＝E4 真字节：hfoo `movetp=0x1 walk=270.0
  run=270.0 scaleBull=1 spd=270.0`；nmrl `0x20/200.0/340.0/0/270.0`）构造
  `UnitInitTable::from_bands` → `install_unit_init_table` → `CreateUnitByName("footman"→hfoo)`
  登记载荷逐位等于表值；`CreateUnit` 直参 `'nmrl'` 同验；表未装→缺省零（现状守恒）；
  `'zzzz'` 型→缺省零（F5-3）。
- V4（C-AS-7）：装表后 `RestoreUnit` 全流→直调载荷逐位等于存编型别表值。
- V5（C-AS-6）：Booty Bay 会话链（语料缺席 skip-with-reason）——链无车道：
  `install_unit_init_table` 后链级读面 Some、`script_lane_installed()==false`（防御面零 panic）；
  极小程序编译（`compile_unit` 两函数）装车道→自动绑定（`script_exec_mut().core.unit_init_table()`
  Some）；重装车道后仍在（链级供给不随旧域重置丢失）。
- V6（真语料，SKIP_ENV-able）：`UnitInitTable::from_objdb(真 UnitObjDb)` →
  `CreateUnit('hfoo')` 登记载荷＝E4 真语料期望（`movetp=0x1`、walk/run>0、K5 门真）；
  `'zzzz'`→全零。

## 实现范围

- 修改：`crates/war3/src/world_runtime/unit_attrs/mod.rs`（C-AS-1：`direct_birth_stand_pending` 并行队列字段＋mark/take 访问器）
- 修改：`crates/war3/src/script_runtime/tick_exec.rs`（C-AS-4：`unit_init_table: Option<UnitInitTable>` 字段＋`new()` 初值）
- 修改：`crates/war3/src/script_runtime/tick_exec/access.rs`（C-AS-4：`install_unit_init_table`/`unit_init_table()`）
- 修改：`crates/war3/src/script_runtime/tick_exec/native/units.rs`（C-AS-5：`mark_creation_station` 载荷 SLK 真值填充；C-AS-2：新 `mark_direct_birth_station`）
- 修改：`crates/war3/src/script_runtime/unit_attrs_natives/q5_q6.rs`（C-AS-2：`RestoreUnit` 臂接入直调队列）
- 修改：`crates/war3/src/world_runtime/unit_anim/present.rs`（C-AS-3：`take_requests` 消费直调队列三路判定＋模块头注记）
- 修改：`crates/war3/src/world_entry.rs`（C-AS-6：`unit_init_table_supply` 链级字段＋`install_unit_init_table`/`unit_init_table()`＋`assemble_prelude` 同站供给）
- 修改：`crates/war3/src/world_entry/script.rs`（C-AS-6：ctor 初值＋`install_script_lane` 自动绑定）
- 新增：`crates/war3/tests/battle_unit_anim_e0336e.rs`（8 测：摘要钉／直调队列登记／宿主无尾站消费／表持有＋SLK 真值填充／直调载荷真值／链级供给＋车道自绑／真语料／队列字段存在性）
- 账目：`docs/evidence/e0336.md` 消费注记七（BLOBFILE 自 HEAD 纯 LF）；`docs/EVIDENCE.md` E-0336 行开发列 token（工作树干净直改，CR 394 守恒）；`docs/TRACKS.md` TR-BATTLE 链头 R209 段（直改，CR 262 守恒）；`.zcode/plans/battle-parity-ledger.md` R209 节（BLOBFILE 自 HEAD 纯 LF）；本任务记录。

## 未决项

1. **件④带触发条件沿留（改述登记于 e0336.md 消费注记七）**：T1＝技能域取证窗闭 `FUN_6f52ce40`/`FUN_6f5b94b0` 两效应体级转录＋`[ebp+0xc]` 条件判定源＋Exhume「隐身→死→加 'flesh'」消息序键链＋上游 `FUN_6f532140` 语境；T2＝产品技能实例域承载落地到可挂接面。两条件满足后按当轮证据出契约落码。
2. **生产供给接线时刻（零行为缺口的登记面）**：`assemble_prelude` 供给已接线（本窗），但 `game_client` main 的 `assemble_prelude` 调用站在脚本车道安装之前——链级字段＋`install_script_lane` 自动绑定已覆盖该站序；`.w3u` 单图覆写对五列的合并按 init_slk 模块头契约维持显式录入（`UnitInitTable::insert`），归属窗顺手消化。
3. **消费通道的呈现侧验证域**：`UnitPoseLayer::step` 全链 e2e（真 GPU 帧内 birth(0) 首帧呈现）属渲染运行期，归他机配方（与 E-0332 未决 4 同域登记）。
4. 直调队列与包装队列在**同句柄先直调后包装重创建**的覆写序（引擎语义＝两独立创建事件，产品按队列分立承载——无证据面冲突，登记备查）。

## 验证结果

- **对局台账轮号**：开窗 `HEAD=1b9a9202`（末节 R206），班中 `2d851152`（菜单线他轨）与 `821af5c1`（UNIT-CREATE-W＝**R207**，e0336.md 消费注记六）先落；本窗按任务书示号实取 **R209**（提交前重读台账末节核定）。R207 已落消费注记六，本窗沿留④⑤注记＝消费注记七。
- **新套件**：`cargo test --workspace --test battle_unit_anim_e0336e` → **8 passed; 0 failed; 0 ignored**（两跑同数；0 SKIP_ENV——`c_as_6_chain_supply_and_lane_autobind` 真开 Booty Bay 会话＋`real_objdb_init_table_fills_creation_station` 真 `UnitObjDb` 语料实跑）。日志 `.local/unit-attr-aegm-w-20261209/test_e0336e.log`。
- **同域回归 16 套件全绿（合计 181/181）**：`battle_unit_anim_e0336d` 8、`battle_unit_anim_e0336b` 16、`battle_unit_anim_e0336c` 8、`battle_unit_anim_events_e0336` 24、`battle_unit_anim_e0332` 19、`battle_unit_anim_integrate_e0332` 12、`battle_unit_attrs_e0318` 7、`motion_wire_e0250` 6、`world_entry_script_e0231` 8、`world_entry_e0231` 10、`world_entry_fxhost_e0231_e0313` 27、`battle_hero_misc_e0308` 5、`battle_blight_goldmine_e0253_e0278` 3、`melee_world_units_e0253` 3、`melee_e0278` 10、`jass_rng_core_e0253` 15。前三件首轮 EXIT=101＝LNK1104 链接失败（多窗构建风暴），循环重试收敛后全绿（日志 `test_domain1.log`/`test_retry.log`/`test_domain2.log`）。
- **`cargo check -p war3 --all-targets`**：EXIT=0，0 error（触及面零新告警；库内既有 28 条 non_upper_case_globals 等与本窗无关）。
- **rustfmt**：触及九件（八源件＋新套件）`rustfmt --edition 2021 --check` 全过（三件首轮 FAIL 已当场 format 后复验 OK；diff 复核＝rustfmt 零触碰他窗/既有行）。
- **`cargo test --workspace --test evidence_index_format`**：**5 passed; 0 failed**（对本窗 EVIDENCE.md 增量实跑）。日志 `test_index.log`。
- **全量未跑（多窗口令 2026-12-05）**。
