# REMAIN7-W 任务记录（2026-12-04，对局线 TR-BATTLE；台账轮 R94）

- **窗口身份**：纯消费写码窗（零 REA job、零新 E-ID、零 `War3.exe` 启动/attach）
- **接管声明（2026-12-04 17:20 起）**：用户令 ZCode 窗口接管本刀收尾（当时 WorkBuddy 会话卡在全量门步骤）。接管窗先在盘面完成 rustfmt 17 处与轮号统一（**R94**；R93 属 FMODEV 取证班——证据档消费注记、EVIDENCE 两行、两份测试件共十余处误记 R93），随后 WorkBuddy 会话按用户指示以窗口范围验收自行提交 `577570de`，接管窗转为独立复核，见文末「接管窗独立复核」。
- **开工基线**：`HEAD = ae048c238dc8a2e5b3467342a8568e7c32c5e84d`；`python -I scripts/window_stage.py sentinel --fix` → `SENTINEL: clean (index == HEAD tree)`
- **目标二进制实测 sha256**（与 E-0328 增补二 / E-0314 增补一基线逐位吻合）：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe`：`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
  - `testdata/WarcraftIIIFrozenThrone/Storm.dll`：`f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb`
- **工作树在途（他窗，不碰）**：`crates/war3/src/render/model3d.rs`＋`crates/war3/src/render/model3d/`（渲染模型重构窗）、`docs/ARCHITECTURE.md`、`docs/CODE_AUDIT.md`、`.zcode/plans/model3d-modules-20261204.md`

## 目标

消费 7dc9ab13 登记的 **E-0328 增补二 M6–M7** 与 **E-0314 增补一 T6**，实现剩余 7 个非物品 native（`GetAttacker`／`GetRescuer`／`GetConstructedStructure`／`ForceEnumAllies`／`ForceEnumEnemies`／`SetWaterBaseColor`／`SetWaterDeforms`），并把它们在共享覆盖审计（`native_coverage_audit_e0211.rs`）中的分类从 `TableUnsupported`/无臂改为有臂。

## 证据依赖

| 依据 | 位置 | 取用内容 |
|---|---|---|
| E-0328 增补二 Q1／**M6** | `docs/evidence/e0328.md:339-393` | 三名入口 VA、前置门（槽 4）、事件键集、匹配臂读源（`+0x38/+0x3c`、`+0x2c/+0x30`）、哨兵 `(a&b)==-1`、失效句柄返 0、`GetConstructedStructure` 无槽 4 门且尾跳 `GetTriggerUnit` |
| E-0328 增补二 Q1「发射站写偏移互证」 | `docs/evidence/e0328.md:355-358` | 单位级 `0x6f65dbb0`/`0x6f65ed20` 写触发单位 `+0x20/+0x24`、交互方 `+0x2c/+0x30`；玩家级 `0x6f242980`/`0x6f2439c0` 写玩家 `+0x20/+0x24`、触发单位 `+0x2c/+0x30`、交互方 `+0x38/+0x3c`；建造完成 `0x6f242c80`/`0x6f65df00` 建筑单位为触发单位 |
| E-0328 增补二 Q2／**M7** | `docs/evidence/e0328.md:363-393` | 外壳三步早退；`0x6f211290` 槽 `0..11` 升序、`PLAYER_SLOT_STATE_EMPTY` 门、filter 先于联盟判定、槽 8 压/弹、`IsPlayerAlly(cand, whichPlayer)` 单向、`[force+0x24]` 掩码与 `[force+0x40]` 计数 |
| E-0314 增补一 Q3／**T6** | `docs/evidence/e0314.md:119-151` | `[CTerrain+0x324]` 默认 `0xFFFFFFFF`、无钳位 `&0xFF` 打包式、`[CTerrain+0x73c]` 原样 u32 与默认 0、下游门 `FUN_6f72f790@0x6f72f7cb` 与色调读点 `FUN_6f72f6e0@0x6f72f71b` |
| 真字节/静态摘要 | `evidence/summaries/e0328-e0314-remain7-{emu,static}.txt` | Q1-A1..A11/R1..R7/C1..C7（25）、Q2 15 组、Q3-COL/DEF/GATE 19 组；摘要文件 sha256 双锚入测试 |
| 引用不重证 | E-0245（Force 容器＋联盟域）、E-0269 补记七/八/九、E-0327（ctx 槽 8／`ForceEnumPlayersCounted`）、E-0300 增补十二（水体色调调制与门控） | 不新取证，按既有单源消费 |

## 证据契约（写码前先行）

### M6 事件读取三名

- **载荷承载**：事件数据对象 `evtData` 的两个 CAgentPtr 对，落产品域为
  `TickExecCore` 两字段（`AgentPtrPair{lo,hi}`）：
  - `ctx_event_pair_2c` ← `[evt+0x2c]`(lo)／`[evt+0x30]`(hi)
  - `ctx_event_pair_38` ← `[evt+0x38]`(lo)／`[evt+0x3c]`(hi)
  - 判空＝引擎 `(lo & hi) == -1`（`(-1,-1)` 哨兵）；`GetClickedButton`/`GetResearched` 读 `+0x2c` 低位字＝同一字段（单一真相，不另立副本）。
- **`GetAttacker`**：`ctx_event_key` 缺席（＝槽 4 空/事件注册对象无效）→ `0`；键 `0x80212` → 取 `pair_38`、键 `0x8023e` → 取 `pair_2c`；其余键 → `0`。取到的对若哨兵/未登记/单位已销毁（`[agl+0x20]!=0` ≈ `UnitRecord.removed`）→ `0`，否则返该单位句柄。
- **`GetRescuer`**：同上，键集 `{0x80213 → pair_38, 0x8023f → pair_2c}`。
- **`GetConstructedStructure`**：**无**槽 4 门；`ctx_event_key ∈ {0x8021c, 0x80241}` → 返 `ctx_event_source`（＝`GetTriggerUnit` 同读源，槽 0 栈顶；空栈→`0`）；其余→`0`；不做二次活性复核。
- **发射端**（产品 data-flow 侧闭环，落 `tick_exec/events.rs`）：
  - 攻击键序 `0x80212`（玩家级）→ `0x8023e`（单位级）；救援键序 `0x80213` → `0x8023f`；
  - 玩家级窗口载荷：`source=被攻击者/被救者`（触发单位＝`+0x20/+0x24`）、`pair_2c=同触发单位`、`pair_38=攻击者/救援者`；
  - 单位级窗口载荷：`source=被攻击者/被救者`、`pair_2c=攻击者/救援者`、`pair_38=None`（≈零初始化对，解析必 0）；
  - 建造完成键序 `0x8021c` → `0x80241`：`source=建筑单位`、无交互方对。
- **验收输入/预期**（桥级 `try_call`，逐条对应真字节 tag）：
  - `Q1-A1` 空上下文 → `0`；`Q1-A2` 无效事件注册（键缺席）→ `0`；`Q1-A3/A4` 键不匹（`0x80213`/`0x8021c`）→ `0`；
  - `Q1-A5` `0x80212` 读 `+0x38` → 攻击者句柄；`Q1-A6` `0x8023e` 读 `+0x2c` → 攻击者句柄；
  - `Q1-A7` 玩家级哨兵 `(-1,-1)` → `0`；`Q1-A8` 单位级哨兵 → `0`；
  - `Q1-A9/A10` 载荷指向已销毁单位 → `0`；`Q1-A11` 载荷指向未登记单位 → `0`；
  - `Q1-R1..R7` 同构；`Q1-C1` 槽 0 空 → `0`；`Q1-C2/C3` 键 `0x8021a/0x8021b` → `0`；`Q1-C4` `0x8021c` 无槽 4 门 → 建筑句柄；`Q1-C5` `0x80241` 取栈顶（LIFO）；`Q1-C6` 空栈 → `0`；`Q1-C7` 栈顶为 0 → `0`。

### M7 枚举包装两名

- 无效 `whichForce`（句柄不在 force 表）或无效 `whichPlayer`（非 `PLAYER_HANDLE_BASE+0..15`）→ **直接早退**：掩码不变、计数不变、零 filter 调用。
- 有效：清 `force.mask`／计数 → 槽 `cand = 0..11` 升序（**不含 12..15**）：
  - 槽状态 `[cand+0x270] == 0`（`EMPTY`）→ 跳过（不压槽 8、不判联盟）；
  - 先压 ctx 槽 8＝`GetFilterPlayer`（候选玩家句柄），filter 为 null 视为恒真、求值后**弹槽 8（恢复原值）**；
  - 再判 `IsPlayerAlly(cand, whichPlayer)`＝`alliance_mask(cand,0) & (1 << (ref_slot & 31))`（**单向**：候选者对参考玩家的 `ALLIANCE_PASSIVE`）；
  - Allies 需真、Enemies 需假；均真 → `mask |= 1 << cand`、计数 +1。
- 非空 filter：`boolexpr vt+0x78` 求值体未取（E-0211 P② 沿留）→ 结构化拒（不执行、零副作用）。
- **验收输入/预期**（真字节 tag 对照）：
  - `Q2-Allies-P0-nullflt`：P0 视 `{0,1,3,12}` 为盟、P2 单向视 `{0,2}`、P3 仅 `{3,12}`、P4 EMPTY、P5 LEFT、P6 无自位 → `Allies(P0)=0x0007`、`Enemies(P0)=0x0068`、`Allies(P6)=0x0000`、`Enemies(P6)=0x006f`、`Allies(P12)=0x0009`、`Enemies(P12)=0x0066`；
  - `Q2-Allies-null-player`／`Q2-Enemies-null-player`／`Q2-Allies-null-force`／`Q2-Enemies-null-force`：掩码与计数原样（不清理）；
  - 嵌套恢复：调用前槽 8 有值 → 调用后原值复原。

### T6 水面两名

- 地形域两字段：`TerrainGrid.water_base_color: u32`（默认 `0xFFFF_FFFF`）、`TerrainGrid.water_deforms: u32`（默认 `0`）。
- `SetWaterBaseColor(r,g,b,a)` 无钳位打包 `((a & 0xFF) << 24) | ((r & 0xFF) << 16) | ((g & 0xFF) << 8) | (b & 0xFF)`；`SetWaterDeforms(v)` 原样写 32 位（布尔语义 `!= 0`）。
- 读点：水面色调调制 `modulate_water_colors(.., global_tint = water_base_color, ..)`；形变门 `FUN_6f72f790@0x6f72f7cb`＝`water_deforms != 0 && 活跃形变数 != 0` 时逐水顶点叠加角点形变高度（`0x6f7231a0`→`/ (W+1)`→角点采样）。
- **验收输入/预期**：
  - `Q3-COL-*`：`(255,255,255,255)`→`0xffffffff`；`(18,52,86,120)`→`0x78123456`；`(256,257,513,258)`→`0x02000101`；`(-1,-2,-3,-4)`→`0xfcfffefd`；`(256,512,768,1024)`→`0x00000000`；`(287454020,-128,300,2147483819)`→`0xab44802c`（**证明非饱和钳位**）；
  - `Q3-DEF-*`：`0/1/42/-1/0x100` 原样落槽；
  - `Q3-GATE-*`：flag=0 → 水面 Z 不叠形变（采样次数 0）；flag=1/42 且活跃形变存在 → 逐顶点叠加（采样次数＝顶点数）；flag≠0 但活跃形变数=0 → 采样次数 0、Z 不变；
  - 默认值：新建地形 `water_base_color == 0xffffffff`、`water_deforms == 0`。

## 实现范围

- `crates/war3/src/script_runtime/tick_exec.rs`：`TickExecCore` 增 `ctx_event_pair_2c`/`ctx_event_pair_38`（`+0x2c` 低位字替换原 `ctx_event_field2c`，保持 `GetClickedButton`/`GetResearched` 读面不变）。
- `crates/war3/src/script_runtime/tick_exec/records.rs`：`AgentPtrPair`（`lo`/`hi`/`is_null`/`self_pair`）。
- `crates/war3/src/script_runtime/tick_exec/state.rs`：对读/写面（`event_ctx_agent_2c/38`、`set_event_ctx_agent_*`）。
- `crates/war3/src/script_runtime/tick_exec/events.rs`：攻击/救援/建造完成三族发射端（`emit_unit_interaction`／`emit_unit_construct_finish`）。
- `crates/war3/src/script_runtime/misc_ui_flow_natives/world_aux.rs`：M6 三名＋M7 两名实现（撤 `forces`/`event` 结构化拒常量）。
- `crates/war3/src/world_runtime/terrain_widget/{terrain_tile,water,mod}.rs`、`deform.rs`：T6 字段、打包式、形变角点采样与水面绘制合成读点。
- `crates/war3/src/script_runtime/terrain_widget_natives.rs`：T6 两臂。
- 测试：`battle_misc_ui_flow_e0328_bridge.rs`（M6/M7）、`battle_terrain_widget_e0314.rs`＋`terrain_widget_e0314/`（T6）、`native_coverage_audit_e0211.rs`（本域断言）。

## 明确不碰

- 物品 native（独立窗）、渲染模型重构、客户端入口、`native_table.rs`（Q4 终裁：表全对）。
- `ForceEnumPlayers`（`collections.rs` 0..16 读法，属 E-0245/E-0327 面）——本窗仅登记观察，不改。
- 本机 `War3.exe` 启动/attach；任何视觉模型/OCR/截图推断。

## 未决项（承 E-0328 增补二／E-0314 增补一，登记不改证据）

- `U-M11-A`：原版匹配臂不判槽 5 空；产品判空返 `0`（安全）。
- `U-W1`：水面像素着色与顶点网格实际渲染面；本窗只到写站、默认值、下游读点数据面。
- `U-W2`（本窗新登，非阻塞）：`FUN_6f727660(deform, col, row)` 体未逐字节——产品按「逐活条目网格按 rect 取值累加」实现；单条目与证据一致，多条目叠加口径待补证。

## 实现落点（逐文件）

| 文件 | 变更 |
|---|---|
| `crates/war3/src/script_runtime/tick_exec/records.rs` | 新增 `AgentPtrPair{lo,hi}`（`new`/`self_pair`/`is_null`＝`(lo & hi) == -1`） |
| `crates/war3/src/script_runtime/tick_exec.rs` | `TickExecCore` 增 `ctx_event_agent_2c`/`ctx_event_agent_38`（`Option<AgentPtrPair>`）＋`Default` 两 `None`；`pub use` 扩 `AgentPtrPair` 与事件族报告/常量 |
| `crates/war3/src/script_runtime/tick_exec/state.rs` | 读写面 `event_ctx_agent_2c/38`、`set_event_ctx_agent_2c/38`、`clear_event_ctx`、`clear_event_ctx_agent_pairs`、`clear_event_ctx_agent_38`；`event_ctx_field2c` 改「对低字优先」（单字面同源） |
| `crates/war3/src/script_runtime/tick_exec/events.rs` | 键常量 `0x80212/0x8023e/0x80213/0x8023f/0x8021c/0x80241`；`UnitInteractionKind`；`PayloadKeyReport`/`InteractionEmissionReport`/`ConstructEmissionReport`；`emit_unit_interaction`、`emit_unit_construct_finish` |
| `crates/war3/src/script_runtime/misc_ui_flow_natives/world_aux.rs` | M6 三臂（`event_unit_read`/`resolve_event_unit`）＋M7 两臂（`force_enum`/`force_filter_pass`）；撤两条「实现体未取证」常量 |
| `crates/war3/src/world_runtime/terrain_widget/terrain_tile.rs` | `water_base_color`/`water_deforms` 两字段＋`WATER_*_DEFAULT`＋`pack_water_base_color`＋`set_water_base_color`/`set_water_deforms`/`water_deforms_enabled`/`corner_cell` |
| `crates/war3/src/world_runtime/terrain_widget/deform.rs` | `corner_height(col,row)`（`FUN_6f727660` 取样面）＋`height_at(terrain,x,y)` |
| `crates/war3/src/render/terrain_water_geom/submit.rs` | `WaterDeformGate`、`update_water_frame_gated`、`draw_water_block_layer_gated`（旧名委派）；`WaterFrameUpdate.deform_samples`、`WaterDrawEmission.deform_samples` |
| `crates/war3/src/render/terrain_water_geom.rs` | `pub use` 扩五项 |
| `crates/war3/src/script_runtime/terrain_widget_natives.rs` | T6 两臂（`SetWaterBaseColor`/`SetWaterDeforms`） |
| `crates/war3/tests/battle_misc_ui_flow_e0328_bridge.rs` | 新增 `m6_event_read_three_natives_q1_vectors`、`m7_force_enum_allies_enemies_q2_vectors`；`table_unsupported_set` 改「入口 VA 一致＋无效参零副作用」；`empty_args_classification` 改 146/0 |
| `crates/war3/tests/battle_event_payload_e0328.rs` | 新文件：JASS 触发注册→发射端→动作内读回 e2e（2 测） |
| `crates/war3/tests/battle_terrain_widget_e0314.rs` | 新增 `t6_water_base_color_and_deforms_gate` |
| `crates/war3/tests/native_coverage_audit_e0211.rs` | 地形族 12/14→14/14；E-0328 141/5→146/0（`UNSUPPORTED_E0328` 置空） |
| `docs/evidence/e0328.md` / `docs/evidence/e0314.md` | 消费注记（R94）＋M7 循环界「0..12→0..11」勘注 |
| `docs/EVIDENCE.md` | E-0314／E-0328 两行状态与增补列 |
| `docs/TRACKS.md` | TR-BATTLE 行「下一刀」句改 R94 已落码 |
| `.zcode/plans/battle-parity-ledger.md` | R94 节 |

## 七名 native 逐项实测（bridge / e2e）

| Native | 验收点 | 结果 |
|---|---|---|
| `GetAttacker` | 键 `0x80212` 读 `+0x38`／`0x8023e` 读 `+0x2c`；空上下文、键不匹（`0x80213`/`0x8021c`）、哨兵 `(-1,-1)`、已销毁、未登记均 0；非哨兵杂对解析 lo | PASS |
| `GetRescuer` | 键 `0x80213`/`0x8023f` 对称；攻击键不串读 | PASS |
| `GetConstructedStructure` | 无槽 4 门（仅 source+key 即可读）；`0x8021c`/`0x80241` 命中、`0x8021a`/`0x8021b`/空栈/栈顶 0 返 0；LIFO 栈顶 | PASS |
| 发射端（M6 数据流） | JASS 注册 `18/19/28/62/63/65` 六键→两族发射→动作内读回＝交互方/建筑单位；两窗口独立；窗口外三名恒 0 | PASS |
| `ForceEnumAllies` | `Allies(P0)=0x0007`（含单向 P2）、`Allies(P6)=0x0000`、`Allies(P12)=0x0009`；计数＝位集基数 | PASS |
| `ForceEnumEnemies` | `Enemies(P0)=0x0068`、`Enemies(P6)=0x006f`、`Enemies(P12)=0x0066` | PASS |
| `ForceEnum*` 边界 | force/player 无效 → 掩码计数原样、零 filter；非空 filter 结构化拒零副作用；槽 8 嵌套恢复 | PASS |
| `SetWaterBaseColor` | 六组打包向量（含 `0x02000101`/`0xfcfffefd`/`0x00000000`/`0xab44802c`）＝纯函数＝桥写；默认 `0xFFFFFFFF` | PASS |
| `SetWaterDeforms` | `0/1/42/-1/0x100` 原样落槽；门判按 `!= 0`；flag=0／活形变 0 → 零采样；flag=1/42 → 逐顶点叠加（12.5+7.5=20.0） | PASS |

## 验证结果（2026-12-04，提交基点 HEAD `5c6e7115`）

| 项 | 结果 |
|---|---|
| 本窗定向套件（6 目标） | **exit 0**，74 用例全绿：`battle_misc_ui_flow_e0328_bridge` 13/13、`battle_misc_ui_flow_e0328` 30/30、`battle_event_payload_e0328` 2/2、`battle_terrain_widget_e0314` 8/8、`native_coverage_audit_e0211` 14/14、`render_terrain_water_e0300` 7/7；0 failed／0 ignored。日志=`.local/battle-remain7-w-20261204/test-domain.log` |
| `./war3rs.ps1 test`（全量） | **未跑**。用户令：「不要跑全部的，多窗在进行开发，只确认当前窗口的」——全量会把其他窗口在途的半个改动一并编译判定，且与并跑窗口争 `target/` 锁 |
| `./war3rs.ps1 build`（`--release --workspace`） | **未跑**，同上口径。本窗 crate 在六目标 test 构建中 lib+6 test 目标全量编译通过（0 error） |
| sentinel | `clean (index == HEAD tree)`（提交前复核） |

**过程注记（本窗两次实打实的坑，供后续窗口复用）**

1. `war3rs.ps1` 的 `Invoke-Cargo` 用 `Start-Process`，本机环境同时存在 `HTTPS_PROXY`/`https_proxy`（`HTTP_PROXY`/`http_proxy` 同）→ `Start-Process` 抛「已添加项。字典中的关键字」直接 127 假红。解法：同一会话内先 `Remove-Item Env:\https_proxy; Remove-Item Env:\http_proxy` 再调脚本（`SetEnvironmentVariable($null)` 不解此症）。
2. `docs/EVIDENCE.md`／`docs/TRACKS.md` 的 HEAD blob 本身含 1 行 CRLF（混合行尾），`window_stage.py commit` 对「H 混合」一律拒绝，须走 `PATH=BLOBFILE`；且 blob **必须以提交当时的 HEAD 重建**（本窗第一次构造于 `6202978b`，随后 FMODEV 窗推进到 `5c6e7115` 并改了这两份文档——陈旧基点会把别窗增量回滚，同 `cf1f4803` 事故）。重建后 `identical_to_work=True`，逐行只差本窗 2 行／1 行。

## 接管窗独立复核（2026-12-04，ZCode 窗）

- **提交字节核对**：`577570de` 的 14 个代码/测试文件与接管窗隔离验证过的字节**逐字节相同**（含 rustfmt 17 处与 R94 标签统一，均已在提交前落盘面）；`docs/evidence/e0328.md`／`e0314.md` 同。EVIDENCE 只动 344／358 两行、E-0330 与 E-0229 行原样；TRACKS 只动第 44 行且保留 FMODEV 尾句；台账在 R93 块前补一空行并追加 R94 块。
- **隔离树聚焦复跑**（`.local/takeover-20261204/isoA`，独立 target；基点 `67ac4014`＋本刀最终字节）：`battle_event_payload_e0328` 2/2、`battle_misc_ui_flow_e0328` 30/30、`battle_misc_ui_flow_e0328_bridge` 13/13、`battle_terrain_widget_e0314` 8/8、`evidence_index_format` 5/5、`native_coverage_audit_e0211` 14/14、`render_terrain_water_e0300` 7/7——合计 **79/79**，日志 `.local/takeover-20261204/focused-A.log`。
- **实现审读**：`world_aux.rs` 的 M6 读体（键集选对、哨兵／未登记／已销毁→0、`GetConstructedStructure` 无槽 4 门）与 M7 体（外壳三步、槽 `0..11`、`EMPTY` 跳过、`IsPlayerAlly(cand, ref)` 单向）逐句对得上 E-0328 增补二 Q1／Q2。
- **全表读数（与 ITEM2-W 合并后）**：E-0211 注册表 1291 名＝ArmedOk 1157／ArmedReject 134／TableUnsupported 0（见台账 R95）。全量 `./war3rs.ps1 test`／`build` 两窗均按用户令未跑。
