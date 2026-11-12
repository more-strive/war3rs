//! E-0094 投递链残面证据检查：广播族/上冒对/当前屏对/TAB 双链体级模型
//! × 五 raw + 摘要 + Game.dll 活档字节互证。
//!
//! 期望值取自已登记证据（转录错位即红）：
//! - `evidence/summaries/e0094-event-dispatch.txt`（E-0094 104 断言；事实②④⑤⑥）
//! - `evidence/summaries/e0059-gluemgr-vtable.txt`（E-0059 槽 27/28/29/31-35 行）
//! - `docs/evidence/e0094.md`（契约 + 认领块验收面）+ 五 raw 伪码逐行。
//!
//! 活档字节门：Game.dll sha256 `e04d1716…` 哈希门下直读——
//! 广播三守卫指令形态 / DAT_6fbba11c·DAT_6fbb9d8c disp32 直写 /
//! TAB 方向探针 sel=1 / 槽14 覆写三例门序指令与 rel32 目标。

mod common;

use std::path::Path;

use common::sha256;
use war3::glue::evtchain::{self, PARENT_VISIBILITY_PAIR};
use war3::glue::gluemgr::{self, GLUEMGR_SLOTS, GLUEMGR_VTABLE_VA};
use war3::pe::PeImage;
use war3::rtti;
use war3::window::dispatch::{
    self, targets, BroadcastCall, BroadcastFamily, BroadcastGuards, BubbleCall, BubbleKind,
    CurrentScreenGlobal, ListStepCall, LoadingOverrideRoute, MaskMatrix, MaskOverrideCall,
    NotifyForwardCall, NotifyGateState, RetargetCall, SiblingEntry, SiblingWalkCall,
};
use war3::window::input;
use war3::window::pump;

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

/// 活档装载体（哈希门；数据一次性 leak 供 PeImage 借用——测试单发）。
struct Live {
    image: PeImage<'static>,
}

fn load() -> Live {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与登记不符"
    );
    let data: &'static [u8] = Box::leak(data.into_boxed_slice());
    let image = PeImage::parse(data).expect("Game.dll PE 解析失败");
    Live { image }
}

impl Live {
    /// 按 VA 直读 n 字节。
    fn rd(&self, va: u32, n: usize) -> &[u8] {
        let rva = self.image.va_to_rva(va).expect("VA 映像内");
        self.image.read(rva, n).expect("段内可读")
    }

    /// 解码 `va` 处 e8 rel32 调用目标。
    fn call_target(&self, va: u32) -> u32 {
        let b = self.rd(va, 5);
        assert_eq!(b[0], 0xe8, "e8 前缀");
        let rel = i32::from_le_bytes(b[1..5].try_into().unwrap());
        va.wrapping_add(5).wrapping_add(rel as u32)
    }

    /// 数据址锚：段虚拟范围内（.data 未初始化尾部=BSS 运行期分配区，
    /// 文件无映射是 PE 正常语义——E-0146/E-0129 配方）且非 .text。
    fn data_va_in_range(&self, va: u32) -> bool {
        let rva = self.image.va_to_rva(va).expect("VA 映像内");
        let in_virtual = self.image.sections().iter().any(|s| {
            rva >= s.virtual_address
                && rva
                    < s.virtual_address
                        .saturating_add(s.virtual_size.max(s.raw_size))
        });
        in_virtual && !rtti::is_code(&self.image, va)
    }
}

// ---------------------------------------------------------------------------
// ① 广播族 31-33：模型 + 活档锚
// ---------------------------------------------------------------------------

#[test]
fn broadcast_models() {
    let g = BroadcastGuards {
        field_30: 0,
        field_34: -1.0,
        field_2c: 0,
        takeover_is_self: false,
    };
    // 三族守卫全过：逐子同槽递归，次序保持子链序。
    for (fam, off, slot) in [
        (BroadcastFamily::A, targets::SLOT31_VT_OFFSET, 31u16),
        (BroadcastFamily::B, targets::SLOT32_VT_OFFSET, 32),
        (BroadcastFamily::C, targets::SLOT33_VT_OFFSET, 33),
    ] {
        let calls = dispatch::broadcast_base(fam, &g, &[7, 8, 9], 0x55);
        assert_eq!(calls[0], BroadcastCall::Guard(true));
        assert_eq!(
            calls[1..],
            [7, 8, 9].map(BroadcastCall::Child),
            "子链序 {fam:?}"
        );
        assert_eq!(fam.child_vt_offset(), off);
        assert_eq!(fam.slot(), slot);
    }

    // 各守卫独立失败 → 零子调用。
    let mut g30 = g;
    g30.field_30 = 1;
    assert_eq!(
        dispatch::broadcast_base(BroadcastFamily::A, &g30, &[7], 0),
        vec![BroadcastCall::Guard(false)]
    );
    let mut g34 = g;
    g34.field_34 = 0.5; // > 0.0
    assert_eq!(
        dispatch::broadcast_base(BroadcastFamily::B, &g34, &[7], 0),
        vec![BroadcastCall::Guard(false)]
    );
    // 恰 0.0 也过（<=0.0）。
    let mut g34z = g;
    g34z.field_34 = 0.0;
    assert_eq!(
        dispatch::broadcast_base(BroadcastFamily::B, &g34z, &[], 0),
        vec![BroadcastCall::Guard(true)]
    );
    let mut g2c = g;
    g2c.field_2c = 3;
    assert_eq!(
        dispatch::broadcast_base(BroadcastFamily::C, &g2c, &[7], 0),
        vec![BroadcastCall::Guard(false)]
    );

    // 槽33 接管者消费：命中时渲染压栈先于子链（raw 次序）。
    let mut t = g;
    t.takeover_is_self = true;
    let calls = dispatch::broadcast_base(BroadcastFamily::C, &t, &[4], 0xAA);
    assert_eq!(
        calls,
        vec![
            BroadcastCall::Guard(true),
            BroadcastCall::TakeoverPush(0xAA),
            BroadcastCall::Child(4),
        ]
    );
    // 未命中：无压栈。
    let calls = dispatch::broadcast_base(BroadcastFamily::C, &g, &[4], 0xAA);
    assert_eq!(
        calls,
        vec![BroadcastCall::Guard(true), BroadcastCall::Child(4)]
    );
}

#[test]
fn broadcast_live_anchors() {
    let live = load();
    // 主 vtable 槽值：GLUEMGR_SLOTS（E-0090 活档表）× 本模块锚双向全等。
    let vt = rtti::read_vtable(&live.image, GLUEMGR_VTABLE_VA).expect("CGlueMgr vtable");
    for (slot, want) in [
        (31usize, targets::SLOT31_BROADCAST_A),
        (32, targets::SLOT32_BROADCAST_B),
        (33, targets::SLOT33_BROADCAST_C),
        (34, targets::SLOT34_BUBBLE_UP),
        (35, targets::SLOT35_BUBBLE_DOWN),
        (27, targets::SLOT27_TEARDOWN),
        (28, targets::SLOT28_SCREEN_ACTIVATE),
        (29, targets::SLOT29_SCREEN_DEACTIVATE),
    ] {
        assert_eq!(vt.slot(slot), Some(want as u32), "槽 {slot}");
        assert_eq!(GLUEMGR_SLOTS[slot], want as u32, "GLUEMGR_SLOTS 槽 {slot}");
    }

    // 守卫指令形态（活档字节直读）：
    // 槽31 `83 79 30 00` = cmp dword [ecx+0x30], 0。
    assert_eq!(&live.rd(0x6f09_b8b3, 4), &[0x83, 0x79, 0x30, 0x00]);
    // 槽32 `f3 0f 10 41 34` = movss xmm0, [ecx+0x34]。
    assert_eq!(
        &live.rd(0x6f09_b8e0 + 3, 5),
        &[0xf3, 0x0f, 0x10, 0x41, 0x34]
    );
    // 槽33 `83 7e 2c 00` = cmp dword [esi+0x2c], 0（esi=this）。
    assert_eq!(&live.rd(0x6f09_b7f0 + 6, 4), &[0x83, 0x7e, 0x2c, 0x00]);
    // 槽33 接管者比对 `39 35 <DAT_6fbb9d8c>` = cmp [0x6fbb9d8c], esi。
    assert_eq!(&live.rd(0x6f09_b7f0 + 0x10, 2), &[0x39, 0x35]);
    assert_eq!(
        live.rd(0x6f09_b7f0 + 0x12, 4),
        gluemgr::BROADCAST_TAKEOVER_GLOBAL_VA.to_le_bytes(),
        "槽33 disp32 = DAT_6fbb9d8c"
    );
    // 接管者数据址：段虚拟范围内（BSS 尾正常）且非 .text。
    assert!(
        live.data_va_in_range(gluemgr::BROADCAST_TAKEOVER_GLOBAL_VA),
        "DAT_6fbb9d8c 数据址锚"
    );
}

// ---------------------------------------------------------------------------
// ② 上冒对 34/35：模型 + 活档锚（父字段/零值压栈）
// ---------------------------------------------------------------------------

#[test]
fn bubble_models() {
    // 槽34：查值 → 压值 → 父态 A → 父槽53。
    let calls = dispatch::bubble_base(BubbleKind::Up, 0x77, Some(42));
    assert_eq!(
        calls,
        vec![
            BubbleCall::WalkValue(0x77),
            BubbleCall::RenderPush(0x77),
            BubbleCall::ParentState(BubbleKind::Up),
            BubbleCall::ParentSlot(53),
        ]
    );
    // 槽35：固定零值 → 父态 B → 父槽52。
    let calls = dispatch::bubble_base(BubbleKind::Down, 0x99, Some(42));
    assert_eq!(
        calls,
        vec![
            BubbleCall::RenderPush(0),
            BubbleCall::ParentState(BubbleKind::Down),
            BubbleCall::ParentSlot(52),
        ]
    );
    // 无父（this+0x38==0）：压栈照发、无父调用（raw 早退）。
    let calls = dispatch::bubble_base(BubbleKind::Up, 0x10, None);
    assert_eq!(
        calls,
        vec![BubbleCall::WalkValue(0x10), BubbleCall::RenderPush(0x10)]
    );
    // 目标对与 evtchain 帧族可见位对同槽（不重复定义语义）。
    assert_eq!(PARENT_VISIBILITY_PAIR, (52, 53));
    // 槽34 查值体：沿 +0x20 链找最近 +0x2c 非零（守卫字段与广播③同址复用）。
    assert_eq!(targets::WALK_2C_CHAIN, 0x6f09_9990);
}

#[test]
fn bubble_live_anchors() {
    let live = load();
    // 槽35 `56 6a 00` = push esi; push 0（FUN_6f09cd50(0) 定值）。
    assert_eq!(&live.rd(0x6f09_b860, 3), &[0x56, 0x6a, 0x00]);
    // 两体 `8b 46 38` = mov eax,[esi+0x38]（父字段读）。
    for va in [targets::SLOT34_BUBBLE_UP, targets::SLOT35_BUBBLE_DOWN] {
        let body = live.rd(va as u32, 32);
        assert!(
            body.windows(3).any(|w| w == [0x8b, 0x46, 0x38]),
            "父字段 +0x38 读 @{va:#x}"
        );
    }
    // 槽34 头两调用：查值体 + 渲染压栈（rel32 解码）。
    assert_eq!(live.call_target(0x6f09_b833), targets::WALK_2C_CHAIN as u32);
    assert_eq!(live.call_target(0x6f09_b83b), targets::RENDER_PUSH as u32);
    // 渲染压栈体首调 = 渲染状态机查询 FUN_6f0ca010。
    assert_eq!(
        live.call_target(0x6f09_cd50 + 3),
        targets::RENDER_STATE_QUERY as u32
    );
}

// ---------------------------------------------------------------------------
// ③ 当前屏对 28/29：模型 + 活档锚（DAT_6fbba11c 直写链）
// ---------------------------------------------------------------------------

#[test]
fn current_screen_pair_models() {
    let mut g = CurrentScreenGlobal::default();
    assert_eq!(g.current, None);
    // 槽28：全局写 this + 侧效（thiscall this+0xb4 上 FUN_6f0bd630(0)）。
    assert_eq!(
        dispatch::screen_activate(&mut g, 0x1000),
        vec![
            dispatch::ScreenPairCall::WriteThis,
            dispatch::ScreenPairCall::ActivateSideEffect,
        ]
    );
    assert_eq!(g.current, Some(0x1000));
    // 槽29：全局清 0。
    assert_eq!(
        dispatch::screen_deactivate(&mut g),
        vec![dispatch::ScreenPairCall::WriteZero]
    );
    assert_eq!(g.current, None);
    // 槽27 拆除条件清：仅当全局==this 才清。
    dispatch::screen_activate(&mut g, 0x2000);
    assert!(!dispatch::teardown_conditional_clear(&mut g, 0x1000));
    assert_eq!(g.current, Some(0x2000), "非当前屏拆除不清全局");
    assert!(dispatch::teardown_conditional_clear(&mut g, 0x2000));
    assert_eq!(g.current, None);
    // 全局址锚与 E-0090 相同。
    assert_eq!(
        gluemgr::CURRENT_SCREEN_GLOBAL_VA,
        0x6fbb_a11c,
        "DAT_6fbba11c"
    );
}

#[test]
fn current_screen_live_anchors() {
    let live = load();
    // 槽28 `89 0d <DAT_6fbba11c>` = mov [0x6fbba11c], ecx。
    assert_eq!(&live.rd(0x6f0c_a310, 2), &[0x89, 0x0d]);
    assert_eq!(
        live.rd(0x6f0c_a310 + 2, 4),
        gluemgr::CURRENT_SCREEN_GLOBAL_VA.to_le_bytes()
    );
    // 槽28 侧效：`81 c1 b4 00 00 00` = add ecx, 0xb4 → thiscall 宿主子对象；
    // `6a 00` 实参 0 → rel32 目标 FUN_6f0bd630。
    assert_eq!(
        &live.rd(0x6f0c_a310 + 6, 6),
        &[0x81, 0xc1, 0xb4, 0x00, 0x00, 0x00]
    );
    assert_eq!(&live.rd(0x6f0c_a310 + 0xC, 2), &[0x6a, 0x00]);
    assert_eq!(
        live.call_target(0x6f0c_a310 + 0xE),
        targets::ACTIVATE_SIDE_EFFECT as u32
    );
    // 槽29 `c7 05 <DAT_6fbba11c> 00 00 00 00` = mov dword [全局], 0。
    assert_eq!(
        live.rd(0x6f0c_a330, 10),
        [
            0xc7, 0x05, 0x1c, 0xa1, 0xbb, 0x6f, // DAT_6fbba11c disp32
            0x00, 0x00, 0x00, 0x00,
        ]
    );
    // 槽27 条件清：`a1 <全局>` 读 + `3b c6` cmp + `a3 <全局>` 回写。
    assert_eq!(&live.rd(0x6f0c_a340 + 9, 1), &[0xa1]);
    assert_eq!(
        live.rd(0x6f0c_a340 + 0xA, 4),
        gluemgr::CURRENT_SCREEN_GLOBAL_VA.to_le_bytes()
    );
    assert_eq!(&live.rd(0x6f0c_a340 + 0xE, 2), &[0x33, 0xc9]);
    assert_eq!(&live.rd(0x6f0c_a340 + 0x10, 2), &[0x3b, 0xc6]);
    assert_eq!(&live.rd(0x6f0c_a340 + 0x12, 2), &[0x0f, 0x44]); // cmove
    assert_eq!(&live.rd(0x6f0c_a355, 1), &[0xa3]);
    // 数据址锚：段虚拟范围内（BSS 尾正常）且非 .text。
    assert!(
        live.data_va_in_range(gluemgr::CURRENT_SCREEN_GLOBAL_VA),
        "DAT_6fbba11c 数据址锚"
    );
}

// ---------------------------------------------------------------------------
// ④ TAB 双链体 + 焦点门：模型 + 活档锚
// ---------------------------------------------------------------------------

#[test]
fn tab_focus_gate_shape() {
    // 焦点门（FUN_6f14b050）：this+4 == FUN_6f14d670(sel=2)——判定复用
    // input::focus_gate_matches（E-0146 事实④）。
    assert!(input::focus_gate_matches(0x5000, 0x5000));
    assert!(!input::focus_gate_matches(0x5000, 0x6000));
    // pump.rs 锚级常量对合（E-0104 已载，本模块不重复声明）。
    assert_eq!(pump::targets::TAB_FOCUS_GATE, 0x6F14_B050);
    assert_eq!(pump::targets::SIBLING_TAB_WALK, 0x6F14_D190);
    assert_eq!(pump::targets::LIST_FOCUS_STEP, 0x6F14_BCA0);
    assert_eq!(pump::targets::PREFILTER_FOCUS_QUERY, 0x6F14_D670);

    let live = load();
    // 门体活档：`8b 71 04`（esi=[ecx+4]）→ `b9 02 00 00 00`（ecx=2=前台窗
    // 取值器 sel）→ call FUN_6f14d670 → `33 c9; 3b f0; 0f 94 c1`（sete）。
    assert_eq!(&live.rd(0x6f14_b051, 3), &[0x8b, 0x71, 0x04]);
    assert_eq!(&live.rd(0x6f14_b054, 5), &[0xb9, 0x02, 0x00, 0x00, 0x00]);
    assert_eq!(
        live.call_target(0x6f14_b059),
        pump::targets::PREFILTER_FOCUS_QUERY as u32
    );
}

#[test]
fn tab_list_step_models() {
    // 全序：扫描命中 → 方向（Shift）→ 取索引 → 计数 → 环绕 → 设 → 通知。
    let items = [None, Some(0x40), None]; // 首个 type-0xF 项在 idx 1
    let calls = dispatch::list_focus_step(&items, 2, 4, false).unwrap();
    assert_eq!(
        calls,
        vec![
            ListStepCall::ScanFound(0x40),
            ListStepCall::DirectionProbe(false),
            ListStepCall::GetIndex(2),
            ListStepCall::CountQuery(4),
            ListStepCall::WrappedIndex(3),
            ListStepCall::SetIndex(3),
            ListStepCall::Notify,
        ]
    );
    // Shift 倒退 + 负回绕：current 0 → -1 → count-1。
    let calls = dispatch::list_focus_step(&items, 0, 4, true).unwrap();
    assert_eq!(calls[4], ListStepCall::WrappedIndex(3));
    // 前向越界回 0：current 3/count 4 → 4 → 0。
    let calls = dispatch::list_focus_step(&items, 3, 4, false).unwrap();
    assert_eq!(calls[4], ListStepCall::WrappedIndex(0));
    // 环绕算法与 input::tab_next_index（E-0146）逐值一致。
    for cur in 0..4i32 {
        for count in 1..=5i32 {
            if cur >= count {
                continue;
            }
            for back in [false, true] {
                let seq = dispatch::list_focus_step(&items, cur, count, back).unwrap();
                let ListStepCall::WrappedIndex(got) = seq[4] else {
                    unreachable!()
                };
                assert_eq!(got, input::tab_next_index(cur, count, back));
            }
        }
    }
    // 无 type-0xF 项 → None（raw 返 0 零副作用）。
    assert_eq!(dispatch::list_focus_step(&[None, None], 0, 4, false), None);
    // 通知实参对 (2,0)。
    assert_eq!(targets::NOTIFY_ARGS, (2, 0));

    let live = load();
    // 扫描体活档（0x6f14bca0）：项类型判定 `83 78 10 0f` = cmp [eax+0x10],0xF。
    assert_eq!(&live.rd(0x6f14_bca0 + 0x12, 4), &[0x83, 0x78, 0x10, 0x0f]);
    // 续体（0x6f14bce0 起）方向探针 `b9 01 00 00 00` = sel 1（Shift；
    // E-0146「Ctrl」标签勘精，见 dispatch 模块文档）→ `57` push edi →
    // call FUN_6f14d8b0。
    assert_eq!(&live.rd(0x6f14_bce4, 5), &[0xb9, 0x01, 0x00, 0x00, 0x00]);
    assert_eq!(&live.rd(0x6f14_bce9, 1), &[0x57]);
    assert_eq!(
        live.call_target(0x6f14_bcea),
        pump::targets::MODIFIER_PROBE as u32
    );
    // 槽23 取 / 槽22 设：`ff 50 5c` / `ff 52 58`（活档唯一定位）。
    assert_eq!(
        &live.rd(0x6f14_bcf5, 3),
        &[0xff, 0x50, 0x5c],
        "槽23 取（vt+0x5C）"
    );
    assert_eq!(
        &live.rd(0x6f14_bd1c, 3),
        &[0xff, 0x52, 0x58],
        "槽22 设（vt+0x58）"
    );
    // 计数查询体 `68 04 13 00 00` = push 0x1304；`ff 71 14` = push [ecx+0x14]。
    assert_eq!(
        &live.rd(input::anchor::INDEX_COUNT + 4, 5),
        &[0x68, 0x04, 0x13, 0x00, 0x00]
    );
    assert_eq!(
        &live.rd(input::anchor::INDEX_COUNT + 9, 3),
        &[0xff, 0x71, 0x14]
    );
    // 通知实参活档：`6a 00 6a 02`（逆序压栈 p2=0、p1=2）→ `8b cb` →
    // call FUN_6f14f1d0。
    let notify_site = 0x6f14_bd1f;
    assert_eq!(&live.rd(notify_site, 4), &[0x6a, 0x00, 0x6a, 0x02]);
    assert_eq!(&live.rd(notify_site + 4, 2), &[0x8b, 0xcb]);
    assert_eq!(
        live.call_target(notify_site + 6),
        targets::NOTIFY_FORWARD as u32
    );
}

#[test]
fn tab_sibling_walk_models() {
    let mk = |id: usize, order: i32, hwnd: u32| SiblingEntry {
        id,
        order,
        enabled: true,
        visible: true,
        child_hwnd: hwnd,
    };
    let table = [
        mk(1, 10, 0xA1),
        mk(2, 30, 0xA2),
        mk(3, 20, 0xA3),
        mk(4, -1, 0xA4), // 序 -1：不参与
    ];
    // 表门关 → None（raw 返 0）。
    assert_eq!(dispatch::sibling_walk(false, Some(10), &table, false), None);
    // 前向（Shift 未按，实参 0）：当前序 10 → 大于 10 的最小序 = 20（项 3）。
    let calls = dispatch::sibling_walk(true, Some(10), &table, false).unwrap();
    assert_eq!(
        calls.last(),
        Some(&SiblingWalkCall::PostMessage(0xA3)),
        "前向选中项 3"
    );
    assert!(
        !calls.contains(&SiblingWalkCall::EntryGate(4, true)),
        "序 -1 跳过"
    );
    // 倒退（Shift 按下，实参 1）：当前序 20 → 小于 20 的最大序 = 10（项 1）。
    let calls = dispatch::sibling_walk(true, Some(20), &table, true).unwrap();
    assert_eq!(calls.last(), Some(&SiblingWalkCall::PostMessage(0xA1)));
    // 前向越尾回绕到最小序（项 1，序 10）。
    let calls = dispatch::sibling_walk(true, Some(30), &table, false).unwrap();
    assert!(calls.contains(&SiblingWalkCall::WrapTarget(1, 10)));
    assert_eq!(calls.last(), Some(&SiblingWalkCall::PostMessage(0xA1)));
    // 倒退越头回绕到最大序（项 2，序 30）。
    let calls = dispatch::sibling_walk(true, Some(10), &table, true).unwrap();
    assert!(calls.contains(&SiblingWalkCall::WrapTarget(2, 30)));
    assert_eq!(calls.last(), Some(&SiblingWalkCall::PostMessage(0xA2)));
    // 禁用/不可见项不参与（门一/门二）。
    let mut disabled = mk(5, 40, 0xA5);
    disabled.enabled = false;
    let mut invisible = mk(6, 50, 0xA6);
    invisible.visible = false;
    let calls = dispatch::sibling_walk(
        true,
        Some(10),
        &[disabled, invisible, mk(7, 60, 0xA7)],
        false,
    )
    .unwrap();
    assert_eq!(calls.last(), Some(&SiblingWalkCall::PostMessage(0xA7)));
    // 焦点不在表内（None → 序 -1）：前向选全局最小序。
    let calls = dispatch::sibling_walk(true, None, &table, false).unwrap();
    assert_eq!(calls.last(), Some(&SiblingWalkCall::PostMessage(0xA1)));
    // 全表无参与项 → None。
    let none_table = [mk(8, -1, 0xA8)];
    assert_eq!(
        dispatch::sibling_walk(true, Some(0), &none_table, false),
        None
    );
    // 极值对记录。
    let calls = dispatch::sibling_walk(true, Some(20), &table, false).unwrap();
    assert!(calls.contains(&SiblingWalkCall::Extremes(10, 30)));

    let live = load();
    // 表门 `83 7f 60 00` = cmp [edi+0x60], 0；门关路 `33 c0 … c2 04 00` 返 0。
    assert_eq!(&live.rd(0x6f14_d199, 4), &[0x83, 0x7f, 0x60, 0x00]);
    assert_eq!(
        &live.rd(0x6f14_d19d, 11),
        &[0x75, 0x09, 0x33, 0xc0, 0x5f, 0x8b, 0xe5, 0x5d, 0xc2, 0x04, 0x00]
    );
    // 焦点解析首调 = FUN_6f149750（GetFocus → FUN_6f149710）。
    assert_eq!(
        live.call_target(0x6f14_d190 + 0x1F),
        input::anchor::FOCUS_RESOLVER
    );
    // 序字段 `8b 76 30` + 哨兵 `83 fe ff` 连写（= mov esi,[esi+0x30];
    // cmp esi,-1，扫描项序读）。
    let body = live.rd(0x6f14_d190, 0x100);
    assert!(
        body.windows(6)
            .any(|w| w == [0x8b, 0x76, 0x30, 0x83, 0xfe, 0xff]),
        "序读 + -1 哨兵连写"
    );
    // 双门 rel32 目标：FUN_6f14afe0 / FUN_6f14b1a0。
    assert_eq!(live.call_target(0x6f14_d216), targets::GATE_ENABLED as u32);
    assert_eq!(live.call_target(0x6f14_d229), targets::GATE_VISIBLE as u32);
    // 双门体 = IsWindowEnabled / IsWindowVisible（e94c 体：`ff 71 14` push
    // [ecx+0x14] → `ff 15` IAT → ret）。
    for (va, name) in [
        (targets::GATE_ENABLED, "IsWindowEnabled"),
        (targets::GATE_VISIBLE, "IsWindowVisible"),
    ] {
        let b = live.rd(va as u32, 12);
        assert_eq!(&b[..3], &[0xff, 0x71, 0x14], "push [ecx+0x14] @{name}");
        assert_eq!(&b[3..5], &[0xff, 0x15], "IAT 间接调用 @{name}");
    }
}

#[test]
fn tab_notify_forward_models() {
    // 主门开（this[0xb]==0）→ 槽2 命中返 1。
    let st = NotifyGateState {
        gate_2c: 0,
        gate_8: 1,
        forward_arg: 0x70,
    };
    let (calls, ret) = dispatch::notify_forward(&st, 2, 0, true, false);
    assert_eq!(calls, vec![NotifyForwardCall::Slot2(true)]);
    assert!(ret);
    // 槽2 未命中 → 次门过 → ESC 转发值透传。
    let (calls, ret) = dispatch::notify_forward(&st, 2, 0, false, true);
    assert_eq!(
        calls,
        vec![
            NotifyForwardCall::Slot2(false),
            NotifyForwardCall::EscRelay(true),
        ]
    );
    assert!(ret);
    let (_, ret) = dispatch::notify_forward(&st, 2, 0, false, false);
    assert!(!ret);
    // 次门 0：槽2 未命中即整体 0（无 ESC 调用）。
    let st0 = NotifyGateState { gate_8: 0, ..st };
    let (calls, ret) = dispatch::notify_forward(&st0, 2, 0, false, true);
    assert_eq!(calls, vec![NotifyForwardCall::Slot2(false)]);
    assert!(!ret);
    // 主门非 0 → 零调用返 0。
    let stx = NotifyGateState { gate_2c: 1, ..st };
    let (calls, ret) = dispatch::notify_forward(&stx, 2, 0, true, true);
    assert!(calls.is_empty());
    assert!(!ret);

    let live = load();
    // 通知体活档：`83 7e 2c 00` = cmp [esi+0x2c], 0（int 视图 this[0xb]）。
    assert_eq!(&live.rd(0x6f14_f1d6, 4), &[0x83, 0x7e, 0x2c, 0x00]);
}

// ---------------------------------------------------------------------------
// ⑤ 帧族槽 7/19/22/23 语义锚（体级交叉不重写）
// ---------------------------------------------------------------------------

#[test]
fn frame_semantic_slot_anchors() {
    // 四锚表：槽号 × 虚表偏移 × 语义（E-0094 事实④⑤）。
    assert_eq!(
        dispatch::FRAME_SEMANTIC_SLOTS.map(|(s, o, _)| (s, o)),
        [(7, 0x1Cusize), (19, 0x4C), (22, 0x58), (23, 0x5C)]
    );
    // 帧族主表基值：槽7 = 0x6f09d000（薄转发 FUN_6f09cfd0，E-0059）。
    assert_eq!(GLUEMGR_SLOTS[7], 0x6f09_d000);
    assert_eq!(evtchain::targets::SLOT7_BASE, 0x6f09_d000);
    // 槽19 命中测试：CControl 主表同位槽值（E-0101 活档直读）。
    assert!(evtchain::CCONTROL_EXPECTED_SLOTS.contains(&(19, 0x6f0b_eea0)));
    // 命中测试 walker 模型：首个命中项。
    assert_eq!(
        dispatch::hit_test_first_hit(&[None, Some(9), Some(8)]),
        Some(9)
    );
    assert_eq!(dispatch::hit_test_first_hit(&[None, None]), None);
    // 槽7 激活体级模型与 evtchain::activate 对合（同模型不重写）：
    // 非活动控件 → 旧失活通知 + 全局写 + 新激活通知。
    let mut g = evtchain::ActiveControlGlobal::default();
    let calls = evtchain::activate(&mut g, 0x11);
    assert_eq!(calls.len(), 2, "无旧控件时两步");
    g.current = Some(0x22);
    let calls = evtchain::activate(&mut g, 0x11);
    assert_eq!(calls.len(), 3, "有旧控件时三步（双侧通知）");
    // TAB 双链消费面：分发器路由锚（pump 已载）与列表/兄弟步对合。
    assert_eq!(pump::targets::LIST_FOCUS_STEP, 0x6f14_bca0);
    assert_eq!(input::anchor::TAB_DIRECTION, 0x6f14_bca0);
    assert_eq!(input::anchor::TAB_CYCLE, 0x6f14_d190);
    assert_eq!(
        pump::targets::SIBLING_TAB_WALK,
        input::anchor::TAB_CYCLE as usize
    );
}

// ---------------------------------------------------------------------------
// ⑥ 槽14 覆写三例：门序模型 + 活档锚
// ---------------------------------------------------------------------------

#[test]
fn slot14_override_models() {
    // 例一：装载态门。
    assert_eq!(
        dispatch::loading_override_route(1),
        LoadingOverrideRoute::Specialized
    );
    assert_eq!(
        dispatch::loading_override_route(0),
        LoadingOverrideRoute::Base
    );
    assert_eq!(
        dispatch::loading_override_route(2),
        LoadingOverrideRoute::Base
    );
    // 基体别名 = 槽14 基值（GLUEMGR_SLOTS[14]，E-0059 尾跳族①），
    // 且落在投递别名槽界内（pump E-0104）。
    assert_eq!(GLUEMGR_SLOTS[14], 0x6f09_ba20);
    assert!(pump::is_deliver_slot(14));

    // 例二：基体先行 + this[200] 门短路；尾段未登记占位。
    let (calls, ret) = dispatch::retarget_override(1, 0);
    assert_eq!(
        calls,
        vec![RetargetCall::BaseFirst, RetargetCall::BaseConsumed]
    );
    assert_eq!(ret, 1);
    let (calls, ret) = dispatch::retarget_override(0, 5);
    assert_eq!(
        calls,
        vec![RetargetCall::BaseFirst, RetargetCall::GateShortCircuit]
    );
    assert_eq!(ret, 1);
    let (calls, ret) = dispatch::retarget_override(0, 0);
    assert_eq!(
        calls,
        vec![RetargetCall::BaseFirst, RetargetCall::TailUnregistered]
    );
    assert_eq!(ret, 0);

    // 例三：矩阵变换（raw 公式逐系数）。
    let m = MaskMatrix {
        m_1cb: 1.0,
        m_1cc: 0.0,
        m_1ce: 0.0,
        m_1cf: 1.0,
        m_1d1: 10.0,
        m_1d2: 20.0,
    };
    assert_eq!(m.transform(3.0, 4.0), (13.0, 24.0));
    let m2 = MaskMatrix {
        m_1cb: 0.0,
        m_1cc: 2.0,
        m_1ce: 3.0,
        m_1cf: 0.0,
        m_1d1: 0.0,
        m_1d2: 0.0,
    };
    assert_eq!(m2.transform(5.0, 7.0), (21.0, 10.0)); // (3*7, 2*5)

    // 例三门序全走查：基体消费短路。
    let inputs = |base: i32,
                  enable: u32,
                  mask: u32,
                  second: u32,
                  obs: bool,
                  cam: i32,
                  disp: i32|
     -> dispatch::MaskOverrideInputs<'static> {
        dispatch::MaskOverrideInputs {
            base_result: base,
            mask,
            enable_bits: enable,
            second_bits: second,
            observer_present: obs,
            camera_mode: cam,
            x: 1.0,
            y: 2.0,
            matrix: &MaskMatrix {
                m_1cb: 1.0,
                m_1cc: 0.0,
                m_1ce: 0.0,
                m_1cf: 1.0,
                m_1d1: 0.0,
                m_1d2: 0.0,
            },
            dispatch_result: disp,
        }
    };
    let (calls, ret) = dispatch::mask_override_sequence(&inputs(1, 1, 1, 1, true, 0, 0));
    assert_eq!(
        calls,
        vec![MaskOverrideCall::BaseFirst, MaskOverrideCall::BaseConsumed]
    );
    assert_eq!(ret, 1);
    // 完整路：闩 + 观察者门 + 相机门 + 派发 + 派发返 1 闩清。
    let (calls, ret) = dispatch::mask_override_sequence(&inputs(0, 0xF, 0x3, 0x1, true, 0, 1));
    assert_eq!(
        calls,
        vec![
            MaskOverrideCall::BaseFirst,
            MaskOverrideCall::LatchMask(0x3),
            MaskOverrideCall::ObserverGate(true),
            MaskOverrideCall::CameraGate(true),
            MaskOverrideCall::DispatchSlot4(1.0, 2.0),
            MaskOverrideCall::LatchClear,
        ]
    );
    assert_eq!(ret, 1);
    // 掩码不命中：无闩但观察者门仍评估。
    let (calls, _) = dispatch::mask_override_sequence(&inputs(0, 0x1, 0x2, 0x2, true, 0, 1));
    assert_eq!(calls[1], MaskOverrideCall::ObserverGate(true));
    assert!(!calls.contains(&MaskOverrideCall::LatchMask(0x2)));
    // 观察者门失败：观察者缺席。
    let (calls, ret) = dispatch::mask_override_sequence(&inputs(0, 0xF, 0x1, 0x1, false, 0, 1));
    assert_eq!(
        calls,
        vec![
            MaskOverrideCall::BaseFirst,
            MaskOverrideCall::LatchMask(0x1),
            MaskOverrideCall::ObserverGate(false)
        ]
    );
    assert_eq!(ret, 0);
    // 第二门（mask & this[0x181]）失败。
    let (calls, ret) = dispatch::mask_override_sequence(&inputs(0, 0xF, 0x1, 0x2, true, 0, 1));
    assert_eq!(calls.last(), Some(&MaskOverrideCall::ObserverGate(false)));
    assert_eq!(ret, 0);
    // 相机门非 0 → 不派发。
    let (calls, ret) = dispatch::mask_override_sequence(&inputs(0, 0xF, 0x1, 0x1, true, 7, 1));
    assert_eq!(calls.last(), Some(&MaskOverrideCall::CameraGate(false)));
    assert_eq!(ret, 0);
    // 派发返非 1 → 不闩清（返回值透传）。
    let (calls, ret) = dispatch::mask_override_sequence(&inputs(0, 0xF, 0x1, 0x1, true, 0, 2));
    assert_eq!(
        calls.last(),
        Some(&MaskOverrideCall::DispatchSlot4(1.0, 2.0))
    );
    assert!(!calls.contains(&MaskOverrideCall::LatchClear));
    assert_eq!(ret, 2);
}

#[test]
fn slot14_override_live_anchors() {
    let live = load();
    // 例一（0x6f2d7b40）：`83 b9 68 01 00 00 01` = cmp [ecx+0x168], 1。
    assert_eq!(
        &live.rd(0x6f2d_7b43, 7),
        &[0x83, 0xb9, 0x68, 0x01, 0x00, 0x00, 0x01]
    );
    // 门过路 `e8 4f 60 ff ff` → rel32 目标 = FUN_6f2cdba0；随后 `b8 01` 返 1。
    assert_eq!(
        live.call_target(0x6f2d_7b4c),
        targets::OVR_LOADING_SPECIALIZED as u32
    );
    assert_eq!(&live.rd(0x6f2d_7b51, 2), &[0xb8, 0x01]);
    // 基体回退路 = 尾跳（`5d e9 <rel32>` @+0x1B → 0x6f09ba20 = 槽14 基值）。
    assert_eq!(&live.rd(0x6f2d_7b5a, 2), &[0x5d, 0xe9]);
    let jmp = live.rd(0x6f2d_7b5b, 5);
    let rel = i32::from_le_bytes(jmp[1..5].try_into().unwrap());
    assert_eq!(
        0x6f2d_7b60u32.wrapping_add(rel as u32),
        GLUEMGR_SLOTS[14],
        "尾跳目标 = 基体别名 FUN_6f09ba20"
    );
    // 例三（0x6f3a2e10）：基体先行 rel32（+0x2d）→ FUN_6f09ba20；
    // 返非 0 路 `85 c0 74 …` + `b8 01 00 00 00` 返 1。
    assert_eq!(live.call_target(0x6f3a_2e3d), GLUEMGR_SLOTS[14]);
    assert_eq!(&live.rd(0x6f3a_2e42, 2), &[0x85, 0xc0]);
    assert_eq!(&live.rd(0x6f3a_2e46, 2), &[0xb8, 0x01]);
    // 例二（0x6f367c70）：SEH 序言后首实调即基体（+0x31 → FUN_6f09ba20；
    // e94d raw：local_4c = FUN_6f09ba20(...) 在 this[200] 门之前）。
    assert_eq!(live.call_target(0x6f36_7ca1), GLUEMGR_SLOTS[14]);
    // 门序字节证据：this[200] 门（int 视图 → 字节 +0x320）在基体之后——
    // 基体调用点 +0x31 之后首个 `[reg+imm8/32]` 比较装载 0x320/8=200*4。
    // （+0x320 disp32 = `81 b9 20 03 00 00` 或等价形；以 e94d raw 门序为准，
    // 此处仅断言基体先于体内任何 0x320 位移出现。）
    let body = live.rd(0x6f36_7c70, 0x200);
    let base_off = body
        .windows(5)
        .position(|w| w[0] == 0xe8)
        .expect("基体调用点存在");
    let gate_disp = 0x320u32.to_le_bytes();
    let gate_off = body
        .windows(4)
        .position(|w| w == gate_disp)
        .unwrap_or(usize::MAX);
    assert!(
        base_off < gate_off,
        "基体先行（+{base_off:#x}）先于 this[200] 门位移（+{gate_off:#x}）"
    );
}
