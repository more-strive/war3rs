//! 对局输入链 OVR340 纯消费写码窗验收（2026-12-20）——E-0335 增补
//! OVR-CENSUS-EV（R601）＋OVR340-EV（R607）消费：CAbility 派生类
//! +0x340/+0x344 覆写族 census 全谱承载＋同构族 8 组 22 体＋族级语义钉
//! 五族＋Sacrifice→Train 两槽链＋caller/callee census 通道封口＋BuffID[]
//! getter 体级（产品承载＝`game_input::ability_override`（含 `census`
//! 子模块）；写码窗 BATTLE-OVR340-W＝对局台账 R620）。
//!
//! 预期值**全自机械提取**：两探针 PIN（`evidence/parsers/
//! probe_e0335_ovr340_ev.py` 104/104／`probe_e0335_overridecensus_ev.py`
//! 26/26，PIN JSON 经 `harness::json` 单源解析）＋两摘要身份钉
//! （`evidence/summaries/e0335-ovr340-ev.txt` sha256 `c97981af…`／
//! `e0335-overridecensus-ev.txt` sha256 `63ad13e3…`，LF 归一）＋摘要关键
//! 行 containment——模型逐表全量对拍 PIN，期望值绝不取自本实现输出
//! （消费窗零 REA job、零 War3.exe 启动/attach、零视觉判读）。
//!
//! 分节：S0 身份钉（探针/摘要 sha256＋PIN dll_sha）；S1 census 分型计数；
//! S2 非平凡 220 行全对拍；S3 真新体 134 种全对拍＋行数闭合；S4 长体 69
//! 全对拍＋boundary/tail 分布＋R601 join；S5 长体归属 82 行全对拍＋跨探针
//! 一致；S6 同构族 8 组；S7 族级语义钉五族（PIN SEQ 逐体复核）；S8
//! Sacrifice→Train 两槽链＋守卫/垫尾跳 join；S9 caller census 封口＋内链
//! 六站；S10 callee census＋GS check＋Storm thunk；S11 BuffID[] getter
//! 体级＋Aura 对称体；S12 Modal 尾跳 thunk 销案；S13 摘要关键行。

use std::path::Path;

mod common;

use war3::game_input::ability_override::{self as ao, OvrSlot};
use war3::harness::json::{self, JsonValue};

const PROBE_OVR: &str = "evidence/parsers/probe_e0335_ovr340_ev.py";
const PROBE_CEN: &str = "evidence/parsers/probe_e0335_overridecensus_ev.py";
const SUM_OVR: &str = "evidence/summaries/e0335-ovr340-ev.txt";
const SUM_CEN: &str = "evidence/summaries/e0335-overridecensus-ev.txt";

/// 探针/摘要 sha256 身份钉（e0335.md 增补节所载值同源；LF 归一）。
const SHA_PROBE_OVR: &str = "5e4e9f467a25b9c87bf09af901e43a7c9873fe631793ac72546464b60ec672a3";
const SHA_PROBE_CEN: &str = "5d6f28fa798231cb08802f906879530c3963c20a2d8319a07a9065b941117374";
const SHA_SUM_OVR: &str = "c97981aff5a0c373f17c91da2f62610a4d6c02bf04010809454a841bb9c3ddc2";
const SHA_SUM_CEN: &str = "63ad13e3092efbea310577ffcd7bfd83826499ed9d4c11328630a41d262d72b5";
/// PIN `dll_sha`（Game.dll 动前实跑一致；e04d1716…0c3a）。
const DLL_SHA: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

// ─────────────────────────
// 机械提取器（e0335c 件同形助手＋PIN JSON 单源解析）
// ─────────────────────────

fn read_repo(p: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../").join(p);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("读 {p} 失败：{e}"))
}

fn sha256_lf(p: &str) -> String {
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../").join(p))
        .unwrap_or_else(|e| panic!("读 {p} 失败：{e}"));
    let lf: Vec<u8> = bytes.into_iter().filter(|&b| b != b'\r').collect();
    let mut h = String::new();
    for b in common::sha256(&lf) {
        h.push_str(&format!("{b:02x}"));
    }
    h
}

/// 探针源内 `P = json.loads(r'''…''')` PIN 体提取＋`harness::json` 单源
/// 解析（零转义 PIN——反斜杠计数 0 由提取器只取 raw 串保证）。
fn load_pin(probe_path: &str) -> JsonValue {
    let src = read_repo(probe_path);
    let marker = "P = json.loads(r'''";
    let i = src
        .find(marker)
        .unwrap_or_else(|| panic!("{probe_path} 无 PIN 标记"));
    let body_start = i + marker.len();
    let j = src[body_start..]
        .find("''')")
        .unwrap_or_else(|| panic!("{probe_path} PIN 未闭合"))
        + body_start;
    let body = &src[body_start..j];
    json::parse(body).unwrap_or_else(|e| panic!("{probe_path} PIN 解析失败：{e}"))
}

fn hex_u32(s: &str) -> u32 {
    assert!(s.starts_with("0x"), "非 0x 形：{s}");
    u32::from_str_radix(&s[2..], 16).unwrap_or_else(|e| panic!("{s}：{e}"))
}

fn jstr<'a>(v: &'a JsonValue, key: &str) -> &'a str {
    v.get(key)
        .and_then(JsonValue::as_str)
        .unwrap_or_else(|| panic!("缺字符串字段 {key}"))
}

fn jint(v: &JsonValue, key: &str) -> u64 {
    v.get(key)
        .and_then(JsonValue::as_u64)
        .unwrap_or_else(|| panic!("缺整数字段 {key}"))
}

fn jarr<'a>(v: &'a JsonValue, key: &str) -> &'a [JsonValue] {
    v.get(key)
        .and_then(JsonValue::array)
        .unwrap_or_else(|| panic!("缺数组字段 {key}"))
}

fn jobj<'a>(v: &'a JsonValue, key: &str) -> &'a std::collections::BTreeMap<String, JsonValue> {
    v.get(key)
        .and_then(JsonValue::object)
        .unwrap_or_else(|| panic!("缺对象字段 {key}"))
}

/// PIN 名单固化为期望表（**测试侧独立转录**：值取自 PIN 数组）。
fn names_of(items: &[JsonValue]) -> Vec<&str> {
    items.iter().map(|x| x.as_str().unwrap()).collect()
}

// ─────────────────────────
// S0 身份钉
// ─────────────────────────

#[test]
fn s0_identity_pins() {
    assert_eq!(
        sha256_lf(PROBE_OVR),
        SHA_PROBE_OVR,
        "{PROBE_OVR} 身份钉（LF 归一）"
    );
    assert_eq!(
        sha256_lf(PROBE_CEN),
        SHA_PROBE_CEN,
        "{PROBE_CEN} 身份钉（LF 归一）"
    );
    assert_eq!(
        sha256_lf(SUM_OVR),
        SHA_SUM_OVR,
        "{SUM_OVR} 身份钉（LF 归一）"
    );
    assert_eq!(
        sha256_lf(SUM_CEN),
        SHA_SUM_CEN,
        "{SUM_CEN} 身份钉（LF 归一）"
    );
    let po = load_pin(PROBE_OVR);
    let pc = load_pin(PROBE_CEN);
    assert_eq!(jstr(&po, "dll_sha"), DLL_SHA, "ovr340 PIN dll_sha");
    assert_eq!(jstr(&pc, "dll_sha"), DLL_SHA, "census PIN dll_sha");
}

// ─────────────────────────
// S1 census 分型计数
// ─────────────────────────

#[test]
fn s1_census_classification_counts() {
    let pc = load_pin(PROBE_CEN);
    let c = jobj(&pc, "census");
    assert_eq!(
        jint(&pc.get("census").unwrap(), "row_count"),
        ao::CENSUS_VTABLE_STRICT as u64
    );
    assert_eq!(
        c["spell340"].array().unwrap().len(),
        ao::S340_SPELL,
        "spell340 221"
    );
    assert_eq!(
        c["base340"].array().unwrap().len(),
        ao::S340_BASE,
        "base340 55"
    );
    assert_eq!(
        c["aura340"].array().unwrap().len(),
        ao::S340_AURA,
        "aura340 6"
    );
    assert_eq!(
        c["inprog340"].array().unwrap().len(),
        ao::S340_INPROG,
        "inprog340 3"
    );
    assert_eq!(
        c["noncode340"].array().unwrap().len(),
        ao::S340_NONCODE,
        "noncode340 36"
    );
    assert_eq!(
        c["spell344"].array().unwrap().len(),
        ao::S344_SPELL,
        "spell344 217"
    );
    assert_eq!(
        c["base344"].array().unwrap().len(),
        ao::S344_BASE,
        "base344 56"
    );
    assert_eq!(
        c["noncode344"].array().unwrap().len(),
        ao::S344_NONCODE,
        "noncode344 38"
    );
    assert_eq!(
        c["nontrivial"].array().unwrap().len(),
        ao::NONTRIVIAL_ROWS,
        "非平凡 220 行"
    );
    // 分型配平（每槽对 491 全分）。
    let trivial340 =
        ao::S340_SPELL + ao::S340_BASE + ao::S340_AURA + ao::S340_INPROG + ao::S340_NONCODE;
    assert_eq!(
        trivial340 + ao::S340_NEW_BODY,
        ao::CENSUS_VTABLE_STRICT,
        "s340 全分"
    );
    let trivial344 = ao::S344_SPELL + ao::S344_BASE + ao::S344_NONCODE;
    assert_eq!(
        trivial344 + ao::S344_NEW_BODY,
        ao::CENSUS_VTABLE_STRICT,
        "s344 全分"
    );
    // 五型既档体锚（EV3/EV4 join；R601 C3 零漂移）。
    assert_eq!(ao::FN_SPELL_PRESS, 0x6f3e_a1e0);
    assert_eq!(ao::FN_SPELL_RELEASE, 0x6f3e_a290);
    assert_eq!(ao::FN_BASE_PRESS, 0x6f3e_a1d0);
    assert_eq!(ao::FN_BASE_RELEASE, 0x6f3e_a220);
    assert_eq!(ao::FN_AURA_PRESS, 0x6f3e_1640);
    assert_eq!(ao::FN_INPROGRESS_PRESS, 0x6f40_5140);
}

// ─────────────────────────
// S2 非平凡 220 行全对拍
// ─────────────────────────

#[test]
fn s2_nontrivial_rows_full_match() {
    let pc = load_pin(PROBE_CEN);
    let rows = jobj(&pc, "census")["nontrivial"].array().unwrap();
    let m = ao::CENSUS_NONTRIVIAL;
    assert_eq!(m.len(), rows.len(), "行数 220");
    for (i, r) in rows.iter().enumerate() {
        let item = r.array().unwrap_or_else(|| panic!("行 {i} 非数组"));
        assert_eq!(item.len(), 4, "行 {i} 列数");
        let (vt, cls, s340, s344) = (
            hex_u32(item[0].as_str().unwrap()),
            item[1].as_str().unwrap(),
            hex_u32(item[2].as_str().unwrap()),
            hex_u32(item[3].as_str().unwrap()),
        );
        let got = &m[i];
        assert_eq!(got.vtable, vt, "行 {i} vtable");
        assert_eq!(got.class, cls, "行 {i}（{vt:#x}）类名");
        assert_eq!(got.s340, s340, "行 {i}（{vt:#x}）s340");
        assert_eq!(got.s344, s344, "行 {i}（{vt:#x}）s344");
    }
    // 勘误候选承档行（R601 C6）：NeutralRegenLife +0x340＝0x6fa8b164
    // .rdata 占位读数原样；CAbilityHarvest s344=0x47776f4c（'LogG'）。
    let nrl = ao::census_row(".?AVCAbilityNeutralRegenLife@@").unwrap();
    assert_eq!(nrl.s340, 0x6fa8_b164, "NeutralRegenLife noncode 读数承档");
    let hv = ao::census_row(".?AVCAbilityHarvest@@").unwrap();
    assert_eq!(hv.s344, 0x4777_6f4c, "Harvest 表边界假阳读数承档");
}

// ─────────────────────────
// S3 真新体 134 种全对拍＋行数闭合
// ─────────────────────────

#[test]
fn s3_new_bodies_full_match() {
    let pc = load_pin(PROBE_CEN);
    let bodies = jobj(&pc, "bodies");
    let m = ao::NEW_BODIES;
    assert_eq!(m.len(), bodies.len(), "新体种数 134");
    assert_eq!(m.len(), ao::NEW_BODY_KINDS);
    for (i, (k, v)) in bodies.iter().enumerate() {
        let b = hex_u32(k);
        let got = &m[i];
        assert_eq!(got.body, b, "新体行 {i} 体 VA 序");
        let want_slot = match jstr(v, "slot") {
            "both" => OvrSlot::Both,
            "340" => OvrSlot::S340,
            "344" => OvrSlot::S344,
            s => panic!("新体 {k} 未知槽词 {s}"),
        };
        assert_eq!(got.slot, want_slot, "新体 {b:#x} 槽");
        assert_eq!(got.slot.pin_word(), jstr(v, "slot"));
        assert_eq!(
            got.owner_count,
            jint(v, "count") as usize,
            "新体 {b:#x} 宿主数"
        );
        assert_eq!(
            got.owner_names,
            names_of(jarr(v, "names")),
            "新体 {b:#x} 宿主名（PIN 截断形）"
        );
        assert!(got.owner_names.len() <= 3, "PIN 截断形：宿主名≤3");
    }
    // 行数闭合：sum(count)=350＝R601 C4；短体 65＋长体 69＝134。
    let total: usize = m.iter().map(|b| b.owner_count).sum();
    assert_eq!(total, ao::OWNER_ROWS, "owner rows 350");
    let po = load_pin(PROBE_OVR);
    let long_n = jobj(&po, "bodies").len();
    assert_eq!(long_n, ao::NEW_BODY_LONG, "长体 69");
    assert_eq!(m.len() - long_n, ao::NEW_BODY_SHORT, "短体 65");
    // 高频语义钉（R601 C2）：Morph ×14／Modal 对 ×36/×37／Aura 对称 ×15／
    // Couple 族 20/13。
    let cnt = |va: u32| m.iter().find(|b| b.body == va).unwrap().owner_count;
    assert_eq!(cnt(0x6f52_fdd0), 14, "Morph 族 ×14");
    assert_eq!(cnt(0x6f61_0f40), 36, "Modal +0x340 ×36");
    assert_eq!(cnt(0x6f61_11b0), 37, "Modal +0x344 ×37");
    assert_eq!(cnt(0x6f3f_6ae0), 15, "Aura 对称 ×15");
    assert_eq!(cnt(0x6f05_62e0), 20, "Couple 基表复用 ×20");
    assert_eq!(cnt(0x6f05_6300), 13, "Couple 基表复用 ×13");
}

// ─────────────────────────
// S4 长体 69 全对拍＋分布＋R601 join
// ─────────────────────────

#[test]
fn s4_long_bodies_full_match() {
    let po = load_pin(PROBE_OVR);
    let bodies = jobj(&po, "bodies");
    let m = ao::LONG_BODIES;
    assert_eq!(m.len(), bodies.len(), "长体 69");
    let mut total_bytes = 0usize;
    let mut total_insns = 0usize;
    for (i, (k, v)) in bodies.iter().enumerate() {
        let got = &m[i];
        assert_eq!(got.start, hex_u32(k), "长体行 {i} 体 VA 序");
        assert_eq!(got.end, hex_u32(jstr(v, "end")), "长体 {k} end");
        assert_eq!(got.bytes, jint(v, "bytes") as usize, "长体 {k} bytes");
        assert_eq!(got.insns, jint(v, "count") as usize, "长体 {k} insns");
        assert_eq!(got.boundary, jstr(v, "boundary"), "长体 {k} boundary");
        assert_eq!(got.sha, jstr(v, "sha"), "长体 {k} sha");
        total_bytes += got.bytes;
        total_insns += got.insns;
    }
    // R607 面一合计：10,903B/3,789 条。
    assert_eq!(total_bytes, 10_903, "长体字节合计");
    assert_eq!(total_insns, 3_789, "长体指令合计");
    // boundary 分布（模型表派生＝PIN＝摘要转录三方对拍）。
    let dist = jobj(&po, "boundary_dist");
    let mut want: Vec<(&str, usize)> = dist
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_u64().unwrap() as usize))
        .collect();
    let mut derived: Vec<(&str, usize)> = Vec::new();
    for b in m {
        match derived.iter_mut().find(|(k, _)| *k == b.boundary) {
            Some((_, n)) => *n += 1,
            None => derived.push((b.boundary, 1)),
        }
    }
    want.sort_unstable();
    derived.sort_unstable();
    assert_eq!(derived, want, "boundary 分布（模型表派生＝PIN）");
    for (k, v) in &want {
        let t = match *k {
            "jmp+cc(12)" => 2,
            "ret+cc(1)" => 3,
            "ret+cc(10)" => 3,
            "ret+cc(11)" => 3,
            "ret+cc(12)" => 12,
            "ret+cc(2)" => 8,
            "ret+cc(3)" => 5,
            "ret+cc(4)" => 3,
            "ret+cc(5)" => 6,
            "ret+cc(6)" => 4,
            "ret+cc(7)" => 2,
            "ret+cc(8)" => 7,
            "ret+cc(9)" => 5,
            "seamless" => 6,
            other => panic!("未知 boundary {other}"),
        };
        assert_eq!(*v, t, "boundary {k} 计数（摘要转录）");
    }
    // 尾形态分布（PIN SEQ 尾条派生＝摘要转录）：ret 4×37＋裸 ret×19＋
    // ret 0xc×5＋ret 8×4＋ret 0x10×1＋ret 0x14×1＋jmp 0x6f65c480×1＋
    // jmp 0x6f6ba9a0×1＝薄尾主导（ret 4＋裸 ret＝56/69）。
    let mut tails: Vec<(&str, usize)> = Vec::new();
    for (_, v) in bodies.iter() {
        let tail = jarr(v, "seq").last().unwrap().array().unwrap()[1]
            .as_str()
            .unwrap();
        match tails.iter_mut().find(|(t, _)| *t == tail) {
            Some((_, n)) => *n += 1,
            None => tails.push((tail, 1)),
        }
    }
    for (t, n) in [
        ("jmp 0x6f65c480", 1),
        ("jmp 0x6f6ba9a0", 1),
        ("ret", 19),
        ("ret 0x10", 1),
        ("ret 0x14", 1),
        ("ret 0xc", 5),
        ("ret 4", 37),
        ("ret 8", 4),
    ] {
        assert_eq!(
            tails.iter().find(|(x, _)| *x == t).map(|(_, n)| *n),
            Some(n),
            "尾形态 {t}"
        );
    }
    assert_eq!(tails.iter().map(|(_, n)| *n).sum::<usize>(), 69);
    // R601 committed PIN 直读 join（R607 面一 69/69 零漂移）：sha+count。
    let join = jobj(&po, "r601_join");
    assert_eq!(join.len(), 69, "r601_join 体数");
    for (k, v) in join {
        let b = ao::long_body(hex_u32(k)).unwrap_or_else(|| panic!("join 体 {k} 不在模型"));
        assert_eq!(jstr(v, "sha"), b.sha, "join sha {k}");
        assert_eq!(jint(v, "count") as usize, b.insns, "join count {k}");
    }
}

// ─────────────────────────
// S5 长体归属 82 行全对拍＋跨探针一致
// ─────────────────────────

#[test]
fn s5_long_owners_full_match() {
    let po = load_pin(PROBE_OVR);
    let attrib = jobj(&po, "attrib");
    let m = ao::LONG_OWNERS;
    assert_eq!(m.len(), attrib.len(), "长体归属行数 69");
    let mut s340_rows = 0usize;
    let mut s344_rows = 0usize;
    for (i, (k, v)) in attrib.iter().enumerate() {
        let got = &m[i];
        assert_eq!(got.body, hex_u32(k), "归属行 {i} 体 VA 序");
        assert_eq!(got.s340, names_of(jarr(v, "s340")), "归属 {k} s340 全名单");
        assert_eq!(got.s344, names_of(jarr(v, "s344")), "归属 {k} s344 全名单");
        s340_rows += got.s340.len();
        s344_rows += got.s344.len();
    }
    assert_eq!(s340_rows, ao::OWNER_ROWS_LONG_S340, "s340 宿主行 48");
    assert_eq!(s344_rows, ao::OWNER_ROWS_LONG_S344, "s344 宿主行 34");
    assert_eq!(s340_rows + s344_rows, ao::OWNER_ROWS_LONG, "长体宿主行 82");
    // 跨探针一致：每长体 census count＝归属行总数；census 名单（≤3 截断形
    // ＝全名单）＝归属并集。
    let pc = load_pin(PROBE_CEN);
    let bodies = jobj(&pc, "bodies");
    for o in m {
        let key = format!("{:#x}", o.body);
        let cb = bodies
            .get(&key)
            .unwrap_or_else(|| panic!("census 缺长体 {key}"));
        assert_eq!(
            jint(cb, "count") as usize,
            o.s340.len() + o.s344.len(),
            "跨探针 count {key}"
        );
        let mut union: Vec<&str> = o.s340.to_vec();
        union.extend_from_slice(o.s344);
        union.sort_unstable();
        let mut names = names_of(jarr(cb, "names"));
        names.sort_unstable();
        assert_eq!(names, union, "跨探针名单 {key}");
    }
    // 多类共享体（R607 面二）。
    let owns = |b: u32| m.iter().find(|o| o.body == b).unwrap();
    let mut nb = [
        ".?AVCAbilityNeutralBuild@@",
        ".?AVCAbilityOrcBuild@@",
        ".?AVCAbilityNagaBuild@@",
    ];
    let mut n6 = owns(0x6f52_66e0).s344.to_vec();
    let mut n9 = owns(0x6f52_69d0).s340.to_vec();
    n6.sort_unstable();
    n9.sort_unstable();
    nb.sort_unstable();
    assert_eq!(n6, nb.to_vec(), "NeutralBuild 三族共享 s344");
    assert_eq!(n9, nb.to_vec(), "NeutralBuild 三族共享 s340");
    let vampire = owns(0x6f40_8360);
    assert_eq!(
        vampire.s340.len() + vampire.s344.len(),
        2,
        "双槽一体系 Vampire/ItemSpellReduction"
    );
    let cargo = owns(0x6f03_8eb0);
    assert_eq!(
        cargo.s340.len() + cargo.s344.len(),
        2,
        "双槽一体系 Cargo/Locust"
    );
    assert_eq!(owns(0x6f41_0b70).s340.len(), 2, "BlightGrowth 镜像 s340×2");
    assert_eq!(owns(0x6f40_1b30).s344.len(), 2, "BlightGrowth 镜像 s344×2");
}

// ─────────────────────────
// S6 同构族 8 组
// ─────────────────────────

#[test]
fn s6_iso_groups() {
    let po = load_pin(PROBE_OVR);
    let groups = jarr(&po, "iso_groups");
    let m = ao::OVR340_ISO_GROUPS;
    assert_eq!(m.len(), groups.len(), "同构组数 8");
    let mut members = 0usize;
    for (i, g) in groups.iter().enumerate() {
        let want: Vec<u32> = g
            .array()
            .unwrap()
            .iter()
            .map(|x| hex_u32(x.as_str().unwrap()))
            .collect();
        assert_eq!(m[i].to_vec(), want, "同构组 {i}");
        members += want.len();
    }
    assert_eq!(members, 22, "同构体合计 22");
    // 组覆盖互斥：每体恰一组，iso_group_of 与组号一致。
    let mut seen: Vec<u32> = Vec::new();
    for (gi, g) in m.iter().enumerate() {
        for b in *g {
            assert!(!seen.contains(b), "体 {b:#x} 重复入组");
            seen.push(*b);
            assert_eq!(ao::iso_group_of(*b), Some(gi), "体 {b:#x} 组号");
        }
    }
    assert_eq!(seen.len(), 22);
    assert_eq!(ao::iso_group_of(0x6f56_8130), None, "组外长体查组＝None");
}

// ─────────────────────────
// S7 族级语义钉五族（PIN SEQ 逐体复核）
// ─────────────────────────

fn calls_of<'a>(v: &'a JsonValue) -> Vec<u32> {
    jarr(v, "seq")
        .iter()
        .filter_map(|x| {
            let ins = x.array().unwrap()[1].as_str().unwrap();
            ins.strip_prefix("call 0x")
                .map(|s| u32::from_str_radix(s, 16).unwrap())
        })
        .collect()
}

#[test]
fn s7_family_aura340() {
    let po = load_pin(PROBE_OVR);
    let bodies = jobj(&po, "bodies");
    let aura = jarr(po.get("families").unwrap(), "aura340");
    assert_eq!(aura.len(), ao::FAMILY_AURA340.len(), "Aura 族 8 体");
    for (i, pin_body) in aura.iter().enumerate() {
        let (b, name) = ao::FAMILY_AURA340[i];
        assert_eq!(hex_u32(pin_body.as_str().unwrap()), b, "族行 {i} 体序");
        let seq = jarr(bodies.get(pin_body.as_str().unwrap()).unwrap(), "seq");
        let idx = seq
            .iter()
            .position(|x| x.array().unwrap()[1].as_str().unwrap() == "call 0x6f3e1640")
            .unwrap_or_else(|| panic!("族体 {b:#x} 无 Aura 体调用"));
        assert!(
            (5..=7).contains(&idx),
            "族体 {b:#x} 早段 idx {idx}（证据 5-7）"
        );
        // 载荷名承 attrib RTTI 名内含（语义名＝RTTI 名剥壳）。
        let own = ao::owners_of(b).unwrap();
        let full = if own.s340.is_empty() {
            own.s344[0]
        } else {
            own.s340[0]
        };
        assert!(full.contains(name), "载荷名 {name} ⊀ {full}");
    }
    // 全 census 内调 0x6f3e1640 的体恰为族 8 体。
    let users: Vec<&String> = bodies
        .iter()
        .filter(|(_, v)| calls_of(v).contains(&0x6f3e_1640))
        .map(|(k, _)| k)
        .collect();
    assert_eq!(users.len(), 8, "调 Aura 体者恰 8（＝族全体）");
}

#[test]
fn s7_family_alloc10() {
    let po = load_pin(PROBE_OVR);
    let bodies = jobj(&po, "bodies");
    let alloc = jarr(po.get("families").unwrap(), "alloc10");
    assert_eq!(alloc.len(), ao::FAMILY_ALLOC10.len(), "值取-分配族 10 体");
    let mut fetches: Vec<u32> = Vec::new();
    let mut tails: Vec<u32> = Vec::new();
    for (i, pin_body) in alloc.iter().enumerate() {
        let (b, name, fetch, tail) = ao::FAMILY_ALLOC10[i];
        assert_eq!(hex_u32(pin_body.as_str().unwrap()), b, "族行 {i} 体序");
        let calls = calls_of(bodies.get(pin_body.as_str().unwrap()).unwrap());
        // 三连形（PIN SEQ 机械转录）：值取→分配→尾调，恰 3 调。
        assert_eq!(
            calls,
            vec![fetch, ao::FN_CDATA_ALLOCATOR_ALLOCATE, tail],
            "族体 {b:#x} 调链"
        );
        assert_eq!(
            ao::FN_CDATA_ALLOCATOR_ALLOCATE,
            0x6f04_d150,
            "E-0017 分配原语"
        );
        fetches.push(fetch);
        tails.push(tail);
        let own = ao::owners_of(b).unwrap();
        let full = if own.s340.is_empty() {
            own.s344[0]
        } else {
            own.s340[0]
        };
        assert!(full.contains(name), "语义名 {name} ⊀ {full}");
    }
    fetches.sort_unstable();
    tails.sort_unstable();
    fetches.dedup();
    tails.dedup();
    assert_eq!(fetches.len(), 10, "值取 10 互异");
    assert_eq!(tails.len(), 7, "尾调 7 互异");
    let users: Vec<&String> = bodies
        .iter()
        .filter(|(_, v)| calls_of(v).contains(&0x6f04_d150))
        .map(|(k, _)| k)
        .collect();
    assert_eq!(users.len(), 10, "调分配原语者恰 10（＝族全体）");
}

#[test]
fn s7_family_storm6() {
    let po = load_pin(PROBE_OVR);
    let bodies = jobj(&po, "bodies");
    let storm = jarr(po.get("families").unwrap(), "storm6");
    assert_eq!(storm.len(), ao::FAMILY_STORM6.len(), "Storm 值域族 6 体");
    for (i, pin_body) in storm.iter().enumerate() {
        let b = ao::FAMILY_STORM6[i];
        assert_eq!(hex_u32(pin_body.as_str().unwrap()), b, "族行 {i} 体序");
        let seq = jarr(bodies.get(pin_body.as_str().unwrap()).unwrap(), "seq");
        let cnt = |target: u32| calls_of_seq(seq).iter().filter(|&&c| c == target).count();
        // 四站形：0x6f042e10×1＋0x6f055de0×2＋0x6f1205ce×1（PIN SEQ 复核）。
        assert_eq!(cnt(0x6f04_2e10), 1, "族体 {b:#x} 042e10");
        assert_eq!(cnt(0x6f05_5de0), 2, "族体 {b:#x} 055de0×2");
        assert_eq!(cnt(0x6f12_05ce), 1, "族体 {b:#x} Storm thunk");
    }
    assert_eq!(
        ao::STORM_ANCHORS,
        [0x6f04_2e10, 0x6f05_5de0, 0x6f12_05ce],
        "Storm 锚表"
    );
}

/// SEQ 直取 calls（不建 JsonValue 中介）。
fn calls_of_seq(seq: &[JsonValue]) -> Vec<u32> {
    seq.iter()
        .filter_map(|x| {
            let ins = x.array().unwrap()[1].as_str().unwrap();
            ins.strip_prefix("call 0x")
                .map(|s| u32::from_str_radix(s, 16).unwrap())
        })
        .collect()
}

#[test]
fn s7_family_attack3() {
    let po = load_pin(PROBE_OVR);
    let bodies = jobj(&po, "bodies");
    let attack = jarr(po.get("families").unwrap(), "attack3");
    assert_eq!(attack.len(), ao::FAMILY_ATTACK3.len(), "Attack 值域族 3 体");
    for (i, pin_body) in attack.iter().enumerate() {
        let (b, name, fetch) = ao::FAMILY_ATTACK3[i];
        assert_eq!(hex_u32(pin_body.as_str().unwrap()), b, "族行 {i} 体序");
        let calls = calls_of(bodies.get(pin_body.as_str().unwrap()).unwrap());
        // 四站形：族首站→per-class 值取→0x6f038ae0→0x6f676600（恰 4 调）。
        assert_eq!(
            calls,
            vec![
                ao::ATTACK3_HEAD_ANCHOR,
                fetch,
                ao::ATTACK3_SHARED_ANCHORS[0],
                ao::ATTACK3_SHARED_ANCHORS[1]
            ],
            "族体 {b:#x} 调链"
        );
        let own = ao::owners_of(b).unwrap();
        let full = if own.s340.is_empty() {
            own.s344[0]
        } else {
            own.s340[0]
        };
        assert!(full.contains(name), "语义名 {name} ⊀ {full}");
    }
    assert_eq!(
        ao::ATTACK3_SHARED_ANCHORS[0],
        war3::game_input::ability_button::FN_DEFAULT_UNIT_FETCH,
        "0x6f038ae0 单源 join"
    );
}

#[test]
fn s7_family_build7() {
    let po = load_pin(PROBE_OVR);
    let bodies = jobj(&po, "bodies");
    let build = jarr(po.get("families").unwrap(), "build7");
    assert_eq!(build.len(), ao::FAMILY_BUILD7.len(), "Build 族 7 体");
    // 锚集用户面（PIN SEQ 复核；族级锚承载 per-body 配对不发明）。
    let users_of = |target: u32| -> Vec<u32> {
        let mut v: Vec<u32> = bodies
            .iter()
            .filter(|(_, v)| calls_of(v).contains(&target))
            .map(|(k, _)| hex_u32(k))
            .collect();
        v.sort_unstable();
        v
    };
    let b720 = users_of(0x6f03_b720);
    let e640 = users_of(0x6f67_e640);
    let bf0 = users_of(0x6f66_2bf0);
    let e860 = users_of(0x6f3e_4860);
    assert!(
        b720.contains(&0x6f52_6790) && b720.contains(&0x6f52_6920) && b720.contains(&0x6f52_6be0),
        "b720 用户"
    );
    assert!(
        e640.contains(&0x6f52_6790) && e640.contains(&0x6f52_6920),
        "e640 用户"
    );
    assert!(bf0.contains(&0x6f52_6790), "bf0 用户");
    assert!(
        e860.contains(&0x6f52_69d0) && e860.contains(&0x6f41_4620),
        "0x6f3e4860 用户"
    );
    assert_eq!(
        war3::game_input::ability_button::FN_REFRESH_TAIL,
        0x6f3e_4860,
        "0x6f3e4860 单源 join"
    );
    for (i, pin_body) in build.iter().enumerate() {
        let b = hex_u32(pin_body.as_str().unwrap());
        let &(mb, name, slot) = ao::FAMILY_BUILD7
            .iter()
            .find(|row| row.0 == b)
            .unwrap_or_else(|| panic!("族体 {b:#x} 不在模型 Build 族"));
        assert_eq!(b, mb, "族体 {b:#x}");
        // 全族含默认单位取值锚 0x6f038ae0（PIN SEQ 复核）。
        let calls = calls_of(bodies.get(pin_body.as_str().unwrap()).unwrap());
        assert!(calls.contains(&0x6f03_8ae0), "族体 {b:#x} 缺 0x6f038ae0");
        let own = ao::owners_of(b).unwrap();
        let list = match slot {
            OvrSlot::S340 => own.s340,
            OvrSlot::S344 => own.s344,
            OvrSlot::Both => unreachable!(),
        };
        for part in name.split(',') {
            assert!(
                list.iter().any(|f| f.contains(part.trim())),
                "槽 {slot:?} 归属含 {part}"
            );
        }
    }
}

// ─────────────────────────
// S8 Sacrifice→Train 两槽链＋尾跳 join
// ─────────────────────────

#[test]
fn s8_sacrifice_train_chain() {
    let po = load_pin(PROBE_OVR);
    let bodies = jobj(&po, "bodies");
    let calls = |k: u32| calls_of(bodies.get(&format!("{k:#x}")).unwrap());
    let tail = |k: u32| -> String {
        jarr(bodies.get(&format!("{k:#x}")).unwrap(), "seq")
            .last()
            .unwrap()
            .array()
            .unwrap()[1]
            .as_str()
            .unwrap()
            .to_string()
    };
    // +0x340：Sacrifice340＝单调 wrapper（直调恰 1＝Train340）。
    assert_eq!(ao::FN_SACRIFICE340, 0x6f4f_f8e0);
    assert_eq!(ao::FN_TRAIN340, 0x6f58_71d0);
    assert_eq!(
        calls(ao::FN_SACRIFICE340),
        vec![ao::FN_TRAIN340],
        "Sacrifice340 单调直调"
    );
    // +0x344：Sacrifice344 尾段 call Train344＋尾跳守卫体。
    assert_eq!(ao::FN_SACRIFICE344, 0x6f4e_92d0);
    assert_eq!(ao::FN_TRAIN344, 0x6f56_8130);
    assert!(
        calls(ao::FN_SACRIFICE344).contains(&ao::FN_TRAIN344),
        "Sacrifice344 尾段直调 Train344"
    );
    assert_eq!(
        tail(ao::FN_SACRIFICE344),
        "jmp 0x6f65c480",
        "Sacrifice344 尾跳守卫体"
    );
    // 尾跳靶 join（death_guard 单源；PIN SEQ 尾条复核 0x6f50a8b0→垫）。
    assert_eq!(ao::TAILJMP_GUARD_BODY, 0x6f65_c480);
    assert_eq!(
        ao::TAILJMP_GUARD_BODY,
        war3::world_runtime::attack_chain::GUARD_BODY_EXT.0
    );
    assert_eq!(ao::TAILJMP_PAD_BODY, 0x6f6b_a9a0);
    assert_eq!(
        ao::TAILJMP_PAD_BODY,
        war3::world_runtime::attack_chain::PAD_EXT.0
    );
    assert_eq!(tail(0x6f50_a8b0), "jmp 0x6f6ba9a0", "0x6f50a8b0 尾跳垫");
    // 路由模型行为。
    assert_eq!(
        ao::sacrifice_route(OvrSlot::S340),
        ao::SacrificeRoute::Train340Payload
    );
    assert_eq!(
        ao::sacrifice_route(OvrSlot::Both),
        ao::SacrificeRoute::Train340Payload
    );
    assert_eq!(
        ao::sacrifice_route(OvrSlot::S344),
        ao::SacrificeRoute::Train344ThenGuardTailjump
    );
    // Train 两载荷体长体 PIN join（430B/153·308B/115）。
    let t344 = ao::long_body(ao::FN_TRAIN344).unwrap();
    assert_eq!((t344.bytes, t344.insns), (430, 153), "Train344 extent");
    let t340 = ao::long_body(ao::FN_TRAIN340).unwrap();
    assert_eq!((t340.bytes, t340.insns), (308, 115), "Train340 extent");
}

// ─────────────────────────
// S9 caller census 封口＋内链六站
// ─────────────────────────

#[test]
fn s9_caller_census() {
    let po = load_pin(PROBE_OVR);
    let refs = jobj(&po, "code_refs");
    // E8 正 8 目标/213 站。
    let mut e8_sum = 0usize;
    let mut distinct: Vec<u32> = Vec::new();
    for &(t, n) in ao::CALLER_E8_TARGETS {
        let v = refs
            .get(&format!("{t:#x}"))
            .unwrap_or_else(|| panic!("code_refs 缺 {t:#x}"));
        assert_eq!(jarr(v, "e8").len(), n, "E8 {t:#x} 站数");
        e8_sum += n;
        if !distinct.contains(&t) {
            distinct.push(t);
        }
    }
    assert_eq!(e8_sum, 213, "E8 站合计 213");
    assert_eq!(ao::CALLER_E8_TARGETS.len(), 8, "E8 目标 8");
    // E9 正 3 目标/28 站。
    let mut e9_sum = 0usize;
    for &(t, n) in ao::CALLER_E9_TARGETS {
        let v = refs
            .get(&format!("{t:#x}"))
            .unwrap_or_else(|| panic!("code_refs 缺 {t:#x}"));
        assert_eq!(jarr(v, "e9").len(), n, "E9 {t:#x} 站数");
        e9_sum += n;
        if !distinct.contains(&t) {
            distinct.push(t);
        }
    }
    assert_eq!(e9_sum, 28, "E9 站合计 28");
    // 零代码引用 61 目标＝纯 vtable 表驱动；70 目标封口（distinct 引用
    // 目标 9＋零引用 61）。
    let zero = jarr(&po, "zero_code");
    assert_eq!(zero.len(), ao::CALLER_ZERO_CODE_TARGETS, "零代码引用 61");
    assert_eq!(
        distinct.len(),
        9,
        "E8/E9 并集目标 9（0x4082a0/0x408360 双通道）"
    );
    assert_eq!(distinct.len() + zero.len(), 70, "70 目标封口");
    // 内链六站：站 VA ∈ 目标对应通道 PIN 列；通道形逐行核（前五 e8、
    // 末站 Harvest 尾跳 e9）。
    let links = ao::INTERNAL_LINKS;
    assert_eq!(links.len(), 6, "内链六站");
    for (i, link) in links.iter().enumerate() {
        let &(site, host, _hn, target, _tn, channel) = link;
        let v = refs
            .get(&format!("{target:#x}"))
            .unwrap_or_else(|| panic!("code_refs 缺 {target:#x}"));
        let list: Vec<&str> = jarr(v, channel)
            .iter()
            .map(|x| x.as_str().unwrap())
            .collect();
        let site_str = format!("{site:#x}");
        assert!(
            list.contains(&site_str.as_str()),
            "内链站 {site:#x} ∈ {channel} 列"
        );
        let want_ch = if i < 5 { "e8" } else { "e9" };
        assert_eq!(channel, want_ch, "内链 {i} 通道形");
        assert!(
            ao::long_body(host).is_some() || host == 0x6f41_46b0,
            "宿主 {host:#x}（0x6f4146b0＝R601 短体·非长体表内）"
        );
    }
}

// ─────────────────────────
// S10 callee census＋GS check＋Storm thunk
// ─────────────────────────

#[test]
fn s10_callee_census() {
    let po = load_pin(PROBE_OVR);
    assert_eq!(
        jarr(&po, "callee_distinct").len(),
        ao::CALLEE_DISTINCT,
        "distinct 188"
    );
    assert_eq!(
        jarr(&po, "callee_docs_hit").len(),
        ao::CALLEE_DOCS_HIT,
        "既档命中 100"
    );
    assert_eq!(
        ao::CALLEE_NEW,
        ao::CALLEE_DISTINCT - ao::CALLEE_DOCS_HIT,
        "新登记 88"
    );
    // GS check 站 5（＝PIN gs_sites 序）。
    let sites = jarr(&po, "gs_sites");
    assert_eq!(sites.len(), ao::GS_CHECK_SITES.len(), "GS 站 5");
    for (i, s) in sites.iter().enumerate() {
        assert_eq!(
            hex_u32(s.as_str().unwrap()),
            ao::GS_CHECK_SITES[i].0,
            "GS 站 {i}"
        );
    }
    // GS 站宿主三体（SEQ 站 VA 归属复核）。
    let bodies = jobj(&po, "bodies");
    for &(site, host) in ao::GS_CHECK_SITES {
        let seq = jarr(bodies.get(&format!("{host:#x}")).unwrap(), "seq");
        assert!(
            seq.iter()
                .any(|x| x.array().unwrap()[0].as_str().unwrap() == format!("{site:#x}")),
            "GS 站 {site:#x} ∈ 宿主 {host:#x} SEQ"
        );
    }
    let hosts: std::collections::BTreeSet<u32> =
        ao::GS_CHECK_SITES.iter().map(|&(_, h)| h).collect();
    assert_eq!(hosts.len(), 3, "GS 三体");
    // Storm thunk 引用形：0x6f1205ce×6 体／0x6f1205d4×1 体。
    let cnt = |t: u32| {
        bodies
            .iter()
            .filter(|(_, v)| calls_of(v).contains(&t))
            .count()
    };
    assert_eq!(
        cnt(0x6f12_05ce),
        ao::STORM_THUNK_5CE_BODIES,
        "0x6f1205ce×6 体"
    );
    assert_eq!(
        cnt(0x6f12_05d4),
        ao::STORM_THUNK_5D4_BODIES,
        "0x6f1205d4×1 体"
    );
}

// ─────────────────────────
// S11 BuffID[] getter 体级＋Aura 对称体
// ─────────────────────────

#[test]
fn s11_buff_id_getter() {
    let po = load_pin(PROBE_OVR);
    let ex = po.get("extra").unwrap().get("0x6f3f6c10").unwrap();
    assert_eq!(
        hex_u32(jstr(ex, "start")),
        ao::FN_BUFF_ID_GET,
        "getter 体 VA"
    );
    assert_eq!(ao::BUFF_ID_GET_EXT, (0x6f3f_6c10, 0x6f3f_6c65));
    assert_eq!(
        (jint(ex, "bytes") as usize, jint(ex, "count") as usize),
        ao::BUFF_ID_GET_FACTS,
        "85B/37"
    );
    assert_eq!(jstr(ex, "boundary"), ao::BUFF_ID_GET_BOUNDARY, "ret+cc(11)");
    assert_eq!(jstr(ex, "sha"), ao::BUFF_ID_GET_SHA, "getter sha join");
    // SEQ 站序（PIN 机械行 → 模型站常量逐位）。
    let seq = jarr(ex, "seq");
    let at = |i: usize| seq[i].array().unwrap();
    assert_eq!(
        at(4)[0].as_str().unwrap(),
        "0x6f3f6c15",
        "edi=[ebp+8] 级位参站"
    );
    assert_eq!(ao::GETTER_LEVEL_ARG_SITE, 0x6f3f_6c15);
    assert_eq!(
        at(7)[1].as_str().unwrap(),
        "js 0x6f3f6c5d",
        "signed 门→出 0"
    );
    assert_eq!(ao::GETTER_SIGNED_GATE_SITE, 0x6f3f_6c1c);
    assert_eq!(ao::GETTER_ZERO_EXIT, 0x6f3f_6c5d);
    assert_eq!(at(12)[1].as_str().unwrap(), "call 0x6f68edf0", "惰建查取站");
    assert_eq!(ao::GETTER_LOOKUP_SITE, 0x6f3f_6c29);
    assert_eq!(ao::GETTER_CACHE_GATE_SITE, 0x6f3f_6c1e);
    // 查建单源 join：ABILITY_DEF_LOOKUP_VA（cmdbar_emit_chain）。
    assert_eq!(
        0x6f68_edf0,
        war3::game_hud::cmdbar_emit_chain::ABILITY_DEF_LOOKUP_VA
    );
    // 行域锚：stride 0x68／[行+0x4c] 界／[行+0x50] BuffID[]（e0310 join 词）。
    assert_eq!(
        (
            ao::GETTER_ROW_STRIDE,
            ao::GETTER_ROW_LEN_OFF,
            ao::GETTER_ROW_IDS_OFF
        ),
        (0x68, 0x4c, 0x50)
    );
    assert_eq!(
        at(22)[1].as_str().unwrap(),
        "imul ecx, edi, 0x68",
        "级位行 stride 0x68"
    );
    assert_eq!(
        at(24)[1].as_str().unwrap(),
        "cmp dword ptr [ecx + 0x4c], edx",
        "BuffID[] 界门"
    );
    assert_eq!(
        at(26)[1].as_str().unwrap(),
        "mov eax, dword ptr [ecx + 0x50]",
        "BuffID[] 基"
    );
    // 尾形态双臂 ret 8。
    assert_eq!(at(31)[1].as_str().unwrap(), "ret 8", "读数臂尾");
    assert_eq!(
        seq.last().unwrap().array().unwrap()[1].as_str().unwrap(),
        "ret 8",
        "出 0 臂尾"
    );
    // Aura +0x344 对称体（census 探针 walk）：4 条 push 0/push [ecx+0x50]/
    // call 0x6f3f6c10/ret。
    let pc = load_pin(PROBE_CEN);
    let walk = pc.get("body_walks").unwrap().get("0x6f3f6ae0").unwrap();
    let wseq = jarr(walk, "seq");
    assert_eq!(wseq.len(), 4, "对称体 4 条");
    assert_eq!(wseq[0].array().unwrap()[1].as_str().unwrap(), "push 0");
    assert_eq!(
        wseq[2].array().unwrap()[1].as_str().unwrap(),
        "call 0x6f3f6c10"
    );
    assert_eq!(
        wseq.last().unwrap().array().unwrap()[1].as_str().unwrap(),
        "ret"
    );
    assert_eq!(ao::FN_AURA_SYM_RELEASE, 0x6f3f_6ae0);
}

/// getter 段级模型行为（期望独立推导：五出 0 门＋读数）。
#[test]
fn s11_buff_id_get_behavior() {
    let ids = [0x21u32, 0x22, 0x23];
    let full = ao::BuffIdFetch {
        gate_2c: 1,
        rows_50: 2,
        ids_len_4c: 3,
        ids_50: &ids,
    };
    // 五出 0 门。
    assert_eq!(ao::buff_id_get(-1, 0, Some(&full)), 0, "signed 门：级位<0");
    assert_eq!(ao::buff_id_get(0, 0, None), 0, "查建空（表 None）");
    let closed = ao::BuffIdFetch {
        gate_2c: 0,
        rows_50: 2,
        ids_len_4c: 3,
        ids_50: &ids,
    };
    assert_eq!(ao::buff_id_get(0, 0, Some(&closed)), 0, "[表+0x2c]==0");
    assert_eq!(ao::buff_id_get(2, 0, Some(&full)), 0, "级位≥rows");
    let short = ao::BuffIdFetch {
        gate_2c: 1,
        rows_50: 2,
        ids_len_4c: 1,
        ids_50: &ids,
    };
    assert_eq!(ao::buff_id_get(0, 1, Some(&short)), 0, "idx≥ids_len");
    // 读数臂：ids[idx]。
    assert_eq!(ao::buff_id_get(0, 0, Some(&full)), 0x21);
    assert_eq!(ao::buff_id_get(0, 2, Some(&full)), 0x23);
    assert_eq!(ao::buff_id_get(1, 1, Some(&full)), 0x22, "级位行选择不越界");
    // 对称体调用形（0x6f3f6ae0）：level=[ecx+0x50]·idx=0。
    assert_eq!(ao::buff_id_get(1, 0, Some(&full)), ids[0]);
}

// ─────────────────────────
// S12 Modal 尾跳 thunk 销案
// ─────────────────────────

#[test]
fn s12_modal_tail_thunk() {
    // R555 S-CAL4 既档 join（R607 面六销案；摘要 P7 行全串）。
    assert_eq!(ao::FN_MODAL_TAIL_THUNK, 0x6f62_f7b0);
    assert_eq!(ao::MODAL_TAIL_THUNK_EXT, (0x6f62_f7b0, 0x6f62_f80f));
    assert_eq!(
        ao::MODAL_TAIL_THUNK_SHA,
        "7c5323b9762f680cfa41b6bc73c766690b16b7657297fa8e7f39788d3b320aa6"
    );
    // 摘要 P7 行 containment（sha 全串在档）。
    let sum = read_repo(SUM_OVR);
    assert!(
        sum.contains(
            "ret+cc(1) sha 7c5323b9762f680cfa41b6bc73c766690b16b7657297fa8e7f39788d3b320aa6"
        ),
        "P7 销案行"
    );
    // Modal 双体单条 jmp（census walk）＝s340/s344 同体。
    let pc = load_pin(PROBE_CEN);
    let walks = jobj(&pc, "body_walks");
    for b in [ao::MODAL_PAIR.0, ao::MODAL_PAIR.1] {
        let w = walks
            .get(&format!("{b:#x}"))
            .unwrap_or_else(|| panic!("walk 缺 {b:#x}"));
        let seq = jarr(w, "seq");
        assert_eq!(seq.len(), 1, "Modal 体 {b:#x} 单条");
        assert_eq!(
            seq[0].array().unwrap()[1].as_str().unwrap(),
            "jmp 0x6f62f7b0"
        );
    }
    assert_eq!(ao::MODAL_PAIR, (0x6f61_0f40, 0x6f61_11b0));
}

// ─────────────────────────
// S13 摘要关键行 containment（模型 ↔ 已登记摘要互证）
// ─────────────────────────

#[test]
fn s13_summary_headlines() {
    let so = read_repo(SUM_OVR);
    assert!(so.contains("10,903B/3,789 条全 SEQ 机读 PIN"), "P1 合计行");
    assert!(so.contains("同构族 8 组 22 体"), "同构族行");
    assert!(
        so.contains("E8 正 8 目标/213 站＋E9 正 3 目标/28 站＝零代码引用 61 目标"),
        "P5 封口行"
    );
    assert!(so.contains("内链六站"), "内链行");
    assert!(so.contains("Aura+0x340 覆写族 8 体"), "P4 Aura 行");
    assert!(so.contains("值取-分配族 10 体"), "P4 值取-分配行");
    assert!(so.contains("Storm 值域族 6 体"), "P4 Storm 行");
    assert!(so.contains("Attack 值域族 3 体"), "P4 Attack 行");
    assert!(so.contains("Build 族 7 体"), "P4 Build 行");
    assert!(so.contains("Sacrifice 两槽各自挂 Train 载荷"), "P4 链行");
    assert!(
        so.contains("[0x6f3f6c10,0x6f3f6c65) 85B/37 ret+cc(11) sha 24a591de"),
        "P6 getter 行"
    );
    assert!(so.contains("104/104 SELF-CHECK"), "探针自检行");
    let sc = read_repo(SUM_CEN);
    assert!(
        sc.contains("spell340 221／base340 55／aura340 6／inprog340 3／spell344 217／base344 56／noncode340 36／noncode344 38／非平凡(code:体)行 220"),
        "C1 分型行"
    );
    assert!(sc.contains("恰 134 种全 walk"), "C4 新体行");
    assert!(sc.contains("26/26 SELF-CHECK"), "探针自检行");
}
