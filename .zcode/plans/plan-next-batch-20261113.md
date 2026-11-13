# 下一阶段排期（2026-11-13 建档）

- 基：`cf124c34`（main）。性质：**排期文档**——只回答「先做什么、被什么挡住、谁在做、开窗前必须核什么」。
- 不改证据事实、不承载勘误、不替代 `docs/TRACKS.md`（导航层）与 `docs/matrix.md`（完成度）。本文件与二者冲突时三者让位。
- 依据：本次进度分析（2026-11-13）+ `docs/P0_EVIDENCE_GAPS.md` 当前结论 + `.zcode/plans/plan-p0b-static-tail.md` §B 静态可闭未铺表。

## 0. 排期前提（写码窗开窗前必读）

1. **在途占用**：`wt-p3a`~`wt-p3d` 四窗已认领 P1 续三班四线，均有未提交改动（见 §1）。**未收刀前任何新窗不得碰**其白名单文件，也不得代提交。
2. **本机运行期通道关闭**（2026-11-13 用户令）：`War3.exe` 禁开、attach 禁做。所有动态动作只能落在他机执行包或 headless 自产 bin。
3. **登记动作集中**：`EVIDENCE.md` / `TRACKS.md` / `matrix.md` 三共享文档由编排窗统一登记，班中多窗只写各自证据档与计划文件。
4. **开窗纪律**：任何刀开窗前先按地址/函数名/子系统关键词查库（`docs/evidence/` 全文），命中引旧 ID；空洞才投 REA job。**本文件给出的 E-ID 都是候选指针，以开窗时实际核查状态为准，不得直接当依据引用。**

## 1. 在途占用（勿重叠）

| 窗 | 线 | 目标 | 白名单文件 | 状态 |
|---|---|---|---|---|
| wt-p3a | A | 真图集 AtlasProvider + 预览出字（E-0224 UV 四域接缝） | `render/atlas.rs`(新)、`font/raster.rs`、`render/mod.rs`、`bin/menu_preview.rs` | 有未提交改动 |
| wt-p3b | B | screenmgr 屏根名登记缺位修复（E-0166⑤ 建入端 + bin 承载收编） | `glue/screenmgr.rs`、`tests/screenmgr_ext_e0008.rs`、`docs/evidence/e0008.md` | 有未提交改动 |
| wt-p3c | C | E-0225 FDF 工厂机制消费（33 型分派 + IFD→包装桥接 + 掩码 39 槽） | `fdf/registry.rs`、`frametype.rs`、`tests/fdf_factory_e0225.rs`(新) | 有未提交改动 |
| wt-p3d | D | E-0227 Profile 面消费（60B 布局 + 畸形行三态 + AUGATEWAY + 序列化链） | `profile.rs` | 有未提交改动 |

**结论：P1 主菜单链与 FDF/Profile 静态面已被占满，新窗不在此处开刀。**

## 2. 优先级队列

优先级判据：①是否解锁被判定的关口（P0 通过判定 / K2 / 真机验收）＞②是否清除长期挂账的验证债务＞③是否是可独立完成且零阻塞的静态面增量＞④纯文档治理。

### T1（最高）他机执行包从文档变成可跑流程

- **为什么第一**：P0 通过判定剩三项（E-0205 余面 / E-0206 深层定位 / E-0207 联网环境）、K2 标定期执行（受控重采 + 断言定标）、S3 真机呈现验收，**全部指向同一件事**：一台能跑 War3.exe 的机器加一套可复现的执行流程。这是全项目唯一的单点瓶颈。
- **已有材料**：`evidence/harness/k2-calibration-plan.md`（协议规格 + §3 他机执行包六项清单 + 断言形状）；`crates/war3-recorder`（会话/窗口/录制 2.7k 行）；`war3::harness::calibration`（断言接线，3/3 绿）；K2 已由用户拍板「按建议通过」。
- **缺口**：缺执行者机器、缺一键启动/收集脚本、缺结果回灌路径。
- **产出**：①执行包脚本（隔离副本准备/窗口模式启动/录制参数/产物命名）②采集清单（三次捕获 + 事件流 + 帧/段计数 + PCM）③回灌对照脚本（产出直接喂 `harness::calibration`）④README 一页。
- **验收**：他机跑通一轮，产物落 `evidence/harness/`，断言脚本能自动判绿/红。
- **风险**：E-0206 需进程内只读探针（须用户单独明示）；E-0207 需联网对局环境（可能仍缺）。→ **这两项允许先跳过，先把 E-0205 余面 + K2 定标跑通。**
- **性质**：工程 + 外部协作，不占写码窗白名单。

### T2 固化验证基线：把「已知失败」变成「可判定」

- **事实（已核实，不是猜测）**：`render_e0135`×3 根因已定案——PATH 上存在旧版 `dxcompiler.dll` 导致 DX12 未激活，剥离 PATH 后 WARP=`DeviceType::Cpu` 可枚举，8/8 绿。但全量跑里它长期以「既有白名单」身份挂着：11-13 两次记录分别是 **1000 过/3 挂** 与 **893 过/5 挂（render_e0135×3 + replay_e0214×2）**。
- **为什么高优**：项目纪律是「验证结果只认 `./war3rs.ps1 test` 实际输出」。当白名单项数会随跑法浮动（3 vs 5），「绿」就已经不是可判定信号——新挂项混进去没人察觉，判绿的人也无法复现别人的数字。这是后续所有刀的信任基础，比任何功能增量优先。
- **做法**：①把环境前置固化（启动前剥离/消毒 PATH，或测试内检测 `dxcompiler.dll` 版本并给出明确 skip 理由+E-ID）②`replay_e0214`×2 同样定性，不许留「既有环境挂例」这种无 E-ID 口头白名单 ③白名单条目一律带 E-ID + 不修理由，写进测试注释。
- **验收**：任意一台机器上 `cargo test --workspace` 的结果可复现，失败项为零或全部有 E-ID 与成因；`war3rs.ps1` 与直跑 `cargo test` 结果一致。
- **互斥**：修复点大概率落在 `war3rs.ps1`（跨窗共享脚本，历史上因「避免代改」而未修）与测试环境准备，**不碰 `render/` 源码**；脚本改动归编排窗统一执行，避免与 wt-p3a 的 `render/mod.rs` 撞车。

### T3 P2 最小可玩闭环（纵向一刀，替代继续横铺）

- **为什么**：P2 现有全是表/契约/解析器（`mapload` 1.7k、`jass` 3.3k、`hudframes` 1.3k、`netcmd` 800、`replay`、`camstate`），零对局可运行。横铺静态面会把运行期耦合问题集中推迟到第一次真跑。
- **纵向路径（先窄后宽）**：地图装载 → `CGameUI` 构造 → HUD 一帧出图 → 退出回 glue。
- **开窗前必核**（候选指针，非结论）：装载链编排 `E-0212` / `E-0228`（`loadchain_flow` 分流三支 + 装载核折叠）、对局屏与 ESC 三 Panel `E-0192`/`E-0167`、HUD 帧表基础（`hudframes` 族证据需现场查库）、`CGameUI` 构造 `E-0200` 族、事件泵 `E-0101`/`E-0136`。**任一环节证据不闭合即标阻塞，不写猜测回退。**
- **已知硬阻塞**：HUD 一帧出图依赖真机帧内容比对 → 只有他机可验；本机只能验到「无 panic + 帧树结构 + 绘制调用条数」级别。**故本刀的可宣称上限就是结构级，不得写成「HUD 已还原」。**
- **前置**：T2 完成（要一个稳定的绿基线）＋ wt-p3b 收刀（屏根名修复是本路径必经环节）。
- **建议两窗并行**：窗 1 = 装载→CGameUI 构造；窗 2 = HUD 帧树→一帧发射。二者接口在 `FrameArena`/`frameui`，需先约定接缝再各自开刀。

### T4 静态 B 类存量：取证窗批量铺面（可与其他任务完全并行）

来源：`plan-p0b-static-tail.md` §B「静态可闭·未铺」。这批**不吃运行期环境**，是当前唯一零阻塞的增量来源。

| 面 | 内容 | 规模 | 归属 |
|---|---|---|---|
| 对局面-事件与命令 | 事件码业务名 / 发送带 41 体归型 / 命令泵上游 20KB 与 Sync 收侧 / ParseError 重同步 | 中-大 | 取证窗 1 面 |
| 对局面-地图数据 | w3e 头域 / SLK 解析 / 块内命令流文法 / ReplayData 分发 / kind 0x40 写侧 | 中-大 | 取证窗 1 面 |
| 对局面-脚本 | 编译器内环 / 触发器族逐槽（VM 执行体是 P2 更大的洞，此处只补静态契约） | 大 | 取证窗 1-2 面 |
| Shell 残面 | 12 处 `GetModuleFileNameA` 逐句 + `FUN_6f156cc0` 载体 | 小-中 | 取证窗半面 |
| 字形带残面 | ②六主+四辅动态调用机制（abs32 位扫描）④`FUN_6f05a310` case0xe ⑤`FUN_6f2b4fd0` 三 caller ⑥五连成员逐体 | 中 | 取证窗 1 面（与 wt-p3a 的 font 白名单不重叠：那是 `font/raster.rs`，这是 Game.dll 侧） |
| 渲染带残面 | ②`IDirect3DDevice9*` 创建写方 ③`FUN_6f0ec400`+四 caller | 小 | 取证窗半面 |

- **纪律**：取证窗一次铺满一面、批量 job 覆盖数十函数、登记 E-ID 后退场；**不在取证窗内写行为代码**。
- **排他**：B 类清单里的 FDF 工厂机制面、Profile 写侧已被 wt-p3c/wt-p3d 占用，**从本表剔除**。

### T5 E-0206 单点静态问（10 分钟级 REA job，可随时插队）

- **内容**：反编译 `FUN_6f2e7960` / `FUN_6f30f170` 找 `ecx`，定位装载进度值生产方。
- **为什么值得插队**：E-0206 的残洞已被收窄成单点问题（`CLoading` vtable 槽11 = `0x6f2d82e0` 直通体、取值在刷新支），一次 job 可能直接关掉 P0 三项之一；即便不闭，也能给他机探针缩窄目标。
- **属性**：纯静态通道，**不受本机运行期禁令影响**。
- **验收**：`docs/evidence/e0206.md` 增补未决状态，或如实登记「单点未取到」并给出下一步（指针深一层配方已有）。

### T6 文档治理（低人力，可由编排窗顺带做）

1. `docs/PROJECT.md` 的「当前总体完成度：零」已严重过期，与 matrix/TRACKS 现状矛盾——改成引用 matrix 的口径（如「按 matrix 状态分布，P0 静态面已清、P1 部分落码、P2 静态契约层」），不给百分比。
2. `docs/TRACKS.md` 收窄：单行 3000-5000 字的注记迁往证据档，索引只留「面 / 状态 / 下一刀 / 认领」四列。当前它已退化成第二证据库，是写码窗查库成本上升的主因。
3. `plan-p0b-static-tail.md` §B 的 B 类表迁入 TRACKS 作为独立节（否则只活在一份窗记录里，新窗找不到）。
4. 清理仓库根 `staged_theirs.tmp`（若确认无人使用）。

## 3. 依赖关系

```
T5 E-0206单点 ──┐
                ├──> T1 他机执行包 ──> P0 通过判定（用户终裁）
K2 材料(已有) ──┘         │
                          └──> 真机帧级验收能力（供 P1/P2 后续宣称上限）

wt-p3b 收刀 ──> T3 装载→CGameUI ──> T3b HUD一帧 ──> P2 扩展
wt-p3a 收刀 ──> T2 验证基线全绿 ──┘

T4 取证窗（完全独立，可与全部任务并行）
T6 文档治理（完全独立）
```

## 4. 建议批次

| 批次 | 并行窗 | 内容 | 交付判据 |
|---|---|---|---|
| **批次 1（立即，不动代码白名单）** | 编排窗 + 1 取证窗 | T5 单点 job、T1 执行包脚本与清单、T6 文档治理 | 执行包能在他机一键跑；E-0206 状态更新；TRACKS 收窄落地 |
| **批次 2（wt-p3a~d 收刀后）** | 4 窗 | T2 验证基线、T3 装载→CGameUI、T4 对局面两窗 | 全绿基线 + 首个非 preview 的对局构造 + 两个面 E-ID 登记 |
| **批次 3** | 3-4 窗 | T3b HUD 一帧、T4 脚本面、T1 回灌定标 | HUD 结构级可验；K2 断言在真机跑通 |

## 5. 明确不做（本阶段）

- 不新开 P2 静态横向铺面（除 T4 表中已列的）。
- 不在本机尝试任何 War3.exe 启动/attach 变通。
- 不为「看起来完整」补占位 UI、模拟数值、伪造事件流。
- 不在 P0 未通过前宣称任何阶段完成；不在真机帧级验收前宣称「视觉一致」。
- 不代提交他窗改动；不跨窗修改共享三文档。

## 6. 待用户裁决

1. 他机执行包由谁执行、机器从哪来（本排期最大不确定项，T1 无法自行闭环）。
2. E-0206 若必须进程内探针，是否在他机批准只读原语（Toolhelp/OpenProcess/PEB32 walk/ReadProcessMemory，零注入零写）。
3. P2 纵向闭环的可宣称上限是否接受「结构级（无 panic + 帧树 + 绘制调用数）」，帧内容比对全部留给他机。

## 7. T1-A 交付记录（2026-11-13，本窗）

- **目标**：把 `k2-calibration-plan.md` §3 清单第 1/2/5/6 项组装成可交给他机执行者的包；不启动 War3.exe、不新增取证。
- **范围**：`evidence/harness/remote-pkg/`（README 执行手册 / manifest.py 清单生成+校验 / collect.ps1 回收 / probes/README.md 探针外置约束）+ `.gitignore` 两则防误提 + `crates/war3/tests/harness_k2_calibration.rs` 批次目录可覆盖。
- **为什么动测试**：断言测试原先硬编码 `k2cal-20261112`，他机新批次无入口——回灌不可执行则整包没有闭环。改为 `WAR3_K2_CAPTURES` 覆盖，**默认路径与断言口径完全不变**（K2 终裁口径未动）。
- **验证（只认实际输出）**：
  - `cargo build -p war3-recorder --release` → 绿（18.71s，产物 486,400 B）。
  - `war3-recorder --plan-only --scenario evidence/harness/scenarios/menu-options-return-noesc.json` → rc=0，`2 steps / 4 events / 0..5360ms`（无桌面自检，符合本机 headless 口径）。
  - `python evidence/harness/remote-pkg/manifest.py` → 24 项全有效（recorder 1 + 源档 6 + 场景 4 + 基线捕获 13）；`--check` 通过。
  - `cargo test --features harness --test harness_k2_calibration` → 3/3 过（默认批次）。
  - `WAR3_K2_CAPTURES=<临时副本> cargo test --features harness --test harness_k2_calibration` → 3/3 过（覆盖路径生效，临时副本已删）。
- **口径修正**：基线目录 `k2cal-20261112/` 实际含 13 份 bundle（10 份 K2 矩阵 + `e0206-save-attempt1/2` + `e0219-ring-scenario-cap`），原有 `MANIFEST.txt` 只登记 10 份。README 已注明差别：本包 manifest 覆盖全 13 份（完整性），判定范围仍只 10 份。
- **未决**：①探针源码未产出（纪律要求外置，需用户明示后在他机外部目录重写）②他机机器与执行者仍未定 ③`collect.ps1` 未在真机跑过（本机不敢跑，需他机首轮验证）。

## 8. 本机离屏运行期观测（2026-11-13 16:00–16:10，用户令：可跑、窗口模式、屏外）

- **环境**：`D:/war3rt/instA` 隔离副本，War3.exe `487622df…`/Game.dll `e04d1716…` 与 `docs/EVIDENCE.md` 基准身份一致。启动 `-window`，窗口 t≈2.9–3.1s 创建**当轮**即移至 `y=-30000`，全程未回屏（5ms 巡视，`rect=(0,-30000,1152,-29347)` 恒定）；前台在游戏与 IDE（`Chrome_WidgetWin_1`）间反复争夺。
- **事实 A（机制级）**：recorder 标准参数在完全离屏时**拒绝执行**——`裁剪区为空（窗口矩形 top=-60000）——拒绝产出空哈希流`。`--full-frame` 可绕过并出 bundle（noesc：frames=316/pcm=27/events=4；ESC 场景：540/40/6）。⇒ "K2 帧面必须窗口可见"从约定变成代码级事实，**T1 他机需求不变**。
- **事实 B（口径级，重要）**：`bundle.events` 是**注入侧记录**（`session.rs:235` 在 `inject_key` 之后 push），不是游戏侧响应。离屏重采的事件流与基线逐项相同（差 1–2ms）——**该项不构成任何新判定**，此前把它当"唯一活着的验收维"是高估。
- **事实 C**：ESC 在菜单态未致死（1/1，与既有"菜单态存活 6/6"一致，第 7 点）。
- **事实 D（E-0104 新数据点）**：`-loadfile Maps\FrozenThrone\(8)Battleground.w3m` 装载，环形带 35s 内仅 4 次翻转（t=0.09/12.76/13.357/13.596s），其后 20s 静默；退出对 2→4→12/13→4；桶链恒 `key1/2/3 state=0 payload=5/100/100`；TLS s2 单线程非零。
- **事实 E（对前班的修正）**：装载结束后该进程**销毁窗口**（EnumWindows 对该 PID 返回 0 个窗口）并**自行退出**（PID 随后消失）。⇒ 上一班"CGameUI 在位但环形带零翻转=泵未满速"应修正为：**该语料装载结束后即收窗口退出，对局相位根本不出现**；E-0104"对局态满速环绕"不能由 `-loadfile` 路径取得，须真实对局（大厅/单人开局 UI 自动化）。
- **【已被 §9 勘误】事实 E 的"销毁窗口并自行退出"不复现**：§9 事实 I 用退出码与窗口集合日志复核——装载结束后窗口仍在、进程存活至巡视正常结束。§8 该条按"观察时机误读"作废，勿再引用。
- **未决/风险**：①焦点争夺是混淆变量（原版单机失焦会停摆）②退出码未采（启动器未 `WaitForExit`）——下一刀须补 ③`-loadfile`=WorldEdit test 语义（E-0228 定谳）与该退出行为的关系未证。
- **产物**：`D:/tools/war3-runtime-ws/out/e0104-ingame-act1.jsonl`（151 样本）、`e0104-ingame-quiet.jsonl`（70 样本）、`k2smoke\*.bundle.json`（2 份）；启动器 `run_tight.py`（新增 `--refocus`）与探针均留外部工作区，不入仓。
- **待登记**：以上需取证窗正式登记为 E-0104/E-0206 增补；本文件仅作观测记录，不构成证据。

## 9. 本机离屏运行期观测·第二轮（2026-11-13 16:10–17:00，目标：补退出码 + 打通到对局）

- **工具增补（外部工作区 `D:/tools/war3-runtime-ws/`，不入仓）**：`run_tight.py` 增 `--exit-wait` 与 `exitcode` 打印、增逐轮窗口集合变化日志；`probe.py` 增活屏读数（`DAT_6fbe5384` 单例 → `+0x180` 枚举 / `+0x184` 屏对象 / `[obj]`=vtable，`SCREEN_NAMES` 0..0x11 表）；新增 `scan_screen.py`（单例对象内定位屏字段）、`focus.py`（焦点全局 → 控件名）、`navigate.py`（按名 TAB 导航）、`drive.py`/`keydrive.py`（PostMessage/SendInput 单键步进）、`watch_ingame.py`（装载相位判别）。
- **事实 F（活屏读数建立，本轮最有复用价值）**：`DAT_6fbe5384` 读出的对象 `[0]`=CGlueMgr 主 vtable、`[0xb4]`=CAdManager 表，确证单例身份；`+0x180` 枚举实测映射：**2=MainMenuFrame、4=SinglePlayerMenu、5=Skirmish、1=Loading、0x11=无屏**。⇒ 屏相位从"帧哈希推断"升级为**直接可读数值**。
- **事实 G（-loadfile 装载相位全过程）**：`-loadfile Maps\FrozenThrone\(8)Battleground.w3m` + `--refocus 2`：`screen=1(Loading)` 自 t≈0 起持续 **9.68–9.7s**，期间退出对递增 `1→2→3→4`；随后 `screen→0x11`（无屏）静置 ≥33s。静置期 CPU 2s 仅 +0.11s（≈5%），按键（SPACE/ENTER/ESC）与鼠标消息均不改变屏枚举。⇒ **装载屏确实激活过**（对 §8/事实⑤"装载屏从未激活"的补正），但终点是"加载至 4 后卸载成无屏"，**不是对局**（环形带始终单记录，无 E-0104 满速环绕）。
- **事实 H（装载消费依赖窗口激活）**：同一 `-loadfile` 但不带 `--refocus`：环形带全程单记录、退出对恒 `(1,1)`、无 Loading 相位。两跑唯一差异项=周期 `SetForegroundWindow`。⇒ 与 E-0206 注记「装载消费体要求窗口已激活」一致，**离屏驱动必须维持前台**。
- **事实 I（勘误 §8 事实 E）**：装载结束后窗口**未**销毁、进程**未**自动退出——本轮多次观察到窗口仍在（类名 `Warcraft III`）、进程存活至巡视正常结束（`patrol done alive=True exitcode=None`）。§8「销毁窗口并自行退出」**不复现**，属观察时机误读。另：本环境下子进程会在**启动宿主命令结束后**被回收（`life1` 短跑：启动器退出后 15s 内仍存活，其后消失）——这是工具侧进程组行为，**不是游戏行为**，观测窗口必须落在启动器存活期内。
- **事实 J（输入通道定性）**：离屏窗口 **SendInput 零可观测效果**（TAB 前后环形带 320B 逐字节相同）；**PostMessage(WM_KEYDOWN/UP) 有效**（每发必改环形带记录，并能推动屏枚举迁移 2→4→5）。⇒ 离屏驱动只能走消息直投；K2 场景的 `--inject sendinput` 在离屏下同属"发得出、无效果"。
- **事实 K（焦点→控件名可读）**：`DAT_6fbb9d98`（E-0094 焦点全局）→ 控件对象 → `+0x160` 名字串。实测焦点环：**主菜单** [CreditsButton, ExitButton, SinglePlayerButton, LocalAreaNetworkButton, OptionsButton]（**无 Battle.net**）；**单机菜单** [CampaignButton, LoadSavedButton, ViewReplayButton, CustomCampaignButton, SkirmishButton, CancelButton, ProfileButton]；**Skirmish** [PlayGameButton, CancelButton, MapListBox]。⇒ "TAB 几次"改由名字驱动，盲按问题消除。
- **事实 L（当前唯一卡点）**：Skirmish 屏上 ENTER `PlayGameButton` **不产生任何屏迁移**（35s 观察，`screen` 恒 5）；`MapListBox` 对象前 0x800B 内只有自身名字串，**无地图条目名**。⇒ 列表疑似空或未选中，PlayGame 处于禁用门内。进真实对局的路径卡在此处。
- **未决**：①PlayGameButton 的启用门（需列表选中？需鼠标？是否 LAN 专用）②列表条目实际存储位置未定位（两跳扫描无果）③`menu5` 实例进程在实验后消失，退出码未捕获（无法区分崩溃/正常退出）。
- **下一刀候选**：按 FDF 布局（E-0140/E-0143 已有求值面）算出 PlayGame/列表项客户区坐标，改投鼠标消息（初测点击已被消费：点击后环形带首 dword `06→0d`），走「点选地图 → 点 Play Game」；或先静态定位 PlayGame 的 enable 门来源（CSkirmish 槽55 表 + 列表选择态）。
- **待登记**：以上仍需取证窗正式登记为 E-0104/E-0206/E-0008 增补；本文件仅观测记录，不构成证据。

## 10. ~~Skirmish 卡点定性~~（2026-11-13 17:05，**本节结论已被 §11 推翻，作废**）

> **作废说明**：本节「MapListBox 列表为空 / PlayGameButton 被禁用 / 卡点在列表填充路径」全部为误判。真相见 §11——列表是层级浏览器，根层只有文件夹；进入 `FrozenThrone` 后地图正常列出，且在条目上按 ENTER 即直接开局。本节保留仅为记录误判路径（三跳指针扫描找不到 `payload+0x150` 的内联串 → 误推"列表空"）。


- **对照实验（同一实例，屏 5）**：ENTER `CancelButton` → `screen 5→4`（有效）；ENTER `PlayGameButton` → 35s 零迁移。⇒ **输入通路正常**，"PlayGame 没反应"不是键没到，而是按钮处于禁用门内。
- **列表内容判定**：`MapListBox` 对象（每跑地址变，如 `0x18800c8/0x18a00c8/0xb3600c8`）做**深度 2（三层）指针扫描**，命中地图特征串（`.w3m/.w3x/Battleground/FrozenThrone/Melee/dota`）**0 条**。⇒ 列表为空（或至少从控件对象三跳内无任何条目）。
- **两按钮对象小整数差异**（enable 旗标候选，供下一刀核对）：`+0x01d` play=3/cancel=2、`+0x03d` play=0/cancel=11、`+0x048` play=1/cancel=2、`+0x0f5` play=1/cancel=6、`+0x1d4` play=1/cancel=3（其余多为 ASCII 差异）。
- **合成结论**：`PlayGameButton` 因**地图列表为空而无从选择**被禁用；进真实对局的卡点是**列表填充路径**，不是 UI 驱动。
- **下一步（下一刀建议，按成本排序）**：①静态追 CSkirmish 的列表填充体（槽55 表无列表项 → 走"地图扫描/缓存"路径；与 `-loadfile` 直读路径不同，后者已证可读：Loading 屏激活 9.7s）②核对 `instA` 是否存在地图缓存/索引文件缺失（1.27 进 Skirmish 时重建缓存）③若确认语料侧问题（重打包 MPQ 缺文件面），则本机这条路彻底堵死，回到 T1 他机执行包。

## 11. 真实对局链路打通（2026-11-13 17:00–17:25，目标 E-0104 满速环绕）

- **结论先行**：**对局链路已完整打通**（主菜单→单机→Skirmish→文件夹→地图→ENTER=开局），CGameUI 构造成功并经 RTTI 验证；但**对局模拟不推进**（详见「阻塞」），E-0104「对局态满速环绕」仍未取得。
- **可复现脚本**（外部工作区 `D:/tools/war3-runtime-ws/togame.py`，全键盘 PostMessage，零写零注入）：
  屏2 主菜单 `SinglePlayerButton`/ENTER → 屏4 → `SkirmishButton`/ENTER → 屏5（焦点落 MapListBox）
  → 列表内按名导航到 `FrozenThrone` → ENTER 进入 → 选 `Battleground` → **ENTER = 直接开局**。
  实测时序：ENTER 后 0.8–1.0s 进入 `screen=1(Loading)`；CGameUI 在 d3d 后端 7.06s / opengl 后端 1.81s 出现；随后 `screen=17`（无屏哨兵，对局中 glue 无屏属预期）。
- **对局成立判据（新，可直接复用）**：`DAT_6fbe6350`≠0（E-0193 登记的 CGameUI 单例落位）且 vtable-4→COL+0xC→TD+8 名字 == `.?AVCGameUI@@`；旁证 `+0x254` 镜头管理器 / `+0x3BC` 小地图 / `+0x24C` quickpos 环对象 全部非空。实测：`+0x25C`/`+0x260` 暂停旗=0、`+0x22C` 模态=0（**不是暂停态**）。
- **⚠ 勘误（推翻 §10 全部结论）**：地图列表**不是空**。列表是**层级浏览器**：根层只列 `Maps\` 下的子文件夹（实测 4 项 `Scenario/FrozenThrone/Download/Campaign`），ENTER 进入文件夹后才列出地图（`FrozenThrone` 内 = `DotA v6.83d` / `Battleground` / `..` 父项）。§9/§10「MapListBox 三跳扫描零命中=列表为空」「PlayGame 被禁用」「卡点在列表填充路径」**均系误判**——真因是当时未选中地图、且 ENTER 语义被误解。
- **字段口径（CListBoxWar3，实测确认）**：`box+0x1E8` = 嵌入哨兵 `{next,prev}`；`box+0x1F0` = **计数**；`box+0x1F4` = 选中节点；节点 `{next,prev,payload}`，**条目名内联在 `payload+0x150`**（0x61 串，实测 4+3 项全中）。导航：**UP 使索引增大**（链序 Scenario→FrozenThrone→Download→Campaign），DOWN 反之并夹在首项；ENTER = 激活条目（文件夹=进入、`..`=返回、地图=**直接开局**）。UP/DOWN/ENTER 走 PostMessage 有效，**真实 SendInput 无效**。
- **阻塞（E-0104 未达成的原因）**：对局构造完成后世界不推进，五项独立读数一致——
  ① CPU 稳定 7–10%（含持续前台 30s，逐 2s 采样 0.03–0.20s/2s）；② `TempReplay.w3g` 不增长（d3d 后端停在 4501B 头部，opengl 后端 0B）；③ ESC/方向键无任何效果（CGameUI 暂停旗与模态位始终 0）；④ `CGameUI` 区段 1s 零字节变化、镜头管理器区段 0x80 段在 ←/→ 后零变化；⑤ 线程栈：窗口线程最新帧停在 `Storm.dll+0x39b3c/0x39b48/0x2f045`，另一线程停在 `igdgmm32.dll`（Intel 显存管理）。
- **已排除**：① 与渲染后端无关（`-opengl` 同样阻塞）；② 与启动器 5ms `SetWindowPos` 高频巡逻无关（改成「仅在屏内才移动」后仍复现，且该修复已落 `run_tight.py`）；③ 非地图特定（Battleground）；④ 非暂停态、无模态错误框（窗口枚举仅主窗+IME，无 `#32770`）。
- **输入通道的环境事实（重要）**：本机 `SendInput` **到不了游戏**——跨进程 `SetFocus` 无效，键盘焦点仍在别进程，故真实按键落到别处；只有 `PostMessage(WM_KEYDOWN/UP)` 能驱动 glue（TAB/ENTER/UP/DOWN 全部实测有效）。而**对局内走 DirectInput，PostMessage 无效** ⇒ 对局内输入通道当前为空。
- **待裁决（唯一剩余判别）**：阻塞源自「窗口完全离屏 → 不可合成 → 渲染/激活侧挂起」还是「入局后需要真实输入」。两者都需要一次**窗口在屏（可被 DWM 合成）**的对照实验，与用户「不能屏幕中显示」约束正面冲突（`DwmSetWindowAttribute(DWMWA_CLOAK)` 已试，返回 `0x80070005` 拒绝）。**须用户裁决是否放行一次短时可见窗口对照。**
- **工具（外部工作区，不入仓）**：`togame.py`（端到端开局）、`maplist.py`（列表读数/导航）、`frametree.py`（帧树遍历，屏对象→帧图）、`stacks.py`（全线程栈→模块定位）、`ingame_evidence.py`（对局证据）、`run_tight.py`（巡逻修正）、`probe.py`（活屏读数）。
- **待登记**：需取证窗正式登记——E-0104 增补（对局可达但模拟不推进 + 环在对局内不翻转）、E-0206 增补（CGameUI 构造成功/入局后阻塞）、E-0008 增补（屏 17 在对局中的语义=glue 无屏属正常，而非"装载失败回落"）。

## 12. 收口：本机运行期能力边界（2026-11-13 17:30，用户裁决=不放行可见对照）

**用户裁决**：不做「窗口在屏」短时对照，**停在构造级结论**。故 §11 的阻塞根因不做终裁，本机运行期能力以「构造级」为上限登记。

### 12.1 本机能观测到什么（可复用，均为只读探针）

| 层 | 能力 | 锚 |
|---|---|---|
| 屏相位 | 直读当前屏枚举/屏对象 | `DAT_6fbe5384`→`+0x180`/`+0x184`（2 菜单/4 单机/5 Skirmish/1 Loading/17 无屏） |
| 控件 | 焦点控件名、屏内帧树、列表条目与选中态 | `DAT_6fbb9d98`→`+0x160`；屏对象 BFS；`box+0x1E8/1F0/1F4`+`payload+0x150` |
| 驱动 | 键盘导航（TAB/ENTER/UP/DOWN）可完整驱动到开局 | PostMessage（**SendInput 在本环境到不了游戏**） |
| 对局 | CGameUI 是否存在与身份 | `DAT_6fbe6350` + RTTI `. ?AVCGameUI@@` |
| 对局 | 镜头管理器/小地图/quickpos 对象存在性 | `CGameUI+0x254`/`+0x3BC`/`+0x24C` |
| 对局 | 暂停/模态状态位 | `+0x25C`/`+0x260`/`+0x22C` |
| 进程 | CPU（进程级/线程级）、退出码、窗口集合、录像文件尺寸 | — |

### 12.2 本机观测不到什么（边界，勿反复试探）

> **2026-11-13 17:01 复核：本节第一、二条在「确认已入局」前提下重测，结论成立（见 §13.2）。16:50 曾据「可能根本没进对局」将两条标作废，该作废已撤回。**

- **对局内世界推进**：CPU/录像/对象区段/按键四项一致显示不推进；离屏条件下载荷不可判定是"渲染挂起"还是"需真实输入"，**不再在本机追这条**。
- **对局内输入**：DirectInput 路径，PostMessage 无效；SendInput 因跨进程焦点不可得而落空。
- **帧内容**：recorder 裁剪到窗口在完全离屏时按设计拒执行（§8 事实 A），K2 帧面仍归他机。

### 12.3 待取证窗登记（三条增补，按证据强度排序）

1. **E-0008 增补（强）**：屏 `0x11` 在对局中的语义 = **glue 无屏属正常**，不是"装载失败回落"。证据：CGameUI 存在且 RTTI 正确、镜头/小地图/quickpos 俱在，同时屏枚举=17。此条纠正 §8/事实 E 与后续多处"卸载成无屏=失败"的推断。
2. **E-0206 增补（强）**：`-loadfile` 之外的**第二条入局路径**成立——UI 链路（Skirmish 列表 ENTER 开局）可达 **CGameUI 构造**；`DAT_6fbe6350` + RTTI 为可复用判据。附：入局后阻塞的五项读数。
3. **E-0104 增补（中，2026-11-13 17:01 改写）**：环形带在对局内**确实持续变化**（45s 内 md5 几乎每次采样都不同），故原「对局内不翻转」不成立；但**环变化不等于世界推进**——同一时刻 CGameUI 0x400 段 1s 零字节变化、录像 0B 不增、CPU 6.6%（§13.2）。⇒ 环是 glue 侧事件/记录环，其翻转只反映自身记账，不能作为对局活动面锚点；"满速环绕"原假设既不成立也无需成立。

### 12.4 排期影响

- T1（他机执行包）**必要性不变**且权重上升：帧面、对局内世界推进、K2 标定仍只能他机。
- 本机定位应固定为「**静态取证 + headless 自产程序 + 构造级运行期读数**」，不再尝试帧级/世界级验收。
- P2 纵向闭环可宣称口径按此收敛：**装载 → CGameUI 构造 → 资源与对象在位**，帧内容与世界推进标注"待他机"。

## 13. 第三轮观测（2026-11-13 16:50，离屏只读）：melee 语料 `-loadfile` 确实入局

**动机**：副本盘上本来就有 melee 语料 `Maps/FrozenThrone/(8)Battleground.w3m`（此前 e0206.md 记"本地无 melee 图"与实际不符）。§9 事实 G 对该语料的读数正是"Loading 9.7s → 屏 17 静置"，与 §11 UI 链路入局读数同构，但当时没有 CGameUI 判据可核。

**做法**：`instA` 冷启 `-window -opengl -loadfile Maps\FrozenThrone\(8)Battleground.w3m`，5ms 巡逻维持离屏（y=-30000），只读探针 0.5s 采样，全程 45s。脚本 `lf_cgui.py`（外部工作区，不入仓），读数 TSV `out/lf-bg2-20261113-165108.tsv`。

| t (s) | 屏枚举 | CGameUI | RTTI | 退出对 | 环 md5 前 8 |
|---|---|---|---|---|---|
| 1.13 | 2（MainMenu） | 0 | — | (0,0) | 04dbc66d |
| 2.27 | 1（Loading） | 0 | — | (0,0) | 04dbc66d |
| 2.84 | 1 | 491061384 | `.?AVCGameUI@@` | (1,1) | f7c8ee4f |
| 5.12 | 0x11 | 491061384 | `.?AVCGameUI@@` | (5,5) | 3cd38abe |
| 5.1–45 | 0x11 | 恒定非零 | 不变 | 持续变动 | 几乎每次采样都变 |

**结论**：

1. **`-loadfile` 是有效入局路径**：CGameUI 在 t=2.84s（尚在装载屏期内）构造完成，RTTI 身份正确，此后 45s 不消失。⇒ 事实 G 的"屏 17 静置"= **对局中**（E-0008 增补口径），不是装载失败回落。
2. **E-0228 未决⑤ 收窄**：DotA 9/9 装载失败属**语料侧**（w3x/版本/重制相关性），非 loadfile 机制缺陷；melee w3m 一次成功。
3. **§12.2 第一、二条当时暂标撤回，17:01 已恢复**（详见 §13.2）：
   - "对局内环形带不翻转"——本轮 45s 内环 md5 连续变化、退出对同步递增，原因是此前 DotA 场景**根本没进对局**。但环翻转**不等于世界推进**（§13.2：录像/区段/CPU 三项全零），E-0104 增补口径按 §12.3 第 3 条重写。
   - "世界不推进"——本轮未采 CPU / `TempReplay.w3g` / CGameUI 区段差分，当时不能沿用；17:01 补采后**成立**。
4. 屏相位口径加固：`2 →(0.7s) 1 →(2.9s) 0x11` 且 CGameUI 存在于屏 1 期间——即**装载屏与 CGameUI 构造重叠**，此前把"屏 1 只属 glue 装载"理解过窄。

## 13.2 装载后四读数（2026-11-13 17:01，同一跑内完成，`out/lf4-20261113-170101.tsv`）

CGameUI 出现 8.5s 后采样（`pid` 冷启后第 2 次，堆地址属另一轮）：

| 面 | 读数 | 判定 |
|---|---|---|
| `TempReplay.w3g` | `0B → 0B`（间隔 3s） | 未开始记账/未开局 |
| 线程 CPU（51 线程，5s） | 合计 `0.33s`≈**6.6%**，top1=0.297s | 主循环空转 |
| CGameUI `0x400` 段 1s 差分 | **0 字节** | 对象冻结 |
| ESC | 模态 `+0x1b4` 不变、CEscMenu `+0x228` 不变、暂停旗 `(0,0)` 不变 | 输入未到 |
| 方向键 ← / → | 镜头管理器 `0x80` 段各 **0 字节** | 输入未到 |

**结论（本机边界定稿，不再本机追）**：

1. **对局构造成立、世界初始化未完成**：CGameUI 身份与三对象域俱在，但四项活动面全零 ⇒ 链条断在「构造完成 → 世界开始计时」之间，不是断在 UI 或装载。
2. **§12.2 第一、二条恢复有效**，且现在是在「已确认入局」前提下测得——此前"可能压根没进对局"这个令旧结论可疑的变量已被排除，可信度反而更高。
3. **本机能力上限仍为构造级**，精确表述应改为：**已确认入局前提下的构造级**（能证到 CGameUI 构造与对象在位，不能证世界推进）。
4. **E-0228 未决⑤ 的收窄仍然成立**：DotA w3x 装载失败 / melee w3m 装载成功并进入对局——语料侧差异，非 loadfile 机制缺陷。
5. **未测项（留档，本轮不做）**：主线程栈最新帧（需与装载同进程采样，宿主回收子进程使二次进入不可行）、`-loadfile` 换用第三张地图（副本只有两张）、窗口在屏对照（用户已裁决不放行）。

**用户裁决（2026-11-13 17:02）**：不再跑 war3。本机运行期实验到此为止，后续只做静态取证 / 落码 / 文档账本。

## 14. T3 纵向一刀·窗 1 交付（2026-11-13 17:35，`glue::ingame`）

T3 原计划「窗 1 = 装载 → CGameUI 构造」。本轮把它落成可断言的相位机，而不是继续横铺静态表。

| 项 | 交付 |
|---|---|
| 模块 | `crates/war3/src/glue/ingame.rs`（新）+ `tests/ingame_e0008.rs`（3 测） |
| 相位 | `Glue → Loading → WaitWorld → Live`，离场侧 `Ending → ScoreScreen → BackToGlue` |
| 推进源 | 显式事件（`dispatch`/`enter_loading`/`construct_ui`/`enter_no_screen`/`world_start`/`end_game`/…）+ **采样回放** `absorb(&Sample)` |
| 口径复用 | `Sample::from_reading` 内部走 `gameui::judge`，**不另立判据**；`objects_ready` 沿用三域口径 |
| 实测回放 | `OBSERVED_LOAD_TO_GAME` = §13 四读数（1130/2270/2840/5120ms），回放终态 `WaitWorld`，`ui_built_during_loading == true`，痕 `[2, 1, 0x11]` |

**三条硬约束（写进类型，不靠注释）**：

1. `0x11` 不判失败——`Phase::is_failure()` 恒 `false`；入局只能靠 CGameUI 身份，不能靠屏号。
2. 采样跳步必记——首采即 CGameUI 在位时产 `Step::SkippedLoading` 并置 `ui_built_during_loading = false`，**不许把「没采到」当「没发生」**（§10 误判原型）。
3. `Live` 不自行置入——`world_start()` 要求 `objects_ready`，而 §13.2 四读数全零 ⇒ 本机终态只能停在 `WaitWorld`。

**对 T3 的排期影响**：窗 1 的「装载 → CGameUI 构造」这一段已具备可判定模型，后续 HUD 一帧出图（窗 2）可直接以 `Phase::WaitWorld` 为输入态，接缝明确。**可宣称口径不变**：结构级，不得写成「对局已还原」。

**下一段建议**：① `Phase::Live` 的三域就绪时序仍需他机；② 窗 2 = HUD 帧树 → 一帧发射（依赖 `framedef`/`hudframes`，接口在 `FrameArena`，需先定接缝）；③ 或继续 P2 之外零阻塞面（`matrix.md` 未开发条目批量静态）。

### 14.1 装载屏补口（同阶段，2026-11-13 17:50）

上节落码后立刻发现一个**清单漏洞**：`screenmgr::SUPPORTED_SCREENS` 只覆盖 13 屏，而 `1=Loading`（装载屏）**既不在首批、也不在扩屏段，且未被写进「未扩屏」清单**——24 − 4 − 9 = 11，而「未扩屏」只列了 10 屏。装载屏恰是 P2 纵向路径必经环节，不补则 §14 的 `Phase::Loading` 在运行期无法落地。

- 扩入依据（比多数屏更强）：E-0102 `events::SCREEN_EVENTS[1]` = `class=CLoading` / `frame_def=Loading` / **`registrations = &[]`**（槽55 预载链不注册按钮，E-0064）＋ 槽3 `Slot3Cases::NoSwitch`（**体在档** `0x6f2d1f00` 但无 switch case，非 `NotInvestigated` 占位）；进度条本体归 E-0193。零按钮、零 case，行为面是 24 屏里最小的一个，**无需新取证**。
- 支持域 13 → **14 屏**（新批次常量 `LOADING_BATCH`，不改 `EXTENDED_BATCH` 语义）。
- 测试：新 `tests/screenmgr_loading_e0008.rs` 6 测（含纵向串联：真建屏 2/1 + 真切屏 + `ingame` 相位机判 `Loading`）；既有 `screenmgr_ext_e0008` 两处 13 硬编码改为 14（`screen_root_names_registered_all_13` → `_all_supported`）。
- **口径**：装载屏「能建、能切、无 case」是结构级事实；**装载进度值生产方仍未证**（E-0193 沿留），不得写成「装载流程已还原」。

## 15. 清单域闭合审计（2026-11-13 17:55）

§14.1 的漏项不是偶发：它的成因是**清单只写在注释里，漏一项没有任何东西会报错**。本节把同类风险扫一遍，并把静态清单升级为可测不变量。

### 15.1 扫描面与判定

扫的是「支持域/覆盖域」型常量——即**聚合清单 ⊇ 成员清单并集**且全集可枚举的那些。共 11 组：

| # | 聚合面 | 成员面 | 判定 |
|---|---|---|---|
| 1 | `SUPPORTED_SCREENS`(14) | `FIRST_BATCH`(4) ∪ `EXTENDED_BATCH`(9) ∪ `LOADING_BATCH`(1) | ✅ 和相等，本次补**集合**相等与全集闭合 |
| 2 | 24 屏全集 | 支持 14 ⊎ 未支持 10 | ⚠️ **未支持清单此前只存在注释** → 落为 `UNSUPPORTED_SCREENS` |
| 3 | `case_for_screen` 覆盖面(9) | `EXTENDED_BATCH` | ⚠️ 覆盖面只能从 `match` 臂读出 → 落为 `ROUTE_SCREENS` |
| 4 | `builders::BUILDERS`(24) | `vtables::SCREEN_VTABLES`(24) / `events::SCREEN_EVENTS`(24) / `SCREEN_SLOT3_CASES`(24) | ✅ 长度已有；本次补**逐槽 index + 名字**对合（防错位） |
| 5 | 槽3 号集 17 屏 | `cases::*_CASES` 语义表 12 屏 | ⚠️ 两个域长期混称（events.rs 注释写「22 屏」）→ 差集写成算术 |
| 6 | `gameui::DOMAINS`(15) | `gameui::domain::*`(15) | ⚠️ 无闭合断言 → 本次补 |
| 7 | `LAZY_DOMAINS`(4) | `DOMAINS` 子集 | ⚠️ 只断言长度=4 → 本次补「∈ DOMAINS ∧ kind=Object」 |
| 8 | `fdf::registry` 39 槽 | `TYPE_CTOR_ROWS` 33 + SIMPLE 运行时 id 6 | ✅ 已有（33 行 slot 0..=32 逐行断言） |
| 9 | `strpool::GLUE_FRAME_REGISTRY`(42) | `GLUE_FRAME_COUNT` | ✅ 已有 |
| 10 | `strpool` 125 条整片 | 76 + 14 + 35 三段 | ✅ 已有逐条 C 串对合 |
| 11 | `cases::ESC_*_CASES`(3 表) | 对局内 ESC 面板 | ✅ 不属 glue 屏域（**不是**屏 case 表，勿并入第 5 项） |

### 15.2 落码

`crates/war3/src/glue/screenmgr.rs` 新增三张常量（纯登记，零行为改动）：

- `ALL_SCREENS: [u8; 24]` —— 全集基准面（= `BUILDERS` 物理序）。
- `UNSUPPORTED_SCREENS: [u8; 10]` —— `[10,15,16,17,18,19,20,21,22,23]`，逐屏附未扩理由。**这是把 §14.1 那类漏项变成永久可测的关键**：以后新增屏或漏登记，闭合等式直接挂。
- `ROUTE_SCREENS: [u8; 9]` —— `case_for_screen` 的实际覆盖集（= `EXTENDED_BATCH`），把「支持域 14 ≠ 查表域 9」显式化。

新测 `tests/screenmgr_closure_e0008.rs` 7 个，全绿：

1. `all_screens_matches_builders_table` —— 全集 ↔ 构建器表 24/24。
2. `supported_and_unsupported_partition_all` —— 互斥 + 并集=全集 + 14+10=24。
3. `unsupported_screen_names_registered` —— 10 屏号↔名对合。
4. `build_gate_partitions_exactly` —— 24 屏逐屏过门：14 建、10 拒，且被拒屏不留对象。
5. `route_domain_matches_lookup_table` —— **自动探测** `case_for_screen` 覆盖面（24 屏 × 0x40 号带宽）与 `ROUTE_SCREENS` 相等；外加首批三屏「有表但不进查表」、Title/Loading「全带宽无表」负证。
6. `four_screen_tables_agree_on_index` —— 四张 24 表逐槽 index + `frame_def`/`class` 跨表对合（防「错一位」）。
7. `case_table_domain_vs_slot3_number_domain` —— 语义表 12 屏 = 支持域 − {0,1}；号集 17 屏 − 语义表 12 屏 = **{10,15,16,19,20}**（有号无语义，全在不支持域）。

`tests/gameui_e0165.rs` 追加 2 测：`domain_table_closed_against_constants`（15↔15，偏移唯一）、`lazy_domains_are_object_hosts`（4 ⊂ 15 且必为对象域）。8/8 绿。

### 15.3 顺带修正的注释算术

| 位置 | 原 | 改 |
|---|---|---|
| `screenmgr.rs` 模块头 | 「余 11 屏仍显式 UnimplementedScreen」 | 「余 10 屏」（§14.1 后 24−14=10 未同步） |
| `BuildError::UnimplementedScreen` doc | 「非首批屏（余 20 屏登记沿留）」 | 「屏不在支持域（24 屏里未扩的 10 屏）」 |
| `events.rs` `SCREEN_SLOT3_CASES` doc | 「22 屏槽3 case 集」 | 「24 屏形态：17 Known + 7 NoSwitch」（22 无出处，与表实况矛盾） |
| `glue_events_e0102.rs` 断言注释 | 「22 屏 Known + Title 未投 + 6 屏 NoSwitch = 17 无表、7 有表？」 | 17+7=24 闭合等式，并说明 7 屏不是「未查」 |
| `font_atlas_e0224.rs` / `screenmgr_ext_e0008.rs` / `preview_runtime_e0008_e0094.rs` | 「13 屏支持域」×4 | 14 屏 / 「支持域全表」（§14.1 后未同步） |

### 15.4 仍未机械化（登记不猜）

- `overrides` 的「21 屏 × 57 槽族」是 E-0064 同位对表**事实面**，不是支持域，无聚合常量可闭合。
- `slot55` 四屏对表（E-0166 三屏 + CLoading）同理，属证据面。
- `events` 的 54 条命名注册对按屏分布（13 屏）——已有逐条静态表与逐屏 `SCREEN_EVENTS`，但「某屏应有几条」没有独立源可对，留作事实面。
- `audio` 24 描述符 → 17 槽的槽利用率：描述符 `+4` 可为 -1（无音频），利用率不是恒等式，不宜强断。
