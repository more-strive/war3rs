# MPQ 压缩扇区表截断错误面任务记录（E-0006/0007/0043/0237 消费；2026-12-02）

- **目标**：让通用 MPQ 读取器（`Archive::read_file`）在压缩扇区表被截断或扇区偏移越界时返回可诊断的 I/O 错误，不再切片 panic；同时保持有效归档读取结果不变。
- **证据 ID / 依赖**：E-0006（Storm 双表解密、`0x200` 标记分发读序）、E-0007（文件密钥/扇区加密、表 key−1）、E-0043（分发表、`0x01000000` 单块单元、`0x04000000` 扇区 CRC 表体）、E-0237（Huffman/ADPCM 链与错误面）。零新 REA job；零原版启动/attach。
- **基准核对**：`War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，与 `docs/EVIDENCE.md` 基准身份一致；四档 MPQ 语料与 E-0130 名单（`evidence/summaries/e0130-mpq-effective.txt`）在档。
- **开工基线**：`HEAD = f2339ee0`（第 86 轮 M17），`sentinel` clean。

## 现象（最小合成归档复现）

`Archive::read_file` 压缩扇区分支读取 `raw`（长 = `block.disk_size`）后直接 `&mut raw[..tbl_len]`（`tbl_len = 4*(n+1)`）。当 block 表登记的 `disk_size < tbl_len`（扇区表截断）时，该切片越界 panic；其后的「`end > raw.len()`」偏移校验发生在切片之后，覆盖不到这一步。物理文件在扇区数据中途截断时，`read_exact` 返回的底层错误也缺读取上下文。

## 修复实现

1. `crates/war3/src/mpq/mod.rs`（唯一行为改动处）：
   - `read_exact` 包 `map_err`，错误串带 `offset`/`disk_size`（物理截断可定位）。
   - 切片前新增守卫：`tbl_len > raw.len()` 时返回 `Err`，错误串带扇区数 `n`、所需表长、盘上长度、`offset`、`disk_size`；不改变有效归档的读序与解码分发。
2. `crates/war3/tests/mpq_sector_table_truncation.rs`（新独立测试文件）：
   - 自造字节最小合成归档（头 32B＋hash 表 4 槽＋block 表 1 条＋文件区@112），双表按 Storm 同款 key 加密；测试侧 `Encryptor` 按写侧「`ch` 用明文推进」口径生成密文，并在构造时用产品 `CryptTable::decrypt` 自校验往返一致。
   - 四条验收：有效扇区逐字节读出；`disk_size < tbl_len` 返回「扇区表截断」`Err`；物理文件截断返回「扇区数据读取失败」`Err`；偏移越界返回「扇区表边界越界」`Err`。

`Archive` 公共接口、标记分发（`decompress_marked`/`CHAIN_ORDER`）、单块单元与密钥规则均未改动。

## 验证实测（2026-12-02）

- 新套件 `mpq_sector_table_truncation`：**4 passed / 0 failed**（有效读出、表截断、物理截断、偏移越界）。
- 指定既有套件：`mpq_header` **2/2**、`mpq_e0043` **5/5**、`mpq_e0237` **7/7**（E-0130 名单与 `war3.mpq` 均在档，**全量音频未跳过**）。
- 有效归档回归：`mpq_e0006` 3/3、`mpq_e0007` 2/2、`mpq_e0025` 1/1、`mpq_e0093` 14/14、`mpq_chain_e0110` 16/16、`mpq_chain_baseline_e0093_e0098` 7/7、`mpq_effective_e0130` 1/1（31.85s）——合计 **62/62**，读取结果未变。
- `cargo check -p war3`：**EXIT=0**（仅既有警告，无本刀新增）。
- `rustfmt --check` 新测试文件：exit 0；`mpq/mod.rs` 本刀改动符合格式（全文件 `rustfmt --check` 会递归触及其他窗口既存的 `huffman/distributions.rs` 排版差异，非本刀面）。
- `./war3rs.ps1 test`：**EXIT=1**——`-p war3 --lib` **713 passed / 2 failed**，失败项 `harness::json::tests::parse_hex4_rejects_signed_and_nonhex`（`json.rs:468`）与 `harness::json::tests::parse_int_rejects_leading_zeros`（`json.rs:455`）。归属：其他窗口在途改动（工作树 `crates/war3/src/harness/json.rs` +92 行、`war3rs.ps1`/`war3rs.sh` 亦有未提交改动；基线 `f2339ee0`），与本刀（仅 `mpq/mod.rs` + 新测试）无关；cargo 在 lib 目标失败后未继续后续目标，需整体验证窗口在其改动收口后复测。
- **语料跳过项**：本刀定向与回归套件无跳过；`mpq_e0237` 全量名单与四档语料在档，全部执行。

## 未决 / 移交

- `harness::json` 两例失败交其他窗口/整体验证窗口复测，本窗不改其文件。
- 扇区 CRC（`0x04000000`）仍按既有口径只读前 `n+1` 个偏移项（`tbl_len = 4*(n+1)`），CRC 尾部 dword 不参与偏移读取，本次未改变。
- 本刀属错误面健壮性修复，不新增原版行为证据；E-0006/E-0007/E-0043/E-0237 的读序事实未被修改。
