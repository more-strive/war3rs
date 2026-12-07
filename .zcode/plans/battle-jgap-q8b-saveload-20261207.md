# JGAP-EV Q8B 存读档交界消费窗（对局线 R148 认领，2026-12-07）

## 目标

消费 `evidence/summaries/jgap-ev-static.txt` §Q8「存读档交界」（R134 只消费了同节 VersionSupported 半边，本窗补另一半）：
①FUN_6f1da950 门模型落码；②ReloadGameCachesFromDisk 站（0x6f1f2c47）具名拒臂按全体升级；
③其余六站查库定谳归属并按证据落码/站级登记。纯消费：零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID。

## 证据 ID 与依赖（查库先行，零重复取证）

- E-0319 增补（JGAP-EV，2026-12-06 取证窗）：`docs/evidence/e0319.md` L118-126——门体定性勘正（未决⑤）＋七站清单＋ReloadGameCachesFromDisk/SaveGameCache 两全体。
- 摘要：`evidence/summaries/jgap-ev-static.txt` §Q8（门 10 条 disasm L1042-1051、reload 全体 L1055-1083、SaveGameCache 全体 L1089-1116、七站行 L1053）。
- 门函数体在档：`evidence/summaries/e0213-camera.txt` L1527-1543（FUN_6f30e910＝[session+0x2288] ∉ {'LOOP' 0x4c4f4f50,'NONE' 0x4e4f4e45}→1）；`evidence/summaries/e0213-state.txt` L1931-1938（FUN_6f30e9a0＝[session+0x610]==1）。
- 七站 containment＝`evidence/summaries/e0211-natives.txt` Game.dll 行块（CopySaveGame 0x6f1db9f0/LoadGame 0x6f1f0630/ReloadGameCachesFromDisk 0x6f1f2c40/RemoveSaveDirectory 0x6f1f2e10/RenameSaveDirectory 0x6f1f3010/SaveGame 0x6f1f36d0/SaveGameExists 0x6f1f37c0；SaveGameCache 0x6f1f3790 不在七站列）。
- 门输入窄会话模型（M2-W 沿守）：`crates/war3/src/script_runtime/tick_exec/state.rs` L330-352（session_not_networked＝FUN_6f30e910()==0 面向、session_not_replay＝FUN_6f30e9a0()==0 面向）；[+0x610] 极性跨域未决沿 e0264d S4.8 R5（本窗不裁）。
- E-0328 存读档族现状：`crates/war3/src/world_runtime/misc_ui_flow/flow_save.rs`（SaveIoEvent/SaveIoKind）＋`crates/war3/src/script_runtime/misc_ui_flow_natives/flow_save.rs`（save_game 已有门、load_game 无门、disk_bool 无门、copy_save_game 无盘门）＋`crates/war3/src/script_runtime/cache_hashtable_natives.rs`（gc_boundary 具名拒）。
- E-0278 面①（FUN_6f30e9a0 同体全局门）：`docs/evidence/e0278.md` L36。

## 证据契约（写码前钉死）

- **C1 门模型**：`FUN_6f1da950` 10 条（jgap-ev-static L1042-1051）＝call FUN_6f30e910/test/jne 同目标→call FUN_6f30e9a0/test/jne 同目标→mov eax,1/ret；L: xor eax,eax/ret。转录为 `disk_io_gate(single_player_gate, replay_active_gate) -> bool { !(a||b) }`；输入＝两门返回≠0，产品经 multiplayer/replay 窄输入（M2-W 单一真相，不建第二载体）。
- **C2 七站 containment**：站址∈[入口, 次入口)；测试机械解析摘要行＋natives 表对拍。
- **C3 reload 全体**（Q8 L1055-1083）：门 0→`pop esi; ret`（eax=0）＝返 false、零交界事件；门过→FUN_6f1c3170(host)→尾跳 FUN_6f226c50＝push 1;call FUN_6f21a330;ret（深体 E-0080/E-0092 沿留）＝交界事件＋具名结构化拒。
- **C4 SaveGameCache 全体**（Q8 L1089-1116）：解析 FUN_6f1cf890 null→静默返 false、零交界事件；过→交界事件＋写档核 FUN_6f2293b0 深体沿留拒（头站录像门在核内，不经 FUN_6f1da950——旧 RELOAD_CACHES_GAP 文案「读档体 FUN_6f1da950 未展开」随未决⑤勘正废止）。
- **C5 六站门接线**（站级）：LoadGame(+0x1e)/SaveGameExists(+0x17)/RemoveSaveDirectory(+0x17)/RenameSaveDirectory(+0x1b) 站近入口→盘门置路径检查前；SaveGame(+0x17) 沿 E-0328 已落门序（门→路径→锁）不改；CopySaveGame(+0x11b) 站深于 E-0328 窗/计数门→盘门居末。逐站门序（reload 除外）未逐字节＝沿守注记；门拒语义（返 false／void 静默）按 reload 全体同形转录＋gate_reject 事件照录。

## 实现范围（本窗文件面）

- `crates/war3/src/world_runtime/misc_ui_flow/flow_save.rs`：`disk_io_gate` 纯函数＋`DISK_IO_GATE_SITES` 七站表（沿守增量）。
- `crates/war3/src/script_runtime/cache_hashtable_natives.rs`：gc_boundary 拆两臂（C3/C4）＋gap 文案勘正。
- `crates/war3/src/script_runtime/misc_ui_flow_natives/flow_save.rs`：六站接线（C5）＋save_game 走 disk_io_gate 单一源。
- `crates/war3/src/script_runtime.rs`＋`crates/war3/src/world_runtime/cache_hashtable/gamecache.rs`：模块/事件 doc 注释同步新语义（消费中发现的旧注释勘正，零行为改动）。
- 套件：`battle_cache_hashtable_e0319.rs`（翻面＋新 Q8B 面）、`battle_misc_ui_flow_e0328_bridge.rs`（增臂）、`native_coverage_audit_e0211.rs`（E-0319 族锁 120 Ok＋2 拒→121＋1，开工时该文件无他窗在途改动）。

## 号位

开工（HEAD=c2388135 末节 R147）认领 R148；班中 HEAD 两度前移——BOOLEXPR-EV3 续刀窗（5bf55d41）先落保号 R148、HUD-EV5 取证窗（dda6e66c）再落保号 R149→本窗两轮让号实取 **R150**（blob 构造前重读 HEAD=dda6e66c 末节=149 核定；本窗 R148/R149 认领均未落任何提交，让号干净）。

## 验证结果（聚焦口径，实际输出）

- 环境：主目录 lib 班中被他窗在途 menuflow 域中间态挡编译（`menuflow/runtime.rs` E0061/E0382，不在任何在途窗清单＝归属不明不代修）→隔离树 `.local/q8b-iso/`（git archive HEAD=c2388135＋本窗 8 文件叠加、独立 target、testdata Junction）取数；中途 LNK1104 一轮 `--no-run` 收敛；HEAD 班中两移均为纯文档提交（零 crates）＝隔离树代码态与提交态等价。
- 终态四套件（iso-final2.log，EXIT=0）：`battle_cache_hashtable_e0319` **9 passed / 0 failed**（含新测 `q8b_saveload_gate_stations_and_early_exits`＋h6 交界事件序不变＋`all_122` 翻面 126 Ok＋1 拒）；`battle_misc_ui_flow_e0328` **31/31**；`battle_misc_ui_flow_e0328_bridge` **14/14**（门拒臂＋38 事件序钉）；`native_coverage_audit_e0211` **15/15**（E-0319 族锁 121 Ok＋1 拒）。合计 69 测 0 红。
- `cargo check -p war3 --all-targets` EXIT=0 零错误（隔离树 iso-check.log）。
- rustfmt 八触及件 EXIT=0，LF 全保持（`git ls-files --eol` 逐一复核）。
- `evidence_index_format` blob 置入隔离树工作树实跑 **5/5 EXIT=0**。
- 首跑两红均为测试侧笔误当场修正（套件元组解构位序错；bridge 事件计数 37→38 漏数 multiplayer LoadGame 臂）＝期望笔误非产品行为。
- 全量未跑（多窗口令 2026-12-05）。

## 未决项（沿留登记）

- U-Q8B-1：六站（reload 除外）门序与门拒后返回值路径未逐字节（reload 全体同形转录，沿守）。
- U-Q8B-2：[CNetSession+0x2288] tag 域全谱与 [+0x610] 极性＝E-0213/E-0231/E-0264d R5 跨域沿留（产品窄输入不裁极性）。
- U-Q8B-3：写档核 FUN_6f2293b0／重载核 FUN_6f21a330 深体（E-0080/E-0092 格式映射）沿留；SaveGameCache 写核头站录像门 FUN_6f30e9a0 的门拒返回路径在深体内（未逐）。
- U-Q8B-4：FUN_6f1c3170（host 取值）与 FUN_6f1cf890（gamecache 解析）真体站级沿留（产品经句柄域承载）。

## 验证（聚焦口径）

battle_cache_hashtable_e0319＋battle_misc_ui_flow_e0328＋battle_misc_ui_flow_e0328_bridge＋native_coverage_audit_e0211＋cargo check -p war3 --all-targets＋rustfmt 触及件。全量未跑（多窗口令 2026-12-05）。

## 验证环境（班中补记）

- 开工后班中，主目录 lib 被他窗在途挡编译：`menuflow/runtime.rs` E0061（方法 5 参实供 3）/E0382（`brush` move）——该文件不在任何在途窗清单（四窗文件面均不含 menuflow），归属不明＝当他窗在途不代修（纪律），改走隔离树取数（R142/R146 先例）：`.local/q8b-iso/`＝git archive HEAD=c2388135＋本窗 6 触及文件叠加、独立 target、testdata Junction。
- 本窗 `cargo check -p war3`（开工时主目录尚可编）EXIT=0、触及文件零警告；六触及件 rustfmt EXIT=0、LF 全保持。
- 套件首跑暴露测试侧元组解构位序错（`DISK_IO_GATE_SITES` 为 (名,入口,站)，测试按 (入口,名,站) 解构）＝当场修正重跑，非产品行为问题。
