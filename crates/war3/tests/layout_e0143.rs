//! E-0140+E-0143 证据检查：S2 布局求值族活档互证 + 纯语义单测。
//!
//! 期望值取自 docs/evidence/e0140.md 事实①-④、e0143.md 事实①-③ 与摘要
//! `evidence/summaries/e0140-layout-bridge.txt`、`e0143-solver-quads.txt`，
//! 不从实现输出倒推。活档字节与编入常量任何一处不符 = 测试红，不做跳过。
//! 四锚点模板（0x6f95cb90/cb9c/cba8/cbb4）内容物断言＝E-0143 未决② 的零桥
//! 收口（期望字节按 u32 三元组字序构造，防换位污染——仓例 fontraster_e0150）。

mod common;

use common::sha256;
use std::path::Path;
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::{
    anchor_x, anchor_y, extent, framende_hits, invalidation_mask, rect_report, scale_changed,
    AnchorBinding, LayoutRect, QuadEdge, QuadEval, RECT_EPS, SENTINEL, SENTINEL_VA,
};
use war3::fdf::parse;
use war3::fdf::tree::TreeCompiler;
use war3::fdf::value::ValueFaces;
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn load() -> Vec<u8> {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与登记不符"
    );
    data
}

/// 哈希门后解析一次冻结 PE（进程生命周期内复用；leak 为有意）。
fn load_pe() -> &'static PeImage<'static> {
    static PE: std::sync::OnceLock<PeImage<'static>> = std::sync::OnceLock::new();
    PE.get_or_init(|| {
        let data: &'static [u8] = Box::leak(load().into_boxed_slice());
        PeImage::parse(data).expect("Game.dll PE 解析失败")
    })
}

/// VA 是否落在 .text 段（节表换算，非硬编区间）。
fn in_text(pe: &PeImage, va: u32) -> bool {
    let sec = pe.section(".text").expect(".text 段缺失");
    let rva = va - pe.image_base();
    rva >= sec.virtual_address && rva < sec.virtual_address + sec.virtual_size.max(sec.raw_size)
}

fn read_u32_va(pe: &PeImage, va: u32) -> u32 {
    pe.read_u32(pe.va_to_rva(va).expect("VA 不在映像内"))
        .expect("VA 读失败")
}

fn read_va<'a>(pe: &'a PeImage, va: u32, len: usize) -> &'a [u8] {
    pe.read(pe.va_to_rva(va).expect("VA 不在映像内"), len)
        .expect("VA 读失败")
}

/// 活档面①：CFramePointRelative vtable 0x6f95d470 四槽槽值落 .text（E-0140 ①）。
#[test]
fn live_pointrel_vtable_four_slots() {
    let pe = load_pe();
    for (i, want) in war3::fdf::layout::POINTREL_VTABLE.iter().enumerate() {
        let got = read_u32_va(pe, war3::fdf::layout::POINTREL_VTABLE_VA + (i as u32) * 4);
        assert_eq!(got, *want, "槽{i} 槽值与登记不符");
        assert!(in_text(pe, got), "槽{i} 槽值 {got:#x} 未落 .text");
    }
}

/// 活档面②：CLayoutFrame vtable 0x6f95cb54 九槽槽值落 .text（E-0140 ②）。
#[test]
fn live_layoutframe_vtable_nine_slots() {
    let pe = load_pe();
    for (i, want) in war3::fdf::layout::LAYOUTFRAME_VTABLE.iter().enumerate() {
        let got = read_u32_va(
            pe,
            war3::fdf::layout::LAYOUTFRAME_VTABLE_VA + (i as u32) * 4,
        );
        assert_eq!(got, *want, "槽{i} 槽值与登记不符");
        assert!(in_text(pe, got), "槽{i} 槽值 {got:#x} 未落 .text");
    }
}

/// 活档面③（E-0143 未决② 收口）：四锚点模板内容物字节——0xc 间隔、每模板
/// 3×dword 锚 id 组；期望按 u32 字序构造（防换位污染）。模板 id 组与实现
/// [`QuadEdge::template`] 常量互证。
#[test]
fn live_edge_template_contents() {
    let pe = load_pe();
    for (i, va) in war3::fdf::layout::EDGE_TEMPLATE_VAS.iter().enumerate() {
        let mut want = [0u8; 12];
        for (j, id) in war3::fdf::layout::EDGE_TEMPLATE_IDS[i].iter().enumerate() {
            want[j * 4..j * 4 + 4].copy_from_slice(&id.to_le_bytes());
        }
        let got = read_va(pe, *va, 12);
        assert_eq!(got, &want[..], "模板 {va:#x} 内容物与直读登记不符");
    }
    // 模板 VA 与分量绑定互证（QuadEdge 侧常量=活档侧地址一一对应）。
    let l = &war3::fdf::layout::EDGE_TEMPLATE_VAS;
    assert_eq!(QuadEdge::C1.template_va(), l[0]);
    assert_eq!(QuadEdge::C2.template_va(), l[1]);
    assert_eq!(QuadEdge::C3.template_va(), l[2]);
    assert_eq!(QuadEdge::C0.template_va(), l[3]);
    assert_eq!(QuadEdge::C1.template(), [0, 3, 6]);
    assert_eq!(QuadEdge::C2.template(), [0, 1, 2]);
    assert_eq!(QuadEdge::C3.template(), [2, 5, 8]);
    assert_eq!(QuadEdge::C0.template(), [6, 7, 8]);
}

/// 活档面④：哨兵槽 DAT_6fbba120 位于 .data 虚拟尾（RVA 超 raw 区）＝运行时
/// 初始化槽，冻结像内无文件字节——原哨兵数值不可零桥直读（沿留未决，
/// 见 e0140 收口注记）。实现常量取移植自选可区别值（−∞），不冒充原版数值。
#[test]
fn live_sentinel_slot_is_runtime_initialized() {
    let pe = load_pe();
    let sec = pe.section(".data").expect(".data 段缺失");
    let rva = SENTINEL_VA - pe.image_base();
    assert!(
        rva >= sec.virtual_address && rva < sec.virtual_address + sec.virtual_size,
        "哨兵应落 .data 虚拟范围"
    );
    assert!(
        rva - sec.virtual_address >= sec.raw_size,
        "哨兵应在 .data raw 区之外（BSS）——若在 raw 区内则应有文件字节可断言"
    );
    assert!(
        pe.read(rva, 4).is_none(),
        "哨兵 RVA 应不可文件读（PeImage 按节表 raw 界截界）"
    );
    assert_eq!(SENTINEL, f32::NEG_INFINITY, "移植哨兵=自选可区别失败值");
}

/// 活档面⑤：0x6f002e00 失效环静态初始化桩字节（E-0143 ②勘误——
/// `mov eax,0x6fb6641c; not eax; push 0x6f943e70; mov [0x6fb66420],eax;
/// call <atexit>; pop ecx; ret`，非遍历方）。
#[test]
fn live_loop_init_stub_bytes() {
    let pe = load_pe();
    let stub = read_va(
        pe,
        war3::fdf::layout::LOOP_INIT_STUB_VA,
        war3::fdf::layout::LOOP_INIT_STUB_LEN,
    );
    assert_eq!(stub[0], 0xb8, "期望 mov eax, imm32");
    assert_eq!(
        u32::from_le_bytes(stub[1..5].try_into().unwrap()),
        war3::fdf::layout::LOOP_HEAD_VA,
        "imm32 应为环头 0x6fb6641c"
    );
    assert_eq!(&stub[5..7], &[0xf7, 0xd0], "期望 not eax（互反哨兵）");
    assert_eq!(stub[7], 0x68, "期望 push imm32");
    assert_eq!(
        u32::from_le_bytes(stub[8..12].try_into().unwrap()),
        war3::fdf::layout::LOOP_INIT_ATEXIT_ARG_VA,
        "atexit 注册实参应为 0x6f943e70"
    );
    assert_eq!(stub[12], 0xa3, "期望 mov [moffs], eax");
    assert_eq!(
        u32::from_le_bytes(stub[13..17].try_into().unwrap()),
        war3::fdf::layout::LOOP_TAIL_VA,
        "尾指针槽应为 0x6fb66420"
    );
    assert_eq!(stub[17], 0xe8, "期望 call rel32");
    let rel = u32::from_le_bytes(stub[18..22].try_into().unwrap());
    assert_eq!(
        war3::fdf::layout::LOOP_INIT_STUB_VA + 22 + rel,
        war3::fdf::layout::LOOP_INIT_ATEXIT_VA,
        "call 目标应为 CRT atexit 族 0x6f77121f"
    );
    assert_eq!(&stub[22..24], &[0x59, 0xc3], "期望 pop ecx; ret");
    // 拉取式触发面常量：槽1 5 直调点全部落 .text（归属未证=E-0143 未决③沿留）。
    for &caller in &war3::fdf::layout::EVAL_TRIGGERS {
        assert!(in_text(pe, caller), "直调点 {caller:#x} 未落 .text");
    }
}

/// 纯语义①：九宫矩阵全 id（0..8）——列取 id%3（X）、行取 id/3（Y），
/// offset×scale、中点 (hi+lo)×0.5、vt+0x20 门三态（E-0140 ①）。
#[test]
fn nine_grid_matrix_all_ids() {
    let rel = LayoutRect {
        c: [0.1, 0.2, 0.5, 0.7],
    };
    let ox = 0.01f32;
    let oy = 0.02f32;
    let scale = 2.0f32;
    for id in 0u32..9 {
        let x = anchor_x(id, ox, scale, Some(rel), Some(false));
        let y = anchor_y(id, oy, scale, Some(rel), Some(false));
        match id % 3 {
            0 => assert_eq!(x, ox * scale + rel.c[1], "id={id} 左列"),
            1 => assert_eq!(x, (rel.c[3] + rel.c[1]) * 0.5 + ox * scale, "id={id} 中列"),
            _ => assert_eq!(x, ox * scale + rel.c[3], "id={id} 右列"),
        }
        match id / 3 {
            0 => assert_eq!(y, oy * scale + rel.c[2], "id={id} 首行"),
            1 => assert_eq!(y, (rel.c[2] + rel.c[0]) * 0.5 + oy * scale, "id={id} 中行"),
            _ => assert_eq!(y, oy * scale + rel.c[0], "id={id} 末行"),
        }
    }
    // 门=Some(true)（非 0 变换）：X 对 {c1,c3} 做 −c1 平移、Y 对 {c0,c2} 做 −c0。
    assert_eq!(
        anchor_x(0, ox, scale, Some(rel), Some(true)),
        ox * scale + 0.0,
        "变换后左列基线=0"
    );
    assert_eq!(
        anchor_x(2, ox, scale, Some(rel), Some(true)),
        ox * scale + (rel.c[3] - rel.c[1])
    );
    assert_eq!(
        anchor_y(6, oy, scale, Some(rel), Some(true)),
        oy * scale + 0.0,
        "变换后末行基线=0"
    );
    assert_eq!(
        anchor_y(0, oy, scale, Some(rel), Some(true)),
        oy * scale + (rel.c[2] - rel.c[0])
    );
    // 失败三态：相对帧矩形 getter 失败 / 门虚调失败 / id 出 0..8（switch 落穿）。
    assert_eq!(anchor_x(0, ox, scale, None, Some(false)), SENTINEL);
    assert_eq!(anchor_y(0, oy, scale, Some(rel), None), SENTINEL);
    assert_eq!(anchor_x(9, ox, scale, Some(rel), Some(false)), SENTINEL);
    assert_eq!(anchor_y(9, oy, scale, Some(rel), Some(false)), SENTINEL);
    // 确定性（连跑两遍同值）。
    assert_eq!(
        anchor_x(4, ox, scale, Some(rel), Some(false)),
        anchor_x(4, ox, scale, Some(rel), Some(false))
    );
}

/// 纯语义②：SetAllPoints 优先级——四角显式锚全查中不走推导（因子被无视），
/// 结果=四角锚定后的目标矩形（E-0143 ①）。
#[test]
fn quad_setallpoints_four_corners_beats_derivation() {
    let screen = LayoutRect {
        c: [0.0, 0.0, 0.6, 0.8],
    };
    let corners = [0u32, 2, 6, 8]; // TL/TR/BL/BR
    let q = QuadEval {
        anchors: corners
            .iter()
            .map(|&id| AnchorBinding {
                anchor: id,
                offset: [0.0, 0.0],
                relative: Some(screen),
            })
            .collect(),
        // 若误走推导，这两个异常因子会污染结果。
        width_factor: Some(13.0),
        height_factor: Some(7.0),
        scale: 1.0,
    };
    assert_eq!(q.solve(), Some(screen));
    // 带 offset 的单 TL 锚=部分锚：c1/c2 显式（+offset），c3/c0 由尺寸补全。
    let q2 = QuadEval {
        anchors: vec![AnchorBinding {
            anchor: 0,
            offset: [0.05, 0.03],
            relative: Some(screen),
        }],
        width_factor: Some(0.2),
        height_factor: Some(0.1),
        scale: 1.0,
    };
    assert_eq!(
        q2.solve(),
        Some(LayoutRect {
            c: [
                screen.c[2] + 0.03 - 0.1,
                screen.c[1] + 0.05,
                screen.c[2] + 0.03,
                screen.c[1] + 0.05 + 0.2,
            ],
        })
    );
}

/// 纯语义③：部分锚=锚定边+尺寸补全（对侧±宽高推导；X 对槽6 宽、Y 对槽7 高）。
#[test]
fn quad_partial_anchor_completes_by_size() {
    let rel = LayoutRect {
        c: [0.02, 0.1, 0.55, 0.75],
    };
    let w = 0.3f32;
    let h = 0.13f32;
    let q = QuadEval {
        anchors: vec![
            // LEFT（id 3）：c1 显式；TOP（id 1）：c2 显式。
            AnchorBinding {
                anchor: 3,
                offset: [0.0, 0.0],
                relative: Some(rel),
            },
            AnchorBinding {
                anchor: 1,
                offset: [0.0, 0.0],
                relative: Some(rel),
            },
        ],
        width_factor: Some(w),
        height_factor: Some(h),
        scale: 1.0,
    };
    // c1=rel.c1（左列）；c2=rel.c2（首行）；c3=c1+w；c0=c2−h。
    assert_eq!(
        q.solve(),
        Some(LayoutRect {
            c: [rel.c[2] - h, rel.c[1], rel.c[2], rel.c[1] + w],
        })
    );
    // scale 作用于推导尺寸（槽6/7＝scale×因子）与锚 offset 两者。
    let scale = 2.0f32;
    let qs = QuadEval {
        scale,
        width_factor: Some(w),
        height_factor: Some(h),
        ..q.clone()
    };
    let solved = qs.solve().unwrap();
    assert_eq!(solved.c[3], rel.c[1] + scale * w);
    assert_eq!(solved.c[0], rel.c[2] - scale * h);
}

/// 纯语义④：重入环检测——无显式锚的轴两分量互推（X 对 c1↔c3），再入即返
/// 哨兵（布局环=重入检测失败，E-0143 ①）；任一分量哨兵→瀑布整体 None。
#[test]
fn quad_cycle_returns_sentinel() {
    // 全无锚：X/Y 两对互推环。
    let q = QuadEval {
        anchors: vec![],
        width_factor: Some(0.1),
        height_factor: Some(0.1),
        scale: 1.0,
    };
    assert_eq!(q.solve(), None);
    assert_eq!(q.evaluate(QuadEdge::C1), SENTINEL);
    assert_eq!(q.evaluate(QuadEdge::C3), SENTINEL);
    assert_eq!(q.evaluate(QuadEdge::C0), SENTINEL);
    assert_eq!(q.evaluate(QuadEdge::C2), SENTINEL);
    // Y 轴双显式锚可解，X 轴互推环仍在 → 整体 None。
    let rel = LayoutRect {
        c: [0.0, 0.0, 0.5, 0.5],
    };
    let qy = QuadEval {
        anchors: vec![
            AnchorBinding {
                anchor: 1,
                offset: [0.0, 0.0],
                relative: Some(rel),
            }, // TOP→c2
            AnchorBinding {
                anchor: 7,
                offset: [0.0, 0.0],
                relative: Some(rel),
            }, // BOTTOM→c0
        ],
        width_factor: Some(0.2),
        height_factor: Some(0.1),
        scale: 1.0,
    };
    assert_eq!(qy.evaluate(QuadEdge::C2), rel.c[2]);
    assert_eq!(qy.evaluate(QuadEdge::C0), rel.c[0]);
    assert_eq!(qy.solve(), None, "X 轴互推环→哨兵→瀑布整体无效");
}

/// 纯语义⑤：显式锚求值失败（相对帧矩形无效）＝哨兵，与未中同形走推导；
/// 因子缺失（+0x58/+0x5c 构造初值未证）＝该轴推导不可求值。
#[test]
fn quad_unusable_inputs_are_unsolvable_not_guessed() {
    let rel = LayoutRect {
        c: [0.0, 0.1, 0.5, 0.9],
    };
    // 相对帧无效：锚求值=哨兵 → 对侧也依赖锚 → 环 → 哨兵。
    let q = QuadEval {
        anchors: vec![AnchorBinding {
            anchor: 3,
            offset: [0.0, 0.0],
            relative: None,
        }],
        width_factor: Some(0.2),
        height_factor: Some(0.1),
        scale: 1.0,
    };
    assert_eq!(q.solve(), None);
    // 显式锚可用但本轴对侧推导缺因子：c1 显式可求，c3 不可求 → 整体 None。
    let qf = QuadEval {
        anchors: vec![AnchorBinding {
            anchor: 3,
            offset: [0.0, 0.0],
            relative: Some(rel),
        }],
        width_factor: None,
        height_factor: Some(0.1),
        scale: 1.0,
    };
    assert_eq!(qf.evaluate(QuadEdge::C1), rel.c[1]);
    assert_eq!(qf.evaluate(QuadEdge::C3), SENTINEL);
    assert_eq!(qf.solve(), None);
}

/// 纯语义⑥：槽0 位掩码失效分发（逐分量 ε 比较＋跨度位＋零跨度 0xf）与
/// FRAMENODE 关心位分发（E-0140 ②）。
#[test]
fn invalidation_masks_and_framende_dispatch() {
    let old = LayoutRect {
        c: [0.0, 0.0, 1.0, 1.0],
    };
    assert_eq!(invalidation_mask(&old, &old), 0);
    let mut new = old;
    new.c[3] = 1.5; // c3 变＋X 跨度变
    assert_eq!(
        invalidation_mask(&old, &new),
        0xa | war3::fdf::layout::MASK_SPAN_CHANGE_X
    );
    let mut new = old;
    new.c[2] = 1.5; // c2 变＋Y 跨度变
    assert_eq!(
        invalidation_mask(&old, &new),
        0x3 | war3::fdf::layout::MASK_SPAN_CHANGE_Y
    );
    let mut new = old;
    new.c[1] = 0.5; // c1 变＋X 跨度变
    assert_eq!(
        invalidation_mask(&old, &new),
        0x5 | war3::fdf::layout::MASK_SPAN_CHANGE_X
    );
    let mut new = old;
    new.c[0] = 0.5; // c0 变＋Y 跨度变
    assert_eq!(
        invalidation_mask(&old, &new),
        0xc | war3::fdf::layout::MASK_SPAN_CHANGE_Y
    );
    // 整体平移：四分量位全置、跨度位不置。
    let shifted = LayoutRect {
        c: [0.5, 0.5, 1.5, 1.5],
    };
    assert_eq!(invalidation_mask(&old, &shifted), 0x3 | 0x5 | 0xa | 0xc);
    // ε 门：恰 ε 置位（>=），半 ε 不置位。
    let mut tiny = old;
    tiny.c[3] = 1.0 + RECT_EPS;
    assert_eq!(
        invalidation_mask(&old, &tiny),
        0xa | war3::fdf::layout::MASK_SPAN_CHANGE_X
    );
    let mut half = old;
    half.c[3] = 1.0 + RECT_EPS / 2.0;
    assert_eq!(invalidation_mask(&old, &half), 0);
    // 零跨度 → |=0xf。
    let zero = LayoutRect { c: [0.0; 4] };
    assert_eq!(
        invalidation_mask(&zero, &zero),
        war3::fdf::layout::MASK_ZERO_SPAN
    );
    // FRAMENODE 分发：关心位 ∩ 失效掩码命中即插环（链序）。0xf 关心位不含
    // 0x10/0x20 跨度位——只中分量位。
    let cares = [
        0x1u32,
        0x10,
        0x20,
        war3::fdf::layout::FRAMENODE_INITIAL_CARE,
    ];
    assert_eq!(
        framende_hits(&cares, 0x10).collect::<Vec<_>>(),
        vec![1usize]
    );
    assert_eq!(framende_hits(&cares, 0x2).collect::<Vec<_>>(), vec![3usize]);
}

/// 纯语义⑦：九槽契约的纯函数面——槽4 有效门、槽6/7＝scale×因子、
/// 槽5 ε 变化门；对象字段偏移常量锚（E-0140 ①②③反推布局）。
#[test]
fn slot_contract_helpers() {
    let r = LayoutRect {
        c: [0.1, 0.2, 0.3, 0.4],
    };
    assert_eq!(rect_report(false, &r), None, "槽4 无效不上报");
    assert_eq!(rect_report(true, &r), Some(r));
    assert_eq!(extent(2.0, 0.25), 0.5, "槽6/7＝scale×因子");
    assert!(scale_changed(1.0, 1.0 + RECT_EPS), "槽5 ε 内变化才失效");
    assert!(!scale_changed(1.0, 1.0 + RECT_EPS / 2.0));
    assert!(!scale_changed(1.0, 1.0));
    assert_eq!(war3::fdf::layout::OFF_RECT, 0x44, "矩形四分量首");
    assert_eq!(war3::fdf::layout::OFF_VALID, 0x54, "有效门");
    assert_eq!(war3::fdf::layout::OFF_WIDTH_FACTOR, 0x58);
    assert_eq!(war3::fdf::layout::OFF_HEIGHT_FACTOR, 0x5c);
    assert_eq!(war3::fdf::layout::OFF_SCALE, 0x60, "尺度");
    assert_eq!(war3::fdf::layout::OFF_GUARD_BITS, 0x2c, "重入卫兵位");
    assert_eq!(
        war3::fdf::layout::OFF_FRAMENODE_HEAD,
        0x40,
        "FRAMENODE 链头"
    );
    assert_eq!(
        war3::fdf::layout::FRAMENODE_INITIAL_CARE,
        0xf,
        "装配注册关心位"
    );
}

/// 端到端：E-0116 定义树（AST→布局输入）→ E-0140① 九宫锚求值 →
/// E-0143① 四分量求值 → 矩形。屏幕矩形为测试夹具（调用方给定），不冒充
/// 原版屏幕默认。
#[test]
fn end_to_end_tree_to_rect() {
    let pe = load_pe();
    let dfa = Dfa::from_pe(pe).expect("七表装载失败");
    let faces = ValueFaces::from_pe(pe).expect("值文法锚装载失败");
    let screen = LayoutRect {
        c: [0.0, 0.0, 0.6, 0.8],
    };

    // 左+顶两锚＋宽高：部分锚=锚定边+尺寸补全。
    let text = concat!(
        "Frame \"SIMPLEFRAME\" \"Host\" {\n",
        "    Width 0.3,\n",
        "    Height 0.2,\n",
        "    SetPoint LEFT, \"Screen\", LEFT, 0.0, 0.0,\n",
        "    SetPoint TOP, \"Screen\", TOP, 0.0, 0.0,\n",
        "}\n",
    );
    let doc = parse(text).expect("FDF 解析失败");
    let compiler = TreeCompiler::new(vec![doc]).expect("建表失败");
    let tree = compiler
        .build("Host", &dfa, &faces)
        .expect("构建 Host 失败");
    let host = tree.node(tree.root()).expect("根节点缺失");
    assert_eq!(host.layout.points.len(), 2, "SetPoint 双锚无损（E-0116）");
    let q = QuadEval::from_layout_inputs(&host.layout, 1.0, |name| {
        (name == "Screen").then_some(screen)
    });
    let w = 0.3f32;
    let h = 0.2f32;
    assert_eq!(
        q.solve(),
        Some(LayoutRect {
            c: [screen.c[2] - h, screen.c[1], screen.c[2], screen.c[1] + w],
        })
    );

    // 四角显式锚（SetAllPoints 的求值侧形态）且无 Width/Height：全查中不走
    // 推导，尺寸缺省不阻塞。
    let text2 = concat!(
        "Frame \"SIMPLEFRAME\" \"Corners\" {\n",
        "    SetPoint TOPLEFT, \"Screen\", TOPLEFT, 0.0, 0.0,\n",
        "    SetPoint TOPRIGHT, \"Screen\", TOPRIGHT, 0.0, 0.0,\n",
        "    SetPoint BOTTOMLEFT, \"Screen\", BOTTOMLEFT, 0.0, 0.0,\n",
        "    SetPoint BOTTOMRIGHT, \"Screen\", BOTTOMRIGHT, 0.0, 0.0,\n",
        "}\n",
    );
    let doc2 = parse(text2).expect("FDF 解析失败");
    let compiler2 = TreeCompiler::new(vec![doc2]).expect("建表失败");
    let tree2 = compiler2
        .build("Corners", &dfa, &faces)
        .expect("构建 Corners 失败");
    let corners = tree2.node(tree2.root()).expect("根节点缺失");
    assert!(corners.layout.width.is_none() && corners.layout.height.is_none());
    let q2 = QuadEval::from_layout_inputs(&corners.layout, 1.0, |name| {
        (name == "Screen").then_some(screen)
    });
    assert_eq!(q2.solve(), Some(screen));
}
