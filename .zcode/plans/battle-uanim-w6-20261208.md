# UANIM-W6（2026-12-08 对局线纯消费写码窗）：E-0336 面④ 创建漏斗两入口＋新单位独立站立请求

- 开工核对：HEAD＝`9f212a0c`（对局台账末节 R185 FHDRV-W2；任务书所称「本地 main 5b6c6a39」为更早基点，实际开工基点按本窗 HEAD）；主目录 `git status` 在途件＝菜单迷你地图线（glue/menuflow/render 十余件 M 态、`.zcode/plans/menu-minimap-consume-20261208.md`、`menuflow/minimap.rs` 未跟踪）——本窗零触碰零卷入。
- 目标二进制核对：`testdata/WarcraftIIIFrozenThrone/War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（与 `docs/EVIDENCE.md` 基准身份行一致）。
- 号位：认领对局台账 **R186**（末节 R185）→ 班中他窗 INPUT-W4（`68f94b2a`）先落占 R186，本窗**让号顺延 R187**；共享文档（EVIDENCE／TRACKS／e0336.md／台账）按新 HEAD `68f94b2a` 重造仅含本窗增量的 blob。

## 目标

消费 E-0336 增补（UANIM-EV5）**面④**（创建核直连闭合）与本档既有的创建站请求面，把两条**产品入口**
（`CreateUnit`／`CreateUnitAtLoc`）对齐到同一条引擎漏斗，并消费 EV5 新点的**新单位独立站立请求**
`vt[0x8c](4,0,0)`。代码限 `script_runtime/tick_exec/native/units.rs` 与 `world_runtime/unit_anim/`
必要文件；复用既有请求环／生命周期请求队列／呈现宿主消费面。

## 证据 ID 与权威面

- **E-0336 增补（UANIM-EV5）面④**：`docs/evidence/e0336.md` 行 270–276（`FUN_6f1deef0` func_end 截断伪影定谳、臂续段
  0x6f1def2e E8 直调 `FUN_6f630f20`、`FUN_6f630f20` 全体转录、0x502＝共享创建 kind 勘正、变体漏斗全闭、
  消费接口「新单位 vt+0x8c(4,0,0) stand 请求＝出生站之外的独立请求」）。
- 摘要：`evidence/summaries/e0336e-uanim-ev5-static.txt`（46,725 B，sha256
  `712248fa0aaafd2f6f35d4f1e1d324e4c827f4aa46d8f57d4d9918e921c63b2d`；LF 归一同值）——面④(b) 薄壳链逐体转录、
  面④b(a) 臂续段、面④b(c) `FUN_6f630f20` 体与三变体包装窗、`[PASS] F4b-1`。
- **E-0336 增补（UANIM-EV3）（一）**：创建站→共享体→初始化体尾段出生→站立（站 0x6f66ceb9，
  `push 1; push 1; push edi; call FUN_6f66b7b0`）——本窗沿守不改。
- **E-0253 §3**（`docs/evidence/e0253.md` 行 32／表行 23）：`CreateUnitAtLoc 0x6f1def50`＝loc 解析
  `FUN_6f1d0010`→null 返 null→读 `[loc+0x24]/[loc+0x28]`→**尾调 `FUN_6f1deef0`**＝薄包装转发契约。
- **E-0251**（`docs/evidence/e0251.md`）：`CreateUnit` 玩家解析门 `FUN_6f1d03d0` null ⇒ 静默返 null（N-1 域）。
- **E-0264／E-0336 EV5 面④ 勘正**：0x502 是 native 建单位**共享 kind**（CreateUnit 与 CreateCorpse 同经
  `FUN_6f630f20` 包装），非 corpse 专属——产品 `attack_chain::chain_va::CORPSE_KIND` 读法保留（造尸域），
  本窗只在创建站侧按共享 kind 登记。
- E-0336 面⑤（0xd019f 订阅/接收站分类）与面⑥（re-init／订单掩码勘正）＝**交接引用**（只登记，不落行为）：
  面⑤ 表见 e0336.md 行 278–296（真投递方＝`FUN_6f65c480` slot3 stub＋Cargo 族两 E8 直呼，余八站＝订阅／接收端），
  面⑥ 见行 298–304（`FUN_6f3613d0` 链真形＝帧侧 re-init/重显路，`0xfff` 不进 re-init 实参／订单掩码并入）。

## 证据契约（写码前先登记）

1. **入口 arm `FUN_6f1deef0(player, unitid, x, y, face)`**：短路门 `FUN_6f1fba70`（计时包装，非创建链）＋
   `FUN_6f1d03d0`（AGILE/null 门，E-0251）；**续段 0x6f1def0d..0x6f1def4f**（`func_end=0x6f1def0d` 恰是
   `jne 0x6f1def0d` 目标＝首个 ret 截断伪影）：`FUN_6f0527e0(&face, 0x6fb5943c)` 软浮点朝向归一→
   `movzx ecx,[player+0x30]`→`FUN_6f630f20(ecx=slot, edx=unitid; 栈 x,y,&face)`（站 **0x6f1def2e**，字节
   `e8 ed 1f 45 00`）→`FUN_6f1c3200([0x6fbe4238])`→`FUN_6f2651d0(obj,0)` 句柄注册→返回句柄；null 玩家 ⇒ 门 0 ⇒ 返 null。
2. **包装 `FUN_6f630f20`（0x3C B，ret 0xc）**：`push -1; push 1; push 0x502; push face; push y; push x`→
   **`FUN_6f65a140`**（站 **0x6f630f36**）→`esi=eax; test esi,esi; je 0x6f630f57`（失败路径：零请求、返 0）→
   非空：`mov edx,[esi]; mov ecx,esi; push 0; push 0; push 4; mov edx,[edx+0x8c]; call edx`（站 0x6f630f45/47/49
   压栈序、0x6f630f4b 槽取、0x6f630f51 调用）→`fstp st(0)`（时长丢弃）→`mov eax,esi; ret 0xc`。
   ⇒ **成功创建 ⇒ 独立 `vt[0x8c](4,0,0)`＝tag 'stand'／旗 0／mode 0**（与出生→站立链的两站分属两体）。
3. **共享体 `FUN_6f65a140` 内的出生→站立**：无条件 `call [vt+0x1ac]`（共享体站 0x6f65a3be）＝初始化体
   `FUN_6f66c930`，其尾段站 0x6f66ceb9 ＝ `FUN_6f66b7b0(记录,1,1)` ⇒ `(0,0x200,1)` 取时长→时长≠0 走
   `+0x90(4,0,1)`／==0 走 `+0x8c(4,0x200,1)`（E-0336 ⑥／EV3（一），本窗沿守）。
4. **AtLoc `FUN_6f1def50`**：loc 句柄解析 `FUN_6f1d0010`；null ⇒ `mov esp,ebp; pop ebp; ret`（返 0，零请求）；
   非空 ⇒ 解包 `+0x24/+0x28` 尾调 arm（E-0253 §3）⇒ **与 CreateUnit 同漏斗、同请求集**。
5. **ByName 两臂 `FUN_6f1defa0`／`FUN_6f1defd0`**：`FUN_6f0516f0`（串）+`FUN_6f1c2870`（名→id），`id==-1` ⇒ 返；
   否则尾跳 AtLoc／arm。**产品入口在 `script_runtime/unit_attrs_natives/q5_q6.rs`（非本窗文件范围）⇒ 本窗不接**，
   登记为沿留（条件：入口归属窗接入时按本条同一请求集登记）。
6. **零请求断言面**：`FUN_6f65a140` 返 0（创建失败）⇒ 包装体空路径不投 stand；null 玩家（门 `FUN_6f1d03d0`）
   与 null 位置（`FUN_6f1d0010`）⇒ 不建单位 ⇒ 零新增请求。

## 验收输入与预期（先写）

- **U1 成功创建请求集与序**（宿主层）：`take_requests` 施加后槽调用流＝
  `[(SLOT_8C,0,0x200,1), (SLOT_90,4,0,1), (SLOT_8C,4,0,0)]`（def_media birth=3300 ms≠0 ⇒ 第二站经 +0x90）；
  环终态＝深 1、环头首 id 4（`(4,0,0)` 旗 0 ⇒ 替换路截队——引擎同形）。
- **U2 两入口同源**（native 层）：`CreateUnit` 与 `CreateUnitAtLoc` 成功均登记同一 `birth_stand_pending`
  载荷；AtLoc 单位位置＝location 解包值。
- **U3 失败零请求**：`CreateUnit`(null 玩家)→句柄 0、pending 空；`CreateUnitAtLoc`(null loc)→句柄 0、pending 空。
- **U4 站点/常量机械对拍**：摘要 dump 行（`0x6f1def2e` E8→`6f630f20`；`6f630f28 push 0x502`；
  `6f630f36 call 0x6f65a140`；`6f630f45/47 push 0`；`6f630f49 push 4`；`6f630f4b [edx+0x8c]`；`6f630f51 call edx`；
  `6f630f53 fstp st(0)`）＋摘要 LF sha256 `712248fa…`。
- **U5 同域回归**：造尸（`CreateCorpse` 记录面／`battle_unit_anim_*` 造尸向量）、死亡、恢复、swim 套件零红。

## 实现范围

- `crates/war3/src/world_runtime/unit_anim/engine.rs`：新增建单位链常量/站表与 `create_station`（出生→站立链＋
  独立 stand 请求，序按引擎）；`request_birth_stand` 抽私有链体不改签名。
- `crates/war3/src/world_runtime/unit_anim/present.rs`：`apply_birth_stand` 改调 `create_station`（同一登记点）。
- `crates/war3/src/script_runtime/tick_exec/native/units.rs`：`CreateUnit` 注释升级＋`CreateUnitAtLoc` 登记；
  私有 `mark_creation_station` 单点。
- `crates/war3/tests/battle_unit_anim_e0336b.rs`：接线锚更新（三请求）＋EV5 面④ 新测。

## 未决/沿留（本窗登记）

1. ByName 两臂（`0x6f1defa0/0x6f1defd0`）产品入口在 `q5_q6.rs`（非本窗范围）——请求集同 U1，接线归该文件的归属窗。
2. `FUN_6f65a140` 其余 30 方（生产/召唤完成/造尸/AI 造尸等）**不投** `(4,0,0)`（该站只在 0x502 包装体内）——
   产品登记载荷语义＝「0x502 包装创建站」，非「凡经共享体」；后续接其他 30 方时须另立载荷面。
3. `FUN_6f1c3200`／`FUN_6f2651d0` 句柄注册深体（E-0318 V5 域）与 `FUN_6f0527e0` 朝向归一（软浮点）不在本窗。
4. 面⑤ 0xd019f 订阅/接收站分类、面⑥ re-init／订单掩码勘正＝交接引用（本窗零行为）。
5. 创建后首个序列「birth→stand→(4,0,0)」在环上的最终可见态（深 1 stand）＝按引擎替换路机械推论；运行期首帧
   动画可见性（是否久留 birth）属呈现时序，需他机运行期配方验证——本窗不做。

## 落码落点

- `world_runtime/unit_anim/engine.rs`：`creation` 子模块（`FN_CREATE_UNIT_ARM`／`FN_CREATE_UNIT_AT_LOC`／
  `FN_CREATE_WRAPPER`／`FN_CREATE_BODY`／`FN_CREATE_INIT_BODY`／`CREATE_KIND_SHARED`(0x502)／
  `TRAILING_STAND_REQUEST`=[TAG_STAND,0,0]／`FUNNEL_STATIONS` 四站表）＋`UnitAnim::create_station`
  （＝`birth_stand_chain` ＋ 尾站 `slot_8c(stand,0,0)`）。
- `world_runtime/unit_anim/lifecycle.rs`：`request_birth_stand` 抽私有 `birth_stand_chain`（签名/行为零变）。
- `world_runtime/unit_anim/present.rs`：`apply_birth_stand` 改调 `create_station`（同一登记点、同一消费时机）。
- `world_runtime/unit_anim/mod.rs`：模头 UANIM-W6 消费行（两入口同源＋0x502 共享 kind）。
- `script_runtime/tick_exec/native/units.rs`：私有 `mark_creation_station` 单点；`CreateUnit` 臂改调；
  `CreateUnitAtLoc` 臂**新增**同点登记（此前零登记）。
- `tests/battle_unit_anim_e0336b.rs`：EV5 摘要装载＋`ev5_body_line` 机械对拍＋三测（`ev5_creation_funnel_pins`／
  `creation_station_emits_trailing_stand`／`native_create_entries_register_creation_station`）＋接线锚两站→三站。

## 验证结果

- 定向：`cargo test -p war3 --test battle_unit_anim_e0336b` **16/16**（新 3、锚改 1；格式化后复跑仍 16/16）。
- 先红后绿双证：撤尾站 ⇒ 三站锚断言红（left `[(140,0,512,1),(144,4,0,1)]`）；撤 `CreateUnitAtLoc` 登记 ⇒
  「AtLoc 与 CreateUnit 同创建站登记」断言红；两次复原后转绿。
- 同域回归：`battle_unit_anim_events_e0336` 24/24、`battle_unit_anim_e0336c` 8/8、`battle_unit_anim_e0332` 19/19、
  `battle_unit_anim_integrate_e0332` 12/12、`melee_world_units_e0253` 3/3、`attack_chain_e0257_e0247` 47/47、
  `battle_unit_attrs_e0318` 7/7、`death_source_e0263` 6/6（造尸／死亡／恢复／swim 面零红）。
- 索引：`cargo test -p war3 --test evidence_index_format` **5/5**（开发列单段 42 字≤45、增补末段 34 字≤50）。
- 编译：`cargo check -p war3 --lib` EXIT=0（21 warning 全为他窗在途件既有面，本窗代码零新警告）。
- 格式：`rustfmt --edition 2021 --check` 本窗六件 0 hunk；触及件行尾 CR=LF 逐行保持（engine.rs 491/491、
  lifecycle.rs 483/483、present.rs 384/384、mod.rs 634/634、units.rs 975/975、test 1275/1275）。
  `unit_anim/media.rs`、`unit_anim/ring.rs` 两处 hunk 为 HEAD 既有偏差（他窗面，零触碰）。
- **全量未跑（多窗口令 2026-12-05）**。

## 账目

- `docs/evidence/e0336.md`：消费注记四（UANIM-W6，对局线 R187；CRLF 保持）。
- `docs/EVIDENCE.md`：E-0336 开发列 `UANIM-3/W6`、增补列 `消费（UANIM-W6·R187）…`（字节替换、CR 守恒 1=1）。
- `docs/TRACKS.md`：TR-BATTLE 行头插 `⓪ R187 UANIM-W6（消费注记四）…`（锚唯一预验、行尾零变）。
- `.zcode/plans/battle-parity-ledger.md`：R187 节（纯 LF 追加）。
- 本任务记录。
