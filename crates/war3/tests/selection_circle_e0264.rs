//! 选圈呈现生命周期消费 e2e（E-0264 面① 消费刀，2026-11-18 写码窗
//! ev-movexec-consume，纯消费零新 job）：生命周期三重门×形状锚 Profile
//! 键×E-0262 选择域差分×语料资产全谱对合。
//!
//! 消费面（e0264.md 面① 摘要 t1..t8/t16）：
//! - 生命周期 FUN_6f637360（`FUN_6f30e9a0()==0 ∧ [gameobj+0x29c] ∧
//!   unit+0x48==-1` 三重门→建圈 FUN_6f76d5f0→ColorNeutral 首上色）；
//! - 三圈管理器 FUN_6f67a2e0（**Dotted 实参=!本地玩家**；ColorFriend→
//!   ColorNeutral 回退 `unit+0x18&1` 门；本地 0x44/非本地 0x278 柄域）；
//! - 形状锚 FUN_6f703a70（max→Profile 阈值分档→键 `Size%02d`/
//!   `Texture{Dotted}%02d`——档值面=Profile 域未决⑨显式输入）。**比较方向改向
//!   （2026-12-06，E-0264 增补节 ⑨／UPRES-W 消费刀）**：已钉函数体字节
//!   `comiss xmm0(阈值),[ebp-0x210](max); ja → 档=i`——**首个「阈值 > max」的档
//!   即档，全不超→末档**；本套件 w25 R3 旧向量「max > 阈值首超即档＋降序表」为读反，
//!   向量已按字节方向重写（依据逐处注明）；
//! - 语料对合（探针 G 组/E-0130 生效清单钉 war3.mpq 域）：
//!   `ReplaceableTextures\Selection\SelectionCircle{Large,Med,Small}{,Dotted}
//!   .blp` 恰 6+`UI\Feedback\selectioncircle\selectioncircle.mdx`+
//!   TeamColor/TeamGlow 00..15 全谱。
//! - 生效档资源适配与建站几何（2026-12-07 SELCFG-W；E-0264 增补二 Q2 语料段＋增补三 D）：
//!   `UI\MiscData.txt` 生效链读数（E-0130 首命中=War3Patch）→`SelectionCircleConfig`
//!   15 键逐键对合＋语料分档走查；正常选圈入口以语料派生 ShapeProfile 覆盖跨档阈值/
//!   等于阈值/末档回退/Dotted 键；建站几何＝全尺寸 size＋半尺寸 origin＋显式 pos
//!   （字节钉 0x6f76d617/d61b/d671/d685，增补三 D）；执行台 §1 20 例真字节向量对拍
//!   （摘要 `e0264c-ev2-emu.txt`＋探针源 `probe_e0264c_ev2_emu.py` §1 用例装配机械解析）。

#![allow(dead_code)]

mod common;

use std::path::{Path, PathBuf};

use war3::game_input::selection::{SelectionMember, SelectionSnapshot};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::objdb::{EffectChain, EFFECTIVE_CHAIN};
use war3::render::selection_circle::config::MISCDATA_PATH;
use war3::render::selection_circle::pool::{
    FrameRefresh, FrameRefreshInput, FN_PER_FRAME_REFRESH, FN_WALK_QUERY,
};
use war3::render::selection_circle::tiers::{texture_key, tier_chain};
use war3::render::selection_circle::{
    shape_for, CircleColor, CircleOp, CircleVariant, RelationColors, SelectionCircleConfig,
    SelectionCirclePool, SelectionCircles, ShapeProfile, ShowInput,
};
use war3::render::terrain_cliff_fallback::vertex_color;
use war3::render::terrain_cliff_fallback::vertex_fill::{TerrainCorner, TerrainGrid};
use war3::render::terrain_cliff_fallback::walk::{self, SplatView};
use war3::render::terrain_cliff_fallback::{
    FallbackRegistry, CLASS_SELECTION_CIRCLE, CREATE_FLAGS, FN_CONST_HEIGHT_SETTER,
    FN_CONST_HEIGHT_SHELL, FN_HANDLE_RESOLVE, FN_POSITION_SHELL, FN_REMOVE_SLOT, SLOT_ACTIVE,
    SLOT_CONST_HEIGHT, SLOT_DOTTED, SLOT_MARKED, SLOT_SHOWN, SLOT_VISIBLE,
};
use war3::render::terrain_cliff_model::TextureKey;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 语料面摘要（LF 归一 sha256＝e0264.md 增补二登记值；装载即核）。
const CORPUS_SUMMARY: &str = "evidence/summaries/e0264c-selection-corpus.txt";
const CORPUS_SUMMARY_SHA256: &str =
    "d5171063a6c66d2b4b84ab1fd1a8d379ef1b52d58b420962d8da198e0224bbd2";
/// 执行台摘要（K1 分档环 20 例）。
const EMU_SUMMARY: &str = "evidence/summaries/e0264c-ev2-emu.txt";
const EMU_SUMMARY_SHA256: &str = "d7d6b7ff55872afbf5e4b2d55aafd9d73db8d26b088c918889f257dcc21d225d";
/// 执行台探针源（§1 用例装配＝档表真值权威）。
const EMU_PROBE: &str = "evidence/parsers/probe_e0264c_ev2_emu.py";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// sha256 十六进制（`common::sha256`）。
fn sha_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// 装载并核 LF 归一 sha256 钉值。
fn load_pinned(rel: &str, pin: &str) -> String {
    let bytes = std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"));
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    assert_eq!(
        sha_hex(&common::sha256(&lf)),
        pin,
        "{rel} sha256(LF) ≠ 登记值"
    );
    String::from_utf8(lf).unwrap_or_else(|e| panic!("utf8 {rel}: {e}"))
}

/// 语料缺席＝skip-with-reason（`--nocapture` 下可见）。
fn corpus_chain() -> Option<EffectChain> {
    if !Path::new(CORPUS).exists() {
        eprintln!("SKIP_ENV: 语料缺席：{CORPUS}");
        return None;
    }
    match EffectChain::open(Path::new(CORPUS)) {
        Ok(c) => Some(c),
        Err(e) => {
            eprintln!("SKIP_ENV: 生效链打开失败：{e}");
            None
        }
    }
}

/// war3.mpq 按名取件（(listfile) 大小写不敏感——tga_e0046 同配方）。
/// 返回 Some(len)=在档；None=缺件或语料缺席。
fn in_war3_mpq(wanted: &str) -> Option<usize> {
    let p = Path::new(CORPUS).join("war3.mpq");
    if !p.exists() {
        eprintln!("SKIP_ENV: 语料缺席：{}", CORPUS);
        return None;
    }
    let mut arch = Archive::open(&p).ok()?;
    let crypt = CryptTable::new();
    let list = arch.read_file(&crypt, b"(listfile)").ok()?;
    let names = String::from_utf8_lossy(&list).replace("\r\n", "\n");
    let stored = names
        .split('\n')
        .map(str::trim)
        .find(|n| n.eq_ignore_ascii_case(wanted))?
        .to_string();
    arch.read_file(&crypt, stored.as_bytes())
        .ok()
        .map(|v| v.len())
}

// ===== 1) 语料资产全谱对合（探针 G 组同锚） =====

#[test]
fn corpus_selection_circle_assets_full_spectrum() {
    let mut names: Vec<String> = [
        "SelectionCircleLarge",
        "SelectionCircleLargeDotted",
        "SelectionCircleMed",
        "SelectionCircleMedDotted",
        "SelectionCircleSmall",
        "SelectionCircleSmallDotted",
    ]
    .iter()
    .map(|n| format!("ReplaceableTextures\\Selection\\{n}.blp"))
    .collect();
    names.push("UI\\Feedback\\selectioncircle\\selectioncircle.mdx".to_string());
    // TeamColor/TeamGlow 00..15 全谱（%02u 拼名机械对合——面③ 交叉锚）。
    for i in 0..16u32 {
        for base in ["TeamColor", "TeamGlow"] {
            names.push(format!("ReplaceableTextures\\{base}\\{base}{i:02}.blp"));
        }
    }
    let mut missing = Vec::new();
    for path in &names {
        if in_war3_mpq(path).is_none() {
            missing.push(path.clone());
        }
    }
    assert!(
        missing.is_empty(),
        "war3.mpq 缺件（探针 G 组钉值）：{missing:?}"
    );
}

// ===== 2) e2e：选择域差分→圈生命周期 journal 序 =====

#[test]
fn selection_sync_drives_circle_lifecycle() {
    // Profile 分档示意表（值＝示意输入——档值面盘上源文件身份沿留）。**表序＝档序升阈**
    // （依据：E-0264 增补节 ⑨＋已钉函数体字节 `comiss xmm0(阈值),[ebp-0x210](max); ja → 档=i`
    // ——首个「阈值 > max」的档即档，全不超→末档；2026-12-06 UPRES-W 消费刀自旧降序表
    // [80,40,20]＋「max > 阈值」旧式改向，旧式为读反）。
    const TIERS: &[f32] = &[20.0, 40.0, 80.0];
    const PROFILE: ShapeProfile<'static> = ShapeProfile {
        num_sizes: 3,
        sizes: TIERS,
    };
    let mut circles = SelectionCircles::new();

    // 首选：两单位入圈（本地 Plain/敌对色请求→Enemy 保留；Dotted=非本地）。
    // 尺寸字段勘正（2026-12-07，E-0264 增补三 D）：`size`=全 {w,h}（旧 `scale`=半尺寸
    // 源读法废；0.5 只进 origin），`pos`=edx=&pos 显式坐标。
    let a = SelectionSnapshot::from_members(&[SelectionMember(1), SelectionMember(2)]);
    circles.sync_selection(&a, |u| ShowInput {
        gate_29c: true,
        gate_30e9a0_zero: true,
        friend_fallback_gate_18: false,
        local: u == 1,
        color: if u == 1 {
            CircleColor::Enemy
        } else {
            CircleColor::Neutral
        },
        size: [100.0, 100.0],
        pos: [0.0, 0.0, 0.0],
        profile: PROFILE,
    });
    assert_eq!(circles.units(), vec![1, 2]);
    let c1 = circles.circle_of(1).unwrap();
    assert_eq!(c1.variant, CircleVariant::Plain, "本地=Plain");
    assert_eq!(
        c1.shape.tier, 2,
        "100 全不超（20/40 均 ≤ 100）→末档 2（依据：阈值 > max 即档）"
    );
    assert_eq!(c1.shape.texture_key(), "Texture02");
    assert_eq!(c1.color.pref_key(), "ColorEnemy");
    let c2 = circles.circle_of(2).unwrap();
    assert_eq!(c2.variant, CircleVariant::Dotted, "非本地=Dotted");
    assert_eq!(c2.shape.texture_key(), "TextureDotted02");

    // journal 序：两建圈。
    assert_eq!(
        circles.journal,
        vec![CircleOp::Created(c1), CircleOp::Created(c2)]
    );

    // 换选：1 退出隐藏、3 新增（档 1＋Friend 回退门）。
    let b = SelectionSnapshot::from_members(&[SelectionMember(2), SelectionMember(3)]);
    circles.sync_selection(&b, |u| ShowInput {
        gate_29c: true,
        gate_30e9a0_zero: true,
        friend_fallback_gate_18: u == 3,
        local: false,
        color: CircleColor::Friend,
        size: [30.0, 30.0],
        pos: [0.0, 0.0, 0.0],
        profile: PROFILE,
    });
    assert_eq!(circles.units(), vec![2, 3]);
    let c3 = circles.circle_of(3).unwrap();
    assert_eq!(
        c3.color,
        CircleColor::Neutral,
        "Friend→Neutral 回退（unit+0x18&1）"
    );
    assert_eq!(
        c3.shape.tier, 1,
        "20 ≤ 30 不取、40 > 30→档 1（依据：阈值 > max 即档）"
    );
    assert_eq!(c3.shape.size_key(), "Size01");

    // 门败面：gate_30e9a0 非零（世界域门关）→新增零建圈。
    let d = SelectionSnapshot::from_members(&[
        SelectionMember(2),
        SelectionMember(3),
        SelectionMember(4),
    ]);
    circles.sync_selection(&d, |_u| ShowInput {
        gate_29c: true,
        gate_30e9a0_zero: false,
        friend_fallback_gate_18: false,
        local: true,
        color: CircleColor::Neutral,
        size: [10.0, 10.0],
        pos: [0.0, 0.0, 0.0],
        profile: PROFILE,
    });
    assert_eq!(circles.units(), vec![2, 3], "门关=零建圈零隐藏");

    // 形状锚机械面复读（字节方向——依据：E-0264 增补节 ⑨）：10→档 0（20 > 10）；30→档 1
    // （40 > 30）；80→末档 2（80 > 80 不成立）；100→末档 2。
    assert_eq!(shape_for(10.0, 10.0, &PROFILE, true).tier, 0);
    assert_eq!(shape_for(30.0, 30.0, &PROFILE, true).tier, 1);
    assert_eq!(shape_for(80.0, 80.0, &PROFILE, true).tier, 2);
    assert_eq!(shape_for(100.0, 100.0, &PROFILE, true).tier, 2);
}

// ===== 3) 生效档资源适配（E-0264 增补二 Q2 语料段；2026-12-07 SELCFG-W） =====

/// 摘要 `[ SelectionCircle ]` 生效档逐键原文（PASS 行与 TeamColorFilter 行之间的
/// 缩进 `K=V` 行）。
fn summary_selectioncircle(summary: &str) -> Vec<(String, String)> {
    let start = summary
        .find("[ SelectionCircle ] 生效档逐键原文")
        .expect("摘要缺 SelectionCircle 键表行");
    let end = start
        + summary[start..]
            .find("[ TeamColorFilter ]")
            .expect("摘要缺键表边界行");
    summary[start..end]
        .lines()
        .filter_map(|l| {
            let t = l.trim();
            t.contains('=').then(|| {
                let (k, v) = t.split_once('=').unwrap();
                (k.trim().to_string(), v.trim().to_string())
            })
        })
        .collect()
}

/// 语料分档走查行（`语料分档走查 m=M → 档 T（KEY）`）。
fn summary_walkthrough(summary: &str) -> Vec<(f32, i32, String)> {
    summary
        .lines()
        .filter(|l| l.contains("语料分档走查"))
        .map(|l| {
            let m: f32 = l
                .split("m=")
                .nth(1)
                .expect("走查行缺 m=")
                .split([' ', '\u{2192}'])
                .find(|t| !t.is_empty())
                .unwrap()
                .parse()
                .expect("走查行 m 非数");
            let tier: i32 = l
                .split("档 ")
                .nth(1)
                .expect("走查行缺 档 ")
                .split('（')
                .next()
                .unwrap()
                .trim()
                .parse()
                .expect("走查行档非数");
            let key = l
                .split('（')
                .nth(1)
                .expect("走查行缺键名")
                .trim_end_matches('）')
                .trim()
                .to_string();
            (m, tier, key)
        })
        .collect()
}

/// 四逗号 int 值（关系色四值原文本）。
fn four_ints(v: &str) -> [u32; 4] {
    let mut it = v
        .split(',')
        .map(|s| s.trim().parse::<u32>().expect("色值非数"));
    [
        it.next().unwrap(),
        it.next().unwrap(),
        it.next().unwrap(),
        it.next().unwrap(),
    ]
}

/// 生效档读数＋资源覆盖顺序＋15 键逐键对合（摘要机械解析为期望；链读 winner=
/// E-0130 首命中档；`UI\MiscData.txt` 字节面钉 War3Patch 档 9954B/sha256 前 16）。
#[test]
fn corpus_effective_miscdata_and_override_order() {
    let summary = load_pinned(CORPUS_SUMMARY, CORPUS_SUMMARY_SHA256);
    let Some(mut chain) = corpus_chain() else {
        return;
    };
    let (winner, cfg) = SelectionCircleConfig::from_effective_chain(&mut chain);

    // 生效档行（`生效档＝War3Patch.mpq（E-0130 优先序先命中…）`）→ 生效链下标。
    let eff_line = summary
        .lines()
        .find(|l| l.contains("生效档＝"))
        .expect("摘要缺生效档行");
    let name = eff_line
        .split("生效档＝")
        .nth(1)
        .unwrap()
        .split(".mpq")
        .next()
        .unwrap()
        .trim();
    let want_winner = EFFECTIVE_CHAIN
        .iter()
        .position(|n| n.eq_ignore_ascii_case(&format!("{name}.mpq")))
        .expect("生效档名不在 EFFECTIVE_CHAIN");
    assert_eq!(winner, Some(want_winner), "链读 winner=E-0130 首命中档");

    // 字节面：胜出档 `UI\MiscData.txt`＝9954 B sha256 前 16（摘要 War3Patch 行）。
    let patch_line = summary
        .lines()
        .find(|l| l.contains("War3Patch.mpq UI\\MiscData.txt"))
        .expect("摘要缺 War3Patch MiscData 行");
    let want_len: usize = patch_line
        .split("MiscData.txt＝")
        .nth(1)
        .unwrap()
        .split(' ')
        .next()
        .unwrap()
        .parse()
        .expect("摘要字节数非数");
    let want_sha16 = patch_line
        .split("前 16＝")
        .nth(1)
        .expect("摘要缺 sha16")
        .trim()
        .to_string();
    let hit = chain
        .read_effective(MISCDATA_PATH.as_bytes())
        .expect("链读 UI\\MiscData.txt 缺席");
    assert_eq!(hit.winner, want_winner);
    assert_eq!(hit.bytes.len(), want_len, "生效档 MiscData 字节数");
    assert_eq!(&sha_hex(&common::sha256(&hit.bytes))[..16], want_sha16);

    // War3xLocal 缺此文件行（覆盖顺序的缺席半边）。
    assert!(
        summary
            .lines()
            .any(|l| l.contains("War3xLocal.mpq 无 UI\\MiscData.txt")),
        "摘要缺 War3xLocal MISSING 行"
    );

    // 15 键逐键对合（键名集合=机械解析；值=逐键）。
    let kv = summary_selectioncircle(&summary);
    assert_eq!(kv.len(), 15, "[SelectionCircle] 键数");
    assert!(
        !kv.iter().any(|(k, _)| k == "Size02"),
        "Size02 键缺席（corpus 断言行；循环上界=NumSizes−1 恒不读）"
    );
    for (k, v) in &kv {
        match k.as_str() {
            "NumSizes" => assert_eq!(cfg.num_sizes, v.parse::<i32>().unwrap(), "{k}"),
            "Size00" => assert_eq!(cfg.threshold(0), v.parse::<f32>().unwrap(), "{k}"),
            "Size01" => assert_eq!(cfg.threshold(1), v.parse::<f32>().unwrap(), "{k}"),
            "Texture00" => assert_eq!(cfg.texture_path(0, false), Some(v.as_str()), "{k}"),
            "Texture01" => assert_eq!(cfg.texture_path(1, false), Some(v.as_str()), "{k}"),
            "Texture02" => assert_eq!(cfg.texture_path(2, false), Some(v.as_str()), "{k}"),
            "TextureDotted00" => {
                assert_eq!(cfg.texture_path(0, true), Some(v.as_str()), "{k}");
            }
            "TextureDotted01" => {
                assert_eq!(cfg.texture_path(1, true), Some(v.as_str()), "{k}");
            }
            "TextureDotted02" => {
                assert_eq!(cfg.texture_path(2, true), Some(v.as_str()), "{k}");
            }
            "ScaleFactor" => assert_eq!(cfg.scale_factor, v.parse::<f32>().unwrap(), "{k}"),
            "ImageWalkableZOffset" => {
                assert_eq!(
                    cfg.image_walkable_z_offset,
                    v.parse::<f32>().unwrap(),
                    "{k}"
                );
            }
            "ColorFriend" => assert_eq!(cfg.color_friend, four_ints(v), "{k}"),
            "ColorNeutral" => assert_eq!(cfg.color_neutral, four_ints(v), "{k}"),
            "ColorEnemy" => assert_eq!(cfg.color_enemy, four_ints(v), "{k}"),
            "AllyOffset" => assert_eq!(cfg.ally_offset, v.parse::<f32>().unwrap(), "{k}"),
            other => panic!("摘要键 `{other}` 不在 15 键契约"),
        }
    }
    // 稠密阈值只到在档最大档序（Size02 缺席→len 2）；GEAR 文档源半径
    // （radius::selection_radius：gear·miss(1.0)·2——执行台 §4 doc-hit 形）。
    assert_eq!(cfg.sizes.len(), 2);
    assert_eq!(cfg.radius(None), (cfg.scale_factor as f64 * 2.0) as f32);
}

/// 语料分档走查（摘要六例；ShapeProfile=语料派生配置，非手抄表）。
#[test]
fn corpus_tier_walkthrough() {
    let summary = load_pinned(CORPUS_SUMMARY, CORPUS_SUMMARY_SHA256);
    let Some(mut chain) = corpus_chain() else {
        return;
    };
    let (_, cfg) = SelectionCircleConfig::from_effective_chain(&mut chain);
    let profile = cfg.shape_profile();
    assert_eq!(profile.num_sizes, cfg.num_sizes);
    let rows = summary_walkthrough(&summary);
    assert_eq!(rows.len(), 6, "语料分档走查行数");
    for (m, tier, key) in rows {
        let c = tier_chain(m, m, &profile);
        assert_eq!(c.tier, tier, "m={m}");
        assert_eq!(texture_key(c.tier, false), key, "m={m}");
    }
}

// ===== 4) 正常选圈入口向量（跨档阈值/等于阈值/末档/Dotted/全尺寸半尺寸原点） =====

/// 正常选圈入口（`sync_selection`＋语料派生 profile）：跨档阈值、等于阈值
/// （thr==m 不取档——执行台 §1 等值边界）、末档回退、Dotted 键与普通键、
/// 完整尺寸 size 输出＋半尺寸 origin＋显式 pos（增补三 D）。
#[test]
fn selection_entry_corpus_vectors() {
    let Some(mut chain) = corpus_chain() else {
        return;
    };
    let (_, cfg) = SelectionCircleConfig::from_effective_chain(&mut chain);
    let mut circles = SelectionCircles::new();

    // (unit, size 全对, 本地?, 期望档, 期望纹理键)。m=max(w,h)：99→档0；100 等于
    // Size00 阈值（100>100 假）→档1；299→档1；300 等于 Size01 阈值→末档2；
    // 1000→末档2；轴对调同 m；非本地→Dotted 键。
    let cases: [(u32, [f32; 2], bool, i32, &str); 7] = [
        (1, [99.0, 99.0], true, 0, "Texture00"),
        (2, [100.0, 100.0], true, 1, "Texture01"),
        (3, [299.0, 299.0], true, 1, "Texture01"),
        (4, [300.0, 300.0], true, 2, "Texture02"),
        (5, [1000.0, 40.0], true, 2, "Texture02"),
        (6, [40.0, 1000.0], true, 2, "Texture02"),
        (7, [299.0, 299.0], false, 1, "TextureDotted01"),
    ];
    let members: Vec<SelectionMember> = cases.iter().map(|(u, ..)| SelectionMember(*u)).collect();
    let snap = SelectionSnapshot::from_members(&members);
    circles.sync_selection(&snap, |u| {
        let (size, local) = cases
            .iter()
            .find(|(id, ..)| id == &u)
            .map(|&(_, size, local, ..)| (size, local))
            .unwrap();
        ShowInput {
            gate_29c: true,
            gate_30e9a0_zero: true,
            friend_fallback_gate_18: false,
            local,
            color: CircleColor::Neutral,
            size,
            pos: [u as f32, -1.0, 2.0],
            profile: cfg.shape_profile(),
        }
    });
    assert_eq!(circles.units(), vec![1, 2, 3, 4, 5, 6, 7]);
    for (unit, size, local, tier, key) in cases {
        let e = circles.circle_of(unit).expect("在册");
        let m = if size[0] > size[1] { size[0] } else { size[1] };
        assert_eq!(e.shape.tier, tier, "unit={unit} m={m}");
        assert_eq!(e.shape.texture_key(), key, "unit={unit}");
        // 键→资源路径：语料生效档值（Texture{Dotted}%02d 逐键）。
        let dotted = !local;
        assert_eq!(
            cfg.texture_path(tier, dotted),
            Some(match key {
                "Texture00" => "ReplaceableTextures\\Selection\\SelectionCircleSmall",
                "Texture01" => "ReplaceableTextures\\Selection\\SelectionCircleMed",
                "Texture02" => "ReplaceableTextures\\Selection\\SelectionCircleLarge",
                "TextureDotted01" => {
                    "ReplaceableTextures\\Selection\\SelectionCircleMedDotted"
                }
                other => panic!("未备路径查表：{other}"),
            }),
            "unit={unit} 键值=语料生效档"
        );
        // 建站几何：size=全对、origin=半对（0.5 只进 origin）、pos 穿线。
        assert_eq!(e.geometry.size, size, "unit={unit} size=全 {{w,h}}");
        assert_eq!(
            e.geometry.origin,
            [size[0] * 0.5, size[1] * 0.5],
            "unit={unit}"
        );
        assert_eq!(e.pos, [unit as f32, -1.0, 2.0], "unit={unit} pos 穿线");
        // 变体（Dotted=非本地）。
        assert_eq!(
            e.variant,
            if local {
                CircleVariant::Plain
            } else {
                CircleVariant::Dotted
            },
            "unit={unit}"
        );
    }
}

// ===== 5) 执行台 §1 真字节 20 例对拍（K1；摘要＋探针源机械解析） =====

/// 探针 §1 用例装配（`evidence/parsers/probe_e0264c_ev2_emu.py` `cases = []` 段）：
/// `for msc in (…):` 展开随后的 `cases.append((tag,[档表],msc,sy,dotted))`；直
/// append 行按字面。返回 (tag, 档表, sx, sy, dotted)（源序）。
fn probe_tier_cases(src: &str) -> Vec<(String, Vec<f32>, f32, f32, u8)> {
    let start = src.find("cases = []").expect("探针缺 cases = []");
    let end = start
        + src[start..]
            .find("\n    scales =")
            .expect("探针 §1 用例段未闭合");
    let body = &src[start..end];
    let mut out = Vec::new();
    let mut msc_loop: Option<Vec<f32>> = None;
    for line in body.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("for msc in (") {
            let vals = rest.split(')').next().expect("for msc 元组未闭合");
            msc_loop = Some(
                vals.split(',')
                    .filter_map(|v| v.trim().parse::<f32>().ok())
                    .collect(),
            );
            continue;
        }
        let Some(rest) = t.strip_prefix("cases.append((") else {
            continue;
        };
        let inner = rest.split("))").next().expect("append 元组未闭合");
        let tag = inner
            .split(',')
            .next()
            .unwrap()
            .trim()
            .trim_matches('"')
            .to_string();
        let lb = inner.find('[').expect("append 缺档表");
        let rb = inner.find(']').expect("档表未闭合");
        let table: Vec<f32> = inner[lb + 1..rb]
            .split(',')
            .filter_map(|v| v.trim().parse::<f32>().ok())
            .collect();
        let tail: Vec<&str> = inner[rb + 1..]
            .split(',')
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .collect();
        assert_eq!(tail.len(), 3, "append 尾段形异常：{inner}");
        let dotted: u8 = tail[2].parse().expect("dotted 非数");
        let sy: f32 = tail[1].parse().expect("sy 非数");
        if tail[0] == "msc" {
            for m in msc_loop.as_ref().expect("append(msc) 前无 for msc") {
                out.push((tag.clone(), table.clone(), *m, sy, dotted));
            }
        } else {
            out.push((tag, table, tail[0].parse().expect("sx 非数"), sy, dotted));
        }
    }
    out
}

/// emu §1 定向行（`TAG m=M n=N dotted=D → 档=T 纹理键=KEY`；源序）。
fn emu_tier_rows(emu: &str) -> Vec<(String, f32, i32, u8, i32, String)> {
    emu.lines()
        .filter(|l| l.contains("→ 档="))
        .map(|l| {
            let t = l.trim();
            let tag = t.split(" m=").next().unwrap().to_string();
            let m: f32 = t
                .split("m=")
                .nth(1)
                .unwrap()
                .split(' ')
                .next()
                .unwrap()
                .parse()
                .expect("行 m 非数");
            let n: i32 = t
                .split("n=")
                .nth(1)
                .unwrap()
                .split(' ')
                .next()
                .unwrap()
                .parse()
                .expect("行 n 非数");
            let dotted: u8 = t
                .split("dotted=")
                .nth(1)
                .unwrap()
                .split(' ')
                .next()
                .unwrap()
                .parse()
                .expect("行 dotted 非数");
            let tier: i32 = t
                .split("档=")
                .nth(1)
                .unwrap()
                .split(' ')
                .next()
                .unwrap()
                .parse()
                .expect("行档非数");
            let key = t.split("纹理键=").nth(1).unwrap().to_string();
            (tag, m, n, dotted, tier, key)
        })
        .collect()
}

/// 执行台 §1 20 例（FUN_6f703a70 真字节）＝产品 `tier_chain`/`texture_key` 逐例
/// 对拍：档表/坐标自探针源机械解析（含档数 0→−1、Texture-1、等值边界、轴向）、
/// 期望自摘要逐行机械解析；计数行交叉核（PASS N 例==行数==用例数）。
#[test]
fn emu_section1_true_byte_tier_vectors() {
    let emu = load_pinned(EMU_SUMMARY, EMU_SUMMARY_SHA256);
    let probe_src = std::fs::read_to_string(repo_root().join(EMU_PROBE)).expect("read probe emu");
    // 权威计数行（`[PASS] 20 例真字节＝模型（档位＋纹理键逐例）`）。
    let pass_line = emu
        .lines()
        .find(|l| l.contains("例真字节＝模型"))
        .expect("摘要缺 §1 计数行");
    let want_count: usize = pass_line
        .split("[PASS] ")
        .nth(1)
        .unwrap()
        .split(' ')
        .next()
        .unwrap()
        .parse()
        .expect("计数行非数");
    let cases = probe_tier_cases(&probe_src);
    let rows = emu_tier_rows(&emu);
    assert_eq!(want_count, 20, "K1 权威计数");
    assert_eq!(cases.len(), want_count, "探针用例装配数");
    assert_eq!(rows.len(), want_count, "摘要定向行数");
    for ((tag, table, sx, sy, dotted), (rtag, m, n, rdotted, tier, key)) in cases.iter().zip(&rows)
    {
        assert_eq!(tag, rtag, "用例/行 tag 错位");
        assert_eq!(table.len() as i32, *n, "{tag} 档数");
        let want_m = if sx > sy { *sx } else { *sy };
        assert_eq!(want_m, *m, "{tag} 摘要 m=max(sx,sy)");
        assert_eq!(*rdotted, *dotted, "{tag} dotted");
        let profile = ShapeProfile {
            num_sizes: table.len() as i32,
            sizes: table,
        };
        let c = tier_chain(*sx, *sy, &profile);
        assert_eq!(c.tier, *tier, "{tag} sx={sx} sy={sy}");
        assert_eq!(texture_key(c.tier, *dotted != 0), *key, "{tag}");
    }
}

// ===== 3) 叠层池提交：生命周期→0xa0 选圈类槽（SELPOOL-W 2026-12-07；E-0264 面①×E-0300
// 增补（SPLAT-EV）A 建站契约消费——契约见 render/selection_circle/pool.rs 模块头） =====

/// 语料形配置（增补二 Q2 键值：NumSizes=3／Size00=100／Size01=300／Size02 缺席；
/// 纹理路径 SelectionCircle{Small,Med,Large}{,Dotted}）。
fn corpus_config() -> SelectionCircleConfig {
    let mut config = SelectionCircleConfig::default();
    config.num_sizes = 3;
    config.size_values = vec![(0, 100.0), (1, 300.0)];
    config.sizes = vec![100.0, 300.0, 0.0];
    for (i, name) in ["Small", "Med", "Large"].iter().enumerate() {
        config.textures.push((
            i as i32,
            format!("ReplaceableTextures\\Selection\\SelectionCircle{name}"),
        ));
        config.textures_dotted.push((
            i as i32,
            format!("ReplaceableTextures\\Selection\\SelectionCircle{name}Dotted"),
        ));
    }
    // `ImageWalkableZOffset`＝15.0（E-0264 增补二 Q2 生效链读数；贴地恒高值来源）。
    config.image_walkable_z_offset = 15.0;
    config
}

/// 关系色显式 dword（FUN_6f02a260 打包出参面——**位序沿留**，任意显式值不暗示打包）。
const COLORS: RelationColors = RelationColors {
    friend: 0x0A11_2201,
    neutral: 0x0102_0304,
    enemy: 0x0506_0708,
};

/// 池用 ShowInput（分档面＝config 派生 ShapeProfile——借用生存期由调用侧保证）。
fn pool_input<'c>(
    local: bool,
    color: CircleColor,
    profile: war3::render::selection_circle::ShapeProfile<'c>,
) -> ShowInput<'c> {
    ShowInput {
        gate_29c: true,
        gate_30e9a0_zero: true,
        friend_fallback_gate_18: false,
        local,
        color,
        size: [100.0, 100.0],
        pos: [0.0, 0.0, 0.0],
        profile,
    }
}

/// 池生命周期：选中建槽／重复选中幂等／取消选择关联保留／再选中不重建（引擎
/// unit+0x48==−1 门镜像）／释放 remove＋槽立复用。
#[test]
fn pool_submit_lifecycle_select_reselect_deselect() {
    let config = corpus_config();
    let profile = config.shape_profile();
    let mut circles = SelectionCircles::new();
    let mut pool = SelectionCirclePool::new();
    let mut reg = FallbackRegistry::new();
    let calls: std::cell::RefCell<Vec<(String, u32)>> = std::cell::RefCell::new(Vec::new());
    let mut install = |file: &str, image_type: u32| -> Option<TextureKey> {
        calls.borrow_mut().push((file.to_string(), image_type));
        Some(TextureKey::Path(file.to_string()))
    };

    // 选中：两单位入圈（1=本地 Plain／2=非本地 Dotted）→建槽 class 1、终态旗 0xb（+bit8）、
    // 首上色＝ColorNeutral（FUN_6f02a260——增补四 A 定谳；零脏位）。
    let a = SelectionSnapshot::from_members(&[SelectionMember(1), SelectionMember(2)]);
    pool.sync_selection(
        &mut reg,
        &mut circles,
        &a,
        |u| {
            pool_input(
                u == 1,
                if u == 1 {
                    CircleColor::Enemy
                } else {
                    CircleColor::Neutral
                },
                profile,
            )
        },
        |_| false,
        &config,
        &COLORS,
        &mut install,
    );
    assert_eq!(circles.units(), vec![1, 2]);
    assert_eq!(pool.slot_of(1), Some(0));
    assert_eq!(pool.slot_of(2), Some(1));
    assert_eq!(calls.borrow().len(), 2);
    assert_eq!(
        calls.borrow()[0],
        (
            "ReplaceableTextures\\Selection\\SelectionCircleMed".to_string(),
            CLASS_SELECTION_CIRCLE
        ),
        "m=100：Size00=100 不超（等值不取档）→Size01=300 档 1=Med；imageType=1 硬编码"
    );
    assert_eq!(
        calls.borrow()[1].0,
        "ReplaceableTextures\\Selection\\SelectionCircleMedDotted"
    );
    let s0 = reg.slot(0).unwrap();
    assert_eq!(
        s0.flags, CREATE_FLAGS,
        "Plain：终态恰 0xb（呈色/Dotted 零脏位不增旗）"
    );
    assert_eq!(s0.color, COLORS.neutral, "建圈支首上色＝ColorNeutral");
    let s1 = reg.slot(1).unwrap();
    assert_eq!(
        s1.flags,
        CREATE_FLAGS | SLOT_DOTTED,
        "Dotted：bit8 置（零脏位）"
    );
    assert_eq!(s1.color, COLORS.neutral);

    // 重复选中（同快照再同步）：presenter 幂等＋池幂等——零新调用、零新槽。
    pool.sync_selection(
        &mut reg,
        &mut circles,
        &a,
        |u| pool_input(u == 1, CircleColor::Enemy, profile),
        |_| false,
        &config,
        &COLORS,
        &mut install,
    );
    assert_eq!(calls.borrow().len(), 2, "重复选中零新装纹理");
    assert_eq!(reg.count(), 2);
    assert_eq!(circles.journal.len(), 2, "presenter 幂等（无新建圈）");

    // 取消选择（仅剩 2）：presenter 隐藏 unit1；引擎取消支＝只清槽 bit1（FUN_6f76f910
    // 旗=0→and ~2；增补四 A 定谳），关联/槽号保留、bit2/bit3 不动。
    let b = SelectionSnapshot::from_members(&[SelectionMember(2)]);
    pool.sync_selection(
        &mut reg,
        &mut circles,
        &b,
        |u| pool_input(u == 1, CircleColor::Enemy, profile),
        |_| false,
        &config,
        &COLORS,
        &mut install,
    );
    assert_eq!(circles.units(), vec![2]);
    assert_eq!(pool.slot_of(1), Some(0), "隐藏≠释放：关联保留");
    assert_eq!(
        reg.slot(0).unwrap().flags,
        CREATE_FLAGS & !SLOT_SHOWN,
        "取消选择只清 bit1（0xb→0x9），零脏位"
    );
    assert_eq!(calls.borrow().len(), 2);

    // 再选中 unit1：presenter 重建在册（新建圈 journal），池关联在→不重建（引擎
    // handle≠−1 门镜像）——零新槽；重检支 `vt+0x188()` 未命中→ColorNeutral 再上色＋
    // bit1 置（0x9→0xb，增补四 A/C）。
    let c = SelectionSnapshot::from_members(&[SelectionMember(1), SelectionMember(2)]);
    pool.sync_selection(
        &mut reg,
        &mut circles,
        &c,
        |u| pool_input(u == 1, CircleColor::Enemy, profile),
        |_| false,
        &config,
        &COLORS,
        &mut install,
    );
    assert_eq!(circles.units(), vec![1, 2]);
    assert!(circles
        .journal
        .iter()
        .any(|op| matches!(op, CircleOp::Created(e) if e.unit == 1)));
    assert_eq!(calls.borrow().len(), 2, "关联在＝不重建（引擎幂等位）");
    assert_eq!(
        reg.slot(0).unwrap().flags,
        CREATE_FLAGS,
        "重检未命中→bit1 复置（0x9→0xb）"
    );
    assert_eq!(reg.slot(0).unwrap().color, COLORS.neutral);

    // 释放（FUN_6f736750 remove：清 bit0＋关联删除）→槽立复用（bit0 空槽扫描）。
    let gone = pool.release(&mut reg, 1).expect("关联在→释放");
    assert_eq!(gone.flags & 1, 0, "remove 清 bit0");
    assert_eq!(pool.slot_of(1), None);
    assert!(reg.slot(0).is_none());
    assert_eq!(reg.count(), 2, "remove 不压表");
    assert!(pool.release(&mut reg, 1).is_none(), "无关联返 None");
    // 再建：bit0 空槽扫描复用 idx 0。
    pool.sync_selection(
        &mut reg,
        &mut circles,
        &c,
        |u| pool_input(u == 1, CircleColor::Friend, profile),
        |_| false,
        &config,
        &COLORS,
        &mut install,
    );
    assert_eq!(pool.slot_of(1), Some(0), "空槽复用");
    assert_eq!(calls.borrow().len(), 3);
    assert_eq!(
        reg.slot(0).unwrap().color,
        COLORS.neutral,
        "重建走建圈支首上色 ColorNeutral（t3/增补四 A；关系色属三圈管理器轨道）"
    );
    assert_eq!(FN_REMOVE_SLOT, 0x6f73_6750);
}

/// SELVIS-EV 验收 V1–V3（e0264.md 增补四 F）：V1＝0x0b→0x09→0x0b、原槽号不变、
/// 重检命中零动作；V2＝释放删关联＋槽号复用；V3＝无效槽/未关联/装载败零副作用
/// （无错写、无悬空关联、无越界）。
#[test]
fn pool_selvis_v1_v2_v3_lifecycle() {
    let config = corpus_config();
    let profile = config.shape_profile();
    let mut circles = SelectionCircles::new();
    let mut pool = SelectionCirclePool::new();
    let mut reg = FallbackRegistry::new();
    let installs = std::cell::Cell::new(0usize);
    let mut install = |file: &str, _t: u32| -> Option<TextureKey> {
        installs.set(installs.get() + 1);
        Some(TextureKey::Path(file.to_string()))
    };
    let one = SelectionSnapshot::from_members(&[SelectionMember(1)]);
    let none = SelectionSnapshot::from_members(&[]);

    // —— V1：新选建圈 0xb → 取消 0x09（关联/槽号保留）→ 重检命中零动作 →
    // 未命中复置 0xb。
    pool.sync_selection(
        &mut reg,
        &mut circles,
        &one,
        |_| pool_input(true, CircleColor::Friend, profile),
        |_| false,
        &config,
        &COLORS,
        &mut install,
    );
    assert_eq!(pool.slot_of(1), Some(0));
    assert_eq!(reg.slot(0).unwrap().flags, CREATE_FLAGS);
    assert_eq!(installs.get(), 1);

    // 呈色探针（证明命中门不重上色）；预清走查器已消费的 bit3（零脏位观测常态）。
    assert!(pool.recolor(&mut reg, 1, 0x00C0_FFEE));
    reg.slot_mut(0).unwrap().flags &= !SLOT_MARKED;

    pool.sync_selection(
        &mut reg,
        &mut circles,
        &none,
        |_| pool_input(true, CircleColor::Friend, profile),
        |_| false,
        &config,
        &COLORS,
        &mut install,
    );
    assert_eq!(pool.slot_of(1), Some(0), "取消选择保留关联");
    let s = reg.slot(0).unwrap();
    assert_eq!(s.flags, SLOT_ACTIVE, "0xb→0x9 清 bit1；不置 bit3（零脏位）");
    assert_eq!(s.color, 0x00C0_FFEE, "隐藏不动色");
    assert_eq!(installs.get(), 1, "取消不重建");

    pool.sync_selection(
        &mut reg,
        &mut circles,
        &one,
        |_| pool_input(true, CircleColor::Enemy, profile),
        |_| true,
        &config,
        &COLORS,
        &mut install,
    );
    let s = reg.slot(0).unwrap();
    assert_eq!(s.flags, SLOT_ACTIVE, "命中→零动作（bit1 维持现值 0）");
    assert_eq!(s.color, 0x00C0_FFEE, "命中→不重上色");
    assert_eq!(installs.get(), 1);
    assert_eq!(pool.slot_of(1), Some(0), "原槽号不变");
    assert_eq!(s.flags & SLOT_VISIBLE, 0, "显隐不触 bit2（走查器轨道）");

    // 未命中：ColorNeutral 再上色＋bit1 复置（0x9→0xb 语义）；仍不重建。
    pool.sync_selection(
        &mut reg,
        &mut circles,
        &one,
        |_| pool_input(true, CircleColor::Enemy, profile),
        |_| false,
        &config,
        &COLORS,
        &mut install,
    );
    let s = reg.slot(0).unwrap();
    assert_eq!(s.flags, SLOT_ACTIVE | SLOT_SHOWN, "未命中→bit1 复置");
    assert_eq!(s.color, COLORS.neutral, "未命中→ColorNeutral 再上色");
    assert_eq!(installs.get(), 1);

    // 门败（FUN_6f30e9a0()≠0）：取消不隐藏（整支跳过）。
    pool.sync_selection(
        &mut reg,
        &mut circles,
        &none,
        |_| ShowInput {
            gate_30e9a0_zero: false,
            ..pool_input(true, CircleColor::Friend, profile)
        },
        |_| false,
        &config,
        &COLORS,
        &mut install,
    );
    assert_eq!(
        reg.slot(0).unwrap().flags,
        SLOT_ACTIVE | SLOT_SHOWN,
        "门败→取消支不跑、bit1 保留"
    );

    // —— V2：释放删关联＋槽号复用。
    assert_eq!(pool.release(&mut reg, 1).map(|s| s.flags & 1), Some(0));
    assert_eq!(pool.slot_of(1), None);
    assert!(reg.slot(0).is_none());
    pool.sync_selection(
        &mut reg,
        &mut circles,
        &one,
        |_| pool_input(true, CircleColor::Friend, profile),
        |_| false,
        &config,
        &COLORS,
        &mut install,
    );
    assert_eq!(pool.slot_of(1), Some(0), "槽号复用（bit0 空槽扫描）");
    assert_eq!(installs.get(), 2, "释放后重建＝重新安装纹理");
    assert_eq!(reg.slot(0).unwrap().flags, CREATE_FLAGS);

    // —— V3：无效槽/未关联/装载败——零错写、零悬空关联、零越界。
    // (a) 未关联 set_shown：false 零动作（native ShowImage cmp −1 守卫镜像）。
    assert!(!pool.set_shown(&mut reg, 42, true));
    assert_eq!(pool.slot_of(42), None);
    // (b) 关联槽被外部移除（悬空）→ set_shown 摘关联返 false、无写入、不 panic。
    assert!(reg.remove(0).is_some());
    assert!(!pool.set_shown(&mut reg, 1, true), "缺号＝零动作");
    assert_eq!(pool.slot_of(1), None, "悬空关联摘下");
    // (c) 装载败：不建槽、不关联、set_shown 零动作（槽立复用形＝bit0 未置）。
    let entry = circles
        .show(7, &pool_input(true, CircleColor::Neutral, profile))
        .unwrap();
    let mut fail = |_f: &str, _t: u32| -> Option<TextureKey> { None };
    assert_eq!(
        pool.submit(&mut reg, &config, &entry, &COLORS, &mut fail),
        None
    );
    assert_eq!(pool.slot_of(7), None);
    assert!(!pool.set_shown(&mut reg, 7, false));
    assert_eq!(
        reg.slot(0).unwrap().flags & SLOT_ACTIVE,
        0,
        "败槽 bit0 未置"
    );
}

/// 池失败面与零脏位：纹理装载失败（槽立复用形）／纹理键未命中（不触安装）／
/// recolor·set_dotted 零脏位（S8 位义）。
#[test]
fn pool_submit_fail_and_zero_dirty_updates() {
    let config = corpus_config();
    let profile = config.shape_profile();
    let mut circles = SelectionCircles::new();
    let mut pool = SelectionCirclePool::new();
    let mut reg = FallbackRegistry::new();

    // 锚常量（raw job f＋S8＋增补十一 F.3）。
    assert_eq!(
        war3::render::selection_circle::pool::FN_COLOR_SHELL,
        0x6f76_f510
    );
    assert_eq!(
        war3::render::selection_circle::pool::FN_COLOR_SETTER,
        0x6f73_c7c0
    );
    assert_eq!(
        war3::render::selection_circle::pool::FN_DOTTED_SETTER,
        0x6f73_c830
    );
    assert_eq!(
        war3::render::selection_circle::pool::FN_SHELL_HIDE,
        0x6f76_f910
    );
    assert_eq!(
        war3::render::selection_circle::pool::FN_HIDE_RENDER,
        0x6f73_ddc0
    );
    // 增补四（SELVIS-EV）新锚：ShowImage native／vt+0x188 选表查询／基类析构释放站。
    assert_eq!(
        war3::render::selection_circle::pool::FN_SHOW_IMAGE,
        0x6f1f_7e00
    );
    assert_eq!(
        war3::render::selection_circle::pool::FN_SLOT_MEMBERSHIP,
        0x6f66_e9c0
    );
    assert_eq!(
        war3::render::selection_circle::pool::FN_BASE_DTOR,
        0x6f63_7140
    );
    assert_eq!(
        war3::render::selection_circle::pool::FN_REMOVE_SHELL,
        0x6f76_eff0
    );

    // ①纹理装载失败（install None＝FUN_6f73ca20 装载败）：无关联、槽 inactive 立复用形
    // （A 节③：bit0 未置——旗=ctor 2）。
    let mut fail = |_file: &str, _t: u32| -> Option<TextureKey> { None };
    let entry = circles
        .show(1, &pool_input(true, CircleColor::Neutral, profile))
        .unwrap();
    assert_eq!(
        pool.submit(&mut reg, &config, &entry, &COLORS, &mut fail),
        None
    );
    assert_eq!(pool.slot_of(1), None);
    assert_eq!(reg.count(), 1);
    assert_eq!(
        reg.slot(0).unwrap().flags,
        SLOT_SHOWN,
        "败→bit0/3/8 未置＝立复用形"
    );
    // 复用：成功 submit 扫 bit0==0 槽——同 idx 0。
    let mut ok =
        |file: &str, _t: u32| -> Option<TextureKey> { Some(TextureKey::Path(file.to_string())) };
    assert_eq!(
        pool.submit(&mut reg, &config, &entry, &COLORS, &mut ok),
        Some(0),
        "槽立复用"
    );

    // ②纹理键未命中（texture_path None＝FUN_6f18afb0 返 0 不安装）：不建槽、install 不被调。
    let mut sparse = corpus_config();
    sparse.textures.retain(|(i, _)| *i == 0);
    sparse.textures_dotted.clear();
    let mut probes: usize = 0;
    let mut counting = |file: &str, _t: u32| -> Option<TextureKey> {
        probes += 1;
        Some(TextureKey::Path(file.to_string()))
    };
    let entry_hi = circles
        .show(3, &pool_input(true, CircleColor::Neutral, profile))
        .unwrap();
    assert_eq!(
        entry_hi.shape.tier, 1,
        "m=100：Size00=100 等值不取档→Size01=300 档 1"
    );
    assert_eq!(
        pool.submit(&mut reg, &sparse, &entry_hi, &COLORS, &mut counting),
        None
    );
    assert_eq!(probes, 0, "键未命中＝安装面不被触（不建槽）");
    assert_eq!(pool.slot_of(3), None);

    // ③recolor 零脏位（FUN_6f73c7c0：[slot+0x48]=色，flags 不动）：预清脏位后更新，
    // 脏位保持 0。
    reg.slot_mut(0).unwrap().flags &= !SLOT_MARKED;
    assert!(pool.recolor(&mut reg, 1, 0xDEAD_BEEF));
    let s = reg.slot(0).unwrap();
    assert_eq!(s.color, 0xDEAD_BEEF);
    assert_eq!(s.flags, CREATE_FLAGS & !SLOT_MARKED, "呈色零脏位");
    assert!(!pool.recolor(&mut reg, 99, 1), "无关联返 false");

    // ④set_dotted 零脏位（FUN_6f73c830：bit8 置/清，flags 余位不动）。
    assert!(pool.set_dotted(&mut reg, 1, true));
    assert_eq!(
        reg.slot(0).unwrap().flags,
        (CREATE_FLAGS & !SLOT_MARKED) | SLOT_DOTTED
    );
    assert!(pool.set_dotted(&mut reg, 1, false));
    assert_eq!(
        reg.slot(0).unwrap().flags,
        CREATE_FLAGS & !SLOT_MARKED,
        "清臂零脏位（U-SP5：更新时机沿留）"
    );
    assert!(!pool.set_dotted(&mut reg, 99, true));
    assert_eq!(SLOT_SHOWN, 2);
}

// ===== SELREFRESH-W：每帧站 FUN_6f637730 消费（2026-12-08；E-0264 增补三 B／四 D＋E-0313 S8）=====

/// 探针网格（16×16、原点 (−1024,−1024)、全零高/特殊/水位、法线 (0,0,1)）。
fn refresh_grid() -> TerrainGrid {
    let (cols, rows) = (16u32, 16u32);
    let mut corners = Vec::with_capacity(((cols + 1) * (rows + 1)) as usize);
    for _ in 0..=(rows * (cols + 1) + cols) {
        corners.push(TerrainCorner {
            height: 0.0,
            water_bits: 0,
            special: 0,
            normal: [0.0, 0.0, 1.0],
        });
    }
    TerrainGrid {
        cols,
        rows,
        x_min: -1024.0,
        y_min: -1024.0,
        corners,
    }
}

/// V1/V2＋锚：可走→bit4 置、恒高=ImageWalkableZOffset、位置写、|8；不可走→bit4 清、恒高 0。
/// 字节钉：`FUN_6f73c7e0`（`or/and [槽+4],0x10`、`[槽+8]`、`or [槽+4],8`）＋`FUN_6f637730`
/// 逐柄站序（raw 反编译体 0x6f6377a7/0x6f6377c7）。
#[test]
fn pool_refresh_frame_walkable_flag_and_offset() {
    let config = corpus_config();
    let profile = config.shape_profile();
    let mut circles = SelectionCircles::new();
    let mut pool = SelectionCirclePool::new();
    let mut reg = FallbackRegistry::new();
    let mut install =
        |file: &str, _t: u32| -> Option<TextureKey> { Some(TextureKey::Path(file.to_string())) };
    let entry = circles
        .show(1, &pool_input(true, CircleColor::Neutral, profile))
        .unwrap();
    assert_eq!(
        pool.submit(&mut reg, &config, &entry, &COLORS, &mut install),
        Some(0)
    );
    // 预清建站脏位（走查器消费后的常态位形）。
    reg.slot_mut(0).unwrap().flags &= !SLOT_MARKED;

    assert_eq!(FN_PER_FRAME_REFRESH, 0x6f63_7730);
    assert_eq!(FN_WALK_QUERY, 0x6f66_6ce0);
    assert_eq!(FN_CONST_HEIGHT_SHELL, 0x6f76_f520);
    assert_eq!(FN_CONST_HEIGHT_SETTER, 0x6f73_c7e0);
    assert_eq!(FN_POSITION_SHELL, 0x6f76_f540);
    assert_eq!(FN_HANDLE_RESOLVE, 0x6f77_1060);

    // V1 可走：旗=1→bit4 置、[+8]=15、|8；位置无条件写。
    let out = pool
        .refresh_frame(
            &mut reg,
            &config,
            1,
            &FrameRefreshInput {
                walkable: true,
                pos: [10.0, 10.0, 50.0],
                pulse_takeover_4c: false,
            },
        )
        .unwrap();
    assert_eq!(
        out,
        FrameRefresh {
            const_height_written: true,
            z_offset: Some(15.0),
            position_written: true,
        }
    );
    let s = reg.slot(0).unwrap();
    assert_eq!(
        s.flags,
        SLOT_ACTIVE | SLOT_SHOWN | SLOT_CONST_HEIGHT | SLOT_MARKED
    );
    assert_eq!(s.const_height, 15.0);
    assert_eq!(s.pos, [10.0, 10.0, 50.0]);

    // V2 不可走：旗=0→bit4 清（and ~0x10）、[+8]=0；位置照写。
    let out = pool
        .refresh_frame(
            &mut reg,
            &config,
            1,
            &FrameRefreshInput {
                walkable: false,
                pos: [20.0, 20.0, 40.0],
                pulse_takeover_4c: false,
            },
        )
        .unwrap();
    assert_eq!(
        out,
        FrameRefresh {
            const_height_written: true,
            z_offset: Some(0.0),
            position_written: true,
        }
    );
    let s = reg.slot(0).unwrap();
    assert_eq!(s.flags, SLOT_ACTIVE | SLOT_SHOWN | SLOT_MARKED);
    assert_eq!(s.const_height, 0.0);
    assert_eq!(s.pos, [20.0, 20.0, 40.0]);
}

/// V3/V4：脉冲接管跳过恒高写（bit4/恒高保留）＋位置照写；逐帧位移＋脏位消费；
/// 恒高与 class 1 的 3.0 顶点抬升分离（填充体 `Z_TABLE[1]` 另加）。
#[test]
fn pool_refresh_frame_takeover_and_dirty_consumption() {
    let config = corpus_config();
    let profile = config.shape_profile();
    let mut circles = SelectionCircles::new();
    let mut pool = SelectionCirclePool::new();
    let mut reg = FallbackRegistry::new();
    let mut install =
        |file: &str, _t: u32| -> Option<TextureKey> { Some(TextureKey::Path(file.to_string())) };
    let entry = circles
        .show(1, &pool_input(true, CircleColor::Neutral, profile))
        .unwrap();
    assert_eq!(
        pool.submit(&mut reg, &config, &entry, &COLORS, &mut install),
        Some(0)
    );

    // 建站几何：size 100×100→`subdiv=2−trunc(100×−0.0078125)`=2（9 顶点）、origin 50×50。
    let s = reg.slot(0).unwrap();
    assert_eq!(s.vertex_count, 9);
    assert_eq!(s.subdiv_xy, [2, 2]);

    let grid = refresh_grid();
    // E-0300 增补十五 §D.1 勘误同步：ColorInputs 退役虚假 chain_edx，正名为 shadow_image_color。
    let ci = vertex_color::ColorInputs {
        shadow_image_color: 0xff80_8080,
        fog_at: &|_| 0,
        water_lut_at: &|_| 0,
    };
    let inputs = walk::WalkInputs {
        view: SplatView {
            x0: -2000.0,
            y0: -2000.0,
            x1: 2000.0,
            y1: 2000.0,
        },
        grid: &grid,
        water_level: None,
        color: ci,
        block_visible: &|_| true,
        frustum: &|_| true,
    };

    // V4a 第 1 帧可走：z=50+15+3.0（class 1）=68；走查器消费 bit3、置 bit2。
    pool.refresh_frame(
        &mut reg,
        &config,
        1,
        &FrameRefreshInput {
            walkable: true,
            pos: [10.0, 10.0, 50.0],
            pulse_takeover_4c: false,
        },
    );
    walk::refresh(&mut reg, &inputs);
    let s = reg.slot(0).unwrap();
    assert_eq!(s.flags & SLOT_MARKED, 0, "走查器消费脏位");
    assert_eq!(s.flags & SLOT_VISIBLE, SLOT_VISIBLE);
    assert_eq!(s.positions[0], [-128.0, -128.0, 68.0]);
    assert_eq!(s.positions[8], [128.0, 128.0, 68.0]);
    assert_eq!((s.bounds.zmin, s.bounds.zmax), (68.0, 68.0));

    // V3 脉冲接管（unit+0x4c≠0）：恒高写跳过、bit4/15.0 保留，位置照写；填充 60+15+3。
    let out = pool
        .refresh_frame(
            &mut reg,
            &config,
            1,
            &FrameRefreshInput {
                walkable: false,
                pos: [40.0, 40.0, 60.0],
                pulse_takeover_4c: true,
            },
        )
        .unwrap();
    assert_eq!(
        out,
        FrameRefresh {
            const_height_written: false,
            z_offset: None,
            position_written: true,
        }
    );
    let s = reg.slot(0).unwrap();
    assert_eq!(
        s.flags & SLOT_CONST_HEIGHT,
        SLOT_CONST_HEIGHT,
        "接管不触 bit4"
    );
    assert_eq!(s.const_height, 15.0, "接管保留脉冲 z");
    assert_eq!(s.pos, [40.0, 40.0, 60.0]);
    assert_eq!(s.flags & SLOT_MARKED, SLOT_MARKED);
    walk::refresh(&mut reg, &inputs);
    assert_eq!(reg.slot(0).unwrap().positions[0][2], 78.0, "60+15+3");

    // V4b 次帧不可走（未接管）：bit4 清、恒高 0；非恒高支 z=采样高 0＋Z_TABLE[1]=3.0
    // （pos.z 只在恒高支参与——填充体分支位义）；xy 随 pos 位移（[70,70]→格 8＝原点 x0=0）。
    pool.refresh_frame(
        &mut reg,
        &config,
        1,
        &FrameRefreshInput {
            walkable: false,
            pos: [70.0, 70.0, 20.0],
            pulse_takeover_4c: false,
        },
    );
    walk::refresh(&mut reg, &inputs);
    let s = reg.slot(0).unwrap();
    assert_eq!(s.flags & SLOT_CONST_HEIGHT, 0);
    assert_eq!(s.const_height, 0.0);
    assert_eq!(
        s.positions[0],
        [0.0, 0.0, 3.0],
        "20+0+3 不成立：pos.z 仅恒高支"
    );
    assert_eq!(s.flags & SLOT_MARKED, 0);
}

/// V5：未关联＝双柄 −1 门（None）；悬空关联摘除零写；setter 槽空零写。
#[test]
fn pool_refresh_frame_invalid_and_dangling() {
    let config = corpus_config();
    let profile = config.shape_profile();
    let mut circles = SelectionCircles::new();
    let mut pool = SelectionCirclePool::new();
    let mut reg = FallbackRegistry::new();
    let input = FrameRefreshInput {
        walkable: true,
        pos: [1.0, 2.0, 3.0],
        pulse_takeover_4c: false,
    };

    // 未关联：双柄均 −1→零动作。
    assert!(pool.refresh_frame(&mut reg, &config, 42, &input).is_none());
    assert!(!reg.set_constant_height(0, true, 15.0));
    assert!(!reg.set_position(0, [1.0, 2.0, 3.0]));

    // 建槽后直拆槽（不经 release）：关联悬空→刷新摘关联零写返 None（OOB 边界面不镜像）。
    let mut install =
        |file: &str, _t: u32| -> Option<TextureKey> { Some(TextureKey::Path(file.to_string())) };
    let entry = circles
        .show(1, &pool_input(true, CircleColor::Neutral, profile))
        .unwrap();
    assert_eq!(
        pool.submit(&mut reg, &config, &entry, &COLORS, &mut install),
        Some(0)
    );
    assert!(reg.remove(0).is_some());
    assert!(pool.refresh_frame(&mut reg, &config, 1, &input).is_none());
    assert_eq!(pool.slot_of(1), None, "悬空关联摘除");
}
