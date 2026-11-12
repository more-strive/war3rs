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
