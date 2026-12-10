# 屏 3 分辨率下拉（2026-12-10）

## 目标与认领

承接 R160 预览包的屏 3 两条点击轨迹。开工 HEAD `24bd6035`。本窗负责分辨率模式供给与屏 3 输入，屏 11 聊天及音频保留在各自窗口。开工时 `options_widgets.rs` 有在途诊断，另有两个未跟踪分辨率套件，按共享盘面处理。

## 证据契约与依赖

- 基准哈希吻合。`War3.exe` `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`，`Game.dll` `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- E-0337 ①–④、D1/D2、增补 E1–E5。GDI 枚举以宽度及色深过滤，模式表单源去重后按组投影，当前宿主组为 0，项目按表序装填。选择变化后确认只提交投影行号，取消恢复已提交选择，屏 3 OK 才顺序写 id0–4 并广播保存。
- E-0315 ①④⑤、E-0334 ④、E-0244 同钮链。`ResolutionMenu` 的标题按钮填满控件矩形，标题点击展开，项目几何沿用 `CMenu::Layout`。视频面板初始隐藏，空表与禁用门按现有控件契约处理。`ResolutionBackdrop` 是装饰帧。
- MPQ 覆盖序 War3 → War3X → War3XLocal → War3Patch，生效 `UI\FrameDef\Glue\OptionsMenu.fdf` 由 War3Patch 提供（27,371 B，实读 SHA-256 `9fbd1b7013d0d33b22989cdf89034b7361bdae08dcffb584a062cefd9d27fe85`）。仓内 FDF 解析器 war3 0.1.0 走模板继承及布局转换。真档标题宽高 `0.1775 × 0.025`，相对装饰框 TOPLEFT 偏移 `(+0.012, −0.013)`，装饰框宽高 `0.256 × 0.053`。
- 复读 `e0337a2/f/i/k/l` 原始输出的 `content[].text` JSON → `normalized_result`，依次对合 `FUN_6f0e7b70` 枚举、`FUN_6f026e90` 去重、`FUN_6f299570` 组投影和装填、`FUN_6f29be20` 初选、`FUN_6f2960d0` 提交索引。解析输出在 `.local/e0337w/raw-resolution-readout.txt`。E-0315 使用在库 `e0315-options-widgets-emu.txt`，E-0334 使用事实④及在库项布局证据。

## 复现输入与预期

- 重放 R160 `(489,236)` 和 `(243,236)/(170,236)/(320,236)`，记录实际命中控件及该控件的开态。使用同一生产布局获取真正的 `ResolutionMenu` 标题框后，再独立点击标题和异于当前选择的项目。
- 注入包含合法行、过滤行及重复刷新率的已知源表，经 `finalize_mode_table` 投影。合法表使 Video 标题命中可展开；空表命中不展开；隐藏或禁用面板不展开。验证确认、取消及屏 3 OK 的写入边界。
- 以自产 `menu_preview` 读取当前宿主，记录源行、投影行、Video 状态、命中 `FrameId`、可用状态、项目数和开态。只走既有原语与事件入口。

## 复现与实现范围

- 基线重放 `.local/e0337w/diagnostic-res.log`。Video 可达；`(489,236)` 真 miss；同排左侧命中 `AnimQualityMenu` 并展开其三项。真正的 `ResolutionMenu` 在生产文字布局下为 `[156,152,334,177]`，单独点 `(245,164)` 已证 28 项可展开，第二项进入 15 秒确认。故 R160 的两类采样均未命中分辨率标题。
- 生产标题的已证断点是直接在按下展开，抬起落通用路由而报 `release-without-press`。按 E-0315④ 标题按钮 `0x40090064` 与 E-0174 同钮链，将分辨率展开接到抬起时的同标题命中。窗口入口的枚举缺席应走空表，已有 headless 测试表独立沿用。
- 屏 3 路由持有已消费的分辨率标题、展开菜单和确认框点击的抬起边沿。项目命中沿用现有弹窗矩形及 `apply_popup_pick`，确认与取消仍走已有事务。主路径回归从主菜单点击进入 Options，走生产装配、Video 切换和鼠标输入口。

## 未决

- E-0337 E3/E4 设备重切与 D3D 枚举沿留。本次验证窗口化预览的模式表、控件路由和偏好事务。

## 验证结果

- 已知表注入 4 条源行，经宽度门、去重和 75 Hz 择优后投影 2 条。复现 R160 的两个入口结局，跨框抬起保持关闭。当前选项、空枚举、空表、禁用控件和隐藏面板均按相应状态处理。确认提交第二项，屏 3 OK 顺序写 `(1024,768,32,0,75)` 后保存广播。取消恢复首项。
- 自产 `target/debug/menu_preview.exe`（SHA-256 `a31a86bac2243663c002401be54cda0849b65927faf0be0b6ce9c38e839538f4`）使用现宿主 DISPLAY1 和内存偏好后端。GDI 源 385 条，全过过滤门，去重并投影为 28 项，首两项 `3072x1920x32`、`640x480x32` 均 75 Hz。Video 活动为 `Some(1)`。R160 轨迹一 `(489,236)` 为通用路由 miss。轨迹二的三个实送点 `(245,236)/(171,236)/(321,236)` 命中动画质量 `FrameId(230)`，enabled=true，三项且 open=true。分辨率在 `(245,164)` 命中 `FrameId(210)`，enabled=true、28 项且 open=true。选第二项先取消回索引 0，再选并确认提交索引 1。整段分辨率点击链无孤立抬起，屏 3 OK 成功退回主菜单并发出保存广播。
- `cargo check -p war3 --features render,fontraster,win32 --lib --bin menu_preview` EXIT=0。相同特性的定向套件 `menu_popup_items_e0334` 5/5，`menu_options_widgets_e0315` 6/6，`menu_options_ok_write_e0337` 4/4，`menu_host_display_e0337` 4/4，`evidence_index_format` 6/6。在途预备套件 `menu_resolution_popup_e0337b` 另跑 5/5。生产入口单测过滤 `menu_resolution_popup_e0337w` 2/2。实际日志见 `.local/e0337w/{check-final,regressions-final,production-final,window-final,window-final-driver,host-modes}.log`。
- 全量未跑（多窗口令）。验证使用真档静态解析、定向测试及自产预览。零新 REA job，零 War3.exe 启动或 attach，零视觉模型和 OCR。
