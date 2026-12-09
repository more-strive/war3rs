//! 字形图集 GlyphProvider 实装（`AtlasGlyphProvider`）与帧级 face 视图（`FaceView`）。

use super::*;
use crate::font::misc_ui::ChatFontFace;

/// 扩展槽数（[`AtlasGlyphProvider::chat_extra`] 数组长度；`Dfst`/`Frizqt`
/// 不占扩展槽——dfst 走 `cjk_cache`、frizqt 走主 cache）。
const CHAT_FACE_EXTRA_SLOTS: usize = 3;

impl ChatFontFace {
    /// 图集键面标记（共享图集 tagging；E-0224① 键域扩面）。
    ///
    /// 既有双面键值**不变**（2026-11-28 追刀⑤「中文文字还是方块」修复键形）：
    /// `Frizqt`=0、`Dfst`=bit31；新三档取 bit30/bit29 组合——size 域随之收窄到
    /// ≤0x1FFF（实际字号 ≤0x40，五族键零碰撞）。
    pub fn atlas_key_tag(self) -> u32 {
        match self {
            Self::Frizqt => 0x0000_0000,
            Self::DfHeiMd => 0x2000_0000,
            Self::DffnB31 => 0x4000_0000,
            Self::Tt5500m => 0xC000_0000,
            Self::Dfst => 0x8000_0000,
        }
    }

    /// 扩展槽下标（仅三扩展档；余档 panic＝调用方前置错误）。
    fn extra_slot(self) -> usize {
        match self {
            Self::DffnB31 => 0,
            Self::Tt5500m => 1,
            Self::DfHeiMd => 2,
            other => panic!("{other:?} 不占扩展槽（dfst 走 cjk_cache、frizqt 走主 cache）"),
        }
    }
}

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
    /// 三档扩展 chat face cache（MENU-EV10 契约①／MENU-EV11 契约①：
    /// `[ChatFonts]` 1=dffn_b31/3=tt5500m_/4=DFHeiMd，槽序＝
    /// [`ChatFontFace::extra_slot`]；None=装载失败结构化缺档，路由走
    /// [`Self::available_or_degrade`] 可用性降级链）。与主 face **共享图集**
    /// （键面标记五族零碰撞——见 [`ChatFontFace::atlas_key_tag`]）。
    chat_extra: [Option<&'a RefCell<GlyphCache<'static>>>; CHAT_FACE_EXTRA_SLOTS],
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
            chat_extra: [None; CHAT_FACE_EXTRA_SLOTS],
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

    /// 声明一档扩展 chat face cache（MENU-EV10 契约①／MENU-EV11 契约①；仅
    /// [`ChatFontFace::DffnB31`]/[`ChatFontFace::Tt5500m`]/[`ChatFontFace::DfHeiMd`]
    /// 三扩展档——`Dfst` 走 [`Self::with_cjk_cache`]、`Frizqt`＝主 face 本体）。
    pub fn with_chat_cache(
        mut self,
        face: ChatFontFace,
        cache: &'a RefCell<GlyphCache<'static>>,
    ) -> Self {
        debug_assert_ne!(face, ChatFontFace::Dfst, "dfst 档走 with_cjk_cache");
        debug_assert_ne!(face, ChatFontFace::Frizqt, "frizqt 档即主 face");
        self.chat_extra[face.extra_slot()] = Some(cache);
        self
    }

    /// face 单元路由（`Dfst` 需 [`Self::with_cjk_cache`] 已声明；三扩展档需对应
    /// [`Self::with_chat_cache`] 已声明——路由站先过 [`Self::available_or_degrade`]
    /// 可用性降级链，本函数 expect 即前置违约）。
    fn cell_for(&self, face: ChatFontFace) -> &RefCell<GlyphCache<'static>> {
        match face {
            ChatFontFace::Frizqt => self.cache,
            ChatFontFace::Dfst => self
                .cjk_cache
                .as_ref()
                .expect("dfst 路由前置=CJK face 已声明"),
            other => self.chat_extra[other.extra_slot()]
                .as_ref()
                .expect("扩展档路由前置=对应 face cache 已声明"),
        }
    }

    /// CJK face 在场则 `Dfst`、缺席降级主 face（R129 编辑框降级先例的承载形）。
    fn cjk_or_main(&self) -> ChatFontFace {
        if self.cjk_cache.is_some() {
            ChatFontFace::Dfst
        } else {
            ChatFontFace::Frizqt
        }
    }

    /// 帧级 CJK 接管门（用户令 2026-11-19：本安装 dz_w3_plugin/version.dll
    /// 运行期字体钩=E-0275③ 装配带 `DAT_6fbb9ca8!=0` 字体名覆写死支的
    /// 运行期真值——帧名字面非可装载文件 ⇒ 接管；名缺席=父链 FRIZQT；
    /// 名==装载文件=恒等）。
    pub(super) fn cjk_takeover(&self, font_name: Option<&str>) -> bool {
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

    /// 编辑框（`CEditBox`）出字面：**屏根继承／槽 0 覆写后的 dfst 路由**（2026-12-08 R129
    /// 用户报障修复；R130 MENU-EV9 获完整二进制机制实证）。
    ///
    /// 依据（E-0334 增补 MENU-EV9 §A/§C 勘误一二）：
    /// - 屏 3 `GamePortEditBox`／屏 8 `PlayerNameEditBox` 无 `EditTextFrame`、无 `EditTextHeight`，
    ///   但屏根继承 `StandardFrameTemplate`（`DecorateFileNames + FrameFont "MasterFont", 0.015`），
    ///   经 `CGlueMgr` ctor 静态安装的 `DAT_6fbb9ca8 = FUN_6f2b7040` 解析为 `Fonts\dfst-m3u.ttf`
    ///   写入屏根 `+0x30`（分支 2）；
    /// - 无模板裸根落槽 0 分支 4，全局缺省槽 0/1 亦由 `FUN_6f0280e0` 读 `UI\MiscUI.txt [Misc] FontTexture`
    ///   覆写为 `Fonts\dfst-m3u.ttf`（勘误二）。
    ///
    /// 帧名门（[`Self::cjk_takeover`]）不适用：编辑框主文字帧 `+0x254` 无自有帧字体名，故本面按
    /// CJK face 是否在场路由；缺席（装载失败降级）＝主 face，豆腐面如实不造替身。
    pub fn editbox_face_view(&self) -> FaceView<'_, 'a> {
        FaceView {
            provider: self,
            face: self.cjk_or_main(),
        }
    }

    /// 11 站无名代码建帧（类II 5 宿主 9 站＋类III 2 宿主 2 站，如 `CMainMenu+0x24c` 版本串、
    /// `CTitle` `"Warcraft III"`）出字面（MENU-EV9 §C.4 / 契约 MF-3）：
    /// 中文语料下两路父链终点（`StandardFrameTemplate` 屏根分支 2 `MasterFont→dfst @ ~0.015f`、
    /// 裸根槽 0 分支 4 `[Misc] FontTexture→dfst @ 0.012f`）全落 `Fonts\dfst-m3u.ttf`；
    /// CJK face 缺席时如实降级为主 face。
    pub fn unnamed_code_frame_face_view(&self) -> FaceView<'_, 'a> {
        FaceView {
            provider: self,
            face: self.cjk_or_main(),
        }
    }

    /// 类I 显式 Skin 通道出字面（MENU-EV9 §C.3：20 宿主 31 站——`FUN_6f0a9560` 建帧后
    /// 显式 `FUN_6f324ad0("MasterFont") → FUN_6f09ce60`；屏 9 地图列表行
    /// `CListBoxItemWar3` 显示名 `+0x1ec`／玩家数角标 `+0x200`＝E-0317 增补补事实④
    /// 字节钉，字号分别读 `[FontHeights] MapListBoxItem`／`MapListBoxMaxPlayers`）：
    /// `MasterFont` 经版本化名解析落 skins `[Default] MasterFont = dfst`
    /// （E-0275②；MENU-EV9 §B.2 回退链同终点）；CJK face 缺席时如实降级主 face。
    pub fn master_font_skin_face_view(&self) -> FaceView<'_, 'a> {
        FaceView {
            provider: self,
            face: self.cjk_or_main(),
        }
    }

    /// 按已解析字体路径路由 face 视图（MENU-EV10 契约①／MENU-EV11 契约①：屏 11
    /// `GameChatroom ChatEditBox` 消费 `FUN_6f2a1f40` 产物——五档映射
    /// `0=dfst-m3u / 1=dffn_b31 / 2=frizqt__ / 3=tt5500m_ / 4=DFHeiMd`；越界/miss
    /// 回退＝解析原始名 `MasterFont`→skins `[Default]`＝dfst（E-0275②，MENU-EV10
    /// §A.4 机制化），故回退路径同落 `Dfst` 档）。
    ///
    /// 可用性降级链（结构化缺档，不静默同 face）：目标扩展档 cache 未声明→
    /// `Dfst`（父链槽 0 终点推定——MENU-EV9 §C.4：`GameChatroom` 无
    /// `StandardFrameTemplate`，编辑框 8 帧无自有字体时父链落槽 0 缺省 dfst；
    /// **沿留登记**：引擎对字体文件装载失败的运行期真值未取证）；`Dfst` 缺席→
    /// 主 face（R129 降级先例）。
    pub fn face_view_for_font_path(&self, font_path: &str) -> FaceView<'_, 'a> {
        let wanted = ChatFontFace::from_resolved_font_path(font_path);
        FaceView {
            provider: self,
            face: self.available_or_degrade(wanted),
        }
    }

    /// 目标 face 的可用性降级链（见 [`Self::face_view_for_font_path`] 注记）。
    fn available_or_degrade(&self, wanted: ChatFontFace) -> ChatFontFace {
        match wanted {
            ChatFontFace::Frizqt => ChatFontFace::Frizqt,
            ChatFontFace::Dfst => self.cjk_or_main(),
            other => {
                if self.chat_extra[other.extra_slot()].is_some() {
                    other
                } else {
                    self.cjk_or_main()
                }
            }
        }
    }

    /// 帧级 face 视图（[`FaceView`]：`cjk=false`＝主 face、`true`＝CJK face 的
    /// `GlyphProvider` 单面——屏出字与验收共用同一构造；`cjk=true` 需已声明
    /// [`Self::with_cjk_cache`]）。
    pub fn face_view(&self, cjk: bool) -> FaceView<'_, 'a> {
        FaceView {
            provider: self,
            face: if cjk {
                ChatFontFace::Dfst
            } else {
                ChatFontFace::Frizqt
            },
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
    fn ascender_px(&self, face: ChatFontFace, size: u16) -> i32 {
        let m = self.cell_for(face).borrow().face().metrics();
        ascender_px_e0236(m.ascender, m.descender, size)
    }

    /// 行格内基线（[`GlyphProvider::cell_baseline`] 真身）：`ascender × (行高/
    /// 像素高)`——`fVar22`＝`FUN_6f0d0310 出值/+0x1b0` 缩放同式。
    fn cell_baseline_of(&self, face: ChatFontFace, size: u16, line_advance: f32) -> f32 {
        self.ascender_px(face, size) as f32 * (line_advance / size as f32)
    }

    /// 发射槽（glyph_emit_slot 本体；栅格失败=无槽）。
    fn slot_of(&self, size: u16, ch: char, face: ChatFontFace) -> Option<GlyphEmitSlot> {
        // 五族 face 键位（共享图集 tagging：主 face=0、dfst=bit31、三扩展档
        // bit30/bit29 组合——见 [`ChatFontFace::atlas_key_tag`]；size 域 ≤0x1FFF）。
        let key = glyph_cache_key(size, ch) | face.atlas_key_tag();
        // 度量面（缓存命中不重栅格；失败=无槽，发射方回退/跳过）。
        let (bearing_x, bearing_y, width, rows) = {
            let mut cache = self.cell_for(face).borrow_mut();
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
            glyph_cell_place_e0150(cell_h, self.ascender_px(face, size), bearing_y, rows_shown);
        debug_assert_eq!(a - b, self.ascender_px(face, size) - bearing_y);
        // 放置面（图集命中不重打包；miss=栅格入缓存后 shelf 追加）。
        // 注：查面先析出值再分支——match 暂不变借用会覆盖 None 臂的
        // borrow_mut（RefCell 双借用冲突）。
        let cached = self.atlas.borrow().placement(key);
        let placement = match cached {
            Some(p) => p,
            None => {
                // 像素与度量同源：按 face 单元路由取缓存（主=FRIZQT、CJK=dfst、
                // 三扩展档=chat_extra），并以带面标记的键登记放置。2026-11-28 追刀⑤
                // （用户回执「中文文字还是方块」）：旧形在此取主 face 缓存、且
                // `ensure_glyph` 只按不带标记的键登记——接管帧的汉字显示 FRIZQT 的
                // 缺字方块，带标记键永不命中。
                let mut cache = self.cell_for(face).borrow_mut();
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
            if let Some(slot) = self.slot_of(size, ch, ChatFontFace::Frizqt) {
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
        let slot = self.slot_of(size, ch, ChatFontFace::Frizqt)?;
        Some(crate::render::glyph_quad_from_slot_e0224(
            &slot, origin, color,
        ))
    }

    fn glyph_emit_slot(&self, size: u16, ch: char) -> Option<GlyphEmitSlot> {
        self.slot_of(size, ch, ChatFontFace::Frizqt)
    }

    fn cell_baseline(&self, size: u16, line_advance: f32) -> f32 {
        self.cell_baseline_of(ChatFontFace::Frizqt, size, line_advance)
    }
}

/// 帧级 face 视图（刀11：CJK 接管——把 [`AtlasGlyphProvider`] 五族 face cache
/// 按帧级路由成 [`GlyphProvider`] 单面视图；共享图集/页基不变，trait 形状保持
/// E-0217 单 face 域）。
pub struct FaceView<'p, 'a> {
    provider: &'p AtlasGlyphProvider<'a>,
    face: ChatFontFace,
}

impl GlyphProvider for FaceView<'_, '_> {
    fn advance(&self, size: u16, ch: char) -> Option<f32> {
        let mut cache = self.provider.cell_for(self.face).borrow_mut();
        cache.get_or_render(size, ch).ok().map(|e| e.advance)
    }

    fn glyph_quad(
        &self,
        size: u16,
        ch: char,
        origin: [f32; 2],
        color: [f32; 4],
    ) -> Option<DrawQuad> {
        let slot = self.provider.slot_of(size, ch, self.face)?;
        Some(crate::render::glyph_quad_from_slot_e0224(
            &slot, origin, color,
        ))
    }

    fn glyph_emit_slot(&self, size: u16, ch: char) -> Option<GlyphEmitSlot> {
        self.provider.slot_of(size, ch, self.face)
    }

    fn cell_baseline(&self, size: u16, line_advance: f32) -> f32 {
        self.provider
            .cell_baseline_of(self.face, size, line_advance)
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
