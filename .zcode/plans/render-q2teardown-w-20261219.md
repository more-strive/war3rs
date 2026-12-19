# 任务记录：RENDER-Q2TEARDOWN-W（render 台账 R242·消费落码窗）

- 日期：2026-12-19 开工（GLM-5.3-Flash 派工窗）／2026-12-20 续跑落库（调度续跑令复工）
- 模型：GLM-5.3-Flash；调度基点 HEAD=189e7c6d7（RENDER-Q2BAND-EV4 续棒二＝台账 R241）
- 会话：sess_905e1a46-d5e3-4352-97b9-8cdc577cbd59
- 落库基点：e54f6090d（班中前移一笔＝BATTLE-CINEGATE-EV6 battle R577·仅触 EVIDENCE.md E-0328 行）

## 目标

消费 E-0291 取证注记十一（R239＝06ad7e57e）及同档注记十/十二/十三既档读数，按
13/13 init 孪生表重建 q2 带农场 13 全局静态对象的动态初始化/拆卸序（MSVC 动态析构
机制整链），落 `crates/war3/src/render/drawpass/q2_farm.rs`（新子模块——batch.rs 已
1250 行超 1000 行带，按公共纪律新代码落新子模块；形态沿 R223/R227/R228/R230 先例：
锚常量＋计划级纯数据函数），零码外取证、零新 REA job。

## 证据 ID 与依赖（开写前核对）

- **主面＝E-0291 取证注记十一**（e0291.md·R239·06ad7e57e）：SEH 群 13 体逐体语义字段
  全表＋13/13 init 孪生双向对拍＋十回调三通道普查＋冲刷原语 0x6f7947a0 27 条 SEQ。
  探针 `evidence/parsers/probe_render_q2band7_ev.py` 354/354；摘要
  `evidence/summaries/render-q2band7-ev.txt` sha256 2913c1e4c77fa65e81764468cba7f2af8d463fbc8eb3bd8af0c93aeef7334ca1
  ·3729B 纯 LF（盘面实算一致·`--check` 复跑 SAME）。
- **E-0291 取证注记十**（R238·572c9fc6d）：SEH 群 13 体逐体**完整 SEQ**（115B×7·32 条／
  123B×6·34 条·sha 全异）＋回调 0x6f78d7e0/0x6f7a74d0 own-body 16 条头。探针
  `probe_render_q2band6_ev.py` 287/287；摘要 render-q2band6-ev.txt sha256
  4cef5cf53af38c7e55fdb3055c33b672ee1da30863d2ff6873e689a617f768fd·3104B（`--check` SAME）。
- **E-0291 取证注记十二**（R240·03582b496）：八回调 own-body 表＋十冲刷原语谱＋
  **死孪生定谳**（440/930 的 init 孪生 0x6f018470/0x6f018d10 不在 init 表＝死体；
  运行期拆卸只走 3c0/880）。探针 `probe_render_q2band8_ev.py` 113/113；摘要
  render-q2band8-ev.txt sha256 8b79d414baea325f070da6287c92e7ce900f3acc318b02ae953db2d44c9f109c
  ·2688B（`--check` SAME）。
- **E-0291 取证注记十三**（R241·189e7c6d7）：十 ctor own-body 9 条 SEQ（租约元素三字段
  初始化 {+0=0·+4=node·+8=~&node 补码哨兵}）＋哨兵编码语义闭环＋E-0071 池原语三体
  对照面。探针 `probe_render_q2band9_ev.py` 114/114；摘要 render-q2band9-ev.txt sha256
  2d8b1e10de3254a7723728694b41db552ba766cb8abeca1cc79c660c8604171e·2537B（`--check` SAME）。
- **E-0291 取证注记八②**（R236·aeb09000d）：`0x6f157040`＝14B/7 ret_cc2
  `push ecx;call [IAT 0x6f94e268]`=KERNEL32!InitializeCriticalSection thiscall 转发体；
  `0x6f1571e0`＝8B/3 ret_cc8 `push ecx;call [IAT 0x6f94e288]`=
  KERNEL32!DeleteCriticalSection 转发体。
- **查库命中（先查库后取证·零新 job）＝13 对象全局初始化序**：E-0300 增补八十四
  （R218·RENDER-SDBHOST12-EV）§1 动态初始化函数指针表全界 `[0x6f94eb58,0x6f950a94)`
  ·1999 项·零重复项；在档探针 `evidence/parsers/probe_render_sdbhost18_ev.py`
  `EXP['inittab']['tab']`＝1999 项全表 PIN（builder 机械产出零手抄；摘要
  render-sdbhost18-ev.txt sha256 c5b6188441dc5661d98626d0c69e9ef097b8f9cc4f2b5649133a222d582c7d2c
  ·87625B·379/379·`--check` SAME）。本窗查表得 11 活体 init 体表内索引 {1905/1909/1910/
  1911/1931/1937/1939/1940/1945/1946/1947}（**消费窗派生读数·来源＝在档 PIN 查表·非新
  证据**）；死体 0x6f018470/0x6f018d10 不在表＝与 R240 E3 独立互证；表项地址算术
  `lo+idx*4` 对 q2band8 `twins[].table_site` {0x6f95091c/0x6f950984} 全等。
- 既档 join：E-0231 §6-6／E-0341（1147–1148 行）＝`0x6f771ab4` eh vector constructor
  iterator（5 参：数组基/步长/计数/元素 ctor/元素 dtor）与 `0x6f771b16` eh vector
  destructor iterator（4 参：数组基/步长/计数/元素 dtor）身份；E-0341＝a40 孪生
  0x6f018e60（TRefInstanceIdTable<Net::NetPlayer,8> ctor）与 ad0 孪生 0x6f018f20
  （锁对象 ctx+0x20 域）PDB 名承档；E-0071＝池原语三体（对照面）。
- 既有落码单源复用：`render/drawpass/batch.rs` 的 `FN_ATEXIT`（0x6f77121f）与
  `DYNAMIC_INIT_TABLE`（(0x6f94eb58,0x6f950a94)）——新模块 `use` 引用不复制；
  `glue/evtctx.rs`＝另一对象（宿主 0x6fbb8800·CRT ctor 0x6f002490 族）仅锁组构造器
  0x6f157100 同址 join（查过入口未命中可复用常量＝不合并）。
- Game.dll sha256 e04d1716…0c3a 动前实跑一致。

## 证据契约（写码前落笔）

单对象布局（13/13 恒等式·由 PIN seh13 逐行机械核得）：`slot2 == slot3+0x20`、
`slot1 == slot2+count*0xc`；两数组步长恒 0xc。称谓沿在档：slot3＝ctx 基（CS 域）、
slot2＝锁组数组基、slot1＝元素数组基（**业务名不发明**——除 E-0341 承载的 a40/ad0
两员外一律地址锚）。

动态初始化序（init 孪生体·注记十一 E2 parse_twin 机读）：`mov ecx,slot3`→
`call 0x6f157040`→`call 0x6f771ab4(slot2,0xc,count,0x6f157100,0x6f1571f0)`→
`call 0x6f771ab4(slot1,0xc,count,ctor,cb)`→`push SEH 体`→`call 0x6f77121f`。

拆卸序（SEH 体·注记十完整 SEQ）：SEH 框架建立→[123B 形：`push ecx`＋
`mov [ebp-0x10],slot3`]→实参压入→state=1（dword）→`call 0x6f771b16(slot1,0xc,count,cb)`→
实参压入→state=0（byte）→`call 0x6f771b16(slot2,0xc,count,0x6f1571f0)`→
`mov ecx,slot3`→state=-1（dword）→`call 0x6f1571e0`→SEH 框架拆除（`pop ecx`/
`mov esp,ebp`/`pop ebp`/`ret`）＝成员逆序对称（构造 slot3→slot2→slot1／拆卸
slot1→slot2→slot3）。

## 验收向量（期望值全部取自在档探针 PIN／摘要，不取自本实现输出）

- V1 摘要钉：五份摘要 LF 归一 sha256＋`TOTAL n PASS n FAIL 0` 行复读＋S0 行含
  Game.dll sha 前 16 位。
- V2 13 体表：测试件运行时**解析在档探针 `PIN = {...}` 行**（先例
  battle_blight_core_e0278.rs `parse_py_hex_list` 机械引用形）对产品表逐字段断言
  （entry/size/insns/sha/scope/cb/count/slot1/slot2/slot3/init_body/elem_ctor）——
  即可写刀行验收口径「probe_render_q2band7_ev.py PIN 表为契约源」。
- V3 布局恒等式 13/13；语义亚形五组分布 {115B-c2×2｜115B-c1×5｜123B-c1×4｜
  123B-c4×1｜123B-c8×1}。
- V4 init 计划序 13/13（四步·EhVecCtor 两步五参与 parse_twin 读数对合）。
- V5 拆卸计划序 13/13（state 旗 [1,0,0xffffffff]·写宽度 {dword,byte,dword}·
  115B/123B 形差·逐句对拍 q2band6 完整 SEQ）。
- V6 活性与全局序：init 表 idx 表 11 活体＋死体不在表；运行期拆卸集合不含 440/930；
  全局初始化序＝idx 升序 11 步；表项地址算术对 q2band8 twins table_site。
- V7 十回调↔十冲刷原语一一映射（q2band8 cb8/flush8）＋十 ctor（q2band9 ctors·
  rep_ops 9 条）。
- V8 冲刷原语 27 条 SEQ 环结构＋语义（合成稀疏内存）：哨兵态零步出／自环释放写址＝
  `&desc.node`／正值 count 写址＝`count+&desc.node−node[+4]`／node==0 跳过／外部再置终止。
- V9 租约元素 ctor 三字段（9 条转录·数值向量含补码哨兵·逐句写序）。
- V10 回调语义＝先冲刷后自卸（16 条头逐句＋尾段承载体形·字节预算闭合）。
- V11 对照面：E-0071 池原语三体 extent/kind（q2band9 pool3）。
- 语义向量期望值＝独立 python 位级参考实现 `.local/render-q2teardown-w-r242/vec_ref.py`
  产出（与 Rust 模型零共享代码）。

## 实现范围

1. `crates/war3/src/render/drawpass/q2_farm.rs`（新子模块·1166 行·rustfmt CLEAN）：
   - 锚常量：`FARM_ITEM_STRIDE`/`FARM_LOCK_ARRAY_OFF`/`FARM_SECURITY_COOKIE`/`FN_CS_INIT`/
     `CS_INIT_IAT_SLOT`/`FN_CS_DELETE`/`CS_DELETE_IAT_SLOT`/`FN_LOCK_ITEM_CTOR`/
     `FN_LOCK_ITEM_DTOR`/`FN_EH_VEC_CTOR_ITER`/`FN_EH_VEC_DTOR_ITER`/`FARM_FLUSH_*`/
     `FARM_ELEM_DTOR_*`/`FARM_ELEM_CTOR_*`/`E0071_POOL_PRIMITIVES`。
   - 数据表（builder `gen_tables.py` 自四份在档 PIN＋sdbhost18 EXP 机械产出零手抄·
     `assemble.py` 拼接＋表段 sha256 门＋单文件 rustfmt）：`Q2_FARM_SEH_BODIES`[13]/
     `Q2_FARM_ELEM_DTORS`[10]/`Q2_FARM_ELEM_CTORS`[10]。
   - 布局/计划：`farm_layout_holds`/`farm_layout`/`farm_init_plan`/`farm_teardown_plan`/
     `farm_state_flags`/`farm_init_teardown_symmetric`（`FarmSehBody`/`FarmElemDtor`/
     `FarmElemCtor`/`FarmLayout`/`FarmInitStep`/`FarmTeardownStep`）。
   - 活性/全局序：`farm_body_by_entry`/`farm_init_table_site`/`farm_global_init_order`/
     `farm_dead_twins`/`farm_global_teardown_order`/`farm_elem_dtor`/`farm_elem_ctor`。
   - 模型：`DwordMem`/`SparseDwords`/`flush_head`/`FlushRelease`/`release_slot_va`/
     `flush_release_step`/`FlushRun`/`flush_pending_chain`/`LeaseElem`/`lease_elem_init`/
     `lease_elem_apply`/`ElemDtorTrace`/`elem_dtor_step`；内联单测 5。
2. `crates/war3/src/render/drawpass.rs`：挂 `pub mod q2_farm`（+2 行）。
3. `crates/war3/tests/drawpass_farm_e0291b.rs`（新测试件·1583 行·12 测·含 Python 字面量
   子集解析器＝在档探针 `PIN`/`EXP` 行的机械引用面·零手抄）。
4. 文档：e0291.md 消费注记五／台账 R242 节／tr-render 前沿行置顶＋可写刀行行尾消费
   收口注／EVIDENCE.md E-0291 行（开发列尾加「；农场拆卸链（12-20 R242）」＋早段瘦身
   〔「类型5 生产方＋水层承载」→「类型5＋水层承载」〕·增补列尾加「；农场拆卸链消费
   （12-20 R242）」＋早段瘦身迁详情档〔「形谱＋宿主＋19 站解＋间隙（12-19 R237）；」
   删＝承载＝取证注记九 R237 节在档机械核〕·整格 99/137≤100/160）。

## 显式未决（UNPROVEN·不落码猜测）

- U1 `0x6f157100`/`0x6f1571f0`（锁组项 ctor/dtor）own-body 未取证（R241 沿留③·
  0x6f15 域窗）→ 计划步以原语调用整步承载。
- U2 `0x6f771ab4`/`0x6f771b16` 体内逐元素序未逐条在档（E-0231 §6-6 只定「per-record
  ctor 循环」）→ 计划步以迭代器整步承载，不展开逐元素序。
- U3 `0x6f77121f` atexit own-body 与 exit 期遍历体未逐条在档 → 全局拆卸序＝注册
  逆序依 C 标准 atexit 语义，标 UNPROVEN-STD。
- U4 冲刷原语环终止性承 `[edi+8]` 外部再置语义（注记十一③ 静态未决）＋「+8 运行期
  正值挂起写方＝池分配路径·寄存器间接静态不收敛」（注记十三②）→ 环以调用方显式
  外部再置流＋步数上界承载。
- U5 回调体尾 6 条（[16]–[21]）逐条 SEQ 未在档 PIN（仅 61B sha＋R240 摘要体形
  叙述＋字节预算闭合：[15] 尾 +0x27·`je` 尾靶 +0x3b·尾靶前 20B＝3+3+7+7·尾靶后
  `pop esi;ret` 2B）→ 尾段按摘要体形承载，逐条补钉归取证窗。
- U6 SEH scope 入口（seh_entry 0x6f93xxxx unwind funclet）体语义未取证 → 仅作锚。
- U7 KERNEL32 Initialize/DeleteCriticalSection 体内＝OS 语义不模拟。

## 对账

- 开工 fetch 后 HEAD==origin/main==189e7c6d7（调度基点一致·零前移；首次代理路
  TLS eof＝在档形态，直连重试一次成功）。
- 台账末节现读第 241 轮；「第242轮」pickaxe 全 ref 零命中；「Q2TEARDOWN/q2teardown」
  全库零命中；「静态拆卸链还原」唯一命中＝R239 挂接可写刀行提交 06ad7e57e；
  SEH 群 13 体/回调/冲刷原语/ctor/slot 全部地址在 crates/ 全零 ＝ 任务面零消费。
- sentinel clean；盘面他窗在途件（sdbhost20 两 M）零触碰零卷入。
- ListSessions 现读：并行窗 CINEGATE-EV6（sess_93836c94）／MAPLIST8-EV（sess_fa5efd54）／
  CAMPLOAD-EV（sess_df927f28），台账与文件面零交集；RENDER-Q2BAND-EV4（sess_e422b0fb）
  idle 已收班；余皆 idle；无手开窗/Codex 窗。
- **续跑对账（2026-12-20·调度续跑令）**：首段会话 turn 结束停轮（非死窗）于表段生成
  完成处；续跑 fetch 后 HEAD==origin/main==e54f6090d（班中基点前移一笔＝BATTLE-CINEGATE-EV6
  battle R577·仅触 docs/EVIDENCE.md E-0328 行＝与本窗 E-0291 行行级不相交·本窗证据面
  零变更＝无需重做）；R242 仍零占用；盘面新增他窗在途件（probe_menu_campload_ev.py／
  probe_menu_maplist10_ev.py／menu-maplist10-ev.txt 三件 ??）零触碰零卷入；四共享档
  blob 全部自 e54f6090d HEAD 真身重建·显式 --base。

## 验证结果（实际输出）

- `cargo test --workspace --test drawpass_farm_e0291b`：**12 passed; 0 failed**（V1–V11·
  首跑 8/4 红→逐笔归因修复后全绿·rustfmt 后复跑同读数）。
- `cargo test -p war3 --lib q2_farm`：**5 passed; 0 failed**（lib test 构建既有警告 6 条
  归属 glue/evtrt·menuflow·drawpass.rs 既有测试码＝非本窗面·不代修）。
- 同域回归六套件：drawpass_batch_e0291 32/0＋drawpass_e0274 5/0＋drawpass_lays_e0288 9/0＋
  menu_band_order_e0274 11/0＋menu_queue_bands_e0303 5/0＋model_mesh_segments_e0285 10/0
  ＝**72 passed; 0 failed**。
- `cargo check -p war3 --lib`：EXIT 0；`cargo check -p war3 --test drawpass_farm_e0291b`：EXIT 0。
- rustfmt `--check` 三件（q2_farm.rs／drawpass_farm_e0291b.rs／drawpass.rs）：全 EXIT 0 CLEAN
  （波及面核＝仅本窗件）。
- 五探针 `--check` 复跑（消费核验·只读）：q2band6/7/8/9＝CHECK SAME＋sdbhost18＝CHECK: SAME
  （盘面五摘要哈希不变）。
- `cargo test --workspace --test evidence_index_format`：**6 passed; 0 failed**（blob 回写
  工作树后跑）。
- **全量未跑〔多窗口令〕**。

生成期自检红如实（先核自己侧）：
1. 落码前设计自查一笔：拆卸计划初版把 state 旗写置于实参步之前——与 SEH SEQ 逐句序
   （`push×4→mov [ebp-4],1→call`）不符→改逐句严格形（实参步→state 写→call 步）。
2. 测试侧编译四笔（`&[Py]` 取下标／`&&[Py]` 迭代／临时值借用×2）＋警告两笔（未用
   import／`k` 初值被覆）＋一次 Edit 连带删闭包定义——全当场修。
3. 首跑运行红四笔：v3＝本窗模块头叙述「init 体各 149B」手算错（PIN 实读 11×149B＋
   3c0/440 对 131B·表本身是机械生成的无误·改叙述与期望）；v4＝探针源字面量大小写抄错
   （`0x6f157040`/`0x6f771ab4` 小写·改期望）；v10＝尾段预算期望 20 应为 22（尾靶前 20B＋
   `pop esi;ret` 2B·改期望并细化断言）；v5＝**产品逻辑真 bug**（`farm_init_teardown_symmetric`
   dtor 参序按正序比对 init→改同数组逆序配对）。

## 未决项（沿留移交·归取证窗·按需域窗）

1. 回调体尾 6 条（[16]–[21]）逐条 SEQ 补钉（U5）。
2. eh 迭代器 `0x6f771ab4`/`0x6f771b16` 体内逐元素序（U2）。
3. atexit `0x6f77121f` own-body 与 exit 期遍历体（U3·全局拆卸序逆序语义的机读坐实）。
4. 锁组项 ctor/dtor `0x6f157100`/`0x6f1571f0` own-body（U1·R241 沿留③）。
5. SEH scope 入口（unwind funclet）体语义（U6）。
6. 承 R241 取证沿留原编号不自取：①+8 正值 armed 写方谱②hit_cc caller 谱③0x6f15 四原语
   ④E-0071 池深层⑤'.G'/'.I' 运行期他机。

## 账目

- crates/war3/src/render/drawpass/q2_farm.rs（新件）
- crates/war3/tests/drawpass_farm_e0291b.rs（新件）
- crates/war3/src/render/drawpass.rs（挂 mod 两行）
- docs/evidence/e0291.md（消费注记五·BLOBFILE·显式 --base）
- .zcode/plans/worldrender-parity-ledger.md（R242 节·BLOBFILE）
- docs/tracks/tr-render.md（前沿 R242 置顶＋可写刀行收口注·BLOBFILE）
- docs/EVIDENCE.md（E-0291 行开发/增补列·mixed blob 行级替换·BLOBFILE）
- 本记录（新件·工作树形）
- 工作件：.local/render-q2teardown-w-r242/（gen_tables/assemble/assemble_test/vec_ref/
  build_blobs/只读辅助脚本/blobs/日志·不入仓）
