//! (e) ⑨ 分档链全式（`FUN_6f703a70`：max(scaleX,scaleY)→'NumSizes'→'Size%02d' 阈值首超即档→
//! 'Texture%s%02d'（Dotted 实参）→安装）与 (f) ⑧ Tokenizer 虚表／SelectionCircle 串普查／CUnit vt
//! 呈现域槽位勘误，外加判读指令全表字节门。
//!
//! 分档循环**无执行台向量**：预期自已钉函数体（`FUN_6f703a70` 整函数钉 74/540de5fc0360a389）的指令流
//! 推出——`comiss xmm0(阈值),[ebp-0x210](max)`→`ja` 取档、循环 `i < 档数−1`、档数 ≤1 不进循环。
//! 键名格式串取自 `Game.dll` 串字节，经本件的最小 C `sprintf` 仿真对拍产品键名。

use std::sync::OnceLock;

use super::pinned_bytes::PINNED_BYTES;
use super::support::*;
use war3::pe::PeImage;
use war3::render::selection_circle::tiers::{
    self, size_key, texture_key, tier_chain, ShapeProfile,
};
use war3::render::selection_circle::{
    anchors, shape_for, CircleVariant, FN_SHAPE_ANCHOR, VT_CUNIT,
};

/// C `sprintf` 最小仿真：仅 `%s` 与 `%0<宽>d`（零垫按 C 口径计符号位宽度；本面负值仅 `档数−1`＝−1）。
fn c_format(fmt: &str, s: &[&str], d: &[i32]) -> String {
    let mut out = String::new();
    let mut chars = fmt.chars().peekable();
    let (mut si, mut di) = (0usize, 0usize);
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let mut zero_pad = false;
        while chars.peek() == Some(&'0') {
            chars.next();
            zero_pad = true;
        }
        let mut width = 0usize;
        while let Some(dg) = chars.peek().and_then(|c| c.to_digit(10)) {
            chars.next();
            width = width * 10 + dg as usize;
        }
        match chars.next().expect("格式串截断") {
            's' => {
                out.push_str(s[si]);
                si += 1;
            }
            'd' => {
                let body = d[di].to_string();
                di += 1;
                if zero_pad && body.len() < width {
                    out.push_str(&"0".repeat(width - body.len()));
                }
                out.push_str(&body);
            }
            other => panic!("格式转换 `%{other}` 不在仿真集"),
        }
    }
    out
}

fn profile(n: i32, sizes: &'static [f32]) -> ShapeProfile<'static> {
    ShapeProfile {
        num_sizes: n,
        sizes,
    }
}

#[test]
fn tier_chain_threshold_above_max_takes_tier() {
    // K1：首个「阈值 > max」的档即档；全不超→档数−1。
    let p4 = profile(4, &[10.0, 20.0, 30.0, 99.0]);
    for (m, tier) in [
        (5.0f32, 0i32),
        (10.0, 1),
        (25.0, 2),
        (30.0, 3),
        (99.5, 3),
        (100.0, 3),
    ] {
        let c = tier_chain(m, m, &p4);
        assert_eq!((c.max_scale, c.num_sizes, c.tier), (m, 4, tier), "m={m}");
    }
    // 旧降序示意表 [80,40,20]：按字节方向 m=100 全不超→末档 2；m=50/30/10 均档 0——与旧式「m>阈值」
    // 在任何表序下都不等价（旧式给不出「小值档 0 且大值档 2」）。
    let desc = profile(3, &[80.0, 40.0, 20.0]);
    for (m, tier) in [(100.0f32, 2i32), (50.0, 0), (30.0, 0), (10.0, 0)] {
        assert_eq!(tier_chain(m, m, &desc).tier, tier, "降序表 m={m}");
    }
    // 升序表 [20,40,80]：小值档 0、大值末档 2。
    let asc = profile(3, &[20.0, 40.0, 80.0]);
    for (m, tier) in [(10.0f32, 0i32), (25.0, 1), (50.0, 2), (100.0, 2)] {
        assert_eq!(tier_chain(m, m, &asc).tier, tier, "升序表 m={m}");
    }
    // 档数 1／2：末档恒缺省；循环只试前 档数−1 档。
    assert_eq!(tier_chain(1.0, 1.0, &profile(1, &[5.0])).tier, 0);
    assert_eq!(tier_chain(100.0, 100.0, &profile(1, &[5.0])).tier, 0);
    let p2 = profile(2, &[20.0, 999.0]);
    assert_eq!(tier_chain(10.0, 10.0, &p2).tier, 0);
    assert_eq!(
        tier_chain(25.0, 25.0, &p2).tier,
        1,
        "末档阈值 999 不参与比较"
    );
    // 档数 0：档＝−1（lea edi,[eax-1]），键按 C `%02d` 成 "-1"。
    let zero = profile(0, &[]);
    let c = tier_chain(5.0, 5.0, &zero);
    assert_eq!((c.num_sizes, c.tier, c.tested.len()), (0, -1, 0));
    // 缺 'Size%02d' 键＝出参预置 0（FUN_6f701dd0 出参预置 0）。
    let miss = profile(3, &[]);
    assert_eq!(tier_chain(5.0, 5.0, &miss).tier, 2);
    assert_eq!(tier_chain(-1.0, -1.0, &miss).tier, 0, "0.0 > −1.0");
    assert_eq!(tier_chain(0.0, 0.0, &miss).tier, 2, "0.0 > 0.0 不成立");
}

#[test]
fn tier_chain_max_and_trace() {
    // max 取法＝`comiss xmm0(scaleX),xmm1(scaleY); ja` 保 X 否则取 Y（NaN 同落 Y）。
    let p = profile(3, &[20.0, 40.0, 80.0]);
    let c = tier_chain(3.0, 7.0, &p);
    assert_eq!(c.max_scale, 7.0);
    assert_eq!(c.tier, 0);
    let c = tier_chain(9.0, 7.0, &p);
    assert_eq!(c.max_scale, 9.0);
    let nan = f32::NAN;
    let c = tier_chain(nan, 5.0, &p);
    assert_eq!(c.max_scale, 5.0, "comiss NaN → ja 不跳 → 取 Y");
    let c = tier_chain(nan, nan, &p);
    assert!(c.max_scale.is_nan());
    assert_eq!(c.tier, 2, "阈值 > NaN 恒不成立 → 末档");
    // 逐档迹：键与阈值（取到即止）。
    let c = tier_chain(25.0, 25.0, &p);
    let trace: Vec<(&str, f32)> = c
        .tested
        .iter()
        .map(|t| (t.key.as_str(), t.threshold))
        .collect();
    assert_eq!(trace, [("Size00", 20.0), ("Size01", 40.0)]);
    assert_eq!(c.tier, 1);
    // 键名。
    assert_eq!(size_key(2), "Size02");
    assert_eq!(size_key(-1), "Size-1");
    assert_eq!(texture_key(2, false), "Texture02");
    assert_eq!(texture_key(2, true), "TextureDotted02");
    assert_eq!(texture_key(-1, true), "TextureDotted-1");
}

#[test]
fn tier_chain_keys_vs_engine_format_strings() {
    // 格式串取自 Game.dll 串字节（VA＝探针 STRS 表＝产品常量），最小 C 仿真对拍产品键名。
    let Some(data) = game_dll() else { return };
    let img = PeImage::parse(data).expect("Game.dll PE 解析");
    let fmt_size = cstr_va(&img, tiers::STR_SIZE_FMT);
    let fmt_tex = cstr_va(&img, tiers::STR_TEXTURE_FMT);
    assert_eq!(fmt_size, tiers::FMT_SIZE);
    assert_eq!(fmt_tex, tiers::FMT_TEXTURE);
    assert_eq!(str_va("Size%02d"), tiers::STR_SIZE_FMT);
    assert_eq!(str_va("Texture%s%02d"), tiers::STR_TEXTURE_FMT);
    for tier in [-1i32, 0, 2, 7, 12, 99, 100, 123456] {
        assert_eq!(
            size_key(tier),
            c_format(&fmt_size, &[], &[tier]),
            "tier {tier}"
        );
        for dotted in [false, true] {
            assert_eq!(
                texture_key(tier, dotted),
                c_format(&fmt_tex, &[if dotted { "Dotted" } else { "" }], &[tier]),
                "tier {tier} dotted {dotted}"
            );
        }
    }
}

#[test]
fn tier_chain_anchors() {
    // 详情档 ⑨ 句：九体地址序／Dotted 串／管理器／引用数与读带。
    let line = detail_line("- **⑨Size%02d／Texture%02d 分档链定谳");
    assert_eq!(
        fn_addrs(line),
        [
            FN_SHAPE_ANCHOR,
            tiers::FN_TIER_READS[0],
            tiers::FN_TIER_READS[1],
            tiers::FN_PROFILE_READ_FLOAT,
            tiers::FN_TIER_READS[2],
            tiers::FN_PROFILE_INSTALL,
            tiers::FN_PROFILE_READ_INT,
            tiers::FN_PROFILE_READ_FLOAT,
            tiers::FN_PROFILE_INSTALL,
        ]
    );
    assert_eq!(tiers::DAT_PROFILE_MGR, hex_after(line, "管理器 ["));
    assert_eq!(tiers::STR_DOTTED, hex_after(line, "'Dotted'@"));
    let refs = dec_after(line, "**（");
    let band = (
        hex_after(line, "引用全落 0x") << 12,
        (hex_after(line, "–0x") << 12) + 0x1000,
    );
    for needle in [
        "FUN_701fb0('SelectionCircle','NumSizes',0)",
        "sprintf('Size%02d')",
        "sprintf('Texture%s%02d'",
        "阈值首超即档",
        "盘上源文件身份沿留",
    ] {
        assert!(line.contains(needle), "⑨ 句缺 `{needle}`");
    }

    // 静态 §11 两 PASS 句。
    let l11 = line_with(statik(), "（Profile 文档管理器）全镜像");
    assert_eq!(tiers::DAT_PROFILE_MGR, hex_after(l11, "PASS ["));
    assert_eq!(dec_after(l11, "全镜像 "), refs);
    let loop_line = sta_pass("分档循环：");
    assert_eq!(
        fn_addrs(loop_line),
        [tiers::FN_PROFILE_READ_FLOAT, tiers::FN_PROFILE_INSTALL]
    );
    assert_eq!(tiers::STR_DOTTED, hex_after(loop_line, "Dotted 变体 0x"));
    for needle in ["NumSizes 取档数", "'Size%02d'", "'Texture%s%02d'"] {
        assert!(loop_line.contains(needle), "§11 循环句缺 {needle}");
    }
    for key in [
        "NumSizes",
        "Size%02d",
        "Dotted",
        "Texture%s%02d",
        "SelectionCircle",
    ] {
        let _ = str_va(key);
    }
    assert_eq!(str_va("SelectionCircle"), anchors::STR_SELECTIONCIRCLE);
    assert_eq!(str_va("NumSizes"), tiers::STR_NUM_SIZES);

    let Some(data) = game_dll() else { return };
    let img = PeImage::parse(data).expect("Game.dll PE 解析");
    for (va, key) in [
        (tiers::STR_NUM_SIZES, tiers::KEY_NUM_SIZES),
        (tiers::STR_SIZE_FMT, tiers::FMT_SIZE),
        (tiers::STR_DOTTED, tiers::VARIANT_DOTTED),
        (tiers::STR_TEXTURE_FMT, tiers::FMT_TEXTURE),
        (tiers::STR_EMPTY, tiers::VARIANT_PLAIN),
        (anchors::STR_SELECTIONCIRCLE, tiers::SECTION),
    ] {
        assert_eq!(cstr_va(&img, va), key, "{key}@{va:#010x}");
    }
    assert_eq!(str_va("NumSizes"), tiers::STR_NUM_SIZES);
    // 管理器 [0x6fbed44c] 全镜像 dword 引用：数量＝摘要句；宿主入口全落读带。
    let mgr_refs = dword_refs(&img, tiers::DAT_PROFILE_MGR);
    assert_eq!(mgr_refs.len() as i64, refs);
    let entries = build_entries(&img);
    for site in &mgr_refs {
        let host = func_of(&entries, *site).expect("引用站应落函数内");
        assert!(
            host >= band.0 && host < band.1,
            "引用站 {site:#010x} 宿主 {host:#010x} 不在读带 {:#x}..{:#x}",
            band.0,
            band.1
        );
    }
}

// ═══════════════════════════
// (f) ⑧ Tokenizer 虚表／SelectionCircle 串普查／CUnit vt 呈现域槽
// ═══════════════════════════

fn entries() -> &'static Vec<u32> {
    static ENTRIES: OnceLock<Vec<u32>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        let data = game_dll().expect("语料在场");
        let img = PeImage::parse(data).expect("Game.dll PE 解析");
        build_entries(&img)
    })
}

/// 普查事实（自静态 §5 机械解析）：`(站数, 宿主数, 带端站, 带端宿主)`。
fn census_facts() -> (i64, i64, u32, u32) {
    let l = line_with(statik(), "宿主：");
    let pass = line_with(statik(), "带端 0x");
    (
        dec_after(l.trim_start(), ""),
        dec_after(l, "站 / "),
        hex_after(pass, "带端 0x"),
        fn_addrs(pass)[0],
    )
}

#[test]
fn selection_circle_census_45_sites_31_hosts() {
    // 普查行：站数／宿主数／31 宿主地址（升序）。
    let line = line_with(statik(), "宿主：");
    let l = line.trim_start();
    let (sites, hosts, band_end, band_host) = census_facts();
    let host_list = fn_addrs(l);
    assert_eq!((sites, hosts), (45, 31));
    assert_eq!(host_list.len() as i64, hosts);
    assert_eq!(host_list, anchors::SELECTIONCIRCLE_CENSUS_HOSTS.to_vec());
    assert!(host_list.windows(2).all(|w| w[0] < w[1]), "宿主表应升序");
    assert_eq!(anchors::SELECTIONCIRCLE_CENSUS_SITES as i64, sites);

    // PASS 句：旧口径 39→45。
    let pass = line_with(statik(), "带端 0x");
    assert_eq!((dec_after(pass, "；"), dec_after(pass, "→")), (39, sites));
    assert!(host_list.contains(&band_host) && band_host == *host_list.last().unwrap());

    // 五宿主站数 PASS 行。
    let mut counts = Vec::new();
    for l in statik()
        .lines()
        .filter(|l| l.contains(" 含 ") && l.contains(" 站（"))
    {
        counts.push((fn_addrs(l)[0], dec_after(l, " 含 ") as u32));
    }
    assert_eq!(counts, anchors::SELECTIONCIRCLE_HOST_SITE_COUNTS.to_vec());

    let Some(data) = game_dll() else { return };
    let img = PeImage::parse(data).expect("Game.dll PE 解析");
    let refs = dword_refs(&img, anchors::STR_SELECTIONCIRCLE);
    assert_eq!(
        refs.len() as i64,
        sites,
        "'SelectionCircle' 全镜像 dword 引用数"
    );
    assert!(
        refs.contains(&band_end),
        "带端站 {band_end:#010x} 应在引用集"
    );
    let ent = entries();
    let mut by_host: std::collections::BTreeMap<u32, u32> = std::collections::BTreeMap::new();
    for site in &refs {
        *by_host.entry(func_of(ent, *site).unwrap_or(0)).or_default() += 1;
    }
    assert_eq!(by_host.len() as i64, hosts);
    assert_eq!(by_host.keys().copied().collect::<Vec<_>>(), host_list);
    assert_eq!(func_of(ent, band_end), Some(band_host));
    for (host, n) in anchors::SELECTIONCIRCLE_HOST_SITE_COUNTS {
        assert_eq!(by_host[&host], n, "宿主 {host:#010x} 站数");
    }
}

#[test]
fn tokenizer_vtable_single_slot_dtor() {
    // §6 三 PASS 句。
    let l1 = sta_pass("vt=0x");
    let vt = hex_after(l1, "PASS vt=");
    let col = hex_after(l1, "COL ");
    let rtti = l1.split_once("RTTI 名 ").unwrap().1.trim();
    assert_eq!(vt, anchors::VT_SELECTION_CIRCLE_TOKENIZER);
    assert_eq!(col, anchors::COL_SELECTION_CIRCLE_TOKENIZER);
    assert_eq!(rtti, anchors::RTTI_SELECTION_CIRCLE_TOKENIZER);
    let l2 = sta_pass("虚表恰");
    assert_eq!(dec_after(l2, "虚表恰 "), 1);
    let fns = fn_addrs(l2);
    assert_eq!(
        (fns[0], fns[1]),
        (anchors::FN_TOKENIZER_DTOR, anchors::FN_TOKENIZER_BASE_DTOR)
    );
    assert_eq!(anchors::STORM_FREE, hex_after(l2, "Storm 0x"));
    assert_eq!(anchors::TOKENIZER_VT_SLOTS, [anchors::FN_TOKENIZER_DTOR]);
    let l3 = line_with(statik(), "COL+0xc→TD");
    assert_eq!(anchors::TD_SELECTION_CIRCLE_TOKENIZER, hex_after(l3, "TD "));

    // 详情档 ⑧ 句：vt／COL／TD／45 站／31 宿主／带端。
    let line = detail_line("- **⑧CSelectionCircleTokenizer 虚表反索闭合");
    let (sites, hosts, band_end, band_host) = census_facts();
    assert_eq!(vt, hex_after(line, "vt="));
    assert_eq!(col, hex_after(line, "COL "));
    assert_eq!(
        anchors::TD_SELECTION_CIRCLE_TOKENIZER,
        hex_after(line, "TD ")
    );
    assert_eq!(
        (dec_after(line, "＝**"), dec_after(line, "站／")),
        (sites, hosts)
    );
    assert_eq!(hex_after(line, "带端 0x"), band_end);
    assert!(fn_addrs(line).contains(&band_host));
    assert!(line.contains(rtti));
    assert!(line.contains("逐站语义沿留未逐"));

    let Some(data) = game_dll() else { return };
    let img = PeImage::parse(data).expect("Game.dll PE 解析");
    // RTTI：[vt-4]＝COL；[COL]∈{0,1}；[COL+0xc]＝TD；[TD+8]＝名串。
    assert_eq!(u32_at(&img, vt - 4), col);
    assert!(matches!(u32_at(&img, col), 0 | 1), "COL 签名应为 0/1");
    assert_eq!(
        u32_at(&img, col + 12),
        anchors::TD_SELECTION_CIRCLE_TOKENIZER
    );
    let td = anchors::TD_SELECTION_CIRCLE_TOKENIZER;
    assert_eq!(cstr_va(&img, td + 8), rtti, "RTTI 名串内联于 TD+8");
    // 虚表槽：首个非 .text 值前恰 1 槽＝析构体。
    let mut slots = Vec::new();
    for i in 0..8 {
        let v = u32_at(&img, vt + 4 * i);
        if section_of(&img, v) != Some(".text") {
            break;
        }
        slots.push(v);
    }
    assert_eq!(slots, anchors::TOKENIZER_VT_SLOTS.to_vec());
}

#[test]
fn cunit_vt_presentation_slots_and_erratum() {
    // §2 槽行（专用行——PASS 句内「+0x12c/+0x130=…/…」为简写，不作槽表解析源）：
    // `+0xHHH=FUN_xxxxxxxx` 对 7 组（槽偏移序与体地址序各自机械解析后并合）。
    let line = line_with(statik(), "+0x064=FUN_6f6688d0");
    let offs = all_hex_after(line, "+0x");
    let fns = fn_addrs(line);
    assert_eq!((offs.len(), fns.len()), (7, 7), "{offs:#x?} {fns:#x?}");
    let slots: Vec<(u32, u32)> = offs.into_iter().zip(fns).collect();
    assert_eq!(slots, anchors::CUNIT_VT_PRESENTATION_SLOTS.to_vec());

    // 槽位勘误 PASS 句：体地址序 [653150, 6a0b10, 67a100, 67bb90, 668670, 667a40] 对槽偏移序
    // [0x88, 0x8c, 0xec, 0x12c, 0x130]——653150 占 +0x88（态值包装＋FUN_67a100(-1)）；
    // +0x8c＝真态设体 67bb90。尾项「FUN_6f667a40/6f667b40」第二体无 FUN_ 前缀＝简写，不入体序。
    let pass = sta_pass("CUnit vt：");
    let offs = all_hex_after(pass, "+0x");
    let fns = fn_addrs(pass);
    assert_eq!(
        (offs.len(), fns.len()),
        (5, 6),
        "offs {offs:#x?} fns {fns:#x?}"
    );
    assert!(pass.contains("+0x88=FUN_6f653150（态值包装 FUN_6a0b10＋FUN_67a100(-1)）"));
    assert!(pass.contains("+0x8c=FUN_6f67bb90（真态设体"));
    for (off, fn_) in [(offs[0], fns[0]), (offs[1], fns[3]), (offs[2], fns[4])] {
        assert_eq!(
            slots.iter().find(|s| s.1 == fn_),
            Some(&(off, fn_)),
            "FUN_{fn_:08x} 槽位"
        );
    }
    // 简写「+0x12c/+0x130=FUN_6f667a40/6f667b40」按位配对：第二体无 FUN_ 前缀、裸八位十六进制。
    let tail_marker = format!("FUN_{:08x}/", fns[5]);
    let tail_text = pass.split_once(&tail_marker).expect("PASS 句简写斜杠").1;
    let tail_digits: String = tail_text
        .chars()
        .take_while(|c| c.is_ascii_hexdigit())
        .collect();
    assert_eq!(tail_digits.len(), 8, "简写尾体应八位：{tail_digits}");
    let tail = u32::from_str_radix(&tail_digits, 16).unwrap();
    assert_eq!(
        slots.iter().find(|s| s.1 == tail),
        Some(&(offs[4], tail)),
        "简写尾体槽位"
    );
    assert_eq!(
        slots.iter().find(|s| s.1 == fns[5]),
        Some(&(offs[3], fns[5])),
        "简写首体槽位"
    );
    // 两体「无 E8/E9；dword 引用恰 CUnit vt+0xNNN」。
    let mut exact = Vec::new();
    for l in statik()
        .lines()
        .filter(|l| l.contains("：无 E8/E9；dword 引用恰 CUnit vt+0x"))
    {
        exact.push((fn_addrs(l)[0], hex_after(l, "vt+0x")));
    }
    assert_eq!(exact, [(fns[0], offs[0]), (fns[4], offs[2])]);
    let contains = line_with(statik(), "dword 引用含 CUnit vt+0x8c");
    assert_eq!(
        fn_addrs(contains)[0],
        war3::render::selection_circle::state_wrap::FN_STATE_SETTER
    );

    let Some(data) = game_dll() else { return };
    let img = PeImage::parse(data).expect("Game.dll PE 解析");
    for (off, fn_) in anchors::CUNIT_VT_PRESENTATION_SLOTS {
        assert_eq!(u32_at(&img, VT_CUNIT + off), fn_, "CUnit vt+{off:#x}");
    }
    for (fn_, off) in exact {
        assert!(
            rel_sites(&img, fn_).is_empty(),
            "FUN_{fn_:08x} 应无 E8/E9 站"
        );
        assert_eq!(
            dword_refs(&img, fn_),
            [VT_CUNIT + off],
            "FUN_{fn_:08x} dword 引用"
        );
    }
    let setter_refs = dword_refs(
        &img,
        war3::render::selection_circle::state_wrap::FN_STATE_SETTER,
    );
    assert!(
        setter_refs.contains(&(VT_CUNIT + 0x8c)),
        "真态设体 dword 引用应含 CUnit vt+0x8c"
    );
}

#[test]
fn pinned_bytes_gate() {
    let Some(data) = game_dll() else { return };
    let img = PeImage::parse(data).expect("Game.dll PE 解析");
    let mut hosts = std::collections::BTreeSet::new();
    for &(va, want) in PINNED_BYTES {
        assert_eq!(bytes_at(&img, va, want.len()), want, "{va:#010x}");
        hosts.insert(func_of(entries(), va));
    }
    eprintln!(
        "E0264 pinned bytes {} rows in {} host bodies",
        PINNED_BYTES.len(),
        hosts.len()
    );
}

#[test]
fn shape_for_uses_tier_chain() {
    // 父模块形状入口＝分档链＋变体（Dotted＝非本地）。
    let p = profile(4, &[10.0, 20.0, 30.0, 99.0]);
    let s = shape_for(25.0, 25.0, &p, true);
    assert_eq!((s.tier, s.variant), (2, CircleVariant::Plain));
    assert_eq!(
        (s.size_key().as_str(), s.texture_key().as_str()),
        ("Size02", "Texture02")
    );
    let s = shape_for(3.0, 7.0, &p, false);
    assert_eq!((s.tier, s.variant), (0, CircleVariant::Dotted));
    assert_eq!(s.texture_key(), "TextureDotted00");
}
