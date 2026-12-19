# MENU-CSCREENS-W 任务记录（2026-12-19·menu/glue 线写码窗·E-0273 余 C 类屏四面消费落码）

## 目标

E-0273 索引状态「部分（SetScreen 生命周期消费 11-18；余 C 类屏）」的余 C 类屏面：机械盘点
逐面裁定已落码/余面，只消费已闭合证据落码（SetScreen 生命周期闭面为承载锚），余面证据不闭合
则登记零行为。

## 证据 ID 与依赖

- 主证据：`docs/evidence/e0273.md` 全文（事实①–⑧＋刀二增补＋复核勘误＋消费注记一/二/三＋
  MENU-EV3 增补）。
- 复用原语（查库命中即引）：`glue::evtrt::realmselect`（C2 显隐面·沿留读法精化）、
  `glue::cases::single_player`（PROFILE_* 常量族·类比参照读法）、`glue::bnet`（E-0118 静态表
  分域）、`menuflow::lmload_e0338`（E-0338 S1 填充族 join＋PRODUCT_UNWIRED_FILL_VAS 裁定）、
  `glue::profile_store::FN_ROW_INDEX`＝FUN_6f222d80 同体、`glue::evtrt::opttabs::targets::
  PROFILE_APPLY_VA`＝FUN_6f29bdd0 同体、`glue::evtrt::targets::CANCEL_REFRESH`＝FUN_6f0e3290
  同体、`assetreg::QUEUE_CONSUMERS`、`popupface`（弹窗原语域）。
- 零新 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 逐面裁定（机械盘点结论）

| 面 | 证据 | 代码现状 | 裁定 |
|---|---|---|---|
| C3 SetScreen 生命周期 | 事实③ | screenmgr `switch_to`/`set_screen_with_audio` 已落（消费注记一） | 已落码 |
| C2 RealmSelect 显隐 | E-0166/E-0177 | `evtrt::realmselect` 已落（11-29） | 已落码 |
| C2 Realm 语义面 | 事实②＋刀二① | 行为序零命中 | **本刀落码** |
| C1 Credits 行为序 | 事实① | case5 表级在档；行为序零命中 | **本刀落码**（形状级；装载执行面归 E-0338 裁定不接线） |
| C4 BN init/case0x1b | 事实④ | case 表级＋bnet.rs（E-0118）静态表；行为序零命中 | **本刀落码** |
| C5 Add/Delete/行生成 | 事实⑤＋注记三 | `sp_profile.rs` 已落 | 已落码 |
| C5 复选翻转/Options 应用族/三装备链 | 事实⑤余 | 零命中 | **本刀落码** |
| D1 LMLoad | 事实⑥ | `lm_load.rs`/`lmload_e0338` 已落 | 已落码 |
| D2 BNChatroom | 事实⑥ | screens.rs 裁定「待外部」（返回路径无锚） | 沿留 |
| D4 TeamSetup/PlayerSlot | 事实⑥＋增补 | `screen21_forward.rs` 已落（消费注记二） | 已落码 |
| E hover/DirectSwitch/EditBox/滚轮 | 事实⑦ | 消费注记二「只登记」；零行为承载 | 沿留（非 C 类屏范畴） |
| Title 装配面 | E-0306 | 屏 0 零 case 登记在档 | 归 E-0306 域窗 |

## 实现范围（四件）

1. **C2** `crates/war3/src/glue/evtrt/realm_mode.rs` 新件：`realm_ok_case` 两支＋
   `realm_index_probe`（公式逐字）＋`realm_cancel_case`＋`realm_mode_switch` 三分支逐步＋
   `DialogStack` 容器＋`slot21_stack_dispatch`（空栈 None 结构化）＋`slot21_relaunch_gate`＋
   `gateway_dialog_body`/`gateway_dialog_mark`（+0x5d8=1 写站）＋锚常量族。挂载
   `glue/evtrt.rs` 一行。
2. **C4** `crates/war3/src/glue/bnet_state.rs` 新件：`bn_init_case` 两支（==-1 支续链未转录
   止于缺省网关串）＋`INIT_CONNECT_STEPS` 六步＋`bn_state_machine_case` 支路分类表＋
   `gw_config_apply`（+0x5dc=0xb/+0x5d4=0/+0x5ec|位4 幂等）＋`GW_CONFIG_STEPS`/错误文案四步/
   回退五步表＋BN Main 槽55 面级清单＋`FIELD_168_READSITE` 读点锚（写方沿留②不动）。挂载
   `glue/mod.rs` 一行。
3. **C1** `crates/war3/src/glue/credits_launch.rs` 新件：`credits_launch_steps` 两支＋
   `credits_versioned_name`＋9 参形定参段/作者/失败弹窗形状常量＋资源身份两路径＋E-0338 join
   机械断言（LOAD_FILL_BODY==FILL_SITES[1].va 且 ∈PRODUCT_UNWIRED_FILL_VAS）。挂载
   `glue/mod.rs` 一行。
4. **C5** `crates/war3/src/menuflow/sp_profile.rs` 增补节（`ProfileBoardState` 结构不动）：
   `profile_row_enter_toggle`（门 0x201＋空选 None）＋`OPTIONS_PROFILE_APPLY_STEPS`＋
   `skirmish_arm`（存在→0/缺→1 类比参照读法）＋`viewreplay_arm_steps`（勘误②读法）＋
   `loadsaved_arm`（门 1＋进度零通知 (0,1)）＋测试五支。
5. 新集成套件 `crates/war3/tests/menu_cscreens_e0273.rs`（四件公开面证据侧复钉 5 测）。

## 证据空洞→未决登记（零猜测）

①OK 可见门零支；②MM slot21 空栈支；③init ==-1 支续链；④gateway 失败支取串键；⑤档案行
+0x48 字段语义与 Options case0x17/0x18 体语义；⑥四件运行时接线（屏对象域在产品结构外）。
Ordinal_503 等序号引用无 VA 不设常量（Storm!#503 IAT 槽 0x6f94e684 归 E-0331 域，跨档 join
待其域窗）。**首版脚本曾写 `0x6f2c_5030` 常量＝编造，发现即删**（零在档验证后才定稿）。

## 验证结果（只认实际命令输出）

- `cargo check -p war3 --lib`：EXIT 0 零警告（终态）。
- lib 内建测（本刀过滤集）：**25 passed 0 failed**（realm_mode 10＋bnet_state 4＋
  credits_launch 3＋sp_profile 增补 5＋过滤集同串既有 3）。
- `cargo test --test menu_cscreens_e0273`：**5 passed 0 failed**。
- 同域回归七套：**42 passed 0 failed** {menu_realmselect_e0166 4／glue_bnet_cases_e0118 3／
  glue_bnet_e0118 4／menu_sp_pages_e0320 4／profile_e0095 10／profile_e0227 8／
  menu_nav_e0270_e0271 9}。
- rustfmt 七触及件：--check EXIT 0 CLEAN。
- `cargo test --test evidence_index_format`：5 passed 1 failed——唯一红＝**E-0264 开发列
  119>100**＝HEAD 既存红（RENDER-TRENDHEAD-W 盘面在途勘正行 E-0264/E-0291 零交集）；本窗
  E-0273 行独立 python 同规则复刻验证全 PASS（开发整格 33≤100／增补整格 147≤160／单段
  全≤45/≤50）。
- **lib test 目标编译挡源**＝并行窗在途稿 `render/drawpass/batch.rs`（算术溢出 deny·未落库件）：
  按记忆脚手架配方 cfg(any()) 化跑绿后 **sha256 fdb73d57505131dc 字节复原对拍**；该窗
  `render/drawpass.rs` 的 `pub mod batch;` 声明 M 态零触碰。
- `screenmgr_bnet_e0118`：编译红（DefNode 缺 tree_id 初始化）＝**HEAD 既存红**
  （e9df2f937 CAM-CONSOLE DefNode+tree_id 漏补站——他窗域欠账零代修），同域回归清单剔除登记。
- 全量未跑〔多窗口令〕。

## 班中对账

- 开工 fetch：HEAD==origin/main==4aff0b16d（调度基点）零前移；台账末节现读 R496；R497 零
  占用（pickaxe 全库零命中）。
- 班中基点前移两笔：eff0dd7aa（BATTLE-CINEGATEPOL-W battle R557）、1b6cac48（RENDER-SDBHOST14-EV
  续棒三 render R223）——与本窗四目标档交集仅 docs/EVIDENCE.md（eff0dd7aa 改 E-0328 行）；
  blob 全部自 1b6cac48 HEAD blob 重建·显式 --base。
- Game.dll sha256 `e04d1716603c075e…9d0c3a` 动前实跑一致。
- sentinel clean（开工）。
- 班中共享档事件：RENDER-TRENDHEAD-W 在途盘面写 docs/EVIDENCE.md（E-0264/E-0291 行·与
  本窗 E-0273 行零交集），本窗 EVIDENCE blob 组装后 5 秒被其覆写——轮询等其稳定后按
  BLOBFILE 配方重放（账目提交时序见台账 R497 节实际记载）。

## 工作件

- 流水线与账目脚本留 `.local/menu-cscreens-w-r497/`（内容件／assemble_blobs.py／blob_*.txt）
  不入仓。
- 提交清单：crates/war3/src/glue/{mod.rs,evtrt.rs,bnet_state.rs,credits_launch.rs,
  evtrt/realm_mode.rs}＋crates/war3/src/menuflow/sp_profile.rs＋crates/war3/tests/
  menu_cscreens_e0273.rs（工作树形·只本窗写）＋docs/evidence/e0273.md＋
  .zcode/plans/menu-parity-ledger.md＋docs/tracks/tr-glue.md＋docs/EVIDENCE.md（BLOBFILE
  等号形）＋本任务记录（工作树形新件）。

---

# 续棒二（2026-12-19 R498·R497 沿留①三件运行时接线）

## 目标

R497 沿留①的非 Credits 三件接线：①realm 模式进入链接 menuflow 定时器泵；
②BN init 接 lansession 会话生成；③档案行复选接 ProfileBoardState 行级域。
Credits 接线按 E-0338「登记不接线」裁定不做（R497 测试断言维持）。

## 对账

- 开工 fetch：HEAD==origin/main==34a411f89（R497 落库点）零前移；台账末节现读 R497；
  R498 零占用（「第498轮」「## R498」零命中）；接线面 grep 零引用＝无人消费；同轨
  避让无（下午单窗令）。
- Game.dll sha256 `e04d1716603c075e…9d0c3a` 动前实跑一致；sentinel clean。

## 实现范围（三件·方法增补＋一域）

1. **①realm** `glue/evtrt/realm_mode.rs` 增补 `impl EventRuntime::realm_mode_enter`：
   纯核 `realm_mode_switch` 逐步驱动＋DialogPush→`push_main_menu_dialog_stack`＋
   LogoArm→布防 `(2,tag 0xe)`/ExitAudio→布防 `(2,tag 0xf)`（tag 复用
   realmselect::CASE_SHOW/CASE_HIDE；site=LOGO_ARM/LOGO_DISARM）。到期经
   `pump_case_timers`→`dispatch_case(2,tag)` 回投既有 case 0xe/0xf 显隐臂
   （`realm_select_visibility` 消费端既档·dispatch_main_menu 臂在库）。**布防延迟
   实参值未取证**（FUN_6f2af360/af220 delay 实参不在事实②）——delay_secs 调用方
   透传（媒体时长源=timer_media_durations·E-0270⑤ 同口径）。
2. **②BN init** `glue/evtrt/dispatch.rs` case1 臂改造＋`evtrt.rs` EventRuntime 增域
   `bn_gateway_index: i32`（显式输入·缺省 -1＝菜单相位无网关档案承载声明·
   register.rs 初始化）：`bn_init_case` 两支——==-1 支＝缺省网关串构造形状级
   （续链未转录维持·SUSPEND 置位）；ConnectInit 支＝事实④序
   `LanSession::generate(lan_gate)`（FUN_6f30e610 同原语域·PROVIDER_BNET join）→
   `push_main_menu_dialog_stack`→SUSPEND|=1→尾站形状级＋失败投递 `{5}`→
   `dispatch_case(2, 0x15, 5)`（FAILURE_DELIVERY 锚·泵异步性注记同 case3 先例）。
   测试三支入 `evtrt/tests.rs`。
3. **③档案复选** `menuflow/sp_profile.rs`：ProfileBoardState 增域
   `row_checked: Vec<bool>`（+0x48 平行域·初值未证零值承载·未决⑤）＋
   `last_row_toggle_mark: Option<u32>`（+0x210=1 审计）；`rebuild_rows` 尾对齐
   （slot94 全清→旧复选态不存续）；新方法 `handle_row_enter()`（有选中→纯核翻转
   写回＋mark；无选中/越界→None 全落空）。测试 `row_enter_toggle_wiring` 五面。

## 验证结果（只认实际命令输出）

- `cargo check -p war3 --lib`：EXIT 0 零警告。
- lib 内建测本刀过滤集：**31 passed 0 failed**（R497 25＋接线新增 6）；evtrt 全模块
  **41 passed 0 failed**（嵌套错位修复后复归）。
- `cargo test --test menu_cscreens_e0273`：**5 passed 0 failed**。
- 同域回归十套：**65 passed 0 failed** {menu_realmselect_e0166 4/glue_bnet_cases_e0118 3/
  glue_bnet_e0118 4/menu_sp_pages_e0320 4/profile_e0095 10/profile_e0227 8/
  menu_nav_e0270_e0271 9/screenmgr_closure_e0008 8/screenmgr_ext_e0008 8/
  lan_startgate_e0338 11}。
- rustfmt 六触及件 CLEAN。
- lib test 目标在 batch.rs 已落库（TRENDHEAD-W R224）后编译通——**R497 脚手架配方
  不再需要**。
- 全量未跑〔多窗口令〕。

## 班中事故注记

tests.rs 追加脚本把文件尾 `}`（既非 mod 包裹——tests.rs 为 mod 体文件）当锚吞位，
三个新测试嵌进 case8 测试函数体（「cannot test inner items」×3＋0 matched）——
函数闭合复位＋尾部多余 `}` 删补（花括号配平定位）后 evtrt 全模块 41/0 复归绿。

## 提交清单

- 工作树形（只本窗写）：crates/war3/src/glue/evtrt/{realm_mode.rs,dispatch.rs,
  evtrt.rs,register.rs,tests.rs}＋crates/war3/src/menuflow/sp_profile.rs＋本任务记录
  续笔。
- BLOBFILE 等号形：docs/evidence/e0273.md（消费注记五·自 34a411f89 HEAD blob 纯 LF
  尾追加）＋.zcode/plans/menu-parity-ledger.md（R498 节）＋docs/tracks/tr-glue.md
  （前沿 R498 置顶·第一条前沿行 1:1 前插）。
- EVIDENCE.md 零触碰（E-0273 行 R497 已翻面·增补列 159/160 无余量·注记五入详情档）。
