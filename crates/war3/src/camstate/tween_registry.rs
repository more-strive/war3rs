//! E-0323 增补 CAM-EV 补间引擎转录（CAM-W 纯消费写码窗 R225，2026-12-10）。
//!
//! ①定位：镜头补间注册表／求值核／FLT_MAX 哨兵门／旋转积分面的证据转录层——
//!   独立于 [`super::camera::GameCamera`] 的运动学直推模型（其 advance 帧步进
//!   =建参运动学 Pending 承载，见其档头）；本档承载 E-0323 增补 CAM-EV（R223）
//!   定谳的引擎注册表语义面，供 `camera.rs` 补间门消费。
//!
//! ②证据锚（全部查库命中即引，消费窗零 REA job）：
//!   - `docs/evidence/e0323.md`「增补 CAM-EV」（battle 台账 R223）⑴–⑾：
//!     ⑴ 构造面 V1–V5／⑶ 装配链 2e-7 门／⑷ 注册表容器／⑸ 求值核 W1–W6／
//!     ⑹ 推进与终止面（主 tick 遍历序=沿留 ㊀）／⑾ 旋转积分 R5–R7；
//!   - `evidence/summaries/e0323-camtw-static.txt`（sha256 `8e83a4f6…786b`，
//!     PASS=68）T4（2e-7 门/缺省链）／T5（桶键/'+agl' 门/复位体）／
//!     T6（求值核站链/eps 常量）／T9（flag 门/sqrt）／T10（读侧钳制链）；
//!   - `evidence/summaries/e0323-camtw-emu.txt`（sha256 `9341ae36…901`，
//!     PASS=28）B1 V1–V5／B2 W1–W6／B5 R5–R7 真字节；
//!   - 探针 `evidence/parsers/probe_e0323_camtw_static.py`（`7af09ec0…5e49a`）/
//!     `probe_e0323_camtw_emu.py`（`4d2b0f7e…17ea34`）＝模型来源（逐句转录）；
//!   - E-0323 原窗 A3 系（docs/evidence/e0323.md 54/117 行）：`FUN_6f045760`
//!     严格回卷 [0,2π)（A3.3/A3.4）／`FUN_6f3426a0` 笔误回卷（A3.1/A3.2，
//!     K-3②）／`FUN_6f11fe70` 最短弧（A3.5/A3.6）。
//!
//! ③转录说明：算术面按原版算子形态承载——求值核第二项/读侧 scale·bias 走
//!   `crate::math::softfloat` 截断软浮点单源（FUN_6f0527e0/FUN_6f0529d0 家族，
//!   E-0250 增补三位级转录；CONVENTIONS §1 公共原语命中即复用）；角度差链按
//!   `evidence/summaries/e0213-camera.txt` FUN_6f345760 伪码（1632 行起）
//!   数据流：quirk 施于**当前值与目标值各自**（非差值本身），域 2/3/4/5 再过
//!   `FUN_6f11fe70` 最短弧、域 9 直接差。
//!
//! ④显式未决/UNPROVEN（不猜，登记面）：
//!   - `FUN_6f0528b0` 量化核一般律（xor/and/双移位站级钉值在档 T6，位级转录
//!     未逐）——f32 入参恒等域转录（W1–W6 钉值 60/100/150/0 全恒等；软浮点族
//!     截断形=f32 值尾数已窗内）；
//!   - `FUN_6f053b90` 去量化一般律（量子/位级）——钉值 deq(1000)==1000.0f
//!     （W2 真字节）、deq(0)==0.0f（W4/W5）；
//!   - eps 钳边界等号支（|Q|==1e-4）未钉（W4 只钉 |Q|=0<eps 支）——按「以下
//!     钳」取严格 `<` 承载；
//!   - 推进体 `FUN_6f11f280` 逐帧 delta 溯源／主 tick 遍历序／复位体触发时序
//!     ＝沿留 ㊀（CAM-EV 增补后沿留行）——逐帧步进不落码，见 `camera.rs`
//!     advance 运动学注记；
//!   - `FUN_6f1a93f0` 一般轴/flag==0 归一支体未转录（T9 只钉 flag 门+sqrt 站）
//!     ——只落 Tick 内联种子轴 (0,0,1)、flag≠0 免归一钉值域；
//!   - 引擎三角=`_libm_sse2_{cos,sin}_precise`（IAT `0x6f94e3d8`/`0x6f94e3fc`，
//!     CAM-EV ⑽ IAT 定名勘正）双精度内核；产品 std f32 trig 位级差 ≤1 ulp，
//!     R5/R6 验收（中心加法吞没亚 ulp 残差）覆盖，位级对齐沿留。
//!
//! §0 与 `world_runtime/camera_fog/camera.rs` 同锚双转录注记：wrap 三函数已在
//!   该档按 E-0323 A3 系转录（消费其域）。camstate=契约层不反向依赖运行期
//!   模块（lib.rs 层序），故本档按同锚再转录；两处由各自套件对同一向量域
//!   （camera_state_e0213／battle_camera_fog_e0323 vs battle_camtw_e0323）
//!   钉死互洽——有意不合并，防契约层↔运行期反向耦合。

// ===== §1 原版域偏移与立即数（T5/T6/⑷ 站级钉值，静态对拍面） =====

/// 注册表容器域偏移与键立即数（CAM-EV ⑷＋static T5）。
pub mod tween_offsets {
    /// 属性动画容器全局（`[0x6fbc5fb0]`；+0x10=工厂、槽类 vt+0xc/vt+0x44）。
    pub const CONTAINER_GLOBAL: u32 = 0x6fbc_5fb0;
    /// 正值桶槽（容器+0x14）。
    pub const BUCKET_POSITIVE: u32 = 0x14;
    /// 负值桶槽（容器+0x68；W5 真字节）。
    pub const BUCKET_NEGATIVE: u32 = 0x68;

    /// 槽 live 值（+0x40；推进体 `FUN_6f11f280` 软加目标）。
    pub const SLOT_LIVE_VALUE: u32 = 0x40;
    /// 槽 live 键（+0x44；键差=整数 cmp/sub 门；复位体写 0.0f 位形）。
    pub const SLOT_LIVE_KEY: u32 = 0x44;
    /// 槽 rate（+0x48；建参 Δ/dur；复位体写 0xffffffff 位形〔float NaN/整数 −1 双读法〕）。
    pub const SLOT_RATE: u32 = 0x48;
    /// 槽序列计数（+0x50；推进体 inc）。
    pub const SLOT_SEQ: u32 = 0x50;

    /// attr 符号域（+0x14；`test [attr+0x14],0x80000000` → 桶选择）。
    pub const ATTR_SIGN: u32 = 0x14;
    /// attr committed 值（+0x70）。
    pub const ATTR_COMMITTED_VALUE: u32 = 0x70;
    /// attr committed 键（+0x74）。
    pub const ATTR_COMMITTED_KEY: u32 = 0x74;
    /// attr bias（+0x78；读侧 ＋）。
    pub const ATTR_BIAS: u32 = 0x78;
    /// attr scale（+0x7c；读侧 ×）。
    pub const ATTR_SCALE: u32 = 0x7c;
    /// attr 钳下界（+0x80；ADR-0018 '+agl' 钳制面对合）。
    pub const ATTR_CLAMP_LO: u32 = 0x80;
    /// attr 钳上界（+0x84）。
    pub const ATTR_CLAMP_HI: u32 = 0x84;

    /// 桶键 'dom^mcr`' 高 dword（T5：0x5e6d6f64）。
    pub const BUCKET_KEY_HI: u32 = 0x5e6d_6f64;
    /// 桶键 'dom^mcr`' 低 dword（T5：0x6072636d）。
    pub const BUCKET_KEY_LO: u32 = 0x6072_636d;
    /// '+agl' 类型门立即数（T5：`cmp [eax+0xc],0x2b61676c`）。
    pub const AGL_TYPE_TAG: u32 = 0x2b61_676c;
}

// ===== §2 角度回卷族（E-0323 A3 系；同锚双转录见 §0） =====

/// 2π（f32 位形 0x40C90FDB，原版板载常量）。
const TAU_F32: f32 = core::f32::consts::TAU;

/// `FUN_6f045760`：严格回卷 `[0, 2π)`（A3.3/A3.4 真字节；角度 stat 读/写面
/// 共用——FUN_6f045740 读 face／FUN_6f045720 写 face 底层）。非有限值→0.0
/// （转录先例 `world_runtime/camera_fog::wrap_angle_0_2pi`）。
pub fn wrap_angle_0_2pi(mut x: f32) -> f32 {
    if !x.is_finite() {
        return 0.0;
    }
    x %= TAU_F32;
    if x < 0.0 {
        x += TAU_F32;
    }
    if x >= TAU_F32 {
        x -= TAU_F32;
    }
    x
}

/// `FUN_6f3426a0` 原版笔误回卷（A3.1/A3.2＝K-3②）：`comiss x,−2π; jb wrap;
/// comiss x,+2π; jb wrap; ret x`——`x < −2π` 加 2π 倍数回卷，**`x ≥ +2π`
/// 原样直返不回卷**。CAM-EV ⑴：补间构造链施于当前值与目标值各自
/// （e0213 FUN_6f345760 伪码面：`FUN_6f3426a0(local_20)`＋`FUN_6f3426a0(fVar5)`）。
pub fn wrap_angle_quirk_6f3426a0(x: f32) -> f32 {
    if x >= TAU_F32 {
        return x;
    }
    if x < -TAU_F32 {
        let mut v = x;
        while v < -TAU_F32 {
            v += TAU_F32;
        }
        return v;
    }
    x
}

/// `FUN_6f11fe70`：`[-π, π]` 最短弧角差（A3.5/A3.6 真字节；转录先例
/// `world_runtime/camera_fog::shortest_arc_diff`——两侧各过严格回卷后作差归一）。
pub fn shortest_arc_diff_6f11fe70(cur: f32, tgt: f32) -> f32 {
    let mut d = wrap_angle_0_2pi(tgt) - wrap_angle_0_2pi(cur);
    if d > core::f32::consts::PI {
        d -= TAU_F32;
    } else if d < -core::f32::consts::PI {
        d += TAU_F32;
    }
    d
}

/// 补间建参角差链（CAM-EV ⑴＋e0213 FUN_6f345760 伪码面）：
/// quirk 施于两侧操作数后，域 2/3/4/5 过 `FUN_6f11fe70` 最短弧、域 9 直接差
/// （伪码 case 1.26117e-44：`fVar4 − param_1`，无 FUN_6f11fe70）。
///
/// `cur_wrapped` 入参=已过 `FUN_6f045740` 读面回卷（A3.3）的值；`target_rad`
/// =度旗转换后的目标弧度。quirk 可观测面=域 9 直差路径（域 2/3/4/5 弧路径
/// quirk 效应被 `FUN_6f11fe70` 内部严格回卷掩没——数学等价，照录调用序）。
pub fn tween_angle_delta(field: u32, cur_wrapped: f32, target_rad: f32) -> f32 {
    let cur_q = wrap_angle_quirk_6f3426a0(cur_wrapped);
    let tgt_q = wrap_angle_quirk_6f3426a0(target_rad);
    if field == 9 {
        tgt_q - cur_q
    } else {
        shortest_arc_diff_6f11fe70(cur_q, tgt_q)
    }
}

// ===== §3 补间时长入库 2e-7 门／FLT_MAX 哨兵（T4/⑶） =====

/// 2e-7 门常量（T4：`[0x6fb59468] == 2.0e-7f`；comiss vs |dur|）。
pub const TWEEN_DURATION_MIN_ABS: f32 = 2.0e-7;

/// FLT_MAX 哨兵位形（T4：缺省链 `[0x6fb59730]→0x6fb59478→0x7f7fffff`；
/// `FUN_6f10e690` 哨兵比较门 `[esi+0x54]` vs `[0x6fb59478]`）。
pub const FLT_MAX_SENTINEL_BITS: u32 = 0x7f7f_ffff;

/// 补间时长入库（装配漏斗 `FUN_6f0454d0` 2e-7 门）：`|dur| < 2e-7` → 换
/// FLT_MAX 哨兵（永不按 elapsed 到期）；否则原值透传。漏斗服务全部
/// `FUN_6f03af40` 建件（域 tween/pan/z/rotate 同链）；`FUN_6f345760` 入口
/// 0.001 门使域 tween 支不可达（`|dur| ≥ 0.001 > 2e-7`）——照录构造契约。
pub fn tween_store_duration(dur: f32) -> f32 {
    if dur.abs() < TWEEN_DURATION_MIN_ABS {
        f32::from_bits(FLT_MAX_SENTINEL_BITS)
    } else {
        dur
    }
}

// ===== §4 注册表槽/属性记录与求值核（⑷⑸；static T5/T6＋emu B2 W1–W6） =====

/// 注册表槽（CAM-EV ⑷；域偏移见 [`tween_offsets`]）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TweenSlot {
    /// +0x40 live 值（f32；推进体 `FUN_6f11f280` 软加 delta——溯源=沿留 ㊀）。
    pub live_value: f32,
    /// +0x44 live 键（dword；求值核整数 cmp/sub 门）。
    pub live_key: i32,
    /// +0x48 rate（f32；建参=Δ/dur；复位体 `FUN_6f109f60` 写 0xffffffff 位形）。
    pub rate: f32,
    /// +0x50 序列计数（推进体 inc）。
    pub seq: u32,
}

/// 属性记录（CAM-EV ⑷ '+agl' attr；ADR-0018 钳制面对合）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AttrRecord {
    /// +0x14 符号域（`test 0x80000000` → 桶选择；W5 负值=容器+0x68）。
    pub sign_field: f32,
    /// +0x70 committed 值（tween 建参「from」快照）。
    pub committed_value: f32,
    /// +0x74 committed 键。
    pub committed_key: i32,
    /// +0x78 bias（读侧 ＋）。
    pub bias: f32,
    /// +0x7c scale（读侧 ×）。
    pub scale: f32,
    /// +0x80 钳下界。
    pub clamp_lo: f32,
    /// +0x84 钳上界。
    pub clamp_hi: f32,
}

/// 桶位（`FUN_6f108da0`：`test [attr+0x14],0x80000000` → 容器+0x14 / +0x68）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TweenBucket {
    /// 容器+0x14（符号位 0）。
    Positive,
    /// 容器+0x68（符号位 1；W5 真字节：attr+0x14=−1.0 → 负桶）。
    Negative,
}

/// 桶选择（`FUN_6f108da0` 位形转录：raw 符号位判读——`−0.0` 位形 0x80000000
/// 亦判负桶〔按位与语义，非数值比较〕）。
pub fn select_bucket(sign_field: f32) -> TweenBucket {
    if sign_field.to_bits() & 0x8000_0000 != 0 {
        TweenBucket::Negative
    } else {
        TweenBucket::Positive
    }
}

/// 求值核 eps（T6：`[0x6fb59394] == 1e-4f`——|第一项| 以下钳
/// `[0x6fbb81d4] = 0.0f`）。
pub const EVAL_EPS: f32 = 1e-4;

/// Q＝`FUN_6f0528b0` 量化核（T6 站级钉值：xor 0x80000000／and 0x7f800000／
/// 双移位合并）。f32 入参恒等域转录（W1–W6 钉值 60/100/150/0 全恒等——f32
/// 值尾数已在软浮点族 24 位窗内）；一般律（位级转录）＝UNPROVEN，见档头 ④。
pub fn quantize_residual(d: f32) -> f32 {
    d
}

/// deq＝`FUN_6f053b90` 去量化（emu B2 W2 调用形 `ecx=out, edx=key_diff`）。
/// 钉值：`deq(1000) == 1000.0f`（W2 真字节）、`deq(0) == 0.0f`（W4/W5）；
/// 一般去量化律（量子/位级）＝UNPROVEN——钉值域外不外推。
pub fn dequantize_key(key_diff: i32) -> f32 {
    key_diff as f32
}

/// 求值核 `FUN_6f1095f0`（CAM-EV ⑸；emu B2 全真链 W1–W6）：
/// `out = Q(live_value − committed_value) + deq(live_key − committed_key) × rate`。
///
/// - 第一项差=subss 硬浮点（站链无软减调用钉值）；Q 后 `|项| < eps(1e-4f)`
///   → 钳 0.0f（W4 真字节；eps 边界等号支 UNPROVEN 按严格 `<` 承载）；
/// - 键差整数相等（cmp/sub 相等）直退：第二项跳过（`deq(0)×rate ≡ 0` 等价）；
/// - 第二项 = deq × rate 软乘（`FUN_6f0527e0`＝[`crate::math::softfloat::soft_mul`]
///   单源），软加收尾（`FUN_6f0529d0`＝[`crate::math::softfloat::soft_add`]）；
/// - rate 负 ⇒ 第二项严格反号（W2/W3 镜像对拍：out(+50)+out(−50)=2×第一项）；
///   求值全程无虚调用（CAM-EV 执行台全真跑的基础）。
pub fn tween_eval(slot: &TweenSlot, attr: &AttrRecord) -> f32 {
    let d_val = slot.live_value - attr.committed_value;
    let mut term1 = quantize_residual(d_val);
    if term1.abs() < EVAL_EPS {
        term1 = 0.0;
    }
    let key_diff = slot.live_key.wrapping_sub(attr.committed_key);
    let term2 = if key_diff == 0 {
        0.0
    } else {
        crate::math::softfloat::soft_mul(dequantize_key(key_diff), slot.rate)
    };
    crate::math::softfloat::soft_add(term1, term2)
}

/// 属性读侧 `FUN_6f03adf0`（static T10＋⑸）：句柄解析 → 注册表求值核 →
/// ×scale（软乘）→ ＋bias（软加）→ 钳 `[clamp_lo, clamp_hi]`。
/// W6 真字节：raw 100×2+1=201 → 钳上界 150.0。钳序（先下后上）未逐站级钉，
/// 标准 clamp 承载（W6 只钉上界支）。
pub fn tween_attr_read(slot: &TweenSlot, attr: &AttrRecord) -> f32 {
    let raw = tween_eval(slot, attr);
    let scaled = crate::math::softfloat::soft_mul(raw, attr.scale);
    let biased = crate::math::softfloat::soft_add(scaled, attr.bias);
    biased.clamp(attr.clamp_lo, attr.clamp_hi)
}

// ===== §5 旋转积分面（⑾；static T7/T9＋emu B5 R5–R7；按需落码面） =====

/// Tick 旋转角载体偏移（T7：`+0x4ac`，angle 族虚表 0x6f98b2cc 装填站
/// `0x6f3405a1`；读面 `FUN_6f045740(ecx=cam+0x4ac)`）。
pub const ROTATION_ANGLE_OFFSET: u32 = 0x4ac;

/// 轴角矩阵——Tick 内联种子轴 (0,0,1)、flag≠0 免归一支（`FUN_6f1a93f0`
/// 钉值域；Tick 内联写站 T7：`[esp+0x40]=0/[esp+0x44]=0/[esp+0x48]=0x3f800000`）。
///
/// R7 真字节（angle=π/2, axis=(0,0,1), flag=1）：
/// `m = [cos, sin, 0, −sin, cos, 0, 0, 0, ·]`——前 8 位钉值在档；m8=1.0 为
/// 绕 Z 旋转形补全（导出面注记）。一般轴/flag==0 归一支（sqrt 站 `0x6f771f7a`
/// ＋单位长除 `1.0f` 在档 T9）体未转录＝UNPROVEN——不实现。
pub fn axis_angle_matrix_seed_z(angle: f32) -> [f32; 9] {
    let c = angle.cos();
    let s = angle.sin();
    [c, s, 0.0, -s, c, 0.0, 0.0, 0.0, 1.0]
}

/// Tick 内联列主序 3x3 合成（T7：`0x6f3420ec..0x6f342191`）：
/// `target = center + M·offset`——`x = off·(m0,m3,m6)`、`y = off·(m1,m4,m7)`、
/// `z = off·(m2,m5,m8)`，逐 mulss/addss 一次 f32 舍入
/// （结合序 `(m0·ox + m3·oy) + m6·oz`）。
///
/// R5 真字节：center(1000,2000,0) + M(π/2)·offset(30,−40,0) = (1040,2030,0)；
/// R6 几何不变式：Rz(90°) 把 offset (30,−40,0) 转为 (40,30,·)（右手系）。
pub fn rotate_offset_compose(center: [f32; 3], offset: [f32; 3], m: &[f32; 9]) -> [f32; 3] {
    let x = m[0] * offset[0] + m[3] * offset[1] + m[6] * offset[2];
    let y = m[1] * offset[0] + m[4] * offset[1] + m[7] * offset[2];
    let z = m[2] * offset[0] + m[5] * offset[1] + m[8] * offset[2];
    [center[0] + x, center[1] + y, center[2] + z]
}
