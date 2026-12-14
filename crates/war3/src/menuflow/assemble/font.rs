//! menuflow 装配·字体装配（fontraster 门内；E-0150/E-0217/E-0105/E-0224；2026-12-11 自 `assemble.rs` 外移）。

#[cfg(feature = "fontraster")]
use super::*;

// ---------------------------------------------------------------------------
// 字体装配（fontraster 门内；E-0150/E-0217/E-0105/E-0224）
// ---------------------------------------------------------------------------

#[cfg(feature = "fontraster")]
pub(super) fn assemble_font(
    chain: &mut ArchiveChain,
    gamedir: &Path,
) -> Result<FontRuntime, String> {
    let mut read = |name: &str| chain_read(chain, gamedir, name);
    assemble_font_reads(&mut read)
}

/// 装配核（读取闭包注入——E-0105 FRIZQT 锚＋主/CJK/chat 三族 face＋cache/
/// atlas＋probe 全族；调用方供给档案读取面：menuflow=chain_read、HUD 对局
/// =`HudRuntime::read_bytes`——HUD-EMIT-W R342 单源承载，装配逻辑零复制）。
#[cfg(feature = "fontraster")]
pub fn assemble_font_reads(
    read: &mut dyn FnMut(&str) -> std::io::Result<Vec<u8>>,
) -> Result<FontRuntime, String> {
    use crate::font::raster::{Align, FreetypeLibrary};
    use crate::loader::installroot::{hex_lower, Sha256};

    let ttf = read("Fonts\\FRIZQT__.TTF").map_err(|e| format!("Fonts\\FRIZQT__.TTF: {e}"))?;
    if ttf.len() != FRIZQT_LEN {
        return Err(format!(
            "FRIZQT__.TTF len {} != E-0105 anchor {FRIZQT_LEN}",
            ttf.len()
        ));
    }
    let mut h = Sha256::new();
    h.update(&ttf);
    let got = hex_lower(&h.finalize());
    if got != FRIZQT_SHA256 {
        return Err(format!(
            "FRIZQT__.TTF sha256 {got} != E-0105 anchor {FRIZQT_SHA256}"
        ));
    }
    let lib = Box::leak(Box::new(
        FreetypeLibrary::init().map_err(|e| format!("FreetypeLibrary::init: {e}"))?,
    ));
    let face = lib
        .new_memory_face(ttf.to_vec())
        .map_err(|e| format!("new_memory_face: {e}"))?;
    let cache = Box::leak(Box::new(std::cell::RefCell::new(
        crate::font::raster::GlyphCache::new(face),
    )));
    let atlas = Box::leak(Box::new(std::cell::RefCell::new(
        crate::font::raster::GlyphAtlas::new(super::super::ATLAS_PAGE_SIZE),
    )));
    let mut cache_probe = cache.borrow_mut();
    let probe = cache_probe
        .layout_line("Warcraft III", 16, f32::INFINITY, Align::Left)
        .map_err(|e| format!("layout_line probe: {e}"))?;
    drop(cache_probe);
    let probe_provider = crate::render::AtlasGlyphProvider::new(cache, atlas, 0);
    let probe_quads = crate::render::text_markup_quads_e0224(
        "Warcraft III",
        16,
        0,
        crate::font::MarkupAlign::Left,
        f32::INFINITY,
        [1.0; 4],
        [0.0; 2],
        16.0,
        super::super::MENU_Y_SCALE,
        &probe_provider,
    );
    println!(
        "FONT ok face=FRIZQT__.TTF len={FRIZQT_LEN} sha256={got} upem={} probe=\"Warcraft III\"@16 width={:.3} glyph-quads={} atlas-pages={} placements={}",
        cache.borrow().face().metrics().units_per_em,
        probe.width,
        probe_quads.len(),
        probe_provider.page_count(),
        probe_provider.placements(),
    );
    // CJK face（用户令 2026-11-19「跟随本机实测行为」：本安装 dz_w3_plugin/
    // version.dll 运行期字体钩=字体面还原依据——E-0275③ 装配带
    // `DAT_6fbb9ca8!=0` 字体名覆写死支的运行期真值；FDF 帧名 miss→dfst
    // 接管）。尺寸锚=e0275① 资源面 dfst-m3u.ttf=6221576B；装载失败=结构化
    // 行降级回 FRIZQT（豆腐面如实）。
    let cjk_cache = match read("Fonts\\dfst-m3u.ttf") {
        Ok(bytes) if bytes.len() == 6_221_576 => match lib.new_memory_face(bytes.to_vec()) {
            Ok(face) => {
                let leaked: &'static mut std::cell::RefCell<
                    crate::font::raster::GlyphCache<'static>,
                > = Box::leak(Box::new(std::cell::RefCell::new(
                    crate::font::raster::GlyphCache::new(face),
                )));
                let cell: &'static std::cell::RefCell<crate::font::raster::GlyphCache<'static>> =
                    leaked;
                let probe_cjk =
                    cell.borrow_mut()
                        .layout_line("单人模式", 16, f32::INFINITY, Align::Left);
                match probe_cjk {
                    Ok(p) if p.width > 0.0 => {
                        println!(
                            "CJK-FACE ok file=Fonts\\dfst-m3u.ttf len=6221576 probe=\"单人模式\"@16 width={:.3} (dfst 接管=运行期钩机械重建——用户令 2026-11-19)",
                            p.width
                        );
                        Some(cell)
                    }
                    other => {
                        println!(
                            "CJK-FACE-MISS reason=cjk-probe-failed detail={other:?} (栅格无产出——降级 FRIZQT)"
                        );
                        None
                    }
                }
            }
            Err(e) => {
                println!("CJK-FACE-MISS reason=new-memory-face detail={e}");
                None
            }
        },
        Ok(bytes) => {
            println!(
                "CJK-FACE-MISS reason=size-mismatch len={} expected=6221576 (e0275① 资源面锚)",
                bytes.len()
            );
            None
        }
        Err(e) => {
            println!("CJK-FACE-MISS reason=chain-read detail={e}");
            None
        }
    };
    // 三档扩展 chat face（MENU-EV10 契约①／MENU-EV11 契约①：`[ChatFonts]`
    // 1=dffn_b31/3=tt5500m_/4=DFHeiMd——EV11 §A.4 war3.mpq 六件全解大小钉；
    // 产品 MPQ 链 0x08 PKWARE DCL 扇区通道（E-0025 explode 单源，EV11 §A.3
    // 双件标定 MATCH）。长度门沿 dfst 先例（哈希/cmap 核验归测试件 EV11
    // §A.4/§A.5 钉）；装载失败=结构化缺档行，路由走可用性降级链。
    let chat_extra: [Option<&'static std::cell::RefCell<crate::font::raster::GlyphCache<'static>>>;
        3] = [
        ("Fonts\\dffn_b31.ttf", 4_418_256usize),
        ("Fonts\\tt5500m_.ttf", 5_034_348),
        ("Fonts\\DFHeiMd.ttf", 1_603_592),
    ]
    .map(|(path, len)| match read(path) {
        Ok(bytes) if bytes.len() == len => match lib.new_memory_face(bytes) {
            Ok(face) => {
                let cell: &'static std::cell::RefCell<crate::font::raster::GlyphCache<'static>> =
                    Box::leak(Box::new(std::cell::RefCell::new(
                        crate::font::raster::GlyphCache::new(face),
                    )));
                println!("CHAT-FACE ok file={path} len={len}");
                Some(cell)
            }
            Err(e) => {
                println!("CHAT-FACE-MISS face={path} reason=new-memory-face detail={e}");
                None
            }
        },
        Ok(bytes) => {
            println!(
                "CHAT-FACE-MISS face={path} reason=size-mismatch len={} expected={len}",
                bytes.len()
            );
            None
        }
        Err(e) => {
            println!("CHAT-FACE-MISS face={path} reason=chain-read detail={e}");
            None
        }
    });
    Ok(FontRuntime {
        cache,
        cjk_cache,
        chat_extra,
        atlas,
        file: "Fonts\\FRIZQT__.TTF",
    })
}
