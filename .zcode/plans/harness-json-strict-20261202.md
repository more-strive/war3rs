# TR-HARNESS 写码窗：harness JSON 整数与 Unicode 转义收紧（2026-12-02）

## 目标

收紧 `crates/war3/src/harness/json.rs` 的通用 JSON 整数与 `\uXXXX` 转义校验，使场景脚本与结果记录尽早报告格式错误。使用 E-0107 既有严格整数子集作为契约：i128 域、拒浮点/指数、无前导零（`-0` 合法）、完整转义含代理对、BTreeMap 键定序、确定性序列化、零第三方依赖。保持公开 API 不变。

## 证据与基准

- 证据 ID：E-0107（F-HARNESS-REC 动态验证 harness 首版）；详情档 `docs/evidence/e0107.md`「依赖纪律：war3 harness 零第三方 JSON」与「交付③」。
- 契约来源：E-0107 详情档第 42–45 行 + `crates/war3/src/harness/json.rs` 文件级注释与 `parse_int` 原注释；RFC 8259 严格子集（整数 i128 拒浮点、四位十六进制转义含代理对）。
- 二进制哈希复核（本窗开工实算，与 `docs/EVIDENCE.md` 基准逐字一致）：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe` = `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `testdata/WarcraftIIIFrozenThrone/Game.dll` = `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- 资源/REA 依赖：零。本窗只用合成 JSON 字面量，不投新 REA job，不启动或 attach War3.exe，不读取原版资源。
- 基点：开工 `f2339ee05749c9d75e6066107c148f847d89a744`；验证期间他窗提交 `297a59fd3221124ee4f557a8b870a7053d4cd643`（mpq 扇区表截断，3 文件）与 `143e2dfb848c6dd34658fe9bdf966b58f8c90cd4`（package-milestone 双跑基准与失败路径，3 文件）先后推进 HEAD；本窗提交基点=后者。开工 `git status` 见他窗在途 `crates/war3/src/mpq/mod.rs`（已由该提交收口）；过程中另见 `war3rs.ps1`/`war3rs.sh` 工作树差异（非本窗产生），收尾时该差异已由他窗处置消失；本窗全程未触碰、未提交这两文件。

## 实现范围

仅 `crates/war3/src/harness/json.rs`（含该模块内 `#[cfg(test)] mod tests`）与本任务记录。

1. 先加失败单测：`bare_int("01"/"-01")` 与 `parse("01"/"-01")` 要求拒绝前导零；`bare_hex4("+123"/"-123"/"12g4"/"0x41")` 与对应 `"\uXXXX"` 字面量要求拒绝带符号或非十六进制四位转义。
2. 复现结果（隔离 target 子目录）：`cargo test -p war3 --features harness --lib harness::json` → **12 跑，10 passed / 2 failed**（`parse_int_rejects_leading_zeros`、`parse_hex4_rejects_signed_and_nonhex` 红），与预期缺陷一致。
3. 最小修复：
   - `parse_int` 在可选负号后检测 `0` 后紧跟数字位即报「整数前导零不受支持」；`0`/`-0` 保持接受。
   - `parse_hex4` 在 `u16::from_str_radix` 前强制四个字节均为 ASCII 十六进制字符，拒绝 `+`/`-` 及任意非十六进制字符。
   - 同步更新文件级严格性注释与两个私有函数文档；序列化、公开类型和公开函数签名零改动。
4. 验收补充单测：合法 `0`、`-0`、`i128::MAX/MIN`、中文 `\u4f60\u597d`、代理对 `\uD83D\uDE00`；拒绝 `i128` 越界、浮点/指数、前导零、非法转义 `\q`、截断 `\u12`、孤立高/低代理。

## 验证结果

- 修复前复现：`harness::json` 12 跑 10 passed / 2 failed（见上）。
- 修复后 `cargo test -p war3 --features harness --lib harness::json` → **12 passed / 0 failed / 0 ignored；703 filtered out**，exit 0。
- `cargo test -p war3 --features harness --test harness_e0107 --test harness_consumer_e0107` → `harness_consumer_e0107` **5/5**、`harness_e0107` **6/6**，exit 0。
- `cargo check -p war3 --features harness` → exit 0（仅既有 warning，无本窗新增 error）。
- 说明：上列 feature 门因主目录共享 `target/debug/.cargo-build-lock` 被他窗 cargo 占用，使用 `CARGO_TARGET_DIR=target/harness-json` 隔离子目录执行；命令参数与用户指定一致，未改动他窗文件。
- 默认门 `./war3rs.ps1 test`（基点 `297a59fd`，隔离 target 子目录）→ **EXIT=101，fail-fast**：唯一命中 `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`（WARP 离屏 `part#13` 像素 `4331` vs 基线 `4446`）。该红为上游 `45c1a4df` 遗留菜单线 WARP 像素基线，已在 `.zcode/plans/battle-parity-ledger.md`、`battle-item-consume-20261202.md`、`menu-parity-ledger.md` 多次记为基线既有红，与本窗 JSON 解析零文件/语义交集，不代修，交整体验证窗口复测。其余已执行套件均 `ok`。
- 脚本环境插曲：本机 PowerShell 的 `HTTPS_PROXY`/`https_proxy`、`HTTP_PROXY`/`http_proxy` 大小写重复键使 `Start-Process` 抛 `ArgumentException`；在调用前置空小写变量后脚本正常进入 cargo。共享 `target` 下首次运行曾在 `input_ring_e0174_e0231` 编译阶段长时间无 CPU，停止后改隔离 `target/harness-json` 完成执行；该停顿非本窗代码失败。

## 未决项

- 默认门全量因基线既有 WARP 像素红 fail-fast，后续目标未跑完；交整体验证窗口在菜单线基线修复后复测本刀。
- E-0107 原未决（场景候选值、帧哈希口径、音频对齐窗口等）不在本窗范围，沿用详情档登记。
- 本窗仅收紧解析器；不改 schema、scenario 或 recorder，不宣称原版一致性验收通过。
