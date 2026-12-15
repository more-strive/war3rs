//! E-0224 字形图集 AtlasProvider+预览出字消费验收（P1 续三班·线A 消费刀，
//! 纯消费零新 E-ID，2026-11-13；新文件不并既有套件）。
//!
//! 证据（全部既有在库，零新取证）：
//! - docs/evidence/e0224.md + evidence/summaries/e0224-ctextframe-params.txt
//!   （90/90 双跑同哈希 b5f60ac0…）：①UV 四域 `{+0x48,+0x4c,+0x50,+0x54}`
//!   两两对写（事实③〔问①〕）——atlas 页内子矩形按对写映射供 [`GlyphEmitSlot`]；
//!   ②TEXT 帧→字体参数双对象域（事实②〔问②〕）——FontHeight/FrameFont/
//!   FontColor/FontFlags/FontCharSpacing/JustificationH 消费；③行高/行进
//!   （事实①〔问③〕）；④断点偏好（事实④，`markup_walk` 升级面）。
//! - E-0105（FRIZQT__.TTF 真档锚）+ E-0150（FreeType 2 装载链）+ E-0217
//!   （GlyphCache 缓存键 `(size<<16)|char`/advance float）——真字形栅格面。
//! - E-0216/E-0140/E-0143/E-0222（槽9 序/SlotQuadEval/SetPoint）——屏出字
//!   走查镜像对拍面。
//! - 工程胶水声明面（atlas 打包/像素承载/字号换算/走查镜像）：
//!   `render::atlas`+`font::raster` 追加段模块头——本档只验接缝形状，不冒充
//!   原版内部结构。
//!
//! 分档：默认段=无门+render 门（provider 接口形状——AtlasGlyphProvider 实装
//! 在 fontraster 门内，默认档以同形状假 provider 锚定接缝契约）；真档段=
//! `#[cfg(feature = "fontraster")]` 门内（语料缺失显式 skip-with-reason；
//! 无新增绝对像素锚——双实例对跑等值，循 font_emit_e0224/fontraster_e0217
//! 先例）。

#[cfg(feature = "fontraster")]
mod common;

use war3::render::{
    glyph_quad_from_slot_e0224, glyph_uv_e0224, text_markup_quads_e0224, DrawQuad, GlyphEmitSlot,
    GlyphProvider,
};

const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

// ─────────────────────────
// 默认段：provider 接口形状（AtlasGlyphProvider 必须满足的接缝契约——
// glyph_emit_slot 槽供给/glyph_quad_from_slot_e0224 装配/命中不重打包形状；
// 默认档路径 GlyphProvider 仍是 NoGlyphs——frameui 既有面零改动）
// ─────────────────────────

/// 假图集 provider（接口形状锚：placement 表=手造子矩形+纹理下标；
/// 命中计数观测重打包面）。
struct FakeAtlasProvider {
    placements: std::cell::RefCell<std::collections::BTreeMap<char, ([f32; 4], u32, [f32; 4])>>,
    page_base: u32,
    packs: std::cell::Cell<u64>,
}

impl FakeAtlasProvider {
    fn new(page_base: u32) -> Self {
        Self {
            placements: std::cell::RefCell::new(std::collections::BTreeMap::new()),
            page_base,
            packs: std::cell::Cell::new(0),
        }
    }
}

impl GlyphProvider for FakeAtlasProvider {
    fn advance(&self, _size: u16, ch: char) -> Option<f32> {
        self.placements.borrow().contains_key(&ch).then_some(10.0)
    }
    fn glyph_quads(&self, _text: &str, _size: u16, _base_rect: [f32; 4]) -> Vec<DrawQuad> {
        Vec::new()
    }
    fn glyph_emit_slot(&self, _size: u16, ch: char) -> Option<GlyphEmitSlot> {
        let mut map = self.placements.borrow_mut();
        let entry = match map.get(&ch) {
            Some(e) => *e,
            None => {
                // miss=打包一次（packs 计数）；命中不重打包。
                self.packs.set(self.packs.get() + 1);
                let e = (
                    [0.125, 0.25, 0.375, 0.75], // uv_domains 原生序占位。
                    self.page_base,
                    [1.0, -12.0, 9.0, 0.0], // 8×12 字形窗，基线上 12。
                );
                map.insert(ch, e);
                e
            }
        };
        Some(GlyphEmitSlot {
            uv_domains: entry.0,
            texture: entry.1,
            dst: entry.2,
        })
    }
}

/// 接口形状：槽供给→`glyph_quad_from_slot_e0224` 装配（UV 对写/纹理下标/
/// dst 随笔位平移）+ `text_markup_quads_e0224` 端到端（命中不重打包=packs
/// 计数不增）+ NoGlyphs 缺省 None（默认档路径零字形）。
#[test]
fn default_tier_provider_interface_shape() {
    let provider = FakeAtlasProvider::new(3);
    // 单槽装配形状（E-0224③ 对合面——glyph_uv_e0224 四域对写）。
    let slot = provider.glyph_emit_slot(16, 'a').expect("槽供给");
    assert_eq!(slot.texture, 3, "纹理下标=页基+页索引");
    let q = glyph_quad_from_slot_e0224(&slot, [100.0, 50.0], WHITE);
    assert_eq!(q.dst, [101.0, 38.0, 109.0, 50.0], "dst=槽偏置+笔位");
    assert_eq!(q.uv, glyph_uv_e0224([0.125, 0.25, 0.375, 0.75]));
    assert_eq!(q.uv, [0.25, 0.375, 0.75, 0.125]);
    // 端到端：同字符多 quad 复用同槽（命中不重打包）。
    assert_eq!(provider.packs.get(), 1, "首查=一次打包");
    let quads = text_markup_quads_e0224(
        "aa",
        16,
        0,
        war3::font::MarkupAlign::Left,
        f32::INFINITY,
        WHITE,
        [0.0, 0.0],
        16.0,
        1.0,
        &provider,
    );
    assert_eq!(quads.len(), 2);
    assert_eq!(provider.packs.get(), 1, "命中不重打包（packs 不增）");
    assert_eq!(quads[0].dst, [1.0, -12.0, 9.0, 0.0]);
    assert_eq!(
        quads[1].dst,
        [11.0, -12.0, 19.0, 0.0],
        "笔位推进=advance 10"
    );
    // 默认档路径：NoGlyphs 槽缺省 None（frameui 既有面零改动）。
    assert!(war3::render::NoGlyphs.glyph_emit_slot(16, 'a').is_none());
}

// ─────────────────────────
// 真档段（fontraster 门内）：FRIZQT 字形→atlas 打包→glyph_emit_slot UV/几何
// 断言+页填充不重叠+镜像对拍+屏出字对拍
// ─────────────────────────

#[cfg(feature = "fontraster")]
mod real_corpus {
    use super::*;
    use common::sha256;
    use std::path::Path;
    use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
    use war3::fdf::dfa::Dfa;
    use war3::fdf::layout::LayoutRect;
    use war3::fdf::tree::{Definitions, FrameTree, TreeCompiler};
    use war3::fdf::value::ValueFaces;
    use war3::font::raster::{FreetypeLibrary, GlyphAtlas, GlyphCache};
    use war3::glue::{builders, screenmgr};
    use war3::mpq::{crypt::CryptTable, Archive};
    use war3::pe::PeImage;
    use war3::render::frameui::{
        font_pixel_height_e0224, text_markup_quads_e0224_anchored, MarkupVAlign,
        SLOT9_GUARD_EXTRA_MASK, SLOT9_GUARD_VISIBLE_MASK,
    };
    use war3::render::{
        backdrop_background, emit_screen_text_quads, frame_rect_px, walk_screen,
        AtlasGlyphProvider, DrawQuad,
    };

    const INSTALL: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/WarcraftIIIFrozenThrone"
    );
    const FRIZQT_LEN: usize = 62_316;
    const FRIZQT_SHA256: &str = "8f798feb09a0e9dc97daf0a54b52a9a1a7b4cf7103fcb2aa1566ab36ac4dc41c";
    const PAGE: u32 = 256;

    fn hex(bytes: &[u8]) -> String {
        let mut s = String::with_capacity(bytes.len() * 2);
        for b in bytes {
            s.push_str(&format!("{b:02x}"));
        }
        s
    }

    /// 真档 FRIZQT（E-0105 锚核对；缺失显式 skip-with-reason）。
    fn frizqt_from_mpq() -> Option<Vec<u8>> {
        let path = Path::new(INSTALL).join("war3.mpq");
        if !path.exists() {
            eprintln!("skip-with-reason: corpus missing: {}", path.display());
            return None;
        }
        let crypt = CryptTable::new();
        let mut arch = match Archive::open(&path) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("skip-with-reason: war3.mpq open failed: {e}");
                return None;
            }
        };
        let data = match arch.read_file(&crypt, b"Fonts\\FRIZQT__.TTF") {
            Ok(d) => d,
            Err(e) => {
                eprintln!("skip-with-reason: FRIZQT__.TTF extract failed: {e}");
                return None;
            }
        };
        assert_eq!(data.len(), FRIZQT_LEN, "FRIZQT__.TTF 解出长度（E-0105 锚）");
        assert_eq!(hex(&sha256(&data)), FRIZQT_SHA256, "FRIZQT__.TTF SHA-256");
        Some(data)
    }

    /// 独立运行期（lib→face→cache+atlas；双实例对跑用）。
    fn fresh_runtime(ttf: &[u8]) -> (GlyphCache<'static>, GlyphAtlas) {
        let lib = Box::leak(Box::new(FreetypeLibrary::init().expect("FT_Init_FreeType")));
        let face = lib.new_memory_face(ttf.to_vec()).expect("face");
        (GlyphCache::new(face), GlyphAtlas::new(PAGE))
    }

    /// 两矩形是否相交（页填充不重叠断言面；闭区间边沿接触=不重叠）。
    fn overlaps(a: (u32, u32, u32, u32), b: (u32, u32, u32, u32)) -> bool {
        let (ax, ay, aw, ah) = a;
        let (bx, by, bw, bh) = b;
        ax < bx + bw && bx < ax + aw && ay < by + bh && by < ay + ah
    }

    /// E-0224 事实③的在窗 HUD 接缝。强制缩小页以覆盖一次发射跨多页。
    /// 对照为已验证的 CPU 字形页，不依赖屏幕观感或截图。
    #[test]
    fn hud_atlas_sync_updates_bound_page_before_adding_pages() {
        use war3::render::{atlas::GpuGlyphAtlas, headless_instance, pollster, wgpu, BlitPipeline};

        let Some(ttf) = frizqt_from_mpq() else {
            return;
        };
        let instance = headless_instance();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            force_fallback_adapter: true,
            ..Default::default()
        }))
        .expect("offscreen adapter");
        let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))
            .expect("offscreen device");
        let blit = BlitPipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
        let read = |texture: &wgpu::Texture| {
            blit.render_to_rgba8(&device, &queue, texture, texture.width(), texture.height())
                .expect("read atlas")
        };
        let (mut cache, _) = fresh_runtime(&ttf);
        let mut atlas = GlyphAtlas::new(64);
        let mut gpu = GpuGlyphAtlas::default();
        assert_eq!(gpu.sync(&device, &queue, &atlas), 0);

        atlas.ensure_glyph(&mut cache, 16, '1').unwrap();
        assert_eq!(gpu.sync(&device, &queue, &atlas), 1);
        let bound = gpu.textures()[0].clone();
        let first = read(&bound);
        assert!(first.iter().any(|&b| b != 0));
        assert!(first == atlas.pages()[0].pixels);

        let next = atlas.ensure_glyph(&mut cache, 16, '2').unwrap();
        assert_eq!(next.page, 0);
        assert!(first != atlas.pages()[0].pixels);
        assert_eq!(gpu.sync(&device, &queue, &atlas), 1);
        assert!(
            read(&bound) == atlas.pages()[0].pixels,
            "原绑定须读到新增数字"
        );
        atlas.ensure_glyph(&mut cache, 16, '2').unwrap();
        assert_eq!(gpu.sync(&device, &queue, &atlas), 0);

        let before = read(&bound);
        for ch in '!'..='~' {
            atlas.ensure_glyph(&mut cache, 16, ch).unwrap();
        }
        assert!(atlas.pages().len() >= 3);
        assert!(before != atlas.pages()[0].pixels);
        assert_eq!(gpu.sync(&device, &queue, &atlas), atlas.pages().len());
        assert_eq!(gpu.textures().len(), atlas.pages().len());
        assert!(
            read(&bound) == atlas.pages()[0].pixels,
            "跨页帧仍要更新原末页"
        );
        for (i, page) in atlas.pages().iter().enumerate() {
            assert!(read(&gpu.textures()[i]) == page.pixels, "页 {i} 回读不符");
        }
    }

    // ── ① 打包/命中不重打包/页填充不重叠/像素承载 ──

    /// 真档打包：placement 页界内、成对不重叠、页像素=GlyphEntry 位图同值
    /// （自洽承载——无绝对像素锚）、空白字形 1×1 占位、命中不重打包
    /// （placement 同值+misses 计数不增）。
    #[test]
    fn atlas_pack_and_hit_no_repack() {
        let Some(ttf) = frizqt_from_mpq() else {
            return;
        };
        let (mut cache, mut atlas) = fresh_runtime(&ttf);
        let mut placements = Vec::new();
        // 打包字符集＝FRIZQT 有字形字符（**E-0217⑦ 勘正，2026-12-10 FONT-W**：
        // 原 '中' 按 FT2 默认渲染 .notdef 方块入图集＝旧缺陷行为——引擎侧
        // idx==0 装载失败不产字形，缺字字符在发射层完全消失；打包机制覆盖面
        // 由七枚拉丁字形等价承载，缺字面另断言于下）。
        for ch in ['W', 'a', '3', 'g', 'I', ' ', '|'] {
            let p = atlas
                .ensure_glyph(&mut cache, 16, ch)
                .unwrap_or_else(|e| panic!("ensure_glyph {ch}: {e}"));
            placements.push((ch, p));
            assert!(p.x + p.width <= PAGE && p.y + p.height <= PAGE, "页界内");
        }
        // E-0217⑦ 缺字支：FRIZQT 汉字 charmap 未命中→ensure_glyph 传播
        // MissingGlyph（`FUN_6f0e2b10` idx==0 站 0x6f0e2b4b 的结构化对应），
        // 不产放置不入图集。
        let zh_err = atlas.ensure_glyph(&mut cache, 16, '中').unwrap_err();
        assert!(
            matches!(zh_err, war3::font::raster::RasterError::MissingGlyph('中')),
            "缺字=MissingGlyph（无 .notdef 替换）：{zh_err}"
        );
        // 成对不重叠（shelf 打包不变量）。
        for i in 0..placements.len() {
            for j in (i + 1)..placements.len() {
                let (_, a) = placements[i];
                let (_, b) = placements[j];
                let ra = (a.x, a.y, a.width, a.height);
                let rb = (b.x, b.y, b.width, b.height);
                assert!(!overlaps(ra, rb), "重叠 {ra:?}×{rb:?}");
            }
        }
        // 页像素=缓存位图同值（coverage 四通道同值写——自洽锚）。
        let entry = cache.get_or_render(16, 'W').expect("W");
        let p = atlas
            .placement(war3::render::glyph_cache_key(16, 'W'))
            .expect("W 放置");
        let page = &atlas.pages()[p.page as usize];
        for row in 0..entry.rows {
            for col in 0..entry.width {
                let cov = entry.bitmap[(row * entry.width + col) as usize];
                let off = (((p.y + row) * page.width + (p.x + col)) * 4) as usize;
                assert_eq!(
                    &page.pixels[off..off + 4],
                    &[cov, cov, cov, cov],
                    "coverage 四通道同值（{row},{col}）"
                );
            }
        }
        // 空白字形（width/rows=0）：1×1 占位、页像素保持 0。
        let sp = atlas
            .placement(war3::render::glyph_cache_key(16, ' '))
            .expect("空格放置");
        assert_eq!((sp.width, sp.height), (1, 1), "空格 1×1 占位");
        // 命中不重打包：同键再查=同放置、缓存 miss 计数不增。
        let misses0 = cache.misses();
        let pages0 = atlas.pages().len();
        let p_again = atlas.ensure_glyph(&mut cache, 16, 'W').expect("再查");
        assert_eq!(p_again, p, "命中同放置");
        assert_eq!(cache.misses(), misses0, "缓存命中不重栅格");
        assert_eq!(atlas.pages().len(), pages0, "命中不新页");
    }

    // ── ② AtlasGlyphProvider：glyph_emit_slot UV 四域/纹理下标/几何 ──

    /// provider 槽面：UV 四域=页内子矩形归一（原生序对写）、纹理=页基+页、
    /// dst=轴承/尺寸基线系、advance=缓存同源、装配 quad 逐值对拍。
    #[test]
    fn provider_slot_uv_geometry() {
        let Some(ttf) = frizqt_from_mpq() else {
            return;
        };
        let (cache, atlas) = fresh_runtime(&ttf);
        let cache = std::cell::RefCell::new(cache);
        let atlas = std::cell::RefCell::new(atlas);
        let provider = AtlasGlyphProvider::new(&cache, &atlas, 7);
        let size = 16;
        let ch = 'W';
        let slot = provider.glyph_emit_slot(size, ch).expect("槽");
        let key = war3::render::glyph_cache_key(size, ch);
        let p = atlas.borrow().placement(key).expect("放置");
        let pw = atlas.borrow().pages()[p.page as usize].width as f32;
        let ph = atlas.borrow().pages()[p.page as usize].height as f32;
        let (u0, u1) = (p.x as f32 / pw, (p.x + p.width) as f32 / pw);
        let (v0, v1) = (p.y as f32 / ph, (p.y + p.height) as f32 / ph);
        // 四域原生序 [+0x48,+0x4c,+0x50,+0x54]=[v_bottom,u_left,v_top,u_right]。
        assert_eq!(slot.uv_domains, [v1, u0, v0, u1], "四域=子矩形归一原生序");
        assert_eq!(slot.texture, 7 + p.page, "纹理=页基+页索引");
        let (bearing_x, bearing_y, bw, rows, advance) = {
            let mut guard = cache.borrow_mut();
            let e = guard.get_or_render(size, ch).expect("条目");
            (e.bearing_x, e.bearing_y, e.width, e.rows, e.advance)
        };
        assert_eq!(
            slot.dst,
            [
                bearing_x as f32,
                -(bearing_y as f32),
                bearing_x as f32 + bw as f32,
                -(bearing_y as f32) + rows as f32,
            ],
            "dst=轴承/尺寸（基线系）"
        );
        // 装配 quad：UV 对写+dst 平移（E-0224③ 面对合）。
        let q = glyph_quad_from_slot_e0224(&slot, [10.0, 20.0], WHITE);
        assert_eq!(q.uv, glyph_uv_e0224(slot.uv_domains));
        assert_eq!(q.uv, [u0, v0, u1, v1], "装配角序=u_left/v_top 起");
        assert_eq!(q.texture, slot.texture);
        // advance 同源（provider 旧面）。
        assert_eq!(provider.advance(size, ch), Some(advance));
        // 命中不重打包（第二查=同槽）。
        let slot2 = provider.glyph_emit_slot(size, ch).expect("再查槽");
        assert_eq!(slot2, slot);
    }

    // ── ③ 端到端发射 + 双实例对跑等值（无绝对像素锚纪律） ──

    /// `text_markup_quads_e0224`×AtlasGlyphProvider 端到端：quad 序几何/
    /// UV/纹理自洽；独立双实例对跑 quad 序逐值同值。
    #[test]
    fn provider_emit_end_to_end_and_dual_run() {
        let Some(ttf) = frizqt_from_mpq() else {
            return;
        };
        let (cache, atlas) = fresh_runtime(&ttf);
        let cache = std::cell::RefCell::new(cache);
        let atlas = std::cell::RefCell::new(atlas);
        let provider = AtlasGlyphProvider::new(&cache, &atlas, 0);
        let quads = text_markup_quads_e0224(
            "Warcraft III|n|CFFFED312go|r",
            16,
            0,
            war3::font::MarkupAlign::Left,
            f32::INFINITY,
            WHITE,
            [3.0, 7.0],
            16.0,
            1.0,
            &provider,
        );
        assert_eq!(quads.len(), "Warcraft IIIgo".chars().count());
        // 行进缺省（E-0224①）：行1 笔位基线=+16（dst 顶=基线−轴承，逐字轴承
        // 差由条目折算——笔位=dst[1]+bearing_y）。
        let n = "Warcraft III".chars().count();
        let b0 = cache
            .borrow_mut()
            .get_or_render(16, 'W')
            .expect("W")
            .bearing_y as f32;
        let bg = cache
            .borrow_mut()
            .get_or_render(16, 'g')
            .expect("g")
            .bearing_y as f32;
        let pen0 = quads[0].dst[1] + b0;
        let pen1 = quads[n].dst[1] + bg;
        assert_eq!(pen1 - pen0, 16.0, "行1 基线=+行高 16");
        // 纹理下标界内（页集=发射期全集；载荷面在 ⑤ 屏对拍核）。
        for q in &quads {
            assert!((q.texture as usize) < provider.page_count(), "纹理下标界内");
        }
        // 双实例对跑等值（独立 cache+atlas+provider）。
        let (cache2, atlas2) = fresh_runtime(&ttf);
        let cache2 = std::cell::RefCell::new(cache2);
        let atlas2 = std::cell::RefCell::new(atlas2);
        let provider2 = AtlasGlyphProvider::new(&cache2, &atlas2, 0);
        let quads2 = text_markup_quads_e0224(
            "Warcraft III|n|CFFFED312go|r",
            16,
            0,
            war3::font::MarkupAlign::Left,
            f32::INFINITY,
            WHITE,
            [3.0, 7.0],
            16.0,
            1.0,
            &provider2,
        );
        assert_eq!(quads, quads2, "双跑 quad 序逐值同值");
    }

    // ── ④ 多字形页填充：shelf 逐页不重叠/界内（满页翻页面） ──

    /// 多尺寸 ASCII 全量打包：放置两两不重叠、全页界内、（体量足够时）翻页。
    #[test]
    fn atlas_shelf_fill_multi_page() {
        let Some(ttf) = frizqt_from_mpq() else {
            return;
        };
        let (mut cache, mut atlas) = fresh_runtime(&ttf);
        let mut all = Vec::new();
        for size in [16u16, 24, 32] {
            for code in 0x21u32..0x7f {
                let ch = char::from_u32(code).expect("ASCII");
                let p = atlas
                    .ensure_glyph(&mut cache, size, ch)
                    .unwrap_or_else(|e| panic!("ensure {size}/{ch}: {e}"));
                all.push(p);
            }
        }
        for p in &all {
            assert!(
                p.x + p.width <= atlas.pages()[p.page as usize].width
                    && p.y + p.height <= atlas.pages()[p.page as usize].height,
                "页界内"
            );
        }
        for i in 0..all.len() {
            for j in (i + 1)..all.len() {
                if all[i].page != all[j].page {
                    continue;
                }
                let a = (all[i].x, all[i].y, all[i].width, all[i].height);
                let b = (all[j].x, all[j].y, all[j].width, all[j].height);
                assert!(!overlaps(a, b), "同页重叠 {a:?}×{b:?}");
            }
        }
        // 3×95 真档字形体量足够触发翻页（256 页惯例下）。
        assert!(
            atlas.pages().len() > 1,
            "翻页面（pages={})",
            atlas.pages().len()
        );
    }

    // ── ⑤ 屏出字对拍：镜像矩形=walk_screen 装配序 + MainMenu 全链 glyph quads ──

    /// 真档 MainMenuFrame 全链（frameui_e0216 先例）。
    fn menu_chain() -> Option<(TreeCompiler, FrameTree, FrameArena, FrameId)> {
        let game = Path::new(INSTALL).join("Game.dll");
        if !game.exists() || !Path::new(INSTALL).join("war3.mpq").exists() {
            eprintln!("skip-with-reason: 真档语料缺失（Game.dll/war3.mpq）");
            return None;
        }
        let data = std::fs::read(&game).expect("Game.dll 读取");
        const GAME_DLL_SHA256: &str =
            "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
        assert_eq!(hex(&sha256(&data)), GAME_DLL_SHA256, "Game.dll 哈希门");
        let leaked: &'static [u8] = Box::leak(data.into_boxed_slice());
        let pe = PeImage::parse(leaked).expect("PE");
        let dfa = Dfa::from_pe(&pe).expect("DFA");
        let faces = ValueFaces::from_pe(&pe).expect("ValueFaces");
        let crypt = CryptTable::new();
        let mut archive = Archive::open(&Path::new(INSTALL).join("war3.mpq")).expect("mpq");
        let toc = archive
            .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
            .expect("toc");
        let mut paths: Vec<String> = std::str::from_utf8(&toc)
            .expect("TOC UTF-8")
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        assert_eq!(paths.len(), 63, "E-0010 TOC identity");
        paths.extend(
            [
                "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
                "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
                "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
            ]
            .map(str::to_owned),
        );
        let defs = Definitions::from_archive(&mut archive, &crypt, &paths).expect("语料装载");
        let compiler = defs.compiler().expect("编译器");
        let tree = compiler
            .build("MainMenuFrame", &dfa, &faces)
            .expect("MainMenuFrame 树");
        let def_root = def_node_from_tree(&tree, tree.root());
        let mut arena = FrameArena::new();
        let root = arena.build_from_defs(&def_root);
        Some((compiler, tree, arena, root))
    }

    /// 镜像对拍：`frame_rect_px`（本地镜像）与 `walk_screen` 装配序同帧矩形
    /// 逐值同值（SinglePlayerBackdrop 锚=frameui_e0216 手算期望 583.2/88.5/
    /// 788.0/139.7；RealmSelectOKBackdrop=165.6/296.0/293.6/336.0）。
    #[test]
    fn mirror_rect_matches_walk_screen_anchor() {
        let Some((_compiler, tree, arena, root)) = menu_chain() else {
            return;
        };
        let host = LayoutRect {
            c: [0.0, 0.0, 600.0, 800.0],
        };
        let list = walk_screen(&arena, &tree, root, host, 800.0, |n| {
            backdrop_background(n).map(str::to_owned)
        });
        // walk_screen 侧 SinglePlayerBackdrop quad（手算锚）。
        let sp = list
            .quads
            .iter()
            .find(|q| (q.dst[0] - 583.2).abs() < 0.01 && (q.dst[1] - 88.5).abs() < 0.01)
            .expect("SinglePlayerBackdrop quad");
        let mirror = frame_rect_px(&arena, &tree, root, host, 800.0, "SinglePlayerBackdrop")
            .expect("镜像矩形");
        for (m, w) in mirror.iter().zip(sp.dst.iter()) {
            assert!((m - w).abs() < 0.01, "镜像 {mirror:?} vs 装配 {:?}", sp.dst);
        }
        let ok = list
            .quads
            .iter()
            .find(|q| (q.dst[0] - 165.6).abs() < 0.01 && (q.dst[1] - 296.0).abs() < 0.01)
            .expect("RealmSelectOKBackdrop quad");
        let mirror = frame_rect_px(&arena, &tree, root, host, 800.0, "RealmSelectOKBackdrop")
            .expect("镜像矩形 2");
        for (m, w) in mirror.iter().zip(ok.dst.iter()) {
            assert!((m - w).abs() < 0.01);
        }
    }

    /// 预览出字对拍（menu_preview 装配序复刻，`SUPPORTED_SCREENS` 14 屏全量）：TEXT 帧经
    /// AtlasGlyphProvider 发射 glyph quads 总数>0（真档出字）；页条目注册后
    /// quad 纹理下标全体界内、页载荷 RGBA8 对位；跳过计数=结构化沿留面
    /// （按钮标签布局机未证——不静默）；缓存/图集跨屏共享（页只追加）。
    #[test]
    fn preview_screen_text_emit() {
        let Some((compiler, _tree, _arena, _root)) = menu_chain() else {
            return;
        };
        let Some(ttf) = frizqt_from_mpq() else {
            return;
        };
        let (cache, atlas) = fresh_runtime(&ttf);
        let cache = std::cell::RefCell::new(cache);
        let atlas = std::cell::RefCell::new(atlas);
        let host = LayoutRect {
            c: [0.0, 0.0, 600.0, 800.0],
        };
        let dfa = {
            let game = std::fs::read(Path::new(INSTALL).join("Game.dll")).expect("Game.dll");
            let leaked: &'static [u8] = Box::leak(game.into_boxed_slice());
            let pe = Box::leak(Box::new(PeImage::parse(leaked).expect("PE")));
            Dfa::from_pe(pe).expect("DFA")
        };
        let faces = {
            let game = std::fs::read(Path::new(INSTALL).join("Game.dll")).expect("Game.dll");
            let leaked: &'static [u8] = Box::leak(game.into_boxed_slice());
            let pe = Box::leak(Box::new(PeImage::parse(leaked).expect("PE")));
            ValueFaces::from_pe(pe).expect("ValueFaces")
        };
        let mut total_quads = 0usize;
        let mut total_frames = 0usize;
        let mut total_skipped = 0usize;
        let mut screens_emitting: Vec<u8> = Vec::new();
        let mut last: Option<Vec<DrawQuad>> = None;
        for i in screenmgr::SUPPORTED_SCREENS {
            if i == 0 {
                continue; // Title 纯代码屏（E-0102⑦）：无 FDF、无文本帧面。
            }
            let name = builders::builder(i as usize)
                .map(|b| b.frame_def)
                .unwrap_or("");
            let tree = match compiler.build(name, &dfa, &faces) {
                Ok(t) => t,
                Err(_) => continue, // FRAMEDEF-MISSING 同语义门（屏留空）。
            };
            let def_root = def_node_from_tree(&tree, tree.root());
            let mut arena = FrameArena::new();
            let root = arena.build_from_defs(&def_root);
            let mut list = walk_screen(&arena, &tree, root, host, 800.0, |n| {
                backdrop_background(n).map(str::to_owned)
            });
            let page_base = list.textures.len() as u32;
            let provider = AtlasGlyphProvider::new(&cache, &atlas, page_base);
            let emit = emit_screen_text_quads(
                &arena, &tree, root, host, 800.0, 1.0, &provider, None, None,
            );
            total_quads += emit.quads.len();
            total_frames += emit.frames_emitted;
            total_skipped += emit.frames_skipped;
            let first: Vec<DrawQuad> = emit.quads.clone();
            if !first.is_empty() {
                screens_emitting.push(i);
            }
            // 页条目注册（menu_preview 装配序同形：合成路径+载荷对位）。
            let pages = provider.page_count();
            for (w, h, p) in provider.page_payloads() {
                assert_eq!(p.len(), (w * h * 4) as usize, "页载荷 RGBA8 对位");
            }
            list.quads.extend(first.iter().copied());
            // glyph quad 纹理下标 ∈ [page_base, page_base+pages)。
            for q in &first {
                assert!(q.texture >= page_base, "纹理下标≥页基");
                assert!(
                    ((q.texture - page_base) as usize) < pages,
                    "纹理下标页区间内"
                );
            }
            last = Some(first);
            let _ = list;
        }
        assert!(total_frames > 0, "真档出字：frames={total_frames}");
        assert!(total_quads > 0, "真档出字：glyph-quads={total_quads}");
        eprintln!(
            "note: emitted-frames={total_frames} glyph-quads={total_quads} \
             skipped={total_skipped}（无独立布局输入的按钮标签 TEXT 帧——布局机\
             未证面沿留，menu_preview TEXT-EMIT 行同口径）screens_emitting={screens_emitting:?}"
        );
        // 跨屏共享图集：页集只追加（末屏后页数=放置面已见页上界）。
        assert!(!atlas.borrow().pages().is_empty(), "图集页集非空");
        // 命中路径：末屏二次发射（同 provider）逐值同值。
        if let Some(first) = last {
            let Some((tree, _root)) = last_screen(&compiler, &dfa, &faces) else {
                return;
            };
            let mut arena = FrameArena::new();
            let r = arena.build_from_defs(&def_node_from_tree(&tree, tree.root()));
            // The production assembler places atlas pages after each screen's
            // backdrop textures.  Recreate that page base for the repro screen
            // so the comparison checks glyph geometry/UVs rather than a
            // screen-local texture-table offset.
            let page_base = walk_screen(&arena, &tree, r, host, 800.0, |n| {
                backdrop_background(n).map(str::to_owned)
            })
            .textures
            .len() as u32;
            let provider = AtlasGlyphProvider::new(&cache, &atlas, page_base);
            let emit2 =
                emit_screen_text_quads(&arena, &tree, r, host, 800.0, 1.0, &provider, None, None);
            assert_eq!(emit2.quads, first, "命中路径二次发射同值");
        }
    }

    /// 末屏树重取（二次发射对拍用——与主循环末屏同名）。
    fn last_screen(
        compiler: &TreeCompiler,
        dfa: &Dfa,
        faces: &ValueFaces,
    ) -> Option<(war3::fdf::tree::FrameTree, war3::fdf::tree::NodeId)> {
        // Keep the repro target aligned with the current supported screen
        // domain; BattleNetMain (15) was added after this test originally
        // hard-coded LoadSavedGameScreen (14).
        let index = screenmgr::SUPPORTED_SCREENS
            .iter()
            .copied()
            .filter(|&i| i != 0)
            .max()?;
        let name = builders::builder(index as usize)
            .map(|b| b.frame_def)
            .unwrap_or("");
        let tree = compiler.build(name, dfa, faces).ok()?;
        let root = tree.root();
        Some((tree, root))
    }

    // ── ⑥ 图集边界（2026-11-15 字体度量刀）：页边=字形高 → 独占页 ──

    /// 边界回归：`h+间距>页边`（含 `h==页边`、1×1 占位@页边 1）旧形 shelf
    /// 垂直判恒假**无限开页**（测试永不返回）；修复=独占页落位终止+界内，
    /// 独占页不被后续 shelf 共享复用（复用会在 (0,0) 与独占字形重叠），
    /// 常规大页路径不受扰。
    #[test]
    fn atlas_page_boundary_glyph_height_equals_page() {
        let Some(ttf) = frizqt_from_mpq() else {
            return;
        };
        let (mut cache, _big) = fresh_runtime(&ttf);
        // 页边=字形高（W@16 的 rows——运行期读缓存，无绝对像素锚）。
        let e = cache.get_or_render(16, 'W').expect("W");
        let side = e.rows.max(1);
        let mut atlas = GlyphAtlas::new(side);
        let mut placed = Vec::new();
        for ch in ['W', 'g', 'a'] {
            let p = atlas
                .ensure_glyph(&mut cache, 16, ch)
                .unwrap_or_else(|e| panic!("边界放置 {ch}: {e}"));
            let page = &atlas.pages()[p.page as usize];
            assert!(
                p.x + p.width <= page.width && p.y + p.height <= page.height,
                "{ch} 独占/共享页界内"
            );
            placed.push((ch, p));
        }
        // 成对不重叠（独占页不复用共享路径的模块不变量）。
        for i in 0..placed.len() {
            for j in (i + 1)..placed.len() {
                let (_, a) = placed[i];
                let (_, b) = placed[j];
                if a.page != b.page {
                    continue;
                }
                assert!(
                    !overlaps((a.x, a.y, a.width, a.height), (b.x, b.y, b.width, b.height)),
                    "同页重叠 {a:?}×{b:?}"
                );
            }
        }
        // 空位图 1×1 占位 @页边 1：h+pad=2>1 → 独占页（旧形无限开页）。
        let mut tiny = GlyphAtlas::new(1);
        let t = tiny.ensure_glyph(&mut cache, 16, ' ').expect("空格占位");
        assert_eq!(
            (t.x, t.y, t.width, t.height),
            (0, 0, 1, 1),
            "1×1 独占页原点"
        );
        // 常规 256 页路径不受扰：共享 shelf 同页。
        let mut big = GlyphAtlas::new(256);
        let q1 = big.ensure_glyph(&mut cache, 16, 'W').expect("W");
        let q2 = big.ensure_glyph(&mut cache, 16, 'g').expect("g");
        assert_eq!(q1.page, q2.page, "常规页共享 shelf");
    }

    // ── ⑦ 主菜单按钮文字语料回归（2026-11-15 字体度量刀） ──

    /// StandardButtonTextTemplate（StandardTemplates.fdf:642）→MainMenu 全链：
    /// 模板合并属性（FrameFont MasterFont 0.013/JustH CENTER/JustV MIDDLE/
    /// FIXEDSIZE/FontColor）×父帧矩形继承镜像×真档栅格×db0c0 锚——
    /// 垂直中锚行格顶=T+(H−总高)/2、首基线=行格顶+ascender，水平中锚行心=矩形心；单帧 anchored
    /// 产物 ⊆ 屏发射产物（text_params 解析/镜像/锚链端到端对合，守卫帧按
    /// 位掩码语义断言反向）；JUSTIFYTOP 覆写帧（RealmSelectMessage）顶锚；
    /// 双实例对跑等值。
    #[test]
    fn menu_button_text_anchor_corpus() {
        let Some((compiler, tree, arena, root)) = menu_chain() else {
            return;
        };
        let Some(ttf) = frizqt_from_mpq() else {
            return;
        };
        let host = LayoutRect {
            c: [0.0, 0.0, 600.0, 800.0],
        };
        // ① 模板合并属性（语料锚：MainMenu.fdf:91 单机按钮文本帧）。
        let node = tree
            .nodes()
            .iter()
            .find(|n| n.name.as_deref() == Some("SinglePlayerButtonText"))
            .expect("SinglePlayerButtonText 节点");
        let prop = |name: &str| {
            node.properties
                .iter()
                .rev()
                .find(|p| p.name == name)
                .map(|p| p.values.as_slice())
        };
        let ff = prop("FrameFont").expect("FrameFont（模板合并）");
        assert!(matches!(&ff[0], war3::fdf::Value::Str(s) if s == "MasterFont"));
        assert!(matches!(&ff[1], war3::fdf::Value::Num(n) if n == "0.013"));
        let just_h = &prop("FontJustificationH").expect("JustH（模板合并）")[0];
        assert!(matches!(&just_h, war3::fdf::Value::Ident(s) if s == "JUSTIFYCENTER"));
        let just_v = &prop("FontJustificationV").expect("JustV（模板合并）")[0];
        assert!(matches!(&just_v, war3::fdf::Value::Ident(s) if s == "JUSTIFYMIDDLE"));
        let flags_v = &prop("FontFlags").expect("FontFlags（模板合并）")[0];
        assert!(matches!(&flags_v, war3::fdf::Value::Str(s) if s == "FIXEDSIZE"));
        let text = node
            .text
            .as_ref()
            .expect("文本（字符串域解析）")
            .value
            .clone();
        assert!(!text.is_empty(), "KEY_SINGLE_PLAYER 已解析");

        // ② 父帧矩形继承镜像（按钮矩形——label 帧无独立布局输入）。
        let rect = frame_rect_px(&arena, &tree, root, host, 800.0, "SinglePlayerButtonText")
            .expect("镜像矩形");
        let [l, t, r, b] = rect;
        assert!(r > l && b > t, "按钮矩形可解 {rect:?}");

        // ③ text_params 同式参数：字号=e1200 链 0.013×800=10.4→10；FIXEDSIZE
        // 行高源=字号/Y缩放；色=FontColor（模板 0.99 0.827 0.0705 1.0）。
        let font_size = font_pixel_height_e0224(0.013 * 800.0, 1.0);
        assert_eq!(font_size, 10, "语料字号 10.4→10（round）");
        let font_flags = war3::font::fontflags_flag("FIXEDSIZE").expect("八名表");
        // FDF 主色（ARGB 打包往返量化——E-0275④ RT 域 dword 承载面；
        // w30 刀7 三态选择链后屏发射=量化值，锚同步）。
        let color = {
            let argb = war3::font::statecolor::pack_argb(0.99, 0.827, 0.0705, 1.0);
            let b = argb.to_le_bytes();
            [
                f32::from(b[3]) / 255.0,
                f32::from(b[2]) / 255.0,
                f32::from(b[1]) / 255.0,
                f32::from(b[0]) / 255.0,
            ]
        };

        let (cache, atlas) = fresh_runtime(&ttf);
        let cache = std::cell::RefCell::new(cache);
        let atlas = std::cell::RefCell::new(atlas);
        let provider = AtlasGlyphProvider::new(&cache, &atlas, 0);
        // **E-0217⑦ 勘正（2026-12-10 FONT-W）**：主 face（FRIZQT）对中文语料
        // 全缺字——原「真档出字」按 FT2 默认渲染 .notdef 方块＝旧缺陷行为；
        // 定谳后缺字字符在文本发射层完全消失（零 quad）。锚机制（垂直/水平
        // 锚公式与字形内容无关）改用拉丁对照串承载；中文出字面=CJK face
        // 接管域（font_cjk_atlas_e0275 在档）。
        assert!(
            text.chars().any(|c| cache.borrow_mut().char_index(c) == 0),
            "语料串含主 face 缺字字符（FRIZQT 拉丁 face 对中文）"
        );
        let zh_quads = text_markup_quads_e0224_anchored(
            &text,
            font_size,
            font_flags,
            war3::font::MarkupAlign::Center,
            MarkupVAlign::Middle,
            (r - l).max(0.0),
            color,
            rect,
            font_size as f32,
            1.0,
            0.0,
            &provider,
        );
        // **E-0217⑦ 勘正（2026-12-10 FONT-W）**：主 face（FRIZQT）对汉字全缺字
        // ——原「真档出字」按 FT2 默认渲染 .notdef 方块＝旧缺陷行为；定谳后缺字
        // 字符在文本发射层完全消失（语料串「单人游戏 (...)」汉字四枚零 quad，
        // 空格/括号/色标字面拉丁字符〔有字形〕正常出字）。锚机制（垂直/水平锚
        // 公式与字形内容无关）改用拉丁对照串承载；中文出字面=CJK face 接管域
        // （font_cjk_atlas_e0275 在档）。
        let zh_only: String = text
            .chars()
            .filter(|c| cache.borrow_mut().char_index(*c) == 0)
            .collect();
        assert!(
            !zh_only.is_empty(),
            "语料串含主 face 缺字字符（FRIZQT 拉丁 face 对汉字）"
        );
        let zh_quads = text_markup_quads_e0224_anchored(
            &zh_only,
            font_size,
            font_flags,
            war3::font::MarkupAlign::Center,
            MarkupVAlign::Middle,
            (r - l).max(0.0),
            color,
            rect,
            font_size as f32,
            1.0,
            0.0,
            &provider,
        );
        assert!(
            zh_quads.is_empty(),
            "E-0217⑦：缺字字符（{zh_only}）经主 face 出字=零 quad（无 .notdef 方块无回退）"
        );
        let emit_text = "SP";
        assert!(
            zh_quads.is_empty(),
            "E-0217⑦：主 face 中文缺字不出 quad（无 .notdef 方块无回退）"
        );
        // 原串产物承担锚断言与屏发射对合（同串同链逐值对拍；汉字零 quad＝⑦）。
        let quads = text_markup_quads_e0224_anchored(
            &text,
            font_size,
            font_flags,
            war3::font::MarkupAlign::Center,
            MarkupVAlign::Middle,
            (r - l).max(0.0),
            color,
            rect,
            font_size as f32, // FIXEDSIZE 行高源=面像素高/Y缩放。
            1.0,
            0.0,
            &provider,
        );
        assert!(!quads.is_empty(), "按钮文字真档出字");
        // ④ 垂直中锚（db0c0 MIDDLE 支）：单行（按钮宽容一行——首/末 quad
        // 基线同值）→ 行格顶=T+(H−L)/2（L=行进=max(10,2)=10）、首基线=行格顶
        // ＋ascender（`FUN_6f0e2a50` 不变量 A−B=asc−bitmap_top；`+0x1b4`=
        // round(asc/(|desc|+asc)×像素高)——FRIZQT__ 965/−250@10px=8）。2026-12-04
        // 选项对齐刀勘误：旧锚「+L」把行格底沿误读成基线（全屏文字偏低）。
        let fm = cache.borrow().face().metrics();
        let asc =
            war3::font::metrics::ascender_px_e0236(fm.ascender, fm.descender, font_size) as f32;
        assert_eq!(
            asc, 8.0,
            "FRIZQT__ 965/−250@10px：round(7.94)=8（旧 em 比读法=10）"
        );
        let bearing = |ch: char| {
            cache
                .borrow_mut()
                .get_or_render(font_size, ch)
                .expect("条目")
                .bearing_y as f32
        };
        // 可出字字符序（E-0111 walk 同源：色/复位 token 语法字符不入字符流；
        // 缺字字符被⑦门控从发射流消失——quads 与 visible 序逐位对应）。
        let mut visible = Vec::new();
        let bs: Vec<char> = text.chars().collect();
        let mut i = 0usize;
        while i < bs.len() {
            if bs[i] == '|'
                && i + 1 < bs.len()
                && (bs[i + 1] == 'C' || bs[i + 1] == 'c')
                && i + 9 < bs.len()
            {
                i += 10;
                continue;
            }
            if bs[i] == '|' && i + 1 < bs.len() && (bs[i + 1] == 'R' || bs[i + 1] == 'r') {
                i += 2;
                continue;
            }
            visible.push(bs[i]);
            i += 1;
        }
        let chars: Vec<char> = visible
            .into_iter()
            .filter(|c| cache.borrow_mut().char_index(*c) != 0)
            .collect();
        assert_eq!(
            chars.len(),
            quads.len(),
            "quads 数==可出字字符数（缺字字符零 quad＝E-0217⑦，无 .notdef 方块）"
        );
        let fbl0 = quads[0].dst[1] + bearing(chars[0]);
        let last = quads.len() - 1;
        let fbll = quads[last].dst[1] + bearing(chars[last]);
        assert_eq!(fbl0, fbll, "单行（首末基线同值）");
        let line_advance = war3::font::markup_line_height(font_size as f32, 1.0);
        assert_eq!(
            fbl0,
            t + (b - t - line_advance) * 0.5 + asc,
            "Middle 首基线=T+(H−L)/2+ascender"
        );
        // 水平中锚：行墨迹横向中心=矩形中心（JUSTIFYCENTER）。
        let x_min = quads.iter().map(|q| q.dst[0]).fold(f32::INFINITY, f32::min);
        let x_max = quads
            .iter()
            .map(|q| q.dst[2])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            ((x_min + x_max) * 0.5 - (l + r) * 0.5).abs() < 0.5,
            "行心=矩形心"
        );

        // ⑤ 端到端对合：单帧 anchored 产物 ⊆ emit_screen_text_quads 屏产物
        //（text_params JustV/字号链/镜像矩形/锚链全链同值；守卫帧反向断言）。
        let frame = arena.find_child("SinglePlayerButtonText").expect("FrameId");
        let flags_c = arena.body(frame).flags_c;
        let guarded =
            (flags_c & SLOT9_GUARD_VISIBLE_MASK) != 0 || (flags_c & SLOT9_GUARD_EXTRA_MASK) != 0;
        let emit =
            emit_screen_text_quads(&arena, &tree, root, host, 800.0, 1.0, &provider, None, None);
        assert!(emit.frames_emitted > 0, "屏发射非空");
        for q in &quads {
            assert_eq!(
                emit.quads.contains(q),
                !guarded,
                "anchored 产物与屏发射对合（守卫={guarded}）"
            );
        }

        // ⑥ JUSTIFYTOP 覆写帧（RealmSelectMessage 自带 JustV TOP——非模板值）：
        // 顶锚行格顶=T、首基线=T+ascender（9px：round(965/1215×9)=7）。
        let msg = tree
            .nodes()
            .iter()
            .find(|n| n.name.as_deref() == Some("RealmSelectMessage"))
            .expect("RealmSelectMessage 节点");
        let mv = msg
            .properties
            .iter()
            .rev()
            .find(|p| p.name == "FontJustificationV")
            .and_then(|p| p.values.first())
            .expect("JustV 自声明");
        assert!(matches!(&mv, war3::fdf::Value::Ident(s) if s == "JUSTIFYTOP"));
        let mtext = msg.text.as_ref().expect("文本").value.clone();
        if let Some(mrect) = frame_rect_px(&arena, &tree, root, host, 800.0, "RealmSelectMessage") {
            // 模板 StandardSmallTextTemplate FrameFont 0.011×800=8.8→9。
            let msize = font_pixel_height_e0224(0.011 * 800.0, 1.0);
            let mquads = text_markup_quads_e0224_anchored(
                &mtext,
                msize,
                0,
                war3::font::MarkupAlign::Left,
                MarkupVAlign::Top,
                (mrect[2] - mrect[0]).max(0.0),
                [1.0; 4],
                mrect,
                msize as f32,
                1.0,
                0.0,
                &provider,
            );
            // **E-0217⑦ 勘正（2026-12-10 FONT-W）**：mtext（中文串）经主 face
            // 全缺字——顶锚行格顶=T、首基线=T+ascender 的机制断言改用拉丁对照
            // 串（锚公式与字形内容无关）；原串出字面=零 quad（缺字消失钉）。
            assert!(
                mtext.chars().any(|c| cache.borrow_mut().char_index(c) == 0),
                "RealmSelectMessage 文本含主 face 缺字字符"
            );
            assert!(
                mquads.is_empty(),
                "E-0217⑦：消息帧中文缺字不出 quad（无 .notdef 方块无回退）"
            );
            let memit = "RS";
            let mquads = text_markup_quads_e0224_anchored(
                memit,
                msize,
                0,
                war3::font::MarkupAlign::Left,
                MarkupVAlign::Top,
                (mrect[2] - mrect[0]).max(0.0),
                [1.0; 4],
                mrect,
                msize as f32,
                1.0,
                0.0,
                &provider,
            );
            assert!(!mquads.is_empty(), "消息帧拉丁对照出字");
            let mb = cache
                .borrow_mut()
                .get_or_render(msize, memit.chars().next().unwrap())
                .expect("条目")
                .bearing_y as f32;
            let ml =
                war3::font::metrics::ascender_px_e0236(fm.ascender, fm.descender, msize) as f32;
            assert_eq!(ml, 7.0, "FRIZQT__@9px ascender=7");
            assert_eq!(
                mquads[0].dst[1] + mb,
                mrect[1] + ml,
                "Top 首基线=T+ascender"
            );
        }

        // ⑦ 双实例对跑等值（无绝对像素锚纪律）。
        let (cache2, atlas2) = fresh_runtime(&ttf);
        let cache2 = std::cell::RefCell::new(cache2);
        let atlas2 = std::cell::RefCell::new(atlas2);
        let provider2 = AtlasGlyphProvider::new(&cache2, &atlas2, 0);
        let quads2 = text_markup_quads_e0224_anchored(
            &text,
            font_size,
            font_flags,
            war3::font::MarkupAlign::Center,
            MarkupVAlign::Middle,
            (r - l).max(0.0),
            color,
            rect,
            font_size as f32,
            1.0,
            0.0,
            &provider2,
        );
        assert_eq!(quads, quads2, "双跑 quad 序逐值同值");
        let _ = compiler;
    }

    // ── ⑦ 字体名选择面计数（E-0236① 消费刀）──

    /// 语料字体名（`MasterFont` 等，E-0096 B2）经**恒等绑定**（名字即开档名）后
    /// 与已装载的 `FRIZQT__.TTF` 不等 ⇒ 引擎走「柄 0 → 父链 → 默认档」——出字帧
    /// 记「回退默认档」；provider 未声明字体文件时计「未验」而不猜。计数不改发射
    /// 产物（两条选择路径 quad 逐值同值）。
    #[test]
    fn font_selection_counters_corpus() {
        let Some((_compiler, tree, arena, root)) = menu_chain() else {
            return;
        };
        let Some(ttf) = frizqt_from_mpq() else {
            return;
        };
        let (cache, atlas) = fresh_runtime(&ttf);
        let cache = std::cell::RefCell::new(cache);
        let atlas = std::cell::RefCell::new(atlas);
        let host = LayoutRect {
            c: [0.0, 0.0, 600.0, 800.0],
        };

        // ① 声明已装载文件=FRIZQT：语料名不等于它 ⇒ 回退默认档计数。
        let provider =
            AtlasGlyphProvider::new(&cache, &atlas, 0).with_font_file(war3::font::FRIZQT_TTF);
        assert_eq!(provider.font_file(), Some(war3::font::FRIZQT_TTF));
        let emit =
            emit_screen_text_quads(&arena, &tree, root, host, 800.0, 1.0, &provider, None, None);
        assert!(emit.frames_emitted > 0, "MainMenu 真树出字");
        assert_eq!(emit.frames_font_unverified, 0, "已声明文件 ⇒ 无未验帧");
        assert_eq!(
            emit.frames_named_font + emit.frames_fallback_font,
            emit.frames_emitted,
            "选择面计数覆盖出字帧"
        );
        assert!(
            emit.frames_fallback_font > 0,
            "语料字体名（MasterFont/EscMenuTextFont 等）≠ FRIZQT 文件名 ⇒ 默认档回退"
        );

        // ② 未声明文件 → 未验计数（不猜），且发射产物逐值不变。
        let plain = AtlasGlyphProvider::new(&cache, &atlas, 0);
        assert_eq!(plain.font_file(), None);
        let emit2 =
            emit_screen_text_quads(&arena, &tree, root, host, 800.0, 1.0, &plain, None, None);
        assert_eq!(
            emit2.frames_font_unverified, emit2.frames_emitted,
            "未声明 ⇒ 全部未验"
        );
        assert_eq!(emit2.frames_named_font + emit2.frames_fallback_font, 0);
        assert_eq!(emit2.quads, emit.quads, "计数不改变发射产物");
    }

    /// E-0275⑤ 三态色选择消费（w30 刀7）：真档 MainMenuFrame——按钮 TEXT 帧
    /// 声明 FontHighlightColor（域B）+FontFlags 无 0x200（语料=FIXEDSIZE
    /// 0x8）⇒ 悬停**不**高亮（真值表 0x200∧hover 支不触发=原版一致）；
    /// **按压**（域A bit2∧域B）触发高亮——按压发射较基线变色且计数≥1。
    #[test]
    fn press_highlight_corpus_selection() {
        let Some((_compiler, tree, arena, root)) = menu_chain() else {
            println!("SKIP press_highlight: corpus missing");
            return;
        };
        let Some(ttf) = frizqt_from_mpq() else {
            println!("SKIP press_highlight: FRIZQT missing");
            return;
        };
        let (cache, atlas) = fresh_runtime(&ttf);
        let cache = std::cell::RefCell::new(cache);
        let atlas = std::cell::RefCell::new(atlas);
        let host = LayoutRect {
            c: [0.0, 0.0, 600.0, 800.0],
        };
        let button = arena
            .find_child("SinglePlayerButton")
            .expect("SinglePlayerButton 注册在册");
        let provider = AtlasGlyphProvider::new(&cache, &atlas, 0);
        // 基线（无悬停无按压）。
        let base =
            emit_screen_text_quads(&arena, &tree, root, host, 800.0, 1.0, &provider, None, None);
        assert_eq!(base.frames_hover_hilite, 0, "静息态零高亮");
        assert!(base.frames_hilite_declared > 0, "语料声明面在场");
        // 悬停（无 0x200 旗=真值表不触发——原版一致承载）。
        let hovered = emit_screen_text_quads(
            &arena,
            &tree,
            root,
            host,
            800.0,
            1.0,
            &provider,
            Some(button),
            None,
        );
        assert_eq!(
            hovered.frames_hover_hilite, 0,
            "语料 FontFlags 无 HIGHLIGHTONMOUSEOVER——悬停支不触发（真值表）"
        );
        // 按压（域A bit2∧域B=按压高亮支）。
        let pressed = emit_screen_text_quads(
            &arena,
            &tree,
            root,
            host,
            800.0,
            1.0,
            &provider,
            None,
            Some(button),
        );
        assert!(
            pressed.frames_hover_hilite >= 1,
            "按压触发高亮（域B∧按下）——实测 {}",
            pressed.frames_hover_hilite
        );
        // 变色对拍：同几何 quad 至少一枚颜色通道变化（高亮白 vs 基色）。
        assert_eq!(pressed.quads.len(), base.quads.len(), "状态不影响几何");
        let changed = pressed
            .quads
            .iter()
            .zip(base.quads.iter())
            .filter(|(p, b)| p.color != b.color)
            .count();
        assert!(changed >= 1, "按压发射变色 quad≥1（实测 {changed}）");
    }
}
