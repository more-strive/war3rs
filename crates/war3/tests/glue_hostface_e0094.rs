//! E-0094 证据检查：消息宿主面余面产品化活档互证。
//!
//! 期望值取自 docs/evidence/e0094.md 事实②③⑤⑥ + 事实①槽3 基线（投递链
//! 与跳表面已归 window::pump，此处不重复），不从实现输出倒推。语料缺失/
//! 任何一处活档字节与编入常量不符 = 测试红，不做跳过。

mod common;

use common::sha256;
use std::path::Path;
use war3::glue::gluemgr::{self, GLUEMGR_SLOTS, GLUEMGR_VTABLE_VA};
use war3::glue::hostface::targets as t;
use war3::glue::hostface::{
    broadcast, hit_test_walk, named_template_lookup, slot14_overload_event,
    slot14_overload_loading, slot3_baseline_forwards, slot9_face, BroadcastCall, BroadcastFamily,
    BubbleRoute, HitTestCall, Slot14Overload, Slot9Call, TemplateLookup,
};
use war3::glue::{evtchain, overrides};
use war3::pe::PeImage;
use war3::rtti;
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

/// ① 锚互证：E-0094 余面锚与既有模块同址（overrides/gluemgr/pump/evtchain
/// 四源 + GLUEMGR_SLOTS 槽位值交叉）。
#[test]
fn anchors_cross_module_identity() {
    // 槽3 基线 == overrides（E-0064 线）== gluemgr 槽表。
    assert_eq!(t::SLOT3_BASELINE, overrides::SLOT3_BASELINE_VA);
    assert_eq!(t::SLOT3_BASELINE, GLUEMGR_SLOTS[3]);
    // 广播三族/上冒对/槽9/槽14 基体/矩形对/可见位对 == gluemgr 槽表逐槽。
    assert_eq!(t::SLOT31_BROADCAST, GLUEMGR_SLOTS[31]);
    assert_eq!(t::SLOT32_BROADCAST, GLUEMGR_SLOTS[32]);
    assert_eq!(t::SLOT33_BROADCAST, GLUEMGR_SLOTS[33]);
    assert_eq!(t::SLOT34_BUBBLE, GLUEMGR_SLOTS[34]);
    assert_eq!(t::SLOT35_BUBBLE, GLUEMGR_SLOTS[35]);
    assert_eq!(t::SLOT9_FACE, GLUEMGR_SLOTS[9]);
    assert_eq!(t::SLOT14_BASE, GLUEMGR_SLOTS[14]);
    // 上冒目标 vt 偏移 == evtchain 槽52/53 锚（E-0059 命名族同目标）。
    assert_eq!(t::SLOT52_HIDE_VT, evtchain::targets::SLOT52_HIDE_VT);
    assert_eq!(t::SLOT53_SHOW_VT, evtchain::targets::SLOT53_SHOW_VT);
    // 槽19 命中 walker == pump::HWND_RESOLVER（E-0094 ⑤/E-0087 ①同体）。
    assert_eq!(
        t::SLOT19_HIT_TEST_WALKER,
        pump::targets::HWND_RESOLVER as u32
    );
    // 接管者/焦点全局 == gluemgr 全局锚。
    assert_eq!(
        t::BROADCAST_TAKEOVER_GLOBAL,
        gluemgr::BROADCAST_TAKEOVER_GLOBAL_VA as usize
    );
    assert_eq!(
        evtchain::targets::FOCUS_HOLDER_GLOBAL,
        gluemgr::FOCUS_HOLDER_GLOBAL_VA as usize
    );
    // 投递槽界 14-24 == pump（事实①已消费面边界互证，本模块不重复建模）。
    assert_eq!(pump::targets::DELIVER_SLOT_FIRST, 14);
    assert_eq!(pump::targets::DELIVER_SLOT_LAST, 24);
    // 槽14 基体 = 尾跳族①（0x6f09ba20）。
    assert_eq!(t::SLOT14_BASE, 0x6F09_BA20);
}

/// ② Game.dll 活档直读：CGlueMgr 主 vt 槽3/9/14/31-35 值与 E-0094 体 VA
/// 逐槽对合，全部落 .text。
#[test]
fn gluemgr_live_slots_match_e0094() {
    let data = load();
    let image = PeImage::parse(&data).expect("Game.dll 解析失败");
    let vt = rtti::read_vtable(&image, GLUEMGR_VTABLE_VA).expect("CGlueMgr 主表读取失败");
    let expect: [(usize, u32); 7] = [
        (3, t::SLOT3_BASELINE),
        (9, t::SLOT9_FACE),
        (14, t::SLOT14_BASE),
        (31, t::SLOT31_BROADCAST),
        (32, t::SLOT32_BROADCAST),
        (33, t::SLOT33_BROADCAST),
        (34, t::SLOT34_BUBBLE),
    ];
    for &(slot, va) in expect.iter() {
        assert_eq!(
            vt.slot(slot),
            Some(va),
            "CGlueMgr 槽{slot} 活档值与 E-0094 登记不符"
        );
        assert!(
            rtti::is_code(&image, va),
            "槽{slot} 体 0x{va:08x} 未落 .text"
        );
    }
    assert_eq!(vt.slot(35), Some(t::SLOT35_BUBBLE));
    // 覆写三例体均落 .text（屏族覆写不在 CGlueMgr 基表）。
    for va in [
        t::SLOT14_LOADING_OVERLOAD,
        t::SLOT14_RENDER_OVERLOAD,
        t::SLOT14_EVENT_OVERLOAD,
        t::SLOT14_LAYER_NODE_PUSH,
        t::SLOT14_LOADING_TARGET,
        t::SLOT19_HIT_TEST_WALKER,
        t::NAMED_TEMPLATE_LOOKUP,
        t::BUILDER_LOAD,
        t::REF_EVAL_BODY,
        t::NEAREST_NONZERO_WALK,
        t::PASS_VALUE_HELPER,
    ] {
        assert!(rtti::is_code(&image, va), "体 0x{va:08x} 未落 .text");
    }
}

/// ③ 槽3 基线转发（事实①）：当前屏域非空 → 转发屏槽3；空 → 不转发。
#[test]
fn slot3_baseline_forward_gate() {
    assert!(slot3_baseline_forwards(true));
    assert!(!slot3_baseline_forwards(false));
}

/// ④ 广播三族（事实②）：守卫条件成立→子链注册序逐个虚调；抑制位非零→
/// 早退零效果；槽32 float 门位形。
#[test]
fn broadcast_families_guard_and_walk() {
    let children = [11u32, 12, 13];
    // 槽31：+0x30==0 放行 → 守卫记录 + 逐子虚调 vt+0x7C。
    assert_eq!(
        broadcast(BroadcastFamily::Slot31, 0, &children),
        vec![
            BroadcastCall::GuardPassed,
            BroadcastCall::ChildNotify { child: 11 },
            BroadcastCall::ChildNotify { child: 12 },
            BroadcastCall::ChildNotify { child: 13 },
        ]
    );
    // 抑制位非零 → 早退（零效果）。
    assert!(broadcast(BroadcastFamily::Slot31, 1, &children).is_empty());
    // 槽32：float ≤0.0 放行（含 0.0 与负值）；正值抑制。
    assert_eq!(
        broadcast(BroadcastFamily::Slot32, 0f32.to_bits(), &children).len(),
        4
    );
    assert_eq!(
        broadcast(BroadcastFamily::Slot32, (-1.5f32).to_bits(), &children).len(),
        4
    );
    assert!(broadcast(BroadcastFamily::Slot32, 0.5f32.to_bits(), &children).is_empty());
    // 槽33：+0x2c==0 放行；子项虚调 vt+0x84；接管者态入参承载。
    let fam = BroadcastFamily::Slot33 {
        takeover_is_this: true,
    };
    assert_eq!(fam.child_vt(), t::SLOT33_CHILD_VT);
    assert_eq!(broadcast(fam, 0, &children).len(), 4);
    assert!(broadcast(fam, 7, &children).is_empty());
    // 三族子项目标 vt 偏移互异（+0x7C/+0x80/+0x84）。
    assert_eq!(BroadcastFamily::Slot31.child_vt(), 0x7C);
    assert_eq!(BroadcastFamily::Slot32.child_vt(), 0x80);
}

/// ⑤ 上冒对（事实②尾）：槽34→父 vt+0xD4（槽53）/槽35→父 vt+0xD0（槽52），
/// 父预取 helper 各异。
#[test]
fn bubble_pair_targets() {
    assert_eq!(BubbleRoute::Slot34.target_vt(), t::SLOT53_SHOW_VT);
    assert_eq!(BubbleRoute::Slot35.target_vt(), t::SLOT52_HIDE_VT);
    assert_eq!(BubbleRoute::Slot34.parent_prep(), t::SLOT34_PARENT_PREP);
    assert_eq!(BubbleRoute::Slot35.parent_prep(), t::SLOT35_PARENT_PREP);
}

/// ⑥ 槽9 面（事实③）：守卫分解 + 矩形对 +（&4∧&8）翻转门 + 变换绘制。
#[test]
fn slot9_face_guard_flip_transform() {
    // &3 子链族 + &0x20 旗标分解。
    let calls = slot9_face(0x23);
    assert_eq!(
        calls[0],
        Slot9Call::Guard {
            child_family: true,
            flag: true,
        }
    );
    assert_eq!(calls[1], Slot9Call::RectPair);
    assert_eq!(*calls.last().unwrap(), Slot9Call::TransformDraw);
    // &4∧&8 合取成立才翻转+换全局对。
    assert!(!slot9_face(0x04).contains(&Slot9Call::FlipParamSwapGlobals));
    assert!(!slot9_face(0x08).contains(&Slot9Call::FlipParamSwapGlobals));
    assert!(slot9_face(0x0C).contains(&Slot9Call::FlipParamSwapGlobals));
    // 无守卫位：仅守卫+矩形+变换三步。
    assert_eq!(slot9_face(0).len(), 3);
}

/// ⑦ 槽19 命中 walker（事实⑤）：子表逐个 vt+0x4C 谓词虚调。
#[test]
fn hit_test_walker_probes_each_child() {
    assert_eq!(
        hit_test_walk(&[7, 8]),
        vec![
            HitTestCall::Probe { child: 7 },
            HitTestCall::Probe { child: 8 },
        ]
    );
}

/// ⑧ 具名模板装载（事实⑤）：哈希查命中→模板+宿主；未中→静态表回落。
#[test]
fn named_template_lookup_two_routes() {
    assert_eq!(
        named_template_lookup(true, 0x55, 0x66, 3),
        TemplateLookup::Hit {
            template: 0x55,
            owner: 0x66,
        }
    );
    assert_eq!(
        named_template_lookup(false, 0, 0, 9),
        TemplateLookup::Miss { static_index: 9 }
    );
}

/// ⑨ 槽14 覆写三例（事实⑥）：装载态门二分支 + 掩码位门。
#[test]
fn slot14_overload_gates() {
    // 覆写①：+0x168==1 → FUN_6f2cdba0；否则基体 FUN_6f09ba20。
    assert_eq!(
        slot14_overload_loading(1),
        Slot14Overload::LoadingGate { loading: true }
    );
    assert_eq!(
        slot14_overload_loading(0),
        Slot14Overload::LoadingGate { loading: false }
    );
    assert_eq!(t::SLOT14_LOADING_GATE_FIELD, 0x168);
    // 覆写③：param+0x14 掩码 & this[0x182] 命中位（交非零=命中）。
    assert_eq!(
        slot14_overload_event(0xF0, 0x30),
        Slot14Overload::EventFabricate { mask_hit: true }
    );
    assert_eq!(
        slot14_overload_event(0xF0, 0x0F),
        Slot14Overload::EventFabricate { mask_hit: false }
    );
    // 16B 事件结构字段锚（+0x8/+0xC/+0x14/+0x24/+0x28——与 pump::GlueEvent
    // 文档偏移同族，覆写③ float 组经 this[0x1CB..0x1D2] 变换入事件）。
    assert_eq!(t::EVENT_KEY_FIELD, 0x8);
    assert_eq!(t::EVENT_HOST_FIELD, 0xC);
    assert_eq!(t::EVENT_MASK_FIELD, 0x14);
    assert_eq!(t::EVENT_FLOAT_FIELDS, [0x24, 0x28]);
}
