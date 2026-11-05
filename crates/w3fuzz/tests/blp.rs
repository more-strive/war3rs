//! w3formats BLP 贴图：fuzz + 真语料解码覆盖。
//!
//! 贴图与模型一样来自不可信输入（地图自带贴图、损坏安装），`Err` 合法、panic 是 bug。
//! 后半段是覆盖率闸：合成样本只能证明"结构读得通"，只有把安装目录里的真贴图
//! 解一遍，才能证明 JPEG 熵流、调色板索引、mip 共享表这三处都成立。

mod common;

use common::{assert_no_panic, game_path, iters};
use w3formats::blp::{Blp, BlpStorage};
use w3fuzz::mutate::Mutator;
use w3mpq::Archive;

/// 每个归档取多少张：覆盖单位皮肤 / 地形 / 界面边框就够，全量 6 394 张要 55 s
const SAMPLE: usize = 200;

fn seed_texture() -> Option<Vec<u8>> {
    let arc = Archive::open(game_path().join("War3x.mpq")).ok()?;
    arc.read("Units\\Creeps\\DireWolf\\DireWolf.blp").ok()
}

#[test]
fn blp_never_panics() {
    let Some(bytes) = seed_texture() else {
        eprintln!("跳过：无安装目录语料");
        return;
    };
    for i in 0..iters(80) {
        let mut m = Mutator::new(0x424C_5000u64.wrapping_add(i as u64));
        let data = m.variant(&bytes, 6, 4096);
        assert_no_panic("blp", 0x424C_5000, i, || {
            if let Ok(blp) = Blp::parse(&data) {
                let _ = blp.decode(0);
            }
        });
    }
}

#[test]
fn textures_decode_from_real_install() {
    // 两个归档各自取样：存储变体在归档间是分区的（单位皮肤多为 JPEG，
    // 界面/图标多为调色板），只抽一个归档会得到"只覆盖半条管线"的假绿。
    let mut sampled = 0;
    let (mut jpeg, mut palette) = (0, 0);
    let mut corpus_seen = false;

    for archive in ["war3.mpq", "War3x.mpq"] {
        let Ok(arc) = Archive::open(game_path().join(archive)) else {
            continue;
        };
        corpus_seen = true;
        let all: Vec<String> = arc
            .file_names()
            .into_iter()
            .filter(|n| n.to_ascii_lowercase().ends_with(".blp"))
            .collect();
        if all.is_empty() {
            continue;
        }
        // 等距抽样而不是取前 N：归档内条目是按目录聚类的，只取前 N 会
        // 整段落在 Units\ 里（全是 JPEG），白丢掉 UI\ 那批调色板贴图。
        let step = (all.len() / SAMPLE).max(1);
        let names: Vec<&String> = all.iter().step_by(step).collect();
        sampled += names.len();

        for name in &names {
            let bytes = arc
                .read(name)
                .unwrap_or_else(|e| panic!("读 {name} 失败：{e}"));
            let blp = Blp::parse(&bytes).unwrap_or_else(|e| panic!("{name} 解析失败：{e}"));
            let tex = blp
                .decode(0)
                .unwrap_or_else(|e| panic!("{name} mip0 解码失败：{e}"));

            // 尺寸与头一致、像素数对得上（解出半张图是最隐蔽的错法）
            assert_eq!((tex.width, tex.height), (blp.width, blp.height), "{name}");
            assert_eq!(
                tex.rgba.len(),
                (tex.width * tex.height * 4) as usize,
                "{name} 像素字节数不符"
            );
            // 整张全 0 说明取错 mip 或解错平面。注意不能只查 RGB：
            // 有贴图是**纯 alpha 遮罩**（RGB 全 0、只有 A 变），例如
            // Abilities\Weapons\AvengerMissile\Ghost1Mod.blp（20 不透明 + 2028 透明）；
            // 这类图必须按加色/alpha 混合读，当成不透明贴图会渲成一块黑方块。
            assert!(
                tex.rgba
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|p| p[0] | p[1] | p[2] | p[3] != 0),
                "{name} 整张全 0，疑似解错平面"
            );
            match blp.storage {
                BlpStorage::Jpeg => jpeg += 1,
                BlpStorage::Palette => palette += 1,
            }
        }
    }

    if !corpus_seen {
        // 32 刀契约：语料缺席环境自动跳过（worktree/CI 无 testdata）
        eprintln!("跳过：无安装目录语料");
        return;
    }
    assert!(sampled > 0, "语料在，却一张贴图都没抽到");
    // 两种存储都要被抽到，否则这条测试只验了半条管线
    assert!(jpeg > 0 && palette > 0, "样本未覆盖两种存储变体");
}
