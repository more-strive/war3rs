# battle-jgap-q6-blight-20261207（JGAP-Q6-W 纯消费写码窗，对局台账认领 R152）

## 目标

消费 `evidence/summaries/jgap-ev-static.txt` §Q5「blight 地形写方域」（E-0278 增补（JGAP-EV），
R116 纯取证窗交付）——blight 域序列化写体＋tile 核调用面＋荒地刷写原语三件落码；SetBlightLoc
拒面翻真臂、SetBlightRect 现臂按本体 ABI 升级。

## 开工核

- HEAD=6ed340ac（R145 末节），`git fetch` 零新件；War3.exe sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、
  Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（实测与档头一致）。
- 台账开工读 HEAD 末节=R145；INDEX-battle.md 显示 R146（INPUT-W3，977436f3）/R147（FXENV-EV5，c2388135）
  已被他窗认领（两 commit 均未落 main，fetch 无新件）——本窗认领 **R152**（先落保号/后到让号沿守，
  提交前重读 HEAD 末节复验）。
- 工作树在途件全归他窗：INPUT-W3（game_input.rs/game_input/modes.rs/battle_input_e0335c.rs/4 新文件）、
  FXENV-EV5（probe_e0313e*/e0313e 摘要）、E0211-EV3（battle-e0211-ev3 计划）、UANIM-W5（unit_anim/execute.rs
  在途未现）——零触碰。

## 证据 ID 与资源依赖（查库先行，命中即引零重复取证）

- 主证据：`evidence/summaries/jgap-ev-static.txt` §Q5（786..839 行：FUN_6f473110 全 26 条＋FUN_6f473180
  唯一 E8 调用者 0x6f472288∈FUN_6f472160＋0x6f473a70 调用面）＋`docs/evidence/e0278.md` 增补（JGAP-EV）
  blight 两体定界与面⑦。
- 关联在库：`docs/evidence/e0327.md` §4 C8.1（SetBlightRect 128 对齐＋`0x6f472713: mov dl,0x20`）
  ＋U3（0x6f473a70 刷写驱动面）＋`evidence/summaries/e0327-player-trig-geom-timer-static.txt`
  CRT.blight128/64 常量钉；`docs/evidence/e0328.md` §3/SetBlightPoint 链＋U-M12（产品近似登记）＋
  `evidence/summaries/e0328-supp1-static-asm.txt`（6f472160/6f473180/6f473a70 三体前段＋SetBlight
  本体全档）；`docs/evidence/e0253.md` §6 行 48（SetBlightLoc 契约：player+loc 双门→slot byte，
  实参形吞——本窗补钉）；`docs/evidence/e0211.md` slot18 存档序列化（FUN_6f27bc30×6 字段＋
  FUN_6f04e1d0=E-0210 写原语同体）；`crates/war3/src/save/content.rs`（TRIGGER_SAVE_FIELDS 先例＋
  WireWriter 原语义）。
- **消费窗补录（零桥 capstone 直读 Game.dll=e04d1716…，先例=R145 消费窗补录；诊断脚本
  `.local/probe_jgap_q6_tail.txt` 输出留 .local 不入仓）**：
  1. **SetBlightLoc 本体 0x6f1f3f80 全 32 条**（e0253「实参形吞」收口）：player 门 0x6f1d03d0（null
     je 静默 ret）→`mov cl,[eax+0x30]`（slot byte）→`mov edx,1; shl dx,cl; movzx esi,dx`（mask，
     16 位移位）→loc 门 **0x6f1d0010**（null je 静默）→x=[loc+0x24]、y=[loc+0x28]→`call 0x6f02f150`
     （域钳点对）→`mov edx,[ebp+0x10]`（**radius 实参**）→`push 0; push esi; push [ebp+0x14]`（add）→
     `call 0x6f472160`；native 签名 `(Hplayer;Hlocation;RB)V` 四参（native_table 行 2376 在库同形）。
  2. **FUN_6f472160 尾段（0x6f472258..0x6f472310，全函数 138 条止于 ret 0xc）**：`mov esi,[ebp+8]`
     （add）→局部装 `{ax,ay,0}`（[ebp-0x2c/-0x28/-0x24]）＋`[ebp-4]`=对齐半径→`mov ecx,[0x6fbe4238]`→
     `mov ecx,[ecx+0x34]`（grid）→推 `&r'`、`&{ax,ay,0}`、`[ebp+0xc]`(mask)、esi(add)→**`call 0x6f473180`
     @0x6f472288**（jgap §Q5 站位对合）→`test esi,esi; je 0x6f4722b8`：≠0 支=布防 `call 0x6f02f3c0`
     （推 esi、0x6f472880、0、0、0x4fb0000、0、&r'；ecx=&ax、edx=&ay）→`ret 0xc`；==0 支=移除路
     `{ax,ay,r',[ebp+0x10],0}`→`call FUN_6f3f7f90`→`mov edx,0x6f472bd0; mov ecx,eax; call FUN_6f02f230`
     →`call FUN_6f472d60`（flag 槽置 1）→`mov edx,0x6f472bf0; mov ecx,eax; call FUN_6f02f230`→
     `ret 0xc`。**勘误候选（归属 e0278）**：jgap §Q5 摘要「0x6f473a70 调用者 0x6f4724ca∈FUN_6f472160」
     归属失准——FUN_6f472160 实止于 0x6f472310（ret 0xc＋序言填充），0x6f4724ca ∈ **FUN_6f472320**
     （SetBlightPoint 核）。
  3. **0x6f473a70 刷写原语全 69 条（ret 0x18＝6 栈参）**：this=ecx（grid）；flag=[ebp+8]、value=[ebp+0xc]、
     x0=[ebp+0x10]、y0=[ebp+0x14]、x1=[ebp+0x18]、y1=[ebp+0x1c]；负→0（test+cmovs）；上界钳
     `[this+0x60]-1`/`[this+0x6c]-1`（cmp+cmovb 无符号，四角同形）；`cmp [ebp+8],0; je 0x6f473adf`
     分支：≠0 支 `cmp esi,edi; ja 0x6f473af9`（y0>y1 跳过）→行循环 `call 0x6f2332d0(this,row=y0,x0,x1,
     value)`（推 value、x1、x0、y0）→`inc esi; cmp; jbe` 回环；==0 支同循环 `call 0x6f2334f0`；两支
     均 `ret 0x18`。
  4. **FUN_6f472320 SetBlightPoint 核（0x6f472320..0x6f472528，73 条）**：点 ±64/128 对齐（align 形同
     FUN_6f472160 中心）→`mov dl,0x20; lea ecx,[ebp-0x34]; call 0x6f0304f0`（单格寻路位写）→add≠0
     布防 `call 0x6f02f3f0`（4 参形：ecx=&点域、edx=0x4fb0000、推 0/0/callback/add）→两次
     `call 0x6f1ce680`（world_to_grid_cell）→刷写 `call 0x6f473a70`（**value=[ebp+8]=mask**、flag=esi=add）
     →add==0 移除支（FUN_6f3f7f90＋stat tag 0x6f472bd0/0x6f472bf0 同形）。
  5. **SetBlightRect 本体 0x6f1f4030 全 35 条**：player 门 0x6f1d03d0→**rect 门 0x6f1d0790**（null 静默）→
     CRect 四边拷贝 `[edx+0x24]=min_y/[+0x28]=min_x/[+0x2c]=max_y/[+0x30]=max_x`（栈拷贝 [ebp-0x10..-4]）→
     `edx=[ebp+0x10]`(add)→slot byte→mask→`call 0x6f472530(ecx=&栈拷贝, edx=add, [ebp+8]=mask,
     [ebp+0xc]=0)`。**FUN_6f472530 SetBlightRect 核（..0x6f472790，112 条）**：四边就地 ±64/128 对齐
     **回写栈拷贝**（[edi+0]/[edi+4]/[edi+8]/[edi+0xc] 各双写站——**edi=&栈拷贝非原 rect 对象，原 rect
     不变异＝产品现臂不回写为字节忠实**）→corner_fetch 0x6f76d960→`mov dl,0x20; mov ecx,edi;
     call 0x6f0304f0`（push=add）→grid=[game+0x34]→两次 0x6f1ce680（min 边对/max 边对）→刷写
     `call 0x6f473a70`(flag=add、value=mask、四角=格变换产物)→**add≠0 才布防** `call 0x6f02f3f0`
     （ecx=&拷贝、edx=0x4fb0000、推 0/0/callback/add）→`ret 8`。

## 证据契约（写码前钉死；期望值全部机械取自摘要在库行/本窗补录直读，不取自本实现输出）

1. **①FUN_6f473110 blight 域序列化写体**（jgap-ev-static.txt §Q5 791..830 全 26 条）：ecx=域对象
   (this)、[ebp+8]=流写器、`ret 4`；写序＝FUN_6f04e1d0(dword 写原语) {+0x20,+0x38}→FUN_6f0527d0
   (f32 写原语) {+0x40,+0x48,+0x50}→FUN_6f04e1d0 {+0x54,+0x58}——**七字段序
   [e1d0,+0x20][e1d0,+0x38][27d0,+0x40][27d0,+0x48][27d0,+0x50][e1d0,+0x54][e1d0,+0x58]**；
   f32 写站寄存器形=`mov eax,[edi+off]→lea edx,[ebp+8]→mov [ebp+8],eax→call`（值经栈槽、edx=&槽、
   ecx=写器）；dword 写站形=`push [edi+off]→call`；0x6f473160=体中段标号非入口（尾段=+0x58 写+ret 4）；
   vt 基=0x6f9adca0（+0x50=槽20＝SaveGame 序列化环 `call [eax+0x50]` 域；.rdata 引用 0x6f9adcf0）。
   验收：`BLIGHT_SAVE_FIELDS` 七元序常量＋`blight_domain_save_write` 输出字节序 dword,dword,f32,f32,
   f32,dword,dword（28 B）＋vt/标号锚常量。
2. **②FUN_6f472160 SetBlightLoc 核链**（e0278 面⑦＋本窗补录 1/2）：中心两轴
   `align_blight_coord`（comiss [0x6fbb81d4]=0.0f 门→±[0x6fbede74]=64 soft_add→[0x6fbede70]=128
   fmod→soft_sub；既有单源复用）；**半径 align＝恒 +64 形**（无符号门：0x6f472225 `push 0x6fbede74`
   直推）＝`t=soft_add(v,64); soft_sub(t, fmod(t,128))`——向量：0→0.0f、1→0.0f、128→128.0f、
   256→256.0f（位型断言）；tile 核调用站 0x6f472288＝ecx=grid([game+0x34])、栈 (add, mask,
   &{ax,ay,0}, &r')——tile 核体未逐＝依赖接口沿留（内部 7 刷写站 0x6f473355/336e/3382/339e/33b3/
   3983/3a5a＝jgap §Q5 直录）；add≠0 布防记录（事件 0x4fb0000＋callback 0x6f472880＋0x6f02f3c0 七推
   形）；add==0 移除记录（FUN_6f3f7f90 walk＋stat tag 0x6f472bd0/0x6f472bf0 对）；mask＝
   `1u16<<(slot&31)` 16 位移位（slot≥16→0；x86 count&31）。SetBlightLoc 本体门序：player 门→
   loc 门→双门 miss 皆静默 void。验收：门静默/位型/记录域/布防门控。
3. **③0x6f473a70 刷写原语**（E-0327 U3 关系＋本窗补录 3）：六栈参 (flag,value,x0,y0,x1,y1)、
   ret 0x18；负→0；钳 [0,W-1]×[0,H-1]（W=[this+0x60]、H=[this+0x6c]，cmovb 无符号）；flag≠0→
   行循环 FUN_6f2332d0(row,x0,x1,value)、flag==0→FUN_6f2334f0、y0>y1 零行。验收：钳向量
   （负→0、上界钳、越上界角）、行序与支选择、value 透传；调用面登记（0x6f4724ca∈FUN_6f472320
   SetBlightPoint 核〔jgap §Q5 归属勘误候选〕、0x6f472765∈FUN_6f472530、tile 核体内 7 站）。
4. **SetBlightRect 升级**（本体补录 5）：CRect 布局边拷贝（min_y,min_x,max_y,max_x）→四边
   align_blight_rect（既有单源）→`0x6f0304f0 dl=0x20` 寻路位写（既有 apply_blight_pathing_bit
   单源沿守）→刷写记录（flag=add、value=mask、角=格变换）→**布防仅 add≠0**（0x6f02f3f0 四参形）；
   原 rect 对象不变异。验收：BlightWriteRecord 增域（player_mask/event_armed/brush）＋布防门控布尔
   ＋C8.1 对齐向量沿守（既有 e0327 套件）。

## 产品落码范围

- `crates/war3/src/save/content.rs`：①七字段序常量＋面＋`blight_domain_save_write`＋SAVEGAME_PENDING
  增行（blight 域面捕获源/枚举序未证不入五面模型）。
- `crates/war3/src/world_runtime/player_trig_geom/blight_core.rs`（新模块）：align_blight_radius、
  BlightBrushCall＋`blight_brush_6f473a70`、BlightTileCoreCall、BlightLocWriteRecord＋
  `blight_loc_write_6f472160`（②③站级转录＋记录）。
- `crates/war3/src/world_runtime/player_trig_geom/mod.rs`：mod 挂载＋re-export。
- `crates/war3/src/world_runtime/player_trig_geom/geom_region.rs`：GeomRegionStore 增
  blight_loc_log/blight_brush_log；BlightWriteRecord 增 player_mask/event_armed/brush_cell_range；
  apply_blight_rect 签名增 mask（刷写记录＋布防域）。
- `crates/war3/src/script_runtime/player_trig_geom_natives/geom_region.rs`：SetBlightRect 派发升级
  （slot→mask 传递）。
- `crates/war3/src/script_runtime/tick_exec/native/units.rs`：SetBlightLoc 拒面→真臂（四参
  player/loc/radius/add；门静默；核链转录；格效果＝blight_disc_cells(U-M12 最小读法沿用)×
  apply_blight_cells 单源）。
- `crates/war3/tests/battle_blight_core_e0278.rs`（新套件）＋`crates/war3/tests/melee_e0278.rs`
  （SetBlightLoc 旧拒面锚按证据退役＋头注登记）＋`crates/war3/tests/native_coverage_audit_e0211.rs`
  （如需——ArmedOk/Reject 计数为打印面，先跑后核）。

## 未决项（沿留登记，不猜不冒充）

1. FUN_6f473180 tile 核体未逐（前段以外）——产品=依赖接口记录（BlightTileCoreCall）；其内部逐格
   判式与 7 刷写站实参推导沿留（SetBlightLoc 格效果沿 U-M12 最小读法＝blight_disc_cells，登记
   与 E-0328 U-M12 同源同界）。
2. 刷写行填两 callee FUN_6f2332d0/FUN_6f2334f0 体未逐——产品=行站记录承载（刷写格集/寻路位经
   既有单源写，雾格 per-cell 值语义沿留）。
3. 0x6f1ce680 world_to_grid_cell 网格对象原点/缩放字段未取——产品格量化沿既有
   pathing_cell_of/blight_cell_of 口径（U-M12 同源）。
4. blight 域对象字段语义（+0x20..+0x58 七域）未证——面=raw 承载；SaveGame 序列化环枚举序与
   捕获源未证（SAVEGAME_PENDING 增行）。
5. jgap §Q5「0x6f4724ca∈FUN_6f472160」归属勘误候选（实∈FUN_6f472320）——登记 e0278.md 消费
   注记，不改旧证原文。
6. U3 视觉格网过渡动画/建造合法性联动沿留（E-0327 U3 原边界）。
7. 0x6fbb81e0（tile 核前段 soft_mul 第二常量）值未取（BSS 运行期面）。
8. 布防事件 0x4fb0000/回调 0x6f472880 的消费域（事件系统）未接线＝记录承载。

## 验证口径

聚焦口径：新套件 battle_blight_core_e0278＋同域回归（battle_player_trig_geom_e0327、
battle_recycle_guard_e0278、melee_e0278、melee_closure_audit_e0269、jass_tick_exec_e0211_e0231、
native_coverage_audit_e0211、battle_terrain_widget_e0314〔寻路位同域〕）＋cargo check -p war3
＋触及件 rustfmt --edition 2021。全量未跑（多窗口令 2026-12-05）。

## 验证结果（收班回填）

**验证环境＝隔离树**（`.local/jgap-q6-iso`：git archive HEAD=6ed340ac＋本窗十文件叠加、独立
target、testdata Junction）——主目录自本窗班中起被多窗竞写（tick_consumers.rs/world_state.rs/
attack_chain/**/unit_anim/**/stream_vm.rs 等 M 态在途件，且曾瞬态破编译：TimerDomain
`last_refresh_048` 初始化缺字段＝他窗中段态，后自愈），主目录全量信号不可采信，按
HUD-SESSION（R142）先例转隔离树。

- 新套件 `battle_blight_core_e0278`：**9/9**（evidence_anchors／save_write_transcription／
  slot_mask／align_radius_vectors／loc_core_record／brush_primitive／set_blight_loc_arm／
  set_blight_rect_upgrade／core_va_anchors）。首跑 2 红＝**期望笔误非产品行为**，当轮修正：
  ① `align_blight_radius(-64.0)` 实为 **−0.0f（位型 0x80000000）**＝软加精确抵消符号沿首
  操作数（e0231 emu T2 elapsed=−0.0f 同族软浮点语义），我误写 +0.0；② brush_cells 期望把
  aligned[2]/[3]（max_y/max_x）轴标写反，实读 `[x0,y0,x1,y1]=[0,0,2,0]` 正确。
- 同域回归八套件全绿：battle_misc_ui_flow_e0328_bridge 14／battle_player_trig_geom_e0327 7／
  battle_recycle_guard_e0278 13／battle_terrain_widget_e0314 8／jass_tick_exec_e0211_e0231 20／
  melee_closure_audit_e0269 1／melee_e0278 11／native_coverage_audit_e0211 15（合计 98/0）；
  rustfmt 后回填隔离树复跑九套件（含新套件）全绿零漂移。
- `native_coverage_audit_e0211` 计数：本窗翻面 **ArmedOk 1185→1186 / ArmedReject 106→105**
  （全表 1186/105/0/0/0，common.j 面 1137/24）——单变量实验（隔离树临时还原 HEAD 拒面形）
  实测 HEAD 形＝1185/106；**与 R145 班在档叙事「1184/107」相差 +1/−1**＝R145 之后班间其他窗
  翻面未入其账目（如实登记，不代改他窗叙事、不追认归因）。
- `cargo check -p war3 --all-targets` EXIT=0 零错误、触及件零警告（隔离树＝HEAD+本窗件
  纯基；主目录 check 同样 EXIT=0，余 12 警告全他窗在途件〔drive.rs/attack_chain/
  game_input/router_arms/menuflow〕如实登记）。
- rustfmt 十触及件 --edition 2021 clean；melee_e0278.rs CRLF 保持（484 CR=484 LF 前后一致，
  rustfmt 自动保行尾未翻转）。
- LNK1104 风暴两轮（主树 save_e0067 等名单滚动、隔离树二轮 1→0）＝多窗共享盘面链接竞争，
  --no-run/重跑循环收敛，非本窗归因。

- **让号后新基复验（2026-12-07 HEAD 前移 ab47abdc=R151 后）**：隔离树重建（git archive
  ab47abdc＋本窗十件叠加、独立 target、testdata Junction）首轮即全绿＝新套件 9/9＋同域回归
  八套件 98/0；`cargo check -p war3 --all-targets` EXIT=0 零错误触及件零警告；audit 全表面
  **ArmedOk=1186/ArmedReject=105/0/0/0**（common.j 面 1137/24）——ab47abdc 基与本窗翻面
  +1/−1 相容（R146..R151 六班零净翻面）。全量未跑（多窗口令 2026-12-05）。

## 号位史

开工（HEAD=6ed340ac 末节 R145）读台账与 INDEX-battle.md（R146 INPUT-W3／R147 FXENV-EV5 已被他窗
认领未落库）认领 **R148**；班中验证完成、准备账目时重读共享文档，发现 HEAD 已被他窗推进至
**ab47abdc**（R146 INPUT-W3／R147 FXENV-EV5／R148 BOOLEXPR-EV3／R149 HUD-EV5／R150 JGAP-Q8B-W／
R151 UANIM-W5 六窗相继先落保号）——本窗初认 R148 已被 BOOLEXPR-EV3 占号，按先落保号/后到让号
**让号改取 R152**（追加前重读 HEAD=ab47abdc 末节 R151 核定）；任务记录/消费注记/units.rs 注/
两套件注释内 R148 字样一并改 R152。撞面检查：本窗十代码/测试/详情档文件在 6ed340ac..ab47abdc
间零他窗触碰（仅三共享文档被推进——增量一律自新 HEAD 字节构造）。验证基点如实注记：隔离树首建
基=6ed340ac＋本窗件（9/9＋98/0 计数属此基），让号后于 ab47abdc 基重建隔离树复验（见验证结果
补注）。
