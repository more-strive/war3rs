# TEAMSETUP-BIND-W 任务记录（2026-12-16，prefs/menu 台账 R417）

## 目标

消费 E-0287 增补 M 事实 M1–M8（PAGEBIND-FIRE-EV，d43c110e 落库）与 E-0102 未决③收口
注记＝TeamSetup 域消费落码：case0xb 键表占位与委托十对订阅表按 M4/M5/M6 对合（键=
NetGlue 事件码、载荷=本屏槽3 case、观察者=CTeamSetup）；行显示 setter 域标签注记对齐
（+0x18c 色/FUN_6f29c260、+0x188 种族、+0x194 残障、+0x190 队号/FUN_6f29d1c0、+0x198
下载进度/FUN_6f29c5d0）；M3「条目+0 行号写后零读」口径落注记。纯消费零 REA job 零
War3.exe 零运行期探针零视觉判读。

## 证据 ID 与依赖

- E-0287 增补 M（事实 M1–M8，R415 登记窗 d43c110e）：消费 M2（fire 三层）、M3（条目
  +0 行号写后零读）、M4（条目下标=team 值·观察者条目下标=势力数→cmove 哨兵 0xc）、
  M5（委托十对接收对象语义＝E-0102 未决③收口）、M6（case 全表字节钉＋row setter 体级
  精化三件）；M1/M7/M8 为注记引用面（不落码）。
- E-0102 未决③收口注记（e0102.md，R415 窗登记）：闭合依据引用。
- E-0109 事实⑦（NetGlue 事件码表）与 e0109 事实⑧（0xfe=−2 下载错误哨兵）：引用。
- E-0277② / E-0273 D 节 / MENU-EV3 §T2·§T6（既有在库）：case 表与 setter 字节钉
  既有源；M5/M6 对其两处标签错（case6/case9、FUN_6f29c260/FUN_6f29c5d0 域标签）勘误
  候选③定谳消费——原文不改，代码与注记按 M5/M6 正名。

## 证据契约（落码前写定）

- C-TSB-1 委托十对订阅表语义落注（glue/events.rs）：TEAM_SETUP_PAIRS 值不变；doc 更新
  ＝键=NetGlue 事件码（E-0109⑦ 码表）、载荷=本屏槽3 case 号、观察者=CTeamSetup
  （FUN_6f29a860 十站 call [GS vt+8]、GS slot2=0x6f056af0 注册原语同体）、接收对象=
  CNetGlueGameSetup（GS+8 惰建观察者注册表）；GS fire→走查→event+8←载荷→槽3 派发、
  +0x10/+0x14=NetGlue 参数透传。验收=glue_events_e0102 值断言零改仍绿。
- C-TSB-2 case 表语义对合（teamsetup.rs+events.rs）：case6→SetColor（颜色 setter）、
  case9→SetProgress（下载进度 setter）；fire_teamsetup 相应域写与事件变体对齐。验收=
  menu_de_consume_e0277/screenmgr_closure_e0008 case6 pin 改 ColorSet 仍绿。
- C-TSB-3 SlotDomain 域标签对合（slot.rs）：team→color（+0x18c）、color→progress
  （+0x198）；set_team→set_color（<0xc 界）、set_color→set_progress（0xff 特值位维持）。
  验收=menu_misc_ev3_consume2 b04 对拍改方法名（域行为零改）仍绿。
- C-TSB-4 常量正名（teamsetup.rs/screen21_forward.rs）：FN_SET_TEAM(0x6f29c260)→
  FN_SET_COLOR、FN_SET_COLOR(0x6f29c5d0)→FN_SET_PROGRESS、新增 FN_SET_TEAM=
  FUN_6f29d1c0（队号 setter）；COLOR_DIALOG_FACTORY_ECX→PROGRESS_FF_GETSTR_KEY。
- C-TSB-5 classify 正名：ColorValue→ProgressValue、Player(u32)→Other(u32)、
  classify_color→classify_progress。
- C-TSB-6 case0xb 键表占位注记（events.rs+RowBand doc）：M3/M4 口径落注。
- C-TSB-7 case4 队号 setter 注记（Body14ThenRowOp doc）：M6 精化落注。

## 实现范围（crates/ 九件，零共享索引触碰）

1. `crates/war3/src/glue/teamsetup/slot.rs`：SlotDomain 字段/方法正名＋M6 五 setter
   域标签 doc（+0x190 队号=case4 臂注记级、势力数门显式输入未建模）。
2. `crates/war3/src/glue/teamsetup.rs`：FN_SET_COLOR/FN_SET_PROGRESS/FN_SET_TEAM
   正名＋TeamSetupCase::SetColor/SetProgress＋teamsetup_case case6/case9 改判＋
   ProgressValue/classify_progress＋模块头 M5/M6 消费注记＋RowBand::linear_find M3/M4
   注记。
3. `crates/war3/src/glue/teamsetup/events.rs`：TeamSetupEvent::ColorSet/ProgressSet
   ＋fire_teamsetup case6/case9 域写对齐＋case0xb 键表占位 M3/M4 注记＋case4 队号
   setter M6 注记＋TeamSetupRt domain doc 精化。
4. `crates/war3/src/glue/teamsetup/screen21_forward.rs`：PROGRESS_FF_GETSTR_KEY 正名。
5. `crates/war3/src/glue/events.rs`：TEAM_SETUP_PAIRS/TEAM_SETUP_GLOBAL_VA/Screen[19]
   M5 语义落注（值不变）。
6. `crates/war3/src/glue/teamsetup/tests.rs`：team_cap_gate（set_color 界门）、
   color_specials（classify_progress）、teamsetup_case_table（case6/case9 新 pin＋
   M5/M6 引证）。
7. `crates/war3/tests/menu_misc_ev3_consume2.rs`：b04 方法名正名（域断言零改）。
8. `crates/war3/tests/menu_de_consume_e0277.rs`：case6 pin TeamSet→ColorSet（M5/M6
   引证）。
9. `crates/war3/tests/screenmgr_closure_e0008.rs`：case6 pin TeamSet→ColorSet。

## 未决项

- 既有沿留原样接转（R415 移交，本窗零取证不扩）：GS+0x2c 写方＋[GS+0xc]==4 态门＋
  [GS+0xb0] 域语义／数据核 [+0x3f4] 两判业务名／字体旗 0x200·8 位名／FUN_6f280690
  逐支（E-0266 未决②）／FUN_6f30e020/6f30c590 细面／NONE→网络支极性语义。
- 本窗新增：+0x190 队号域（FUN_6f29d1c0）在 SlotDomain 无字段——case4 臂为注记型
  （模型单载荷形状），势力数门 [row+0x168]=显式输入未建模；后续消费窗若接 DomainWrite
  需补显式输入面。≥100 进度值域未证（M6 只钉 <0x64/0xff/0xfe 三支）。

## 验证结果（实际输出；多窗口令＝定向口径，全量未跑）

- `cargo check -p war3 --lib` EXIT=0（12.06s，零新警）。
- `cargo check -p war3 --all-targets`：本窗九件零 error 零新 warning；**他域既有破损
  测试目标两件如实登记**＝`death_source_e0263`（E0004 TriggerJournalOp 三加法臂
  FamilyDispatch/Family4Patrol/Family4PatrolRejected 未覆盖——GAME-TICK-W R226
  266cebde 加 trigger_journal kind() 臂时该套件漏改，2026-12-10 起在库）与
  `battle_boolexpr_e0211`（E0046/E0560）＝battle 域非本窗触及面零触碰零代修。
- `cargo test -p war3 --lib --test glue_events_e0102 --test menu_de_consume_e0277
  --test menu_misc_ev3_consume2 --test screenmgr_closure_e0008` EXIT=0
  （.local/teamsetup-bind-w/test2.log）＝lib 1138/1138＋8/8＋6/6＋11/11＋8/8 全绿。
- rustfmt --check 九件全 CLEAN（events.rs 两处、menu_misc 两处按 rustfmt 意见手改后
  过；teamsetup.rs --check 经模块根递归子模块＝在档坑，单件复核判幂等）。
- 行尾守恒：LF 三件（teamsetup/slot.rs、teamsetup/events.rs、glue/events.rs——HEAD
  blob 亦 LF）工作树保持 LF；CRLF 六件保持 CRLF；python 字节计数逐件复核。

## 账目

- 本件任务记录（LF 新件）＋docs/evidence/e0287.md 消费注记（BLOBFILE 自 HEAD blob
  纯 LF 尾追加·显式 --base）＋.zcode/plans/menu-parity-ledger.md R417 节（BLOBFILE
  自 HEAD blob 重造·显式 --base——盘面 M 形他窗在途不回写）＋docs/tracks/tr-prefs.md
  前沿行 1:1 替换（BLOBFILE 同口径）。工作件留 .local/teamsetup-bind-w/ 不入仓。
- EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；他窗在途件（盘面 M 与未跟踪件）
  零触碰零代修零卷入。
