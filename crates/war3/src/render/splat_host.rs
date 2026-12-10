//! 地形 splat 条带帧宿主两站与视域矩形五体链（E-0300 增补十六 SPLAT-HOST-EV §A–§C
//! ×增补十七 SPLAT-HEIGHT-EV §B-3/§D ×增补十八 §B/§C ×E0300-ERRATA 五处裁定消费；
//! 世界渲染线纯消费写码窗 2026-12-10 台账 w44 第 57 轮；零新 REA job、零 War3.exe）。
//!
//! # 证据契约
//!
//! ①定位：`FUN_6f368480`（`CWorldFrameWar3::Update`，vt 槽 11）恰 2 处
//!   `call FUN_6f770670` 的地形域消费面——站 1 `0x6f368837`（门 `[wf+0x38c]≠0`
//!   `0x6f3687f8`，dt=`0x40a00000`=5.0f 字面量 `0x6f36882a`）＋站 2 `0x6f368892`
//!   （无条件，dt=`movss xmm0,[esi+0x238]` `0x6f368878`）；每站前视域重装
//!   `FUN_6f76ef80(&X,8)`（`0x6f36881e` 门控／`0x6f368859` 无条件）。`FUN_6f770670`
//!   八步体（增补十六 A1：`6f771060→6f714d10→6f770fe0→vt+0x20→6f766ad0→6f7668e0→
//!   6f766c80→6f771060→6f742860→6f766820`，dt 三站重读 `0x6f770673/697/6fa`）的
//!   地形域步＝步 1 地形更新 `FUN_6f714d10`（走查器前置 `FUN_6f721cd0`@
//!   `0x6f714d6d`＋走查器 `FUN_6f7414b0`@`0x6f714d7b`，视域实参 `[ebx+0x838]`）
//!   与步 6 贴花推进 `FUN_6f742860`（惰建 `FUN_6f7276d0` 入 `[terrain+0xb0]`→
//!   `FUN_6f7426d0`）。其余步（6f771060/6f770fe0/vt+0x20/6f766ad0/6f7668e0/
//!   6f766c80/6f766820）属他域（E-0313 FXENV `advance_frame` 面）＝journal-only。
//! ②证据锚：`docs/evidence/e0300.md` 增补十六/十七/十八＋勘误裁定节；
//!   摘要 `evidence/summaries/e0300-splat-host-ev-static.txt`（67/67，LF 归一
//!   sha256 `b1b8ca3e…1a86`）、`e0300-splat-height-ev.txt`（38/38，`a47a0bc7…2d48`）、
//!   `e0300-splat-height-ev2.txt`（52/52，`63f90680…1808`）。
//! ③机械/语义转录：
//!   - **通道域**：`[wf+0x238]`＝IdleTick 累加（`FUN_6f361830` addss，E-0231 事实G；
//!     摘要 D5 字节钉），帧尾清零 `0x6f368a51`（主支内——支谓词未转录，本建模面
//!     即主路径）；`[wf+0x23c]`＝精灵时钟域（帧头 `0x6f3684af` 取出 `0x6f3684ce`
//!     清零→累入 `[+0x390]`）**分治钉：不进叠层推进**（D13/A6）；`[wf+0x328]`＝
//!     CReplayPanel 值；`[wf+0x330]`＝ctor 置 1（`0x6f35f291`）⇒ `FUN_6f368e90`
//!     每帧必调（增补十八 §C）；`[wf+0x38c]`＝定步门：ctor 清 0（`0x6f35f35d`）、
//!     置位唯一活来源＝乙 `FUN_6f3a7300`@`0x6f3a737e`（CReplayPanel 虚表第 3 槽
//!     `.?AVCReplayPanel@@`，恰 2 站 `0x6f3a06f4/0x6f3a73e7`；甲 `FUN_6f392270`
//!     全镜像零引用不得当来源——勘误 D12/增补十八 §E）、门开即无条件清 `0x6f369123`
//!     （勘误：`0x6f369044..0x6f3690f3` 24 条全局部 mov——增补十八 §C）。
//!   - **视域五体链**（摘要 B1–B7）：`FUN_6f76ef80`(35)→`FUN_6f6ee550`(93：18 个
//!     `comiss`+`seta` 位标志)→`FUN_6f6eed60`(60：±inf 初值 `0x6f951e30`/`0x6f98e014`，
//!     逐点 min/max，退出前各轴 −256/+256 外扩 `0x6fb6a520/524`)→`FUN_6f7417c0`(29：
//!     `mov ecx,0x40`＋`rep movsd` 到 `[ebx+0x838]`＝0x100B 区)→`FUN_6f721b70`(104：
//!     `[+0x100]` 计数 × `[+0x104]` 数组步长 0x94；AABB 命中→`and byte [esi+0x4e],
//!     0xfe`@`0x6f721bf4` 清 bit0＋`[+0x940]−[+0x50]>0xc8` 时限检查；视锥命中→
//!     `or byte [esi+0x4e],1`@`0x6f721c4c` 置 bit0＋压入 `[+0x10c]` 结构〔计数
//!     `[+0x110]`、数据 `[+0x114]`〕；`[+0x940]` 逐块自增）。视域实参单源＝
//!     `lea eax,[ebx+0x838]`（`0x6f714d74`，B7）。
//!   - **槽池**（摘要 C1–C8）：ctor `FUN_6f70c2c0` 四连贯零 `[+0x2c4/+0x2c8/
//!     +0x2cc/+0x2d0]`＋同 ctor 建视域区（`0x6f70c4b8`）；建站 `FUN_6f713250`
//!     8 调用站、释站 `FUN_6f736750` 8 调用站（含 dtor `0x6f721570`）；逐帧借用
//!     `FUN_6f7414b0`＝[`crate::render::terrain_cliff_fallback::walk::refresh`]。
//!   - **形变容器**（增补十七 §B-3；正名＝`CTerrainDeformation`，E0300-ERRATA §5）：
//!     惰建 `FUN_6f725ca0`（`[esp+8]==0` 直返既有；已存在直返；否则 `new(0x120)`→
//!     ctor→`[terrain+0x790]`；8 调用站）；ctor `FUN_6f70c9b0` 全清 0 唯
//!     `[+0x18]`=host 回指；注册表 `[+0x20..0x2c]` 条目 8B `{key,fnptr}`、注册 API
//!     `FUN_6f736200`（查重 `FUN_6f722aa0` 返 −1 才追加）；唯一注册面 `FUN_6f76da70`
//!     四键 `tarc/ppir/vwvm/dnar`→`0x6f7707d0/0x6f770dd0/0x6f770920/0x6f770c20`；
//!     清理 `FUN_6f721020`@`0x6f72108f`（随 CTerrain 生死不跨图）。
//!   - **角高**（增补十七 §A/§B-1）：`FUN_6f727a80(rec,7)` 三路——bit0
//!     `(byte10&0xf)×128.0+DAT_6fbede6c`（唯一适用值 −256.0：CRT thunk
//!     `FUN_6f017bb0`＝128.0×−2.0，写站唯一 `0x6f017bc0`；缺席语义＝整项属
//!     mask&1 路）、bit1 角型加成（第三参 0 站）、bit2 形变容器（门
//!     `[+0x790]≠0 ∧ [+0x1c]>0`；产品**只按空集形态**——B5 前三态
//!     NULL/`[+0x1c]=0`/计数 0 恒 0.0，非空域沿留显式违例不静默零）。
//! ④显式未决/UNPROVEN：
//!   - 帧尾 `[wf+0x238]` 清零的「主支」谓词未转录（A7 字节钉在场）；本建模面
//!     以 `update` 尾站承载并登记。
//!   - `FUN_6f721b70` 体级未逐：AABB/视锥两支的先后消费关系按调用序承载
//!     （6f6efef0→6f6eff30）；`[block+0x50]` 写站未转录＝显式维护；
//!     `[+0x940]` 计数按「逐块自增」语义建模（host 级单调计数），其与
//!     `[+0x50]` 的比较为谓词面（消费支未转录）。
//!   - `FUN_6f6ee550` 的矩阵/拆面体（`FUN_6f0e3a10`/`FUN_6f0d2830`）与 18 个
//!     位标志双字未逐＝视锥谓词保持显式输入（`walk::WalkInputs::frustum` 既有
//!     口径）；`FUN_6f6eed60` 逐点输入＝显式视锥角点（无相机＝不调，增补十六
//!     §4 验收表）。
//!   - 槽池建/释站的 8+8 调用站＝锚登记（产品池经由
//!     [`FallbackRegistry`] 既有面；建/释站逐指令形态沿留）。
//!   - 形变容器条目生产方（`FUN_6f712c50` 族）静态未定＝基线图入口处容器为空
//!     （增补十七 §F①）；`[terrain+0x78c]` 与 `[terrain+0x790]` 两容器分立不混用。
//!   - 通道域与 E-0313 [`crate::world_entry::frame_host_gate`] 门域为同一引擎槽
//!     `[wf+0x38c]` 的分立投影（同槽双承载先例＝`[wf+0x390]`，FHDRV-EV6 §D）；
//!     运行期接线（drive 臂内消费）沿留 runtime 窗。

use crate::render::frame_splat::SplatFrame;
use crate::render::splat_draw::SplatColorInputs;
use crate::render::splat_pass::SplatGpuInputs;
use crate::render::terrain_cliff_fallback::walk::{SplatView, BLOCK_RECORD_STRIDE};
use crate::render::terrain_cliff_fallback::FallbackRegistry;
use crate::render::terrain_cliff_shadow::visible_gate;
use crate::render::ubersplat_mgr::CTerrainUberSplats;

// ── 帧宿主两站锚（增补十六 §A／摘要 A2–A9、D1–D14） ──

/// `FUN_6f368480`（`CWorldFrameWar3::Update`，vt 槽 11；实例 `DAT_6fbe6350`）。
pub const FN_WORLD_FRAME_UPDATE: u32 = 0x6f36_8480;
/// 站 1 call 站（门控定步支）。
pub const STATION1_CALL: u32 = 0x6f36_8837;
/// 站 2 call 站（无条件 IdleTick 支）。
pub const STATION2_CALL: u32 = 0x6f36_8892;
/// 站 1 门读 `cmp dword ptr [esi+0x38c],0`（字节 `83be8c03000000`）。
pub const STATION1_GATE_CMP: u32 = 0x6f36_87f8;
/// 站 1 dt 写 `mov dword ptr [esp],0x40a00000`（5.0f 字面量非变量）。
pub const STATION1_DT_WRITE: u32 = 0x6f36_882a;
/// 5.0f 位型（摘要 D2 `lit=0x40a00000`）。
pub const DT_WORLD_BITS: u32 = 0x40a0_0000;
/// 5.0f（`DT_WORLD_BITS` 位型值）。
pub const DT_WORLD_STEP: f32 = 5.0;
/// 站 2 dt 读 `movss xmm0,[esi+0x238]`（字节 `f30f108638020000`）。
pub const STATION2_DT_READ: u32 = 0x6f36_8878;
/// 站 1 前视域重装（门控）`call FUN_6f76ef80`。
pub const STATION1_VIEWPORT_CALL: u32 = 0x6f36_881e;
/// 站 2 前视域重装（无条件）。
pub const STATION2_VIEWPORT_CALL: u32 = 0x6f36_8859;
/// 汇合点站 `call FUN_6f76d920`（未转录体 journal-only）。
pub const CONFLUENCE_CALL: u32 = 0x6f36_883c;
/// 门清面调用站 `call FUN_6f368e90`（前置 `[wf+0x330]≠0`）。
pub const GATE_CLEAR_FACE_CALL: u32 = 0x6f36_884c;
/// 门清体内无条件清零站（勘误：门开支内无条件）。
pub const GATE_CLEAR_SITE: u32 = 0x6f36_9123;
/// 站 2 前环境调用 `call FUN_6f184f00`（未转录 journal-only）。
pub const PRE_STATION2_CALL: u32 = 0x6f36_8873;
/// 帧尾 `[esi+0x238]=0` 清零站（主支内；支谓词未转录）。
pub const FRAME_TAIL_CLEAR_238: u32 = 0x6f36_8a51;
/// 帧头 `[esi+0x23c]` 取出站（分治钉）。
pub const SPRITE_DT_READ_23C: u32 = 0x6f36_84af;
/// 帧头 `[esi+0x23c]=0` 清零站（分治钉）。
pub const SPRITE_CLEAR_23C: u32 = 0x6f36_84ce;
/// `FUN_6f770670`（八步体；dt 三站重读 `0x6f770673/697/6fa`）。
pub const FN_STEP_BODY: u32 = 0x6f77_0670;
/// 八步体调用序（摘要 A1；`vt+0x20` 槽为间接站）。
pub const STEP_BODY_CALLS: [&str; 10] = [
    "0x6f771060",
    "0x6f714d10",
    "0x6f770fe0",
    "vt+0x20",
    "0x6f766ad0",
    "0x6f7668e0",
    "0x6f766c80",
    "0x6f771060",
    "0x6f742860",
    "0x6f766820",
];
/// 步 1 地形更新体 `FUN_6f714d10`。
pub const STEP1_TERRAIN_UPDATE: u32 = 0x6f71_4d10;
/// 步 1 走查器前置调用站（`FUN_6f721cd0`）。
pub const STEP1_WALKER_PREFIX: u32 = 0x6f71_4d6d;
/// 步 1 走查器调用站（`FUN_6f7414b0`，视域实参 `[ebx+0x838]`）。
pub const STEP1_WALKER_CALL: u32 = 0x6f71_4d7b;
/// 步 6 贴花推进包装 `FUN_6f742860`（惰建→`FUN_6f7426d0`）。
pub const STEP6_DECAL_ADVANCE: u32 = 0x6f74_2860;
/// 步 6 惰建管理器 `FUN_6f7276d0`（入 `[terrain+0xb0]`）。
pub const FN_GET_OR_CREATE_MGR: u32 = 0x6f72_76d0;
/// `FUN_6f368e90`（门清面；`[wf+0x330]≠0` 每帧必调——增补十八 §C）。
pub const FN_GATE_CLEAR_FACE: u32 = 0x6f36_8e90;
/// `FUN_6f3a7300`（置位站乙：`[wf+0x328]=值; [wf+0x38c]=1; call FUN_6f3618f0`）。
pub const FN_REPLAY_SET: u32 = 0x6f3a_7300;
/// 置位站乙写站。
pub const REPLAY_SET_SITE: u32 = 0x6f3a_737e;
/// 置位站乙恰 2 调用站（CReplayPanel 分派体与同族）。
pub const REPLAY_SET_CALLERS: [u32; 2] = [0x6f3a_06f4, 0x6f3a_73e7];
/// 置位站甲写站 `FUN_6f392270`（全镜像零引用＝不得当来源，勘误 D12）。
pub const GATE_SETTER_A_UNREACHABLE: u32 = 0x6f39_227c;

// ── 通道偏移（`CWorldFrameWar3` 域） ──

/// `[wf+0x238]` IdleTick dt 通道（站 2 输入）。
pub const WF_IDLE_DT: u32 = 0x238;
/// `[wf+0x23c]` 精灵时钟 dt（分治钉——不进叠层）。
pub const WF_SPRITE_DT: u32 = 0x23c;
/// `[wf+0x390]` AsyncIdle 累计钟（精灵域落点）。
pub const WF_SPRITE_CLOCK: u32 = 0x390;
/// `[wf+0x328]` CReplayPanel 值槽。
pub const WF_REPLAY_SLOT: u32 = 0x328;
/// `[wf+0x330]` UI 在场旗（ctor 置 1 ⇒ 门清面每帧必调）。
pub const WF_UI_PRESENT: u32 = 0x330;
/// `[wf+0x38c]` 定步门。
pub const WF_FIXED_GATE: u32 = 0x38c;
/// ctor 门初值（`FUN_6f35efb0@0x6f35f35d` 清 0）。
pub const GATE_CTOR: u32 = 0;
/// ctor `[wf+0x330]` 初值（`0x6f35f291` 置 1）。
pub const UI_PRESENT_CTOR: u32 = 1;

// ── 视域矩形五体链锚（摘要 B1–B7） ──

/// `FUN_6f76ef80`（视域装载体；双调用站 `0x6f36881e/0x6f368859`）。
pub const FN_VIEWPORT_REBUILD: u32 = 0x6f76_ef80;
/// `FUN_6f6ee550`（AABB 汇集；18 个 `comiss`+`seta` 位标志）。
pub const FN_BOUNDS_FILL: u32 = 0x6f6e_e550;
/// `FUN_6f6eed60`（±inf 初值逐点 min/max＋各轴 ±256 外扩）。
pub const FN_BOUNDS_MINMAX: u32 = 0x6f6e_ed60;
/// `FUN_6f7417c0`（`mov ecx,0x40`＋`rep movsd` 写 `[terrain+0x838]`）。
pub const FN_REGION_WRITE: u32 = 0x6f74_17c0;
/// `FUN_6f721b70`（逐帧块收集；唯一调用 `0x6f7417dd`）。
pub const FN_BLOCK_VIS_PASS: u32 = 0x6f72_1b70;
/// min 累加器初值站 `0x6f951e30`＝+inf（`vertex_fill` zmin 同源）。
pub const INF_PLUS_SITE: u32 = 0x6f95_1e30;
/// max 累加器初值站 `0x6f98e014`＝−inf。
pub const INF_MINUS_SITE: u32 = 0x6f98_e014;
/// min 外扩读站 `0x6fb6a520`＝−256.0。
pub const EXPAND_MINUS_SITE: u32 = 0x6fb6_a520;
/// max 外扩读站 `0x6fb6a524`＝+256.0。
pub const EXPAND_PLUS_SITE: u32 = 0x6fb6_a524;
/// 各轴外扩量（摘要 B3 `ext=(256.0,256.0)`）。
pub const BOUNDS_EXPAND: f32 = 256.0;
/// `[terrain+0x838]` 视域区偏移（0x100B＝0x40 双字）。
pub const REGION_OFFSET: u32 = 0x838;
/// 视域区双字数（`mov ecx,0x40`）。
pub const REGION_DWORDS: u32 = 0x40;
/// 块记录步长（`[terrain+0x104]` 数组；`walk::BLOCK_RECORD_STRIDE` 单源复用）。
pub const BLOCK_STRIDE: usize = BLOCK_RECORD_STRIDE;
/// 块可见字节偏移 `+0x4e`（bit0＝本帧视锥可见）。
pub const BLOCK_VIS_OFFSET: usize = 0x4e;
/// 末次处理戳偏移 `+0x50`（写站未转录＝显式维护）。
pub const BLOCK_STAMP_OFFSET: usize = 0x50;
/// 处理计数偏移 `[terrain+0x940]`（逐块自增）。
pub const BLOCK_COUNTER_OFFSET: u32 = 0x940;
/// 时限检查阈值 `0xc8`（`[+0x940]−[+0x50]>0xc8`）。
pub const BLOCK_STALE_THRESHOLD: u32 = 0xc8;
/// 可见表结构偏移 `[edi+0x10c]`（计数 `[+0x110]`、数据 `[+0x114]`）。
pub const BLOCK_VIS_LIST_OFFSET: u32 = 0x10c;
/// 块计数偏移 `[terrain+0x100]`。
pub const BLOCK_COUNT_OFFSET: u32 = 0x100;
/// 块数组偏移 `[terrain+0x104]`。
pub const BLOCK_ARRAY_OFFSET: u32 = 0x104;

// ── 槽池锚（摘要 C1–C8；产品池＝`FallbackRegistry` 既有面） ──

/// CTerrain ctor 槽池四连贯零域首站 `0x6f70c30a`（`[+0x2c4]`）。
pub const POOL_CAP_OFFSET: u32 = 0x2c4;
/// 槽池计数偏移 `[+0x2c8]`。
pub const POOL_COUNT_OFFSET: u32 = 0x2c8;
/// 槽池数组偏移 `[+0x2cc]`。
pub const POOL_ARRAY_OFFSET: u32 = 0x2cc;
/// 槽池末位偏移 `[+0x2d0]`。
pub const POOL_TAIL_OFFSET: u32 = 0x2d0;
/// 槽池 ctor `FUN_6f70c2c0`（同 ctor 建视域区 `0x6f70c4b8`）。
pub const FN_POOL_CTOR: u32 = 0x6f70_c2c0;
/// 建站 `FUN_6f713250`（8 调用站，摘要 C7）。
pub const FN_SLOT_CREATE: u32 = 0x6f71_3250;
/// 建站 8 调用站。
pub const SLOT_CREATE_CALLERS: [u32; 8] = [
    0x6f72_91d7,
    0x6f74_dab1,
    0x6f74_dbf5,
    0x6f74_df50,
    0x6f76_d445,
    0x6f76_d59f,
    0x6f76_d695,
    0x6f76_d714,
];
/// 释站 `FUN_6f736750`（8 调用站，摘要 C5）。
pub const FN_SLOT_RELEASE: u32 = 0x6f73_6750;
/// 释站 8 调用站（首站＝dtor `FUN_6f721540` 内）。
pub const SLOT_RELEASE_CALLERS: [u32; 8] = [
    0x6f72_1570,
    0x6f73_2bae,
    0x6f73_6361,
    0x6f73_ed13,
    0x6f74_dc4c,
    0x6f74_df80,
    0x6f75_ab79,
    0x6f76_eff8,
];

// ── 形变容器锚（增补十七 §B-3／正名 E0300-ERRATA §5） ──

/// `[terrain+0x790]` 形变管理器槽。
pub const DEFORM_CONTAINER_OFFSET: u32 = 0x790;
/// 惰建 `FUN_6f725ca0`（8 调用站）。
pub const FN_DEFORM_LAZY: u32 = 0x6f72_5ca0;
/// 惰建 8 调用站。
pub const DEFORM_LAZY_CALLERS: [u32; 8] = [
    0x6f72_f7d6,
    0x6f76_da7a,
    0x6f76_e92d,
    0x6f76_f209,
    0x6f76_fa9b,
    0x6f76_fb49,
    0x6f76_fb79,
    0x6f76_fb9d,
];
/// 容器 ctor `FUN_6f70c9b0`（全清 0 唯 `[+0x18]`=host 回指；18 条）。
pub const FN_DEFORM_CTOR: u32 = 0x6f70_c9b0;
/// `[container+0x18]` host 回指偏移。
pub const DEFORM_HOST_BACKREF_OFFSET: u32 = 0x18;
/// `[container+0x1c]` 门计数字偏移。
pub const DEFORM_GATE_FIELD_OFFSET: u32 = 0x1c;
/// 注册表容量偏移 `[+0x20]`。
pub const DEFORM_REG_CAP_OFFSET: u32 = 0x20;
/// 注册表计数偏移 `[+0x24]`。
pub const DEFORM_REG_COUNT_OFFSET: u32 = 0x24;
/// 注册表数据偏移 `[+0x28]`（条目 8B＝`{u32 key, fnptr}`）。
pub const DEFORM_REG_DATA_OFFSET: u32 = 0x28;
/// 注册表扩容步偏移 `[+0x2c]`。
pub const DEFORM_REG_STEP_OFFSET: u32 = 0x2c;
/// 注册 API `FUN_6f736200`（查重 `FUN_6f722aa0` 返 −1 才追加）。
pub const FN_DEFORM_REGISTER: u32 = 0x6f73_6200;
/// 唯一注册面 `FUN_6f76da70`（连注四键）。
pub const FN_DEFORM_REGISTER_FACE: u32 = 0x6f76_da70;
/// 四键（内存序；字面语义＝`crat/ripp/mvwv/rand` 大端读，E-0314 Q3）。
pub const DEFORM_KEYS: [u32; 4] = [0x6372_6174, 0x7269_7070, 0x6d76_7776, 0x7261_6e64];
/// 四键对应求值体。
pub const DEFORM_KEY_FNS: [u32; 4] = [0x6f77_07d0, 0x6f77_0dd0, 0x6f77_0920, 0x6f77_0c20];
/// 清理面 `FUN_6f721020`（`[terrain+0x790]` 非空⇒析构＋free＋置 0）。
pub const FN_DEFORM_TEARDOWN_FACE: u32 = 0x6f72_1020;
/// 清理面 `[terrain+0x790]` 释放站。
pub const DEFORM_TEARDOWN_SITE: u32 = 0x6f72_108f;

/// 帧宿主站序事件（地址钉＝[`SplatHostEvent`] 各变体注）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplatHostEvent {
    /// 站 1 门读为 0（`0x6f3687f8`→`0x6f368814 je`）：视域重装＋站 1 整段跳过。
    Station1GateClosed,
    /// 站 1 前视域重装（`0x6f36881e`；门控在场才发）。
    Station1ViewportRebuild,
    /// 站 1 推进（`0x6f368837`；dt 位型随行＝`0x40a00000`）。
    Station1Advanced { dt_bits: u32 },
    /// 汇合点站（`0x6f36883c` `FUN_6f76d920` 未转录体）。
    ConfluenceStation,
    /// 门清面（`0x6f36884c` `FUN_6f368e90`）：`cleared`=门开被无条件清
    /// （`0x6f369123`）；`enumerated`=空间枚举器 `FUN_6f02f3f0` 调用形状
    /// （增补十八 §C；返回值无人读）。
    GateClearFace { cleared: bool, enumerated: bool },
    /// 站 2 前视域重装（`0x6f368859`；无条件站——相机缺席＝不调登记）。
    Station2ViewportRebuild,
    /// 站 2 前环境调用（`0x6f368873` `FUN_6f184f00` 未转录体）。
    PreStation2Call,
    /// 站 2 推进（`0x6f368892`；dt 位型＝`[wf+0x238]` 读数）。
    Station2Advanced { dt_bits: u32 },
    /// 帧尾 `[wf+0x238]=0`（`0x6f368a51`；主支内建模）。
    FrameTailIdleClear,
    /// 视域重装站缺席：无相机＝不调（增补十六 §4 验收表缺席条件）。
    ViewportRebuildSkippedNoCamera,
    /// 地形更新步缺席：无视域区/网格＝走查器不调（`FUN_6f7414b0` 实参
    /// `[terrain+0x838]` 未装载）。
    WalkerSkippedNoRegion,
}

/// 帧宿主通道域（`[wf+0x238]/[wf+0x23c]/[wf+0x390]/[wf+0x328]/[wf+0x330]/[wf+0x38c]`）。
///
/// 与 E-0313 [`crate::world_entry::frame_host_gate::FrameHostGateState`] 为同一
/// `[wf+0x38c]`/`[wf+0x390]` 槽的分立投影（同槽双承载先例＝FHDRV-EV6 §D）；
/// 本面只承载叠层条带消费域。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplatHostChannels {
    /// `[wf+0x238]` IdleTick 累加（`FUN_6f361830` addss 形）。
    pub idle_dt_238: f32,
    /// `[wf+0x23c]` 精灵帧 dt（帧头取出清零后累入 `[wf+0x390]`）。
    pub sprite_dt_23c: f32,
    /// `[wf+0x390]` 精灵累计钟（分治钉落点；不进叠层）。
    pub sprite_clock_390: f32,
    /// `[wf+0x328]` CReplayPanel 值。
    pub replay_slot_328: u32,
    /// `[wf+0x330]` UI 在场旗。
    pub ui_present_330: u32,
    /// `[wf+0x38c]` 定步门。
    pub fixed_gate_38c: u32,
}

impl SplatHostChannels {
    /// wf 装配初态（`FUN_6f35efb0`：`+0x38c=0`、`+0x330=1`，余 0）。
    #[must_use]
    pub const fn new() -> Self {
        Self {
            idle_dt_238: 0.0,
            sprite_dt_23c: 0.0,
            sprite_clock_390: 0.0,
            replay_slot_328: 0,
            ui_present_330: UI_PRESENT_CTOR,
            fixed_gate_38c: GATE_CTOR,
        }
    }

    /// `FUN_6f361830`（IdleTick 下游累加；摘要 D5 `addss` 字节钉）。
    pub fn idle_tick(&mut self, seconds: f32) {
        self.idle_dt_238 += seconds;
    }

    /// 帧头精灵通道（`0x6f3684af` 取出→`0x6f3684ce` 清零→累入 `[+0x390]`；
    /// 分治钉：本通道**不进**叠层推进，仅承载分离面）。
    pub fn frame_head_sprite_pass(&mut self) -> f32 {
        let dt = self.sprite_dt_23c;
        self.sprite_dt_23c = 0.0;
        self.sprite_clock_390 += dt;
        dt
    }

    /// `FUN_6f3a7300`（置位站乙：`[wf+0x328]=值`＋`[wf+0x38c]=1`；CReplayPanel）。
    pub fn replay_panel_set(&mut self, value: u32) {
        self.replay_slot_328 = value;
        self.fixed_gate_38c = 1;
    }
}

impl Default for SplatHostChannels {
    fn default() -> Self {
        Self::new()
    }
}

/// 视域矩形区（`[terrain+0x838]` 读面）。
///
/// 区体＝0x40 双字（`FUN_6f7417c0` `rep movsd`）；走查器只读前四值
/// `{+0 x0,y0; +0xc x1,y1}`（`walk::SplatView` 既有读面），其余双字为
/// `FUN_6f6ee550` 18 位标志等未转录体＝不承载（不造零值充数）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportRegion {
    /// 视域四值（`walk::SplatView` 同构）。
    pub view: SplatView,
}

/// `FUN_6f6eed60` 本体：±inf 初值逐点 min/max，退出前各轴 −256/+256 外扩
/// （摘要 B3；min 初值站 `0x6f951e30`=+inf、max 初值站 `0x6f98e014`=−inf、
/// 外扩读站 `0x6fb6a520/524`）。输入＝显式视锥角点投影（矩阵/拆面体未逐＝
/// 生产方沿留，增补十六 §4 验收表「无相机＝不调」）。
#[must_use]
pub fn viewport_bounds(points: &[[f32; 2]]) -> SplatView {
    let mut min = [f32::INFINITY; 2];
    let mut max = [f32::NEG_INFINITY; 2];
    for p in points {
        min[0] = min[0].min(p[0]);
        min[1] = min[1].min(p[1]);
        max[0] = max[0].max(p[0]);
        max[1] = max[1].max(p[1]);
    }
    SplatView {
        x0: min[0] - BOUNDS_EXPAND,
        y0: min[1] - BOUNDS_EXPAND,
        x1: max[0] + BOUNDS_EXPAND,
        y1: max[1] + BOUNDS_EXPAND,
    }
}

/// 块可见面（`FUN_6f721b70` 语义承载；`[terrain+0x100]` 计数 × `[+0x104]`
/// 数组步长 0x94）。
///
/// 体级未逐面按调用序承载（摘要 B5）：每 pass 逐块——AABB 命中→清 bit0
/// （`0x6f721bf4`）＋陈旧谓词 `[+0x940]−[+0x50]>0xc8`；视锥命中→置 bit0
/// （`0x6f721c4c`）＋压可见表 `[+0x10c]`；`[+0x940]` 逐块自增。
/// `[block+0x50]` 写站未转录＝[`Self::stamp`] 显式维护。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockVisibility {
    /// 逐块可见字节（`[block+0x4e]`；bit0＝本帧视锥可见）。
    pub vis: Vec<u8>,
    /// 逐块末次处理戳（`[block+0x50]`；显式维护——写站沿留）。
    pub stamp: Vec<u32>,
    /// `[terrain+0x940]` 处理计数（逐块自增）。
    pub counter: u32,
    /// 本帧视锥可见块表（`[edi+0x10c]` 结构的块号序；计数即 `len`）。
    pub visible_list: Vec<u32>,
}

impl BlockVisibility {
    /// 按 `[terrain+0x100]×[+0x104]` 建零态块表（bit0=0 不可见）。
    #[must_use]
    pub fn new(block_cols: u32, block_rows: u32) -> Self {
        let n = (block_cols as usize) * (block_rows as usize);
        Self {
            vis: vec![0; n],
            stamp: vec![0; n],
            counter: 0,
            visible_list: Vec::new(),
        }
    }

    /// 单 pass（`FUN_6f721b70` 调用序：逐块 AABB→视锥）。`block_bounds`＝块号
    /// →`(x0,y0,x1,y1)`；`frustum`＝块号→六面视锥判定（真体未逐面＝显式输入）。
    pub fn run_pass(
        &mut self,
        view: &SplatView,
        block_bounds: &dyn Fn(u32) -> (f32, f32, f32, f32),
        frustum: &dyn Fn(u32) -> bool,
    ) {
        self.visible_list.clear();
        for i in 0..self.vis.len() {
            let block = i as u32;
            // AABB 命中→清 bit0（0x6f721bf4）＋时限检查谓词。
            let (bx0, by0, bx1, by1) = block_bounds(block);
            let aabb_hit = bx0 <= view.x1 && bx1 >= view.x0 && by0 <= view.y1 && by1 >= view.y0;
            if aabb_hit {
                self.vis[i] &= 0xfe;
                let _ = self.stale(block); // 谓词面（消费支未转录＝不落行为）
            }
            // 视锥命中→置 bit0（0x6f721c4c）＋压入 `[+0x10c]` 结构。
            if frustum(block) {
                self.vis[i] |= 1;
                self.visible_list.push(block);
            }
            // `[+0x940]` 逐块自增。
            self.counter = self.counter.wrapping_add(1);
        }
    }

    /// 块可见门（`walk::WalkInputs::block_visible` 消费面；`+0x4e` bit0）。
    #[must_use]
    pub fn is_visible(&self, block: u32) -> bool {
        self.vis.get(block as usize).is_some_and(|v| v & 1 != 0)
    }

    /// 陈旧谓词（`[+0x940]−[+0x50]>0xc8`；消费支未转录＝谓词面）。
    #[must_use]
    pub fn stale(&self, block: u32) -> bool {
        let Some(s) = self.stamp.get(block as usize) else {
            return false;
        };
        self.counter.wrapping_sub(*s) > BLOCK_STALE_THRESHOLD
    }
}

/// 地形形变管理器容器面（`[terrain+0x790]`；正名＝`CTerrainDeformation`，
/// E0300-ERRATA §5——增补十七「层容器」旧名不采）。
///
/// 三面（增补十七 §B-3）：惰建 [`Self::lazy_create`]／ctor 全清 0 唯
/// `[+0x18]`=host 回指／清理 [`Self::teardown`]；注册表四键见
/// [`DEFORM_KEYS`]。条目生产方（`FUN_6f712c50` 族）静态未定＝`field_1c`
/// 显式维护（基线图入口处容器为空，增补十七 §F①）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeformationContainer {
    host_attached: bool,
    /// `[container+0x1c]` 门计数（ctor 清 0；生产方沿留＝显式维护）。
    pub field_1c: u32,
    /// 注册表条目（`[+0x28]` 数组；条目 8B＝`{key, fnptr}`）。
    pub registry: Vec<(u32, u32)>,
}

impl DeformationContainer {
    /// ctor `FUN_6f70c9b0`：全清 0，唯 `[+0x18]`=host 回指。
    #[must_use]
    pub fn new() -> Self {
        Self {
            host_attached: true,
            field_1c: 0,
            registry: Vec::new(),
        }
    }

    /// 惰建 `FUN_6f725ca0(this, on)`：`on==0` ⇒ 直返既有（`false`=未建）；
    /// 已存在 ⇒ 直返（`true`）；否则建入 `slot`（分配失败面＝引擎写 0 返 0，
    /// 产品无分配器域＝不建模）。
    pub fn lazy_create(slot: &mut Option<Self>, on: bool) -> bool {
        if !on {
            return false;
        }
        if slot.is_some() {
            return true;
        }
        *slot = Some(Self::new());
        true
    }

    /// 注册 `FUN_6f736200`：查重（`FUN_6f722aa0` 返 −1 才追加）。
    /// 返回是否新追加（重复键＝`false` 不覆盖）。
    pub fn register(&mut self, key: u32, fn_va: u32) -> bool {
        if self.registry.iter().any(|&(k, _)| k == key) {
            return false;
        }
        self.registry.push((key, fn_va));
        true
    }

    /// 唯一注册面 `FUN_6f76da70`：连注四键（[`DEFORM_KEYS`]×[`DEFORM_KEY_FNS`]）。
    pub fn register_default_four(&mut self) {
        for (key, fn_va) in DEFORM_KEYS.iter().zip(DEFORM_KEY_FNS.iter()) {
            self.register(*key, *fn_va);
        }
    }

    /// bit2 门读数（增补十七 §B-1：容器非空且 `[+0x1c]>0` 才进采样链；
    /// §E 限制 3：必须读 `+0x1c`，不能只看指针非空）。
    #[must_use]
    pub fn gate_open(&self) -> bool {
        self.field_1c > 0
    }

    /// 清理面 `FUN_6f721020@0x6f72108f`：置空（随 CTerrain 生死，不跨图）。
    pub fn teardown(slot: &mut Option<Self>) {
        *slot = None;
    }
}

impl Default for DeformationContainer {
    fn default() -> Self {
        Self::new()
    }
}

/// 走查器逐帧显式输入（`walk::WalkInputs` 同域；region 在场才被消费）。
pub struct StripWalkerFace<'a> {
    /// 地形网格（`vertex_fill::TerrainGrid`；w3e 装载桥产物）。
    pub grid: &'a crate::render::terrain_cliff_fallback::vertex_fill::TerrainGrid,
    /// 水层档位（`[terrain+0x30c]≠0 ⇒ Some([[+0x310]+0x108])`；缺席=None）。
    pub water_level: Option<f32>,
    /// 逐顶点色输入（bit10 尾调；`walk::WalkInputs::color` 同域）。
    pub color: crate::render::terrain_cliff_fallback::vertex_color::ColorInputs<'a>,
    /// 视锥谓词（`FUN_6f6eff30` 真体未逐面＝显式输入）。
    pub frustum: &'a dyn Fn(&SplatView) -> bool,
}

/// 地形 splat 条带宿主（`FUN_6f368480` 两站的地形域消费面＋视域/槽池/形变容器域）。
///
/// 产品承载域：`pool`＝0xa0 槽池（[`FallbackRegistry`] 既有面）；`uber`＝
/// `[terrain+0xb0]` 惰建管理器；`region`＝`[terrain+0x838]`；`blocks`＝块可见面；
/// `deformation`＝`[terrain+0x790]`（基线缺席）。帧宿主其余域（精灵带/批同步/
/// 环境推进）归 E-0313 [`crate::world_entry`] 面，不在本条带。
pub struct TerrainSplatStrip {
    /// 帧宿主通道域。
    pub channels: SplatHostChannels,
    pool: FallbackRegistry,
    /// `[terrain+0xb0]`（`FUN_6f742860` 惰建）。
    uber: Option<CTerrainUberSplats>,
    /// `[ctx+0x970]` 旗域（ctor `0x7d91`；运行期 setter 未接线＝声明域）。
    pub ctx_flags: u32,
    /// `[terrain+0x838]` 视域区（视域重装站产物；无相机＝缺席）。
    pub region: Option<ViewportRegion>,
    /// 块可见面。
    pub blocks: BlockVisibility,
    /// `[terrain+0x790]`（基线缺席＝bit2 空集形态）。
    pub deformation: Option<DeformationContainer>,
    journal: Vec<SplatHostEvent>,
}

impl TerrainSplatStrip {
    /// 装配（ctor 域：通道初态＋槽池零态＋`[ctx+0x970]`=ctor `0x7d91`
    /// ＝[`crate::render::terrain_blight_conv::TERRAIN_CTX_DEFAULT_FLAGS`]）。
    #[must_use]
    pub fn new(block_cols: u32, block_rows: u32) -> Self {
        Self {
            channels: SplatHostChannels::new(),
            pool: FallbackRegistry::new(),
            uber: None,
            ctx_flags: crate::render::terrain_blight_conv::TERRAIN_CTX_DEFAULT_FLAGS,
            region: None,
            blocks: BlockVisibility::new(block_cols, block_rows),
            deformation: None,
            journal: Vec::new(),
        }
    }

    /// 0xa0 槽池只读面（帧带发射消费）。
    #[must_use]
    pub fn pool(&self) -> &FallbackRegistry {
        &self.pool
    }

    /// 0xa0 槽池可变面（建/释站＝引擎 `FUN_6f713250`/`FUN_6f736750` 的调用方域）。
    pub fn pool_mut(&mut self) -> &mut FallbackRegistry {
        &mut self.pool
    }

    /// `[terrain+0xb0]` 管理器只读面（惰建前＝`None`）。
    #[must_use]
    pub fn uber(&self) -> Option<&CTerrainUberSplats> {
        self.uber.as_ref()
    }

    /// 本帧站序 journal。
    #[must_use]
    pub fn journal(&self) -> &[SplatHostEvent] {
        &self.journal
    }

    /// `FUN_6f76ef80` 视域重装站（显式视锥角点输入→`FUN_6f6eed60` 边界→
    /// `FUN_6f7417c0` 区写）。区块拷贝站（0x40 双字）为引擎存储域＝journal
    /// 承载，产品只持 `SplatView` 读面。
    pub fn viewport_rebuild(&mut self, corner_points: &[[f32; 2]]) -> ViewportRegion {
        let region = ViewportRegion {
            view: viewport_bounds(corner_points),
        };
        self.region = Some(region);
        region
    }

    /// `FUN_6f368480` 两站体（增补十六 §A 站序；增补十七 §D 门合同）。
    ///
    /// - `walker`＝步 1 地形更新显式输入（`None`＝缺席或无视域区→走查器站
    ///   跳过登记 [`SplatHostEvent::WalkerSkippedNoRegion`]）；
    /// - `camera_points`＝视域重装输入（`None`＝无相机＝不调，增补十六 §4）。
    ///
    /// 站序：门读→[视域→站 1 dt=5.0f]→汇合点→门清面（`[wf+0x330]≠0`）→
    /// 视域→站 2 dt=`[wf+0x238]`→帧尾清零。步 6 贴花推进＝`FUN_6f742860`
    /// （惰建 [`CTerrainUberSplats`]→`advance`）随站 1/2 各执行一次。
    pub fn update(
        &mut self,
        walker: Option<&StripWalkerFace>,
        camera_points: Option<&[[f32; 2]]>,
    ) -> &[SplatHostEvent] {
        self.journal.clear();
        // 站 1（0x6f3687f8 门读 → 0x6f368814 je）。
        if self.channels.fixed_gate_38c == 0 {
            self.journal.push(SplatHostEvent::Station1GateClosed);
        } else {
            match camera_points {
                Some(points) => {
                    self.viewport_rebuild(points);
                    self.journal.push(SplatHostEvent::Station1ViewportRebuild);
                }
                None => self
                    .journal
                    .push(SplatHostEvent::ViewportRebuildSkippedNoCamera),
            }
            self.step_body(walker, DT_WORLD_BITS);
            self.journal.push(SplatHostEvent::Station1Advanced {
                dt_bits: DT_WORLD_BITS,
            });
        }
        // 汇合点（0x6f36883c；门开/门关都走）。
        self.journal.push(SplatHostEvent::ConfluenceStation);
        // 门清面（0x6f36884c；前置 `[wf+0x330]≠0`——ctor 置 1 后带内无写方
        // ⇒ 每帧必调，增补十八 §C；体内门开即无条件清 `0x6f369123`）。
        if self.channels.ui_present_330 != 0 {
            let cleared = self.channels.fixed_gate_38c != 0;
            if cleared {
                self.channels.fixed_gate_38c = 0;
            }
            self.journal.push(SplatHostEvent::GateClearFace {
                cleared,
                enumerated: true,
            });
        } else {
            self.journal.push(SplatHostEvent::GateClearFace {
                cleared: false,
                enumerated: false,
            });
        }
        // 站 2（无条件；0x6f368859 视域→0x6f368873 环境→0x6f368878 读 dt→
        // 0x6f368892 推进）。
        match camera_points {
            Some(points) => {
                self.viewport_rebuild(points);
                self.journal.push(SplatHostEvent::Station2ViewportRebuild);
            }
            None => self
                .journal
                .push(SplatHostEvent::ViewportRebuildSkippedNoCamera),
        }
        self.journal.push(SplatHostEvent::PreStation2Call);
        let dt_bits = self.channels.idle_dt_238.to_bits();
        self.step_body(walker, dt_bits);
        self.journal
            .push(SplatHostEvent::Station2Advanced { dt_bits });
        // 帧尾清零（0x6f368a51；主支内建模——支谓词沿留）。
        self.channels.idle_dt_238 = 0.0;
        self.journal.push(SplatHostEvent::FrameTailIdleClear);
        &self.journal
    }

    /// `FUN_6f770670` 地形域步承载：步 1 走查器（`FUN_6f721cd0` 前置＋
    /// `FUN_6f7414b0`）＋步 6 贴花推进（`FUN_6f742860`）；其余八步体站＝
    /// 他域（E-0313 FXENV `advance_frame` 面）不在本条带。
    fn step_body(&mut self, walker: Option<&StripWalkerFace>, dt_bits: u32) {
        // 步 1：走查器前置 `FUN_6f721cd0` 形状（块可见收集面；`[0x6fbed448]≠0`
        // 门＝装载旗沿留）＋`FUN_6f7414b0`（视域实参＝`[terrain+0x838]`）。
        let region_view = self.region.map(|r| r.view);
        match (walker, region_view) {
            (Some(face), Some(view)) => {
                let grid = face.grid;
                let water_level = face.water_level;
                let color_src = &face.color;
                let frustum = face.frustum;
                let blocks = &self.blocks;
                let block_vis = |block: u32| blocks.is_visible(block);
                let inputs = crate::render::terrain_cliff_fallback::walk::WalkInputs {
                    view,
                    grid,
                    water_level,
                    color: crate::render::terrain_cliff_fallback::vertex_color::ColorInputs {
                        shadow_image_color: color_src.shadow_image_color,
                        fog_at: color_src.fog_at,
                        water_lut_at: color_src.water_lut_at,
                    },
                    block_visible: &block_vis,
                    frustum,
                };
                crate::render::terrain_cliff_fallback::walk::refresh(&mut self.pool, &inputs);
            }
            _ => self.journal.push(SplatHostEvent::WalkerSkippedNoRegion),
        }
        // 步 6：`FUN_6f742860`＝`FUN_6f7276d0` 惰建（`[terrain+0xb0]`）→
        // `FUN_6f7426d0` 推进（dt 位型保持）。
        let dt = f32::from_bits(dt_bits);
        let uber = self.uber.get_or_insert_with(CTerrainUberSplats::new);
        uber.advance(dt, &mut self.pool);
    }

    /// 帧带输入（`RenderFrame::splats` 组合面；门源＝`[ctx+0x970]` 位域）。
    ///
    /// - `ubersplat_gate`＝bit14（ctor `0x7d91` 上电置）；
    /// - `shadow_fallback_gate`＝bit7 ∧ `visible_gate` ∧ bit8（`FUN_6f737620`
    ///   门式；`visible_gate`＝`FUN_6f73de20` 位 15→1 否则位 0 单源）；
    /// - `load_flag`＝`[0x6fbed448]` 运行期值沿留＝显式缺席（`false`）；
    /// - `class3_enabled`＝`[wf+0x324]≠0`（运行期值沿留＝显式入参）；
    /// - 单槽站域（`[wf+0x2f8/0x2fc/0x300]`）＝AOE 目标指示圈面（`walk::AoeTargetIndicator`）
    ///   未接线＝显式缺席（离线入口无 AOE 模式）。
    #[must_use]
    pub fn splat_frame<'a>(
        &'a self,
        class3_enabled: bool,
        colors: SplatColorInputs,
        gpu: Option<SplatGpuInputs<'a>>,
    ) -> SplatFrame<'a> {
        let flags = self.ctx_flags as u16;
        SplatFrame {
            registry: &self.pool,
            load_flag: false,
            ubersplat_gate: self.ctx_flags & 0x4000 != 0,
            shadow_fallback_gate: flags & 0x80 != 0 && visible_gate(flags) && flags & 0x100 != 0,
            class3_enabled,
            single_slot: None,
            single_slot_enabled: false,
            colors,
            gpu,
        }
    }
}
