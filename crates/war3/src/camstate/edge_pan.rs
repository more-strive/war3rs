//! 边缘滚动施加级契约模型（E-0213 增补 CAM-EDGE-EV·battle 台账 R335 ⑪落码契约
//! 消费，CAM-EDGE-W 2026-12-14；消费窗零 REA job）。
//!
//! # 定位
//!
//! 0.03s 平移施加级＝CAgentTimer fire→`FUN_6f26b620` 门序→`FUN_6f27d450`
//! 累加器 min 钳→0.5f 字面 tween 重施加至 `FUN_6f666d50` 目标缓存＋
//! `FUN_6f27d6e0` 选区刷新；四原语（使能/拆解/复位/备用时长）＋速度 setter 对
//! （偏好 case 0x27/0x29→`[mgr+0x4fc/0x500]`）。光标屏幕 xy 源链归
//! [`crate::game_input::cursor_source`]（输入域）。
//!
//! # 证据锚
//!
//! - `docs/evidence/e0213.md` 增补（CAM-EDGE-EV R335）②③④⑤⑨⑩⑪节；
//! - `evidence/summaries/cam-edge-ev-20261214.txt`（sha256 `79ba26ee…763a5`，
//!   S1/S5/S6/S8/S9 站面表——测试逐一 PE 直读窗口复核）；
//! - `evidence/parsers/probe_cam_edge_ev_static.py` v2（模型来源）；
//! - join＝E-0250 增补九③（FUN_6f26b620 39B 双区间/0x6f27dc10 臂 E8 目标集）/
//!   增补十（278B·683B 体长钉）/增补十二③（勘误 a/b/c 裁定采纳：
//!   `DAT_6fbb82c4`=0.03f 周期常量非事件槽、`FUN_6f26de20`=0x80269、
//!   0x8026a=CAgentTimer 周期键）＋E-0254 事实⑥（软加站 0x6f27d463→另存
//!   6fbe4fc4→钳 `0x6fb593ec`=0.5f 门）＋e0250 事实U（`DAT_6fbb81d8` init 站
//!   0x6f001b30→1.0f 运行期）。
//!
//! # 机械转录
//!
//! 施加级=读周期 0.03f→软加（`FUN_6f0529d0`）→存 `DAT_6fbe4fc4`→min 钳
//! `DAT_6fb593ec`=0.5f→四臂 OR 门链→`FUN_6f34da20`+`FUN_6f666d50(out,0)`
//! 目标缓存读（显式输入承载）→`FUN_6f344750(x,y,0.5f 字面,0,0)` 重施加；
//! 门败→acc1=`DAT_6fbb81cc` 备用时长（值未在档＝宿主读数承载）。
//! 第二级/带容器初始化=形状级转录（分支线性化进注记，非 CFG 重建——刀19 先例）。
//!
//! # UNPROVEN 边界
//!
//! 1. **边缘判定生产体静态未定位**（七通道排除表=[`PRODUCER_EXCLUSIONS`]，
//!    增补⑩）——产品**不造边缘检测输入源**；`[0x6fbe4fd0]=1` 使能链静态断
//!    （wrapper 0x6f1c1f00 上游未析）。运行期写方归他机。
//! 2. `DAT_6fbb81cc` 备用时长值未在档（地址钉、值沿留）；`DAT_6fbb81dc` 值
//!    冲突登记（e0310:359=2.0f vs e0278:515=1.0f）——模型只记地址源不落数值。
//! 3. `DAT_6fbb81d8` 运行期=1.0f（e0250 事实U）／静态初值 0xf181f53f 两态分立
//!    （e0250:1471）——复位装填按运行期读数承载（显式输入）。
//! 4. 速度因子槽语义勘正注（CAM-EDGE-EV2B R336／EV2 R339 班中落库，
//!    本窗机械站面不回填、语义标签随勘正）：①「+0x4fc 全 .text 零读站」
//!    **已翻正**（R336 勘正三＝SSE/push/mov 形读站谱在档，CGameUI 域真读者
//!    FUN_6f343dd0+FUN_6f344dc0）②「+0x500 唯一读站 0x6f7a798e」**定谳为
//!    异类**（R336＝SEH 析构体 FUN_6f7a77a0 句柄释放，非速度因子读者）
//!    ③槽归属 **CCameraWar3 实例（[CGameUI+0x254]）**（R339 勘正一翻正
//!    R336「mgr 即 CGameUI 本体」）④case 0x27=mousescroll/0x29=keyscroll
//!    业务名对照已闭合（R336 e0127 join）＝运行期逐帧行为未证（环境阻塞，
//!    他机）。

// ===== 对象带（E-0213 增补⑤全表；摘要 S5 站面在测试侧复核） =====

/// 平移系统对象带地址（BSS/.data；运行期写方归他机——静态钉只作锚）。
pub mod band {
    /// 带容器对象（vtable=`0x6f975420`，`FUN_6f946b80` BSS 初始化）。
    pub const DAT_CONTAINER_6FBE4F94: u32 = 0x6fbe_4f94;
    /// 链表头（`FUN_6f27dec0([6fbe4f98])` 重建）。
    pub const DAT_LIST_6FBE4F98: u32 = 0x6fbe_4f98;
    /// free-list 计数/头（`6fbe4f9c/fa0` 重建对）。
    pub const DAT_FREELIST_6FBE4F9C: u32 = 0x6fbe_4f9c;
    /// 对象链头（`FUN_6f27c5c0([6fbe4fa8])` 邻带）。
    pub const DAT_CHAIN_6FBE4FA0: u32 = 0x6fbe_4fa0;
    /// 占用户（引用计数；`FUN_6f27cc30/6f27cf10` 释放对）。
    pub const DAT_OCCUPIED_6FBE4FBC: u32 = 0x6fbe_4fbc;
    /// 占用快照（`FUN_6f27d6e0` 尾 `fbc!=fc0` 门）。
    pub const DAT_OCCUPIED_SNAP_6FBE4FC0: u32 = 0x6fbe_4fc0;
    /// 时长累加器一（`FUN_6f27d450` 周期软加/min 钳；默认源 `DAT_6fb593ec`）。
    pub const DAT_ACC1_6FBE4FC4: u32 = 0x6fbe_4fc4;
    /// 第二累加器（`FUN_6f27d6e0` 门/钳；默认源 `DAT_6fbb81d8`、尾复位源 `DAT_6fbb81dc`）。
    pub const DAT_ACC2_6FBE4FC8: u32 = 0x6fbe_4fc8;
    /// 使能门（写方恰二：`FUN_6f27cca0`/`FUN_6f27cc30` 写 0；读门 `FUN_6f26b620`）。
    pub const DAT_ENABLE_6FBE4FD0: u32 = 0x6fbe_4fd0;
    /// 备用时长源（值未在档＝宿主读数承载；`FUN_6f27cb00` 复制原语源）。
    pub const DAT_BACKUP_6FBB81CC: u32 = 0x6fbb_81cc;
    /// acc2 默认装填源（运行期=1.0f，e0250 事实U；静态/运行期两态分立）。
    pub const DAT_ACC2_DEFAULT_6FBB81D8: u32 = 0x6fbb_81d8;
    /// acc2 尾复位源（值冲突登记：e0310:359=2.0f vs e0278:515=1.0f——不落数值）。
    pub const DAT_ACC2_RESET_6FBB81DC: u32 = 0x6fbb_81dc;
    /// 0.03f 周期常量（E-0250 十二③ 勘误 a：非事件槽；CRT thunk 0x6f001e00 唯一装填）。
    pub const DAT_PERIOD_6FBB82C4: u32 = 0x6fbb_82c4;
    /// acc1 钳上限常量池=**0.5f**（e0250:1644 PE 直读钉 0x3F000000；e0254 事实⑥）。
    pub const CLAMP_CAP_6FB593EC: u32 = 0x6fb5_93ec;
}

// ===== 施加级链 VA 与 caller census（E-0213 增补②③④⑤；S6/S8 表） =====

/// 施加级链函数带（测试侧 E8/字节对拍锚）。
pub mod va {
    /// 0.03s fire 收割（CAgentTimer 链首）。
    pub const FN_TIMER_HARVEST: u32 = 0x6f03_5100;
    /// 0.03s fire 泵中段。
    pub const FN_TIMER_PUMP: u32 = 0x6f03_70f0;
    /// CAgentTimer slot3 造事件 {+8=key,+0x10=timer}。
    pub const FN_AGENTTIMER_EVENT: u32 = 0x6f04_3ad0;
    /// CGameState vtable（slot3=事件分派臂）。
    pub const CGAMESTATE_VT: u32 = 0x6f97_4908;
    /// 0x8026x 事件族分发器（case 0x8026a→tick 门）。
    pub const FN_EVENT_DISPATCH: u32 = 0x6f26_b550;
    /// 平移 tick 门 39B（双区间：0x6f26b620 主体＋0x6f27dc10 使能臂）。
    pub const FN_TICK_GATE: u32 = 0x6f26_b620;
    /// 行走链泵（tick 门体无条件首调）。
    pub const FN_WALK_PUMP: u32 = 0x6f03_0850;
    /// 在局门（`[基址+0x610]==1`）。
    pub const FN_IN_GAME_GATE: u32 = 0x6f30_e9a0;
    /// 平移施加 278B/10 块（e0250 增补十体长钉）。
    pub const FN_APPLY: u32 = 0x6f27_d450;
    /// 选区/跟随刷新 683B/45 块。
    pub const FN_SECOND: u32 = 0x6f27_d6e0;
    /// 软加原语（`FUN_6f27d450` 站 0x6f27d463 调用；E-0254 事实⑥）。
    pub const FN_SOFT_ADD: u32 = 0x6f05_29d0;
    /// tick 门使能臂（`CMP [0x6fbe4fd0],0`→施加+第二级；e0250 增补九③）。
    pub const TICK_GATE_ARM: u32 = 0x6f27_dc10;
    /// 使能微写体 7B。
    pub const FN_ENABLE: u32 = 0x6f27_cca0;
    /// 使能 wrapper（未析；门=前置调用返值非零才写）。
    pub const FN_ENABLE_WRAPPER: u32 = 0x6f1c_1f00;
    /// 拆解体 81B。
    pub const FN_TEARDOWN: u32 = 0x6f27_cc30;
    /// 复位体 91B（两累加器默认值源装填）。
    pub const FN_RESET: u32 = 0x6f27_cf10;
    /// 备用时长原语 11B。
    pub const FN_BACKUP: u32 = 0x6f27_cb00;
    /// 带清原语（拆解/复位共调；`FUN_6f946b80` 亦调 (1)）。
    pub const FN_BAND_CLEAR: u32 = 0x6f27_cff0;
    /// 带容器 BSS 初始化体 168B。
    pub const FN_BAND_INIT: u32 = 0x6f94_6b80;
    /// 每帧回调注册（`FUN_6f661060(FUN_6f27db90,0,0x1f)`）。
    pub const FN_PERFRAME_REG: u32 = 0x6f66_1060;
    /// 每帧回调体。
    pub const FN_PERFRAME_CB: u32 = 0x6f27_db90;
    /// 选区刷新尾调。
    pub const FN_SELECTION_REFRESH: u32 = 0x6f25_6b50;
    /// SEH Unwind 三件＝非业务写方（归属 SEH 域）。
    pub const SEH_UNWIND_3: [u32; 3] = [0x6f8c_e3c0, 0x6f8c_e3f0, 0x6f8c_e420];

    /// 使能微写体 caller census（E8 恰 1；wrapper 内站）。
    pub const ENABLE_CALLERS: [u32; 1] = [0x6f1c_1f0f];
    /// 备用时长原语 caller census（E8 恰 2）。
    pub const BACKUP_CALLERS: [u32; 2] = [0x6f35_2c2a, 0x6f39_08f3];
    /// 拆解体 caller census（E8 恰 1；∈FUN_6f1c1cb0 序言带＝E-0213 退场路互证）。
    pub const TEARDOWN_CALLERS: [u32; 1] = [0x6f1c_1cba];
    /// 复位体 caller census（E8 恰 1；未析 interior）。
    pub const RESET_CALLERS: [u32; 1] = [0x6f1c_d36a];
}

// ===== 四原语字节形（E-0213 增补⑤钉；测试侧 PE 直读逐字节对拍） =====

/// `FUN_6f27cca0` 7B：`MOV [0x6fbe4fd0],ECX; RET`。
pub const ENABLE_BODY_7B: [u8; 7] = [0x89, 0x0d, 0xd0, 0x4f, 0xbe, 0x6f, 0xc3];
/// `FUN_6f27cb00` 11B：`EAX=[0x6fbb81cc]→[0x6fbe4fc4]; RET`。
pub const BACKUP_BODY_11B: [u8; 11] = [
    0xa1, 0xcc, 0x81, 0xbb, 0x6f, 0xa3, 0xc4, 0x4f, 0xbe, 0x6f, 0xc3,
];
/// tick 门使能臂 `CMP [0x6fbe4fd0],0`（指令起 @0x6f27dc10，操作数位 @0x6f27dc12；e0250 增补九③）。
pub const ENABLE_ARM_7B: [u8; 7] = [0x83, 0x3d, 0xd0, 0x4f, 0xbe, 0x6f, 0x00];

/// 体长钉（E-0213 增补②③⑤；e0250 增补十对合）。
pub mod body_len {
    pub const TICK_GATE: usize = 39;
    pub const APPLY: usize = 278;
    pub const SECOND: usize = 683;
    pub const ENABLE: usize = 7;
    pub const BACKUP: usize = 11;
    pub const TEARDOWN: usize = 81;
    pub const RESET: usize = 91;
    pub const BAND_INIT: usize = 168;
}

// ===== 施加级常量 =====

/// 平移周期 0.03f（`DAT_6fbb82c4`；CRT thunk 0x6f001e00 唯一装填）。
pub const PAN_PERIOD: f32 = 0.03;
/// 0.03f 位形（IEEE754 单精度）。
pub const PAN_PERIOD_BITS: u32 = 0x3cf5_c28f;
/// acc1 钳上限=0.5f（`DAT_6fb593ec` 常量池 PE 直读钉 0x3F000000）。
pub const ACC_CAP: f32 = 0.5;
/// 0.5f 位形——与 tween 时长字面 0x3f000000 同位形（`FUN_6f344750` 第三参
/// 字面与钳上限常量同值；两处语义分立：钳上限 vs tween 时长）。
pub const ACC_CAP_BITS: u32 = 0x3f00_0000;
/// 会话 tag 'glag'（0x2b61676c；对局活门 `FUN_6f27d450` 臂二前半）。
pub const SESSION_TAG_GLAG: u32 = 0x2b61_676c;
/// 每帧回调注册第三参（`FUN_6f661060(FUN_6f27db90,0,0x1f)`）。
pub const PERFRAME_REG_ARG3: u32 = 0x1f;
/// 对象链比对置旗值族（`FUN_6f27d6e0`；vt+0xec/0x12c/0xb8 ↔ [+0x1c/+0x24/+0x28]）。
pub const CHAIN_FLAGS: [u32; 3] = [0x20, 0x0100_0000, 0x1000_0001];

// ===== 平移带状态模型（对象带 DAT_6fbe4fbc/fc0/fc4/fc8/fd0 镜像） =====

/// 平移带状态（对象带五 DAT 镜像；运行期写方归他机——本模型只承载静态契约）。
///
/// 原语迁移（E-0213 增补⑤）：
/// - [`PanBand::enable`]＝`FUN_6f27cca0` 7B 直写形；
/// - [`PanBand::enable_gated`]＝wrapper `0x6f1c1f00`（前置调用返值非零才写）；
/// - [`PanBand::teardown`]＝`FUN_6f27cc30` 81B（带清+释放对+使能清零）；
/// - [`PanBand::reset`]＝`FUN_6f27cf10` 91B（同释放对+两累加器默认装填）；
/// - [`PanBand::backup_duration`]＝`FUN_6f27cb00` 11B（acc1=备用时长源）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PanBand {
    /// `DAT_6fbe4fd0` 使能门。
    pub enabled: bool,
    /// `DAT_6fbe4fbc` 占用户（引用计数）。
    pub occupied: u32,
    /// `DAT_6fbe4fc0` 占用快照（第二级尾门比较对象）。
    pub occupied_snapshot: u32,
    /// `DAT_6fbe4fc4` 时长累加器一（0.03f 周期软加/min 0.5f 钳）。
    pub acc1: f32,
    /// `DAT_6fbe4fc8` 第二累加器（<`DAT_6fbb81d8` 门→软加/钳）。
    pub acc2: f32,
    /// `DAT_6fbb81cc` 备用时长运行期读数（值未在档＝宿主读数承载，不落数值）。
    pub backup_duration_source: f32,
}

impl Default for PanBand {
    /// 全零初值＝BSS 基态（使能链静态断：wrapper 上游未析——`enabled=false`）。
    fn default() -> Self {
        Self {
            enabled: false,
            occupied: 0,
            occupied_snapshot: 0,
            acc1: 0.0,
            acc2: 0.0,
            backup_duration_source: 0.0,
        }
    }
}

impl PanBand {
    /// `FUN_6f27cca0` 7B：`[0x6fbe4fd0]=ECX`。
    pub fn enable(&mut self, v: bool) {
        self.enabled = v;
    }

    /// wrapper `0x6f1c1f00`：`test eax,eax; jz +8; mov ecx,[ebp+8]; call
    /// FUN_6f27cca0; ret 4`——前置调用返值非零才写。
    pub fn enable_gated(&mut self, gate_ok: bool, v: bool) {
        if gate_ok {
            self.enable(v);
        }
    }

    /// `FUN_6f27cc30` 81B：带清（`FUN_6f27cff0(0)`）＋`fbc/fc0` 引用释放＋
    /// `DAT_6fbe4fd0=0`（写站 0x6f27cc78）。释放形=清引用计数（形状级）。
    pub fn teardown(&mut self) {
        self.occupied = 0;
        self.occupied_snapshot = 0;
        self.enabled = false;
    }

    /// `FUN_6f27cf10` 91B：同释放对＋`DAT_6fbe4fc4=DAT_6fb593ec`（0.5f）＋
    /// `DAT_6fbe4fc8=DAT_6fbb81d8` 默认装填＝两累加器默认值源定谳（增补⑤）。
    ///
    /// `acc2_default`＝`DAT_6fbb81d8` 运行期读数（e0250 事实U：init 站
    /// 0x6f001b30→1.0f；显式输入承载）。
    pub fn reset(&mut self, acc2_default: f32) {
        self.occupied = 0;
        self.occupied_snapshot = 0;
        self.acc1 = ACC_CAP;
        self.acc2 = acc2_default;
    }

    /// `FUN_6f27cb00` 11B：`EAX=[0x6fbb81cc]→[0x6fbe4fc4]`（callers {
    /// 0x6f352c2a∈FUN_6f352bf0 带, 0x6f3908f3}）。
    pub fn backup_duration(&mut self) {
        self.acc1 = self.backup_duration_source;
    }
}

// ===== 施加级：tick 门（FUN_6f26b620 39B） =====

/// tick 门判别（`FUN_6f26b620` 39B 双区间；e0250 增补九③）：
/// 行走链泵 `FUN_6f030850` 无条件首调→在局门 `FUN_6f30e9a0()==0` 即返→
/// 使能门 `DAT_6fbe4fd0!=0`→`FUN_6f27d450`+`FUN_6f27d6e0`（0x6f27dc10 臂）。
///
/// 返回值＝是否进施加+第二级（行走链泵为体侧效应，不在本判别承载——
/// 产品行走链归 motion 域窗）。
pub fn tick_gate(band: &PanBand, in_game: bool) -> bool {
    in_game && band.enabled
}

// ===== 施加（FUN_6f27d450 278B） =====

/// 施加门链四臂读数（`FUN_6f27d450` OR 门链；各臂宿主读数显式承载，
/// 不冒充宿主读数）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApplyGates {
    /// 臂一：`DAT_6fbe4fbc!=0`（占用户）。
    pub occupied_user: bool,
    /// 臂二：会话 tag=='glag'(0x2b61676c) ∧ `[gs+0x20]==0`（对局活∧未暂停门
    /// ＝E-0213 面四暂停冻结锚①）。
    pub session_live_not_paused: bool,
    /// 臂三：`[CGameUI+0x24c]+0xa0==0`（quickpos 环头空）。
    pub quickpos_ring_empty: bool,
    /// 臂四：`FUN_6f374ae0()`（CGameUI+0x84 getter）`==0`。
    pub obj84_getter_zero: bool,
}

/// `FUN_6f27d450` 门链 raw 谓词（四臂**或**——E-0213 面③/增补②原样转录）：
/// 任一臂真→0.5s tween 重施加；全假→备用时长分支。四臂各自业务极性未证
/// （E-0213 未决④沿留；原 game_input 面单源迁移至此——CAM-EDGE-W）。
pub fn pan_apply_tween(
    occupied_user: bool,
    session_live_not_paused: bool,
    quickpos_ring_empty: bool,
    obj84_getter_zero: bool,
) -> bool {
    occupied_user || session_live_not_paused || quickpos_ring_empty || obj84_getter_zero
}

/// 施加路由（`FUN_6f27d450` 尾段）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ApplyRoute {
    /// `FUN_6f344750(x,y,0x3f000000=0.5f 字面,0,0)` 重施加——(x,y)=
    /// `FUN_6f34da20`+`FUN_6f666d50(out,0)` 目标缓存读（**显式输入承载**，
    /// 非事件载荷：E-0250 十二③ 勘误 a）。
    TweenReapply { target: (f32, f32) },
    /// 门败→`DAT_6fbe4fc4=DAT_6fbb81cc` 备用时长（值未在档）。
    BackupDuration,
}

/// 施加步结果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ApplyOutcome {
    /// 步后 `DAT_6fbe4fc4`（累加器值）。
    pub acc1: f32,
    /// 路由（tween 重施加/备用时长）。
    pub route: ApplyRoute,
}

impl PanBand {
    /// `FUN_6f27d450` 278B 施加步：
    /// 读周期 0.03f（`DAT_6fbb82c4` push 站 0x6f27d45f）→软加
    /// `FUN_6f0529d0`（站 0x6f27d463）→存 `DAT_6fbe4fc4`（站 0x6f27d473）→
    /// **min 钳 `DAT_6fb593ec`=0.5f**（e0254 事实⑥「另存再钳」）→四臂 OR
    /// →目标缓存读→`FUN_6f344750(x,y,0.5f 字面,0,0)`（站 0x6f27d54d）；
    /// 门败→acc1=`DAT_6fbb81cc` 备用时长（读站 0x6f27d558/写站 0x6f27d55d）。
    ///
    /// `target`＝`FUN_6f666d50(out,0)` 目标缓存读数（显式输入——引擎无事件
    /// 载荷，边缘判定生产体未定位〔[`PRODUCER_EXCLUSIONS`]〕不写猜测回退）。
    pub fn apply(&mut self, gates: &ApplyGates, target: (f32, f32)) -> ApplyOutcome {
        // 周期软加→存 fc4→min 钳（E-0254 事实⑥站序）。
        self.acc1 = (self.acc1 + PAN_PERIOD).min(ACC_CAP);
        let route = if pan_apply_tween(
            gates.occupied_user,
            gates.session_live_not_paused,
            gates.quickpos_ring_empty,
            gates.obj84_getter_zero,
        ) {
            ApplyRoute::TweenReapply { target }
        } else {
            self.backup_duration();
            ApplyRoute::BackupDuration
        };
        ApplyOutcome {
            acc1: self.acc1,
            route,
        }
    }
}

// ===== 第二级（FUN_6f27d6e0 683B，形状级转录） =====

/// 第二级宿主读数（对象链/默认源——显式承载，不冒充宿主读数）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SecondReadouts {
    /// `DAT_6fbb81d8` 运行期读数（acc2 门/钳源；e0250 事实U：init 站 1.0f）。
    pub acc2_cap_source: f32,
    /// 对象链比对置旗结果（`DAT_6fbe4fa0/0xf94/0xf98` 逐对象 vt+0xec/0x12c/
    /// 0xb8 读位置与缓存 [+0x1c/+0x24/+0x28] 比对——形状级承载，旗值族=
    /// [`CHAIN_FLAGS`]；逐对象遍历归世界域窗）。
    pub chain_flags: u32,
    /// `DAT_6fbb81dc` 运行期读数（尾复位源；值冲突登记 2.0f/1.0f——宿主读数
    /// 承载不落数值）。
    pub acc2_reset_source: f32,
}

/// 第二级步结果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SecondOutcome {
    /// 步后 `DAT_6fbe4fc8`。
    pub acc2: f32,
    /// 对象链置旗透传（→`FUN_6f256b50` 选区刷新）。
    pub chain_flags: u32,
    /// 尾门 `DAT_6fbe4fbc!=DAT_6fbe4fc0` 是否触发 acc2=备用源复位。
    pub tail_acc2_reset: bool,
}

impl PanBand {
    /// `FUN_6f27d6e0` 683B/45 块第二级（形状级）：
    /// 第二累加门 `DAT_6fbe4fc8<DAT_6fbb81d8`→软加 0.03f/钳（站
    /// 0x6f27d70e push 周期/0x6f27d71d 存/0x6f27d725 加/0x6f27d738/0x6f27d747
    /// 存）→每帧回调注册 `FUN_6f661060(FUN_6f27db90,0,0x1f)`→对象链比对
    /// 置旗→`FUN_6f256b50` 选区刷新→尾 `fbc!=fc0`→acc2=`DAT_6fbb81dc`。
    ///
    /// 注： alternate 臂（钳/复位第二形，站 0x6f27d966/0x6f27d975 双存）=
    /// 形状级沿留——本模型只转录累加臂与尾复位，不猜第二形数值语义。
    pub fn second_level(&mut self, ro: &SecondReadouts) -> SecondOutcome {
        if self.acc2 < ro.acc2_cap_source {
            self.acc2 = (self.acc2 + PAN_PERIOD).min(ro.acc2_cap_source);
        }
        let tail_acc2_reset = self.occupied != self.occupied_snapshot;
        if tail_acc2_reset {
            self.acc2 = ro.acc2_reset_source;
        }
        SecondOutcome {
            acc2: self.acc2,
            chain_flags: ro.chain_flags,
            tail_acc2_reset,
        }
    }
}

// ===== 速度 setter 对（E-0213 增补⑨；R336 e0127 join：case 0x27=mousescroll/0x29=keyscroll） =====

/// 相机管理器（CCameraWar3，R339 勘正一：实例=[CGameUI+0x254]）双速度因子
/// （`[mgr+0x4fc]/[mgr+0x500]`；偏好域映射 v/100+0.5∈[0.5,1.5]＝
/// mousescroll/keyscroll 偏好形）。
pub mod speed_pref {
    /// 偏好分发体（FUN_6f023310，id 5..0x4e 全 case 表在 raw ev58-c）。
    pub const FN_DISPATCH: u32 = 0x6f02_3310;
    /// case 0x27 wrapper（v/100.0+0.5；业务名=mousescroll，R336 e0127 join）。
    pub const FN_WRAP_0X27: u32 = 0x6f34_61e0;
    /// case 0x29 wrapper（业务名=keyscroll，R336 e0127 join）。
    pub const FN_WRAP_0X29: u32 = 0x6f34_61b0;
    /// `[mgr+0x4fc]` setter。
    pub const FN_SETTER_4FC: u32 = 0x6f34_6150;
    /// `[mgr+0x500]` setter。
    pub const FN_SETTER_500: u32 = 0x6f34_60d0;
    /// 管理器偏移（双因子槽）。
    pub const MGR_OFF_4FC: u32 = 0x4fc;
    pub const MGR_OFF_500: u32 = 0x500;
    /// 守卫阈（增补⑨：|v|<2.3841858e-7→1.0f；=2^-22 十进制形——位型未逐字节
    /// 钉沿留，模型按十进制承载）。
    pub const GUARD_EPS: f32 = 2.384_1858e-7;

    /// S9 站面：mgr+0x4fc modrm 站 6（R335 S9 机械站面；R336 勘正：非零读站，
    /// SSE/push/mov 形真读者=FUN_6f343dd0+FUN_6f344dc0）。
    pub const STATIONS_4FC: [(u32, &'static str); 6] = [
        (0x6f0e_ace2, "8986"),
        (0x6f34_0643, "c787"),
        (0x6f68_3717, "c781"),
        (0x6f6b_f604, "c786"),
        (0x6f7a_5955, "c787"),
        (0x6f7a_cd22, "c786"),
    ];
    /// S9 站面：mgr+0x500 modrm 站 6（R335 S9 机械站面；8b87 站 0x6f7a798e
    /// 已由 R336 定谳为异类 SEH 析构体 FUN_6f7a77a0，非速度因子读者）。
    pub const STATIONS_500: [(u32, &'static str); 6] = [
        (0x6f0e_ad70, "8986"),
        (0x6f34_064d, "c787"),
        (0x6f68_3721, "c781"),
        (0x6f68_4931, "c781"),
        (0x6f7a_595f, "c787"),
        (0x6f7a_798e, "8b87"),
    ];
    /// S9 站面 `8b87` 匹配站（R335 记「0x500 唯一读站」；R336 定谳为异类
    /// FUN_6f7a77a0 SEH 析构体，保留作 S9 机械站面钉）。
    pub const READER_500_ONLY: u32 = 0x6f7a_798e;

    /// 偏好域映射（case 0x27 wrapper `FUN_6f3461e0` 形：v/100.0+0.5）。
    ///
    /// 注：case 0x27 公式=增补⑨显式读；case 0x29 wrapper 共享域读法
    /// 「偏好域 v/100+0.5∈[0.5,1.5]」（R335 ⑥复述同形）——逐字节对拍沿留。
    pub fn pref_map(v: f32) -> f32 {
        v / 100.0 + 0.5
    }

    /// setter 存储守卫（`FUN_6f346150`/`FUN_6f3460d0` 同形：|v|<2.3841858e-7
    /// →1.0f，否则原值落槽）。
    pub fn setter_store(v: f32) -> f32 {
        if v.abs() < GUARD_EPS {
            1.0
        } else {
            v
        }
    }
}

// ===== 边缘判定生产体七通道排除表（E-0213 增补⑩沿留；不可落码边界） =====

/// 七通道排除表（逐通道负结论＋证据节锚；产品**不造**边缘检测输入源——
/// 使能链静态断＝wrapper 0x6f1c1f00 上游未析，`[0x6fbe4fd0]=1` 运行期写方
/// 归他机）。
pub const PRODUCER_EXCLUSIONS: [(&'static str, &'static str); 7] = [
    (
        "①非 0x8026x 激发带",
        "e0213 增补①（带=昼夜/特效/定时器/观察者事件键，逐键全表证伪）",
    ),
    (
        "②非两平移核 caller 面",
        "e0213 增补④（FUN_6f344420 E8 恰 3/FUN_6f344750 恰 4＝静态零边缘宿主，双通道）",
    ),
    (
        "③非鼠标缓存读者相机域",
        "e0213 增补⑧（DAT_6fbb9e04/08/0c 读者族＝相机域零读者）",
    ),
    (
        "④非偏好 case 直接臂",
        "e0213 增补⑨（case 0x27/0x29 只落速度因子）",
    ),
    (
        "⑤非 DAT_6fbede80 宿主直写",
        "e0213 增补⑦（11 push 站全消费形，直写站零）",
    ),
    (
        "⑥使能置 1 链静态断",
        "e0213 增补⑤（FUN_6f27cca0 唯一 caller∈未析 wrapper 0x6f1c1f00，上游未析）",
    ),
    (
        "⑦FUN_6f666d50 vt+0xe4 重查宿主未定",
        "E-0254 事实D 沿留变体",
    ),
];
