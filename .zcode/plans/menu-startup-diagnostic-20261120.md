# 2026-11-20 启动首屏诊断与本地文件归档

- 目标为核对交付包从启动到主菜单的显示结果，并将本地开发产物集中到项目目录。
- 相关记录为 E-0015（启动进入 Title）、E-0126⑩（Title 转主菜单）及菜单验收台账第 32、35 轮。以本机样本核对 War3.exe、Game.dll SHA-256 均与 `docs/EVIDENCE.md` 基准一致。无新 REA 作业。用户本轮授权对预览程序窗口做 OCR 诊断。
- `dist/menu-preview` 原清单指向 `5c89e5e1`，早于窗口修复 `5ef2b030`。执行 `war3rs.ps1 package-milestone` 后校验新产物 SHA-256 为 `cfaf01320ce23b1948a7dc5d41a9dcaaf43975837f09ce147cd4b325e21278ae`，清单记录 `95a65864`。第一次更新后报告与旧包哈希不同，复跑输出 `REPRO ... result=match`。
- 旧包无 `--datadir` 启动时返回 3，报告 exe 同目录缺少 War3.exe 基准文件。显式指向 `testdata/WarcraftIIIFrozenThrone` 后装载通过。用新包和同一资源目录运行窗口模式，使用内存偏好。采集首屏与空格后主菜单的窗口截图及表面回读。
- Windows 简体中文 OCR 在首屏读取到 `Warcraft III`，未读到继续提示。此批截图误截为 413×336，不代表真实 800×600 客户区；`TEXT-EMIT screen=1` 属 Loading 预装配，不能用于判断 Title。保留为诊断历史，不作为窗口验收。
- 本窗工作树 `D:/code/GameCode/war3rs/.worktrees/storage-policy`，独立 target 为目录下 `target/`，纯文档与忽略规则变更，无需创建 target。预览包使用主树现有 build target 发布。诊断原样本、OCR 结果、脚本与日志保存在 `D:/code/GameCode/war3rs/.local/diagnostics/startup-ocr-20261120/`。图像可再生成的派生文件已清理。
- 未决项为 Title 继续提示的运行接线与主菜单上屏文字能否稳定显示。OCR 仅用于本次诊断，原版功能验收继续沿用原有证据合同。

## 呈现接缝修复

- 启动诊断进一步定位 `crates/war3/src/menuflow/window.rs`。`menuflow-present-blit` 原先把 `compose_tex`（背景和模型）送入 swapchain，已经完成 UI 合成的 `final_tex` 没有上屏。改为 blit `final_tex`。
- 窗口复测使用 `Intel(R) Arc(TM) 130T` Vulkan，800×600，资源目录为 `testdata/WarcraftIIIFrozenThrone`。旧捕获脚本的取样坐标无效；此批 OCR 不作为呈现验收。
- 复测窗口日志保存在 `.local/diagnostics/startup-ocr-20261120/present-fix/`。表面回读 `s0` 与 `s2` 已重新生成，主菜单 `SUBMIT-AUDIT` 保持 `quads=165`。OCR 只作为窗口呈现诊断输入，不能替代证据验收。
- 呈现修复提交前 `war3rs.ps1 test` 全量通过（退出码 0）。原有编译警告仍存在于 world_runtime 文档注释、可见性和命名规则，未由本刀引入。

- 2026-11-20 用户裁决：以后只用主目录开发，复用 `target/`。本次呈现修复已合入主分支；清理本任务遗留工作树，不触碰其他任务。
- `a30dcf66` 预览包已更新，重复打包哈希一致（`58316126a3875349e41651ac89dbbb3f43088db677df5a829ee547a7b87bfb29`）。本任务临时工作树与约 7.8 GiB 独占编译缓存已清理。

## 文本资源接线修复契约（写码前）

- 目标：保持 E-0015/E-0162 的 Title 启动及输入切屏不变，修复 E-0124/E-0166 主菜单帧树、E-0275/E-0224 文本产物在窗口呈现时的图集错配；不改变原版文案、字体选择、按钮位置或点击行为。输入为已核验 SHA-256 的本机语料及 `MainMenu.fdf`/字体装配链；E-0277⑦ 的背景→角层→帧树相对顺序不变。无新 REA job，不启动原版。
- 预期：合并某屏的 draw list 时，同步从该屏缓存收集对应纹理载荷；同名图集在未参与绘制的其他屏缓存中不能截获查找。合并保持纹理下标、旗标和 painter 序；版本串和同帧按钮字都使用本批出字后的图集快照。验收：构造同路径的陈旧/有效载荷验证图元使用有效字节；随后打包启动，采集 800×600 客户区并确认切屏后按钮文字出现，而非只看 glyph 提交次数。Title 文字未纳入本刀行为修改。

## 客户区复测与定位

- 修正旧脚本的 DPI 虚拟化问题。以 PID、物理客户区 800×600、无遮挡采样和 `screen=2` 切屏记录为门。旧版表面首帧在诊断 RGBA/BGRA 转换后与 final 480,000/480,000 像素相等；四时点真实客户区的六个主菜单按钮不透明像素与表面对应位置 RGB 全等。因而先前怪相不是本批次的 GPU 提交丢失；按钮底图已上屏，文字载荷错配。
- `refresh` 原来跨所有预装配屏按同名 `atlas://` 取第一个快照，`Loading` 的旧载荷可以遮盖当前屏的有效载荷；第二处是 MainMenu 版本串出字后未覆盖同名快照。现按出图屏同步装配 draw list 和载荷，所有文字出字后才缓存图集。无头回归覆盖同名纹理错配及真语料 Title→MainMenu 切屏。
- Title 仍未装配 UI：`NO-DRAW screen=0 reason=pure-code-title`，分层回读 alpha 非零像素为 0。按键路由保持原样。E-0015 对 `FUN_6f0aa130` 的窗口标题解释早于 E-0224；复读 E-0162 的 `e162a` 原始构造体，能证明 `FUN_6f0a9560` + `SetText("Warcraft III")` 的代码文本路径，不能从中确认所谓继续提示的文案/显示条件。不得用 `LOADING_PRESS_A_KEY` 的裸资源命中替代 Title 引用证据。Title 专属文本装配与进一步原版对拍仍是独立未决项。
