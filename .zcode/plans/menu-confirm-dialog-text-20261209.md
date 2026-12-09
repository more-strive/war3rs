# CONFIRM-DIALOG-TEXT-W 分辨率确认弹窗文字面修复任务记录（2026-12-09，菜单台账第 142 轮）

## 目标

用户回执「选择了分辨率，出现的按钮上面没有文字啊」（R140 包 `47530ac7…`，源 `160f420b` 目测报障）：分辨率确认弹窗（E-0315 事实④ case 0x0d→15s 确认链）文字面修复。零 REA job、零新 E-ID、零 War3.exe 启动/attach、零视觉判读。

## 证据 ID／依赖

- 查库引用（零新 job、EVIDENCE 零改动）：E-0315 事实④（`ResolutionMenu` case 0x0d 触发确认弹窗＋`slot57/slot58` 确认/取消 case 0x17/0x18＋内嵌计时器）；语料 `OptionsMenu.fdf` 691–760 行（`OptionsConfirmDialog` 五静态文字面＋按钮 GLUETEXTBUTTON/ButtonText 声明）；出字链＝屏文字站同源（dialog 站 `atlas://frizqt/dialog-page{k}` 页推进先例）；无锚按钮字帧父矩形回退＝atlas.rs `solve_frame` 既有语义（主屏按钮字面链）。

## 根因

runtime 确认弹窗渲染块（`cur==3`+`confirm.open`）只走图像 quads（walk＋`frame.append`），零文字发射——五静态面（Title/Info/TimeoutLabel/OKButtonText/CancelButtonText）全部缺失：按钮底框可见而字不在＝用户所见。发射站与回退语义均在库，缺口仅接线。

## 落码

- 确认弹窗块镜像 dialog 站：`page_base=cdlg.textures.len()`→`emit_screen_text_quads_with_state_xy`→字形页后推（`atlas://frizqt/confirm-dialog-page{k}` 独立缓存键）→`frame.append`。
- 倒计时 VALUE 帧（无静态 Text）零出字承载＝原版 SetText 站未取证（沿留）。
- 随刀勘误：R139 套件 `menu_popup_items_e0334` 顶层 fontraster 门内导入移入门内 mod（default 档 all-targets check 红——R139 检查口径漏 default 档，如实登记）。

## 验证结果（定向口径——全量未跑〔多窗口令 2026-12-05〕）

| 项 | 读数 |
| --- | --- |
| 新套件 `menu_confirm_dialog_text_e0315` | **2/2**（S1 default／S2 fontraster） |
| R139 套件回归（default 档 check 修复后） | `cargo check -p war3 --all-targets` EXIT=0 |
| 同域回归 | menu_options_widgets_e0315 6/6·menu_text_emission_e0315 8/8·menu_text3_e0334 17/17·menu_editbox_caret_e0315 9/9·game_client_menu_mouse 9/9·menu_host_display_e0337 4/4（fontraster 门批；首跑 LNK1104 一次重试收敛） |
| rustfmt | 本刀 hunks 幂等；runtime 预存漂移 hunks 不整文件重排 |

## 未决项

- 倒计时数字显示面（`OptionsTimeoutValue` 每秒 SetText）——原版站未取证（E-0315 事实④只载计时器拆装），取证后消费。
- 按钮 TEXT 子帧矩形＝发射站父回退语义；layout 求解器矩形表无此帧（两侧求解器差异登记，非缺陷）。
- 出包接续＝第 143 轮。

## 产物与清理

- 触及文件：`menuflow/runtime.rs`（确认弹窗块）·`tests/menu_confirm_dialog_text_e0315.rs`（新）·`tests/menu_popup_items_e0334.rs`（导入勘误）。
- 登记三件：台账 R142 节＋本记录＋TRACKS 141→142（python 字节级 CR 守恒）；README 包指针句归 R142 出包节。