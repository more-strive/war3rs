//! 世界模拟本体订阅面（E-0231 增补（WSIM-EV）WS1–WS5＋WSIM-EV2 WS6–WS8＋
//! WSIM-EV3 WS9–WS11 定谳消费；对局台账 R222 WSIM-W 纯消费写码窗
//! 2026-12-10——零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读）。
//!
//! 权威面＝`docs/evidence/e0231.md`「增补（WSIM-EV·R219）」§WS1–WS5＋「增补
//! （WSIM-EV2·R220）」§WS6–WS8＋「增补（WSIM-EV3·R221）」§WS9–WS11；期望值源
//! ＝`evidence/summaries/e0231-wsimsub-ev-static.txt`（sha256 `c6dd16c8…b52ca`）、
//! `evidence/summaries/e0231-wsimsub2-ev-static.txt`（sha256 `39d22976…47299`）、
//! `evidence/summaries/e0231-wsimsub3-ev-static.txt`（sha256 `d6e0762d…e05999`，
//! 三份双跑同哈希）；探针 parsers/probe_e0231_wsimsub{,2,3}_ev_static.py（自检
//! 全 PASS）。目标 `Game.dll` sha256 `e04d1716…0c3a`。
//!
//! 子模块（按定谳分件）：
//! - [`subscription`]：WS1 订阅原语 `FUN_6f0437e0` 直接站 23 全表＋宿主域四
//!   分类＋结构性定谳（订阅容器=宿主内嵌 CAgentTimer 族对象）＋WS7/WS9 落族
//!   闭网（23 站全部走族1 Agile/Timer Dispatch 域）＋WS11 越表读噪声勘正；
//! - [`dispatch48`]：WS2 派发槽 vt+0x48 普查——谱系内实现者恰两类，WS8 勘定
//!   `CBhPoBehavior` slot18＝`ret 4` 空桩（真体仅 CBhPoProjectile）；基表
//!   +0x44=purecall；单位侧 SmartPosition 无 +0x48＝单位不占 Behavior 队列；
//! - [`prmaps_patrol`]：WS4＋WS8 族4 fire 业务链全形——分发器 `FUN_6f0fa680`
//!   50 条（tile id 变更旗消费：组环×位图→逐置位位巡检→走查后清零）＋巡检体
//!   `FUN_6f0fa7b0` 86 条＋复检体 `FUN_6f0fa210` 16 条；
//! - [`async_idle`]：WS12（WSIM-EV4 R230）AsyncIdle 泵 `FUN_6f02eef0` 全形
//!   ＋三 (l) 伴队状态（族1(l)=AGILE+0x44/族2(l)=+0x68/族3(l)=+0x110；走查
//!   力学=`tick_consumers::TimerDomain` 单源步进核复用——WS12 walker 三族
//!   52 条同构；量子推进量/门读数=显式供给面）；
//! - [`rebuild_flush`]：WS13 重建冲刷执行域 `FUN_6f035f30`——五趟对冲刷
//!   （族2/族3 主队+伴队位旗清→壳→弹环）＋族1 两队堆级释放＋Ipse mgr 销毁。
//! - [`region_pool`]：WS21（WSIM-EV6 R234）区域条目池与槽容器族六体消费——
//!   池取原语 FUN_6f0f8610（CIpse mgr+0x5d8 池/CPmRegion@NIpse/默认特征字
//!   'amp^'/'rmp^' 工厂双键对臂闭环）＋扩容对（[1,64] po2 地板＋CPmRegion*
//!   槽表）＋容器初始化体＋CWidget 位置/区域宿主（WS16 位门第二实例）＋
//!   CPoPos vt+0x0c 复位体（请求描述符 bit31 域＋双请求面）；
//! - [`region_pool_inner`]：WS25（WSIM-EV7 R237）区域条目池内层闭环消费——
//!   CPmRegion@NIpse 池对象构造体（「挂链」记法勘正）＋池取简形孤儿体＋
//!   分配器在档 join＋[CIpse+0x234] getter 读方族＋CPmRegion vftable 八槽／
//!   vt+0x0c thunk／句柄绑定体（描述符请求键消费语义闭环）＋工厂臂字节级；
//!   R239 WS26 三候选定谳＋R240 体级勘正（R241 消费落注）＋WS29（WSIM-EV9
//!   R242，R243 消费落注）内层两件体级（视窗夹取→世代戳→逐格走查＋关注
//!   掩码合成／stride8 追加表原语，E-0267 §4/§5 布局对合）＋句柄域内原语对
//!   体级（指定 key 占位写／空闲链游标自动分配）＋句柄表 stride8 扩容填充
//!   原语；WS30（WSIM-EV10 R244，R245 消费落注）表尾站对 59B 字节全等孪生
//!   ＝stride8 重复填充原语两独立实例＋前保留区扩容原语体级（Ghidra
//!   Ordinal 销案）＋掩码合成全形 emu 5 向量（转录
//!   `query_interest_mask`）。
//! - [`request_queue`]：WS27（WSIM-EV8 R239）＋EV8B（R240）(l) 队内容注册面
//!   →执行域接线消费——三族 fire 门站表＋续订门决策（两旗三测——R248 勘误
//!   注记三 (b)）＋池 free 尾段行为核＋prov
//!   九生产方注册形表＋排队体/插入原语/池模板站面＋孤儿体登记（条目布局=
//!   motion_dispatch E-0250 单源 join）；WS29（WSIM-EV9 R242，R243 消费
//!   落注）臂内九件体级登记面（getter 三体字节全等／整数差报发射体／float
//!   写终端＋live 值收敛提交体／量化体／'ler^'² 差报三分投＝满写窗 0x2C）
//!   ＋三键 LE 值序读法勘正＋孤儿孪生关系定谳（同族两支非同体）＋交叉站
//!   定谳（重排队体纯虚槽进入形非孤儿）；WS30（WSIM-EV10 R244，R245 消费
//!   落注）双微体零引用站（int 写孪生直写形／XOR 翻转＝遗留构建变体候选）
//!   ＋三臂旁站双体（'gis^' 21 vtable 槽非孤儿／'dne^' 第四键新面 e0278 摘
//!   链对私有）＋ThresholdLis 域四体（dc00 在档即引／dff0 收敛候选提交体
//!   ／'sil^' 发射体＝CPoReThresholdLis join／阈值谓词）＋软减/除 ABI emu
//!   定谳（量化语义 `*out=(v−clamp(base+rate·live))/rate`）＋CAgentTimer
//!   调度上壳对；WS31/WS32（WSIM-EV11 R246／WSIM-EV12 R248，R249 WSIM-W9
//!   消费落注）prov 域四体（dff0 双上游 dir/L 写变体＋CPoPosBh vt+0x48 薄
//!   宿主＋CRlProperty::LoadFieldsFromStream＋装载头段）＋调度域（'agl' 门
//!   句柄槽同步体／CAgentTimerExtended vt slot9 装载体／栈临时析构体／vt
//!   slot9 新钉）＋类属（InstanceGenerator<CBuffCripple> vt+0x4c 双钉／非
//!   槽方法共享版本括号分派帮助体）＋取消旗写读闭环（写方两变体＋普查 18
//!   站——两旗三测勘正；12 体逐句已闭＝WSIM-EV13 ⑦〔R256〕R257 落注，见
//!   [`request_queue::PROV_CANCEL_FLAG_CENSUS`] 注）＋
//!   双旗装载体＋朝向查询体＋阈值双源定谳＋WSIM-EV13 ③ CAgentTimer 0.03f
//!   周期键 0x8026a 交叉注（[`request_queue::GAME_STATE_TIMER_KEY_8026A`]）；
//!   WS31⑤/
//!   WS32① 落 region_pool_inner（六汇聚旁站体＋调用链新站＋grow 助体）。
//!
//! WS3（族映射勘误终局＋四族全链表＋七队列×走查宿主全景）落在
//! [`crate::tick_consumers`]（`WS3_FIRE_CHAIN`/`WS6_*`/`WS10_QUEUE_WALK_HOSTS`）
//! ——族映射单源在 tick_consumers，本模块不复制；族2/3 派发体转录在
//! [`crate::world_runtime::motion_dispatch`]（E-0250 域，单源）。
//!
//! **余留沿留（R221 移交，均低优）**：①`CAgentTimerEvent`（AgentRef.cpp，
//! 2 槽）的精确角色；②`FUN_6f03e790` 内 `&mgr+0x40` 读面的精确用途
//! （WS11 已判＝运动域请求执行体，订阅面假设证否）；③CAgentTimerEvent
//! vtable 寄存器中转装填形；④`CBhPoBehavior` comp 惰建包装器面（WS8）。
//! **产品取舍已登记（GAME-TICK-W R226 整合窗）**＝[`subscription::
//! PRODUCT_RETENTION_FACES`] 四件裁定落档（不建模登记面，非行为面）。
//! **移交注记已消化（R226）**：world_events GAME_TICK 表按 WS10 七队列全景
//! 的产品侧重排＝`world_events::seven_queue_panorama`（缺的 (l) 队/重建冲刷
//! 走查宿主=缺席登记）；族2/3 派发执行位＋族4 fire 驱动＝tick_exec lane
//! 接线（`FamilyDispatchLane`/`family_dispatch_lane`——蓝图=`tick_consumers::
//! WS3_FIRE_CHAIN`×`WS10_QUEUE_WALK_HOSTS` const join；族4 真执行=
//! [`prmaps_patrol::PrMapsPatrol::dispatch_dirty_tiles`] 经
//! `TickExecCore::prmaps_patrol` 进 GAME_TICK 链，变更旗位图显式输入面=
//! `TickExecCore::prmaps_mark_dirty_tile`）。

pub mod async_idle;
pub mod dispatch48;
pub mod prmaps_patrol;
pub mod rebuild_flush;
pub mod region_pool;
pub mod region_pool_inner;
pub mod request_queue;
pub mod subscription;
