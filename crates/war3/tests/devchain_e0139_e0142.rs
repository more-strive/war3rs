//! E-0139+E-0142 证据检查：渲染设备链/双后端静态契约活档互证与模型真值表。
//!
//! 期望值取自 docs/evidence/e0139.md（四项收口）、e0142.md（五项收口）与摘要
//! `evidence/summaries/e0139-chain-sweep.txt`（793ecf47）/`e0142-backend-tail.txt`
//! （1337ef23），不从实现输出倒推。语料缺失/任何一处活档字节与编入常量不符
//! = 测试红，不做跳过。

mod common;

use common::sha256;
use std::path::Path;
use war3::boot::CMDLINE_NAMES;
use war3::devchain::{
    backend_select, cache_hit_keeps_new, d3d_format_bpp, d3d_mode_accepted, fullscreen_select,
    gdi_mode_accepted, gl_extension_effect, nearest_mode, read_d3d_format_table, read_str,
    swtnl_bit, texture_units_capped, BackendKind, GlExtensionEffect, ModeChoice, ModePrefs,
    ModeRecord,
};
use war3::devchain::{
    BLIZPLAY_CHAIN_CALLERS, BLIZPLAY_TABLE_VA, CLEAR_COLOR, D3D_ASSERT_FILE, D3D_ASSERT_LINE,
    D3D_FORMAT_TABLE_VA, D3D_OBJ_SIZE, D3D_SDK_VERSION, FN_ASSEMBLE, FN_BLIZPLAY_CHAIN,
    FN_D3D_ENUM, FN_D3D_FACTORY, FN_D3D_LOAD, FN_DEVICE_RELEASE, FN_GL_FACTORY, FN_MAIN_CHAIN,
    FN_MODE_CACHE_REBUILD, FN_NEAREST_MATCH, FN_PREF_READ_ENTRY, FN_RESTART, FN_SELECTOR_HOST,
    GA_BACKEND_KIND, GA_DEVICE_SINGLETON, GA_GL_CVA_FLAG, GA_GL_TEXTURE_UNITS,
    GA_SELECTED_MODE_IDX, GL_ASSERT_FILE, GL_ASSERT_LINE, GL_OBJ_SIZE, GL_VTABLE_VA, INPUT_CB_VA,
    MAIN_CHAIN_CALLERS, MODE_CACHE_REC_SIZE, MODE_CACHE_TARGET_FREQ, MODE_RECORD_SIZE,
    PREF_READ_ORDER, STR_D3D9_DLL_VA, STR_D3D_CREATE_VA, STR_NEEDLE_BGRA_VA, STR_NEEDLE_CLAMP_VA,
    STR_NEEDLE_CVA_VA, STR_NEEDLE_MT_VA, SW_D3D, SW_FULLSCREEN, SW_OPENGL, SW_SWTNL, SW_WINDOW,
};
use war3::pe::PeImage;
use war3::render::params::{
    PREF_ID_ADAPTER, PREF_ID_COLORDEPTH, PREF_ID_REFRESH, PREF_ID_RESHEIGHT, PREF_ID_RESWIDTH,
};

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

/// ① 常量面：设备链/双后端关键 VA 与身份锚（e0139 事实①③/e0142 事实A）。
#[test]
fn chain_constants_match_evidence() {
    // 总装族（e0139 事实①）：唯一 caller=选择器宿主；重启/释放同族。
    assert_eq!(FN_ASSEMBLE, 0x6f0e_2f70);
    assert_eq!(FN_RESTART, 0x6f0e_3050);
    assert_eq!(FN_DEVICE_RELEASE, 0x6f0e_3100);
    assert_eq!(FN_SELECTOR_HOST, 0x6f02_7e20);
    // 非同链定案（e0139 事实③）：主窗三调用方 vs BlizPlay 唯二。
    assert_eq!(FN_MAIN_CHAIN, 0x6f0e_7980);
    assert_eq!(MAIN_CHAIN_CALLERS, 3);
    assert_eq!(FN_BLIZPLAY_CHAIN, 0x6f0e_8d40);
    assert_eq!(BLIZPLAY_CHAIN_CALLERS, 2);
    assert_eq!(BLIZPLAY_TABLE_VA, 0x6fb6_6aa0);
    assert_ne!(FN_MAIN_CHAIN, FN_BLIZPLAY_CHAIN);
    // 全局族（e0139 事实①）。
    assert_eq!(GA_SELECTED_MODE_IDX, 0x6fb6_65c4);
    assert_eq!(GA_BACKEND_KIND, 0x6fb6_65c8);
    assert_eq!(GA_DEVICE_SINGLETON, 0x6fbc_5420);
    // 双后端身份（e0142 事实A）。
    assert_eq!(FN_D3D_FACTORY, 0x6f0e_85b0);
    assert_eq!(FN_GL_FACTORY, 0x6f0e_8900);
    assert_eq!(D3D_ASSERT_FILE, "CGxDeviceD3d\\CGxDeviceD3d.cpp");
    assert_eq!(D3D_ASSERT_LINE, 0x5c);
    assert_eq!(D3D_OBJ_SIZE, 0x1ef8);
    assert_eq!(GL_ASSERT_FILE, "CGxDeviceOpenGL\\CGxDeviceOpenGl.cpp");
    assert_eq!(GL_ASSERT_LINE, 9);
    assert_eq!(GL_OBJ_SIZE, 0xbfc);
    assert_eq!(GL_VTABLE_VA, 0x6f95_d960);
    // D3D9 动态装载链（e0142 事实A）。
    assert_eq!(FN_D3D_LOAD, 0x6f0e_c530);
    assert_eq!(D3D_SDK_VERSION, 0x20);
    assert_eq!(FN_D3D_ENUM, 0x6f0e_8400);
    // 模式缓存（e0142 事实D）。
    assert_eq!(FN_MODE_CACHE_REBUILD, 0x6f02_6e90);
    assert_eq!(MODE_CACHE_REC_SIZE, 0x1c);
    assert_eq!(MODE_CACHE_TARGET_FREQ, 75);
    // 最近邻匹配族（e0139 事实①）。
    assert_eq!(FN_PREF_READ_ENTRY, 0x6f02_78e0);
    assert_eq!(FN_NEAREST_MATCH, 0x6f02_7960);
    // 清屏色（e0142 事实C）。
    assert_eq!(CLEAR_COLOR, 0xff00_0000);
    // 输入回调（e0142 事实B/D）。
    assert_eq!(INPUT_CB_VA, 0x6f15_3710);
}

/// ② 偏好读取序交叉锚：E-0139「id 0/1/2/4/3 序」↔ render::params 常量
/// （reswidth/resheight/colordepth/refreshrate/adapter 的 id 定名一致）。
#[test]
fn pref_read_order_cross_checks_params() {
    assert_eq!(PREF_READ_ORDER, [0, 1, 2, 4, 3]);
    assert_eq!(PREF_ID_RESWIDTH, 0);
    assert_eq!(PREF_ID_RESHEIGHT, 1);
    assert_eq!(PREF_ID_COLORDEPTH, 2);
    assert_eq!(PREF_ID_REFRESH, 4);
    assert_eq!(PREF_ID_ADAPTER, 3);
}

/// ③ 开关号交叉锚：E-0142 汇编序开关号 ↔ boot::CMDLINE_NAMES 物理序
/// （E-0039 开关表定名）。
#[test]
fn switch_ids_cross_check_boot_table() {
    assert_eq!(CMDLINE_NAMES[SW_D3D], "d3d");
    assert_eq!(CMDLINE_NAMES[SW_OPENGL], "opengl");
    assert_eq!(CMDLINE_NAMES[SW_SWTNL], "swtnl");
    assert_eq!(CMDLINE_NAMES[SW_FULLSCREEN], "fullscreen");
    assert_eq!(CMDLINE_NAMES[SW_WINDOW], "window");
}

/// ④ 活档互证：D3D9 格式表三 u32 实读 + 尾随 "CGxD" 邻接（e0142 read_bytes
/// `16000000170000001800000043477844`）。
#[test]
fn d3d_format_table_live_read() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    assert_eq!(
        read_d3d_format_table(&image).expect("格式表读取失败"),
        [0x16, 0x17, 0x18]
    );
    assert_eq!(
        &bytes_at(&image, &data, D3D_FORMAT_TABLE_VA + 0xc, 4),
        b"CGxD"
    );
}

/// ⑤ 活档互证：登记串 VA 直读（六串 + CVA/MT needle 邻接指针串簇；
/// e139 事实② read_bytes / e142 事实A search_strings）。
#[test]
fn registered_strings_live_read() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    assert_eq!(read_str(&image, STR_D3D9_DLL_VA, 16), Some("d3d9.dll"));
    assert_eq!(
        read_str(&image, STR_D3D_CREATE_VA, 20),
        Some("Direct3DCreate9")
    );
    // 四 needle（e139 事实②）。
    assert_eq!(
        read_str(&image, STR_NEEDLE_CVA_VA, 40),
        Some("GL_EXT_compiled_vertex_array")
    );
    assert_eq!(
        read_str(&image, STR_NEEDLE_MT_VA, 32),
        Some("GL_ARB_multitexture")
    );
    assert_eq!(
        read_str(&image, STR_NEEDLE_BGRA_VA, 16),
        Some("GL_EXT_bgra")
    );
    assert_eq!(
        read_str(&image, STR_NEEDLE_CLAMP_VA, 32),
        Some("GL_EXT_texture_edge_clamp")
    );
    // needle 邻接簇（e139 read_bytes 96B 窗）：
    // 0x6f95fa7c 后 4 空字节接 "glLockArraysEXT"/"glUnlockArraysEXT"；
    // 0x6f95fac0 后直接接 "glMultiTexCoord1dARB"。
    let cva_cluster = bytes_at(&image, &data, STR_NEEDLE_CVA_VA, 96).to_vec();
    let hay = String::from_utf8_lossy(&cva_cluster);
    let lock_pos = hay
        .find("glLockArraysEXT")
        .expect("CVA 簇缺 glLockArraysEXT");
    let unlock_pos = hay
        .find("glUnlockArraysEXT")
        .expect("CVA 簇缺 glUnlockArraysEXT");
    assert!(unlock_pos > lock_pos);
    let mt_cluster = bytes_at(&image, &data, STR_NEEDLE_MT_VA, 64).to_vec();
    assert!(String::from_utf8_lossy(&mt_cluster).contains("glMultiTexCoord1dARB"));
}

/// ⑥ GL 能力数据槽族与消费端常量（e139 事实②）。
#[test]
fn gl_capability_slots_and_consumers() {
    assert_eq!(GA_GL_CVA_FLAG, 0x6fbc_5df8);
    assert_eq!(GA_GL_TEXTURE_UNITS, 0x6fbc_5e04);
    // 四 needle 归类白名单。
    assert_eq!(
        gl_extension_effect("GL_EXT_compiled_vertex_array"),
        Some(GlExtensionEffect::CompiledVertexArrays)
    );
    assert_eq!(
        gl_extension_effect("GL_ARB_multitexture"),
        Some(GlExtensionEffect::Multitexture)
    );
    assert_eq!(
        gl_extension_effect("GL_EXT_bgra"),
        Some(GlExtensionEffect::BgraStoredUnread)
    );
    assert_eq!(
        gl_extension_effect("GL_EXT_texture_edge_clamp"),
        Some(GlExtensionEffect::TextureEdgeClamp)
    );
    // 白名单外不分支（弱 GL 组合回退的前提）。
    assert_eq!(gl_extension_effect("GL_ARB_texture_env"), None);
    // multitexture 缺失→单元降 1；总装上限 min(单元,2)（E-0018 对合）。
    assert_eq!(texture_units_capped(1), 1);
    assert_eq!(texture_units_capped(2), 2);
    assert_eq!(texture_units_capped(8), 2);
}

/// ⑦ 后端/全屏/软 TnL 三选择器真值表（e142 事实B 汇编序）。
#[test]
fn selector_truth_tables() {
    // 后端：默认 D3D；-opengl 或 Gfx OpenGL≠0→GL；-d3d 强制回 D3D。
    assert_eq!(backend_select(false, false, 0), BackendKind::D3d);
    assert_eq!(backend_select(true, false, 0), BackendKind::OpenGL);
    assert_eq!(backend_select(false, false, 1), BackendKind::OpenGL);
    assert_eq!(backend_select(true, true, 0), BackendKind::D3d);
    assert_eq!(backend_select(false, true, 7), BackendKind::D3d);
    assert_eq!(BackendKind::OpenGL.code(), 0);
    assert_eq!(BackendKind::D3d.code(), 1);
    // 全屏：基=注册表（默认 1）；-fullscreen→1；-window 覆盖 0。
    assert!(fullscreen_select(1, false, false));
    assert!(!fullscreen_select(0, false, false));
    assert!(fullscreen_select(0, true, false));
    assert!(!fullscreen_select(1, false, true));
    assert!(!fullscreen_select(5, true, true));
    // 软 TnL 位：默认 1；-swtnl 或键≠0→0。
    assert_eq!(swtnl_bit(false, 0), 1);
    assert_eq!(swtnl_bit(true, 0), 0);
    assert_eq!(swtnl_bit(false, 3), 0);
}

/// ⑧ 最近邻匹配模型真值表（e139 事实①：距离平方/硬谓词/窗口化直取）。
#[test]
fn nearest_mode_model() {
    let records = [
        rec(0, 0, 800, 600, 16, 75),
        rec(0, 1, 1024, 768, 32, 75),
        rec(0, 2, 1280, 1024, 32, 60),
    ];
    // 窗口化（EDX=0）→不查表直取 -1。
    assert_eq!(
        nearest_mode(false, &prefs(800, 600, 16, 75, 0), &records),
        Some(ModeChoice::Windowed)
    );
    // 精确命中→距离 0。
    assert_eq!(
        nearest_mode(true, &prefs(800, 600, 16, 75, 0), &records),
        Some(ModeChoice::Fullscreen(0))
    );
    // 距离序：prefs(1024,768,32,60) → r1 距离 (75-60)²=225；
    // r0 距离 224²+168²+16²+15²=78881；r2 距离 256²+256²+0+0=131072。
    assert_eq!(
        nearest_mode(true, &prefs(1024, 768, 32, 60, 0), &records),
        Some(ModeChoice::Fullscreen(1))
    );
    // freq=0 记录省略频率项：prefs(1280,1024,32,75) → r2 距离 0（freq=60≠0
    // 才计 (60−75)²；此处验证 r2 的 freq=60 计入后仍最小）。
    assert_eq!(
        nearest_mode(true, &prefs(1280, 1024, 32, 75, 0), &records),
        Some(ModeChoice::Fullscreen(2))
    );
    // 硬谓词：adapter≠0 偏好零匹配→None（失败路径 FUN_6f0277c0）。
    assert_eq!(
        nearest_mode(true, &prefs(800, 600, 16, 75, 1), &records),
        None
    );
    // 并列保持先到（换主须严格更小）。
    let twins = [rec(0, 0, 640, 480, 16, 60), rec(0, 5, 640, 480, 16, 60)];
    assert_eq!(
        nearest_mode(true, &prefs(640, 480, 16, 60, 0), &twins),
        Some(ModeChoice::Fullscreen(0))
    );
    // freq=0 记录：距离不计频率项。
    let nofreq = [rec(0, 0, 800, 600, 16, 0), rec(0, 1, 800, 600, 16, 60)];
    assert_eq!(
        nearest_mode(true, &prefs(800, 600, 16, 30, 0), &nofreq),
        Some(ModeChoice::Fullscreen(0))
    );
}

/// ⑨ 过滤谓词与格式映射（e139 附带收口/e142 事实A）。
#[test]
fn filter_predicates_and_format_bpp() {
    // GDI 面：bpp∈{16,32} ∧ 宽≥640。
    assert!(gdi_mode_accepted(640, 16));
    assert!(gdi_mode_accepted(1920, 32));
    assert!(!gdi_mode_accepted(639, 32));
    assert!(!gdi_mode_accepted(640, 8));
    assert!(!gdi_mode_accepted(640, 24));
    // D3D 面：Format∈{0x16,0x17,0x18} ∧ 0x27f<宽（=宽≥640）。
    assert!(d3d_mode_accepted(640, 0x16));
    assert!(d3d_mode_accepted(1280, 0x18));
    assert!(!d3d_mode_accepted(639, 0x16));
    assert!(!d3d_mode_accepted(1280, 0x15));
    // bpp 映射：0x16→32 / 0x17→16 / 0x18→15。
    assert_eq!(d3d_format_bpp(0x16), Some(32));
    assert_eq!(d3d_format_bpp(0x17), Some(16));
    assert_eq!(d3d_format_bpp(0x18), Some(15));
    assert_eq!(d3d_format_bpp(0x19), None);
    // 模式记录 0x18B（六域）。
    assert_eq!(MODE_RECORD_SIZE, 0x18);
}

/// ⑩ 模式缓存 hit 换主（e142 事实D：保留 |freq−75| 更小者）。
#[test]
fn mode_cache_keep_decision() {
    assert!(!cache_hit_keeps_new(75, 75)); // 同距不换
    assert!(!cache_hit_keeps_new(74, 76)); // |1|=|1| 并列保旧
    assert!(!cache_hit_keeps_new(74, 80)); // 新 |5| > 旧 |1|，保旧
    assert!(cache_hit_keeps_new(80, 74)); // 新 |1| < 旧 |5|，换新
    assert!(!cache_hit_keeps_new(90, 60)); // |15|=|15| 并列保旧
    assert!(cache_hit_keeps_new(90, 75)); // 新 |0| < 旧 |15|，换新
}

fn rec(adapter: u32, mode_idx: u32, w: u32, h: u32, bpp: u32, freq: u32) -> ModeRecord {
    ModeRecord {
        adapter,
        mode_idx,
        w,
        h,
        bpp,
        freq,
    }
}

fn prefs(
    reswidth: u32,
    resheight: u32,
    colordepth: u32,
    refreshrate: u32,
    adapter: u32,
) -> ModePrefs {
    ModePrefs {
        reswidth,
        resheight,
        colordepth,
        refreshrate,
        adapter,
    }
}
