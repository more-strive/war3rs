//! 按钮边框暗槽去除（2026-12-19 用户令「完全去掉按钮暗槽」·有意偏离原版渲染的登记豁免项；
//! e0223 消费注记七）。机制钉：
//! - T1 边半区双端亮短行程→两端边界渐变回填；同形行程在角半区（u≥0.5）不动；
//! - T2 长行程（> MAX_SEAM_RUN）不动（按钮深蓝体内文保留）；
//! - T3 单端亮行程不动（角片内部阴影保留——v2/v3 模拟否决形）；
//! - T4 alpha-0 texel 断行程且自身不改写；
//! - T5 真语料边框贴图（`GlueScreen-Button1-BorderedBackdropBorder.blp`）：T 带唇缘下
//!   暗槽 texel（u4，lum≈4.5）提升、深蓝体 texel（u20）与角片 texel 逐字节不变。
//! 期望值全部独立推导（亮度公式＋规则式），不取实现输出。

use war3::render::frameui::{
    strip_dark_seams_rgba, DARK_SEAM_LUM, MAX_SEAM_RUN, SEAM_BOUNDARY_LUM,
};

fn lum(px: &[u8]) -> i32 {
    (px[0] as i32 * 299 + px[1] as i32 * 587 + px[2] as i32 * 114) / 1000
}

fn px(r: u8, g: u8, b: u8, a: u8) -> [u8; 4] {
    [r, g, b, a]
}

/// T1：边半区（u<w/2）双端亮短行程＝渐变回填；同形行程在角半区原样。
#[test]
fn t1_edge_half_filled_corner_half_untouched() {
    // w=8：u<4＝边半区。texel0=亮(120)、1-2=暗(10)、3=亮(120)→回填；
    // texel4-7 同形（4=亮、5-6=暗、7=亮）但在角半区→不动。
    let mut buf: Vec<u8> = [
        px(120, 120, 120, 255),
        px(10, 12, 20, 255),
        px(10, 12, 20, 255),
        px(120, 120, 120, 255),
        px(120, 120, 120, 255),
        px(10, 12, 20, 255),
        px(10, 12, 20, 255),
        px(120, 120, 120, 255),
    ]
    .concat();
    strip_dark_seams_rgba(&mut buf, 8, 1);
    let t = |i: usize| -> [u8; 4] { buf[i * 4..i * 4 + 4].try_into().unwrap() };
    // 边半区：暗行程 1-2 被 0↔3 渐变回填（两端同色＝平铺 120）
    for i in 1..3 {
        assert_eq!(t(i), px(120, 120, 120, 255), "边半区暗槽 {i} 应被回填");
    }
    // 角半区：同形行程不动
    assert_eq!(t(5), px(10, 12, 20, 255), "角半区暗槽 5 应原样");
    assert_eq!(t(6), px(10, 12, 20, 255), "角半区暗槽 6 应原样");
}

/// T2：长行程（>MAX_SEAM_RUN）不动。
#[test]
fn t2_long_run_untouched() {
    // w=16：u<8＝边半区。texel0=亮、1-12=暗（行程 12>8）、13=亮。
    let mut texels = vec![px(120, 120, 120, 255)];
    for _ in 0..12 {
        texels.push(px(8, 10, 18, 255));
    }
    texels.push(px(120, 120, 120, 255));
    for _ in 0..2 {
        texels.push(px(90, 90, 90, 255));
    }
    let mut buf: Vec<u8> = texels.concat();
    strip_dark_seams_rgba(&mut buf, 16, 1);
    for i in 1..13 {
        let p = &buf[i * 4..i * 4 + 4];
        assert_eq!(p, &[8, 10, 18, 255], "长行程 texel {i} 应原样");
    }
}

/// T3：单端亮行程不动（角片内部阴影保留——v2/v3 模拟否决形）。
#[test]
fn t3_single_bright_end_untouched() {
    // w=8：u<4。texel0=亮(120)、1-2=暗(10)、3=暗灰(50<60 非亮边界)→无双端亮→不动。
    let mut buf: Vec<u8> = [
        px(120, 120, 120, 255),
        px(10, 12, 20, 255),
        px(10, 12, 20, 255),
        px(50, 50, 55, 255),
        px(90, 90, 90, 255),
        px(90, 90, 90, 255),
        px(90, 90, 90, 255),
        px(90, 90, 90, 255),
    ]
    .concat();
    strip_dark_seams_rgba(&mut buf, 8, 1);
    assert_eq!(&buf[4..8], &[10, 12, 20, 255], "单端亮行程 texel1 应原样");
    assert_eq!(&buf[8..12], &[10, 12, 20, 255], "单端亮行程 texel2 应原样");
}

/// T4：alpha-0 texel 断行程且自身不改写。
#[test]
fn t4_alpha0_breaks_run_and_untouched() {
    // w=8：u<4。texel0=亮、1=暗、2=alpha0(黑)、3=亮→暗行程被断成单 texel(1)，
    // 边界=0(亮)与 2(黑非亮)→无双端亮→不动；texel2 原样。
    let mut buf: Vec<u8> = [
        px(120, 120, 120, 255),
        px(10, 12, 20, 255),
        px(0, 0, 0, 0),
        px(120, 120, 120, 255),
        px(90, 90, 90, 255),
        px(90, 90, 90, 255),
        px(90, 90, 90, 255),
        px(90, 90, 90, 255),
    ]
    .concat();
    strip_dark_seams_rgba(&mut buf, 8, 1);
    assert_eq!(&buf[4..8], &[10, 12, 20, 255], "alpha0 前暗 texel 应原样");
    assert_eq!(&buf[8..12], &[0, 0, 0, 0], "alpha0 texel 应原样");
}

/// T5：真语料边框贴图——T 带唇缘下暗槽 texel 提升、深蓝体与角片 texel 逐字节不变。
#[test]
fn t5_real_corpus_border_texture() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone");
    if !root.join("War3xLocal.mpq").exists() {
        println!("SKIP: 语料根缺席");
        return;
    }
    let gamedir_str = format!("{}\\", root.canonicalize().unwrap().to_string_lossy());
    let mut chain = war3::mpq::chain::ArchiveChain::new();
    let opened = war3::loader::installroot::open_install_root_default(&gamedir_str, &mut chain)
        .expect("打开安装根");
    let gamedir = std::path::PathBuf::from(opened.root.base());
    let name = "UI\\Widgets\\Glues\\GlueScreen-Button1-BorderedBackdropBorder.blp";
    let fid = match chain.open_file(name.as_bytes(), 0, &gamedir) {
        Ok(war3::mpq::chain::OpenedFile::ArchiveHit {
            filerec: Some(fid), ..
        }) => fid,
        other => panic!("边框贴图应可读: {other:?}"),
    };
    let size = chain.files[fid].block.as_ref().unwrap().entry.real_size as usize;
    let mut raw = vec![0u8; size];
    let mut done = 0usize;
    while done < size {
        let n = chain
            .read_file_rec(fid, done as u64, &mut raw[done..])
            .expect("读段");
        if n == 0 {
            break;
        }
        done += n;
    }
    let surf = war3::assetflow::decode_blp_bytes(&raw, 0).expect("解码");
    let w = surf.width as usize;
    let h = surf.height as usize;
    let mut rgba = war3::render::rgba8_payload(&surf.pixels, 0).expect("rgba8");
    let at = |buf: &[u8], x: usize, y: usize| -> [u8; 4] {
        buf[(y * w + x) * 4..(y * w + x) * 4 + 4]
            .try_into()
            .unwrap()
    };
    let y = h / 2;
    let groove = (68usize, y); // T 带暗槽 u4（col 64+4）
    let body = (84usize, y); // T 带深蓝体 u20
    let corner = (144usize, 8); // 角半区（u≥0.5）
    let pre_groove = lum(&at(&rgba, groove.0, groove.1));
    let pre_body = at(&rgba, body.0, body.1);
    let pre_corner = at(&rgba, corner.0, corner.1);
    assert!(
        pre_groove < DARK_SEAM_LUM,
        "前置：暗槽 texel 应为暗 (lum={pre_groove})"
    );
    strip_dark_seams_rgba(&mut rgba, w, h);
    let post_groove = lum(&at(&rgba, groove.0, groove.1));
    assert!(
        post_groove > SEAM_BOUNDARY_LUM - 35,
        "暗槽 texel 应被渐变回填提升 (pre={pre_groove} post={post_groove})"
    );
    assert_eq!(
        at(&rgba, body.0, body.1),
        pre_body,
        "深蓝体 texel 应逐字节不变"
    );
    assert_eq!(
        at(&rgba, corner.0, corner.1),
        pre_corner,
        "角片 texel 应逐字节不变"
    );
    // 行程上限常量自洽钉
    assert_eq!(DARK_SEAM_LUM, 35);
    assert_eq!(SEAM_BOUNDARY_LUM, 60);
    assert_eq!(MAX_SEAM_RUN, 8);
}
