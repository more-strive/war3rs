//! SPLAT-W5b 消费刀验收（E-0300 增补十六 SPLAT-HOST-EV／增补十七 SPLAT-HEIGHT-EV／
//! 增补十八 SPLAT-HEIGHT-EV2 ×勘误裁定；世界渲染线纯消费写码窗 2026-12-10 台账
//! w44 第 57 轮；消费窗零 REA job）。
//!
//! 证据契约＝`docs/evidence/e0300.md` 增补十六 §A–§G／增补十七 §A–§G／增补十八
//! §A–§G／勘误裁定节；预期值全部由本套件**直接解析在档摘要**（引擎真字节读数，
//! 不手抄）：
//! - `evidence/summaries/e0300-splat-host-ev-static.txt` 67/67（A 帧宿主两站与
//!   八步体／B 视域五体链／C 槽池／D 网格映射／E 帧层站序／F 四图锚）；
//! - `evidence/summaries/e0300-splat-height-ev.txt` 38/38（A 高度常数三态裁定／
//!   B mask 三路执行台向量／C DotA 真档真命／D 世界帧定步门／E 产品原语面）；
//! - `evidence/summaries/e0300-splat-height-ev2.txt` 52/52（D7 四图逐角位式／
//!   D8 装载器真记录读数）。
//!
//! **产品承载域**＝`DAT_6fbede6c` 裁定③态运行期值 `−256.0`（增补十七 §A）——
//! 未初始化域行（B1/B2、C4）摘要复读＋「+128 常数项位差」换算对拍，产品不承载
//! 该域（`z_at_mask` 恒 −256.0）。bit2 只按空集形态（增补十七 §E 限制 2/3；
//! B5 前三态恒 0.0，非空域显式违例）。真档＝四基线图容器字节（内存态不落盘；
//! 语料身份沿 mapload_e0212 登记集）。
//!
//! 摘要无 `##` 节标题、逐行 `[PASS] 名  值`（名与值两空格分隔）＋`[VEC]` 行；
//! 解析＝行前缀定位＋值段小解析器（整数／浮点／`{k: v}` 字典／`(a,b)` 元组）。

mod common;

use std::path::Path;

use common::sha256;
use war3::mapload::{self, w3e::parse_w3e_terrain};
use war3::mpq::{Archive, CryptTable};
use war3::render::splat_draw::SplatColorInputs;
use war3::render::splat_host::{
    viewport_bounds, BlockVisibility, DeformationContainer, SplatHostChannels, SplatHostEvent,
    TerrainSplatStrip, BLOCK_STALE_THRESHOLD, DEFORM_KEYS, DEFORM_KEY_FNS, DT_WORLD_BITS,
    GATE_CTOR, UI_PRESENT_CTOR,
};
use war3::render::terrain_cliff_fallback::vertex_fill::{TerrainCorner, TerrainGrid};
use war3::render::terrain_normal::{
    cliff_corner_addendum, corner_char, corner_kind, corner_s_type, full_z_at, z_at_mask,
    CornerRecordLoad, DeformationGate,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const SUMMARY_HOST: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0300-splat-host-ev-static.txt"
);
const SUMMARY_HEIGHT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0300-splat-height-ev.txt"
);
const SUMMARY_HEIGHT2: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0300-splat-height-ev2.txt"
);
/// 摘要 sha256（LF 归一；任务记录双跑同哈希登记值）。
const SHA_HOST: &str = "b1b8ca3e96b0161c94697f6d2f68a063a7f5e8acc8cd742275401f8f2f281a86";
const SHA_HEIGHT: &str = "a47a0bc745045f5ee8d00e1dd4848c69937ef1197867ee4dbde81c019e8f2d48";
const SHA_HEIGHT2: &str = "63f90680c96bc7e04bda45222667dd02cf555ad15b4aff3afd3e5ec85d218608";
/// 游戏目标身份（摘要首行钉）。
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
/// 角型链层号上限（ctx+0xf0 写方沿留＝声明入参；基线四图钳制恒不触发，
/// 勘误 §F①——bin/terrain.rs `LAYER_CAP_DECLARED` 同值）。
const LAYER_CAP: u8 = 15;

// ─────────────────────────
// 摘要解析小工具
// ─────────────────────────

fn read_summary(path: &str) -> String {
    let raw = std::fs::read(path).unwrap_or_else(|e| panic!("摘要读入失败 {path}: {e}"));
    let normalized: Vec<u8> = raw
        .iter()
        .enumerate()
        .flat_map(|(i, &b)| {
            if b == b'\r' && raw.get(i + 1) == Some(&b'\n') {
                None
            } else {
                Some(b)
            }
        })
        .collect();
    let got = hex(&sha256(&normalized));
    let pinned = match path {
        p if p == SUMMARY_HOST => SHA_HOST,
        p if p == SUMMARY_HEIGHT => SHA_HEIGHT,
        _ => SHA_HEIGHT2,
    };
    assert_eq!(
        got, pinned,
        "{path}: LF 归一 sha256 漂移（{got} ≠ {pinned}）"
    );
    String::from_utf8(raw).unwrap_or_else(|e| panic!("摘要非 UTF-8 {path}: {e}"))
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 含 `needle` 的首行（带 `[PASS]`/`[VEC]`/`#` 前缀定位）。
fn line_with<'a>(text: &'a str, needle: &str) -> &'a str {
    text.lines()
        .find(|l| l.contains(needle))
        .unwrap_or_else(|| panic!("摘要缺行：{needle}"))
}

/// 含 `needle` 的**全部**行（`[VEC]` 表复读）。
fn lines_with<'a>(text: &'a str, needle: &str) -> Vec<&'a str> {
    let out: Vec<&str> = text.lines().filter(|l| l.contains(needle)).collect();
    assert!(!out.is_empty(), "摘要缺行：{needle}");
    out
}

/// 行内 `key=值` 浮点抽取（f64 解析；摘要值为十进制字面）。
fn f64_after(line: &str, key: &str) -> f64 {
    let pos = line
        .find(key)
        .unwrap_or_else(|| panic!("行缺 {key}: {line}"));
    let rest = &line[pos + key.len()..];
    let end = rest
        .find(|c: char| {
            !(c.is_ascii_digit() || c == '.' || c == '-' || c == '+' || c == 'e' || c == 'E')
        })
        .unwrap_or(rest.len());
    rest[..end]
        .parse()
        .unwrap_or_else(|e| panic!("{key} 解析失败: {e} @ {line}"))
}

/// 行内 `key=值` 整数抽取（u64；前缀匹配避免同前缀键误取）。
fn u64_after(line: &str, key: &str) -> u64 {
    let pos = line
        .find(key)
        .unwrap_or_else(|| panic!("行缺 {key}: {line}"));
    let rest = &line[pos + key.len()..];
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    rest[..end]
        .parse()
        .unwrap_or_else(|e| panic!("{key} 解析失败: {e} @ {line}"))
}

/// `{k: v, ...}` 浮点字典抽取（摘要 B3/C4/C5 行）。
fn dict_f64(line: &str) -> Vec<(u32, f64)> {
    let open = line.find('{').unwrap_or_else(|| panic!("行缺字典: {line}"));
    let close = line[open..]
        .find('}')
        .unwrap_or_else(|| panic!("字典未闭合: {line}"))
        + open;
    let body = &line[open + 1..close];
    body.split(',')
        .filter(|s| !s.trim().is_empty())
        .map(|pair| {
            let (k, v) = pair
                .split_once(':')
                .unwrap_or_else(|| panic!("字典项坏: {pair}"));
            (
                k.trim().parse().unwrap_or_else(|e| panic!("键坏 {k}: {e}")),
                v.trim().parse().unwrap_or_else(|e| panic!("值坏 {v}: {e}")),
            )
        })
        .collect()
}

// ─────────────────────────
// 四图容器（内存态；身份沿 mapload_e0212 登记集）
// ─────────────────────────

/// 摘要 F 段图 token →（外层 MPQ, 档内图路径）；`None`=testdata 磁盘直读。
const MAP_SOURCES: [(&str, Option<(&str, &str)>); 4] = [
    (
        "roc-melee-2p-BootyBay",
        Some(("war3.mpq", "(2)BootyBay.w3m")),
    ),
    (
        "tft-melee-4p-LostTemple",
        Some(("War3x.mpq", "(4)LostTemple.w3x")),
    ),
    (
        "tft-melee-6p-GnollWood",
        Some(("War3x.mpq", "(6)GnollWood.w3x")),
    ),
    ("custom-DotA683d", None),
];

/// 图容器字节（磁盘直读或外层 MPQ 按名提取；内存态，资产不入库）。
fn container_bytes(source: Option<(&str, &str)>) -> Vec<u8> {
    match source {
        None => {
            let p = Path::new(CORPUS).join("../DotA v6.83d.w3x");
            assert!(p.exists(), "缺基准语料 DotA v6.83d.w3x");
            std::fs::read(&p).expect("DotA 容器读取")
        }
        Some((mpq_name, inner)) => {
            let p = Path::new(CORPUS).join(mpq_name);
            assert!(p.exists(), "缺基准语料 {mpq_name}");
            let mut archive =
                Archive::open(&p).unwrap_or_else(|e| panic!("{mpq_name} 打开失败: {e}"));
            let crypt = CryptTable::new();
            archive
                .read_file(&crypt, inner.as_bytes())
                .unwrap_or_else(|e| panic!("{mpq_name}/{inner} 提取失败: {e}"))
        }
    }
}

/// `war3map.w3e` 字节（临时容器落盘→MapArchive 提取；容器身份由摘要 F 段
/// 尺寸等式＋mapload_e0212 登记集背书，本套件不重复容器哈希钉）。
fn w3e_bytes(token: &str) -> Vec<u8> {
    let source = MAP_SOURCES
        .iter()
        .find(|(t, _)| *t == token)
        .unwrap_or_else(|| panic!("未知图 token {token}"))
        .1;
    let blob = container_bytes(source);
    let tmp = std::env::temp_dir().join(format!("render_splat_e0300_{token}.tmp"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let mut map = mapload::MapArchive::open(&tmp)
        .unwrap_or_else(|e| panic!("{token}: MapArchive 打开失败: {e}"));
    let bytes = map
        .read(b"war3map.w3e")
        .unwrap_or_else(|e| panic!("{token}: war3map.w3e 读取失败: {e}"));
    let _ = std::fs::remove_file(&tmp);
    bytes
}

/// 解析图 w3e＋摘要 F 段锚行（F1/F3/F4/F5/F7 各一行）。
struct MapAnchor {
    terrain: war3::mapload::w3e::W3eTerrain,
    f3: String,
    f4: String,
    f5: String,
    f7: String,
}

fn load_map(token: &str) -> MapAnchor {
    let host = read_summary(SUMMARY_HOST);
    let bytes = w3e_bytes(token);
    let terrain =
        parse_w3e_terrain(&bytes).unwrap_or_else(|e| panic!("{token}: w3e 解析失败 {e:?}"));
    let f3 = line_with(&host, &format!("{token} x==col*128+centerX")).to_string();
    let f4 = line_with(&host, &format!("{token} FUN_6f729920 反解")).to_string();
    let f5 = line_with(&host, &format!("{token} z=h14*0.25−2048")).to_string();
    let f7 = line_with(&host, &format!("{token} 块划分")).to_string();
    MapAnchor {
        terrain,
        f3,
        f4,
        f5,
        f7,
    }
}

// ─────────────────────────
// T0 摘要钉
// ─────────────────────────

#[test]
fn t0_summary_pins() {
    let host = read_summary(SUMMARY_HOST);
    let height = read_summary(SUMMARY_HEIGHT);
    let height2 = read_summary(SUMMARY_HEIGHT2);
    // Game.dll 身份（三摘要首行同钉）。
    for (name, text) in [("host", &host), ("height", &height), ("height2", &height2)] {
        let l = line_with(text, "Game.dll sha256 基准一致");
        assert!(
            l.contains(GAME_DLL_SHA256),
            "{name}: Game.dll 身份行不符: {l}"
        );
    }
    // 检查计数行（host 尾行形＝`-- PASS=67 FAIL=0`，height/height2＝`# 汇总`）。
    assert!(line_with(&host, "-- PASS=67 FAIL=0").contains("PASS=67"));
    assert!(line_with(&height, "# 汇总 PASS=38 FAIL=0").contains("PASS=38"));
    assert!(line_with(&height2, "# 汇总 PASS=52 FAIL=0").contains("PASS=52"));
    // 帧宿主两站锚（host A2：恰 2 站）与定步门/定步 dt（height D1/D2）。
    let a2 = line_with(&host, "A2 FUN_6f368480 两站");
    assert!(
        a2.contains("0x6f368837") && a2.contains("0x6f368892"),
        "A2 两站: {a2}"
    );
    let d1 = line_with(&height, "D1 第一站门");
    assert!(d1.contains("83be8c03000000"), "D1 门字节: {d1}");
    let d2 = line_with(&height, "D2 第一站 dt");
    assert!(d2.contains("0x40a00000"), "D2 定步位型: {d2}");
    // 五体链（host B1–B4）。
    let b3 = line_with(&host, "B3 FUN_6f6eed60");
    assert!(b3.contains("ext=(256.0,256.0)"), "B3 外扩: {b3}");
    let b4 = line_with(&host, "B4 FUN_6f7417c0 区拷");
    assert!(
        b4.contains("0x7417c0") || b4.contains("6f7417c0"),
        "B4 区拷: {b4}"
    );
    // 真记录读数（height2 D8：rec[0xc]=0x02 勘误真式）。
    let d8 = line_with(&height2, "D8 DotA tile[11314]");
    assert!(d8.contains("rec[0xc]=0x02"), "D8 真式: {d8}");
    assert!(d8.contains("mask1=977.25"), "D8 运行期 mask1: {d8}");
}

// ─────────────────────────
// mask 三路（增补十七 §B；合成单角；产品承载运行期域）
// ─────────────────────────

/// 合成单角记录（h14=8192 ⇒ 基面 0.0；byte10 低半字节可调；rec[0xc] bit1 可调）。
fn synth_record(nibble: u8, cliff_bit: bool) -> CornerRecordLoad {
    let short_a: u16 = 8192; // h14=8192
    let rec0 = ((0u32) << 23) | ((0u32) << 14) | u32::from(short_a & 0x3fff);
    CornerRecordLoad {
        rec0,
        rec1: 0,
        byte8: 0,
        byte9: 0,
        byte10: nibble,
        flags12: u16::from(cliff_bit) * 0x2,
    }
}

#[test]
fn b3_runtime_mask_paths() {
    let height = read_summary(SUMMARY_HEIGHT);
    // 摘要 B3 行：运行期域（cell=−256）h14=8192/byte10=0 六 mask 读数。
    let l = line_with(&height, "B3 运行期域");
    let pinned = dict_f64(l);
    assert_eq!(pinned.len(), 6, "B3 六 mask: {l}");
    let rec = synth_record(0, false);
    let records = [rec];
    let gate = DeformationGate::ABSENT;
    for (mask, want) in pinned {
        let got = z_at_mask(&records, 1, 0, LAYER_CAP, mask, &gate);
        assert_eq!(
            got, want as f32,
            "B3 mask{mask}：产品 {got} ≠ 摘要 {want}（运行期域）"
        );
    }
    // 缺席语义（增补十七 §A 裁定）：常数项 −256.0 整项属 mask&1 路。
    assert_eq!(
        full_z_at(&records, 1, 0, LAYER_CAP),
        -256.0,
        "mask7≡full_z_at"
    );
}

#[test]
fn b2_uninit_rows_domain_conversion() {
    let height = read_summary(SUMMARY_HEIGHT);
    // 摘要 B2 三行＝未初始化域（DAT=0）mask1 读数；产品运行期域＝B2 值 −256
    // （常数项位差＝裁定③态 −256.0 − 未装载 0.0，机械换算非手抄）。
    for nib in [1u8, 9, 15] {
        let needle = format!("低半字节={nib}：");
        let l = line_with(&height, &needle);
        let z1_uninit = f64_after(l, "z1=");
        let rec = synth_record(nib, false);
        let records = [rec];
        let got = z_at_mask(&records, 1, 0, LAYER_CAP, 1, &DeformationGate::ABSENT);
        let want = z1_uninit - 256.0;
        assert_eq!(
            got, want as f32,
            "B2 nib{nib}：运行期 {got} ≠ {z1_uninit}−256（mask0 恒 0.0 域沿留）"
        );
        let m0 = z_at_mask(&records, 1, 0, LAYER_CAP, 0, &DeformationGate::ABSENT);
        assert_eq!(m0, 0.0, "B2 nib{nib}: mask0 恒基面");
    }
}

#[test]
fn b45_empty_set_bit2_and_cliff_gate() {
    let height = read_summary(SUMMARY_HEIGHT);
    // B5 前三态（NULL/field_1c=0/计数 0）＝空集形态恒 0.0——产品 bit2 只按空集。
    let l = line_with(&height, "B5 mask4 容器门");
    assert!(
        l.contains("NULL→0.0") && l.contains("[+0x1c]=0→0.0") && l.contains("计数 0→0.0"),
        "B5 三态: {l}"
    );
    let rec = synth_record(0, false);
    let records = [rec];
    let absent = z_at_mask(&records, 1, 0, LAYER_CAP, 4, &DeformationGate::ABSENT);
    assert_eq!(absent, 0.0, "B5 NULL 态");
    let zero_1c = z_at_mask(
        &records,
        1,
        0,
        LAYER_CAP,
        4,
        &DeformationGate {
            present: true,
            field_1c: 0,
            entry_count: 3,
        },
    );
    assert_eq!(zero_1c, 0.0, "B5 [+0x1c]=0 态");
    let zero_cnt = z_at_mask(
        &records,
        1,
        0,
        LAYER_CAP,
        4,
        &DeformationGate {
            present: true,
            field_1c: 2,
            entry_count: 0,
        },
    );
    assert_eq!(zero_cnt, 0.0, "B5 计数 0 态");
    // B4：rec[0xc] bit1=0 ⇒ mask2 不进角型链（'A' 档加成 0）。
    let l4 = line_with(&height, "B4 rec[0xc] bit1=0");
    assert!(l4.contains("z=0.0"), "B4: {l4}");
    let m2 = z_at_mask(&records, 1, 0, LAYER_CAP, 2, &DeformationGate::ABSENT);
    assert_eq!(m2, 0.0, "B4 非 cliff 角加成 0");
    // B6 三路合成行＝非空容器域读数（−255.0）——沿留不承载，仅复读钉。
    let l6 = line_with(&height, "B6 三路合成");
    let b6 = f64_after(l6, "z=");
    assert_eq!(b6, -255.0, "B6 摘要行（非空域沿留）");
}

#[test]
#[should_panic(expected = "bit2 非空形变容器域沿留")]
fn b56_nonempty_container_contract_violation() {
    // 非空容器域（B5 第四态 +1.0／B6 −255.0）＝产品显式违例不静默零。
    let rec = synth_record(0, false);
    let records = [rec];
    z_at_mask(
        &records,
        1,
        0,
        LAYER_CAP,
        4,
        &DeformationGate {
            present: true,
            field_1c: 1,
            entry_count: 1,
        },
    );
}

// ─────────────────────────
// 形变容器三面（增补十七 §B-3／正名 E0300-ERRATA §5）
// ─────────────────────────

#[test]
fn b3_deformation_container_faces() {
    let height = read_summary(SUMMARY_HEIGHT);
    // 摘要行复读：惰建 8 调用站＋注册表四键（height B 段§B-3 在档锚 → host 摘要
    // 无此段，改读 height 行「四键」与「惰建」存在性）。
    let _ = line_with(&height, "E1 产品已有可复用原语");
    // 惰建：on==0 ⇒ 直返既有（未建＝false）；已存在 ⇒ true；否则建。
    let mut slot: Option<DeformationContainer> = None;
    assert!(
        !DeformationContainer::lazy_create(&mut slot, false),
        "on=0 未建"
    );
    assert!(slot.is_none(), "on=0 不建槽");
    assert!(
        DeformationContainer::lazy_create(&mut slot, true),
        "惰建成功"
    );
    let c = slot.as_ref().expect("槽在场");
    assert!(c.gate_open() == false, "ctor [+0x1c]=0 ⇒ 门关（B5 第二态）");
    assert!(
        DeformationContainer::lazy_create(&mut slot, true),
        "已存在直返"
    );
    assert_eq!(slot.as_ref().expect("同一槽").registry.len(), 0, "不重复建");
    // 注册：查重（FUN_6f722aa0 返 −1 才追加）。
    let mut c = DeformationContainer::new();
    for (k, f) in DEFORM_KEYS.iter().zip(DEFORM_KEY_FNS.iter()) {
        assert!(c.register(*k, *f), "首注 {k:#x}");
    }
    for (k, f) in DEFORM_KEYS.iter().zip(DEFORM_KEY_FNS.iter()) {
        assert!(!c.register(*k, *f + 1), "查重拒绝 {k:#x}");
    }
    assert_eq!(c.registry.len(), 4, "四键恰 4 条目");
    assert_eq!(
        c.registry,
        DEFORM_KEYS
            .iter()
            .copied()
            .zip(DEFORM_KEY_FNS.iter().copied())
            .collect::<Vec<_>>(),
        "注册表条目 {{key,fnptr}} 序（FUN_6f76da70 连注序）"
    );
    // register_default_four＝同一注册面单一源。
    let mut c2 = DeformationContainer::new();
    c2.register_default_four();
    assert_eq!(c, c2, "register_default_four ≡ 逐键 register");
    // 门与清理。
    assert!(!c.gate_open(), "ctor 域门关");
    c.field_1c = 7;
    assert!(c.gate_open(), "[+0x1c]>0 ⇒ 门开（非空域沿留面）");
    DeformationContainer::teardown(&mut slot);
    assert!(slot.is_none(), "FUN_6f721020@0x6f72108f 释放面");
}

// ─────────────────────────
// 帧宿主两站（增补十六 §A／增补十七 §D）
// ─────────────────────────

#[test]
fn d_channels_ctor_and_gate_setters() {
    let height = read_summary(SUMMARY_HEIGHT);
    // ctor 初态（D7 构造清零 + 增补十八 §C ctor +0x330 置 1）。
    let ch = SplatHostChannels::new();
    assert_eq!(ch.fixed_gate_38c, GATE_CTOR, "ctor 门清 0（0x6f35f35d）");
    assert_eq!(
        ch.ui_present_330, UI_PRESENT_CTOR,
        "ctor +0x330 置 1（0x6f35f291）"
    );
    assert_eq!(ch.idle_dt_238, 0.0);
    // [wf+0x238] 累加（D5：FUN_6f361830 addss 形）。
    let mut ch = SplatHostChannels::new();
    ch.idle_tick(0.25);
    ch.idle_tick(0.5);
    assert_eq!(ch.idle_dt_238, 0.75, "addss 累加（摘要 D5）");
    // 置位站乙（D9/D10/D11）：[wf+0x328]=值 且 [wf+0x38c]=1；甲不可达不建模。
    let d10 = line_with(&height, "D10 置位站乙调用面");
    assert!(
        d10.contains("0x6f3a06f4") && d10.contains("0x6f3a73e7"),
        "D10: {d10}"
    );
    ch.replay_panel_set(9);
    assert_eq!(ch.fixed_gate_38c, 1, "置位站乙 [wf+0x38c]=1");
    assert_eq!(ch.replay_slot_328, 9, "[wf+0x328]=值");
    let d12 = line_with(&height, "D12 置位站甲");
    assert!(d12.contains("refs=0"), "甲零引用（不得当来源）: {d12}");
    // 分治钉（D13/A6）：精灵通道不进叠层。
    ch.sprite_dt_23c = 1.5;
    let dt = ch.frame_head_sprite_pass();
    assert_eq!(dt, 1.5, "帧头取出（0x6f3684af）");
    assert_eq!(ch.sprite_dt_23c, 0.0, "清零（0x6f3684ce）");
    assert_eq!(ch.sprite_clock_390, 1.5, "累入 [+0x390]（精灵域）");
    assert_eq!(ch.idle_dt_238, 0.75, "精灵通道不动 [wf+0x238]");
}

#[test]
fn d_update_station_sequence_gate_paths() {
    // 门关路径：站 1 整段跳（D1 je 0x6f36883c）→站 2 无条件（dt=[wf+0x238]）→帧尾清零。
    let mut strip = TerrainSplatStrip::new(0, 0);
    strip.channels.idle_tick(0.5);
    let journal = strip.update(None, None).to_vec();
    assert_eq!(journal[0], SplatHostEvent::Station1GateClosed, "门关首事件");
    assert!(
        !journal.contains(&SplatHostEvent::Station1Advanced {
            dt_bits: DT_WORLD_BITS
        }),
        "门关无站 1"
    );
    let pos2 = journal
        .iter()
        .position(|e| {
            *e == SplatHostEvent::Station2Advanced {
                dt_bits: 0.5f32.to_bits(),
            }
        })
        .expect("站 2 事件（dt 位型=[wf+0x238] 读数）");
    let pos_clear = journal
        .iter()
        .position(|e| *e == SplatHostEvent::FrameTailIdleClear)
        .expect("帧尾清零");
    assert!(
        pos2 < pos_clear,
        "站 2 先于帧尾清零（0x6f368892 < 0x6f368a51）"
    );
    assert_eq!(
        strip.channels.idle_dt_238, 0.0,
        "帧尾 [wf+0x238]=0（主支建模）"
    );
    // 汇合点与门清面（ui_present=1 ⇒ 每帧必调；门关→cleared=false）。
    assert!(
        journal.contains(&SplatHostEvent::ConfluenceStation),
        "0x6f36883c"
    );
    assert!(
        journal.contains(&SplatHostEvent::GateClearFace {
            cleared: false,
            enumerated: true
        }),
        "门清面每帧必调（增补十八 §C），门关不清"
    );
    // 门开路径：视域缺席登记＋站 1 dt=5.0f 字面量＋门开被清（0x6f369123 无条件）。
    let mut strip = TerrainSplatStrip::new(0, 0);
    strip.channels.replay_panel_set(4);
    let journal = strip.update(None, None).to_vec();
    assert!(
        journal.contains(&SplatHostEvent::ViewportRebuildSkippedNoCamera),
        "无相机＝不调（增补十六 §4）"
    );
    assert!(
        journal.contains(&SplatHostEvent::Station1Advanced {
            dt_bits: DT_WORLD_BITS
        }),
        "站 1 dt=0x40a00000 字面量（D2）"
    );
    assert!(
        journal.contains(&SplatHostEvent::GateClearFace {
            cleared: true,
            enumerated: true
        }),
        "门开被无条件清（勘误：门开支内无条件）"
    );
    assert_eq!(strip.channels.fixed_gate_38c, 0, "一帧即清（每帧必调面）");
    assert!(
        journal.contains(&SplatHostEvent::Station2Advanced {
            dt_bits: 0.0f32.to_bits()
        }),
        "站 2 无条件（门开/门关都走；dt=通道现值）"
    );
    assert_eq!(
        strip.channels.replay_slot_328, 4,
        "[wf+0x328] 值不被帧体改写"
    );
}

#[test]
fn d_update_camera_and_walker_faces() {
    // 相机在场：两站前视域重装各一次（0x6f36881e 门控／0x6f368859 无条件）。
    let mut strip = TerrainSplatStrip::new(0, 0);
    strip.channels.replay_panel_set(1);
    let pts = [[0.0, 0.0], [512.0, 512.0]];
    let journal = strip.update(None, Some(&pts)).to_vec();
    assert!(
        journal.contains(&SplatHostEvent::Station1ViewportRebuild),
        "站 1 前视域重装"
    );
    assert!(
        journal.contains(&SplatHostEvent::Station2ViewportRebuild),
        "站 2 前视域重装（无条件）"
    );
    let region = strip.region.expect("视域区在场");
    assert_eq!(region.view.x0, -256.0, "min−256（B3）");
    assert_eq!(region.view.x1, 512.0 + 256.0, "max+256（B3）");
    // 无相机：两登记事件（增补十六 §4「无相机＝不调」）。
    let mut strip = TerrainSplatStrip::new(0, 0);
    strip.channels.replay_panel_set(1);
    let journal = strip.update(None, None).to_vec();
    assert_eq!(
        journal
            .iter()
            .filter(|e| **e == SplatHostEvent::ViewportRebuildSkippedNoCamera)
            .count(),
        2,
        "门开支站 1＋站 2 各一登记"
    );
    // walker/camera 双缺席：走查器站跳过登记（[terrain+0x838] 未装载）。
    assert!(
        journal.contains(&SplatHostEvent::WalkerSkippedNoRegion),
        "走查器站跳过（FUN_6f7414b0 实参缺席）"
    );
}

#[test]
fn b3_viewport_bounds_minmax() {
    // FUN_6f6eed60 语义：±inf 初值逐点 min/max＋各轴 −256/+256 外扩（摘要 B3）。
    let v = viewport_bounds(&[[0.0, 0.0], [100.0, -40.0]]);
    assert_eq!((v.x0, v.y0, v.x1, v.y1), (-256.0, -296.0, 356.0, 256.0));
    let v = viewport_bounds(&[]);
    assert_eq!(
        (v.x0, v.y1),
        (f32::INFINITY - 256.0, f32::NEG_INFINITY + 256.0),
        "空点集＝±inf 初值外扩（0x6f951e30/0x6f98e014）"
    );
}

#[test]
fn b5_block_visibility_pass() {
    // FUN_6f721b70 调用序承载：AABB 命中清 bit0＋视锥命中置 bit0/压表＋逐块自增。
    let mut blocks = BlockVisibility::new(2, 1);
    let view = viewport_bounds(&[[0.0, 0.0], [1024.0, 512.0]]);
    let bounds = |b: u32| {
        if b == 0 {
            (0.0, 0.0, 512.0, 512.0)
        } else {
            (512.0, 0.0, 1024.0, 512.0)
        }
    };
    let frustum = |b: u32| b == 0; // 仅块 0 过视锥
    blocks.run_pass(&view, &bounds, &frustum);
    assert_eq!(
        blocks.vis,
        [1, 0],
        "块 0 视锥置位；块 1 AABB 命中清位后视锥关"
    );
    assert_eq!(blocks.visible_list, [0], "可见表 [edi+0x10c]");
    assert_eq!(blocks.counter, 2, "[+0x940] 逐块自增");
    assert!(blocks.is_visible(0) && !blocks.is_visible(1));
    // 陈旧谓词（[+0x940]−[+0x50]>0xc8；阈值锚）。
    assert_eq!(BLOCK_STALE_THRESHOLD, 0xc8);
    assert!(!blocks.stale(1), "counter−stamp=2 ≤ 0xc8");
    blocks.stamp[1] = blocks.counter.wrapping_sub(BLOCK_STALE_THRESHOLD + 1);
    assert!(blocks.stale(1), "counter−stamp=0xc9 > 0xc8");
}

// ─────────────────────────
// 四基线图真档锚（摘要 F1–F7×增补十六 §E；真装载器真式记录）
// ─────────────────────────

/// 摘要 F4 行的 `x[a,b] y[c,d]` 反解四值。
fn f4_spans(line: &str) -> (f64, f64, f64, f64) {
    let xs = line.find("x[").expect("F4 x span");
    let xend = line[xs..].find(']').expect("F4 x 闭") + xs;
    let ys = line[xend..].find("y[").expect("F4 y span") + xend;
    let yend = line[ys..].find(']').expect("F4 y 闭") + ys;
    let parse_span = |s: &str| -> (f64, f64) {
        let inner = &s[2..s.len() - 1];
        let (a, b) = inner.split_once(',').expect("span 逗号");
        (
            a.trim().parse().expect("span a"),
            b.trim().parse().expect("span b"),
        )
    };
    let (x0, x1) = parse_span(&line[xs..=xend]);
    let (y0, y1) = parse_span(&line[ys..=yend]);
    (x0, x1, y0, y1)
}

/// 摘要 F5 行的 `z=[a,b]` 值域。
fn f5_z_domain(line: &str) -> (f64, f64) {
    let zs = line.find("z=[").expect("F5 z span");
    let zend = line[zs..].find(']').expect("F5 z 闭") + zs;
    let inner = &line[zs + 3..zend]; // 跳过 `z=[`
    let (a, b) = inner.split_once(',').expect("z 逗号");
    (
        a.trim().parse().expect("z a"),
        b.trim().parse().expect("z b"),
    )
}

#[test]
fn f_four_map_grid_anchors() {
    let host = read_summary(SUMMARY_HOST);
    for (token, _) in MAP_SOURCES {
        let m = load_map(token);
        let data = &m.terrain;
        // F1：尺寸等式＋w/h 自洽（tiles_off + 7*w*h == consumed）。
        let f1 = line_with(&host, &format!("{token} w3e ver=11 尺寸等式"));
        let w = u64_after(f1, " w=");
        let h = u64_after(f1, " h=");
        assert_eq!(data.version, 11, "{token}: ver");
        assert_eq!(data.width as u64, w, "{token}: 宽");
        assert_eq!(data.height as u64, h, "{token}: 高");
        assert!(data.v11_size_equation(), "{token}: 尺寸等式（F1）");
        assert_eq!(
            data.tiles.len(),
            (w * h) as usize,
            "{token}: 角记录数（F2）"
        );
        // F3：centerX/centerY＝w3e 头两 f32（tail10 位型直读）。
        let center = line_with(&m.f3, "center=(");
        let cs = center.find("center=(").unwrap();
        let ce = center[cs..].find(')').unwrap() + cs;
        let inner = &center[cs + 8..ce];
        let (cx, cy) = inner.split_once(',').expect("center 逗号");
        let cx: f32 = cx.trim().parse().expect("centerX");
        let cy: f32 = cy.trim().parse().expect("centerY");
        let (a, b) = data.tail10.expect("v11 原点双字在场");
        assert_eq!(
            f32::from_bits(a),
            cx,
            "{token}: x_min==头 f32 #1（FUN_6f729920 同值）"
        );
        assert_eq!(f32::from_bits(b), cy, "{token}: y_min==头 f32 #2");
        // F4：反解跨度恰 128*(w−1)/128*(h−1)。
        let (x0, x1, y0, y1) = f4_spans(&m.f4);
        assert_eq!(x1 - x0, 128.0 * (w - 1) as f64, "{token}: x 跨度");
        assert_eq!(y1 - y0, 128.0 * (h - 1) as f64, "{token}: y 跨度");
        assert_eq!(x0, cx as f64, "{token}: x_min==centerX");
        assert_eq!(y0, cy as f64, "{token}: y_min==centerY");
        // F5：基面 z 域（真记录 decode_z 与摘要同域）。
        let (zmin, zmax) = f5_z_domain(&m.f5);
        let (mut bz_min, mut bz_max) = (f64::INFINITY, f64::NEG_INFINITY);
        let mut n_ok = 0u64;
        for (i, t) in data.tiles.iter().enumerate() {
            let rec = CornerRecordLoad::from_w3e(i as u32, data.width, t, (cx, cy));
            let base = rec.decode_z();
            // 逐角位式（D7：mask0 == (h14|0x22c000)<<9 位式）。
            let expect = f32::from(t.ground14()) * 0.25 - 2048.0;
            assert_eq!(base, expect, "{token}: tile[{i}] 基面位式反例");
            bz_min = bz_min.min(f64::from(base));
            bz_max = bz_max.max(f64::from(base));
            n_ok += 1;
        }
        assert_eq!(bz_min, zmin, "{token}: z 域下缘");
        assert_eq!(bz_max, zmax, "{token}: z 域上缘");
        assert_eq!(n_ok, w * h, "{token}: 全角覆盖（F2 反例=0 同面）");
        // F7：块划分 (w−1)>>2 × (h−1)>>2。
        let bcols = u64_after(&m.f7, "块列=");
        let brows = u64_after(&m.f7, " 块行=");
        assert_eq!(bcols, (w - 1) >> 2, "{token}: 块列");
        assert_eq!(brows, (h - 1) >> 2, "{token}: 块行");
        // F6：单元四顶点整数表（0x6fa583c4/0x6fa583d4）与产品角索引同式。
        let f6 = line_with(&host, &format!("{token} 单元四顶点偏移"));
        assert!(
            f6.contains("dx=[0, 1, 0, 1]") && f6.contains("dy=[0, 0, 1, 1]"),
            "F6: {f6}"
        );
        let grid = TerrainGrid::from_corner_records(
            data.width,
            data.height,
            cx,
            cy,
            &data
                .tiles
                .iter()
                .enumerate()
                .map(|(i, t)| CornerRecordLoad::from_w3e(i as u32, data.width, t, (cx, cy)))
                .collect::<Vec<_>>(),
            LAYER_CAP,
        );
        assert_eq!(grid.cols, (w - 1) as u32, "{token}: 桥 cols=[+0xb4]");
        assert_eq!(grid.rows, (h - 1) as u32, "{token}: 桥 rows=[+0xb8]");
        assert_eq!(grid.x_min, cx, "{token}: 桥 x_min==头 f32");
        assert_eq!(grid.y_min, cy, "{token}: 桥 y_min==头 f32");
        assert_eq!(grid.corners.len(), (w * h) as usize, "{token}: 桥角数");
        // 角索引 (cols+1)*row+col == 引擎 (row+dy)*w+(col+dx)（增补十六 §D 同式钉）。
        let w_us = w as usize;
        let at = grid.corner(0, 0) as *const TerrainCorner as usize;
        for (row, col) in [(0usize, 1usize), (1usize, 0usize), (1usize, 1usize)] {
            let p = grid.corner(row as i32, col as i32) as *const TerrainCorner as usize;
            assert_eq!(
                (p - at) / std::mem::size_of::<TerrainCorner>(),
                row * w_us + col,
                "{token}: 角索引线性式"
            );
        }
    }
}

// ─────────────────────────
// DotA 真档真命（摘要 C1–C6／D8；tile[11314] 与九 [VEC] 行）
// ─────────────────────────

#[test]
fn c_dota_truth_corner_11314() {
    let height = read_summary(SUMMARY_HEIGHT);
    let height2 = read_summary(SUMMARY_HEIGHT2);
    let m = load_map("custom-DotA683d");
    let data = &m.terrain;
    let (a, b) = data.tail10.expect("v11 原点");
    let origin = (f32::from_bits(a), f32::from_bits(b));
    let records: Vec<CornerRecordLoad> = data
        .tiles
        .iter()
        .enumerate()
        .map(|(i, t)| CornerRecordLoad::from_w3e(i as u32, data.width, t, origin))
        .collect();
    let w = data.width as usize;
    assert_eq!(records.len(), 16641, "C2: 角记录数 n=16641");
    assert_eq!(
        u64_after(line_with(&height, "C1 DotA w3e"), "off="),
        data.tiles_offset as u64
    );
    // C3/D8：tile[11314]（r87,c91）——sa=0x2145 h14=8517 byte10=25(nib 9) rec[0xc]=0x02。
    let idx = 87 * w + 91;
    assert_eq!(idx, 11314);
    let rec = &records[idx];
    assert_eq!(
        u64_after(line_with(&height2, "D8 DotA tile[11314]"), "rec[9]="),
        12
    );
    assert_eq!(
        u64_after(line_with(&height2, "D8 DotA tile[11314]"), "rec[10]="),
        25
    );
    assert_eq!(rec.byte10, 25, "byte10=25（nib 9）");
    assert_eq!(rec.flags12, 0x02, "rec[0xc]=0x02（勘误真式——无 0xF0 基底）");
    assert_eq!(rec.decode_z(), 81.25, "基面 mask0=81.25（h14=8517）");
    // C5 运行期域：mask1=mask7=977.25（81.25+9×128−256）；mask2=mask4=81.25。
    let l5 = line_with(&height, "C5 运行期域");
    let c5 = dict_f64(l5);
    let gate = DeformationGate::ABSENT;
    for (mask, want) in c5 {
        let got = z_at_mask(&records, w, idx, LAYER_CAP, mask, &gate);
        assert_eq!(got, want as f32, "C5 mask{mask}：{got} ≠ {want}");
    }
    // C3 字符/型/子型/加成。
    let cap = LAYER_CAP;
    assert_eq!(corner_char(&records, w, 91, 87, cap), b'S', "C3 字符='S'");
    assert_eq!(corner_kind(&records, w, 91, 87, cap), 2, "C3 kind=2");
    assert_eq!(corner_s_type(&records, w, 91, 87, cap), -1, "C3 S 子型=−1");
    assert_eq!(
        cliff_corner_addendum(&records, w, 91, 87, cap, false),
        0.0,
        "C3 cliff 加成=0.0（真档反例：rec[3]&2 置位但加成零）"
    );
    // C6 九向量行（[VEC]）：z0／mask2 加成／z7 全机械重算对拍。
    for v in lines_with(&height, "[VEC]") {
        let tile = u64_after(v, "tile=") as usize;
        let rs = v.find("(r").expect("VEC r") + 2;
        let rend = v[rs..].find(',').expect("VEC r 逗号") + rs;
        let r: usize = v[rs..rend].parse().expect("VEC r");
        let cs = rend + 2; // 跳过 `,c`
        let cend = v[cs..].find(')').expect("VEC c 闭") + cs;
        let c: usize = v[cs..cend].parse().expect("VEC c");
        let z0 = f64_after(v, "z0=");
        let add = f64_after(v, "加成=");
        let z7 = f64_after(v, "z7=");
        let i = r * w + c;
        assert_eq!(i, tile, "[VEC] 行内 (r,c) 与 tile 一致: {v}");
        let got_z0 = z_at_mask(&records, w, i, LAYER_CAP, 0, &gate);
        assert_eq!(got_z0, z0 as f32, "[VEC] z0 @ tile{tile}: {v}");
        let got_add = cliff_corner_addendum(&records, w, c, r, LAYER_CAP, false);
        assert_eq!(got_add, add as f32, "[VEC] mask2 加成 @ tile{tile}: {v}");
        let got_z7 = z_at_mask(&records, w, i, LAYER_CAP, 7, &gate);
        assert_eq!(got_z7, z7 as f32, "[VEC] z7 @ tile{tile}: {v}");
    }
    assert_eq!(lines_with(&height, "[VEC]").len(), 9, "C6 九向量行");
}

// ─────────────────────────
// 装载桥行为向量（vertex_fill::TerrainGrid::from_corner_records）
// ─────────────────────────

#[test]
fn bridge_synthetic_grid_and_heights() {
    // 合成 2×2 角域（w=2,h=2 → cols=rows=1；origin=(−1024,−768) 非 128 倍数
    // ＝增补十八 §A 台架同形输入面）。角高=FUN_6f727a80(rec,7)＝基面+bit0（−256
    // +nib×128）；法线=装载尾段刷新环（内部角 (0,0) 3×3 全在场；边界角零初值占位
    // ＝E-0298 六期 T 沿留）。
    let origin = (-1024.0f32, -768.0f32);
    let tiles = [
        war3::mapload::w3e::W3eTileV11 {
            short_a: 8192,
            short_b: 0,
            flag_byte: 0,
            byte9: 0,
            byte10: 0,
        },
        war3::mapload::w3e::W3eTileV11 {
            short_a: 8192,
            short_b: 0,
            flag_byte: 0,
            byte9: 0,
            byte10: 1, // nib 1 ⇒ mask7 = 0 + 1×128 − 256 = −128
        },
        war3::mapload::w3e::W3eTileV11 {
            short_a: 8704, // h14=8704 ⇒ 基面 8704×0.25−2048 = 128.0
            short_b: 0,
            flag_byte: 0,
            byte9: 0,
            byte10: 0,
        },
        war3::mapload::w3e::W3eTileV11 {
            short_a: 8192,
            short_b: 0,
            flag_byte: 0,
            byte9: 0,
            byte10: 0,
        },
    ];
    let records: Vec<CornerRecordLoad> = tiles
        .iter()
        .enumerate()
        .map(|(i, t)| CornerRecordLoad::from_w3e(i as u32, 2, t, origin))
        .collect();
    let grid = TerrainGrid::from_corner_records(2, 2, origin.0, origin.1, &records, LAYER_CAP);
    assert_eq!((grid.cols, grid.rows), (1, 1), "[+0xb4]/[+0xb8]=w−1/h−1");
    assert_eq!((grid.x_min, grid.y_min), origin, "x_min/y_min=w3e 头两 f32");
    assert_eq!(grid.corners.len(), 4);
    // 逐角高＝full_z_at 同一单源（重复计算面）＋两位手核值。
    for i in 0..records.len() {
        let expect = full_z_at(&records, 2, i, LAYER_CAP);
        assert_eq!(
            grid.corners[i].height, expect,
            "角{i} 高=FUN_6f727a80(rec,7)"
        );
    }
    assert_eq!(grid.corners[0].height, -256.0, "nib 0 ⇒ 基面 0 + bit0 −256");
    assert_eq!(
        grid.corners[1].height, -128.0,
        "nib 1 ⇒ +128−256（B2 运行期换算）"
    );
    assert_eq!(
        grid.corners[2].height,
        128.0 - 256.0,
        "基面 128 + bit0 −256"
    );
    // water_bits=rec[4]（short_b<<18 | idx）；special=rec[0xc] 真式。
    assert_eq!(
        grid.corners[1].water_bits, records[1].rec1,
        "water_bits=rec[4]"
    );
    assert_eq!(
        grid.corners[1].special, 0,
        "flag_byte=0 ⇒ rec[0xc]=0（无 0xF0 基底）"
    );
    // 2×2 全边界 ⇒ 法线全零初值占位（E-0298 六期 T：边界角跳过刷新）。
    assert!(
        grid.corners.iter().all(|c| c.normal == [0.0; 3]),
        "2×2 无内部角＝全零占位"
    );
}

#[test]
fn bridge_interior_normal_refresh() {
    // 3×3 全同角（sa=8192 nib=0）：内部角 (1,1) 法线刷新——装载形态 dx≡dy≡256、
    // dz≡0 ⇒ N=(0,0,65536) 归一 (0,0,1)；八个边界角零初值占位。
    let origin = (0.0f32, 0.0f32);
    let tile = war3::mapload::w3e::W3eTileV11 {
        short_a: 8192,
        short_b: 0,
        flag_byte: 0,
        byte9: 0,
        byte10: 0,
    };
    let records: Vec<CornerRecordLoad> = (0..9usize)
        .map(|i| CornerRecordLoad::from_w3e(i as u32, 3, &tile, origin))
        .collect();
    let grid = TerrainGrid::from_corner_records(3, 3, origin.0, origin.1, &records, LAYER_CAP);
    for (i, c) in grid.corners.iter().enumerate() {
        let interior = i == 4;
        if interior {
            let len2 =
                c.normal[0] * c.normal[0] + c.normal[1] * c.normal[1] + c.normal[2] * c.normal[2];
            assert!((len2 - 1.0).abs() < 1e-5, "内部角法线单位长（刷新环）@ {i}");
            assert!(c.normal[2] > 0.99, "同高场法线朝上 @ {i}");
        } else {
            assert_eq!(c.normal, [0.0; 3], "边界角零初值占位 @ {i}");
        }
    }
}

#[test]
fn splat_frame_gates_and_station_pins() {
    // 站序/门/位型常量钉（host A2–A5、height D1/D2、F6 表）。
    assert_eq!(DT_WORLD_BITS, 0x40a0_0000, "5.0f 位型（D2）");
    assert_eq!(GATE_CTOR, 0, "ctor 门清 0（D7）");
    assert_eq!(UI_PRESENT_CTOR, 1, "ctor +0x330 置 1（增补十八 §C）");
    // [ctx+0x970] ctor 0x7d91 门式：bit14 UberSplat 站开；bit7∧bit8∧visible(bit0=1)
    // ⇒ 影回退两站开（frame_splat 门式）。
    let strip = TerrainSplatStrip::new(0, 0);
    let frame = strip.splat_frame(false, SplatColorInputs::LOCAL_MISCDATA, None);
    assert!(frame.ubersplat_gate, "ctor 0x7d91 bit14 上电置");
    assert!(
        frame.shadow_fallback_gate,
        "ctor 三位全置（bit7/bit8/可见位 0）"
    );
    assert!(!frame.class3_enabled, "类 3 门＝显式入参缺席");
    assert!(!frame.load_flag, "[0x6fbed448] 运行期值沿留＝显式缺席");
    assert_eq!(frame.single_slot, None, "单槽站显式缺席");
    // 空池＝站运行零槽绘；门关站整站跳过（frame_splat 门式）：ctor 0x7d91 门全开
    // ＋类 3 显式缺席＋单槽站缺席 ⇒ 五站（19/3/8/4/7）零槽。
    let emission = frame.emission();
    assert_eq!(
        emission.len(),
        5,
        "门开站 19/3/8/4/7 运行（类 3/单槽门缺席跳站）"
    );
    assert!(
        emission.iter().all(|(_, slots)| slots.is_empty()),
        "空池零槽"
    );
    let frame3 = strip.splat_frame(true, SplatColorInputs::LOCAL_MISCDATA, None);
    assert_eq!(frame3.emission().len(), 6, "类 3 门开 ⇒ +站 17");
}
