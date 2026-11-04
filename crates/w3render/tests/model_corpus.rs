//! 真语料验收（R1）：安装目录里的单位模型都要能出图，且图里真的有东西。
//!
//! 依赖 `testdata/WarcraftIIIFrozenThrone`（不入库）；缺失时跳过。
//! 断言刻意选「可机器判定」的三条：三角形数 > 0、画面非全背景、包围盒在画布内。
//! 「像不像原版」只能人眼看 PNG——所以这条测试守的是**不静默画空**，
//! 视觉比对留给 `w3cli mdx render` 生成的图（见 ART3D §4 R1）。

use std::path::Path;

use w3assets::mdx::Mdx;
use w3mpq::Archive;
use w3render::model::{render_static, ModelTexture, Options};

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
/// 抽多少个：覆盖人/兽/暗夜/不死/建筑/野怪就够了，全量 3286 个太慢
const SAMPLE: usize = 40;

#[test]
fn models_render_from_real_install() {
    let Ok(arc) = Archive::open(Path::new(GAME).join("war3.mpq")) else {
        eprintln!("跳过：无安装目录语料");
        return;
    };
    // 贴图也要读：War3x.mpq 里是 TFT 的单位皮肤
    let extra = Archive::open(Path::new(GAME).join("War3x.mpq")).ok();

    let names: Vec<String> = arc
        .file_names()
        .into_iter()
        .filter(|n| {
            let l = n.to_ascii_lowercase();
            l.starts_with("units\\") && l.ends_with(".mdx")
        })
        .collect();
    assert!(!names.is_empty(), "语料在，却一个单位模型都没列出来");
    let step = (names.len() / SAMPLE).max(1);

    let opts = Options {
        width: 128,
        height: 128,
        ..Options::default()
    };
    let mut rendered = 0;
    for name in names.iter().step_by(step) {
        let bytes = arc
            .read(name)
            .unwrap_or_else(|e| panic!("读 {name} 失败：{e}"));
        let mdx = Mdx::parse(&bytes).unwrap_or_else(|e| panic!("{name} 解析失败：{e}"));
        if mdx.geosets.is_empty() {
            continue;
        }

        // 贴图按可替换 ID 落到队色/辉光，其余按路径取；取不到的层渲染时跳过
        let mut textures = Vec::with_capacity(mdx.textures.len());
        for t in &mdx.textures {
            let path = match t.replaceable_id {
                1 => Some("ReplaceableTextures\\TeamColor\\TeamColor00.blp".to_string()),
                2 => Some("Textures\\TeamGlow00.blp".to_string()),
                _ if t.path.is_empty() => None,
                _ => Some(t.path.clone()),
            };
            let img = path.and_then(|p| {
                let raw = read_any(&arc, extra.as_ref(), &p)?;
                let blp = w3formats::blp::Blp::parse(&raw).ok()?;
                let tex = blp.decode(0).ok()?;
                Some(ModelTexture::new(tex.width, tex.height, tex.rgba))
            });
            textures.push(img);
        }

        let (img, stats) = render_static(&mdx, &textures, &opts);
        assert!(stats.triangles_drawn > 0, "{name} 一个三角形都没画");
        let bg = opts.background.to_array();
        let painted = img.rgba.chunks_exact(4).filter(|p| *p != bg).count();
        // 阈值放得很低是刻意的：有些模型（如 SammyCube）自带一张巨大的天气/云面片，
        // 取景被它撑开，本体在 128 px 画布上只剩几十像素——那是模型自带的怪东西，
        // 不是渲染错。这里只守"不是全空"。
        assert!(
            painted > 20,
            "{name} 只画了 {painted} 个像素，疑似几何或取景错"
        );
        if let Some((x0, y0, x1, y1)) = stats.bounds {
            assert!(x0 < x1 && y0 < y1, "{name} 包围盒退化：{x0}..{y1}");
            assert!(
                x1 <= opts.width && y1 <= opts.height,
                "{name} 超出画布：({x0},{y0})..({x1},{y1})"
            );
        }
        rendered += 1;
    }
    assert!(rendered >= SAMPLE / 2, "样本过少：{rendered}");
}

fn read_any(arc: &Archive, extra: Option<&Archive>, name: &str) -> Option<Vec<u8>> {
    let name = name.replace('/', "\\");
    extra
        .and_then(|a| a.read(&name).ok())
        .or_else(|| arc.read(&name).ok())
}
