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

#![allow(dead_code)]

use std::path::Path;

use war3::game_input::selection::{SelectionMember, SelectionSnapshot};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::selection_circle::{
    shape_for, CircleColor, CircleOp, CircleVariant, SelectionCircles, ShapeProfile, ShowInput,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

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
        scale: [100.0, 100.0],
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
        scale: [30.0, 30.0],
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
        scale: [10.0, 10.0],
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
