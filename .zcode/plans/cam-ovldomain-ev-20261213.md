# CAM-OVLDOMAIN-EV 任务记录（2026-12-13，覆盖链输入域定谳窗→**对账核转窗**，battle 台账 **R298**〔开工实读前沿 R295＝CAM-CLASSARG-W 58d4dacc 本班顺延；任务书预取 R296＝班中 WSIM-EV25 f38046e8 先落库占 R296；本窗转 R297 落库前 OVL-BUCKET-EV 054a70af 先落库占 R297 **且任务书全谱被其消费**＝按 FOCUS7/R193/AUDIO-W5R「任务书范围被并行窗消费」先例转对账核转窗实取 R298；班中 main 三度前移 f38046e8/800a8d08/054a70af＝blob 基点 054a70af〕）

## 目标（任务书原文＋消费处置）

任务书＝R295 沿留①：覆盖桶 16 泛滥（87.5%）根因取证＝覆盖链输入域定谳（坐标形 vs 字节形）＋ctx+0x17c 装载域 origin 归一步骤定位。**开工后段发现该范围已被 OVL-BUCKET-EV R297（054a70af）零桥探针路线先落库消费**＝转对账核转窗：零重复落码，登记独立取证增量＋两源对合读数。

## 证据 ID / 依赖

- R290/R291/R294/R295（38e8e7ab/57d1b5ec·86d12cbd/58d4dacc）＋R297 OVL-BUCKET-EV（054a70af＝e0298 增补一节 §1–§5）。
- E-0252 事实②＋消费注记／E-0249 事实5 勘误＋⑥9／E-0300 增补四 P／E-0298 事实⑦⑧（在库引闭零重证）。
- ev30-a/b＋ev31-a/b/c（在库 raw）。

## 本窗独立取证读数（REA ev32-a..h 八 job 零 isError＋零桥 disp32 普查＋DotA 重算探针；零 crates、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

1. **臂1 输入域（ev32-a asm 字节级）**＝FUN_6f7250b0(x,y,?,gate) 三栈参直传 CALL FUN_6f726960→MOVZX ECX,AL 位算 RET 0x10；FUN_6f25150(x,y)＝[ctx+0x1ac+(ctx+0xbc)·y+x] 字节数组直读 RET 8；调用站（ev30-a 在库）＝覆盖环 (子格x,子格y,1,−1)/(子格x,子格y)。→与 R297 §1 gate=param_4/param_3 零读/6A FF 6A 01 53 56 同读＝**对合**。
2. **臂2**＝FUN_6f726960 直接子格索引读零世界换算（ev30-b 在库体级复读）；0.0078125 实站=FUN_6f71f0c0/FUN_6f733490。→R297 根因定谳同向＝**对合**。
3. **臂3 装载回调体级（ev32-c/d）**＝FUN_6f72ee70＝W3E! magic（DAT_6fa583ac）→版本门 (1<ver)∧(ver−3<9)→FUN_6f733230→FUN_6f733490（角点 dword0 打包含 origin 逐角量化＝归一在打包域）→FUN_6f723970(v>6)/6f73dc00→**FUN_6f72a8c0＝双网格 memset 0**→复位带＝零 w3e 数据入覆盖网格。→R297 §3 引擎反事实（装载期全零）的体级基座＝**对合＋体级补强**。
4. **增量＝FUN_6f73cdd0 面 OR/CLEAR 写原语（ev32-e 体级）**＝(ctx; x,y, 面门{1,2,4,8}, val, clr) 逐面 `cell|=val<<shift`／`&~(val<<shift)`——异于 FUN_6f737a70 整字节替换；唯一 caller（ev32-f）＝FUN_6f741ba0。**＝R297「四平面唯一写方仍=FUN_6f737a70 恰两站」的写方全谱精化（第三写站，原语不同）**。
5. **增量＝FUN_6f741ba0 计数器刷新原语体级（ev32-g）**＝前读 FUN_6f726960(x,y,1)→6 循环 {FUN_6f72ccc0(x,y,i)→FUN_6f73cdd0(x,y,1,DAT_6fa581a8[i],cnt≠0)}→回读差分返 bool。Ghidra 函数管理器独立条目 0x6f741ba0..0x6f741c0a（ev32-h resolve 定谳）；R297 §2 站点 0x6f741bb1/0x6f741bf4∈本条目体＝地址一致零事实冲突；其宿主标注 FUN_6f741980＝55 8B EC 回溯规则边界局限（resolve 为准先例）。FUN_6f741980 体（ev32-h）＝cliff 角 nibble 重建（角点 byte8 nibble 写域）。
6. **增量＝零桥 disp32 普查第三通道（ev32_disp17c_census.py，.text 3,879,851 指令）**＝0x17c 域 379 站（写 127/读 252）；地形带写站全零赋值/wipe（FUN_6f70be00 0x6f70c0a7 族/0x6f70e2e7/FUN_6f74afd0 族/0x6f7217xx 复位带）；0x6f7193e7 假命中＝FUN_6f719230（SLK 行对象构造器，+0x17c 属行对象）排除。→R297 E8/E9 census 外的直写通道＝⑧三通道复核（xrefs＋REA callers＋disp32）。
7. **臂4 重算对拍（ev32_w3e_bucket_recompute.py 独立实现）**＝DotA w3e ver11 129×129 origin=(-8192,-8192)、x9=col+192..320；产品链子格分布 {16:229,376（87.50%）,15:10,496,skip:128}＝R294/R295/R297 三方同值；位归因＝rec0 bit31/bit23/bit15 量化域各恰 8192 tile（=32,768 子格）＋bit7（ground14）135 tile＝与 R297 §3 位源分解同构；**origin 敏感性 {0:100%, +8192:100%, −4096:93.75%, −8192:87.50%}＝错在输入域非 origin 值的域级论证**（与 R297 值级绕回证伪互补）。

## 对账结论

- R297（OVL-BUCKET-EV）§1–§5 与本窗独立取证（不同工具通道：REA 桥 vs 零桥 capstone/E8E9 census；两份独立探针实现）**逐点对合零冲突**＝任务书四臂结论定谳维持：桶 16 泛滥＝R294 rec0 源替换把坐标量化窗当覆盖平面折叠；origin 负值绕回假设证伪；「origin 归一步骤」在覆盖域不存在（归一在角点打包域）；引擎装载期覆盖网格全零。
- 增量面（本窗登记）＝FUN_6f73cdd0/FUN_6f741ba0 写方全谱精化＋FUN_6f72ee70 装载回调体级＋disp32 直写通道＋origin 敏感性表。勘误候选三件（R297 已登记归归属窗）本窗对合维持不重复登记。

## 验证

- 零 crates 触碰（纯取证窗）；REA 八 job（ev32-a..h）零 isError 零空结果；零 War3.exe 启动/attach、零运行期探针、零视觉判读。
- 探针双跑同哈希：ev32_w3e_bucket_recompute.py assert_digest=73837383a6273a82d1efeadef84ab6ac5ee4c9a3dc52dc39200b518a6bc5d5a7；ev32_disp17c_census.py assert_digest=5e1029a44d2419b1f3e09dd79fb301dec15b15a45e65e4ecd3bdb8d10e9872e2。
- 全量未跑（多窗口令 2026-12-05；纯取证零 crates 无 cargo 门）。

## 账目

docs/evidence/e0298.md（增补二＝HEAD blob＋纯 LF 追加）＋docs/tracks/tr-battle.md（前沿行 R298 插入，HEAD blob 构造＋行级守卫）＋.zcode/plans/battle-parity-ledger.md（R298 节 HEAD blob 追加）＋evidence/{jobs/ev32-a..h 八件,raw/out-*ev32-*.json 八件,parsers/ev32_w3e_bucket_recompute.py,ev32_disp17c_census.py,summaries/ev32-w3e-bucket.txt,ev32-disp17c.txt}＋本任务记录＝构造脚本留 .local/r296/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗＝他窗在途件零触碰零卷入。

## 沿留移交（R299 起）

1. 产品修复面（OverlayFace 装载期空覆盖＋运行期写方通道）＝写码窗另派（R297 沿留同项）。
2. FUN_6f72ccc0（计数取数）／DAT_6fa581a8 六值表／FUN_6f741d10·6f741d90 上游＝按需取证。
3. ctx+0x1ac 脏区网格写方谱（R297 沿留）＋footprint 域族业务名（FUN_6f74e120 13 宿主带）。
4. Blight 域写方通道＝桶 16 业务名落位（R297 §4 候选登记维持）＋队色 per-instance＋R279 清单余项。
