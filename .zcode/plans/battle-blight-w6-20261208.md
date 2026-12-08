# BLIGHT-W6 对局线纯消费写码窗（2026-12-08，对局台账 R197；开工基线 HEAD=3f9e7d0a，提交基点 HEAD=ced392e1）

## 目标

消费 `docs/evidence/e0278.md`「增补（BLIGHT-EV6，R194，提交 `bffc3558`）」落码契约
**C-B30..C-B35** 六件（纯消费零 REA job、零新 E-ID、零 War3.exe 启动/attach、
零运行期探针、零视觉推断；模块按 `docs/PROJECT.md` 拆入同级子模块
`blight_core/ev6_contracts.rs`，零触碰 `player_trig_geom/mod.rs` 及兄弟模块）：

| 契约 | 面 | 类别 | 落法与验收输入/预期 |
|---|---|---|---|
| C-B30 | G1 `FUN_6f0f2e50` 六路事件遍历＋下层 7 子体＋版本过滤孪生体 `FUN_6f0f3220` | 机制 | 跳表/六臂/case1 四路/7 子体/孪生体常量表＋纯函数 `event_walk_6f0f2e50`／`event_dispatch_6f0f2f00`（list1/list2 双链挂摘对称模型＋case5 写 `[sub+0x48]`＋越界跳过）；机械对拍 `blight-ev6-static.txt` G1 与 `blight-ev6-emu.txt` E3（`arg0=0` 早退零写；`arg0=def` 仅 entry0 case5 写 `sub1[+0x48]=0x13572468`，kind=6 与 idx=5 均安全跳过） |
| C-B31 | G2 `FUN_6f02f0e0` kind1 九步拆除链＋`CAgentDestroyEvent`＋`CEffectBlight` 槽 13 & `+0x24` `CAgentTimer` 勘正 | 机制＋注记 | 静态对象 `0x6fb59734`（vt `0x6f952270`，`.?AVCAgentDestroyEvent@@`）、九步顺序表、五下游体与 `CEffectBlight` slot4/slot13（`0x6f472bb0→0x6f0434f0` 撤 `+0x24` vt `0x6f95254c` `.?AVCAgentTimer@@`）常量＋纯函数 `kind1_recycle_6f02f0e0`；对拍 `blight-ev6-emu.txt` E2 三情景（CaseA `refs=1→0` 触 dtor／CaseB `refs=2→1` 跳 dtor 仍卸挂接清 `[q+0x54]=0`／CaseC `[q+0x54]==0` 早退零副作用）＋同步更新 `blight_core.rs` 旧注记 |
| C-B32 | G3 T 原语常量闭合（`0x6fbede8c = -98304.0f`）＋`angle_to_world_6f7203e0(n)` | 机制＋清零 | 登记 `ANGLE_WORLD_CONST_VALUE = -98304.0f`（`0xC7C00000`，thunk `0x6f017d60`／`_initterm` `0x6f95086c`／双 imm 站）＋纯函数 `angle_to_world_6f7203e0(n)`（**复用 `crate::math::softfloat::soft_add` 单源**）；对拍 `blight-ev6-emu.txt` E1 全域 `n=0..=511` 512/512 点 0 ULP 与 8 锚点；清零 `blight_core.rs` C-B28 中 `0x6fbede8c`/`0x6f0529d0` 沿留注记 |
| C-B33 | G4 `FUN_6f1c3330` 澄清注记（撤回 EV5 归并形误判＋`e0165 L41` 实勘误候选） | 纯注记（零新行为） | 更新 `blight_core.rs` `FN_SLOT_RECORD_ACCESSOR_6F1C3330` 注记＋登记 `FUN_6f2bd430`（`CLoading::slot55`，`0x6f2bd89f..0x6f2bd8ec` 跳表 `0x6f2bd9d8` 五种族串→`LoadingMeleeBackground`）与 `FUN_6f1c3340` 5 站锚，对拍 `blight-ev6-static.txt` G4 |
| C-B34 | G5 Ipse 16 代理类 RTTI＋`FUN_6f0f3470` 22 条站表＋共用句柄层引用 | 表＋注记 | 登记 `IPSE_PROXY_CLASSES` 16 项 RTTI 表（与 `IPSE_BRANCH_TABLE` 1:1 对齐，机械解析 `blight-ev6-static.txt` G5 逐项对拍）＋`FUN_6f0f3470` 22 条站表与栈三元组构造纯函数 `lend_event_triple_6f0f3470`＋共用句柄层引 R191 TIMER-EV4 ④（复用既有 `HANDLE_TABLE_SINGLETON`／`game_hud::portrait::handle_pool`，绝不复制） |
| C-B35 | G6 `'Ablr'`/`'Acrg'`/`'Babr'` 引擎语义名闭合＋`IS_IN_CARGO`＋全 MPQ 扩扫带界 | 数据面＋清零 | 登记三件 Agile 注册桩/工厂单例/实例 vt/MSVC RTTI（`CAbilityBlightRegen`／`CAbilityCargo`／`CBuffAuraBlightRegen`）＋`UNIT_FLAG_IS_IN_CARGO` 正名与 13 项宿主类虚槽锚（机械解析 `blight-ev6-static.txt` G6 逐项对拍）＋`Units\AbilityData.slk` Y181 `'Aabr'`→`'Babr'`＋521/534 全 MPQ 负结论带界（对拍 `blight-ev6-slk.txt`）；清零 `blight_core.rs` C-B16/C-B29 语义名沿留注记 |

## 证据 ID 与资源/REA 依赖

- 目标二进制核对（开工已实测匹配 `docs/EVIDENCE.md` 基准）：
  - `War3.exe`: `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `Game.dll`: `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- 主证：`E-0278`（`docs/evidence/e0278.md`「增补（BLIGHT-EV6）」，对局台账 R194，`bffc3558`）。
- 三份确定性摘要（LF 归一 sha256 与详情档逐字一致，测试期实算校验）：
  - `evidence/summaries/blight-ev6-static.txt`（25/25 PASS，LF 25,405 B，sha256 `b8bac9f32a024856b669128513ef72daeb106c6cde65012b7c1c62b3d8536b6a`）
  - `evidence/summaries/blight-ev6-slk.txt`（7/7 PASS，LF 3,741 B，sha256 `4622a2691ee6938d241e680ee83b3a28bbb9cabf41a89ae8307c9ef20027f2fb`）
  - `evidence/summaries/blight-ev6-emu.txt`（7/7 PASS，LF 1,954 B，sha256 `82b281fb50346b91c31635c5755fef7ca977c4e636f394125f9dc33f3dca04fc`）
- 查库复用依赖（不重取）：`E-0250` L660（`0x6fbede8c`）、`E-0231` TIMER-EV2 ⑧＋TIMER-EV4 ①④⑥（`FUN_6f0529d0`／`0x6fbe40a8` 写方域）、`E-0165` L41（`CLoading::slot55` 勘误候选）、`E-0130` 四 MPQ 覆盖序（War3Patch/War3xLocal/War3x/war3，534 去重／521 解码／13 跳过 `EXPLODE_DELEGATED`）。
- 公共单源复用（依 `docs/CONVENTIONS.md` §1）：
  - `crate::math::softfloat::soft_add`（C-B32）
  - `crate::game_hud::portrait::handle_pool`（C-B34 共用句柄层单源，不复制）
- 零 REA job（纯消费写码窗）。

## 文件面（本窗只触碰）

- `crates/war3/src/world_runtime/player_trig_geom/blight_core/ev6_contracts.rs`（新建，承载 C-B30..C-B35 契约与纯函数）
- `crates/war3/src/world_runtime/player_trig_geom/blight_core.rs`（挂接 `pub mod ev6_contracts; pub use ev6_contracts::*;`＋同步清零 C-B30/31/32/33/35 旧注记）
- `crates/war3/tests/battle_blight_core_e0278.rs`（扩展 `w6_*` 验收测试，机械解析三份摘要＋LF sha256 钉）
- `docs/evidence/e0278.md`（追加「消费注记八」，纯 LF）
- `docs/EVIDENCE.md`、`docs/TRACKS.md`、`.zcode/plans/battle-parity-ledger.md`（提交前自最新 HEAD 字节构造 BLOBFILE，严禁覆写盘面）
- 本任务记录 `.zcode/plans/battle-blight-w6-20261208.md`

## 未决项（沿留登记，不属本窗消费阻塞）

- `FUN_6f107f80` CIpse 事件队列入队核、`FUN_6f10ad60`/`FUN_6f10ace0`/`FUN_6f10ade0` 延迟链表事件分发体、`FUN_6f0f3510` 增量尾处理体、Ipse 16 代理类内部成员方法（均属 Ipse/底层事件总线归属窗）。
- 四 MPQ 跳过之 13 件 `EXPLODE_DELEGATED` `.fdf`/`.ini` 仅作带界声明（全部 `.slk`/`.txt`/`.j`/`.ai` 已 100% 解码，不影响 G6 负结论）。
- 三项跨档勘误/精化候选（`e0165 L41`、`e0278` EV2 L491 `CAgentTimer`、撤回 EV5 归并形误判）沿按纪律登记在档，不改既有旧证原文。

## 验证结果

- 环境与缓存：`CARGO_TARGET_DIR=.local/blightw6-20261208/target`＋`CARGO_NET_OFFLINE=true`；
  主目录因他并行窗在途草稿（`mapload/wts.rs`、`render/splat_draw.rs`）暂挡 `war3` lib 编译，
  按纪律不代修，于干净 `git archive HEAD`＋本窗叠层验证树（`.local/blightw6-20261208/verify_tree`，
  非 worktree，收尾前清理）实跑全部定向验证：
  - `cargo check -p war3 --lib`：EXIT=0（本窗三件零警告；21 warning 全为他域既有项）。
  - `cargo test -p war3 --test battle_blight_core_e0278`：**45 passed / 0 failed**（沿守 38＋`w6_*` 新 7，
    全部一次通过；含三份 EV6 摘要 LF sha256 实算钉＋全表/向量机械解析对拍＋全域 512 点 0 ULP）。
  - `cargo test -p war3 --test melee_e0278`：**10 passed / 0 failed**。
  - `cargo test -p war3 --test battle_recycle_guard_e0278`：**13 passed / 0 failed**。
  - `cargo test -p war3 --test battle_tournament_score_e0278`：**3 passed / 0 failed**。
  - `cargo test -p war3 --test evidence_index_format`（对本窗 `EVIDENCE.md.blob` 实跑）：**5 passed / 0 failed**。
  - 单文件 `rustfmt --edition 2021 --check`（`blight_core/ev6_contracts.rs`、`blight_core.rs`、
    `tests/battle_blight_core_e0278.rs`）：全部 EXIT=0 幂等。
- **号位史**：开工基点 `HEAD=3f9e7d0a`（末节 R195），班中 `INPUT-W5`（`ff98e8b8`/`ced392e1`）先落保号
  R196，提交前重读 `HEAD=ced392e1` 核定顺延实取 **R197**。
- **全量未跑（多窗口令 2026-12-05）**；本窗验收为工程验证，非原版一致性验收。
