# 进度评估·建议执行轮（2026-11-25）任务记录

## 目标

用户令「那按建议跑一轮」＝执行 `progress-assessment-20261125.md`「待裁决与建议」中本窗可做的部分。撞面：工具脚本 `war3rs.ps1`／`war3rs.sh`、`docs/matrix.md`（只追加）、`docs/ARCHITECTURE.md`（重写过期段）、`README.md`（菜单像素面一段）、`docs/P0_EVIDENCE_GAPS.md`（追加一段）、新增测试 `crates/war3/tests/native_coverage_audit_e0211.rs`、worktree 登记元数据。不触 `crates/war3/src`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、各证据详情档与他窗台账。

## 基点与身份

开工 HEAD=`1fd7f6b5`；轮中他窗落 `3483e520`（纯文档）。Game.dll `e04d1716…09d0c3a`／War3.exe `487622df…e5e0f2` sha256 实测与登记一致。零 REA job、零 War3.exe 启动／attach、零视觉模型或 OCR。

## 证据 ID 与资源依赖

- E-0211（native 注册表全表 1291；`evidence/summaries/e0211-natives.txt`）、E-0130（`Scripts\common.j` 生效档 War3Patch.mpq，166690B）——审计测试名册与断言面。
- E-0269／E-0278（melee 116 名审计口径先例 `melee_closure_audit_e0269.rs`）——分类法沿用。
- E-0250 增补三【九】（运动 BSS cell 六锚）、E-0303／E-0290（混合档注册链）、E-0297⑤、E-0270——报批单所列各项的出处。
- 矩阵补行所引各 E-ID 的状态、开发列与增补 token 均取自 `docs/EVIDENCE.md` 索引原文（2026-11-25 现值）。

## 实现范围

1. **打包脚本路径失配修复**（`war3rs.ps1`／`war3rs.sh`）：产物路径改为经 `cargo metadata --format-version 1 --no-deps` 解析 cargo 实际 target 目录（不写死目录名；ps1 临时切 UTF-8 解码防非 ASCII 仓库路径被代码页改坏；两脚本失败均以 125 退出，沿「退出码不可读=响红」纪律）。原因＝`.cargo/config.toml` 已钉 `target-dir="target2"`，脚本仍读 `target\release`（盘面为 11-23 旧件），会拷旧包并报假 REPRO match（菜单台账第 42 轮）。
2. **重打预览包**：修后连跑 `package-milestone` 两次。第一跑 EXIT=1＝与旧基线 `ad9e3443…` 比对不一致（代码已变，属预期；产物与清单已写），第二跑 EXIT=0 `result=match`。产物 `dist/menu-preview/menu_preview.exe`＝`target2\release\menu_preview.exe`＝清单 sha256 `255a5da6…686fb3`，9,461,760B，mtime 11-25 20:14:45，`source-commit=3483e520`（=HEAD）。**限定**：第二跑 cargo 零重编（0 行 Compiling），match 是同一文件的空比对，不构成实质可复现验证（验收档差异报告行 11 在案）。本包含第 44 轮（天空根因）与第 48 轮（静态色施加）代码；修复前 `dist` 里是 11-24 22:45 的旧包。
3. **native 支持面审计测试**（`crates/war3/tests/native_coverage_audit_e0211.rs`，2 测）：对 `NATIVE_TABLE` 全 1291 名做桥级空参探针并按命名族出台账；断言面只锁「各类之和=表长」「表内名不落 NotInTable」「common.j 声明全在表」，不锁支持数。结果：全表有臂 234／未转录 1057；common.j 声明面 1160 名有臂 234（ArmedOk 200＋臂内结构化拒 34）／未转录 926；Panic=0。`NATIVE_AUDIT_NAMES=1` 时附各族未转录名单。核对中排除了一处疑点：本版 common.j 本身无 `GetTimeOfDay`／`SetTimeOfDay`（非注册表缺名）。
4. **矩阵补立**（`docs/matrix.md`，+67 行、44 个表格行，纯追加）：第 3 节前言补一段口径；3.1 世界场景与呈现 8 行、3.2 对象数据／脚本门／音频／录像 6 行（已挂号未立行）；3.3 未挂号子系统 15 行（英雄、物品、技能、昼夜／天空、天气／闪电／特效、任务／排行榜、图像、游戏缓存、存档句柄、地形、AI、订单、单位、生命值＋一行各族余量摘要，未转录之和=926）；新立第 4 节 P3 11 行（战役运行时、对象档、联网入口、Battle.net 连接链、LAN 投递、网络封包、GOM case2、错误与异常路径、配置组合、更新器路径、片头与过场）。
5. **文档刷新**：`docs/ARCHITECTURE.md` 由 11-14 版重写为 11-25 结构（依据 `lib.rs` 模块声明与各文件档头；「当前边界」按现行事实改写）；`README.md` 菜单像素面一段更新到第 48 轮；`docs/P0_EVIDENCE_GAPS.md` 追加一段开发列漂移核对注。四份文档保持纯 CRLF、零裸行尾。
6. **worktree 清理**：prune 6 条失效登记（wt-f1..f4／wt-ka／wt-kb，目录已不存在）；移除 `D:/Code/war3rs-headcheck`（重立项前 11-09 的干净检出）。该目录内有指向主仓语料的 junction，先以非递归删除单独移除链接并复核语料指纹（顶层 3 项／二层 25 项／990,013,928 字节，前后一致）后再 `git worktree remove`。
7. **运行期探针批量报批草案**（`runtime-probe-batch-request-20261125.md`）：菜单态一批（混合档规则／Logo 平移值／定时器值源／Title 门时序，建议启动 2 次＋按键 2 次）、对局态一批（运动执行核六个固定全局锚，建议启动 1 次＋按键 1 次）；未执行。

## 未做与未决

- **未执行、待用户**：运行期探针两批（须明确同意启动次数／按键／机器）；首帧确定性取帧、REPRO 处置、默认门是否覆盖预览包特性集三项裁决；第 44／48 轮后的目测复验（预览包已备，见 `dist/menu-preview/`）。
- **未清**：`D:/tools/w3rs-freeze-g6impl`（11-08，重立项前）含 5 个未提交改动（Cargo.lock、w3bridge／w3jassvm 四文件）且带指向主仓 `target` 的 junction——改动未保全，不动；兜底补丁存 `.local/progress-assessment-20261125/freeze-g6impl-uncommitted.patch`（381 行）。
- **未做**：`tick_exec.rs`（5004 行）拆分——对局窗在途面，须独立重构班；「主线回到 melee 完整一局」是派工方向，非本窗可执行。
- **顺带发现**：HEAD lib 存量编译警告 14 条（`attack_chain.rs:1119/1122` unused doc comment、常量命名、未用变量等），非本窗引入，未处置。
- 矩阵 3.3 的族为名序机械分组，不是原版分类；行内「有臂」不等于行为闭合。

## 验证结果

- **最终态**（HEAD `3483e520`＋本窗未提交改动；收班复核 main 无前移）：`./war3rs.ps1 test` **EXIT=0——290 个结果块（289 个测试二进制＋1 doc-tests）、2940 passed／0 failed／0 ignored**，零 FAILED 行、零 LNK1104；`./war3rs.ps1 build` **EXIT=0**（release 7.41s，lib 存量警告 14 条）。较轮前基线（289 块 2938/0）恰增 1 套件 2 测＝本窗新增审计测试。日志 `.local/progress-assessment-20261125/final-{test,build}.log`、`final-meta.txt`。
- **轮前基线**（代码面 `1fd7f6b5`）：同口径 289 块 2938/0/0、build EXIT=0——见 `progress-assessment-20261125.md`。
- **打包**：`package-milestone` 修后两跑＝EXIT 1（与旧基线不一致，预期）→EXIT 0（match，空比对）；产物／target2 产物／清单三方 sha256 `255a5da6…686fb3` 一致，`source-commit=3483e520`。sh 侧路径管线以脚本原句在 Git Bash 单测通过（解析得 `target2`）；`bash -n` 与 PowerShell 解析器均无语法错。
- **worktree**：语料指纹删链接前后一致（3／25／990,013,928）；现存登记＝主目录＋`w3rs-freeze-g6impl`。
- **限定**：工具链 cargo 1.99.1；默认 feature 不含 fontraster／win32／harness，门后代码与 26 个 required-features 测试目标不在本门内；日志未检出 `SKIP_ENV` 类跳过标记。以上均为工程门禁，不构成任何原版一致性验收；D1–D6 本轮未复验。

## 用户目测（2026-11-25，收班后）

- 新包 `dist/menu-preview/menu_preview.exe --datadir testdata/WarcraftIIIFrozenThrone`（交互窗口，800×600，RTX 3060 Vulkan，`quads=165`，`DUMP-CAM near=331.0`）打开后由用户本人目测：**「与 war3 还是有差距」**——菜单像素面仍未通过；用户令=先提交本轮改动，再取证一轮，之后才做修改开发。
- 开窗前同口径确定性读数（`.local/progress-assessment-20261125/readout_preview.py`，定义取自菜单窗 `gapgrid`／`frames-summary`／`bright.py`；零视觉判读）：

| 帧 | 上带三格 luma601 | 中行首格 RGB | 全帧均 RGB | bright |
|---|---|---|---|---|
| 修复前包 a2-mm×5（本机 11-24 22:47） | 15.6／6.3／18.3 | (76, 82, 92) | (53, 57, 65) | ≈22,495 |
| 新包 ×2（t=126ms／14ms） | 71–77／23–25／57–60 | (87–89, 93–96, 100–107) | (66, 70, 78–81) | 23,092–23,469 |
| 原版参考图（台账记载） | 135／173／141 | (153, 153, 176) | (103, 107, 127) | 238,508 |

- 读法：上带与第 44 轮修复后区间一致（包内确为修复后代码）；对参考图仍差——上带第二格 23–25 对 173，全帧均约 1.5–1.6× 偏暗；中行首格比第 44 轮所记 (61, 64, 80) 亮，未归因（第 48 轮静态色施加／机器／取帧相位三候选）。新包两帧互差 22% 像素，旧包五帧两两 3–5%——样本仅两帧，但与「首帧 dump 非确定」待裁决项相关。

## 文件清单（提交前）

- 改：`war3rs.ps1`、`war3rs.sh`、`docs/matrix.md`、`docs/ARCHITECTURE.md`、`README.md`、`docs/P0_EVIDENCE_GAPS.md`、`evidence/harness/menu-acceptance-20261119.md`（一条工程面注记）
- 新：`crates/war3/tests/native_coverage_audit_e0211.rs`、`.zcode/plans/progress-assessment-20261125.md`、`.zcode/plans/progress-assess-round1-20261125.md`、`.zcode/plans/runtime-probe-batch-request-20261125.md`
- 本地物（不入库）：`.local/progress-assessment-20261125/`（门禁日志、打包日志、native 台账输出、兜底补丁）、`dist/menu-preview/`（预览包，gitignore）
