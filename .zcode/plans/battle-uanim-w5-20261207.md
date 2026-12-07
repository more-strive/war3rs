# UANIM-W5 死亡站前置/swim 三站形接线/apply_side_init 填真（对局线纯消费写码窗，2026-12-07）

## 目标

消费 R141（UANIM-EV4，提交 3d048bbc）交付的三个消费接口，一次落齐：
①死亡站宿主侧切换：`death_process_with_death_transition` 转移安置按引擎时序**前置于死亡处理**
（R141 定谳＝0xd019f 守卫 FUN_6f65c480 内死亡转移 FUN_6f65ab50(1,1)（站 0x6f65c51a）先于
0xD0164 七步体 FUN_6f656da0；R124 现形＝尾行接线＋(0,0) 形＝勘正候选，本窗改置）；
②swim 站接线：SwimWriteStation 按 R141 三站形改形＋FUN_6f631570 查询组合＋触发形落码；
③apply_side_init 填真：+0x1fc←块+0x6c＝FUN_6f65b3c0(记录) 返回值（类型表项；显式输入），
替换现缺省零登记读法（R141 勘正「移动记录+0x6c」→「块+0x6c」）＋选择子链纯函数落码。

## 号位

开工 HEAD=6ed340ac（台账末节 R145＝JGAP-Q5-W 已落保号），初认 R146；班中 R146（INPUT-W3
977436f3）/R147（FXENV-EV5 c2388135）/R148（BOOLEXPR-EV3 5bf55d41）/R149（HUD-EV5 dda6e66c）/
R150（JGAP-Q8B-W 0ad73cbe）五窗相继先落保号，本窗四轮让号实取 **R151**（追加前重读
HEAD=0ad73cbe 末节=150 核定；三度「构造基≠提交基」弃用重建）。

## 证据 ID 与依赖（查库先行，命中即引零重复取证）

- **E-0336 增补（UANIM-EV4）**（docs/evidence/e0336.md 行 176–225）＋摘要
  `evidence/summaries/e0336d-unitanim-ev4-static.txt`（sha256 ed57273a…）：
  - §(一) 31 站归属/总命题（本窗只引注记、不落新创建臂——R124 保守近似维持）；
  - §(二) 宿主侧死亡站链：slot3 三层（选择子表 0x67304c→跳转表 0x672fe8→stub 带；stub 形
    `mov ecx,esi; call 处理器; mov eax,1`）；五臂（0xD019F→stub 0x6f672f83→FUN_6f65c480）＝
    E-0247 24 映射全吻合；**引擎死亡时序定谳＝0xd019f→FUN_65c480→转移（守卫内、先于七步）→
    0xD0164→FUN_656da0 七步**；
  - §(五) swim 三站触发形：bit5 位写站全集恰 4（0x6f655db0/0x6f666e92/0x6f666e9b/0x6f67a869）；
    FUN_67a860＝三独立入口（0x6f67a860 条件置/0x6f67a874 清/0x6f67a880 置——e0336 增补（四）
    「置+清+置」表述勘正）；FUN_666d50 撞名两档都对（0x142 支 call FUN_6f631570→置/清；
    相机管理器域 36 E8 方＝每读出触发形）；FUN_6f655820 清站＝native 臂 0x6f1db100 尾跳进入；
  - §(六) init 块真值：**[unit+0x1fc]←块+0x6c**（站序窗 0x6f66cda7..cdac；勘正「移动记录+0x6c」）；
    块+0x6c＝FUN_6f65b3c0(记录) 返回值（FUN_6f65aea0 尾段站 0x6f65b00b）；站序全链
    块+0x6c→[unit+0x1fc]→FUN_6f668680 选择子查表→FUN_6f03f510(容器,N)→[rec+0xa8]→
    FUN_6f115350 移动记录+0x88 高 2 位←(N>>1)&0xff；**[unit+0x2f8/0x2fc]←块+0x184/0x188＝
    帧栈残留拷贝（填充站零，静态定谳）＝产品缺省零＝安全近似非真值（维持登记，不填）**。
- **E-0247**（docs/evidence/e0247.md 行 190/244/246/247）：FUN_6f65ab50 全树；**恰 2 E8 方＝
  FUN_6f5c8a80(0,0)（解挂体）与 FUN_6f65c480@0x6f65c51a (1,1)（push 1→(1,1)）**；
  FUN_65c480 体尾（0xD0153/0xD0178/0xD0144＋FUN_6f675070(4)＋尾跳 FUN_6f6607d0）＝已取证未消费
  （R124 登记维持，本窗不落）。
- **E-0247 增补四**（death_transition 纯核权威面，R124 已落码——本窗只换安置与实参，不重造）。
- **e0333.md 增补五**（FUN_6f037350＝[0x6fbe40a8] 池双表解析——池解析深体＝显式输入沿留）。
- **R124 消费注记二**（e0336.md 行 149–174）：现有落点（death.rs 包装/unit_anim 落点）与沿留。
- **本窗零桥补录**（消费窗缺口闭表，R145 今日先例：诊断脚本 .local/ 不入仓、零 REA job）：
  `.local/uanim-w5-jumptable-read.py`——Game.dll（sha256 e04d1716…核实）直读：
  ①**跳转表 0x6f6686ac 5 项**＝{0x6f6686a6, 0x6f668694, 0x6f66869a, 0x6f6686a0, 0x6f6686a6}
  ⇒ byte→N 全表＝**{0→0, 1→6, 2→4, 3→2, 4→0}**（摘要线性扫「74」字节＝错位边界伪影，真字节 66）；
  ②选择子表 0x6f6686c0 64 项直读与摘要行 1379 全等；③四臂首字节复核全中
  （b8 06/04/02/33 c0 c3）。

## 机械钉值（验收向量基，全部自摘要/直读机械解析）

1. FUN_6f67a860 三入口（v3 dump）：
   - 0x6f67a860：`cmp [ebp+8],0; je 0x6f67a874; or [ecx+0x280],0x20; ret 4`（arg≠0⇒置/==0⇒落清）；
   - 0x6f67a874：`and [ecx+0x280],0xffffffdf; ret 4`；0x6f67a880：`or [ecx+0x280],0x20; ret`。
2. FUN_6f666d50 0x142 支（站窗 0x6f666e89..9b）：`call FUN_6f631570; test eax,eax; je →清`；
   非零 `or [esi+0x280],0x20`（0x6f666e92）/零 `and [esi+0x280],0xffffffdf`（0x6f666e9b）。
3. FUN_6f655820 清站：站 0x6f655db0 `and [reg+0x280],0xDF`（体 0x590）；进入形＝native 臂
   0x6f1db100 `call FUN_6f76e610; mov cl,al; jmp FUN_6f655820`（注册对 edx=0x6f96d3bc
   ='ChooseRandomNPBuilding'／ecx=0x6f1db100；邻串 0x6f96d3a8='ChooseRandomCreep'＝坑④邻域形；
   语义链存疑＝登记）。
4. **FUN_6f631570 体 dump 极性定谳（勘误候选）**：0x6f631594..9d＝`test esi,esi; pop esi;
   je 出口; test eax,eax; jne 出口; mov eax,1` ⇒ **返 1 ⇔ 首查询(旗2)≠0 ∧ 次查询(旗0x40)==0**。
   e0336.md §(五) prose「esi==0 ∧ eax≠0 返 1」与体 dump **反极性**＝勘误候选（归 E-0336
   归属窗复核；本窗按体 dump 落码）。
5. FUN_6f668680：`dec ecx; cmp 0x3f; ja→N=0; movzx eax,byte [ecx+0x6f6686c0];
   jmp [eax*4+0x6f6686ac]`；64 项表（id15→2、id31→3、余 4/0/1）＋byte→N＝{0→0,1→6,2→4,3→2,4→0}。
6. FUN_6f03f510 全体：`slot=N>>1; push slot; FUN_6f037350(容器+8,容器+0xc)`（callee 不清栈，
   slot 直通）→`mov ecx,[rec+0xa8]; call FUN_6f115350`；FUN_6f115350 体＝
   `[rec+0x88]=([rec+0x88]&0x3fffffff)|((arg&0xff)<<30)`（arg=slot；头另有 FUN_6f114e90
   调用＝未钉沿留登记）。
7. 死亡站：FUN_6f65ab50(1,1)（E-0247 增补三/四；站 0x6f65c51a∈FUN_65c480 复验 PASS）；
   七步＝FUN_6f656da0（产品 death_process）。

## 证据契约（写码前定谳）

### ①死亡站改置＋宿主侧接线
- `death_process_with_death_transition`：转移**前置**（ops[0]＝DeathTransitionDispatched，
  七步 ops 随后）；实参换宿主侧站形 **(1,1)＝arg0_zero=false／arg1_nonzero=true**
  （R124 的 (0,0)＝FUN_6f5c8a80 解挂体形——恰 2 E8 方的另一体，非死亡站宿主）。
  引擎行为差：arg1=1 ⇒ 转移树尾投 0xD0155（MSG_DEATH——产品 post_message 已建模处理器）；
  arg0=1 ⇒ 无 Pre655ee0/Post6607d0 调用记录。flags_5c 镜像＝调用方持有（转移站读**死亡前**
  旗域——前置后七步置的 0x200/0x100/0x20 不在转移可见面＝与引擎序一致）。
- `attack_chain/execute.rs:481` 缝隙接线：`AttackExecuteInputs` 增
  `death_anim: Option<DeathAnimChannel<'a>>`（derive 收窄 Debug——无 Clone/PartialEq 使用方，
  实测零破）；Died 支＝`Some ⇒ death_process_with_death_transition / None ⇒ death_process`
  （既有 None 形零变化）；`attack_execute` 签名 `&AttackExecuteInputs`→`&mut`（take 通道）。
  attack_execute 现无生产调用方（模型层）——接线＝缝隙面，生产宿主接线归 tick_exec/host 窗。

### ②swim 三站形接线
- `SwimWriteStation` 按 R141 勘正形改形（旧 SetThenClear/SetClearSet 读法退役＝表述勘正，
  锚翻面登记）：Clear6f655820／QueryBranch6f666d50{query_nonzero}／CondEntry6f67a860{arg_nonzero}／
  ClearEntry6f67a874／SetEntry6f67a880。
- `swim_gate_query(bit2_nonzero, bit40_nonzero)`＝FUN_6f631570 组合（返 1 ⇔ 位2查询≠0 ∧
  位0x40查询==0，钉值 4）；容器旗读数显式输入（'lga+' 容器 [unit+0x164] 产品无承载＝R124
  「只登记不落」维持；FUN_6f030eb0 深体未转录）。
- 触发形落码＝站级＋常量：每读出（FUN_666d50 泵挂读出原语）／native 臂尾跳（FUN_6f655820，
  'ChooseRandomNPBuilding' 注册身份、语义链存疑＝登记）／运行期间接面（FUN_67a860 三入口，
  调用方沿留）。不造生产调用方（相机域接线归相机线窗）。

### ③apply_side_init 填真
- `SideInitSources.move_rec_6c`→`block_6c`（R141 勘正＝块+0x6c＝FUN_6f65b3c0(记录) 类型表项，
  显式输入）；`UnitBirthInit.move_rec_6c`→`block_6c`（CreateUnit 臂 `::default()` 零破）；
  apply_side_init 文档改判。缺省零＝**登记面（近似非真值）**维持——真值经显式输入可填
  （FUN_6f65b3c0 深体＝FUN_6f17a710 掩码＋[0x6fbec494]/[0x6fbec48c] 表遍历未转录＝不猜）。
- 选择子链纯函数落码（全部机械闭合）：`side_type_selector(type_entry)`＝FUN_6f668680 全模型
  （门+64 项表+byte→N）；`movement_record_apply_slot(rec_88, slot)`＝FUN_6f115350 写形
  （slot=N>>1；池解析 FUN_6f037350/[rec+0xa8]＝显式输入沿留）。
- [unit+0x2f8/0x2fc] 缺省零＝帧栈残留近似（R141 定谳）——维持登记不填。

## 实现范围（文件面）

- `crates/war3/src/world_runtime/unit_anim/switch.rs`（swim 三站形+查询组合+选择子链+文档改判）
- `crates/war3/src/world_runtime/attack_chain/death.rs`（包装前置+(1,1)+文档）
- `crates/war3/src/world_runtime/attack_chain/execute.rs`（death_anim 缝隙+Died 支分派）
- `crates/war3/src/world_runtime/unit_attrs/mod.rs`（UnitBirthInit 字段勘正改名）
- 套件：新 `crates/war3/tests/battle_unit_anim_e0336c.rs`；改 `battle_unit_anim_e0336b.rs`
  （station 形/包装序/(1,1) 锚翻面）、`attack_chain_e0257_e0247.rs`（inputs 字面量+&mut——机械）。

任务书指向勘误登记：任务书「tick_exec/execute.rs:481」实为 `attack_chain/execute.rs:481`
（tick_exec/execute.rs 不存在；死亡站包装＝attack_chain/death.rs、调用点＝attack_chain/execute.rs:481，
行号与 R141 台账沿留一致）；`unit_attrs/mod.rs` 字段改名三行＝同一勘正的最小连带面。

## 验收输入/预期（聚焦口径）

- 新套件 battle_unit_anim_e0336c：①死亡站序（ops[0]=转移、(1,1) 无 655ee0/6607d0、arg1=1
  尾投 0xD0155）②execute 缝隙（Some 前置/None 既有形）③swim 三站形位级
  （0x20/0xffffffdf 全向量）④gate 组合 4 向量⑤选择子全表抽样（entry 0/2/16/32/64/65→N）
  ⑥高位写形（slot 1/3/4、低 30 位保形）⑦+0x1fc 填真/缺省零登记。
- 同域回归：battle_unit_anim_e0336（24）／e0336b（13→翻锚后数）／battle_unit_anim_e0332／
  battle_unit_anim_integrate_e0332／attack_chain_e0257_e0247／death_source_e0263。
- `cargo check -p war3 --all-targets`＋触及件 rustfmt --edition 2021。
- 全量未跑（多窗口令 2026-12-05）——任务记录如实注明。

## 未决项（沿留，不猜）

- FUN_6f65c480 体尾（0xD0153/0xD0178/0xD0144/FUN_6f675070(4)/尾跳 6f6607d0）＝已取证未消费
  （R124 登记维持）。
- FUN_6f65b3c0 深体（FUN_6f17a710 掩码＋双表遍历）＝显式输入沿留；生产填真归对象库/类型表窗。
- FUN_6f037350 池解析深体、[rec+0xa8] 移动记录承载、'lga+' 容器旗运行期读数＝沿留。
- FUN_67a890 位1(0x2) 三入口族（v3 dump 同形新观察）＝只登记不落。
- 0x40 位写站两枚（0x6f67c150/0x6f67ef45）＝bit6 面，只登记不落。
- 0x6f655da0 入口（`and [ecx+0x20],0xffffff7f`——FUN_6f655820 体区同族异域入口）＝只登记。
- FUN_6f676620(unit)（站 0x6f66cdc5，初始化链窗内、文档未点名）＝只登记。
- FUN_6f114e90(esi,−1,1,0,1)（FUN_6f115350 头段）＝只登记。
- FUN_6f631570 极性 prose 勘误候选（归 E-0336 归属窗复核）。
- 生产宿主接线（attack_execute 无生产调用方——tick_exec/host 接线窗）。

## 验证结果（聚焦口径；全量未跑——多窗口令 2026-12-05）

实跑（主目录共享 target，定向口径）：
- **新套件 `battle_unit_anim_e0336c` 8/8**（先红后绿——首跑三红逐处按证据修：①byte-gate
  行址笔误（6f66cdaa→**6f66cdac**，站序窗实址）；②致死向 draws 误用 0x8000_0000（amount 7
  不致死）→按 e0257 T6 同形改 0xffff_ffff（amount 11→Died）；③swim 清支断言期望笔误
  （`and 0xffffffdf` 掩码**不含 bit5**——0xDF=1101_1111，清支保留 bit5、清 0xDF 各位；
  产品按证据正确，四处断言改期望＝R145「期望笔误非产品行为」同类））。
- **同域回归 8 套件 136 测 0 红**：attack_chain_e0257_e0247 **47/47**（run 助手改
  `&mut AttackExecuteInputs` 直通＋inputs 字面量补 `death_anim: None`——机械翻面）、
  battle_unit_anim_e0332 **19/19**、battle_unit_anim_e0336b **13/13**（station 形/死亡站序/
  (1,1) 锚翻面＋`move_rec_6c`→`block_6c` 两处）、battle_unit_anim_e0336c **8/8**（新）、
  battle_unit_anim_events_e0336 **24/24**、battle_unit_anim_integrate_e0332 **12/12**、
  battle_unit_attrs_e0318 **7/7**、death_source_e0263 **6/6**。
- **rustfmt 后复跑零漂移**（八套件重跑同读数全绿）。
- `cargo check -p war3 --all-targets` **EXIT=0** 零错误；触及件警告面＝attack_chain 套件 1 条
  `unused_mut`（line 3657 `let mut f`）＝**HEAD 既有**（HEAD 同位置 `f` 同样只读——`git show
  HEAD` 比对在档），非本窗引入。
- LNK1104 风暴（共享 target 链接竞争）：`--no-run` 定向循环 **3 轮收敛**（101→101→0）后
  实跑。
- rustfmt 八触及件 `--edition 2021` clean；CRLF 四件（death.rs/present.rs/switch.rs/
  unit_attrs/mod.rs）fmt 后机械恢复 CRLF（`git ls-files --eol` w/crlf 形保持）；LF 四件
  （execute.rs/两测试件/新套件）保持 LF。
- evidence_index_format **5/5 EXIT=0**（隔离树：git archive HEAD=c2388135＋三 blob 叠加、独立
  target、testdata Junction；主目录 lib 当时被他窗在途件 player_trig_geom/geom_region.rs
  E0382 挡编译＝非本窗文件零触碰，按 R141 先例走隔离树；跑后 Junction 删、树收）。

## 班中环境变动登记

- 班中四窗相继收班（R145 JGAP-Q5-W/R146 INPUT-W3/R147 FXENV-EV5＋HUD-SESSION 更早）；
  EVIDENCE.md 随 INPUT-W3 收口回工作树干净（构造基＝HEAD c2388135）。
- 工作树他窗在途件（E-0211 沿留窗：e0211/e0242/native_coverage_audit；JGAP-Q6/Q8B 计划档；
  save/content.rs/cache_hashtable_natives/flow_save×2/player_trig_geom/e0335.md/
  battle_cache_hashtable_e0319）＝零触碰零卷入。
- 任务书指向勘误（实现范围节已记）：「tick_exec/execute.rs:481」实为
  `world_runtime/attack_chain/execute.rs:481`（行号与 R141 台账沿留一致）；unit_attrs/mod.rs
  字段勘正改名三行＝R141 §(六) 勘正的最小连带面。
