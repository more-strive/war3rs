# HUD-PRESENT-W R337 四面消费写码窗任务记录（2026-12-14，battle 台账 R340 预取；LF）

## 窗口性质与号位

- 性质：TR-BATTLE 纯消费写码窗（消费 R337 四面落码契约；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台）。
- 号位：预取 **R340**。开工依据＝fetch 后 HEAD=d127570a（CAM-EDGE-EV2B R336 落库，台账现含 R337/R338/R336 三节）；R339 让位注记＝CAM-EDGE-W 产品侧窗（在途 M 件 camstate/game_input 系，其任务记录预占 R338 已被 WSIM-W31 81a2ef04 先落保号，落库时按「先落库保号、后到让号」顺延改号 R339）；CAM-EDGE-EV2 恢复窗（ev59e- 两 job 在途）排其后。落库前重读台账，命中预占即顺延让号。

## 域界（与他窗在途件零交叠）

- 本窗触及＝`crates/war3/src/game_hud/`（新三件＋minimap 新子件＋game_hud.rs 声明区）＋`crates/war3/tests/battle_hud_e0333m.rs`（新）＋四详情档消费注记（e0333/e0335/e0209/e0264——现工作树均 clean@HEAD）＋台账 R340 节＋tr-battle 前沿行。
- 他窗在途件零触碰：`camstate.rs`/`game_input.rs`/五测试件/`e0262.md`/台账工作树（陈旧基中间态＝缺 CAM-EDGE-EV2B R336 节，本窗对台账与 tr-battle 走 **BLOBFILE 自 HEAD d127570a 构造**，不按盘面路径提交）＋`cam-edge-w-20261214.md`/`cam-edge-ev2-20261214.md`/ev59e- 系 job/raw/`logo.png`。
- 共享档陈旧基警报登记：台账盘面现 M=−4 行（缺 R336 节）、e0262 盘面 M=−5 行（缺其增补）＝他窗 BLOBFILE 构造中间态或陈旧基写入——本窗零触碰零代修，其归属窗落库时按纪律自纠。

## 消费面（R337 四面契约→产品落码）

- **C-R337-1（面 B）**＝`game_hud/cmdbar_bind.rs` 新件：CCommandButton vt 30 dword 全表钉（vt−4 COL 起）＋记录绑定链模型 [`FUN_6f3afe40` 250B]：`[+0x6d4]` 绑定槽引用计数形／rec==0 解绑形／`'lga+'`（0x2b61676c）∧`[rec+0x20]==0` 门／vt+0x2dc 两值比较（新≤旧返 0 不重绑＝呈现选择判据）＋接受查询条件（`FUN_6f02fbf0` 条件选 0/新＝显式输入沿留）；vt[12]→`FUN_6f3925a0` 28B（`[+0x190]` 门→解绑→清帧）→`FUN_6f39a4c0` 71B（`[+0x19c]` 门→`[+0x1a0][0x24]=0`＋vt+0x64 op＋`FUN_6f0a3300` 门→`FUN_6f18ed70(0,0,0)` op）。
- **C-R337-2（面 C）**＝`game_hud/upper_buttonbar.rs` 新件：主表 33 dword＋次表 6 dword 全表钉（**次表=主表尾 [28..32] 视图＋扩展现**——次表基址 0x6f98efd4=主表+0x70 机械自证）＋ctor 写序模型（基构/mode 基构/CEventTimer 内嵌/双 vt 写/`[+0x164]=1`）＋**显帧原语 [`FUN_6f356ac0` 298B] 域帧槽切换器模型**（预置守卫／同帧 no-op／退场段 vt+0x18 查询→`FUN_6f392200([+0x254])`→vt+0x28→`param_2∧vt+0x1c`→`FUN_6f34cd50`／进场段 vt+0x20→`FUN_6f342ef0`+`FUN_6f346a60(1)`／互斥段 `[+0x3fc]+0x1dc`∧∉{`[+0x230]`,`[+0x234]`}→`FUN_6f392060(0)`→`FUN_6f391780`／`vt+0x24==0`→`FUN_6f356e50`／尾 `[+0x1b4]=target`）＋路由器 [`FUN_6f3a0af0` 247B] case 表 {0→(+0x228,1)＋FUN_6f3b0600／1→+0x238／2→+0x240／3→+0x23c／4,5→FUN_6f39f030／6→FUN_6f393530(0)}。
- **C-R337-3（面 A）**＝`game_hud/minimap/update_chain.rs` 新子件：ClickEvent ctor 44B 写序模型（`[+4]=0/[+8]=0x10064/[+0xc]=0/[+0x14]=0/[+0x18]=0`＋vt 0x6f99256c；**u/v `[+0x24]/[+0x28]` 不在 ctor＝显式输入**）＋Update 站模型（`[+0x404]+=dt` 上钳 2.0f／隐藏门 `[+0xb0]&3`／**重建触发 `[+0x1cc]==0→[vt+0xe4]`**／ping 环 A 表 `[+0x189]` 门 16 槽×0x28 步 {+0 obj,+4 timer,+6 旗,+7 变体,+8 活} 生命周期步＋timer<0 首翻旗取变体 1/2 重取时长／否则清活清变体；B 表 `[+0x17b]` 同构登记面）。
- **C-R337-4（面 D）**＝`game_hud/statusbar.rs` 新件：CSimpleStatusBar ctor 77B 常量模型（vt 0x6f95cabc／`[+0x12c]=100.0f`（0x42c80000）／`[+0x130]=50.0f`（0x42480000））＋COccupUI 池归属注记（FUN_6f3b1630 分配 0x138 COccupUI.cpp:0x3f／三 caller／A6 四残站排除）。
- **套件**＝`tests/battle_hud_e0333m.rs` 新件：探针摘要身份钉（sha256 d9481969…5efc5＋60/60）＋vt 两表机械钉＋绑定链行为向量（新≤旧拒/解绑/清帧 op 序）＋切换器行为向量（同帧 no-op/退场进场 op 序/互斥/尾写）＋路由 case 表＋ClickEvent 写序＋Update 钳制与重建触发＋statusbar 常量位型。
- **域内勘注**（消费侧直读观察，不回改原文）：e0209 增补 C1「尾段四站 0x6f0b96a0/0x6fa1a100」系转写笔误（实读 `0x6f0b96b0`/`0x6f0ba100`，byte-scan 复核）——e0209 消费注记登记勘正，产品钉值以本窗新表为准。

## 显式不猜（沿留不落码）

vt+0x2dc 业务语义三候选（冷却余时/使用次数/优先级——模型以显式输入 value_of 承载）；FUN_6f392200/FUN_6f34cd50/FUN_6f342ef0/FUN_6f346a60/FUN_6f392060/FUN_6f391780/FUN_6f356e50 七辅助体（op 记录表达）；FUN_6f0caa90/FUN_6f186590/FUN_6f3913b0/FUN_6f0a2780（显式输入）；B 表槽位域名（伪码截断，结构同构登记）；GPU 呈现接线归渲染线。

## 验证口径（多窗口令 2026-12-05）

定向：`cargo check -p war3 --lib`＋新套件＋同域回归（battle_hud_e0333 系＋minimap 系）＋`rustfmt --edition 2021 --check` 触及件＋行尾守恒。全量未跑。若 lib 被他窗在途件破译＝隔离树配方（git archive HEAD＋本窗件＋独立 target）。

## 验证结果（收刀时回填）

（未收刀）

## 未决项（收刀时回填）

（未收刀）
