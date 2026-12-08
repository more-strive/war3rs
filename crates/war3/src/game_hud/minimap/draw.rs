//! 小地图 Draw 执行台面（E-0333 增补（HUD-EV7）落码契约 G5 消费；HUD-W8
//! 纯消费写码窗，2026-12-08；零 REA job、零 War3.exe 启动/attach、零运行
//! 期探针）。
//!
//! 档位＝**emu 执行台对拍档**（真字节全函数 837 条 emu 30/30；73 项实测
//! 全序＝探针 OUT_SEQ，套件机械抽取不手抄；EV6 §3 钉序全含＝e0333g 摘
//! 要 §3 逐行解析子序列断言）。
//! 验收＝`tests/battle_hud_e0333h.rs`（emu 摘要 §1–§6 逐行解析＋行为向
//! 量对拍七组 fixture）。
//!
//! - **门矩阵**＝三门（`[+0xb0]&3≠0`／`[+0x624]==0`／`[+0x1cc]==0`）任一
//!   关 ⇒ 早退面＝调用恰 [`EARLY_EXIT_CALLS`]（门清 [`GATE_CLEAR_VA`]＋恒
//!   等阵 [`IDENTITY_VA`]＋尾段 [`TAIL_VA`]——E-0255 沿留体）。
//! - **四角片段（12 浮位型精确）**＝模型 ±0.5·差积：`hdx=0.5·(m[0]·dx+
//!   m[3]·dy)`、`hdy=0.5·(m[1]·dx+m[4]·dy)`（f32 逐步）→四槽
//!   [`super::VIEW_CORNERS_OFF`]：`[+0x584]=(−hdx,+hdy,0)`、
//!   `[+0x590]=(−hdx,−hdy,0)`、`[+0x59c]=(+hdx,+hdy,0)`、
//!   `[+0x5a8]=(+hdx,−hdy,0)`；z=−1 直通体事实（v0..3 裁剪环
//!   [`CLIP_RING_SITE`]/v4..7 min/max 环 [`MINMAX_RING_SITE`]）。与既有
//!   [`super::viewport_corners`]（H12 两角差式）同值域（常数列相消）。
//! - **alpha 脉冲（11 向量位型全等）**＝[`super::alpha_pulse`]（H13 单
//!   源）＋复位站 [`RESET_SITE`]（`t≥2.0`〔[`RESET_THRESHOLD_VA`]〕⇒
//!   `[+0x404]→0`）。T 常量 [`super::PULSE_PERIOD_VA`] 像内 1.0f。
//! - **通道写站点表**＝通道1 三写：底色 [`CH1_BASE_SITE`]（值＝显式输入
//!   ——emu fixture 0xff000000）→脉冲 [`CH1_PULSE_SITE`]（α<<24）→尾段
//!   恢复 [`CH1_TAIL_SITE`]（0）；通道2 四写：[`CH2_WHITE_SITE`]（
//!   0xffffffff）→组色 [`CH2_GROUP_SITE`]（`[+0x23c+4g]` 逐非空组）→
//!   视口贴图 [`CH2_VIEWPORT_SITE`]（`[+0xac]` 低字节|0xffffff）→尾段
//!   [`CH2_TAIL_SITE`]。
//! - **pass1/pass2 真语义（K17 勘误候选＝e0333 §Q2⑤ 读法翻案）**＝
//!   `[+0x2e4]` 外置计数数组（16 dword）、组 g 点表 `[+0x2FC+0x10g]` 步
//!   距 0x10；pass1 门 [`PASS1_GATE_VA`]==0→全绘且旗不置（0x6f3a37d6
//!   xor 清零；pass2 全跳 [`PASS2_SKIP_SITE`] je）／门≠0→绘 z==0 点
//!   （ucomiss z,0＋lahf＋test ah,0x44＋jnp→绘边 [`PASS1_DRAW_EDGE`]；
//!   AH 位型：equal=0x42→test=0x40→PF=0→jnp 取）、z≠0 置旗跳过
//!   （0x6f3a3896→[`FLAG_LOOPBACK_EDGE`]＝点环回边非断环）；旗置→pass2
//!   重走 16 组仅绘 z≠0 点（jnp→跳边 [`PASS2_SKIP_EDGE`]）。七组 fixture
//!   全部实测对拍（emu §5/§6）。
//! - **调用序**＝S1 实测 73 项全序（探针 OUT_SEQ；fire①
//!   [`FIRE1_SITE`] 在恒等阵后 CGameUI 取用前；`FUN_6f1ab2d0` 调用恰 6＝
//!   pass1 全绘 3+2+1＋pass2 全跳）。
//!
//! 边界：尾段 [`TAIL_VA`] 体（E-0255 沿留维持）；组色表 `[+0x23c]` 运行
//! 期值＝显式输入；逐点坐标→`FUN_6f1ab2d0` 累积变换的产品管线（基矩阵
//! ＝[`super::PointBlock`] 显式输入）——本面只建 Draw 决策与写序面。

use super::{alpha_pulse, neg, Vec3};

// ─────────────────────────
// 门矩阵与早退面
// ─────────────────────────

/// Draw 体（vt `0x6f99244c` slot12＝[`super::DRAW_VA`]；837 条 whole，
/// sha16 `2071ec7cf82fb960`＝emu 摘要在档钉）。
pub const DRAW_WHOLE_INSTR: usize = 837;
pub const DRAW_WHOLE_SHA16: &str = "2071ec7cf82fb960";
/// 门①掩码槽（`&3≠0` ⇒ 关）。
pub const GATE1_MASK_OFF: usize = 0xb0;
/// 门②槽（`==0` ⇒ 关）／门③槽（`==0` ⇒ 关）。
pub const GATE2_OFF: usize = 0x624;
pub const GATE3_OFF: usize = 0x1cc;
/// 早退面调用序（恰 3 项：门清→恒等阵→尾段；emu §4 S2/S3/S4）。
pub const EARLY_EXIT_CALLS: [u32; 3] = [0x6f0e_44a0, 0x6f0d_0af0, 0x6f77_1125];
/// 门清体（draw-list 清）／恒等阵（E-0300 在档）／尾段体（E-0255 沿留）。
pub const GATE_CLEAR_VA: u32 = 0x6f0e_44a0;
pub const IDENTITY_VA: u32 = 0x6f0d_0af0;
pub const TAIL_VA: u32 = 0x6f77_1125;

/// 三门判定（真值＝门开）。
pub fn gates_open(g1: u32, g2: u32, g3: u32) -> bool {
    g1 & 3 == 0 && g2 != 0 && g3 != 0
}

// ─────────────────────────
// 四角片段
// ─────────────────────────

/// 裁剪环站／min max 环站（z=−1 直通体事实）。
pub const CLIP_RING_SITE: u32 = 0x6f3a_3382;
pub const MINMAX_RING_SITE: u32 = 0x6f3a_3450;
/// 直通 z 值。
pub const Z_PASSTHROUGH: f32 = -1.0;

/// 四角片段模型（EV7 差积式，f32 逐步）：`hdx=0.5·(m[0]·dx+m[3]·dy)`、
/// `hdy=0.5·(m[1]·dx+m[4]·dy)`；四槽序＝[+0x584]/[+0x590]/[+0x59c]/
/// [+0x5a8]。`m`＝列主序 [`super::Mat3`]（M(+0x750) 同族）；`dx/dy`＝视
/// 口两对角差。
pub fn corner_fragments(m: &super::Mat3, dx: f32, dy: f32) -> [Vec3; 4] {
    let hdx = 0.5 * (m[0] * dx + m[3] * dy);
    let hdy = 0.5 * (m[1] * dx + m[4] * dy);
    [
        [neg(hdx), hdy, 0.0],
        [neg(hdx), neg(hdy), 0.0],
        [hdx, hdy, 0.0],
        [hdx, neg(hdy), 0.0],
    ]
}

// ─────────────────────────
// alpha 脉冲与通道写序
// ─────────────────────────

/// 复位站（`t≥2.0` ⇒ `[+0x404]→0`；emu §3 复位观察 t=2.5）。
pub const RESET_SITE: u32 = 0x6f3a_3a5b;
/// 复位阈值常量 VA（`[0x6f95ad98]`=2.0）与像内值。
pub const RESET_THRESHOLD_VA: u32 = 0x6f95_ad98;
pub const RESET_THRESHOLD: f32 = 2.0;
/// 脉冲时钟槽（复位写目标）＝[`super::PULSE_TIME_OFF`]。

/// 通道1 写站点（底色→脉冲→尾段恢复）。
pub const CH1_BASE_SITE: u32 = 0x6f3a_36dd;
pub const CH1_PULSE_SITE: u32 = 0x6f3a_37d1;
pub const CH1_TAIL_SITE: u32 = 0x6f3a_3fec;
/// 通道2 写站点（白→组色→视口贴图→尾段）。
pub const CH2_WHITE_SITE: u32 = 0x6f3a_36f0;
pub const CH2_GROUP_SITE: u32 = 0x6f3a_3821;
pub const CH2_VIEWPORT_SITE: u32 = 0x6f3a_3a99;
pub const CH2_TAIL_SITE: u32 = 0x6f3a_3ffc;
/// 组色表基 `[+0x23c]`（逐非空组 `+4g`；运行期值＝显式输入）。
pub const GROUP_COLOR_TABLE_OFF: usize = 0x23c;
/// 底色/贴图源槽 `[+0xac]`。
pub const COLOR_SLOT_OFF: usize = 0xac;
/// 通道2 白写值／尾段恢复值（两通道）。
pub const CH2_WHITE: u32 = 0xffff_ffff;
pub const TAIL_RESTORE: u32 = 0;
/// 视口贴图色式（`[+0xac]` 低字节 | 0xffffff）。
pub fn viewport_texture_color(color_slot: u32) -> u32 {
    (color_slot & 0xff) | 0xff_ffff
}

/// 通道1 写序（底色＝显式输入；脉冲＝[`alpha_pulse`]；尾段恢复 0）。
pub fn channel1_writes(base_color: u32, t: f32, period: f32) -> [(u32, u32); 3] {
    [
        (CH1_BASE_SITE, base_color),
        (CH1_PULSE_SITE, alpha_pulse(t, period)),
        (CH1_TAIL_SITE, TAIL_RESTORE),
    ]
}

/// 脉冲复位（`t ≥ 2.0` ⇒ `[+0x404]=0`；NaN 不触发＝comiss 无序落 jae 支
/// 外——emu fixture 无 NaN 复位例，无序支＝沿守 [`super::clamp`] 同口径
/// 不产值）。
pub fn pulse_reset(t: f32) -> Option<f32> {
    if t >= RESET_THRESHOLD {
        Some(0.0)
    } else {
        None
    }
}

// ─────────────────────────
// pass1/pass2 真语义（K17）
// ─────────────────────────

/// pass1 门全局（`==0` ⇒ 全绘支）。
pub const PASS1_GATE_VA: u32 = 0x6fbe_6584;
/// 外置计数数组槽 `[+0x2e4]`（16 dword）／组点表基 `[+0x2FC]`（步距
/// 0x10）／组数。
pub const COUNT_ARRAY_OFF: usize = 0x2e4;
pub const GROUP_TABLE_BASE_OFF: usize = 0x2fc;
pub const GROUP_STRIDE: usize = 0x10;
pub const GROUP_COUNT: usize = 16;
/// 旗栈槽 `[ebp-0x108]`／清零站。
pub const FLAG_STACK_SLOT: u32 = 0x108;
pub const FLAG_CLEAR_SITE: u32 = 0x6f3a_37d6;
/// pass2 全跳站（je）／pass1 绘边／点环回边（非断环）／pass2 跳边。
pub const PASS2_SKIP_SITE: u32 = 0x6f3a_3935;
pub const PASS1_DRAW_EDGE: u32 = 0x6f3a_389e;
pub const FLAG_LOOPBACK_EDGE: u32 = 0x6f3a_3900;
pub const PASS2_SKIP_EDGE: u32 = 0x6f3a_3a13;
/// 点累积变换体（H10 单源；每绘一点一调）。
pub const ACCUM_VA: u32 = 0x6f1a_b2d0;

/// z==0 判定（ucomiss z,0＋lahf＋test ah,0x44＋jnp 位型的 outcome：
/// equal ⇔ jnp 取＝绘；NaN/非零 ⇔ 跳。−0.0 与 +0.0 同 equal）。
pub fn z_eq_zero(z: f32) -> bool {
    z == 0.0
}

/// 绘制点记录（`pass`＝1/2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrawPoint {
    pub pass: u8,
    pub group: usize,
    pub index: usize,
}

/// pass1/pass2 全语义（七组 fixture 对拍核；`gate`＝[`PASS1_GATE_VA`]
/// 读数，`groups`≤16 组各点表 z 分量受检）。
///
/// 门==0：pass1 全绘、旗不置、pass2 全跳；门≠0：pass1 绘 z==0、z≠0 置
/// 旗跳过（点环回非断环）；旗置 ⇒ pass2 重走 16 组仅绘 z≠0。
pub fn pass_filter(gate: u32, groups: &[Vec<[f32; 3]>]) -> Vec<DrawPoint> {
    let mut log = Vec::new();
    let mut flag = false;
    for (g, pts) in groups.iter().take(GROUP_COUNT).enumerate() {
        for (i, p) in pts.iter().enumerate() {
            if gate == 0 {
                log.push(DrawPoint {
                    pass: 1,
                    group: g,
                    index: i,
                });
            } else if z_eq_zero(p[2]) {
                log.push(DrawPoint {
                    pass: 1,
                    group: g,
                    index: i,
                });
            } else {
                flag = true; // 置旗跳过（0x6f3a3896→0x6f3a3900 环回边）
            }
        }
    }
    if flag {
        for (g, pts) in groups.iter().take(GROUP_COUNT).enumerate() {
            for (i, p) in pts.iter().enumerate() {
                if !z_eq_zero(p[2]) {
                    log.push(DrawPoint {
                        pass: 2,
                        group: g,
                        index: i,
                    });
                }
            }
        }
    }
    log
}

// ─────────────────────────
// 调用序锚
// ─────────────────────────

/// fire① 站（恒等阵后、CGameUI 取用前；`call [eax+0x10]` vt 槽4）。
pub const FIRE1_SITE: u32 = 0x6f3a_31fe;
/// S1 实测调用日志项数（探针 OUT_SEQ；套件机械抽取对拍）。
pub const S1_CALL_LOG_LEN: usize = 73;
/// S1 `FUN_6f1ab2d0` 调用数（pass1 全绘 3+2+1＋pass2 全跳）。
pub const S1_ACCUM_CALLS: usize = 6;
