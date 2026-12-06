//! 拾取谓词与光标类判定前置门（E-0335 INPUT-EV2 增补 Q4 消费；纯核——
//! 点选拾取谓词＋光标前置门链；深判内层与比较器体沿留）。
//!
//! # 证据链（INPUT-EV2 Q4；摘要 E 节 58 断言背书）
//!
//! - **FUN_6f37a620＝点选拾取谓词**：列表 [arg+4] 计数/[arg+8] 单位数组逐个
//!   `[unit vt+0xe0](out; 0,-1,0)` 位置投影→**dist²=(y−[this+0x94])²+
//!   (x−[this+0x90])²**（光标屏幕坐标缓存域＝ca 臂 9e04/08 同源）→
//!   FUN_6f374a30 插入排序（近优先）→qsort 0x6f881240（比较器 0x6f373160）
//!   →逐个 TRefCnt＋可选门取最近。
//! - **FUN_6f366950＝光标类判定前置门**：CGameUI_Accessor＋0x6f0e2df0＋
//!   0x6f350a70＋[this+0x108] 非零四门→**拖拽零尺寸门**（[+0x138]−[+0x130]==0
//!   ∧ [+0x134]−[+0x12c]==0）→`y<[0x6f98e000]=0.577f`（世界区上界）→
//!   0x6f0a19d0 命中测试→0x6f3655d0 深判（result 返调用方 slot14）。
//! - **比较器 0x6f373160 真值（INPUT-EV3 Q4；emu A1–A5 五向量钉）**：
//!   `a.d²>b.d²→+1`，否则（相等 A3／a=NaN 无序 A4／±0.0 等值 A5）一律 −1，
//!   永不返 0——qsort 段稳定性＝显式输入（[`SortStability`]）维持；d²=NaN
//!   条目单独成组承载（引擎落位未取证，见 [`PickupScan`]）。
//!
//! # 边界（未证不实现，沿留）
//!
//! - FUN_6f366950 深判 0x6f3655d0 内层与各支完整极性（光标类 1/2/他 的
//!   result 语义在 slot14 侧）——本面只承载已证门链，不产光标类值。
//! - 单位可选门（TRefCnt 后的可选判定）＝调用方显式输入（FUN_6f272c50 判定
//!   域在 [`super::ability_button`] 刷新侧为引用锚，判定体调用未闭）。
//! - CCommandBar 光标读法（0x6f399560/0x6f3995d0 句柄对→'lga+' 门→[obj+0x54]）
//!   ＝slot14 消费侧锚，落 [`super::layout_anchors`] 邻域外的本模块常量段
//!   （零行为）。

// ─────────────────────────
// 拾取谓词锚
// ─────────────────────────

/// 点选拾取谓词体（FUN_6f37a620）。
pub const FN_PICKUP: u32 = 0x6f37_a620;
/// 距离排序插入体（FUN_6f374a30；近优先）。
pub const FN_INSERT_SORT: u32 = 0x6f37_4a30;
/// qsort（0x6f881240；msvcrt qsort 同址带）。
pub const FN_QSORT: u32 = 0x6f88_1240;
/// qsort 比较器体（0x6f373160；真值纯核=[`comparator`]——INPUT-EV3 Q4
/// A1–A5：a.d²>b.d²→+1 否则 −1 永不返 0；等距序由 qsort 0x6f881240 实现定
/// ＝未取证→[`SortStability`] 显式输入维持）。
pub const FN_COMPARATOR: u32 = 0x6f37_3160;
/// 拾取链初始化体（FUN_6f371580）。
pub const FN_PICKUP_INIT: u32 = 0x6f37_1580;
/// 位置投影虚槽（unit vt+0xe0；调用形 `(out; 0,-1,0)`）。
pub const PROJECTION_VT_OFF: u32 = 0xe0;
/// 距离基点域（this+0x90=x / +0x94=y；光标屏幕坐标缓存域）。
pub const CURSOR_X_FIELD: u32 = 0x90;
pub const CURSOR_Y_FIELD: u32 = 0x94;

/// 光标类判定前置门体（FUN_6f366950）。
pub const FN_CURSOR_CLASS: u32 = 0x6f36_6950;
/// 世界区上界阈值地址（[0x6f98e000]）与值（0.577f；f32 按值定义）。
pub const CURSOR_Y_THRESHOLD_ADDR: u32 = 0x6f98_e000;
pub const CURSOR_Y_THRESHOLD: f32 = 0.577;
/// 门族与下游锚（raw 字面）。
pub const FN_GATE_UI_ACCESSOR_HINT: u32 = 0x6f0e_2df0;
pub const FN_GATE_MODE_HINT: u32 = 0x6f35_0a70;
pub const FN_HIT_TEST: u32 = 0x6f0a_19d0;
pub const FN_DEEP_JUDGE: u32 = 0x6f36_55d0;
/// 前置门宿主域：`[this+0x108]` 非零门与拖拽矩形四域（raw 字面偏移）。
pub const HOST_F108_OFF: u32 = 0x108;
pub const DRAG_X0_OFF: u32 = 0x130;
pub const DRAG_Y0_OFF: u32 = 0x12c;
pub const DRAG_X1_OFF: u32 = 0x138;
pub const DRAG_Y1_OFF: u32 = 0x134;

/// CCommandBar 光标读法锚（slot14 消费侧；INPUT-EV2 Q4 尾段）。
pub mod cbar_cursor {
    /// 句柄对读法一（0x6f399560：[this+0x18]/[+0x1c]→0x6f037350→'lga+' 门→
    /// [obj+0x54]）。
    pub const FN_HANDLE_PAIR_A: u32 = 0x6f39_9560;
    /// 句柄对读法二（0x6f3995d0：[this+0x20]/[+0x24] 同构→0x6f1d5720→首槽）。
    pub const FN_HANDLE_PAIR_B: u32 = 0x6f39_95d0;
    /// 句柄解析基（0x6f037350＝[0x6fbe40a8] 池双表解析，E-0333 同锚）。
    pub const FN_HANDLE_RESOLVE: u32 = 0x6f03_7350;
    /// 第二换算（0x6f1d5720）。
    pub const FN_HANDLE_CONVERT: u32 = 0x6f1d_5720;
    /// 'lga+' 句柄系统类型标签。
    pub const HANDLE_TAG_LGA: [u8; 4] = *b"lga+";
}

// ─────────────────────────
// 比较器真值（INPUT-EV3 Q4）
// ─────────────────────────

/// qsort 比较器真值（0x6f373160 纯核；INPUT-EV3 Q4 emu A1–A5 五向量钉）：
/// 元素={+0 句柄, +4 f32 距离²}、cdecl (a,b)——`comiss a.d²,b.d²→seta→
/// lea eax,[eax*2-1]`：**a.d²>b.d²→+1，否则一律 −1**（等距 A3／a=NaN 无序
/// A4／+0.0 对 −0.0 等值 A5），永不返 0。b=NaN 时 comiss 同样无序→seta=0
/// →−1（指令语义推导；摘要无此向量，不作断言）。
pub fn comparator(a_d2: f32, b_d2: f32) -> i32 {
    if a_d2 > b_d2 {
        1
    } else {
        -1
    }
}

// ─────────────────────────
// 拾取纯核
// ─────────────────────────

/// 拾取候选单位（投影=显式输入——`[unit vt+0xe0](out;0,-1,0)` 虚调用不
/// 冒充；proj=(x,y) 屏幕坐标投影产物）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PickupUnit {
    /// 单位 id（引擎=句柄域；模型不透明承载）。
    pub id: u32,
    /// 投影坐标 (x,y)。
    pub proj: (f32, f32),
    /// 可选门读数（TRefCnt 后的可选判定；显式输入）。
    pub selectable: bool,
}

/// 排序稳定性（等距键次序=显式输入维持：比较器对等值两向皆 −1〔A3/A5〕
/// ——序由 qsort 0x6f881240 实现定＝未取证；INPUT-EV3 Q4 消费注记登记）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortStability {
    /// 距离相等时保持输入序（稳定）。
    Stable,
    /// 距离相等时次序不保证（qsort 域）。
    Unstable,
}

/// 拾取结果（最近可选单位）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PickupOutcome {
    pub id: u32,
    pub dist_sq: f32,
    pub stability: SortStability,
}

/// 拾取扫描结果（INPUT-W2 表示法，INPUT-EV3 Q4 消费）：有限 d² 条目参与近
/// 优先序（等距序=[`SortStability`] 显式输入维持）；**d²=NaN 条目单独成组**
/// ——引擎对其落位未取证（比较器对无序对恒返 −1〔A4〕、qsort 0x6f881240
/// 实现未逐句），不冒充排序产物（消费注记登记）。
#[derive(Debug, Clone, PartialEq)]
pub struct PickupScan {
    /// 有限 d² 候选的最近可选命中（无有限可选=None）。
    pub nearest: Option<PickupOutcome>,
    /// d²=NaN 条目的 id（输入序原样保留——分组承载，位置未取证）。
    pub nan_unplaced: Vec<u32>,
}

/// 点选拾取谓词纯核（FUN_6f37a620 形状：投影→dist²→近优先排序→逐个可选
/// 门取最近）。`cursor`=(this+0x90, this+0x94) 光标屏幕坐标。不再 unwrap
/// （旧 `partial_cmp().unwrap()` 对等距返 Equal、对 NaN panic——两点均与
/// INPUT-EV3 Q4 比较器真值相悖，撤除）：有限 d² 按 [`SortStability`] 近优先
/// 排；d²=NaN 条目单独成组（[`PickupScan::nan_unplaced`]），零 panic。
pub fn pick_nearest(
    units: &[PickupUnit],
    cursor: (f32, f32),
    stability: SortStability,
) -> PickupScan {
    let mut finite: Vec<(u32, f32, bool)> = Vec::new();
    let mut nan_unplaced: Vec<u32> = Vec::new();
    for u in units {
        let dx = u.proj.0 - cursor.0;
        let dy = u.proj.1 - cursor.1;
        let d2 = dx * dx + dy * dy;
        if d2.is_nan() {
            // d²=NaN 条目单独成组（位置未取证——不参与序，输入序保留）。
            nan_unplaced.push(u.id);
        } else {
            finite.push((u.id, d2, u.selectable));
        }
    }
    // 近优先排序（FUN_6f374a30 插入排＋qsort 两道原语的合并承载——两道皆
    // 近优先向；相等键的次序由 stability 显式定）。有限域 cmp 恒全序（NaN
    // 已分组；±0.0 等值=Equal，与比较器 A5 同语义），None 支不可达。
    let cmp_finite = |a: &(u32, f32, bool), b: &(u32, f32, bool)| match a.1.partial_cmp(&b.1) {
        Some(o) => o,
        // 不可达（NaN 已分组）；±0.0 等值=Equal（比较器 A5 同语义）。
        None => std::cmp::Ordering::Equal,
    };
    match stability {
        SortStability::Stable => finite.sort_by(cmp_finite),
        SortStability::Unstable => finite.sort_unstable_by(cmp_finite),
    }
    // 逐个可选门取最近（TRefCnt 判定域=调用方投影前置；可选门=显式读数）。
    let nearest = finite
        .into_iter()
        .find(|(_, _, sel)| *sel)
        .map(|(id, d2, _)| PickupOutcome {
            id,
            dist_sq: d2,
            stability,
        });
    PickupScan {
        nearest,
        nan_unplaced,
    }
}

// ─────────────────────────
// 光标前置门纯核
// ─────────────────────────

/// 前置门输入（四门/矩形域/世界 y/命中测试读数=调用方显式承载）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CursorGateInputs {
    /// CGameUI_Accessor 门。
    pub ui_accessor_open: bool,
    /// 门二（0x6f0e2df0）。
    pub gate2_open: bool,
    /// 门三（0x6f350a70）。
    pub gate3_open: bool,
    /// `[this+0x108]` 非零门。
    pub f108_nonzero: bool,
    /// 拖拽矩形域（x0=+0x130、y0=+0x12c、x1=+0x138、y1=+0x134）。
    pub drag_x0: f32,
    pub drag_y0: f32,
    pub drag_x1: f32,
    pub drag_y1: f32,
    /// 世界 y（comiss 读数）。
    pub world_y: f32,
    /// 命中测试（0x6f0a19d0）读数。
    pub hit_test_hit: bool,
}

/// 前置门链结果（已证链逐站；深判=链尾——result 语义在 slot14 侧不产值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorGateOutcome {
    /// 四门之一拦（门序：ui→门二→门三→+0x108）。
    Blocked { stage: u8 },
    /// 拖拽零尺寸门过（[+0x138]−[+0x130]==0 ∧ [+0x134]−[+0x12c]==0）。
    ZeroSizeDrag,
    /// y≥0.577f（世界区上界外——下游支未逐句，链到此为止）。
    AboveWorldBound,
    /// 链全过→0x6f3655d0 深判（hit_test_hit=0x6f0a19d0 读数随行承载）。
    DeepJudge { hit_test_hit: bool },
}

/// 光标前置门链（FUN_6f366950 已证链逐站转录）。
pub fn cursor_class_gates(inp: &CursorGateInputs) -> CursorGateOutcome {
    if !inp.ui_accessor_open {
        return CursorGateOutcome::Blocked { stage: 1 };
    }
    if !inp.gate2_open {
        return CursorGateOutcome::Blocked { stage: 2 };
    }
    if !inp.gate3_open {
        return CursorGateOutcome::Blocked { stage: 3 };
    }
    if !inp.f108_nonzero {
        return CursorGateOutcome::Blocked { stage: 4 };
    }
    let zero_size = (inp.drag_x1 - inp.drag_x0) == 0.0 && (inp.drag_y1 - inp.drag_y0) == 0.0;
    if zero_size {
        return CursorGateOutcome::ZeroSizeDrag;
    }
    if !(inp.world_y < CURSOR_Y_THRESHOLD) {
        return CursorGateOutcome::AboveWorldBound;
    }
    CursorGateOutcome::DeepJudge {
        hit_test_hit: inp.hit_test_hit,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 拾取谓词：距离²基点域与近优先取最近；可选门滤近不可选。
    /// （INPUT-W2 改锚——INPUT-EV3 Q4：pick_nearest 返 [`PickupScan`]，
    /// 有限域走 `nearest`；NaN 分组断言在新套件 battle_input_e0335b。）
    #[test]
    fn pickup_distance_and_nearest() {
        // 基点 (10,20)；单位 A proj (13,20)→d²=9；B proj (10,21)→d²=1。
        let units = [
            PickupUnit {
                id: 1,
                proj: (13.0, 20.0),
                selectable: true,
            },
            PickupUnit {
                id: 2,
                proj: (10.0, 21.0),
                selectable: true,
            },
        ];
        let out = pick_nearest(&units, (10.0, 20.0), SortStability::Stable)
            .nearest
            .expect("可选在");
        assert_eq!(out.id, 2, "近优先取 B（d²=1<9）");
        assert_eq!(out.dist_sq, 1.0);
        // 距离公式逐项：A d²=(13-10)²+(20-20)²=9。
        let out_a = pick_nearest(&units[..1], (10.0, 20.0), SortStability::Stable)
            .nearest
            .unwrap();
        assert_eq!(out_a.dist_sq, 9.0);
        // 不可选滤除：近者不可选→取次近可选。
        let mixed = [
            PickupUnit {
                id: 1,
                proj: (10.0, 21.0),
                selectable: false,
            },
            PickupUnit {
                id: 2,
                proj: (13.0, 20.0),
                selectable: true,
            },
        ];
        let out2 = pick_nearest(&mixed, (10.0, 20.0), SortStability::Unstable)
            .nearest
            .unwrap();
        assert_eq!(out2.id, 2, "近者不可选→次近可选");
        // 全不可选/空表。
        let none = pick_nearest(
            &[PickupUnit {
                id: 1,
                proj: (10.0, 21.0),
                selectable: false,
            }],
            (10.0, 20.0),
            SortStability::Stable,
        );
        assert!(none.nearest.is_none());
        assert!(pick_nearest(&[], (0.0, 0.0), SortStability::Stable)
            .nearest
            .is_none());
        // 稳定性显式入账。
        assert_eq!(out.stability, SortStability::Stable);
        assert_eq!(out2.stability, SortStability::Unstable);
    }

    /// 比较器真值（INPUT-EV3 Q4 emu A1–A5 形状的形状面速查——向量机械对拍
    /// 与探针解析在新套件 battle_input_e0335b S2；此处只钉类型极性）。
    #[test]
    fn comparator_truth_shape() {
        assert_eq!(comparator(1.0, 4.0), -1, "A1 近序 −1");
        assert_eq!(comparator(4.0, 1.0), 1, "A2 远序 +1");
        assert_eq!(comparator(4.0, 4.0), -1, "A3 等距 −1（永不返 0）");
        assert_eq!(
            comparator(f32::from_bits(0x7fc0_0000), 1.0),
            -1,
            "A4 a=NaN 无序 −1"
        );
        assert_eq!(comparator(0.0, -0.0), -1, "A5 ±0.0 等值 −1");
    }

    /// 光标前置门链：四门序→零尺寸门→y 阈值→深判。
    #[test]
    fn cursor_gate_chain_stages() {
        let full = CursorGateInputs {
            ui_accessor_open: true,
            gate2_open: true,
            gate3_open: true,
            f108_nonzero: true,
            drag_x0: 1.0,
            drag_y0: 2.0,
            drag_x1: 5.0,
            drag_y1: 6.0,
            world_y: 0.5,
            hit_test_hit: true,
        };
        assert_eq!(
            cursor_class_gates(&full),
            CursorGateOutcome::DeepJudge { hit_test_hit: true }
        );
        // 四门逐级拦（stage=门序）。
        for (stage, mut inp) in [(1u8, full), (2, full), (3, full), (4, full)] {
            match stage {
                1 => inp.ui_accessor_open = false,
                2 => inp.gate2_open = false,
                3 => inp.gate3_open = false,
                _ => inp.f108_nonzero = false,
            }
            assert_eq!(
                cursor_class_gates(&inp),
                CursorGateOutcome::Blocked { stage }
            );
        }
        // 拖拽零尺寸门。
        let zero = CursorGateInputs {
            drag_x1: full.drag_x0,
            drag_y1: full.drag_y0,
            ..full
        };
        assert_eq!(cursor_class_gates(&zero), CursorGateOutcome::ZeroSizeDrag);
        // y≥0.577f＝上界外。
        let above = CursorGateInputs {
            world_y: 0.577,
            ..full
        };
        assert_eq!(
            cursor_class_gates(&above),
            CursorGateOutcome::AboveWorldBound
        );
    }

    /// 阈值按值定义（位型对拍在集成套件走探针源 0x3f13b646）。
    #[test]
    fn threshold_value_shape() {
        assert_eq!(CURSOR_Y_THRESHOLD, 0.577);
        // 域偏移锚自洽。
        assert_eq!(DRAG_X0_OFF, 0x130);
        assert_eq!(DRAG_Y0_OFF, 0x12c);
        assert_eq!(DRAG_X1_OFF, 0x138);
        assert_eq!(DRAG_Y1_OFF, 0x134);
        assert_eq!(PROJECTION_VT_OFF, 0xe0);
        // CCommandBar 光标读法句柄对域（[+0x18/0x1c] 与 [+0x20/0x24]）。
        assert_eq!(cbar_cursor::HANDLE_TAG_LGA, *b"lga+");
    }
}
