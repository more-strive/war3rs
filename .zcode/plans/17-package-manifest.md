# #17 修复发布清单缺失校验值时误报双跑一致（2026-12-26）

## 目标与范围

主目录维护 `war3rs.ps1`、`war3rs.sh` 的 `package-milestone` 清单基准校验与成功日志。
只改工程脚本两文件，合成文本/字节样本与模拟命令留在 `.local/17-package-manifest/`；
共享 `dist/` 与正式发布产物原样不动，零新 REA job、零原版启动/attach、零视觉模型。

## 依据与接口复用

- `docs/PROJECT.md`「里程碑打包」：预览级入口，产物=重建程序+自述清单（范围「跨相位客户端·非成品」），沿用方案 A 资产策略与可复现双跑口径。
- `docs/P4_PACK_RESEARCH.md` §7④、消费注记 1/2：双跑口径=同源码提交、同构建条件连续两跑产物哈希一致；消费注记 2 的增量 vs clean 跨构建路径字节级可复现未成立，本窗不扩大口径。
- `docs/ACCEPTANCE.md` §五假绿 1（空比对假绿）、§六 REPRO（当前实质未验，不记 match）、§八复验命令。
- `.zcode/plans/package-milestone-checksum-fix-20261202.md`：复用其模拟构建方案（假 cargo + 合成 alpha/beta 候选 + 隔离发布目录，不触碰共享 `dist/`）与既有发布事务/回滚口径；沿用 E-0028 退出码纪律（不吞错、不改退出码）。
- 本窗模拟夹具：`.local/17-package-manifest/run_cases.py`、`bin-ps1/cargo.bat`、`bin-sh/cargo`、`samples/{alpha,beta,seed}.bin`、`cases/`、`results/`（均 git 忽略）。两脚本入口本身逐字复制到各用例沙箱执行，未重写逻辑；`git rev-parse HEAD` 使用真实 HEAD `492b3d4ed87c64f457eda869048c441d02b93c18`。

## 三件事的边界

1. **清单完整性**：旧 `manifest.txt` 的 `source-commit` 与当前提交同源，且 `sha256` 为 64 位十六进制摘要（大小写均可，归一小写比较）。
2. **候选字节对比**：仅当上述健康基准存在时，比较旧有效 `sha256` 与当前候选 EXE 的 SHA-256；只有有效旧值 == 候选值才可打印 `result=match`。
3. **实际构建可复现性**：需真实 cargo 双跑判定，属 `docs/ACCEPTANCE.md` §六 REPRO 的未验项；模拟构建只证明发布控制流，不折算可复现性通过。

## 损坏基准定义（两脚本一致）

同提交但旧清单 `sha256` 缺失、空值或非法（非 64 位十六进制）＝损坏基准：
- 输出 `package-milestone: damaged manifest baseline (source-commit=<commit>, sha256='<value>' is missing or not a 64-hex SHA-256); published artifacts left untouched`（PS1 经 `Write-Error`，sh 经 stderr）。
- 退出码 `1`，在发布前拒绝：不进入发布事务，已有 `game_client.exe` 与 `manifest.txt` 字节原样保留，不打印 `result=match`。
- 按现有「先校验、后发布；失配留原产物」约定选择拒绝并留原产物，不自动重建首跑基准。
- 异提交或缺清单仍按既有约定输出 `baseline-reset`（有旧 commit 时）与 `first-run sha256=...`，不输出 `result=match`。
- 发布后回读同步加 64 位十六进制校验，与旧值检查同口径。

## 实现范围（仅两文件）

- `war3rs.ps1`：新增 `Get-PackManifestField` 取首个匹配字段（替代 last-wins，与 bash 首命中一致）；同提交分支先校验 `^[0-9a-fA-F]{64}$` 再比对，小写归一；回读加同校验。
- `war3rs.sh`：新增 `manifest_field`（`grep -m1` + `tr -d '\r'` + 首尾空白裁剪）；同提交分支同校验与小写归一；回读加同校验。
- 未改：发布目录 `dist/game-client`、清单 7 字段与 `features=render, fontraster, win32`、资产黑名单、退出码约定、发布事务/回滚/清理、`package` 成品分支 throw、`使用说明.txt`。

## 实测：先在 HEAD 脚本复现缺陷

条件=`source-commit`=当前提交、`sha256=`（空值）、入场 exe=`seed.bin`（`a4808ea9c04a…`）、候选=`alpha.bin`（`8f1844de09c4…`）。

| 侧 | 退出码 | 关键日志 | exe 前后 sha256（12 位） | manifest 前后 sha256（12 位） |
|---|---|---|---|---|
| ps1 | 0 | `REPRO previous= current=8f1844de09c4… result=match` | `a4808ea9c04a` → `8f1844de09c4` | `8f61673f6b1f` → `855934a71419` |
| sh | 0 | `REPRO previous= current=8f1844de09c4… result=match` | `a4808ea9c04a` → `8f1844de09c4` | `8f61673f6b1f` → `efd75954573e` |

缺陷坐实：空旧值跳过失配检查，却以同提交条件打印 `result=match` 并覆盖入场产物。
同提交非法值 `not-a-64-hex-digest` 在 HEAD 上两侧退出 1、产物不变，但报 `double-run hash mismatch`（把清单损坏误归类为哈希失配）。

## 实测：修正后模拟矩阵（ps1 / sh 逐场景一致）

样本哈希：`alpha=8f1844de09c4dbf51e53760e7fa10a8c27ff5214a727a5b4204635cf51957e9c`，
`beta=490e751de417d06d012c0a5b64e01b54e381d18855c9dec33c70e5a2c91cfb1b`，
`seed=a4808ea9c04a367cf20ce905302ade9553b6d8b970cc8de1793ef8acab5d5a4b`；
HEAD=`492b3d4ed87c64f457eda869048c441d02b93c18`，异提交=`1111…1111`。
下表退出码/哈希两侧相同者合并记一行；PS1 清单字节为 BOM+CRLF（`855934a71419…`），sh 为无 BOM+LF（`efd75954573e…`），完整前后哈希与原始输出见 `results/worktree-*.json`。

| 场景 | 退出码 | 关键日志 | 前后 exe / manifest 哈希（12 位，ps1 / sh） |
|---|---|---|---|
| 健康清单同哈希（+同沙箱第二跑） | 0 | `REPRO previous=8f1844de09c4… current=8f1844de09c4… result=match` | exe `8f1844de09c4` 不变；manifest `855934a71419` / `efd75954573e` 不变（第二跑字节一致） |
| 已知哈希不同（同提交，旧=beta，候选=alpha） | 1 | `double-run hash mismatch previous=490e751de417… current=8f1844de09c4…; published artifacts left untouched` | exe `490e751de417`、manifest `73d57e57b8c5` 两侧均原样 |
| 异提交（旧 `1111…1111`，候选=alpha） | 0 | `REPRO baseline-reset previous-commit=1111… current-commit=492b3d4e…` + `REPRO first-run sha256=8f1844de09c4…` | exe `a4808ea9c04a`→`8f1844de09c4`；manifest `7f1a09fe31ea`→`855934a71419` / `efd75954573e` |
| 同提交空值 `sha256=` | 1 | `damaged manifest baseline … sha256='' …; published artifacts left untouched` | exe `a4808ea9c04a`、manifest `8f61673f6b1f` 原样；无 `result=match` |
| 同提交非法值 `not-a-64-hex-digest` | 1 | `damaged manifest baseline … sha256='not-a-64-hex-digest' …` | exe `a4808ea9c04a`、manifest `edacbd163e4a` 原样 |
| 同提交 63 位短哈希 | 1 | `damaged manifest baseline … sha256='8f1844de09c4…9' …` | exe `a4808ea9c04a`、manifest `30e901929d7a` 原样 |
| 缺清单（仅入场 exe） | 0 | `REPRO first-run sha256=8f1844de09c4…`（无 baseline-reset、无 match） | exe `a4808ea9c04a`→`8f1844de09c4`；manifest 新建 `855934a71419` / `efd75954573e` |
| 发布失败回滚 A（把已发布 exe 路径做成目录，回读失败） | 1 | `package-milestone: publish failed: published artifact or manifest missing` | 根目录 exe `<DIR>`、manifest `4567b66e4c2a` 原样；根目录无 `.stage.`/`.bak.` 残留 |
| 发布失败回滚 B（把已发布清单路径做成目录，回读失败） | 1 | `package-milestone: publish failed: published artifact or manifest missing` | 根目录 exe `a4808ea9c04a`、manifest `<DIR>` 原样；根目录无 `.stage.`/`.bak.` 残留 |

回滚注：两种目录注入下 `mv`/`Move-Item` 会把 stage 文件移入注入目录内部，属夹具注入残留；发布目录根层 stage/bak 全清，注入目录与标记文件未被脚本删除（与 12-02 记录同形）。

## 验证结果

- PowerShell AST：`ParseFile` 错误数 `0`（PowerShell 5.1.26100.10248）；`bash -n war3rs.sh` 通过（GNU bash 5.3.15(1)-release）。两个 shell 运行环境均可用，无「未验证 shell」项。
- 共享 `dist/` 6 个文件哈希前后逐字一致（`game_client.exe` `1f2f4eeb91cb…`、`manifest.txt` `56cdcdcc6321…`、`使用说明.txt` `46401ce6a093…`、`menu-preview-dev/menu_preview.exe` `a51d23672084…`、`menu-preview/manifest.txt` `b19ba5339cc5…`、`menu-preview/menu_preview.exe` `276d3d34a84f…`）。
- 全量未跑（多窗口令）；本窗仅跑脚本定向检查与模拟矩阵，未跑 cargo 构建/测试。

## 残项与交接

- `docs/ACCEPTANCE.md` §六 REPRO 仍记「实质未验」；本窗模拟只证明清单完整性+候选字节对比的控制流，真实构建可复现性仍按现有裁决，需真实 cargo 双跑另验。
- `docs/P4_PACK_RESEARCH.md` 消费注记 2：增量 vs clean 跨构建路径字节级可复现未成立，未定因、未扩口径。
- 既有编码差异保留：PS 5.1 `Set-Content -Encoding UTF8` 写 BOM+CRLF，bash 写无 BOM+LF；两脚本各自解析自身产物正常，未改清单格式。
- 旧清单大写十六进制摘要按大小写不敏感归一为小写后视为同一有效摘要（两脚本一致）。
- 损坏基准当前选择「拒绝并留原产物」；若后续要改为「重建首跑基准」，须同步改两脚本与本节约定。
