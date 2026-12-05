//! (c) ⑩ 影名键（外观定义表键 `'shadow'`→节点 `+0x4c`）与 (d) ⑦ UberSplat 叠层句柄门序
//! （`FUN_6f65a0f0`：清旧→'uberSplat' 节点+0x48 门→目标点→创建→写 unit+0x2d0）。
//!
//! 预期来源：emu §4 两行式句与 PASS 句（句柄 0xBEEF0001／创建实参 1／目标点实参 0／槽内容
//! {1,2,3}）；探针 `sec_splat` 的初值与创建替身返回值；详情档 ⑦⑩ 两句。

use super::support::*;
use war3::pe::PeImage;
use war3::render::selection_circle::radius;
use war3::render::unit_shadow::{self, ubersplat};

/// 替身 IO 记录步（结构化——目标点槽与创建首参须同一地址）。
#[derive(Debug, Clone, PartialEq)]
enum Step {
    Clear(u32),
    Target(u32, usize, u32),
    Create(usize, u32, u32, [f32; 3]),
}

#[derive(Default)]
struct SplatMock {
    log: Vec<Step>,
    handle: u32,
}

impl ubersplat::UberSplatIo for SplatMock {
    fn clear_old(&mut self, unit: u32) {
        self.log.push(Step::Clear(unit));
    }

    fn target_point(&mut self, unit: u32, out: &mut [f32; 3], arg: u32) {
        self.log
            .push(Step::Target(unit, out.as_mut_ptr() as usize, arg));
        *out = [1.0, 2.0, 3.0];
    }

    fn create(&mut self, point: &[f32; 3], splat_id: u32, flag: u32) -> u32 {
        self.log.push(Step::Create(
            point.as_ptr() as usize,
            splat_id,
            flag,
            *point,
        ));
        self.handle
    }
}

#[test]
fn ubersplat_gate_order() {
    // 式句两行（emu §4）：三体地址序／表串／字段偏移／两处实参；§4 头行＝刷新体＋配置读体＋替身。
    let l1 = line_with(emu(), "FUN_6f677720(unit) 清旧→");
    let l2 = line_with(emu(), "FUN_6f76d8d0(&out, cfg+0x48, 1)→");
    let body = format!("{l1}{l2}");
    assert_eq!(
        fn_addrs(&body),
        [
            ubersplat::FN_UBERSPLAT_CLEAR,
            ubersplat::FN_TARGET_POINT,
            ubersplat::FN_SPLAT_CREATE,
        ]
    );
    // §4 头行：刷新体＋配置读体＋查表替身（真体 FUN_6f327020）。
    assert_eq!(
        fn_addrs(line_with(emu(), "§4 UberSplat 创建 ")),
        [
            ubersplat::FN_UBERSPLAT_REFRESH,
            ubersplat::FN_UBERSPLAT_CONFIG,
            radius::FN_APPEARANCE_LOOKUP,
        ]
    );
    assert_eq!(
        ubersplat::STR_APPEARANCE_UBERSPLAT,
        hex_after(&body, "表 0x")
    );
    assert_eq!(
        ubersplat::APPEARANCE_FIELD_UBERSPLAT,
        hex_after(&body, "节点+0x")
    );
    assert_eq!(
        ubersplat::UNIT_FIELD_UBERSPLAT,
        hex_after(&body, "[unit+0x")
    );
    assert_eq!(
        ubersplat::TARGET_ARG as i64,
        dec_after(&body, "FUN_6f666d50(unit,&out,")
    );
    assert_eq!(ubersplat::CREATE_FLAG as i64, dec_after(&body, "cfg+0x48,"));
    assert_eq!(str_va("uberSplat"), ubersplat::STR_APPEARANCE_UBERSPLAT);

    // PASS 句：句柄／创建实参／目标点实参／槽内容。
    let pass = emu_pass("配置节点 0 → 只清旧");
    let id = hex_after(pass, "节点+0x48=");
    let (id2, flag) = pass
        .split_once("创建(&同槽,")
        .unwrap()
        .1
        .split_once(')')
        .unwrap()
        .0
        .split_once(',')
        .unwrap();
    assert_eq!(parse_int(id2) as u32, id);
    assert_eq!(parse_int(flag) as u32, ubersplat::CREATE_FLAG);
    assert_eq!(
        parse_int(
            pass.split_once("目标点(unit,&调用方栈槽,")
                .unwrap()
                .1
                .split_once(')')
                .unwrap()
                .0
        ) as u32,
        ubersplat::TARGET_ARG
    );
    let point: Vec<f32> = pass
        .split_once("槽内容写入 {")
        .unwrap()
        .1
        .split_once('}')
        .unwrap()
        .0
        .split(',')
        .map(|t| t.trim().parse::<f32>().unwrap())
        .collect();
    assert_eq!(point, [1.0, 2.0, 3.0]);
    assert!(pass.contains("+0x2d0 不动"), "§4 PASS 句缺「+0x2d0 不动」");

    // 探针源：槽初值／创建替身返回值／单位外观配置槽 +0x30。
    let src = probe_section(probe_emu_src(), "splat");
    let initial = hex_after(src, "rig.w32(u + 0x2D0, ") as i32;
    let handle = hex_after(src, "(1, ");
    assert_eq!(
        ubersplat::APPEARANCE_CONFIG_SLOT,
        hex_after(src, "rig.w32(u + 0x")
    );

    let unit = 0x6866_6D61u32;
    // 配置值 0（查表未命中与节点+0x48=0 同归——读数 D4：门＝test edi,edi）：只清旧、+0x2d0 不动。
    let mut slot = initial;
    let mut m = SplatMock::default();
    ubersplat::refresh(unit, 0, &mut slot, &mut m);
    assert_eq!(m.log, [Step::Clear(unit)]);
    assert_eq!(slot, initial);

    // 配置值非零：清旧→目标点(unit,&同槽,0)→创建(&同槽,值,1)→+0x2d0＝返回柄；
    // 目标点写入的 {1,2,3} 经同一槽原样到创建首参。
    m.log.clear();
    m.handle = handle;
    ubersplat::refresh(unit, id, &mut slot, &mut m);
    match m.log.as_slice() {
        [Step::Clear(c), Step::Target(tu, ptr, arg), Step::Create(cptr, cid, flag, pt)] => {
            assert_eq!((*c, *tu), (unit, unit));
            assert_eq!(
                (*arg, *cid, *flag),
                (ubersplat::TARGET_ARG, id, ubersplat::CREATE_FLAG)
            );
            assert_eq!(*cptr, *ptr, "创建首参＝目标点同一栈槽（&同槽）");
            assert_eq!(*pt, [1.0, 2.0, 3.0]);
        }
        other => panic!("门序应＝清旧→目标点→创建：{other:?}"),
    }
    assert_eq!(slot, handle as i32);
}

#[test]
fn ubersplat_and_shadow_anchors() {
    // 详情档 ⑦ 句：四体地址序（配置读体 FUN_6f326810 只出现在 emu §4 头行）。
    let l7 = detail_line("- **⑦unit+0x2d0 叠层业务语义定谳");
    assert_eq!(
        fn_addrs(l7),
        [
            ubersplat::FN_UBERSPLAT_REFRESH,
            ubersplat::FN_UBERSPLAT_CLEAR,
            ubersplat::FN_TARGET_POINT,
            ubersplat::FN_SPLAT_CREATE,
        ]
    );
    assert_eq!(ubersplat::STR_APPEARANCE_UBERSPLAT, hex_after(l7, "表 0x"));
    assert_eq!(
        ubersplat::APPEARANCE_FIELD_UBERSPLAT,
        hex_after(l7, "节点+0x")
    );
    assert_eq!(ubersplat::UNIT_FIELD_UBERSPLAT, hex_after(l7, "[unit+0x"));
    assert_eq!(
        ubersplat::TARGET_ARG as i64,
        dec_after(l7, "FUN_666d50(unit,&out,")
    );
    assert_eq!(ubersplat::CREATE_FLAG as i64, dec_after(l7, "cfg+0x48,"));
    assert!(l7.contains("配置缺→只清旧、+0x2d0 不动"));

    // 详情档 ⑩ 句：影名读体／查表体／贴印驱动体；键串；节点字段（主 +0x4c，同表族 +0x38/+0x48/+0x54）。
    let l10 = detail_line("- **⑩per-单位影名变体选择域定谳");
    assert_eq!(
        fn_addrs(l10),
        [
            unit_shadow::FN_SHADOW_NAME_OF_CONFIG,
            radius::FN_APPEARANCE_LOOKUP,
            unit_shadow::FN_STAMP_DRIVER,
        ]
    );
    assert_eq!(
        unit_shadow::STR_APPEARANCE_SHADOW,
        hex_after(l10, "键=**'shadow'@")
    );
    assert_eq!(
        all_hex_after(l10, "[node+0x"),
        [
            unit_shadow::APPEARANCE_FIELD_SHADOW_NAME,
            0x38,
            ubersplat::APPEARANCE_FIELD_UBERSPLAT,
            radius::APPEARANCE_FIELD_SCALE_FACTOR,
        ]
    );
    assert_eq!(str_va("shadow"), unit_shadow::STR_APPEARANCE_SHADOW);

    let Some(data) = game_dll() else { return };
    let img = PeImage::parse(data).expect("Game.dll PE 解析");
    for key in ["uberSplat", "shadow", "scaleFactor"] {
        let va = str_va(key);
        assert_eq!(cstr_va(&img, va), key, "{key}@{va:#010x}");
    }
}
