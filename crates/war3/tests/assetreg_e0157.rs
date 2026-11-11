//! E-0157 F-ASSET-REG 渲染资产链静态契约产品化测试。
//!
//! 断言面（逐项指认见 docs/evidence/e0157.md「验收输入/预期」）：
//! - 摘要活档互证：`evidence/summaries/e0149-open-tails.txt`（插入五孪生→GetOrAdd
//!   配对五对、+0x3f4 六写站逐址逐 modrm、双孪生 diff 偏移）与常量表逐条对
//!   （仓库 git 管理档，不依赖 testdata）；
//! - Game.dll 字节门（语料 sha256 `e04d1716…`）：安装器全局写/六写站 disp32/AND 站/
//!   安装器序言/双孪生 46B 实测 diff/RTTI 串七条/CStatus vt 六槽 活档直读；
//! - 跨模块互证：`glue::cases::FN_SETSCREEN` == 三安装点之一（0x6f2e6520 切屏主体
//!   同体）；播放核锚与 E-0129 消费边一致。

mod common;

use std::path::Path;

use common::sha256;
use war3::assetreg;
use war3::glue::cases;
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

/// 仓库内摘要档（git 管理，不依赖 testdata；路径同 glue_cases_e0144 先例）。
fn summary(name: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../evidence/summaries/")
        .join(name);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("summary {name} unreadable: {e}"))
}

// ---------------------------------------------------------------------------
// ① e0149 摘要活档互证
// ---------------------------------------------------------------------------

/// 解析 §(1) 五行 `twin 0x6f330b90: Ordinal_590(name) -> FUN_6f32d3d0(hash,..)`。
fn load_insert_twins() -> Vec<(u32, u32)> {
    let text = summary("e0149-open-tails.txt");
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim_start();
        let Some(rest) = t.strip_prefix("twin 0x") else {
            continue;
        };
        let (va_tok, tail) = rest.split_once(':').expect("twin line colon");
        let va = u32::from_str_radix(va_tok, 16).expect("twin VA hex");
        // "-> FUN_6f32d3d0(hash,..)"
        let after = tail.split("->").nth(1).expect("arrow");
        let tok = after
            .split_whitespace()
            .find(|t| t.starts_with("FUN_"))
            .expect("FUN_ token");
        let digits: String = tok["FUN_".len()..]
            .chars()
            .take_while(|c| c.is_ascii_hexdigit())
            .collect();
        let core = u32::from_str_radix(&digits, 16).expect("core VA hex");
        out.push((va, core));
    }
    out
}

#[test]
fn insert_twins_match_summary() {
    let rows = load_insert_twins();
    assert_eq!(rows.len(), 5, "summary carries 5 insert twin rows");
    for (va, core) in &rows {
        assert!(
            assetreg::INSERT_TWINS
                .iter()
                .any(|(t, c)| t == va && c == core),
            "twin pair ({va:#x}, {core:#x}) missing from INSERT_TWINS"
        );
    }
    // 全集相等（双向）。
    let mut mine: Vec<(u32, u32)> = assetreg::INSERT_TWINS.to_vec();
    let mut theirs = rows.clone();
    mine.sort_unstable();
    theirs.sort_unstable();
    assert_eq!(mine, theirs, "INSERT_TWINS == summary pairs");
    // GetOrAdd 核集合与孪生配对一致（逐孪生目标 ∈ GET_OR_ADD_CORES）。
    for (_, core) in &assetreg::INSERT_TWINS {
        assert!(
            assetreg::GET_OR_ADD_CORES.contains(core),
            "core {core:#x} not in GET_OR_ADD_CORES"
        );
    }
    // 防混淆注记（E-0149 §①）：GetOrAdd 核 FUN_6f32d790 ≠ 装载链体 FUN_6f76d790。
    assert_ne!(assetreg::FN_LOADER_UBR_CHAIN, assetreg::GET_OR_ADD_CORES[4]);
    // 核助手配对（E-0151 §③ 首尾核）。
    for (core, grow) in &assetreg::CORE_GROW_HELPERS {
        assert!(assetreg::GET_OR_ADD_CORES.contains(core));
        assert_ne!(*grow, 0);
    }
    for (core, find) in &assetreg::CORE_FIND_HELPERS {
        assert!(assetreg::GET_OR_ADD_CORES.contains(core));
        assert_ne!(*find, 0);
    }
}

/// 解析 §(4) 六行 `[+0x3f4] FIELD-write (89 /r, r/m32<-r32 at +disp) 0x6f2b4c6f bytes 89 87`。
fn load_field_write_sites() -> Vec<(u32, u8)> {
    let text = summary("e0149-open-tails.txt");
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim_start();
        if !t.starts_with("[+0x3f4] FIELD-write") {
            continue;
        }
        let va_tok = t
            .split_whitespace()
            .find(|tok| tok.starts_with("0x6f"))
            .expect("site VA token");
        let va = u32::from_str_radix(va_tok.strip_prefix("0x").unwrap(), 16).expect("site VA");
        let modrm = t
            .rsplit_once("bytes 89 ")
            .map(|(_, m)| m.trim())
            .and_then(|m| u8::from_str_radix(m, 16).ok())
            .expect("modrm byte");
        out.push((va, modrm));
    }
    out
}

#[test]
fn request_field_write_sites_match_summary() {
    let rows = load_field_write_sites();
    assert_eq!(rows.len(), 6, "summary carries 6 field-write sites");
    let mut mine = assetreg::REQUEST_FIELD_WRITE_SITES.to_vec();
    let mut theirs = rows.clone();
    mine.sort_unstable();
    theirs.sort_unstable();
    assert_eq!(mine, theirs, "REQUEST_FIELD_WRITE_SITES == summary sites");
    // 首写站 = 安装器体内（E-0151 §①：唯一 glue 写）。
    assert!(assetreg::REQUEST_FIELD_WRITE_SITES
        .iter()
        .any(|(va, _)| *va == 0x6f2b_4c6f));
}

/// 解析 §(5) `twin A 0x6f285370 / twin B 0x6f285400 diff byte offsets: ['0x15', '0x1e', '0x1f']`。
#[test]
fn undefined_twins_match_summary() {
    let text = summary("e0149-open-tails.txt");
    let line = text
        .lines()
        .find(|l| l.contains("diff byte offsets"))
        .expect("twin diff line");
    let a = line
        .split("twin A 0x")
        .nth(1)
        .and_then(|r| r.split_whitespace().next())
        .expect("twin A VA");
    let b = line
        .split("twin B 0x")
        .nth(1)
        .and_then(|r| r.split_whitespace().next())
        .expect("twin B VA");
    assert_eq!(
        assetreg::UNDEFINED_TWINS,
        [
            u32::from_str_radix(a, 16).unwrap(),
            u32::from_str_radix(b, 16).unwrap()
        ],
        "UNDEFINED_TWINS == summary twin A/B"
    );
    // diff 偏移三处（摘要列表 ['0x15', '0x1e', '0x1f']）。
    let offs: Vec<usize> = line
        .split('[')
        .nth(1)
        .and_then(|r| r.split(']').next())
        .expect("offset list")
        .split(',')
        .map(|t| {
            usize::from_str_radix(t.trim().trim_matches('\'').trim_start_matches("0x"), 16)
                .expect("off hex")
        })
        .collect();
    assert_eq!(assetreg::TWIN_DIFF_OFFSETS.to_vec(), offs);
}

// ---------------------------------------------------------------------------
// ② Game.dll 字节门（指令字节锚 + RTTI 面）
// ---------------------------------------------------------------------------

fn read_bytes<'a>(image: &PeImage<'a>, va: u32, len: usize) -> &'a [u8] {
    let rva = image
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#x} 不在映射"));
    image
        .read(rva, len)
        .unwrap_or_else(|| panic!("VA {va:#x} 读不出 {len}B"))
}

#[test]
fn game_dll_instruction_anchors() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    // 安装器全局写：MOV [0x6fbe5d88],ESI @ 0x6f3392ce（E-0147 §① 汇编；字节锚）。
    assert_eq!(
        read_bytes(&image, assetreg::REGISTRY_HOST_WRITE_REF, 6),
        [0x89, 0x35, 0x88, 0x5d, 0xbe, 0x6f],
        "MOV [DAT_6fbe5d88],ESI 编码"
    );

    // 六写站：89 <modrm> f4 03 00 00（disp32=+0x3f4）。
    for (va, modrm) in &assetreg::REQUEST_FIELD_WRITE_SITES {
        let bytes = read_bytes(&image, *va, 6);
        assert_eq!(bytes[0], 0x89, "{va:#x} opcode 89 /r");
        assert_eq!(bytes[1], *modrm, "{va:#x} modrm");
        assert_eq!(
            &bytes[2..6],
            &assetreg::REQUEST_FIELD_DISP32,
            "{va:#x} disp32 +0x3f4"
        );
    }

    // 池选择 AND 站：AND ECX,0x400000 @ 0x6f185f46（E-0147 §② 站点 0x6f185f52
    // 的精化——其后 CALL e8 同指令组；实测上下文 8b 8d … 81 e1 00 00 40 00）。
    let and_ctx = read_bytes(&image, assetreg::POOL_CONDITIONAL_AND_VA - 6, 12);
    assert_eq!(
        &and_ctx[6..12],
        &[0x81, 0xe1, 0x00, 0x00, 0x40, 0x00],
        "AND ECX,0x400000 实址编码"
    );
    assert_eq!(and_ctx[0], 0x8b, "前驱 MOV ECX,[ebp-…] 同指令组");
    assert_eq!(
        read_bytes(&image, assetreg::PRIMARY_CONDITIONAL_SITE, 1),
        [0xe8],
        "站点 0x6f185f52 = CALL e8"
    );

    // 安装器序言（标准帧 + 取 param_1）。
    assert_eq!(
        read_bytes(&image, assetreg::FN_REQUEST_INSTALLER, 6),
        [0x55, 0x8b, 0xec, 0x8b, 0x45, 0x08]
    );

    // 双孪生 46B：diff 恰 TWIN_DIFF_OFFSETS 三字节；首指令 cmp [ecx+0x10],0。
    let a = read_bytes(&image, assetreg::UNDEFINED_TWINS[0], 46);
    let b = read_bytes(&image, assetreg::UNDEFINED_TWINS[1], 46);
    let diff: Vec<usize> = (0..46).filter(|&i| a[i] != b[i]).collect();
    assert_eq!(diff, assetreg::TWIN_DIFF_OFFSETS.to_vec(), "孪生 diff 实测");
    assert_eq!(&a[0..4], &[0x83, 0x79, 0x10, 0x00], "cmp [ecx+0x10],0");

    // bit22 构造期置位（E-0156 ⑤）：OR [ecx+0x28],0x400000 全库唯一命中
    // 0x6f180b33（CDataMgr 构造器体内 in_ECX[10] 初始化段）。
    assert_eq!(
        read_bytes(&image, 0x6f18_0b33, 7),
        [0x81, 0x49, 0x28, 0x00, 0x00, 0x40, 0x00],
        "OR [ecx+0x28],0x400000 编码"
    );
}

#[test]
fn game_dll_rtti_anchors() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    // RTTI 串七条（CStatus 族五 + 双模板两；实测含 `?$` 模板语法全符）。
    let expects: [(u32, &str); 7] = [
        (assetreg::CSTATUS_RTTI_STR_VA, ".?AVCStatus@@"),
        (
            assetreg::STATUSENTRY_RTTI_STR_VA,
            ".?AUSTATUSENTRY@CStatus@@",
        ),
        (assetreg::CSTATUSBAR_RTTI_STR_VA, ".?AVCStatusBar@@"),
        (
            assetreg::MDLHANDLER_TEMPLATE_STR_VAS[0],
            assetreg::MDLHANDLER_TEMPLATE_STRINGS[0],
        ),
        (
            assetreg::MDLHANDLER_TEMPLATE_STR_VAS[1],
            assetreg::MDLHANDLER_TEMPLATE_STRINGS[1],
        ),
        (assetreg::CSKINCUSTOM_RTTI_STR_VA, ".?AVCSkinCustom@@"),
        (assetreg::CTOKENIZER_RTTI_STR_VA, ".?AVCTokenizer@@"),
    ];
    for (va, want) in &expects {
        let rva = image
            .va_to_rva(*va)
            .unwrap_or_else(|| panic!("RTTI 串 {va:#x} 不在映射"));
        let got = image.cstr(rva, want.len() + 1).expect("RTTI 串读不出");
        assert_eq!(got, *want, "RTTI 串 @ {va:#x}");
    }

    // CStatus 名字串 = TD+8 内联（MSVC TypeDescriptor 布局：{vftable, spare, name[]}——
    // 名字内联存储非指针；CSTATUS_RTTI_STR_VA == TD+8 布局自洽）。
    assert_eq!(assetreg::CSTATUS_RTTI_STR_VA, assetreg::CSTATUS_TD_VA + 8);

    // CStatus vtable 六槽活档直读。
    for (i, want) in assetreg::CSTATUS_VTABLE_SLOTS.iter().enumerate() {
        let got = image
            .read_u32(
                image
                    .va_to_rva(assetreg::CSTATUS_VTABLE_VA + (i as u32) * 4)
                    .unwrap_or_else(|| panic!("vt slot {i} 不在映射")),
            )
            .unwrap_or_else(|| panic!("vt slot {i} 读不出"));
        assert_eq!(got, *want, "CStatus vt[{i}]");
    }
}

// ---------------------------------------------------------------------------
// ③ 跨模块互证 + 常量面
// ---------------------------------------------------------------------------

#[test]
fn cross_module_anchors() {
    // 三安装点之一 = 切屏主体 FUN_6f2e6520 == glue::cases::FN_SETSCREEN
    // （E-0147 §①/E-0063 同体；版本化名 "%s_V%d" 的消费现场）。
    assert!(assetreg::REGISTRY_INSTALL_SITES.contains(&cases::FN_SETSCREEN));
    assert_eq!(cases::FN_SETSCREEN, 0x6f2e_6520);

    // 播放核锚：E-0129 消费边（FUN_6f32da10）与就地插入唯一 caller 一致。
    assert_eq!(assetreg::FN_PLAY_CORE, 0x6f32_da10);
    assert_eq!(assetreg::FN_INPLACE_INSERT, 0x6f33_5520);

    // 负缓存判据链：节点值字段（E-0156 ① 终定案=值串，值 0=负条目）=
    // 解析器有效性判据同偏移；写方体在表。
    assert_eq!(assetreg::NODE_VALUE_FIELD, 0x1c);
    assert_eq!(assetreg::FN_NODE_VALUE_WRITER, 0x6f32_2220);
    // 桶项步长与 GetOrAdd 核虚调实参 (hash&mask)*0xc 一致。
    assert_eq!(assetreg::BUCKET_STRIDE, 0xc);

    // E-0156 收口三件：[Skins] 内容生产者/插入三层 wrapper 带/队列三站消费者。
    assert_eq!(assetreg::FN_SKINS_SECTION_FILL, 0x6f32_a2b0);
    assert_eq!(assetreg::INSERT_WRAPPER_BAND.len(), 5);
    assert!(
        assetreg::INSERT_WRAPPER_BAND
            .windows(2)
            .all(|w| w[0] < w[1]),
        "INSERT_WRAPPER_BAND 递增"
    );
    // wrapper 带与孪生带互斥（-0x60 步进；E-0156 ③ 三层结构）。
    for (twin, wrapper) in assetreg::INSERT_TWINS
        .iter()
        .zip(assetreg::INSERT_WRAPPER_BAND.iter())
    {
        assert_eq!(
            twin.0 - wrapper,
            0x60,
            "wrapper {wrapper:#x} ↔ twin {:#x}",
            twin.0
        );
    }
    assert_eq!(
        assetreg::QUEUE_CONSUMERS,
        [0x6f2c_91f0, 0x6f2c_df10, 0x6f2c_df80]
    );

    // CDataMgr 构造器（E-0156 ⑤：UBER 支构造调用，bit22 构造期置位）。
    assert_eq!(assetreg::FN_CDATAMGR_CTOR, 0x6f18_0800);
    assert_ne!(assetreg::FN_CDATAMGR_CTOR, assetreg::MINI_POOL_CTOR);

    // 池容量/谓词位。
    assert_eq!(assetreg::POOL_SELECT_BIT, 0x4000_00);
    assert_eq!(assetreg::POOL_SELECT_FIELD, 0x28);
    assert_eq!(assetreg::MINI_POOL_CAPACITY, 256);
    assert_eq!(assetreg::UBER_POOL_CAPACITY, 128);
    assert_eq!(assetreg::MINI_POOL_CTOR_REFS.len(), 3);

    // 请求对象字段族 + 队列窥视门。
    assert_eq!(assetreg::GLUE_REQUEST_FIELD, 0x3f4);
    assert_eq!(assetreg::REQUEST_MODE_FIELD, 0x48);
    assert_eq!(assetreg::REQUEST_PATH_FIELD, 0x10e);
    assert_eq!(assetreg::QUEUE_FIELD, 0x1f4);
    assert_eq!(assetreg::FN_QUEUE_PEEK, 0x6f29_1d50);

    // intern/释放对源行号（stpl.h）。
    assert_eq!(assetreg::STPL_RELEASE_LINE, 0xad7);
    assert_eq!(assetreg::STPL_INTERN_LINE, 0xad8);
    assert_eq!(assetreg::ORDINAL_INTERN, 507);
    assert_eq!(assetreg::ORDINAL_RELEASE, 403);

    // mode 消费门与 E-0123 Campaign case8 难度分支 {1,3,4} 同族锚。
    assert_eq!(assetreg::FN_MODE1_CONSUMER, 0x6f2a_fa40);
    assert_eq!(
        assetreg::MODE3_HELPERS,
        [0x6f2a_2010, 0x6f2a_1ec0, 0x6f2a_2130]
    );
    assert_eq!(assetreg::FN_MODE4_CONSUMER, 0x6f2e_c4e0);

    // ArthasCape 特判格式串在表（E-0147 §⑤）。
    assert!(assetreg::ARTHAS_CAPE_FORMAT.ends_with("ArthasCape%s.mrf"));

    // 六查询变体族单调递增（6f332b00..6f332d80）。
    let qv = assetreg::QUERY_VARIANTS;
    assert!(qv.windows(2).all(|w| w[0] < w[1]), "QUERY_VARIANTS 递增");
}
