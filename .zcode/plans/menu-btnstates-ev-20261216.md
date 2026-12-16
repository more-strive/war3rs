# MENU-BTNSTATES-EV 菜单按钮交互态显示链取证窗（菜单台账 R427，2026-12-16）

## 目标

用户报障面：原版主菜单页按钮 hover 有白色光晕在四周、点击有按压动效，产品侧未实现（`render/frameui/walk.rs` 与 `render/frameui.rs` 两处注记「Pushed/MouseOverHighlight 两态沿留不消费」，E-0223 消费注记二沿留①源头）。本窗为取证窗：查库→补空洞→登记，不写行为代码。

## 证据 ID 与资源/REA 依赖

- 消费（查库命中即引）：E-0169③（域A 位表/MouseEnter=FUN_6f0beac0/MouseLeave=FUN_6f0beb10/0x40090066 事件件）、E-0209②（FUN_6f0be5a0 四态背板预建）、E-0255 取证增补一（CONTROL 五绑定 STRSET 六读/槽60 通知链/FUN_6f0bf4f0 选板收口）、E-0325 增补十二①⑤（CGlueToolTipWar3.cpp 单元 0x6f288840/按钮族覆写槽集）、E-0108②（ctor 链）、E-0334⑥C7（内建文字帧习语）、E-0083（attr 表 0x134 t8/t29 行）、E-0100（HighlightType/HighlightAlphaMode 枚举）、E-0223 增补 86（0x6f0a6xxx=CHighlightFrame 域勘正）、E-0225（HIGHLIGHT[18] 工厂行）、E-0306/E-0183①（DecorateFileNames 皮肤键链）。
- 新证（本窗登记）：E-0255 取证增补二（定谳八件，详档为准）；探针 `evidence/parsers/probe_menu_btnstates_ev.py` 110/110；摘要 `evidence/summaries/menu-btnstates-ev-20261216.txt`（sha256 0720978e6abecef0e86b1e858fe075cec1585fdcd16cd9799e6de96047f7ccd5）。
- REA：零 job（驱动运行中 Ghidra 冷＝零桥 capstone＋PE 直读通道全程未触桥）；共享 spool 未动。

## 实现范围（取证窗＝零 crates 触碰）

定谳八件见 e0255.md 取证增补二事实①–⑧。核心三面：
1. 悬停白光晕＝槽65 高亮子帧惰性建体（child1=[+0x1b4] CHighlightFrame 0x2a4 ctor 0x6f0a66a0，bd750 SetAllPoints 填满宿主，建后即隐）＋槽66 FUN_6f0bf4f0 门=能力字 0x40∧域A enabled(1)∧悬停(0x10)；渲染形态=单 quad 填宿主（E-0223 84a 单 quad 直发体 rect 读 own 矩形），纹理=HighlightAlphaFile 经 DecorateFileNames→war3skins（E-0306 链），混合 ADD=3（产品管线已落）。
2. 按压底图＝四态选板 enabled∧pushed→[+0x1c0]=ControlPushedBackdrop 面（E-0255 取证增补一 join＋本窗逐站复钉）。
3. 按下文字位移＝def+0x19c/0x1a0（t8 handler→SET2），corpus 值 0.002f -0.002f；**菜单侧运行期消费站未定位＝负结论定谳（事实⑦）**。
附带定谳：glue 按钮悬停进出事件槽=tooltip 链（slot34→0x6f29f460 tip 显/slot35→0x6f292290 隐）＝非高亮面（负结论）。

## 未决项（沿留移交 R428 起）

①PushedTextOffset 菜单侧运行期消费站（候选=FrameDef 通用 machinery 字典间接读/施加趟拷贝）；②能力字 [+0x1cc] 写方（CONTROL 施加体零 disp 写站＝经通用 machinery，未逐）；③child0/child1 与 STRSET 槽五/六 def（+0x180/+0x184）的施加链；④t29 type29 def 布局归属；⑤tooltip 名对象 [this+0x1e4] 装配与内容源。

## 验证结果

探针 `evidence/parsers/probe_menu_btnstates_ev.py testdata/.../Game.dll --war3 .../War3.exe --patchmpq .../War3Patch.mpq --war3mpq .../war3.mpq --write`＝**110 PASS / 0 FAIL**；--check 复跑同 sha256 `0720978e6abecef0e86b1e858fe075cec1585fdcd16cd9799e6de96047f7ccd5`。自检红三轮 19 笔全自身钉值/读法缺陷（va2off file-offset 判据误写＝.rdata 全 miss／站偏移誊抄×15／S8 读站判别式碎形残留）逐笔真字节修正。**全量未跑（多窗口令）**；纯取证零 crates（cargo 门不适用）；evidence_index_format 未跑（EVIDENCE.md/TRACKS.md 索引 token 零触碰）。

## 对账与账目

开工：fetch 后 HEAD=origin/main=50f3a94e＝台账末节现读 R426 顺延取 R427 零撞号；menu 线 ListSessions 全 idle 零撞面；基准哈希双符（Game.dll e04d1716…0c3a＋War3.exe 487622df…5e0f2）。落位基点 50f3a94e。账目＝docs/evidence/e0255.md（取证增补二·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/menu-parity-ledger.md（R427 节·BLOBFILE 同口径）＋docs/tracks/tr-glue.md（前沿行 R427 置顶·BLOBFILE 同口径）＋探针/摘要/本记录三新件（纯 LF）。工作件留 .local/menu-btn-states/（recon1.py＋钉值修正脚本）不入仓。crates/ 零触碰；他窗在途件零触碰零代修零卷入；零 War3.exe 启动/attach；零视觉判读。
