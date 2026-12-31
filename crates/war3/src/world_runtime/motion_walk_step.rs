//! 单位行走步进原语（E-0250 增补六事实 AH／落码契约 C18；2026-12-01 B6 写码
//! 窗，纯消费零新取证）。
//!
//! asm 权威＝`evidence/summaries/e0250h-walk-asm.txt`（零桥 capstone 转录）；
//! 验收向量＝`e0250h-walk-emu.txt`（三场景逐帧位型）。引擎单位行走＝路径带
//! （CLrPath 族）每帧步进：帧更新 `FUN_6f1071d0`→簇更新 `FUN_6f1188a0`→
//! `FUN_6f1189a0`→**步进体 [`step_record`]**（`FUN_6f116ee0`）→
//! `FUN_6f118cc0`→**簇内限速 [`cluster_limit_install`]**
//! （`FUN_6f117d10`→装速 `FUN_6f11c570`）。全程不经发射分派，**零再施加**
//! （增补六事实 AK 两通道负结论；本模块不引用弹道核的施加族）。
//!
//! # 逐句（单成员簇；全在 provider 域＝世界÷32）
//!
//! 1. [`step_record`]（`FUN_6f116ee0`）：`|vel|=软开方(vx²+vy²)`→
//!    `rec.spd=(4e-7≤|vel|)?|vel|:0`→`rec.hdg=(rec.spd≠0)?角度(vel):P.facing`；
//!    `syn`/`pos=base+vel·syn`（库内 [`MotionProvider::syn`]／
//!    [`MotionProvider::resolve`]）；记录旗无 0x200000→[`step_body`]；
//!    `rec.spd=min(rec.spd,[P+0x88])`；记录旗（判定体返值→0x10000、路径层旗
//!    →0x20000、路径字节 +0x8b bit0→0x80000）。
//! 2. [`step_body`]（`FUN_6f11c320`）：到点判定 [`arrive_check`] 返 1→
//!    `spd=0`、`[P+0xd8]&=~0x10000`、清路径；`in_radius`→
//!    [`integrate_turn`]（gate=1）＋清路径；否则取瞄点（C24 接口：
//!    [`step_record_with_aim`] 接受路径层瞄点覆写，[`step_record`] 回退下单目标）
//!    →[`turn_diff`]→[`integrate_turn`]。
//! 3. [`arrive_check`]（`FUN_6f11b060`）：`d=aim−pos`、`dist`、
//!    `diff=fold(角度(d)−hdg)`、2e-7 冲零；`in_radius=[P+0xda]bit0 ∨
//!    radius≥dist`；返 `|diff|≤[0x6fb593cc]`（盘面 0.2——**增补六契约文字
//!    「返回 |diff|≥0.1」方向与数值均不符，勘正候选 30**；执行台调用计数
//!    `11cfd0=103/104` 佐证方向）。
//! 4. [`integrate_turn`]（`FUN_6f11cfd0`）：`gate==0 ∧ |diff|<[P+0xbc]`⇒
//!    `spd=软加(spd,[P+0xb4])` 否则 0；`|diff|≠0`⇒
//!    `hdg=软加(hdg,sign(diff)·min(|diff|,[P+0xb8]))`。累加基数是**当前速度
//!    向量的模**（经记录速度传入），不是上一帧标量。
//! 5. [`cluster_limit_install`]（`FUN_6f118cc0`→`FUN_6f117d10`）：
//!    `T=FLT_MAX`、逐记录 `T=min(T,rec.spd)`→[`install_speed`]：
//!    `[P+0xc0]=spd`、`[P+0xc4]=fold(hdg−P.facing)`（勘正候选 31）、
//!    `v=spd·(cos,sin)`（cos＝`FUN_6f0535a0`、sin＝`FUN_6f054090`——勘正候选
//!    29）、`delta=v−vel`、再锚定（`FUN_6f10bf30`，库内 `reanchor_accel`）；
//!    `spd≤0` 支 `P.facing` 归一化（`<0` 加 2π）。
//!
//! # 未闭（结构化登记，不猜不吞）
//!
//! - 记录旗 0x200000 支的步进变体 `FUN_6f11c4e0` 未转录→
//!   [`StepOut::variant_unclosed`]（单成员簇每帧起点清该旗，不可达）。
//! - `|hdg|≥2π` 的归一化 `FUN_6f053df0` 未转录→保持原值、
//!   [`WalkProvider::facing_mod_unclosed`] 置位。
//! - 簇旗 `K+0x6c≠0`（半径暂置 0.49）与 `K+0x80 bit9`（转向暂置 `K+0x74`＋
//!   `FUN_6f11d7b0`）两支、`K+0x80 bit11` 群组限速支、多成员簇各体（散布／
//!   质心／群组速度）未转录，不建模。
//! - 路径层记账（C24 瞄点来源接口已经 [`step_record_with_aim`] 开放；默认
//!   [`step_record`] 仍回退下单目标、未受阻 `gate=0`）：
//!   `FUN_6f114590`／`FUN_6f115320`／`FUN_6f115330`／`FUN_6f1152d0` 的路径
//!   记账与 `FUN_6f112230` 阻塞返码不在本模块。

use crate::script_runtime::jass_math::{soft_cos, soft_sin};

use super::motion_angle::{angle_of, PI, TWO_PI};
use super::motion_exec::{clamp_bits, ClockNode, MotionCells, MotionProvider};
use super::motion_values::{CE30_FLUSH_EPS_BITS, FLT_MAX_CELL_BITS};
use super::softfloat::{soft_add, soft_mul, soft_sqrt, soft_sub};

// ===== VA/常量锚（增补六事实 AF/AG/AH；只锚证据面） =====

/// 单成员每帧步进体。
pub const FN_STEP_RECORD: u32 = 0x6f11_6ee0;
/// 步进主体（到点判定／转向门／速度积分／路径层取瞄点）。
pub const FN_STEP_BODY: u32 = 0x6f11_c320;
/// 到点判定（距离≤到达半径 ∧ 朝向）。
pub const FN_ARRIVE_CHECK: u32 = 0x6f11_b060;
/// 转向差→(diff, gate)。
pub const FN_TURN_DIFF: u32 = 0x6f11_bd80;
/// 速度积分＋限速转向。
pub const FN_INTEGRATE_TURN: u32 = 0x6f11_cfd0;
/// 簇内限速（T=min(T,spd)→装速）。
pub const FN_CLUSTER_LIMIT: u32 = 0x6f11_7d10;
/// 簇→逐记录装速。
pub const FN_CLUSTER_INSTALL: u32 = 0x6f11_8cc0;
/// 装速：`[P+0xc0]=spd`；`vel=spd·(cos,sin)`；再锚定。
pub const FN_INSTALL_SPEED: u32 = 0x6f11_c570;
/// 角度回卷 `fold(x−y)`（栈参＝x、edx＝y；只折一次，±π 不动）。
pub const FN_FOLD_ANGLE: u32 = 0x6f11_fe70;
/// 向量角度（`acos(x/mag)` 经表查，值域 [0,2π)）。
pub const FN_ANGLE_VEC: u32 = 0x6f1b_6f70;
/// 软浮点 cos 核（体含象限 +1 相移；E-0269 `jass_math::soft_cos`）。
pub const FN_SOFT_COS: u32 = 0x6f05_35a0;
/// 软浮点 sin 核（E-0269 `jass_math::soft_sin`）。
pub const FN_SOFT_SIN: u32 = 0x6f05_4090;
/// provider 速度增量施加（＝再锚定＋delta）。
pub const FN_REAPPLY_ACCEL: u32 = 0x6f10_bf30;
/// `[P+0xd8] &= ~0x10000`（E-0261 伪码转储）。
pub const FN_FLAG_CLEAR_D8: u32 = 0x6f11_bcb0;
/// 清路径（调度器出队＋清 `C+0x88` bit25；R37 产物）。
pub const FN_PATH_CLEAR: u32 = 0x6f11_4f50;
/// SmartPosition vt+0x18 设速度（cap=accel=min(speed,[Agile+0x80])÷32）。
pub const FN_SET_SPEED: u32 = 0x6f03_f3e0;
/// 复位站（vt+0x50）。
pub const FN_RESET_STATION: u32 = 0x6f11_da90;
/// CPoPosCl 复位缺省（vt+0x0c：0.8／0.75／0.4／1.2）。
pub const FN_POS_RESET: u32 = 0x6f11_b1c0;
/// `|facing|≥2π` 归一化（**本体未转录**）。
pub const FN_FACING_MOD: u32 = 0x6f05_3df0;

/// `DAT_6fb5946c` 记录速度阈位型（＝4e-7；契约 C18 步 2；盘面 .data 静态值）。
pub const RECORD_SPEED_EPS_BITS: u32 = 0x34d6_bf95;
/// 记录速度阈 `DAT_6fb5946c`。
pub const RECORD_SPEED_EPS: f32 = f32::from_bits(RECORD_SPEED_EPS_BITS);
/// `DAT_6fb593cc` 到点朝向阈位型（＝0.2；**契约文字 0.1 不符——勘正候选 30**；
/// 盘面 .data 静态值 file+0xb57bcc，运行期写方未查）。
pub const ARRIVE_FACING_BITS: u32 = 0x3e4c_cccd;
/// 到点朝向阈 `DAT_6fb593cc`。
pub const ARRIVE_FACING: f32 = f32::from_bits(ARRIVE_FACING_BITS);
/// 角度差冲零阈位型＝`DAT_6fb59468`（2e-7；增补四事实U 同 cell）。
pub const DIFF_FLUSH_BITS: u32 = CE30_FLUSH_EPS_BITS;
/// 角度差冲零阈。
pub const DIFF_FLUSH: f32 = f32::from_bits(DIFF_FLUSH_BITS);
/// CPoPosCl 复位缺省：到达半径 `[P+0xb0]`（`DAT_6fb59408`＝0.8）。
pub const RESET_RADIUS: f32 = f32::from_bits(0x3f4c_cccd);
/// CPoPosCl 复位缺省：每帧速度增量 `[P+0xb4]`（`DAT_6fb59404`＝0.75）。
pub const RESET_ACCEL: f32 = f32::from_bits(0x3f40_0000);
/// CPoPosCl 复位缺省：最大转向 `[P+0xb8]`（`DAT_6fb593e0`＝0.4）。
pub const RESET_MAXTURN: f32 = f32::from_bits(0x3ecc_cccd);
/// CPoPosCl 复位缺省：角度门 `[P+0xbc]`（`DAT_6fb59414`＝1.2）。
pub const RESET_GATE: f32 = f32::from_bits(0x3f99_999a);
/// 到达半径下限 `DAT_6fb593e8`（0.49；`FUN_6f03d3e0` 的半径下限）。
pub const RADIUS_FLOOR: f32 = f32::from_bits(0x3efa_e148);

/// 记录旗：到达位（判定体返值）。
pub const REC_FLAG_ARRIVED: u32 = 0x0001_0000;
/// 记录旗：路径层旗（`FUN_6f112230` 返 3／4 且局部旗置）。
pub const REC_FLAG_PATH: u32 = 0x0002_0000;
/// 记录旗：路径字节 `+0x8b` bit0。
pub const REC_FLAG_PATH_BYTE: u32 = 0x0008_0000;
/// 记录旗：步进变体选择（走 `FUN_6f11c4e0`；每帧起点清）。
pub const REC_FLAG_VARIANT: u32 = 0x0020_0000;
/// provider 旗 `[P+0xd8]` bit16（到点／复位站清）。
pub const PROV_FLAG_D8_BIT16: u32 = 0x0001_0000;
/// 路径旗 `C+0x88` bit25（搜索等待位；`FUN_6f114f50` 清）。
pub const PATH_FLAG_WAITING: u32 = 0x0200_0000;
/// 路径旗 `C+0x88` bit20（复位站置）。
pub const PATH_FLAG_RESET: u32 = 0x0010_0000;

fn cells() -> MotionCells {
    MotionCells::default()
}

/// 时钟头快照（产品单钟承载：帧计数恒 0——帧差项不触发，速率未建模）。
fn node(now: f32) -> ClockNode {
    ClockNode {
        anchor: now,
        anchor_frame: 0,
        rate: 0.0,
    }
}

fn abs_bits(v: f32) -> f32 {
    f32::from_bits(v.to_bits() & 0x7fff_ffff)
}

/// 翻号位（asm `xor eax, 0x80000000`）。
fn flip_sign(v: f32) -> f32 {
    f32::from_bits(v.to_bits() ^ 0x8000_0000)
}

// ===== 角度回卷（FUN_6f11fe70，58 条） =====

/// `fold(x−y)`：`|d|≤π` 原值、`d>π` 减 2π、`d<−π` 加 2π——**只折一次，±π
/// 不动**。asm 实参角色：栈参＝x、edx＝y；体内先 `d=y−x`，`d≥0`（含无序）走
/// `d≤π ⇒ −d`／`2π−d`，`d<0` 走 `nd=−d`、`nd≤π ⇒ nd`／`−2π−d`。
pub fn fold_angle(x: f32, y: f32) -> f32 {
    let d = soft_sub(y, x);
    if 0.0 <= d {
        if d <= PI {
            flip_sign(d)
        } else {
            soft_sub(TWO_PI, d)
        }
    } else {
        let nd = flip_sign(d);
        if nd <= PI {
            nd
        } else {
            soft_sub(flip_sign(TWO_PI), d)
        }
    }
}

// ===== 状态 =====

/// 单位位置提供者（CPoPosCl；域＝世界÷32，原点＝地图矩形左下角）。契约 C18
/// 的 provider 状态：`{base, vel, anchor_t, anchor_f, facing, cap, accel,
/// radius, maxturn=0.4, gate=1.2}`；基点／速度／锚／cap 与 provider 族四体
/// （`FUN_6f10d790`／`6f03ebf0`／`6f10cb20`／`6f10ce30`）复用库内
/// [`MotionProvider`]（C5／C10 已验收；本链只调用不改）。
#[derive(Debug, Clone, PartialEq)]
pub struct WalkProvider {
    /// `+0x70` 锚时刻／`+0x74` 锚帧／`+0x78·+0x7c` 基点／`+0x80·+0x84` 速度／
    /// `+0x88` 速度上限（库内 provider 族）。
    pub core: MotionProvider,
    /// `+0x8c` 朝向。
    pub facing: f32,
    /// `+0x90` 碰撞半径（provider 域，E-0250 C32）。对象数据未解析时为 `None`。
    pub collision_radius: Option<f32>,
    /// `+0xb0` 到达半径（复位缺省 0.8）。
    pub radius: f32,
    /// `+0xb4` 每帧速度增量（复位缺省 0.75；设速度体写 cap 同值）。
    pub accel: f32,
    /// `+0xb8` 最大转向（复位缺省 0.4）。
    pub maxturn: f32,
    /// `+0xbc` 角度门（复位缺省 1.2）。
    pub gate: f32,
    /// `+0xc0` 当前速度标量（装速体写；复位站清）。
    pub speed_c0: f32,
    /// `+0xc4` 朝向差（装速体写 `fold(hdg−P.facing)`；复位站清）。
    pub facing_diff_c4: f32,
    /// `+0xd8` 旗（bit16＝到点／复位站清，`FUN_6f11bcb0`）。
    pub flags_d8: u32,
    /// `+0xda` 字节旗（bit0＝忽略到达距离；写方未证）。
    pub byte_da: u8,
    /// `FUN_6f053df0`（`|facing|≥2π` 归一化）未转录——该支被走到时置位，
    /// `facing` 保持原值（不猜算式）。
    pub facing_mod_unclosed: bool,
}

impl WalkProvider {
    /// CPoPosCl 复位缺省（`FUN_6f11b1c0`：0.8／0.75／0.4／1.2；`c0..cc` 零元；
    /// `d8` 零），基点＝放置位（provider 域），锚＝`now`。
    pub fn new_reset(base: [f32; 2], now: f32) -> Self {
        Self {
            core: MotionProvider::new(now, 0, base, [0.0, 0.0]),
            facing: 0.0,
            collision_radius: None,
            radius: RESET_RADIUS,
            accel: RESET_ACCEL,
            maxturn: RESET_MAXTURN,
            gate: RESET_GATE,
            speed_c0: 0.0,
            facing_diff_c4: 0.0,
            flags_d8: 0,
            byte_da: 0,
            facing_mod_unclosed: false,
        }
    }

    /// 速度向量（`+0x80·+0x84`）。
    pub fn vel(&self) -> [f32; 2] {
        self.core.vel
    }

    /// 基点（`+0x78·+0x7c`）。
    pub fn base(&self) -> [f32; 2] {
        self.core.pos
    }

    /// 锚时刻（`+0x70`）。
    pub fn anchor_t(&self) -> f32 {
        self.core.anchor
    }

    /// 速度上限（`+0x88`）。
    pub fn cap(&self) -> f32 {
        self.core.cap_88
    }

    /// provider 现位 `pos(v)`＝`base+vel·v`，`v=syn=now−anchor_t`（`FUN_6f10d790`
    /// →`FUN_6f03ebf0`；1e-4 冲零门在库内 `syn`）。
    pub fn position_at(&self, now: f32) -> [f32; 2] {
        let syn = self.core.syn(&node(now), &cells());
        self.core.resolve(syn)
    }

    /// 设速度 `FUN_6f03f3e0`（SmartPosition vt+0x18；`FUN_6f03d3e0` 头段同式）：
    /// `cap=accel=flush÷32(min(speed,[Agile+0x80]))`——`FUN_6f10c690` 写
    /// `[P+0x88]`（`|v|>cap` 时零增量再锚定→随后由 ce30 超限支缩放）、
    /// `FUN_6f11d6b0` 写 `[P+0xb4]`。`agile_cap`＝`[Agile+0x80]`（未供给＝
    /// 不钳）。
    pub fn set_speed(&mut self, speed: f32, agile_cap: Option<f32>, now: f32) {
        let v = match agile_cap {
            // comiss speed,[Agile+0x80]; cmova → speed>cap（有序）取 cap。
            Some(c) if speed > c => c,
            _ => speed,
        };
        let cap = clamp_bits(v);
        let node = node(now);
        self.core.set_cap_6c690(cap, &node, &cells());
        self.core.writes.clear();
        self.accel = cap;
    }

    /// 写到达半径 `FUN_6f11d7f0`（`[P+0xb0]`）。
    pub fn set_radius(&mut self, radius: f32) {
        self.radius = radius;
    }

    /// 复位站 `FUN_6f11da90(P,1,0,0,0,0,0)` 的 provider 可见面：`FUN_6f11bcb0`
    /// 清 `[P+0xd8]` bit16→`FUN_6f10bf30(P,{零元−vel},1)`（再锚定＋速度清零）→
    /// `[P+0xc4]`／`[P+0xc0]`←零元。路径侧（`FUN_6f11d6f0` 解簇句柄、
    /// `FUN_6f114f50` 清路径、`C+0x88|=0x100000`）由运行时
    /// （[`super::motion_walk::UnitWalkRuntime::reset_station`]）承载；
    /// `FUN_6f1152d0(C,{cell 6fbc6744 ×2},0)` 的目标写值未在库，不落。
    pub fn reset_station(&mut self, now: f32) {
        self.flags_d8 &= !PROV_FLAG_D8_BIT16;
        let d = [
            soft_sub(0.0, self.core.vel[0]),
            soft_sub(0.0, self.core.vel[1]),
        ];
        self.core.reanchor_accel(d, true, &node(now), &cells());
        self.core.writes.clear();
        self.speed_c0 = 0.0;
        self.facing_diff_c4 = 0.0;
    }
}

/// 簇记录（CPrCluster 记录，步 0x2c）：`+0x18/+0x1c` 瞄点、`+0x20` 速度标量、
/// `+0x24` 朝向、`+0x28` 旗（provider 域）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WalkRecord {
    /// 瞄点 `+0x18/+0x1c`（下单目标；路径层未还原前的唯一来源）。
    pub aim: [f32; 2],
    /// 速度标量 `+0x20`。
    pub spd: f32,
    /// 朝向 `+0x24`。
    pub hdg: f32,
    /// 旗 `+0x28`。
    pub flags: u32,
}

/// 路径（CLrPath）的行走链可见面——只承接到点判定与记录旗读写的几位；航点
/// 数组 A／前视数组 B／周期重算属寻路层（C23，阻塞不落）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WalkPath {
    /// 旗 `C+0x88`（bit25＝搜索等待位，`FUN_6f114f50` 清；bit20 复位站置）。
    pub flags_88: u32,
    /// 字节 `C+0x8a` 低四位（移动类型；写方＝数据装载）。
    pub byte_8a: u8,
    /// 字节 `C+0x8b`（bit0→记录旗 0x80000；写方未证）。
    pub byte_8b: u8,
}

impl WalkPath {
    /// 清路径 `FUN_6f114f50`（R37 产物：按移动类型选调度器出队＋清 `C+0x88`
    /// bit25）——调度队列为空时唯一可见效果即清该位。
    pub fn clear_search(&mut self) {
        self.flags_88 &= !PATH_FLAG_WAITING;
    }

    /// `FUN_6f11c4e0` 之外的步进主体不清航点数组：到点帧 B 计数仍为 1（执行台
    /// 帧 103 行），数组清空发生在下一帧的清簇（`FUN_6f116110`→CLrPath vt+0x10）。
    pub fn reset(&mut self) {
        self.flags_88 = 0;
    }
}

/// 一步的结局（`FUN_6f116ee0` 的三个出参：判定体返值／in_radius／路径层旗）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StepOut {
    /// 判定体返值（记录旗 0x10000 的来源）。
    pub arrived: bool,
    /// 入半径（`[P+0xda]` bit0 或 `radius≥dist`）。
    pub in_radius: bool,
    /// 路径层旗（记录旗 0x20000 的来源；路径层未还原＝恒 false）。
    pub path_flag: bool,
    /// 记录旗 0x200000 支（变体 `FUN_6f11c4e0` 未转录）被走到——状态未步进。
    pub variant_unclosed: bool,
}

// ===== 到点判定（FUN_6f11b060，93 条） =====

/// 到点判定 `FUN_6f11b060(P,&pos,&hdg,&radius,&aim,&diff,&in_radius)`。返回
/// `(判定体返值≠0, in_radius, diff)`：
///
/// - `d=aim−pos`、`dist=软开方(d·d)`、`dir=角度(d)`、`diff=fold(dir−hdg)`、
///   `diff=(2e-7≤|diff|)?diff:0`；
/// - `in_radius`＝`[P+0xda]` bit0 置 或 `radius≥dist`（COMISS/JAE 正向式，NaN
///   两支皆不入）；未入半径→返 0；
/// - 返 `阈≥|diff|`——阈＝`[0x6fb593cc]`（盘面 0x2）。**asm 0x6f11b155..
///   0x6f11b169：`comiss [0x6fb593cc],|diff|; jb →返 0`＝`|diff|≤阈` 才返 1**；
///   增补六契约文字「返回 |diff|≥0.1」方向与数值均不符（勘正候选 30）。
pub fn arrive_check(p: &WalkProvider, pos: [f32; 2], hdg: f32, aim: [f32; 2]) -> (bool, bool, f32) {
    let dx = soft_sub(aim[0], pos[0]);
    let dy = soft_sub(aim[1], pos[1]);
    let dist = soft_sqrt(soft_add(soft_mul(dx, dx), soft_mul(dy, dy)));
    let dir = angle_of(dx, dy, dist, 0.0);
    let diff = flush_diff(fold_angle(dir, hdg));
    // [P+0xda] bit0 → 恒入半径；否则 comiss radius,dist; jae（NaN 不入）。
    let in_radius = p.byte_da & 1 != 0 || p.radius >= dist;
    if !in_radius {
        return (false, false, diff);
    }
    // comiss 阈,|diff|; jb → 返 0：阈<|diff|（有序）或无序；否则返 1。
    (ARRIVE_FACING >= abs_bits(diff), true, diff)
}

/// 角度差冲零：`comiss 2e-7,|diff−零元|; cmovbe`——`2e-7≤|diff|`（含无序）取
/// `diff−零元`，否则零元。
fn flush_diff(diff: f32) -> f32 {
    let d = soft_sub(diff, 0.0);
    if DIFF_FLUSH > abs_bits(d) {
        0.0
    } else {
        d
    }
}

// ===== 转向差（FUN_6f11bd80，55 条） =====

/// 转向差 `FUN_6f11bd80(&delta,&hdg)`＝`fold(角度(delta)−hdg)`，2e-7 冲零
/// （`angle_of` 的传入模长＝`|delta|` 软开方）。
pub fn turn_diff(delta: [f32; 2], hdg: f32) -> f32 {
    let mag = soft_sqrt(soft_add(
        soft_mul(delta[0], delta[0]),
        soft_mul(delta[1], delta[1]),
    ));
    let dir = angle_of(delta[0], delta[1], mag, 0.0);
    flush_diff(fold_angle(dir, hdg))
}

// ===== 速度积分＋限速转向（FUN_6f11cfd0，61 条） =====

/// `FUN_6f11cfd0(P,&spd,&hdg,&diff,gate)`：
///
/// - `gate==0 ∧ |diff|<[P+0xbc]`（COMISS/JAE 正向式，NaN 走累加）⇒
///   `spd=软加(spd,[P+0xb4])`，否则 `spd=0`；
/// - `|diff|≠0`（有序相等才不转）⇒ `step=min(|diff|,[P+0xb8])`、`diff<0`（COMISS
///   零元,diff 的 JBE 补集）翻号、`hdg=软加(hdg,step)`。
///
/// 累加基数是**当前速度向量的模**（调用方传入的记录速度），不是上一帧标量。
pub fn integrate_turn(p: &WalkProvider, spd: f32, hdg: f32, diff: f32, gate: bool) -> (f32, f32) {
    let abs_diff = abs_bits(diff);
    let spd = if !gate && !(abs_diff >= p.gate) {
        soft_add(spd, p.accel)
    } else {
        0.0
    };
    if abs_diff == 0.0 {
        return (spd, hdg);
    }
    // comiss maxturn,|diff|; cmovbe → maxturn≤|diff|（含无序）取 maxturn。
    let step = if !(p.maxturn > abs_diff) {
        p.maxturn
    } else {
        abs_diff
    };
    // comiss 零元,diff; jbe（零元≤diff 或无序）取正；否则翻号位。
    let step = if !(0.0 > diff) { step } else { flip_sign(step) };
    (spd, soft_add(hdg, step))
}

// ===== 装速（FUN_6f11c570，130 条） =====

/// 装速 `FUN_6f11c570(P,&spd,&hdg)`：
///
/// - `[P+0xc0]=spd`；`[P+0xc4]=fold(hdg−P.facing)`（栈参＝`&hdg`＝x、edx＝
///   `&P.facing`＝y——事实AH「`[P+0x8c]−facing`」符号相反，勘正候选 31）；
/// - `spd>零元`（COMISS/JBE 正向式，NaN 走零支）：`s=FUN_6f054090(hdg)`（sin）、
///   `c=FUN_6f0535a0(hdg)`（cos）、`delta={spd·c−vel.x, spd·s−vel.y}`；否则
///   `delta={零元−vel}`；
/// - `FUN_6f10bf30(P,&delta,1)`＝再锚定（`base=pos(now)`、锚＝now）＋
///   `vel+=delta`（库内 `reanchor_accel`；ce30 的冲零／超上限缩放随同）；
/// - 零支尾：`P.facing←hdg` 归一化——`|hdg|≥2π` 调 `FUN_6f053df0`（**未转录**：
///   保持原值并置 [`WalkProvider::facing_mod_unclosed`]）、`hdg<零元` 加 2π。
pub fn install_speed(p: &mut WalkProvider, spd: f32, hdg: f32, now: f32) {
    p.speed_c0 = spd;
    p.facing_diff_c4 = fold_angle(hdg, p.facing);
    let delta = if spd > 0.0 {
        let s = soft_sin(hdg);
        let c = soft_cos(hdg);
        [
            soft_sub(soft_mul(spd, c), p.core.vel[0]),
            soft_sub(soft_mul(spd, s), p.core.vel[1]),
        ]
    } else {
        [soft_sub(0.0, p.core.vel[0]), soft_sub(0.0, p.core.vel[1])]
    };
    p.core.reanchor_accel(delta, true, &node(now), &cells());
    p.core.writes.clear();
    if spd > 0.0 {
        return;
    }
    let mut facing = hdg;
    // comiss |facing|,2π; jb 跳过：|facing|≥2π（有序）走 FUN_6f053df0。
    if abs_bits(facing) >= TWO_PI {
        p.facing_mod_unclosed = true;
    }
    // comiss 零元,facing; jbe 跳过：facing<零元 加 2π。
    if 0.0 > facing {
        facing = soft_add(facing, TWO_PI);
    }
    p.facing = facing;
}

/// 簇内限速＋装速（`FUN_6f118cc0`→逐记录 `FUN_6f117d10`）：无群组时
/// `T=FLT_MAX`（`[0x6fb59478]`），每记录 `T=min(T,rec.spd)`（`comiss T,spd;
/// cmova`——NaN 保 T）后 `FUN_6f11c570(P,&T,&rec.hdg)`。单成员簇＝
/// `T=rec.spd`。
pub fn cluster_limit_install(p: &mut WalkProvider, rec: &WalkRecord, now: f32) {
    let t = f32::from_bits(FLT_MAX_CELL_BITS);
    let t = if t > rec.spd { rec.spd } else { t };
    install_speed(p, t, rec.hdg, now);
}

// ===== 步进主体（FUN_6f11c320，155 条） =====

/// 步进主体 `FUN_6f11c320(P,&pos,&rec.aim,&rec.spd,&rec.hdg,&o1,&o2,&o3,dt,0)`：
///
/// - 判定体返 1→`rec.spd=0`、`FUN_6f11bcb0`（`[P+0xd8]&=~0x10000`）、清路径
///   （`FUN_6f114f50`）返回；
/// - `in_radius`→[`integrate_turn`]（gate=1）＋清路径返回；
/// - 否则取瞄点（**路径层接口＝C23 阻塞**：`FUN_6f112230` 未还原——瞄点恒＝
///   下单目标 `rec.aim`、返 0＝未受阻 ⇒ gate=0）→`delta=aim'−pos`→
///   [`turn_diff`]→[`integrate_turn`]。`FUN_6f114590`／`FUN_6f115320`／
///   `FUN_6f115330`／`FUN_6f1152d0` 的路径记账不在本模块。
fn step_body(
    p: &mut WalkProvider,
    pos: [f32; 2],
    rec: &mut WalkRecord,
    path: &mut WalkPath,
    aim_override: Option<[f32; 2]>,
) -> StepOut {
    let (arrived, in_radius, diff) = arrive_check(p, pos, rec.hdg, rec.aim);
    if arrived {
        rec.spd = 0.0;
        p.flags_d8 &= !PROV_FLAG_D8_BIT16;
        path.clear_search();
        return StepOut {
            arrived: true,
            in_radius,
            ..StepOut::default()
        };
    }
    if in_radius {
        let (spd, hdg) = integrate_turn(p, rec.spd, rec.hdg, diff, true);
        rec.spd = spd;
        rec.hdg = hdg;
        path.clear_search();
        return StepOut {
            in_radius: true,
            ..StepOut::default()
        };
    }
    let aim = aim_override.unwrap_or(rec.aim);
    let delta = [soft_sub(aim[0], pos[0]), soft_sub(aim[1], pos[1])];
    let diff = turn_diff(delta, rec.hdg);
    let (spd, hdg) = integrate_turn(p, rec.spd, rec.hdg, diff, false);
    rec.spd = spd;
    rec.hdg = hdg;
    StepOut::default()
}

// ===== 步进体（FUN_6f116ee0，186 条） =====

/// 步进体 `FUN_6f116ee0(K,&rec,dt)`（单成员簇；瞄点回退＝下单目标 `rec.aim`）。
pub fn step_record(
    p: &mut WalkProvider,
    rec: &mut WalkRecord,
    path: &mut WalkPath,
    now: f32,
    dt: f32,
) -> StepOut {
    step_record_with_aim(p, rec, path, None, now, dt)
}

/// 步进体 `FUN_6f116ee0(K,&rec,dt)`（开放 C24 瞄点供给接口 `aim_override`）：
///
/// 1. `|vel|=软开方(vx²+vy²)`→`rec.spd=(4e-7≤|vel|)?|vel|:0`→
///    `rec.hdg=(rec.spd≠0)?角度(vel):P.facing`（记录朝向初值＝当前速度向量的
///    角度）；
/// 2. `syn=now−anchor_t`、`pos=base+vel·syn`；记录旗无 0x200000→[`step_body`]
///    （到点判定仍对下单目标 `rec.aim`，转向与积分按 C24 瞄点 `aim_override.unwrap_or(rec.aim)`）；
/// 3. `rec.spd=min(rec.spd,[P+0x88])`（NaN 不钳）；
/// 4. 记录旗：判定体返值→0x10000（否则清）、路径层旗→0x20000、路径字节
///    `+0x8b` bit0→0x80000（否则清）。
///
/// 簇旗 `K+0x6c≠0`（半径暂置 0.49）与 `K+0x80 bit9`（转向暂置 `K+0x74`＋
/// `FUN_6f11d7b0`）两支未转录，不建模。
pub fn step_record_with_aim(
    p: &mut WalkProvider,
    rec: &mut WalkRecord,
    path: &mut WalkPath,
    aim_override: Option<[f32; 2]>,
    now: f32,
    _dt: f32,
) -> StepOut {
    let (vx, vy) = (p.core.vel[0], p.core.vel[1]);
    let mag = soft_sqrt(soft_add(soft_mul(vx, vx), soft_mul(vy, vy)));
    // comiss 4e-7,|mag−零元|; cmovbe → 4e-7≤|·|（含无序）取 mag，否则零元。
    rec.spd = if RECORD_SPEED_EPS > abs_bits(soft_sub(mag, 0.0)) {
        0.0
    } else {
        mag
    };
    // ucomiss rec.spd,零元; lahf; test ah,0x44; jp：不等（含无序）取角度，相等取 P.facing。
    rec.hdg = if rec.spd == 0.0 {
        p.facing
    } else {
        angle_of(vx, vy, rec.spd, 0.0)
    };
    let mut out = StepOut::default();
    if rec.flags & REC_FLAG_VARIANT == 0 {
        let syn = p.core.syn(&node(now), &cells());
        let pos = p.core.resolve(syn);
        out = step_body(p, pos, rec, path, aim_override);
        // comiss rec.spd,cap; jbe 保持（NaN 不钳）。
        if rec.spd > p.core.cap_88 {
            rec.spd = p.core.cap_88;
        }
    } else {
        out.variant_unclosed = true;
    }
    if out.path_flag {
        rec.flags |= REC_FLAG_PATH;
    }
    if out.arrived {
        rec.flags |= REC_FLAG_ARRIVED;
    } else {
        rec.flags &= !REC_FLAG_ARRIVED;
    }
    if path.byte_8b & 1 != 0 {
        rec.flags |= REC_FLAG_PATH_BYTE;
    } else {
        rec.flags &= !REC_FLAG_PATH_BYTE;
    }
    out
}
