# 2026-11-17 P1 写码窗·弹窗 UI 帧树构建刀（E-0246 消费，纯消费零新 REA job）

## 撞面让面记录（本窗主事件，先于目标陈述）

本窗按令执行「DialogWar3 UI 帧树构建三刀」期间，并行窗连落四刀覆盖核心面：
- 06df993c（刀6）`dialog/face.rs` DialogWar3Face——装配 8 查名+守卫/模式模板
  记录/三 Backdrop 显隐/SetText/缩放/kind/关闭回投/is_modal（合成+真档
  layout_px_rects 行走反映）；
- 1f09a83e（刀7）GlueMgr 宿主接线——war3_dialog/dialog_screen_hidden+
  build/show/close_war3_dialog+ExtEvent::DialogShown/DialogClosed；
- 84bd54b3（刀8）`glue/getstr.rs` 取串双表域装载。

按先提交保号惯例（AGENTS 多窗纪律/#38），**UI 运行面让面**：本窗已写的
竞争执行体 `DialogWar3Ui`（fdf::instantiate 独立 arena+全序 journal+
staging 回投，~605 行）**外科退出不提交**，其侦查结论（三体伪码复读/
8 绑定偏移序互证/+0x1a0..=三 Backdrop/档位定案）经台账留档供后续刀
复用。收窄为**互补面**（他窗明示沿留「回投→屏槽3 evtrt 直连归后续
消费刀」的前置原语+请求面接线，零运行时竞争）。

## 目标（收窄后）

回投路径消费面+请求面接线升级：KindMatcher 判别器（RESPONSE_SITES
五站点分支结构化）+response_site_at/response_dispatch 两跳；
PopupRequest/ExtEvent::PopupRequested 增 display: DisplayLink（E-0246
事实④——DialogChain 站点才接 dialog::face UI 运行面）；pageflow 弹窗
生命周期台账 DialogUiRecord（DialogShown/DialogClosed 重放）；
DISPLAY_UI_PENDING→DISPLAY_UI_RESIDUALS 语义改写（UI 已落+四残留子面）；
DialogWar3.fdf 档位钉值产品化（本窗侦查定案）。

## 证据契约

- 原版输入：E-0126 事实⑦孪生响应体 kind 分流（+0x14 字段 {==1/==5/其他}
  分支值域）+E-0246 事实③（kind=站点约定令牌）+事实④（DisplayLink 三态）
  +E-0007 行24（DialogWar3.fdf sha b036b6b6…）。
- E-ID：E-0246/E-0126/E-0007；零新 REA job（三体伪码复读自 E-0246 既有
  raw e-display-2lxw/g-class-o55q——查库复读不算新取证）。
- 资源路径/字段：FETCH_SITES display 列（25 行既有）；RESPONSE_SITES
  五站点分支 kind 判别值（原文结构化：VR4≡LS3 {Eq(1),Eq(5),Rest}、
  VR5≡LS4 {AnyOf([0,5]),Eq(1),Rest}、MM 0x14/0x15/0x1c）；DialogWar3.fdf
  档位（本窗实测：war3.mpq 与 War3Patch.mpq 同哈希 b036b6b6…ef452 基档
  ==生效档、war3x/War3xLocal 不含——E-0243 事实④「War3Patch 副本逐字节
  一致」族同形）；顶层 Height 0.2/Width 0.35+8 绑定名全声明（真档全文
  核对）。
- 输出/副作用：popupface（KindMatcher/ResponseBranch.matcher/response_
  site_at/response_dispatch+DISPLAY_UI_RESIDUALS+单测 4）；screenmgr
  （PopupRequest.display）；route（PopupRequested.display+request_popup
  填充）；pageflow（DialogUiRecord 台账+重放）；mod.rs 文档行；测试
  popup_dispatch_e0246.rs（4）+两既有测试档更新。
- 未决差异（保持 Pending 不落值）：回投 staging→事件 +0x14 搬运一跳
  （未决①——dispatch 消费侧以显式观测值驱动，来源不猜）；模板施加
  FUN_6f0a62a0 写方；未决⑤ 按钮注册键与 kind 对应；未决⑥ 缩放域业务名
  （=dialog::face 沿留口径一致）。

## 资源/REA 依赖

零新 REA job。语料 testdata/WarcraftIIIFrozenThrone（Game.dll 动前核
sha e04d1716…）。

## 验证结果（实际输出；冻结树 D:/code/GameCode/war3rs-fz-e0246@1f09a83e
单变量——主树他窗在途挡 lib test，冻结配方隔离验证）

- cargo check -p war3 --all-targets：零错误（冻结树）。
- lib glue 130 过（popupface 过滤 11：原 7+新 4）。
- tests/popup_dispatch_e0246 4/4（display 三态/回投两跳/真档 pageflow
  台账/档位钉值含 War3Patch 同哈希+war3x·War3xLocal 缺席）。
- 回归 13 套件全绿：p1_page_flow_state 9/pages_vertical 5/dialog_face
  _e0246 2/screenmgr_ext 11/screenmgr_closure 7/screenmgr_bnet 4/
  screenmgr_loading 6/loading_vertical 3/p0_pages 5/p1_menu_chain 6/
  glue_cases_skirmish 16/glue_cases_e0144 23。
- 主树组合面（我方改动×他窗已提交 getstr）：cargo check --lib 零错误+
  getstr 2/2+getstr_e0246 1/1+popupface 11 过。
- rustfmt --edition 2021 触及 8 文件全 clean（hudframes/slot3_events
  fmt 差异=HEAD 既有非本刀面）。

## 提交纪律

popupface.rs 混他窗未提交在途 GetStringTables 段（其 getstr 迁移残余）
——blob 直造外科暂存（纯我方版=冻结树验证版）；共享 index 起始空校验+
`git diff --cached --stat` 硬校验+无 pathspec 原子提交。
