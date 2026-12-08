# UANIM-W7 任务记录（对局线·纯消费写码：E-0336 增补 UANIM-EV6 落码契约 C-EV6-1..C-EV6-5）

- **日期**：2026-12-08
- **开工基线**：`HEAD = 3f9e7d0a`（对局台账末节 `R195`）
- **开发模式**：纯消费写码（零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉推断；主目录开发，不建 worktree）
- **文件面边界**：仅触碰 `crates/war3/src/world_runtime/unit_anim/**`、`crates/war3/src/script_runtime/tick_exec/native/units.rs`、`crates/war3/src/script_runtime/unit_attrs_natives/q5_q6.rs`、`crates/war3/tests/battle_unit_anim_e0336*.rs`、`docs/evidence/e0336.md`、本任务记录，以及提交期通过 BLOBFILE 构造的三共享档（`docs/EVIDENCE.md`、`docs/TRACKS.md`、`.zcode/plans/battle-parity-ledger.md`）。不触碰 `unit_attrs/mod.rs`、`tick_exec.rs`、`tick_consumers.rs`、`blight_core*`、`game_input/`、`game_hud/`、`render/`、`menuflow/`。

## 目标

逐项消费 `docs/evidence/e0336.md`「增补（UANIM-EV6，对局台账 R190）」交付的五项落码契约 **C-EV6-1..C-EV6-5**：

1. **C-EV6-1（ByName 接线＋门序勘正）**：将 `TickExecCore::mark_creation_station(h)` 升为 `pub(crate)`；为 `q5_q6.rs` 中 `CreateUnitByName`（`0x6f1defd0`）与 `CreateUnitAtLocByName`（`0x6f1defa0`）接入同一创建站登记；将 `CreateUnitAtLocByName` 的 `typed_unit_id` 门前置到 `locations.get` 之前（按汇编 `FUN_6f1c2870` 串→id 先于 `loc` 门 `FUN_6f1d0010` 与 `player` 门 `FUN_6f1d03d0`，失败返 0、零动画请求）；更新常量与注记勘正 EV5 摘要行 594/607 对 `0x6f1defa0`/`0x6f1defd0` 标签互反。
2. **C-EV6-2（`FUN_6f630f20` 全 5 站补全与无尾站分流）**：为 `PlaceRandomUnit`（`q5_q6.rs`，经 `FUN_6f222910@0x6f2229ef`）与 `CreateBlightedGoldmine`（`units.rs`，经 `FUN_6f1dd900@0x6f1dd93d/0x6f1dd965`）接入 `mark_creation_station(h)`；确认 `RestoreUnit`（`q5_q6.rs`，经 `0x6f227d20@0x6f227d92` 直调 `FUN_6f65a140` 无尾站）不得复用 `create_station`，在 `unit_anim::present` 侧提供无尾站 `DirectBirthStandPending` / `mark_direct_birth_stand`（仅调 `request_birth_stand(&media, true)`，不投尾站 `vt[0x8c](4,0,0)`）；更正 `units.rs:191-193` 旧注记把前三者归入无尾站集合的描述，登记 `CreateCorpse`（`0x6f1ddab0@0x6f1ddaeb`，归死亡/造尸域；顺勘 e0328 L90 `0x6f1dd9e0`）与 `FUN_6f65a140` 31 站普查定界。
3. **C-EV6-3（句柄注册深体＋真实朝向归一 `FUN_6f10c720`）**：在 `unit_anim::creation_chain` 中实现创建期度→弧换算 `deg_to_rad_6f0527e0`（复用 `crate::math::softfloat::soft_mul` × `0x3c8efa35`）与真实朝向归一 `normalize_facing_6f10c720`（复用 `crate::math::softfloat::{soft_fmod, soft_add}`，常量 `0x40c90fdb`，精确复现 `comiss+jb` 与 `comiss+jbe` 对 NaN/`-0.0`/`±2π` 的跳过语义）及 `FacingState`（`FUN_6f03d5c0`/`FUN_6f11d8c0`/`FUN_6f11d440` 视觉对齐）；按 E1 四组语义建模 `HandleTable6f2651d0`（基 `0x100000`、四门控、同对象幂等不增 ref 不覆 `auto_destroy` 不重挂 `0x80267`、空闲栈 LIFO 复用先清零计数后 inc、`FUN_6f2662e0`/`FUN_6f26c6a0` 释放归零检 `auto_destroy` 决定是否调 `vt+0x5c`——单位 `false`、计时器 `true`）。
4. **C-EV6-4（首帧环可见态静态闭环对拍）**：验证经 `FUN_6f630f20` 组（`build_sprite` → `create_station` 终态深 1 `[(0,4,[4])]`、`seq_word=0xfffe`，首帧 `draw`/`FUN_6f183a30` 选 `stand(4)`）与直调 `FUN_6f65a140` 无尾站组（`build_sprite` → `request_birth_stand(true)` 保持深 2 `[(0x200,0,[0]),(0,4,[4])]`、`seq_word=0xfffe`，首帧选 `birth(0)`）双组静态闭环对拍 E3，并在 `UnitAnimHost` 中验证两端到端路径。
5. **C-EV6-5（`init 块` 真实 SLK 链取代零缺省）**：在 `unit_anim::init_slk` 实现 `UnitInitRecord` / `UnitInitTable`，复用 `crate::objdb::UnitObjDb`、`crate::world_runtime::motion_pathfind::movetp_mapping`（`FUN_6f667c10`）与 `crate::world_runtime::attack_tail_slots::hash_4cc`（`FUN_6f17a710`），从 `UnitData.slk`（`movetp`）、`UnitUI.slk`（`walk`/`run`/`scaleBull`）与 `UnitBalance.slk`（K5 门 `spd`）确定性构造 `UnitBirthStandPending` / `SideInitSources` / `DirectBirthStandPending`，仅 `unit_id` 未命中类型表时退 `0`/`0.0f`，退役 R124/R141「缺省零登记」与「帧栈残留」近似；在 `UnitAnimHost` 中支持装配 `UnitInitTable` 并在消费创建站/直调站时按单位型别解析真实 SLK init 块。

## 证据 ID 与资源/REA 依赖

- **主证据 ID**：`E-0336`（`docs/evidence/e0336.md`「增补（UANIM-EV6）」，R190）；交叉引用 `E-0250`（增补三软浮点 `soft_mul`/`soft_add`、增补八 `soft_fmod`/`movetp` 映射表）、`E-0251`（`FUN_6f1d03d0` 玩家门）、`E-0253`（§3 `CreateUnitAtLoc` 薄包装与 `CreateBlightedGoldmine`）、`E-0318`（V5/V6 `RestoreUnit`/`PlaceRandomUnit`/ByName）、`E-0332`（请求环与首帧序列初始化）、`E-0229`（`UnitObjDb` SLK 装载）。
- **目标二进制哈希**：`Game.dll` SHA-256 = `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- **机械解析验收摘要**：
  - `evidence/summaries/e0336e-uanim-ev6-static.txt`（49,562 B，LF 归一 sha256 `50ff93f7808886a9923c940d5ce3d93d4b5b9bd9dd901843247148d59199ce6e`，18/18 断言）；
  - `evidence/summaries/e0336e-uanim-ev6-emu.txt`（4,552 B，LF 归一 sha256 `90a3f6a1e9c492fdfeec76d113d035fbb2dacd8b1ce6af43be4d7e5c7432caa7`，10/10 断言）。
- **单源复用清单**（按 `docs/CONVENTIONS.md` §1）：
  - `crate::math::softfloat::{soft_mul, soft_fmod, soft_add}`；
  - `crate::world_runtime::attack_tail_slots::hash_4cc`（`FUN_6f17a710`）；
  - `crate::world_runtime::motion_pathfind::movetp_mapping`（`FUN_6f667c10`）；
  - `crate::objdb::{StdBand, UnitObjDb}`。
- **REA 依赖**：零（纯消费窗）。

## 验收输入与预期（机械解析自 EV6 两摘要）

1. **摘要身份钉**：验证 `e0336e-uanim-ev6-static.txt` 与 `e0336e-uanim-ev6-emu.txt` LF 归一 sha256、`Game.dll` 基准哈希、断言计数 `18/18` 与 `10/10`。
2. **C-EV6-1（F1-1..F1-3）**：机械解析四条 `CreateUnit*` 注册对与尾跳目标，断言 `engine::creation` 常量与映射无反；运行 `TickExecCore` 上 `CreateUnitByName` 与 `CreateUnitAtLocByName` 正路径均登记 `birth_stand_pending`；验证 `CreateUnitAtLocByName` 在无效名＋无效 loc 时先命中名门（若名有效但 loc 无效再命中 loc 门，均返 0、零登记）；null 玩家两臂均返 0、零登记。
3. **C-EV6-2（F2-1..F2-8）**：机械解析 `FUN_6f630f20` 5 站列表与 `FUN_6f65a140` 31 站统计，断言常量表完全一致；运行 `PlaceRandomUnit` 与 `CreateBlightedGoldmine` 验证成功时登记 `birth_stand_pending`、失败（空池/null 玩家）零登记；运行 `RestoreUnit` 验证成功造出句柄 `h != 0` 但 **`birth_stand_pending` 不含 `h`**（不入 `create_station`），经 `UnitAnimHost::mark_direct_birth_stand` 施加后只投出生→站立两站、无尾站 `(4,0,0)`。
4. **C-EV6-3（E1-1..E1-4，E2-1..E2-2，F3-1..F3-2）**：
   - 机械解析 E1 四组摘要行，断言 `HandleTable6f2651d0` 四门控全返 0 零副作用、首次注册得 `0x100000`（`slot=[1,obj,false]`＋`0x80267` 监听）、二次同对象传 `auto_destroy=true` 幂等不增计数不覆标志不重复挂监听、LIFO 复用 `0x100005` 清旧计数 99 后得 `1` 且 `auto_destroy=true`；验证 `release_dec` 归零时 `auto_destroy=false` 不调 `vt+0x5c`、`true` 调 `vt+0x5c` 并归还空闲栈；
   - 机械解析 E2-1 13 点（`deg` / `rad` / `norm[+0x8c]` hex 位型）与 E2-2 4 边界（`-0.0`/`NaN`/`+2pi`/`-2pi` hex 位型），对 `deg_to_rad_6f0527e0` 与 `normalize_facing_6f10c720` 做 **0 ULP 逐位断言**；验证 `FacingState::set_facing_6f03d5c0` 逻辑/视觉对齐。
5. **C-EV6-4（E3-1..E3-2，F4-1）**：机械解析 E3 组 A 与组 B 的 `seq_word`、环记录列表与首帧 `init_seq`，验证 `UnitAnim`（单核与经 `UnitAnimHost` 宿主端到端）组 A 终态深 1 `[(0,4,[4])]`/`0xfffe` 首帧选 `stand(4)`、组 B 终态深 2 `[(0x200,0,[0]),(0,4,[4])]`/`0xfffe` 首帧选 `birth(0)`。
6. **C-EV6-5（E4-1，F5-1..F5-3）**：机械解析 E4 三行（`hfoo`/`nmrl`/`zzzz` 的 4CC hash 与 5 getter 位型），断言 `UnitInitTable`（合成 SLK 带与 `testdata/` 真实 `UnitObjDb` 双重验证）五 getter 逐位闭合，未命中 `'zzzz'` 退全 `0`/`0.0f`，`UnitAnimHost` 绑定 `UnitInitTable` 后自动以 SLK 真值初始化 `UnitSide`（`f1fc`/`f2f8`/`f2fc`/`f280 bit4`），并验证 K5 门 `spd != 0.0`。

## 实现范围

- 新增：`crates/war3/src/world_runtime/unit_anim/creation_chain.rs`（句柄注册表＋软浮点朝向换算/归一＋`FacingState`）
- 新增：`crates/war3/src/world_runtime/unit_anim/init_slk.rs`（SLK 五列→类型表→`UnitInitRecord`/`UnitInitTable`→`UnitBirthStandPending`/`SideInitSources`）
- 修改：`crates/war3/src/world_runtime/unit_anim/{mod,engine,switch,present}.rs`
- 修改：`crates/war3/src/script_runtime/tick_exec/native/units.rs`
- 修改：`crates/war3/src/script_runtime/unit_attrs_natives/q5_q6.rs`
- 新增：`crates/war3/tests/battle_unit_anim_e0336d.rs`
- 账目：`docs/evidence/e0336.md`（消费注记五），提交期 BLOBFILE 更新 `docs/EVIDENCE.md`、`docs/TRACKS.md`、`.zcode/plans/battle-parity-ledger.md`。

## 未决项（沿留）

1. 首帧环可见态运行期观察（`CreateUnit` 至首绘间外部事件与 E-0332 未决 4 首帧 delta，归他机运行期配方）；
2. `CreateBlightedGoldmine` 产品侧 `'ngol'`（槽 `0xf` 隐藏）＋`'ugol'`（玩家槽）双体语义（归 E-0253 域消费窗）；
3. `CreateCorpse` 经 `FUN_6f630f20` 后立即被 `FUN_6f676f60`/`0xd015a`/`0xd0159`/`0xd0158`/`FUN_6f6607d0` 覆写（归死亡/造尸域消费窗）；
4. `'Aegm'` 条件 `vt[0x8c](4,0,1)` 与 `CAbilityExhume` `vt[0x8c](2,0x200,1)`（归对应技能域消费窗）；
5. `UnitAttrState`（`unit_attrs/mod.rs`，不在本窗文件面）上针对直调 `FUN_6f65a140` 无尾站路径（如 `RestoreUnit`）的脚本→宿主并行队列字段挂接，以及 `TickExecCore` 上直接持有 `UnitInitTable` 引用（当前通过 `UnitAnimHost::set_init_table` 消费或 `mark_creation_station_from_init_table` 显式构造）。

## 验证结果

- **对局台账轮号**：开工 `HEAD = 3f9e7d0a`（末节 `R195`），班中 `INPUT-W5`（R196）、`BLIGHT-W6`（R197）与 `TIMER-W5`（R198，`c6cd8dfa`）先落，三让顺延实取 **R199**；收班提交由并行协调窗按本记录代跑（三共享档 BLOBFILE 自 `HEAD=c6cd8dfa` 字节构造）。
- **构建与格式**：`rustfmt --edition 2021 --check` 全 9 个本窗 Rust 文件 EXIT=0；`cargo check -p war3 --lib`（独立快照树＋`CARGO_TARGET_DIR=.local/uanimw7-20261208/target`＋`CARGO_NET_OFFLINE=true`）EXIT=0（本窗文件零错零告警；主目录盘面因他窗在途改动 `mapload/wts.rs`·`render/splat_draw.rs` 暂挡编译，按纪律不代修）。
- **定向测试套件（共 10 套件 122/122，零失败、零 `SKIP_ENV`）**：
  - `battle_unit_anim_e0336d`：**8/8 passed**（机械解析 `e0336e-uanim-ev6-{static,emu}.txt`＋LF sha256 钉＋0 ULP 朝向 13 点/4 边界＋E1 句柄表＋E3 首帧双组＋E4 SLK 五列＋真 `UnitObjDb` 语料＋真 `Game.dll` 字节门）
  - `battle_unit_anim_e0336b`：**16/16 passed**
  - `battle_unit_anim_e0336c`：**8/8 passed**
  - `battle_unit_anim_events_e0336`：**24/24 passed**
  - `battle_unit_anim_e0332`：**19/19 passed**
  - `battle_unit_anim_integrate_e0332`：**12/12 passed**
  - `battle_unit_attrs_e0318`：**7/7 passed**
  - `melee_world_units_e0253`：**3/3 passed**
  - `melee_e0278`：**10/10 passed**
  - `jass_rng_core_e0253`：**15/15 passed**
  - `evidence_index_format`（对本窗 `docs/EVIDENCE.md` BLOBFILE 实跑）：**5/5 passed**
- **全量未跑（多窗口令 2026-12-05）**。
