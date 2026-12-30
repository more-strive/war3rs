# 脚本聊天事件注册参数留存

## 认领与验收

- 范围为通用脚本事件注册表、native 调用边界及注册回归。目标是使调用方能从同一条登记记录读出源玩家、原文本句柄和精确匹配开关。
- 证据为 E-0211 原生签名 `(Htrigger;Hplayer;SB)Hevent;`、E-0263 §2/§6 的聊天登记和匹配路径及 E-0327 B10 的两个文本字段。查对 `evidence/summaries/e0211-natives.txt` 和 E-0263 G 原始结果。实算 War3.exe 与 Game.dll 的 SHA-256 和证据索引一致。本轮无需新 REA 作业或额外资产。
- 复用 `EventBinds`、`TriggerEventRegistry::register_binds`、`player_slot_of` 和已有字符串解析。期限与生命周期沿用同一条事件登记。字符串保留 VM 句柄，届时用会话原有串表解析。触发器型门失败时不新增登记。
- 合成脚本为两个玩家分别登记精确匹配和子串匹配，覆盖字面量、运行期生成字符串及无效触发器。聊天消息的窗口提交、匹配后的派发和玩家事件上下文仍待接续验证。

## 验证结果

- 无渲染定向回归 22 项通过。`trigger_journal_e0211_e0231` 6/6、`player_result_e0266` 4/4、`battle_player_trig_geom_e0327` 7/7、`dota_trig_callbacks_e0211` 5/5。真图测试启用 `WAR3_REQUIRE_DOTA_CORPUS=1`，开局的 24 条聊天登记计数保持原值。
- `cargo check -p war3 --no-default-features --lib` 通过。有一条已有的无渲染模式警告。全量未跑（多窗口令）。
