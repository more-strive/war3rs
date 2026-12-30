# 选中单位名称地图串表接线（证据阻塞，已退领）

状态：候选未实施，以下目标及验收仅为候选范围；阻塞依据见末节。已转领并完成偏好数值注册表直读探测，不保留本候选认领。

## 认领与目标

- 基线 `db679cd3e81c`，2026-12-30 认领 `WorldEntryChain::world_state` 的选中对象名称投影、`battle_hud_selinfo_e0333` 定向验收与对应文档。按用户优先功能开发的要求，O-12 未开码，继续保留候选。
- 目标：地图 Profile 的 `Name=TRIGSTR_*` 在选中信息栏显示当前地图串表值；普通文本保持，引用未命中为空，运行期名称覆写仍优先。范围仅 HUD 快照的对象名称，不改变原始对象库/查询 API、英雄称谓列表、资源路径或脚本运行期覆写值。
- 已查公共项目录及调用点：复用 `objinfo::resolve_unit_obj_fields`、`quest_board::resolve_trigstr`/`trigstr_index`、已由 `HudRuntime::install_board_strings` 装入脚本核心的同一 `quest_board.wts`、`game_hud::data::world_data` 与 `selection_info::{project_info,plan_info_texts}`。不另解析 WTS 或持有第二份串表。O-2 命中 world_entry 大文件，限既有 HUD 接缝局部，不扩大拆分。

## 证据契约与依赖

- E-0001 身份复核：War3.exe SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`；Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- E-0229 事实 W-1 / Profile 映射：`unam→Name/Profile/string`。原始对象查询保持原值；本轮在 HUD 快照投影接缝消费地图字符串引用。
- E-0211 增补 V / E-0311 Q1：`FUN_6f6d0fa0` 大小写敏感前缀和 atoi 后缀；`FUN_6f6d0ca0` 表查命中返回文本、miss 返回 `DAT_6f950d90` 空串。原始件 `evidence/raw/out-20261116104600-e0211v-followup-w5f6.json`（content[].text JSON/normalized_result）、摘要 `evidence/summaries/e0211v-cfgmain-callees.txt` §D。消费 `resolve_trigstr` 单源，不实现第二套解析。
- E-0212 A11 / E-0321 TEAMSETUP Q4：`war3map.wts` 装载/解析及引用展开；产品当前 `load_upper_skin→install_board_strings` 在 main 之前供给地图表。E-0333 选中信息面沿既有名称帧和优先级进入发射计划。
- 验收：合成 Profile 引用和已登记 WTS 文法提供输入，沿真实 DotA 车道的选集→世界快照→HUD 名称帧计划走通；覆盖中文、多行/色标、空值、未命中、大小写非引用、非递归展开、替换串表后的重新投影及运行期覆写优先；原始 Profile 不被改写。
- 未决：E-0229 自定义对象施加器 `FUN_6f6c94b0/FUN_6f6c31f0` 的内部行为仍沿留，本轮不声称复原该施加器；无脚本车道/未供给地图表的离线对象查询保留原值；原版实窗对拍与像素验收未进行。无新 REA job，无原版运行/attach。

## 验证结果

已阻塞退领：E-0229 Q-1 仅闭合 WTS 装载后序，施加体内部仍沿留；不足以证明仅对 HUD 名称展开的时机和边界。未写产品行为码，撤去本轮未验证测试。首次测试在依赖 document-features DLL 链接阶段报 LNK1104（.local/selection-name-wts-20261230/red.log），未执行到断言，不称先红。全量未跑（多窗口令）。后续消费待对象施加器证据闭合。转领偏好数值注册表直读探测，见 prefs-registry-probe-20261230.md。
