# 对局灯柱灯晕偏移修复 2026-12-24

用户报障：昨晚更新（5d7339969，E-0302 灯柱灯晕朝向与独立缩放周期）后，柱子上的灯光仍不对——原版是闪、不偏移，现在会偏移。目标为去掉放置装饰的逐序列摆动，仅保留 GLBS 全局序列缩放脉动。

## 证据与依赖

- E-0302 事实①⑪㉔、E-0326 驱动站（FUN_6f12e900／FUN_6f12eb70 → FUN_6f77c260 → FUN_6f77a1e0）、E-0332 事实⑤（置序列入口 FUN_6f12fa70），E-0304⑧、E-0235、E-0130、E-0229、E-0281。
- 资源沿用前窗：DotA v6.83d.w3x 326d7ea8…、LanternPost0.mdx c6fd6dbd…（war3.mpq 10730 B）、Game.dll e04d1716…d0c3a。零新 REA job，零 War3.exe 启动/attach。
- 本窗零桥静态复核（Game.dll 同哈希）：克隆工厂 FUN_6f785b30（唯一 caller 0x6f130ce4，FUN_6f130d90 init 链）在 0x6f785bd4 调 Reset FUN_6f7781c0；Reset 置逐序列记录 `+4 &= 0x80000000; & 0x7fffffff`（低 31 位=0）且不写 `+0`。推进 FUN_6f77a1e0 调 FUN_6f77ba30，后者见 `(time_rec[+4] & 0x7fffffff)==0` 即整段跳过并返 1，逐序列 `+0` 不推进；`[+0x54] & 0x80` 仍走 FUN_6f77b8a0 推进全局序列钟。装载初始化 FUN_6f7852b0 在 0x6f785306 调 FUN_6f788060 分配每序列 0x10 记录，0x6f785319 调 memset 形 thunk FUN_6f7716ba（jmp IAT 0x6f94e470）清零 `count<<4` 字节 ⇒ 模板逐序列 `+0=0`。置序列 FUN_6f77b8e0 唯二 caller 在 FUN_6f77a450；FUN_6f77a4a0 唯一 caller 0x6f12fa8d∈FUN_6f12fa70；E8 扫描 FUN_6f12fa70 15 站 {0x6f183b3f, 0x6f1853aa, 0x6f186058, 0x6f186bc6, 0x6f1987f6, 0x6f2e13ed, 0x6f2e5287, 0x6f2e7f6b, 0x6f2e7f89, 0x6f2efcb2, 0x6f6f1fb4, 0x6f6f20cb, 0x6f6f235a, 0x6f75186b, 0x6f76c8bb} 均不在 0x6f12e900／0x6f12eb70／0x6f130d90 世界绘制链（属单位/精灵/效果侧）⇒ 世界放置装饰克隆恒 SEQS[0]=Stand，逐序列时间冻结于初值 0，只有全局序列 KGSC（节点 5/6/7 缩放 1↔0.816793，周期 1067/1967/1067 ms）按帧时间推进。
- 复跑取证工具？本窗仅改码与测试，不新增 evidence job/raw 件；实测探针输出只作临时诊断（已删）。

## 实现

- crates/war3/src/render/anima_seqclock.rs：新增 `SeqClock::frozen_with_globals(span, now_ms, global_sequences)`：t_abs=区间起点（帧内 0）、ended=false，global_times[i]=global_step(0, now_ms as i32, dur_i)。模块头补克隆面说明。
- crates/war3/src/render/world_scene/billboard.rs：`ModelFace::doodad_pose` 由 `reset_at_phase_with_globals(span, now, now, globals)` 改 `frozen_with_globals(span, now, globals)`；模块头注记克隆 Reset／激活字门结论。
- 测试：anima_seqclock_e0302 增 `seqclock_frozen_with_globals_holds_sequence_time`（跨 now 逐序列时间恒 0，全局钟取模，起点≠0 冻结在起点）；world_scene_e0249 的 check_lantern_billboards 增断言：非全局节点（0..4，灯体/灯罩/灯面）顶点在 0/117/467/867/2333/3333 ms 与 0 ms 位差 <1e-5，不再随帧摆动。

## 验证

- `cargo test -p war3 --test anima_seqclock_e0302` 15/15；`--test anima_billboard_e0302` 8/8；`--test world_scene_e0249` 6/6（需写权限 TMP；默认系统 temp 拒绝写盘为环境权限，非本改动；指定 .local/tmp 后全过）；`--test anima_sampler_e0302` 14/14；`--test geoset_anim_e0235` 6/6；`--test world_scene_e0281` 4/4；`--test world_scene_threemaps_e0282` 2/2；`--test world_scene_owner_team_e0264` 2/2；`--test evidence_index_format` 复跑见提交记录。
- `cargo check -p war3 --lib --bin game_client` 通过（现有告警）；rustfmt --check 四改动件 CLEAN。
- 探针复核（临时件，已删）：灯体 body_local 恒 (-6.74,29.66,96.14) 不随 ms 变；灯晕/透镜局部质心变化只剩绕枢轴的 GLBS 0.817 缩放（如 4.74,37.87,113.83 → 2.51,36.33,109.82 @467ms，回到 4.74… @1067ms）。
- 全量未跑（多窗口令）。未运行原版，用户实机/目测待确认。

## 未决

原版全局序列起始相位与用户具体地图/实例位置未核；本窗不推断目测结果。克隆面非 SEQ0 或起点≠0 序列的运行期行为未证（引擎当前恒 SEQS[0]）。
