//! E-0302 第 59 轮修订契约 7／9／10＋第 62 轮增补契约 9（看板四臂／旗标位 0x40 修正／参考向量）消费验收
//! （菜单 M2 写码窗·刀③，2026-11-28；纯消费零 REA job）。
//!
//! 证据契约＝`docs/evidence/e0302.md`「落码契约（第 59 轮修订）」7／9／10 与「落码契约（第 62 轮增补）」9；事实⑭–⑱、㉗㉘。
//! 预期值全部由本套件**直接解析在档摘要**（引擎真实字节执行读数；不手抄）：
//! - `evidence/summaries/e0302-billboard-emu.txt` J 节六条（`FUN_6f77fb40` 单步：旗标 0x08 无键／0x08／0x10／0x20／
//!   0x38／0x40）与 K 节语料普查行（菜单两模型的看板／0x40 节点及其所绑几何集）；
//! - `evidence/summaries/e0302-billboard-fixed.txt`（本窗新探针 `evidence/parsers/probe_e0302_billboard_fixed.py`）：
//!   B 节 0x40 消费体单步 4 条、C 节逐节点求值 7 条（起始矩阵非单位旋转）、D 节行走器全程·单节点骨 32 条
//!   （旗标 8 值 × 根矩阵 {单位, 固定随机} × 键 {全键, 无键}）、E 节行走器全程·父子两层 8 条；
//! - `evidence/summaries/e0302-billboard-chain.txt` C 节样例 3 条（eye／target ⇒ c）＋D 节 (0,0,−1)。
//!
//! 数值约定：引擎 12 浮点行主序 3×4（行向量约定：三个基向量行＋平移行）与产品 `Row34`／`PaletteEntry`
//! （列主序：三个基向量列＋平移）是**同一数列**——引擎行 i＝产品列 i（`Xform` 的第 i 基向量）。
//!
//! 合成例与 WARP 接线＝契约文字的直接推论（非引擎读数）。语料缺席=skip-with-reason 早退；语料在场时开档／
//! 提取／解析失败硬红。

use std::path::Path;

use war3::model::{
    BoneNode, GenObject, Geoset, KeyFrameF32, KeyTrackF32, Material, MaterialLayer, MdlxModel,
    Sequence,
};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::anima::{
    build_bone_palette_band, lock_z_fix, node_step, reference_vector, resolve_vertex_nodes,
    row34_to_xform, xform_to_row34, Facing, Row34, SeqTime, Skeleton, VertexNodeMap, Xform,
};
use war3::render::model3d::{Model3dRenderer, ModelMesh, SceneCamera, TexturePayload};
use war3::render::wgpu;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const SUMMARY_EMU: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0302-billboard-emu.txt"
);
const SUMMARY_FIXED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0302-billboard-fixed.txt"
);
const SUMMARY_CHAIN: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0302-billboard-chain.txt"
);
const GSEQ_NONE: u32 = 0xffff_ffff;
const NONE: u32 = 0xffff_ffff;

// ─────────────────────────
// 摘要解析小工具
// ─────────────────────────

fn summary(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("在档摘要读入失败 {path}: {e}"))
}

/// 摘要某节（`head_pref` 起、至下一节标题或「-- 断言」止）。
fn section<'a>(text: &'a str, head_pref: &str) -> Vec<&'a str> {
    let mut lines = text.lines().map(str::trim);
    let head = lines
        .by_ref()
        .find(|l| l.starts_with(head_pref))
        .unwrap_or_else(|| panic!("摘要缺节 {head_pref}"));
    let mark = head.split('.').next().unwrap_or("");
    let mut out = vec![head];
    for l in lines {
        let _ = mark;
        if l.starts_with("-- ") {
            break;
        }
        if l.len() > 3
            && l.as_bytes()[1] == b'.'
            && l.as_bytes()[0].is_ascii_uppercase()
            && l.as_bytes()[2] == b' '
        {
            break;
        }
        out.push(l);
    }
    out
}

/// 行内全部 `[…]` 列表（按出现序）：`0x…` 项按 float32 位型还原，十进制项按字面（全角负号归一）。
fn lists(line: &str) -> Vec<Vec<f32>> {
    let b = line.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < b.len() {
        if b[i] == b'[' {
            let Some(j) = b[i..].iter().position(|&c| c == b']') else {
                break;
            };
            let inner = &line[i + 1..i + j];
            out.push(
                inner
                    .split(|c: char| c == ',' || c.is_whitespace())
                    .filter(|t| !t.is_empty())
                    .map(|t| {
                        if let Some(h) = t.strip_prefix("0x") {
                            f32::from_bits(u32::from_str_radix(h, 16).expect("float32 位型"))
                        } else {
                            t.replace('−', "-").parse::<f32>().expect("浮点")
                        }
                    })
                    .collect(),
            );
            i += j + 1;
        } else {
            i += 1;
        }
    }
    out
}

/// `key` 之后首个 `(…)` 的浮点三元组（全角负号归一）。
fn triple_after(line: &str, key: &str) -> [f32; 3] {
    let inner = line
        .split(key)
        .nth(1)
        .unwrap_or_else(|| panic!("摘要行缺 {key}: {line}"))
        .split('(')
        .nth(1)
        .unwrap_or_else(|| panic!("摘要行缺括号组: {line}"))
        .split(')')
        .next()
        .unwrap();
    let v: Vec<f32> = inner
        .split(',')
        .map(|t| t.trim().replace('−', "-").parse().expect("浮点"))
        .collect();
    [v[0], v[1], v[2]]
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-5 * (1.0 + a.abs().max(b.abs()))
}

fn closev(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| close(*x, *y))
}

// ─────────────────────────
// 合成模型小工具
// ─────────────────────────

fn track(values: &[f32]) -> Option<KeyTrackF32> {
    Some(KeyTrackF32 {
        line_type: 1,
        global_seq_id: GSEQ_NONE,
        frames: vec![KeyFrameF32 {
            time: 0,
            values: values.to_vec(),
            tangents: Vec::new(),
        }],
    })
}

fn gen(
    name: &str,
    id: u32,
    parent: u32,
    flags: u32,
    t: Option<[f32; 3]>,
    q: Option<[f32; 4]>,
    s: Option<[f32; 3]>,
) -> GenObject {
    GenObject {
        name: name.into(),
        object_id: id,
        parent_id: parent,
        flags,
        translation: t.map(|v| track(&v).unwrap()),
        rotation: q.map(|v| track(&v).unwrap()),
        scale: s.map(|v| track(&v).unwrap()),
    }
}

fn seq(interval: (u32, u32)) -> Sequence {
    Sequence {
        name: "Stand".into(),
        interval,
        move_speed: 0.0,
        non_looping: 0,
        rarity: 0.0,
        sync_point: 0,
        extent: 0.0,
        bounds_min: [0.0; 3],
        bounds_max: [0.0; 3],
    }
}

fn xform_of_row34(r: &[f32]) -> Xform {
    row34_to_xform(&r.try_into().expect("12 浮点"))
}

// ═════════════════════════
// J 节六条：FUN_6f77fb40 单步（产品 `node_step`）
// ═════════════════════════

/// J 节六条（0x08 无键／0x08／0x10／0x20／0x38／0x40 全键）——起始矩阵 A＝单位旋转＋平移行 (10,20,30)、
/// 参考向量 c=(0.3,0.5,0.81)、枢轴 本=(100,50,−25) 父=(30,10,5)、位移键 (5,−3,2)／绕 z 90°／缩放 (2,3,0.5)
/// （输入取自 J 节标题行，由摘要解析）。0x09／0x06／0x07 三行是「不继承」臂（契约 12 不进菜单契约）不对拍。
#[test]
fn j_section_six_vectors() {
    let text = summary(SUMMARY_EMU);
    let j = section(&text, "J. 验收向量");
    let head = j[0];
    let mut a = [0.0f32; 12];
    a[0] = 1.0;
    a[4] = 1.0;
    a[8] = 1.0;
    a[9..12].copy_from_slice(&triple_after(head, "平移行 "));
    let c = triple_after(head, "参考向量 c=");
    let pn = triple_after(head, "枢轴 本=");
    let pp = triple_after(head, "父=");
    let t = triple_after(head, "位移键 ");
    let s = triple_after(head, "缩放 ");
    // 「绕 z 90°」＝四元数 (x,y,z,w)=(0,0,sin45°,cos45°)。
    let axis = head
        .split("绕 ")
        .nth(1)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap();
    let deg: f32 = head
        .split("绕 ")
        .nth(1)
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect::<String>()
        .parse()
        .unwrap();
    let (sn, cs) = (deg.to_radians() * 0.5).sin_cos();
    let q = match axis {
        "x" => [sn, 0.0, 0.0, cs],
        "y" => [0.0, sn, 0.0, cs],
        "z" => [0.0, 0.0, sn, cs],
        _ => panic!("绕轴 {axis}"),
    };
    let mut ran = 0usize;
    for line in &j[1..] {
        let Some(rest) = line.strip_prefix("[✓] 旗标 ") else {
            continue;
        };
        let flags =
            u32::from_str_radix(rest.split('·').next().unwrap().trim_start_matches("0x"), 16)
                .unwrap();
        if !matches!(flags, 0x08 | 0x10 | 0x20 | 0x38 | 0x40) {
            continue;
        }
        let no_keys = rest.contains("无键");
        if no_keys && flags != 0x08 {
            continue;
        }
        // 行首 `[✓]` 不是列表：只取「⇒」之后的位型列表。
        let want = &lists(line.rsplit(" ⇒ ").next().unwrap()).remove(0);
        let t_local = [
            if no_keys { 0.0 } else { t[0] } + pn[0] - pp[0],
            if no_keys { 0.0 } else { t[1] } + pn[1] - pp[1],
            if no_keys { 0.0 } else { t[2] } + pn[2] - pp[2],
        ];
        let got = node_step(
            &a,
            t_local,
            (!no_keys).then_some(q),
            (!no_keys).then_some(s),
            flags,
            &c,
        );
        assert!(
            closev(&got, want),
            "旗标 0x{flags:02x}{}：{:?} vs 引擎 {:?}",
            if no_keys { "·无键" } else { "" },
            got,
            want
        );
        ran += 1;
    }
    assert_eq!(ran, 6, "J 节六条");
}

// ═════════════════════════
// 参考向量：chain C 节三条样例＋D 节 (0,0,−1)
// ═════════════════════════

/// 契约 9／第 62 轮增补 9：`c＝normalize(target−eye)`（`|v|²≥2⁻²²`）；无 CAMS 的界面态 `c＝(0,0,−1)`。
/// chain C 节样例的 eye／target 按 4 位有效数字打印——输入带舍入，不能按 1e-5 复算；这里按**区间**核对：
/// 每个输入取其打印舍入半步长（4 位有效数字的末位一半），传播到 `v=target−eye` 与 `|v|` 的区间，
/// 断言引擎读数 `c` 的每个分量落在 `v_i/|v|` 的区间内。公式的逐值对拍在固定向量 D／E 节（9 位有效数字的 EYE／TGT／C_REF）。
#[test]
fn chain_c_reference_vectors_and_d_default() {
    // 4 位有效数字打印值的舍入半步长（`%.4g`：末位＝10^(floor(log10|x|)−3)）。
    let half_step = |tok: &str| -> f32 {
        let x: f32 = tok.replace('−', "-").parse().unwrap();
        let exp = x.abs().log10().floor() as i32;
        0.5 * 10f32.powi(exp - 3)
    };
    let text = summary(SUMMARY_CHAIN);
    let mut ran = 0usize;
    for line in text.lines() {
        let Some(rest) = line.trim().strip_prefix("样例 eye=") else {
            continue;
        };
        let raw: Vec<Vec<&str>> = rest
            .split(|c: char| c == '[' || c == ']')
            .skip(1)
            .step_by(2)
            .take(2)
            .map(|inner| inner.split(',').map(str::trim).collect())
            .collect();
        assert_eq!(raw.len(), 2, "{rest}");
        let l = lists(rest);
        assert_eq!(l.len(), 3, "{rest}");
        let (eye, target, engine) = (&l[0], &l[1], &l[2]);
        // 区间：v_i ∈ [t_i − e_i]，半宽＝两边半步长之和；|v| ∈ [√Σ lo², √Σ hi²]。
        let mut v = [0.0f32; 3];
        let mut half = [0.0f32; 3];
        for i in 0..3 {
            v[i] = target[i] - eye[i];
            half[i] = half_step(raw[0][i]) + half_step(raw[1][i]);
        }
        let (mut lo2, mut hi2) = (0.0f32, 0.0f32);
        for i in 0..3 {
            let (a, b) = ((v[i] - half[i]).abs(), (v[i] + half[i]).abs());
            lo2 += a * a;
            hi2 += b * b;
        }
        let (n_lo, n_hi) = (lo2.sqrt(), hi2.sqrt());
        for i in 0..3 {
            let (a, b) = ((v[i] - half[i]) / n_hi, (v[i] + half[i]) / n_lo);
            let (a, b) = (a.min(b), a.max(b));
            assert!(
                engine[i] >= a - 1e-6 && engine[i] <= b + 1e-6,
                "eye={eye:?} target={target:?}：c[{}]={} 不在舍入区间 [{a}, {b}]",
                i,
                engine[i]
            );
        }
        ran += 1;
    }
    assert_eq!(ran, 3, "chain C 节样例三条");
    // 公式逐值对拍：固定向量摘要的 C_REF（EYE／TGT 与 c 皆 9 位有效数字）。
    let fixed = summary(SUMMARY_FIXED);
    let z = fixed_inputs(&fixed);
    let (eye, target, want) = (input(&z, "EYE"), input(&z, "TGT"), input(&z, "C_REF"));
    let c = reference_vector([eye[0], eye[1], eye[2]], [target[0], target[1], target[2]]);
    for i in 0..3 {
        assert!(
            (c[i] - want[i]).abs() <= 1e-6,
            "C_REF[{i}]：{c:?} vs {want:?}"
        );
    }
    let f = Facing::camera([eye[0], eye[1], eye[2]], [target[0], target[1], target[2]]);
    assert_eq!(f.reference(), c);
    assert_eq!(f.root, war3::render::anima::IDENTITY, "菜单路径根矩阵恒等");
    // D 节：0 路（无 CAMS）看板体实读 c=(0,0,−1)。
    let d = text
        .lines()
        .find(|l| l.contains("[PASS] 0 路"))
        .unwrap_or_else(|| panic!("chain 摘要缺 D 节 PASS 行"));
    let inner = d
        .split("看板体实读 c=")
        .nth(1)
        .unwrap()
        .split('(')
        .nth(1)
        .unwrap()
        .split(')')
        .next()
        .unwrap();
    let want: Vec<f32> = inner
        .split(',')
        .map(|x| x.trim().replace('−', "-").parse().unwrap())
        .collect();
    assert_eq!(
        Facing::no_camera().reference().to_vec(),
        want,
        "0 路缺省参考向量"
    );
}

// ═════════════════════════
// 固定向量 B 节：FUN_6f77e210（旗标位 0x40 的消费体）单步
// ═════════════════════════

/// B 节四条：`lock_z_fix`（三列 ← 根轴 i × |当前列 i|；平移 `x−=c.x×10`、`y−=c.y×10`、`z＝根平移行 z−c.z×10`）。
#[test]
fn fixed_b_lockz_vectors() {
    let text = summary(SUMMARY_FIXED);
    let b = section(&text, "B. FUN_6f77e210");
    let mut ran = 0usize;
    for line in &b[1..] {
        if !line.starts_with('B') || !line.contains(" ⇒ ") {
            continue;
        }
        let l = lists(line);
        assert_eq!(l.len(), 4, "{line}");
        let (m, bak, c, want) = (&l[0], &l[1], &l[2], &l[3]);
        let mut e: [f32; 12] = m.clone().try_into().unwrap();
        let axes = [
            [bak[0], bak[1], bak[2]],
            [bak[3], bak[4], bak[5]],
            [bak[6], bak[7], bak[8]],
        ];
        lock_z_fix(
            &mut e,
            [c[0], c[1], c[2]],
            &axes,
            [bak[12], bak[13], bak[14]],
        );
        assert!(
            closev(&e, want),
            "{}：{:?} vs 引擎 {:?}",
            &line[..2].to_string(),
            e,
            want
        );
        ran += 1;
    }
    assert_eq!(ran, 4, "B 节四条");
}

// ═════════════════════════
// 固定向量 C 节：FUN_6f77fb40 单步（起始矩阵非单位旋转）
// ═════════════════════════

/// Z 节固定输入表（`NAME=[…]`）。
fn fixed_inputs(text: &str) -> Vec<(String, Vec<f32>)> {
    section(text, "Z. 固定输入")
        .into_iter()
        .skip(1)
        .filter_map(|l| {
            let (name, _) = l.split_once('=')?;
            Some((name.trim().to_string(), lists(l).remove(0)))
        })
        .collect()
}

fn input<'a>(z: &'a [(String, Vec<f32>)], name: &str) -> &'a [f32] {
    &z.iter()
        .find(|(n, _)| n.starts_with(name))
        .unwrap_or_else(|| panic!("Z 节缺 {name}"))
        .1
}

/// C 节七条（旗标 0x00／0x08／0x10／0x20／0x38／0x40／0x48；起始矩阵 A＝ROOT_R、键 T1／Q1／S1、枢轴 本=P0 父=PP、
/// c＝C_REF）：看板臂的 D 取自进入臂时的栈顶（0x08／0x10／0x20 在旋转体之后、0x38 在之前）；0x40 无看板、与 0x00 同值。
#[test]
fn fixed_c_node_step_vectors() {
    let text = summary(SUMMARY_FIXED);
    let z = fixed_inputs(&text);
    let c = section(&text, "C. FUN_6f77fb40");
    let pp = lists(c.iter().find(|l| l.starts_with("PP=")).unwrap()).remove(0);
    let a = input(&z, "ROOT_R");
    let c_ref = input(&z, "C_REF");
    let (t, q, s) = (input(&z, "T1"), input(&z, "Q1"), input(&z, "S1"));
    let p0 = input(&z, "P0");
    let t_local = [
        t[0] + p0[0] - pp[0],
        t[1] + p0[1] - pp[1],
        t[2] + p0[2] - pp[2],
    ];
    let mut ran = 0usize;
    let mut plain: Option<Row34> = None;
    for line in &c[1..] {
        let Some(rest) = line.strip_prefix("C fb=") else {
            continue;
        };
        let flags =
            u32::from_str_radix(rest.split(' ').next().unwrap().trim_start_matches("0x"), 16)
                .unwrap();
        let want = lists(line).remove(0);
        let got = node_step(
            &a.try_into().unwrap(),
            t_local,
            Some([q[0], q[1], q[2], q[3]]),
            Some([s[0], s[1], s[2]]),
            flags,
            &[c_ref[0], c_ref[1], c_ref[2]],
        );
        assert!(
            closev(&got, &want),
            "C fb=0x{flags:02x}：{got:?} vs 引擎 {want:?}"
        );
        if flags == 0x00 {
            plain = Some(got);
        }
        if flags == 0x40 {
            assert_eq!(
                plain.as_ref().map(|p| closev(p, &got)),
                Some(true),
                "0x40 无看板＝0x00"
            );
        }
        ran += 1;
    }
    assert_eq!(ran, 7, "C 节七条");
}

// ═════════════════════════
// 固定向量 D 节：行走器全程·单节点骨（产品：evaluate_facing ＋ bone_palette_band）
// ═════════════════════════

type Inputs = Vec<(String, Vec<f32>)>;

fn xyz(v: &[f32]) -> [f32; 3] {
    [v[0], v[1], v[2]]
}

fn facing_for(z: &Inputs, root: &str) -> Facing {
    let f = Facing::camera(xyz(input(z, "EYE")), xyz(input(z, "TGT")));
    f.with_root(&xform_of_row34(input(z, &format!("ROOT_{root}"))))
}

fn single_bone_model(z: &Inputs, flags: u32, keys: bool) -> MdlxModel {
    let k = |name: &str| keys.then(|| xyz(input(z, name)));
    let mut m = MdlxModel::default();
    m.sequences = vec![seq((0, 1000))];
    m.pivots = vec![xyz(input(z, "P0"))];
    let q = keys.then(|| {
        let v = input(z, "Q1");
        [v[0], v[1], v[2], v[3]]
    });
    m.bones.push(BoneNode {
        node: gen("Bone0", 0, NONE, 0x100 | flags, k("T1"), q, k("S1")),
        tail: [NONE; 2],
    });
    m
}

/// D 节 32 条（旗标 8 值 × 根矩阵 {单位, 固定随机} × 键 {全键, 无键}）：骨调色板条目＝
/// `[位 0x40 ⇒ 修正]·T(−P0)·缩放体(看板臂(旋转体(平移体(根矩阵))))`。
#[test]
fn fixed_d_walker_palette_vectors() {
    let text = summary(SUMMARY_FIXED);
    let z = fixed_inputs(&text);
    let d = section(&text, "D. 行走器");
    let empty: Vec<u32> = Vec::new();
    let ctx = SeqTime {
        seq: 0,
        t_abs: 0,
        global_durs: &empty,
        global_times: &empty,
    };
    let mut ran = 0usize;
    let mut bb_changed = 0usize;
    for line in &d[1..] {
        let Some(rest) = line.strip_prefix("D fb=") else {
            continue;
        };
        let mut it = rest.split_whitespace();
        let flags = u32::from_str_radix(it.next().unwrap().trim_start_matches("0x"), 16).unwrap();
        let root = it.next().unwrap().trim_start_matches("root=");
        let keys = it.next().unwrap() == "keys=full";
        let want = lists(line).remove(0);
        let sk = Skeleton::build(&single_bone_model(&z, flags, keys));
        let facing = facing_for(&z, root);
        let world = sk.evaluate_facing(&ctx, &facing);
        let pal = sk.bone_palette_band(&[vec![0]], &world, &facing);
        assert!(
            closev(&pal[0], &want),
            "D fb=0x{flags:02x} root={root} keys={keys}：{:?} vs 引擎 {want:?}",
            pal[0]
        );
        // 非空转：位组看板节点的条目随参考向量变（缺省 (0,0,−1) ≠ 相机对）。
        if flags & 0x38 != 0 {
            let other_facing = Facing::no_camera().with_root(&facing.root);
            let other_world = sk.evaluate_facing(&ctx, &other_facing);
            let other = sk.bone_palette_band(&[vec![0]], &other_world, &other_facing);
            bb_changed += usize::from(!closev(&other[0], &pal[0]));
        } else {
            // 无位组节点（根矩阵恒等）：带／不带参考向量的两条求值路逐位相同。
            if root == "I" {
                assert_eq!(world, sk.evaluate_in_sequence(&ctx));
            }
            if flags & 0x40 == 0 {
                // 位 0x40 亦未置：调色板带与不带看板的形逐位相同。
                assert_eq!(
                    pal,
                    build_bone_palette_band(&[vec![0]], &world, sk.pivots())
                );
            }
        }
        ran += 1;
    }
    assert_eq!(ran, 32, "D 节 32 条");
    assert_eq!(
        bb_changed, 24,
        "24 条位组看板例（6 个旗标 × 2 根矩阵 × 2 键组）的条目随参考向量变"
    );
}

// ═════════════════════════
// 固定向量 E 节：行走器全程·父子两层
// ═════════════════════════

/// `HELP父0x08无键`／`BONE子0x00全键2` ⇒ (是否 BONE, 旗标字节, 键组 0=无／1=T1·Q1·S1／2=T2·Q2·S2)。
fn parse_node_spec(spec: &str) -> (bool, u8, u8) {
    let is_bone = spec.starts_with("BONE");
    let hex: String = spec
        .chars()
        .skip_while(|c| *c != 'x')
        .skip(1)
        .take_while(|c| c.is_ascii_hexdigit())
        .collect();
    let flags = u8::from_str_radix(&hex, 16).unwrap();
    let k = if spec.ends_with("无键") {
        0
    } else if spec.ends_with("全键") {
        1
    } else if spec.ends_with("全键2") {
        2
    } else {
        panic!("键组 {spec}")
    };
    (is_bone, flags, k)
}

fn two_node_model(z: &Inputs, parent: (bool, u8, u8), child: (bool, u8, u8)) -> MdlxModel {
    let keys = |k: u8| -> (Option<[f32; 3]>, Option<[f32; 4]>, Option<[f32; 3]>) {
        if k == 0 {
            return (None, None, None);
        }
        let (ts, qs, ss) = if k == 1 {
            ("T1", "Q1", "S1")
        } else {
            ("T2", "Q2", "S2")
        };
        let q = input(z, qs);
        (
            Some(xyz(input(z, ts))),
            Some([q[0], q[1], q[2], q[3]]),
            Some(xyz(input(z, ss))),
        )
    };
    let (t0, q0, s0) = keys(parent.2);
    let (t1, q1, s1) = keys(child.2);
    assert!(child.0, "子恒为 BONE");
    let mut m = MdlxModel::default();
    m.sequences = vec![seq((0, 1000))];
    m.pivots = vec![xyz(input(z, "P0")), xyz(input(z, "P1"))];
    let n0 = gen("N0", 0, NONE, 0x100 | u32::from(parent.1), t0, q0, s0);
    if parent.0 {
        m.bones.push(BoneNode {
            node: n0,
            tail: [NONE; 2],
        });
    } else {
        m.helpers.push(n0);
    }
    m.bones.push(BoneNode {
        node: gen("N1", 1, 0, 0x100 | u32::from(child.1), t1, q1, s1),
        tail: [NONE; 2],
    });
    m
}

/// E 节 8 条（四例 × 根矩阵 {单位, 固定随机}）：子以父的 fb40 终值为基（父层未做 `T(−P)`）；`T(−P)` 与位 0x40 修正
/// 只进本节点层的调色板；HELP 父不写调色板。
#[test]
fn fixed_e_two_level_vectors() {
    let text = summary(SUMMARY_FIXED);
    let z = fixed_inputs(&text);
    let e = section(&text, "E. 行走器");
    let empty: Vec<u32> = Vec::new();
    let ctx = SeqTime {
        seq: 0,
        t_abs: 0,
        global_durs: &empty,
        global_times: &empty,
    };
    let mut ran = 0usize;
    for line in &e[1..] {
        let Some(rest) = line.strip_prefix("E ") else {
            continue;
        };
        let (label, tail) = rest.split_once(" root=").unwrap();
        let root = tail.split(' ').next().unwrap();
        let outs = tail.split("⇒ ").nth(1).unwrap();
        let field = |key: &str, next: &str| -> &str {
            let start = outs.find(key).unwrap() + key.len();
            let end = outs
                .get(start..)
                .unwrap()
                .find(next)
                .map_or(outs.len(), |o| start + o);
            outs[start..end].trim()
        };
        let lay0 = lists(field("父层栈顶=", "子层栈顶=")).remove(0);
        let lay1 = lists(field("子层栈顶=", "父调色板=")).remove(0);
        let pal0_raw = field("父调色板=", "子调色板=");
        let pal1 = lists(field("子调色板=", "\0")).remove(0);
        // 例名形如「E2 BONE父0x40全键+BONE子0x00全键2」：去例号后按 `+` 分父／子。
        let spec = label.split_once(' ').unwrap().1;
        let (p0, p1) = (
            parse_node_spec(spec.split('+').next().unwrap()),
            parse_node_spec(spec.split('+').nth(1).unwrap()),
        );
        let sk = Skeleton::build(&two_node_model(&z, p0, p1));
        let facing = facing_for(&z, root);
        let world = sk.evaluate_facing(&ctx, &facing);
        let pal = sk.bone_palette_band(&[vec![0], vec![1]], &world, &facing);
        assert_eq!(pal0_raw == "-", !p0.0, "{label}：父调色板有无 vs 父类型");
        if p0.0 {
            assert!(
                closev(&pal[0], &lay0),
                "{label} root={root} 父层：{:?} vs 引擎 {lay0:?}",
                pal[0]
            );
            let e0: Vec<f32> = lists(pal0_raw).remove(0);
            // 父层栈顶＝调色板条目（db20 的 BONE 臂：T(−P) 与〔0x40〕修正后的 12 浮点直拷）。
            assert!(closev(&pal[0], &e0), "{label} root={root} 父调色板");
        } else {
            // HELP 父：层栈顶＝fb40 终值（类型分派空返）。
            assert!(
                closev(&xform_to_row34(&world[0]), &lay0),
                "{label} root={root} 父层（HELP）"
            );
        }
        assert!(
            closev(&pal[1], &lay1),
            "{label} root={root} 子层：{:?} vs 引擎 {lay1:?}",
            pal[1]
        );
        assert!(closev(&pal[1], &pal1), "{label} root={root} 子调色板");
        ran += 1;
    }
    assert_eq!(ran, 8, "E 节 8 条");
}

// ═════════════════════════
// 语料：菜单两模型的看板／0x40 节点（K 节普查行对合＋接线面）
// ═════════════════════════

/// (模型名, 档, 档内路径, 档内字节数)。
type ModelRow = (&'static str, &'static str, &'static str, usize);
const MAINMENU: ModelRow = (
    "MainMenu3d",
    "war3.mpq",
    "UI\\Glues\\MainMenu\\MainMenu3d\\MainMenu3d.mdx",
    2_142_419,
);
const EXP: ModelRow = (
    "MainMenu3D_exp",
    "War3x.mpq",
    "UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdx",
    798_240,
);

/// 语料装载：只有 MPQ 缺席才 skip；开档／提取／解析失败硬红。
fn load(row: ModelRow) -> Option<MdlxModel> {
    let (name, archive, inner, bytes) = row;
    let path = Path::new(INSTALL).join(archive);
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&path).unwrap_or_else(|e| panic!("{name}: {archive} open {e:?}"));
    let data = arch
        .read_file(&crypt, inner.as_bytes())
        .unwrap_or_else(|e| panic!("{name}: {inner} extract {e:?}"));
    assert_eq!(data.len(), bytes, "{name} 档内字节数");
    Some(war3::model::parse(&data).unwrap_or_else(|e| panic!("{name}: {inner} parse {e}")))
}

/// K 节旗标节点行（`MainMenu3D_exp / Plane26 id=104 parent=168 flags=0x108 …`＋下一行 `绑定 gs7（…`）⇒
/// (模型名, 节点名, id, 父 id, 旗标, 所绑几何集)。
fn k_flagged_nodes(k: &[&str]) -> Vec<(String, String, u32, u32, u32, usize)> {
    let mut out = Vec::new();
    for pair in k.windows(2) {
        let Some((model, rest)) = pair[0].split_once(" / ") else {
            continue;
        };
        if !rest.contains("flags=0x") || !pair[1].contains("绑定 gs") {
            continue;
        }
        let name = rest.split_whitespace().next().unwrap();
        let num = |key: &str, radix: u32| -> u32 {
            let tok = rest
                .split(key)
                .nth(1)
                .unwrap()
                .split_whitespace()
                .next()
                .unwrap();
            u32::from_str_radix(tok.trim_start_matches("0x"), radix).unwrap()
        };
        let gs: usize = pair[1]
            .split("绑定 gs")
            .nth(1)
            .unwrap()
            .split(|c: char| !c.is_ascii_digit())
            .next()
            .unwrap()
            .parse()
            .unwrap();
        out.push((
            model.to_string(),
            name.to_string(),
            num("id=", 10),
            num("parent=", 10),
            num("flags=", 16),
            gs,
        ));
    }
    out
}

fn part_of_geoset(mesh: &ModelMesh, gs: usize) -> usize {
    mesh.part_geoset
        .iter()
        .position(|&g| g == gs as u32)
        .unwrap_or_else(|| panic!("几何集 {gs} 无部件"))
}

fn standing_ctx() -> (Vec<u32>, Vec<u32>) {
    (Vec::new(), Vec::new())
}

/// 语料面：K 节 7 个旗标节点（`MainMenu3D_exp` 6 个位组 0x08＋`MainMenu3d` 1 个 0x40）的名字／id／父／旗标与解析产物对合；
/// `evaluate_facing` 相对 `evaluate_in_sequence` 只改变 6 个看板节点的世界矩阵、只改变 gs7 的调色板条目（其余逐位相同）；
/// `MainMenu3d` 全部世界矩阵逐位相同、只 `Elwynn_Poppy_04` 的条目经 0x40 修正（3×3 不动、平移 `−10·c`）。
#[test]
fn corpus_flagged_nodes_take_arms_and_fix() {
    let Some(menu) = load(MAINMENU) else {
        return;
    };
    let Some(exp) = load(EXP) else {
        return;
    };
    let emu = summary(SUMMARY_EMU);
    let k = section(&emu, "K. 语料普查");
    // K 节带「绑定 gs」行的旗标节点＝6 个（`_exp` 五个 Plane＋`MainMenu3d` 一个）；`_exp` 的看板根 `Dummy01`
    // （HELP，旗标 0x8）不绑几何集，经五个 Plane 的父 id 对合。
    let nodes = k_flagged_nodes(&k);
    assert_eq!(nodes.len(), 6, "K 节带绑定行的旗标节点行");
    let exp_nodes: Vec<&(String, String, u32, u32, u32, usize)> =
        nodes.iter().filter(|n| n.0 == "MainMenu3D_exp").collect();
    assert_eq!(exp_nodes.len(), 5);
    assert!(exp_nodes.iter().all(|n| n.4 & 0x38 == 0x08 && n.5 == 7));
    let dummy_id = exp_nodes[0].3;
    assert!(exp_nodes.iter().all(|n| n.3 == dummy_id), "五个 Plane 同父");
    let menu_nodes: Vec<&(String, String, u32, u32, u32, usize)> =
        nodes.iter().filter(|n| n.0 == "MainMenu3d").collect();
    assert_eq!(
        menu_nodes.iter().map(|n| (n.4, n.5)).collect::<Vec<_>>(),
        vec![(0x140, 19)]
    );

    for (m, nodes) in [(&exp, &exp_nodes), (&menu, &menu_nodes)] {
        let sk = Skeleton::build(m);
        if std::ptr::eq(m, &exp) {
            let dummy = sk
                .band_ids()
                .iter()
                .position(|&id| id == dummy_id)
                .unwrap_or_else(|| panic!("看板根 id {dummy_id}"));
            assert_eq!(sk.node_name(dummy), "Dummy01", "看板根＝Dummy01");
            assert_eq!(sk.node_flags(dummy) & 0x38, 0x08, "Dummy01 位组");
            assert_eq!(sk.parent_index(dummy), None, "Dummy01 根节点");
        }
        for (_, name, id, parent, flags, _) in nodes.iter() {
            let i = sk.index_of(name).unwrap_or_else(|| {
                panic!(
                    "{} 节点 {name}",
                    if std::ptr::eq(m, &exp) {
                        "_exp"
                    } else {
                        "MainMenu3d"
                    }
                )
            });
            assert_eq!(sk.band_ids()[i], *id, "{name} id");
            assert_eq!(
                sk.node_flags(i),
                *flags,
                "{name} 文件旗标＝运行期旗标字节（含 Bone 位）"
            );
            match sk.parent_index(i) {
                None => assert_eq!(*parent, NONE, "{name} 根节点"),
                Some(p) => assert_eq!(sk.band_ids()[p], *parent, "{name} 父"),
            }
        }
    }

    // ── MainMenu3D_exp：6 个位组看板节点 ──
    let sk = Skeleton::build(&exp);
    let vn = resolve_vertex_nodes(&exp, &sk).expect("_exp 组链解析");
    let mesh = ModelMesh::build(&exp);
    let (durs, times) = standing_ctx();
    let ctx = SeqTime {
        seq: 0,
        t_abs: 0,
        global_durs: &durs,
        global_times: &times,
    };
    let (cam, _) = SceneCamera::animated_from(exp.cameras.first().expect("_exp 相机"), 0.0);
    let facing = Facing::camera(cam.eye, cam.at);
    let c = facing.reference();
    let plain = sk.evaluate_in_sequence(&ctx);
    let faced = sk.evaluate_facing(&ctx, &facing);
    assert_eq!(plain.len(), faced.len());
    let changed: Vec<usize> = (0..plain.len()).filter(|&i| plain[i] != faced[i]).collect();
    assert_eq!(changed.len(), 6, "只有 6 个看板节点的世界矩阵变");
    for i in &changed {
        assert_eq!(sk.node_flags(*i) & 0x38, 0x08);
    }
    let gs7 = part_of_geoset(&mesh, 7);
    for part in 0..mesh.parts.len() {
        let members = &vn.palette_members[part];
        let a = build_bone_palette_band(members, &plain, sk.pivots());
        let b = sk.bone_palette_band(members, &faced, &facing);
        if part == gs7 {
            assert!(a.iter().zip(&b).any(|(x, y)| x != y), "gs7 条目变");
        } else {
            assert_eq!(a, b, "部件 {part} 条目逐位不变");
        }
    }
    // gs7 五组：组员＝五个 Plane（看板 BONE），条目朝向＝{f; u; r}·D(s)：行 0 沿 x、行 1／2 的 x 分量 0、
    // 行 1 ∥ −(c.y,c.z)、行 2 ∥ (−c.z,c.y)、两行正交。
    let members: Vec<usize> = vn.palette_members[gs7].iter().flatten().copied().collect();
    assert_eq!(vn.palette_members[gs7].len(), 5, "gs7 五组");
    assert!(members.iter().all(|&n| sk.node_flags(n) & 0x38 == 0x08));
    let entries = sk.bone_palette_band(&vn.palette_members[gs7], &faced, &facing);
    let h = (c[1] * c[1] + c[2] * c[2]).sqrt();
    assert!(h > 1e-3, "相机前向的 y-z 分量非退化：c={c:?}");
    for e in &entries {
        assert!(close(e[1], 0.0) && close(e[2], 0.0), "行 0 沿 x：{e:?}");
        assert!(
            close(e[3], 0.0) && close(e[6], 0.0),
            "行 1／2 的 x 分量 0：{e:?}"
        );
        let (r1, r2) = ((e[4], e[5]), (e[7], e[8]));
        let n1 = (r1.0 * r1.0 + r1.1 * r1.1).sqrt();
        let n2 = (r2.0 * r2.0 + r2.1 * r2.1).sqrt();
        assert!(
            close(r1.0 * r2.0 + r1.1 * r2.1, 0.0) || n1 < 1e-4 || n2 < 1e-4,
            "两行正交：{e:?}"
        );
        if n1 > 1e-4 {
            assert!(
                close(r1.0 / n1, -c[1] / h) && close(r1.1 / n1, -c[2] / h),
                "行 1 ∥ −(c.y,c.z)：{e:?} c={c:?}"
            );
        }
        if n2 > 1e-4 {
            assert!(
                close(r2.0 / n2, -c[2] / h) && close(r2.1 / n2, c[1] / h),
                "行 2 ∥ (−c.z,c.y)：{e:?} c={c:?}"
            );
        }
    }

    // ── MainMenu3d：1 个旗标位 0x40 节点（无位组 ⇒ 无看板） ──
    let sk = Skeleton::build(&menu);
    let vn = resolve_vertex_nodes(&menu, &sk).expect("MainMenu3d 组链解析");
    let mesh = ModelMesh::build(&menu);
    let (cam, _) = SceneCamera::animated_from(menu.cameras.first().expect("MainMenu3d 相机"), 0.0);
    let facing = Facing::camera(cam.eye, cam.at);
    let c = facing.reference();
    let plain = sk.evaluate_in_sequence(&ctx);
    let faced = sk.evaluate_facing(&ctx, &facing);
    assert_eq!(plain, faced, "无位组节点 ⇒ 世界矩阵逐位相同");
    let gs19 = part_of_geoset(&mesh, 19);
    for part in 0..mesh.parts.len() {
        let members = &vn.palette_members[part];
        let a = build_bone_palette_band(members, &plain, sk.pivots());
        let b = sk.bone_palette_band(members, &faced, &facing);
        if part == gs19 {
            assert!(
                a.iter().zip(&b).any(|(x, y)| x != y),
                "gs19 条目经 0x40 修正"
            );
        } else {
            assert_eq!(a, b, "部件 {part} 条目逐位不变");
        }
    }
    let poppy = sk.index_of("Elwynn_Poppy_04").unwrap();
    assert_eq!(
        vn.palette_members[gs19],
        vec![vec![poppy]],
        "gs19 单组单员＝Elwynn_Poppy_04"
    );
    // 节点无轨且为根：`T(−P)·W`＝恒等 ⇒ 修正后 3×3＝单位、平移＝−10·c（根矩阵恒等）。
    let e = sk.bone_palette_band(&vn.palette_members[gs19], &faced, &facing)[0];
    for i in 0..3 {
        for j in 0..3 {
            assert!(
                close(e[i * 3 + j], if i == j { 1.0 } else { 0.0 }),
                "3×3＝单位：{e:?}"
            );
        }
    }
    assert!(
        closev(&e[9..12], &[-10.0 * c[0], -10.0 * c[1], -10.0 * c[2]]),
        "平移＝−10·c：{:?} c={c:?}",
        &e[9..12]
    );
    // 无 CAMS 的界面态（角层／其它界面）：c＝(0,0,−1) ⇒ 平移 (0,0,10)。
    let e2 = sk.bone_palette_band(&vn.palette_members[gs19], &faced, &Facing::no_camera())[0];
    assert!(closev(&e2[9..12], &[0.0, 0.0, 10.0]), "{e2:?}");
}

// ═════════════════════════
// WARP 接线：渲染器 set_facing 驱动看板
// ═════════════════════════

const SIZE: u32 = 32;
const RED: [u8; 3] = [200, 0, 0];
const EYE: [f32; 3] = [0.0, -120.0, 0.0];
const AT: [f32; 3] = [0.0, 0.0, 0.0];

fn warp_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = war3::render::headless_instance();
    match war3::render::pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::None,
        force_fallback_adapter: true,
        compatible_surface: None,
        apply_limit_buckets: false,
    })) {
        Ok(adapter) => {
            let (device, queue) = war3::render::pollster::block_on(
                adapter.request_device(&wgpu::DeviceDescriptor::default()),
            )
            .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            eprintln!("SKIP_ENV: anima_billboard_e0302 WARP 测试空转绿——适配器不可得（{e:?}）");
            None
        }
    }
}

fn target(device: &wgpu::Device) -> (wgpu::TextureView, wgpu::TextureView) {
    let extent = wgpu::Extent3d {
        width: SIZE,
        height: SIZE,
        depth_or_array_layers: 1,
    };
    let color = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("billboard-target"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("billboard-depth"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth24Plus,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    (
        color.create_view(&wgpu::TextureViewDescriptor::default()),
        depth.create_view(&wgpu::TextureViewDescriptor::default()),
    )
}

/// 清屏（蓝）→模型绘制→回读中心像素。
fn center_pixel(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Model3dRenderer,
    view: &wgpu::TextureView,
    depth: &wgpu::TextureView,
) -> [u8; 4] {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("billboard-enc"),
    });
    {
        let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("billboard-clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.0,
                        g: 0.0,
                        b: 1.0,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
    }
    renderer.render(&mut encoder, view, depth);
    let padded = (SIZE * 4).next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("billboard-readback"),
        size: u64::from(padded * SIZE),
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
            width: SIZE,
            height: SIZE,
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
        .expect("poll");
    let data = slice.get_mapped_range().expect("map");
    let start = (SIZE / 2) as usize * padded as usize + (SIZE / 2) as usize * 4;
    let px = [
        data[start],
        data[start + 1],
        data[start + 2],
        data[start + 3],
    ];
    drop(data);
    readback.unmap();
    px
}

/// 四边形 authored 在 x-z 平面（法线 y）；骨带位移键 (0,0,60)＋旋转键（绕 x 90°）。相机在 −y 看向原点 ⇒ `c=(0,1,0)`：
/// - 旗标 0x108（Billboarded）＋相机参考向量：行 {f;u;r}＝{x;−y;z} ⇒ 四边形回到 x-z 平面 ⇒ 中心像素＝贴图色；
/// - 旗标 0x108＋缺省参考向量 (0,0,−1)：行 {x;z;y} ⇒ 四边形落在 z=60 的竖直面（侧棱）⇒ 中心像素＝清屏色；
/// - 旗标 0x100（无位组）＋相机参考向量：旋转体决定 ⇒ 同为侧棱 ⇒ 清屏色。
#[test]
fn warp_renderer_facing_drives_billboard() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mut m = MdlxModel::default();
    m.sequences = vec![seq((0, 1000))];
    let mut gs = Geoset::default();
    gs.positions = vec![
        [-100.0, 0.0, -100.0],
        [100.0, 0.0, -100.0],
        [100.0, 0.0, 100.0],
        [-100.0, 0.0, 100.0],
    ];
    gs.indices = vec![0, 1, 2, 0, 2, 3];
    gs.primitive_types = vec![4];
    gs.primitive_counts = vec![6];
    gs.uv_sets
        .push(vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
    gs.matrix_indices = vec![0; 4];
    gs.matrix_group_counts = vec![1];
    gs.matrix_nodes = vec![0];
    m.geosets.push(gs);
    m.materials.push(Material {
        priority: 0,
        flags1: 0,
        layers: vec![MaterialLayer {
            filter_mode: 0,
            shading_flags: 0,
            texture_id: 0,
            uv_slot: NONE,
            alpha_u32: 0,
            alpha_f32: 1.0,
            flipbook: None,
            alpha_track: None,
        }],
    });
    m.textures = vec![war3::model::Texture {
        replaceable: 0,
        path: "quad_red.blp".into(),
        flags: 3,
    }];
    m.pivots = vec![[0.0, 0.0, 0.0]];
    let camera = SceneCamera {
        eye: EYE,
        at: AT,
        fov: 0.9,
        near: 1.0,
        far: 35000.0,
    };
    let textures = [TexturePayload {
        width: 1,
        height: 1,
        rgba: vec![RED[0], RED[1], RED[2], 255],
    }];
    let empty: Vec<u32> = Vec::new();
    for (flags, facing, visible, label) in [
        (
            0x108u32,
            Facing::camera(EYE, AT),
            true,
            "Billboarded＋相机参考向量",
        ),
        (
            0x108,
            Facing::no_camera(),
            false,
            "Billboarded＋缺省参考向量 (0,0,−1)",
        ),
        (0x100, Facing::camera(EYE, AT), false, "无位组旗标"),
    ] {
        m.bones = vec![BoneNode {
            node: gen(
                "Bone_billboard",
                0,
                NONE,
                flags,
                Some([0.0, 0.0, 60.0]),
                Some([0.707_106_8, 0.0, 0.0, 0.707_106_8]),
                None,
            ),
            tail: [NONE; 2],
        }];
        let mesh = ModelMesh::build(&m);
        let sk = Skeleton::build(&m);
        let vn: VertexNodeMap = resolve_vertex_nodes(&m, &sk).expect("组链解析");
        let mut r = Model3dRenderer::with_menu_skeleton(
            &device,
            &queue,
            wgpu::TextureFormat::Rgba8Unorm,
            &mesh,
            &camera,
            &textures,
            Some(sk),
            vn,
        );
        r.set_facing(facing);
        let (view, depth) = target(&device);
        r.render_animated_in_sequence(0, &empty);
        let px = center_pixel(&device, &queue, &r, &view, &depth);
        if visible {
            assert_eq!(px[3], 255, "{label} alpha");
            for c in 0..3 {
                assert!(
                    (i32::from(px[c]) - i32::from(RED[c])).abs() <= 12,
                    "{label}：中心像素 {:?} 应为贴图主色 {RED:?}",
                    &px[..3]
                );
            }
        } else {
            assert_eq!(px, [0, 0, 255, 255], "{label}：中心像素应保持清屏色");
        }
    }
}
