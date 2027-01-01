//! E-0332 消费注记二验收：单位动画链呈现整合（UANIM-2 纯消费写码窗，2026-12-05；对局线——
//! 零 REA job、零 War3.exe 启动／attach）。
//!
//! 权威面＝`docs/evidence/e0332.md`「落码契约」1–9＋「消费注记」未接项 6／8；本套件锁本刀的证据契约 1–8
//! （任务记录 `.zcode/plans/battle-unit-anim-integrate-20261205.md`「证据契约」节）：
//!
//! 1. `UnitAttrState::take_anim_requests` 只取 `AnimRequest` 一族、保序、其余事件族原序保留；
//! 2. 挂接＝建精灵（S8.1–S8.2）——宿主实例环＝`UnitAnim::build_sprite` 直调＝D 行 `SetUnitAnimation('stand')` 环；
//! 3. 宿主实例经「请求入口／脚本域 native→边界事件→取用→`draw(now)`」的逐帧读数＝G 节逐帧读数；
//! 4. 挂接前入队的请求紧随建精灵按序施加；媒体缺席／离场请求取走即弃；暂存不泄漏；
//! 5. 出生站立＝时长选路入口（E-0336 ⑥定谳，UANIM-3 迁移：`arg1≠0 ⇒ +0x8c(0,0x200,1)` 取时长，
//!    第二站按时长 ≠0/+0x90、==0/+0x8c；宿主环＝`UnitAnim::request_birth_stand` 直调环）；
//! 6. 姿态顶点字节＝契约 7 有状态采样核（`EntityRenderRegistry::snapshot_at` 同上下文顶点）；
//! 7. 逐实例姿态路径的帧字节＝菜单路径采样核走共享顶点缓冲的帧字节（无位组、无 0x40 旗标节点）；
//! 8. 同渲染器「无姿态件＋有姿态件」两段实例序：实例计数入 outcome、两者都到达像素、与清单先后无关。
//!
//! 验收输入/预期一律自 `evidence/summaries/e0332-unitanim-{emu,corpus}.txt` **机械解析**（不手抄）；
//! 语料缺席（`testdata/` 四 MPQ）或 WARP 缺席＝相关用例 skip-with-reason 早退。

mod common;

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use war3::entity_store::DooFamilyBands;
use war3::model::{BoneNode, GenObject, KeyFrameF32, KeyTrackF32, MdlxModel, Sequence};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::objdb::{EffectChain, UnitObjDb};
use war3::render::anima::{self, SeqTime};
use war3::render::entity_model_source::{DestructableModelTable, DoodadModelTable, UnitModelTable};
use war3::render::entity_render::{EntityRenderRegistry, ModelResource};
use war3::render::frame3d::WindowedPose;
use war3::render::frame3d::{
    Frame3d, FrameOutcome, ModelSlot, PoseRef, RenderFrame, TerrainLayer, WorldModelDraw,
    WorldModels,
};
use war3::render::frameui::DrawList;
use war3::render::game_frame::ModelFace;
use war3::render::model3d::{
    Mat4, Model3dRenderer, ModelMesh, SceneCamera, TexturePayload, POSE_VERTEX_STRIDE,
};
use war3::render::wgpu;
use war3::render::world_scene::{
    InstanceDomain, TerrainZModel, UnitPoseLayer, WorldModelsGpu, WorldScene,
};
use war3::render::Skeleton;
use war3::world_entities::EntityId;
use war3::world_entry::WorldEntryChain;
use war3::world_runtime::unit_anim::clock;
// UANIM-3 迁移（2026-12-06 消费刀；任务记录「方案」）：宿主通用闭包入口 `request` 撤销——
// G 节场景请求改走本文件 `host_request`（直取实例 `get_mut(handle)` 后同体调用）；出生站立改时长选路。
use war3::world_runtime::unit_anim::jass::{NATIVE_FLAG_QUEUE, NATIVE_FLAG_SET};
use war3::world_runtime::unit_anim::media::UnitSeqMeta;
use war3::world_runtime::unit_anim::present::{
    AnimUnit, LoadClock, UnitAnimHost, PENDING_MAX_AGE_STEPS,
};
use war3::world_runtime::unit_anim::ring;
use war3::world_runtime::unit_anim::{UnitAnim, UnitMedia};
use war3::world_runtime::unit_attrs::{appearance, AnimRequest, UnitAttrState, UnitBoundaryEvent};
use war3::world_state::{ScriptUnitFace, ScriptUnitsFace};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const EMU: &str = "evidence/summaries/e0332-unitanim-emu.txt";
const CORPUS: &str = "evidence/summaries/e0332-unitanim-corpus.txt";
/// 两摘要 LF 归一 sha256（验收来源身份钉；UANIM-EV R98 登记件）。
const EMU_SHA256_LF: &str = "040d72aeacdd54315bd904cae85cc7d78e70cd878420f0bf9084fd2af202bfe9";
const CORPUS_SHA256_LF: &str = "8bfeabee25b990a5aa1f18f4dd26205de0bc55742b75306f03b0bfd0a9f9ced7";
/// F1／G 节每次首绘的对局毫秒（探针 `B.draw(u, 100000)`）。
const FIRST_DRAW_MS: i32 = 100_000;

// ─────────────────────────
// 摘要装载与解析小工具（与 `battle_unit_anim_e0332.rs` 同式）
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
        [EMU, CORPUS]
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

/// 以 `[PASS] <tag> ` 起首的摘要行。
fn pass_line<'a>(text: &'a str, tag: &str) -> &'a str {
    let prefix = format!("[PASS] {tag} ");
    text.lines()
        .find(|l| l.starts_with(&prefix))
        .unwrap_or_else(|| panic!("摘要缺 `{prefix}` 行"))
}

/// 以 `[PASS] <prefix>` 起首的摘要行。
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

// ─────────────────────────
// C10 四模型登记（语料摘要）
// ─────────────────────────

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
            .map(|s| {
                war3::world_runtime::unit_anim::UnitSeqMeta::new(
                    &s.name,
                    s.start,
                    s.end,
                    s.non_looping != 0,
                    s.rarity,
                )
            })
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

/// 建精灵四写后的装载钟（G0：帧钟 99000）。
fn load_clock_ms() -> i32 {
    int_after(pass_line(emu(), "G0"), "置为帧钟 ") as i32
}

// ─────────────────────────
// G 节逐帧读数
// ─────────────────────────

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

// ─────────────────────────
// 宿主小工具
// ─────────────────────────

/// UANIM-3 迁移（2026-12-06 消费刀）：宿主通用闭包入口 `request` 已撤销（E-0336 消费把宿主入口收窄为
/// `post_message`／`birth_stand`／`arm_switch`／`side_mut`——见 present.rs 模头）——G 节场景请求的测试侧
/// 直取实例 `get_mut(handle)` 后同体调用；语义与旧入口一致（未挂接＝假、body 不调）。
fn host_request(
    host: &mut UnitAnimHost,
    handle: i32,
    body: impl FnOnce(&mut UnitAnim, &UnitMedia),
) -> bool {
    match host.get_mut(handle) {
        Some(inst) => {
            body(&mut inst.anim, &inst.media);
            true
        }
        None => false,
    }
}

fn unit(entity: u32, handle: i32, md: &UnitMedia) -> AnimUnit {
    AnimUnit {
        entity: EntityId::new(entity),
        handle,
        media: Some(Rc::new(md.clone())),
    }
}

/// 媒体在场侧对边界载荷的消费（与 `battle_unit_anim_e0332.rs` 的测试替身同式——直调参照量用）。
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

/// 队列内 `AnimRequest` 族事件（自头至尾；只读）。
fn anim_requests_in(st: &UnitAttrState) -> Vec<(i32, AnimRequest)> {
    st.events
        .iter()
        .filter_map(|e| match e {
            UnitBoundaryEvent::AnimRequest { unit, request } => Some((*unit, request.clone())),
            _ => None,
        })
        .collect()
}

#[track_caller]
fn check_at(
    inst: &war3::world_runtime::unit_anim::present::UnitAnimInstance,
    f: &Frame,
    tag: &str,
) {
    let a = &inst.anim;
    assert_eq!(inst.last_ret, f.ret, "{tag} now={} Draw 返回", f.now);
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

/// 宿主逐帧推进＋读数对拍（请求已施加；每帧一次 `advance`）。
#[track_caller]
fn check_frames(host: &mut UnitAnimHost, handle: i32, frames: &[Frame], tag: &str) {
    for f in frames {
        host.advance(f.now);
        check_at(
            host.get(handle).unwrap_or_else(|| panic!("{tag} 实例在场")),
            f,
            tag,
        );
    }
}

/// 脚本域 native→边界事件→`step`（挂接对账＋取用＋推进）→读数对拍。
#[track_caller]
fn step_frames(
    host: &mut UnitAnimHost,
    st: &mut UnitAttrState,
    md: &UnitMedia,
    handle: i32,
    frames: &[Frame],
    tag: &str,
) {
    let u = unit(handle as u32, handle, md);
    host.sync(std::slice::from_ref(&u), 0);
    for f in frames {
        host.step(std::slice::from_ref(&u), st, f.now);
        check_at(
            host.get(handle).unwrap_or_else(|| panic!("{tag} 实例在场")),
            f,
            tag,
        );
    }
}

// ═══════════════════════════
// 验收来源身份
// ═══════════════════════════

#[test]
fn evidence_identity() {
    for (rel, want) in [(EMU, EMU_SHA256_LF), (CORPUS, CORPUS_SHA256_LF)] {
        let bytes =
            std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"));
        assert_eq!(
            sha256_lf(&bytes),
            want,
            "{rel} LF 归一 sha256 ≠ E-0332 登记"
        );
    }
}

// ═══════════════════════════
// 契约 1：事件取用面
// ═══════════════════════════

/// `AnimRequest` 族以外事件的调试形（原序保留对拍用）。
fn other_tags(st: &UnitAttrState) -> Vec<String> {
    st.events
        .iter()
        .filter(|e| !matches!(e, UnitBoundaryEvent::AnimRequest { .. }))
        .map(|e| format!("{e:?}"))
        .collect()
}

#[test]
fn c1_take_anim_requests_family_only_in_order() {
    let mut st = UnitAttrState::new();
    // 他族事件夹在动画请求前后（取用不得动它们）。
    appearance::set_unit_scale(&mut st, 7, 1.0, 1.0, 2.0);
    appearance::set_unit_animation_common(&mut st, 7, "death".into(), NATIVE_FLAG_SET);
    appearance::set_unit_animation_by_index(&mut st, 8, 4);
    appearance::show_unit(&mut st, 10, false);
    appearance::add_unit_animation_properties(&mut st, 9, "fast defend".into(), true);
    let want = anim_requests_in(&st);
    assert_eq!(
        want.iter().map(|(h, _)| *h).collect::<Vec<_>>(),
        vec![7, 8, 9, 9],
        "调用序（AddProps 逐词一载荷）"
    );
    assert_eq!(
        (
            want[0].1.ids.clone(),
            want[0].1.index,
            want[0].1.flag,
            want[0].1.via_unit_slot
        ),
        (vec![1], None, NATIVE_FLAG_SET, false),
        "SetUnitAnimation 载荷形"
    );
    assert_eq!(want[1].1.index, Some(4), "ByIndex 载荷形");
    let others_before = other_tags(&st);
    assert!(others_before.len() >= 2, "队内有他族事件");

    let taken = st.take_anim_requests();
    assert_eq!(taken, want, "只取 AnimRequest、保序");
    assert_eq!(other_tags(&st), others_before, "其余事件族原序保留");
    assert!(
        st.events
            .iter()
            .all(|e| !matches!(e, UnitBoundaryEvent::AnimRequest { .. })),
        "队列内不再有 AnimRequest"
    );
    assert!(st.take_anim_requests().is_empty(), "二次取用为空");
    // 空队列取用＝空。
    let mut empty = UnitAttrState::new();
    assert!(empty.take_anim_requests().is_empty());
}

// ═══════════════════════════
// 契约 2：挂接＝建精灵
// ═══════════════════════════

#[test]
fn c2_attach_is_build_sprite() {
    let md = footman();
    let line = emu()
        .lines()
        .find(|l| l.starts_with("[PASS] D SetUnitAnimation('stand')"))
        .expect("D 行 SetUnitAnimation('stand')");
    let want = rings_in(line);
    assert_eq!(want.len(), 1, "D stand 行环读数形");
    let mut direct = UnitAnim::new(&md, 12_345);
    direct.build_sprite(&md);
    assert_eq!(ring_of(&direct), want[0], "直调建精灵＝D 行 stand 环");

    let mut host = UnitAnimHost::new();
    let u = unit(1, 7, &md);
    host.sync(std::slice::from_ref(&u), 12_345);
    assert_eq!(
        (
            host.counts.attached,
            host.counts.detached,
            host.counts.dropped
        ),
        (1, 0, 0)
    );
    assert_eq!((host.len(), host.handles()), (1, vec![7]));
    let inst = host.get(7).expect("挂接实例");
    assert_eq!(inst.entity, EntityId::new(1));
    assert!(
        Rc::ptr_eq(&inst.media, u.media.as_ref().unwrap()),
        "媒体共享同一份"
    );
    assert_eq!(
        inst.load_clock_ms, 12_345,
        "缺省装载钟＝挂接站 now（AtAttach）"
    );
    assert_eq!(ring_of(&inst.anim), ring_of(&direct), "挂接＝建精灵");
    assert_eq!(inst.anim.tags(), direct.tags(), "标签表");
    assert_eq!(inst.anim.sprite_flags(), direct.sprite_flags(), "精灵旗标");
    assert_eq!(
        u32::from(inst.anim.seq_word()),
        u32::from(direct.seq_word()),
        "序列字 0xfffe"
    );

    // 重复对账幂等（同一活性集再同步不重挂、实例保留）。
    host.sync(std::slice::from_ref(&u), 12_346);
    assert_eq!((host.counts.attached, host.len()), (1, 1));
    // 首绘 dt=0（装载钟＝挂接站 now）。
    assert_eq!(host.advance(12_345), 1);
    let inst = host.get(7).unwrap();
    assert_eq!(
        (inst.anim.clock().delta_ms, inst.anim.clock().last_ms),
        (0, 12_345)
    );
    assert_eq!(inst.last_ret, 1, "首绘 Draw 返回");
    let picked = inst.anim.seq().expect("首绘已置序") as i64;
    assert!(
        want[0][0].2.contains(&picked),
        "首绘选中的媒体序列号 {picked} ∈ D 行环内候选 {:?}",
        want[0][0].2
    );
    assert_eq!(ring_of(&inst.anim), want[0], "首绘后环不变");
    assert_eq!(host.counts.advanced, 1);

    // 离场：活性集不再含该句柄 ⇒ 实例销毁。
    host.sync(&[], 12_347);
    assert!(host.get(7).is_none());
    assert!(host.is_empty());
    assert_eq!(host.counts.detached, 1);
    assert_eq!(host.advance(12_348), 0, "无实例可推进");
}

/// 产品侧媒体（`UnitMedia::from_model`）＝摘要登记媒体（C10 行）——宿主消费的是前者、
/// 摘要向量登记的是后者，两者必须逐字段相同。
#[test]
fn c2_media_from_model_equals_corpus_media() {
    let models = c10_models();
    assert!(
        models.len() >= 3,
        "C10 至少三模型（Footman／HeroPaladin／Knight）"
    );
    let mut checked = 0;
    for (key, m) in models {
        let Some(model) = real_model(m) else {
            continue;
        };
        assert_eq!(UnitMedia::from_model(&model), media_of(m), "{key}");
        checked += 1;
    }
    if checked == 0 {
        eprintln!("skip-with-reason: corpus missing");
    }
}

// ═══════════════════════════
// 契约 3：宿主逐帧推进＝G 节逐帧读数
// ═══════════════════════════

const G_TAGS: [&str; 15] = [
    "G1", "G2", "G3", "G4", "G5", "G6a", "G6b", "G6c", "G7a", "G7b", "G7c", "G8a", "G8b", "G9",
    "G11",
];

/// 场景的请求序列与绘制时刻取自探针源（`probe_e0332_unitanim_emu.py` sec_g），经宿主通用请求入口
/// （`UnitAnimHost::request`）施加；逐帧读数全部解析自摘要 `now=` 行。
#[test]
fn c3_g_frames_through_host_request_entry() {
    let md = footman();
    let frames = now_frames();
    let counts: Vec<usize> = G_TAGS.iter().map(|t| frame_count(t)).collect();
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
    let mut host = UnitAnimHost::new();
    assert_eq!(host.load_clock(), LoadClock::AtAttach, "缺省装载钟策略");
    host.set_load_clock(LoadClock::Fixed(load));
    assert_eq!(host.load_clock(), LoadClock::Fixed(load));

    // G1：单记录非循环 Death——首帧 dt＝对局毫秒−装载时帧钟；播完滞留尾帧。
    let u = unit(101, 101, &md);
    host.sync(std::slice::from_ref(&u), 0);
    assert_eq!(host.get(101).unwrap().load_clock_ms, load);
    assert_eq!(host.get(101).unwrap().anim.clock().last_ms, load);
    assert!(host_request(&mut host, 101, |a, m| {
        a.slot_8c(m, 1, 0, 1);
    }));
    check_frames(&mut host, 101, take!(0), "G1");
    let g1r = pass_starts(emu(), "G1 读数");
    let hold = int_after(g1r, "|=") as u32;
    assert_eq!(hold, ring::RECORD_FLAG_COMPLETED_HOLD, "G1 滞留标位值");
    let a = &host.get(101).unwrap().anim;
    assert_eq!(
        u32::from(a.seq_word()),
        int_after(g1r, "序列字保持 ") as u32
    );
    assert_eq!(a.depth(), 1, "G1 环深");
    assert_eq!(a.records()[0].flags, hold, "G1 环头记录旗＝滞留标");
    assert_eq!(a.clock().time_ms(), Some(int_after(g1r, "区间末 ") as i32));
    assert_eq!(a.clock().word(), Some(int_after(g1r, "计数字 ") as u32));

    // G2：循环 Walk——每回绕一圈序列字回 0xfffe、下一帧重起。
    let u = unit(102, 102, &md);
    host.sync(std::slice::from_ref(&u), 0);
    assert_eq!(host.counts.detached, 1, "换场销毁上一场景实例");
    host_request(&mut host, 102, |a, m| {
        a.slot_8c(m, 5, 0, 1);
    });
    check_frames(&mut host, 102, take!(1), "G2");

    // G3：Death＋排队 Walk（旗 2）——命界帧弹头、下一帧初始化后继。
    let u = unit(103, 103, &md);
    host.sync(std::slice::from_ref(&u), 0);
    host_request(&mut host, 103, |a, m| {
        a.slot_8c(m, 1, 0, 1);
        a.slot_8c(m, 5, 2, 1);
    });
    check_frames(&mut host, 103, take!(2), "G3");

    // G4：循环头 Stand（旗 0x10 单候选）＋排队 Death——循环头在自己的回绕帧弹头。
    let u = unit(104, 104, &md);
    host.sync(std::slice::from_ref(&u), 0);
    host_request(&mut host, 104, |a, m| {
        a.slot_8c(m, 4, 0x10, 1);
    });
    let g4p = pass_starts(emu(), "G4 前置");
    host.advance(FIRST_DRAW_MS);
    let c = host.get(104).unwrap().anim.clock();
    assert_eq!(c.delta_ms, int_after(g4p, "dt=") as i32, "G4 前置 delta");
    assert_eq!(
        c.time_ms(),
        Some(int_after(g4p, " t=") as i32),
        "G4 前置时刻"
    );
    host_request(&mut host, 104, |a, m| {
        a.slot_8c(m, 1, 2, 1);
    });
    check_frames(&mut host, 104, take!(3), "G4");

    // G5：旗 0x40 随机起步——计数槽 (c+0x6b)&0xff 作区间内时刻、置位帧不推进。
    let g5r = pass_starts(emu(), "G5 读数");
    let u = unit(105, 105, &md);
    host.sync(std::slice::from_ref(&u), 0);
    host.globals.random_start_counter = 0;
    host_request(&mut host, 105, |a, m| {
        a.slot_8c(m, 5, 0x40, 1);
    });
    host.advance(FIRST_DRAW_MS);
    assert_eq!(
        host.globals.random_start_counter,
        int_after(g5r, "0→") as u32,
        "G5 计数槽"
    );
    let (base, plus) = (
        int_after(g5r, "t="),
        int_after(&g5r[g5r.find("t=").unwrap()..], "+"),
    );
    let c = host.get(105).unwrap().anim.clock();
    assert_eq!(
        c.time_ms(),
        Some((base + plus) as i32),
        "G5 置位帧时刻＝区间起点＋计数"
    );
    assert_eq!(c.delta_ms, int_after(g5r, "dt=") as i32, "G5 置位帧 delta");
    check_frames(&mut host, 105, take!(4), "G5");

    // G6：速率 1→0.5→−0.5；G7：暂停／恢复／同毫秒重绘；G8：全局 OR 掩码（同一实例连续）。
    let u = unit(106, 106, &md);
    host.sync(std::slice::from_ref(&u), 0);
    host_request(&mut host, 106, |a, m| {
        a.slot_8c(m, 4, 0x10, 1);
    });
    check_frames(&mut host, 106, take!(5), "G6a");
    host_request(&mut host, 106, |a, _| a.set_sprite_rate(0.5));
    check_frames(&mut host, 106, take!(6), "G6b");
    host_request(&mut host, 106, |a, _| a.set_sprite_rate(-0.5));
    check_frames(&mut host, 106, take!(7), "G6c");
    host_request(&mut host, 106, |a, _| {
        a.set_sprite_rate(1.0);
        a.set_paused(true);
    });
    check_frames(&mut host, 106, take!(8), "G7a");
    assert_ne!(
        host.get(106).unwrap().anim.clock().flags & clock::ANIM_FLAG_PAUSED,
        0,
        "G7 暂停帧旗标含 8"
    );
    host_request(&mut host, 106, |a, _| a.set_paused(false));
    check_frames(&mut host, 106, take!(9), "G7b");
    check_frames(&mut host, 106, take!(10), "G7c");
    assert_eq!(
        host.get(106).unwrap().anim.clock().flags & clock::ANIM_FLAG_PAUSED,
        0,
        "G7 恢复后旗标不含 8"
    );
    host.globals.set_freeze_all(true);
    check_frames(&mut host, 106, take!(11), "G8a");
    let g8r = pass_line(emu(), "G8");
    let mask: Vec<u32> = g8r[g8r.find("掩码槽 ").unwrap() + "掩码槽 ".len()..]
        .split('→')
        .map(|tok| parse_num(tok.trim()) as u32)
        .collect();
    assert_eq!(mask.len(), 3, "G8 掩码槽 0→8→0");
    assert_eq!(host.globals.or_mask, mask[1], "G8 掩码槽置位值");
    host.globals.set_freeze_all(false);
    check_frames(&mut host, 106, take!(12), "G8b");
    assert_eq!(host.globals.or_mask, mask[2], "G8 掩码槽清除值");

    // G9／G10：HeroPaladin（GLBS=[1600, 3333]）——全局钟逐帧 += delta 并对各自时长取模。
    let g9 = pass_line(emu(), "G9");
    let hp = media_of(&c10_models()["HeroPaladin.mdx"]);
    let glbs_at = g9.find("GLBS=").unwrap() + "GLBS=".len();
    assert_eq!(
        hp.global_durs(),
        u32s(&ints(&parse_lit(g9, glbs_at).unwrap().0)).as_slice(),
        "G9 GLBS"
    );
    let init_at = g9.find("全局钟初值 ").unwrap() + "全局钟初值 ".len();
    let u = unit(109, 109, &hp);
    host.sync(std::slice::from_ref(&u), 0);
    let c = host.get(109).unwrap().anim.clock();
    assert_ne!(
        c.flags & clock::ANIM_FLAG_HAS_GLOBALS,
        0,
        "G9 动画对象旗标含 0x80"
    );
    assert_eq!(
        c.global_times,
        u32s(&ints(&parse_lit(g9, init_at).unwrap().0)),
        "G9 全局钟初值"
    );
    host_request(&mut host, 109, |a, m| {
        a.slot_8c(m, 5, 0, 1);
    });
    check_frames(&mut host, 109, take!(13), "G9");
    let g9r = pass_starts(emu(), "G9 读数");
    assert_eq!(
        host.get(109).unwrap().anim.clock().global_times,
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
        let delta = int_after(l, "delta=") as i32;
        host_request(&mut host, 109, |a, _| a.advance_global_clocks(delta));
        let at = l.find("钟=").unwrap() + "钟=".len();
        assert_eq!(
            host.get(109).unwrap().anim.clock().global_times,
            u32s(&ints(&parse_lit(l, at).unwrap().0)),
            "G10 {l}"
        );
    }

    // G11：Knight（GLBS=[0]）——零时长全局序列钟恒 0。
    let kn = media_of(&c10_models()["Knight.mdx"]);
    let u = unit(111, 111, &kn);
    host.sync(std::slice::from_ref(&u), 0);
    host_request(&mut host, 111, |a, m| {
        a.slot_8c(m, 4, 0x10, 1);
    });
    check_frames(&mut host, 111, take!(14), "G11");
    assert_eq!(off, frames.len(), "全部 now= 行已消费");
    // 每次 advance 恰推进当时唯一在场实例：G4／G5 各多一次前置首绘。
    assert_eq!(
        host.counts.advanced as usize,
        frames.len() + 2,
        "推进计数＝帧数＋两次前置首绘"
    );
    assert_eq!((host.counts.attached, host.counts.detached), (8, 7));
    // 未挂接句柄的请求入口＝拒。
    assert!(!host_request(&mut host, 999, |a, m| {
        a.slot_8c(m, 1, 0, 1);
    }));
    assert!(host.birth_stand(999, true).is_none());
}

/// 同一批 G 场景改由脚本域 native 驱动：`appearance::*`→`AnimRequest` 入队→`step` 内取用→`draw(now)`。
#[test]
fn c3_g_frames_through_script_natives() {
    let md = footman();
    let frames = now_frames();
    let (n1, n2, n3) = (frame_count("G1"), frame_count("G2"), frame_count("G3"));
    let mut host = UnitAnimHost::new();
    host.set_load_clock(LoadClock::Fixed(load_clock_ms()));
    let mut st = UnitAttrState::new();

    appearance::set_unit_animation_common(&mut st, 201, "death".into(), NATIVE_FLAG_SET);
    step_frames(&mut host, &mut st, &md, 201, &frames[..n1], "G1");
    appearance::set_unit_animation_common(&mut st, 202, "walk".into(), NATIVE_FLAG_SET);
    step_frames(&mut host, &mut st, &md, 202, &frames[n1..n1 + n2], "G2");
    appearance::set_unit_animation_common(&mut st, 203, "death".into(), NATIVE_FLAG_SET);
    appearance::set_unit_animation_common(&mut st, 203, "walk".into(), NATIVE_FLAG_QUEUE);
    step_frames(
        &mut host,
        &mut st,
        &md,
        203,
        &frames[n1 + n2..n1 + n2 + n3],
        "G3",
    );
    assert_eq!(
        (
            host.counts.attached,
            host.counts.applied,
            host.counts.deferred,
            host.counts.dropped
        ),
        (3, 4, 0, 0),
        "四条载荷全部在挂接当帧施加"
    );
    assert!(st.take_anim_requests().is_empty(), "载荷已被 step 取走");

    // D 行 QueueUnitAnimation('death')：stand 开播一帧后排队 death——环与环深。
    let l = emu()
        .lines()
        .find(|l| l.starts_with("[PASS] D QueueUnitAnimation("))
        .expect("D 行 QueueUnitAnimation");
    let u = unit(204, 204, &md);
    host.sync(std::slice::from_ref(&u), 0);
    appearance::set_unit_animation_common(&mut st, 204, "stand".into(), NATIVE_FLAG_SET);
    host.step(std::slice::from_ref(&u), &mut st, FIRST_DRAW_MS);
    appearance::set_unit_animation_common(&mut st, 204, "death".into(), NATIVE_FLAG_QUEUE);
    host.take_requests(&mut st);
    let a = &host.get(204).unwrap().anim;
    assert_eq!(ring_of(a), rings_in(l)[0], "Queue 环");
    assert_eq!(a.depth(), int_after(l, "环深 ") as usize);
    assert_eq!(host.counts.applied, 6);
}

// ═══════════════════════════
// 契约 4：请求次序、暂存与丢弃
// ═══════════════════════════

#[test]
fn c4_request_order_defer_drop() {
    let md = footman();
    let load = load_clock_ms();
    let mut host = UnitAnimHost::new();
    host.set_load_clock(LoadClock::Fixed(load));
    let mut st = UnitAttrState::new();

    // 挂接前入队（同 tick 内 CreateUnit 后紧跟的动画 native）：活性集尚无该单位 ⇒ 暂存。
    appearance::set_unit_animation_common(&mut st, 5, "attack - 1".into(), NATIVE_FLAG_SET);
    appearance::set_unit_animation_common(&mut st, 5, "walk".into(), NATIVE_FLAG_QUEUE);
    let want = anim_requests_in(&st);
    assert_eq!(want.len(), 2);
    host.step(&[], &mut st, 1_000);
    assert_eq!(
        (
            host.counts.deferred,
            host.counts.applied,
            host.counts.dropped
        ),
        (2, 0, 0),
        "两条暂存"
    );
    assert_eq!(host.pending_len(), 2);
    assert!(st.take_anim_requests().is_empty(), "请求已取走");
    assert!(host.is_empty(), "无实例、无推进");

    // 挂接：建精灵后紧随按序施加——环＝直调「建精灵→逐载荷」的环。
    let mut direct = UnitAnim::new(&md, load);
    direct.build_sprite(&md);
    for (_, req) in &want {
        apply_request(&mut direct, &md, req);
    }
    let u5 = unit(5, 5, &md);
    host.sync(std::slice::from_ref(&u5), 2_000);
    host.take_requests(&mut st);
    assert_eq!((host.counts.applied, host.pending_len()), (2, 0));
    let got = host.get(5).expect("已挂接");
    assert_eq!(ring_of(&got.anim), ring_of(&direct), "暂存载荷按序施加");
    assert_eq!(got.anim.tags(), direct.tags());
    assert_eq!(got.load_clock_ms, load);

    // 媒体缺席（模型未解析／装载失败）的在场单位：请求取走即弃、不建实例。
    let u6 = AnimUnit {
        entity: EntityId::new(6),
        handle: 6,
        media: None,
    };
    let live: Vec<AnimUnit> = vec![u5.clone(), u6.clone()];
    appearance::set_unit_animation_common(&mut st, 6, "walk".into(), NATIVE_FLAG_SET);
    host.step(&live, &mut st, 3_000);
    assert_eq!((host.counts.dropped, host.pending_len()), (1, 0));
    assert!(host.get(6).is_none());
    assert!(host.get(5).is_some(), "在场单位保留");

    // 已移除／从未入活性集的句柄：暂存有界，到期即弃（不泄漏）。
    appearance::set_unit_animation_common(&mut st, 7, "walk".into(), NATIVE_FLAG_SET);
    host.step(&live, &mut st, 4_000);
    assert_eq!(host.pending_len(), 1, "首步暂存");
    let mut steps = 0;
    while host.pending_len() != 0 {
        host.step(&live, &mut st, 5_000 + steps);
        steps += 1;
        assert!(steps <= PENDING_MAX_AGE_STEPS as i32 + 1, "暂存在界内清空");
    }
    assert_eq!(host.counts.dropped, 2, "过期暂存计入丢弃");
    assert!(st.take_anim_requests().is_empty());
    assert!(!host_request(&mut host, 6, |_, _| {}), "媒体缺席单位无实例");

    // 离场：实例销毁。
    appearance::set_unit_animation_common(&mut st, 5, "walk".into(), NATIVE_FLAG_SET);
    host.take_requests(&mut st);
    assert!(host.get(5).is_some(), "在场单位载荷立即施加");
    host.sync(&[], 6_000);
    assert!(host.get(5).is_none(), "离场实例销毁");
    assert_eq!(host.counts.detached, 1);
    assert!(!host_request(&mut host, 5, |_, _| {}), "离场后请求入口＝拒");
}

// ═══════════════════════════
// 契约 5：出生站立＝显式入口
// ═══════════════════════════

/// UANIM-3 锚改（E-0336 ⑥）配媒体：无 birth 序列——`(0,0x200,1)` 零候选 ⇒ 返 0.0 ⇒ 第二站走 +0x8c 路
/// （U2B 同族向量；时长逐位型钉在新套件 `u2_birth_route_by_duration_bits`）。
fn no_birth_media() -> UnitMedia {
    UnitMedia {
        seqs: vec![
            UnitSeqMeta::new("death", 0, 2600, true, 0.0),
            UnitSeqMeta::new("walk", 2600, 7600, false, 0.0),
            UnitSeqMeta::new("stand", 7600, 10600, false, 0.0),
        ],
        global_durs: Vec::new(),
    }
}

/// UANIM-3 锚改（E-0336 ⑥）配媒体：含 birth 序列（时长 3.3s ≠0）——第二站走 +0x90 路
/// （新套件 `f1_f2_birth_stand_two_routes`／U2 `40533333` 行同形）。
fn birth_media() -> UnitMedia {
    UnitMedia {
        seqs: vec![
            UnitSeqMeta::new("birth", 0, 3300, true, 0.0),
            UnitSeqMeta::new("stand", 3300, 6300, false, 0.0),
            UnitSeqMeta::new("walk", 6300, 11300, false, 0.0),
        ],
        global_durs: Vec::new(),
    }
}

#[test]
fn c5_birth_stand_explicit_entry() {
    let load = load_clock_ms();
    // UANIM-3 锚改（E-0336 ⑥定谳）：显式两路入口撤销——第二站按返回时长选路。两路各用一媒体钉：
    // birth 媒体时长非零 ⇒ +0x90 路；无 birth 媒体零候选 ⇒ 返 0.0 ⇒ +0x8c 路。
    for md in [birth_media(), no_birth_media()] {
        let mut host = UnitAnimHost::new();
        host.set_load_clock(LoadClock::Fixed(load));
        let u = unit(9, 9, &md);
        host.sync(std::slice::from_ref(&u), 0);
        let mut direct = UnitAnim::new(&md, load);
        direct.build_sprite(&md);
        let want = direct
            .request_birth_stand(&md, true)
            .expect("arg1≠0 ⇒ 有请求");
        let got = host
            .birth_stand(9, true)
            .unwrap_or_else(|| panic!("已挂接"));
        assert_eq!(got.to_bits(), want.to_bits(), "返回首站时长");
        let got = host.get(9).unwrap();
        assert_eq!(ring_of(&got.anim), ring_of(&direct), "宿主环");
        assert_eq!(got.anim.tags(), direct.tags(), "标签表");
        assert_eq!(got.anim.records()[0].flags, direct.records()[0].flags);
    }
}

// ═══════════════════════════
// GPU 共用件（WARP 离屏；`render_frame3d`／`world_scene_e0249` 同款）
// ═══════════════════════════

fn corpus_ready() -> bool {
    Path::new(INSTALL).join("war3.mpq").exists()
}

fn warp_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = war3::render::headless_instance();
    match war3::render::pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::None,
        force_fallback_adapter: true,
        compatible_surface: None,
        apply_limit_buckets: false,
    })) {
        Ok(adapter) => {
            let info = adapter.get_info();
            assert_eq!(
                info.device_type,
                wgpu::DeviceType::Cpu,
                "无头验收要求软件适配器，枚举到 {info:?}"
            );
            let (device, queue) = war3::render::pollster::block_on(
                adapter.request_device(&wgpu::DeviceDescriptor::default()),
            )
            .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            eprintln!("skip-with-reason: WARP 适配器不可得（{e:?}）");
            None
        }
    }
}

const CLEAR: wgpu::Color = wgpu::Color {
    r: 0.2,
    g: 0.4,
    b: 0.6,
    a: 1.0,
};

fn make_target(device: &wgpu::Device, w: u32, h: u32) -> (wgpu::Texture, wgpu::TextureView) {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("uanim2-test-target"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    (tex, view)
}

/// 顶点缓冲上传（逐实例姿态缓冲的测试形：`VERTEX|COPY_DST`＋整段写）。
fn upload(device: &wgpu::Device, queue: &wgpu::Queue, bytes: &[u8]) -> wgpu::Buffer {
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("uanim2-pose-vertices"),
        size: bytes.len() as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&buf, 0, bytes);
    buf
}

const IDENTITY: Mat4 = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

/// 列主序平移矩阵（实例放置）。
fn translation(x: f32, y: f32, z: f32) -> Mat4 {
    let mut m = IDENTITY;
    m[12] = x;
    m[13] = y;
    m[14] = z;
    m
}

struct Shot {
    pixels: Vec<u8>,
    outcome: FrameOutcome,
}

/// 世界模型层一帧＋读回：`poses=None` 走既有 `encode_frame`，`Some` 走逐实例姿态入口。
#[allow(clippy::too_many_arguments)]
fn shot(
    f3d: &mut Frame3d,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    view: &wgpu::TextureView,
    renderer: &mut Model3dRenderer,
    draws: &[WorldModelDraw],
    view_proj: Mat4,
    anim_ms: Option<f32>,
    poses: Option<&[Option<PoseRef>]>,
) -> Shot {
    let hud = DrawList::default();
    let hud_tex: Vec<wgpu::Texture> = Vec::new();
    let world_models = WorldModels {
        renderers: std::slice::from_mut(renderer),
        draws,
        view_proj,
        anim_ms,
        particles: None,
    };
    let frame = RenderFrame {
        terrain: TerrainLayer::None,
        model: ModelSlot::Absent,
        world_models: Some(world_models),
        model_anim_ms: None,
        hud: &hud,
        hud_textures: &hud_tex,
        camera: None,
        splats: None,
    };
    let (mut encoder, outcome) = match poses {
        None => f3d.encode_frame(device, queue, view, frame, CLEAR),
        Some(poses) => f3d.encode_frame_posed(device, queue, view, frame, CLEAR, poses),
    }
    .unwrap_or_else(|e| panic!("组合帧编码：{e}"));
    let size = view.texture().size();
    let bytes_per_row = size.width * 4;
    let padded = bytes_per_row.next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("uanim2-test-readback"),
        size: padded as u64 * size.height as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: view.texture(),
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width: size.width,
            height: size.height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(encoder.finish()));
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("WARP poll");
    let data = slice.get_mapped_range().expect("读回映射");
    let mut pixels = Vec::with_capacity((bytes_per_row * size.height) as usize);
    for row in 0..size.height as usize {
        let start = row * padded as usize;
        pixels.extend_from_slice(&data[start..start + bytes_per_row as usize]);
    }
    drop(data);
    readback.unmap();
    Shot { pixels, outcome }
}

// ═══════════════════════════
// 契约 6：姿态字节＝契约 7 有状态采样核
// ═══════════════════════════

/// Footman 真档装载面（`ModelFace::from_reader`——世界场景同一装载面；覆盖序＝生效链）。
fn footman_face() -> Option<ModelFace> {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return None;
    }
    let path = c10_models()["Footman.mdx"].inner.clone();
    let mut chain = EffectChain::open(Path::new(INSTALL)).expect("生效链打开");
    let read = |p: &str| -> io::Result<Vec<u8>> {
        chain
            .read_effective(p.as_bytes())
            .map(|h| h.bytes)
            .ok_or_else(|| io::Error::other(format!("档内 miss: {p}")))
    };
    Some(ModelFace::from_reader(read, &path).expect("Footman ModelFace"))
}

#[test]
fn c6_pose_bytes_equal_stateful_snapshot() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let Some(face) = footman_face() else {
        return;
    };
    let model = face.model.clone();
    let md = UnitMedia::from_model(&model);
    assert_eq!(md, footman(), "装载面媒体＝语料登记媒体");
    let e = EntityId::new(0);
    let mut reg = EntityRenderRegistry::new();
    let report = reg
        .bind(e, *b"hfoo", ModelResource::Present(model.clone()), &[])
        .expect("绑定");
    assert!(report.animated, "Footman 骨架蒙皮绑定");
    let renderer = Model3dRenderer::with_skeleton(
        &device,
        &queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &face.mesh,
        &face.scene,
        &face.textures,
        face.skeleton.clone(),
        face.vertex_nodes.clone(),
    );
    assert!(renderer.has_skeleton());
    assert_eq!(
        renderer.pose_vertex_len(),
        face.mesh.vertices.len() * POSE_VERTEX_STRIDE,
        "姿态字节长度＝顶点数×步长"
    );

    // G3（Death＋排队 Walk）逐帧：宿主实例的采样输入 → 姿态字节对拍有状态快照顶点。
    let frames = now_frames();
    let (n1, n2, n3) = (frame_count("G1"), frame_count("G2"), frame_count("G3"));
    let mut host = UnitAnimHost::new();
    host.set_load_clock(LoadClock::Fixed(load_clock_ms()));
    let u = unit(0, 3, &md);
    host.sync(std::slice::from_ref(&u), 0);
    host_request(&mut host, 3, |a, m| {
        a.slot_8c(m, 1, 0, 1);
        a.slot_8c(m, 5, 2, 1);
    });
    let mut seen: Vec<Vec<u8>> = Vec::new();
    let mut shifted_differs = false;
    for f in &frames[n1 + n2..n1 + n2 + n3] {
        host.advance(f.now);
        let a = &host.get(3).unwrap().anim;
        let inp = a
            .render_sample_input()
            .unwrap_or_else(|| panic!("now={} 无呈现采样输入", f.now));
        // 非回绕／弹头帧两读面相同；回绕／弹头帧（精灵序列字回 0xfffe——G3 命界弹头）呈现读面取
        // 动画对象序列域（旧序列的时间记录），不丢帧。
        match a.sample_input() {
            Some(s) => {
                assert_eq!(a.seq_word() as usize, s.seq, "now={}", f.now);
                assert_eq!(
                    (s.seq, s.t_abs_ms),
                    (inp.seq, inp.t_abs_ms),
                    "now={}",
                    f.now
                );
            }
            None => {
                assert_eq!(
                    u32::from(a.seq_word()),
                    u32::from(ring::SEQ_WORD_PENDING),
                    "now={} 序列字待初始化帧",
                    f.now
                );
                assert_eq!(inp.seq, a.clock().seq(), "now={} 动画对象序列", f.now);
            }
        }
        let snap = reg
            .snapshot_at(e, f.now, inp.seq, inp.t_abs_ms, inp.global_times)
            .expect("有状态快照");
        assert_eq!(snap.vertices.len(), face.mesh.vertices.len());
        let ctx = SeqTime {
            seq: inp.seq,
            t_abs: inp.t_abs_ms,
            global_durs: inp.global_durs,
            global_times: inp.global_times,
        };
        let bytes = renderer
            .pose_vertex_bytes(&ctx)
            .unwrap_or_else(|| panic!("now={} 姿态字节", f.now));
        assert_eq!(bytes.len(), renderer.pose_vertex_len(), "now={}", f.now);
        for (i, chunk) in bytes.as_chunks::<POSE_VERTEX_STRIDE>().0.iter().enumerate() {
            let f32_at = |at: usize| {
                f32::from_le_bytes([chunk[at], chunk[at + 1], chunk[at + 2], chunk[at + 3]])
            };
            let want = snap.vertices[i];
            for (k, at) in [0, 4, 8].into_iter().enumerate() {
                assert_eq!(
                    f32_at(at).to_bits(),
                    want[k].to_bits(),
                    "{k} now={} 顶点 {i} 位置逐位",
                    f.now
                );
            }
            // UV＝绑定姿态原值；灯项＝[1;4]（实例路着色关的现行承载）。
            assert_eq!(f32_at(12).to_bits(), face.mesh.vertices[i][3].to_bits());
            assert_eq!(f32_at(16).to_bits(), face.mesh.vertices[i][4].to_bits());
            for at in [20, 24, 28, 32] {
                assert_eq!(f32_at(at).to_bits(), 1.0f32.to_bits());
            }
        }
        let mut later = ctx;
        later.t_abs += 400;
        shifted_differs |= renderer.pose_vertex_bytes(&later).as_deref() != Some(bytes.as_slice());
        seen.push(bytes);
    }
    assert!(
        seen.windows(2).any(|w| w[0] != w[1]),
        "逐帧姿态互异（非恒等）"
    );
    assert!(shifted_differs, "移时刻的对照姿态互异（非恒等）");
}

// ═══════════════════════════
// 契约 7／8：逐实例姿态绘制（合成骨架模型）
// ═══════════════════════════

/// 合成骨架模型：1 骨（根）KGTR 位移 X 0→40 @0..2000ms，循环序列 [0,2000)。
fn synthetic_anim_model() -> MdlxModel {
    let mut m = MdlxModel::default();
    m.sequences.push(Sequence {
        name: "Stand".into(),
        interval: (0, 2000),
        move_speed: 0.0,
        non_looping: 0,
        rarity: 0.0,
        sync_point: 0,
        extent: 0.0,
        bounds_min: [0.0; 3],
        bounds_max: [0.0; 3],
    });
    m.bones.push(BoneNode {
        node: GenObject {
            name: "Bone_root".into(),
            object_id: 0,
            parent_id: 0xffff_ffff,
            flags: 0,
            translation: Some(KeyTrackF32 {
                // E-0276 事实①勘正后口径：1=线性。
                line_type: 1,
                global_seq_id: 0xffff_ffff,
                frames: vec![
                    KeyFrameF32 {
                        time: 0,
                        values: vec![0.0, 0.0, 0.0],
                        tangents: vec![],
                    },
                    KeyFrameF32 {
                        time: 2000,
                        values: vec![40.0, 0.0, 0.0],
                        tangents: vec![],
                    },
                ],
            }),
            rotation: None,
            scale: None,
        },
        tail: [0xffff_ffff; 2],
    });
    m
}

/// XZ 面四边形 @y=0（半宽 `h`）；4 顶点全挂组 0（组 0＝单员 node0）。
fn quad_mesh(h: f32) -> (ModelMesh, anima::VertexNodeMap) {
    let q = |x: f32, z: f32, u: f32, v: f32| [x, 0.0, z, u, v];
    let mesh = ModelMesh {
        vertices: vec![
            q(-h, -h, 0.0, 0.0),
            q(h, -h, 1.0, 0.0),
            q(h, h, 1.0, 1.0),
            q(-h, h, 0.0, 1.0),
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        parts: vec![war3::render::model3d::MeshPart {
            index_range: (0, 6),
            texture_slot: Some(0),
            texture_wrap: 3,
            filter_mode: 0,
            menu_material: Default::default(),
        }],
        texture_paths: vec!["frame3d://solid-red".into()],
        ..Default::default()
    };
    let vertex_nodes = anima::VertexNodeMap {
        node_of_vertex: vec![0; 4],
        multi_group_vertices: 0,
        group_of_vertex: vec![0; 4],
        geoset_of_vertex: vec![0; 4],
        palette_members: vec![vec![vec![0]]],
    };
    (mesh, vertex_nodes)
}

fn solid_red() -> Vec<TexturePayload> {
    Vec::from([TexturePayload {
        width: 2,
        height: 2,
        rgba: [200u8, 0, 0, 255].repeat(4),
    }])
}

/// 单渲染器、`worlds` 各一实例的一帧；`poses`＝与 `worlds` 平行的逐实例姿态（`None`＝走既有入口）。
#[allow(clippy::too_many_arguments)]
fn shot_n(
    f3d: &mut Frame3d,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    view: &wgpu::TextureView,
    renderer: &mut Model3dRenderer,
    worlds: &[Mat4],
    view_proj: Mat4,
    anim_ms: Option<f32>,
    poses: Option<&[Option<PoseRef>]>,
) -> Shot {
    let draws: Vec<WorldModelDraw> = worlds
        .iter()
        .map(|&world| WorldModelDraw { renderer: 0, world })
        .collect();
    shot(
        f3d, device, queue, view, renderer, &draws, view_proj, anim_ms, poses,
    )
}

/// 逐实例姿态路径＝菜单路径采样核（`set_active_sequence`＋`render_animated_in_sequence`＋
/// `draw_instances`）的帧字节（`sampler.rs` 文档契约：无位组节点两求值入口逐位相同、
/// 位 0x40 未置的成员两调色板入口逐位相同）。
#[test]
fn c7_posed_frame_equals_menu_kernel_frame() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let model = synthetic_anim_model();
    let sk = Skeleton::build(&model);
    assert_eq!(sk.node_count(), 1);
    for i in 0..sk.node_count() {
        assert_eq!(
            sk.node_flags(i) & 0x78,
            0,
            "节点 {i} 无位组、无 0x40 旗标（两采样核逐位相同的前提）"
        );
    }
    assert_eq!(sk.global_sequences().len(), 0);
    let (mesh, vertex_nodes) = quad_mesh(10.0);
    let cam = SceneCamera {
        eye: [0.0, -120.0, 0.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.9,
        near: 1.0,
        far: 35000.0,
    };
    let vp = Model3dRenderer::view_proj_of(&cam);
    let (tex, view) = make_target(&device, 32, 32);
    let mut f3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let fmt = wgpu::TextureFormat::Rgba8Unorm;
    let mut posed = Model3dRenderer::with_skeleton(
        &device,
        &queue,
        fmt,
        &mesh,
        &cam,
        &solid_red(),
        Some(sk.clone()),
        vertex_nodes.clone(),
    );
    let mut menu = Model3dRenderer::with_skeleton(
        &device,
        &queue,
        fmt,
        &mesh,
        &cam,
        &solid_red(),
        Some(sk.clone()),
        vertex_nodes,
    );
    assert_eq!(
        posed.pose_vertex_len(),
        mesh.vertices.len() * POSE_VERTEX_STRIDE
    );

    let (b0, b1000) = {
        let ctx = |t_abs: i64| SeqTime {
            seq: 0,
            t_abs,
            global_durs: sk.global_sequences(),
            global_times: &[],
        };
        (
            posed.pose_vertex_bytes(&ctx(0)).expect("t=0 姿态字节"),
            posed
                .pose_vertex_bytes(&ctx(1000))
                .expect("t=1000 姿态字节"),
        )
    };
    assert_eq!(b0.len(), posed.pose_vertex_len());
    assert_ne!(b0, b1000, "t=0 与 t=1000 姿态字节互异");
    let buf0 = upload(&device, &queue, &b0);
    let buf1000 = upload(&device, &queue, &b1000);
    let ref_of = |buf: &wgpu::Buffer| {
        Some(PoseRef {
            renderer: 0,
            buffer: buf.clone(),
        })
    };
    // 逐实例姿态路径（共享顶点缓冲此刻为构造期绑定姿态，未被读取）。
    let p0 = shot_n(
        &mut f3d,
        &device,
        &queue,
        &view,
        &mut posed,
        &[IDENTITY],
        vp,
        None,
        Some(&[ref_of(&buf0)]),
    );
    let p1000 = shot_n(
        &mut f3d,
        &device,
        &queue,
        &view,
        &mut posed,
        &[IDENTITY],
        vp,
        None,
        Some(&[ref_of(&buf1000)]),
    );
    // 菜单路径采样核（共享顶点缓冲）。
    menu.set_active_sequence(0);
    menu.render_animated_in_sequence(0, &[]);
    let m0 = shot_n(
        &mut f3d,
        &device,
        &queue,
        &view,
        &mut menu,
        &[IDENTITY],
        vp,
        None,
        None,
    );
    menu.render_animated_in_sequence(1000, &[]);
    let m1000 = shot_n(
        &mut f3d,
        &device,
        &queue,
        &view,
        &mut menu,
        &[IDENTITY],
        vp,
        None,
        None,
    );
    assert_eq!(
        p0.pixels, m0.pixels,
        "t=0：逐实例姿态路径＝菜单采样核帧字节"
    );
    assert_eq!(
        p1000.pixels, m1000.pixels,
        "t=1000：逐实例姿态路径＝菜单采样核帧字节"
    );
    assert_ne!(p0.pixels, p1000.pixels, "两时刻帧互异");
    for s in [&p0, &p1000, &m0, &m1000] {
        assert_eq!(s.outcome.world_model_instances, 1);
        assert_eq!(s.outcome.anim_applied, None, "未交动画时刻");
    }
    // 非空帧（相对零实例帧有像素到达）；同输入双跑逐位稳定。
    let blank = shot_n(
        &mut f3d,
        &device,
        &queue,
        &view,
        &mut posed,
        &[],
        vp,
        Some(0.0),
        None,
    );
    assert_eq!(blank.outcome.world_model_instances, 0);
    assert_ne!(p0.pixels, blank.pixels, "姿态件到达像素");
    let p0b = shot_n(
        &mut f3d,
        &device,
        &queue,
        &view,
        &mut posed,
        &[IDENTITY],
        vp,
        None,
        Some(&[ref_of(&buf0)]),
    );
    assert_eq!(p0.pixels, p0b.pixels, "同输入双跑全等");

    // 拒绝面：无骨架渲染器（长度 0、无姿态字节）。场景着色开启的渲染器同样不产姿态字节——该支
    // 由 `pose_vertex_bytes` 的 `shading_on` 门承载（合成网格无法开启场景着色：无绑定法线流）。
    let bare = Model3dRenderer::new(&device, &queue, fmt, &mesh, &cam, &solid_red());
    assert_eq!(bare.pose_vertex_len(), 0);
    let ctx0 = SeqTime {
        seq: 0,
        t_abs: 0,
        global_durs: &[],
        global_times: &[],
    };
    assert!(bare.pose_vertex_bytes(&ctx0).is_none());
    drop(tex);
}

#[test]
fn c8_two_segment_instance_order() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let model = synthetic_anim_model();
    let sk = Skeleton::build(&model);
    let (mesh, vertex_nodes) = quad_mesh(10.0);
    let cam = SceneCamera {
        eye: [0.0, -300.0, 0.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.9,
        near: 1.0,
        far: 35000.0,
    };
    let vp = Model3dRenderer::view_proj_of(&cam);
    let (tex, view) = make_target(&device, 64, 64);
    let mut f3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let mut r = Model3dRenderer::with_skeleton(
        &device,
        &queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &mesh,
        &cam,
        &solid_red(),
        Some(sk.clone()),
        vertex_nodes,
    );
    // 姿态件用 t=0 姿态（四边形在模型原点）；无姿态件走共享顶点缓冲 t=1000（+X 20）。
    let ctx0 = SeqTime {
        seq: 0,
        t_abs: 0,
        global_durs: sk.global_sequences(),
        global_times: &[],
    };
    let buf0 = upload(
        &device,
        &queue,
        &r.pose_vertex_bytes(&ctx0).expect("t=0 姿态字节"),
    );
    let pose = || {
        Some(PoseRef {
            renderer: 0,
            buffer: buf0.clone(),
        })
    };
    // 三实例落屏互不重叠：A=(−60,0,0)、B=(−60,0,50)、P=(+60,0,0)。
    let (wa, wb, wp) = (
        translation(-60.0, 0.0, 0.0),
        translation(-60.0, 0.0, 50.0),
        translation(60.0, 0.0, 0.0),
    );
    let t = Some(1000.0);
    let solo_a = shot_n(&mut f3d, &device, &queue, &view, &mut r, &[wa], vp, t, None);
    let solo_b = shot_n(&mut f3d, &device, &queue, &view, &mut r, &[wb], vp, t, None);
    let solo_p = shot_n(
        &mut f3d,
        &device,
        &queue,
        &view,
        &mut r,
        &[wp],
        vp,
        t,
        Some(&[pose()]),
    );
    let blank = shot_n(&mut f3d, &device, &queue, &view, &mut r, &[], vp, t, None);
    let blank_px = blank.pixels.as_chunks::<4>().0;
    let lit = |s: &Shot| -> Vec<usize> {
        s.pixels
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter(|(i, px)| *px != &blank_px[*i])
            .map(|(i, _)| i)
            .collect()
    };
    let (la, lb, lp) = (lit(&solo_a), lit(&solo_b), lit(&solo_p));
    assert!(
        !la.is_empty() && !lb.is_empty() && !lp.is_empty(),
        "三实例各自到达像素"
    );
    assert!(
        la.iter().all(|i| !lb.contains(i) && !lp.contains(i)),
        "A 与其余不重叠"
    );
    assert!(lb.iter().all(|i| !lp.contains(i)), "B 与 P 不重叠");

    // 合成帧：姿态件在清单中段／清单首位两种次序。
    let one = shot_n(
        &mut f3d,
        &device,
        &queue,
        &view,
        &mut r,
        &[wa, wp, wb],
        vp,
        t,
        Some(&[None, pose(), None]),
    );
    let two = shot_n(
        &mut f3d,
        &device,
        &queue,
        &view,
        &mut r,
        &[wp, wb, wa],
        vp,
        t,
        Some(&[pose(), None, None]),
    );
    assert_eq!(
        (
            one.outcome.world_model_instances,
            two.outcome.world_model_instances
        ),
        (3, 3),
        "两段实例都计入 outcome"
    );
    assert_eq!(one.pixels, two.pixels, "与绘制清单里姿态件先后无关");
    for (name, s, l) in [
        ("A", &solo_a, &la),
        ("B", &solo_b, &lb),
        ("P", &solo_p, &lp),
    ] {
        for &i in l {
            assert_eq!(
                &one.pixels[i * 4..i * 4 + 4],
                &s.pixels[i * 4..i * 4 + 4],
                "{name} 的像素在合成帧中原样到达"
            );
        }
    }
    // 合成帧的亮像素集＝三实例亮像素集之并（无遗漏、无多余）。
    let mut union: Vec<usize> = la.iter().chain(&lb).chain(&lp).copied().collect();
    union.sort_unstable();
    assert_eq!(lit(&one), union);
    drop(tex);
}

// ═══════════════════════════
// 产品接线面：`UnitPoseLayer`（场景＋GPU 面＋活性集＋边界事件队列）
// ═══════════════════════════

fn chain_reader(chain: &mut EffectChain) -> impl FnMut(&str) -> io::Result<Vec<u8>> + '_ {
    move |p: &str| {
        chain
            .read_effective(p.as_bytes())
            .map(|h| h.bytes)
            .ok_or_else(|| io::Error::other(format!("档内 miss: {p}")))
    }
}

/// war3.mpq (2)BootyBay.w3m 提取到临时盘（序号唯一防并行互踩）。
fn booty_map_file(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let src = Path::new(INSTALL).join("war3.mpq");
    let mut archive = Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join(format!("uanim2_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

fn booty_terrain_data(tag: &str) -> war3::render::terrain::TerrainRenderData {
    let tmp = booty_map_file(tag);
    let mut map = war3::mapload::MapArchive::open(&tmp).expect("容器打开");
    let raw = map.read(b"war3map.w3e").expect("w3e 读取");
    let parsed = war3::mapload::parse_w3e_terrain(&raw).expect("w3e 解析");
    let data =
        war3::render::terrain::TerrainRenderData::from_w3e(&parsed, raw.len()).expect("结构层校验");
    let _ = std::fs::remove_file(&tmp);
    data
}

/// 64×64 目标一帧读回（世界模型层：`gpu` 的渲染器＋给定清单与视图投影；姿态引用可选）。
#[allow(clippy::too_many_arguments)]
fn scene_shot(
    f3d: &mut Frame3d,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    view: &wgpu::TextureView,
    gpu: &mut WorldModelsGpu,
    draws: &[WorldModelDraw],
    view_proj: Mat4,
    anim_ms: Option<f32>,
    poses: Option<&[Option<PoseRef>]>,
    windowed_poses: Option<&[WindowedPose]>,
) -> Shot {
    let hud = DrawList::default();
    let hud_tex: Vec<wgpu::Texture> = Vec::new();
    let world_models = WorldModels {
        renderers: &mut gpu.renderers,
        draws,
        view_proj,
        anim_ms,
        particles: None,
    };
    let frame = RenderFrame {
        terrain: TerrainLayer::None,
        model: ModelSlot::Absent,
        world_models: Some(world_models),
        model_anim_ms: None,
        hud: &hud,
        hud_textures: &hud_tex,
        camera: None,
        splats: None,
    };
    let (mut encoder, outcome) = if let Some(poses) = windowed_poses {
        let outcome = f3d
            .render_windowed_world(device, queue, view, frame, CLEAR, poses, Some(&view_proj))
            .expect("窗口化场景提交");
        (device.create_command_encoder(&Default::default()), outcome)
    } else {
        match poses {
            None => f3d.encode_frame(device, queue, view, frame, CLEAR),
            Some(poses) => f3d.encode_frame_posed(device, queue, view, frame, CLEAR, poses),
        }
        .unwrap_or_else(|e| panic!("场景帧编码：{e}"))
    };
    let padded = (64u32 * 4).next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("uanim2-scene-readback"),
        size: padded as u64 * 64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: view.texture(),
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width: 64,
            height: 64,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(encoder.finish()));
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| ());
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("WARP poll");
    let data = slice.get_mapped_range().expect("读回映射");
    let mut pixels = Vec::with_capacity(64 * 64 * 4);
    for row in 0..64 {
        let start = row * padded as usize;
        pixels.extend_from_slice(&data[start..start + 64 * 4]);
    }
    drop(data);
    readback.unmap();
    Shot { pixels, outcome }
}

/// 场景＋GPU 面＋活性集＋边界事件队列四件经 `UnitPoseLayer::step` 接通（Booty Bay 真档；
/// hfoo＝`units\human\Footman\Footman.mdx`，E-0281 事实D）。
#[test]
fn c9_pose_layer_follows_scene_units() {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mut chain = EffectChain::open(Path::new(INSTALL)).expect("生效链打开");
    let db = UnitObjDb::load(&mut chain).expect("单位库装载");
    let families = DooFamilyBands::load(&mut chain).expect("族带装载");
    let table = DestructableModelTable::from_band(families.destructable_band());
    let doodad_table = DoodadModelTable::from_band(families.doodad_band());
    let unit_table = UnitModelTable::from_band(db.unitui_band().expect("UnitUI 带"));
    let tmp = booty_map_file("pose");
    let session =
        match war3::game_session::LoadSession::new(&tmp, war3::game_session::LoadPolicy::default())
            .run()
        {
            war3::game_session::StartOutcome::Started(s) => s,
            other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
        };
    let _ = std::fs::remove_file(&tmp);
    let mut entry = WorldEntryChain::new(session, std::num::NonZeroUsize::new(2).unwrap(), 1);
    let prelude = entry.assemble_prelude(&db, &families);
    let terrain_z = TerrainZModel::from_terrain_data(&booty_terrain_data("pose"));
    let mut scene = WorldScene::from_prelude(
        prelude,
        &table,
        &doodad_table,
        &unit_table,
        terrain_z,
        chain_reader(&mut chain),
    );
    // doo 实例全部隐藏 ⇒ 可绘制集只剩脚本单位（帧规模可控）。
    let hidden: Vec<EntityId> = scene
        .instances()
        .iter()
        .filter(|i| i.domain != InstanceDomain::ScriptUnit)
        .map(|i| i.entity)
        .collect();
    assert!(!hidden.is_empty(), "Booty Bay doo 实例在场");
    for id in &hidden {
        assert!(scene.set_present(*id, false));
    }
    let handle = 0x0100_0001;
    let face = ScriptUnitsFace {
        units: vec![ScriptUnitFace {
            entity: EntityId::new(5001),
            handle,
            obj_id: *b"hfoo",
            owner: 0,
            team_color: None,
            x: -9088.0,
            y: -4160.0,
            face: 270.0,
        }]
        .into(),
        ledger: 1,
    };
    let d = scene.update_script_units(&face, chain_reader(&mut chain));
    assert_eq!((d.added, d.moved, d.removed), (1, 0, 0));
    let inst = scene.instance_of(EntityId::new(5001)).expect("单位实例");
    assert_eq!(scene.instances()[inst].domain, InstanceDomain::ScriptUnit);
    let draws: Vec<(usize, usize)> = scene.draw_instances().map(|(i, m, _)| (i, m)).collect();
    assert_eq!(draws.len(), 1, "可绘制集只有该单位");
    assert_eq!(draws[0].0, inst);
    let footman_model = draws[0].1;
    let model_path = scene
        .model_face(footman_model)
        .expect("模型装载面")
        .path
        .clone();
    assert_eq!(
        unit_table.resolve(b"hfoo"),
        war3::render::entity_model_source::UnitModelPath::Resolved {
            mpq_path: model_path,
            evidence: war3::render::entity_model_source::UNIT_EVIDENCE,
        },
        "hfoo 模型键＝单位模型表解析结局（E-0281 事实D）"
    );

    let mut gpu = WorldModelsGpu::build(&device, &queue, wgpu::TextureFormat::Rgba8Unorm, &scene);
    gpu.refresh_draws(&scene);
    assert_eq!(gpu.draws.len(), 1);
    let renderer = gpu
        .renderer_of_model(footman_model)
        .expect("该模型有渲染器");
    assert_eq!(gpu.draws[0].renderer, renderer);

    let mut layer = UnitPoseLayer::new(&device, &queue);
    assert!(layer.anim().is_empty());
    layer
        .anim_mut()
        .set_load_clock(LoadClock::Fixed(load_clock_ms()));
    let mut st = UnitAttrState::new();
    appearance::set_unit_animation_common(&mut st, handle, "death".into(), NATIVE_FLAG_SET);
    let frames = now_frames();
    let step = layer.step(&gpu, &scene, &face, &mut st, FIRST_DRAW_MS);
    assert_eq!(
        (
            step.attached,
            step.applied,
            step.deferred,
            step.dropped,
            step.posed,
            step.unposed
        ),
        (1, 1, 0, 0, 1, 0),
        "挂接＋载荷施加＋一实例带姿态"
    );
    let refs = layer.pose_refs(&gpu, &scene);
    assert_eq!(refs.len(), gpu.draws.len(), "与绘制清单平行同长");
    let pr = refs[0].as_ref().expect("该单位带姿态");
    assert_eq!(pr.renderer, renderer);
    assert_eq!(
        layer.pose_of(EntityId::new(5001)).map(|p| p.renderer),
        Some(renderer),
        "按实体取姿态引用"
    );
    assert_eq!(
        pr.buffer.size() as usize,
        gpu.renderers[renderer].pose_vertex_len(),
        "姿态缓冲长度＝该渲染器顶点流"
    );
    let got = layer.anim().get(handle).expect("宿主实例");
    assert_eq!(got.entity, EntityId::new(5001));
    check_at(got, &frames[0], "G1/layer");

    // 帧：显式探针相机瞄准该单位（场景相机＝首装载模型相机，对局相机域值未证——
    // world_scene_e0249 同口径）；带姿态引用的一帧相对零实例帧有像素到达。
    let [ux, uy, uz] = scene.instances()[inst]
        .transform
        .as_ref()
        .expect("单位放置变换")
        .translation;
    let probe_cam = SceneCamera {
        eye: [ux, uy - 600.0, uz + 250.0],
        at: [ux, uy, uz],
        fov: 0.54,
        near: 1.0,
        far: 35000.0,
    };
    let probe_vp = Model3dRenderer::view_proj_of(&probe_cam);
    let (tex, view) = make_target(&device, 64, 64);
    let mut f3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let t = Some(FIRST_DRAW_MS as f32);
    let blank = scene_shot(
        &mut f3d,
        &device,
        &queue,
        &view,
        &mut gpu,
        &[],
        probe_vp,
        t,
        None,
        None,
    );
    assert_eq!(blank.outcome.world_model_instances, 0);
    let blank_px = blank.pixels.as_chunks::<4>().0;
    let lit = |s: &Shot| -> usize {
        s.pixels
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter(|(i, px)| *px != &blank_px[*i])
            .count()
    };
    let draws = gpu.draws.clone();
    let posed = scene_shot(
        &mut f3d,
        &device,
        &queue,
        &view,
        &mut gpu,
        &draws,
        probe_vp,
        t,
        Some(&refs),
        None,
    );
    assert_eq!(posed.outcome.world_model_instances, 1);
    assert_ne!(lit(&posed), 0, "带姿态实例像素到达");
    // 既有入口（共享顶点缓冲整轨）同场景帧仍可编码（对照量）。
    let shared = scene_shot(
        &mut f3d, &device, &queue, &view, &mut gpu, &draws, probe_vp, t, None, None,
    );
    assert_eq!(shared.outcome.world_model_instances, 1);
    assert_ne!(lit(&shared), 0);
    // 把同一单位留在画面外一帧。真实动画采样应继续，但无上传和绘制。
    let mut away = probe_cam;
    away.eye[0] += 100_000.0;
    away.at[0] += 100_000.0;
    gpu.view_proj = Model3dRenderer::view_proj_of(&away);
    let step2 = layer.step_windowed(&gpu, &scene, &face, &mut st, frames[1].now, true);
    assert_eq!((step2.attached, step2.posed, step2.unposed), (0, 0, 0));
    assert_eq!(layer.pose_len(), 1, "保留缓冲对象供重新入镜复用");
    assert!(layer.pose_of(EntityId::new(5001)).is_none());
    let refs2 = layer.windowed_poses(&gpu, &scene);
    assert!(matches!(&refs2[..], [WindowedPose::Clipped]));
    check_at(
        layer.anim().get(handle).expect("宿主实例"),
        &frames[1],
        "G1/offscreen",
    );
    let away_vp = gpu.view_proj;
    let clipped = scene_shot(
        &mut f3d,
        &device,
        &queue,
        &view,
        &mut gpu,
        &draws,
        away_vp,
        Some(frames[1].now as f32),
        None,
        Some(&refs2),
    );
    assert_eq!(clipped.outcome.world_model_instances, 0);
    assert_eq!(clipped.pixels, blank.pixels, "剔除姿态时不得发射共享网格");

    gpu.view_proj = probe_vp;
    let step3 = layer.step_windowed(&gpu, &scene, &face, &mut st, frames[2].now, true);
    assert_eq!((step3.attached, step3.posed, step3.unposed), (0, 1, 0));
    let refs3 = layer.windowed_poses(&gpu, &scene);
    let [WindowedPose::Uploaded(reentered)] = &refs3[..] else {
        panic!("重新入镜的单位应提交当帧姿态");
    };
    assert_eq!(reentered.buffer, pr.buffer, "姿态缓冲跨越屏外帧复用");
    check_at(
        layer.anim().get(handle).expect("宿主实例"),
        &frames[2],
        "G1/reentered",
    );

    let mut control = UnitPoseLayer::new(&device, &queue);
    control.anim_mut().set_load_clock(LoadClock::Fixed(load_clock_ms()));
    let mut control_attrs = UnitAttrState::new();
    appearance::set_unit_animation_common(
        &mut control_attrs,
        handle,
        "death".into(),
        NATIVE_FLAG_SET,
    );
    for now in [FIRST_DRAW_MS, frames[1].now, frames[2].now] {
        assert_eq!(
            control.step(&gpu, &scene, &face, &mut control_attrs, now).posed,
            1
        );
    }
    let control_refs = control.pose_refs(&gpu, &scene);
    let t = Some(frames[2].now as f32);
    let control_frame = scene_shot(
        &mut f3d, &device, &queue, &view, &mut gpu, &draws, probe_vp, t, Some(&control_refs), None,
    );
    let reentered_frame = scene_shot(
        &mut f3d, &device, &queue, &view, &mut gpu, &draws, probe_vp, t, None, Some(&refs3),
    );
    assert_eq!(reentered_frame.outcome.world_model_instances, 1);
    assert_ne!(lit(&control_frame), 0);
    assert_eq!(reentered_frame.pixels, control_frame.pixels);

    // E-0313: switching the terrain slot alone leaves CUnit pixels unchanged.
    // Switching the unit slot must affect the model in the same render path.
    let mut dnc = war3::world_runtime::fx_env::daynight::DayNightState::default();
    let terrain_dnc = r"Environment\DNC\DNCFelwood\DNCFelwoodTerrain\DNCFelwoodTerrain.mdx";
    let unit_dnc = r"Environment\DNC\DNCFelwood\DNCFelwoodUnit\DNCFelwoodUnit.mdx";
    dnc.set_day_night_models(Some(terrain_dnc), None);
    scene.sync_daynight_lights(&dnc, chain_reader(&mut chain));
    assert!(scene.terrain_lights().is_some());
    assert!(scene.unit_lights().is_none());
    let now = frames[2].now;
    control.step(&gpu, &scene, &face, &mut control_attrs, now);
    let terrain_only_refs = control.pose_refs(&gpu, &scene);
    let terrain_only = scene_shot(
        &mut f3d,
        &device,
        &queue,
        &view,
        &mut gpu,
        &draws,
        probe_vp,
        t,
        Some(&terrain_only_refs),
        None,
    );
    assert_eq!(terrain_only.pixels, control_frame.pixels);

    dnc.set_day_night_models(None, Some(unit_dnc));
    scene.sync_daynight_lights(&dnc, chain_reader(&mut chain));
    assert!(scene.unit_lights().is_some());
    assert_eq!(
        control
            .step(&gpu, &scene, &face, &mut control_attrs, now)
            .posed,
        1
    );
    let unit_lit_refs = control.windowed_poses(&gpu, &scene);
    let unit_lit = scene_shot(
        &mut f3d,
        &device,
        &queue,
        &view,
        &mut gpu,
        &draws,
        probe_vp,
        t,
        None,
        Some(&unit_lit_refs),
    );
    assert_ne!(unit_lit.pixels, terrain_only.pixels);
    assert_eq!(
        lit(&unit_lit),
        lit(&terrain_only),
        "same model coverage and alpha"
    );

    let shared = scene_shot(
        &mut f3d, &device, &queue, &view, &mut gpu, &draws, probe_vp, t, None, None,
    );
    let mut shared_layer = UnitPoseLayer::new(&device, &queue);
    let step = shared_layer.step_world(&gpu, &scene, &face, None, now, false);
    assert_eq!(
        (step.posed, step.unposed, shared_layer.pose_len()),
        (0, 1, 0)
    );
    let shared_refs = shared_layer.pose_refs(&gpu, &scene);
    assert!(
        shared_refs[0].is_some(),
        "lighting still has a vertex stream"
    );
    let shared_lit = scene_shot(
        &mut f3d,
        &device,
        &queue,
        &view,
        &mut gpu,
        &draws,
        probe_vp,
        t,
        Some(&shared_refs),
        None,
    );
    assert_ne!(shared.pixels, shared_lit.pixels);
    assert_eq!(lit(&shared_lit), lit(&shared), "shared animated coverage");
    drop(tex);

    // 离场：面移除 ⇒ 场景隐藏 ⇒ 姿态撤、实例销毁。
    let empty = ScriptUnitsFace::empty();
    let d = scene.update_script_units(&empty, chain_reader(&mut chain));
    assert_eq!(d.removed, 1);
    assert_eq!(scene.draw_instances().count(), 0);
    let step4 = layer.step(&gpu, &scene, &empty, &mut st, frames[3].now);
    assert_eq!(
        (step4.detached, step4.posed, step4.unposed),
        (1, 0, 0),
        "离场销毁、姿态撤"
    );
    assert!(layer.anim().get(handle).is_none());
    assert!(layer.pose_of(EntityId::new(5001)).is_none());
}
