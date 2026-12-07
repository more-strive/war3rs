# EV4-W 光照槽刷新/装配/帧读序消费窗（2026-12-07，对局线纯消费写码窗，battle R136）

## 目标

E-0313 增补（FXENV-EV4）消费：①`daynight.rs` 槽门位勘误落码（刷新门 bit2=`0x04`、臂选 bit1=`0x02`）＋槽刷新分派全式＋注册/重注册武装（EV4 C）；②`MiscData` 两键装配 `ScaledAnimTime`/`DayHours`→`[CGameUI+0x398]/[+0x39c]`（EV4 B）；③正常对局帧入口光照读序窄接线（EV4 E ②③⑤⑦：槽 7→槽 8→天空站边界→槽 7 二读 12B 写 `snapshot_18c`）。零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID。

## 证据 ID 与原始输入

- **E-0313 本档**「增补（FXENV-EV4）」A–H 节（门位勘误 D／装配 B／注册 C／帧序 E）＋「增补（FXENV-EV2）」F 节＋「增补（FXENV-EV3）」C 节（勘后读式）＋消费注记三（U-FH-1 本班由 EV4 E 闭合＝`FUN_6f770670` 实参确为 `[+0x238]`）＋消费注记四/五。
- 摘要：`evidence/summaries/e0313d-fxenv-ev4-static.txt`（166/166，sha256 `d29cc7a7…`）§2–§7 字节钉；`evidence/summaries/e0313c-fxenv-ev3-emu.txt` L 节（L.A1 `0x3eaaaaab`/L.A2/L.A3/L.B/L.C）。
- REA raw（查库复读，零新投）：`evidence/raw/out-20261207062116-e0313f-lightdom5-h9u9.json` 等——vt+4/vt+8 十体伪码复读（见下勘误候选）。
- 查库交叉（命中即引，零重复取证）：E-0336 事实①（同族槽2/槽1 两臂行为差＝vt+8 调回调不回写）＋Q7（`FUN_6f18ecd0` 有序插入条件＝门 bit0∨cbfn≠0、按 float 降序）；E-0332（登记体/一次性派发）；E-0231 事实G；CONVENTIONS §1 softfloat 单源（`crate::math::softfloat` 经 fx_env 既有 `use`）＋§2.4 from_miscdata 文法＋§3 套件模板。
- 开工核对：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`／Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` certutil 实跑与档头一致；EV4 静态摘要在档；四函数（FUN_6f18e700/6f18ecd0/6f368480/6f770670）查库全命中 E-0313 EV4＋E-0336/E-0332 交叉。

## 证据裁决（本窗关键定案）

1. **门位勘误采纳**（EV4 D byte-pin `test al,4` @0x6f18e70d／`test al,2` @0x6f18e712）：`SLOT_GATE_REFRESH 0x10→0x04`、`SLOT_GATE_VT8 0x04→0x02`。既有 e0313d 套件 0x10/0x04 断言段＝证据洞被 EV4 D 闭合的合法更新（消费注记三 E12 先例）。
2. **vt+8 臂无提交（勘误候选，登记不改证据原文）**：EV4 D「vt+4/vt+8 十体解码＝三段契约」对 vt+8 半边为过度概括——raw 伪码（lightdom5 job）`FUN_6f187610/650/6e0/720` 四体＝cbfn→`and 0xfb` 清门，**无 tmp 预置、无 `vt+0xc` 提交**；与 E-0336 事实①「槽2＝调回调（edx=&栈局部 cur〔初值取 +0x1c〕）后不回写」双源互证。字节钉半边（`FUN_6f187510`＝vt+4 体 0x6f1875xx 七钉）维持三段契约。产品按两臂行为落码：vt+4＝预置→cbfn→提交→只清门；vt+8＝预置→cbfn→**丢弃**→只清门。**移交取证窗 byte-pin 复核**（0x6f187610 族内钉）。
3. **提交宽未逐登记**：`vt+0xc` setter 四体（0x6f184be0/6f184c00/6f184ce0/6f184d30）raw 未反编译。产品承载＝4B 型族（槽 7/8＝vt 644/7a8，raw 伪码 `local_8=[rec+0x1c]` 4B 预置）按 E-0336「`[rec+0x1c]←*edx`」4B 提交；12B 型族（76c＝模型槽 1/3）按预置宽 12B 提交＝**推断登记**（EV4 D「写回快照」＋预置/提交同宽设计连贯）。
4. **658（槽 0）族 cbfn 空臂**（raw 伪码：add+commit 且不清门）＝经已证路径不可达（ctor cbfn=0 但门=bit1 不含 bit2；ecd0 注册恒带 cbfn）——产品不承载（登记），空回调语义统一＝仅清门。
5. **帧内序勘误**（EV4 E 地址序＝执行序）：⑬`FUN_6f770670(&A,&B,[+0x238])` @0x6f368892 **先于** ⑭`FUN_6f26e900(game,[+0x238])` @0x6f3688ba——EV2 B「中段 TextTag→环境推进」列举序作废（消费注记三「EV2 B 列举序不作序证据」预告命中）。产品 `advance_frame` 内序改＝贴花→闪电→池₁ TextTag。
6. **光照域归属勘正**（EV4 A 勘误候选采纳）：光照域＝CGameUI 单例本体（`[+0x338/0x33c/0x354/0x35c/0x398/0x39c/0x19c/0x18c]` 直挂）；`[CGameUI+0x3bc]`＝事件监听管理器非光照域。产品 `LightDomainState` 独立建模＝承载等价（文档面改写，字段结构不变）。

## 实现范围（接通入口）

- `crates/war3/src/world_runtime/fx_env/daynight.rs`：
  - 常量：`SLOT_GATE_REFRESH=0x04`/`SLOT_GATE_VT8=0x02`（勘误）＋`LIGHT_SLOT_INDEX_SNAPSHOT_SRC=7`（`FUN_6f343150 mov edx,7` @0x6f343156）＋装配节/键名串钉三常量（`Misc`/`ScaledAnimTime`/`DayHours`＝0x6f951b14/0x6f9793b8/0x6f974700）。
  - `LightSlotRecord` 全字段（gate/snapshot/cbfn `LightSlotCallback{DayBlend,ColormapSlot,Snapshot18c}`/flag/wide_refresh/register_count/ordered_inserts）；`LightModelSlot` 增模型自身槽 0/1 记录（ctor 门初值 slot0=1、slot1=0，§5）；审计字段更名＋`slot_refresh_log`（环界 256）。
  - `read_host_slot(index)`＝`FUN_6f18e700` 全式（门 bit2 分派；两臂；空回调仅清门；只清 bit2 余位保留；出参＝分派后当前快照）；`read_light_colormap_slot`＝委托槽 8；`register_host_slot_callback`＝`FUN_6f18ecd0` 宿主槽面（武装/写 cbfn/flag/有序插入审计）。
  - `set_day_night_models`（day/night 两臂 cb A→槽0＋cb B→槽1）与 `set_sky_model`（cb A→槽0＋cb C→槽1）＝EV4 C 六注册站；重用＝重注册再武装＋装载请求重发（EV4 F）。
  - `LightDomainConfig::from_miscdata`（缺节/缺键＝出参默认 0，push 0 钉；`missing()` 装载缺失同形）＋`apply_light_domain_config`（值站 0x6f35f624/0x6f35f644 形）。
  - 回调 A 沿 `soft_div(soft_mul([+0x398], T), [+0x39c])`（`time_of_day` 继续承载格 2）。
- `crates/war3/src/world_runtime/fx_env/mod.rs`：`advance_frame` 内序勘正（贴花→闪电→池₁ TextTag）＋文档（U-FH-1 闭合注记）。
- `crates/war3/src/world_entry/drive.rs`：帧宿主步内 EV4 E 光照读序窄接线——②槽 7 读→③槽 8 读→⑤天空站边界（占位注释，模型 Draw 不承载）→⑦槽 7 二读→`snapshot_18c` 12B 直写（`None`＝显式边界跳写）→⑬⑭经 `advance_frame`；⑧5.0f 门站不接线（门写方未逐）。
- 测试：`tests/battle_fx_env_e0313d.rs`（头注扩 EV4＋`assert_ev4_static_lines` 摘要钉复读门＋e11_b 刷新分派组重写＋ev4_c/ev4_b 两组新增）；`tests/world_entry_fxhost_e0231_e0313.rs`（头注扩面七＋新测 `light_slot_reads_write_snapshot_18c_from_second_slot7_read`）。

## 未决字段与缺证调用边登记（归 E-0313 取证归属窗）

1. **vt+8 臂无提交 byte-pin 复核**（上述裁决 2）——`FUN_6f187610/650/6e0/720` 族内钉 1 job 级。
2. **`vt+0xc` setter 四体宽**（0x6f184be0/c00/ce0/d30）未逐；12B 型提交宽＝产品推断承载。
3. **宿主槽 7/8 cbfn 绑定站未取证**：EV4 C 注册面恰 6 站全在模型自身槽 0/1；帧宿主读的 inner 槽 7/8 记录由谁注册/武装未逐——产品 `LightSlotHost` 记录＝显式输入（测试显式注册；帧入口零绑定＝空记录 `None` 边）。
4. **模型自身槽 0/1 读侧触发体**＝U-13（1 job 级空洞沿留）；产品模型记录仅注册/武装面，无读路径。
5. **FUN_6f133540 宿主派生体**＝U-14（渲染线）；**帧头段 `[+0x23c]/[+0x390]` 消费体**＝U-15（U-FH-4 沿）——`+0x23c` 为模型步进输入（⑤⑫⑯⑳㉒ 站栈参），产品不承载。
6. **EV4 E 未接线站逐条**：④`FUN_6f1398e0(&A)` 消费体；⑥`[+0x380]`/3.0f/`[+0x388]` 门（`[+0x380]` 累计钟无承载）；⑧`FUN_6f770670(&A,&B,5.0f)`＝`[+0x38c]` 门写方未逐；⑫⑯昼/夜模型站（无零门＝装载前置崩溃面，渲染域）；⑨⑩⑪⑮⑰⑱⑲⑳㉑㉓ 邻接站；`FUN_6f0a2300` 主支走查门（主支进入条件未逐——产品过顶门即跑，沿 U-FH-3 口径）；㉔帧尾清零已接。
7. `FUN_6f770670` 的 `(&A,&B)` 前两实参消费体未逐（两站实参面已证）——产品 `advance_frame(dt)` 签名不变，A/B 值读即分派后丢弃（帧入口）。
8. 脚本侧 `[+0x39c]` getter 族（FUN_6f34d020×2/FUN_6f34fe30/FUN_6f3553e0）未逐（EV4 G 沿留）；`FUN_6f361d00` 四轮 clamp/trunc 域语义未逐。
9. 产品 `apply_light_domain_config` 无运行期调用点（引擎＝CGameUI ctor 后 `FUN_6f35efb0` 装配体；产品 CGameUI 装载面未建）＝显式入口，归装载窗。
10. `FUN_6f26df90` 对照站（`DayLength`/`DayHours` 缺省值）未钉——既有 `DayNightConstants::parse_misc_data` 480/24 回退面不在本窗触碰面（登记差异：EV4 B 两键缺省=0 已钉并落码）。

## 验证结果（实际输出；全量未跑——多窗口令 2026-12-05）

- `cargo test -p war3 --test battle_fx_env_e0313d`：**8/8**（e11_a 位型 L.A1–A3＋方向锁／e11_b 槽链透传＋EV4 槽 7 钉／e11_b_refresh_dispatch_two_arms_ev4＝0x10 非刷新位·0x04/0x06 两臂·空回调仅清门·刷新后首读见新快照（L.A1 `0x3eaaaaab`）·重复读零分派·重注册再武装（register_count=2）·vt+8 无提交位型锁·非刷新位保留／缺链四边＋槽 7 空项 None／e11_c／入口零态／ev4_c 模型注册武装与重注册再武装＋sky C 臂／ev4_b 真档 60.0/24.0＋三态装配＋T=0.5→1.25、T=1.0→2.5 ≤4ulp、T=0→0）。
- `cargo test -p war3 --test world_entry_fxhost_e0231_e0313`：**7/7**（新面七＝帧入口读序 log `[7,8]`＋分派数 2＋`snapshot_18c` 二读 12B＝L.A1 位型＋canary 字 1/2＋IdleTick 推进（TextTag age/闪电 uv_phase/贴花 tick）与帧尾清零保持＋帧 2 门清零分派快照保持；既有六面零回归）。
- 同域回归：`battle_fx_env_e0313` **8/8**＋`battle_fx_env_e0313b` **8/8**＋`battle_fx_env_e0313c` **6/6**＋`world_entry_e0231` **10/10**＋`entry_cmdqueue_e0231` **5/5**＋`tick_runtime_e0231` **25/25**。
- `cargo check -p war3` EXIT=0；`cargo check -p war3 --all-targets` EXIT=0（零 error；warning 均为他文件既有）；rustfmt 五触及文件过。
- 共享文档：e0313.md 工作树在窗初＝HEAD 后直改＝仅本窗增量（EVIDENCE/TRACKS 后被他窗 Q8VER-W 并写——EVIDENCE 工作树现含双窗增量＝改走 HEAD 字节 BLOBFILE；TRACKS 工作树被他窗两轮同步（R134 认领→R135 落库）＝同走 BLOBFILE（新基 `10a20a7c` 重放，交接注记照办））；台账工作树＝陈旧基（缺 R133 段，BLOBFILE 不回写既例）→R136 段自 HEAD 字节构造 BLOBFILE；evidence_index_format 隔离树见下。

## 收班

- 提交：`b15b927c2242`（`window_stage.py commit`，files changed=10 回读核对＝5 直列码件〔daynight.rs/mod.rs/drive.rs/e0313d/fxhost，drive.rs·mod.rs 盘面 CRLF→LF 归一后提交〕＋e0313.md 注记六＋任务记录＋三 BLOBFILE〔EVIDENCE/TRACKS/台账净增量 2/2/9 行〕，零卷入他窗件）。- 提交基链：blob 构造基 `10a20a7c` → 父基 `e987e755`（他窗 Q1 收班批，仅触其窗任务记录＝基点有效零回退）→ 本提交。CAS 一次过。- 号位史：R134 他窗 Q8VER-W 认领（`5f32dc45`）本窗让号改 R135；R135 他窗 JGAP-Q1 先提交（`10a20a7c`）保号，本窗按其交接注记新基重放定 R136。- SKIP-WORKTREE-SYNC 三件＝共享文档盘面不回写（台账盘面陈旧基缺 R133/R134/R135/R136 节；EVIDENCE 盘面残他窗 E-0229 行；TRACKS 盘面本窗已手工同步 HEAD）。- 隔离树终验（git archive HEAD=`10a20a7c`＋本窗五码件两文档叠置、独立 CARGO_TARGET_DIR、testdata Junction）：evidence_index_format **5/5**＋battle_fx_env_e0313d **8/8**＋world_entry_fxhost **7/7** EXIT=0（同域回归六套件在旧基隔离树与主目录各跑一轮同数全绿，详见验证节）。- 清理：`.local/ev4w-20261207/`（三 blob＋commit-msg＋isotree/iso-target 可再生件）留账目复现，Junction 已随 isotree 保留。**全量未跑（多窗口令 2026-12-05）**。
