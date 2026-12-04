//! E-0236 消费验收：字体装载期写方与选择链（`font::chain`）/ TEXTBLOCK 上下文
//! （`font::textblock`）/ CGxFont 度量（`font::metrics`）。
//!
//! 依据 `docs/evidence/e0236.md`（事实①②③⑤⑧）与 `docs/evidence/e0224.md`
//! （事实①②③）。全部为静态语义断言（无真档依赖、无 feature 门）——运行期面
//! （命中率/池增长/开档行为）不在案，本测试不冒充。

use war3::font::chain::{
    broadcast_reaches, font_file_for_name, font_name_buffer_copy, frame_font_name,
    resolve_font_selection, select_text_font, set_font_plan, size_notify_action, FontCacheOutcome,
    FontCacheRegistry, FontHandle, FontInventory, FontLoadFailure, FontNameSource, FontSelection,
    SetFontStep, SizeNotifyAction, TextFontSelection, FONT_NAME_BINDING_TPL, FRAME_FONT_HANDLE_OFF,
    FRAME_FONT_SIZE_OFF, NOTIFY_BROADCAST_SLOT, NOTIFY_FONT_CHANGED_SLOT, NOTIFY_SIZE_CHANGED_SLOT,
    SET_FONT_FN,
};
use war3::font::metrics::{
    ascender_px_e0236, ascender_ratio, cgxfont_metrics_e0236, em_ratio, pixel_height_e0236,
    round_half_away, FaceAspect, CGX_HEIGHT_CAP,
};
use war3::font::textblock::{
    block_align, block_align_bits, ctx_line_height, ctx_rect_z, line_height_source, BlockChain,
    LineHeightSource, CTX_FLAGS_OFF, CTX_FLAG_ITALIC, CTX_FONT_OFF, CTX_LINE_HEIGHT_OFF,
    CTX_RECT_Z_OFF, TEXTBLOCK_LAYOUT_FN, TEXTBLOCK_VFTABLE,
};
use war3::font::{FONTFLAGS_TABLE, FONT_NAME_BUF, FRIZQT_TTF, WAR3SKINS_DFST_PATH};

/// FIXEDSIZE 位（E-0111 八名表；引擎位 4 源侧）。
const FIXEDSIZE: u32 = 0x8;

/// E-0236① 名字→文件绑定 = `"%s"` 原样拷贝：**无 dfst/war3skins 映射**。
#[test]
fn name_binding_is_verbatim_percent_s() {
    assert_eq!(FONT_NAME_BINDING_TPL, "%s");
    // FDF 语料名全部按名引用（E-0096 B2：MasterFont/EscMenuTextFont/InfoPanelTextFont）。
    for name in ["MasterFont", "EscMenuTextFont", "InfoPanelTextFont"] {
        assert_eq!(font_file_for_name(name), name, "恒等绑定：名字即开档名");
        // 关键否定：绑定**不得**落到 war3skins 映射行（E-0096 终裁③ 零消费者）。
        assert_ne!(font_file_for_name(name), WAR3SKINS_DFST_PATH);
    }
    assert_eq!(font_file_for_name(FRIZQT_TTF), FRIZQT_TTF);
    assert_eq!(FONT_NAME_BUF, 0x104);
}

/// E-0236①/⑥ `Ordinal_578` snprintf 语义：0x104 缓冲含 NUL ⇒ 名截断到 0x103 字节。
#[test]
fn buffer_copy_truncates_at_0x103_bytes() {
    let short = "MasterFont";
    assert_eq!(font_name_buffer_copy(short), short);
    let long = "a".repeat(FONT_NAME_BUF + 8);
    assert_eq!(font_name_buffer_copy(&long).len(), FONT_NAME_BUF - 1);
    // UTF-8 名不切半个码点：'字' 3 字节，边界回退到 258（0x102）。
    let mut cjk = "a".repeat(FONT_NAME_BUF - 2);
    cjk.push('字');
    let cut = font_name_buffer_copy(&cjk);
    assert_eq!(cut.len(), FONT_NAME_BUF - 2, "截断落在字符边界");
    assert!(cut.chars().all(|c| c == 'a'));
}

/// E-0236① 名源三通道：覆写钩优先 → 帧 intern 串 → 缺省空串。
#[test]
fn name_source_three_channels() {
    let empty = frame_font_name(None, None);
    assert_eq!(empty, FontNameSource::DefaultEmpty);
    assert_eq!(empty.name(), "");
    assert!(empty.is_empty());

    let intern = frame_font_name(Some("MasterFont"), None);
    assert_eq!(intern, FontNameSource::FrameIntern("MasterFont".into()));
    assert_eq!(intern.name(), "MasterFont");

    // 帧 +0x54 非零 → 回调填 0x104 缓冲（覆写序：钩优先于 intern 串）。
    let hook = frame_font_name(Some("MasterFont"), Some(FRIZQT_TTF));
    assert_eq!(hook, FontNameSource::RuntimeHook(FRIZQT_TTF.into()));
    assert_eq!(hook.name(), FRIZQT_TTF);
}

/// E-0236① 惰性名键注册表：键 `"%s-%d-%f"`、命中不重建、缩放钳 ≤1.0。
#[test]
fn lazy_registry_creates_then_hits() {
    let inv = FontInventory::frizqt_only();
    assert!(inv.contains("frizqt__.ttf"), "档名比较忽略大小写");
    assert!(!inv.contains("MasterFont"));

    let mut reg = FontCacheRegistry::new();
    let first = reg.resolve(FRIZQT_TTF, 16, 0.02, &inv);
    assert_eq!(first.key, format!("{FRIZQT_TTF}-16-0.020000"));
    assert_eq!(first.outcome, FontCacheOutcome::Created);
    let handle = first.handle.expect("创建成功有柄");
    assert!(handle.is_valid());
    assert_eq!(reg.len(), 1);

    let second = reg.resolve(FRIZQT_TTF, 16, 0.02, &inv);
    assert_eq!(second.outcome, FontCacheOutcome::Hit, "同键命中不重建");
    assert_eq!(second.handle, Some(handle));
    assert_eq!(reg.len(), 1);
    assert_eq!(reg.hits(), 1);
    assert_eq!(reg.misses(), 1);

    // 尺寸不同 → 新键新条目。
    let other = reg.resolve(FRIZQT_TTF, 24, 0.02, &inv);
    assert_eq!(other.outcome, FontCacheOutcome::Created);
    assert_ne!(other.handle, Some(handle));
    assert_ne!(other.key, first.key);
    assert_eq!(reg.len(), 2);

    // 缩放钳 ≤1.0（E-0224② `FUN_6f17f870` 键段）。
    let clamped = reg.resolve(FRIZQT_TTF, 16, 5.0, &inv);
    assert_eq!(clamped.key, format!("{FRIZQT_TTF}-16-1.000000"));
    assert_eq!(reg.entries().last().expect("末条目").scale, 1.0);
}

/// E-0236① 失败后果链：空名/名非档内文件 → 创建失败 → **节点摘除**（不缓存）。
#[test]
fn missing_font_fails_without_caching_node() {
    let inv = FontInventory::frizqt_only();
    let mut reg = FontCacheRegistry::new();

    let missing = reg.resolve("MasterFont", 12, 0.01, &inv);
    assert_eq!(
        missing.outcome,
        FontCacheOutcome::Failed(FontLoadFailure::NotInArchive)
    );
    assert_eq!(missing.handle, None, "失败 → 帧字体柄 0");
    assert!(reg.is_empty(), "失败节点已摘（FUN_6f17fe40）");
    assert_eq!(reg.failures(), 1);

    let empty = reg.resolve("", 12, 0.01, &inv);
    assert_eq!(
        empty.outcome,
        FontCacheOutcome::Failed(FontLoadFailure::EmptyName)
    );

    // 失败不入表 ⇒ 同键重复仍是 miss（可重试）。
    let again = reg.resolve("MasterFont", 12, 0.01, &inv);
    assert!(matches!(again.outcome, FontCacheOutcome::Failed(_)));
    assert_eq!(reg.misses(), 3);
    assert_eq!(reg.failures(), 3);
}

/// E-0236① 选择链：帧自有 → 父链 → 默认档（FRIZQT 槽 0）。
#[test]
fn font_selection_ladder() {
    let own = FontHandle::new(7);
    assert_eq!(
        resolve_font_selection(Some(own), &[]),
        FontSelection::Frame(own)
    );

    let ancestor = FontHandle::new(9);
    assert_eq!(
        resolve_font_selection(
            Some(FontHandle::INVALID),
            &[Some(FontHandle::INVALID), Some(ancestor)]
        ),
        FontSelection::Ancestor {
            handle: ancestor,
            depth: 2
        }
    );

    let fallback = resolve_font_selection(None, &[None, Some(FontHandle::INVALID)]);
    match fallback {
        FontSelection::DefaultSlot { slot, file, scale } => {
            assert_eq!(slot, 0);
            assert_eq!(file, FRIZQT_TTF);
            assert_eq!(scale, war3::font::SLOT_EFFECTIVE_SCALE);
        }
        other => panic!("无任何有效柄应落默认档，实得 {other:?}"),
    }
}

/// E-0236① 选择面判定：名与已装载文件一致=Named；否则回退；未声明=未验。
#[test]
fn text_font_selection_rules() {
    assert_eq!(
        select_text_font(Some(FRIZQT_TTF), Some(FRIZQT_TTF)),
        TextFontSelection::Named
    );
    assert_eq!(
        select_text_font(Some("frizqt__.ttf"), Some(FRIZQT_TTF)),
        TextFontSelection::Named,
        "档名比较忽略大小写"
    );
    // 语料名（MasterFont 等）≠ 已装载 FRIZQT 文件 → 回退默认档。
    assert_eq!(
        select_text_font(Some("MasterFont"), Some(FRIZQT_TTF)),
        TextFontSelection::DefaultFallback
    );
    assert_eq!(
        select_text_font(None, Some(FRIZQT_TTF)),
        TextFontSelection::DefaultFallback,
        "名缺失 → 空名失败链 → 默认档"
    );
    assert_eq!(
        select_text_font(Some(FRIZQT_TTF), None),
        TextFontSelection::Unverified,
        "未声明已装载文件 → 不猜"
    );
}

/// E-0236② `+0x30` 写方唯一入口=SetFont：释旧→解析名→写柄→通知 `vt+0x7c`。
#[test]
fn set_font_is_the_only_handle_writer() {
    assert_eq!(SET_FONT_FN, 0x6f09_ce60);
    assert_eq!(FRAME_FONT_HANDLE_OFF, 0x30);
    assert_eq!(FRAME_FONT_SIZE_OFF, 0x34);
    assert_eq!(
        [
            NOTIFY_FONT_CHANGED_SLOT,
            NOTIFY_SIZE_CHANGED_SLOT,
            NOTIFY_BROADCAST_SLOT
        ],
        [0x7c, 0x80, 0x84]
    );

    let old = FontHandle::new(3);
    let steps = set_font_plan(Some(old), "MasterFont", FontHandle::INVALID);
    assert_eq!(
        steps,
        vec![
            SetFontStep::ReleaseOld(old),
            SetFontStep::ResolveName("MasterFont".into()),
            SetFontStep::WriteHandle(FontHandle::INVALID),
            SetFontStep::NotifyFontChanged,
        ],
        "失败也写 0 并通知（体尾无条件）"
    );

    let fresh = set_font_plan(None, FRIZQT_TTF, FontHandle::new(4));
    assert_eq!(
        fresh,
        vec![
            SetFontStep::ResolveName(FRIZQT_TTF.into()),
            SetFontStep::WriteHandle(FontHandle::new(4)),
            SetFontStep::NotifyFontChanged,
        ],
        "无旧柄不释旧"
    );
}

/// E-0236② 通知槽体语义：字号未设下行 + 重排队；广播需根帧 ∧ 当前屏。
#[test]
fn size_and_broadcast_notifications() {
    assert_eq!(size_notify_action(12.0), SizeNotifyAction::SetSize);
    assert_eq!(size_notify_action(0.0), SizeNotifyAction::DescendChildren);
    assert_eq!(size_notify_action(-1.0), SizeNotifyAction::DescendChildren);

    assert!(broadcast_reaches(true, true));
    assert!(!broadcast_reaches(false, true), "非根帧不广播");
    assert!(!broadcast_reaches(true, false), "非当前屏不广播");
}

/// E-0236③ 行高源二选一：FIXEDSIZE ∧ ¬斜体 → face 像素高，否则帧高链值。
#[test]
fn line_height_source_gate() {
    assert!(FONTFLAGS_TABLE.contains(&("FIXEDSIZE", FIXEDSIZE)));
    assert_eq!(
        line_height_source(FIXEDSIZE, 0),
        LineHeightSource::FacePixelHeight
    );
    assert_eq!(
        line_height_source(FIXEDSIZE, CTX_FLAG_ITALIC),
        LineHeightSource::FrameHeight,
        "斜体位取反（ctx+0x70 & 0x80）"
    );
    assert_eq!(line_height_source(0, 0), LineHeightSource::FrameHeight);

    // face 像素高支：+0x1b0/y_scale；两源均 max(…, 2.0/y_scale)。
    assert_eq!(
        ctx_line_height(LineHeightSource::FacePixelHeight, 99.0, 16.0, 1.0),
        16.0
    );
    assert_eq!(
        ctx_line_height(LineHeightSource::FacePixelHeight, 99.0, 1.0, 1.0),
        2.0,
        "下限 2.0/Y 缩放"
    );
    assert_eq!(
        ctx_line_height(LineHeightSource::FrameHeight, 5.0, 16.0, 2.0),
        5.0
    );
    assert_eq!(
        ctx_line_height(LineHeightSource::FrameHeight, 0.0, 16.0, 2.0),
        1.0,
        "帧高 0 也抬到 2.0/2"
    );
}

/// E-0236⑧ 对齐解码 × E-0224② 旗标合成互逆。
#[test]
fn block_align_decode_and_encode_roundtrip() {
    assert_eq!(block_align(0x1).horizontal, 0);
    assert_eq!(block_align(0x2).horizontal, 1);
    assert_eq!(block_align(0x4).horizontal, 2);
    assert_eq!(block_align(0x8).vertical, 0);
    assert_eq!(block_align(0x10).vertical, 1);
    assert_eq!(block_align(0x20).vertical, 2);
    // 无位兜底：水平/垂直均落 1（不可达态兜底，E-0236⑧）。
    assert_eq!(
        block_align(0),
        war3::font::textblock::BlockAlign {
            horizontal: 1,
            vertical: 1
        }
    );
    // `&4` 优先于 `&1`（水平）；`&8` 优先于 `&0x20`。
    assert_eq!(block_align(0x5).horizontal, 2);
    assert_eq!(block_align(0x28).vertical, 0);

    for h in 0..3u32 {
        for v in 0..3u32 {
            let bits = block_align_bits(h, v);
            let back = block_align(bits);
            assert_eq!((back.horizontal, back.vertical), (h, v), "bits={bits:#x}");
        }
    }
}

/// E-0236③ 内嵌 ctx 链：每次布局把本 ctx 挪到链头（活跃序）。
#[test]
fn text_block_chain_moves_touched_ctx_to_head() {
    let mut chain = BlockChain::new();
    assert!(chain.is_empty());
    for ctx in [1u32, 2, 3] {
        assert_eq!(chain.touch(ctx), 0);
    }
    assert_eq!(chain.order(), &[3, 2, 1]);
    chain.touch(1);
    assert_eq!(chain.order(), &[1, 3, 2], "unlink + 头插");
    assert_eq!(chain.len(), 3);
}

/// E-0236③ 矩形第三分量门：¬(flags&0x80) 清零。
#[test]
fn ctx_rect_third_component_gate() {
    assert_eq!(ctx_rect_z(0, 5.5), 0.0);
    assert_eq!(ctx_rect_z(CTX_FLAG_ITALIC, 5.5), 5.5);
}

/// E-0236 字段偏移面（ctx/TEXTBLOCK 节点）逐值锚。
#[test]
fn textblock_field_offsets_match_evidence() {
    assert_eq!(TEXTBLOCK_VFTABLE, 0x6f96_45dc);
    assert_eq!(TEXTBLOCK_LAYOUT_FN, 0x6f0d_a630);
    assert_eq!(CTX_FONT_OFF, 0x44);
    assert_eq!(CTX_LINE_HEIGHT_OFF, 0x1c);
    assert_eq!(CTX_FLAGS_OFF, 0x70);
    assert_eq!(CTX_RECT_Z_OFF, 0x28);
}

/// E-0236⑤ CGxFont 度量链：请求高→像素高（钳 32）→ ascender 半元取整。
#[test]
fn cgxfont_metrics_chain() {
    assert_eq!(CGX_HEIGHT_CAP, 32);
    assert_eq!(pixel_height_e0236(12.4, 1.0), 12);
    assert_eq!(pixel_height_e0236(12.6, 1.0), 13);
    assert_eq!(pixel_height_e0236(100.0, 1.0), 32, "+0xa4 钳 ≤0x20");
    assert_eq!(pixel_height_e0236(0.0, 1.0), 2, "下限 2.0/缩放");
    assert_eq!(pixel_height_e0236(0.0, 0.5), 4);

    // 半元取整 = away from zero（`±0.5 + value` 后 __ftol2 截断）。
    assert_eq!(round_half_away(2.5), 3);
    assert_eq!(round_half_away(2.4), 2);
    assert_eq!(round_half_away(-2.5), -3);
    assert_eq!(round_half_away(-2.4), -2);

    // face 度量三字段（2026-12-04 选项对齐刀补 descender——`+0x1b4` 占比分母）。
    let aspect = FaceAspect {
        units_per_em: 2048,
        ascender_units: 1491,
        descender_units: -431,
    };
    let ratio = em_ratio(aspect);
    assert!((ratio - 1491.0 / 2048.0).abs() < 1e-6);
    assert_eq!(
        em_ratio(FaceAspect {
            units_per_em: 0,
            ascender_units: 10,
            descender_units: -2,
        }),
        0.0
    );

    let m = cgxfont_metrics_e0236(16.0, 1.0, false, Some(aspect));
    assert_eq!(m.pixel_height, 16);
    // +0x1b4 占比=ascender/(|descender|+ascender)（FUN_6f0e1200 汇编窗
    // 0x6f0e12bd..0x6f0e1303 的 DIVSS 分母=|desc|+asc，e0236a raw）——非
    // ascender/unitsPerEm（2026-12-04 勘误：旧断言沿 +0x1c4 的 em 比）。
    assert!((ascender_ratio(aspect) - 1491.0 / 1922.0).abs() < 1e-6);
    assert_eq!(m.ascender_px, round_half_away(1491.0 / 1922.0 * 16.0));
    assert_eq!(m.ascender_px, 12, "1491/1922×16≈12.41 → 12");
    // 判别锚：asc+|desc|≠unitsPerEm 的 face（FRIZQT__ 真档度量 965/−250/1000）
    // ——两种占比在 13px 下差 3px（10 vs 13），汇编窗定谳取 10。
    let frizqt = FaceAspect {
        units_per_em: 1000,
        ascender_units: 965,
        descender_units: -250,
    };
    assert_eq!(
        ascender_px_e0236(frizqt.ascender_units, frizqt.descender_units, 13),
        10,
        "965/1215×13≈10.32 → 10"
    );
    assert_eq!(
        round_half_away(0.965 * 13.0),
        13,
        "旧 em 比读法=13（勘误前值）"
    );
    assert_eq!(
        ascender_px_e0236(860, -140, 13),
        11,
        "dfst-m3u 860/1000×13≈11.18 → 11"
    );
    assert_eq!(m.outline_height, None);

    let outlined = cgxfont_metrics_e0236(16.0, 1.0, true, Some(aspect));
    assert_eq!(outlined.outline_height, Some(14), "+0xa8=+0xa4−2");

    // face 度量未供给 → ascender/em 比不猜。
    let no_face = cgxfont_metrics_e0236(16.0, 1.0, false, None);
    assert_eq!(no_face.ascender_px, 0);
    assert_eq!(no_face.em_ratio, 0.0);
}
