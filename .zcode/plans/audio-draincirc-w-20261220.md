# AUDIO-DRAINCIRC-W 任务记录（audio 台账轮 118·2026-12-20·tr-audio 可写刀⑧消费落码）

## 目标

消费 docs/evidence/e0291.md 取证注记六十（轮 114 AUDIO-NEIGH7-EV·82993a2a7）＝通知链上游
排水循环族四体（0x6f0f2c70/2ca0/2cd0/2d00·同模板 20 条域驱动 while 形）＋界查元装载体
twin（0x6f0f2d60/0x6f0f2740）＋vt[0] 释放清域体（0x6f0f2e20）＋双域对门助体（0x6f0f2d90）
七体 thiscall 原语逐句转录模型层，落 `audio::drain_circ` 新子模块；notif_upstream::
fwd_dispatch 四替身承载的逐句转录替换载体就位（站序/事件/替身注入面契约恒等保持）。

## 证据 ID 与资源依赖

- 权威面：e0291.md 取证注记六十（extent PIN＋129 条 SEQ＋census 三通道×7＋jcc/rel 第二
  通道×8＋站窗×5＋twin/位门孪生/桩 extent）。
- 摘要：evidence/summaries/e0291-neigh7-ev.txt（9784B·sha256
  bedd186ca8584fbc6a3ca2849b53741f9feb629c3d289c1c795e075d09de1c0c·TOTAL 244）；探针
  evidence/parsers/probe_audio_neigh7_ev.py（sha256
  dc06f185e98207963a44f258548180e4fdf424058d64623405122413ed244112）＝PIN/SEQ 机读源
  （动前实核一致）。
- 既档 join：audio::notif_upstream（轮 113 消费注记十）FWD_CALLEES/BAND_PINS 单源；
  audio::notif_fwdpad（轮 112）注入面契约承原样。
- 零新 REA job（写码窗纪律）；零 War3.exe 启动/attach/运行期探针；零视觉判读。

## 实现范围

- crates/war3/src/audio/drain_circ.rs 新件：地址锚族（FN_DRAIN 系/ST 站系/DOM 域系/
  GATE_PAIR 双域对/NODE_BIT 谱）＋DrainPin 七体钉表（extent/head8/tail6/pre·post cc/
  domain_off/disp_form/call_site/orphan/sha/masked）＋TWIN_PIN＋BITGATE_PINS＋CENSUS
  ×8＋JCC_REL_NOTE＋DRAIN_SLOTS 四槽表＋五 SEQ 权威表 89 行＋DrainEvent 六型/
  ElemLoadOutcome/DrainHooks 注入面＋drain_body/gate_helper/elem_load/free_slot 四转录
  函数＋fwd_dispatch_transcribed 转录替换载体。
- crates/war3/src/audio.rs 一行 pub mod 注册。
- crates/war3/tests/audio_drain_e0291.rs 新套件 V0–V8（期望值全部自注记六十/摘要原文
  转抄，零取自实现输出）。
- **禁改面遵守**：notif_upstream.rs／notif_fwdpad.rs／audio_notifup_e0291.rs／
  audio_notiftail_e0291.rs 零触碰（姊妹窗 AUDIO-NOTIFTAIL-W 文件面；其 notif_upstream.rs
  在途稿班中已现于盘面＝零触碰零卷入）。任务书「notif_fwdpad.rs 内 fwd_dispatch 替换点」
  与「notif_upstream.rs 禁改」两条并存＝按文件面互斥裁定：替换载体落本窗新模块
  （fwd_dispatch_transcribed），notif_upstream::fwd_dispatch 本体替身承载保留＝既有套件
  契约形，一行委托接线归沿留①（域窗）。

## UNPROVEN/未决项（不补猜）

- 位门孪生 {0x6f10afe0/0x6f10af80} own-body＝登记不展开＝替身承载；{+0x34,+0x38}↔bit15
  与 {+0x24,+0x28}↔bit14 对应＝机械形差互证·域词语义＝注册域窗。
- 四域 {+0x7c,+0x8c,+0x9c,+0xac} 域写方＝注册域窗沿留（模型只读重读形）。
- 2d60/2e20 静态孤儿＝运行期引用通道＝他机承原样。
- twin 2740/尾臂宿主 0x6f039440/caller 0x6f0f2ea0/桩 0x6f0f2e40＝extent 级承载。
- 助体 arg2 零门 je 靶＝0x6f0f2db0（第二对门块入口）＝arg2 零仍达第二对·按 SEQ 机读落码
  （注记六十 主面④散文「直退」不采·SEQ 地址为权威）。

## 验证结果（实际输出）

- 新套件 audio_drain_e0291 **9 passed 0 failed**（cargo test --workspace --test
  audio_drain_e0291·EXIT=0）。
- 同域回归：audio_fwdpad_e0291 7/7＋audio_music_cascade_e0291 14/14＋
  audio_silence_band_e0279_r82 9/9＋audio_notifup_e0291 8/8〔域守卫加测·任务书三套之外
  自加〕＝合跑 **47/47 绿**（姊妹窗 notif_upstream.rs 在途稿现态下复跑仍绿＝join 面未受
  波及）。
- cargo check -p war3 --lib 绿（2 warning＝notif_upstream 既有 VT_ 常量命名·零触碰）。
- rustfmt：drain_circ.rs＋audio_drain_e0291.rs --write 后 --check 幂等 CLEAN；audio.rs
  本行无恙（audio.rs --check 递归出的 notif_upstream diff＝姊妹窗在途稿·非本窗面不代修）。
- 全量未跑〔多窗口令〕。
- Game.dll sha256 e04d1716…0c3a 动前实跑一致。

## 生成期检查侧红（全 builder/检查侧·机器读数零改动）

- 首跑 46 错＝宏调用点漏 RefCell 包装（Mem::cell 收口）＋ExpPin 15 元组超 Rust 元组
  trait 上限 12（改派生结构体）。
- E0502 set/peek 重叠借用两处（借位拆分）。
- 三处测试设计红＝①elem_at 地址换算键错（(base,idx*4)→平地址 base+idx*4）②推进替身
  「首个非零域」弹与多域 setup 冲突（改按 worker 配对弹·测策≠引擎语义）③V2/V6 期望
  事件漏 BitGate15 交错。全数修正后 9/9 绿。

## 账目

docs/evidence/e0291.md（消费注记十二·BLOBFILE 纯 LF 尾追加·显式 --base）＋
.zcode/plans/audio-asset-ledger.md（轮 118 节·同款）＋docs/tracks/tr-audio.md（已落码行
追加＋可写刀⑧翻已落码＋前沿轮 118 置顶 1:1 前插）＋docs/EVIDENCE.md（E-0291 行开发列
合并瘦身＋尾 token「；排水循环族落码（12-20 轮 118）」·触及加跑 evidence_index_format）
＋drain_circ.rs＋audio_drain_e0291.rs 两新件＋audio.rs 一行＋本任务记录＝crates 其余零
触碰＝工作件留 .local/draincirc/（检索脚本·日志）不入仓。
