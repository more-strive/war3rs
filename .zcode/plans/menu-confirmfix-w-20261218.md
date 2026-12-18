# 任务记录：MENU-CONFIRMFIX-W（glue·menu 台账 R471·消费落码窗）

日期：2026-12-18。模型 GLM-5.3-Flash。ZCode 派工体系窗（写码窗）。

## 目标

消费 docs/tracks/tr-glue.md 可写刀行「E-0246 批 h 新挂＝dialog::confirm 确认/取消
键名勘正＋观察者回发链模型精化〔未消费〕」（MENU-COCFIRE-EV 批 h 取证挂刀）：
crates/war3/src/dialog/confirm.rs 携 E-0167 伪码层确认/取消标注翻转勘正＋观察者
回发链模型按批 h 定谳对齐产品侧模型。

## 证据 ID 与资源依赖

- **E-0246 批 h**（docs/evidence/e0246.md 增补·批 h 节）＋摘要
  evidence/summaries/e246h-cocfire.txt（150/150 双跑同哈希
  bce81d2cf7ac3fdfafd69e7d0321dd9e4cb4b2e51735a101c6f4c7e66169e1a6——本班探针
  复跑同哈希钉维持）。
- E-0167 事实⑤/未决⑤（原标注来源·历史节原文不回改）、E-0165/E-0170③/
  E-0192 六带/E-0177 slot55（GOM 键族共消费面互证）。
- 零新 REA job（写码窗纯消费）；零 War3.exe 启动/attach；零运行期探针；
  零视觉判读。
- 开工段目标哈希：Game.dll
  sha256=e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
  （testdata/WarcraftIIIFrozenThrone/Game.dll 动前实跑一致；探针内嵌 EXPECT_SHA
  断言同源）。

## 对账与调度

- 开工基点（调度快照）HEAD=94ef6ff4；fetch 后班中现读 HEAD=146d27e7 起，落码
  完成后复 fetch 前移三笔 5fd94267（RENDER-SIFLD2-EV worldrender R194）→
  3142b3c2（DOTA-CMDBAR4-W battle R532 占号）→69b41696（BATTLE-CARRYCHK3-EV
  battle R533）＝均 render/battle 域·与本窗文件面零交集；69b41696 对账行点名
  本窗零触碰。menu 台账末节现读 R470 零前移＝取号 **R471** 零撞号。
- 任务面零被消费核：tr-glue 可写刀行「E-0246 批 h 新挂…〔未消费〕」在档原样；
  git log --all grep confirm 勘正面零命中（COCFIRE 窗三笔 fdd7bf53/a44dfb2d/
  146d27e7 均取证/对账笔·crates 零触碰纪律在档）。

## 证据契约（批 h 机械读数钉值·验收向量）

- `FUN_6f0abf80` fire **0x40120065=确认键**（push @0x6f0abf8b=`68 65 00 12 40`，
  probe S3 钉）；`FUN_6f0abfc0` fire **0x40120064=取消键**（批 g S6/批 h 事实②）。
- `FUN_6f0ac110`=OK 帧装配站（ECX 换装形，载荷 0x40120065，push @0x6f0ac119，
  probe S1 钉；FDF L733 ConfirmOKButton）；`FUN_6f0ac160`=Cancel 帧装配站
  （对称载荷 0x40120064，push @0x6f0ac169；FDF L749 ConfirmCancelButton）。
- `FUN_6f0ac090`=0x65 确认键通道注册（push @0x6f0ac0a6；COC spawner 载荷 0x17→
  case 0x17=FUN_6f2960d0 提交）；`FUN_6f0ac0d0`=0x64 取消键通道注册（push
  @0x6f0ac0e6；载荷 0x18→case 0x18=FUN_6f296100 回滚）；ControlStandard 键
  0x40090064=载荷通道载体（probe S1 bf020 push @0x6f0bf036 钉）。
- 观察者回发链模型勘正＝钮帧=注册表宿主（fire 源）·当前屏=观察者·类别键经
  0x40090064 载荷通道到达屏 slot3。
- 推论链：OK 点击/0x201 键→abf80→确认键；Cancel 点击/ESC/倒计时归零→abfc0→
  取消键（调用目标不变·仅语义名翻转；倒计时归零=自动取消/回滚——E-0167 原文
  「自动确认」为伪码层误标）。

## 实现范围（crates/war3 两件）

1. **src/dialog/confirm.rs**：
   - 头注释勘正段（批 h 机器字节定谳＋装配链＋观察者模型＋推论链）；
   - `targets::DIALOG_CONFIRM_VA`（=0x6f0a_bf80·原 DIALOG_CLOSE_VA 翻正）、
     `targets::DIALOG_CANCEL_VA`（=0x6f0a_bfc0·原 DIALOG_CONFIRM_VA 翻正）；
   - `echo_key::CONFIRM`=0x4012_0065／`echo_key::CANCEL`=0x4012_0064（键值
     互换）；
   - 新增 `echo_channel` 模块＝观察者回发链装配锚四体（ac090/ac0d0/ac110/
     ac160）＋ControlStandard 键＋COC case 0x17/0x18（批 h 事实①②全钉）；
   - `patch_dialog::HOST_ECHO_REGISTER_VA` 改 const join 单源
     （=echo_channel::ECHO_REGISTER_CONFIRM_VA·VA 不复制）＋文档链标注勘正；
   - 模型路径翻转：`ConfirmEvent::AutoConfirmed`→`AutoCancelled`（倒计时归零=
     自动取消/回滚）；`tick`/`slot21`/`slot3` 文档与路由动作↔回发键配对按勘
     正对齐（slot21：ESC→取消动作+取消键·0x201→确认动作+确认键）；
   - 测试面六支翻转＋新增 `batch_h_observer_chain_anchors`（echo_channel 七锚
     断言＋单源 join 断言＋动作↔键配对闭环）。
2. **tests/p0_pages_e0163_e0167_e0194.rs**：confirm 节跨源同值断言改键族成员形
   （批 h 勘正后键↔确认/取消语义按消费对话框各自成立——本类 0x65=确认/0x64=
   取消；GOM=Continue 绑 0x64/Quit 绑 0x65·E-0177 slot55 装配；跨域断言只锁
   键族成员同源不锁语义同名）。

## 范围外候选（不代修·归属窗处理）

- **gameover.rs 的 `event::CONFIRM_KEY`=0x40120064/`CANCEL_KEY`=0x40120065 及
  其注释「确认键/取消键」标注**：与 E-0177「0x64=确认键/0x65=取消键」标签层
  同源（E-0167 形伪码标注谱系）。批 h 机器字节翻转后该域标签待其归属窗按
  E-0177 证据自核（其按钮→键装配 Quit→ac110→0x65/Continue→ac160→0x64 为
  E-0177 slot55 机器事实，payload 码映射不变；仅键语义名标注层待勘）。本窗
  零触碰（p0_pages 断言已改键族成员形不阻塞）。
- `glue/qrmodal.rs`（QuickReplayConfirmDialog）、`assembly.rs:532`、
  `face.rs`（popupface::DIALOG_CLOSE_VA 独立模块）——grep 证实零语义标签关联，
  零触碰。

## 未决项（沿留）

- 0x201/0x203/0x309 键码语义名（E-0167 未决⑤·本刀维持不命名；0x201=RETURN
  候选在勘正后与「确认动作」位形相容但不代证）。
- 倒计时初值写入方（原样）。
- `FUN_6f0566d0` 查询域逐站语义（E-0192 六带收口·逐站不复制·原样）。
- gameover.rs 标签勘正（见范围外候选·归其域窗）。

## 验证结果（实际输出）

- **probe_e246h_cocfire_ev.py**：150/150 PASS；摘要 sha256
  bce81d2cf7ac3fdfafd69e7d0321dd9e4cb4b2e51735a101c6f4c7e66169e1a6＝与档登记
  双跑同哈希全等（S1–S3+S7 验收入口沿守）。
- **lib 内建测**（脚手架配方：cmdbar_emit_core.rs 破测模块临时 cfg(any()) 化→
  跑绿→字节复原 sha256=39fc1d67…e017 前后全等·不入提交）：
  `cargo test -p war3 --lib dialog::confirm`＝**8 passed; 0 failed**（七支翻转
  测＋batch_h_observer_chain_anchors 新测）。
- **同域定向套件 7 支 37 测全绿**：dialog_assembly_e0178 12/12·
  dialog_btnclick_e0246e 4/4·dialog_face_e0246 2/2·dialog_replay_e0272 6/6·
  menu_confirm_dialog_text_e0315 1/1·menu_options_widgets_e0315 7/7·
  p0_pages_e0163_e0167_e0194 5/5（含键族成员形新断言）。
- `cargo check -p war3 --lib` 干净（EXIT=0 零警告）；触及两件
  `rustfmt --edition 2021 --check` CLEAN。
- **lib test 树 HEAD 既有红如实登记**：`cargo check -p war3 --tests` 25 错＝
  game_hud/cmdbar_emit_core.rs cfg(test) 24 错（E0596/E0373/E0515/E0502·
  eef65c9c 落码窗沿留·eb91a796 同态登记·候树愈窗）＋tests/jass_trigger_e0211.rs
  1 错（对局线域·7b24c3a8 同记）＝均非本窗面零触碰零代修。
- **全量未跑（多窗口令）**。

## 账目

- crates/war3/src/dialog/confirm.rs（勘正落码）
- crates/war3/tests/p0_pages_e0163_e0167_e0194.rs（键族成员形）
- docs/tracks/tr-glue.md（可写刀行「E-0246 批 h 新挂」翻已落码·前沿行零触碰）
- docs/evidence/e0246.md（消费注记六·批 h 消费）
- docs/EVIDENCE.md（E-0246 行开发列追 R471 键名勘正落码）
- .zcode/plans/menu-parity-ledger.md（R471 节）
- 本任务记录（新件）
- 共享档增量全部自落位前一刻 HEAD blob 构造（BLOBFILE·显式 --base·提交前重
  fetch）；evidence_index_format 随 EVIDENCE.md 改动加跑。

## 调度检索锚

本刀按提交哈希（本提交）或台账 R471 节「dialog::confirm 键名勘正＋观察者回发
链模型精化就此落码」句核落库＝提交后收班。
