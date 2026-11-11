//! E-0137 证据检查：泵尾环形记录队列 + 修饰键两段体 + 语义锚
//! × E-0117 摘要指令级互证。
//!
//! 期望值取自已登记证据（转录错位即红）：
//! - `evidence/summaries/e0117-event-tail.txt`（E-0117 事实②③④：
//!   FUN_6f1535a0/6f1536d0/0x6f153620/空闲链三体/预滤三查询/修饰键）
//! - `docs/evidence/e0137.md`（契约+验收输入/预期）

use war3::window::pump::{modifier_state, modifier_vk, targets, RingLog16};

// ---------------------------------------------------------------------------
// ① 队列机械层（FUN_6f1536d0/6f1535a0/0x6f153620 逐分支）
// ---------------------------------------------------------------------------

#[test]
fn ring_log_mechanics() {
    // 空态（两游标相等）：fill 零写入、pop 返 None（raw xor eax,eax）。
    let mut ring = RingLog16::default();
    assert!(ring.is_empty());
    ring.fill_field(0, 0xAB);
    assert!(ring.slots.iter().all(|s| s.iter().all(|&v| v == 0)));
    assert_eq!(ring.pop(), None);

    // 追赶填充：读游标落后 3 槽 → 一次 fill 恰写 3 槽的指定字段，
    // 其他字段不动、两游标不动（FUN_6f1536d0 不更新游标）。
    ring = RingLog16 {
        read_cursor: 2,
        fill_bound: 5,
        ..Default::default()
    };
    ring.fill_field(3, 0x71);
    for i in 2..5 {
        assert_eq!(ring.slots[i][4], 0x71, "槽 {i} 第五字段被填");
        assert_eq!(ring.slots[i][0..4], [0; 4], "其余字段不动");
    }
    assert_eq!(ring.slots[1][4], 0);
    assert_eq!(ring.slots[5][4], 0);
    assert_eq!((ring.read_cursor, ring.fill_bound), (2, 5), "游标不动");

    // 弹出：五字段序 +0..+0x10、推进、恒返 Some；空转 None。
    ring.slots[2] = [10, 11, 12, 13, 0x71];
    assert_eq!(ring.pop(), Some([10, 11, 12, 13, 0x71]));
    assert_eq!(ring.read_cursor, 3); // inc 推进
    assert_eq!(ring.pop(), Some([0, 0, 0, 0, 0x71]));
    assert_eq!(ring.read_cursor, 4);
    ring.fill_bound = 4;
    assert_eq!(ring.pop(), None, "追平后空");

    // 回绕：读游标 0xf、填充界回绕后的 0 → 填槽 0xf 后追平；弹出后 0xf→0。
    let mut wrap = RingLog16 {
        read_cursor: 0xF,
        fill_bound: 0,
        ..Default::default()
    };
    wrap.fill_field(0, 9); // 填槽 0xf 的 +4 字段（填后 idx 回绕至 0 追平）
    assert_eq!(wrap.slots[0xF][1], 9);
    wrap.slots[0xF] = [1, 2, 3, 4, 5];
    assert_eq!(wrap.pop(), Some([1, 2, 3, 4, 5]));
    assert_eq!(wrap.read_cursor, 0, "0xf→0 回绕");
    assert!(wrap.is_empty());
}

#[test]
fn pump_tail_sequence() {
    // 泵尾序接线（raw `FUN_6f1536d0(ecx=3, edx=[ebp-0x10])` →
    // `FUN_6f1535a0(五出参)`）：ecx=3=字段序 → 写槽+0x10 第五字段；
    // 弹出后第五出参=写入值。
    let mut ring = RingLog16 {
        read_cursor: 0,
        fill_bound: 2, // 外框已推填充界两槽
        ..Default::default()
    };
    ring.fill_field(3, 0x1337); // ecx=3, edx=[ebp-0x10]
    let first = ring.pop().unwrap();
    assert_eq!(first[4], 0x1337, "tag=第五字段");
    assert_eq!(first[0..4], [0; 4], "前四字段无写点在案");
    let second = ring.pop().unwrap();
    assert_eq!(second[4], 0x1337, "追赶填充覆盖全部未追平槽");
    assert_eq!(ring.pop(), None);
}

// ---------------------------------------------------------------------------
// ② 修饰键两段体（FUN_6f14d8b0 逐分支）
// ---------------------------------------------------------------------------

#[test]
fn modifier_probe_shape() {
    // 第一段 cmp/dec 链：which→VK。
    assert_eq!(modifier_vk(0), 0x11, "0→VK_CONTROL");
    assert_eq!(modifier_vk(1), 0x10, "1→VK_SHIFT");
    assert_eq!(modifier_vk(2), 0x12, "2→VK_MENU");
    // 非法 which→VK 0（eax=0 仍走第二段查询，非早退）。
    assert_eq!(modifier_vk(5), 0);
    assert_eq!(modifier_vk(0xFFFF_FFFF), 0);

    // 第二段：GetKeyState 高位带 & 0xf000 → setne（bit12-15 任一置位）。
    assert!(modifier_state(-0x8000_i16), "最高位（按下态）");
    assert!(modifier_state(0x1000), "bit12 带内命中");
    assert!(modifier_state(0x3000), "带内多 bit");
    assert!(!modifier_state(0x0FFF), "bit0-11 带外");
    assert!(!modifier_state(0x0F00), "bit8-11 带外");
    assert!(!modifier_state(0), "零");
}

// ---------------------------------------------------------------------------
// ③ 锚断言（E-0117 摘要逐址；漂移即红）
// ---------------------------------------------------------------------------

#[test]
fn anchors() {
    // 环形队列（事实②）。
    assert_eq!(targets::RING_LOG_BASE, 0x6FBD_AA38);
    assert_eq!(targets::RING_STRIDE, 20);
    assert_eq!(targets::RING_FIELDS, 5);
    assert_eq!(targets::RING_DEPTH, 16);
    assert_eq!(targets::RING_WRAP, 0xF);
    assert_eq!(targets::RING_FILL_FIELD, 0x6F15_36D0);
    assert_eq!(targets::RING_POP, 0x6F15_35A0);
    assert_eq!(targets::RING_IS_EMPTY, 0x6F15_3620);
    assert_eq!(
        (targets::EXIT_PAIR_HEAD, targets::EXIT_PAIR_TAIL),
        (0x6FBD_AB7C, 0x6FBD_AB78)
    );
    // 空闲链三门（事实③）。
    assert_eq!(targets::IDLE_LIST_HEAD, 0x6FB6_84C8);
    assert_eq!(targets::IDLE_COUNTER, 0x6FBD_AC04);
    assert_eq!(targets::SLEEP_THUNK, 0x6F94_E188);
    assert_eq!(targets::IDLE_PROBE, 0x6F15_5870);
    assert_eq!(targets::IDLE_WORK_A, 0x6F15_52E0);
    assert_eq!(targets::IDLE_WORK_B, 0x6F15_5860);
    // 预滤三查询 + sink 装载（事实④）。
    assert_eq!(targets::GETPROPA_THUNK, 0x6F94_E770);
    assert_eq!(targets::OSGUI_POINTER_STR, 0x6F96_2234);
    assert_eq!(targets::GETPARENT_THUNK, 0x6F94_E7B8);
    assert_eq!(targets::UI_DISPATCHER_ARRAY, 0x6FBD_A9D8);
    assert_eq!(targets::OBJ_CAPABILITY_FIELD, 0x44);
    assert_eq!(targets::PREFILTER_ALT_A, 0x6F15_1F90);
    assert_eq!(targets::PREFILTER_ALT_B, 0x6F14_A790);
    assert_eq!(targets::PREFILTER_ALT_C, 0x6F14_A0E0);
    // 修饰键（事实④尾）。
    assert_eq!(targets::GETKEYSTATE_THUNK, 0x6F94_E8B0);
    assert_eq!(
        (
            targets::MODIFIER_VK_CONTROL,
            targets::MODIFIER_VK_SHIFT,
            targets::MODIFIER_VK_MENU
        ),
        (0x11, 0x10, 0x12)
    );
    assert_eq!(targets::KEYSTATE_MASK, 0xF000);
    assert_eq!(targets::MODIFIER_PROBE, 0x6F14_D8B0);
}

// ---------------------------------------------------------------------------
// ④ 既有泵循环回归（E-0104 面零破坏：重钉只动注释+追加）
// ---------------------------------------------------------------------------

#[test]
fn pump_e0104_surface_untouched() {
    // E-0104 核心常量与函数仍按原值暴露（重钉为注释级，函数体零改）。
    assert_eq!(targets::PUMP_LOOP, 0x6F15_336E);
    assert_eq!(targets::QUIT_STATE_SLOT, 0xE);
    assert_eq!(targets::DELIVER_SLOT_FIRST, 14);
    assert_eq!(targets::DELIVER_SLOT_LAST, 24);
    assert_eq!(targets::JUMPTABLE_INDEX_BYTES.len(), 15);
    assert!(war3::window::pump::is_activate_type(6));
    assert!(!war3::window::pump::is_activate_type(7));
    // E-0133 观察者模块共锚（OBSERVER_* 常量族仍单点定义于本 targets）。
    assert_eq!(targets::OBSERVER_WALK, 0x6F05_6340);
}
