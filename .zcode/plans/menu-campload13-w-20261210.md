# 任务记录：menu-CAMPLOAD13-W 屏 7 `case 0x13` 非返回场景装载分派（2026-12-10）

## 目标

`glue/evtrt/dispatch.rs::dispatch_campaign_back` 的 `case 0x13` 非返回臂（现回落通用路由）接入
`FUN_6f2ce650` 已证分支：OpenCinematic 门、Mission0 自动启动门、3D 背景装配兜底。保留已落
−1 拆卸支与 tag 0x15 回投不动。纯消费，零新 REA job。

## 基准核对

- testdata/WarcraftIIIFrozenThrone/Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` ✔（=EVIDENCE 基准）
- testdata/WarcraftIIIFrozenThrone/War3.exe sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2` ✔

## 证据 ID 与依赖（查库先行，全部在库引用，零重复取证）

- **E-0191 事实①②**（`docs/evidence/e0191.md`；raw 复读 `evidence/raw/out-20261112060638-job-5ur8.json`〔callers/xrefs/strings〕＋ `out-20261112060708-job-omv0.json`〔batch_decompile FUN_6f2ce650 6768B 伪码全文，本窗抽取 `.local/e0191_6f2ce650.txt` 逐行核对〕）：
  - 入口门 `this+0x3d8`：`==-1` 拆卸支；`∉{-3,-2}` 进双门；`-3/-2` 跳过双门直落背景支。
  - OpenCinematic 支门序（raw 行 74-92）：`FUN_6f2affd0(idx)!=0` → `FUN_6f214220(idx)+FUN_6f209810()` 档案上下文 → `FUN_6f215210(idx)==0`（bit60 未播）→ `FUN_6f2c09e0()` 难度回写 → `FUN_6f2b0110(idx)+FUN_6f18b190("OpenCinematic",2)` 节读 → `FUN_6f2a2010(0x104)/6f2a1ec0(0x104)/6f2a2130()` CModelCinematic 装载三连 → `FUN_6f214220(idx,1)+FUN_6f209810()+FUN_6f22ba00(idx,1)` 置 bit60 → `goto END`（终局，Mission0 门不再咨询）。
  - Mission0 支门序（raw 行 94-110）：`FUN_6f214220(idx)+FUN_6f209810()` → `FUN_6f214a00(idx)!=0`（bit59）→ `_DAT_6fb662e8 |= 0xffff`（离场旗全清，**先于** bit59 清）→ `FUN_6f214220(idx,0)+FUN_6f209810()+FUN_6f22b540(idx,0)` 清 bit59 → `Ordinal_578(buf,0x104,"Mission%d",0)`（实参 0 ⇒ 恒 "Mission0"）→ `FUN_6f2b0110(idx)+FUN_6f18afb0("Mission0",…,0x104,2)` 节读 → `FUN_6f2c09e0()` 难度回写（取返回值）→ `FUN_6f2afa40(path,diff)` 任务装载；`!=0 → goto END`，`==0` **落穿背景支**。
  - 背景装配支（raw 行 113-215）：`local_d4c=(idx==-3)`；门 `(idx!=-3) || FUN_6f76dd60()!=0`（官方恒过；自定义解析失败整段跳过）；`idx<0 → idx=FUN_6f215030()`（ShowScreen 域）→ `+0x404=idx` → `FUN_6f18afb0("Background",…,0x200,0)+Ordinal_578("%s_V%d",…,DAT_6fb592f0)+FUN_6f324ad0` 模型路径 → 雾/环境音键族 `BackgroundFogStyle/FogStart/FogEnd/FogDensity/FogColor[0..3]/AmbientSound` → 模型路径非空：`vt+0xe8(path,0,0)` 模型请求+请求位 `|=1|2`+`FUN_6f0a1500`；`FogStyle>=0`：雾装配五连（FUN_6f191320/18ed90/18ebc0/18ed50×3/6f0a25b0/6f04f1a0）→ 首帧 sprite 对+`FUN_6f186d40(1)` → AmbientSound 非空：`FUN_6f2afb60()` → `FUN_6f2b4b50(idx)` → **`FUN_6f7c0480(媒体时长,0x14,this,0)` arm tag 0x14**。
  - 事实②：{1,3,4}=任务/影像枚举（1=FUN_6f2afa40 地图任务、3=Cinematic 装载三连、4=模型影像）——非对局难度值。
- **E-0322 事实①②**（`docs/evidence/e0322.md` + `evidence/summaries/e0322-campaign-scroll-emu.txt` 37/37）：bit59=`FUN_6f214a00/6f22b540` Mission0 自动启动、bit60=`FUN_6f215210/6f22ba00` OpenCinematic 已播；新档初值 default_open=(lo=1,hi=0xC8000000)〔bit59/62/63+bit0〕、locked=(0,0x08000000)〔bit59〕；`FUN_6f2c09e0` 官方 DifficultySelect `{0→1,1→2,2→3,_→1}` 回写；背景 `"%s_V%d"` 解析族。
- **E-0149 事实④**（`docs/evidence/e0149.md`）：`FUN_6f2e2690`=切屏跟进（`DAT_6fb69018` 三分支 −3/−1/**else**；else 写 `this+0x3d8=mode`+`FUN_6f2e5ca0`+**`FUN_6f7c0480(0x3a83126f,0x13)`**——0x3a83126f=f32 `0.001s`）＝**正常屏 7 到期分派路径的布防体**。
- **E-0306**（Campaign 行）：屏 7 入场 slot30 `0x6f2d7c00`→`FUN_6f2e37c0`，尾调 `FUN_6f2e2690`（入场→跟进链闭合）。
- **E-0286 增补四**：`FUN_6f2ee7a0(mode)` 全尸——mode 双站写 `DAT_6fb69018`+`glue+0x3d8`；−1 延迟路 arm tag 0x13（媒体+0.2s）；`FUN_6f2ec5e0→6f2ee7a0(-1)`（BackButton，0x40c==0 支）、`FUN_6f2ebb80→6f2ee7a0(-2)`（0x40c==1 支）。
- **E-0328 §2.1**：`ForceCampaignSelectScreen()`→`0x6f2f00d0(-1)` 写 `DAT_6fb69018=-1`（对局内返屏 7 路的 mode 写站；对局域不接）。
- **E-0329**：自定义战役入场 `FUN_6f2e5d40` 写 `DAT_6fb69018=-3`。
- **E-0123 事实③ / `cases::skirmish::CAMPAIGN_CASES`**：case0x13=FUN_6f2ce650；case0x14=`|=0xffff` inline（0x14 到期处理体）；case8 难度/类型分支对照。
- **E-0147**：`FUN_6f2afa40` 体——目录空→弹窗 0x10；path 非空→`FUN_6f2d86a0(…,1,0x1000000<<(进度&0x1f),2,…)` 地图装载请求；失败→弹窗 0x200+`|=0xffff`+`FUN_6f2e2690`。
- **既有产品面**：`glue/campaign.rs`（CampaignProgress 位读写/CampaignCatalog 节表/背景解析）、`menuflow/campaign.rs`（CampaignRuntimeState）、`glue/screenmgr.rs`（`leave_flag`=DAT_6fb662e8 位面镜像）、`evtrt/timers.rs`（arm_case_timer/停摆臂）、`cases::skirmish::campaign_back` 常量族。

## 增补与旧证据对读（一致性裁定）

- E-0191（11-12）「Mission%d 重播支」命名 vs E-0322（12-02）bit59 语义定名「Mission0 自动启动」：**可裁定为同一面**——raw `Ordinal_578(buf,0x104,"Mission%d",0)` 实参恒 0 ⇒ 该支只装 Mission0；E-0322 的 Unicorn Q1-E6/E7 直接证明 bit59 读=FUN_6f214a00、写=FUN_6f22b540，与 E-0191 支体两调用逐字对合。落码按 E-0322 定名，raw 门序为准。
- 难度回写时机：E-0191 raw 显示 OpenCinematic 支也调 `FUN_6f2c09e0()`（支首）——两支均回写难度；背景支不调。按 raw 落。
- `campaign_back_armed: bool`（既有=−1 流程在途旗，拆卸支消费）与本刀 `campaign_scenario_pending`（+0x3d8 域驻留值，**不清**——E-0191 raw 无 +0x3d8 写站，改写只由写站承载）语义不对称为**有意**：前者=定时器处置语义（既有测试锁死），后者=引擎域驻留语义。

## 证据契约 C-CAMP013-1

**分派侧输入**（`EventRuntime.campaign_scenario_pending: Option<CampaignScenarioPending>`，显式门读数快照）：
`mode(i32)`、`open_cine_present`（=FUN_6f2affd0≠0）、`open_cine_played`（=bit60）、`mission0_autostart`（=bit59）、`custom_w3f_parsed`（=FUN_6f76dd60≠0，仅 −3 咨询）、`mission_load_ok`（=FUN_6f2afa40≠0 显式结局，缺省 true）、`open_cine_path`/`mission0_path`（节读值）、`difficulty_select_idx`（DifficultySelect 读数，显式输入缺省 0）。

**门序判支**（纯函数，raw 直译）：
1. `mode==-1` → 拆卸支（既有不动）。
2. `mode∉{-3,-2}` ∧ present ∧ ¬played → `[OpenCinematic{path}]`（终局）。
3. `mode∉{-3,-2}` ∧ autostart → `[Mission0{path,load_ok}]`；¬load_ok 追加 `[Background]`（raw 落穿）。
4. 其余（含 −2/−3 直落）→ `[Background{background_idx, custom}]`；`-3 ∧ ¬parsed` → `[]`（装配跳过门，Recorded 登记）。

**分派侧已证效果**（EventRuntime 域）：Mission0 支 `mgr.leave_flag |= 0xffff`；Background 支 arm tag 0x14（`(7,0x14)` 媒体时长未登记→0.0→`FUN_6f7c0480` 停摆臂=TimerMediaAbsent 如实承载）；pending 不消费（域驻留）。

**消费侧已证写序**（`menuflow/campaign.rs::apply_scenario_branches`，日志水位线幂等）：
- OpenCinematic：难度回写 → bit60 置位 → `pending_cinematic_load=Some{kind:3,path,difficulty}`（媒体后端缺席待接）。
- Mission0：bit59 清 → 难度回写 → `pending_mission_load=Some{kind:1,path,difficulty}`（地图后端缺席待接）。
- Background：官方 `mode≥0`→`select_background_for_index(mode)`；`mode<0`→ShowScreen 域；custom 保持 w3f 背景；雾/环境音应用沿留（E-0191 未决尾段=face J 相机面）。
- 消费后重建 `campaign_scenario_pending` 快照（下一到期门读数刷新）。

**布防站**：`campaign_entry_followup_arm`（E-0149④ else 形：pending 在场 ∧ mode∉{-1,-3} 时 arm tag 0x13 @0.001s，site=`FUN_6f2e2690`）；−1 臂既有（CALLEE 站，媒体+0.2s）不动。

## 实现范围

写入面：`glue/evtrt.rs`（类型/字段/常量）、`glue/evtrt/register.rs`（字段初值一行）、`glue/evtrt/dispatch.rs`（非返回臂）、`menuflow/campaign.rs`（快照构建/消费/入场 arm/字段）、新套件 `tests/menu_campaign_load_e0191.rs`。不触聊天（textarea/chat_area）、档案 I/O（profile_store）、`menuflow/window.rs`、渲染模块、`menuflow/runtime.rs`、`glue/cases/*`。

## 验收向量

V1 原拆卸回投（既有 menuflow.rs 套件回归）；V2 开场未播放门→只 OpenCinematic；V3 bit59→Mission0＋写序断言；V4 两门同命中→OpenCinematic 优先；V5 背景回落＋0x14 停摆臂；V6 mode=−2→ShowScreen 域背景；V7 Mission0 装载失败落穿背景；V8 −3 解析失败门＝空支；V9 重复到期支序 OpenCinematic→Mission0→Background；V10 实际入口组（布防→`pump_case_timers` 到期→`dispatch_case(7,0x13,0)`）断言资源请求与状态变化。

## 未决项（登记移交）

- U1 `DAT_6fb69018` 首入屏 7 的值域（BSS 缺省/写站全表）未证——正常入场 arm 在产品流暂不触发（pending None→结构化跳过）；待该证据后接 `campaign_entry_followup_arm` 到入场边沿。
- U2 `FUN_6f2ee7a0(-3)` 调用点（自定义战役入场的 0x13 布防站）未证（E-0322 未决②邻域）——−3 到期支已可承载，布防站沿留。
- U3 对局内返屏路 `ForceCampaignSelectScreen`→`0x6f2f00d0(-1)`（E-0328）＝对局域写站，本窗不接。
- U4 Mission0 装载结局（FUN_6f2afa40 返值）＝地图后端缺席显式输入 `mission_load_ok`（缺省 true）；真机结局归 P2 对局链。
- U5 `(7,0x14)` 媒体时长登记（角层序列源）缺席——0x14 布防走停摆臂；待角层装配登记后转正。
- U6 雾/环境音应用（FUN_6f191320 族）沿留（E-0191 未决＝face J 相机面）；OpenCinematic CModelCinematic 装载三连与 Mission0 地图装载的媒体/地图后端沿留。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- `cargo check -p war3 --lib` EXIT=0（29 警告全落他文件既有面——evtrt/campaign 触及段零新警）。
- `menuflow::campaign` lib 测试 **6 passed / 0 failed**（既有 2＋本窗 4）：
  - `scenario_branch_resolution_gate_order`（门序真值表：V4 两门优先/V7 落穿两支/V8 −3 空支/−2 ShowScreen 域/−3 解析成功 custom 支）；
  - `campaign_scenario_load_dispatch_full_chain`（语料全链，实际 `dispatch_case(7,0x13,0)` 入口：V2 OpenCinematic 支〔IntroX 节值钉＋bit60 置＋难度回写＋cinematic 请求〕→V3 Mission0 支〔leave_flag|=0xffff＋bit59 清＋难度 1→2＋mission 请求〕→V5 背景回落〔NightElf_Exp.mdl＋TimerMediaAbsent(7,0x14)〕→V6 −2→ShowScreen 域→V9 三次到期支序→V7 Undead load_fail 落穿两支＋请求不建＋bit59 不回滚）；
  - `campaign_entry_followup_arm_and_real_expiry`（V8/V10：缺席/−1/−3 不布防；mode=0 arm tag0x13 @0.001s site=FUN_6f2e2690→真实 `pump_case_timers` 到期→实际 case 0x13 入口→OpenCinematic 支→消费后 bit60 置＋请求在场）；
  - `campaign_scenario_none_pending_falls_back_to_route`（V1：pending=None 回落既有路由承载，CaseRouted 形状保持）。
- 同域回归：`cargo test -p war3 --lib campaign_back` **1/1**（既有两跳链不受扰）；`cargo test -p war3 --lib menuflow` **89/89**；`cargo test -p war3 --lib glue::evtrt` **28/28**；`menu_campaign_scroll_e0322` **5/5**；`glue_cases_e0144` **23/23**；`menu_sp_closure_e0329` **6/6**；`menu_sp_pages_e0320` **4/4**。
- rustfmt：`campaign.rs` 落盘后幂等；`evtrt/register/dispatch.rs` --check 绿；`evtrt.rs` 本窗段 check 绿（mod 根递归 diff 仅 `timers.rs:136` 既有基线样式，非本窗面不触）。
- 语料钉值修正一处：NightElf `[OpenCinematic]` 节值=`IntroX`（`evidence/parsers/probe_e0322_campaign_scroll_emu.py:266` 探针钉值），非 .mdl 形——初版断言口径已按证据改。

## 共享档回填状态

- **已随第一批（d5c6df25）**：菜单台账 R164 节（LF 追加）＋本任务记录＋码面四件。
- **已随第二批**：DEVCOL-WB 文档账目窗第二批（fe27da6d）在本窗两批之间落库（E-0191 行改写「部分（glue::evtrt/dialog 战役返回链等）」＝既有引用边登记、e0191.md 消费注记一占尾部）——本窗三处增量已在其 HEAD 之上分层叠加并同批直提：①EVIDENCE.md E-0191 行开发列「部分（战役返回链＋case0x13 非返回三支落码 12-10；详见档）」（34 字≤45；CR=394 守恒）；②TRACKS.md 菜单台账行 66–163→66–164＋第 164 轮 token 前置（CR=259 守恒）；③e0191.md 消费注记二（LF 纯追加，其后于其注记一）；`evidence_index_format` 5/5（工作树实跑）。
