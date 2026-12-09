# FHDRV-W3 对局线纯消费写码窗：C-EV5-1..6 六件全量消费（E-0313 增补（FHDRV-EV5）·对局台账 R204 预认）

- **日期**：2026-12-09；**窗口类型**：纯消费写码窗（零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉/OCR 推断）。
- **目标**：消费 `docs/evidence/e0313.md` 增补节「FHDRV-EV5·A–J 十节」（FHDRV-EV4 取证窗，提交 `cbb4fc3f`）交付的落码契约 **C-EV5-1..C-EV5-6 六件全量**（以档内契约定义为准逐条落码），升级而非重造——产品现承载（world_entry/frame 链、cgameui_present 门内直入＝R185 已落面）沿守。
- **证据锚（查库先行、命中即引零重复取证）**：
  - `docs/evidence/e0313.md` 增补（FHDRV-EV5，R203）A–J 十节（契约定义 H 节）；
  - `evidence/summaries/e0313k-fhdrv-ev4-static.txt`（40/40 自检，80,519 B，双跑同哈希 `131000aa0792beee513bd8fe509483f37dc90cdc5016ea4815bf00a95476beeb`；§1 写方链定谳／§2 负分数消费者／§3c FUN_6f78a2d0 全体／§3d 帧数据块写方／§4 槽 46/47/48 体／§5 施加体／§6 根派发站归属）；
  - `evidence/parsers/probe_e0313k_fhdrv_ev4_static.py`（探针本体）；
  - 查库复用（命中即引零重复取证）：E-0313 增补（FXENV-EV2）§F（施加体调用字节窗 `movss [esp],xmm1`＝p1＝[wf+0x23c] 派生）、增补（FHDRV-EV3）§H（FUN_6f190170(arg=p1)＝dt 非负分数）、增补（INPUT-FHDRV-EV2）（C-EV2-1..5 帧宿主面——本窗承载基）、E-0231 事实G（IdleUi 引擎模型）、worldclock（0x40090092/93/94 三键）；产品基面＝INPUT-FHDRV-W（R201，`c446ca2f`）三子模块＋FHDRV-W（R161）walk 模型＋FXHOST-W（R127）臂体。
- **目标二进制核对**：War3.exe `487622df…5e0f2`、Game.dll `e04d1716…0c3a`（testdata\WarcraftIIIFrozenThrone\，开工 sha256sum 实测与档头一致）。
- **文件面**：`crates/war3/src/world_entry/**` 触及件（任务书示 `world_runtime/world_entry/**` 前缀为笔误——实际模块根 `crates/war3/src/world_entry.rs`＋`world_entry/` 子模块目录，INPUT-FHDRV-W R201 同面）＋套件 `crates/war3/tests/world_entry_fxhost_e0231_e0313.rs`＋`docs/evidence/e0313.md` 消费注记（直列追加）。`game_input/**` 零触碰（纯核单一源全部引既有件——C-EV5-3 对拍走套件只读引 `game_input::mouse_event::scale_os_to_ui` 公开面）。
- **号位**：开工 HEAD=`cbb4fc3f`（台账末节 R203＝FHDRV-W2），预认 **R204**；班中他窗连落三笔（d19977f6/f98a1340/b36d780e），提交前重读当前 HEAD=`b36d780e` 台账末节仍 R203＝号位成立（先落保号/后到让号）。班中事件如实登记：f98a1340 提交操作把 e0313.md 工作树重写为 CRLF 检出形，本窗未提交的注记十三追加被清＝blob 通道兜底重建（零他窗字节卷入）；台账工作树 stale 盘面 M＝用户裁决保持件（d19977f6 勘记），提交 blob 不含。

## 证据契约（写行为代码前落定；验收输入/预期）

### C-EV5-1（②写方链→帧宿主 dtime 链式承载）
- **引擎面（EV5 §A＋摘要 §1）**：泵 FUN_6f30ff00 门开（[env+0x278]≥4）发 AsyncIdleTick(0x40090094)（载荷=墙钟 delta）→事件系统→handler FUN_6f34d3d0（唯一 deposit 通道；E8 callers=0 纯事件回调）→FUN_6f3617d0(wf,dt)：`[wf+0x23c]+=dt`（存入站 0x6f3617f5）／`[wf+0x384]+=dt`／`comiss [0x6f95fe7c]=3.0f` 溢出臂→FUN_6f36ffb0(word[[0x6fbe4238]+0x28])＋`[wf+0x384]=0`（0x6f361816）；姊妹 FUN_6f361830（28 B）＝`[wf+0x238]+=dt`（0x6f361840）←IdleTick handler FUN_6f34d440；注册/注销 FUN_6f355190/FUN_6f30f9a0 三连装（GameTick 0x40090092→FUN_6f34d430／IdleTick 0x40090093→FUN_6f34d440／AsyncIdleTick 0x40090094→FUN_6f34d3d0）。
- **产品承载现状**：deposit 侧已在 `tick_consumers::IdleUi::on_async_idle/on_idle_tick`（tick_runtime dispatch_event 门=cgameui_present；E-0231 事实G 模型——EV5 §A 字节级对合确认，零改动）；**缺口＝帧宿主 dtime 显式输入**（`FrameWalkBlock.dt_p1` 走查块显式值、[wf+0x23c] 沿现有入口不清＝U-FH-4 开洞面，套件面一/面四在档断言）。
- **落码**：帧宿主帧头取出清零接线（0x6f3684af `movss xmm1,[esi+0x23c]` 取出→dt23c／0x6f3684ce `mov dword [esi+0x23c],0` 清零）——随根槽 11 派发走（帧宿主体=槽 11 体；派发不发生帧不清零，与 [+0x238] 帧尾清零随臂走同族口径）；施加体 p1＝dt23c（EV2 §F 字节窗 `movss [esp],xmm1`——**非槽 11 p1**（param_1[0]，FUN_6f09be30 写站 0x6f09be4a 显式输入沿守））；`FrameHostFrameData.traversal_p1` 值源改链式 dt23c。
- **验收输入/预期**（套件）：
  1. 帧（ts 增量>0、consumer_gates 开、缺省约定旗域）后：`hud_face().idle.async_secs_23c==0.0`（帧头取出清零）且 `frame_walk_state().frame_host.traversal_p1`＝本帧 AsyncIdleTick 载荷合计（30ms→`30*PAYLOAD_SCALE` 位型）且 **≠** 显式 `block.dt_p1`（设 0.111 区分）；
  2. 门关帧（root.flags &3≠0 或 &4/&8 不全）后：`async_secs_23c` **保留**（帧宿主体不达＝不清零，跨帧累加位型=逐帧载荷和）；
  3. deposit 溢出臂：累计 >3.0f → `hud_face().idle.three_sec_callbacks` +1 且 `period_accum_384` 归零（tick_consumers 既有模型面在本套件链路验收）；
  4. 摘要 §1 机械锚（面十九 anchors）：0x6f3684af/0x6f3684ce/0x6f3617f5/0x6f3617ee/FUN_6f361830 站行在档逐字。

### C-EV5-2（③消费语义＝负分数死参修面）
- **引擎面（EV5 §B）**：FUN_6f0a27a0（[+0x108] 门）→FUN_6f190000 渲染变换体（居中矩形×0.5f 中点＋±500 z 盒＋恒等行＋基 A 偏移平移＋FUN_6f0e3970 锚）；负分数栈参 [ebp+8] 全体零访问＝**读入即弃（死参）**；邻域读者 0x6f094a00/0x6f094be0 分数真传（深体沿留）；施加+消费组合壳 FUN_6f0a83c0＝施加体门开才消费。
- **落码**：`FrameHostFrameData.fraction_13c` 档面升级（死参定谳注记＝渲染变换承载、负分数零算术参与）；traversal_p1 维持 p1=dt23c（并入 C-EV5-1 落码）；产品不建消费臂（无 FUN_6f0a83c0 臂域）——门序注记登记。
- **验收**：既有 traversal 承载零新增行为（面十七改造后断言 traversal_p1=dt23c）；档面注记在 e0313.md 消费注记与代码档头双登记。

### C-EV5-3（④常数理据升级＋FUN_6f78a2d0 形对拍）
- **引擎面（EV5 §C＋摘要 §3c）**：[0x6f97b498]=0.6f／[0x6f97b49c]=0.8f（.rdata 字面量·邻域浮点常数表）；FUN_6f78a2d0 全体 49 B＝零指针双门＋`out_x=os_x×0.8f`/`out_y=os_y×0.6f`＋ret 8；与 FUN_6f78a1d0 互逆对·比值 4:3；E8 callers 恰 14（CMouseEvent ctor 族源 [os_pkt+0x14/0x18]＋0x6f17f 输入域六站）。
- **落码**：`VIEWPORT_RECT_X_DIVISOR/Y_DIVISOR` 注释升级（「纯钉值换算」→「UI↔os/设备空间固定逐轴互逆常数，.rdata [0x6f97b498/9c] 字面量·EV5 §C」）；套件对拍 `game_input::mouse_event::scale_os_to_ui`（既有建模）对 §3c 常数位型（1.0×0.8f=0x3f4ccccd 位型／1.0×0.6f=0x3f19999a 位型）＋零指针双门＝ABI 面（Rust 元组签名无 null-out 概念，行为等价）注记。`game_input/**` 零触碰。
- **验收**：套件对拍断言双常数位型；viewing 常数注释升级在档。

### C-EV5-4（⑤转录→FrameWalkNode 三显式输入语义升级）
- **引擎面（EV5 §D＋摘要 §4）**：slot46 FUN_6f0a20f0 三支全形（bit3 清＋bit0 置→直通委托内嵌布局对象 vt slot4＋旗域 bit2(0x4) 有效性写；bit3 置→子查询∪rectB 四分量 max 合并＋rectA (y0,x0) 偏移尾）；slot47 FUN_6f0a1f80（bit3 清支旗域 bit3(0x8) 有效性写；bit3 置支＝尺寸形转换 (0,0,w,h)＋`xorps [0x6f95a590]=00000080×4` 取负＋or bit3 置位）；slot48/slot30 空桩复钉；flip_bit_c=[+0xc] bit3（同控 46/47 行为支与走查翻转支）。
- **落码**：`FrameWalkNode.boundary_rect/inner_rect/flip_bit_c` 档面语义升级（显式输入承载不变——callee 行为以档面转录表达）；走查体矩形 B 支注释升级（slot47 出参=尺寸形）；`WALK_FLAG_GATE_A/GATE_B`（0x4/0x8）注记补 46/47 有效性写同位面（旗域常量面不扩——产品无有效性写臂域）。
- **验收**：档面注记；既有显式输入套件面（八~十七）零行为变化全绿。

### C-EV5-5（⑥析构通道带界负结论注记）
- **引擎面（EV5 §E）**：FUN_6f0a2300 全体 185 B 零析构触点（五通道负结论带界：FUN_6f361130/FUN_6f3602f0/CGameUI 析构核/slot1 dtor/全 .text `call [reg+4]` 回窗）；E8 callers 恰 16＝**共享施加体非帧宿主私体**（帧宿主站 0x6f368577＝其一、施加+消费壳 0x6f0a83e1＝另一）；this=wf 勘误落定。
- **落码**：frame_walk.rs ④未决勘误登记升级（「调用场景未闭合，只登记不接臂」→「带界负结论＝显式静态触发站零」）；`FrameHostFrameData` 档头「帧宿主 FUN_6f0a2300 尾段落账」补共享施加体形注记（产品建模其尾段落账面，施加体本体共享）。
- **验收**：注记双登记；零臂域变化。

### C-EV5-6（①归属→walk 入口注记升级）
- **引擎面（EV5 §F）**：注册/驱动链全闭合 FUN_6f09a430（总装，E8 caller=0x6f02840e∈glue 初始化带）→push 0x6f09be30→FUN_6f1759d0 CILayer 层插入→FUN_6f09be30 帧率刷新回调（帧率门＋根派发站 0x6f09bf29 call [eax+0x24] slot9 eax=[0x6fbb9d88]＋hit-test 分发 0x6f09bf3b）；根实例=become-root 全局 [0x6fbb9d88]（写站恰 2·setter FUN_6f09c9f0·slot6 包装挂接必经虚派发）；wf 可为根字节面（slot6/28/29）；挂接站三候选体 `call [reg+0x18]` 零站＝静态未定位带界沿留（两模型账面）。
- **落码**：frame_walk.rs 模块头 ④未决「根宿主安装」条目升级（注册链/根实例语义/挂接站沿留两模型账面）；drive.rs 帧宿主走查派发注释同步（cgameui_present 门内直入＝EV6 §D.1 先例维持＋FHDRV-EV5 §F 归属定谳）。
- **验收**：注记在档；零行为变化。

## 未决项（沿留登记，本窗零取证）
- FUN_6f36ffb0 溢出臂深体（EV5 §I.1）；0x6f094a00/0x6f094be0 下游 FUN_6f0bb1e0/0x6f0c2f90 深体与容器身份。
- FUN_6f0a83c0 表基身份与其余 15 施加体 caller 逐站定性；FUN_6f0a8930/8da0/8e90 消费尾链（EV5 §I.2）。
- become-root 挂接站（slot6 虚派发静态未定位＝两模型账面）与 LAYERNODE↔walk 子链桥接体；HLAYER 层运行体（EV5 §I.3）。
- 设备 vt+0x48 slot18 体；os_pkt 坐标上游定义（INPUT-FHDRV-EV2 §H.3 维持，EV5 §I.4）。
- FUN_6f3602f0 析构核 921 B 体级转录；析构链运行期触发（EV5 §I.5）。
- ②扫描界：lea 间接派生指针寻址未扫（EV5 §I.6）。
- 产品未建模面（沿留登记）：[wf+0x390] AsyncIdle 累计钟（帧头 0x6f3684d8 +=dt23c）、[wf+0x380]/[+0x388] 帧宿主侧 3 秒门域（⑥站·EV4 E 未接线登记维持）、⑤⑫⑳㉒ 站 dt23c 站参、os_pkt 上游（C-EV5-1 落码面之外的 dt23c 消费域）。

## 实现范围
- **C-EV5-1（行为面，唯一行为改动）**：`frame_walk.rs`＝`WalkCtx` 增 `idle_ui: &mut tick_consumers::IdleUi` 域；`FrameWalkState::run` 签名扩（idle_ui＋臂闭包第二参 idle_dt）；`walk_tree` 根槽 11 派发站内＝帧头取出清零（`std::mem::take(async_secs_23c)`→dt23c，0x6f3684af/0x6f3684ce）→traversal_p1＝dt23c→臂体中段读 [+0x238]（读数＝派发时刻同值承载）→臂体后帧尾清零（0x6f368a51）——读/清/取三站全部随派发走（门关帧累加器保留）；`drive.rs`＝臂闭包改 `(Slot11Params, f32)` 签名（去 ticks 捕获），`frame_walk.run(&mut ticks.consumers.idle_ui, &mut arm)`，注释升级（U-FH-4 闭＝FHDRV-EV5 §A 写方链闭合；[+0x390] 累计钟与显式时间槽沿留登记）。deposit 侧 tick_consumers 零改动（既有模型面字节级对合）。
- **C-EV5-2/3/4/5/6（档面注记）**：`world_entry.rs`＝FrameWalkNode 三显式输入档面升级（boundary_rect 合成形／inner_rect 尺寸形／flip_bit_c 同控）、WALK_FLAG_GATE_A/B 有效性写同位注记、FrameWalkBlock p1/p2 写方定谳补钉（FUN_6f09be30 层回调站 0x6f09be4a/0x6f09be5a）＋dt_p1「施加体 p1 与此分立」注记、FrameHostFrameData 死参修面＋traversal_p1 链式承载档面＋共享施加体形、VIEWPORT_RECT_X/Y_DIVISOR 互逆常数理据升级、FrameWalkState 根派发归属注记；`frame_walk.rs` 模块头 ②③④ 三节升级（FHDRV-EV5 锚＋死参＋常数理据＋槽 46/47 语义＋析构带界负结论＋根派发注册链/根实例/挂接站两模型账面）、取值链与矩形 B 支注释升级、调用语境重锚节更新。
- **套件**（`world_entry_fxhost_e0231_e0313.rs`）：档头注释升级（面十八~廿一＋链式承载叙事）；EV5_SUMMARY_SHA 身份钉；面一/面四随链闭翻面（面四改名 `no_script_lane_clears_both_accumulators_chain_borne`）；面十七 traversal_p1 改 dt23c 断言＋非槽 11 p1 反断言；新增面十八（逐帧取走不重不漏 0.03→0.06）/面十九（门关帧保留 0.06＋恢复派发追溯取走 0.09）/面二十（deposit 3 秒溢出臂 callbacks==2＋复位）/面廿一（e0313k 机械锚 15 行＋scale_os_to_ui 常数位型对拍）；`entry_cmdqueue_e0231.rs` hud_face 断言随链闭翻面（async>0→==0 位型＋链闭注释）。

## 验证结果
（聚焦口径；全量未跑〔多窗口令 2026-12-05〕）
- `cargo test --workspace --test world_entry_fxhost_e0231_e0313`＝**27/27 EXIT=0**（首跑全绿：23 既有＋面十八/十九/二十/廿一 4 新增；二跑〔rustfmt＋CRLF 恢复后〕27/27 复绿，日志 `.local/fhdrv-w3/test_fxhost.log`/`test_fxhost2.log`）。
- 同域回归 7 套件全绿 EXIT=0（`.local/fhdrv-w3/test_samedomain.log`）：`world_entry_e0231` 10/10＋`world_entry_script_e0231` 8/8＋`battle_fx_env_e0313d` 12/12＋`battle_fx_env_e0313b` 8/8＋`frame_driver_e0231` 9/9＋`battle_input_fhdrv_e0313` 4/4＋`entry_cmdqueue_e0231` 5/5（后件为链闭翻面后实跑）。
- `cargo check -p war3 --all-targets` EXIT=0（触及件零新警告；既有警告全在他窗/历史文件）。
- `cargo test --workspace --test evidence_index_format`＝**5/5 EXIT=0**（改后 EVIDENCE.md 实跑，`.local/fhdrv-w3/test_idxfmt.log`）。
- rustfmt：触及四件单文件 `--edition 2021` 格式化＋lib 三件 `--check` 零差；world_entry.rs/fxhost 套件/entry_cmdqueue（CRLF 检出形）rustfmt 后按行尾守卫配方恢复 CRLF（CR==LF 计数复核）。
- 共享档机械核验：EVIDENCE.md 去本窗 token 后逐字节==HEAD（CR 394/394 守恒）；TRACKS.md 去本窗 token 后逐字节==HEAD（CR 262/262 守恒）；e0313.md/台账提交 blob＝HEAD 字节＋本窗纯 LF 增量（blob 文件 CR==0；两档工作树他窗在途残件零卷入）。
- 未跑：全量门（多窗口令）；tick_runtime_e0231/selection_circle_e0264 等 idle 读站面为 TickRuntime 级/名撞面零触及零回归需求。
