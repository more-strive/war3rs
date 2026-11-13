//! 刀E 测试：槽3 运行期模型（E-0209 ③ simple 族共享面 0x6f0bd920 + 12 本类
//! 分发器 case 语义路由）。
//!
//! 断言面：
//! - 活档机械互证：0x6f0bd920 = CLayoutFrame vtable 0x6f95cb54 槽3（E-0209 ③
//!   ↔ E-0140 ② 同体）+ 施加体 55B 逐位字节锚（体序①..④ 指令形态）；
//! - `SimpleLayoutRuntime::apply_layout_rect` 体序语义（valid 先置→旧 vs param
//!   ε 位掩码失效分发→四分量存→通知门）+ FrameArena 句柄域挂接；
//! - `route_slot3` 全类路由闭合：simple 19 类→布局轨 / 组共享三组 / 引用
//!   既有档 4 / 刀12 表 8 类逐臂（证域 Arm+未证域 Unimplemented 占位）/
//!   ScriptDialog 区间闭包 [0xf0103,0xf010e]（刀12 勘正）；
//! - 键通道内层二分（0x200/0x201 未证支不实现、其余返 0）。

mod common;

use std::path::Path;

use common::sha256;
use war3::fdf::cframe::FrameArena;
use war3::fdf::layout::{LAYOUTFRAME_VTABLE, LAYOUTFRAME_VTABLE_VA};
use war3::hudframes::{
    arm_handler, quest_key_branch, route_slot3, slot3_kind, ArmShape, EvtDomain, QuestKeyRoute,
    SimpleLayoutEvent, SimpleLayoutRuntime, Slot3Kind, Slot3Route, FRAMES, SLOT3_EXTRA_NOTIFY_VA,
    SLOT3_SIMPLE_APPLY_LEN, SLOT3_SIMPLE_FAMILY,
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

fn load_image() -> PeImage<'static> {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(hex(&sha256(&data)), GAME_DLL_SHA256, "Game.dll 身份门");
    let leaked: &'static [u8] = Box::leak(data.into_boxed_slice());
    PeImage::parse(leaked).expect("PE 解析")
}

/// 活档互证：simple 族共享槽3 0x6f0bd920 = CLayoutFrame vtable 槽3
/// （E-0209 ③「布局矩形事件施加面」↔ E-0140 ②「矩形提交 setter」同体）。
#[test]
fn simple_slot3_identifies_layoutframe_slot3() {
    let image = load_image();
    let rva = image.va_to_rva(LAYOUTFRAME_VTABLE_VA).unwrap();
    let vt = image.read(rva, 36).unwrap();
    let slot3 = u32::from_le_bytes(vt[12..16].try_into().unwrap());
    assert_eq!(
        slot3, SLOT3_SIMPLE_FAMILY,
        "CLayoutFrame vtable 槽3 应=0x6f0bd920"
    );
    // 与 fdf::layout 既有九槽表对合（E-0140 ②）。
    assert_eq!(LAYOUTFRAME_VTABLE[3], SLOT3_SIMPLE_FAMILY);
    // simple 族 19 类逐一：槽3 值=vtable 槽3 同体。
    for f in FRAMES.iter().filter(|f| f.slot3 == SLOT3_SIMPLE_FAMILY) {
        assert_eq!(f.slot3, slot3, "{}: simple 族槽3 应共享 0x6f0bd920", f.name);
    }
}

/// 施加体 55B 逐位字节锚（体序①..④ 指令形态；探针实读对拍，非猜测）。
#[test]
fn simple_slot3_body_byte_anchors() {
    let image = load_image();
    let rva = image.va_to_rva(SLOT3_SIMPLE_FAMILY).unwrap();
    let body = image.read(rva, SLOT3_SIMPLE_APPLY_LEN + 1).unwrap();
    // 体序①：mov dword ptr [edi+0x54],1（+0x15 dword 下标 ×4=+0x54）。
    assert_eq!(
        &body[0x0d..0x14],
        &[0xc7, 0x47, 0x54, 0x01, 0x00, 0x00, 0x00],
        "体序① 应=c7 47 54 01 00 00 00"
    );
    // 体序②：call dword ptr [eax]（vt[0] 槽0 失效分发）。
    assert_eq!(&body[0x14..0x16], &[0xff, 0x10], "体序② 应=ff 10");
    // +0x64 通知门 cmp（0x19 dword 下标 ×4=+0x64；标志位跨 SSE 指令存活至 jz）。
    assert_eq!(&body[0x16..0x1a], &[0x83, 0x7f, 0x64, 0x00]);
    // 体序③：movdqu [edi+0x44],xmm0——四分量 16B 单写（0x11..0x14 dword 下标）。
    assert_eq!(
        &body[0x1e..0x23],
        &[0xf3, 0x0f, 0x7f, 0x47, 0x44],
        "体序③ 应=movdqu [edi+0x44]"
    );
    // 体序④：jz 短跳 + push 1 + mov ecx,edi + call rel32→FUN_6f0bc8d0。
    assert_eq!(&body[0x23..0x25], &[0x74, 0x09]);
    assert_eq!(&body[0x25..0x29], &[0x6a, 0x01, 0x8b, 0xcf]);
    assert_eq!(body[0x29], 0xe8, "体序④ 应=E8 直调");
    let rel = i32::from_le_bytes(body[0x2a..0x2e].try_into().unwrap());
    let target = (SLOT3_SIMPLE_FAMILY as i64) + 0x29 + 5 + rel as i64;
    assert_eq!(
        target as u32, SLOT3_EXTRA_NOTIFY_VA,
        "E8 目标应=FUN_6f0bc8d0"
    );
    // 体尾：mov eax,[edi+0x54]（返回 +0x54）+ ret 4 + CC 填充界。
    assert_eq!(&body[0x2e..0x31], &[0x8b, 0x47, 0x54]);
    assert_eq!(
        &body[0x34..0x37],
        &[0xc2, 0x04, 0x00],
        "ret 4（thiscall 单栈参）"
    );
    assert_eq!(body[0x37], 0xcc, "55B 体界后为 CC 填充");
}

/// 体序语义：register（19 类门+arena 存活）→ apply 全序（①valid→②失效分发
/// 〔旧 vs param ε 位掩码+FRAMENODE 关心位命中〕→③四分量存→④通知门）→
/// 返回值=1；命中子帧 pending_recompute 置位（FUN_6f0bd630(0) 无条件插环）。
#[test]
fn apply_layout_rect_follows_body_order() {
    let mut arena = FrameArena::new();
    let root = arena.frame_new(None, 0, 0, 0x6f99_2d68, 0, Some("ConsoleUI"));
    let b = arena.frame_new(
        Some(root),
        0,
        0,
        0x6f98_ef64,
        0,
        Some("UpperButtonBarFrame"),
    );
    let c = arena.frame_new(Some(root), 0, 0, 0x6f99_3e54, 0, Some("ResourceBarFrame"));
    let mut rt = SimpleLayoutRuntime::new();
    rt.register(&arena, root, "ConsoleUI", true);
    rt.register(&arena, b, "UpperButtonBarFrame", false);
    rt.register(&arena, c, "ResourceBarFrame", false);
    // FRAMENODE：B 关心位 0xf（装配初始）、C 关心位 0x10（仅 X 跨度）。
    rt.register_framenode_default(&arena, root, b);
    rt.register_framenode(&arena, root, c, 0x10);
    assert_eq!(rt.framenodes(root), &[(b, 0xf), (c, 0x10)]);

    // 首次施加 [0,0,100,200]（旧=构造零）：全分量+双跨度+零跨度|=0xf →
    // mask=0x3f；B/C 关心位均命中。
    let ret = rt.apply_layout_rect(root, [0.0, 0.0, 100.0, 200.0]);
    assert_eq!(ret, 1, "返回 +0x54（提交后恒 1）");
    assert_eq!(
        rt.log,
        vec![
            SimpleLayoutEvent::CommitValidated { frame: root.0 },
            SimpleLayoutEvent::InvalidationDispatch {
                frame: root.0,
                mask: 0x3f,
                hits: vec![b.0, c.0],
            },
            SimpleLayoutEvent::RectStored {
                frame: root.0,
                rect: [0.0, 0.0, 100.0, 200.0],
            },
            SimpleLayoutEvent::ExtraNotify { frame: root.0 },
        ],
        "体序①→②→③→④（notify_gate=true 有额外通知）"
    );
    assert!(rt.state(b).unwrap().pending_recompute, "B 插环待重算");
    assert!(rt.state(c).unwrap().pending_recompute, "C 插环待重算");
    assert_eq!(rt.rect(root), Some([0.0, 0.0, 100.0, 200.0]));

    // 第二次施加 [50,0,100,200]：仅 c0 变（0xc）+Y 跨度变（0x20）→mask=0x2c；
    // B（0xf）命中、C（0x10 仅 X 跨度）不命中；门帧无再次 ExtraNotify 之外的
    // 新形态（gate 仍 true，体序④每次施加独立触发）。
    rt.log.clear();
    rt.apply_layout_rect(root, [50.0, 0.0, 100.0, 200.0]);
    assert_eq!(
        rt.log,
        vec![
            SimpleLayoutEvent::CommitValidated { frame: root.0 },
            SimpleLayoutEvent::InvalidationDispatch {
                frame: root.0,
                mask: 0x2c,
                hits: vec![b.0],
            },
            SimpleLayoutEvent::RectStored {
                frame: root.0,
                rect: [50.0, 0.0, 100.0, 200.0],
            },
            SimpleLayoutEvent::ExtraNotify { frame: root.0 },
        ],
        "关心位过滤：C(0x10) 不命中 mask 0x2c"
    );
    assert_eq!(rt.rect(root), Some([50.0, 0.0, 100.0, 200.0]));
}

/// 通知门双路：+0x64=0 无体序④；≠0 有（E-0209 ③ `if(this[0x19])`）。
#[test]
fn notify_gate_paths() {
    let mut arena = FrameArena::new();
    let f1 = arena.frame_new(None, 0, 0, 0x6f99_2d68, 0, None);
    let f2 = arena.frame_new(None, 0, 0, 0x6f98_ef64, 0, None);
    let mut rt = SimpleLayoutRuntime::new();
    rt.register(&arena, f1, "ConsoleUI", false);
    rt.register(&arena, f2, "UpperButtonBarFrame", true);
    rt.apply_layout_rect(f1, [1.0, 2.0, 3.0, 4.0]);
    assert!(
        !rt.log
            .iter()
            .any(|e| matches!(e, SimpleLayoutEvent::ExtraNotify { .. })),
        "门=0：无 FUN_6f0bc8d0 调用"
    );
    rt.apply_layout_rect(f2, [1.0, 2.0, 3.0, 4.0]);
    assert_eq!(
        rt.log
            .iter()
            .filter(|e| matches!(e, SimpleLayoutEvent::ExtraNotify { frame } if *frame == f2.0))
            .count(),
        1,
        "门≠0：恰一次额外通知"
    );
}

/// ε 门等值二次施加：mask=0 零命中（FUN_6f0bd310 逐分量 ε 比较）；
/// 有效位仍置/矩形仍存（体序①③与②命中集独立）。
#[test]
fn epsilon_equal_second_apply_no_invalidation() {
    let mut arena = FrameArena::new();
    let root = arena.frame_new(None, 0, 0, 0x6f99_2d68, 0, None);
    let child = arena.frame_new(Some(root), 0, 0, 0x6f99_3e54, 0, None);
    let mut rt = SimpleLayoutRuntime::new();
    rt.register(&arena, root, "ConsoleUI", false);
    rt.register_framenode_default(&arena, root, child);
    rt.apply_layout_rect(root, [10.0, 20.0, 30.0, 40.0]);
    rt.log.clear();
    let ret = rt.apply_layout_rect(root, [10.0, 20.0, 30.0, 40.0]);
    assert_eq!(ret, 1);
    assert_eq!(
        rt.log,
        vec![
            SimpleLayoutEvent::CommitValidated { frame: root.0 },
            SimpleLayoutEvent::InvalidationDispatch {
                frame: root.0,
                mask: 0,
                hits: vec![],
            },
            SimpleLayoutEvent::RectStored {
                frame: root.0,
                rect: [10.0, 20.0, 30.0, 40.0],
            },
        ],
        "等值矩形：位掩码 0、零命中"
    );
}

/// 槽4 getter 有效门：施加前无效不上报（rect_report 面）、施加后上报。
#[test]
fn rect_getter_gates_on_valid() {
    let mut arena = FrameArena::new();
    let f = arena.frame_new(None, 0, 0, 0x6f99_2d68, 0, None);
    let mut rt = SimpleLayoutRuntime::new();
    rt.register(&arena, f, "ConsoleUI", false);
    assert_eq!(rt.rect(f), None, "+0x54==0：无效不上报");
    rt.apply_layout_rect(f, [0.0, 0.0, 600.0, 800.0]);
    assert_eq!(rt.rect(f), Some([0.0, 0.0, 600.0, 800.0]));
}

/// register 域门：非 simple 族类（槽3≠0x6f0bd920）拒绝登记。
#[test]
#[should_panic(expected = "槽3 非 simple 族共享面")]
fn register_rejects_non_simple_class() {
    let mut arena = FrameArena::new();
    let f = arena.frame_new(None, 0, 0, 0x6f98_ed3c, 0, None);
    let mut rt = SimpleLayoutRuntime::new();
    rt.register(&arena, f, "AllianceSlot", false);
}

/// register 域门：非 39 表类名拒绝。
#[test]
#[should_panic(expected = "不在 39 类注册表")]
fn register_rejects_unknown_class() {
    let mut arena = FrameArena::new();
    let f = arena.frame_new(None, 0, 0, 0, 0, None);
    let mut rt = SimpleLayoutRuntime::new();
    rt.register(&arena, f, "NoSuchFrame", false);
}

/// register 句柄门：arena 中不存活句柄拒绝（FrameArena::alive 既有原语）。
#[test]
#[should_panic(expected = "不存活")]
fn register_rejects_dead_handle() {
    let mut arena = FrameArena::new();
    let f = arena.frame_new(None, 0, 0, 0x6f99_2d68, 0, None);
    arena.destroy(f);
    let mut rt = SimpleLayoutRuntime::new();
    rt.register(&arena, f, "ConsoleUI", false);
}

/// simple 族 19 类全量：任意事件码均路由布局矩形施加轨（共享面非事件码
/// 分发器——输入面=四分量矩形）。
#[test]
fn simple_family_all_nineteen_route_layout() {
    let names: Vec<&str> = FRAMES
        .iter()
        .filter(|f| slot3_kind(f) == Slot3Kind::SimpleFamily)
        .map(|f| f.name)
        .collect();
    assert_eq!(names.len(), 19);
    for n in names {
        for evt in [0u32, 8, 0x1a01_2d, 0x4006_0064] {
            assert_eq!(
                route_slot3(n, evt),
                Slot3Route::SimpleFamilyLayout,
                "{n}(evt={evt:#x}) 应路由布局轨"
            );
        }
    }
}

/// 刀12 表 8 类逐臂路由闭合：证域→Arm（形状档+语义行可查）；未证域→
/// Unimplemented 占位（handler 语义行仍在表=登记完整）。
#[test]
fn own_dispatcher_arm_routing_closure() {
    use war3::hudframes::slot3_dispatch;
    let tabled = [
        "AllianceSlot",
        "ChatDialog",
        "CinematicPanel",
        "LogDialog",
        "QuestDialog",
        "ScriptDialog",
        "TimerDialog",
        "Multiboard",
    ];
    for name in tabled {
        for arm in slot3_dispatch(name).expect("刀12 表类") {
            let route = route_slot3(name, arm.evt);
            match &route {
                Slot3Route::Arm { handler, shape } => {
                    let row =
                        arm_handler(*handler).unwrap_or_else(|| panic!("{name}: handler 无语义行"));
                    assert_eq!(*shape, row.shape, "{name}: 形状档对合");
                }
                Slot3Route::Unimplemented { handler, .. } => {
                    assert!(
                        arm_handler(*handler).is_some(),
                        "{name} evt={:#x}: 未证域 handler 语义行应在表（登记完整）",
                        arm.evt
                    );
                }
                other => panic!("{name} evt={:#x}: 路由 {other:?} 非臂域", arm.evt),
            }
        }
    }
    // 未证域分类抽查（E-0209 未决③枚举域）。
    assert_eq!(
        route_slot3("QuestDialog", 0x1a00_ca),
        Slot3Route::Unimplemented {
            handler: 0x6f3a_4a40,
            domain: EvtDomain::QuestEvt,
        }
    );
    assert_eq!(
        route_slot3("QuestDialog", 0x1a00_c9),
        Slot3Route::Unimplemented {
            handler: 0x6f3a_5230,
            domain: EvtDomain::QuestEvt,
        }
    );
    assert_eq!(
        route_slot3("QuestDialog", 8),
        Slot3Route::Unimplemented {
            handler: 0x6f3a_51c0,
            domain: EvtDomain::QuestEvt, // evt8 体发射 CEvent 0x1a00cb（未证域）
        }
    );
    assert_eq!(
        route_slot3("TimerDialog", 0x1a01_2d),
        Slot3Route::Unimplemented {
            handler: 0x6f3a_c090,
            domain: EvtDomain::TimerTick,
        }
    );
    for (evt, handler) in [
        (0x1a03_87u32, 0x6f3c_10b0u32),
        (0x1a03_88, 0x6f3c_0fb0),
        (0x1a03_89, 0x6f3c_1420),
    ] {
        assert_eq!(
            route_slot3("Multiboard", evt),
            Slot3Route::Unimplemented {
                handler,
                domain: EvtDomain::MultiboardEvt,
            }
        );
    }
    // 证域抽查：键通道（0x40060064 已定案）+小值 case（形状行承载）。
    assert_eq!(
        route_slot3("QuestDialog", 0x4006_0064),
        Slot3Route::Arm {
            handler: 0x6f3a_1e50,
            shape: ArmShape::KeyCodeBranch,
        }
    );
    assert_eq!(
        route_slot3("AllianceSlot", 0),
        Slot3Route::Arm {
            handler: 0x6f39_ed80,
            shape: ArmShape::FrameVisibilityChain,
        }
    );
    assert_eq!(
        route_slot3("ChatDialog", 2),
        Slot3Route::Arm {
            handler: 0x6f3a_5160,
            shape: ArmShape::GlobalSlotVtCall,
        }
    );
    assert_eq!(
        route_slot3("LogDialog", 0),
        Slot3Route::Arm {
            handler: 0x6f3a_5190,
            shape: ArmShape::GlobalSlotVtCall,
        }
    );
}

/// ScriptDialog 区间闭包（刀12 勘正 [0xf0103,0xf010e]）：区间内 12 值全数
/// 未证域占位；区间外尾调族共享 0x6f0ac020。
#[test]
fn script_dialog_interval_closure() {
    for evt in 0xf0103u32..=0xf010e {
        assert_eq!(
            route_slot3("ScriptDialog", evt),
            Slot3Route::Unimplemented {
                handler: 0x6f39_efe0,
                domain: EvtDomain::ScriptDialogRange,
            },
            "evt={evt:#x} 应落区间臂"
        );
    }
    for evt in [0xf0102u32, 0xf010f, 0x0, 0x4006_0064] {
        assert_eq!(
            route_slot3("ScriptDialog", evt),
            Slot3Route::FamilySharedTail(Slot3Kind::DialogFamily),
            "evt={evt:#x} 区间外应尾调族共享"
        );
    }
}

/// 组共享三组+引用既有档 4+未知名。
#[test]
fn group_shared_and_archive_routing() {
    for n in [
        "AllianceDialog",
        "GameSaveSplashDialog",
        "SuspendDialog",
        "UnresponsiveDialog",
    ] {
        assert_eq!(
            route_slot3(n, 0),
            Slot3Route::GroupShared(Slot3Kind::DialogFamily)
        );
    }
    for n in ["SuspendPlayerSlot", "Leaderboard"] {
        assert_eq!(
            route_slot3(n, 0),
            Slot3Route::GroupShared(Slot3Kind::Generic)
        );
    }
    for n in ["QuestListItem", "QuestItemListItem"] {
        assert_eq!(
            route_slot3(n, 0),
            Slot3Route::GroupShared(Slot3Kind::Item73)
        );
    }
    for n in [
        "EscMenuMainPanel",
        "EscMenuOptionsPanel",
        "EscMenuSaveGamePanel",
    ] {
        assert_eq!(route_slot3(n, 0), Slot3Route::ArchiveReferenced("E-0167"));
    }
    assert_eq!(
        route_slot3("GameResultDialog", 0),
        Slot3Route::ArchiveReferenced("E-0177")
    );
    assert_eq!(route_slot3("NoSuchFrame", 0), Slot3Route::Unknown);
}

/// default 臂返值：已证（ChatDialog 返 1/CinematicPanel 返 1）入域；未证
/// （AllianceSlot/QuestDialog default）不猜（None）。
#[test]
fn own_dispatcher_default_arms() {
    assert_eq!(
        route_slot3("ChatDialog", 0x99),
        Slot3Route::NoArm {
            default_return: Some(1),
        }
    );
    assert_eq!(
        route_slot3("CinematicPanel", 5),
        Slot3Route::NoArm {
            default_return: Some(1),
        }
    );
    assert_eq!(
        route_slot3("AllianceSlot", 7),
        Slot3Route::NoArm {
            default_return: None,
        }
    );
    assert_eq!(
        route_slot3("QuestDialog", 3),
        Slot3Route::NoArm {
            default_return: None,
        }
    );
}

/// 键通道内层二分（刀17 行[12]）：0x200→ext_this 链尾不实现；0x201→复用
/// evt8 体（0x1a00cb 未证域）不实现；其余返 0。
#[test]
fn quest_key_branch_routing() {
    assert_eq!(quest_key_branch(0x200), QuestKeyRoute::ExtThisTail);
    assert_eq!(quest_key_branch(0x201), QuestKeyRoute::ReusesEvt8Body);
    for key in [0u32, 1, 0x202, 0x1a0, u32::MAX] {
        assert_eq!(quest_key_branch(key), QuestKeyRoute::NoHandler);
    }
}
