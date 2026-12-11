//! E-0307 事实④–⑥ 文件域锁（菜单取证窗 2026-12-01；纯取证，零行为码改动）：
//! **主菜单按钮列面板族（G[02]–G[06]/G[08]）在稳态不显形的根因＝逐部件帧 alpha 初值取
//! SEQS[0]（`Death`）字节，而「脏门」只在同一活动序列内比较前后帧，故初值 0 永不被修复。**
//!
//! 数据链（本档事实④，代码位置＝`crates/war3/src/render/model3d.rs`）：
//! - 初值：构造期 `frame_alpha(layer_alpha, geoset_alpha.byte_at(i, 0, 0, &[]))`——**序列号硬编码 0**、
//!   帧内时间 0；`frame_alpha(l, g) = l*g/(255*255)`。语料 GEOA 静态 alpha 全 1 ⇒ `layer_alpha=255`。
//! - 修复门（`Model3dRenderer::animate`）：`dirty = byte_at(i, active_seq, 当帧) != byte_at(i, active_seq, 前帧)`；
//!   两条取样**同序列**，GEOA 记录在序列内恒定 ⇒ `dirty=false` ⇒ 初值 0 留在 `part_colors` 缓冲。
//! - 丢弃点：片元 alpha＝`texel.a × modulation.a`，`modulation.a`＝上式初值 0 ⇒
//!   `alpha(0) <= u.alpha_ref(档 2 的 4/255≈0.0157)` ⇒ `discard`，整件零片元。
//!
//! 两条独立通道（负结论纪律）：
//! 1. **语料/初值通道**（本套件）：初值 0 的件集与「Stand 应有可见字节」的件集有交集 ⇒ 应画而未画；
//! 2. **像素通道**（`evidence/summaries/e0307-panel-alpha.txt` 登记运行期读数）：离屏逐件渲染
//!    part#0/1/9–13 出像素、part#2–8 恒 0 片元；现场客户端把 part#2 从绘制集移除，面板域差异 0.0%。
//!
//! 语料门：`testdata/WarcraftIIIFrozenThrone` 缺失＝skip-with-reason。

mod common;

use war3::model::MdlxModel;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::device::alpha_test_ref_e0234;
use war3::render::model3d::ModelMesh;
use war3::render::GeosetAlphaTable;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const RIGHT: &str = "UI\\Glues\\SpriteLayers\\Expansion\\TopRightPanel-Expansion.mdx";
/// MainMenu Stand（E-0306 事实⑭：媒体序号 5，区间 [3667,4667]）。
const SEQ_STAND: usize = 5;
const T_STAND_MS: i64 = 1000;

fn load() -> Option<MdlxModel> {
    let p = std::path::Path::new(INSTALL).join("War3Patch.mpq");
    let Ok(mut arc) = Archive::open(&p) else {
        println!("SKIP: 语料缺席（{INSTALL}）");
        return None;
    };
    let crypt = CryptTable::new();
    let bytes = arc
        .read_file(&crypt, RIGHT.as_bytes())
        .expect("读 TopRightPanel-Expansion.mdx");
    Some(war3::model::parse(&bytes).expect("MDX 解析"))
}

#[test]
fn panel_alpha_init_lock() {
    let Some(model) = load() else { return };
    let mesh = ModelMesh::build_menu(&model);
    let gat: &GeosetAlphaTable = &mesh.geoset_alpha;
    let n = mesh.parts.len();
    assert_eq!(n, 57, "TopRight 部件数（一 geoset 一部件）");

    // ── F4a 初值取样面：构造期实参 (seq=0, frame=0, 无全局钟) ──
    let init = |i: usize| gat.byte_at(i, 0, 0, &[]);
    let zero: Vec<usize> = (0..n).filter(|&i| init(i) == Some(0)).collect();
    let full: Vec<usize> = (0..n).filter(|&i| init(i) == Some(255)).collect();
    let none: Vec<usize> = (0..n).filter(|&i| init(i).is_none()).collect();
    println!("INIT zero n={} {:?}", zero.len(), zero);
    println!("INIT 255  n={} {:?}", full.len(), full);
    println!("INIT None n={} {:?}", none.len(), none);
    assert_eq!(
        zero.len(),
        46,
        "初值 0 的部件数（SEQS[0]=Death 的不可见件；另有 6 件无记录）"
    );
    assert_eq!(
        full,
        vec![0, 20, 21, 22, 23],
        "初值 255 的部件（Death 可见件）"
    );
    assert_eq!(
        none,
        vec![1, 9, 10, 11, 12, 13],
        "无 GEOA 记录（恒可见 ⇒ 初值按 255 计）"
    );
    for gi in [2usize, 3, 4, 5, 6, 8] {
        assert!(
            zero.contains(&gi),
            "面板族 G[{gi:02}] 初值 0（Death 集内不可见）"
        );
    }

    // ── F4b 稳态应有字节：Stand 记录集含面板族 ⇒ 语义上应可见 ──
    let rec5: Vec<usize> = (0..n)
        .filter(|&i| {
            gat.byte_at(i, SEQ_STAND, T_STAND_MS, &[])
                .map(|b| b > 0)
                .unwrap_or(false)
        })
        .collect();
    println!("STAND rec5 n={} {:?}", rec5.len(), rec5);
    assert_eq!(
        rec5,
        vec![0, 2, 3, 4, 5, 6, 8, 20, 21, 22, 23],
        "Stand（序号 5）记录字节 >0 的部件集"
    );
    for gi in [2usize, 3, 4, 5, 6, 8] {
        assert!(
            rec5.contains(&gi),
            "面板族 G[{gi:02}] 在 Stand 记录集内（字节 255）"
        );
    }

    // ── F4c 渲染门放行：可见度门与片元 alpha 门是两条独立判据 ──
    for gi in [2usize, 3, 4, 5, 6, 8] {
        assert!(
            gat.visible(gi, SEQ_STAND, T_STAND_MS, &[]),
            "G[{gi:02}] 过 GEOA 绘制门（可见度字节 255）——故「不显形」只能发生在片元 alpha 门"
        );
    }

    // ── F4d 丢弃阈值：档 2 的 alpha ref＝4/255，仅 alpha≈0 会被丢弃（纹理 alpha 0.47–0.73 远高于它）──
    let ref2 = alpha_test_ref_e0234(2).expect("档 2 在六档域内");
    println!("ALPHA-REF mode2 = {ref2:.6} (4/255)");
    assert!(
        (ref2 - 4.0 / 255.0).abs() < 1e-6,
        "档 2 alpha ref＝4/255（E-0234 事实 n1）"
    );
    assert!(ref2 < 0.1, "阈值远低于面板纹理实测 alpha（0.47–0.73）");

    // ── F4e 乘积为零：帧 alpha＝layer*geoa/(255*255)，初值 0 ⇒ 片元 alpha 恒 0 ⇒ discard ──
    let frame_alpha =
        |layer: u8, g: Option<u8>| f32::from(layer) * f32::from(g.unwrap_or(255)) / (255.0 * 255.0);
    for gi in [2usize, 4, 8] {
        let l = mesh.parts[gi].menu_material.layer_alpha;
        let a0 = frame_alpha(l, init(gi));
        println!(
            "FRAME-ALPHA G[{gi:02}] layer={l} init_byte={:?} -> {a0:.6}",
            init(gi)
        );
        assert_eq!(a0, 0.0, "G[{gi:02}] 构造期帧 alpha＝0（丢弃）");
    }
    // 对照：Death 可见件的初值非 0 ⇒ 片元 survives（这解释「右缘竖条与右下角饰仍在，只缺面板」）
    let a_rail = frame_alpha(mesh.parts[1].menu_material.layer_alpha, init(1));
    println!(
        "FRAME-ALPHA G[01] layer={} init_byte={:?} -> {a_rail:.6}",
        mesh.parts[1].menu_material.layer_alpha,
        init(1)
    );
    assert_eq!(a_rail, 1.0, "G[01]（无记录 ⇒ 255）帧 alpha＝1.0（可见）");
}
