# 2026-11-17 E-0246 popupface 消费改写刀（dev-gndx-groups 续窗·刀2）

## 目标

P1 弹窗面消费：E-0246 明示「popupface 消费改写归写码窗」——按勘正后三层
模型重写 `glue/popupface.rs` 及其消费面。

## 证据契约

- 原版输入：FUN_6f090b00 调用站点（key@ECX/dest@EDX/size@栈）+DialogWar3
  显示/关闭链+响应回调分支。
- E-ID：E-0246（事实①②③④；raw 12 件+摘要 76/76 在库）；零新 REA job。
- 资源路径/字段：§B 站点三元组（25 站 size/dest/key 钉值）；§C 显示/关闭
  链锚（单例 0x6fbe535c/模式表 0x6f97587c/staging 0x6fb68f00/事件键
  0x40090064/处理器表 0x6f95cd30）；§D kind 模型；§E SHAPE_ONLY 补契约。
- 输出/副作用：popupface 三层承载（取串原语+真弹窗链+响应 kind）；
  window_type→buffer_size 域重命名（screenmgr PopupRequest/ExtEvent/
  pageflow）；bnet/semantics 四行证伪改写+两行钉值重标；VR c0 勘正
  （buffer=None+TextOnly）。
- 实现位置：glue/popupface.rs（重写）+screenmgr.rs+screenmgr/route.rs+
  pageflow.rs+pageface.rs+mod.rs+bnet/semantics.rs+cases/skirmish_play.rs+
  三测试档。
- 定向验收：见下。
- 未决差异：弹窗 UI 帧树构建（DialogWar3.fdf 实例化+回调回投）沿留=
  下一消费刀候选；e0246 未决①-⑥原样。

## 资源/REA 依赖

零新 REA job（纯消费在库 E-0246）；语料不触。

## 验证结果（实际输出）

cargo test -p war3 --lib glue（120 过含 popupface 单测 9）/--test
p1_page_flow_state 9/pages_vertical_e0008_e0101 5/loading_vertical 3/
glue_bnet_e0118 4/glue_cases_skirmish_e0229 16/glue_cases_e0144 23/
screenmgr_ext 11/screenmgr_closure 7/screenmgr_bnet 4/screenmgr_loading 6/
p0_pages 5/p1_menu_chain 6——全绿；cargo check --all-targets 零错误
零新警；rustfmt 触及文件 clean。
