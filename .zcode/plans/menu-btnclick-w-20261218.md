# 任务记录：MENU-BTNCLICK-W（glue·menu 台账 R467·消费落码窗）

- **窗身份**：war3rs 仓库（D:\code\GameCode\war3rs，main）glue/menu 线写码窗，轮询调度派出（GLM-5.3-Flash）。调度基点 HEAD=80af2c4d。
- **任务面**：消费 docs/tracks/tr-glue.md 可写刀「E-0246 弹窗按钮点击面」（menu 台账 R466 挂刀）——落码弹窗按钮点击接线：三钮事件号 0 直挂宿主注册＋slot3 逐钮 close(kind) 语义＋DialogIcon 模板消费帧（+0x190）。
- **证据 ID**：E-0246 增补批 e（2026-12-18 MENU-BTNKEY-EV 取证窗）；机械锚 `evidence/summaries/e246e-btnkey.txt`（110/110 PASS 双跑同哈希 1233e897…5d45）；raw 交叉窗 `evidence/raw/out-20261118081759-e270n-kindvals-droe.json`（0x6f296580 窗 112B）。查库命中复用：`glue::events::EventChannel::ControlStandard`（原语 0x6f0bf020 单源）、`evtchain::targets::CONTROL_VISIBLE_FIELD/MASK`（+0xb0&3 门常量）、`game_hud::backdrop::BACKDROP_TILE_VARIANT_INSTALL_VA`（FUN_6f0a62a0 单源）、`popupface::DIALOG_CLOSE_VA`/`DIALOG_MODE_TEMPLATES`。

## 证据契约（写码前落定；钉值取批 e ①③④＋e246e-btnkey.txt＋raw 机械解）

### 事实①装配期三钮注册＝事件号 0 直挂宿主
- 装配体 0x6f28fcf0 三注册站 `call FUN_6f0bf020` @0x6f28fe4b/0x6f28fe5b/0x6f28fe6b；
- ECX 装载站：`8b 8e 94 01 00 00`（[esi+0x194] OK）@0x6f28fdfc／`8b 8e 98 01 00 00`（+0x198 Yes）@0x6f28fe50／`8b 8e 9c 01 00 00`（+0x19c No）@0x6f28fe60；
- 每站栈序 `push 0`（事件号）/`push esi`（宿主）/`push 1`；通道=控件标准（FUN_6f0bf020 硬编键 0x40090064＝EventChannel::ControlStandard）。
- **验收**：活档字节断言三站 call rel32→0x6f0bf020＋三条 ECX 装载字节＋站前 `6a 00 56 6a 01`；注册↔分发闭环（事件号 0 ↔ slot3 门1）。

### 事实③slot3 帧比较体 0x6f296580 逐钮↔kind（点击分发热路径）
- 序言 `55 8b ec`；门1 `83 78 08 00`（cmp [eax+8],0）@0x6f296586＋`75 62`（jnz 失败支）@0x6f29658a；门2 `f6 81 b0 00 00 00 03`（test byte [ecx+0xb0],3）@0x6f29658c＋`75 59`（jnz 失败支）@0x6f296593——**门极性=raw e270n 窗机械解出（双短 jnz→0x6f2965ee 失败支），&3==0 可见才过，与 FUN_6f292320 模态查询同约定**；
- 载荷 `8b 40 0c`（mov eax,[eax+0xc]=被点钮帧指针）@0x6f296595；
- 三支（体序 OK→No→Yes）：`3b 81 94 01 00 00` @0x6f296598＋`33 c9`（kind 0）@0x6f2965a0＋`8d 51 01`（flag 1）@0x6f2965a2＋call→0x6f28db50 @0x6f2965a5；`3b 81 9c 01 00 00` @0x6f2965b3＋`b9 02 00 00 00`（kind 2）@0x6f2965bb＋`8d 51 ff`（flag 1）@0x6f2965c0＋call @0x6f2965c3；`3b 81 98 01 00 00` @0x6f2965d1＋`b9 01 00 00 00`（kind 1）@0x6f2965d9＋`8b d1`（flag 1）@0x6f2965de＋call @0x6f2965e0；
- 失败支 `33 c0 5d c2 04 00` @0x6f2965ee；体界 cc @0x6f2965f4（体长 0x74）；
- **体内 E8 恰 3 站全→FUN_6f28db50＝无点击音站**（对照 slot21 键路 2×FUN_6f33b500）——点击路 payload=kind {0,2,1}、flag=1、**零 AudioCall**；E8/E9 零直调 caller（纯 vtable 槽3 分发）。
- **验收**：活档字节断言全序＋E8 普查；模型 `button_click_kind(event_no, clicked, b0_and_3)` 门链三支与字节语义一一对拍；menuflow 点击路径断言 payload=kind＋零 AudioCall＋（有 callback）回投 case=显示期令牌/payload=kind。

### 事实④模板消费帧=[+0x190] DialogIcon
- 施加站 `mov ecx,[edi+0x190]` @0x6f29c51f（消费帧=装配序第 2 名=CDIALOG_WAR3_BINDS[1]）；call FUN_6f0a62a0 @0x6f29c534（五参形 P1=模板串,0,0,0,1）；模板表 0x6f97587c[3] 复用[1] 指针 0x6f975cc4（=dialogbox-error.blp）。
- **验收**：活档字节断言施加站与 call rel32；face 模板施加钉值（消费帧槽位常量+accessor）；`DIALOG_MODE_TEMPLATES[3]==[1]` 断言。

## 实现范围
- `dialog/assembly.rs`：批 e 事实①注册站静态表（ButtonRegSite/CDIALOG_WAR3_BUTTON_REGS/BUTTON_EVENT_NO）。
- `dialog/face.rs`：slot3 分发常量＋`button_click_kind` 门链三支模型＋注册记录（assemble 填充）＋模板施加钉值常量与 show 内施加语义（icon_template 记录）。
- `menuflow/mouse/dialog.rs`：`try_click_war3_dialog` 改走 slot3 分发（命中域→注册钮帧指针投影→`button_click_kind`→`close_war3_dialog(m, kind, 1)`；零点击音）。
- `glue/popupface.rs`：`DISPLAY_UI_RESIDUALS` 原①③闭合注记（保「E-0246/未决①/未决⑤」token——p1_page_flow_state/pages_vertical 回归锁）。
- 测试：新套件 `crates/war3/tests/dialog_btnclick_e0246e.rs`（活档字节钉值＋模型对拍＋GlueMgr 组合）；`menuflow/tests.rs` 增点击路径语义测试。

## 未决项
- 点击命中域→注册钮帧的投影（backdrop 命中归并到所属钮帧）：命中测试工程承载，注记如实（原版 event+0xc=注册帧指针；backdrop↔button 视觉同域，注册面只挂三钮帧）。
- 装配尾站 FUN_6f29c500(0) 初始模式施加（S1-A4）未建模（显前不可达·按需窗）。
- BTNCOL-EV R467 沿留①-④（COC 按钮链/次表写站等）归其域窗原样；E-0264 开发列 119 字既有红归其域窗。
- lib 内建新测补跑＝menuflow/cmdbar 域树愈窗。

## 验证结果（实际输出）
- **新套件 `dialog_btnclick_e0246e` 4/4 绿**（fact1_button_register_stations_live_bytes/fact3_slot3_body_live_bytes/fact4_icon_template_apply_live_bytes/host_button_close_replays_kind_payload；`cargo test -p war3 --test dialog_btnclick_e0246e` → `test result: ok. 4 passed; 0 failed`，rustfmt 后复跑同绿）。
- **同域回归 11 套件 56 测全绿**：dialog_assembly_e0178 12/0、dialog_e0089 9/0、dialog_face_e0246 2/0、dialog_replay_e0272 6/0、getstr_e0246 2/0、popup_dispatch_e0246 4/0、menu_confirm_dialog_text_e0315 1/0、menu_popup_items_e0334 1/0、menu_resolution_popup_e0337b 5/0、p1_page_flow_state 9/0（DISPLAY_UI_RESIDUALS token 锁通过）、pages_vertical_e0008_e0101 5/0。
- **cargo check -p war3 --lib 干净**（Checking war3→Finished 零 error 零本窗 warning）；rustfmt --edition 2021 六触及件 --check CLEAN。
- **evidence_index_format：5 passed / 1 failed**——唯一红=`E-0264 开发列整格 119 字超 100`＝HEAD 既有红归其域窗（BTNKEY-EV/BTNCOL-EV 两窗同记录）；本窗 E-0246 行合规（落库后复跑见下）。
- **lib test 目标被 HEAD 既有破编译挡＝本窗 lib 内新测（face 单元 `synth_button_click_dispatch_and_regs`＋menuflow `dialog_button_click_slot3_dispatch`）编译零错不跑**：rustc 错误面全在 `game_hud/cmdbar_emit_core.rs` cfg(test)（E0596/E0373，eef65c9c CMDBAR-CORE-W 落码窗「lib 内建向量未跑·沿留⑥」同态；非本窗面零触碰）——同语义已由 dialog_btnclick_e0246e 集成套件实跑覆盖（模型门链/三支/回投 payload=kind/live 字节）。
- **全量未跑（多窗口令）**。

## 对账与取号
- 开工基点 HEAD=80af2c4d＝班中前移多笔现读为准（eb5a818c/e1a6a141/b9db7b9b MOUSE-SELECT-W/b24a9d38 STORM-HOSTSWEEP-EV/8b958d78 MENU-BTNCOL-EV）；初取 R467＝BTNCOL-EV 先落库保号＝**本窗让号取 R468**；共享档（e0246/tr-glue/EVIDENCE/台账）增量全自 8b958d78 HEAD blob 构造（BLOBFILE·显式 --base·提交前重 fetch）；他窗在途件（cmdbar_emit_chain.rs M＋battle_hud_cmdbar_emit3_r525.rs＋render-txtnorm3 两件）零触碰零卷入。

## 账目
- docs/evidence/e0246.md（批 e 消费注记·LF 尾追加）＋docs/EVIDENCE.md（E-0246 行开发列翻已落码·mixed CR 397/LF 398 计数恒）＋docs/tracks/tr-glue.md（可写刀行翻已落码·前沿行零触碰）＋menu 台账 R468 节＋本记录＋crates 五件＋新套件。
