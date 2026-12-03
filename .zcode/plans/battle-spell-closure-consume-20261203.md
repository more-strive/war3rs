# SPELL-CLOSURE-W 纯消费写码窗任务记录（E-0310 增补二 S7–S9 ＋ 增补三 S10–S13 ＋ 增补四 S14–S16 一次性落码）

- **轨道 / 性质**：TR-BATTLE；纯消费写码窗（零 REA job、零新 E-ID、零 War3.exe 启动/attach）。
- **日期 / 基线 / 轮号**：2026-12-03；开工基（实测 HEAD）`7eaab4ab`（PO1 消费提交，`≥ c21d28a2` 满足）；提交前 `git fetch`＋重核台账：**R76＝P2-W（E-0327 四族）、R77＝HERO-ITEM-W（E-0308/0309）均已被并行窗占用**，本窗顺延 **R78**。
- **目标**：消费 `docs/evidence/e0310.md` 增补二（S7–S9）、增补三（S10–S13）、增补四（S14–S16），清零技能族剩余 5 名＋订单族剩余 6 名 native，消掉 20 条 `IssueBuild*/IssueInstant*/IssueNeutral*/Group*Order*` 变体 `ArmedReject`，并把超距追击／引导波次／效果分发／冷却余时／订单旗标与两核逐位路由／多盾与移动目标全部落成行为模型。
- **证据 ID 与依赖（只引用不重取）**：
  - `E-0310` 增补二（S7–S9：`GetOrderFlags@0x6f399290` 真体＋`RegisterOrder@0x6f3aca90` 写方链「首次注册者胜」＋`Reg5/Reg7/Game_ReRegister` 三外壳＋50 注册站＋`IssuePt_Core@0x6f1e94b0`/`IssueTgt_Core@0x6f1e9710` 逐位路由＋20 变体）；
  - `E-0310` 增补三（S10 超距追击／S11 引导波次／S12 `vt+0x394` 勘正与 `vt+0x3c0`＋AAsm 四路／S13 冷却余时与 `OrderId2String`）；
  - `E-0310` 增补四（S14 六名 `GetOrder*` 双键门／S15 技能残余 5 名／S16 多盾 `0x2b..0x32` 升序与 `CAbilityMove` `0xd0174`）。
  - 摘要锚：`e0310-e0309-e0308-e0247-closure.txt`（`e4e6ebd4a6824976`，Q1 264 项）、`e0310-us1-us2-us4-static.txt`（`70483d086f727c98`，81/81）、`e0310-us1-us2-us4-emu.txt`（`ea271473ff655991`，51/51）、`e0256-e0310-prod-order-static.txt`（`d52223e239c44f59`，158/158）、`e0256-e0310-prod-order-emu.txt`（`415b0e458bfb1e5f`，78 向量/83 断言）。
- **独占源码文件面（零触碰 `tick_exec.rs`）**：
  - 新增 `crates/war3/src/world_runtime/spell/{command_bar,issue_core,order_variants,chase,channel,effect,order_getters,skill,shield}.rs`；
  - 修改 `spell/{mod,orders,ability,events,precast,cast}.rs`（S7 表挂载、S13 余时与串表、S14 订单现场、S15 单位字面域、S12 效果时序勘正）；
  - 修改 `crates/war3/src/script_runtime/spell_natives.rs`（20 变体＋11 名 native＋真实旗标两核；新增运行态字段全部落在 `spell_orders`/`spell_abilities`/`spell_event_ctx` 内部）；
  - 测试 `crates/war3/tests/battle_spell_e0310.rs`（既有断言按 S8 勘正最小更新）＋新增 `crates/war3/tests/battle_spell_closure_e0310.rs`。
- **并行严禁触碰**：`script_runtime/tick_exec.rs`、`world_runtime.rs`、`script_runtime.rs`、`tests/native_coverage_audit_e0211.rs`（只运行不修改）、其他 `world_runtime/*` 子目录、`glue/`、`menuflow/`、`render/`、`window/`、`audio.rs`。
- **未决项（本窗新登，均不改既有 U 号）**：
  - `U-S17`：`TSHashTable` 扩容 `0x6f3a8e80` 的 `newSize` 公式与 `GrowCheck@0x6f39e5b0` 阈值语义（桶链 >13 是节点数还是负载）未逐句转录——产品只保证「扩容后全量可查」，真字节读数 `mask 3→31／3 次扩容` 未逐位复现。
  - `U-S18`：`Game_ReRegister` 在按钮记录缺席时原版读空指针（未定义）；产品取 0 字段重建。
  - `U-S19`：`Unit_CanIssue*` 逐能力 `vt+0x25c/260/264` 订单匹配谓词未建模——产品门＝全链三重禁用门归并。
  - `U-S20`：能力名↔驻留 id 表在引擎中由 `CGameState` 串表装载序决定（不可复现）；产品按「首次查询即 intern」给稳定非零 id，两向自洽但数值不与原版对拍。
  - `U-S21`：`0x6f671b60`（`UnitModifySkillPoints` 落地体）内体未取证——产品接 E-0308 `HeroState.skill_points` 单源，钳制/负值语义待取证。
  - 沿留 `U-S15-②`（`0xd0161..0xd029d` 其余臂）、`U-S16-②/③`（其余 7 类盾名册、攻击者 `vt+0x1d8/1f8` 业务语义）。
- **验证**：见文末「验证结果」节（聚焦口径）。

## 验证结果（2026-12-03 实测）

- `cargo test -p war3 --test battle_spell_closure_e0310`：**10 passed / 0 failed**（真字节向量：哈希位型 5 键＋33 处已知旗标站终值＋90 id 扩容＋首注册胜；两核与 20 变体经桥实跑；追击三态／Phase3 `0.001f` 分岔／`vt+0x394` 门 vs `vt+0x3c0` 四路；`timer_remaining` 与 IEEE `10.01−10.0>0.01`；六名订单取值器＋五名技能取值器；串驻留表；多盾升序与节流门）。
- `cargo test -p war3 --test battle_spell_e0310`：**8 passed / 0 failed**（原 U-S3 具名拒块已改为「20 名变体已入桥」正向断言）。
- `cargo test -p war3 --test native_coverage_audit_e0211`：**10 passed / 2 failed**——两处失败均为**审计锁**（本窗按纪律只运行不改）：
  - `spell_ability_family_armed_27`：锁 `(27,5)` vs 实测 **`(32,0)`**（技能/能力族 32｜32｜0，S15 五名全入桥）；
  - `order_family_armed_32`：锁 `(32,6)` vs 实测 **`(38,0)`**（命令/订单族 38｜38｜0，S14 六名全入桥）。
  - 台账快照（`native_registry_support_ledger`）：`NATIVE_TABLE` 1291 名＝ArmedOk **930**／ArmedReject **46**／TableUnsupported **315**／NotInTable 0／Panic 0（并行窗同刻在写，总量读数只作快照；本窗自身增量＝技能 +5、订单 +6）。
- `cargo test -p war3 --test evidence_index_format`：**5 passed / 0 failed**。
- `cargo check --workspace --all-targets`：仅并行窗在途文件报错（`tests/tail_win_audio_render_20261203.rs` 16 错，属音频/渲染窗未完成体）；`cargo check -p war3 --lib` 在并行面恢复后 **0 错**，本窗 16 个文件零告警。
- `rustfmt --edition 2021 --check`：本窗 16 个文件全绿（新增测试文件经一次格式化后 `FMT_CLEAN`）。
- **并行面阻塞记录**：本窗执行期先后遇 `audio.rs:529` 语法在途（15:08–15:17）、`E0596 apply_particles_pref` 在途（约 15:25）两次他人改写的编译中断；均在并行窗落定后复跑，读数以上表为准。
