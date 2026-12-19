# 任务记录：BATTLE-CINEWIRE-W（battle 台账 R561·可写刀⑥消费落码）

- **窗口**：BATTLE-CINEWIRE-W（ZCode 派工体系窗·GLM-5.3-Flash·周六下午 4 窗令补位窗之一·2026-12-19）。
- **目标**：把 E-0328 增补三十七（R558 BATTLE-CINEGATE-EV 取证五面）消费进 battle HUD 域产品模型层＝cine_gate.rs journal 六站精化＋帧级 alpha 写面原语＋CFadeTimer 补间记录面＋id0x1e 完成桩＋HudRuntime 消费入口（tr-battle 可写刀⑥「ShowInterface journal 显隐发射链产品模型层·取证已闭 R558·未落码」）。

## 证据 ID 与资源依赖

- **证据节**：E-0328 增补三十七（docs/evidence/e0328.md·R558 落库）＋battle 台账 R558 节＋探针摘要 evidence/summaries/e0328-cinegate-ev31.txt（sha256 0170fd4674792fe50533d015c698a74427d850dd06457d986bb351c1938e2a7e·3453B 纯 LF——HEAD blob 权威面实算逐位一致）＋R557 极性裁定节（STUB_SEQ 16 条·态写站址 0x6f356503/5cd/7a3/86a）。
- **零新 REA job**（写码窗令）；零桥 PE 直读不需要（消费面全在档）。

## 实现范围（产品承载）

1. **cine_gate.rs**：
   - 常量族＋26：帧槽 `FRAME_SLOT_41C/424`＋辅助体槽 `FRAME_SLOT_3AC/3A8`＋`FRAME_ALPHA_APPLY_VA(0x6f09ca50)/FRAME_ALPHA_OFF(0xac)/FRAME_ALPHA_NOTIFY_VT_OFF(0xa4)`＋CFadeTimer 族（vt `0x6f9899c8`/tick `0x6f331f70`/求值 `0x6f322430`/收尾 `0x6f33e070`/复位 `0x6f31c250`/注册 `0x6f7c0480`/上行 `0x6f3222b0`/下行 `0x6f3225f0`）＋事件块 `0x6fb69678/80`＋vt[3] `0x6f3519c0`＋桩 `0x6f351980`＋通道偏移 0x2a8/0x2ec/0x330/0x374＋补间六字段 0x28..0x40＋隔站形载/调站对。
   - journal op：`FrameAlphaCall { slot_off, alpha, force }`（六站）＋`FrameGuardCall { slot_off, va }`（辅助重挂）＋`TweenArm` 扩 `pair_load_va/pair_call_va`；隐藏支初版单站 `SupportBody{0x6f09ca50}`→三站 FrameAlphaCall；`FrameShowTrio` 计数承载→direct 形三站 `[+0x3ec/0x3f0/0x3e4]` 各随 `+0x90=1`/`vt+0x68`＋`[+0x428]` 站（枚举值保留不再发射）。
   - `show_interface_ops` 站址序精化（增补三十七站址锚全数落序；根 alpha push 0x5c8/0x868 与态写 0x5cd/0x86a 交错＝journal 聚合序不定·维持 EV3 域注记）。
   - 写面原语 `frame_alpha_unchanged(current,alpha,force)`＝Unchanged 门（arg2==0∧当前==arg1→no-op）。
   - CFadeTimer 补间记录面 `FadeTweenRecord`（六字段 {+0x28 start,+0x2c duration,+0x34 state,+0x38 帧柄,+0x3c 回调,+0x40 tag}）＋`request_gate` 三门（帧空/时长==0.0f 等值门/忙态==2）＋`eval_alpha`（p=clamp((now−start)/duration,0,1)·state0=255.0×p 上行/state1=255.0×(1−p) 下行·**f32 公式面——f32→字节转换指令未转录＝端点 0/255 钉值·中点不钉沿留**）＋`expired`（now>start+duration·沿探针摘要 E3 比较方向）＋`finish_alpha`（state0→(0xff,0)/state1→(0,0)/state2 早退 None）＋`finish_event`（arg≠0∧回调非空→tag）。
   - `event30_stub(ui,frame_alpha)` id0x1e 完成桩（态写回 2→4/其余→3·写回在先＋panel_gate `[+0xac]≠0xff`→施隐）。
   - `gate_first_frame` Unchanged 注记更新（「完成站待核」→「完成链已证 R558·event30 stub on finish」·首帧门决策不变）。
2. **game_hud.rs**：`HudRuntime::apply_fade_complete(ui,frame_alpha)` 完成链消费入口（桩＋panel_gate 施隐→CinematicPanel 面板面）＋`apply_interface_state_gate` doc 精化。

## 证据契约（验收向量）

- journal 六站钉值（显示/隐藏支 X 形互反）＋站址序断言（显示 0x5ee<0x5fe<0x658<0x683<0x6bd；隐藏 0x73a<0x773<0x88b<0x898）。
- Unchanged 门真值表（5 断言含 0/0xff 端点）。
- 补间模型对拍：三门逐门链／eval_alpha 端点（t=start/end→0/255 两方向）＋钳界＋中点 127.5 f32 面（不钉字节化）／expired 恰等不超时／finish_alpha 三态／finish_event 双门。
- 完成链端到端：态 2→4＋alpha 0≠0xff→面板隐；态 1→3；alpha==0xff→panel_gate 不过显隐面不动。
- X 形互反对拍（三槽 alpha 两支互异）＋state 常量域。

## 未决项（沿留·按需域窗）

①timer 域 tick 分派机（FUN_6f057d50 桶循环→vt slot3 调用站·R558 未决①）②tick 入参门 arg1 身份（R558 未决②）③state==2 忙态语义名（R471 busy2 判域）④帧族 {+0x3ec,+0x3f0,+0x3e4,+0x428,+0x41c,+0x424,+0x3ac,+0x3a8}/+0x90/vt+0x68-64 对偶业务名（R558 未决③）⑤f32→字节转换指令转录（求值体转换面·归取证窗）⑥buff 孪生对宿主域（R558 未决⑤）。glue gameui/cine_state.rs 头注勘正段维持（menu 域窗件零触碰·R557 沿留⑤承原样）。

## 验证结果（实际输出）

- `cargo check -p war3 --lib` EXIT=0。
- `cargo test` 定向 6 套件 **95 passed 0 failed**：battle_hud_cine_gate_r561 **7/7**（S0 摘要 sha 锚＋16 常量钉值／S1 journal 六站＋辅助体＋站址序＋隔站形载调站对／S2 门真值表／S3 补间模型对拍／S4 完成链端到端／S5 X 形互反＋state 域／S6 槽钉值）＋battle_hud_cine_gate_r468 **5/5**（S2 断言随三帧落位更新 FrameShowTrio→direct 形＋TweenArm `..` 通配）＋battle_misc_ui_flow_e0328 21＋bridge 35＋gameui_cine_state_e0246v 14＋battle_hud_e0333g 13。
- rustfmt 三件 CLEAN（cine_gate.rs/r468/r561；game_hud.rs 既存 5 hunk 漂移零代修沿 R557 裁·本窗新增行零 diff）；first_frame.rs 既存漂移零代修（非触碰面）。
- 盘面既有 warning（battle_misc_ui_flow_e0328_bridge.rs:16 `self` unused 等）＝非本窗面零代修。
- 查库先行：FrameAlphaCall/FrameGuardCall/event30_stub/FadeTweenRecord 全 crates 新命名零冲突；TweenArm/FrameShowTrio/SupportBody 消费方＝cine_gate.rs 本体＋r468 套件全数更新（grep 复核零遗漏）。
- **全量未跑（多窗口令）**。

## 对账与账目

- 调度基点 HEAD=faaccf5f0＝开工 fetch 后 HEAD==origin/main 零前移；台账末节现读 R558（文件序 R557→R559→R558）＝R559 ATKW 已占用＝R560 留 CINEGATE 续棒窗（sess_337b3f7c·盘面 probe_e0328_cinegate_ev32.py ?? 在途实证）＝本窗取 **R561**＝「第561轮」pickaxe 全库零命中＝落库前重 fetch 核零前移＋末节零占取。
- 他窗在途件零触碰：menu（E-0273 行 EVIDENCE.md M＋menu-cwire2 两件 ??＋menu-cwire-ev 任务记录 M）／render（drawpass 三件＋drawpass_batch_e0291＋render-q2wire 任务记录 ??）／sdbhost20 两件幻影 M。共享档交集核证：EVIDENCE.md 他窗 E-0273 行与本窗 E-0328 行**零行交集**（blob 自 HEAD 构造不含其行·他窗后续自理）；tr-battle/台账/e0328 他窗零在途。
- 账目：docs/tracks/tr-battle.md（前沿 R561 行置顶 1:1 前插＋可写刀行⑥→「已落码 R561」）＋台账 R561 节＋docs/evidence/e0328.md（消费注记尾追加）＋docs/EVIDENCE.md（E-0328 行尾 token「显隐发射链落码（12-19 R561）」·CRLF 守恒 397 断言内置）＋cine_gate.rs/game_hud.rs/r468/r561（新件）＋本记录＝crates 其他件零触碰；工作件留 .local/battle-cinewire-w-r561/ 不入仓。
