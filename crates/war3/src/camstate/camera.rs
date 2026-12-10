//! P2 摄像机刀：GameCamera 运行态状态机（平移/域 tween/quickpos 环/边界折叠/默认表）。

use super::*;

// ===== P2 摄像机刀（2026-11-16）：GameCamera 运行态状态机 =====
//
// 证据锚（零新 REA job，全部消费在库 raw：`evidence/summaries/e0213-camera.txt`
// ⑤⑧ 段函数体全尸 + docs/evidence/e0235.md 刀5/刀10 + E-0189）：
// - FUN_6f344420（pan 瞬移）/FUN_6f344750（pan timed）：常速线性运动——
//   速度基 3000.0 单位/s（duration=dist/3000）、timed 版 duration<0.001 或
//   dist<0.001 即时落位（vec z=0）、with_z 差向量 z motion（+0x1e0 挂点、
//   +0x1cc=1）；
// - FUN_6f345760（域施加）：见 [`CAMERA_FIELD_ANGLE_UNITS`] 勘正注；越界域
//   =default 臂静默 no-op；FUN_6f341600(field,duration,rate) 建线性域 tween；
//   **CAM-EV ⑴ 构造面已消费（R223→R225）**：|dur|<0.001 立即门（V3）／dur<0
//   进补间且 rate=Δ/dur 真字节除法反号=反向步进非立断（V1/V2/V5）／dur 原值
//   透传无 abs 无钳／角字段 quirk FUN_6f3426a0 施于两侧操作数＋FUN_6f11fe70
//   最短弧（域 9 直接差）——注册表/求值核/哨兵门/旋转面转录见
//   [`crate::camstate::tween_registry`]；
// - FUN_6f341350（默认表）：gear(+0x20)+sub(+0x24)×6 两段选档——field 0/2
//   ← {304,311,318,325,332,335}（gear<6 选 gear 档、≥6 归 0 档）、field 5
//   ← {1650,1600,1500,1400,332,335}（idx=gear+sub×6，<0x12 取 90.0）角度化、
//   field 1=5000.0、field 3=0x3f9c61ab、field 4/6=0、fields 8/9=
//   FUN_6f02a2f0(gear)（体未取→显式供给；域 9 度旗 1）；
// - FUN_6f346210（quickpos 环：头+1 mod 容量、计数 min、12B vec、+0x9c=0）；
// - FUN_6f345420（边界折叠：minY@+0x4cc/minX@+0x4d0/maxY@+0x4d4/maxX@+0x4d8
//   +8 float 角点存储；四角变换 FUN_6f347ae0 体未取→**已变换角点注入**）；
// - FUN_6f344ca0（reset：复位域序→清 target/旗标→gear/sub 清零→默认表）。
//
// **Pending（未证不实现，结构化注记）**：
// - pan tick 目标映射 FUN_6f666d50 **已体级（E-0254 事实D）已消费**=
//   [`ManagerTargetCache`]（管理器目标点缓存读出/刷新原语域语义）；输入面
//   保持显式 {x,y} 载荷（game_input 未决① 同口径）；
// - 边缘滚动输入读点（0x6f265xxx-0x6f267xxx 激发带逐体未取——E-0213
//   未决①）——不实现光标边缘检测；
// - 边界钳制施加 FUN_6f347210 体未取——只落折叠存储面；
// - 视图矩阵组装（位置/域值→eye/at）未取——render 侧只接通道（E-0235
//   CAMS 键轨动画面走 render/model3d）；
// - 域 id 业务名（未决②）、齿轮写方（滚轮缩放路径未取）、旋转模式推进体
//   （FUN_6f345c80 当前值读点 FUN_6f3431c0/343150 与 DAT_6fbb81d4 值未取）；
// - motion 对象逐帧消费体未取——advance 按建参运动学（常速线性、终点=
//   构造钉死）直推；**CAM-EV ⑴ 勘正已落**：负时长补间不再立即终止
//   （终止门收窄为 dur>0——V1 反向步进真字节；engine 终止面=复位体
//   FUN_6f109f60 触发时序＝CAM-EV 沿留 ㊀，逐帧 delta 溯源同沿留——
//   注册表语义面见 tween_registry，不按猜测接线）；运行期逐帧行为沿留
//   （档尾环境阻塞）。
//
// FUN_6f346ff0/FUN_6f347330（pan/set_position/reset 前置族）体未取：按
// 调用点形状承载为「清平移运动」（新 motion 替换旧）；FUN_6f342890 读点
// 未取：z motion 起点按「当前 z」承载（差向量形状+native WithZ 参数序）。

/// 域线性 tween（FUN_6f341600 建参 `(field, duration, rate=Δ/dur)`；CAM-EV ⑴
/// 构造面 V1–V5 真字节——负时长进补间、rate 真字节除法反号=反向步进非立断）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FieldTween {
    pub from: f32,
    /// 建参捕获速率（e0213 FUN_6f345760 伪码尾站 `FUN_6f341600(fVar1, param_3,
    /// fVar5 / param_3)` 第三实参；FUN_6f03af40 a2=&rate 捕获——V1 rate=−3350.0／
    /// V4 rate=+50.0 真字节；入库站 FUN_6f045670）。
    pub rate: f32,
    pub delta: f32,
    pub elapsed: f32,
    /// 原值透传（V1 dur=−1.0 无 abs 无钳）；入库过装配漏斗 FUN_6f0454d0 2e-7 门
    /// （|dur|<2e-7→FLT_MAX 哨兵——set_field 入口 0.001 门使本支不可达，照录
    /// 构造契约 [`crate::camstate::tween_registry::tween_store_duration`]）。
    pub duration: f32,
}

// ===== 管理器目标点缓存（FUN_6f666d50，E-0254 事实D 消费·刀4 C4） =====

/// 管理器域读面（FUN_6f666d50 的四个虚调/直调依赖抽象——测试注入域源；
/// 引擎侧=管理器〔CGameUI+0x254〕vt 槽族）。
pub trait ManagerDomainRead {
    /// 基点读出（FUN_6f03b720(&out)——out[0]=x/out[1]=y）。
    fn base_point(&mut self, out: &mut [f32; 2]);
    /// 宽度读出（vt+0xb8()→vt+0x1c(&w)）。
    fn width(&mut self, out: &mut f32);
    /// 目标重查（vt+0xe4(&xy, 0xffffffff, &flag, flag)——**返 z**；
    /// flag 入参=force、出参=重查旗）。
    fn requery_target(&mut self, xy: &mut [f32; 2], flag: &mut u32) -> f32;
    /// 可玩域判定（FUN_6f631570(x,y)!=0——以**基点**坐标判定）。
    fn playable(&mut self, x: f32, y: f32) -> bool;
    /// 状态块读出（vt+0x1b8(&block, &x)——9 dword）。
    fn state_block(&mut self, block: &mut [u32; 9], x: f32);
}

/// 管理器目标点缓存（FUN_6f666d50 直译——域语义模型）。
///
/// 缓存域（管理器 +0xa0..+0xad）：旗标/+0xa1..+0xa4 目标 xyzw/+0xa5..+0xad
/// 状态块。刷新序（体级，raw `out-20261117042742-e0251_b-pantick-readers`）：
/// 基点→w 读出→疑变门（`0.01 <= |cache.x−x| ∨ 0.01 <= |cache.y−y|`）∧
/// w 变门（`0.001 <= |w−cache.w|`）→ force∨疑变：重查（z=返值；bit1=重查旗；
/// bit5=可玩域）→ 疑变∨w 变：状态块→回写缓存→出 (x,y,z) 12B。
pub struct ManagerTargetCache {
    flags: u32,
    target: [f32; 4],
    state_block: [u32; 9],
}

impl ManagerTargetCache {
    /// bit1=重查旗（vt+0xe4 出参）。
    pub const FLAG_REQUERY: u32 = 0x2;
    /// bit5=可玩域（FUN_6f631570 判定）。
    pub const FLAG_PLAYABLE: u32 = 0x20;

    /// 全零初值（管理器 ctor 清零带口径）。
    pub fn new() -> Self {
        ManagerTargetCache {
            flags: 0,
            target: [0.0; 4],
            state_block: [0; 9],
        }
    }

    /// 旗标读面。
    pub fn flags(&self) -> u32 {
        self.flags
    }

    /// 缓存目标读面（x/y/z/w）。
    pub fn target(&self) -> [f32; 4] {
        self.target
    }

    /// 状态块读面。
    pub fn state_block(&self) -> &[u32; 9] {
        &self.state_block
    }

    /// 读出/刷新（FUN_6f666d50 体级直译；返回目标 (x,y,z) 三元组）。
    pub fn refresh<D: ManagerDomainRead>(&mut self, d: &mut D, force: bool) -> [f32; 3] {
        let mut base = [0.0f32; 2];
        d.base_point(&mut base);
        let mut xy = base;
        // z：缓存值（重查支被返值覆写）。
        let mut z = self.target[2];
        let mut w = 0.0f32;
        d.width(&mut w);
        let w_changed = 0.001 <= (w - self.target[3]).abs();
        let suspect =
            0.01 <= (self.target[0] - base[0]).abs() || 0.01 <= (self.target[1] - base[1]).abs();
        if force || suspect {
            let mut flag = force as u32;
            z = d.requery_target(&mut xy, &mut flag);
            self.flags = if flag == 0 {
                self.flags & !Self::FLAG_REQUERY
            } else {
                self.flags | Self::FLAG_REQUERY
            };
            // 可玩域以基点坐标判定（体级：FUN_6f631570(local_24, local_20)）。
            self.flags = if d.playable(base[0], base[1]) {
                self.flags | Self::FLAG_PLAYABLE
            } else {
                self.flags & !Self::FLAG_PLAYABLE
            };
            if !suspect && !w_changed {
                // force-only 且 w 未变：跳状态块（LAB_6f666ea6→ee2 支）。
                self.target = [xy[0], xy[1], z, w];
                return [xy[0], xy[1], z];
            }
        } else if !w_changed {
            // 双门皆静（LAB_6f666ea6→ee2 支）：跳状态块，仍回写缓存（尾段
            // 统一写回口径——缓存 x/y 取基点新值、z 取缓存、w 取新值）。
            self.target = [xy[0], xy[1], z, w];
            return [xy[0], xy[1], z];
        }
        // 疑变∨w 变：状态块刷新（vt+0x1b8）。
        let mut block = [0u32; 9];
        d.state_block(&mut block, xy[0]);
        self.state_block = block;
        self.target = [xy[0], xy[1], z, w];
        [xy[0], xy[1], z]
    }
}

impl Default for ManagerTargetCache {
    fn default() -> Self {
        Self::new()
    }
}

/// 平移常速运动（FUN_6f03e6e0 建参 `(velocity, duration)`→挂 +0x464）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PanMotion {
    pub velocity: [f32; 2],
    pub target: [f32; 2],
    pub elapsed: f32,
    pub duration: f32,
}

/// z 向常速运动（FUN_6f03af40 差向量建参→挂 +0x1e0）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZMotion {
    pub from: f32,
    pub target: f32,
    pub elapsed: f32,
    pub duration: f32,
}

/// quickpos 环（FUN_6f346210；容量初值未证→构造显式供给）。
#[derive(Debug, Clone, PartialEq)]
pub struct QuickposRing {
    pub capacity: u32,
    /// +0xa0 头（写后位置）。
    pub head: u32,
    /// +0xa4 计数（min 封顶）。
    pub count: u32,
    /// +0xb0 起元素（12B vec）。
    pub entries: Vec<[f32; 3]>,
    /// +0x9c 写 0（作用未证，照录）。
    pub flag_9c: bool,
}

/// 边界折叠态（FUN_6f345420 存储面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraBounds {
    /// +0x4cc。
    pub min_y: f32,
    /// +0x4d0。
    pub min_x: f32,
    /// +0x4d4。
    pub max_y: f32,
    /// +0x4d8。
    pub max_x: f32,
    /// +0x550..+0x56c 已变换角点原序（钳制施加未证——只存储）。
    pub corners: [[f32; 2]; 4],
}

/// 平移结果（raw 双体分支形状）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PanOutcome {
    /// 常速运动建起（duration=建参；速度=3000 单位/s〔FUN_6f344420〕或
    /// dist/duration〔FUN_6f344750〕——由 duration 值承载）。
    Motion {
        duration_ms_per_s: f32,
        with_z: bool,
    },
    /// 即时落位（dist<0.001 或 timed duration<0.001；vec z=0）。
    Settled,
}

/// 域施加结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldOutcome {
    /// 即时写（FUN_6f03afb0/FUN_6f045720）。
    Set,
    /// 线性 tween 建起（FUN_6f341600）。
    Tween,
    /// 越界域（raw default 臂 return——静默 no-op）。
    NoOp,
}

/// 默认表选档越界（idx=gear+sub×6 ≥0x18：raw 为栈越界读——模型结构化拒绝，
/// 不模拟 UB）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefaultTableIndexError(pub u32);

/// 镜头状态机（CGameUI+0x254 管理器运行态模型）。
///
/// 构造=显式供给初值（管理器 ctor 未取证——零默认参数：位置/gear/环容量
/// 全部调用方给，不按常见 RTS 行为猜）。
#[derive(Debug, Clone, PartialEq)]
pub struct GameCamera {
    /// FUN_6f03b630 落位点（vec；即时落位支写 z=0）。
    pub position: [f32; 3],
    /// 域 0..9 引擎值（角度域=度旗转换后的量纲；业务名未决②）。
    pub fields: [f32; 10],
    field_tweens: [Option<FieldTween>; 10],
    pan_motion: Option<PanMotion>,
    z_motion: Option<ZMotion>,
    /// +0x1cc（写点=建 z motion 时 1 / reset 0；其余清点未证）。
    pub z_tween_flag: bool,
    /// +0x20（默认表主选档；写方未证→显式供给）。
    pub gear: u32,
    /// +0x24（×6 权重副选档；写方未证→显式供给）。
    pub sub_gear: u32,
    /// +0x44 引用计数 target（FUN_6f345e70 建拆；单位解析 FUN_6f1d1550
    /// 未建模——实体域 id 显式承载）。
    pub target_controller: Option<u32>,
    quickpos: Option<QuickposRing>,
    /// 折叠存储面（钳制施加未证）。
    pub bounds: Option<CameraBounds>,
}

impl GameCamera {
    /// 构造（零默认：初值全显式；域表清零+无 tween）。
    pub fn new(
        position: [f32; 3],
        gear: u32,
        sub_gear: u32,
        quickpos_capacity: Option<u32>,
    ) -> Self {
        Self {
            position,
            fields: [0.0; 10],
            field_tweens: [None; 10],
            pan_motion: None,
            z_motion: None,
            z_tween_flag: false,
            gear,
            sub_gear,
            target_controller: None,
            quickpos: quickpos_capacity.map(|capacity| QuickposRing {
                capacity,
                head: 0,
                count: 0,
                entries: vec![[0.0; 3]; capacity as usize],
                flag_9c: true,
            }),
            bounds: None,
        }
    }

    /// 平移瞬移（FUN_6f344420(x,y,z,with_z)）：清 target/运动→dist≥0.001
    /// 建 3000 单位/s 常速运动（with_z 附 z motion），否则即时落位。
    pub fn pan_instant(&mut self, x: f32, y: f32, z: f32, with_z: bool) -> PanOutcome {
        self.target_controller = None;
        self.clear_pan_motions();
        let dx = x - self.position[0];
        let dy = y - self.position[1];
        let dist = (dx * dx + dy * dy).sqrt();
        if 0.001 <= dist.abs() {
            let duration = dist / 3000.0;
            let inv = 1.0 / duration;
            if with_z {
                self.z_motion = Some(ZMotion {
                    from: self.position[2],
                    target: z,
                    elapsed: 0.0,
                    duration,
                });
                self.z_tween_flag = true;
            }
            self.pan_motion = Some(PanMotion {
                velocity: [dx * inv, dy * inv],
                target: [x, y],
                elapsed: 0.0,
                duration,
            });
            PanOutcome::Motion {
                duration_ms_per_s: duration,
                with_z,
            }
        } else {
            // raw 即时落位 vec={x,y,0}（FUN_6f341a70 构造 z=0 分量）。
            self.position = [x, y, 0.0];
            PanOutcome::Settled
        }
    }

    /// 平移 timed（FUN_6f344750(x,y,duration,z,with_z)）：清 target
    /// （+0x44 引用计数拆+0x50/+0x58 清零）→duration<0.001 或 dist<0.001
    /// 即时落位（z 支不施加——raw 提前 return）；否则常速运动+可选 z motion。
    pub fn pan_timed(&mut self, x: f32, y: f32, duration: f32, z: f32, with_z: bool) -> PanOutcome {
        self.target_controller = None;
        self.clear_pan_motions();
        if duration.abs() < 0.001 {
            self.position = [x, y, 0.0];
            return PanOutcome::Settled;
        }
        let dx = x - self.position[0];
        let dy = y - self.position[1];
        let dist = (dx * dx + dy * dy).sqrt();
        if dist.abs() < 0.001 {
            self.position = [x, y, 0.0];
            return PanOutcome::Settled;
        }
        let inv = 1.0 / duration;
        if with_z {
            self.z_motion = Some(ZMotion {
                from: self.position[2],
                target: z,
                elapsed: 0.0,
                duration,
            });
            self.z_tween_flag = true;
        }
        self.pan_motion = Some(PanMotion {
            velocity: [dx * inv, dy * inv],
            target: [x, y],
            elapsed: 0.0,
            duration,
        });
        PanOutcome::Motion {
            duration_ms_per_s: duration,
            with_z,
        }
    }

    /// 位置直写（FUN_6f346440(x,y)）：清 target→落位 vec {x,y,0}→位移量超
    /// 阈值时监听器脏旗（`[CGameUI+0x3bc]+0x38c=1`；阈值=DAT_6fbb8288 值
    /// 未证→显式供给）。边界钳制 FUN_6f347210 未证——不施加（Pending）。
    /// 返回值=true 即脏旗写 1。
    pub fn set_position(&mut self, x: f32, y: f32, displacement_threshold: f32) -> bool {
        self.target_controller = None;
        self.clear_pan_motions();
        let (ox, oy) = (self.position[0], self.position[1]);
        self.position = [x, y, 0.0];
        let disp = ((x - ox) * (x - ox) + (y - oy) * (y - oy)).sqrt();
        displacement_threshold < disp
    }

    /// 域施加（FUN_6f345760(field,value,duration,degrees)；e0213 伪码面＋CAM-EV
    /// ⑴ 构造面 V1–V5）：越界=no-op；`|dur|<0.001`=即时（FUN_6f346ae0 代理复位
    /// ＝清该域 tween，角度域度旗×π/180 后经 FUN_6f045720 写面回卷 [0,2π)——
    /// A3.4）；**`dur<0` 进补间**（V1 真字节——负时长=反向步进非立断）：
    /// 角度域读面 FUN_6f045740 回卷 [0,2π)（A3.3）→ quirk `FUN_6f3426a0` 施于
    /// 当前值与目标值各自 → 域 {2,3,4,5} `FUN_6f11fe70` 最短弧、域 9 直接差；
    /// plain 域读面=FUN_6f03adf0 求值链（模型 fields[]=显示值承载）；
    /// 尾站 `FUN_6f341600(field, dur, delta/dur)`——**rate=Δ/dur 真字节除法**
    /// （V1 rate=−3350.0、V4 rate=+50.0），dur 原值透传无 abs 无钳，入库过
    /// 漏斗 2e-7 门（[`tween_store_duration`]）。
    pub fn set_field(
        &mut self,
        field: u32,
        value: f32,
        duration: f32,
        degrees: bool,
    ) -> FieldOutcome {
        if field >= CAMERA_FIELD_COUNT {
            return FieldOutcome::NoOp;
        }
        let f = field as usize;
        if duration.abs() < 0.001 {
            // V3 立即门（dur=0.0005 → FUN_6f03afb0/6f045720 直写、零补间）。
            self.field_tweens[f] = None;
            let v = if camera_field_is_angle(field) && degrees {
                (value * std::f32::consts::PI) / 180.0
            } else {
                value
            };
            // 角度 stat 写面 FUN_6f045720 严格回卷 [0,2π)（A3.4；plain 域
            // FUN_6f03afb0 直写无回卷）。
            self.fields[f] = if camera_field_is_angle(field) {
                wrap_angle_0_2pi(v)
            } else {
                v
            };
            return FieldOutcome::Set;
        }
        // 补间支（CAM-EV ⑴：dur<0 进补间；rate=Δ/dur 真字节除法）。
        let (cur, delta) = if camera_field_is_angle(field) {
            // 角度域读面 FUN_6f045740 回卷 [0,2π)（A3.3）。
            let cur = wrap_angle_0_2pi(self.fields[f]);
            let target = if degrees {
                (value * std::f32::consts::PI) / 180.0
            } else {
                value
            };
            (cur, tween_angle_delta(field, cur, target))
        } else {
            // plain 域读面=FUN_6f03adf0 求值链（e0213 伪码 case 0/1/6/7/8）——
            // 模型 fields[] 即显示值承载。
            let cur = self.fields[f];
            (cur, value - cur)
        };
        let rate = delta / duration; // FUN_6f345760 尾站真字节除法（V1/V4）
        self.field_tweens[f] = Some(FieldTween {
            from: cur,
            rate,
            delta,
            elapsed: 0.0,
            duration: tween_store_duration(duration),
        });
        FieldOutcome::Tween
    }

    /// 域 tween 快照（审计面）。
    pub fn field_tween(&self, field: u32) -> Option<FieldTween> {
        self.field_tweens.get(field as usize).copied().flatten()
    }

    /// 默认镜头表（FUN_6f341350(duration,reset_first) 施加序 0..9——域 7
    /// 不施加（raw 无 7 调用）；`f89`=FUN_6f02a2f0(gear) 查表值〔体未取→
    /// 显式供给 (field8, field9)〕）。
    pub fn apply_default_table(
        &mut self,
        duration: f32,
        f89: [f32; 2],
    ) -> Result<(), DefaultTableIndexError> {
        const FIELD0_STEPS: [f32; 6] = [304.0, 311.0, 318.0, 325.0, 332.0, 335.0];
        const FIELD5_STEPS: [f32; 6] = [1650.0, 1600.0, 1500.0, 1400.0, 332.0, 335.0];
        const AOA_90: f32 = 90.0;
        let gear = self.gear;
        // idx0=gear<6 ? gear : 0（`-(gear<6)&gear`）；field 0/2 共源。
        let idx0 = if gear < 6 { gear } else { 0 };
        let v0 = FIELD0_STEPS[idx0.min(5) as usize];
        // fVar2=tbl[idx2]，idx2=gear+sub×6；<0x12 → tbl[0]=90.0；≥0x18 栈越界
        // 读（raw UB）——模型结构化拒绝。
        let idx2 = gear.wrapping_add(self.sub_gear.wrapping_mul(6));
        let fvar2 = if idx2 < 0x12 {
            AOA_90
        } else if idx2 < 0x18 {
            FIELD5_STEPS[(idx2 - 0x12) as usize]
        } else {
            return Err(DefaultTableIndexError(idx2));
        };
        self.set_field(0, v0, duration, false);
        self.set_field(1, f32::from_bits(default_camera::FOV_BITS), duration, false);
        self.set_field(2, (v0 * std::f32::consts::PI) / 180.0, duration, false);
        self.set_field(3, f32::from_bits(0x3f9c_61ab), duration, false);
        self.set_field(4, 0.0, duration, false);
        self.set_field(5, (fvar2 * std::f32::consts::PI) / 180.0, duration, false);
        self.set_field(6, 0.0, duration, false);
        self.set_field(8, f89[0], duration, false);
        self.set_field(9, f89[1], duration, true); // raw：域 9 度旗 1
        Ok(())
    }

    /// 复位（FUN_6f344ca0(duration)，ResetToGameCamera 底层）：复位域集
    /// （FUN_6f346a60(1)——先清运动族〔FUN_6f346ff0 形状〕+逐域清 tween，
    /// 序=[`CAMERA_FIELD_RESET_ORDER`]）→清 target/旗标（+0x5c/+0x1e4/
    /// +0x31c/+0x1cc）→FUN_6f347330(0) 清平移→gear/sub 清零→默认表。
    /// position 不动（raw 读回写回净零——FUN_6f342890 读点未取注记）。
    pub fn reset(&mut self, duration: f32, f89: [f32; 2]) -> Result<(), DefaultTableIndexError> {
        self.clear_pan_motions();
        for f in CAMERA_FIELD_RESET_ORDER {
            self.field_tweens[f as usize] = None;
        }
        self.target_controller = None;
        self.z_tween_flag = false;
        self.gear = 0;
        self.sub_gear = 0;
        self.apply_default_table(duration, f89)
    }

    /// quickpos 环推入（FUN_6f346210(x,y)）：头+1 mod 容量、计数 min 封顶、
    /// 12B vec 写头位、+0x9c=0。容量未初始化（构造 None）=结构化拒绝。
    pub fn push_quickpos(&mut self, x: f32, y: f32) -> Result<(), &'static str> {
        let ring = self
            .quickpos
            .as_mut()
            .ok_or("quickpos 容量未初始化（环 ctor 未取证——构造显式供给）")?;
        ring.head = (ring.head + 1) % ring.capacity;
        ring.count = (ring.count + 1).min(ring.capacity);
        ring.entries[ring.head as usize] = [x, y, 0.0];
        ring.flag_9c = false;
        Ok(())
    }

    /// quickpos 快照（FUN_6f209f40 瞬移支读 +0xa4/+0xa8 两 float 作目标——
    /// 与环 count 域 +0xa4 重叠存疑不猜，快照只投影已证域）。
    pub fn quickpos(&self) -> Option<&QuickposRing> {
        self.quickpos.as_ref()
    }

    /// 边界折叠（FUN_6f345420：**已变换**角点注入——四角变换 FUN_6f347ae0
    /// 体未取→调用方供给变换后角点；折叠=点 0 起逐点 min/max）。
    pub fn set_bounds(&mut self, transformed_corners: [[f32; 2]; 4]) {
        let (mut min_y, mut min_x, mut max_y, mut max_x) = (
            transformed_corners[0][1],
            transformed_corners[0][0],
            transformed_corners[0][1],
            transformed_corners[0][0],
        );
        for c in &transformed_corners[1..] {
            if c[1] <= min_y {
                min_y = c[1];
            }
            if c[0] <= min_x {
                min_x = c[0];
            }
            if max_y <= c[1] {
                max_y = c[1];
            }
            if max_x <= c[0] {
                max_x = c[0];
            }
        }
        self.bounds = Some(CameraBounds {
            min_y,
            min_x,
            max_y,
            max_x,
            corners: transformed_corners,
        });
    }

    /// 状态推进（时间源=调用方显式 dt 秒——帧时钟纪律；dt≤0 幂等 no-op）。
    /// motion 对象逐帧消费体未取——按建参运动学直推：常速线性、elapsed≥
    /// duration 封顶落终点（终点=建参构造钉死）。
    pub fn advance(&mut self, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        if let Some(m) = &mut self.pan_motion {
            m.elapsed += dt;
            if m.elapsed >= m.duration {
                self.position[0] = m.target[0];
                self.position[1] = m.target[1];
                self.pan_motion = None;
            } else {
                self.position[0] += m.velocity[0] * dt;
                self.position[1] += m.velocity[1] * dt;
            }
        }
        if let Some(z) = &mut self.z_motion {
            z.elapsed += dt;
            if z.elapsed >= z.duration {
                self.position[2] = z.target;
                self.z_motion = None;
            } else {
                self.position[2] = z.from + (z.target - z.from) * (z.elapsed / z.duration);
            }
        }
        for f in 0..10 {
            if let Some(t) = &mut self.field_tweens[f] {
                t.elapsed += dt;
                // 终止门（CAM-EV ⑴⑹）：dur>0 且 elapsed≥duration → 落终点清
                // tween（模型直推承载——引擎终止面=复位体 FUN_6f109f60 触发时序
                // ＝沿留 ㊀）。dur<0：负时长=反向步进非立断（V1 真字节 rate 反号，
                // tween 存续）——旧门 `elapsed>=duration` 对负时长立断与 V1 相抵，
                // 按 CAM-EV 勘正收窄；FLT_MAX 哨兵（2e-7 门入库）永不按 elapsed
                // 到期。帧步进公式=建参运动学直推（推进体 FUN_6f11f280 逐帧 delta
                // 溯源=沿留 ㊀，注册表语义面见 tween_registry）。
                if t.duration > 0.0 && t.elapsed >= t.duration {
                    self.fields[f] = t.from + t.delta;
                    self.field_tweens[f] = None;
                } else {
                    self.fields[f] = t.from + t.delta * (t.elapsed / t.duration);
                }
            }
        }
    }

    /// 平移运动快照（审计面）。
    pub fn pan_motion(&self) -> Option<PanMotion> {
        self.pan_motion
    }

    /// z 运动快照（审计面）。
    pub fn z_motion(&self) -> Option<ZMotion> {
        self.z_motion
    }

    /// FUN_6f347330(0)/FUN_6f346ff0 前置族承载：清平移/z 运动（体未取，
    /// 按调用点形状「新 motion 替换旧」承载）。
    fn clear_pan_motions(&mut self) {
        self.pan_motion = None;
        self.z_motion = None;
    }
}

/// 旋转模式形状（FUN_6f345c80(x,y,z,rate,duration)：目标点存 +0x488/
/// +0x490，当前值（FUN_6f3431c0/343150 读点未取→显式供给）差向量
/// cur−input 存 +0x494/+0x49c/+0x4a0/+0x4a8；推进体未取——只落形状，
/// 角度随时间变化 Pending）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RotateShape {
    pub target_point: [f32; 3],
    /// +0x494 族：cur_a − target（FUN_6f3431c0 侧）。
    pub delta_a: [f32; 3],
    /// +0x4a0 族：cur_b − target（FUN_6f343150 侧）。
    pub delta_b: [f32; 3],
}

/// 旋转模式写入（差向量照录 raw 符号向 cur−input）。
pub fn rotate_mode_shape(target: [f32; 3], cur_a: [f32; 3], cur_b: [f32; 3]) -> RotateShape {
    let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    RotateShape {
        target_point: target,
        delta_a: sub(cur_a, target),
        delta_b: sub(cur_b, target),
    }
}

/// 旋转 tween 门（FUN_6f345c80 尾段：`DAT_6fbb81d4 < duration` → motion
/// tween，否则即时 FUN_6f03afb0；DAT 值未证→`floor` 显式供给）。
pub fn rotate_tween_takes_motion(duration: f32, floor: f32) -> bool {
    floor < duration
}

/// 渲染通道投影（呈现层只读面——视图矩阵组装未证：eye/at 推导 Pending，
/// 通道携带已证域值与位置）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraRenderFace {
    pub position: [f32; 3],
    pub fields: [f32; 10],
    pub gear: u32,
    pub sub_gear: u32,
    /// 平移运动在场（帧组装审计位）。
    pub pan_active: bool,
    pub bounds: Option<CameraBounds>,
}

impl GameCamera {
    /// 渲染通道快照（每帧可调；零副作用）。
    pub fn render_face(&self) -> CameraRenderFace {
        CameraRenderFace {
            position: self.position,
            fields: self.fields,
            gear: self.gear,
            sub_gear: self.sub_gear,
            pan_active: self.pan_motion.is_some(),
            bounds: self.bounds,
        }
    }
}
