# 任务记录：偏好保存路径对账＋sink 替身契约套件（PREF-SAVE-W，2026-12-10）

## 目标

核对「Options OK → save_prefs_all → RuntimePreferences::save_to_registry → RegistryStore」偏好保存链各层既有断言面，用实现 `RegistryStore` 的记录型内存替身补齐缺失的 store sink 层回归：验证实际保存入口收到的选择器展开、写入次数与整数/文本值；替身注入单项写入失败时按**当前接口契约**检查后续写入（不自行定义失败后的重试/退出保存/自动保存行为）。无可复现产品缺陷，交付缺失回归与对账。

## 证据 ID 与依赖

- 消费证据（零新 REA job、零新 E-ID）：**E-0032**（写侧 `FUN_6f025550` 先读缓存→Ordinal_426/425、哨兵 0x4f/0x50、键构造；docs/evidence/e0032.md）、**E-0036**（79 项编入表＋运行时缓存/装载/保存；docs/evidence/e0036.md）、**E-0204**（运行期实验④＋2026-12-07 增补：未决② 静态触发面定案——Options OK 链单写站 0x6f29b620／boot 布防超时上下文 FUN_6f027700 尾部全量保存；退出不保存；docs/evidence/e0204.md）、**E-0337**（消费注记二 2026-12-09：PrefSaveBroadcast→save_prefs_all 落码边；docs/evidence/e0337.md）。
- 目标哈希核对（AGENTS 每窗动前）：testdata/WarcraftIIIFrozenThrone `War3.exe` sha256 `487622dfee…5e0f2`、`Game.dll` sha256 `e04d1716…0c3a`——与 docs/EVIDENCE.md 基准身份表逐位一致（本窗动前实测）。
- 本窗纯静态＋内存替身：零 War3.exe 启动/attach、零真注册表写入、零视觉判读、零 REA job。

## 对账：两层之间已有断言面

链路：Options OK→`EventRuntime::options_ok()`（`PrefWritten` 写集＋`PrefSaveBroadcast` 尾广播）→menuflow `pump_batch` 边沿（`save_prefs` 逐 id＋`save_prefs_all`＝`Selector::All`）→`RuntimePreferences::save_to_registry`→`RegistryStore` sink。

| 层 | 既有断言 |
|---|---|
| 事件面（evtrt） | `menu_options_ok_write_e0337` S1/S2/S4：确认零偏好写、OK 五连写＋广播序（写站→广播→音频）、无行广播恒发、缓存随写 |
| 逐 id 落盘边沿 | `game_client_menu_mouse`：stdout `PREF-SAVED id=.. store=memory`（写集六 id）＋Cancel 零 `PREF-SAVED`（**stdout 级，非 store 级**） |
| prefs 层（store 级） | `prefs_runtime_e0036`：`save_all_writes_each_entry_once`（79 次、67/12、两处 contains）、单 id 物化、选择器哨兵 |
| **缺口（本窗补）** | ①Selector::All **全序转写**（id 升序逐键逐值，非 count+contains）；②保存侧**零注册表读**；③**单项写失败注入**契约（失败后续写继续/总次数与序不变/仅选择器错误上浮） |

另有观察面缺口（不属本刀）：menuflow 广播路 stdout 行 `PREF-SAVE-BROADCAST store=.. selector=all` 无测试断言（`save_prefs_all` 为私有、`MenuRuntime` pub(crate)，集成测试不可达；runtime.rs 本窗只读）——登记沿留，不强行造承载体。

## 改动（写集）

1. **新增** `crates/war3/tests/prefs_runtime_e0036b.rs`（E-0036 增补 b，PREF-SAVE-W，2026-12-10）：
   - 记录型替身 `RecordingStore`（impl `RegistryStore`）：全序记录每次调用；`fail_write_index` 注入第 N 次写失败（调用仍记录、快照不落值）。
   - W1 `save_all_transcribes_every_entry_in_id_order`：输入=空缓存＋覆盖写集 {id0=1280, id5=42, id47=6113}＋{id64="soldier", id70="Maps\\(4)Cemetery.w3m"}；预期=79 次调用全写零读、id 0..=78 升序、键=`ENTRY_DATA[i].registry_key()`、值名=表项名、值=覆盖或物化默认（机械取自 ENTRY_DATA，期望值不取自实现输出）、`Ok(())`、未物化项默认随保存物化（id1=600、id65=""）。
   - W2 `save_all_continues_after_single_write_failure`：输入同 W1＋`fail_write_index`=首个文本写调用位（机械取位=id50 ammstyles）；预期=返回 `Ok(())`（写侧不消费写入返回值，仅选择器错误上浮——e0032 写侧＋prefs/runtime.rs 契约注）、总写次数仍 79、调用序与 W1 期望全序全等；**不定义**失败后的重试/中止/退出保存/自动保存。
2. **注记** `crates/war3/src/glue/pageface.rs` 屏 3 runtime_faces：原「写链形状在档，实际 IO 产品实现沿留」更新为「写侧承载已落（E-0337 消费注记二；sink 契约面=prefs_runtime_e0036b 套件）；真注册表 I/O 运行期验证沿留」；hole 指向 E-0005/E-0184＋E-0204（真机 I/O 未决①③＋FUN_6f027700 启动调度分发条件沿留）。Pending 状态维持（真机验证未做，不折算还原完成）。
3. **消费注记** `docs/evidence/e0204.md`（链路对账＋套件登记＋pageface 同步＋DEVCOL 处置接替）。
4. **索引联动** `docs/EVIDENCE.md` E-0204 行：开发列 `未开发（偏好注册表写侧可写；详见档）`→`部分（写侧承载消费=E-0337 消费注记二；e0036b 契约套件；真机 I/O 沿留）`（45 字，锁内）；增补列加 token `；消费=e0036b（12-10）`。登记时工作树 EVIDENCE.md 已无他窗未提交改动（滚动条窗已收口 b1610eaa），diff 恰为本窗一行增量，按 window_stage 提交。

## 未决项

- **E-0204 启动调度触发条件（单独记录，本窗不闭合）**：boot 布防超时上下文 `FUN_6f027700` 的 EvtSched 分发条件（超时到期 vs 显式键查询）沿留运行期面——E-0228 观测（菜单空闲 key=1 恒 state 0 armed 未分发）与 E-0204（裸启 HKCU 零写入）均未触发该 handler。建议探针＝FUN_6f0578d0 查询体 callers＋键 1 查询站，归他机或后续取证窗。
- E-0204 未决①③不变：①Storm!425 第三实参 0x4 hive 语义；③运行期缓存面（进程内 TSHashTable）。
- 真注册表 I/O 运行期验证（HKCU 写面落值/回落序）＝真机验证窗（本机禁启动）。
- menuflow 广播路 stdout 断言缺口（见对账表）＝沿留观察面；再入场条件＝runtime.rs 可写窗口或 game_client 套件增补刀。
- win32 写侧 `RegCreateKeyExA` samDesired `0x20006` 边界（windows-sys feature 门）＝win32_registry.rs 既有登记，本窗未触及。

## 验证结果（定向；全量未跑（多窗口令 2026-12-05））

- `cargo test -p war3 --test prefs_runtime_e0036b`（新套件）：**2 passed / 0 failed**。
- `cargo test -p war3 --test prefs_runtime_e0036 --test menu_options_ok_write_e0337 --test prefs_runtime_e0036b`：**10 + 4 + 2 全绿**（0 failed）。
- `cargo check -p war3 --lib`：EXIT=0（29 条 lib 警告为存量＋他窗在途 render 面，非本刀引入——pageface.rs 零告警；本窗验证在共享树上跑，树内另有他窗在途 render/quad.rs、render/texture.rs 未提交改动，与 prefs 域零交叠）。
- `cargo test -p war3 --test evidence_index_format`：**6 passed / 0 failed**（E-0204 行新格过锁；开发列 45 字/增补列 56 字均在限内）。
- `rustfmt --check`（pageface.rs＋prefs_runtime_e0036b.rs）：零 diff。

## 提交

- 提交前跑 `python -I scripts/window_stage.py sentinel --fix`（开工时已跑，SENTINEL: clean）；经 `scripts/window_stage.py commit` 提交，文件清单=上述写集五件；提交后 `git show --stat` 回读核对文件数与归属。
