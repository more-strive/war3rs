# BATTLE-CINEGATEPOL-W 任务记录（battle 台账 R557·消费落码窗）

- **窗口**：BATTLE-CINEGATEPOL-W＝battle 线写码窗（ZCode 派工体系·GLM-5.3-Flash）；任务书基点 HEAD=5e7bbe309；2026-12-19。
- **目标**：e0246 消费注记·批 v「范围外候选③①」两件消费＝①gate_first_frame 极性勘正裁定＋落码；②busy::load_trigger 内联门单源化。

## 一、开工对账与让号

- 开工 fetch：HEAD==origin/main==5e7bbe309（零前移）；台账末节现读 R555；任务面核未被消费（cine_gate.rs 上次落码＝R468 f22b354e；busy.rs＝12-07 HUD-W4；CINEGATEPOL pickaxe 全库零命中；busy.rs 无 scene_channel）。
- **班中竞速与让号**：重 fetch 发现基点前移四笔 {4fe1ff8b5 render R222／b18d01548 menu 对账笔／bd050eb40 menu R496／**4aff0b16d battle CARRY19-EV R556**}＝CARRY19-EV 窗（同 battle 台账取证面＝R555 沿留②③ D2 byref/D8 槽域，与本窗 HUD 门面零交集）先落库保号 R556 并推远＝本窗按任务书预设规则**让号改取 R557**（台账末节现读 R556·「第557轮」pickaxe 零命中核证）。四笔与本窗四码件＋e0328＋EVIDENCE.md 零交集核证（交集仅台账/tr-battle 共享档＝blob 自 4aff0b16d HEAD blob 重建消化）；盘面 carry19 两件未跟踪件随其落库退场零触碰。

## 二、证据 ID 与依赖（零新 REA job·全在档）

- E-0328 增补四③（ShowInterface FUN_6f356480 体级与显隐写入面）；E-0177（vt+0xd0=置位隐／vt+0xd4=清位显极性）；E-0193（[CGameUI+0x400]=CinematicPanel·ctor 隐藏）；E-0246 批 u③（FUN_6f356480 own-body 0x46D/262 条·写站四站）；E-0246 批 v②（vt[3] 分发/id0x1e 桩三站）；E-0246 批 w（STUB_SEQ 16 条）；E-0246 消费注记·批 v（MENU-CGAMEUI-W R492·范围外候选③①登记面）；E-0333 增补（HUD-EV4）（busy::load_trigger 触发壳）。
- 在档转录机械走查件：`evidence/parsers/probe_e246u_callees_ev.py` SEQ_6f356480 262 条（84/84 PASS 三跑同哈希）；`evidence/parsers/probe_e246w_armhosts_ev.py` STUB_SEQ 16 条；摘要 `evidence/summaries/e246u-callees.txt`。
- Game.dll sha256 e04d1716…0c3a（动前实跑一致·独立字节锚 S0 断言）。

## 三、任务①：极性勘正裁定＝成立·翻转落码

- **机械对拍（三源互证）**：SEQ_6f356480 262 条逐站走查（转录存 .local/battle-cinegatepol-w-r556/seq_6f356480.txt）＝隐藏支〔flag=0·fade≤0〕态 3 写回（站 0x6f35686a）后 `[+0x400]` 先 `FUN_6f09ca50(0,0xff)`（SEQ 252-255）再 `vt+0xd4`（256-258＝显）；显示支〔flag≠0·fade≤0〕态 4 写回（0x6f3565cd）后 `[+0x400]` 先 `(0,0)`（101-104）再 `vt+0xd0`（105-107＝隐）＝X 形互反；e0328 增补四③原文自证；id0x1e 桩 STUB_SEQ（sete al; add eax,3·写回在先·[帧+0xac]<0xff 门过施 vt+0xd0）与显示支同帧同槽同向。
- **独立字节锚（本窗零桥 PE 直读·verify_polarity.py ALL PASS）**：四写站字节 `c7 86 80 01 00 00 <态>` {0x6f356503=2/0x6f3565cd=4/0x6f3567a3=1/0x6f35686a=3} 逐站全中；组合站 `8b 8e 00 04 00 00 8b 01 ff 90 <vt>`＝`[+0x400]→vt+0xd0` 恰 1 @0x6f356640∈显示 fade≤0 区域、`→vt+0xd4` 恰 3 {0x6f356596/0x6f356836/0x6f3568da}。**编码注记**＝vt+0xd0/d4 实编码 FF 90 disp32 形（+0x68/64＝FF 50 disp8 形），capstone 两形同渲染 `call dword ptr [eax + 0xd0]`＝字节锚必须按真编码构造（op_str 双编码同渲染·零桥 lesson 同族，本窗再证）。
- **落码**：`cine_gate.rs` gate_first_frame 翻转（态 3→Emit＝面板显〔引擎 vt+0xd4·alpha 0xff〕／态 4→Suppress＝面板隐〔vt+0xd0·alpha 0〕）＋头注裁定登记＋enum/函数 doc 同步；`game_hud.rs::apply_interface_state_gate` doc 同步（消费极性不变＝Emit→显/Suppress→隐）；套件 `battle_hud_cine_gate_r468` S3 断言翻转＋S4 重排（0/补间中态先核维持 ctor 隐藏形→hidden→显〔why 串更新〕→shown→隐）。语义自洽＝过场模式（HUD 隐）字幕帧可见／游戏 HUD 显时字幕帧隐；ctor 隐藏初值（E-0193）与 state 0=Unset 不变。

## 四、任务②：busy::load_trigger 模式门单源化落码

- `busy.rs` 内联门 `ui.mode == 1 || ui.mode == 3` 改 const join `glue::gameui::cine_state::scene_channel`（`scene_channel(ui.mode as i32) == SceneChannel::Bypass`）＋doc 登记 join 依据。
- **依赖方向核**：game_hud→glue 既有先例多处（data.rs/context.rs/esc_menu.rs/emission.rs）；glue 侧零 `use` 反向引用（cine_state.rs 头注自证「反向引用成环」）；等价性先由 gameui_cine_state_e0246v V6 对拍钉死（mode -1..=6 sweep），join 后恒等仍绿（13/13）。

## 五、实现范围（文件面）

- `crates/war3/src/game_hud/cine_gate.rs`（翻转＋doc）；`crates/war3/src/game_hud.rs`（方法 doc·CRLF 档 Edit 后 CR==LF 平衡核过 851/851·diff 仅本窗 hunk）；`crates/war3/src/game_hud/portrait/busy.rs`（join）；`crates/war3/tests/battle_hud_cine_gate_r468.rs`（S3/S4 翻转＋头注）。
- 共享档（BLOBFILE 自 4aff0b16d HEAD blob·显式 --base）：`docs/evidence/e0328.md`（裁定+消费注记节尾追加·纯 LF）；`.zcode/plans/battle-parity-ledger.md`（R557 节尾追加·纯 LF）；`docs/tracks/tr-battle.md`（前沿已落码 R557 行置顶·动态锚首前沿行前插·未触区字节恒等断言内置）；`docs/EVIDENCE.md`（E-0328 行增补列加 token·混合行尾档行级替换·该行 CRLF 保留·整格 142≤160／新增段 33≤50）。
- 任务记录本件；零触碰他窗件（盘面 sdbhost20 两件幻影 M 零触碰；glue/cine_state.rs menu 域窗件零代修）。

## 六、验证结果（只认实际命令输出·多窗口令全量未跑）

- `cargo check -p war3 --lib`：EXIT=0（12.74s）。
- `cargo test --workspace --test` 定向 9 套件（battle_hud_cine_gate_r468／gameui_cine_state_e0246v／battle_hud_e0333d／battle_misc_ui_flow_e0328／hud_cinepanel_ctorhide_e0193_e0177／game_hud_e0209／game_hud_render_e0209／game_hud_session_e0255／hudframes_cgameui_e0193）：EXIT=0＝**94 passed 0 failed**（5+13+18+35+3+8+2+7+3；日志 .local/battle-cinegatepol-w-r556/test_targeted.log）。
- `python -I .local/battle-cinegatepol-w-r556/verify_polarity.py`：ALL PASS（sha 基线＋四写站＋组合站支向分类）。
- rustfmt --edition 2021：cine_gate.rs／busy.rs／battle_hud_cine_gate_r468.rs CLEAN（test 件一行超宽已按 rustfmt 修复）；**game_hud.rs `--check` 5 hunk 全为 HEAD 既存漂移**（mod 序三处＋first_frame.rs:93＋apply_interface_state_gate Emit 长行·与 HEAD 逐一同位＝非本窗触碰面不代修·本窗新增行零 diff）。
- `cargo test --workspace --test evidence_index_format`：5 passed 1 failed＝唯一红 E-0264 开发列 119>100＝**HEAD 既存红归其域窗零代修**（V6 R492 同形先例）；升序遍历在 E-0264 中止未达 E-0328＝本窗另以独立 python 按同规则验 E-0328 行＝标题 42≤56／开发整格 32≤100 两段≤45／增补整格 142≤160 六段全≤50＝PASS。
- 全量未跑（多窗口令）。

## 七、未决项与沿留（R558 起·按需域窗）

①补间中态（1/2）完成站待核维持（Unchanged 门语义）；②补间体四体 raw MISSING（U-H3）站名沿留；③显示支三帧 +0x90=1/vt+0x68 偏移未列＝计数承载；④CinematicPanel [+0xac] 字段语义与 FUN_6f09ca50 写面未证（批 v ⑤承原样）；⑤glue cine_state.rs 头注④勘正候选段＝e0328 本日裁定节即正身（menu 域窗件零代修）；⑥journal 站级差＝显示支 [+0x41c]/[+0x424] 两站与隐藏支 [+0x3ac]/[+0x3a8] 辅助体站未录（初版偏移承载范围·按需补录）。

## 八、工作件（不入仓）

.local/battle-cinegatepol-w-r556/＝verify_polarity.py／seq_6f356480.txt／test_targeted.log／build_accounts.py／blob_*.md 四件。
