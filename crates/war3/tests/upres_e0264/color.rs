//! (b) ④ 玩家→TeamColor 纹理索引解析站 `FUN_6f324c90`（执行台 §2 十一例）与消费链
//! `FUN_6f31f0d0`（回退门／互盟扫描／四关系色域）→`FUN_6f339390` 双纹理槽（TeamColor→槽 1、
//! TeamGlow→槽 2）。
//!
//! 预期来源：emu §2 式句与「N 例」计数；探针 `sec_coloridx` 的族计数、合成 game 布局与十一例
//! 元组表；详情档 ④ 句的地址／偏移／槽号。消费链**无执行台向量**——场景预期自已钉函数体
//! （`FUN_6f31f0d0` 整函数钉 92/9c42242b5acd3bb4）的指令流推出，判读指令由
//! `pinned_bytes::PINNED_BYTES` 字节门锁定。

use super::support::*;
use war3::render::team_colors::player_index::{self as pi, GameStateView};
use war3::render::team_colors::{assemble, SkinBases};

/// 探针 `sec_coloridx`：族计数 `[0x6fbe6184]` 与十一例 `(slot, game?, rec?, rec+0x264, 期望)`。
fn coloridx_cases() -> (u32, Vec<(u32, bool, bool, i32, u32)>) {
    let body = probe_section(probe_emu_src(), "coloridx");
    let count = parse_int(
        body.split_once("rig.w32(P_CNT, ")
            .unwrap()
            .1
            .split(')')
            .next()
            .unwrap(),
    ) as u32;
    let cases = tuple_table(body, "cases")
        .iter()
        .map(|c| {
            assert_eq!(c.len(), 5, "{c:?}");
            (
                parse_int(&c[0]) as u32,
                c[1] == "game",
                c[2] == "rec",
                parse_int(&c[3]) as i32,
                parse_int(&c[4]) as u32,
            )
        })
        .collect();
    (count, cases)
}

/// 关系色域四值（任意可辨常数；运行期值＝总装体尾 `FUN_6f02a380(0)`×4——显式输入）。
fn env(count: u32, game: Option<GameStateView>) -> pi::ColorIndexEnv {
    pi::ColorIndexEnv {
        family_count: count,
        teamcolor_panel_current: 0,
        domain_self: 0xA0,
        domain_ally_of_local: 0xA1,
        domain_slot_ge_c: 0xA2,
        domain_other: 0xA3,
        game,
    }
}

/// 合成 game（执行台同形：本机槽＋槽记录＋`FUN_6f1c4fe0` 命中对集）。
fn game(local: u16, slots: &[(u32, i32, u32)], allied: &[(u32, u32)]) -> GameStateView {
    GameStateView {
        local_slot: local,
        slot_records: slots
            .iter()
            .map(|&(s, color, flag)| {
                (
                    s,
                    pi::SlotRecord {
                        color_264: color,
                        local_flag: flag,
                    },
                )
            })
            .collect(),
        alliance_passive: allied.iter().copied().collect(),
    }
}

const DOM_SELF: u32 = 0xA0;
const DOM_ALLY: u32 = 0xA1;
const DOM_GE_C: u32 = 0xA2;
const DOM_OTHER: u32 = 0xA3;

#[test]
fn color_index_emu_cases() {
    // 式句常量（emu §2）。
    let formula = line_with(emu(), "slot≥0x10→[");
    assert_eq!(pi::SLOT_LIMIT, hex_after(formula, "slot≥0x"));
    assert_eq!(pi::DAT_TEAM_COLOR_COUNT, hex_after(formula, "slot≥0x10→["));
    assert_eq!(pi::SLOT_RECORD_COLOR, hex_after(formula, "[记录+0x"));
    for needle in [
        "game=0→slot",
        "槽记录 0→slot",
        "[记录+0x264]==-1→slot",
        "mod [0x6fbe6184]",
    ] {
        assert!(formula.contains(needle), "§2 式句缺 `{needle}`");
    }
    // 十一例（输入与期望全部取自探针源）。
    let (count, cases) = coloridx_cases();
    assert_eq!(
        cases.len() as i64,
        dec_after(emu_pass("11 例"), "[PASS] "),
        "探针例数应＝摘要「N 例」"
    );
    for (slot, has_game, has_rec, color, want) in cases {
        // 执行台合成 game：在场时 16 个槽记录指针全指 rec（无 rec 即全 0）。
        let g = has_game.then(|| {
            if has_rec {
                game(0, &[(slot, color, 0)], &[])
            } else {
                game(0, &[], &[])
            }
        });
        assert_eq!(
            pi::team_color_index(slot, &env(count, g)),
            want,
            "slot {slot:#x} game={has_game} rec={has_rec} rec+0x264={color}"
        );
    }
    // 族计数 0 且走取余支＝引擎 div 零（#DE，不在建模集）：产品显式拒绝。
    let zero = env(0, Some(game(0, &[(3, 5, 0)], &[])));
    assert!(std::panic::catch_unwind(|| pi::team_color_index(3, &zero)).is_err());
    let zero_no_rec = env(0, Some(game(0, &[], &[])));
    assert!(std::panic::catch_unwind(|| pi::team_color_index(3, &zero_no_rec)).is_err());
}

#[test]
fn color_index_slot_falls_to_mod() {
    // D6（字节读数）：`6f324cbf mov eax, esi`（槽本身）直落 `6f324cc1 xor edx,edx; div`——结果＝
    // `槽 mod [0x6fbe6184]`；摘要句「→slot」在族计数 16 下同值。无执行台向量，字节门
    // （PINNED_BYTES 的 FUN_6f324c90 段）锁判读指令。
    let g = Some(game(0, &[], &[]));
    assert_eq!(pi::team_color_index(7, &env(16, g.clone())), 7);
    assert_eq!(
        pi::team_color_index(7, &env(6, g.clone())),
        1,
        "槽本身支落取余"
    );
    assert_eq!(
        pi::team_color_index(9, &env(6, g.clone())),
        3,
        "槽本身支落取余：9 mod 6（slot<0x10 不走「族计数−1」支）"
    );
    assert_eq!(pi::team_color_index(0x10, &env(6, g.clone())), 5);
    assert_eq!(
        pi::team_color_index(0x10, &env(0, g)),
        0xffff_ffff,
        "dec eax 回绕"
    );
    // 槽记录色 −1 与记录缺同归槽本身（再取余）。
    let neg = Some(game(0, &[(7, -1, 0)], &[]));
    assert_eq!(pi::team_color_index(7, &env(6, neg)), 1);
}

#[test]
fn color_index_chain_anchors() {
    let line = detail_line("- **④玩家→TeamColor 索引解析站定谳");
    // 七体地址序（其后的 FUN_6f3266d0/FUN_6f3266e0 两变体＝读数 D5，语义未落码，仅锚地址）。
    let fns = fn_addrs(line);
    assert_eq!(
        fns,
        [
            pi::FN_COLOR_INDEX,
            pi::FN_RESOLVE_COLOR_INDEX,
            pi::FN_LOCAL_RECORD_FLAG,
            pi::FN_ALLIANCE_PASSIVE_TEST,
            pi::FN_COLOR_INDEX,
            pi::FN_APPLY_TEAM_TEXTURES,
            pi::FN_TEXTURE_SLOT_SET,
            pi::FN_VARIANT_RESOLVE_TO_NAME,
            pi::FN_COLOR_INDEX,
            pi::FN_VARIANT_SLOT_TO_NAME,
            pi::FN_COLOR_INDEX,
        ]
    );
    assert_eq!(pi::SLOT_LIMIT, hex_after(line, "slot≥0x"));
    assert_eq!(pi::DAT_TEAM_COLOR_COUNT, hex_after(line, "slot≥0x10→["));
    assert_eq!(pi::SLOT_RECORD_COLOR, hex_after(line, "[记录+0x"));
    assert_eq!(pi::FALLBACK_SLOT_0F, hex_after(line, "==0x"));
    assert_eq!(pi::DAT_TEAMCOLOR_PANEL_CURRENT, hex_after(line, "或 ["));
    assert_eq!(pi::DAT_DOMAIN_SELF, hex_after(line, "本机==idx→["));
    assert_eq!(
        pi::DAT_DOMAIN_ALLY_OF_LOCAL,
        hex_after(line, "本机观察 idx→[")
    );
    assert_eq!(pi::DOMAIN_SLOT_MIN_C, hex_after(line, "idx≥0x"));
    assert_eq!(pi::DAT_DOMAIN_SLOT_GE_C, hex_after(line, "idx≥0xc→["));
    assert_eq!(pi::DAT_DOMAIN_OTHER, hex_after(line, "否则 ["));
    assert_eq!(
        pi::TEXTURE_SLOT_TEAM_COLOR,
        dec_after(line, "TeamColor[索引]→槽") as u32
    );
    assert_eq!(
        pi::TEXTURE_SLOT_TEAM_GLOW,
        dec_after(line, "TeamGlow[索引]→槽") as u32
    );

    // 执行台 §2 头行：式体＋槽记录取体（真体）。
    assert_eq!(
        fn_addrs(line_with(emu(), "§2 玩家→色纹理索引 ")),
        [pi::FN_COLOR_INDEX, pi::FN_SLOT_RECORD]
    );
    // 探针合成 game 布局：槽记录数组 +0x58（E-0213「+0x58+idx*4」同锚）、记录色 +0x264。
    // 数组行＝「gm + 0x… + 4 * i」——节内首处 `gm + 0x28` 是本机槽 word，不是数组基。
    let body = probe_section(probe_emu_src(), "coloridx");
    let rec_line = body
        .lines()
        .find(|l| l.contains("gm + 0x") && l.contains("4 * i"))
        .expect("探针槽记录数组行");
    assert_eq!(pi::GAME_FIELD_SLOT_RECORDS, hex_after(rec_line, "gm + 0x"));
    assert_eq!(pi::SLOT_RECORD_COLOR, hex_after(body, "rig.w32(rec + 0x"));
}

#[test]
fn resolve_color_index_fallback_gates() {
    const FB: u32 = 0x77;
    let base = || env(16, Some(game(3, &[(3, 9, 0)], &[])));
    // 详情档 ④ 句回退门：≥0x10／==0xf／[0x6fbe61ec]≠0。
    assert_eq!(pi::resolve_color_index(0x10, FB, &base()), Some(FB));
    assert_eq!(pi::resolve_color_index(0xffff_ffff, FB, &base()), Some(FB));
    assert_eq!(
        pi::resolve_color_index(pi::FALLBACK_SLOT_0F, FB, &base()),
        Some(FB)
    );
    let mut panel = base();
    panel.teamcolor_panel_current = 1;
    assert_eq!(pi::resolve_color_index(5, FB, &panel), Some(FB));
    // D1（字节门 6f31f0fe/6f31f100、6f31f10d/6f31f110）：game 缺／本机槽 ≥0x10 → fallback。
    assert_eq!(pi::resolve_color_index(5, FB, &env(16, None)), Some(FB));
    assert_eq!(
        pi::resolve_color_index(5, FB, &env(16, Some(game(0x10, &[(0x10, 9, 0)], &[])))),
        Some(FB)
    );
    // 回退先于一切域判定（面板当前对象置位时本机==idx 亦回退）。
    assert_eq!(pi::resolve_color_index(3, FB, &panel), Some(FB));
    // 本机槽记录缺：引擎对空记录调 FUN_6f32df50(0)——体未读，产品不建模（None）。
    assert_eq!(
        pi::resolve_color_index(5, FB, &env(16, Some(game(3, &[], &[])))),
        None
    );
}

#[test]
fn resolve_color_index_domains() {
    // 四域（详情档 ④ 句）：本机==idx→62f0；本机观察 idx→62f4；idx≥0xc→62f8；否则 62fc。
    let e = env(16, Some(game(3, &[(3, 9, 0)], &[])));
    assert_eq!(pi::resolve_color_index(3, 0, &e), Some(DOM_SELF));
    assert_eq!(pi::resolve_color_index(5, 0, &e), Some(DOM_OTHER));
    assert_eq!(pi::resolve_color_index(0xb, 0, &e), Some(DOM_OTHER));
    assert_eq!(pi::resolve_color_index(0xc, 0, &e), Some(DOM_GE_C));
    assert_eq!(pi::resolve_color_index(0xe, 0, &e), Some(DOM_GE_C));
    // 「本机观察 idx」＝FUN_6f1c4fe0(game, 本机, idx)≠0（E-0328：Player(本机) 的 ALLIANCE_PASSIVE
    // 位测试 1<<(idx&31)）；方向不对称——idx 观察本机不触发。
    let obs = env(16, Some(game(3, &[(3, 9, 0)], &[(3, 5)])));
    assert_eq!(pi::resolve_color_index(5, 0, &obs), Some(DOM_ALLY));
    let rev = env(16, Some(game(3, &[(3, 9, 0)], &[(5, 3)])));
    assert_eq!(pi::resolve_color_index(5, 0, &rev), Some(DOM_OTHER));
    // 本机==idx 先于观察判定。
    let both = env(16, Some(game(3, &[(3, 9, 0)], &[(3, 3)])));
    assert_eq!(pi::resolve_color_index(3, 0, &both), Some(DOM_SELF));
    // 观察判定先于 idx≥0xc（字节序 6f31f171..6f31f17e 在 6f31f18f 之前）。
    let hi = env(16, Some(game(3, &[(3, 9, 0)], &[(3, 0xc)])));
    assert_eq!(pi::resolve_color_index(0xc, 0, &hi), Some(DOM_ALLY));
}

#[test]
fn resolve_color_index_mutual_ally_scan() {
    // D2（字节门 6f31f129 xor esi,esi／6f31f14b cmp esi,0xc／6f31f134 与 6f31f141 两次对调实参）：
    // 本机槽记录 FUN_6f32df50≠0 才进扫描；i∈0..0xc；`FUN_6f1c4fe0(idx,i)∧FUN_6f1c4fe0(i,idx)`
    // 命中→FUN_6f324c90(i)。
    let a = env(16, Some(game(3, &[(3, 9, 1)], &[(7, 3), (3, 7)])));
    assert_eq!(
        pi::resolve_color_index(7, 0, &a),
        Some(9),
        "命中 i=3→槽记录色 9"
    );
    let b = env(
        16,
        Some(game(3, &[(3, 9, 1), (7, 21, 0)], &[(5, 7), (7, 5)])),
    );
    assert_eq!(
        pi::resolve_color_index(5, 0, &b),
        Some(5),
        "idx=5 与槽 7 互盟（与本机无关系）→命中 i=7→21 mod 16"
    );
    // 单向不命中：(idx,i) 有 (i,idx) 无；反之亦然。i 取非本机槽——本机与 idx 的单向对会落
    // 「本机观察 idx」域（见 resolve_color_index_domains），不构成扫描反例。
    let one = env(16, Some(game(3, &[(3, 9, 1)], &[(4, 5)])));
    assert_eq!(pi::resolve_color_index(4, 0, &one), Some(DOM_OTHER));
    let one2 = env(16, Some(game(3, &[(3, 9, 1)], &[(5, 4)])));
    assert_eq!(pi::resolve_color_index(4, 0, &one2), Some(DOM_OTHER));
    // 扫描上界 0xc：i 只走 0..0xc——idx 与槽 12 互盟也不入扫描（上界若为 0x10 则取槽 12 本身 12）。
    let hi = env(16, Some(game(3, &[(3, 9, 1)], &[(5, 12), (12, 5)])));
    assert_eq!(pi::resolve_color_index(5, 0, &hi), Some(DOM_OTHER));
    // 本机槽记录判据＝0 → 跳过扫描。
    let off = env(16, Some(game(3, &[(3, 9, 0)], &[(5, 3), (3, 5)])));
    assert_eq!(
        pi::resolve_color_index(5, 0, &off),
        Some(DOM_ALLY),
        "无扫描即落观察域"
    );
    // 扫描命中先于「本机==idx」。
    let pre = env(
        16,
        Some(game(3, &[(3, 9, 1), (0, 17, 0)], &[(0, 3), (3, 0)])),
    );
    assert_eq!(
        pi::resolve_color_index(3, 0, &pre),
        Some(1),
        "i=0 的记录色 17 mod 16"
    );
    // 取最小命中的 i。
    let first = env(
        16,
        Some(game(
            3,
            &[(3, 9, 1), (2, 30, 0), (1, 4, 0)],
            &[(9, 1), (1, 9), (9, 2), (2, 9)],
        )),
    );
    assert_eq!(pi::resolve_color_index(9, 0, &first), Some(4));
    // 命中槽的记录色 −1／记录缺 → 该槽号本身（再 mod 族计数）。
    let neg = env(16, Some(game(3, &[(3, -1, 1)], &[(7, 3), (3, 7)])));
    assert_eq!(
        pi::resolve_color_index(7, 0, &neg),
        Some(3),
        "命中 i=3 记录色 −1→槽号 3"
    );
    let norec = env(16, Some(game(3, &[(3, 9, 1)], &[(5, 7), (7, 5)])));
    assert_eq!(
        pi::resolve_color_index(5, 0, &norec),
        Some(7),
        "命中 i=7 记录缺→槽号 7"
    );
    // 回退门先于扫描：面板当前对象置位 → fallback。
    let mut gated = a.clone();
    gated.teamcolor_panel_current = 1;
    assert_eq!(pi::resolve_color_index(7, 0x44, &gated), Some(0x44));
}

#[test]
fn apply_team_textures_dual_slots() {
    // 总装产物（默认基名 16 全谱）＋四域值域：TeamColor[索引]→槽 1、TeamGlow[索引]→槽 2。
    let team = assemble(&SkinBases::default());
    assert_eq!(team.team_color[9], "TeamColor09");
    assert_eq!(team.team_glow[9], "TeamGlow09");
    // 其余域取域值索引（四域值＝显式输入；本机==idx 走自身域而非槽记录色）。
    let mut rec = env(16, Some(game(3, &[(3, 9, 0)], &[])));
    rec.domain_other = 9;
    let t = pi::apply_team_textures(&team, 5, 0, &rec).unwrap();
    assert_eq!(
        (t.index, t.team_color.as_str(), t.team_glow.as_str()),
        (9, "TeamColor09", "TeamGlow09")
    );
    // 解析站经互盟扫描进施加：idx=7 与本机互盟→FUN_6f324c90(3)＝槽记录色 9。
    let mut scan = env(16, Some(game(3, &[(3, 9, 1)], &[(7, 3), (3, 7)])));
    scan.domain_other = 3;
    let t = pi::apply_team_textures(&team, 7, 0, &scan).unwrap();
    assert_eq!((t.index, t.team_color.as_str()), (9, "TeamColor09"));
    // 自身域／观察域／槽≥0xc 域／其余域各取域值索引。
    let mut doms = env(16, Some(game(3, &[(3, 9, 0)], &[(3, 4)])));
    doms.domain_self = 0;
    doms.domain_ally_of_local = 1;
    doms.domain_slot_ge_c = 2;
    doms.domain_other = 3;
    for (idx, want) in [(3u32, 0u32), (4, 1), (12, 2), (5, 3), (12, 2)] {
        let t = pi::apply_team_textures(&team, idx, 0, &doms).unwrap();
        assert_eq!(t.index, want, "idx {idx}");
        assert_eq!(t.team_color, format!("TeamColor{want:02}"));
        assert_eq!(t.team_glow, format!("TeamGlow{want:02}"));
    }
    // 回退：idx≥0x10 → fallback 索引。
    let t = pi::apply_team_textures(&team, 0x10, 5, &doms).unwrap();
    assert_eq!((t.index, t.team_color.as_str()), (5, "TeamColor05"));
    // 索引越出数组＝引擎无界读 `[0x6fbe6188][eax*4]`（lea esi,[eax*4] 无界检）——不建模 → None。
    let mut wide = doms.clone();
    wide.domain_other = 0x40;
    assert!(pi::apply_team_textures(&team, 5, 0, &wide).is_none());
    // 本机槽记录缺 → None（未定）。
    assert!(pi::apply_team_textures(&team, 5, 0, &env(16, Some(game(3, &[], &[])))).is_none());
}
