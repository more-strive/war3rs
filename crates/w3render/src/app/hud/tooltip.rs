//! 技能 tooltip 面板（242 刀 UI 面自 `hud.rs` 迁入 + 本刀富文本半边）。
//!
//! 文本结构 = Bevy 0.19 富文本模型：首行/次行两个文本父节点（基文本恒空），
//! 各挂**固定池**的 [`TextSpan`] 子实体（依次追加、各自 [`TextColor`]）。
//! 刷新时按 WC3 色码标记切段写入池位，空余池位清空（空 span 零布局参与）——
//! 池化避免逐 hover 帧的结构性增删实体。
//!
//! # 色码语义（实证边界）
//!
//! 只解析两种标记（238 刀值形态定案：`|cffffcc00` 热键高亮实证在册）：
//! - `|cAARRGGBB`：8 位 hex（**alpha 首位**，大小写不敏感）起色；
//! - `|r`：复位到基色（色码对的复位语义）。
//!
//! malformed（`|c` 后非 8 位 hex）与其余 `|` 一律**字面渲染**——引擎
//! permissive 口径。`|n` 换行标记与 `<码,DataX>` 占位符在 238 锁定的
//! 语料样本中未出现：字面回退记档，占位符替换归桥侧数据面另刀。

use std::sync::Arc;

use bevy::prelude::*;
use bevy::ui::BorderColor;

use super::super::Viewer;
use super::{HudSlot, BAR_HEIGHT};

use crate::input::HudKey;

/// 物品悬停文本（270 消费半边）：name + 悬停说明（DotA 键迁移定案——
/// 悬停文本在 `Description=`，264 数据面）。纯 String——本 crate 无
/// objdata 依赖，抽取与查表在宿主外（探针纪律）
#[derive(Debug, Clone)]
pub struct ItemTip {
    pub name: String,
    pub description: String,
}

/// 物品文本探针：4CC → [`ItemText`]。宿主（w3cli render 侧）从
/// `GameData::item_strings()` 快照注入；`None`（未传 `--art`/装载失败）=
/// 物品格 hover 回退 4CC（IconProbe 同款降级）
pub type ItemTextProbe = Arc<dyn Fn(i32) -> Option<ItemTip> + Send + Sync>;

/// 探针资源（LinkProbeRes 同构：注入过才消费）
#[derive(Resource)]
pub(crate) struct ItemTextProbeRes(pub(crate) ItemTextProbe);

/// tooltip 面板根（显示/隐藏由 [`refresh_tooltip`] 控制）
#[derive(Component)]
pub(crate) struct TooltipPanel;

/// tooltip 首行（技能名 + 热键；`AbilityTexts` 册缺席 = 4CC 回退）
#[derive(Component)]
pub(crate) struct TooltipTitle;

/// tooltip 次行（Ubertip 说明；色码切段富文本渲染）
#[derive(Component)]
pub(crate) struct TooltipBody;

/// 首行标题基色（暖金——与 242 面板同值）
const TITLE_COLOR: Color = Color::srgb(0.95, 0.88, 0.65);

/// 次行说明基色（浅灰——与 242 面板同值）
const BODY_COLOR: Color = Color::srgb(0.85, 0.85, 0.80);

/// 首行 span 池深（名称几乎无色码，8 位绰绰有余）
const TITLE_SPAN_POOL: usize = 8;

/// 次行 span 池深（tip+ubertip 合体，真实样本 ≤8 对色码 → ≤16 段；24 留余量）
const BODY_SPAN_POOL: usize = 24;

/// 生成 tooltip 面板（setup 一次；初始隐藏）。贴 HUD 上方左侧——
/// 跟随鼠标涉及逐帧钳位与层级，固定锚简化（ hover 判定在格上，
/// 位置语义等价）
pub(crate) fn spawn_tooltip(commands: &mut Commands) {
    commands
        .spawn((
            TooltipPanel,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(16.0),
                bottom: Val::Px(BAR_HEIGHT + 8.0),
                max_width: Val::Px(420.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.0),
                padding: UiRect::all(Val::Px(8.0)),
                border: UiRect::all(Val::Px(1.5)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.05, 0.07, 0.94)),
            BorderColor::all(Color::srgba(0.78, 0.68, 0.42, 0.85)),
        ))
        .with_children(|panel| {
            panel
                .spawn((
                    TooltipTitle,
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(TITLE_COLOR),
                ))
                .with_children(|title| {
                    for _ in 0..TITLE_SPAN_POOL {
                        title.spawn((
                            TextSpan::new(""),
                            TextFont {
                                font_size: FontSize::Px(14.0),
                                ..default()
                            },
                            TextColor(TITLE_COLOR),
                        ));
                    }
                });
            panel
                .spawn((
                    TooltipBody,
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(12.0),
                        ..default()
                    },
                    TextColor(BODY_COLOR),
                ))
                .with_children(|body| {
                    for _ in 0..BODY_SPAN_POOL {
                        body.spawn((
                            TextSpan::new(""),
                            TextFont {
                                font_size: FontSize::Px(12.0),
                                ..default()
                            },
                            TextColor(BODY_COLOR),
                        ));
                    }
                });
        });
}

/// hover 检测 + tooltip 刷新（每帧）：光标在技能格上（S4 窗 HudSlot
/// 命中数学复用）→ 查 `ClientView.ability_texts`（240 下行册）→
/// 显示 name/tip/ubertip；册缺席（238 前行为/合成局）回退 4CC；
/// 离格/无面板隐藏。物品格同 hover 语义（items 面无文本册——只回退）。
/// 文本 = 色码切段写入 span 池（末态缓存：内容不变不重写——隐藏态
/// 零文本变更检测开销）
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(crate) fn refresh_tooltip(
    viewer: NonSend<Viewer>,
    windows: Query<&Window>,
    items: Option<Res<ItemTextProbeRes>>,
    slots: Query<(&HudSlot, &ComputedNode, &UiGlobalTransform)>,
    mut panel_q: Query<&mut Node, With<TooltipPanel>>,
    title_q: Query<Entity, (With<TooltipTitle>, Without<TooltipBody>)>,
    body_q: Query<Entity, (With<TooltipBody>, Without<TooltipTitle>)>,
    children_q: Query<&Children>,
    mut span_q: Query<(&mut TextSpan, &mut TextColor)>,
    mut last: Local<(Option<String>, Option<String>)>,
) {
    let Ok(window) = windows.single() else { return };
    let mut show: Option<String> = None;
    if let (Some(cursor), Some(panel)) = (window.cursor_position(), viewer.view.panel.as_ref()) {
        for (slot, node, transform) in slots.iter() {
            // S4 窗同款命中口径（物理像素真布局判定）
            if !node.contains_point(*transform, cursor) {
                continue;
            }
            match slot.0 {
                HudKey::Ability(i) => {
                    let Some(&(_, lv)) = panel.abilities.get(usize::from(i)) else {
                        continue;
                    };
                    if lv == 0 {
                        continue; // 未学格不 hover（禁用态无说明）
                    }
                    let code = &panel.abilities[usize::from(i)].0;
                    let b = code.to_be_bytes();
                    let c4 = String::from_utf8_lossy(&b).trim().to_string();
                    show = match viewer.view.ability_texts.get(&(*code, lv)) {
                        Some(e) if !e.name.is_empty() => {
                            // 首行 = 名 + 热键（S6 依赖#3 消费腿；原版
                            // tooltip 同款「名 (键)」形——热键缺席如实不显）
                            let key = if e.hotkey.is_empty() {
                                String::new()
                            } else {
                                format!(" [{}]", e.hotkey)
                            };
                            let head = format!("{}{key}, lv {}", e.name, lv);
                            match (!e.tip.is_empty(), !e.ubertip.is_empty()) {
                                (true, true) => Some(format!("{head}\n{}\n{}", e.tip, e.ubertip)),
                                (true, false) => Some(format!("{head}\n{}", e.tip)),
                                _ => Some(head),
                            }
                        }
                        _ => Some(format!("{c4}, lv {lv}")),
                    };
                    break;
                }
                // 物品格（270 消费半边）：panel.items 按 slot 匹配 → 探针 →
                // 标题名（充能附 ×N）/正文说明；探针缺席或查无回退 4CC
                HudKey::Item(i) => {
                    let Some(&(_, code, charges)) = panel.items.iter().find(|(sl, _, _)| *sl == i)
                    else {
                        continue;
                    };
                    let c4 = String::from_utf8_lossy(&code.to_be_bytes())
                        .trim()
                        .to_string();
                    let probed = items.as_deref().and_then(|p| (p.0)(code));
                    show = match probed {
                        Some(t) if !t.name.is_empty() => {
                            let head = if charges > 0 {
                                format!("{} ×{charges}", t.name)
                            } else {
                                t.name
                            };
                            (!t.description.is_empty())
                                .then(|| format!("{head}\n{}", t.description))
                                .or(Some(head))
                        }
                        _ => Some(c4),
                    };
                    break;
                }
            }
        }
    }
    if let Ok(mut n) = panel_q.single_mut() {
        n.display = if show.is_some() {
            Display::Flex
        } else {
            Display::None
        };
    }
    let (title, body) = match show.as_deref().and_then(|s| s.split_once('\n')) {
        Some((t, rest)) => (t.to_string(), rest.to_string()),
        None => (show.clone().unwrap_or_default(), String::new()),
    };
    let changed =
        last.0.as_deref() != Some(title.as_str()) || last.1.as_deref() != Some(body.as_str());
    if !changed {
        return;
    }
    if let Ok(ent) = title_q.single() {
        write_spans(
            ent,
            &title,
            TITLE_COLOR,
            TITLE_SPAN_POOL,
            &children_q,
            &mut span_q,
        );
    }
    if let Ok(ent) = body_q.single() {
        write_spans(
            ent,
            &body,
            BODY_COLOR,
            BODY_SPAN_POOL,
            &children_q,
            &mut span_q,
        );
    }
    *last = (Some(title), Some(body));
}

/// 把一段原文按 WC3 色码标记切段写入池位：第 i 个池位 = 第 i 段
/// （文本 + 色），无段可写的池位清空（空 span 零布局参与）
fn write_spans(
    parent: Entity,
    raw: &str,
    base: Color,
    pool: usize,
    children_q: &Query<&Children>,
    span_q: &mut Query<(&mut TextSpan, &mut TextColor)>,
) {
    let segs = fit_to_pool(parse_color_segments(raw, base), pool);
    let Ok(children) = children_q.get(parent) else {
        return;
    };
    for (i, child) in children.iter().enumerate() {
        let Ok((mut span, mut color)) = span_q.get_mut(child) else {
            continue;
        };
        match segs.get(i) {
            Some((text, c)) => {
                span.0 = text.clone();
                color.0 = *c;
            }
            None => span.0.clear(),
        }
    }
}

/// 段数压进池深：尾部溢出段的**文本**并入末段（保文本完整——截断会丢
/// 占位符/内容；尾段各自的颜色随之扁平化）。池深内真实样本远不触发
fn fit_to_pool(mut segs: Vec<(String, Color)>, pool: usize) -> Vec<(String, Color)> {
    if segs.len() <= pool {
        return segs;
    }
    let tail: Vec<String> = segs.drain(pool..).map(|(t, _)| t).collect();
    if let Some(last) = segs.last_mut() {
        for t in tail {
            last.0.push_str(&t);
        }
    }
    segs
}

/// WC3 色码标记切段：`|cAARRGGBB` 起色（alpha 首位、hex 大小写不敏感）、
/// `|r` 复位到 `base`；malformed 与其余 `|` 字面保留。恒返回 ≥1 段
/// （空段并入相邻，不产零宽段）；切片只落在 `|`（ASCII）边界，多字节
/// 文本原样保真
pub(crate) fn parse_color_segments(raw: &str, base: Color) -> Vec<(String, Color)> {
    let b = raw.as_bytes();
    let mut out: Vec<(String, Color)> = Vec::new();
    let mut seg_start = 0usize;
    let mut color = base;
    let mut i = 0usize;
    while i < b.len() {
        if b[i] == b'|' {
            let tag = b.get(i + 1).copied().unwrap_or(0).to_ascii_lowercase();
            if tag == b'c'
                && i + 10 <= b.len()
                && b[i + 2..i + 10].iter().all(u8::is_ascii_hexdigit)
            {
                let hex = &raw[i + 2..i + 10];
                // AARRGGBB——alpha 在首位（|cffffcc00 = 不透明金黄）
                let a = u8::from_str_radix(&hex[0..2], 16).unwrap_or(255);
                let r = u8::from_str_radix(&hex[2..4], 16).unwrap_or(255);
                let g = u8::from_str_radix(&hex[4..6], 16).unwrap_or(255);
                let bl = u8::from_str_radix(&hex[6..8], 16).unwrap_or(255);
                if seg_start < i {
                    out.push((raw[seg_start..i].to_string(), color));
                }
                color = Color::srgba(
                    f32::from(r) / 255.0,
                    f32::from(g) / 255.0,
                    f32::from(bl) / 255.0,
                    f32::from(a) / 255.0,
                );
                i += 10;
                seg_start = i;
                continue;
            }
            if tag == b'r' {
                if seg_start < i {
                    out.push((raw[seg_start..i].to_string(), color));
                }
                color = base;
                i += 2;
                seg_start = i;
                continue;
            }
        }
        // 非 ASCII 边界安全：按 UTF-8 字符宽度推进（切片只落 ASCII 边界）
        let rest = &raw[i..];
        i += rest.chars().next().map_or(1, char::len_utf8);
    }
    if seg_start < raw.len() || out.is_empty() {
        out.push((raw[seg_start..].to_string(), color));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Color {
        Color::srgb(0.85, 0.85, 0.80)
    }

    /// 期望色构造与解析器同径（hex 对 / 255.0）——位级可比
    fn seg_color(a: u8, r: u8, g: u8, b: u8) -> Color {
        Color::srgba(
            f32::from(r) / 255.0,
            f32::from(g) / 255.0,
            f32::from(b) / 255.0,
            f32::from(a) / 255.0,
        )
    }

    #[test]
    fn plain_text_is_single_default_segment() {
        let segs = parse_color_segments("Nether Blast", base());
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].0, "Nether Blast");
        assert_eq!(segs[0].1, base());
    }

    #[test]
    fn color_code_opens_and_r_resets() {
        // 238 实证形：|cffffcc00 热键高亮 + |r 复位（alpha 首位）
        let segs = parse_color_segments("|cffffcc00Nether|r Blast", base());
        assert_eq!(segs.len(), 2);
        assert_eq!(segs[0].0, "Nether");
        assert_eq!(segs[0].1, seg_color(0xff, 0xff, 0xcc, 0x00));
        assert_eq!(segs[1].0, " Blast");
        assert_eq!(segs[1].1, base());
    }

    #[test]
    fn alpha_is_the_leading_pair() {
        let segs = parse_color_segments("|c80ff0000X", base());
        assert_eq!(segs[0].1, seg_color(0x80, 0xff, 0x00, 0x00));
    }

    #[test]
    fn tags_are_case_insensitive() {
        let segs = parse_color_segments("|CFFFFCC00A|R", base());
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].0, "A");
        assert_eq!(segs[0].1, seg_color(0xff, 0xff, 0xcc, 0x00));
    }

    #[test]
    fn malformed_code_renders_literally() {
        // |c 后非 8 位 hex：整个标记字面保留（引擎 permissive 口径）
        let segs = parse_color_segments("|c12 short", base());
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].0, "|c12 short");
        let segs = parse_color_segments("|czz112233x", base());
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].0, "|czz112233x");
        // 孤 | 与未知标记同样字面
        let segs = parse_color_segments("a|b|r", base());
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].0, "a|b");
    }

    #[test]
    fn unterminated_color_runs_to_end() {
        let segs = parse_color_segments("a|cffffcc00b", base());
        assert_eq!(segs.len(), 2);
        assert_eq!(segs[1].0, "b");
        assert_eq!(segs[1].1, seg_color(0xff, 0xff, 0xcc, 0x00));
    }

    #[test]
    fn multibyte_text_stays_intact() {
        // 切段只落在 ASCII | 边界——CJK 字节不得撕裂（默认字体无 CJK
        // 字形是渲染面的事，解析层保字节序完整）
        let segs = parse_color_segments("暴雪|cffffcc00B|r末", base());
        assert_eq!(segs.len(), 3);
        assert_eq!(segs[0].0, "暴雪");
        assert_eq!(segs[1].0, "B");
        assert_eq!(segs[2].0, "末");
    }

    #[test]
    fn empty_input_and_tagonly_input_normalize_to_one_segment() {
        let segs = parse_color_segments("", base());
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].0, "");
        // 纯标记无正文：段集合空 → 归一单空段（池全清空的等价面）
        let segs = parse_color_segments("|cffffcc00|r", base());
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].0, "");
    }

    #[test]
    fn fit_to_pool_merges_tail_without_text_loss() {
        let mk = |s: &str| (s.to_string(), base());
        let segs: Vec<_> = ["a", "b", "c", "d"].iter().map(|s| mk(s)).collect();
        let fit = fit_to_pool(segs, 2);
        assert_eq!(fit.len(), 2);
        assert_eq!(fit[0].0, "a");
        assert_eq!(fit[1].0, "bcd", "溢出尾段文本并入末段（颜色扁平化记档）");
        // 池内不触发
        let segs: Vec<_> = ["a", "b"].iter().map(|s| mk(s)).collect();
        assert_eq!(fit_to_pool(segs, 2).len(), 2);
    }

    /// 布线锁：面板一次生成后首行/次行各挂固定池 span 子实体，初值空、
    /// 色即基色（池化语义——刷新只写值不增删实体）
    #[test]
    fn tooltip_panel_spawns_span_pools() {
        let mut world = bevy::ecs::world::World::new();
        {
            let mut commands = world.commands();
            spawn_tooltip(&mut commands);
        }
        world.flush();
        assert_eq!(world.query::<&TooltipPanel>().iter(&world).count(), 1);
        let title = world
            .query::<(&TooltipTitle, &Children)>()
            .iter(&world)
            .map(|(_, c)| c.len())
            .collect::<Vec<_>>();
        assert_eq!(
            title,
            vec![TITLE_SPAN_POOL],
            "首行池 = {TITLE_SPAN_POOL} span"
        );
        let body = world
            .query::<(&TooltipBody, &Children)>()
            .iter(&world)
            .map(|(_, c)| c.len())
            .collect::<Vec<_>>();
        assert_eq!(body, vec![BODY_SPAN_POOL], "次行池 = {BODY_SPAN_POOL} span");
        // 全部 span 初值空 + 基色
        let mut spans = world.query::<(&TextSpan, &TextColor)>();
        let (empty, colored) = spans.iter(&world).fold((0usize, 0usize), |(e, c), (s, t)| {
            (
                e + usize::from(s.0.is_empty()),
                c + usize::from(t.0 == BODY_COLOR || t.0 == TITLE_COLOR),
            )
        });
        assert_eq!(empty, TITLE_SPAN_POOL + BODY_SPAN_POOL, "初值全空");
        assert_eq!(colored, TITLE_SPAN_POOL + BODY_SPAN_POOL, "初色即基色");
    }
}
