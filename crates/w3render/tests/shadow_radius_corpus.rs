//! 单位影半径的语料事实锁（R5.9）。
//!
//! `w3cli/src/render3d.rs` 的 `UNIT_SHADOW = 34.0` 是 R3 进单位时定的「固定圆盘」，
//! 当初的观察是「步兵和英雄的投影在观感上一样大，按包围盒算反而会让英雄影子
//! 大得离谱」。本测试把那句话变成可核对的数字：把 `units\*.mdx` 全部 409 个
//! 有几何的模型按**与装饰物完全相同的口径**（所有 geoset 全部顶点的
//! `max(宽, 高) * 0.5`）算一遍半径，看 34 落在哪个位置。
//!
//! 结论（2026-11-06，war3.mpq）：p10 55.3 / p25 74.0 / 中位 108.4 / p75 154.4 /
//! p90 213.9 / max 1406.2，**34 只覆盖 3.7%（394/409 的模型半径 > 34）**。
//! 也就是说固定 34 不是「大家都这么大」，而是「只有最小的 4% 这么大」。
//!
//! 本测试只锁**语料分布**这个事实，不锁渲染选择——固定圆盘是否要改成按模型
//! 缩放，需要真机截图对照（ART3D §R4.4 记档的推翻条件）。锁住的用途是：这个
//! 偏差不会被下一次「看起来差不多」重新忘掉。

use std::path::Path;

use w3assets::mdx::Mdx;
use w3mpq::Archive;

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";

/// 与 `w3cli/src/terrain3d.rs` 装饰物影半径同口径：`max(宽, 高) * 0.5`，下限 4
fn shadow_radius(mdx: &Mdx) -> Option<f32> {
    let mut lo = [f32::INFINITY; 2];
    let mut hi = [f32::NEG_INFINITY; 2];
    for g in &mdx.geosets {
        for v in &g.vertices {
            lo[0] = lo[0].min(v[0]);
            lo[1] = lo[1].min(v[1]);
            hi[0] = hi[0].max(v[0]);
            hi[1] = hi[1].max(v[1]);
        }
    }
    (lo[0] <= hi[0]).then(|| ((hi[0] - lo[0]).max(hi[1] - lo[1]) * 0.5).max(4.0))
}

#[test]
fn unit_model_shadow_radii_from_real_install() {
    let Ok(arc) = Archive::open(Path::new(GAME).join("war3.mpq")) else {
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
        .collect();

    let mut by_name: Vec<(String, f32)> = Vec::new();
    let mut radii: Vec<f32> = Vec::new();
    for name in &names {
        let Ok(bytes) = arc.read(name) else { continue };
        let Ok(mdx) = Mdx::parse(&bytes) else {
            continue;
        };
        if let Some(r) = shadow_radius(&mdx) {
            radii.push(r);
            by_name.push((name.to_ascii_lowercase(), r));
        }
    }
    radii.sort_by(f32::total_cmp);
    let n = radii.len();
    assert!(
        n >= 400,
        "有几何的单位模型只剩 {n} 个（语料缩水或路径变了）"
    );

    let at = |q: f32| radii[(((n as f32 - 1.0) * q).round() as usize).min(n - 1)];
    let median = at(0.50);
    let p25 = at(0.25);
    let under = radii.iter().filter(|r| **r <= 34.0).count();
    let below_pct = under as f32 / n as f32 * 100.0;

    eprintln!(
        "单位模型 {n} 个；p25 {p25:.1} / 中位 {median:.1} / p75 {:.1} / max {:.1}；\
         UNIT_SHADOW=34 覆盖 {below_pct:.1}%（{under}/{n}）",
        at(0.75),
        at(1.0)
    );

    // 这三条是「34 不合适」的机器可判定形式——不是「应该改成多少」
    assert!(
        median > 90.0,
        "单位模型中位影半径只有 {median:.1}，语料口径可能变了"
    );
    assert!(p25 > 60.0, "p25 影半径 {p25:.1}，与 34 的差距不该这么小");
    assert!(
        below_pct < 10.0,
        "34 覆盖率 {}%（{under}/{n}）——若这数变大，说明单位模型整体变小或口径改了",
        below_pct
    );

    // 常见对局单位的量级：这三条是给人看的锚，也是「34 = 步兵的一半」这个
    // 结论的直接证据（步兵 65、英雄 127——固定 34 让英雄影子只有应有大小的 27%）
    for (needle, lo, hi) in [
        ("human\\footman\\footman.mdx", 50.0, 80.0),
        ("undead\\ghoul\\ghoul.mdx", 60.0, 95.0),
        ("human\\heropaladin\\heropaladin.mdx", 100.0, 150.0),
    ] {
        let Some(r) = by_name
            .iter()
            .find(|(n, _)| n.ends_with(needle))
            .map(|(_, r)| *r)
        else {
            continue;
        };
        assert!(
            (lo..=hi).contains(&r),
            "{needle} 影半径 {r:.1} 不在 {lo}..{hi}（模型改版或包围盒口径变了）"
        );
    }
}
