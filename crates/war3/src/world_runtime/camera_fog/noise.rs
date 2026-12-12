//! 相机噪声发生器走值核与 Tick 应用/旋转合成纯函数核（CAM-NOISE 2026-12-12；
//! E-0323 增补 CAM-EV ⑻–⑾ 消费——执行台真字节 N2/N3/N4/R1/R4/R5/R6/R7 钉值；
//! 零 REA job）。
//!
//! 证据链（`docs/evidence/e0323.md` 增补 CAM-EV＋`evidence/summaries/
//! e0323-camtw-emu.txt` 28/28 双跑同哈希）：
//! - **⑼ 走值核**＝`FUN_6f880ee0`（纯 SSE，静态转录 0x6f880ee0..0x6f880f60）：
//!   `pos[+0x6c] += 步长[+0x80]`；`值[+0x58] = 0.5·[+0x7c]·pos² + [+0x78]·pos
//!   + [+0x70]`（逐 op 一次 f32 舍入——独立模型 N2 逐位同）；寿命 `[+0x84]
//!   -= 1.0/步`，≤0 当步值 snap 目标 `[+0x74]`（N3）；触底清旗 `[+0x68]`。
//!   倒计时支＝`FUN_6f881140`（thunk 门 `[+0x68]==0 ∧ [+0x64]>0`）：`[+0x64]
//!   -= 1.0` 钳 0、值不动（N4），到 0 后转 walk。
//! - **⑽ Tick 噪声应用**（真字节 R1/R4）：`x += mag·cos(θ)`、`y +=
//!   mag·sin(θ)`、`z += mag·min(sin,cos)`；vertOnly（`[cam+0x1e8]≠0`）→
//!   仅 `z += mag`（x/y=目标管线基线不动）。IAT 定名勘正（本档）：三角=
//!   `_libm_sse2_{cos,sin}_precise`。
//! - **⑾ 旋转合成**（真字节 R5–R7）：轴角矩阵 `FUN_6f1a93f0`（Tick 内联
//!   种子轴 (0,0,1)＋flag≠0 免归一支）；Tick 内联**列主序 3x3 合成**：
//!   `target = center(+0x488..) + M·offset(+0x494..)`（x=off·(m0,m3,m6)、
//!   y=off·(m1,m4,m7)、z=off·(m2,m5,m8)，逐 mulss/addss 一次 f32 舍入）。
//!
//! 承载声明（不冒充原版，逐条登记）：
//! - **纯函数核**：本模块只承载「给定走值态/给定角」的求值与应用——
//!   **Tick 接线沿留**：噪声偏移施加的输出管线坐标（Tick edx=esi 缓冲）
//!   与 committed target 的重导出链（R4 注记：mode=0 非锁定=每帧从
//!   committed target 经边界投影＋+0x50 偏移重导出——基线保持机制已由
//!   执行台钉，产品承接位=下一步）；eye 侧（source noise）应用段未取
//!   （⑽ 只钉 target 侧）＝沿留。
//! - **重定目标状态机**（⑿：值==目标→FUN_6f880cd0 四路/六路跳表＋RNG
//!   词流 FUN_6f199400）＝**沿留㊁**（RNG 序列真字节化待 x87 通道）——
//!   `NoiseGenerator` 的步长/寿命/系数/目标=显式状态输入，本模块不生产。
//! - **旋转角推进**：`+0x4ac` 旋转角载体的时间积分源未消费（R5–R7 只锁
//!   「给定角→合成」）——角=显式输入。

/// 噪声发生器走值态（`FUN_6f880720` 布局承载域；CAM-EV ⑻——域偏移见
/// 档注，字段名按语义）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseGenerator {
    /// 当前值 `[+0x58]`（θ 发生器=角弧度、mag 发生器=幅值）。
    pub value: f32,
    /// 目标值 `[+0x74]`（寿命到 0 当步 snap）。
    pub target: f32,
    /// 走值位置 `[+0x6c]`。
    pub pos: f32,
    /// 步长 `[+0x80]`。
    pub step: f32,
    /// 一次系数 `[+0x78]`。
    pub coefficient_linear: f32,
    /// 二次系数 `[+0x7c]`。
    pub coefficient_quad: f32,
    /// 基值 `[+0x70]`。
    pub base: f32,
    /// 寿命 `[+0x84]`（步数；每步 −1.0，≤0 当步 snap）。
    pub life: f32,
    /// walk 使能旗 `[+0x68]`（1=walk 支；0=倒计时/停）。
    pub walk_active: bool,
    /// 倒计时 `[+0x64]`（walk 未激活时每步 −1.0 钳 0）。
    pub countdown: f32,
}

impl NoiseGenerator {
    /// 零态（未 seed；walk 未激活且 countdown=0——每步走零系数二次式，
    /// 值恒 0＝零位移；CAM-TICK 2026-12-12 接线用的默认实例形）。
    pub const ZERO: Self = Self {
        value: 0.0,
        target: 0.0,
        pos: 0.0,
        step: 0.0,
        coefficient_linear: 0.0,
        coefficient_quad: 0.0,
        base: 0.0,
        life: 0.0,
        walk_active: false,
        countdown: 0.0,
    };

    /// 一步推进（`FUN_6f8811e0` thunk 语义＝⑼；每 op 一次 f32 舍入）：
    /// 真门＝`旗[+0x68]==0 ∧ 倒计时[+0x64]>0` → 倒计时支（countdown −1
    /// 钳 0、值不动——N4 步 1..3）；**其余一律 walk 支**（旗≠0 **或**
    /// countdown≤0——N4 步 4：countdown 到 0 当步自动转 walk，空域二次
    /// 式值=0.0）。walk 支＝pos+=step→二次式求值→寿命 −1→≤0 当步 snap
    /// 目标＋life 钳 0（N3；再走触发重定目标=⑿ 沿留，本核只把 life
    /// 保持 0、值 snap 后不再推进——原版「值==目标→重定目标」门由调用
    /// 方显式再 seed，不猜）。
    pub fn step(&mut self) {
        if !self.walk_active && self.countdown > 0.0 {
            self.countdown = (self.countdown - 1.0).max(0.0);
            return;
        }
        // walk 支（FUN_6f880ee0 静态转录；逐 op 一次 f32 舍入）。
        self.pos = f32_op_add(self.pos, self.step);
        let q = f32_op_mul(
            f32_op_mul(f32_op_mul(self.coefficient_quad, self.pos), self.pos),
            0.5,
        );
        let l1 = f32_op_mul(self.coefficient_linear, self.pos);
        let v = f32_op_add(q, l1);
        self.value = f32_op_add(v, self.base);
        self.life -= 1.0;
        if self.life <= 0.0 {
            // 当步值 snap 目标（N3）；life 钳 0。
            self.value = self.target;
            self.life = 0.0;
        }
    }
}

/// f32 一次舍入加（`f32op` 同形——独立模型对拍纪律）。
fn f32_op_add(a: f32, b: f32) -> f32 {
    a + b
}

/// f32 一次舍入乘。
fn f32_op_mul(a: f32, b: f32) -> f32 {
    a * b
}

/// Tick 噪声位移应用（⑽ R1/R4 真字节公式）：对目标管线坐标加偏移——
/// `x += mag·cos(θ)`、`y += mag·sin(θ)`、`z += mag·min(sin,cos)`；
/// `vert_only` → x/y 基线不动、仅 `z += mag`（R4）。返回偏移后坐标
/// （非累积——每帧从 committed target 重导出后施加，R4 注记）。
pub fn noise_offset(target: [f32; 3], theta: f32, mag: f32, vert_only: bool) -> [f32; 3] {
    if vert_only {
        return [target[0], target[1], target[2] + mag];
    }
    let (s, c) = (theta.sin(), theta.cos());
    [
        target[0] + mag * c,
        target[1] + mag * s,
        target[2] + mag * s.min(c),
    ]
}

/// 轴角旋转矩阵（⑾ `FUN_6f1a93f0`；Tick 内联种子轴 (0,0,1)＋flag≠0 免归一
/// 支——R7 有界面）。返回**列主序 3x3**九元 `[m0..m8]`（R7 位形：
/// angle=π/2 → m=[−ε,1,0, −1,−ε,0, 0,0,·]，ε=−4.3711388e-8）。
pub fn axis_angle_z_matrix(angle: f32) -> [f32; 9] {
    let (s, c) = (angle.sin(), angle.cos());
    // 轴 (0,0,1) 轴角→Rz 列主序（R7 真字节形；off-diagonal 符号=右手系）。
    [c, s, 0.0, -s, c, 0.0, 0.0, 0.0, 1.0]
}

/// 旋转模式 target 合成（⑾ Tick 内联 0x6f3420ec..0x6f342191 列主序 3x3，
/// 逐 mulss/addss 一次 f32 舍入；R5/R6）：
/// `target = center + M·offset`（x=off·(m0,m3,m6)、y=off·(m1,m4,m7)、
/// z=off·(m2,m5,m8)——行×列序按内联字节）。
pub fn rotate_compose(center: [f32; 3], offset: [f32; 3], m: &[f32; 9]) -> [f32; 3] {
    let add = f32_op_add;
    let mul = f32_op_mul;
    let x1 = add(mul(m[3], offset[1]), mul(m[0], offset[0]));
    let x2 = add(x1, mul(m[6], offset[2]));
    let y1 = add(mul(m[4], offset[1]), mul(m[1], offset[0]));
    let y2 = add(y1, mul(m[7], offset[2]));
    let z1 = add(mul(m[5], offset[1]), mul(m[2], offset[0]));
    let z2 = add(z1, mul(m[8], offset[2]));
    [add(center[0], x2), add(center[1], y2), add(center[2], z2)]
}
