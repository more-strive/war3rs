# DOTA-KILLSETTLE-W 任务记录（2026-12-17）

## 目标

docs/DOTA_STATUS.md §5「击杀/死亡/结算」面世界态链核验落码：消费 E-0318 增补
BATTLE-DEADARM-EV R444／BATTLE-DEADTAILS-EV R447 闭合证据，解除首攻窗与出兵窗
曾撞的 IsUnitType DEAD 臂／GetKillingUnit 匹配臂两个 NativeUnsupported 拒点，
落 headless 世界态断言套件（严格语料门），翻面既有套件拒因现状钉。纯消费零 REA
job，零 War3.exe 启动/attach，零运行期探针，零视觉判读。

## 证据 ID

- **E-0318 增补 BATTLE-DEADARM-EV（R444，d62237cf）**：IsUnitType case1 DEAD 臂
  全闭（跳表 0x6f1e8e14 case1→vt+0x13c 尾跳，CUnit vt 0x6fa4a704+0x13c=叶体
  0x6f671fc0＝`[unit+0x5c]>>8&1` bit0x100）＋GetKillingUnit 0x6f1e2dc0 86B 全链
  （键门双桶 {0x80214,0x80235}→killer 解析体双形→共享解析→wrap）；写码窗消费
  契约（解除面）在档。
- **E-0318 增补二 BATTLE-DEADVT-EV（R445，f1882164）**：CUnit 无 RTTI 派生类覆写
  分叉——`flags_5c>>8&1` 对全部单位对象有效。
- **E-0318 增补三 BATTLE-DEADTAILS-EV（R447，6c823b5b）**：GetKillingUnit 链尾
  wrap 0x6f2651d0／SEH 解析 0x6f1d0a10 体级；消费语义收口＝产品 harness 不复刻
  引擎句柄池，消费面=返 killer 的 harness 句柄（发射侧供给）。
- **E-0247（死亡处理器写侧）**：`+0x5c|=0x100|0x20`（⑥旗标步）＋0x200 腐化就绪
  位——DEAD 读侧对合的写面值。
- **E-0263/E-0269/E-0264**：死亡三键发射契约（0x80214→0x80235→0x80259 引擎序）、
  GetKillingUnit/GetDyingUnit 键门臂级、死亡处理器赏金门面（消费底座）。

## 资源/REA 依赖

- 语料：testdata/WarcraftIIIFrozenThrone（Game.dll+四 MPQ）＋ DotA v6.83d.w3x
  （sha256 f7bbaad8…140c，DOTA_STATUS §8 登记值）——严格语料门（缺任一即 skip；
  `WAR3_REQUIRE_DOTA_CORPUS=1` 缺任一必须失败）。
- 地图脚本 `scripts\war3map.j`（原版文件解析数据）：GetKillingUnit 198 站/46 函数、
  IC1 死亡闸 L4484、UP1 击杀计分臂 L12565、OPO 结算读入 L13231–13233、DG 死亡
  触发器装配块 L93496–93500（main 内联副本）。
- **零 REA job**（消费窗纪律）；零桥探针零运行期通道。

## 实现范围

1. **IsUnitType case1 DEAD 落码**（`tick_exec/native/units/call.rs`）：case1＝
   `rec.flags_5c >> 8 & 1`（R444 叶体契约）；结构化拒维持面从
   「case 1/5..8/0xb..0xd/0x15..0x18」收窄为「case 5..8/0xb..0xd/0x15..0x18」；
   注记补 R444/R445 出处。
2. **GetKillingUnit 匹配臂落码**（`tick_exec/native/event_context.rs`）：键门
   {0x80214,0x80235}→读死亡 fire 窗口击杀源槽 `ctx_event_killer`；无 killer/
   无效 killer/非死亡键/无 fire 窗→0（非拒）；R444/R447 注记。
3. **击杀源槽承载**（`tick_exec.rs`＋`tick_exec/state.rs`＋`tick_exec/events.rs`）：
   TickExecCore 新字段 `ctx_event_killer: Option<i32>`；`emit_unit_death` fire
   窗口置值/收口清（与 ctx_event_key/ctx_event_source 同窗同置同清）；宿主/测试
   显式注入面 `set_event_ctx_killer(Option<i32>)`；`clear_event_ctx` 收口清同列。
4. **新套件 `tests/dota_killsettle_e0318.rs`＋`tests/dota_killsettle/`**（4 测，
   严格语料门）：
   - `dota_killsettle_script_death_consumers_match_script`：IC1/UP1/OPO/DG 四块
     逐行钉值＋GetKillingUnit 198 站/46 函数（jass_corpus 机械计数）。
   - `dota_killsettle_is_unit_type_dead_world_state`：活性→0；死亡处理器写面值
     `0x100|0x20|0x200`→1；位选择性（仅 0x200/0x20→0、仅 0x100→1）；null 句柄→0。
   - `dota_killsettle_killing_unit_read_side_contract`：合成 fire 窗读侧契约
     （双桶键+killer→killer；None→0；Some(0)→0；0x80212→0；清窗→0；
     GetDyingUnit 同窗沿源槽）。
   - `dota_killsettle_death_emission_window_settles_without_rejects`：真实发射窗
     killer=Some/None 两形——三键序与在册分发钉值（202/45）＋发射窗零结构化拒。
5. **既有套件翻面**：
   - `dota_firstattack_e0328.rs`：死亡发射窗拒因现状钉（GetKillingUnit/IsUnitType
     两拒因）→空集翻面；模块头「死亡处理器拒点」段改写为已解除。
   - `dota_lane_spawn_e0328.rs`：现状钉测试
     `dota_lane_spawner_explicit_run_rejects_at_isunittype` 删除（拒点已解除，
     其「SPO 完成码==1」面由验收位覆盖）；30 兵验收位
     `dota_lane_spawner_wave_explicit_run_world_state` 去 `#[ignore]`；模块头
     三处现状钉注记改写为已解除。

## 验证结果（实际输出）

- `cargo check -p war3` EXIT=0 零错误。
- 定向套件（`cargo test -p war3 --test <套件>`）：
  - `dota_killsettle_e0318`：**4 passed; 0 failed; 0 ignored**。
  - `dota_firstattack_e0328`：**5 passed; 0 failed; 1 ignored**（忽略位=订单下发
    面 Y-③ 验收位，非本刀面）；拒因现状钉翻面后
    `dota_first_attack_callbacks_fire_script_triggers` 绿（CALLBACK rejects []）。
  - `dota_lane_spawn_e0328`：**3 passed; 0 failed; 0 ignored**——30 兵验收位
    翻面后即绿（SPO 完成码==1，`Ok(VmExit { code: 1, ... dispatched: 19364 })`）。
  - 同域回归 `dota_castshop_e0328`：**5 passed; 0 failed; 1 ignored**（忽略位=
    该套件既有验收位，非本刀面）；`dota_neutral_spawn_e0330`：**3 passed;
    0 failed; 0 ignored**。
- rustfmt --edition 2021 触及 10 件 CLEAN（--check 复跑零 DIRTY）。
- **全量未跑（多窗口令）**；`cargo check -p war3 --all-targets` 的 test 目标有
  **在库破面**（`menu_lan_ingame_e0325.rs:280` 7 参调用 vs `start_host` 8 参签名
  ——716b1e28〔12-15 menu 线 R397〕起，菜单域在库面，非本窗引入，不代修）；
  本窗验证口径＝任务书指定 `cargo check -p war3`＋定向套件。

## 未决项（沿留移交）

1. **击杀结算脚本值面**：UP1 计分数组 `C[]`、OPO 赏金/资源链（`O0O`/`UT1` 玩家
   资源写方）的世界态效果依赖脚本变量读出面与更深 handler 走查——本刀断言发射
   窗零拒与读侧契约，脚本值面归后续结算域窗。
2. **世界态死亡旗标写方接线**：产品死亡处理器⑥步作用于执行链显式输入域
   `AttackTargetFace`，承伤管线→世界态 `UnitRecord.flags_5c` 的死亡旗标同步未
   建模（本套件 DEAD 旗用 `set_unit_flags_5c` 直注＝测试/宿主面）。
3. **tag 体高位路径运行期真值谱**（R444 沿留③，归他机）原样。
4. **killer=None 全窗脚本行为**：OPO 脚本级回退（L13271/L13325 `AB1=I6O`）下
   deeper 分支（`UN1`/`US1` 经验共享等）的值面未逐——发射窗零拒已实测，值面归
   结算域窗。
5. **`cargo check --all-targets` 在库破面**（menu_lan_ingame_e0325.rs）归菜单域
   窗/验证窗处置。

## 账目

- 产品 5 件：`tick_exec.rs`（字段）/`tick_exec/state.rs`（注入面+收口清）/
  `tick_exec/events.rs`（发射窗置清）/`tick_exec/native/event_context.rs`
  （GetKillingUnit 落码）/`tick_exec/native/units/call.rs`（IsUnitType case1）。
- 测试 7 件：新套件根＋`dota_killsettle/{mod,pins}.rs`＋翻面两件
  （firstattack/lane_spawn）。
- 文档：本任务记录＋battle 台账 R449 节＋docs/tracks/tr-battle.md（前沿行 R449
  置顶）＋docs/DOTA_STATUS.md（§5 两行＋§8 追加记录）＋docs/evidence/e0318.md
  （消费注记）。
- EVIDENCE.md/TRACKS.md 索引 token 零触碰（归收班窗）。
