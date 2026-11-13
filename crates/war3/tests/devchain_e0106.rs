//! E-0106 证据检查：渲染状态脏队列/gamma 换算链/CGxDevice 基表与 OGL 派生表
//! 活档互证与模型真值表。
//!
//! 期望值取自 docs/evidence/e0106.md 事实①②③与摘要
//! `evidence/summaries/e0106-g1tail.txt`（06e82c01）/
//! `e0106-gamma-chain.txt`（22b5d386）/`e0106-col-vtable.txt`（66250eeb），
//! 不从实现输出倒推。语料缺失/任何一处活档字节与编入常量不符 = 测试红，
//! 不做跳过。

mod common;

use common::sha256;
use std::path::Path;
use war3::devchain::{
    dirty_flush_lifo, dirty_pow2_ceil, gamma_convert, read_cgx_base_slot, read_ogl_vtable_slots,
    read_str, render_state_op, shadow_slots, RenderStateOp, StateSlot, A_DIRTY_OFF, A_SLOT_STRIDE,
    A_STACK_OFF, B_SLOT_STRIDE, B_STACK_OFF, CGX_BASE_COL_VA, CGX_BASE_SLOT17_FRAME_SCHED,
    CGX_BASE_SLOT3_ASSEMBLE_PRE, CGX_BASE_TAIL_STRING, CGX_BASE_TD_NAME, CGX_BASE_TD_VA,
    CGX_BASE_VTABLE_VA, CLEAR_SLOT, DIRTY_FLUSH, DIRTY_FLUSH_SITES, DIRTY_HEAD_ARRAY,
    DIRTY_HEAD_CAPACITY, DIRTY_HEAD_COUNT, DIRTY_HEAD_GRANULARITY, DIRTY_POW2_CEIL,
    DIRTY_QUEUE_PROBE, FN_ASSEMBLE_BODY, FN_GL_TEX_UPLOAD, FN_MODE_RETRY, GAMMA_ADD_VA,
    GAMMA_APPLY_BODY, GAMMA_CAP_BIT, GAMMA_CAP_FIELD_OFF, GAMMA_CAP_QUERY, GAMMA_CASE5_CALL_VA,
    GAMMA_CASE5_VA, GAMMA_DIVISOR_BITS, GAMMA_DIVISOR_VA, GAMMA_GETTER, GAMMA_INT_DOUBLE_FIX_VA,
    GAMMA_JMP_ENTRIES, GAMMA_JMP_SELECTOR, GAMMA_JMP_TABLE, GAMMA_PUBLIC_THUNK, GAMMA_RAMP_OFF,
    GAMMA_REAPPLY_SITES, GAMMA_SECOND_BODY, GAMMA_SECOND_OBJ_OFF, GAMMA_SECOND_OBJ_VT_OFF,
    GAMMA_SETTER, GAMMA_STATE_MACHINE, GL_AMBIENT, GL_AMBIENT_AND_DIFFUSE, GL_BLEND,
    GL_FRONT_AND_BACK, GL_POLYGON_OFFSET_FILL, OGL_TAIL_STRING_VA, OGL_TD_NAME, OGL_TD_VA,
    OGL_VTABLE_SLOTS, POLY_OFFSET_SLOPE_FACTOR, POLY_OFFSET_UNITS, STATE_APPLY, STATE_ENUM_NAME_VA,
    STATE_SLOTS,
};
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

fn bytes_at<'a>(image: &'a PeImage<'a>, data: &'a [u8], va: u32, len: usize) -> &'a [u8] {
    let rva = image.va_to_rva(va).expect("VA 不在映射内");
    let off = image.rva_to_offset(rva).expect("RVA 无文件偏移") as usize;
    &data[off..off + len]
}

/// ① 常量面：脏队列布局与 flush 族（e0106 事实①）。
#[test]
fn dirty_queue_constants() {
    assert_eq!(DIRTY_QUEUE_PROBE, 0x6f0e_5270);
    assert_eq!(DIRTY_HEAD_CAPACITY, 0x24);
    assert_eq!(DIRTY_HEAD_COUNT, 0x28);
    assert_eq!(DIRTY_HEAD_ARRAY, 0x2c);
    assert_eq!(DIRTY_HEAD_GRANULARITY, 0x30);
    assert_eq!(DIRTY_FLUSH, 0x6f0e_54f0);
    assert_eq!(DIRTY_POW2_CEIL, 0x6f0e_4cc0);
    assert_eq!(STATE_APPLY, 0x6f0e_a310);
    assert_eq!(STATE_ENUM_NAME_VA, 0x6fb7_e3e8);
    assert_eq!(A_STACK_OFF, 0x52c);
    assert_eq!(A_SLOT_STRIDE, 0x14);
    assert_eq!(A_DIRTY_OFF, 0x10);
    assert_eq!(B_STACK_OFF, 0x538);
    assert_eq!(B_SLOT_STRIDE, 0xc);
    assert_eq!(STATE_SLOTS, 5);
    assert_eq!(
        DIRTY_FLUSH_SITES,
        [0x6f0e_a500, 0x6f0e_aa30, 0x6f0e_f590, 0x6f0e_f910]
    );
    // GL 立即数（槽1 switch 内）。
    assert_eq!(GL_POLYGON_OFFSET_FILL, 0x8037);
    assert_eq!(GL_FRONT_AND_BACK, 0x408);
    assert_eq!(GL_AMBIENT_AND_DIFFUSE, 0x1602);
    assert_eq!(GL_AMBIENT, 0x1600);
    assert_eq!(GL_BLEND, 0xba1);
    assert_eq!(POLY_OFFSET_SLOPE_FACTOR, -16.0);
    assert_eq!(POLY_OFFSET_UNITS, -1.0);
}

/// ② 脏队列模型：影子按位取反首刷必触发＋LIFO 派发序＋清脏幂等
/// （e0106 事实①；A/B 分配点未决沿留，模型只承载登记语义）。
#[test]
fn dirty_queue_model() {
    // pow2 取整：登记例 5→8。
    assert_eq!(dirty_pow2_ceil(5), 8);
    // 影子=按位取反：任意 A 与其影子必不等 → 首刷必触发。
    let a = [
        slot(1, 2, 3, true),
        slot(0, 0, 0, false),
        slot(0xffff_ffff, 0, 7, true),
        slot(4, 5, 6, true),
        slot(0, 0, 0, true),
    ];
    let mut b = shadow_slots(&a);
    for i in 0..STATE_SLOTS {
        assert_ne!(
            b[i],
            [a[i].d0, a[i].d1, a[i].d2],
            "影子必不等（首刷必触发）"
        );
    }
    // LIFO：脏∧A≠B 才派发；序=索引递减。槽1 非脏不派发。
    let mut a2 = a;
    let mut b2 = shadow_slots(&a2);
    assert_eq!(dirty_flush_lifo(&mut a2, &mut b2), vec![4, 3, 2, 0]);
    // 派发后：B←A、全槽清脏 → 再刷零派发（幂等）。
    assert!(dirty_flush_lifo(&mut a2, &mut b2).is_empty());
    assert!(a2.iter().all(|s| !s.dirty));
    // B 已同步后仅置脏不改变值：dirty∧A==B → 不派发（值相等短路）。
    let mut a3 = a2;
    a3[2].dirty = true;
    let mut b3 = b2;
    assert!(dirty_flush_lifo(&mut a3, &mut b3).is_empty());
    // 改值+置脏 → 派发该槽。
    a3[2].d0 = 9;
    a3[2].dirty = true;
    assert_eq!(dirty_flush_lifo(&mut a3, &mut b3), vec![2]);
    assert_eq!(b3[2], [9, a[2].d1, a[2].d2]);
}

/// ③ 槽1 五态映射（e0106 事实①）。
#[test]
fn render_state_op_mapping() {
    assert_eq!(render_state_op(0), Some(RenderStateOp::PolygonOffset));
    assert_eq!(
        render_state_op(1),
        Some(RenderStateOp::MaterialAmbientDiffuse)
    );
    assert_eq!(render_state_op(2), Some(RenderStateOp::MaterialAmbient));
    assert_eq!(render_state_op(3), Some(RenderStateOp::BlendToggle));
    assert_eq!(render_state_op(4), Some(RenderStateOp::Noop));
    assert_eq!(render_state_op(5), None);
}

/// ④ gamma 常量面与换算真值（e0106 事实②）。
#[test]
fn gamma_chain_constants_and_convert() {
    assert_eq!(GAMMA_STATE_MACHINE, 0x6f02_3310);
    assert_eq!(GAMMA_JMP_TABLE, 0x6f02_3844);
    assert_eq!(GAMMA_JMP_SELECTOR, 0x6f02_38bc);
    assert_eq!(GAMMA_JMP_ENTRIES, 59);
    assert_eq!(GAMMA_CASE5_VA, 0x6f02_34af);
    assert_eq!(GAMMA_CASE5_CALL_VA, 0x6f02_34e5);
    assert_eq!(GAMMA_PUBLIC_THUNK, 0x6f0e_3310);
    assert_eq!(GAMMA_APPLY_BODY, 0x6f0e_7750);
    assert_eq!(GAMMA_SETTER, 0x6f0e_50a0);
    assert_eq!(GAMMA_GETTER, 0x6f0e_5000);
    assert_eq!(GAMMA_SECOND_BODY, 0x6f0e_c0d0);
    assert_eq!(GAMMA_SECOND_OBJ_OFF, 0x584);
    assert_eq!(GAMMA_SECOND_OBJ_VT_OFF, 0x54);
    assert_eq!(GAMMA_CAP_FIELD_OFF, 0x594);
    assert_eq!(GAMMA_CAP_BIT, 0x2_0000);
    assert_eq!(GAMMA_CAP_QUERY, 0x6f0e_51f0);
    assert_eq!(
        GAMMA_REAPPLY_SITES,
        [0x6f0e_7e50, 0x6f0e_7670, 0x6f0e_f590, 0x6f0e_c940]
    );
    assert_eq!(GAMMA_DIVISOR_VA, 0x6f95_17b8);
    assert_eq!(GAMMA_ADD_VA, 0x6f95_17bc);
    assert_eq!(GAMMA_INT_DOUBLE_FIX_VA, 0x6f95_17c0);
    // 换算式 (100−v)/100.0f：默认 30→0.7；边界 0→1.0/100→0.0。
    assert_eq!(gamma_convert(30), 0.7f32);
    assert_eq!(gamma_convert(0), 1.0f32);
    assert_eq!(gamma_convert(100), 0.0f32);
}

/// ⑤ gamma 活档字节锚：除数位型/加数/int→double 修正表/状态5 case 首五字节/
/// call rel32 反算（e0106 摘要 gamma-chain §1-2 机械提取）。
#[test]
fn gamma_live_byte_anchors() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    // 除数 100.0f 位型 0x42c80000；加数 0.0f。
    assert_eq!(
        u32::from_le_bytes(
            bytes_at(&image, &data, GAMMA_DIVISOR_VA, 4)
                .try_into()
                .unwrap()
        ),
        GAMMA_DIVISOR_BITS
    );
    assert_eq!(
        u32::from_le_bytes(bytes_at(&image, &data, GAMMA_ADD_VA, 4).try_into().unwrap()),
        0
    );
    // int→double 修正表 {0.0, 4294967296.0}。
    let fix = bytes_at(&image, &data, GAMMA_INT_DOUBLE_FIX_VA, 16);
    assert_eq!(f64::from_le_bytes(fix[0..8].try_into().unwrap()), 0.0);
    assert_eq!(
        f64::from_le_bytes(fix[8..16].try_into().unwrap()),
        4294967296.0
    );
    // 状态5 case 首指令 `b8 64 00 00 00`（mov eax,0x64）。
    assert_eq!(
        bytes_at(&image, &data, GAMMA_CASE5_VA, 5),
        &[0xb8, 0x64, 0x00, 0x00, 0x00]
    );
    // call rel32 @0x6f0234e5 → 0x6f0e3310。
    let call = bytes_at(&image, &data, GAMMA_CASE5_CALL_VA, 5);
    assert_eq!(call[0], 0xe8);
    let rel = i32::from_le_bytes(call[1..5].try_into().unwrap());
    assert_eq!(
        (GAMMA_CASE5_CALL_VA as i64 + 5 + rel as i64) as u32,
        GAMMA_PUBLIC_THUNK
    );
    // 元素类型 RTTI 名串。
    assert_eq!(
        read_str(&image, STATE_ENUM_NAME_VA, 32),
        Some(".?AW4EGxRenderState@@")
    );
}

/// ⑥ CGxDevice 基表：三锚槽活档直读＋TD 名串＋表尾内嵌串（e0106 事实③）。
#[test]
fn cgx_base_table_live_read() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    assert_eq!(CGX_BASE_VTABLE_VA, 0x6f95_d738);
    assert_eq!(CGX_BASE_COL_VA, 0x6fa7_081c);
    assert_eq!(CGX_BASE_TD_VA, 0x6fb7_e454);
    // TD +8 名串。
    assert_eq!(
        read_str(&image, CGX_BASE_TD_VA + 8, 24),
        Some(CGX_BASE_TD_NAME)
    );
    // 三锚槽活档值。
    assert_eq!(
        read_cgx_base_slot(&image, 3).unwrap(),
        CGX_BASE_SLOT3_ASSEMBLE_PRE
    );
    assert_eq!(read_cgx_base_slot(&image, 7).unwrap(), GAMMA_SETTER);
    assert_eq!(
        read_cgx_base_slot(&image, 17).unwrap(),
        CGX_BASE_SLOT17_FRAME_SCHED
    );
    // 表尾内嵌串（基表 45 槽后）。
    assert_eq!(
        read_str(&image, CGX_BASE_VTABLE_VA + 45 * 4, 40),
        Some(CGX_BASE_TAIL_STRING)
    );
}

/// ⑦ OGL 派生表 45 槽活档逐值＋锚位自交叉（e0106 col-vtable 机械 dump）。
#[test]
fn ogl_vtable_live_read_and_cross_anchors() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let live = read_ogl_vtable_slots(&image).expect("OGL 表读取失败");
    assert_eq!(live.len(), 45);
    assert_eq!(live, OGL_VTABLE_SLOTS, "45 槽逐值与 col-vtable dump 全等");
    // TD 名串＋表尾串。
    assert_eq!(OGL_TD_VA, 0x6fb7_e4a0);
    assert_eq!(read_str(&image, OGL_TD_VA + 8, 32), Some(OGL_TD_NAME));
    assert_eq!(
        read_str(&image, OGL_TAIL_STRING_VA, 48),
        Some("CGxDeviceOpenGL\\CGxDeviceOpenGl.cpp")
    );
    // 模块内交叉锚（与本模块 §①⑥ 既有常量同址）。
    assert_eq!(OGL_VTABLE_SLOTS[0], FN_GL_TEX_UPLOAD);
    assert_eq!(OGL_VTABLE_SLOTS[1], STATE_APPLY);
    assert_eq!(OGL_VTABLE_SLOTS[3], FN_ASSEMBLE_BODY);
    assert_eq!(OGL_VTABLE_SLOTS[5], FN_MODE_RETRY);
    assert_eq!(OGL_VTABLE_SLOTS[7], GAMMA_APPLY_BODY);
    assert_eq!(OGL_VTABLE_SLOTS[CLEAR_SLOT as usize], 0x6f0e_66f0);
    // 槽17 分工：OGL=帧呈现循环 0x6f0f0cc0（wglSwapLayerBuffers），
    // 基表=帧调度 0x6f0e65a0——两表两职责。
    assert_eq!(OGL_VTABLE_SLOTS[17], 0x6f0f_0cc0);
    assert_eq!(CGX_BASE_SLOT17_FRAME_SCHED, 0x6f0e_65a0);
    // gamma 双表分工：基表槽7=存值器，OGL 槽7=应用体。
    assert_ne!(OGL_VTABLE_SLOTS[7], GAMMA_SETTER);
    assert_eq!(GAMMA_RAMP_OFF, 0x57c);
}

fn slot(d0: u32, d1: u32, d2: u32, dirty: bool) -> StateSlot {
    StateSlot { d0, d1, d2, dirty }
}
