# RENDER-Q2WIRE-W 任务记录（render 台账 R227·消费落码·2026-12-19）

## 目标

把 e0291.md 取证注记二（R225 RENDER-BATCHQ-EV·提交 b021d0251）登记的 q2 类型码
1..4 四体 own-body 全 SEQ 语义＋case5 间接深度定谳＋分派体真界勘正消费进
`crates/war3/src/render/drawpass/batch.rs`（R224 RENDER-TRENDHEAD-W 所建承载的
U1/U2 未决面闭合），并回写 tr-render 可写刀行、EVIDENCE.md E-0291 行、e0291.md
消费注记二与本台账 R227 节。纯消费零新 REA job。

## 证据 ID 与依赖

- 消费源：`docs/evidence/e0291.md` 取证注记二（R225）＋worldrender 台账 R225 节
  ＋`evidence/summaries/render-batchq-ev.txt`（双跑同哈希 dcd7b84a…a0fc）＋探针
  `evidence/parsers/probe_render_batchq_ev.py`（11/11）。
- 引用面（不重开取证）：E-0274 事实③④⑤（色算/排序/流装载）、E-0268 槽 27/28/29
  族（设备三提交）、E-0234 事实⑥（ac00=纯纹理装载体）、e0282 全尸容纳性、
  R223/R221 既档尾跳原语 0x6f04f1a0、e0265「5=函数指针直呼」对合。

## 对账（开工）

- 调度基点 HEAD=faaccf5f0；fetch 后 HEAD==origin/main==faaccf5f0 零前移。
- 台账末节现读=第226轮（BIGFAM-EV）；第225/226 轮已占、第227轮 pickaxe 零命中
  ⇒ 取号 R227。
- 任务面消费核：tr-render 可写刀行尾「q2 分派体四体语义消费刀」挂刀未落码；
  batch.rs 仅 R224 一笔（60e0105e1）⇒ 面未消费，照做。
- 盘面他窗件：M evidence/parsers/probe_render_sdbhost20_ev.py、
  M evidence/summaries/render-sdbhost20-ev.txt（幻影 M·零触碰）。
- Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a
  动前实跑一致；sentinel clean。

## 实现范围（全部落 batch.rs＋套件；零行为猜测）

1. **case5 承载改形（U2 定谳落地）**：`Q2DrawCase::Case5VtableCall` →
   `Case5FieldFnCall`（记录 +0xC 直字段函数指针直呼＝间接深度 2 级内存
   deref·非虚表槽形）；旧 `Q2_CASE5_SLOT_OFF`（vt 槽读形）撤销，改
   `Q2_CASE5_FN_OFF/Q2_CASE5_ARG_ECX_OFF/Q2_CASE5_ARG_EDX_OFF`（类型 5 布局
   {+0xC fn,+0x10 ecx,+0x14 edx}·寄存器传参无栈参）＋`Q2_REC_THIS_OFF`（类型
   1..4 记录 +0xC=this）＋分域函数 `q2_record_layout`（1..4=ThisAtC·5=
   FieldFnCall·0/越界=None——case0 记录布局不在 R225 面）＋臂锚
   `Q2_CASE5_ARM_STA=0x6f1382b0`/`Q2_CASE5_ARM_CALL_STA=0x6f1382b9`（FFD0）。
2. **分派形状**：`Q2_WALKER_EXTENT=(0x6f138210,0x6f1382cd)`（189B 真界勘正＝
   唯一 ret 0x6f1382cc/jcc_max<ret；recon hit_cc@217B=吞跳表伪界）＋
   `Q2_WALKER_RET_STA`＋`Q2_DISPATCH_CMP_STA=0x6f13826d`（cmp ecx,5）＋
   `Q2_DISPATCH_OOR_TAIL_STA=0x6f1382bb`（ja 越界共享尾=xor ecx,ecx+call 复位
   ＝「switch 外恒调」对合）＋`Q2_JUMP_TABLE_BASE=0x6f1382d0`＋六臂
   `Q2_JUMP_TABLE_ARMS`（24B 表带机读序）＋qsort IAT `FN_QSORT_IAT=0x6f94e42c`
   （hint 0x0704 定谳）＋唯一 caller `Q2_WALKER_CALLER_STA=0x6f13980f`。
3. **四体静态面**：`Q2CaseBody`/`Q2CaseTail`/`Q2_CASE_BODIES` 五条（case0
   [0x6f13a0e0,0x6f13a139) 89B/34·case1 [0x6f198c00,0x6f198c3f) 63B/26·case2
   [0x6f19dff0,0x6f19e1c5) 469B/109·case3 [0x6f19bc20,0x6f19bd5c) 316B/100·
   case4 [0x6f13a0b0,0x6f13a0d8) 40B/18 JmpTail→0x6f04f1a0）＋IDX8 caller 站表
   逐体（含 case2 第三站 0x6f7469f2）＋登记带体 `FN_Q2_REGISTER_BAND=
   0x6f139620`（次站宿主）。
4. **门语义**：case1 发射器遍历域 {+0x50 计数/+0x48 索引带/+0x38 基×0x28/
   ucomiss+lahf+test ah,0x44 奇偶门=float!=0/+0x24→call 0x6f139620@
   0x6f198c2e}；case3 无段早退门 `Q2_CASE3_NOSEG_OFFS=(0x10,0x14)`（==→返 0）
   ＋双 ret `Q2_CASE3_RET_STAS={0x6f19bd55,0x6f19bd5b}`＋14 站集；case2 1.0f
   池 0x6f95ac20/一次门旗 0x6fbe3fe8/xmmword 带 {fb8,fc8,fd8}/两站
   {(0x6f19e0eb→0x6f1aa2b0),(0x6f19e191→0x6f19ebf0)}/设备族九站＋孤站三靶；
   case0 臂前奏读形 `Q2_CASE0_THIS_FROM_OFF=0x14`（对合候选·归属 E-0274 域）；
   case4 对象域 {+0x1c this/+0x18 栈参/+0xc 函数指针}＋首呼站 0x6f13a0ba→
   0x6f04f200。
5. **文档面**：模块头②证据锚/④未决改写（U1/U2 闭合并注明本刀消费）＋R225 读
   法精化与量纲勘正段；`drawpass.rs` Q2Record 分域注记（4 dword 排序面不扩——
   类型 5 +0x10/+0x14 以布局常量承载，不动 q2_compare 面）。

## 未决项

- U3 qsort 等键序（产品稳定排序=确定性选择非钉值）/U4 段表 mode 域/U5 设备三
  提交计划步承载——承原样。
- R225 沿留①②④⑤⑥（0x6f7469f2 业务名/记录分域业务名/1.0f 池消费语义/qsort
  CRT 绑定面/等键序承原样）＝取证域窗面，本写码刀不取。

## 验证结果（多窗口令·全量未跑）

- `cargo test --workspace --test drawpass_batch_e0291`＝**14 passed 0 failed**
  （9 既有＋新增 r225_dispatch_shape_pins/r225_case_bodies_static_face/
  r225_record_layout_domain/r225_case5_field_fn_call_shape/r225_case_semantics_pins
  五测；首跑 1 个 unused import（Q2CaseBody）＋1 处套件内改名遗漏即修）。
- `cargo test --workspace --lib drawpass`＝13 passed（1283 filtered）——
  **cfg(test) 盲区一笔**：`cargo check --lib` 不编译 lib 内建测，batch.rs 自带
  cfg(test) 两处 Case5VtableCall 残留由 --lib 跑出（E0599）即修；记忆在案复证。
- 同域回归五套件＝**40 passed 0 failed**（drawpass_e0274 5/5＋drawpass_lays_e0288
  9/9＋model_mesh_segments_e0285 10/10＋menu_queue_bands_e0303 5/5＋
  menu_band_order_e0274 11/11）。
- `cargo check -p war3 --lib` EXIT=0；触及三件 rustfmt --check CLEAN。
- `cargo test --workspace --test evidence_index_format`＝**6 passed 0 failed**
  （勘正笔后终读数——首跑 5/1 红：主刀 439b04032 的 EVIDENCE.md 行替换把完整
  `\r\n` term 补进 new_row 而 `base[le:]` 自带 `\n`＝`\r\n\n` 双换行→表区 323
  空行；CR 守恒断言抓不到纯 LF 空行。勘正笔 04e927ea2 精确剥孤立 `\n` 一个
  字节（123130→123129·CR 守恒 397·行数−1·其余字节恒等断言）＝E-0291 行内容
  零改动。builder 已补 term 只补 CR＋表区空行/行数守恒断言——下次 BLOBFILE
  行级替换照此形。

## 账目

- crates：`render/drawpass/batch.rs`（消费主体）＋`render/drawpass.rs`（Q2Record
  分域注记两行 doc）＋`tests/drawpass_batch_e0291.rs`（9→14 测）。
- 共享档：`docs/evidence/e0291.md`（消费注记二·纯 LF 尾追加·显式 --base）＋
  `docs/tracks/tr-render.md`（前沿 R227 置顶·动态锚第一条前沿行 1:1 前插＋可写
  刀行 q2 token 翻「已落」）＋`docs/EVIDENCE.md`（E-0291 行开发/增补列尾 token·
  mixed blob 行级替换·该行 CRLF 终止保留·CR 守恒 397 断言）＋本台账 R227 节
  （BLOBFILE·显式 --base）。
- 工作件留 `.local/render-q2wire-w-r227/`（blob/commit 消息/套件日志）不入仓。

## 沿留移交（R228 起·按需域窗）

- R225 沿留①②④⑤⑥承原样（业务名/常量池语义/qsort CRT＝取证域窗面）。
- 产品侧后续消费入口（本刀不取）：case1 发射器遍历域的产品发射器表承载、case3
  无段门接入批量装配链、case5 直呼步的记录生产方（+0x10/+0x14 两 dword 的写方
  域＝记录域窗未决，Q2Record 4 dword 面不扩）。

---

# 续棒 R228（2026-12-19·同会话续棒·调度续棒令：R227 沿留「产品侧新沿留」三件）

## 对账（续棒开工）

- fetch 后 HEAD==origin/main==cf5d3c99d；班中前移两笔（4f23437e＝BATTLE-CINEWIRE-W
  battle R561＋cf5d3c99d＝BATTLE-CINEGATE-EV 续棒 battle R560）＝battle 域·与
  本面四共享档行级不相交（其 EVIDENCE.md 动 E-0328 行·本笔若动 E-0291 行）。
- 台账末节现读第227轮＝第228轮 pickaxe 零命中 ⇒ 取号 R228。
- batch.rs 现读末笔=本窗 439b04032·盘面 clean ⇒ 三件沿留未被消费。
- Game.dll sha256 动前一致；sentinel clean。

## 实现范围（①②落码·③登记空洞）

- **①case1 发射器遍历域产品承载**（SEQ 逐站机读母本=摘要 R2 26 条）：门函数
  `q2_case1_value_gate`（ucomiss 0.0＋lahf＋test ah,0x44＋jnp 奇偶门标志表：
  非零→ah&0x44=0x00 popcount 偶→PF=1→跳过；零→0x40 奇→PF=0→call；NaN→0x04
  奇→call＝**零值/NaN→登记、非零→跳过**）＋遍历计划 `q2_case1_walk_plan`
  （索引带 esi×4→记录基+索引×0x28〔lea [eax+eax*4]×8 机读形〕→门→逐合格
  发射步 {band_pos,emitter_index,register_handle}＝`mov ecx,[rec+0x24]→call
  0x6f139620`）；越界＝断言承载（引擎裸读域·first_visible_trip 同风格）；
  环头每轮重读三域（callee 可改）＝快照承载＋doc 注明运行期面。
- **②case3 无段门接批量装配链**：双臂计划 `Q2Case3Plan`/`q2_case3_plan`
  （[+0x14]==[+0x10]→NoSegment 早退返 0／≠→Submit 主臂返 1·ret 站常量组对
  合）——case3 自带段环+槽 27/28/29 提交（14 站记载组序非逐站钉）＝体级仍
  U5 计划步承载，门级接入调用方分派面。
- **③case5 直呼步记录生产方＝登记空洞零猜测**：类型 5 记录 +0x10/+0x14 两
  dword 的写方域未证（记录域窗）——Q2Record 4 dword 排序面不扩维持；交取证
  窗另派（q2 记录生产体/登记侧写方普查）。
- 模块头 doc 补 R228 续笔段；业务名（发射器容器/记录/门值语义）沿留②不发明。

## 验证结果（多窗口令·全量未跑）

- `cargo test --workspace --test drawpass_batch_e0291`＝**19 passed 0 failed**
  （14 既有＋r228_case1_value_gate_flag_table／r228_case1_walk_plan_seq／
  r228_case1_walk_plan_record_bounds（should_panic）／
  r228_case1_walk_plan_band_bounds（should_panic）／r228_case3_plan_arms 五测；
  首跑 1 笔 import 漏 `q2_case1_value_gate` 即修）。
- `cargo test --workspace --lib drawpass`＝13 passed；同域回归五套件＝40/0；
  `cargo check -p war3 --lib` EXIT=0；触及两件 rustfmt --check CLEAN。

## 续棒账目

- crates：`render/drawpass/batch.rs`（R228 续笔节）＋`tests/drawpass_batch_e0291.rs`
  （14→19 测）。
- 共享档：台账 R228 节＋tr-render 前沿 R228 置顶＋e0291.md 消费注记二续笔小节
  ＋docs/EVIDENCE.md E-0291 行增补列 token（旧段日期瘦身腾位）——全 BLOBFILE
  自现 HEAD blob·显式 --base。
- 本记录续笔（本节）同笔落库。

## 续棒后沿留（R229 起）

- ③case5 记录生产方（+0x10/+0x14 写方域＝记录域窗·取证面）。
- R225 沿留①②④⑤⑥承原样（0x6f7469f2/记录分域业务名/1.0f 池语义/qsort CRT/
  等键序）＋case1 三域业务名（发射器容器/记录/门值）＝取证域窗。
- case1 引擎环内每轮重读三域的运行期动态面＝他机运行期通道。

---

# 续棒 R229（2026-12-19·同会话续棒三·转取证窗·R228 沿留③＋case1 业务名＋R225 薄面）

## 对账（续棒开工）

- fetch 后 HEAD==origin/main==175a44aed2；班中前移四笔（menu R501/R502＋勘正笔＋battle R562/R563）＝EVIDENCE.md E-0273/E-0328 行与本窗 E-0291 行行级不相交·其余四共享档零交集。
- render 台账末节现读第228轮＝第229轮 pickaxe 零命中 ⇒ 取号 R229。
- ③面（记录写方域）未被消费（e0291.md 无类型 5 生产体在档·grep 6f1390c0 零命中）。
- Game.dll sha256 动前一致；sentinel clean。

## 取证面（零桥 capstone＋PE 直读·零新 job）

**主面③＝q2 类型 5 记录生产方写方域（e0291 未决面·R228 沿留③）闭合**：
- **FUN_6f137af0＝距离带追加体 own-body 全形** [0x6f137af0,0x6f137bb0) 192B/57
  ret_true_pad（ret 8@0x6f137bad·builder 机械读数）＝thiscall {ecx=节点,
  edx=**kind**}·栈 {世界位置 vec3, 键}——四域写齐 {+0=kind(edx 参), +4=键(栈2),
  +8=视距²(xmm 机算 |pos−视点 DAT_6fbc6bd8/bdc/be0|²), +0xC=节点(ecx)}；
  容量/计数/带基/粒度四域锚 {0x6fbc6bb8/bbc/bc0/bc4}＋扩容支 {0x6f137870 粒度
  查询·0x6f13a020 扩带}；**+0x10/+0x14 零写站（负断言）**。e0303「每件 {+0=0}」
  读法精化＝+0 源 edx 参（历史节不回改）。
- caller census＝**E8 恰 5 站** {0x6f13749f/524/5a1/637/7f1}（e0303 既档逐位对
  合）＋E9/dw 全零——五登记体 kind 源站级机读＝**谱 {0,1,2,3,4}·无 5**
  （460=0x24 步子对象环 k4·82B/35｜4c0=k2·127B/44｜540=k1·124B/43｜5c0=渲染对
  象 [esi+0x120] 键 k0·457B/143 兼 q1 域｜790=k3·127B/43）。
- **FUN_6f1390c0＝类型 5 记录生产体** [0x6f1390c0,0x6f13918c) 204B/61 ret_cc4
  （ret 0xc@0x6f139189）＝thiscall {ecx=世界位置块, edx=键〔[ebp−4] 中转→
  [+4]@0x6f139124〕}·栈 {fn=[ebp+8], ecx 参=[ebp+0xc], edx 参=[ebp+0x10]}——
  **六域写齐 {+0=5(imm 硬编码@0x6f13916b), +4=键, +8=视距², +0xC=fn,
  +0x10=ecx 参, +0x14=edx 参}**＝R225 case5 消费面 {+0xC fn,+0x10,+0x14} 逐域
  闭环（臂四站 FFD0 直呼形对合）。扩容支复用 {0x6f137870,0x6f13a020}。
- caller census＝**E8 恰 1 站 0x6f7140ba**＋E9/dw 全零——宿主 **FUN_6f714040
  ＝水层 pass**（161B/55 ret_cc15）＝[ecx+0x970]&0x10 门（e0268 ctx+0x970 旗既
  档）→[ebx+0x30c]−1 层环×[ebx+0x110] 计数×[ebx+0x114] 指针数组（e0268 tile
  地面 pass 同对域既档）→逐 cell {call 0x6f726500 取世界位置→0x6f1390c0
  (ecx=位置块, **edx=键 0xffffff9c=−100**@0x6f7140ac; 栈 {**fn=0x6f743b20 常
  量**@0x6f7140b5, cell=esi, 层序})}＝q2_compare 键升序⇒水层先于一般键提交。
- **0x6f743b20＝水层转发壳**（14B/5 条：push edx/push ecx/mov ecx,[ecx+0x90]/
  call 0x6f737960/ret）＝[cell+0x90] 水面实例域→0x6f737960＝e0300 事实④「层
  环单层绘制」既档——**类型 5 记录业务名＝水层提交记录**（地形水层带函数指针
  直呼）。
- abs 0x6fbc6bc0 引用恰 4 站 {0x6f137b86 af0 写侧·0x6f138212 walker 读侧（R225
  既档）·0x6f139112 prod 写侧·0x6f9449b0 非对齐域读站（cc 环绕 stub 形·沿留）}。

**副面＝case1 三域业务名（既档引用即闭·零新取证）**：e0235 勘正（bo）「
FUN_6f198c00＝发射器遍历门·发射器记录（0x28 步）驱动走查」＋e0282 拓扑（
0x6f139620 递归节点走查器·case1∈+0xdc 附加列表）——case1 this＝场景图节点；
[节点+0x38] 0x28 步＝发射器记录带（+0x24=登记柄→模型带走查器递归）；[+0x48]
＝发射器索引带；[+0x50]＝发射器计数；记录头 float＝发射器门值（==0/NaN→递归
走查·非零→跳过·R228 标志表机证；业务语义未定谳沿留）。

**R225 薄面顺带**：
- ①**0x6f7469f2 宿主定谳＝0x6f7469e0**（32B/15·**56 8b 71 18 非标序言族**）＝
  [ecx+0x18] 计数×[ecx+0x1c] 元素带→逐元素 ecx=[edi]→call case2（R225 回扫候
  选集缺 56 8b 71 18 形＝未定谳根因·lesson 216 姊妹形再证）＋孪生 0x6f746a00
  （[+0x28]/[+0x2c] 域·call 0x6f7469e0 递归形）。
- ②记录分域布局业务名＝主面③闭（kind∈{0..4} 四域面／kind5 六域面）。
- ④**0x6f95ac20＝恒等行 (1.0f,0,0,0) 16B**（.rdata 机读 {3f800000,0,0,0}·
  ac30 起函数指针带＝池带外沿）＝e0304「基 A←4×4 单位阵常量」语境对合——
  case2 九站＝实例装配恒等分量装载。
- ⑤qsort CRT 绑定面＝运行期承原样（零取证）；⑥等键序承原样。
- 0x6f139620 census 对合＝E8 {0x6f0a4469,0x6f139773 自递归,0x6f198c2e case1,
  0x6f7374e7 纯色覆盖层 pass}＋E9 0x6f186312＝e0268「模型带走查器」函数级
  callers 对合（R225 沿留②业务名既档引用即闭）。

## 验证结果（纯取证零码·全量未跑〔多窗口令〕）

- 探针 `evidence/parsers/probe_render_q2rec_prod_ev.py` **247/247 全绿**（S0
  sha 门＋R1 af0 四域写面/零写站负断言＋R2/R5 双 census＋R3 五体 kind 源站＋
  R4 prod 六域写面＋R6 水层 pass 域锚＋R7 转发壳＋R8 双环体＋R9 abs 恰 4 站＋
  R10 恒等行＋R11 走查器 census 对合）＝--write 双跑＋--check 复跑同哈希
  **sha256 1dd9755ba9bb60ea92d4c1ca9c6ace86755a514b3050e2e9eb0e2bfbe1214850**
  （摘要 evidence/summaries/render-q2rec-prod-ev.txt 4080B 纯 LF·探针 sha256
  b7d6c5937031f5667fe351b782fa475938c53accd382bd4ecc562979a0ff2625 27095B）＝
  PIN 表＝builder bp.py 自 recon_out.json 机械注入零手抄＝生成期自检红四笔全
  检查侧（REPO 层数/模块 import/loads 形/R9 int-hex 型——机器读数为准）＝
  evidence_index_format 触 EVIDENCE.md 随跑（提交后复跑）。

## 续棒账目

- 新件：evidence/parsers/probe_render_q2rec_prod_ev.py＋evidence/summaries/
  render-q2rec-prod-ev.txt（PATH=blobfile 等号形）。
- 共享档：docs/evidence/e0291.md（取证注记三·BLOBFILE 纯 LF 尾追加）＋台账
  R229 节（同款）＋docs/tracks/tr-render.md（前沿 R229 置顶·动态锚）＋
  docs/EVIDENCE.md（E-0291 行增补列瘦身加 token）＋本记录续笔（工作树形）。
- 工作件留 .local/render-q2wire-ev-r229/（bp.py/gen_probe.py/recon_out.json/
  dump/日志）不入仓＝crates 零触碰＝他窗在途件零触碰零卷入。

## 续棒后沿留（R230 起·按需域窗）

- 0x6f9449b0 非对齐域读站（cc 环绕 stub 形）全形＝cc-run 域窗。
- case1 发射器门值 float 业务语义（==0→走查的选择语义）＝运行期他机。
- 五登记体（k0..k4）子对象带业务名（0x24 步记录域窗·按需）。
- e0303 未决③「趟记录 +0x24 消费站」承原样（趟域非 q2 记录域）。
