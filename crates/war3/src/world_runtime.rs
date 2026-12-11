//! 世界运行时——worldstart/worldclock/netsession 三模型的正式持有与推进对象
//! （E-0231 事实A/D/F 装配；2026-11-14 运行时班，纯消费零新取证）。
//!
//! 职责（对齐任务边界「正式运行时对象可持有并推进模型」）：
//! - 持有：世界编排状态 [`GameObject`]（worldstart）+ 世界时钟域 [`WorldClock`]
//!   + 玩家记录表 [`SessionRuntime`]（netsession）；
//! - 推进：[`WorldRuntime::world_start`]（显式输入=旗标 0x80000/隐藏实参；结构化
//!   失败面透传）与 [`WorldRuntime::advance`]（显式时间输入=帧驱动时间戳，原版经
//!   E-0231 事实C thunk 的 FUN_6f14cd40 值，来源体未证故由调用方给值）与
//!   [`WorldRuntime::drive_tick`]（正式帧驱动=别名桥单一源，经
//!   [`crate::tick_runtime::TickRuntime::drive`] 单一泵——宿主侧接线面）；
//! - 别名同步（raw 定谳，见 `session_runtime` 档头）：env==记录表基址，slot 0
//!   记录与 env 前 0x304 字节同体——时钟泵读的 [env+0x278]/[env+0x284] 就是
//!   slot 0 记录的 GAME_STATE/命令缓冲。advance 入口以**会话记录为准**覆写时钟
//!   副本（state_0278/cmd_buffer_0284/local_slot_0610），出口回写（含泵内
//!   5→6 PAUSED 直写）。回写是同一 dword 的别名落账，不经 SetGameState 合法性
//!   判定（合法性属写方；泵内唯一写=5→6 恒合法）。
//! - 相位投影 [`WorldPhase`]：WaitWorld（编排未过终门）→WorldInitialized（终门
//!   过、走时门未开）→Playing/Paused（走时门开=slot0 GAME_STATE≥PLAYING；
//!   PAUSING 归 Playing——原版 PAUSING 期时钟照走，turn 边界才 PAUSED）。
//!   世界初始化与开跑站的**先后序静态未闭**（开跑站触发源=E-0231 新沿留），
//!   投影按「初始化优先」排序，不声称序已证；两事实各自独立透出
//!   （`world_started`/`clock_gate_open`）。
//!
//! 边界（勿越）：**不自驱、无自主世界更新**——时间/事件/站体触发都是显式输入，
//! 不构成可玩或真实 Live；未证外域调用保留为三模块既有 host 钩（钩面单一源=
//! `WorldStartHost`/`ClockHost`/`SessionHost`，本模块不复制钩表，[`RuntimeHost`]
//! 仅作合并标记）；累加分母 [env+0x22b8] 写方未证（E-0231 未决⑨），门开且未
//! 暂停时遇零=原版 `DIV` 无保护（#DE）——运行时以 [`AdvanceBlocked`] 显式拒绝，
//! 不补写不吞错；暂停旗标 [env+0x22bc]（FUN_6f30eb20 异或翻转=E-0213 面二）的
//! 写方路径不在本面——运行时不写它，调用方按证据显式置位。

use std::num::NonZeroUsize;

use crate::session_runtime::SessionRuntime;
use crate::worldclock::{
    self, ClockEvent, ClockHost, WorldClock, STATE_PAUSED, STATE_PAUSING, STATE_PLAYING,
};
use crate::worldstart::{self, GameObject, WorldStartFailure, WorldStartHost};

/// P2 寻路/地形阻挡数据模型（E-0212/E-0210/E-0231 消费；零执行）。
///
/// 独立子模块——与运行时时钟/会话同域，但**不接任何推进钩**：查询恒 Pending、
/// 命令只回执不执行（详见 [`pathing::PATHING_PENDING`] 边界清单）。
pub mod pathing;

/// 单位移动请求/寻路查询三态边界层（E-0212/E-0231 消费；纯求值零执行）。
///
/// 独立子模块——消费 [`pathing`] 数据模型，**不接任何推进钩、不入
/// GameTick**：Closed/Pending/Unsupported 三态，无可行路径变体（见模块档）。
pub mod movement;

/// P2 战斗规则独立模型（E-0211 注册锚/E-0231 GameTick 消费链消费；零伤害
/// 公式、零自动事件——生命周期七类转移×战斗意图×Pending 事件，全部显式
/// 输入；与 `entity_store` 战斗子层/`tick_consumers::BattleTickDomain`
/// 并行分立，详见 [`combat_rules::COMBAT_MODEL_DECLARATIONS`]）。
pub mod combat_rules;

/// P2 伤害 native 入口契约（E-0240 消费；UnitDamageTarget/UnitDamagePoint
/// 参数门×解析短路×WidgetDamageData 构造×Point 双域分派——承伤管线/空间
/// 枚举/延迟激发归窄宿主接口 [`damage::DamageHost`]，零 Pending 壳）。
pub mod damage;

/// P2 承伤数值管线（E-0240 班H/I/J/L+E-0247 跨越门消费；2026-11-17 刀）——
/// CUnit::ReceiveDamage 0x6f67dc40 门序可执行转录：已死/免疫/修正器两轮/格挡/
/// 护甲双模式/DamageBonus/夹取/落血 vt+0x128/差报/死亡跨越；未闭合运行期域
/// 显式供给或结构化拒绝（见 [`receive_damage`] 模块档）。
pub mod receive_damage;

/// 单位命令执行域（E-0250 主班+增补班消费；2026-11-17 写码班线C 刀）——
/// 订单接单执行体（点/立即推入+CAbilityMove 记录模型+0/b8/b9/dd 三码）+
/// 已证接单记录与位置写原语；tick 仅返回结构化 Pending，不执行未闭合位移、
/// 停止/驻守与调度（R-UC/R-UM 见模块档），不接客户端 tick。
pub mod unit_orders;

/// 订单验证层（E-0261 事实A/R-A/R-B 消费；W2 写码班线C，2026-11-17）——
/// 运动带平行验证层四站族可执行转录（线扫/航点链验证/截断/环回退核/单点
/// 重验证）+探针臂全谱（派发壳×三跨度臂×块探针）；A\*/图搜索体=未见
/// （调用面穷尽级）——零搜索体落码（见 [`pathing::PATHFINDING_MAIN_ALGORITHM`]
/// 注记升级）。
pub mod order_validation;

/// 编队带 0x6f8a（E-0261 事实D/R-E 消费；W2 写码班线C，2026-11-17）——
/// 组逐员下单布点四连查目标改写链（`FUN_6f8ad6e0` 逐值）+布点查询布尔面
/// （自由点搜索核=Oracle 显式供给，禁伪造搜索体）；与 `unit_orders` CGroup
/// 广播带（同点透传）并存分立。
pub mod formation_band;

/// P2 战争迷雾核心（E-0259 消费刀，2026-11-17）——雾图布局/三态判定/
/// 单格·矩形·整行·圆域（r≤2）写核与开关门的格坐标域模型；r≥3 扫描线
/// 半宽表（建造体不在库）结构化拒绝，单位视野/共享视野/渲染面 Pending
/// （见 [`fog`] 模块档）。
pub mod fog;
/// 物品与库存系统运行时域（E-0309 首批可落码契约 I1–I6＋增补一消费，2026-12-02
/// I2-W 写码窗）——`CItem` 模型与 10 标志位、`SetItemCharges`／`CItem_ConsumeCharge`、
/// 6 枚物品事件码、`Units\ItemData.slk` 与 `CItemClass`、`CAbilityInventory` 六格槽
/// 与门控、`vt+0x2d4` 绿字加成写入槽、`CItemPool` 权重表与抽取核。
pub mod item;
/// 非攻击技能/施法与订单下发域（E-0310 首批契约 S1–S6 消费，2026-12-02 S2-W 写码窗）——
/// `CAbility` 布局与七槽链表 `FindAbility`、`CAbilityDefData` stride-0x68 与
/// `AbilityData.slk`、增删/等级（原版 Inc max+1）/永久/玩家禁用、7 级前置门与冷却
/// （0.01f 重排）、5 阶段施法状态机（效果体＝回调钩 U-S4）、10 枚双码施法事件与
/// 9 个 `GetSpell*`、348 条静态订单表与 `Issue*Order*` 路由（U-S3 变体显式 Unsupported）。
pub mod spell;

/// 软浮点 ABI 族（E-0250 增补三消费，2026-11-17）——FUN_6f0527e0 家族七
/// 原语位级转录（截断式无 IEEE 舍入：mul/add/sub/div/rcp/sqrt/int→f32）+
/// 0x6f952fc0 近似倒数表 1025×u32（hex 档逐字节锁定；跨机确定性算术）。
pub mod softfloat;

/// 弹道／驱动体运动步进核（E-0250 主班+增补三消费，2026-11-17 刀2 含到期泵；
/// 增补四落码契约 C1..C10 消费，2026-11-26；适用范围收窄 2026-11-30）——步进
/// 合成 FUN_6f11ff20 全式×施加体 FUN_6f11fba0 主序×位置双域（锚/帧外插+仿射
/// 写）×重臂 FUN_6f11dfc0×walker+弹环+时同步（6f036f10/035150/034fd0——comp
/// 队列=族3〔事实W#1 选队位〕，WS12 复钉/WS15 勘正；模板机制=增补三
/// 6f036fb0 lane 同构转录）×派发门 6f037140×到期批处理泵 FUN_6f02eef0；
/// BSS 运行期 cell 缺省=静态初值（见
/// [`motion_values`]）；余未闭体结构化登记不猜（见 [`motion_exec`] 模块档）。
/// **不是单位行走的还原口径**（单位行走＝路径带 CLrPath 族每帧步进，E-0250
/// 增补六已取证并落码于 [`motion_walk`]／[`motion_walk_step`]）。
pub mod motion_exec;

/// 弹道／驱动体运动步进链（E-0250 全班+E-0261/E-0262 消费，2026-11-18 移动
/// 窗接线刀；增补四 C1/C6/C7 接线，2026-11-26；增补五 C11／C13／C16／C17
/// 消费与适用范围收窄，2026-11-30）——接单（unit_orders 纯函数）×装载即时
/// 首施加（FUN_6f6b2c70 直调 6f6b6700 定谳）×到期批处理驱动（FUN_6f02eef0
/// 泵+walker+派发门+vt+0x48 目标体+延迟体+0xd019c 尾发射）×复位站
/// FUN_6f11da90（停止/移除）×暂停门×位置单一源（provider 对解；JASS 查询/
/// 实体快照/呈现共面）——运行时组装面 [`motion_chain::UnitCommandRuntime`]。
pub mod motion_chain;

/// 运动域运行期 cell 的静态初值与常量锚（E-0250 增补四事实U／事实Y.8；
/// 契约 C1／C2，2026-11-26）——七 cell 各一处写站=.text 静态初始化器 thunk，
/// 由 `MSVCR120!_initterm` 在 DLL_PROCESS_ATTACH 时调用。
pub mod motion_values;

/// 角度主臂（E-0250 增补四事实Y.1；契约 C3，2026-11-26）——FUN_6f1b6f70
/// 门（比 |v|）＋acos 核 FUN_6f052db0 两表定点插值转录＋2π 折叠。
pub mod motion_angle;

/// provider 带原语（E-0250 增补四事实Y.2／Y.3；契约 C4／C5，2026-11-26）——
/// bf30 再锚定＋ce30 加速度增量全式（冲零支／节点 bit29／vt+0x50 通知）＋
/// 6c690 上限＋120320 速度装位三连（this=provider）。
pub mod motion_provider;

/// 到期派发目标体与 comp 元数据（E-0250 增补四事实V／W；契约 C6..C9，
/// 2026-11-26）——CBhPoProjectile vtable/字段锚×条目布局×预步 FUN_6f11f9d0
/// 全式×vt+0x48 FUN_6f120440×重插臂 FUN_6f0364c0×复位站 vt+0x0c。
pub mod motion_dispatch;

/// 0xd019c 实参供给层（E-0250 增补四事实X，2026-11-26；中性命名）——延迟
/// 对象类 CMissileBounce 身份×更新路由×comp 解析 FUN_6f773b90×实参装配
/// FUN_6f6b6700→FUN_6f773bf0（五连 ÷2⁵ 缩放＋宿主原点减）×各门体。
pub mod motion_supply;

/// 运动链装配期挂接（E-0250 消费注记四「登记给整合窗」消费，2026-11-26 对局线
/// 整合窗；增补五 C13 挂接输入对照与 C11 地图域对账供给，2026-11-30）——世界
/// 单位集（脚本序活性集，E-0253 U-B6 落世界站）成员对账入链
/// [`motion_chain::UnitCommandRuntime`]：位置＝放置事实过地图域钳制、速度＝
/// 对象库 `umvs`（E-0229／E-0250 事实C）、订单掩码＝工程承载、死亡旗 bit8
/// 初值＝引擎值、移除走 E-0264 停单承载；地图域矩形随同供给（地形缺席＝
/// 未供给，审计行明示）。宿主面=`world_entry::WorldEntryChain`。
pub mod motion_wire;

/// 地图域矩形与地图域钳制（E-0250 增补五事实Z；契约 C11／C13，2026-11-30）
/// ——`[Agile+0x6c..+0x78]` 来源（地形点表首／末记录角坐标
/// `T(n)=128·(n−256)`）×记录 dword0 角坐标打包式×钳制 FUN_6f02f150。
pub mod motion_mapdomain;

/// 世界域↔provider 域换算位级（E-0250 增补五事实AA；契约 C12，2026-11-30）
/// ——世界→provider 六指令位形（÷32，复用 [`motion_exec::clamp_bits`]）×
/// provider→世界五指令（×32）×软减／软加下界。
pub mod motion_convert;

/// 按上限缩放支（E-0250 增补五事实AE.1；契约 C15，2026-11-30）——
/// FUN_6f10c3c0（`v=v·(cap·rcp(|v|))`）×FUN_6f054380（`rcp(sqrt)`，复用
/// [`softfloat`] 的软开方／软倒数）。
pub mod motion_scale;

/// 单位行走步进原语（E-0250 增补六事实 AH；落码契约 C18，2026-12-01）——
/// 路径带每帧步进体 FUN_6f116ee0×步进主体 FUN_6f11c320（到点判定／转向差／
/// 速度积分）×装速 FUN_6f11c570（簇内 T=min）；角度回卷 FUN_6f11fe70；
/// provider 状态 `WalkProvider`（CPoPosCl；provider 族四体复用
/// [`motion_exec::MotionProvider`]，三角＝在库 [`motion_angle`] 与
/// `script_runtime::jass_math`）。**零再施加**（增补六事实 AK）。
pub mod motion_walk_step;

/// 单位行走运行时（E-0250 增补六落码契约 C18..C21 消费，2026-12-01）——时钟
/// walker FUN_6f036fb0（时钟头 lane＝mgr+0x14/+0x68 族2 walker〔事实W#2 表/
/// 事实AG ABI〕；WS15 勘正候选 0x6f036f10 属 comp 队列 lane，与此域读法相抵
/// ＝登记未裁，详 `e0250.md` 消费注记九）×簇逐帧更新 FUN_6f1188a0×下单
/// FUN_6f03d3e0×位置读穿 FUN_6f03d790（GetUnitX/Y 核）；瞄点默认＝下单目标，
/// 装有路径网格时按 [`motion_pathfind`] C24 A/B 航点切换。
/// 宿主面=`world_entry::WorldEntryChain`，挂接=[`motion_wire`]。
pub mod motion_walk;

/// 路径层格网、A\* 整数内核与 C24..C27 静态接口（E-0250 增补七 事实 AN..AR／
/// 落码契约 C24..C27 消费，2026-12-01 B8-W 写码窗）——768×384 格编码与单格
/// 通行 `FUN_6f0f5100`×A\* 四体整数核（`FUN_6f0f7170`/`6f0f6c20`/`6f0f7ec0`/
/// `6f0f4390`）×C24 A/B 航点瞄点接口×CLrPath/CPoPos 静态复位初值与重算节流
/// `FUN_6f115060`×放置链单位支 `0x2c` 延迟条目环与谓词 `FUN_6f11b550`（搜索核
/// `FUN_6f0f6940` 与足迹 `[rec+0xcc]` 在本刀保持显式 `Unsupported`）。
pub mod motion_pathfind;

/// 足迹对象 `CPathingFootprint`（`FUN_6f200b00` TGA→列主序字节网格）与 64 单位
/// 格架吸附 `FUN_6f211780`（E-0250 增补八 C29 消费，2026-12-02 B9-W 写码窗）。
pub mod motion_footprint;

/// 多成员簇聚类 `FUN_6f117f00`／质心 `FUN_6f116640`／群组限速 `FUN_6f1177b0`
/// （C30）与朝向归一化 `FUN_6f053df0`／两阶段清簇触发链（C31）（E-0250 增补八
/// 消费，2026-12-02 B9-W 写码窗）。
pub mod motion_cluster;

/// 英雄系统运行时域（E-0308 首批可落码契约 H1–H6 消费，2026-12-01 H2-W 写码窗）——
/// `is_hero_unit_id`、`HeroState`、`Units\MiscGame.txt` 软浮点截断 XP 表、经验升降级、
/// 三围与 8 项软浮点衍生刷新、技能点学习、复活 5 门控与玩家英雄排名缓存。
pub mod hero;
/// 任务／排行榜／多面板域（E-0311 首批可落码契约 Q1–Q6 消费，2026-12-02 Q2-W 写码窗）——
/// `QuestStore`／`LeaderboardStore`（6 比较器排序、ARGB 低 8 位截断打包）／`MultiboardStore`
/// （代理坐标句柄、扩缩容精确契约含缩行递增下标残留）＋HUD 刷新／压制状态机
/// `QuestBoardState`（JASS 桥=`script_runtime::quest_board_natives`）。
pub mod quest_board;
/// 地形通行与形变＋Widget 生命与坐标域（E-0314 首批契约 T1–T5 消费，2026-12-02 T2-W 写码窗）——
/// 角点格读写与刷涂、与 `motion_pathfind::PathGrid` 共用格数组的通行写读（`IsTerrainPathable`
/// 反转极性）、形变管理器与四高度函数、四类 Widget 生命（`0.4f+0.001f` 致死门）与坐标链。
pub mod terrain_widget;

/// 游戏缓存／同步存储／哈希表＋存档句柄序列化域（E-0319 首批契约 H1–H6 消费，2026-12-02 G2-W 写码窗）——
/// `CHashtable` 双层 key 与四标量分表、77 名句柄族统一值表（67 独立核心 `tag=1`／5 共享核心
/// `tag=2..6` tag 门、类型无关存活门）、`CGameCache` 双串键五型分表与 `SyncStored*` 发包队列
/// （JASS 桥=`script_runtime::cache_hashtable_natives`）。
pub mod cache_hashtable;
pub mod camera_fog;
/// 可破坏物/装饰物/可跟踪物（33 名）＋ 声音/音乐（33/37 名）＋ 跨族（4 名）域（E-0324 D1–D5 消费，2026-12-03 D2-W）。
pub mod doodad_audio;
/// 视觉环境与特效子系统（E-0313 首批契约 E1–E6 消费；2026-12-02 E2-W）：
/// 昼夜与天空、闪电与 `LightningData.slk`、特效与 `effecttype` 跳表、天气与 `Weather.slk`、
/// 图像 0xa0 池（U-5 安全口径）＋地面贴花 0x50 池（`UberSplatData.slk`）、漂浮文字硬上限 100 池。
pub mod fx_env;
/// 玩家（22/24）＋ 触发器/条件/事件（32）＋ 组/点/矩形/区域（25，含 2 名复用 E-0324 D5）
/// ＋ 计时器/时间（8）域（E-0327 P1–P5 消费，2026-12-03 P2-W）。
pub mod player_trig_geom;

/// 非 AI 剩余六族 152/153 native 世界运行态域（E-0328 契约 M1–M5 消费，2026-12-03 M2-W）——
/// 选择双选表（M1）、对话/文本/电影滤镜/过场 UI（M1）、世界辅助交互（M2）、
/// 数学/串/转换纯函数（M3）、科技升级（M4）、对局流程/存读档/战役/地图标志/作弊/预载（M5）。
pub mod misc_ui_flow;
pub mod unit_attrs;

/// 单位动画链台架（E-0332 落码契约 1–8 消费，2026-12-05 UANIM-W 纯消费写码窗）——单位动画标签词表
/// `[0x6fbed148]` 64 项与两套分词（媒体侧／JASS 侧）、媒体记录、序列请求体 `FUN_6f186590` 与请求环、
/// 按索引体 `FUN_6f186820`、序列初始化体 `FUN_6f183a30` 的权重选序（全局精灵 RNG，单候选也抽）、
/// 显式时间推进核 `FUN_6f77a1e0`＋回绕核 `FUN_6f77ba30`＋全局序列钟 `FUN_6f77b8a0`、队尾推进体
/// `FUN_6f183970`（滞留标／循环重选）、采样输入（媒体序列号＋绝对时刻＋全局钟 → 现行采样核）、
/// 引擎侧请求方（CUnit 槽 +0x8c／+0x90、死亡／腐朽／消散、两切换回调决策表、精灵事件登记／派发）与
/// JASS 动画 native 桥映射。纯运行态模型零呈现依赖（采样核在 `render::anima`）。
pub mod unit_anim;

/// AI 脚本域 130 native（AI 入口 6 ＋ AI 专属 124）世界运行态域（E-0330 契约 AI1–AI8
/// 消费，2026-12-03 AI2-W）——每玩家 `AiPlayerState`（三文件编译单元启动登记/6 线程槽/
/// 300k op/暂停引用计数/12 槽 LIFO 命令栈/16 枚 `+0x2d0` 位开关与难度映射）、线程
/// 驱动 `ai::AiThreadDrive`（`main` 首跑直跑部分；`0xd01bf` 排程/重启 Pending）、
/// 攻防队长 `AiCaptain`（5 枚 `+0x6c` 位/变形别名/就绪度）、经济/采集/城镇/
/// 费用查询，以及 AI6–AI8 战术深层（选址放行门/扩张/野营/传输链/心跳/守卫点/合并/
/// 敌基地/自杀）。未取证的评分核与编队执行经 [`ai::AiTacticalWorld`] 委派。
pub mod ai;

/// 区域 enter/leave 上游检测链（E-0267 消费，2026-11-17）——跨格检测站
/// FUN_6f11c150 全链（格变更门/八层记录栈/新旧格条目+对象域双代标去重/
/// leave·enter 双道）×4CC 白名单转发 FUN_6f03a3b0×region 路由/派发——
/// 火面移交 tick_exec `emit_region_event`（E-0263 §3 下游；量化体与空间
/// 注册侧未档=显式输入边界）。
pub mod region_detect;

/// 尸体腐化触发链（E-0264 面⑤ 消费，2026-11-18）——腐化触发体
/// FUN_6f67e8c0 全式×布防 FUN_6f67eee0（内部键 0xd019d 计时监视+比率
/// 除法+布防旗）；就绪位写方与 DecayTime 常量值=显式输入边界。
pub mod unit_decay;

/// 世界模拟本体订阅面（E-0231 增补（WSIM-EV/WSIM-EV2/WSIM-EV3）WS1–WS11 消费，
/// 2026-12-10 WSIM-W 纯消费写码窗 R222）——WS1 订阅原语 `FUN_6f0437e0` 直接
/// 站 23 全表＋宿主域四分类＋结构性定谳（订阅容器=宿主内嵌 CAgentTimer 族
/// 对象）＋WS7/WS9 落族闭网、WS2 派发槽 vt+0x48 普查（CBhPoBehavior slot18
/// =ret 4 空桩）、WS4+WS8 族4 fire 业务链全形（分发器 50 条＋巡检体 86 条＋
/// 复检体 16 条转录）；WS3 族映射勘误单源在 `crate::tick_consumers`
/// （WS3_FIRE_CHAIN/WS6_*/WS10_QUEUE_WALK_HOSTS）。零行为接线（沿留见模块头）。
pub mod world_sim_sub;

/// 生产机械核心（E-0256 消费，2026-11-18）——训练门序六站+推入四门
/// （返码 2/0xdd/0x20/0xb7/8/9/0）×训练队列构造常量（容量 7+7）×验价
/// 站 ×10 域+A 键特例×资源格系（金 9/木 10/食物 1；写钳 10⁷）×扣账
/// 原语四支（0 扣短路/汇报/分享/单次写回）；训练真扣账时机=沿留②
/// 验价扣账分体承载。
pub mod production;

/// 玩家资源账本（E-0256 §5/§6 消费，2026-11-18 采集与生产窗）——db90
/// 全式（余额 +0x50/+0x60 钳 ±10⁷、累计 +0x170/+0x180 不钳、费率
/// +0x110/+0x120 维护费折减、share 支盟友递归）×JASS 域桥（×10/÷10
/// 四态）×HUD StateReader 适配；**勘正 E-0256 §5.2 格位读法**（详见
/// economy 模块档）。
pub mod economy;

/// 采集状态机（E-0258 消费，2026-11-18 采集与生产窗）——六段可执行
/// 转录（受理门返码/装载单格+双钳/金矿耗尽面/伐木计时/落账三条件门/
/// 入账正账全开/打断禁位/目标失效不复选）；移动=显式到达输入边界。
pub mod harvest;

/// 生产队列世界模型（E-0256 消费刀二，2026-11-18 采集与生产窗）——
/// 入队真扣账站 FUN_6f3eeec0（**闭沿留②**：验价→负扣→预定格→槽写入）
/// ×取消/退款站 FUN_6f3dd7e0（三退款率×位域分叉×槽清除）×目标单
/// 人口门 FUN_6f3e00c0（7/3/0x15）×完成面显式承载（12 事件锚）。
pub mod production_queue;

/// 攻击执行链（E-0257 消费，2026-11-18）——伤害掷算（base×(roll+plus)
/// 负值归零）×掷骰核（≤16 直加/>16 正态近似结构化）×伤害包 flags
/// 0x100/0x180×闪避总站 best-rate×miss 三源×七槽契约；护甲面复用
/// receive_damage（E-0240 同 asm）。
pub mod attack_exec;

/// 门宿主被调常量体与可真算件（E-0257 增补六消费，2026-11-26 R33）：fourCC
/// 'item'/'AInv' 常量×FindAbility 6f46f440（快表五槽+链遍历）×容器包含
/// 6f52b590×is-derived 6f02fbf0。
pub mod attack_find_ability;
/// 攻击允许门其余四调用站宿主（E-0257 增补五消费，2026-11-24 R30）：第二选择体
/// FUN_6f479620／快照体 FUN_6f685560／复合查询体 FUN_6f68abb0／薄壳 FUN_6f68acb0。
pub mod attack_gate_hosts;
/// 攻击允许门门尾两体（E-0257 增补五消费，2026-11-24 R30）：④臂低段枚举体
/// FUN_6f690dd0（纯寄存器、全闭）×⑦臂关系咨询体 FUN_6f68a650（两检查结果显式）。
pub mod attack_gate_tail;
/// 公共尾四虚槽目标体全链（E-0257 增补六消费，2026-11-26 R33）：CAbilityAttack
/// vt+0x2d0/0x2cc/0x2c4/0x2c8 四槽+rangeMissile 三查表体——发布体六参
/// {owner,owner,B1,A1,r2,r1} 真算面。
pub mod attack_tail_slots;

/// 攻击执行链——持续运行链接线（E-0257/E-0240/E-0247/E-0263/E-0264 消费，
/// 2026-11-18）：五通道重调度站×命中站 caseD_1 全式（目标解析→miss 三源
/// →掷算→伤害包 dt=0x10→承伤管线→死亡跨越）×死亡处理七步（赏金门
/// +0x19&0x800/life 直写归零/尸体腐化就绪/三键发射契约）；武器分支
/// 2/3/5/6/7/8=结构化 Unsupported（沿留⑤）。
pub mod attack_chain;

/// boolexpr 求值核（E-0211 增补Z 消费，2026-12-05）：六类对象模型／六求值体／
/// 折算环 FUN_6f278bb0／聚合器 FUN_6f279170／TriggerEvaluate·TriggerExecute·
/// fire 入口体／kind 来源＋组枚举逐单位回调门序——落码契约 C1–C8。
pub mod boolexpr;

/// 三模块 host 钩的合并标记（钩面不在此复制；实现方逐 trait 实现即可传入全部方法）。
pub trait RuntimeHost: WorldStartHost + ClockHost + crate::netsession::SessionHost {}
impl<T: WorldStartHost + ClockHost + crate::netsession::SessionHost> RuntimeHost for T {}

/// 世界相位投影（派生只读，无独立状态机可失步；见档头「相位投影」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldPhase {
    /// 世界启动编排未过终门（含从未调用与最近一次失败）。
    WaitWorld,
    /// 终门已过、走时门未开（GAME_STATE<PLAYING：NONE/JOINED/FAKED/状态 3）。
    WorldInitialized,
    /// 走时门开（PLAYING；PAUSING 归此——turn 边界前时钟照走，原始态经
    /// [`WorldRuntime::session_gate_state`] 透出）。
    Playing,
    /// PAUSED（时钟泵 turn 边界推进至此；恢复站回 PLAYING）。
    Paused,
}

/// advance 前置拒绝（模型层，非原版返回值；见档头「累加分母」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdvanceBlocked {
    /// 走时门开且未暂停，但速度分母 [env+0x22b8]==0：原版 `DIV` 无零保护（asm
    /// 0x6f310090，#DE）；写方未证（E-0231 未决⑨）——拒绝推进，状态零变更。
    SpeedDenominatorZero,
}

/// 世界运行时（构造=env/CRT 零初值；速度分子分母与暂停旗标由调用方显式给值）。
#[derive(Debug, Clone, PartialEq)]
pub struct WorldRuntime {
    /// 世界编排状态（worldstart 写方=FUN_6f1c5bb0 十三段）。
    pub game: GameObject,
    /// env 世界时钟域（worldclock；别名域以会话记录为准，advance 时同步）。
    pub clock: WorldClock,
    /// 玩家记录表+本机槽（netsession 站体写方）。
    pub session: SessionRuntime,
    world_started: bool,
}

impl WorldRuntime {
    /// 构造（`slots`≥1=env 同体记录恒在；本机槽 [env+0x610] 初值显式给定）。
    pub fn new(slots: NonZeroUsize, local_slot_0610: i32) -> Self {
        WorldRuntime {
            game: GameObject::default(),
            clock: WorldClock::default(),
            session: SessionRuntime::new(slots, local_slot_0610),
            world_started: false,
        }
    }

    /// 最近一次世界启动编排是否过终门（失败调用会翻回 false：拆除钩先行）。
    pub fn world_started(&self) -> bool {
        self.world_started
    }

    /// 走时门（[env+0x278]≥PLAYING；独立事实，与 `world_started` 的先后序未证）。
    pub fn clock_gate_open(&self) -> bool {
        self.session.gate_state() >= STATE_PLAYING
    }

    /// 走时门原始 GAME_STATE（=slot0 记录 +0x278；名表 [`crate::netsession::state_name`]）。
    pub fn session_gate_state(&self) -> i32 {
        self.session.gate_state()
    }

    /// 相位投影。
    pub fn phase(&self) -> WorldPhase {
        if !self.world_started {
            return WorldPhase::WaitWorld;
        }
        match self.session.gate_state() {
            STATE_PLAYING | STATE_PAUSING => WorldPhase::Playing,
            STATE_PAUSED => WorldPhase::Paused,
            _ => WorldPhase::WorldInitialized,
        }
    }

    /// 世界启动编排（FUN_6f1c5bb0；输入=旗标 0x80000/两隐藏实参〔值面不入观测〕，
    /// 其余输入经 [`WorldStartHost`] 钩）。成功时施加第 12 段 FUN_6f30f6e0 速率档
    /// 写到时钟域（env+0x22a8/0x22ac）；失败面/已执行段状态写见
    /// [`worldstart::world_start`] 档注。
    pub fn world_start(
        &mut self,
        host: &mut dyn WorldStartHost,
        flag_0x80000: bool,
        hidden_ecx: u32,
        hidden_edx: u32,
    ) -> Result<(), WorldStartFailure> {
        let r = worldstart::world_start(&mut self.game, host, flag_0x80000, hidden_ecx, hidden_edx);
        self.world_started = r.is_ok();
        let effects = r?;
        worldclock::set_rate_tier(&mut self.clock, effects.rate_tier_param);
        Ok(())
    }

    /// 世界时钟泵一次驱动（FUN_6f30ff00；`ts_ms`=帧驱动时间戳，显式输入）。
    ///
    /// 别名同步（档头「别名同步」）；恒 `Ok(true)`=原版返回值。拒绝时不触碰状态。
    pub fn advance(
        &mut self,
        host: &mut dyn ClockHost,
        ts_ms: i32,
    ) -> Result<bool, AdvanceBlocked> {
        // 前置（模型层）：分母零+门开+未暂停=原版 #DE 位形，显式拒绝。
        if self.session.gate_state() >= STATE_PLAYING
            && self.clock.paused_22bc == 0
            && self.clock.speed_den_22b8 == 0
        {
            return Err(AdvanceBlocked::SpeedDenominatorZero);
        }
        let Self { clock, session, .. } = self;
        // env→时钟副本（别名域以会话记录为准）。
        clock.state_0278 = session.records[0].state_0278;
        clock.cmd_buffer_0284 = session.records[0].cmd_buffer_0284;
        clock.local_slot_0610 = session.local_slot_0610;
        let mut bridge = ClockBridge {
            session,
            inner: host,
        };
        let ret = worldclock::advance(clock, &mut bridge, ts_ms);
        // 时钟→记录回写（同一 dword 的别名落账；泵内唯一状态写=5→6 恒合法）。
        session.records[0].state_0278 = clock.state_0278;
        session.records[0].cmd_buffer_0284 = clock.cmd_buffer_0284;
        Ok(ret)
    }

    /// 正式 tick 驱动（2026-11-14 运行时装配班）：**别名桥单一源**——把持有的
    /// env 时钟域与 slot 0 记录同步进 [`crate::tick_runtime::TickRuntime`]，经其
    /// `drive`（内部=[`worldclock::advance`] 单一泵：GameTick/IdleTick 派发+turn
    /// 尾状态回落+journal）推进后整体回写。此前本 `advance` 与
    /// `tick_runtime::drive` 各持一套桥（台账 plan-world-run 轮次 5 接口请求④），
    /// 本面合一；宿主侧（`crate::runtime_host::GameHost`）经本面驱动，不自持桥副本。
    /// 直连 `ClockHost` 的消费方仍可走 [`WorldRuntime::advance`]（两入口共用
    /// 同一守卫与别名口径）。
    ///
    /// 前置分母零拒绝与 [`WorldRuntime::advance`] 同判（E-0231 未决⑨：门开且
    /// 未暂停且 [env+0x22b8]==0=原版 `DIV` 无保护位形——模型层拒绝，状态零变更）。
    /// 时间戳=显式输入（无墙钟）；journal/挂点在 `ticks` 侧跨帧累积。
    pub fn drive_tick(
        &mut self,
        ticks: &mut crate::tick_runtime::TickRuntime,
        host: &mut dyn crate::tick_runtime::WorldTickHost,
        ts_ms: i32,
    ) -> Result<crate::tick_runtime::DriveReport, AdvanceBlocked> {
        if self.session.gate_state() >= STATE_PLAYING
            && self.clock.paused_22bc == 0
            && self.clock.speed_den_22b8 == 0
        {
            return Err(AdvanceBlocked::SpeedDenominatorZero);
        }
        // world→ticks：时钟域全域对齐+slot 0 记录；别名域以会话记录为准
        // （local_slot 同步=advance 同口径——泵只读 [env+0x610] 不写）。
        ticks.clock = self.clock.clone();
        ticks.record = self.session.records[0].clone();
        ticks.clock.local_slot_0610 = self.session.local_slot_0610;
        let report = ticks.drive(host, ts_ms);
        // ticks→world：时钟域整体回持；记录回落（turn 尾 5→6 已在 drive 内经
        // set_game_state 落账，此处只回写副本）。
        self.clock = ticks.clock.clone();
        self.session.records[0] = ticks.record.clone();
        Ok(report)
    }
}

/// 时钟钩桥：`slot_result`（终局冲刷门输入）由持有的记录表作答（asm 0x6f30ff3a
/// 公式单一源），其余钩透传调用方 host；本机槽不在表内时回退 host 钩。
struct ClockBridge<'a> {
    session: &'a SessionRuntime,
    inner: &'a mut dyn ClockHost,
}

impl ClockHost for ClockBridge<'_> {
    fn walk_records(&mut self, clock: &mut WorldClock) {
        self.inner.walk_records(clock);
    }
    fn slot_result(&mut self, clock: &mut WorldClock) -> i32 {
        match self.session.local_state() {
            Some(v) => v,
            None => self.inner.slot_result(clock),
        }
    }
    fn provider_pump(&mut self, clock: &mut WorldClock) {
        self.inner.provider_pump(clock);
    }
    fn outbound_flush(&mut self, clock: &mut WorldClock) {
        self.inner.outbound_flush(clock);
    }
    fn top_up_command_buffer(&mut self, clock: &mut WorldClock) -> bool {
        self.inner.top_up_command_buffer(clock)
    }
    fn rate_factor(&mut self, clock: &mut WorldClock) -> i32 {
        self.inner.rate_factor(clock)
    }
    fn game_tick_payload(&self, clock: &WorldClock) -> f32 {
        self.inner.game_tick_payload(clock)
    }
    fn now_wall(&mut self, clock: &mut WorldClock) -> u32 {
        self.inner.now_wall(clock)
    }
    fn dispatch(&mut self, clock: &WorldClock, event: ClockEvent) {
        self.inner.dispatch(clock, event);
    }
}
