//! E-0038 证据检查：Storm 注册表配置面静态契约（303 读 / 304 写 + 四助手 + 八包装 +
//! Game.dll 调用面）。
//!
//! 期望值取自 docs/evidence/e0038.md 与 `evidence/summaries/e0038-storm-registry.txt`
//! （284 项断言全量数据）：两跳转表十项目标、十 case→全局映射与特例、根前缀两串、
//! flags 位语义、八包装 ret/实参序、Game.dll 调用点计数与常量 flags 集、负证据。
//! 语料缺失/哈希不符=红，不做跳过；活档互证全部走 PeImage 字节直读。

mod common;

use common::sha256;
use std::path::Path;
use war3::pe::PeImage;
use war3::storm::registry::{
    self as reg, CaseKind, WrapperHelper, CASES, FLAG_BITS, GAME_CALL_COUNTS,
    GAME_CONSTANT_FLAGS_SET, GAME_PINNED_CALLS, GAME_THUNK_RVAS, NEG_INSTALLPATH_HITS,
    READ_CASE8_HELPER_VA, READ_CASE_TARGETS, READ_JUMP_TABLE_VA, WRAPPERS, WRITE_CASE_TARGETS,
    WRITE_JUMP_TABLE_VA,
};

fn corpus(name: &str) -> String {
    format!(
        "{}/../../testdata/WarcraftIIIFrozenThrone/{name}",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn load(name: &str) -> Vec<u8> {
    let path = corpus(name);
    assert!(Path::new(&path).exists(), "缺基准语料 {name}");
    std::fs::read(&path).expect("语料读取失败")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// 基准身份（docs/EVIDENCE.md 基准身份表 + E-0038 目标行）。
const STORM_DLL_SHA256: &str = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb";
const STORM_DLL_LEN: usize = 334_312;

/// 装载 Storm.dll 并过哈希门（身份不符即红），返回可跨断言使用的映像（测试进程
/// 一次性泄漏语料字节）。
fn storm() -> PeImage<'static> {
    let data = load("Storm.dll");
    let digest = hex(&sha256(&data));
    assert_eq!(digest, STORM_DLL_SHA256, "Storm.dll 身份不符（哈希门）");
    assert_eq!(data.len(), STORM_DLL_LEN, "Storm.dll 长度不符（哈希门）");
    let leaked: &'static [u8] = Box::leak(data.into_boxed_slice());
    let image = PeImage::parse(leaked).expect("PE 头解析失败");
    assert_eq!(image.image_base(), 0x1500_0000, "image_base 不符（哈希门）");
    image
}

/// 哈希门独立成测：身份不符时后续活档互证全部无意义。
#[test]
fn storm_dll_identity_gate() {
    let _ = storm();
}

/// 303/304 入口域检查与跳转表指令：`dec/cmp 9` 越界即失败、`jmp [eax*4+表]` 立即数直读。
#[test]
fn dispatch_entries_and_jump_tables_live() {
    let image = storm();

    // #303 入口（RVA 0x35860）尾部：`mov eax,[ebp+8]; dec eax; cmp eax,9; ja 失败;
    // jmp [eax*4+0x15035998]`——域检查 7 字节 + ja 2 字节后是间接跳。
    let r = image.read(0x3588f, 12).expect("303 域检查/跳转指令缺失");
    assert!(r[..7] == [0x8b, 0x45, 0x08, 0x48, 0x83, 0xf8, 0x09]);
    assert!(r[7..9] == [0x77, 0xea], "303 越界应为 ja 回失败出口");
    assert!(r[9..12] == [0xff, 0x24, 0x85], "303 应为 jmp [eax*4+…]");
    let table = image.read_u32(0x3589b).expect("303 跳转表 VA 读取失败");
    assert_eq!(table, READ_JUMP_TABLE_VA, "303 跳转表 VA 不符");

    // #304 入口（RVA 0x359c0）：同形域检查（jcc32 6 字节）+ 间接跳。
    let r = image.read(0x359d6, 16).expect("304 域检查/跳转指令缺失");
    assert!(r[..7] == [0x8b, 0x45, 0x08, 0x48, 0x83, 0xf8, 0x09]);
    assert!(r[7] == 0x0f && r[8] == 0x87, "304 越界应为 jcc32");
    assert!(r[13..16] == [0xff, 0x24, 0x85], "304 应为 jmp [eax*4+…]");
    let table = image.read_u32(0x359e6).expect("304 跳转表 VA 读取失败");
    assert_eq!(table, WRITE_JUMP_TABLE_VA, "304 跳转表 VA 不符");

    // 两跳转表十项逐字节直读（表内是绝对 VA）。
    let read_table_rva = image
        .va_to_rva(READ_JUMP_TABLE_VA)
        .expect("303 跳转表 VA 不在映像内");
    let write_table_rva = image
        .va_to_rva(WRITE_JUMP_TABLE_VA)
        .expect("304 跳转表 VA 不在映像内");
    for (i, want) in READ_CASE_TARGETS.iter().enumerate() {
        let got = image
            .read_u32(read_table_rva + (i as u32) * 4)
            .unwrap_or_else(|| panic!("303 跳转表第 {} 项缺失", i + 1));
        assert_eq!(got, *want, "303 case {} 跳转目标不符", i + 1);
    }
    for (i, want) in WRITE_CASE_TARGETS.iter().enumerate() {
        let got = image
            .read_u32(write_table_rva + (i as u32) * 4)
            .unwrap_or_else(|| panic!("304 跳转表第 {} 项缺失", i + 1));
        assert_eq!(got, *want, "304 case {} 跳转目标不符", i + 1);
    }

    // 表驱互证：跳转目标全部落在 .text，且与 CASES 表同序。
    let text = image.section(".text").expect("缺 .text");
    for (i, case) in CASES.iter().enumerate() {
        assert_eq!(case.case_no as usize, i + 1, "CASES 表序号错位");
        let target_rva = READ_CASE_TARGETS[i] - image.image_base();
        let target_rva_w = WRITE_CASE_TARGETS[i] - image.image_base();
        for rva in [target_rva, target_rva_w] {
            assert!(
                rva >= text.virtual_address && rva < text.virtual_address + text.raw_size,
                "case {} 跳转目标 {rva:#x} 不在 .text",
                i + 1
            );
        }
    }
}

/// 根前缀两串与空串回落串活档直读。
#[test]
fn root_prefix_strings_live() {
    let image = storm();

    let bnet = image
        .cstr(
            image
                .va_to_rva(reg::ROOT_BATTLE_NET_VA)
                .expect("bit1 根前缀 VA 失效"),
            64,
        )
        .expect("Software\\Battle.net\\ 读取失败");
    assert_eq!(bnet, reg::ROOT_BATTLE_NET);
    assert_eq!(bnet, "Software\\Battle.net\\");

    let bliz = image
        .cstr(
            image
                .va_to_rva(reg::ROOT_BLIZZARD_VA)
                .expect("默认根前缀 VA 失效"),
            64,
        )
        .expect("Software\\Blizzard Entertainment\\ 读取失败");
    assert_eq!(bliz, reg::ROOT_BLIZZARD);
    assert_eq!(bliz, "Software\\Blizzard Entertainment\\");

    let empty = image
        .cstr(
            image.va_to_rva(reg::EMPTY_STRING_VA).expect("空串 VA 失效"),
            8,
        )
        .expect("空串读取失败");
    assert_eq!(empty, "", "#424 NULL 数据回落串应为空串");
}

/// 304 写 case→全局映射活档抽验：每个 case 体内出现其全局 VA 的 LE 字节；特例字节
/// （case2 二次幂检查、case8 失败块、case9/10 布尔化、case6 双 dword+尺寸 8）直读。
#[test]
fn write_case_global_map_live() {
    let image = storm();

    // case 体范围（RVA，前闭后开）取自摘要逐 case 块。
    let bodies: [(u32, u32); 10] = [
        (0x359ea, 0x35a09),
        (0x35a0c, 0x35a48),
        (0x35a4b, 0x35a6a),
        (0x35a6d, 0x35a8c),
        (0x35a8f, 0x35aae),
        (0x35ab1, 0x35ad8),
        (0x35adb, 0x35af6),
        (0x35b3f, 0x35b46),
        (0x35af9, 0x35b19),
        (0x35b1c, 0x35b3c),
    ];
    let all_globals: Vec<u32> = CASES
        .iter()
        .flat_map(|c| c.globals.iter().copied())
        .collect();

    for (i, (start, end)) in bodies.iter().enumerate() {
        let case = &CASES[i];
        let body = image
            .read(*start, (end - start) as usize)
            .unwrap_or_else(|| panic!("304 case {} 体读取失败", i + 1));
        for g in case.globals {
            let needle = g.to_le_bytes();
            assert!(
                body.windows(4).any(|w| w == needle),
                "304 case {} 体 {:#x}..{:#x} 未见全局 {:#x}",
                i + 1,
                start,
                end,
                g
            );
        }
        if case.globals.is_empty() {
            // case 8：失败块内不得出现任何已知全局。
            for g in &all_globals {
                let needle = g.to_le_bytes();
                assert!(
                    !body.windows(4).any(|w| w == needle),
                    "304 case 8 失败块不应引用全局 {g:#x}"
                );
            }
        }
    }

    // case 8 失败块全文：xor eax,eax; pop esi; pop ebp; ret 0xc。
    let fail = image.read(0x35b3f, 7).expect("失败块读取失败");
    assert!(fail == [0x33, 0xc0, 0x5e, 0x5d, 0xc2, 0x0c, 0x00]);

    // case 2 二次幂检查序列：lea ecx,[edx-1]; xor ecx,edx; lea eax,[edx*2+0xffffffff];
    // cmp ecx,eax（0x35a20..0x35a2e，14 字节）。
    let pow2 = image.read(0x35a20, 14).expect("case2 二次幂序列读取失败");
    assert!(pow2[..5] == [0x8d, 0x4a, 0xff, 0x33, 0xca]);
    assert!(pow2[5..13] == [0x8d, 0x04, 0x55, 0xff, 0xff, 0xff, 0xff, 0x3b]);
    assert!(pow2[13..] == [0xc8]);

    // case 6：尺寸要求 8 + 双 dword 存全局。
    let case6 = image.read(0x35ab1, 0x27).expect("case6 体读取失败");
    assert!(
        case6[..4] == [0x83, 0x7d, 0x10, 0x08],
        "case6 尺寸要求应为 8"
    );
    for g in [0x1505_7724u32, 0x1505_7728] {
        let needle = g.to_le_bytes();
        assert!(case6.windows(4).any(|w| w == needle), "case6 缺全局 {g:#x}");
    }

    // case 9/10 布尔化：cmp [esi],eax（39 06）在前、setne eax（0f 95 c0）在后。
    for (start, global) in [(0x35af9u32, 0x1505_771cu32), (0x35b1c, 0x1505_7720)] {
        let body = image.read(start, 0x20).expect("case9/10 体读取失败");
        let needle = global.to_le_bytes();
        assert!(body.windows(4).any(|w| w == needle), "缺全局 {global:#x}");
        let cmp_pos = body
            .windows(2)
            .position(|w| w == [0x39, 0x06])
            .unwrap_or_else(|| panic!("{start:#x} 体未见 cmp [esi],eax"));
        let setne_pos = body
            .windows(3)
            .position(|w| w == [0x0f, 0x95, 0xc0])
            .unwrap_or_else(|| panic!("{start:#x} 体未见 setne 布尔化"));
        assert!(cmp_pos < setne_pos, "布尔化应先 cmp 后 setne");
    }

    // 单 dword case 尺寸要求 4（case1 为代表）；case8 跳转表目标即失败块。
    let case1 = image.read(0x359ea, 4).expect("case1 体读取失败");
    assert!(case1 == [0x83, 0x7d, 0x10, 0x04], "case1 尺寸要求应为 4");
    assert_eq!(
        WRITE_CASE_TARGETS[7] - image.image_base(),
        0x35b3f,
        "case8 应落失败块"
    );
}

/// 303 读 case 活档互证：同组全局读出（`a1 <imm32>` 形）、case6/8 尺寸门槛 8、
/// case8 先调 0x20a20（call rel32 解码）、共享尾回填 `*arg3=4`。
#[test]
fn read_case_globals_live() {
    let image = storm();

    // 尺寸门槛：case1..5/7/9/10 为 cmp [esi],4；case6/8 为 cmp [esi],8。
    let heads = [
        0x3589fu32, 0x358ae, 0x358bd, 0x358cc, 0x358db, 0x358ea, 0x35916, 0x35926, 0x3595d, 0x3596d,
    ];
    for (i, start) in heads.iter().enumerate() {
        let head = image
            .read(*start, 3)
            .unwrap_or_else(|| panic!("303 case{} 头缺失", i + 1));
        let want: u8 = if i == 5 || i == 7 { 0x08 } else { 0x04 };
        assert!(
            head == [0x83, 0x3e, want],
            "303 case{} 尺寸门槛不符（期望 {}）",
            i + 1,
            want
        );
    }

    // 每个有全局的 case 体内出现其全局 VA（读方向 a1 <imm32> 形）。
    let bodies: [(u32, u32); 10] = [
        (0x3589f, 0x358a9),
        (0x358ae, 0x358b8),
        (0x358bd, 0x358c7),
        (0x358cc, 0x358d6),
        (0x358db, 0x358e5),
        (0x358ea, 0x35913),
        (0x35916, 0x35924),
        (0x35926, 0x3595a),
        (0x3595d, 0x3596b),
        (0x3596d, 0x35992),
    ];
    for (i, (start, end)) in bodies.iter().enumerate() {
        let body = image
            .read(*start, (end - start) as usize)
            .unwrap_or_else(|| panic!("303 case{} 体读取失败", i + 1));
        for g in CASES[i].globals {
            let needle = g.to_le_bytes();
            assert!(
                body.windows(4).any(|w| w == needle),
                "303 case{} 体未见全局 {:#x}",
                i + 1,
                g
            );
        }
    }

    // case 8 先调 0x20a20：call rel32（0x35935 处）解码回目标 VA。
    let call_rva = 0x35935u32;
    let op = image.read(call_rva, 5).expect("case8 call 读取失败");
    assert_eq!(op[0], 0xe8, "case8 应为 call rel32");
    let rel = i32::from_le_bytes(op[1..5].try_into().unwrap());
    let target = (call_rva as i64 + 5 + rel as i64) as u32 + image.image_base();
    assert_eq!(target, READ_CASE8_HELPER_VA, "case8 先调目标不符");
    assert_eq!(READ_CASE8_HELPER_VA, 0x1502_0a20);

    // 共享尾（0x3597b）：mov [edi],eax; push 0; mov dword [esi],4（尺寸回填 4）。
    let tail = image.read(0x3597b, 10).expect("共享尾读取失败");
    assert!(tail[..2] == [0x89, 0x07]);
    assert!(tail[4..10] == [0xc7, 0x06, 0x04, 0x00, 0x00, 0x00]);
}

/// 纯常量面断言：flags 位语义、四助手/写参数、八包装表、424 类型公式、
/// Game.dll 调用面计数与常量 flags 集、负证据。
#[test]
fn registry_contract_constants() {
    // flags 位：六位互异、数值升序（bit5/bit6 无证据不赋义）。
    let masks: Vec<u32> = FLAG_BITS.iter().map(|(m, _)| *m).collect();
    assert_eq!(masks, [0x1, 0x2, 0x4, 0x8, 0x10, 0x80]);
    for (m, desc) in FLAG_BITS {
        assert!(!desc.is_empty(), "位 {m:#x} 缺语义注记");
    }
    assert_eq!(reg::FLAG_SKIP_HKLM_FALLBACK, 0x1);
    assert_eq!(reg::FLAG_ROOT_BATTLE_NET, 0x2);
    assert_eq!(reg::FLAG_HKLM_FIRST, 0x4);
    assert_eq!(reg::FLAG_FLUSH_KEY, 0x8);
    assert_eq!(reg::FLAG_FULL_PATH_KEY, 0x10);
    assert_eq!(reg::FLAG_MULTI_SZ_TYPE, 0x80);
    assert_eq!(reg::HKEY_HKCU, 0x8000_0001);
    assert_eq!(reg::HKEY_HKLM, 0x8000_0002);

    // 根前缀：两串互异、同以 Software\ 起。
    assert_ne!(reg::ROOT_BATTLE_NET, reg::ROOT_BLIZZARD);
    assert!(reg::ROOT_BATTLE_NET.starts_with("Software\\"));
    assert!(reg::ROOT_BLIZZARD.starts_with("Software\\"));

    // 四助手与写参数。
    assert_eq!(reg::HELPER_DELETE_VALUE_VA, 0x1503_5b70);
    assert_eq!(reg::HELPER_DELETE_KEY_VA, 0x1503_5cd0);
    assert_eq!(reg::HELPER_READ_VA, 0x1503_5e20);
    assert_eq!(reg::HELPER_WRITE_VA, 0x1503_5fd0);
    assert_eq!(reg::READ_DEFAULT_ERROR, 0x3f3);
    assert_eq!(reg::WRITE_SAM_DESIRED, 0x20006);
    assert_eq!(reg::OPEN_SAM_DESIRED, 0x20019);
    assert_eq!(reg::KEY_PATH_BUF_CAP, 0x104);
    assert_eq!(reg::ERROR_CODE_NULL_ARGS, 0x57);

    // 八包装全表：序号、ret imm（=实参数×4）、flags 位次、助手归类。
    assert_eq!(
        WRAPPERS.iter().map(|w| w.ordinal).collect::<Vec<_>>(),
        [421, 422, 423, 424, 425, 426, 428, 584]
    );
    for w in WRAPPERS {
        assert_eq!(
            w.ret_imm,
            w.arg_count * 4,
            "序号 {} 的 ret imm 与实参数不符",
            w.ordinal
        );
        match w.ordinal {
            421 | 422 | 423 => {
                assert_eq!(w.helper, WrapperHelper::Read);
                assert_eq!(w.flags_arg, 3);
            }
            424 | 425 | 426 => {
                assert_eq!(w.helper, WrapperHelper::Write);
                assert_eq!(w.flags_arg, 3);
            }
            428 => {
                assert_eq!(w.helper, WrapperHelper::DeleteValue);
                assert_eq!(w.flags_arg, 3);
            }
            584 => {
                assert_eq!(w.helper, WrapperHelper::DeleteKey);
                assert_eq!(w.flags_arg, 2);
                assert_eq!(w.arg_count, 2);
            }
            _ => panic!("未知序号 {}", w.ordinal),
        }
    }
    let rets: Vec<u32> = WRAPPERS.iter().map(|w| w.ret_imm).collect();
    assert_eq!(rets, [0x18, 0x14, 0x10, 0x14, 0x10, 0x10, 0xc, 0x8]);
    let args: Vec<u32> = WRAPPERS.iter().map(|w| w.arg_count).collect();
    assert_eq!(args, [6, 5, 4, 5, 4, 4, 3, 2]);

    // 424 类型公式：flags 0→REG_BINARY、0x80→REG_MULTI_SZ；bit1 不改类型。
    assert_eq!(reg::wrapper_424_type(0), reg::REG_BINARY);
    assert_eq!(reg::wrapper_424_type(0x80), reg::REG_MULTI_SZ);
    assert_eq!(reg::wrapper_424_type(0x2), reg::REG_BINARY);
    assert_eq!(reg::REG_SZ, 1);
    assert_eq!(reg::REG_BINARY, 3);
    assert_eq!(reg::REG_DWORD, 4);
    assert_eq!(reg::REG_MULTI_SZ, 7);

    // case 表结构：十项、序号连续、全局地址与特例分布、全局组互不重叠。
    assert_eq!(CASES.len(), 10);
    for (i, c) in CASES.iter().enumerate() {
        assert_eq!(c.case_no as usize, i + 1);
    }
    assert_eq!(CASES[0].globals, &[0x1505_7708]);
    assert_eq!(CASES[1].kind, CaseKind::PowerOfTwoDword);
    assert_eq!(CASES[2].globals, &[0x1505_7704]);
    assert_eq!(CASES[5].kind, CaseKind::DoubleDword);
    assert_eq!(CASES[5].globals, &[0x1505_7724, 0x1505_7728]);
    assert_eq!(CASES[5].write_size_req, 8);
    assert_eq!(CASES[5].read_size_min, 8);
    assert_eq!(CASES[7].globals, &[] as &[u32]);
    assert_eq!(CASES[7].kind, CaseKind::Case8);
    assert_eq!(CASES[8].kind, CaseKind::Booleanized);
    assert_eq!(CASES[9].kind, CaseKind::Booleanized);
    let mut seen: Vec<u32> = CASES
        .iter()
        .flat_map(|c| c.globals.iter().copied())
        .collect();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), 10, "十 case 全局应互不重叠");

    // Game.dll 调用面：thunk、计数、常量 flags 集、钉死调用点、edx 未定两处。
    assert_eq!(
        GAME_THUNK_RVAS.iter().map(|(o, _)| *o).collect::<Vec<_>>(),
        [421, 422, 423, 424, 425, 426, 428, 584]
    );
    assert_eq!(
        GAME_CALL_COUNTS,
        [
            (421, 3),
            (422, 13),
            (423, 13),
            (424, 2),
            (425, 12),
            (426, 4),
            (428, 1),
            (584, 1)
        ]
    );
    assert_eq!(GAME_CONSTANT_FLAGS_SET, [0x0, 0x2, 0x80, 0x82]);
    for f in GAME_CONSTANT_FLAGS_SET {
        assert_eq!(
            f & (reg::FLAG_FLUSH_KEY | reg::FLAG_FULL_PATH_KEY),
            0,
            "常量 flags 集不得带 bit3/bit4"
        );
    }
    for (_rva, ordinal, flags, key, _name) in GAME_PINNED_CALLS {
        assert!(ordinal != 0 && !key.is_empty(), "钉死调用点字段不全");
        assert!(
            GAME_CONSTANT_FLAGS_SET.contains(&flags),
            "钉死 flags {flags:#x} 不在常量集"
        );
    }
    assert_eq!(reg::GAME_FLAGS_VIA_EDX_RVAS, [0x6f_fed0, 0x700_11d]);
    assert_eq!(reg::READ_ENTRY_VA, 0x1503_5860);
    assert_eq!(reg::WRITE_ENTRY_VA, 0x1503_59c0);
    assert_eq!(reg::READ_JUMP_TABLE_VA, 0x1503_5998);
    assert_eq!(reg::WRITE_JUMP_TABLE_VA, 0x1503_5b48);
    assert_eq!((reg::CASE_MIN, reg::CASE_MAX), (1, 10));
    assert_eq!(reg::READ_SHARED_TAIL_VA, 0x1503_597b);
    assert_eq!(reg::WRITE_FAIL_BLOCK_VA, 0x1503_5b3f);

    // 负证据：安装根串命中与 303/304 导入面。
    assert_eq!(
        NEG_INSTALLPATH_HITS,
        [("Game.dll", 0), ("Storm.dll", 0), ("War3.exe", 1)]
    );
    assert_eq!(
        reg::NEG_GAMEPATH_HITS,
        [("Game.dll", 0), ("Storm.dll", 0), ("War3.exe", 1)]
    );
    assert!(!reg::GAME_WAR3_IMPORT_303_304);
    assert_eq!(reg::WAR3_EXE_WRAPPER_IMPORTS, [421, 425]);
}
