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
//!   关 ⇒ 早退面＝调用恰 [`EARLY_EXIT_CALLS`]（**功能项恰 2**＝门清
//!   [`GATE_CLEAR_VA`]＋恒等阵 [`IDENTITY_VA`]；第三 observed 项
//!   [`TAIL_VA`]＝VC /GS `__security_check_cookie` 编译器 epilogue＝非功
//!   能步骤——H4＝HUD-EV8 ④a 定谳承载，E-0255「Draw 尾段」翻案）。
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
//! 边界：组色表 `[+0x23c]` 运行期值＝显式输入；基矩阵区语义＝EV10
//! （C-EV10-4）定谳承载（文件尾 K19/K20 段）——movups×3＝恒等初值存储
//! 半、**真矩阵源＝站 0x6f3a32ba `call FUN_6f0e3a00` 读设备当前基 A（+
//! 0x6f3a32c5 读投影影子）**（EV9 I3「真矩阵源＝显式输入」读法就此翻案；
//! 位级＝emu E6 捕获-恢复往返逐位在档）。本面建 Draw 决策、写序与点管
//! 线状态块装配面。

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
/// 早退面调用序（observed 恰 3 项：门清→恒等阵→cookie 核；emu §4
/// S2/S3/S4）。
pub const EARLY_EXIT_CALLS: [u32; 3] = [0x6f0e_44a0, 0x6f0d_0af0, 0x6f77_1125];
/// 早退面功能项恰 2（H4）：门清＋恒等阵＝功能步骤；第三项＝cookie 核
/// （[`COOKIE_CHECK_BODY`] 四条＝编译器 epilogue）。
pub const EARLY_EXIT_FUNCTIONAL_CALLS: [u32; 2] = [0x6f0e_44a0, 0x6f0d_0af0];
/// 门清体（draw-list 清）／恒等阵（E-0300 在档）／cookie 核体（H4 定谳
/// ＝E-0255「Draw 尾段」翻案承载）。
pub const GATE_CLEAR_VA: u32 = 0x6f0e_44a0;
pub const IDENTITY_VA: u32 = 0x6f0d_0af0;
pub const TAIL_VA: u32 = 0x6f77_1125;

// ─────────────────────────
// VC /GS cookie 核（H4＝HUD-EV8 ④a；e0333i 摘要 §3 站钉）
// ─────────────────────────

/// cookie 全局〔0x6fb6a774〕与像内缺省形值（MSVC /GS）。
pub const COOKIE_GLOBAL_VA: u32 = 0x6fb6_a774;
pub const COOKIE_IMAGE_VALUE: u32 = 0xbb40_e64e;
/// cookie 核四条全解码（ecx==cookie→repz ret；否则慢路）。
pub const COOKIE_CHECK_BODY: [&str; 4] = [
    "cmp ecx, dword ptr [0x6fb6a774]",
    "jne 0x6f77112f",
    "repz ret",
    "jmp 0x6f771c63",
];
/// 慢路＝__report_gsfailure（寄存器转储＋int 0x29 fail-fast）。
pub const COOKIE_SLOW_PATH_VA: u32 = 0x6f77_1c63;
/// rel 调用站数（全镜像规模＝编译器级）与调用站形例站
/// （mov ecx,[ebp-4]; xor ecx,ebp; call）。
pub const COOKIE_CALL_SITE_TOTAL: usize = 17320;
pub const COOKIE_CALL_SHAPE_SITE: u32 = 0x6f01_a237;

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

// ─────────────────────────
// 点管线基矩阵承载（H5＝HUD-EV8 ④b；e0333i 摘要 §3 站钉）
// ─────────────────────────

/// 点累积站恰 2（pass1/pass2；`call FUN_6f1ab2d0`＝[`ACCUM_VA`]）。
pub const ACCUM_SITES: [(u32, u8); 2] = [(0x6f3a_38e5, 1), (0x6f3a_39fb, 2)];
/// 点暂存〔ebp-0xfc〕movq 写站两（pass1/pass2 点）。
pub const POINT_STAGING_SITES: [u32; 2] = [0x6f3a_3868, 0x6f3a_3991];
pub const POINT_STAGING_SLOT: u32 = 0xfc;
/// 状态块〔ebp-0x170〕／基矩阵区三槽（〔ebp-0x1a0〕/〔ebp-0x190〕/
/// 〔ebp-0x180〕；ebp 相对偏移绝对值）。
pub const STATE_BLOCK_SLOT: u32 = 0x170;
pub const BASIS_REGION_SLOTS: [u32; 3] = [0x1a0, 0x190, 0x180];
/// 每累积调用前装配站（pass1 五站在档钉：行①装载/→块/接收者 lea/行②/
/// 行③；pass2 两站在档钉：行①装载/→块）。
pub const ACCUM_ASSEMBLY_P1_SITES: [u32; 5] = [
    0x6f3a_389e,
    0x6f3a_38b7,
    0x6f3a_38bf,
    0x6f3a_38c5,
    0x6f3a_38d5,
];
pub const ACCUM_ASSEMBLY_P2_SITES: [u32; 2] = [0x6f3a_39b4, 0x6f3a_39cd];
/// 基矩阵区初装＝Draw 头段 movups×3 三站。
pub const BASIS_REGION_INIT_SITES: [u32; 3] = [0x6f3a_3192, 0x6f3a_31a0, 0x6f3a_31ae];
/// M(+0x750)（＝[`super::M_PING_OFF`] 同槽单源）元素读站三（同域互证）。
pub const M_ELEMENT_READ_SITES: [u32; 3] = [0x6f3a_323e, 0x6f3a_34bf, 0x6f3a_3531];

/// 状态块装配（H5）：首 12 dword＝基矩阵区 48B（3×movdqu 装载域）逐
/// dword 承载；`tail`＝〔+0x30..+0x40〕4 dword（引擎栈残留未装载域＝宿主
/// 显式供给，模型不产值）。`FUN_6f1ab2d0`（[`ACCUM_VA`]）接收者＝状态块、
/// 栈参＝点。
pub fn assemble_point_block(region: &[f32; 12], tail: [f32; 4]) -> super::PointBlock {
    let mut words = [0.0f32; super::W2S_BLOCK_WORDS];
    words[..12].copy_from_slice(region);
    words[12..].copy_from_slice(&tail);
    super::PointBlock { words }
}

/// 逐点管线（H5 承载面）：[`pass_filter`] 日志逐点一站＝状态块重装配（
/// 3×movdqu 形）→[`ACCUM_VA`] 累加；返回逐次累积调用后的状态块序列（
/// S1 fixture「FUN_6f1ab2d0 调用恰 6」同形）。
pub fn point_pipeline(
    gate: u32,
    groups: &[Vec<[f32; 3]>],
    region: &[f32; 12],
    tail: [f32; 4],
) -> Vec<super::PointBlock> {
    let mut blocks = Vec::new();
    for p in pass_filter(gate, groups) {
        let mut b = assemble_point_block(region, tail);
        b.accumulate(&groups[p.group][p.index]);
        blocks.push(b);
    }
    blocks
}

// ─────────────────────────
// I3 基矩阵区恒等初值与渲染矩阵写入站（HUD-EV9 ②；e0333j 摘要 §4 站钉）
// ─────────────────────────

/// `.rdata` 恒等常量（S4.1：`(1.0, 0.0, 0.0, 0.0)`）。
pub const BASIS_IDENTITY_CONST_VA: u32 = 0x6f95_ac20;
/// 恒等行（[`BASIS_IDENTITY_CONST_VA`] 像内值；行＝xmm0 四浮）。
pub const BASIS_IDENTITY_ROW: [f32; 4] = [1.0, 0.0, 0.0, 0.0];
/// 头段 `movaps xmm0,[0x6f95ac20]` 六站（S4.2；站址升序）。
pub const BASIS_IDENTITY_MOVAPS_SITES: [u32; 6] = [
    0x6f3a_315b,
    0x6f3a_316f,
    0x6f3a_317d,
    0x6f3a_318b,
    0x6f3a_3199,
    0x6f3a_31a7,
];
/// 六站槽序（站序→`[ebp−slot]`：前三站＝状态块区 0x170/0x160/0x150，
/// 后三站＝基矩阵区 0x1a0/0x190/0x180——与 [`STATE_BLOCK_SLOT`]/
/// [`BASIS_REGION_SLOTS`] 同域）。
pub const BASIS_IDENTITY_SLOT_ORDER: [u32; 6] = [0x170, 0x160, 0x150, 0x1a0, 0x190, 0x180];
/// `lea ecx,[ebp-0x1a0]` 三站与相邻指令（S4.3–S4.5：站 1 下邻＝movss
/// 装 float、站 2/3 下邻＝`call 0x6f0e3970`）。
pub const BASIS_LEA_SITES: [(u32, &str); 3] = [
    (
        0x6f3a_3228,
        "0x6f3a322e:movss xmm1, dword ptr [ebp - 0x130]",
    ),
    (0x6f3a_34aa, "0x6f3a34b0:call 0x6f0e3970"),
    (0x6f3a_3aa9, "0x6f3a3aaf:call 0x6f0e3970"),
];
/// 渲染矩阵写入体（三 lea 站交体；体级逐式＝沿留）。
pub const MATRIX_WRITE_BODY_VA: u32 = 0x6f0e_3970;

/// 恒等初值面（[`BASIS_IDENTITY_SLOT_ORDER`] 槽序六行＝恒等常量逐槽
/// movaps 装载；站址与槽序一一对应）。恒等初值先于真矩阵装载——头段
/// movups×3＝恒等初值**存储半**（[`BASIS_REGION_INIT_SITES`]，K19 翻面），
/// **真矩阵源＝站 0x6f3a32ba 读设备基 A／0x6f3a32c5 读投影影子**（EV10
/// 定谳；两读覆写恒等初值，见文件尾 [`BASIS_TRUE_SOURCE`] 段）。
pub fn basis_identity_init() -> [(u32, [f32; 4]); 6] {
    let mut rows = [(0u32, [0.0f32; 4]); 6];
    for (i, &slot) in BASIS_IDENTITY_SLOT_ORDER.iter().enumerate() {
        rows[i] = (slot, BASIS_IDENTITY_ROW);
    }
    rows
}

// ─────────────────────────
// EV10 §D/§E 基矩阵真矩阵源（C-EV10-4；K19/K20 翻面；e0333k 摘要 §4/§5＋emu E6）
// ─────────────────────────

/// 真矩阵源定谳（K19）：Draw 基矩阵区承载**设备当前基 A（相机视阵）与投
/// 影影子**，非显式输入——EV8④「头段装载源逐站＝沿留」／EV9 I3「
/// movups×3 真矩阵装载／真矩阵源＝显式输入」读法翻案（S5.2/S5.3＋
/// emu E6.9）。
pub const BASIS_TRUE_SOURCE: &str = "Draw 基矩阵区＝设备当前基 A（FUN_6f0e3a00@0x6f3a32ba 读→[ebp-0x1a0]）与投影影子（FUN_6f0e3910@0x6f3a32c5 读→[ebp-0x280]），两读覆写恒等初值；头段 movaps/movups 六对＝恒等初值 (1,0,0,0) 存储半";
/// 头段六对（`(movaps 站, movups 站, 目标槽)`；站序＝S5.2：前三对＝状态
/// 块区 0x170/0x160/0x150、后三对＝基矩阵区 0x1a0/0x190/0x180；xmm0 在
/// 带内仅由恒等常量装入＝零「从栈装 xmm0」向量读，S5.2/S5.3）。
pub const BASIS_IDENTITY_PAIRS: [(u32, u32, u32); 6] = [
    (0x6f3a_315b, 0x6f3a_3168, 0x170),
    (0x6f3a_316f, 0x6f3a_3176, 0x160),
    (0x6f3a_317d, 0x6f3a_3184, 0x150),
    (0x6f3a_318b, 0x6f3a_3192, 0x1a0),
    (0x6f3a_3199, 0x6f3a_31a0, 0x190),
    (0x6f3a_31a7, 0x6f3a_31ae, 0x180),
];
/// 恒等阵建立站（0x6f3a31b5 `call FUN_6f0d0af0`＝[`IDENTITY_VA`] 同体，
/// 接收者 ecx=[ebp-0x280]＝投影影子槽；S5.4）。
pub const IDENTITY_ARRAY_SITE: u32 = 0x6f3a_31b5;
/// 真矩阵源接收者预置站（0x6f3a3228 `lea ecx,[ebp-0x1a0]`；(0x6f3a3228,
/// 0x6f3a32ba) 区间零 ecx 写站零 call＝ecx 直达＝S5.5/S5.6）。
pub const BASIS_TRUE_LEA_SITE: u32 = 0x6f3a_3228;
/// 读设备基 A 调用站（0x6f3a32ba `call FUN_6f0e3a00`→[ebp-0x1a0]＝真矩
/// 阵源；覆写恒等初值）。
pub const BASIS_TRUE_READ_BASIS_CALL: u32 = 0x6f3a_32ba;
/// 读投影影子调用站（0x6f3a32c5 `call FUN_6f0e3910`→[ebp-0x280]；覆写
/// 恒等阵）。
pub const BASIS_TRUE_READ_PROJ_CALL: u32 = 0x6f3a_32c5;
/// 投影影子栈槽（[ebp-0x280]）／链后基 A 槽（[ebp-0x200]）／链后投影槽
/// （[ebp-0x240]）。
pub const PROJ_SHADOW_SLOT: u32 = 0x280;
pub const POST_CHAIN_BASIS_SLOT: u32 = 0x200;
pub const POST_CHAIN_PROJ_SLOT: u32 = 0x240;
/// 帧相机链门（FUN_6f0a2780，站 0x6f3a32fc；E-0295⑥/E-0297 在档）＝在两
/// 读之后。
pub const CAMERA_CHAIN_GATE_VA: u32 = 0x6f0a_2780;
pub const CAMERA_CHAIN_GATE_SITE: u32 = 0x6f3a_32fc;
/// 链后基 A 读站（0x6f3a331d→[ebp-0x200]）／链后投影读站（0x6f3a3328→
/// [ebp-0x240]）（S5.11/S5.12）。
pub const POST_CHAIN_BASIS_READ_SITE: u32 = 0x6f3a_331d;
pub const POST_CHAIN_PROJ_READ_SITE: u32 = 0x6f3a_3328;
/// 地面多边形体（FUN_6f0d2370，站 0x6f3a336a；ecx=[ebp-0x200]、
/// edx=[ebp-0x240]＝链后两槽；S5.13）。
pub const GROUND_POLY_VA: u32 = 0x6f0d_2370;
pub const GROUND_POLY_SITE: u32 = 0x6f3a_336a;
/// 捕获-恢复站（S5.14–S5.16：0x6f3a34a5 `call FUN_6f0e3940` 投影装载←
/// [ebp-0x280]→0x6f3a34aa lea→0x6f3a34b0 `call FUN_6f0e3970` 基 A 装载←
/// [ebp-0x1a0]＝捕获-恢复往返；emu E6.9 逐位）。
pub const CAPTURE_PROJ_SITE: u32 = 0x6f3a_34a5;
pub const CAPTURE_BASIS_LEA_SITE: u32 = 0x6f3a_34aa;
pub const CAPTURE_BASIS_SITE: u32 = 0x6f3a_34b0;
/// Draw 内 `lea ecx,[ebp-0x1a0]` 恰 3 站（S5.17：0x6f3a3228 真源预置／
/// 0x6f3a34aa 恢复／0x6f3a3aa9 pass2 后恢复）。
pub const BASIS_LEA_3_SITES: [u32; 3] = [0x6f3a_3228, 0x6f3a_34aa, 0x6f3a_3aa9];
/// 逐点状态块累积后装载站（S5.22 两遍同形：三行 movdqu→状态块→累积→
/// 以累积后状态块装基 A）：pass1 累积后 0x6f3a38ea lea→0x6f3a38f0 装基 A；
/// pass2 预址 0x6f3a39d5→累积 [`ACCUM_SITES`] 2→0x6f3a3a00 lea→
/// 0x6f3a3a06 装基 A。
pub const ACCUM_POST_LOAD_P1_SITES: [u32; 2] = [0x6f3a_38ea, 0x6f3a_38f0];
pub const ACCUM_PREADDRESS_P2_SITE: u32 = 0x6f3a_39d5;
pub const ACCUM_POST_LOAD_P2_SITES: [u32; 2] = [0x6f3a_3a00, 0x6f3a_3a06];
/// Draw 内基 A 装载（FUN_6f0e3970）四站分类（S5.23）：恢复捕获基 A 两站
/// （[ebp-0x1a0]＝[`CAPTURE_BASIS_SITE`]/0x6f3a3aaf）＋逐点状态块两站
/// （[ebp-0x170]＝0x6f3a38f0/[`ACCUM_POST_LOAD_P2_SITES`] 1）。
pub const BASIS_LOAD_4_SITES: [u32; 4] = [0x6f3a_34b0, 0x6f3a_38f0, 0x6f3a_3a06, 0x6f3a_3aaf];

// 设备链钉（E-0254/E-0268/E-0295/E-0304 在档链字节互证；S4）
/// 设备单例全局（thunk `mov ecx,[0x6fbc5420]`）。
pub const DEVICE_SINGLETON_VA: u32 = 0x6fbc_5420;
/// 基 A 写 thunk 13 字节（[`MATRIX_WRITE_BODY_VA`]＝FUN_6f0e3970；S4.1 字
/// 节钉 `518b0d2054bc6f8b01ff5050c3`＝push ecx/mov ecx,[单例]/mov eax,[ecx]/
/// call [eax+0x50]（槽 20）/ret）。
pub const BASIS_WRITE_THUNK_BYTES: [u8; 13] = [
    0x51, 0x8b, 0x0d, 0x20, 0x54, 0xbc, 0x6f, 0x8b, 0x01, 0xff, 0x50, 0x50, 0xc3,
];
/// 基 A 读 thunk 13 字节（[`DEVICE_BASIS_A_READ_VA`]＝FUN_6f0e3a00；S4.7
/// 字节钉 `518b0d2054bc6fe834390000c3`＝尾 `call FUN_6f0e7340`）。
pub const BASIS_READ_THUNK_BYTES: [u8; 13] = [
    0x51, 0x8b, 0x0d, 0x20, 0x54, 0xbc, 0x6f, 0xe8, 0x34, 0x39, 0x00, 0x00, 0xc3,
];
/// 设备虚表（CGxDeviceOpenGl）与槽 19/20/21 体（S4.3）。
pub const DEVICE_VT_VA: u32 = 0x6f95_d960;
pub const DEVICE_SLOT19_BODY_VA: u32 = 0x6f0f_1100;
pub const DEVICE_SLOT20_BODY_VA: u32 = 0x6f0f_11b0;
pub const DEVICE_SLOT21_BODY_VA: u32 = 0x6f0f_12c0;
/// 设备 ctx 域：基 A +0x13c（48B）/投影影子 +0xfc（64B）/脏旗 +0xbe0。
pub const DEVICE_CTX_BASIS_OFF: usize = 0x13c;
pub const DEVICE_CTX_PROJ_OFF: usize = 0xfc;
pub const DEVICE_CTX_DIRTY_OFF: usize = 0xbe0;
/// 写入核（FUN_6f0e71a0 11 条：3×movdqu 平拷 12 浮→ctx+0x13c）／读体
/// （FUN_6f0e7340 11 条：out←ctx+0x13c）／投影影子读体（FUN_6f0e70a0
/// 13 条）/影子写体（FUN_6f0e7100 13 条）（S4.5–S4.8）。
pub const BASIS_WRITE_CORE_VA: u32 = 0x6f0e_71a0;
pub const BASIS_READ_CORE_VA: u32 = 0x6f0e_7340;
pub const PROJ_SHADOW_READ_CORE_VA: u32 = 0x6f0e_70a0;
pub const PROJ_SHADOW_WRITE_CORE_VA: u32 = 0x6f0e_7100;
/// 基 A 读 thunk（FUN_6f0e3a00）／投影影子读 thunk（FUN_6f0e3910）／投影
/// 装载 thunk（FUN_6f0e3940→槽 19 [eax+0x4c]）／槽 21 thunk（FUN_6f0e39e0
/// →[eax+0x54]）（S4.2/S4.7）。
pub const DEVICE_BASIS_A_READ_VA: u32 = 0x6f0e_3a00;
pub const DEVICE_PROJ_SHADOW_READ_VA: u32 = 0x6f0e_3910;
pub const DEVICE_PROJ_WRITE_VA: u32 = 0x6f0e_3940;
pub const DEVICE_SLOT21_THUNK_VA: u32 = 0x6f0e_39e0;
/// K20（勘误已定谳，本档随窗翻面）：基 A 写 thunk [`MATRIX_WRITE_BODY_VA`]
/// E8 站指令级全镜像恰 **20 站 12 宿主**（S4.9；E-0295「全库 16 站」漏计
/// Draw×4＝0x6f3a34b0/38f0/3a06/3aaf；其 procedure_callers 在档 11 宿主同
/// 漏＝假阴性通道实证，S8.5）。
pub const K20_NOTE: &str = "基 A 写 thunk FUN_6f0e3970 全镜像恰 20 站 12 宿主（E-0295 十六站漏计 Draw FUN_6f3a3120×4：0x6f3a34b0/38f0/3a06/3aaf）＝K20 翻面";
pub const BASIS_WRITE_ALL_IMAGE_SITES: [u32; 20] = [
    0x6f0d_f00c,
    0x6f0d_f05b,
    0x6f0d_f285,
    0x6f0d_f4aa,
    0x6f17_5796,
    0x6f19_0154,
    0x6f19_0366,
    0x6f19_e0ae,
    0x6f19_e1b9,
    0x6f37_890e,
    0x6f37_8980,
    0x6f39_b4dc,
    0x6f3a_34b0,
    0x6f3a_38f0,
    0x6f3a_3a06,
    0x6f3a_3aaf,
    0x6f3a_cdc2,
    0x6f3a_cfaa,
    0x6f87_abc1,
    0x6f87_b0e3,
];
/// K20 Draw 内四站（＝E-0295 漏计面；[`BASIS_LOAD_4_SITES`] 同站）。
pub const K20_DRAW_SITES: [u32; 4] = [0x6f3a_34b0, 0x6f3a_38f0, 0x6f3a_3a06, 0x6f3a_3aaf];
/// K20 宿主数／E-0295 EX28 在档站数（⊂本表非 Draw 十六站，S4.10/S8.1）。
pub const K20_HOST_COUNT: usize = 12;
pub const K20_EX28_ARCHIVE_COUNT: usize = 16;
/// 基 A 读 thunk 站表（FUN_6f0e3a00 13 站；S4.11）。
pub const BASIS_READ_BASIS_SITES: [u32; 13] = [
    0x6f0d_ef14,
    0x6f0d_f473,
    0x6f18_fdf2,
    0x6f19_e09e,
    0x6f36_85d0,
    0x6f37_3a4c,
    0x6f37_88d5,
    0x6f39_b3db,
    0x6f3a_32ba,
    0x6f3a_331d,
    0x6f3a_cd67,
    0x6f87_aba1,
    0x6f87_cef5,
];
/// 投影影子读 thunk 站表（FUN_6f0e3910 11 站；S4.11；两表 Draw 各占 2）。
pub const BASIS_READ_PROJ_SITES: [u32; 11] = [
    0x6f0d_ef0c,
    0x6f0d_f46b,
    0x6f18_fdfd,
    0x6f36_85db,
    0x6f37_3a54,
    0x6f37_88e0,
    0x6f39_b3e6,
    0x6f3a_32c5,
    0x6f3a_3328,
    0x6f3a_cd72,
    0x6f87_cf00,
];
