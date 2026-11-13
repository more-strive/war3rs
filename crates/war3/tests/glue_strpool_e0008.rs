//! E-0008 未决⑤⑥ 证据检查：`.rdata` 屏幕名串池全量枚举 + 浮点常量组零引用负证。
//!
//! 期望值取自 docs/evidence/e0008.md 增补（2026-11-13 静态收口），不从实现倒推。
//! 语料缺失=测试红，不做跳过。

mod common;

use common::sha256;
use std::path::Path;
use war3::glue::strpool::{
    contains, contains_mid, contains_pre, is_screen_title, lookup, lookup_pre, CONTROL_FLOATS,
    DEAD_FLOATS, DEAD_FLOAT_BASE_VA, EMPTY_STRING_VA, ESCAPED_TITLES, GLUE_FRAME_COUNT,
    GLUE_FRAME_RECORD_SIZE, GLUE_FRAME_REGISTRY, GLUE_FRAME_REGISTRY_VA, MAIN_VTABLE_VA,
    MAP_ICON_COUNT, MAP_ICON_PAIR_VA, MAP_ICON_SLOT_SIZE, MAP_ICON_TABLE, MAP_ICON_TABLE_VA,
    MID_POOL_END_VA, MID_POOL_START_VA, NAME_POOL_MID, NAME_POOL_PRE, POOL_END_VA, POOL_START_VA,
    PRE_POOL_END_VA, PRE_POOL_START_VA, SCREEN_NAME_POOL,
};
use war3::glue::{Screens, AUDIO_SLOT_COUNT, AUDIO_TABLE_VA, DESCRIPTOR_COUNT};
use war3::pe::PeImage;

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

/// 读一个字节（VA）。
fn byte_at<'a>(pe: &PeImage<'a>, va: u32) -> u8 {
    let rva = pe
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("{va:#x} 不在映像内"));
    pe.read(rva, 1).expect("字节不可读")[0]
}

/// 全映像滑窗统计某 4 字节小端值的出现次数（口径=段内逐字节平移，与登记扫描一致）。
fn count_dword_refs(data: &[u8], pe: &PeImage<'_>, va: u32) -> usize {
    let pat = va.to_le_bytes();
    let mut n = 0;
    for sec in pe.sections() {
        let start = sec.raw_pointer as usize;
        let end = (start + sec.raw_size as usize).min(data.len());
        if start >= end {
            continue;
        }
        let blob = &data[start..end];
        let mut i = 0usize;
        while i + 4 <= blob.len() {
            if blob[i..i + 4] == pat {
                n += 1;
            }
            i += 1;
        }
    }
    n
}

/// 未决⑤：池段内逐条 C 串与常量表**逐项**对合，且条数精确=35（无遗漏、无多余）。
#[test]
fn pool_entries_match_bytes_one_by_one() {
    let data = load();
    let pe = PeImage::parse(&data).expect("Game.dll 解析失败");

    let mut got: Vec<(u32, String)> = Vec::new();
    let mut cur = POOL_START_VA;
    while cur < POOL_END_VA {
        if byte_at(&pe, cur) == 0 {
            cur += 1;
            continue;
        }
        let rva = pe.va_to_rva(cur).expect("串起点不在映像内");
        let s = pe.cstr(rva, 64).expect("串不可读");
        got.push((cur, s.to_string()));
        cur += s.len() as u32 + 1;
    }

    assert_eq!(
        got.len(),
        SCREEN_NAME_POOL.len(),
        "池内实有串数与常量表不符"
    );
    for (i, ((gva, gs), (eva, es))) in got.iter().zip(SCREEN_NAME_POOL.iter()).enumerate() {
        assert_eq!(gva, eva, "第 {i} 条起点不符");
        assert_eq!(gs, es, "第 {i} 条内容不符（{gva:#x}）");
    }
    // 常量表 lookup 反向自洽。
    for (va, s) in SCREEN_NAME_POOL.iter() {
        assert_eq!(lookup(*va), Some(*s), "{va:#x} 查表不符");
    }
}

/// 未决⑤：池段边界——起点前一字不是串首（说明切分点任意）、终点后紧邻主 vtable。
#[test]
fn pool_bounds_are_not_section_boundaries() {
    let data = load();
    let pe = PeImage::parse(&data).expect("Game.dll 解析失败");

    // 终点后 0xe 字节填充即为主 vtable（`MAIN_VTABLE_VA`）。
    assert_eq!(MAIN_VTABLE_VA - POOL_END_VA, 0xe);
    let rva = pe.va_to_rva(MAIN_VTABLE_VA).expect("vtable 不在映像内");
    let first_slot = pe.read_u32(rva).expect("vtable 首槽不可读");
    assert_ne!(first_slot, 0, "主 vtable 首槽不应为空");

    // 池段起点不是任何 PE 段边界（证伪「0x6f97c168 起=区段边界」）。
    for sec in pe.sections() {
        assert_ne!(
            sec.virtual_address,
            POOL_START_VA - pe.image_base(),
            "池起点恰为段边界——与「非边界」结论矛盾"
        );
    }
}

/// 未决⑤：24 项描述符标题 = 池内 21 + 散落 3，且三项散落串内容与描述符表一致。
#[test]
fn descriptor_titles_split_into_pool_and_escaped() {
    let data = load();
    let pe = PeImage::parse(&data).expect("Game.dll 解析失败");
    let screens = Screens::parse(&pe).expect("描述符表解析失败");

    let mut in_pool = 0usize;
    let mut escaped = 0usize;
    for i in 0..DESCRIPTOR_COUNT {
        let title = screens.descriptor(i).expect("描述符缺项").title;
        let va = region_of_title(&pe, title);
        if contains(va) {
            in_pool += 1;
            assert_eq!(lookup(va), Some(title), "池内标题 {title} 查表不符");
        } else {
            escaped += 1;
            let hit = ESCAPED_TITLES.iter().find(|(_, _, s)| *s == title);
            assert!(hit.is_some(), "标题 {title} 既不落池也不在散落表");
            assert_eq!(hit.unwrap().1, va, "{title} 的 VA 与散落表不符");
        }
        assert!(is_screen_title(va), "{title} 应判为屏名");
    }
    assert_eq!(in_pool, 21, "池内标题应为 21 项");
    assert_eq!(escaped, 3, "散落标题应为 3 项");
}

/// 在描述符表内按标题串反查其 VA（不依赖表实现细节：扫 24 行的 +0 字段）。
fn region_of_title(pe: &PeImage<'_>, title: &str) -> u32 {
    let table = pe
        .va_to_rva(war3::glue::DESCRIPTOR_TABLE_VA)
        .expect("表不在映像内");
    for i in 0..DESCRIPTOR_COUNT {
        let va = pe
            .read_u32(table + (i * 12) as u32)
            .expect("标题字段不可读");
        let rva = pe.va_to_rva(va).expect("标题 VA 不可转 RVA");
        if pe.cstr(rva, 64) == Some(title) {
            return va;
        }
    }
    panic!("描述符表内找不到标题 {title}");
}

/// 前段串区（`0x6f97ba08..0x6f97c000`）76 条逐项对合。
#[test]
fn pre_pool_entries_match_bytes_one_by_one() {
    let data = load();
    let pe = PeImage::parse(&data).expect("Game.dll 解析失败");

    let mut got: Vec<(u32, String)> = Vec::new();
    let mut cur = PRE_POOL_START_VA;
    while cur < PRE_POOL_END_VA {
        if byte_at(&pe, cur) == 0 {
            cur += 1;
            continue;
        }
        let rva = pe.va_to_rva(cur).expect("串起点不在映像内");
        let s = pe.cstr(rva, 96).expect("串不可读");
        got.push((cur, s.to_string()));
        cur += s.len() as u32 + 1;
    }

    assert_eq!(got.len(), NAME_POOL_PRE.len(), "前段实有串数与常量表不符");
    for (i, ((gva, gs), (eva, es))) in got.iter().zip(NAME_POOL_PRE.iter()).enumerate() {
        assert_eq!(gva, eva, "前段第 {i} 条起点不符");
        assert_eq!(gs, es, "前段第 {i} 条内容不符（{gva:#x}）");
    }
    assert_eq!(lookup_pre(0x6f97_ba50), Some("TeamSetup"));
    assert!(contains_pre(0x6f97_ba50));
    assert!(!contains(0x6f97_ba50));
}

/// 两段串区互不重叠，且主池 35 条仍是描述符标题的唯一来源（TeamSetup 除外）。
#[test]
fn both_pools_do_not_overlap() {
    for (va, s) in NAME_POOL_PRE.iter() {
        assert!(
            !SCREEN_NAME_POOL.iter().any(|(v, _)| v == va),
            "前段 {s} @ {va:#x} 与主池重号"
        );
    }
    assert!(PRE_POOL_END_VA <= POOL_START_VA, "前段必须在主池之前");
    assert_eq!(POOL_START_VA - PRE_POOL_END_VA, 0x168, "中间未登记段长度");
}

/// 未决⑥：五枚常量逐枚读档比对位形（f32 位精确）。
#[test]
fn dead_float_group_bit_exact() {
    let data = load();
    let pe = PeImage::parse(&data).expect("Game.dll 解析失败");

    assert_eq!(DEAD_FLOAT_BASE_VA, EMPTY_STRING_VA);
    // 前 8 字节全零 = 空串。
    assert_eq!(byte_at(&pe, EMPTY_STRING_VA), 0);
    assert_eq!(byte_at(&pe, EMPTY_STRING_VA + 7), 0);

    for (va, v, name) in DEAD_FLOATS.iter() {
        let rva = pe.va_to_rva(*va).expect("常量不在映像内");
        let raw = pe.read_u32(rva).expect("常量不可读");
        assert_eq!(raw, v.to_bits(), "{name} @ {va:#x} 位形不符");
    }
}

/// 未决⑥ 核心负证：五枚常量全映像零引用；对照组（0.5f/1.0f）有数百站引用。
///
/// 若日后换档或本表被误改，此测试立即变红——把「死常量」从一次性观测
/// 固化为可回归的事实。
#[test]
fn dead_floats_have_zero_image_refs() {
    let data = load();
    let pe = PeImage::parse(&data).expect("Game.dll 解析失败");

    for (va, v, name) in DEAD_FLOATS.iter() {
        let n = count_dword_refs(&data, &pe, *va);
        assert_eq!(n, 0, "{name}（{v}）@ {va:#x} 意外出现 {n} 处引用");
    }
    // 空串常量必须**有**引用（否则「零引用」结论会被误读为整段都死）。
    let empty_refs = count_dword_refs(&data, &pe, EMPTY_STRING_VA);
    assert!(
        empty_refs >= 500,
        "空串常量引用数 {empty_refs} 远低于登记的 612 站"
    );
    // 对照组：同段通用常量有引用，证明扫描口径有效。
    for (va, v, name, registered) in CONTROL_FLOATS.iter() {
        let n = count_dword_refs(&data, &pe, *va);
        assert!(
            n >= registered * 9 / 10,
            "{name}（{v}）@ {va:#x} 引用数 {n} 远低于登记 {registered}"
        );
    }
}

// ── 中段串区 `0x6f97c000..0x6f97c168`（E-0008 增补：整片串区收尾）──────────

/// 读 VA 处的 u32。
fn u32_at(pe: &PeImage<'_>, va: u32) -> u32 {
    let rva = pe
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("{va:#x} 不在映像内"));
    pe.read_u32(rva).expect("u32 不可读")
}

/// 读 VA 处的 C 串。
fn cstr_at(pe: &PeImage<'_>, va: u32) -> String {
    let rva = pe
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("{va:#x} 不在映像内"));
    pe.cstr(rva, 64).expect("C 串不可读").to_string()
}

/// 中段 14 条逐项对合 + 4 字节对齐 + 三段首尾相接。
#[test]
fn mid_pool_entries_match_bytes_one_by_one() {
    let data = load();
    let pe = PeImage::parse(&data).expect("Game.dll 解析失败");

    assert_eq!(NAME_POOL_MID.len(), 14);
    assert_eq!(MID_POOL_END_VA - MID_POOL_START_VA, 0x168);
    // 三段首尾相接：前段终点 = 中段起点、中段终点 = 主池起点。
    assert_eq!(MID_POOL_START_VA, PRE_POOL_END_VA);
    assert_eq!(MID_POOL_END_VA, POOL_START_VA);

    for (i, (va, s)) in NAME_POOL_MID.iter().enumerate() {
        assert_eq!(va % 4, 0, "第 {i} 条 {s} 起点未 4 字节对齐");
        assert_eq!(&cstr_at(&pe, *va), s, "第 {i} 条内容不符（{va:#x}）");
        // 段内包含（末条末端在段终点之前）。
        assert!(*va + s.len() as u32 + 1 <= MID_POOL_END_VA);
        // 串尾 NUL 确实存在。
        assert_eq!(
            byte_at(&pe, *va + s.len() as u32),
            0,
            "第 {i} 条 {s} 缺 NUL"
        );
    }

    // 段末最后若干字节全为对齐填充（末条 `GlueScreenBnetLoop` 之后的 2 字节）。
    let last = NAME_POOL_MID[13];
    for va in (last.0 + last.1.len() as u32)..MID_POOL_END_VA {
        assert_eq!(byte_at(&pe, va), 0, "{va:#x} 应为对齐填充 0");
    }
}

/// 图标槽表：4 槽 × 8B，槽内 `+0` 串指针与常量表逐槽对合，`+4` 字段读数如实登记。
#[test]
fn map_icon_slots_match_bytes() {
    let data = load();
    let pe = PeImage::parse(&data).expect("Game.dll 解析失败");

    assert_eq!(MAP_ICON_TABLE.len(), MAP_ICON_COUNT);
    // `+4` 字段实测值（1 / 3 / 4 / float 0x3d888889）——语义未证，此处只锁读数。
    let follow: [u32; 4] = [1, 3, 4, 0x3d88_8889];
    for (i, (slot_va, path)) in MAP_ICON_TABLE.iter().enumerate() {
        let expect_slot = MAP_ICON_TABLE_VA + i as u32 * MAP_ICON_SLOT_SIZE;
        assert_eq!(*slot_va, expect_slot, "第 {i} 槽地址");
        let str_va = u32_at(&pe, *slot_va);
        assert_eq!(cstr_at(&pe, str_va), *path, "第 {i} 槽串不符");
        assert_eq!(
            u32_at(&pe, *slot_va + 4),
            follow[i],
            "第 {i} 槽 +4 字段读数变更"
        );
        // 槽内串指针必落在中段串区。
        assert!(contains_mid(str_va), "第 {i} 槽串 {str_va:#x} 不在中段");
    }

    // 倒序成对引用：低地址是 Blizzard、高地址是 Authenticated。
    assert_eq!(
        cstr_at(&pe, u32_at(&pe, MAP_ICON_PAIR_VA)),
        MAP_ICON_TABLE[1].1
    );
    assert_eq!(
        cstr_at(&pe, u32_at(&pe, MAP_ICON_PAIR_VA + 4)),
        MAP_ICON_TABLE[0].1
    );
}

/// 控件类注册表 42 项逐项对合：`{类名串, ctor, -1}`，记录流在第 42 项后转为浮点区。
#[test]
fn glue_frame_registry_matches_bytes() {
    let data = load();
    let pe = PeImage::parse(&data).expect("Game.dll 解析失败");

    assert_eq!(GLUE_FRAME_REGISTRY.len(), GLUE_FRAME_COUNT);
    for (i, f) in GLUE_FRAME_REGISTRY.iter().enumerate() {
        let rec = GLUE_FRAME_REGISTRY_VA + i as u32 * GLUE_FRAME_RECORD_SIZE;
        let name_va = u32_at(&pe, rec);
        assert_eq!(cstr_at(&pe, name_va), f.name, "第 {i} 项类名不符");
        assert_eq!(u32_at(&pe, rec + 4), f.ctor_va, "第 {i} 项 ctor 不符");
        assert_eq!(
            u32_at(&pe, rec + 8),
            0xffff_ffff,
            "第 {i} 项第三字段应为 -1"
        );
        // ctor 首字节为 MSVC `/GS` 函数序 `55 8b ec`。
        let mut pro = [0u8; 3];
        for (k, b) in pro.iter_mut().enumerate() {
            *b = byte_at(&pe, f.ctor_va + k as u32);
        }
        assert_eq!(pro, [0x55, 0x8b, 0xec], "{} ctor 非函数序", f.name);
    }

    // 记录流边界：第 42 项之后是浮点常量区（64.0f / 512.0f / 512.0f / 32.0f），
    // 不是记录（类名指针位置已是 float 位形）。
    let end = GLUE_FRAME_REGISTRY_VA + GLUE_FRAME_COUNT as u32 * GLUE_FRAME_RECORD_SIZE;
    assert_eq!(end, 0x6fb6_9358);
    assert_eq!(u32_at(&pe, end), 0x4280_0000);
    assert_eq!(u32_at(&pe, end + 4), 0x4400_0000);
}

/// 音频槽表 34 个指针的**落点普查**：中段 4 条音频名是该表全部非空指针的落点。
#[test]
fn audio_table_pointers_land_in_mid_pool() {
    let data = load();
    let pe = PeImage::parse(&data).expect("Game.dll 解析失败");

    let mut nulls = 0usize;
    let mut empties = 0usize;
    let mut named = std::collections::BTreeMap::<String, usize>::new();
    for slot in 0..AUDIO_SLOT_COUNT as u32 {
        for field in 0..2u32 {
            let ptr = u32_at(&pe, AUDIO_TABLE_VA + slot * 8 + field * 4);
            if ptr == 0 {
                nulls += 1;
                continue;
            }
            if ptr == EMPTY_STRING_VA {
                empties += 1;
                continue;
            }
            assert!(
                contains_mid(ptr),
                "槽 {slot} 字段 {field} 指针 {ptr:#x} 不在中段串区"
            );
            *named.entry(cstr_at(&pe, ptr)).or_default() += 1;
        }
    }

    // 34 指针 = 1 NULL（槽 0 音乐）+ 11 空串 + 22 命名（9+11+1+1）。
    assert_eq!(nulls, 1, "NULL 指针数");
    assert_eq!(empties, 11, "空串指针数");
    let total: usize = named.values().sum();
    assert_eq!(nulls + empties + total, AUDIO_SLOT_COUNT * 2);

    let expect: [(&str, usize); 4] = [
        ("GlueMusic", 9),
        ("GlueScreenLoop", 11),
        ("ChatMusic", 1),
        ("GlueScreenBnetLoop", 1),
    ];
    assert_eq!(named.len(), expect.len(), "非空音频名种类数");
    for (name, n) in expect {
        assert_eq!(named.get(name).copied(), Some(n), "{name} 引用计数");
        assert!(
            NAME_POOL_MID.iter().any(|(_, s)| *s == name),
            "{name} 应在中段串区（音频表指针落点）"
        );
    }
}
