# BLIGHT-W2 纯消费写码窗任务记录（2026-12-07，对局线，台账认领 R161）

## 目标

消费 docs/evidence/e0278.md「增补（BLIGHT-EV2，R160，提交 4d08cb45）」交付的落码契约
C-B1..C-B7，升级 R152（JGAP-Q6-W）落码面：

- C-B1 tile 核三分支（FUN_6f473180 全形：esi≤1 单格 2×2／esi==2 十字环带 5 矩形／
  esi≥3 FUN_6f231ea0 行窗表逐行双行填）＋寻路位同形写站——闭合 R152 沿留「7 刷写站
  实参推导/逐格判式＝SetBlightLoc 格效果精确化接口」。
- C-B2 行填对全形（FUN_6f2332d0 OR／FUN_6f2334f0 AND-0x8000，u16 per-cell 值语义：
  置位=OR 玩家掩码多玩家位共存、清除=AND 0x8000 保 bit15 清玩家位）。
- C-B3 0x6f1ce680 坐标变换核（cx=int((x−[+0x48])×[+0x70])／cy=int((y−[+0x44])×[+0x74])
  ＋无符号钳 [0,W−1]×[0,H−1] 分支无分支形）。
- C-B4 CEffectBlight＋七字段语义（写体 FUN_6f473110／读对偶 FUN_6f472f40 序全同＝
  枚举序定谳；SAVEGAME_PENDING 收口；vt 实基 0x6f9adca8 勘正消费）。
- C-B5 0x4fb0000 可破坏物访客链（callback FUN_6f472880＝tag 0x2b773364 校验→retain→
  flag 门→FUN_6f6a63f0（[obj+0x20]&0x100 门→vt+0x98 致死槽＋or 0x100→FUN_6f6a6d60））。
- C-B6 周期泵步进（vt+0x0c 门 0xd01c1→FUN_6f473b10 重布防＋FUN_6f472930 步进体
  r'=f32([+0x54])×[+0x50]→FUN_6f472160 重驱＝扩张动画；移除重驱 FUN_6f472bf0 走查）。
- C-B7 寻路位 0x20 读写对（FUN_6f0304f0/FUN_6f030e80→FUN_6f030d70）＋IsPointBlighted
  薄包装＋0x6f41 两建造消费站登记（FUN_6f41cac0/0x6f41da8e）。

## 证据 ID 与资源/REA 依赖

- 主证：docs/evidence/e0278.md 增补（BLIGHT-EV2，R160）节＋
  evidence/summaries/blight-ev2-static.txt（213,613 B，sha256 65051d91…，双跑同哈希）
  ＋probe_e0278_blight_ev2_static.py（24/24 PASS）＋桥 raw
  evidence/raw/out-20261207143025-e0278n-blight-ev2-contain-tl8i.json（resolve×5 found）。
- 查库命中即引（零重复取证）：E-0269（FUN_6f02f3c0 空间查询核）、E-0309（0x4fb0000
  可破坏物掩码）、E-0327 C8.1/U3（SetBlightRect 刷写原语/寻路位）、E-0328 U-M12
  （blight 格量化产品近似面在案）·S4·增补一 item5（CRT BSS 值面）、TIMER-W2
  （FloatMini vt 0x6f96fd80/CAgent 基 0x6f95254c）、jgap-ev-static §Q5。
- 产品在库落码面（升级而非重造）：blight_core.rs（R152：blight_slot_mask/
  align_blight_radius/blight_brush_6f473a70/blight_loc_write_6f472160）、
  geom_region.rs（align_blight_coord/apply_blight_rect/blight_cells）、
  tick_exec/state.rs apply_blight_cells 单源、pathing_ops.rs（FUN_6f030d70 查询核）、
  save/content.rs BLIGHT_SAVE_FIELDS（序与 R160 写体序逐项一致，本窗只补语义注记）、
  misc world_aux.rs（blight_cell_of U-M12/blight_at/三臂）。
- 纯消费零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID。

## 证据契约与验收输入/预期（写码前钉）

1. **C-B1 三分支判式**（tile 核 ecx=grid、栈 add/mask/&点/&r'；esi=int(r'/128)）：
   - esi≤1（含 0）：单矩形格窗 x:[cx−1,cx]×y:[cy−1,cy]（2×2 含端）经刷写原语
     0x6f473a70；公共尾站 0x6f4739ee 世界矩形重建＋0x6f0304f0(dl=0x20)。
     验收：esi=0/1 均产 2×2 站（radius=0 不空刷——推翻产品 R152「radius≤0→零格」
     退化面为 U-M12 防御非原版行为）。
   - esi==2：五矩形十字盘（站 0x6f473355/336e/3382/339e/33b3）＝
     x:[cx−3,cx+2]×y:[cy−1,cy]／x:[cx−2,cx+1]×y:[cy−2,cy−2]／x:[cx−2,cx+1]×
     y:[cy+1,cy+1]／x:[cx−1,cx]×y:[cy−3,cy−3]／x:[cx−1,cx]×y:[cy+2,cy+2]，合计
     24 格；每矩形同支 0x6f0304f0 寻路位写。验收：esi=2 站表五矩形逐坐标断言。
   - esi≥3：FUN_6f231ea0 行窗表（8B/行 {x0off,x1off}，体未逐＝显式输入沿留）→逐行
     edi=cy−r..cy+r；x0=表[edi]+cx 钳 [0,..]（cmovs→0）、x1=表[edi+4]+cx 钳 [..,W]
     （cmovge→[this+0x60]）→FUN_6f2332d0(edi−1,x0−1,x1,mask)＋FUN_6f2332d0(edi,x0−1,
     x1,mask) 双行填（站 0x6f473699/6a7）；flag==0 支镜像 FUN_6f2334f0（站 0x6f473818/
     826）＋0x6f0304f0 push 0。验收：显式行窗表注入下逐行双行填站断言＋外层钳。
   - 产品行为面：SetBlightLoc/SetBlight 臂 esi≤2 换定谳矩形（精确化），esi≥3 保持
     blight_disc_cells U-M12 近似（行窗表内容沿留登记，注释更新）。
2. **C-B2 行填对**：格网=GridGeom{buf 基[+0x34]、log2W[+0x68]、W[+0x60]、H[+0x6c]、
   origin X[+0x48]、origin Y[+0x44]、invScale X/Y[+0x70]/[+0x74]}。row_ptr=
   [buf]+(row<<log2W)×2；row≥H jae 退；x0 负→0（cmovs）、x1 钳 W−1（cmovge）；
   逐 cell `or u16,value`（引擎奇偶双字合并=位等价逐 cell 形转录）／`and u16,0x8000`
   （双字形 0x80008000）。产品 blight_cells BTreeSet→BTreeMap<(i32,i32),u16> 玩家
   掩码格网（只写不读升级零回归）；remove=&0x8000（bit15 业务名沿留，产品 bit15 恒 0
   ＝空掩码删条目，行为面与现状等价）。
3. **C-B3 坐标变换**：cx=int(soft_mul(soft_sub(x,originX),invScaleX))、cy 同构 Y；
   无符号钳 [0,W−1]×[0,H−1]（sar31/not/and 无分支形位型转录）。字段值域（origin/
   invScale 运行期值）沿留＝GridGeom 显式输入。验收向量：origin=(0,0)/invScale=
   (1/128,1/128) 下 100→1（128 线右邻格）…等位型对拍。
4. **C-B4 七字段**：写序=读序=[BLIGHT_SAVE_FIELDS]（+0x20 dword/+0x38 add 旗/
   +0x40+0x48+0x50 f32 镜像三元/+0x54 步数/+0x58 u16 玩家掩码）；ref 走查序
   FUN_6f472a20={+0x20,+0x38,+0x3c,+0x44,+0x4c,+0x54,+0x58}（FloatMini 三子对象，
   序列化环不经过）；读体 FUN_6f472f40 f32 经 FloatMini vt[0] setter 写 +0x3c/+0x44/
   +0x4c 子对象（镜像 +0x40/+0x48/+0x50 同步）。vt 实基勘正 0x6f9adca0→0x6f9adca8
   （0x6f9adca0=InstanceGenerator<CEffectBlight> 尾槽；写体槽 vt+0x48=0x6f9adcf0
   数值不变）。验收：写/读转录对拍序断言＋vt 常量断言。
5. **C-B5 访客链**：布防形=FUN_6f02f3c0 七推(&r',0,0x4fb0000,0,0,0x6f472880,mask)＋
   mask≠0 门；callback=TRefCnt 门形（类 tag vs 0x2b773364 经 FUN_6f02fbf0 同判→inc
   [obj+4]→edx 旗≠0→FUN_6f6a63f0→dec/vt[0] 释放→ret 1）；FUN_6f6a63f0=12 条
   （[obj+0x20]&0x100 门→vt+0x98＋or 0x100→FUN_6f6a6d60(obj,0)）。落码=转录记录
   结构（不点火——事件系统沿留）。验收：常量/字段断言。
6. **C-B6 周期泵**：vt+0x0c 消息门 [arg+8]==0xd01c1→FUN_6f473b10（26 条）＝
   FUN_6f043700 重布防（[+0x48]=period f32，min 门 [0x6fb69c44]）＋FUN_6f472930(1)；
   步进体 FUN_6f472930（65 条）＝arg≠0→inc [+0x54]→r'=f32([+0x54])×[+0x50]→
   FUN_6f472160(&点(from [+0x5c]),&r',flag=[+0x38]≠0,mask=[+0x58],0) 重驱写核；
   [+0x30]≠0 清理支（0x6fb59398 阈语义沿留）；移除重驱 FUN_6f472bf0（56 条 walk：
   [+0x38]≠0∧[+0x20]&1 门→FUN_6f03e260 区域命中→FUN_6f472930(0)）＋FUN_6f472bd0
   （10 条：[+0x20]&0x200 门→FUN_6f405ed0）。落码=效果状态模型＋步进公式转录函数
   （运行期泵接线沿留——效果注册表派发站 FXENV 域）。验收：步进位型向量（0 步/多步/
   f32 步数乘子）。
7. **C-B7 读写对**：写原语 FUN_6f0304f0（dl=0x20）产品=apply_blight_pathing_bit
   单源沿守；读原语 FUN_6f030e80（位参 (bit<<24|bit) 打包）→FUN_6f030d70 产品=
   pathing_ops.rs FN_IS_PATH_CELL 沿守；IsPointBlighted 0x6f1e8250 "(RR)B" 薄包装
   （9 条）臂在库；0x20 位读者恰 4 站={0x6f1e825d,0x6f41cb16,0x6f41da8e,0x6f6a39d4}；
   0x6f41 两建造消费站 0x6f41cb16∈FUN_6f41cac0／0x6f41da8e（深体沿留＝建筑窗接口）。
   落码=站级常量登记。验收：常量表断言。

## 沿留（显式不猜）

FUN_6f231ea0 行窗表生成式逐项／0x6f41 两站深体（FUN_6f41cac0/0x6f41da8e）／效果
注册表派发站（FXENV E-0313 域）／FUN_6f473a10 死码候选裁决／esi≥3 支 ±384 世界重建
逐项／bit15 业务名／FUN_6f472930 [+0x40] 清理路径 0x6fb59398 阈语义／InstanceGenerator
create 槽运行期派发／GridGeom 字段值域（origin/invScale 运行期值）。

## 实现范围（文件面）

- crates/war3/src/world_runtime/player_trig_geom/blight_core.rs（C-B1/B2/B3/B5/B6/
  B7 转录＋常量组）
- crates/war3/src/save/content.rs（C-B4：BLIGHT_VT_BASE 勘正＋七字段语义注记＋
  SAVEGAME_PENDING 收口＋读对偶/ref 走查常量）
- crates/war3/src/world_runtime/player_trig_geom/geom_region.rs（blight_cells 掩码
  格网升级＋apply_blight_rect 格集写面）
- crates/war3/src/script_runtime/tick_exec/state.rs（apply_blight_cells 掩码形）
- crates/war3/src/script_runtime/tick_exec/native/units.rs（SetBlightLoc 臂 esi 分段）
- crates/war3/src/script_runtime/misc_ui_flow_natives/world_aux.rs（SetBlight/
  SetBlightPoint 臂升级＋对齐形格量化消费）
- crates/war3/src/world_runtime/misc_ui_flow/world_aux.rs（blight_cell_aligned 新增；
  blight_cell_of floor 语义不动——fmod 分解测试锚）
- crates/war3/tests/battle_blight_core_e0278.rs（扩展：C-B1..C-B7 新测 9 件＋既有 9 测沿守）
- crates/war3/tests/battle_misc_ui_flow_e0328_bridge.rs（**行为升级波及面修复**，外科式
  五处：blight_cells 掩码格网 BTreeMap API 波及〔contains_key/keys() collect〕＋
  SetBlight esi 分段后桥面 expect 换机械十字盘收缩集〔中心 (0,0) 负偏移角被刷写原语
  钳＝6 格忠实形〕＋SetBlightPoint/IsPointBlighted 对齐形格量化断言点对齐〔写点
  (100,300)→格 (1,2)、查询点取写格世界域内 (200,300)、清除点=写清同格〕——
  注：前三处 API/expect 补丁在班中被 SAVELD-W2 收班提交（0ebde286）工作树快照卷入
  落库，本窗提交只携带后续 IsPointBlighted 断言点三处）

多窗在途零触碰（TIMER-EV2/HUD-EV6/e0335.md 归属不明）；班中盘面变化：R161=FHDRV-W/R162=BOOLEXPR-W6/
R163=SAVELD-W2（0ebde286）/R164=HUD-EV6（4574cfc7）相继收班，本窗实取 R165；
班中出现 blight EV3 取证窗（?? probe_e0278_blight_ev3_static.py）——e0278.md 本窗增量
提交后须逐行核其段落零卷入。

## 号位史

开工（HEAD=6e84be2a 末节 R160）备认领 R161；班中 R161（FHDRV-W）/R162（BOOLEXPR-W6）/
R163（SAVELD-W2 0ebde286）/R164（HUD-EV6 4574cfc7）四窗相继落库，本窗提交前重读
HEAD=4574cfc7 末节=164 核定，让号认领 **R165**。

## 验证结果（聚焦口径，全量未跑（多窗口令 2026-12-05））

- **battle_blight_core_e0278：18/18**（既有 9 测沿守含 q5_set_blight_loc_arm/
  q5_align_blight_radius_vectors——vt 基断言按 R160 勘正升级 0x6f9adca8＋legacy
  dump 基对照；新增 9 测：w2_tile_core_three_branches/w2_row_fill_pair_semantics/
  w2_grid_cell_xform/w2_effect_save_read_write_order/w2_destruct_visitor_chain/
  w2_effect_step_pump/w2_path_bit_reader_sites/w2_set_blight_loc_branches/
  w2_set_blight_and_point_align）。
- **同域回归**：battle_player_trig_geom_e0327 7/7＋melee_e0278 10/10＋
  jass_tick_exec_e0211_e0231 23/23＋native_coverage_audit_e0211 9/9＋
  battle_fmod_e0330 15/15（blight_cell_of 触及面——floor 语义不动的锚测试沿守）＋
  battle_misc_ui_flow_e0328_bridge 14/14（波及面修复后）＝全绿。
- **cargo check -p war3 --all-targets：0 error**（rustfmt 后终检；触及文件零新增
  warning——crate 既有 12 warning 均他域文件）。
- rustfmt --edition 2021 十文件触及件；CRLF 检出件（state.rs/misc_ui_flow_natives/
  world_aux.rs）rustfmt 后行尾恢复 CRLF，`git ls-files --eol` 终检全列与检出基线
  一致。
- 期间 LNK1104 风暴（共享 target 多窗竞争）：--no-run 循环 10 轮收敛（失败名单浮动
  objdata/menu_lmcreate/jass_runtime/fontglyph/save_write_session/render_world_hud/
  game_client 轮换＝全非本窗套件，第 9 轮起零 error），定向套件直跑零阻。
- 位型实测登记（手抄公式机械对拍教训两例）：①align_blight_radius(383)=384（软 fmod
  447−63＝半整上收，383 与 384 同 esi=3——测试按软浮点实测钉）；②esi≥3 直调站级
  实参=x0−1（引擎直录 FUN_6f2332d0(edi−1,x0−1,x1,mask)——外层钳后 x0 再减 1，
  callee 内层 cmovs 钳负，站级转录忠实保留 −1）。
