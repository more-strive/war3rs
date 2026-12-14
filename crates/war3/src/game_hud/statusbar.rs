//! CSimpleStatusBar ctor 常量与 COccupUI 池归属（E-0264 增补六（HUD-PRESENT-EV，
//! 2026-12-14·对局台账 R337）面 D 消费；HUD-PRESENT-W 纯消费写码窗 R340；
//! 零 REA job、零 War3.exe 启动/attach、零运行期探针）。
//!
//! 证据锚（`docs/evidence/e0264.md`「增补六」节 D1/D2；验收向量＝
//! `evidence/summaries/e0333m-hud-present-ev.txt`；模型来源＝probe_e0333m
//! ＋REA ev59-d raw 伪码；类身份＝HEALTHBAR-EV 增补五 A1 在档互证）：
//! - **ctor [`CTOR_VA`]（77B）**：基构＋vt 写＋`[+0x128]=0`／`[+0x12c]=
//!   100.0f`（0x42c80000）／`[+0x130]=50.0f`（0x42480000）／`[+0x134]=0`／
//!   `[+0x124]=0`——字节钉（探针 D1b/c/d）。
//! - **池增容 [`POOL_GROW_VA`]（680B/37 块）归属定谳**：分配
//!   `Ordinal_401(0x138, "…/UI/COccupUI.cpp", 0x3f, 0)`——池本体＝
//!   **COccupUI 池**，每新槽 ctor＋`FUN_6f324ad0(2)`＋`FUN_6f0bc130(obj,2)`
//!   绑定帧名（SimpleHpBarConsole 等，HEALTHBAR-EV A3 在档）；**血条＝
//!   占用条池的 CSimpleStatusBar 实例化形态（同池同 ctor 非两池）**。
//!   E8 callers 恰 3（[`POOL_CALLERS`]）。
//! - **A6 四残站排除（D2）**：`FUN_6f3a7d10`＝TSHashTable 查找体／
//!   `FUN_6f391530`＝池清理退场体（RTTI 串 `_PAVCOccupUI_@` 直证）／
//!   `FUN_6f3990c0`＝池元素工厂（`Ordinal_401(0x130, COccupUI.cpp, 0xe9)`）／
//!   `FUN_6f3ac130`＝池收集提交体；`0x6f368950`＝CWorldFrameWar3 Update 内
//!   `CALL 0x6f3ac130`＝COccupUI 刷新段——「每帧逐血条 SetMinMaxValue/
//!   位置写站」候选集清空（未决① 维持，重找面＝vt 0x6f95cabc 呈现槽）。
//!
//! 转录口径：常量位型/偏移/池结构逐句。**R343 D3 清账升级**：池管理辅助
//! 定谳（[`OCCUP_UI_CTOR_VA`]=COccupUI ctor／[`POOL_GROW_COCCUP_VA`]=
//! COccupUI* 扩容体／[`CONSTRUCT_GROW_VA`]=TRefCntPtr<CConstructUI> 扩容体
//! ／[`BUILD_CLEANUP_VA`]=建造清理体；[`POOL_RESIZE_A_VA`]=0x6f3a8660 未涉
//! 维持沿留）；帧名绑定原语 [`BIND_TEX_VA`] `FUN_6f0bc130(tex,param_2)` =
//! 已闭体（`[+0x134]!=0` → `FUN_6f0c11e0(tex,0)` 直换；否则懒建 0xe8B
//! CSimpleTexture → 载 tex → 满锚 → `FUN_6f0bc220(tex_obj,param_2)` 第二参
//! 原样透传＝贴图挂接层/模式参数）。**世界血条真本体 CStatBar**（R343 D1
//! 定谳，勘正「每帧写站重找」未决①）＝本文件 [`statbar`] 节。验收＝
//! `tests/battle_hud_e0333m.rs`（常量位型钉＋池结构登记面）＋
//! `tests/battle_hud_e0333n.rs`（CStatBar 站序与三段着色向量）。

/// CSimpleStatusBar ctor。
pub const CTOR_VA: u32 = 0x6f0b_bfa0;
/// 类 vt（HEALTHBAR-EV A1 在档）／COL。
pub const STATUSBAR_VT: u32 = 0x6f95_cabc;
pub const STATUSBAR_COL: u32 = 0x6fa6_fb14;
/// ctor 体内常量偏移与位型（`[+0x12c]=100.0f`／`[+0x130]=50.0f`）。
pub const MAX_VALUE_OFF: u32 = 0x12c;
pub const MIN_VALUE_OFF: u32 = 0x130;
pub const MAX_VALUE_BITS: u32 = 0x42c8_0000; // 100.0f
pub const MIN_VALUE_BITS: u32 = 0x4248_0000; // 50.0f
/// ctor 清零域。
pub const CUR_VALUE_OFF: u32 = 0x128;
pub const RESERVED_OFF: u32 = 0x134;
pub const PAD_OFF: u32 = 0x124;
/// 池增容体／分配尺寸／源文件行号。
pub const POOL_GROW_VA: u32 = 0x6f3b_1630;
pub const POOL_ELEM_SIZE: u32 = 0x138;
pub const POOL_SOURCE_LINE: u32 = 0x3f;
/// 池元素工厂（`Ordinal_401(0x130, COccupUI.cpp, 0xe9)`）。
pub const POOL_FACTORY_VA: u32 = 0x6f39_90c0;
pub const FACTORY_SOURCE_LINE: u32 = 0xe9;
/// 池增容三 caller（探针 D2e）。
pub const POOL_CALLERS: [u32; 3] = [0x6f3a_d9e0, 0x6f3b_1d80, 0x6f3b_37f0];
/// 池管理两辅助（e0264 增补六未决③ 沿留 op 面）。
pub const POOL_RESIZE_A_VA: u32 = 0x6f3a_8660;
pub const POOL_RESIZE_B_VA: u32 = 0x6f3a_85d0;
/// 池三全局（COccupUI 计数/数组/粒度域；清理退场体读面）。
pub const POOL_COUNT_GLOBAL: u32 = 0x6fbe_6dd8;
pub const POOL_ARRAY_GLOBAL: u32 = 0x6fbe_6ddc;
pub const POOL_LEN_GLOBAL: u32 = 0x6fbe_6de8;

/// ctor 写序（[`CTOR_VA`] 77B 逐句；审计 op 面）。
pub fn ctor_write_sequence() -> [&'static str; 6] {
    [
        "base_ctor",  // 基构
        "vt_write",   // [this+0]=0x6f95cabc
        "cur_zero",   // [+0x128]=0
        "max_100",    // [+0x12c]=0x42c80000
        "min_50",     // [+0x130]=0x42480000
        "pad_zeroes", // [+0x134]=0／[+0x124]=0
    ]
}

/// 池增容归属登记面（增补六 D1 定谳；零行为——结构注记常量承载）。
pub const POOL_OWNERSHIP_NOTE: &str = "COccupUI pool; CSimpleStatusBar = \
instantiated form (same pool, same ctor; healthbar != separate pool)";

/// A6 四残站排除表（增补六 D2；每项＝(站, 归属)）。
pub const A6_EXCLUSIONS: [(&str, &str); 5] = [
    ("FUN_6f3a7d10", "TSHashTable lookup"),
    ("FUN_6f391530", "COccupUI pool cleanup/exit"),
    ("FUN_6f3990c0", "COccupUI pool element factory"),
    ("FUN_6f3ac130", "COccupUI pool collect/submit"),
    ("site 0x6f368950", "CWorldFrameWar3 Update CALL 0x6f3ac130"),
];

// ─────────────────────────
// COccupUI 辅助体清账（R343 D3：增补六未决③④⑤全闭）
// ─────────────────────────

/// COccupUI ctor `FUN_6f383240`（写 vt `0x6f992fd8`；COccupUI.cpp:0xa5/0xae；
/// 0xe8B 半透黑底 `0xb4000000`＋0x140B 子管理器 `FUN_6f3831a0`→`[+0x128]`，
/// 初始隐藏）。
pub const OCCUP_UI_CTOR_VA: u32 = 0x6f38_3240;
pub const OCCUP_UI_VT: u32 = 0x6f99_2fd8;
pub const OCCUP_UI_SUBMGR_OFF: u32 = 0x128;
pub const OCCUP_UI_SUBMGR_CTOR_VA: u32 = 0x6f38_31a0;
pub const OCCUP_UI_BACKDROP_COLOR: u32 = 0xb400_0000;
/// `FUN_6f3a85d0`＝`TSGrowableArray<COccupUI*>` 扩容体（RTTI
/// `.PAVCOccupUI@@`@0x6fb8df40）＝[`POOL_RESIZE_B_VA`] 定谳标签。
pub const POOL_GROW_COCCUP_VA: u32 = 0x6f3a_85d0;
/// `FUN_6f3a8990`＝`TSGrowableArray<TRefCntPtr<CConstructUI>>` 扩容体
/// （RTTI 串@0x6fb8dfb0）。
pub const CONSTRUCT_GROW_VA: u32 = 0x6f3a_8990;
/// `FUN_6f3ad8e0`＝建造/占用关联项清理体（验 'lga+'→`[+0x14]->vt+0x240`→
/// 释放 +0x14/+0x18/+0x1c/+0x34 四引用槽＋delete `[+0x30]`）。
pub const BUILD_CLEANUP_VA: u32 = 0x6f3a_d8e0;
/// 池三 caller 容器定谳（[`POOL_CALLERS`] 逐容器）。
pub const CALLER_UNBIND_VA: u32 = 0x6f3a_d9e0;
pub const CALLER_OCC_UPDATE_VA: u32 = 0x6f3b_1d80;
pub const CALLER_UNIT_BIND_VA: u32 = 0x6f3b_37f0;
/// 占用格高亮色（`FUN_6f3b1d80` 写站 `&DAT_6fb69bb0`）＝亮黄 ARGB。
pub const OCCUP_HIGHLIGHT_COLOR: u32 = 0xFFFF_F010;
pub const OCCUP_HIGHLIGHT_ADDR: u32 = 0x6fb6_9bb0;
/// 帧名绑定原语 `FUN_6f0bc130(tex, param_2)`＝240B 已闭体（第二参＝贴图
/// 挂接层/模式透传，直传 `FUN_6f0bc220`）。
pub const BIND_TEX_VA: u32 = 0x6f0b_c130;
pub const BIND_TEX_LAYER_SIZE: u32 = 0xe8;
pub const BIND_TEX_CTOR_VA: u32 = 0x6f0b_fbd0;
pub const BIND_TEX_SWAP_VA: u32 = 0x6f0c_11e0;
pub const BIND_TEX_ATTACH_VA: u32 = 0x6f0b_c220;

/// `FUN_6f3b1d80(occ_count)` 占用格更新站序（伪码逐句）：`occ > [+0x134]`
/// → 增容；`occ != [+0x138]`（上次值）→ 清刷新体＋记账＋逐活格写亮黄。
pub fn occup_update_ops(occ: u32, prev_count: u32, last_seen: u32) -> [&'static str; 3] {
    let mut ops: [&'static str; 3] = ["", "", ""];
    let _ = prev_count;
    if occ > last_seen {
        ops[0] = "pool_grow";
    }
    if occ != last_seen {
        ops[1] = "refresh_reset";
        ops[2] = "highlight_active_slots_yellow";
    }
    ops
}

// ─────────────────────────
// CStatBar 世界血条（R343 D1：世界血条真本体定谳）
// ─────────────────────────

/// CStatBar vt（RTTI `.?AVCStatBar@@`；派生自 CSimpleStatusBar，
/// 继承 vt[27]=SetMinMaxValue 0x6f0bc2e0／vt[28]=GetRatio 0x6f0bc080）。
pub const STATBAR_VT: u32 = 0x6f98_f52c;
/// ctor `FUN_6f383f60`（996B，CStatBar.cpp；E8 callers 恰 8）。
pub const STATBAR_CTOR_VA: u32 = 0x6f38_3f60;
/// dtor vt[2]。
pub const STATBAR_DTOR_VA: u32 = 0x6f38_b310;
/// 每帧更新 vt[13]／单位刷新 vt[29]／通用刷新 vt[30]／置脏提交 vt[31]。
pub const STATBAR_TICK_VA: u32 = 0x6f3a_49c0;
pub const STATBAR_UNIT_REFRESH_VA: u32 = 0x6f3b_d490;
pub const STATBAR_OBJ_REFRESH_VA: u32 = 0x6f3b_e9a0;
pub const STATBAR_DIRTY_VA: u32 = 0x6f3b_06a0;
/// 世界头顶血条创建站（CPreselectUI.cpp:0xdd；caller 0x6f374f2f）。
pub const WORLD_BAR_CREATE_VA: u32 = 0x6f37_4e60;
/// 生命比/法力比读站与数字文本更新（显式输入；xp 三函数显式输入）。
pub const LIFE_RATIO_VA: u32 = 0x6f39_8ff0;
pub const MANA_RATIO_VA: u32 = 0x6f39_9060;
pub const NUMBER_TEXT_UPDATE_VA: u32 = 0x6f3b_c020;
pub const XP_LEVEL_VA: u32 = 0x6f66_7a20;
pub const XP_CUR_VA: u32 = 0x6f66_9d10;
pub const XP_THRESHOLD_VA: u32 = 0x6f66_8050;
/// 填充色写站（继承自 CSimpleStatusBar 帧域）。
pub const FILL_COLOR_WRITE_VA: u32 = 0x6f0b_fa30;
/// ctor 域偏移：类型／黑底框／数字叠字／刷新周期／目标引用。
pub const STAT_TYPE_OFF: u32 = 0x138;
pub const STAT_BACKDROP_OFF: u32 = 0x144;
pub const STAT_NUMBER_OFF: u32 = 0x140;
pub const STAT_PERIOD_OFF: u32 = 0x150;
pub const STAT_TARGET_OFF: u32 = 0x154;
/// 刷新周期位型（0.25f）与黑底外扩（DAT_6fb69a90＝0.001f）。
pub const STAT_PERIOD_BITS: u32 = 0x3e80_0000;
pub const STAT_PERIOD: f32 = 0.25;
pub const BACKDROP_EXPAND_VA: u32 = 0x6fb6_9a90;
pub const BACKDROP_EXPAND: f32 = 0.001;
/// 帧名指针表（0x6f98e328[type]，HEALTHBAR-EV A2 在档六项）。
pub const FRAME_NAME_TABLE_VA: u32 = 0x6f98_e328;
/// ctor 常量：黑底色／初始填充色表／数字叠字字高与色。
pub const BACKDROP_COLOR: u32 = 0xff00_0000;
pub const FILL_COLOR_MANA: u32 = 0xff00_00ff;
pub const FILL_COLOR_LIFE: u32 = 0xff00_ff00;
pub const FILL_COLOR_XP: u32 = 0xff8b_0083;
pub const NUMBER_FONT_HEIGHT_BITS: u32 = 0x3c23_d70a; // 0.01f
pub const NUMBER_COLOR: u32 = 0xee00_0000;
pub const NUMBER_SHADOW: (f32, f32) = (0.001, -0.001);
/// 世界创建常量：0x158B 分配、type=5 小血条、默认尺寸/锚。
pub const WORLD_BAR_ALLOC: u32 = 0x158;
pub const WORLD_BAR_TYPE: u32 = 5;
pub const WORLD_BAR_WIDTH_BITS: u32 = 0x3cf5_c28f; // 0.03f
pub const WORLD_BAR_HEIGHT_BITS: u32 = 0x3b83_126f; // 0.004f
pub const WORLD_BAR_ANCHOR: f32 = 0.3;
/// 宽度缩放系数（`[0x6f98da8c]`=0.0005f；RENDER-EV-99 值面互证）。
pub const WIDTH_SCALE_COEFF: f32 = 0.0005;
/// 三段着色常量（asm 0x6f3bd51a..0x6f3bd59f 逐站）。
pub const SEGMENT_HI: f32 = 0.6;
pub const SEGMENT_LO: f32 = 0.3;
pub const SEGMENT_LO_DIVISOR: f32 = 0.8;
pub const SEGMENT_FULL: f32 = 255.0;
/// xp 兜底（next<=prev → 100.0f）。
pub const XP_FALLBACK_BITS: u32 = 0x42c8_0000; // 100.0f

/// CStatBar 类型表（ctor `[+0x138]` 值域）：0/4=法力、1/3/5=生命、2=经验。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatType {
    Mana0 = 0,
    Life1 = 1,
    Xp2 = 2,
    Life3 = 3,
    Mana4 = 4,
    Life5 = 5,
}

impl StatType {
    pub fn from_raw(v: u32) -> Option<Self> {
        Some(match v {
            0 => StatType::Mana0,
            1 => StatType::Life1,
            2 => StatType::Xp2,
            3 => StatType::Life3,
            4 => StatType::Mana4,
            5 => StatType::Life5,
            _ => return None,
        })
    }
    /// 生命族（三段着色支）。
    pub fn is_life(self) -> bool {
        matches!(self, StatType::Life1 | StatType::Life3 | StatType::Life5)
    }
    /// 法力族（比率＝[`MANA_RATIO_VA`] 显式输入）。
    pub fn is_mana(self) -> bool {
        matches!(self, StatType::Mana0 | StatType::Mana4)
    }
    /// ctor 初始填充色（ARGB）。
    pub fn initial_color(self) -> u32 {
        match self {
            StatType::Mana0 | StatType::Mana4 => FILL_COLOR_MANA,
            StatType::Life1 | StatType::Life3 | StatType::Life5 => FILL_COLOR_LIFE,
            StatType::Xp2 => FILL_COLOR_XP,
        }
    }
}

/// 生命三段着色公式（asm 0x6f3bd510..0x6f3bd5a2 逐站转录；r＝生命比）：
/// - `r > 0.6`：`R=(u8)(int)(255.0 − (r−0.5)·255.0·2.0)`、`G=0xff`；
/// - `0.3 < r ≤ 0.6`：`R=0xff`、`G=(u8)(int)(r/0.6·255.0)`；
/// - `r ≤ 0.3`：`R=0xff`、`G=(u8)(int)(r/0.8·255.0)`；
/// - A=0xff、B=0x00 恒定。`cvttss2si` 向零截断（ARGB：G 在 bits 8..15）。
pub fn life_segment_color(r: f32) -> u32 {
    if r > SEGMENT_HI {
        let red = SEGMENT_FULL - ((r - 0.5) * SEGMENT_FULL) * 2.0;
        0xff00_ff00 | (((red as i32 as u8) as u32) << 16)
    } else {
        let g = if r > SEGMENT_LO {
            r / SEGMENT_HI
        } else {
            r / SEGMENT_LO_DIVISOR
        };
        0xffff_0000 | (((g * SEGMENT_FULL) as i32 as u8) as u32) << 8
    }
}

/// ctor 站序（[`STATBAR_CTOR_VA`] 伪码逐句；审计 op 面）。
pub fn statbar_ctor_ops() -> [&'static str; 10] {
    [
        "base_ctor_simple_statusbar",
        "vt_write",
        "target_ref_bind_0x154",
        "period_0.25f_0x150",
        "backdrop_0xe8B_black_0xff000000",
        "backdrop_anchors_expand_0.001f",
        "fill_tex_by_type_frame_name",
        "fill_color_by_type",
        "number_overlay_0x140",
        "set_range_0_1_then_hide",
    ]
}

/// 每帧轮询 vt[13]（[`STATBAR_TICK_VA`] 逐句）：基提交（`FUN_6f0bc0c0`）→
/// `[+0x150] −= dt` → ≤0 复位 0.25f → `vt+0x78([+0x154])` 通用刷新。
pub fn statbar_tick(period: f32, dt: f32) -> (f32, bool) {
    let next = period - dt;
    if next <= 0.0 {
        (STAT_PERIOD, true)
    } else {
        (next, false)
    }
}

/// 单位刷新 vt[29] 出口（[`STATBAR_UNIT_REFRESH_VA`] 伪码逐句；显式输入：
/// `ratio`＝生命/法力站出参、`xp`＝经验三函数出参）。返回 (比率, ARGB 或
/// None〔非生命族〕, 门败)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitRefreshOutcome {
    /// `vt+0x6c` 提交比率。
    pub ratio: f32,
    /// 生命族三段色（`[+0x134]!=0` 时写 [`FILL_COLOR_WRITE_VA`]）。
    pub color: Option<u32>,
    /// 门败支（释放目标＋`vt+0x6c(0)`）。
    pub gated_out: bool,
    /// 数字文本更新（`[+0x13c]!=0` → [`NUMBER_TEXT_UPDATE_VA`](0)）。
    pub number_text: bool,
}

pub fn unit_refresh(stat_type: StatType, ratio: f32, xp_fallback: bool) -> UnitRefreshOutcome {
    let mut out = UnitRefreshOutcome {
        ratio,
        color: None,
        gated_out: false,
        number_text: true,
    };
    match stat_type {
        StatType::Life1 | StatType::Life3 | StatType::Life5 => {
            out.color = Some(life_segment_color(ratio));
        }
        StatType::Mana0 | StatType::Mana4 => {
            // 比率直通（法力站＝显式输入），无色写支。
        }
        StatType::Xp2 => {
            if xp_fallback {
                out.ratio = f32::from_bits(XP_FALLBACK_BITS);
            }
        }
    }
    out
}

/// 通用对象刷新 vt[30] 分派（[`STATBAR_OBJ_REFRESH_VA`] 伪码逐句）：
/// 对象解析到单位 → 转 `vt+0x74`；非单位（建筑/可破坏物）→ 生命族直算
/// 三段色、他型比率 0.0。
pub fn obj_refresh(stat_type: StatType, is_unit: bool, ratio: f32) -> (bool, Option<u32>, f32) {
    if is_unit {
        return (true, None, ratio); // 转发 vt+0x74（单位支）。
    }
    if stat_type.is_life() {
        (false, Some(life_segment_color(ratio)), ratio)
    } else {
        (false, None, 0.0)
    }
}

/// 置脏提交 vt[31]（[`STATBAR_DIRTY_VA`] 逐句）：`[+0x144]+0x7c |= 2`＋
/// `vt+0x28(param_1)`；`[+0x134]+0x7c |= 2`＋`vt+0x28(param_1)`。
pub fn dirty_submit(present: bool) -> [&'static str; 2] {
    if present {
        ["backdrop_flags_or2_vt_28", "fill_flags_or2_vt_28"]
    } else {
        ["", ""]
    }
}

/// 世界创建站序（[`WORLD_BAR_CREATE_VA`] 伪码逐句）：懒建 `[+0xc]`＝
/// 0x158B CStatBar(type=5)＋尺寸/锚＋入层＋初隐；绑定显示＝单位支
/// `width = FUN_6f3260b0 × FUN_6f02a2f0 × 0.0005f`→`vt+0x74`；可破坏支
/// `width = FUN_6f6a62b0 × 0.0005f`→`vt+0x78`；两支尾 `[+0x90]=1`＋vt+0x68。
pub fn world_create_ops() -> [&'static str; 8] {
    [
        "alloc_0x158_type5",
        "width_0.03f_height_0.004f",
        "anchor_0.3_0.3",
        "layer_register_then_hide",
        "unit_width_scale_chain_0.0005f",
        "destruct_width_scale_0.0005f",
        "refresh_via_vt_74_or_78",
        "show_flag_0x90_vt_68",
    ]
}
