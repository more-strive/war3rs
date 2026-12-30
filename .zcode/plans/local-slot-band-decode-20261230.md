# 本地开局槽带解码

## 认领与验收

- 本轮归属为 `glue/w3gs/tcp.rs`、`glue/w3gs/tests.rs` 和 `game_client/local_match.rs`。目标是从同一次解码取得槽记录和容量，避免调用方以输入末字节替代容量字段。
- E-0342 K1/K2 的序列化和读回契约是 1 字节条数、每条 9 字节、4 字节种子、1 字节布局和 1 字节容量。参照 E-0342 M 的 25 字节槽带与 N 的 97 字节槽带核对长度。基线 War3.exe 与 Game.dll 的 SHA-256 均和证据索引一致。
- 查过 `docs/CONVENTIONS.md` 的公共项与有意不合并项，复用 `SlotRecord9B::decode`、`decode_slot_data` 的现有字段偏移和 `validate_slot_records`。已有 LAN 读法继续接受完整前缀；本地入口读取解码出的容量。验收覆盖容量与条数不同、输入尾随额外字节、截断和正常开局。
- 正式自定义地图开局仍由 E-0342 N / E-0344 P5 的地图专属输入和运行期数据决定。此项工程维护无需现场原版运行、额外资产或新 REA job。

## 结果

- `decode_slot_record_band` 返回槽记录、种子、布局和容量。`LocalMatchSetup` 使用解码结果校验容量，原 `decode_slot_data` 继续供 LAN 调用方读取既有三字段结果。
- 定向回归 `glue::w3gs::tests` 16/16、`world_entry_e0231` 19/19、`game_client local_ready_product_entries_three_maps` 5/5。三图回归启用 `WAR3_REQUIRE_DOTA_CORPUS=1`，确认 Booty Bay 两路走时，Lost Temple 与 DotA 两路仍停在 `WorldInitialized`。
- `cargo check -p war3 --lib --bin game_client` 通过，有 12 条既有客户端警告。由于共享 `target/debug` 的编译依赖被占用，定向验证使用 `target/local-slot-band-decode-20261230`。E-0342 既有解析器 `--check` 通过 191 个 PE 字节窗和 3 个派发项。全量未跑（多窗口令）。
