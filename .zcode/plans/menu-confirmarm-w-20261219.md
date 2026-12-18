# MENU-CONFIRMARM-W 任务记录（menu 台账 R482·消费落码窗）

- 日期：2026-12-19；窗别：glue/menu 线写码窗（ZCode 派工，GLM-5.3-Flash）；基点 HEAD=ff7c6420（fetch 后现读一致）。
- 目标：消费 tr-glue 可写刀「E-0167 confirm 倒计时 arm 闭值精化（R473·MENU-KEYNAME-EV 新挂〔未消费〕）」——dialog::confirm 模型 `arm` 显式输入承载按已闭证据改定值 0xf=15＋双路径布防模型精化；同节相邻面（未决⑤ 键码语义名销案面）doc 对齐。

## 对账

- fetch 后 HEAD=ff7c6420＝任务书基点，无班中前移。
- 台账末节现读 R481（MENU-SCRIPT2-EV 续棒二）零占＝本窗取 **R482**；tr-glue 前沿顶行 R481 一致。
- 盘面 M 三件（battle 台账/e0278.md/tr-battle.md）＋?? 两件（probe_render_sdbhost4_ev.py/render-sdbhost4-ev.txt）＝他窗在途件（BATTLE-CARRY9-EV/RENDER-SDBHOST4-EV 域）＝零触碰零卷入。
- 同批避雷窗（MENU-SCRIPT3-EV/BATTLE-CARRY9-EV/AUDIO-TRIGSRC-EV/RENDER-SDBHOST4-EV）与本窗文件面（confirm.rs/四共享档）零交集；SEAM-DEV/Codex 提交零触碰。

## 证据 ID 与依赖

- **E-0167 增补（2026-12-18 R473 MENU-KEYNAME-EV 节，docs/evidence/e0167.md）**：
  - 写站 FUN_6f29f580 **0x6f29f58c** `mov dword [edi+0x194],0xf`＝域内唯一非零写站（E-0315 §Q5 闭值 15 复钉）；
  - own-body SEQ [0x6f29f580,0x6f29f5c1) 0x41B/19 条：push esi/edi→mov edi,ecx→push 0xf→mov ecx,[edi+0x174]→**写站**→call FUN_6f0aa0e0（[edi+0x174]=OptionsTimeoutValue 接收·SetText）→lea ecx,[edi+0x178]→call FUN_6f7c0420 拆旧钟→push 1(repeat)/edi(owner)/0(tag)/[esp]=0x3f800000(1.0s 周期)→call FUN_6f7c0480 布防→pop/pop/ret；
  - caller 谱：E8 恰 1＝**0x6f2902a0**∈COC slot55 装配体尾段 [0x6f290210,0x6f2902b4)（批 h 三帧非空门 je 0x6f2902ae 跳过的倒计时尾段＝装配时布防）／E9 恰 1＝**0x6f297d73**∈slot25 [0x6f297d50,0x6f297d78)（Show 重布防尾跳）＝E-0315 §Q5「Show→slot25」单路径模型精化＝双路径同一单写站；
  - 键码门 FUN_6f152dc0 50 行推导：0x201=VK 0x0d 回车 RETURN/0x203=VK 0x09 TAB/0x309=VK 0x79 F9/0x200=VK 0x1b ESC。
- **E-0315 §Q5（2026-12-02，Unicorn 真字节）**：FUN_6f29f580 写 [+0x194]=15(0xf)＋FUN_6f0aa0e0(15) 刷 OptionsTimeoutValue(+0x174)＋先拆旧钟（FUN_6f7c0420）再布防周期 1.0f 秒/tag 0/repeat=1（FUN_6f7c0480）；Show(slot53 0x6f09d450)→slot25 尾跳链。
- **E-0272 事实④/E-0174 D7 键码门**：0x201=VK 0x0d（RETURN）销案面，R473 真字节复钉。
- 既有消费基座：e0167.md 消费注记（2026-11-14 confirm 段·`arm(counts)` 显式输入承载〔当时写入方未证〕）＝本刀消费更新对象；R471 MENU-CONFIRMFIX-W 键名勘正/观察者链模型＝不动。

## 证据契约（写码前落定）

- 输入：`arm()` 无参定值承载——原版倒计时域写方集闭 {ctor 0/dec/归零复位 0/定值 0xf}＝非零初值仅 FUN_6f29f580 0x6f29f58c 一站（probe S5 机器读数），旧显式 counts 输入退役；slot21 键码 0x200=ESC/0x201=RETURN；evt0 节拍驱动＝CEventTimer 布防回投（周期 1.0s＝0x3f800000 bits/repeat=1/tag=0/owner=this）。
- 预期：`arm()` → countdown=Some(15)＋log[0]=Armed{initial:15}；tick 序不变（递减→文本更新→归零复位+拆计时+AutoCancelled+Echoed(CANCEL)）；slot21/slot3 序不变；定值起点首拍 15→14。
- 钉值断言（新增内建测）：ARM_BODY_VA=0x6f29f580／ARM_WRITE_STATION_VA=0x6f29f58c／ASSEMBLE_ARM_STATION_VA=0x6f2902a0／SHOW_REARM_STATION_VA=0x6f297d73／TIMER_ARM_VA=0x6f7c0480／INITIAL_COUNTS=15／TIMER_PERIOD_BITS=0x3f800000。
- 验收入口：evidence/parsers/probe_menu_keyname_ev.py（S1–S6 全断言·基线 50/50 PASS 摘要 sha256 cfd7d851…24c2 与在档件恒等零漂移）＋新内建测 dialog::confirm::tests。
- 模型边界：文本刷新/拆钟/布防为原版 FUN_6f29f580 体内站（帧树/计时器实体不在模型域），模型按结构结论承载（Armed 事件+doc 注记站序），不模拟帧树、不发声。

## 实现范围

- crates/war3/src/dialog/confirm.rs 单文件：
  1. targets 新增五锚：ARM_BODY_VA/ARM_WRITE_STATION_VA/ASSEMBLE_ARM_STATION_VA/SHOW_REARM_STATION_VA/TIMER_ARM_VA；
  2. 新模块 arm_spec：INITIAL_COUNTS=15/TIMER_PERIOD_BITS=0x3f800000/TIMER_REPEAT=1/TIMER_TAG=0；
  3. ConfirmEvent 新增 `Armed { initial }` 变体；`ConfirmDialog::arm()` 改无参定值承载（站序注记入 doc）；
  4. slot21_key::UNNAMED_0X201→RETURN（R473 键名销案对齐·同节相邻面·外部引用零 grep 实证）；
  5. 契约/沿留段 doc 更新（「0x201 键名」「初值写入方」两旧沿留销案注记）；
  6. 测试：countdown_tick_to_auto_cancel 定值 15 拍序改写＋unarmed_and_post_reset_tick_forms 改写＋新增 arm_fixed_value_and_dual_path_anchors＋slot21_double_gate 注记更新。
- 不触 menuflow/render/glue：`.arm(` 外部调用方零（grep 实证）；menuflow OptionsConfirmState 15s 倒计时＝E-0315 M15 已落码面零交集。

## 未决项

- 零新增取证空洞；不投 REA job（写码窗令）。
- 沿留承原样：FUN_6f0566d0 查询域全貌（E-0192 六带收口、逐站语义不复制）。

## 验证结果

- **lib 内建测**：`cargo test --workspace --lib dialog::confirm`＝**9/9 PASS**（countdown_tick_to_auto_cancel/unarmed_and_post_reset_tick_forms/arm_fixed_value_and_dual_path_anchors/slot21_double_gate/slot3_zero_routes_countdown_body/slot3_shared_body_dual_gate/patch_dialog_class_face_anchors/echo_mechanism_constants/batch_h_observer_chain_anchors）。实跑经脚手架配方：HEAD 他窗既存破面（game_hud/cmdbar_emit_core.rs `#[cfg(test)] mod tests` 24 借用错＝eef65c9ca R521 自记「lib 内建向量未跑」）挡 lib test target——破测模块临时 cfg(any()) 化跑绿后 python 字节级复原，`git diff` 零内容差实证不入提交；他窗面零触碰零代修。
- **验收入口**：`evidence/parsers/probe_menu_keyname_ev.py` S1–S6＝**50/50 双跑同哈希 `cfd7d851…24c2`**（与在档摘要 evidence/summaries/menu-keyname-ev.txt 逐字节恒等＝零漂移）。
- **cargo check**：`cargo check -p war3` EXIT=0 零 error 零 warning。（`--all-targets` 态 32 错全为他窗既存：cmdbar_emit_core.rs 26＋tests/screenmgr_bnet_e0118.rs 6〔E0063 DefNode 缺 tree_id＝他窗加字段未更测试〕＋tests/lan_startgate_e0338.rs 1——均非本刀域零触碰，归属已登记。）
- **同域回归**：p0_pages_e0163_e0167_e0194 12/0＋menu_confirm_dialog_text_e0315 7/0＋glue_cases_esc_e0192 1/0＋dialog_assembly_e0178 5/0＝**25/0 全绿**（cargo test --workspace --test 四套件合跑 EXIT=0）。
- **rustfmt**：`rustfmt --check --edition 2021 crates/war3/src/dialog/confirm.rs` CLEAN（一处 assert 单行化自检红当场修）。
- **evidence_index_format**（改索引行加跑）：**5 passed/1 failed**——唯一红＝**E-0264 开发列整格 119>100＝HEAD 既存红**（非本刀行·多窗同判例连续移交归其域窗零代修：28e52203/8eeb82d4/33b8de766 等历窗同录）；本刀 E-0167 行位于 E-0264 之前、该测全行遍历顺序内已过＝单段/标题/状态枚举/行序/链接测全绿。
- **全量未跑（多窗口令）**。

