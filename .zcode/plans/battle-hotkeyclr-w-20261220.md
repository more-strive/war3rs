# 任务记录：BATTLE-HOTKEYCLR-W（battle 台账 R615·tr-battle 可写刀⑫消费落码）

日期：2026-12-20　窗型：battle 线写码窗（调度派工新窗·GLM-5.3-Flash）
基点：开工 fetch HEAD==origin/main==45f7dafaf（调度基点一致）；班中前移两笔
{a8bf318d6（BATTLE-HOTKEYLD-W battle R614·姊妹写码窗先落库）→2a3e4b8ba
（RENDER-2D00-EV render R269·EVIDENCE 同档异行）}，共享档 blob 自落位前一刻
HEAD blob 现读重建＋显式 --base。

## 目标

消费 E-0335 增补 HOTKEYTRIG-EV3（R606）：tr-battle 可写刀⑫「热键清位体＋
能力数据应用编排段级站序模型」落码——FUN_6f3a7960 清位复合体门序纯核＋
FUN_6f3ab180 真界段 A–J 站序表；**模型只落段级站序，670 条逐句行为不落**；
运行期接线沿留不接线。

## 证据 ID 与资源依赖（零新取证·零新 REA job 纯消费）

- 权威面：docs/evidence/e0335.md「增补（HOTKEYTRIG-EV3）」（R606）；
  验收入口 evidence/summaries/e0335-hotkeytrig3-ev.txt（sha256
  8a4610c51fbd150a6b65bbd75be5c89b5ef9b24b21413470f9c88aa2ec684fb7，5322B
  纯 LF）＋探针 evidence/parsers/probe_e0335_hotkeytrig3_ev.py（sha256
  66e9fdaecbf0db330fa9b2bd6f552103ae3cd8855baeb887640c6880e4d30245，
  61834B——PIN 站表/extent/sha/census/ab180_callees 48 行机械转录源）。
- join（引用不重证）：HOTKEYTRIG-EV2（R605 +0x5ac 写方域/哨兵
  0x6fa4a5d8）；e0333:590（+0x144『置 1』单站）；E-0005（FUN_6f023e00
  偏好懒初始化）；EV2-B4（0x6f3b5810 冷却链首体）；e0333 单源
  game_hud/resources/command_bar.rs PUSH_FACE_AC790（③销案面）。
- Game.dll sha256 e04d1716…0c3a 动前实跑一致；sentinel clean。

## 实现范围

- **新件 crates/war3/src/game_input/hotkey_clear.rs**（模型层·纯核显式
  输入承载）：
  - 真界身份锚五件（ORCH_BODY 2445B/670 sha eb47e3ee… hard-end／
    CLEAR_BODY 723B/219 sha 981d3f59…／SEWN_R605 2494B 勘正对照／
    VT_THUNK_ABB30 14B 分立／NOISE_BODY_347665 561B 归判）；
  - `clear_body` 门序纯核：五门 {arg 空/句柄 null/'lga+'
    0x2b61676c/忙碌 +0x20/状态旗 +0x5c&0x100} 极性逐条对齐 SEQ
    （je/jne→0x6f3a7c1a 退场臂）→旗写 +0x144/+0x90→vt+0x68→双读
    0x6f6518d0/0x6f66dfe0→子链环 {0x12c 计数/0x130 基/8B 条目}
    （环空干净退 0x6f3a7c11 不落清位）→清位站 0x6f3a7ba0
    `[record+0x5ac]=-1`（record=[entry+0x190]）；
  - `SEGMENT_CALLEES` 48 行（A11/B5/C7/D4/E5/F3/G0/H4/I2/J6/GsCheck1）
    ＋`ORCH_STATIONS` 19 站＋`CLEAR_STATIONS` 10 站＋caller census
    （编排体 E8 恰 0＝vt 槽候选沿留／清位体 E8 恰 1 独占）。
- crates/war3/src/game_input.rs：`pub mod hotkey_clear;`＋re-export
  （工作树形——姊妹窗行已在其 R614 提交内，本窗差恰本窗两块；
  CRLF 1026 守恒）。
- **新套件 crates/war3/tests/battle_hotkeyclr_e0335.rs**（G0–G4）。

## 未决项（沿留移交，R616 起·按需域窗）

- ①FUN_6f3ab180 进入通道（全镜像零静态引用·运行期他机＝R606 沿留①）；
- ②FUN_6f3a7960 逐句深面（旗域语义/子链载荷＝R606 沿留②）；
- ③段内 callee own-body 12 件（R606 沿留③）；④0x6f3abb30 thunk slot
  0x12c/4=75 归属类（R606 沿留④）；⑤运行期接线（编排体/清位体触发序）。
- 值语义（热键字符映射等）不发明＝域词承既档。

## 验证结果（实际输出）

- 定向套件 battle_hotkeyclr_e0335 **5 passed 0 failed**；
- 同域回归六套 **98/98 零回归**（battle_input_e0335 16·e0335b 9·
  e0335c 10·battle_takerprot_e0335 12·game_input_e0094_e0213 23·
  world_pick_projection_e0335 3）；
- `cargo check -p war3 --lib` EXIT 0；rustfmt 三件幂等 CLEAN
  （game_input.rs CRLF 守恒零 lone-LF）；
- evidence_index_format **6 passed 0 failed**（EVIDENCE.md 行级替换后）；
- game_input_e0094_e0213 首跑 17 红＝360 TEMP 根写拦环境坑（tests:38
  temp_dir 写盘 code 5）非码红——TEMP 归位项目子目录
  （.local/tmp_hotkeyclr）整条重跑全绿（在档配方）；
- **全量未跑〔多窗口令〕**。
- 插入块 rustfmt 形整理时 rustfmt write 一次把 game_input.rs 整文件
  CRLF 翻 LF（1026 行）——自 .local 快照复原后改手工按 rustfmt 期望形
  重排插入块（零他窗行触碰），--check 三件全绿。

## 账目（本提交）

- crates/war3/src/game_input/hotkey_clear.rs＋
  crates/war3/tests/battle_hotkeyclr_e0335.rs＋
  crates/war3/src/game_input.rs（工作树形）；
- docs/evidence/e0335.md（消费注记八·LF 尾追加）；
- docs/tracks/tr-battle.md（前沿 R615 置顶·可写刀⑫已落码 R615＋承载
  hotkey_clear.rs 两处段替换）；
- docs/EVIDENCE.md（E-0335 行开发列＝合并瘦身两笔〔TAKERPROT2 描述词→
  注记三/六节头承载／HOTKEYLD 描述词→注记七节头承载〕＋尾 token
  「；HOTKEYCLR 消费=清位体＋编排段序模型层（注记八）」＝格 96→99≤100
  ·段全≤45〔4/26/20/16/29〕·CR 守恒 397·单行差；index-row 基
  2a3e4b8ba·首造 blob 撞基点前移检出 E-0291 行陈旧＝CAS-FAIL 弃用重造
  先例注记）；
- .zcode/plans/battle-parity-ledger.md（R615 节·LF 尾追加）；
- 本任务记录。

## 对账与避让

- 可写刀⑫开工现读＝「未消费·R611 挂出」＝未被消费；姊妹窗
  BATTLE-HOTKEYLD-W 消费⑪（R614 已落库）零触碰；其 R614 沿留③明记
  「loader FUN_6f3ab180 段级站序模型＝⑫域消费」＝与本窗面互认一致。
- 取号：R613 被 R612 节沿留移交指针预占（R614 窗让号先例在档）＋R614
  被 HOTKEYLD 占＝本窗取 **R615**；消费注记号八（七被 HOTKEYLD 占）。
- 盘面他窗在途件（audio FWDPAD 系/audio.rs M/render sdbhost20 系 M/
  q2sub 残留）零触碰零卷入；R611 暂不挂面清单全数不碰。
