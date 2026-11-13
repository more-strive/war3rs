//! E-0160 请求带容器与源档收尾产品化测试。
//!
//! 断言面（逐项指认见 docs/evidence/e0160.md 事实①-⑤）：
//! - 活档字节门（Game.dll sha256 `e04d1716…` 哈希门）：双 vtable 槽 86/87
//!   值（派生表=入队对/副基表=广播对）、入队薄转发体 18B 序言、真插入体
//!   序言与计数自增 `inc [edi+0x1f0]`、RTTI 双串、扩展名双后缀 "mdl"/"mdx"、
//!   `%s\Campaigns.w3p`/`"CampaignFile"`/`"Mission%d"`/`"Profile%d"` 四串；
//! - 勘误消费：+0x1F4=选中节点（选择模型）与 §⑥f 计数域 0x1ec→0x1f0 读法
//!   更正的常量面；
//! - 语义模型：Mission 行 mode 分流（后缀忽略大小写）、case11 三支、
//!   插入位置判定、首项自动选中、选中旗标置位。
//! 敏感/魔法串以 const 字节序数组构造；语料缺失/失真=红（诚实失败）。

mod common;

use std::path::Path;

use common::sha256;
use war3::assetreg;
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

fn load() -> (Vec<u8>, PeImage<'static>) {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与登记不符"
    );
    let leaked: &'static [u8] = Box::leak(data.into_boxed_slice());
    let image = PeImage::parse(leaked).expect("Game.dll PE 解析失败");
    (Vec::new(), image)
}

fn read_bytes<'a>(image: &PeImage<'a>, va: u32, len: usize) -> &'a [u8] {
    let rva = image
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#x} 不在映射"));
    image
        .read(rva, len)
        .unwrap_or_else(|| panic!("VA {va:#x} 读不出 {len}B"))
}

fn read_u32(image: &PeImage<'_>, va: u32) -> u32 {
    u32::from_le_bytes(read_bytes(image, va, 4).try_into().unwrap())
}

fn cstr_at(image: &PeImage<'_>, va: u32, cap: usize) -> String {
    let raw = read_bytes(image, va, cap);
    let end = raw.iter().position(|&b| b == 0).unwrap_or(cap);
    String::from_utf8_lossy(&raw[..end]).into_owned()
}

/// §⑦ 常量面：选择模型正名与勘误读法（E-0160 事实①②）。
#[test]
fn e0160_selection_model_consts() {
    assert_eq!(assetreg::SELECTED_NODE_FIELD, assetreg::QUEUE_FIELD);
    assert_eq!(assetreg::SELECTED_NODE_FIELD, 0x1f4);
    assert_eq!(assetreg::LIST_COUNT_INCREMENT_FIELD, 0x1f0);
    assert_eq!(assetreg::LIST_WALK_ANCHOR_FIELD, 0x1ec);
    assert_eq!(assetreg::SEL_RANGE_FIELD, 0x1f8);
    assert_eq!(assetreg::SEL_SET_FLAG_FIELD, 0x1fc);
    assert_eq!(assetreg::APPEND_BOUND_FIELD, 0x21c);
    assert_eq!(assetreg::AUTO_SELECT_FN, 0x6f29_b880);
    assert_eq!(assetreg::VISIBLE_RANGE_FN, 0x6f29_1b10);
    assert_eq!(assetreg::VISIBILITY_WALK_FN, 0x6f0b_e360);
}

/// 双 vtable 槽 86/87 活档值（E-0160 事实①零桥直读对合）。
#[test]
fn e0160_vtable_slot_values() {
    let (_d, image) = load();
    // 派生表（CCampaignListBox 主表）：入队对。
    assert_eq!(
        read_u32(&image, 0x6f978f38 + 0x158),
        assetreg::ENQUEUE_INSERT_VA
    );
    assert_eq!(
        read_u32(&image, 0x6f978f38 + 0x15c),
        assetreg::ENQUEUE_FORWARD_VA
    );
    // 副基表（CLayoutFrame @0xB4，§⑥f CLAYOUTFRAME_SECONDARY_BASE 副虚表）：
    // 基族回退对=E-0059/E-0094 槽31/32 广播体。
    assert_eq!(
        read_u32(&image, 0x6f9790b8 + 0x158),
        assetreg::BASE_VT_SLOT86_87[0]
    );
    assert_eq!(
        read_u32(&image, 0x6f9790b8 + 0x15c),
        assetreg::BASE_VT_SLOT86_87[1]
    );
    assert_eq!(assetreg::BASE_VT_SLOT86_87, [0x6f09_b8b0, 0x6f09_b8e0]);
}

/// 入队薄转发体 + 真插入体活档字节锚（E-0160 事实①；序言与关键指令）。
#[test]
fn e0160_enqueue_body_bytes() {
    let (_d, image) = load();
    // 薄转发体 18B：push ebp; mov ebp,esp; push [ebp+0xc]; mov eax,[ecx];
    // push 0; push [ebp+8]; call [eax+0x158]（= 槽 86 真插入体）。
    assert_eq!(
        read_bytes(&image, 0x6f28be60, 18),
        &[
            0x55, 0x8b, 0xec, 0xff, 0x75, 0x0c, 0x8b, 0x01, 0x6a, 0x00, 0xff, 0x75, 0x08, 0xff,
            0x90, 0x58, 0x01, 0x00,
        ]
    );
    // 真插入体序言：push ebp; mov ebp,esp; sub esp,8; cmp [ebp+8],0
    // （param_1==0 整体空退门）。
    assert_eq!(
        &read_bytes(&image, 0x6f28be80, 12)[..11],
        &[0x55, 0x8b, 0xec, 0x83, 0xec, 0x08, 0x83, 0x7d, 0x08, 0x00, 0x57]
    );
    // 计数域三指令（E-0160 勘误锚：计数域=0x1f0）——界判 cmp / 自增 inc /
    // 单置一判定 cmp…,1（活档实测偏移 +0x27/+0x1b0/+0x1ef）。
    let body = read_bytes(&image, 0x6f28be80, 0x220);
    for needle in [
        &[0x3b, 0x87, 0xf0, 0x01, 0x00, 0x00][..], // cmp eax,[edi+0x1f0]
        &[0xff, 0x87, 0xf0, 0x01, 0x00, 0x00][..], // inc dword [edi+0x1f0]
        &[0x83, 0xbf, 0xf0, 0x01, 0x00, 0x00][..], // cmp dword [edi+0x1f0],1
    ] {
        assert!(
            body.windows(6).any(|w| w == needle),
            "真插入体内未见计数域指令 {needle:02x?}"
        );
    }
    // 游走锚装载 `mov ebx,[edi+0x1ec]`（§⑥f 原读法指令本体，语义=走链起点）。
    let walk: &[u8] = &[0x8b, 0x9f, 0xec, 0x01, 0x00, 0x00];
    assert!(
        body.windows(6).any(|w| w == walk),
        "真插入体内未见 mov ebx,[edi+0x1ec]"
    );
    // 选中旗标对与脏位/追加界置一（+0x1fc/+0x210/+0x21c 三条 mov [edi+d],1）。
    for (disp, needle) in [
        (
            0x1fcu32,
            &[0xc7, 0x87, 0xfc, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00][..],
        ),
        (
            0x210,
            &[0xc7, 0x87, 0x10, 0x02, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00][..],
        ),
        (
            0x21c,
            &[0xc7, 0x87, 0x1c, 0x02, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00][..],
        ),
    ] {
        assert!(
            body.windows(10).any(|w| w == needle),
            "真插入体内未见 mov dword [edi+{disp:#x}],1"
        );
    }
    // 选中区间上界比较 cmp esi,[edi+0x1f8]。
    let rng: &[u8] = &[0x3b, 0xb7, 0xf8, 0x01, 0x00, 0x00];
    assert!(
        body.windows(6).any(|w| w == rng),
        "真插入体内未见 cmp esi,[edi+0x1f8]"
    );
}

/// RTTI 双串 + 扩展名双后缀 + 四格式串活档直读（E-0160 事实①③④零桥面）。
#[test]
fn e0160_strings_and_suffixes() {
    let (_d, image) = load();
    assert_eq!(
        cstr_at(&image, 0x6fb89768, 32),
        ".?AVCCampaignListBoxData@@"
    );
    assert_eq!(cstr_at(&image, 0x6fb8918c, 32), ".?AUCListBoxWar3Node@@");
    for (lit, va) in assetreg::MODEL_SUFFIXES {
        assert_eq!(cstr_at(&image, va, 8), lit, "扩展名后缀串失配 @{va:#x}");
    }
    assert_eq!(assetreg::MODEL_SUFFIXES[0].0, "mdl");
    assert_eq!(assetreg::MODEL_SUFFIXES[1].1, 0x6f98_2ed4);
    assert_eq!(cstr_at(&image, 0x6f9701a8, 24), "%s\\Campaigns.w3p");
    assert_eq!(
        cstr_at(&image, assetreg::CAMPAIGN_FILE_STR_VA, 16),
        "CampaignFile"
    );
    assert_eq!(cstr_at(&image, assetreg::MISSION_FMT_VA, 16), "Mission%d");
    assert_eq!(
        cstr_at(&image, assetreg::SAVE_PROFILE_NAME_FMT_VA, 12),
        "Profile%d"
    );
    // 双后缀在 .rdata 相邻（0x6f982ed0/0x6f982ed4 连续布局）。
    assert_eq!(
        assetreg::MODEL_SUFFIXES[1].1 - assetreg::MODEL_SUFFIXES[0].1,
        4
    );
}

/// Mission 行 mode 分流语义（E-0160 事实③；后缀忽略大小写）。
#[test]
fn e0160_mission_mode_split() {
    use assetreg::MissionRowMode::*;
    assert_eq!(assetreg::mission_row_mode("Campaigns\\Demo.w3n"), Campaign);
    assert_eq!(assetreg::mission_row_mode("Intro.mdl"), Model);
    assert_eq!(assetreg::mission_row_mode("Open.MDX"), Model);
    assert_eq!(assetreg::mission_row_mode(".mdx"), Model);
    assert_eq!(assetreg::mission_row_mode(""), Campaign);
    assert_eq!(assetreg::mission_row_mode("readme.txt"), Campaign);
    assert_eq!(assetreg::mission_row_mode_value("a.mdl"), 4);
    assert_eq!(assetreg::mission_row_mode_value("a.w3n"), 1);
    // 上限与门体（常量锚）。
    assert_eq!(assetreg::MISSION_ROW_CAP, 0x80);
    assert_eq!(assetreg::MISSION_PROGRESS_GATE_FN, 0x6f21_4fc0);
    assert_eq!(assetreg::MISSION_KEYS[3], ("完成态(atoi)", 3));
}

/// case11 三支语义（E-0160 事实⑤）。
#[test]
fn e0160_case11_branches() {
    use assetreg::Case11Branch::*;
    assert_eq!(assetreg::case11_branch(-3), CustomCampaign);
    assert_eq!(assetreg::case11_branch(-2), ListFill);
    assert_eq!(assetreg::case11_branch(-1), NoOp);
    assert_eq!(assetreg::case11_branch(0), Chapter(0));
    assert_eq!(assetreg::case11_branch(7), Chapter(7));
    assert_eq!(assetreg::CHAPTER_PATH_FN, 0x6f2b_0110);
    assert_eq!(assetreg::CHAPTER_INDEX_FN, 0x6f2b_0070);
    assert_eq!(assetreg::LIST_REFRESH_FN, 0x6f2e_25e0);
    assert_eq!(assetreg::CAMPAIGN_MENU_CTOR_FN, 0x6f2a_74f0);
}

/// CampaignList 双文件常量面（E-0160 事实④）。
#[test]
fn e0160_dual_file_consts() {
    assert_eq!(assetreg::CAMPAIGN_FILE_FMT, "CampaignFile_V%d");
    assert_eq!(assetreg::CAMPAIGN_PROFILE_FIELD, 0x408);
    assert_eq!(assetreg::PROFILE_CTOR_FN, 0x6f18_ae80);
    assert_eq!(assetreg::ASSET_NAME_PARSE_FN, 0x6f32_4ad0);
    assert_eq!(assetreg::PROFILE_LOAD_DOMAIN_FN, 0x6f18_b1d0);
    assert_eq!(assetreg::PROFILE_LOAD_CALLER_COUNT, 18);
    assert_eq!(assetreg::CAMPAIGNS_W3P_WRITER_FN, 0x6f20_db00);
    assert_eq!(assetreg::SAVE_PROFILE_DIR_FMT, "%sSave\\Profile%d");
    assert_eq!(assetreg::SAVE_PROFILE_NAME_FMT, "Profile%d");
    assert_eq!(assetreg::CAMPAIGNS_W3P_FMT, "%s\\Campaigns.w3p");
    assert_eq!(assetreg::CAMPAIGNS_W3P_FMT_VA, 0x6f97_01a8);
    assert_eq!(assetreg::CAMPAIGNS_W3P_REF_SITE, 0x6f20_dc1e);
    assert_eq!(assetreg::SAVE_PROFILE_SLOT_CAP, 100_000);
    assert_eq!(assetreg::CAMPAIGN_PROGRESS_OBJ_SIZE, 0x488);
}

/// 插入体语义模型（E-0160 事实①：位置判定/首项自动选中/选中旗标）。
#[test]
fn e0160_insert_semantics() {
    use assetreg::InsertPosition::*;
    assert_eq!(assetreg::insert_position(5, -1), Append);
    assert_eq!(assetreg::insert_position(5, 5), Append);
    assert_eq!(assetreg::insert_position(5, 100), Append);
    assert_eq!(assetreg::insert_position(0, 0), Append);
    assert_eq!(assetreg::insert_position(5, 0), AtIndex(0));
    assert_eq!(assetreg::insert_position(5, 4), AtIndex(4));
    assert!(assetreg::auto_select_fires(1, true));
    assert!(!assetreg::auto_select_fires(1, false));
    assert!(!assetreg::auto_select_fires(2, true));
    assert!(assetreg::selection_flag_sets(false, 3, 5));
    assert!(!assetreg::selection_flag_sets(true, 3, 5));
    assert!(!assetreg::selection_flag_sets(false, 6, 5));
    assert!(!assetreg::selection_flag_sets(false, -1, 5));
}
