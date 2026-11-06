//! 单位名称悬浮（227 刀记档余量②，S4 打磨）：hover 世界实体 → 头顶显示
//! 单位名。「这是什么单位」是观战/新玩家的第一问题；货架/面板里的名字
//! （218/234）之外，战场本体此前无名可读。
//!
//! 分层（IconProbe/CastShapeProbe 第三同构）：名字数据（objdata
//! `UnitCatalog.names`，183 刀）在宿主（w3cli）读取，经 [`NameProbe`]
//! 注入——本 crate 不依赖 w3objdata。探针缺席/查无 → 回退 4CC 码文本
//! （与 HUD 格占位同口径）；rawcode 缺席（无 `EntityTypes` 下发的局）→
//! 不显示。ASCII 过滤是硬约束：内置字体 FiraMono 无 CJK 字形（211 刀
//! 先例），中文安装的名字整体不可显——取 ASCII 前缀段、空则回退码。
//!
//! 命中与 [`Scene::pick`] 同一套遮挡顺序（南压北、id 大后画）——
//! 「点到谁」与「hover 显示谁」永远一致；残影不命中（pick 内建过滤）。

use std::sync::Arc;

use bevy::prelude::*;

use super::Viewer;

/// 名字探针：rawcode（4CC 大端 u32）→ 单位名。宿主注入（w3cli render
/// 侧 `GameData::unit_catalog` 的 names 侧表）；`None` 探针 = 全部回退
/// 4CC 码文本（无 `--art` 的降级路径，美术增益不是门槛）。
pub type NameProbe = Arc<dyn Fn(u32) -> Option<String> + Send + Sync>;

/// 探针资源（缺席 = NameProbeRes(None)——回退 4CC）
#[derive(Resource, Default)]
pub(crate) struct NameProbeRes(pub Option<NameProbe>);

/// 悬浮名字的 Text 标记（全局恰一个，布线锁钉死）
#[derive(Component)]
pub(crate) struct NameTip;

/// 文本整形（纯函数）：ASCII 前缀 → trim → 24 字符截断（shop row_text
/// 同款长度）；空/查无/无探针 → 4CC 码文本。
pub(crate) fn name_text(rawcode: u32, probe: Option<&NameProbe>) -> String {
    const MAX_LEN: usize = 24;
    let code = rawcode.to_be_bytes();
    let fallback = || String::from_utf8_lossy(&code).to_string();
    let Some(probe) = probe else {
        return fallback();
    };
    match probe(rawcode) {
        Some(name) => {
            // ASCII 前缀段：CJK 名整体不可显（内置字体无字形），混名取
            // 前导 ASCII 段——空段（纯 CJK）回退码
            let ascii: String = name.chars().take_while(|c| c.is_ascii()).collect();
            let trimmed = ascii.trim();
            if trimmed.is_empty() {
                fallback()
            } else {
                trimmed.chars().take(MAX_LEN).collect()
            }
        }
        None => fallback(),
    }
}

/// 悬浮名字节点（Startup 挂载，console 背板同款独立系统）
pub(super) fn spawn_name_tip(mut commands: Commands) {
    commands.spawn((
        NameTip,
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(13.0),
            ..default()
        },
        // 暖白微金（HUD 文本族同源），下衬阴影感的对比色
        TextColor(Color::srgb(0.93, 0.90, 0.82)),
        Node {
            position_type: PositionType::Absolute,
            ..default()
        },
        Visibility::Hidden,
    ));
}

/// 每帧刷新：cursor → scene.pick → rawcode → 探针 → 文本 + 定位。
/// 光标换算与 `input.rs` 的 cursor_screen 同式（该函数在幻象视觉窗
/// 在途面，暂不公共化——公共合并归下次碰 input.rs 的刀）。
pub(super) fn refresh_name_tip(
    viewer: NonSend<Viewer>,
    windows: Query<&Window>,
    probe: Res<NameProbeRes>,
    mut tip: Query<(&mut Text, &mut Node, &mut Visibility), With<NameTip>>,
) {
    let Ok((mut text, mut node, mut vis)) = tip.single_mut() else {
        return;
    };
    let mut hide = || *vis = Visibility::Hidden;
    let Some(scene) = &viewer.scene else {
        hide();
        return;
    };
    let Some(cursor) = windows.single().ok().and_then(cursor_screen) else {
        hide();
        return;
    };
    let Some(id) = scene.pick(cursor) else {
        hide();
        return;
    };
    let Some(rawcode) = viewer.view.rawcode(id) else {
        hide();
        return;
    };
    let Some(sprite) = scene.entity(id) else {
        hide();
        return;
    };
    text.0 = name_text(rawcode, probe.0.as_ref());
    // 定位：实体头顶（屏幕坐标同源 pick；左上锚点近似居中——文本宽度
    // 每帧量一次不划算，恒左偏 60px 的近似在 13px 字号下足够贴近）
    node.left = Val::Px(sprite.screen[0] - 60.0);
    node.top = Val::Px(sprite.screen[1] - sprite.size_px * 0.5 - 22.0);
    *vis = Visibility::Visible;
}

/// 鼠标位置 → 渲染层屏幕坐标（物理像素，与 pick 命中同一空间）。
/// input::cursor_screen 同式（该函数在幻象视觉窗在途面，暂不公共化——
/// 公共合并归下次碰 input.rs 的刀）：逻辑像素 × scale_factor。
fn cursor_screen(w: &Window) -> Option<[f32; 2]> {
    let p = w.cursor_position()?;
    let s = w.scale_factor();
    Some([p.x * s, p.y * s])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn probe_of(map: &[(&[u8; 4], &str)]) -> NameProbe {
        let owned: Vec<([u8; 4], String)> = map.iter().map(|(k, v)| (**k, v.to_string())).collect();
        Arc::new(move |rc| {
            let key = rc.to_be_bytes();
            owned
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| v.clone())
        })
    }

    #[test]
    fn name_text_ascii_passthrough_and_trim() {
        let p = probe_of(&[(b"hfoo", "Footman")]);
        assert_eq!(name_text(u32::from_be_bytes(*b"hfoo"), Some(&p)), "Footman");
        // 首尾空白去掉
        let p2 = probe_of(&[(b"hfoo", "  Footman  ")]);
        assert_eq!(
            name_text(u32::from_be_bytes(*b"hfoo"), Some(&p2)),
            "Footman"
        );
    }

    #[test]
    fn name_text_truncates_at_24() {
        let long = "A".repeat(40);
        let p = probe_of(&[(b"hfoo", long.as_str())]);
        assert_eq!(
            name_text(u32::from_be_bytes(*b"hfoo"), Some(&p)),
            "A".repeat(24)
        );
    }

    #[test]
    fn name_text_ascii_prefix_of_mixed_and_cjk_falls_back() {
        // 混名：ASCII 前缀段（引擎期名字表无此形，防御口）
        let p = probe_of(&[(b"hfoo", "Lich巫妖")]);
        assert_eq!(name_text(u32::from_be_bytes(*b"hfoo"), Some(&p)), "Lich");
        // 纯 CJK（War3Patch 中文覆盖的真实形）：整体不可显 → 回退码
        assert_eq!(name_text(u32::from_be_bytes(*b"hfoo"), Some(&p)), "Lich");
        let cjk = probe_of(&[(b"Ulic", "巫妖")]);
        assert_eq!(
            name_text(u32::from_be_bytes(*b"Ulic"), Some(&cjk)),
            "Ulic",
            "纯 CJK 回退 4CC"
        );
    }

    #[test]
    fn name_text_missing_and_no_probe_fall_back_to_code() {
        let p = probe_of(&[]); // 查无
        assert_eq!(name_text(u32::from_be_bytes(*b"e002"), Some(&p)), "e002");
        // 无探针（未传 --art）
        assert_eq!(name_text(u32::from_be_bytes(*b"e002"), None), "e002");
    }

    #[test]
    fn name_tip_spawn_is_single_hidden_node() {
        let mut world = bevy::ecs::world::World::new();
        {
            let mut commands = world.commands();
            spawn_name_tip(commands.reborrow());
        }
        world.flush();
        let mut q = world.query::<(&NameTip, &Visibility)>();
        let mut found = q.iter(&world);
        let (_, vis) = found.next().expect("恰一个 NameTip");
        assert!(found.next().is_none(), "全局唯一");
        assert_eq!(*vis, Visibility::Hidden, "初始隐藏");
    }
}
