# P0 主菜单/全局页面行为矩阵补齐班（2026-11-14，写码窗）

## 目标

补齐 P0 主菜单/全局页面行为矩阵剩余未决项：认领页面集合=MainMenu、
OptionsMenu、Load/Save、ScoreScreen、TeamColor、GameOver（Battle.net/LAN
只处理客户端表面与静态行为）。行为面=SetScreen 路由/DelayedWrite/返回与
失败路径/控件焦点/键盘导航/点击取消/声音过渡；每页覆盖进入/退出/焦点/
输入/资源/声音/失败/未决八面。

## 查库与证据 ID

- 指定 27 E-ID 全读：E-0002/0004/0008/0029/0059/0060/0090/0094/0101/0102/
  0114/0121/0123/0125/0126/0165/0166/0167/0170/0177/0178/0192/0193/0194/
  0195/0196/0215。
- 消费结论：六页面证据级未决大多已闭（E-0190/E-0194/E-0195/E-0196/E-0192
  消费刀在档）；**行为面零代码消费的闭合证据=三件**——TeamColor 接口面+
  开合链（E-0163②③④/E-0194①②/E-0195①②③）、COptionsConfirmDialog
  倒计时+回发机制（E-0167⑤/E-0165 回发族/E-0192 消费方）、Options 三 tab
  三段切换序+OKButton 前缀（E-0167①②）——本班三刀落码。
- SetScreen 路由/DelayedWrite/焦点/键盘/点击取消/声音过渡的运行期面已由
  45a7abb/618a323/9206771/138a383/dce7d48/189318f1 落码（查库核实现状，
  本班不重复）；DirectSwitch 音频序=锚不闭合沿留定案维持。

## 实现范围（三刀，纯消费零新 REA job）

1. `crates/war3/src/glue/teamcolor.rs`（新，~340 行）：95 槽接口六分组/
   皮肤登记表（E-0163③ 活档钉值 0x6f95cbc0 两记录对+NULL 终止）/键盘门
   谓词/槽63·65·68·73·76·77·78 常量/步进器三体+0x6f95cbf0 COL/八 dword
   [1,2,2,5,8,6,7,8]；`TeamColorPanel` 开合链最小模型（空谓词门/切换器
   ≠才写+刷新对/**开侧 caller 未证以原语承载**/close=case0xe 四内层序）。
   glue/mod.rs 注册一行+档头说明。
2. `crates/war3/src/dialog/confirm.rs`（新，~300 行）：COptionsConfirmDialog
   倒计时（arm 显式输入〔初值写入方未证〕/tick 递减→文本更新→归零复位+
   拆计时+自动确认）+slot21 双门（0x200→确认回发 0x40120064/0x201→关闭
   回发 0x40120065，键名沿留）+回发链常量族（全局对 DAT_6fb663a4/6fb663ac
   +CKeyEvent@0x6fb6639c+vt+0xe4/e8 虚调对）；飞屏/QuickReplayConfirm 同族
   注记。dialog.rs 注册一行。
3. `crates/war3/src/glue/evtrt/opttabs.rs`（新，~250 行）+evtrt.rs 接线
   （tab_seq 字段+case0/1/2 驱动）：三段切换序（前缀 slot67(1)@+0x29c
   OKButton 显示→武装+淡出 tag0xf→相位 0xf/0x12/0x11→掩码+递归清+显新+
   入场 tag0x10）+case3 卸载态支；cases/main_menu.rs 三行陈旧注记勘正
   （「tab 核心体未投」→E-0114 增补口径）。

## 矩阵变更

- `docs/matrix.md` 新增 §2b「P0 页面行为矩阵·逐页八面」：六页面×八面表
  （全证据锚+落码标注）+全局行为面小结（SetScreen/DelayedWrite/返回失败/
  焦点键盘/点击取消/声音过渡的现状与沿留）+BN/LAN 静态面口径行。
- 行 58（TeamColor）状态列补「接口面+SS 开合链落码 glue::teamcolor」。

## 验证（口径：冻结树单变量；主树他窗 window/input_wndproc 在途破编译不代修）

- 冻结树 `/d/Temp/p0menu_frozen` @ ffb692a5 + 本刀文件（testdata Junction
  按在档配方）：
  - `--test p0_pages_e0163_e0167_e0194` **5/5**（跨模块单一源+Game.dll
    dword 级活档锚：皮肤表三记录/名串 NUL/八 dword/COL 回链/Confirm vtable
    槽3·槽21/面板名字面锚/evtrt 全链）；
  - 单测 12/12（teamcolor 4+confirm 4+opttabs 4）；
  - 同域回归 8 套件 91 过（glue_cases 23/p1_menu_chain 14/kbdnav 12/
    gameover 10/dialog_assembly 8/screenmgr_ext 11/screenmgr_closure 6/
    glue_events 7）；`--lib` 181/181；
  - `cargo check -p war3 --all-targets` 余警=基线族六处在档、本刀文件零警；
  - rustfmt 本刀文件 clean（余 diff=objdb.rs:540 HEAD 既有段）。
- 主树 `--test evidence_index_format` 5/5（索引九行联动后）。

## 登记

- 认领块+消费注记：e0163/e0194/e0195/e0167/e0165/e0121 六档尾（基
  ffb692a5）。
- EVIDENCE.md 九行联动：E-0163/0195 开发列→落码待验、E-0167→落码待验
  （opttabs+confirm）、E-0194 开发列补 teamcolor、E-0165 补回发族消费、
  **E-0121 未决⑤收口+E-0114/E-0120 增补列勘误 token 落账**（登记债清偿）、
  E-0215 增补列 TeamColor ctor 锚消费。
- TRACKS.md TR-GLUE 行补本班条目。

## 未决项（沿留，不猜）

- E-0121①②③④（覆盖层B/sink 桶终界/case0x14·0x1b 支路/弹窗 0x100·0x200
  窗型差异）；E-0167③⑤⑥（键查找内层/键码 0x201·0x203·0x309 名/
  EscMenuBackdrop 宿主字段）；E-0192 残（三 setter 体内层/c0·cb 深层）；
  Confirm 倒计时初值写入方；E-0195 两沿留（行距业务名/八 dword 归属）；
  E-0194 资源对拍余量；E-0166③ +0x264 消费方收窄后余面；LoadingBar 进度
  值生产方（运行期=E-0206 环境阻塞）；E-0126⑦⑧；GOM case2 投递方
  （运行期）；FUN_6f039860 返回域逐值；DirectSwitch 音频序（锚不闭合）；
  BNChatroom 16 返回路径锚；kbdnav 沿留①-⑤（宿主读数）。

## 不宣称

不宣称任何页面「行为已验证」——落码面=结构级最小模型+静态契约消费；
运行期真窗/输入/发声/呈现归后续班与 TR-HARNESS。TeamColor 开侧 caller、
Confirm 初值写入方等未证处以显式输入/原语承载并注记。
