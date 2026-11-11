//! E-0103 证据检查：FDF 属性值读法族表 × E-0083/E-0085 摘要逐条对合 × 语料 shape 断言。
//!
//! 期望值全部取自已登记证据，转录错位或语料缺失即红、不跳过：
//! - `evidence/summaries/e0083-attr-handlers.txt`（E-0083：106 fnA 逐体形状分类 +
//!   170 条联表 + valB 观察矩阵：multi 73/set+call 29/token-switch 3/thin 1，
//!   valB=0 {101,38,11,1} / valB=1 {15,1,3}）
//! - `evidence/summaries/e0085-value-semantics.txt`（E-0085：处理器→被调联表
//!   106 行全量——读取原语集/文法锚被调/setter 存储元数；颜色·锚点·SetPoint·
//!   纹理条目·四块体文法）
//! - `evidence/summaries/e0100-value-tail.txt`（E-0100：RD_RAW 仅 0x100、枚举
//!   七表键型与内容、token 名表 235 槽）
//! - `docs/evidence/e0097.md` + 在码 `fdf::value`（SetPoint 五值裁决、语料锚：
//!   SetPoint 1031 处全过 / Texture 模板 16 处 ∈ c990 / String 模板 37 处 ∈ b770 /
//!   颜色 20 处全过 / Layer 名 4 处 ∈ c640 名域 / AlphaMode 语料形=带引号串）
//!
//! 对合方法：本测试内嵌 E-0083 形状表与 E-0085 被调集位编解码两张转录表，用
//! 文档化派生规则机械复算读法族，逐条与产品表 [`war3::framedef::
//! ATTR_HANDLER_READ_FAMILIES`] 对合；语料面用 `fdf` AST + `fdf::value` 文法层
//! 断言每处属性出现值的形态与其读法族一致。

mod common;

use common::sha256;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use war3::fdf::dfa::Dfa;
use war3::fdf::value::{
    block_case, classify, just_h, just_v, layer_int, layer_named, parse_color, parse_setpoint,
    Grammar, ValKind, ValueFaces, BLOCK_FONT_CASES, BLOCK_SPRITE_CASES, BLOCK_TEX_CASES,
};
use war3::fdf::{self, Block, Document, ElementKind, Entry, Stmt, Value};
use war3::framedef::{
    attr_name_read_family, attr_read_family, AttrReadFamily, ATTR_ENTRIES,
    ATTR_HANDLER_READ_FAMILIES, ATTR_TOKEN_NAMES,
};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const WAR3_MPQ: &str = "war3.mpq";

/// 语料外的 3 个模板档（IncludeFile 图指认，E-0010 §模板闭包；uidref_e0042 同单）。
const TEMPLATE_DOCS: [&str; 3] = [
    "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
    "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
    "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
];

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn load_game_pe() -> PeImage<'static> {
    let data: &'static [u8] = Box::leak(
        std::fs::read(Path::new(GAME_DLL))
            .unwrap_or_else(|e| panic!("读不到 {GAME_DLL}: {e}"))
            .into_boxed_slice(),
    );
    assert_eq!(hex(&sha256(data)), GAME_DLL_SHA256, "Game.dll sha256 基线");
    PeImage::parse(data).expect("Game.dll PE 解析失败")
}

/// 66 档语料（FrameDef.toc 63 + 模板 3；E-0042/E-0097 口径）。
fn corpus() -> Vec<(String, Document)> {
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&Path::new(INSTALL).join(WAR3_MPQ)).expect("war3.mpq 打开失败");
    let toc = arch
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("FrameDef.toc 抽取失败");
    let names: Vec<String> = std::str::from_utf8(&toc)
        .expect("toc 应为 ASCII")
        .split_whitespace()
        .map(str::to_string)
        .collect();
    assert_eq!(names.len(), 63, "FrameDef.toc 名单数");

    let mut all = names;
    all.extend(TEMPLATE_DOCS.iter().map(|s| s.to_string()));

    let mut out = Vec::new();
    for name in &all {
        let data = arch
            .read_file(&crypt, name.as_bytes())
            .unwrap_or_else(|e| panic!("{name} 抽取失败: {e}"));
        let text = std::str::from_utf8(&data).unwrap_or_else(|e| panic!("{name} 非 UTF-8: {e}"));
        let doc = fdf::parse(text).unwrap_or_else(|e| panic!("{name} 解析失败: {e:?}"));
        out.push((name.clone(), doc));
    }
    out
}

// ---------------------------------------------------------------------------
// 一、join 一致性与直方图（产品表内部 + 与 ATTR_ENTRIES/ATTR_TOKEN_NAMES 对合）。
// ---------------------------------------------------------------------------

/// 条目级族直方图期望（170 条；本刀自 E-0083 表三逐行 join 人工计得，测试同法
/// 独立重算对断）。
const ENTRY_HISTOGRAM: [(AttrReadFamily, usize); 17] = [
    (AttrReadFamily::Flag, 20),
    (AttrReadFamily::Raw, 9),
    (AttrReadFamily::Float, 30),
    (AttrReadFamily::Floats2, 9),
    (AttrReadFamily::Floats4, 4),
    (AttrReadFamily::Color, 12),
    (AttrReadFamily::Str, 52),
    (AttrReadFamily::Font, 2),
    (AttrReadFamily::EnumByName, 3),
    (AttrReadFamily::EnumByToken, 4),
    (AttrReadFamily::TexEntry, 9),
    (AttrReadFamily::SetPoint, 2),
    (AttrReadFamily::Block, 7),
    (AttrReadFamily::Inherit, 2),
    (AttrReadFamily::ListItem, 1),
    (AttrReadFamily::MenuItem, 1),
    (AttrReadFamily::Compound, 3),
];

/// 处理器级族直方图期望（106）。
const HANDLER_HISTOGRAM: [(AttrReadFamily, usize); 17] = [
    (AttrReadFamily::Flag, 8),
    (AttrReadFamily::Raw, 9),
    (AttrReadFamily::Float, 18),
    (AttrReadFamily::Floats2, 7),
    (AttrReadFamily::Floats4, 4),
    (AttrReadFamily::Color, 6),
    (AttrReadFamily::Str, 28),
    (AttrReadFamily::Font, 2),
    (AttrReadFamily::EnumByName, 3),
    (AttrReadFamily::EnumByToken, 4),
    (AttrReadFamily::TexEntry, 5),
    (AttrReadFamily::SetPoint, 2),
    (AttrReadFamily::Block, 4),
    (AttrReadFamily::Inherit, 1),
    (AttrReadFamily::ListItem, 1),
    (AttrReadFamily::MenuItem, 1),
    (AttrReadFamily::Compound, 3),
];

fn tally(families: impl Iterator<Item = AttrReadFamily>) -> BTreeMap<AttrReadFamily, usize> {
    let mut m = BTreeMap::new();
    for f in families {
        *m.entry(f).or_insert(0) += 1;
    }
    m
}

fn assert_histogram(t: &BTreeMap<AttrReadFamily, usize>, expect: &[(AttrReadFamily, usize)]) {
    let expect_map: BTreeMap<AttrReadFamily, usize> = expect.iter().copied().collect();
    assert_eq!(t, &expect_map, "族直方图不符");
    assert_eq!(
        t.values().sum::<usize>(),
        expect.iter().map(|(_, n)| n).sum(),
        "直方图总数"
    );
}

#[test]
fn family_table_join_and_histograms() {
    // 表本身：106 行、fnA 严格升序唯一（二分查询前提）。
    assert_eq!(ATTR_HANDLER_READ_FAMILIES.len(), 106, "处理器行数");
    for w in ATTR_HANDLER_READ_FAMILIES.windows(2) {
        assert!(w[0].0 < w[1].0, "fnA 需严格升序: {:?}", w);
    }

    // join 覆盖：ATTR_ENTRIES 170 条的处理器集合 == 本表集合（E-0083 事实①
    // 「170 条 ↔ 106 唯一处理器」两侧复算）。
    let entry_handlers: BTreeSet<u32> = ATTR_ENTRIES.iter().map(|e| e.handler_va).collect();
    let table_handlers: BTreeSet<u32> = ATTR_HANDLER_READ_FAMILIES
        .iter()
        .map(|&(va, _)| va)
        .collect();
    assert_eq!(entry_handlers.len(), 106, "ATTR_ENTRIES 唯一处理器数");
    assert_eq!(
        entry_handlers, table_handlers,
        "处理器集合须与 E-0083 全量一致"
    );

    // 170 条逐条 join：每属性必有唯一读法。
    for e in &ATTR_ENTRIES {
        assert!(
            attr_read_family(e.handler_va).is_some(),
            "条目 token {:#x} 处理器 {:#x} 无读法族",
            e.token,
            e.handler_va
        );
    }

    // 154 得名属性逐名可解，且同名跨型注册的族一致（冲突=证据面不允许）。
    assert_eq!(ATTR_TOKEN_NAMES.len(), 154, "去重属性名数");
    for (token, name) in ATTR_TOKEN_NAMES {
        let entries: Vec<_> = ATTR_ENTRIES.iter().filter(|e| e.token == *token).collect();
        assert!(!entries.is_empty(), "名 {name} 无注册条目");
        let fams: BTreeSet<_> = entries
            .iter()
            .map(|e| attr_read_family(e.handler_va).unwrap())
            .collect();
        assert_eq!(fams.len(), 1, "名 {name} 跨型族冲突: {fams:?}");
        assert_eq!(
            attr_name_read_family(name),
            Some(*fams.iter().next().unwrap()),
            "名 {name} 查询与逐条 join 不符"
        );
    }

    // 直方图：处理器级与条目级（E-0083 表三 join 重算对断）。
    let handler_hist = tally(ATTR_HANDLER_READ_FAMILIES.iter().map(|&(_, f)| f));
    assert_histogram(&handler_hist, &HANDLER_HISTOGRAM);
    let entry_hist = tally(
        ATTR_ENTRIES
            .iter()
            .map(|e| attr_read_family(e.handler_va).unwrap()),
    );
    assert_histogram(&entry_hist, &ENTRY_HISTOGRAM);
}

// ---------------------------------------------------------------------------
// 二、E-0083 §二形状表逐条转录对合（fnA 直方图 + valB 观察矩阵）。
// ---------------------------------------------------------------------------

/// E-0083 §二 106 行形状列转录（multi/set+call/token-switch-set/thin）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    Multi,
    SetCall,
    TokenSwitch,
    Thin,
}

use Shape::{Multi, SetCall, Thin, TokenSwitch};

const E0083_SHAPES: [(u32, Shape); 106] = [
    (0x6f07_3b30, Multi),
    (0x6f07_3b60, SetCall),
    (0x6f07_3bc0, SetCall),
    (0x6f07_3c20, SetCall),
    (0x6f07_3ee0, TokenSwitch),
    (0x6f07_4010, Multi),
    (0x6f07_40b0, Multi),
    (0x6f07_4130, TokenSwitch),
    (0x6f07_4280, Multi),
    (0x6f07_4540, Multi),
    (0x6f07_4570, Multi),
    (0x6f07_4590, Multi),
    (0x6f07_46b0, SetCall),
    (0x6f07_4ad0, Multi),
    (0x6f07_4c20, SetCall),
    (0x6f07_4c80, Multi),
    (0x6f07_4d00, Multi),
    (0x6f07_4d90, Multi),
    (0x6f07_4e10, Multi),
    (0x6f07_4e30, Multi),
    (0x6f07_4f80, Multi),
    (0x6f07_4fb0, Multi),
    (0x6f07_5030, Multi),
    (0x6f08_0a80, Multi),
    (0x6f08_0ac0, Multi),
    (0x6f08_0b50, Multi),
    (0x6f08_0bb0, SetCall),
    (0x6f08_0c30, SetCall),
    (0x6f08_0f90, Multi),
    (0x6f08_0fe0, SetCall),
    (0x6f08_1040, SetCall),
    (0x6f08_1380, Multi),
    (0x6f08_13e0, Multi),
    (0x6f08_1a60, Multi),
    (0x6f08_1c30, SetCall),
    (0x6f08_1c90, SetCall),
    (0x6f08_1d30, Multi),
    (0x6f08_1de0, Multi),
    (0x6f08_1e90, Multi),
    (0x6f08_1f50, Multi),
    (0x6f08_3540, Multi),
    (0x6f08_35f0, Multi),
    (0x6f08_3650, SetCall),
    (0x6f08_36a0, Multi),
    (0x6f08_3700, TokenSwitch),
    (0x6f08_37d0, Multi),
    (0x6f08_41a0, Multi),
    (0x6f08_41f0, Multi),
    (0x6f08_47b0, Thin),
    (0x6f08_47f0, Multi),
    (0x6f08_4f50, SetCall),
    (0x6f08_4fb0, Multi),
    (0x6f08_51e0, Multi),
    (0x6f08_5270, Multi),
    (0x6f08_52b0, Multi),
    (0x6f08_52f0, Multi),
    (0x6f08_5330, Multi),
    (0x6f08_5890, SetCall),
    (0x6f08_5930, Multi),
    (0x6f08_5a30, Multi),
    (0x6f08_5e80, Multi),
    (0x6f08_64c0, Multi),
    (0x6f08_7a20, Multi),
    (0x6f08_80f0, Multi),
    (0x6f08_9810, Multi),
    (0x6f08_9870, Multi),
    (0x6f08_99a0, Multi),
    (0x6f08_9a00, Multi),
    (0x6f08_9a40, SetCall),
    (0x6f08_a250, Multi),
    (0x6f08_a290, Multi),
    (0x6f08_a300, Multi),
    (0x6f08_aa40, Multi),
    (0x6f08_aae0, Multi),
    (0x6f08_ab40, Multi),
    (0x6f08_ab90, Multi),
    (0x6f08_ac50, Multi),
    (0x6f08_acb0, Multi),
    (0x6f08_ad10, Multi),
    (0x6f08_b0c0, Multi),
    (0x6f08_b690, Multi),
    (0x6f08_bcf0, Multi),
    (0x6f08_bd80, Multi),
    (0x6f08_be70, Multi),
    (0x6f08_c690, Multi),
    (0x6f08_c6f0, Multi),
    (0x6f08_cca0, Multi),
    (0x6f08_cd30, Multi),
    (0x6f08_d0c0, Multi),
    (0x6f08_d170, Multi),
    (0x6f08_d1d0, Multi),
    (0x6f08_d510, Multi),
    (0x6f08_d6d0, SetCall),
    (0x6f08_d720, SetCall),
    (0x6f08_dab0, SetCall),
    (0x6f08_db40, SetCall),
    (0x6f08_dbb0, SetCall),
    (0x6f08_dea0, SetCall),
    (0x6f08_dee0, SetCall),
    (0x6f08_e050, SetCall),
    (0x6f08_e260, SetCall),
    (0x6f08_e2f0, SetCall),
    (0x6f08_e360, SetCall),
    (0x6f08_e400, SetCall),
    (0x6f08_e510, SetCall),
    (0x6f08_e580, SetCall),
];

#[test]
fn e0083_shape_matrix_reconciles() {
    // 转录表自检：106 行、fnA 集合与处理器集合一致。
    assert_eq!(E0083_SHAPES.len(), 106, "E-0083 形状行数");
    let shape_set: BTreeSet<u32> = E0083_SHAPES.iter().map(|&(va, _)| va).collect();
    assert_eq!(
        shape_set,
        ATTR_HANDLER_READ_FAMILIES
            .iter()
            .map(|&(va, _)| va)
            .collect(),
        "形状表处理器集合须与读法族表一致"
    );

    // E-0083 §一：形状分布 multi 73、set+call 29、token-switch-set 3、thin 1。
    let mut multi = 0;
    let mut set_call = 0;
    let mut token_switch = 0;
    let mut thin = 0;
    for &(_, s) in &E0083_SHAPES {
        match s {
            Multi => multi += 1,
            SetCall => set_call += 1,
            TokenSwitch => token_switch += 1,
            Thin => thin += 1,
        }
    }
    assert_eq!((multi, set_call, token_switch, thin), (73, 29, 3, 1));

    // E-0083 §四 valB 观察矩阵（valB 取自产品 ATTR_ENTRIES，形状取本表）：
    // valB=0 → {multi 101, set+call 38, token-switch 11, thin 1}；
    // valB=1 → {multi 15, set+call 1, token-switch 3}。
    let shape_of = |va: u32| -> Shape {
        E0083_SHAPES
            .iter()
            .find(|&&(va2, _)| va2 == va)
            .map(|&(_, s)| s)
            .unwrap()
    };
    let mut m0 = (0, 0, 0, 0);
    let mut m1 = (0, 0, 0, 0);
    for e in &ATTR_ENTRIES {
        let bump = |t: &mut (usize, usize, usize, usize), s: Shape| match s {
            Multi => t.0 += 1,
            SetCall => t.1 += 1,
            TokenSwitch => t.2 += 1,
            Thin => t.3 += 1,
        };
        if e.val_b == 0 {
            bump(&mut m0, shape_of(e.handler_va));
        } else {
            assert_eq!(e.val_b, 1, "valB 域 {:#x}", e.val_b);
            bump(&mut m1, shape_of(e.handler_va));
        }
    }
    assert_eq!(m0, (101, 38, 11, 1), "valB=0 矩阵（E-0083 §四）");
    assert_eq!(m1, (15, 1, 3, 0), "valB=1 矩阵（E-0083 §四）");
}

// ---------------------------------------------------------------------------
// 三、E-0085 §五被调集位编解码 → 派生规则机械复算，与产品表逐条对合。
// ---------------------------------------------------------------------------

/// E-0085 §五联表家族相关被调位（每处理器一行；存储元数位另源 E-0083 §二存×N）。
const F_EXPECT: u32 = 1 << 0; // f860/f890 ExpectToken
const F_RDF: u32 = 1 << 1; // f8b0 ReadFloat
const F_RDS: u32 = 1 << 2; // f9c0 ReadString
const F_RDR: u32 = 1 << 3; // f950 ReadRaw（→f910 仅 0x100，E-0100 ①）
const F_NEXT: u32 = 1 << 4; // fcf0 语句值读取原语（探测/直读 token）
const F_COLRD: u32 = 1 << 5; // 0x6f087fa0 颜色四值读取
const F_ANCHOR: u32 = 1 << 6; // 0x6f0729c0 锚点槽扫
const F_ENTT: u32 = 1 << 7; // token 键枚举表（0x6f0812d0/0x6f081900/0x6f0819d0/0x6f088c60）
const F_ENTN: u32 = 1 << 8; // 名键枚举表（0x6f08a1e0/0x6f08a6e0/0x6f08a7a0，Ordinal_508）
const F_ITEM: u32 = 1 << 9; // 0x6f07e000(e000)/0x6f07e240(e240) 纹理条目
const F_BLK: u32 = 1 << 10; // 四块体之一（b2c0/b770/c990/c640）
const F_INH: u32 = 1 << 11; // 0x6f07c2b0 INHERIT_APPLY
const F_MENU: u32 = 1 << 12; // 0x6f08ba30 MENUHASH
const F_ST2: u32 = 1 << 13; // 二值存储（SET2/MASK_SET2；E-0083 存×2）
const F_ST4: u32 = 1 << 14; // 四值存储（SET4/MASK_SET4；E-0083 存×4）

/// E-0085 §五 106 行被调集转录（家族相关位）。
const E0085_CALLEES: [(u32, u32); 106] = [
    (0x6f07_3b30, F_BLK),                     // [SET1, BLOCK_TEX b2c0]
    (0x6f07_3b60, F_EXPECT),                  // [EXPECT]
    (0x6f07_3bc0, F_EXPECT | F_RDR),          // [EXPECT, RD_RAW]
    (0x6f07_3c20, F_EXPECT | F_RDF | F_NEXT), // [EVENTREG, EXPECT, RD_FLOAT, NEXT, ERR_DUP]
    (0x6f07_3ee0, F_EXPECT),                  // [EXPECT]
    (0x6f07_4010, F_EXPECT | F_RDF),          // [MASK_SET1×2, EXPECT, RD_FLOAT]
    (0x6f07_40b0, F_EXPECT | F_RDR),          // [MASK_SET1, EXPECT, RD_RAW]
    (0x6f07_4130, F_EXPECT | F_RDS),          // [NAMEVAL×2, STRSET×3, EXPECT, RD_STRING]
    (0x6f07_4280, F_EXPECT | F_RDF | F_RDR | F_RDS | F_NEXT), // FogList 复合
    (0x6f07_4540, F_BLK),                     // [ARRPUSH, BLOCK_FONT b770]
    (0x6f07_4570, F_INH),                     // [INHERIT_APPLY]
    (0x6f07_4590, F_EXPECT | F_RDF | F_RDS),  // [NAMEVAL, STRSET_FLAG, EXPECT, RD_FLOAT, RD_STRING]
    (0x6f07_46b0, F_EXPECT | F_RDF | F_RDR | F_NEXT), // [ARRLIGHT, EXPECT, RD_FLOAT, RD_RAW, NEXT]
    (0x6f07_4ad0, F_EXPECT | F_RDF | F_RDS | F_NEXT | F_ANCHOR), // SetPoint
    (0x6f07_4c20, F_EXPECT),                  // [EXPECT]
    (0x6f07_4c80, F_EXPECT | F_RDF),          // [SET1×2, EXPECT, RD_FLOAT]
    (0x6f07_4d00, F_EXPECT | F_RDF | F_ST4),  // [SET4, EXPECT, RD_FLOAT]
    (0x6f07_4d90, F_EXPECT | F_RDR),          // [SET1, EXPECT, RD_RAW]
    (0x6f07_4e10, F_BLK),                     // [BLOCK_LAYER c640]
    (0x6f07_4e30, F_EXPECT | F_RDF | F_RDS | F_NEXT | F_ANCHOR), // SetPoint
    (0x6f07_4f80, F_BLK),                     // [ARRPUSH, BLOCK_SPRITE c990]
    (0x6f07_4fb0, F_EXPECT | F_RDS),          // [SET1, INHERIT_RESOLVE, EXPECT, RD_STRING]
    (0x6f07_5030, F_ITEM),                    // [TEXHASH, ITEM_TEX_AM]
    (0x6f08_0a80, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, STRSET_CLEAR]
    (0x6f08_0ac0, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, STRSET_CLEAR×4]
    (0x6f08_0b50, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, STRSET_CLEAR×2]
    (0x6f08_0bb0, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING]
    (0x6f08_0c30, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, NAMEVAL]
    (0x6f08_0f90, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, STRSET]
    (0x6f08_0fe0, F_EXPECT | F_RDR),          // [EXPECT, RD_RAW]
    (0x6f08_1040, F_EXPECT | F_RDF),          // [EXPECT, RD_FLOAT]
    (0x6f08_1380, F_EXPECT | F_RDF),          // [EXPECT, RD_FLOAT, MASK_SET1]
    (0x6f08_13e0, F_EXPECT | F_NEXT | F_ENTT), // [EXPECT, ERRLIC, NEXT, ENUMTBL 12d0, MASK_SET1]
    (0x6f08_1a60, F_EXPECT | F_RDF | F_NEXT | F_ST4), // FontColor 族
    (0x6f08_1c30, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, NAMEVAL]
    (0x6f08_1c90, F_EXPECT | F_RDF),          // [EXPECT, RD_FLOAT, MASK_SET1]
    (0x6f08_1d30, F_EXPECT | F_NEXT | F_ENTT), // [EXPECT, ERRLIC, NEXT, ENUMTBL 1900, MASK_SET1]
    (0x6f08_1de0, F_EXPECT | F_NEXT | F_ENTT), // [EXPECT, ERRLIC, NEXT, ENUMTBL 19d0, MASK_SET1]
    (0x6f08_1e90, F_EXPECT | F_RDF | F_ST2),  // [EXPECT, RD_FLOAT, MASK_SET2×2]
    (0x6f08_1f50, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, INTERN]
    (0x6f08_3540, F_EXPECT | F_RDF | F_ST4),  // [EXPECT, RD_FLOAT, SET4]
    (0x6f08_35f0, F_EXPECT | F_RDF),          // [EXPECT, RD_FLOAT, MASK_SET1]
    (0x6f08_3650, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, NAMEVAL]
    (0x6f08_36a0, F_EXPECT | F_RDF),          // [EXPECT, RD_FLOAT, MASK_SET1]
    (0x6f08_3700, F_EXPECT),                  // [EXPECT]
    (0x6f08_37d0, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, STRSET_CLEAR/FLAG×7]
    (0x6f08_41a0, F_EXPECT | F_RDS),          // [RCASSIGN, EXPECT, RD_STRING]
    (0x6f08_41f0, F_EXPECT | F_RDF | F_ST2),  // [EXPECT, RD_FLOAT, SET2]
    (0x6f08_47b0, F_EXPECT),                  // [EXPECT]
    (0x6f08_47f0, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, STRSET_CLEAR×2]
    (0x6f08_4f50, F_EXPECT),                  // [EXPECT]
    (0x6f08_4fb0, F_EXPECT | F_RDF | F_NEXT | F_ST4), // EditTextColor 族
    (0x6f08_51e0, F_EXPECT | F_RDF),          // [EXPECT, RD_FLOAT, MASK_SET1×2]
    (0x6f08_5270, F_EXPECT | F_RDR),          // [EXPECT, RD_RAW, MASK_SET1]
    (0x6f08_52b0, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, INTERN]
    (0x6f08_52f0, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, STRSET]
    (0x6f08_5330, F_EXPECT | F_RDF | F_ST2),  // [EXPECT, RD_FLOAT, MASK_SET2]
    (0x6f08_5890, F_EXPECT),                  // [EXPECT]
    (0x6f08_5930, F_EXPECT | F_RDF),          // [EXPECT, RD_FLOAT, MASK_SET1×4]
    (0x6f08_5a30, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, STRSET×2]
    (0x6f08_5e80, F_EXPECT | F_RDF | F_ST2),  // [EXPECT, RD_FLOAT, MASK_SET2×2]
    (0x6f08_64c0, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, STRSET×4]
    (0x6f08_7a20, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, ERRLIC, SCOPE_CHK]
    (0x6f08_80f0, F_COLRD | F_ST4),           // [COLRD, MASK_SET4×2]
    (0x6f08_9810, F_EXPECT | F_RDF),          // [EXPECT, RD_FLOAT, MASK_SET1]
    (0x6f08_9870, F_EXPECT | F_RDS | F_NEXT | F_ENTT), // ListBoxItem（+SCOPE_CHK）
    (0x6f08_99a0, F_EXPECT | F_RDF),          // [EXPECT, RD_FLOAT, MASK_SET1]
    (0x6f08_9a00, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, STRSET]
    (0x6f08_9a40, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, NAMEVAL]
    (0x6f08_a250, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, STRSET]
    (0x6f08_a290, F_EXPECT | F_RDS | F_ENTN), // [EXPECT, RD_STRING, ENUMTBL a1e0, MASK_SET1]
    (0x6f08_a300, F_EXPECT | F_RDF | F_ST2),  // [EXPECT, RD_FLOAT, MASK_SET2]
    (0x6f08_aa40, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, STRSET]
    (0x6f08_aae0, F_EXPECT | F_RDS | F_ENTN), // [EXPECT, RD_STRING, ENUMTBL a6e0, SET1]
    (0x6f08_ab40, F_EXPECT | F_RDR),          // [EXPECT, RD_RAW, MASK_SET1]
    (0x6f08_ab90, F_EXPECT | F_RDF | F_NEXT | F_ST4), // HighlightColor
    (0x6f08_ac50, F_EXPECT | F_RDF),          // [EXPECT, RD_FLOAT, MASK_SET1]
    (0x6f08_acb0, F_EXPECT | F_RDS | F_ENTN), // [EXPECT, RD_STRING, ENUMTBL a7a0, SET1]
    (0x6f08_ad10, F_EXPECT | F_RDF),          // [EXPECT, RD_FLOAT, MASK_SET1]
    (0x6f08_b0c0, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, STRSET]
    (0x6f08_b690, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, STRSET_CLEAR×3]
    (0x6f08_bcf0, F_EXPECT | F_RDF),          // [EXPECT, RD_FLOAT, MASK_SET1×3]
    (0x6f08_bd80, F_EXPECT | F_RDR | F_RDS | F_MENU), // MenuItem
    (0x6f08_be70, F_EXPECT | F_RDF | F_NEXT | F_ST4), // MenuTextHighlightColor
    (0x6f08_c690, F_EXPECT | F_RDF),          // [EXPECT, RD_FLOAT, MASK_SET1]
    (0x6f08_c6f0, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, STRSET×3]
    (0x6f08_cca0, F_EXPECT | F_RDF),          // [EXPECT, RD_FLOAT, MASK_SET1×2]
    (0x6f08_cd30, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, STRSET×2]
    (0x6f08_d0c0, F_EXPECT | F_RDF),          // [EXPECT, RD_FLOAT, MASK_SET1×3]
    (0x6f08_d170, F_EXPECT | F_RDS),          // [EXPECT, RD_STRING, STRSET]
    (0x6f08_d1d0, F_EXPECT | F_RDR),          // [EXPECT, RD_RAW, MASK_SET1]
    (0x6f08_d510, F_EXPECT | F_RDF),          // [EXPECT, RD_FLOAT, MASK_SET1]
    (0x6f08_d6d0, F_EXPECT | F_RDR | F_ST2),  // [EXPECT, RD_RAW]（E-0083 存×2）
    (0x6f08_d720, F_EXPECT | F_RDF | F_ST4),  // [EXPECT, RD_FLOAT]（E-0083 存×4）
    (0x6f08_dab0, F_ITEM),                    // [ITEM_TEX e000, ERRLIC]
    (0x6f08_db40, F_ITEM),                    // [ITEM_TEX_AM e240]
    (0x6f08_dbb0, F_EXPECT | F_RDF | F_ST2),  // [EXPECT, RD_FLOAT]（E-0083 存×2）
    (0x6f08_dea0, F_EXPECT),                  // [EXPECT]
    (0x6f08_dee0, F_ITEM),                    // [ITEM_TEX_AM]
    (0x6f08_e050, F_ITEM),                    // [ITEM_TEX_AM]
    (0x6f08_e260, F_EXPECT | F_RDF | F_RDS),  // [RCASSIGN, EXPECT, RD_FLOAT, RD_STRING, ERRLIC]
    (0x6f08_e2f0, F_EXPECT | F_RDF | F_ST4),  // [EXPECT, RD_FLOAT]（E-0083 存×4）
    (0x6f08_e360, F_EXPECT | F_NEXT),         // [EXPECT, ERRLIC, NEXT]——锚覆盖
    (0x6f08_e400, F_EXPECT | F_RDF | F_NEXT), // [EXPECT, RD_FLOAT, NEXT]——锚覆盖
    (0x6f08_e510, F_EXPECT | F_RDF | F_ST2),  // [EXPECT, RD_FLOAT]（E-0083 存×2）
    (0x6f08_e580, F_EXPECT | F_RDR),          // [EXPECT, RD_RAW]
];

/// 同名 b770 case 文法锚覆盖（E-0085 §三 b770 逐 case 定案；仅此两行允许偏离
/// 纯机械派生——处理器自身无表调被调，同名语句 case 即该属性名的已定案文法）。
const CASE_ANCHORS: [(u32, AttrReadFamily); 2] = [
    // t32 FontShadowColor 0x173：b770 case 0x173 = 颜色文法（E-0085 事实②）；
    // E-0083 存 [0x154]×1 = ARGB 包式单槽。
    (0x6f08_e400, AttrReadFamily::Color),
    // t32 FontJustificationH 0x170：b770 case 0x170 = JustH token 枚举
    // （E-0085 事实②；E-0100 ⑤ 0x178/0x179/0x17a→0/1/2）；
    // E-0083 存 [0x160]×4 = 分支写同槽。内联分支值未 dump（未决）。
    (0x6f08_e360, AttrReadFamily::EnumByToken),
];

/// 派生规则（产品表 [`AttrReadFamily`] 各变体文档行的机械化；顺序即判据优先级）。
fn derive_family(flags: u32) -> AttrReadFamily {
    let (rdf, rds, rdr, next) = (
        flags & F_RDF != 0,
        flags & F_RDS != 0,
        flags & F_RDR != 0,
        flags & F_NEXT != 0,
    );
    if flags & F_COLRD != 0 {
        return AttrReadFamily::Color; // COLRD 调用（E-0100 ⑦唯一调用点）
    }
    if flags & F_ANCHOR != 0 {
        return AttrReadFamily::SetPoint; // ANCHOR 槽扫（E-0085 事实②/E-0097 五值）
    }
    if flags & F_BLK != 0 {
        return AttrReadFamily::Block; // 四块体（E-0085 §三）
    }
    if flags & F_ITEM != 0 {
        return AttrReadFamily::TexEntry; // 纹理条目 [0x1ab 名] 串[,串]
    }
    if flags & F_MENU != 0 {
        return AttrReadFamily::MenuItem; // MENUHASH {intern 串, 值}
    }
    if flags & F_INH != 0 {
        return AttrReadFamily::Inherit; // INHERIT_APPLY
    }
    if rds && flags & F_ENTN != 0 {
        return AttrReadFamily::EnumByName; // 名查表 Ordinal_508
    }
    if rds && next && flags & F_ENTT != 0 {
        return AttrReadFamily::ListItem; // ListBoxItem：串+ADDEND/ADDBEGINNING token+scope
    }
    if next && flags & F_ENTT != 0 {
        return AttrReadFamily::EnumByToken; // token 查表
    }
    if !rdf && !rds && !rdr && !next {
        return AttrReadFamily::Flag; // 仅 EXPECT：无值旗标
    }
    if rdr && !rdf && !rds {
        return AttrReadFamily::Raw; // RD_RAW 独占（E-0100 ①仅 0x100）
    }
    if rds && !rdf && !rdr {
        return AttrReadFamily::Str; // RD_STRING 独占
    }
    if rdf && next && flags & F_ST4 != 0 {
        return AttrReadFamily::Color; // 颜色探测（第 4 值 NEXT 探测 + 四值存储）
    }
    if rdf && !next && !rds && !rdr {
        return if flags & F_ST4 != 0 {
            AttrReadFamily::Floats4
        } else if flags & F_ST2 != 0 {
            AttrReadFamily::Floats2
        } else {
            AttrReadFamily::Float
        };
    }
    if rdf && rds && !rdr && !next {
        return AttrReadFamily::Font; // 串+height（b770 case 0x16b 锚）
    }
    AttrReadFamily::Compound // 其余多原语组合（Camera/FogList/LightList）
}

#[test]
fn family_table_derives_from_e0085_callees() {
    assert_eq!(E0085_CALLEES.len(), 106, "E-0085 被调集行数");
    let callee_set: BTreeSet<u32> = E0085_CALLEES.iter().map(|&(va, _)| va).collect();
    assert_eq!(
        callee_set,
        ATTR_HANDLER_READ_FAMILIES
            .iter()
            .map(|&(va, _)| va)
            .collect(),
        "被调集表处理器集合须与读法族表一致"
    );
    let anchors: BTreeMap<u32, AttrReadFamily> = CASE_ANCHORS.iter().copied().collect();

    for &(va, flags) in &E0085_CALLEES {
        let expect = match anchors.get(&va) {
            Some(f) => *f, // 同名 b770 case 文法锚（仅 0x6f08e400/0x6f08e360）
            None => derive_family(flags),
        };
        assert_eq!(
            attr_read_family(va),
            Some(expect),
            "处理器 {va:#x} 派生族与产品表不符（flags={flags:#x}）"
        );
    }
    assert_eq!(anchors.len(), 2, "锚覆盖仅限两行（其余必须纯机械派生）");
}

// ---------------------------------------------------------------------------
// 四、E-0097 块 case 表（在码 fdf::value）与读法族表对共享 token 的文法互证。
// ---------------------------------------------------------------------------

/// 块 case Grammar ↔ 属性读法族相容映射（同 token 两表独立转录，必须同文法）。
fn grammar_family_compatible(g: Grammar, f: AttrReadFamily) -> bool {
    match (g, f) {
        (Grammar::Float, AttrReadFamily::Float)
        | (Grammar::Floats2, AttrReadFamily::Floats2)
        | (Grammar::Floats4, AttrReadFamily::Floats4)
        | (Grammar::Color, AttrReadFamily::Color)
        | (Grammar::Str, AttrReadFamily::Str)
        | (Grammar::Font, AttrReadFamily::Font)
        | (Grammar::Flag, AttrReadFamily::Flag)
        | (Grammar::SetPoint, AttrReadFamily::SetPoint)
        | (Grammar::Raw, AttrReadFamily::Raw)
        | (Grammar::CornerFlags, AttrReadFamily::Str) // 角旗串=形状单串
        | (Grammar::JustH, AttrReadFamily::EnumByToken)
        | (Grammar::JustV, AttrReadFamily::EnumByToken) => true,
        _ => false,
    }
}

#[test]
fn block_case_tables_agree_with_family_table() {
    let name_of = |tok: u32| -> Option<&'static str> { attr_name_of_token(tok) };
    for table in [BLOCK_TEX_CASES, BLOCK_FONT_CASES, BLOCK_SPRITE_CASES] {
        for &(tok, g) in table {
            let Some(name) = name_of(tok) else { continue }; // 非属性 token（块域专名）跳过
            let fam = attr_name_read_family(name)
                .unwrap_or_else(|| panic!("属性名 {name}（token {tok:#x}）无读法族"));
            assert!(
                grammar_family_compatible(g, fam),
                "token {tok:#x}（{name}）：块 case {g:?} 与读法族 {fam:?} 不相容"
            );
        }
    }
}

/// token → 属性名（ATTR_TOKEN_NAMES 二分；测试侧小工具）。
fn attr_name_of_token(tok: u32) -> Option<&'static str> {
    ATTR_TOKEN_NAMES
        .binary_search_by_key(&tok, |&(t, _)| t)
        .ok()
        .map(|i| ATTR_TOKEN_NAMES[i].1)
}

// ---------------------------------------------------------------------------
// 五、语料 shape 断言（66 档；E-0097 语料锚 + 读法族谓词全量）。
// ---------------------------------------------------------------------------

/// 语料属性名 → 读法族（DFA classify token → ATTR_TOKEN_NAMES）。
fn family_of_name(dfa: &Dfa, name: &str) -> Option<AttrReadFamily> {
    match classify(dfa, &Value::Ident(name.to_string()))? {
        ValKind::Token(tok) => {
            let name2 = attr_name_of_token(tok)?;
            attr_name_read_family(name2)
        }
        _ => None,
    }
}

/// 枚举名值域（E-0100 事实⑤ 三张名键表全内容）。
fn enum_name_in_domain(family: AttrReadFamily, name: &str) -> bool {
    match family {
        AttrReadFamily::EnumByName => matches!(
            name,
            "NONE" | "TOOLTIPONLY" | "PERMANENT" // TextMode（0x6f08a1e0）
                | "DISABLE" | "ALPHAKEY" | "BLEND" | "ADD" | "MODULATE" | "MODULATE2X" // HighlightAlphaMode（0x6f08a6e0）
                | "OUTLINE" | "SHADE" | "FILETEXTURE" // HighlightType（0x6f08a7a0）
        ),
        _ => false,
    }
}

/// 数值面（RD_FLOAT 域：0x100 整/0x101 浮）。
fn is_num(dfa: &Dfa, v: &Value) -> bool {
    matches!(classify(dfa, v), Some(ValKind::Int) | Some(ValKind::Float))
}

/// 单条属性出现 → 其值形态是否与读法族一致（None=该族无语料谓词，仅计数）。
/// `name` 用于族内逐属性细分（FrameFont 三值形）。
fn shape_matches_family(
    dfa: &Dfa,
    faces: &ValueFaces,
    family: AttrReadFamily,
    name: &str,
    values: &[Value],
) -> Result<(), String> {
    let bad = |msg: String| Err(msg);
    match family {
        AttrReadFamily::Flag => {
            if !values.is_empty() {
                return bad(format!("旗标应无值，得 {} 值", values.len()));
            }
        }
        AttrReadFamily::Raw => {
            // E-0100 ①：RD_RAW 仅整型字面量 0x100。
            if values.len() != 1 || classify(dfa, &values[0]) != Some(ValKind::Int) {
                return bad(format!("Raw 族须单整型字面量，得 {values:?}"));
            }
        }
        AttrReadFamily::Float | AttrReadFamily::Floats2 | AttrReadFamily::Floats4 => {
            let n = match family {
                AttrReadFamily::Float => 1,
                AttrReadFamily::Floats2 => 2,
                _ => 4,
            };
            if values.len() != n || !values.iter().all(|v| is_num(dfa, v)) {
                return bad(format!("须 {n} 个浮点域值，得 {values:?}"));
            }
        }
        AttrReadFamily::Color => {
            if let Err(e) = parse_color(dfa, values) {
                return bad(format!("颜色文法 R,G,B[,A] 不过: {e:?} 值 {values:?}"));
            }
        }
        AttrReadFamily::SetPoint => {
            if let Err(e) = parse_setpoint(dfa, faces, values) {
                return bad(format!("SetPoint 五值文法不过: {e:?} 值 {values:?}"));
            }
        }
        AttrReadFamily::Str => {
            if values.len() != 1 || !matches!(values[0], Value::Str(_)) {
                return bad(format!("Str 族须单 0x102 串字面量，得 {values:?}"));
            }
        }
        AttrReadFamily::Font => {
            if name == "FrameFont" {
                // FrameFont（0x17d）三值形：串+height+串（E-0085 152 行表
                // STRSET_FLAG(0x6f075cb0) 三参存储 +0x8c/+0x94 互证；语料 77 处
                // 全为 [Str,Num,Str]（第三串语料恒空串）——第三串语义未决，仅锚形态）。
                if values.len() != 3
                    || !matches!(values[0], Value::Str(_))
                    || !is_num(dfa, &values[1])
                    || !matches!(values[2], Value::Str(_))
                {
                    return bad(format!("FrameFont 须 [串,height,串]，得 {values:?}"));
                }
            } else {
                // Font（0x16b）：串+height（b770 case 0x16b 文法定案）。
                if values.len() != 2
                    || !matches!(values[0], Value::Str(_))
                    || !is_num(dfa, &values[1])
                {
                    return bad(format!("Font 族须 [串,height]，得 {values:?}"));
                }
            }
        }
        AttrReadFamily::EnumByName => {
            if values.len() != 1 {
                return bad(format!("名查枚举须单值，得 {values:?}"));
            }
            let text = match &values[0] {
                Value::Str(s) | Value::Ident(s) => s.clone(),
                Value::Num(n) => return bad(format!("名查枚举得数值 {n}")),
            };
            if !enum_name_in_domain(family, &text) {
                return bad(format!("名 {text} 不在 E-0100 ⑤ 枚举名域"));
            }
            // HighlightAlphaMode 六名走 alpha_mode 回环（前四名在码面）。
            if matches!(text.as_str(), "DISABLE" | "ALPHAKEY" | "BLEND" | "ADD")
                && faces.alpha_mode(&text).is_none()
            {
                return bad(format!("alpha_mode 回环失配: {text}"));
            }
        }
        AttrReadFamily::EnumByToken => {
            if values.len() != 1 {
                return bad(format!("token 查枚举须单值，得 {values:?}"));
            }
            match classify(dfa, &values[0]) {
                Some(ValKind::Token(tok)) => {
                    let ok = just_h(tok).is_some()
                        || just_v(tok).is_some()
                        || (0x1a8..=0x1aa).contains(&tok);
                    if !ok {
                        return bad(format!(
                            "token {tok:#x} 不在枚举域（JustH/JustV/MessageFrameStyle）"
                        ));
                    }
                }
                other => return bad(format!("token 查枚举须关键字，得 {other:?}")),
            }
        }
        AttrReadFamily::TexEntry => {
            // [0x1ab 名] 串[,串]：语料面 1..2 个串字面量（E-0085 §三）。
            if values.is_empty()
                || values.len() > 2
                || !values.iter().all(|v| matches!(v, Value::Str(_)))
            {
                return bad(format!("TexEntry 族须 1..2 串，得 {values:?}"));
            }
        }
        // 复文法/块/施加/清单未闭面：无语料谓词（仅出现计数）。
        AttrReadFamily::Compound | AttrReadFamily::ListItem | AttrReadFamily::MenuItem => {}
        AttrReadFamily::Block | AttrReadFamily::Inherit => {}
    }
    Ok(())
}

#[derive(Default)]
struct Walk {
    /// 全部属性出现：(名, 值, 所在 Texture/String 元素体内？)
    props: Vec<(String, Vec<Value>, bool)>,
    /// 模板体属性（Stmt::Template；E-0097 ②③ 的 37/16 锚域）。
    template_texture_props: Vec<(String, Vec<Value>)>,
    template_string_props: Vec<(String, Vec<Value>)>,
    layer_names: Vec<String>,
    /// Layer 块内语句种属（Entry::Element 的 Texture/String；c640 块内 0x119/0x11a
    /// 复用属性处理器——E-0085 事实②）。
    layer_elem_stmts: Vec<&'static str>,
    use_texture_or_string: usize,
    backdrop_props: usize,
}

fn kind_name(kind: ElementKind) -> &'static str {
    match kind {
        ElementKind::Texture => "Texture",
        ElementKind::String => "String",
    }
}

fn walk_block(
    block: &Block,
    in_elem: bool,
    in_layer: bool,
    in_tpl: bool,
    tpl: Option<ElementKind>,
    out: &mut Walk,
) {
    for entry in &block.entries {
        match entry {
            Entry::Property { name, values } => {
                out.props.push((name.clone(), values.clone(), in_elem));
                // 模板桶只收 Stmt::Template 作用域（Frame 体内嵌套 Texture/String
                // 元素不入桶——E-0097 ②③ 的 37/16 锚域即此口径）。
                if in_tpl {
                    match tpl {
                        Some(ElementKind::Texture) => out
                            .template_texture_props
                            .push((name.clone(), values.clone())),
                        Some(ElementKind::String) => out
                            .template_string_props
                            .push((name.clone(), values.clone())),
                        None => {}
                    }
                }
                if name == "UseTexture" || name == "UseString" {
                    out.use_texture_or_string += 1;
                }
                if name == "Backdrop" {
                    out.backdrop_props += 1;
                }
            }
            Entry::Layer { name, body } => {
                out.layer_names.push(name.clone());
                walk_block(body, in_elem, true, in_tpl, tpl, out);
            }
            Entry::Frame(f) => walk_block(&f.body, in_elem, in_layer, false, None, out),
            Entry::Element(e) => {
                if in_layer {
                    out.layer_elem_stmts.push(kind_name(e.kind));
                }
                walk_block(&e.body, true, in_layer, in_tpl, Some(e.kind), out);
            }
        }
    }
}

fn walk_doc(doc: &Document, out: &mut Walk) {
    for stmt in &doc.stmts {
        match stmt {
            Stmt::IncludeFile { .. } | Stmt::StringList(_) => {}
            Stmt::Frame(f) => walk_block(&f.body, false, false, false, None, out),
            Stmt::Template(e) => walk_block(&e.body, false, false, true, Some(e.kind), out),
        }
    }
}

#[test]
fn corpus_shapes_match_families() {
    let pe = load_game_pe();
    let dfa = Dfa::from_pe(&pe).expect("DFA 装载");
    let faces = ValueFaces::from_pe(&pe).expect("ValueFaces 装载");

    let docs = corpus();
    assert_eq!(docs.len(), 66, "66 档语料");

    let mut out = Walk::default();
    for (_name, doc) in &docs {
        walk_doc(doc, &mut out);
    }

    // 观测输出（登记用；不影响判定；置于断言前以便失败时同读）。
    let mut tpl_names: BTreeMap<String, usize> = BTreeMap::new();
    for (name, _) in &out.template_string_props {
        *tpl_names.entry(name.clone()).or_insert(0) += 1;
    }
    let mut tpl_t_names: BTreeMap<String, usize> = BTreeMap::new();
    for (name, _) in &out.template_texture_props {
        *tpl_t_names.entry(name.clone()).or_insert(0) += 1;
    }
    eprintln!("E-0103 String 模板属性名直方图: {tpl_names:?}");
    eprintln!("E-0103 Texture 模板属性名直方图: {tpl_t_names:?}");

    // 逐条属性出现：名→族 → 谓词全过。
    let mut family_counts: BTreeMap<AttrReadFamily, usize> = BTreeMap::new();
    let mut failures: Vec<String> = Vec::new();
    let mut unknown_names: Vec<(String, String)> = Vec::new();
    for (name, values, in_elem) in &out.props {
        match family_of_name(&dfa, name) {
            Some(family) => {
                *family_counts.entry(family).or_insert(0) += 1;
                if let Err(msg) = shape_matches_family(&dfa, &faces, family, name, values) {
                    failures.push(format!("{name}: {msg}（元素体内={in_elem}）"));
                }
            }
            None => {
                // 非属性名：须为块 case 专名（AlphaMode/Anchor/File/TexCoord/Color）。
                let tok = match classify(&dfa, &Value::Ident(name.clone())) {
                    Some(ValKind::Token(t)) => t,
                    _ => {
                        unknown_names.push((name.clone(), "DFA 不可达".into()));
                        continue;
                    }
                };
                let in_case = BLOCK_TEX_CASES
                    .iter()
                    .chain(BLOCK_FONT_CASES)
                    .chain(BLOCK_SPRITE_CASES)
                    .any(|&(t, _)| t == tok);
                if !in_case {
                    unknown_names.push((
                        name.clone(),
                        format!("token {tok:#x} 不在属性表/块 case 闭集"),
                    ));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "语料值形态与读法族不符 {} 处:\n{}",
        failures.len(),
        failures
            .iter()
            .take(60)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert!(
        unknown_names.is_empty(),
        "语料含闭集外关键字 {} 处: {:?}",
        unknown_names.len(),
        &unknown_names[..unknown_names.len().min(12)]
    );

    // ---- E-0097 语料锚（确定性实测登记值）----
    // ① SetPoint 1031 处全部五值解析通过（全局；谓词已在上面逐条跑 parse_setpoint）。
    let setpoint_n = *family_counts.get(&AttrReadFamily::SetPoint).unwrap_or(&0);
    assert_eq!(setpoint_n, 1031, "SetPoint 语料出现数（E-0097 ① 全局锚）");
    // ⑤ E-0097「颜色 20 处/JustH+JustV 各 1 处」锚域 = String 模板体（②），
    // 全局计数更大（帧级 FontColor 族遍布各屏），作观测不作锚。
    let mut tpl_color = 0usize;
    let mut tpl_enum_tok = 0usize;
    for (name, _) in &out.template_string_props {
        if family_of_name(&dfa, name) == Some(AttrReadFamily::Color) {
            tpl_color += 1;
        }
        if family_of_name(&dfa, name) == Some(AttrReadFamily::EnumByToken) {
            tpl_enum_tok += 1;
        }
    }
    assert_eq!(
        tpl_color, 20,
        "String 模板体颜色 20 处（E-0097 ②⑤：FontColor 15+FontShadowColor 5）"
    );
    assert_eq!(
        tpl_enum_tok, 2,
        "String 模板体 JustH/JustV 各 1 处（E-0097 ②⑤）"
    );

    // ②③ 模板体 case 闭集：Texture→c990 16 处、String→b770 37 处，miss 为空。
    let check_cases = |props: &[(String, Vec<Value>)], table: &[(u32, Grammar)], what: &str| {
        let mut n = 0;
        for (name, _) in props {
            let tok = match classify(&dfa, &Value::Ident(name.clone())) {
                Some(ValKind::Token(t)) => t,
                other => panic!("{what} 模板属性 {name} 分型异常 {other:?}"),
            };
            assert!(
                block_case(table, tok).is_some(),
                "{what} 模板属性 {name}（token {tok:#x}）不在 case 闭集"
            );
            n += 1;
        }
        n
    };
    assert_eq!(
        check_cases(&out.template_texture_props, BLOCK_SPRITE_CASES, "Texture"),
        16,
        "Texture 模板属性 16 处（E-0097 ③：File 4/TexCoord 4/Height 3/Width 3/AlphaMode 1/Anchor 1）"
    );
    assert_eq!(
        check_cases(&out.template_string_props, BLOCK_FONT_CASES, "String"),
        37,
        "String 模板属性 37 处（E-0097 ②）"
    );

    // ④ Layer 名全落 c640 名域/整数域（ARTWORK 3/BACKGROUND 1 = 4 处）。
    assert_eq!(out.layer_names.len(), 4, "Layer 语料出现数");
    for name in &out.layer_names {
        let ok =
            layer_named(name).is_some() || name.parse::<i32>().ok().and_then(layer_int).is_some();
        assert!(ok, "Layer 名 {name} 不在 c640 值域");
    }
    // ④ Layer 块内语句形态闭集 = Texture/String 元素；0x1dc/0x1dd（UseTexture/
    // UseString）语料未现。
    assert_eq!(
        out.use_texture_or_string, 0,
        "UseTexture/UseString 语料未现（E-0097 ④）"
    );
    for kind in &out.layer_elem_stmts {
        assert!(
            *kind == "Texture" || *kind == "String",
            "Layer 块内语句 {kind} 出闭集"
        );
    }

    // b2c0 输入种属语料未现（E-0097 ③：Backdrop 属性 0 处）。
    assert_eq!(out.backdrop_props, 0, "Backdrop 属性语料未现（E-0097 ③）");

    // ⑤ AlphaMode 语料形 = 带引号串（谓词层已在块 case 检查外补一条直接断言）。
    for (name, values, _) in out.props.iter().filter(|(n, _, _)| n == "AlphaMode") {
        assert!(
            matches!(values.as_slice(), [Value::Str(s)] if faces.alpha_mode(s).is_some()),
            "AlphaMode 语料形须带引号串且在四名域: {name} {values:?}"
        );
    }

    // 观测输出（登记用；不影响判定）。
    eprintln!("E-0103 语料族直方图: {family_counts:?}");
    eprintln!(
        "E-0103 其他: layers={} layer_elem_stmts={} backdrop=0 useXX=0",
        out.layer_names.len(),
        out.layer_elem_stmts.len()
    );
}
