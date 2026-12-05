//! (a) ② 选圈半径乘链：`半径＝f32((GEAR·外观定义['scaleFactor'].+0x54)×2)`，查表未命中系数 1.0。
//!
//! 预期来源：emu §1 式句／模型句／「N 例」计数与定向行（gear·scale·源→f32 小端字节）；探针
//! `sec_radius` 的定向用例表（含摘要未打印的未命中／零比例行）；独立精确模型（整数实现，不经 f64）
//! 对执行台期望与随机有限值对。

use super::support::*;
use war3::pe::PeImage;
use war3::render::selection_circle::{anchors, radius};

/// §1 定向行 `(gear 位型, scale 位型, 查表命中, 期望 f32 小端字节)`。
fn radius_rows() -> Vec<(u32, u32, bool, [u8; 4])> {
    let line = line_with(emu(), "定向例（gear,scale,源→f32）：");
    let body = line.split_once('：').unwrap().1;
    body.split(" | ")
        .map(|cell| {
            let (ops, out) = cell.split_once('→').unwrap();
            let mut it = ops.split('·');
            let gear = parse_int(it.next().unwrap()) as u32;
            let scale = parse_int(it.next().unwrap()) as u32;
            let src = it.next().unwrap();
            assert!(src == "tbl" || src == "1.0", "源记号 `{src}` 非 tbl／1.0");
            assert_eq!(out.len(), 8, "f32 小端字节应 8 个十六进制位：{out}");
            let expect: [u8; 4] = (0..4)
                .map(|k| u8::from_str_radix(&out[2 * k..2 * k + 2], 16).unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            (gear, scale, src == "tbl", expect)
        })
        .collect()
}

/// f32 分解：`(负号, 尾数整数 m, 2 的幂 e)`，值＝(-1)^s·m·2^e（有限值专用）。
fn decompose_f32(bits: u32) -> (bool, u64, i32) {
    let s = bits >> 31 != 0;
    let exp = (bits >> 23) & 0xff;
    let frac = u64::from(bits & 0x7f_ffff);
    if exp == 0 {
        (s, frac, -149)
    } else {
        (s, (1 << 23) | frac, exp as i32 - 150)
    }
}

/// 「最近偶」右移（整数实现；移位 ≥ 尾数位宽即归零——v < 2^48）。
fn shr_rne(v: u64, shift: u32) -> u64 {
    if shift == 0 {
        return v;
    }
    if shift > 63 {
        return 0;
    }
    let keep = v >> shift;
    let rem = v & ((1u64 << shift) - 1);
    let half = 1u64 << (shift - 1);
    keep + u64::from(rem > half || (rem == half && keep & 1 == 1))
}

/// 独立精确模型：`a·b·2` 的单次 f32「最近偶」舍入（emu §1 模型句「精确积×2 单次 f32 舍入」）。
/// 整数实现、不经 f64；inf／NaN 操作数不在建模集（断言拒绝）。
fn exact_f32(a: u32, b: u32) -> u32 {
    for x in [a, b] {
        assert!(x & 0x7f80_0000 != 0x7f80_0000, "操作数 {x:#010x} 非有限值");
    }
    let (sa, ma, ea) = decompose_f32(a);
    let (sb, mb, eb) = decompose_f32(b);
    let sign = u32::from(sa != sb) << 31;
    let m = ma * mb;
    if m == 0 {
        return sign;
    }
    // 值 = m · 2^(ea+eb)；×2 ⇒ 指数 +1
    let e = ea + eb + 1;
    let p = 63 - m.leading_zeros();
    let mut top = p as i32 + e; // floor(log2 值)
    if top < -126 {
        // 次正规：以 2^-149 为单位自全精度单次舍入（== 2^23 即最小正规数 0x00800000）
        let k = e + 149;
        let frac = if k >= 0 {
            m << k
        } else {
            shr_rne(m, (-k) as u32)
        };
        return sign | frac as u32;
    }
    let mut q = if p > 23 {
        shr_rne(m, (p - 23) as u32)
    } else {
        m << (23 - p)
    };
    if q == 1 << 24 {
        q >>= 1;
        top += 1;
    }
    if top > 127 {
        return sign | 0x7f80_0000;
    }
    sign | (((top + 127) as u32) << 23) | ((q as u32) & 0x7f_ffff)
}

#[test]
fn radius_directed_rows_bit_exact() {
    // 式句（emu §1）：查表未命中 fld1／命中 fld [node+0x54]／fmul s／fadd st(0),st(0)。
    let formula = line_with(emu(), "st0=FUN_6f3260b0()(");
    for needle in [
        "查表未命中 fld1",
        "fld [node+0x54]",
        "fmul s",
        "fadd st(0),st(0)",
    ] {
        assert!(formula.contains(needle), "§1 式句缺 `{needle}`");
    }
    assert_eq!(
        radius::APPEARANCE_FIELD_SCALE_FACTOR,
        hex_after(formula, "[node+0x")
    );
    assert!(
        line_with(emu(), "模型=精确积×2").contains("单次 f32 舍入"),
        "§1 模型句缺「单次 f32 舍入」"
    );
    assert_eq!(dec_after(emu_pass("23 例"), "[PASS] "), 23);
    let rows = radius_rows();
    assert_eq!(rows.len(), 6, "摘要打印前 6 例");
    for (gear, scale, hit, expect) in rows {
        let arg = hit.then(|| f32::from_bits(scale));
        // 独立模型先对执行台期望，再核产品逐位。
        let s = if hit { scale } else { f32::to_bits(1.0) };
        assert_eq!(
            exact_f32(gear, s).to_le_bytes(),
            expect,
            "独立模型≠执行台期望（gear {gear:#x}·scale {scale:#x}）"
        );
        let got = radius::selection_radius(f32::from_bits(gear), arg);
        assert_eq!(
            got.to_le_bytes(),
            expect,
            "gear {gear:#x}·scale {scale:#x}·命中 {hit}"
        );
    }
}

#[test]
fn radius_probe_cases_and_random_vs_exact_model() {
    // 探针 §1 定向用例表 (gear, scale, node|0)——11 条，含摘要未打印的未命中／零比例行。
    let body = probe_section(probe_emu_src(), "radius");
    let cases = tuple_table(body, "cases");
    assert_eq!(cases.len(), 11);
    for c in &cases {
        assert_eq!(c.len(), 3, "{c:?}");
        let gear = parse_int(&c[0]) as u32;
        let scale = parse_int(&c[1]) as u32;
        let hit = c[2] != "0";
        let arg = hit.then(|| f32::from_bits(scale));
        assert_eq!(
            radius::selection_radius(f32::from_bits(gear), arg).to_bits(),
            exact_f32(gear, if hit { scale } else { f32::to_bits(1.0) }),
            "定向用例 {c:?}"
        );
    }
    // 未命中系数 1.0（fld1）；命中取原值。
    assert_eq!(radius::scale_factor_of(None).to_bits(), f32::to_bits(1.0));
    assert_eq!(
        radius::scale_factor_of(Some(0.25)).to_bits(),
        f32::to_bits(0.25)
    );

    // 随机有限值对：产品 vs 独立模型（LCG；inf／NaN 位型剔除——不在建模集；其余全位宽，含次正规
    // 与溢出边界）。
    let mut seed = 0x51u32;
    let mut next_finite = || loop {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let x = seed & 0x7fff_ffff;
        if x & 0x7f80_0000 != 0x7f80_0000 {
            return x;
        }
    };
    let mut subnormal_hits = 0;
    for _ in 0..4096 {
        let (a, b) = (next_finite(), next_finite());
        let want = exact_f32(a, b);
        if want & 0x7f80_0000 == 0 && want & 0x7f_ffff != 0 {
            subnormal_hits += 1;
        }
        assert_eq!(
            radius::selection_radius(f32::from_bits(a), Some(f32::from_bits(b))).to_bits(),
            want,
            "随机对 {a:#010x}·{b:#010x}"
        );
    }
    // 定向补次正规／溢出边界各一（随机未必命中）。
    let tiny = f32::from_bits(1).to_bits();
    for (a, b) in [
        (tiny, tiny),
        (0x0080_0000, 0x3f00_0000), // 最小正规 × 0.5 ×2 → 最小正规
        (0x007f_ffff, 0x3f00_0000), // 最大次正规 × 0.5 ×2 → 次正规
        (0x7f7f_ffff, 0x3f80_0000), // 最大有限 ×1 ×2 → 溢出 inf
        (0x7f7f_ffff, 0x3eff_ffff), // 最大有限 ×~0.5 ×2 → 有限（舍入边界）
        (0x3f80_0000, 0x0000_0000), // 比例 0 → +0
        (0x4049_0fdb, 0x3eaa_aaab), // π × 1/3：非可精确表示积
        (0x3dcccccd, 0x3f80_0000),
        (0x4000_0000, 0x3f80_0000),
        (0x3f80_0000, 0x3e99_999a),
    ] {
        assert_eq!(
            radius::selection_radius(f32::from_bits(a), Some(f32::from_bits(b))).to_bits(),
            exact_f32(a, b),
            "定向边界 {a:#010x}·{b:#010x}"
        );
    }
    eprintln!("E0264 radius random pairs 4096, subnormal results {subnormal_hits}");
}

#[test]
fn radius_anchors() {
    // 详情档 ② 句：四体地址序（句尾另引同族 getter FUN_6f02a4b0——不在本链）／两字段偏移／三串 VA。
    let line = detail_line("- **②半径乘链 ECX 展开定谳");
    let fns = fn_addrs(line);
    assert_eq!(fns.len(), 5, "{fns:#x?}");
    assert_eq!(
        &fns[..4],
        &[
            radius::FN_RADIUS,
            radius::FN_SCALE_OF_APPEARANCE,
            radius::FN_APPEARANCE_LOOKUP,
            radius::FN_GEAR_GETTER,
        ]
    );
    assert!(line.contains("同 FUN_6f02a4b0 族"));
    assert_eq!(radius::APPEARANCE_CONFIG_SLOT, hex_after(line, "[obj+0x"));
    assert_eq!(
        radius::APPEARANCE_FIELD_SCALE_FACTOR,
        hex_after(line, "[node+0x")
    );
    assert_eq!(
        radius::STR_APPEARANCE_SCALE_FACTOR,
        hex_after(line, "'scaleFactor'@")
    );
    assert_eq!(
        anchors::STR_SELECTIONCIRCLE,
        hex_after(line, "'SelectionCircle'@")
    );
    assert_eq!(radius::STR_GEAR_KEY, hex_after(line, "'ScaleFactor'@"));
    assert!(line.contains("查表未命中系数 1.0"));
    assert_eq!(radius::LOOKUP_MISS_SCALE, 1.0);

    // 执行台 §1 头行的四体序与详情档前四一致（头行不含句尾的同族 getter FUN_6f02a4b0）。
    assert_eq!(fn_addrs(line_with(emu(), "§1 选圈半径 ")), &fns[..4]);

    // 探针 STRS 表（串 ↔ VA）与产品常量对合。
    assert_eq!(str_va("scaleFactor"), radius::STR_APPEARANCE_SCALE_FACTOR);
    assert_eq!(str_va("ScaleFactor"), radius::STR_GEAR_KEY);
    assert_eq!(str_va("SelectionCircle"), anchors::STR_SELECTIONCIRCLE);

    // Game.dll 串字节门（比例读体的 fld1／fld [eax+0x54] 由 pinned_bytes 全表字节门统一验）。
    let Some(data) = game_dll() else { return };
    let img = PeImage::parse(data).expect("Game.dll PE 解析");
    for (va, s) in probe_strs() {
        assert_eq!(cstr_va(&img, *va), *s, "串常量 @{va:#010x}");
    }
}
