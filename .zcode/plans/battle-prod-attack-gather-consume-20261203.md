# TR-BATTLE 纯消费写码窗任务记录：PROD-ATK-GATH-W（2026-12-03）

## 基本信息
- **窗口定位**：TR-BATTLE 纯消费写码窗（`PROD-ATK-GATH-W`；零 REA job、零新 E-ID、零 War3.exe 启动/attach）
- **开工基线**：`HEAD = c21d28a2ebd64d8c4ae4c65a41ece0d2c06d1b98`（工作区干净，`window_stage.py sentinel --fix` 通过）
- **目标二进制核对**：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- **工具链**：`D:\c-migrated\rustup\toolchains\stable-x86_64-pc-windows-msvc\bin`（`rustc 1.100.0` / `cargo 1.100.0`）

## 目标与权威证据
纯消费三项已闭合玩法核心契约，打通对战经济-生产-战斗三大模拟闭环（全部真字节向量逐项对拍）：

1. **生产真完成站（E-0256 增补八 PO1）**
   - 证据：`docs/evidence/e0256.md`（增补八 PO1，battle R75）
   - 摘要锚：
     - `evidence/summaries/e0256-e0310-prod-order-static.txt` sha256 `d52223e239c44f5945c60673ace2fdd5fc2867b6368edc041a11c3d177a1dafa`
     - `evidence/summaries/e0256-e0310-prod-order-emu.txt` sha256 `415b0e458bfb1e5f24463c0958bdf05d8a25c4d9dcc03ae266ea2b17b2a1e746`
   - 消费范围：`CAbilityQueue::OnEvent (0x6f4075b0)` 链式减法分派（`0xd01c4` → `0x6f3f0360`）五类落点、排程站 `0x6f4184a0` START 三臂、取消站 `0x6f3dd7e0` 全额退款、`0x80240..0x8024a` 11 键事件发射表、槽写入站 `0x6f3da830` 与 `+0xc0` 7×12B 计时器容器、`vt+0x32c`/谓词小体真值表；显式保留 `U-PO1..U-PO3` 未决边界。
2. **攻击域增补七（E-0257 增补七 A7-1..A7-3）**
   - 证据：`docs/evidence/e0257.md`（增补七 A7-1..A7-3，battle R67）
   - 摘要锚：
     - `evidence/summaries/e0257-e0258-attack-gather-static.txt` sha256 `ef9817c0b3cfd563a8944404ce8bf5010039b1baed9f93ddd3e22d9a832fd4b6`
     - `evidence/summaries/e0257-e0258-attack-gather-emu.txt` sha256 `d9f6789bb5198eaf16261ed2c6ae6ba87e20ca5d7d10d1e8b5c9f54409efcd8c`
   - 消费范围：
     - A7-1：`attack_tail_slots.rs` 按 `FUN_6f17a710` 精确位级实现 `hash_4cc(u32)`（含 16 项 LUT @ `0x6f964420`），`UnitUIDef`(128 槽) / `AbilityUIDef`(32 槽) 仅以 `4cc: u32` 为键，清理 EDX 误传注记；
     - A7-2：`attack_exec`（原地拆分为 `attack_exec/mod.rs` + `attack_exec/projectile_launch.rs`）锁定 `byte[+0x33] in b'A'..=b'Z' => TARGET_HERO(0x400000)` 否则 `TARGET_NONHERO(0x800000)`，落地 `FUN_6f6bd110` 弹道发射编排（`'+agl'` 弱句柄校验、`bits` 强清死位/置活位、`CUnit` vs 非 `CUnit`、`vt+0x170` 与 `vt+0x40`）；
     - A7-3：`attack_gate_tail.rs` / `attack_gate_hosts.rs` 将 `FN_CONSULT_CHECK_A/B` 绑定为 `CGameState::GetPlayerAlliance` 的 `ALLIANCE_PASSIVE (0)` / `ALLIANCE_SHARED_SPELLS (4)`，接入 `MiscData` 键 `MagicImmunesResistDamage` / `AllowMultiBounce`（及 `LowGoldAmount`），按 `0x6f47efd0` / `0x6f47f220` 落地 `Execute` 八臂装配后 6+6 域覆写。
3. **资源采集域增补一（E-0258 增补一 H1..H4）**
   - 证据：`docs/evidence/e0258.md`（增补一 H1..H4，battle R67）
   - 摘要锚：同上 `e0257-e0258-attack-gather-{static,emu}.txt`
   - 消费范围（`harvest` 原地拆分为目录模块 `harvest/{mod,possessed_mine,mine_tree_cap}.rs`）：
     - H1：UD 侍僧 `'Aaha'` + 闹鬼金矿 `'Abgm'` 5 槽（`min(slk, 8)`）周期直入账、`effective_interval = base / (occupied / max_miners)`（软浮点除法）、0 人停表、`LowGoldAmount (0xdf)` / 归零 `(0xde)` + `'Buns'` 反召唤驱逐爆矿、被毁恢复原矿；
     - H2：NE 小精灵 `'Awha'`（周期直入木、不伤树、不返城）+ 缠绕金矿 `'Aegm'`（`race==4 && type=='ewsp' && same_owner`，拒码 `0x21/0x23/0x2b`）；
     - H3：普通金矿 `check_harvester`（`under_const→0x31` / `silenced→0xdd` / 覆盖矿转发 / 中立被动 `0xf` 或双向互盟，否→`0x2b`）、`take_gold` 归零杀矿、树对接 `TARGET_TREE(0x40)` / 存活 / 无木位 `0x2e`；
     - H4：SLK `DataC/DataB/DataA` 容量装载、`'rlum'` 升级非零门（`if cap != 0 { cap += delta }`）、`0x40000000` 后摇锁门与 `FUN_6f668e40` 四种族表。

## 资源 / REA 依赖
- 纯消费已登记静态/真字节证据，不投放新 REA job，不启动/attach `War3.exe`。

## 未决项（如实保留边界）
- `U-PO1`：`0x80240..0x8024a` 生产事件在 `0x6f65d6e0` 之后的世界侧触发器广播消费者（本窗以结构化发射记录承载）。
- `U-PO2`：`+0xc0` 7×12B 计时器容器其余字段语义与 `+0x94/+0x98` 双计时器的分工边界。
- `U-PO3`：取消站比例退款是否存在（本窗保留既有 `RefundRates` 按率接口并新增增补八全额退款契约，不猜比例来源）。
- 攻击域残余非阻塞项：写站 152 候选全表噪声剔除与 `0xa9/0xaa` 纯命名标签。
- 采集域残余非阻塞项：普通金矿 `LowGoldAmount` 告警音频/小地图视觉表现细节（随 UI/音频消费窗对接）。

## 实现范围（独占源码文件面）
- `crates/war3/src/world_runtime/production.rs`（11 键发射站表与常量锚）
- `crates/war3/src/world_runtime/production_queue/{mod.rs,complete_station.rs}`（原地转为目录模块：PO1 完成站状态机、链式分派、排程站 START 三臂、取消站全额退款、槽写入站、谓词小体）
- `crates/war3/src/world_runtime/attack_tail_slots.rs`（A7-1 `hash_4cc` + LUT + 双缓存表 + EDX 清理）
- `crates/war3/src/world_runtime/attack_exec/{mod.rs,projectile_launch.rs}`（原地转为目录模块：A7-2 `byte33` 锁定 + `FUN_6f6bd110` 弹道发射编排）
- `crates/war3/src/world_runtime/attack_gate_tail.rs`（A7-3 `ALLIANCE_PASSIVE` / `ALLIANCE_SHARED_SPELLS` 绑定）
- `crates/war3/src/world_runtime/attack_gate_hosts.rs`（A7-3 `MiscData` 键、`ConsultChecks` 联盟绑定、`Execute` 八臂跳表与 `0x6f47efd0`/`0x6f47f220` 6+6 域覆写）
- `crates/war3/src/world_runtime/harvest/{mod.rs,possessed_mine.rs,mine_tree_cap.rs}`（原地转为目录模块：H1..H4）
- `crates/war3/tests/battle_prod_attack_gather_r75.rs`（四份摘要 SHA-256 锚 + 全部真字节向量逐项对拍）
- `docs/evidence/{e0256,e0257,e0258}.md`（登记本窗消费注记）
- **严禁触碰**：`crates/war3/src/world_runtime.rs` 及任务书并行严禁触碰清单全部路径。

## 验证结果
- **口径说明**：聚焦口径，全量未跑。主目录并行他窗在途编辑（`spell/{cast,chase}.rs`、`item/slk.rs`、`player_trig_geom_natives.rs` 等）暂致主目录 `war3 (lib)` 破编译；按公共纪律不代修他窗文件，在纯净隔离树（`.local/prod-atk-gath-w/iso`，基准 `git archive HEAD = c21d28a2` + 仅叠加本窗文件，`testdata` 用 PowerShell Junction，验证后已先删 Junction 并清理隔离树，日志留档 `.local/prod-atk-gath-w/iso-verify.log`）执行全部聚焦验证：
  - `battle_prod_attack_gather_r75`: **4 passed / 0 failed / 0 ignored**（T0 四份摘要 SHA-256 锚 + T1 PO1 S1/S2 与五类落点/排程/取消/11 键表 + T2 A7 全部 36 组真字节向量 + T3 H1..H4 全部 46 组真字节向量，含 `soft_div(1.0, 0.2) == 0x40a0_0001` 逐位对拍）
  - `attack_chain_e0257_e0247`: **47 passed / 0 failed / 0 ignored**
  - `attack_gate_e0257`: **16 passed / 0 failed / 0 ignored**
  - `attack_tail_e0257r32`: **11 passed / 0 failed / 0 ignored**
  - `economy_harvest_e0256_e0258`: **17 passed / 0 failed / 0 ignored**
  - `evidence_index_format`: **5 passed / 0 failed / 0 ignored**
  - 聚焦集成合计：**100 passed / 0 failed / 0 ignored**（RC1=0）
  - 模块单元测试：`world_runtime::production*` **17/17**、`world_runtime::harvest*` **9/9**、`world_runtime::attack_*` **16/16**（合计 **42 passed / 0 failed / 0 ignored**，RC2=0/0/0）
  - `cargo check --workspace --all-targets`: **EXIT=0**（本窗触及与新增文件 0 error、0 warning）
  - 单文件 `rustfmt --edition 2021 --check`：本窗 12 个 Rust 文件 **ALL PASS**

