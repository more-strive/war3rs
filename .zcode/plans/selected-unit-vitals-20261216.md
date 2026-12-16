# 选中单位生命与法力数据

- 目标为让 HUD 从帧内选中对象读取生命、法力和各自上限。同一单位数值变动应可观察，换选与清空不应保留前一对象的数据。
- 复用 E-0318 的单位状态记录及 E-0333 的信息栏数据需求。状态键见 `evidence/summaries/parallel-ev-damage-20261116_unitstate.txt`。双二进制哈希已核对。只读当前执行域已登记值，缺少来源或值非有限时保留缺席。
- 用自编脚本设置四项状态并修改同一单位生命值，再换选缺少数据的单位并清空。无须修改原版界面。
- 未决项为战斗与回复写源的覆盖、实时字段的界面呈现、鼠标操作和命令卡数据。

## 实现与验证

- `world_state::UnitVitals` 按状态键 0/1/2/3 读取生命、生命上限、法力、法力上限；缺失键与非有限值保留 `None`，四项全缺席时不生成记录。`WorldStateSnapshot.selected_unit_vitals` 由 `world_entry::world_state()` 从当前执行域已选脚本单位状态投影。
- `game_hud::data::SelectedEntityFace` 承载 `vitals: Option<UnitVitals>`，`HudDelta.selected_vitals_changed` 报告选集未变而生命或法力发生变化的单位；换选缺少数据的单位及清空均不保留前一对象数值。
- 自编脚本用例设置四项状态并修改同一单位生命值，再换选缺少数据的单位并清空；`world_state` 内嵌单测另覆盖缺失键、非有限值、真实零值与四项全缺席。定向套件 `world_entry_script_e0231` 10/10、`game_hud_session_e0255` 7/7、`game_hud_world_e0209` 3/3 通过，`cargo check -p war3 --bin game_client` 与触及文件 `rustfmt --check` 通过。
- 全量未跑（多窗口令）。本次未进行窗口对局验证。
