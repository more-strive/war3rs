# 任务记录：P2 写码班线E 对局 HUD 动态面消费刀（2026-11-17）

写码窗（纯消费零新 job）。基=共享树（他窗在途：`.zcode/plans/ev-p2-melee71-20261117.md` 任务记录、`crates/war3/src/script_runtime/compiler.rs`——不碰不代提交）。

## 目标（任务书三交付面）

1. **①DialogBackdrop/ControlBackdrop 写方落码**（0 quad 断言面改写——两案归因前车在档）；
2. **②资源显示链**（R1-F〔=E-0255，P2 取证班线F 产物〕资源面→HUD 帧文本，与资源域对接）；
3. **③Ending/结果码投影接线**。

## 证据 ID（查库先行，全部在库零新投）

- **E-0255**（`docs/evidence/e0255.md`，取证窗 ev-p2-huddyn 72de34d6）：
  - §1 面①：BACKDROP 施加体 0x6f0932b0 九域定谳（STRSET 六读 +0x134 背景/+0x140/14c/158/164/170 边缘五件；分支门 def+0x17c；运行背板 +0x1b8..+0x1d8 九域直写 + 脏标 +0x1d8=1）；CONTROL 绑定趟 FUN_6f080680 体级（六槽 STRSET +0x128/134/140/14c/158/164 → 存 +0x170/174/178/17c/180/184；型门 子型[0x2c]==7 前四/==0x12 第五；consumed 子+8=1）；四态切换真身链（CButtonFrame +0x1d4 旗标字/+0x1d8 粘滞域；置位 FUN_6f0be2d0 `[+0x1d4]|=param|[+0x1d8]`/清位 FUN_6f0bf2f0 `(~param&old)|[+0x1d8]`；vt+0xf0 槽60=FUN_6f0befd0→FUN_6f0be360 位测试+FUN_6f0be4f0→FUN_6f0566d0(0x40090068) 观察者查询+分发；四态预建 FUN_6f0be5a0 存控件 +0x1bc/1c0/1c4/1c8、vt+0xd0 隐藏）。
  - §2 面③：结果码=[本机槽 AGILE 域节点+0x78] 原值，值域 {0,1,2,3} 定谳（0=Continue/1=Restart/2=两者/3=仅 Quit）；FUN_6f1c3360 真形=48B 除数形（x∈{1,2}→10 否则→1，勘误 E-0231:32/E-0196/E-0177）；GetPlayerState 0x6f1e4080 体级（读侧 /10 与 E-0245 写侧 ×10 对称闭合；state 0=GAME_RESULT 原值读）；缓存站 FUN_6f3618f0→[CGameUI+0x3bc]+0x230；写方收窄=FUN_6f039900+JASS SetPlayerState(p,0,v) 已证写方；gold 读数站尾段 FUN_6f3ac2c0（结果非零∧观察本 cover→游戏结束 UI 入口）。
  - §3 面②：CResourceBar 全链（ctor 0x6f383c30+EventHandler；四 CResourceCover 零 FDF 帧名全代码建帧 FUN_6f0c8ef0(0x6f993f28,0) 存 +0x134/138/13c/140；gold 读数站 FUN_6f3b0e00 asm 链=结果码门→非零改读观察槽 [+0x150]→/10→Ordinal_578 格式化→FUN_6f0c1020 cover 文本站；lumber 站 FUN_6f3b1560 同构；0x8026b..0x80270 六观察者键族+六域绑定 state 索引 (0,1,3,4,2,2)；FUN_6f354fc0 脏标站）；§4 槽55 对照=HUD 数值面静态绑定锚零（数据流入=观察者+拉取 tick 双通道）。
- **E-0209**（含消费注记五/六/七）：BACKDROP/CONTROL 施加表（CONTROL=0x6f092c50/BACKDROP=0x6f0932b0/DIALOG=0x6f094510）；CONTROL 预建带 asm（CControl.cpp:0x343/34c/355/35e 四态 Ordinal_401(0x1dc) 建 CBackdropFrame→FUN_6f0a4700→bd750 填满控件→vt+0xd0 隐藏→存 +0x1bc/1c0/1c4/1c8）；机制①②③ 已落码位=apply_dialog_backdrop_mechanism；沿留①（FUN_6f080680）被 E-0255 §1 收口=本刀消费。
- **E-0165**（DialogBackdrop 机制定谳）+ **E-0193**（发射集/ctor 直建四帧/动态层契约）+ **E-0177**（GOM/GRD 变体极性）——既有消费面（game_hud.rs 层 4/4b 已落），本刀只引用。
- **E-0245**（SetPlayerState 写链 {0xf,0x10}×10——读侧对称闭合的写侧）+ **script_runtime/tick_exec.rs `player_states` 值表**（E-0245 增补落码位=W1-B 资源域对接点；`player_state(slot,state)` 读面既有）。
- 语料：EscMenuButtonTemplate 五绑定（hudbd-corpus.txt：ControlBackdrop/Pushed/Disabled/DisabledPushedBackdrop 四 BACKDROP 子+ControlMouseOverHighlight→HIGHLIGHT 型 EscMenuButtonMouseOverHighlightTemplate）；GameResultDialog.fdf 三 GLUETEXTBUTTON INHERITS WITHCHILDREN EscMenuButtonTemplate（e0177 §8）。

## 实现范围（落码面）

- 新 `game_hud/backdrop.rs`（交付①）：CONTROL 绑定趟模型（六槽 STRSET 偏移族/型门 7·0x12/consumed/语料五名对合〔HIGHLIGHT↔0x12=语料对合标注，槽六名沿留⑥〕）+ 四态切换写方模型（旗标字+粘滞域+置/清位原语 asm 形+变化→0x40090068 观察者分发事件记录）+ BACKDROP 施加体运行域写表常量+脏标。**显式不猜**：旗标位→面帧映射（E-0255 未逐位）、vt+0xf0 内 FUN_6f09cca0(0,0,0) 臂（体未投=不透明步登记）。
- 新 `game_hud/resources.rs`（交付②③）：`divisor_shape`（FUN_6f1c3360 48B 除数形）+ `player_state_read`（读侧 /10×2 闭包，与写侧 ×10 对称闭合）+ `resource_readout`（gold/lumber 读数站模型：结果码门→非零改读观察槽→/10→文本值面；格式串 DAT_6f964e34 内容未提取=只产数值不产格式化文案）+ `game_result_code`（state 0 原值读通道）+ 读数面错误态结构化。
- `game_hud.rs` 接线：两子模块注册；`HudRuntime::apply_result_code`（结果码投影：值域 {0,1,2,3} 门〔E-0255 §2 定谳升级 E-0177 未决③标签〕→缓存站模型→GOM 变体链 apply_result_variant）；`FirstFrameStats.result_code_cache` 读面。
- `game_hud/data.rs`：RESOURCE_BAR_PENDING 改写（值源已证=E-0255 §3；余洞=cover[2]/[3] 体/FUN_6f0c1020 体与格式串/0x8026x 注册侧体/ECX 桥三处）+ 模块文档同步。

## 验收输入/预期

- `./war3rs.ps1 test` 全绿（白名单既有红除外——验证前先 grep 对照）。
- 回归钉：game_hud_e0209 8/8、game_hud/tests.rs 8/8、game_hud_world_e0209 3/3。
- 新增动态断言（`tests/hud_backdrop_e0255.rs`，quad 计数>0 结构性证明非截图）：
  1. GRD 三按钮 CONTROL 绑定趟普查：五绑定名×3、面帧 BACKDROP 型门四槽 consumed、第五槽 HIGHLIGHT↔0x12 语料对合、槽六空（沿留⑥）；
  2. **结构性 quad 证明**：按钮面帧（预建承载模型=几何恒取控件宿主矩形，bd750 填满控件）以控件矩形为走查宿主 → **9 quads**（1 平铺背景+8 九宫片）dst 钉值（insets 0.005×800=4；BackgroundSize 0.256×800=204.8）；
  3. in-situ 零贡献归因改写（game_hud_e0209 ending 测断言面）：按钮面 in-situ 零贡献=按钮布局链哨兵失败（GLUETEXTBUTTON SetPoint 依赖 GameResultText→文本帧布局因子缺→SlotQuadEval 哨兵）+consumed 语义（面帧=预建承载非独立布局帧）——非「机制未取证」。
  4. 资源链/结果码投影模型测（零语料）：读侧 /10 对称闭合 roundtrip、观察槽切换、game_over_armed 判据、apply_result_code 值域门/缓存/变体链。

## 坑备忘（前车在档）

- 0 quad 归因两例：E-0209 首帧窗（SIMPLEFRAME 树零 Backdrop 面钉断言）+E-0193 动态班（DialogBackdrop 0x153=t20）——本刀第三案=CONTROL 按钮面 in-situ 布局哨兵（探针实证在案）。
- game_hud ×3 挂=纯 HEAD 同挂白名单对照法（全量跑先 grep 既有红基线）。
- 共享 index 纪律：提交走 `python -I scripts/window_stage.py commit`；他窗在途文件（melee71 任务记录/compiler.rs）不碰。

## 验证结果（收口）

- **冻结树全量定谳**：`cargo test --workspace`（=war3rs.ps1 test 同命令）于冻结 worktree（HEAD 9386cf43+本刀七文件，testdata Junction 建链）＝**234 套件 test result: ok、零 FAILED、零编译错、exit 0**。共享树直跑被他窗在途半成品挡编译（render_terrain_texture_e0252 调 `AssetFlow::read_archive` 未落库=terrain 窗域；camview 族两测=相机窗域）——均非本刀，按 COLLABORATION 冻结树单变量口径出证。
- 本刀套件（共享树跑）：hud_backdrop_e0255 **5/5**、模块 game_hud **16/16**（tests.rs 8+backdrop 2+resources 6）、game_hud_e0209 **8/8**（ending 断言面改写后）、game_hud_world_e0209 **3/3**、邻接 hud_slot3_events_e0209 5/5+slot3_events_e0209 13/13+game_host_chain_e0212_e0209 5/5+hudframes_cgameui_e0193 3/3。
- rustfmt：本刀八文件 `rustfmt --edition 2021` 已过。
- 消费中发现并当场勘误：读侧闭包第二段除数首版误写 `divisor_shape(state-0xf)`（0 回绕臂吞掉第二段→测试红暴露）——按摘要伪码逐段勘正为 `divisor_shape(state-0xe)`（asm 形 `1<param_2-0xf` 置换取 x=state−0xe）。

## 沿留（本刀不闭合）

- 旗标字各位→四态背板面帧映射（E-0255 §1 机制链已证、位义未逐位）——四态切换的运行期驱动面（鼠标/使能态写侧）归 hitwalk/E-0244 域后续刀。
- vt+0xf0 内 FUN_6f09cca0(0,0,0) 臂（体未投=不透明步登记）。
- CONTROL 槽六绑定名（沿留⑥ 残段：语料五名入槽 1..5 后无名可对）。
- cover[2]/[3] 刷新体、FUN_6f0c1020 体与格式串 DAT_6f964e34 内容、0x8026x 注册侧体（E-0255 沿留③④⑦ 保持）。
- 资源值源接线为显式 `StateReader` 读面——与 script_runtime 值表的运行期直连（live 值流）归运行期编排窗。
