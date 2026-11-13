//! E-0140+E-0143+E-0222 证据检查：S2 布局求值族活档互证 + 纯语义单测。
//!
//! 期望值取自 docs/evidence/e0140.md 事实①-④、e0143.md 事实①-③、e0222.md
//! 事实①-④与摘要 `evidence/summaries/e0140-layout-bridge.txt`、
//! `e0143-solver-quads.txt`、`e0222-solver-precise.txt`，不从实现输出倒推。
//! 活档字节与编入常量任何一处不符 = 测试红，不做跳过。
//! 模板/掩码/类名期望按 u32/字节序构造（防换位污染——仓例 fontraster_e0150）。

mod common;

use common::sha256;
use std::path::Path;
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::{
    anchor_x, anchor_y, edge_synth, extent, framende_hits, invalidation_mask, mid_synth,
    rect_report, scale_changed, AnchorBinding, LayoutRect, QuadEdge, QuadEval, SlotQuadEval,
    ANCHOR_SLOT_COUNT, EVAL_TRIGGER_VTABLES, MID_TEMPLATE_IDS, MID_TEMPLATE_VAS, RECT_EPS,
    SENTINEL, SENTINEL_VA, SETPOINT_WRITER_TAIL, SETPOINT_WRITER_VA, SIGN_MASK_BYTES, SIGN_MASK_VA,
    TRIGGER_VTABLE_ADJUSTOR,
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

/// 活档面③（E-0143 未决②收口 + E-0222② 中列/中行模板）：六锚点模板内容物
/// 字节——0xc 间隔、每模板 3×dword 锚 id 组；期望按 u32 字序构造（防换位
/// 污染）。四边模板=own-edge 分组（E-0222②），中列 {1,4,7}/中行 {3,4,5}
/// 消费方=bc9c0/bca40 本体（xrefs 定谳）。
#[test]
fn live_edge_template_contents() {
    let pe = load_pe();
    let edge_vas = &war3::fdf::layout::EDGE_TEMPLATE_VAS;
    let edge_ids = &war3::fdf::layout::EDGE_TEMPLATE_IDS;
    for (i, va) in edge_vas.iter().enumerate() {
        let mut want = [0u8; 12];
        for (j, id) in edge_ids[i].iter().enumerate() {
            want[j * 4..j * 4 + 4].copy_from_slice(&id.to_le_bytes());
        }
        let got = read_va(pe, *va, 12);
        assert_eq!(got, &want[..], "边模板 {va:#x} 内容物与直读登记不符");
    }
    for (i, va) in MID_TEMPLATE_VAS.iter().enumerate() {
        let mut want = [0u8; 12];
        for (j, id) in MID_TEMPLATE_IDS[i].iter().enumerate() {
            want[j * 4..j * 4 + 4].copy_from_slice(&id.to_le_bytes());
        }
        let got = read_va(pe, *va, 12);
        assert_eq!(got, &want[..], "中列/中行模板 {va:#x} 内容物与直读登记不符");
    }
    // 模板 VA 与分量绑定互证（QuadEdge 侧常量=活档侧地址一一对应）。
    assert_eq!(QuadEdge::C1.template_va(), edge_vas[0]);
    assert_eq!(QuadEdge::C2.template_va(), edge_vas[1]);
    assert_eq!(QuadEdge::C3.template_va(), edge_vas[2]);
    assert_eq!(QuadEdge::C0.template_va(), edge_vas[3]);
    assert_eq!(QuadEdge::MidX.template_va(), MID_TEMPLATE_VAS[0]);
    assert_eq!(QuadEdge::MidY.template_va(), MID_TEMPLATE_VAS[1]);
    assert_eq!(QuadEdge::C1.template(), [0, 3, 6]);
    assert_eq!(QuadEdge::C2.template(), [0, 1, 2]);
    assert_eq!(QuadEdge::C3.template(), [2, 5, 8]);
    assert_eq!(QuadEdge::C0.template(), [6, 7, 8]);
    assert_eq!(QuadEdge::MidX.template(), [1, 4, 7]);
    assert_eq!(QuadEdge::MidY.template(), [3, 4, 5]);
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
    // 拉取式触发面常量：槽1 5 直调点全部落 .text（E-0222④ 已归五复合帧类）。
    for &caller in &war3::fdf::layout::EVAL_TRIGGERS {
        assert!(in_text(pe, caller), "直调点 {caller:#x} 未落 .text");
    }
}

/// 活档面⑥（E-0222②③ 写方链）：符号位掩码 16B（XORPS 取负常量）、槽写方
/// `mov esi,[edi+ebx*4+0x8]`（槽表 this+8+slot×4 直写）与尾 `ret 0x18`
/// （6 栈参调用约定）、取负站点（cef0/bc840 各 +0x51 处 `xorps xmm0,[掩码]`）、
/// 合成/查找/分配/装配/施加方体落 .text。
#[test]
fn live_e0222_writer_chain_anchors() {
    let pe = load_pe();
    // 符号位掩码（read_bytes 0x6f95a590 16B 实证转录）。
    assert_eq!(
        read_va(pe, SIGN_MASK_VA, 16),
        &SIGN_MASK_BYTES[..],
        "符号位掩码字节与登记不符"
    );
    // 槽写方：slot 表直写指令（+0x0b）与 ret 0x18 尾（+0x6e）。
    assert_eq!(
        read_va(pe, SETPOINT_WRITER_VA + 0x0b, 4),
        &[0x8b, 0x74, 0x9f, 0x08],
        "槽写方应含 mov esi,[edi+ebx*4+0x8]（槽表 this+8+slot×4）"
    );
    assert_eq!(
        read_va(pe, SETPOINT_WRITER_VA + 0x6e, 6),
        &SETPOINT_WRITER_TAIL[..],
        "槽写方尾应=pop edi/esi/ebx; pop ebp; ret 0x18（6 栈参）"
    );
    // cef0/bc840 的 −w/−h 取负站点：XORPS XMM0,[0x6f95a590]（+0x51）。
    let xorps = [0x0f, 0x57, 0x05, 0x90, 0xa5, 0x95, 0x6f];
    assert_eq!(
        read_va(pe, war3::fdf::layout::QUAD_EVALUATOR_VAS[0] + 0x51, 7),
        &xorps[..],
        "cef0 应在 +0x51 处 XORPS 取负（−w）"
    );
    assert_eq!(
        read_va(pe, war3::fdf::layout::QUAD_EVALUATOR_VAS[1] + 0x51, 7),
        &xorps[..],
        "bc840 应在 +0x51 处 XORPS 取负（−h）"
    );
    // 六求值器+合成/查找/分配/装配/施加方全链落 .text。
    for (i, e) in [
        QuadEdge::C1,
        QuadEdge::C0,
        QuadEdge::C3,
        QuadEdge::C2,
        QuadEdge::MidX,
        QuadEdge::MidY,
    ]
    .into_iter()
    .enumerate()
    {
        assert!(in_text(pe, e.evaluator_va()), "求值器{i} 未落 .text");
    }
    for va in [
        war3::fdf::layout::EDGE_SYNTH_VA,
        war3::fdf::layout::MID_SYNTH_VA,
        war3::fdf::layout::TEMPLATE_LOOKUP_VAS[0],
        war3::fdf::layout::TEMPLATE_LOOKUP_VAS[1],
        war3::fdf::layout::ANCHOR_ALLOCATOR_VA,
        war3::fdf::layout::ASSEMBLER_VA,
        war3::fdf::layout::NAME_RESOLVER_VA,
    ] {
        assert!(in_text(pe, va), "写方链体 {va:#x} 未落 .text");
    }
    for &va in &war3::fdf::layout::SETPOINT_APPLIERS {
        assert!(in_text(pe, va), "施加方 {va:#x} 未落 .text");
    }
    assert_eq!(ANCHOR_SLOT_COUNT, 9, "锚点槽表=9 槽（E-0222① 定谳）");
}

/// 活档面⑦（E-0222④）：5 直调点=五复合帧类槽1 覆写——vtable+4=覆写体、
/// vtable−4=RTTI COL、COL+4=this 调整量 0xb4（CLayoutFrame 次基子对象）、
/// COL+0xC=TD 绝对 VA、TD+0x8=".?AV<类名>@@"（零桥探针
/// evidence/parsers/probe_e0222_vtable_slots.py 同法，COL 校准对=e0083）。
#[test]
fn live_e0222_trigger_vtables_rtti() {
    let pe = load_pe();
    for (class, vtable, func) in EVAL_TRIGGER_VTABLES {
        assert_eq!(
            read_u32_va(pe, vtable + 4),
            func,
            "vtable {vtable:#x} 槽1 应为覆写体 {func:#x}"
        );
        assert!(in_text(pe, func), "覆写体 {func:#x} 未落 .text");
        let col = read_u32_va(pe, vtable - 4);
        assert!(!in_text(pe, col), "COL {col:#x} 应落数据段（非 .text）");
        assert_eq!(
            read_u32_va(pe, col + 4),
            TRIGGER_VTABLE_ADJUSTOR,
            "{class} COL this 调整量应=0xb4"
        );
        let td = read_u32_va(pe, col + 0xc);
        let want = format!(".?AV{class}@@");
        let got = read_va(pe, td + 8, want.len());
        assert_eq!(
            std::str::from_utf8(got).unwrap(),
            want,
            "{class} RTTI 类名与登记不符"
        );
    }
}

/// 纯语义①：九宫矩阵全 id（0..8）——列取 id%3（X）、行取 id/3（Y），
/// offset×scale、中点 (hi+lo)×0.5、vt+0x20 门三态（E-0140 ①；id=SetPoint to，
/// E-0222③）。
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
}

/// 纯语义②（E-0222② 合成体逐支）：edge_synth（bda10 三支）与 mid_synth
/// （bd980 三支）精确算术。
#[test]
fn edge_mid_synth_exact_branches() {
    // bda10(m,o,s)：① m 哨∧o 有效∧s≠0 → o+s；② 双有效 → 2m−o；③ m 有效∧o 哨∧s≠0 → m+s/2。
    assert_eq!(edge_synth(SENTINEL, 5.0, 2.0), 7.0, "①对侧推导");
    assert_eq!(edge_synth(4.0, 6.0, 1.0), 2.0, "②中值反射 2m−o");
    assert_eq!(edge_synth(4.0, SENTINEL, 1.0), 4.5, "③半尺寸");
    // s==0 / 双哨失败面 → 哨兵。
    assert_eq!(edge_synth(SENTINEL, 5.0, 0.0), SENTINEL);
    assert_eq!(edge_synth(4.0, SENTINEL, 0.0), SENTINEL);
    assert_eq!(edge_synth(SENTINEL, SENTINEL, 1.0), SENTINEL);
    // bd980(a,b,s)：均值 / a+s/2 / b−s/2。
    assert_eq!(mid_synth(2.0, 6.0, 4.0), 4.0, "均值");
    assert_eq!(mid_synth(2.0, SENTINEL, 4.0), 4.0, "仅 a");
    assert_eq!(mid_synth(SENTINEL, 6.0, 4.0), 4.0, "仅 b");
    assert_eq!(mid_synth(2.0, SENTINEL, 0.0), SENTINEL);
    assert_eq!(mid_synth(SENTINEL, 6.0, 0.0), SENTINEL);
    assert_eq!(mid_synth(SENTINEL, SENTINEL, 4.0), SENTINEL);
}

/// 纯语义③：SetAllPoints 优先级——四角显式锚（from=own 角）全查中不走推导
/// （因子被无视），结果=四角锚定后的目标矩形（E-0143 ①+E-0222② own-edge 语义）。
#[test]
fn quad_setallpoints_four_corners_beats_derivation() {
    let screen = LayoutRect {
        c: [0.0, 0.0, 0.6, 0.8],
    };
    let corners = [0u32, 2, 6, 8]; // TL/TR/BL/BR（from=to=own 角）
    let mut q = SlotQuadEval {
        slots: [const { None }; ANCHOR_SLOT_COUNT],
        // 若误走推导，这两个异常因子会污染结果。
        width_factor: Some(13.0),
        height_factor: Some(7.0),
        scale: 1.0,
    };
    for &id in &corners {
        q.slots[id as usize] = Some(AnchorBinding {
            anchor: id,
            offset: [0.0, 0.0],
            relative: Some(screen),
        });
    }
    assert_eq!(q.solve(), Some(screen));
}

/// 纯语义④：部分锚=锚定边显式+其余边经中列/中行反射（E-0222② 精确算术——
/// 勘 E-0143 时期「对侧±尺寸补全」近似：中列/中行显式锚存在时 derive 走
/// bda10 反射支 2m−o，恰好还原相对帧对侧边；宽高因子在反射路径不被消费）。
#[test]
fn quad_partial_anchor_completes_by_mid_reflection() {
    let rel = LayoutRect {
        c: [2.0, 8.0, 20.0, 28.0],
    };
    let mut q = SlotQuadEval {
        slots: [const { None }; ANCHOR_SLOT_COUNT],
        width_factor: Some(4.0),
        height_factor: Some(2.0),
        scale: 1.0,
    };
    // LEFT（from=3,to=3）：c1 显式；TOP（from=1,to=1）：c2 显式；且 from=1 落
    // 中列模板 {1,4,7}、from=3 落中行模板 {3,4,5}——MidX/MidY 亦显式。
    q.slots[3] = Some(AnchorBinding {
        anchor: 3,
        offset: [0.0, 0.0],
        relative: Some(rel),
    });
    q.slots[1] = Some(AnchorBinding {
        anchor: 1,
        offset: [0.0, 0.0],
        relative: Some(rel),
    });
    // c3=bda10(MidX, c1, +w)=2·MidX−c1=rel.c3（反射）；c0=bda10(MidY, c2, −h)
    // =2·MidY−c2=rel.c0（反射）。
    let solved = q.solve().unwrap();
    assert_eq!(solved.c[1], rel.c[1], "c1=own LEFT 锚显式");
    assert_eq!(solved.c[2], rel.c[2], "c2=own TOP 锚显式");
    assert_eq!(solved.c[3], rel.c[3], "c3=MidX 反射 2m−o 还原对侧边");
    assert_eq!(solved.c[0], rel.c[0], "c0=MidY 反射 2m−o 还原对侧边");
    // 反射支无尺寸项：scale 变化不迁移结果（offset 亦 0）。
    let mut qs = q.clone();
    qs.scale = 2.0;
    assert_eq!(qs.solve(), Some(rel), "反射支无尺寸/偏移项，scale 不变结果");
}

/// 纯语义⑤：CENTER 锚（from=4）——中列/中行显式值+四边半尺寸对称展开
/// （E-0222②：MidX/bd980/bda10 组合面；对侧推导依赖 Mid 时边值=Mid±s/2）。
#[test]
fn quad_centered_anchor_mid_expansion() {
    let rel = LayoutRect {
        c: [0.0, 8.0, 16.0, 24.0],
    };
    let (ox, oy) = (1.0f32, 2.0f32);
    let (w, h) = (4.0f32, 2.0f32);
    let mut q = SlotQuadEval {
        slots: [const { None }; ANCHOR_SLOT_COUNT],
        width_factor: Some(w),
        height_factor: Some(h),
        scale: 1.0,
    };
    q.slots[4] = Some(AnchorBinding {
        anchor: 4,
        offset: [ox, oy],
        relative: Some(rel),
    });
    let mid_x = anchor_x(4, ox, 1.0, Some(rel), Some(false));
    let mid_y = anchor_y(4, oy, 1.0, Some(rel), Some(false));
    assert_eq!(mid_x, (rel.c[3] + rel.c[1]) * 0.5 + ox);
    assert_eq!(mid_y, (rel.c[2] + rel.c[0]) * 0.5 + oy);
    assert_eq!(q.evaluate(QuadEdge::MidX), mid_x);
    assert_eq!(q.evaluate(QuadEdge::MidY), mid_y);
    // 四边：Mid 显式+对侧推导依赖 Mid（对侧自身 derive 链命中哨兵）→ 半尺寸支
    // m±s/2（c1=−w/2、c3=+w/2、c0=−h/2、c2=+h/2）。
    assert_eq!(q.evaluate(QuadEdge::C1), mid_x - w / 2.0);
    assert_eq!(q.evaluate(QuadEdge::C3), mid_x + w / 2.0);
    assert_eq!(q.evaluate(QuadEdge::C0), mid_y - h / 2.0);
    assert_eq!(q.evaluate(QuadEdge::C2), mid_y + h / 2.0);
    assert_eq!(
        q.solve(),
        Some(LayoutRect {
            c: [
                mid_y - h / 2.0,
                mid_x - w / 2.0,
                mid_y + h / 2.0,
                mid_x + w / 2.0
            ],
        })
    );
}

/// 纯语义⑥：重入环检测——无显式锚的轴两分量互推（X 对 c1↔c3 经 MidX），再入
/// 即返哨兵（布局环=重入检测失败，E-0143 ①+E-0222② 卫兵 bit0..bit5）；任一分量
/// 哨兵→瀑布整体 None。
#[test]
fn quad_cycle_returns_sentinel() {
    // 全无锚：X/Y 两对互推环。
    let q = SlotQuadEval {
        slots: [const { None }; ANCHOR_SLOT_COUNT],
        width_factor: Some(0.1),
        height_factor: Some(0.1),
        scale: 1.0,
    };
    assert_eq!(q.solve(), None);
    assert_eq!(q.evaluate(QuadEdge::C1), SENTINEL);
    assert_eq!(q.evaluate(QuadEdge::C3), SENTINEL);
    assert_eq!(q.evaluate(QuadEdge::C0), SENTINEL);
    assert_eq!(q.evaluate(QuadEdge::C2), SENTINEL);
    assert_eq!(q.evaluate(QuadEdge::MidX), SENTINEL);
    assert_eq!(q.evaluate(QuadEdge::MidY), SENTINEL);
    // 对照：own TR/BR 双角锚（from=2/from=8）——own-edge 分组下每个锚同时携带
    // 行/列轴信息（slot 2 ∈ c2 模板 {0,1,2} ∧ c3 模板 {2,5,8}；slot 8 ∈ c0 模板
    // {6,7,8} ∧ c3 模板 {2,5,8}），全矩形可解（E-0222② 分组语义的几何必然）。
    let rel = LayoutRect {
        c: [0.0, 0.0, 0.5, 0.5],
    };
    let mut qy = SlotQuadEval {
        slots: [const { None }; ANCHOR_SLOT_COUNT],
        width_factor: Some(0.2),
        height_factor: Some(0.1),
        scale: 1.0,
    };
    qy.slots[2] = Some(AnchorBinding {
        anchor: 2,
        offset: [0.0, 0.0],
        relative: Some(rel),
    });
    qy.slots[8] = Some(AnchorBinding {
        anchor: 8,
        offset: [0.0, 0.0],
        relative: Some(rel),
    });
    assert_eq!(qy.evaluate(QuadEdge::C2), rel.c[2]);
    assert_eq!(qy.evaluate(QuadEdge::C0), rel.c[0]);
    // c1：MidX 无显式 → bd980(SENT, c3, w)=c3−w/2 → bda10 反射=c3−w（own TR 定 x）。
    assert_eq!(
        qy.solve(),
        Some(LayoutRect {
            c: [rel.c[0], rel.c[3] - 0.2, rel.c[2], rel.c[3]],
        }),
        "TR+BL 双角锚全矩形可解"
    );
    // 对照②：from=1（own TOP）落中列模板 {1,4,7}——X 轴经 MidX 反射可解
    // （E-0222② own-edge 分组语义）。
    let rel2 = LayoutRect {
        c: [0.0, 8.0, 16.0, 24.0],
    };
    let mut qx = SlotQuadEval {
        slots: [const { None }; ANCHOR_SLOT_COUNT],
        width_factor: Some(4.0),
        height_factor: Some(2.0),
        scale: 1.0,
    };
    qx.slots[1] = Some(AnchorBinding {
        anchor: 1,
        offset: [0.0, 0.0],
        relative: Some(rel2),
    });
    let mid_x = (rel2.c[3] + rel2.c[1]) * 0.5;
    assert_eq!(qx.evaluate(QuadEdge::MidX), mid_x);
    assert_eq!(
        qx.solve(),
        Some(LayoutRect {
            c: [rel2.c[2] - 2.0, mid_x - 2.0, rel2.c[2], mid_x + 2.0],
        }),
        "own TOP 锚解锁 X 轴（MidX 显式+反射/半尺寸支）；c0=own TOP 行−h（MidY 无显式走对侧推导）"
    );
}

/// 纯语义⑦：显式锚求值失败（相对帧矩形无效）＝哨兵，模板扫描落穿继续下一
/// 模板 id（E-0222① 落穿语义）；落穿尽→推导；推导缺因子＝该轴不可求值。
#[test]
fn quad_unusable_inputs_are_unsolvable_not_guessed() {
    let rel = LayoutRect {
        c: [0.0, 0.1, 0.5, 0.9],
    };
    // 相对帧无效：锚求值=哨兵 → 落穿尽 → derive 依赖锚 → 环 → 哨兵。
    let mut q = SlotQuadEval {
        slots: [const { None }; ANCHOR_SLOT_COUNT],
        width_factor: Some(0.2),
        height_factor: Some(0.1),
        scale: 1.0,
    };
    q.slots[3] = Some(AnchorBinding {
        anchor: 3,
        offset: [0.0, 0.0],
        relative: None,
    });
    assert_eq!(q.solve(), None);
    // 显式锚可用但本轴 derive 缺因子：c1 显式可求，c3 不可求 → 整体 None。
    let mut qf = SlotQuadEval {
        slots: [const { None }; ANCHOR_SLOT_COUNT],
        width_factor: None,
        height_factor: Some(0.1),
        scale: 1.0,
    };
    qf.slots[3] = Some(AnchorBinding {
        anchor: 3,
        offset: [0.0, 0.0],
        relative: Some(rel),
    });
    assert_eq!(qf.evaluate(QuadEdge::C1), rel.c[1]);
    assert_eq!(qf.evaluate(QuadEdge::C3), SENTINEL);
    assert_eq!(qf.solve(), None);
}

/// 纯语义⑧：同 from 覆写=后写者胜（bd8a0 旧锚注销释放覆写语义，E-0222③）；
/// from 越界声明丢弃（解析层锚名表 0..9 不可达面，建模按安全丢弃）。
#[test]
fn quad_same_slot_last_writer_wins() {
    let a = LayoutRect {
        c: [0.0, 0.1, 0.5, 0.9],
    };
    let b = LayoutRect {
        c: [1.0, 1.1, 1.5, 1.9],
    };
    let mut q = SlotQuadEval {
        slots: [const { None }; ANCHOR_SLOT_COUNT],
        width_factor: Some(0.2),
        height_factor: Some(0.1),
        scale: 1.0,
    };
    q.slots[3] = Some(AnchorBinding {
        anchor: 3,
        offset: [0.0, 0.0],
        relative: Some(a),
    });
    q.slots[3] = Some(AnchorBinding {
        anchor: 3,
        offset: [0.0, 0.0],
        relative: Some(b),
    });
    assert_eq!(q.evaluate(QuadEdge::C1), b.c[1], "同 from 后写者胜");
}

/// 纯语义⑨（E-0222③ E-0216 动因闭环）：MainMenu SP 链 `SetPoint from=TR(2),
/// to=BR(8), y=+0.005`——from/to 施加语义下全矩形可解、无重叠（对照 e0216.md
/// 消费注记 1 的「约一钮高重叠」建模缺位）。值取二进制精确（2 的幂/半值）防
/// 浮点路径尘。
#[test]
fn quad_sp_chain_tr_to_br_solves_without_overlap() {
    let prev = LayoutRect {
        c: [2.0, 4.0, 12.0, 16.0],
    };
    let (w, h, dy) = (8.0f32, 4.0f32, 0.5f32);
    let mut q = SlotQuadEval {
        slots: [const { None }; ANCHOR_SLOT_COUNT],
        width_factor: Some(w),
        height_factor: Some(h),
        scale: 1.0,
    };
    q.slots[2] = Some(AnchorBinding {
        anchor: 8,
        offset: [0.0, dy],
        relative: Some(prev),
    });
    // c2（own 首行，模板 {0,1,2} 含槽 2）= to 8 末行 → prev.c0+dy；
    // c0 = bda10(MidY 链, c2, −h) = prev.c0+dy−h；c3 显式 = prev.c3；c1 = prev.c3−w。
    let want = LayoutRect {
        c: [prev.c[0] + dy - h, prev.c[3] - w, prev.c[0] + dy, prev.c[3]],
    };
    assert_eq!(q.solve(), Some(want));
    // 逐边对照（MidX/MidY 半尺寸反射支路径）。
    assert_eq!(q.evaluate(QuadEdge::C3), prev.c[3]);
    assert_eq!(q.evaluate(QuadEdge::C2), prev.c[0] + dy);
    assert_eq!(q.evaluate(QuadEdge::MidX), prev.c[3] - w / 2.0);
    assert_eq!(q.evaluate(QuadEdge::MidY), prev.c[0] + dy - h / 2.0);
    assert_eq!(q.evaluate(QuadEdge::C1), prev.c[3] - w);
    assert_eq!(q.evaluate(QuadEdge::C0), prev.c[0] + dy - h);
}

/// 纯语义⑩：槽0 位掩码失效分发（逐分量 ε 比较＋跨度位＋零跨度 0xf）与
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

/// 纯语义⑪：九槽契约的纯函数面——槽4 有效门、槽6/7＝scale×因子、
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

/// 端到端：E-0116 定义树（AST→布局输入）→ E-0222③ from/to 施加 →
/// E-0222② 六求值器 → 矩形。屏幕矩形为测试夹具（调用方给定），不冒充
/// 原版屏幕默认。
#[test]
fn end_to_end_tree_to_rect() {
    let pe = load_pe();
    let dfa = Dfa::from_pe(pe).expect("七表装载失败");
    let faces = ValueFaces::from_pe(pe).expect("值文法锚装载失败");
    let screen = LayoutRect {
        c: [0.0, 0.0, 0.6, 0.8],
    };

    // 左+顶两锚：c1/c2 显式；from=1/3 落中列/中行模板 → MidX/MidY 显式 →
    // c3/c0 经 bda10 反射支 2m−o 还原相对帧对侧边（E-0222②；宽高因子在反射
    // 路径不被消费，Width/Height 声明不迁移结果）。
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
    let q = SlotQuadEval::from_layout_inputs(&host.layout, 1.0, |name| {
        (name == "Screen").then_some(screen)
    });
    assert_eq!(q.solve(), Some(screen), "反射支还原相对帧对侧边");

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
    let q2 = SlotQuadEval::from_layout_inputs(&corners.layout, 1.0, |name| {
        (name == "Screen").then_some(screen)
    });
    assert_eq!(q2.solve(), Some(screen));

    // from≠to 施加（MainMenu SP 链形）：from=TR(2) to=BR(8)——from 入槽定谳面
    // （值取二进制精确防浮点路径尘）。
    let text3 = concat!(
        "Frame \"SIMPLEFRAME\" \"SP\" {\n",
        "    Width 8.0,\n",
        "    Height 4.0,\n",
        "    SetPoint TOPRIGHT, \"Prev\", BOTTOMRIGHT, 0.0, 0.5,\n",
        "}\n",
    );
    let doc3 = parse(text3).expect("FDF 解析失败");
    let compiler3 = TreeCompiler::new(vec![doc3]).expect("建表失败");
    let tree3 = compiler3.build("SP", &dfa, &faces).expect("构建 SP 失败");
    let sp = tree3.node(tree3.root()).expect("根节点缺失");
    let prev = LayoutRect {
        c: [2.0, 4.0, 12.0, 16.0],
    };
    let q3 =
        SlotQuadEval::from_layout_inputs(&sp.layout, 1.0, |name| (name == "Prev").then_some(prev));
    assert_eq!(
        q3.solve(),
        Some(LayoutRect {
            c: [
                prev.c[0] + 0.5 - 4.0,
                prev.c[3] - 8.0,
                prev.c[0] + 0.5,
                prev.c[3]
            ],
        }),
        "from=2/to=8 链全矩形可解无重叠（E-0216 动因闭环）"
    );
    // 近似模型对照（QuadEval 证伪标注面）：同输入 from≠to 不与原版语义对齐
    // ——该模型把 to 当模板匹配键（c0 以 to=8 显式直取、无 MidY 反射链）。
    let legacy =
        QuadEval::from_layout_inputs(&sp.layout, 1.0, |name| (name == "Prev").then_some(prev));
    assert_ne!(
        legacy.solve(),
        q3.solve(),
        "近似模型与规范引擎在 from≠to 声明下应分歧（证伪标注实证）"
    );
}
