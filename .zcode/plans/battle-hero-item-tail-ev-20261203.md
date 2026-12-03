# battle 尾段纯取证窗：E-0309 商店购买距离门/装载核 + E-0308 击杀分经验/复活/回复/称谓 Profile（HIT-EV）

- 类型：纯取证窗（**零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach**）
- 日期：2026-12-03
- 轨道：TR-BATTLE（台账轮号 **R73**；任务书原写 R72，该号已被 AI2-EV 占用并于 `7271d848` 提交，故顺延）
- 归属：只做增补，不占新 E-ID
  - `docs/evidence/e0309.md` → **增补四**（Q1：U-I10 / U-I12 / U-I14 / U-I15 部分 / U-I16 / U-I19）
  - `docs/evidence/e0308.md` → **增补二**（Q2：U-H2 / U-H3 / U-H4 / U-H5 / U-H7）
- 不触碰的他窗在途文件：`docs/evidence/e0213.md`、`docs/evidence/e0325.md`、`.zcode/plans/lan-ingame-ev-20261203.md`、`.zcode/plans/ui-audio-render-tail-ev-20261203.md`、`evidence/parsers/probe_e0318_deep_static.py`、`evidence/parsers/probe_e0325_w3gs_ingame_static.py`

## 开工纪律（照 `war3rs-window-common-prompt` 执行）

1. 身份核对：War3.exe sha256 `487622df…`／Game.dll sha256 `e04d1716…`。
2. `git fetch` 记 HEAD（开工 `7271d848`）。
3. 查库先行：先 grep `docs/evidence/` 与 `evidence/summaries/`，本窗两档增补一/二/三已读。
4. 取证与写码分窗——本窗只出证据与契约，不落行为码。
5. 零桥 Capstone 静态通道 + `uc_emu32` 真字节执行台对拍。
6. `python -I scripts/window_stage.py sentinel --fix`、`commit -F`（禁 `git add -A`）。
7. 共享文档从 `git show HEAD:path` 出发；证据档/EVIDENCE/TRACKS 纯 LF。
8. 收工即 push。

## 交付物

| 项 | 路径 |
| --- | --- |
| 静态探针 | `evidence/parsers/probe_e0308_e0309_tail_static.py` |
| 静态摘要 | `evidence/summaries/e0308-e0309-tail-static.txt` |
| 真字节探针 | `evidence/parsers/probe_e0308_e0309_tail_emu.py` |
| 真字节摘要 | `evidence/summaries/e0308-e0309-tail-emu.txt` |
| 证据写回 | `docs/evidence/e0309.md`（增补四）、`docs/evidence/e0308.md`（增补二） |
| 共享同步 | `docs/EVIDENCE.md`、`docs/TRACKS.md`、`.zcode/plans/battle-parity-ledger.md`（R72） |

## 范围（已闭跳过）

跳过已闭：`U-H1`、`U-I3`、`U-I5`、`U-I6`、`U-I7`、`U-I8`、`U-I9`、`U-I11`、`U-I13`。

## 进度

- [x] 读项目记忆与 INDEX-battle
- [x] 读两档正文（`e0308.md` 325 行 / `e0309.md` 293 行）
- [x] scratch 工具：`.local/hero-item-tail-ev/{kit,slk,mpqx}.py`
- [x] Q1 定谳（U-I14 距离门 + 顾客选择 + 报错码；U-I10/U-I12；U-I19；U-I16 列名）
- [x] Q2 定谳（U-H2 范围收人/全局分发；U-H3 xpFactor 勘正；U-H4 复活双体；U-H5 回复核；U-H7 Profile 列装载）
- [ ] 两探针 + 摘要双跑同哈希
- [ ] 两档写回
- [ ] 三处共享同步
- [ ] `cargo test --workspace --test evidence_index_format` 绿 → commit → push
