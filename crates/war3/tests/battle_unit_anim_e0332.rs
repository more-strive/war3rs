//! E-0332 落码契约验收（UANIM-W 纯消费写码窗，2026-12-05；对局线——零 REA job、零 War3.exe 启动／attach）。
//!
//! 权威面＝`docs/evidence/e0332.md`「落码契约」1–9。验收输入/预期一律从三份在档摘要**机械解析**（不手抄）：
//! - `evidence/summaries/e0332-unitanim-static.txt`：S2.2 词表 64 行、S8 单位宿主请求站 18 行；
//! - `evidence/summaries/e0332-unitanim-emu.txt`：B2–B7 查表与分词、D 节 JASS native 端到端、E 节请求、
//!   F 节选序位级向量、G 节逐帧推进 53 帧读数、H0/H4 采样、I 节决策表；
//! - `evidence/summaries/e0332-unitanim-corpus.txt`：C2–C8 生效语料 742 件、C10 四模型登记。
//!
//! 语料缺席（`testdata/` 四 MPQ）＝相关用例 skip-with-reason 早退；`Game.dll` 在场且哈希过基线时跑锚址字节门。
//!
//! 口径：G 节读数＝引擎真字节逐帧执行值（探针 `Bench.draw`）；场景的请求序列与绘制时刻取自探针源
//! （`evidence/parsers/probe_e0332_unitanim_emu.py` sec_d／sec_e／sec_f／sec_g／sec_i），预期输出全部解析自摘要。
//! H4 出参位型解析为 float32 后对拍（容差 1e-5，沿 `anima_sampler_e0302` 口径）。

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use war3::glue::seqreq::SpriteRng;
use war3::model::MdlxModel;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;
use war3::render::anima::{self, SeqTime};
use war3::render::entity_render::{BindError, EntityRenderRegistry, ModelResource};
use war3::render::model3d::ModelMesh;
use war3::render::Skeleton;
use war3::world_entities::EntityId;
use war3::world_runtime::unit_anim::clock;
// UANIM-3 迁移（2026-12-06 消费刀；任务记录「方案」）：`BirthStandSecond`／`SwitchCallback`／`SwitchInputs`
// 随 R100 台架撤销——生命周期站走 `lifecycle::post_message`、切换回调输入走 `switch::UnitSide`、
// 事件登记走 `sprite_event`。
use war3::world_runtime::unit_anim::engine::{self, BidirectionalSecond, UNIT_REQUESTER_SITES};
use war3::world_runtime::unit_anim::lifecycle;
use war3::world_runtime::unit_anim::sprite_event::{self, EventCallback};
use war3::world_runtime::unit_anim::switch;
use war3::world_runtime::unit_anim::{
    jass, media, ring, wordtable, UnitAnim, UnitAnimGlobals, UnitMedia,
};
use war3::world_runtime::unit_attrs::{appearance, AnimRequest, UnitAttrState, UnitBoundaryEvent};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const EMU: &str = "evidence/summaries/e0332-unitanim-emu.txt";
const CORPUS: &str = "evidence/summaries/e0332-unitanim-corpus.txt";
const STATIC: &str = "evidence/summaries/e0332-unitanim-static.txt";
/// 三摘要 LF 归一 sha256（验收来源身份钉；UANIM-EV R98 登记件）。
const EMU_SHA256_LF: &str = "040d72aeacdd54315bd904cae85cc7d78e70cd878420f0bf9084fd2af202bfe9";
const CORPUS_SHA256_LF: &str = "8bfeabee25b990a5aa1f18f4dd26205de0bc55742b75306f03b0bfd0a9f9ced7";
const STATIC_SHA256_LF: &str = "d385a3ac0deb6cc47a3111c698c1e04f5838576260456c6927da7a15134294e9";
/// 覆盖序（生效档＝首个实含者）：语料探针 `CHAIN`。
const MPQ_CHAIN: [&str; 4] = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"];
/// F1／G 节每次首绘的对局毫秒（探针 `B.draw(u, 100000)`）。
const FIRST_DRAW_MS: i32 = 100_000;

// ─────────────────────────
// 摘要装载与解析小工具
// ─────────────────────────

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_lf(bytes: &[u8]) -> String {
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    hex(&common::sha256(&lf))
}

static SUMMARIES: std::sync::OnceLock<BTreeMap<&'static str, String>> = std::sync::OnceLock::new();

fn summary(rel: &'static str) -> &'static str {
    &SUMMARIES.get_or_init(|| {
        [EMU, CORPUS, STATIC]
            .into_iter()
            .map(|r| {
                let bytes =
                    std::fs::read(repo_root().join(r)).unwrap_or_else(|e| panic!("read {r}: {e}"));
                let text = String::from_utf8(bytes).unwrap_or_else(|e| panic!("utf8 {r}: {e}"));
                (r, text)
            })
            .collect()
    })[rel]
}

fn emu() -> &'static str {
    summary(EMU)
}

fn corpus() -> &'static str {
    summary(CORPUS)
}

fn statik() -> &'static str {
    summary(STATIC)
}

/// 以 `[PASS] <tag> ` 起首的摘要行。
fn pass_line<'a>(text: &'a str, tag: &str) -> &'a str {
    let prefix = format!("[PASS] {tag} ");
    text.lines()
        .find(|l| l.starts_with(&prefix))
        .unwrap_or_else(|| panic!("摘要缺 `{prefix}` 行"))
}

/// 以 `[PASS] <prefix>` 起首（其后紧跟非空格字符，如全角冒号）的摘要行。
fn pass_starts<'a>(text: &'a str, prefix: &str) -> &'a str {
    let head = format!("[PASS] {prefix}");
    text.lines()
        .find(|l| l.starts_with(&head))
        .unwrap_or_else(|| panic!("摘要缺 `{head}` 行"))
}

/// 数值 token（十进制／`0x`／负号 ASCII 或 U+2212）。
fn parse_num(tok: &str) -> i64 {
    let (neg, body) = match tok.strip_prefix('-').or_else(|| tok.strip_prefix('−')) {
        Some(b) => (true, b),
        None => (false, tok),
    };
    let mag = if let Some(h) = body.strip_prefix("0x") {
        i64::from_str_radix(h, 16).unwrap()
    } else {
        body.parse::<f64>().unwrap() as i64
    };
    if neg {
        -mag
    } else {
        mag
    }
}

fn num_token(rest: &str) -> &str {
    let start = rest
        .find(|c: char| !c.is_whitespace())
        .unwrap_or(rest.len());
    let body = &rest[start..];
    let end = body
        .char_indices()
        .find(|(_, c)| !(c.is_ascii_alphanumeric() || *c == '-' || *c == '−' || *c == '.'))
        .map_or(body.len(), |(i, _)| i);
    &body[..end]
}

/// 行内 `key` 之后的首个整数。
fn int_after(line: &str, key: &str) -> i64 {
    let at = line
        .find(key)
        .unwrap_or_else(|| panic!("缺锚 {key:?}：{line}"))
        + key.len();
    parse_num(num_token(&line[at..]))
}

/// 行内 `key` 之后的首个浮点（十进制）。
fn float_after(line: &str, key: &str) -> f64 {
    let at = line
        .find(key)
        .unwrap_or_else(|| panic!("缺锚 {key:?}：{line}"))
        + key.len();
    num_token(&line[at..]).parse::<f64>().unwrap()
}

#[derive(Debug, Clone, PartialEq)]
enum Lit {
    Int(i64),
    Float(f64),
    Str(String),
    List(Vec<Lit>),
    Name(String),
}

fn skip_ws(b: &[u8], mut i: usize) -> usize {
    while matches!(b.get(i), Some(b' ') | Some(b'\t')) {
        i += 1;
    }
    i
}

/// 摘要里 Python 字面量形的极小解析器：`[..]`／`(..)`／`'..'`／整数／浮点／名字。
fn parse_lit(s: &str, at: usize) -> Option<(Lit, usize)> {
    let b = s.as_bytes();
    let mut i = skip_ws(b, at);
    match b.get(i)? {
        b'[' | b'(' => {
            let close = if b[i] == b'[' { b']' } else { b')' };
            i += 1;
            let mut items = Vec::new();
            loop {
                i = skip_ws(b, i);
                if b.get(i) == Some(&close) {
                    return Some((Lit::List(items), i + 1));
                }
                let (item, ni) = parse_lit(s, i)?;
                items.push(item);
                i = skip_ws(b, ni);
                if b.get(i) == Some(&b',') {
                    i += 1;
                } else if b.get(i) != Some(&close) {
                    return None;
                }
            }
        }
        q @ (b'\'' | b'"') => {
            let start = i + 1;
            let end = (start..b.len()).find(|&k| b[k] == *q)?;
            Some((Lit::Str(s[start..end].to_string()), end + 1))
        }
        _ => {
            let mut neg = false;
            if b[i] == b'-' {
                neg = true;
                i += 1;
            } else if b[i] == 0xE2 {
                // U+2212 MINUS SIGN（E2 88 92）
                neg = true;
                i += 3;
            }
            let ds = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'.' || b[i] == b'_') {
                i += 1;
            }
            if i == ds || !(neg || b[ds].is_ascii_digit()) {
                return Some((Lit::Name(s[ds..i].to_string()), i));
            }
            let tok = &s[ds..i];
            if let Some(h) = tok.strip_prefix("0x") {
                let v = i64::from_str_radix(h, 16).ok()?;
                return Some((Lit::Int(if neg { -v } else { v }), i));
            }
            if tok.contains('.') {
                let v: f64 = tok.parse().ok()?;
                return Some((Lit::Float(if neg { -v } else { v }), i));
            }
            let v = tok.parse::<i64>().ok()?;
            Some((Lit::Int(if neg { -v } else { v }), i))
        }
    }
}

fn as_int(l: &Lit) -> i64 {
    match l {
        Lit::Int(v) => *v,
        Lit::Float(f) => *f as i64,
        other => panic!("非整数 {other:?}"),
    }
}

fn ints(l: &Lit) -> Vec<i64> {
    match l {
        Lit::List(items) => items.iter().map(as_int).collect(),
        other => panic!("非整数表 {other:?}"),
    }
}

fn u32s(v: &[i64]) -> Vec<u32> {
    v.iter().map(|&x| x as u32).collect()
}

/// 环字面量：`(记录旗, 首 id, 候选数, 候选媒体序列号)` 自头至尾。
type Ring = Vec<(i64, i64, Vec<i64>)>;

fn ring_item(l: &Lit) -> (i64, i64, Vec<i64>) {
    let Lit::List(items) = l else {
        panic!("非环记录 {l:?}")
    };
    assert_eq!(items.len(), 4, "环记录四元 {l:?}");
    (as_int(&items[0]), as_int(&items[1]), ints(&items[3]))
}

/// 行内 `锚` 之后紧跟（可夹空格）的 `[..]` 整数表，全部出现自左至右。
fn lists_after(line: &str, anchor: &str) -> Vec<Vec<i64>> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(p) = line[from..].find(anchor) {
        let at = from + p + anchor.len();
        let rest = line[at..].trim_start();
        // 「标签表仍 [..]」的「仍」。
        let rest = rest.strip_prefix('仍').unwrap_or(rest).trim_start();
        let rest = rest.strip_prefix('=').unwrap_or(rest).trim_start();
        if rest.starts_with('[') {
            if let Some((lit, _)) = parse_lit(rest, 0) {
                out.push(ints(&lit));
            }
        }
        from = at;
    }
    out
}

/// 行内全部环字面量（`环=[..]`／`环 [..]`；「环内候选」「环深」不算）。
fn rings_in(line: &str) -> Vec<Ring> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(p) = line[from..].find('环') {
        let at = from + p + '环'.len_utf8();
        let rest = line[at..].trim_start();
        let rest = rest.strip_prefix('=').unwrap_or(rest).trim_start();
        if rest.starts_with('[') {
            if let Some((Lit::List(items), _)) = parse_lit(rest, 0) {
                out.push(items.iter().map(ring_item).collect());
            }
        }
        from = at;
    }
    out
}

fn ring_of(a: &UnitAnim) -> Ring {
    a.records()
        .iter()
        .map(|r| {
            (
                i64::from(r.flags),
                i64::from(r.first_id),
                r.candidates.iter().map(|&c| c as i64).collect(),
            )
        })
        .collect()
}

/// C10 四模型登记（语料摘要）。
#[derive(Debug, Clone, PartialEq)]
struct C10Seq {
    idx: usize,
    name: String,
    start: u32,
    end: u32,
    len: u32,
    non_looping: u32,
    rarity: f32,
    ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
struct C10Model {
    key: String,
    archive: String,
    inner: String,
    sha: String,
    bytes: usize,
    version: u32,
    seqs: Vec<C10Seq>,
    glbs: Vec<u32>,
}

fn parse_c10_head(line: &str) -> C10Model {
    let head = &line["C10 ".len()..];
    let colon = head.find('：').expect("C10 头全角冒号");
    // 键取登记名的文件名段（`Units\Human\Footman\Footman.mdx` → `Footman.mdx`）。
    let key = head[..colon].rsplit('\\').next().unwrap().to_string();
    let body = &head[colon + '：'.len_utf8()..];
    let (archive, rest) = body.split_once(" 内 ").expect("C10 头「 内 」");
    let (inner, rest) = rest.split_once('，').expect("C10 头内档路径段");
    let rest = &rest["sha256=".len()..];
    let (sha, rest) = rest.split_once('，').expect("C10 头 sha256 段");
    let (size, rest) = rest.split_once('，').expect("C10 头字节数段");
    let version = rest.trim_start_matches('v').split('，').next().unwrap();
    C10Model {
        key,
        archive: archive.to_string(),
        inner: inner.to_string(),
        sha: sha.to_string(),
        bytes: size.trim_end_matches(" 字节").parse().expect("C10 字节数"),
        version: version.parse().expect("C10 版本"),
        seqs: Vec::new(),
        glbs: Vec::new(),
    }
}

fn parse_c10_seq(t: &str) -> C10Seq {
    let open = "SEQS[".len();
    let close = t[open..].find(']').unwrap() + open;
    let idx: usize = t[open..close].trim().parse().expect("SEQS 下标");
    let (Lit::Str(name), after_name) = parse_lit(t, t.find('\'').unwrap()).unwrap() else {
        panic!("SEQS 名非字符串：{t}")
    };
    let (span, _) = parse_lit(t, after_name).unwrap();
    let Lit::List(span) = span else {
        panic!("SEQS 区间非表：{t}")
    };
    let kv: Vec<&str> = t.split(' ').filter(|s| !s.is_empty()).collect();
    let val = |k: &str| -> &str {
        kv.iter()
            .find_map(|s| s.strip_prefix(k))
            .unwrap_or_else(|| panic!("SEQS 行缺 {k}：{t}"))
    };
    let ids: Vec<String> = val("ids={")
        .trim_end_matches('}')
        .split(',')
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    C10Seq {
        idx,
        name,
        start: as_int(&span[0]) as u32,
        end: as_int(&span[1]) as u32,
        len: val("len=").parse().unwrap(),
        non_looping: val("nonLooping=").parse().unwrap(),
        rarity: val("rarity=").parse().unwrap(),
        ids,
    }
}

fn c10_models() -> &'static BTreeMap<String, C10Model> {
    static MODELS: std::sync::OnceLock<BTreeMap<String, C10Model>> = std::sync::OnceLock::new();
    MODELS.get_or_init(|| {
        let mut out = BTreeMap::new();
        let mut cur: Option<C10Model> = None;
        for line in corpus().lines() {
            let t = line.trim_start();
            if line.starts_with("C10 ") {
                if let Some(m) = cur.take() {
                    out.insert(m.key.clone(), m);
                }
                cur = Some(parse_c10_head(line));
            } else if t.starts_with("SEQS[") {
                cur.as_mut()
                    .expect("SEQS 行先于 C10 头")
                    .seqs
                    .push(parse_c10_seq(t));
            } else if t.starts_with("GLBS=") {
                let (lit, _) = parse_lit(t, "GLBS=".len()).unwrap();
                cur.as_mut().expect("GLBS 行先于 C10 头").glbs = u32s(&ints(&lit));
            }
        }
        if let Some(m) = cur.take() {
            out.insert(m.key.clone(), m);
        }
        out
    })
}

fn media_of(m: &C10Model) -> UnitMedia {
    UnitMedia {
        seqs: m
            .seqs
            .iter()
            .map(|s| media::UnitSeqMeta::new(&s.name, s.start, s.end, s.non_looping != 0, s.rarity))
            .collect(),
        global_durs: m.glbs.clone(),
    }
}

fn footman() -> UnitMedia {
    media_of(&c10_models()["Footman.mdx"])
}

/// 真档提取＋解析（语料缺席＝`None`＝skip-with-reason）。
fn real_model(m: &C10Model) -> Option<MdlxModel> {
    let path = Path::new(INSTALL).join(&m.archive);
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&path).ok()?;
    let data = arch.read_file(&crypt, m.inner.as_bytes()).ok()?;
    assert_eq!(data.len(), m.bytes, "{} 档内字节数", m.key);
    assert_eq!(hex(&common::sha256(&data)), m.sha, "{} SHA-256", m.key);
    match war3::model::parse(&data) {
        Ok(model) => Some(model),
        Err(e) => {
            eprintln!("skip-with-reason: {} parse failed: {e}", m.key);
            None
        }
    }
}

/// 契约 7 的参照蒙皮（骨调色板 `T(−P)·W`；`anima_sampler_e0302` 同式）。
fn skin_bone(model: &MdlxModel, world: &[anima::Xform]) -> Vec<[f32; 5]> {
    let mesh = ModelMesh::build(model);
    let sk = Skeleton::build(model);
    let vn = anima::resolve_vertex_nodes(model, &sk).expect("组链解析");
    let palette: Vec<Vec<anima::PaletteEntry>> = vn
        .palette_members
        .iter()
        .map(|band| anima::build_bone_palette_band(band, world, sk.pivots()))
        .collect();
    mesh.vertices
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let e = vn
                .geoset_of_vertex
                .get(i)
                .and_then(|&s| palette.get(s))
                .and_then(|band| {
                    vn.group_of_vertex
                        .get(i)
                        .and_then(|&g| band.get(g as usize))
                });
            let p = match e {
                Some(e) => anima::palette_transform_vertex(e, [v[0], v[1], v[2]]),
                None => [v[0], v[1], v[2]],
            };
            [p[0], p[1], p[2], v[3], v[4]]
        })
        .collect()
}

fn anim_requests(st: &UnitAttrState) -> Vec<AnimRequest> {
    st.events
        .iter()
        .filter_map(|e| match e {
            UnitBoundaryEvent::AnimRequest { request, .. } => Some(request.clone()),
            _ => None,
        })
        .collect()
}

/// 媒体在场侧对边界载荷的消费（脚本域事件→按索引体／槽体重发／请求体）。
fn apply_request(a: &mut UnitAnim, md: &UnitMedia, req: &AnimRequest) {
    if let Some(index) = req.index {
        a.request_index(md, index, req.flag);
    } else if req.via_unit_slot {
        a.set_tags(req.ids.clone());
        a.slot_8c(md, req.ids[0], req.flag, 1);
    } else {
        a.request_ids(md, &req.ids, req.flag);
    }
}

fn emu_a1_sha() -> String {
    let l = pass_line(emu(), "A1");
    let at = l.find("sha256=").unwrap() + "sha256=".len();
    let end = l[at..].find('（').unwrap() + at;
    l[at..end].to_string()
}

/// 建精灵四写后的装载钟（G0：帧钟 99000）。
fn load_clock_ms() -> i32 {
    int_after(pass_line(emu(), "G0"), "置为帧钟 ") as i32
}

fn game_dll() -> Option<Vec<u8>> {
    let path = Path::new(INSTALL).join("Game.dll");
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let data = std::fs::read(&path).expect("读 Game.dll");
    assert_eq!(
        hex(&common::sha256(&data)),
        emu_a1_sha(),
        "Game.dll sha256 ≠ E-0332 A1 登记"
    );
    Some(data)
}

fn bytes_at<'a>(img: &'a PeImage, va: u32, n: usize) -> &'a [u8] {
    let rva = img
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#010x} 不在镜像"));
    img.read(rva, n)
        .unwrap_or_else(|| panic!("读 {va:#010x}×{n} 失败"))
}

fn u32_at(img: &PeImage, va: u32) -> u32 {
    let b = bytes_at(img, va, 4);
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn cstr_va<'a>(img: &'a PeImage, va: u32) -> &'a str {
    let rva = img
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#010x} 不在镜像"));
    img.cstr(rva, 64)
        .unwrap_or_else(|| panic!("读串 {va:#010x} 失败"))
}

/// NUL 结尾原始字节串（可含制表／回车／换行等非可打印字节——分隔符集串用）。
fn cbytes_va(img: &PeImage, va: u32) -> Vec<u8> {
    let window = bytes_at(img, va, 64);
    let end = window
        .iter()
        .position(|&b| b == 0)
        .unwrap_or_else(|| panic!("串 {va:#010x} 无 NUL"));
    window[..end].to_vec()
}

// ═══════════════════════════
// 验收来源身份
// ═══════════════════════════

#[test]
fn evidence_identity() {
    assert_eq!(
        sha256_lf(&std::fs::read(repo_root().join(EMU)).unwrap()),
        EMU_SHA256_LF
    );
    assert_eq!(
        sha256_lf(&std::fs::read(repo_root().join(CORPUS)).unwrap()),
        CORPUS_SHA256_LF
    );
    assert_eq!(
        sha256_lf(&std::fs::read(repo_root().join(STATIC)).unwrap()),
        STATIC_SHA256_LF
    );
    assert!(emu().trim_end().ends_with("断言 100/100"), "emu 摘要自检行");
    assert!(
        corpus().trim_end().ends_with("断言 29/29"),
        "corpus 摘要自检行"
    );
    assert!(
        statik().trim_end().ends_with("断言 258/258"),
        "static 摘要自检行"
    );
    assert!(
        statik().contains(&emu_a1_sha()),
        "static 摘要目标哈希同 emu A1"
    );
    // A4：全局 RNG 经 FUN_6f005600 播种＝[53705269, 387c2070]。
    let a4 = pass_line(emu(), "A4");
    let at = a4.find("播种＝").unwrap() + "播种＝".len();
    let end = a4[at..].find('（').unwrap() + at;
    let words: Vec<u32> = a4[at..end]
        .trim_matches(|c| c == '[' || c == ']')
        .split(',')
        .map(|s| u32::from_str_radix(s.trim(), 16).unwrap())
        .collect();
    assert_eq!(
        SpriteRng::default().state(),
        [words[0], words[1]],
        "A4 播种态"
    );
}

// ═══════════════════════════
// 契约 1：词表与两套分词
// ═══════════════════════════

#[test]
fn c1_word_table_matches_s22() {
    let rows: Vec<(i64, String, i64)> = statik()
        .lines()
        .filter(|l| l.trim_start().starts_with("id 0x"))
        .map(|l| {
            let t = l.trim();
            let (Lit::Str(word), _) = parse_lit(t, t.find('\'').unwrap()).unwrap() else {
                panic!("S2.2 词非字符串：{t}")
            };
            (int_after(t, "id "), word, int_after(t, "登记站 "))
        })
        .collect();
    assert_eq!(rows.len(), 64, "S2.2 词表 64 行");
    assert_eq!(wordtable::UNIT_WORD_TABLE.len(), 64);
    let mut ids: Vec<u32> = wordtable::UNIT_WORD_TABLE.iter().map(|w| w.id).collect();
    ids.sort_unstable();
    ids.dedup();
    // S2.2「64 项的 id 两两不同（0x00–0x3e 共 63 个＋0x80000000）」。
    assert_eq!(ids.len(), 64);
    assert_eq!(&ids[..63], &(0u32..=0x3e).collect::<Vec<u32>>());
    assert_eq!(ids[63], 0x8000_0000);
    for (i, (id, word, site)) in rows.iter().enumerate() {
        let w = &wordtable::UNIT_WORD_TABLE[i];
        assert_eq!(i64::from(w.id), *id, "S2.2 第 {i} 行 id");
        assert_eq!(w.word, *word, "S2.2 第 {i} 行词");
        assert_eq!(i64::from(w.site), *site, "S2.2 第 {i} 行登记站");
        assert!(
            i == 0 || wordtable::UNIT_WORD_TABLE[i - 1].site < w.site,
            "登记站升序"
        );
        assert_eq!(i64::from(wordtable::lookup_word(word, u32::MAX)), *id);
    }
}

/// 锚址字节门（`Game.dll` 在场）：登记体 64 站线性解码、两套分隔符集串、推进核三常数。
#[test]
fn c1_word_table_byte_gate() {
    let Some(data) = game_dll() else {
        return;
    };
    let img = PeImage::parse(&data).expect("Game.dll PE 解析");
    // 登记体 FUN_6f6a6f50：线性解码五种指令形态（mov ecx,[槽]／mov edx,串／push imm8／push imm32／call rel32），
    // 止于 ret——S2.1「无其他指令形态」；push 与两 mov 的相对次序可变（编译器提升）。
    let mut va = wordtable::WORD_TABLE_REGISTER_BODY;
    let mut rows: Vec<(u32, u32, u32, u32)> = Vec::new(); // (站, 串 VA, id, 目标)
    let (mut cur_str, mut cur_id) = (None::<u32>, None::<u32>);
    loop {
        let b = bytes_at(&img, va, 6);
        match b[0] {
            0xC3 => break,
            0x8B if b[1] == 0x0D => {
                assert_eq!(
                    u32_at(&img, va + 2),
                    wordtable::WORD_TABLE_SLOT,
                    "mov ecx,[词表槽] @ {va:#010x}"
                );
                va += 6;
            }
            0xBA => {
                cur_str = Some(u32_at(&img, va + 1));
                va += 5;
            }
            0x6A => {
                cur_id = Some(u32::from(b[1]));
                va += 2;
            }
            0x68 => {
                cur_id = Some(u32_at(&img, va + 1));
                va += 5;
            }
            0xE8 => {
                let rel = u32_at(&img, va + 1) as i32;
                rows.push((
                    va,
                    cur_str.expect("call 前已有 mov edx"),
                    cur_id.expect("call 前已有 push"),
                    (i64::from(va) + 5 + i64::from(rel)) as u32,
                ));
                va += 5;
            }
            other => panic!("词表登记体 {va:#010x} 出现未列指令形态 {other:#04x}"),
        }
        assert!(
            rows.len() <= 64 && va < wordtable::WORD_TABLE_REGISTER_BODY + 0x500,
            "登记体解码失界"
        );
    }
    assert_eq!(rows.len(), 64, "登记体 64 次登记");
    let last = wordtable::UNIT_WORD_TABLE[63].site;
    assert_eq!(va, last + 5, "登记体止于末站之后（0x6f6a73d3 ret）");
    for (i, (site, sva, id, target)) in rows.iter().enumerate() {
        let w = &wordtable::UNIT_WORD_TABLE[i];
        assert_eq!(*site, w.site, "第 {i} 站地址");
        assert_eq!(
            *target,
            wordtable::WORD_TABLE_REGISTER_FN,
            "第 {i} 站目标＝名表登记体"
        );
        assert_eq!(*id, w.id, "第 {i} 站 id");
        assert_eq!(cstr_va(&img, *sva), w.word, "第 {i} 站串");
    }
    // B6：两套分隔符集串（原始字节：含 \t\r\n）。
    let media_delims: Vec<u8> = wordtable::MEDIA_DELIMITERS
        .iter()
        .map(|c| *c as u8)
        .collect();
    assert_eq!(
        cbytes_va(&img, wordtable::MEDIA_DELIMITERS_VA),
        media_delims
    );
    assert_eq!(cbytes_va(&img, wordtable::JASS_DELIMITERS_VA), b" ");
    // A5：时间推进核三常数（毫秒系数／取整半单位／秒系数）。
    let a5 = pass_line(emu(), "A5");
    let body = &a5[a5.find('：').unwrap() + '：'.len_utf8()..];
    for seg in body.split('、') {
        let va = int_after(seg, "[") as u32;
        let tok = num_token(&seg[seg.find("]=").unwrap() + 2..]);
        let want: f32 = tok.trim_end_matches('f').parse().unwrap();
        assert_eq!(f32::from_bits(u32_at(&img, va)), want, "A5 常数 {va:#010x}");
    }
}

#[test]
fn c1_lookup_whole_string_case_insensitive() {
    // B3：大小写不敏感。
    let b3 = pass_line(emu(), "B3");
    let body = &b3[b3.find('：').unwrap() + '：'.len_utf8()..];
    for item in body.split('、') {
        let (word, id) = item.split_once("→").unwrap();
        assert_eq!(
            i64::from(wordtable::lookup_word(word, u32::MAX)),
            parse_num(id),
            "B3 {word}"
        );
    }
    // B4／B5：整串查表不分词，表外 ⇒ 调用方缺省。
    let b4 = pass_line(emu(), "B4");
    let default = int_after(b4, "（") as u32;
    let (Lit::Str(word4), _) = parse_lit(b4, b4.find('\'').unwrap()).unwrap() else {
        unreachable!()
    };
    assert_eq!(
        wordtable::lookup_word(&word4, default),
        default,
        "B4 {word4}"
    );
    let b5 = pass_line(emu(), "B5");
    let head = &b5[b5.find('：').unwrap() + '：'.len_utf8()..];
    let names = &head[..head.find(" 皆 ⇒").unwrap()];
    let at = b5.find("缺省（").unwrap() + "缺省（".len();
    let (Lit::List(defs), _) = parse_lit(b5, at).unwrap() else {
        unreachable!()
    };
    assert_eq!(defs.len(), 4, "B5 四例");
    for (item, want) in names.split('／').zip(&defs) {
        let Lit::Str(want) = want else {
            panic!("B5 缺省非串 {want:?}")
        };
        let word = if item == "空串" {
            String::new()
        } else {
            match parse_lit(item, 0).unwrap() {
                (Lit::Str(s), _) => s,
                other => panic!("B5 名非字符串 {other:?}"),
            }
        };
        assert_eq!(
            i64::from(wordtable::lookup_word(&word, default)),
            parse_num(want),
            "B5 {word:?}"
        );
    }
}

#[test]
fn c1_media_tokenizer_b7() {
    // B7：媒体侧分词 FUN_6f18e410——逐词查表、遇首个表外词即止（保留已解前缀）。
    let l = pass_line(emu(), "B7");
    let mut checked = 0;
    for item in l.split('；') {
        let Some(q0) = item.find('\'') else {
            continue;
        };
        let (Lit::Str(raw), after) = parse_lit(item, q0).unwrap() else {
            panic!("B7 名非字符串：{item}")
        };
        // 摘要为 Python repr：`\t`＝真制表符。
        let name = raw.replace("\\t", "\t");
        let arrow = item[after..].find("→").unwrap() + after + "→".len();
        let (Lit::List(steps), _) = parse_lit(item, arrow).unwrap() else {
            panic!("B7 步骤非表：{item}")
        };
        let mut ok_ids = Vec::new();
        for step in &steps {
            let Lit::List(pair) = step else {
                panic!("B7 步骤非二元：{step:?}")
            };
            match &pair[1] {
                Lit::Int(id) => {
                    assert_eq!(as_int(&pair[0]), 1, "B7 已解步 {step:?}");
                    ok_ids.push(*id);
                }
                Lit::Name(n) if n == "None" => {
                    assert_eq!(as_int(&pair[0]), 0, "B7 表外步 {step:?}")
                }
                other => panic!("B7 步骤 {other:?}"),
            }
        }
        // 「遇表外词止」的判据取语料探针 C7 的口径（存在表外的非空词），不取 B7 追踪尾步：追踪在全词入表的名后
        // 亦带 `(0, None)`（'Stand Alternate'），而 'stand victory' 不带——尾步＝游标到串尾的返回，非止步信号。
        let mut stopped = false;
        for tok in name.split(|c| wordtable::MEDIA_DELIMITERS.contains(&c)) {
            if !tok.is_empty() && wordtable::lookup_word(tok, u32::MAX) == u32::MAX {
                stopped = true;
            }
        }
        let mut sorted = ok_ids.clone();
        sorted.sort_unstable();
        sorted.dedup();
        let got = wordtable::media_id_set(&name);
        assert_eq!(got.ids, u32s(&sorted), "B7 {name:?} 已解前缀");
        assert_eq!(got.stopped, stopped, "B7 {name:?} 是否遇表外词止");
        checked += 1;
    }
    assert_eq!(checked, 7, "B7 七例");
}

/// D 节行：native、名、第二实参、请求 id 向量、标签表、环、稀有度旗、对象数据 animProps 词。
struct DRow {
    name: String,
    arg2: Option<String>,
    ids: Vec<i64>,
    tags: Vec<i64>,
    ring: Ring,
    flag: Option<u32>,
    props: Vec<u32>,
}

fn d_rows(native: &str) -> Vec<DRow> {
    let prefix = format!("[PASS] D {native}(");
    emu()
        .lines()
        .filter(|l| l.starts_with(&prefix))
        .map(|l| {
            let (Lit::List(args), _) = parse_lit(l, prefix.len() - 1).unwrap() else {
                panic!("D 实参非表：{l}")
            };
            let Lit::Str(name) = &args[0] else {
                panic!("D 首实参非串：{l}")
            };
            let arg2 = args.get(1).map(|a| match a {
                Lit::Int(v) => v.to_string(),
                Lit::Name(n) => n.clone(),
                other => panic!("D 第二实参 {other:?}"),
            });
            let ids = lists_after(l, "请求 id 向量").into_iter().next().unwrap();
            let tags = lists_after(l, "单位标签表").into_iter().next().unwrap();
            let ring = rings_in(l).into_iter().next().unwrap();
            let flag = l.contains("旗 0x").then(|| int_after(l, "旗 ") as u32);
            let props: Vec<u32> = l
                .find("animProps=[")
                .map(|at| {
                    let (lit, _) = parse_lit(l, at + "animProps=".len()).unwrap();
                    match lit {
                        Lit::List(items) => items
                            .iter()
                            .map(|i| match i {
                                Lit::Str(s) | Lit::Name(s) => wordtable::lookup_word(s, u32::MAX),
                                other => panic!("animProps 词 {other:?}"),
                            })
                            .collect(),
                        other => panic!("animProps 非表 {other:?}"),
                    }
                })
                .unwrap_or_default();
            DRow {
                name: name.clone(),
                arg2,
                ids,
                tags,
                ring,
                flag,
                props,
            }
        })
        .collect()
}

/// D 节 Set 族九例：JASS 侧分词体 `FUN_6f1f84b0`（只按空格切、逐词整串查表、表外词取 4）＋对象数据 animProps 词 →
/// 请求体。环＝执行读数（可观测量）；标签表不被 native 改写。
///
/// 摘要「请求 id 向量」列＝探针 `case()` 的**期望入参**（用于算期望环），不是执行读数：`'Stand - 2'` 一列写 [4,4]，
/// 而按同条规则与 S3 pins（split→lookup(缺省 4)→push 循环、无去重）三词得 [4,4,4]——两种向量的环读数同值，执行面
/// 不可判。产品按规则实现；该列分歧登记为 E-0332 勘误候选（待取证窗以向量长度可观测量定谳）。
#[test]
fn c1_jass_tokenize_d_vectors() {
    let md = footman();
    let rows = d_rows("SetUnitAnimation");
    assert_eq!(rows.len(), 9, "D Set 族九例");
    let mut label_divergent = 0;
    for r in &rows {
        let ids: Vec<u32> = wordtable::jass_tokenize(&r.name)
            .into_iter()
            .chain(r.props.iter().copied())
            .collect();
        let mut a = UnitAnim::new(&md, load_clock_ms());
        a.request_ids(&md, &ids, jass::NATIVE_FLAG_SET);
        assert_eq!(ring_of(&a), r.ring, "D {:?} 环", r.name);
        assert_eq!(a.tags(), &[0], "D {:?} 标签表不被 native 改写", r.name);
        let got: Vec<i64> = ids.iter().map(|&x| i64::from(x)).collect();
        if got != r.ids {
            label_divergent += 1;
            eprintln!(
                "D {:?}：规则向量 {got:?} ≠ 摘要列 {:?}（探针期望入参；环读数两者同值）",
                r.name, r.ids
            );
        }
    }
    assert_eq!(
        label_divergent, 1,
        "摘要「请求 id 向量」列与规则向量的分歧例数（应仅 'Stand - 2'）"
    );
    assert_eq!(
        wordtable::jass_tokenize("Stand - 2"),
        vec![4, 4, 4],
        "规则向量：三词各取缺省 4"
    );
}

// ═══════════════════════════
// 契约 2：媒体记录
// ═══════════════════════════

/// emu「D–G 用模」行的 Footman SEQS 与语料摘要 C10 互证（两份摘要同一模型）。
#[test]
fn c2_footman_seqs_cross_checked_between_summaries() {
    let line = emu()
        .lines()
        .find(|l| l.starts_with("D–G 用模："))
        .expect("emu「D–G 用模」行");
    let at = line.find("SEQS：").unwrap() + "SEQS：".len();
    let rows: Vec<(usize, String, u32, u32, bool, f32)> = line[at..]
        .split('；')
        .map(|item| {
            // `…[0] 'Stand - 1' [167,1667) 循环 r0`
            let idx = parse_num(num_token(&item[item.find('[').unwrap() + 1..])) as usize;
            let (Lit::Str(name), after) = parse_lit(item, item.find('\'').unwrap()).unwrap() else {
                panic!("用模行名非串：{item}")
            };
            let open = item[after..].find('[').unwrap() + after;
            let start = parse_num(num_token(&item[open + 1..])) as u32;
            let comma = item[open..].find(',').unwrap() + open;
            let end = parse_num(num_token(&item[comma + 1..])) as u32;
            let rest = item[comma + 1..].trim_start();
            let rest = rest[rest.find(')').unwrap() + 1..].trim_start();
            let looping = if rest.starts_with("循环") {
                true
            } else {
                assert!(rest.starts_with("非循环"), "用模行循环位：{item}");
                false
            };
            (
                idx,
                name,
                start,
                end,
                looping,
                float_after(rest, " r") as f32,
            )
        })
        .collect();
    let c10 = &c10_models()["Footman.mdx"];
    assert_eq!(rows.len(), c10.seqs.len(), "Footman SEQS 条数两摘要一致");
    for (r, s) in rows.iter().zip(&c10.seqs) {
        assert_eq!(
            (r.0, &r.1, r.2, r.3),
            (s.idx, &s.name, s.start, s.end),
            "Footman SEQS[{}]",
            s.idx
        );
        assert_eq!(r.4, s.non_looping == 0, "Footman SEQS[{}] 循环位", s.idx);
        assert_eq!(r.5, s.rarity, "Footman SEQS[{}] 稀有度", s.idx);
    }
}

/// C10 四模型登记 → 媒体记录（id 集／循环位／区间／时长位型／权重）；真档在场时 `from_model` 全等（C1–C4 的四个用模）。
#[test]
fn c2_c10_media_records() {
    let models = c10_models();
    assert_eq!(models.len(), 4, "C10 四模型");
    let mut real_checked = 0;
    for m in models.values() {
        assert_eq!(
            m.seqs.len(),
            m.seqs.last().map_or(0, |s| s.idx + 1),
            "{} SEQS 下标连续",
            m.key
        );
        let md = media_of(m);
        assert_eq!(md.len(), m.seqs.len());
        assert_eq!(md.global_durs(), m.glbs.as_slice(), "{} GLBS", m.key);
        for (s, meta) in m.seqs.iter().zip(&md.seqs) {
            let mut want: Vec<u32> = s
                .ids
                .iter()
                .map(|w| wordtable::lookup_word(w, u32::MAX))
                .collect();
            want.sort_unstable();
            assert_eq!(meta.ids, want, "{} SEQS[{}] id 集", m.key, s.idx);
            assert_eq!(
                meta.non_looping,
                s.non_looping != 0,
                "{} SEQS[{}] 循环位",
                m.key,
                s.idx
            );
            assert_eq!(
                (meta.start_ms, meta.end_ms),
                (s.start, s.end),
                "{} SEQS[{}] 区间",
                m.key,
                s.idx
            );
            assert_eq!(meta.len_ms(), s.len, "{} SEQS[{}] 区间长", m.key, s.idx);
            // 权重＝`1.0f / (float)pow(2.0, rarity)`；时长＝`(end−start)/1000` 的正确舍入 float32。
            assert_eq!(
                meta.weight.to_bits(),
                war3::glue::seqreq::rarity_to_weight(s.rarity).to_bits(),
                "{} SEQS[{}] 权重",
                m.key,
                s.idx
            );
            let dur = (f64::from(s.len) / 1000.0) as f32;
            assert_eq!(
                meta.duration_sec().to_bits(),
                dur.to_bits(),
                "{} SEQS[{}] 时长",
                m.key,
                s.idx
            );
        }
        if let Some(real) = real_model(m) {
            assert_eq!(
                UnitMedia::from_model(&real),
                md,
                "{} 媒体记录 vs 真模型",
                m.key
            );
            assert_eq!(real.version, Some(m.version), "{} 版本", m.key);
            real_checked += 1;
        }
    }
    if real_checked > 0 {
        eprintln!("c2: C10 真档媒体记录对拍 {real_checked}/4");
    }
}

fn trim_ascii(b: &[u8]) -> &[u8] {
    let s = b
        .iter()
        .position(|c| !c.is_ascii_whitespace())
        .unwrap_or(b.len());
    let e = b
        .iter()
        .rposition(|c| !c.is_ascii_whitespace())
        .map_or(b.len(), |i| i + 1);
    &b[s..e]
}

/// 生效件表：四档 `(listfile)` 并集中的 `units\**\*.mdx`（名归一小写）→ 生效档下标（覆盖序内首个实含者）。
fn load_units(crypt: &CryptTable, archs: &mut [Archive]) -> Option<Vec<(Vec<u8>, usize)>> {
    let mut files: BTreeMap<Vec<u8>, ()> = BTreeMap::new();
    for arch in archs.iter_mut() {
        let list = arch.read_file(crypt, b"(listfile)").ok()?;
        for ln in list.split(|&b| b == b'\n') {
            let ln = trim_ascii(ln);
            let low = ln.to_ascii_lowercase();
            if low.starts_with(b"units\\") && low.ends_with(b".mdx") {
                files.insert(low, ());
            }
        }
    }
    let mut out = Vec::new();
    for name in files.keys() {
        let effective = archs
            .iter()
            .position(|a| a.find(crypt, name.as_slice()).is_some())
            .expect("listfile 名在四档均不可寻");
        out.push((name.clone(), effective));
    }
    Some(out)
}

fn word_of(id: u32) -> &'static str {
    wordtable::UNIT_WORD_TABLE
        .iter()
        .find(|w| w.id == id)
        .unwrap_or_else(|| panic!("词表无 id {id:#x}"))
        .word
}

fn top_by_count<K: Ord + Clone>(h: &BTreeMap<K, usize>, n: usize) -> Vec<(K, usize)> {
    let mut v: Vec<(K, usize)> = h.iter().map(|(k, &c)| (k.clone(), c)).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    v.truncate(n);
    v
}

/// 语料清点 C2–C8：742 生效件逐件解析，序列统计、分词模型、九请求覆盖、属性词对、多词直方图。
#[test]
fn c2_corpus_units() {
    let mut archs = Vec::new();
    for a in MPQ_CHAIN {
        let path = Path::new(INSTALL).join(a);
        if !path.exists() {
            eprintln!("skip-with-reason: corpus missing: {}", path.display());
            return;
        }
        let Some(arch) = Archive::open(&path).ok() else {
            eprintln!("skip-with-reason: {a} open failed");
            return;
        };
        archs.push(arch);
    }
    let crypt = CryptTable::new();
    let Some(units) = load_units(&crypt, &mut archs) else {
        eprintln!("skip-with-reason: (listfile) 读取失败");
        return;
    };
    // C2：生效件数与逐档计数。
    let c2 = corpus().lines().find(|l| l.starts_with("C2 ")).unwrap();
    assert_eq!(
        units.len(),
        int_after(c2, "生效件 ") as usize,
        "C2 生效件数"
    );
    let per: Vec<usize> = c2[c2.find('：').unwrap()..]
        .split('，')
        .map(|seg| int_after(seg, "=") as usize)
        .collect();
    for (ai, want) in per.iter().enumerate() {
        assert_eq!(
            units.iter().filter(|(_, a)| *a == ai).count(),
            *want,
            "C2 {} 生效件数",
            MPQ_CHAIN[ai]
        );
    }
    // C3／C4：逐件结构化解析、版本直方图。
    let mut models: Vec<MdlxModel> = Vec::with_capacity(units.len());
    for (name, ai) in &units {
        let data = archs[*ai]
            .read_file(&crypt, name)
            .unwrap_or_else(|e| panic!("解档 {} 失败：{e}", String::from_utf8_lossy(name)));
        let model = war3::model::parse(&data)
            .unwrap_or_else(|e| panic!("解析 {} 失败：{e}", String::from_utf8_lossy(name)));
        models.push(model);
    }
    let c3 = pass_line(corpus(), "C3");
    let closed = &c3[c3.find("闭合：").unwrap() + "闭合：".len()..];
    let (ok3, all3) = (parse_num(num_token(closed)), int_after(closed, "/"));
    assert_eq!(
        (models.len(), units.len()),
        (ok3 as usize, all3 as usize),
        "C3 结构化解析闭合"
    );
    let c4 = pass_line(corpus(), "C4");
    let (ver4, n4) = (
        int_after(c4, "直方图：v") as u32,
        int_after(c4, "=") as usize,
    );
    assert_eq!(
        models.iter().filter(|m| m.version == Some(ver4)).count(),
        n4,
        "C4 版本直方图"
    );

    // C6：序列统计与两张直方图。
    let mut nnon = 0;
    let mut nrar = 0;
    let mut nsync = 0;
    let mut nzero = 0;
    let mut nneg = 0;
    let mut nameh: BTreeMap<String, usize> = BTreeMap::new();
    let mut rarh: BTreeMap<(String, u32), usize> = BTreeMap::new();
    for s in models.iter().flat_map(|m| &m.sequences) {
        nnon += usize::from(s.non_looping & 1 != 0);
        nrar += usize::from(s.rarity != 0.0);
        nsync += usize::from(s.sync_point != 0);
        nzero += usize::from(s.interval.0 == s.interval.1);
        nneg += usize::from(s.interval.1 < s.interval.0);
        *nameh.entry(s.name.clone()).or_default() += 1;
        if s.rarity != 0.0 {
            *rarh
                .entry((s.name.clone(), s.rarity.to_bits()))
                .or_default() += 1;
        }
    }
    let c6 = corpus()
        .lines()
        .find(|l| l.starts_with("C6 序列 "))
        .unwrap();
    assert_eq!(
        models.iter().map(|m| m.sequences.len()).sum::<usize>(),
        int_after(c6, "C6 序列 ") as usize
    );
    assert_eq!(nnon, int_after(c6, "置位 ") as usize, "C6 nonLooping 置位");
    assert_eq!(
        models.iter().map(|m| m.sequences.len()).sum::<usize>() - nnon,
        int_after(c6, "未置 ") as usize,
        "C6 nonLooping 未置"
    );
    assert_eq!(nrar, int_after(c6, "rarity≠0 共 ") as usize, "C6 rarity≠0");
    assert_eq!(
        nsync,
        int_after(c6, "syncPoint≠0 共 ") as usize,
        "C6 syncPoint≠0"
    );
    assert_eq!(
        nzero,
        int_after(c6, "end==start ") as usize,
        "C6 end==start"
    );
    assert_eq!(nneg, int_after(c6, "end<start ") as usize, "C6 end<start");
    let rh = corpus()
        .lines()
        .find(|l| l.starts_with("C6 rarity≠0 的（序列名, rarity）前 "))
        .unwrap();
    let want_rar: Vec<(String, f32, i64)> = rh[rh.find("：").unwrap()..]
        .split('，')
        .map(|seg| {
            let (Lit::Str(name), _) = parse_lit(seg, seg.find('\'').unwrap()).unwrap() else {
                panic!()
            };
            let (r, c) = seg[seg.find('×').unwrap() + '×'.len_utf8()..]
                .split_once('=')
                .unwrap();
            (name, r.trim().parse().unwrap(), parse_num(c))
        })
        .collect();
    let got_rar: Vec<(String, f32, i64)> = top_by_count(&rarh, want_rar.len())
        .into_iter()
        .map(|((n, bits), c)| (n, f32::from_bits(bits), c as i64))
        .collect();
    assert_eq!(got_rar, want_rar, "C6 rarity≠0 前 24");
    let nh = corpus()
        .lines()
        .find(|l| l.starts_with("C6 序列名直方图前 "))
        .unwrap();
    let want_names: Vec<(String, i64)> = nh[nh.find("：").unwrap()..]
        .split('，')
        .map(|seg| {
            let (Lit::Str(name), _) = parse_lit(seg, seg.find('\'').unwrap()).unwrap() else {
                panic!()
            };
            (name, int_after(seg, "="))
        })
        .collect();
    let got_names: Vec<(String, i64)> = top_by_count(&nameh, want_names.len())
        .into_iter()
        .map(|(n, c)| (n, c as i64))
        .collect();
    assert_eq!(got_names, want_names, "C6 序列名前 40");
    let dn = corpus()
        .lines()
        .find(|l| l.starts_with("C6 不同序列名 "))
        .unwrap();
    assert_eq!(
        nameh.len(),
        int_after(dn, "不同序列名 ") as usize,
        "C6 不同序列名数"
    );

    // C7：分词模型（产品 media_id_set）——全词入表／遇表外词止／空集与表外词前 24。
    let mut full = 0;
    let mut empty = 0;
    let mut unknown: BTreeMap<String, usize> = BTreeMap::new();
    let mut idsets: Vec<Vec<Option<Vec<u32>>>> = Vec::with_capacity(models.len());
    for m in &models {
        let mut sets = Vec::with_capacity(m.sequences.len());
        for s in &m.sequences {
            let got = wordtable::media_id_set(&s.name);
            empty += usize::from(got.ids.is_empty());
            let stop = s
                .name
                .split(|c| wordtable::MEDIA_DELIMITERS.contains(&c))
                .filter(|t| !t.is_empty())
                .find(|t| wordtable::lookup_word(t, u32::MAX) == u32::MAX);
            match stop {
                Some(t) => *unknown.entry(t.to_string()).or_default() += 1,
                None => full += 1,
            }
            assert_eq!(got.stopped, stop.is_some(), "C7 {:?} 遇表外词止", s.name);
            sets.push(Some(got.ids));
        }
        idsets.push(sets);
    }
    let nseq = int_after(c6, "C6 序列 ") as usize;
    let c7 = corpus()
        .lines()
        .find(|l| l.starts_with("C7 序列 id 集"))
        .unwrap();
    assert_eq!(full, int_after(c7, "全词入表 ") as usize, "C7 全词入表");
    assert_eq!(
        unknown.values().sum::<usize>(),
        int_after(c7, "遇表外词止 ") as usize,
        "C7 遇表外词止"
    );
    assert_eq!(
        full + unknown.values().sum::<usize>(),
        nseq,
        "C7 二分之和＝序列数"
    );
    assert_eq!(empty, int_after(c7, "空集 ") as usize, "C7 空集");
    let unk_at = c7.find("表外词前 ").unwrap();
    let want_unknown: Vec<(String, i64)> = c7[unk_at..]
        .split('，')
        .filter_map(|seg| {
            let at = seg.find('\'')?;
            let (Lit::Str(word), _) = parse_lit(seg, at)? else {
                return None;
            };
            Some((word, int_after(seg, "=")))
        })
        .collect();
    let got_unknown: Vec<(String, i64)> = top_by_count(&unknown, want_unknown.len())
        .into_iter()
        .map(|(w, c)| (w, c as i64))
        .collect();
    assert_eq!(got_unknown, want_unknown, "C7 表外词前 24");

    // C8：九请求覆盖（匹配核 match_candidates 对语料探针的参考模型 ref_match_ce0）。
    let prim: [u32; 9] = [0, 1, 2, 3, 4, 5, 6, 7, 9];
    let base: Vec<Vec<Vec<usize>>> = idsets
        .iter()
        .map(|sets| {
            prim.iter()
                .map(|&p| war3::glue::seqreq::match_candidates(sets, &[p], false))
                .collect()
        })
        .collect();
    let req_lines: Vec<&str> = corpus()
        .lines()
        .filter(|l| l.starts_with("[PASS] C8 请求 {"))
        .collect();
    assert_eq!(req_lines.len(), 9, "C8 九请求行");
    for line in req_lines {
        let id = int_after(line, "id ") as u32;
        let k = prim.iter().position(|&p| p == id).unwrap();
        let mut c = [0usize; 3];
        for b in &base {
            c[match b[k].len() {
                0 => 0,
                1 => 1,
                _ => 2,
            }] += 1;
        }
        assert_eq!(
            c[0],
            int_after(line, "零候选 ") as usize,
            "C8 {{{}}} 零候选",
            word_of(id)
        );
        assert_eq!(
            c[1],
            int_after(line, "单候选 ") as usize,
            "C8 {{{}}} 单候选",
            word_of(id)
        );
        assert_eq!(
            c[2],
            int_after(line, "多候选 ") as usize,
            "C8 {{{}}} 多候选",
            word_of(id)
        );
    }
    // C8：加一个属性词后候选集改变的（主词+属性词→件数；主词按九请求序、属性词按 id 升序）。
    let mut all_ids: Vec<u32> = wordtable::UNIT_WORD_TABLE
        .iter()
        .map(|w| w.id)
        .filter(|&i| i != 0x8000_0000)
        .collect();
    all_ids.sort_unstable();
    let mut pairs: Vec<(String, String, i64)> = Vec::new();
    for (k, &p) in prim.iter().enumerate() {
        for &q in all_ids.iter().filter(|&&q| q != p) {
            let n = idsets
                .iter()
                .zip(&base)
                .filter(|(sets, b)| {
                    war3::glue::seqreq::match_candidates(sets, &[p, q], false) != b[k]
                })
                .count();
            if n > 0 {
                pairs.push((word_of(p).to_string(), word_of(q).to_string(), n as i64));
            }
        }
    }
    let pl = corpus()
        .lines()
        .find(|l| l.starts_with("C8 加一个属性词后候选集改变的"))
        .unwrap();
    let want_pairs: Vec<(String, String, i64)> = pl[pl.find("）：").unwrap() + "）：".len()..]
        .split('，')
        .map(|seg| {
            let (pq, c) = seg.rsplit_once('=').unwrap();
            let (p, q) = pq.split_once('+').unwrap();
            (p.to_string(), q.to_string(), parse_num(c))
        })
        .collect();
    assert_eq!(pairs, want_pairs, "C8 属性词对");
    // C8：多词 id 集（按词）直方图前 40。
    let mut alts: BTreeMap<String, usize> = BTreeMap::new();
    for sets in &idsets {
        for ids in sets.iter().flatten() {
            if ids.len() > 1 {
                *alts
                    .entry(
                        ids.iter()
                            .map(|&i| word_of(i))
                            .collect::<Vec<_>>()
                            .join(" "),
                    )
                    .or_default() += 1;
            }
        }
    }
    let ml = corpus()
        .lines()
        .find(|l| l.starts_with("C8 多词 id 集（按词）直方图："))
        .unwrap();
    let want_alts: Vec<(String, i64)> = ml[ml.find("：").unwrap() + "：".len()..]
        .split('，')
        .map(|seg| {
            let (k, c) = seg.rsplit_once('=').unwrap();
            (k.to_string(), parse_num(c))
        })
        .collect();
    let got_alts: Vec<(String, i64)> = top_by_count(&alts, want_alts.len())
        .into_iter()
        .map(|(k, c)| (k, c as i64))
        .collect();
    assert_eq!(got_alts, want_alts, "C8 多词直方图前 40");
    eprintln!(
        "c2: 语料 {} 件 {} 序列；九请求／属性词对 {}／多词直方图 {} 条对拍",
        units.len(),
        nseq,
        pairs.len(),
        want_alts.len()
    );
}

// ═══════════════════════════
// 契约 3：请求与请求环
// ═══════════════════════════

#[test]
fn c3_e_requests_via_unit_slots() {
    let md = footman();
    let near = |a: f32, b: f64| (f64::from(a) - b).abs() < 1e-6;
    let tags = |l: &str| -> Vec<u32> { u32s(&lists_after(l, "标签表")[0]) };

    // E1：槽 +0x8c(4, 0, 1)——主标签写入、三候选、返回首候选时长。
    let l = pass_line(emu(), "E1");
    let mut a = UnitAnim::new(&md, load_clock_ms());
    let d = a.slot_8c(&md, 4, 0, 1);
    assert!(near(d, float_after(l, "首候选时长 ")), "E1 返回 {d}");
    assert_eq!(a.tags().to_vec(), tags(l), "E1 标签表");
    assert_eq!(ring_of(&a), rings_in(l)[0], "E1 环");
    // E2／E3：极端权重过滤（0x10 留最大、0x20 留最小；不入记录旗）。
    let l = pass_line(emu(), "E2");
    a.slot_8c(&md, 4, 0x10, 1);
    assert_eq!(ring_of(&a), rings_in(l)[0], "E2 环");
    let l = pass_line(emu(), "E3");
    let d = a.slot_8c(&md, 4, 0x20, 1);
    assert!(near(d, float_after(l, "时长 ")), "E3 返回 {d}");
    assert_eq!(ring_of(&a), rings_in(l)[0], "E3 环");
    // E4：零匹配——新记录弹出、环保持、返回 0.0、主标签仍写入。
    let l = pass_line(emu(), "E4");
    let before = ring_of(&a);
    assert_eq!(a.slot_8c(&md, 9, 0, 1), 0.0, "E4 返回");
    assert_eq!(ring_of(&a), before, "E4 环保持");
    assert_eq!(ring_of(&a), rings_in(l)[0]);
    assert_eq!(a.tags().to_vec(), tags(l), "E4 主标签仍写入");
    // E5：0x10|0x20 同给——单候选不变。
    let l = pass_line(emu(), "E5");
    a.slot_8c(&md, 1, 0x10 | 0x20, 1);
    assert_eq!(ring_of(&a), rings_in(l)[0], "E5 环");

    let mut g = UnitAnimGlobals::default();
    // E6：槽 +0x90（旗|1）——当前记录循环 ⇒ 旗 1 的新记录被弃；旗 2 ⇒ 入队。
    let l = pass_line(emu(), "E6");
    let rings = rings_in(l);
    assert_eq!(rings.len(), 2, "E6 两环");
    let mut a = UnitAnim::new(&md, load_clock_ms());
    a.slot_8c(&md, 4, 0x10, 1);
    a.draw(&mut g, &md, FIRST_DRAW_MS);
    a.slot_90(&md, 5, 0, 1);
    assert_eq!(ring_of(&a), rings[0], "E6 旗 1 被弃");
    a.slot_90(&md, 5, 2, 1);
    assert_eq!(ring_of(&a), rings[1], "E6 旗 2 入队");
    // E7：旗 1 排在非循环头之后 ⇒ 入队。
    let l = pass_line(emu(), "E7");
    let mut a = UnitAnim::new(&md, load_clock_ms());
    a.slot_8c(&md, 1, 0, 1);
    a.draw(&mut g, &md, FIRST_DRAW_MS);
    a.slot_90(&md, 5, 0, 1);
    assert_eq!(ring_of(&a), rings_in(l)[0], "E7 环");
    // E8：旗 0 替换——队列截到深 1。
    let l = pass_line(emu(), "E8");
    let mut a = UnitAnim::new(&md, load_clock_ms());
    a.slot_8c(&md, 4, 0x10, 1);
    a.slot_8c(&md, 1, 0x10, 1);
    assert_eq!(ring_of(&a), rings_in(l)[0], "E8 环");

    // E9：按索引体 FUN_6f186820(sprite, idx, 0)——记录首 id −2、候选 [idx]；越界记录弹出。
    let l = pass_line(emu(), "E9");
    let first_id = int_after(l, "首 id=");
    let at = l.find("读数 ").unwrap() + "读数 ".len();
    let (Lit::List(reads), _) = parse_lit(l, at).unwrap() else {
        unreachable!()
    };
    assert_eq!(reads.len(), 5, "E9 五读数");
    for r in &reads {
        let Lit::List(pair) = r else {
            panic!("E9 读数非二元：{r:?}")
        };
        let index = as_int(&pair[0]) as u32;
        let Lit::Float(dur) = pair[1] else {
            panic!("E9 时长非浮点：{pair:?}")
        };
        let mut a = UnitAnim::new(&md, load_clock_ms());
        let d = a.request_index(&md, index, jass::NATIVE_FLAG_BY_INDEX);
        assert!(near(d, dur), "E9 idx {index} 返回 {d}");
        if dur == 0.0 {
            assert!(a.records().is_empty(), "E9 idx {index} 越界记录弹出");
        } else {
            assert_eq!(
                ring_of(&a),
                vec![(0, first_id, vec![i64::from(index)])],
                "E9 idx {index} 环"
            );
        }
    }
}

/// D 节 AddUnitAnimationProperties 四例＋walk 组＋QueueUnitAnimation＋SetUnitAnimationByIndex：
/// 脚本域 appearance 函数 → `AnimRequest` 边界载荷 → 媒体在场侧消费。
#[test]
fn c3_d_natives_end_to_end() {
    let md = footman();
    let rows = d_rows("AddUnitAnimationProperties");
    assert_eq!(rows.len(), 4, "D AddProps 四例");
    for r in &rows {
        let add = r.arg2.as_deref() == Some("true");
        let mut st = UnitAttrState::new();
        appearance::add_unit_animation_properties(&mut st, 7, r.name.clone(), add);
        let reqs = anim_requests(&st);
        // 逐词一载荷；载荷＝当时的整张标签表、经槽 +0x8c 以主标签重发。
        let words = r.name.split(' ').filter(|w| !w.is_empty()).count();
        assert_eq!(reqs.len(), words, "D AddProps({:?}) 逐词载荷", r.name);
        let mut a = UnitAnim::new(&md, load_clock_ms());
        for req in &reqs {
            assert!(
                req.via_unit_slot && req.index.is_none() && req.flag == 0,
                "D AddProps 载荷形 {req:?}"
            );
            apply_request(&mut a, &md, req);
        }
        assert_eq!(
            a.tags().to_vec(),
            u32s(&r.tags),
            "D AddProps({:?}) 标签表",
            r.name
        );
        assert_eq!(st.record(7).unwrap().anim_tags, u32s(&r.tags));
        assert_eq!(ring_of(&a), r.ring, "D AddProps({:?}) 环", r.name);
    }
    // walk 组：Set('walk') 后 AddProps('fast',true) 重发零匹配被弃、原 walk 记录留环；撤 fast 环不变。
    let l = emu()
        .lines()
        .find(|l| l.contains("D Set('walk') 后标签表仍"))
        .unwrap();
    let rings = rings_in(l);
    let tagl = lists_after(l, "标签表");
    assert_eq!((rings.len(), tagl.len()), (1, 3), "walk 组读数形");
    let mut st = UnitAttrState::new();
    let mut a = UnitAnim::new(&md, load_clock_ms());
    let feed = |st: &mut UnitAttrState, a: &mut UnitAnim| {
        for req in anim_requests(st) {
            apply_request(a, &md, &req);
        }
        st.events.clear();
    };
    appearance::set_unit_animation_common(&mut st, 7, "walk".into(), jass::NATIVE_FLAG_SET);
    feed(&mut st, &mut a);
    assert_eq!(a.tags().to_vec(), u32s(&tagl[0]), "walk 后标签表");
    assert_eq!(ring_of(&a), rings[0], "walk 环");
    appearance::add_unit_animation_properties(&mut st, 7, "fast".into(), true);
    feed(&mut st, &mut a);
    assert_eq!(a.tags().to_vec(), u32s(&tagl[1]), "加 fast 后标签表");
    assert_eq!(ring_of(&a), rings[0], "加 fast 后 walk 记录留环");
    appearance::add_unit_animation_properties(&mut st, 7, "fast".into(), false);
    feed(&mut st, &mut a);
    assert_eq!(a.tags().to_vec(), u32s(&tagl[2]), "撤 fast 后标签表");
    assert_eq!(ring_of(&a), rings[0], "撤 fast 后环不变");
    // QueueUnitAnimation('death') 排在已开播的 stand 之后：环深 2、次记录＝(旗 0, 首 id 1, 候选 [9])。
    let l = emu()
        .lines()
        .find(|l| l.starts_with("[PASS] D QueueUnitAnimation("))
        .unwrap();
    let mut st = UnitAttrState::new();
    let mut a = UnitAnim::new(&md, load_clock_ms());
    let mut g = UnitAnimGlobals::default();
    appearance::set_unit_animation_common(&mut st, 7, "stand".into(), jass::NATIVE_FLAG_SET);
    feed(&mut st, &mut a);
    a.draw(&mut g, &md, FIRST_DRAW_MS);
    appearance::set_unit_animation_common(&mut st, 7, "death".into(), jass::NATIVE_FLAG_QUEUE);
    let reqs = anim_requests(&st);
    assert_eq!(reqs.len(), 1);
    assert_eq!(
        reqs[0].flag,
        jass::NATIVE_FLAG_QUEUE,
        "QueueUnitAnimation 旗 2"
    );
    assert_eq!(reqs[0].ids, vec![1]);
    feed(&mut st, &mut a);
    assert_eq!(ring_of(&a), rings_in(l)[0], "Queue 环");
    assert_eq!(a.depth(), int_after(l, "环深 ") as usize);
    // SetUnitAnimationByIndex：idx 4 ⇒ 记录首 id −2、候选 [4]；越界 ⇒ 记录弹出、环与标签表不变。
    let l = emu()
        .lines()
        .find(|l| l.starts_with("[PASS] D SetUnitAnimationByIndex(4)"))
        .unwrap();
    let mut st = UnitAttrState::new();
    let mut a = UnitAnim::new(&md, load_clock_ms());
    appearance::set_unit_animation_by_index(&mut st, 7, 4);
    let reqs = anim_requests(&st);
    assert_eq!(
        (reqs.len(), reqs[0].index, reqs[0].ids.clone()),
        (1, Some(4), Vec::<u32>::new())
    );
    assert_eq!(st.record(7).unwrap().animation_index, Some(4));
    apply_request(&mut a, &md, &reqs[0]);
    let after = ring_of(&a);
    appearance::set_unit_animation_by_index(&mut st, 7, 99);
    apply_request(&mut a, &md, &anim_requests(&st)[0]);
    assert_eq!(ring_of(&a), after, "ByIndex(99) 环不变");
    assert_eq!(after, rings_in(l)[0], "ByIndex(4) 环");
    assert_eq!(
        a.tags().to_vec(),
        u32s(&lists_after(l, "标签表")[0]),
        "ByIndex 标签表"
    );
}

// ═══════════════════════════
// 契约 4：选序（F 节位级向量）
// ═══════════════════════════

/// F1 向量行：`(入态 0 入态 1)→idx N→(出态 0 出态 1)` × 16。
fn f1_rows() -> Vec<(u32, u32, usize, u32, u32)> {
    let l = emu()
        .lines()
        .find(|l| l.starts_with("    (") && l.contains("→idx "))
        .expect("F1 向量行");
    l.split('；')
        .map(|item| {
            let pair = |from: usize| -> (u32, u32) {
                let open = item[from..].find('(').unwrap() + from;
                let close = item[open..].find(')').unwrap() + open;
                let (a, b) = item[open + 1..close].split_once(' ').unwrap();
                (
                    u32::from_str_radix(a, 16).unwrap(),
                    u32::from_str_radix(b, 16).unwrap(),
                )
            };
            let idx_at = item.find("→idx ").unwrap() + "→idx ".len();
            let idx = parse_num(num_token(&item[idx_at..])) as usize;
            let (in0, in1) = pair(0);
            let (out0, out1) = pair(idx_at);
            (in0, in1, idx, out0, out1)
        })
        .collect()
}

#[test]
fn c4_f_selection_bit_level_vectors() {
    let md = footman();
    let f1 = pass_line(emu(), "F1");
    // 权重：Stand - 1=1，Stand - 2=0.0625，Stand - 4=0.03125。
    let foot = &c10_models()["Footman.mdx"];
    for item in f1[f1.find("权重 ").unwrap()..].split('，') {
        let (name, value) = item.rsplit_once('=').unwrap();
        let name = name.strip_prefix("权重 ").unwrap_or(name);
        let idx = foot
            .seqs
            .iter()
            .find(|s| s.name == name)
            .unwrap_or_else(|| panic!("F1 权重名 {name}"))
            .idx;
        assert_eq!(
            f64::from(md.seqs[idx].weight),
            value.parse::<f64>().unwrap(),
            "F1 权重 {name}"
        );
    }
    let rows = f1_rows();
    assert_eq!(rows.len(), int_after(f1, "F1 ") as usize, "F1 抽取次数");
    let mut g = UnitAnimGlobals::default();
    for (k, (in0, in1, idx, out0, out1)) in rows.iter().enumerate() {
        if k > 0 {
            assert_eq!(
                (*in0, *in1),
                (rows[k - 1].3, rows[k - 1].4),
                "F1 向量链式相接（第 {k} 抽）"
            );
        }
        g.rng = SpriteRng::from_state(*in0, *in1);
        let mut a = UnitAnim::new(&md, load_clock_ms());
        a.slot_8c(&md, 4, 0, 1);
        assert_eq!(a.draw(&mut g, &md, FIRST_DRAW_MS), 1, "F1 第 {k} 抽 Draw");
        assert_eq!(a.seq(), Some(*idx), "F1 第 {k} 抽选中");
        assert_eq!(g.rng.state(), [*out0, *out1], "F1 第 {k} 抽 RNG 出态");
    }
    // F2：单候选仍抽一次 RNG。
    let f2: Vec<&str> = emu()
        .lines()
        .filter(|l| l.starts_with("[PASS] F2 "))
        .collect();
    assert_eq!(f2.len(), 2, "F2 两例");
    for l in f2 {
        let (flag, pick) = (int_after(l, "旗 ") as u32, int_after(l, "选中 ") as usize);
        let mut a = UnitAnim::new(&md, load_clock_ms());
        a.slot_8c(&md, 4, flag, 1);
        let before = g.rng.state();
        a.draw(&mut g, &md, FIRST_DRAW_MS);
        assert_eq!(a.seq(), Some(pick), "F2 选中");
        assert_ne!(g.rng.state(), before, "F2 旗 {flag:#x} 单候选仍抽一次 RNG");
    }
}

// ═══════════════════════════
// 契约 5／6：序列初始化、每帧推进与队尾、全局钟（G 节逐帧读数）
// ═══════════════════════════

/// G 节一行读数：`now=… ret=… sw=… 环深=… idx=… dt=… t=… cnt=… 钟=[…]`（sw／cnt 十六进制）。
#[derive(Debug, Clone, PartialEq)]
struct Frame {
    now: i32,
    ret: u32,
    sw: u16,
    depth: usize,
    idx: usize,
    dt: i32,
    t: i32,
    cnt: u32,
    clocks: Vec<u32>,
}

fn now_frames() -> Vec<Frame> {
    emu()
        .lines()
        .filter(|l| l.trim_start().starts_with("now="))
        .map(|l| {
            let t = l.trim();
            let clock_at = t.find(" 钟=").unwrap();
            let clocks = u32s(&ints(
                &parse_lit(&t[clock_at + " 钟=".len()..], 0).unwrap().0,
            ));
            let v = |key: &str| -> i64 {
                let prefix = format!("{key}=");
                let tok = t[..clock_at]
                    .split(' ')
                    .find(|tok| tok.starts_with(&prefix))
                    .unwrap_or_else(|| panic!("now= 行缺 {key}：{t}"));
                parse_num(&tok[prefix.len()..])
            };
            let hexv = |key: &str| -> u32 {
                let prefix = format!("{key}=");
                let tok = t[..clock_at]
                    .split(' ')
                    .find(|tok| tok.starts_with(&prefix))
                    .unwrap_or_else(|| panic!("now= 行缺 {key}：{t}"));
                u32::from_str_radix(&tok[prefix.len()..], 16).unwrap()
            };
            Frame {
                now: v("now") as i32,
                ret: v("ret") as u32,
                sw: hexv("sw") as u16,
                depth: v("环深") as usize,
                idx: v("idx") as usize,
                dt: v("dt") as i32,
                t: v("t") as i32,
                cnt: hexv("cnt"),
                clocks,
            }
        })
        .collect()
}

/// 场景帧数：PASS 行「…与模型 0 不符（N 帧）」。
fn frame_count(tag: &str) -> usize {
    let prefix = format!("[PASS] {tag} ");
    let l = emu()
        .lines()
        .find(|l| l.starts_with(&prefix) && l.contains(" 帧）"))
        .unwrap_or_else(|| panic!("缺 {tag} 帧数行"));
    int_after(l, "不符（") as usize
}

fn run_frames(
    a: &mut UnitAnim,
    g: &mut UnitAnimGlobals,
    md: &UnitMedia,
    frames: &[Frame],
    tag: &str,
) {
    for f in frames {
        let ret = a.draw(g, md, f.now);
        assert_eq!(ret, f.ret, "{tag} now={} Draw 返回", f.now);
        assert_eq!(a.seq_word(), f.sw, "{tag} now={} 序列字", f.now);
        assert_eq!(a.depth(), f.depth, "{tag} now={} 环深", f.now);
        assert_eq!(a.clock().seq(), f.idx, "{tag} now={} 当前序列号", f.now);
        assert_eq!(a.clock().delta_ms, f.dt, "{tag} now={} delta", f.now);
        assert_eq!(a.clock().time_ms(), Some(f.t), "{tag} now={} 时刻", f.now);
        assert_eq!(a.clock().word(), Some(f.cnt), "{tag} now={} 计数字", f.now);
        assert_eq!(
            a.clock().global_times,
            f.clocks,
            "{tag} now={} 全局钟",
            f.now
        );
    }
}

#[test]
fn c5_c6_g_explicit_time_advance_frames() {
    let md = footman();
    let frames = now_frames();
    let counts: Vec<usize> = [
        "G1", "G2", "G3", "G4", "G5", "G6a", "G6b", "G6c", "G7a", "G7b", "G7c", "G8a", "G8b", "G9",
        "G11",
    ]
    .iter()
    .map(|t| frame_count(t))
    .collect();
    assert_eq!(
        counts.iter().sum::<usize>(),
        frames.len(),
        "now= 行总数＝各场景帧数之和"
    );
    let mut off = 0usize;
    macro_rules! take {
        ($k:expr) => {{
            let n = counts[$k];
            let s = &frames[off..off + n];
            off += n;
            s
        }};
    }
    let load = load_clock_ms();
    let mut g = UnitAnimGlobals::default();

    // G0：建精灵——精灵旗标、装载钟、旗标与 delta 清 0、序列字 0xfffe。
    let g0 = pass_line(emu(), "G0");
    let a = UnitAnim::new(&md, load);
    assert_eq!(
        a.sprite_flags(),
        int_after(g0, "精灵旗标=") as u32,
        "G0 精灵旗标"
    );
    assert_eq!(a.clock().last_ms, load, "G0 装载复位置 [+0x4c]");
    assert_eq!(a.clock().rate, 1.0, "G0 速率");
    assert_eq!(a.clock().flags, 0, "G0 旗标清 0");
    assert_eq!(a.clock().delta_ms, 0, "G0 delta 清 0");
    assert!(a
        .clock()
        .times
        .iter()
        .all(|r| r.time_ms == 0 && r.word == 0));
    assert_eq!(
        u32::from(a.seq_word()),
        int_after(g0, "序列字 ") as u32,
        "G0 序列字"
    );

    // G1：单记录非循环 Death——首帧 dt＝对局毫秒−装载时帧钟；播完滞留尾帧。
    let mut a = UnitAnim::new(&md, load);
    a.slot_8c(&md, 1, 0, 1);
    let f = take!(0);
    run_frames(&mut a, &mut g, &md, f, "G1");
    let g1r = pass_starts(emu(), "G1 读数");
    let hold = int_after(g1r, "|=") as u32;
    assert_eq!(hold, ring::RECORD_FLAG_COMPLETED_HOLD, "G1 滞留标位值");
    assert_eq!(
        u32::from(a.seq_word()),
        int_after(g1r, "序列字保持 ") as u32,
        "G1 序列字保持"
    );
    assert_eq!(a.depth(), 1, "G1 环深");
    assert_eq!(a.records()[0].flags, hold, "G1 环头记录旗＝滞留标");
    assert_eq!(
        a.clock().time_ms(),
        Some(int_after(g1r, "区间末 ") as i32),
        "G1 时刻停在区间末"
    );
    assert_eq!(
        a.clock().word(),
        Some(int_after(g1r, "计数字 ") as u32),
        "G1 计数字"
    );

    // G2：循环 Walk——每回绕一圈序列字回 0xfffe、下一帧重起。
    let mut a = UnitAnim::new(&md, load);
    a.slot_8c(&md, 5, 0, 1);
    run_frames(&mut a, &mut g, &md, take!(1), "G2");

    // G3：Death＋排队 Walk（旗 2）——命界帧弹头、下一帧初始化后继。
    let mut a = UnitAnim::new(&md, load);
    a.slot_8c(&md, 1, 0, 1);
    a.slot_8c(&md, 5, 2, 1);
    run_frames(&mut a, &mut g, &md, take!(2), "G3");

    // G4：循环头 Stand（旗 0x10 单候选）＋排队 Death——循环头在自己的回绕帧弹头。
    let mut a = UnitAnim::new(&md, load);
    a.slot_8c(&md, 4, 0x10, 1);
    let g4p = pass_starts(emu(), "G4 前置");
    assert_eq!(a.draw(&mut g, &md, FIRST_DRAW_MS), 1, "G4 前置 Draw");
    assert_eq!(
        a.clock().delta_ms,
        int_after(g4p, "dt=") as i32,
        "G4 前置 delta"
    );
    assert_eq!(
        a.clock().time_ms(),
        Some(int_after(g4p, " t=") as i32),
        "G4 前置时刻"
    );
    a.slot_8c(&md, 1, 2, 1);
    run_frames(&mut a, &mut g, &md, take!(3), "G4");

    // G5：旗 0x40 随机起步——计数槽 (c+0x6b)&0xff 作区间内时刻、置位帧不推进。
    let g5r = pass_starts(emu(), "G5 读数");
    let mut a = UnitAnim::new(&md, load);
    g.random_start_counter = 0;
    a.slot_8c(&md, 5, 0x40, 1);
    assert_eq!(a.draw(&mut g, &md, FIRST_DRAW_MS), 1, "G5 置位帧 Draw");
    assert_eq!(
        g.random_start_counter,
        int_after(g5r, "0→") as u32,
        "G5 计数槽"
    );
    let (base, plus) = (
        int_after(g5r, "t="),
        int_after(&g5r[g5r.find("t=").unwrap()..], "+"),
    );
    assert_eq!(
        a.clock().time_ms(),
        Some((base + plus) as i32),
        "G5 置位帧时刻＝区间起点＋计数"
    );
    assert_eq!(
        a.clock().delta_ms,
        int_after(g5r, "dt=") as i32,
        "G5 置位帧 delta"
    );
    run_frames(&mut a, &mut g, &md, take!(4), "G5");

    // G6：速率 1→0.5→−0.5（四舍五入、半数远离零）；G7：暂停／恢复／同毫秒重绘；G8：全局 OR 掩码。
    let mut a = UnitAnim::new(&md, load);
    a.slot_8c(&md, 4, 0x10, 1);
    run_frames(&mut a, &mut g, &md, take!(5), "G6a");
    a.set_sprite_rate(0.5);
    run_frames(&mut a, &mut g, &md, take!(6), "G6b");
    a.set_sprite_rate(-0.5);
    run_frames(&mut a, &mut g, &md, take!(7), "G6c");
    a.set_sprite_rate(1.0);
    a.set_paused(true);
    run_frames(&mut a, &mut g, &md, take!(8), "G7a");
    assert_ne!(
        a.clock().flags & clock::ANIM_FLAG_PAUSED,
        0,
        "G7 暂停帧旗标含 8"
    );
    a.set_paused(false);
    run_frames(&mut a, &mut g, &md, take!(9), "G7b");
    run_frames(&mut a, &mut g, &md, take!(10), "G7c");
    assert_eq!(
        a.clock().flags & clock::ANIM_FLAG_PAUSED,
        0,
        "G7 恢复后旗标不含 8"
    );
    g.set_freeze_all(true);
    run_frames(&mut a, &mut g, &md, take!(11), "G8a");
    let g8r = pass_line(emu(), "G8");
    let mask: Vec<u32> = g8r[g8r.find("掩码槽 ").unwrap() + "掩码槽 ".len()..]
        .split('→')
        .map(|tok| parse_num(tok.trim()) as u32)
        .collect();
    assert_eq!(mask.len(), 3, "G8 掩码槽 0→8→0");
    assert_eq!(g.or_mask, mask[1], "G8 掩码槽置位值");
    g.set_freeze_all(false);
    run_frames(&mut a, &mut g, &md, take!(12), "G8b");
    assert_eq!(g.or_mask, mask[2], "G8 掩码槽清除值");

    // G9／G10：HeroPaladin（GLBS=[1600, 3333]）——全局钟逐帧 += delta 并对各自时长取模；负 delta 的无符号除法语义。
    let g9 = pass_line(emu(), "G9");
    let hp = media_of(&c10_models()["HeroPaladin.mdx"]);
    let glbs_at = g9.find("GLBS=").unwrap() + "GLBS=".len();
    assert_eq!(
        hp.global_durs(),
        u32s(&ints(&parse_lit(g9, glbs_at).unwrap().0)).as_slice(),
        "G9 GLBS"
    );
    let init_at = g9.find("全局钟初值 ").unwrap() + "全局钟初值 ".len();
    let mut a = UnitAnim::new(&hp, load);
    assert_ne!(
        a.clock().flags & clock::ANIM_FLAG_HAS_GLOBALS,
        0,
        "G9 动画对象旗标含 0x80"
    );
    assert_eq!(
        a.clock().global_times,
        u32s(&ints(&parse_lit(g9, init_at).unwrap().0)),
        "G9 全局钟初值"
    );
    a.slot_8c(&hp, 5, 0, 1);
    run_frames(&mut a, &mut g, &hp, take!(13), "G9");
    let g9r = pass_starts(emu(), "G9 读数");
    assert_eq!(
        a.clock().global_times,
        u32s(&ints(
            &parse_lit(g9r, g9r.find("全局钟 ").unwrap() + "全局钟 ".len())
                .unwrap()
                .0
        )),
        "G9 末帧全局钟"
    );
    for l in emu()
        .lines()
        .filter(|l| l.trim_start().starts_with("直调 FUN_6f77b8a0"))
    {
        a.advance_global_clocks(int_after(l, "delta=") as i32);
        let at = l.find("钟=").unwrap() + "钟=".len();
        assert_eq!(
            a.clock().global_times,
            u32s(&ints(&parse_lit(l, at).unwrap().0)),
            "G10 {l}"
        );
    }

    // G11：Knight（GLBS=[0]）——零时长全局序列钟恒 0。
    let kn = media_of(&c10_models()["Knight.mdx"]);
    let mut a = UnitAnim::new(&kn, load);
    a.slot_8c(&kn, 4, 0x10, 1);
    run_frames(&mut a, &mut g, &kn, take!(14), "G11");
    assert_eq!(off, frames.len(), "全部 now= 行已消费");

    // G12：保持门关——命界帧队尾回调即返（Draw 返回 0）、时刻已钳到区间末、不弹头、不打滞留标记、序列字保持。
    let g12 = pass_line(emu(), "G12");
    let rets = u32s(&ints(
        &parse_lit(g12, g12.find("ret=").unwrap() + "ret=".len())
            .unwrap()
            .0,
    ));
    let mut a = UnitAnim::new(&md, load);
    a.set_hold_gate_open(false);
    a.slot_8c(&md, 1, 0, 1);
    a.slot_8c(&md, 5, 2, 1);
    let mut sw_seen: Vec<u16> = Vec::new();
    let got: Vec<u32> = [100_000, 103_033, 103_066, 110_000]
        .iter()
        .map(|&now| {
            let ret = a.draw(&mut g, &md, now);
            sw_seen.push(a.seq_word());
            ret
        })
        .collect();
    assert_eq!(got, rets, "G12 逐帧 Draw 返回");
    assert_eq!(a.depth(), 2, "G12 不弹头");
    assert_eq!(
        a.records()[0].flags & ring::RECORD_FLAG_COMPLETED_HOLD,
        0,
        "G12 不打滞留标记"
    );
    assert_eq!(
        a.clock().time_ms(),
        Some(int_after(g1r, "区间末 ") as i32),
        "G12 时刻已钳到区间末"
    );
    assert!(
        sw_seen.iter().all(|&sw| sw == sw_seen[0]),
        "G12 序列字保持 {sw_seen:?}"
    );

    // G13：保持门开——同 G3 正常弹头。
    let g13 = pass_line(emu(), "G13");
    let mut a = UnitAnim::new(&md, load);
    a.slot_8c(&md, 1, 0, 1);
    a.slot_8c(&md, 5, 2, 1);
    a.draw(&mut g, &md, FIRST_DRAW_MS);
    for now in [103_033, 103_050] {
        assert_eq!(a.draw(&mut g, &md, now), 1, "G13 now={now} Draw 返回");
    }
    assert_eq!(ring_of(&a), rings_in(g13)[0], "G13 环");
    assert_eq!(
        a.clock().seq(),
        int_after(g13, "idx=") as usize,
        "G13 当前序列"
    );
}

// ═══════════════════════════
// 契约 7：采样输入与一帧采样核（H 节）
// ═══════════════════════════

fn seq_pairs(model: &MdlxModel) -> Vec<(u32, u32)> {
    model.sequences.iter().map(|s| s.interval).collect()
}

/// H0 行：模型键（小写文件名）→（sha256、序列数、GLBS）。
fn h0_rows() -> Vec<(String, String, usize, Vec<u32>)> {
    emu()
        .lines()
        .filter(|l| l.starts_with("H0 "))
        .map(|l| {
            let l = &l["H0 ".len()..];
            let colon = l.find('：').unwrap();
            let key = l[..colon].trim().to_string();
            let rest = &l[colon + '：'.len_utf8()..];
            let sha = rest
                .split('，')
                .next()
                .unwrap()
                .trim_start_matches("sha256=")
                .to_string();
            let nseq = int_after(rest, "序列 ") as usize;
            let at = rest.find("GLBS=").unwrap() + "GLBS=".len();
            let glbs = u32s(&ints(&parse_lit(rest, at).unwrap().0));
            (key, sha, nseq, glbs)
        })
        .collect()
}

/// H4 向量行：`H4 向量 Footman KGRT BONE[1] 'Box04' quat：线型 2 全局号 无 键数 27｜SEQS[4] 区间内偏移 0 ⇒
/// ret=1 出参位型=[…]`。
#[derive(Debug)]
struct H4 {
    model_key: String,
    tag: String,
    slot: String,
    name: Option<String>,
    fam: String,
    line_type: u32,
    gseq: Option<u32>,
    keys: usize,
    seq: usize,
    off: i64,
    ret: i64,
    bits: Vec<u32>,
}

fn bracket_index(s: &str) -> usize {
    s[s.find('[').unwrap() + 1..s.find(']').unwrap()]
        .parse()
        .unwrap()
}

fn h4_rows() -> Vec<H4> {
    emu()
        .lines()
        .filter(|l| l.starts_with("H4 向量 "))
        .map(|l| {
            let head = &l["H4 向量 ".len()..];
            let colon = head.find('：').unwrap();
            let mut left = head[..colon].split(' ');
            let model_key = left.next().unwrap().to_string();
            let tag = left.next().unwrap().to_string();
            let slot = left.next().unwrap().to_string();
            let mut tail: Vec<&str> = left.collect();
            let fam = tail.pop().unwrap().to_string();
            let name = tail.pop().map(|s| s.trim_matches('\'').to_string());
            let right = &head[colon + '：'.len_utf8()..];
            let g_at = right.find("全局号 ").unwrap() + "全局号 ".len();
            let gseq = if right[g_at..].starts_with('无') {
                None
            } else {
                Some(parse_num(num_token(&right[g_at..])) as u32)
            };
            let bits = match &parse_lit(right, right.find("出参位型=").unwrap() + "出参位型=".len())
                .unwrap()
                .0
            {
                Lit::List(items) => items
                    .iter()
                    .map(|it| match it {
                        Lit::Str(s) => u32::from_str_radix(s, 16).unwrap(),
                        other => panic!("H4 位型 {other:?}"),
                    })
                    .collect(),
                other => panic!("H4 位型表 {other:?}"),
            };
            H4 {
                model_key,
                tag,
                slot,
                name,
                fam,
                line_type: int_after(right, "线型 ") as u32,
                gseq,
                keys: int_after(right, "键数 ") as usize,
                seq: int_after(right, "SEQS[") as usize,
                off: int_after(right, "区间内偏移 "),
                ret: int_after(right, "ret="),
                bits,
            }
        })
        .collect()
}

#[test]
fn c7_h0_h4_sampler_vectors() {
    let h0 = h0_rows();
    assert_eq!(h0.len(), 4, "H0 模型行数");
    let models = c10_models();
    let lower: BTreeMap<String, &C10Model> = models
        .values()
        .map(|m| (m.key.to_ascii_lowercase(), m))
        .collect();
    for (key, sha, nseq, glbs) in &h0 {
        let cm = lower
            .get(key)
            .unwrap_or_else(|| panic!("H0 模型 {key} 不在 C10 登记"));
        assert_eq!(cm.sha, *sha, "H0 {key} sha256");
        if let Some(model) = real_model(cm) {
            assert_eq!(model.sequences.len(), *nseq, "H0 {key} 序列数");
            assert_eq!(model.global_sequences, *glbs, "H0 {key} GLBS");
        }
    }
    let Some(fm) = real_model(&models["Footman.mdx"]) else {
        return;
    };
    let rows = h4_rows();
    assert_eq!(rows.len(), 16, "H4 向量行数");
    let seqs = seq_pairs(&fm);
    for r in &rows {
        assert_eq!(r.model_key.to_ascii_lowercase(), "footman", "H4 模型");
        let bone = |field: fn(&war3::model::GenObject) -> Option<&war3::model::KeyTrackF32>| {
            let n = &fm.bones[bracket_index(&r.slot)].node;
            assert_eq!(Some(n.name.as_str()), r.name.as_deref(), "H4 节点名 {r:?}");
            field(n).expect("H4 节点轨")
        };
        let track: &war3::model::KeyTrackF32 = match (r.tag.as_str(), r.slot.as_str()) {
            ("KGAO", s) if s.starts_with("GEOA[") => fm.geoset_animations[bracket_index(s)]
                .alpha_track
                .as_ref()
                .expect("H4 KGAO 轨"),
            ("KGRT", s) if s.starts_with("BONE[") => bone(|n| n.rotation.as_ref()),
            ("KGTR", s) if s.starts_with("BONE[") => bone(|n| n.translation.as_ref()),
            ("KGSC", s) if s.starts_with("BONE[") => bone(|n| n.scale.as_ref()),
            other => panic!("H4 未承载的轨族／槽 {other:?}"),
        };
        assert_eq!(track.line_type, r.line_type, "H4 {r:?} 线型");
        assert_eq!(
            (track.global_seq_id != u32::MAX).then_some(track.global_seq_id),
            r.gseq,
            "H4 {r:?} 全局号"
        );
        assert_eq!(track.frames.len(), r.keys, "H4 {r:?} 键数");
        let ranges = anima::frame_ranges(&track.frames, &seqs);
        let ctx = SeqTime {
            seq: r.seq,
            t_abs: i64::from(seqs[r.seq].0) + r.off,
            global_durs: &[],
            global_times: &[],
        };
        let site = anima::locate(track, &ranges, &seqs, &ctx);
        let got: Option<Vec<f32>> = site.as_ref().and_then(|s| match r.fam.as_str() {
            "scalar" => anima::eval_scalar(track, s).map(|v| vec![v]),
            "vec3" => anima::eval_vec3(track, s),
            "quat" => anima::eval_quat(track, s).map(|q| q.to_vec()),
            other => panic!("H4 未承载的族 {other}"),
        });
        assert_eq!(got.is_some(), r.ret == 1, "H4 {r:?} 返回值");
        let Some(got) = got else { continue };
        assert_eq!(got.len(), r.bits.len(), "H4 {r:?} 出参维数");
        for (k, (g, b)) in got.iter().zip(&r.bits).enumerate() {
            assert!(
                (g - f32::from_bits(*b)).abs() <= 1e-5,
                "H4 {r:?} 第 {k} 分量 {g} ≠ 位型 {b:08x}"
            );
        }
    }
}

/// 绑定真档模型（语料缺席＝`None`）。
fn bind_real(cm: &C10Model, entity: u32) -> Option<(EntityRenderRegistry, MdlxModel)> {
    let model = real_model(cm)?;
    let mut reg = EntityRenderRegistry::new();
    let report = reg
        .bind(
            EntityId::new(entity),
            *b"hfoo",
            ModelResource::Present(model.clone()),
            &[],
        )
        .expect("绑定");
    assert!(report.animated, "{} 骨架蒙皮绑定", cm.key);
    Some((reg, model))
}

/// 契约 7 有状态入口≡采样核：`sample_input()` 的 `(seq, t_abs, 全局钟)` 交 `snapshot_at` ⇒ 全骨世界矩阵与
/// 蒙皮顶点同 `Skeleton::evaluate_in_sequence`＋骨调色板参照。
fn assert_stateful_snapshot(
    reg: &EntityRenderRegistry,
    model: &MdlxModel,
    entity: EntityId,
    a: &UnitAnim,
    now: i32,
    tag: &str,
) {
    let Some(inp) = a.sample_input() else {
        return;
    };
    let snap = reg
        .snapshot_at(entity, now, inp.seq, inp.t_abs_ms, inp.global_times)
        .expect("有状态快照");
    let sk = Skeleton::build(model);
    let ctx = SeqTime {
        seq: inp.seq,
        t_abs: inp.t_abs_ms,
        global_durs: inp.global_durs,
        global_times: inp.global_times,
    };
    let world = sk.evaluate_in_sequence(&ctx);
    assert_eq!(snap.bone_matrices, world, "{tag} now={now} 全骨世界矩阵");
    assert_eq!(
        snap.vertices,
        skin_bone(model, &world),
        "{tag} now={now} 蒙皮顶点"
    );
    let start = sk.sequences()[inp.seq].0;
    assert_eq!(
        i64::from(snap.anim_time_ms),
        (inp.t_abs_ms - i64::from(start)).max(0),
        "{tag} now={now} 区间内时刻"
    );
    assert_eq!(snap.game_time_ms, now, "{tag} now={now} 对局毫秒回显");
}

#[test]
fn c7_sample_input_feeds_stateful_snapshot() {
    let models = c10_models();
    let Some((reg, fm)) = bind_real(&models["Footman.mdx"], 0) else {
        return;
    };
    let e = EntityId::new(0);
    let md = media_of(&models["Footman.mdx"]);
    let load = load_clock_ms();
    let mut g = UnitAnimGlobals::default();
    let frames = now_frames();
    let (n1, n2, n3) = (frame_count("G1"), frame_count("G2"), frame_count("G3"));
    let mut a = UnitAnim::new(&md, load);
    assert!(a.sample_input().is_none(), "未置序前无采样输入");
    a.slot_8c(&md, 1, 0, 1);
    a.slot_8c(&md, 5, 2, 1);
    for f in &frames[n1 + n2..n1 + n2 + n3] {
        a.draw(&mut g, &md, f.now);
        assert_stateful_snapshot(&reg, &fm, e, &a, f.now, "G3");
    }
    // 采样序列号越界门。
    let n = fm.sequences.len();
    assert_eq!(
        reg.snapshot_at(e, 0, n, 0, &[]),
        Err(BindError::SequenceOutOfRange {
            entity: e,
            seq: n,
            count: n
        })
    );

    // HeroPaladin（GLBS=[1600, 3333]）：全局钟随帧推进并进入采样上下文。
    let Some((reg, hp)) = bind_real(&models["HeroPaladin.mdx"], 1) else {
        return;
    };
    let e = EntityId::new(1);
    let md = media_of(&models["HeroPaladin.mdx"]);
    let start: usize = [
        "G1", "G2", "G3", "G4", "G5", "G6a", "G6b", "G6c", "G7a", "G7b", "G7c", "G8a", "G8b",
    ]
    .iter()
    .map(|t| frame_count(t))
    .sum();
    let mut a = UnitAnim::new(&md, load);
    a.slot_8c(&md, 5, 0, 1);
    for f in &frames[start..start + frame_count("G9")] {
        a.draw(&mut g, &md, f.now);
        assert_stateful_snapshot(&reg, &hp, e, &a, f.now, "G9");
    }
    // G10 直调全局钟推进体：序列时刻不变、全局钟变 ⇒ 采样随全局钟走。
    let now = frames[start + frame_count("G9") - 1].now;
    for l in emu()
        .lines()
        .filter(|l| l.trim_start().starts_with("直调 FUN_6f77b8a0"))
    {
        a.advance_global_clocks(int_after(l, "delta=") as i32);
        assert_stateful_snapshot(&reg, &hp, e, &a, now, "G10");
    }
}

// ═══════════════════════════
// 契约 9：两处修正（稀有度旗极性；实体采样改走契约 7 核）
// ═══════════════════════════

#[test]
fn c9_rarity_polarity_and_stateless_snapshot_kernel() {
    // 稀有度旗极性：rarity 1⇒0x20（留最小权重）、其余⇒0x10（E-0332 事实⑨＋S3 pins 6；推翻 E-0318 ④ 旧读法）。
    let rows = d_rows("SetUnitAnimationWithRarity");
    assert_eq!(rows.len(), 4, "D WithRarity 四例");
    let md = footman();
    for r in &rows {
        let rarity: i32 = r.arg2.as_deref().and_then(|s| s.parse().ok()).unwrap();
        let flag = r.flag.expect("WithRarity 行载旗");
        assert_eq!(jass::rarity_flag(rarity), flag, "rarity {rarity}");
        assert_eq!(
            appearance::animation_rarity_flag(rarity),
            flag,
            "rarity {rarity}"
        );
        let mut st = UnitAttrState::new();
        appearance::set_unit_animation_common(&mut st, 7, r.name.clone(), flag);
        assert_eq!(
            st.record(7).unwrap().animation_rarity_flag,
            Some(flag),
            "rarity {rarity}"
        );
        let reqs = anim_requests(&st);
        assert_eq!(
            (reqs.len(), reqs[0].flag, reqs[0].ids.clone()),
            (1, flag, u32s(&r.ids)),
            "rarity {rarity} 请求载荷"
        );
        let mut a = UnitAnim::new(&md, load_clock_ms());
        apply_request(&mut a, &md, &reqs[0]);
        assert_eq!(ring_of(&a), r.ring, "D WithRarity(rarity {rarity}) 环");
    }

    // 无状态 `snapshot`≡契约 7 核：序列＝首循环序列、区间内时刻＝t rem 周期、全局钟＝区间内时刻 rem 各时长；
    // 且「t＋周期」快照全等。
    let models = c10_models();
    for (k, cm) in models.values().enumerate() {
        let Some((reg, model)) = bind_real(cm, k as u32 + 10) else {
            continue;
        };
        let e = EntityId::new(k as u32 + 10);
        let sk = Skeleton::build(&model);
        let period = sk.period_ms.max(1);
        let seq = model
            .sequences
            .iter()
            .position(|s| s.non_looping == 0)
            .unwrap_or(0);
        let start = i64::from(sk.sequences()[seq].0);
        let durs = sk.global_sequences().to_vec();
        for t in [0i32, 1, 999, 1000, 5000, 60000, 123457] {
            let snap = reg.snapshot(e, t).expect("无状态快照");
            let at = i64::from(t.rem_euclid(period as i32));
            let globals: Vec<u32> = durs
                .iter()
                .map(|&d| {
                    if d == 0 {
                        0
                    } else {
                        at.rem_euclid(i64::from(d)) as u32
                    }
                })
                .collect();
            let world = sk.evaluate_in_sequence(&SeqTime {
                seq,
                t_abs: start + at,
                global_durs: &durs,
                global_times: &globals,
            });
            assert_eq!(snap.bone_matrices, world, "{} t={t} 全骨世界矩阵", cm.key);
            assert_eq!(
                snap.vertices,
                skin_bone(&model, &world),
                "{} t={t} 蒙皮顶点",
                cm.key
            );
            assert_eq!(
                u32::try_from(at).unwrap(),
                snap.anim_time_ms,
                "{} t={t} 区间内时刻",
                cm.key
            );
        }
        let base = reg.snapshot(e, 0).unwrap().vertices;
        let shifted = reg.snapshot(e, period as i32 * 7).unwrap().vertices;
        assert_eq!(base, shifted, "{} t 与 t＋7 周期 快照全等", cm.key);
    }
}

// ═══════════════════════════
// 契约 8：引擎侧请求方（S8 单位站谱表＋字节门＋请求方行为）与两切换回调（I 节）
// ═══════════════════════════

/// 自 `p` 向左扫紧邻立即数压栈；返回（停址，压栈程序序 `(地址, 值)`）。
fn scan_pushes(img: &PeImage, mut p: u32) -> (u32, Vec<(u32, i32)>) {
    let mut rev = Vec::new();
    loop {
        let b2 = bytes_at(img, p - 2, 2);
        if b2[0] == 0x6A {
            rev.push((p - 2, i32::from(b2[1] as i8)));
            p -= 2;
            continue;
        }
        let b5 = bytes_at(img, p - 5, 5);
        if b5[0] == 0x68 {
            rev.push((p - 5, u32_at(img, p - 4) as i32));
            p -= 5;
            continue;
        }
        break;
    }
    rev.reverse();
    (p, rev)
}

/// `mov r32,[rm+disp32]` 的 modrm：mod=10 且 rm≠100（无 SIB）。
fn is_disp32_modrm(m: u8) -> bool {
    m & 0xC0 == 0x80 && m & 7 != 4
}

/// `mov r32,[rm+disp8]` 的 modrm：mod=01 且 rm≠100（无 SIB）。
fn is_disp8_modrm(m: u8) -> bool {
    m & 0xC0 == 0x40 && m & 7 != 4
}

/// 站上回扫（`mov r,[reg+槽]; …; call r` 形）。压栈与槽装载的相对次序两种（编译器排布）：
/// `压栈 → 槽装载 → (mov ecx, r) → call`（多数站）与 `槽装载 → 压栈 → call`（S8.29／S8.38 等）；
/// 回扫＝`call r` ← 紧邻压栈 ←（可选）`mov ecx, r` ← 槽装载 ← 槽前压栈。`pushes`＝两段压栈并起的程序序
/// (mode, 旗, tag…)，带地址；`slot`＝槽装载 `(地址, 槽)`（`None`＝紧邻处无装载）。
struct SiteScan {
    slot: Option<(u32, u32)>,
    pushes: Vec<(u32, i32)>,
}

fn scan_site(img: &PeImage, site: u32) -> SiteScan {
    let at = bytes_at(img, site, 2);
    assert_eq!(
        (at[0], at[1] & 0xF8),
        (0xFF, 0xD0),
        "{site:#010x} 非 call r"
    );
    let call_reg = at[1] & 7;
    let (mut p, adjacent) = scan_pushes(img, site);
    let m2 = bytes_at(img, p - 2, 2);
    if m2[0] == 0x8B && m2[1] & 0xF8 == 0xC8 {
        p -= 2;
    }
    let b6 = bytes_at(img, p - 6, 6);
    let b3 = bytes_at(img, p - 3, 3);
    let (addr, len, slot) = if b6[0] == 0x8B && is_disp32_modrm(b6[1]) {
        (p - 6, 6, u32::from_le_bytes([b6[2], b6[3], b6[4], b6[5]]))
    } else if b3[0] == 0x8B && is_disp8_modrm(b3[1]) {
        (p - 3, 3, u32::from(b3[2]))
    } else {
        (p, 0, 0)
    };
    if len == 0 {
        return SiteScan {
            slot: None,
            pushes: adjacent,
        };
    }
    // 槽装载的目的寄存器＝被调寄存器。
    assert_eq!(
        (bytes_at(img, addr, 2)[1] >> 3) & 7,
        call_reg,
        "{site:#010x} 槽装载寄存器≠call 寄存器"
    );
    let (_, mut pushes) = scan_pushes(img, addr);
    pushes.extend(adjacent);
    SiteScan {
        slot: Some((addr, slot)),
        pushes,
    }
}

fn push_bytes(v: i32) -> Vec<u8> {
    match i8::try_from(v) {
        Ok(b) => vec![0x6A, b as u8],
        Err(_) => {
            let mut out = vec![0x68];
            out.extend_from_slice(&v.to_le_bytes());
            out
        }
    }
}

/// 窗口 `[lo, hi)` 内是否含字节串。
fn window_has(img: &PeImage, lo: u32, hi: u32, needle: &[u8]) -> bool {
    let w = bytes_at(img, lo, (hi - lo) as usize);
    w.windows(needle.len()).any(|w| w == needle)
}

/// 窗口 `[lo, hi)` 内是否含 `mov r32,[r32+槽]`（disp32 形）装载给定槽。
fn window_has_slot_load(img: &PeImage, lo: u32, hi: u32, slot: u32) -> bool {
    let w = bytes_at(img, lo, (hi - lo) as usize);
    (0..w.len().saturating_sub(5)).any(|i| {
        w[i] == 0x8B
            && is_disp32_modrm(w[i + 1])
            && u32::from_le_bytes([w[i + 2], w[i + 3], w[i + 4], w[i + 5]]) == slot
    })
}

fn s8_row_line(row: &engine::UnitRequesterSite) -> &'static str {
    let prefix = format!(
        "PASS S8.{} 站 0x{:08x} 宿主 0x{:08x} 槽 ",
        row.row, row.site, row.host
    );
    statik()
        .lines()
        .find(|l| l.starts_with(&prefix))
        .unwrap_or_else(|| panic!("缺 {prefix}"))
}

/// 两路站行文的一路取值：`(tag, 旗, mode)` 与所经槽。
struct TwoPath {
    a: [i64; 3],
    slot_a: u32,
    b: [i64; 3],
    slot_b: u32,
}

/// 两路站行文：`两路：(a, b, c) 经槽 +0x.. 或 (d, e, f) 经槽 +0x..`——`(x==0)` 以 `x`（0／1）代入。
fn two_path_of(line: &str, x: i64) -> TwoPath {
    let t0 = &line[line.find("两路：").unwrap() + "两路：".len()..];
    // 行文的 `(x==0)` 是表达式：代入其值（x=0 ⇒ 1、x≠0 ⇒ 0）。
    let t = t0.replace("(x==0)", &format!("{}", i64::from(x == 0)));
    let (Lit::List(a), n) = parse_lit(&t, 0).unwrap() else {
        panic!("两路首三元 {t}");
    };
    let slot_a = int_after(&t[n..], "经槽 +") as u32;
    let t2 = &t[n + t[n..].find(" 或 ").unwrap() + " 或 ".len()..];
    let (Lit::List(b), n2) = parse_lit(t2, 0).unwrap() else {
        panic!("两路次三元 {t2}");
    };
    let slot_b = int_after(&t2[n2..], "经槽 +") as u32;
    let triple = |v: &Lit| match v {
        Lit::List(items) if items.len() == 3 => {
            [as_int(&items[0]), as_int(&items[1]), as_int(&items[2])]
        }
        other => panic!("两路三元 {other:?}"),
    };
    TwoPath {
        a: triple(&Lit::List(a)),
        slot_a,
        b: triple(&Lit::List(b)),
        slot_b,
    }
}

/// 两路站回扫（S8.23 形）：自 call 向左＝公共压栈｜路B 压栈｜槽B 装载｜`jmp → 公共压栈首址`｜路A 压栈｜
/// 槽A 装载｜条件转 `→ 槽B 装载`。返回 `(槽A, 路A 压栈, 槽B, 路B 压栈, 公共压栈)`（皆程序序）。
fn scan_two_path(img: &PeImage, site: u32) -> (u32, Vec<i32>, u32, Vec<i32>, Vec<i32>) {
    let sc = scan_site(img, site);
    let (lb, slot_b) = sc.slot.expect("两路站槽B 装载");
    // jmp：目标＝公共压栈首址（其后为公共压栈、槽B 装载末至其为路B 压栈）。
    let j = lb - 2;
    let jb = bytes_at(img, j, 2);
    assert_eq!(jb[0], 0xEB, "{site:#010x} 两路站 jmp");
    let target = (i64::from(j) + 2 + i64::from(jb[1] as i8)) as u32;
    assert!(
        lb + 6 <= target && target <= site,
        "{site:#010x} jmp 目标 {target:#010x} 不在压栈区"
    );
    let common: Vec<i32> = sc
        .pushes
        .iter()
        .filter(|p| p.0 >= target)
        .map(|p| p.1)
        .collect();
    let b_pushes: Vec<i32> = sc
        .pushes
        .iter()
        .filter(|p| p.0 < target)
        .map(|p| p.1)
        .collect();
    // 路A 压栈与槽A 装载。
    let (p, a_pushes) = scan_pushes(img, j);
    let b6 = bytes_at(img, p - 6, 6);
    assert!(
        b6[0] == 0x8B && is_disp32_modrm(b6[1]),
        "{site:#010x} 路A 槽装载形 {:02x?}",
        &b6[..2]
    );
    let slot_a = u32::from_le_bytes([b6[2], b6[3], b6[4], b6[5]]);
    // 条件转 → 槽B 装载。
    let c = p - 8;
    let cb = bytes_at(img, c, 2);
    assert!(
        (0x70..=0x7F).contains(&cb[0]),
        "{site:#010x} 两路站条件转 {:02x?}",
        &cb[..2]
    );
    assert_eq!(
        (i64::from(c) + 2 + i64::from(cb[1] as i8)) as u32,
        lb,
        "{site:#010x} 条件转目标≠槽B 装载"
    );
    (
        slot_a,
        a_pushes.iter().map(|p| p.1).collect(),
        slot_b,
        b_pushes,
        common,
    )
}

/// 按表给定的 `(tag, 旗, mode)` 与槽发一次请求（字面重放）。
fn site_call(a: &mut UnitAnim, md: &UnitMedia, row: u8) {
    let r = UNIT_REQUESTER_SITES.iter().find(|r| r.row == row).unwrap();
    let [tag, flag, mode] = r.args.expect("三立即数站");
    match r.slot {
        Some(engine::SLOT_90) => a.slot_90(md, tag as u32, flag as u32, mode as u32),
        _ => a.slot_8c(md, tag as u32, flag as u32, mode as u32),
    };
}

fn site_row(row: u8) -> &'static engine::UnitRequesterSite {
    UNIT_REQUESTER_SITES.iter().find(|r| r.row == row).unwrap()
}

#[test]
fn c8_s8_unit_requester_sites() {
    // 摘要行 ↔ 表（站／宿主／槽／实参）。
    for row in &UNIT_REQUESTER_SITES {
        let l = s8_row_line(row);
        let (slot_txt, tail) = l[format!(
            "PASS S8.{} 站 0x{:08x} 宿主 0x{:08x} 槽 ",
            row.row, row.site, row.host
        )
        .len()..]
            .split_once(" 实参 ")
            .unwrap();
        match row.args {
            Some(a) => {
                let (lit, _) = parse_lit(tail, 0)
                    .unwrap_or_else(|| panic!("S8.{} 实参非三元 {tail}", row.row));
                assert_eq!(
                    ints(&lit),
                    a.iter().map(|&x| i64::from(x)).collect::<Vec<_>>(),
                    "S8.{} 实参",
                    row.row
                );
            }
            None => assert!(tail.starts_with("(非三立即数)"), "S8.{} {tail}", row.row),
        }
        match row.slot {
            Some(s) => {
                assert_eq!(slot_txt, format!("+0x{s:x}"), "S8.{}", row.row);
                assert!(
                    !tail.contains("两路："),
                    "S8.{} 单路站行文不应载两路",
                    row.row
                );
            }
            // 两路站：行头印其中一槽或「+两路」，行文载两路。
            None => assert!(tail.contains("两路："), "S8.{} {tail}", row.row),
        }
    }

    let Some(data) = game_dll() else {
        return;
    };
    let img = PeImage::parse(&data).expect("Game.dll PE 解析");
    let (mut adjacent, mut hoisted) = (0usize, 0usize);
    for row in &UNIT_REQUESTER_SITES {
        let sc = scan_site(&img, row.site);
        let slot = sc.slot.map(|s| s.1);
        match row.args {
            Some(a) => {
                assert_eq!(slot, row.slot, "S8.{} 紧邻槽装载", row.row);
                if sc.pushes.len() == 3 {
                    // 三立即数：压栈程序序 (mode, 旗, tag) 之逆＝(tag, 旗, mode)。
                    let got: Vec<i64> = sc.pushes.iter().rev().map(|p| i64::from(p.1)).collect();
                    assert_eq!(
                        got,
                        a.iter().map(|&x| i64::from(x)).collect::<Vec<_>>(),
                        "S8.{} 紧邻三连压栈",
                        row.row
                    );
                    adjacent += 1;
                } else {
                    // 压栈被编译器提升到宿主前段：宿主窗口内含该三连压栈字节。
                    assert!(sc.pushes.is_empty(), "S8.{} 部分紧邻压栈", row.row);
                    let want: Vec<u8> = [a[2], a[1], a[0]]
                        .into_iter()
                        .flat_map(push_bytes)
                        .collect();
                    assert!(
                        window_has(&img, row.host, row.site, &want),
                        "S8.{} 宿主窗口内无提升的三连压栈",
                        row.row
                    );
                    hoisted += 1;
                }
            }
            None if row.slot.is_some() => {
                // 非三立即数的单槽站（S8.38：实参＝主标签读取体返回值）。
                assert_eq!(slot, row.slot, "S8.{}", row.row);
                assert!(sc.pushes.is_empty(), "S8.{} 不应有紧邻立即数压栈", row.row);
            }
            None => {
                // 两路站（S8.23／S8.30）：紧邻槽装载＝行文两槽之一；另一槽的装载在站前窗口内。
                let l = s8_row_line(row);
                let tp0 = two_path_of(l, 0);
                let slots = [tp0.slot_a, tp0.slot_b];
                let near = slot.unwrap();
                assert!(
                    slots.contains(&near),
                    "S8.{} 紧邻槽 {near:#x} 不在两路 {slots:#x?} 中",
                    row.row
                );
                assert!(
                    slots
                        .iter()
                        .any(|&s| s != near
                            && window_has_slot_load(&img, row.site - 0x40, row.site, s)),
                    "S8.{} 另一槽装载不在站前窗口",
                    row.row
                );
                if row.row == 23 {
                    let (slot_a, a_pushes, slot_b, b_pushes, common) =
                        scan_two_path(&img, row.site);
                    let rev = |v: &[i32]| v.iter().rev().map(|&x| i64::from(x)).collect::<Vec<_>>();
                    for x in [0, 1] {
                        let tp = two_path_of(l, x);
                        assert_eq!((slot_a, slot_b), (tp.slot_a, tp.slot_b), "S8.23 两槽");
                        // 路 A／B 的 (tag, 旗)＝各自压栈＋公共压栈之逆；mode＝两路公共的提升压栈。
                        let mut pa = a_pushes.clone();
                        pa.extend_from_slice(&common);
                        let mut pb = b_pushes.clone();
                        pb.extend_from_slice(&common);
                        assert_eq!(rev(&pa), tp.a[..2], "S8.23 路A (tag, 旗)");
                        assert_eq!(rev(&pb), tp.b[..2], "S8.23 路B (tag, 旗)");
                        assert_eq!(tp.a[2], tp.b[2], "S8.23 两路 mode 同值");
                        assert!(
                            window_has(&img, row.host, row.site, &push_bytes(tp.a[2] as i32)),
                            "S8.23 公共 mode 压栈不在宿主窗口"
                        );
                    }
                }
            }
        }
    }
    let literal = UNIT_REQUESTER_SITES
        .iter()
        .filter(|r| r.args.is_some())
        .count();
    assert_eq!(adjacent + hoisted, literal, "三立即数站皆有字节门");
    assert_eq!(hoisted, 1, "三立即数站中压栈提升者恰一站（S8.25）");
    assert_eq!(
        UNIT_REQUESTER_SITES
            .iter()
            .filter(|r| r.slot.is_none())
            .count(),
        2,
        "两路站恰两站（S8.23／S8.30）"
    );
}

#[test]
fn c8_unit_requesters_follow_site_args() {
    let md = footman();
    let load = load_clock_ms();
    let fresh = || UnitAnim::new(&md, load);
    let replay = |rows: &[u8]| {
        let mut b = fresh();
        for &r in rows {
            site_call(&mut b, &md, r);
        }
        b
    };
    // 建精灵体／换模型体：`(0,0,0)`→`(4,0,0)`。
    let mut a = fresh();
    a.build_sprite(&md);
    assert_eq!(a, replay(&[1, 2]), "建精灵体＝S8.1→S8.2");
    let mut a = fresh();
    a.change_model(&md);
    assert_eq!(a, replay(&[3, 4]), "换模型体＝S8.3→S8.4");
    // UANIM-3 迁移（E-0336 ⑤）：死亡／腐朽／消散＝CUnit 槽 +0xc 消息分派体驱动（U6 向量）——
    // 0xD0155→(1,0,1)＋清 bit0；0xD0159→撤 flesh＋(2,0,0)＋清 0x400 置 0x800；0xD015B→(3,0,1)。
    let (mut a, mut flags_5c) = (fresh(), 0);
    a.post_message(&md, lifecycle::MSG_DEATH, &mut flags_5c);
    assert_eq!(a, replay(&[25]), "死亡站＝消息 0xD0155→S8.25（U6：无守卫）");
    let (mut a, mut flags_5c) = (fresh(), engine::FLAG_5C_READY_0X200);
    a.post_message(&md, lifecycle::MSG_DECAY_BONE, &mut flags_5c);
    assert_eq!(
        a,
        replay(&[27]),
        "腐朽（骨）站＝消息 0xD0159→S8.27（U6：flesh 位 0x200 门开）"
    );
    assert_eq!(
        flags_5c,
        engine::FLAG_5C_READY_0X200 | lifecycle::FLAG_5C_DECAYED_0X800,
        "0xD0159 后＝flesh 位保持＋|0x800（U6：0x200→0xa00）"
    );
    let (mut a, mut flags_5c) = (fresh(), 0);
    a.post_message(&md, lifecycle::MSG_DISSIPATE, &mut flags_5c);
    assert_eq!(a, replay(&[28]), "消散站＝消息 0xD015B→S8.28（U6）");
    let mut a = fresh();
    a.request_stand_restore(&md);
    assert_eq!(a, replay(&[24]), "站立恢复＝S8.24");
    // 腐朽（肉）站：守卫 `[unit+0x5c]&0x200`。UANIM-3 锚改（E-0336 ⑤／U6）：守卫关 ⇒ 整体跳过、零槽调用
    // （旧读法「无守卫直发 S8.26」作废——U6：0xD0158∧0x000 ⇒ 槽序列 []）；守卫开 ⇒ 清 bit0、加 flesh、
    // (2,0,0)、|0x400，**0x200 保持**（旧读法「清就绪位」作废——U6：0x201→0x600）。
    let (mut a, mut flags_5c) = (fresh(), 0);
    let before = a.clone();
    a.post_message(&md, lifecycle::MSG_DECAY_FLESH, &mut flags_5c);
    assert_eq!(
        a, before,
        "腐朽（肉）站（无就绪位）＝整体跳过（U6：零槽调用）"
    );
    let (mut a, mut flags_5c) = (fresh(), engine::FLAG_5C_READY_0X200 | 0x40);
    a.post_message(&md, lifecycle::MSG_DECAY_FLESH, &mut flags_5c);
    assert_eq!(
        flags_5c, 0x640,
        "bit0 清、flesh 位 0x200 保持、|0x400、余位不动（U6：0x201→0x600）"
    );
    let mut want = fresh();
    want.set_tags(vec![engine::TAG_DECAY, engine::TAG_FLESH]);
    site_call(&mut want, &md, 26);
    assert_eq!(a, want, "腐朽（肉）站（就绪位置位）＝加 flesh 后 S8.26");

    // 出生／站立切换体（S8.22–S8.23）：UANIM-3 迁移（E-0336 ⑥定谳）——第二站按返回时长选路
    // （时长 ≠0.0f ⇒ +0x90 路 `(4,0,1)`；==0.0f ⇒ +0x8c 路 `(4,0x200,1)`），显式两路入口撤销。
    // footman birth 候选时长非零 ⇒ +0x90 路（时长 ==0 的 +0x8c 路由新套件 U2B／f1_f2 向量钉）。
    let tp = two_path_of(s8_row_line(site_row(23)), 0);
    assert_eq!(
        (tp.slot_a, tp.slot_b),
        (engine::SLOT_8C, engine::SLOT_90),
        "S8.23 两路槽序"
    );
    let mut a = fresh();
    let dur = a.request_birth_stand(&md, true).expect("arg1≠0 ⇒ 有请求");
    // footman 词表无 birth ⇒ `(0,0x200,1)` 零候选 ⇒ 返 0.0 ⇒ +0x8c 路（U2 `00000000` 行、F2 同族）；
    // 时长≠0 的 +0x90 路由新套件 `f1_f2_birth_stand_two_routes`（def_media，返回位型 0x40533333）钉。
    assert_eq!(dur, 0.0, "footman 无 birth ⇒ 零候选返 0.0");
    assert_eq!(
        a,
        replay(&[22, 24]),
        "出生／站立切换体·时长==0 ⇒ +0x8c 路＝S8.22→(4,0x200,1)"
    );

    // 双向站立请求体：`[ebp+0xc]≠0` 时先 `(0,0,0)`（S8.29），随后两路之一（S8.30）。
    for x in [0u8, 1] {
        let tp = two_path_of(s8_row_line(site_row(30)), i64::from(x));
        assert_eq!(
            (tp.slot_a, tp.slot_b),
            (engine::SLOT_90, engine::SLOT_8C),
            "S8.30 两路槽序"
        );
        let mut a = fresh();
        a.request_bidirectional_stand(&md, true, x, BidirectionalSecond::ViaSlot90);
        let mut want = replay(&[29]);
        want.slot_90(&md, tp.a[0] as u32, tp.a[1] as u32, tp.a[2] as u32);
        assert_eq!(a, want, "双向站立·经 +0x90（x={x}）");
        let mut a = fresh();
        a.request_bidirectional_stand(&md, true, x, BidirectionalSecond::ViaSlot8c);
        let mut want = replay(&[29]);
        want.slot_8c(&md, tp.b[0] as u32, tp.b[1] as u32, tp.b[2] as u32);
        assert_eq!(a, want, "双向站立·经 +0x8c（x={x}）");
        // `[ebp+0xc]==0`：不先调 `(0,0,0)`。
        let mut a = fresh();
        a.request_bidirectional_stand(&md, false, x, BidirectionalSecond::ViaSlot8c);
        let mut want = fresh();
        want.slot_8c(&md, tp.b[0] as u32, tp.b[1] as u32, tp.b[2] as u32);
        assert_eq!(a, want, "双向站立·无先调（x={x}）");
    }
}

#[test]
fn c8_i0_i1_i2_switch_callbacks() {
    let md = footman();
    // I0 常数：速率门／站立分量门／行走分量门。
    let i0 = emu().lines().find(|l| l.starts_with("I0 常数")).unwrap();
    let body = &i0[i0.find('：').unwrap() + '：'.len_utf8()..];
    let mut gates: Vec<(u32, f32)> = Vec::new();
    for seg in body.split('；') {
        let v = float_after(seg, "]=") as f32;
        if seg.contains("速率门") {
            // UANIM-3 迁移：三常数落 `switch`（E-0336 ③——值不变，模块换位）。
            assert_eq!(switch::SWITCH_RATE_GATE, v, "I0 速率门");
        } else if seg.contains("站立") {
            assert_eq!(switch::STAND_VEL_GATE, v, "I0 站立分量门");
        } else {
            assert!(seg.contains("行走"), "I0 段 {seg}");
            assert_eq!(switch::WALK_VEL_GATE, v, "I0 行走分量门");
        }
        gates.push((int_after(seg, "[") as u32, v));
    }
    assert_eq!(gates.len(), 3, "I0 三常数");
    if let Some(data) = game_dll() {
        let img = PeImage::parse(&data).expect("Game.dll PE 解析");
        for (va, v) in gates {
            assert_eq!(f32::from_bits(u32_at(&img, va)), v, "I0 常数 {va:#010x}");
        }
    }

    // I1 决策表：每格新建单位（标签表 [0]）；速度分量 0 ⇒ 两分量门皆不过（显式输入）。
    let load = load_clock_ms();
    let mut cells = 0;
    for l in emu()
        .lines()
        .filter(|l| l.trim_start().starts_with("速率 ") && l.contains("速度阈值 "))
    {
        let t = l.trim_start();
        // 阈值写作半开区间 `[lo,hi)`：取到右括号前、补方括号收尾再解析。
        let at = t.find("速度阈值 ").unwrap() + "速度阈值 ".len();
        let close = at + t[at..].find(')').unwrap();
        let th = ints(&parse_lit(&format!("{}]", &t[at..close]), 0).unwrap().0);
        assert_eq!(th.len(), 2, "I1 阈值 {t}");
        // UANIM-3 迁移（E-0336 ③）：速度输入＝`UnitSide` 显式输入面——I1 表速率列＝读出域（旧 `SwitchInputs.rate`
        // 同域），存 `lga_rate_c0`（存储域＝读出÷32，指数域≠0 ⇒ 位级 +0x02800000 恰 ×32）；分量 0.0 ⇒ 两分量门
        // 皆不过（同旧显式输入）；阈值 `[0x2f8]`／`[0x2fc]`（旧 fast_lo／fast_hi 同域）。
        let rate = float_after(t, "速率 ") as f32;
        let cur = int_after(t, "当前标签 ") as i32;
        let (stand, walk) = t.split_once("；行走回调⇒").unwrap();
        let mut a = UnitAnim::new(&md, load);
        a.set_tags(vec![engine::TAG_BIRTH]);
        a.side.lga_rate_c0 = rate / 32.0;
        a.side.f2f8 = th[0] as f32;
        a.side.f2fc = th[1] as f32;
        a.stand_switch(&md, cur);
        assert_eq!(
            tag_list(&a),
            u32s(&lists_after(stand, "标签表")[0]),
            "I1 站立 {t}"
        );
        assert_eq!(ring_of(&a), rings_in(stand)[0], "I1 站立环 {t}");
        let mut a = UnitAnim::new(&md, load);
        a.set_tags(vec![engine::TAG_BIRTH]);
        a.side.lga_rate_c0 = rate / 32.0;
        a.side.f2f8 = th[0] as f32;
        a.side.f2fc = th[1] as f32;
        a.walk_switch(&md, cur);
        assert_eq!(
            tag_list(&a),
            u32s(&lists_after(walk, "标签表")[0]),
            "I1 行走 {t}"
        );
        assert_eq!(ring_of(&a), rings_in(walk)[0], "I1 行走环 {t}");
        cells += 1;
    }
    assert_eq!(cells, 6, "I1 六例");

    // I2：登记站立回调为 kind 8（速率 300、阈值 (0,300)——探针源输入）；派发一次⇒回调执行且登记位自清；
    // 再派发不进回调（引擎返 −1）。UANIM-3 迁移（E-0336 ①②）：事件核落 `sprite_event`（ctor 初值
    // kind8 cur=−1、派发＝一次性清登记位），速率输入同 I1 换 `UnitSide`。
    let i2 = pass_line(emu(), "I2");
    let kind = sprite_event::EVENT_KIND_SWITCH;
    let mut a = UnitAnim::new(&md, load);
    a.set_tags(vec![engine::TAG_BIRTH]);
    a.side.lga_rate_c0 = 300.0 / 32.0;
    a.side.f2f8 = 0.0;
    a.side.f2fc = 300.0;
    assert!(!a.event_registered(kind), "I2 未登记");
    a.register_event(kind, EventCallback::StandSwitch, 0.0);
    assert!(a.event_registered(kind), "I2 登记位");
    assert!(a.dispatch_event(&md, kind).ran, "I2 首派发进回调");
    assert_eq!(
        tag_list(&a),
        u32s(&lists_after(i2, "标签表")[0]),
        "I2 回调后标签表"
    );
    assert_eq!(ring_of(&a), rings_in(i2)[0], "I2 回调后环");
    assert!(!a.event_registered(kind), "I2 登记位自清");
    let after = a.clone();
    assert!(!a.dispatch_event(&md, kind).ran, "I2 再派发不进回调");
    assert_eq!(a, after, "I2 再派发状态不变");
}

fn tag_list(a: &UnitAnim) -> Vec<u32> {
    a.tags().to_vec()
}
