# battle-fxenv-u13w-20261207（FXENV-U13-W 纯消费写码窗，对局线）

## 目标

消费 E-0313 增补（FXENV-EV6，R153，提交 1130636d）交付的消费接口——光照域模型槽读写闭环精确化三件：

1. **①ec20（FUN_6f18ec20）merge-write 契约落码**：宿主槽读改写核＝`FUN_6f18ea90(edx 直通)` 读现值 → `param_2` 位 0/1/2＝x/y/z 保留现值旗逐分量合并 → `FUN_6f18e850(3,&vec)` 写回同槽；栈=(&vec,flags)、edx=槽号直通（Ghidra 渲染第二参=栈参 flags 非 edx 的对勘结论照录）——产品 EV4 面（daynight.rs `read_host_slot`/register 链）接 merge-write 形。
2. **②装载链标旗协议落码**：FUN_6f0956b0 模型设置记录施加体＝[this+0x98] rec 旗 &4→ed50(rec+0x28) 刻度／&1→ec20(rec+4,0) 槽 7 位写／&2→ed50 度→弧度旋转／[rec+0x2c]==1→ec20(rec+0x14,0) 槽 8 写 else ed50(rec+0x24)/ed50(rec+0x20) 双值；尾 entry+0xc|=entry+0x10|1 入口旗标记 ↔ 读核 e700 entry+0xd&4 点火＝**写侧标旗→读侧刷新读写闭环**——产品 `read_host_slot` 的 entry+0xd 门语义按标旗协议精确化（EV4 已落 entry+0xd&4 刷新门——补写侧标旗模型面）。
3. **③55 站 edx 权威表（槽族 {0,1,4,5,7,8} 全谱）与四条 EV5 edx 勘误**（0x6f2bada7→4/0x6f3934f4→1/0x6f2d849b→1/0x6f394093→4）照录进产品槽语义注记（槽 0 全屏 quad 位/槽 1 Ping 位/槽 4/5 控件位——只注记不建模无臂域）。

## 身份与开工核对（实跑）

- HEAD＝e094d30d77852c5030297f664716380a67236bdb（R154 TIMER-W2，与台账末节 R154 吻合；任务书「当前 HEAD=R154」核定）。
- War3.exe sha256＝487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2（certutil 实跑）；Game.dll sha256＝e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（certutil 实跑）——与任务书/E-0313 档头一致。
- git status M 态件全部落在任务书列名的在途窗文件面（HUD-W6＝game_hud/**＋session_hud；Q8B-EV2＝e0319.md＋probe_e0319q8b；UANIM-EV5＝probe_e0336e＋（工作树 M e0335.md/e0213.md＝归属不明按他窗在途不碰）；JGAP-Q7-W 并行新建）——本窗零触碰。
- 本窗文件面＝`crates/war3/src/world_runtime/fx_env/**`＋触及套件（battle_fx_env_e0313 系＋world_entry_fxhost_e0231_e0313）。

## 证据 ID／资源／REA 依赖（查库命中即引，零新取证）

- E-0313 增补（FXENV-EV6）§C/§D（docs/evidence/e0313.md:579-594）：ec20 merge-write 定谳、55 站权威表、装载完成链体级、entry 结构 {+0xc 旗,+0xd 位旗,+0x10 掩码,+0x1c 12B}（表基身份沿留）、槽语义。
- 摘要 `evidence/summaries/e0313f-fxenv-ev6-static.txt`（sha256 b12cb15763c6188867263958b3122259b5448488d8479b046293f71d634a0036，184/184）：§4 站清单（ea90 22 站/ec20 33 站/五启发式站复钉）、§6 权威容器表＋分布 {0:5,1:16,4:5,5:1,7:14,8:13}。
- EV6 raw 六件体级复读（本窗消费）：
  - `out-20261207131359-e0313f-ev6-resolve-mwvv.json` batch_decompile：**FUN_6f18ec20 全形伪码**（local 12B 预置清零→`FUN_6f18ea90(&local_10)`→param_2&4/2/1 三分支逐分量合并→`FUN_6f18e850(3,&local_1c)`）；FUN_6f05df90 EvtSched 带体（本窗非消费面）。
  - `out-20261207133758-e0313f-ev6-b3-xy56.json` batch_decompile：**FUN_6f0956b0 全形伪码**（[ecx+0x98]==0 早退；fae0/acquire；rec[0]&4→ed50([rec+0x28])；&1→ec20(rec+4,0)；&2→ed50(([rec+0x10]×3.1415927)/180.0)；[rec+0x2c]==1→ec20(rec+0x14,0) else ed50([rec+0x24])→ed50([rec+0x20])；尾 `dword[edx+0xc] |= dword[edx+0x10] | 1`；a2570+f1a0 release）；**FUN_6f094e00 同形**（控件施加体：[ecx+0]&0xc/8/0x20/2/0x10/1 门→ec20(this+12/+18,0) 槽 4/5＋eba0 色＋ed50 刻度）。
  - `out-20261207132711-e0313f-ev6-b1-f5ra.json`：**FUN_6f094dd0 标旗习语助手本体**（`in_ECX+0xc |= in_ECX+0x10 | param_1`）；55 站 resolve 权威容器表（0x6f2bada7→0x6f2baa70、0x6f095705/755→0x6f0956b0、0x6f094e2c/e85→0x6f094e00 等逐站）。
  - `out-20261117045337-ev-p2-huddyn-f-round4-vsdl.json`（在库）：FUN_6f2baa70 伪码＝同习语 `puVar5=(uint*)(in_ECX[0x7f]+0xc); *puVar5 |= *(uint*)(in_ECX[0x7f]+0x10) | 5`（mark=5 形）＋{−1,0.8,−1} 形 ec20(&local,0) 站。
- E-0313 增补（FXENV-EV4）C/D/F 节：记录结构（+0xc 类型/+0xd 门 bit0/1/2/+0x10 cbfn/+0x14 ctx/+0x18 flag/+0x1c 快照）、e700 刷新门全式、装载态分支。
- 消费注记六（R136，b15b927c）：产品 read_host_slot/register_host_slot_callback/LightSlotRecord 现状（本窗直接扩展面）。
- E-0336 事实①（vt+8 无提交双源）——沿消费注记六勘误候选口径不动。

## 未决项（登记，归取证归属窗）

1. **FUN_6f18e850 体未逐**＝写侧依赖接口：ec20 合同＝「写回同槽」，产品按 12B 快照写回承载；e850 自身门/宽/链缓存处理未取证（EV6 §C「ec20 体内唯一槽写站」）。
2. **ed50/FUN_6f18eba0 体未逐**＝标量依赖接口（刻度/旋转/色施加）：施加体模型只记值不造槽效果；eba0（色）不在 FUN_6f0956b0 臂内（0x6f094e00 同形有）＝只注记。
3. **fae0/a2570/f1a0**＝引用计数 acquire/release 对＝引擎内存机制不承载（EV4 §C 同族先例）。
4. **ec20 站隐藏接收者（ecx）未取证**（ Ghidra 渲染不可见）：施加体两 ec20 站的表基归属未证——产品按宿主槽表（read_host_slot 同面）显式承载＝登记。
5. **+0x10 双读法冲突**：EV4 C（槽记录 +0x10=cbfn）vs EV6 D.2（entry 结构 +0x10=掩码）——同一偏移两读法未裁决＝表基身份沿留；产品分立承载（cbfn 与 entry_mask_10 两字段互不合并互不回写）。
6. **引擎 mask 真值未取证**：标旗习语 `[entry+0xc] |= [entry+0x10]|mark` 的 mask 运行期值无数据——闭环测试用显式输入 mask=0x400 演示字节力学（0x400→+0xd bit2），不宣称引擎值。
7. **EV6 §C 节内张力（勘误候选候选登记，不改证据原文）**：0x6f2bada7∈FUN_6f2baa70（b1 resolve 权威＋勘误→4），该容器唯一 ec20 站＝伪码 {−1,0.8,−1} 形写站；而 §C 槽 0 行引用「0x6f2baa70＝Profile 屏构造」为槽 0 形写站——勘误后该例站属槽 4，§C 槽 0 行例证站归属须取证窗复核。
8. **旋转臂算术精度形未钉**：b3 伪码 `(deg × 3.1415927) / 180.0` 为 Ghidra 浮点渲染，x87 双舍入 vs SSE f32 链未取证——产品 f32 链承载＝显式口径。
9. 沿留（EV6 §D/§G 原单不动）：根 CGameUI 槽 9 派发站、宿主表基址按接收者分立归属、FUN_6f05df90 寄存器实参装载站、槽 flags≠0 部分写站（6 站 flags 寄存器承载未逐）、18 站容器业务命名。

## 实现范围（证据契约）

### C-U13-1 merge-write 核 `merge_write_host_slot(index, vec, flags)`（FUN_6f18ec20 全形）

- 契约：①读半边＝`FUN_6f18ea90(&local)`（edx=槽号直通；站 0x6f18ec45 体内直调＝edx 直通结构证）＝读核 e700 全式（武装 bit2→刷新分派后再取值）；伪码 local 12B 预置清零→ea90 全写 12B＝产品 read_host_slot Some 全 12B 等价。②合并＝param_2 位 0/1/2（bit0=x、bit1=y、bit2=z）置位＝保留现值、位清＝取实参分量（伪码三分支顺序 4→2→1，逐分量无交互＝序无观察差）。③写半边＝`FUN_6f18e850(3,&vec)`（"3"＝死栈参同 ea90 习语）＝依赖接口（未决 1）。
- 验收输入/预期：槽表快照 [a,b,c]、flags∈{0,1,2,4,7} 五位型 → 逐分量替换/保留矩阵逐位断言；flags=0x7 全保留＝快照逐位不变；缺链/缺槽＝None 零效果（沿 U-5 显式安全口径）。
- 对勘注记照录：Ghidra 渲染第二参=栈参 flags、edx 不可见（0x6f368d60 站伪码第二参 0 vs 字节钉 mov edx,1 对勘＝EV6 §C 原话）。

### C-U13-2 施加体 `apply_model_settings(rec, entry_index)`（FUN_6f0956b0 全形）

- `ModelSettingsRecord` 字段＝b3 伪码体级：`flags:u8`(rec+0)、`slot7_vec:[f32;3]`(rec+4..+0xc)、`rotation_degrees:f32`(rec+0x10)、`slot8_vec:[f32;3]`(rec+0x14..+0x1c)、`scalar_20:f32`(rec+0x20)、`scalar_24:f32`(rec+0x24)、`scale_28:f32`(rec+0x28)、`form_2c:i32`(rec+0x2c)。
- 臂序（伪码顺序）：rec==None（[this+0x98]==0）零效果 → fae0 acquire（不承载）→ &4→刻度臂（ed50 依赖，记值）→ &1→槽 7 merge-write（`merge_write_host_slot(7, slot7_vec, 0)`；站 0x6f095705＝edx 7）→ &2→旋转臂（`rotation_degrees × 3.1415927 / 180.0` f32 链；ed50 依赖，记弧度）→ form_2c==1→槽 8 merge-write（站 0x6f095755＝edx 8）else→双标量（先 +0x24 后 +0x20，序钉）→ 尾标旗 `mark_entry_flags(1)` → a2570/f1a0 release（不承载）。
- `ModelSettingsApplyReport` 审计面：scale_arm/rotation_radians/slot7_merged/slot8_merged/scalar_arms/flag_marked。
- FUN_6f094e00 同形（控件施加体）只注记不建模（臂域归控件窗，登记）。

### C-U13-3 标旗协议 `mark_entry_flags(mark)`（写侧标旗模型面）

- 习语字节形：`dword[entry+0xc] |= dword[entry+0x10] | mark` ⇒ `entry_flag_0c |= (v & 0xff)`、`gate |= ((v >> 8) & 0xff)`（v=mask|mark）；[+0xe]/[+0xf] 字节产品未承载（读核门域外＝登记）。
- mark 值钉：施加体=1（FUN_6f0956b0 尾段字面）、0x6f2baa70 同习语=5、助手 FUN_6f094dd0=param_1。
- 闭环：mask=0x400（显式输入）→ gate bit2 武装 → 下次 `read_host_slot` 分派刷新（EV4 D 全式）＝「装载/设置施加→标旗→下次槽读触发刷新回调」产品承载。
- `LightSlotRecord` 新增 `entry_flag_0c:u8`（[entry+0xc]；EV4 C 读法＝类型字节 slot0/1=6/3）与 `entry_mask_10:u32`（[entry+0x10]；双读法冲突见未决 5）。

### C-U13-4 55 站权威表＋四勘误＋槽语义注记（只注记不建模）

- 常量表：直调 FUN_6f18ea90 21 站＝槽 7×11＋槽 8×10；包装 FUN_6f18ec20 33 站分布 {0:5,1:16,4:5,5:1,7:3,8:3}；合并 {0:5,1:16,4:5,5:1,7:14,8:13}。
- 四勘误表（地址,勘后 edx）：(0x6f2bada7,4)/(0x6f3934f4,1)/(0x6f2d849b,1)/(0x6f394093,4)——启发式把 push 0 栈参误读为 edx=0（EV5 已标非断言面）。
- 槽语义注记（EV6 §C 容器体级消费面）：槽 0＝UI 全屏 quad 位／槽 1＝Ping/标记位（PingColor/PingAttackColor/PingWaypointColor MiscData 键＋相机界钳位＋16 项环形）／槽 4/5＝UI 控件位/尺寸（0x6f094e00 施加体）／槽 7/8＝精灵绘制锚点读（FUN_6f182300 draw 体；帧宿主经 6f343150/6f3431c0 落 [+0x18c..0x194]）。
- 「kind 0/1＝唯一已知派发通道」收窄为槽族 {0,1,4,5,7,8} 全谱（EV6 §C 勘误语句照录）。
- 节内张力登记（未决 7）随注记落档。

## 测试（battle_fx_env_e0313d 沿守扩展，先契约后码）

1. `ev6_c_merge_write_core_flags`：五 flags 位型矩阵逐位＋武装读分派联动（merge-write 的读半边在门开时分派一次）＋flags=0x7 全保留＋缺链 None＋对勘常量钉（MERGE_FLAG_KEEP_X/Y/Z＝1/2/4）。
2. `ev6_c_applier_full_form`：全臂序（&4/&1/&2 同开→三臂序审计）＋form_2c==1/else 两支（else 双标量序 +0x24→+0x20）＋rec=None 零效果＋标旗 mark=1 落 entry_flag_0c＋槽 7/8 写读回断言。
3. `ev6_c_flag_mark_protocol_loop`：mark 字节语义（低 8 位→+0xc、次 8 位→+0xd）＋mask=0x400 闭环（mark 后 read_host_slot 分派 1 次、门清）＋mark=5 形（0x6f2baa70 习语）＋mask 高半不落（+0xe/+0xf 未承载口径）。
4. `ev6_c_station_table_and_errata_notes`：EV6 摘要 §4/§6 锚行复读＋分布/勘误/槽语义常量机械断言＋0x6f18ec20 伪码锚（merge 序 4→2→1）在 raw 的体级锚行（以摘要/任务记录转录为准，raw 不进测试读路径）。

回归：battle_fx_env_e0313 8/8＋b 8/8＋c 6/6＋d（既有 8＋新 4）＋world_entry_fxhost_e0231_e0313 7/7；`cargo check -p war3 --all-targets`；rustfmt 触及件。聚焦口径，全量未跑（多窗口令 2026-12-05）。

## 验证结果（收班回填）

- **开工核对**：War3.exe/Game.dll certutil 实跑与档头一致（487622df…e0f2／e04d1716…0c3a）。
- **定向套件**（`cargo test --workspace --test <套件>`，主目录共享 target）：
  - `battle_fx_env_e0313d` **12/12**（原 8＋新 4：ev6_c_merge_write_core_flags／ev6_c_applier_full_form／ev6_c_flag_mark_protocol_loop／ev6_c_station_table_and_errata_notes）——首轮 3 红＝测试侧期望笔误三处（KEEP_Z 支保留源误写原值·⑤ 表误含槽 5 记录·mark=1 低字节 bit0 恒置漏算），产品行为按伪码正确，当轮修后全绿；追加过程两处自纠（KEEP_Y 在已变状态上断言、format 串花括号未转义、③ 未用 rec 字面量）同轮清。
  - 同域回归：`battle_fx_env_e0313` **8/8**＋`battle_fx_env_e0313b` **8/8**＋`battle_fx_env_e0313c` **6/6**＋`world_entry_fxhost_e0231_e0313` **7/7**。
  - rustfmt 两触及件后复跑（d 12/12＋e0313 8/8＋fxhost 7/7）零漂移。
- **`cargo check -p war3 --all-targets` EXIT=0**，触及件零新警告（21 条既有警告全在他窗域文件）。
- **rustfmt**：`daynight.rs`＋`battle_fx_env_e0313d.rs`（i/lf w/lf 纯 LF 保持；diff 811 insertions 0 deletions）。
- **LNK1104**：`--no-run` 六轮不收敛（失败名单浮动 3/6/4/4/5/3，全非本窗套件——render_terrain_overlay_wpm_e0298/uidref_e0042/mpq_e0025 等）＝多窗共享盘面竞争，非本窗归因；定向套件直跑零阻。
- **聚焦口径，全量未跑（多窗口令 2026-12-05）**。
- **evidence_index_format（收班补记）**：恢复提交后首跑 **4/5**——一红＝JGAP-Q7-W b1c497e9 原版 E-0278 行增补段「…(visitor 未决②定谳) (12-07)」56 字超 50（该窗当时未跑此测试；我字节保真复位使其浮出）；已按纪律缩至 48 字（去尾部日期标注，日期列本有）单独提交 `ec6958ec`。终态核对＝HEAD blob 机械复检全表零超限段＋台账梯次 R126..R159 零重复零缺位＋TRACKS 段序完整＋EVIDENCE 334 行零重复；盘面 EVIDENCE 与 HEAD 差异＝他窗在途编辑（blight-ev2 窗）非本窗面，其收口后跑全表自绿。

## 号位史（含撞号事故与恢复裁定）

- 开工 HEAD＝e094d30d（末节 R154）备认领 R155；班中 R155（Q8B-EV2 `4b3aae5c`）/R156（HUD-W6 `2cc46520`）两窗相继先落保号——本窗改认 R157（blob 构造前重读 HEAD=2cc46520 台账末节=156 核定）。
- **撞号事故与恢复**（三方同抢 R157，按「先落保号」提交序裁定）：
  1. JGAP-Q7-W `b1c497e9` **先提交保号 R157**（其 blob 基=2cc46520＝当时 HEAD，正当）；
  2. 本窗提交 `3760c061`：temp-index 基=b1c497e9（提交时 HEAD）但 blob 基=2cc46520（构造时 HEAD）＝**陈旧基盲区**——台账/TRACKS/EVIDENCE 三 blob 把 JGAP-Q7 的节/行/token 从树里删掉（正中 war3rs-window-toolkit「blob 竞速盲区」坑：提交前 diff 复核是唯一闸，本窗未做＝本窗责任）；
  3. UANIM-EV5 `470295b5`：blob 基同为 2cc46520 陈旧＝把本窗节与其自身外的增量全抹；`f8a70517` 其自修复恢复本窗节但误标 R157、自改 R158，JGAP-Q7 节仍缺位；
  4. **恢复提交（本窗执行，按 E-0319 坑先例「以对方提交为基重建」配方）**：自 HEAD=f8a70517 重建三共享文档——JGAP-Q7 三件增量字节保真复位（节/段/行自 b1c497e9 树提取）、本窗节改号 R158、UANIM 节改号 R159（正文除号位 token 外字节不动）；最终梯次＝R157=JGAP-Q7-W／R158=FXENV-U13-W／R159=UANIM-EV5，节头序 155→156→157→158→159、TRACKS 段序 159→158→157→156 降序、机械自检过。
- 他窗在途波及核对：HUD-W6 提交注记「他窗在途件（daynight/tick_exec state/presentation/e0335 等）零触碰零卷入」＝本窗 daynight.rs 在其提交中零触碰；JGAP-Q7/UANIM 两提交零触碰本窗代码文件（daynight.rs/e0313d 套件）＝代码面零损失，损失面仅三共享文档增量（已恢复）。

## 账目

- docs/evidence/e0313.md 消费注记七（直列追加，纯 LF，已落；号位 R158）＋EVIDENCE E-0313 行开发 token＋TRACKS TR-BATTLE R158 段＋对局台账 R158 节（三共享文档恢复 blob：.local/build_u13w_recovery_blobs2.py 自 HEAD=f8a70517 字节构造，JGAP-Q7 增量字节保真复位＋本窗改 158＋UANIM 改 159）。
- 号位：R158（三方同号撞号，提交序裁定，见号位史）。
- 提交：恢复提交一并入账；提交后 git diff 三共享文档逐行核三窗段落存在性；push。
