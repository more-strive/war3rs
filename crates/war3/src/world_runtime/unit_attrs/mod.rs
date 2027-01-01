//! E-0318 单位状态与属性 native 族（140 名）世界运行态契约与聚合根。
//!
//! 严格按 `docs/evidence/e0318.md`（U1–U8、勘正 K-1..K-4、未决①..⑩）与
//! `evidence/summaries/e0318-unit-{static,uemu}.txt` 落码：
//! - `UNIT_ATTRS_NATIVES` 钉死 140 名有序表与入口 VA（sha1 对齐静态探针）；
//! - `UnitAttrState` 持有 CUnit 扩展字段面、型别数据面、商店/单位池、事件泵与边界事件流；
//! - `UnitKernelRecorder` 供 T01–T27 真字节向量逐调用序对拍。
//!
//! E-0340EV2 增补二消费（WSIM-W10，2026-12-12；纯注记/登记面零行为改动）：
//! ① CUnit+0x248 ＝ **单位分类位和**（12 词位表 `0x6fb69e98`，
//!   [`predicates::CLASS_WORD_BIT_TABLE_6FB69E98`]；记录侧 FUN_6f666c10 位 OR→
//!   record+0x1c8＝record[0x72]，morph/初始化器经 FUN_6f65aea0 struct+0x5c 拷贝）；
//!   CUnit+0x24c ＝ **targType&0x1e**（[`predicates::TARGTYPE_LOAD_MASK_0X1E`]；
//!   记录侧 record+0x1b4＝record[0x6d]，morph 经 FUN_6f67c110 条件 setter）。
//!   Balance 记录 +0x380 复合型别词串五 token 槽 {c1 armor→rec+0x24c,
//!   c2 artillery→+0x254, c3 melee→+0x248, c4 ranged→+0x250, c5 caster→+0x258}
//!   ＝记录侧（W1'：不并入 CUnit 建模，消费方沿留）。join＝E-0309
//!   `[unit+0x248]&0x200` ward 店拒／E-0257 fact E bit3·5·7。
//! ② FUN_6f653220 ＝ CUnit 类型替换（morph/Chaos）实现体定谳（[`morph_chain_va`]）。
//! ④ A1/A2 宿主翻正（[`unit_lifecycle_va`]）——位串生产链＝出生零 init（ctor）→
//!   记录拷贝（morph/初始化器）→存档读回（存档流）；A2「强候选 13 站」收窄为
//!   正证据域 {ctor 2＋存档流 2＋morph 1}。证据＝`docs/evidence/e0340.md` 增补二
//!   ＋`evidence/summaries/e0340ev2-attack-domain-close-static.txt`（sha256
//!   64cbb5bf…34f97）。
//!
//! E-0340EV3 增补三消费（WSIM-W11，2026-12-12；纯注记/登记面零行为改动）：
//! ① 分隔串两串分立勘误（12 词位/targType/blighted 遍＝`0x6fa4ad60" ,-\t"`；
//!   五槽/abilList 遍＝`0x6f9b7c08" ,-_\t"` 含下划线——增补二①「分隔符
//!   0x6fa4ad60」对五槽遍不成立；e0340.md 勘误注记一）。
//! ② 五槽读方普查（记录五 token 槽 +0x248..+0x258）：读形 `8b ?? 48/4c/50/54/58
//!   02 00 00` 524 唯一站全 TRUE_READ＋221 宿主（同偏移跨对象域沿守——不把
//!   502 站宿主直当五槽消费者，W5 契约面）；fourCC 五值 .text 零命中＝无立即数
//!   比较消费者；五 getter 族 {FUN_6f6760d0(+0x250)/FUN_6f652b80(+0x258)/
//!   FUN_6f64cae0(+0x24c)/FUN_6f64cb40(+0x254)/FUN_6f6716b0(+0x248)}＝哈希查表
//!   形＋FUN_6f667900 复合门（`([+0x254]&[+0x250])==0xffffffff→0`）＝五槽
//!   消费面定谳。
//! ③ getter 族 68 体定性＝objdb 哈希查表包装体族（FUN_6f17a710 键哈希→
//!   `DAT_6fbec48c+(DAT_6fbec494&hash)*0xc` 桶走查→node[0]==hash∧node[5]==id
//!   双键；62 哈希形＋6 非查表；25 体 node 偏移映射 node[N]=record+4N——
//!   morph struct 填充 +0x184←FUN_6f680d40(node+0x21C)/+0x188←FUN_6f6786e0
//!   (node+0x220)）。
//! ④ morph 链精名沿留维持：CUnit+0x2f8/0x2fc＝morph 步⑦ selection/动画域
//!   回调对（UCOMISS 相等门→FUN_6f64c6a0〔0.15/1.0 阈值臂〕/不等臂
//!   FUN_6f64c780〔0.01/1.0＋二次比较臂〕经 FUN_6f18edb0 包装）；源链
//!   node+0x21C/+0x220→struct+0x184/+0x188→写站 0x6f65351d/0x6f65352a；
//!   unitUI 侧业务列名 resolver 深链未决＝沿留。证据＝`docs/evidence/e0340.md`
//!   增补三＋勘误注记一＋消费注记二＋
//!   `evidence/summaries/e0340ev3-attack-domain-leftovers-static.txt`（sha256
//!   5d1aed59…ccbb）＋`e0340ev3-slk-column-join.txt`（sha256 c93c1489…961f）。
//!
//! E-0340EV 增补四消费（WSIM-W12/R257，2026-12-12；纯注记/登记面零行为改动）：
//! ⑤ 绑定总表 FUN_6f693130 全形定谳（asm raw n 1451 行；bsev13 系 raw d/n）：
//!   CALL FUN_6f689500 站数=161（134 规则对＋武器段循环 27；首绑定反转形
//!   +0x38=unitID）；绑定原语 FUN_6f689500(row,cell,name)＝cell+0 名串
//!   FUN_6f17bdf0/cell+4 列键（ctx=FUN_6f68ec90）；单例=CUnitCustomData
//!   （ctor FUN_6f682ae0，PDB "…/unit/../Data.h":0x74）；resolver 链
//!   FUN_6f68ec90→FUN_6f6995b0→父行递归→tagged 缺省（FUN_6f17c1a0/
//!   FUN_6f17bf30）。定谳列名机械提取 134 对（九钉＋）：+0x38 unitID/+0x44
//!   race/+0x98 formation/+0xd4 targType/+0x1ac type/+0x1b8 goldcost/
//!   +0x374 Primary/+0x380 upgrades/+0x3d4 preventPlace/+0x3e0 requirePlace/
//!   +0x3f8 collision/+0x47c walk/+0x488 run/+0x494 armor/+0x8cc unitAbilID/
//!   +0x8e4 abilList。
//! **勘误升格（①②旧记法对齐）**：+0x380＝**'upgrades' 列**（非「复合型别
//!   词串」——列名串定谳）；'type'=+0x1ac（12 词位遍输入）；**+0x1AC/+0x380
//!   非同列值双拷**（同一行引用两不同列）；五 token 槽 switch 站序 {1→rec
//!   +0x24c/2→+0x254/3→+0x248/4→+0x250/5→+0x258}＝五槽循环直证维持（装载体
//!   FUN_6f64e810 五槽输入列定谳＝'upgrades' 列值）。增补三⑤⑥闭账＝两
//!   float 列名 **walk/run**（④「unitUI 侧业务列名 resolver 深链未决」收窄）、
//!   两 Balance 列 **preventPlace/requirePlace**。morph flagword 位表
//!   （FUN_6f652c80 体级；沿留③ 位语义收账）：0x1 型A/0x2 型B/0x20 子旗透传/
//!   0x40 跳过型态迁移/0x100 计食物占用/0x400 计食物使用/0x1000 跳过食物
//!   记账；morph 两大体逐句（FUN_6f653220 全形/FUN_6f652c80 食物链余项）
//!   沿留 R257。沿留⑤ FUN_6f667900 结构闭＝`[+0x254]&[+0x250]==0xffffffff→0`
//!   else 尾调 FUN_6f044150（业务名维持未证）。证据＝`docs/evidence/e0340.md`
//!   增补四＋`evidence/summaries/bsev13-20261212.txt`（sha256 ff24f7b4…614ed）。
//!
//! E-0340EV 增补七消费（WSIM-W15/R269，2026-12-12；纯登记面注记零行为改动）：
//! ⑥ **五槽 502 站 vtable 进入层全批**（增补三②「221 宿主不直当五槽消费者」
//!   契约面的类承载层收账；详单源＝e0340.md 增补七②＋[`predicates::
//!   CUNIT_VTABLE_BASE_6FA4A704`] 注）：221 宿主 xrefs 分型 {纯 vtable 进入
//!   34／纯直调 181／空引用 6}；64 槽址窗回走＝59 窗内归基＋5 槽（0x6f95bc??
//!   带）兄弟表槽偏移一致反推基 0x6f95bcbc；28 基 COL/TD 全链（基−4→COL 指针
//!   →COL 体 {sig=0,offset,cdOffset,pTD,pCHD}→TD+8 名；27 主表 offset=0＋
//!   CPeonBar 0x6f992cd4 次表 offset=0x124）。34 宿主/84 站类名全批：五输入框
//!   类共享虚方法族（CEditBox/CGlueEditBoxWar3/CSlashChatBox/
//!   CBattleNetChatEditBox/CChatEditBox 五表同宿主同槽 {0x6f0afbe0@+0x2c/
//!   0x6f0afac0@+0x3c/0x6f0af490@+0x60/0x6f0afc90@+0xf0/0x6f0b0a70@+0x108}）
//!   ＝+0x248..258 读属输入框族对象域；CUnit 主表 0x6fa4a704 新钉（+0x114=
//!   FUN_6f6693e0＝E-0257 fact E 维持+表基坐实/+0x120=FUN_6f67dc40 新钉）；
//!   CBuffItemIllusion +0x364=FUN_6f61fbe0；CAbilityNightElfBuild +0x340/0x348
//!   =FUN_6f526a70/6f526530（增补六③ morph 复位臂对的类承载面收窄＝
//!   NightElfBuild 表）；CAbilityAttack +0x38/0x3c/0x300=FUN_6f47e630/
//!   6f47c130/6f478ce0；CAbilityBunker+CEffectRainOfFire 共享 +0x38=
//!   FUN_6f4cd3a0；CCompAI +0x60=FUN_6f6bd110（E-0257 增补七发射编排虚槽承载
//!   面＝AI 侧可经 CCompAI vt+0x60 进入）；CCameraWar3/CGameUI/CWorldFrameWar3/
//!   CChatEditBox/CPeonBar/CMainMenu 等 UI/屏类各槽在档（增补七② 28 类名表）。
//!   6 空引用死码候选 {0x6f1e7810,0x6f0ae110,0x6f6c3440,0x6f6c4d60,0x6f0b02e0,
//!   0x6f355730}＝xrefs+imm32 双扫全零（e0340 孤儿判读同形）。181 直调宿主
//!   类/域注记＝沿留（band+callers 层逐宿主）。
//! ⑦ **FUN_6f57dac0 slot195 五 cargo 族定谳**（增补六②余量收账）：xrefs 恰
//!   5 槽 {0x6f9b588c,0x6f9c77b8,0x6f9f81ac,0x6fa1bdd0,0x6fa4117c}＝
//!   CAbilityCargoHold(0x6f9b5580)/CAbilityBunker(0x6f9c74ac)/
//!   CAbilityEntangleCargo(0x6f9f7ea0)/CAbilityDevourCargo(0x6fa1bac4)/
//!   CAbilityMeatCargo(0x6fa40e70) 五主表各 +0x30C(slot195)＝**cargo 系能力
//!   共享虚槽**（R261② 两已知类名维持＋三新类补全）；Entangle 表尾邻接名串块
//!   （0x6f9f81dc）三通道互证 {CAbilityEntangle, CAbilityEntangledGoldMine,
//!   CAbilityEntangleCargo, CAbilityEntangle::RegisterButtons,
//!   CAbilityEntangle::SetTooltip}＋邻接模板机制表 InstanceGenerator<CBuffHeal>/
//!   InstanceGenerator<CAbilityMeatDrop>/TInstanceAllocator<CAbilityFireBolt>；
//!   CAbilityAttack 表 +0x30C=FUN_6f478ce0（非 FUN_6f57dac0＝负对照）。五槽
//!   getter 消费域闭＝7 宿主全具名（增补三③五体＋R261②④＋本窗③ cargo 族）
//!   ＝{CInfoPanelUnitDetail/CInfoPanelIconArmor/CInfoPanelIconDamage（vt
//!   slot27 HUD 面板）+CBuffAura 系三族+CAbility 系 morph 复位臂+五 cargo 族
//!   slot195}。
//!
//! E-0340EV 增补八消费（WSIM-W16/R271，2026-12-12；纯登记面注记零行为改动）：
//! ⑧ **直调 181 宿主域归属归类落注**（增补八①＝band+callers 层零桥复演；
//!   增补七⑥「181 直调宿主类/域注记＝沿留」收账）：**48 带 census 钉值**＝
//!   {0x6f0a:7,0x6f0b:8,0x6f10:18,0x6f12:1,0x6f1c:1,0x6f22:1,0x6f23:1,
//!   0x6f24:5,0x6f25:1,0x6f27:3,0x6f28:4,0x6f29:10,0x6f2a:2,0x6f2b:2,
//!   0x6f2c:8,0x6f2d:6,0x6f2e:6,0x6f2f:2,0x6f31:1,0x6f32:2,0x6f34:7,
//!   0x6f35:13,0x6f36:2,0x6f37:6,0x6f39:2,0x6f3a:7,0x6f3b:1,0x6f3d:1,
//!   0x6f40:1,0x6f47:5,0x6f48:2,0x6f5e:3,0x6f60:1,0x6f64:2,0x6f65:4,
//!   0x6f66:2,0x6f67:5,0x6f68:1,0x6f69:1,0x6f6c:1,0x6f6d:2,0x6f71:1,
//!   0x6f73:1,0x6f80:15,0x6f85:2,0x6f86:1,0x6f89:2,0x6f8a:1}；**15 族域
//!   归类**＝{UI 帧带 15（0x6f0a/0b）｜世界运行·布点/格域/行走 19
//!   （0x6f10/12）｜供给单例 1（0x6f1c）｜玩家/食物/世界实体 25
//!   （0x6f22-29）｜能力/世界 UI 26（0x6f2a-2f）｜存档/选区 3（0x6f31/32）｜
//!   屏/世界帧 28（0x6f34-37）｜队列/生产 11（0x6f39-3d）｜快表/事件锚 1
//!   （0x6f40）｜attack/ability 7（0x6f47/48）｜float 门 3（0x6f5e）｜
//!   morph/economy/objdb 16（0x6f60-69）｜resolver 底层 3（0x6f6c/6d）｜
//!   邻带 2（0x6f71/73）｜高带 glue/运行层 21（0x6f80-8a）}；**callers 层
//!   大宿主入引用站数九钉**＝{FUN_6f34da20=60（0x6f34 屏带内聚＋世界运行带
//!   主消费 10:35）/FUN_6f807cf0=32（高带内聚 80:32）/FUN_6f65a140=31
//!   （morph 记录装载族跨 {20:1,30:1,40:7,50:16,60:6}）/FUN_6f356ac0=28
//!   （屏带内聚）/FUN_6f107730=23（**跨域服务** caller 1MB 带跨度 6
//!   {00,10,30,40,60,80}）/FUN_6f363020=21（屏带内聚）/FUN_6f23dac0=15
//!   （食物占用格跨 {10,40,50,60}）/FUN_6f667900=5（复合门）/FUN_6f652c80=3
//!   （morph 供给调整）}；形态注记＝内聚宿主（caller 单带）vs 跨域服务宿主
//!   （caller 带≥3）两族分立，五槽读方域面＝屏/世界帧与玩家/食物带为主
//!   消费域；逐宿主名面＝R270 沿留移交原样（band+callers 层已闭）。
//! ⑨ **CUnit 主表 0x6fa4a704 全槽普查**（增补八④）：COL 0x6fac2c58（pTD
//!   0x6fbadc1c/pCHD 0x6fac2c6c）＝**表 118 槽/472B [0x6fa4a704,0x6fa4a8dc)**，
//!   extent 由邻表 COL ptr 0x6fac2f2c@0x6fa4a8dc 机械钉死＝邻表
//!   InstanceGenerator<CDetectedData>（TD '.?AV?$InstanceGenerator@
//!   VCDetectedData@@@@'）；**CHD numBases=8 继承梯全名** {CUnit←CSelectable
//!   ←CWidget←CWar3Image←CAgentWar3←CAgent←CObserver←TRefCnt}（BCD pTD 逐名
//!   在档）；118 槽全 resolve_containing_procedure 零未决（ev17-e1 raw）；
//!   钉值维持 +0x114=FUN_6f6693e0（E-0257 fact E）/+0x120=FUN_6f67dc40；
//!   **CUnit+0x364 槽不存在负证**＝0x6fa4aa68 实落字符串区（"adius"+3NUL）；
//!   逐槽业务名批注＝沿留（R270 移交，resolve 名面在档）。
//! ⑩ **CBuffItemIllusion 非 CUnit 派生定谳**（增补八⑦；EV16「+0x364 共享
//!   实现面」假设勘正）：BII COL 0x6fac0134（pTD '.?AVCBuffItemIllusion@@'）
//!   主表 218 槽 [+0x0,+0x368)，+0x364=FUN_6f61fbe0 维持＝**BII 独有槽**
//!   （非双表共享位；BII 100 独有尾槽 [+0x1dc,+0x364]）；**CHD numBases=12
//!   梯** {CBuffItemIllusion←CBuffMirrorImage←CBuffTimedLife←
//!   CBuffProgressBar←CBuff←CBonusBase←CAbility←CUnitRefList←CAgentWar3←
//!   CAgent←CObserver←TRefCnt}＝**非 CUnit 派生（兄弟类）**：尾 4 基
//!   {CAgentWar3,CAgent,CObserver,TRefCnt} BCD 地址恒等 {0x6fa6b0dc,
//!   0x6fa6b008,0x6fa6b024,0x6fa6afb8} 双梯逐字节一致＝兄弟共享；共享头
//!   118 槽同实现恰 14（偏移集 {0,8,0x10,0x14,0x18,0x2c,0x30,0x50,0x54,
//!   0x60,0x68,0x6c,0x70,0x74}＝0x6f02-05 原语带共享族）＝「共享实现面」
//!   改记＝**14 原语槽共享＋104 槽各自实现**；BII 218 槽全 resolve 零未决
//!   （ev17-e2 raw）。
//! ⑪ **FUN_6f044150 语境精名定谳**（增补八⑦；增补四⑦「业务名维持未证」
//!   收窄；在库 join wsimev14-b 零新取证）＝**记录解析 0x20 空门 +0x54
//!   缺省取值体**（27B/4 块：`EDX=[ECX+4];ECX=[ECX];CALL FUN_6f037350`
//!   （记录解析核）→`TEST EAX/EAX; JZ→0`→`CMP [EAX+0x20],0; JNZ→0`（空门）
//!   →`MOV EAX,[EAX+0x54]; RET`）＝解析-空门-取值缺省访问器；callers 1034
//!   全带；FUN_6f62e960 语境 join 在库（见 [`morph_chain_va::
//!   MORPH_LARGE_BODY_6F62E960`] 档注）。
//!
//! E-0340EV 增补九消费（WSIM-W17/R273，2026-12-12；纯登记面注记零行为改动）：
//! ⑫ **CUnit 主表邻接面两邻表全槽普查**（增补八⑨ extent 钉死的邻区展开；
//!   单源＝e0340.md 增补九③）：IG\<CDetectedData\> COL 0x6fac2f2c vtable 基
//!   0x6fa4a8e0 三槽 {FUN_6f662f20,6f65b5f0,6f655f90}＋CDetectedData 本体表
//!   COL 0x6fac2ed4（pTD '.?AVCDetectedData@@'@0x6fbadc30）vtable 基
//!   0x6fa4a8f0 **30 槽 [0x6fa4a8f0,0x6fa4a968)**；IG\<CUpgradeEffect\> COL
//!   0x6fac751c（pTD '.?AV?$InstanceGenerator@VCUpgradeEffect@@@@' 新钉）
//!   vtable 基 0x6fa4e624 三槽 {FUN_6f68d240,6f68bfc0,6f68b180}＋
//!   CUpgradeEffect 本体表 COL 0x6fac74c4（pTD '.?AVCUpgradeEffect@@'）
//!   vtable 基 0x6fa4e634 **32 槽 [0x6fa4e634,0x6fa4e6b4)**＝68 槽去重 48
//!   地址全 resolve 零未决；**IG 3 槽表与本体表以 COL 指针作头（基-4）交替
//!   邻接布局**定谳（CUnit extent 尾 0x6fa4a8dc 起：IG\<Detected\>3＋本体 30＋
//!   IG\<SharedVision\>3＋本体 30＋IG\<UnitRefList\>3＋字符串区空隙＋
//!   TSHashTable 4＋TAllocatorHashTable 4）；同区五表 TD join 面
//!   {IG\<CSharedVisionData\>/CSharedVisionData/IG\<CUnitRefList\>/
//!   TSHashTable\<UnitDataNode,HASHKEY_4CC\>/TAllocatorHashTable\<...,256\>}
//!   登记不展开＝本体表槽普查归消费窗按需。
//! ⑬ **五槽直调 181 宿主逐宿主体级选批＝四零覆盖宿主全闭**（增补八⑧
//!   「逐宿主名面沿留」选批首铺；单源＝e0340.md 增补九④；余 177 宿主沿留
//!   按带铺）：FUN_6f60d860（0x6f60 带，694B/39 块）＝经济/采集域直调宿主
//!   （FUN_6f61e5a0 门→CGameState[0x6fbe4238]+0x28 word 对比〔A1-EV 增补七
//!   互证〕→等臂 0x49 键直发 6f3589e0／异臂四参 6f61be20(1,0,1,1)〔与
//!   E-0278 blighted 支同族〕→FUN_6f46f440 能力定位）；FUN_6f6c0b50
//!   （0x6f6c resolver 带，362B/1 块）＝记录快照 0x64+ 域拷贝原语（MOVDQU
//!   批拷零分支）；FUN_6f6d82c0（0x6f6d，1603B/60 块）＝对象库记录 0x25c
//!   步长批量处理大宿主；FUN_6f6df3d0（0x6f6d，141B/12 块）＝记录 0x25c
//!   结构双串域（+0x250/+0xb0）析构释放体（Storm 释放 thunk 0x6f1205ce；
//!   两串锚 0x6fbb2d08/0x6fbb2ce4 新钉）。0x6f60-6d 带＝morph-economy-objdb
//!   族域承载（与增补八⑧ 15 族归类同域对合）。
//! ⑭ **CUnit 118 槽 resolve 名面转录对齐**（增补八⑨「逐槽业务名批注＝沿留」
//!   的 resolve 名面交付层收账；单源＝ev17-e1 raw×ev17-c 槽表 join＝118/118
//!   全 resolve 名面落档 e0340.md 增补九⑤＋摘要 §S6）：钉值维持 +0x114=
//!   FUN_6f6693e0/+0x120=FUN_6f67dc40；首槽 +0x0=FUN_6f0218c0 与
//!   CDetectedData 本体/BII 共享头同实现＝0x6f02-05 原语带共享族三表复证；
//!   逐槽业务名批注仍归消费窗按需（resolve 名面已落档）。
//!
//! E-0340EV 增补十消费（WSIM-W18/R275，2026-12-12；纯登记面注记零行为改动）：
//! ⑮ **同区五表本体表槽普查展开**（⑫「同区五表 TD join 面登记不展开＝
//!   本体表槽普查归消费窗按需」收账＝增补八③「登记不展开」面展开；单源＝
//!   e0340.md 增补十③；PE 直读＋REA read_bytes 双通道零分歧；raw ev19-c/d
//!   在库）：IG<SharedVisionData> COL 0x6fac302c（COL 指针站 0x6fa4a968）
//!   vtable 基 0x6fa4a96c **3 槽** {0x6f663330,0x6f65b770,0x6f656090}；
//!   CSharedVisionData COL 0x6fac2fd4（pTD 0x6fbadc4c）vtable 基 0x6fa4a97c
//!   **30 槽 [0x6fa4a97c,0x6fa4a9f4)**＝**CSVD 槽数勘正 41→30**（类名串池
//!   "CUnit\0CDetectedData\0CSharedVisionData\0" [0x6fa4a9f4,0x6fa4aa20)
//!   11 dword 误计；REA 124B 读第 31 dword=0x696e5543（'CUni' 串首）双通道
//!   钉）；IG<CUnitRefList> COL 0x6fac30d4（站 0x6fa4aa20）vtable 基
//!   0x6fa4aa24 **3 槽** {0x6f664210,0x6f65bdd0,0x6f6564d0}＝其后
//!   0x6fa4aa30 直接类名串池（"CUnitRefList/ForgeDataTrack/RevealRadius/…"
//!   ＝增补八④ +0x364 槽负证引用区 join）——**表间边界可为类名串池非
//!   COL 站**（⑫「IG/T 对邻接布局 COL 指针作头基-4 交替」邻表对内成立、
//!   跨表串池间隙失效＝extent 机械钉逐 dword 判 text/串读法精化）；
//!   TSHashTable<UnitDataNode> COL 0x6fac32c4（站 0x6fa4ae20）vtable 基
//!   0x6fa4ae24 **4 槽** {0x6f66dcc0,0x6f66ddc0,0x6f649a50,0x6f65c230}；
//!   TAllocatorHashTable<UnitDataNode,256> COL 0x6fac330c（站 0x6fa4ae34）
//!   vtable 基 0x6fa4ae38 **4 槽** {0x6f66dca0,0x6f66dce0,0x6f649950,
//!   0x6f65c230}（尾槽与 TSHashTable 共用）＝**45 槽（3+30+3+4+4）全
//!   text，43 唯一地址 resolve 43/43 零未决零 thunk**；观察＝CSVD 30 槽
//!   含 BII/CUnit 共享 14 原语槽全族＋0x6f02 带延展六枚 {0x6f021bb0,
//!   0x6f021790,0x6f021bc0,0x6f021cf0,0x6f021b30,0x6f0219d0}＝共享族三表
//!   复证扩员；两 IG 三槽 {IG<SVD>,IG<CURL>} 与 EV15 D2 池柄
//!   create/destroy/prewarm 三槽形同构（0x6f65/0x66 UI 宿主带）；
//!   TSHT/TALLOCHT 双表 4 槽逐位配对＝哈希表/分配器两模板槽逐位配对
//!   实现；同区顺带 **IG<CUnit> 3 槽** [0x6fa4a6f4,0x6fa4a700) COL
//!   0x6fac2e2c＝CUnit 主表前邻 IG 表（增补八④ 邻带 join 扩员）。逐槽
//!   业务名批注＝沿留维持（resolve 名面在档 ev19-d，消费按需）。
//! ⑯ **五槽直调 181 宿主续批＝0x6f2c/0x6f2d 两邻带 11 宿主体级**（⑬
//!   「余 177 宿主沿留按带铺」第二铺；单源＝e0340.md 增补十④）：域面
//!   精化＝0x6f2c/0x6f2d 带＝**BNET/NETERROR 帐户错误键 UI＋BNET_STD
//!   文案键域**（串锚坐实：0x6f980cd0 "NETERROR_NEWPASSWORDMISM…"/
//!   0x6f980cf0 "NETERROR_NEWUSERNAMEPASS…"/0x6f980d10
//!   "NETERROR_NEWPASSWORDTOOS…" 三键＋0x6f981cc4
//!   "BNET_STD_UPDATEFAILED"/0x6f981cfc "BNET_STD_MAP_LIST_DESC_VETO"/
//!   0x6f981d18 "…_VETO_ONE"）＝增补八⑧「能力/世界 UI 26（0x6f2a-2f）」
//!   归类的 body 级精化。0x6f2c 六宿主＝{FUN_6f2c8810（101B 四串槽清空
//!   支，空串锚 0x6f950d90×4）/FUN_6f2c8880（566B 帐户错误键选择体：
//!   串比较族两步+strlen<3 门三分支键+空门缺省臂 0x6f980bc4）/
//!   FUN_6f2c8e90（463B 状态文案分派表体：[this+0x2a0]==3 门+byte 索引
//!   跳转表 27 案）/FUN_6f2c9100（95B 主/代串落位体）/FUN_6f2ca410
//!   （190B 双列清支）/FUN_6f2cf640（383B 十一对槽→FUN_6f09cca0 刷新
//!   通知分派，未命中落尾返 1）}；0x6f2d 五宿主＝{FUN_6f2dc8f0（155B
//!   网格域刷新链→尾调 6f2de020）/FUN_6f2dd750（147B 计数到期支：
//!   DEC==0→6f2de5f0，未到期 BNET_STD_UPDATEFAILED 文案链）/FUN_6f2de020
//!   （512B 选择索引换挡体：VETO 文案支+宽串转换 0x6f1205d4）/
//!   FUN_6f2de550（152B 枚举回灌循环体）/FUN_6f2de5f0（347B 串→byte 域
//!   批量装载体→尾调 6f2dc8f0）}＝带内尾调链 {6f2dc8f0→6f2de020／
//!   6f2dd750→6f2de5f0→6f2dc8f0}＋0x6f2c07c0/[+0x3c8] 网格域对象五体
//!   共指＝0x6f2c/0x6f2d 带内聚形态（增补八⑧「内聚宿主」body 级复证）。
//!   余量 166 宿主按带铺继续。
//!
//! E-0340EV 增补十一消费（WSIM-W19/R280，2026-12-12；纯登记面注记零行为改动）：
//! ⑰ **五槽直调 181 宿主续批＝0x6f2a-0x6f2f 带铺全 15 宿主体级**（⑯
//!   「余量 166 宿主按带铺继续」第三铺＝增补八⑧ band「能力/世界 UI 26
//!   （0x6f2a-2f）」全带 body 级闭〔EV19 0x6f2c/0x6f2d 11 宿主＋本窗
//!   15〕；单源＝e0340.md 增补十一①；raw ev20-a＋零桥 PE 直读双通道）：
//!   域归属归类＝**glue 屏域（CScoreScreen 系 7 宿主 {FUN_6f2a8440
//!   1540B ctor＋FUN_6f2b52a0 站文本帧重建＋FUN_6f2e4d50 胜负文案帧＋
//!   FUN_6f2e67f0 2016B 站英雄像三槽建造＝e0294 建站候选二逐体闭合/
//!   FUN_6f2e7ed0 tab 切换＋FUN_6f2ebf00 英雄像显隐刷＋FUN_6f2efb20
//!   玩家行渲染}＋焦点切换 FUN_6f2e8470）＋CMainMenu 薄壳析构
//!   FUN_6f2ab850（e0162 精化）＋TeamSetup alpha 广播 FUN_6f2b4d50＋
//!   BNET 连接/聊天域 5 宿主 {FUN_6f2c8120 init/FUN_6f2ca4d0 双旗退订/
//!   FUN_6f2dabd0 RealmCancel/FUN_6f2f01e0 聊天屏状态重置/FUN_6f2f1000
//!   消息串装载}**＝与 ⑯ BNET/NETERROR 键域同属 0x6f2 系 UI 宿主带。
//!   **e0294 余项 FUN_6f2b7160（SS 列计数带写方）非 181 直调宿主＝不在
//!   本窗选批面，登记不扩面归 e0294 域窗**（增补十一③）。余量 181→151
//!   宿主按带铺继续（大带 {0x6f10:18,0x6f80:15,0x6f35:13,0x6f29:10,
//!   0x6f0b:8,0x6f0a:7,0x6f34:7} 邻带成批候选）。
//! E-0340EV 增补十二消费（WSIM-W20/R283，2026-12-13；纯登记面注记零行为改动）：
//! ⑱ **五槽直调 181 宿主续批＝0x6f10/0x6f12 带铺全 19 宿主体级**（⑰
//!   「余量 151 宿主按带铺继续」第四铺＝增补八⑧ band「世界运行·布点/格域/
//!   行走 19（0x6f10/12）」全带 body 级闭；单源＝e0340.md 增补十二①＋
//!   e0250.md 增补十八；raw ev21-a＋零桥 PE 直读双通道）：域归属归类＝
//!   **CIpse 管理器格族域 17 宿主（格域构造/清域 {FUN_6f1072b0 1148B
//!   全量重建体＋FUN_6f107dc0 153B 八槽全清}＋查询读访问器
//!   {FUN_6f107730/6f107740 7B 对}＋回调槽域 {FUN_6f1092e0/6f1093d0
//!   swap-and-return＋FUN_6f107f80/6f108290 分发体}＋格域标记派发
//!   {FUN_6f108750/6f1086b0/6f109b70/6f109ab0}＋遍历登记 FUN_6f108ea0＋
//!   Waygate 格换算 {FUN_6f109490/6f109d20 尾跳 shim 对＋FUN_6f1094a0/
//!   6f109d30 格换算核}＝产品承载注落 motion_pathfind.rs 根注「CIpse
//!   管理器格域」节，单源零重复）＋MDL 关键帧数组域 1（FUN_6f124d40
//!   249B 析构体 10 支 Ordinal_403 delete-with-TD＝五 TD 串
//!   {MDLALPHA/FLOATPROP/SCALE/ROT/TRANSKEYFRAME@@} 0x6fb7f744/f8f0/
//!   f850/f830/f810 PE 直读钉＝**worldrender 轨道域界外，本窗只登记域
//!   归属**〔其五槽站 [+0x258] 属 MDL 关键帧域非 CUnit 五 token 槽域〕）＋
//!   e0231 已闭 1（FUN_6f109830 引用即闭 ws19a 212B 在档零重证）**。
//!   **带五槽站逐类 disambiguation＝0x6f10/0x6f12 带五槽站宿主
//!   {+0x24c,+0x250,+0x254,+0x258 offset-pattern 站}全部为 CIpse 管理器域
//!   （mgr=[0x6fbc5fb0] 单例；+0x24c/+0x250=查询对象 A/B、+0x254/+0x258=
//!   回调槽对）非 CUnit 域＝增补八① census offset-pattern 面逐类归属
//!   body 级交付（增补十二②；⑧ FUN_6f107730=23「跨域服务」钉逐类归属
//!   精化＝跨域消费经读访问器非直持对象）＝**带内零 CUnit 五槽域宿主**
//!   （band「世界运行·布点/格域/行走 19」归类 body 级坐实）。余量
//!   181→132 宿主按带铺继续（大带 {0x6f80:15,0x6f35:13,0x6f29:10,
//!   0x6f0b:8,0x6f0a:7,0x6f34:7} 邻带成批候选）。
//! ⑲ **五槽直调 181 宿主续批＝五带 {0x6f0a:7,0x6f0b:8,0x6f29:10,0x6f34:7,
//!   0x6f35:13} 45 宿主全清账第五铺**（⑱「余量 132 宿主按带铺继续」
//!   第五铺＝0x6f80 带 15 宿主外五邻带全闭；单源＝`docs/evidence/e0340.md`
//!   增补十四①②③＋`e0250.md` 增补二十；raw ev24-a-bigband 72 调用＋
//!   ev24-b-callees 15 调用＋零桥 PE 直读双通道）：域归属归类＝
//!   **0x6f0a/0x6f0b 带＝CListBox/CEditBox 控件族域**（InsertItem 全形
//!   FUN_6f0ad240/四帧广播 6f0ae8a0/选文导出 6f0aeb40/选区窗→滚动条
//!   6f0b0660/文字帧柄 getter 6f0b0760/滚动条拖动→选区跟随 6f0b0fc0
//!   六体级＝UI 子件柄域 {+0x248..+0x258}＝滚动条/文字帧/行柄/第二子件，
//!   产品承载＝HUD 控件域〔本窗登记域归属零行为〕）＋**0x6f29 带＝
//!   Options 选项屏域**（Cancel 还原族 6f295c20/OK 偏好写族 27 id＋注册表
//!   flush 6f29b260/档案 id→列表选中 6f29bdd0/四维匹配选行 6f29be20/
//!   四模式显隐状态机 6f29c180〔跳表 0x6f29c250 PE 直读钉〕/全量应用主臂
//!   34 全局址 run 6f29d8c0 六体级；**⑰带名「玩家/食物/世界实体」body 级
//!   修正＝带内零玩家/食物域宿主＝任务书 economy 域归属假设翻正**〔消费窗
//!   以取证其文为准〕）＋**0x6f34/0x6f35 带＝CGameUI 相机/选择/模态/转发
//!   域**（玩家门判定 6f34d500/**+0x254 相机对象槽 getter 6f34da20**〔7B
//!   60 callers 最大宿主〕/PanCameraTo 核心 6f34daa0/对象位置→相机跟随
//!   6f34dae0〔'lga+' 句柄门〕/+0x254 换装臂 6f350ed0/事件大分发体
//!   6f3520f0〔110blk〕/模态切换体 6f356ac0/尾跳 thunk 对 6f357f90·
//!   6f357fa0/AttackNotifyRange-PingColor 配置臂 6f3581b0/门控清理臂
//!   6f3588d0/门控九参转发壳 6f358cb0 十二体级＝相机域注记〔相机承载域
//!   界外只登记〕）。**带五槽站逐类 disambiguation＝五带 24 宿主站对象域
//!   record 五槽域宿主＝零**＝全异类同位移 {CListBox/CEditBox 子件柄域/
//!   COptionsMenu 控件槽域/**CGameUI+0x254＝相机对象柄槽域**（七宿主共指
//!   {6f34da20,6f34daa0,6f34dae0,6f350ed0,6f3520f0,6f356ac0,6f3581b0}）/
//!   CGameUI+0x24c 槽域转发族 {6f357f90,6f357fa0,6f3588d0,6f358cb0}＋
//!   6f29c180 子件槽}＝增补三 lesson 61「宿主级对象域分域」本五带全交付
//!   （机械 offset→站数全表 24 宿主在档增补十四③）。**勘正候选三件登记**
//!   （原文不回改其节为准）：(a) e0120 6f29b260「3006B」→REA body 972B
//!   [0x6f29b260,0x6f29b62c) 单连续域；(b) e0127 6f34da20 两形不一致→
//!   7B getter 零实参消费定谳（浮点压栈归 FUN_6f3461e0/6f3461b0 兄弟站）；
//!   (c) e0255:71 6f3520f0 case0x305→共臂 {0x305,0x308,0x309,0x30a,0x30b}
//!   〔产品侧既有承载注〔game_input/handler_stack.rs 6f3520f0 转发头段／
//!   glue 系 6f29b260·6f295c20〕=域窗文件零触碰，对齐归其域窗〕。
//!   callee 五按需＝e0250.md 增补二十单源（6f04e1d0/6f04e050/6f111340/
//!   6f0fa7b0 四体格域承载注落 motion_pathfind.rs；6f8a5e90 布点回调落
//!   motion_cluster.rs）。余量 111→66 宿主按带铺继续（大带候选
//!   {0x6f3a:7,0x6f37:6,0x6f47:5,0x6f67:5,0x6f24:5} 邻带成批）。
//! ⑳ **五槽直调 181 宿主续批＝五带 {0x6f3a:7,0x6f37:6,0x6f47:5,0x6f67:5,
//!   0x6f24:5} 28 宿主全清账第六铺**（⑲「余量 66 宿主按带铺继续」第六铺＝
//!   邻带大带全闭；单源＝`docs/evidence/e0340.md` 增补十五①②③⑤＋
//!   `e0250.md` 增补二十一；raw ev25-a-bigband 54 调用＋ev25-b-callees
//!   24 调用＋零桥 PE 直读双通道）：域归属归类＝**0x6f3a 带＝右键命令分派/
//!   拖拽臂域**（分派核 FUN_6f3a62a0 三参形〔kind 子码 `[ECX+0x14]&0x3ff`
//!   switch {2,6,4,0x100}＝定位族 {6f3bee50,6f3beee0,6f3bef10,6f37cf00}＋
//!   分派族 {6f3ae540,6f3ae660,6f3ae5d0,6f3ae780}〕/二参形孪生 FUN_6f3a6af0
//!   〔kind==4 支 'CloseEnoughRange' 配置一次性旗 DAT_6fbe6e54〕/CDragScroll
//!   0x1a0068 臂 FUN_6f3a6a00/12B argless getter FUN_6f3ae4d0〔`E8→6f398520;
//!   MOV EAX,[EAX+0x24c]; RET`＝caller 实参 vestigial；产品既有承载注
//!   game_input/modes.rs「FUN_6f3ae4d0(1) 取拾取态对象」＝域窗文件零触碰〕
//!   ＝订单/请求域承载注落 `world_sim_sub/request_queue.rs` 0x6f3a 收账节）＋
//!   **0x6f37 带＝选择/取消/模态恢复域**（单击选入 FUN_6f375220〔
//!   `MOV ECX,[ESI+0x24c]`→6f379560＝CGameUI+0x24c 选集管理器槽消费宿主
//!   新员〕/CSelectMode 键臂三分 FUN_6f375ca0/模态恢复臂 FUN_6f376d00/
//!   选入移除双臂 FUN_6f377400 {6f379560 选入+6f379450 移除＝e0262 双
//!   callee 闭}/取消链三分 FUN_6f377b90〔6f346a60 StopCamera e0323 join＋
//!   6f373ac0 框选＋6f3a76d0 注入〕＝选择域既有承载注 game_input/selection
//!   系＝域窗文件零触碰对齐归其域窗）＋**0x6f47 带＝attack/ability 订单域**
//!   （能力订单装载体 FUN_6f4765f0→**6f661060(rec,0x11) 订单发送核**/攻击
//!   发起核 FUN_6f477a50〔'AttackHalfAngle' 在体坐实＋武器索引槽 [+0x2b8]→
//!   DAT_6fbe79fc 上钳＝e0257 join〕/订单前置错误码分类体 FUN_6f4791b0＝
//!   错误码族 {0xdd 缺省/0x53 可下/0xab/0x96→0xdd/0x8f,0x90,0x92 透传}＋
//!   **0xa9/0xaa 单站机械序列** `[解出容器+0x5c]&0x10` NEG/SBB/ADD 双码发射
//!   （置位→0xa9/清零→0xaa）＝e0340 沿留「0xa9-0xaa 文案面」静态码源闭对
//!   〔文案运行期仍他机〕＝attack_chain.rs 承载注）＋**0x6f67 带＝击杀记功
//!   域**（FUN_6f67ead0 击杀记功体〔CUnit 五槽复合缺省门
//!   `[+0x254]&[+0x250]==-1`＝lesson 61 数据点；byte [+0x33] 'A'..'Z' 英雄
//!   门∧[+0x5c]&0x40000000==0→INC [容器+0x250] 英雄击杀计数＋6f656da0
//!   死亡处理器 join〕＝attack_chain.rs 承载注）＋**0x6f24 带＝五槽 getter
//!   族**（6f248ba0/6f248e70/6f248e80/6f249340/6f24a520 各 7B＝
//!   `8B 81 <disp32> C3` 五钉 {+0x248,+0x24c,+0x250,+0x254,+0x258}；站对象
//!   类未定谳维持＝CPlayerWar3 峰值域 join 候选＝economy.rs 承载注）＝五带
//!   10 引闭锚注（e0335×3 {6f3a0f50/6f3a5da0/6f3a6a70}＋e0257×2
//!   {6f476f80/6f47f380}＋e0262 {6f376360}＋e0340×2 {6f6716b0/6f6760d0}＋
//!   e0308 {6f677ef0}＋e0269 {6f67b5b0}）在库引用即闭零重证。**勘正候选三件
//!   登记**（原文不回改其节为准）：(a) e0294「+0x5c 五写（6f248ba0/249340/
//!   24a520…）」归属＝三体实 7B 五槽 getter（读 [+0x250/254/258]）非写方；
//!   (b) EV24 增补十四(c)「case0x305 共臂 goto 面」精化＝五支各立跳转目标
//!   {0x6f3524f1,0x6f352594,0x6f3525e4,0x6f352647,0x6f3526f4} 消费同族
//!   〔参数槽各异 {+0x240,+0x228,+0x238,+0x23c}〕；(c) 增补十四「FUN_6f349040
//!   槽写」＝句柄双槽比较换装臂真形（`e0250.md` 增补二十一⑦单源）。
//!   **6f3520f0 全 case 逐支对齐**（0x6f35 CGameUI 事件域；产品既有承载注
//!   game_input/handler_stack.rs 转发头段＝域窗文件零触碰对齐归其域窗）＝
//!   主表 0x200..0x211 byte 压缩表 @0x6f352764→跳表 @0x6f352750 五项
//!   （A[2]=0x6f3524e2 死项登记＝byte 表无 2）＋0x305 直分 0x6f3524f1＋
//!   副表 0x308..0x30b @0x6f352778 四支（6f356ac0 模态切换）＋default 模态
//!   vt+0xc 转发。**6f29d8c0 34 槽 run 对齐**（0x6f29 Options 选项屏域
//!   body 级延伸＝逐控件文本施加域定谳：30 直邻对统一消费体 FUN_6f090b00
//!   「按名取串」→Ordinal_578 格式化→6f0aa130 SetText→子件 vt+0xd0/d4
//!   显隐；逐槽业务名 34 项按需沿留）。**R290 未决②对合增量＝域界外只
//!   登记**（overlay per-bucket α 类＝render 系承载＝render 域窗在途零
//!   触碰：wrapper FUN_6f703b80 `mov edx,3`＝10 站 α 类恒 3→0xff 不透明/
//!   6f73ee20 惰建站＝桶 2/类 1→α 0x80 缓存 ctx+0x1d4/α 表 DAT_6fa54518
//!   ＝byte 表 {40,80,c0,ff} 格式坐实；闭面归 CAM-CLASSARG-W R295）。
//!   callee 十五按需＝`e0250.md` 增补二十一单源全闭（八体 {6f3785b0/
//!   6f3786c0 转发族真身对/6f372a90 全选臂/6f373c00 选择快照核
//!   CAgentPtr<CUnit> RTTI 锚/6f0b0230·6f0a9880 CEditBox 二体/6f349040
//!   句柄双槽换装/6f0fa210 回收资格判定体 e0231 闭}＋六体在库引闭）＝
//!   motion_pathfind.rs 沿留段本窗对齐。余量 66→38 宿主按带铺继续
//!   （小带散布 22 带＝邻带成批候选 {0x6f65:4,0x6f28:4,0x6f27:3}）。
//! ㉑ **五槽直调 181 宿主全清账＝第七铺 20 宿主体级＋18 在库引闭（22 带余量
//!   38→0）**（⑳「余量 38 宿主按带铺继续」终铺清账；单源＝`docs/evidence/
//!   e0340.md` 增补十六①②③④⑤＋`e0250.md` 增补二十二；raw ev26-a-bigband2
//!   60 调用＋ev26-b-dispatch-callees 24 调用＋零桥 PE 直读五槽站 26 断言）：
//!   域归属归类＝**0x6f27 带＝同步选集清理/对象链回调域**（FUN_6f270d00 同步
//!   选集清理/重选臂〔"Sync remove dead %s %x:%x for player %d"@0x6f974a74＋
//!   AUCUnitListNode TD@0x6fb88774＋'agl' tag 门＋DAT_6fbe40a8 id 表族＋
//!   FUN_6f373c00(…,3,0,0xc,1,1,…) 预算 0xc 第 5 直调站＝e0262/e0335 join；
//!   选择域承载注 game_input/selection 系＝域窗文件零触碰；订单面注＝
//!   request_queue.rs EV26 收账节〕/FUN_6f27db90 对象链每帧回调〔vt+0xec∈
//!   [0xc,0xf] 门＋0x6fbe4f94 容器挂节点〔域身份沿留〕＋node+0x20=
//!   (([obj+0x248]>>4)^1)&1＝**CUnit+0x248 位串域 bit4 取反读法**＝e0254
//!   L91「+0x92>>4」两读法并登＝勘正候选(b)〕）＋**0x6f28 带＝UI/选项屏域**
//!   （勘正候选(a) 带域名修正＝EV24 0x6f29 同例第二例；FUN_6f282080 门控五槽
//!   getter〔FUN_6f30e910()==0 放行形＋[this+0x258] 站 0x6f282090；0x6f2877b0
//!   thunk 进入＝勘正候选(d)〕/FUN_6f28d100 Options 选项屏复位臂〔五子件
//!   vt+0xd0＋6f29c180(0) EV24 join〕＝menuflow 侧承载＝MENU 域窗零触碰）＋
//!   **0x6f5e 带＝单位行为/目标选举域**（勘正候选(a) 带域名修正＝「float 门」
//!   措辞收窄）：FUN_6f5e9fd0/FUN_6f5ea100 最近目标选举门 A/B〔英雄排除门
//!   byte[+0x33]−0x41≤0x19∨[+0x5c]&0x40000000；旗一致门 A（[+0x248]&4 XOR
//!   [rec+0x10]）/旗要求门 B 异形；门限 0.037958961f（0x6fbb823c）/
//!   1.28109634f（0x6fbb81d4）双钉；record {A:+0 界/+4 best/+8 obj/+0x10
//!   旗cache, B:+0 旗要求/+4 旗cache/+8 min/+0xc max/+0x10 best/+0x14 obj}；
//!   调用方谱沿留〕＋FUN_6f5eb170 单位行为订单重推臂〔订单 0xd0012 直推＝
//!   订单域承载注 request_queue.rs EV26 收账节〕＋**0x6f3a 带＝右键命令分派
//!   域增量**（FUN_6f39a0e0 命令模式重入/重分派体〔[param_1+8]&1==0∧
//!   param_2≠0→FUN_6f3a62a0(param_1,param_2,0) 三参形直调＝**分派核 caller
//!   新站**＝EV25 join 增量；站 0x6f39a370 [+0x24c] 未定谳维持〕＝订单/请求
//!   域承载注 request_queue.rs）＋**0x6f48 带＝攻击订单域**（FUN_6f480a00
//!   攻击订单可达/重定臂〔复合缺省对 [+0x2bc]&[+0x2c0]==-1→FUN_6f044150
//!   join＋DAT_6fbe79fc 上钳 join＋[+0x24c] 读站 0x6f480bbb〕/FUN_6f481000
//!   攻击重定位/武器索引臂〔[+0x2b8] join＋FUN_6f186d70(node,&栈四CC imm
//!   0x74757272)＝**读法裁定 BE 'turr'**〔'agl' tag 门 dword 0x2b61676c＝BE
//!   "+agl" 同族读法先例＋e0318 在库 join＝FUN_6f186d70 系
//!   SetUnitLookAt/ResetUnitLookAt 链原语；全名 'turret' 拼写归按需串表
//!   取证〕＋[+0x24c] 读站 0x6f4810dd〕＝attack_chain.rs 承载注）＋**0x6f22
//!   带＝击杀功勋域**（FUN_6f22d6b0 击杀/功勋分配体〔byte33 英雄门 join＋
//!   双路 {+0x6c,+0x3c+4i}/{+0x34,+0x4+4i}＝功勋/经验双表候选；ESI 容器
//!   对象类沿留〕＝attack_chain.rs 承载注）＋**0x6f3d/0x6f40 带＝供给峰值域**
//!   （FUN_6f3d8530 裸 delta 形〔stat [this+0x80]±→[this+0x248]=max(old,new)
//!   站 0x6f3d8552；caller 0x6f4f1140〕/FUN_6f40a980 record delta 形＋减臂
//!   〔delta=FUN_6f662900([EBP+0xc])＋NEG＋[EBX+0x248]=max 站 0x6f40a9b4；
//!   callers {0x6f40a7d0 BuildQueue＋0x6f57/0x6f58 订单域四站}＝**e0340 L167
//!   「+0x248 臂 delta=6f662900」更新体本尊定谳＝勘正候选(c) 裁定**〕＝
//!   CPlayerWar3+0x248 供给峰值域三件成族 {6f23dac0 占用峰在档 join}＝
//!   economy.rs 承载注）＋**其余带＝域界外只登记**（0x6f36 FUN_6f367980 尾跳
//!   转发壳〔CGameUI 选集管理器槽域→vt+0x18〕＝e0313 case15 join＝selection
//!   域窗零触碰／0x6f1c FUN_6f1ca740 世界重置清理体〔四缓冲零对＋玩家 0..0xb
//!   环＋AVRCString TD@0x6fb7b51c〕＝e0213 join／0x6f25 FUN_6f251000 观察者
//!   换席/共享位重置臂〔10 位环跳 9＋FUN_6f24d7b0/FUN_6f233e90/FUN_6f3618f0
//!   三 join＋FUN_6f270d00 直调链〕＝玩家/观察者域按需／0x6f31 FUN_6f31cae0
//!   UnitUIDef 析构体〔源路径串 …/UI/CUnitUIManager.cpp 行号 {0x153..0x157,
//!   0x15b}＋TD 名面族〕＝勘正候选(a) 0x6f31 带域名修正＝UnitUIDef UI 管理
//!   器域／0x6f39 FUN_6f391fa0 argless getter 孪生〔E8→6f398520;
//!   MOV EAX,[EAX+0x250]; RET＝CDragScrollManager [+0x250] 候选不写死＝
//!   e0335 域面 join〕／0x6f71/0x6f73 FUN_6f71e670 terrain ctx 平均混合核
//!   〔16 位饱和形〕＋FUN_6f73fe30 脏矩形重建体〔FUN_6f725030 36 站族 join〕
//!   ＝**lesson 61 铁证＝terrain ctx 同 disp32 偏移＝矩形坐标域非五槽域**＝
//!   render 域承载候选零触碰只登记）。18 在库引闭锚注（0x6f23 {6f23dac0}／
//!   0x6f27 {6f27d450}／0x6f28 {6f28b570,6f28c880}／0x6f32 {6f326ae0,
//!   6f326b20}／0x6f36 {6f363020}／0x6f64 {6f64cae0,6f64cb40}／0x6f65
//!   {6f652b80,6f652c80,6f656da0,6f65a140}／0x6f66 {6f666cd0,6f667900}／
//!   0x6f3b {6f3bb8c0}／0x6f68 {6f685560}／0x6f69 {6f691240}）引用即闭零重证。
//!   **五槽站七读法分域 +8 数据点**（lesson 61 延续）：{CUnit+0x248 分类位串
//!   域（6f27db90 bit4 取反/6f5e9fd0·6f5ea100 bit2/6f5eb170 bit3/6f22d6b0
//!   bit4）/CPlayerWar3+0x248 供给峰值域（6f3d8530/6f40a980 max 形）/
//!   CGameUI+0x24c 选集管理器槽域（6f270d00/6f367980/6f1ca740/6f251000 经
//!   FUN_6f34f3a0）/Options 子件槽域（6f28d100 {+0x250,+0x254,+0x258}）/
//!   攻击记录域（6f480a00/6f481000 [+0x24c]）/terrain ctx 矩形域（6f71e670/
//!   6f73fe30）/UnitUIDef 成员域（6f31cae0）/argless getter 站（6f391fa0
//!   [+0x250]/6f282080 [+0x258]）/未定谳（6f39a0e0 [+0x24c]）}。**勘正候选
//!   四件登记**（原文不回改其节为准）：(a) 增补八①带域名修正三则；(b) e0254
//!   L91「+0x92>>4」vs 本体 [obj+0x248] 位4 取反两读法并登；(c) e0340 L167
//!   更新体本尊＝FUN_6f40a980；(d) e0287ev2 thunk 形坐实。181 宿主带铺
//!   **全清账**（余量 38→0；逐宿主业务名精化按需＝消费窗沿留）。
//! ㉒ **EV27 精化面定谳消费＝五件收账（WSIM-W24 纯消费注记级 R306〔开工台账
//!   末节实读 R303＝预判顺延预取 R304；班中 CAM-PLACEMENT-W 2d85e989 先落库占 R304＋CAM-OVLEMPTY-W 80c8d8d4 先落库占 R305＝按「先落库保号、后到让号」两度让号实取 R306；开工 HEAD 8669d3a6＝
//!   WSIM-EV27 R303 落库提交〕；单源＝`docs/evidence/e0340.md` 增补十七＋
//!   `e0250.md` 增补二十三；零 REA job 零新 E-ID 零行为改动）**＝
//!   **①FUN_6f29d8c0 全局槽 34 项对象身份＋逐槽业务名全表消费**（⑳段「逐槽
//!   业务名 34 项按需沿留」收口）＝34 槽 `0x6f97a3d4..0x6f97a7d4`＝.data
//!   内联 ASCII 串字面量非指针槽＝31 键串 `BNET_TOURNAMENT_*`（TITLE/
//!   SINFO1/SINFO2/CLOCK 四位型 × {UPCOMING,ENTRY,PRELIM,PRELIMEND,
//!   NOFINALS,FINALS,FINALLOST,FINALWON,FINALSROUND,FINALWAITING} 十赛程
//!   状态＋SPONSOR；SINFO2 缺 ENTRY/PRELIM/PRELIMEND/NOFINALS 四态）＋
//!   3 格式碎片 {`",\n"`/`" |Cffffffff"`/`"|R"`}＝30 处 `MOV ECX,global;
//!   CALL 6f090b00`＝E-0246①按名取串键实参＝本表；**域精化勘正候选＝本臂
//!   业务面＝BNET 锦标赛面板文本施加域**（0x6f29＝Options 选项屏域裁定
//!   维持；本臂语义精化＝锦标赛信息页＝产品承载 menuflow/锦标赛页域窗＝
//!   域界外零触碰只登记）＋**②0x6f24 五 getter 站对象类归属全闭＝
//!   CPlayerWar3 域定谳**（⑳段「站对象类未定谳维持」收口；economy.rs
//!   承载段同步升级）＝E8 census 13 站×REA callers 双通道正结论对合＝
//!   三容器 {FUN_6f1e3d90 456B native selector 多出口分派体〔零 E8 caller
//!   ＝native 表派发；跳表 25 项 @0x6f1e3f58＝sel5..9 五 getter 出口＋
//!   同带兄弟 getter 族 8 出口；ECX=FUN_6f1d03d0(句柄) 解析壳＝'lga+' 族
//!   join〕/FUN_6f2c2790 1115B CPlayerWar3 五读装载体〔FUN_6f1c3330(gs,0)
//!   ＝e0257:761 在库裁定；唯一 E8 caller 0x6f2bf5da〕/FUN_6f30db70 760B
//!   本机 id 玩家字段全量 dump 体〔唯一 E8 caller 0x6f312415＝0x6f31
//!   UnitUIDef 域承载对合〕}＝lesson 61 分域 +13 数据点（+0x250/+0x254/
//!   +0x258 三域业务名沿留维持）＋**③'turret' 串表闭合**（⑳段 0x6f48 带
//!   「全名 'turret' 拼写归按需串表取证」沿留收口；attack_chain.rs 承载段
//!   同步）＝全文件唯一命中 @0x6fa503d1＝"bone_turret" 内子串（bone_ 前缀
//!   附着点族池 .rdata：bone_chest/bone_foot/bone_hand/bone_head/
//!   bone_turret＋短形 chest/feet/hand/head/origin/overhead/sprite/weapon/
//!   rear）；独立 "turret\0" 不存在＝EV26/R301 BE 'turr' 裁定串表兑现＝
//!   附着点名族前四字节（FUN_6f186d70 SetUnitLookAt/ResetUnitLookAt 链
//!   e0318 join 语境维持）＋**⑤FUN_6f373c00 分桶内层全形精化**（⑳段
//!   callee 十五按需「选择快照核」面精化；motion_pathfind.rs 承载段同步；
//!   选择域产品承载 game_input/selection 系＝域窗文件零触碰对齐归其域窗）
//!   ＝9 参形分域 {arg1=本机 id/arg2=&snap/arg3=&out 字节出参/arg4=模式旗
//!   （全选臂传 0＝模式字节恒 3）/arg5=预算 0xc＝e0335 读法坐实维持〔班中
//!   初读勘正候选自撤〕/arg6=计数路径/arg7=跳门旗/arg8=owner 过滤旗/
//!   arg9 中段零读}＋三计数 pass（vt+0xec owner getter→FUN_6f1ccf30
//!   gs×owner 核→valid/排除三旗/0x4000 三计数＝e0335 门族三旗 join）＋
//!   模式字节 {1,3} 全支闭合＋分桶键＝[unit+0x30] 类型 id 相等（e0253
//!   join）＋循环变体四支（主支/直推支/全 0x4000 支/排除+0x4000 支）＝
//!   同类型分桶＋0x4000 分档两轴＋**④FUN_6f7178d0 尾环 pre-loop guard＝
//!   域界外只登记**（render 域窗裁定＝e0340:601「就地写回 α 类表」→实际
//!   写回＝守卫段新建容器数据区勘正候选归其域窗；render/**＝本窗零触碰零
//!   产品注记）。predicates.rs/request_queue.rs＝EV27 无该两域新面＝零改动
//!   登记。本节纯登记零行为。
//! ㉓ **EV28 定谳面消费＝容器域身份闭＋锦标赛面板 SetText 链精化（WSIM-W25
//!   纯消费注记级 R309〔开工 fetch 后 HEAD 84c29d89＝WSIM-EV28 R307 落库提交；
//!   台账末节实读 R307＝任务书预判顺延；R308 已由 b3c8fa1e battle R300 订正笔
//!   自取＝避开〕，2026-12-13；单源＝`docs/evidence/e0340.md` 增补十八⑤⑦，
//!   零行为改动）**＝**⑤容器域身份闭**＝㉒②〔簇3〕「唯一 E8 caller 0x6f312415
//!   ＝0x6f31 UnitUIDef 域承载」精化＝**0x6f312415∈FUN_6f3123e0（ev41-a
//!   resolve_containing_procedure 权威定谳；164B [0x6f3123e0,0x6f312483)）＝
//!   0x304 步长槽记录拆卸体**（`IMUL ESI,EAX,0x304`→rec+0x300 活性门→栈
//!   0x88 缓冲清零→`CALL FUN_6f30db70`（站 0x6f312415＝〔簇3〕dump 体宿主）→
//!   `PUSH 0x6f950d90 ×2`＋FUN_6f840840→`FUN_6f1205ce(0x6fb8c38c,−2,0)`
//!   next-record 通知族→rec+0x2fc/0x300/0x304 三槽清零＋cookie 校验）＝
//!   EV26 勘正(a) 0x6f31 带 UnitUIDef 域承载维持＋零桥 CC 回扫候选
//!   FUN_6f3122c0 被权威纠正＝邻座姊妹体 map-name 装载体（`[this+0x278]>2`
//!   GAME_STATE join＋this+0xad8/0xbdc 文本域＋Ordinal_501）＝「函数边界以
//!   resolve_containing_procedure 为准」先例又一例（HUD-EV8 55 8b ec 回扫盲区/
//!   CAM-OVLDOMAIN R298 同案族）＝**⑦FUN_6f29d8c0 十状态 SetText 控件句柄链
//!   精化闭**（㉒① BNET_TOURNAMENT_* 34 槽施加目标链闭合）＝switch(param_1)
//!   七臂 {case 1..7}＋尾 `[this+0x294]=param_1` 状态缓存＝SetText 通道
//!   `FUN_6f090b00(key,0x200)`（E-0246①按名取串）→Ordinal_503/578/504 组装→
//!   `FUN_6f0aa130`＝CTextFrame::SetText（E-0166 join）；控件句柄链＝
//!   [this+0x254/0x258/0x25c/0x260/0x264/0x26c] 六帧集 vt+0xd0 隐藏（21 站）/
//!   +0xd4 显示（23 站）（e0177 join）；状态串源＝FUN_6f2c2040/6f2c0e60/
//!   6f2c0ee0（param_8/param_9 双键取值）＋FUN_6f2ecb90（[this+0x28c]!=0 支）＋
//!   FUN_6f29d700 面板文本泵；BNET_TOURNAMENT_* 本地化键表源（他机语料）＝
//!   沿留维持。本节纯登记零行为。
//! ㉔ **EV29 定谳面消费＝七件收账（WSIM-W26 纯消费注记级 R313〔开工 fetch 后
//!   HEAD 3ffa35e3＝MENU-EV36 落库提交；台账末节实读 R310＝顺延；任务书预取
//!   R312；班中 CAM-TSMMAP-CLOSE 924bd8d4 先落库占 R312＝按「先落库保号、后到
//!   让号」让号实取 R313＝R312 节沿留移交「（R313 起）」指针预占兑现；班中
//!   GSHADE 订正笔 fce4d278 落库避让 R313 预占实取 R314＝零撞本窗号＝共享档
//!   blob 落位前一刻 HEAD 现取重造〕；单源＝`docs/evidence/e0340.md`
//!   增补十九＋`e0250.md` 增补二十五；零 REA job 零新 E-ID 零行为改动）**＝
//!   **①FUN_6f248bb0 两臂汇流 ×10 共享尾声定谳＋勘正兑现**（㉒/economy.rs
//!   「两臂标度张力＝按需沿留」收口；economy.rs 承载段同步）＝arg!=0 臂 Σ 活
//!   英雄 XP／arg==0 臂 Σ BestHeroData 缓存 xp→共享尾声 ×10 @0x6f248dbc→
//!   RET 0x4＝两臂统一 ×10；增补十八④「臂尾直返@0x6f248e5a」勘正＝站超体尾
//!   0x6f248dd3 他体字节＝叙事级误配（钉级不受影响）＋**⑤TECH_PERCENT 上游
//!   正名＝FUN_6f6ad460 18B shim＝Units\UpgradeData 域惰取**（economy.rs 承载
//!   段同步）＋**⑦+0x2d0 委托对象类正名＝CTechTree**（economy.rs 承载段同步＝
//!   上段「兄弟 getter 族」面精化＝CTechTree 遍历 TTechTreeReg 计数列
//!   {+0x1c,+0x2c} flag&4/&8）＋**②③④ hero 评分面＝域界外只登记**（hero/
//!   revive.rs 现文承载域＝Player_GetHeroList 0x6f23de30/CachePlayerHeroData
//!   0x6f23e390 名面＋score 公式行为在档）＝FUN_6f23de30 853B HeroEval 快照
//!   score=Agi+((xp+lvl×100000)×10)+Str+Int byte 级（e0308 公式对合＝U-H6 待
//!   桥补录兑现）＋FUN_6f23e390 454B cache 重建门三条件 {hero 数增∨level/xp
//!   超越∨cache 空}＋XP/level getter 两级解引 {FUN_6f669d10=[[this+0x1f0]+
//!   0x8c]／FUN_6f667a20=FUN_6f039860([+0x1f0]+0x6c)+1}＝e0308 L35 精化勘正
//!   候选＝消费接口归 hero 域窗（本窗零触碰 hero/）＋**e0250 面①②
//!   （predicates.rs 承载段同步）**＝掩码宿主＝AGILE 联盟域根第五互证
//!   （FUN_6f23de10/FUN_6f23f770 全形）＋双槽 alliancetype 归类闭 {+0x78=
//!   type4 SHARED_SPELLS／+0x98=type6 SHARED_CONTROL／+0x38=type0 PASSIVE＝
//!   产品谓词与 native 门双读法并立}＋**③/⑥FUN_6f651540 A/B 门正名
//!   （motion_pathfind.rs 承载段同步）**＝'Aneu'/'Aall' 6B 常量键发生器形闭＝
//!   e0250 增补二十五③单源。request_queue.rs＝EV29 无该域新面＝零改动登记。
//!   本节纯登记零行为。
//! ㉕ **EV30 定谳面消费＝总账＋锦标赛分链域界外登记（WSIM-W27 纯消费注记级
//!   R316〔开工 fetch 后 HEAD 175c11ed＝WSIM-EV30 R315 落库提交；台账末节实读
//!   R315＝任务书预判顺延零撞号〕；单源＝`docs/evidence/e0340.md` 增补二十＋
//!   `e0250.md` 增补二十六；零 REA job 零新 E-ID 零行为改动）**＝五件收账＝
//!   **①②UpgradeData 惰取链三点闭＋0x6f248e5a 归属定谳（economy.rs EV30 承载
//!   段同步＝EV29 段①⑤两处「按需沿留」收口）**＝①FUN_6f681700 98B
//!   CUpgradeDatabase 构造（manager id 0xd 硬编码×槽位 ECX 两参分离）＋
//!   FUN_6f691190 59B 尺寸勘正兑现＋FUN_6f689700 271B 键查累加体＋caller 三点
//!   封闭；②0x6f248e5a→FUN_6f248de0 142B＝FUN_6f23de30 callee＝SEH 帧＋
//!   0x6f50b1d0 创建原语（census 16 站）＋FUN_6f02f230 回调绑定 0x6f248b20
//!   （Ghidra 目录缺函＝PE 直读真身）＝EV28 钉站即其 SEH 尾声＝增补十八④叙事
//!   勘正全闭＋**④⑤+0x88 槽读站全闭＋R-F2 后半同域成立（predicates.rs EV30
//!   承载段同步＝增补二十五②「推算未读站」收口）**＝FUN_6f233e90 头环
//!   @0x6f233eb5＋FUN_6f215590 11B type9 wrapper `ADD ECX,0xC8`（e0259「同值」
//!   勘正成立）＋FUN_6f248af0 36B 专用谓词＝FUN_6f1ccf30 同形族 +0x88 兄弟＋
//!   census 12 站容器归属全闭＋DAT_6fbe47bc[i]＝联盟域根 type5∪type9 双槽
//!   [+0x78] u16 聚合＝e0259 R-F2 销项＋**③锦标赛分链＝域界外只登记**（㉔段
//!   「hero 评分面＝域界外只登记」同域延伸＝CachePlayerHeroData 链尾）＝
//!   FUN_6f23e570 43B 惰性缓存 {+0x32c 分值/+0x330 缓存旗双槽惰建}＋
//!   FUN_6f24d5e0 46B 计算壳（cdecl 六栈参 FUN_6f661060(callback=0x6f24d610,
//!   out,0x18,id,6,0x1f) 回调遍历收集）＋FUN_6f24d610 106B 回调体（`TEST
//!   [ESI+0x5c],0x40000000` 门＋byte33 'A'..'Z' hero 门＋[[+0x1f0]+0x8c] XP
//!   两级解引内联＋CMOVG xp>0 门＝锦标赛分＝Σ(活 hero xp>0 值＋双类型 getter
//!   值)；E8/E9 census=0＝回调仅指针传递零直调）＝消费接口归 hero 域窗
//!   （hero/revive.rs 现文承载域＝本窗零触碰 hero/）＝caller 面 {FUN_6f1da970
//!   CachePlayerHeroData 在档/FUN_6f24bee0 282B 新 resolve/FUN_6f2b5d60 SS
//!   tab0 e0294 join}＋FUN_6f24d5e0 新 caller 两站 {0x6f3a5747,0x6f1e5b54(jmp)}
//!   ＝按需沿留。request_queue.rs/motion 系＝EV30 无该域新面＝零改动登记。
//!   本节纯登记零行为。
//! ㉖ **EV31' 定谳面消费＝总账＋三笔勘正兑现＋锦标赛分链 caller/e0266 勘正域界外登记
//!   （WSIM-W28 纯消费注记级 R323〔开工 fetch 后 HEAD 43b5b80b＝R321 CAM-WATERROW-EV
//!   附录笔，预取 R322；班中 CAM-WATERDEPTH-W 5e8148a3 先落库占 R322＝按先落库保号
//!   后到让号让号实取 R323〕；单源＝`docs/evidence/e0340.md` 增补
//!   二十一＋`e0250.md` 增补二十七；零 REA job 零新 E-ID 零行为改动）**＝四静态面全收账＝
//!   **①③`FUN_6f50b1d0` `'AHer'` 勘正＋`0x6f248b20` 回调全形＋`FUN_6f689700(race_id)`
//!   `maxlevel` 勘正（`economy.rs` EV31' 承载段同步＝兑现 ㉕段 EV30 两勘正）**＝
//!   ①`FUN_6f50b1d0` 6B 非「创建原语」，实为 `'AHer'`（`0x41486572`）4CC 常量返回器
//!   （16 E8 站全闭：15→9 函数 1:1 全等＋`0x6f00d140` 静态表 init；同步互证下方
//!   `MORPH_TYPE_REPLACE_CORE`=`FUN_6f653220` 3 处 `FUN_6f50b1d0` 站 `0x6f653c3e/c61/cbe`
//!   即取 `'AHer'` 键喂 `FUN_6f46f440`）＋`0x6f248b20` 118B 回调体七门与
//!   `FUN_6f24a530`(147B)/`FUN_6f1bde60`(89B) 写槽全形（PE dword 唯一引用 `0x6f248e4f`，
//!   与 `e0308:235` 闭合）；③`FUN_6f689700(race_id)` 非「key 4CC 对门」，实经三 24B
//!   wrapper（`6f6994c0` `"race"`/`6f699520` `"used"`/`6f695b00` `"maxlevel"`，
//!   `FUN_6f6944f0` 精确互证）＋对称底层核 `6f68f690`/`6f68f920`＋`FUN_6f668de0` 82B 种族表
//!   `0x6fb69fb8` 11 项求和该种族已启用升级 `maxlevel`（`TECH_PERCENT` 计分分母）＋
//!   **④type5/9 九容器全形＋`FUN_6f218eb0` 再分类＋`FUN_6f248af0` 负结论＋11 站归属
//!   （`predicates.rs` EV31' 承载段同步＝收口 ㉕段 EV30 沿留）**＝订正「单读七件」实为 6
//!   件＋新钉 `FUN_6f218eb0`（36B `+0xC8` type9 亲兄弟谓词）将 `6f64c5a0`/`6f6527b0`/
//!   `6f65aa20` 再分类为成对消费（真单读仅 3 件 UI 容器 `6f3aa8e0`/`6f3b2950`/`6f38dbf0`）
//!   ＋`FUN_6f248af0` 三通道（REA xrefs/callers 空＋PE dword 0＋E8/E9 0）闭环死谓词＋
//!   `FUN_6f24d7b0`/`d8a0` 新 caller 11 站全归 8 容器＋**②`FUN_6f24d5e0` 新 caller 两站＋
//!   `FUN_6f24bee0` 282B 与 `e0266.md:69` 勘正＝域界外只登记**（收口 ㉕段「新 caller 两站
//!   按需沿留」）＝新 caller#1 `0x6f3a5747`∈`FUN_6f3a56d0`（165B 12 块，callers
//!   `{6f39f4e0,6f39fd80}`，`e0192:18` case `0xb` 退局/投降上报 `EDX=3 DEFEAT`）＋新
//!   caller#2 `0x6f1e5b54`∈`FUN_6f1e5b40`（25B 3 块＝`GetTournamentScore (Hplayer;)I`
//!   `e0278:65` 唯一注册站 `0x6f1eaa28`）＋`FUN_6f24bee0` 282B 在库引闭（`ev-p2-evsrc2-d`
//!   [1]；`{0→4 VIC, 1→3 DEF, 2→5 TIE}`→`FUN_6f30f7f0`；`[+0x268]!=0` 触发 `6f244f90`/
//!   `6f242050`）＋**勘正 `e0266.md:69` 伪码读法**：`0x6f24bfa2`/`0x6f3a5745` `PUSH 0` 均
//!   系提前压给 `FUN_6f30f7f0` 的第三栈参（`FUN_6f23e570`/`FUN_6f24d5e0` 无参 `RET`），
//!   且伪码漏显 `CL=player_slot` 与 `EDX={4,3,5}` 两寄存器参（原始记录不回改）＝承载域
//!   归 `hero/revive.rs`、`script_runtime/tick_exec/native/{players.rs,presentation.rs}`、
//!   `glue/cases/escmenu.rs`、`e0266.md`＝消费接口归各自域窗（本窗零触碰）。
//!   `request_queue.rs`/motion 系＝EV31' 无该域新面＝零改动登记。本节纯登记零行为。
//! ㉗ **EV32 定谳面消费＝总账＋两笔勘正兑现＋`e0245.md:37/101` 勘正域界外登记
//!   （WSIM-W29 纯消费注记级 R325〔开工 fetch 后 HEAD 35ab13bf＝WSIM-EV32 R324 落库
//!   提交；台账末节实读 R324＝任务书预判顺延零撞号〕；单源＝`docs/evidence/e0340.md`
//!   增补二十二＋`e0250.md` 增补二十八；零 REA job 零新 E-ID 零行为改动）**＝两静态面
//!   全收账＝**①`CUpgradeDatabase` 父对象继承链与四型别双层查询核全闭＋`'maxl'`
//!   特判门（`economy.rs` EV32 承载段同步＝收口 ㉖段沿留①）**＝`FUN_6f68f130` 136B
//!   解析器（`param_1==0` 门→`6f68ed20()`→`FUN_6f696110` 49B 经 `FUN_6f68b600` 42B
//!   `bswap32` 与 `FUN_6f6cd480` 58B 24B 步长查父 4CC→`parent!=id` 门→
//!   `FUN_6f04f110(5)`→`FUN_6f17bd00` 查基 SLK 父行；callers 双通道 1:1 恰 4 站＝
//!   四型别查询核唯一共用继承步进体 {`6f68f400` float,`6f68f690` int,`6f68f920` str,
//!   `6f68fbf0` out-ptr}）＋`FUN_6f690420`(int)/`FUN_6f690d20`(str) 92B 逐指令对称
//!   孪生对（20B 键 `{bswap32(p1),p2,p4,p3,0}`，callers 严格 7+7 对称）＋底层读核
//!   `FUN_6f6d0260` 93B 未命中含 **`'maxl'`(0x6d61786c) 特判门**（`vt+0x18()∈{4
//!   Ability,6 Upgrade}`→`vt+0x4(*key)`，否则 `FUN_6f6cdf50`）＝㉖段③「`"maxlevel"`
//!   求和」链尾自定义表兜底读法定谳＋**②六件未在档容器深体全闭＋两件三通道死函数＋
//!   `FUN_6f251000` 动作码 `0x50` 精化勘正＋`FUN_6f218eb0` 全量 caller 闭环与
//!   `e0245.md:37/101` 勘正＝域界外只登记（`predicates.rs` EV32 承载段同步＝收口
//!   ㉖段沿留②）**＝六容器 {`FUN_6f23dd90` 56B 开启共享视野 type5 耦合同步体（callers
//!   3 站归 `6f1ca1e0` 开局自联盟初始化/`6f280690` 同队互开共享视野）／`FUN_6f24c020`
//!   56B 关闭共享视野 type5 对偶耦合同步体＝三通道闭合零引用死成员方法（与
//!   `FUN_6f248af0` 同类）／`FUN_6f1c1020` 21B `[+0x268]` 局态写器＝三通道闭合零引用
//!   内联残留死壳（等价体已内联至 `6f280340`/`6f1ca1e0`）／`FUN_6f251000` 459B＝
//!   Allies Dialog 联盟变更动作包 `0x50` 处理器〔勘正精化 EV26 `e0340.md:640` 暂标
//!   「观察者换席/共享位重置臂」＝原记录不回改；PE dword 恰 2 站 `6f253650` 注册
//!   （`CL=0x50`）/`6f2537d0` 反注册，紧邻 `0x51→6f251f20` 与 `FUN_6f38dbf0`
//!   `0x000a0050/51` 发送闭环〕／`FUN_6f280340` 823B 开局玩家态旧版兼容初始化体
//!   （唯一 caller `FUN_6f2848d0`，`<0x11dc` 读 `[+0xF0]` OBSERVER 写 `[+0x268]=5`→
//!   `d8a0`）／`FUN_6f1ca1e0` 1265B `CGameWar3` 对局状态重置初始化体（callers 4 站，
//!   type5 自联盟调 `6f23dd90`，尾环 4 中立槽 `[+0x88..0x94]`（`players[12..15]`）写
//!   `[+0x268]=4`→`d8a0`→`[+0x270]=1`）}＋`FUN_6f218eb0` 36B caller 双通道 1:1 恰
//!   4 站 {`6f24d827∈6f24d7b0`,`6f64c5ce∈6f64c5a0`,`6f652803∈6f6527b0`,
//!   `6f65aa7b∈6f65aa20`}＝**勘正 `e0245.md:37/101`「观察者判定依赖」读法**（真观察者
//!   前置门＝`FUN_6f24d7b0@0x6f24d7c1` 读 `[+0xF0]`→`0xfff`，`6f218eb0` 实为 `+0xC8`
//!   type9 `ALLIANCE_SHARED_VISION_FORCED` 位选谓词；原始记录不回改＝`e0245.md` 归其
//!   域窗本窗零触碰）＋`FUN_6f24d8a0` 133B 语义精化（type5|type9 视野共享圈内 0..11
//!   槽全 `[+0x268]!=0`→`[+0x20]|=2` 否则 `&=~2`）。`request_queue.rs`/motion 系＝
//!   EV32 无该域新面＝零改动登记。本节纯登记零行为。
//! ㉘ **EV33 定谳面消费＝总账（WSIM-W30 纯消费注记级 R327〔开工 fetch 后 HEAD
//!   c4fdfe67＝WSIM-EV33 R326 落库提交；台账末节实读 R326＝任务书预判顺延零撞号；
//!   班中 HEAD 前移逐笔现读核归属均零涉本窗触及件〕；单源＝`docs/evidence/e0340.md`
//!   增补二十三①..⑨（EV33 无 `e0250.md` 增补节＝`e0250.md` 本窗零触碰登记）；
//!   零 REA job 零新 E-ID 零行为改动）**＝**①`'maxl'` 门未命中侧双通道全闭＋
//!   `CCustomUpgradeData` vftable 与 `vt+0x4` 孪生体（`economy.rs` EV33 承载段同步
//!   ＝收口 ㉗段①句尾「否则 `FUN_6f6cdf50`」与 ㉖段③「`"maxlevel"` 求和」链尾）**
//!   ＝`FUN_6f6cdf50` 102B 回退体全闭（`[+0x28]` 父库门→`FUN_6f6ddd80(&key,0)` 在场
//!   →递归 `FUN_6f6d0260`；默认路径 `FUN_6f6cd480` id 映射→`vt+0x8`→`FUN_6f6cdfc0`
//!   栈参穿透；caller 双通道 1:1 恰 2 站 {`0x6f6d02a9`,`0x6f6e470c`}＝E8/E9/盘外
//!   dword 三通道）＋`FUN_6f6d0090` 364B 19bb 自定义表查址核全闭（三级 id 查址
//!   `FUN_6f6cc790`/`FUN_6f6cb5e0`＋父库建槽 `FUN_6f6dc120`/`FUN_6f6c9dd0` 映射对＋
//!   字段查址 `FUN_6f6cc580` 24B 步长＋建 0x418B 记录 `FUN_6f6dc190`→返
//!   `idx*0x418+[desc+0x10]`；callers 16 站）＋`FUN_6f6e4700` 69B int 设置器（读-改-
//!   仅变写 `record[+0x10]`＋置脏 `[+0x24]=1`）＋`FUN_6f6cdfc0` 247B 基表值读/应用尾
//!   （`type==0x24` 例外门＋1KB 文本缓冲＋`FUN_6f6de410` 槽号＋`FUN_6f6ce0c0` 型
//!   转换/记录对象 `vt+0x8` 写值）＋`CCustomUpgradeData::vftable=0x6fa4de9c` 三通道
//!   定谳（工厂 asm＋跳转表字节＋getter 返 6；**CCustomData 七族 vtable 常量全表**
//!   {Unit `ddec`/Item `de14`/Destructable `dec4`/Doodad `deec`/Ability `de44`/Buff
//!   `de6c`/Upgrade `de9c`}，Ghidra 工厂伪码 case5/6 源行互换＝字节定谳）＋
//!   `vt+0x4` 孪生体 `FUN_6f6dd7c0`/`FUN_6f6dd780` 56B（键 {id, DAT_6fbed3d0/3cc,
//!   0,0,0}→尾调 `FUN_6f6d0260`；递归有界）＋field 常量装载期定谳
//!   DAT_6fbed3cc=0x76656C61（LSB 先 'alev'）/DAT_6fbed3d0=0x6C766C67（'glvl'）
//!   （writers `FUN_6f017800`/`FUN_6f017a00` 43B＋`.rdata 0x6f950808/80c` 动态 init
//!   表槽；文件像 0＝`.data` 虚尾 E-0269 先例同型）＋`vt+0x18` getter 三件（Upgrade
//!   `FUN_6f6962b0` 返 6/Ability `FUN_6f696250` 返 4/Unit `FUN_6f6962a0` 恒 0）＝门
//!   `∈{4,6}` 语义逐字节钉死（Unit 侧不可达）＋`vt+0x8` 懒单例访问器
//!   {`0x6f695cc0`→`FUN_6f7062d0`, `0x6f695c60`→`FUN_6f700560`}（`Ordinal_401`
//!   (0x224, WEUtilities.cpp) 分配 548B→ctor `FUN_6f6c05f0`/`FUN_6f6bf480`）＝
//!   **语义总收口：'maxl' 门＝maxlevel 请求→能力 Levels/升级 Growth Levels 实存
//!   字段转译闭环**。**②域界外只登记**＝R326 沿留①②③维持（`FUN_6f6cdfc0` 依赖族
//!   六件 {`FUN_6f6e6090`,`FUN_6f6c62f0`,`FUN_6f6cdb70`,`FUN_6f6cae10`,
//!   `FUN_6f6de410`,`FUN_6f6ce0c0`}＋元数据库单例 ctor 两件 {`FUN_6f6c05f0`,
//!   `FUN_6f6bf480`}＋`FUN_6f6e1740` 等值短路支＋4CC 键双约定对合〔LSB 先机器形 vs
//!   'maxl' MSB 先字面；SLK 列 intern 取序归 E-0229 解析域〕）＝证据侧按需项本窗只
//!   登记不消费（详目见台账 R326 节沿留移交）。`predicates.rs`/`request_queue` 系
//!   （第四轮拆分后 `world_sim_sub/request_queue/` 子模块群）/motion 系＝EV33 无该域
//!   新面＝零改动登记。本节纯登记零行为。
//! ㉙ **EV35 定谳面消费＝勘正两笔＋依赖族沿留清账（WSIM-W31 消费注记级 R336〔开工
//!   fetch 后 HEAD 3a4ca383＝MENU-W30 R245 落库提交；台账末节实读 R335＝本窗顺延
//!   取号 R336 零撞号；零 REA job 零新 E-ID 零行为改动〕，2026-12-14；单源＝
//!   `economy.rs` EV35 承载段（细目单源）＋`docs/evidence/e0340.md` 增补二十四
//!   ①..⑨／增补二十五①..⑨）**＝上段㉘②「R326 沿留①②③维持」的 `FUN_6f6cdfc0`
//!   依赖族六件＋元数据库单例 ctor 两件＋`FUN_6f6e1740` 等值支自此全闭清账；
//!   勘正两件＝`FUN_6f6c62f0`「有效门」→**类型 id→基类旗读**／`FUN_6f6e6090`
//!   「显示名读封装」→**字段类型名读封装**（`FUN_6f6cc910` 遍历 74 项 WE 字段
//!   类型名表 [0x6fa51248,0x6fa515c0) 12B×74＝增补二十五①②⑨，机制字节不变）；
//!   「等值短路」记法勘正＝覆盖冗余即回收（增补二十四⑧⑨）；EV33③「4CC 键」
//!   串化半闭＝INI 分节模型定谳（节=对象 4CC 串、键=canonical 字段名→
//!   `FUN_6f6cdf00` 双支 6f18b030/6f701dd0＝增补二十五⑤⑥；SLK 列 intern 取序
//!   仍归 E-0229 维持）。七记录类 DB getter 钉值表落 `objdata.rs`
//!   `DB_GETTER_PINS`＋契约测试 `objdata_e0229::db_getter_pins_ev35_seven_record_db`
//!   （同窗交叉互锁）。本节纯登记零行为。

use std::collections::BTreeMap;

pub mod appearance;
pub mod movement;
pub mod pool_events;
pub mod predicates;
pub mod provider_publish;
mod registry;
pub mod state;

pub use registry::UNIT_ATTRS_NATIVES;

/// E-0318 140 名有序表 sha1（静态探针 Q1-04）。
pub const UNIT_ATTRS_NAMES_SHA1: &str = "8b8277e126580af12b3e048166cf83fe8e12a621";
/// E-0318 140 名 `name=fn` 钉址表 sha1（静态探针 Q1-07）。
pub const UNIT_ATTRS_VA_SHA1: &str = "ab92099013d490ab0db36a3f4538c770f8eb0f98";

/// CUnit `+0x0c` 4CC 魔数（tag 校验体 11 个共用）。
pub const UNIT_TAG_MAGIC: u32 = 0x2b61_676c;
/// `GetUnitFacing` 弧度→度板载常量（`0x6fb59460`，T17）。
pub const RAD2DEG: f32 = 57.29578;
/// `SetUnitFacing` / `PlaceRandomUnit` / `RestoreUnit` 度→弧度板载常量（`0x6fb5943c`，T17）。
pub const DEG2RAD: f32 = 0.0174533;
/// `SetUnitFlyHeight` `<= 0.0` 夹取下界常量（`0x6fb5939c`，T05）。
pub const FLY_HEIGHT_CLAMP_MIN: f32 = 0.01;
/// `GetUnitDefaultMoveSpeed` 基值（`0x6f64d5f0` 300.0，E-0318 ②）。
pub const DEFAULT_MOVE_SPEED_BASE: f32 = 300.0;
/// 单位池句柄基址（独立于 `ITEM_HANDLE_BASE=0x2F00_0000`、`ITEMPOOL_HANDLE_BASE=0x2F10_0000`）。
pub const UNITPOOL_HANDLE_BASE: i32 = 0x2F20_0000;
/// 枚举过滤 ctx 槽号（E-0318 V3/K-7：槽 7，与 E-0263 FilterUnitEvent 槽 7 互证）。
pub const CTX_FILTER_SLOT: i32 = 7;

/// E-0318 关键门址、内核址与常量址钉（Game.dll ImageBase `0x6f000000`）。
pub mod unit_attrs_va {
    pub const GATE_UNIT: u32 = 0x6f1d_1550;
    pub const GATE_UNIT_TAG: u32 = 0x6f03_7350;
    pub const GATE_GROUP: u32 = 0x6f1c_fb10;
    pub const GATE_FORCE: u32 = 0x6f1c_f750;
    pub const GATE_LOCATION: u32 = 0x6f1d_0010;
    pub const GATE_PLAYER: u32 = 0x6f1d_03d0;
    pub const GATE_RECT: u32 = 0x6f1d_0790;
    pub const GATE_REGION: u32 = 0x6f1d_12d0;
    pub const GATE_POOL: u32 = 0x6f1d_1690;
    pub const GATE_WIDGET: u32 = 0x6f1d_17d0;
    pub const GATE_CACHE: u32 = 0x6f1c_f890;
    pub const GATE_BOOLEXPR: u32 = 0x6f1c_ec10;

    pub const SOFT_MUL: u32 = 0x6f05_27e0;
    pub const CONST_RAD2DEG: u32 = 0x6fb5_9460;
    pub const CONST_DEG2RAD: u32 = 0x6fb5_943c;
    pub const CONST_FLY_MIN: u32 = 0x6fb5_939c;
    pub const CONST_ZERO_BSS: u32 = 0x6fbb_81d4;

    pub const POS_BUILD_VEC: u32 = 0x6f03_b720;
    pub const POS_DIRECT_WRITE: u32 = 0x6f03_b630;
    pub const MOVE_INTERRUPT: u32 = 0x6f66_2cc0;
    pub const FACING_APPLY: u32 = 0x6f03_d5c0;
    pub const FLY_HEIGHT_SET: u32 = 0x6f67_af50;
    pub const PATHING_OFF_HELPER: u32 = 0x6f03_da80;
    pub const UNIT_STATE_CONVERT: u32 = 0x6f66_9b40;
    pub const PAUSE_TRUE: u32 = 0x6f67_a040;
    pub const PAUSE_FALSE: u32 = 0x6f67_a090;
    pub const PAUSE_TAIL: u32 = 0x6f35_99f0;
    pub const CONSTRUCTION_PROGRESS: u32 = 0x6f47_1810;
    pub const SUSPEND_DECAY_TAIL: u32 = 0x6f66_07d0;
    pub const FOOD_OWNER_STATE: u32 = 0x6f66_8890;
    pub const FOOD_MADE_TAIL: u32 = 0x6f66_2900;
    pub const FOOD_USED_TAIL: u32 = 0x6f66_2960;
    pub const FOOD_DELTA_COMMIT: u32 = 0x6f23_dac0;
    pub const RESET_COOLDOWN_TAIL: u32 = 0x6f47_1690;
    pub const TIMED_LIFE_FN: u32 = 0x6f1f_a950;
    pub const TIMED_LIFE_APPLY: u32 = 0x6f46_e1f0;
    pub const PLAYER_FROM_SLOT: u32 = 0x6f1c_3330;

    pub const MODEL_FETCH: u32 = 0x6f6a_0ad0;
    pub const INDICATOR_CTX: u32 = 0x6f34_f3a0;
    pub const INDICATOR_ADD: u32 = 0x6f36_4120;
    pub const COLOR_SET_HANDLE: u32 = 0x6f6a_1200;
    pub const COLOR_NOTIFY_TAIL: u32 = 0x6f35_99b0;
    pub const SCALE_SET: u32 = 0x6f18_ed50;
    pub const ANIM_COMMON_CORE: u32 = 0x6f1f_7280;
    pub const ANIM_BY_INDEX: u32 = 0x6f18_6820;
    pub const POINT_VALUE_TAIL: u32 = 0x6f67_3a80;
    pub const INVENTORY_PRED: u32 = 0x6f65_18d0;
    pub const INVENTORY_SIZE_TAIL: u32 = 0x6f66_dfe0;

    pub const TYPE_MASK_TABLE: u32 = 0x6f96_6448;
    pub const BUFF_REMOVE_CORE: u32 = 0x6f47_13d0;
    pub const ALARM_ATTR_QUERY: u32 = 0x6f3f_7ef0;
    pub const SLEEP_ATTR_QUERY: u32 = 0x6f4f_7900;
    pub const SLEEP_PERM_ATTR_QUERY: u32 = 0x6f4f_7b30;
    pub const SLEEP_ATTR_APPLY: u32 = 0x6f47_1160;
    pub const SLEEP_ADD_TAIL: u32 = 0x6f4e_3a00;
    pub const SLEEP_PERM_TAIL: u32 = 0x6f4e_3a60;
    pub const GROUP_ADD_UNIT: u32 = 0x6f20_9ef0;
    pub const GROUP_REMOVE_UNIT: u32 = 0x6f22_70f0;
    pub const ACQUIRE_RANGE_GET: u32 = 0x6f66_6a20;
    pub const EVENT_PUMP: u32 = 0x6f1e_5d90;
    pub const RESTORE_UNIT_CORE: u32 = 0x6f22_7cb0;
    pub const PLACE_RANDOM_CORE: u32 = 0x6f22_2910;

    // E-0318 增补一 V2/V3/V5/V6 深层体与 ctx 通道（Q2/Q3 真字节）。
    pub const DETECT_CORE: u32 = 0x6f66_e3b0;
    pub const CTX_GET: u32 = 0x6f1c_3200;
    pub const HANDLE_REGISTER: u32 = 0x6f26_51d0;
    pub const CTX_SLOT_PUSH: u32 = 0x6f26_b980;
    pub const CTX_SLOT_TOP: u32 = 0x6f26_b670;
    pub const CTX_SLOT_POP: u32 = 0x6f26_b710;
    pub const SHOW_COLLECT: u32 = 0x6f63_4510;
    pub const SHOW_REGISTRY: u32 = 0x6fbe_40a8;
    pub const SHOW_RELEASE: u32 = 0x6f12_05ce;
    pub const UNIT_NAME_RESOLVE: u32 = 0x6f21_4680;
    pub const RESTORE_REBUILD: u32 = 0x6f22_7cf0;
    pub const RALLY_KEY: u32 = 0x6f3f_8250;
    pub const RALLY_OBJ: u32 = 0x6f46_f440;
    pub const RALLY_REF: u32 = 0x6f3f_a1f0;
    pub const RALLY_VALID: u32 = 0x6f03_7810;
    pub const POOL_THRESHOLD: u32 = 0x6f88_06a0;
    pub const FOG_CELL: u32 = 0x6f1c_e680;
    pub const FOG_CORE: u32 = 0x6f1e_7e70;
}

/// E-0340EV2 ④：A1/A2 宿主翻正（CUnit/记录域生命周期四体定谳）。
pub mod unit_lifecycle_va {
    /// `FUN_6f643580` ＝ CUnit ctor（CSelectable::vftable→CUnit::vftable；
    /// `[0x92]/[0x93]=0` 出生零 init＋`[0x94]/[0x95]=−1` 哨兵对）＝2 站。
    pub const CUNIT_CTOR: u32 = 0x6f64_3580;
    /// `FUN_6f64e810` ＝ objdb 单位类型记录装载体（SLK 四源门
    /// {4=Balance,3=Weapons,2=Abilities,1=UI}；缺串 `"Unit '%s' missing from
    /// SLKs: %s%s%s%s"`；targType&0x1e→record[0x6d]；+0x380 分词双遍）＝4 站
    /// （**对象＝记录非 CUnit 实例——A2 翻正**）。
    pub const OBJDB_UNIT_RECORD_LOADER: u32 = 0x6f64_e810;
    /// `FUN_6f682b00` ＝ CUnitDatabase ctor（RTTI 直名；记录带 stride init
    /// `[0x91]=−1` 哨兵）＝4 站记录带 init（A2 翻正）。
    pub const CUNIT_DATABASE_CTOR: u32 = 0x6f68_2b00;
    /// `FUN_6f66f310` ＝ CUnit 存档流装载体（`CSaveGame.h` 路径串×2；
    /// +0x248/+0x24c 从存档流读入 `in_ECX[0x92]/[0x93]`；stat keys
    /// 0x80234..0x80258 置 0x400＋版本门 0x1784 加载 0x80319..0x80328）＝2 站。
    pub const CUNIT_SAVE_STREAM_LOADER: u32 = 0x6f66_f310;
    /// `FUN_6f66c930` ＝ CUnit 初始化器（A1 原样记法维持；
    /// R141/UANIM-EV4 §(六)）——位串写站＝记录拷贝侧。
    pub const CUNIT_INITIALIZER: u32 = 0x6f66_c930;
}

/// E-0340EV2 ②：FUN_6f653220＝CUnit 类型替换（morph/Chaos）实现体定谳
/// （callers 12 站全 ability/order 域 0x6f4a/0x6f4e/0x6f52/0x6f57/0x6f58/
/// 0x6f60/0x6f62；代表站体级门见 [`morph_chain_va::MORPH_CALLER_REPRESENTATIVE`]）。
pub mod morph_chain_va {
    /// `FUN_6f653220` ＝ 类型替换实现体。门＝`param_1==[CUnit+0x30]` 直退
    /// （in_ECX＝CUnit：`[8]`=+0x20 旗／`[0x17]`=+0x5c 旗字／`[0xc]`=+0x30
    /// 类型 fourCC）。序＝①读旧 byte[+0x248]{bit0x10→FUN_6f67ff30(1)＝thunk
    /// 6f35a250／bit0x40→FUN_6f680380(1)＝thunk 6f35a270}→②旧类型 supply
    /// 调整→③记录 getter 族→栈结构→④逐域拷贝（+0x248←struct+0x5c；
    /// +0x24c←FUN_6f67c110(struct+0x78)＝targType&0x1e；+0x2f8/0x2fc 两 float
    /// ＝相等门选回调 FUN_6f64c6a0/6f64c780——精名沿留）→⑤AUAbilReplaceInfo
    /// 能力替换清单＋'AInv' 快表重查→⑥hero 型门（fourCC 高字节∈['A','Z']
    /// 0x1a 窗；hero 臂 FUN_6f50b930/FUN_6f26c800）→⑦选择/声音/HUD 刷新→
    /// ⑧FUN_6f1c3330([单例+0x28])→[P+0x34]≠0→FUN_6f274330(1)→⑨新
    /// byte[+0x248]&0x40→FUN_6f680380(0)。
    /// E-0340EV 增补七 ④ 全形精化（伪码 763 行在库 e0340g＋asm 在库 e0340x；
    /// 增补二②九步序→全形）：SEH 保护体（ExceptionList/handler 0x6f927c37/
    /// FUN_6f050a40 尾）；门 `param_1==in_ECX[0xc]`（CUnit+0x30 类型 fourCC）
    /// 直退；`DAT_6fbe4238` 单例；FUN_6f65aea0(local_1b4) 记录装载失败即退；
    /// 现行玩家名门（FUN_6f3247b0/thunk_FUN_6f0516f0/Ordinal_509）→
    /// FUN_6f051310(0) 释放臂；vt+0x98()+FUN_6f64c1e0(0,0)+FUN_6f677000([CUnit
    /// +0x30])+FUN_6f6ad4e0 预刷新；[0x81..0x84] 模型/缩放槽三虚调用换装+
    /// in_ECX[0x7f]←local_148；hero 门 `([CUnit+0x30]>>0x18)−0x41<0x1a`∧
    /// param_4→FUN_6f03b030(&DAT_6fbb81d4)/FUN_6f03ae60+FUN_6f652fa0 臂；
    /// struct→CUnit 拷贝带 {+0x8a←local_12c, FUN_6f667780→+0x8b, +0x8c..0x8e,
    /// FUN_6f6679b0→+0x8f, FUN_6f64d430, +0x37 vt 调, +0x39, **+0x92←
    /// 分类位和（CUnit+0x248）, +0xbe/+0xbf←两 float（CUnit+0x2f8/0x2fc）**}；
    /// FUN_6f6714d0→vt[0x34]+FUN_6f66eec0→vt[0x2b]+FUN_6f67c110（targType
    /// 条件 setter＝+0x24c）；[CUnit+0x5c] 旗字位操作 {0x1000/0x200/
    /// 0x20000000/0x10000/0x80000/0x100 按局部旗}+FUN_6f186f80(hero?)；
    /// vt+0x164/0x160/0x15c 链；FUN_6f32df80 选区门→+0x17&=~0x10000+
    /// vt+0x14c(0,1)+vt+0x148(1,1,1)；**AUAbilReplaceInfo 块**＝'AInv' 快表
    /// 重查（FUN_6f53b560/FUN_6f46f440）空则 attack-type getter FUN_6f668e40
    /// switch 六臂 {1→FUN_6f63e490, 2→FUN_6f63ea40, 3→FUN_6f63ed80,
    /// 4→FUN_6f63e8a0, 0xb→FUN_6f63e700, 默认→FUN_6f63e7d0}→vt+0x84+
    /// FUN_6f46dd80；选区两轮（FUN_6f326790/6f325f80/6f3267d0/6f325fc0＋
    /// FUN_6f6ace60 门）→FUN_6f63eb10/6f63ee50 vt+0x84 或 FUN_6f471160；
    /// FUN_6f57b700/FUN_6f46f440；FUN_6f63e630 vt+0x308/FUN_6f5e1740(float 门)/
    /// FUN_6f47f380 安装或 FUN_6f471160；两行 0x2c 步长栈表转装（aiStack_11c→
    /// local_2c4 2×0x68）→FUN_6f63e2f0 vt+0x308 或 FUN_6f47f380；
    /// FUN_6f50b1d0/FUN_6f46f440+vt+0x1c+FUN_6f02fbf0 引用计数臂；hero 臂
    /// FUN_6f50b930(in_ECX,&local_214)+FUN_6f26c800+FUN_6f50e1f0；**屏计数门
    /// FUN_6f76e3d0()≥6000 跳 hero 视觉**；param_8==0 臂＝快表安装
    /// （FUN_6f53b6f0/FUN_6f46f440→FUN_6f696330→FUN_6f4280e0 vt+0x80(&local_1cc)
    /// +FUN_6f685f70）/else 臂＝AUAbilReplaceInfo 数组构建 {local_1e0[0xd] 项+
    /// FUN_6f53b6f0 项+FUN_6f3f8250 项→FUN_6f50c690 扩容→FUN_6f509e60(
    /// &local_1cc)+FUN_6f6777d0(&local_1cc,local_3c)+Ordinal_403(free, tag
    /// `s___AUAbilReplaceInfo___6fb9b81c`)}；FUN_6f3d9270；FUN_6f4f7900/
    /// FUN_6f46f440→FUN_6f652840 门→FUN_6f4e3a00；FUN_6f6aa8e0；
    /// `FUN_6f668e40()==10 ∧ [CUnit+0x58]==0xf`→+0x17|=0x80000；FUN_6f03eac0
    /// 门→[CUnit+0x20]|=0x1000；FUN_6f666d50(&local_1c8,1)（R254 布点刷新
    /// join）；**0x2f8/0x2fc 尾门**＝local_14c==DAT_6fbb81d4→FUN_6f669ca0+
    /// FUN_6f18ec20+vt+0x1b8+FUN_6f18eb60／else FUN_6f18ecb0(FUN_6f67f540)+
    /// FUN_6f18eb80(LAB_6f67f510)＋**UCOMISS 相等臂 FUN_6f18edb0(FUN_6f64c6a0)/
    /// 不等臂 FUN_6f18edb0(FUN_6f64c780)+FUN_6f677d50**（增补三⑤ asm 锚复核）；
    /// [CUnit+0x5c]&0x100==0→FUN_6f66b7b0+FUN_6f64c1e0(1,0)+FUN_6f67a100(
    /// 0xffffffff)+FUN_6f378570+`FUN_6f1c3330(*(u16*)(DAT_6fbe4238+0x28))`→
    /// [P+0x34]≠0→FUN_6f274330(1)（步⑧ 复核）；FUN_6f66e5f0≠0→FUN_6f67ff30(0)；
    /// 新型 [CUnit+0x248]&0x40→FUN_6f680380(0)（步⑨ 复核）。
    pub const MORPH_TYPE_REPLACE_CORE: u32 = 0x6f65_3220;
    /// `FUN_6f652c80(flag, 新类型id, 旧CUnit)` ＝ 旧类型 supply 调整（D1p）——
    /// 峰值链 join 见 `crate::world_runtime::economy` 档头。
    /// E-0340EV 增补七 ④ 全形精化（asm 在库 e0340t 逐句；增补四位表字节级复核
    /// 全成立）：`ESI=[0x6fbe4238]` 全局单例→`this->vt+0xec()`→**`FUN_6f1c3330(
    /// ECX=单例, 栈=EAX)` 两参形**（增补四「FUN_6f1c3330(this->vt[0xec]())」
    /// 单参记法精化＝单例上下文在 ECX）→EDI=player。参形＝(flag=[EBP+8],
    /// 新类型id=[EBP+0xc]＝653220 之 [CUnit+0x30], 旧 CUnit=[EBP+0x10])；RET 0xc。
    /// 八臂位序（asm 钉）：0x40 跳过型态迁移（JNZ 越过①–④）；①state&0x8→
    /// FUN_6f23e630(player,新id,0)+state&=~0x9；②state&0x10→FUN_6f249350(新id)
    /// +&=~0x12；③flag&0x1→FUN_6f24d520(旧CUnit,flag&0x20)+|=0x9；④flag&0x2→
    /// FUN_6f23ddd0(旧CUnit,flag&0x20)+|=0x12；flag&0x1000→整段食物记账跳过；
    /// ⑤state&0x800（撤销计使用）→`FUN_6f662900(`**新类型id**`)` NEG→P+0x80
    /// 格 stat−→FUN_6f039900→**[P+0x248] 峰值 max 复核**＋pend|=0xc00；
    /// ⑥flag&0x100（计占用）→`FUN_6f662960(`**旧CUnit**`)`→FUN_6f23dac0(
    /// player,+)＋pend|=0x300；⑦state&0x200（撤销计占用）→FUN_6f662960(新id)
    /// NEG→FUN_6f23dac0(player,−)；⑧flag&0x400（计使用）→`FUN_6f662900(
    /// `**旧CUnit**`)`→P+0x80 格 stat+→FUN_6f039900→[P+0x248] max＋pend|=0xc00；
    /// 尾 `state=(state&~清)|置`。**四食物支源分立＝撤销臂取新类型 id、计账臂
    /// 取旧 CUnit（对称记账）**；减/增两臂均带 [P+0x248] 峰值 max 复核（economy
    /// 档头「减臂同形」字节级复核成立）。
    pub const MORPH_OLD_TYPE_SUPPLY_ADJUST: u32 = 0x6f65_2c80;
    /// `FUN_6f65aea0` ＝ 记录 getter 族装载体（in_EDX=slot→FUN_6f1c3330；
    /// →栈结构；struct+0x5c＝分类位和源／struct+0x78＝targType&0x1e 源）。
    pub const MORPH_RECORD_STRUCT_LOADER: u32 = 0x6f65_aea0;
    /// `FUN_6f67c110` ＝ +0x24c 条件 setter（在档；morph 拷贝站）。
    pub const TARGTYPE_CONDITIONAL_SETTER: u32 = 0x6f67_c110;
    /// `FUN_6f53b6f0` ＝ 'AInv' 快表常量体（morph ⑤ 重查站；
    /// FindAbility 转发 FUN_6f46f440——`attack_gate_hosts` R33 转录同源）。
    pub const AINV_QUICKTABLE_FOURCC: u32 = 0x6f53_b6f0;
    /// `FUN_6f4e2c00` ＝ callers 12 站代表站（订单体；`[this+0xdc]&[+0xd8]` 门
    /// ∧`[unit+0x5c]&0x100==0`→`FUN_6f653220([this+0xe4],0,1,1,1,1,1,0,0,0)`）。
    pub const MORPH_CALLER_REPRESENTATIVE: u32 = 0x6f4e_2c00;
    /// E-0340EV 增补七 ⑤ 两大体结构面（morph 大体＝ability/order 域 0x6f60/
    /// 0x62 宿主直线展开体；单源＝e0340.md 增补七④；asm 逐句＝沿留移交）：
    /// `FUN_6f624090`（7804B 伪码）＝FUN_6f46f440（'AInv' 快查）**×8 直线展开
    /// 零循环**＋`FUN_6f653220(0x1022,…)` ×1＋FUN_6f652c40（第三供给变体）×1
    /// ＋FUN_6f0434f0（取消旗写方）join；`FUN_6f62e960`（7116B 伪码）＝×6＋
    /// `FUN_6f653220(0x1022,…)` ×1＋FUN_6f652c40 ×1＋**FUN_6f044150（五槽缺省
    /// 复合门尾调体）** join＋独有 {FUN_6f62cac0, FUN_6f669be0, FUN_6f5de9c0}；
    /// 两体共享骨架七体 {FUN_6f61ba80, FUN_6f61bd40, FUN_6f4b8810,
    /// FUN_6f4b8c50, FUN_6f4b8990, FUN_6f4b8cf0}＋FUN_6f6a1200/6f6a0ad0+
    /// FUN_6f186f20/186d00/186fc0＋记录 getter 族 {FUN_6f67cf50,674370,673490,
    /// 662d00}+FUN_6f64c1e0/67a100；FUN_6f58a070 代表站旗 0x1040 形＝
    /// `[ability+0x20]|=0x200→[unit+0x5c]&=0xfbffffff→[ability+0x20]&0x100 门→
    /// FUN_6f653220([unit+0xa8],0x1040,1,1,1,1,1,1,this,1)`。
    pub const MORPH_LARGE_BODY_6F624090: u32 = 0x6f62_4090;
    /// `FUN_6f62e960` ＝ morph 大体第二宿主（结构面见
    /// [`MORPH_LARGE_BODY_6F624090`] 档注；FUN_6f044150 尾调的 6f62e960 语境
    /// 精名＝**记录解析 0x20 空门 +0x54 缺省取值体**＝解析-空门-取值缺省
    /// 访问器（E-0340EV 增补八⑦ 定谳；见头注消费节⑪））。
    pub const MORPH_LARGE_BODY_6F62E960: u32 = 0x6f62_e960;
    /// `FUN_6f652c40` ＝ 第三供给变体（两大体各 ×1 join）。E-0340EV 增补八③
    /// 体级定谳＝56B/1 块三步 setter：`ESI=[this+0xdc] 载体`→`CALL
    /// FUN_6f0529d0(ECX=&栈参, EDX=&this+0xe0, 栈=(值,1))`（0x6f05 带分量链
    /// 同族）→`CALL dword ptr [ESI]`（载体 vt+0(value,1)＝内容重建）→
    /// `CALL FUN_6f676600`（刷新臂＝thunk+真身双层，体级 EV18 收账＝增补八③
    /// 「体级沿留」收账；见 [`REFRESH_ARM_THUNK_6F676600`]）→`RET 0x4`；
    /// xrefs 39/callers 37（0x6f49-0x6f69 ability/morph 带 18 个 64KB 带）＝
    /// 「第三供给变体」定谳收窄＝单字段载体置值+刷新体。
    pub const MORPH_THIRD_SUPPLY_VARIANT: u32 = 0x6f65_2c40;
    /// `FUN_6f676600` ＝ 652c40 刷新臂 thunk（E-0340EV 增补九① 体级定谳；
    /// 增补八③「刷新臂体级＝沿留移交 R270」收账）＝thunk_FUN_6f359920：
    /// 体 5B [0x6f676600,0x6f676604)＝`E9 1B 33 CE FF` jmp rel32，目标复算
    /// 0x6f676605+0xFFCE331B=0x6f359920 位级吻合；thunk 引用层 xrefs **70
    /// 站**（与 652c40 xrefs 39/callers 37 两层级分立——39 站调 652c40 体、
    /// 652c40 尾 CALL 本 thunk、thunk 再被 70 站直达含 vtable 进入层）。
    pub const REFRESH_ARM_THUNK_6F676600: u32 = 0x6f67_6600;
    /// `FUN_6f359920` ＝ 刷新臂真身（0x6f35 屏世界帧带；26B/3 块
    /// [0x6f359920,0x6f359939) 两步薄刷新壳）：`PUSH ESI; MOV ESI,ECX`
    /// （this）→`XOR EDX,EDX; XOR ECX,ECX; CALL FUN_6f34f3a0`（取目标，
    /// 实参全零）→`TEST EAX/EAX; JZ→POP/RET`（空门）→`PUSH ESI;
    /// MOV ECX,EAX; CALL FUN_6f355060`（施加刷新，this 作栈参）→
    /// `POP ESI; RET`；callers 恰一站 0x6f512c00（真身直调面）vs thunk 70
    /// 站＝直调站与 thunk 站两通道分立。
    /// E-0340EV 增补十① 收账（增补九①「FUN_6f34f3a0（取目标）/
    /// FUN_6f355060（施加体）体级未开＝沿留按需」闭合；raw ev19-a/b
    /// 在库）＝**刷新臂链全链体级闭** {thunk 6f676600→真身 6f359920→
    /// 取目标 6f34f3a0＋施加 6f355060→尾调 6f355050}：FUN_6f34f3a0＝
    /// **CGameUI 单例访问器**（134B/6 块 SEH；thiscall ECX=构造使能旗/
    /// EDX=销毁旗；`MOV EAX,[0x6fbe6350]` CGameUI 单例槽＝E-0193 事实③
    /// 落位钉 join；无实例且 ECX≠0→分配 0x454B（0x6f120628，
    /// "CGameUI.cpp":0x1aaf PE 钉）→CGameUI ctor 0x6f349fa0 直连＝
    /// R258 闭账注再坐实；尾段 `TEST ESI,ESI; CMOVNZ`＝EDX≠0→单例清
    /// 0 销毁支/EDX==0→存当前实例；刷新臂调用形 `XOR EDX,EDX;
    /// XOR ECX,ECX`＝(0,0) 纯获取支坐实；callers 424 站/27 带＝屏世界
    /// 帧带（0x6f34-3a）＋脚本配置带（0x6f1c-25）双主消费＝全局访问器
    /// 形态）；FUN_6f355060＝**施加体**（30B/3 块：`PUSH [EBP+8]`（宿主
    /// 栈参）→`MOV ESI,ECX`（this=CGameUI）→`CALL 0x6f350c90`→TEST/JZ
    /// 空门→非零 `CALL 0x6f355050`（施加尾调）→`RET 0x4`；callers 恰
    /// 1 站＝0x6f359920 刷新臂真身独占＝「施加体」定谳收窄）。
    pub const REFRESH_ARM_BODY_6F359920: u32 = 0x6f35_9920;
}

/// E-0318 Q2..Q6 五大显式分桶（21 + 14 + 36 + 41 + 28 = 140）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnitAttrBucket {
    Q2Movement,
    Q3State,
    Q4Appearance,
    Q5Predicates,
    Q6PoolEvents,
}

/// 入口句柄门分类（U1 / K-3）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnitGateKind {
    Unit,
    UnitTag,
    LocationThenUnit,
    GroupAndUnit,
    Group,
    Pool,
    PoolAndPlayer,
    Player,
    CacheAndPlayer,
    EventPump,
    FilterSlot,
    None,
}

/// E-0318 权威注册表条目（140 名）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitAttrNativeSpec {
    pub name: &'static str,
    pub fn_va: u32,
    pub bucket: UnitAttrBucket,
    pub gate: UnitGateKind,
    pub tag_checked: bool,
}

/// CUnit `+0x5c` 标志位常量（E-0318 CUnit 偏移表）。
pub mod unit_flags_5c {
    pub const LOADED: u32 = 0x0000_0010;
    pub const DECAY_GUARD_100: u32 = 0x0000_0100;
    pub const DECAY_MASK_C00: u32 = 0x0000_0c00;
    pub const EXPLODED: u32 = 0x0000_2000;
    pub const STRUCTURE: u32 = 0x0001_0000;
    pub const PAUSED: u32 = 1 << 21;
    pub const ROOTED: u32 = 0x0800_0000;
    pub const ILLUSION: u32 = 0x4000_0000;
}

/// CUnit `+0x20`/`+0x60`/`+0x64`/`+0x280` 字段位常量。
pub mod unit_field_bits {
    pub const FLAGS_20_HIDDEN: u32 = 0x0000_0001;
    pub const ATTR_20_BIT7: u32 = 0x0000_0080;
    pub const FLAGS_60_CREEP_GUARD: u32 = 0x0000_0004;
    pub const FLAGS_64_FOOD_ACTIVE: u32 = 0x0000_0200;
    pub const FLAGS_64_FOOD_MASK: u32 = 0x0000_0300;
    pub const FLAGS_280_ALT_ICON: u32 = 0x0000_0200;
}

/// `SetUnitLookAt` 记录项。
#[derive(Debug, Clone, PartialEq)]
pub struct UnitLookAt {
    pub bone: String,
    pub target_unit: i32,
    pub offset: [f32; 3],
}

/// 单单位 E-0318 CUnit 字段面（与 `UnitRecord` 并存）。
#[derive(Debug, Clone)]
pub struct UnitAttrRecord {
    /// CUnit `+0x0c` 4CC 魔数（默认 `0x2b61676c`；置异值用于测试 tag 门拒）。
    pub tag_magic: u32,
    /// CUnit `+0x20`：bit0 = hidden。
    pub flags_20: u32,
    /// CUnit `+0x24`：共享视野玩家位图（E-0259）。
    pub vision_share_24: u32,
    /// CUnit `+0x2c+slot*4`：共享视野引用计数（E-0259）。
    pub vision_share_refs: [u32; 32],
    /// CUnit `+0x60`：bit2 = creep guard。
    pub flags_60: u32,
    /// CUnit `+0x64`：`0x200` 食物占用活跃位 / `0x300` 三态掩码。
    pub flags_64: u32,
    /// CUnit `+0x208`：翼高。
    pub fly_height_208: f32,
    /// `SetUnitFlyHeight` 末次传入速率。
    pub fly_height_rate: f32,
    /// CUnit `+0x27c`：用户自定义整数。
    pub user_data_27c: i32,
    /// CUnit `+0x280`：`0x200` alt icon 位。
    pub flags_280: u32,
    /// CUnit `+0x2d4`：顶点色 ARGB（默认 `0xFFFF_FFFF`）。
    pub vertex_color_2d4: u32,
    /// T13 警觉属性对象（`0x6f3f7ef0`）存在标志与 `+0x20` bit7。
    pub has_alarm_attr: bool,
    pub attr_alarm_flags_20: u32,
    /// T14/T21 睡眠属性对象（`0x6f4f7900`/`0x6f4f7b30`）存在标志与 `+0x20` bit7。
    pub has_sleep_attr: bool,
    pub has_sleep_perm_attr: bool,
    pub attr_sleep_flags_20: u32,
    /// 无敌 / 寻路碰撞 / 腐烂暂停状态。
    pub invulnerable: bool,
    pub pathing: bool,
    pub decay_suspended: bool,
    /// 建造进度（无符号 `0..=100`，T10）。
    pub construction_progress: u32,
    /// 弧度朝向（`vt+0x1c` 读出 / `0x6f03d5c0` 写入）。
    pub facing_rad: f32,
    /// 移动/转向窗/转向速覆写。
    pub move_speed_override: Option<f32>,
    pub prop_window_override: Option<f32>,
    pub turn_speed_override: Option<f32>,
    /// 队伍色 / 缩放 / 动画 / 朝向注视 / 集结点。
    pub team_color: Option<i32>,
    pub scale: [f32; 3],
    pub animation_name: Option<String>,
    pub animation_index: Option<i32>,
    pub animation_rarity_flag: Option<u32>,
    pub queued_animations: Vec<String>,
    pub animation_props: Vec<(String, bool)>,
    /// 单位动画标签表 `unit+0x2e0[]`（E-0332 事实①②；初值 `[0]`——CUnit 尾段初始化 `FUN_6f67f060`：`+0x2d8=1`）。
    pub anim_tags: Vec<u32>,
    /// 对象数据 `animProps` 词 id（型别记录 `[unit+0x30]`+0x100／+0x104 的显式输入镜像；装载来源未取证——
    /// E-0332 未决 2；缺省空）。
    pub anim_props: Vec<u32>,
    pub look_at: Option<UnitLookAt>,
    pub rally_point: Option<[f32; 2]>,
    pub rally_unit: Option<i32>,
    /// 救援状态。
    pub rescuable_by: BTreeMap<i32, bool>,
    pub rescue_range: Option<f32>,
    /// 商店单单位库存与槽位容量。
    pub stock_units: BTreeMap<i32, (i32, i32)>,
    pub type_slots: Option<i32>,
    /// 显式注册单位显示名（用于 `GetUnitName`；未注入时不捏造）。
    pub unit_name_override: Option<String>,
    /// 显式注入的 buff 计数（用于 `UnitCountBuffsEx` / `UnitHasBuffsEx` 测试与上层接入）。
    pub buff_count_override: Option<i32>,
    /// CUnit `+0x33` 主类字母（E-0318 V1；未注入时由 `unit_id >> 24` 派生）。
    pub main_class_byte: Option<u8>,
    /// `0x6f66e3b0` 侦测位图（显式输入；`IsUnitDetected` 按玩家字节测位，E-0318 V2）。
    pub detected_players: u32,
    /// `ShowUnit` 第一趟元素表（`0x6f634510` 收集面，E-0318 V5）。
    pub show_elements: Vec<i32>,
    /// `ShowUnit` 第二趟注册表侧元素表（`0x6fbe40a8` 复验面，E-0318 V5）。
    pub show_registry_elements: Vec<i32>,
    /// CUnit `+0xb4`：生命属性发布节点句柄（E-0264 增补⑥；0=未建）。
    pub life_attr_node: u32,
    /// CUnit `+0xd8`：法力属性发布节点句柄（E-0264 增补⑥；0=未建）。
    pub mana_attr_node: u32,
}

impl Default for UnitAttrRecord {
    fn default() -> Self {
        Self {
            tag_magic: UNIT_TAG_MAGIC,
            flags_20: 0,
            vision_share_24: 0,
            vision_share_refs: [0; 32],
            flags_60: 0,
            flags_64: 0,
            fly_height_208: 0.0,
            fly_height_rate: 0.0,
            user_data_27c: 0,
            flags_280: 0,
            vertex_color_2d4: 0xFFFF_FFFF,
            has_alarm_attr: true,
            attr_alarm_flags_20: 0,
            has_sleep_attr: true,
            has_sleep_perm_attr: true,
            attr_sleep_flags_20: 0,
            invulnerable: false,
            pathing: true,
            decay_suspended: false,
            construction_progress: 0,
            facing_rad: 0.0,
            move_speed_override: None,
            prop_window_override: None,
            turn_speed_override: None,
            team_color: None,
            scale: [1.0, 1.0, 1.0],
            animation_name: None,
            animation_index: None,
            animation_rarity_flag: None,
            queued_animations: Vec::new(),
            animation_props: Vec::new(),
            anim_tags: vec![0],
            anim_props: Vec::new(),
            look_at: None,
            rally_point: None,
            rally_unit: None,
            rescuable_by: BTreeMap::new(),
            rescue_range: None,
            stock_units: BTreeMap::new(),
            type_slots: None,
            unit_name_override: None,
            buff_count_override: None,
            main_class_byte: None,
            detected_players: 0,
            show_elements: Vec::new(),
            show_registry_elements: Vec::new(),
            life_attr_node: 0,
            mana_attr_node: 0,
        }
    }
}

/// 显式输入型别对象 `[+0x30]` 数据面（未加载 SLK 时缺省返回 0 / 基值）。
#[derive(Debug, Clone)]
pub struct UnitTypeDataFace {
    pub point_value: i32,
    pub food_made: i32,
    pub food_used: i32,
    pub base_level: i32,
    pub race_id: i32,
    pub default_move_speed: f32,
    pub hero_move_speed_bonus: f32,
    pub default_fly_height: f32,
    pub default_prop_window: f32,
    pub default_turn_speed: f32,
    pub default_acquire_range: f32,
    /// 型别对象 `+0x248` 分类掩码（`IsUnitIdType` 掩码臂；显式输入，缺省 0，E-0318 V2）。
    pub class_bits_248: u32,
}

impl Default for UnitTypeDataFace {
    fn default() -> Self {
        Self {
            point_value: 0,
            food_made: 0,
            food_used: 0,
            base_level: 0,
            race_id: 0,
            default_move_speed: DEFAULT_MOVE_SPEED_BASE,
            hero_move_speed_bonus: 0.0,
            default_fly_height: 0.0,
            default_prop_window: 0.0,
            default_turn_speed: 0.0,
            default_acquire_range: 0.0,
            class_bits_248: 0,
        }
    }
}

/// 单位池对象（`CreateUnitPool` / `DestroyUnitPool` / `UnitPool{Add,Remove}UnitType`）。
#[derive(Debug, Clone, PartialEq)]
pub struct UnitPoolRecord {
    pub handle: i32,
    pub entries: Vec<(i32, f32)>,
    pub destroy_requested: bool,
}

/// 统一事件泵槽（E-0318 ⑥：`0x6f1e5d90` 19 名事件取值；过滤单位改走 ctx 槽 7，V3）。
#[derive(Debug, Clone, Default)]
pub struct UnitEventPump {
    pub active: bool,
    pub slots: BTreeMap<String, i32>,
}

/// 动画请求载荷（E-0332 契约 3／⑨：JASS 动画 native 交请求体的输入形——媒体在场侧
/// `world_runtime::unit_anim` 解析候选）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimRequest {
    /// 请求 id 向量（共核＝JASS 侧分词 id〔表外词取 4〕后接对象数据 animProps 词；槽重发＝标签表快照）。
    pub ids: Vec<u32>,
    /// 请求旗（`SetUnitAnimation` 0／`QueueUnitAnimation` 2／`SetUnitAnimationWithRarity` 稀有度旗 0x10／0x20）。
    pub flag: u32,
    /// 按索引请求的序列号（`SetUnitAnimationByIndex`；记录首 id −2、越界丢弃）。
    pub index: Option<u32>,
    /// 是否经 CUnit 槽 `+0x8c` 进入（主标签重发：标签表已被本调用改写）；假＝共核直交请求体、不写标签表。
    pub via_unit_slot: bool,
}

/// 单位初始化写入的来源面快照（`FUN_6f66c930`；R141/UANIM-EV4 §(六) 勘正读法）。
/// 产品侧 init 块/类型表项无承载＝登记时显式交入；**缺省零＝安全近似非真值**
/// （块+0x184/0x188＝帧栈残留拷贝——R141 静态定谳填充站零；块+0x6c 真值＝`FUN_6f65b3c0(记录)`
/// 类型表项，深体未转录＝显式输入沿留）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UnitBirthInit {
    /// init+178 的能力在创建时追加 alternate（E-0336，CAbilityRoot）。
    pub rooted: bool,
    /// init 块 `+0x184`（→ `[unit+0x2f8]`）。
    pub block_184: f32,
    /// init 块 `+0x188`（→ `[unit+0x2fc]`）。
    pub block_188: f32,
    /// **init 块 `+0x6c`**（→ `[unit+0x1fc]`；站 0x6f66cda7..cdac）＝`FUN_6f65b3c0(记录)`
    /// 返回值（类型表项——R141 勘正「移动记录+0x6c」读法；后续选择子链＝
    /// `unit_anim::switch::side_type_selector`→`movement_record_apply_slot`）。
    pub block_6c: u32,
    /// `[unit+0x280]` bit4（`FUN_6f679fd0(记录)`）。
    pub bit4_set: bool,
}

/// 出生→站立待施加的登记载荷（创建站→呈现宿主桥；E-0336 增补（一）：
/// 凡经共享建单位体 `FUN_6f65a140` 的创建路径都在初始化体尾段触发出生→站立(record, birth=1, ubersplat=1)——
/// 站 `0x6f66ceb9`）。与 [`AnimRequest`] 分立：出生→站立不是 JASS 动画 native 语义，加字段会改既有契约形
/// 与全部构造点（UANIM-W4 消费注记二「请求桥二选一」＝并列生命周期请求队列）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UnitBirthStandPending {
    /// 初始化写入来源面（同体 `FUN_6f66c930` 的写方，随出生→站立同站登记）。
    pub init: UnitBirthInit,
}

/// 边界调用事件记录（保留原版调用序与载荷，供诊断与单测对拍）。
#[derive(Debug, Clone, PartialEq)]
pub enum UnitBoundaryEvent {
    InterruptMove {
        unit: i32,
        arg: i32,
    },
    MoveOrder10 {
        unit: i32,
        x: f32,
        y: f32,
        args: [i32; 8],
    },
    DirectPosWrite {
        unit: i32,
        x: f32,
        y: f32,
        z: f32,
    },
    SetFacing {
        unit: i32,
        rad: f32,
        flag: i32,
    },
    SetFlyHeight {
        unit: i32,
        clamped_height: f32,
        rate: f32,
        selector: i32,
    },
    SetPathing {
        unit: i32,
        flag: bool,
    },
    SetLife {
        unit: i32,
        life: f32,
    },
    SetInvulnerable {
        unit: i32,
        flag: bool,
    },
    PauseUnit {
        unit: i32,
        flag: bool,
    },
    ConstructionProgress {
        unit: i32,
        clamped: u32,
    },
    SuspendDecay {
        unit: i32,
        suspend: bool,
        dispatched_msg: Option<u32>,
    },
    FoodDelta {
        unit: i32,
        owner_slot: i32,
        delta: i32,
    },
    DamagePoint {
        unit: i32,
        deferred: bool,
        delay: f32,
        radius: f32,
        x: f32,
        y: f32,
        amount: f32,
        attack: bool,
        ranged: bool,
        attack_type: i32,
        damage_type: i32,
        weapon_type: i32,
    },
    DamageTarget {
        unit: i32,
        target_widget: i32,
        amount: f32,
        attack: bool,
        ranged: bool,
        attack_type: i32,
        damage_type: i32,
        weapon_type: i32,
    },
    VertexColorNotify {
        unit: i32,
        argb: u32,
    },
    AddIndicator {
        unit: i32,
        argb: u32,
    },
    SetColor {
        unit: i32,
        color_id: i32,
    },
    SetScale {
        unit: i32,
        x: f32,
        y: f32,
        z: f32,
    },
    Animation {
        unit: i32,
        queued: bool,
        name: Option<String>,
        index: Option<i32>,
        rarity_flag: u32,
    },
    AnimationProperty {
        unit: i32,
        prop: String,
        add: bool,
    },
    /// 动画请求载荷（E-0332 契约 3／⑨；模型无关——媒体在场侧解析候选）。
    AnimRequest {
        unit: i32,
        request: AnimRequest,
    },
    LookAt {
        unit: i32,
        bone: String,
        target_unit: i32,
        offset: [f32; 3],
    },
    ResetLookAt {
        unit: i32,
    },
    ShowUnit {
        unit: i32,
        show: bool,
    },
    StockOp {
        unit: Option<i32>,
        unit_id: i32,
        current: i32,
        max: i32,
        remove: bool,
    },
    TypeSlots {
        unit: i32,
        slots: i32,
    },
    RemoveBuffs {
        unit: i32,
        stack_args: [i32; 9],
    },
    SleepOp {
        unit: i32,
        perm: bool,
        flag: bool,
        tail_va: Option<u32>,
    },
    WakeUp {
        unit: i32,
        arg0: i32,
        arg1: i32,
    },
    GroupEnumBoundary {
        group: i32,
        kind: &'static str,
        count_limit: Option<i32>,
    },
    RestoreUnitRequest {
        cache: i32,
        mission_key: String,
        key: String,
        stored_unit: i32,
        player_slot: i32,
        x: f32,
        y: f32,
        z: f32,
        facing_rad: f32,
    },
    PlaceRandomUnitRequest {
        pool: i32,
        player_slot: i32,
        x: f32,
        y: f32,
        facing_rad: f32,
    },
    Rescuable {
        unit: i32,
        player_slot: i32,
        flag: bool,
    },
    RescueRange {
        unit: i32,
        range: f32,
    },
    PlayerUnitsOwnerRequest {
        player_slot: i32,
        new_owner: i32,
    },
    TimedLifeAdjacent {
        unit: i32,
        buff_id: i32,
        duration: f32,
        food_delta: Option<i32>,
    },
}

/// T01–T27 真字节向量调用步迹（用于对拍原版门→vt→内核顺序与实参）。
#[derive(Debug, Clone, PartialEq)]
pub struct KernelTraceEntry {
    pub site: &'static str,
    pub target_va: u32,
    pub this_handle: i32,
    pub args: Vec<u32>,
}

/// 可选调用步迹记录器（`None` 时零开销，`Some` 时逐跳记录 T01–T27 对拍轨迹）。
#[derive(Debug, Clone, Default)]
pub struct UnitKernelTrace {
    pub steps: Vec<KernelTraceEntry>,
}

impl UnitKernelTrace {
    pub fn push(&mut self, site: &'static str, target_va: u32, this_handle: i32, args: &[u32]) {
        self.steps.push(KernelTraceEntry {
            site,
            target_va,
            this_handle,
            args: args.to_vec(),
        });
    }
}

/// 单位属性子域聚合根（挂在 `TickExecCore` 上）。
#[derive(Debug, Clone)]
pub struct UnitAttrState {
    pub records: BTreeMap<i32, UnitAttrRecord>,
    pub type_data: BTreeMap<i32, UnitTypeDataFace>,
    pub all_stock: BTreeMap<i32, (i32, i32)>,
    pub unit_pools: BTreeMap<i32, UnitPoolRecord>,
    next_pool_handle: i32,
    pub event_pump: UnitEventPump,
    pub events: Vec<UnitBoundaryEvent>,
    pub id_to_string: BTreeMap<i32, String>,
    /// ctx 槽栈（E-0318 V3：槽 7＝枚举过滤顶；`0x6f26b980`/`b670`/`b710`）。
    pub ctx_stacks: BTreeMap<i32, Vec<i32>>,
    /// ctx 对象表登记（`0x6f2651d0` 派生面：句柄 → 对象；V5 集结登记不占槽 7）。
    pub ctx_handles: BTreeMap<i32, i32>,
    /// 出生→站立待施加登记（E-0336 增补（一）创建站→呈现宿主桥；句柄升序——取走即清）。
    pub birth_stand_pending: BTreeMap<i32, UnitBirthStandPending>,
    /// 直调共享建单位体（无尾站）出生→站立待施加登记（E-0336 增补（UANIM-EV6）面②
    /// C-EV6-2＋消费注记五沿留⑤接线，2026-12-09 UNIT-ATTR-AEGM-W）：与
    /// [`Self::birth_stand_pending`] 分立的**并行生命周期队列**（先例＝消费注记二
    /// 「并列生命周期请求队列，非 AnimRequest 族」）——`RestoreUnit`
    /// （`0x6f227d20@0x6f227d92` 直调 `FUN_6f65a140`，无 `FUN_6f630f20` 包装、无尾站
    /// `vt[0x8c](4,0,0)`）等无尾站路径专用。呈现宿主按 `request_birth_stand(&media, true)`
    /// 施加（保持深 2、首帧 `birth(0)`＝E3-2 真字节），**绝不**并入包装路径
    /// `create_station`。句柄升序——取走即清。
    pub direct_birth_stand_pending: BTreeMap<i32, UnitBirthStandPending>,
    /// 可选调用轨迹记录（默认关闭，开启后逐调用记录供 T01–T27 检验）。
    pub trace: Option<UnitKernelTrace>,
}

impl Default for UnitAttrState {
    fn default() -> Self {
        Self::new()
    }
}

impl UnitAttrState {
    pub fn new() -> Self {
        Self {
            records: BTreeMap::new(),
            type_data: BTreeMap::new(),
            all_stock: BTreeMap::new(),
            unit_pools: BTreeMap::new(),
            next_pool_handle: UNITPOOL_HANDLE_BASE + 1,
            event_pump: UnitEventPump::default(),
            events: Vec::new(),
            id_to_string: BTreeMap::new(),
            ctx_stacks: BTreeMap::new(),
            ctx_handles: BTreeMap::new(),
            birth_stand_pending: BTreeMap::new(),
            direct_birth_stand_pending: BTreeMap::new(),
            trace: None,
        }
    }

    pub fn record(&self, unit: i32) -> Option<&UnitAttrRecord> {
        self.records.get(&unit)
    }

    pub fn record_or_default_mut(&mut self, unit: i32) -> &mut UnitAttrRecord {
        self.records.entry(unit).or_default()
    }

    pub fn register_type_data(&mut self, unit_id: i32, data: UnitTypeDataFace) {
        self.type_data.insert(unit_id, data);
    }

    pub fn type_data_of(&self, unit_id: i32) -> Option<&UnitTypeDataFace> {
        self.type_data.get(&unit_id)
    }

    pub fn register_id_string(&mut self, unit_id: i32, name: impl Into<String>) {
        self.id_to_string.insert(unit_id, name.into());
    }

    pub fn set_event_pump_active(&mut self, active: bool) {
        self.event_pump.active = active;
    }

    pub fn set_event_slot(&mut self, native_name: &str, value: i32) {
        self.event_pump.active = true;
        self.event_pump.slots.insert(native_name.to_string(), value);
    }

    pub fn clear_event_pump(&mut self) {
        self.event_pump.active = false;
        self.event_pump.slots.clear();
    }

    /// ctx 句柄登记（`0x6f2651d0(ctx, ref, 0)`：对象取其规范句柄并入对象表）。
    pub fn ctx_register_handle(&mut self, obj: i32) -> i32 {
        self.ctx_handles.insert(obj, obj);
        self.push_trace(
            "ctx_handle_register",
            unit_attrs_va::HANDLE_REGISTER,
            obj,
            &[obj as u32],
        );
        obj
    }

    /// ctx 槽压（`0x6f26b980`：先经 `0x6f2651d0` 派生句柄再入栈）。
    pub fn ctx_push(&mut self, slot: i32, obj: i32) -> i32 {
        let handle = self.ctx_register_handle(obj);
        self.ctx_stacks.entry(slot).or_default().push(handle);
        self.push_trace(
            "ctx_slot_push",
            unit_attrs_va::CTX_SLOT_PUSH,
            obj,
            &[slot as u32, handle as u32],
        );
        handle
    }

    /// ctx 槽顶读（`0x6f26b670`：`[基址 + 计数*4 − 4]`；空栈返回 0）。
    pub fn ctx_top(&mut self, slot: i32) -> i32 {
        let value = self
            .ctx_stacks
            .get(&slot)
            .and_then(|s| s.last())
            .copied()
            .unwrap_or(0);
        self.push_trace(
            "ctx_slot_top",
            unit_attrs_va::CTX_SLOT_TOP,
            0,
            &[slot as u32, value as u32],
        );
        value
    }

    /// ctx 槽弹（`0x6f26b710(slot, flag)`：`flag != 0` 时 `0x6f2662e0` 释放句柄）。
    pub fn ctx_pop(&mut self, slot: i32, release: bool) -> i32 {
        let value = self
            .ctx_stacks
            .get_mut(&slot)
            .and_then(|s| s.pop())
            .unwrap_or(0);
        if release && value != 0 {
            self.ctx_handles.remove(&value);
        }
        self.push_trace(
            "ctx_slot_pop",
            unit_attrs_va::CTX_SLOT_POP,
            0,
            &[slot as u32, u32::from(release), value as u32],
        );
        value
    }

    /// `GetUnitRallyUnit 0x6f1e6530` 集结链（V5）：关键值 `0x6f3f8250(0,0,1,1)`
    /// → 对象 `0x6f46f440` → 引用 `0x6f3fa1f0` → 有效门 `0x6f037810` → ctx 取
    /// `0x6f1c3200` → 登记 `0x6f2651d0`（**不占槽 7**）→ 返回句柄。
    pub fn rally_ctx_chain(&mut self, unit: i32, obj: i32) -> i32 {
        self.push_trace("rally_key", unit_attrs_va::RALLY_KEY, unit, &[0, 0, 1, 1]);
        self.push_trace("rally_obj", unit_attrs_va::RALLY_OBJ, unit, &[obj as u32]);
        self.push_trace("rally_ref", unit_attrs_va::RALLY_REF, obj, &[]);
        self.push_trace("rally_valid", unit_attrs_va::RALLY_VALID, obj, &[]);
        self.push_trace("ctx_get", unit_attrs_va::CTX_GET, 0, &[0x6fbe_4238]);
        self.ctx_register_handle(obj)
    }

    pub fn create_unit_pool(&mut self) -> i32 {
        let handle = self.next_pool_handle;
        self.next_pool_handle += 1;
        self.unit_pools.insert(
            handle,
            UnitPoolRecord {
                handle,
                entries: Vec::new(),
                destroy_requested: false,
            },
        );
        handle
    }

    pub fn unit_pool(&self, handle: i32) -> Option<&UnitPoolRecord> {
        self.unit_pools
            .get(&handle)
            .filter(|p| !p.destroy_requested)
    }

    pub fn unit_pool_mut(&mut self, handle: i32) -> Option<&mut UnitPoolRecord> {
        self.unit_pools
            .get_mut(&handle)
            .filter(|p| !p.destroy_requested)
    }

    pub fn enable_trace(&mut self) {
        self.trace = Some(UnitKernelTrace::default());
    }

    pub fn take_trace(&mut self) -> Vec<KernelTraceEntry> {
        self.trace
            .as_mut()
            .map(|t| std::mem::take(&mut t.steps))
            .unwrap_or_default()
    }

    pub(crate) fn push_trace(
        &mut self,
        site: &'static str,
        target_va: u32,
        this_handle: i32,
        args: &[u32],
    ) {
        if let Some(trace) = self.trace.as_mut() {
            trace.push(site, target_va, this_handle, args);
        }
    }

    pub(crate) fn push_event(&mut self, ev: UnitBoundaryEvent) {
        self.events.push(ev);
    }

    /// 取走队列内全部 [`UnitBoundaryEvent::AnimRequest`]（E-0332 消费注记二：呈现侧媒体在场面的取用口）。
    /// 只取该族、按入队序返回 `(单位, 载荷)`；其余事件族**原序留在队列**（既有读取面不受影响）。
    pub fn take_anim_requests(&mut self) -> Vec<(i32, AnimRequest)> {
        let mut out = Vec::new();
        let mut keep = Vec::with_capacity(self.events.len());
        for ev in self.events.drain(..) {
            match ev {
                UnitBoundaryEvent::AnimRequest { unit, request } => out.push((unit, request)),
                other => keep.push(other),
            }
        }
        self.events = keep;
        out
    }

    /// 出生→站立待施加登记（E-0336 增补（一）创建站：初始化体尾段站 `0x6f66ceb9`＝出生→站立(record,1,1)；
    /// 同体初始化写方随登记携带）。同句柄重登记以最新载荷覆盖。
    pub fn mark_birth_stand_pending(&mut self, unit: i32, pending: UnitBirthStandPending) {
        self.init_root_tags(unit, pending.init);
        self.birth_stand_pending.insert(unit, pending);
    }

    // JASS 动画属性可在首次呈现之前读取并修改次标签。
    fn init_root_tags(&mut self, unit: i32, init: UnitBirthInit) {
        use super::unit_anim::engine::{set_main_tag, tag_add, TAG_ALTERNATE, TAG_STAND};
        if init.rooted {
            let tags = &mut self.record_or_default_mut(unit).anim_tags;
            set_main_tag(tags, TAG_STAND);
            tag_add(tags, TAG_ALTERNATE);
        }
    }

    /// 取走全部出生→站立待施加登记（句柄升序；取走即清——呈现宿主取用口）。
    pub fn take_birth_stand_pending(&mut self) -> Vec<(i32, UnitBirthStandPending)> {
        std::mem::take(&mut self.birth_stand_pending)
            .into_iter()
            .collect()
    }

    /// 直调无尾站出生→站立登记（E-0336 增补（UANIM-EV6）面② C-EV6-2＋消费注记五沿留⑤
    /// 接线；登记站＝`TickExecCore::mark_direct_birth_station`——`RestoreUnit` 等直调
    /// `FUN_6f65a140` 无尾站路径）。同句柄重登记以最新载荷覆盖。
    pub fn mark_direct_birth_stand_pending(&mut self, unit: i32, pending: UnitBirthStandPending) {
        self.init_root_tags(unit, pending.init);
        self.direct_birth_stand_pending.insert(unit, pending);
    }

    /// 取走全部直调无尾站登记（句柄升序；取走即清——呈现宿主取用口）。
    pub fn take_direct_birth_stand_pending(&mut self) -> Vec<(i32, UnitBirthStandPending)> {
        std::mem::take(&mut self.direct_birth_stand_pending)
            .into_iter()
            .collect()
    }

    /// 校验 CUnit tag 门（11 个 tag 校验体共用：`+0x0c == 0x2b61676c`）。
    pub fn check_tag_gate(&mut self, unit: i32) -> bool {
        let ok = self
            .records
            .get(&unit)
            .map_or(true, |r| r.tag_magic == UNIT_TAG_MAGIC);
        self.push_trace(
            "gate_tag",
            unit_attrs_va::GATE_UNIT_TAG,
            unit,
            &[if ok { 1 } else { 0 }],
        );
        ok
    }
}

/// 在 140 名权威表中按名查找。
pub fn lookup_unit_attr_native(name: &str) -> Option<&'static UnitAttrNativeSpec> {
    UNIT_ATTRS_NATIVES
        .binary_search_by_key(&name, |e| e.name)
        .ok()
        .map(|idx| &UNIT_ATTRS_NATIVES[idx])
}
