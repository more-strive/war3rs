//! (l) 队内容注册面→执行域接线（E-0231 增补（WSIM-EV8 R239）§WS27＋增补
//! （WSIM-EV8B R240）增量消费；对局台账 R241 WSIM-W6 纯消费写码窗
//! 2026-12-11；R243 WSIM-W7 纯消费写码窗 2026-12-12 增补 WS29（WSIM-EV9
//! R242）臂内九件体级登记面；R245 WSIM-W8 纯消费写码窗 2026-12-12 增补
//! WS30（WSIM-EV10 R244）双微体＋三臂旁站双体＋ThresholdLis 域＋软减/除
//! ABI emu 定谳＋CAgentTimer 调度上壳对；R249 WSIM-W9 纯消费写码窗
//! 2026-12-12 增补 WS31（WSIM-EV11 R246）①②④⑥⑦＋WS32（WSIM-EV12 R248）
//! ①③④⑤⑥ 登记面（prov 域四体/调度域/类属 join/取消旗写读闭环/双旗装载
//! 体/朝向查询体——勘误注记三「两取反旗」＝一旗两测）——零 REA job、零
//! 新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）。
//!
//! # 证据契约
//!
//! 权威面＝`docs/evidence/e0231.md`「增补（WSIM-EV8·R239）」§WS27（fire 三门
//! ＋堆级注册面封闭＋prov 条目类定谳＋回注闭环＋落码闭合判定）＋「增补
//! （WSIM-EV8B·R240）」（缺口1 九生产方收口／缺口2 孤儿体收口／判定升级）；
//! 期望值源＝`evidence/summaries/e0231-ev8-static.txt`（sha256 `a9178033…a5012`，
//! 56/56）＋`evidence/summaries/e0231-ev8b-static.txt`（sha256 `d6b6ae06…5e97`，
//! 82/82，双跑同哈希）＋raw 四件 `evidence/raw/out-2026121113{1253-ws16p…/
//! 1258-ws16q…/1655-ws16r…/2553-ws16s…}.json` sha256 直钉；探针
//! `probe_e0231ev8_static.py`／`probe_e0231ev8b_static.py`。
//!
//! # R239→R240 判定升级与本刀落码边界
//!
//! R239「落码闭合判定＝不闭合（缺口1 prov 九生产方＋缺口2 0x6f036490 归下一
//! 取证窗）」→ R240 两缺口全收口＝「任务②『队内容注册面→执行域』接线＝
//! **机制层静态闭合可达**；余留＝命名面非机制面，不阻塞消费写码窗落码」。
//! 本模块承载机制层闭合项：**条目/池槽布局**（条目字段＝
//! [`crate::world_runtime::motion_dispatch`] E-0250 事实W 单源 const join，零
//! 复制）＋**三族 fire 门站表**（族号=WS10/WS12 全景同序；shell/walker/
//! 弹环/车道槽= [`WS3_FIRE_CHAIN`]/[`WS12_LANE_BODIES`]/[`WS10_QUEUE_WALK_HOSTS`]
//! 单源，测试锁 join）＋**fire 门续订门决策（两旗三测——R248 勘误注记三
//! (b)，见 [`fire_gate_decision`] 注）与池 free 尾段行为核**（68B asm
//! 机械转录）＋**prov 九生产方注册形表与阈值分裂门**（R240）＋**prov 排队
//! 体/插入原语/池模板站面**（R239）＋**孤儿体登记**。
//!
//! 不承载（沿留）：静态道/键语义名（命名面——R240 判定明示不阻塞；三键
//! LE 值序读法勘正见 [`PROV_PRODUCER_FORMS`] 注）；AI 域
//! `0x6f043670`（WS29 ⑧ 已定谳同族孪生关系，见 [`FN_INSERT_WRAPPER_F1_ORPHAN`]
//! 注，本体仍沿留）；三选择支业务语义名与 [请求+0x44] 键域归属（E-0267 §4
//! 域界沿留）；运行期生产方（供给面显式——同 [`super::async_idle`] 口径）。
//!
//! **tick 路钩接已收口（TICK-HOOK-W 窗，2026-12-12；台账轮号归台账窗）**：本表
//! 「执行域 join」三项的接线位已全部在档——族1＝分发站
//! （`tick_exec::TickExecDomain` 族1 执行面）、族3＝`vt+0x48` 委托单源
//! `world_runtime::motion_dispatch`、族4＝直调 `prmaps_patrol`；主队四族派发
//! 执行位＝GAME-TICK-W R228（`family_dispatch_lane`），**(l) 伴队 fire 执行位
//! ＝新 `script_runtime::tick_exec::pool_fire`**（`pool_lane_exec` lane→族
//! 执行位 join＋`on_async_idle_pump` 泵入口；族1(l) 派发目标域＝每队订阅映射
//! 未建＝零派发沿留）。旧读「tick 路钩接（`tick_consumers` 域外＝本刀文件域
//! 不含）」至此作废，本文件仍零行为面。
//!
//! **R244 沿留新面已闭账（WS31〔R246〕＋WS32〔R248〕定谳；R249 落注，详下文
//! WS31/WS32 登记面节）**＝`0x6f10e5b0`/`0x6f10e660`（dff0 双上游，体级
//! WS31 ①＋自身 callers WS32 ⑥＝单一共享 [`FN_PROV_DOUBLE_FLAG_LOADER`]）／
//! `0x6f11f510`（ac50 唯一直调宿主＝CPoPosBh vt+0x48 薄宿主，WS31 ⑦①）／
//! `0x6f037be0`（'agl' 门句柄槽同步体，WS31 ②）／`0x6f043590`
//! （CAgentTimerExtended vt slot9 装载体，WS31 ②）／`0x6f3c4e30`（非槽方法＝
//! 共享版本括号分派帮助体，WS32 ④）／`0x6f4c0c90`（InstanceGenerator<
//! CBuffCripple> vt+0x4c slot19，WS32 ④）／`FUN_6f11eb30` param_1 身份＝
//! CPoPosBh@NIpse（WS31 ⑦）／`FUN_6f10d700`＝CRlProperty::LoadFieldsFromStream
//! (reader) 形定谳（WS31 ⑦＋WS32 ④）／`FUN_6f04d4c0`/`6f04d4f0` 出参读原语对
//! （WS31 ①）／mgr+0x28 阈值槽语义名与 DAT_6fb59470 双阈值源（WS31 ⑥ 定谳
//! ＋e0250.md 勘误注记 ≈8e-7）。沿留余项＝6f4c0c90 [EDI+0xf0] 内嵌组件与
//! [EDI+0x30] owner 回退子对象类、6f3c4e30 括号记录 handler 对象类（39
//! caller 构造面未走）、流 reader/store 类 RTTI 名、取消旗写方普查 12 体
//! （已逐体闭账＝WSIM-EV13 ⑦〔R256〕R257 落注，见 [`PROV_CANCEL_FLAG_CENSUS`]
//! 注）、6f11e850 内层、6f045060 上游 callers（登记见各注）。
//!
//! **EV25 五带带铺收账（0x6f3a 带＝右键命令分派/拖拽臂域；WSIM-W22
//! 纯消费注记级 R299〔班中撞号让号＝OVL-BUCKET-EV 054a70af 占 R297＋CAM-OVLDOMAIN-EV 8c56c4fc 占 R298＝两度让号实取；首笔 1fdaebfb 陈旧基 BLOBFILE 静默删除 8c56c4fc 共享档增量＝订正笔重放〕，2026-12-13；单源＝`docs/evidence/e0340.md` 增补
//! 十五①，零行为改动）**＝本文件承载 0x6f3a 带订单/请求域归属登记
//! （任务书「request/order 域承载」分配；带铺总账＝unit_attrs/mod.rs
//! 头注⑳段）：右键命令分派核 FUN_6f3a62a0（1604B/84blk 三参形＝kind
//! 子码 `[ECX+0x14]&0x3ff` switch {2,6,4,0x100}：6f398950(坐标) 目标解析＋
//! 旗位组装 bit0=6f0576f0 查询/bit1=[+0x14]>>25/bit2=目标
//! [+0x5b8]&1∨6f392c10/bit3,4=可视锁 {6f272610≥2∧6f66ea60(1)∧6f3bedd0}；
//! 定位族 {6f3bee50,6f3beee0,6f3bef10,6f37cf00}＋分派族 {6f3ae540,
//! 6f3ae660,6f3ae5d0,6f3ae780}；param_3==0x57 特判；尾 6f38b940＋
//! 6f399f80/6f356e50）＝命令域分派核定位/分派族登记面〔下游八 callee
//! 体级按需沿留〕。二参形孪生 FUN_6f3a6af0（1448B/58blk；kind==4→
//! 6f398520+6f356e50 存档栈恢复；kind==2→恢复臂同 6f376d00 形；
//! kind==1 主臂 switch {2/6→6f3bee50→6f3ae540/6f3ae660；4→
//! [+0x14]&0x80000→'CloseEnoughRange' 配置一次性旗 DAT_6fbe6e54→
//! 6f37cf00/6f3bee80/6f3ae660；0x100→6f3bee80→6f3ae5d0}；尾
//! 6f668e40/6f398520/6f34fc10）＝**'CloseEnoughRange' 一次性旗消费宿主**
//! （攻击/命令域语义：配置读取→旗置位后一次性生效；旗体与文案运行期
//! 验证归 attack/命令域窗沿留）。CDragScroll 0x1a0068 臂 FUN_6f3a6a00
//! （103B/8blk＝e0335 臂表条目闭；门 6f34f3a0(EDX=1)；[e+0x28]∈{1,4}→
//! [CGameUI+0x250]→6f373650→取顶器 6f34f760→栈顶 slot3 vt+0xc(事件)
//! 直调→6f356e50；==2→6f3739e0(&[e+0x1c])；他键返 0）。12B argless
//! getter FUN_6f3ae4d0（`e84ba0feff8b804c020000c3`＝`E8→6f398520; MOV
//! EAX,[EAX+0x24c]; RET`＝拾取态对象取用，caller 实参 vestigial＝e0335
//! 调用边闭；产品既有承载注 game_input/modes.rs＝域窗文件零触碰对齐
//! 归其域窗）。本节纯登记零行为；带内余 3 宿主（引闭 {6f3a0f50=
//! e0335 注入体逐句/6f3a5da0=e0335 同形＋尾 6f356e50 恢复/6f3a6a70＝
//! e0335 消费方链 [e+0x28]==1→6f373ac0→6f379120}）引用即闭零重证。
//! **EV26 八 callee＋订单重推双体收账（WSIM-W23 纯消费注记级 R301，
//! 2026-12-13；单源＝`docs/evidence/e0250.md` 增补二十二①②③＋
//! `docs/evidence/e0340.md` 增补十六①②，零行为改动）**＝上节「下游八 callee
//! 体级按需沿留」销账，右键分派核 FUN_6f3a62a0 下游全闭：定位族四薄壳＝
//! p_flag 分岔委托（thiscall 栈参透传壳 39–54B/3blk）＝FUN_6f3bee50
//! （[EBP+0x1c]==0→FUN_6f2760d0 else FUN_6f276530；RET 0x18）/FUN_6f3beee0
//! （[EBP+0x18]==0→FUN_6f276350 else FUN_6f2767e0；RET 0x14）/FUN_6f3bef10
//! （[EBP+0x1c]≠0→5 push→FUN_6f276880 else 4 push→FUN_6f276350；RET 0x18）/
//! FUN_6f37cf00（[EBP+0x18]==0→FUN_6f2762b0 else FUN_6f276740；RET 0x14）＝
//! **0x6f276xxx 命令/ESC 带推入 wrapper 簇选择**（FUN_6f680620 推入原语
//! callers 面 {0x6f2760d0,0x6f276530} 在档 join＝e0250「命令消费带
//! 0x6f216xxx／ESC 带 0x6f276xxx」上游面）；分派族四体＝旗打包模板族（同
//! 模板 prologue 逐位重排 137–143B/1blk；源旗 word2 {bit4,bit2,bit3,bit1,
//! bit0}＋word1 {bit11→0x100、bit16→0x20、bit18→0x4}→packed ESI→push
//! {packed,&f2,&f1(,extra…)}→CALL）＝FUN_6f3ae540→FUN_6f69fcd0（RET 0x18）/
//! FUN_6f3ae660→FUN_6f69feb0（RET 0x1c）/FUN_6f3ae5d0→FUN_6f69fda0（RET
//! 0x20）/FUN_6f3ae780→FUN_6f6a02b0（RET 0x20）＝**UI 点单带 0x6f69xxx
//! 推入族直达**（FUN_6f680620 callers {6f69fcd0,6f69fda0,6f69feb0,6f6a02b0}
//! join；模板 asm 逐位排布以 raw 单源为准）。订单重推臂 FUN_6f5eb170
//! （0x6f5e 单位行为带；413B/14blk）：[+0x5c]&4 门（清零→返 0）→值源三支
//! {[+0x248]&8 置位→FUN_6f89c030→FUN_6f3f8270(1,1,0,1)→FUN_6f46f440
//! （GetOrAdd 'AIab' join）→[ability+0x50]→FUN_6f3fa330(out)＝能力缺省值；
//! 否则 FUN_6f5ea3f0(this,&cur,&target,ε 基址 CMOVZ {0x6fbeb6d0=
//! 9.54699281e-05f,0x6fbeb6dc=0.000229095371f})／[0x6fb59478]=0x7f7fffff＝
//! FLT_MAX 缺省哨兵}→vt+0xb8→FUN_6f03b720 取现点→FUN_6f03e260 现点等判：
//! 等→**FUN_6f680620(this,0xd0012,vt+0xec(0),&p1,&p2,0,0,1,1)＝订单
//! 0xd0012 直推**（e0250 推入原语 join）→OK→FUN_6f67e640(0xd0012,…)→
//! FUN_6f662bf0→FUN_6f675d20 收尾；不等→能力面重推 {vt+0xa0/vt+0xec/
//! vt+0x348}→FUN_6f680830→FUN_6f3f12b0(EDI,ESI,1)→FUN_6f675d20；0xd0012
//! 订单业务名＝E-0340EV2 订单注册表 348 对在档域（名面按需沿留）。分派核
//! caller 新站＝FUN_6f39a0e0 命令模式重入/重分派体（961B/63blk；0x6f3a 带
//! 增量：[param_1+8]&1==0∧param_2≠0→FUN_6f3a62a0(param_1,param_2,0) 三参形
//! 直调＝EV25 join 增量；param_2==4∧[iVar3]==0→FUN_6f3770b0(param_1,0)；
//! param_2==0→FUN_6f356e50；DAT_6fbe4238=CGameState→FUN_6f1c3330([+0x28])→
//! FUN_6f272380→FUN_6f1b9690→FUN_6f272610 链；站 0x6f39a370 [+0x24c] 未定谳
//! 维持）。**中段管道现态更新**（e0250 L41 沿留①对账）＝本窗闭 0x6f5eb170＋
//! 0x6f276xxx 簇四体＋八 callee wrapper 面；余上游 {0x6f1e8fd0/94b0/9710、
//! 0x6f216530/600、0x6f69d0c0 群其余}按需沿留。选集清理臂 FUN_6f270d00 订单
//! 面对齐（0x6f27 带；FUN_6f373c00(param_1,&snap,3,0,0xc,1,1,param_2==0,0)＝
//! 预算 0xc 第 5 直调站＝e0335 预算面 join）＝选择域承载注 game_input/
//! selection 系域窗零触碰（对齐归其域窗），本节只登记订单/分派域承载面。
//! 本节纯登记零行为。

use crate::world_runtime::motion_dispatch;

// ── 条目/池槽布局（E-0250 事实W 单源 join＋R239 队列头槽形新面） ──

/// 条目 due 键槽（＝[`motion_dispatch::ENTRY_OFF_DUE`] join；首入堆包装/
/// 重插臂写站）。
pub const CSI_REQUEST_SLOT_DUE: u32 = motion_dispatch::ENTRY_OFF_DUE;
/// 条目队列回指针槽（＝[`motion_dispatch::ENTRY_OFF_QUEUE`] join；fire 门
/// 重插臂 `MOV ECX,[entry+0xc]` 与出队尾段 `MOV EDX,[entry+0xc]` 同读）。
pub const CSI_REQUEST_SLOT_QUEUE: u32 = motion_dispatch::ENTRY_OFF_QUEUE;
/// 条目旗槽（＝[`motion_dispatch::ENTRY_OFF_FLAGS`] join）。
pub const CSI_REQUEST_SLOT_FLAGS: u32 = motion_dispatch::ENTRY_OFF_FLAGS;
/// 条目对象槽（＝[`motion_dispatch::ENTRY_OFF_COMP`] 同偏位；prov 域装填站
/// ＝[`PROV_OBJECT_SLOT_FILL_STATIONS`]，族1/2/3 三门同读 `MOV ECX,[entry+0x18]`）。
pub const CSI_REQUEST_SLOT_OBJECT: u32 = motion_dispatch::ENTRY_OFF_COMP;
/// 周期旗（＝[`motion_dispatch::ENTRY_FLAG_PERIODIC`] join；prov 排队体
/// `[prov+0x4e]` bit0→置位＝fire 门续订第一旗对接，R239 四要素）。
pub const ENTRY_FLAG_PERIODIC: u32 = motion_dispatch::ENTRY_FLAG_PERIODIC;
/// 撤旗/派发抑制位（＝[`motion_dispatch::ENTRY_FLAG_SUPPRESS`] join；
/// prov 排队体旧条目撤旗写方同位）。**语义名落定（WS32 ⑤〔R248；R249 落注〕）
/// ＝条目取消旗（cancel）**：写方＝[`FN_PROV_CANCEL_PRIMITIVE`]（幂等置旗
/// `OR dword [+0x10],0x10000`）＋[`FN_PROV_CANCEL_THIN`]＋排队替换/撤销全族
/// 18 站普查；读方＝fire 门两测（前门 kill＋派发后复检＝一旗两测）——
/// R240 产品面「旗 dword 高半算术位形」join 对合。
pub const ENTRY_FLAG_SUPPRESS: u32 = motion_dispatch::ENTRY_FLAG_SUPPRESS;
/// 入堆旗（＝[`motion_dispatch::ENTRY_FLAG_IN_HEAP`] join；首入堆包装/
/// 重插臂 `(flags&0xfffeffff)|0x20000` 置位）。
pub const ENTRY_FLAG_IN_HEAP: u32 = motion_dispatch::ENTRY_FLAG_IN_HEAP;
/// `word [entry+0x12]`＝旗 dword 高半（算术位形：0x12=0x10+2——fire 门
/// `MOVZX word [+0x12]` 取反判与 `SHR 0x10` 后取反判同指 bit16；位位 join
/// [`ENTRY_FLAG_SUPPRESS`]）。**旗在 fire 门处语义名落定（WS32 ⑤〔R248；
/// R249 落注〕＝`e0231.md` 勘误注记三 (b)）＝条目取消旗（cancel）——前门
/// 与 `SHR 0x10` 后门测的是同一 bit16（一旗两测，非 R239/R240 旧读「低半/
/// 高半 bit0 两取反旗」＝旗总数 2 非 3）。**
pub const FIRE_GATE_WORD_GATE_OFFSET: u32 = motion_dispatch::ENTRY_OFF_FLAGS + 2;
/// 池/队列头 free 链头槽（R239 WS27 新面：出队尾段 `[queue+0x38]` 头插）。
pub const CSI_REQUEST_POOL_FREE_HEAD_SLOT: u32 = 0x38;
/// 池/队列在用计数槽（出队尾段 `[queue+0x3c]`−−）。
pub const CSI_REQUEST_POOL_INUSE_COUNT_SLOT: u32 = 0x3c;
/// 池分配器上下文槽（prov 池 `+0x24`——R239 FUN_6f10aa60 asm）。
pub const CSI_REQUEST_POOL_ALLOC_CTX_SLOT: u32 = 0x24;
/// 池节点头域字节数（节点基=条目−4——4B 空闲链头域，E-0115 对合）。
pub const CSI_REQUEST_NODE_HEADER_BYTES: u32 = 4;

// ── 三族 fire 门站表（族号=WS10/WS12 全景同序；R239 WS27 callers 封闭） ──

/// 单族 fire 门侧站面（走查壳/walker/弹环/车道槽＝tick_consumers·tick_exec
/// 单源 [`WS3_FIRE_CHAIN`]/[`WS12_LANE_BODIES`]/[`WS10_QUEUE_WALK_HOSTS`]，
/// 本表不复制——测试锁 join）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FireGateFamily {
    /// fire 门体（68B；弹环 callers 恰 1＝本族弹环——执行域入口无旁路）。
    pub fire_gate: u32,
    /// 派发 vt 偏移（族1=槽3=`0x0c`／族2/3=槽18=`0x48`；对象槽
    /// [`CSI_REQUEST_SLOT_OBJECT`]，栈参=条目）。
    pub vt_dispatch_offset: u32,
    /// 本族弹环（fire 门唯一 caller；ws16q callees 双联＝弹环→pop core＋
    /// fire 门）。
    pub pop_loop: u32,
    /// 本族堆弹核（弹环 callees 双联另站；族2＝[`super::async_idle::FN_POP_CORE`]
    /// 同址 join）。
    pub pop_core: u32,
    /// 重插臂（fire 门续订支目标；callers=[对应 fire 门] 独占回注；族2/3＝
    /// [`super::async_idle::FN_REARM_F2`]/[`FN_REARM_F3`] 同址 join）。
    pub reinsert_arm: u32,
    /// sift-up 入堆核（首入包装/重插臂/插入原语三 caller——R239 堆级注册面
    /// 封闭；族2/3＝[`super::async_idle::FN_SIFT_UP_F2`]/[`FN_SIFT_UP_F3`]
    /// 同址 join）。
    pub sift_up_core: u32,
}

/// 三族 fire 门站表（族1=Agile/Timer trigger 域／族2=Relation·prov 域／
/// 族3=Behavior·comp 域；族4 无 (l) 伴队、fire=0x6f0371e0 直调分发器＝
/// [`WS3_FIRE_CHAIN`] 行 4 单源）。
pub const FIRE_GATE_FAMILIES: [FireGateFamily; 3] = [
    FireGateFamily {
        fire_gate: 0x6f03_70f0, // =tick_exec::va::FN_FAMILY1_FIRE join（测试锁）
        vt_dispatch_offset: 0x0c,
        pop_loop: 0x6f03_5100,
        pop_core: 0x6f03_1fc0,
        reinsert_arm: 0x6f03_6450,
        sift_up_core: 0x6f03_2650,
    },
    FireGateFamily {
        fire_gate: 0x6f03_7190,
        vt_dispatch_offset: 0x48,
        pop_loop: 0x6f03_51a0,
        pop_core: 0x6f03_21e0,
        reinsert_arm: 0x6f03_6530,
        sift_up_core: 0x6f03_27b0,
    },
    FireGateFamily {
        fire_gate: 0x6f03_7140,
        vt_dispatch_offset: 0x48,
        pop_loop: 0x6f03_5150,
        pop_core: 0x6f03_20d0,
        reinsert_arm: 0x6f03_64c0,
        sift_up_core: 0x6f03_2700,
    },
];

// ── fire 门续订门决策（两旗三测——R248 勘误注记三 (b)）＋池 free 尾段
//    （68B asm 机械转录行为核） ──

/// fire 门一步结局（续订门逐位——旗总数＝2〔bit0 周期＋bit16 取消〕；第三测
/// ＝同一 bit16 派发后复检＝一旗两测，`e0231.md` 勘误注记三 (b)；出队/回注
/// 二歧）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FireGateOutcome {
    /// 未过前门（弹出时撤旗 bit16 已置）＝不派发，直接出队。
    SuppressedDequeue,
    /// 派发后非周期（bit0==0）＝出队（池 free 回插尾段）。
    DispatchedDequeue,
    /// 派发回调置位撤旗（复门 `SHR 0x10` 取反判失败）＝出队。
    DispatchedCallbackSuppressedDequeue,
    /// 派发后周期 ∧ 未撤旗＝重插臂回注（[`FireGateFamily::reinsert_arm`]）。
    DispatchedRearm,
}

/// fire 门续订门决策（FUN_6f037140 asm 逐位机械转录；族1/2/3 同构——仅派发
/// vt 偏移随族异，旗位面同形）：前门 `MOVZX word[+0x12];NOT;TEST AL,1`
/// （取消旗 bit16 已置→不派发即出队）→vt 派发→`TEST AL,1`（周期）→
/// `SHR 0x10;NOT;TEST AL,1` 复门（**与前门同一 bit16——SHR 作用于 dword
/// [+0x10] 右移值＝word [+0x12]；派发回调执行期置位→取消续订，R248 ws16q
/// asm＋Ghidra 伪码双通道对拍＝勘误注记三 (b) 一旗两测**）→全过走重插臂，
/// 任一败落出队尾段。旗总数＝2（bit0 周期＋bit16 取消），非 R239/R240 旧读
/// 「低半/高半 bit0 两取反旗」三旗。
///
/// `flags_at_pop`＝弹出时 `[entry+0x10]` 读数；`flags_after_dispatch`＝派发
/// 回调返回后的重读数（asm `MOV EAX,[ESI+0x10]` 第二次装载；无自改时传同值）。
pub fn fire_gate_decision(flags_at_pop: u32, flags_after_dispatch: u32) -> FireGateOutcome {
    if flags_at_pop & ENTRY_FLAG_SUPPRESS != 0 {
        return FireGateOutcome::SuppressedDequeue;
    }
    if flags_after_dispatch & ENTRY_FLAG_PERIODIC == 0 {
        return FireGateOutcome::DispatchedDequeue;
    }
    if flags_after_dispatch & ENTRY_FLAG_SUPPRESS != 0 {
        return FireGateOutcome::DispatchedCallbackSuppressedDequeue;
    }
    FireGateOutcome::DispatchedRearm
}

/// 出队=池 free 回插尾段视图（`[queue+0x38]` 头／`[queue+0x3c]` 计数读数）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueuePoolView {
    pub free_head: u32,
    pub inuse_count: u32,
}

/// 出队尾段结果（asm `LEA ECX,[ESI-0x4]`→`MOV [ECX],旧头`→`DEC [EDX+0x3c]`
/// →`MOV [EDX+0x38],ECX` 四站机械转录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoolFreeTailResult {
    /// 节点基址（条目−[`CSI_REQUEST_NODE_HEADER_BYTES`]）。
    pub node_addr: u32,
    /// 写入节点 `[node]` 的旧 free 头值。
    pub stored_old_head: u32,
    /// 尾段后 `[queue+0x38]` 新头＝节点。
    pub new_free_head: u32,
    /// 尾段后 `[queue+0x3c]` 在用计数（−1；u32 回绕域同引擎 `DEC`）。
    pub new_inuse_count: u32,
}

/// 出队=池 free 回插尾段（68B asm 出队支机械转录；族1/2/3 同构）。
pub fn dequeue_pool_free_tail(queue: QueuePoolView, entry_addr: u32) -> PoolFreeTailResult {
    let node_addr = entry_addr.wrapping_sub(CSI_REQUEST_NODE_HEADER_BYTES);
    PoolFreeTailResult {
        node_addr,
        stored_old_head: queue.free_head,
        new_free_head: node_addr,
        new_inuse_count: queue.inuse_count.wrapping_sub(1),
    }
}

// ── 首入堆包装（R239：写 due 键＋旗形 0x20000＋sift-up；callers 双空） ──

/// 首入堆包装旗形掩码（`flags=(flags&0xfffeffff)|0x20000`：bit16 清＝撤旗清
/// ＋bit17 置＝入堆旗——R239/R240 两体同形）。
pub const INSERT_FLAGS_CLEAR_MASK: u32 = 0xfffe_ffff;
/// 首入堆包装置位旗（bit17＝[`ENTRY_FLAG_IN_HEAP`]）。
pub const INSERT_FLAGS_SET: u32 = 0x2_0000;

/// 族2 首入堆包装（FUN_6f036570；callers 双空＝间接进站——R239）。
pub const FN_INSERT_WRAPPER_F2: u32 = 0x6f03_6570;
/// 族3 首入堆包装（FUN_6f036500；callers 双空——R239）。
pub const FN_INSERT_WRAPPER_F3: u32 = 0x6f03_6500;
/// 族1 首入堆包装孤儿孪生体（FUN_6f036490；43B `[0x6f036490,0x6f0364ba)`——
/// **R240 缺口2 收口**：`[p+4]=*param_2` 显式 due 键写＋旗形 bit16 清/bit17
/// 置＋族1 sift-up＝族1 重插臂显式 due 孪生体；**callers=[]＝零直接引用站**
/// （孤儿形，`region_pool_inner::POOL_TAKE_SIMPLE_ORPHAN` 同款判据）。
///
/// **WS29 ⑧ 孤儿关系定谳（R242；R243 落注）＝同族孪生对、非同体**：AI 域
/// `FUN_6f043670`（127B）＝族1 堆首入包装体——`CSiRequest<CAgentTimer,K>`
/// 池标签（`s___AV__CSiRequest_VCAgentTimer__K_6fb7a8e0`）＝**池模板谱系+1
/// 第四族**（已知三族＝CProximityMap/CPrRelation/CPrBehavior）＋条目装填
/// `{+4=due,*param_4/+0x10=0x20000 旗/+0x18=param_1}`→族1 sift-up；callers
/// 恰 5=[0x6f042fc0,0x6f0430d0(StartCore),0x6f043260(排余段),0x6f0432c0,
/// 0x6f043b70(OnExpire)]＝e0330 G2 join（三站在档＋两新站）。本体
/// `FUN_6f036490`＝**显式 due 重插变体（零直接引用＝遗留构建变体候选第三
/// 实例**，与 WS27 三族重插臂平行＝族1 第四 sift-up 消费站但无生产方挂接；
/// `region_pool_inner::POOL_TAKE_SIMPLE` 判读同款）。两体本体级沿留。
pub const FN_INSERT_WRAPPER_F1_ORPHAN: u32 = 0x6f03_6490;
/// 孤儿孪生体体长（43B；R240 ws16s [2] info）。
pub const INSERT_WRAPPER_F1_ORPHAN_SIZE: u32 = 43;

// ── prov 域（族2）条目注册面：排队体／插入原语／池模板（R239 定谳） ──

/// prov 排队体（FUN_6f109e40；R239 四要素：旧条目 `[prov+0x1c]`→
/// `[旧+0x10]|=0x10000` 取消旗（站 `0x6f109e4f`＝WS32 ⑤ 取消旗写方普查
/// 18 站成员——排队替换支，R248 普查 join）＋选域 [`FN_PROV_ENQUEUE_SELECT`]＋
/// `[域+0x50]++` 序号＋eps 钳 [`PROV_ENQUEUE_EPS_CELL`]＋`[prov+0x4e]` bit0→
/// `[entry+0x10]|=1` 周期旗置位＝fire 门续订第一旗对接）。
pub const FN_PROV_ENQUEUE: u32 = 0x6f10_9e40;
/// prov 排队体选域体（FUN_6f108da0；`test [attr+0x14],0x80000000` 桶位形
/// ——camstate tween_registry 同址位形转录 join）。
pub const FN_PROV_ENQUEUE_SELECT: u32 = 0x6f10_8da0;
/// prov 排队体 eps 钳 cell（DAT_6fb59394）。
pub const PROV_ENQUEUE_EPS_CELL: u32 = 0x6fb5_9394;
/// prov 宿主周期旗槽（`[prov+0x4e]` bit0→条目周期旗；R239 四要素）。
pub const PROV_PERIOD_FLAG_SLOT: u32 = 0x4e;
/// prov 宿主旧条目槽（`[prov+0x1c]`——撤旗写站）。
pub const PROV_OLD_ENTRY_SLOT: u32 = 0x1c;
/// prov 插入原语＝CSiRequest&lt;CPrRelation&gt; 构造入堆体（FUN_6f10aa60；
/// 127B asm：池标签 [`PROV_POOL_TAG`] PUSH／prov 池 [`CSI_REQUEST_POOL_FREE_HEAD_SLOT`]/
/// [`CSI_REQUEST_POOL_INUSE_COUNT_SLOT`]/[`CSI_REQUEST_POOL_ALLOC_CTX_SLOT`] 槽形/
/// 入堆核=族2 sift-up；`[entry+0x18]`=调用方栈0 实参＝对象指针槽装填站
/// [`PROV_OBJECT_SLOT_FILL_STATIONS`]；`RET 0x14`——R239 定谳）。
pub const FN_PROV_INSERT_PRIMITIVE: u32 = 0x6f10_aa60;
/// prov 池 RTTI 名串地址（`CSiRequest<CPrRelation,…>` 池标签 0x6fb7f040）。
pub const PROV_POOL_TAG: u32 = 0x6fb7_f040;
/// prov 对象指针槽装填站对（`MOV [entry+0x18]`，调用方栈0 实参）。
pub const PROV_OBJECT_SLOT_FILL_STATIONS: [u32; 2] = [0x6f10_aaa7, 0x6f10_aaaa];
/// prov 插入原语 callers 恰 6 全列表（R239 计数＋R240 ws16q 全站化）：排队体
/// ＋WS24 表内三站＋两新站＋**交叉站两枚**（0x6f11eb30／0x6f11f280）。
/// **WS29 ⑨ 交叉站定谳（R242；R243 落注）**：0x6f11f280＝E-0323 增补⑹属性
/// 动画推进体**在档命中即引零重证**（选桶→entry+0x40 软加 delta→脏旗
/// 0x10000→inc [entry+0x50]→FUN_6f10aa60 观察者登记）；0x6f11eb30＝prov 道
/// +0xbc 槽域重排队体体级新（363B `[0x6f11eb30,0x6f11ec9a)`；callers=[]＝
/// **纯虚槽进入形——E-0323「期刊化族」定位在档→非孤儿判定**〔与
/// [`FN_INSERT_WRAPPER_F1_ORPHAN`] 遗留候选区分〕；头部 FUN_6f10b7c0 锚同步
/// ＝[prov+0x94]/[+0x98] 双请求槽第二写站→九槽链〔callee `FUN_6f0527b0`
/// **非软加**＝E-0250 L663「读档写穿」在档——WS29 ⑨「九槽链式软加」记法
/// 勘正成立＝`e0231.md` 勘误注记二 (c)；链语义重读归取证窗沿留〕
/// [prov+0xc0..0xe0] stride4→drain→[prov+0x9c] provider 行为数组头容器
/// 〔e0250 L743 join〕→
/// 选桶→FUN_6f10aa60 重排队→周期旗 `[条目+0x10]|=1` 门→**[prov+0xbc]=条目**
/// ＝WS24「+0xbc 槽域变体」写站坐实；param_1 对象身份＝**CPoPosBh@NIpse
/// 实例**（WS31 ⑦〔R246；R249 落注〕＝CPoPosBh vt+0x28 方法——e0250e L540
/// 钉值行 `+0x028 0x6f9609fc: 0x6f11eb30`∈段 [0x6f9609d4,0x6f960a34)
/// RTTI .?AVCPoPosBh@NIpse@@＋e0250h 紧凑表互证；callers=[]＝纯虚槽进入形
/// 宿主类坐实＝WS29 ⑨「期刊化族定位」类名面闭合））。
pub const PROV_INSERT_CALLERS: [u32; 6] = [
    0x6f10_9e40,
    0x6f10_a380,
    0x6f10_a3f0,
    0x6f10_a830,
    0x6f11_eb30,
    0x6f11_f280,
];
/// mgr 单例（＝[`motion_dispatch::MOTION_MANAGER`] join——prov 静道宿主基址）。
pub const MOTION_MANAGER: u32 = motion_dispatch::MOTION_MANAGER;
/// mgr 内嵌静态道偏移对（R240：`&DAT_6fbc5fcc`/`&DAT_6fbc5fd4`＝基址+0x1c/
/// +0x24 算术对合；业务名＝沿留命名面）。
pub const PROV_STATIC_LANE_FAR_OFFSETS: [u32; 2] = [0x1c, 0x24];

// ── prov 排队体九生产方注册形表（R240 缺口1 收口；ws16r 三站＋ws16s 六站） ──

/// 九生产方首参形（[entry+0x18] 值源类谱系＝prov 域道对象全谱——R240）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProvLaneForm {
    /// 全局静态道（&DAT_…）。
    StaticLane(u32),
    /// 宿主内嵌道（obj+偏移）。
    EmbeddedLane(u32),
    /// 调用方 param_1 直转。
    CallerParam,
    /// 本地钳值（min(|…|, `DAT_6fbb81e4`)）。
    ClampedLocal,
    /// 阈值分裂（远 due→静态道＋双旗置位；近 due→调用方 param_1）。
    ThresholdSplit { far_static_lane: u32 },
}

/// 九生产方注册形（body＋首参形＋站面短注；九站全 `(目标,0)` 即时重排形）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProvProducerForm {
    pub body: u32,
    pub form: ProvLaneForm,
    pub note: &'static str,
}

/// prov 排队体九生产方注册形表（R240 缺口1 逐站 decompile 收口；caller 集＝
/// [`FN_PROV_ENQUEUE`] callers 恰九）。
pub const PROV_PRODUCER_FORMS: [ProvProducerForm; 9] = [
    ProvProducerForm {
        body: 0x6f04_4dc0,
        form: ProvLaneForm::StaticLane(0x6fb5_93bc),
        note: "'agl' 订阅宿主：句柄解析 'agl'(0x2b61676c) 门＋vt+0x1c 订阅底座虚调＋[obj+0x48]=param_2",
    },
    ProvProducerForm {
        body: 0x6f04_5040,
        form: ProvLaneForm::CallerParam,
        note: "包装 API：单行转调 (param_1,0)",
    },
    ProvProducerForm {
        body: 0x6f10_ad60,
        form: ProvLaneForm::EmbeddedLane(0x44),
        note: "刷新扇出：[obj+0x4c]|=0x200000 窗＋bit19(0x80000)→自道＋'geb^'(0x5e626567；LE 值序读法，WS28 'beg^' 记法勘正) 三键臂＋旗清 0xffdfffff",
    },
    ProvProducerForm {
        body: 0x6f10_c440,
        form: ProvLaneForm::ThresholdSplit {
            far_static_lane: 0x6fbc_5fcc,
        },
        note: "阈值分裂孪生·近支：清 [obj+0x4c] 0x10000＋清旧条目 bit0→(param_1,0)",
    },
    ProvProducerForm {
        body: 0x6f10_c5b0,
        form: ProvLaneForm::EmbeddedLane(0x44),
        note: "写 due 重排：[obj+0x44]=*param_1→(obj+0x44,0)",
    },
    ProvProducerForm {
        body: 0x6f10_d240,
        form: ProvLaneForm::EmbeddedLane(0x58),
        note: "'ler^'(0x5e72656c；LE 值序读法，WS28 'rel^' 记法勘正) 键对臂：'geb^'→计数转装 [obj+0x60]=[obj+0x5c]；'gis^'(0x5e736967)→位合并域 [FUN_6f10d4a0()+0x78]（getter 三体之一，WS29 ①）＋FUN_6f10d5d0 发射（WS29 ②）→撤销体",
    },
    ProvProducerForm {
        body: 0x6f10_db90,
        form: ProvLaneForm::EmbeddedLane(0x54),
        note: "'ler^' 键对臂孪生：'geb^'→计数转装 [obj+0x5c]=[obj+0x58]；float 写终端 FUN_6f10e2c0＋getter FUN_6f10e1c0 消费（WS29 ③ call face）",
    },
    ProvProducerForm {
        body: 0x6f10_e380,
        form: ProvLaneForm::ClampedLocal,
        note: "距离监视：撤旧→|soft_sub([obj+0x7c],零元)|≥DAT_6fb59470＋符号门→量化体 FUN_6f10e9e0（WS29 ⑤ 体级；callers 恰 1 私有）→钳 DAT_6fbb81e4",
    },
    ProvProducerForm {
        body: 0x6f10_e450,
        form: ProvLaneForm::ThresholdSplit {
            far_static_lane: 0x6fbc_5fd4,
        },
        note: "阈值分裂孪生·近支（与 FUN_6f10c440 同构异道）",
    },
];

/// 阈值分裂门阈值 cell（DAT_6fb59478——远 due 分界；与
/// `async_idle::WALKER_TOL_CELL`(0x6fb59470) 相邻异址，有意不合并）。
pub const PROV_FAR_DUE_THRESHOLD_CELL: u32 = 0x6fb5_9478;
/// 阈值分裂门（FUN_6f10c440/FUN_6f10e450 伪码 `DAT_6fb59478 <= *param_1`
/// IEEE ≤ 形机械转录）：true=远 due→转投静态道＋`[obj+0x4c]|=0x10000`＋旧
/// 条目 `[旧+0x10]|=1` 周期旗置位；false=近 due→双旗清＋(param_1,0) 直排。
/// NaN 域＝引擎 comiss 无序支未逐（沿留，向量面外）。
pub const fn prov_far_due(due: f32, threshold: f32) -> bool {
    threshold <= due
}

// ── WS29 prov 臂内九件体级登记面（WSIM-EV9 R242 取证；WSIM-W7 R243 消费
//    落注；纯登记面——engine 域不建模，维持 R231/R233 取舍） ──
//
// 权威面＝`docs/evidence/e0231.md` 增补（WSIM-EV9·R242）§WS29 ①②⑤⑥⑧⑨；
// 期望值源＝`evidence/summaries/e0231-ev9-static.txt`（sha256 `d2f37fcf…25a5`，
// 159/159 双跑同哈希）＋raw 四件 `evidence/raw/out-20261211{224031-ws16t…/
// 224036-ws16u…/224040-ws16v…/224622-ws16w…}.json`；探针
// `evidence/parsers/probe_e0231ev9_static.py`。三臂报体满写窗＝raw ws16w
// asm 全列表逐站机械解码（报基址=`LEA EDX,[EBP-0x30]` 传参站），钉值不经
// 产品代码。

/// TARGET 槽 getter 三体（FUN_6f10d4a0/6f10e1d0/6f10e1c0——各 4B
/// `MOV EAX,[ECX+0x40];RET` 字节全等三独立实例；`[obj+0x40]`＝臂1 目标域＝
/// E-0247/crossnotify 在档 `[watcher+0x40]`＝TARGET 对合；同形异址＝E-0250
/// 软减族「同算法独立体」判读第三实例）。
pub const PROV_TARGET_GETTER_TRIPLE: [u32; 3] = [0x6f10_d4a0, 0x6f10_e1d0, 0x6f10_e1c0];
/// getter 体长（三体各 4B）。
pub const PROV_TARGET_GETTER_SIZE: u32 = 4;
/// getter 读槽（`[ECX+0x40]`＝TARGET 域）。
pub const PROV_TARGET_GETTER_SLOT: u32 = 0x40;
/// getter 返回站三（各体 `RET`＝入口+3；raw ws16w asm）。
pub const PROV_TARGET_GETTER_RET_STATIONS: [u32; 3] = [0x6f10_d4a3, 0x6f10_e1d3, 0x6f10_e1c3];

/// 整数差报发射体（FUN_6f10d5d0；132B `[0x6f10d5d0,0x6f10d653)`；E-0247
/// 「整数差报孪生」体级收口＋E-0248/E-0255 命中对合）：值变化门
/// `param_1==[this+0x78]` 即不发（站 [`PROV_INT_EMITTER_GATE_STATION`]）→
/// 报体满写窗 [`PROV_REPORT_WINDOW_BYTES`]（0x2C＝+0..+0x28）：+0=
/// 'orp^'(0x5e70726f)／+4='glf`'(0x60666c67)／+8='clf`'(0x60666c63)〔'`'
/// 0x60 尾族＝E-0267 §4 同域〕／+0xc=this／+0x10=param_1 旧值／+0x14..
/// +0x20 零（MOVDQU 站 [`PROV_INT_EMITTER_ZERO_STATION`]）／+0x24/+0x28=−1；
/// 直投支 `param_2!=0`→`target->vt+0x20(&报)`（站
/// [`PROV_INT_EMITTER_DIRECT_STATION`]）／走查支→`FUN_6f10d800(&报)`（站
/// [`PROV_INT_EMITTER_WALK_STATION`]＝E-0240 差报分发 join）；RET 0x8；栈
/// cookie DAT_6fb6a774（E-0169 join）。
pub const FN_PROV_INT_EMITTER: u32 = 0x6f10_d5d0;
/// 整数差报发射体体长（132B）。
pub const PROV_INT_EMITTER_SIZE: u32 = 132;
/// 值变化门站（`param_1==[this+0x78]` 等值即不发）。
pub const PROV_INT_EMITTER_GATE_STATION: u32 = 0x6f10_d5e6;
/// 报头首键写站（'orp^'；'glf`'/'clf`' 随后同形）。
pub const PROV_INT_EMITTER_HEAD_STATION: u32 = 0x6f10_d5eb;
/// 报中段 16B 零写 MOVDQU 站。
pub const PROV_INT_EMITTER_ZERO_STATION: u32 = 0x6f10_d617;
/// 直投站（`param_2!=0` 门后 `CALL [target->vt+0x20]`）。
pub const PROV_INT_EMITTER_DIRECT_STATION: u32 = 0x6f10_d628;
/// 走查支调用站（`CALL FUN_6f10d800`＝E-0240 差报分发 join）。
pub const PROV_INT_EMITTER_WALK_STATION: u32 = 0x6f10_d63f;
/// 差报报体满写窗字节数（0x2C＝+0..+0x28 十一 dword——WS29 B2/B5 机械解码；
/// E-0247 增补二「36B 差报」记法勘正＝`e0247.md` 勘误注记一 (a)）。
pub const PROV_REPORT_WINDOW_BYTES: u32 = 0x2c;
/// 发射体 callers 恰 4（AGILE int 写原语 0x6f039900＝E-0255 在档＋int 写
/// 原语孪生 [`FN_PROV_INT_WRITE_TWIN_DIRECT`]＋'ler^' 键对臂 0x6f10d240＋
/// XOR 翻转原语 [`FN_PROV_INT_XOR_FLIP`]——两原语体 WS30 ①体级〔R244；R245
/// 落注〕＝零引用站遗留构建变体候选）。
pub const PROV_INT_EMITTER_CALLERS: [u32; 4] = [0x6f03_9900, 0x6f03_9940, 0x6f10_d240, 0x6f10_d670];

/// float 写终端体级（FUN_6f10e2c0；98B `[0x6f10e2c0,0x6f10e321)`；E-0240
/// 写终端/E-0248 通用 float setter/E-0308 写回命中对合）：**新面＝头部收敛
/// 提交前置 CALL [`FN_PROV_LIVE_COMMIT`]**（站
/// [`PROV_FLOAT_SETTER_HEAD_STATION`]）→旧值 `[this+0x78]`→`[EBP-0x4]`→
/// 软加核 `FUN_6f0529d0`（站 [`PROV_FLOAT_SETTER_SOFTADD_STATION`]）→夹取
/// COMISS 对＋CMOVA（[+0x80,+0x84]；NaN 域＝两 COMISS 均不命中写软加原
/// 值）→写回 `[this+0x78]`→float 差报 `FUN_6f10e820(&现值,&旧值,0)`（站
/// [`PROV_FLOAT_SETTER_REPORT_STATION`]＝E-0240 差报尾钩 join）；RET 0x4。
pub const FN_PROV_FLOAT_SETTER: u32 = 0x6f10_e2c0;
/// float 写终端体长（98B）。
pub const PROV_FLOAT_SETTER_SIZE: u32 = 98;
/// 头部收敛提交前置调用站。
pub const PROV_FLOAT_SETTER_HEAD_STATION: u32 = 0x6f10_e2c8;
/// 软加核调用站（`CALL FUN_6f0529d0`；ECX=&param 槽,EDX=&[+0x78]）。
pub const PROV_FLOAT_SETTER_SOFTADD_STATION: u32 = 0x6f10_e2de;
/// 夹取 COMISS/CMOVA 站三（下界/上界 [+0x80,+0x84]；NaN 域写软加原值）。
pub const PROV_FLOAT_SETTER_CLAMP_STATIONS: [u32; 3] = [0x6f10_e2f7, 0x6f10_e2fa, 0x6f10_e305];
/// 钳值写回站（`[this+0x78]`=钳值）。
pub const PROV_FLOAT_SETTER_WRITEBACK_STATION: u32 = 0x6f10_e30c;
/// float 差报尾站（`CALL FUN_6f10e820(&现值,&旧值,0)`＝E-0240 join）。
pub const PROV_FLOAT_SETTER_REPORT_STATION: u32 = 0x6f10_e315;
/// float 写终端 callers 恰 3（0x6f03afb0＝E-0248 通用 float setter 在档）。
pub const PROV_FLOAT_SETTER_CALLERS: [u32; 3] = [0x6f03_afb0, 0x6f03_b0f0, 0x6f10_db90];

/// live 值收敛提交体（FUN_6f10ea90；WS29 新体；体长未在摘要钉＝沿留）：
/// `FUN_6f10d790` live 读（E-0323 ⑸ 读链中间站）→软乘 `FUN_6f0527e0`
/// （rate `[+0x7c]`）→软加 `FUN_6f0529d0`（`[+0x78]`）→钳 `[+0x80,+0x84]`→
/// `[+0x78]`=钳值→尾调 [`PROV_LIVE_COMMIT_TAIL`] 提交体＝E-0323 ⑹「slot→
/// attr 快照回写」对合坐实（WS24 d7e0 callers 三站之一）；与
/// [`FN_PROV_QUANTIZER`] 头三站同算法形＝同族第三实例。
pub const FN_PROV_LIVE_COMMIT: u32 = 0x6f10_ea90;
/// 收敛提交尾调目标（FUN_6f10d7e0＝E-0323 ⑹ 提交体）。
pub const PROV_LIVE_COMMIT_TAIL: u32 = 0x6f10_d7e0;

/// 量化体体级（FUN_6f10e9e0；175B `[0x6f10e9e0,0x6f10ea8e)`；距离监视
/// [`PROV_PRODUCER_FORMS`] 第 7 站私有——callers 恰 1）：域门 COMISS 对
/// （下界≤param_2≤上界 `[+0x80,+0x84]`；站对
/// [`PROV_QUANTIZER_DOMAIN_STATIONS`]→JC 出域；**NaN 入参 CF=1→出域支**）
/// `*param_1=[`[`PROV_QUANTIZER_OUT_OF_BAND_CELL`]`]`（BSS 槽＝e0250 L328
/// 零镜像留界同款）→主支＝`FUN_6f10d790` live 读→软乘→软加→CMOVA 钳→
/// 钳值覆写 `[EBP+0xc]`→软减 [`FN_SOFT_SUB`]（站
/// [`PROV_QUANTIZER_SOFTSUB_STATION`]，EDX=param_2 原值指针；栈参双推＝
/// **两连三参调用共享双推的栈参链接形非四参 ABI——R244 emu 机械定谳，
/// 见 [`PROV_QUANTIZER_TAIL_CHAIN`] 注**）→尾 [`FN_SOFT_DIV`]→`*param_1`
/// 出参；RET 0x8。**量化体语义定谳（WS30 ⑧；R244 emu 23/23；WS29 ⑤销案）
/// ＝`*out=(v−clamp(base+rate·live))/rate`**。
pub const FN_PROV_QUANTIZER: u32 = 0x6f10_e9e0;
/// 量化体体长（175B）。
pub const PROV_QUANTIZER_SIZE: u32 = 175;
/// 域门 COMISS 站对（下界/上界）。
pub const PROV_QUANTIZER_DOMAIN_STATIONS: [u32; 2] = [0x6f10_e9f8, 0x6f10_ea02];
/// 出域支写站（`*param_1=[0x6fbb81d0]` BSS 槽）。
pub const PROV_QUANTIZER_OUT_OF_BAND_STATION: u32 = 0x6f10_ea74;
/// 出域支 BSS 槽（e0250 L328 零镜像留界同款）。
pub const PROV_QUANTIZER_OUT_OF_BAND_CELL: u32 = 0x6fbb_81d0;
/// 软减调用站（站址＝[`PROV_QUANTIZER_SOFTSUB_STATION`] 0x6f10ea55；EDX=
/// param_2 原值指针；双栈推序＝先推 `&[+0x7c]`(rate)→后推 `[EBP+0xc]`
/// (clamp)→CALL——残栈链接形，R244 emu 定谳）。
pub const PROV_QUANTIZER_SOFTSUB_STATION: u32 = 0x6f10_ea55;
/// 量化体 callers 恰 1（距离监视私有）。
pub const PROV_QUANTIZER_CALLERS: [u32; 1] = [0x6f10_e380];

/// 量化体尾链真字节切片窗（`[start, end)`＝0x6f10ea45..0x6f10ea64；emu B 组
/// 全真字节执行 5 向量位级全过——ws16w asm 推序钉值＋emu 探针
/// `probe_e0231ev10_emu.py` B 组）：`PUSH &[EDI+0x7c]`(rate)→`PUSH
/// [EBP+0xc]`(clamp)→`CALL` [`FN_SOFT_SUB`]→sub `RET 0x4` 只清 1 参消费
/// 后推参→**残先推参 `&[+0x7c]` 恰成 div 栈arg1**→`CALL` [`FN_SOFT_DIV`]；
/// 双 RET 0x4 栈平衡机械实证。
pub const PROV_QUANTIZER_TAIL_CHAIN: (u32, u32) = (0x6f10_ea45, 0x6f10_ea64);

/// 软减原语（FUN_6f0528b0；**WS30 ⑧ emu 机械定谳〔R244；R245 落注〕**＝
/// ABI `(ECX=&dst, EDX=&minuend, 栈arg1=&subtrahend)→*dst=*a−*b`：b 取负
/// 号位 `XOR EAX,0x80000000` 对阶（站 `0x6f0528c4`＝E-0250 L301 对合）→
/// 尾 `MOV [ESI],EAX`＋返 &dst（`MOV EAX,ESI`）＋`RET 0x4` 只清 1 参——
/// emu A1 双推形 arg1=后推位／A1b 单推形与 E-0267 在档 ABI 一致；E-0267／
/// E-0253／E-0310 三源在档机械复核一致；编译器软浮点原语族成员（E-0254
/// 勘正在档）。
pub const FN_SOFT_SUB: u32 = 0x6f05_28b0;
/// 除法原语（FUN_6f052af0；**WS30 ⑧ emu 机械定谳**＝ABI `(ECX=&dst,
/// EDX=&numerator, 栈arg1=&denominator)→*dst=*a/*b`：`EDI=EDX`(分子)／
/// `ESI=ECX`(dst)／`EDX=[EBP+0x8]`(分母)→相等比较 JZ 快路 [`SOFT_DIV_EQUAL_FAST_STATION`]
/// `MOV [ESI],0x3f800000`（1.0f）／一般支 rcp `CALL 0x6f053ff0`（ECX=&分母）
/// ＋软乘 `CALL 0x6f0527e0`（EDX=分子）→`RET 0x4`；emu A2/A2b 机械复核）＝
/// **除法原语（E-0254「除 af0〔相等→1.0f 快路〕」在档对合）——WS29 ⑤
/// 「FUN_6f052af0 规格化」记法勘正成立＝`e0231.md` 勘误注记二 (a)**。
pub const FN_SOFT_DIV: u32 = 0x6f05_2af0;
/// 除法相等快路站（`MOV dword ptr [ESI], 0x3f800000`）。
pub const SOFT_DIV_EQUAL_FAST_STATION: u32 = 0x6f05_2b1d;

/// 'ler^'² 差报三分投体级（WS29 ⑥；E-0247/crossnotify 命中对合；三体报头
/// 同形 +0/+4='ler^'(0x5e72656c)×2——**LE 值序读法，WS28 ⑥⑦ 'rel^' 记法
/// 勘正＝`e0231.md` 勘误注记一**；报体满写窗＝[`PROV_REPORT_WINDOW_BYTES`]）。
/// **1/0 位＝报 +0x10**（自投/臂2=0、臂1=1）；**报 +0xc=this 指针**（臂2/臂1
/// 写 ECX、自投写 0）＝E-0247「+0xc=1/0」读法勘正锚（`e0247.md` 勘误注记
/// 一 (b)）。三体：[`FN_PROV_LER_DISPATCH_SELF`]＝自投体（报+8=param_1/
/// +0x14=param_2/尾双 −1；`this->vt+0x20(&报)` 无空门；RET 0x8）／
/// [`FN_PROV_LER_DISPATCH_ARM2`]＝臂2 直投体（+0x18=param_3；目标
/// `[this+0x30]` 空门后 `目标->vt+0x20`；RET 0xc）／
/// [`FN_PROV_LER_DISPATCH_ARM1`]＝臂1 直投体（目标 `[this+0x40]`＝
/// crossnotify「[[watcher+0x40]]->vt+0x20」精确对合；RET 0xc）。
pub const FN_PROV_LER_DISPATCH_SELF: u32 = 0x6f10_af00;
/// 臂2 直投体（目标槽 `[this+0x30]`）。
pub const FN_PROV_LER_DISPATCH_ARM2: u32 = 0x6f10_ace0;
/// 臂1 直投体（目标槽 `[this+0x40]`＝TARGET 域）。
pub const FN_PROV_LER_DISPATCH_ARM1: u32 = 0x6f10_ade0;
/// 三体体长（自投 116B／臂2 118B／臂1 118B）。
pub const PROV_LER_DISPATCH_SIZES: [u32; 3] = [116, 118, 118];
/// 自投体报头 'ler^'² 写站对（报+0/+4；臂2/臂1 同值异站
/// 0x6f10ad05/0x6f10ad0c、0x6f10ae05/0x6f10ae0c）。
pub const PROV_LER_DISPATCH_SELF_HEAD_STATIONS: [u32; 2] = [0x6f10_af22, 0x6f10_af29];
/// 1/0 位写站三（报+0x10：自投=0／臂2=0／臂1=1——站序同
/// [`PROV_LER_DISPATCH_SIZES`]）。
pub const PROV_LER_DISPATCH_BIT10_STATIONS: [u32; 3] = [0x6f10_af37, 0x6f10_ad13, 0x6f10_ae13];
/// 报+0xc=this 写站对（臂2/臂1 写 ECX；自投该槽写 0＝站 0x6f10af30）。
pub const PROV_LER_DISPATCH_THIS_SLOT_STATIONS: [u32; 2] = [0x6f10_acf9, 0x6f10_adf9];
/// 报基址装载站对（`LEA EDX,[EBP-0x30]`＝满写窗 0x2C 机械锚）。
pub const PROV_LER_DISPATCH_BASE_LEA_STATIONS: [u32; 3] = [0x6f10_af13, 0x6f10_ad3f, 0x6f10_ae3f];
/// 自投体 callers 恰 3。
pub const PROV_LER_DISPATCH_SELF_CALLERS: [u32; 3] = [0x6f10_ac50, 0x6f10_ad60, 0x6f10_ae60];
/// 臂2 直投体 callers 恰 5（0x6f10a8d0＝挂接臂2 在档；0x6f10af80＝e0278
/// 摘 list1 站）。
pub const PROV_LER_DISPATCH_ARM2_CALLERS: [u32; 5] = [
    0x6f10_a8d0,
    0x6f10_ac50,
    0x6f10_ad60,
    0x6f10_ae60,
    0x6f10_af80,
];
/// 臂1 直投体 callers 恰 5（0x6f10a920＝挂接臂1 在档；0x6f10afe0＝e0278
/// 摘 list2 站）。
pub const PROV_LER_DISPATCH_ARM1_CALLERS: [u32; 5] = [
    0x6f10_a920,
    0x6f10_ac50,
    0x6f10_ad60,
    0x6f10_ae60,
    0x6f10_afe0,
];
/// 三臂共有 caller 双站（旁站对；**WS30 ②体级收口〔R244；R245 落注〕**＝
/// [`FN_PROV_ARMSIDE_GIS_DISPATCH`]（'gis^' 三臂通知分发体，21 vtable 槽
/// 广泛虚槽非孤儿）＋[`FN_PROV_ARMSIDE_DNE_DISPATCH`]（'dne^' 三臂通知
/// 分发体，e0278 摘链对私有））。
pub const PROV_LER_DISPATCH_SHARED_CALLERS: [u32; 2] = [0x6f10_ac50, 0x6f10_ae60];

// ── WS30 双微体＋三臂旁站双体（WSIM-EV10 R244 取证；WSIM-W8 R245 消费
//    落注；纯登记面——engine 域不建模） ──
//
// 权威面＝`docs/evidence/e0231.md` 增补（WSIM-EV10·R244）§WS30 ①②③⑧⑨；
// 期望值源＝`evidence/summaries/e0231-ev10-static.txt`（sha256
// `b2bcdaa3…f23a4`，129/129 双跑同哈希）＋raw 五件
// `evidence/raw/out-20261211234644-ws17a-ev10a-stations-sjk0.json`／
// `…-ws17b-ev10b-timerface-s0ax.json`／`…-ws17c-ev10c-xrefs-tails-y3ru.json`／
// `…-ws17d-ev10d-tailasm-fctg.json`／`…-ws17e-ev10e-growasm-c0pn.json`＋
// 在库 R242 ws16w（e9e0 尾链推序钉值源）；探针
// `evidence/parsers/probe_e0231ev10_static.py`（129/129）＋
// `probe_e0231ev10_emu.py`（23/23，共享台 uc_emu32.py 在仓件）。

/// int 写原语孪生·直写形（0x6f039940；24B `[0x6f039940,0x6f039957)`；
/// E-0255 L159 AGILE int 写原语 0x6f039900 对合）：`MOV EDX,[ECX+0x78]`
/// 旧值（站 [`PROV_INT_WRITE_TWIN_OLD_READ`]）→`MOV EAX,[EBP+0x8]` 栈参
/// 新值→`MOV [ECX+0x78],EAX` 直写（站 [`PROV_INT_WRITE_TWIN_WRITE`]）→
/// `CALL 0x6f10d5d0`（站 [`PROV_INT_WRITE_TWIN_EMIT`]＝整数差报
/// [`FN_PROV_INT_EMITTER`] join）→RET 0x4；**孪生定性＝0x6f039900 同形异径**
/// （6f039900＝容器经 FUN_6f037350 句柄解析后写 [resolved+0x78]，本体＝
/// 已解析对象直写省解析）；**零引用站＝遗留构建变体候选**（callers=[]＋
/// REA xrefs=[]＋零桥 E8/E9 站=0＋dword 指针字=0＝非 vtable 槽值——
/// `region_pool_inner::POOL_TAKE_SIMPLE`/[`FN_INSERT_WRAPPER_F1_ORPHAN`]
/// 零引用判读同款；与 6f11eb30 纯虚槽进入形区分＝后者宿主类已闭＝
/// CPoPosBh@NIpse vt+0x28（WS31 ⑦〔R246；R249 落注〕），本体无在档宿主面）。
pub const FN_PROV_INT_WRITE_TWIN_DIRECT: u32 = 0x6f03_9940;
/// 孪生直写形体长（24B）。
pub const PROV_INT_WRITE_TWIN_DIRECT_SIZE: u32 = 24;
/// 孪生直写形旧值读站（`MOV EDX, dword ptr [ECX + 0x78]`）。
pub const PROV_INT_WRITE_TWIN_OLD_READ: u32 = 0x6f03_9943;
/// 孪生直写形直写站（`MOV dword ptr [ECX + 0x78], EAX`）。
pub const PROV_INT_WRITE_TWIN_WRITE: u32 = 0x6f03_994c;
/// 孪生直写形差报调用站（`CALL 0x6f10d5d0`）。
pub const PROV_INT_WRITE_TWIN_EMIT: u32 = 0x6f03_994f;

/// [obj+0x78] XOR 翻转原语（0x6f10d670；24B `[0x6f10d670,0x6f10d687)`）：
/// 旧值读（站 `0x6f10d673`）→`MOV EAX,[EBP+0x8]` 栈参→`XOR [ECX+0x78],EAX`
/// 翻转（站 [`PROV_INT_XOR_FLIP_XOR`]）→`CALL 0x6f10d5d0`（站
/// [`PROV_INT_XOR_FLIP_EMIT`]）→RET 0x4；callers=[]＋xrefs=[]＋零桥双扫描=0
/// ＝零引用站同款判读（遗留构建变体候选）。
pub const FN_PROV_INT_XOR_FLIP: u32 = 0x6f10_d670;
/// XOR 翻转原语体长（24B）。
pub const PROV_INT_XOR_FLIP_SIZE: u32 = 24;
/// XOR 翻转站（`XOR dword ptr [ECX + 0x78], EAX`）。
pub const PROV_INT_XOR_FLIP_XOR: u32 = 0x6f10_d679;
/// XOR 翻转原语差报调用站。
pub const PROV_INT_XOR_FLIP_EMIT: u32 = 0x6f10_d67f;

/// 'gis^' 三臂通知分发体（0x6f10ac50；141B `[0x6f10ac50,0x6f10acdc)`；三臂
/// [`FN_PROV_LER_DISPATCH_SELF`]/[`FN_PROV_LER_DISPATCH_ARM2`]/[
/// `FN_PROV_LER_DISPATCH_ARM1`] 旁站宿主）：当前项门 `CMP EDI,[ESI+0x20]`
/// （站 [`PROV_ARMSIDE_GIS_CUR_GATE`]；EDI=param_1）→同项支 `CALL [EAX+0x10]`
/// 虚调即返（站 `0x6f10ac63`）→置 bit23 `OR [ESI+0x4c],0x800000`（站
/// [`PROV_ARMSIDE_GIS_BIT_SET_STATION`]）→旗门三臂（bit10 `TEST 0x400` 站
/// `0x6f10ac73`→自投 `PROV_ARMSIDE_GIS_ARM_CALLS[0]`；bit8 `0x100` 站
/// `0x6f10ac8b`→臂2 [1]；bit9 `0x200` 站 `0x6f10aca3`→臂1 [2]；三臂投
/// 'gis^'×`[param_1+0x1c]`）→撤销门（param_1==[this+0x1c] ∧ `[entry+0x10]`
/// bit0==0→`CALL 0x6f109ef0`，站 `0x6f10accb`）→清 bit23 `AND 0xff7fffff`
/// （站 [`PROV_ARMSIDE_GIS_BIT_CLEAR_STATION`]）→RET 0x4；**进入形＝1 直调
/// 站（0x6f11f510 体内 0x6f11f52b）＋21 个 .rdata vtable 槽值＝22 xrefs＝
/// 广泛虚槽非孤儿**（E-0250e 在档七槽全中＋十五新槽；宿主＝CPoPosBh@NIpse
/// vt+0x48 薄宿主，WS31 ⑦①〔R246；R249 落注〕——见
/// [`FN_CPOPOSBH_VT48_GIS_HOST`]）。
pub const FN_PROV_ARMSIDE_GIS_DISPATCH: u32 = 0x6f10_ac50;
/// 'gis^' 分发体体长（141B）。
pub const PROV_ARMSIDE_GIS_SIZE: u32 = 141;
/// 报头键（'gis^'＝0x5e736967；LE 值序读法——E-0278 在档同键）。
pub const PROV_ARMSIDE_GIS_TAG: u32 = 0x5e73_6967;
/// 旗 dword 槽（`[this+0x4c]`——bit23 置位/清除与 bit10/8/9 旗门同槽）。
pub const PROV_ARMSIDE_GIS_FLAG_SLOT: u32 = 0x4c;
/// 置位旗（bit23＝0x800000）。
pub const PROV_ARMSIDE_GIS_BIT_SET: u32 = 0x80_0000;
/// 清除掩码（`AND 0xff7fffff`）。
pub const PROV_ARMSIDE_GIS_BIT_CLEAR: u32 = 0xff7f_ffff;
/// 三臂旗门掩码（bit10/bit8/bit9＝自投/臂2/臂1 序）。
pub const PROV_ARMSIDE_GIS_ARM_FLAG_GATES: [u32; 3] = [0x400, 0x100, 0x200];
/// 三臂调用站（自投 af00／臂2 ace0／臂1 ade0 序）。
pub const PROV_ARMSIDE_GIS_ARM_CALLS: [u32; 3] = [0x6f10_af00, 0x6f10_ace0, 0x6f10_ade0];
/// 当前项门站（`CMP EDI, dword ptr [ESI + 0x20]`）。
pub const PROV_ARMSIDE_GIS_CUR_GATE: u32 = 0x6f10_ac5a;
/// 置 bit23 站。
pub const PROV_ARMSIDE_GIS_BIT_SET_STATION: u32 = 0x6f10_ac6c;
/// 清 bit23 站（`AND dword ptr [ESI + 0x4c], 0xff7fffff`）。
pub const PROV_ARMSIDE_GIS_BIT_CLEAR_STATION: u32 = 0x6f10_acd0;
/// 撤销门调用站（`CALL 0x6f109ef0`）。
pub const PROV_ARMSIDE_GIS_UNDO_STATION: u32 = 0x6f10_accb;
/// 通知值槽（`[param_1+0x1c]`——三臂投值源）。
pub const PROV_ARMSIDE_GIS_VALUE_SLOT: u32 = 0x1c;

/// 'dne^' 三臂通知分发体（0x6f10ae60；121B `[0x6f10ae60,0x6f10aed8)`；无参
/// thiscall）：双目标空门 `[this+0x30]`（站 `0x6f10ae63`）∨`[this+0x40]`
/// （站 `0x6f10ae69`）→bit22 反相门（`SHR 0x16`＋`NOT`＋`TEST AL,1`，站
/// `0x6f10ae72`/`0x6f10ae75`/`0x6f10ae77`）→置 bit22 `OR 0x400000`（站
/// `0x6f10ae7b`）→旗门三臂（byte 域）：bit5 `TEST byte [ESI+0x4c],0x20`
/// （站 `0x6f10ae82`）→臂1 `CALL 0x6f10ade0('dne^',0,0)`（站
/// `PROV_ARMSIDE_DNE_ARM_CALLS[0]`=0x6f10ae91）／bit4 `0x10`（站
/// `0x6f10ae96`）→臂2 `CALL 0x6f10ace0`（站 [1]=0x6f10aea7）／bit6 `0x40`
/// （站 `0x6f10aeac`）→自投 `CALL 0x6f10af00('dne^',0)`（站 [2]=0x6f10aebb）
/// →bit20 撤销门（站 `0x6f10aec0`→`CALL 0x6f109ef0` 站 `0x6f10aecb`）→清
/// bit22 `AND 0xffbfffff`（站 `0x6f10aed0`）→RET（无栈参）；**进入形＝
/// e0278 摘链对私有**（callers=REA xrefs 恰 `PROV_ARMSIDE_DNE_ENTRY_SITES` 全表
/// ，体内 call 站 0x6f10afc7/0x6f10b027；E-0278「先 0x6f10af80 摘 list1」
/// 在档 join）；**'dne^'(0x5e656e64)＝'^'(0x5e) 尾键族第四键新面**
/// （le4 机械转写；E-0267 §4 域界同标注）。
pub const FN_PROV_ARMSIDE_DNE_DISPATCH: u32 = 0x6f10_ae60;
/// 'dne^' 分发体体长（121B）。
pub const PROV_ARMSIDE_DNE_SIZE: u32 = 121;
/// 报头键（'dne^'＝0x5e656e64；LE 值序读法——'^' 尾键族第四键新面）。
pub const PROV_ARMSIDE_DNE_TAG: u32 = 0x5e65_6e64;
/// 置位旗（bit22＝0x400000）。
pub const PROV_ARMSIDE_DNE_BIT_SET: u32 = 0x40_0000;
/// 清除掩码（`AND 0xffbfffff`）。
pub const PROV_ARMSIDE_DNE_BIT_CLEAR: u32 = 0xffbf_ffff;
/// 三臂旗门 byte 掩码（bit5/bit4/bit6＝臂1/臂2/自投序）。
pub const PROV_ARMSIDE_DNE_ARM_FLAG_BYTES: [u8; 3] = [0x20, 0x10, 0x40];
/// 三臂调用站（臂1 ade0／臂2 ace0／自投 af00 序——旗门 bit5/4/6 序）。
pub const PROV_ARMSIDE_DNE_ARM_CALLS: [u32; 3] = [0x6f10_ade0, 0x6f10_ace0, 0x6f10_af00];
/// bit20 撤销门旗（0x100000）。
pub const PROV_ARMSIDE_DNE_UNDO_FLAG: u32 = 0x10_0000;
/// 进入站对（e0278 摘链对私有＝REA xrefs 全表；体内 call 站
/// 0x6f10afc7/0x6f10b027）。
pub const PROV_ARMSIDE_DNE_ENTRY_SITES: [u32; 2] = [0x6f10_af80, 0x6f10_afe0];

// ── WS30 ThresholdLis 域（FloatListener 域＋收敛候选提交体＋'sil^' 差报
//    发射体＋阈值谓词；R244 取证、R245 消费落注；纯登记面） ──

/// FloatListener_OnChange（0x6f10dc00；**在档命中即引零重证**＝E-0247 事实
/// 三端到端在档＋e0310 摘要 172B 全体 sha256 `d71afea3…7458`；'sil^' 发射
/// 体 callers 之一）。本体面归 E-0247 域不建模。
pub const FN_FLOAT_LISTENER_ON_CHANGE: u32 = 0x6f10_dc00;

/// ThresholdLis 收敛候选提交体（FUN_6f10dff0；134B `[0x6f10dff0,0x6f10e075)`；
/// callers 恰 [`THRESHOLD_LIS_LIVE_COMMIT_CALLERS`]＝体未逐沿留）：头站
/// TARGET getter `CALL 0x6f10e1d0`（站 [`THRESHOLD_LIS_LIVE_COMMIT_GETTER`]＝
/// [`PROV_TARGET_GETTER_TRIPLE`] 三体之一）→空门 `TEST ESI,ESI`＋旗门
/// `TEST byte [ESI+0x4f],0x1`（站 [`THRESHOLD_LIS_LIVE_COMMIT_FLAG_GATE`]）→
/// 撤销支 `CALL 0x6f109ef0`（站 `0x6f10e06b`）→live 读 `CALL 0x6f10d790`
/// （站 `0x6f10e011`＝E-0323 ⑸ 读链 join）→软乘 `CALL 0x6f0527e0`（站
/// `0x6f10e01d`；rate `[target+0x7c]`）→软加 `CALL 0x6f0529d0`（站
/// `0x6f10e029`；base `[target+0x78]`）→钳 `[+0x80,+0x84]`→尾投
/// `CALL 0x6f10df50`（站 [`THRESHOLD_LIS_LIVE_COMMIT_TAIL`]；ECX=this、
/// 栈=&钳值）＝**头三站同算法形第四实例**（[`FN_PROV_LIVE_COMMIT`] ea90／
/// [`FN_PROV_QUANTIZER`] e9e0 同族；[`FN_PROV_FLOAT_SETTER`] 头部收敛提交
/// 前置同域）。
pub const FN_THRESHOLD_LIS_LIVE_COMMIT: u32 = 0x6f10_dff0;
/// 收敛候选提交体体长（134B）。
pub const THRESHOLD_LIS_LIVE_COMMIT_SIZE: u32 = 134;
/// 收敛候选提交体 callers 恰 2（双上游体级＝WS31 ①〔R246；R249 落注〕：
/// [`FN_PROV_DIR_WRITE_VARIANT`]（dir=[lis+0x54] 直写变体）＋
/// [`FN_PROV_L_WRITE_VARIANT`]（L=[lis+0x50] 解引用写变体）；两体自身
/// callers＝单一共享 [`FN_PROV_DOUBLE_FLAG_LOADER`]（WS32 ⑥）——上游链
/// 全闭）。
pub const THRESHOLD_LIS_LIVE_COMMIT_CALLERS: [u32; 2] = [0x6f10_e5b0, 0x6f10_e660];
/// TARGET getter 调用站（`CALL 0x6f10e1d0`）。
pub const THRESHOLD_LIS_LIVE_COMMIT_GETTER: u32 = 0x6f10_dffa;
/// 旗门站（`TEST byte ptr [ESI + 0x4f], 0x1`——`[target+0x4f]` bit0）。
pub const THRESHOLD_LIS_LIVE_COMMIT_FLAG_GATE: u32 = 0x6f10_e005;
/// 尾投站（`CALL 0x6f10df50`）。
pub const THRESHOLD_LIS_LIVE_COMMIT_TAIL: u32 = 0x6f10_e05e;

/// 'sil^' 差报条件发射体（FUN_6f10df50；147B `[0x6f10df50,0x6f10dfe2)`；
/// callers=[`FN_FLOAT_LISTENER_ON_CHANGE`, `FN_THRESHOLD_LIS_LIVE_COMMIT`]
/// ＝**FloatListener 域与 dff0 收敛域共享发射体**）：栈 cookie DAT_6fb6a774
/// （站 `0x6f10df56`＝E-0169 join 同 [`FN_PROV_INT_EMITTER`]）→阈值判定
/// `CALL 0x6f10e9a0`（站 [`THRESHOLD_LIS_EMITTER_PREDICATE_CALL`]）→返 0→
/// **出界支距离监视 `CALL 0x6f10e380`**（站 [`THRESHOLD_LIS_EMITTER_OOB`]＝
/// R240 在档零重证）→返 1→撤销 `CALL 0x6f109ef0`（站
/// [`THRESHOLD_LIS_EMITTER_UNDO`]）＋报体满写窗 [`PROV_REPORT_WINDOW_BYTES`]
/// （0x2C＝+0x00..+0x28 十一 dword——raw ws17c 站级机械解码：+0x00=
/// 'sil^'(0x5e6c6973)／+0x04/+0x08='ltr`'(0x6072746c)×2〔le4 机械转写〕／
/// +0x0c=this(ESI)／+0x10..+0x1f=0（MOVDQU 16B 站 `0x6f10dfaa`）／+0x20=0
/// （站 `0x6f10df95`）／+0x24=−1（站 `0x6f10dfa3`）／+0x28=−1（站
/// `0x6f10df9c`）＝整数差报同构 0x2C 报体；**WS30 ⑥「报体满写窗 0x28／
/// +0x20/+0x24=−1」记法勘正候选＝`e0231.md` 勘误注记二 (d)**——本窗消费期
/// 对拍发现）→[this+0x30] 空门（站 `0x6f10dfaf`）→`[目标]->vt+0x20(&报)`
/// 直投（站 [`THRESHOLD_LIS_EMITTER_DIRECT`]）→RET 0x4；'sil^'/'ltr`' 标签
/// 对＝E-0278 L1360 在档→**NIpse::CPoReThresholdLis（0x6f960724）＝
/// ThresholdLis（阈值监听）provider 域 join**（'`'(0x60) 尾族＝E-0267 §4
/// 同域；E-0247 FloatListener 命名同域互证）。
pub const FN_THRESHOLD_LIS_EMITTER: u32 = 0x6f10_df50;
/// 'sil^' 发射体体长（147B）。
pub const THRESHOLD_LIS_EMITTER_SIZE: u32 = 147;
/// 'sil^' 发射体 callers 恰 2（dc00 在档＋dff0 新收口）。
pub const THRESHOLD_LIS_EMITTER_CALLERS: [u32; 2] = [0x6f10_dc00, 0x6f10_dff0];
/// 报头键（'sil^'＝0x5e6c6973；LE 值序读法）。
pub const THRESHOLD_LIS_EMITTER_TAG_HEAD: u32 = 0x5e6c_6973;
/// 报键对（'ltr`'＝0x6072746c ×2——报+0x04/+0x08）。
pub const THRESHOLD_LIS_EMITTER_TAG_PAIR: u32 = 0x6072_746c;
/// 阈值判定调用站（`CALL 0x6f10e9a0`）。
pub const THRESHOLD_LIS_EMITTER_PREDICATE_CALL: u32 = 0x6f10_df67;
/// 撤销调用站（阈值返 1 支）。
pub const THRESHOLD_LIS_EMITTER_UNDO: u32 = 0x6f10_df72;
/// 出界支距离监视调用站（阈值返 0 支）。
pub const THRESHOLD_LIS_EMITTER_OOB: u32 = 0x6f10_dfcd;
/// 直投站（`CALL dword ptr [EAX + 0x20]`）。
pub const THRESHOLD_LIS_EMITTER_DIRECT: u32 = 0x6f10_dfb9;

/// 阈值谓词（FUN_6f10e9a0；49B `[0x6f10e9a0,0x6f10e9d0)`）：soft_sub
/// [`FN_SOFT_SUB`] **标准三参形单推**（站 [`THRESHOLD_LIS_PRED_SOFTSUB`]；
/// ECX=`&[EBP+0x8]` 自参槽复用=dst、EDX=param_1 值指针、栈=`&[this+0x50]`
/// 零元——与量化体尾链双推形对照＝单/双推两形并存实证）→abs 位
/// `AND EAX,0x7fffffff`（站 [`THRESHOLD_LIS_PRED_ABS`]）→`COMISS`（站
/// [`THRESHOLD_LIS_PRED_COMISS`]；XMM0=[`THRESHOLD_LIS_MGR_THRESHOLD_CELL`]
/// 装载站 `0x6f10e9b2`）vs |value−零元|→`SETA AL`（站 `0x6f10e9ca`）→
/// RET 0x4。
///
/// **双阈值源定谳（WS31 ⑥〔R246；R249 落注〕）＝两槽两源两谓词，非同一槽
/// 双读**：(a) `[0x6fbc5fd8]`＝E-0247 FloatListener 域 **eps（容差带半宽）**
/// 槽（e0247.md L180 在档；静态初始化器 `0x6f003450`/"0.005"@0x6f9612c0 经
/// 软 atof 0x6f053bf0→0x3ba3d70a=0.005f；盘面 BSS 零＝运行期赋值）——
/// 「mgr+0x28」＝0x6fbc5fb0+0x28 同址算术读法，语义名在档非未名槽；本谓词
/// 即 eps 邻域判定 `eps>|value−L|`（比较基址 `LEA EAX,[ECX+0x50]` 站
/// `0x6f10e9a6`）；(b) `DAT_6fb59470`＝另一源：常量池 ε＝0x3556bf95
/// ≈**8e-7**（0x3556bf95 位级复算 7.9965e-7——「2.13e-6/2.133e-6」旧记法
/// ＝换算笔误，裁定＝`e0250.md` 勘误注记〔R248〕；e0231.md L845/L1349
/// 「ε 门 [0x6fb59470]=8e-7」同档互证）＝timer walker 冲零容差＋R240 距离
/// 监视 6f10e380 `≥` 臂消费。「零元」记法域内正名候选＝[lis+0x50]＝
/// E-0247 在档字段 **L（阈值）**（e0250.md 对账注记；dff0 双上游写槽 join
/// dir=[lis+0x54]/L=[lis+0x50]＝WS31 ①闭环）。
pub const FN_THRESHOLD_LIS_PREDICATE: u32 = 0x6f10_e9a0;
/// 阈值谓词体长（49B）。
pub const THRESHOLD_LIS_PREDICATE_SIZE: u32 = 49;
/// 软减调用站（`CALL 0x6f0528b0`）。
pub const THRESHOLD_LIS_PRED_SOFTSUB: u32 = 0x6f10_e9ad;
/// abs 位站（`AND EAX, 0x7fffffff`）。
pub const THRESHOLD_LIS_PRED_ABS: u32 = 0x6f10_e9bc;
/// COMISS 站（mgr 阈值槽 vs |value−零元|）。
pub const THRESHOLD_LIS_PRED_COMISS: u32 = 0x6f10_e9c6;
/// mgr 静态基（`[0x6fbc5fb0]`＝WS30 ⑦ 读法；地址与 tick_consumers
/// `TIMER_FAMILY_ARRAY_SLOT_E0231` 同址——身份 join 观察，语义名沿留）。
pub const THRESHOLD_LIS_MGR_BASE: u32 = 0x6fbc_5fb0;
/// mgr 阈值槽（`[0x6fbc5fd8]`＝mgr 基+0x28 槽）。
pub const THRESHOLD_LIS_MGR_THRESHOLD_CELL: u32 = 0x6fbc_5fd8;

// ── WS30 CAgentTimer 调度上壳对（AI 域 insert-wrapper 族上游；R244 取证、
//    R245 消费落注；纯登记面） ──
//
// ── WSIM-EV13 ③（R256）CAgentTimer 0.03f 周期键驱动链交叉注（R257 落注；
//    权威面=e0250.md 增补十③；产品承载注=motion_walk.rs 帧泵链序节；纯
//    登记面） ──

/// CAgentTimer 周期键 0x8026a（CGameState+0x294 内嵌实例；vftable 写站
/// 0x6f262c8f；slot2=ScheduleImpl 0x6f042fc0/slot3=fire 0x6f043ad0；订阅/
/// 注销对 FUN_6f26de60→FUN_6f043700(+0x294,&DAT_6fbb82c4,0x8026a,·,1,0)／
/// FUN_6f0434f0＝[`FN_PROV_CANCEL_PRIMITIVE`] 同族 cancel join）。事件分派
/// case 0x8026a 臂 FUN_6f26b620 首跑行走链泵＝产品 motion_due_batch 等价性
/// 判定锚（详注单源=motion_walk.rs，本档不复制）。
pub const GAME_STATE_TIMER_KEY_8026A: u32 = 0x8026a;

/// CTimerWar3 vt+0x08 ScheduleImpl（0x6f042fc0；**在档命中即引零重证**＝
/// E-0310「+0x40 游戏时队列/+0x44 实时队列/max(dur,1e-4f)/expire=queue.now+
/// dur」＋timerev3 J2「订阅 clock-sel 变体」eps 钳宿主；R242 callers join
/// 与 E-0310「插入 CTimerNode」对合）。本体面归 E-0310 域不建模。
pub const FN_CTIMER_WAR3_SCHEDULE_IMPL: u32 = 0x6f04_2fc0;

/// CAgentTimer 堆首入包装上壳（0x6f0432c0；137B `[0x6f0432c0,0x6f043348)`；
/// callers 恒 [`FN_CAGENT_TIMER_CLOCK_SEL_SHELL`] 私有＝[`FN_INSERT_WRAPPER_F1_ORPHAN`]
/// 注 6f043670 五 callers 之一收口）：`CALL 0x6f04d4f0` 首读（站
/// `0x6f0432d0`）→零门返 0（XOR EAX,EAX，站 `0x6f04333f`）→`CALL
/// 0x6f0527b0` 链 2 站（站 `0x6f0432e0`/`0x6f0432ea`）＋`CALL 0x6f04d4f0`
/// 链 3 站（站 `0x6f0432f5`/`0x6f043300`/`0x6f04330b`）喂值→5 参栈装填
/// （[EBP+8]=param_1／&[EBP-0x14]=param_2／[EBP-0x10] 按值=param_3／
/// &[EBP-0xc]=param_4／[EBP-0x8]=param_5）→AI 域堆首入 `CALL 0x6f043670`
/// （站 [`CAGENT_TIMER_SCHEDULE_SHELL_INSERT`]；ECX=EDX 入＝队——R242 堆首
/// 入包装体 join）→条目非零且 [EBP-0x18]≠0→周期旗 `OR [EAX+0x10],0x1`
/// （站 [`CAGENT_TIMER_SCHEDULE_SHELL_PERIODIC`]＝[`ENTRY_FLAG_PERIODIC`]
/// join）→RET 0x4；与 6f043670 条目装填槽律 {+0x18=param_1/+0x1c=*param_2/
/// +8=param_3/+4=due=*param_4/+0x14=param_5} 逐槽对合。
pub const FN_CAGENT_TIMER_SCHEDULE_SHELL: u32 = 0x6f04_32c0;
/// 堆首入包装上壳体长（137B）。
pub const CAGENT_TIMER_SCHEDULE_SHELL_SIZE: u32 = 137;
/// AI 域堆首入调用站（`CALL 0x6f043670`）。
pub const CAGENT_TIMER_SCHEDULE_SHELL_INSERT: u32 = 0x6f04_3328;
/// 周期旗置位站（`OR dword ptr [EAX + 0x10], 0x1`）。
pub const CAGENT_TIMER_SCHEDULE_SHELL_PERIODIC: u32 = 0x6f04_3333;

/// CAgentTimer clock_sel 分派上壳（0x6f043530；86B `[0x6f043530,0x6f043585)`；
/// callers 恰 [`CAGENT_TIMER_CLOCK_SEL_SHELL_CALLERS`] 三上游；**WS31 ②
/// slot9 新钉＝CAgentTimer vt（0x6f95254c，12 dword 解码）slot9=[0x6f952570]
/// ＝本体内**——slot9 族＝装载/恢复族：基类读旗字节调度／Extended 全量续读
/// 两 word＋一 dword）：
/// mgr=`[0x6fbb82bc]`（站 `0x6f043534`＝EvtSched 子系统单例，E-0231 在档
/// disp32 普查面）→前置 `CALL 0x6f037be0(param_1,&[this+8])`（站
/// `0x6f043544`＝[`FN_CAGENT_TIMER_AGL_SYNC`] 体级 WS31 ②）→`CALL 0x6f04d4f0`
/// 读 [this+0x10]（站
/// `0x6f043550`）→bit2 门 `TEST byte [ESI],0x4`（站 `0x6f043555`）分派
/// EDX=[mgr+0x44]（实时，站 `0x6f04355a`）/ [mgr+0x40]（游戏时，站
/// `0x6f043570`）＝**E-0310 同 mgr 槽对合**→[`FN_CAGENT_TIMER_SCHEDULE_SHELL`]
/// `(ECX=param_1, EDX=队, 栈arg=this)`（站 [`CAGENT_TIMER_CLOCK_SEL_SHELL_CALLS`]
/// 两支）→`[this+0xc]=条目`（站 `0x6f043566`/`0x6f04357c`）→RET 0x4。
pub const FN_CAGENT_TIMER_CLOCK_SEL_SHELL: u32 = 0x6f04_3530;
/// clock_sel 分派上壳体长（86B）。
pub const CAGENT_TIMER_CLOCK_SEL_SHELL_SIZE: u32 = 86;
/// clock_sel 分派上壳 callers 恰 3＝**1 直调＋2 vt slot9 固定槽虚调**
/// （WS31 ②〔R246；R249 落注〕负断言：两体零直调 6f043530——ws17c
/// procedure_callers 构成）：0x6f043590＝CAgentTimerExtended vt slot9 装载体
/// [`FN_CPAGENT_TIMER_EXTENDED_SLOT9`]；0x6f3c4e30＝共享版本括号分派帮助体
/// [`FN_VERSION_BRACKET_HELPER`]（非槽方法，WS32 ④）；0x6f4c0c90＝
/// InstanceGenerator<CBuffCripple> vt+0x4c slot19 [`FN_INSTGEN_CBUFFCRIPPLE`]
/// （WS32 ④）。
pub const CAGENT_TIMER_CLOCK_SEL_SHELL_CALLERS: [u32; 3] = [0x6f04_3590, 0x6f3c_4e30, 0x6f4c_0c90];
/// clock_sel 双队槽（mgr+0x44=实时／mgr+0x40=游戏时；E-0310 同槽对合）。
pub const CAGENT_TIMER_CLOCK_SLOTS: [u32; 2] = [0x44, 0x40];
/// 分派两支调用站（bit2 置/清序）。
pub const CAGENT_TIMER_CLOCK_SEL_SHELL_CALLS: [u32; 2] = [0x6f04_3561, 0x6f04_3577];

// ── WS31 prov 域四体＋调度域四体＋WS32 类属/取消旗写读闭环（WSIM-EV11
//    R246／WSIM-EV12 R248 取证；WSIM-W9 R249 消费落注；纯登记面——engine
//    域不建模，维持 R231/R233 取舍） ──
//
// 权威面＝`docs/evidence/e0231.md` 增补（WSIM-EV11·R246）§WS31 ①②④⑥⑦＋
// 增补（WSIM-EV12·R248）§WS32 ①③④⑤⑥；期望值源＝
// `evidence/summaries/e0231-ev11-static.txt`（sha256 `e115d62c…bb98e`，
// 134/134 双跑同哈希）＋`evidence/summaries/e0231-ev12-static.txt`（sha256
// `df69b27f…97e58`，64/64 双跑同哈希）＋raw `evidence/raw/
// out-20261212005044-ws18a-ev11a-provbodies-sz8j.json`（R246）＋
// `out-20261212013431-ws19a-ev12a-sidebodies-dloy.json`／
// `out-20261212013436-ws19b-ev12b-callers-vtable-flags-0wqp.json`／
// `out-20261212013849-ws19c-ev12c-dualwrite-caller-gq4n.json`（R248）sha256
// 直钉；探针 `evidence/parsers/probe_e0231ev11_static.py`／
// `probe_e0231ev12_static.py`。

/// ThresholdLis/FloatListener 域**双旗装载体**（FUN_6f045060；WS32 ⑥ 体级；
/// 46B `[0x6f045060,0x6f04508d)`；RET 0x8；raw ws19c asm）：`(ECX=holder,
/// v1, v2)`——`6f037350([holder+0x8],[holder+0xc])` 句柄解析（站
/// [`PROV_DOUBLE_FLAG_RESOLVE`]，WS31 ② 同原语）→lis→
/// [`FN_PROV_DIR_WRITE_VARIANT`]`(lis,v1,flag=0)`（站
/// [`PROV_DOUBLE_FLAG_DIR_CALL`]＝dir=[lis+0x54] 延迟写、跳 dff0 条件提交）
/// →[`FN_PROV_L_WRITE_VARIANT`]`(lis,v2,flag=1)`（站
/// [`PROV_DOUBLE_FLAG_L_CALL`]＝L=[lis+0x50] 提交写、flag=1＝dff0 条件提交）
/// ＝E-0247 L180 dir/L 字段表 join 闭环（dir 延迟写＋L 提交写的装载体顺序）；
/// **e5b0/e660 自身 callers＝单一共享本体**（WS32 ⑥ procedure_callers 两件
/// 各恰 [0x6f045060]；上游 callers 未取＝R248 沿留）。
pub const FN_PROV_DOUBLE_FLAG_LOADER: u32 = 0x6f04_5060;
/// 双旗装载体体长（46B）。
pub const PROV_DOUBLE_FLAG_LOADER_SIZE: u32 = 46;
/// 句柄解析调用站（`CALL 0x6f037350`）。
pub const PROV_DOUBLE_FLAG_RESOLVE: u32 = 0x6f04_506a;
/// dir 臂调用站（`CALL 0x6f10e5b0`，flag=0）。
pub const PROV_DOUBLE_FLAG_DIR_CALL: u32 = 0x6f04_5078;
/// L 臂调用站（`CALL 0x6f10e660`，flag=1）。
pub const PROV_DOUBLE_FLAG_L_CALL: u32 = 0x6f04_5084;

/// dff0 双上游·**dir=[lis+0x54] 直写变体**（FUN_6f10e5b0；WS31 ① 体级；
/// 24B `[0x6f10e5b0,0x6f10e5c7)`；RET 0x8；raw ws18a asm）：`(ECX=lis,
/// 栈=v, flag)`——flag 门 `CMP dword ptr [EBP+0xc],0x0`（站
/// [`PROV_DIR_WRITE_GATE`]）→`[lis+0x54]=v`（站 [`PROV_DIR_WRITE_STATION`]）
/// →flag≠0→`CALL 0x6f10dff0` 条件提交（站 [`PROV_DIR_WRITE_COMMIT`]）＝
/// E-0247 L180 FloatListener 字段 **dir=[lis+0x54]** 槽 join（改方向 dir 后
/// 条件重收敛）。
pub const FN_PROV_DIR_WRITE_VARIANT: u32 = 0x6f10_e5b0;
/// dir 直写变体体长（24B）。
pub const PROV_DIR_WRITE_VARIANT_SIZE: u32 = 24;
/// dir 变体 flag 门站（`CMP dword ptr [EBP + 0xc], 0x0`）。
pub const PROV_DIR_WRITE_GATE: u32 = 0x6f10_e5b3;
/// dir 变体直写站（`MOV dword ptr [ECX + 0x54], EAX`）。
pub const PROV_DIR_WRITE_STATION: u32 = 0x6f10_e5ba;
/// dir 变体条件提交站（`CALL 0x6f10dff0`）。
pub const PROV_DIR_WRITE_COMMIT: u32 = 0x6f10_e5bf;

/// dff0 双上游·**L=[lis+0x50] 解引用写变体**（FUN_6f10e660；WS31 ① 体级；
/// 26B `[0x6f10e660,0x6f10e679)`；RET 0x8；raw ws18a asm）：`(ECX=lis,
/// 栈=&v, flag)`——flag 门（站 `0x6f10e663`）→`MOV EAX,[EAX]` 解参（站
/// `0x6f10e66a`）→`[lis+0x50]=*v`（站 [`PROV_L_WRITE_STATION`]）→同款
/// dff0 条件提交（站 [`PROV_L_WRITE_COMMIT`]）＝E-0247 L180 字段 **L（阈值）**
/// 槽 join（改阈值 L 后条件重收敛）——「零元」正名候选锚（[`FN_THRESHOLD_LIS_PREDICATE`] 注）。
pub const FN_PROV_L_WRITE_VARIANT: u32 = 0x6f10_e660;
/// L 解引用写变体体长（26B）。
pub const PROV_L_WRITE_VARIANT_SIZE: u32 = 26;
/// L 变体解参站（`MOV EAX, dword ptr [EAX]`）。
pub const PROV_L_WRITE_DEREF: u32 = 0x6f10_e66a;
/// L 变体解引用写站（`MOV dword ptr [ECX + 0x50], EAX`）。
pub const PROV_L_WRITE_STATION: u32 = 0x6f10_e66c;
/// L 变体条件提交站（`CALL 0x6f10dff0`）。
pub const PROV_L_WRITE_COMMIT: u32 = 0x6f10_e671;
/// FloatListener 域双字段槽（dir=[lis+0x54]／L=[lis+0x50]——E-0247 L180
/// 字段表单源 join；R246/R248 两体写槽对合）。
pub const FLOAT_LISTENER_DIR_SLOT: u32 = 0x54;
pub const FLOAT_LISTENER_L_SLOT: u32 = 0x50;

/// ac50 'gis^' 分发体宿主＝**CPoPosBh@NIpse vt+0x48 薄宿主**（FUN_6f11f510；
/// WS31 ⑦① 体级；32B `[0x6f11f510,0x6f11f52f)`；RET 0x4；raw ws18a asm；
/// e0250e L548 `+0x048 0x6f960a1c: 0x6f11f510`∈CPoPosBh vtable 段在档）：
/// `CMP [ECX+0xbc],arg` 同条目门（站 [`CPOPOSBH_VT48_CUR_GATE`]）→相等→
/// `CALL 0x6f11ea40` 快路（站 [`CPOPOSBH_VT48_QUICK_CALL`]）→RET；否则 arg
/// 重装 `[EBP+0x8]=EAX`→**`JMP 0x6f10ac50` 尾跳**（站
/// [`CPOPOSBH_VT48_TAILJMP`]）＝WS30 ②「1 直调站」本体＝尾跳形直进。
pub const FN_CPOPOSBH_VT48_GIS_HOST: u32 = 0x6f11_f510;
/// CPoPosBh vt+0x48 薄宿主体长（32B）。
pub const CPOPOSBH_VT48_HOST_SIZE: u32 = 32;
/// 同条目门站（`CMP EAX, dword ptr [ECX + 0xbc]`）。
pub const CPOPOSBH_VT48_CUR_GATE: u32 = 0x6f11_f516;
/// 快路调用站（`CALL 0x6f11ea40`）。
pub const CPOPOSBH_VT48_QUICK_CALL: u32 = 0x6f11_f51e;
/// 尾跳站（`JMP 0x6f10ac50`）。
pub const CPOPOSBH_VT48_TAILJMP: u32 = 0x6f11_f52b;

/// 6f11f510 同条目**快路体**（FUN_6f11ea40；WS31 ④ 体级；35B
/// `[0x6f11ea40,0x6f11ea62)`；raw ws18d asm；与 [`FN_PROV_DOUBLE_FLAG_LOADER`]
/// 上游同域＝prov 道 +0xbc 条目族）：`CALL 0x6f11f530`（站
/// [`PROV_QUICK_LANE_CANCEL_CALL`]＝[`FN_PROV_CANCEL_THIN`] 取消旗写方）→
/// `CALL 0x6f11e850`（站 [`PROV_QUICK_LANE_ORIENT_CALL`]＝
/// [`FN_PROV_ORIENTATION_QUERY`] 朝向查询）→非零门→`PUSH &this[0xc0]`＋
/// `CALL 0x6f11f280`（站 [`PROV_QUICK_LANE_ADVANCE_CALL`]＝E-0323 ⑹ 属性
/// 动画推进体在档命中即引）＝+0xc0 组推进。
pub const FN_PROV_QUICK_LANE: u32 = 0x6f11_ea40;
/// 快路体体长（35B）。
pub const PROV_QUICK_LANE_SIZE: u32 = 35;
/// 快路体三调用站（取消旗薄变体／朝向查询／属性动画推进序）。
pub const PROV_QUICK_LANE_CANCEL_CALL: u32 = 0x6f11_ea43;
pub const PROV_QUICK_LANE_ORIENT_CALL: u32 = 0x6f11_ea4a;
pub const PROV_QUICK_LANE_ADVANCE_CALL: u32 = 0x6f11_ea5c;

/// **CRlProperty::LoadFieldsFromStream(reader) 形定谳**（FUN_6f10d700；
/// WS31 ⑦＋WS32 ④ 体级；62B `[0x6f10d700,0x6f10d73d)`；raw ws18a asm；
/// CRlProperty@NIpse vt+0x28——e0250e L347 `+0x028 0x6f960534: 0x6f10d700`
/// ∈段 [0x6f96050c,0x6f960558) RTTI .?AVCRlProperty@NIpse@@ 在档）：
/// 头站 `CALL 0x6f10a480`（站 [`CRRLPROP_LOAD_HEADER_CALL`]＝
/// [`FN_CRRLPROP_LOAD_HEADER`] 装载头段，ECX=this=dest、栈=src=reader）→
/// `6f10a580` ×2（dest+0x50/+0x60；站 `0x6f10d715`/`0x6f10d71f`）→
/// `6f0527b0` 写穿（dest+0x70；站 `0x6f10d729`）→尾 `JMP 0x6f04d4f0`
/// （arg=dest+0x74，站 `0x6f10d739`）＝四组 (+0x50/+0x60/+0x70/+0x74)
/// 逐组读入；WS29 ⑨「b7c0 头站」类属面闭合。
pub const FN_CPRLPROPERTY_LOAD_FIELDS: u32 = 0x6f10_d700;
/// LoadFieldsFromStream 体长（62B）。
pub const CPRLPROPERTY_LOAD_FIELDS_SIZE: u32 = 62;
/// 装载头段调用站（`CALL 0x6f10a480`）。
pub const CRRLPROP_LOAD_HEADER_CALL: u32 = 0x6f10_d70b;

/// **域对象流装载头段**（FUN_6f10a480；WS32 ③ 体级；108B
/// `[0x6f10a480,0x6f10a4eb)`；RET 0x4；raw ws19a asm）：`(this=dest 域对象,
/// 栈=reader)`——`6f0527b0(reader,&dest+0x44)` float（站
/// [`CRRLPROP_HDR_FLOAT_CALL`]）→`6f04d4f0/6f04d4c0(reader,&dest+0x48/
/// +0x4c)` 双 dword（站 `0x6f10a49b`/`0x6f10a4a6`＝出参读原语对
/// [`FN_PROV_OUTPARAM_TWIN_D`]/[`FN_PROV_OUTPARAM_TWIN_F`] join）→
/// `6f10a4f0(&dest+0x24/+0x34, reader)` ×2 双子容器（站 `0x6f10a4af`/
/// `0x6f10a4b8`）→`ECX=[0x6fbc5fb0]`（全局 mgr；E-0247 eps 0x6fbc5fb0+0x28
/// 同 manager 面）＋`6f108da0(dest)`→句柄（站 `0x6f10a4c4`＝WS24 镜像族
/// 同列）→`6f10a3f0(reader, 句柄, dest)` ×2→`dest+0x1c/+0x20`（站
/// `0x6f10a4d0`/`0x6f10a4dd`，写站 `0x6f10a4d8`/`0x6f10a4e4`）；**callers
/// 11 站**（[`CRRLPROP_HDR_CALLERS`]，0x6f10d700∈中＝prov lane 重建族全景
/// join，本档 L1708 在档）。
pub const FN_CRRLPROP_LOAD_HEADER: u32 = 0x6f10_a480;
/// 装载头段体长（108B）。
pub const CRRLPROP_LOAD_HEADER_SIZE: u32 = 108;
/// float 读调用站（`CALL 0x6f0527b0`，&dest+0x44）。
pub const CRRLPROP_HDR_FLOAT_CALL: u32 = 0x6f10_a490;
/// 全局 mgr 装载站（`MOV ECX, dword ptr [0x6fbc5fb0]`）。
pub const CRRLPROP_HDR_MGR_LOAD: u32 = 0x6f10_a4bd;
/// 装载头段 callers 恰 11（0x6f10d700∈中；WS24 镜像对族 d2f0·d310/
/// dcb0·dce0/dd20 与 d700 头站同列）。
pub const CRRLPROP_HDR_CALLERS: [u32; 11] = [
    0x6f0f_2ad0,
    0x6f0f_2b80,
    0x6f10_b740,
    0x6f10_b780,
    0x6f10_d2f0,
    0x6f10_d310,
    0x6f10_d700,
    0x6f10_dcb0,
    0x6f10_dce0,
    0x6f10_dd20,
    0x6f11_ddc0,
];

/// 出参读原语对·dword 变体（FUN_6f04d4c0；WS31 ① 体级；48B；`(ECX=reader;
/// 栈=&out)`：`6f04d310(需 4)` 可用检查→`*out=[[+0x4]−[+0x8]+[+0x14]]`
/// dword 读→`[+0x14]+=4` 游标推进（站 [`PROV_OUTPARAM_CURSOR_STATIONS`]）
/// →失败支 out 不动（软缺省）→**返值=reader this**）。
pub const FN_PROV_OUTPARAM_TWIN_D: u32 = 0x6f04_d4c0;
/// 出参读原语对·dword 变体·read_bytes 直读形（FUN_6f04d4f0；WS31 ①；
/// 与 [`FN_PROV_OUTPARAM_TWIN_D`] **同目标孪生双独立实例**——双双 48B
/// 20 站、read_bytes 48/48 hex 对拍＝44 字节全等、仅 byte12 CALL rel32 异
/// （0x40 vs 0x10，同指 6f04d310）＝WS30 ⑥ 59B 全等判读同款第二实例；
/// WS29 ⑨「五连出参读／6f04d4f0 计数读」记法升级＝游标 dword 出参读原语，
/// 失败静默软缺省）。
pub const FN_PROV_OUTPARAM_TWIN_F: u32 = 0x6f04_d4f0;
/// 出参读原语对体长（双双 48B）。
pub const PROV_OUTPARAM_TWIN_SIZE: u32 = 48;
/// 游标推进站对（`[+0x14]+=4`；d4c0/d4f0 各一）。
pub const PROV_OUTPARAM_CURSOR_STATIONS: [u32; 2] = [0x6f04_d4e5, 0x6f04_d515];

/// **'agl' 门句柄槽同步体**（FUN_6f037be0；WS31 ② 体级；103B
/// `[0x6f037be0,0x6f037c46)`；raw ws18a asm；6f043530 slot9 伪码首 callee）：
/// `(ECX=流 reader, EDX=dest 槽)`——`6f04d490` 双 dword 读 ×2（站
/// [`CAGENT_TIMER_AGL_SYNC_READS`]；返值形读原语，WS32 ① 在库定谳＝E-0210
/// L51 job-f 读原语族＋E-0229/E-0319 用例）→`6f037350` 句柄解析（站
/// [`CAGENT_TIMER_AGL_SYNC_RESOLVE`]）→**`CMP [EAX+0xc],0x2b61676c`
/// 'agl' 门**（站 [`CAGENT_TIMER_AGL_SYNC_GATE`]）→'agl'→
/// [`FN_HANDLE_SLOT_INSTALL`]`(dest,[EAX+0x54])` 安装（站
/// [`CAGENT_TIMER_AGL_SYNC_INSTALL`]）；非 'agl'/解析败→旧槽对象引用释放
/// （`DEC [ECX+0x4]`＋零则 `CALL [[ECX]]` vt+0，站
/// `0x6f037c15`/`0x6f037c1c`）＋`[EDI]=0`；返 ESI。
pub const FN_CAGENT_TIMER_AGL_SYNC: u32 = 0x6f03_7be0;
/// 'agl' 门句柄槽同步体体长（103B）。
pub const CAGENT_TIMER_AGL_SYNC_SIZE: u32 = 103;
/// 双 dword 读站对（`CALL 0x6f04d490` ×2）。
pub const CAGENT_TIMER_AGL_SYNC_READS: [u32; 2] = [0x6f03_7bf0, 0x6f03_7bfb];
/// 句柄解析调用站（`CALL 0x6f037350`）。
pub const CAGENT_TIMER_AGL_SYNC_RESOLVE: u32 = 0x6f03_7c06;
/// 'agl' 门比较站（`CMP dword ptr [EAX + 0xc], 0x2b61676c`）。
pub const CAGENT_TIMER_AGL_SYNC_GATE: u32 = 0x6f03_7c2c;
/// 槽安装调用站（`CALL 0x6f0380b0`）。
pub const CAGENT_TIMER_AGL_SYNC_INSTALL: u32 = 0x6f03_7c3a;

/// **引用句柄槽安装原语**（FUN_6f0380b0；WS32 ① 体级；89B
/// `[0x6f0380b0,0x6f038108)`；RET 0x4；raw ws19a asm；E-0254 L78/E-0336
/// L395「绑引用」join 体级）：`(&slot, obj)`——obj 非空→`6f038ad0()`（站
/// [`HANDLE_SLOT_INSTALL_PREP`]）＋`obj→vt+0x1c(slot7)`（站
/// [`HANDLE_SLOT_INSTALL_SLOT7`]）→`6f02fbf0(全局, obj)` 适配门（站
/// [`HANDLE_SLOT_INSTALL_ADAPT`]；过→候选=obj，否则 0）→旧槽 `DEC [old+4]`
/// ＋零则 `CALL [old]` vt slot0 释放（站 [`HANDLE_SLOT_INSTALL_RELEASE`]）→
/// 新候选 `INC [obj+0x4]`（站 [`HANDLE_SLOT_INSTALL_INCREF`]）→写槽
/// `[&slot]=候选`（站 [`HANDLE_SLOT_INSTALL_STORE`]）→返 &slot。
pub const FN_HANDLE_SLOT_INSTALL: u32 = 0x6f03_80b0;
/// 引用句柄槽安装原语体长（89B）。
pub const HANDLE_SLOT_INSTALL_SIZE: u32 = 89;
/// 前置调用站（`CALL 0x6f038ad0`）。
pub const HANDLE_SLOT_INSTALL_PREP: u32 = 0x6f03_80bf;
/// vt slot7 虚调站（`CALL dword ptr [EDX + 0x1c]`）。
pub const HANDLE_SLOT_INSTALL_SLOT7: u32 = 0x6f03_80ca;
/// 适配门调用站（`CALL 0x6f02fbf0`）。
pub const HANDLE_SLOT_INSTALL_ADAPT: u32 = 0x6f03_80d1;
/// 旧槽引用释放站（`DEC dword ptr [ECX + 0x4]`＋零则 `CALL dword ptr [EAX]`）。
pub const HANDLE_SLOT_INSTALL_RELEASE: u32 = 0x6f03_80ea;
/// 新候选引用计数递增站（`INC dword ptr [EDI + 0x4]`）。
pub const HANDLE_SLOT_INSTALL_INCREF: u32 = 0x6f03_80fb;
/// 槽写站（`MOV dword ptr [EBX], ESI`）。
pub const HANDLE_SLOT_INSTALL_STORE: u32 = 0x6f03_80fe;

/// **CAgentTimerExtended vt slot9 装载体**（FUN_6f043590；WS31 ② 体级；
/// 54B `[0x6f043590,0x6f0435c3)`；RET 0x4；raw ws18a asm；Extended 表
/// 0x6f952aa0 slot9=0x6f043590＝timerelapsed B6 vt 表在档 join）：首站
/// `CALL 0x6f043530`（基类 slot9＝[`FN_CAGENT_TIMER_CLOCK_SEL_SHELL`]；站
/// [`CAGENT_TIMER_EXT_SLOT9_BASE_CALL`]）→`6f04d420` word 读 ×2
/// （this+0x14/+0x16；站 [`CAGENT_TIMER_EXT_SLOT9_WORD_READS`]；返值形读
/// 原语族，WS32 ① 在库定谳）→`6f0527b0` 写穿（this+0x18；站 `0x6f0435bb`）
/// ＝基类调度后续读两 word＋一 dword 全量恢复。
pub const FN_CPAGENT_TIMER_EXTENDED_SLOT9: u32 = 0x6f04_3590;
/// CAgentTimerExtended vt slot9 装载体体长（54B）。
pub const CAGENT_TIMER_EXT_SLOT9_SIZE: u32 = 54;
/// 基类 slot9 调用站（`CALL 0x6f043530`）。
pub const CAGENT_TIMER_EXT_SLOT9_BASE_CALL: u32 = 0x6f04_359b;
/// 两 word 读站对（`CALL 0x6f04d420` ×2）。
pub const CAGENT_TIMER_EXT_SLOT9_WORD_READS: [u32; 2] = [0x6f04_35a6, 0x6f04_35b1];

/// CAgentTimer 栈临时对象析构体（FUN_6f042e10；WS31 ② 体级；101B；非
/// thunk；raw ws18a/b asm）：`[ESI]=0x6f95254c` 派生表重盖（站
/// `0x6f042e39`）→`CALL 0x6f0434f0` 清理（站 [`CAGENT_TIMER_DTOR_CANCEL`]
/// ＝[`FN_PROV_CANCEL_PRIMITIVE`]）→`[ESI+8]` 引用释放（DEC+vt+0；站
/// `0x6f042e56`/`0x6f042e5d`）→`[ESI]=0x6f95214c` 基表重盖（站
/// `0x6f042e5f`）＝WS9「CAgentTimer vt 装填站宿主 0x6f042e10」体级正名。
pub const FN_CAGENT_TIMER_DTOR: u32 = 0x6f04_2e10;
/// CAgentTimer 栈临时析构体体长（101B）。
pub const CAGENT_TIMER_DTOR_SIZE: u32 = 101;
/// 清理调用站（`CALL 0x6f0434f0`）。
pub const CAGENT_TIMER_DTOR_CANCEL: u32 = 0x6f04_2e46;
/// CAgentTimer 派生 vtable（12 dword 解码 WS31 ②：slot0=0x6f031fb0〔WS9
/// join〕/slot2=0x6f042fc0 ScheduleImpl〔E-0310/timerev3 join〕/slot4=
/// 0x6f0433c0·slot6=0x6f0438c0〔timerelapsed B7 join〕/**slot9=0x6f043530
/// clock_sel 分派上壳＝vt slot9 新钉**/slot10=0x6fa6bf54）。
pub const CAGENT_TIMER_VT: u32 = 0x6f95_254c;
/// vt slot9 槽址（`[0x6f952570]`）。
pub const CAGENT_TIMER_VT_SLOT9: u32 = 0x6f95_2570;
/// vt slot9 槽值（＝[`FN_CAGENT_TIMER_CLOCK_SEL_SHELL`]）。
pub const CAGENT_TIMER_VT_SLOT9_TARGET: u32 = 0x6f04_3530;

/// **InstanceGenerator<CBuffCripple> vt+0x4c（slot19）**（FUN_6f4c0c90；
/// WS32 ④ 体级；277B；raw ws18b asm 在库＋ws19b 机械解码；**双钉**＝
/// wsimsub §C census 行 `vft=0x6f9cfa98 s19(+4c)=0x6f4c0c90`＋ws19b xref
/// `0x6f9cfae4`＝0x6f9cfa98+0x4c **算术互证**；唯一 caller 0x6f5cea60）：
/// 流装载体 `(this=generator, [EBP+0x8]=reader)`——`6f5132b0(reader)` 基
/// 装载先呼（同 slot 姊妹体＝InstanceGenerator<CBuffCreepThunderClap> s19
/// census join）→`6f0527b0(reader,&[EBP+8])`→内嵌组件 vt slot0 虚调
/// （`[EDI+0xf0]`，arg=&float temp；组件类属沿留）→`6f473de0(reader,
/// &this+0xf8)`→`6f2f20e0(reader)` vs **0x179f（6047）版本门**（E-0319 已
/// 档 0x1778=6008 同族新值）→CAgentTimer 栈临时 slot9 装载→复门→
/// `[EDI+0x30]` owner 空则 `6f038ae0` 回退→`[owner+0x1e8]`/`6f4bc1d0` 门→
/// `[EDI+0x20]` bit9 |=0x200（站 `0x6f4c0d6f`）/`&=0xfffffdff` 清（站
/// `0x6f4c0d8a`）。**沿留**：[EDI+0xf0] 内嵌组件子对象类（vt slot0）与
/// [EDI+0x30] owner 回退对象类（R248 沿留移交）。
pub const FN_INSTGEN_CBUFFCRIPPLE: u32 = 0x6f4c_0c90;
/// InstanceGenerator<CBuffCripple> 体长（277B）。
pub const INSTGEN_CBUFFCRIPPLE_SIZE: u32 = 277;
/// vtable 基址（wsimsub §C census 行；slot19=+0x4c）。
pub const INSTGEN_CBUFFCRIPPLE_VFT: u32 = 0x6f9c_fa98;
/// slot19 槽址（＝vft+0x4c 算术互证双钉；ws19b xref 第二站）。
pub const INSTGEN_CBUFFCRIPPLE_SLOT19_ADDR: u32 = 0x6f9c_fae4;
/// 唯一 caller（WS32 ④ procedure_callers 恰 1）。
pub const INSTGEN_CBUFFCRIPPLE_CALLER: u32 = 0x6f5c_ea60;
/// 版本门值（0x179f＝6047；E-0319 0x1778=6008 同族新值）。
pub const INSTGEN_VERSION_GATE_6047: u32 = 0x179f;

/// **非槽方法＝共享版本括号分派帮助体**（FUN_6f3c4e30；WS32 ④ 体级；
/// 197B；raw ws18b asm 在库＋ws19b 机械解码；**「宿主类属」问题消解**＝
/// 39 站 callers（0x6f400820..0x6f401f30×6/0x6f4c05c0..0x6f4c0b70×6/
/// 0x6f4fcec0..0x6f4fd1e0×3/0x6f5132b0/0x6f5415d0..0x6f541f20×7/
/// 0x6f581f60..0x6f582ee0×7/0x6f5cdf10..0x6f5ce9d0×6/0x6f6216d0/
/// 0x6f63c0f0/0x6f89ceb0）全 .text、xrefs 无 .rdata vtable 项、wsimsub §C
/// census 全表无行、search_bytes vtable dword 形零命中＝自由帮助体跨
/// InstanceGenerator/loader 族共享）：`(this=store/reader 版本对象,
/// EDX=括号记录{lo,hi,handler})`——`6f2f20e0(this)`（＝[store+0x238] 存档
/// 版本 getter，E-0319 L222 7B 体在档 join）×2 vs `[rec+0]/[rec+4]`：
/// v<lo→返 this；lo≤v≤hi→`[rec+8]->vt+0x24(slot9)(this)`（可空门）；v>hi→
/// CAgentTimer 栈临时 slot9 装载（arg=this）。**沿留**：[rec+0x8] 括号记录
/// handler 对象类（vt slot9 接受 store this；39 caller 构造面未走——R248
/// 沿留移交）。
pub const FN_VERSION_BRACKET_HELPER: u32 = 0x6f3c_4e30;
/// 共享版本括号分派帮助体体长（197B）。
pub const VERSION_BRACKET_HELPER_SIZE: u32 = 197;
/// 帮助体 callers 恰 39（WS32 ④ procedure_callers；全 .text 非槽）。
pub const VERSION_BRACKET_HELPER_CALLER_COUNT: u32 = 39;
/// 帮助体 xrefs 恰 41（39 callers＋体内 call 站 2；无 .rdata vtable 项）。
pub const VERSION_BRACKET_HELPER_XREF_COUNT: u32 = 41;

/// **条目取消旗（cancel）置位值**（WS32 ⑤ 语义名落定＝`e0231.md` 勘误注记
/// 三 (b)；＝[`ENTRY_FLAG_SUPPRESS`] 同值——位形 join 对合：写方
/// `OR dword [entry+0x10],0x10000` 幂等置旗，读方 fire 门两测）。
pub const PROV_CANCEL_FLAG_SET: u32 = 0x1_0000;

/// **取消/注销原语＝取消旗写方**（FUN_6f0434f0；WS32 ⑤ 体级；59B
/// `[0x6f0434f0,0x6f04352b)`；raw ws19a asm；E-0264 V5 HitFlashDebounce/
/// E-0313 s13 定时器注销「6f0434f0」在档 join＝CAgentTimer 族 cancel
/// 正名）：`(this=条目包装)`——关联条目 `[this+0xc]` 非空且幂等门
/// `TEST byte [entry+0x12],0x1`（站 [`PROV_CANCEL_PRIM_IDEM`]，已置跳过）→
/// **`OR dword [entry+0x10],0x10000`**（站 [`PROV_CANCEL_PRIM_SET`]）→断链
/// `[this+0xc]=0`（站 [`PROV_CANCEL_PRIM_UNLINK`]）→关联对象
/// `[this+0x8]` 引用释放（DEC+vt slot0；站 [`PROV_CANCEL_PRIM_RELEASE`]）→
/// `[this+0x10]&=0xfffffff9` 清 bit1/bit2（站 [`PROV_CANCEL_PRIM_MASK`]）。
pub const FN_PROV_CANCEL_PRIMITIVE: u32 = 0x6f04_34f0;
/// 取消/注销原语体长（59B）。
pub const PROV_CANCEL_PRIMITIVE_SIZE: u32 = 59;
/// 幂等门站（`TEST byte ptr [EAX + 0x12], 0x1`——EAX=[this+0xc] 条目）。
pub const PROV_CANCEL_PRIM_IDEM: u32 = 0x6f04_34fa;
/// 取消旗置位站（`OR dword ptr [EAX + 0x10], 0x10000`）。
pub const PROV_CANCEL_PRIM_SET: u32 = 0x6f04_3500;
/// 断链站（`MOV dword ptr [ESI + 0xc], 0x0`）。
pub const PROV_CANCEL_PRIM_UNLINK: u32 = 0x6f04_3507;
/// 关联对象引用释放站（`DEC dword ptr [ECX + 0x4]`＋零则 `CALL dword ptr [EAX]`）。
pub const PROV_CANCEL_PRIM_RELEASE: u32 = 0x6f04_3515;
/// bit1/bit2 清除站（`AND dword ptr [ESI + 0x10], 0xfffffff9`）。
pub const PROV_CANCEL_PRIM_MASK: u32 = 0x6f04_3525;

/// **+0xbc 槽取消原语薄变体**（FUN_6f11f530；WS32 ⑤ 体级；28B
/// `[0x6f11f530,0x6f11f54b)`；RET；raw ws19a asm）：`[this+0xbc]` 非空→
/// `OR [entry+0x10],0x10000`（站 [`PROV_CANCEL_THIN_SET`]）→
/// `[this+0xbc]=0`（站 [`PROV_CANCEL_THIN_UNLINK`]）。
pub const FN_PROV_CANCEL_THIN: u32 = 0x6f11_f530;
/// +0xbc 槽取消原语薄变体体长（28B）。
pub const PROV_CANCEL_THIN_SIZE: u32 = 28;
/// 薄变体置旗站（`OR dword ptr [EAX + 0x10], 0x10000`）。
pub const PROV_CANCEL_THIN_SET: u32 = 0x6f11_f53a;
/// 薄变体断链站（`MOV dword ptr [ECX + 0xbc], 0x0`）。
pub const PROV_CANCEL_THIN_UNLINK: u32 = 0x6f11_f541;

/// **取消旗写方普查 18 站**（WS32 ⑤＝ws19b search_bytes `OR dword
/// [reg+0x10],0x10000` 两 ModRM 形（`81 48/49 10 00 00 01`）全 .text
/// 14+4 站；word/byte 小形（`66 83 48..4f 12 01`／`c6 48..4f 12 01`）
/// 14 式全零＝**写方独占 dword OR imm32 形**）：站序＝81 48 形 14 站
/// （0x6f043500/0x6f043bf2/0x6f043c68/0x6f0f9232/0x6f109e4f 排队体〔本档
/// L1708 在档 join〕/0x6f109efa 撤销体/0x6f109fb0/0x6f109fc5/0x6f11df4f/
/// 0x6f11dfcf/0x6f11e047/0x6f11e067/0x6f11f2c9〔6f11f280＝L1708「+0x12
/// 字节&1 门」同旗读方〕/0x6f11f53a）＋81 49 形 4 站（0x6f043a79/
/// 0x6f0fb179/0x6f10abb9/0x6f11e4b9）。**12 体逐句已闭（WSIM-EV13 ⑦
/// 〔R256〕；R257 落注）**＝布尔 setter 孪生×4／槽清取消×3／重排取消×4
/// 〔含 FUN_6f043b70 周期重臂体 2 站〕／复合停走 FUN_6f109f90；余 4 站＝
/// 在档体 {FUN_6f0434f0（[`FN_PROV_CANCEL_PRIMITIVE`]）／FUN_6f109e40·
/// FUN_6f109ef0（R248 L1708 join）／FUN_6f11f510（CPoPosBh vt+0x48）}＝
/// 普查 18 站全归因（FUN_6f11f280 内 OR 0x10000 站语义＝E-0323 ⑹ 域维持）。
pub const PROV_CANCEL_FLAG_CENSUS: [u32; 18] = [
    0x6f04_3500,
    0x6f04_3bf2,
    0x6f04_3c68,
    0x6f0f_9232,
    0x6f10_9e4f,
    0x6f10_9efa,
    0x6f10_9fb0,
    0x6f10_9fc5,
    0x6f11_df4f,
    0x6f11_dfcf,
    0x6f11_e047,
    0x6f11_e067,
    0x6f11_f2c9,
    0x6f11_f53a,
    0x6f04_3a79,
    0x6f0f_b179,
    0x6f10_abb9,
    0x6f11_e4b9,
];

/// **朝向查询体**（FUN_6f11e850；WS32 ① 体级；496B `[0x6f11e850,
/// 0x6f11ea3f)`；raw ws19a asm；[`FN_PROV_QUICK_LANE`] 快路第二门）：
/// 栈 cookie `[0x6fb6a774]`（站 `0x6f11e856`＝E-0169 join 同
/// [`FN_PROV_INT_EMITTER`]）→软浮点角度链（`6f0527e0` 乘/`6f0529d0` 加/
/// `6f054290`/`6f0528b0` 减＋`6f1b6f70` 角度表查询，E-0250 comp 角度域
/// join）＋常量窗 clamp（`MOVSS XMM0,[0x6fb59468]` 站
/// [`PROV_ORIENT_CLAMP_CONST`]；`0x6fbb81d4` 下界/`0x6fb5945c` 上界）＋
/// fallback `[this+0x8c]`；**'orp^'(0x5e70726f) 查询记录**（站
/// [`PROV_ORIENT_TAG_STATION`]＝`[-0x30]=0x5e70726f`＋`[-0x2c]=0x60706268`＋
/// `[-0x28]=0x60627065`＋this＋常量＋零窗＋−1×2——**尾 ^ fourCC 族新钉**
/// （'gis^'/'dne^' 同形；le4 机械转写，E-0267 §4 域界同标注））→
/// `[this+0xa8]` 数组逐项 `vt+0x20(slot8)` 查询（站
/// [`PROV_ORIENT_LOOP_HEAD`]/[`PROV_ORIENT_VT8_CALL`]；`[obj+0x30]&2` 门；
/// 命中 EBX++/`[-0x50]=idx`）→零命中支差值回填→`6f11e680(this,&a,&b)`
/// 提交（站 [`PROV_ORIENT_COMMIT`]）→`[this+0xd4]` 写回（站
/// [`PROV_ORIENT_WRITEBACK_D4`])→`6f11fe70`（站 [`PROV_ORIENT_FE70_CALL`]
/// ＝体未逐沿留）→`[this+0xd8]` 写回（站 [`PROV_ORIENT_WRITEBACK_D8`]）→
/// 返 `[-0x4c]&1`。**沿留**：'orp^' 记录域两 dword 业务面、6f11e680 提交
/// 体/6f11fe70 体/[this+0xd4·0xd8] 写回消费方、常量窗三槽语义名（R248
/// 沿留移交——调用形登记未展开）。
pub const FN_PROV_ORIENTATION_QUERY: u32 = 0x6f11_e850;
/// 朝向查询体体长（496B）。
pub const PROV_ORIENT_SIZE: u32 = 496;
/// 朝向查询体栈 cookie 装载站（`MOV EAX, dword ptr [0x6fb6a774]`）。
pub const PROV_ORIENT_COOKIE: u32 = 0x6f11_e856;
/// clamp 常量装载站（`MOVSS XMM0, dword ptr [0x6fb59468]`）。
pub const PROV_ORIENT_CLAMP_CONST: u32 = 0x6f11_e8a8;
/// 'orp^' 记录首键写站（`MOV dword ptr [EBP + -0x30], 0x5e70726f`）。
pub const PROV_ORIENT_TAG_STATION: u32 = 0x6f11_e96c;
/// 查询循环头站（`MOV ECX, dword ptr [EDI + 0xa8]`）。
pub const PROV_ORIENT_LOOP_HEAD: u32 = 0x6f11_e9a7;
/// vt slot8 虚调站（`CALL dword ptr [EAX + 0x20]`）。
pub const PROV_ORIENT_VT8_CALL: u32 = 0x6f11_e9c6;
/// 提交调用站（`CALL 0x6f11e680`）。
pub const PROV_ORIENT_COMMIT: u32 = 0x6f11_ea02;
/// 写回站一（`MOV dword ptr [EDI + 0xd4], EAX`）。
pub const PROV_ORIENT_WRITEBACK_D4: u32 = 0x6f11_ea0f;
/// 尾调站（`CALL 0x6f11fe70`；体未逐沿留）。
pub const PROV_ORIENT_FE70_CALL: u32 = 0x6f11_ea1c;
/// 写回站二（`MOV dword ptr [EDI + 0xd8], EAX`）。
pub const PROV_ORIENT_WRITEBACK_D8: u32 = 0x6f11_ea28;

// ── 执行域链 join（R239 在档闭合三族；本模块零复制单源） ──

/// 族1 执行域目标＝CTriggerWar3 分发站（vt 槽3；join
/// `trigger_events::va::FN_DISPATCH_STATION`——e0211 P① 执行链全通在档）。
pub const F1_DISPATCH_JOIN: u32 = crate::script_runtime::trigger_events::va::FN_DISPATCH_STATION;
/// 族1 fire 门（join `tick_exec::va::FN_FAMILY1_FIRE`——E-0211 增补Q 源侧
/// walker 定谳同址）。
pub const F1_FIRE_JOIN: u32 = crate::script_runtime::tick_exec::va::FN_FAMILY1_FIRE;
/// 族3（comp）执行域目标＝vt 槽18 真体（join
/// `motion_dispatch::FN_VT48_TARGET`——CBhPoProjectile；CBhPoBehavior slot18=
/// ret 4 空桩＝[`crate::world_runtime::world_sim_sub::dispatch48::CBH_PO_BEHAVIOR_SLOT18`]）。
pub const F3_COMP_SLOT18_JOIN: u32 = motion_dispatch::FN_VT48_TARGET;
/// comp 到期回注闭环零元写站（FUN_6f11df40；callers 恰 [`COMP_ENQUEUE_ZERO_CELL_CALLERS`]
/// ＝[`motion_dispatch::ensure_follow_up_3a0`] 单源进站；'e~jp' 键 join
/// [`motion_dispatch::KEY_FOLLOW_UP_EJP`]；**WS32 ⑤ 取消旗写方普查族成员**
/// ——站 `0x6f11df4f` `OR dword [entry+0x10],0x10000`＝到期旧条目取消；
/// 本体仍体未逐沿留）。
pub const COMP_ENQUEUE_ZERO_CELL: u32 = 0x6f11_df40;
/// comp 零元写站 callers 恰 1（ws16q [1]）。
pub const COMP_ENQUEUE_ZERO_CELL_CALLERS: [u32; 1] = [0x6f12_03a0];
/// comp 镜像兄弟体（FUN_6f11dfc0；callers 恰 [`COMP_MIRROR_SIBLING_CALLERS`]；
/// 体未逐＝沿留——ws16q [2] 新站化；**WS32 ⑤ 取消旗写方普查族成员**——站
/// `0x6f11dfcf` 同款置旗）。
pub const COMP_MIRROR_SIBLING: u32 = 0x6f11_dfc0;
/// comp 镜像兄弟体 callers 恰 2（ws16q [2]）。
pub const COMP_MIRROR_SIBLING_CALLERS: [u32; 2] = [0x6f11_fba0, 0x6f12_0130];
/// comp 入堆核（FUN_6f11e410；callers 恰 [`COMP_SIFT_UP_CALLERS`]——R239
/// 「WS24 表内＋0x6f11e140 新站」全站化）。
pub const COMP_SIFT_UP: u32 = 0x6f11_e410;
/// comp 入堆核 callers 恰 4（ws16q [4]）。
pub const COMP_SIFT_UP_CALLERS: [u32; 4] = [0x6f11_df40, 0x6f11_dfc0, 0x6f11_e140, 0x6f11_e1d0];
/// 族4 执行域＝直调分发器（join `prmaps_patrol::FN_FAMILY4_DISPATCHER`——
/// 族4 无 (l) 伴队，执行位已接线）。
pub const F4_DISPATCH_JOIN: u32 =
    crate::world_runtime::world_sim_sub::prmaps_patrol::FN_FAMILY4_DISPATCHER;

// ── 交叉互证与负普查（R240；登记面） ──

/// CBhPoProjectile vt+0x0c＝0x6f11f730（ws16r read_bytes `30f7116f`；
/// =`dispatch48::VFT_CBH_PO_PROJECTILE`+0x0c 槽＝`motion_dispatch::COMP_VT_0C_RESET`
/// 双源互证——**复位域非绑定体**：comp 不经 vt+0x0c 进句柄绑定，R240）。
pub const CBH_PO_PROJECTILE_VT0C_CROSS: u32 = motion_dispatch::COMP_VT_0C_RESET;
/// 句柄域 bit31 立即形写方双形全域零命中（R240 §G：`81 /r [reg+0x14],
/// 0x80000000` 组七形＋`C7 /0 [reg+0x14],0x80000000` 形七形，.text 9,752,576B
/// 全覆盖）——铸位源＝`region_pool_inner::FN_HANDLE_ALLOC` 负域
/// `OR EAX,0x80000000` 铸位＋ctor −1 哨兵（判读候选＝句柄域符号位；
/// ws16p/q 十四 pattern 零命中，测试直钉 raw）。登记面：位型负普查零建模。
pub const HANDLE_BIT31_IMM_FORM_PATTERNS: u32 = 14;
