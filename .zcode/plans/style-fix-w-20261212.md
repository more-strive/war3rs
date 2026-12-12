# STYLE-FIX-W：音频域 HEAD 残留 2024 style 两处收编窗（2026-12-12）

性质：纯格式零行为窗——零新 REA job、零新 E-ID、零 crates 行为改动（仅 use 块标识符序收编）、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn。承接 RUSTFMT-RESTORE-W（44ba07d0）移交①。

## 目标

将 HEAD 已提交的 2024 style 形两处收编为 2021 归一形落库：`crates/war3/src/audio.rs` L25 use 块＋`crates/war3/tests/audio_sm_console_e0279.rs` L18 use 块（AUDIO-W6 c9cf43e5 已提交历史态；AUDIO-W6 之后一轮 rustfmt 2021 扫出的归一形当时未被提交、被 RUSTFMT-RESTORE-W 按保守条款 checkout 还原，配方四件留档待收编）。

## 开工对账（现读为准）

- 基准哈希动前 sha256sum 实跑一致：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- 两件 HEAD blob 与 44ba07d0 记录逐字节一致＝未被改动、无需重判向：
  - `crates/war3/src/audio.rs` blob `e778aa7f8b4384a504530ed1ec0abf5b4ea5eb928444f1024740c23e8b019ba8`（2024 style 形）
  - `crates/war3/tests/audio_sm_console_e0279.rs` blob `6eed007232f3f6b286489e5fba97dc4ffbf5c1658b9c4e2b8df08173a98aa497`（2024 style 形）
- 配方四件在位且 hash 全对上（`.local/rustfmt-restore-w-20261212/`）：`rustfmt2021_audio.rs`＝`b76581fa56f0a78457352765cbcfd985fa17110a0ecc5b07e0519877c623bf3b`（≡还原前工作树 2021 归一形）、`rustfmt2021_audio_sm.rs`＝`7a59d913fd3df19037608f15aa43d23a22bfbe57d9890d390716be770e02bccc`、`style2024_audio.rs`／`style2024_audio_sm.rs`＝当前 HEAD blob（2024 形自证）。
- 两件盘面 clean at HEAD（不在 M 清单）；盘面形＝纯 CRLF（audio.rs 583 CRLF／audio_sm 445 CRLF，零 bare LF/CR）＝autocrlf=true smudge 惯例形；配方件＝纯 LF。
- sentinel clean；开工 HEAD f22ffcbd。
- 判向依据引用：RUSTFMT-RESTORE-W 任务记录 `.zcode/plans/rustfmt-restore-w-20261212.md`（四象限实测：rustfmt 1.11.0-stable `--edition 2021` 输出≡2021 归一形小写在前；`--config style_edition=2024 --edition 2024` 输出≡HEAD 2024 形大写在前；format-only 机械证明 fmt_only_check.py 两件零 token 差）。

## 收编执行

- 通道：python 字节级手术脚本 `.local/style-fix-w-20261212/style_fix.py`（外部工作区不入仓；EVIDENCE-INDEX-W3 同款编辑通道，规避 Edit 工具整文件行尾归一风险），dry-run 全 OK 后 `--apply` 双跑，断言逐条：旧 2024 序行 pattern 恰命中 1 次／EOL 守恒（盘面 CRLF 583/445 不变、零 bare LF）／EOL 归一化后逐字节 ≡ 配方件（24120／16668 字节）。
- 实质改动＝use 块内标识符序 2024（大写在前）→2021（小写在前）三处：audio.rs L28-29（director 块）、L32（pool 块）；audio_sm L21-22（sm_console 块）。零 token 差（配方件即 rustfmt 2021 输出，本次 rustfmt --check 复验幂等）。
- git diff --stat：audio.rs `6 +++---`、audio_sm `4 ++--`，共 5+/5−；hunk 落 L25/L18 use 块域，其余零触碰。

## hash 对登记

| 文件 | 收编前 HEAD blob（2024 形, LF） | 收编后盘面（CRLF） | 收编后 blob（2021 形, LF＝git add 后目标） |
|---|---|---|---|
| crates/war3/src/audio.rs | `e778aa7f8b4384a504530ed1ec0abf5b4ea5eb928444f1024740c23e8b019ba8` | `9f55cadba506c9af9b9ac11cbb2615d9fcbc8eae17912bd5913a671a37538838` | `b76581fa56f0a78457352765cbcfd985fa17110a0ecc5b07e0519877c623bf3b` |
| crates/war3/tests/audio_sm_console_e0279.rs | `6eed007232f3f6b286489e5fba97dc4ffbf5c1658b9c4e2b8df08173a98aa497` | `2c9d0f5fb1e7f6ffb797fafab8b154d1713c84c72ad5050065cf9f1e8a50d05a` | `7a59d913fd3df19037608f15aa43d23a22bfbe57d9890d390716be770e02bccc` |

（收编后 blob 列＝盘面 CRLF 经 autocrlf clean 转纯 LF 后的哈希，与配方件/还原前工作树形逐字节全等已机械验证；提交后经 `git cat-file blob HEAD:<path>` 复核。）

## 验证结果（实际输出）

- `audio_sm_console_e0279` **6 passed; 0 failed**，EXIT=0
- `audio_splatkeys_e0279` **15 passed; 0 failed**，EXIT=0
- `audio_category_e0279b` **7 passed; 0 failed**，EXIT=0
  （三套件读数与 RUSTFMT-RESTORE-W 记录逐套件一致；cargo test --no-run 默认 feature 编译 12.99s，exe 拷 `%TEMP%\style-fix-w\` 执行、cwd=项目根——本机 target 内禁执行测试 exe；audio 套件无 required-features 门、不经 fontraster 无 C 依赖）
- `cargo check -p war3 --lib` EXIT=0，零警告
- `rustfmt --edition 2021 --check` 两件全 CLEAN（幂等落定＝工作树形≡2021 输出；工具链真身 D:/c-migrated/cargo/bin rustfmt 1.11.0-stable 同前窗）
- 全量未跑（多窗口令 2026-12-05；纯格式零行为，触及面仅两件 use 块）

## 账目

- 本窗文件域：`crates/war3/src/audio.rs`、`crates/war3/tests/audio_sm_console_e0279.rs`（仅 use 块）＋任务记录 `.zcode/plans/style-fix-w-20261212.md`（新件）。三件均为非混合行尾（两源件纯 CRLF、任务记录纯 LF），window_stage 行尾守卫正常路径。
- EVIDENCE.md／TRACKS.md 不在文件域（零新 E-ID、索引 token 归收班窗，R186/R189/R224/R242 先例）；evidence_index_format 未跑＝索引表未动。
- 避雷域他窗在途件零触碰零卷入：render/frameui/walk.rs＋render/mod.rs＋script_runtime/tick_exec/state.rs＋tests/game_session_pause_play_e0213_e0229.rs（M 件）、evidence audio-ev7 系＋probe_e0279g＋ws18 系（未跟踪件）、.zcode/plans/plan-sess_30216a08（会话件）。
- RUSTFMT-RESTORE-W 移交①就此闭账：音频域 style 收编笔落库后，下次任窗对两件跑 rustfmt --edition 2021 不再冒同 diff；配方四件与判向产物留 `.local/rustfmt-restore-w-20261212/`（外部工作区）备查。
