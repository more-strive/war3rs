//! 路径层格网、A\* 整数内核与 C24 瞄点接口（E-0250 增补七 事实 AN..AR、落码契约
//! C24..C27；2026-12-01 B8-W 写码窗，纯消费零新 REA job、零 War3.exe 启动）。
//!
//! 汇编权威：`evidence/summaries/e0250h-walk-asm.txt`（`FUN_6f0f7170` / `6f0f6c20` /
//! `6f0f7ec0` / `6f0f7ff0` / `6f0f5460` / `6f0f6cc0` / `6f0f4390` / `6f0f4250` /
//! `6f0f5100` / `6f0f4520`）与 `evidence/summaries/e0250i-pathev-asm.txt`；
//! 真字节验收向量：`evidence/summaries/e0250i-pathev-emu.txt`（直行 17 / 绕障 23 /
//! 穿障 17 三场景父链与 octile 钉值）。
//!
//! # 模块划分
//!
//! - 本文件：
//!   - **C25 格网与单格通行**：[`PathGrid`]（默认 768×384，4 字节/格，低 24 位覆盖链表头
//!     `0xffffff`=空，高字节标签 `0x01`/`0x02`）与 [`PathGrid::cell_passable`]（`FUN_6f0f5100`）；
//!   - **C26 A\* 四体整数内核**：[`octile_h`]（`FUN_6f0f7170` 正交 15 / 对角 21）、
//!     [`AStarNode`]（36 字节等价结构）、[`Pathfinder`]（1-based `f=g+h` 最小堆扩展与松弛、
//!     预算 `[pf+0x68]` 截断回退最佳节点）；
//!   - **C24 瞄点来源接口**：[`WaypointPath`]（A/B 航点数组，`FUN_6f0f4520` 格心 `+0.5`
//!     与起终点替换），供 [`super::motion_walk`] 消费。
//! - [`ctx`]（公开重导出到本模块根）：
//!   - **C27 上下文初值与重算节流**：[`LrPathContext`]、[`CPoPosResetState`]、
//!     [`MoveTypeDispatchTable`]、[`RecalcThrottle`]；
//!   - **放置链单位支**：[`PlacementDeferredEntry`]、[`PlacementDeferredRing`]、
//!     [`placement_distance_predicate_b550`] 与显式 `Unsupported` 接口（搜索核
//!     `FUN_6f0f6940` 与足迹 `[rec+0xcc]` 留待 C28..C32 消费窗）。
//!
//! # CIpse 管理器格域（E-0250 增补十八消费〔WSIM-W20/R283〕，2026-12-13；登记面注记零行为）
//!
//! CIpse 运动管理器（mgr=`[0x6fbc5fb0]` 单例）格对象域生命周期体级收账＝
//! 增补八⑧ band「世界运行·布点/格域/行走」0x6f10 带 17 宿主的产品承载注；
//! 单源＝`docs/evidence/e0250.md` 增补十八（增补六事实AG「管理器」段格族
//! 调用面体级），本注零重复转录；raw ev21-a＋零桥 PE 直读双通道。
//!
//! - **格域构造/清域**：`FUN_6f1072b0`（1148B 格对象域全量重建体）首步
//!   `FUN_6f107dc0`（153B 八槽全清体；+0x254/+0x258 回调槽不清＝重建越槽
//!   存活）→'amp^' 记录两枚（同键双写形 e0231:1694 桩 join；建站目标
//!   =[mgr+0x234]/[mgr+0x238]＝world_sim_sub/region_pool 域 [CIpse+0x234]
//!   getter（FUN_6f108190）读的同一槽）＋'amb^' 头窗四枚（**'amb^'
//!   0x5e626d61＝'^' fourCC 族新员全库零命中新钉**，0x6f961260 16B blob）→
//!   格对象 [mgr+0x23c..+0x248] 四枚＋查询对 [mgr+0x24c/+0x250]→接线
//!   [查询A+0x1c]=[mgr+0x238]（768×384 格＝本模块 [`PathGrid`] 同源格域）
//!   ／[查询B+0x1c..+0x28]=四格对象（路径上下文；[`ctx::PlacementDeferredEntry`]
//!   ctx_b_tag 经 `FUN_6f107730` 读访问器取的即此查询对象）。
//! - **查询读访问器**：`FUN_6f107730`/`FUN_6f107740`（7B 对＝mgr+0x250/
//!   +0x24c 读）＝EV17 callers 层 23 站「跨域服务」形态 body 级精化
//!   （跨域消费经读访问器非直持对象；unit_attrs/mod.rs ⑧钉逐类归属精化）。
//! - **回调槽域**：`FUN_6f1092e0`/`FUN_6f1093d0`（22B×2 swap-and-return
//!   换装访问器）＋`FUN_6f107f80`/`FUN_6f108290`（28B/31B CALL EAX 空槽
//!   跳过分发体＝player_trig_geom/blight_core ev6_contracts 入队核 join）。
//! - **格域标记派发**：`FUN_6f108750`/`FUN_6f1086b0` 与 `FUN_6f109b70`/
//!   `FUN_6f109ab0` float 前端对（`FUN_6f041c60` floor/trunc 格区间原语
//!   join）→矩形钳位 [[查询A+0x1c]] 格对象界 {+0x54..+0x60} CMOV 四站＋
//!   标写/清标派发（FUN_6f108780/FUN_6f1096d0/FUN_6f109bc0 e0231 在档
//!   join；mgr+0x23c 三槽环）＝e0261 可视锁布点搜索（`FUN_6f03c3b0` 内
//!   6f109ab0([+0x98]+0x1c,1/0)）机制面体级精化（壳面在
//!   [`super::formation_band`]）。
//! - **遍历登记**：`FUN_6f108ea0`（186B visitor 八槽走查三系分立）。
//! - **Waygate 格换算**：`FUN_6f109490`/`FUN_6f109d20`（15B×2 栈架保持
//!   尾跳 shim→{0x6f1112c0,0x6f111950} PE 直读复算钉）＋`FUN_6f1094a0`/
//!   `FUN_6f109d30`（WaygateSet/GetDestination 格换算核＝消费构造体所写
//!   +0x64/+0x68 系数槽＝格域构造-换算闭环；e0328:78/79 钉 join；
//!   FUN_6f111a70 整格读+0.5f 格心对齐＝waypoint.rs FUN_6f0f4520 格心
//!   +0.5 同形面）。
//! - **callee 五按需收账（E-0250 增补二十消费〔WSIM-W21/R292〕，2026-12-13；
//!   单源零重复转录）**：`FUN_6f04e1d0`（81B 可增长缓冲 dword 追加写原语；
//!   流写对象 {+0 vt/+4 基/+8 容量/+0xc 界/+0x10 游标}；容量门→vt+0xc
//!   七参 grow→写址=[+4]−[+8]+游标 存 dword→游标+=4→返 this＝增补十九
//!   [`FUN_6f1a7930`]「MOV ECX,EAX 链式双写」caller 形对合＝其「值写入
//!   原语（体级未开按需）」项闭）＋`FUN_6f04e050`（83B 上项 u16 孪生；
//!   机械七映射差面 {跳转目标址 2 对＋PUSH 0x4→0x2＋LEA [ECX+0x4]→
//!   [ECX+0x2]＋MOV dword→word 系＋ADD 游标 0x4→0x2}＝增补十九
//!   [`FUN_6f10f870`] 逐格驱动「格 +6 偏移 u16 值写」写入本体闭）＋
//!   `FUN_6f111340`（34B 格行双 dword 存储核；EDX=[ECX+0x3c] 行数组；
//!   [EDX+i*12+4]/[+8]=param_2[0]/[1]＝12B/行 stride +4/+8 两分量写＝
//!   [`FUN_6f1112c0`/`FUN_6f111950`]「格行 bit0 三原语 12B stride」同族
//!   对合＋[`FUN_6f1112f0`] 存储核 callee 闭）＋`FUN_6f0fa7b0`（270B 格桶
//!   链逐节点摘除回收体；桶表 [ECX+0x28] 低 24 位=首节点 idx→epoch++→
//!   节点表 [ECX+0x78] 8B/项 {tag,ptr}：回收 FUN_6f0fa210 非零则
//!   [ptr+0x38]=epoch，否则摘除 {XOR 哈希消去 [ECX+0xac]→计数 [ECX+0xb0]
//!   −−→[ptr+0x3c]−−}→尾项 0xffffffff 止＝增补十九 [`FUN_6f0fa720`]
//!   遍历壳「逐项遍历重置/回收」callee 闭）＝**callee 面全闭**。
//! - **沿留（登记）**：callee 十三体＝增补十九 R284 已全闭〔其档
//!   `e0250.md` 增补十九；产品承载注欠账＝本节引用即闭零重复转录；
//!   建站族 {6f0fb740/6f0fb350/6f0fb410/6f0fb3e0}＋visitor 系
//!   {6f1a7930/6f0fa720/6f0f9d80/6f10f870}＋Waygate 系 {6f1112c0/
//!   6f111950/6f1112f0/6f111a70}＋FUN_6f053ff0 引闭〕；EV24 本窗新 callee
//!   十五按需 {6f3785b0/6f3786c0（6f357f90/fa0 尾跳目标）/6f372a90/
//!   6f373c00（e0262 在档 callers 面）/6f34cd50/6f392200/6f0b0230/
//!   6f0a9a50/6f0a9880/6f3431c0/6f346a60/6f349040/6f0fa210/6f107730
//!   （e0231/EV21 在档跨域服务面）}＝**EV25（R296）已全闭**〔`e0250.md`
//!   增补二十一＝八体体级 {6f3785b0 单表循环切换臂/6f3786c0 孪生双表形/
//!   6f372a90 全选臂/6f373c00 选择快照核 CAgentPtr<CUnit> RTTI 锚（结果
//!   数组 Ordinal_405 重建 RTTI 串锚 0x6fb82838）/6f0b0230·6f0a9880
//!   CEditBox 二体/6f349040 句柄双槽比较换装臂/6f0fa210 回收资格判定体
//!   ＝e0231 族 2/3 epoch/代数对 {+0x38/+0x3c} 机制 body 级闭}＋六体在库
//!   引闭 {6f34cd50=e0335 存档栈 push 原语/6f392200=e0335 子帧键槽转发形/
//!   6f0a9a50=e0108 ST0 宽写原语/6f3431c0=e0323 GetCameraEye 族槽 3 缓存
//!   读/6f346a60=e0323 StopCamera/6f107730=e0250 增补十八 CIpse 查询读
//!   访问器}＋e0262 面域指针维持＝callee 面无余量；WSIM-W22 引用即闭
//!   零重复转录〕；
//!   e0294 余项 FUN_6f2b7160 归其域窗；布点簇项旗业务名归 motion_cluster.rs
//!   沿留维持；0xa9-0xaa＝静态码源已闭（FUN_6f4791b0 单站位分＝EV25
//!   增补十五①；文案运行期验证仍他机）/blighted/D2 活实例/R260 相机域
//!   OnWheel＝他机/域窗原样（R292 沿留清单顺延 R300 起＝WSIM-W22 R299 注）。
//!   EV26（R300 增补二十二）对账＝订单重推双体 {0x6f5eb170,0x6f270d00}＋
//!   右键分派核下游八 callee wrapper 面＝订单/分派域承载（request_queue.rs
//!   EV26 收账节 R301 落注）；e0250 L41 沿留①「中段管道」现态更新＝本窗闭
//!   0x6f5eb170＋0x6f276xxx 簇四体，余上游 {0x6f1e8fd0/94b0/9710、
//!   0x6f216530/600、0x6f69d0c0 群其余}按需；本档 callee 面无余量维持
//!   （沿留清单指针顺延 R301 起＝WSIM-W23 R301 注）。
//!   EV27（R303 增补二十三）对账＝FUN_6f373c00 分桶内层全形精化（9 参形
//!   分域 arg4=模式旗〔全选臂传 0＝模式字节恒 3〕/arg5=预算 0xc＝e0335
//!   读法坐实维持〔班中初读勘正候选自撤〕/arg6=计数路径/arg7=跳门旗/
//!   arg8=owner 过滤旗/arg9 中段零读＋三计数 pass＋模式字节 {1,3} 全支＋
//!   分桶键=[unit+0x30] 类型 id＋循环变体四支；本档 callee 面引用即闭零
//!   重复转录＝WSIM-W24 R306 注〔班中 R304/R305 两笔先落库＝让号〕；选择域产品承载＝域窗文件零触碰）。
//!   EV28（R307 增补二十四②③④）对账＝[-0x20] 特殊单位候选源闭（FUN_6f373c00
//!   头段 0x6f373c46..0x6f373c92＝`PUSH [EBP+8]; CALL FUN_6f1c3330`（站
//!   0x6f373c46）→CPlayerWar3*→`[EAX+0x34]` 选集容器（e0262 join）→param_6≠0
//!   →FUN_6f272380（6B＝[player+0x34]+0x1e0 槽取）／＝0→FUN_6f272370（6B＝
//!   +0x1a4 槽取）＝双槽取器对偶形→[-0x20]＝首候选＋候选门链 {null 拒→
//!   FUN_6f037350 解引→'lga+' 门 `CMP [EAX+0xc],0x2b61676c`@0x6f373c7f→
//!   `[+0x20]==0` 门@0x6f373c94→可视门 {FUN_6f66e460(1)/FUN_6f66ea60(1)/
//!   [esi+0x248]&0x200}→[-0x18]}＝seed 换站 CMOVNE @0x6f373eba＝param_4 模式旗
//!   ≠0 ∧ [-0x18]≠0→seed 换特殊首候选＝EV27「arg4 门控 seed 换」上游源闭；
//!   FUN_6f651540 门返回面闭（157B thiscall bool 四支 {arg==this[+0x58]→1/
//!   FUN_6f1bf7e0(vt+0xec(arg),arg)≠0→1/{A≠0 ∧ !(this[+0x5c]&0x2000000)}→1/
//!   {B≠0 ∧ (this[+0x5c]&0x2000000)==0 ∧ FUN_6f1ccfd0(vt+0xec(arg),arg)≠0}→1/
//!   否则 0}＝返 1 站 0x6f6515df/返 0 站 0x6f6515d4＝A/B＝FUN_6f46f440∘
//!   FUN_6f3f8140/6f3f7f00 查询对〔深体按需沿留〕）＝FUN_6f373c00 站
//!   0x6f373cde→[EBP-0x28] 布尔源（[-0x28]）；arg9 中段零读＝EV27 裁定维持
//!   （本窗零新消费站证据）＝WSIM-W25 R309 注；选择域产品承载＝域窗文件零触碰。
//!   EV29（R310 增补二十五③＋e0340 增补十九⑥）对账＝FUN_6f651540 A/B 查询对
//!   〔深体按需沿留〕收口＝**A/B 键发生器形闭**＝FUN_6f3f8140/FUN_6f3f7f00 各
//!   6B `MOV EAX,<imm>; RET` 常量体（BE 'Aneu'(0x416e6575)/'Aall'(0x41616c6c)＝
//!   'turr' BE 4CC 同族读法；栈参全弃＝caller-cleanup 连续消费形）＝A=
//!   FUN_6f46f440('Aneu')/B=FUN_6f46f440('Aall')＝按键查能力记录（'AIab'
//!   GetOrAdd join＝e0250 增补二十二②；production_queue 域 'Aneu' 同键互证）＝
//!   增补二十四③「(0,0,1,1) 实参」正名＝实参未消费＝Ghidra cdecl 渲染形＝门序
//!   面事实不变＝WSIM-W26 R313 注。

use super::softfloat::{soft_add, soft_mul, soft_sqrt, soft_sub};

pub mod ctx;
pub mod place_search;

pub use ctx::{
    classify_radius_tier, collision_to_radius90, movetp_mapping, path_block_mask_field,
    placement_distance_predicate_b550, try_footprint_lookup, try_unit_placement_search,
    CPoPosResetState, LrPathContext, MoveTypeDispatchEntry, MoveTypeDispatchTable,
    MoveTypeSubScheduler, PlacementDeferredEntry, PlacementDeferredRing, RecalcThrottle,
    CLRPATH_CLUSTER_FLAG_OR, CLRPATH_RESET_A_INDEX_74, CLRPATH_RESET_B_INDEX_78,
    CLRPATH_RESET_CAP_48, CLRPATH_RESET_CAP_68, CLRPATH_RESET_FLAGS_88, CLRPATH_RESET_WORD_84_INIT,
    CLRPATH_RESET_WORD_84_LAZY, CPOPOS_SENTINEL, CPOPOS_SENTINEL_BITS, DEFAULT_THROTTLE_INTERVALS,
    FN_CLRPATH_RESET, FN_CPOPOS_RESET, FN_DISPATCH_GATE, FN_PATH_FINISH, FN_PLACE_PREDICATE,
    FN_PLACE_RING_SEARCH, FN_PLACE_UNIT_BRANCH, FN_RECALC_THROTTLE, FN_SET_SEARCH_CONTEXT,
    MOVE_TYPE_DISPATCH_COUNT, MOVE_TYPE_ENTRY_SIZE, PLACE_DEFERRED_ENTRY_SIZE, SUB_SCHEDULER_SIZE,
    VA_FOOTPRINT_REGISTRY, VA_MOVE_TYPE_DISPATCH_TABLE, VA_PLACE_RING_BASE, VA_PLACE_RING_COUNT,
    VA_RECALC_THROTTLE_TABLE,
};
pub use place_search::{deferred_ring_search, nonunit_search, ring_search, slot_cat, RingRect};

// ── 子模块注记：C25 格对象、C26 A* 内核与 C24 航点输出各自成文件；VA 与常量锚留根 ──
mod astar;
mod grid;
mod waypoint;

pub use astar::*;
pub use grid::*;
pub use waypoint::*;

// ===== VA 与常量锚（C25 / C26） =====

/// 路径构建入口（直达判定→A\*→回退）。
pub const FN_ASTAR_BUILD: u32 = 0x6f0f_4860;
/// 搜索初始化／同格平凡可达判定。
pub const FN_ASTAR_INIT: u32 = 0x6f0f_74b0;
/// A\* 起始（`octile_h` 估值＋起节点入堆→尾跳主循环）。
pub const FN_ASTAR_START: u32 = 0x6f0f_7170;
/// A\* 主循环（预算 `[pf+0x68]`）。
pub const FN_ASTAR_LOOP: u32 = 0x6f0f_6c20;
/// 8 邻域扩展。
pub const FN_ASTAR_EXPAND: u32 = 0x6f0f_7ec0;
/// 8 邻域探测（`slot_cat == 0`）。
pub const FN_ASTAR_NEIGHBORS_0: u32 = 0x6f0f_7ff0;
/// 单邻松弛。
pub const FN_ASTAR_RELAX: u32 = 0x6f0f_6cc0;
/// 开表入堆（`f = g + h`）。
pub const FN_ASTAR_PUSH_OPEN: u32 = 0x6f0f_4390;
/// 格→节点号缓存分配（搜索序号 `[pf+0x20]`）。
pub const FN_ASTAR_CELL_NODE: u32 = 0x6f0f_4250;
/// 路径压入（沿父链写格心 `+0.5` 并替换起终点）。
pub const FN_ASTAR_EMIT_PATH: u32 = 0x6f0f_4520;
/// 单格通行测试（高字节掩码→低 24 位覆盖链）。
pub const FN_CELL_PASSABLE: u32 = 0x6f0f_5100;
/// 环 8 邻位采样。
pub const FN_RING8_SAMPLE: u32 = 0x6f0f_5460;

/// 路径器默认网格尺寸（`[grid+0x3c] = 768`、`[grid+0x40] = 384`）。
pub const DEFAULT_GRID_WIDTH: u32 = 768;
pub const DEFAULT_GRID_HEIGHT: u32 = 384;

/// 空可走格值（高字节 0、低 24 位覆盖链空哨兵 `0xffffff`）。
pub const CELL_EMPTY_WALKABLE: u32 = 0x00ff_ffff;
/// 覆盖链空表头／表尾哨兵（24 位全 1）。
pub const CELL_OVERLAY_EMPTY: u32 = 0x00ff_ffff;
/// 格值高字节标签掩码。
pub const CELL_TAG_MASK: u32 = 0xff00_0000;
/// 覆盖项高字节标签：对象登记（`0x01`）。
pub const CELL_TAG_OBJECT: u32 = 0x0100_0000;
/// 覆盖项高字节标签：搜索缓存项（`0x02`）。
pub const CELL_TAG_SEARCH_CACHE: u32 = 0x0200_0000;

/// 正交边权 `0x0f = 15`。
pub const COST_ORTHO: u32 = 15;
/// 对角边权 `0x15 = 21`。
pub const COST_DIAG: u32 = 21;
/// 缺省搜索预算（`word[C+0x84] & 0xffff = 0x02bc = 700`）。
pub const DEFAULT_SEARCH_BUDGET: u32 = 0x02bc;
/// 单次搜索节点池上限（`FUN_6f0f4250`: `cmp edi, 0x8000`）。
pub const MAX_ASTAR_NODES: usize = 0x8000;

/// 无节点／父指针空哨兵（`-1`）。
pub const NODE_NONE: u32 = u32::MAX;
/// 节点状态：未访问（`0xffff_ffff`）。
pub const NODE_STATE_UNVISITED: u32 = u32::MAX;
/// 节点状态：在开表堆中（`0xffff_fffe`）。
pub const NODE_STATE_OPEN: u32 = 0xffff_fffe;
