# BLIGHT-W5 对局线纯消费写码窗（2026-12-08，台账 R184；开工基线 HEAD=5b6c6a39）

## 目标

消费 `docs/evidence/e0278.md`「增补（BLIGHT-EV5，R180，提交 92f154f8）」落码契约
**C-B24..C-B29** 六件（纯消费零 REA job、零 War3.exe 启动/attach、零运行期探针、
零新 E-ID；共用句柄层与 JASS 分派层继续由其归属窗维护）：

| 契约 | 面 | 类别 | 落法 |
|---|---|---|---|
| C-B24 | G1 'Acrg' 键借出工厂 FUN_6f46bca0（体 68 条／站级全链／返值 tag 门与引用计数对） | 机制 | 站表常量＋返值判定纯函数 |
| C-B25 | G2 句柄表 FUN_6f037350（bit31 双表／条目边界／−2 哨兵／+0x18 tag 门） | 对拍 | 站级常量＋单源句柄层对拍 |
| C-B26 | G3 slot17 包装 callee 三件＋P.j 参数面精化（{+0xc,+0x10} tag 对） | 机制 | 常量＋调用序/派发纯函数 |
| C-B27 | G4 FUN_6f770710 转发壳定谳（真消费体＝FUN_6f73f140，e0259 §224 链） | 注记 | 常量＋旧注记翻面（零新行为） |
| C-B28 | P 九件复钉＋勘误候选（FUN_6f1c3330 归并形／T 原语软加核站／K1 kind 臂序） | 注记＋表 | 常量＋十六分支表机械对拍 |
| C-B29 | 键三件数据面（'Babr' 荒芜光环 buff／'Ablr'·'Acrg' 零命中带界／'ACrg' 异 4CC） | 数据面 | 常量＋23 成员名面机械对拍 |

## 证据 ID 与依赖

- 主证：`docs/evidence/e0278.md` 增补（BLIGHT-EV5，R180）节；
  `evidence/summaries/blight-ev5-static.txt`（41,722 B，27/27 PASS；G1/G2/G3/G4/P 节）＋
  `evidence/summaries/blight-ev5-slk.txt`（11,668 B，8/8 PASS；C0..C7）＋探针
  `evidence/parsers/probe_e0278_blight_ev5_static.py`、`probe_e0278_blight_ev5_slk.py`。
- 查库命中即引（零重复取证）：e0257 增补七（FUN_6f17a710 体级＋LUT 0x6f964420）、
  e0250 L471/L678/L660（walker／T 位构造）、e0213 L95＋e0165 L41（FUN_6f1c3330）、
  e0209 L438＋e0211 L380（FUN_6f039860／FUN_6f037350 语义级）、e0211 L1294（C16）、
  e0239 L65/L66/L82＋事实2（[注册节点+0x70] 生成器）、e0215（is-derived）、
  e0259 §224（bit15 下游链）、e0313＋e0264（FUN_6f771060 世界帧 image ctx）。
- 资源依赖（C-B29 名面）：覆盖序四 MPQ（War3Patch/War3xLocal/War3x/war3）下
  ability|buff|worldeditstrings 名面 effective 23 件；关键件
  `Units\AbilityBuffData.slk`（War3Patch，30,734 B，sha256 0eb61c14…edea）／
  `Units\UndeadAbilityFunc.txt`（22,536 B）／`Units\UndeadAbilityStrings.txt`（31,225 B）／
  `Units\AbilityData.slk`（828,693 B）。原件哈希与覆盖序见摘要逐行登记。
- 产品现承载（复用单源，不重造）：`game_hud::portrait::handle_pool`（句柄层，
  FUN_6f037350）／`world_runtime::attack_tail_slots::hash_4cc`（FUN_6f17a710 位级实现）。

## 文件面（本窗只触碰）

- `crates/war3/src/world_runtime/player_trig_geom/blight_core.rs`（追加 BLIGHT-W5 段＋
  `FN_UPLOAD_SINK_6F770710`／`GRID_UPLOAD_MASK_BIT15` 旧注记 C-B27 翻面同步）
- `crates/war3/tests/battle_blight_core_e0278.rs`（w5_* 六测扩展）
- `docs/evidence/e0278.md`（消费注记七）
- `docs/EVIDENCE.md`（E-0278 行增补 token）
- `docs/TRACKS.md`（TR-BATTLE 段最新 R184 条）
- `.zcode/plans/battle-parity-ledger.md`（R184 节）
- 本记录

## 未决项（不猜不冒充）

- FUN_6f0f2e50 事件表遍历深体（六路跳表各臂）＝沿留。
- FUN_6f02f0e0 kind1 回收臂深体（头段哨兵 0x40190064 与卸挂接站在档）。
- T 原语常量 cell 0x6fbede8c 值＋软加核 FUN_6f0529d0 深体。
- FUN_6f1c3330 归并 switch 体归属（e0165 L41，沿留不追）。
- 共用句柄层／JASS 分派层下游 callee 体（归属窗维持）。
- 'Ablr'/'Acrg' 引擎侧语义名（负结论仅限 23 件名面界，不外推为「无数据面」）。

## 验证结果（定向口径）

- `cargo test -p war3 --test battle_blight_core_e0278`：**38 passed / 0 failed**（w1..w4
  沿守 32＋w5 新 6）。首跑 36/2 红（自纠两处：真体址大小比较断言写反；K1 判读行锚
  「卸挂接（站 0x6f02f12e）」摘要原文无站号——改锚 `FUN_6f038110(实例,0) 卸挂接`
  与 `0x6f03aa50 复钉`），格式化后复跑全绿。
- `cargo test -p war3 --test melee_e0278`：10 passed / 0 failed。
- `cargo test -p war3 --test battle_player_trig_geom_e0327`：7 passed / 0 failed。
- `cargo test -p war3 --test evidence_index_format`：5 passed / 0 failed。
- `cargo check -p war3 --lib`：EXIT=0（21 warning 全为他窗在途件既有 `0x` 命名面，
  blight_core 零警告）。
- `rustfmt --check`：两件幂等；`CRLF=0 / LF` 守恒（blight_core 2,233 行、套件 2,578 行）。
- **全量未跑（多窗口令 2026-12-05）**；本窗验收为工程验证，非原版一致性验收。
