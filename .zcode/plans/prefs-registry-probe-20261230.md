# 偏好数值注册表直读探测（2026-12-30）

- 状态：已完成并通过定向验证，认领释放；基点 db679cd3e81c。
- 目标：消费 E-0161 面②，为偏好系统补上 FUN_6f023cc0 的数值探测分支，读取注册表成功状态而非缓存值；不接硬件质量档位推断。
- 身份：War3.exe SHA-256 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2；Game.dll e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a，动前 Get-FileHash 实核。
- 证据与依赖：E-0161 面②（FUN_6f023cc0，Ordinal_501/503 构键，型0 调 Ordinal_423，零缓存写）；原始 out-20261111235239-e161b-fn3cc0-kvp4.json 已解析 content[].text/normalized_result，E-0161 摘要 e0161-prefs-residue.txt；E-0032/E-0036 提供编入表，E-0038/E-0218 提供已有注册表后端。E-0184 事实⑤型1直通仍沿留，不消费。
- 契约先行：数值 ID 每次按原表子键/值名调用后端；Some(0) 仍成功，None 为读取失败；不取默认、不读缓存、不回存、不写注册表。字符串 ID 和越界 ID 返回结构化未支持错误且零 I/O（Rust 安全边界，不冒充原版越界语义）。
- 复用：已查 CONVENTIONS 与 prefs 调用点；复用 static_entry/StaticEntry::registry_key/ValueKind/RegistryStore::read_int，无新表、无新后端。无命中 O-ID 的架构变更。
- 范围：prefs/runtime.rs 的独立数值探测入口和错误；prefs.rs 旧未决注释纠正；新定向测试 prefs_registry_probe_e0161；E-0161 消费注记和 TR-PREFS 当前导航。先前 WTS 候选阻塞见 selection-name-wts-20261230.md。
- 验收：67 数值项按 Video/Sound/Gameplay/Misc 四个数值子键独立预期路由；成功/零值/负值/失败；后端改值后重复读取；已缓存与空缓存均不变；12 字符串项和越界零 I/O。复用 tests/common 的 sha256，按 CONVENTIONS 先 LF 归一再钉证据摘要。
- 未决：字符串分支返回值、硬件探测接线、真实原版注册表 I/O 时序仍沿留；本轮零 REA job，零原版运行/attach，零真实注册表写入。
- 验证结果：以下命令均退出 0；全量未跑（多窗口令）。共享 target/debug 的依赖 DLL 链接被占用，本轮使用项目内独立 target 子目录，不清理共享缓存或终止共享进程。测试编译有 game_client 既有 12 条警告，未扩大修复范围。
  - `cargo test --offline -p war3 --test prefs_registry_probe_e0161 --test prefs_runtime_e0036 --test prefs_runtime_e0036b --test prefs_e0032 --target-dir target/prefs-registry-probe-20261230`：4+10+2+6=22 passed；日志 `.local/prefs-registry-probe-20261230/tests.log`。
  - `cargo test --offline -p war3 --test prefs_registry_probe_e0161 --test evidence_index_format --target-dir target/prefs-registry-probe-20261230`：摘要 LF 归一后复跑，新套件 4 passed，索引 6 passed；日志 `.local/prefs-registry-probe-20261230/final-tests.log`。两批共 28 项不同测试通过。
  - `cargo check --offline -p war3 --lib --features win32 --target-dir target/prefs-registry-probe-20261230`：通过；日志 `.local/prefs-registry-probe-20261230/check-win32.log`。
  - `python -I evidence/parsers/probe_e0161_prefs_residue.py`：43/43，摘要哈希不变；日志 `.local/prefs-registry-probe-20261230/evidence.log`。
  - `rustfmt --check --edition 2021 --config skip_children=true crates/war3/src/prefs.rs crates/war3/src/prefs/runtime.rs crates/war3/tests/prefs_registry_probe_e0161.rs`：通过。
