# B11-EV 纯取证窗：E-0311（U-QB-1..12）＋ E-0309（U-I5..U-I13 余留项）全链闭合

- **日期**：2026-12-03
- **轨道**：对局线（纯取证窗，零 `crates/` 行为码、零新 E-ID、零 REA job、零 War3.exe 启动/attach）
- **基线**：`HEAD` = `origin/main` = `e4a2e1e7`
- **二进制核对**：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe`：`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- **证据归属**：不占新 E-ID，作为增补节写回 `docs/evidence/e0311.md`（增补一）与 `docs/evidence/e0309.md`（增补三，不动 B10-EV 既有增补二正文）。

## 目标

1. **Q1｜E-0311 增补一（闭合 U-QB-1..U-QB-12）**：逐条零桥 Capstone 全尸＋`uc_emu32` 真字节验证（≥30 组真字节向量），给出定谳与可落码契约（不可静态闭者标明带界负结论）。
2. **Q2｜E-0309 增补三（闭合余留未决 U-I5/U-I6/U-I7/U-I10/U-I11/U-I12/U-I13，跳过 B10-EV 已闭的 U-I3/U-I8/U-I9）**：逐条零桥 Capstone 全尸＋`uc_emu32` 真字节验证（≥30 组真字节向量），给出可落码契约。

## 产物

- 静态探针：`evidence/parsers/probe_e0311_e0309_closure_static.py` → `evidence/summaries/e0311-e0309-closure-static.txt`
- 真字节探针：`evidence/parsers/probe_e0311_e0309_closure_emu.py` → `evidence/summaries/e0311-e0309-closure-emu.txt`
- 证据详情：`docs/evidence/e0311.md`（增补一）、`docs/evidence/e0309.md`（增补三）
- 同步文档：`docs/EVIDENCE.md`、`docs/TRACKS.md`、`.zcode/plans/battle-parity-ledger.md`

## 实现范围

- 纯取证窗：零 `crates/` 修改。

## 验证结果

- `PYTHONPATH=D:/code/GameCode/war3rs/.local/pylib python -I evidence/parsers/probe_e0311_e0309_closure_static.py`：**25/25 PASS**，双跑同 SHA-256 `2d7a362b7ce894eb7145a915d82d7571cc15cfe38ad19c2fab7cef1cf0c2b952`；
- `PYTHONPATH=D:/code/GameCode/war3rs/.local/pylib python -I evidence/parsers/probe_e0311_e0309_closure_emu.py`：**66/66 PASS**（Q1 E-0311 32 组＋Q2 E-0309 32 组＋2 组二进制核验），双跑同 SHA-256 `a27aaba5bc1d7a9712e7d4eae07abe1f3e40c3c0112f0ba4a4f92f9668c57013`；
- `cargo test --workspace --test evidence_index_format`：**5/5 PASS**。
