# 任务记录：BATTLE-CINEWIRE-W 续棒（battle 台账 R562·R560 沿留⑤三帧族消费接线落码）

- **窗口**：BATTLE-CINEWIRE-W 续棒（同会话续做·写码名额·2026-12-19）。原任务 R561 已落库 4f23437e。
- **目标**：R560 沿留移交⑤「三帧族消费接线（HUD 域窗按需）」（E-0328 增补三十八③＝R560 帧族类名定谳）消费进 battle HUD 产品模型层。

## 证据 ID 与资源依赖

- **证据节**：E-0328 增补三十八（docs/evidence/e0328.md·R560 BATTLE-CINEGATE-EV 续棒落库 cf5d3c99d）＋battle 台账 R560 节＋探针摘要 evidence/summaries/e0328-cinegate-ev32.txt（sha256 5d75a8696697e23d10ed3500df1fca7d7766b19cd0b5e48d3d3fcb43e993695a·3536B 纯 LF——HEAD blob 权威面实算逐位一致）＋R561 落码节（journal direct 形三站既有面）。
- **零新 REA job**（写码窗令）。

## 查库先行

- frame_slot14.rs `CFRAME_BASE_VT=0x6f95a760` 既档单源命中（R560 同表）＝**复用不另立**（公共项目录纪律；r562 套件 S2 恒等断言锁定）。
- SMF/CSFT/SimpleConsole 类名常量全 crates 零在档＝消费缺口成立。

## 实现范围（cine_gate.rs）

1. **帧槽 doc 类名升级**（引擎侧名字串/RTTI 断言锚·非观感推断；实例序/显示位置映射未证不推断）：FRAME_SLOT_3EC/3F0/3E4＝CSimpleMessageFrame 三连；FRAME_SLOT_41C/424＝CFrame；FRAME_SLOT_428＝'SimpleConsole' 名串锚；TWEEN_CHANNEL_374＝CSimpleFadeTimer 通道。
2. **R560 常量族 17 增**：SIMPLE_MESSAGE_FRAME_CTOR_VA(0x6f0c1ac0)/VT(0x6f95cf38)·SIMPLE_CONSOLE_NAME_VA(0x6f98c594)·CFRAME_SHELL_VA(0x6f0a1760)/BODY(0x6f0a0b80)·SIMPLE_FADE_TIMER_{VT 0x6f98993c,EMBEDDED_VT 0x6f9899ac,CTOR 0x6f318330,TICK 0x6f331fc0,EVAL 0x6f3224e0}·CGAMEUI_CTOR_VA(0x6f349fa0)·七存槽站 CGAMEUI_SLOT_STORE_{424,428,41c,374,3e4,3f0,3ec}。
3. **建帧槽序记录面** `cgameui_ctor_frame_slots()`：CgameuiSlotFrameClass 四域枚举＋CgameuiFrameSlotCtor{station_va,slot_off,class} 七站（站址序升序＝ctor 体内装配序；邻槽 +0x420 写站 0x6f34a932 与浮点初值三枚在案未承载＝装配域窗沿留）。
4. **tick 门语义** `tick_proceeds(tag)`（R560 定谳①：到期 thunk 传 &CKeyEvent{+8=tag}→tag==0→proceed＝ShowInterface 补间族 arg2=0 正常执行；tag≠0 事件臂 tick 早退 ret 0）＋TW_TAG_OFF 语义注记。
5. journal FrameByte90Vt doc 三帧类名注记（+0x90/vt+0x68-64 对偶语义名未证沿留）；FadeTweenRecord doc 补 tag 语义；头注 R562 段＋证据边界重写。

## 沿留零猜测边界

- 三帧族**实例序/显示位置/内容写方**映射未证＝不推断（R560 类名走 ctor 锚·实例序无锚）。
- `+0x90`/`vt+0x68-64` 对偶语义名未证＝R560 未决②。
- `[+0x428]` SimpleConsole 走 vt+0x68/64 显隐原语——到产品 flags 位映射未证＝**不接 CinematicPanel 同族消费**（flags_c 位1＝vt+0xd0/d4 面 E-0177；vt+0x68/64 映射无证）。

## 未决项（沿留·按需域窗）

①泵宿主 FUN_6f05f710 内部（R560 未决①·timer 域）②+0x90/vt 对偶语义名（R560 未决②）③FUN_6f38c9f0/6f38f250/6f3af120 业务名（R560 未决③·联盟域窗）④CBuffIndicator +0x854/+0x878/+0x99c 三域业务名（R560 未决④·buff 域窗）⑤三帧族内容写方域（CSimpleMessageFrame 文本写方未取证·归取证窗）⑥SimpleConsole/CFrame 显隐映射与实例序。glue gameui/cine_state.rs 头注勘正段维持（menu 域窗件零触碰）。

## 验证结果（实际输出）

- `cargo check -p war3 --lib` EXIT=0。
- `cargo test` 定向 7 套件 **100 passed 0 failed**：battle_hud_cine_gate_r562 **5/5**（S0 摘要 sha 锚＋16 常量钉值／S1 建帧序七站对拍（站址序升序＋三元组逐站＋类域计数 3 SMF）／S2 CFrame vt 单源恒等／S3 journal 三帧站槽∈SMF 槽集／S4 tick tag 门语义）＋r561 7/7＋r468 5/5＋misc_ui_flow_e0328 21/bridge 35/e0246v 14/e0333g 13。
- rustfmt 两件 CLEAN（cine_gate.rs/r562 套件）。
- **全量未跑（多窗口令）**。

## 对账与账目

- 续棒令（R561 落库 4f23437e 后同窗续棒）＝fetch 后 HEAD==origin/main==cf5d3c99d 零前移＝台账末节现读 R560＝沿留⑤原文「三帧族消费接线（HUD 域窗按需）」＝「第562轮」pickaxe 全库零命中＝sentinel clean。
- 盘面他窗在途件零触碰（sdbhost20 两件幻影 M；ev32 探针/摘要已随 R560 落库）。
- 账目：docs/tracks/tr-battle.md（前沿 R562 行置顶 1:1 前插）＋台账 R562 节＋docs/evidence/e0328.md（消费注记·增补三十八节尾追加）＋docs/EVIDENCE.md（E-0328 行增补列早段两笔瘦身迁详情档〔「余见档；」删＋「HUD 开局增补及勘误（12-16）；」迁·承载=e0328 增补四节/勘误节在档机械核·沿 R560 瘦身先例〕＋尾加 token「三帧族消费接线（12-19 R562）」·CR 守恒 397·整格 ≤160 断言内置实测 127）＋cine_gate.rs＋battle_hud_cine_gate_r562.rs（新件）＋本记录＝工作件留 .local/battle-cinewire-w2-r562/ 不入仓。
