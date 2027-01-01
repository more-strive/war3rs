//! 对象数据库标准库装载 + 有效定义查询（E-0229 增补十二 消费；对象数据班·刀O-W）。
//!
//! 证据：`docs/evidence/e0229.md` 增补十二——
//! - 标准库来源：七数据库标准带（主文§⑤/增补面2-A）+选择器 FUN_6f17c020
//!   `XOR EDX,EDX; MOV ECX,ESI; CALL`（事实P-2：辅库追加 FUN_6f6c5900@0x6f6c5966
//!   与 profile 装载 FUN_6f6c0670@0x6f6c073a 双站钉 .slk 支）；
//! - 覆盖序：E-0044 键值降序=查找优先序 War3Patch>War3xLocal>War3x>war3
//!   （E-0130 生效清单互证；标准 SLK+MetaData 档语料全 War3Patch 胜出）；
//! - 对象键/字段键：行=列 0 'S' 格（HDBENTRY 行哈希表）、列=行 0 'S' 格
//!   （HDBFIELD 列哈希表，主文§③）——本面以两张 HashMap 承载同一寻址语义；
//! - fourCC→字段：**MetaData 档系**（事实W-1：UnitMetaData←FUN_6f6c0460 等
//!   九装载器；schema {ID, field, slk, index, …, type}；'uhpm'→HP/UnitBalance/int
//!   语料实证；Game.dll 内 fourCC 零字面量=事实V-1 负证据）；
//! - 记录头语义：原版表={目标id, 空}／修改表={基id(+0), 新id(+4)}（事实X-1
//!   语料定谳；增补四「+4 level·variation」就 units/items 勘正）；
//! - 施加规则：在库门（FUN_6f6d5740）+键控 last-wins（FUN_6f6c5990 双相位
//!   按 +0/+4 键命中**整槽覆写**/miss 尾插——0x18 步长槽全字段来自末记录，
//!   早记录不相交字段不存活）+**原版相位先于修改相位**（FUN_6f6e5ca0
//!   相位 1/2→3/4 序；仅 item 支直证，单位族按同一规则承载=沿留注记）。
//!
//! 产品语义分界（不猜原则）：
//! - **有效定义查询=读侧组合**（标准 SLK 值+地图修改覆盖），不实现引擎内部
//!   写路径（MetaData→DB cell 写体与 ~100 行字段 getter 族未逐体=增补十二
//!   沿留）；查询可用≠单位已实例化或具备战斗行为（任务红线）。
//! - 标准值缺失格= [`FieldValue::Unset`]（引擎 FUN_6f64e810 缺失默认值块
//!   DAT_6fbb81d4/d8 族=消费面，不复制）。
//! - 辅对（w3a/w3d 等级/变体）施加语义未证：单位/物品族门=关（vt+0x14=
//!   `return 0` 引擎侧闭，事实P-1），条目携辅对=显式 [`QueryError::UnprovenAux`]。
//! - "Profile"=虚带（单位串面非 SLK 承载，事实W-1）：显式 [`QueryError::ProfileBand`]；
//!   TRIGSTR→wts 串表施加（工厂尾 FUN_6f6d7e70→FUN_6f6c94b0/FUN_6c31f0）
//!   沿留——串值查询透出原始值。
//!
//! E-0340EV 增补七消费（WSIM-W15/R269，2026-12-12；纯登记面注记零行为改动）：
//! **① FUN_6f6cbb20 ＝ Storm 列名→列描述符查找原语全形**（1121B/51 块，asm
//!   逐句；raw ev16-a 在库）——引擎按**显示名/canonical 名**找列（本面以
//!   MetaData `field` 列名直寻承载，显示名折算层不复制＝消费面）：
//! - **帧与签名**：`FUN_6f6cbb20(this=ctx, param_1=列名, param_2=组提示,
//!   param_3=子表id, param_4=out5, param_5=序号上限)` RET 0x14（5 栈参）；
//!   帧 0x1040（4×1024B 局部缓冲）；cookie 对 0x6fb6a774/FUN_6f771125。
//! - **键构造**：FUN_6f6e8110（49B）＝`sprintf(buf,0x400,"%c_%s_%d_%d",
//!   ctx!=0?'P'(0x50):'D'(0x44), param_2, param_3, …)`＝缓存键串形（%c=P/D
//!   门 this 非零）。
//! - **缓存层**：FUN_6f6de850（114B）＝`if([ctx+0x24]==-1)return 0`→
//!   `Ordinal_590(键)`哈希→`[ctx+0x1c]+8+(hash&[ctx+0x24])*0xc` 桶链走查→
//!   `node[0]==hash ∧ Ordinal_509(node[5],键,0x7fffffff)==0` 双键→返 node；
//!   命中写 out5 {+4←node+0x18 表柄, +8←node+0x20 计数, +0xc←node+0x1c 序号}。
//! - **miss 路（param_2==0 门）**：`"name"` 特判 0x6f98acf8（Ordinal_509
//!   全等）→ctx vt+0x30()；否则前缀表环 `0x6fa50e18..0x6fa50e48` 12 项 ID 类
//!   列名族 {NULL, unitID@0x6fa4df74, unitUIID@0x6fa4e214, unitBalanceID@
//!   0x6fa4e068, unitAbilID@0x6fa4e49c, unitWeapID@0x6fa4e34c, itemID@
//!   0x6fa4d56c, alias@0x6fa4daf8, alias(重复), DestructableID@0x6fa4dbe0,
//!   DoodID@0x6fa51850, upgradeid@0x6fa4da6c} 命中→ctx vt+0x2c()。
//! - **全表扫描路三体**：FUN_6f6dd650()（10B 表数）×FUN_6f6cabe0(i)（77B
//!   表柄）×FUN_6f6cb3b0(柄)（120B 表型 id）→**跳表 0x6f6cbf84[型−1] 组映射
//!   {1..5→0, 6→1, 7→4, 8→5, 9→2, 10→3, 11→6, 其余→−1}**（jt 字节钉）→
//!   组==param_2 才入列；`param_3!=0` 门 ctx vt+0x44(柄,param_2,param_3)
//!   子表过滤。
//! - **列降序环**：上限 `EDX=max(param_5, ctx vt+0x38(柄))`；逐列
//!   FUN_6f6caed0（141B）＝显示名 getter（特判 `state+4==0x6d61786c`('lxam')
//!   →Ordinal_501(buf,"Requirescount")；否则 ctx vt+0x14(列柄,0,buf,0x400)＋
//!   `state+8` 数组下标后缀 Ordinal_578/503）；显示名==param_1 才建缓存节点；
//!   FUN_6f6cae10（183B）＝canonical 名＝显示名＋维数后缀（`state+0xc` 维数、
//!   >4 钳 4、fmt 0x6f952fb0/0x6f986298）；**canonical==param_1 才出环带结果**
//!   {out+4=表柄, out+8=vt+0x34 计数, out+0xc=序号}；显示名失配即断环。
//! - **缓存节点布局**＝FUN_6f6d4d20(hash,0,0) 桶节点 {+0:hash, +0x14:
//!   Ordinal_507 键串（Storm stpl.h 0xad7/0xad8 调试串）, +0x18:表柄,
//!   +0x1c:序号, +0x20:计数}；尾建原键节点同五字段并写 out5。
//! - **callers 全表（增补六①「绑定表（仅 FUN_6f68ca80 一 caller）」记法勘正
//!   落注）＝xrefs 61 站归 7 宿主**：FUN_6f68c9f0（57B `[ctx+8]` 门）／
//!   FUN_6f68ca30（69B 动态提示孪生壳）／FUN_6f68ca80（72B 在档壳）／
//!   **FUN_6f691d60（4354B/31 块；37 站＝第二大绑定表建造体）**／
//!   **FUN_6f6944f0（2234B/9 块；19 站＝绑定总表 FUN_6f693130 毗邻后续建造
//!   体）**／FUN_6f6c4ea0（402B 组 4 升级域查名）／FUN_6f6cb680（255B）。
//!
//! E-0340EV 增补八消费（WSIM-W16/R271，2026-12-12；纯登记面注记零行为改动）：
//! **② 两绑定表列名全表转录落注**（增补四 FUN_6f693130 配方同形机械提取；
//!   raw ev17-a/f 在库；上一段 7 宿主面中两建造体的身份与列表面定谳）——
//!   绑定原语对＝`MOV EDX,<名串>; CALL 0x6f17bdf0`（getter 柄→[基+off]）＋
//!   `PUSH <名>; CALL FUN_6f6cbb20`（列解析→[基+off+4]），8 字节步进：
//! - **FUN_6f691d60 ＝ CDestructableDatabase::绑定建造体（组提示 0x2）定谳**：
//!   COL 0x6fac7424→TD '.?AVCDestructableDatabase@@'／vtable 基 0x6fa4e5c8
//!   三槽 {0x6f025cd0,0x6f021f90,FUN_6f691d60}／唯一引用 0x6fa4e5d0／毗邻串
//!   "Bogus destructable SLK data in row %d" 域面互证；**37 直线站全表**
//!   （柄→[EDI+0x10+8i]，解析→[EDI+0x14+8i]＝解析站=柄站+4）＝{+0x10
//!   DestructableID, +0x18 dir, +0x20 file, +0x28 targType, +0x30 armor,
//!   +0x38 HP, +0x40 lightweight, +0x48 fatLOS, +0x50 numVar, +0x58 maxPitch,
//!   +0x60 maxRoll, +0x68 radius, +0x70 fogRadius, +0x78 fogVis, +0x80
//!   pathTex, +0x88 pathTexDeath, +0x90 deathSnd, +0x98 shadow, +0xa0 texID,
//!   +0xa8 texFile, +0xb0 occH, +0xb8 flyH, +0xc0 walkable, +0xc8
//!   cliffHeight, +0xd0 fixedRot, +0xd8 goldRep, +0xe0 lumberRep, +0xe8
//!   buildTime, +0xf0 repairTime, +0xf8 colorR, +0x100 colorG, +0x108
//!   colorB, +0x110 version, +0x118 selectable, +0x120 selcircsize, +0x128
//!   portraitmodel, +0x130 Name}；组 0x2=Storm 型 id 9（增补七① 跳表组映射
//!   {9→2}）＝可破坏物 meta 记录绑定面定谳——DestructableID 列名与上文
//!   12 项前缀表 DestructableID@0x6fa4dbe0 同域互证。
//! - **FUN_6f6944f0 ＝ CUpgradeDatabase::绑定建造体（组提示 0x6）定谳**：
//!   COL 0x6fac7474→TD '.?AVCUpgradeDatabase@@'／vtable 基 0x6fa4e600 三槽
//!   {0x6f025cd0,0x6f021f90,FUN_6f6944f0}／唯一引用 0x6fa4e608／毗邻串
//!   "Units\UpgradeData" 域面互证；**15 直线站**（ESI 基）＝{+0x10 upgradeid,
//!   +0x18 race, +0x20 class, +0x28 flag, +0x30 maxlevel, +0x38 used,
//!   +0x40 inherit, +0x48 goldbase, +0x50 goldmod, +0x58 lumberbase,
//!   +0x60 lumbermod, +0x68 timebase, +0x70 timemod, +0x78 version→
//!   'global'(0x6fa4daf0), +0x80 global}＋**尾环 4 站**（sprintf(fmt=
//!   0x6f986290 "%s%d"，基名=0x6fa4dadc "effect"，EDI=1..4)，游标 LEA
//!   [ESI+0x98] 起步进 4＝柄→[cur-0x10]／解析→[cur]）＝effect1..effect4
//!   列＝增补四武器段 "%s%d" 环同形；组 0x6=Storm 型 id 11（组映射
//!   {11→6}）；第三邻表 COL 0x6fac751c＝InstanceGenerator<CUpgradeEffect>
//!   （vtable 基 0x6fa4e624 三槽 {0x6f68d240,0x6f68bfc0,0x6f68b180}）。
//! - 53 名串 read_bytes 全解码在档（ev17-f raw＝单源零重复转录）；名串域
//!   {0x6fa4d-0x6fa4e ID 前缀表邻域＋0x6f97/98/980 屏串域} 两域分立注记。
//!
//! E-0340EV 增补九消费（WSIM-W17/R273，2026-12-12；纯登记面注记零行为改动）：
//! **③ FUN_6f17bdf0 ＝ getter 柄构造体全形**（137B/6 块
//!   [0x6f17bdf0,0x6f17be78)；raw ev18-b 系在库；上段「绑定原语对＝
//!   `MOV EDX,<名串>; CALL 0x6f17bdf0`（getter 柄→[基+off]）」的机制面
//!   体级收账）——SEH 帧（handler 0x6f8bb251/FS:[0] 链）＋security cookie
//!   DAT_6fb6a774 异或站；thiscall（ECX=柄缓冲 this，EDX=列名串）五步＝
//!   `PUSH EDX; LEA ECX,[ESI+0x10]; CALL FUN_6f17d6b0`（**查缓存**，
//!   容器=[this+0x10]，键=EDX 列名串）→命中（EAX≠0）跳尾；未命中
//!   `PUSH -2; PUSH 0x6f96452c("HDBFIELD"); CALL FUN_6f04d150`（**intern**，
//!   E-0017 系在档原语）→`PUSH -1; PUSH ESI; MOV ECX,EAX; CALL
//!   FUN_6f17ab70`（**初始化**，(节点,this,-1)）→尾 `MOV EDX,0x6f96452c;
//!   CALL FUN_6f04f1c0`（**挂接**，(节点,"HDBFIELD")）＝getter 柄＝
//!   「查缓存→未命中 intern('HDBFIELD') 初始化→挂接」；callers 21 站含
//!   两绑定表宿主 FUN_6f691d60/6f6944f0＝上段两表「MOV EDX 名串＋CALL
//!   0x6f17bdf0」机制互证（EDX=名串即缓存键）。本面列寻址仍以 MetaData
//!   `field` 列名直寻承载，柄缓存域不复制＝消费面。证据＝
//!   `docs/evidence/e0340.md` 增补九②。
//!
//! E-0340EV 增补十消费（WSIM-W18/R275，2026-12-12；纯登记面注记零行为改动）：
//! **④ getter 柄链两体收账**（增补九②「FUN_6f17d6b0（柄缓存查）与
//!   FUN_6f17ab70（柄初始化）体级按需」收账；raw ev19-a/b 在库；上段③
//!   五步链「查缓存→未命中 intern('HDBFIELD') 初始化→挂接」的查缓存/
//!   初始化两步体级闭合）：
//! - **FUN_6f17d6b0 ＝ 柄域哈希桶缓存查体**（139B/11 块
//!   [0x6f17d6b0,0x6f17d739)，无 SEH；thiscall ECX=柄容器 this，栈参=键名
//!   串，RET 0x4）：空门 `[this+0x24]==-1→XOR EAX/RET 0x4`（mask=-1＝
//!   未初始化空标记＝初始化体 arg2=PUSH -1 位级对合）→`PUSH 键串; CALL
//!   0x6f120694`（串哈希原语，0x6f120 Storm 原语族邻域）→`EBX&[this+0x24]`
//!   桶选，桶表=[this+0x1c]，**12B 步进条目**链头=[桶表+3*桶*4+0x8]；链
//!   走查环＝`[node+0x8]==hash` ∧（`[node+0x1c]==键串` ∨ `CALL
//!   0x6f12070c(节点名,键串,0x7fffffff)==0` 串等 fallback）→返节点；next
//!   ＝+4 字节尺度；链尽返 0。callers 恰 9 站 {0x6f17bd00,0x6f17bd90,
//!   0x6f17bdf0,0x6f17be80,0x6f17c400,0x6f17c420,0x6f17d140,0x6f17d250,
//!   0x6f17d740}＝全 0x6f17 构造族内聚（零外族消费）。桶链缓存三段形
//!   （空门/哈希桶选/双键比对）与列缓存层 FUN_6f6de850（上段增补七①）
//!   同族互证；节点布局分立（列缓存 {+0 hash,+5 名} vs 柄域 {+8 hash,
//!   +0x1c 名}）＝两域对象分立不合并不复制。
//! - **FUN_6f17ab70 ＝ HDATABASE 域节点初始化体**（142B/1 块
//!   [0x6f17ab70,0x6f17abfc)，SEH handler 0x6f8baf93＋cookie 0x6fb6a774；
//!   thiscall ECX=节点，栈参 (arg1=柄容器,arg2=mask 初值)，RET 0x8）：
//!   六域清零 {+0x4,+0xc,+0x10,+0x14,+0x18,+0x1c}→`MOV [this],0x6f9644c0`
//!   （静态描述符行指针；PE 直读钉＝行 0x6f9644c0={0x6f17b6c0,0x6f17cd70,
//!   0x6f0e1cf0}＋名串 "HDATABASE"@+0xc，邻行 0x6f9644b0 同族四 dword 形）→
//!   `MOV ECX,arg1; CALL 0x6f04f1c0`（挂接原语，EDX="HDATABASE"）→
//!   `[this+0x20]=EAX`→`[this+0x24]=arg2`（EV18② 调用形 PUSH -1＝空
//!   标记）。callers 恰 7 站 {0x6f17bc80,0x6f17bd00,0x6f17bdf0,
//!   0x6f17d0c0,0x6f17d140,0x6f17d1d0,0x6f17d250}＝同族内聚。
//! - **域名池三域钉**（PE 直读）：0x6f9644cc "HDATABASE"/0x6f96452c
//!   "HDBFIELD"（EV18② intern 名 join）/0x6f964538 "HDBENTRY"＝**12B
//!   间距名池**＝getter 柄族三域名 {HDATABASE,HDBFIELD,HDBENTRY}；
//!   **初始化体按 HDATABASE 行打描述符、按域名分域挂接两段分立**＝
//!   EV18② 6f17bdf0「HDBFIELD 域节点构造」机制闭环。本面列寻址仍以
//!   MetaData `field` 列名直寻承载，柄缓存域不复制＝消费面分界维持。
//!   证据＝`docs/evidence/e0340.md` 增补十②。
//!
//! E-0340EV 增补十一消费（WSIM-W19/R280，2026-12-12；纯登记面注记零行为改动）：
//! **⑤ FUN_6f17 构造族兄弟十一站矩阵收账**（上段④「callers 恰 9 站」清单
//!   逐位对合；单源＝e0340.md 增补十一②；raw ev20-b 在库）＝EV19② 域名池
//!   三域钉机制面扩员闭：
//! - **构造包装对**：HDBENTRY FUN_6f17bc80（128B/4 块 SEH＝intern
//!   "HDBENTRY"→ctor 6f17ab70(in_ECX,in_EDX)→挂接 EDX=0x6f964538＝e0229
//!   事实 N-1 粗面精化）＋FUN_6f17d0c0（同形栈参形 ctor(in_ECX,param_1)
//!   RET 0x4）；HDBFIELD FUN_6f17d1d0（128B/4 块＝intern "HDBFIELD"→
//!   ctor(in_ECX,param_1)→挂接 0x6f96452c）＝W18④ 五步链 FUN_6f17bdf0
//!   的「无查直造」兄弟形＝**HDBFIELD 构造对补齐**。
//! - **GetOrCreate 对**：HDBENTRY FUN_6f17d140（139B＝查 6f17d6b0→miss→
//!   intern→ctor(in_ECX,-1)→挂接）＋FUN_6f17bd00（137B EDX 查键形＝
//!   e0229「GetOrCreate 双合体」精化）；HDBFIELD FUN_6f17d250（139B＝
//!   与 bdf0 同构，137↔139B SEH handler 位差）。
//! - **域查六形**：FUN_6f17bd90/be80（16B＝ECX+0x38/+0x10 域查，NEG/SBB/
//!   NEG 布尔化，名串 EDX 透传）＋FUN_6f17c400/c420（24B 同域栈参形
//!   [EBP+8] push RET 0x4）＋FUN_6f17d740（9B＝栈架保持尾跳 6f17d6b0）
//!   ＋FUN_6f17d6b0 本体（上段④）。构造族十一站 {bc80,bd00,bd90,be80,
//!   c400,c420,d0c0,d140,d1d0,d250,d740} 全闭＝与上段④ callers 恰 9 站
//!   清单差集恰 {d6b0 本体自指，bdf0 五步链〔W17 段③〕}两站＝11 站宿主
//!   全为体级已知。本面列寻址仍以 MetaData `field` 列名直寻承载、柄缓存
//!   域不复制＝消费面分界维持。证据＝`docs/evidence/e0340.md` 增补十一②。
//!
//! E-0340EV 增补二十五消费（WSIM-W31/R336，2026-12-14；纯登记面注记零行为改动）：
//! **⑦ 七记录类 DB 懒单例 getter 族定谳＋EV34③ 跳表语义收口 join**（上段增补七
//!   「跳表 `0x6f6cbf84[型−1]` 组映射 {1..5→0,6→1,7→4,8→5,9→2,10→3,11→6}」
//!   的表型语义身份自此定谳＝`FUN_6f6cdb70` 记录分派跳表 `0x6f6cdbd4[(型−1)*4]`
//!   11 项字节钉 {表型1..5→`FUN_6f706020`（**CUnitDB**，记录类 int {1,0,2,3,4}）／
//!   6→`FUN_6f704510`（**CItemDB**）／7→`FUN_6f7004d0`（**CAbilityDB**）／8→
//!   `FUN_6f700b90`（**CBuffDB**）／9→`FUN_6f702730`（**CDestructableDB**）／
//!   10→`FUN_6f702ac0`（**CDoodadDB**）／11→`FUN_6f7061b0`（**CUpgradeDB**）}；
//!   七体＝同构 133B/5 块 SEH 懒单例访问器族，钉值表落 `objdata.rs`
//!   `DB_GETTER_PINS`〔WSIM-W31 同窗交叉互锁，本档零重复转录〕；MetaDB 元数据库
//!   访问器对 {`FUN_6f7062d0`,`FUN_6f700560`}＝EV33⑨ 两命名域（DB 数据表 vs
//!   MetaDB 元数据）分立维持）＋**① 74 项 WE 字段类型名表 join**＝[0x6fa51248,
//!   0x6fa515c0) 12B×74 {+0 类型名串，+4 基类旗 0=int/1=real/2=unreal/3=string
//!   （census 0×18/1×1/2×1/3×54），+8 aux −1 仅 int/real/unreal 三原语}＝
//!   `FUN_6f6cc910` 类型名→id 线性映射器遍历域（58B，遍历尽 OR EAX,-1）；
//!   上游勘正两笔＝`FUN_6f6e6090`（EV34①「字段显示名读封装」）收窄为**字段
//!   类型名读封装**〔增补二十五⑨：vt+0x14 第二参＝串面选择码 6=类型名面〕、
//!   `FUN_6f6c62f0`（EV34②「field-id 有效门」）收窄为**类型 id→基类旗读**
//!   〔增补二十五②：机制字节不变〕＝canonical 名装配链（`FUN_6f6cae10`
//!   增补二十四④在档）上游类型面收口。证据＝`docs/evidence/e0340.md`
//!   增补二十五①②⑦⑨（R333/29033fc1）。

use std::collections::HashMap;
use std::path::Path;

use crate::mpq::{Archive, CryptTable};
use crate::objdata::{W3uFile, W3uMod, W3uValue};
use crate::slk::{parse_slk, SlkCell, SlkError};

// ---------------------------------------------------------------------------
// ① 生效链（E-0044 查找优先序；E-0130 胜出矩阵互证）
// ---------------------------------------------------------------------------

/// 生效链（查找优先序=键值降序；E-0044/E-0130）。MPQ 名匹配大小写折叠
/// （`CryptTable::hash_string` to_ascii_uppercase——`Units\UnitUI.slk` 对档内
/// 实名 `Units\unitUI.slk` 可达）。
pub const EFFECTIVE_CHAIN: [&str; 4] = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"];

/// 生效链读取器（按优先序首个命中档胜出）。
pub struct EffectChain {
    crypt: CryptTable,
    archives: Vec<(usize, String, Archive)>,
}

/// 生效读取结果（胜出档=EFFECTIVE_CHAIN 下标+字节）。
pub struct ChainHit {
    /// 胜出档下标（0=War3Patch … 3=war3）。
    pub winner: usize,
    pub bytes: Vec<u8>,
}

impl EffectChain {
    /// 打开安装根下的生效链档（缺失档跳过；全缺=错误）。
    pub fn open(install_root: &Path) -> std::io::Result<Self> {
        let crypt = CryptTable::new();
        let mut archives = Vec::new();
        for (i, name) in EFFECTIVE_CHAIN.iter().enumerate() {
            let p = install_root.join(name);
            if !p.exists() {
                continue;
            }
            let a = Archive::open(&p)
                .map_err(|e| std::io::Error::other(format!("{name} 打开失败: {e:?}")))?;
            archives.push((i, (*name).to_string(), a));
        }
        if archives.is_empty() {
            return Err(std::io::Error::other("生效链四档全缺"));
        }
        Ok(EffectChain { crypt, archives })
    }

    /// 按名读取（优先序首命中；未命中 None）。
    pub fn read_effective(&mut self, name: &[u8]) -> Option<ChainHit> {
        for (i, _, a) in self.archives.iter_mut() {
            if let Ok(bytes) = a.read_file(&self.crypt, name) {
                return Some(ChainHit { winner: *i, bytes });
            }
        }
        None
    }
}

// ---------------------------------------------------------------------------
// ② 标准带（SLK 索引化：列哈希表=HDBFIELD 承载，行哈希表=HDBENTRY 承载）
// ---------------------------------------------------------------------------

/// 标准带单元格（词法形态承载，同 [`SlkCell`]——引擎 tag 写侧未证不伪造）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedCell {
    pub value: Box<[u8]>,
    pub quoted: bool,
}

impl OwnedCell {
    /// 借用形 [`SlkCell`]（复用词法 typed 读：as_int/as_float_trunc_i32）。
    pub fn as_cell(&self) -> SlkCell<'_> {
        SlkCell {
            value: &self.value,
            quoted: self.quoted,
        }
    }
}

/// 标准带（一张 .slk 的索引化视图）。
#[derive(Debug, Clone, Default)]
pub struct StdBand {
    /// 档基名（选择器语义=基名+".slk"；E-0229 §①）。
    pub base: String,
    /// 胜出档（EFFECTIVE_CHAIN 下标，或 [`MAP_BAND_WINNER`]）。
    pub winner: usize,
    /// 列哈希表：列名→列号（行 0 'S' 格；HDBFIELD 寻址语义）。稀疏表头
    /// （UnitBalance X6 空洞等）只收在档名。
    cols: HashMap<Box<[u8]>, usize>,
    /// 行哈希表：行键→行号（列 0 'S' 格；HDBENTRY 寻址语义）。
    rows: HashMap<Box<[u8]>, usize>,
    /// 单元格矩阵 [row][col]（None=未写格）。
    cells: Vec<Vec<Option<OwnedCell>>>,
}

/// 胜出档为当前地图的嵌套 MPQ（E-0098/E-0130），不属于安装档索引。
const MAP_BAND_WINNER: usize = EFFECTIVE_CHAIN.len();

impl StdBand {
    /// 从档字节装载（解析=slk::parse_slk 状态机；索引=行 0 列名+列 0 行键）。
    pub fn load(base: &str, winner: usize, bytes: &[u8]) -> Result<Self, SlkError> {
        let doc = parse_slk(bytes)?;
        let (max_row, max_col) = doc.extent();
        let mut cols = HashMap::new();
        for c in 0..=max_col {
            if let Some(name) = doc.column_name(c) {
                cols.insert(Box::from(name), c);
            }
        }
        let mut rows = HashMap::new();
        let mut cells = vec![vec![None::<OwnedCell>; max_col + 1]; max_row + 1];
        for r in 0..=max_row {
            if let Some(key) = doc.row_key(r) {
                rows.insert(Box::from(key), r);
            }
            for c in 0..=max_col {
                if let Some(cell) = doc.cell(c, r) {
                    cells[r][c] = Some(OwnedCell {
                        value: Box::from(cell.value),
                        quoted: cell.quoted,
                    });
                }
            }
        }
        Ok(StdBand {
            base: base.to_string(),
            winner,
            cols,
            rows,
            cells,
        })
    }

    /// 行在档（行哈希表命中）。
    pub fn has_row(&self, key: &[u8]) -> bool {
        self.rows.contains_key(key)
    }

    /// 取格（行键×列名；任一未命中=None——引擎查哈希表 miss 同形）。
    pub fn cell(&self, row: &[u8], col: &[u8]) -> Option<&OwnedCell> {
        let &r = self.rows.get(row)?;
        let &c = self.cols.get(col)?;
        self.cells[r][c].as_ref()
    }

    /// 行键数/列名数（哈希表容量面）。
    pub fn dims(&self) -> (usize, usize) {
        (self.rows.len(), self.cols.len())
    }

    /// 行键迭代（装配期快照物化用——E-0281 单位模型快照消费入口；
    /// 顺序=哈希表迭代非确定，调用方须自定序）。
    pub fn row_keys(&self) -> impl Iterator<Item = &[u8]> {
        self.rows.keys().map(|k| &k[..])
    }
}

// ---------------------------------------------------------------------------
// ③ MetaData 映射表（fourCC→{field 列名, slk 目标带, index, type}）
// ---------------------------------------------------------------------------

/// MetaData 行（schema 事实W-1：{ID, field, slk, index, …, type}）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetaField {
    /// fourCC 原始码（LE u32 键）。
    pub id: u32,
    /// 目标列名（标准带列哈希表键）。
    pub field: Box<[u8]>,
    /// 目标带名（SLK 白名单 12 名域内；"Profile"=虚带）。
    pub slk: Box<[u8]>,
    /// index 列值（C atoi 词法语义；-1=非分级）。
    pub index: i32,
    /// type 列值（int/unreal/string/bool…）。
    pub typ: Box<[u8]>,
}

/// MetaData 表（UnitMetaData 267 行等；装载器锚=事实W-1 九体）。
#[derive(Debug, Clone)]
pub struct MetaTable {
    pub base: String,
    /// 胜出档（EFFECTIVE_CHAIN 下标）。
    pub winner: usize,
    by_id: HashMap<u32, MetaField>,
}

/// C `atoi` 词法语义（与 slk.rs atoi_prefix 同口径；MetaData index 列）。
fn atoi(b: &[u8]) -> i32 {
    let mut i = 0;
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
        i += 1;
    }
    let neg = matches!(b.get(i), Some(b'-'));
    if matches!(b.get(i), Some(b'-') | Some(b'+')) {
        i += 1;
    }
    let mut v: i64 = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        v = (v * 10 + (b[i] - b'0') as i64).min(i32::MAX as i64 + 1);
        i += 1;
    }
    let v = if neg { -v } else { v };
    v.clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

impl MetaTable {
    /// 从档字节装载（列名寻址 ID/field/slk/index/type；schema 列缺失=头门
    /// 失败承载——产品侧口径）。
    pub fn load(base: &str, winner: usize, bytes: &[u8]) -> Result<Self, SlkError> {
        let doc = parse_slk(bytes)?;
        let (max_row, max_col) = doc.extent();
        let col_of = |want: &[u8]| (0..=max_col).find(|&c| doc.column_name(c) == Some(want));
        let (c_id, c_field, c_slk, c_index, c_type) = match (
            col_of(b"ID"),
            col_of(b"field"),
            col_of(b"slk"),
            col_of(b"index"),
            col_of(b"type"),
        ) {
            (Some(a), Some(b), Some(c), Some(d), Some(e)) => (a, b, c, d, e),
            _ => return Err(SlkError::BadHeader),
        };
        let get = |c: usize, r: usize| -> Option<Box<[u8]>> {
            doc.cell(c, r).map(|cell| Box::from(cell.value))
        };
        let mut by_id = HashMap::new();
        for r in 1..=max_row {
            let Some(id) = get(c_id, r) else { continue };
            if id.len() != 4 {
                continue;
            }
            let Some(field) = get(c_field, r) else {
                continue;
            };
            let Some(slk) = get(c_slk, r) else {
                continue;
            };
            let index = get(c_index, r).map(|v| atoi(&v)).unwrap_or(0);
            let typ = get(c_type, r).unwrap_or_default();
            let key = u32::from_le_bytes([id[0], id[1], id[2], id[3]]);
            by_id.insert(
                key,
                MetaField {
                    id: key,
                    field,
                    slk,
                    index,
                    typ,
                },
            );
        }
        Ok(MetaTable {
            base: base.to_string(),
            winner,
            by_id,
        })
    }

    /// 按 fourCC 查映射。
    pub fn field(&self, id: u32) -> Option<&MetaField> {
        self.by_id.get(&id)
    }

    /// 行数。
    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    /// 空表判定。
    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }
}

// ---------------------------------------------------------------------------
// ④ 字段值模型（词法 typed 读=引擎 getter {S,I,F} 三型的文本翼等价）
// ---------------------------------------------------------------------------

/// 字段值（词法形态承载；Unset=未写格——引擎缺失默认值块不复制）。
#[derive(Debug, Clone, PartialEq)]
pub enum FieldValue {
    Int(i32),
    Real(f32),
    Str(Box<[u8]>),
    /// 未写格（行/列在档但格缺）。
    Unset,
}

/// 生效值（验收面：标准值→修改施加→最终值）。
#[derive(Debug, Clone, PartialEq)]
pub struct EffectiveField {
    /// 最终值（修改覆盖后；无修改=与 standard 同形）。
    pub value: FieldValue,
    /// 无修改时的标准值。
    pub standard: FieldValue,
    /// 命中的末次覆盖（None=纯标准值；FUN_6f6c5990 last-wins 口径）。
    pub applied: Option<AppliedMod>,
}

/// 命中的修改（覆盖来源）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppliedMod {
    /// 施加相位（原版表在前/修改表在后=FUN_6f6e5ca0 相位序）。
    pub table: ModTable,
    /// 修改条目 fourCC。
    pub mod_id: u32,
}

/// 修改相位。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModTable {
    /// 原版表（修改既有对象；+0 键）。
    Original,
    /// 修改表（新建对象；+4 键、基=+0）。
    Custom,
}

/// 地图对象记录引用（事实X-1：对象在 war3map.w3u 双表中的解析位；实体来源面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapRecordRef {
    /// 命中相位（修改表按 +4 键优先；否则原版表 +0 键）。
    pub table: ModTable,
    /// 基 id（修改表对象=+0 基；原版表/标准对象=自身）。
    pub base_id: [u8; 4],
    /// 命中记录在表内的下标（last-wins 胜者；施加集语义见 [`UnitObjDb::map_record`]）。
    pub record_index: usize,
}

// ---------------------------------------------------------------------------
// ⑤ 有效定义查询（读侧组合；失败/缺失路径显式）
// ---------------------------------------------------------------------------

/// 查询失败（已证失败面与沿留面分流）。
#[derive(Debug, Clone, PartialEq)]
pub enum QueryError {
    /// 对象在标准带与地图双表均不可解析（引擎口径：五槽查行 miss——UnitUI
    /// 缺=致命「not valid in game」、余=告警+默认值块；本面统一报缺失带清单）。
    UnknownObject {
        id: [u8; 4],
        missing_bands: Vec<&'static str>,
    },
    /// fourCC 不在 MetaData（引擎映射面必经 MetaData——事实V/W；未含=不可解）。
    UnknownField(u32),
    /// 目标带="Profile"（虚带：单位串面非 SLK 承载；wts/TRIGSTR 链沿留）。
    ProfileBand,
    /// 目标带未装载（库面只装 Unit 族六带）。
    BandNotLoaded(Box<[u8]>),
    /// 条目携辅对（等级/变体施加语义未证；单位/物品族门=关不应出现）。
    UnprovenAux,
}

/// 六带（键=MetaData "slk" 列值；CUnitDB profile+四辅+CItemDB 主档）。
pub const UNIT_FAMILY_BANDS: [(&'static str, &str); 6] = [
    ("UnitUI", "Units\\UnitUI"),
    ("UnitData", "Units\\UnitData"),
    ("UnitBalance", "Units\\UnitBalance"),
    ("UnitAbilities", "Units\\UnitAbilities"),
    ("UnitWeapons", "Units\\UnitWeapons"),
    ("ItemData", "Units\\ItemData"),
];

/// 查询带域（五带=CUnitDB 装载面；ItemData 独立为物品主档不入单位槽）。
pub const UNIT_QUERY_BANDS: [&str; 5] = [
    "UnitUI",
    "UnitData",
    "UnitBalance",
    "UnitAbilities",
    "UnitWeapons",
];

/// UnitMetaData 基名（装载器=FUN_6f6c0460，事实W-1）。
pub const UNIT_META_BASE: &str = "Units\\UnitMetaData";

/// 单位/物品族对象库（六标准带+UnitMetaData）。
#[derive(Debug)]
pub struct UnitObjDb {
    bands: HashMap<&'static str, StdBand>,
    meta: MetaTable,
}

pub(crate) fn id4(obj_id: &[u8]) -> [u8; 4] {
    let mut out = [0u8; 4];
    for (i, b) in obj_id.iter().take(4).enumerate() {
        out[i] = *b;
    }
    out
}

fn le4(v: u32) -> [u8; 4] {
    v.to_le_bytes()
}

pub(crate) fn map_unit_ids(map: &W3uFile) -> impl Iterator<Item = [u8; 4]> + '_ {
    // 原版表以 +0 为键，自定义表以 +4 为键（E-0229 X-1）。
    map.original
        .iter()
        .map(|r| r.obj_id.to_le_bytes())
        .chain(map.custom.iter().map(|r| r.level.to_le_bytes()))
}

/// Project a typed unit field from the effective standard band and map modifications.
pub(crate) fn project_unit_field<T>(
    db: &UnitObjDb,
    map: Option<&W3uFile>,
    band_name: &str,
    field_id: u32,
    decode: fn(&FieldValue) -> Option<T>,
) -> std::collections::BTreeMap<[u8; 4], T> {
    let mut values = std::collections::BTreeMap::new();
    if let Some(band) = db.band(band_name) {
        for key in band.row_keys() {
            if let Some(value) = db
                .standard_field(key, field_id)
                .ok()
                .as_ref()
                .and_then(decode)
            {
                values.insert(id4(key), value);
            }
        }
    }
    if let Some(map) = map {
        for id in map_unit_ids(map) {
            match db
                .effective_field(&id, field_id, map)
                .ok()
                .and_then(|field| decode(&field.value))
            {
                Some(value) => values.insert(id, value),
                None => values.remove(&id),
            };
        }
    }
    values
}

/// Effective type fields for CUnit creation and the E-0264 structure shadow branch.
#[derive(Debug, Default)]
pub(crate) struct StructureShadowTypes {
    names: std::collections::BTreeMap<[u8; 4], Box<[u8]>>,
    buildings: std::collections::BTreeSet<[u8; 4]>,
}

impl StructureShadowTypes {
    pub(crate) fn from_objdb(db: &UnitObjDb, map: Option<&W3uFile>) -> Self {
        let names = project_unit_field(
            db,
            map,
            "UnitUI",
            u32::from_le_bytes(*b"ushb"),
            |value| match value {
                FieldValue::Str(name) if !matches!(name.as_ref(), b"_" | b"-") => Some(name.clone()),
                _ => None,
            },
        );
        let buildings = project_unit_field(
            db,
            map,
            "UnitBalance",
            u32::from_le_bytes(*b"ubdg"),
            |value| matches!(value, FieldValue::Int(flag) if *flag != 0).then_some(()),
        )
        .into_keys()
        .collect();
        Self { names, buildings }
    }

    pub(crate) fn is_building(&self, id: &[u8; 4]) -> bool {
        self.buildings.contains(id)
    }

    pub(crate) fn fields(&self, id: &[u8; 4]) -> (bool, Option<&[u8]>) {
        (self.is_building(id), self.names.get(id).map(Box::as_ref))
    }

    #[cfg(feature = "render")]
    pub(crate) fn building_shadow_names(&self) -> impl Iterator<Item = &str> {
        self.buildings
            .iter()
            .filter_map(|id| self.names.get(id))
            .filter_map(|name| std::str::from_utf8(name).ok())
            .filter(|name| !name.is_empty())
    }
}

impl UnitObjDb {
    /// 从生效链装载单位/物品族（七档：六标准带+UnitMetaData）。
    pub fn load(chain: &mut EffectChain) -> std::io::Result<Self> {
        Self::load_effective(chain, None)
    }

    /// 装载单位/物品族，六标准带逐档按 **地图覆盖** 选取（SELINFO-PORTRAIT-W，
    /// 2026-12-21；`unitui_for_map` 先例〔E-0323 OPENING-A B〕推广到六带）：
    /// `map` 在档且包内有 `Units\<带>.slk` ⇒ 地图档字节整档替换（DotA 语料
    /// 实证：包自嵌全量数据档——UnitBalance 603,499B/UnitUI 759,625B，自定义
    /// 行仅地图档在档）；缺成员/缺图＝安装生效链。MetaData 恒安装生效链
    /// （地图包无 Units\UnitMetaData.slk＝真档读数）。
    pub fn load_effective(chain: &mut EffectChain, map: Option<&Path>) -> std::io::Result<Self> {
        let mut map_archive = Vec::new();
        if let Some(p) = map {
            match crate::mapload::MapArchive::open(p) {
                Ok(a) => map_archive.push(a),
                Err(e) => {
                    return Err(std::io::Error::other(format!(
                        "地图包打开失败（{}）：{e}",
                        p.display()
                    )))
                }
            }
        }
        let mut load_band = |chain: &mut EffectChain, base: &str| -> std::io::Result<StdBand> {
            let member = format!("{base}.slk");
            if let Some(arc) = map_archive.first_mut() {
                let member_bytes = member.as_bytes();
                if arc.contains(member_bytes) {
                    let bytes = arc.read(member_bytes).map_err(|e| {
                        std::io::Error::other(format!("地图 {member} 读取失败: {e}"))
                    })?;
                    return StdBand::load(base, MAP_BAND_WINNER, &bytes).map_err(|e| {
                        std::io::Error::other(format!("地图 {member} 解析失败: {e}"))
                    });
                }
            }
            let Some(hit) = chain.read_effective(member.as_bytes()) else {
                return Err(std::io::Error::other(format!("标准带缺档: {member}")));
            };
            StdBand::load(base, hit.winner, &hit.bytes)
                .map_err(|e| std::io::Error::other(format!("{member} 解析失败: {e}")))
        };
        let mut bands = HashMap::new();
        for (band_name, base) in UNIT_FAMILY_BANDS {
            bands.insert(band_name, load_band(chain, base)?);
        }
        let mut meta_name = String::from(UNIT_META_BASE);
        meta_name.push_str(".slk");
        let Some(hit) = chain.read_effective(meta_name.as_bytes()) else {
            return Err(std::io::Error::other(format!("MetaData 缺档: {meta_name}")));
        };
        let meta = MetaTable::load(UNIT_META_BASE, hit.winner, &hit.bytes)
            .map_err(|e| std::io::Error::other(format!("{meta_name} 解析失败: {e}")))?;
        Ok(UnitObjDb { bands, meta })
    }

    /// 通用字段查询（Profile 虚带=txt 串表查取；SELINFO-PORTRAIT-W 消费面）：
    /// MetaData 驱动 fourCC→（带,列,type）解析（[`Self::standard_field`] 同一
    /// 解析序），`Profile` 命中改走 `profile` txt 表——行键=对象 id 原样
    /// （DotA 自定义 id 大小写敏感＝E-0323 事实 B 表原样）、值键=MetaData
    /// `field` 列名精确匹配（objtxt 头注④ 原样承载）。TRIGSTR 原值透出
    /// （e0229 沿留维持，不换链）。
    pub fn field_with_profile(
        &self,
        obj_id: &[u8],
        fourcc: u32,
        profile: &crate::objtxt::TxtObjectTable,
    ) -> Result<FieldValue, QueryError> {
        let (band_name, col, typ) = self.resolve_field_including_profile(fourcc)?;
        if band_name == "Profile" {
            let id_str = std::str::from_utf8(obj_id)
                .map_err(|_| QueryError::UnknownObject {
                    id: id4(obj_id),
                    missing_bands: Vec::new(),
                })?
                .to_string();
            return match profile.get(&id_str, std::str::from_utf8(&col).unwrap_or("")) {
                Some(v) => Ok(FieldValue::Str(Box::from(v.as_bytes()))),
                None => Ok(FieldValue::Unset),
            };
        }
        let band = self.band_or_err(band_name)?;
        match band.cell(obj_id, &col) {
            Some(cell) => Ok(lexical_value(cell, &typ)),
            None => {
                if self.all_query_bands_missing(obj_id) {
                    Err(self.unknown_object(obj_id))
                } else {
                    Ok(FieldValue::Unset)
                }
            }
        }
    }

    /// 标准值查询（无修改面；行=对象 id、列=MetaData field）。
    pub fn standard_field(&self, obj_id: &[u8], fourcc: u32) -> Result<FieldValue, QueryError> {
        let (band_name, col, typ) = self.resolve_field(fourcc)?;
        let band = self.band_or_err(band_name)?;
        match band.cell(obj_id, &col) {
            Some(cell) => Ok(lexical_value(cell, &typ)),
            None => {
                if self.all_query_bands_missing(obj_id) {
                    Err(self.unknown_object(obj_id))
                } else {
                    Ok(FieldValue::Unset)
                }
            }
        }
    }

    /// 有效定义查询（标准值→地图修改覆盖→最终值）。
    ///
    /// `map` = 已解析对象档（w3u/w3t 形；辅对门=关族）。解析失败档由上游
    /// [`crate::objdata::parse_object_file_auto`] 结构化保留，不入本面。
    pub fn effective_field(
        &self,
        obj_id: &[u8],
        fourcc: u32,
        map: &W3uFile,
    ) -> Result<EffectiveField, QueryError> {
        let (band_name, col, typ) = self.resolve_field(fourcc)?;
        let band = self.band_or_err(band_name)?;

        // 对象解析（事实X-1 记录头 + 事实U-1 键控施加语义）：
        // - 修改表按 +4 键末记录（FUN_6f6c5990 phase1 键命中整槽覆写=last-wins）
        //   → 新对象：基=+0，mods=基的原版表**末记录** mods（继承=FUN_6f6e5ca0
        //   原版相位先于修改相位；item 支直证）+本记录 mods；
        // - 否则=标准/原版表对象：mods=原版表按 +0 键**末记录** mods（FUN_6f6c5990
        //   0x18 步长整槽替换——早记录不相交字段不存活）。
        let mut base_id = id4(obj_id);
        let mut mods: Vec<(ModTable, &W3uMod)> = Vec::new();
        if let Some(rec) = map
            .custom
            .iter()
            .rev()
            .find(|r| r.level.to_le_bytes().as_slice() == obj_id)
        {
            base_id = le4(rec.obj_id);
            if let Some(base_rec) = map.original.iter().rev().find(|r| le4(r.obj_id) == base_id) {
                mods.extend(base_rec.mods.iter().map(|m| (ModTable::Original, m)));
            }
            mods.extend(rec.mods.iter().map(|m| (ModTable::Custom, m)));
        } else if let Some(rec) = map
            .original
            .iter()
            .rev()
            .find(|r| r.obj_id.to_le_bytes().as_slice() == obj_id)
        {
            mods.extend(rec.mods.iter().map(|m| (ModTable::Original, m)));
        }

        // 在库门：基行五带全缺=对象不可解析（引擎门 FUN_6f6d5740 丢弃同形；
        // 基行在非目标带在档、目标带缺行=Unset 路径，非失败）。
        if self.all_query_bands_missing(&base_id) && self.all_query_bands_missing(obj_id) {
            return Err(self.unknown_object(obj_id));
        }

        // 标准值（行=基 id——自定义对象继承基行，标准对象=自身）。
        let standard = match band.cell(&base_id, &col) {
            Some(cell) => lexical_value(cell, &typ),
            None => FieldValue::Unset,
        };

        // 修改施加：序贯覆盖（FUN_6f6c5990 last-wins；同记录内后条目覆盖先
        // 条目=序列化序推断，沿留注记）。
        let mut value = standard.clone();
        let mut applied: Option<AppliedMod> = None;
        for (table, m) in mods {
            if m.id != fourcc {
                continue;
            }
            if m.aux.is_some() {
                return Err(QueryError::UnprovenAux);
            }
            value = match &m.value {
                W3uValue::Int(v) => FieldValue::Int(*v as i32),
                W3uValue::Real(v) | W3uValue::Unreal(v) => FieldValue::Real(*v),
                W3uValue::Str(s) => FieldValue::Str(Box::from(s.as_bytes())),
            };
            applied = Some(AppliedMod {
                table,
                mod_id: m.id,
            });
        }
        Ok(EffectiveField {
            value,
            standard,
            applied,
        })
    }

    /// MetaData 解析（fourCC→带名+列名+type；Profile 虚带原样返回，分流由
    /// 调用方承载——[`Self::field_with_profile`] 走 txt 表、SLK 查询族经
    /// [`Self::resolve_field`] 报 [`QueryError::ProfileBand`]）。
    fn resolve_field_including_profile(
        &self,
        fourcc: u32,
    ) -> Result<(&'static str, Box<[u8]>, Box<[u8]>), QueryError> {
        let f = self
            .meta
            .field(fourcc)
            .ok_or(QueryError::UnknownField(fourcc))?;
        if f.slk.as_ref() == b"Profile" {
            return Ok(("Profile", f.field.clone(), f.typ.clone()));
        }
        let band_name = UNIT_FAMILY_BANDS
            .iter()
            .find(|(name, _)| name.as_bytes() == f.slk.as_ref())
            .map(|(name, _)| *name)
            .ok_or_else(|| QueryError::BandNotLoaded(Box::from(f.slk.as_ref())))?;
        Ok((band_name, f.field.clone(), f.typ.clone()))
    }

    /// MetaData 解析（fourCC→带名+列名+type；Profile 虚带/未知 fourCC 分流）。
    fn resolve_field(
        &self,
        fourcc: u32,
    ) -> Result<(&'static str, Box<[u8]>, Box<[u8]>), QueryError> {
        let (band, col, typ) = self.resolve_field_including_profile(fourcc)?;
        if band == "Profile" {
            return Err(QueryError::ProfileBand);
        }
        Ok((band, col, typ))
    }

    /// 对象在地图双表中的解析位（事实X-1 语义；[`Self::effective_field`] 同一
    /// 解析序的产品面——消费方=实体模型来源门，2026-11-14 世界实体刀）。
    ///
    /// - 修改表按 +4 键（units 族=新对象 id）：命中=**末记录**（FUN_6f6c5990
    ///   phase1 键命中整槽覆写=last-wins），`base_id`=+0 基；
    /// - 否则原版表按 +0 键：命中=**末记录**（FUN_6f6c5990 0x18 步长整槽替换
    ///   ——施加集=末记录 mods，早记录不相交字段不存活），`base_id`=自身；
    /// - `None`=对象无地图记录（纯标准库对象——实体面据此拒绝实例化）。
    pub fn map_record(&self, obj_id: &[u8], map: &W3uFile) -> Option<MapRecordRef> {
        if let Some((idx, rec)) = map
            .custom
            .iter()
            .enumerate()
            .rev()
            .find(|(_, r)| r.level.to_le_bytes().as_slice() == obj_id)
        {
            return Some(MapRecordRef {
                table: ModTable::Custom,
                base_id: le4(rec.obj_id),
                record_index: idx,
            });
        }
        map.original
            .iter()
            .enumerate()
            .filter(|(_, r)| r.obj_id.to_le_bytes().as_slice() == obj_id)
            .map(|(idx, r)| MapRecordRef {
                table: ModTable::Original,
                base_id: le4(r.obj_id),
                record_index: idx,
            })
            .last()
    }

    /// 在库门（[`Self::effective_field`] 门序的独立暴露：基/自身五带全缺=
    /// [`QueryError::UnknownObject`]；消费方=实体模型定义门）。
    pub fn library_gate(&self, obj_id: &[u8], map: &W3uFile) -> Result<(), QueryError> {
        let base = self
            .map_record(obj_id, map)
            .map(|r| r.base_id)
            .unwrap_or_else(|| id4(obj_id));
        if self.all_query_bands_missing(&base) && self.all_query_bands_missing(obj_id) {
            Err(self.unknown_object(obj_id))
        } else {
            Ok(())
        }
    }

    fn band_or_err(&self, name: &str) -> Result<&StdBand, QueryError> {
        self.bands
            .get(name)
            .ok_or_else(|| QueryError::BandNotLoaded(Box::from(name.as_bytes())))
    }

    /// UnitUI 带只读视图（引擎字段 e0="file"/e1="fileVerFlags"——E-0281
    /// 单位模型源消费入口；2026-11-18 世界场景渲染纵深窗刀2）。
    pub fn unitui_band(&self) -> Option<&StdBand> {
        self.bands.get("UnitUI")
    }

    /// 解析当前地图覆盖的 UnitUI，缺成员时使用安装档（E-0323 OPENING-A B）。
    pub fn unitui_for_map(
        &self,
        map: &Path,
    ) -> std::io::Result<Option<std::borrow::Cow<'_, StdBand>>> {
        let mut archive = crate::mapload::MapArchive::open(map)?;
        const MEMBER: &[u8] = b"Units\\UnitUI.slk";
        if !archive.contains(MEMBER) {
            return Ok(self.unitui_band().map(std::borrow::Cow::Borrowed));
        }
        let bytes = archive.read(MEMBER)?;
        StdBand::load(r"Units\UnitUI", MAP_BAND_WINNER, &bytes)
            .map(|band| Some(std::borrow::Cow::Owned(band)))
            .map_err(|e| std::io::Error::other(format!("map Units\\UnitUI.slk: {e}")))
    }

    /// 五带全缺判定（FUN_6f64e810 查行族 miss 口径的带级镜像）。
    fn all_query_bands_missing(&self, obj_id: &[u8]) -> bool {
        UNIT_QUERY_BANDS
            .iter()
            .all(|name| !self.bands[*name].has_row(obj_id))
    }

    fn unknown_object(&self, obj_id: &[u8]) -> QueryError {
        let missing_bands = UNIT_QUERY_BANDS
            .iter()
            .filter(|name| !self.bands[**name].has_row(obj_id))
            .copied()
            .collect();
        QueryError::UnknownObject {
            id: id4(obj_id),
            missing_bands,
        }
    }

    /// 带访问（测试/审计面）。
    pub fn band(&self, name: &str) -> Option<&StdBand> {
        self.bands.get(name)
    }

    /// MetaData 访问。
    pub fn meta(&self) -> &MetaTable {
        &self.meta
    }
}

/// 词法 typed 读（MetaData type 列驱动；int/bool→Int、real/unreal→Real、
/// string→Str；未知 type=Str 承载不猜）。crate 内共享单源——能力域对象库
/// （`objability`）同一 machinery 消费（2026-12-22 通用命令卡刀）。
pub(crate) fn lexical_value(cell: &OwnedCell, meta_type: &[u8]) -> FieldValue {
    match meta_type {
        b"int" | b"bool" => FieldValue::Int(cell.as_cell().as_int()),
        b"real" | b"unreal" => FieldValue::Real(lexical_f32(&cell.value)),
        _ => FieldValue::Str(cell.value.clone()),
    }
}

/// f32 词法解析（SlkCell::as_float_trunc_i32 的非截断形——标准值原值面）。
fn lexical_f32(b: &[u8]) -> f32 {
    std::str::from_utf8(b)
        .ok()
        .and_then(|s| s.trim_start().parse::<f32>().ok())
        .unwrap_or(0.0)
}
