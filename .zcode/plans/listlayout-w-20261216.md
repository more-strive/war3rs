# LISTLAYOUT-W 消费落码窗（菜单台账 R431·2026-12-16）

## 目标

消费 E-0169 增补三（slot-71 行布流全形 219 条、[+0x1f0] 三重对象归类、触发链全谱）与增补四–八（slot11 脏标消费门 15 类面、0x6f0a9390 批量装载原语、slot19 滚轮步进臂、slot94 全清、SetPosition 48 宿主表）到产品列表框实现：先逐站对账，再只落确定性差异。MENU-SCROLL-W（fafbbda8／a146299b／a56197a0）只消费了读数锚与 slot-71 可见性门；行布流本体与触发链此前在码侧为「原样照录」。

- 任务书基点 HEAD=7d05a9bb；fetch 后开工 HEAD=48c00bff=origin/main 同点（班中 COCCUP-W/DRAGSCROLL-W/ORDERERR-W/SLOTREBUILD-W/TGA-FULL-W 五笔先落）＝班中他轨取证三笔与 TEAMHDR-W（菜单台账 R430·7b24c3a8）先落＝台账末节现读 R430＝按「先落库保号、后到让号」**本窗改取 R431**（落库基点 51cbefee）。
- 任务面零被消费核对：`git log --since=36.hours` 五笔与本窗四地址（6f28e690/6f297f70/6f297fd0/6f0ab3b0）零交集；`git grep` 四地址在 crates/ 仅既有注记域（listscroll.rs 行窗注记／scroll.rs·textarea·widgets·opttabs·apply·create 的 0x6f0ab3b0 SetPosition 注记）＝36h 零消费刀。
- 基准哈希开工核符：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`（sha256sum 实跑）。
- 纯消费零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零取证探针；全量未跑〔多窗口令〕。

## 证据 ID 与查库先行（命中即引，零重证）

- E-0169 增补三（R400 LIST-ANCHOR-W4）：slot-71 FUN_6f28e690 布流段全形（头段脏标清零 0x6f28e6ac／矩形 vt[+0x10] 0x6f28e6ba／宽 0x6f28e6cd／高 0x6f28e6e9／双有效性门 0x6f28e6de/f5；行窗段 FUN_6f291b10 0x6f28e86a／[+0x218] 门 0x6f28e887／滚动条布局节点 vt[+0x18] 0x6f28e8ae/b1／fstp 0x6f28e8c4／无滚动条支 0x6f28e8d6／行宽参 0x6f28e8da/df/e3；链哨兵 0x6f28e8e8/f0/900/908/a；行四虚调 0x6f28e920/931/968/979/f/985；哨兵步进 0x6f28e993/99/9c/9a4；尾段 0x6f28e9b1-c5/9c7/9cd/9dc）＋[+0x1f0] 三重对象归类＋触发链全谱（slot11 门 FUN_6f297f70＝CListBoxWar3 slot11 vt 0x6f976390：[+0x214] 门 0x6f297f76→vt[72] 0x6f297f81／[+0x210] 门 0x6f297f87→vt[71] 0x6f297f94／尾 FUN_6f0a2300 0x6f297fb7；CMapList 覆写 FUN_6f297fd0＝vt 0x6f9785fc slot11：[+0x23c] 门 0x6f297fd6→FUN_6f2a1500 0x6f297fdf→尾调基门 0x6f298001·ret 0xc 0x6f298008；装载体直调 0x6f29baf0）。
- E-0169 增补二（R398）：slot-71 可见性门（count≤visible→HIDE vt+0xd0 0x6f28e7bf／count>visible→SHOW vt+0xd4 0x6f28e77a＋max 重算＋域A 守卫）＝R399 已消费。
- E-0169 增补四–八（R401/R405/R408/R410/R413）：slot11 泵侧 15 类面／0x6f0a9390 全形／slot19 滚轮臂／slot94 全清／SetPosition 0x6f0ab3b0 全形（钳 [下限+0x1ec,上限+0x1f0]→写 +0x1f4 0x6f0ab3ec→vt+0x108 0x6f0ab3f4→notify≠0→FUN_6f0ab060 0x6f0ab410→ret 8）＋48 宿主表。
- E-0322④（Unicorn Q4-E1..E5）：FUN_6f291b10 反向式 `si=(int)cur（≥total→0、>max→max）返 (int)max−si`＋FUN_6f0ab3b0 钳制域＋滚轮臂。
- E-0317④／E-0316 Q5：行宽算式 w−2×内缩／[+0x224] 可见容量读法；E-0325 增补十一：滚动条帧宽 0.0165（StandardScrollBarTemplate）＋行/滚动条 z 序。
- 在库 raw：e277e（FUN_6f28e690 全体伪码 143 行＝本窗对账逐站底稿）；e277s（FUN_6f291b10 全体伪码）。
- 探针/摘要（验收向量）：probe_list_anchor_w4_slot71chain.py（68）／probe_list_anchor_w3_offsets_visgate.py（64）／probe_list_pump_ev_slot11.py（33）／probe_list_pump2_ev_wsctx.py（36）／probe_list_pump3_ev_upctx.py（16）／probe_slot_dispatch_ev_bodies.py（20）／probe_slot_dispatch_ev_setpos72.py（12）＋ summaries 同名档。

## 对账表（slot-71 布流段 FUN_6f28e690 → 产品列表框实现）

| # | 引擎站与语义 | 产品对应物 | 判定 |
|---|---|---|---|
| 1 | 体首脏标清零 `[+0x210]=0`（0x6f28e6ac） | 产品无持久脏标（渲染每帧从状态重算；`ctrlrt::RowFrameArray.dirty` 为槽72 模型未接入本流） | 产品无（逐帧重算等价承载） |
| 2 | 矩形 `vt[+0x10]`（0x6f28e6ba）＋宽= x1−x0（0x6f28e6cd）/高=y1−y0（0x6f28e6e9）双有效性门（0x6f28e6de/f5 早退） | `build_render_overlay_xy` 容器矩形缺席→空 overlay（None 门）；零宽/高与 NaN 早退门未建模 | 产品无（退化域；语料容器恒正无现役输出差） |
| 3 | 首可见行 `FUN_6f291b10`（0x6f28e86a；E-0322④ 反向式） | `ListScrollState::first_visible`（glue/scroll.rs·E-0322 C3）＋`SkirmishMapListState.first_visible`/`LanJoinState.first_visible` 事件同步字段 | 一致；注记 `glue::listscroll::first_visible_row` 为 E-0277④ 旧读数遗留模型（正向钳制形·非现役路径）→ 沿留登记不改（见待核②） |
| 4 | `[+0x218]` 门（0x6f28e887·滚动条动过∨旗标置位才重算宽度参；尾 0x6f28e9cd 清） | 产品无旗标（每帧重算宽度参） | 产品无（稳态等价） |
| 5 | 行宽参：sb 在场且 `[sb+0xb0]&3==0` → `w−2×+0x204−st0`（st0＝sb 布局节点 `vt[+0x18]` 宽 getter＝模板 0.0165；站 0x6f28e8ae/b1/c4/da/df/e3）；sb 缺席或隐/禁 → `w−2×+0x204`（0x6f28e8ce-d6） | `listbox_layout::row_rect_px_xy` 恒 `w−2×+0x204`（无 sb 减项）；`highlight_clip_x1_px` 恒 Some（R378 承载：行全宽＋滚动条带裁剪近似） | **确定性差异 → 本窗落码**（active 收窄＋hidden 全宽双面） |
| 6 | 链走查：头 `[+0x1ec]`（0x6f28e8e8）／空链 jle（0x6f28e8f0）／槽<可见容量门（0x6f28e900）／首可见行前仅计数（0x6f28e908/a） | `render.rs`/`join.rs`：`slot_i in 0..visible_cap`＋`row_idx=first_visible+slot_i`＋`row_idx>=total break`（skip/take 等价） | 一致（等价承载） |
| 7 | 逐行 slot70 数据绑定 `vt[+0x118]`（0x6f28e920·push [node+8]） | `MapListRowOverlay` text/badge/icon（`entry_at(row_idx)`；屏 9 `extracted_row_title`） | 一致（等价承载） |
| 8 | 逐行显示 `vt[+0xd4]`（0x6f28e931） | 行叠层发射即显示（无持久行帧隐藏态） | 一致（等价承载） |
| 9 | 逐行 SetWidth `FUN_6f0bd960`（0x6f28e968·仅 `(local_8∨[+0x218])∧local_c>0` 施加） | `row_px[2]`（差异同 #5；`0.0<local_c` 门随 #5 落码为回退） | **确定性差异 → 本窗落码**（同 #5） |
| 10 | 选中旗 `vt[+0x11c]`（0x6f28e979/f/985·arg=`node==[+0x1f4]`） | `selected = browser.selected_row == Some(row_idx)`（行号⇔链序等价承载） | 一致（等价承载） |
| 11 | 超额行槽隐藏 `vt[+0xd0]`（0x6f28e9b1-c5·槽 [已用..可见容量)） | 产品无持久行帧槽（overlay 只发射已用行） | 产品无（等价承载） |
| 12 | 脏通知 `FUN_6f0bd6b0`（0x6f28e9c7）＋`[+0x218]=0`（0x6f28e9cd） | 产品无 | 产品无 |
| 13 | slot11 门 `FUN_6f297f70`（[+0x214]→vt[72] 0x6f297f81／[+0x210]→vt[71] 0x6f297f94／尾 `FUN_6f0a2300` 0x6f297fb7；15 类面） | 产品无 slot11 旗标门（refresh 每帧直接施加可见性门＋overlay 重算＝恒脏等价） | 产品无（结构等价） |
| 14 | CMapList slot11 覆写 `FUN_6f297fd0`（[+0x23c] 门 0x6f297fd6→`FUN_6f2a1500` 枚举重建 0x6f297fdf→尾调基门 0x6f298001·ret 0xc） | 产品 `load_dir`/`reload_current` 事件点直枚举（无 +0x23c 延迟旗） | 产品无（触发点等价） |
| 15 | SetPosition `FUN_6f0ab3b0`（钳 [下限+0x1ec,上限+0x1f0]→写 +0x1f4 0x6f0ab3ec→vt+0x108 0x6f0ab3f4→notify≠0→`FUN_6f0ab060` 0x6f0ab410→ret 8） | `ListScrollState::set_value`（E-0322 C3：钳位+写位一致；notify 由 fire 参承载；vt+0x108/事件发射面产品无） | 一致（钳位/写位；事件面产品无） |

## 确定性差异定谳（本窗落码面）

**D1（行内容宽/高亮带未随滚动条可见性收窄）**——引擎 slot-71 行窗段宽度支逐站闭合（增补三＋raw e277e 伪码 93-103/117-119 行）：
- **active 支**（sb 在场 ∧ 门后 `[sb+0xb0]&3==0`；门后状态＝count>visible_cap，增补二 SHOW 支）：行帧 `SetWidth(w−2×+0x204−sbw)`（sbw＝sb 布局节点 `vt[+0x18]` 宽 getter＝模板 0.0165）⇒ 行右缘＝滚动条帧左缘；高亮框 SetAllPoints（E-0317 补事实④）随行帧收窄。
- **hidden 支**（sb 缺席 ∨ `[sb+0xb0]&3!=0`）：行帧 `SetWidth(w−2×+0x204)`（E-0317④ 行宽算式原形）⇒ 高亮全宽、无带可裁。
- 产品现状：`row_rect_px_xy` 恒 w−2×+0x204（active 支缺 −sbw 收窄）；`highlight_clip_x1_px` 恒 Some（hidden 支多裁 sbw 带）。两支同输入不同输出（sbw=0.0165 UI＝16.5px@800×600：active 行宽差 16.5px；hidden 高亮带宽差 16.5px）。
- 语义精化链：R378/R379 时代「行右缘＝滚动条帧右缘＋z 序滚动条在上＋恒裁剪」承载基于槽 72 基宽前提；增补三 行窗段定谳 active 支行帧本身收窄到滚动条帧左缘（无重叠）⇒ 裁剪在 active 支退化为恒等、hidden 支应撤除。
- 落码＝①`listbox_layout::row_content_width_ui`（UI 域行宽参纯核）＋`row_rect_px_xy_scrolled`/`row_rect_px_scrolled`（像素域行矩形，含 `0.0<local_c` 门回退基宽＝0x6f28e968 前置）②`render.rs`（屏 5/6/9/10/13/14）＋`join.rs`（屏 8）以 `count>cap`（门后状态·产品启用位恒真）施加收窄与条件 clip ③新套件 `tests/list_layout_e0169.rs`。

## 证据契约与验收输入/预期

- **C1 UI 域行宽参纯核** `row_content_width_ui(w, sb_active)`：
  - V1 (0.29,true)→0.24725±1e-6；V2 (0.29,false)→0.26375；V3 (0.275,true)→0.23225；V4 关系式 active<hidden 且 hidden==w−2×INSET（f32 逐位对拍经同序表达式）。
- **C2 像素域行矩形** `row_rect_px_xy_scrolled`：V5 active→x1=base_x1−SCROLLBAR_WIDTH_UI×scale.x（y/x0 不变）；V6 hidden→==base；V7 content≤0（w_ui=0.03,active）→==base（0x6f28e968 前置门回退）。
- **C3 overlay 级（语料门内，缺语料 skip）**：V8 屏 9 N=16>cap13→行 row_px[2]==cx1＋clip Some(cx1)；V9 屏 9 N=3≤cap13→row_px[2]==lr[2]−inset＋clip None；V10 屏 8 N=20>cap12→收窄＋Some／N=2≤cap12→全宽＋None；V11 屏 5 N=6>cap5→收窄＋Some／N=1≤cap5→全宽＋None。
- **C4 字节门（语料 Game.dll sha256 e04d1716…0c3a 门内）**：slot-71 行窗段站钉（0x6f28e6ac `c7 86 10 02 00 00 00 00 00 00`／0x6f28e8ae `8b 40 18`＋0x6f28e8b1 `ff d0`／0x6f28e8c4 `d9 5d f8`／0x6f28e8d6 `f3 0f 58 c0`／0x6f28e968 E8→FUN_6f0bd960）＋slot11 门站（0x6f297f76 `83 be 14 02 00 00 00`／0x6f297f81 `ff 90 20 01 00 00`／0x6f297f87 `83 be 10 02 00 00 00`／0x6f297f94 `ff 90 1c 01 00 00`）＋CMapList 覆写站（0x6f297fd6 `83 be 3c 02 00 00 00`／0x6f297fdf E8→FUN_6f2a1500／0x6f298001 E8→FUN_6f297f70／0x6f298008 `c2 0c 00`）——站语义/值全取 probe_list_anchor_w4_slot71chain.py 钉值（指令串核对以 capstone 渲染形转写字节）。
- **C5 既有套件钉值更新**（更新理由＝增补三 行窗段收窄支消费，旧钉值为槽 72 基宽前置态）：s8rows T1（20 局 active→行右缘读数改收窄值＋`clip<row_px[2]` 改恒等）／s8rows T4（五屏 1 条目 hidden→clip 断言改 None）／s9rows T7（屏 9/屏 5 hidden 支改 None＋新增屏 9 active 向量保留带缘覆盖）。

## 未决项（沿留移交 R432 起）

1. `glue::listscroll::first_visible_row` 遗留模型（E-0277④ 正向钳制形）与 E-0322④ 定谳反向式不符——非现役路径（仅 `scroll_pump_seq` 与 `menu_de_consume_e0277` 测试引用）；改签名连带该套件钉值改写＝超出本窗触面，归后续消费窗（现役路径 `ListScrollState::first_visible` 已一致）。
2. `ListScrollState::sync_window` hidden 支附加门 `visible_rows>0` 与引擎 `visible<count`（raw e277e 伪码 L49 无此门）在 visible_rows==0 退化域分歧；active 支 `else if cur>new_max` 附加钳制在 `[+0x21c]==0` 域无引擎对应站——glue/scroll.rs 非本窗指名触面且既有 Unicorn 对拍套件未覆盖该域，待核登记不落码（归 glue/scroll 域消费窗）。
3. slot-71 转换帧文本截断一度差异：引擎 SHOW 转换帧内 `vt[0x118]` 数据绑定先于 SetWidth（行窗段序）＝该帧行文本按旧宽（全宽）截断、下一脏帧起按收窄宽；产品恒用收窄宽＝稳态等价、转换帧一度差异登记沿留。
4. `[+0x218]` 写站谱（谁置位）不在已登记证据（增补三只钉门与清零站）——归取证窗。
5. World 域 27 站同槽异类面／slot21 键码分派键名／e0313 根派发站＝任务书不做面，照录维持。

## 实现范围

- `crates/war3/src/glue/maplist.rs`（listbox_layout 段）：`row_content_width_ui`＋`row_rect_px_xy_scrolled`＋`row_rect_px_scrolled` 三纯核＋`highlight_clip_x1_px` 文档对齐（active 恒等/hidden None 语义）。
- `crates/war3/src/menuflow/maplist/render.rs`：`scrollbar_active = total > visible_cap`（门后状态）→ `row_rect_px_xy_scrolled`＋条件 clip。
- `crates/war3/src/menuflow/lan/join.rs`：同式（屏 8，`self.games.len() > cap`）。
- `crates/war3/tests/list_layout_e0169.rs`：新套件（C1–C4）。
- `crates/war3/tests/menu_s8rows_slot72_consume_e0169.rs`／`menu_s9rows_consume_e0169.rs`：C5 钉值更新。

## 验证结果

（收班时填实际输出）
