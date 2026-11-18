//! E-0213 镜头与对局状态静态契约产品化测试（P2 写码刀3）。
//!
//! 断言面（docs/evidence/e0213.md 三面）：
//! - 注册块零桥自证：全 .text 扫 `call 0x6f7e3710`（E-0172/E-0211 同构注册器）
//!   站点，`b9 <fn32>` 前缀形态命中 CAMERA_NATIVES 16 项；
//! - 事件键/发送门/暂停命令对/状态域锚（imm32 站/vtable 指针/getter disp32）；
//! - 常量自洽（域序排列/FOV 位形/命令码形态）与判别族真值表。

mod common;

use std::path::Path;

use common::sha256;
use war3::camstate::{
    camera_field_is_angle, result, send_gate_blocks, state_tag_alive, CAMERA_FIELD_COUNT,
    CAMERA_FIELD_RESET_ORDER, CAMERA_NATIVES, CAMERA_SETUP_APPLY_ORDER, CMD_PAUSE, CMD_UNPAUSE,
    EVT_PAN_TICK, EVT_PAN_TICK_IMM_SITE, FN_NATIVE_REGISTER, PAUSE_STATE_PAUSE, PAUSE_STATE_RESUME,
    PLAYER_STRIDE, STATE_TAG_NONE, STATE_TAG_POOL,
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

fn load_image() -> (Vec<u8>, PeImage<'static>) {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(hex(&sha256(&data)), GAME_DLL_SHA256, "Game.dll 身份门");
    // PeImage 借用 data；用泄漏换 'static（测试进程一次性）。
    let leaked: &'static [u8] = Box::leak(data.into_boxed_slice());
    let image = PeImage::parse(leaked).expect("PE 解析");
    (leaked.to_vec(), image)
}

/// .text 的（rva, bytes）。
fn text_section<'a>(image: &'a PeImage<'_>) -> (u32, &'a [u8]) {
    let sec = image.section(".text").expect(".text 节");
    // PeImage::read 以 RVA 取（raw 区=映射区，语义等价直读宿主切片）。
    let rva = sec.virtual_address;
    let len = sec.raw_size as usize;
    (rva, image.read(rva, len).expect(".text 读"))
}

/// 注册器站点扫描：`b9 <fn32> e8 <rel32→0x6f7e3710>`（mov ecx,fn; call reg）。
/// 返回 fn VA → 站点 VA 表（E-0211：全库 ~2446 站；本测试只消费 Camera 16 项）。
fn scan_register_sites(image: &PeImage<'_>) -> std::collections::HashMap<u32, Vec<u32>> {
    let (rva, text) = text_section(image);
    let base = image.image_base() + rva;
    let mut out: std::collections::HashMap<u32, Vec<u32>> = std::collections::HashMap::new();
    let mut call_sites = 0usize;
    for i in 0..text.len().saturating_sub(10) {
        if text[i] != 0xe8 {
            continue;
        }
        let rel = i32::from_le_bytes(text[i + 1..i + 5].try_into().unwrap());
        let site_va = base + i as u32;
        let target = (site_va as i64 + 5 + rel as i64) as u32;
        if target != FN_NATIVE_REGISTER {
            continue;
        }
        call_sites += 1;
        // 形态：… b9 <fn32> e8（前 5B）。
        if i >= 5 && text[i - 5] == 0xb9 {
            let fn_va = u32::from_le_bytes(text[i - 4..i].try_into().unwrap());
            out.entry(fn_va).or_default().push(site_va - 5);
        }
    }
    assert!(
        call_sites > 2000,
        "注册器全库站点应 ≈2446（E-0211），实测 {call_sites}"
    );
    out
}

/// 面①：16 名 Camera native 注册块零桥自证（fn 注册站命中+名串对读）。
#[test]
fn camera_natives_registered() {
    let (_, image) = load_image();
    let sites = scan_register_sites(&image);
    for (name, fn_va) in CAMERA_NATIVES {
        let hits = sites
            .get(&fn_va)
            .unwrap_or_else(|| panic!("native {name} fn {fn_va:#x} 无注册站"));
        assert!(!hits.is_empty(), "{name} 注册站缺失");
        // 注册站前 10B 内应有 `ba <name_va32>`（mov edx,name）；站点形态
        // `push sig/mov edx,name/mov ecx,fn`——name 串内容经 .rdata 对读。
        let found = hits.iter().any(|&site| {
            let rva = image.va_to_rva(site).unwrap();
            // 窗覆盖 b9 前后（band 形态两族：`68 sig/ba name/b9 fn/e8` 与
            // 后四名 `b9 fn/ba name/e8` 邻域——e0213 零桥探针双形态）。
            let lo = rva.saturating_sub(16);
            let len = (rva - lo) as usize + 15;
            let win = image.read(lo, len).unwrap_or(&[]);
            for j in 0..win.len().saturating_sub(5) {
                if win[j] == 0xba {
                    let name_va = u32::from_le_bytes(win[j + 1..j + 5].try_into().unwrap());
                    if let Some(name_rva) = image.va_to_rva(name_va) {
                        if let Some(s) = image.cstr(name_rva, 64) {
                            if s == name {
                                return true;
                            }
                        }
                    }
                }
            }
            false
        });
        assert!(found, "{name} 注册块 `ba <名串>` 邻域未对上");
    }
}

/// 面③：平移 tick 事件键 0x8026a 唯一 imm32 站（0x6f26de6f）。
#[test]
fn pan_tick_event_site_unique() {
    let (_, image) = load_image();
    let (rva, text) = text_section(&image);
    let base = image.image_base() + rva;
    let mut sites = Vec::new();
    for i in 0..text.len().saturating_sub(4) {
        if text[i] == 0x68
            && u32::from_le_bytes(text[i + 1..i + 5].try_into().unwrap()) == EVT_PAN_TICK
        {
            sites.push(base + i as u32);
        }
    }
    // imm32 可由 68 push/3d cmp/ba·b9 imm 等承载——e0213 零桥清单定「唯一站」。
    // 站值=指令起始（0x68 字节位）；登记值 0x6f26de6f 为 imm32 操作数位（+1）。
    assert_eq!(
        sites,
        vec![EVT_PAN_TICK_IMM_SITE - 1],
        "0x8026a imm32 站点应唯一（0x68 push 形态）"
    );
}

/// 面二：暂停命令对锚——Pause vtable[-1]→COL 指针（0x6f975464→0x6fa7dff8）
/// + Unpause 定位器非零 + getter disp32（FUN_6f34da20=[ecx+0x254]）。
#[test]
fn pause_vtable_and_mgr_getter_anchors() {
    let (_, image) = load_image();
    let read_u32 = |va: u32| image.read_u32(image.va_to_rva(va).unwrap()).unwrap();
    assert_eq!(
        read_u32(0x6f97_5464),
        0x6fa7dff8,
        "Pause vtable[-1] 应指向 COL1（e0213 面二原文值）"
    );
    assert_ne!(read_u32(0x6f98_6d3c), 0, "Unpause vtable[-1] 定位器应在档");
    // 管理器 getter：函数头 64B 内含 disp32 0x0000_0254（[ecx+0x254] 形态）。
    let rva = image.va_to_rva(0x6f34_da20).unwrap();
    let head = image.read(rva, 64).unwrap();
    assert!(
        head.windows(4).any(|w| w == 0x0000_0254u32.to_le_bytes()),
        "FUN_6f34da20 头 64B 内应含 disp32 0x254（[CGameUI+0x254] 单字段 getter）"
    );
}

/// 常量自洽：域序/角度域/命令码/FOV 位形/魔数。
#[test]
fn constants_coherence() {
    let mut sorted = CAMERA_FIELD_RESET_ORDER.to_vec();
    sorted.sort_unstable();
    assert_eq!(
        sorted,
        (0..CAMERA_FIELD_COUNT).collect::<Vec<u32>>(),
        "复位集=0..9 排列"
    );
    let mut apply = CAMERA_SETUP_APPLY_ORDER.to_vec();
    apply.sort_unstable();
    apply.dedup();
    assert_eq!(apply.len(), CAMERA_SETUP_APPLY_ORDER.len(), "应用序无重复");
    assert!(CAMERA_SETUP_APPLY_ORDER
        .iter()
        .all(|f| *f < CAMERA_FIELD_COUNT));
    assert!(camera_field_is_angle(2) && camera_field_is_angle(4) && camera_field_is_angle(5));
    assert!(!camera_field_is_angle(0) && !camera_field_is_angle(1));
    // 角度域勘正（P2 摄像机刀 2026-11-16）：{2,3,4,5,9} 全集——原 [2,4,5]
    // 为 float-case 字面量部分读；域 9 timed 无 wrap、域 6/7/8 plain。
    assert!(camera_field_is_angle(3) && camera_field_is_angle(9));
    assert!(
        !camera_field_is_angle(6) && !camera_field_is_angle(7) && !camera_field_is_angle(8),
        "域 6/7/8=plain（「域 7 同形」系 7.00649e-45=float(int 5) 误读）"
    );
    // 命令码=0xa0000|子码 形态（E-0210 对象+8 dword 域同构）。
    assert_eq!(CMD_PAUSE, 0x0a_0000 | 1);
    assert_eq!(CMD_UNPAUSE, 0x0a_0000 | 2);
    assert_eq!((PAUSE_STATE_PAUSE, PAUSE_STATE_RESUME), (1, 2));
    // FOV 位形。
    assert_eq!(f32::from_bits(0x459c_4000), 5000.0);
    // 状态魔数：判据=dword 数值比较（FUN_6f30e910）；字符串装饰沿档原文标注，
    // NONE/POOL 值与字符串的字节对应（POOL·LE 同构、NONE 两读皆不合）存疑
    // 不猜——仅断言互异。
    assert_ne!(STATE_TAG_NONE, STATE_TAG_POOL);
    // 玩家表 stride。
    assert_eq!(PLAYER_STRIDE, 0x304);
}

/// 判别族真值表（各消费体判别式定案；枚举业务名未证沿留）。
#[test]
fn result_truth_table() {
    // FUN_6f30e950：>3 game-over。
    assert!(!result::is_game_over(3));
    assert!(result::is_game_over(4));
    // FUN_6f30f1b0：2<v 拒发（3 起禁发命令）。
    assert!(!result::blocks_send(2));
    assert!(result::blocks_send(3));
    assert!(!send_gate_blocks(2));
    assert!(send_gate_blocks(3));
    // 3 = 「已终局但非 game-over」中间态：拒发 ∧ 非 game-over。
    assert!(result::blocks_send(3) && !result::is_game_over(3));
    // FUN_6f30d910：5∥6 退场。
    assert!(!result::is_leave(4));
    assert!(result::is_leave(5) && result::is_leave(6));
    assert!(!result::is_leave(7));
    // FUN_6f30e890：<3 早局。
    assert!(result::is_early(0) && result::is_early(2));
    assert!(!result::is_early(3));
    // FUN_6f30e8e0：!=0 已分胜负。
    assert!(!result::is_decided(0));
    assert!(result::is_decided(1));
    // 状态 tag：NONE/POOL 非活，其余活（FUN_6f30e910）。
    assert!(!state_tag_alive(STATE_TAG_NONE));
    assert!(!state_tag_alive(STATE_TAG_POOL));
    assert!(state_tag_alive(0x47414c46)); // 任意第三 tag
}

// ===== 刀19（2026-11-13）：暂停-恢复编排契约模型层 =====

use war3::camstate::{
    pause_family_hosts, pause_flag_flip, pause_flags, send_gate_proceeds, toggle_branch, WriteBase,
    AUDIO_PREF_ARG_PAUSE, AUDIO_PREF_ARG_RESUME, HUB, MEDIA_RESUME_FAMILY, MEDIA_STOP_FAMILY,
    PAUSE_HOSTS, RESUME_HOSTS, SESSION_LEAVE_HOSTS, TOGGLE,
};

/// 体内 E8 rel32 直调目标集（[va, va+span) 窗）。
fn body_calls(image: &PeImage<'_>, va: u32, span: u32) -> Vec<u32> {
    let rva = image.va_to_rva(va).expect("宿主 VA 应在映射内");
    let bytes = image.read(rva, span as usize).expect("体窗读");
    let mut out = Vec::new();
    for i in 0..bytes.len().saturating_sub(5) {
        if bytes[i] != 0xe8 {
            continue;
        }
        let rel = i32::from_le_bytes(bytes[i + 1..i + 5].try_into().unwrap());
        out.push((va as i64 + i as i64 + 5 + rel as i64) as u32);
    }
    out
}

/// 体窗内 u32 LE 存在性（disp32/imm32 形态锚；disp8 编码域不适用）。
fn body_contains_u32(image: &PeImage<'_>, va: u32, span: u32, needle: u32) -> bool {
    let rva = image.va_to_rva(va).expect("宿主 VA 应在映射内");
    let bytes = image.read(rva, span as usize).expect("体窗读");
    bytes.windows(4).any(|w| w == needle.to_le_bytes())
}

/// 编排站直调全集机械核对：每站体内 E8 目标 ⊇ 伪码直调全集（含发送核）。
#[test]
fn pause_hosts_calls_mechanical_agreement() {
    let (_, image) = load_image();
    let mut names = Vec::new();
    for h in pause_family_hosts() {
        assert!(!names.contains(&h.name), "宿主名重复：{}", h.name);
        names.push(h.name);
        let got = body_calls(&image, h.va, h.body_bytes);
        for c in h.calls {
            assert!(
                got.contains(c),
                "{} ({:#x}) 伪码直调 {:#x} 未命中体内 E8 目标集",
                h.name,
                h.va,
                c
            );
        }
        if h.send_core != 0 {
            assert!(
                got.contains(&h.send_core),
                "{} 发送核 {:#x} 未命中",
                h.name,
                h.send_core
            );
        }
    }
    // 站数=暂停四+会话带二+恢复四+中枢+切换钮=12。
    assert_eq!(names.len(), 12);
    // 双核与刀3 vtable 域常量同源。
    for h in PAUSE_HOSTS.iter().chain(SESSION_LEAVE_HOSTS.iter()) {
        assert_eq!(
            h.send_core,
            war3::camstate::pause_vtables::FN_SEND_PAUSE,
            "暂停站发送核应=FUN_6f27df60"
        );
    }
    for h in RESUME_HOSTS.iter() {
        assert_eq!(
            h.send_core,
            war3::camstate::pause_vtables::FN_SEND_UNPAUSE,
            "恢复站发送核应=FUN_6f3496b0"
        );
    }
    assert_eq!(HUB.send_core, 0, "中枢双支无单核");
    assert_eq!(TOGGLE.send_core, 0, "切换钮双支无单核");
}

/// 常量写站 disp32/特 imm 在体窗内存在（disp≥0x80 走 disp32 编码；disp8 域不查）。
#[test]
fn pause_hosts_write_disp_and_special_imms() {
    let (_, image) = load_image();
    let cases: &[(u32, u32, u32, &str)] = &[
        // (va, span, needle u32, 说明)
        (
            PAUSE_HOSTS[0].va,
            PAUSE_HOSTS[0].body_bytes,
            0x25c,
            "EscPauseA CGameUI+0x25c 写",
        ),
        (
            PAUSE_HOSTS[1].va,
            PAUSE_HOSTS[1].body_bytes,
            0x25c,
            "EscPauseB CGameUI+0x25c 写",
        ),
        (
            PAUSE_HOSTS[1].va,
            PAUSE_HOSTS[1].body_bytes,
            0x3bc,
            "EscPauseB +0x3bc 门读",
        ),
        (
            PAUSE_HOSTS[2].va,
            PAUSE_HOSTS[2].body_bytes,
            0x25c,
            "EscPauseC CGameUI+0x25c 写",
        ),
        (
            PAUSE_HOSTS[2].va,
            PAUSE_HOSTS[2].body_bytes,
            0xb4,
            "EscPauseC 帧建宿主域 +0xb4",
        ),
        (
            PAUSE_HOSTS[2].va,
            PAUSE_HOSTS[2].body_bytes,
            0x3c4,
            "EscPauseC DAT_6fbe4238+0x3c4 写",
        ),
        (
            PAUSE_HOSTS[2].va,
            PAUSE_HOSTS[2].body_bytes,
            pause_flags::ESC_PANEL_BIND_KEY,
            "EscPauseC 绑定键 imm",
        ),
        (
            PAUSE_HOSTS[3].va,
            PAUSE_HOSTS[3].body_bytes,
            0x25c,
            "EscPauseD CGameUI+0x25c 写",
        ),
        (
            SESSION_LEAVE_HOSTS[0].va,
            SESSION_LEAVE_HOSTS[0].body_bytes,
            0x268,
            "SessLeavePauseA 逐玩家 +0x268",
        ),
        (
            SESSION_LEAVE_HOSTS[0].va,
            SESSION_LEAVE_HOSTS[0].body_bytes,
            0x270,
            "SessLeavePauseA +0x270 写 2",
        ),
        (HUB.va, HUB.body_bytes, 0x254, "HUB +0x254 门读"),
        (HUB.va, HUB.body_bytes, 0x25c, "HUB 恢复支 +0x25c 双零门"),
        (HUB.va, HUB.body_bytes, 0x260, "HUB +0x260 双零门"),
        (HUB.va, HUB.body_bytes, 0x1c0, "HUB minimap +0x1c0 写 0"),
        (HUB.va, HUB.body_bytes, 0x1c4, "HUB minimap +0x1c4 写 1"),
        (
            RESUME_HOSTS[1].va,
            RESUME_HOSTS[1].body_bytes,
            0x1c4,
            "ResumeB +0x1c4 写 1",
        ),
        (
            RESUME_HOSTS[1].va,
            RESUME_HOSTS[1].body_bytes,
            0x1ac,
            "ResumeB 显隐分支 +0x1ac 读",
        ),
        (
            TOGGLE.va,
            TOGGLE.body_bytes,
            pause_flags::TOGGLE_STATE as u32,
            "切换钮 +0x170 翻转域",
        ),
        (
            TOGGLE.va,
            TOGGLE.body_bytes,
            pause_flags::TOGGLE_FRAME_PTR as u32,
            "切换钮 +0x190 帧指针",
        ),
        (
            TOGGLE.va,
            TOGGLE.body_bytes,
            pause_flags::TOGGLE_DISABLE_VT as u32,
            "切换钮 vt+0x10c 禁用槽",
        ),
    ];
    for (va, span, needle, label) in cases {
        assert!(
            body_contains_u32(&image, *va, *span, *needle),
            "{label}（{va:#x} 窗 {span}）内 {needle:#x} 未命中"
        );
    }
}

/// 切换钮支选择真值表（+0x170==0→暂停核；非 0→恢复核）+ 虚调形状。
#[test]
fn pause_toggle_truth_table() {
    assert_eq!(
        toggle_branch(0),
        war3::camstate::pause_vtables::FN_SEND_PAUSE
    );
    assert_eq!(
        toggle_branch(1),
        war3::camstate::pause_vtables::FN_SEND_UNPAUSE
    );
    assert_eq!(
        toggle_branch(0xffff),
        war3::camstate::pause_vtables::FN_SEND_UNPAUSE
    );
    assert_eq!(
        TOGGLE.vcalls,
        &[(
            pause_flags::TOGGLE_FRAME_PTR,
            pause_flags::TOGGLE_DISABLE_VT
        )],
        "尾禁用虚调 [[this+0x190]]+0x10c"
    );
}

/// 引擎旗标翻转形真值表（FUN_6f30eb20：`+0x22bc = (+0x22bc==0)`）。
#[test]
fn pause_flag_flip_truth_table() {
    assert_eq!(pause_flag_flip(0), 1);
    assert_eq!(pause_flag_flip(1), 0);
    assert_eq!(pause_flag_flip(2), 0);
    assert_eq!(pause_flag_flip(0xffff_ffff), 0);
}

/// 媒体停/恢复族级对称 + 偏好应用实参对（档文对称定性=族级，逐名一对一未证）。
#[test]
fn pause_media_mirror_families() {
    // 族互斥非空。
    assert_eq!(MEDIA_STOP_FAMILY.len(), 2);
    assert_eq!(MEDIA_RESUME_FAMILY.len(), 2);
    for s in MEDIA_STOP_FAMILY {
        assert!(!MEDIA_RESUME_FAMILY.contains(&s));
    }
    // 停族 ⊆ 暂停四站直调并集；恢复族 ⊆ 恢复四站直调并集。
    let mut pause_calls: Vec<u32> = Vec::new();
    for h in PAUSE_HOSTS.iter() {
        pause_calls.extend_from_slice(h.calls);
    }
    let mut resume_calls: Vec<u32> = Vec::new();
    for h in RESUME_HOSTS.iter() {
        resume_calls.extend_from_slice(h.calls);
    }
    for s in MEDIA_STOP_FAMILY {
        assert!(pause_calls.contains(&s), "媒体停 {s:#x} 不在暂停站直调并集");
    }
    for r in MEDIA_RESUME_FAMILY {
        assert!(
            resume_calls.contains(&r),
            "媒体恢复 {r:#x} 不在恢复站直调并集"
        );
    }
    // 391920 偏好应用两侧在档（EscPauseB 实参 1 / ResumeB 实参 0——实参在 shape 注记）。
    assert!(PAUSE_HOSTS[1].calls.contains(&0x6f39_1920));
    assert!(RESUME_HOSTS[1].calls.contains(&0x6f39_1920));
    assert_eq!(AUDIO_PREF_ARG_PAUSE, 1);
    assert_eq!(AUDIO_PREF_ARG_RESUME, 0);
    // 面板小旗写镜像：EscPauseB 写 1 ↔ ResumeB 清 0。
    let b_write = PAUSE_HOSTS[1]
        .writes
        .iter()
        .find(|(b, off, _)| *b == WriteBase::This && *off == pause_flags::PANEL_FLAG);
    let r_write = RESUME_HOSTS[1]
        .writes
        .iter()
        .find(|(b, off, _)| *b == WriteBase::This && *off == pause_flags::PANEL_FLAG);
    assert_eq!(b_write.map(|(_, _, v)| *v), Some(1));
    assert_eq!(r_write.map(|(_, _, v)| *v), Some(0));
}

/// 中枢模型自洽：ctor 对+双发送核+三门函数全在直调集；写站= minimap 双旗。
#[test]
fn hub_model_callees() {
    let core = [
        0x6f27_ed20,
        0x6f30_11a0,
        war3::camstate::pause_vtables::FN_SEND_PAUSE,
        war3::camstate::pause_vtables::FN_SEND_UNPAUSE,
        0x6f30_e910,
        0x6f30_e9a0,
        0x6f30_e3c0,
    ];
    for c in core {
        assert!(HUB.calls.contains(&c), "中枢伪码直调 {c:#x} 未登记");
    }
    assert_eq!(
        HUB.writes,
        &[
            (WriteBase::RetObj, pause_flags::CGAMEUI_MINIMAP_PAUSE, 0),
            (WriteBase::RetObj, pause_flags::CGAMEUI_MINIMAP_RESUME, 1),
        ]
    );
}

/// 发送门 raw 门形真值表（三条件全真才进追加路径）+ 预算窗同源。
#[test]
fn send_gate_raw_shape_truth_table() {
    assert!(send_gate_proceeds(true, 3, true));
    assert!(send_gate_proceeds(true, 4, true));
    assert!(!send_gate_proceeds(false, 9, true), "非本人槽即拒");
    assert!(!send_gate_proceeds(true, 2, true), "2<x 放行向：x≤2 不进");
    assert!(!send_gate_proceeds(true, 0, true));
    assert!(!send_gate_proceeds(true, 3, false), "查询量零不进");
    // 预算窗与刀3 同源（raw：0x3ff 溢出处理 / 0x400 内落写）。
    assert_eq!(war3::camstate::SEND_BUDGET_BYTES, 0x3ff);
}

// ===== 管理器目标点缓存（FUN_6f666d50，E-0254 事实D 消费·w27 刀4 C4） =====

use war3::camstate::{ManagerDomainRead, ManagerTargetCache};

/// 域读面 mock（计数器核验调用面）。
#[derive(Default)]
struct MockDomain {
    base: [f32; 2],
    w: f32,
    requery_xy: [f32; 2],
    requery_z: f32,
    requery_flag_out: u32,
    playable: bool,
    block_seed: u32,
    calls: Vec<&'static str>,
}

impl ManagerDomainRead for MockDomain {
    fn base_point(&mut self, out: &mut [f32; 2]) {
        out.copy_from_slice(&self.base);
        self.calls.push("base");
    }
    fn width(&mut self, out: &mut f32) {
        *out = self.w;
        self.calls.push("width");
    }
    fn requery_target(&mut self, xy: &mut [f32; 2], flag: &mut u32) -> f32 {
        xy.copy_from_slice(&self.requery_xy);
        *flag = self.requery_flag_out;
        self.calls.push("requery");
        self.requery_z
    }
    fn playable(&mut self, _x: f32, _y: f32) -> bool {
        self.calls.push("playable");
        self.playable
    }
    fn state_block(&mut self, block: &mut [u32; 9], _x: f32) {
        for (i, b) in block.iter_mut().enumerate() {
            *b = self.block_seed + i as u32;
        }
        self.calls.push("state");
    }
}

/// 门序直译：双静支（零重查零状态块+缓存写回基点）。
#[test]
fn manager_cache_quiet_path() {
    let mut d = MockDomain {
        base: [100.0, 200.0],
        requery_xy: [100.0, 200.0],
        w: 512.0,
        ..Default::default()
    };
    // 预热缓存到同值（首刷必然疑变——缓存零初值；重查回同点）。
    let mut cache = ManagerTargetCache::new();
    let _ = cache.refresh(&mut d, false);
    d.calls.clear();
    let out = cache.refresh(&mut d, false);
    assert_eq!(out, [100.0, 200.0, 0.0], "z=缓存值（未重查）");
    assert_eq!(d.calls, ["base", "width"], "双静=只读基点+w");
    assert_eq!(cache.target(), [100.0, 200.0, 0.0, 512.0], "回写缓存");
}

/// 疑变支：重查+旗+可玩域+状态块+z=重查返值。
#[test]
fn manager_cache_suspect_path() {
    let mut d = MockDomain {
        base: [100.0, 200.0],
        w: 512.0,
        requery_xy: [104.0, 201.0],
        requery_z: 42.5,
        requery_flag_out: 1,
        playable: true,
        block_seed: 7,
        ..Default::default()
    };
    let mut cache = ManagerTargetCache::new();
    let out = cache.refresh(&mut d, false);
    // 首刷=疑变（缓存零初值 vs 基点）。
    assert_eq!(out, [104.0, 201.0, 42.5], "xy=重查值 z=重查返值");
    assert_eq!(d.calls, ["base", "width", "requery", "playable", "state"]);
    assert_eq!(
        cache.flags(),
        ManagerTargetCache::FLAG_REQUERY | ManagerTargetCache::FLAG_PLAYABLE
    );
    assert_eq!(cache.target(), [104.0, 201.0, 42.5, 512.0]);
    assert_eq!(cache.state_block()[0], 7);
    assert_eq!(cache.state_block()[8], 15);
}

/// force-only 支：重查+旗但 w 未变→跳状态块。
#[test]
fn manager_cache_force_only_skips_state_block() {
    let mut d = MockDomain {
        base: [100.0, 200.0],
        w: 512.0,
        requery_xy: [100.0, 200.0],
        requery_z: 9.0,
        requery_flag_out: 0,
        ..Default::default()
    };
    let mut cache = ManagerTargetCache::new();
    let _ = cache.refresh(&mut d, false); // 预热
    d.calls.clear();
    d.requery_z = 33.0;
    let out = cache.refresh(&mut d, true); // force、基点未变、w 未变
    assert_eq!(out, [100.0, 200.0, 33.0], "z=重查返值");
    assert_eq!(
        d.calls,
        ["base", "width", "requery", "playable"],
        "跳状态块"
    );
    assert_eq!(
        cache.flags() & ManagerTargetCache::FLAG_REQUERY,
        0,
        "重查旗=出参"
    );
    assert_eq!(cache.target(), [100.0, 200.0, 33.0, 512.0]);
}

/// 阈值边界：疑变门 0.01（含）、w 门 0.001（含）。
#[test]
fn manager_cache_threshold_boundaries() {
    let mut d = MockDomain {
        base: [100.0, 200.0],
        requery_xy: [100.0, 200.0],
        w: 512.0,
        ..Default::default()
    };
    let mut cache = ManagerTargetCache::new();
    let _ = cache.refresh(&mut d, false);
    // 基点移 0.0099（<0.01）：静。
    d.base = [100.0099, 200.0];
    d.calls.clear();
    let _ = cache.refresh(&mut d, false);
    assert!(!d.calls.contains(&"requery"), "0.0099<0.01 静");
    // 基点移 0.02（f32 精确值 0.02>0.01；边界位级值不可表示——域语义测
    // 门距不测位）。
    d.base = [100.02, 200.0];
    d.calls.clear();
    let _ = cache.refresh(&mut d, false);
    assert!(d.calls.contains(&"requery"), "0.01<=|Δ| 疑变");
    // w 移 0.0009（<0.001）：静；0.001（含）：状态块（无重查）。
    d.base = [100.005, 200.0]; // 缓存已跟上（Δ<0.01 静）
    let _ = cache.refresh(&mut d, false);
    d.w = 512.0005;
    d.calls.clear();
    let _ = cache.refresh(&mut d, false);
    assert!(!d.calls.contains(&"state"), "0.0005<0.001 静");
    d.w = 512.002;
    d.calls.clear();
    let _ = cache.refresh(&mut d, false);
    assert!(d.calls.contains(&"state"), "0.002>|Δw 门| 状态块");
    assert!(!d.calls.contains(&"requery"), "w 变不触发重查");
}
