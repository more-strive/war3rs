# 任务记录：E-0250 运动执行核消费刀（ev-movexec-consume，2026-11-17）

本窗=持续写码窗（运动执行轨道）。本刀=纯消费零新 REA job。

## 角色与认领

- 轨道：单位操作与运动关键链（TR-P2 世界运行链支线）；认领=E-0250 增补三
  （tailchain）消费——`UnitCommandRuntime::tick` Pending 阻塞的执行核落码。
- 查库核对：`docs/TRACKS.md` 359 行（E-0250 增补三收班行）明示「P2 写码窗后置」
  且无消费认领；`grep 运动执行/步进.*消费` 零占用。主树三取证窗在途成果
  （E-0268/E-0269/E-0250 增补三）不碰、不代提交；本刀只读其 e0250.md 增补三、
  `evidence/summaries/e0250-tailchain.txt` 与 `_dump/e0250-d1|c3|c4` 原始 asm。
- 哈希开工复核：Game.dll `e04d1716…0c3a` / War3.exe `487622df…` 吻合基线。
- 开工基 HEAD `ab1bc69e`。

## 证据依赖（全部在库/在登记）

E-0250 主班+增补一/二/三（asm 直读为准）：softfloat 族
（`asm_6f0527e0`(mul)/`asm_6f0528b0`(sub)/`asm_6f0529d0`(add)/`asm_6f052af0`(div)/
`asm_6f053ff0`(rcp)+`rcp_table_0x6f952fc0.hex`/`asm_6f054290`+`asm_6f054340`(sqrt)/
`6f053b90.c`(int→f32)）；步进合成 `asm_6f11ff20`；施加体 `asm_6f11fba0`；
位置双域 `asm_6f1095f0`/`asm_6f03ebf0`/`asm_6f10cb20`；速度装位 `asm_6f120320`；
重臂 `asm_6f11dfc0`；walker `asm_6f036fb0`；快照/队选 `6f106520.c`+勘正三；
常量窗 0x6fb59390/59470/59478；BSS 零镜像五处=显式供给。

## 本刀范围（刀1：执行核；tick 接线=刀2 后置）

1. `world_runtime/softfloat.rs` 新模块：七原语位级转录（截断式无 IEEE 舍入）+
   RCP_TABLE 1025×u32（与 `vm_exec::RECIP_TABLE` 同址同源，跨窗一致性断言）+
   isqrt32 位恢复式 16 迭代。
2. `world_runtime/motion_exec.rs` 新模块：
   - `step_compose`（FUN_6f11ff20 全式：dist2/门1/门2/dist/OUT_C/inv/OUT_B/
     尾乘窗 OUT_A 两输出式/零臂全输出=零元运行期值）；
   - `clamp_step`（fba0 夹取：t=min(min(OUT_C,[queue+0x48]−D81d8),*p4)，
     NaN 语义按 COMISS/CMOVA/JBE 正向式转录）；
   - 位置双域 `MotionProvider`（锚/帧外插读=6f1095f0 全式含 1e-4 flush 与
     帧差 int_to_f32 外插；对解=6f03ebf0；仿射写=6f10cb20 含漂移+delta+
     派发对/通知 journal）；
   - `re_arm`（FUN_6f11dfc0：旧条目|=0x10000、t'=max(t,1e-4)、serial++、
     due=last+t'、池化入队）+ `MotionQueue`（last/next_due/serial/pause 位）+
   - `walk_queue`（FUN_6f036fb0：暂停门/now=last+t/due≤now 到期臂/carry 容差
     2.13e-6 冲零/last=due→派发→last=carry）；
   - `apply_step`（FUN_6f11fba0 主序全转录：e4f0 位置/速度·p4 写槽/读 syn/
     对解/mirror 写/三槽 sub/ff20/夹取/|v|/角度/吸附臂 bf00/快照/重臂/速度装位/
     e4f0 清位）。
3. 未闭边界（结构化，不猜不吞）：角度主臂（6f1b6f70 门后 6f052db0 体未档）=
   `AngleValue::Unclosed`；FLT_MAX 三连（6f10c690/f460/f480）与 ce30 体=
   装位序列 journal `TrioUnclosed` 标记+vel+=delta 语义按调用点实参构造闭环
   注记（−vel 清零/target−vel 装值两调用点对合）；预步 6f11f9d0（e060/3a0 体
   未档）不入 apply 模型；0351a0 弹环集合=due≤now（035010 时同步=新顶模型级）。
4. `unit_orders.rs` 最小勘误：`clamp_step_time` NaN 边缘对齐 asm 正向式
   （`t > p4` 取 p4）——同证据勘误，披露于本档；其余不触。
5. **不动**：`UnitCommandRuntime::tick`（刀2=0xd019c 实参供给层 6b2480 缺口
   分析后接线）；e0250.md/EVIDENCE/TRACKS 登记在提交时外科增量。

## 验收锚（独立依据，非反写）

- RCP 表：测试直读 `evidence/parsers/_dump/e0250-d1/rcp_table_0x6f952fc0.hex`
  全量 2048 词与 `RCP_TABLE` 逐字相等 + 与 `vm_exec::RECIP_TABLE` 前 1025 词相等。
- 精确值锚：rcp(1.0)=1.0、rcp(2.0)=0.5、div(x,x)=1（含 0/0=1 位钉）、
  mul 指数零臂→0、sqrt(4.0)=2.0（偶指数因子路）、sqrt(2.0)≈√2（奇指数
  0x3504f3 尾数位）、int→f32 {1,−1,3} 钉值。
- 语义锚：步进 (3,4,0)/speed5 → OUT_B=(3,4)/OUT_C=1/OUT_A 两输出式钉值；
  零臂/门2 触发；夹取双层 min；syn 外插（帧差 10·rate0.5=5）+对解+仿射写；
  重臂 due=last+1e-4 下限；walker 冲零容差与 carry。
- 全量 `./war3rs.ps1 test`/`build` 实跑留档。

## 进度

- [x] 开工核对（哈希/认领/查库/在途隔离）
- [x] 证据直读（d1/c3/c4 asm 全解码；勘误二则：sub 直胜门=23<<23 非
      184<<23（0x0B800000 误读）；rcp 表消费=[idx]×[idx+1] 字对非 idx*8 步
      ——已落 softfloat.rs 档头注记+TRACKS 行）
- [x] softfloat.rs + 测试（8 测：hex 档逐字节全量锁+精确值锚）
- [x] motion_exec.rs + 测试（9 测：步进/夹取/双域/重臂/walker/施加双路）
- [x] unit_orders clamp_step_time NaN 勘误（JBE 正向式）
- [x] war3rs.ps1 test/build（见下）
- [x] 登记（TRACKS 行+EVIDENCE 开发列；e0250.md 档尾消费注记**延后**——该档
      在途归属窗（增补三取证窗）未提交，外科追加待其落库后补，避免blob 卷入）
- [x] window_stage.py commit

## 验证结果（2026-11-17 实跑，共享树态=三取证窗在途未提交件共存）

- `./war3rs.ps1 test` exit 0：**全量 2401 passed / 0 failed**（基线 2384+本刀
  17 新测）；evidence_index_format 5/5。
- `./war3rs.ps1 build` exit 0：workspace release Finished 44.16s。
- 聚焦：`--lib world_runtime::{softfloat,motion_exec,unit_orders}` 21/21。
- `cargo check -p war3` 零新警（触及面）。
- 测试锚独立性：RCP 表=证据 hex 档运行时全量对拍（非反写）；精确值锚
  （rcp(1)=1.0/rcp(2)=0.5/0÷0=1/sqrt(4)=2/int→f32 钉值）=asm 位级推演值；
  软算术容差锚（OUT_C 等）=截断+插值固有误差量级注记。

## 沿留与解锁

- 刀3 入口：0xd019c 到期链实参供给层（asm_6f6b2480 在档；6b1500 进度解算/
  行为域 6f6b3750/订单记录链 6f044150 体未档=先缺口分析）→ tick 真式接线。
- E-0250 增补三沿留⑰..⑳ 维持；观察者注册站⑱=后续。

## 刀2（同窗续刀：到期批处理泵+弹环/时同步/派发门，2026-11-17）

范围：`_dump/e0250-c3/asm_6f02eef0.txt`（泵）+`c6/0x6f0351a0.c`（弹环）+
`c5/0x6f035010.c`（时同步）+`c7/0x6f037190.c`（派发门）消费——刀1 的
「0351a0/035010 体未档=模型级」标记收口为可执行转录：

1. **field_44 定谳=帧计数**（035010 `[queue+0x44]++`；快照位拷贝语义随之
   定）；时同步=余项 due−=fired_due 软减重定基。
2. **弹环**（0351a0）：顶 due≤队列时全弹；弹出条目 flags 清 bit17；
   `1<count` 门=1 基堆哨兵语义（模型=Vec 全弹等价）。
3. **派发门**（037190）：bit16 清→vt 槽48 派发（=0xd019c 链入口，目标体
   未档）；派发后 bit0 置→6f036530 重插臂（不池归还）否则池归还；bit16
   置→抑制。重臂旧条目 |=0x10000=派发抑制位定谳。
4. **泵**（02eef0）：宿主门 [host+0x3c]≠0 跳过；快环 t>quantum（JBE 正向
   式）三队各走 quantum、t−=quantum；尾段 t≥零元（JC 正向式）三队走余量；
   DAT_6fbb82d4=泵步长入 MotionCells（零镜像第六 cell）。
5. 未闭新增：0321e0 堆弹核/036530 重插臂体未档；泵三 walker（0325c0/
   032600/0325e0）与 036fb0 体级同一性=E-0231 四族同形注记级。

验证（2026-11-17 实跑）：聚焦 lib 24/24；全量 `./war3rs.ps1 test` exit 0
**2404 passed / 0 failed**；`./war3rs.ps1 build` exit 0（46.53s）。

## 刀3（轨道切换：E-0267 区域 enter/leave 检测链消费，2026-11-17）

运动执行轨道 tick 接线被 0xd019c 供给层取证缺口阻塞（写码窗禁投 job；
缺口已在上方登记）——按规程收口运动轨道（刀1+刀2 已落库），转认领
**E-0267 消费刀**（区域 Pending 零点火面的取证前置已闭合）：

- 认领核对：TRACKS 373 行 E-0267 已闭合挂号零消费认领；e0267.md 认领块=
  取证窗（已退场）；world_events.rs 区域两行=Pending 零点火面（消费目标）。
- 证据：E-0267 全档+主摘要 r3b-region_master.txt（e2b49912）；下游=
  E-0263 §3/§8（fire 面模板=emit_unit_death）。
- 范围：`world_runtime/region_detect.rs` 新模块（跨格检测站 FUN_6f11c150
  全链：格变更门/八层记录栈/新旧格条目 f9550+世代戳三旗门/嵌套去重/
  leave·enter 双道 tag/三 entry 门）+标签过滤转发 FUN_6f03a3b0（4CC 白
  名单 17 tag）+region 槽6 路由 FUN_6f042c20+enter/leave 派发 FUN_6f0425e0/
  2630（provider 链门+source=+0x54+静态单例填充）；tick_exec 增
  `emit_region_event`（键 0x80205/0x80206+region 绑定门+filter 门=显式
  输入）+注册面扩展（[reg+0x34]=region/[reg+0x38]=filter 落记录；
  region=0 缺席即返=拒面）。
- 未闭（结构化）：量化体 FUN_6f053a90/6f052f30 体未档→格坐标=显式输入；
  空间注册侧 rect 写链（未决③）→ProximityMap 条目=显式输入；filter 的
  VM 调用接线（评价结果=调用方供给，filterfunc 评价面=下一刀）；
  CAgentBaseAbs 包装类身份（未决⑥）→host=显式 id。
- 登记：world_events 区域两行 Pending→Closed+trigger_events 红线注记
  收口+EVIDENCE E-0267 行开发列+TRACKS 行。

## 刀4（E-0266 承载面消费：RemovePlayer 裁决写链，2026-11-18）

- 依据：E-0266 §1/§2a/§3（6f24bee0 全式=写格+fire 0x8020d/0x8020e+广播
  +容器+0x270=2；+0xf0 布尔格 FUN_6f24cf30 {0,1}；结果码=PLAYER_STATE_
  GAME_RESULT=0 子格经 state 原语〔E-0255 增补B〕；common.j 四值钉
  {VICTORY=0,DEFEAT=1,TIE=2,NEUTRAL=3}；解析失败静默）。
- 落码：tick_exec RemovePlayer 臂+verdict_cells 域+journal 三变体
  （PlayerResultEmitted/FireCore/Cleared）+trigger_events EventBinds
  {region,filter,player}（PlayerEvent 三族 whichPlayer 绑定+
  registered_for_player 桶）+KEY_PLAYER_DEFEAT/VICTORY+host.
  enqueue_nested_actions（同步 fire=TriggerExecute 嵌套协议同形→VM
  0x15 尾排空）。
- 未闭（沿留）：CScriptEvent source 槽（player fire wrapper 的源字段
  未钉）→GetTriggerPlayer 维持 Unsupported 不猜；出站命令广播（net 面）
  =journal 承载；槽表同步站 6f282510/GOM 终局链/网命令对=后续刀；
  Blizzard.j 裁决本体（MeleeInitVictoryDefeat 族）运行=依赖本承载面
  的脚本侧通路（结构计数 natives 面另查）。
- 验证：tests/player_result_e0266 4/4；全量 `./war3rs.ps1 test` exit 0
  **2419 passed / 0 failed**；`./war3rs.ps1 build` exit 0（46.71s）。

## 刀5（E-0264 面① 选圈生命周期消费，2026-11-18）

- 依据：e0264.md 面①/摘要 t1..t8+t16（生命周期三重门/管理器 Dotted 实参/
  Friend 回退门/形状锚首超即档+Profile 键/语料 6+1+32 全谱）。
- 落码：`render/selection_circle.rs`（SelectionCircles presenter+
  sync_selection=E-0262 快照差分）+注册 render/mod.rs+e2e 语料直读测试。
- 未闭（沿留）：半径源推断级（未决②）→scale 显式；档值面（未决⑨）→
  阈值表显式；叠层装载/顶点色施加（未决③）；玩家→TeamColor 索引
  （未决④）。
- 验证：lib 3 测+e2e 2 测；全量 `./war3rs.ps1 test` exit 0 **2424 passed
  / 0 failed**；`./war3rs.ps1 build` exit 0。

## 刀6（E-0264 面⑤ 腐化触发链消费，2026-11-18）

- 依据：e0264.md 面⑤/摘要 t27..t35（触发体/布防体全式+0xd019d 新键+
  三常量域）。
- 落码：`world_runtime/unit_decay.rs`（decay_trigger/decay_arm+
  DecayUnitState/journal）+注册。
- 未闭（沿留）：就绪位 0x200 写方（E-0247 域）、DecayTime 常量运行期值、
  比率双消费体、0xd019d 到期侧。
- 验证：lib 3 测；全量 `./war3rs.ps1 test` exit 0 **2427 passed/
  0 failed**；`./war3rs.ps1 build` exit 0。

## 刀7（E-0256 生产机械核心消费：门序/队列/验价扣账，2026-11-18）

- 依据：e0256.md §二（门序+返码）/§三（队列构造常量）/§五（验价+资源
  格+扣账四支）。
- 落码：`world_runtime/production.rs`（train_gate/train_gate_with_target/
  TrainingQueue/verify_cost/a_key_bypass/ResourceCells+deduct）+注册。
- 未闭（沿留）：训练真扣账时机（§5.4 上层未分段=沿留②——验价扣账分体
  承载）；槽写入站（§9 负观察②）；同盟分享表值域；人口三站/科技前置/
  12 事件类=后续刀。
- 验证：lib 4 测；全量 `./war3rs.ps1 test` exit 0 **2431 passed/
  0 failed**；`./war3rs.ps1 build` exit 0。

## 刀8（E-0257 攻击执行链消费：掷算/闪避/miss，2026-11-18）

- 依据：e0257.md 事实A/C/F+全链契约+验收向量 V1/V2/V5/V6。
- 落码：`world_runtime/attack_exec.rs`（damage_roll/dice_roll/
  get_damage_amount/damage_flags/evasion_check/missed+seven_slots）+注册。
- 复用：护甲减伤/DamageBonus 表=receive_damage（E-0240 同 asm）。
- 未闭（沿留）：>16 正态近似臂（FUN_6f1b35d0 体未逐=沿留①）、第二判定
  体（沿留③）、时序五通道逐通道命名、弹道逻辑面、来源拷贝表。
- 验证：lib 6 测；全量 `./war3rs.ps1 test` exit 0 **2437 passed/
  0 failed**；`./war3rs.ps1 build` exit 0。

## 刀9（E-0256 续刀：人口+科技前置，2026-11-18）

- 依据：e0256.md §六（三读写站+FUN_6f23dac0 汇编定序+SetUnitUseFood
  幂等门）/§七（GetOrAdd+传播双表递归）。
- 落码：production.rs 增补段（food_delta/unit_food/set_unit_use_food/
  TechTree{get_or_add,propagate}+tech_flags）。
- 未闭：人口 cap 站（沿留④）；requirements 数据源（沿留⑤）；12 事件类
  =后续刀。
- 验证：lib 8 测；全量 2441 passed/0 failed；build exit 0。

## 刀10（E-0256 收口：建造入口+事件锚，2026-11-18）

- 依据：e0256.md §四（IssueBuildOrderById 两码放行+进度负观察）/§八
  （12 事件类锚表）。
- 落码：production.rs 收尾段（build_accept/build_order_gate/
  prod_events 锚表）。
- E-0256 消费面收口：余=验收体分段（15KB 沿留②）/cap 站（④）/
  requirements 源（⑤）/完成释放体（③）=全取证面。
- 验证：lib 9 测；全量 2442 passed/0 failed；build exit 0。

## 本窗终态（十刀全录）

cc592554/1498a590/9bbaf7b2/79dba288/a5500c51/884405f3/b672c2d2/
6a718379/e4309073/（本刀）——全量 2384→2442 全绿；三取证窗在途成果
（E-0268/E-0269/E-0250 增补三）零触碰零代提交；沿留主缺口全为取证面
（0xd019c 供给层/EXTRA-46/量化体/验收体/cap 站/正态近似臂/槽写入站）。

## 刀11（E-0269 §4 消费桥：kind 域真执行——U-B1 修复，2026-11-18）

- 依据：e0269.md §2/§4（七槽跳表/折算环 asm/fire 门/**消费桥推断**：新
  触发器根 kind∈{2,6} AND 族——kind=0 建模=U-B1 缺陷根因）。
- 落码：trigger_host.rs ctor 初值 2/2+文档三处；12 测试套件武装态适配
  （set_eval_kinds 显式输入退役）；tests/melee_armed_e0269 3 测（验收
  向量 a）。
- 行为面：melee 武装全链激活——main 深入动作环停首个 Unsupported
  native（车道相关：IsPlayerObserver/Preload/GroupEnumUnitsInRange=
  EXTRA 面 e0269 未决②⑦）；doo oracle 照过（CreateAllUnits 先于武装）。
- bin 级 INPUT-SCRIPT/INPUT-GATE 帧面覆盖=本轮回归（受阻态不可达），
  unit 级 client_input 照绿——记账沿留（EXTRA natives 落码后复活）。
- 验证：全量 `./war3rs.ps1 test` exit 0 **2445 passed / 0 failed**；
  `./war3rs.ps1 build` exit 0。

## 刀12（E-0268 乘序销案消费：projection_4x4 全式收口，2026-11-18）

- 依据：e0268.md 面③（投影缩放乘序 asm 级销案——E-0254
  ProjectionPending::ScaleMultiplyOrder）。
- 落码：render/camview.rs projection_4x4（缩放支=S·M 行 0..2 ×0.2/w
  行不动；门位级复核沿伪码读法）+Pending 枚举退役+签名简化+mod.rs
  再导出同步+内嵌/外部双测钉值更新。
- 未闭：地面 pass 纯色 cell 系统（FUN_6f737110）/视口站/帧清体/
  PTYP2 顶点变换站=后续刀。
- 验证：lib render::camview 5/5+render_camview_e0254 3/3；全量 2445
  passed/0 failed；build exit 0。

## 刀13（E-0268 面② 地面 pass 纯色 cell 系统消费，2026-11-18）

- 依据：e0268.md 面②（cell 0x94B 全尸/逐 cell 发射契约/纯色定谳）。
- 落码：`render/ground_pass.rs`（GroundCell/assemble_cell/emit_cell/
  cell_index+LayerGates）+注册。
- 未闭（结构化）：纯色桶值域表（运行期输入）、边缘邻角位选择
  （FUN_6f725fe0）、高度域（FUN_6f726080/6f727a80=E-0249/E-0252 在库
  算术调用方注入）、设备带发射（journal 承载）。
- 验证：lib 3 测；全量 2448 passed/0 failed；build exit 0。

## 刀14（E-0268 面③ 设备带三站消费：视口/帧清/UI 正交，2026-11-18）

- 依据：e0268.md 面③（视口站参数序/像素化双轴/glClear 掩码/清色兜底/
  UI 正交 far 位钉）。
- 落码：`render/viewport_station.rs`（viewport_station/frame_clear/
  UI_ORTHO 常量）+注册。
- 验证：lib 3 测；全量 2451 passed/0 failed；build exit 0。

## 刀15（E-0268 面① PTYP2 顶点变换站消费，2026-11-18）

- 依据：e0268.md 面①（PTYP=2 站=FUN_6f0eddc0——快速支门+通用支流布局+
  调色板软变换〔E-0265 消费侧闭合〕）。
- 落码：`render/vstream_station.rs`（FastPathGates/fast_path_open/
  VertexStreamKind/palette_soft_transform〔软浮点乘加〕）+注册。
- 未闭：快速支 SIMD 内层体（FUN_6f0ee310/ee210/ee430）。
- 验证：lib 4 测；全量 2455 passed/0 failed；build exit 0。

## 刀16（E-0269 §6 RNG 消费：RNG 核+三 native 接线，2026-11-18）

- 依据：e0253.md RNG 核机械转录完备+e0269.md §6 asm 全录（单例/GetRandomInt
  终值/GetRandomReal 装配/SquareRoot 门）；表=E-0269 job g raw 直读
  （272 dword，sha256 前 16=4db896852656dbed）。
- 落码：`world_runtime/rng.rs`（RngCore/get_random_int/get_random_real/
  square_root+表）+tick_exec 三 native 臂+rng=Option 显式注入域+int/real
  槽助手。
- 未闭（沿留）：种子运行期写方；GetRandomReal −1.0 折叠面（asm 字面
  读法值域注记）；Sin/Cos/Atan2 核（表已 dump 未转录）。
- 验证：lib 5 测+e2e 3 测（rng_natives_e0269：注入/缺种子结构化拒/含
  端点双序/交换与退化/双跑确定性+手工重放交叉）；全量 2463 passed/
  0 failed；build exit 0。

## 刀16 后事故与修复（2026-11-18）：并行窗撞面整批回滚+归位

- **事故**：并行窗 `334df8df`（E-0269 §5/§6 枚举链+RNG 消费刀，含 melee
  停点推进 IsPlayerObserver）在我工作树不知情下落库（其分支收编我
  941bb0f0 kind 域刀）；我刀16（eca7d7e3）基于旧工作树提交——
  **tick_exec.rs 整批回滚其 327 行**（枚举链五 native+RNG native+jass_rng
  引用悬空）。
- **修复**（本次提交）：tick_exec/script_runtime/softfloat 恢复 334df8df
  版；我刀16 的 rng 模块/臂/测试**退役**（与先落窗 jass_rng.rs 撞面——
  按先认领保号惯例 RNG 实现归 334df8df 窗）；jass_rng.rs 与其测试档自
  HEAD 物化；evidence hex 档物化；HEAD 测试档整树回读。
- **验证**：修复后全量 **2461 passed / 0 failed**+build exit 0。
- **教训入账**：window_stage 提交前未对共享文件 diff HEAD 直比（我工作
  树 tick_exec 与新 HEAD 的差异被我误当自己的增量）——**提交共享 src
  文件前必须 `git diff HEAD -- <file>` 复核增量净集**（工具链配方补充）。

## 刀17（E-0268 面④ 世界坐标关系消费，2026-11-18）

- 依据：e0268.md 面④（格映射行主序/原点公式/近角门/z 阈/循环域装配体）
  ——E-0212 刀15 行/列映射闭合。
- 落码：`render/world_coords.rs`（corner_index/corner_world_axis/
  near_corner_gate/z_write_gate/assemble_loop_domain）+注册。
- 期间他窗活跃：197cf4f1（Sin/Cos+IsPlayerObserver+**melee main 码 1**）
  落库+下一刀在途暂存——本刀零共享文件（仅 render 车道）+净集复核通过。
- 验证：lib 4 测；全量 2465 passed/0 failed（含他窗在途态）；build 0。
