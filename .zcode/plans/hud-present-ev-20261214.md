# HUD-PRESENT-EV 对局 HUD 屏上呈现余项取证窗任务记录（2026-12-14，battle 台账 R337；LF）

## 窗口性质与号位

- 性质：TR-BATTLE 纯取证窗（零 crates/、零行为代码、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台〔本窗静态面＋零桥探针〕）。
- 号位：预取 **R337**。开工依据＝battle 台账末节现读 R335（CAM-EDGE-EV，c96884fd 已落库）；工作树未跟踪件 `.zcode/plans/cam-edge-ev2-20261214.md`＝CAM-EDGE-EV2 并行窗**在途预占 R336**（按在途占号先例，同 WSIM-EV17 R270 先例）→ 本窗顺延取 R337。落库前重读台账防撞号。
- 触发：用户报障面「DotA 进入地图未选英雄界面」（原版截图仅作报障部位定址，零视觉推断）→ 查库裁定该面引擎子域＝对局 HUD；查库结论＝对局 HUD 已有 E-0165/E-0209/E-0255/E-0333（HUD-EV1..10＋HUD-W1..12＋R329 HUD-CONSOLEFIX-W）深链与 game_hud 6680 行落码，但 R329 沿留③「对局 HUD 余项」与各档未决中存在**真取证空洞**四面，本窗一次铺满。

## 目标（四面空洞；只取证不落码）

1. **面 A＝小地图绘制管线与事件派发**（E-0333 §Q2 沿留）：
   - 事件 u/v 产生方与布局帧树派发者（未定位）：CMinimap vt 0x6f99244c 事件槽（+0x38 按下/+0x3c 释放/+0x40 拖拽）上游派发链；ClickEvent 构造体 FUN_6f383100 体级（u/v=[evt+0x24]/[+0x28] 填写方）。
   - 地形图重建体 FUN_6f39a680 体级（3×call 0x6f0d3340 已知；war3mapMap.blp/tga 装载→贴图 [+0x1cc] 提交链）。
   - Update FUN_6f3a45a0 的 [vt+0xe4] 重建触发、视口指示更新 FUN_6f3b89f0、画布提交 FUN_6f0e38a0 与门 [+0x61c] 体级。
   - 不重证：换算式（执行台在档）、Draw 837 条执行台化（HUD-EV7 ①）、单位点两遍语义（K17 已修）、基矩阵真源（K19/K20）。
2. **面 B＝命令卡按钮呈现链**（E-0335/E-0262 呈现域空洞）：
   - CCommandButton vt 0x6f98f6a8 29 槽余槽定性（已证 slot12/23/24/28＝tooltip/记录路；余槽＝Draw/状态/覆盖面）。
   - 按钮重绘链 0x6f3afe40(rec,0)→0x6f39a4c0 体级（FindButton 命中后的重填/贴图绑定段）。
   - 冷却遮罩呈现站：CCommandButton 族内冷却余时读站与覆盖子帧（E-0310 Q2/Q4 已证冷却机制与余时链，UI 侧呈现站未证）。
   - 记录 rec 布局呈现域字段（bar+0x160 Hash8 记录；RegisterOrder 已证 +0xc/+0x10/+0x14/+0x59c/+0x5a0 五域——呈现域字段补面）。
3. **面 C＝UpperButtonBar 按钮状态面**（E-0209 沿留＋R329 沿留③）：
   - 四 SIMPLEBUTTON（Quests/Menu/Allies/Chat）状态贴图切换链：SimpleButton/CButtonFrame 状态体（Normal/Push/Hover/Disable 贴图站）。
   - 按钮文案（"Map Info (F9)" 等标签）写方：串 xrefs→SetText 站。
   - 显帧原语 FUN_6f356ac0 体级（case0..3 路由下游 CGameUI 域帧槽四发）。
   - 内嵌 CEventTimer FUN_6f7c0290 +0x164=1 触发消费体。
   - 语料直读（零 REA，MPQ 解析）：UpperButtonBarFrame FDF 档按钮状态模板语句（复用 E-0209 fdf 探针链）。
4. **面 D＝世界血条发射链残站**（E-0264 增补五 A6 残站四候选宿主定谳）：
   - FUN_6f3a7d10 体级（零 E8/零 dword＝静态死支候选核验）。
   - FUN_6f391530 对体级＋两调用站宿主（FUN_6f1c202f/6f1c2be8 容器归属）。
   - FUN_6f3990c0 体级＋0x6f67c6c5 宿主（vt+0x80 show 体带）。
   - FUN_6f3ac130 体级＋caller 0x6f368950 链。
   - 池增容 FUN_6f3b1630 callers（增容触发时机）与每帧 SetMinMaxValue/位置写站归属定谳。

## 边界（显式不取证/不猜）

- 运行期面（真实显隐时机、运行期值）只登记不取证；GPU 呈现接线归渲染线；产品接线归写码窗。
- 已闭合面只引用不重证：资源条/肖像/tooltip 全链（E-0333 H/C 契约）、命令卡输入与派发（E-0335）、订单注册（E-0310 增补二）、血条判定族（HEALTHBAR-EV A 节）、Draw 执行台（EV7）。
- 92 能力派生类逐类 +0x340/+0x344 覆写体＝U-S7 域（E-0335 域窗），本窗不铺。

## 开工对账

- 开工 `git fetch` 后 HEAD=3a4ca383（MENU-W30 落库提交）；台账末节实读 R335。
- 目标哈希：`testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（开工 hashlib 实跑 match E-0333 钉值 ✓）。
- 共享桥：`node D:/tools/rea-snapshots/rea-job.mjs --status`＝驱动运行中 pid 36660、桥热（探针秒级返回）、队列 0。job 前缀 **ev59-** 空闲（ev52..58、ev99 已占用；ev99＝他窗世界渲染线在途）。
- 他窗在途件零触碰零卷入：`.zcode/plans/cam-edge-ev2-20261214.md`、`evidence/jobs/ev99-a-ev97-leftover-chase.json`、`logo.png`。

## 产物（登记时回填）

- REA job：`evidence/jobs/ev59-a..d-*.json`；raw：`evidence/raw/out-*-ev59-*.json`。
- 零桥探针：`evidence/parsers/probe_e0333m_hud_present_ev.py`（双跑同哈希）→摘要 `evidence/summaries/`。
- 详情档增补：`docs/evidence/e0333.md`（增补 HUD-EV11＝面 A）、`docs/evidence/e0335.md`（增补＝面 B）、`docs/evidence/e0209.md`（增补＝面 C）、`docs/evidence/e0264.md`（增补六＝面 D）。
- 台账：`battle-parity-ledger.md` R337 节；`docs/tracks/tr-battle.md` 前沿行。
- 索引 token：归收班窗，本窗零触碰 `docs/EVIDENCE.md`/`docs/TRACKS.md`。

## 验证口径

纯取证窗：零 crates/ 触碰＝cargo 门不适用；探针 `--write` 双跑同 sha256＋`--check` 与在档摘要逐字节一致；全量未跑（多窗口令 2026-12-05）。

## 验证结果（收刀回填）

- REA：ev59-a/b/c/d 四 job 共 96 调用（a 24／b 21／c 23／d 28）全正结论零 isError；唯一拒绝＝a#19 `procedure_callers(0x6f3a3120)` 内点地址 invalid_request（既有归只行为登记）；d 面两处内点地址（0x6f368950→容器 FUN_6f368480）按归只行为登记非重复取证。
- 零桥探针 `evidence/parsers/probe_e0333m_hud_present_ev.py`（sha256 `e5520c546a344780cb4f5e941fb0e26f265a0519db9df408007f431983208900`）**60/60 PASS**；`--write` 双跑同 sha256 `d9481969f919ef5c53be8a81aaf253f78f91a12263f868601553499c6e35efc5`（6,349 B）。首跑 10 红全探针自身钉值自纠（scan_dword 操作数位 vs 指令起始 −2 换算／A4a 阈值／A5 纯转发误判→体级 41B 实读／C2 ctor E8 体范围判定＋[+0x164] disp 形），「自检红先核自己钉值」纪律沿用。
- 行尾守恒：e0333 952→1007 行纯 LF（CR=0）；e0335 280→321 行纯 CRLF（bareCR=0）；e0209 516→549 行纯 CRLF；e0264 391→423 行纯 LF；台账 5017→5028 行纯 CRLF；tr-battle 155 行纯 LF 整行替换。
- 纯取证零 crates/ 触碰＝cargo 门不适用；**全量未跑（多窗口令 2026-12-05）**。
- 号位：R337 落库前重读台账末节仍 R335 零撞号（R336＝CAM-EDGE-EV2 在途预占）。

## 未决项（收刀回填）

沿留移交（R338 起）全清单见台账 R337 节「沿留移交」；各档「未决（移交）」节已按面分布登记：
- 面 A（e0333 HUD-EV11 未决①–⑦）：0x6f387dfb 第二 vt 写站归属／Update·视口尾段三段 assembly 逐句／FUN_6f0d3340 内两核逐式／四子资源七槽资源名／第二纹理业务名／FUN_6f0e3880 画布提交真体／事件 u/v 填写站。
- 面 B（e0335 增补未决①–⑤）：vt+0x2dc 业务语义三候选／vt[0..11] 逐槽名／四辅助体／冷却遮罩与图标装载链／vt+0x64 目标。
- 面 C（e0209 增补未决①–⑤）：主表 [4] 事件臂体／状态贴图切换链／SetText 写方／七辅助体／UpperButtonBarFrame FDF 语料直读（归 MPQ 解析窗）。
- 面 D（e0264 增补六未决①–⑤）：世界血条每帧写站重找（候选集已清空）／[+0x3b4]/[+0x3b8] 0x18 步长数组元素类／四 COccupUI 辅助体／池三 caller 容器／FUN_6f0bc130 第二参。
- 域外登记：A6 四残站排除属 E-0264 A6 读法勘正（本档增补六 D2 节已登记，索引 token 归收班窗）。
