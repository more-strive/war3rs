# 2026-11-20 启动首屏诊断与本地文件归档

- 目标为核对交付包从启动到主菜单的显示结果，并将本地开发产物集中到项目目录。
- 相关记录为 E-0015（启动进入 Title）、E-0126⑩（Title 转主菜单）及菜单验收台账第 32、35 轮。以本机样本核对 War3.exe、Game.dll SHA-256 均与 `docs/EVIDENCE.md` 基准一致。无新 REA 作业。用户本轮授权对预览程序窗口做 OCR 诊断。
- `dist/menu-preview` 原清单指向 `5c89e5e1`，早于窗口修复 `5ef2b030`。执行 `war3rs.ps1 package-milestone` 后校验新产物 SHA-256 为 `cfaf01320ce23b1948a7dc5d41a9dcaaf43975837f09ce147cd4b325e21278ae`，清单记录 `95a65864`。第一次更新后报告与旧包哈希不同，复跑输出 `REPRO ... result=match`。
- 旧包无 `--datadir` 启动时返回 3，报告 exe 同目录缺少 War3.exe 基准文件。显式指向 `testdata/WarcraftIIIFrozenThrone` 后装载通过。用新包和同一资源目录运行窗口模式，使用内存偏好。采集首屏与空格后主菜单的窗口截图及表面回读。
- Windows 简体中文 OCR 在首屏读取到 `Warcraft III`，未读到继续提示。首屏装配日志 `TEXT-EMIT screen=1 frames=0 glyph-quads=0`。主菜单日志 `screen=2 quads=165` 及 `glyph-quads=84`，窗口截图的 OCR 四次只读到徽标附近的 `warcraft lll`。主菜单按钮显示与 OCR 识别能力仍需区分。未改显示或启动代码。
- 本窗工作树 `D:/code/GameCode/war3rs/.worktrees/storage-policy`，独立 target 为目录下 `target/`，纯文档与忽略规则变更，无需创建 target。预览包使用主树现有 build target 发布。诊断原样本、OCR 结果、脚本与日志保存在 `D:/code/GameCode/war3rs/.local/diagnostics/startup-ocr-20261120/`。图像可再生成的派生文件已清理。
- 未决项为 Title 继续提示的运行接线与主菜单上屏文字能否稳定显示。OCR 仅用于本次诊断，原版功能验收继续沿用原有证据合同。
