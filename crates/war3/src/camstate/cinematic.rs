//! .mdx 过场相机轨迹交接面（E-0323 增补 CAM-EV2 未决②定谳消费，CAMPAIGN-W 纯消费写码窗 R229，2026-12-11）。
//!
//! ①定位：`SetCinematicCamera` 装载链／场景槽提供者记录机／模式机／槽 3/4
//!   回调体的证据转录层——槽缓存/活动相机激活/场景变换已闭面落码；场景对象
//!   侧逐帧轨迹采样站（CAMS 键轨→槽 3/4 写方）＝CAM-EV2 ⑦ 沿留㊀未钉，
//!   不落码（见档尾 ④）。
//!
//! ②证据锚（查库命中即引，消费窗零 REA job）：
//!   - `docs/evidence/e0323.md`「增补 CAM-EV2」（battle 台账 R226，2301aa1d）
//!     ⑴ 装载链 FUN_6f345f40／⑵ 槽协议 FUN_6f18ecd0 族／⑶ 常态 FUN_6f346850
//!     ·电影 FUN_6f346730 提供者注册／⑷ 位置回调 FUN_6f341d10（emu V3）／
//!     ⑸ 朝向回调 FUN_6f341c70（emu V2）／⑹ CAMS 块形状（E-0235 刀5 引用）；
//!   - `evidence/summaries/e0323-cam-ev2-static.txt`（sha256 `e9551e92…e1fee`，
//!     PASS=91）[E] 模式机/活动槽/相机取站／[F] 槽协议记录机＋包装号全表／
//!     [G] 回调体/载体 disp/FARZ 近门/目标读 NaN 门／[H] 采样族锚；
//!   - `evidence/summaries/e0323-cam-ev2-emu.txt`（sha256 `2a371e1c…8f183f`，
//!     PASS=16）V1 Button 键链／V2 回退支 36B 透传两向量／V3 位置管线
//!     (100,200,312.5)＋零偏置＋写回捕获；
//!   - 探针 `evidence/parsers/probe_e0323_cam_ev2_{static,emu}.py`＝模型来源；
//!   - 同域先例：`super::tween_registry`（轴角种子轴钉值域/回卷族）、
//!     `super::camera::ManagerTargetCache`（trait 注入先例）。
//!
//! ③转录说明：槽记录字段带 `+0xNN` 偏移注记；回调体解锁支/回退支按 emu
//!   真字节逐位承载（V2/V3）；引擎资产面（精灵/模型管理器/单位精灵）经
//!   [`CinematicModelAsset`]/[`SceneDomainRead`] trait 注入（引擎侧不在
//!   headless 承载域，CAM-W `ManagerDomainRead` 先例）。
//!
//! ④显式未决/UNPROVEN（不猜，登记面）：
//!   - **沿留㊀**：场景对象侧逐帧轨迹采样站（sprite 内 CAMS 相机对象
//!     pos/target/roll 由模型动画系统求值后写入的精确函数）未钉——本档不落
//!     采样执行体，CAMS 形状锚见 [`cams_scene_camera`]；
//!   - 沿留㊁：模式 1 时世界视图取场景相机（[CGameUI+0x140] 链）还是
//!     CCameraWar3 槽缓存，E-0254 `FUN_6f37be80` ECX 归属未对帐；
//!   - 沿留㊂：`FUN_6f18ed50` 槽 6 标量 100.0f 业务名未定（数值+站形状照录）；
//!   - 沿留㊃：`FUN_6f341f10` 内 `[cam+0x414]/[cam+0x37c]` 派生噪声域与
//!     CAM-EV ⑻ 原生域（+0x244/+0x2dc）关系未对帐（噪声 tick 面=CAM-W
//!     「按需接线」取舍，本档不越 scope）；
//!   - 位置回调锁定支（`+0x44≠0` 且校验过→`FUN_6f666d50`）与校验拒支、
//!     `[cam+0x1cc]=1`（pan-z 激活）支：emu V3 只钉解锁支——锁定支按 trait
//!     注入形状承载（`+0x50..+0x58` 偏移仅锁定支施加=V3 实跑否定面），校验
//!     拒支/pan-z 支结构化 Pending；
//!   - 朝向回调锁定支（`+0x44∧校验∧+0x48`→单位精灵槽 4 读）：emu V2 两向量
//!     均回退支——锁定支 trait 注入形状，回退支 36B 透传真字节；
//!   - `FUN_6f18ee20` 优先级链插入方向（升/降序）未逐站钉：按注册序承载，
//!     comiss `[x+0x18]` 优先级比较谓词在场注记；
//!   - `FUN_6f1a9320`（装载链轴角 (0,0,1)，flag=0）体未逐字钉：种子轴矩阵
//!     借用 [`super::tween_registry::axis_angle_matrix_seed_z`] 同源形
//!     （R7 前 8 位钉值域；单位轴下 flag=0 归一化恒等＝分析师推断非证据钉值），
//!     装载链测试只断站序与写站偏移、不断矩阵数值。

use super::wrap_angle_0_2pi;

// ===== §1 VA 锚与槽协议域偏移（static [E][F] 站级钉值） =====

/// 装载链 `SetCinematicCamera`（JASS native `0x6f1f4820`→引擎侧）。
pub const FN_SET_CINEMATIC_CAMERA: u32 = 0x6f34_5f40;
/// 模式机（`[cam+0x38]` 等值早退；1→电影注册、0/2→默认恢复＋常态注册）。
pub const FN_SET_CAMERA_MODE: u32 = 0x6f34_7330;
/// 电影模式提供者注册（模式 1）。
pub const FN_REGISTER_CINEMATIC: u32 = 0x6f34_6730;
/// 常态提供者注册（模式 0/2）。
pub const FN_REGISTER_NORMAL: u32 = 0x6f34_6850;
/// 槽 3 位置回调（电影模式）。
pub const FN_CINEMATIC_POS_CB: u32 = 0x6f34_1d10;
/// 槽 4 朝向回调（电影模式）。
pub const FN_CINEMATIC_ORIENT_CB: u32 = 0x6f34_1c70;
/// 注册核（ECX=容器,EDX=槽；`record=[*[容器+0x10]+slot*4]`）。
pub const FN_SLOT_REGISTER_CORE: u32 = 0x6f18_ecd0;
/// 优先级链插入（链头 `[容器+0x1c]` 走查，comiss `record+0x18`）。
pub const FN_SLOT_CHAIN_INSERT: u32 = 0x6f18_ee20;
/// `[CGameUI+0x140]` 活动相机场景对象槽 setter（callers 全表恰 7——static E8）。
pub const FN_ACTIVE_CAM_SLOT: u32 = 0x6f0a_2570;
/// 模型相机取（`[sprite+0x20]` 门→计数→数组门→尾跳解析）。
pub const FN_TAKE_CAMERA_OBJECT: u32 = 0x6f18_5810;
/// `FUN_6f342020`＝CCameraWar3::Tick（常态槽 3 位置提供者本体）。
pub const FN_CCAM_TICK: u32 = 0x6f34_2020;
/// 常态字段载体通用读面（槽 6 ×6 站 ctx=载体地址）。
pub const FN_FIELD_CARRIER_READ: u32 = 0x6f02_f430;
/// 常态 FARZ 近门（双载体读，`farz<nearz+0.01`→`nearz+0.01`）。
pub const FN_FARZ_NEAR_GATE: u32 = 0x6f34_1ea0;
/// 常态源噪声站（槽 3，优先级 −1.0f；模式 2 臂换 `FUN_6f344d80`）。
pub const FN_SOURCE_NOISE_STATION: u32 = 0x6f34_1f10;

/// 场景变换槽号（CAM-EV2 ⑵）：槽 3＝位置 12B（读缓存 `record+0x1c..+0x28`）、
/// 槽 4＝朝向 3x3 36B（`+0x1c..+0x40`）、槽 6＝标量（`FUN_6f18ed50` 写站）。
pub const SCENE_SLOT_POSITION: usize = 3;
pub const SCENE_SLOT_ORIENTATION: usize = 4;
pub const SCENE_SLOT_SCALAR: usize = 6;
/// 槽表槽数（包装号全表最大 6 → 槽 0..6）。
pub const SCENE_SLOT_COUNT: usize = 7;

/// 槽注册包装号全表（各薄壳 `push imm`；callers 全表恰 7——static [F]）：
/// `FUN_6f18ec00`=1 / `0x6f18ebe0`=2 / `0x6f18ecb0`=3 / `0x6f18eb80`=4 /
/// `0x6f18eb40`=5 / `0x6f18edb0`=5 / `0x6f18ed70`=6。
pub const SLOT_WRAPPER_NUMBERS: [(u32, u32); 7] = [
    (0x6f18_ec00, 1),
    (0x6f18_ebe0, 2),
    (0x6f18_ecb0, 3),
    (0x6f18_eb80, 4),
    (0x6f18_eb40, 5),
    (0x6f18_edb0, 5),
    (0x6f18_ed70, 6),
];

/// 装载链槽 6 标量写值（`0x42c80000`；业务名＝沿留㊂）。
pub const LOAD_SLOT6_SCALAR: f32 = 100.0;

/// 常态源噪声站优先级（`0xbf800000` @`0x6f346966`）。
pub const SOURCE_NOISE_PRIORITY: f32 = -1.0;

/// 常态字段载体注册偏移表（static [G]：`+0x174/+0xfc/+0x12c/+0x144/+0x18c/+0x15c`）。
pub const NORMAL_FIELD_CARRIER_OFFSETS: [u32; 6] = [0x174, 0x0fc, 0x12c, 0x144, 0x18c, 0x15c];

/// record flags 位（`+0xd`）：bit2（0x4）＝已注册读门；bit1（0x2）＝分派位
/// （`vt[+4](0)` 或 `vt[+8]()`——精确分派语义未钉，本档按「有提供者→回调
/// 刷缓存」承载）。
pub const SLOT_FLAG_REGISTERED: u8 = 0x4;
pub const SLOT_FLAG_DISPATCH: u8 = 0x2;

// ===== §2 槽协议记录机（CAM-EV2 ⑵；static [F] 91 PASS 钉值域） =====

/// 场景槽提供者（注册站形状；引擎 cb 指针域的产品枚举承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SceneProvider {
    /// 清站形（`FUN_6f18ecb0(0,0,0)` / `FUN_6f18ed70(0,0,0)`——电影注册前置
    /// 清站 3+7 站）。
    None,
    /// 常态 Tick（`FUN_6f342020`，槽 3 优先级 0——Tick 本体即位置提供者；
    /// 逐帧积分＝CAM-EV 沿留㊀，缓存透传承载）。
    NormalTick,
    /// 常态源噪声站（`FUN_6f341f10`，槽 3 优先级 [`SOURCE_NOISE_PRIORITY`]）。
    NormalSourceNoise,
    /// 常态 FARZ 近门（`FUN_6f341ea0`，槽 6）。
    NormalFarzNearGate,
    /// 常态字段载体（`FUN_6f02f430`，槽 6，ctx=载体偏移）。
    NormalFieldCarrier { carrier_offset: u32 },
    /// 电影位置回调（`FUN_6f341d10`，槽 3）。
    CinematicPosition,
    /// 电影朝向回调（`FUN_6f341c70`，槽 4）。
    CinematicOrientation,
}

/// 场景槽记录（CAM-EV2 ⑵ record 布局：`+0xd` flags、`+0x10` cb、`+0x14` ctx、
/// `+0x18` 优先级（f32 打包 `movss`）、`+0x1c..` 读缓存）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneSlotRecord {
    pub flags: u8,
    pub provider: SceneProvider,
    pub priority: f32,
    /// 槽 3 读缓存（`FUN_6f18e700` 12B `record+0x1c..+0x28`）。
    pub cache_pos: [f32; 3],
    /// 槽 4 读缓存（`FUN_6f18e670` 36B `record+0x1c..+0x40`）。
    pub cache_orient: [f32; 9],
    /// 槽 6 标量缓存（`FUN_6f18ed50` 写站）。
    pub cache_scalar: f32,
}

impl Default for SceneSlotRecord {
    fn default() -> Self {
        Self {
            flags: 0,
            provider: SceneProvider::None,
            priority: 0.0,
            cache_pos: [0.0; 3],
            cache_orient: [0.0; 9],
            cache_scalar: 0.0,
        }
    }
}

/// 场景槽容器（ECX 容器域：`+0x10` 槽表基址、`+0x1c` 注册链头）。
///
/// **结构注记**：引擎每槽一 record（`record=[*[容器+0x10]+slot*4]` 直译）；
/// 常态槽 6 多站（载体 ×6＋FARZ）与槽 3 双站（Tick＋源噪声）的 record 池/链
/// 复用结构未逐字钉（CAM-EV2 ⑵ 只钉注册核写域＋优先级链比较谓词）——本档
/// 按「每槽活跃 provider（末注册胜）＋[`Self::chain_order`] 审计序」承载。
#[derive(Debug, Clone, Default)]
pub struct SceneSlotContainer {
    pub slots: [SceneSlotRecord; SCENE_SLOT_COUNT],
    /// 注册/清站审计序（`FUN_6f18ee20` 插入序——方向未钉按注册序承载，谓词
    /// `comiss [x+0x18]` 在场注记；含清站站序）。
    pub chain_order: Vec<(usize, f32)>,
}

impl SceneSlotContainer {
    /// 注册核 `FUN_6f18ecd0(cb, ctx, priority, slot)`：`record=[slots[slot]]`、
    /// `flags |= 0x4`（已注册门）、`+0x10/+0x14/+0x18` 装填→尾调链插入。
    pub fn register(&mut self, slot: usize, provider: SceneProvider, priority: f32) {
        let r = &mut self.slots[slot];
        r.flags |= SLOT_FLAG_REGISTERED;
        r.provider = provider;
        r.priority = priority;
        self.chain_order.push((slot, priority));
    }

    /// 清站（电影注册前置：`FUN_6f18ecb0(0,0,0)`×3＋`FUN_6f18ed70(0,0,0)`×7
    /// ＝静态 [G] 站计窗）。cb=0/ctx=0/优先级 0；flags 保持已注册位（清站只
    /// 覆写 cb 域——读门行为由 provider=None 承载）。
    pub fn clear_station(&mut self, slot: usize) {
        let r = &mut self.slots[slot];
        r.provider = SceneProvider::None;
        r.priority = 0.0;
        self.chain_order.push((slot, 0.0));
    }

    /// 槽 3 读原语（`FUN_6f18ea90`→`FUN_6f18e700(3,out)`）：已注册门→
    /// 有提供者→回调刷缓存（bit1 分派承载）→返回缓存。未注册＝`None`。
    pub fn read_position(
        &mut self,
        cam: &CinematicCameraState,
        d: &mut dyn SceneDomainRead,
    ) -> Option<[f32; 3]> {
        let r = &mut self.slots[SCENE_SLOT_POSITION];
        if r.flags & SLOT_FLAG_REGISTERED == 0 {
            return None;
        }
        match r.provider {
            SceneProvider::CinematicPosition => match cinematic_position_callback(cam, d) {
                Some(v) => r.cache_pos = v,
                // [cam+0x1cc]=1 支＝Pending（CAM-EV2 ⑷）——缓存透传不刷新。
                None => {}
            },
            // 其余提供者体面（Tick 逐帧积分/源噪声叠加）＝沿留域——缓存透传。
            _ => {}
        }
        Some(r.cache_pos)
    }

    /// 槽 4 读原语（`FUN_6f18ea30`→`FUN_6f18e670(4,out)` 36B）：门/分派同上。
    pub fn read_orientation(
        &mut self,
        cam: &CinematicCameraState,
        d: &mut dyn SceneDomainRead,
    ) -> Option<[f32; 9]> {
        let r = &mut self.slots[SCENE_SLOT_ORIENTATION];
        if r.flags & SLOT_FLAG_REGISTERED == 0 {
            return None;
        }
        if r.provider == SceneProvider::CinematicOrientation {
            r.cache_orient = cinematic_orientation_callback(cam, d);
        }
        Some(r.cache_orient)
    }

    /// 槽 3 写（`FUN_6f18e850(3,vec)`）。
    pub fn write_position(&mut self, v: [f32; 3]) {
        self.slots[SCENE_SLOT_POSITION].cache_pos = v;
    }

    /// 槽 4 写（`FUN_6f18e7f0(4,mat)` 36B；装载链薄壳 `FUN_6f18eb60(cam+0x60)`）。
    pub fn write_orientation(&mut self, m: [f32; 9]) {
        self.slots[SCENE_SLOT_ORIENTATION].cache_orient = m;
    }

    /// 槽 6 标量写（`FUN_6f18e7c0(6,&v)`；装载链薄壳 `FUN_6f18ed50`）。
    pub fn write_scalar(&mut self, v: f32) {
        self.slots[SCENE_SLOT_SCALAR].cache_scalar = v;
    }

    /// 掩码混合写（`FUN_6f18ec20(&vec, mask)`：读槽 3→按 mask 位逐分量
    /// 保留/替换→写槽 3；bit i=保留原分量、bit i=0 替换新分量——装载链
    /// mask=0 全替换调用形）。位语义（bit=1 保留）未逐站钉，按「mask 位
    /// 选择保留」承载＋注记；测试只钉 mask=0 全替换与 mask=全 1 全保留
    /// 两极形。
    pub fn write_position_masked(&mut self, v: [f32; 3], keep_mask: u32) {
        let cur = self.slots[SCENE_SLOT_POSITION].cache_pos;
        let mut out = v;
        for i in 0..3 {
            if keep_mask & (1 << i) != 0 {
                out[i] = cur[i];
            }
        }
        self.slots[SCENE_SLOT_POSITION].cache_pos = out;
    }
}

// ===== §3 CCameraWar3 场景交接域状态（CAM-EV2 ⑴ ③④/⑷⑸ 门域） =====

/// `CCameraWar3` 场景交接域（`+0x34/+0x38/+0x40/+0x44/+0x48/+0x50..+0x58/
/// +0x60..+0x80/+0x1cc`；ctor 清零形未证——构造显式供给 default_scene_obj）。
#[derive(Debug, Clone, PartialEq)]
pub struct CinematicCameraState {
    /// `+0x34` 活动相机场景对象柄（`None`=0）。
    pub active_scene_obj: Option<u32>,
    /// `+0x40` 默认相机场景对象柄（显式供给）。
    pub default_scene_obj: u32,
    /// `+0x38` 镜头模式（0=正常, 1=电影, 2=旋转）。
    pub mode: u32,
    /// `+0x44` 锁定目标单位（'+agl' 句柄域；0=无）。
    pub locked_unit: u32,
    /// `+0x48` 朝向跟随位。
    pub orient_follow: bool,
    /// `+0x50..+0x58` 控制器偏移 Vec3（V3：仅锁定跟随支施加）。
    pub controller_offset: [f32; 3],
    /// `+0x60..+0x80` 朝向矩阵 36B（朝向回调回退支透传源）。
    pub orientation_matrix: [f32; 9],
    /// `+0x1cc` pan-z 激活位（位置回调 z 通道门）。
    pub pan_with_z_active: bool,
    /// 尾站活动槽重申审计位（`FUN_6f347330` 尾站 `FUN_6f34f3a0`＋
    /// `FUN_6f0a2570(+0x34)`——产品侧计数承载）。
    pub mode_reassert_count: u32,
}

impl CinematicCameraState {
    /// 构造（默认场景对象显式供给；其余清零形）。
    pub fn new(default_scene_obj: u32) -> Self {
        Self {
            active_scene_obj: None,
            default_scene_obj,
            mode: 0,
            locked_unit: 0,
            orient_follow: false,
            controller_offset: [0.0; 3],
            orientation_matrix: [0.0; 9],
            pan_with_z_active: false,
            mode_reassert_count: 0,
        }
    }
}

// ===== §4 回调体真体（CAM-EV2 ⑷⑸；emu V2/V3 真字节域） =====

/// 场景域读面（回调体引擎依赖抽象——测试注入；CAM-W `ManagerDomainRead` 先例）。
pub trait SceneDomainRead {
    /// `FUN_6f03b720` 读 tween 目标（`FUN_6f03d790`：`0x7f800000` NaN 指数门＋
    /// `DAT_6fbb82bc+0x6c/+0x70` 软加＋z 基线 `DAT_6fbb81d4`=0——替身定值域）。
    fn tween_target(&mut self, out: &mut [f32; 3]);
    /// `FUN_6f666d50` 锁定单位位置（E-0254 事实D；camstate 先例直译）。
    fn locked_unit_position(&mut self, out: &mut [f32; 3]);
    /// `FUN_6f341a70` 边界投影（CAM-EV2 执行台替身＝恒等先例）。
    fn project_bounds(&mut self, p: &mut [f32; 3]);
    /// `FUN_6f03adf0` 载体读（zoffset `+0x1b4` 载体；替身定值 12.5 先例）。
    fn read_zoffset(&mut self) -> f32;
    /// `FUN_6f037810` '+agl' 句柄校验。
    fn validate_handle(&mut self, handle: u32) -> bool;
    /// 单位精灵槽 4 朝向读（`FUN_6f6a0d30`（`[unit+0x20]&1?0:[unit+0x28]`）→
    /// `FUN_6f0d0a10`→`FUN_6f18ea30` 链——锁定支注入形状）。
    fn unit_sprite_orientation(&mut self, out: &mut [f32; 9]);
    /// `FUN_6f03b630` 目标写回（V3 写捕获站）。
    fn write_target_back(&mut self, p: &[f32; 3]);
}

/// `FUN_6f341d10` 电影位置回调（emu V3 真字节：解锁管线＝目标透传＋
/// zoffset（x/y +0.0 零偏置逐位），偏移 `+0x50..+0x58` 仅锁定支施加——
/// 解锁不施加实跑证明）。
///
/// 返回 `Some(pos)`＝`[cam+0x1cc]=0` 支完成（含 `FUN_6f03b630` 写回）；
/// `None`＝`[cam+0x1cc]=1`（pan-z 激活）支＝emu 未跑结构化 Pending
/// （CAM-EV2 ⑷），不猜不写回。
pub fn cinematic_position_callback(
    state: &CinematicCameraState,
    d: &mut dyn SceneDomainRead,
) -> Option<[f32; 3]> {
    let mut target = [0.0f32; 3];
    if state.locked_unit == 0 {
        // 解锁支（V3 钉）：tween 目标读。
        d.tween_target(&mut target);
    } else if d.validate_handle(state.locked_unit) {
        // 锁定支（形状承载；偏移 +0x50..+0x58 仅本支施加）。
        d.locked_unit_position(&mut target);
        target[0] += state.controller_offset[0];
        target[1] += state.controller_offset[1];
        target[2] += state.controller_offset[2];
    } else {
        // 校验拒支：emu 未跑——合并 tween 目标支承载（结构化注记）。
        d.tween_target(&mut target);
    }
    // 边界投影（两支合流后，`FUN_6f341a70`）。
    d.project_bounds(&mut target);
    if state.pan_with_z_active {
        // [cam+0x1cc]=1 支＝Pending（不写回）。
        return None;
    }
    // [cam+0x1cc]=0 支（V3 真字节）：x/y +0.0 零偏置（照录）＋z += 载体读。
    target[0] += 0.0;
    target[1] += 0.0;
    target[2] += d.read_zoffset();
    d.write_target_back(&target);
    Some(target)
}

/// `FUN_6f341c70` 电影朝向回调（emu V2 真字节：回退支＝拷
/// `[cam+0x60..0x80]` 36B 逐字节矩阵透传——单位矩阵/Rz90° 两向量钉值）。
/// 锁定支（`+0x44≠0`∧校验∧`+0x48`）＝单位精灵槽 4 读注入形状。
pub fn cinematic_orientation_callback(
    state: &CinematicCameraState,
    d: &mut dyn SceneDomainRead,
) -> [f32; 9] {
    if state.locked_unit != 0 && d.validate_handle(state.locked_unit) && state.orient_follow {
        let mut m = [0.0f32; 9];
        d.unit_sprite_orientation(&mut m);
        return m;
    }
    // 回退支（V2 钉）：36B 逐字节透传。
    state.orientation_matrix
}

// ===== §5 模式机与提供者注册（CAM-EV2 ⑴⑤＋⑶；static [E][G] 站计窗） =====

/// 模式机结果（`FUN_6f347330`；其他模式值＝写回无注册臂——静态窗只钉
/// 1→电影/0,2→常态两支，其余值引擎臂未钉，写回承载＋注记）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraModeOutcome {
    /// `[cam+0x38]` 等值早退（`cmp eax,[esi+0x38]`）。
    Unchanged,
    /// 1→电影注册（`FUN_6f346730`：清站 3+7→位置槽 3＋朝向槽 4）。
    CinematicRegistered,
    /// 0/2→旧场景对象释放＋`+0x34=+0x40` 默认＋常态注册（`FUN_6f346850`）。
    NormalRestored,
    /// 其他值：写回无注册臂（臂体未钉——审计承载）。
    WrittenNoRegistration,
}

/// 模式机 `FUN_6f347330(mode)`：等值早退→写 `+0x38`→分派注册→尾站活动槽
/// 重申（审计计数）。
pub fn set_camera_mode(
    cam: &mut CinematicCameraState,
    slots: &mut SceneSlotContainer,
    assets: &mut dyn CinematicModelAsset,
    mode: u32,
) -> CameraModeOutcome {
    if cam.mode == mode {
        return CameraModeOutcome::Unchanged;
    }
    cam.mode = mode;
    let outcome = match mode {
        1 => {
            register_cinematic_providers(slots);
            CameraModeOutcome::CinematicRegistered
        }
        0 | 2 => {
            if let Some(old) = cam.active_scene_obj {
                if old != cam.default_scene_obj {
                    assets.release_scene_obj(old);
                }
            }
            cam.active_scene_obj = Some(cam.default_scene_obj);
            register_normal_providers(slots);
            CameraModeOutcome::NormalRestored
        }
        _ => CameraModeOutcome::WrittenNoRegistration,
    };
    // 尾站 `FUN_6f34f3a0`＋`FUN_6f0a2570(+0x34)` 活动相机槽重申（审计位）。
    cam.mode_reassert_count += 1;
    outcome
}

/// 常态提供者注册 `FUN_6f346850`（模式 0/2；static [G]：ecb0×2 站/ed70×7 站）：
/// 槽 3＝Tick（优先级 0）＋源噪声站（优先级 −1.0f）；槽 6＝字段载体 ×6
/// （`+0x174/+0xfc/+0x12c/+0x144/+0x18c/+0x15c`）＋FARZ 近门。
pub fn register_normal_providers(slots: &mut SceneSlotContainer) {
    slots.register(SCENE_SLOT_POSITION, SceneProvider::NormalTick, 0.0);
    slots.register(
        SCENE_SLOT_POSITION,
        SceneProvider::NormalSourceNoise,
        SOURCE_NOISE_PRIORITY,
    );
    for &off in &NORMAL_FIELD_CARRIER_OFFSETS {
        slots.register(
            SCENE_SLOT_SCALAR,
            SceneProvider::NormalFieldCarrier {
                carrier_offset: off,
            },
            0.0,
        );
    }
    slots.register(SCENE_SLOT_SCALAR, SceneProvider::NormalFarzNearGate, 0.0);
}

/// 电影提供者注册 `FUN_6f346730`（模式 1；static [G]：ecb0×3 站/ed70×7 站/
/// eb80×1；`FUN_6f341d10` 槽3／`FUN_6f341c70` 槽4 指针 imm @`0x6f346823`/
/// `0x6f34683e`）：清站（槽 3×3＋槽 6×7）→位置回调槽 3＋朝向回调槽 4。
pub fn register_cinematic_providers(slots: &mut SceneSlotContainer) {
    for _ in 0..3 {
        slots.clear_station(SCENE_SLOT_POSITION);
    }
    for _ in 0..7 {
        slots.clear_station(SCENE_SLOT_SCALAR);
    }
    slots.register(SCENE_SLOT_POSITION, SceneProvider::CinematicPosition, 0.0);
    slots.register(
        SCENE_SLOT_ORIENTATION,
        SceneProvider::CinematicOrientation,
        0.0,
    );
}

/// FARZ 近门（`FUN_6f341ea0`：双 `FUN_6f03adf0` 读；`farz < nearz+0.01` →
/// `nearz+0.01`）。
pub fn farz_near_gate(farz: f32, nearz: f32) -> f32 {
    if farz < nearz + 0.01 {
        nearz + 0.01
    } else {
        farz
    }
}

// ===== §6 SetCinematicCamera 装载链模型（CAM-EV2 ⑴；static [E] 13 站齐） =====

/// 精灵构造分派（`FUN_6f1850d0` ECX：0→`HSPRITEMINI`/非 0→`HSPRITEUBER`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpriteKind {
    Mini,
    Uber,
}

/// 装载链错误（失败支：`FUN_6f04f1a0` 释放＋`FUN_6f18cb00` 清理＋return）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CinematicLoadError {
    /// 模型装载失败（`FUN_6f186a90` 支）。
    ModelLoadFailed,
    /// 相机对象取失败（`FUN_6f185810` 返 0 支：idx 门/−1 哨兵拒/计数门）。
    CameraObjectUnavailable,
    /// 资产面 trait 拒（结构化）。
    AssetRejected,
}

/// 引擎资产面抽象（精灵/模型管理器/场景对象生命周期——headless 注入域）。
pub trait CinematicModelAsset {
    /// 建精灵＋装载模型＋状态变更（`FUN_6f1850d0`→`FUN_6f18e390` 惰建→
    /// `FUN_6f186a90`→`FUN_6f186590(1,0)`；返回模型柄）。
    fn load_model(&mut self, model: &str, sprite: SpriteKind) -> Result<u32, CinematicLoadError>;
    /// 取相机对象（`FUN_6f185810(sprite, idx)`：`[model+0x10c]` 计数门、
    /// `[model+0x110]+idx*4` 对象表 −1 哨兵拒、`[model+0x104]` 句柄表解析）。
    fn take_camera_object(&mut self, model: u32, idx: u32) -> Result<u32, CinematicLoadError>;
    /// 场景对象释放（`FUN_6f04f1a0`）。
    fn release_scene_obj(&mut self, obj: u32);
}

/// 装载链站序审计位（`FUN_6f345f40` 13 调用站的产品侧投影）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CinematicLoadStations {
    pub model_loaded: bool,
    pub camera_object_taken: bool,
    pub active_slot_swapped: bool,
    pub slot6_scalar_written: bool,
    pub slot3_masked_written: bool,
    pub slot4_orientation_written: bool,
    pub mode_switched: bool,
}

/// `FUN_6f345f40(model, idx)` 装载链模型：
/// ①建精灵＋装载（ECX 分派＝Mini 支——装载链调用形）；②取相机对象
/// （失败＝释放＋清理＋return）；③活动相机交换（旧 `+0x34`≠`+0x40` 且≠0→
/// 释放；`+0x34`=相机对象；`[CGameUI+0x140]` 活动槽旧柄释放新柄解析）；
/// ④场景变换初始化（槽 6 标量 100.0f／槽 3 掩码混合写 mask=0／槽 4 朝向：
/// 读 ROTATION 回卷→轴角 (0,0,1)→`cam+0x60`→槽 4 原语）；⑤模式机 (1)。
///
/// `rotation_rad`＝当前 ROTATION（`FUN_6f045740` 读面回卷 `wrap_angle_0_2pi`
/// 在本体内执行）；`current_target`＝槽 3 掩码混合写新值（mask=0 全替换）。
pub fn load_cinematic_camera(
    cam: &mut CinematicCameraState,
    slots: &mut SceneSlotContainer,
    cgameui_active_slot: &mut Option<u32>,
    model: &str,
    model_idx: u32,
    rotation_rad: f32,
    current_target: [f32; 3],
    assets: &mut dyn CinematicModelAsset,
) -> Result<CinematicLoadStations, CinematicLoadError> {
    let mut st = CinematicLoadStations {
        model_loaded: false,
        camera_object_taken: false,
        active_slot_swapped: false,
        slot6_scalar_written: false,
        slot3_masked_written: false,
        slot4_orientation_written: false,
        mode_switched: false,
    };
    // ①建精灵＋装载模型（Mini 支；失败＝模型管理器域报错）。
    let sprite = assets.load_model(model, SpriteKind::Mini)?;
    st.model_loaded = true;
    // ②取相机对象（idx 门在资产面；0/Err＝失败支：释放＋清理＋return）。
    let cam_obj = match assets.take_camera_object(sprite, model_idx) {
        Ok(o) if o != 0 => o,
        _ => {
            assets.release_scene_obj(sprite);
            return Err(CinematicLoadError::CameraObjectUnavailable);
        }
    };
    st.camera_object_taken = true;
    // ③活动相机交换（`+0x34`；旧柄≠默认且≠0→释放）＋`[CGameUI+0x140]` 槽。
    if let Some(old) = cam.active_scene_obj {
        if old != cam.default_scene_obj {
            assets.release_scene_obj(old);
        }
    }
    cam.active_scene_obj = Some(cam_obj);
    if let Some(old_ui) = *cgameui_active_slot {
        if old_ui != cam_obj {
            assets.release_scene_obj(old_ui);
        }
    }
    *cgameui_active_slot = Some(cam_obj);
    st.active_slot_swapped = true;
    // ④场景变换初始化：槽 6 标量（`FUN_6f18ed50(100.0f)`）；槽 3 掩码混合
    // （`FUN_6f18ec20(&当前目标, 0)`）；槽 4 朝向（回卷→轴角 (0,0,1)→
    // `cam+0x60`→`FUN_6f18eb60` 槽 4 原语）。
    slots.write_scalar(LOAD_SLOT6_SCALAR);
    st.slot6_scalar_written = true;
    slots.write_position_masked(current_target, 0);
    st.slot3_masked_written = true;
    let rot = wrap_angle_0_2pi(rotation_rad);
    // FUN_6f1a9320 体未逐字钉（档头 ④）——种子轴 (0,0,1) 同源形借用。
    let m = crate::camstate::tween_registry::axis_angle_matrix_seed_z(rot);
    cam.orientation_matrix = m;
    slots.write_orientation(m);
    st.slot4_orientation_written = true;
    // ⑤模式切换 `FUN_6f347330(1)`。
    let _ = set_camera_mode(cam, slots, assets, 1);
    st.mode_switched = true;
    Ok(st)
}

// ===== §7 CAMS 场景相机对象形状锚（CAM-EV2 ⑹；E-0235 刀5 引用不重证） =====

/// CAMS 场景相机对象运行期偏移锚（E-0235 刀5：`name[0x50]+pos+f32×3+target+
/// KCTR/KTTR/KCRL/KCVS` 键轨段；运行期对象 `pos@+0x50`/`target@+0x98`）。
///
/// **沿留㊀**：场景对象侧逐帧轨迹采样站（模型动画系统求值→槽 3/4 写方）
/// 未钉——键轨插值＝E-0302 采样族、时间轴＝E-0332 模型动画时钟，均引用
/// 不落码；本档只落偏移/键轨段名锚，采样执行不实现。
pub mod cams_scene_camera {
    /// 运行期相机对象 pos 域（E-0235 刀5）。
    pub const POS_OFFSET: u32 = 0x50;
    /// 运行期相机对象 target 域。
    pub const TARGET_OFFSET: u32 = 0x98;
    /// CAMS 键轨段 4CC 名（位置/目标/滚转/视场）。
    pub const KEY_TRACKS: [&str; 4] = ["KCTR", "KTTR", "KCRL", "KCVS"];
}
