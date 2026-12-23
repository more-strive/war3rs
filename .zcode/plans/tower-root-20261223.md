# 地图防御塔底座 · 2026-12-23

目标为 DotA v6.83d 近卫塔在地图中的初始扎根姿态。只据本地原版 PE、已登记 REA 与生效资源，截图不作取值依据。

## 写前契约与验收输入

- 原始哈希、地址、解析链见 E-0336 扎根增补。依赖 E-0340、E-0310、E-0231、E-0332、E-0302、E-0235、E-0130。
- 创建前解析 UnitAbilities.abilList 的能力别名，AbilityData.code 为 Aroo 时，在出生站后、包装尾站前追加 alternate 和两次请求。直接创建不补包装尾站。渲染器按同一形态选序并分开缓存。
- 实图 e00R/e011/e00S/e019 应命中，u00M 不命中。近卫塔实例应以 [4,11] 选中序列 11，首帧 gs5/6 可见、gs7/12 隐藏，同模型普通站姿反向。下一帧不重发。保留 Tavern 等门控回归。
- 复用 objdb::UnitObjDb、objability::AbilityObjDb::raw_cell、game_client/command_card.rs 的 install_ability_tables、unit_anim 的 init_slk、engine::tag_add/slot_8c/slot_90、UnitMedia::from_model 和 ring::resolve_candidates、render/world_scene/gpu.rs 原选序入口及 geoset_anim 可见性。item/inventory.rs、hero/setup.rs 的槽限制及命令卡纯逗号分割与创建站不等价。
- 边界为创建阶段。游戏内拔根切换、ESMA 独立地面贴花、建筑阴影和原版逐像素验收另计。

## 验证结果

- E-0336 追加静态复核脚本 `evidence/parsers/probe_e0336_root.py` v1。两次输出 SHA256 一致，见 `evidence/summaries/e0336-root.txt`。解析沿用 E-0308 的 parse_slk（保留省略 X 坐标）和 E-0302 的 parse_geoa/rng。未启动或附加 War3.exe。
- 接线位置为 game_client/world_build.rs 第 7 步、world_entry::assemble_prelude、unit_anim/init_slk.rs 的 bind_root_abilities、unit_attrs 的两条登记队列、unit_anim/present.rs 和 engine.rs。复用提取的 engine::set_main_tag 保持空表与非空表行为一致。SLK 原始格按字节取别名前四字节，短段无法匹配四字节别名。soundinfo/animlookups.rs 的 key4 仅收 UTF-8 字符串。render/world_scene.rs 的 UnitModelSpec 和 ModelKey 保留初始形态，GPU 经 SceneModel::display_sequence 消费。同域并行的看板、灯光和 HUD 改动未纳入。
- `cargo check -p war3 --lib --bin game_client` 成功，客户端 12 条既有未使用项警告。设置 WAR3_REQUIRE_DOTA_CORPUS=1，`cargo test -p war3 --bin game_client dota_world_display_sequence_gates_geoa_hidden_parts` 1 passed，覆盖四个塔型、非首槽 Aro2、Aro1 和 u00M、开局实例的标签与部件、后续帧防重。
- `cargo test -p war3 --no-fail-fast --test battle_unit_anim_e0336b --test battle_unit_anim_e0336e --test battle_unit_anim_integrate_e0332 --test world_scene_owner_team_e0264 --test evidence_index_format` 依次 17、8、12、2、6 passed，0 failed。首次 EV5 摘要纯 LF 断言失败，确认索引 LF、工作区 CRLF 后按登记 SHA256 恢复本地 LF，未更改证据正文或断言。全量未跑（多窗口令）。
- 自产 game_client 对 DotA v6.83d 做 60 帧 headless 冒烟，两次退出码 0，均 WARP 离屏提交 1 帧，122 个脚本单位可绘制、unit_poses=122。默认 gate 未开，game_ticks=0、live_violations=0。另一次显式 --open-gate 推进 177 ticks，Live 相位触发 frame_run.rs:223 的 WaitWorld 检查 60 次，不作为相位验收。日志在 .local/tower-1223/。
- 未决为独立地面层和运行期形态切换。两次 splat_draws=0，headless/windowed 仍为空池且未供给贴花 GPU 管线。ESMA 不能仅据 Scale、BirthTime、Decay 断定完整地形、光照与可见性，未补画，也未做原版像素验收。
