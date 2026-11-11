//! E-0090 证据检查：glue 屏幕族静态面五表活档互证。
//!
//! 期望值取自 docs/evidence/ E-0013（e0011-builders.txt 24 行）、E-0064
//! （e0064-screen-vtables.txt 主/次表 + 同位对表 + overrides 槽角色节）、E-0063
//! （e0063-setscreen.txt 六常量表 + e0063-callsites.txt 20 调用点汇编面）、
//! E-0059（e0059-vtable-slots.txt 57 槽全值），不从实现输出倒推。
//! 语料缺失/任何一处活档字节与编入常量不符 = 测试红，不做跳过。

mod common;

use common::sha256;
use std::path::Path;
use war3::glue::{builders::BUILDERS, gluemgr, overrides, setscreen, vtables, Screens};
use war3::pe::PeImage;
use war3::rtti;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn load() -> Vec<u8> {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与登记不符"
    );
    data
}

/// ① 构建器双源互证：E-0013 探针表 × E-0008 描述符表（两独立取证源）逐屏
/// builder_va/FrameDef 名全等；构造包装与构建器均落 `.text`。
#[test]
fn builders_cross_match_descriptors() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let screens = Screens::parse(&image).expect("描述符表解析失败");

    assert_eq!(BUILDERS.len(), 24);
    for b in &BUILDERS {
        let desc = screens.descriptor(b.index as usize).unwrap();
        assert_eq!(
            b.frame_def, desc.title,
            "第 {} 屏 FrameDef 名两源不符（E-0013 vs E-0008）",
            b.index
        );
        assert_eq!(
            b.builder_va, desc.builder_va,
            "第 {} 屏构建器 VA 两源不符（E-0013 vs E-0008）",
            b.index
        );
        assert!(rtti::is_code(&image, b.builder_va), "构建器不在 .text");
        assert!(rtti::is_code(&image, b.ctor_va), "构造包装不在 .text");
        assert!(b.object_size > 0);
    }
}

/// ② E-0064 未决收口锚：17/18/21/22 的 `.h` 锚非严格类名，RTTI 主表实锚
/// CQuickReplayDialog/CQuickReplayConfirmDialog/CTeamColorMenu/CLoadingPlayerSlot。
#[test]
fn anchor_exceptions_closed_by_rtti() {
    for (idx, real) in [
        (17u8, "CQuickReplayDialog"),
        (18, "CQuickReplayConfirmDialog"),
        (21, "CTeamColorMenu"),
        (22, "CLoadingPlayerSlot"),
    ] {
        let sv = vtables::screen_vtable(idx as usize).unwrap();
        assert_eq!(sv.class, real, "第 {idx} 屏 RTTI 定名与 E-0064 不符");
        assert_ne!(
            BUILDERS[idx as usize].class_anchor, real,
            "第 {idx} 屏 .h 锚与 RTTI 类名相同——E-0013 例外行记载失效"
        );
    }
}

/// ③ 主表 RTTI 活档直读：24 屏 vtable 槽数 == 族声明（57/59/95），表尾 COL
/// 修饰名/类名与编入值逐屏全等。
#[test]
fn screen_vtables_rtti_live() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    let mut family_57 = 0;
    let mut family_59 = 0;
    let mut family_95 = 0;
    for sv in &vtables::SCREEN_VTABLES {
        let vt = rtti::read_vtable(&image, sv.vtable_va).expect("vtable 读取失败");
        assert_eq!(
            vt.len(),
            sv.slot_count as usize,
            "第 {} 屏槽数与 E-0064 不符",
            sv.index
        );
        let loc = vt
            .locator
            .as_ref()
            .unwrap_or_else(|| panic!("第 {} 屏表尾无 COL", sv.index));
        assert_eq!(
            loc.type_descriptor.raw_name, sv.rtti,
            "第 {} 屏 RTTI 修饰名与 E-0064 不符",
            sv.index
        );
        assert_eq!(
            loc.type_descriptor.class_name,
            Some(sv.class),
            "第 {} 屏类名反修饰不符",
            sv.index
        );
        match sv.slot_count {
            57 => family_57 += 1,
            59 => family_59 += 1,
            95 => family_95 += 1,
            _ => panic!("未知槽位族"),
        }
    }
    assert_eq!(
        (family_57, family_59, family_95),
        (20, 3, 1),
        "三族分布与 E-0064 不符"
    );
}

/// ④ 次表面：@0xb4 全为九槽族；有 RTTI 的次表活档验类名（None 行如实跳过，
/// 不猜）。CLoading/CLocalMultiplayerLoad 主表被多屏 ctor 复用——同一 VA 在
/// 次表引用行与主表行是同一张表。
#[test]
fn embedded_vtables_live() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    for e in &vtables::EMBEDDED_VTABLES {
        if e.disp == vtables::DISP_MULTIBASE {
            assert_eq!(e.slot_count, 9, "@0xb4 次表非九槽族（E-0064）");
        }
        let vt = rtti::read_vtable(&image, e.vtable_va).expect("次表读取失败");
        assert_eq!(
            vt.len(),
            e.slot_count as usize,
            "owner {} 次表 0x{:08x} 槽数与 E-0064 不符",
            e.owner,
            e.vtable_va
        );
        if let Some(name) = e.rtti {
            let loc = vt.locator.as_ref().unwrap_or_else(|| {
                panic!("owner {} 次表 0x{:08x} 有名无 COL", e.owner, e.vtable_va)
            });
            assert_eq!(
                loc.type_descriptor.class_name,
                Some(name),
                "owner {} 次表 0x{:08x} 类名与 E-0064 不符",
                e.owner,
                e.vtable_va
            );
        }
    }
}

/// ⑤ 覆写对表活档逐值：每条覆写地址 == 该屏主 vtable 对应槽的活档值
/// （E-0064 探针从 ctor 直扫定名，本测试从 vtable 数据面反向闭合）。
#[test]
fn overrides_live_from_vtables() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    assert_eq!(
        overrides::OVERRIDES.len(),
        103,
        "覆写总数与 E-0064 同位对表不符"
    );
    for o in &overrides::OVERRIDES {
        let sv = vtables::screen_vtable(o.index as usize).unwrap();
        let vt = rtti::read_vtable(&image, sv.vtable_va).expect("vtable 读取失败");
        let live = vt.slot(o.slot as usize).unwrap();
        assert_eq!(
            live, o.va,
            "第 {} 屏槽 {} 覆写值与活档不符",
            o.index, o.slot
        );
    }
    // 59/95 槽族四屏覆写面未投桥（E-0064 未决④）——不应出现在对表。
    for idx in overrides::NON_57_FAMILY {
        assert!(
            overrides::overrides_for(idx).next().is_none(),
            "第 {idx} 屏（非 57 槽族）不应有覆写行"
        );
    }
}

/// ⑥ CGlueMgr 57 槽逐值：编入全表与活档 0x6f97c3f8 起表逐 u32 相等（E-0059）。
#[test]
fn gluemgr_slots_live() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    let vt = rtti::read_vtable(&image, gluemgr::GLUEMGR_VTABLE_VA).expect("vtable 读取失败");
    assert_eq!(vt.len(), gluemgr::GLUEMGR_SLOT_COUNT);
    assert_eq!(vt.slots.as_slice(), &gluemgr::GLUEMGR_SLOTS[..]);
    let loc = vt.locator.as_ref().expect("CGlueMgr 表尾无 COL");
    assert_eq!(loc.type_descriptor.raw_name, ".?AVCGlueMgr@@");
    assert_eq!(
        loc.type_descriptor.va, 0x6fb8_9eec,
        "COL 类型描述符与 E-0059 不符"
    );
}

/// ⑦ SetScreen 20 调用点 rel32 活档验证：每点指令字节 E8，目标 == 0x6f2e6520
/// （E-0063 汇编面全 20 处）。六常量场景表与调用点表自洽。
#[test]
fn setscreen_callers_rel32_live() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    assert_eq!(
        setscreen::CALLERS.len(),
        20,
        "调用点数与 E-0008/E-0063 xref 计数不符"
    );
    assert_eq!(setscreen::constant_count(), 6);
    assert_eq!(setscreen::variable_count(), 14);

    for c in &setscreen::CALLERS {
        let rva = image.va_to_rva(c.call_va).expect("调用点不在映射内");
        let op = image.read(rva, 5).expect("调用点读取失败");
        assert_eq!(op[0], 0xE8, "0x{:08x} 非 call rel32", c.call_va);
        let rel = i32::from_le_bytes([op[1], op[2], op[3], op[4]]);
        let target = (c.call_va as i64 + 5 + rel as i64) as u32;
        assert_eq!(
            target,
            setscreen::SETSCREEN_VA,
            "0x{:08x} 调用目标非 SetScreen",
            c.call_va
        );
    }

    // 六常量场景（E-0063 §2 表）与调用点表逐行对齐。
    for (call_va, enum_, _) in setscreen::CONSTANT_SCENES {
        let c = setscreen::CALLERS
            .iter()
            .find(|c| c.call_va == call_va)
            .expect("场景表调用点不在总表");
        assert_eq!(
            c.arg,
            setscreen::ArgSource::Constant(enum_),
            "0x{call_va:08x} 常量枚举与场景表不符"
        );
    }
}

/// ⑧ 变量点宿主交叉：14 变量宿主中 11 个恰为 24 屏槽3 事件分发器覆写地址
/// （E-0063 宿主簇 × E-0064 覆写面两证据线独立互证）；3 散点类归属沿
/// E-0063 未决⑤留开。
#[test]
fn setscreen_variable_hosts_are_slot3_overrides() {
    let slot3: std::collections::HashSet<u32> = overrides::OVERRIDES
        .iter()
        .filter(|o| o.slot == 3)
        .map(|o| o.va)
        .collect();
    assert_eq!(
        slot3.len(),
        19,
        "槽3 覆写应 19 屏各一（57 槽族 20 屏减 Title；22 号为基线值行）"
    );

    let mut crossed = 0;
    for c in &setscreen::CALLERS {
        if matches!(
            c.arg,
            setscreen::ArgSource::ObjectField { .. } | setscreen::ArgSource::GlobalMemory(_)
        ) && slot3.contains(&c.host_va)
        {
            crossed += 1;
        }
    }
    assert_eq!(crossed, 11, "变量宿主×槽3 覆写交叉数与两证据线不符");
}

/// ⑨ 槽55 FDF 装载锚：FDF_LOADS 每行 VA 与 OVERRIDES 槽 55 行同一函数；
/// Title（0）无行 = 纯代码屏；BattleNetChatroom 薄体按钮空。
#[test]
fn fdf_loads_align_overrides() {
    for f in &overrides::FDF_LOADS {
        assert_eq!(
            overrides::override_va(f.index, 55),
            Some(f.va),
            "第 {} 屏槽55 装载函数与覆写表不符",
            f.index
        );
    }
    assert!(
        overrides::FDF_LOADS.iter().all(|f| f.index != 0),
        "Title 不应有 FDF 装载行"
    );
    let bnc = overrides::FDF_LOADS.iter().find(|f| f.index == 16).unwrap();
    assert!(
        bnc.buttons.is_empty(),
        "BattleNetChatroom 槽55 为薄体（E-0064）"
    );
    // MainMenu 9 按钮（E-0064 事实④）。
    let mm = overrides::FDF_LOADS.iter().find(|f| f.index == 2).unwrap();
    assert_eq!(mm.buttons.len(), 9);
}

/// ⑩ 编入域自洽：入场 id 表与槽30 特化屏不重叠；取消目标表不含 MainMenu
/// （双值单列）；E-0059 已定名槽与 GLUEMGR_SLOTS 覆盖一致（抽锚）。
#[test]
fn tables_self_consistent() {
    for (idx, _) in overrides::ENTRY_IDS {
        assert!(
            !overrides::ENTRY_SPECIALIZED.contains(&idx),
            "第 {idx} 屏同时在场 id 表与特化表"
        );
    }
    for (idx, _) in overrides::CANCEL_TARGETS {
        assert_ne!(idx, 2, "MainMenu 双值不应进单值表");
    }
    // E-0059 抽锚：槽9 渲染主槽 / 槽55 FDF 基线 / 槽54 卸载。
    assert_eq!(gluemgr::GLUEMGR_SLOTS[9], 0x6f09_9210);
    assert_eq!(gluemgr::GLUEMGR_SLOTS[54], 0x6f0a_1870);
    assert_eq!(gluemgr::GLUEMGR_SLOTS[55], 0x6f0a_1960);
    assert_eq!(gluemgr::slot_semantic(9).is_some(), true);
    assert_eq!(gluemgr::slot_semantic(5), None, "未定名槽不得有语义名");
}
