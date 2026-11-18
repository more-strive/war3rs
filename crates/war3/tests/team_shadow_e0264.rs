//! E-0264 残面消费 e2e（对局纵深驱动窗 w25 R3，纯消费零新 job）：
//! 面③ 队色总装体+面④ 单位影子域+面② 血条语料锚。
//!
//! - 面③：`FUN_6f335e90` 三数组 16 全谱（`%s%02u` 拼名）+皮肤基名覆写
//!   +装载分流（TeamColors 族=非纹理）+三关系色键；语料=模块派生
//!   `corpus_paths()` 32 件全谱在档（探针 G 组同锚）。
//! - 面④：unitshadows 偏好=渲染 ctx+0x970 位 0x100 双支（or/and 字节
//!   钉）+影态 unit+0x25c 哨兵族（-4/-1/-3·-2/>=0）+复位域表+清除支；
//!   语料=影子族 85 件计数（探针 D/G 组同锚）。
//! - 面②：HPBarConsole/ManaBarConsole 9+9 语料钉值（偏好域→+0x1d8
//!   写面已由 prefs apply 0x2b 消费——本测只钉语料锚）。

#![allow(dead_code)]

use std::path::Path;

use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::team_colors::{
    assemble, corpus_paths, SkinBases, TeamColorFamily, TEAM_COLOR_COUNT,
};
use war3::render::unit_shadow::{
    apply_unitshadows_pref, ShadowLifecycle, ShadowState, CTX_UNIT_SHADOWS_BIT,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// war3.mpq (listfile) 全文本（语料缺席=None——skip 门）。
fn war3_listfile() -> Option<String> {
    let p = Path::new(CORPUS).join("war3.mpq");
    if !p.exists() {
        eprintln!("SKIP_ENV: 语料缺席：{}", CORPUS);
        return None;
    }
    let mut arch = Archive::open(&p).ok()?;
    let crypt = CryptTable::new();
    let list = arch.read_file(&crypt, b"(listfile)").ok()?;
    Some(String::from_utf8_lossy(&list).replace("\r\n", "\n"))
}

/// war3.mpq 按名取件长度（在档性——tga_e0046 同配方）。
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

// ===== 1) 面③ 队色总装 =====

/// 默认基名三数组：`%s%02u` 拼名 16 全谱+装载分流+关系色键。
#[test]
fn team_color_assembly_defaults() {
    let asm = assemble(&SkinBases::default_skin());
    assert_eq!(asm.team_color.len(), TEAM_COLOR_COUNT);
    assert_eq!(asm.team_color[0], "TeamColor00");
    assert_eq!(asm.team_color[15], "TeamColor15");
    assert_eq!(asm.team_glow[7], "TeamGlow07");
    assert_eq!(asm.team_colors[15], "TeamColors15");
    // 装载分流：TeamColors=非纹理族（FUN_6f6f0640）。
    assert!(TeamColorFamily::TeamColor.is_texture());
    assert!(TeamColorFamily::TeamGlow.is_texture());
    assert!(!TeamColorFamily::TeamColors.is_texture());
    // 三关系色键序（FUN_6f02a260 实参——与 selection_circle 关系色同源）。
    assert_eq!(
        war3::render::team_colors::RELATION_COLOR_KEYS,
        ["ColorFriend", "ColorNeutral", "ColorEnemy"]
    );
}

/// 皮肤基名覆写（CustomSkin 偏好→FUN_6f324ad0(i) 供给面）。
#[test]
fn team_color_skin_override() {
    let skin = SkinBases {
        team_color: Some("CustomTC".into()),
        ..SkinBases::default_skin()
    };
    let asm = assemble(&skin);
    assert_eq!(asm.team_color[3], "CustomTC03");
    assert_eq!(asm.team_glow[3], "TeamGlow03", "未覆写族维持默认");
}

/// 语料全谱：模块派生 corpus_paths() 32 件全在档（探针 G 组同锚）。
#[test]
fn team_color_corpus_full_spectrum() {
    let Some(_) = war3_listfile() else { return };
    let mut missing = Vec::new();
    for path in corpus_paths() {
        if in_war3_mpq(&path).is_none() {
            missing.push(path);
        }
    }
    assert!(missing.is_empty(), "缺件：{missing:?}");
}

// ===== 2) 面④ 影子域 =====

/// unitshadows 偏好双支（ctx+0x970 bit 0x100 or/and——字节钉值）。
#[test]
fn unitshadows_pref_bit() {
    assert_eq!(apply_unitshadows_pref(0x0, true), CTX_UNIT_SHADOWS_BIT);
    assert_eq!(
        apply_unitshadows_pref(0x200, true),
        0x200 | 0x100,
        "雾脏位分位共存"
    );
    assert_eq!(
        apply_unitshadows_pref(0x300, false),
        0x200,
        "清 0x100 保 0x200"
    );
    assert_eq!(apply_unitshadows_pref(0x100, false), 0x0);
}

/// 影态哨兵族：-4/-1/-3·-2/>=0 解析与回写（-3/-2 合并 HiddenKeep）。
#[test]
fn shadow_state_sentinels() {
    for raw in [-4, -1, -2, 0, 5] {
        assert_eq!(ShadowState::from_raw(raw).to_raw(), raw, "round-trip {raw}");
    }
    // -3 并入 HiddenKeep（回写位=-2——FUN_6f64c1e0 特例支写位）。
    assert_eq!(ShadowState::from_raw(-3).to_raw(), -2);
    assert_eq!(ShadowState::from_raw(-3), ShadowState::HiddenKeep);
    assert_eq!(ShadowState::from_raw(-2), ShadowState::HiddenKeep);
    assert_eq!(ShadowState::from_raw(7), ShadowState::Handle(7));
}

/// 生命周期：复位域表（FUN_6f67f060）+清除支+隐藏保持哨兵。
#[test]
fn shadow_lifecycle_transitions() {
    let mut lc = ShadowLifecycle::default();
    assert_eq!(lc.primary, ShadowState::OffNeg1);
    assert_eq!(lc.secondary_handle, -1);
    lc.primary = ShadowState::Handle(3);
    lc.secondary_handle = 9;
    lc.clear();
    assert_eq!(lc.primary, ShadowState::OffNeg1);
    assert_eq!(lc.secondary_handle, -1);
    // 第二影柄 <0 时清除支不写（>=0 门）。
    lc.secondary_handle = -1;
    lc.clear();
    assert_eq!(lc.secondary_handle, -1);
    lc.hide_keep();
    assert_eq!(lc.primary, ShadowState::HiddenKeep);
    assert_eq!(lc.primary.to_raw(), -2);
}

/// 四档 listfile 文本（war3/War3x/War3Patch/War3xLocal——语料缺席=空表）。
fn all_listfiles() -> Vec<String> {
    ["war3.mpq", "War3x.mpq", "War3Patch.mpq", "War3xLocal.mpq"]
        .iter()
        .filter_map(|f| {
            let p = Path::new(CORPUS).join(f);
            if !p.exists() {
                return None;
            }
            Archive::open(&p).ok().and_then(|mut arch| {
                let crypt = CryptTable::new();
                arch.read_file(&crypt, b"(listfile)")
                    .ok()
                    .map(|v| String::from_utf8_lossy(&v).replace("\r\n", "\n"))
            })
        })
        .collect()
}

/// 影子族语料计数：四档生效清单并集恰 85 件（探针 D/G 组同锚——
/// BuildingShadow{S,M,L,XL}+Shadow<建筑名>+Shadow.blp；war3.mpq 单档=74）。
#[test]
fn shadow_corpus_count_85() {
    let lists = all_listfiles();
    if lists.is_empty() {
        eprintln!("SKIP_ENV: 语料缺席");
        return;
    }
    let mut names: Vec<String> = Vec::new();
    for list in &lists {
        for line in list.split('\n') {
            let n = line.trim();
            if n.contains("ReplaceableTextures\\Shadows\\")
                && !names.iter().any(|x| x.eq_ignore_ascii_case(n))
            {
                names.push(n.to_string());
            }
        }
    }
    assert_eq!(names.len(), 85, "影子族四档并集（war3.mpq 单档=74）");
}

// ===== 3) 面② 血条语料锚 =====

/// HPBarConsole/ManaBarConsole 9+9（偏好域→+0x1d8 写面=prefs apply 0x2b
/// 已消费；本锚只钉语料——探针 G 组同锚）。
#[test]
fn healthbar_corpus_counts() {
    let lists = all_listfiles();
    if lists.is_empty() {
        eprintln!("SKIP_ENV: 语料缺席");
        return;
    }
    let joined: String = lists.join("\n");
    assert_eq!(joined.matches("HPBarConsole").count(), 9);
    assert_eq!(joined.matches("ManaBarConsole").count(), 9);
}
