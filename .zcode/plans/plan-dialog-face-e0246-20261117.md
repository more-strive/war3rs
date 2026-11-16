# 2026-11-17 E-0246 弹窗 UI 帧树构建刀（同窗·刀6）

## 目标

E-0246 续刀：`DISPLAY_UI_PENDING` 的 UI 构建面——DialogWar3 单例运行面
（装配/显示/关闭/模态）落码。

## 证据契约

- 原版输入：DialogWar3.fdf 帧树+8 绑定名+模式 0..3+kind 令牌+文案。
- E-ID：E-0246 事实②（显示/关闭/模态编序）×E-0178 §A1（8 按名绑定偏移
  0x18c..0x1a8——模式组帧定名=DialogButton{OK,Yes,No}Backdrop 交叉闭合）；
  零新 REA job。
- 输出/副作用：`dialog/face.rs`（DialogWar3Face：assemble/show/close/
  is_modal+dialog_scale；按钮组显隐=三 Backdrop 帧 flags_c 低 2 位模型承载
  ——vt+0xd4/0xd0 对 +0xb0 逐位写方未证注记）。
- 实现位置：dialog/face.rs+dialog.rs 注册+tests/dialog_face_e0246.rs。
- 定向验收：lib dialog::face 2/2+dialog_face_e0246 1/1+回归 dialog 族。
- 未决差异：模式模板消费帧（记录面）；屏恢复（[0x5f]→当前屏）归
  screenmgr 接线刀；vt+0xd8 销毁不模拟；e0246 未决①⑤沿留。

## 资源/REA 依赖

零新 REA job；语料=Game.dll（sha 门）+war3.mpq（FrameDef.toc 含
Glue\DialogWar3.fdf+三模板）。

## 验证结果（实际输出）

cargo test -p war3 --lib dialog（12 过含 face 2）/--test dialog_face_e0246
1/1（真档全链：8 名全解析+模式 2/0 显隐经 layout_px_rects 行走反映〔隐藏
帧出表〕+模式 3 模态+关闭回投钉值 0x40090064）+dialog_assembly 12/
dialog_e0089 9/mousehit_e0244 4 全绿；check --all-targets 零错误零新警。

## 追记（同窗·刀7：GlueMgr 弹窗宿主接线）

GlueMgr 增 war3_dialog/dialog_screen_hidden 域+三宿主方法（懒建/显示〔当前
屏隐藏+[0x5f]〕/关闭〔屏恢复+回投〕）+ExtEvent 两变体。验证（实际输出）：
dialog_face_e0246 2/2+回归 screenmgr 族 27/pageflow 9/pages_vertical 5/
lib glue 127 全绿；check --all-targets 零错误零新警。
