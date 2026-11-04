//! 真语料验收（R0）：安装目录里的单位模型都要能走完 chunk 目录。
//!
//! 依赖 `testdata/WarcraftIIIFrozenThrone`（不入库）；缺失时跳过。
//! 这是把"合成语料单测通过"升级为"真资产全过"的那道闸——R0 的版本号假设
//! 就是被它抓出来的：按"头里带版本"解析时，200 个真模型里 198 个失败。

use std::path::Path;

use w3assets::mdx::Mdx;
use w3mpq::Archive;

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
/// 只抽前 N 个模型：覆盖各种族/生物/建筑就够，不为跑测试把 743 个全解
const SAMPLE: usize = 150;

#[test]
fn unit_models_parse_from_real_install() {
    let dir = Path::new(GAME);
    let Ok(arc) = Archive::open(dir.join("war3.mpq")) else {
        eprintln!("跳过：无安装目录语料");
        return;
    };

    let names: Vec<String> = arc
        .file_names()
        .into_iter()
        .filter(|n| {
            let l = n.to_ascii_lowercase();
            l.starts_with("units\\") && l.ends_with(".mdx")
        })
        .take(SAMPLE)
        .collect();
    assert!(!names.is_empty(), "语料在，却一个单位模型都没列出来");

    for name in &names {
        let bytes = arc
            .read(name)
            .unwrap_or_else(|e| panic!("读 {name} 失败：{e}"));
        let mdx = Mdx::parse(&bytes).unwrap_or_else(|e| panic!("{name} 解析失败：{e}"));
        // 经典资产的口径：v800、有动画序列、有网格
        assert_eq!(mdx.version, 800, "{name} 版本应为 VERS 载荷里的 800");
        assert!(!mdx.sequences.is_empty(), "{name} 应有 SEQS");
        assert!(mdx.chunk(b"GEOS").is_some(), "{name} 应有 GEOS");
        assert_eq!(mdx.trailing, 0, "{name} chunk 目录结束后不该有残余");
    }
}
