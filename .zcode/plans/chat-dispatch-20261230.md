# 脚本聊天事件宿主派发

## 认领与证据契约

- 2026-12-30 认领 `script_runtime/tick_exec` 聊天派发和合成回归，基点 `2ce80a508`。窗口输入任务负责产生已确认提交的文本和发送者槽。War3.exe SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`，Game.dll SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，均与 `docs/EVIDENCE.md` 一致。零新 REA job，合成用例无需原版资源。
- E-0211 `e0211-natives.txt` 中 `0x6f1f9950` 接收 `(Htrigger;Hplayer;SB)Hevent;`。`2ce80a508` 已保存玩家绑定、匹配串句柄和精确模式。宿主槽与 `TriggerEventRegistry` 的登记槽相等才候选，槽校验复用 `tick_exec/native.rs::player_slot_of` 的现有句柄域。
- E-0263 §2/§6，`evidence/raw/out-20261117092450-ev-p2-evsrc2-g-notify-xgrt.json` 的 `FUN_6f25edc0` 在 `0x80210` 臂先检查消息非空，再按 `[this+0x4c]` 分比较，空匹配串跳过比较。匹配用 `EventContextExt::forward_player_chat_0x80260` 的现有精确和子串核，空消息短路，已解析的空匹配串对非空消息放行。
- E-0327 Q3 B10，`probe_e0327_player_trig_geom_timer_{static,emu}.py` 及同名摘要钉死 `0x80260` 门。`GetEventPlayerChatString` (`0x6f1e22e0`) 读事件数据 `+0x2c`，`GetEventPlayerChatStringMatched` (`0x6f1e2320`) 读本条登记 `+0x50`。子串命中时读回完整提交文本和完整登记串。回调窗临时替换 `EventContextExt`，内部事件码进入 `fire_trigger`，槽 2 沿用该入口的压退，回调结束后恢复外层上下文。
- E-0263 E 原始结果 `evidence/raw/out-20261117091833-ev-p2-evsrc2-e-final-wgn9.json` 的 `FUN_6f25ef50` 只在 `FUN_6f2483c0` 非零时压槽 3。该回送对象及槽 3 到发送者的映射尚未钉死，脚本读 `GetTriggerPlayer` 沿用 `CtxSlot3::Undetermined`。E-0210 的 `0xa0060` `PlayerChatMatch` 含两个 dword，发送站表把 `FUN_6f2526c0` 接到 `0x6f24df50`，收侧原始结果 `out-20261112083124-e0210-a-consume-ok7a.json` 的 `FUN_6f2fa4f0` 仍未闭合到脚本槽值及多条登记的原版回送顺序。原版 `Ordinal_501/579` 的缓冲区上限、正规化、比较细节及跨回合派发均沿留。宿主接缝按调用时登记快照、登记序同步执行，比较输入为提交文本原样。
- O-7 核对 `stream_vm::StringHeap`、`vm_exec::StringHeap` 与 `TickExecDomain::string_text`。本任务使用 tick 会话已有运行期串堆和编译符号表。跨 VM 串堆收敛属于其他范围。

## 验收输入与预期

- 合成脚本同玩家分别登记精确、运行期拼接的子串和空匹配串，另一玩家登记同样文本。精确只命中全文，子串可在文本中部命中，其他槽独立，空提交无动作。同一触发器多条登记逐条有结果，动作脚本检查两个字符串及内部事件 ID。
- 验证禁用门、动作失败仍恢复上下文、外层读回恢复及调用参数错误。复跑聊天登记、通用触发器和计时器定向套件及 headless `cargo check`。

## 窗口输入交接

```rust
TickExecDomain::emit_player_chat(
    &mut self,
    program: &CompiledProgram<'_>,
    sender_slot: i32,
    text: &str,
) -> Result<PlayerChatReport, PlayerChatError>
```

- 传入该 `TickExecDomain` 中完成初始化和登记时使用的同一编译程序、宿主已确认的发送者槽和提交文本。`sender_slot` 使用 `Player(slot)` 的现有产品槽域 `0..0x1000`，上游负责确定发送者。提交文本按原样 UTF-8 比较，大小写和空格均参与比较。空提交返回空结果。已解析的空登记串匹配任意非空提交。
- `PlayerChatReport { sender_slot, matches }` 中每条 `PlayerChatDispatch` 包含 `registration_seq`、`trigger`、`pattern_id`、`outcome: DispatchOutcome` 和 `action_runs: Vec<(u32, Result<VmExit, VmError>)>`。每个文本命中占一条，含同一触发器的不同登记和被触发器门拦下的命中。登记快照按登记序同步派发，回调新增的登记从下次调用起参与匹配。动作错误留在对应 `action_runs`，条件错误沿 `fire_trigger` 的既有处理计为失败并记入 `ConditionRun` journal。
- `InvalidSenderSlot` 拒绝槽域外输入，`MessageContainsNul` 拒绝含 NUL 的提交，`MissingMatchArguments` 指本槽登记缺聊天实参，`PatternUnavailable` 指登记串为零句柄、不可解析或含 NUL。登记目前只存数值句柄，零值可能是 `null` 或同名符号索引 0，故显式拒绝该歧义。错误在脚本运行前返回，`MissingMatchArguments` 和 `PatternUnavailable` 带登记序，后者另带原句柄。空消息只检查输入域，跳过登记解析。
- 运行期匹配串用 `TickExecDomain::string_text` 解码，提交文本按 VM 拼接相同的字面量优先规则复用符号 ID，再查建运行期串堆。两个聊天文本 native 分别读回全文和本条登记原串。脚本回调窗口的 `GetTriggerPlayer` 在槽 3 原版映射取证前返回结构化拒绝。回调返回后恢复外层事件码、源对象和槽上下文，包括 VM 返回错误的路径。

## 验证结果

- `cargo check -p war3 --no-default-features --lib` 退出码 0，保留已有 `WtsTable::into_entries` 未使用警告。
- `cargo test -p war3 --no-default-features` 仅选定以下目标，退出码 0，共 83 通过、0 失败。`player_chat_e0263_e0327` 3、`trigger_journal_e0211_e0231` 6、`trigger_events_e0211` 11、`jass_trigger_e0211` 9、`battle_player_trig_geom_e0327` 7、`timer_clamp_e0264` 3、`player_result_e0266` 4、`jass_tick_exec_e0211_e0231` 40。聊天用例验证了两种文本拼接读回、字面量直接比较、动作顺序、禁用门和 VM 错误后的外层上下文。
- 在多窗口主目录执行定向验证。全量未跑（多窗口令）。
