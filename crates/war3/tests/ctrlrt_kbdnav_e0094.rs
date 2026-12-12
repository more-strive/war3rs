//! 键盘导航/焦点运行期闭环证据检查（P1 前端实装班续班·线四消费刀；不并既有套件）。
//!
//! 消费证据（全部已登记，零新 E-ID）：
//! - E-0094（`docs/evidence/e0094.md` 事实④ TAB 双链体级模型
//!   `window::dispatch`〔b6ea9cb 产品化〕+ 跳表激活路 type 集；
//!   本刀=运行期闭环消费：TAB 步进→槽67 焦点→激活链→屏槽3）；
//! - E-0117（事实④ 修饰键两段体 VK 0x11/0x10/0x12→GetKeyState&0xf000）；
//! - E-0169（事实⑤ 槽67 焦点位传播器极性 param≠0→set(1)/param=0→clear(1)
//!   + 事实③ 域A bit0=焦点位）；
//! - E-0101（事实④ 槽7 激活双侧通知）+ E-0108（事实④ 槽3 点击键族
//!   0x40060064 param∈{0x20,0x201}/0x40090069）；
//! - E-0167（事实⑥ ESC 键码域 0x200 三段接线：0x40060064 帧族键通道→
//!   FUN_6f09b490 键族分发器→vt+0x54=槽21）+ E-0121（MainMenu 槽21 四路
//!   共享动作/Options 槽21=Cancel 同体）。
//!
//! 活档字节门：Game.dll sha256 `e04d1716…` 哈希门下 is_code 锚 + 跳表字节表
//! 直读 + TAB 方向探针 sel=1（0x6f14bce4 `b9 01`）。
//!
//! **沿留不猜面**（evtrt.rs 追加段沿留①-⑤）：PostMessageA(0x28) 接收侧
//! 语义、列表步行帧联动宿主、Space keydown→slot3 上游接线、ESC 键族分发器
//! 门、MainMenu 槽21 分流宿主读数——测试只断言承载形状，不断言未证语义。

mod common;

use std::path::Path;

use common::sha256;
use war3::fdf::cframe::{DefNode, FrameId};
use war3::glue::cases;
use war3::glue::ctrlrt::{self, domain_a};
use war3::glue::evtchain;
use war3::glue::evtrt::{
    self, ActionEvent, ActivateGate, EscStatus, EventRuntime, KbdNavEvent, KbdNavInput, KeyFace,
    ListStepInput, SiblingRow, TabRoute, ESC_KEY_CODE,
};
use war3::pe::PeImage;
use war3::rtti;
use war3::window::dispatch::{ListStepCall, SiblingWalkCall};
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

/// 活档装载体（哈希门；一次性 leak 供 PeImage 借用——测试单发）。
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
    fn rd(&self, va: u32, n: usize) -> &[u8] {
        let rva = self.image.va_to_rva(va).expect("VA 映像内");
        self.image.read(rva, n).expect("段内可读")
    }
}

// ---------------------------------------------------------------------------
// 装置：MainMenu（三钮 order 0/1/2）+ Options（五钮）
// ---------------------------------------------------------------------------

fn text_btn(name: &str) -> DefNode {
    DefNode {
        fdf_kind: Some("GLUETEXTBUTTON".to_string()),
        tree_id: None,
        name: Some(name.to_string()),
        children: vec![],
    }
}

fn mm_defs() -> DefNode {
    DefNode {
        fdf_kind: None,
        tree_id: None,
        name: None,
        children: vec![
            text_btn("SinglePlayerButton"),
            text_btn("BattleNetButton"),
            text_btn("OptionsButton"),
        ],
    }
}

fn opts_defs() -> DefNode {
    DefNode {
        fdf_kind: None,
        tree_id: None,
        name: None,
        children: vec![
            text_btn("GameplayButton"),
            text_btn("VideoButton"),
            text_btn("SoundButton"),
            text_btn("OKButton"),
            text_btn("CancelButton"),
        ],
    }
}

struct Ctx {
    rt: EventRuntime,
    ids: Vec<(String, u32)>,
}

fn boot(screen: u8, defs: &DefNode) -> Ctx {
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    let frame = rt.mgr.build_screen(screen, Some(defs)).expect("屏构建");
    rt.register_screen(screen, FrameId(frame)).expect("装载");
    let ids = rt.screens[screen as usize]
        .as_ref()
        .unwrap()
        .control_set
        .iter()
        .map(|n| (n.name.clone(), n.frame.0))
        .collect();
    Ctx { rt, ids }
}

fn id_of(ctx: &Ctx, name: &str) -> u32 {
    ctx.ids
        .iter()
        .find(|(n, _)| n == name)
        .unwrap_or_else(|| panic!("控件 {name} 不在注册集"))
        .1
}

/// 焦点设置（E-0169 ⑤ 槽67 极性原语直用；先清全表再置目标——单焦点不变量，
/// 测试装置面）。
fn focus_on(rt: &mut EventRuntime, frame: u32) {
    for s in rt.screens.iter_mut().flatten() {
        for node in s.control_set.iter_mut() {
            if let Some(c) = node.control.as_mut() {
                ctrlrt::slot67_focus(c, if node.frame.0 == frame { 1 } else { 0 });
            }
        }
    }
}

fn state_of<'a>(rt: &'a EventRuntime, name: &str) -> &'a ctrlrt::DomainState {
    &rt.screens[2]
        .as_ref()
        .unwrap()
        .node(name)
        .expect("节点在册")
        .control
        .as_ref()
        .expect("Named 控件有运行体")
        .state
}

/// 兄弟序表（MM 三钮 order 0/1/2；句柄读数为装置值）。
fn nav_rows(ctx: &Ctx) -> Vec<SiblingRow> {
    [
        ("SinglePlayerButton", 0, 1001u32),
        ("BattleNetButton", 1, 1002),
        ("OptionsButton", 2, 1003),
    ]
    .iter()
    .map(|(n, o, h)| SiblingRow {
        control: id_of(ctx, n),
        order: *o,
        enabled: true,
        visible: true,
        child_hwnd: *h,
    })
    .collect()
}

fn nav_input(ctx: &Ctx) -> KbdNavInput {
    KbdNavInput {
        mgr_hwnd: 77,
        foreground_hwnd: 77,
        ctrl_down: false,
        shift_down: false,
        alt_down: false,
        table_gate_open: true,
        rows: nav_rows(ctx),
        list: None,
    }
}

// ---------------------------------------------------------------------------
// ① TAB 兄弟序前向步进 + 槽67 焦点传播（E-0094 ④/E-0169 ⑤）
// ---------------------------------------------------------------------------

#[test]
fn tab_sibling_forward_and_focus_transfer() {
    let mut ctx = boot(2, &mm_defs());
    let bn = id_of(&ctx, "BattleNetButton");
    let opts = id_of(&ctx, "OptionsButton");
    focus_on(&mut ctx.rt, bn);

    let out = ctx.rt.tab_key(2, &nav_input(&ctx));
    // 门 + 三探针（E-0117 VK 映射：0→0x11/2→0x12/1→0x10）。
    assert_eq!(out[0], KbdNavEvent::FocusGate(true));
    assert!(out.contains(&KbdNavEvent::ModifierProbe {
        which: 0,
        vk: 0x11,
        down: false
    }));
    assert!(out.contains(&KbdNavEvent::ModifierProbe {
        which: 2,
        vk: 0x12,
        down: false
    }));
    assert!(out.contains(&KbdNavEvent::ModifierProbe {
        which: 1,
        vk: 0x10,
        down: false
    }));
    assert!(out.contains(&KbdNavEvent::TabRoute(TabRoute::Sibling {
        backward: false
    })));
    // 步进序：前向选大于当前序(1)的最小序 → Target(Options, 2) + PostMessage(1003)。
    let walk = out
        .iter()
        .find_map(|e| match e {
            KbdNavEvent::SiblingWalk(c) => Some(c.clone()),
            _ => None,
        })
        .expect("兄弟遍历效果序在列");
    assert!(walk.contains(&SiblingWalkCall::Target(opts as usize, 2)));
    assert!(matches!(
        walk.last(),
        Some(SiblingWalkCall::PostMessage(1003))
    ));
    // 焦点传播序：旧 clear → 新 set（模型序；接收侧语义=沿留①只断言形状）。
    let fi = out
        .iter()
        .position(|e| matches!(e, KbdNavEvent::FocusTransfer { .. }))
        .expect("焦点传播在列");
    assert_eq!(
        out[fi],
        KbdNavEvent::FocusTransfer {
            control: bn,
            set: false
        }
    );
    assert_eq!(
        out[fi + 1],
        KbdNavEvent::FocusTransfer {
            control: opts,
            set: true
        }
    );
    // 域位终态（E-0169 ③ bit0）：BN 清、Options 置。
    assert!(!state_of(&ctx.rt, "BattleNetButton").test_a(domain_a::FOCUS));
    assert!(state_of(&ctx.rt, "OptionsButton").test_a(domain_a::FOCUS));
}

/// 环绕语义（E-0094 ④ `FUN_6f14d190` 回绕：前向→最小序，倒退→最大序）。
#[test]
fn tab_sibling_wrap_semantics() {
    let mut ctx = boot(2, &mm_defs());
    let sp = id_of(&ctx, "SinglePlayerButton");
    let opts = id_of(&ctx, "OptionsButton");
    // 末位前向 → 回绕最小序（WrapTarget）。
    focus_on(&mut ctx.rt, opts);
    let out = ctx.rt.tab_key(2, &nav_input(&ctx));
    let walk = out
        .iter()
        .find_map(|e| match e {
            KbdNavEvent::SiblingWalk(c) => Some(c.clone()),
            _ => None,
        })
        .unwrap();
    assert!(walk.contains(&SiblingWalkCall::WrapTarget(sp as usize, 0)));
    assert!(out.contains(&KbdNavEvent::FocusTransfer {
        control: sp,
        set: true
    }));
    // 首位倒退 → 回绕最大序。
    focus_on(&mut ctx.rt, sp);
    let mut nav = nav_input(&ctx);
    nav.shift_down = true;
    let out = ctx.rt.tab_key(2, &nav);
    let walk = out
        .iter()
        .find_map(|e| match e {
            KbdNavEvent::SiblingWalk(c) => Some(c.clone()),
            _ => None,
        })
        .unwrap();
    assert!(walk.contains(&SiblingWalkCall::WrapTarget(opts as usize, 2)));
    assert!(out.contains(&KbdNavEvent::ModifierProbe {
        which: 1,
        vk: 0x10,
        down: true
    }));
    assert!(out.contains(&KbdNavEvent::TabRoute(TabRoute::Sibling { backward: true })));
}

/// 参与门三重（enabled∧visible∧order!=-1；E-0094 ④ 双门+序字段）。
#[test]
fn tab_sibling_gates_skip() {
    let mut ctx = boot(2, &mm_defs());
    let sp = id_of(&ctx, "SinglePlayerButton");
    let opts = id_of(&ctx, "OptionsButton");
    // BN 禁用：前向自 SP 跳过 BN 命中 Options。
    focus_on(&mut ctx.rt, sp);
    let mut nav = nav_input(&ctx);
    nav.rows[1].enabled = false;
    let out = ctx.rt.tab_key(2, &nav);
    let walk = out
        .iter()
        .find_map(|e| match e {
            KbdNavEvent::SiblingWalk(c) => Some(c.clone()),
            _ => None,
        })
        .unwrap();
    assert!(walk.contains(&SiblingWalkCall::EntryGate(
        id_of(&ctx, "BattleNetButton") as usize,
        false
    )));
    assert!(walk.contains(&SiblingWalkCall::Target(opts as usize, 2)));
    // Options 序 -1：不参与，前向自 SP 命中 BN（场景 1 焦点已步进到 Options，重置）。
    focus_on(&mut ctx.rt, sp);
    let mut nav = nav_input(&ctx);
    nav.rows[2].order = -1;
    let out = ctx.rt.tab_key(2, &nav);
    let walk = out
        .iter()
        .find_map(|e| match e {
            KbdNavEvent::SiblingWalk(c) => Some(c.clone()),
            _ => None,
        })
        .unwrap();
    assert!(walk.contains(&SiblingWalkCall::Target(
        id_of(&ctx, "BattleNetButton") as usize,
        1
    )));
}

// ---------------------------------------------------------------------------
// ② 门与修饰键路由（E-0094 ④ 分支序 + E-0117 ④）
// ---------------------------------------------------------------------------

#[test]
fn tab_gate_closed_no_route() {
    let mut ctx = boot(2, &mm_defs());
    let mut nav = nav_input(&ctx);
    nav.foreground_hwnd = 99; // ≠ mgr_hwnd：焦点门未过
    let out = ctx.rt.tab_key(2, &nav);
    assert_eq!(
        out,
        vec![
            KbdNavEvent::FocusGate(false),
            KbdNavEvent::TabRoute(TabRoute::None),
        ],
        "门外零探针零步进（分发器落默认尾）"
    );
}

#[test]
fn tab_alt_down_no_route() {
    let mut ctx = boot(2, &mm_defs());
    let sp = id_of(&ctx, "SinglePlayerButton");
    focus_on(&mut ctx.rt, sp);
    let mut nav = nav_input(&ctx);
    nav.alt_down = true;
    let out = ctx.rt.tab_key(2, &nav);
    assert_eq!(
        out,
        vec![
            KbdNavEvent::FocusGate(true),
            KbdNavEvent::ModifierProbe {
                which: 0,
                vk: 0x11,
                down: false
            },
            KbdNavEvent::ModifierProbe {
                which: 2,
                vk: 0x12,
                down: true
            },
            KbdNavEvent::TabRoute(TabRoute::None),
        ],
        "Alt 探针命中→不路由（raw else-if 序）"
    );
}

#[test]
fn tab_no_target_when_table_closed_or_empty() {
    let mut ctx = boot(2, &mm_defs());
    let sp = id_of(&ctx, "SinglePlayerButton");
    focus_on(&mut ctx.rt, sp);
    // 表门关（FUN_6f14d190 +0x60 ==0 → 返 0）。
    let mut nav = nav_input(&ctx);
    nav.table_gate_open = false;
    let out = ctx.rt.tab_key(2, &nav);
    assert!(out.contains(&KbdNavEvent::TabRoute(TabRoute::Sibling {
        backward: false
    })));
    assert!(out.contains(&KbdNavEvent::NoTarget));
    assert!(!out.iter().any(|e| matches!(e, KbdNavEvent::SiblingWalk(_))));
    // 全表不参与（序 -1）→ 回绕目标也无 → 返 0。
    let mut nav = nav_input(&ctx);
    for r in nav.rows.iter_mut() {
        r.order = -1;
    }
    let out = ctx.rt.tab_key(2, &nav);
    assert!(out.contains(&KbdNavEvent::NoTarget));
}

// ---------------------------------------------------------------------------
// ③ Ctrl 路：列表步（E-0094 ④ FUN_6f14bca0 体级模型消费）
// ---------------------------------------------------------------------------

#[test]
fn tab_list_step_route() {
    let mut ctx = boot(2, &mm_defs());
    let mut nav = nav_input(&ctx);
    nav.ctrl_down = true;
    nav.list = Some(ListStepInput {
        items: vec![None, Some(7), None],
        current_index: 0,
        count: 3,
    });
    let out = ctx.rt.tab_key(2, &nav);
    assert_eq!(
        out[1],
        KbdNavEvent::ModifierProbe {
            which: 0,
            vk: 0x11,
            down: true
        },
        "Ctrl 探针（E-0117 VK 0x11）"
    );
    assert!(out.contains(&KbdNavEvent::TabRoute(TabRoute::List)));
    let ls = out
        .iter()
        .find_map(|e| match e {
            KbdNavEvent::ListStep(c) => Some(c.clone()),
            _ => None,
        })
        .expect("列表步效果序在列");
    assert_eq!(
        ls,
        vec![
            ListStepCall::ScanFound(7),
            ListStepCall::DirectionProbe(false),
            ListStepCall::GetIndex(0),
            ListStepCall::CountQuery(3),
            ListStepCall::WrappedIndex(1),
            ListStepCall::SetIndex(1),
            ListStepCall::Notify,
        ],
        "FUN_6f14bca0 全序（扫描/方向/取索引/计数/环绕/设索引/通知）"
    );
    // 行帧焦点联动=沿留②：无 FocusTransfer 事件。
    assert!(!out
        .iter()
        .any(|e| matches!(e, KbdNavEvent::FocusTransfer { .. })));
    // Shift 方向进列表步（bca0 方向探针 sel=1）。
    let mut nav = nav_input(&ctx);
    nav.ctrl_down = true;
    nav.shift_down = true;
    nav.list = Some(ListStepInput {
        items: vec![Some(9)],
        current_index: 0,
        count: 3,
    });
    let out = ctx.rt.tab_key(2, &nav);
    let ls = out
        .iter()
        .find_map(|e| match e {
            KbdNavEvent::ListStep(c) => Some(c.clone()),
            _ => None,
        })
        .unwrap();
    assert!(ls.contains(&ListStepCall::DirectionProbe(true)));
    assert!(
        ls.contains(&ListStepCall::WrappedIndex(2)),
        "0-1 回绕 count-1"
    );
    // Ctrl 无列表宿主读数 / 无 type-0xF 命中 → NoTarget（raw 返 0 落默认尾）。
    let mut nav = nav_input(&ctx);
    nav.ctrl_down = true;
    let out = ctx.rt.tab_key(2, &nav);
    assert!(out.contains(&KbdNavEvent::NoTarget));
    let mut nav = nav_input(&ctx);
    nav.ctrl_down = true;
    nav.list = Some(ListStepInput {
        items: vec![None],
        current_index: 0,
        count: 1,
    });
    let out = ctx.rt.tab_key(2, &nav);
    assert!(out.contains(&KbdNavEvent::NoTarget));
}

// ---------------------------------------------------------------------------
// ④ Enter/Space 激活闭环（E-0101 ④ + E-0108 ④ + 既有 fire→槽3 链）
// ---------------------------------------------------------------------------

#[test]
fn enter_activation_full_chain() {
    let mut ctx = boot(2, &mm_defs());
    let sp = id_of(&ctx, "SinglePlayerButton");
    focus_on(&mut ctx.rt, sp);
    let gate = ActivateGate {
        flags: 0,
        obj_type: 10, // 激活路 type（E-0094 ④ {6,10,0x10,0x14}）
    };
    let out = ctx.rt.return_key(2, &gate);
    // 槽7 激活双侧通知（E-0101 ④）。
    assert!(ctx.rt.log.contains(&ActionEvent::Activated(
        evtchain::ActivationCall::GlobalSwitch { control: sp }
    )));
    assert_eq!(ctx.rt.active.current, Some(sp));
    // 键面：激活族键 0x40090069（E-0108 ④）。
    let act = out
        .iter()
        .find_map(|e| match e {
            KbdNavEvent::Activated {
                control,
                key,
                param,
                face,
            } => Some((*control, *key, *param, face.clone())),
            _ => None,
        })
        .expect("激活链效果在列");
    assert_eq!(act.0, sp);
    assert_eq!(act.1, ctrlrt::targets::CLICK_KEY_ACTIVATE);
    assert_eq!(act.2, 0);
    // press→release→click 面（既有三原语组合）。
    assert!(act.3.contains(&ctrlrt::CtrlEvent::Pressed));
    assert!(act.3.contains(&ctrlrt::CtrlEvent::Released));
    assert!(act.3.contains(&ctrlrt::CtrlEvent::ClickSound {
        va: war3::glue::controls::behavior::CLICK_SOUND
    }));
    assert!(act.3.iter().any(
        |e| matches!(e, ctrlrt::CtrlEvent::DomainASet { mask, .. } if *mask == domain_a::PRESSED)
    ));
    assert!(act
        .3
        .iter()
        .any(|e| matches!(e, ctrlrt::CtrlEvent::DomainAClear { mask, .. }
            if *mask == domain_a::PRESSED | domain_a::HOLDING)));
    // fire→屏槽3（载荷=事件 0 → case 0 延迟写 4）。
    assert!(out.contains(&KbdNavEvent::Dispatched { screen: 2, case: 0 }));
    assert!(ctx.rt.log.contains(&ActionEvent::DelayedWrite {
        screen: 2,
        value: 4
    }));
    assert!(ctx
        .rt
        .log
        .iter()
        .any(|e| matches!(e, ActionEvent::Fired(evtchain::FireCall::Gate(true)))));
    // 域位终态：PRESSED 清（release）、ACTIVE 置（按下获焦）、FOCUS 保持。
    let st = state_of(&ctx.rt, "SinglePlayerButton");
    assert!(!st.test_a(domain_a::PRESSED));
    assert!(st.test_a(domain_a::ACTIVE));
    assert!(st.test_a(domain_a::FOCUS));
}

#[test]
fn enter_activation_gates_block() {
    let mut ctx = boot(2, &mm_defs());
    let sp = id_of(&ctx, "SinglePlayerButton");
    // flags 0x40（RETURN 不激活位）→ 拦。
    focus_on(&mut ctx.rt, sp);
    let out = ctx.rt.return_key(
        2,
        &ActivateGate {
            flags: 0x40,
            obj_type: 10,
        },
    );
    assert!(matches!(
        out.first(),
        Some(KbdNavEvent::ActivateBlocked { reason, .. }) if reason.contains("0x40")
    ));
    assert!(!out
        .iter()
        .any(|e| matches!(e, KbdNavEvent::Dispatched { .. })));
    // type 非激活路（如 type 4=字符宿主）→ 拦。
    let out = ctx.rt.return_key(
        2,
        &ActivateGate {
            flags: 0,
            obj_type: 4,
        },
    );
    assert!(matches!(
        out.first(),
        Some(KbdNavEvent::ActivateBlocked { reason, .. }) if reason.contains("type")
    ));
    // 无聚焦控件 → 零效果（分发器解析不中同形）。
    let mut fresh = boot(2, &mm_defs());
    let out = fresh.rt.return_key(
        2,
        &ActivateGate {
            flags: 0,
            obj_type: 10,
        },
    );
    assert!(out.is_empty());
}

#[test]
fn space_activation_click_face() {
    let mut ctx = boot(2, &mm_defs());
    let opts = id_of(&ctx, "OptionsButton");
    focus_on(&mut ctx.rt, opts);
    let out = ctx.rt.space_key(
        2,
        &ActivateGate {
            flags: 0,
            obj_type: 6, // 激活路 type
        },
    );
    // 键面：0x40060064 param 0x20（E-0108 ④ 槽3 分发面）。
    let act = out
        .iter()
        .find_map(|e| match e {
            KbdNavEvent::Activated {
                control,
                key,
                param,
                face,
            } => Some((*control, *key, *param, face.clone())),
            _ => None,
        })
        .unwrap();
    assert_eq!(act.0, opts);
    assert_eq!(act.1, ctrlrt::targets::CLICK_KEY_SELF);
    assert_eq!(act.2, ctrlrt::SPACE_PAYLOAD);
    assert!(act.3.contains(&ctrlrt::CtrlEvent::ClickSound {
        va: war3::glue::controls::behavior::CLICK_SOUND
    }));
    // fire→槽3 case 4（OptionsButton 事件 4 → 延迟写 3）。
    assert!(out.contains(&KbdNavEvent::Dispatched { screen: 2, case: 4 }));
    assert!(ctx.rt.log.contains(&ActionEvent::DelayedWrite {
        screen: 2,
        value: 3
    }));
}

// ---------------------------------------------------------------------------
// ⑤ ESC 槽21 路由（E-0167 ⑥ + E-0121 ③；不经槽4→槽3 观察者链）
// ---------------------------------------------------------------------------

#[test]
fn esc_options_same_body_as_cancel() {
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    let opt = rt.mgr.build_screen(3, Some(&opts_defs())).unwrap();
    rt.register_screen(3, FrameId(opt)).unwrap();
    rt.ok_values.insert(0x1a, 0); // 控件态 ≠ 存储值 → Cancel 重读应用
    let out = rt.escape_key(3, ESC_KEY_CODE, None);
    assert!(
        out.contains(&KbdNavEvent::EscRouted {
            screen: 3,
            handler_va: cases::SLOT21_OPTIONS_MENU,
            status: EscStatus::Executed
        }),
        "Options 槽21=Cancel 同体执行面（E-0121 B 尾）"
    );
    assert!(rt.log.contains(&ActionEvent::AudioCall {
        va: cases::FN_CLICK_SOUND,
        arg: 0
    }));
    assert!(rt.log.contains(&ActionEvent::RollbackRead {
        id: 0x1a,
        stored: 1,
        reapplied: true
    }));
    assert!(rt.log.contains(&ActionEvent::UiRefreshed));
    // 0x200 门：非 ESC 键码零效果。
    assert!(rt.escape_key(3, 0x201, None).is_empty());
    assert!(rt.escape_key(3, 0x309, None).is_empty());
}

#[test]
fn esc_main_menu_routes() {
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    let mm = rt.mgr.build_screen(2, Some(&mm_defs())).unwrap();
    rt.register_screen(2, FrameId(mm)).unwrap();
    // Exit 路（栈空尾值 0）=case 0xc 同函数（E-0121 ③）→ 退场形状执行面。
    let out = rt.escape_key(2, ESC_KEY_CODE, Some(cases::MainMenuSlot21Route::Exit));
    assert!(out.contains(&KbdNavEvent::EscRouted {
        screen: 2,
        handler_va: 0x6f05_7820,
        status: EscStatus::Executed
    }));
    assert!(rt.log.contains(&ActionEvent::ExitRequested {
        va: evtrt::targets::EXIT_CHAIN
    }));
    // RealmCancel 路=case 0x13 同函数（执行面未在已证集 → 登记）。
    let out = rt.escape_key(
        2,
        ESC_KEY_CODE,
        Some(cases::MainMenuSlot21Route::RealmCancel),
    );
    assert!(out.contains(&KbdNavEvent::EscRouted {
        screen: 2,
        handler_va: 0x6f2d_abd0,
        status: EscStatus::RoutedNotExecuted
    }));
    assert!(rt.log.iter().any(
        |e| matches!(e, ActionEvent::Recorded { handler_va, .. } if *handler_va == 0x6f2d_abd0)
    ));
    // 分流输入未给（宿主态沿留⑤）→ 槽21 体登记。
    let out = rt.escape_key(2, ESC_KEY_CODE, None);
    assert!(out.contains(&KbdNavEvent::EscRouted {
        screen: 2,
        handler_va: cases::SLOT21_MAIN_MENU,
        status: EscStatus::HostInputPending
    }));
    // 无槽21 语义表的屏 → 结构化 NoSemantics + Title 基线锚（E-0126 勘误定案）。
    let out = rt.escape_key(0, ESC_KEY_CODE, None);
    assert!(out.contains(&KbdNavEvent::EscRouted {
        screen: 0,
        handler_va: cases::TITLE_SLOT21_BASELINE,
        status: EscStatus::NoSemantics
    }));
    // 摘要未列 N 的屏（Skirmish/Campaign/GameChatroom）→ NoSemantics 零效果。
    for s in [5u8, 7, 11, 15] {
        let out = rt.escape_key(s, ESC_KEY_CODE, None);
        assert_eq!(
            out,
            vec![KbdNavEvent::EscRouted {
                screen: s,
                handler_va: 0,
                status: EscStatus::NoSemantics
            }],
            "屏 {s} 无槽21 ESC 语义在册（E-0064③ N 表域外）"
        );
        assert!(
            !rt.log
                .iter()
                .any(|e| matches!(e, ActionEvent::AudioCall { .. })),
            "NoSemantics 屏零点击音零副作用"
        );
    }
}

// ---------------------------------------------------------------------------
// ⑤b ESC 槽21 N 表直切族+SS 哨兵路+Options/SP 返回路（2026-11-15 导航路由
//    闭合刀：E-0064③ CANCEL_TARGETS/E-0126⑨ SLOT21_SCORE_SCREEN/E-0121 raw
//    Cancel 尾/E-0122②⑤+E-0063 CALLERS SP 行——全部已登记证据消费）
// ---------------------------------------------------------------------------

fn sp_defs() -> DefNode {
    DefNode {
        fdf_kind: None,
        tree_id: None,
        name: None,
        children: vec![
            text_btn("CampaignButton"),
            text_btn("LoadSavedButton"),
            text_btn("ViewReplayButton"),
            text_btn("SkirmishButton"),
            text_btn("CustomCampaignButton"),
            text_btn("CancelButton"),
        ],
    }
}

/// mgr 侧 ExtEvent 投影（SS 哨兵路断言用）。
fn ext_events(m: &war3::glue::screenmgr::GlueMgr) -> Vec<&war3::glue::screenmgr::ExtEvent> {
    use war3::glue::screenmgr::{ExtEvent, ScreenEvent};
    m.log
        .iter()
        .filter_map(|e| match e {
            ScreenEvent::Ext(x) => Some(x),
            _ => None,
        })
        .collect::<Vec<&ExtEvent>>()
}

/// N 表直切族（E-0064③ `overrides::CANCEL_TARGETS`：SP→2/LMJoin→2/
/// LMCreate→8/LMLoad→8/VR→4/LS→4/CC→4）：点击音+FUN_6f2e4xx0(N) 切屏。
#[test]
fn esc_slot21_n_table_direct_switch() {
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    let mm = rt.mgr.build_screen(2, Some(&mm_defs())).unwrap();
    let sp = rt.mgr.build_screen(4, Some(&sp_defs())).unwrap();
    let vr = rt.mgr.build_screen(13, Some(&opts_defs())).unwrap();
    rt.register_screen(2, FrameId(mm)).unwrap();
    rt.register_screen(4, FrameId(sp)).unwrap();
    rt.register_screen(13, FrameId(vr)).unwrap();
    rt.mgr.set_screen(4, 0).unwrap();
    // SP ESC → N=2 MainMenu：点击音+直切+旧屏卸载位。
    let out = rt.escape_key(4, ESC_KEY_CODE, None);
    assert!(out.contains(&KbdNavEvent::EscRouted {
        screen: 4,
        handler_va: 0,
        status: EscStatus::Executed
    }));
    assert!(rt.log.contains(&ActionEvent::AudioCall {
        va: cases::FN_CLICK_SOUND,
        arg: 0
    }));
    assert_eq!(rt.mgr.current, Some(2), "SP 槽21 N=2 → MainMenu（E-0064③）");
    assert!(rt.mgr.screen(4).unwrap().unloaded, "旧屏 slot54 卸载位");
    // VR ESC → N=4 SP（与 case1 直切族同目标，E-0126③）。
    rt.mgr.set_screen(13, 0).unwrap();
    let out = rt.escape_key(13, ESC_KEY_CODE, None);
    assert!(out.contains(&KbdNavEvent::EscRouted {
        screen: 13,
        handler_va: 0,
        status: EscStatus::Executed
    }));
    assert_eq!(rt.mgr.current, Some(4), "VR 槽21 N=4 → SinglePlayerMenu");
    // 目标屏未构建 → 结构化 TargetNotBuilt（不切屏不伪装）。
    let mut fresh = EventRuntime::new();
    fresh.mgr.set_ready();
    fresh.mgr.build_screen(4, Some(&sp_defs())).unwrap();
    fresh.mgr.set_screen(4, 0).unwrap();
    let out = fresh.escape_key(4, ESC_KEY_CODE, None);
    assert_eq!(
        out,
        vec![KbdNavEvent::EscRouted {
            screen: 4,
            handler_va: 0,
            status: EscStatus::TargetNotBuilt(2)
        }],
        "MainMenu 未构建 → TargetNotBuilt(2) 结构化（支持域/装配面门）"
    );
    // E-0273 事实③证序（2026-11-18 收口）：SetScreen 旧屏卸载先行于工厂链
    // ——失败面=mgr+0x180=0x11 哨兵态（旧屏已卸，TargetNotBuilt 结构化不变）。
    assert_eq!(
        fresh.mgr.current, None,
        "工厂失败=无屏哨兵 0x11（旧屏已卸——原版序）"
    );
    assert!(fresh.mgr.screen(4).unwrap().unloaded, "失败序旧屏卸载先行");
    // LMLoad(10)=未扩屏：本屏不可构建，槽21 N=8 直切目标同样未建——
    // 路由面仍结构化透传（E-0008 门语义）。
    let out = fresh.escape_key(10, ESC_KEY_CODE, None);
    assert!(out.contains(&KbdNavEvent::EscRouted {
        screen: 10,
        handler_va: 0,
        status: EscStatus::TargetNotBuilt(8)
    }));
}

/// SS 槽21（E-0126⑨）：ESC=点击音+FUN_6f2c6d60=case0xd 同体——退场哨兵路
/// （0x11 写不切屏：SetScreen 目标=GlobalMemory 形静态不定值，E-0063）。
#[test]
fn esc_score_screen_sentinel_route() {
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    rt.mgr.build_screen(12, Some(&opts_defs())).unwrap();
    rt.mgr.set_screen(12, 0).unwrap();
    let out = rt.escape_key(12, ESC_KEY_CODE, None);
    assert!(out.contains(&KbdNavEvent::EscRouted {
        screen: 12,
        handler_va: cases::SLOT21_SCORE_SCREEN,
        status: EscStatus::Executed
    }));
    assert!(rt.log.contains(&ActionEvent::AudioCall {
        va: cases::FN_CLICK_SOUND,
        arg: 0
    }));
    assert_eq!(rt.mgr.global_request, Some(cases::GAME_MODE_SENTINEL_IDLE));
    assert!(
        ext_events(&rt.mgr).iter().any(|e| matches!(
            e,
            war3::glue::screenmgr::ExtEvent::ExitSentinelWritten { screen: 12, .. }
        )),
        "case0xd 同体执行：0x11 哨兵写（不切屏）"
    );
    assert_eq!(rt.mgr.current, Some(12), "哨兵路不切屏（目标静态不定值）");
    // 重入门：全局已是 0x11 → guard 阻断。
    let out = rt.escape_key(12, ESC_KEY_CODE, None);
    assert!(out.contains(&KbdNavEvent::EscRouted {
        screen: 12,
        handler_va: cases::SLOT21_SCORE_SCREEN,
        status: EscStatus::Executed
    }));
    assert!(
        ext_events(&rt.mgr).iter().any(|e| matches!(
            e,
            war3::glue::screenmgr::ExtEvent::ExitSentinelGuardBlocked { screen: 12 }
        )),
        "第二击 guard 阻断（DAT_6fb69028==0x11）"
    );
}

/// Options Cancel 返回路尾段（E-0121 raw e114b `FUN_6f295c20` 尾收口）：
/// 档案行界内分支 → FUN_6f29b6b0(2)（音频+清 SUSPEND+延迟 +0x180=2）——
/// Cancel 与 OK 同目标；case0x16 消费统一切回。界外分支不写延迟。
#[test]
fn options_cancel_returns_via_delayed_tail() {
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    let mm = rt.mgr.build_screen(2, Some(&mm_defs())).unwrap();
    let opt = rt.mgr.build_screen(3, Some(&opts_defs())).unwrap();
    rt.register_screen(2, FrameId(mm)).unwrap();
    rt.register_screen(3, FrameId(opt)).unwrap();
    rt.mgr.set_screen(3, 0).unwrap();
    rt.mgr.set_suspend();
    rt.ok_values.insert(0x1a, 0);
    rt.click_control(3, "CancelButton");
    // 回滚面（既有）+ 尾段三件（本刀）。
    assert!(rt.log.contains(&ActionEvent::UiRefreshed));
    assert!(rt.log.contains(&ActionEvent::AudioCall {
        va: evtrt::targets::OPTIONS_OK_AUDIO,
        arg: 2
    }));
    assert!(!rt.mgr.suspend, "尾段清 SUSPEND（FUN_6f29b6b0(2) 内）");
    assert!(rt.log.contains(&ActionEvent::DelayedWrite {
        screen: 3,
        value: 2
    }));
    assert_eq!(
        rt.mgr
            .screen(3)
            .unwrap()
            .delayed_value(war3::glue::screenmgr::targets::DELAYED_FIELD_OPTIONS),
        Some(2),
        "+0x180=2 字段写入"
    );
    // case0x16 消费 → SetScreen(2)。
    rt.dispatch_case(3, 0x16, 0);
    assert_eq!(rt.mgr.current, Some(2), "Cancel→case0x16→MainMenu 切回");
    assert!(rt.mgr.suspend, "case0x16 SUSPEND|=1");
    // 界外分支（宿主读数 false）：不写延迟、停留本屏。
    let mut out2 = EventRuntime::new();
    out2.mgr.set_ready();
    let opt2 = out2.mgr.build_screen(3, Some(&opts_defs())).unwrap();
    out2.register_screen(3, FrameId(opt2)).unwrap();
    out2.mgr.set_screen(3, 0).unwrap();
    out2.options_profile_row_in_range = false;
    out2.options_cancel();
    assert!(!out2.log.contains(&ActionEvent::DelayedWrite {
        screen: 3,
        value: 2
    }));
    assert_eq!(
        out2.mgr.current,
        Some(3),
        "界外分支 Cancel 停留本屏（raw 如实）"
    );
}

/// SP 模式字段+case0x1a 返回路（E-0122②⑤+E-0063 CALLERS host 0x6f2d2a80
/// 行 ObjectField{esi,0x2c0}）：键盘激活→模式字段写→case0x1a 离场旗标+
/// SetScreen([0x2c0])——模式 id 即屏枚举（E-0122 未决①机械闭合）。
#[test]
fn sp_mode_field_and_case_1a_return() {
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    let mm = rt.mgr.build_screen(2, Some(&mm_defs())).unwrap();
    let sp = rt.mgr.build_screen(4, Some(&sp_defs())).unwrap();
    let camp = rt.mgr.build_screen(7, Some(&sp_defs())).unwrap();
    rt.register_screen(2, FrameId(mm)).unwrap();
    rt.register_screen(4, FrameId(sp)).unwrap();
    rt.register_screen(7, FrameId(camp)).unwrap();
    rt.mgr.set_screen(4, 0).unwrap();
    // Enter 激活 CampaignButton（case 0）→ ModeSelected{7}+模式字段写。
    let camp_btn = rt.screens[4]
        .as_ref()
        .unwrap()
        .node("CampaignButton")
        .unwrap()
        .frame
        .0;
    focus_on(&mut rt, camp_btn);
    let out = rt.return_key(
        4,
        &ActivateGate {
            flags: 0,
            obj_type: 10,
        },
    );
    assert!(out.contains(&KbdNavEvent::Dispatched { screen: 4, case: 0 }));
    assert!(rt.log.contains(&ActionEvent::ModeSelected { id: 7 }));
    assert!(rt.log.contains(&ActionEvent::DelayedWrite {
        screen: 4,
        value: 7
    }));
    assert_eq!(
        rt.mgr
            .screen(4)
            .unwrap()
            .delayed_value(cases::MODE_ID_FIELD),
        Some(7),
        "this+0x2c0=7（FUN_6f2e4580 体级定案）"
    );
    // case0x1a 消费：离场旗标|=1+SetScreen([esi+0x2c0])→CampaignMenu(7)。
    rt.dispatch_case(4, cases::SP_EXIT_CASE, 0);
    assert_eq!(rt.mgr.current, Some(7), "模式 id 7=屏枚举 7 CampaignMenu");
    assert_eq!(rt.mgr.leave_flag & 1, 1, "_DAT_6fb662e8|=1（E-0122⑤）");
    assert!(rt.mgr.suspend, "位0 同步 suspend");
    assert!(rt.log.contains(&ActionEvent::ScreenSwitched {
        from: Some(4),
        to: 7
    }));
    // Cancel（case 6，携点击音+id 2）→ case0x1a → MainMenu。
    rt.mgr.set_screen(4, 0).unwrap();
    rt.dispatch_case(4, 0x06, 0);
    assert!(rt.log.contains(&ActionEvent::AudioCall {
        va: evtrt::targets::CLICK_SOUND,
        arg: 0
    }));
    assert_eq!(
        rt.mgr
            .screen(4)
            .unwrap()
            .delayed_value(cases::MODE_ID_FIELD),
        Some(2)
    );
    rt.dispatch_case(4, cases::SP_EXIT_CASE, 0);
    assert_eq!(rt.mgr.current, Some(2), "Cancel id 2 → MainMenu 返回路");
    // 模式字段未写 → 结构化 FieldUnset（构造初值未证不猜）。
    let mut fresh = EventRuntime::new();
    fresh.mgr.set_ready();
    fresh.mgr.build_screen(4, Some(&sp_defs())).unwrap();
    fresh.mgr.set_screen(4, 0).unwrap();
    assert_eq!(
        fresh.mgr.consume_delayed_single_player(),
        Err(war3::glue::screenmgr::BuildError::FieldUnset {
            screen: 4,
            field: cases::MODE_ID_FIELD
        })
    );
    fresh.dispatch_case(4, cases::SP_EXIT_CASE, 0);
    assert_eq!(fresh.mgr.current, Some(4), "未写字段不切屏");
    assert!(fresh.log.iter().any(
        |e| matches!(e, ActionEvent::Recorded { screen: 4, case, note, .. }
            if *case == cases::SP_EXIT_CASE && note.contains("未写"))
    ));
}

/// E-0122 未决①机械闭合钉死：模式 id 值 ⊆ SUPPORTED_SCREENS 且逐值命中
/// builders frame_def（SetScreen ECX=屏枚举约定，E-0063）。
#[test]
fn sp_mode_ids_stay_in_supported_domain() {
    use war3::glue::builders;
    use war3::glue::screenmgr::SUPPORTED_SCREENS;
    let expect = [
        (2u32, "MainMenuFrame"),
        (5, "Skirmish"),
        (6, "CustomCampaignMenu"),
        (7, "CampaignMenu"),
        (0xd, "ViewReplayScreen"),
        (0xe, "LoadSavedGameScreen"),
    ];
    for (id, frame) in expect {
        assert!(
            cases::MODE_IDS.iter().any(|&(_, v, _)| v == id),
            "模式 id {id:#x} 在 MODE_IDS"
        );
        assert!(
            SUPPORTED_SCREENS.contains(&(id as u8)),
            "模式 id {id:#x} 落支持域（导航路由可达）"
        );
        assert_eq!(
            builders::builder(id as usize).unwrap().frame_def,
            frame,
            "模式 id {id:#x} → 屏枚举 frame_def（E-0122 未决①机械闭合）"
        );
    }
    assert_eq!(cases::SP_EXIT_CASE, 0x1a);
}

/// 键面归类只收已证键（E-0102 口径：不在库的键不造）。
#[test]
fn key_face_classification() {
    assert_eq!(evtrt::key_face(0x09), KeyFace::Tab);
    assert_eq!(evtrt::key_face(0x0d), KeyFace::Return);
    assert_eq!(evtrt::key_face(evtrt::VK_SPACE), KeyFace::Space);
    assert_eq!(evtrt::key_face(0x1b), KeyFace::Escape);
    assert_eq!(evtrt::key_face(0x28), KeyFace::Unrouted);
    assert_eq!(evtrt::key_face(0x21), KeyFace::Unrouted);
    assert_eq!(ESC_KEY_CODE, 0x200, "ESC 键码域（E-0167 ⑥）");
    // 槽21 vt 偏移锚（E-0167 ⑥「vt+0x54=slot21」= 21×4）。
    assert_eq!(21usize * 4, 0x54);
}

// ---------------------------------------------------------------------------
// ⑥ 活档锚（Game.dll 哈希门：is_code + 跳表字节 + 方向探针 sel=1）
// ---------------------------------------------------------------------------

#[test]
fn live_binary_anchors() {
    let live = load();
    // 消费链锚体全部在 .text（E-0094 ④/E-0117 ④/E-0169 ⑤/E-0167 ⑥/E-0121）。
    for va in [
        0x6f14_d8b0, // 修饰键三态探针 FUN_6f14d8b0（E-0117 ④）
        0x6f14_bca0, // 列表内焦点步（E-0094 ④）
        0x6f14_d190, // 兄弟序遍历（E-0094 ④）
        0x6f14_b050, // TAB 焦点门（E-0072 ③）
        0x6f14_d670, // 三态 hwnd 取值器（E-0146 ④）
        0x6f0a_95f0, // 槽67 焦点位传播器基体（E-0169 ⑤）
        0x6f0b_ec20, // press（FUN_6f0bec20）
        0x6f0b_edf0, // release（FUN_6f0bedf0）
        0x6f0b_e2d0, // 域A set（槽67 param≠0 路）
        0x6f0b_f2f0, // 域A clear（槽67 param=0 路）
        0x6f09_b490, // 键族分发器（E-0162/E-0167 ⑥②）
        0x6f2d_78a0, // MainMenu 槽21（E-0121 ③）
        0x6f29_7900, // Options 槽21（=Cancel 同体）
        0x6f29_5c20, // Cancel 体（cases::OPTIONS_CANCEL_HANDLER）
        0x6f33_b500, // 点击音（E-0129 环1）
        0x6f3a_1d30, // ESC 分流体（对局 Esc 族；E-0167 ⑥）
    ] {
        assert!(rtti::is_code(&live.image, va), "锚 {va:#x} 非 .text");
    }
    // GetKeyState IAT thunk=数据（E-0117 ④ 两段体第二段导入面）。
    assert!(!rtti::is_code(&live.image, 0x6f94_e8b0));
    // RETURN 激活跳表索引字节表活档直读 == pump 在册常量。
    let bytes = live.rd(pump::targets::JUMPTABLE_INDEX_TABLE as u32, 15);
    assert_eq!(bytes, pump::targets::JUMPTABLE_INDEX_BYTES);
    // TAB 方向探针实参 sel=1（Shift；dispatch.rs 勘精锚 0x6f14bce4 `b9 01`）。
    assert_eq!(live.rd(0x6f14_bce4, 5), &[0xb9, 0x01, 0x00, 0x00, 0x00]);
    // 修饰键 VK 映射常量（E-0117 ④：0→0x11/1→0x10/2→0x12，掩码 0xf000）。
    assert_eq!(pump::modifier_vk(0), pump::targets::MODIFIER_VK_CONTROL);
    assert_eq!(pump::modifier_vk(1), pump::targets::MODIFIER_VK_SHIFT);
    assert_eq!(pump::modifier_vk(2), pump::targets::MODIFIER_VK_MENU);
    assert_eq!(pump::targets::KEYSTATE_MASK, 0xf000);
    // 激活路 type 集（跳表字节 0 位 + 6；E-0094 ④）。
    for t in [6u32, 10, 0x10, 0x14] {
        assert!(pump::is_activate_type(t), "type {t} 应为激活路");
    }
    for t in [4u32, 0xf, 0x12] {
        assert!(!pump::is_activate_type(t), "type {t} 应落默认尾");
    }
    // 焦点门语义（E-0072 ③/E-0146 ④：this+4 == 前台窗读数）。
    assert!(war3::window::input::focus_gate_matches(77, 77));
    assert!(!war3::window::input::focus_gate_matches(77, 99));
}
