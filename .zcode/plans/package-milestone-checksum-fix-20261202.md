# package-milestone 产物校验与失败路径修正窗（2026-12-02）

## 目标

修正 `war3rs.ps1` / `war3rs.sh` 的 `package-milestone`：旧实现先从旧清单读 `sha256`，
随即覆盖 EXE 与 manifest，最后才判双跑是否一致；且完全忽略已有的 `source-commit` 字段。
本窗改为「先校验候选、再发布」：按 `source-commit` 判定基准归属，候选哈希失配时
非零退出且保持上一跑产物/清单字节不变；发布环节失败时回滚，不留下「新候选+旧清单」
的伪成功产物。

## 依据

- 必读并核对：`AGENTS.md`、`docs/PROJECT.md`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、
  `docs/COLLABORATION.md`、`docs/P4_PACK_RESEARCH.md`（§7 与 2026-11-13 消费注记 1/2）。
- 双跑口径（P4 §7④ + 消费注记 1）：**同源码提交、同构建条件连续两跑**产物哈希一致方绿；
  消费注记 2 的跨构建路径（增量 vs clean）字节级可复现未成立，本窗不扩大口径。
- 身份锚核对（EVIDENCE 基准表 / P4 §2 / E-0001、E-0033）：本地
  `testdata/WarcraftIIIFrozenThrone/War3.exe` = `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（514,536B），
  `Game.dll` = `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（13,187,048B）；
  与索引及 P4 §2 表逐字一致。
- 工具纪律：E-0028（PowerShell 原生调用退出码经 `$LASTEXITCODE` 原样回写，不吞错）；
  清单字段/资产黑名单/失败退出码/各自 feature 配置一律沿用现状。

## 资源与 REA 依赖

- **零新 REA job、零原版启动或 attach**；只做静态 hash 核对、脚本改写、自产/合成产物验证。
- 夹具（git 忽略）：`.local/packfix-20261202/`，含 `bin-win/cargo.exe`（本地编译的假 cargo）、
  `bin-sh/cargo`、`cargo_fixture.rs`、`old-ps1/`、`old-sh/`、`fix-ps1/`、`fix-sh/`、
  `fix-ps1-fail2/`、`fix-sh-fail2/`、`fix-sh-fail3/`。夹具通过 `PACKFIX_ROOT` /
  `PACKFIX_CANDIDATE` 控制合成候选内容（`alpha`→`08ca3e30…`、`beta`→`6bb9a68d…`），
  不触碰共享 `dist/`。
- 共享 `dist/menu-preview/` 原产物（exe `5211f6bf…`、manifest `e47a4ca5…`，
  source-commit `f5eab4d2…`）在真实双跑前备份到
  `.local/packfix-20261202/shared-dist-backup/`；夹具路径全程独立。

## 实现范围（仅此三文件）

- `war3rs.ps1`：读取旧清单 `sha256` **与** `source-commit`；仅当提交相同才构成该提交的基准，
  失配立即 `exit 1` 且不写 dist；发布改为暂存→核对暂存哈希→备份旧对→两步移动→回读
  （manifest 可解析、`sha256`=实际 exe、`source-commit`=当前提交）→清理；catch 逐步隔离回滚。
- `war3rs.sh`：同口径；`hash_file()` 统一 sha256sum/shasum 路径；发布事务与回滚同上；
  manifest 仍写原有 `features=render, fontraster` 字段，构建仍用原有 feature 配置。
- 本任务记录。未触碰 `package` 成品分支、metadata 目标目录解析、黑名单断言、清单字段集、
  失败退出码（build rc / metadata 125 / 产物或哈希/git 失败 1 / 无哈希工具 127 / 失配 1）。

## 验收：先复现旧缺陷（隔离夹具）

| 侧 | 步骤 | 命令/条件 | 退出码 | 实测哈希 |
|---|---|---|---|---|
| ps1 | 旧脚本首跑 alpha | fixture `old-ps1`，候选 alpha | 0 | exe `08ca3e30f26293c0fb8fdc57066774f3c6c146dd4a78617b9fb3c7e68e5f6e45`，manifest `de3df43aa6bf17e80513f23e0c7725184369b9a8c5eba2ec2b09588ec0f93ab5` |
| ps1 | 旧脚本第二跑 beta（同源哈希变化） | 同上，候选 beta | 1 | exe 被覆盖为 `6bb9a68dd036621c1acfe72c59afc4d984eee149939082e631e65087345741b3`，manifest 变 `24941067ed006688cfd3befb5e6fa87c7ed87e926a8d9e6ded13b78767afe9db`——上一跑字节不可核对（缺陷坐实） |
| sh | 旧脚本首跑/第二跑 | fixture `old-sh`，alpha→beta | 0 / 1 | exe `08ca3e30…`→`6bb9a68d…`，manifest `90fcd00c87ee4680b76ea46475145f18edbc6c9a561c1f524087cdfbfaaf5d56`→`a86a1fbaa95d1da18a576c8764776390fb27be7d70aa9bcf2bb8291d4785c1d7` |

## 验收：修正后三条路径（隔离夹具）

| 路径 | 侧 | 命令/条件 | 退出码 | 实测 |
|---|---|---|---|---|
| 异提交→新基准 | ps1 | fixture `fix-ps1`，种子清单 `source-commit=1111…` + 旧 exe `542b11a1…`，候选 alpha | 0 | `REPRO baseline-reset previous-commit=1111… current-commit=f2339ee0…` + `first-run sha256=08ca3e30…`；新 manifest 字节 `de3df43a…` |
| 同提交两跑匹配 | ps1 | 同上再跑 alpha | 0 | `REPRO previous=08ca3e30… current=08ca3e30… result=match`；exe/manifest 字节不变 |
| 同提交哈希变化 | ps1 | 同上改候选 beta | 1 | 报 `double-run hash mismatch … published artifacts left untouched`；exe 仍 `08ca3e30…`、manifest 仍 `de3df43a…`，无 stage/bak 残留 |
| 异提交→新基准 | sh | fixture `fix-sh`，种子清单 `2222…`，候选 alpha | 0 | baseline-reset + first-run；exe `08ca3e30…`、manifest `90fcd00c…` |
| 同提交两跑匹配 | sh | 同上再跑 alpha | 0 | result=match，字节不变 |
| 同提交哈希变化 | sh | 同上改候选 beta | 1 | exe `08ca3e30…`、manifest `90fcd00c…` 均不变 |
| 发布失败回滚 | ps1 | fixture `fix-ps1-fail2`（把已发布 exe 路径做成目录，候选哈希与清单匹配，发布后回读必失败） | 1 | `publish failed: published artifact or manifest missing`；manifest 仍 `de3df43a…`、旧 exe 内容 `4eddd6a9…` 保留；无有效 exe，非伪成功 |
| 发布失败回滚 | sh | fixture `fix-sh-fail2` / `fix-sh-fail3` | 1 | manifest 仍 `90fcd00c…`、旧 exe 内容 `b8787824…` 保留；无 stderr 残留噪声（fail3 复验） |

## 验收：实际执行（非夹具）

环境：默认 PATH 无 cargo；验证时置 `RUSTUP_HOME=C:\Users\Administrator\.rustup`，
PATH 前置用户 home toolchain `bin` 与 `D:\c-migrated\.cargo\bin`；PowerShell 5.1 的
`Start-Process` 会撞重复大小写 proxy 环境变量，运行前在进程环境移除
`HTTP_PROXY/http_proxy/HTTPS_PROXY/https_proxy`（环境问题，非脚本改动）。

1. `& 'D:\code\GameCode\war3rs\war3rs.ps1' -Command build` → EXIT=0，
   `Finished release profile [optimized + debuginfo] target(s) in 4m 03s`。
2. 真实预览包第一跑（同命令 `-Command package-milestone`，HEAD=`297a59fd3221124ee4f557a8b870a7053d4cd643`，
   旧清单 source-commit=`f5eab4d29aca7acf6fe7f5b9f7e55271cb34d6fe`）→ EXIT=0：
   `REPRO baseline-reset …` + `first-run sha256=47bd7af6e2bb40e6d7d451df5c2538d2a6428fed3e9eaa49d9676fc5b7ac2cdf`；
   exe=`47bd7af6…`，manifest 字节=`c44fbd6551e582363a6e7d9f66c34e570d2d3b74a2fdae63030d29c1706d673a`。
3. 真实预览包第二跑（HEAD 仍 `297a59fd…`，构建增量 1.24s）→ EXIT=0：
   `REPRO previous=47bd7af6… current=47bd7af6… result=match`；exe/manifest 字节未变，dist 无 stage/bak 残留。
4. Bash 侧：`bash -n war3rs.sh` 通过；`bash ./war3rs.sh build` → EXIT=0
   （`Finished release … in 0.94s`）。**Bash 侧验证范围＝语法 + 隔离夹具三路径/发布失败 + 真实 build 入口**；
   未对共享 dist 再跑真实 `package-milestone`（避免改写 ps1 发布的 win32 清单以及重复建立基准）。

## 未决项 / 交接

- 真实双跑的源码提交是 `297a59fd…`（他窗当轮落库）；本窗提交后 HEAD 变化，下一跑按新规则会
  先 `baseline-reset` 再建立本窗提交的首跑基准，第二跑才比较——请整体验证窗口据此判读。
- 双跑结果是**增量构建路径**的连续两跑；跨 clean/rebuild 的字节级可复现仍为
  P4 消费注记 2 的原未决，本窗未定因、未扩口径。
- 实际 build/双跑期间他窗存在在途 crate 编辑（`harness/json.rs` 等；`mpq/mod.rs` 于窗中落库为
  `297a59fd`），产物属当时工作树状态，非「干净提交态」验收；按 AGENTS 相邻共享面纪律如实登记。
- `war3rs.sh` manifest 的 `features=render, fontraster` 与构建实参所含 `win32` 不一致为既有字段现状，
  本窗按「保持现有清单字段/feature 配置」原样保留，未擅自对齐。
- 发布失败注入使用「把已发布 exe 路径做成目录」的机械手法；注入目录内残留的 stage 文件只属夹具，
  不在共享 dist。共享 dist 现为真实双跑产物，原产物备份在上述 `.local/` 路径。
- 零新 REA job、零原版启动/attach、无视觉模型参与。
