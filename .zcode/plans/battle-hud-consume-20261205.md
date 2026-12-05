# HUD-W 任务记录：E-0333 落码契约 H1–H21 消费（对局 HUD 资源条／小地图换算／肖像·信息条）

- 窗口：HUD-W（纯消费写码窗，对局线；派工档 `.zcode/plans/parallel-development-prompts-20261205c.md` 第十二批）
- 开工：2026-12-05 夜；零 REA job、零 War3.exe 启动、零探针改动
- 状态：**已收班**（A／B／C 三段同窗落码、各自先红后绿，合为一刀提交——新套件与声明行三段共用，按段拆分须拆测试文件，不拆；对局台账 R106，节位在先落的 R107 之前）

## 一、目标

逐字消费 `docs/evidence/e0333.md`「落码契约」H1–H21：

- A 段 H1–H9（Q1 资源条读数链→文本帧写方）：落到 `game_hud` 资源模型并与 `bin/game_client/session_hud.rs` 现有读面衔接
- B 段 H10–H15（Q2 小地图换算）：纯核
- C 段 H16–H21（Q3 肖像·信息条）：纯核

验收向量＝六摘要（`evidence/summaries/e0333-{hudres,minimap,portrait}_{emu,static}.txt`），预期值从摘要机械解析；探针 `evidence/parsers/probe_e0333_*.py` 为转录依据（可复跑，不改）。

## 二、开工核对

- `git log -3 --oneline`：`94438d9a`（E-0333 新登）→ 开工后邻窗推进 `2343135f`（E-0334 纯文档）→`3b159791`（R103）→`3b0ec476`→`e4eac14d`（菜单缺陷窗：frameui／menuflow，与本窗文件面零交集）→`81752543`／`47076e40`／`8d5d77ab`（UANIM-2）→`3c8a86f4`（R105 INPUT-EV2，23:21）→`a9e3daa7`（INPUT-EV2 提交后自纠，23:30，纯文档）→`3466dde8`（R107 HUD-EV2 纯取证，00:18，纯文档）→`ccf5be0c`（M-TEXT2-W：`render/frameui`／`font`／`glue`／`menuflow`，与本窗文件面零交集）→`520e5c47`／`35f9535a`／`ee0e669a`（00:20–00:21，纯文档）→`a7ffa4d2`（R108 UANIM-EV2 纯取证，00:37，纯文档）→`031ffd59`／`80da8693`（00:38–00:41，纯文档）。收班前重读 AGENTS.md 用户令段无新令（最新仍为 `07ec75a9`「多窗口开发不要全量跑」）。
- 隔离树基点：首建 `git archive 94438d9a`；重归档到 `8d5d77ab` 取首轮读数；提交前 HEAD 前移（含 M-TEXT2-W 的 crates 面改动）→ **二次重归档到 `ee0e669a` 重取全套读数（第八节数字即此基）**；其后至 `80da8693` 的提交 `crates/` 逐字节相同（提交序列内再核，变了即重取数）。
- 目标二进制：Game.dll 1.27a sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（六摘要首行 `[PASS] Game.dll sha256 = 基线`；测试侧 LF 归一 sha256 身份钉六摘要）。
- 三 emu 探针 `--check` 与在档摘要逐字节一致；`uc_emu32 --selftest` 10/10 PASS。
- 六摘要 LF 归一 sha256（身份钉；提交前对 HEAD 复核逐一相同——同日增补未改六摘要）：
  - hudres-emu `a21d8f341b7c89a5358881c83865aab9f16e2b43c8e73fbc39447af0a3a63f09`（PASS 68）
  - hudres-static `164bae17d257bfc97c6a3ebacc8a9634043e0e426fb1cf31747030cf7674a6ad`（PASS 78）
  - minimap-emu `9a4b265c792ef7131aeb11e7794a9487b0f5b33f1e4f87c167f6733a99a773c8`（PASS 12）
  - minimap-static `1d4c4e7c3883cd28df90a8e37156ae35d26c939854fe963f951a50c09c0fbb94`（PASS 21）
  - portrait-emu `e30b851e0d773fdf0ba4dfbc51dbf60079d0f0de69172a481577d337ccd9ead2`（PASS 13）
  - portrait-static `edd3a544d7421acaf31199aa44790af2545be522e5f4fef5255b89f7976eead0`（PASS 34）
- 隔离树：`.local/hud-w-20261205/tree/`＋testdata Junction＋独立 `CARGO_TARGET_DIR`；纯 HEAD 基线 native 覆盖审计三基均 `AUDIT_EXIT=0`／15 passed／表 55 行（`base-audit.log`@`94438d9a`、`run2-base2-audit.log`@`8d5d77ab`、`base2-audit.log`@`ee0e669a`）。

## 三、证据 ID 与依赖

| 证据 | 用途 | 本窗关系 |
| --- | --- | --- |
| E-0333（`docs/evidence/e0333.md`＋六摘要＋六探针） | H1–H21 契约、K1–K5 勘误候选、未决八条 | 唯一被消费面；同日增补节（R107，`3466dde8`）契约 C1–C6／K6–K7 已落库未消费（后续刀入口） |
| E-0209 | 对局 HUD 骨架（层 4c／槽 3 事件） | 只引不重取；回归套件域 |
| E-0255 | 资源条增补一～四、消费注记、HUD-EV 指针增补（五条勘误候选指针） | 只引不重取；产品侧被推翻读法按 E-0333 K3 定性改注 |
| E-0314 T 系列／E-0245／E-0264／E-0311 Q6／E-0328（R63 Q2） | 上游格模型／观察者环缓冲 | 只引不重取 |
| E-0256／E-0258（`world_runtime/economy.rs`） | 产品侧格偏移读面（+0x110/+0x120 维护费率、+0x90 食物占用） | 与 E-0333 ① 一致，直接复用不重写 |
| E-0250（`world_runtime::softfloat`）、E-0257（`attack_tail_slots::{hash_4cc, FourccUiDefCache}`） | H16 三原语、H21 哈希与桶缓存 | 只消费不改（零重转录） |

资源／REA 依赖：无新 job；无新资源解析（Misc `FoodCeiling`／`UpkeepUsage` 两键的地图侧解析面缺口见未决 ③）。

## 四、证据契约（写码前先立；落点＝`crates/war3/tests/battle_hud_e0333.rs`）

每条＝契约原文要点＋验收摘要节＋落点模块。

| 契约 | 要点 | 验收 | 落点 |
| --- | --- | --- | --- |
| H1 | 格＝容器+0x40+idx×16；黄金／木材＝trunc0(raw/10)；食物占用＝原值；`FUN_6f1c3360` idx∈{1,2} 再 /10 否则原值 | hudres-emu §1 | `game_hud/resources/read_chain.rs` |
| H2 | 食物上限＝min(供给格+0x80, 上限格+0xa0, 全局上限)；全局上限＝地图 `FoodCeiling` 钳 [1,300] 否则缺省表 `0x6f951e90`=[90,100] 按行选择子（1→行 1，其余→行 0）；哨兵 −1 缓存 | hudres-emu §2 | `game_hud/resources/food_cap.rs` |
| H3 | 阈值表十元（缺省 `0x6f951e40` 两行；idx≥10 ⇒ 0 且不装填；两源 A 优先 B 回落逐下标越界补 0）；档位循环比较；文案查表链**只落枚举输出不落键名串**（未决⑥ 红线） | hudres-emu §3–§5 | `game_hud/resources/upkeep.rs` |
| H4 | 读数站门＝本机容器 OBSERVER 格（+0xf0）；`"%u"`／`"%u/%u"`；占用>上限 ⇒ `0xffff0000` 否则 `0xffffffff`；上限 0 ⇒ 仅占用；悬停旗＋维护盖 ⇒ tooltip 重建触发（构建体阻塞） | hudres-emu §7 | `game_hud/resources/stations.rs` |
| H5 | 六键绑定表（绑定体／分发码／键／解绑体／监听槽）；kind→站（0 黄金、1 木材、2/3 维护、4/5 食物、6/7 无且返 1）；`[+0x150]` 槽位、同槽早返、换槽先解绑；首 tick 布防广播一次、无逐帧累加 | hudres-emu §8、§10 | `game_hud/resources/chain.rs` |
| H6 | setter（amt=0 即返；非 0 ⇒ 点击音→槽累加→全局累加→整数写帧）；钳制臂（先下界后 cap；kind 2 无动作返回 1）；复位；累加域清零 | hudres-emu §6 | `game_hud/resources/alliance.rs` |
| H7 | 置位／清位式、变化才尾调；四态选板四分支＋隐旧显新＋引用计数；`[+0x1bc]==0` 先预建；能力位 0x10／0x40 子帧显隐；无 0x20 的清理 | hudres-emu §11 | `game_hud/backdrop/four_state.rs` |
| H8 | 文本帧状态色四色槽选择式＋灰度式（0x97／0x4d／0x1c） | hudres-emu §12＋static §3i 字节钉 | `game_hud/backdrop/text_color.rs` |
| H9 | 盖 +0x5c／+0x60 事件码 5／6、偏好门 0x2a、进入需 CGameUI +0x1ac 非 0、离开清悬停旗；`FUN_6f3b4720` 三字段 | hudres-emu §9 | `game_hud/resources/hover.rs` |
| H10 | 三叶（矩阵乘／向量变换／点累加）float32 逐次舍入次序照指令 | minimap-emu §1–§3 | `game_hud/minimap.rs` |
| H11 | world→pixel＝apply(M(+0x750))＋ping 钳制（px [+0x648],[+0x650]；py [+0x644],[+0x64c]；无序不钳）；(u,v)→world 用 M(+0x72c)；相机目标无钳制 | minimap-emu §4、§5、§7 | 同上 |
| H12 | 视口四角 | minimap-emu §6 | 同上 |
| H13 | alpha 脉冲 `t′`、`cvttss2si` 取低 8 位、`alpha<<24` | minimap-emu §9 | 同上 |
| H14 | 拖拽事件块八元 | minimap-emu §8 | 同上 |
| H15 | ctor 渐变表 256 项；`[+0x1a0]=2`、`[+0x1b0]=2` | minimap-emu §10、§11 | 同上 |
| H16 | 软浮点三原语（**禁以 IEEE 除法替代**）＋`life_frac` | portrait-emu §1–§4 | `game_hud/portrait.rs`（三原语复用 `world_runtime::softfloat`，零重转录） |
| H17 | HP 文本色段 | portrait-emu §5 | 同上 |
| H18 | 肖像 SetUnit 门序与调用序 | portrait-emu §10（摘要行自称 12 例、实列 13 名——取 13） | 同上 |
| H19／H20 | 按索引取 Detail 帧／Detail 切换 | portrait-emu §7、§8 | 同上 |
| H21 | 外观定义查表 | portrait-emu §9 | 同上（哈希与桶缓存复用 `world_runtime::attack_tail_slots`，零重转录） |

## 五、范围与红线（照任务书）

- **H3 红线**：维护文案查表链键名常量未取证（E-0333 未决⑥）——不落任何键名字符串；只落阈值表／档位计算与「选了哪一路」的枚举输出；套件内源码红线断言（`upkeep.rs`／`stations.rs` 全文不含 `"UPKEEP_"`）。开工时在途取证窗（HUD-EV2）的四把键名未登记——本窗不消费在途件；其增补于收班前落库（R107 `3466dde8`，契约 C2），本窗任务书＝原契约 H1–H21，仍未接入——键名映射留后续刀（接入时同步改源码红线断言）。
- **H16 红线**：「安全除」禁以 IEEE 除法替代——`life_frac` 路径无 IEEE `/`。
- **屏上发射阻塞分支**（未决④⑤⑥）：小地图绘制管线、肖像模型装载链与条几何、tooltip 构建体——B、C 段不造任何屏上 quad／占位 UI；A 段文本帧写方按 H4／H5／H8 落模型，屏上文本发射现有帧域无承载 ⇒ 只登记所需输入输出，不造帧（登记见 e0333.md 消费注记）。三处取证输入其后由 R107 增补（契约 C1–C6）补齐，本窗未消费。
- 被证据推翻的读法不得作前提：K1（`FUN_6f1c3360` 非单调转发）、K3（E-0255 四处）。
- 他档原文（e0255／e0209／e0196／e0213／e0259）一律不改，只在消费注记处置表定性。
- 不碰清单：`world_runtime/unit_anim/**`、`world_runtime/unit_attrs/**`、`render/**`、`bin/game_client/{windowed,frame_run,headless}.rs`、`script_runtime/trigger_host.rs`、`script_runtime/tick_exec*`、`world_runtime/boolexpr/`、`world_runtime/player_trig_geom/`、`menuflow/**`、`render/atlas*`、`render/frameui/`、`font/`、`fdf/`、`render/terrain_*`、`glue/seqreq.rs`、`tests/zz_tmp_caret_probe.rs`——全部未触（`git status` 逐件核）。

## 六、实现范围

- 新子模块：`game_hud/resources/{read_chain,food_cap,upkeep,stations,chain,alliance,hover}.rs`、`game_hud/backdrop/{four_state,text_color}.rs`、`game_hud/minimap.rs`、`game_hud/portrait.rs`。
- 接线行：`game_hud/resources.rs`（声明＋re-export＋K1／K3 产品注记改；`ResourceReadout` 增 `observer: Option<bool>`、撤 `result`／`cover_local`／`game_over_armed`；新增 `game_result_code`）、`game_hud/backdrop.rs`（声明行＋模块文档旧句划线改注）、`game_hud.rs`（声明行＋模块文档旧读法句）、`bin/game_client/session_hud.rs`（腿二门注记；腿三判据改本机槽 state 0 原值读＋工程判据；`HudWiringReport` 增 `result_code`；结构化行 `HUD-WIRING` 读数段增 `observer=on|off|n/a`、增 `result=` 段、撤 `result=／armed=／cover-local=` 三项）。
- 测试：`crates/war3/tests/battle_hud_e0333.rs`（28 测）；`game_hud_session_e0255.rs` 被推翻锚三处逐处注明依据后改，其余断言保持。
- `world_runtime/misc_ui_flow/world_aux.rs`（PingMinimap）：未动（见未决 ⑦）。
- 本窗自纠（测试抓出）：C 段 SetUnit 重装段漏记门取帧 op（存 wrapper 后先 `FUN_6f0a3300(this)`）——h18 红后补齐；h16 偏差环不等组数 504≠502——探针 `mx`／`life` 为未收窄双精度、IEEE 参照为有理数精确商单次舍入，按 f32 转录致差，改按探针读法后吻合；测试侧摘要解析锚五处取错 token（锚尾含 `0x`／键内嵌 `FUN_`／static 同名行不唯一）逐处改锚。
- 收班前改注：同日增补（R107）落库后，`upkeep.rs`／`portrait.rs`／`resources.rs`／`minimap.rs`／套件里被其过时化的十处注释（「键名未取证」「`'lga+'` 语义未证」「行选择子上游未证」「tooltip 构建体内部未证」）改成「增补已取证、本窗未消费」（`fix_stale_notes.py` 逐锚断言恰 1；注释与一条断言消息，行为零改动）。

## 七、未决与未接项（证据洞登记：地址＋所需输入输出；不投 job、不猜值）

1. H3 文案键名常量（E-0333 未决⑥）——行为码零键名串；所需＝四键的 `.fdf`／本地化键真名来源地址。**其后已由 R107 增补 C2 取证**（四键构造、查表 `FUN_6f090b00` A／B 两串表、键值原文 `UI\FrameDef\GlobalStrings.fdf`／`InfoPanelStrings.fdf`）——本窗未接入，后续刀。
2. 缺省表行选择子 `[0x6fb592f0]` 的上游语义（写方 `FUN_6f029470`）与两源 A／B 对应的注册表对象身份——上游其后由 R107 增补 Q-C 取证（回放检测＋源序号），本窗未转录，模型仍取显式输入（`row_selector: i32`、两源 `Option<&[i32]>`／`Source`）；两源对应的注册表对象身份仍未证。
3. 地图侧 `UpkeepUsage`／`FoodCeiling` 列表的解析面缺口：`hero/xp.rs` 仅解析 `FoodCeiling` 单值、无 `UpkeepUsage` 列表解析面；既有 `world_runtime::economy::food_ceiling(default, custom)` 的缺省档与自定义值均为显式单值输入——E-0333 H2 现给出缺省表内容 [90,100]、行选择子规则与空列表 ⇒ 1，两模型并存（`economy.rs` 不在本窗文件面，未改；接线归 economy 归属窗）。
4. 小地图（未决④）：基矩阵构建与合成段、点击体／相机移动体——其后由 R107 增补 C4–C5 取证（本窗未消费）；仍无证据＝u/v 产生方与布局帧树派发者、`FUN_6f0d2370` 转录与裁剪语义、Draw 调用序执行台、绘制管线语义——B 段只落换算纯核。
5. 肖像（未决⑤）：装载链 `FUN_6f3b2ce0`、`'lga+'` 解析体 `FUN_6f037350`、相机通道回调体、选择变化→脏标志调度链——其后由 R107 增补 C6／Q-B 取证（本窗未消费）；仍无证据＝肖像文本刷新门与条几何、变体查询 `FUN_6f46f440` 内部、SetUnit `+0x260` 忙位写方——C 段 SetUnit 的装载／取帧／上色／显隐均以调用记录（op 序列）表达，不造帧。
6. tooltip 构建体 `FUN_6f3ac2c0` 内部（未决⑥）——其后由 R107 增补 C1／C3 取证（四盖分派、税率环、尾段、观察者路；`6f356f30`＝回放观察槽切换体、`6f359b30` 转发），本窗未消费，仅落触发条件；分发器跳转表项 5／6 的站归属、格式文本写站 `FUN_6f0c1020` 契约（屏上文本发射所需）仍缺。
7. `world_aux::MinimapState::ping` 的 H11／H13 衔接：现只记实参（16 槽环缓冲）；基矩阵与 u/v 来源未接入（未决④余量），接线无从给定输入 ⇒ 本窗不动该文件。
8. 联盟槽显隐臂（§13）与对话框刷新（§14）：E-0333 已证但未列入 H 契约（H6 验收＝§6）——本窗不消费，留后续刀。观察者原语（`FUN_6f056af0`／`6f056e00` 惰建表结构）不在 H5 契约清单——绑定／解绑以 op 记录表达，表结构不落。
9. 产品承载登记（非本刀面）：OBSERVER 格 state 11 未入 `session_hud::CONSUMED_STATES`（车道快照下观察槽覆盖时读数＝结构化缺席）；`tick_exec::verdict_cell`（+0xf0，旧名「胜负布尔格」）与 state 11 的接线归 E-0255 归属窗；E-0255 增补A 锚 `AGILE_RESULT_CELL_OFF=0x0`（读站 `LEA ECX,[容器+0x0]` 直形）与状态格公式 `+0x40+16·idx`（GAME_RESULT ⇒ +0x40）的张力——产品常量未改，归 E-0255 归属窗；结果码腿三投影判据＝工程判据（投影时机未证 E-0209 未决①）。
10. E-0333 契约句与摘要向量的两处口径张力（落码取摘要向量＝真字节；进消费注记）：
    - H3「档＝1＋#{i<10: T[i] ≤ used}」在等值边界与 §4 冲突（地图表 [10000×8]、占用 10000 ⇒ 档 1；「≤」给 9）——按探针模型循环式（`T[i] ≥ used ⇒ i+1`、零阈早停）。
    - H3「两源 A、B 合成」的具体规则摘要未明文：§3 向量定「A 有键整体取 A，否则取 B；逐下标越界补 0」（A=[7,8,9]＋B=[1,2,3] ⇒ [7,8,9,0,…] 排除逐下标回退）。
11. 消费中的新观察（e0333.md 原文未改，消费注记内勘注）：portrait-emu §10 PASS 行自称「12 例」实列 13 名；§6 偏差环双精度读法；③ 观察者路例 `'PlayerPi'` 为正文笔误（摘要＝`'PlayerNi'`）；C 段 SetUnit 门取帧记录属落码自纠非证据更正。

## 八、验证结果（定向口径；全量未跑——2026-12-05 12:15 用户令「多窗口开发不要全量跑」）

隔离树＝`.local/hud-w-20261205/tree/`（`git archive ee0e669a`＋本窗文件＋testdata Junction，独立 `CARGO_TARGET_DIR`；docs 面其后同步到 `80da8693`，`crates/` 两基逐字节相同）。代码终态（含收班前十处注释改注）在该基上整套重跑，**下述读数即此跑**；日志 `.local/hud-w-20261205/*.log`（不入库；前两轮留档 `run1-*`@`8d5d77ab` 首跑、`run2-*`@`8d5d77ab` 终态复跑）。

新套件 `battle_hud_e0333`：**28/28**（A 14＋B 7＋C 7）。先红后绿：A 段红＝`a-norun-1.log`（实现前编译错）→`a-run-10.log` 14/14；B 段红＝`b-norun-1.log`→`b-run-9.log` 21/21；C 段红＝`c-norun-1.log`（编译错）→`c-run-1.log` 23 过／5 红（h16／h18 等断言红）→`c-run-10.log` 28/28。

任务书点名回归清单（原样抄，逐项勾对；读数＝`regress-2-suites.log`／`base2-audit.log`／`after-audit.log`）：

- [x] game_hud_e0209 — 8 passed
- [x] game_hud_render_e0209 — 2 passed
- [x] game_hud_session_e0255 — 6 passed
- [x] game_hud_world_e0209 — 3 passed
- [x] hud_backdrop_e0255 — 5 passed
- [x] hud_slot3_events_e0209 — 5 passed
- [x] slot3_events_e0209 — 13 passed
- [x] hudframes_e0209 — 13 passed
- [x] hudframes_cgameui_e0193 — 3 passed
- [x] hudframes_slot3_runtime_e0209 — 15 passed
- [x] render_world_hud_combined — 4 passed
- [x] render_game_frame — 4 passed
- [x] game_host_chain_e0212_e0209 — 5 passed
- [x] game_session_pause_play_e0213_e0229 — 8 passed
- [x] world_state_e0212_e0229_e0231 — 5 passed
- [x] native_coverage_audit_e0211 — 15 passed（单跑 `--test-threads=1`；纯 HEAD 基线〔未叠本窗文件〕15 passed〔`base2-audit.log`@`ee0e669a`〕；两表 55 行逐行相同 `regress-4-audit.txt`＝IDENTICAL，对开工基 `94438d9a` 基线表亦 IDENTICAL）
- [x] evidence_index_format — 5 passed（本窗 EVIDENCE.md blob〔HEAD `80da8693`＋两行增量〕置入隔离树 docs 后复跑）

grep 取全（`tests/` 内引用 `game_hud`／`session_hud` 的差集；新基上复核引用集仍为 11 件、全在点名清单与下列三件内；逐项勾对）：

- [x] economy_harvest_e0256_e0258 — 17 passed
- [x] entry_cmdqueue_e0231 — 5 passed
- [x] world_read_units_e0253 — 5 passed

批跑合计：**20 个测试二进制 159 passed／0 failed／0 ignored**（`REGRESS_EXIT=0`），与前两轮逐套件同数。另 13 件只引用 `world_runtime::softfloat`／`attack_tail_slots`（本窗仅消费、未改这两模块：attack_chain_e0257_e0247、attack_tail_e0257r32、battle_fmod_e0330、battle_misc_ui_flow_e0328、battle_misc_ui_flow_e0328_bridge、battle_prod_attack_gather_r75、battle_unit_attrs_e0318、jass_compiler_e0211、jass_enum_rng_e0269、jass_rng_core_e0253、motion_mapdomain_e0250、motion_truth_e0250、motion_walk_e0250）不入回归集。`world_aux.rs` 未动，故 `battle_misc_ui_flow_e0328(_bridge)` 的任务书加跑条件未触发。

- lib 单测 `cargo test -p war3 --lib game_hud::`：**19 passed／0 failed**（`LIB_EXIT=0`）。
- `cargo check --workspace --all-targets`：**零错**（`CHECK_EXIT=0`）；日志里指向本窗文件的 3 条告警（`session_hud.rs` 的 `ExplicitSeed`／`explicit`／`with_observed_slot`·`result_applied` dead_code）是 HEAD 旧代码行，上一基同在、不在本窗 diff 块内。
- rustfmt：17 个触及文件单文件 `rustfmt --edition 2021`（经 `fmt_tree.py` 镜像整树后只拷回本窗文件）——首刷 13 件重排、4 件原样；注释改注后复检仍全净；行尾按字节核（CRLF 5 件／LF 12 件不变）。
- 可选门（不在仓门禁内）：rustdoc 内链与 clippy（`cargo clippy -p war3 --lib --bin game_client --test battle_hud_e0333 --test game_hud_session_e0255`）过滤到本窗新增行——首轮扫出 19＋5 条（hex 分组／needless_range_loop／manual_range_contains／needless_borrow／type_complexity／文档方括号被当内链等）全部修净；换基到 `ee0e669a` 后在代码终态上复跑：clippy 553 个告警块、rustdoc 771 个告警块中落在本窗新增行的均为 **0**（触及文件内其余告警为 HEAD 旧代码行）；两处探针逐字转录的判定式（`o_cvttss2si` 界判、h16 偏差环循环条件）以带理由的 `#[allow]` 保留原式。
- **全量未跑（多窗口令）**：`./war3rs.ps1 test`／`build`、`cargo test --workspace` 均未执行。

## 九、账目

- e0333.md 文末消费注记（追加在同日增补节之后：逐条落点／与增补的关系／红线执行／勘误候选处置表 K1–K7／契约-向量张力／屏上发射阻塞分支所需输入输出／新观察／有意口径／验证）
- `docs/EVIDENCE.md`：E-0333 行开发列「未开发」→`落码待验（H1–H21 全落 game_hud；battle R106；详档消费注记）`；E-0255 行增补列尾追加 `；E-0333勘误（K3 四处；消费处置见档）`
- 对局台账 `.zcode/plans/battle-parity-ledger.md` R106 节：按号位插在先落的 R107 节之前（R107／R108 节文字不动）
- `docs/TRACKS.md` 四处（TR-BATTLE 已落码条插在 R101 条前／E-0333 取证条尾句／台账末节索引对局行〔R106 句按号降序插在 R107 句之后〕／前沿与下一入口行句首⓪插入、旧文保留）
- `docs/matrix.md` 对局 HUD 动态面行；README 对局线句
- 提交走 `scripts/window_stage.py commit -F <消息文件> --base <HEAD>`：**六份文档一律同一 Bash 序列内自当时 HEAD blob 重建「HEAD＋仅本窗增量」**（`.local/hud-w-20261205/apply_docs.py --blobs`）——盘面六件或是过时底稿、或叠有他窗在途节（台账工作树曾另有在途 R108），不按盘面路径入库。

## 十、提交与提交后自纠

- 提交：`ebc5265d`（`feat(battle): E-0333 落码契约 H1–H21 消费刀…`；`window_stage.py commit --base 80da8693`，`files changed=24`＝17 个代码文件＋任务记录＋六份文档 blob）。提交序列内：`SENTINEL: clean`、台账核号（R105／R107 在、R106 未占）、取数基守卫（`ee0e669a..80da8693` 的 `crates/` 与构建配置无差异）、dry-run 与正式提交同树。四个 CRLF 检出形代码件按行尾守卫规则②归一 LF 入库。
- 回读核对（`post_verify.py` 31 项全过）：提交文件集＝本窗清单、零卷入；六份文档入库字节＝提交序列内自 HEAD 重建的 blob；`EVIDENCE.md` 行数 394 不变、仅 E-0255／E-0333 两行变、孤立 CR 1 不变；`TRACKS.md` 行数 +1（已落码条）、CR 数不变；台账节序 …R104→R105→R106→R107→R108，撤掉 R106 节后与父提交逐字相同；`e0333.md` 对父提交纯追加 16359 B；代码文件行尾（`game_hud.rs` 纯 CRLF 既有形，其余 16 件纯 LF）；行为码两件入库版不含键名族前缀（H3 红线）。
- 提交后守卫：隔离树 docs 取 `ebc5265d` 后 `evidence_index_format` 5/5。
- 盘面处置：`window_stage` 对 `TRACKS.md`（盘面==基点）自动对齐 blob；其余五份收到 `SKIP-WORKTREE-SYNC`——其中 `e0333.md`／台账／`matrix.md`／`README.md` 四件经 `wt_align.py`（结构断言＋「自记录指纹以来盘面未被并发改动」断言）对齐到已提交 blob（LF 件写 blob 字节、CRLF 检出形件写 blob×CRLF；台账只换本窗 R106 节、其后各节原样保留），对齐后 `git status` 四件干净。**`docs/EVIDENCE.md` 盘面未动**：它是他窗在途底稿（与 HEAD 相差 7 行——E-0229／E-0262／E-0310／E-0334／E-0335 五行为他窗在途，E-0255／E-0333 两行为本窗已入库行），后窗提交该档须自 HEAD blob 重建，不得按盘面整文件入库。
- 全量未跑（多窗口令）。
