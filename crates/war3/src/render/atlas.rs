//! 字形图集 GlyphProvider 实装 + 屏 TEXT 帧出字接线（E-0224①②③ 消费刀，
//! 2026-11-13 P1 续三班·线A，纯消费零新取证；**`fontraster` 门内**——循
//! `font::raster` 门惯例，默认档路径 [`GlyphProvider`] 仍是 `NoGlyphs`，
//! `render::frameui` 既有面零改动）。
//!
//! 证据链（全部既有在库，零新取证）：
//! - **E-0224 事实③〔问①〕**（FUN_6f0da870 中段）：UV=GLYPHBITMAPDATA 四域
//!   `{+0x48,+0x4c,+0x50,+0x54}` 两两对写四角（+0x4c/+0x54=u 域对、+0x50/+0x48=
//!   v 域对——`glyph_uv_e0224` 既有产品面）；纹理下标+几何=provider 供给面
//!   （[`GlyphEmitSlot`] 既有形状，本模块给真身）；顶点色链在发射面
//!   `text_markup_quads_e0224(_sized)` 既有面（`|c` RGB+基色 alpha）。
//! - **E-0224 事实②〔问②〕**（TEXT 帧→字体参数双对象域）：运行侧
//!   CTextFrame 字号 +0x34（FDF FontHeight 0x16d/FRAME 型 FrameFont 0x17d
//!   高）、FontColor 0x16c RGBA（缺省 A=1.0）、FontFlags 0x17b 八名表
//!   （E-0111③）、FontCharSpacing 0x17c、FontJustificationH 0x170 三名表
//!   （0/1/2=左/中/右）——本模块 [`text_params`] 逐属性消费。
//! - **E-0224 事实①〔问③〕**（行高/行进）：行高=max(帧高链值,2.0/Y缩放)、
//!   行距 0、首行基线=−行高——`text_markup_quads_e0224` 缺省接线既有面；
//!   FIXEDSIZE（引擎位 4）行高源=面像素高/缩放（FUN_6f0cf000 等价形）。
//! - **E-0105/E-0150/E-0217**（FRIZQT 装载序/FreeType 2 身份/GlyphCache 缓存
//!   键 `(size<<16)|char`）——字形栅格走 `font::raster::GlyphCache` 既有面；
//!   图集打包=`font::raster::GlyphAtlas` 追加段（工程胶水声明在彼处）。
//! - **E-0216/E-0140/E-0143/E-0222**（槽9 绘制序/SlotQuadEval 六求值器/
//!   SetPoint 语义）——[`emit_screen_text_quads`] 的屏走查面。
//!
//! ## 工程胶水声明（原版未证处，不冒充原版行为）
//! 1. **TEXT 帧矩形求值**：`render::frameui::LayoutSolver` 为私有面（本刀不改
//!    frameui），[`emit_screen_text_quads`] 以 [`SlotQuadEval`] 公共面本地镜像
//!    （SetAllPoints→四角槽写/SetPoint→from 槽写/名字查帧=注册表纯查/环哨兵——
//!    逐条同 `frameui::walk_screen` 装配序；镜像对拍见 tests/font_atlas_e0224）。
//!    文本 quad 追加在 DrawList 尾（槽9 子链序内文/景逐帧交错=既有装配面未含
//!    字形发射，交错序未证＝沿留）。
//! 2. **字号像素换算**：请求=FDF 相对高 × ui_scale（FDF 相对值→像素的装载
//!    期精确写方=CTextFrame +0x30 字体柄写方**未决 b** 沿留——工程承载）；
//!    后段链已按 **FUN_6f0e1200 体**（在库 e0224a raw）闭合：max(请求,
//!    2.0/Y缩放)→round→min(…,32)——[`font_pixel_height_e0224`] 承载
//!    （2026-11-15 字体度量刀）。
//! 3. **垂直/水平对齐锚**：**FUN_6f0db0c0 体**（在库 e0224a raw——档内
//!    「+0x74/+0x78 未逐体」注记的锚计算即此体）三支锚公式闭合——水平=
//!    左沿/中点/右沿（JustH）、垂直=Top/Middle/Bottom 首行格底（JustV 三名表
//!    E-0100⑤；壳解码 e217a raw——E-0217①「bit3/5/4」序勘误），经
//!    [`text_anchor_e0224`]/`text_markup_quads_e0224_anchored` 消费
//!    （2026-11-15 字体度量刀；原顶对齐+左沿锚工程承载退役——Top 支与原
//!    承载往返同值）。JustV 属性缺省=Top（CTextFrame 构造体未显式写
//!    +0x21c，池零初始化**推断级**；语料按钮模板显式 JUSTIFYMIDDLE）。
//!    **行格内基线**（2026-12-04 选项对齐刀）＝行格顶+ascender×缩放
//!    （[`GlyphProvider::cell_baseline`]——`FUN_6f0e2a50`/`FUN_6f0e2b10`/
//!    `FUN_6f0e1200` 在库定谳；旧「基线=行格底」为 E-0224①「首行基线=−行高」
//!    的轴位误读，全屏文字因此低 2px〔dfst〕/3px〔FRIZQT〕）。
//!    `+0x74/+0x78` 设备带归一消费面（FUN_6f0e2da0 带）仍未逐体＝沿留。
//! 4. **GLYPHBITMAPDATA +0x40＝纵向整格平移**（`FUN_6f0e2a50` 出参 B，发射体加到
//!    四角 **y**——E-0224 事实③「加到四角 x＝右承载修正」勘误）：槽矩形按 FT
//!    语义直接给位图位置即与原版「格内偏移 A＋平移 B」同位（不变量自检见
//!    [`AtlasGlyphProvider::slot_of`]）；位图行数钳 `min(rows, 像素高)` 已折入。
//!    设备带角偏置（DAT_6fbbd388..398 ±0.5）仍不折入＝沿留；四域值域/翻转惯例
//!    以页内子矩形直接归一承载。
//! 5. **原版 atlas 页组织**：未取证（E-0224 适用范围不含）——页尺寸/打包算法
//!    =工程选择，见 `font::raster::GlyphAtlas` 模块声明。
//!
//! ## 未决（沿留，不猜）
//! - E-0224 未决 a（隐式 ECX 装载）/b（+0x30 字体柄写方）/f（kerning 对差值
//!   ——E-0234⑦ 定谳=三槽表 miss=0，恒等承载即等价）均不阻塞本发射面。
//!   **b 已由 E-0236② 收口**（写方唯一入口=SetFont `FUN_6f09ce60`，见
//!   [`crate::font::chain::set_font_plan`]）；本模块的字体选择面按 E-0236①
//!   后果链消费（[`TextFontSelection`] 计数，见 [`ScreenTextEmit`]）。
//! - **阴影面沿留（E-0234① 消费刀登记）**：门=FontShadowColor 声明在场
//!   （原版门=槽66 `FUN_6f0a9490(4)` 位，位 4 写方推断级；语料色/偏移恒
//!   成对无反例）；影色 alpha 恒基色（dc380 CONCAT13——声明 A 值不进此路，
//!   `+0x33=min(影,基)` 钳链消费端未见）；ctor 影偏 float 对 ±1/64 缺省的
//!   消费面未证（语料无「有色无偏移」反例——缺省零位移承载）；x/y 比率
//!   分轴（原版 800/600）由布局选型 6 单 ui_scale 承载（语料 0.001/−0.001
//!   两读法同值）。

use std::cell::RefCell;

use crate::fdf::cframe::{FrameArena, FrameId};
use crate::fdf::layout::{AnchorBinding, LayoutRect, SlotQuadEval, ANCHOR_SLOT_COUNT};
use crate::fdf::tree::{FrameTree, Node, NodeId};
use crate::font::chain::{select_text_font, TextFontSelection};
use crate::font::metrics::{ascender_px_e0236, glyph_cell_place_e0150};
use crate::font::raster::{GlyphAtlas, GlyphCache};
use crate::font::textblock::{ctx_line_height, line_height_source};
use crate::render::frameui::widgets::TextSizeFn;
use crate::render::frameui::{
    font_pixel_height_e0224, glyph_cache_key, shadow_offset_e0234, shadow_quads_e0234,
    text_markup_quads_e0224_anchored, DrawQuad, GlyphEmitSlot, GlyphProvider, MarkupVAlign,
    SLOT9_GUARD_EXTRA_MASK, SLOT9_GUARD_VISIBLE_MASK,
};

/// 折行预算的工程容差（像素）。文本帧矩形＝真测自适应尺寸（E-0315 事实①：
/// GetWidth=不折行单行宽）时，走查预算恰等于行宽——px↔UI 因子往返
/// （`w/ui_scale×ui_scale`）的浮点噪声会让末字「溢出」折行（2026-12-03 局域网
/// 对版窗回执）。容差只进**折行预算**，不进帧矩形（2026-12-04 选项对齐刀勘误：
/// 旧形把余量加进测得尺寸，经锚链逐跳下推控件——TOPLEFT←BOTTOMLEFT 链每跳
/// +0.75px）。整数推进下不改变任何原版折行判定（行宽超预算 ≥1px 即折）。
pub const TEXT_WRAP_SLACK_PX: f32 = 0.75;

/// 字形图集 GlyphProvider 实装（E-0224③ provider 供给面真身）。
///
/// - `cache`/`atlas` 为共享引用（多屏发射共用同一缓存+图集；页集只追加不
///   移动——跨屏纹理下标稳定）；`page_base`=本次发射在目标
///   [`DrawList::textures`] 的页条目基下标（页 k → `page_base+k`；调用方在
///   发射前/后按 [`AtlasGlyphProvider::page_payloads`] 注册页条目）。
/// - `glyph_emit_slot`：缓存命中不重栅格→图集命中不重打包；UV 四域=页内
///   子矩形按 E-0224① 对写映射的**原生域序**供给（`glyph_uv_e0224` 装配）；
///   纹理下标=atlas 页索引+基；几何=目的矩形（轴承/尺寸，随笔位平移由
///   `glyph_quad_from_slot_e0224` 承载）。
pub struct AtlasGlyphProvider<'a> {
    cache: &'a RefCell<GlyphCache<'static>>,
    /// 第二 face（CJK=dfst-m3u；用户令 2026-11-19「跟随本机实测行为」——
    /// 本安装运行期字体钩的机械重建：帧名 miss→本 face 接管）。与主
    /// face **共享图集**（字形键 bit31 面 tagging——size 域 ≤0x7FFF）。
    cjk_cache: Option<&'a RefCell<GlyphCache<'static>>>,
    atlas: &'a RefCell<GlyphAtlas>,
    page_base: u32,
    /// 本 provider 实际装载的字体文件名（E-0236①：名字→文件=恒等绑定；声明
    /// 后发射面可判定 FDF 字体名是否落到该文件，未声明=选择面未验）。
    font_file: Option<String>,
}

impl<'a> AtlasGlyphProvider<'a> {
    /// 建实例（共享缓存+图集；`page_base`=本屏 DrawList 纹理表页基）。
    pub fn new(
        cache: &'a RefCell<GlyphCache<'static>>,
        atlas: &'a RefCell<GlyphAtlas>,
        page_base: u32,
    ) -> Self {
        Self {
            cache,
            cjk_cache: None,
            atlas,
            page_base,
            font_file: None,
        }
    }

    /// 声明第二 face（CJK 接管面——与主 face 共享图集：键 bit31 tagging）。
    pub fn with_cjk_cache(mut self, cjk: &'a RefCell<GlyphCache<'static>>) -> Self {
        self.cjk_cache = Some(cjk);
        self
    }

    /// face 单元路由（cjk=true 需 [`Self::with_cjk_cache`] 已声明）。
    fn cell_for(&self, cjk: bool) -> &RefCell<GlyphCache<'static>> {
        if cjk {
            self.cjk_cache.as_ref().expect("cjk 路由前置=接管门已核")
        } else {
            self.cache
        }
    }

    /// 帧级 CJK 接管门（用户令 2026-11-19：本安装 dz_w3_plugin/version.dll
    /// 运行期字体钩=E-0275③ 装配带 `DAT_6fbb9ca8!=0` 字体名覆写死支的
    /// 运行期真值——帧名字面非可装载文件 ⇒ 接管；名缺席=父链 FRIZQT；
    /// 名==装载文件=恒等）。
    fn cjk_takeover(&self, font_name: Option<&str>) -> bool {
        self.cjk_cache.is_some()
            && match font_name {
                Some(n) if !n.is_empty() => match self.font_file.as_deref() {
                    Some(f) => !n.eq_ignore_ascii_case(f),
                    None => true,
                },
                _ => false,
            }
    }

    /// 声明本 provider 的字体文件名（E-0236① 恒等绑定面；链式构造，缺省未声明）。
    pub fn with_font_file(mut self, name: impl Into<String>) -> Self {
        self.font_file = Some(name.into());
        self
    }

    /// 已声明的字体文件名（未声明 `None`）。
    pub fn font_file(&self) -> Option<&str> {
        self.font_file.as_deref()
    }

    /// 帧级 face 视图（[`FaceView`]：`cjk=false`＝主 face、`true`＝CJK face 的
    /// `GlyphProvider` 单面——屏出字与验收共用同一构造；`cjk=true` 需已声明
    /// [`Self::with_cjk_cache`]）。
    pub fn face_view(&self, cjk: bool) -> FaceView<'_, 'a> {
        FaceView {
            provider: self,
            cjk,
        }
    }

    /// 页集快照（RGBA8 载荷，`upload_rgba8_mips` 直接可传形；调用方在字形
    /// 装配完成后逐页注册进 `DrawList.textures`/纹理载荷表——页只追加，
    /// 早装配屏引用的页下标在后续装配中保持有效）。
    pub fn page_payloads(&self) -> Vec<(u32, u32, Vec<u8>)> {
        self.atlas
            .borrow()
            .pages()
            .iter()
            .map(|p| (p.width, p.height, p.pixels.clone()))
            .collect()
    }

    /// 当前页数（注册核对面）。
    pub fn page_count(&self) -> usize {
        self.atlas.borrow().pages().len()
    }

    /// 已放置字形数（观测面）。
    pub fn placements(&self) -> usize {
        self.atlas.borrow().len()
    }

    /// face 的 ascender 像素（`CGxFont+0x1b4`＝`FUN_6f0e1200` 汇编窗：
    /// `round_half_away(ascender/(|descender|+ascender) × 像素高)`，E-0236⑤）。
    fn ascender_px(&self, cjk: bool, size: u16) -> i32 {
        let m = self.cell_for(cjk).borrow().face().metrics();
        ascender_px_e0236(m.ascender, m.descender, size)
    }

    /// 行格内基线（[`GlyphProvider::cell_baseline`] 真身）：`ascender × (行高/
    /// 像素高)`——`fVar22`＝`FUN_6f0d0310 出值/+0x1b0` 缩放同式。
    fn cell_baseline_of(&self, cjk: bool, size: u16, line_advance: f32) -> f32 {
        self.ascender_px(cjk, size) as f32 * (line_advance / size as f32)
    }

    /// 发射槽（glyph_emit_slot 本体；栅格失败=无槽）。
    fn slot_of(&self, size: u16, ch: char, cjk: bool) -> Option<GlyphEmitSlot> {
        // 双 face 键位（共享图集 tagging：CJK=bit31——size 域 ≤0x7FFF）。
        let key = glyph_cache_key(size, ch) | u32::from(cjk) << 31;
        // 度量面（缓存命中不重栅格；失败=无槽，发射方回退/跳过）。
        let (bearing_x, bearing_y, width, rows) = {
            let mut cache = self.cell_for(cjk).borrow_mut();
            let e = cache.get_or_render(size, ch).ok()?;
            (e.bearing_x, e.bearing_y, e.width, e.rows)
        };
        // 行数钳（`FUN_6f0e2b10`：`param_4 = min(rows, 格高)`，节点 `+0x2c` 即钳后
        // 行数——超出字形格高的底部行不进纹理格）。格高＝像素高（非 OUTLINE：
        // `+0xa8`＝`+0xa4`；OUTLINE `−2` 内缩与寄存器实参来源沿留）。
        let cell_h = size as u32;
        let rows_shown = rows.min(cell_h);
        // 落位不变量自检（`FUN_6f0e2a50` 三支 `A − B = ascender − bitmap_top`）：
        // 槽矩形按 FT 语义直接给 `顶=基线−bitmap_top`，与原版「格内偏移 A＋整格
        // 平移 B」合成逐值同位。
        let (a, b) =
            glyph_cell_place_e0150(cell_h, self.ascender_px(cjk, size), bearing_y, rows_shown);
        debug_assert_eq!(a - b, self.ascender_px(cjk, size) - bearing_y);
        // 放置面（图集命中不重打包；miss=栅格入缓存后 shelf 追加）。
        // 注：查面先析出值再分支——match 暂不变借用会覆盖 None 臂的
        // borrow_mut（RefCell 双借用冲突）。
        let cached = self.atlas.borrow().placement(key);
        let placement = match cached {
            Some(p) => p,
            None => {
                // 像素与度量同源：按 face 单元路由取缓存（CJK=dfst），并以带面标记的键
                // 登记放置。2026-11-28 追刀⑤（用户回执「中文文字还是方块」）：旧形在此取
                // 主 face 缓存、且 `ensure_glyph` 只按不带标记的键登记——接管帧的汉字显示
                // FRIZQT 的缺字方块，带标记键永不命中。
                let mut cache = self.cell_for(cjk).borrow_mut();
                let mut atlas = self.atlas.borrow_mut();
                atlas.ensure_glyph_keyed(key, &mut cache, size, ch).ok()?
            }
        };
        let atlas_ref = self.atlas.borrow();
        let page = &atlas_ref.pages()[placement.page as usize];
        let pw = page.width as f32;
        let ph = page.height as f32;
        // 页内子矩形 → 四域原生序 [+0x48,+0x4c,+0x50,+0x54]=[v_bottom,u_left,
        // v_top,u_right]（对写映射面见 glyph_uv_e0224：+0x4c=u_left、
        // +0x54=u_right、+0x50=v_top、+0x48=v_bottom）。
        let u0 = placement.x as f32 / pw;
        let u1 = (placement.x + placement.width) as f32 / pw;
        // v 域只覆盖钳后行数（图集放置仍存整幅位图；超出格高的底部行不进 UV）。
        let v0 = placement.y as f32 / ph;
        let v1 = (placement.y + rows_shown) as f32 / ph;
        Some(GlyphEmitSlot {
            uv_domains: [v1, u0, v0, u1],
            texture: self.page_base + placement.page,
            // 目的矩形（相对笔位=行基线原点）：左=bearing_x、顶=−bearing_y
            // （基线上方为正——屏幕 y-down 顶行在上消费形）；高=钳后行数。
            dst: [
                bearing_x as f32,
                -(bearing_y as f32),
                bearing_x as f32 + width as f32,
                -(bearing_y as f32) + rows_shown as f32,
            ],
        })
    }
}

impl GlyphProvider for AtlasGlyphProvider<'_> {
    fn advance(&self, size: u16, ch: char) -> Option<f32> {
        let mut cache = self.cache.borrow_mut();
        cache.get_or_render(size, ch).ok().map(|e| e.advance)
    }

    /// 文本 → glyph quad 序（旧简单面：逐字符发射槽装配+advance 步进；
    /// markup 感知面走 `text_markup_quads_e0224(_sized)`——工程完整面）。
    fn glyph_quads(&self, text: &str, size: u16, base_rect: [f32; 4]) -> Vec<DrawQuad> {
        let mut pen = base_rect[0];
        let mut out = Vec::new();
        for ch in text.chars() {
            let adv = self.advance(size, ch).unwrap_or(0.0);
            if let Some(slot) = self.slot_of(size, ch, false) {
                out.push(crate::render::glyph_quad_from_slot_e0224(
                    &slot,
                    [pen, base_rect[1]],
                    [1.0; 4],
                ));
            }
            pen += adv;
        }
        out
    }

    /// 单字形 quad（旧简单面：发射槽在 `origin` 装配、基色白——markup 顶点
    /// 色链经发射面承载）。
    fn glyph_quad(
        &self,
        size: u16,
        ch: char,
        origin: [f32; 2],
        color: [f32; 4],
    ) -> Option<DrawQuad> {
        let slot = self.slot_of(size, ch, false)?;
        Some(crate::render::glyph_quad_from_slot_e0224(
            &slot, origin, color,
        ))
    }

    fn glyph_emit_slot(&self, size: u16, ch: char) -> Option<GlyphEmitSlot> {
        self.slot_of(size, ch, false)
    }

    fn cell_baseline(&self, size: u16, line_advance: f32) -> f32 {
        self.cell_baseline_of(false, size, line_advance)
    }
}

// ─────────────────────────
// 屏 TEXT 帧出字接线（工程装配面——menu_preview/tests 共用）
// ─────────────────────────

/// 屏文本发射产物（quads=槽9 序追加面；计数=结构化不静默面）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScreenTextEmit {
    /// 字形 quad 序（调用方追加进 [`crate::render::DrawList::quads`]）。
    pub quads: Vec<DrawQuad>,
    /// 出字 TEXT 帧数。
    pub frames_emitted: usize,
    /// 跳过 TEXT 帧数（无文本/无字号/矩形不可解——计数承载不静默逐帧行）。
    pub frames_skipped: usize,
    /// 出字帧中 FDF 字体名与实际装载文件一致（E-0236① 恒等绑定命中）。
    pub frames_named_font: usize,
    /// 出字帧中字体名缺失/空/不可装载 → 落默认档 FRIZQT（E-0236① 后果链）。
    pub frames_fallback_font: usize,
    /// 出字帧中 provider 未声明字体文件——选择面未验（不猜，E-0236 未决① 边界）。
    pub frames_font_unverified: usize,
    /// 悬停高亮命中帧数（E-0275⑤ 真值表 Highlight 支——0x200∧悬停）。
    pub frames_hover_hilite: usize,
    /// 帧名接管到 CJK face 的帧数（用户令 2026-11-19 本机实测行为——
    /// 运行期字体钩机械重建：帧名非可装载文件→dfst）。
    pub frames_font_hooked: usize,
    /// 声明了高亮/禁用色的帧数（域B/旗标输入面审计）。
    pub frames_hilite_declared: usize,
}

/// 帧级 face 视图（刀11：CJK 接管——把 [`AtlasGlyphProvider`] 双 cache
/// 按帧级接管门路由成 [`GlyphProvider`] 单面视图；共享图集/页基不变，
/// trait 形状保持 E-0217 单 face 域）。
pub struct FaceView<'p, 'a> {
    provider: &'p AtlasGlyphProvider<'a>,
    cjk: bool,
}

impl GlyphProvider for FaceView<'_, '_> {
    fn advance(&self, size: u16, ch: char) -> Option<f32> {
        let mut cache = self.provider.cell_for(self.cjk).borrow_mut();
        cache.get_or_render(size, ch).ok().map(|e| e.advance)
    }

    fn glyph_quad(
        &self,
        size: u16,
        ch: char,
        origin: [f32; 2],
        color: [f32; 4],
    ) -> Option<DrawQuad> {
        let slot = self.provider.slot_of(size, ch, self.cjk)?;
        Some(crate::render::glyph_quad_from_slot_e0224(
            &slot, origin, color,
        ))
    }

    fn glyph_emit_slot(&self, size: u16, ch: char) -> Option<GlyphEmitSlot> {
        self.provider.slot_of(size, ch, self.cjk)
    }

    fn cell_baseline(&self, size: u16, line_advance: f32) -> f32 {
        self.provider.cell_baseline_of(self.cjk, size, line_advance)
    }

    /// 旧简单整段面（接管路径不走——markup 感知面在 anchored；本臂按
    /// face 视图同形装配，legacy 调用者兼容）。
    fn glyph_quads(&self, text: &str, size: u16, base_rect: [f32; 4]) -> Vec<DrawQuad> {
        let mut pen = base_rect[0];
        let mut out = Vec::new();
        for ch in text.chars() {
            let adv = self.advance(size, ch).unwrap_or(0.0);
            if let Some(slot) = self.glyph_emit_slot(size, ch) {
                out.push(crate::render::glyph_quad_from_slot_e0224(
                    &slot,
                    [pen, base_rect[1]],
                    [1.0; 4],
                ));
            }
            pen += adv;
        }
        out
    }
}

/// 屏 TEXT 帧出字（工程装配面：TEXT 帧→字体参数（E-0224②）→
/// `text_markup_quads_e0224_sized`→字形 quad 序）。
///
/// - 走查=槽9 序镜像（守卫位门/子链递归，见模块声明 1）；文本 quad 由调用方
///   追加 DrawList（本面不改 frameui）。
/// - `y_scale`=全局 Y 分辨率缩放（DAT_6fbbd358；预览工程承载 1.0）。
pub fn emit_screen_text_quads(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host: LayoutRect,
    ui_scale: f32,
    y_scale: f32,
    provider: &AtlasGlyphProvider<'_>,
    hover: Option<FrameId>,
    pressed: Option<FrameId>,
) -> ScreenTextEmit {
    emit_screen_text_quads_with_state(
        arena,
        tree,
        root,
        host,
        ui_scale,
        y_scale,
        provider,
        hover,
        pressed,
        &[],
    )
}

/// 文本帧自适应尺寸真测（E-0315 事实① `CTextFrame::sub[6/7]` 原版语义：
/// GetWidth＝`FUN_6f17fb90` 不折行单行宽、GetHeight＝`FUN_6f17fcd0` 行数×行高
/// ——发射器**同一推进源**（`walk_markup_rows_e0224` + provider face）在
/// `max_width=∞` 下走查；返回 UI 域单位）。宽=各行真实行宽最大值、高=行数×行高，
/// **不加任何余量**（余量只进折行预算，见 [`TEXT_WRAP_SLACK_PX`]）。无文本/无
/// 字号的帧回退确定性估测 [`crate::render::frameui::widgets::default_text_extent_ui`]。
///
/// 控件布局与出字两条求值路径必须同用本函数（2026-12-04 选项对齐刀：旧形控件
/// 布局走英文键名估测——滑条 LEFT←「慢」RIGHT 锚在 zh-CN 下右偏 15.6px、「快」
/// 标签压进滑条；出字路径另加余量逐跳下推）。
pub fn text_extent_of(
    provider: &AtlasGlyphProvider<'_>,
    node: &Node,
    ui_scale: f32,
    y_scale: f32,
) -> [Option<f32>; 2] {
    match text_params(node, ui_scale, y_scale) {
        Some(p) => {
            let face = provider.face_view(provider.cjk_takeover(p.font_name.as_deref()));
            let rows = crate::render::frameui::text::walk_markup_rows_e0224(
                &p.text,
                p.font_size,
                p.font_flags,
                f32::INFINITY,
                [1.0; 4],
                p.char_spacing,
                &face,
            );
            let w_px = rows.iter().map(|r| r.1).fold(0.0f32, f32::max);
            let line_h = crate::font::markup_line_height(p.frame_height, y_scale);
            let h_px = rows.len().max(1) as f32 * line_h;
            [Some(w_px / ui_scale), Some(h_px / ui_scale)]
        }
        None => crate::render::frameui::widgets::default_text_extent_ui(node, None),
    }
}

/// 拥有型真测回调（供 `WidgetRenderOverlay::text_measurer` 消费——控件布局
/// 求值器与出字镜像同源真测；`provider` 随闭包持有，`'static`＝缓存/图集句柄
/// 本就 `'static` 泄漏承载）。
pub fn owned_text_extent_measurer(
    provider: AtlasGlyphProvider<'static>,
    ui_scale: f32,
    y_scale: f32,
) -> Box<TextSizeFn<'static>> {
    Box::new(move |node| text_extent_of(&provider, node, ui_scale, y_scale))
}

/// [`emit_screen_text_quads`] 带控件禁用态入参（E-0275⑤ 槽66 三态真值表
/// 非激活支消费面）：`disabled`＝禁用控件帧集（本帧或祖先∈集=域A
/// ACTIVE 清——非激活 ∧ 无 0x80 施加位 ⇒ 主色灰化 `gray_out`）。
pub fn emit_screen_text_quads_with_state(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host: LayoutRect,
    ui_scale: f32,
    y_scale: f32,
    provider: &AtlasGlyphProvider<'_>,
    hover: Option<FrameId>,
    pressed: Option<FrameId>,
    disabled: &[FrameId],
) -> ScreenTextEmit {
    let mut solver = TextLayoutMirror::new(arena, tree, ui_scale);
    solver.solved.insert(root, Some(host));
    // 文本自适应尺寸（E-0315 事实①）＝[`text_extent_of`]（与控件布局同一真测）。
    let measure = |node: &Node| text_extent_of(provider, node, ui_scale, y_scale);
    solver.text_measure = Some(&measure);
    let mut out = ScreenTextEmit::default();
    emit_frame(
        &mut solver,
        root,
        host,
        ui_scale,
        y_scale,
        provider,
        hover,
        pressed,
        disabled,
        &mut out,
    );
    out
}

/// 帧或其祖先==悬停目标（E-0275⑤ 域A 0x10 悬停位输入：命中目标=注册
/// 控件帧；TEXT 子帧经父链继承高亮——槽66 重建域A 位的帧树传播面）。
/// 本帧或其祖先∈禁用集（E-0275⑤ 域A ACTIVE 位清的输入面——CControl
/// 使能位经子链传播；禁用集=调用方按控件域求值，如 MM 屏 BN/Realm
/// 〔E-0166/E-0296〕）。
fn disabled_frame(arena: &FrameArena, id: FrameId, disabled: &[FrameId]) -> bool {
    let mut cur = Some(id);
    while let Some(c) = cur {
        if disabled.contains(&c) {
            return true;
        }
        cur = arena.body(c).parent;
    }
    false
}

fn frame_under_hover(arena: &FrameArena, id: FrameId, hover: Option<FrameId>) -> bool {
    let Some(target) = hover else { return false };
    let mut cur = Some(id);
    while let Some(c) = cur {
        if c == target {
            return true;
        }
        cur = arena.body(c).parent;
    }
    false
}

/// 布局镜像求值器（模块声明 1：`frameui::LayoutSolver` 槽语义的本地镜像，
/// 消费 [`SlotQuadEval`] 公共面；对拍锚=tests/font_atlas_e0224 真档 backdrop
/// 矩形逐值同值）。
struct TextLayoutMirror<'a> {
    arena: &'a FrameArena,
    tree: &'a FrameTree,
    node_of: std::collections::HashMap<&'a str, NodeId>,
    scale: f32,
    solved: std::collections::HashMap<FrameId, Option<LayoutRect>>,
    solving: Vec<FrameId>,
    /// 文本实测回调（E-0315① `CTextFrame::sub[6/7]` 真实字形度量——发射路径
    /// 经 provider 同一推进源测量；缺席=确定性估测回退）。
    text_measure: Option<&'a dyn Fn(&Node) -> [Option<f32>; 2]>,
}

impl<'a> TextLayoutMirror<'a> {
    fn new(arena: &'a FrameArena, tree: &'a FrameTree, scale: f32) -> Self {
        let mut node_of = std::collections::HashMap::new();
        for node in tree.nodes() {
            if let Some(name) = node.name.as_deref() {
                node_of.insert(name, node.id);
            }
        }
        Self {
            arena,
            tree,
            node_of,
            scale,
            solved: std::collections::HashMap::new(),
            solving: Vec::new(),
            text_measure: None,
        }
    }

    fn node_of_frame(&self, frame: FrameId) -> Option<&'a Node> {
        let name = self.arena.body(frame).fdf_name.as_deref()?;
        self.node_of
            .get(name)
            .map(|&id| self.tree.node(id).expect("节点在树"))
    }

    /// 帧矩形（memo；环=哨兵失败——LayoutSolver 语义同形）。
    fn rect_of_frame(&mut self, frame: FrameId) -> Option<LayoutRect> {
        if let Some(cached) = self.solved.get(&frame) {
            return *cached;
        }
        if self.solving.contains(&frame) {
            return None;
        }
        self.solving.push(frame);
        let solved = self.solve_frame(frame);
        self.solving.pop();
        self.solved.insert(frame, solved);
        solved
    }

    fn rect_of_name(&mut self, name: &str) -> Option<LayoutRect> {
        let frame = self.arena.find_child(name)?;
        self.rect_of_frame(frame)
    }

    /// 槽表装配（SetAllPoints 四角/SetPoint from 槽——`SlotQuadEval::solve`）。
    fn solve_frame(&mut self, frame: FrameId) -> Option<LayoutRect> {
        let node = self.node_of_frame(frame)?;
        let inputs = &node.layout;
        // Button labels and inherited TEXT frames commonly carry only text/font
        // attributes.  Their rectangle is supplied by the owning control; the
        // instantiated frame tree keeps that parent relation even when the
        // expanded node has no local SetPoint/size entries.
        if !inputs.set_all_points
            && inputs.points.is_empty()
            && inputs.width.is_none()
            && inputs.height.is_none()
        {
            return self
                .arena
                .parent(frame)
                .and_then(|parent| self.rect_of_frame(parent));
        }
        let mut slots = [const { None }; ANCHOR_SLOT_COUNT];
        if inputs.set_all_points {
            let parent = self.arena.parent(frame)?;
            let relative = self.rect_of_frame(parent)?;
            for slot in [0usize, 2, 6, 8] {
                slots[slot] = Some(AnchorBinding {
                    anchor: slot as u32,
                    offset: [0.0; 2],
                    relative: Some(relative),
                });
            }
        }
        for p in &inputs.points {
            let relative = self.rect_of_name(&p.name);
            let slot = p.anchor_from;
            if slot < ANCHOR_SLOT_COUNT {
                slots[slot] = Some(AnchorBinding {
                    anchor: p.anchor_to as u32,
                    offset: [p.x as f32, p.y as f32],
                    relative,
                });
            }
        }
        // E-0315 事实①（`CTextFrame::sub[6/7]` 自适应宽高）消费扩展：文本发射
        // 镜像与 frameui 主 walker（`LayoutSolver::solve_frame` 同契约）同源——
        // TEXT 族帧无显式 Width/Height 时以文本度量顶替。发射路径带 provider
        // （真实字形度量＝原版语义：FUN_6f17fb90/fcd0 同一字体度量面）；无
        // provider 面（`frame_rect_px` 对拍/估测承载）回退 `default_text_extent_ui`
        // 确定性估测。缺此分支时所有「单锚+无宽高」静态标签 rect=None 被跳过，
        // 并级联拖死锚在其上的 Value 帧（LAN/Options/Skirmish 标题标签零发射的
        // 根因——2026-12-03 局域网对版窗）。
        let (width_factor, height_factor) = if crate::render::frameui::widgets::is_text_frame(node)
        {
            let measured = match self.text_measure {
                Some(measure) => measure(node),
                None => crate::render::frameui::widgets::default_text_extent_ui(node, None),
            };
            (
                Some(crate::fdf::layout::text_factor_or_measured(
                    self.scale,
                    inputs.width.map(|v| v as f32),
                    measured[0],
                )),
                Some(crate::fdf::layout::text_factor_or_measured(
                    self.scale,
                    inputs.height.map(|v| v as f32),
                    measured[1],
                )),
            )
        } else {
            (
                inputs.width.map(|v| v as f32),
                inputs.height.map(|v| v as f32),
            )
        };
        let eval = SlotQuadEval {
            slots,
            width_factor,
            height_factor,
            scale: self.scale,
        };
        eval.solve()
    }
}

/// 帧矩形像素镜像查取（镜像对拍面：本地镜像 vs `frameui::walk_screen` 装配序
/// ——tests/font_atlas_e0224 消费；`name`=FDF 帧名〔注册表纯查〕）。
pub fn frame_rect_px(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host: LayoutRect,
    ui_scale: f32,
    name: &str,
) -> Option<[f32; 4]> {
    let mut solver = TextLayoutMirror::new(arena, tree, ui_scale);
    solver.solved.insert(root, Some(host));
    let frame = arena.find_child(name)?;
    solver.rect_of_frame(frame).map(|r| layout_to_px(&r, &host))
}

/// 布局矩形 → 像素矩形（顶行在上；`frameui::layout_to_px` 同式——y=宿主高−c
/// 轴换算，模块声明 1 镜像面）。
fn layout_to_px(rect: &LayoutRect, host: &LayoutRect) -> [f32; 4] {
    [
        rect.c[1] - host.c[1],
        host.c[2] - rect.c[2],
        rect.c[3] - host.c[1],
        host.c[2] - rect.c[0],
    ]
}

/// 递归出字（槽9 序镜像：守卫→矩形→TEXT 帧发射→子链）。
fn emit_frame(
    solver: &mut TextLayoutMirror<'_>,
    id: FrameId,
    host: LayoutRect,
    ui_scale: f32,
    y_scale: f32,
    provider: &AtlasGlyphProvider<'_>,
    hover: Option<FrameId>,
    pressed: Option<FrameId>,
    disabled: &[FrameId],
    out: &mut ScreenTextEmit,
) {
    let body = solver.arena.body(id);
    let flags = body.flags_c;
    if (flags & SLOT9_GUARD_VISIBLE_MASK) != 0 || (flags & SLOT9_GUARD_EXTRA_MASK) != 0 {
        return;
    }
    // TEXT 帧发射（矩形=帧全矩形，无内衬——文本不受 Backdrop Insets 面）。
    // TEXTBUTTON/GLUETEXTBUTTON 继承 TEXT；主菜单按钮标签使用这两个派生
    // 类型，不能只按基类精确匹配，否则整屏按钮会只剩背景 quad、没有文字。
    if is_text_frame_kind(solver.arena.body(id).fdf_kind.as_deref()) {
        match (solver.node_of_frame(id), solver.rect_of_frame(id)) {
            (Some(node), Some(rect)) => {
                if let Some(params) = text_params(node, ui_scale, y_scale) {
                    // 三态色选择（E-0275⑤ 槽66 真值表——
                    // [`crate::font::statecolor::select_state_color`] 单源）：
                    // 域A=ACTIVE（激活域恒置——非激活面=控件使能域未建沿
                    // 留）+HOVER（悬停目标=本帧或祖先）；域B bit1=
                    // FontHighlightColor 声明在场（&4 支置位源）；旗标块=
                    // FDF FontFlags（0x200 HIGHLIGHTONMOUSEOVER）。按下位
                    // （域A bit2∧域B=按压高亮）=按压域未建沿留。
                    if params.highlight.is_some() || params.disabled.is_some() {
                        out.frames_hilite_declared += 1;
                    }
                    let a_cur = if disabled_frame(solver.arena, id, disabled) {
                        // 禁用控件=域A ACTIVE 清（E-0275⑤ 真值表非激活支；
                        // E-0166/E-0296 BN 门消费——灰化文字面）。
                        0
                    } else {
                        crate::glue::ctrlrt::domain_a::ACTIVE
                    } | if frame_under_hover(solver.arena, id, hover) {
                        crate::glue::ctrlrt::domain_a::HOVER
                    } else {
                        0
                    } | if frame_under_hover(solver.arena, id, pressed) {
                        crate::glue::ctrlrt::domain_a::PRESSED
                    } else {
                        0
                    };
                    let b_cur = if params.highlight.is_some() {
                        crate::font::statecolor::DOMAIN_B_CUSTOM_COLOR_PRESENT
                    } else {
                        0
                    };
                    let colors = crate::font::statecolor::TextRuntimeColors {
                        color: crate::font::statecolor::pack_argb(
                            params.color[0],
                            params.color[1],
                            params.color[2],
                            params.color[3],
                        ),
                        highlight: params
                            .highlight
                            .map(|c| crate::font::statecolor::pack_argb(c[0], c[1], c[2], c[3]))
                            .unwrap_or(
                                crate::font::statecolor::TextRuntimeColors::CTOR_DEFAULT.highlight,
                            ),
                        disabled: params
                            .disabled
                            .map(|c| crate::font::statecolor::pack_argb(c[0], c[1], c[2], c[3]))
                            .unwrap_or(
                                crate::font::statecolor::TextRuntimeColors::CTOR_DEFAULT.disabled,
                            ),
                    };
                    let selection = crate::font::statecolor::select_state_color(
                        a_cur,
                        b_cur,
                        params.font_flags,
                        &colors,
                    );
                    let color = match selection {
                        crate::font::statecolor::StateColorSelection::Highlight { argb }
                        | crate::font::statecolor::StateColorSelection::Normal { argb }
                        | crate::font::statecolor::StateColorSelection::Grayed { argb }
                        | crate::font::statecolor::StateColorSelection::Disabled { argb } => {
                            if matches!(
                                selection,
                                crate::font::statecolor::StateColorSelection::Highlight { .. }
                            ) {
                                out.frames_hover_hilite += 1;
                            }
                            let b = argb.to_le_bytes();
                            // ARGB 打包（R<<24|G<<16|B<<8|A——低字节=alpha）。
                            [
                                f32::from(b[3]) / 255.0,
                                f32::from(b[2]) / 255.0,
                                f32::from(b[1]) / 255.0,
                                f32::from(b[0]) / 255.0,
                            ]
                        }
                    };
                    // 字体名选择面（E-0236①恒等绑定+E-0275②名→实文件双真路：
                    // 名=装载文件（不分大小写）→Named；miss（语料 FrameFont
                    // 全注册键名/空名）→父链→CScreenFrame FRIZQT 默认档
                    // =DefaultFallback。**选择先于出字**（E-0275 消费序：
                    // 单 face 承载下分类先行，多 face 装载挂此点）。
                    let selection =
                        select_text_font(params.font_name.as_deref(), provider.font_file());
                    match selection {
                        TextFontSelection::Named => out.frames_named_font += 1,
                        TextFontSelection::DefaultFallback => out.frames_fallback_font += 1,
                        TextFontSelection::Unverified => out.frames_font_unverified += 1,
                    }
                    // CJK 接管门（用户令 2026-11-19 本机实测行为——运行期
                    // 字体钩机械重建：名非可装载文件→dfst face）。
                    let cjk = provider.cjk_takeover(params.font_name.as_deref());
                    if cjk {
                        out.frames_font_hooked += 1;
                    }
                    let face = provider.face_view(cjk);
                    let px = layout_to_px(&rect, &host);
                    // 折行预算＝帧宽＋工程容差（容差只进预算，不进帧矩形——
                    // 见 [`TEXT_WRAP_SLACK_PX`]）。
                    let max_width = (px[2] - px[0]).max(0.0) + TEXT_WRAP_SLACK_PX;
                    // 对齐锚（E-0224① db0c0 体：水平=左/中/右沿、垂直=JustV
                    // 三支首基线——模块声明 3；矩形=父帧矩形继承面既有回退，
                    // 不回退）。
                    let quads = text_markup_quads_e0224_anchored(
                        &params.text,
                        params.font_size,
                        params.font_flags,
                        params.align,
                        params.align_v,
                        max_width,
                        color,
                        px,
                        params.frame_height,
                        y_scale,
                        params.char_spacing,
                        &face,
                    );
                    // 阴影面（E-0234①：影先主后逐字形交织+影色单色+alpha=
                    // 基色；Δ=相对偏移×ui_scale 半元舍入，FDF y-up→屏幕
                    // y-down 翻 y）。
                    let quads = match params.shadow {
                        Some(sh) => {
                            let d = shadow_offset_e0234(sh.offset, ui_scale);
                            let color = [sh.rgb[0], sh.rgb[1], sh.rgb[2], params.color[3]];
                            shadow_quads_e0234(&quads, [d[0], -d[1]], color)
                        }
                        None => quads,
                    };
                    out.frames_emitted += 1;
                    out.quads.extend(quads);
                } else {
                    out.frames_skipped += 1;
                }
            }
            _ => out.frames_skipped += 1,
        }
    }
    let children = solver.arena.children(id);
    for child in children {
        emit_frame(
            solver, child, host, ui_scale, y_scale, provider, hover, pressed, disabled, out,
        );
    }
}

fn is_text_frame_kind(kind: Option<&str>) -> bool {
    matches!(kind, Some("TEXT" | "TEXTBUTTON" | "GLUETEXTBUTTON"))
}

/// TEXT 帧字体参数（E-0224② 运行侧参数面消费+E-0234① 阴影面；`None`=无
/// 文本/无字号——跳过计数承载）。属性同名取最后声明（frameui 选型 5 同口径）。
struct TextParams {
    text: String,
    font_size: u16,
    /// 帧高链值入参（FIXEDSIZE=面像素高/y_scale 等价形、否则=字号×ui_scale）。
    frame_height: f32,
    font_flags: u32,
    /// FrameFont 首参＝字体名（E-0236① 恒等绑定输入；缺省 `None` → 默认档）。
    font_name: Option<String>,
    align: crate::font::MarkupAlign,
    /// 垂直对齐（E-0224② FontJustificationV 三名表；缺省 Top=构造零值
    /// 推断级——模块声明 3）。
    align_v: MarkupVAlign,
    color: [f32; 4],
    /// FontHighlightColor 0x16e（E-0275④ &4 支=域B bit1 置位源——
    /// 声明在场即「自定义高亮色在场」）。
    highlight: Option<[f32; 4]>,
    /// FontDisabledColor（E-0275④ &0x100 支=旗标 0x80 置位源）。
    disabled: Option<[f32; 4]>,
    char_spacing: f32,
    /// 阴影面（E-0234① 消费刀）：`Some`=`FontShadowColor` 声明在场（门=
    /// 槽66 `FUN_6f0a9490(4)` 位——位 4 写方=影色 APPLY 推断级；**语料实证**
    /// 主菜单按钮/RealmSelect 文本全带=color+offset 成对声明，无色无影无
    /// 反例）；`rgb`=影色 RGB（**alpha 恒基色**=FUN_6f0dc380 `CONCAT13(ctx+
    /// 0x2f, ctx+0x30)`——声明 A 值〔语料 0.9〕不进此路，6f0e06d0/6f0dfcd0
    /// 的 `+0x33=min(影,基)` 钳链消费端未见=登记沿留）；`offset`=FDF 相对
    /// 两 float（缺省 None 内 (0,0)——ctor float 对 ±1/64 缺省的消费面
    /// 未证，语料无反例）。
    shadow: Option<ShadowFace>,
}

/// 阴影参数面（E-0234①）。
#[derive(Debug, Clone, Copy, PartialEq)]
struct ShadowFace {
    rgb: [f32; 3],
    offset: [f32; 2],
}

/// 属性取值（同名最后声明）。
fn last_prop<'a>(node: &'a Node, name: &str) -> Option<&'a [crate::fdf::Value]> {
    node.properties
        .iter()
        .rev()
        .find(|p| p.name == name)
        .map(|p| p.values.as_slice())
}

/// 属性浮点（Num 字面解析；非数=None）。
fn prop_f32(values: &[crate::fdf::Value]) -> Option<f32> {
    values.first().and_then(|v| match v {
        crate::fdf::Value::Num(s) => s.parse::<f32>().ok(),
        _ => None,
    })
}

/// TEXT 帧字体参数提取（模块声明 2 换算承载；语料形状=E-0103 36 字体属性族：
/// FrameFont `[名,高,串]`/FontColor `R G B[,A]`/FontFlags "名"/JustificationH
/// 名/FontHeight 单值）。`y_scale`=全局 Y 分辨率缩放（FIXEDSIZE 行高源
/// 面像素高/y_scale——E-0224① FUN_6f0cf000 等价形）。
fn text_params(node: &Node, ui_scale: f32, y_scale: f32) -> Option<TextParams> {
    // 文本（编译期字符串域已解析——Node.text；空文本跳过）。
    let text_node = node.text.as_ref()?;
    if text_node.value.is_empty() {
        return None;
    }
    // 字号：FRAME 型 FrameFont 高（values[1]）优先、FontHeight 单值次之
    // （E-0224②：FrameFont 0x17d→def+0x8c=高、FontHeight 0x16d→def+0x194）。
    let frame_font = last_prop(node, "FrameFont");
    let font_height = last_prop(node, "FontHeight");
    let rel = match (frame_font, font_height) {
        (Some(v), _) if v.len() >= 2 => match &v[1] {
            crate::fdf::Value::Num(s) => s.parse::<f32>().ok(),
            _ => None,
        },
        (None, Some(v)) => prop_f32(v),
        _ => None,
    }?;
    // 字号链（模块声明 2）：请求=相对高 × ui_scale（工程承载）→
    // font_pixel_height_e0224（FUN_6f0e1200 体：max(请求,2.0/Y缩放)→round→
    // min(…,32)）。
    let font_size = font_pixel_height_e0224(rel * ui_scale, y_scale);
    let px_height = font_size as f32;
    // 旗标（FDF 位面——markup_walk 内两级映射；"名" 串按空白逐名查八名表）。
    let font_flags = last_prop(node, "FontFlags")
        .and_then(|v| v.first())
        .and_then(|v| match v {
            crate::fdf::Value::Str(s) => Some(s),
            _ => None,
        })
        .map(|s| {
            s.split_whitespace()
                .filter_map(crate::font::fontflags_flag)
                .fold(0u32, |acc, b| acc | b)
        })
        .unwrap_or(0);
    // 字体名（E-0236①：FrameFont 首参＝名，恒等绑定后即开档名候选；名不可装载
    // 时引擎走「柄 0 → 父链 → 默认档」——本面在 provider 已声明文件时计数回退）。
    let font_name = frame_font.and_then(|v| v.first()).and_then(|v| match v {
        crate::fdf::Value::Str(s) => Some(s.clone()),
        _ => None,
    });
    // 行高源（E-0236③：引擎位 4=FIXEDSIZE ∧ ¬(ctx+0x70 & 0x80 斜体)——斜体位在
    // FDF 驱动链静态不可达（E-0220 静态无写方），故 ctx 旗标取 0）。
    let source = line_height_source(font_flags, 0);
    let frame_height = ctx_line_height(source, px_height, px_height, y_scale);
    // 水平对齐（三名表 0/1/2；缺省左=构造零值面）。
    let align = last_prop(node, "FontJustificationH")
        .and_then(|v| v.first())
        .map(|v| match v {
            crate::fdf::Value::Ident(s) => match s.as_str() {
                "JUSTIFYCENTER" => crate::font::MarkupAlign::Center,
                "JUSTIFYRIGHT" => crate::font::MarkupAlign::Right,
                _ => crate::font::MarkupAlign::Left,
            },
            crate::fdf::Value::Num(s) => match s.parse::<i32>().unwrap_or(0) {
                1 => crate::font::MarkupAlign::Center,
                2 => crate::font::MarkupAlign::Right,
                _ => crate::font::MarkupAlign::Left,
            },
            _ => crate::font::MarkupAlign::Left,
        })
        .unwrap_or(crate::font::MarkupAlign::Left);
    // 垂直对齐（E-0224② FontJustificationV 三名表 0x175/0x176/0x177→
    // JUSTIFYTOP/MIDDLE/BOTTOM；缺省 Top=构造零值推断级——模块声明 3）。
    let align_v = last_prop(node, "FontJustificationV")
        .and_then(|v| v.first())
        .map(|v| match v {
            crate::fdf::Value::Ident(s) => match s.as_str() {
                "JUSTIFYMIDDLE" => MarkupVAlign::Middle,
                "JUSTIFYBOTTOM" => MarkupVAlign::Bottom,
                _ => MarkupVAlign::Top,
            },
            crate::fdf::Value::Num(s) => match s.parse::<i32>().unwrap_or(0) {
                1 => MarkupVAlign::Middle,
                2 => MarkupVAlign::Bottom,
                _ => MarkupVAlign::Top,
            },
            _ => MarkupVAlign::Top,
        })
        .unwrap_or(MarkupVAlign::Top);
    // 颜色（FontColor R G B[,A]；缺省 A=1.0——E-0224② setter 缺省面）。
    let color = last_prop(node, "FontColor")
        .map(|v| {
            let f = |i: usize| -> f32 {
                v.get(i)
                    .and_then(|x| match x {
                        crate::fdf::Value::Num(s) => s.parse::<f32>().ok(),
                        _ => None,
                    })
                    .unwrap_or(1.0)
            };
            [f(0), f(1), f(2), if v.len() >= 4 { f(3) } else { 1.0 }]
        })
        .unwrap_or([1.0; 4]);
    // 字符间距（FontCharSpacing 0x17c 单 float；槽66 路径恒 0=缺省）。
    let char_spacing = last_prop(node, "FontCharSpacing")
        .and_then(prop_f32)
        .unwrap_or(0.0);
    // 阴影面（E-0234①）：FontShadowColor 0x173 颜色文法 R G B A（RGB 消费，
    // alpha 恒基色——见 TextParams.shadow 注记）+ FontShadowOffset 0x174 两
    // float（MASK_SET2×2=E-0224② def+0x1e0/+0x1e4 对）。缺 offset=零位移
    // 承载（ctor float 对 ±1/64 消费面未证——语料色/偏移恒成对无反例）。
    let shadow = last_prop(node, "FontShadowColor").map(|v| {
        let f = |i: usize| -> f32 {
            v.get(i)
                .and_then(|x| match x {
                    crate::fdf::Value::Num(s) => s.parse::<f32>().ok(),
                    _ => None,
                })
                .unwrap_or(0.0)
        };
        ShadowFace {
            rgb: [f(0), f(1), f(2)],
            offset: last_prop(node, "FontShadowOffset")
                .map(|v| {
                    [
                        prop_f32(v).unwrap_or(0.0),
                        v.get(1).and_then(prop_value_f32).unwrap_or(0.0),
                    ]
                })
                .unwrap_or([0.0, 0.0]),
        }
    });
    // 高亮/禁用色（E-0275④ 文法 NUM×4；缺席=None——运行色域用 ctor 缺省）。
    let rgba4 = |name: &str| -> Option<[f32; 4]> {
        last_prop(node, name).map(|v| {
            let f = |i: usize| -> f32 {
                v.get(i)
                    .and_then(|x| match x {
                        crate::fdf::Value::Num(st) => st.parse::<f32>().ok(),
                        _ => None,
                    })
                    .unwrap_or(1.0)
            };
            [f(0), f(1), f(2), if v.len() >= 4 { f(3) } else { 1.0 }]
        })
    };
    Some(TextParams {
        text: text_node.value.clone(),
        font_size,
        frame_height,
        font_flags,
        font_name,
        align,
        align_v,
        color,
        highlight: rgba4("FontHighlightColor"),
        disabled: rgba4("FontDisabledColor"),
        char_spacing,
        shadow,
    })
}

/// 单值→f32（FontShadowOffset 第二分量复用）。
fn prop_value_f32(v: &crate::fdf::Value) -> Option<f32> {
    match v {
        crate::fdf::Value::Num(s) => s.parse::<f32>().ok(),
        _ => None,
    }
}
