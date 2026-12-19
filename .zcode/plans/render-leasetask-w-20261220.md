# RENDER-LEASETASK-W 任务记录（render 台账 R246·消费落码窗·2026-12-20）

## 目标

消费 docs/tracks/tr-render.md 可写刀行「租约任务域」挂刀（R244 RENDER-Q2LEASE-EV 取证闭合挂出）：
按 `docs/evidence/e0291.md` 取证注记十五（R244）与租约域各节（R239–R244）已闭合证据，重建
q2 租约任务域产品模型纯层（租约提交执行 lease_exec_big 七臂、owner_pre 分态清理、task_lookup
链走查的契约常量、计划与位形承载；复用既有 q2 系单源原语）。只消费已闭合证据，运行期接线不落。

## 证据 ID 与依赖

- 主面：E-0291 取证注记十五（R244）＝lease_exec_big 0x6f7af0a0 own-body 全 SEQ（758B/208
  ret_true_pad）＋owner_pre 0x6f7b8390（232B/68）＋task_lookup 0x6f7b87e0（153B/65）＋lock 二层
  0x6f158610/0x6f1586d0＋subobj ctor 0x6f1574a0＋锁域辅助面形状登记＋elem_dtor 0x6f7a7590 复读
  互证＋drain 0x6f04d0f0 裁定。
- 承接：取证注记十三（R241）租约元素三字段布局＋哨兵编码（已在 `q2_farm.rs` 消费落码——本刀
  复用单源）；取证注记十四（R243）ctx 三槽首 0x6fbef824＋栈属主 0x6f7adef0 pend>0 支既档 join；
  R242 消费注记五＝q2_farm.rs／drawpass_farm_e0291b.rs 落码样板。
- 契约源＝在档探针 `evidence/parsers/probe_render_q2lease_ev.py`（PIN 表，73/73 SELF-CHECK
  ALL PASS，sha256 43bf57df1600fc7167836dc59c21e9316449abe7dfb1a068f3b60aad880149f4）；验收入口
  ＝摘要 `evidence/summaries/render-q2lease-ev.txt`（7614B 纯 LF，sha256
  9000cd23cee956aec01b6f5e565e2eb3e5b29169f5525ea0016683e6a01949ea）。
- Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（PIN['dll_sha']
  与本地实跑一致，recon_pin.py S0）。
- 零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台。

## 开工对账

- fetch HEAD==origin/main==d38a403b1（调度基点一致）；sentinel clean。
- 台账末节现读＝`## w44 第244轮`（RENDER-Q2LEASE-EV 取证窗）；任务书预期 R245 被同轮
  RENDER-Q2LEASE-EV2 取证窗在途占→本窗预期让号取 R246；落库前现读台账复核（撞号按先落库保号）。
- 「第246轮」「render-leasetask」ls-files/台账零命中（开工时点）；件名谱 lease（q2lease 已被
  R244 占用，本窗用 `render-leasetask`／`drawpass_lease_e0291c` 谱）。
- 盘面他窗在途件（git status 现读）：battle-ctrlgroup-w2 计划＋ctrlgroup.rs＋modes.rs（battle
  写码窗）；probe_render_sdbhost20_ev.py＋render-sdbhost20-ev.txt（render 取证窗）；.local_q2sub_
  ledger_tail.txt（死窗残留只读）——零触碰零卷入。

## 机械 recon（站址禁手推纪律）

工作件 `.local/render-leasetask-w-r246/recon_pin.py`（不入仓）：ast.literal_eval 解析 PIN 行，
逐键机读核（站号 vs VA 口径混用逐键判别）＋全 jcc/jmp 靶图（lease_exec 25 jcc、owner_pre 12、
task_lookup 8 全落点）。Game.dll sha 实跑一致。关键机读定谳：

1. **跳表七靶**（VA→seq byte_off）：arm0=103、arm1=523、arm2=706、arm3=546、arm4=443、
   arm5=473、arm6=653；jtable_va=0x6f7af398（rel=760，体尾外数据）。
2. **类型特判链**：t==7→ebx=0x35（站66）；t==8→ebx=0x33（59）；t==9→ebx=1（52）；默认 ebx=0x2d
   （45）；**sete cl@79 的条件＝cmp ebx,1@76（汇合后重比较）**＝cl=(ebx==1) ⟺ t==9。
3. **公共收尾段 rel 706..755**＝`lea ecx,[esi+0x3e4]`→EnterCS@712→push edi@717→mov
   ecx,0x6fbef898@718→call 0x6f7b8880@723→LeaveCS@734→cookie 检查@747→ret 4@755。全部臂尾
   jmp 0x6f7af362（706）汇合于此；**臂2(type3) 跳表直落此处＝臂内空·走公共收尾（注册段）·
   非空转直退**（注记①「空支直退」机读精化候选·历史节不回改）。
4. **臂0(type1)**：[edi+0x28] 存帧→test cl@112→je@114→rel 395（共享锁段）＝cl==0（t≠9）支；
   cl!=0（t==9）支＝三 memset 0x103（0x6f7716ba thunk·站120/173/199 布栈）＋'game' 0x67616d65
   imm32@271→0x6f153f50/fb0/f70（239/255/276）→0x6f155f60 格式化@338（ecx=[edi+0x18c]、
   edx=帧值+0x38）→cmp eax,1@343/jne@346→rel 379（ebx 细化段）→==1 支回调 0x6f7ba260@369
   （ecx=esi·push 三帧槽）→jmp 706。**rel 379..392（cmp5/cmove ebx 0x35/0x11）只被 346 jne 进**
   （type1∧t==9∧fmt≠1·code==5→0x35 else 0x11）。
5. **共享锁段 rel 395..438**：EnterCS@401→[esi+0x414] test@412→je@414→rel 427（空对象→ExitCS
   @433→jmp 706）；非空→[esi+0x400]=ebx 写码@416→call 0x6f1645b0@422（ecx=[esi+0x414]）→
   ExitCS@433→jmp 706。两入口 {114 je（ebx=特判值）｜346 jne 路径（ebx=cmove 精化值）}。
6. **臂3(type4)**（rel 546）：位门 [edi+0x24]>>1&1→jne@554→rel 570（位1→xor 双零）；位0→读
   [edi+0x29c]/[edi+0x298]（556/562）→jmp@568→rel 574 push 六参→call 0x6f7b7410@594→EnterCS@605
   →[esi+0x620] test@616/jle@618→rel 640（计数≤0→ExitCS@646→jmp 706）；>0→push ebx@620→
   lea ecx,[esi+0x618]@621→call 0x6f7bc660@627→push ebx@632→mov ecx,esi@633→call 0x6f7b9e80@635
   →ExitCS@646→jmp 706。
7. **臂4(type5)**（rel 443）：test cl→je@445→706（cl==0 直落公共收尾）；cl!=0→cmp
   [edi+0x2a4],0@451/je@458→rel 473（域门空→臂5 入口续走）；else lea ecx,[edi+0x70]@460→call
   0x6f156530@463→jmp 706。
8. **臂5(type6)**（rel 473）：test cl→je@475→706；cl!=0→call 0x6f156110@490（ecx=[edi+0x70]、
   edx=&[ebp-0x1394]）→cmp eax,1@495/jne@498→706；==1→回调 0x6f7ba610@513（ecx=esi）→jmp 706。
9. **臂1(type2)**（rel 523）：lea eax,[edi+0x70]→mov ecx,esi→push eax→[edi+0x28] 读→push ebx→
   push [eax+0xc]→call 0x6f7b7590@536→jmp 706。
10. **臂6(type7)**（rel 653）：位门同构（653..675）→push 六参→call 0x6f7b7410@701→直落 706
    公共收尾（EnterCS→push edi→注册 0x6f7b8880(this=0x6fbef898)→LeaveCS→GS 尾）。
11. **owner_pre 分态门**（全靶图）：[esi+0x418]≠0→task_lookup(0x6fbef820, arg)@31＋[0x418]=0@36；
    state=[esi+0x3fc]@46：==0→je@54 rel 152（域门 [esi+0x630]@152：≠0→push 0xc@161＋清零@165→
    call 0x6f7b7ae0@175；==0→je@159 rel 180 跳过）；∈[2,4]（cmp2/jl@59＋cmp5/jge@64）→push 七参
    {6×0＋[esi+0x400]}（66..78）→call 0x6f7b72f0@86→**jmp@91 rel 143＝跳过 [esi+0x328]→0x6f7b73e0
    段**；∈[7,8]（cmp7/jl@96 不中→cmp8/jle@101 中）→push 0@119/push 0xc@121→call 0x6f7b78e0@125
    →fallthrough 130；==0xb→push 0xc@108→call 0x6f7b73b0@112→jmp@117→130；其余 v→jne@106→130。
    公共尾：push [esi+0x328]@130→call 0x6f7b73e0@138→push 0@143→call 0x6f7b0310@147→域门→
    对象门 [esi+0x414]（≠0→call 0x6f1645b0@190＋call 0x6f1645f0@201＋[0x414]=0@206；空→je@188
    rel 216）→ExitCS@222→xor eax,eax@228→ret@231（返 0）。**读法精化候选**：注记②「公共尾
    [esi+0x328]→0x6f7b73e0→0x6f7b0310」——机读＝72f0 支（v∈[2,4]）jmp@91 跳过 73e0 段直落
    push 0→0310（历史节不回改）。
12. **task_lookup 走查**（全靶图）：原子门 call 0x6f152ac0@25（ecx=arg＋0x10、ebx=[arg+0xc]
    key）→test@30/jne@32→rel 88（busy→mov eax,edi(0)→ret 4@96）；esi=ctx+4@34（[ebp+8] 备份）
    ＝0x6fbef824；ebx==0→je@42→88；lock_enter(ecx=ctx+0x20, idx=1)@54；链头 [esi+0x34]@59/
    test@62/jle@64→rel 78（空→lock_exit(ecx=[ebp-8])@83→ret 0@96）；环：cmp [esi+0xc],ebx@66/
    je@69→99 命中支／next=[esi+8]@71/test@74/jg@76→66 回边（环出≤0→78）；命中：cmp
    [esi+0x10],edi(0)@99/jne@102→rel 118（门非零→118 ebx=[ebp-4]→lock_exit(ecx=ebx+0x24)@126
    →test edi@131/je@133→88 返 0）；门零→ecx=[ebp+8]@104/push esi@107→call 0x6f7bbe70@108
    （注销·唯一 E8 caller）→edi=1@113→lock_exit@126→edi!=0→edx=[ebx]@135（vt）→ecx=ebx@137/
    push esi@139→call [edx]@140（vt[0] 虚回调）→eax=edi@142→ret 1@150。
13. caller 三表机读：lease_exec 恰 4 站 {0x6f7ae087∈0x6f7adef0 栈属主、0x6f7aea4d/0x6f7aec30∈
    0x6f7ae980、0x6f7b9e68∈0x7b9d50}；owner_pre 恰 2 站 {0x6f7adf5d∈0x6f7adef0、0x6f7abddc∈
    0x6f7abd5c}；task_lookup 恰 2 站 {0x6f7abe44∈0x6f7abd5c、0x6f7b83af∈0x6f7b8390}；
    0x6f7abd5c＝owner_pre/task_lookup 共同上游宿主。

## 实现范围（证据契约）

新子模块 `crates/war3/src/render/drawpass/q2_lease.rs`（q2_farm.rs 已 1167 行超 1000 行带；
drawpass.rs 挂 `pub mod q2_lease`）＋新套件 `crates/war3/tests/drawpass_lease_e0291c.rs`。
承载四段（纯数据零 wgpu·只消费已闭合证据）：

- C1 契约常量与体表：三主体＋lock 二层对＋subobj ctor＋elem_dtor/drain 对照的身份
  {VA, size, insns, kind, sha256, rets} 表（PIN bodies 全字段）；GS 帧 {0x13a0, __chkstk
  0x6f7712b0, cookie 0x6fb6a774（复用 q2_farm::FARM_SECURITY_COOKIE 同全局单源）,
  __security_check_cookie 0x6f771125}；this/任务记录域偏移九域＋任务记录八域；类型特判
  常量 {0x35,0x33,1,0x2d;cmove 0x35/0x11}；七码门 {add 0x7fffffff,cmp 6,ja} 值域 [1,7]；
  跳表 {VA 0x6f7af398＋七靶}；全局 {租约 ctx 0x6fbef820/三槽首 0x6fbef824/注册 ctx
  0x6fbef898/事件表 0x6fbdbc2c/重试计数 0x6fb684cc/超时 0xea60/高位掩码 0xffe00000}；
  七臂 callee＋分态清理 callee＋对象对 0x6f1645b0/45f0＋注销 0x6f7bbe70；锁域辅助形状表
  （PIN aux 去重 25 体）；IAT 名面；census 六值。
- C2 lease_exec 七臂计划模型：`type_dispatch(t) -> (charcode, flag)` 纯函数；
  `LeaseArm` 七枚举＋`arm_of(code)`（[1,7]）；`lease_exec_plan(code, t)` 按 recon 臂语义
  逐句聚合 `LeaseExecStep` 枚举 {LoadPayload, FormatChain, FmtResultBranch, RefineCharcode,
  SharedLockSection, SixArgCall, FlushCountSection, ArmCall, GateBranch, SharedTail}；
  公共收尾段＝SharedTail {EnterCS→Register(0x6fbef898, task, 0x6f7b8880)→LeaveCS→GsCheck→
  Ret4}；臂2＝臂内空直落 SharedTail。
- C3 owner_pre 分态清理模型：`OwnerPreBranch` 五支枚举＋`owner_pre_branch(v) -> OwnerPreBranch`
  纯函数（Zero→域门支·Two..Four→72f0·Seven..Eight→78e0·Eleven→73b0·Other→直落）＋
  `owner_pre_plan(state, domain_nonzero, has_lookup)` 步序（含 72f0 支跳过 73e0 段的机读
  精化形）。
- C4 task_lookup 走查模型：`task_lookup_walk(ctx, key, &mut mem) -> TaskLookupTrace`（合成
  SparseDwords——复用 `q2_farm::{DwordMem, SparseDwords}` 单源）：原子门 busy／空 key／
  空链／未命中／命中门非零／命中注销＋vt[0] 回调六场景 trace；node 布局 {+8 next, +0xc key,
  +0x10 gate} 机读承载。
- 显式未决（UNPROVEN·不落码猜测）：U1 七臂 callee 深层六体＋owner_pre 分态清理六 callee
  own-body（R244 沿留①⑤·租约域窗）——计划步整步承载；U2 三上游宿主 own-body（R244 沿留②）
  ——caller 锚承载；U3 CAS 慢原子 own-body＋修复原语（R244 沿留③·锁域窗）——形状登记承载；
  U4 index_entry 表 256 项×0x14B 布局（R244 沿留④·锁域窗）——零承载；U5 vt[0] 回调目标
  （运行期虚分派）——合成内存 vt 槽承载，不发明业务名；U6 `0x6f7b8880` 注册体语义（沿留①）——
  计划步承载。运行期接线（谁调 lease_exec/owner_pre、GS cookie 实值、事件表实值）不落。

## 验收向量（开写前记录）

- 新套件 `drawpass_lease_e0291c`：V1 摘要钉（render-q2lease-ev.txt LF 归一 sha256
  9000cd23…49ea·7614B·TOTAL 73 PASS 73 FAIL 0）；V2 体表对 PIN bodies 全字段（运行时
  解析 PIN 行·Python 字面量子集解析器·零手抄）；V3 类型特判＋七码门＋跳表七靶；
  V4 臂计划逐句（七臂 recon 站序）；V5 owner_pre 分态门五支＋跳过段精化形；V6 task_lookup
  六场景走查（合成内存期望值＝独立 python 位级参考实现产出·与 Rust 模型零共享代码）；
  V7 锁域辅助形状 25 体＋census＋IAT；V8 caller 三表。
- 同域回归：drawpass_batch_e0291／drawpass_farm_e0291b／drawpass_e0274／drawpass_lays_e0288
  ／menu_band_order_e0274／menu_queue_bands_e0303／model_mesh_segments_e0285（触及 q2_farm
  use 面）；加 evidence_index_format（EVIDENCE.md E-0291 行改动时）。
- 触及面 cargo check -p war3 --lib／--test drawpass_lease_e0291c；rustfmt 单文件。
- 多窗口令：全量未跑，如实注明。

## 验证结果

（实际输出·2026-12-20）

- 新套件 `drawpass_lease_e0291c` **9/9**（V1 摘要钉 ev1 73/73＋探针 sha＋dll 身份／
  V2 体表对 ev1 PIN bodies 全字段＋GS 帧三站＋seq 闭合／V3 类型特判 ebx 四支＋
  sete cl 条件站＋七码门三站＋跳表七靶＋arm_index/arm_of 位形／V4 七臂 callee 站序
  （arm0 memset/format/callback＋arm1/4b/5/6参/冲刷/收尾三站）＋臂计划两形／V5
  owner_pre 五 gates＋72f0 七参 push 序＋callee 站恒等＋jmp@91 跳过段＋分态全域
  v=0..13＋计划两形＋caller 原钉分轨／V6 task_lookup 站序恒等＋走查六场景＋caller
  原钉分轨／V7 aux 去重 25 体（owner2 行 R244 原钉分轨＋勘正外 24 行恒等）＋census
  ＋IAT／V8 caller 三表勘正承载＋extent 区间包含＋伪宿主字节形＋单源复用／V9
  R245 承档表 13 行对 ev2 PIN＋真宿主 prev_cc＋558bec＋伪宿主字节形＋extent 尾
  ＋ev2 摘要钉 15597B 同哈希）。
- lib 内嵌 `q2_lease::tests` **7/7**。
- 同域回归七套件 **84/0**（drawpass_batch_e0291 32·drawpass_farm_e0291b 12·
  drawpass_e0274 5·drawpass_lays_e0288 9·menu_band_order_e0274 11·
  menu_queue_bands_e0303 5·model_mesh_segments_e0285 10）。
- `cargo check -p war3 --lib` EXIT 0 零警告；rustfmt 三触及件 CLEAN
  （q2_lease.rs／drawpass.rs／drawpass_lease_e0291c.rs）。
- evidence_index_format：EVIDENCE.md E-0291 行改动后跑（见账目）。
- **全量未跑（多窗口令）**。
- 生成期自检红如实＝测试侧编译五笔（prets 二次 map／rels 解引用／String-&str 三笔）
  ＋断言格式三笔（capstone 小立即数十进制渲染＝ebx imm 期望串双形归一／owner_pre
  push 序盲扫改 seq 遍历过滤／st_task 无 lookup_ctx 键＝ctx 站断言移 owner_pre 侧）＋
  extent 手算一笔（0x6f7abce0+393=0x6f7abe69 非 be59·域算术当场抓）——全检查侧，
  机器读数为准改检查侧零钉值改动。

## 班中对账更新（R245 落库消化）

落码中途现读台账：**R245（RENDER-Q2LEASE-EV2 取证窗）已落库**（e0291 取证注记十七·
台账第245轮节·探针 ev2 245/245 sha256 a702d7d0…d94bad）＝R244 沿留①②③④⑤五面
闭合。本刀消化三件：

1. **伪宿主勘正承档**：0x6f7abd5c『269B 宿主』系 arm3 尾跳 `e9 cc000000` 的 rel32
   操作数场址＝真宿主 **0x6f7abce0 393B/122 ret_true_pad**（prev_cc＋558bec 坐实）。
   产品三处随勘正更新：LOCK_AUX_TABLE owner2 行／OWNER_PRE_CALLERS[1]．1／
   TASK_LOOKUP_CALLERS[0].1；**R244 原钉（伪宿主）在测试侧分轨机械承载**
   （v5/v6/v7 显式断言 ev1 原钉值·历史节不回改同形）；extent 区间包含核＋伪宿主
   字节形 `000000ff7514b920`（ev2 PIN true_start.abd5c_bytes）双机读入表。
2. **R245_CALLEE_BODIES 13 行承档表**（ev2 PIN 机械产出）：七臂 callee 六体
   {0x6f155f60＝**CheckRevision 体**·0x6f7ba260·0x6f7ba610·0x6f7b8880·0x6f156110·
   0x6f7b7410}＋owner_pre 六 callee {0x6f7b72f0＝六参串拷贝分发体·Storm!#501×3…}＋
   真宿主——业务名承档不发明（R245 在档名）；头注 U1–U4 改「R245 已闭合」形；
   **仍 UNPROVEN＝U5 臂3 冲刷对 0x6f7bc660/0x6f7b9e80（R245 沿留①清单）＋U6 vt[0]
   ＋U7 OS＋U8 运行期接线**。
3. **本刀读法精化候选两笔**（历史节不回改·消费注记六落档）：①注记①「臂2 空支
   直退」＝直落公共收尾段（锁 enter→任务记录注册→LeaveCS→GS 尾）·非空转直退；
   ②注记②「公共尾 [esi+0x328]→0x6f7b73e0」＝72f0 支（v∈[2,4]）jmp@91 跳过 73e0
   段直落 push 0→0310。另③**七码门合法域机读精化**：`(code+0x7fffffff) mod 2^32
   ≤ 6`（int32 解释 [-0x7fffffff,-0x7ffffff9]）——注记①「值域 [1,7]」为叙述简写
   （code=1..7 机读全部 ja 出界落公共收尾段·ja 靶=臂2 同靶 rel 706）。

## 账目

- crates：`render/drawpass/q2_lease.rs`（新）＋`render/drawpass.rs`（挂 pub mod）＋
  `tests/drawpass_lease_e0291c.rs`（新）＝其余零触碰。
- 共享档：`.zcode/plans/worldrender-parity-ledger.md`（R246 节·BLOBFILE 尾追加·显式 --base）；
  `docs/tracks/tr-render.md`（可写刀行租约任务域 token 回写「落码待验」·前沿行 R246 置顶
  【前沿行归取证窗——若 R245 取证窗先落库则只回写可写刀行·前沿行让渡】）；`docs/evidence/
  e0291.md`（消费注记六·BLOBFILE 尾追加）；`docs/EVIDENCE.md`（E-0291 行开发列尾 token·
  加跑 evidence_index_format·他窗在途 M 时按保护 swap 跑法）；任务记录本档（工作树形）。
- 工作件：.local/render-leasetask-w-r246/（recon_pin.py·recon_out.txt·vec_ref.py）不入仓。

## 未决项与沿留（R247 起·按需域窗）

- R244 沿留①②③④⑤⑥⑨承原样（租约 callee 深层/上游宿主/CAS 慢原子/表布局/分态 callee
  own-body 归取证窗；'.G'/'.I'、FuncInfo 归他机/MSVCR120）。
- 本刀读法精化候选两笔（历史节不回改·消费注记落档）：①注记①「臂2 空支直退」＝直落公共
  收尾段（锁 enter→注册→LeaveCS→GS 尾）·非空转；②注记②「公共尾 [esi+0x328]→0x6f7b73e0」
  ＝72f0 支（v∈[2,4]）jmp@91 跳过 73e0 段直落 0310。
- Py 字面量子集解析器现双份（drawpass_farm_e0291b.rs／drawpass_lease_e0291c.rs 各一）＝
  tests/common 公共化候选（归归属窗顺手消化·CONVENTIONS §5 欠账形）。
