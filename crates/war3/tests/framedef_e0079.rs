//! E-0079 证据检查：属性 token→关键字名映射 × .rdata 字典活档互证。
//!
//! 字典表 `0x6f958634` 真实布局（E-0079 活档直读定案）：78 条 × 24B，每条
//! **三个** `{名指针@+j*8, 列值@+j*8+4}` 对（j=0..2），共 234 槽，列值域
//! 0x101..0x1ea 严格连续 +1，**列值 = 词法 token + 1**（全表均匀位移：154
//! 属性名 + 全部抽查锚无例外）。**勘误 E-0011/E-0086 的 2 槽布局错读**
//! （E-0011「{名1,token,名2}/名2=token+1/每条+3」、E-0086「存值 T=名2 的
//! token、名1=T−1」）：错读恰好抵消 +1 位移，故两档的 token 结论不受影响、
//! 布局描述失效；E-0086 旁注 `INHERITS=0x16a/WITHCHILDREN=0x16b` 系
//! 0x18a/0x18b 誊写误（属性 token 0x16b=Font）；E-0086「词法 0x120 字典无名」
//! 勘误——字典有名为 Backdrop（属性表行 23 双源，E-0062 名定案收口）；
//! E-0086 锚族 TOPLEFT/TOPRIGHT 记反（字典档：词法 TOPRIGHT=0x1be/TOPLEFT=0x1bf）。
//! 名单源 E-0069（DFA trie 枚举 ∩ 字典 = 154/154）。字典失配/转写错位即红。
//! 语料缺失=红。

mod common;

use common::sha256;
use std::collections::BTreeMap;
use std::path::Path;
use war3::framedef::{
    attr_token_name, ATTR_DICT_COUNT, ATTR_DICT_SLOTS, ATTR_DICT_STRIDE, ATTR_DICT_VA,
    ATTR_ENTRIES, ATTR_TOKEN_NAMES,
};
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn load() -> Vec<u8> {
    let path = Path::new(GAME_DLL);
    let data = std::fs::read(path).unwrap_or_else(|e| panic!("读不到 {}: {e}", path.display()));
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 摘要不符——证据基线已变，本测试的地址/取值前提失效"
    );
    data
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// 活档读出整张字典：234 槽 列值→名，断言列值域 0x101..0x1ea 严格连续 +1、
/// 条目 0 为三标签行（'Literal Long/Float/String'，词法字面量类显示名）。
fn read_dict(pe: &PeImage) -> BTreeMap<u32, String> {
    let rva = |va: u32| pe.va_to_rva(va).expect("VA 不在映像内");
    let mut map = BTreeMap::new();
    for i in 0..ATTR_DICT_COUNT {
        for j in 0..3u32 {
            let base = ATTR_DICT_VA + i * ATTR_DICT_STRIDE + j * 8;
            let name_va = pe.read_u32(rva(base)).expect("读名指针");
            let name = pe.cstr(rva(name_va), 64).expect("名串");
            let col = pe.read_u32(rva(base + 4)).expect("读列值");
            if i == 0 {
                assert!(
                    name.contains(' '),
                    "条目 0 应为标签行，槽 {j} 实得 {name:?}"
                );
            }
            if let Some(prev) = map.insert(col, name.to_owned()) {
                panic!("列值 0x{col:x} 重复：{prev} vs {name}");
            }
        }
    }
    assert_eq!(map.len(), ATTR_DICT_SLOTS as usize, "字典槽位数");
    let cols: Vec<u32> = map.keys().copied().collect();
    assert_eq!(*cols.first().unwrap(), 0x101, "列值域下界");
    assert_eq!(*cols.last().unwrap(), 0x1ea, "列值域上界");
    assert!(
        cols.windows(2).all(|w| w[1] == w[0] + 1),
        "列值应严格连续 +1"
    );
    map
}

/// ① 核心互证：字典列值 t+1 处的名 × [`ATTR_TOKEN_NAMES`] 154 条逐对全等
/// （位移模型）；对照组：列值 t 处匹配数恰为 0——位移是全表结构而非巧合。
#[test]
fn dict_live_cross_check() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    let dict = read_dict(&pe);
    assert_eq!(ATTR_TOKEN_NAMES.len(), 154, "产品表条数");
    let mut shifted = 0;
    for &(t, n) in ATTR_TOKEN_NAMES {
        assert_eq!(
            dict.get(&(t + 1)).map(String::as_str),
            Some(n),
            "token 0x{t:x}：字典列值 t+1 处名与产品表不等（+1 位移模型）"
        );
        shifted += 1;
    }
    assert_eq!(shifted, 154);
    let at_t = ATTR_TOKEN_NAMES
        .iter()
        .filter(|&&(t, n)| dict.get(&t).map(String::as_str) == Some(n))
        .count();
    assert_eq!(at_t, 0, "对照组：无位移处匹配数应恰为 0");
}

/// ② 覆盖与双射：ATTR_ENTRIES 170 条的每个 token 皆有名；产品表 token 严格
/// 升序（二分前提）；154 名两两互异（token↔名双射，E-0069「多名 token：无」）。
#[test]
fn coverage_and_bijection() {
    for e in &ATTR_ENTRIES {
        assert!(
            attr_token_name(e.token).is_some(),
            "token 0x{:x} 应有名（E-0069：170 行全得名，无名=零）",
            e.token
        );
    }
    let toks: Vec<u32> = ATTR_TOKEN_NAMES.iter().map(|&(t, _)| t).collect();
    let mut sorted = toks.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(toks, sorted, "产品表应按 token 严格升序且无重复");
    let mut names: Vec<&str> = ATTR_TOKEN_NAMES.iter().map(|&(_, n)| n).collect();
    names.sort_unstable();
    let n = names.len();
    names.dedup();
    assert_eq!(names.len(), n, "154 名应两两互异（多名/异名皆无）");
}

/// ③ 语料抽查锚（E-0069 五：66 档语料高频属性 walk 复核，独立于字典的推导
/// 路径；JUSTIFYRIGHT/Anchor 系值级/子元素级关键字非属性 token，裁决见⑤；
/// Backdrop=0x120 消费 E-0086「字典无名」勘误与 E-0062「名未定案」收口）。
#[test]
fn corpus_walk_anchors() {
    let anchors: [(u32, &str); 6] = [
        (0x1b8, "SetPoint"),
        (0x1e0, "Width"),
        (0x180, "Height"),
        (0x1b7, "SetAllPoints"),
        (0x121, "BackdropBackground"),
        (0x120, "Backdrop"),
    ];
    for (t, n) in anchors {
        assert_eq!(attr_token_name(t), Some(n), "语料抽查锚 token 0x{t:x}");
    }
}

/// ④ 名句法域：关键字名恒 `^[A-Za-z][A-Za-z0-9]*$`（无空格/下划线/符号）——
/// ①中条目 0 标签行以「含空格」识别的合法性前提。
#[test]
fn name_syntax_domain() {
    for &(t, n) in ATTR_TOKEN_NAMES {
        assert!(!n.is_empty(), "token 0x{t:x} 名非空");
        let mut chars = n.chars();
        let head = chars.next().unwrap();
        assert!(head.is_ascii_alphabetic(), "token 0x{t:x} 名 {n} 首字符");
        for c in chars {
            assert!(
                c.is_ascii_alphanumeric(),
                "token 0x{t:x} 名 {n} 含非字母数字 {c}"
            );
        }
    }
}

/// ⑤ 位移裁决锚——语句级/值级/运算符关键字（均非属性 token，产品表不载，
/// 此处以字典列值=token+1 侧互证）：
/// - E-0086 示例订正 `<<=`=0x103（词法域）→ 列值 0x104；
/// - E-0086 语句级 6 槽 Frame/StringList/Texture/String=0x117..0x11a → 列值
///   0x118..0x11b（其中 Frame/Texture/String 亦是属性 token，跨面一致）；
/// - **词法 0x120=Backdrop**（列值 0x121，与属性表行 23 双源互证）——勘误
///   E-0086「0x120 字典无名」：错读布局每条漏第三槽所致；E-0062 处理器
///   「名+'/'模板查找、名未定案」就此定案名=Backdrop；
/// - E-0086 旁注 `INHERITS=0x16a、WITHCHILDREN=0x16b` 系 0x18a/0x18b 誊写误
///   （E-0069 语料 walk：类 0xab/0xac → 0x18a/0x18b；属性 token 0x16b=Font）；
/// - **锚族 TOPLEFT/TOPRIGHT 互换勘误**：字典档词法 TOPRIGHT=0x1be、
///   TOPLEFT=0x1bf（E-0086 勘误记反；其余七项 BOTTOM..RIGHT=0x1b9..0x1c1 不变）。
#[test]
fn dict_shift_adjudication_anchors() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    let dict = read_dict(&pe);
    let col = |c: u32| dict.get(&c).map(String::as_str);
    // 运算符与六槽（词法域 token = 列值 − 1）。
    for (c, n) in [
        (0x104u32, "<<="),
        (0x118, "Frame"),
        (0x119, "StringList"),
        (0x11a, "Texture"),
        (0x11b, "String"),
    ] {
        assert_eq!(col(c), Some(n), "列值 0x{c:x}");
    }
    // 词法 0x120=Backdrop（E-0086「字典无名」勘误 + E-0062 名定案收口）。
    assert_eq!(col(0x121), Some("Backdrop"));
    assert_eq!(attr_token_name(0x120), Some("Backdrop"));
    // Anchor=词法 0x11e（子元素级，非属性 token；E-0069 walk 锚）。
    assert_eq!(col(0x11f), Some("Anchor"));
    assert_eq!(attr_token_name(0x11e), None);
    // INHERITS/WITHCHILDREN 裁决（E-0086 旁注誊写误）。
    assert_eq!(
        col(0x18a),
        Some("ID"),
        "词法 0x189=ID——与属性表首条锚（E-0073 ②）闭环"
    );
    assert_eq!(attr_token_name(0x189), Some("ID"));
    assert_eq!(
        col(0x18b),
        Some("INHERITS"),
        "词法 0x18a（E-0069 walk 类 0xab）"
    );
    assert_eq!(
        col(0x18c),
        Some("WITHCHILDREN"),
        "词法 0x18b（E-0069 walk 类 0xac）"
    );
    assert_eq!(
        col(0x17b),
        Some("JUSTIFYRIGHT"),
        "词法 0x17a（值级，非属性 token）"
    );
    assert_eq!(
        attr_token_name(0x18a),
        None,
        "INHERITS 语句级，不在属性注册表"
    );
    assert_eq!(
        attr_token_name(0x17a),
        None,
        "JUSTIFYRIGHT 值级，不在属性注册表"
    );
    assert_eq!(
        attr_token_name(0x16b),
        Some("Font"),
        "0x16b=Font——E-0086 旁注 0x16b=WITHCHILDREN 之误"
    );
    // 锚点族（词法域 0x1b9..0x1c1 → 列值 +1；TOPRIGHT/TOPLEFT 互换勘误后序）。
    for (c, n) in [
        (0x1bau32, "BOTTOM"),
        (0x1bb, "BOTTOMLEFT"),
        (0x1bc, "BOTTOMRIGHT"),
        (0x1bd, "CENTER"),
        (0x1be, "TOP"),
        (0x1bf, "TOPRIGHT"),
        (0x1c0, "TOPLEFT"),
        (0x1c1, "LEFT"),
        (0x1c2, "RIGHT"),
    ] {
        assert_eq!(col(c), Some(n), "锚点族列值 0x{c:x}");
    }
}
