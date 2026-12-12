# RUSTFMT-RESTORE-W：音频域无主 rustfmt 残留 M 件甄别还原窗（2026-12-12）

性质：纯格式治理窗——零新 REA job、零新 E-ID、零行为改动、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 目标

甄别并还原音频域无主 rustfmt 残留 M 件：逐件判方向（2024 style 污染→还原；2021 归一→按保守条款处理），纯格式件 `git checkout --` 还原，实质改动件零触碰登记归属。

## 开工对账

- 基准哈希动前 sha256sum 实跑一致：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- 任务书预设 M 清单 7 件（audio/category/silence_band.rs、audio/director.rs、audio/pool.rs、audio/pooled_playback.rs、audio.rs、tests/common/native_ledger.rs、tests/audio_sm_console_e0279.rs）；**现读 git status 实况＝5 件已被 AUDIO-W6 提交消化，音频域实际残余 M 仅 2 件**（清单以现读为准）：
  - `crates/war3/src/audio.rs`
  - `crates/war3/tests/audio_sm_console_e0279.rs`
- AUDIO-W6 收班边界核对：`c9cf43e5`（08:22:22，提交清单含 audio.rs、audio/sm_console.rs〔A〕、script_runtime/tick_exec/state.rs、tests/audio_sm_console_e0279.rs〔A〕等）＋`bdb56b76`（08:23:16，仅补两 plan 文档）。残 M 两件 mtime 08:41:06/08:41:08＝提交后约 18 分钟一轮 rustfmt 扫过（归一形即此时落盘）；还原执行时（09:03）距 mtime 已 22 分钟＞15 分钟窗且归属窗已收班＝无主残留确认、无窗在编。
- 避雷域他窗在途件零触碰零卷入：fdf/slot55×2、game_session/loadchain.rs、glue/loadingpump.rs、glue/netglue.rs、render/frameui/walk.rs、render/mod.rs、script_runtime/tick_exec/state.rs；窗中并行活动（AUDIO-EV7 取证窗进行中：audio-ev7a–d job/raw 新件落盘＋docs/EVIDENCE.md 转 M；WSIM-EV11 递进：ws18d/ws18e＋probe_e0231ev11_static.py＋e0231-ev11-static.txt）均不在本窗触碰域。

## 逐件判向

### ① format-only 机械证明（单源复用）

`python -I .local/audit-uncommitted-20261210/fmt_only_check.py`（2026-12-10 建档可再生单源）两件全过：

| 文件 | use 块数 | use 标识符多重集 | 去 use 去空白核心 sha | 字符串字面量 |
|---|---|---|---|---|
| audio.rs | 5=5 | 相等 | `25f4791ca71faab7` 全等 | 91=91 全等 |
| audio_sm_console_e0279.rs | 5=5 | 相等 | `a54a9407a0f3726a` 全等 | 131=131 全等 |

结论：FORMAT-ONLY（零 token 差），非实质改动。

### ② 方向判定——与任务书预设相反

diff 目视形＝use 块内小写标识符排前（`distance_cutoff, select_variant, …, AudioDirector, …`），任务书预设「use 行重排 2024 形」。工具链真身实测（rustfmt 1.11.0-stable，`D:/c-migrated/cargo/bin/rustfmt.exe`；镜像模块树解 `mod backend;`/`mod common;` 解析）：

- `rustfmt --edition 2021`（原地）输出 ≡ 工作树字节全等 → 工作树＝**2021 归一形**（小写在前）。
- `rustfmt --config style_edition=2024 --edition 2024`（原地）输出 ≡ HEAD blob **字节全等** → HEAD＝**2024 style 形**（大写在前）。
- 注：`--edition` 单独不定 style；裸 `--edition 2024` 输出仍大写在前，须 `--config style_edition=2024` 显式设（本窗实测；style_edition 与 edition 为两个独立旋钮）。

### ③ 四象限 --check（镜像树＋逐文件 Diff 定位）

`--check` 退出码聚合整模块树，须按 `Diff in` 行逐文件定位（ck6 category.rs 首轮 EXIT=1 系非镜像 mod 解析假红，镜像后净形）：

| 对象 | 2021check | style2024check |
|---|---|---|
| HEAD audio.rs | **脏**（L25 use 块） | 净（脏的全是 2021 形兄弟件） |
| HEAD audio_sm_console_e0279.rs | **脏**（L18 use 块） | 净 |
| 工作树两件 | **全净** | 脏（2021 形对 2024 反脏，预期） |
| 兄弟件 director/pool/pooled_playback/sm_console/backend/category(+silence_band)/native_ledger（HEAD） | 全净 | 反脏（2021 形预期） |

AUDIO-W6 域内唯 audio.rs＋audio_sm_console_e0279.rs 两件以 2024 形入库，其余件均 2021 净形；08:41 一轮 rustfmt 2021 把已提交的两件归一成正向格式留在盘上未提交。

### 判向结论

两件＝**2021 归一件**（AUDIO-W6 漏提交的正向格式），非 2024 污染、非实质改动。按任务书②保守条款「保守处理：全部还原，登记判断依据，宁保守勿激进」执行还原；宜提交判断与再生素谱见移交节。

## 还原清单（hash 对）

| 文件 | 还原前（工作树 2021 归一形） | 还原后（盘面 smudge CRLF 形） | HEAD blob（LF 形＝2024 style 形） |
|---|---|---|---|
| crates/war3/src/audio.rs | `b76581fa56f0a78457352765cbcfd985fa17110a0ecc5b07e0519877c623bf3b` | `52d4ba735583c221db808faee1ccc72ab6cbd9086b68be1d82fff2a190523c5a` | `e778aa7f8b4384a504530ed1ec0abf5b4ea5eb928444f1024740c23e8b019ba8` |
| crates/war3/tests/audio_sm_console_e0279.rs | `7a59d913fd3df19037608f15aa43d23a22bfbe57d9890d390716be770e02bccc` | `cefe114c51ab42f6bebed6a1f50236d4ccae5e99457e53ae38ad33b8375a23e0` | `6eed007232f3f6b286489e5fba97dc4ffbf5c1658b9c4e2b8df08173a98aa497` |

执行：`git checkout -- crates/war3/src/audio.rs crates/war3/tests/audio_sm_console_e0279.rs`（09:03:50，EXIT=0）；git status 两件清零；避雷域他窗在途件原样保留未动。

## 验证结果（实际输出）

- `audio_sm_console_e0279` **6 passed; 0 failed**，EXIT=0（exe 拷 `%TEMP%\rustfmt-restore-w\` 执行，cwd=项目根；构建走默认 feature，audio 套件无 required-features 门、不经 fontraster）
- `audio_splatkeys_e0279` **15 passed; 0 failed**，EXIT=0（任务书预期写 10/10＝后续增补窗计数漂移，实测全绿非红，如实注记）
- `audio_category_e0279b` **7 passed; 0 failed**，EXIT=0
- `cargo check -p war3 --lib` EXIT=0，零新警
- 全量未跑（多窗口令 2026-12-05）

## 未决项／移交

1. **HEAD 残留 2024 style 形两处**（audio.rs L25、audio_sm_console_e0279.rs L18 use 块大写在前序）＝AUDIO-W6 已提交历史态，本窗不可改（改＝音频域 style 笔提交）。下次任何窗对这两件跑 `rustfmt --edition 2021` 会原样再冒同 diff（零 token 差已机械证明）。归音频域窗收编：单独 style 笔提交 2021 归一形（再生配方＝对两件跑 `rustfmt --edition 2021`，产物与 2026-12-12 09:03 还原前工作树字节全等；判向产物留 `.local/rustfmt-restore-w-20261212/rustfmt2021_*.rs`＋`style2024_*.rs` 四件）；或按既有「13 个基线脏文件、各窗只格式化触及件」惯例维持 HEAD 现状绕行。
2. 任务书预设其余 5 件已被 AUDIO-W6 消化且 HEAD 全 2021 净形（实测），无残留待处理；实质改动件＝0（④未触发）。
3. 判向配方增补注记：rustfmt `--check` 退出码聚合整模块树（兄弟模块脏会掩盖主文件状态），须按 `Diff in` 行逐文件定位；非镜像文件名的 mod 解析失败产生假红；`--config style_edition=2024` 须显式设定、`--edition` 不联动。
4. 窗中并行活动登记：AUDIO-EV7 取证窗进行中（audio-ev7a–d 新 evidence 件＋docs/EVIDENCE.md 转 M），WSIM-EV11 递进（ws18d/e）——零触碰零卷入，其域状态以各自窗口账目为准。

## 账目

- 本窗文件域：工作树两件 git checkout 还原（非提交对象）＋本任务记录新件。
- 收班提交仅含任务记录 `.zcode/plans/rustfmt-restore-w-20261212.md`（全部还原成立，无宜提交件随本窗落库——宜提交判断见移交①）。
- 判向中间产物：`.local/rustfmt-restore-w-20261212/`（判向四件保留；镜像树/Temp exe 已清理）。
