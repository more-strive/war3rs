# MENU-SCROLL-W 续棒：读数锚回写＋slot-71 可见性门接线写码窗（菜单台账 R399）

- **目标**：消费 R398 沿留①②（LIST-ANCHOR-W3 取证 ce80c06a·「回写接线归写码窗」·probe_list_anchor_w3_offsets_visgate 64/64 在库）＝
  - ①`SUBSCREEN_SPECS` 五屏 MapListBox 读数锚 0 占位补正回写（屏 5 +0x2e0 复钉／屏 6 +0x32c／屏 10 +0x1c0／屏 13 +0x2ec／屏 14 +0x2ec 新钉）；
  - ②slot-71 可见性门接线（`FUN_6f28e690` 219 条全形·count≤visible→HIDE vt+0xd0 站 0x6f28e7bf／count>visible→SHOW vt+0xd4 站 0x6f28e77a·门输入 `[+0x1f0]` 条目总数 vs `[+0x224]` 可见容量）。
- **身份核**：开工 HEAD `51febff4`（班中 battle 线前移数笔·菜单台账真尾 R398）＝本窗顺延取 **R399** 零撞号；R397 换队槽位重派（STARTGATE-W）与 R398（LIST-ANCHOR-W3）零涉本窗触及件。
- **证据 ID**：e0320 增补二（五屏 slot55 逐屏定谳：屏 6 存站 0x6f2bcab0·屏 10 存站 0x6f2be126·屏 13 存站 0x6f2c0020·屏 14 存站 0x6f2bd2e0·屏 5 存站 0x6f2bfd27）＋e0169 增补二（slot-71 门全形：门输入/可见容量读法/HIDE-SHOW 站/域A 幂等守卫 0x6f28e719）＋E-0316 Q5（`[+0x224]` 可见容量在档读法）。
- **实现范围**：
  - `menuflow/lan/subscreen.rs`：规格表五屏 host_field 回写＋表头注记换 R398 定谳引用（R396「0 占位」未决解除）；
  - `menuflow/runtime/refresh.rs`：滚动条写站臂＝行计数预取（屏 5/6/9/10/13/14＝`browser.row_count()`＝`[+0x1f0]` 承载；屏 8＝`games.len()`；预取于可变借用前）＋门施加 `count>cap→show`／否则 `hide`（`SubScreenInstance` 守卫位幂等形＝vt+0xd0/vt+0xd4 承载；`visible`＝`visible_cap_ui` 槽 72 容量式＝`[+0x224]` 同源读法）——R396「产品恒显 vs 原版内容适配隐藏」确定性差异登记解除；
  - 陈旧注记修正：五屏臂注释 R394→R396（该臂实际为 R396 落库，R394 号已被 LIST-ANCHOR-W2 取用）。
- **验收输入/预期**：读数锚五钉（`SUBSCREEN_SPECS` 扫描＝屏/帧名/host_field 三列）；屏 5 容量钉值＝⌊(133.75−26.25)/20⌋＝5（`MapListContainer` 高 0.13375 UI·Skirmish.fdf）；门语义＝hide 后 `is_visible` false／show 后 true（守卫位幂等形）。
- **未决项**（照录维持）：R398 沿留①②③（slot-71 行布流段逐句／`[+0x1f0]` 全部写站归属归类／slot-71 caller 链）＋R396 沿留③④（行子件钉面延伸/R138 字号键）＋R390 沿留③④。
- **验证结果**（主树直跑——他窗中间态红已随其落库解除）：
  - `menu_s8rows_slot72_consume_e0169` **8/8**（T0 读数锚五钉＋T7 门语义/容量钉值＝新两测）；同域八套件全绿（s9rows 8/8·maplist_ui_e0317 5/5·maplist_e0316 5/5·sp_pages_e0320 4/4·campaign_scroll_e0322 5/5·lmcreate_widgets_e0325 6/6·lan_subscreen_e0331 19/19·lan_e0325 8/8）；
  - lib menuflow 151/glue 222/render 162；`cargo check -p war3` EXIT=0；触面三件 rustfmt --check 绿（行尾守恒 LF）；
  - **全量未跑〔多窗口令〕**。
