# 16 修复 TRACKS 的四本台账导航与轮次错位（2026-12-26）

## 目标与基点

- 目标：仅整理 `docs/TRACKS.md`「台账末节索引」四行（恢复五列、文件列有效相对链接、轮次按台账现读回填、简明现状）及轨道总览中与四行直接矛盾的 TR-BATTLE 末轮指向；保留历史档、待核清单与其余轨道行。
- 策划基点：`0615ae9ae`；开工 HEAD `fe461e299`；提交前 HEAD `f96a1cce4`（班中前移一笔 `test(war3): 补 A→B→重装/首次装入路径的已确立合同断言（E-0342 #15）`，仅触 `.zcode/plans/15-slot-reload.md` 与 `crates/war3/tests/jass_slot_state_e0342.rs`，零涉本窗文件与四本台账末节）。

## 依据及依赖

- 立项与口径：`AGENTS.md`、`docs/PROJECT.md`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/CONVENTIONS.md`、`docs/COLLABORATION.md`、`docs/ACCEPTANCE.md`、`docs/matrix.md`。状态口径：TRACKS 只作导航，不自成验收依据；证据事实以 EVIDENCE 为准、行为完成度以 matrix 为准、裁决以 ACCEPTANCE 为准；「契约闭合/已验证」等状态描述证据自身生命周期，不折算功能面通过；全量门多窗期禁用，写「全量未跑（多窗口令）」。
- 四本台账末节（读正文后回填，排除 `*-ledger-archive.md`、`docs/old/`、`tr-battle-flow.md` 及示例/附注）：
  - `.zcode/plans/menu-parity-ledger.md` L89：`R537（2026-12-20 MENU-FRONTDEEP-EV 对账销案笔）`；零新证据、零 crates，R536 沿留②闭合；`docs/tracks/tr-glue.md` 前沿流水止 R536（R537 明注「tr-glue 前沿行零触碰」）。
  - `.zcode/plans/battle-parity-ledger.md` L853：`R668（2026-12-26）DOTA-GAME-READY-E0343`＝`E-0342` 增补 H（0x10/0x1b 上游输入两路矩阵，提交 `2e7920930` 等）。台账末节之后无轮次；`docs/tracks/tr-battle.md` L6 顶部流水 `R669` 与独立任务记录 `.zcode/plans/e0344-local-player-chain-20261226.md`（提交 `0615ae9ae`，新建独立 `E-0344`）属独立取证条目，不是对局台账轮次，按各自记录引用。
  - `.zcode/plans/worldrender-parity-ledger.md` L314：`w44 第317轮（2026-12-21）RENDER-FUNCDOM9-EV`（提交 `6660433f8`）；`docs/tracks/tr-render.md` 前沿一致。12-23/24 `E-0302` 灯柱落码（`.zcode/plans/world-lantern-20261223.md`、`world-lantern-20261224.md`，提交 `5d7339969`/`2891f014d`）为独立任务记录与轨道行，未入本台账轮次。
  - `.zcode/plans/audio-asset-ledger.md` L103：`轮 137（2026-12-21 AUDIO-NEGCLOSE-EV 收面笔）`；`docs/tracks/tr-audio.md` L18 前沿一致。
- 证据/REA 依赖：本窗纯文档结构整理，不投 REA、不启动/attach 原版、不跑仿真 bench、不用视觉模型/OCR/截图判读。E-0342 增补 H 与 E-0344 只按既有记录引用，不改证据详情与索引。

## 公共符号

无 Rust 代码改动，未新增/复用公共符号；仅复用仓库既有 Markdown 链接惯例（`docs/*.md` → `../.zcode/plans/*.md`，见 `docs/CODE_AUDIT.md`）。

## 改动范围

- `docs/TRACKS.md`：仅 6 行（L45、L49、L53–L56），`git diff --numstat` 6/6：
  - L45 TR-BATTLE 总览前沿 cell：`R359` 陈旧指向 → 现读顶部流水 `R669`（E-0344 独立条目）／`R668`（E-0342 增补 H）；其余列不动。
  - L49 统计文字时间口径：标明 2026-12-26 本窗核对读数，2026-11-26 旧核对（菜单代录第 51 节／对局 R32／世界渲染 w43①）明确为当时口径的历史留痕；保留 2026-12-10 拆分说明。
  - L53–L56 四行恢复五列「台账｜文件｜末节｜覆盖轨道｜一行现状」，文件列为以 `docs/` 为起点的相对链接 `[<台账>.md](../.zcode/plans/<台账>.md)`，末节只留轮次+日期+窗名简称，流水留台账正身；一行现状注明独立任务记录与轮次的区别。
- 不改 `docs/tracks/`、四本台账、证据详情、`docs/matrix.md`、`docs/ACCEPTANCE.md`、`docs/EVIDENCE.md`、`docs/old/`、待核清单；不引入新工具命令。
- 本窗临时件（`.local/16-track-index/`：只读检查脚本 `verify_tracks.py`、修前/修后输出 `before.txt`/`after.txt`、替换脚本 `apply.py`、提交消息 `commit.txt`）不入库；交付前清理可再生成中间件，仅保留检查脚本与结果以便复核。

## 命令与实际输出

- `python -I scripts/window_stage.py sentinel --fix` → `SENTINEL: clean (index == HEAD tree)`；提交前复跑同值。
- `python -I .local/16-track-index/verify_tracks.py`（修前，存 `before.txt`）：表头 5 列、数据 4 行、轨道总览 14 轨；FAIL 10 项＝行1 非链接且缺 R537、行2 仅 4 列、行3 文件列被长文占用且缺 w44 第317、行4 文件列被长文占用且缺 轮 137、TR-BATTLE 总览仍含 R359 且未指向 R668/R669。
- `python -I .local/16-track-index/verify_tracks.py`（修后，存 `after.txt`）：四行链接均可解析到 `.zcode/plans/` 对应台账；末节与台账一致 `R537（L89）／R668（L853）／w44 第317（L314）／轮 137（L103）`；轨道总览 14 轨齐；`PASS 四行五列 / 链接可解析 / 轮次与末节一致 / 14 轨齐 / 总览无陈旧 R359`。
- `git diff --check -- docs/TRACKS.md` → 无输出，EXIT=0（改动行统一 LF 以避 CRLF 被判 trailing whitespace；CR 75→71、LF 77 不变）。
- `git diff --numstat -- docs/TRACKS.md` → `6 6`；`git diff -U0` 差异块仅 `@@ -45 +45 @@`、`@@ -49 +49 @@`、`@@ -53,4 +53,4 @@`。
- 提交前重读四本末节：R537／R668／w44 第317轮／轮 137，均未推进，索引无需刷新。

## 跳过与未决

- 跳过：全量 `./war3rs.ps1 test`／`build`、`cargo test --workspace`、实际发包（多窗口令＋本窗纯文档零 Rust 触碰，无需编译）；**全量未跑（多窗口令）**。
- 未决/交接：TR-BATTLE 台账末节仍为 R668，而 tr-battle 顶部流水与独立任务记录已到 R669／E-0344；世界渲染台账末节仍为 w44 第317轮，12-23/24 E-0302 灯柱落码为独立任务记录。两者已在本索引一行现状中注明与轮次的区别，是否补录为台账轮次归各归属窗处理，本窗不改台账与轨道档。L53「轨道前沿见 tr-prefs.md」等既有指针张力与待核清单原样保留，不裁决。

## 验证结果

只读结构检查修前 FAIL 10 项 → 修后 PASS；`git diff --check -- docs/TRACKS.md` EXIT=0；差异范围仅 `docs/TRACKS.md` 六行；未触他窗在途文件。**全量未跑（多窗口令）**。
