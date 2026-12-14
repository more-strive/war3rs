//! 玩家资源账本（E-0256 §5/§6 消费刀，2026-11-18 采集与生产窗；纯消费零新 job）。
//!
//! 证据基：`docs/evidence/e0256.md` §5.2/§5.3/§6 + 本窗对 raw
//! `out-20261117065130-e0256-u-asmcell-81n9.json`（0x6f23db90 汇编全文）的
//! 逐行精读，**勘正 E-0256 §5.2 的格位读法**（详见档尾增补段）：
//!
//! - **余额格 = +0x50（金）/+0x60（木）**——db90 尾部 write-B
//!   （`(id+4)<<4`；`id-1≤1` 无符号判 → id∈{1,2} 钳 ±10⁷）。JASS playerstate
//!   布局 `cell[s]=state+0x40+s*0x10`（语料 common.j 常量表 +
//!   `FUN_6f23dac0`〔食物 s5→+0x90〕+ db90 头读〔s13/14→+0x110/+0x120〕三点
//!   对合）：s1=RESOURCE_GOLD→+0x50、s2=RESOURCE_LUMBER→+0x60。
//! - **累计采集格 = +0x170/+0x180**——db90 write-A（`(id+0x16)<<4`，
//!   id∈{1,2} 不钳）；JASS s15/16=GOLD/LUMBER_GATHERED（GetPlayerState ÷10
//!   三站约定，E-0253 §4）。**write-A 只在 share≠0 路径执行**
//!   （`JZ 0x6f23dcfa` 跳过——扣费 (−amt,0,0,0) 不动累计格）。
//! - **维护费率格 = +0x110/+0x120**——db90 头部 report 支读
//!   （`(id+0x10)<<4`）；E-0256 §5.2 原记「金 i=9→+0x110」系把该头读当
//!   余额——report 公式 `(现量/1)*amount/100` 的「现量」实为**费率格**，
//!   语义=维护费（upkeep：入账按费率百分比折减进余额）。
//! - **食物占用格 = +0x90**——`FUN_6f23dac0` 直证；**RAW 显示域，无 ×10**
//!   （汇编写死 `ADD EAX,[EBP+8]`；E-0256 §6「内部 ×10」句为推断性笔误，
//!   本刀勘正——E-0245 §6 ×10 四态={0xf,0x10}∪{1,2}，食物 4/5 不在其列，
//!   GetPlayerState 读侧恒等互证）。峰值 +0x24c 只升不降。
//!
//! E-0340EV2 ③ 峰值链定谳（WSIM-W10 注记消费；业务名升级——W2' 契约）：
//! stat 读核 `FUN_6f039860(ECX=&格)`＝`FUN_6f037350([格+8],[格+0xc])` 解析→
//! `[resolved+0x78]`（E-0247/0248 在档）；写核 `FUN_6f039900(v)` 同径＋
//! `FUN_6f10d5d0(旧,0)` 变更通知。**CPlayerWar3+0x248 ＝ 食物供给历史峰值**
//! （+0x248 臂 5 宿主：ECX=P+0x80 供给格〔E-0333 ② join〕；delta＝
//! `FUN_6f662900`＝record[0x18]＝供给量〔unit_attrs_va::FOOD_MADE_TAIL〕；
//! 死亡 bit0x800 门 stat−=／落地·增臂 stat+=／转移 FUN_6f67b5b0 三臂
//! −旧/+新；峰值 `[P+0x248]=max(峰值,stat)` 减臂同形）；**CPlayerWar3+0x24c
//! ＝食物占用历史峰值**（`FUN_6f23dac0(ECX=P,delta)` asm `LEA ECX,[P+0x90]`×3＝
//! 占用格〔E-0333 ① join〕；delta＝`FUN_6f662960`＝record[0x17]＝占用成本
//! 〔FOOD_USED_TAIL〕；死亡 bit0x200 门 `FUN_6f23dac0(−FUN_6f662960())`）。
//! 计数器双源＝objdb 记录相邻双字 [0x17]/[0x18]（record+0x5c/+0x60）；
//! CPlayerWar3 ctor `FUN_6f2387b0`＝正体 1025B（CAgent→CPlayerWar3 二段 vt
//! 初始化；"CPlayerWar3.cpp":0x3c；`[0x88..0x96]` 连续零 init＝峰值域出生）；
//! 工厂对 `FUN_6f246760`/`FUN_6f247b90`＝`FUN_6f04d150(0|param,
//! '.?AVCPlayerWar3@@'@0x6fb84d18,−2)` 池分配→ctor→返柄（E-0340 增补五
//! 〔WSIM-EV14 R258〕；R259 落注）＝实例创建面静态可视（创建面/池身份/槽参
//! 静态可证；活实例运行期槽位归属维持运行期事实）；
//! `FUN_6f23dac0` callers 12 站（D1p 五宿主＋0x6f1f 资源域两站＋0x6f41/
//! 0x6f4f/0x6f50/0x6f52 域五站）。**E-0247「FUN_6f662900＝单位赏金哈希表读」
//! label 勘误候选**（asm 证实读方格＝P+0x80 供给格——delta 实为 food made；
//! 见 `docs/evidence/e0247.md` 勘误注记二）。供给峰值 +0x248 本账本未承载
//! （供给格 +0x80 未建模＝登记不取证；承载刀须与 E-0333 资源链合读——W2'）。
//!
//! db90 全式（[`Economy::apply`]）：0 短路返 0 → report 支（费率格读
//! →分位选择〔id+0xb>1→1，否则 10〕→`(费率/分位)×amount/100` 截断→track
//! 统计 key id+0x10）→ share 支（12 槽位百分比表 state+0x1e4 两列→逐盟友
//! `pct×余量/100`〔CMOVL 取 min〕递归 `(share_amt, report=1, share=0,
//! track=0)`→记账量累增→write-A 累计格 +=分位×记账量）→ report 折减
//! （`余量 -= min(费率额, 余量)`）→ 余量 0 即返 → track 统计 key id+0xe →
//! write-B 余额格 += 余量（id∈{1,2} 钳 ±10⁷）→ 返余量（存储域）。
//!
//! JASS 域桥（E-0245 §6 写侧×E-0253 §4 读侧）：SetPlayerState
//! {0xf,0x10}×10（native 层）∪{1,2}×10+钳（bea0 层）；GetPlayerState
//! {1,2,0xf,0x10} ÷10 其余恒等。HUD 读面（`game_hud::resources`）经
//! [`Economy::state_reader`] 供 raw 存储值（÷10 由其 `player_state_read` 施加）。
//!
//! 未闭边界（结构化，不猜）：同盟分享表写方（e0256 未决⑪——表值=显式
//! 输入）；FoodCeiling 默认表内容（DAT_6f951e90 未 dump——默认值=显式输入，
//! override 路径钳 [1,300] 有直证）；`+0x24c` 峰值消费方（未决⑫）。
//!
//! **EV25 五带带铺收账（0x6f24 带＝五槽 getter 族 join 候选登记；WSIM-W22
//! 纯消费注记级 R299〔班中撞号让号＝OVL-BUCKET-EV 054a70af 占 R297＋CAM-OVLDOMAIN-EV 8c56c4fc 占 R298＝两度让号实取；首笔 1fdaebfb 陈旧基 BLOBFILE 静默删除 8c56c4fc 共享档增量＝订正笔重放〕，2026-12-13；单源＝`docs/evidence/e0340.md` 增补
//! 十五①0x6f24 带段＋⑤勘正候选(a)，零行为改动）**＝带铺总账见
//! `unit_attrs::mod` 头注⑳段：0x6f24 带五体 FUN_6f248ba0/6f248e70/
//! 6f248e80/6f249340/6f24a520 各 7B/1blk＝`8B 81 <disp32> C3` 五钉对
//! {+0x248,+0x24c,+0x250,+0x254,+0x258}（{50,48,4c,54,58} 02 00 00）。
//! **站对象类未定谳维持**（lesson 61 数据点：偏移谱与 CUnit 五 token 槽/
//! CPlayerWar3 峰值域两形同谱）＝与本档峰值域定谳面（`CPlayerWar3+0x248
//! ＝食物供给历史峰值/+0x24c＝食物占用历史峰值`，E-0340EV2 ③）成
//! **join 候选**：getter 谱 [+0x248]/[+0x24c] 两钉与峰值域位移谱吻合，
//! 但站对象类归属未证＝登记不取证（不写死归属）；归属裁定归下一取证窗
//! （站对象类按需沿留）。**勘正候选(a) 对齐**（原文不回改其节为准）：
//! e0294「+0x5c 五写（FUN_6f248ba0/249340/24a520…）」归属候选＝三体实
//! 7B 五槽 getter（读 [+0x250]/[+0x254]/[+0x258]），非 +0x5c 写方＝取数
//! 侧调用形读法自洽（写方为消费它们的计算体）；两种读法归归属窗裁定。
//! 本节纯登记零行为。
//! **EV26 供给峰值双更新体收账（WSIM-W23 纯消费注记级 R301，2026-12-13；
//! 单源＝`docs/evidence/e0340.md` 增补十六①⑰⑱，零行为改动）**＝
//! **CPlayerWar3+0x248 供给峰值域更新体三件成族**：FUN_6f3d8530（68B/3blk＝
//! 裸 delta 形：stat [this+0x80]±[EBP+8]→写回（FUN_6f039860/6f039900 stat
//! 原语）→**[this+0x248]=max(old,new)（CMP/JBE 门形）**站 0x6f3d8552；单
//! caller 0x6f4f1140＝e0340 EV2 callers 在档 join）＋FUN_6f40a980（86B/5blk＝
//! record delta 形＋减臂：delta=FUN_6f662900([EBP+0xc])（record[0x18]＝
//! E-0340EV2 ③ join）→[EBP+0x10]==0→NEG 减臂→stat [EBX+0x80]±→写回→
//! **[EBX+0x248]=max** 站 0x6f40a9b4；callers {0x6f40a7d0 BuildQueue 完成
//! 域＋0x6f57f7e0/0x6f588fe0/0x6f589eb0/0x6f58a070 订单域}）＝**勘正候选(c)
//! 裁定兑现**（原文不回改其节为准）：e0340 L167「+0x248 臂 delta=6f662900」
//! 更新体本尊＝FUN_6f40a980（EV26 增补十六①⑱ body 级定谳）。第三族员＝
//! FUN_6f23dac0＝+0x24c 占用峰值更新体（e0340 EV2 ③ L114 asm 在档＝EV26
//! 增补十六③ 引闭）。上节未闭边界「+0x24c 峰值消费方（未决⑫）」现态＝
//! 供峰 [+0x248] 写侧三件本窗落账；供峰读方消费面与占用峰消费方维持沿留
//! （EV26 沿留「0x6f24 五 getter 站对象类归属」同列）。本节纯登记零行为。
//! **EV27 0x6f24 五 getter 站对象类归属定谳消费（WSIM-W24 纯消费注记级 R306〔班中 CAM-PLACEMENT-W 2d85e989＋CAM-OVLEMPTY-W 80c8d8d4 两笔先落库占 R304/R305＝按「先落库保号、后到让号」让号〕，
//! 2026-12-13；单源＝`docs/evidence/e0340.md` 增补十七②，零行为改动）**＝
//! 上节「站对象类未定谳维持…归属裁定归下一取证窗」现态收口＝**站对象类
//! ＝CPlayerWar3 域定谳**：E8 census（.text 全段）13 站全表 × REA
//! procedure_callers 五体双通道正结论对合（非假阴性面）＝13 站全落三容器
//! 〔FUN_6f1e3d90＝native selector 多出口分派体（零 E8 caller＝native 表
//! 派发；ECX=FUN_6f1d03d0(句柄) 解析壳＝'lga+' 族 join）／FUN_6f2c2790＝
//! CPlayerWar3 五读装载体（`FUN_6f1c3330(gs,0)`＝e0257:761 在库裁定
//! CPlayerWar3*；getter 结果写 [[this+0x50]+4/8/c/10] 记录域；唯一 E8
//! caller 0x6f2bf5da）／FUN_6f30db70＝本机 id 玩家字段全量文本 dump 体
//! （唯一 E8 caller 0x6f312415＝0x6f31 UnitUIDef 域承载）〕＝五 getter 13 站
//! ECX 全玩家域对象定谳（簇2/3＝CPlayerWar3* 直挂；簇1＝句柄解析对象同
//! +0x248..+0x258 偏移族读）＝本档五 getter join 候选升级为域定谳（lesson
//! 61 分域 +13 数据点；+0x250/+0x254/+0x258 三域业务名维持沿留）。本节纯
//! 登记零行为。
//! **EV28 GetPlayerScore selector→getter→业务名全表定谳消费（WSIM-W25 纯消费
//! 注记级 R309〔开工 fetch 后 HEAD 84c29d89＝WSIM-EV28 R307 落库提交；台账末节
//! 实读 R307＝任务书预判顺延；R308 已由 b3c8fa1e battle R300 订正笔自取＝避开〕，
//! 2026-12-13；单源＝`docs/evidence/e0340.md` 增补十八①–④⑥，零行为改动）**＝
//! 上节「+0x250/+0x254/+0x258 三域业务名维持沿留」现态收口。**selector 头部全形
//! ＋勘正候选二件**（e0340 增补十七② 原文不回改其节为准）：勘正候选①「表项
//! 0x18 不可达」证伪＝字节流 sel 0x18 首门 0x18<0x19 未跳＋二门 0x18 非 >0x18
//! 未跳＝正常命中表项 24→0x6f1e3f45 块 `PUSH 1; MOV ECX,EDI; CALL
//! FUN_6f24d5b0`（不可达域＝≥0x19 首门；二门对全部可达值恒不跳＝死门）；勘正
//! 候选②「0x6f1e3f50 直返 0 块」正名＝共享尾声块 `MOV EAX,ESI; POP×2;
//! MOV ESP,EBP; POP EBP; RET`（JA 死门以 ESI=0 进入＝返 0；各 15B 出口块尾声
//! 内联、块尾 ret 独立非汇流）。**sel→getter→业务名全表 25 出口闭**（出口块首
//! CALL 机械提取＋业务名源＝War3Patch.mpq `scripts\common.j` 166690B
//! playerscore 25 常量表）＝**CPlayerWar3+0x250＝HEROES_KILLED/+0x254＝
//! ITEMS_GAINED/+0x258＝MERCS_HIRED 计数定谳**（+0x248＝FOOD_MAXPROD＝上域
//! 「供给峰值」/+0x24c＝FOOD_MAXUSED＝「食物占用峰值」对合＝本档 EV25/EV26
//! 域名兑现；25 出口逐项全表单源落档增补十八③）。**兄弟 getter 族语义闭**＝
//! +0x2d0 委托五件固定尾跳非虚表槽读→目标体 `[ECX+0x10]` 计数门＋`[ECX+8]`
//! 数组基逐元 `TEST BYTE [EAX+0x30],<flag>`（&4/&8 位门）→累加列
//! {+0x1c,+0x2c} 择一＝单位事件统计列表两计数列；链读族十件＝FUN_6f039860
//! 15B 句柄对解引读原语（`FUN_6f037350([x+8],[x+0xc])`→obj→`[obj+0x78]`）＝
//! /10 形六件 {+0x130,+0x150,+0x170,+0x140,+0x160,+0x180}（0xcccccccd+MUL+
//! SHR 3＝÷10＝分数内部 ×10 十进位表示）＋raw 形四件
//! {+0x190,+0x1b0,+0x1a0,+0x1c0}；浮点件 FUN_6f24d590→FUN_6f22d610 惰取（null
//! 缺省 [0x6fbb8248]）＋FUN_6f052f30 trunc（exp≥127 判别）＝TECH_PERCENT 浮点
//! 域；复合三件 {FUN_6f24c0d0＝6f248760+6f24a440 和／FUN_6f24d5b0＝
//! 6f248bb0+6f24c0d0+6f24d680 三和／FUN_6f248bb0＝SEH 两支 {arg==0：
//! [player+0x2ec] 表 0xc 步长 8 列计数和＝[player+0x2e8] count 惰建；arg!=0：
//! FUN_6f23de30 快照 Σ FUN_6f669d10}＋×10 尾乘站 @0x6f248dbc（arg==0 臂）＝
//! 内部十进位互证；两臂标度张力＝按需沿留；e0294「÷12 魔数」措辞勘误候选归
//! 其域窗}。**FUN_6f1c3200 形闭**＝34B [+0x1c] 惰建句柄槽 getter
//! （`CMP [ECX+0x1c],0` 门→FUN_6f1c1380 惰建＋FUN_6f268720＝FUN_6f1c3330
//! 姊妹惰建槽原语＝EV27 三容器解析壳同族）。本节纯登记零行为。
//! **EV29 定谳面消费＝两臂标度张力勘正兑现＋TECH_PERCENT 上游正名＋+0x2d0 对象
//! 类正名（WSIM-W26 纯消费注记级 R313〔开工 fetch 后 HEAD 3ffa35e3＝MENU-EV36
//! 落库提交；台账末节实读 R310＝顺延；任务书预取 R312；班中 CAM-TSMMAP-CLOSE
//! 924bd8d4 先落库占 R312＝按「先落库保号、后到让号」让号实取 R313＝R312 节沿留
//! 移交「（R313 起）」指针预占兑现〕，2026-12-13；单源＝`docs/evidence/e0340.md`
//! 增补十九①⑤⑦，零行为改动）**＝上节「两臂标度张力＝按需沿留」现态收口。
//! **①FUN_6f248bb0 两臂汇流 ×10 共享尾声定谳＋勘正兑现**＝arg 门
//! `CMP [EBP+8],EDI; JZ 0x6f248c5d`@0x6f248bdf→**arg!=0 臂** {FUN_6f23de30
//! (out=&[-0x30]) 快照→Σ `CALL FUN_6f669d10`（thiscall in-loop @0x6f248c0a）→
//! RC 释放环→typed-free `PUSH 0x6fb82838(.?AV?$CAgentPtr@VCUnit@@@@); CALL
//! FUN_6f1205ce`（Storm!#403 join）→`JMP 0x6f248dbc` 汇入}／**arg==0 臂**
//! {[player+0x2e8] count==0 惰建 FUN_6f23e390→仍 0 早退站 0x6f248c91
//! `RET 0x4` 返 0（值等价不过 ×10）→BestHeroData 表 Σ [+8] 列＝SSE 8 列向量化
//! @0x6f248cc0..d18（+8+0xc·k k=0..7 同列跨 8 记录）＋2-way 尾环＋标量尾}→
//! **共享尾声 ×10 `LEA EAX,[EDI+EDI*4]; ADD EAX,EAX`@0x6f248dbc**→
//! `RET 0x4`@0x6f248dd1＝两臂统一 ×10＝「内部 ×10 十进位互证」全形收口；勘正
//! 候选兑现＝增补十八④「arg!=0 臂尾 MOV EAX,ESI 直返@0x6f248e5a」＝站超体尾
//! 0x6f248dd3 他体字节（`8bc68b4df464` 在址仍真＝EV28 探针钉级不受影响＝叙事级
//! 误配；归属体 resolve＝按需沿留）。**⑤TECH_PERCENT 浮点域上游正名**＝上节
//! 「FUN_6f24d590→FUN_6f22d610 惰取（null 缺省 [0x6fbb8248]）」上游源闭＝
//! FUN_6f6ad460 18B shim＝**Units\UpgradeData 域惰取**＝FUN_6f691190（27B）＝
//! 管理器 id 0xd→FUN_6f04efb0→[+0x10][+0x24] 两跳；零则 FUN_6f681700 建容器＋
//! `MOV ECX,0x6fa4e60c`（"Units\UpgradeData" SLK 路径串零桥直读＝e0279 SLK 域串
//! 形 join）→FUN_6f17c020 装载→vt slot2 init→FUN_6f689700(container,key) 键查
//! （6f681700/6f689700 深体＝按需沿留；objdb.rs CUpgradeDatabase
//! "Units\UpgradeData" 域面互证）。**⑦+0x2d0 委托对象类正名＝CTechTree**（上节
//! 「兄弟 getter 族语义闭」面精化；e0278 增补三引用即闭零重证）＝.text 写方普查
//! 恰 2 站 {`MOV [edi+0x2d0],EAX`@0x6f238a62∈FUN_6f2387b0＝CPlayerWar3 ctor
//! 正体（邻域 [edi+0x2c0..0x2f8] 零带含 +0x2e4/2e8/2ec 三槽＝上节 arg==0 臂
//! header 三槽组对合）／0x6f70c328∈FUN_6f70be00（2982B 0x6f70 帧域异带同偏移
//! 复位块＝非 CPlayerWar3 负观察）}＋构造站字节级＝Storm!#401
//! alloc(0x64,"CPlayerWar3.cpp",0x3d) 跟踪分配 100B file/line 形（e0053 事实⑧
//! join）→FUN_6f2013a0 init（双 vt {0x6f971040,+4=0x6f971018}）＋RTTI 全链复验
//! （零桥 COL/TD）＝主 vt 0x6f971040→TD `.?AVCTechTree@@`／次 vt 0x6f971018→TD
//! `TAllocatorHashTable<TTechTreeReg,HASHKEY_4CC,128>`＝多继承基@+4＝上节
//! 「+0x2d0 委托五件固定尾跳→单位事件统计列表两计数列 {+0x1c,+0x2c}（flag&4/&8
//! 位门）」对象类正名＝CTechTree 遍历 TTechTreeReg（e0278 reg 布局 join）。本档
//! ②③④ hero 评分面（FUN_6f23de30 853B HeroEval score 公式／FUN_6f23e390 454B
//! cache 重建门／XP·level getter 两级解引）＝域界外只登记＝hero/revive.rs 现文
//! 承载域（Player_GetHeroList/CachePlayerHeroData 名面＋score 公式行为在档＝
//! byte 级对合）＝消费接口归 hero 域窗（总账＝`unit_attrs::mod` 头注㉔段）。本节
//! 纯登记零行为。
//! **EV30 定谳面消费＝UpgradeData 惰取链三点闭＋0x6f248e5a 归属定谳（WSIM-W27
//! 纯消费注记级 R316〔开工 fetch 后 HEAD 175c11ed＝WSIM-EV30 R315 落库提交；台账
//! 末节实读 R315＝任务书预判顺延零撞号〕，2026-12-13；单源＝`docs/evidence/e0340.md`
//! 增补二十①②，零行为改动）**＝上段「6f681700/6f689700 深体＝按需沿留」＋「归属体
//! resolve＝按需沿留」两现态收口。
//! **①UpgradeData 惰取链三点闭**＝**FUN_6f691190 尺寸勘正兑现＝59B 非 27B**（上段
//! 「FUN_6f691190（27B）」尺寸勘误＝增补十九⑤同源勘正；ev29-b raw procedure_info
//! length=59 在库 join＋零桥 zone 直读互证＝[0x6f691190,0x6f6911ca) 3 块；EV28 钉级
//! 零波及）＝热路 `MOV ECX,0xd; CALL FUN_6f04efb0`→`MOV EAX,[EAX+0x10]`→
//! `[EAX+0x24]` TEST JNZ 直返／零则 `PUSH ESI; PUSH EDI; XOR EDX,EDX;
//! LEA ECX,[EAX+9]`（ECX=9＝槽位 0x24/4）→`CALL FUN_6f681700`（站 0x6f6911ab）→
//! `MOV ECX,0x6fa4e60c`（"Units\UpgradeData"）→FUN_6f17c020 装载→`CALL [ESI+8]`
//! vt slot2 init（EV28 '691190_VT' 钉 join）。**FUN_6f681700 98B＝CUpgradeDatabase
//! 容器构造体**＝`PUSH ESI; PUSH EDI; MOV EDI,ECX`＝**ECX=槽位下标入参×
//! `MOV ECX,0xd` 管理器 id 硬编码＝id 与槽位两参分离定谳**（id=0xd 选管理器、
//! 槽位=调用方 ECX 选 `[会话+0x10][idx*4]` 存取槽）＋Ordinal_401(0x108,"…Data.h"
//! @0x6f9ac978,0x74,0) 经 thunk 0x6f120628＝分配 0x108B＋失败路 `[槽]=0; RET` 返 0
//! ／正路 `[+4]=[+8]=[+0xC]=0`＋`MOV [EAX],0x6fa4e600`（CUpgradeDatabase::vftable）
//! →存 `[会话+0x10][EDI*4]`＝e0229 §③上游构造臂闭。**FUN_6f689700 271B＝键查累加
//! 体**＝cookie `[0x6fb6a774]^EBP` 双路尾校验 {0x6f6897f0,0x6f689804}＋key=[EBP+8]
//! （RET 0x4 单栈参）＋列上限 n−1（FUN_6f17bfa0 DEC EAX→FUN_6f691210 计数器 ≤0
//! 早退返 0）→主环 FUN_6f17bc80(列号) 取格→FUN_6f17bda0(格,5,&[-0xC])＋
//! FUN_6f04f160 格串化→负列支 {FUN_6f68ed20,FUN_6f68b810(−1)}（effect 负下标）→
//! FUN_6f6ace60 行对象有效门→FUN_6f6994c0→FUN_6f668de0 id 化→`CMP [EBP+8],EAX`
//! ＝key 4CC 对门→命中支 FUN_6f699520→FUN_6f695b00 取值 `ADD [EBP-0x14],EAX`＝
//! 值累加返和＋临时串 free FUN_6f17bc40＝上段「FUN_6f6ad460(key) 惰取」实现体全
//! 闭。**caller 双侧封闭**＝FUN_6f681700 callers 恰 {FUN_6f691190}（E8 census 恰
//! {0x6f6911ab}）／FUN_6f689700 callers 恰 {FUN_6f6ad460}（census 恰
//! {0x6f6ad46b∈18B shim}）＝惰取链三点封闭 {FUN_6f6ad460→FUN_6f691190→
//! FUN_6f681700；FUN_6f6ad460→FUN_6f689700}（ev30b-a callers＋零桥双通道）＝上
//! 段 18B shim 惰取面 byte 级闭合。
//! **②0x6f248e5a 归属定谳＝FUN_6f248de0 142B**（[0x6f248de0,0x6f248e6d) 非
//! thunk＝resolve_containing_procedure 权威）＝**FUN_6f23de30 的 callee**（callers
//! 恰 {FUN_6f23de30}＋E8 census 恰 {0x6f23de63}）＝体形 SEH 帧（handler
//! 0x6f8c8739＋cookie 同族）→ESI=[EBP+8] 出参 16B 清零→`MOVZX ECX,[ECX+0x30]`
//! 类型 id→帧 {[EBP-0x18]=id,[EBP-0x14]=out,[EBP-0x10]=1}→`CALL 0x6f50b1d0`
//! （共享创建原语 census 全 .text 恰 16 站 0x6f00d140..0x6f65728a）→`MOV EDX,
//! 0x6f248b20; MOV ECX,EAX; CALL FUN_6f02f230`＝回调绑定形（FUN_6f233e90
//! `MOV EDX,0x6f2316f0` 同形 join；0x6f248b20＝Ghidra 目录缺函＝PE 直读真身
//! `PUSH ESI; MOV ESI,[ECX+0x30]` 零则 FUN_6f038ae0 缺省 owner join）→尾 SEH
//! 还原 `RET 0x4`＝**EV28 钉站 0x6f248e5a 即此 SEH 尾声**（bytes 20B 全形钉级在
//! 档零波及）＝增补十八④「arg!=0 臂尾直返＝两臂标度张力」叙事勘正全闭（站属邻
//! 体非臂内）。本节纯登记零行为。
//! **EV31' 定谳面消费＝FUN_6f50b1d0 `'AHer'` 勘正＋0x6f248b20 回调全形＋
//! FUN_6f689700(race_id) maxlevel 勘正（WSIM-W28 纯消费注记级 R323〔开工 fetch 后
//! HEAD 43b5b80b＝R321 CAM-WATERROW-EV 附录笔，预取 R322；班中 CAM-WATERDEPTH-W
//! 5e8148a3 先落库占 R322＝按先落库保号后到让号让号实取 R323〕，2026-12-14；单源＝
//! `docs/evidence/e0340.md` 增补二十一①③，零行为改动）**＝上段
//! EV30 两处勘正兑现与未全形回调体收口（EV30 原始注记段不回改，以本段勘正为准）。
//! **①FUN_6f50b1d0 勘正＋0x6f248b20 回调体全形**＝**勘正上段②「0x6f50b1d0 共享创建
//! 原语」**：实为 **6B 4CC 常量返回器 `'AHer'`（`0x41486572`）**——体
//! `[0x6f50b1d0,0x6f50b1d6)` 1 块 0 callee，全体字节 `b8 72 65 48 41 c3`（`MOV EAX,
//! 0x41486572; RET`）；与 `e0308.md:235`（`Player_CollectHeroes @ 0x6f248de0` 遍历
//! `'AHer'` 能力池）字节级闭合（`FUN_6f248de0` 取 `'AHer'` 后调
//! `FUN_6f02f230(ECX='AHer', EDX=0x6f248b20)`）。全 `.text` 16 处 E8 站（0 E9）双通道
//! 全闭：15 站归 9 函数 {FUN_6f248de0(0x6f248e49), FUN_6f3b9520(0x6f3b95e5),
//! FUN_6f47bc80(0x6f47bd0f=CAbilityAttack::Initialize), FUN_6f50e300(0x6f50e33f),
//! FUN_6f50f370(0x6f50f37f), FUN_6f63e3c0(0x6f63e3f7/406/430 ×3),
//! FUN_6f642dd0(0x6f642ec8), FUN_6f653220(0x6f653c3e/c61/cbe ×3=morph 实现体),
//! FUN_6f657230(0x6f657245/254/28a ×3)}（与 REA `procedure_callers` 9 项 1:1 全等）
//! ＋余 1 站 `0x6f00d140`（`not_in_procedure` 启动静态初始化写 `[0x6fbe8758]=EAX,
//! [0x6fbe875c]=0`）。**`0x6f248b20` 回调体全形**（118B `[0x6f248b20,0x6f248b96)`＋
//! 10B `0xCC` 至 `0x6f248ba0`；PE 全节 LE dword 唯一引用 `('.text',0x6f248e4f)`∈
//! `FUN_6f248de0`，E8/E9=0）＝`fastcall(ECX=CAbilityHero*, EDX=ctx*)`
//! （`ctx={[+0]=player_slot,[+4]=out_vec*}` 对齐 `FUN_6f248de0` 栈帧）七道过滤门：
//! ①`ESI=[ECX+0x30]`（0→`0x6f038ae0`）→②`0x6f037350([ESI+0xC],[ESI+0x10])`→
//! ③`[EAX+0xC]==0x2b61676c ('+agl')`→④`[ECX+0x20]==0` AGILE 存活门→⑤`byte33
//! 'A'..'Z'` 英雄首字节门→⑥`[ESI+0x5C]&0x40000000==0` 非幻象门→⑦`[ESI->vt+0xEC]==
//! [EDI]` 归属玩家槽门；命中调 `FUN_6f24a530`（147B 9 块，SEH `0x6f8c87a9`，
//! `TSGrowableArray` 扩容 `FUN_6f1c8d30` 返新槽）→`FUN_6f1bde60`（89B 13 块，引用计数
//! 写槽＋旧槽归零虚析构）；尾恒返 1。
//! **③FUN_6f689700 值 accessor 族全闭＋EV30 语义勘正**＝**勘正上段①「FUN_6f689700
//! key 4CC 对门」**：实为 **`race_id` 对门＋`"used"!=0` 启用门＋`"maxlevel"` 求和＝
//! `TECH_PERCENT` 计分分母**。三枚 24B 字段槽 wrapper 精确对应 `CUpgradeDatabase` 绑定
//! 体 `FUN_6f6944f0` 槽偏移：`FUN_6f6994c0`（`+0x18/+0x1C` `"race"@0x6fa4d4f0`→
//! `FUN_6f68f920` str 核）、`FUN_6f699520`（`+0x38/+0x3C` `"used"@0x6fa4da8c`→
//! `FUN_6f68f690` int 核）、`FUN_6f695b00`（`+0x30/+0x34` `"maxlevel"@0x6fa4da80`→
//! `FUN_6f68f690` int 核）；双底层核 `FUN_6f68f690`/`FUN_6f68f920` 对称：
//! `FUN_6f68ed20()` 取 `CCustomUpgradeData`→`FUN_6f6995b0` 覆写门→
//! `FUN_6f690420`(int)/`FUN_6f690d20`(str)，未命中则 `FUN_6f68f130` 查父继承链递归
//! （＋`FUN_6f17bc40` 释串），无继承回退基 SLK `FUN_6f17bff0`(int)/`FUN_6f17c1a0`(str)。
//! **`FUN_6f668de0`（82B 8 块）＝种族名串→种族枚举查表器**：`ECX==0` 返 `7 (other)`，
//! 否则遍历 `.data` `0x6fb69fb8`（11 项＋NULL 哨兵，8B 步长，`Ordinal_508` `SStrCmpI`
//! thunk `0x6f12070c` 忽略大小写，未命中返 `0 (unknown)`＝{nightelf→4, demon→5,
//! human→1, orc→2, undead→3, creeps→8, other→7, critters→10, commoner→9, naga→11,
//! unknown→0}）。主环 `[0x6f689795..0x6f6897c6]` 精确序列：`FUN_6f6994c0("race")`→
//! `FUN_6f668de0`→`CMP [EBP+8],EAX`（`race_id` 匹配）→`FUN_6f699520("used")!=0`→
//! `FUN_6f695b00("maxlevel")`→`ADD [EBP-0x14],EAX`＝该种族已启用升级 `maxlevel` 总和。
//! 本节纯登记零行为。
//! **EV32 定谳面消费＝CUpgradeDatabase 父对象继承链全闭＋四型别双层查询核＋
//! `'maxl'` 特判门（WSIM-W29 纯消费注记级 R325〔开工 fetch 后 HEAD 35ab13bf＝
//! WSIM-EV32 R324 落库提交；台账末节实读 R324＝任务书预判顺延零撞号〕，2026-12-14；
//! 单源＝`docs/evidence/e0340.md` 增补二十二①②③，零行为改动）**＝上段③「未命中则
//! `FUN_6f68f130` 查父继承链递归」指认展开与 R323 沿留①「`FUN_6f68f130`/`6f690420`/
//! `6f690d20`＝按需沿留」收口（上段原文不回改，以本段展开为准）。
//! **①`FUN_6f68f130`（136B `[0x6f68f130,0x6f68f1b8)` 4 块）＝升级数据库父对象继承链
//! 解析器**＝stack cookie `[0x6fb6a774]^EBP` 双出口校验 `FUN_6f771125`＋`RET 0x10`
//! 四栈参（与单位域 `FUN_6f68f0a0` 141B 精确姊妹体）；入参 `(this=CUpgradeDatabase*,
//! slk_row_handle, upgrade_4cc, out_parent_row*, out_parent_4cc*)`：①前置门
//! `CMP [EBP+8],0; JNZ ret_0`（仅基 SLK 无此自定义 `upgrade_4cc` 行时才查父继承）→
//! ②`FUN_6f68ed20()` 取 `CCustomUpgradeData` 单例（`e0229` 在库引闭）→
//! `FUN_6f696110(upgrade_4cc)` 取父 4CC `EDI`→③`EDI==upgrade_4cc`（无父/已到根）
//! 返 0→④否则 `FUN_6f04f110(ECX=EDI,EDX=&buf,5)` 父 4CC 串化→写
//! `*out_parent_4cc`→`FUN_6f17bd00(ECX=[this+4],EDX=&buf)` 查基 SLK 父行句柄写
//! `*out_parent_row`→返 1。**caller 双通道 1:1 全闭（0 E9，0 DW）**＝REA
//! `procedure_callers`＝`.text` E8 census＝恰 4 站 4 容器＝四型别双层查询核的唯一共用
//! 继承步进体 {`FUN_6f68f400` 148B float@`0x6f68f450`／`FUN_6f68f690` 146B int@
//! `0x6f68f6e0`／`FUN_6f68f920` 146B str@`0x6f68f970`／`FUN_6f68fbf0` 166B out-ptr@
//! `0x6f68fc46`}。**四型别查询核三步模板**（补齐上段③零桥双核＋新增 float/out-ptr
//! 两核）＝`FUN_6f68ed20()`→`FUN_6f6995b0(row_4cc,col_4cc,0,0)` 覆写存在门（命中→
//! `FUN_6f68ffd0`(float)/`FUN_6f690420`(int)/`FUN_6f690d20`(str)/`FUN_6f6910c0`
//! (out-ptr)）→未命中 `FUN_6f68f130` 取父行递归自调＋`FUN_6f17bc40` 释临时句柄→
//! 无父回退基 SLK 读（`FUN_6f17bf30`/`FUN_6f17bff0`/`FUN_6f17c1a0`/`FUN_6f17c1f0`）。
//! **②父 4CC 查找全链**＝`FUN_6f68b600`（42B `[0x6f68b600,0x6f68b62a)` 1 块无栈参）
//! ＝32 位字节序反转原语 `bswap32(ECX)`（逐字节交换 b0↔b3、b1↔b2＝内存 4CC 与自定义
//! 表键字节序双向转换）；`FUN_6f696110`（49B `[0x6f696110,0x6f696141)` 3 块 `RET 4`）
//! ＝`CCustom*Data::GetParentId`＝`[this+8]==0` 直返原 `param_1`，否则
//! `bswap32(param_1)`→`FUN_6f6cd480([this+8],swapped)`→`bswap32(res)` 返父 4CC；
//! `FUN_6f6cd480`（58B `[0x6f6cd480,0x6f6cd4ba)`＋6B `0xCC`，零桥全形）＝
//! `FUN_6f6cb5e0(id,1)` 查自定义表索引，`!=-1` 按 **24B 步长**读 `[esi+0x1c][idx*24]`
//! 原基 4CC 返回，`-1` 回退 `FUN_6f6d57e0(id)`，非零返原 `id`、零返 `0`。
//! **③`FUN_6f690420`(int)/`FUN_6f690d20`(str) 92B 逐指令对称孪生对＋`FUN_6f6d0260`
//! `'maxl'` 特判门**＝两体均清零 20B 栈键结构 `[EBP-0x14..EBP-0x04]`，以
//! `key={bswap32(p1),p2,p4,p3,0}` 交叉落槽（`p3→+0xC, p4→+0x8`，与 `FUN_6f6995b0`
//! 完全一致），以 `ECX=[this+8]` 分别调 `FUN_6f6d0260(&key)`（int）与
//! `FUN_6f6d02c0(&key)`（str，在库 `wsimev14-a` 引闭），`RET 0x10`；caller 双侧 7+7
//! 严格对称（双通道 1:1 全等，0 E9，0 DW）＝int 核 7 站 {6f68f4a0,6f68f540,6f68f5e0,
//! 6f68f690,6f690290,6f690480,6f6904a0}／str 核 7 站 {6f68f730,6f68f7d0,6f68f870,
//! 6f68f920,6f690b90,6f690d80,6f690da0}。**底层读核 `FUN_6f6d0260`（93B
//! `[0x6f6d0260,0x6f6d02bd)` 7 块）`'maxl'` 特判门**＝先 `FUN_6f6d0090(&key,0)` 命中
//! 直返 `[entry+0x10]`（对照 `FUN_6f6d02c0` 43B 返 `entry+0x10` 串指针）；未命中时若
//! `key[+4]==0x6d61786c ('maxl')` 且 `vt+0x18() ∈ {4 (Ability), 6 (Upgrade)}`，直调
//! `vt+0x4(key[+0])` 返等级上限，否则回退 `FUN_6f6cdf50(&key)`（对照 `FUN_6f6d02c0`
//! 回退 `FUN_6f6ce1d0`）＝上段①③「`"maxlevel"` 求和」链尾自定义表兜底读法定谳。
//! 本节纯登记零行为。
//! **EV33 定谳面消费＝`'maxl'` 门未命中侧双通道全闭＋`CCustomUpgradeData` vftable
//! 与 `vt+0x4` 孪生体（WSIM-W30 纯消费注记级 R327〔开工 fetch 后 HEAD c4fdfe67＝
//! WSIM-EV33 R326 落库提交；台账末节实读 R326＝任务书预判顺延零撞号；班中 HEAD
//! 前移逐笔现读核归属均零涉本窗触及件〕，2026-12-14；单源＝`docs/evidence/e0340.md`
//! 增补二十三①..⑨，零行为改动）**＝上段 EV32「否则回退 `FUN_6f6cdf50(&key)`」指认
//! 展开（上段原文不回改，以本段展开为准）＝EV32 增补二十二③「兜底读法」未命中侧
//! 双通道自此全闭。**①`FUN_6f6cdf50`（102B `[0x6f6cdf50,0x6f6cdfb5)` 4 块）＝未命中
//! 回退体全闭**＝`[+0x28]` 父库门（基构造体 `FUN_6f6bf790` 置零＝`CCustomObjectData`
//! 布局 `[+0x24]` 脏旗/`[+0x28]` 父库）→父库在场 `FUN_6f6ddd80(&key,0)` 在场检查→
//! 命中递归 `FUN_6f6d0260(&key)`；默认路径＝20B 键复制→键首 dword `FUN_6f6cd480`
//! （58B，24B 步长父 4CC 映射，EV32 在档）换算基 id→`vt+0x8(&mapped_key)`→
//! `FUN_6f6cdfc0`（`&mapped_key` 栈参穿透）；caller 双通道 1:1 恰 2 站
//! {`0x6f6d02a9`∈`FUN_6f6d0260`, `0x6f6e470c`∈`FUN_6f6e4700`}＝E8=2/E9=0/盘外
//! dword=0 三通道。**②`FUN_6f6d0090`（364B `[0x6f6d0090,0x6f6d01fb)` 19 块）＝
//! 自定义表查址核全闭**＝三级 id 查址（`FUN_6f6cc790` 表一 `[+0xc]`/`FUN_6f6cb5e0`
//! 表二 `[+0x1c]`）→两未中且建槽旗：`FUN_6f6d57e0` 域判→`FUN_6f6dc120` 表一建槽
//! `[+0x4]`/父库在场 `FUN_6f6c9dd0`＋`FUN_6f6cd480` 映射对表二建槽 `[+0x14]`（均置
//! 脏 `[+0x24]=1`）；id 命中→id 描述符 **24B 步长** `[表基+idx*0x18]`→
//! `FUN_6f6cc580` 字段查址→未中且建槽旗：`FUN_6f6dc190` 建 **0x418B 记录**
//! （`rec[0]=field/rec[4]=FUN_6f6ce870(field)/rec[8]=key[3]/rec[0xC]=key[2]/
//! rec[0x410]=DAT_6fbb81d4` 全局缺省）→返 `idx*0x418+[desc+0x10]`（命中通道
//! `FUN_6f6d0260` 直取 `[entry+0x10]`＝值 dword）；callers 16 站全表在档（raw
//! ev33-a [8]）。**③`FUN_6f6e4700`（69B 5bb）＝int 设置器＝「读-改-仅变写＋脏旗」
//! 形**＝`FUN_6f6cdf50(&key)` 现值读→等值短路 `FUN_6f6e1740`（体未闭＝沿留）→
//! 不等 `FUN_6f6d0090(&key,1)` 建槽→`record[+0x10]!=param_2` 才写 `[+0x10]=param_2`
//! 并置脏 `[this+0x24]=1`。**④`FUN_6f6cdfc0`（247B 6bb）＝基表值读/应用尾**＝
//! `FUN_6f6e6090(field)`＋`FUN_6f6c62f0` 有效门（`type==0x24` 例外）→
//! `FUN_6f6cae10(&key, buf[1024], 0x400, 1)` 基表字段文本→无记录 `FUN_6f6de410`
//! 槽号（-1→0）→`FUN_6f6ce0c0` 型转换返值；有记录走记录对象 `vt+0x8` 写值＋
//! `[+0x1cc]` 暂存恢复。**⑤`CCustomUpgradeData::vftable=0x6fa4de9c` 三通道定谳**＝
//! 工厂 asm `case6` 块 `0x6f69575e`→`0x6f69578e MOV [ESI],0x6fa4de9c`＋跳转表字节
//! `dword[0x6f695884+6*4]=0x6f69575e`＋`vt+0x18` getter 返 6 互证；**CCustomData
//! 七族 vtable 常量全表** {Unit `0x6fa4ddec`/Item `0x6fa4de14`/Destructable
//! `0x6fa4dec4`/Doodad `0x6fa4deec`/Ability `0x6fa4de44`/Buff `0x6fa4de6c`/Upgrade
//! `0x6fa4de9c`} 各 10 槽 0x28 步距尾槽跨族共享；Ghidra 工厂伪码 case5/case6 源行
//! 互换＝以跳转表字节＋getter 返值定谳。**⑥`vt+0x4` 孪生体全闭**＝`FUN_6f6dd7c0`
//! （Upgrade 槽 56B `RET 0x4`）＝20B 栈键 {id, **DAT_6fbed3d0**, 0,0,0}→尾调
//! `FUN_6f6d0260`（this 透传）；`FUN_6f6dd780`（Ability 槽，逐指令孪生）＝
//! DAT_6fbed3cc；递归有界＝键 field≠'maxl'，二次入 `FUN_6f6d0260` 走
//! `FUN_6f6d0090` 命中/回退通道不再触门。**⑦运行期 field 常量静态定谳**＝
//! `DAT_6fbed3cc`/`DAT_6fbed3d0` 文件像 0（`.data` rawsz=0x5f000<VA 偏移 0x943cc
//! 零填充虚尾＝E-0269 先例同型）；装载期动态 init 直线 writer `FUN_6f017800`（43B）
//! imm `0x616C6576`→`MOV [0x6fbed3cc],EAX`＝**DAT_6fbed3cc=0x76656C61（LSB 先
//! 'alev'）**；`FUN_6f017a00`（43B）imm `0x676C766C`→**DAT_6fbed3d0=0x6C766C67
//! （'glvl'）**；两 writer .text E8/E9 census=0、各恰一 dword 引用＝相邻 `.rdata
//! 0x6f950808/0x6f95080c` 动态初始化表槽（模块装载期执行＝值确定性成立）。**⑧
//! `vt+0x18` 型别 getter 三件钉死门语义**＝Upgrade `FUN_6f6962b0` `MOV EAX,6;RET`/
//! Ability `FUN_6f696250` `MOV EAX,4;RET`/Unit `FUN_6f6962a0` `XOR EAX,EAX;RET`
//! （33 形）＋Unit `vt+0x4`＝`FUN_6f696100` 恒零桩 `RET 0x4`＝门 `∈{4,6}`＝「this
//! 是 CCustomAbilityData/CCustomUpgradeData」逐字节定谳（Unit 侧不可达）。**⑨
//! `vt+0x8`＝懒单例访问器（非基读体）**＝`0x6f695cc0`（E9→`FUN_6f7062d0` 133B）/
//! `0x6f695c60`（E9→`FUN_6f700560` 133B）：`DAT_6fbed4bc`/`DAT_6fbed4b4` 懒惰时
//! `Ordinal_401(0x224, "…WEUtilities.cpp", 0xd6e/0xd6c)` 分配 548B→ctor
//! `FUN_6f6c05f0`（Upgrade 元数据库）/`FUN_6f6bf480`（Ability）→写单例槽；`&key`
//! 栈参穿透成 `FUN_6f6cdfc0(singleton,&mapped_key)`（1 参 thiscall 无清栈）。
//! **语义总收口（`'maxl'` 门全链定谳）**＝`FUN_6f6d0260(key{id,'maxl',…})` 未命中且
//! this∈{Ability,Upgrade}→`vt+0x4(id)`→键 {id, LSB-first('alev'/'glvl')} 复入→
//! 命中自定义记录返 `[rec+0x10]`；未命中→`FUN_6f6cdf50`：父库在场且 `FUN_6f6ddd80`
//! 在场→父库递归；否则 `FUN_6f6cd480` id 映射→`vt+0x8` 元数据库单例→`FUN_6f6cdfc0`
//! 基表读（1KB 文本缓冲＋`FUN_6f6ce0c0` 型转换）＝「maxlevel 请求→能力 Levels/
//! 升级 Growth Levels 实存字段转译」闭环＝㉖段③「`"maxlevel"` 求和」链尾自定义表
//! 兜底读法全链定谳。依赖族沿留（证据侧 R326 沿留①②③维持，本窗只登记不消费）＝
//! `FUN_6f6cdfc0` 依赖族深体 {`FUN_6f6e6090`,`FUN_6f6c62f0`,`FUN_6f6cdb70`,
//! `FUN_6f6cae10`,`FUN_6f6de410`,`FUN_6f6ce0c0`}＋元数据库单例 ctor
//! {`FUN_6f6c05f0`,`FUN_6f6bf480`}＋`FUN_6f6e4700` 等值短路支 `FUN_6f6e1740` 体＝
//! 低优按需。本节纯登记零行为。
//! **EV35 定谳面消费＝依赖族勘正两笔＋沿留清账（WSIM-W31 消费注记级 R336〔开工
//!   fetch 后 HEAD 3a4ca383＝MENU-W30 R245 落库提交；台账末节实读 R335＝
//!   CAM-EDGE-EV 沿留指针 R336 起＝本窗顺延取号零撞号；零 REA job 零新 E-ID
//!   零行为改动；班中在途 CAM-EDGE-EV2/HUD-PRESENT-EV/RENDER-EV-99'' 逐笔核
//!   归属均零涉本窗触及件〕，2026-12-14；单源＝`docs/evidence/e0340.md`
//!   增补二十五①..⑨〔R333/29033fc1〕＋增补二十四①..⑨〔R328 在库＝EV34
//!   勘正笔消费欠账随本段一并清账，普查命中归本域〕，零行为改动）**＝上段
//!   EV33 段尾「依赖族沿留…低优按需」自此清账（上段原文不回改，以本段为准）：
//! - **勘正笔两件（上段④「`FUN_6f6e6090(field)`＋`FUN_6f6c62f0` 有效门」记法
//!   收窄）**＝`FUN_6f6c62f0`＝**类型 id→基类旗读**（增补二十五②勘正笔 B：
//!   EV34②「field-id 有效门」名收窄，机制字节不变）；`FUN_6f6e6090`＝**字段
//!   类型名读封装**（增补二十五⑨勘正笔：EV34①「显示名读封装」收窄，vt+0x14
//!   第二参＝串面选择码 6=类型名面→`FUN_6f6cc910` 58B 类型名→id 线性映射器
//!   遍历 74 项 WE 字段类型名表 [0x6fa51248,0x6fa515c0) 12B×74 {+0 类型名串，
//!   +4 基类旗 0=int/1=real/2=unreal/3=string〔census 0×18/1×1/2×1/3×54〕，
//!   +8 aux −1 仅 int/real/unreal 三原语}＝增补二十五①）。
//! - **沿留清账**＝依赖族六件 {`FUN_6f6e6090`,`FUN_6f6c62f0`,`FUN_6f6cdb70`,
//!   `FUN_6f6cae10`,`FUN_6f6de410`,`FUN_6f6ce0c0`}（体级＝增补二十四①③④⑤⑥
//!   ＋增补二十五②⑨勘正收口）＋元数据库单例 ctor 两件 {`FUN_6f6c05f0`,
//!   `FUN_6f6bf480`}（增补二十四⑦）＋`FUN_6f6e4700` 等值支 `FUN_6f6e1740`＝
//!   **记法勘正：上段③「等值短路 `FUN_6f6e1740`（体未闭＝沿留）」收窄——体级
//!   397B 已闭〔增补二十四⑧〕且语义＝等值支调用删除原语移除自定义覆盖条目后
//!   即返＝覆盖冗余即回收〔增补二十四⑨勘正笔；基表即真值模式，自定义表只存
//!   与基表的差量〕**＝全闭。**EV33③「4CC 键」串化半闭 join**＝INI 分节模型
//!   定谳〔增补二十五⑤⑥〕＝节名＝对象 4CC 串（`FUN_6f6c8d00` 31B dword→5B
//!   LSB 先展开）、键名＝canonical 字段名（`FUN_6f6cae10` 显示名+序号）→
//!   `FUN_6f6cdf00` 65B 双支 {this[+0x21c] 记录文档在场→`FUN_6f18b030`／缺席
//!   →`FUN_6f701dd0` 默认 Profile 带原语〔体未闭＝沿留〕}；SLK 列 intern 取序
//!   仍归 E-0229 解析域维持。新沿留接转（R337 起）＝`FUN_6f701dd0` 体级/
//!   `FUN_6f12070c` IAT thunk 精名/`FUN_6f6cde00` 两 caller {`FUN_6f6cb0f0`,
//!   `FUN_6f6cdd90`} 体级/表型 1..11 完整业务语义对合＝低优按需〔E-0229 域续，
//!   详目见台账 R335 节沿留移交〕。本节纯登记零行为。

/// 资源 id（db90 第一参；金木包装 db10/db50 的内部 id）。
pub mod res {
    /// 金（db10 包装；格链 +0x50 余额/+0x110 费率/+0x170 累计）。
    pub const GOLD: i32 = 1;
    /// 木（db50 包装；+0x60/+0x120/+0x180）。
    pub const LUMBER: i32 = 2;
}

/// JASS playerstate 常量（语料 common.j ConvertPlayerState 实值，
/// `ev-r3-verdict_blizzardj.txt` 1252-1268 行）。
pub mod player_state {
    /// PLAYER_STATE_GAME_RESULT。
    pub const GAME_RESULT: i32 = 0;
    /// PLAYER_STATE_RESOURCE_GOLD（×10 域）。
    pub const RESOURCE_GOLD: i32 = 1;
    /// PLAYER_STATE_RESOURCE_LUMBER（×10 域）。
    pub const RESOURCE_LUMBER: i32 = 2;
    /// PLAYER_STATE_RESOURCE_HERO_TOKENS。
    pub const RESOURCE_HERO_TOKENS: i32 = 3;
    /// PLAYER_STATE_RESOURCE_FOOD_CAP。
    pub const RESOURCE_FOOD_CAP: i32 = 4;
    /// PLAYER_STATE_RESOURCE_FOOD_USED（RAW 显示域）。
    pub const RESOURCE_FOOD_USED: i32 = 5;
    /// PLAYER_STATE_GOLD_UPKEEP_RATE（百分比 RAW 域）。
    pub const GOLD_UPKEEP_RATE: i32 = 13;
    /// PLAYER_STATE_LUMBER_UPKEEP_RATE。
    pub const LUMBER_UPKEEP_RATE: i32 = 14;
    /// PLAYER_STATE_GOLD_GATHERED（×10 域，写不钳）。
    pub const GOLD_GATHERED: i32 = 15;
    /// PLAYER_STATE_LUMBER_GATHERED。
    pub const LUMBER_GATHERED: i32 = 16;
}

/// 存储钳（db90 write-B：`CMP 0x989680`/`SAR 1f;NOT;AND` 对称形，
/// 仅 id∈{1,2} 施加；存储域=显示×10）。
pub const STORE_CLAMP: i64 = 10_000_000;

/// 分位选择（db90 report 支 `LEA EAX,[id+0xb]; CMP 1,EAX; SBB; AND ~8; ADD 0xa`）：
/// `1 < (id+0xb) as u32` → 1，否则 10（金木恒 1）。
fn divisor_of(id: i32) -> i64 {
    if 1 < (id.wrapping_add(0xb)) as u32 {
        1
    } else {
        10
    }
}

/// write-B 钳位适用谓词（`LEA EAX,[id-1]; CMP EAX,1; JA skip`——id−1 ≤ 1
/// 无符号，即 id∈{1,2}）。
fn clamp_balance_applies(id: i32) -> bool {
    (id.wrapping_sub(1)) as u32 <= 1
}

/// write-A 钳位适用谓词（`LEA ECX,[id+0x11]; CMP ECX,1; JA skip`——id+0x11
/// ≤ 1 无符号；金木（12/13）恒不钳）。
fn clamp_gathered_applies(id: i32) -> bool {
    (id.wrapping_add(0x11)) as u32 <= 1
}

/// 账本通知（FUN_6f039900 值变更通知 FUN_6f10d5d0(old,0) 与
/// FUN_6f249140 统计的承载面——journal 化，不推导域外效果）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LedgerNote {
    /// 格值变更（值通知等价承载；old/new=存储域）。
    CellChanged {
        /// 格位语义名。
        cell: &'static str,
        /// 旧值。
        old: i64,
        /// 新值。
        new: i64,
    },
    /// 统计计数（FUN_6f249140(key, value)；key=id+0x10 汇报支 / id+0xe 尾支）。
    Stat { key: u32, value: i64 },
    /// 同盟分享支：对槽位递归入了账。
    ShareApplied { slot: i32, amount: i64 },
    /// 维护费折减额（report 支产物，实际折减量）。
    Upkeep { amount: i64 },
}

/// 单玩家资源账本（格位语义名承载；offset 见档头勘正段）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerLedger {
    /// 金余额（+0x50，JASS s1；×10 存储域，钳 ±10⁷）。
    pub gold: i64,
    /// 木余额（+0x60，s2；同上）。
    pub lumber: i64,
    /// 食物占用（+0x90，s5；RAW 显示域——`FUN_6f23dac0` 直写无缩放）。
    pub food_used: i32,
    /// 食物占用历史峰值（+0x24c；`CMP/JBE skip` 只升不降——E-0340EV2 ③
    /// 定名升级〔原「食物峰值」〕；delta 源＝`FUN_6f662960`＝record[0x17]）。
    pub food_peak: i32,
    /// 金累计采集（+0x170，s15；×10 域，写不钳）。
    pub gold_gathered: i64,
    /// 木累计采集（+0x180，s16；同上）。
    pub lumber_gathered: i64,
    /// 金维护费率（+0x110，s13；百分比 RAW 域；写方=gameplay 常量/JASS 显式）。
    pub gold_upkeep_rate: i32,
    /// 木维护费率（+0x120，s14）。
    pub lumber_upkeep_rate: i32,
    /// 同盟分享表金列（state+0x1e4 起 12 槽百分比；写方未证=e0256 未决⑪，
    /// 显式输入）。
    pub share_gold: [i32; 12],
    /// 同盟分享表木列（state+0x1e4+0x34 起 12 槽）。
    pub share_lumber: [i32; 12],
    /// 自有槽位字节（state+0x30；分享循环跳过用）。
    pub own_slot: i32,
    /// 预定格（`FUN_6f3eeec0` 入队 `−(flag)`/`FUN_6f3dd7e0` 取消 `+1` 的
    /// ECX 折叠格——身份未钉〔候选=食物预定域〕，方向按 asm 原样转录）。
    pub reserve_cell: i32,
}

impl PlayerLedger {
    /// db90 余额格读（write-B 目标；id 1/2 外返回 0——域外格本模型不载）。
    fn balance(&self, id: i32) -> i64 {
        match id {
            res::GOLD => self.gold,
            res::LUMBER => self.lumber,
            _ => 0,
        }
    }

    /// db90 累计格读（write-A 目标）。
    fn gathered(&self, id: i32) -> i64 {
        match id {
            res::GOLD => self.gold_gathered,
            res::LUMBER => self.lumber_gathered,
            _ => 0,
        }
    }

    /// db90 费率格读（report 支头读目标）。
    fn rate(&self, id: i32) -> i32 {
        match id {
            res::GOLD => self.gold_upkeep_rate,
            res::LUMBER => self.lumber_upkeep_rate,
            _ => 0,
        }
    }

    /// db90 write-B 尾段（余额 += working；id∈{1,2} 钳；值变更通知由
    /// 调用方 journal 统一承载——本方法只写格）。
    fn write_balance(&mut self, id: i32, working: i64, notes: &mut Vec<LedgerNote>) {
        let old = self.balance(id);
        let mut new = old + working;
        if clamp_balance_applies(id) {
            new = new.clamp(-STORE_CLAMP, STORE_CLAMP);
        }
        let cell_name = if id == res::LUMBER { "lumber" } else { "gold" };
        match id {
            res::GOLD => self.gold = new,
            res::LUMBER => self.lumber = new,
            _ => {}
        }
        notes.push(LedgerNote::CellChanged {
            cell: cell_name,
            old,
            new,
        });
    }

    /// 食物占用增减（`FUN_6f23dac0` 全式＝占用格提交体：RAW 域
    /// `cell += delta`；峰值 `state+0x24c = max(峰值, 新值)`——JBE skip
    /// 只升不降；无钳；delta 源＝`FUN_6f662960`＝record[0x17]＝占用成本
    /// ——E-0340EV2 ③ join）。返回新 RAW 值。
    pub fn food_delta(&mut self, delta: i32) -> i32 {
        self.food_used += delta;
        if self.food_used > self.food_peak {
            self.food_peak = self.food_used;
        }
        self.food_used
    }

    /// JASS SetPlayerState 写侧（0x6f1f6320+FUN_6f1cbea0：{0xf,0x10}×10 于
    /// native 层；{1,2}×10 且 >10⁷ 钳 10⁷ 于 bea0 层；其余恒等；
    /// <0x1a 值域门）。
    pub fn set_player_state(&mut self, state: i32, value: i32, notes: &mut Vec<LedgerNote>) {
        if state < 0 || state >= 0x1a {
            return;
        }
        match state {
            player_state::RESOURCE_GOLD | player_state::RESOURCE_LUMBER => {
                let stored = ((value as i64) * 10).min(STORE_CLAMP); // bea0 层正侧钳。
                let which = state == player_state::RESOURCE_LUMBER;
                let old = if which { self.lumber } else { self.gold };
                if which {
                    self.lumber = stored;
                } else {
                    self.gold = stored;
                }
                notes.push(LedgerNote::CellChanged {
                    cell: if which { "lumber" } else { "gold" },
                    old,
                    new: stored,
                });
            }
            player_state::GOLD_GATHERED | player_state::LUMBER_GATHERED => {
                let stored = (value as i64) * 10; // native 层 ×10（钳面无直证）。
                let which = state == player_state::LUMBER_GATHERED;
                let old = if which {
                    self.lumber_gathered
                } else {
                    self.gold_gathered
                };
                if which {
                    self.lumber_gathered = stored;
                } else {
                    self.gold_gathered = stored;
                }
                notes.push(LedgerNote::CellChanged {
                    cell: if which {
                        "lumber_gathered"
                    } else {
                        "gold_gathered"
                    },
                    old,
                    new: stored,
                });
            }
            player_state::RESOURCE_FOOD_USED => {
                let old = self.food_used as i64;
                self.food_used = value; // 恒等域。
                notes.push(LedgerNote::CellChanged {
                    cell: "food_used",
                    old,
                    new: value as i64,
                });
            }
            player_state::GOLD_UPKEEP_RATE => self.gold_upkeep_rate = value,
            player_state::LUMBER_UPKEEP_RATE => self.lumber_upkeep_rate = value,
            _ => {} // 其余 state 域外本账本不载（generic 面沿留）。
        }
    }

    /// JASS GetPlayerState 读侧（0x6f1e4080：{1,2,0xf,0x10} ÷10，其余恒等）。
    pub fn get_player_state(&self, state: i32) -> i32 {
        match state {
            player_state::RESOURCE_GOLD => (self.gold / 10) as i32,
            player_state::RESOURCE_LUMBER => (self.lumber / 10) as i32,
            player_state::GOLD_GATHERED => (self.gold_gathered / 10) as i32,
            player_state::LUMBER_GATHERED => (self.lumber_gathered / 10) as i32,
            player_state::RESOURCE_FOOD_USED => self.food_used,
            player_state::GOLD_UPKEEP_RATE => self.gold_upkeep_rate,
            player_state::LUMBER_UPKEEP_RATE => self.lumber_upkeep_rate,
            _ => 0,
        }
    }
}

/// 全玩家经济表（键=槽位）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Economy {
    /// 玩家账本（槽 0..12；缺席槽=惰性建）。
    pub players: std::collections::BTreeMap<i32, PlayerLedger>,
}

impl Economy {
    /// 取槽位账本（缺席即建零账本）。
    pub fn ledger(&mut self, slot: i32) -> &mut PlayerLedger {
        self.players.entry(slot).or_default()
    }

    /// 只读取槽位账本。
    pub fn peek(&self, slot: i32) -> Option<&PlayerLedger> {
        self.players.get(&slot)
    }

    /// db10 显示域包装（`db10(x)=db90(1, x*10, …)/10`——入参显示域，
    /// 返显示域）。
    pub fn gold_display(
        &mut self,
        slot: i32,
        amount: i32,
        report: bool,
        share: bool,
        track: bool,
        notes: &mut Vec<LedgerNote>,
    ) -> i32 {
        let r = self.apply(
            slot,
            res::GOLD,
            amount as i64 * 10,
            report,
            share,
            track,
            notes,
        );
        (r / 10) as i32
    }

    /// db50 木侧同构（`db50(x)=db90(2, x*10, …)/10`）。
    pub fn lumber_display(
        &mut self,
        slot: i32,
        amount: i32,
        report: bool,
        share: bool,
        track: bool,
        notes: &mut Vec<LedgerNote>,
    ) -> i32 {
        let r = self.apply(
            slot,
            res::LUMBER,
            amount as i64 * 10,
            report,
            share,
            track,
            notes,
        );
        (r / 10) as i32
    }

    /// db90 全式（`FUN_6f23db90(id, amount, report, share, track)`；
    /// amount=存储域；返=余量存储域）。
    ///
    /// 支序：0 短路 → report 支（费率格读→`(费率/分位)×amount/100` 截断→
    /// track 统计 key id+0x10）→ share≠0 时：逐盟友分账（12 槽百分比→
    /// `pct×余量/100` min 形→递归 `(share_amt, report=1, share=0, track=0)`→
    /// 记账量累增）+**write-A 累计格 += 分位×记账量** → report 折减
    /// （`余量 -= min(费率额, 余量)`）→ 余量 0 即返 → track 统计 key
    /// id+0xe → write-B 余额格 += 余量。
    pub fn apply(
        &mut self,
        slot: i32,
        id: i32,
        amount: i64,
        report: bool,
        share: bool,
        track: bool,
        notes: &mut Vec<LedgerNote>,
    ) -> i64 {
        if amount == 0 {
            return 0; // `TEST ESI,ESI; JNZ …; XOR EAX,EAX; RET`。
        }
        // report 支（费率格在源玩家上）。
        let report_value: i64 = if report {
            let p = self.ledger(slot);
            let rate = p.rate(id) as i64;
            let v = (rate / divisor_of(id)) * amount / 100;
            if track {
                notes.push(LedgerNote::Stat {
                    key: (id + 0x10) as u32,
                    value: v,
                });
            }
            v
        } else {
            0
        };
        let mut working = amount;
        if share {
            let mut recorded = amount; // [EBP+0xc] 记账量（分享出额累增）。
                                       // 借用拆解：先取快照再逐盟友递归（self 可变借用）。
            let (own, pcts): (i32, Vec<i32>) = {
                let p = self.ledger(slot);
                let col: Vec<i32> = (0..12)
                    .map(|i| {
                        if id == res::LUMBER {
                            p.share_lumber[i]
                        } else {
                            p.share_gold[i]
                        }
                    })
                    .collect();
                (p.own_slot, col)
            };
            for ally in 0..12i32 {
                if working == 0 {
                    break;
                }
                if ally == own {
                    continue; // 源槽跳过（MOVZX [state+0x30] 比对）。
                }
                let pct = pcts[ally as usize];
                if pct == 0 {
                    continue;
                }
                let share_raw = pct as i64 * working / 100; // IMUL + /100 魔数截断。
                if share_raw == 0 {
                    continue;
                }
                let share_amt = share_raw.min(working); // CMOVL min 形。
                                                        // 盟友递归：(id, share_amt, report=1, share=0, track=0)。
                self.apply(ally, id, share_amt, true, false, false, notes);
                notes.push(LedgerNote::ShareApplied {
                    slot: ally,
                    amount: share_amt,
                });
                recorded += share_amt;
                working -= share_amt;
            }
            // write-A：累计格 += 分位×记账量（id∈{1,2} 不钳）。
            let old = self.ledger(slot).gathered(id);
            let new = old + divisor_of(id) * recorded;
            let clamped = if clamp_gathered_applies(id) {
                new.clamp(-STORE_CLAMP, STORE_CLAMP)
            } else {
                new
            };
            {
                let p = self.ledger(slot);
                match id {
                    res::GOLD => p.gold_gathered = clamped,
                    res::LUMBER => p.lumber_gathered = clamped,
                    _ => {}
                }
            }
            notes.push(LedgerNote::CellChanged {
                cell: if id == res::LUMBER {
                    "lumber_gathered"
                } else {
                    "gold_gathered"
                },
                old,
                new: clamped,
            });
        }
        // report 折减（`余量 -= min(费率额, 余量)`）。
        if report {
            let reduce = report_value.min(working);
            working -= reduce;
            if reduce != 0 {
                notes.push(LedgerNote::Upkeep { amount: reduce });
            }
        }
        if working == 0 {
            return 0; // `TEST ESI,ESI; JZ` 尾——零写零通知。
        }
        if working > 0 && track {
            notes.push(LedgerNote::Stat {
                key: (id + 0x0e) as u32,
                value: working,
            });
        }
        self.ledger(slot).write_balance(id, working, notes);
        working
    }

    /// HUD StateReader 适配（`game_hud::resources::resource_readout` 消费）：
    /// 返回 raw 存储值（÷10 由消费侧 `player_state_read` 施加）；
    /// 缺席槽/未载 state=结构化 None。
    pub fn state_reader(&self) -> impl Fn(i32, i32) -> Option<i32> + '_ {
        move |slot, state| {
            let p = self.players.get(&slot)?;
            match state {
                player_state::RESOURCE_GOLD => Some(p.gold as i32),
                player_state::RESOURCE_LUMBER => Some(p.lumber as i32),
                player_state::GOLD_GATHERED => Some(p.gold_gathered as i32),
                player_state::LUMBER_GATHERED => Some(p.lumber_gathered as i32),
                player_state::RESOURCE_FOOD_USED => Some(p.food_used),
                player_state::GOLD_UPKEEP_RATE => Some(p.gold_upkeep_rate),
                player_state::LUMBER_UPKEEP_RATE => Some(p.lumber_upkeep_rate),
                _ => None,
            }
        }
    }
}

/// FoodCeiling 读取（`FUN_6f029ec0`：缓存 DAT_6fb5930c；ini 档有
/// "FoodCeiling" → 值钳 [1,300]（<1→1、>300→300）；否则默认表
/// `DAT_6f951e90[min(exp,2)]`——**表内容未 dump=显式输入**）。
pub fn food_ceiling(default: i32, custom: Option<i32>) -> i32 {
    match custom {
        Some(v) => v.clamp(1, 300),
        None => default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deposit_full_chain_upkeep_and_gathered() {
        // 入账 (amt,1,1,1)：费率 30% → 累计 +amt、余额 +amt−30%、双统计。
        let mut eco = Economy::default();
        eco.ledger(0).gold = 10_000; // 显示 1000。
        eco.ledger(0).gold_upkeep_rate = 30;
        eco.ledger(0).own_slot = 0;
        let mut n = Vec::new();
        let r = eco.gold_display(0, 100, true, true, true, &mut n);
        assert_eq!(r, 70, "余量=100−30（维护费）显示域");
        let p = eco.peek(0).unwrap();
        assert_eq!(p.gold, 10_000 + 700, "余额 +700（存储域）");
        assert_eq!(p.gold_gathered, 1_000, "累计 +全额 1000");
        assert!(n.iter().any(|x| matches!(
            x,
            LedgerNote::Stat {
                key: 0x11,
                value: 300
            }
        )));
        assert!(n.iter().any(|x| matches!(
            x,
            LedgerNote::Stat {
                key: 0xf,
                value: 700
            }
        )));
        assert!(n
            .iter()
            .any(|x| matches!(x, LedgerNote::Upkeep { amount: 300 })));
    }

    #[test]
    fn deduct_zero_flags_only_balance() {
        // 扣费 (−amt,0,0,0)：零旗=不动累计格、无费率、无统计。
        let mut eco = Economy::default();
        eco.ledger(1).gold = 5_000;
        eco.ledger(1).own_slot = 1;
        let mut n = Vec::new();
        eco.gold_display(1, -200, false, false, false, &mut n);
        let p = eco.peek(1).unwrap();
        assert_eq!(p.gold, 5_000 - 2_000);
        assert_eq!(p.gold_gathered, 0, "扣费不动累计格（share=0 跳 write-A）");
        assert!(!n.iter().any(|x| matches!(x, LedgerNote::Stat { .. })));
        assert!(!n.iter().any(|x| matches!(x, LedgerNote::Upkeep { .. })));
    }

    #[test]
    fn zero_amount_short_circuit() {
        let mut eco = Economy::default();
        eco.ledger(0).gold = 1_230;
        let mut n = Vec::new();
        let r = eco.gold_display(0, 0, true, true, true, &mut n);
        assert_eq!(r, 0, "0 短路返 0（XOR EAX,EAX）");
        assert_eq!(eco.peek(0).unwrap().gold, 1_230);
        assert!(n.is_empty(), "零写零通知");
    }

    #[test]
    fn share_allies_and_gathered_includes_shared() {
        // 分享：pct 50% 盟友拿走 min(50%×余量)，源累计含分享出额；盟友
        // 递归 report=1（自费率折减）。
        let mut eco = Economy::default();
        eco.ledger(0).own_slot = 0;
        eco.ledger(0).share_gold[1] = 50;
        eco.ledger(1).own_slot = 1;
        eco.ledger(1).gold_upkeep_rate = 20; // 盟友自维护费。
        let mut n = Vec::new();
        eco.gold_display(0, 100, false, true, false, &mut n);
        let p0 = eco.peek(0).unwrap();
        let p1 = eco.peek(1).unwrap();
        assert_eq!(p0.gold, 500, "源余额 +自留 500");
        assert_eq!(p0.gold_gathered, 1_500, "记账量=自留+分享出额");
        assert_eq!(p1.gold, 400, "盟友 500−20% 维护费");
        assert_eq!(p1.gold_gathered, 0, "盟友 share=0 → 不动其累计格");
        assert!(n.iter().any(|x| matches!(
            x,
            LedgerNote::ShareApplied {
                slot: 1,
                amount: 500
            }
        )));
    }

    #[test]
    fn food_raw_domain_and_peak() {
        // RAW 域（勘正 E-0256 §6 ×10）：±原值；峰值只升。
        let mut p = PlayerLedger::default();
        assert_eq!(p.food_delta(5), 5);
        assert_eq!(p.food_peak, 5);
        assert_eq!(p.food_delta(-3), 2);
        assert_eq!(p.food_peak, 5, "回落不降峰");
        // JASS 桥恒等。
        let mut n = Vec::new();
        p.set_player_state(player_state::RESOURCE_FOOD_USED, 7, &mut n);
        assert_eq!(p.get_player_state(player_state::RESOURCE_FOOD_USED), 7);
    }

    #[test]
    fn jass_state_bridge_roundtrip() {
        let mut p = PlayerLedger::default();
        let mut n = Vec::new();
        p.set_player_state(player_state::RESOURCE_GOLD, 500, &mut n);
        assert_eq!(p.gold, 5_000, "×10 存储");
        assert_eq!(
            p.get_player_state(player_state::RESOURCE_GOLD),
            500,
            "÷10 读"
        );
        p.set_player_state(player_state::GOLD_GATHERED, 12, &mut n);
        assert_eq!(p.gold_gathered, 120);
        assert_eq!(p.get_player_state(player_state::GOLD_GATHERED), 12);
        p.set_player_state(player_state::RESOURCE_GOLD, 2_000_000, &mut n);
        assert_eq!(p.gold, STORE_CLAMP, "bea0 层 >10⁷ 钳");
        p.set_player_state(0x1a, 5, &mut n); // 值域门静默。
    }

    #[test]
    fn balance_clamp_and_gathered_unclamped() {
        let mut eco = Economy::default();
        eco.ledger(0).own_slot = 0;
        let mut n = Vec::new();
        eco.gold_display(0, 500_000, false, false, false, &mut n);
        assert_eq!(eco.peek(0).unwrap().gold, 5_000_000);
        let mut n = Vec::new();
        eco.gold_display(0, 900_000, false, false, false, &mut n);
        assert_eq!(eco.peek(0).unwrap().gold, STORE_CLAMP, "写钳 10⁷");
        // 累计格不钳（write-A id∈{1,2} 跳钳）。
        let mut n = Vec::new();
        eco.gold_display(0, 2_000_000, false, true, false, &mut n);
        assert!(eco.peek(0).unwrap().gold_gathered > STORE_CLAMP);
    }

    #[test]
    fn upkeep_consuming_whole_deposit_skips_balance_write() {
        // 费率折减 ≥ 额 → 余量 0：`TEST/JZ` 尾——余额零写（余额=旧值）。
        let mut eco = Economy::default();
        eco.ledger(0).gold = 777;
        eco.ledger(0).gold_upkeep_rate = 100;
        eco.ledger(0).own_slot = 0;
        let mut n = Vec::new();
        let r = eco.gold_display(0, 50, true, true, true, &mut n);
        assert_eq!(r, 0);
        assert_eq!(eco.peek(0).unwrap().gold, 777, "余量 0 → 余额零写");
        assert_eq!(eco.peek(0).unwrap().gold_gathered, 500, "累计照记全额");
    }

    #[test]
    fn lumber_channel_and_food_ceiling() {
        // 木链独立 + 独立费率。
        let mut eco = Economy::default();
        eco.ledger(2).lumber = 1_000;
        eco.ledger(2).lumber_upkeep_rate = 10;
        eco.ledger(2).own_slot = 2;
        let mut n = Vec::new();
        eco.lumber_display(2, 60, true, true, true, &mut n);
        let p = eco.peek(2).unwrap();
        assert_eq!(p.lumber, 1_000 + 540, "木余额 +60−10%");
        assert_eq!(p.lumber_gathered, 600);
        // FoodCeiling。
        assert_eq!(food_ceiling(100, None), 100);
        assert_eq!(food_ceiling(100, Some(0)), 1, "<1→1");
        assert_eq!(food_ceiling(100, Some(999)), 300, ">300→300");
        assert_eq!(food_ceiling(100, Some(200)), 200);
    }

    #[test]
    fn hud_state_reader_raw_domain() {
        let mut eco = Economy::default();
        eco.ledger(0).gold = 12_340;
        eco.ledger(0).lumber = 5_670;
        let read = eco.state_reader();
        assert_eq!(
            read(0, player_state::RESOURCE_GOLD),
            Some(12_340),
            "raw 存储域"
        );
        assert_eq!(read(0, player_state::RESOURCE_LUMBER), Some(5_670));
        assert_eq!(read(9, player_state::RESOURCE_GOLD), None, "缺席槽=None");
    }
}
