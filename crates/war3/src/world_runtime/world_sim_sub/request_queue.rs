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

mod ws29_prov_arms;
mod ws30_threshold_timer;
mod ws31_ws32_joins;

pub use ws29_prov_arms::*;
pub use ws30_threshold_timer::*;
pub use ws31_ws32_joins::*;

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
