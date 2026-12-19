# BATTLE-CTRLGROUP-W2 任务记录（battle 台账 R580·2026-12-20）

## 目标

tr-battle 可写刀⑦「控制组键派发表模型＋控制组写入契约常量」消费落码（battle 台账 R580）。接替死窗 sess_4ec2c1dd（BATTLE-CTRLGROUP-W·2026-12-20 02:20 本机因额度上限停跑·无落库提交）：其留盘件按死窗留盘件消化——先读通、逐项对证据复核，对的保留、错的改、缺的补。

## 证据 ID 与资源依赖

- E-0328 增补五十三（docs/evidence/e0328.md）定谳①／①-b／①-d／①-e＝可写刀⑦范围承载。
- 探针 evidence/parsers/probe_e0328_cinegate_ev41.py（E1i/E1m/E1l 钉值·sha256 5eca9e8c…a8b 86189B 纯 LF·动前实跑核）。
- 摘要 evidence/summaries/e0328-cinegate-ev41.txt（sha256 0438e568…d3 8156B 纯 LF·「E1 派发全表」行作验收向量源）。
- 伪码 dump evidence/parsers/_dump/e0260/0x6f376360.c（双击支两形机读·命中复位不依赖主单位门）。
- Game.dll sha256 e04d1716…0c3a（证据档登记值·本刀零取证零二进制读动）。
- 零新 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 unicorn/执行台。

## 开工对账

- fetch HEAD==origin/main==af129cd4d（调度基点一致）＝台账 HEAD 末节 R578。
- 前身窗 sess_4ec2c1dd ListSessions 在列（status unknown·updatedAt 02:19 本地）＝ReadSession summary/messages 全量复读：死前已定位落位（game_input/ctrlgroup.rs）、模块编译零警告、套件断言修正完、未跑定向套件即死；其消息中自述取号 R579 未落库。防复活撞车＝本窗开工期间零复活迹象（updatedAt 未前移）。
- **取号 R580**＝盘面台账末节现读 R579＝取证续棒窗 sess_058a24a0 在途稿（未落库·BATTLE-CINEGATE-EV7 续棒·增补五十四＋可写刀⑧挂出）；盘面现读顺延取 R580，与取证接替窗（消化 R579 稿）零撞号。
- 共享档盘面 M 四件（battle 台账/tr-battle/e0328/EVIDENCE）git diff 逐段判归属＝全取证续棒窗改动（R579 节/前沿行/增补五十四/E-0328 行尾 R579 token），本刀零交集——落库全部自 HEAD blob 构造，其盘面稿零触碰零卷入。
- 本刀文件面（前身窗留盘＋本窗修改）：M crates/war3/src/game_input.rs（mod 声明 ctrlgroup·前身窗写）＋?? crates/war3/src/game_input/ctrlgroup.rs（前身窗写·本窗改三处注释）＋?? crates/war3/tests/battle_ctrlgroup_e0328.rs（前身窗写·本窗改轮号/边界措辞/空转断言改真实对拍/伪码注释形态勘正）。
- 他窗在途零触碰：menu 系（replay_panel.rs/replay_panel//menu_replay_panel_e0273.rs/gameui.rs M/menu 台账）＝MENU-REPLAYPANEL-W2；ev42/ev40/sdbhost20 件与 .local_q2sub_ledger_tail.txt＝取证窗/Codex 面。

## 证据契约与复核（留盘件逐项对拍结论）

全部对拍通过，保留前身窗实现：

1. **跳表 12 项** JUMP_TABLE＝[0x6f37693f, 0x6f376410..0x6f376461, 0x6f3769b5]＝摘要「E1 派发全表」行逐项恒等。
2. **字节表 56 项** BYTE_TABLE＝{0, 11×45, 1..10}（k=2→0·k=3..0x2f→11·k=0x30..0x39→1..10）＝直方图 {0:1·1..10:各 1·11:45}。
3. **十臂组号** ARM_GROUPS=[9,0,1,2,3,4,5,6,7,8]＝0x30('0')→9·0x31('1')→0·…·0x39('9')→8。
4. **判定序** route_ctrl_key＝k>0x113→default／k∈{0x112,0x113}→键态支／k−2 无符号 >0x37→default（k∈{0,1} 下溢同落）／字节表→跳表→臂。全键域边界 0x2f/0x30/0x39/0x3a/0x112/0x113/k−2=0x37 上界与越界全覆盖。
5. **常量面**＝组号域 0xa（n≥0xa 退出）·每组上限 0xc·stride 0x14·快照区基 0x14＝(n×5+5)×4·写入区基 0xdc＝(n×5+0x37)×4·两区差 0xC8·双击阈值 0.5f＝[0x6f950d88] 位型 LE 0000003f·[this+0xc] 上次组号／[this+0x10] 上次时刻／命中复位 −1。
6. **双击两支**（伪码 dump 机读逐句）：命中条件 `iVar4==[this+0xc] ∧ local_28<[this+0x10]+0.5`；命中支仅 `[this+0xc]=0xffffffff`（复位语句在主单位双 if 门花括号外＝**复位不依赖主单位门**）；未命中支记组号＋时刻。与转录恒等。
7. **复用面**＝selection 域单一源（FN_GROUP_DEFINE_UI/FN_GROUP_RECALL_UI/GROUP_INDEX_MAX/FN_SELECTION_SNAPSHOT/GroupStore 全在档）＝CONVENTIONS「先查再写」命中。

本窗修正四笔：

- 套件头/模块头轮号 CTRLGROUP-W R579→CTRLGROUP-W2 R580（前身窗取号未落库）。
- e1i_dispatch_ins_and_anchors 空转 contains 块（PIN.join.contains 自洽恒真）→探针文件 sha256 门＋P["dispatch_ins"] 数组原文 token 真实对拍。
- double_click_field_offsets_match_evidence 注释伪码形态勘正：`*(int *)(in_ECX + 0xc) = 0xffffffff`→`*(undefined4 *)(in_ECX + 0xc) = 0xffffffff`（dump 原文形态）＋补「复位语句在主单位双 if 门花括号外」机读注记。
- 模块头边界节「沿留归 R579 起域窗」→「组唤回静态面已由 R579 取证增补五十四闭合·落码消费沿留归可写刀⑧域窗」（R579 已被取证轮消费·措辞对齐现盘面）。

## 实现范围

- crates/war3/src/game_input/ctrlgroup.rs（368 行·前身窗稿＋本窗三处注释修正＋rustfmt）：锚常量族（FN_CSELECT_EVENT_HANDLER/FN_GROUP_RECALL/FN_GROUP_WRITE/FN_GROUP_SNAPSHOT/JUMP_TABLE_ADDR/BYTE_TABLE_ADDR/KEY_STATE_ENTRY/DEFAULT_ARM/DEFAULT_TAIL/DOUBLE_CLICK_WINDOW_ADDR/DISPATCH_SITES/DISPATCH_MOVCVT_SITES）＋.text 数据岛静态表（JUMP_TABLE 12/BYTE_TABLE 56/ARM_GROUPS 10）＋route_ctrl_key 纯函数＋snapshot_slot/write_slot 槽址算术＋CtrlGroupDblClickState::note 双击账两支＋模块内测试 6 条。
- crates/war3/src/game_input.rs：mod 声明 ctrlgroup（按字母序插 cmd_dispatch 之后）。
- crates/war3/tests/battle_ctrlgroup_e0328.rs（387 行）：9 测试＝E1i 摘要身份钉＋派发全表行复读／表转录对拍（跳表 12＋字节表 56＋arms 10＋keymap 10 逐项）／派发站锚＋探针 dispatch_ins 原文对拍／全键域边界向量 14 点＋2 邻域／全域普查 [0,0x200)（键态 3·数字 10·default 其余）／写入契约常量面／槽址算术全表 n=0..9×2 区＋域外拒绝／双击账两支／双击字段偏移位型。
- 边界（未证不实现·沿留）：不接线事件管线／不实现选集容器（CUnitSet 循环＝selection GroupStore 承载·原体组链变更段未逐句）／键态段 S4·4×4 表热键回落支 S5·FUN_6f0576f0 参数业务名沿留（组唤回/总分派体静态面 R579 取证已闭·落码消费归可写刀⑧）／命中支相机跟随副作用（FUN_6f34dae0）沿留／CtrlGroupDblClickState 默认初值未在档＝零值承载注明沿留。

## 验证结果（实际输出）

- cargo check -p war3 --lib：EXIT 0·12.68s·1 警告（unused import super::UI_FACTORY_TABLE＠glue/gameui/replay_panel.rs:39＝MENU-REPLAYPANEL-W2 在途件·零触碰）；本刀触及件零警告。
- 定向套件 cargo test --workspace --test battle_ctrlgroup_e0328：**9 passed; 0 failed**（rustfmt 后复跑亦 9/0）。
- 同域回归七套（game_input_e0094_e0213／input_cmdqueue_e0174_e0210_e0219／dota_initial_selection_e0328／battle_event_payload_e0328／netcmd_e0210／unit_cmdexec_e0250／hud_selection_state_e0333）：**66 passed; 0 failed**（2+4+23+3+18+10+6）。首轮 game_input_e0094_e0213 17 failed＝TEMP 根直写 code 5 环境既有红（记忆配方）；TMP/TEMP 指项目子目录复跑全绿。中段 LNK1104 两轮＝TMP 反斜杠经 Git Bash 被吃成损坏相对路径（D:codeGameCode…）＝改正斜杠形消解；非 360/占用。
- rustfmt --edition 2021 三件 --write 后 --check CLEAN。
- evidence_index_format：落库后另跑（见台账节）。
- 全量未跑〔多窗口令〕。

## 未决项

1. CtrlGroupDblClickState 默认初值（CSelectMode ctor 段未取证）＝零值承载·业务初态沿留。
2. 组唤回契约常量与谓词面＝可写刀⑧（E-0328 增补五十四·R579 挂出·待写码）——本刀不自取。
3. 运行期接线（事件管线/选集容器写入循环/相机跟随副作用）＝沿留。
4. 取证续棒窗 R579 稿（盘面 M 四件）归取证接替窗落库——本刀台账/tr-battle blob 自 HEAD 构造后若其先落库，其 blob 构造基点将现读新 HEAD 自行对账（先落库保号纪律·本刀不代对）。

## 账目（本提交）

- crates/war3/src/game_input.rs（M·mod 声明）
- crates/war3/src/game_input/ctrlgroup.rs（新·前身窗稿＋本窗修正）
- crates/war3/tests/battle_ctrlgroup_e0328.rs（新·前身窗稿＋本窗修正）
- docs/evidence/e0328.md（消费注记·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）
- .zcode/plans/battle-parity-ledger.md（R580 节·同款）
- docs/tracks/tr-battle.md（前沿 R580 置顶＋可写刀⑦改已落码·BLOBFILE·动态锚第一条前沿行 1:1 前插）
- docs/EVIDENCE.md（E-0328 行第6格尾加 token·混合行尾档行级字节替换·该行 CRLF 终止保留·CR 总数 397 守恒）
- .zcode/plans/battle-ctrlgroup-w2-20261220.md（本记录·工作树形）

工作件留 .local/battle-ctrlgroup-w2-r580/（日志/tmp）不入仓。

---

# 续棒笔（R582·可写刀⑧「组唤回契约常量与谓词面」消费落码·2026-12-20）

## 目标

调度续棒令：本窗以写码窗身份续做 tr-battle 可写刀⑧（E-0328 增补五十四定谳①·R580 节沿留②点名移交）。

## 开工对账

- fetch HEAD==origin/main==126606e87（R580 后 menu R516/R517 两窗三笔叠顶·E-0273/E-0341 行与本窗 E-0328 行行级不相交）。
- 增补五十四节**未落库**（origin e0328 零节头·ev42 探针/摘要 ?? 件）＝BATTLE-CINEGATE-EV8 取证窗（sess_75c4b025·任务书 R581/顺延·死窗接替）在跑未落库；盘面稿增补五十四＋ev42 可读＝消费依据，落库消费注记如实登记承载在途态。
- 取号 **R582＝让号形**（origin 台账末节 R580 顺延应得 R581；盘面稿已占用 R581＝EV8 稿钉死其号——tr-battle ⑧段标注 battle R581＋台账稿 R581 节，本窗让号改取 R582，与取证接替窗零撞号）。
- ⑧行落库责任归本窗（调度令「tr-battle 可写刀⑧行归你、前沿行归它」）——EV8 未落库态下⑧段由本窗自盘面稿逐字转录带出（旧标注 battle R581→已落码 R582）；EV8 先落库态下只改标注（脚本双分支现读判定）。

## 证据契约与复核

- 增补五十四定谳①＝FUN_6f379b40 own-body 543 条 SEQ（真界 [0x6f379b40,0x6f37a14c) 1548B sha 4992b47e…·六段·E8 caller 恰 1＝0x6f3768a5）。
- ev42 探针 sha256 9dbe7988…9b80 66032B 纯 LF／摘要 6285b388…5403 7853B 纯 LF（动前实跑核·与增补五十四登记值一致）。
- 伪码 dump `_dump/e0260/0x6f379b40.c`（352 行）机读逐句——**三处以伪码为准的精化**：
  1. 主环门族＝**OR 组合**（未死 ∧ (byte[u+0x20]&1==0 ∨ f4 ∨ f5)）——证据正文只列谓词名未写组合极性；
  2. 模式字节 3 保持臂六重门＝**全清极性**（byte[+0x20]&1==0 ∧ byte[+0x5c]&0x10==0 ∧ byte[+0x60]&0x20==0 通过·与主环不同向）；
  3. 单收集数组两臂 append（f4==0 臂收 u 自身无查重／f4!=0 臂收 FUN_6f46ffc0() 子选择目标带查重）——正文「容器 A/容器 B」为双臂标签非双数组。
- selection.rs 既有承载（三门/预算/kind3/组号域）＝旧证据 e0262 形，增补五十四同式对合；新钉面＝站点谱/谓词序/保持臂/释放面。

## 实现范围

- crates/war3/src/game_input/ctrlgroup.rs 追加「(c) 组唤回契约常量与谓词面」段：ev42 gates 站点钉值 11 项＋tag/TD 串＋key_callers 六项＋f4/f5 位提取纯函数＋RecallScanPre/RecallScanGateReadings/RecallScanArm 主环逐元素判定（Skip/CollectSelf/CollectSubtarget/GateFail）＋KeepSingleGateReadings/keep_single_gate 六重门＋recall_wire_send_on_no_fail；模块头补⑧证据链节。
- 模块内 tests 追加 2 条（主环真值表＋保持臂极性逐字段翻转）。
- crates/war3/tests/battle_ctrlgroup_e0328.rs 追加 E2 段 3 条（ev42 身份钉＋摘要 E1 行 token 复读／gates 11 项＋key_callers 探针 JSON token＋伪码 dump token／预算指令 token＋域差一＋selection.recall 预算行为对合＋域外拒＋wire 条件）。

## 验证结果（实际输出）

- cargo check -p war3 --lib EXIT 0 零错误零警告（Checking war3 行在档）。
- 定向套件 battle_ctrlgroup_e0328：**12 passed; 0 failed**（E1 9＋E2 3；rustfmt 后复跑亦绿）。
- 同域回归七套：**66 passed; 0 failed**（2+4+23+3+18+10+6）。
- rustfmt 触及两件 --write 后 --check CLEAN。
- evidence_index_format：落库后另跑。
- 全量未跑〔多窗口令〕。

## 未决项

1. 增补五十四节与 ev42 探针/摘要落库归 EV8 窗（R581/顺延）——本窗消费注记登记承载在途态；套件读数自足（sha 门读盘面稿文件·与登记值一致）。
2. 台账/tr-battle 撞号（EV8 任务书 R581/顺延）＝落库前现读让号。
3. 沿留：FUN_6f373c00 快照核 2121B 未逐支／FUN_6f0576f0 业务名／q(0) 语义／wire 实参「组号+4」语义未证（站点钉值承载）／FUN_6f274c60 败臂体／FUN_6f46ffc0 子选择体／逐单位环三体（增补五十四沿留⑦⑧⑨）。


---

# 三棒笔（R583·R582 节沿留⑤「组唤回运行期接线」消费落码·2026-12-20·本棒到限）

## 目标

调度续棒令：本窗续做 R582 节沿留⑤＝组唤回运行期接线（事件管线/选集容器写入循环/相机跟随副作用 FUN_6f34dae0 消费面·R580 节沿留③点名域）。本棒到限（第 2 次）＝落库后调度改开新窗接替。

## 开工对账

- fetch HEAD==origin/main==ef6cc39eb（R582 后 menu R517 补录＋render R244 主刀/补录三笔叠顶）。
- 增补五十四节仍未落库（EV8 窗在途·R581 缺位维持）；盘面稿 ev42 可读＝套件读数自足不变。
- 盘面 M/D 归属核：D router_arms.rs＋?? router_arms/＝MENU-REPLAYPANEL-W2 续棒重构（game_input 域他文件·零触碰）；M battle 台账/tr-battle/e0328/EVIDENCE＋ev42/ev40 件＝EV8 在途稿零触碰；M sdbhost20 两件＝render 窗；?? q2lease 两件＝render 取证窗；?? battle-cinegate-ev8-20261220.md＝EV8 任务记录。
- 取号 R583（origin 台账末节 R582 顺延）。

## 证据契约与承载点查

- **事件管线**＝e0213:647 CSelectMode slot3 路由器 FUN_6f3756a0 全臂表在档（直臂 9 项＋跳表段 0x1a0064..68 五项＋缺省臂 0x6f3a0250·前置门 FUN_6f30df40(0) 返 al==0xff 才分发＝e0231 观察槽发起者字节语义 join）→ modes.rs SELECT_MODE_ARMS/SELECT_MODE_JT_ARMS/SELECT_MODE_DEFAULT_ARM＋select_mode_route（gate_passed 显式承载·他码走缺省臂＝与四模式 dispatch_mode_arm 「None」形不同的路由形）。
- **选集容器写入循环**＝增补五十三定谳①-d FUN_6f2753f0（n≥0xa 退出→CUnitSet 清空→min(count,0xc) 逐个加入）＋S1 写组支 FUN_6f69f5f0 wire 0x17→ ctrlgroup.rs define_control_group_with_wire（域钳 GROUP_WRITE_DOMAIN＋cap 钳 GROUP_CAP＋GroupStore.assign＋enqueue_define_control_group·wire_mode/pairs 显式承载＝载荷 pair 构造语义未证不猜）。
- **相机跟随副作用**＝e0340:564 FUN_6f34dae0 门链（target 门/句柄解析/'lga+'/[h+0x20]==0/vt+0x100(0,4)）＋FUN_6f376360 S3 命中支主单位门→ ctrlgroup.rs camera_follow_gate＋camera_follow_on_hit（门链五门产品化＋位置显式输入＋pan 回调＝camstate 域 camera.pan_to 承载·回调形避免模块依赖倒转）。
- **组唤回产品流**＝FUN_6f376360 S3 段序（组唤回→返 0 不做双击→成功→t 显式→双击账→命中→相机跟随）→ recall_flow（recall＋note＋RecallFlowOutcome{outcome,dbl_hit}）。

## 实现范围

- crates/war3/src/game_input/modes.rs：CSelectMode slot3 臂表段（SELECT_MODE_ROUTER/GATE/GATE_PASS/ARMS 9 项/JT_BASE/JT_ARMS 5 项/DEFAULT_ARM/select_mode_route）·CRLF 同步插入。
- crates/war3/src/game_input/ctrlgroup.rs：「(d) 组唤回/写入运行期接线」段（recall_flow/RecallFlowOutcome/CameraFollowGateReadings/camera_follow_gate/camera_follow_on_hit/DefineReject/define_control_group_with_wire）＋模块内 tests 追加 3 条（recall_flow_sequence/camera_follow_gate_and_consume/define_control_group_with_wire_sequence）＋use 扩展。
- 边界（沿留不猜）：wire「组号+4」/byte 实参语义未证＝显式实参承载（R582 沿留③·登记阻塞面）；0x17 载荷 pair 构造语义未证＝pairs 显式入参；相机跟随 pan 回调形＝调用方经 camstate 域承载（camera.pan_to 已有产品面）；FUN_6f373c00 快照核 2121B/R582 沿留①②④取证面不自取。

## 本窗勘正三笔（自身插入事故与既有向量错·如实登记）

1. **keep_single_gate_polarity 测试尾被吞**＝R582 轮插入 recall_scan/keep_single 两测试后、本轮 ins_tests.py 的 tail_anchor 误锚在 keep_single 测试内部尾段（wire 断言+fn 闭）——替换把该测试的 wire 断言+fn 闭吞掉＝mod tests 括号失衡（unclosed delimiter）。**成因**＝cargo check 不编译 #[cfg(test)]·R582 轮模块内测试从未被编译验证（上轮 12/12 是套件数）·本轮 lib 测试首跑暴露。修＝补回 wire 断言+fn 闭。
2. **slot_arithmetic 快照 n=9 期望错**＝ 期望误写 Some(0x1000_00dc)（真值 container+0x14+0x14×9=0x1000_00c8·注释已写对 0xC8）＝0xdc 与写入槽基混淆。修期望值 0x1000_00c8。
3. **double_click_two_branches 窗沿向量错**＝prev=100.5 记账后窗沿=101.0·测试写 note(3, 100.9)（100.5+0.5=101.0>100.9＝命中·断言 ! 恒红）。修向量 100.9→101.0（f32 精确表示·严格比较语义可测）。套件版向量（prev=100.6·窗沿 101.1）独立且正确。

## 验证结果（实际输出）

- cargo check -p war3 --lib EXIT 0 零错误零警告。
- lib 模块内测试 ctrlgroup **10 passed; 0 failed**（旧 7＋R582 轮 2＋本窗 3＝12 条中 recall_scan/keep_single 已在 10 内计；fmt 后复跑 rc=0）。
- 定向套件 battle_ctrlgroup_e0328 **12/12**（fmt 后复跑亦绿）。
- 同域回归七套 **66/0**（2+4+23+3+18+10+6）。
- rustfmt 两件 --write 后 --check CLEAN。
- evidence_index_format：落库后另跑。
- 全量未跑〔多窗口令〕。

## 未决项

1. wire「组号+4」/0x17 pair 构造语义未证＝显式实参承载·证据空洞归取证窗另派（不在写码刀内现场取证）。
2. CSelectMode 臂表余臂体（0x10064→0x6f376d70 等 8 臂）只有臂地址在档·逐支语义沿留。
3. 相机跟随 pan 实际接线（camstate 域消费面直连）＝整合窗（回调形已承载·drag_scroll 式直连归后续）。
4. R582 沿留①②④（FUN_6f373c00 逐支/FUN_6f0576f0 业务名/败臂体等）＝取证面承原样。
