# HUD 动态班台账 2026-11-14（game_hud 会话驱动动态 HUD）

任务书（用户直派，持续循环）：把 game_hud 从结构级首帧推进到会话驱动的动态 HUD——查库五 E-ID（E-0209/0216/0224/0193/0165）→核对三源文件接口→选已有证据支持的动态字段→证据契约→快照→帧属性更新→结构级+DrawList 测试→提交→下一字段。范围=game_hud.rs/hudframes.rs/render/frameui.rs+测试；禁固定数字冒充运行期数据/禁改 menu_preview/禁把「能生成 DrawList」写成「HUD 已还原」。

## 刀 1：结果状态（Ending→GameResultDialog 显隐+动态发射）

- **目标**：动态层第一字段=结果状态。快照 `phase==Phase::Ending` ⇒ GameResultDialog 显示位+发射集动态成员。
- **证据 ID（纯消费零新取证）**：E-0177 G1/G2（触发链 one-shot FUN_6f1c2a90→FUN_6f34f2c0 惰 getter→GOM ctor=GameResultDialog 帧唯一按名创建点→FUN_6f356ac0(GOM,1)→slot9 onActivate→FUN_6f391970(1)→帧 vt+0xd4 显示；slot10→(0)→vt+0xd0 隐藏；极性定谳 vt+0xd4=显/0xd0=隐=glue::gameover::frame_vt 单一源；slot55 居中锚 FUN_6f0bd8a0(4,this+0xb4,4,0,0.108f,1)）+E-0193 增补节三事实H（+0x22c=GOM 惰性 holder 重定性）+增补节四（FUN_6f3b3060 结果屏双帧显隐编排互证）+E-0222③（bd8a0 y 原样写入零符号变换）+E-0165（39 注册表〔GRD=[8]〕+DialogBackdrop 属性同名绑定先例）+E-0209⑤（39 名↔FDF 映射）+game_session hud_snapshot 契约。**暂停状态不消费**：E-0213 面②宿主=命令发射+媒体停+旗写，暂停→HUD 帧属性无直证链——不猜（显式注记）。
- **资源/REA 依赖**：零新 job；语料 testdata/WarcraftIIIFrozenThrone+DotA v6.83d.w3x。
- **证据契约（四件，落 game_hud 模块文档层 4+hudframes ENDING_EMISSION 表）**：输入状态=phase==Ending；更新时机=对齐原版 one-shot 按当前快照相位求值（幂等）；目标帧/属性=GameResultDialog 帧 flags_c 位0（vt+0xd0=置位/vt+0xd4=清位，只动位0）；DrawList 预期=发射集 +1 成员、**内容零差**（0 quads 归因见下）。
- **实现范围**：hudframes.rs +ENDING_EMISSION 契约表（~35 行含文档）；game_hud.rs——模块文档层 4+未决①②改写+新未决⑨+apply_snapshot/update/result_dialog_visible/apply_result_visibility+bind 期初值+first_frame 动态发射段+FirstFrameStats.result_dialog_visible+summary_line；tests/game_hud_e0209.rs +新测 ending_result_dialog_dynamic_emission+模块测 ending_emission_contract_interlocks。
- **消费期结构发现（0 quads 归因）**：GameResultDialog.fdf 实测（倾印 War3Patch 生效档 2055B）——顶层 DIALOG 仅 Width/Height 无 SetPoint（root 位置=slot55 居中锚运行期写入）；树内纹理面全零 FDF 布局输入：GameResultBackdrop 尺寸=DialogBackdrop 属性（framedef 0x153=t20 串属性）运行期机制；按钮族 Backdrop=EscMenuButtonTemplate 空体（ControlBackdrop 机制）。⇒ Ending 发射后 DrawList 内容零差（quads 14 不变），动态面承载=发射成员表+帧显示位；测试逐纹理节点钉零布局输入（沿 ConsoleUI 0-quad 先例）。
- **未决项**：①按钮级变体（结果码 0..3）需快照结果码字段（E-0177 未决③ 同源阻塞）=game_hud 模块未决⑨；②DialogBackdrop/ControlBackdrop 尺寸写方未证（0 quads 归因主体，解锁即出纹理 quad）；③slot55 居中锚注入面（参数已定谳但无可观测差，不实现死码）。
- **验证**：冻结 worktree（HEAD fc372395+本刀三文件+testdata Junction+隔离 CARGO_TARGET_DIR；共享树他窗 game_input.rs 在途损坏中间态不入场——该窗文件零触碰）；game_hud_e0209 **7/7**+lib game_hud **4/4**+回归 hudframes_e0209 13/13·hudframes_slot3_runtime 15/15·hudframes_cgameui 3/3·game_hud_render 1·evidence_index_format 5/5（EVIDENCE 行增补段 55→33 字超限自纠后过）；rustfmt 三叶 clean；全量 `cargo test --workspace --no-fail-fast`＝**1287 过 / 4 挂**（render_e0135×3=wgpu request_adapter 环境白名单+baseline_corpus_audit×1=语料态漂移，两族前班在档环境挂与本刀零交集；原始日志 D:\Temp\hud-dyn-full.log）；共享树复验 cargo check --all-targets=零错 12 告警=基线族零新增（他窗修复 game_input.rs 后）。本机无 pwsh，war3rs.ps1 test 体=workspace 等价执行。
- **提交哈希**：b1bd7ec1（代码+登记八文件；本行为收刀后独立小笔回填，防 amend 哈希自引用）。
