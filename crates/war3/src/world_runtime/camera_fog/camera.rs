//! E-0323 C2：`CCameraWar3` 状态机（10 字段钳位/度入弧出/回卷与怪癖/补间门/噪声/Pan/Reset/锁定）。
//!
//! CAM-TICK 2026-12-12 消费扩展（CAM-EV3 ①③④⑤＋CAM-EV ⑻–⑽）：噪声发生
//! 器走值态实例化与逐帧推进、渲染读面（rotate 合成→边界钳制→噪声偏移，
//! 基线每帧重导出非累积）、`SetCameraRotateMode` 按 CAM-EV3 ③ 定谳重构
//! （rate/duration/角清零/双偏移捕获）。CAM-RIDE 2026-12-12：九点地形 z
//! 采样接线（e0323 增补节 ⑤ out.z=Σw·h/Σw——采样器/权重/格步=显式输入域，
//! 地形面经 chain setter 供给）。沿留：eye 侧旋转合成应用站、⑿ RNG 词流、
//! 边界仿射两段、九点权重带运行期值、钳层差异（原版=提交站施加，本域=
//! 读面施加）。

use super::noise::NoiseGenerator;

/// 原版板载浮点常量（E-0323 静态摘要 Q2）。
pub const PI_F32: f32 = core::f32::consts::PI;
pub const TWO_PI_F32: f32 = core::f32::consts::TAU;
pub const DUR_EPS: f32 = 0.001_f32;
pub const SMOOTH_MAX: f32 = 10.0_f32;
pub const PAN_SPEED: f32 = 3000.0_f32;
pub const SOURCE_NOISE_EPS: f32 = 2.384_185_8e-7_f32; // 0x6f95a884
pub const TARGET_NOISE_EPS: f32 = 2.0e-7_f32; // 0x6fb59468

/// `ResetToGameCamera` 6 档缩放距离与仰角表（度；E-0323 ②）。
pub const RESET_ZOOM_DISTANCES: [f32; 6] = [1650.0, 1600.0, 1500.0, 1400.0, 1275.0, 1200.0];
pub const RESET_ZOOM_AOA_DEG: [f32; 6] = [304.0, 311.0, 318.0, 325.0, 332.0, 335.0];
pub const RESET_ROTATION_PRESETS_DEG: [f32; 3] = [90.0, 20.0, 160.0];

/// `FUN_6f045760`：严格回卷到 `[0, 2π)`（真字节 A3.3 / A3.4）。
pub fn wrap_angle_0_2pi(mut x: f32) -> f32 {
    if !x.is_finite() {
        return 0.0;
    }
    x %= TWO_PI_F32;
    if x < 0.0 {
        x += TWO_PI_F32;
    }
    if x >= TWO_PI_F32 {
        x -= TWO_PI_F32;
    }
    x
}

/// `FUN_6f3426a0` 原版怪癖（K-3 / A3.1–A3.2）：
/// `comiss x, -2π; jb wrap; comiss x, +2π; jb wrap; ret x` ——
/// `x < -2π` 会回卷（加 `2π` 倍数），但 `x >= +2π` 原样返回不回卷。
pub fn wrap_angle_6f3426a0_quirk(x: f32) -> f32 {
    if x >= TWO_PI_F32 {
        return x;
    }
    if x < -TWO_PI_F32 {
        let mut v = x;
        while v < -TWO_PI_F32 {
            v += TWO_PI_F32;
        }
        return v;
    }
    x
}

/// `FUN_6f11fe70(cur, tgt)`：`[-π, π]` 最短弧角差（A3.5 / A3.6）。
pub fn shortest_arc_diff(cur: f32, tgt: f32) -> f32 {
    let mut d = wrap_angle_0_2pi(tgt) - wrap_angle_0_2pi(cur);
    if d > PI_F32 {
        d -= TWO_PI_F32;
    } else if d < -PI_F32 {
        d += TWO_PI_F32;
    }
    d
}

/// 10 字段是否为角度字段（`2 AOA`, `3 FOV`, `4 ROLL`, `5 ROTATION`, `9 LISTENER_AOA`）。
pub const fn is_angle_field(field: u32) -> bool {
    matches!(field, 2 | 3 | 4 | 5 | 9)
}

/// 10 字段钳位界（`FUN_6f3428e0`；角度字段以弧度计）。
pub fn clamp_camera_field(field: u32, val: f32) -> f32 {
    match field {
        0 | 1 | 8 => val.clamp(100.0, 10000.0),
        3 => val.clamp(20.0 * PI_F32 / 180.0, 120.0 * PI_F32 / 180.0),
        6 => val.clamp(-4096.0, 4096.0),
        7 => val.clamp(0.0, 100.0),
        9 => val.clamp(0.0, PI_F32 * 0.5),
        2 | 4 | 5 => val, // [-inf, +inf]
        _ => val,
    }
}

/// 噪声通道状态（Source `+0x31c..+0x400` / Target `+0x1e4..+0x2c8`）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CameraNoiseState {
    pub enabled: bool,
    pub vert_only: bool,
    /// `mag × (-1, +0.25, -0.25, +1)`（对应 `+0x3c4/+0x3c8/+0x3d4/+0x3d8` 或 `+0x28c/+0x290/+0x29c/+0x2a0`）。
    pub mag_scaled: [f32; 4],
    /// `vel × (0.8, 1.0, 0.01, 0.01)`（对应 `+0x3f4/+0x3f8/+0x3fc/+0x400` 或 `+0x2bc/+0x2c0/+0x2c4/+0x2c8`）。
    pub vel_scaled: [f32; 4],
}

/// 字段补间记录（`FUN_6f341600(field, dur, rate)`，A4.4–A4.6 / A4.9；
/// CAM-EV ⑴ 定谳：rate=Δ/dur 真字节除法、dur 原值透传无 abs 无钳、
/// 负时长 ⇒ rate 反号=反向步进语义非立即结束）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraFieldTween {
    pub field: u32,
    pub duration: f32,
    pub rate: f32,
    /// 已推进秒数（`step_tweens` 累计；到达判定 `elapsed >= |duration|`——
    /// CAM-TWEEN 2026-12-12 消费面。原版 live 键=帧计数（⑷ 槽 +0x44），
    /// delta 的精确帧位=沿留㊀——本域=显式 dt 输入非引擎语义断言）。
    pub elapsed: f32,
}

/// Pan 调用记录（A5.6 / Pan 族）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraPanEvent {
    pub timed: bool,
    pub x: f32,
    pub y: f32,
    pub duration: f32,
    pub z_offset: Option<f32>,
}

/// 边界钳制域（CAM-EV3 ⑤＝`FUN_6f341a70` 四界钳制段定谳消费：
/// x=`[cam+0x4d0]` 下/`[+0x4d8]` 上、y=`[cam+0x4cc]` 下/`[+0x4d4]` 上）。
/// **显式状态输入**——四界当前值=CCameraWar3 记录级运行期事实，静态只钉
/// 结构（增补沿留㊅）；`None`=不钳（未装配时渲染面零扰动）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraBoundary {
    pub x_min: f32,
    pub x_max: f32,
    pub y_min: f32,
    pub y_max: f32,
}

/// 地面 z 采样器形（九点核采样站 `FUN_6f76fab0` 的产品承接签名：世界
/// (x,y)→地面高度；采样点序/权重/格步=显式输入域）。
pub type GroundZFn = dyn Fn(f32, f32) -> f32 + Send + Sync;

/// 采样器载体（Debug/Clone 承载形——`Arc<dyn Fn>` 无 Debug；显示形=无状态
/// 载体注记，不泄露采样器内部）。
#[derive(Clone)]
pub struct GroundZSampler(pub std::sync::Arc<GroundZFn>);
impl std::fmt::Debug for GroundZSampler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("GroundZSampler(<fn>)")
    }
}

/// 九点核 (dx,dy) 偏移序（e0323 增补节 ⑤ 钉：除 3=魔数 0xaaaaaaab+shr 1
/// 的循环展开序）。
pub const GROUND_SAMPLE_OFFSETS: [(f32, f32); 9] = [
    (1.0, 1.0),
    (0.0, 1.0),
    (-1.0, 1.0),
    (1.0, 0.0),
    (0.0, 0.0),
    (-1.0, 0.0),
    (1.0, -1.0),
    (0.0, -1.0),
    (-1.0, -1.0),
];

/// 旋转模式参数（`SetCameraRotateMode`，mode = 2；CAM-EV3 ③ 定谳重构：
/// JASS arg3=角速率 rad/s（+0x4ac 补间推进源）、arg4=duration 且 arg4>0
/// 才建补间；调用时角载体清 0（`FUN_6f045720(0.0f)`）、捕获双偏移
/// （(target−center)→+0x494＝Tick 合成用、(eye−center)→+0x4a0））。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraRotateModeState {
    pub center_x: f32,
    pub center_y: f32,
    /// 角速率（rad/s；原 `sweep_rad` 字段名按 CAM-EV3 ③ 语义勘正）。
    pub rate_rad_per_sec: f32,
    pub duration: f32,
    /// 补间进度秒（到达判定域；帧位=显式 dt 输入非引擎断言）。
    pub elapsed: f32,
    /// `+0x4ac` 旋转角载体（调用时清 0；推进=软加不回卷，读面回卷）。
    pub angle_rad: f32,
    /// 捕获偏移（CAM-EV3 ③：FUN_6f345c80 (target−center)→+0x494）。
    pub target_offset: [f32; 3],
    /// 捕获偏移（(eye−center)→+0x4a0；Tick eye 侧合成应用站未逐句＝沿留）。
    pub eye_offset: [f32; 3],
}

/// `CCameraWar3` 状态机（`CGameUI+0x254`）。
#[derive(Debug, Clone)]
pub struct CameraState {
    /// 10 字段值（0..9；角字段存弧度）。
    pub fields: [f32; 10],
    /// `+0x20` 缩放档（0..5）、`+0x24` 旋转预设档（0..2）。
    pub zoom_step: u32,
    pub rotation_preset: u32,
    /// `+0x38` 镜头模式（0=正常, 1=电影镜头, 2=旋转模式）。
    pub mode: u32,
    /// `+0x44` 锁定目标单位、`+0x48` 朝向跟随位、`+0x4c` 控制器标志、`+0x50..+0x58` 偏移。
    pub locked_unit: i32,
    pub orient_follow: bool,
    pub controller_active: bool,
    pub controller_offset: [f32; 3],
    /// `+0x5c` 电影镜头模型名。
    pub cinematic_model: Option<String>,
    /// `+0x1a4` 目标点坐标（`target Vec3`）与 `+0x1cc` pan-with-z 激活标志。
    pub target_pos: [f32; 3],
    pub pan_with_z_active: bool,
    /// `+0x1e4` / `+0x31c` 噪声状态。
    pub target_noise: CameraNoiseState,
    pub source_noise: CameraNoiseState,
    /// 噪声发生器走值态（CAM-EV ⑻ 布局：target 侧 gen1 θ=+0x1ec、gen2
    /// mag=+0x284；source 侧 gen3 θ=+0x324、gen4 mag=+0x3bc——CAM-EV3 ④
    /// 钉 +0x37c/+0x414=gen3/gen4 +0x58 走值域）。**seed=显式状态输入**
    /// （⑿ 重定目标 RNG=沿留不猜）：零态 gen（walk_active=false 且
    /// countdown=0）每步走零系数二次式＝值恒 0＝零位移，基线零扰动。
    pub target_noise_gens: [NoiseGenerator; 2],
    pub source_noise_gens: [NoiseGenerator; 2],
    /// 边界钳制域（CAM-EV3 ⑤；显式输入，`None`=不钳）。
    pub boundary: Option<CameraBoundary>,
    /// 地面 z 采样器（CAM-RIDE 2026-12-12：FUN_6f341a70 九点核的采样器站
    /// `FUN_6f76fab0`〔ECX=[0x6fa53908] 全局、x87 st0 返高〕结构在档——
    /// e0323 增补节 ⑤；实现=产品地形角网格显式供给，引擎全局采样器当前值
    /// =运行期事实沿留）。`None`=不采样（target z 维持状态机值——headless
    /// 既有契约保持）。
    pub ground_z: Option<GroundZSampler>,
    /// 九点格步（采样点=clamp 后 xy+offset·格步；引擎 `[0x6fa5390c]` 全局
    /// 运行期值，产品声明输入=128.0〔terrain cell 步——SCENE-TERRAIN 面
    /// 同值〕）。
    pub ground_step: f32,
    /// 九点权重带（`[cam+0x570..+0x590]` 9×f32 stride4——e0323 ⑤ 钉结构；
    /// 运行期值未证=沿留，产品声明输入=均权 1/9）。序=九点核 (dx,dy) 序。
    pub ground_weights: [f32; 9],
    /// `+0x5bc` 平滑因子（钳 `[0.0, 10.0]`）。
    pub smoothing_factor: f32,
    /// 旋转模式参数。
    pub rotate_mode: Option<CameraRotateModeState>,
    /// 可选显式场景变换槽 7（Eye）与槽 8（Target）覆写（A6.3 对拍口）。
    pub eye_slot7_override: Option<[f32; 3]>,
    pub target_slot8_override: Option<[f32; 3]>,
    /// 诊断/对拍日志：取消的字段槽、激活补间、pan 取消次数、pan 事件与 `SetCameraField` 实参记录。
    pub canceled_fields: Vec<u32>,
    pub active_tweens: Vec<CameraFieldTween>,
    pub pan_cancel_count: u32,
    pub pan_events: Vec<CameraPanEvent>,
    /// 记录 `set_field` 收到过的原始调用 `(field, raw_value, duration, is_deg)`（供 A5.4/A5.5 对拍）。
    pub set_field_log: Vec<(u32, f32, f32, bool)>,
}

impl Default for CameraState {
    fn default() -> Self {
        Self::new()
    }
}

impl CameraState {
    pub fn new() -> Self {
        let mut s = Self {
            fields: [0.0; 10],
            zoom_step: 0,
            rotation_preset: 0,
            mode: 0,
            locked_unit: 0,
            orient_follow: false,
            controller_active: false,
            controller_offset: [0.0; 3],
            cinematic_model: None,
            target_pos: [0.0; 3],
            pan_with_z_active: false,
            target_noise: CameraNoiseState::default(),
            source_noise: CameraNoiseState::default(),
            target_noise_gens: [NoiseGenerator::ZERO; 2],
            source_noise_gens: [NoiseGenerator::ZERO; 2],
            boundary: None,
            ground_z: None,
            ground_step: 128.0,
            ground_weights: [1.0 / 9.0; 9],
            smoothing_factor: 0.0,
            rotate_mode: None,
            eye_slot7_override: None,
            target_slot8_override: None,
            canceled_fields: Vec::new(),
            active_tweens: Vec::new(),
            pan_cancel_count: 0,
            pan_events: Vec::new(),
            set_field_log: Vec::new(),
        };
        s.apply_default_fields();
        s
    }

    fn apply_default_fields(&mut self) {
        self.fields[0] = RESET_ZOOM_DISTANCES[0]; // 1650.0
        self.fields[1] = 5000.0;
        self.fields[2] = wrap_angle_0_2pi(RESET_ZOOM_AOA_DEG[0] * PI_F32 / 180.0); // 304 deg
        self.fields[3] = 70.0 * PI_F32 / 180.0; // 70 deg
        self.fields[4] = 0.0;
        self.fields[5] = wrap_angle_0_2pi(RESET_ROTATION_PRESETS_DEG[0] * PI_F32 / 180.0); // 90 deg
        self.fields[6] = 0.0;
        self.fields[7] = 100.0;
        self.fields[8] = 1650.0;
        self.fields[9] = 0.0;
    }

    /// `GetCameraField`（`0x6f1e19f0`→`FUN_6f343000`，A4.1–A4.3 / A4.10）：
    /// `field > 9` 返回 `0.0f`；角度字段经 `FUN_6f045760` 返 `[0, 2π)` 弧度（度入弧出不对称）。
    pub fn get_field(&self, field: u32) -> f32 {
        if field > 9 {
            return 0.0;
        }
        let v = self.fields[field as usize];
        if is_angle_field(field) {
            wrap_angle_0_2pi(v)
        } else {
            v
        }
    }

    /// `SetCameraField`（`0x6f1f4170`→`FUN_6f345760(field, val, dur, is_deg=1)`，A4.1–A4.7）：
    /// - `|dur| < 0.001f` → 立即钳位写入并取消补间（`canceled_fields.push(field)`）；
    /// - `|dur| >= 0.001f`（含 `dur < 0`）→ 插值分支，角字段经最短弧差 `/ dur` 得角速率。
    pub fn set_field(&mut self, field: u32, raw_val: f32, dur: f32, is_deg: bool) {
        if field > 9 {
            return;
        }
        self.set_field_log.push((field, raw_val, dur, is_deg));
        let target = if is_deg && is_angle_field(field) {
            (raw_val * PI_F32) / 180.0
        } else {
            raw_val
        };
        let clamped = clamp_camera_field(field, target);
        if dur.abs() < DUR_EPS {
            self.canceled_fields.push(field);
            self.fields[field as usize] = if is_angle_field(field) {
                wrap_angle_0_2pi(clamped)
            } else {
                clamped
            };
        } else {
            let cur = self.get_field(field);
            let delta = if matches!(field, 2 | 3 | 4 | 5) {
                shortest_arc_diff(cur, clamped)
            } else {
                clamped - cur
            };
            let rate = delta / dur;
            self.active_tweens.push(CameraFieldTween {
                field,
                duration: dur,
                rate,
                elapsed: 0.0,
            });
        }
    }

    /// 补间推进体（CAM-TWEEN 2026-12-12 消费面；CAM-EV ⑹ 推进与终止）：
    /// 逐活跃补间累计 `elapsed += dt` 并 `fields[field] += rate·dt`（每次
    /// 调用一次 f32 舍入——原版推进体 `FUN_6f11f280` entry+0x40 软加 delta
    /// 同形；delta 的精确帧位=沿留㊀，本域=显式 dt 输入）；角字段写侧严格
    /// 回卷 `[0,2π)`（A3.3），全部字段钳位（`clamp_camera_field`——原版钳
    /// 位=读侧 [+0x80]/[+0x84] 施加，本域=推进后施加，钳层差异=沿留）。
    /// 到达（`elapsed >= |duration|`）＝保持当前累计值＋移除补间（原版终止
    /// =复位体+提交体对，live 快照回写——精确帧位=沿留㊀）。幂等性：同
    /// dt 重复推进同增量。`dt<=0`/NaN 零推进（防倒流）。
    ///
    /// FLT_MAX 哨兵（CAM-EV ⑶：`|dur|<2e-7 → duration=FLT_MAX`）在本门
    /// **不可达**（`set_field`/`adjust_field` 立即门 `|dur|<0.001` 先行截
    /// 断，能进补间的 dur≥0.001>2e-7）——哨兵入口=不经立即门的直建通道
    /// （滚轮 `FUN_6f341600`，ADR-0018），未消费=沿留。
    pub fn step_tweens(&mut self, dt_sec: f32) {
        if !(dt_sec > 0.0) {
            return;
        }
        let mut done = Vec::new();
        for tw in self.active_tweens.iter_mut() {
            tw.elapsed += dt_sec;
            let v = self.fields[tw.field as usize] + tw.rate * dt_sec;
            let v = clamp_camera_field(tw.field, v);
            self.fields[tw.field as usize] = if is_angle_field(tw.field) {
                wrap_angle_0_2pi(v)
            } else {
                v
            };
            if tw.elapsed >= tw.duration.abs() {
                done.push(tw.field);
            }
        }
        if !done.is_empty() {
            self.active_tweens.retain(|tw| !done.contains(&tw.field));
        }
    }

    /// `AdjustCameraField`（`0x6f1da6c0`→`FUN_6f340fe0(field, offset, dur, is_deg=1)`，A4.8–A4.9）。
    pub fn adjust_field(&mut self, field: u32, raw_offset: f32, dur: f32, is_deg: bool) {
        if field > 9 {
            return;
        }
        let delta = if is_deg && is_angle_field(field) {
            (raw_offset * PI_F32) / 180.0
        } else {
            raw_offset
        };
        if dur.abs() < DUR_EPS {
            self.canceled_fields.push(field);
            let next = clamp_camera_field(field, self.fields[field as usize] + delta);
            self.fields[field as usize] = if is_angle_field(field) {
                wrap_angle_0_2pi(next)
            } else {
                next
            };
        } else {
            let rate = delta / dur;
            self.active_tweens.push(CameraFieldTween {
                field,
                duration: dur,
                rate,
                elapsed: 0.0,
            });
        }
    }

    /// `CameraSetSmoothingFactor`（`0x6f1daa60`，A1.1–A1.4）：钳位 `[0.0, 10.0]`。
    pub fn set_smoothing_factor(&mut self, factor: f32) {
        self.smoothing_factor = factor.clamp(0.0, SMOOTH_MAX);
    }

    /// `CameraSetSourceNoise{,Ex}`（A2.1–A2.3）：`|mag| < 2.384e-7 || |vel| < 2.384e-7` 关闭。
    pub fn set_source_noise(&mut self, mag: f32, vel: f32, vert_only: bool) {
        if mag.abs() < SOURCE_NOISE_EPS || vel.abs() < SOURCE_NOISE_EPS {
            self.source_noise.enabled = false;
            return;
        }
        self.source_noise = CameraNoiseState {
            enabled: true,
            vert_only,
            mag_scaled: [-mag, mag * 0.25, -mag * 0.25, mag],
            vel_scaled: [vel * 0.8, vel, vel * 0.01, vel * 0.01],
        };
    }

    /// `CameraSetTargetNoise{,Ex}`（A2.4–A2.6）：`|mag| < 2.0e-7 || |vel| < 2.0e-7` 关闭。
    pub fn set_target_noise(&mut self, mag: f32, vel: f32, vert_only: bool) {
        if mag.abs() < TARGET_NOISE_EPS || vel.abs() < TARGET_NOISE_EPS {
            self.target_noise.enabled = false;
            return;
        }
        self.target_noise = CameraNoiseState {
            enabled: true,
            vert_only,
            mag_scaled: [-mag, mag * 0.25, -mag * 0.25, mag],
            vel_scaled: [vel * 0.8, vel, vel * 0.01, vel * 0.01],
        };
    }

    /// `FUN_6f345e70(0)`：显式清除控制器锁定（A6.5；Reset/Pan 内部路径）。
    pub fn clear_controller(&mut self) {
        self.locked_unit = 0;
        self.orient_follow = false;
        self.controller_active = false;
    }

    /// `SetCameraTargetController` / `SetCameraOrientController`（已通过非空单位门后调用；A6.4）。
    pub fn set_controller(&mut self, unit: i32, x_off: f32, y_off: f32, inherit_orient: bool) {
        self.locked_unit = unit;
        self.orient_follow = inherit_orient;
        self.controller_active = true;
        self.controller_offset = [x_off, y_off, 0.0];
    }

    /// `PanCameraTo{,WithZ}`（`FUN_6f344420`，定速 3000 u/s）。
    pub fn pan_to(&mut self, x: f32, y: f32, z_offset: Option<f32>) {
        self.clear_controller();
        self.mode = 0;
        let dx = x - self.target_pos[0];
        let dy = y - self.target_pos[1];
        let dist = (dx * dx + dy * dy).sqrt();
        let dur = if dist < DUR_EPS {
            0.0
        } else {
            dist / PAN_SPEED
        };
        self.target_pos[0] = x;
        self.target_pos[1] = y;
        if let Some(z) = z_offset {
            self.target_pos[2] = z;
            self.pan_with_z_active = true;
        }
        self.pan_events.push(CameraPanEvent {
            timed: false,
            x,
            y,
            duration: dur,
            z_offset,
        });
    }

    /// `PanCameraToTimed{,WithZ}`（`FUN_6f344750`）。
    pub fn pan_to_timed(&mut self, x: f32, y: f32, dur: f32, z_offset: Option<f32>) {
        self.clear_controller();
        self.mode = 0;
        self.target_pos[0] = x;
        self.target_pos[1] = y;
        if let Some(z) = z_offset {
            self.target_pos[2] = z;
            self.pan_with_z_active = true;
        }
        self.pan_events.push(CameraPanEvent {
            timed: true,
            x,
            y,
            duration: dur,
            z_offset,
        });
    }

    /// `SetCameraBounds` 折叠核（E-0213 `FUN_6f345420` 体级＋E-0211v
    /// `FUN_6f347ae0`/`FUN_6f347b80` 变换链定谳；2026-12-16 OPENING-A 消费）。
    /// 四角 `corners`＝native 8 参序 `(x0,y0,x1,y1,x2,y2,x3,y3)`，各经
    /// `FUN_6f347ae0`（SetCameraBounds 路 param_4==1→偏移 (0,0)）：
    /// `out=(m[3]*y + x*m[0] + m[6], m[4]*y + m[1]*x + m[7])`，矩阵＝
    /// `FUN_6f347b80` 运行期角度矩阵＝`FUN_6f1a93f0(π/2−wrap(rotation),1)`
    /// 列主序（`DAT_6fb696f8=π/2`；读侧 `FUN_6f045740` 严格回卷）；随后以首角
    /// 初始化、逐角 min/max 折叠（E-0213 do-while 同形），写 `+0x4cc=min_y/
    /// +0x4d0=min_x/+0x4d4=max_y/+0x4d8=max_x`（=边界四界）。缺省 rotation=90°
    /// （a=0）→恒等变换（DotA v6.83d main 唯一一处 SetCameraBounds 即此形，
    /// 四 margin 默认 0 → x∈[-7552,7552]、y∈[-7936,7424]）。**变换块
    /// +0x528..+0x568 与逆角 +0x4dc..（`FUN_6f341a70` 段 A/B 消费）产品未建模
    /// ＝沿留**（钳制轴=世界轴承载，rotation≡90° 时位级同形；非恒等旋转的
    /// 边界钳制=沿留）。
    pub fn apply_bounds_corners(&mut self, corners: [f32; 8]) {
        let a = std::f32::consts::FRAC_PI_2 - wrap_angle_0_2pi(self.fields[5]);
        let m = super::noise::axis_angle_z_matrix(a);
        // 首角初始化＋逐角折叠（FUN_6f345420 do-while 同形：min 用 `<=` 慢于
        // 当前值才替换＝NaN 角不进入，max 用 `当前值 <= 角` 同形）。
        let (x0, y0) = (corners[0], corners[1]);
        let u0 = m[3] * y0 + x0 * m[0] + m[6];
        let v0 = m[4] * y0 + m[1] * x0 + m[7];
        let mut min_x = u0;
        let mut max_x = u0;
        let mut min_y = v0;
        let mut max_y = v0;
        for c in corners.chunks_exact(2).skip(1) {
            let (x, y) = (c[0], c[1]);
            let u = m[3] * y + x * m[0] + m[6];
            let v = m[4] * y + m[1] * x + m[7];
            if u <= min_x {
                min_x = u;
            }
            if max_x <= u {
                max_x = u;
            }
            if v <= min_y {
                min_y = v;
            }
            if max_y <= v {
                max_y = v;
            }
        }
        self.boundary = Some(CameraBoundary {
            x_min: min_x,
            x_max: max_x,
            y_min: min_y,
            y_max: max_y,
        });
    }

    /// `StopCamera`（`0x6f1f81d0`→`FUN_6f346a60(1)`，A6.1）：取消 pan ＋ 全部 10 字段补间（0..9）。
    pub fn stop_camera(&mut self) {
        self.pan_cancel_count += 1;
        // 按原版顺序取消全部 10 槽 [1, 7, 3, 4, 5, 2, 0, 6, 8, 9]
        for f in [1_u32, 7, 3, 4, 5, 2, 0, 6, 8, 9] {
            self.canceled_fields.push(f);
        }
        self.active_tweens.clear();
    }

    /// `ResetToGameCamera(dur)`（`0x6f1f3110`→`FUN_6f344ca0`→`FUN_6f341350`，A6.2）。
    pub fn reset_to_game_camera(&mut self, dur: f32) {
        self.stop_camera();
        self.clear_controller();
        self.source_noise.enabled = false;
        self.target_noise.enabled = false;
        self.cinematic_model = None;
        self.rotate_mode = None;
        self.mode = 0;
        self.zoom_step = 0;
        self.rotation_preset = 0;
        self.pan_with_z_active = false;
        let defaults = [
            (0_u32, RESET_ZOOM_DISTANCES[0], false),
            (1, 5000.0, false),
            (2, RESET_ZOOM_AOA_DEG[0], true),
            (3, 70.0, true),
            (4, 0.0, true),
            (5, RESET_ROTATION_PRESETS_DEG[0], true),
            (6, 0.0, false),
            (8, RESET_ZOOM_DISTANCES[0], false),
            (9, 0.0, true),
        ];
        for (f, v, is_deg) in defaults {
            self.set_field(f, v, dur, is_deg);
        }
    }

    /// `SetCinematicCamera(model)`（mode = 1，未决②）。
    pub fn set_cinematic_camera(&mut self, model: String) {
        self.mode = 1;
        self.cinematic_model = Some(model);
    }

    /// `SetCameraRotateMode(x, y, rate, dur)`（mode = 2；CAM-EV3 ③ 定谳）：
    /// 清控制器→捕获双偏移（(target−center z=0)→+0x494、(eye−center)→+0x4a0，
    /// FUN_6f345c80 读序）→角载体清 0（FUN_6f045720(0.0f)）→rate/duration
    /// 存档（原版 arg4>0 才建补间——本域 duration<=0 时 angle 恒 0=静止合成，
    /// 等价不建补间的输出形）。
    pub fn set_rotate_mode(&mut self, x: f32, y: f32, rate_rad_per_sec: f32, dur: f32) {
        self.clear_controller();
        self.mode = 2;
        let tgt = self.target_position();
        let eye = self.eye_position();
        self.rotate_mode = Some(CameraRotateModeState {
            center_x: x,
            center_y: y,
            rate_rad_per_sec,
            duration: dur,
            elapsed: 0.0,
            angle_rad: 0.0,
            target_offset: [tgt[0] - x, tgt[1] - y, tgt[2]],
            eye_offset: [eye[0] - x, eye[1] - y, eye[2]],
        });
    }

    /// 旋转角补间推进（CAM-EV3 ③：+0x4ac 推进=属性动画 tick 软加 delta 同
    /// 形——`angle += rate·dt` 不回卷，读面回卷；`dt<=0`/NaN 零推进；到达
    /// （elapsed>=|duration|）保持当前角＝移除判定沿留㊀同族）。mode≠2 零推进。
    pub fn step_rotate(&mut self, dt_sec: f32) {
        if !(dt_sec > 0.0) {
            return;
        }
        if let Some(rm) = self.rotate_mode.as_mut() {
            rm.elapsed += dt_sec;
            rm.angle_rad += rm.rate_rad_per_sec * dt_sec;
        }
    }

    /// 噪声发生器逐步推进（CAM-TICK 接线；每 tick 各推一步）：target
    /// gen1/gen2 在 `target_noise.enabled` 门内、source gen3/gen4 在
    /// `source_noise.enabled` 门内（gen 推进置于使能门内＝FUN_6f341f10
    /// 体级结构〔CAM-EV3 ④〕；target 侧同族）。seed=显式输入（⑿ 沿留）。
    pub fn step_noise(&mut self) {
        if self.target_noise.enabled {
            self.target_noise_gens[0].step();
            self.target_noise_gens[1].step();
        }
        if self.source_noise.enabled {
            self.source_noise_gens[0].step();
            self.source_noise_gens[1].step();
        }
    }

    /// tick target（rotate mode 2 合成→边界钳制→九点地面 z 采样；噪声前
    /// 的基线——CAM-EV ⑾ 列主序合成 R5/R6＋CAM-EV3 ⑤ 四界钳制；钳层=读面
    /// 施加，原版=提交站〔0x6f3421ee/FUN_6f37c520〕施加，层差异=沿留）。
    /// CAM-RIDE 2026-12-12：尾段补九点核 out.z=Σw·h/Σw（e0323 增补节 ⑤
    /// 体级定谳——Tick caller @0x6f3421ee 消费；提交臂写回位逐句未展开=
    /// 沿留，本面按契约行「九点采样 z（权重带值=显式输入）」承接）。零权
    /// 重全带=wsum 0 保护（不除零，z 维持原值）。`eye_offset` 的 Tick eye
    /// 侧合成应用站未逐句＝沿留，本面不合成 eye 轨道。
    pub fn tick_target_position(&self) -> [f32; 3] {
        let mut t = self.target_position();
        if self.mode == 2 {
            if let Some(rm) = &self.rotate_mode {
                let m = super::noise::axis_angle_z_matrix(wrap_angle_0_2pi(rm.angle_rad));
                t = super::noise::rotate_compose(
                    [rm.center_x, rm.center_y, 0.0],
                    rm.target_offset,
                    &m,
                );
            }
        }
        if let Some(b) = self.boundary {
            t[0] = t[0].clamp(b.x_min, b.x_max);
            t[1] = t[1].clamp(b.y_min, b.y_max);
        }
        if let Some(g) = &self.ground_z {
            let mut acc = 0.0_f32;
            let mut wsum = 0.0_f32;
            for (i, &(dx, dy)) in GROUND_SAMPLE_OFFSETS.iter().enumerate() {
                let w = self.ground_weights[i];
                if w != 0.0 {
                    acc += w * (g.0)(t[0] + dx * self.ground_step, t[1] + dy * self.ground_step);
                    wsum += w;
                }
            }
            if wsum != 0.0 {
                t[2] = acc / wsum;
            }
        }
        t
    }

    /// target 侧噪声偏移向量（⑽ R1/R4 公式形；θ=gen1 走值、mag=gen2 走值、
    /// vertOnly=`target_noise.vert_only`〔+0x1e8〕；disabled=`None`）。
    pub fn target_noise_offset(&self) -> Option<[f32; 3]> {
        if !self.target_noise.enabled {
            return None;
        }
        Some(super::noise::noise_offset(
            [0.0, 0.0, 0.0],
            self.target_noise_gens[0].value,
            self.target_noise_gens[1].value,
            self.target_noise.vert_only,
        ))
    }

    /// source（eye）侧噪声偏移向量（CAM-EV3 ④：θ=gen3 走值〔+0x37c〕、
    /// mag=gen4 走值〔+0x414〕、vertOnly=`source_noise.vert_only`〔+0x320〕、
    /// 使能门=+0x31c；disabled=`None`）。
    pub fn source_noise_offset(&self) -> Option<[f32; 3]> {
        if !self.source_noise.enabled {
            return None;
        }
        Some(super::noise::noise_offset(
            [0.0, 0.0, 0.0],
            self.source_noise_gens[0].value,
            self.source_noise_gens[1].value,
            self.source_noise.vert_only,
        ))
    }

    /// 渲染读面：target＝tick 基线＋target 噪声偏移（⑽——基线每帧重导出
    /// 非累积，R4 注记；噪声施加层=provider 输出级）。
    pub fn render_target_position(&self) -> [f32; 3] {
        let t = self.tick_target_position();
        match self.target_noise_offset() {
            Some(off) => [t[0] + off[0], t[1] + off[1], t[2] + off[2]],
            None => t,
        }
    }

    /// 球坐标 eye 导出（C1 公式，显式 target 入参——[`Self::eye_position`]
    /// 的分解形，供渲染读面复用）。
    fn eye_from_target(&self, tgt: [f32; 3]) -> [f32; 3] {
        let dist = self.fields[0];
        let aoa = self.fields[2];
        let rot = self.fields[5];
        let zoff = self.fields[6];
        let horiz = dist * aoa.cos();
        [
            tgt[0] - horiz * rot.cos(),
            tgt[1] - horiz * rot.sin(),
            tgt[2] + zoff - dist * aoa.sin(),
        ]
    }

    /// 渲染读面：eye＝球坐标导出自 tick 基线 target＋source 噪声偏移
    /// （CAM-EV3 ④ provider 输出级施加；gen3/gen4 走值）。
    pub fn render_eye_position(&self) -> [f32; 3] {
        let e = self.eye_from_target(self.tick_target_position());
        match self.source_noise_offset() {
            Some(off) => [e[0] + off[0], e[1] + off[1], e[2] + off[2]],
            None => e,
        }
    }

    /// `GetCameraTargetPosition{X,Y,Z}`（slot 8 覆写优先，否则 `target_pos`；A6.3）。
    pub fn target_position(&self) -> [f32; 3] {
        self.target_slot8_override.unwrap_or(self.target_pos)
    }

    /// `GetCameraEyePosition{X,Y,Z}`（slot 7 覆写优先，否则由球坐标导出；A6.3 / C1）。
    pub fn eye_position(&self) -> [f32; 3] {
        if let Some(eye) = self.eye_slot7_override {
            return eye;
        }
        self.eye_from_target(self.target_position())
    }
}
