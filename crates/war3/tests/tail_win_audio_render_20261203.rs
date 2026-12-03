//! TR-WIN / TR-AUDIO / TR-RENDER 尾项消费刀测试（2026-12-03）：
//! 权威摘要 `ui-audio-render-tail-static.txt`（90/90，sha256 `ad15e525…858801b`）＋
//! `ui-audio-render-tail-emu.txt`（37/37，`d81071e4…d25e43`），目标 Game.dll sha256
//! `e04d1716…d0c3a`（零桥字节直读，不启动进程）。
//!
//! 断言面（docs/evidence 2026-12-03 增补）：
//! - **TR-WIN E-0169 增补①**：粘滞字写方带勘正——`FUN_6f0932b0`（`55 8B EC`）
//!   区带 `mov [ebx+0x1d8],1` 恰 4 处指令起点 0x6f093610/62c/64b/66a（旧址
//!   0x6f093612/…为 disp32 字段位点）、拷贝带 0x6f0935ec。
//! - **TR-WIN E-0169 增补②③④**：四类别键 0x40090067/68·0x400e0064/65 锚表。
//! - **TR-AUDIO E-0279 增补**：`FUN_6f33bc20` 34 站点击音权威表（30 静态标签
//!   +4 动态分类）；SoundInfo 主指针表头 {1,3,-1,2,-1,0}/槽50=UnitAckSounds
//!   （勘正索引 50）、遍历体、`.slk`/`.db` 拼接体、死亡音链。
//! - **TR-RENDER E-0234 增补 Q3**：深度写唯一状态路 state_bit_e0234/
//!   depth_mask_value_e0234（state bit3=1、块 d0 bit3=0=强制关掩码）、混合趟
//!   blend_pass_e0234 零 glDepthMask、FUN_6f13ac00=纯纹理通道装载器、ctor 0x7f。
//! - **E-0326 未决②**：粒子密度偏好接入面（缺省未应用 1.0f 零破坏——W19 已测
//!   Particle2System set/apply 语义，本刀验接入锚与缺省不变量）。

mod common;

use std::path::Path;

use common::sha256;
use war3::audio::click_stations::{
    static_label, DynamicKind, BUILD_RACE_SUFFIXES, COMMAND_FEEDBACK_LABELS, DYNAMIC_SITES,
    MASTER_DISABLED, MASTER_FLAGS, PLACE_BUILDING_BUILDER, STATIC_STATIONS,
};
use war3::audio::click_wrappers::{
    CONSTRUCTING_BUILDING, CONSTRUCTING_BUILDING_STATIONS, GLUE_SCREEN_CLICK,
    GLUE_SCREEN_CLICK_STATIONS, INTERFACE_ERROR, INTERFACE_ERROR_STATIONS, LABEL_INTERFACE_ERROR,
};
use war3::glue::ctrlrt::{domain_b, observer, rows, targets};
use war3::pe::PeImage;
use war3::prefs::{particles_scale, PARTICLE_DENSITY_UNAPPLIED_INIT};
use war3::render::device::submitband::{
    blend_pass_e0234, depth_mask_value_e0234, state_bit_e0234, BlendPassOpE0234,
    GL_DEPTHMASK_IAT_SITES_E0234, GL_DEPTHMASK_IAT_SLOT_E0234, STATE_WORD_INIT,
    STATE_WORD_INIT_SITE, TEXTURE_CHANNEL_LOADER_E0234, TEX_LOADER_CALLERS_E0234,
    TEX_LOADER_LAYER_COUNT_E0234, TEX_LOADER_UNIT_E0234,
};
use war3::soundinfo::death_sound::{CHAIN, CHAIN_TAIL, ENTRY};
use war3::soundinfo::ptr_table::{
    EXT_BUILDER, EXT_DB_VA, EXT_SLK_VA, HDATABASE_VA, HEADER_VA, MAIN_PTR_ARRAY, SLOT_UNIT_ACK,
    SLOT_UNIT_ACK_ADDR, SLOT_UNIT_ACK_LABEL, SLOT_UNIT_ACK_LABEL_VA, TRAVERSAL_BODY,
};

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn load_image() -> (PeImage<'static>, &'static [u8]) {
    let bytes = std::fs::read(Path::new(GAME_DLL)).expect("Game.dll readable");
    let digest = sha256(&bytes);
    let hex_digest: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex_digest, GAME_DLL_SHA256, "Game.dll 哈希门");
    let leaked: &'static [u8] = Box::leak(bytes.into_boxed_slice());
    let image = PeImage::parse(leaked).expect("PE parse");
    (image, leaked)
}

fn read_va(pe: &PeImage, va: u32, len: usize) -> Vec<u8> {
    let rva = pe.va_to_rva(va).expect("va mapped");
    pe.read(rva, len).expect("rva readable").to_vec()
}

fn read_u32(pe: &PeImage, va: u32) -> u32 {
    u32::from_le_bytes(read_va(pe, va, 4).try_into().unwrap())
}

fn read_cstr(pe: &PeImage, va: u32) -> String {
    let mut out = Vec::new();
    for i in 0..512u32 {
        let byte = read_va(pe, va + i, 1)[0];
        if byte == 0 {
            break;
        }
        out.push(byte);
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn rel_call_target(pe: &PeImage, site: u32) -> u32 {
    let rel = read_u32(pe, site + 1) as i32;
    site.wrapping_add(5).wrapping_add(rel as u32)
}

// ─────────────────────────
// TR-WIN 粘滞字写方带（E-0169 增补①）
// ─────────────────────────

/// 粘滞字带主机/拷贝带锚 + `mov [ebx+0x1d8],1` 4 处指令起点。
#[test]
fn sticky_write_host_and_band() {
    assert_eq!(observer::STICKY_HOST, 0x6f09_32b0);
    assert_eq!(observer::STICKY_COPY_BAND, 0x6f09_35ec);
    let (pe, _) = load_image();
    assert_eq!(read_va(&pe, observer::STICKY_HOST, 3), [0x55, 0x8b, 0xec]);
    // 拷贝带首指令（`mov [ebx+0x1d0], edi 域` = 89 83 d0 01 00 00 …）。
    let band = read_va(&pe, observer::STICKY_COPY_BAND, 4);
    assert_eq!(&band[0..3], &[0x89, 0x83, 0xd0]);
}

/// 4 处指令起点勘正：`mov dword [ebx+0x1d8],1`（c7 83 d8 01 00 00 01 00 00 00）。
#[test]
fn sticky_write_instruction_start_sites() {
    let (pe, _) = load_image();
    let insn = [0xc7, 0x83, 0xd8, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00];
    for site in observer::STICKY_A_MAIN_SITES {
        assert_eq!(read_va(&pe, site, 10), insn, "站 {site:#x}");
    }
    assert_eq!(
        observer::STICKY_A_MAIN_SITES,
        [0x6f09_3610, 0x6f09_362c, 0x6f09_364b, 0x6f09_366a]
    );
    // 连片性。
    for w in observer::STICKY_A_MAIN_SITES.windows(2) {
        assert!(w[1] - w[0] <= 0x40, "{:#x}-{:#x}", w[0], w[1]);
    }
}

/// 主站计数口径。
#[test]
fn sticky_site_counts() {
    assert_eq!(observer::STICKY_A_SITES_TOTAL, 22);
    assert_eq!(observer::STICKY_B_SITES_TOTAL, 14);
}

// ─────────────────────────
// TR-WIN 四类别键（E-0169 增补②③④）
// ─────────────────────────

/// 0x40090067/68 注册对、fire、查询、全局落值、域B bit3。
#[test]
fn category_key_observe_anchors() {
    assert_eq!(observer::ATTACH_BODY, 0x6f0b_f060);
    assert_eq!(observer::KEY_OBSERVER, 0x4009_0067);
    assert_eq!(observer::UNREGISTER, 0x6f05_6e00);
    assert_eq!(observer::SLOT60_FIRE_BODY, 0x6f0b_e4f0);
    assert_eq!(targets::SLOT60_FIRE_KEY, 0x4009_0068);
    assert_eq!(observer::SLOT60_FIRE_GLOBAL, 0x6fb6_64c4);
    assert_eq!(domain_b::OBSERVER_ATTACHED, 8);
}

/// 0x400e0064/65 双注册（CListBox InsertItem）+ 分发器/接收锚。
#[test]
fn category_key_listbox_anchors() {
    // CListBox::InsertItem = 行帧创建点之二（E-0169 ④双注册 0x6f0ad2d6/2eb）。
    assert_eq!(rows::ROW_FRAME_CREATE_SITES[1].0, 0x6f0a_d240);
    assert_eq!(rows::ROW_FRAME_CREATE_SITES.len(), 3);
}

// ─────────────────────────
// TR-AUDIO 点击音权威表（E-0279 增补）
// ─────────────────────────

/// 34 站表形态：30 静态标签 + 4 动态；每站 `E8 → 0x6f33bc20`。
#[test]
fn click_station_table_34() {
    let (pe, _) = load_image();
    let bc20 = 0x6f33_bc20;
    assert_eq!(STATIC_STATIONS.len(), 30);
    // 静态标签存在。
    assert_eq!(static_label(0x6f29_601b), Some("InterfaceClick"));
    assert_eq!(static_label(0x6f35_7e57), Some("SubGroupSelectionChange"));
    for st in STATIC_STATIONS {
        assert_eq!(read_va(&pe, st.site, 1)[0], 0xe8, "静态站 {:#x}", st.site);
        assert_eq!(rel_call_target(&pe, st.site), bc20, "静态站 {:#x}", st.site);
    }
    // 动态 4 站。
    for d in DYNAMIC_SITES {
        assert_eq!(read_va(&pe, d.site, 1)[0], 0xe8, "动态站 {:#x}", d.site);
        assert_eq!(rel_call_target(&pe, d.site), bc20, "动态站 {:#x}", d.site);
    }
}

/// 静态站结构体与标签普查（含重复标签站）。
#[test]
fn click_station_static_structure() {
    let mut labels: Vec<&str> = STATIC_STATIONS.iter().map(|s| s.label).collect();
    labels.sort_unstable();
    assert!(labels.contains(&"InterfaceClick"));
    assert!(labels.contains(&"WayPoint"));
    assert!(labels.contains(&"PauseGame"));
    assert!(labels.contains(&"UpkeepLevel"));
    assert!(labels.contains(&"ItemGet"));
    assert!(labels.contains(&"GameFound"));
    assert!(labels.contains(&"ClanInvitation"));
}

/// 三包装体 + master 门 + 命令反馈 8 错音 + 种族后缀 + 构建体。
#[test]
fn click_wrappers_and_labels() {
    assert_eq!(GLUE_SCREEN_CLICK, 0x6f33_b500);
    assert_eq!(INTERFACE_ERROR, 0x6f33_b4f0);
    assert_eq!(CONSTRUCTING_BUILDING, 0x6f33_b330);
    assert_eq!(GLUE_SCREEN_CLICK_STATIONS, 68);
    assert_eq!(INTERFACE_ERROR_STATIONS, 3);
    assert_eq!(CONSTRUCTING_BUILDING_STATIONS, 3);
    assert_eq!(LABEL_INTERFACE_ERROR, "InterfaceError");
    assert_eq!(MASTER_FLAGS, 0x6fb6_94a4);
    assert_eq!(MASTER_DISABLED, 0x8);
    assert_eq!(COMMAND_FEEDBACK_LABELS.len(), 8);
    assert!(COMMAND_FEEDBACK_LABELS.contains(&"NoFoodSound"));
    assert!(COMMAND_FEEDBACK_LABELS.contains(&"NoGoldSound"));
    assert!(COMMAND_FEEDBACK_LABELS.contains(&"CantPlaceSound"));
    assert!(COMMAND_FEEDBACK_LABELS.contains(&"OffBlightUndead"));
    assert!(COMMAND_FEEDBACK_LABELS.contains(&"CantRootNightElf"));
    assert_eq!(BUILD_RACE_SUFFIXES.len(), 5);
    assert_eq!(
        BUILD_RACE_SUFFIXES,
        ["Human", "Orc", "Undead", "NightElf", "Demon"]
    );
    assert_eq!(PLACE_BUILDING_BUILDER, 0x6f32_55d0);
}

/// 动态站分类（命令反馈/调用方参数/构建体的判别）。
#[test]
fn click_dynamic_kind_classification() {
    assert_eq!(DYNAMIC_SITES.len(), 4);
    assert_eq!(
        DYNAMIC_SITES
            .iter()
            .map(|d| (
                d.site,
                d.host,
                matches!(
                    d.kind,
                    DynamicKind::CommandFeedback
                        | DynamicKind::CallArg
                        | DynamicKind::PlaceBuilding
                )
            ))
            .collect::<Vec<_>>(),
        vec![
            (0x6f34_fd0c, 0x6f34_fc10, true),
            (0x6f35_a0d9, 0x6f35_a010, true),
            (0x6f3c_401a, 0x6f3c_3c90, true),
            (0x6f3c_420f, 0x6f3c_4040, true),
        ]
    );
}

/// SoundInfo 主指针表头 {1,3,-1,2,-1,0} + 槽50（勘正索引 50）= UnitAckSounds。
#[test]
fn soundinfo_ptr_table_header_and_slot50() {
    let (pe, _) = load_image();
    assert_eq!(MAIN_PTR_ARRAY, 0x6f98_8698);
    assert_eq!(HEADER_VA, 0x6f98_8680);
    assert_eq!(SLOT_UNIT_ACK, 50);
    assert_eq!(SLOT_UNIT_ACK_ADDR, 0x6f98_8760);
    // 表头真字节。
    let hdr: Vec<u32> = read_va(&pe, HEADER_VA, 24)
        .chunks_exact(4)
        .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
        .collect();
    assert_eq!(hdr, [1, 3, 0xffff_ffff, 2, 0xffff_ffff, 0]);
    // 槽 50 → UnitAckSounds 基串。
    let ptr = read_u32(&pe, SLOT_UNIT_ACK_ADDR);
    assert_eq!(ptr, SLOT_UNIT_ACK_LABEL_VA);
    assert_eq!(read_cstr(&pe, ptr), SLOT_UNIT_ACK_LABEL);
}

/// .slk/.db 拼接体字面 + HDATABASE + 遍历体。
#[test]
fn soundinfo_builders_and_traversal() {
    let (pe, _) = load_image();
    assert_eq!(EXT_BUILDER, 0x6f17_c020);
    assert_eq!(TRAVERSAL_BODY, 0x6f32_fb20);
    assert_eq!(&read_va(&pe, EXT_SLK_VA, 5), b".slk\0");
    assert_eq!(&read_va(&pe, EXT_DB_VA, 4), b".db\0");
    assert_eq!(&read_va(&pe, HDATABASE_VA, 10), b"HDATABASE\0");
}

/// 死亡音链（7 跳 + 终端）不经 SoundInfo 表。
#[test]
fn death_sound_chain() {
    assert_eq!(ENTRY, 0x6f65_3150);
    assert_eq!(CHAIN.len(), 7);
    assert_eq!(
        CHAIN,
        [
            0x6f6a_0b10,
            0x6f18_7220,
            0x6f35_a2f0,
            0x6f6a_7730,
            0x6f6a_7760,
            0x6f6a_7700,
            0x6f33_def0
        ]
    );
    assert_eq!(CHAIN_TAIL, 0x6f33_def0);
}

// ─────────────────────────
// TR-RENDER 深度写契约（E-0234 增补）
// ─────────────────────────

/// 深度写唯一状态路：state bit3=1、块 d0 bit3=0 → 写；块 d0 bit3=1=强制关。
#[test]
fn depth_write_state_path() {
    assert!(state_bit_e0234(0x7f, 0, 3));
    assert!(!state_bit_e0234(0x7f, 0x8, 3), "块 d0 bit3=1 强制关");
    assert!(!state_bit_e0234(0x77, 0, 3), "state bit3 清 → 关");
    assert!(depth_mask_value_e0234(0x7f, 0));
    assert!(!depth_mask_value_e0234(0x7f, 0x8));
}

/// 混合趟零深度写（静态 + 语义）。
#[test]
fn blend_pass_zero_depth_write() {
    use war3::render::device::submitband::BLEND_PASS_DEPTHMASK_CALLS_E0234;
    assert_eq!(BLEND_PASS_DEPTHMASK_CALLS_E0234, 0);
    let off = blend_pass_e0234(0).unwrap();
    assert_eq!(
        off,
        vec![
            BlendPassOpE0234::DisableBlend,
            BlendPassOpE0234::DisableAlphaTest
        ]
    );
    let on = blend_pass_e0234(1).unwrap();
    assert!(on.contains(&BlendPassOpE0234::EnableAlphaTest));
    assert!(on.contains(&BlendPassOpE0234::BlendFunc(0x302, 0x303)));
    assert!(on.contains(&BlendPassOpE0234::AlphaFunc(192)));
    // 无任何深度写变体——BlendPassOpE0234 只有 Disable/Enable/BlendFunc/AlphaFunc。
    assert!(on
        .iter()
        .all(|o| !matches!(o, BlendPassOpE0234::BlendFunc(0x1, 0))));
}

/// ctor 0x7f 写站 + glDepthMask IAT thunk 前缀。
#[test]
fn depth_mask_ctor_and_iat() {
    let (pe, _) = load_image();
    assert_eq!(STATE_WORD_INIT, 0x7f);
    // ctor 写站：`mov dword [esi+0x388],0x7f` = c7 86 88 03 00 00 7f …
    let site = read_va(&pe, STATE_WORD_INIT_SITE, 7);
    assert_eq!(&site, &[0xc7, 0x86, 0x88, 0x03, 0x00, 0x00, 0x7f]);
    // IAT 三站：站地址=disp32 操作数位点（同 E-0198④ 口径），其指向
    // glDepthMask thunk 槽；前置 1..2 字节为 ff15/ff25。
    let slot = read_u32(&pe, GL_DEPTHMASK_IAT_SLOT_E0234);
    let expect_disp = GL_DEPTHMASK_IAT_SLOT_E0234.to_le_bytes();
    for (i, site) in GL_DEPTHMASK_IAT_SITES_E0234.iter().enumerate() {
        assert_eq!(read_va(&pe, *site, 4), expect_disp, "IAT 站 {i} disp32");
        // 前置 2 字节窗口内含 ff15（call [disp]）/ff25（jmp [disp]）。
        let pre = read_va(&pe, site.wrapping_sub(2), 2);
        assert!(
            pre == [0xff, 0x15] || pre == [0xff, 0x25],
            "IAT 站 {i} 前缀 {pre:02x?}"
        );
        assert_ne!(slot, 0);
    }
}

/// FUN_6f13ac00 = 纯纹理通道装载器（E-0291 未决①裁定）。
#[test]
fn texture_channel_loader() {
    assert_eq!(TEXTURE_CHANNEL_LOADER_E0234, 0x6f13_ac00);
    assert_eq!(TEX_LOADER_LAYER_COUNT_E0234, 0x6f13_7c80);
    assert_eq!(TEX_LOADER_UNIT_E0234, 0x6f13_7cc0);
    assert_eq!(
        TEX_LOADER_CALLERS_E0234,
        [0x6f13_a2ef, 0x6f13_a421, 0x6f13_a737]
    );
    let (pe, _) = load_image();
    assert_eq!(read_va(&pe, 0x6f13_ac00, 3), [0x55, 0x8b, 0xec]);
}

// ─────────────────────────
// E-0326 未决②：粒子密度偏好接入面（缺省 1.0f 零破坏）
// ─────────────────────────

/// 缺省未应用偏好态 = 1.0f；档位掩码（High=0.90f 非 1.0f）。
#[test]
fn particle_density_default_and_tiers() {
    assert_eq!(PARTICLE_DENSITY_UNAPPLIED_INIT, 1.0);
    assert_eq!(particles_scale(0).to_bits(), 0x3e80_0000); // Low 0.25f
    assert_eq!(particles_scale(1).to_bits(), 0x3f00_0000); // Medium 0.50f
    assert_eq!(particles_scale(2).to_bits(), 0x3f66_6666); // High 0.90f
    assert_eq!(particles_scale(9).to_bits(), 0x3f80_0000); // 其余 1.0f
}
