# 后续并行开发提示词（2026-11-30 第七批）

用途：用户复制到独立开发窗口。本文件是派工建议，不代表实际认领，不启动窗口或 REA job。启动时必须重新核查最新 HEAD、证据与认领，已完成部分不重做。路径均相对仓库根 `d:\code\GameCode\war3rs`。**快照：origin/main＝本机 main＝`e397284c`（2026-11-30，已推送同步），工作树净（仅未入库的派工档）。菜单线代码面＝第 71 轮（M4 `3687539f`：CULL 承载消费刀＋三层背景层屏域扩张＋旗式勘正），聚焦验证 13 套件 110/0、`cargo check --workspace --all-targets` EXIT=0，全量未跑；最近一次全量门＝W7 隔离树 `af3246b7` 310 块 3147/0/0、build EXIT=0（第 71 轮在其后只改了菜单像素面的 `render/model3d.rs`、`menuflow/window.rs` 与测试）。**

前件＝`parallel-development-prompts-20261130.md`（第六批）：B4（对局写码 `7e5f4acd`）、W7（世界渲染写码）、M3（菜单取证 `2dde5eec`…`3c0748c8`）已落地；M3 收班后同窗续开的 M4（菜单写码 `3687539f`）也已落地。三条线现在都停在「下一刀＝取证班」，所以本批三个窗全是纯取证：零 `crates/` 触碰、不构建、不跑 cargo，可以同时开。

## 派工前须知（本节不贴给窗口）

**三份派工档未入库**：`parallel-development-prompts-20261128.md`（第五批）、`parallel-development-prompts-20261130.md`（第六批）与本文件。按 `3b38219c`（第三、四批入库）先例，可由你直接提交或随首个收班窗一并入库。

**为什么是这三个窗**

- M5 是你要的 E-0304 取证窗。E-0304 现行未决 v6 里，③（灯色超 1 的驱动行为）、⑩（雾因子求值粒度＝规范明许的实现自由）、⑭（对拍相位与同宽高比）三项静态取证闭不了；能闭的是 ⑮⑯⑪。写任务书查库时另发现一处**库内相抵**要先裁：E-0303 事实③（第 45 轮）记 Background 帧 alpha 0.5「零真读者、不施加」，E-0277 事实⑦（2026-11-18）却早已记着 CSpriteFrame 槽 11 `FUN_6f0a3680` 体内「+0x1a4 域帧→+0x1a8 float 钳制 param_1」。按证据纪律，相抵即阻塞——M5 把它列为第二问。M5 的产出决定下一把菜单写码刀（M6）有没有可落面。
- B5、W8 是对局台账 R38、世界渲染台账 w44⑥ 各自写明的「下一刀＝取证班」：两边的消费刀都已收班，证据面空着。两窗与 M5 零文件交集。
- 菜单线主阻塞不变：**你尚未目测第 71 轮包 `dc0a8189…`**（含第 69 轮水面紫闪修复、第 71 轮 CULL 与选项页背景），以及原版同相位、同宽高比机械对拍（须他机或你手动）。你目测后若报新缺陷，新缺陷优先于 M5 的既定问题——M5 任务段里写了中断处置。
- B5 有一条查库提醒已写进任务段：TRACKS 与 e0250.md 增补五沿留的「入口候选」`FUN_6f118500`／`6f1163a0`／`6f1164b0`／`6f1186c0`／`6f118740`，E-0261 事实D 早已把它们所在的 `FUN_6f118440` 定为下单尾站（布点槽阵），不是每帧步进体。入口要以 E-0261 与字节为准重定。

**本批派工前速读（未入档，仅供定位；窗口自己重证后才可引用）**

写任务书时用零桥 capstone 只读看了几段字节（Game.dll sha256 `e04d1716…0c3a`，脚本与输出在 `.local/prompts-20261130b/`，不入库）：

- `FUN_6f0a3680` 头段 `0x6f0a3690–0x6f0a36b6`：`[帧+0x1a4]≠0` 时 α 钳到 `[0, [帧+0x1a8]]`；钳后的 α 分两路——`0x6f0a36d1` 进施加体 `FUN_6f0a2300`，`0x6f0a372a` 进内容表构建 `FUN_6f0caa90(内容, α, …)`。
- `FUN_6f0caa90` → 回调 `0x6f0cb4a0` → `FUN_6f184f00`（`CALL [vt+0xc]`）→ `CSpriteUber_::Draw FUN_6f182300`：入口先把 α 交给 `FUN_6f18f030(精灵, α)`，后者遍历 `[精灵+0x1c]` 子件链、逐子件调 vt+4／vt+8（E-0223 事实②在库称「背景子件遍历」）。
- `FUN_6f186590` 首段：`[this+0x30]==0` 即 `fldz; ret 8`（媒体缺席返 0）；`DAT_6fbe548c` 写站两处 `0x6f2b10e4←1`／`0x6f2b10f0←0`（同在 `FUN_6f2b10c2`）、读站在装载器 `0x6f2eec`、setter `FUN_6f2e9180`。
- `FUN_6f76d1b0`：按 `[ctx+8]` 计数遍历 `[ctx+0xc]` 的 0x3c 步实例带，逐条调 `FUN_6f232670`／`FUN_6f1c2fa0` 后置／清 `[实例+0x38]` 位 2——是视域旗更新，不是灯链。

**并行约束**

- 三窗都不碰 `crates/`、不跑 cargo，没有构建锁竞争。唯一交集是 `docs/EVIDENCE.md`、`docs/TRACKS.md` 两份共享文档——各自只动自己那一行／那几句，提交前重取 HEAD。三本台账各归各窗（菜单／对局／世界渲染），不互改。
- 三窗都会新增 `evidence/parsers/`、`evidence/summaries/` 文件：文件名带各自 E-ID 前缀，不会撞。
- REA 共享桥预计是冷的；三窗全程零桥可行（capstone＋`uc_emu32.py`），不需要预热。你若预热了桥，三窗可把「待桥项」（Ghidra 伪码／xrefs 复采）补投，但负结论仍须两个独立通道。
- 三窗之后各接一把写码窗（M6／B6／W9）。写码窗要等对应取证窗收班后再开——M6 与 B6／W9 文件面不相交，可互并行；但同一主线内不要取证、写码同开。

**E-0305 基线作废仍生效**：第 39–68 节贴图相关像素读数不可比，以第 69 轮后为准。

## 公共纪律（不贴，在记忆里）

同第四批：公共段是项目记忆 `war3rs-window-common-prompt`，窗口任务段开头带一句引用。他机没有这条记忆，拿到他机开的窗口仍需贴全文。

## 第七批（现行；三窗可同时开）

### M5：菜单线·取证（E-0304 未决⑮⑯⑪＋Background 帧 alpha 链库内相抵＋角层光照面）

```text
你是 M5 窗：纯取证，菜单像素面——处置 E-0304 现行未决 v6 的 ⑮⑯⑪，裁掉一处库内相抵（Background 帧 alpha 0.5 的读者面），闭角层光照半边，给下一把菜单写码刀铺契约。零 crates/ 触碰、零 War3.exe 启动/attach、零 REA job（桥若被用户预热再补待桥项）。任务记录=.zcode/plans/menu-submit-ev-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

## 背景
- 第 71 轮（M4，3687539f）落了 CULL 承载消费刀、三层背景层屏域扩张、旗式勘正；用户尚未目测包 dc0a8189…。若开工前或班中用户回执新缺陷，新缺陷优先；本窗可中断，已闭项先按账目收口提交，其余沿留。
- 第 67 轮残差（全帧反超约 8%、亮面占比 1.20×、上带首格 1.23×）的候选只剩对拍相位、雾因子求值粒度、参考图分辨率/宽高比——都不是静态取证能闭的。静态侧还欠三件「承载是否有据」：
  (a) 背景模型到底由哪个站提交、三层帧与角层/Logo 条目的先后（e0304.md 未决⑮）——它决定角层画在 [MenuZFog] 施加区间之内还是之外；
  (b) Background 帧 alpha 上限 0.5 在帧路的消费链——E-0303 事实③（第 45 轮）记「零真读者、不施加」，E-0277 事实⑦ 却记着 CSpriteFrame 槽 11 体内有「+0x1a4 域帧→+0x1a8 钳制 param_1」；两档相抵，按纪律即阻塞。未裁之前「Background 层模型亮度不因帧 alpha 0.5 减半」不能继续当契约用；
  (c) 进菜单瞬态过渡（e0304.md 未决⑪）——产品首帧 dump 与原版对拍取的是不是同一稳态，取决于它。
- 产品现行承载（只读对照用）：背景渲染器开着色＋雾（menuflow/window.rs 背景支 renderer.set_scene_shading(self.menu.model_fog)），角层不着色不施雾。(a)(b) 今天不改变像素，但决定 M6 写码刀有没有可落面。

## 先读
证据档（冲突处以轮次靠后的为准；相抵那处由本窗裁）：
- docs/evidence/e0304.md：全文（事实⑪–⑱ 选灯位置、精灵基、带色格式适用域、雾门、顶点流格式；事实㉔㉗㉘ 雾设备面与运行期读数；消费注记的范围段与残差登记；增补五全文；未决 v6）。
- docs/evidence/e0303.md：事实③（Background alpha 0.5 写方与「读者面负结论」）、「勘误·事实⑭设备态极性」全节、第 70 轮增补节（事实 A–F、CULL 承载契约、未决项 1–6、勘误注记与消费注记）、「趟记录模式码」语料行（Unshaded 层数：角层四档全层）。
- docs/evidence/e0233.md：增补节（事实④⑤、消费注记、未决 1–4）与收口注记（层帧矩形＝宿主布局域满屏）。
- docs/evidence/e0277.md：事实⑦（CGlueMgr 槽 11/12/13 与「Background→角层模型带→帧树」三段序、CSpriteFrame 槽 11 代表路径、CLayer ctor）。
- docs/evidence/e0276.md：槽 11 双通道（FUN_6f76f960／FUN_6f76f9b0）与 FUN_6f7637e0 模型实例逐帧驱动两段。
- docs/evidence/e0297.md：条目分组定谳段（0x3c 带「背景首记录+角层+Logo 条目」经槽 12 走查）与 L1 执行台段（真实槽 9 绘制链 屏帧→父帧→Logo 帧 的槽 9/46/47/11→…→FUN_6f182300）。
- docs/evidence/e0295.md：增补注记五（事实⑬⑭ 帧路 FUN_6f0a2780→FUN_6f190210、aspect 宽/高勘误候选）。
- docs/evidence/e0216.md：事实③④（槽 9/11/12/13 结构行、合成编排体 FUN_6f175550 与层遍历站）。
- docs/evidence/e0223.md：事实②（FUN_6f18f030 子件遍历、槽1/槽3/槽0/槽12 链）与未决 1。
- docs/evidence/e0270.md：增补 w44 R30（FUN_6f186590 全尸＝层媒体控制原语、FUN_6f2e9660 层时长编排体、FUN_6f184260）。
- docs/evidence/e0017.md／e0021.md／e0059.md：CLayer 构造与 SetParent 插入原语、子链表头（+0x18/+0x1c/+0x78）、帧走查槽 9。
- 摘要与探针先例：evidence/summaries/e0303-devstate-cull-ev.txt（144/144）与 evidence/parsers/e0303_devstate_cull_ev_extract.py（v1.1；做派照抄：零桥 capstone＋uc_emu32 执行、双跑同哈希）、evidence/summaries/e0304-model-light-chain.txt、evidence/summaries/e0297r-updomain.txt（帧路执行台）。
- 台账与任务记录：菜单台账第 65–71 节；.zcode/plans/menu-devstate-ev-20261130.md（M3）、menu-consume-devstate-20261130.md（M4）、menu-light-chain-20261129.md（第 66–69 轮）。
- 项目记忆（与公共纪律同一目录）：war3rs-menu-m4-consume-devstate-20261130、war3rs-menu-devstate-ev-20261130、war3rs-zero-bridge-probe-lessons、war3rs-unicorn-exec-channel、war3rs-hand-copied-formulas-need-mechanical-check。
- 我方代码（只读，判承载差用）：crates/war3/src/render/model3d.rs 的 menu_effective_state／PartDepthState／set_scene_shading；render/model_shading.rs；menuflow/window.rs 的背景支与角层支。

## 要回答的问题（按值序；每问给出「可落码分支／仍阻塞分支」）
Q1 背景模型的提交站与三层帧子链序（e0304.md 未决⑮；e0233.md 未决 2、4）：
  - 三层帧（Background +0x190／TopLeft +0x194／TopRight +0x198）在胶合帧树里的位置——是 CGlueMgr 帧的子链成员（帧走查槽 9 FUN_6f099210 走的 [帧+0x1c] 表：节点 +8 为后继、+0xc 指向子帧），还是只被 CGlueMgr 槽 11 FUN_6f2d8110 按字段直接调用；挂接写方是谁（CLayer ctor FUN_6f097050 只建表头，E-0233 未决②的插入点）。
  - 一帧内的真实次序：CGlueMgr 槽 11（驱动 FUN_6f7637e0＋提交 FUN_6f139ae0）→ 槽 12（带遍历 FUN_6f76b420→FUN_6f139190）→ Background 帧三元组（槽 11 施加 [MenuZFog]→槽 12 冲刷 FUN_6f139800→槽 13 还原）→ 角层帧，谁先谁后；排进队列的模型趟到底在哪一站被画掉（两走查器只被冲刷体调用——e0304.md 事实㉛）。产出「帧×提交×冲刷」时序表（站、地址、被画条目、当时设备雾态）。
  - 相容性核对：事实㉘ 的 40 个运行期样本里，格式 2（模型批）22 样本雾恒＝[MenuZFog]、未见 [DefaultZFog] 态——与你的静态序相容还是不相容（只报相容/不相容，并给出可检验的预期）；不相容就写运行期复核配方。
Q2 Background 帧 alpha 0.5 的帧侧消费链（E-0303 事实③ × E-0277 事实⑦ 相抵）：
  - 复核 FUN_6f0a3680 头段 0x6f0a3690–0x6f0a36b6 的钳制（条件、上下界、写回；派工前速读：[帧+0x1a4]≠0 时钳到 [0,[帧+0x1a8]]，未入档，先重证），并用 uc_emu32 跑真实字节（至少：α=1.0／0.5／0.3／0.0／负数，帧 +0x1a4=0 与 =1 两档）。
  - 钳后的 α 两路去向逐站追到底（派工前速读的分流站：0x6f0a36d1 与 0x6f0a372a）：①进 FUN_6f0a2300（环境施加体：+0x140 相机支→FUN_6f190170→FUN_6f18f030 子件遍历；矩形写；FUN_6f0a1480(4) 管线）——α 是否进任何设备态／色基／趟色；②进 FUN_6f0caa90(内容,α,…)→回调 0x6f0cb4a0→FUN_6f184f00→CSpriteUber_::Draw FUN_6f182300→FUN_6f18f030(精灵,α)：Background 内容精灵的 [精灵+0x1c] 子件链是否为空、vt+4／vt+8 槽函数是什么；α 是否到达模型批的色基条目／帧字节／混合档／glColor。
  - 定谳二选一并给依据：「帧 alpha 到达模型批的某站」（写明站与式）或「帧 alpha 只进子件链、对模型批零作用」（负结论须两个独立通道：字节级调用站扫描＋执行台对拍）。连带裁定 E-0303 事实③「E-0070 的读者…属他类同偏移域或经寄存器间接」一句是否成立。
Q3 角层帧路投影 z 域与合成层遍历站的叠加（e0304.md 未决⑯；e0233.md 未决 4；e0303.md 第 70 轮未决 6）：
  - FUN_6f190000 全尸在库（E-0293②／E-0295 事实⑤：中心化正交 z∈[−500,+500]→FUN_6f1add40({1,1,−1}) 深度域映射→槽 19；视图平移 FUN_6f1ab2d0→槽 20）；正交路「视图取恒等」是前提不是已证——逐指令钉 FUN_6f1add40／FUN_6f1ab2d0 的实参与作用对象，给三层帧各自的投影×视图复合式（Background：[帧+0x140]≠0 相机支；角层：帧矩形正交支）。
  - 合成编排体 FUN_6f175550 层遍历二（E-0216④：FUN_6f0d30f0(…,z=500.0f) 装载后调层回调，帧走查在回调里跑；e0304.md 未决⑯记的调用点 0x6f175854 先核）装的 (rect,0,500)，与帧路站 FUN_6f190000 装的 z∈[−500,+500] 是什么关系：两个先后施加的投影（谁覆盖谁、槽 13 还原什么），还是不同坐标系；产品 ortho_e0233(0,1,0,1,0,500)（e0233.md 消费注记四）该不该改——给消费侧勘正候选，不改码。E-0297 增补注记六的 S12–S14 执行台断言（正交盒＝最近 bit0 祖先矩形、视图基＝恒等旋转＋平移）已在库，先复用。
Q4 进菜单瞬态过渡（e0304.md 未决⑪）：
  - 装载器尾段按键表建过渡（[0x6fbe548c] 分支 2 键/1 键）的键表内容、过渡时长与状态机推进（FUN_6f186590 flags 位域态机、FUN_6f184260 非循环余量支；E-0270 增补 R30 已有全尸判读，先复用）；[0x6fbe548c] 的写站与 setter FUN_6f2e9180 的调用条件（派工前速读的写站：0x6f2b10e4←1／0x6f2b10f0←0，未入档，先重证）。
  - 回答：进入主菜单后背景模型/角层的 alpha、可见度、序列相位在首帧是否处于过渡态；过渡多少毫秒后到稳态；产品首帧 dump（首帧 dt=0，E-0302 时间面）对应原版的哪一刻。运行期面只写配方。
Q5 角层光照半边（e0304.md「Color 偏好」消费契约第 2 条的沿留）：
  - 角层四档全层 Unshaded（shading 位 0）已入档——据此与旗式（e0303.md 第 70 轮事实 F）对拍：角层各件的组记录旗值、有效态（光照/雾/深度/剔除），逐件列表。
  - 设备态在角层绘制时刻：雾态由 Q1 的时序表给（[MenuZFog] 还是还原后的 [DefaultZFog]）；按 GL_LINEAR 式算角层 z_eye（正交恒等视图下≈模型 z，角层语料 z∈(497.9,498.6)）对应的雾因子——两种雾态下各是多少，注明取的是规范式还是真实字节；Unshaded 层的灯项是否恒零（E-0304 增补一事实⑭）。
  - 产出「角层着色/雾」消费契约（可落码分支＝产品角层支该开什么；仍阻塞分支写明缺哪个读数）。
Q6（有余量再做）：
  - ③ 灯色超 1 的驱动行为、⑩ 雾因子求值粒度：只引 OpenGL 1.2.1 规范原文条款登记为「实现自由」，不取驱动读数。
  - 运行期读点配方（只写不执行）：Q1 的时序（主菜单稳态逐样本读 [glue+0x190] 帧的 +0x124／+0x108、CFog 存现场块 +0xc0..+0xd0、设备雾期望块与 [ctx+0x228]）、Q2（Background 内容精灵 +0x1c 链头与模型批趟色）、E-0166 未决⑦ TFT 门槽52 极性、逐趟带排序指针表 DAT_6fbc6be8（条数 DAT_6fbc6ba0）。执行须用户另行批准并归他机。

## 红线
- 不猜次序、不猜 α 的去向；负结论须两个独立通道同时成立才登记。
- 读 asm 得出的式子按 2026-11-27 立规用 evidence/parsers/uc_emu32.py 跑真实字节对拍后再入档；帧类一律按 RTTI 串定名（第 70 轮坑 1）。
- 引用别档读法前把该档的增补注记与勘误候选一并读完；与产品现行接线不一致时先查清谁对（第 71 轮坑 1）。
- 运行期读数只写配方不执行；执行须用户另行批准并归他机。
- 不解释读数、不做视觉判读、不调参数、不重打预览包。不改 crates/。
- 库内相抵（Q2）未裁之前，不以任何一方为前提往下推；裁了就两档都回写（E-0303 那句由本窗写勘正候选，原文不删）。
- 代码里过时注记只登记消费侧勘正候选，留给写码窗。

## 方法
查库先行（docs/evidence/ 全文、evidence/summaries/ 与 evidence/ 下各 raw，不能只查 rawindex）。零桥 capstone（evidence/parsers/zero_disasm_cs.py／zero_disasm_func.py／zero_disasm_site.py；函数边界沿 probe_e0250e_cells.py／probe_e0250e_bodies.py 规则；零站结论用全 .text 字节扫描并留脚本）；执行对拍用 uc_emu32.py（先例：e0297r 帧路执行台、e0303_devstate_cull_ev_extract.py）。帧路执行台要挂真实 vtable 的对象：合成帧＋单节点效果链的做派照第 70 轮「门（真实字节执行）」。脚本入 evidence/parsers/，摘要入 evidence/summaries/，双跑同哈希。桥若被用户预热，再补 Ghidra 伪码与 xrefs（待桥项）。

## 产出
docs/evidence/e0304.md 文末追加增补六（Q1／Q3／Q4／Q5：事实㉜起、消费契约改订、未决 v7）；docs/evidence/e0303.md 文末追加增补节（Q2：事实③ 读者面复核与勘正候选）；docs/evidence/e0233.md 文末追加增补节（Q1／Q3 的帧树与 z 域部分，闭未决 2、4 或改述）；Q6 的运行期配方并入各问的「运行期复核配方」小节。docs/EVIDENCE.md 对应三行只改增补列 token；菜单台账追加一节（轮号按收班时末节顺延，预计第 72 轮）；docs/TRACKS.md 只动 TR-RENDER 待取证①与前沿行①里对应的那几句、TR-GLUE 待取证③里 z 域一句（若落在该域）。交付写清「可落码分支／仍阻塞分支」与 M6 写码窗入口。

## 撞面
零 crates/ 触碰。并行窗 B5（对局取证）只动 docs/evidence/e0250.md 与对局台账，W8（世界渲染取证）只动 docs/evidence/e0300.md 与世界渲染台账——零交集（各自新增带 E-ID 前缀的探针与摘要）；共享文档只有 docs/EVIDENCE.md、docs/TRACKS.md：提交前重取 HEAD，只改自己那一句、只在台账文末追加；冲突就 fetch 后重放；台账轮号撞了按先落提交保号、后到让号。

## 验证
零行为代码不跑全量；改了索引行就跑 cargo test --workspace --test evidence_index_format 并须绿。任务记录如实写聚焦口径。
```
### B5：对局线·取证（单位行走：路径带 CLrPath 族每帧步进体／再施加节拍／放置链邻位搜索与碰撞调整）

```text
你是 B5 窗：纯取证，对局线运动域——把「单位行走」的引擎步进链取证到可落码：路径带（CLrPath 族）每帧步进体、弹道再施加节拍的来路、放置链的邻位搜索与碰撞调整。零 crates/ 触碰、零 War3.exe 启动/attach、零 REA job（桥若被用户预热再补待桥项）。任务记录=.zcode/plans/battle-motion-pathev-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

## 背景
R37（5d761364，e0250.md 增补五）定谳：现行运动步进核（FUN_6f11fba0／6f11fde0／6f11ff20＋0xd019c 到期链）是弹道／驱动体的运动步进，单位行走在路径带（CLrPath 族），不以该核充当还原口径。R38（7e5f4acd）把这一口径改标落进代码与文档，并登记了三件沿留：路径带每帧步进体未转录；C16 落码后产品链在首次中途到期后逐帧再施加（静态推导，引擎节拍未证）；放置链第②步邻位搜索与第③步碰撞调整未取证、第⑤步终值未写回单位记录。R38 之后对局零提交，本任务面与 R38 收班时相同。
查库提醒（先于取证）：TRACKS 与 e0250.md 增补五沿留把「入口候选」写成 FUN_6f118500／6f1163a0／6f1164b0／6f1186c0／6f118740，但 E-0261 事实D（2026-11-17）已把 FUN_6f118440 定为下单尾站（FUN_6f118740 门→FUN_6f1163a0／6f1164b0→现目标读→FUN_6f118500(slot,&pt)×12 槽＝布点槽阵），不是每帧步进体。入口以 E-0261 与字节为准重定，不沿用候选清单；若字节与 E-0261 不符，登记勘正候选。

## 先读
docs/evidence/e0250.md：增补四的事实Y（未闭边界八项）、增补五全文（事实Z 地图域下界、事实AA 世界↔provider 换算、事实AB 装配期挂接的引擎读点、事实AC 运动组件的类与两种 provider、事实AD 施加核的静态可达面——含「单位移动订单侧」链 FUN_6f5dd230→FUN_6f11c9f0→CMoveReq→FUN_6f7737f0→FUN_6f118440 与路径带反向通道、事实AE 沿留各体、沿留清单、适用范围增补）、消费注记六（C16 二阶效应、勘正候选 20..23、未接项 1–9）。evidence/summaries/e0250g-agile-asm.txt 与 e0250g-agile-judgement.txt（判读摘要逐条指向产物行号；FUN_6f118500／6f1163a0／6f1164b0／6f1186c0／6f118740／6f661d60／6f211780／6f6afb60 的转录在产物内）。
docs/evidence/e0261.md 全文（订单验证层四站族、下单原语带 0x6f03、组件复位站 FUN_6f11da90、编队布点机械、沿留 N1..N9）与 evidence/summaries/e0261-mov-recheck.txt；docs/evidence/e0284.md（运动链 G 清单班）；按需：docs/evidence/e0257.md 增补六（四虚槽全链）、e0241.md（doo 放置记录静态面）、e0229.md（SLK/对象数据域）。
任务记录 .zcode/plans/battle-motion-ev2-20261126.md（R37）、battle-motion-mapdomain-20261130.md（R38：§2-8 C16 二阶效应、§8 未接项）；对局台账 R34–R38。
项目记忆（与公共纪律同一目录）：war3rs-t1-motion-ev2-r37-20261127、war3rs-j-motion-wire-r36-20261126、war3rs-b1-motion-ev-r34-20261126、war3rs-zero-bridge-probe-lessons、war3rs-unicorn-exec-channel、war3rs-hand-copied-formulas-need-mechanical-check。
我方代码（只读，判承载差用）：crates/war3/src/world_runtime/ 下 motion_chain.rs／motion_exec.rs／motion_dispatch.rs／motion_provider.rs／motion_wire.rs／motion_mapdomain.rs（模块头「适用范围」段）；world_runtime/pathing.rs 与 movement.rs 的 PATHING_PENDING。

## 要回答的问题（按值序；每问给出「可落码分支／仍阻塞分支」）
Q1 路径带每帧步进体（单位行走）：
  - 每帧入口：谁在帧更新里推进运动组件（组件＝[unit+0x9c/+0xa0] 句柄对所指对象；类名按 RTTI 定）——查组件 vtable 的更新槽及其调用方、FUN_6f115650（现位读→减位移→写回；增补五事实AD 记为路径带对 provider 写位的唯一调用方）、FUN_6f1125b0／FUN_6f112230 上游（E-0261 N5）、复位站调用方 FUN_6f119c30←{FUN_6f118ae0, FUN_6f119c00}。
  - 步进公式：位移怎么来（速度域 FUN_6f10c690／6f11d6b0、航点数组 [comp+0x40] 步 8 与段数 [comp+0x74]、现位与目标），用什么算术（软浮点原语族还是 x87/SSE），到点判定与航点推进，与投射步进核是否同构（逐式对比；不同构就写不同构在哪）。
  - 位置写回链：写进 provider 之后，单位记录位置（E-0250 事实B 位置读写链）何时跟上——这决定 R38 未接项 8「位置单一源未贯通」该怎么接。
  - 验收向量：引擎真实字节执行读数（uc_emu32）：合成组件（航点 2–3 段、速度有界）逐帧位置的位型序列、到点帧、航点切换帧。
Q2 再施加节拍（R38 C16 二阶效应的引擎侧）：FUN_6f6b6700 的四个直调站全在弹道带（事实AD），CMissileBounce +0xbc／+0xc0 槽的触发条件；单位行走路径上是否存在任何再施加来路（预期＝无，给两通道负结论或反证）。据此给 R38「逐帧再施加」的引擎对照：产品在单位输入上逐帧再施加，与引擎单位行走是否相容（只报相容/不相容）。
Q3 放置链：FUN_6f661d60 邻位搜索与 FUN_6f211780 碰撞调整的逐句（输入输出、搜索序、预算、失败支），终值写回描述块的第⑤步写站；E-0241 的 doo 放置记录是否走同一链。
Q4（有余量再做）：'umvs'→类型表项→描述块 +0x154 的列映射（数据侧，接 E-0229）；[Agile+0x7c]／+0x80 语义；+0x1dc/+0x1e0 句柄对的赋值站；'e~jp' 监听者 vt+0x18 目标体；provider 行为数组头登记站（CPoPosCl vt+0x0c＝FUN_6f11b1c0、FUN_6f11f280）。

## 红线
- 步进公式一字不入契约，除非跑过真实字节对拍（2026-11-27 立规）；手推的下标、缓存槽、位型读法入档前过数值或符号执行对拍。
- 负结论（如「单位行走无再施加来路」「与投射核不同构」）须两个独立通道：字节级调用站／指针字扫描＋执行台。
- 运行期值（[Agile+0x6c/0x70] 当前值、provider 初始锚、BSS cell）一概不读，只写他机配方。
- 不写行为码；不改 crates/。R38 的未接项与勘正候选 20..23 只引用不重裁。

## 方法
查库先行（docs/evidence/ 全文、evidence/summaries/ 与 evidence/ 下各 raw，不能只查 rawindex）。零桥 capstone（probe_e0250e_bodies.py／probe_e0250e_cells.py 的函数边界与站扫描做派；probe_e0250g_agile.py 的位级模型与自检）＋uc_emu32 执行。脚本入 evidence/parsers/，摘要入 evidence/summaries/，双跑同哈希。桥若被用户预热，再补 Ghidra 伪码与 xrefs（待桥项）。

## 产出
docs/evidence/e0250.md 文末追加增补六（事实编号接档尾顺延：步进体全尸与步进式、每帧入口调用面、位置写回链、再施加来路对照、放置链两体；「单位行走落码契约」C18 起，值全出自本节；验收向量＝产物节号）；Q4 的数据侧若成面，落 E-0229 增补节。docs/EVIDENCE.md 的 E-0250 行只改增补列 token；对局台账追加一节（轮号按收班时末节顺延，预计 R39）；docs/TRACKS.md 的 TR-BATTLE 待取证②与前沿行①里运动线那几句（入口候选一句按查库结果改述）。交付写清「可落码分支／仍阻塞分支」与写码窗入口。

## 撞面
零 crates/ 触碰。并行窗 M5（菜单取证）、W8（世界渲染取证）与本窗零文件交集（各自新增带 E-ID 前缀的探针与摘要）；共享文档只有 docs/EVIDENCE.md、docs/TRACKS.md：提交前重取 HEAD，只改自己那一句、只在台账文末追加；冲突就 fetch 后重放；台账轮号撞了按先落提交保号、后到让号。

## 验证
零行为代码不跑全量；改了索引行就跑 cargo test --workspace --test evidence_index_format 并须绿。任务记录如实写聚焦口径。
```

### W8：世界渲染线·取证（cliff 带「仍缺」八项：裙边体／阴影贴图子系统＋块级 quad 源／重放置后处理四体／设备层／类型纹理）

```text
你是 W8 窗：纯取证，世界渲染线——闭 cliff 带／阴影投影带自 w44⑤ 起登记的「仍缺」八项，给 w44⑥（W7）登记的五个结构化 Unsupported（CliffSkirt／ShadowProjection／CliffReplacePost／CliffDevicePath／CliffTypeTexture）铺落码契约。零 crates/ 触碰、零 War3.exe 启动/attach、零 REA job（桥若被用户预热再补待桥项）。任务记录=.zcode/plans/worldrender-w44g-cliffskirt-ev-<开工日期>.md。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md。找不到这个文件就停下报告用户，不要凭印象补纪律。

## 背景
w44⑥（W7，2026-11-30）把 E-0300 增补八 E 节 1–8 落成 terrain_cliff_band／terrain_cliff_draw：放置·变换·吸附·重放置前三段＋设备调用边界上的发射序；带不入呈现。注册表 GEOSET_UNSUPPORTED 12→15，新登五项各对应增补八 E 节「仍缺」①–⑧。w44⑥ 收班时另钉了八条勘正候选（消费注记七）与一份仍阻塞清单，本窗从这份清单出发；带是否入呈现由下一把写码窗按本窗证据定，本窗不宣称外观。

## 先读
docs/evidence/e0300.md：增补八全文（A 矩阵原语、B 放置·变换·吸附·绘制链、C 三个零散值、D 勘正候选、E 节落码契约与「仍缺」①–⑧、F 未决项、G 验证）、消费注记七（对账表、落码、验收、继承未决的消费侧落定、销案清单、仍阻塞清单、勘正候选 1–8）；evidence/summaries/e0300-w44e-matrix-probe.txt（6086 行，B 节各体全尸与 I–S 节导出式）与 e0300-w44e-sweep78.txt；evidence/summaries/e0300-w44f-cliffband-probe.txt；任务记录 .zcode/plans/worldrender-w44e-matrix-ev-20261126.md（取证窗实录与坑）、worldrender-cliffband-draw-20261130.md（W7，含「后续消费接口」一节）；世界渲染台账 w44①–⑥与补记。
互链（按需）：E-0298 六期 T（边界角法线载荷缺省槽）、E-0252 事实③（FUN_6f6fe6d0 第二参＝旗标指针）、E-0106／E-0212（设备层 vt 槽面）、E-0249／E-0268（地形点表与角记录）。
项目记忆（与公共纪律同一目录）：war3rs-w44f-cliffband-draw-20261130、war3rs-w44d-cliffband-20261126、war3rs-w44-evidence-20261126、war3rs-zero-bridge-probe-lessons、war3rs-unicorn-exec-channel、war3rs-hand-copied-formulas-need-mechanical-check。
我方代码（只读，对齐接口用）：crates/war3/src/render/terrain_cliff_draw.rs（cliff_face_plan／shadow_projection_plan／DrawGap::registry）、terrain_cliff_band.rs、terrain_geoset.rs 的 GEOSET_UNSUPPORTED。

## 要回答的问题（按值序；每项产出「落码契约条目＋验收向量」）
Q1 裙边体 FUN_6f736d50（仍缺①）：发射内容与线段索引来源、逐指令判读（在档有 4175B 伪码与 asm 转录，未判读）。输出：裙边几何的生成式（顶点来源、索引序、步长、mode）、与 cliff 纹理面 FUN_6f736c20 的调用序（两者成对直调）。
Q2 阴影贴图子系统＋块级 quad 源（仍缺②④）：ShadowTexture 创建 FUN_6f0e37e0、渲目标开启 FUN_6f7424c0／6f7424e0／6f73ede0、脏矩形重渲 FUN_6f742500、回退绘制 FUN_6f737400；块级 quad 源 FUN_6f725f70（cell=id×0x4c+this+0xc，cell+0x40 门）与阴影投影 pass FUN_6f737500 的节点段怎么拼成一帧。输出：阴影贴图的尺寸／格式／生命周期、投影矩阵与偏移、脏矩形规则、回退条件；验收向量＝合成块的真实字节执行读数。
Q3 重放置后处理四体 FUN_6f73f580／6f7424b0／6f740df0／6f741b90（仍缺③）：逐体输入输出与调用序（在 FUN_6f721a50 bit0 支里接在 FUN_6f73f750 之后）、脏位清除站；连同 FUN_6f741770 本体与矩形实参、级联上传 FUN_6f740ac0(块,1)。
Q4 设备层（仍缺⑤⑥）：FUN_6f0e35b0／6f0e3520／6f0e3500／6f704970／6f0e38e0／6f0e38d0／6f0e3670→设备 vt 槽 +0x60／+0x64／+0x68／+0x78 的状态语义、格式 (0,2) 的语义、未上传支与已上传支 FUN_6f0e3500／ctx+0x150、FUN_6f705120（conv≠0 路径）与 ctx+0x95c、逐块灯色取色体 FUN_6f726500。
Q5 类型纹理与缺省桶（仍缺⑦⑧）：(类型号&~0x2e)|0x11 的位命名、缺省纯色桶颜色的通道命名（静态表直读）。
Q6（有余量再做）：边界角法线载荷的引擎缺省槽读法（E-0298 六期 T 边界支；W7 对 190／247／957 个顶点打 ? 的那一项）；消费注记七勘正候选 1（矩形层号扫描无钳位）、3（FUN_6f714650 对 −1 无防护）、4（bit2 附加层加成体地址 0x6f726660）的复核定谳；称谓勘正候选 D-7 的证据侧说明。

## 红线
- 不猜阴影贴图参数、不猜裙边索引序；负结论须两个独立通道。
- 读 asm 得出的式子用 evidence/parsers/uc_emu32.py 跑真实字节对拍后再入契约（先例：e0300-w44e 的位级模型 474 项）。
- 设备层只到「调用边界上的语义」：GL 侧对照 E-0106／E-0212 在库面，不另起炉灶；D3D 派生体不逐。
- 不写行为码、不改 crates/；W7 的勘正候选只引用不重裁。
- 运行期面（ShadowTexture 实值、脏位时序）只写他机配方。

## 方法
查库先行（docs/evidence/ 全文、evidence/summaries/ 与 evidence/ 下各 raw，不能只查 rawindex）。零桥 capstone（e0300-w44e-zero.py／e0300-w44e-symexec.py／e0300-w44e-f32model.py 的做派：全尸转录→符号直读→位级模型对拍）；脚本入 evidence/parsers/，摘要入 evidence/summaries/，双跑同哈希。桥若被用户预热，再补 Ghidra 伪码与 xrefs（待桥项）。

## 产出
docs/evidence/e0300.md 文末追加增补九（Q1–Q5：事实、落码契约「仍缺」逐项销案表、验收向量节号、未决）；docs/EVIDENCE.md 的 E-0300 行只改增补列 token；世界渲染台账追加一轮（轮号按收班时末节顺延，预计 w44⑦）；docs/TRACKS.md 的 TR-RENDER 待取证②与前沿行②里世界渲染那几句。交付写清「可落码分支／仍阻塞分支」与写码窗入口。

## 撞面
零 crates/ 触碰。并行窗 M5（菜单取证）、B5（对局取证）与本窗零文件交集（各自新增带 E-ID 前缀的探针与摘要）；共享文档只有 docs/EVIDENCE.md、docs/TRACKS.md：提交前重取 HEAD，只改自己那一句、只在台账文末追加；冲突就 fetch 后重放。

## 验证
零行为代码不跑全量；改了索引行就跑 cargo test --workspace --test evidence_index_format 并须绿。任务记录如实写聚焦口径。
```

## 候选池（不同时铺开，按需取用）

- **M6：菜单写码窗（M5 收班后开）**。入口＝M5 交付节的「可落码分支」。落码面按 M5 结果定：角层着色／雾（Q5 给出可落码分支时）、Background 帧 alpha（Q2 裁为「到达模型批」时）、投影 z 域勘正（Q3 给出勘正候选时）。开写前先落验收向量；文件面预计 `render/model3d.rs`、`render/model_shading.rs`、`menuflow/window.rs`，与 B6／W9 不相交、可并行。任务书待 M5 收班后按实际契约写。
- **B6：对局写码窗（B5 收班后开）**——消费「单位行走落码契约」C18 起，连同 R38 未接项里被 B5 闭合的部分（位置单一源、钳制终值写回）。文件面预计 `world_runtime/` 的运动与路径带子模块、`world_entry.rs` 挂接段。
- **W9：世界渲染写码窗（W8 收班后开）**——消费 e0300.md 增补九，把 `GEOSET_UNSUPPORTED` 里 W7 新登的五项逐项换成真实操作（W7 留的 `DrawGap` 占位）；闭合几项销几项，销不了的保留结构化 Unsupported。
- **对局攻击线取证班**（与 B5 同属对局线，不同时开——同改对局台账与 TRACKS 的 TR-BATTLE 句）：E-0257 增补六沿留①..⑥（6f327020／6f322c30 查表核体级、`FUN_6f17a710` 哈希核与表基身份、写站 152 站、0xa9/0xaa 码级语义等）。
- **Options 面板真矩形取证**（TR-GLUE 待取证③／TR-PREFS 待取证／E-0289 未决④）：OptionsMenu.fdf 三面板帧（Gameplay／Video／SoundPanel）零锚零尺寸（L100／L270／L505 裸 Frame）——原版面板几何的代码侧写方；TEXT 帧 SoundOptionsTitle 的自适应尺寸。闭后解锁直发九控件的真矩形点击 e2e。地址邻域（0x6f29 Options 槽55 族／0x6f0bd 布局／0x6f17f 文本）与 M5 不同、证据档不交集，可与本批并行；但它与 M5 同写菜单台账，同开时按先落提交保号。
- **Title 装配面取证**（TR-GLUE 待取证①／前沿①）：Title 屏 quads=0，原版有徽标＋press-any-key 文字。CTitle 三层绘制序与 M5 的 Q1 是同一段地址，排在 M5 之后。
- **菜单「宿主分辨率」落地＋同分辨率读数**（写码，中等体量，不是小刀）：产品菜单宿主分辨率写死 `HOST_W/HOST_H=800×600`（`menuflow.rs:78`），背景透视 aspect 三处写死 `800.0 / 600.0`（`render/model3d.rs:546／1279／2260`）；引擎实参＝Background 帧矩形宽/高（E-0295 增补注记五 事实⑭＋勘误候选；帧矩形＝宿主布局域满屏，E-0233 收口注记）。落地后产品可在台账参考图的 1999×1125 下出同分辨率读数，把残差候选④（分辨率／宽高比）从对拍里消掉。前置：先查清产品 UI 像素空间在非 800×600 下的行为（E-0005／E-0222／E-0174），可能要先补取证。
- **原版同相位、同宽高比机械对拍**（常驻最高价值，须他机或用户手动）：第 67 节残差与 gs11「是否原版同相位应有」都等它裁定；配方要点在 e0295.md 增补注记七／八与 e0297.md 运行期注记（他机在档的第 42 轮 A/B、原版菜单态相位时间线）。
- **E-0305 未决①–④**、**Logo 落屏写码窗**（前置＝内容模型文件身份与基档贴图解压，先由资产窗定档）、**E-0166 未决⑦**（运行期）——同第六批候选池。
- **小件**：TR-ASSET E-0235 A2 残面（RIBB 绘制体 0x6f73a830 域／[10] 消费方／FUN_6f0cc0e0 参数域；「挂入站」那半已被 E-0304 事实③④㉓覆盖，先对账再投）；TR-STORM E-0221 Storm!590 哈希核位精确转录（Storm.dll 0x1503ba80，写码＋unicorn 对拍，产品需要时再刀）；TR-AUDIO 点击音标签源（FUN_6f33bc20 的 57 个调用站逐站）；TR-WIN E-0169 五项；TR-FONT E-0217 八未决或 E-0294 未决③。

## 总验收

- 取证窗（M5、B5、W8）交付「可落码分支＋仍阻塞分支」，每条结论带地址或实值出处；查库记录里要有 docs/evidence/ 全文一路；手写式子有执行台对拍记录；新探针与摘要双跑同哈希。
- M5 的库内相抵（E-0303 事实③ × E-0277 事实⑦）有裁定与回写；B5 的入口不沿用旧候选清单、以字节重定；W8 的八项「仍缺」逐项给出销案或仍阻塞，不以「已实现」倒推。
- 总控核对：Pending 没被抹掉、共享文档没有回退他窗的行、三本台账没有重号；`evidence_index_format` 套件绿。
- 本文件未授权提交他窗内容或跨窗代提交；用户复制并下达的任务提示词才构成对应窗口的任务。
