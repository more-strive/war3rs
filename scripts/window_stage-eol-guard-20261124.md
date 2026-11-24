# 提交工具行尾守卫（2026-11-24）

任务记录。纯工程刀：零行为代码、零 REA job、零资源解析。基线 `24630e50`。

## 目标

`scripts/window_stage.py commit` 按工作树路径以 `hash-object --no-filters` 入库时，把 autocrlf 检出形
（CRLF 盘面）原样写进 blob，造成整文件行尾翻转；2026-11-23/24 因之产生四笔修复提交：
39b61e06、dab0939c、96ded665、e6003061。本刀在入库前加一道守卫。`--no-filters`
（混合行尾文件逐行保真的铁律）不动。

## 依赖的仓库事实（均可由 git 对象复核）

- 系统级 `core.autocrlf=true`（`C:/Program Files/Git/etc/gitconfig`）；纯 LF blob 检出即 CRLF。
- `docs/evidence/e0257.md` 事故本体 `d3ddbd4d`：父本 316 行纯 LF（37656 B），入库 blob 335 行
  **纯 CRLF**（43176 B，CR=335、裸 LF=0）。勘正笔 `96ded665` 的 blob（42841 B）= 事故 blob 去 CR。
  勘正笔提交说明里写的「追加 LF 段成混合行尾」不是入库时的盘面形。
- `.zcode/plans/menu-parity-ledger.md` 自 `e6003061` 起为 LF blob（HEAD：124034 B、1477 行、CR=0）。
- HEAD `24630e50` 全量 6612 个 blob 的行尾形（判型见下）：LF 6074 / 纯 CRLF 65 / 混合 413 / 含 NUL 60。

## 规则表（`cmd_commit`，只作用于按工作树路径入库的条目）

H = 基点 blob 字节，C = 盘面字节。`PATH=BLOBFILE`、`-PATH` 不走此表；H 或 C 含 NUL 视为二进制直接放行。

| # | 条件 | 处理 |
|---|---|---|
| ① | H 不存在、C 纯 CRLF | 转 LF 入库，打印 `EOL-NORMALIZE` |
| ② | H 纯 LF、C 纯 CRLF | 转 LF 入库，打印「盘面为 autocrlf 检出形，已按入库形归一」 |
| ③ | H 纯 LF、C 混合 | 拒绝，提示自 `git show HEAD:path` 构造 blob 改用 `PATH=BLOBFILE` |
| ④ | H 混合 | 拒绝：与 H 只差行尾=无可提交内容；否则提示改用 `PATH=BLOBFILE` |
| ⑤ | H 纯 CRLF、C 纯 LF 或混合 | 拒绝（整文件行尾翻转）；`--allow-eol-flip` 显式放行 |
| ⑥ | 归一后 C 与 H 逐字节相同 | 跳过并打印 `EOL-SKIP`；全部跳过按无可提交内容退出 |

- 有拒绝项即整笔不入库（对象库零写入），退出码 2；无可提交内容同样退出码 2。
- 判型：纯 LF = 不含 CR；纯 CRLF = CR 与 LF 只以 `\r\n` 成对出现；其余 = 混合。
  这比「每个 LF 前都有 CR」从严：HEAD 上有 396 个 blob 整篇 `\r\r\n`（284 个）或带裸 CR，
  按字面口径会被判成纯 CRLF，而（a）「转 LF」对 `\r\r\n` 没有良定义，（b）工具把 `\r\r\n`
  洗成 `\r\n` 的整文件改写会被当成「H CRLF、C CRLF」放行。
- 按路径入库的字节就是守卫读到的盘面字节（`hash-object --stdin --no-filters`），入库时不再回读盘面。
- `--allow-eol-flip` 只放行第 ⑤ 行。

## 实现范围

只改 `scripts/window_stage.py`：

- `eol_form` 判型；`_eol_guard` 过表；`cmd_commit` 守卫先行、再按字节入库；
  `--allow-eol-flip`；self-test ⑧；文件头铁律 3（并纠正原文里不存在的 `--blob PATH=FILE` 写法，
  实际是位置参数 `PATH=BLOBFILE`）。

相对刀前的行为变化：

1. 盘面纯 CRLF 的按路径条目不再翻行尾（①②）。
2. 盘面混合、基点混合、基点纯 CRLF 的按路径条目被拒（③④⑤）。
3. 与基点逐字节相同的路径被跳过（⑥）；刀前会原样入树并计入 files changed。
4. 盘面读不到的路径：刀前 `hash-object` 抛异常（退出码 1），现按拒绝退出码 2 并提示用 `-PATH`。

`PATH=BLOBFILE`、`-PATH`、二进制、CAS、提交后回填均维持现状。

## 验证结果

- `python -I scripts/window_stage.py self-test` → `SELF-TEST OK (28/28)`，退出码 0。
  原有 13 条断言零改动通过；⑧ 新增 15 条覆盖六行。第 ② 行用例是完整链路：
  LF blob 入库 → 真 `git checkout` 检出成 CRLF → 沿盘面行尾续写 → 按路径提交 → 入库 blob 仍为 LF。
- 仓外临时仓库演示（`demo_eol_guard.py`，旧 = `24630e50` 版脚本、新 = 工作树版，同一盘面状态 A/B），
  11 项检查全过：
  - 台账：旧脚本入库 blob 翻成 CRLF（对基线 numstat 1481/1477）；新脚本入库 LF（CR=0，numstat 4/0）。
  - e0257 事故本体重放：旧脚本入库 blob 与真实事故 blob `8c2dcdf96107` 同哈希；新脚本走第 ② 行归一，
    入库 blob 与真实勘正 blob `fef8c9e9bc27` 同哈希。任务书预期此事由第 ③ 或第 ⑤ 行拦下，实测落在第 ② 行。
  - e0257 混合形（旧段 CRLF + 追加 LF 段）：第 ③ 行拦下；按提示走 `PATH=BLOBFILE` 后落纯 LF。
  - e0257 勘正笔形（基 = 事故 blob，盘面 = 勘正 blob）：纯 LF 与混合盘面均被第 ⑤ 行拦下；
    `--allow-eol-flip` 放行且与真实勘正 blob 同哈希。
- 主工作树只读演练（全部 6612 个跟踪路径调用 `_eol_guard`，未写任何对象）：

  | HEAD blob 形 × 盘面形 | 文件数 | 守卫裁定 |
  |---|---|---|
  | LF × LF | 3609 | 跳过 |
  | LF × CRLF（autocrlf 检出形） | 2284 | ② 归一后与 HEAD 相同 → 跳过 |
  | LF × 混合 | 181 | ③ 拒绝 |
  | 混合 × 混合（盘面 = blob） | 413 | ④ 拒绝（无可提交内容） |
  | CRLF × CRLF | 65 | 跳过 |
  | 二进制 | 60 | 放行 |

  实质内容有增量的只有 2 个：`scripts/window_stage.py`（本刀）与 `.gitignore`（他窗在途，未动）。
  181 个「LF × 混合」文件去 CRLF 后与 blob 逐字节相同，全是行尾噪声，`git status` 显示干净。

产物在本机 `.local/wstage-eol-guard-20261124/`（被忽略，不入库）：`demo_eol_guard.py`、
`demo-output.txt`、`rehearse_guard.py`、`rehearse-summary.txt`、`rehearse-refuse-row3-paths.txt`、
`scan-crlf-paths.txt`、`scan-mixed-paths.txt`、`self-test-baseline.txt`、`self-test-final.txt`。

## 未决项

1. `.gitattributes`、`core.autocrlf`、CRLF blob 归一三件由用户另行安排；建议见下节。
2. `docs/COLLABORATION.md`「提交流程」尚未写守卫与 `--allow-eol-flip`（本刀不碰 docs/）。
3. 本记录落在 `scripts/`：`.local/` 被忽略不能入库，docs/ 与 .zcode/ 本刀不碰。如需归位到
   `.zcode/plans/`，一次 `git mv`。
4. 413 个混合 blob 今后按工作树路径提交一律被拒，只能走 `PATH=BLOBFILE`：
   `evidence/parsers/_dump/` 326、`docs/evidence/e0002…e0088` 等 64、`evidence/summaries/` 19、
   `evidence/experiments/` 2、`docs/old/parallel/archive.md` 1、`crates/war3/tests/model_hole_audit.rs` 1。
5. 181 个「blob 纯 LF、盘面混合」文件被编辑后按路径提交会撞第 ③ 行
   （`evidence/summaries/` 124、`docs/evidence/` 37、`crates/war3/src/` 11 等）；清单见 `rehearse-refuse-row3-paths.txt`。

## 三件后续的建议

时机：三件放进同一个没有其他窗口运行的空窗；一台机器做完推送后，另一台 `git pull --ff-only`
再做一次盘面刷新。

1. `.gitattributes` 最先（如 `* text=auto eol=lf`）。它是根因修复：检出形由仓库钉死，不再依赖各机的
   `core.autocrlf`；且只新增一个文件、不改任何 blob。先落它，第 2 步在本仓成为空操作，
   不会出现翻配置后两千多个文件瞬间显示 modified 的乱局。
2. `core.autocrlf` 其次，两台机器的系统级配置都改。随后刷新盘面：重检出盘面带 CR 的 LF blob 文件
   （现为 2465 个），使其盘面变 LF；前提是 `git status` 干净。不刷新的话第 ②③ 行会持续高频触发。
3. CRLF blob 归一最后，单独一笔纯行尾提交（`git diff --ignore-cr-at-eol` 应为空）。范围以扫描清单为准：
   纯 CRLF 共 65 个，其中 16 个不在转储目录（`AGENTS.md`、`.gitignore`、`.claude/settings.json`、
   `docs/COLLABORATION.md`、`docs/evidence/e0295|e0298|e0300.md`、`crates/war3/` 下 9 个源码与测试），
   另 49 个在 `evidence/`。「68 个 docs」在本仓实为 4 个纯 CRLF 加 64 个混合形，后者第 ④ 行不认
   `--allow-eol-flip`，只能走 `PATH=BLOBFILE`。不要用全仓 `git add --renormalize .`：它会连带改写
   413 个混合 blob（其中 326 个是 `evidence/parsers/_dump/` 原始转储），原始证据字节会被改。
