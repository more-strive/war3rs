# 2026-11-20 启动首屏诊断与本地文件归档

- 目标为核对交付包从启动到主菜单的显示结果，并将本地开发产物集中到项目目录。
- 相关记录为 E-0015（启动进入 Title）、E-0126⑩（Title 转主菜单）及菜单验收台账第 32、35 轮。以本机样本核对 War3.exe、Game.dll SHA-256 均与 `docs/EVIDENCE.md` 基准一致。无新 REA 作业。用户本轮授权对预览程序窗口做 OCR 诊断。
- `dist/menu-preview` 原清单指向 `5c89e5e1`，早于窗口修复 `5ef2b030`。执行 `war3rs.ps1 package-milestone` 后校验新产物 SHA-256 为 `cfaf01320ce23b1948a7dc5d41a9dcaaf43975837f09ce147cd4b325e21278ae`，清单记录 `95a65864`。第一次更新后报告与旧包哈希不同，复跑输出 `REPRO ... result=match`。
- 旧包无 `--datadir` 启动时返回 3，报告 exe 同目录缺少 War3.exe 基准文件。显式指向 `testdata/WarcraftIIIFrozenThrone` 后装载通过。用新包和同一资源目录运行窗口模式，使用内存偏好。采集首屏与空格后主菜单的窗口截图及表面回读。
- Windows 简体中文 OCR 在首屏读取到 `Warcraft III`，未读到继续提示。首屏装配日志 `TEXT-EMIT screen=1 frames=0 glyph-quads=0`。主菜单日志 `screen=2 quads=165` 及 `glyph-quads=84`，窗口截图的 OCR 四次只读到徽标附近的 `warcraft lll`。主菜单按钮显示与 OCR 识别能力仍需区分。未改显示或启动代码。
- 本窗工作树 `D:/code/GameCode/war3rs/.worktrees/storage-policy`，独立 target 为目录下 `target/`，纯文档与忽略规则变更，无需创建 target。预览包使用主树现有 build target 发布。诊断原样本、OCR 结果、脚本与日志保存在 `D:/code/GameCode/war3rs/.local/diagnostics/startup-ocr-20261120/`。图像可再生成的派生文件已清理。
- 未决项为 Title 继续提示的运行接线与主菜单上屏文字能否稳定显示。OCR 仅用于本次诊断，原版功能验收继续沿用原有证据合同。

## 呈现接缝修复

- 启动诊断进一步定位 `crates/war3/src/menuflow/window.rs`。`menuflow-present-blit` 原先把 `compose_tex`（背景和模型）送入 swapchain，已经完成 UI 合成的 `final_tex` 没有上屏。改为 blit `final_tex`。
- 窗口复测使用 `Intel(R) Arc(TM) 130T` Vulkan，800×600，资源目录为 `testdata/WarcraftIIIFrozenThrone`。首屏 OCR 读取 `Warcraft III`，主菜单 early/mid/late/check 均读取到包含 `Warcraft III` 的结果。
- 复测窗口日志保存在 `.local/diagnostics/startup-ocr-20261120/present-fix/`。表面回读 `s0` 与 `s2` 已重新生成，主菜单 `SUBMIT-AUDIT` 保持 `quads=165`。OCR 只作为窗口呈现诊断输入，不能替代证据验收。
- 呈现修复提交前 `war3rs.ps1 test` 全量通过（退出码 0）。原有编译警告仍存在于 world_runtime 文档注释、可见性和命名规则，未由本刀引入。

- 2026-11-20 用户裁决：以后只用主目录开发，复用 `target/`。本次呈现修复已合入主分支；清理本任务遗留工作树，不触碰其他任务。
- `a30dcf66` 预览包已更新，重复打包哈希一致（`58316126a3875349e41651ac89dbbb3f43088db677df5a829ee547a7b87bfb29`）。本任务临时工作树与约 7.8 GiB 独占编译缓存已清理。
