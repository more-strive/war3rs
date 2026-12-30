# 存档块写入校验修正（2026-12-30）

- 状态：已完成并定向验证，写码前契约已登记；基点 `70deb886ce2bc13cfb9855c8824f25a8fbcc0e99`。
- 目标：消费 TR-SAVE 的 E-0092 后继行为面，修正写会话与实际存档入口的双校验域，去掉上层传入任意校验值的接口。
- 证据：E-0092 增补取证注记（2026-12-21）结论②，E-0080 块写入器 `FUN_6f2f2a80`，E-0082 CRC32/折叠原语，E-0119 事实②载荷长度恢复口径。War3.exe SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、Game.dll SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 本轮重新实算一致。
- 资源/REA 依赖：复读 `evidence/raw/out-20261110141015-e80a-session-aklk.json` 的 `content[].text` JSON / `normalized_result`，目标项 status=ok、5/5 成功；复读 `probe_e0092_open_ev.py` 的 S2 机读断言与 `e0092-open-ev.txt`。摘要 LF SHA-256 `d461898f23ff1246fab36c9921c2955c1624da28573b3b6e45b7d2fb7f686744`；原始结果 LF SHA-256 `a651b3f00eee74f98812c7a761cb1f5d0b071a61e2d71040215f460a683a37ec`。零新 REA job、不运行/attach 原版、无新资产依赖。
- 公共项检查：重读 AGENTS、PROJECT、EVIDENCE、TRACKS、CONVENTIONS 与 ARCHITECTURE_OPTIMIZATION；复用 `save::crc32`、`ChunkHeader::checksum_fold/encode`、`SessionSeqCounter` 和既有中继/分块入口。`ChunkHeader::with_folds` 保留低层折叠构造用途；真实写入统一经按载荷构造的新方法。测试复用 `tests/common::sha256`。O-8：新增测试置于既有测试目标的子模块，避免增加链接目标；无其他命中优化候选。
- 文件范围：本任务记录、TR-SAVE 认领/可写刀/前沿、E-0092 消费注记及索引短引用；`save.rs`、`save/{format,write,content}.rs`、`save/content/{archive,codec}.rs`；`tests/save_write_session_e0092.rs` 及其 `checksum.rs` 子模块；`tests/save_restore_p2.rs` 的调用接口迁移。其他窗口改动不卷入。

## 写码契约与验收输入/预期

1. `kind=payload.len() as u16`，`seq` 仍由既有会话计数器分配。先编码 `{kind,seq,0,0}` 的完整 8B 头，计算其 CRC32；另对完整载荷算 CRC32；最后各折叠低高半字异或，写入头 +4/+6。两槽均清零参与首域（raw 的 dword 清零），不能只清第一半字或先写载荷校验再算块头。
2. 写会话从载荷自行计算校验；存档内容入口直接调用它。保留现有成功中继/偏移/计数及关闭会话拒绝语义。低层大于 0xFFFF 仍按原长度全量校验和中继、kind 仅低16位；内容层继续按 0xFFFF 分块。
3. 固定验收向量由 Python 标准库 `zlib.crc32` 独立计算，输入为空、`a`、`abc`、`123456789`、0..255、65535/65536 个 0xa5；序号覆盖 0/1/2/0xabcd/0xffff。固定值写入测试，不从产品输出反取期望。
4. 会话验收覆盖同长不同载荷（首槽相同/次槽不同）、同载荷不同序号（首槽改变/次槽相同）、0xffff→0 回绕、关闭后无副作用，以及真实 `write_savegame` 两块输出的独立校验与既有模型读回环。
5. 定向验证：`save_write_session_e0092` 新旧测试、`save_write_orch_e0092`、`save_e0082`、`save_e0112`、`save_restore_p2` 与证据索引格式；触及 crate lib check；E-0092 已有静态探针复核。仅改动 Rust 文件 rustfmt。**全量未跑（多窗口令）**。

## 未决与边界

- 本刀完成写侧校验域；读侧现仅回显校验。E-0092 ②给出写域，尚未给出存档读取拒绝分支的顺序、错误和状态副作用，不据写端推造读端策略，另列取证入口。
- 原版档级头、真存档语料、内容帧/压缩泵、+0x54 宽度张力与 AsyncFile 运行期时序沿留；现有内容回环是 Rust 模型容器验证，不宣称原版存档兼容验收完成。

## 验证结果

- `cargo check -p war3 --lib --target-dir target/prefs-registry-probe-20261230`：exit 0，dev profile 11.55s。
- `cargo test -p war3 --target-dir target/prefs-registry-probe-20261230 --test save_write_session_e0092 --test save_write_orch_e0092 --test save_e0082 --test save_e0112 --test save_restore_p2 --test evidence_index_format`：exit 0，6 套件 **52 passed / 0 failed**（session 13、orch 10、CRC 8、read 7、restore 8、index 6）。新增 6 测覆盖证据输入/活档字节、7 组固定向量、两域独立、完整超长载荷中继、关闭无副作用和实际存档入口跨块模型回环；既有回绕测补校验断言。测试输出另有既有 `game_client` 与 `save_restore_p2::CardSource` 未用项警告，本刀无关面未改。
- `python -I -X utf8 evidence/parsers/probe_e0092_open_ev.py`：exit 0，**SELF-CHECK 200/200 ALL PASS**；摘要 SHA-256 与登记一致。纯静态复核，零新 REA job。
- 仅本刀 9 个 Rust 文件 `rustfmt --edition 2021 --config skip_children=true` 通过；证据索引改动后补跑格式套件 **6/6** 通过；定向 diff 审查及 whitespace 检查通过。
- **全量未跑（多窗口令）**；没有运行/attach 原版，没有原版真存档兼容验收。

## 实现与复用收尾

- `ChunkHeader::for_payload` 复用 `save::crc32`、`ChunkHeader::encode/with_folds/checksum_fold`；`WriteSession::write_chunk` 去掉外部校验参数，实际 `write_savegame` 分块入口统一委托本件。既有序号/中继/计数/关闭语义保持。
- 新测试复用 `tests/common::sha256` 与父套件的哈希门 `game_dll`，放在既有测试目标子模块（O-8）；无新增 Cargo 测试二进制。独立逐位 CRC 仅作测试 oracle，与产品表驱动算法不同；公共测试目录检索未命中 CRC helper。
- 已查既有域内公共项，行为无需新抽象；本刀未发现新的架构优化候选。读侧拒绝语义、真档与运行期余项见上节，未越界实现。
