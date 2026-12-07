//! cliff 带设备态机位与 GL 施加站（CliffGlState；E-0300 增补十 A／B／C 节消费·W11 写码窗；
//! 增补十一 C／E／F.3／F.4 节消费·W13 写码窗：上电初值与 `bit5` 差量门修正 W12-4、混合／alpha 6 项表界定谳；
//! 零新 REA job）。投影 pass 与回退绘制两路的「站×值×条件」在此落码；最终像素实值归运行期 J6。
//!
//! # 证据契约（真字节对拍；摘要 `evidence/summaries/e0300-w10-statetable-probe.txt`
//! 一／二节 ＋ `evidence/summaries/e0300-w12-zbounds-predicates.txt` 三／五节）
//!
//! | 体 | 式 | 本层转录 |
//! |---|---|---|
//! | 极性 `FUN_6f0ea2a0(base,record,bit)` | `effective = base & ~record & (1<<bit)`，非零回 1；`FUN_6f0e8630`→`6f0e3ee0`→`6f0e4520×2`→`6f0e44a0×2` 上电实测 `base(+0x388)=0x7f`、`record(+0x38c)=0`、`shadow_base(+0x504)=0x7f`、`shadow_record(+0x508)=0`、`depth_mask(+0x574)=1`（W12-4）；建 GL 上下文时 `FUN_6f0ea500` 重放 `(0x7f,0)` | [`effective`]·[`DeviceState::fresh`]·[`DeviceState::initial_replay_calls`] |
//! | 差量门 `FUN_6f0eb3c0` | `eff_now=base&~record&bit`、`eff_prev=shadow_base&~shadow_record&bit`、`*out=eff_now!=0`、`needs_apply=(eff_now!=eff_prev)`；`FUN_6f0eaa60` 头 `base==shadow_base ∧ record==shadow_record` ⇒ 整函数早退；`bit5`（`glDrawBuffer`）传 `record=0, recordShadow=0`（只随 `base` 变化，W12-4） | [`diff_apply`]·[`DeviceState::apply`] |
//! | 施加器 `FUN_6f0eaa60` 六位 | bit0=`GL_LIGHTING(0xb50)`；bit1=`GL_FOG(0xb60)`；bit2=`glDepthFunc`（eff⇒`GL_LEQUAL(0x203)`／非 eff⇒`GL_ALWAYS(0x207)`）；bit3=`glDepthMask`（`FUN_6f0ea4d0`，缓存 `ctx+0x574`）；bit4=`GL_CULL_FACE(0xb44)`；bit5=`glDrawBuffer`（eff⇒`GL_BACK(0x405)`／非 eff⇒`GL_FRONT(0x404)`，忽略 `record`） | [`GlCall`] |
//! | 纹理单元＋混合 `FUN_6f0eb230` | 单元数 `ctx+0xac`（地形=1）：mode 0⇒关 `GL_TEXTURE_2D(0xde1)`＋关 `GL_TEXTURE_COORD_ARRAY(0x8078)`；否则开＋`glBindTexture(texobj+0x30)`＋`glTexEnvi(GL_TEXTURE_ENV 0x2300, GL_TEXTURE_ENV_MODE 0x2200, mode==1?GL_MODULATE 0x2100:GL_DECAL 0x2101)`＋开 0x8078。blend mode `ctx+0x3a0`（合法域 `0..=5`）：0⇒关 `GL_BLEND(0xbe2)`＋关 `GL_ALPHA_TEST(0xbc0)`；否则开＋`glBlendFunc(SRC[mode],DST[mode])`＋开 alpha test＋`glAlphaFunc(GL_GEQUAL 0x206, ALPHAREF[mode]/255)` | [`texture_unit_calls`]·[`blend_calls`]·[`alpha_ref`] |
//! | 混合双表（6 项定谳） | `BLEND_SRC@0x6fb66c30`（6×4B）＋`BLEND_DST@0x6fb66c48`（6×4B），与 D3D 对偶表及 `device/submitband.rs` E-0234 一致；紧邻 `0x6fb66c60` 系 `FOG_MODE`（`0x2601/0x800/0x801`），mode≥6 为越界读不具备混合语义；`glBlendEquation` 未导入⇒恒 `GL_FUNC_ADD` | [`BLEND_TABLE`]·[`BLEND_SRC_TABLE`]·[`BLEND_DST_TABLE`]·[`blend_src`]·[`blend_dst`] |
//! | alpha 表 `FUN_6f0e5200(mode)`（6 项定谳） | `ALPHAREF@0x6fb66618`＝`[0xff,0xc0,0x4,0x4,0x4,0x4]`（6 项）；紧邻 `0x6fb66630=0x20` 系独立全局色深变量 | [`ALPHAREF_TABLE`] |
//! | 材质槽索引器 `FUN_6f0e3710→6f0e6530→6f0e53e0→6f0e54f0→vt+0x1 6f0ea310` | slot0=`glPolygonOffset(factor×−16.0,−1.0)`＋`GL_POLYGON_OFFSET_FILL(0x8037)`；slot1=`glMaterialfv(GL_FRONT_AND_BACK 0x408, GL_AMBIENT_AND_DIFFUSE 0x1602, color)`；slot2=`glMaterialfv(0x408, GL_EMISSION 0x1600, color)`；slot3=`GL_NORMALIZE(0xba1)` 开关；实参 `(1,&[0x6fb6a508]=0xffffffff)`＝**slot1 复位为白** | [`material_polygon_offset`]·[`material_ambient_diffuse`]·[`material_emission`]·[`material_normalize`]·[`MATERIAL_AD_WHITE`] |
//! | 投影 pass `FUN_6f737500` | record=0（全清→全用基态）；unit0 mode=1（`GL_MODULATE`）；texobj=`[[块+0x78]+8]`；blend mode=fmt=2 ⇒ `LIGHTING on, FOG on(pref), LEQUAL, DepthMask ON, CULL on, BACK`＋`{SRC_ALPHA,ONE_MINUS_SRC_ALPHA}`＋`GEQUAL(4/255)` | [`PROJECTION_RECORD`]·[`PROJECTION_UNIT_MODE`]·[`PROJECTION_BLEND_MODE`]·[`projection_effective`] |
//! | 回退绘制 `FUN_6f737310` 类号索引 | `state=*(u32*)(0x6fa585a0+4*(classId+6*bit9))`、`fmt=*(u32*)(0x6fa585d0+4*classId)`；六类 state＝`[0x9,0x9,0xd,0xd,0x8,0xd]`（bit9 不改值）、fmt 全 2；生效态：class0(影)/class1(选圈)＝Lighting OFF／LEQUAL／DepthMask OFF；class2/3/5(标记)＝Lighting OFF／ALWAYS／DepthMask OFF；class4(UberSplat，W12-4 正名)＝Lighting ON／LEQUAL／DepthMask OFF | [`fallback_class`]·[`CLASS_STATE`]·[`CLASS_FMT`] |
//!
//! # 边界（如实）
//!
//! - 本层到 GL 站为止：状态布尔／枚举／表值与上电初值已静态闭合；两路实际 framebuffer 像素与
//!   sampled shadow texel 实值＝运行期面（他机配方 J6），本层不宣称。
//! - 混合表与 alpha 表已按增补十一 E 节收紧为合法域 `mode ∈ 0..=5`（越界返回 `None`）。

// ── 地址锚 ──

/// `FUN_6f0e8630`（`CGxDeviceOpenGl` ctor：调 `6f0e3ee0`→`6f0e4520×2`→`6f0e44a0×2`）。
pub const FN_GL_CTOR: u32 = 0x6f0e_8630;
/// `FUN_6f0e3ee0`（`CGxDevice` 基类构造：置 `base=+0x388=0x7f`、`shadow_base=+0x504=0x7f`）。
pub const FN_BASE_CTOR: u32 = 0x6f0e_3ee0;
/// `FUN_6f0e4520`（状态块构造：调 `FUN_6f0e44a0` 清 6 dword）。
pub const FN_STATE_BLOCK_CTOR: u32 = 0x6f0e_4520;
/// `FUN_6f0e44a0`（24B／6 dword 清零构造体；同时为 `BindBlockB08` thunk `0x6f017a50` 真目标，W12-1）。
pub const FN_STATE_BLOCK_ZERO: u32 = 0x6f0e_44a0;
/// `FUN_6f0ea500`（建 GL 上下文时全量重放 `(shadow_base=0x7f, shadow_record=0)` 并置 `ctx+0x520=1`）。
pub const FN_GL_REPLAY: u32 = 0x6f0e_a500;
/// `FUN_6f0ea2a0`（极性：`effective = base & ~record & bit`）。
pub const FN_STATE_EFFECTIVE: u32 = 0x6f0e_a2a0;
/// `FUN_6f0eaa60`（六位施加器，含整函数早退）。
pub const FN_STATE_APPLY: u32 = 0x6f0e_aa60;
/// `FUN_6f0eb3c0`（差量门）。
pub const FN_STATE_DIFF: u32 = 0x6f0e_b3c0;
/// `FUN_6f0eaa30`（predraw 入口）。
pub const FN_PREDRAW: u32 = 0x6f0e_aa30;
/// `FUN_6f0eb230`（纹理单元＋混合）。
pub const FN_TEXTURE_BLEND: u32 = 0x6f0e_b230;
/// `FUN_6f0e5200`（alpha 参考取表）。
pub const FN_ALPHA_REF: u32 = 0x6f0e_5200;
/// `FUN_6f0e5220`（record 脏查询，纹理混合守卫）。
pub const FN_RECORD_DIRTY: u32 = 0x6f0e_5220;
/// `FUN_6f0ea4d0`（depth mask 施加：缓存 `ctx+0x574`）。
pub const FN_DEPTH_MASK: u32 = 0x6f0e_a4d0;
/// `FUN_6f0ea2d0`（fog 位施加）。
pub const FN_FOG_BIT: u32 = 0x6f0e_a2d0;
/// `FUN_6f0e3710`（材质槽索引器入口）。
pub const FN_MATERIAL_SLOTS: u32 = 0x6f0e_3710;
/// `FUN_6f0e6530`（槽索引器第二跳）。
pub const FN_MATERIAL_CHAIN: u32 = 0x6f0e_6530;
/// `FUN_6f0e53e0`（按索引设备缓存）。
pub const FN_MATERIAL_CACHE: u32 = 0x6f0e_53e0;
/// `FUN_6f0e54f0`（缓存冲刷）。
pub const FN_MATERIAL_FLUSH: u32 = 0x6f0e_54f0;
/// `FUN_6f0ea310`（设备 vt 槽 1：材质槽施加）。
pub const FN_MATERIAL_SLOT: u32 = 0x6f0e_a310;

/// 混合 SRC 表基址 `0x6fb66c30`（DST 表 `0x6fb66c48`＝基址 +6 dword）。
pub const BLEND_TABLE_VA: u32 = 0x6fb6_6c30;
/// alpha 参考表基址 `0x6fb66618`。
pub const ALPHAREF_VA: u32 = 0x6fb6_6618;
/// 回退类号 state 表基址 `0x6fa585a0`（两行×6 类）。
pub const CLASS_STATE_VA: u32 = 0x6fa5_85a0;
/// 回退类号 fmt 表基址 `0x6fa585d0`。
pub const CLASS_FMT_VA: u32 = 0x6fa5_85d0;
/// 1/255 除法常数 `@0x6f95fa08`。
pub const INV_255_VA: u32 = 0x6f95_fa08;

// ── GL 枚举名 ──

/// `GL_LIGHTING`。
pub const GL_LIGHTING: u32 = 0x0b50;
/// `GL_FOG`。
pub const GL_FOG: u32 = 0x0b60;
/// `GL_CULL_FACE`。
pub const GL_CULL_FACE: u32 = 0x0b44;
/// `GL_LEQUAL`。
pub const GL_LEQUAL: u32 = 0x0203;
/// `GL_ALWAYS`。
pub const GL_ALWAYS: u32 = 0x0207;
/// `GL_BACK`。
pub const GL_BACK: u32 = 0x0405;
/// `GL_FRONT`。
pub const GL_FRONT: u32 = 0x0404;
/// `GL_TEXTURE_2D`。
pub const GL_TEXTURE_2D: u32 = 0x0de1;
/// `GL_TEXTURE_COORD_ARRAY`（`glEnableClientState`）。
pub const GL_TEXTURE_COORD_ARRAY: u32 = 0x8078;
/// `GL_TEXTURE_ENV`。
pub const GL_TEXTURE_ENV: u32 = 0x2300;
/// `GL_TEXTURE_ENV_MODE`。
pub const GL_TEXTURE_ENV_MODE: u32 = 0x2200;
/// `GL_MODULATE`。
pub const GL_MODULATE: u32 = 0x2100;
/// `GL_DECAL`。
pub const GL_DECAL: u32 = 0x2101;
/// `GL_BLEND`。
pub const GL_BLEND: u32 = 0x0be2;
/// `GL_ALPHA_TEST`。
pub const GL_ALPHA_TEST: u32 = 0x0bc0;
/// `GL_GEQUAL`。
pub const GL_GEQUAL: u32 = 0x0206;
/// `GL_SRC_ALPHA`。
pub const GL_SRC_ALPHA: u32 = 0x0302;
/// `GL_ONE_MINUS_SRC_ALPHA`。
pub const GL_ONE_MINUS_SRC_ALPHA: u32 = 0x0303;
/// `GL_POLYGON_OFFSET_FILL`。
pub const GL_POLYGON_OFFSET_FILL: u32 = 0x8037;
/// `GL_FRONT_AND_BACK`。
pub const GL_FRONT_AND_BACK: u32 = 0x0408;
/// `GL_AMBIENT_AND_DIFFUSE`。
pub const GL_AMBIENT_AND_DIFFUSE: u32 = 0x1602;
/// `GL_EMISSION`。
pub const GL_EMISSION: u32 = 0x1600;
/// `GL_NORMALIZE`。
pub const GL_NORMALIZE: u32 = 0x0ba1;

// ── 状态基底与静态表 ──

/// base mask 初值（`ctx+0x388`，bit0..6 全开）。
pub const BASE_INIT: u32 = 0x7f;
/// 已施加 shadow base 上电初值（`ctx+0x504`，`FUN_6f0e3ee0@0x6f0e43e3` 写 `0x7f`；W12-4）。
pub const SHADOW_BASE_INIT: u32 = 0x7f;
/// `depth_mask_cache` 上电初值（`ctx+0x574=1`；W12-4）。
pub const DEPTH_MASK_INIT: bool = true;
/// 施加器覆盖的位数（bit0..5）。
pub const APPLIER_BITS: u32 = 6;
/// 施加器位掩码。
pub const APPLIER_MASK: u32 = (1 << APPLIER_BITS) - 1;
/// 混合／alpha 表合法档数（`mode 0..=5`；增补十一 E 节定谳，与 `device/submitband.rs` E-0234 一致）。
pub const BLEND_MODE_COUNT: usize = 6;

/// 混合 SRC 因子表 `@0x6fb66c30`（6 项：`mode 0..=5`）。
pub const BLEND_SRC_TABLE: [u32; BLEND_MODE_COUNT] = [1, 0x302, 0x302, 0x302, 0x306, 0x306];
/// 混合 DST 因子表 `@0x6fb66c48`（6 项：`mode 0..=5`；紧邻 `0x6fb66c60` 系 `FOG_MODE` 非混合项）。
pub const BLEND_DST_TABLE: [u32; BLEND_MODE_COUNT] = [0, 0x303, 0x303, 1, 0, 0x300];
/// 混合因子对表（6 项 `(src, dst)`，`mode 0..=5`；增补十一 F.4 收紧）。
pub const BLEND_TABLE: [(u32, u32); BLEND_MODE_COUNT] = [
    (1, 0),
    (0x302, 0x303),
    (0x302, 0x303),
    (0x302, 1),
    (0x306, 0),
    (0x306, 0x300),
];
/// alpha 参考表 `@0x6fb66618`（6 项：`mode 0..=5`；紧邻 `0x6fb66630=0x20` 系独立全局色深变量）。
pub const ALPHAREF_TABLE: [u8; BLEND_MODE_COUNT] = [0xff, 0xc0, 0x4, 0x4, 0x4, 0x4];
/// 回退类号 state 表（两行 6 类，bit9 行同值）。
pub const CLASS_STATE: [u32; 12] = [0x9, 0x9, 0xd, 0xd, 0x8, 0xd, 0x9, 0x9, 0xd, 0xd, 0x8, 0xd];
/// 回退类号 fmt 表（六类全 2）。
pub const CLASS_FMT: [u32; 6] = [2, 2, 2, 2, 2, 2];

/// 投影 pass `FUN_6f737500` 的 record（全清）。
pub const PROJECTION_RECORD: u32 = 0;
/// 投影 pass 的 unit0 mode（`GL_MODULATE`）。
pub const PROJECTION_UNIT_MODE: u32 = 1;
/// 投影 pass 的混合档（ctx+0x3a0＝fmt）。
pub const PROJECTION_BLEND_MODE: u32 = 2;
/// 回退绘制的混合档（同投影）。
pub const FALLBACK_BLEND_MODE: u32 = 2;
/// 地形线的单元数（`ctx+0xac`）。
pub const TERRAIN_UNIT_COUNT: u32 = 1;
/// 回退绘制的内部 mode（`FUN_6f0e3520(4,…)`⇒`GL_TRIANGLE_STRIP`）。
pub const FALLBACK_DRAW_MODE: u32 = 4;

/// 材质槽 1 复位色（`FUN_6f0e3710(1, -1)`⇒白）。
pub const MATERIAL_AD_WHITE: [u8; 4] = [255, 255, 255, 255];

// ── 极性／差量门 ──

/// `FUN_6f0ea2a0`：`effective(bit) = (base & !record & (1<<bit)) != 0`。
pub const fn effective(base: u32, record: u32, bit: u32) -> bool {
    base & !record & (1u32 << bit) != 0
}

/// `FUN_6f0eb3c0`：返回 `(needs_apply, 生效布尔)`。
pub const fn diff_apply(
    base: u32,
    shadow_base: u32,
    record: u32,
    shadow_record: u32,
    bit: u32,
) -> (bool, bool) {
    let now = effective(base, record, bit);
    let prev = effective(shadow_base, shadow_record, bit);
    (now != prev, now)
}

/// 六位生效掩码（bit0..5）。
pub const fn effective_mask(base: u32, record: u32) -> u32 {
    base & !record & APPLIER_MASK
}

// ── GL 调用（设备槽面） ──

/// 设备态／纹理／材质站上的一次 GL 调用（枚举面；不含 GL 内部状态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlCall {
    /// `glEnable(cap)`。
    Enable(u32),
    /// `glDisable(cap)`。
    Disable(u32),
    /// `glDepthFunc(func)`。
    DepthFunc(u32),
    /// `glDepthMask(flag)`。
    DepthMask(bool),
    /// `glDrawBuffer(mode)`。
    DrawBuffer(u32),
    /// `glEnableClientState/glDisableClientState(GL_TEXTURE_COORD_ARRAY)`（`on`）。
    ClientTexCoordArray(bool),
    /// `glBindTexture(GL_TEXTURE_2D, texobj+0x30)`（纹理对象 handle）。
    BindTexture(u32),
    /// `glTexEnvi(GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, mode)`。
    TexEnvMode(u32),
    /// `glBlendFunc(src, dst)`。
    BlendFunc(u32, u32),
    /// `glAlphaFunc(GL_GEQUAL, ref/255)`（ref 为原字节，除法常数 `@0x6f95fa08`）。
    AlphaFunc(u8),
    /// `glPolygonOffset(factor, units)`（位型）。
    PolygonOffset(u32, u32),
    /// `glMaterialfv(GL_FRONT_AND_BACK, GL_AMBIENT_AND_DIFFUSE, color)`。
    MaterialAmbientDiffuse([u8; 4]),
    /// `glMaterialfv(GL_FRONT_AND_BACK, GL_EMISSION, color)`。
    MaterialEmission([u8; 4]),
    /// `GL_NORMALIZE` 开关。
    Normalize(bool),
}

impl GlCall {
    /// 站面文本（审计／测试）。
    pub fn text(self) -> String {
        match self {
            Self::Enable(cap) => format!("enable {cap:#x}"),
            Self::Disable(cap) => format!("disable {cap:#x}"),
            Self::DepthFunc(f) => format!("depthfunc {f:#x}"),
            Self::DepthMask(on) => format!("depthmask {}", u8::from(on)),
            Self::DrawBuffer(m) => format!("drawbuffer {m:#x}"),
            Self::ClientTexCoordArray(on) => format!("clienttexcoord {}", u8::from(on)),
            Self::BindTexture(t) => format!("bindtex {t}"),
            Self::TexEnvMode(m) => format!("texenv {m:#x}"),
            Self::BlendFunc(s, d) => format!("blendfunc {s:#x} {d:#x}"),
            Self::AlphaFunc(r) => format!("alphafunc {r}"),
            Self::PolygonOffset(f, u) => format!("polygonoffset {f:#010x} {u:#010x}"),
            Self::MaterialAmbientDiffuse(c) => format!(
                "material-ad {:02x}{:02x}{:02x}{:02x}",
                c[0], c[1], c[2], c[3]
            ),
            Self::MaterialEmission(c) => {
                format!(
                    "material-em {:02x}{:02x}{:02x}{:02x}",
                    c[0], c[1], c[2], c[3]
                )
            }
            Self::Normalize(on) => format!("normalize {}", u8::from(on)),
        }
    }
}

/// 设备态机（`ctx+0x388`／`+0x38c`＋已施加 shadow `+0x504`／`+0x508`＋`depth_mask_cache` `+0x574`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceState {
    /// base mask（`ctx+0x388`；构造 `0x7f`）。
    pub base: u32,
    /// record mask（`ctx+0x38c`；绑定块的 EDX）。
    pub record: u32,
    /// 已施加 base（`ctx+0x504`；上电构造 `0x7f`，W12-4）。
    pub shadow_base: u32,
    /// 已施加 record（`ctx+0x508`；上电构造 `0`，W12-4）。
    pub shadow_record: u32,
    /// depth mask 缓存（`ctx+0x574`；上电构造 `true`，`FUN_6f0ea4d0` 去重）。
    pub depth_mask: bool,
}

impl DeviceState {
    /// 原版 `CGxDeviceOpenGl` 上电初值（`FUN_6f0e8630`→`6f0e3ee0`→`6f0e4520×2`→`6f0e44a0×2`，W12-4）：
    /// `base=0x7f, record=0, shadow_base=0x7f, shadow_record=0, depth_mask=true`。
    /// 建 GL 上下文时由 `FUN_6f0ea500`（[`Self::initial_replay_calls`]）把 `(0x7f, 0)` 重放进 GL。
    pub const fn fresh() -> Self {
        Self {
            base: BASE_INIT,
            record: 0,
            shadow_base: SHADOW_BASE_INIT,
            shadow_record: 0,
            depth_mask: DEPTH_MASK_INIT,
        }
    }

    /// 显式 shadow 初值形（`depth_mask` 取 `shadow` 的 bit3 生效值）。
    pub const fn with_shadows(
        base: u32,
        record: u32,
        shadow_base: u32,
        shadow_record: u32,
    ) -> Self {
        Self {
            base,
            record,
            shadow_base,
            shadow_record,
            depth_mask: effective(shadow_base, shadow_record, 3),
        }
    }

    /// `FUN_6f0ea500`：建 GL 上下文时把 `(shadow_base=0x7f, shadow_record=0)` 全量重放进 GL 的 6 条调用。
    pub fn initial_replay_calls() -> Vec<GlCall> {
        vec![
            cap_switch(GL_LIGHTING, effective(SHADOW_BASE_INIT, 0, 0)),
            cap_switch(GL_FOG, effective(SHADOW_BASE_INIT, 0, 1)),
            GlCall::DepthFunc(if effective(SHADOW_BASE_INIT, 0, 2) {
                GL_LEQUAL
            } else {
                GL_ALWAYS
            }),
            GlCall::DepthMask(effective(SHADOW_BASE_INIT, 0, 3)),
            cap_switch(GL_CULL_FACE, effective(SHADOW_BASE_INIT, 0, 4)),
            GlCall::DrawBuffer(if SHADOW_BASE_INIT & (1 << 5) != 0 {
                GL_BACK
            } else {
                GL_FRONT
            }),
        ]
    }

    /// 整函数早退条件（`base==shadow_base ∧ record==shadow_record`）。
    pub const fn at_rest(&self) -> bool {
        self.base == self.shadow_base && self.record == self.shadow_record
    }

    /// `FUN_6f0eaa60`：逐位差量门→GL 调用；施加后回写 shadow。
    ///
    /// - bit5（`glDrawBuffer`，`0x6f0eabbb..0x6f0eabf0`）向差量门传 `record=0, recordShadow=0`（W12-4）；
    /// - bit3（`glDepthMask`，`FUN_6f0ea4d0`）按 `self.depth_mask`（`ctx+0x574`）去重。
    pub fn apply(&mut self) -> Vec<GlCall> {
        if self.at_rest() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for bit in 0..APPLIER_BITS {
            let (needs, on) = if bit == 5 {
                diff_apply(self.base, self.shadow_base, 0, 0, 5)
            } else {
                diff_apply(
                    self.base,
                    self.shadow_base,
                    self.record,
                    self.shadow_record,
                    bit,
                )
            };
            if !needs {
                continue;
            }
            match bit {
                0 => out.push(cap_switch(GL_LIGHTING, on)),
                1 => out.push(cap_switch(GL_FOG, on)),
                2 => out.push(GlCall::DepthFunc(if on { GL_LEQUAL } else { GL_ALWAYS })),
                3 => {
                    if on != self.depth_mask {
                        out.push(GlCall::DepthMask(on));
                        self.depth_mask = on;
                    }
                }
                4 => out.push(cap_switch(GL_CULL_FACE, on)),
                _ => out.push(GlCall::DrawBuffer(if on { GL_BACK } else { GL_FRONT })),
            }
        }
        self.shadow_base = self.base;
        self.shadow_record = self.record;
        out
    }

    /// 设定 record 并施加（绑定块提交；等价 `FUN_6f0e34b0`→predraw 的态施加）。
    pub fn apply_record(&mut self, record: u32) -> Vec<GlCall> {
        self.record = record;
        self.apply()
    }
}

const fn cap_switch(cap: u32, on: bool) -> GlCall {
    if on {
        GlCall::Enable(cap)
    } else {
        GlCall::Disable(cap)
    }
}

// ── 纹理单元与混合 ──

/// 一个纹理单元的状态（`ctx+0xac` 循环项）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitState {
    /// mode（0＝关纹理；1＝`GL_MODULATE`；否则 `GL_DECAL`）。
    pub mode: u32,
    /// `texobj+0x30` 的 GL 纹理名（mode 0 不消费）。
    pub texture: u32,
}

/// `FUN_6f0eb230` 单元循环：逐单元 mode 0 关纹理；否则开＋绑定＋`glTexEnvi`。
pub fn texture_unit_calls(units: &[UnitState]) -> Vec<GlCall> {
    let mut out = Vec::with_capacity(units.len() * 4);
    for u in units {
        if u.mode == 0 {
            out.push(GlCall::Disable(GL_TEXTURE_2D));
            out.push(GlCall::ClientTexCoordArray(false));
        } else {
            out.push(GlCall::Enable(GL_TEXTURE_2D));
            out.push(GlCall::BindTexture(u.texture));
            out.push(GlCall::TexEnvMode(if u.mode == 1 {
                GL_MODULATE
            } else {
                GL_DECAL
            }));
            out.push(GlCall::ClientTexCoordArray(true));
        }
    }
    out
}

/// `FUN_6f0e5200(mode)`：alpha 参考原字节；越表＝`None`。
pub fn alpha_ref(mode: u32) -> Option<u8> {
    ALPHAREF_TABLE.get(mode as usize).copied()
}

/// 混合 SRC 因子（`0x6fb66c30`，合法域 `0..=5`）；越表＝`None`。
pub fn blend_src(mode: u32) -> Option<u32> {
    BLEND_SRC_TABLE.get(mode as usize).copied()
}

/// 混合 DST 因子（`0x6fb66c48`，合法域 `0..=5`）；越表＝`None`。
pub fn blend_dst(mode: u32) -> Option<u32> {
    BLEND_DST_TABLE.get(mode as usize).copied()
}

/// `FUN_6f0eb230` 混合段：mode 0 关 blend＋alpha test；否则开＋`glBlendFunc`＋`glAlphaFunc`。
/// `glBlendEquation` 未导入 ⇒ 恒 `GL_FUNC_ADD`（不在调用流内）。
pub fn blend_calls(mode: u32) -> Vec<GlCall> {
    if mode == 0 {
        return vec![GlCall::Disable(GL_BLEND), GlCall::Disable(GL_ALPHA_TEST)];
    }
    let (Some(src), Some(dst), Some(alpha)) = (blend_src(mode), blend_dst(mode), alpha_ref(mode))
    else {
        return Vec::new();
    };
    vec![
        GlCall::Enable(GL_BLEND),
        GlCall::BlendFunc(src, dst),
        GlCall::Enable(GL_ALPHA_TEST),
        GlCall::AlphaFunc(alpha),
    ]
}

// ── 材质槽索引器（C 节正名） ──

/// slot0：`glPolygonOffset(factor×−16.0, −1.0)`＋`GL_POLYGON_OFFSET_FILL` 开。
pub fn material_polygon_offset(factor: f32) -> Vec<GlCall> {
    vec![
        GlCall::PolygonOffset((factor * -16.0).to_bits(), (-1.0f32).to_bits()),
        GlCall::Enable(GL_POLYGON_OFFSET_FILL),
    ]
}

/// slot1：`glMaterialfv(GL_FRONT_AND_BACK, GL_AMBIENT_AND_DIFFUSE, color)`。
pub fn material_ambient_diffuse(color: [u8; 4]) -> GlCall {
    GlCall::MaterialAmbientDiffuse(color)
}

/// slot2：`glMaterialfv(GL_FRONT_AND_BACK, GL_EMISSION, color)`。
pub fn material_emission(color: [u8; 4]) -> GlCall {
    GlCall::MaterialEmission(color)
}

/// slot3：`GL_NORMALIZE` 开关。
pub fn material_normalize(on: bool) -> GlCall {
    GlCall::Normalize(on)
}

/// `FUN_6f0e3710(1, &0xffffffff)`：slot1 复位白（绑定块尾调）。
pub fn material_reset_ad() -> GlCall {
    material_ambient_diffuse(MATERIAL_AD_WHITE)
}

// ── 回退类号表 ──

/// 回退绘制一类的 state／fmt 与生效位。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FallbackClass {
    /// `CLASS_STATE[class + 6*bit9]`（record 掩码）。
    pub state: u32,
    /// `CLASS_FMT[class]`（混合档）。
    pub fmt: u32,
    /// 六位生效布尔（对 base 0x7f、record=state）。
    pub bits: [bool; 6],
}

/// `FUN_6f737310` 的类号索引；类号越表或 bit9 非 0／1＝`None`。
pub fn fallback_class(class: u32, bit9: u32) -> Option<FallbackClass> {
    if bit9 > 1 || class >= CLASS_FMT.len() as u32 {
        return None;
    }
    let state = *CLASS_STATE.get((class + 6 * bit9) as usize)?;
    let fmt = CLASS_FMT[class as usize];
    let mut bits = [false; 6];
    for (bit, slot) in bits.iter_mut().enumerate() {
        *slot = effective(BASE_INIT, state, bit as u32);
    }
    Some(FallbackClass { state, fmt, bits })
}

/// 投影 pass 的六位生效布尔（base 0x7f、record 0）。
pub fn projection_effective() -> [bool; 6] {
    let mut bits = [false; 6];
    for (bit, slot) in bits.iter_mut().enumerate() {
        *slot = effective(BASE_INIT, PROJECTION_RECORD, bit as u32);
    }
    bits
}

/// 六位生效掩码的文本（`eff=0x3f` 形，审计用）。
pub fn effective_text(bits: [bool; 6]) -> String {
    let mut m = 0u32;
    for (bit, on) in bits.iter().enumerate() {
        if *on {
            m |= 1 << bit;
        }
    }
    format!("{m:02x}")
}

/// 回退对象的站面取点（`FUN_6f737310` 三类颜色流＋绘制）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FallbackDraw {
    /// 类号。
    pub class: u32,
    /// bit9 子模（`(flags>>9)&1`）。
    pub bit9: u32,
    /// 常量色分支（`obj+0x84==obj+0x54`）⇒ color_stride=4；否则逐顶点 stride=0。
    pub constant_color: bool,
    /// 顶点数（`obj+0x58`）。
    pub vertex_count: u32,
    /// 索引数（`obj+0x94`）。
    pub index_count: u32,
}

/// `FUN_6f737310` 的 GL 站序：类态（record→差量门）→纹理单元＋混合→材质复位→
/// `glDrawElements`（mode 4）。`state` 为设备态机（跨对象延续）。类号越表＝`None`。
pub fn fallback_station(
    state: &mut DeviceState,
    unit_texture: u32,
    draw: FallbackDraw,
) -> Option<Vec<GlCall>> {
    let class = fallback_class(draw.class, draw.bit9)?;
    let mut out = state.apply_record(class.state);
    out.extend(texture_unit_calls(&[UnitState {
        mode: 1,
        texture: unit_texture,
    }]));
    out.extend(blend_calls(class.fmt));
    out.push(material_reset_ad());
    Some(out)
}

/// 阴影投影 pass 的 GL 站序（record=0、unit0 mode=1、blend 2、材质复位）。
pub fn projection_station(state: &mut DeviceState, unit_texture: u32) -> Vec<GlCall> {
    let mut out = state.apply_record(PROJECTION_RECORD);
    out.extend(texture_unit_calls(&[UnitState {
        mode: PROJECTION_UNIT_MODE,
        texture: unit_texture,
    }]));
    out.extend(blend_calls(PROJECTION_BLEND_MODE));
    out.push(material_reset_ad());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 地址锚与表值。
    #[test]
    fn anchors() {
        assert_eq!(FN_STATE_EFFECTIVE, 0x6f0ea2a0);
        assert_eq!(FN_STATE_APPLY, 0x6f0eaa60);
        assert_eq!(FN_STATE_DIFF, 0x6f0eb3c0);
        assert_eq!(FN_TEXTURE_BLEND, 0x6f0eb230);
        assert_eq!(FN_MATERIAL_SLOTS, 0x6f0e3710);
        assert_eq!(BASE_INIT, 0x7f);
        assert_eq!(SHADOW_BASE_INIT, 0x7f);
        assert_eq!(APPLIER_MASK, 0x3f);
        assert_eq!(BLEND_TABLE[1], (GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA));
        assert_eq!(BLEND_SRC_TABLE[1], GL_SRC_ALPHA);
        assert_eq!(BLEND_DST_TABLE[1], GL_ONE_MINUS_SRC_ALPHA);
        assert_eq!(ALPHAREF_TABLE, [0xff, 0xc0, 0x4, 0x4, 0x4, 0x4]);
        assert_eq!(
            CLASS_STATE,
            [0x9, 0x9, 0xd, 0xd, 0x8, 0xd, 0x9, 0x9, 0xd, 0xd, 0x8, 0xd]
        );
        assert_eq!(CLASS_FMT, [2; 6]);
        assert_eq!(MATERIAL_AD_WHITE, [255; 4]);
    }

    /// 极性／差量门取点（W10 摘要一、二节实例）。
    #[test]
    fn polarity_and_diff() {
        assert!(effective(0x7f, 0x8, 3) == false);
        assert!(effective(0x7f, 0x8, 2));
        assert_eq!(effective_mask(BASE_INIT, 0x8), 0x37);
        assert_eq!(effective_mask(BASE_INIT, 0xd), 0x32);
        assert_eq!(diff_apply(0x7f, 0x7f, 0x08, 0x00, 3), (true, false));
        assert_eq!(diff_apply(0x7f, 0x7f, 0x08, 0x08, 3), (false, false));
        assert_eq!(diff_apply(0x7f, 0x7f, 0x00, 0x00, 2), (false, true));
    }

    /// 投影 pass 首刷：W12-4 上电态 `fresh()` 已与 `(0x7f,0)` 一致 ⇒ 6 位早退、只发纹理／混合／材质 9 调用；
    /// 零 shadow `with_shadows(0x7f,0,0,0)` 触发全 6 位＋尾段 15 调用。
    #[test]
    fn projection_station_first_apply() {
        let mut st = DeviceState::fresh();
        assert!(st.at_rest());
        let calls = projection_station(&mut st, 7);
        assert_eq!(
            calls,
            [
                GlCall::Enable(GL_TEXTURE_2D),
                GlCall::BindTexture(7),
                GlCall::TexEnvMode(GL_MODULATE),
                GlCall::ClientTexCoordArray(true),
                GlCall::Enable(GL_BLEND),
                GlCall::BlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA),
                GlCall::Enable(GL_ALPHA_TEST),
                GlCall::AlphaFunc(4),
                GlCall::MaterialAmbientDiffuse(MATERIAL_AD_WHITE),
            ]
        );
        let mut cold = DeviceState::with_shadows(BASE_INIT, 0, 0, 0);
        let cold_calls = projection_station(&mut cold, 7);
        assert_eq!(cold_calls.len(), 15, "零 shadow 触发 6 位＋尾段 9 调用");
        assert!(cold.at_rest());
    }

    /// 回退类号（class4＝UberSplat：Lighting 留基态、DepthMask 关）与状态差量。
    #[test]
    fn fallback_classes_and_diff() {
        let c4 = fallback_class(4, 0).unwrap();
        assert_eq!(c4.state, 0x8);
        assert_eq!(c4.fmt, 2);
        assert_eq!(c4.bits, [true, true, true, false, true, true]);
        let c2 = fallback_class(2, 1).unwrap();
        assert_eq!(c2.state, 0xd);
        assert_eq!(c2.bits, [false, true, false, false, true, true]);
        assert!(fallback_class(6, 0).is_none());
        assert!(fallback_class(0, 2).is_none());
        // 投影（record 0）→class4（record 8）：仅 bit3 生效值变化。
        let mut st = DeviceState::fresh();
        let _ = st.apply_record(0);
        let calls = st.apply_record(0x8);
        assert_eq!(calls, [GlCall::DepthMask(false)]);
        // class4 → class2：bit0→关 Light、bit2→ALWAYS。
        let calls = st.apply_record(0xd);
        assert_eq!(
            calls,
            [GlCall::Disable(GL_LIGHTING), GlCall::DepthFunc(GL_ALWAYS)]
        );
    }

    /// 纹理单元／混合模式取点（Q5 收紧为 6 项表 `0..=5`）。
    #[test]
    fn texture_and_blend_calls() {
        assert_eq!(
            texture_unit_calls(&[UnitState {
                mode: 0,
                texture: 9
            }]),
            [
                GlCall::Disable(GL_TEXTURE_2D),
                GlCall::ClientTexCoordArray(false)
            ]
        );
        assert_eq!(
            texture_unit_calls(&[UnitState {
                mode: 2,
                texture: 9
            }]),
            [
                GlCall::Enable(GL_TEXTURE_2D),
                GlCall::BindTexture(9),
                GlCall::TexEnvMode(GL_DECAL),
                GlCall::ClientTexCoordArray(true)
            ]
        );
        assert_eq!(
            blend_calls(2),
            [
                GlCall::Enable(GL_BLEND),
                GlCall::BlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA),
                GlCall::Enable(GL_ALPHA_TEST),
                GlCall::AlphaFunc(4)
            ]
        );
        assert_eq!(
            blend_calls(0),
            [GlCall::Disable(GL_BLEND), GlCall::Disable(GL_ALPHA_TEST)]
        );
        assert_eq!(alpha_ref(0), Some(0xff));
        assert_eq!(alpha_ref(6), None);
        assert_eq!(blend_src(5), Some(0x306));
        assert_eq!(blend_src(6), None);
        assert_eq!(blend_dst(2), Some(GL_ONE_MINUS_SRC_ALPHA));
        assert_eq!(blend_dst(6), None);
    }

    /// 材质槽站（C 节正名）。
    #[test]
    fn material_slots() {
        assert_eq!(
            material_polygon_offset(2.0),
            [
                GlCall::PolygonOffset((2.0f32 * -16.0).to_bits(), (-1.0f32).to_bits()),
                GlCall::Enable(GL_POLYGON_OFFSET_FILL)
            ]
        );
        assert_eq!(
            material_reset_ad(),
            GlCall::MaterialAmbientDiffuse([255, 255, 255, 255])
        );
        assert_eq!(
            material_emission([1, 2, 3, 4]),
            GlCall::MaterialEmission([1, 2, 3, 4])
        );
        assert_eq!(material_normalize(true), GlCall::Normalize(true));
    }

    /// 投影生效位与审计文本。
    #[test]
    fn effective_text_bits() {
        assert_eq!(effective_text(projection_effective()), "3f");
        assert_eq!(effective_text(fallback_class(4, 0).unwrap().bits), "37");
    }
}
