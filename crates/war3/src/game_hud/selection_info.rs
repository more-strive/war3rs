//! 选中信息视图投影与发射编排（SELINFO-PORTRAIT-W，2026-12-21；纯消费
//! 零新 REA job、零 War3.exe 启动/attach、零视觉判读）。
//!
//! # ① 定位
//!
//! [`SelectionView`] 的信息面投影（[`project_info`]）＋信息栏/肖像区文本
//! 发射编排（[`EmissionPlan`]）。数据源单一＝快照投影面
//! （[`super::data::SelectedEntityFace`] 的 `obj`/`attrs`/`vitals` 域——
//! `objinfo::UnitObjFields`＝MetaData 驱动对象数据、`UnitRuntimeFace`＝
//! 运行期英雄/无敌域）。屏上发射＝产品等价面（`command_cell_quads`/
//! `upper_button_text` 先例同型）：FDF 帧矩形×模板字号色直发 quad，不冒充
//! 引擎调用序（Detail 文本帧槽写方未取证＝E-0333 Q3⑥ 线索级不进契约，
//! 消费先例见 e0333 消费注记二十六沿留④）。
//!
//! # ② 证据锚
//!
//! - **模板字号/色**（`SimpleInfoPanel.fdf` 生效档〔War3xLocal.mpq 16,826B〕原版
//!   资源解析，本窗机械读数）：Title 0.013 白（FontColor 1,1,1,1＋阴影
//!   0,0,0,0.9 偏移 0.002,-0.002）；Description/Label 0.01/0.0085 金
//!   (0.99,0.827,0.0705)；Value 继承 Label 模板白；Attribute 0.009。
//! - **帧名**（同上 FDF）：UnitDetail=`SimpleNameValue`/`SimpleClassValue`；
//!   BuildingDetail=`SimpleBuildingNameValue`/`SimpleBuildingDescriptionValue`；
//!   Icon 行=`InfoPanelIconLabel`/`InfoPanelIconValue`（Damage/Armor 两帧域）；
//!   Hero 三围=`InfoPanelIconHeroStrength/Agility/Intellect{Label,Value}`。
//! - **肖像双条几何/字体**（E-0333 增补 HUD-EV4 Q7，[`super::portrait::bars`]
//!   常量单源）：锚 slot0↔父 slot6 偏移 (0.214375, 0.0283/0.01375)、宽
//!   0.078125、高 0.011875、宽门阈 0.078125（恰等保留）、`"%u / %u"` 格式、
//!   HP 色=刷新路色段、MP 色=懒建底色 0xffc3dbff（K8）、字体=
//!   `[FontHeights] PortraitStats`（UI\MiscUI.txt 真档 0.011；
//!   `font::misc_ui` 面消费）。
//! - **本地化键**：COLON_DAMAGE/COLON_ARMOR/COLON_STRENGTH/COLON_AGILITY/
//!   COLON_INTELLECT/COLON_FOOD（InfoPanelStrings.fdf 回退表/GlobalStrings
//!   主表——E-0246 双表语义；调用方 `glue::getstr` 查取）。
//! - **英雄判别**：obj id 首字节 ASCII 大写∧非幻影＝hero_class（E-0318 U6
//!   `get_unit_level` 既档规则）。
//!
//! # ③ 显式未决/UNPROVEN 边界
//!
//! - 肖像模型外观内容缺席（`portraitModelPath` 值源全库零在档——R649 沿留③）。
//! - 状态效果/buff 图标域无证据面——缺席。
//! - 等级条（SimpleHeroLevelBar）XP 数值绑定＝显式输入域（沿留）——本面不绑。
//! - 无敌状态屏上差异表达无证据面——数据透出不伪造差异。
//! - SimpleInfoPanelIcon* 五图标帧纹理挂载沿留（R649 沿留①）——本面只发射
//!   其文本子帧。

use super::selection::{BarReadout, SelectionClass, SelectionView};
use crate::game_hud::data::SelectedEntityFace;
use crate::world_state::{UnitHeroFace, UnitPrimaryAttr};

// ─────────────────────────
// FDF 模板常量（SimpleInfoPanel.fdf 生效档机械读数；位型/原值照录）
// ─────────────────────────

/// Title 模板字号（`Font "InfoPanelTextFont",0.013`）。
pub const TITLE_FONT_UI: f32 = 0.013;
/// Description 模板字号（0.01）。
pub const DESC_FONT_UI: f32 = 0.01;
/// Label/Value 模板字号（0.0085）。
pub const LABEL_FONT_UI: f32 = 0.0085;
/// Attribute 模板字号（0.009）。
pub const ATTR_FONT_UI: f32 = 0.009;
/// 肖像双条文本字号键（`[FontHeights] PortraitStats`；调用方查取缺省=缺席）。
pub const PORTRAIT_STATS_HEIGHT_KEY: &str = "PortraitStats";

/// Title 模板色（FontColor 1.0 1.0 1.0 1.0）。
pub const TITLE_COLOR: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
/// Description/Label 模板色（0.99 0.827 0.0705 1.0）。
pub const LABEL_COLOR: [f32; 4] = [0.99, 0.827, 0.0705, 1.0];
/// Value 模板色（继承 Label 模板、FontColor 1,1,1,1）。
pub const VALUE_COLOR: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
/// 属性图标级数字色（Attribute 模板白）。
pub const ATTR_COLOR: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

/// 文本帧名（SimpleInfoPanel.fdf Detail 子树；Unique 名——arena 平面域可查）。
pub mod frames {
    /// UnitDetail 名称帧。
    pub const UNIT_NAME: &str = "SimpleNameValue";
    /// UnitDetail 类别帧（SimpleUnitStatsPanel 子帧）。
    pub const UNIT_CLASS: &str = "SimpleClassValue";
    /// BuildingDetail 名称帧。
    pub const BUILDING_NAME: &str = "SimpleBuildingNameValue";
    /// BuildingDetail 描述帧。
    pub const BUILDING_DESC: &str = "SimpleBuildingDescriptionValue";
    /// IconDamage 行标签帧。
    pub const ICON_DAMAGE_LABEL: &str = "SimpleInfoPanelIconDamage/InfoPanelIconLabel";
    /// IconDamage 行值帧。
    pub const ICON_DAMAGE_VALUE: &str = "SimpleInfoPanelIconDamage/InfoPanelIconValue";
    /// IconArmor 行标签帧。
    pub const ICON_ARMOR_LABEL: &str = "SimpleInfoPanelIconArmor/InfoPanelIconLabel";
    /// IconArmor 行值帧。
    pub const ICON_ARMOR_VALUE: &str = "SimpleInfoPanelIconArmor/InfoPanelIconValue";
    /// Hero 三围标签/值帧（Strength 行；Agility/Intellect 同式后缀）。
    pub const HERO_STR_LABEL: &str = "InfoPanelIconHeroStrengthLabel";
    pub const HERO_STR_VALUE: &str = "InfoPanelIconHeroStrengthValue";
    pub const HERO_AGI_LABEL: &str = "InfoPanelIconHeroAgilityLabel";
    pub const HERO_AGI_VALUE: &str = "InfoPanelIconHeroAgilityValue";
    pub const HERO_INT_LABEL: &str = "InfoPanelIconHeroIntellectLabel";
    pub const HERO_INT_VALUE: &str = "InfoPanelIconHeroIntellectValue";
}

/// 选中信息视图（[`project_info`] 产物；缺席域=None 如实不补零）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitInfoView {
    /// E-0333 当前详情索引，建筑身份不决定文本所属帧。
    pub detail_index: Option<u32>,
    /// 名称（优先序：运行期 `SetUnitName` 覆写 > txt `Name`；TRIGSTR 原样）。
    pub name: Option<String>,
    /// 英雄称谓表原样（`upro` Propernames）。
    pub propernames: Option<String>,
    /// 英雄域（运行期 `UnitHeroFace`；缺=None——普通单位/建筑）。
    pub hero: Option<UnitHeroFace>,
    /// 对象 id 首字节大写判英雄（E-0318 U6 hero_class 规则；幻影域不可达
    /// ——模型层无幻影，登记沿留）。
    pub hero_class: bool,
    /// 建筑域（对象数据 `ubdg` isbldg；缺席=false＝数据面缺席如实）。
    pub is_building: bool,
    /// 显示等级：英雄=运行期等级；其余=对象 `ulev` 基础等级。
    pub level: Option<i32>,
    /// 三围显示值（英雄=运行期总值；否则对象面值——英雄类缺运行期面时回退
    /// 对象面）。
    pub strength: Option<i32>,
    pub agility: Option<i32>,
    pub intellect: Option<i32>,
    /// 主属性（英雄域）。
    pub primary: Option<UnitPrimaryAttr>,
    /// 攻击面（骰×面跨度 [`UnitObjFields::damage_span`]）。
    pub attack: Option<(i32, i32)>,
    /// 基础防御（`udef`）。
    pub defense: Option<i32>,
    /// 防御类型词原样（`udty`）。
    pub defense_type: Option<String>,
    /// 人口产出/占用（`ufma`/`ufoo`）。
    pub food_made: Option<i32>,
    pub food_used: Option<i32>,
    /// 运行期无敌旗（E-0318 U4；屏上差异表达＝沿留不伪造）。
    pub invulnerable: bool,
    /// 所有者玩家槽（脚本单位面；doo=None）。
    pub owner: Option<i32>,
    /// 本地玩家可控（owner==本地槽；本地槽缺席=None 如实）。
    pub controlled: Option<bool>,
    /// HP 条读数（既有 `derive_hp` 投影原样）。
    pub hp: Option<BarReadout>,
    /// MP 条读数（上限门 >0 才有——ncop 负 manaN 同源缺席）。
    pub mp: Option<BarReadout>,
}

/// 信息视图投影（纯函数）：`face`＝首选对象面；`local_slot`＝本地玩家槽
/// （None=可控域缺席）。英雄三围优先序＝运行期 `UnitHeroFace` > 对象面。
pub fn project_info(
    class: SelectionClass,
    face: Option<&SelectedEntityFace>,
    local_slot: Option<i32>,
) -> UnitInfoView {
    let Some(face) = face else {
        return UnitInfoView::default();
    };
    let obj = face.obj.as_ref();
    let attrs = face.attrs.as_ref();
    let hero_class = matches!(face.obj_id.first(), Some(b) if b.is_ascii_uppercase());
    let hero = attrs.and_then(|a| a.hero);
    let name = attrs
        .and_then(|a| a.name_override.clone())
        .or_else(|| obj.and_then(|o| o.name.clone()));
    let (strength, agility, intellect, primary) = match hero {
        Some(h) => (
            Some(h.strength),
            Some(h.agility),
            Some(h.intellect),
            Some(h.primary),
        ),
        None => (
            obj.and_then(|o| o.strength),
            obj.and_then(|o| o.agility),
            obj.and_then(|o| o.intellect),
            None,
        ),
    };
    let level = hero.map(|h| h.level).or(obj.and_then(|o| o.base_level));
    UnitInfoView {
        detail_index: class.active_detail(Some(face)),
        name,
        propernames: obj.and_then(|o| o.propernames.clone()),
        hero,
        hero_class,
        is_building: obj.and_then(|o| o.is_building).unwrap_or(false),
        level,
        strength,
        agility,
        intellect,
        primary,
        attack: obj.and_then(|o| o.damage_span()),
        defense: obj.and_then(|o| o.defense),
        defense_type: obj.and_then(|o| o.defense_type.clone()),
        food_made: obj.and_then(|o| o.food_made),
        food_used: obj.and_then(|o| o.food_used),
        invulnerable: attrs.is_some_and(|a| a.invulnerable),
        owner: face.unit.map(|u| u.owner),
        controlled: match (face.unit.map(|u| u.owner), local_slot) {
            (Some(owner), Some(slot)) => Some(owner == slot),
            _ => None,
        },
        hp: super::selection::portrait_view(class, Some(face)).hp,
        mp: super::selection::portrait_view(class, Some(face)).mp,
    }
}

// ─────────────────────────
// 发射编排（文本行规划；quad 换算归调用方 font provider 域）
// ─────────────────────────

/// 文本行角色（色/字号槽——FDF 模板域）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextRole {
    /// Title 模板（0.013 白）。
    Title,
    /// Description 模板（0.01 金）。
    Description,
    /// Label 模板（0.0085 金）。
    Label,
    /// Value 模板（0.0085 白）。
    Value,
    /// Attribute 模板（0.009 白）。
    Attribute,
    /// 肖像双条文本（`[FontHeights] PortraitStats`；调用方查取）。
    PortraitStats,
}

impl TextRole {
    /// 模板字号（UI 单位；`PortraitStats` 归调用方查取=None）。
    pub fn font_ui(self) -> Option<f32> {
        match self {
            TextRole::Title => Some(TITLE_FONT_UI),
            TextRole::Description => Some(DESC_FONT_UI),
            TextRole::Label | TextRole::Value => Some(LABEL_FONT_UI),
            TextRole::Attribute => Some(ATTR_FONT_UI),
            TextRole::PortraitStats => None,
        }
    }

    /// 模板色（ARGB 语义拆 `[r,g,b,a]`；HP 条文本色例外=运行期色段归调用方）。
    pub fn color(self) -> [f32; 4] {
        match self {
            TextRole::Title => TITLE_COLOR,
            TextRole::Description | TextRole::Label => LABEL_COLOR,
            TextRole::Value | TextRole::Attribute => VALUE_COLOR,
            // 肖像双条：HP=色段（读数 colour 单源）；MP=懒建底色（K8）——
            // 基线取 MP 懒建底色拆形；HP 由调用方按读数 colour 覆写。
            TextRole::PortraitStats => {
                super::emission::argb_to_rgba(super::portrait::bars::MP_BASE_COLOR)
            }
        }
    }
}

/// 一条文本发射计划（帧名→文本；矩形归调用方解析）。
#[derive(Debug, Clone, PartialEq)]
pub struct TextSpec {
    /// FDF 帧名（Detail 子树域）。
    pub frame: &'static str,
    /// 文本（None=零 quad——缺席如实）。
    pub text: Option<String>,
    /// 模板角色。
    pub role: TextRole,
}

/// 信息栏文本发射计划（[`plan_info_texts`] 产物；序=发射序）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EmissionPlan {
    /// 文本行（帧名+文本+角色）。
    pub texts: Vec<TextSpec>,
}

/// 信息栏文本发射计划（纯函数）：**仅 Detail 子树已证几何域**——名帧
/// （Unit/Building）与类别/描述槽（文本域沿留=None 不猜）。攻击/护甲/三围
/// Icon 行＝Icon 帧父域/几何未取证（R649 沿留①继承，e0333 消费注记二十六
/// 沿留①）＝本计划不发射，文本内容已在 [`UnitInfoView`] 数据面就绪。
pub fn plan_info_texts(
    view: &UnitInfoView,
    class: SelectionClass,
    l10n: &dyn Fn(&str) -> Option<String>,
) -> EmissionPlan {
    let _ = l10n; // COLON_* 键查取＝Icon 行发射接线时消费（沿留面）
    let mut texts = Vec::new();
    match view.detail_index.or_else(|| class.detail_index()) {
        Some(super::selection::DETAIL_INDEX_BUILDING) => {
            texts.push(TextSpec {
                frame: frames::BUILDING_NAME,
                text: view.name.clone(),
                role: TextRole::Title,
            });
            // 描述帧（SimpleBuildingDescriptionValue）：文案域（Ubertip 串面
            // 写方）未取证＝None 不猜，帧槽保留。
            texts.push(TextSpec {
                frame: frames::BUILDING_DESC,
                text: None,
                role: TextRole::Description,
            });
        }
        Some(super::selection::DETAIL_INDEX_UNIT) => {
            texts.push(TextSpec {
                frame: frames::UNIT_NAME,
                text: view.name.clone(),
                role: TextRole::Title,
            });
            // 类别行（SimpleClassValue）：类别词面（对象 class 词域）未取证＝
            // None 不猜，帧槽保留。
            texts.push(TextSpec {
                frame: frames::UNIT_CLASS,
                text: None,
                role: TextRole::Value,
            });
        }
        _ => {}
    }
    EmissionPlan { texts }
}

/// 肖像双条文本发射对（纯函数；读数=既有 `derive_hp`/`derive_mp` 投影）：
/// 色=读数 `colour` 单源（HP=刷新路色段运行期值、MP=懒建底色——D1 落码面
/// 原样，零重算）。
pub fn portrait_bar_texts(view: &UnitInfoView) -> [(Option<String>, Option<[f32; 4]>); 2] {
    let to_pair = |r: Option<&BarReadout>| match r {
        Some(readout) => (
            Some(readout.text.clone()),
            Some(super::emission::argb_to_rgba(readout.colour)),
        ),
        None => (None, None),
    };
    [to_pair(view.hp.as_ref()), to_pair(view.mp.as_ref())]
}

/// 对象字段面判英雄（首字节 ASCII 大写——E-0318 U6 规则的静态形态）。
pub fn is_hero_obj_id(obj_id: &[u8; 4]) -> bool {
    obj_id.first().is_some_and(|b| b.is_ascii_uppercase())
}

/// [`SelectionView`] 扩展（`info` 域产物；测试/发射共用读面）。
pub fn info_view_of(view: &SelectionView, local_slot: Option<i32>) -> UnitInfoView {
    let face = if matches!(view.class, SelectionClass::Empty | SelectionClass::Pending) {
        None
    } else {
        view.face.as_ref()
    };
    project_info(view.class, face, local_slot)
}

// ─────────────────────────
// HudRuntime 发射面（Detail 名帧锚点＋肖像双条文本；产品等价发射）
// ─────────────────────────

/// 肖像双条矩形（纯函数；屏像素 [x0,y0,x1,y1] y-down；序=[HP, MP]）：
/// E-0333 增补（HUD-EV4）Q7 懒建常量单源（`bars::LAZY_*` 位型直读）——
/// 引擎锚＝条 slot0（顶左）↔ 父 slot6（下左）偏移 (x, y·y-up)，y-down 像素
/// 系取 `h − y·sy`（`emission::anchor_point_px` 同式）；宽高×分轴定标。
pub fn portrait_bar_rects_for(ctx_w: f32, ctx_h: f32) -> [[f32; 4]; 2] {
    use super::portrait::bars::{
        LAZY_ANCHOR_X_BITS, LAZY_ANCHOR_Y_HP_BITS, LAZY_ANCHOR_Y_MP_BITS, LAZY_BAR_HEIGHT_BITS,
        LAZY_BAR_WIDTH_BITS,
    };
    let sx = ctx_w / 0.8;
    let sy = ctx_h / 0.6;
    let width = f32::from_bits(LAZY_BAR_WIDTH_BITS) * sx;
    let height = f32::from_bits(LAZY_BAR_HEIGHT_BITS) * sy;
    let x = f32::from_bits(LAZY_ANCHOR_X_BITS) * sx;
    let mut out = [[0.0; 4]; 2];
    for (i, y_bits) in [LAZY_ANCHOR_Y_HP_BITS, LAZY_ANCHOR_Y_MP_BITS]
        .into_iter()
        .enumerate()
    {
        let y_top = ctx_h - f32::from_bits(y_bits) * sy;
        out[i] = [x, y_top, x + width, y_top + height];
    }
    out
}

impl super::HudRuntime {
    /// 信息栏宿主布局（LayoutRect engine c 形＋分轴定标；first_frame Detail
    /// 走查同源换算——`selection::info_bar_rect` 单源）。返回 (信息栏
    /// LayoutRect, 屏像素矩形 [x0,y0,x1,y1])。
    pub(super) fn info_bar_layout(&self) -> (crate::fdf::layout::LayoutRect, [f32; 4]) {
        use crate::fdf::layout::LayoutRect;
        let ib_px = super::selection::info_bar_rect(self.ctx.width as f32, self.ctx.height as f32);
        let info_bar_rect_px = LayoutRect {
            c: [
                self.ctx.height as f32 - ib_px[3],
                ib_px[0],
                self.ctx.height as f32 - ib_px[1],
                ib_px[2],
            ],
        };
        (info_bar_rect_px, ib_px)
    }

    /// E-0209：两个名称 String 只有 Anchor TOP,0,0，无宽高。
    /// 此处需要的是父帧上的点，不能要求 SlotQuadEval 先求出四条边。
    pub fn selection_name_anchor(&self) -> Option<[f32; 2]> {
        use crate::fdf::layout::UiScale;
        let (name, fid) = self.selection_detail_emission()?;
        let name_frame = match name {
            "SimpleInfoPanelUnitDetail" => frames::UNIT_NAME,
            "SimpleInfoPanelBuildingDetail" => frames::BUILDING_NAME,
            _ => return None,
        };
        let b = self
            .bindings
            .iter()
            .find(|b| b.name == name && b.frame == fid)?;
        let tree = b.tree.as_ref()?;
        let node = tree
            .named(name_frame)
            .find(|n| n.parent == Some(tree.root()))?;
        let anchor = node.layout.anchor_points.last()?;
        let scale = UiScale::from_size(self.ctx.width as f32, self.ctx.height as f32);
        Some(super::emission::anchor_point_px(
            anchor.slot as u32,
            anchor.x as f32 * scale.x,
            anchor.y as f32 * scale.y,
            self.info_bar_layout().1,
        ))
    }

    /// 肖像双条矩形（屏像素；纯函数单源 [`portrait_bar_rects_for`]）。
    pub fn portrait_bar_rects(&self) -> [[f32; 4]; 2] {
        portrait_bar_rects_for(self.ctx.width as f32, self.ctx.height as f32)
    }

    /// 选中信息发射（产品等价发射面；`command_cell_quads`/`upper_button_text`
    /// 先例同型——不冒充引擎调用序）：
    /// - Detail 名帧文本（Title 模板字号/色；对齐=屏横中——名帧无对齐声明
    ///   ＝缺省未证，显式承载登记任务记录）；
    /// - 肖像双条文本（`"%u / %u"` 读数＋读数色单源；宽门=条宽 0.078125·s
    ///   超阈置空〔D1 引擎语义〕；字号=`stats_height_ui`〔FontHeights
    ///   PortraitStats 调用方查取〕，缺席=零 quad 如实）。
    ///
    /// `stats_height_ui` 缺席或非正＝双条文本缺席（引擎缺键落 0 → 出字走
    /// 父链——本面无父链分支＝缺席如实，`map_list_row_item_height` 同口径）。
    #[cfg(feature = "fontraster")]
    pub fn selection_info_quads(
        &self,
        provider: &crate::render::AtlasGlyphProvider<'_>,
        stats_height_ui: Option<f32>,
    ) -> Vec<crate::render::frameui::DrawQuad> {
        use crate::font::MarkupAlign;
        use crate::render::frameui::{
            font_pixel_height_e0224, shadow_offset_e0234_xy, shadow_quads_e0234,
            text_markup_quads_e0224_anchored, MarkupVAlign,
        };
        if !self.snapshot.phase.is_in_game() {
            return Vec::new();
        }
        let Some(view) = self.selection_view() else {
            return Vec::new();
        };
        let local_slot = self.world.as_ref().map(|w| w.clock.local_slot_0610);
        let info = info_view_of(&view, local_slot);
        let scale =
            crate::fdf::layout::UiScale::from_size(self.ctx.width as f32, self.ctx.height as f32);
        let sy = scale.y;
        let mut quads = Vec::new();
        let font_face = provider.master_font_skin_face_view();
        // ① Detail 名帧（发射门=当前 Detail 帧可见＝selection_detail_emission
        // 同源；文本=视图名）。横带=信息栏 x 跨度（锚点 x＝栏顶中——名帧无
        // 对齐声明＝缺省未证，屏横中为显式承载登记）。
        if let Some(name) = info.name.as_deref() {
            if let Some(anchor) = self.selection_name_anchor() {
                let (_, ib) = self.info_bar_layout();
                // 与 emission::frame_text_quads_at 一致，矩形和行高均为像素。
                let line_px = TITLE_FONT_UI * sy;
                let height_px = font_pixel_height_e0224(line_px, sy);
                let band = super::emission::rect_from_point(1, anchor, ib[2] - ib[0], line_px);
                let title = text_markup_quads_e0224_anchored(
                    name,
                    height_px,
                    0,
                    MarkupAlign::Center,
                    MarkupVAlign::Top,
                    band[2] - band[0],
                    TITLE_COLOR,
                    band,
                    line_px,
                    sy,
                    0.0,
                    &font_face,
                );
                // SimpleInfoPanelTitleTextTemplate，E-0234 影 RGB + 基色 alpha。
                let [dx, dy] = shadow_offset_e0234_xy([0.002, -0.002], scale);
                quads.extend(shadow_quads_e0234(
                    &title,
                    [dx, -dy],
                    [0.0, 0.0, 0.0, TITLE_COLOR[3]],
                ));
            }
        }
        // ② 肖像双条文本（D1 读数+色单源；宽门=条宽）。
        let Some(stats_h) = stats_height_ui.filter(|h| *h > 0.0) else {
            return quads;
        };
        let bar_rects = self.portrait_bar_rects();
        let bar_width_px = bar_rects[0][2] - bar_rects[0][0];
        for (rect, (text, color)) in bar_rects.into_iter().zip(portrait_bar_texts(&info)) {
            let Some(text) = text else { continue };
            let Some(color) = color else { continue };
            let line_px = stats_h * sy;
            let height_px = font_pixel_height_e0224(line_px, sy);
            // 先按宽裕域生成测宽（引擎测宽体 FUN_6f0c0580＝st0 回值替身域；
            // 本承载按字形 quad 包围盒测宽同语义）。
            let probe = text_markup_quads_e0224_anchored(
                &text,
                height_px,
                0,
                MarkupAlign::Left,
                MarkupVAlign::Top,
                bar_width_px * 4.0,
                color,
                rect,
                line_px,
                sy,
                0.0,
                &font_face,
            );
            let mut width = 0.0f32;
            for q in &probe {
                width = width.max(q.dst[2] - rect[0]);
            }
            // 宽门（D1：测宽 comiss 0.078125·s，>阈 ⇒ 置空串；恰等保留）。
            if width > bar_width_px {
                continue;
            }
            quads.extend(probe);
        }
        quads
    }
}
