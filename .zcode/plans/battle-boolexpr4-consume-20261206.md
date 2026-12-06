# BOOLEXPR-4 纯消费写码窗任务记录（2026-12-06）

## 目标

消费 `docs/evidence/e0211.md`「增补Z-2」节 Z-2§4 与「增补契约」C11（走查形定谳）
及其验收向量 `evidence/summaries/e0211-boolexpr-ev2-emu.txt` §F5（11 检），把对局
枚举走查面按真字节对齐。前置＝BOOLEXPR-3（7e8a3842，R118）已收班：沿用其落点与
口径（消费注记Z-3）。

- 开工审计：HEAD=0a3d8e2b（任务书派出时点）→ 实际开工时 HEAD=e03c698f（FXENV-W
  R120 已落，纯前置不变）→ 班中 HEAD 两度前移（4bd9b934 FXENV-W 三笔、7eb3ede3
  FXENV-EV3 纯取证＝台账 R121）→ 收班时 HEAD 见提交节。零 REA job、零新 E-ID、
  零 War3.exe 启动/attach。
- 目标二进制 Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bf
  a08d7b09d0c3a`（在档口径，本窗零桥零取证不另测）。

## 证据 ID 与依赖（只引不重取）

- E-0211 增补Z-2：Z-2§4（力核 0x6f211290／ForForce 0x6f2121a0／组走查 0x6f2110e0／
  ForceEnumPlayers 0x6f1e0d90 四向定谳）、C11、§F5 验收向量（11 检）、B-新①② 定谳。
- E-0269 补记九＋§5：ForGroup 0x6f1e0c50→FUN_6f2122a0→`FUN_6f2110e0(跳板
  FUN_6f2123d0, 0xffffffff, cookie)`；跳板体级＝「恒返 1（不早退）；非零错误走
  FUN_6f7e3900 后仍恒返 1」——F5.break0 裁定的关键上游。
- E-0253 §7：ForGroup 枚举执行核同链（跳板 FUN_6f2123d0 记载）。
- E-0328 增补二 Q2：力核 `0x6f211290` 逐句 #1＝入口三清（清掩码/计数＋'bExp' 校验
  并持久化 filter 至 `[force+0x38]`）——[force+0x38] 的**写方在档**（本刀 (c) 活
  过滤承载依据）；勘注「`cmp edi,0xc; jb`＝严格 0..11 不含中立槽 12..15」；计数门
  「[force+0x40] >= countLimit（无符号 jae）」逐迭代活读。
- E-0327：ForceEnumPlayersCounted / force_counts 计数 cell 承载。
- 摘要＝`evidence/summaries/e0211-boolexpr-ev2-emu.txt`（§F5 行机械解析）；探针
  `evidence/parsers/probe_e0211_boolexpr_ev2_emu.py`（只读复跑依据，未改）。

## 未决项（登记不改）

见 e0211.md「消费注记Z-4（BOOLEXPR-4）」节「已取证未消费」与「有意口径」两段；
要点：F5.cap2（组走查 cap 形）产品 ForGroup 恒 0xffffffff 无调用方＝登记；
Alliance 臂（world_aux.rs，本窗文件面外）入口持久化＋逐迭代活读＝登记；
F5.livefilter 的探针触发形（直写内存）在 JASS 可见域的对应写方＝同 force 嵌套
枚举的入口持久化（测试即此触发面）。

## 实现范围（逐件）

| 件 | 产品落点 | 要点 |
|---|---|---|
| (a) ForForce 活掩码（F5.forforce） | `tick_exec/records.rs` ForforcePlan 删 `snapshot` 字段；`collections.rs` ForForce 臂只留登记时点活读 journal 计数；`runtime.rs` drive_forforce 改活读核——每步按「大于当前位的最低置位」活读 `forces[force].mask`，清空/无更大置位即止 | 引擎 0x6f2121a0 掩码逐位活走查（B-新①「力＝活读」）；臂内清位即时跳过＝向量；臂内增位＝契约文本推导非向量（测试名标明，域 0..16 沿产品既有） |
| (b) 组走查（F5.snap/livegate/break0/cap2） | `runtime.rs` drive_forgroup 注释钉＋`collections.rs` ForGroup 臂注释裁定 | 快照＝登记时 members.clone()（既有，同形补钉）；活门＝removed 旗活性复检（既有，同形补钉——引擎句柄表 −2 门的产品承载）；**break0 裁定＝不改行为**：走查核内部 0 断走门在原生路径不可达（回调恒为恒返 1 跳板，E-0269），产品走查/跳板同体无对应层——Err 结局续行＝跳板「非零错误走 FUN_6f7e3900 后仍恒返 1」形；cap2＝产品无调用方登记 |
| (c) 力核（F5.force/cap/livefilter） | `collections.rs` ForceEnumPlayers 臂候选 (0..16)→(0..12)（两路）＋核入口三清（掩码/计数清零＋filter 持久化）；`player.rs` Counted 臂同形；`collections.rs` ForceEnumStation 新 `station_filter` 覆写（Mask/Counted 逐候选活读记录格）＋Mask 收尾写 force_counts；`nested.rs` EnumStation trait 新缺省 `station_filter`（None=沿帧捕获）＋EnumFrame::advance 逐候选活读 | 活下标 0..11（F5.force PLAYER_GET 12 次＋e0328 勘注）；cap 逐迭代活读收满即断（既有 before() 同形补钉）；逐迭代活读过滤指针＝记录格承载（写方在档 e0328 核逐句 #1） |
| (d) 门序（F5.fe1..3） | 无结构改动——注释钉＋三向量测试 | 力借用先于过滤借用：产品＝分类（只读树形、不调过滤函数）先于力门，无可观测差异——拒因先后为产品面，不为对齐调用序改结构化拒因先后（任务书口径） |

**Alliance 活读门控（回归规避）**：`station_filter` 仅 Mask/Counted 启用——
Alliance 臂（world_aux.rs `force_enum`，本窗文件面外）无入口持久化承载，若一并
活读会读到陈旧记录格＝引入回归；其行为＝帧捕获过滤（「本次调用 filter」等价形）
不变，入口持久化＋逐迭代活读登记已取证未消费。

**Mask 收尾计数（F5.force 计数=3 对应面）**：引擎计数 cell＝入口清零＋逐收增量
（e0328 核逐句 #1）；产品＝收尾整写 force_counts（无中段读方前提下等价）——有意
口径登记消费注记Z-4。

## 测试面（新子模块 walkform.rs，12 测；根文件 #[path] 挂载＋文档头一段）

1. `forforce_live_mask_bit_walk_clear_skips`（F5.forforce：走查序 {1,3}、掩码终值
   0x0A、槽 0xb 压弹 2 次、登记 journal=3）
2. `forforce_arm_added_bit_above_current_joined_contract_derived_not_vector`（增位
   当前位之上即入走查——契约推导）
3. `forforce_arm_added_bit_below_current_not_revisited_contract_derived_not_vector`
   （增位当前位之下不复访、终值含增位 0x05——契约推导）
4. `forgroup_snapshot_call_time_added_member_not_visited`（F5.snap：快照三项、D 不
   访、组记录含 D）
5. `forgroup_live_gate_removed_member_skipped_walk_continues`（F5.livegate：B 活门
   拒、A,C 照走）
6. `forgroup_member_run_error_walk_continues_trampoline_always_one`（F5.break0 双层
   裁定行为面——首跳 Err 后继 Ok＝跳板恒返 1 形；契约推导标注）
7. `force_enum_players_twelve_slot_domain_neutral_slots_unprobed`（F5.force＋e0328
   勘注：槽 12 有状态不入掩码、{1,3,5}→0x2A、计数 3、逐候选恰 3 调）
8. `force_enum_counted_cap_live_stop_probes_to_index_three`（F5.cap：掩码 0x0A、
   计数 2、过滤恰 2 调＝槽 5 零触）
9. `force_enum_live_filter_pointer_reread_per_iteration`（F5.livefilter：同 force
   嵌套枚举换挂过滤→玩家 3/5 用新过滤拒、掩码 0x02、reject_all 恰 5 调、记录格=
   嵌套过滤式）
10. `force_enum_persists_filter_cell_at_entry`（e0328 核逐句 #1：null/不可达→置空、
    可解析→句柄、Once 路同形）
11. `force_enum_fe1_force_unresolvable_filter_zero_calls`（F5.fe1：过滤零调）
12. `force_enum_fe2_filter_unresolvable_all_admitted`＋
    `force_enum_fe3_both_gates_pass_same_as_core`（F5.fe2：0x2A；F5.fe3：0x2A＋
    pf×3 对应）

预期值全部机械解析自 §F5 摘要行与 e0328 核逐句（不手抄）；「先红后绿」实案＝
测 7（改动前 0..16 会把中立槽 12 收入掩码——改动后绿）。

## 验证结果

（定向口径，全量未跑（多窗口令 2026-12-05）；隔离树＝`git archive 85d1eea7`＋本窗 7 文件、
独立 CARGO_TARGET_DIR（`.local/boolexpr4-20261206/target`）、testdata Junction。开工基
e03c698f→班中 HEAD 四度前移〔4bd9b934 FXENV-W 三笔／7eb3ede3 FXENV-EV3／68fa0bbf
S9ROWS-EV／42f6785e SPLAT-W〔动 crates/render〕＋85d1eea7 S9ROWS 核账补丁〕——按取数基
守卫换基重归档重跑；收班时 HEAD＝85d1eea7 与取数基同、`git diff --quiet 85d1eea7 HEAD
-- crates/` 净。）

- **定向套件 16 个二进制 230/0，EXIT=0**（任务书「至少含」13 套＋触及域
  battle_doodad_audio_e0324／melee_closure_audit_e0269／melee_stopmap_e0269／
  melee_parity_e2e_b8 四套补取；逐套＝battle_boolexpr_e0211 80〔67+13 walkform〕、
  battle_misc_ui_flow_e0328 30、_bridge 13、battle_player_trig_geom_e0327 6、
  battle_state_e0211_e0231 11、battle_doodad_audio_e0324 4、jass_tick_exec_e0211_e0231 18、
  jass_trigger_e0211 5、trigger_events_e0211 11、trigger_journal_e0211_e0231 5、
  variable_events_e0242 4、jass_enum_rng_e0269 19、melee_closure_audit 1、
  melee_stopmap 4、melee_parity_e2e_b8 4、native_coverage_audit 15）。
  驱动三道门（绝对清单路径＋逐套 -f 断言＋非空 ARGS）＋日志头 `Compiling war3` 核过。
- **native_coverage_audit_e0211 前后两跑一致**：纯 `85d1eea7` 基线 15/15 → 叠置后
  15/15（两表同值＝本刀零 native 表变动；预期投影零行——审计武装面不触本刀四件）。
- **cargo check -p war3 --all-targets EXIT=0**（隔离树、叠置后）。
- **rustfmt --edition 2021 --check 7 件全过**（collections.rs／player.rs／根套件/
  walkform.rs 初检 DIFF 四件已 fmt 后复检全 OK）。
- **evidence_index_format 隔离树（85d1eea7＋四 blob 置入）5 passed / 0 failed，EXIT=0**
  （blob＝HEAD＋本窗增量；EVIDENCE token 段 36 字/索引行 R122 段字数在限）。
- 过程事故如实：①共享树 cargo check 首跑 E0432 瞬态（他窗 game_hud 在途半成品
  lifetime 破窗——本窗零因果，转隔离树取数即净）；②一次 TaskStop 共享 target cargo
  （记忆在案风险、check 级半成品低危——此后改用本窗私有 target）；③驱动脚本两轮
  自错（`set -u` 下 `$2` 未传参＋`--test-threads` 未走 `--`——修正后重跑）；④测试侧
  自错三处（{1,3,4} 掩码算术 0x1B→0x1A、消息串 `{1,3,5}`/`{1,3,4}`/`{1,3}` 花括号
  字面量未转义两轮）——均测试自身错、产品码零回改。

## 状态

C11 已落码＝E-0211 消费面（C1–C12）全闭。沿留＝F4 状态臂语义名、F7 写监视、
F8 槽8 转调、沿留①②④⑧原样（E-0211 线写码面清零，余量为取证沿留）；Alliance/Enemies
入口持久化＋逐迭代活读＝已取证未消费（world_aux.rs 文件面外）；F5.cap2＝登记
（无产品调用方）。E-0211 线下一刀＝取证沿留面（F4/F7/F8＋①②④⑧）或按 TRACKS
待核清单另开。

（收班回填）
