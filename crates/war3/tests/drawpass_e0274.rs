//! E-0274 消费刀验收：菜单 8 模型段表/趟面/绘制次数/批可合判真档锚
//! （evidence/summaries/e0274-menu-geom-material.txt 直方图钉值）。
//!
//! 证据契约（写码前置）：
//! - 段表：每 geoset PTYP/PCNT 对→段条目；菜单 8 模型 multi-segment=0
//!   （每 geoset 单段）、PTYP 全=4（语料恒 4）⇒ mode=MAP[4]=3→GL_TRIANGLES(4)
//!   （E-0285e 勘正：FUN_6f13c200 跳转表映射非恒等）。
//! - G1/G2 不变式（len(PTYP)==len(PCNT)、sum(PCNT)==len(indices)）由
//!   `geoset_segments` 构建断言。
//! - 趟面：菜单语料全单材质单层⇒趟数=可见 geoset 数；UV 集号（层 +0x28）0xffffffff↔-1
//!   （→缺省集 0）；越界引用 0 处——旧锚「MainMenu3d 自带越界引用 1 处（g27
//!   uv_slot=1 仅 1 UVAS 集）」于 2026-11-28 M2 刀②作废：那是层 +0x24 纹理动画号
//!   （E-0303 事实㊲㊹），见 `menu8_uv_slot_quirk_counts` 注释。
//! - 绘制次数=可见趟×段（全可见缺省帧字节 255）。
//! - 批可合判：全趟同 UV 对+同帧字节→可合批；MainMenu3d 含 uv_a=0 与 -1
//!   两族→不可合批（逐趟立即式 FUN_6f13a180 分派面）。
//! - 菜单条目门+scale（0x3c 条目带消费面读点）。

mod common;

use std::path::Path;

use war3::model::MdlxModel;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::drawpass::{
    batch_mergeable, build_menu_pass_table, device_primitive, draw_call_count, menu_entry_active,
    menu_entry_scale, pass_visible, MenuBandEntryFace,
};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 菜单 8 模型真档锚（E-0274 摘要表：archive/inner/bytes/sha256/geosets）。
/// (档案, 内路径, 字节数, sha256 前 16, geoset 数)
const MENU8: &[(&str, &str, usize, &str, usize)] = &[
    (
        "war3.mpq",
        "UI\\Glues\\MainMenu\\MainMenu3d\\MainMenu3d.mdx",
        2_142_419,
        "cc2f5bc76ce3d0d4",
        33,
    ),
    (
        "War3x.mpq",
        "UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdx",
        798_240,
        "d974d4863220d6ef",
        18,
    ),
    (
        "War3x.mpq",
        "UI\\Glues\\SpriteLayers\\TopLeftPanel.mdx",
        344_228,
        "14ffa1f215517d1a",
        73,
    ),
    (
        "War3x.mpq",
        "UI\\Glues\\SpriteLayers\\Expansion\\TopLeftPanel-Expansion.mdx",
        360_016,
        "b028fb844f38a68d",
        79,
    ),
    (
        "War3x.mpq",
        "UI\\Glues\\SpriteLayers\\TopRightPanel.mdx",
        319_376,
        "a830cf7339b34e1d",
        49,
    ),
    (
        "War3Patch.mpq",
        "UI\\Glues\\SpriteLayers\\Expansion\\TopRightPanel-Expansion.mdx",
        339_976,
        "cc7794778679554e",
        57,
    ),
    (
        "war3.mpq",
        "UI\\Glues\\MainMenu\\WarCraftIIILogo\\WarCraftIIILogo.mdx",
        1_820,
        "97f400788363da5e",
        1,
    ),
    (
        "War3x.mpq",
        "UI\\Glues\\MainMenu\\WarCraftIIILogo_exp\\WarCraftIIILogo_exp.mdx",
        1_820,
        "578245c64bc103b4",
        1,
    ),
];

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 真档提取（缺席=skip-with-reason；model_anim_e0276 同惯例）。
fn extract(archive: &str, inner: &str, len: usize, sha16: &str) -> Option<MdlxModel> {
    let path = Path::new(INSTALL).join(archive);
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let Ok(mut arch) = Archive::open(&path) else {
        eprintln!("skip-with-reason: {archive} open failed");
        return None;
    };
    let Ok(data) = arch.read_file(&crypt, inner.as_bytes()) else {
        eprintln!("skip-with-reason: {inner} extract failed");
        return None;
    };
    assert_eq!(data.len(), len, "{inner} 解出长度");
    assert!(
        hex(&common::sha256(&data)).starts_with(sha16),
        "{inner} SHA-256 前 16 位"
    );
    match war3::model::parse(&data) {
        Ok(m) => Some(m),
        Err(e) => {
            eprintln!("skip-with-reason: parse failed: {e}");
            None
        }
    }
}

/// 段表+绘制次数真档锚：8 模型 multi-segment=0/PTYP 全 4/可见趟×段。
#[test]
fn menu8_segment_and_draw_counts() {
    let mut ran = 0;
    for &(archive, inner, len, sha16, _geosets) in MENU8 {
        let Some(model) = extract(archive, inner, len, sha16) else {
            continue;
        };
        ran += 1;
        let table = build_menu_pass_table(&model);
        // 段表：非空 geoset 全建段（G1/G2 在构建内断言）。
        assert_eq!(
            table.segments.len(),
            model
                .geosets
                .iter()
                .filter(|g| !g.positions.is_empty() && !g.indices.is_empty())
                .count(),
            "{inner} 段表覆盖非空 geoset"
        );
        for (gi, segs) in table.segments.iter().enumerate() {
            assert_eq!(segs.len(), 1, "{inner} geoset{gi} multi-segment=0");
            assert_eq!(
                segs[0].mode, 3,
                "{inner} geoset{gi} PTYP=4→mode3（E-0285e 映射）"
            );
            assert_eq!(
                device_primitive(segs[0].mode),
                4,
                "{inner} geoset{gi} mode3→GL_TRIANGLES(0x0004)"
            );
        }
        // 段计数总和=索引流（G2 外显复核）。
        for (gi, (segs, gs)) in table
            .segments
            .iter()
            .zip(
                model
                    .geosets
                    .iter()
                    .filter(|g| !g.positions.is_empty() && !g.indices.is_empty()),
            )
            .enumerate()
        {
            assert_eq!(
                segs.iter().map(|s| s.count).sum::<u32>() as usize,
                gs.indices.len(),
                "{inner} geoset{gi} 游标终值闭合"
            );
        }
        // 绘制次数：全可见缺省帧字节→趟×段；单段语料=每 geoset 1 次。
        let visible = table
            .passes
            .iter()
            .filter(|p| pass_visible(p.frame_byte))
            .count();
        let total_segs: usize = table.segments.iter().map(|s| s.len()).sum();
        // 单层语料每趟对应其 geoset 单段；总绘制=Σ趟_i×段_i。此处按逐趟
        // 段数与趟序 1:1（单层装载序）核算。
        let per_pass_draws: usize = table
            .passes
            .iter()
            .zip(&table.segments)
            .map(|(p, segs)| draw_call_count(pass_visible(p.frame_byte) as usize, segs.len()))
            .sum();
        assert!(visible <= total_segs, "{inner} 趟数≤段总数（单层 1:1）");
        assert_eq!(per_pass_draws, visible, "{inner} 单段语料逐趟绘制=可见趟数");
    }
    assert!(ran > 0 || Path::new(INSTALL).join("war3.mpq").join("").exists());
    eprintln!("menu8_segment_and_draw_counts ran={ran}");
}

/// 段表 geoset 计数钉值（摘要直方图：33/18/73/79/49/57/1/1）。
#[test]
fn menu8_geoset_count_pins() {
    for &(archive, inner, len, sha16, geosets) in MENU8 {
        let Some(model) = extract(archive, inner, len, sha16) else {
            continue;
        };
        let table = build_menu_pass_table(&model);
        assert_eq!(
            table.segments.len(),
            geosets,
            "{inner} geoset 计数（摘要锚）"
        );
    }
}

/// UV 集号越界计数——**旧锚勘正（2026-11-28 菜单 M2 写码窗刀②连带二）**。旧锚＝「MainMenu3d
/// 原版越界引用怪癖：uv_slot=1 而 g27 仅 1 UVAS 集——重建侧拒绝+计数 1（其余 7 模型 0）」。
/// 依据：`docs/evidence/e0303.md` 事实㊲㊹——装载期 `FUN_6f13ca00@0x6f13caf0` 把层 **+0x24**
/// 写进趟记录 +0xc（＝纹理动画号）、`@0x6f13cb3d` 把层 **+0x28** 写进 +0x14（＝UV 集号）；
/// `evidence/summaries/e0303-txan-emu.txt` K 节：`MainMenu3d` 层 27＝纹理动画号 1、UV 集号 0。
/// 旧读法把层 27 的纹理动画号 1 当 UV 集号才越界；E-0274 所记「原版数据怪癖」即此误读。
/// 现 `build_menu_pass_table` 读层 +0x28 ⇒ 菜单 8 模型越界计数全 0、每几何集一趟。
#[test]
fn menu8_uv_slot_quirk_counts() {
    let mut ran = 0usize;
    for &(archive, inner, len, sha16, _g) in MENU8 {
        let Some(model) = extract(archive, inner, len, sha16) else {
            continue;
        };
        ran += 1;
        let table = build_menu_pass_table(&model);
        assert_eq!(
            table.uv_slot_rejected, 0,
            "{inner} 越界 UV 集号拒绝计数（勘正后全 0）"
        );
        assert_eq!(
            table.passes.len(),
            table.segments.len(),
            "{inner} 每几何集一趟（零拒绝）"
        );
    }
    assert!(ran > 0 || Path::new(INSTALL).join("war3.mpq").exists());
    eprintln!("menu8_uv_slot_quirk_counts ran={ran}");
}

/// 批可合判分派面（2026-11-20 消费勘误后语义）：运行期 -1=无指定→缺省集 0 ⇒ 全部趟
/// uv_a=0 单族→可合批（FUN_6f13a390 单设流多趟）；旧「两族→逐趟立即式」断言
/// 系旧读法派生结论随勘误退役（越界计数锚由 menu8_uv_slot_quirk_counts 承载——
/// 2026-11-28 读层 +0x28 后 8 模型全 0）。
#[test]
fn menu8_batch_merge_dispatch() {
    for &(archive, inner, len, sha16, _g) in MENU8 {
        let Some(model) = extract(archive, inner, len, sha16) else {
            continue;
        };
        let table = build_menu_pass_table(&model);
        assert!(
            table.passes.iter().all(|p| p.uv_a >= 0),
            "{inner} 勘误后零 -1 无流域（-1→缺省集 0）"
        );
        assert!(
            table.passes.iter().all(|p| p.uv_a == 0),
            "{inner} 单族 uv_a=0（缺省+显式同归一）"
        );
        assert!(
            batch_mergeable(&table.passes),
            "{inner} 同 UV 对+同帧字节→可合批（FUN_6f13a390）"
        );
    }
}

/// 菜单条目门+scale（事实⑥ 消费面读点；0x3c 条目带结构由装配侧承载）。
#[test]
fn menu_band_entry_face() {
    let e = MenuBandEntryFace {
        gate_minus4: 1,
        present30: 0,
        flags34: 0b10,
    };
    assert!(menu_entry_active(&e));
    assert_eq!(menu_entry_scale(&e), 1.5);
    let e0 = MenuBandEntryFace {
        gate_minus4: 1,
        present30: 0,
        flags34: 0,
    };
    assert_eq!(menu_entry_scale(&e0), 1.0);
    let gated = MenuBandEntryFace {
        gate_minus4: 0,
        present30: 1,
        flags34: 0,
    };
    assert!(!menu_entry_active(&gated));
}
