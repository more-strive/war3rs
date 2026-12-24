//! E-0336 增补（UANIM-EV3）消费验收（UANIM-W4 纯消费写码窗，2026-12-06；对局线——零 REA job、
//! 零 War3.exe 启动／attach）。
//!
//! 权威面＝`docs/evidence/e0336.md`「增补（UANIM-EV3）」（一）–（四）＋ `docs/evidence/e0247.md`
//! 「增补四（UANIM-EV3）」＋ `docs/evidence/e0333.md`「增补五」（'lga+' 写核指针——产品无承载，
//! 只登记不落）。验收输入/预期一律**机械解析**（不手抄）：
//! - `evidence/summaries/e0336c-unitanim-ev3-emu.txt`（9 检）：K1–K3（K4 第三参读法）／D1–D3（死亡转移树
//!   执行矩阵）／R1–R2（复生体两路）行；
//! - `evidence/summaries/e0336c-unitanim-ev3-static.txt`（31 检）：行 1（vt 槽）、19（24 处理器映射表）、
//!   20–22（0xD01DA 链）、24（swim bit5 写站）、27（'lga+' 写核）行＋字节门（`bytes_at` 站自探针源
//!   `evidence/parsers/probe_e0336c_unitanim_ev3_static.py` 机械转写；E8 调用站以目标体地址断言）。
//! 两摘要 LF 归一 sha256 钉身份（git archive 树内 CRLF 免疫）。语料缺席（`testdata/`）＝字节门用例
//! skip-with-reason 早退。
//!
//! **增补（UANIM-W6，2026-12-08 纯消费写码窗 R186）**：权威面再加 `docs/evidence/e0336.md`
//! 「增补（UANIM-EV5）」面④（创建核直连闭合）＋ `docs/evidence/e0253.md` §3（AtLoc 薄包装转发）——
//! 验收输入/预期机械解析 `evidence/summaries/e0336e-uanim-ev5-static.txt`（46,725 B，sha256
//! `712248fa…`；面④(b) 臂续段／面④b(a)(c) 包装体与三变体窗）。面 (b2) 三测：漏斗站点与 0x502
//! 共享 kind 对拍、创建站三站形（出生两站＋包装尾站 `+0x8c(4,0,0)`）、两 native 入口同源登记与失败零请求；
//! 面 (b) 创建站接线锚随之由两站改三站（`被改旧行为`：EV5 面④ 尾站）。

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use war3::pe::PeImage;
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::{TickExecCore, PLAYER_HANDLE_BASE};
use war3::world_entities::EntityId;
use war3::world_runtime::attack_chain::{
    death_process_with_death_transition, AttackTargetFace, DeathAnimChannel, DeathProcessInputs,
    DeathProcessOp,
};
use war3::world_runtime::receive_damage::UnitDamageState;
use war3::world_runtime::unit_anim::clock;
use war3::world_runtime::unit_anim::engine::{creation, ReviveInputs, SLOT_8C, SLOT_90};
use war3::world_runtime::unit_anim::lifecycle::{
    self, DeathTransitionCall, DeathTransitionInputs, DeathTransitionSkip, HandlerShape,
    HANDLER_TABLE, MSG_0XD015A, MSG_DEATH, MSG_REVIVE_0XD01DA,
};
use war3::world_runtime::unit_anim::media;
use war3::world_runtime::unit_anim::present::{AnimUnit, UnitAnimHost};
use war3::world_runtime::unit_anim::sprite_event::{
    ordered_table_insert_required, EventCallback, EVENT_FLAG_ORDERED_TABLE, FN_ORDERED_INSERT,
};
use war3::world_runtime::unit_anim::switch::{
    SideInitSources, SwimWriteStation, UnitSide, F280_BIT4_0X10, F280_BIT5_0X20,
    F280_SWIM_CLEAR_MASK_0XDF, SIDE_INIT_TYPE_CHAIN, SWIM_WRITE_BODIES,
};
use war3::world_runtime::unit_anim::{UnitAnim, UnitAnimGlobals, UnitMedia, SPRITE_FLAG_0X4000000};
use war3::world_runtime::unit_attrs::{UnitAttrState, UnitBirthInit, UnitBirthStandPending};
use war3::world_runtime::unit_decay::DecayUnitState;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const EMU: &str = "evidence/summaries/e0336c-unitanim-ev3-emu.txt";
const STATIC: &str = "evidence/summaries/e0336c-unitanim-ev3-static.txt";
const PROBE: &str = "evidence/parsers/probe_e0336c_unitanim_ev3_static.py";
/// EV5 静态摘要（UANIM-EV5 面④ 创建核直连；`docs/evidence/e0336.md` 增补（UANIM-EV5））。
const EV5: &str = "evidence/summaries/e0336e-uanim-ev5-static.txt";
/// emu 摘要 LF 归一 sha256（UANIM-EV3 登记件；e0336.md 增补节）。
const EMU_SHA256_LF: &str = "f21ae9eeff3714e8da7449b90e601854214b120e437f9ec94ffde382ce6296ce";
/// static 摘要 LF 归一 sha256（同上）。
const STATIC_SHA256_LF: &str = "cc9240f29b68b20a19273523050a65f211f6021fd6e40e4b200c051ee37bd8f2";
/// EV5 摘要 sha256（原文与 LF 归一同值——文件零 CR；e0336.md 增补（UANIM-EV5）登记值）。
const EV5_SHA256: &str = "712248fa0aaafd2f6f35d4f1e1d324e4c827f4aa46d8f57d4d9918e921c63b2d";
/// 目标二进制 sha256（两摘要行 0/K0 同值）。
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
/// CUnit 虚表（e0336 套件 `switch::VT_UNIT` 同值；行 1）。
const VT_UNIT: u32 = 0x6fa4_a704;

// ─────────────────────────
// 文本装载与解析小工具（`battle_unit_anim_events_e0336.rs` 同式）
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

static TEXTS: std::sync::OnceLock<BTreeMap<&'static str, String>> = std::sync::OnceLock::new();

fn text(rel: &'static str) -> &'static str {
    &TEXTS.get_or_init(|| {
        [EMU, STATIC, PROBE, EV5]
            .into_iter()
            .map(|r| {
                let bytes =
                    std::fs::read(repo_root().join(r)).unwrap_or_else(|e| panic!("read {r}: {e}"));
                let s = String::from_utf8(bytes).unwrap_or_else(|e| panic!("utf8 {r}: {e}"));
                (r, s.replace('\r', ""))
            })
            .collect()
    })[rel]
}

fn emu() -> &'static str {
    text(EMU)
}

fn static_summary() -> &'static str {
    text(STATIC)
}

fn pass_line(tag: &str) -> &'static str {
    let prefix = format!("[PASS] {tag} ");
    emu()
        .lines()
        .find(|l| l.starts_with(&prefix))
        .unwrap_or_else(|| panic!("emu 摘要缺 `{prefix}` 行"))
}

fn static_line_starting(prefix: &str) -> &'static str {
    static_summary()
        .lines()
        .find(|l| l.starts_with(prefix))
        .unwrap_or_else(|| panic!("static 摘要缺 `{prefix}` 行"))
}

/// 数值 token（十进制／`0x`／负号）。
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

/// 行内 `key` 之后的首个浮点。
fn float_after(line: &str, key: &str) -> f64 {
    let at = line
        .find(key)
        .unwrap_or_else(|| panic!("缺锚 {key:?}：{line}"))
        + key.len();
    num_token(&line[at..]).parse::<f64>().unwrap()
}

/// 行内 `key` 之后的首个十六进制 token（可带 `0x`；位数不定——按字母数字串读）。
fn hex_token_after(line: &str, key: &str) -> u32 {
    let at = line
        .find(key)
        .unwrap_or_else(|| panic!("缺锚 {key:?}：{line}"))
        + key.len();
    let tok = num_token(&line[at..]);
    u32::from_str_radix(tok.strip_prefix("0x").unwrap_or(tok), 16).unwrap()
}

// ─────────────────────────
// 摘要 Python 字面量形（列表）的极小解析
// ─────────────────────────

fn list_after(line: &str, key: &str) -> Vec<i64> {
    let at = line
        .find(key)
        .unwrap_or_else(|| panic!("缺锚 {key:?}：{line}"))
        + key.len();
    let b = line.as_bytes();
    let mut i = at;
    while matches!(b.get(i), Some(b' ')) {
        i += 1;
    }
    let close = match b.get(i) {
        Some(b'[') => b']',
        Some(b'(') => b')',
        other => panic!("非列表形 {other:?}：{line}"),
    };
    let end = line[i..]
        .find(close as char)
        .unwrap_or_else(|| panic!("列表不闭合：{line}"))
        + i;
    let inner = &line[i + 1..end];
    if inner.trim().is_empty() {
        return Vec::new();
    }
    inner
        .split(',')
        .map(|t| parse_num(t.trim().trim_matches('\'')))
        .collect()
}

// ─────────────────────────
// 场景小工具（`battle_unit_anim_events_e0336.rs` 同式）
// ─────────────────────────

fn media_of(seqs: &[(&str, u32, u32, bool)]) -> UnitMedia {
    UnitMedia {
        seqs: seqs
            .iter()
            .map(|(n, s, e, nl)| media::UnitSeqMeta::new(n, *s, *e, *nl, 0.0))
            .collect(),
        global_durs: Vec::new(),
    }
}

/// 探针同款七序表（`battle_unit_anim_events_e0336.rs::def_media` 同值）。
fn def_media() -> UnitMedia {
    media_of(&[
        ("birth", 0, 3300, true),
        ("death", 3300, 5900, true),
        ("decay flesh", 5900, 11000, true),
        ("dissipate", 11000, 13000, true),
        ("stand", 13000, 16000, false),
        ("walk", 16000, 21000, false),
        ("attack", 21000, 24000, true),
    ])
}

fn fresh(md: &UnitMedia) -> UnitAnim {
    UnitAnim::new(md, 0)
}

fn unit(entity: u32, handle: i32, md: Option<&UnitMedia>) -> AnimUnit {
    AnimUnit {
        entity: EntityId::new(entity),
        handle,
        media: md.map(|m| Rc::new(m.clone())),
    }
}

// native 层调用槽（`battle_unit_attrs_e0318.rs` 同式）。
fn slot_i(v: i32) -> Slot {
    Slot {
        kind: war3::jass::slot_kind::INTEGER,
        value: v,
    }
}

fn slot_r(v: f32) -> Slot {
    Slot {
        kind: war3::jass::slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

fn slot_h(h: i32) -> Slot {
    Slot {
        kind: war3::jass::slot_kind::HANDLE,
        value: h,
    }
}

// ═══════════════════════════
// (a) K4：init_sequence 真字节修法（emu K1–K3）
// ═══════════════════════════

#[test]
fn k4_init_sequence_third_arg() {
    let md = def_media();
    for tag in ["K1", "K2", "K3"] {
        let line = pass_line(tag);
        let spr = hex_token_after(line, "旗(精灵=");
        let rec = hex_token_after(line, "记录=");
        let want3 = int_after(line, "第三参=");
        let spr_after = hex_token_after(line, "精灵旗后=");
        let rec_after = hex_token_after(line, "记录旗后=");

        let mut a = fresh(&md);
        a.set_sprite_flag_0x4000000(spr & SPRITE_FLAG_0X4000000 != 0);
        // 记录旗进环（RECORD_FLAG_MASK=0xfc0 含 0x800／0x100／0x200／0x40）。
        a.slot_8c(&md, 4, rec, 0);
        assert_eq!(a.records().len(), 1, "{tag} 环深");
        let mut g = UnitAnimGlobals::default();
        a.init_sequence(&mut g, &md);
        // 第三参∈{0,8} 的产品承载＝置序体旗 bit5（`ANIM_FLAG_ZERO_DT`；站 0x6f183b37–3f 的 `and edi,8`）。
        let got_zero_dt = a.clock().flags & clock::ANIM_FLAG_ZERO_DT != 0;
        assert_eq!(
            got_zero_dt,
            want3 == 8,
            "{tag} 第三参={want3} ⇔ 该帧 dt=0 位：{line}"
        );
        // 入口清精灵旗 0x4000000（站 0x6f183a5d）；残位（emu 期望「精灵旗后」）保留。
        assert_eq!(
            a.sprite_flags() & SPRITE_FLAG_0X4000000,
            0,
            "{tag} 精灵旗 0x4000000 已清"
        );
        assert_eq!(
            a.sprite_flags() & spr_after,
            spr_after,
            "{tag} 精灵旗残位保留（期望 {spr_after:#010x}）"
        );
        // 记录旗 &=0xfffff53f（站 0x6f183ae4）。
        assert_eq!(
            a.records()[0].flags,
            rec_after,
            "{tag} 记录旗后={rec_after:#x}（期望 {rec_after:#x}）：{line}"
        );
    }
}

// ═══════════════════════════
// (c) 死亡转移条件树（emu D1–D3）
// ═══════════════════════════

#[test]
fn death_transition_tree_vectors() {
    let md = def_media();
    for tag in ["D1", "D2", "D3"] {
        let line = pass_line(tag);
        let flags = hex_token_after(line, "旗=");
        let bit6 = int_after(line, "bit6=") != 0;
        let f1fc = hex_token_after(line, "[+0x1fc]=");
        let args = list_after(line, "arg=");
        assert_eq!(args.len(), 2, "{tag} arg 二元：{line}");
        let (arg0, arg1) = (args[0], args[1]);
        let want_ids = list_after(line, "投递序=");
        let want_pre = int_after(line, "FUN_6f655ee0×");
        let want_post = int_after(line, "FUN_6f6607d0×");

        let mut a = fresh(&md);
        a.side.f1fc = f1fc;
        let mut flags_5c = flags;
        // emu 桩值：FUN_6f46f040→0（守卫 B 过）、FUN_6f631570→1（flash 链置位）、FUN_6f1e7af0→0。
        let inputs = DeathTransitionInputs {
            fn_6f46f040: 0,
            fn_6f631570: 1,
            fn_6f1e7af0: 0,
        };
        let out = a.death_transition(&md, &mut flags_5c, arg0 == 0, arg1 != 0, bit6, inputs);
        let want: Vec<u32> = want_ids.iter().map(|&v| v as u32).collect();
        assert_eq!(out.delivered, want, "{tag} 投递序：{line}");
        assert_eq!(out.skipped, None, "{tag} 无守卫早退：{line}");
        let got_pre = out
            .calls
            .iter()
            .filter(|c| matches!(c, DeathTransitionCall::Pre655ee0))
            .count();
        let got_post = out
            .calls
            .iter()
            .filter(|c| matches!(c, DeathTransitionCall::Post6607d0))
            .count();
        assert_eq!(
            (got_pre as i64, got_post as i64),
            (want_pre, want_post),
            "{tag} FUN_6f655ee0×{got_pre} FUN_6f6607d0×{got_post}（期望 {want_pre}/{want_post}）：{line}"
        );
    }
}

/// 守卫早退两支（e0247.md 增补四树首两行；非 emu 向量——树转录的负支）。
#[test]
fn death_transition_guards() {
    let md = def_media();
    let mut a = fresh(&md);
    let mut flags_5c = 0xc00;
    let inputs = DeathTransitionInputs {
        fn_6f46f040: 0,
        fn_6f631570: 0,
        fn_6f1e7af0: 0,
    };
    let out = a.death_transition(&md, &mut flags_5c, true, false, false, inputs);
    assert_eq!(
        out.skipped,
        Some(DeathTransitionSkip::DecayMask0xc00),
        "守卫 A：0xc00 已衰／已散"
    );
    assert!(out.delivered.is_empty());
    let mut b = fresh(&md);
    let mut flags_b = 0;
    let inputs_b = DeathTransitionInputs {
        fn_6f46f040: 1,
        fn_6f631570: 0,
        fn_6f1e7af0: 0,
    };
    let out_b = b.death_transition(&md, &mut flags_b, true, false, false, inputs_b);
    assert_eq!(
        out_b.skipped,
        Some(DeathTransitionSkip::GuardBNonzero),
        "守卫 B：FUN_6f46f040()≠0"
    );
    assert!(out_b.delivered.is_empty());
}

/// 24 处理器映射表：产品常量↔静态摘要行 19 逐项吻合；范围 id 集与 `RANGE_HANDLED_MESSAGE_IDS` 同列。
#[test]
fn handler_table_matches_static_summary() {
    let line = static_line_starting("    映射表：");
    let body = line.trim_start().strip_prefix("映射表：").unwrap();
    let segs: Vec<&str> = body.split('；').collect();
    assert_eq!(segs.len(), 24, "映射表 24 段：{line}");
    assert_eq!(HANDLER_TABLE.len(), 24);
    for (i, seg) in segs.iter().enumerate() {
        let (id_s, shape_s) = seg.split_once("→").unwrap_or_else(|| panic!("缺 →：{seg}"));
        let id = u32::from_str_radix(id_s, 16).unwrap();
        assert_eq!(id, HANDLER_TABLE[i].0, "第 {i} 项 id");
        let want = &HANDLER_TABLE[i].1;
        match want {
            HandlerShape::Body(va) => {
                let body_va = u32::from_str_radix(shape_s, 16).unwrap();
                assert_eq!(*va, body_va, "{id_s} 处理器体");
            }
            HandlerShape::InlineOr0x200 => {
                assert_eq!(shape_s, "or dword ptr [esi+0x20], 0x200", "{id_s} 内联形")
            }
            HandlerShape::InlineAndNot0x200 => assert_eq!(
                shape_s, "and dword ptr [esi+0x20], 0xfffffdff",
                "{id_s} 内联形"
            ),
            HandlerShape::InlineAndNot0x40 => assert_eq!(
                shape_s, "and dword ptr [esi+0x5c], 0xffffffbf",
                "{id_s} 内联形"
            ),
        }
    }
    // 24 id 与既有范围 id 集同列（升序）。
    let ids: Vec<u32> = HANDLER_TABLE.iter().map(|(id, _)| *id).collect();
    assert_eq!(ids, lifecycle::RANGE_HANDLED_MESSAGE_IDS.to_vec());
}

// ═══════════════════════════
// (d) 复生体两路（emu R1/R2）＋0xD01DA 链模型
// ═══════════════════════════

#[test]
fn revive_routes_vectors() {
    let md = def_media();
    for tag in ["R1", "R2"] {
        let line = pass_line(tag);
        let scale = float_after(line, "缩放入参=");
        let arg1 = int_after(line, "arg1=");
        let excl = int_after(line, "排除桩=");
        let want_8c = list_after(line, "→ +0x8c=");
        let want_90 = list_after(line, "+0x90=");

        let mut a = fresh(&md);
        let inputs = ReviveInputs {
            exclusion_query: excl as u32,
            vt130_normalized: 0.0,
            clamp_6fb593ec: 40.0,
        };
        let out = a.request_revive_stand(&md, true, scale as f32, arg1 != 0, inputs);
        assert!(out.is_some(), "{tag} 门开");
        let out = out.unwrap();
        let got: Vec<(u32, u32, u32, u32)> = a
            .take_slot_calls()
            .iter()
            .map(|c| (c.slot, c.tag, c.flag, c.mode))
            .collect();
        // 期望形：+0x8c 三元 +（+0x90 全零占位＝该路未走时跳过）。
        let mut want: Vec<(u32, u32, u32, u32)> = vec![(
            SLOT_8C,
            want_8c[0] as u32,
            want_8c[1] as u32,
            want_8c[2] as u32,
        )];
        if want_90.iter().any(|&v| v != 0) {
            want.push((
                SLOT_90,
                want_90[0] as u32,
                want_90[1] as u32,
                want_90[2] as u32,
            ));
        }
        assert_eq!(got, want, "{tag} 两站形：{line}");
        // 极性位：排除查询==0。
        assert_eq!(out.exclusion_zero, excl == 0, "{tag} 极性位");
        // 归一：R1（x==1.0）⇒ vt+0x130 替值（0.0）；R2（x=300）⇒ min(300, 40)=40。
        if arg1 != 0 {
            assert_eq!(out.normalized, inputs.vt130_normalized, "{tag} 归一替路");
        } else {
            assert_eq!(out.normalized, 40.0, "{tag} 归一钳制 min");
        }
    }
    // 门（e0336.md 增补（一）：vt+0x13c＝死亡位取值器——已死才走）：未死 ⇒ None 不投。
    let mut a = fresh(&md);
    let inputs = ReviveInputs {
        exclusion_query: 0,
        vt130_normalized: 0.0,
        clamp_6fb593ec: 0.0,
    };
    assert!(
        a.request_revive_stand(&md, false, 1.0, true, inputs)
            .is_none(),
        "门未过（死亡位清）不投"
    );
    assert!(a.take_slot_calls().is_empty(), "门未过零站");
}

/// 0xD01DA 处理链模型（静态摘要行 20/21＋e0336.md 增补（一））：case→观察者解析体→复生体(arg1=返回值)。
#[test]
fn revive_message_dispatch_chain() {
    // 行 20/21 的链锚存在性（身份钉——正文在字节门测试）。
    let l20 = static_line_starting("[PASS] 20 ");
    assert!(l20.contains("0xD01DA"), "行 20：{l20}");
    let l21 = static_line_starting("[PASS] 21 ");
    assert!(
        l21.contains("FUN_6f3dbe50") && l21.contains("FUN_6f6a6050"),
        "行 21：{l21}"
    );
    assert_eq!(MSG_REVIVE_0XD01DA, 0xd01da);

    let md = def_media();
    // 返回值≠0 ⇒ arg1≠0 路（R1 形：+0x8c(0,0,0)→+0x90(4,0,0)——排除桩=5 ⇒ 极性 0）。
    let mut a = fresh(&md);
    let inputs = ReviveInputs {
        exclusion_query: 5,
        vt130_normalized: 0.0,
        clamp_6fb593ec: 40.0,
    };
    let out = a.revive_message_dispatch(&md, true, 1, inputs);
    let got: Vec<(u32, u32, u32, u32)> = a
        .take_slot_calls()
        .iter()
        .map(|c| (c.slot, c.tag, c.flag, c.mode))
        .collect();
    assert_eq!(
        got,
        vec![(SLOT_8C, 0, 0, 0), (SLOT_90, 4, 0, 0)],
        "返回值≠0 ⇒ R1 形"
    );
    assert!(out.is_some());
    // 返回值==0 ⇒ arg1==0 路（R2 形：+0x8c(4,1,1)——排除桩=0 ⇒ 极性 1）。
    let mut b = fresh(&md);
    let inputs0 = ReviveInputs {
        exclusion_query: 0,
        vt130_normalized: 0.0,
        clamp_6fb593ec: 40.0,
    };
    let out0 = b.revive_message_dispatch(&md, true, 0, inputs0);
    let got0: Vec<(u32, u32, u32, u32)> = b
        .take_slot_calls()
        .iter()
        .map(|c| (c.slot, c.tag, c.flag, c.mode))
        .collect();
    assert_eq!(got0, vec![(SLOT_8C, 4, 1, 1)], "返回值==0 ⇒ R2 形");
    assert_eq!(out0.unwrap().exclusion_zero, true);
}

// ═══════════════════════════
// (e) UnitSide 初始化写入＋swim 三站
// ═══════════════════════════

#[test]
fn side_init_and_swim_stations() {
    // 静态行 24 的三体身份（地址身份断言；行为显式触发）。
    let l24 = static_line_starting("[PASS] 24 ").to_lowercase();
    for body in SWIM_WRITE_BODIES {
        assert!(
            l24.contains(&format!("{body:x}")),
            "行 24 缺体 {body:#x}：{l24}"
        );
    }
    // 初始化写入（e0336.md 增补（四）；来源显式输入——字段语义未取证，不解释）。
    let mut side = UnitSide::default();
    let src = SideInitSources {
        block_184: 1.5,
        block_188: 2.5,
        block_6c: 0x20,
        bit4_set: true,
    };
    side.apply_side_init(&src);
    assert_eq!(side.f2f8, 1.5);
    assert_eq!(side.f2fc, 2.5);
    assert_eq!(side.f1fc, 0x20);
    assert_eq!(side.f280 & F280_BIT4_0X10, F280_BIT4_0X10);
    let mut side0 = UnitSide::default();
    side0.apply_side_init(&SideInitSources {
        bit4_set: false,
        ..SideInitSources::default()
    });
    assert_eq!(side0.f280 & F280_BIT4_0X10, 0);

    // swim 写站（**R141 面⑤勘正形**——e0336d 摘要 v3 体转录；旧「置+清／置+清+置」读法退役）。
    // 初值含 0xDF 各位与 bit5（0x20）——清掩码 0xDF 不含 bit5（0xDF = 1101_1111：bit5=0 ✓）。
    let base: u32 = 0x1ff;
    // FUN_6f655820 清站（体 0x590 站 0x6f655db0 `and 0xDF`）。
    let mut s1 = UnitSide::default();
    s1.f280 = base;
    s1.apply_swim_write_station(SwimWriteStation::Clear6f655820);
    assert_eq!(s1.f280 & F280_SWIM_CLEAR_MASK_0XDF, 0, "清 0xDF");
    assert_eq!(s1.f280 & F280_BIT5_0X20, F280_BIT5_0X20, "清站不动 bit5");

    // FUN_6f666d50 0x142 支（站 0x6f666e89 `call FUN_6f631570; test eax; je 清`）：
    // 查询≠0 ⇒ or 0x20（站 0x6f666e92）；==0 ⇒ and 0xDF（站 0x6f666e9b）。
    let mut s2 = UnitSide::default();
    s2.f280 = base & !F280_BIT5_0X20;
    s2.apply_swim_write_station(SwimWriteStation::QueryBranch6f666d50 {
        query_nonzero: true,
    });
    assert_eq!(s2.f280 & F280_BIT5_0X20, F280_BIT5_0X20, "查询≠0 ⇒ 置");
    assert_eq!(
        s2.f280 & F280_SWIM_CLEAR_MASK_0XDF,
        base & F280_SWIM_CLEAR_MASK_0XDF,
        "置支不清 0xDF"
    );
    let mut s2b = UnitSide::default();
    s2b.f280 = base;
    s2b.apply_swim_write_station(SwimWriteStation::QueryBranch6f666d50 {
        query_nonzero: false,
    });
    // 清支＝`and 0xffffffdf`——掩码**不含 bit5**（0xDF=1101_1111）：bit5 保留、清 0xDF 各位。
    assert_eq!(
        s2b.f280 & F280_BIT5_0X20,
        F280_BIT5_0X20,
        "清支掩码不含 bit5 ⇒ 保留"
    );
    assert_eq!(s2b.f280 & F280_SWIM_CLEAR_MASK_0XDF, 0, "清支清 0xDF 各位");

    // FUN_6f67a860 三独立入口（R141 勘正「置+清+置」＝三入口）：
    // 0x6f67a860 条件置（arg≠0⇒站 0x6f67a869 or 0x20／arg==0⇒je 落清）；
    // 0x6f67a874 清；0x6f67a880 置。
    let mut s3 = UnitSide::default();
    s3.f280 = base & !F280_BIT5_0X20;
    s3.apply_swim_write_station(SwimWriteStation::CondEntry6f67a860 { arg_nonzero: true });
    assert_eq!(
        s3.f280 & F280_BIT5_0X20,
        F280_BIT5_0X20,
        "条件置入口 arg≠0 ⇒ 置"
    );
    let mut s3b = UnitSide::default();
    s3b.f280 = base;
    s3b.apply_swim_write_station(SwimWriteStation::CondEntry6f67a860 { arg_nonzero: false });
    // arg==0 ⇒ je 落清入口：`and 0xffffffdf` 保留 bit5、清 0xDF 各位。
    assert_eq!(
        s3b.f280 & F280_BIT5_0X20,
        F280_BIT5_0X20,
        "落清入口：掩码不含 bit5 ⇒ 保留"
    );
    assert_eq!(
        s3b.f280 & F280_SWIM_CLEAR_MASK_0XDF,
        0,
        "落清入口清 0xDF 各位"
    );
    let mut s3c = UnitSide::default();
    s3c.f280 = base;
    s3c.apply_swim_write_station(SwimWriteStation::ClearEntry6f67a874);
    assert_eq!(
        s3c.f280 & F280_BIT5_0X20,
        F280_BIT5_0X20,
        "清入口 0x6f67a874：掩码不含 bit5 ⇒ 保留"
    );
    let mut s3d = UnitSide::default();
    s3d.f280 = base & !F280_BIT5_0X20;
    s3d.apply_swim_write_station(SwimWriteStation::SetEntry6f67a880);
    assert_eq!(
        s3d.f280 & F280_BIT5_0X20,
        F280_BIT5_0X20,
        "置入口 0x6f67a880"
    );
    // 初始化写链身份（R141 §(六) 站序全链：FUN_668680 选择子→FUN_6f03f510 池→FUN_6f115350 高位写；
    // bit4 来源 FUN_6f679fd0）。
    assert_eq!(
        SIDE_INIT_TYPE_CHAIN,
        [0x6f66_8680, 0x6f03_f510, 0x6f03_7350, 0x6f11_5350]
    );
    assert_eq!(SWIM_WRITE_BODIES.len(), 3);
}

// ═══════════════════════════
// (f) 有序表插入条件（T8）＋'lga+' 写核登记
// ═══════════════════════════

#[test]
fn ordered_table_predicate_t8() {
    // T8 定谳（e0336.md 增补（一）Q7）：旗 bit0 ∨ 回调≠0；表本体（链结构）不建模。
    assert_eq!(FN_ORDERED_INSERT, 0x6f18_ee20);
    assert!(ordered_table_insert_required(
        EVENT_FLAG_ORDERED_TABLE,
        None
    ));
    assert!(ordered_table_insert_required(
        0,
        Some(EventCallback::StandSwitch)
    ));
    assert!(!ordered_table_insert_required(0, None));
}

// ═══════════════════════════
// (b) 创建站→桥→宿主消费（出生→站立接线）
// ═══════════════════════════

#[test]
fn root_ability_direct_creation_retains_alternate_without_wrapper_stand() {
    let md = media_of(&[
        ("Birth", 0, 300, true),
        ("Stand", 400, 900, false),
        ("Stand Walk Alternate", 1000, 1200, false),
    ]);
    let mut attrs = UnitAttrState::new();
    let mut host = UnitAnimHost::new();
    attrs.mark_direct_birth_stand_pending(
        100,
        UnitBirthStandPending {
            init: UnitBirthInit {
                rooted: true,
                ..Default::default()
            },
        },
    );
    assert_eq!(attrs.record(100).unwrap().anim_tags, [4, 11]);
    host.take_requests(&mut attrs);
    host.sync(&[unit(1, 100, Some(&md))], 0);
    let anim = &mut host.get_mut(100).unwrap().anim;
    assert_eq!(anim.tags(), &[4, 11]);
    let calls = anim.take_slot_calls();
    assert_eq!(calls.len(), 6); // 建精灵、出生、扎根各两次
    let last = calls[5];
    assert_eq!((last.slot, last.tag, last.flag, last.mode), (0x90, 4, 0, 1));
}

#[test]
fn birth_stand_wiring_create_station_to_host() {
    let md = def_media();
    let mut attrs = UnitAttrState::new();
    let mut host = UnitAnimHost::new();
    // 已挂接者：take 时当场施加（每单位恰一次）。
    host.sync(&[unit(1, 100, Some(&md))], 0);
    // 清空挂接站的 build_sprite 两站（既有行为——保留不动）。
    let _build = host.get_mut(100).unwrap().anim.take_slot_calls();
    attrs.mark_birth_stand_pending(
        100,
        UnitBirthStandPending {
            init: UnitBirthInit {
                block_184: 1.5,
                block_188: 2.5,
                block_6c: 0x20,
                bit4_set: true,
                rooted: false,
            },
        },
    );
    host.take_requests(&mut attrs);
    assert_eq!(host.counts.birth_stand_applied, 1, "施加一次");
    let inst = host.get(100).unwrap();
    assert!(inst.birth_stand_applied);
    // 同体初始化写入随施加落位（载荷显式值）。
    assert_eq!(inst.anim.side.f2f8, 1.5);
    assert_eq!(inst.anim.side.f2fc, 2.5);
    assert_eq!(inst.anim.side.f1fc, 0x20);
    assert_eq!(inst.anim.side.f280 & F280_BIT4_0X10, F280_BIT4_0X10);
    // 出生→站立两站形：birth 时长 3.3s≠0 ⇒ +0x90(4,0,1)（E-0336 ⑥ 选路）＋**创建站尾站**
    // `+0x8c(4,0,0)`（E-0336 增补（UANIM-EV5）面④：0x502 包装 `FUN_6f630f20` 在共享体返回非空后投）。
    let calls: Vec<(u32, u32, u32, u32)> = host
        .get_mut(100)
        .unwrap()
        .anim
        .take_slot_calls()
        .iter()
        .map(|c| (c.slot, c.tag, c.flag, c.mode))
        .collect();
    assert_eq!(
        calls,
        vec![
            (SLOT_8C, 0, 0x200, 1),
            (SLOT_90, 4, 0, 1),
            (SLOT_8C, 4, 0, 0),
        ],
        "创建站三站（出生 (0,0x200,1)→时长≠0→+0x90(4,0,1)→包装尾站 +0x8c(4,0,0)）"
    );
    // 恰一次：同句柄重登记不重施加。
    attrs.mark_birth_stand_pending(100, UnitBirthStandPending::default());
    host.take_requests(&mut attrs);
    assert_eq!(host.counts.birth_stand_applied, 1, "恰一次");

    // 未挂接者：暂存至首次挂接。
    attrs.mark_birth_stand_pending(200, UnitBirthStandPending::default());
    host.take_requests(&mut attrs);
    assert_eq!(host.counts.birth_stand_applied, 1, "未挂接不施加");
    host.sync(&[unit(2, 200, Some(&md))], 16);
    assert_eq!(host.counts.birth_stand_applied, 2, "首挂接时消费");
    assert!(host.get(200).unwrap().birth_stand_applied);

    // 媒体缺席者：弃。
    host.sync(&[unit(3, 300, None)], 32);
    attrs.mark_birth_stand_pending(300, UnitBirthStandPending::default());
    host.take_requests(&mut attrs);
    assert_eq!(host.counts.birth_stand_dropped, 1, "媒体缺席弃");

    // 离场清理：暂存随句柄离场。
    attrs.mark_birth_stand_pending(400, UnitBirthStandPending::default());
    host.take_requests(&mut attrs); // 400 从未在场 → deferred
    host.sync(&[unit(1, 100, Some(&md)), unit(2, 200, Some(&md))], 48);
    attrs.mark_birth_stand_pending(400, UnitBirthStandPending::default());
    host.take_requests(&mut attrs);
    assert_eq!(host.counts.birth_stand_applied, 2, "离场句柄不再消费");
}

// ═══════════════════════════
// (b2) 创建漏斗两入口（E-0336 增补（UANIM-EV5）面④；UANIM-W6 消费注记四）
// ═══════════════════════════

/// EV5 摘要体 dump 行（按「地址 + 助记符」前缀查，行首空白无关）。
fn ev5_body_line(addr: &str, mnemonic: &str) -> &'static str {
    let needle = format!("{addr}  {mnemonic}");
    text(EV5)
        .lines()
        .find(|l| l.trim_start().starts_with(&needle))
        .unwrap_or_else(|| panic!("EV5 摘要缺体行：{needle}"))
}

#[test]
fn ev5_creation_funnel_pins() {
    // 摘要身份：e0336.md 增补（UANIM-EV5）登记值（原文＝LF 归一同值，文件零 CR）。
    let bytes = std::fs::read(repo_root().join(EV5)).expect("EV5 摘要");
    assert_eq!(sha256_lf(&bytes), EV5_SHA256, "EV5 摘要 LF 归一 sha256");
    assert!(!bytes.contains(&b'\r'), "EV5 摘要应为纯 LF（登记值零 CR）");
    assert!(
        text(EV5).lines().any(|l| l.starts_with("[PASS] F4b-1")),
        "EV5 摘要缺 F4b-1（臂续段 E8 直调创建核）自检行"
    );

    // arm 续段直调 0x502 包装（站 0x6f1def2e）：目标体＝FN_CREATE_WRAPPER。
    let arm_target = hex_token_after(ev5_body_line("6f1def2e", "call"), "call ");
    assert_eq!(
        arm_target,
        creation::FN_CREATE_WRAPPER,
        "0x6f1def2e → 0x502 包装"
    );
    assert_eq!(creation::FN_CREATE_UNIT_ARM, 0x6f1d_eef0);
    // 包装体：共享创建 kind 实参（站 0x6f630f28 `push 0x502`）＋共享体调用（站 0x6f630f36）。
    let kind = hex_token_after(ev5_body_line("6f630f28", "push"), "push ");
    assert_eq!(kind, creation::CREATE_KIND_SHARED, "0x502＝共享创建 kind");
    // 跨域同源：造尸域常量（attack_chain::chain_va::CORPSE_KIND）与共享 kind 同值——EV5 面④ 勘正
    // （0x502 非 corpse 专属）后以值断言锁同源，不改造尸域命名。
    assert_eq!(
        creation::CREATE_KIND_SHARED,
        war3::world_runtime::attack_chain::chain_va::CORPSE_KIND,
        "0x502＝CreateUnit/CreateCorpse 共享 kind"
    );
    let body_target = hex_token_after(ev5_body_line("6f630f36", "call"), "call ");
    assert_eq!(body_target, creation::FN_CREATE_BODY);
    // 空路径门（站 0x6f630f3f `je 0x6f630f57`）：失败时不投尾站、返 0。
    assert_eq!(
        hex_token_after(ev5_body_line("6f630f3f", "je"), "je "),
        0x6f63_0f57,
        "共享体返 0 的空路径"
    );
    // 独立站立请求三实参（压栈序 0x6f630f45/47/49 → `push 0/0/4`，槽取 0x6f630f4b，调用 0x6f630f51）。
    assert_eq!(
        int_after(ev5_body_line("6f630f45", "push"), "push "),
        0,
        "mode"
    );
    assert_eq!(
        int_after(ev5_body_line("6f630f47", "push"), "push "),
        0,
        "旗"
    );
    let stand_tag = int_after(ev5_body_line("6f630f49", "push"), "push ");
    assert_eq!(
        stand_tag as u32,
        creation::TRAILING_STAND_REQUEST[0],
        "tag 'stand'"
    );
    assert_eq!(creation::TRAILING_STAND_REQUEST, [4, 0, 0]);
    let slot = hex_token_after(
        ev5_body_line("6f630f4b", "mov edx, dword ptr [edx + 0x8c]"),
        "edx + ",
    );
    assert_eq!(slot, SLOT_8C, "尾站经 CUnit 虚槽 +0x8c");
    ev5_body_line("6f630f51", "call edx");
    // 时长丢弃（`fstp st(0)`）与成功返回 esi。
    ev5_body_line("6f630f53", "fstp st(0)");
    ev5_body_line("6f630f55", "mov eax, esi");

    // 链上站表与摘要一致（arm 续段／包装／共享体／初始化体尾段）。
    let sites: Vec<u32> = creation::FUNNEL_STATIONS.iter().map(|s| s.0).collect();
    assert_eq!(
        sites,
        vec![0x6f1d_ef2e, 0x6f63_0f36, 0x6f65_a3be, 0x6f66_ceb9]
    );
    ev5_body_line("6f1def0d", "mov edx, dword ptr [ebp + 0x18]");

    // CreateUnitAtLoc 包装（E-0253 §3 薄包装转发）：loc 解析 FUN_6f1d0010 ＋ null 早退。
    assert_eq!(creation::FN_CREATE_UNIT_AT_LOC, 0x6f1d_ef50);
    assert_eq!(
        hex_token_after(ev5_body_line("6f1def59", "call"), "call "),
        0x6f1d_0010,
        "AtLoc 定位解析"
    );
    ev5_body_line("6f1def62", "jne 0x6f1def68");
    ev5_body_line("6f1def67", "ret");
    // ByName 两臂（本窗不接——产品入口在 q5_q6.rs，见消费注记四）：名→id 两体站。
    assert_eq!(
        hex_token_after(ev5_body_line("6f1defad", "call"), "call "),
        0x6f05_16f0
    );
    assert_eq!(
        hex_token_after(ev5_body_line("6f1defb5", "call"), "call "),
        0x6f1c_2870
    );
}

#[test]
fn creation_station_emits_trailing_stand() {
    // 宿主层：创建站登记 ⇒ 三站（出生→站立链两站＋0x502 包装尾站），序按引擎。
    let md = def_media();
    let mut attrs = UnitAttrState::new();
    let mut host = UnitAnimHost::new();
    host.sync(&[unit(1, 100, Some(&md))], 0);
    // 清空挂接站的 build_sprite 两站（S8.1–S8.2——与创建站分立，零变化）。
    let _ = host.get_mut(100).unwrap().anim.take_slot_calls();
    attrs.mark_birth_stand_pending(100, UnitBirthStandPending::default());
    host.take_requests(&mut attrs);
    let inst = host.get_mut(100).unwrap();
    let calls: Vec<(u32, u32, u32, u32)> = inst
        .anim
        .take_slot_calls()
        .iter()
        .map(|c| (c.slot, c.tag, c.flag, c.mode))
        .collect();
    assert_eq!(
        calls,
        vec![
            (SLOT_8C, 0, 0x200, 1),
            (SLOT_90, 4, 0, 1),
            (SLOT_8C, 4, 0, 0),
        ],
        "创建站三站：出生(0,0x200,1)→(4,0,1)→包装尾站(4,0,0)"
    );
    // 尾站旗 0 ⇒ 替换路截队（引擎同形）：环终态深 1、环头首 id＝stand、序列字回待初始化。
    assert_eq!(inst.anim.depth(), 1, "尾站替换路截队至深 1");
    assert_eq!(inst.anim.records()[0].first_id, 4, "环头＝stand 请求");
    assert!(inst.anim.seq().is_none(), "序列字回 0xfffe 待初始化");
    // 创建失败的等价面：无登记 ⇒ 零新增请求（调用方在 h==0 时不登记）。
    let _ = host.get_mut(100).unwrap().anim.take_slot_calls();
    host.take_requests(&mut attrs);
    assert_eq!(
        host.get_mut(100).unwrap().anim.take_slot_calls().len(),
        0,
        "无创建站登记 ⇒ 零新增请求（不重投尾站）"
    );
    // `create_station` 返回出生首站时长（def_media birth 3300 ms＝3.3 s）。
    let mut a = fresh(&md);
    assert!((a.create_station(&md) - 3.3).abs() < 1e-6, "出生首站时长");
}

#[test]
fn native_create_entries_register_creation_station() {
    let mut core = TickExecCore::new();
    // CreateUnit：成功 ⇒ 登记创建站载荷（句柄＝返回值）。
    let h = core
        .try_call(
            "CreateUnit",
            &[
                slot_h(PLAYER_HANDLE_BASE),
                slot_i(0x6866_6f6f),
                slot_r(100.0),
                slot_r(200.0),
                slot_r(270.0),
            ],
        )
        .expect("CreateUnit")
        .value;
    assert_ne!(h, 0);
    assert_eq!(
        core.unit_attrs().birth_stand_pending.get(&h),
        Some(&UnitBirthStandPending::default()),
        "arm 续段→0x502 包装→共享体 ⇒ 创建站登记"
    );
    // 取走即清（呈现宿主消费面）。
    assert_eq!(core.unit_attrs_mut().take_birth_stand_pending().len(), 1);
    assert!(core.unit_attrs().birth_stand_pending.is_empty());

    // CreateUnitAtLoc：loc 解包→尾调 arm（E-0253 §3）⇒ 同漏斗、同载荷。
    let loc = core
        .try_call("Location", &[slot_r(-5.5), slot_r(6.25)])
        .expect("Location")
        .value;
    let h2 = core
        .try_call(
            "CreateUnitAtLoc",
            &[
                slot_h(PLAYER_HANDLE_BASE + 1),
                slot_i(0x6f61_6e73),
                slot_h(loc),
                slot_r(90.0),
            ],
        )
        .expect("CreateUnitAtLoc")
        .value;
    assert_ne!(h2, 0);
    assert_ne!(h2, h);
    assert!(
        core.unit_attrs().birth_stand_pending.contains_key(&h2),
        "AtLoc 与 CreateUnit 同创建站登记"
    );
    assert_eq!(core.unit_attrs().birth_stand_pending.len(), 1);
    assert_eq!(core.unit_position(h2), Some([-5.5, 6.25]), "loc 解包坐标");
    core.unit_attrs_mut().take_birth_stand_pending();

    // 失败路径零新增请求：null 玩家（门 FUN_6f1d03d0，E-0251）／null 位置（FUN_6f1d0010）。
    let null_player = core
        .try_call(
            "CreateUnit",
            &[
                slot_h(0),
                slot_i(0x6866_6f6f),
                slot_r(1.0),
                slot_r(1.0),
                slot_r(0.0),
            ],
        )
        .expect("CreateUnit null player")
        .value;
    assert_eq!(null_player, 0, "null 玩家 ⇒ 静默返 null");
    let null_loc = core
        .try_call(
            "CreateUnitAtLoc",
            &[
                slot_h(PLAYER_HANDLE_BASE),
                slot_i(0x6866_6f6f),
                slot_h(0),
                slot_r(0.0),
            ],
        )
        .expect("CreateUnitAtLoc null loc")
        .value;
    assert_eq!(null_loc, 0, "null location ⇒ 返 null");
    assert!(
        core.unit_attrs().birth_stand_pending.is_empty(),
        "创建失败 ⇒ 零新增请求（包装空路径不投尾站）"
    );
}

// ═══════════════════════════
// (c) 死亡站接线（death_process_with_death_transition）
// ═══════════════════════════

/// 攻击目标面夹具（`attack_chain_e0257_e0247.rs::target_face` 同式机械形）。
fn bare_target(handle: u32) -> AttackTargetFace {
    AttackTargetFace {
        handle,
        damage: UnitDamageState::new(
            0,
            0,
            0,
            5.0,
            0,
            0xffff_ffff,
            0xffff_ffff,
            war3::world_runtime::receive_damage::LifeStat::new(10.0, 0.0, 30.0),
        ),
        decay: DecayUnitState::default(),
    }
}

#[test]
fn death_station_hookup_engine_order() {
    // **UANIM-W5 改置**（R141/UANIM-EV4 §(二) 引擎时序定谳；E-0247 增补三/四）：
    // 转移 `FUN_6f65ab50(1,1)`（站 0x6f65c51a∈FUN_6f65c480 守卫内）**先于** 0xD0164→
    // FUN_6f656da0 七步——ops[0]＝转移行、七步随序；实参＝宿主侧 (1,1)（R124 旧 (0,0)
    // ＝FUN_6f5c8a80 解挂体形，非本站）。
    let md = def_media();
    let inputs = DeathProcessInputs {
        dying: 7,
        killer: Some(9),
        flags_0x19: 0,
        bounty_gold: 0,
        bounty_stat_current: 0,
        dying_order_queue: 0,
    };
    let mut target = bare_target(7);
    let mut anim = fresh(&md);
    anim.side.f1fc = 0x20;
    // 调用方镜像＝**死亡前**旗域（转移站先于七步——0x100/0x20/0x200 已在＝本测试的
    // flags_5c 供给面；七步置位不在转移可见面由调用序承载）。
    let mut flags_5c = 0x320u32;
    let ext = DeathTransitionInputs {
        fn_6f46f040: 0,
        fn_6f631570: 1,
        fn_6f1e7af0: 0,
    };
    let report = death_process_with_death_transition(
        &inputs,
        &mut target,
        DeathAnimChannel {
            anim: &mut anim,
            media: &md,
            flags_5c: &mut flags_5c,
            f60_bit6: false,
            ext,
        },
    );
    // 序：ops[0]＝转移（前置），EmitUnitDeath（⑦）＝七步末行。
    let Some(DeathProcessOp::DeathTransitionDispatched { outcome }) = report.ops.first() else {
        panic!("首行＝死亡转移（引擎时序前置）");
    };
    assert!(matches!(
        report.ops.last(),
        Some(DeathProcessOp::EmitUnitDeath { .. })
    ));
    // (1,1) 形：arg0≠0 ⇒ 无 FUN_6f655ee0/FUN_6f6607d0 调用记录；arg1≠0 ⇒ 尾投 0xD0155。
    // 树序：0xD015A →（f1fc=0x20∧FUN_6f631570=1 ⇒ 0x1000 置）→ bit4/0xD0157 跳 →
    // 0x200 支投 0xD0159（0x1000 已置 ⇒ 跳 0xD0158）→ 0xD0154 → arg1≠0 投 0xD0155。
    assert_eq!(
        outcome.delivered,
        vec![MSG_0XD015A, 0xd0159, 0xd0154, MSG_DEATH],
        "(1,1)：D3 序＋arg1≠0 尾投死亡消息"
    );
    assert!(outcome.calls.contains(&DeathTransitionCall::Pre470ca0));
    assert!(!outcome.calls.contains(&DeathTransitionCall::Pre655ee0));
    assert!(!outcome.calls.contains(&DeathTransitionCall::Post6607d0));
    // flags_5c 镜像：0x1000 置（f1fc 门）＋0xD0159 DecayBone 站清 bit0／0x400、置 0x800。
    assert_eq!(flags_5c & 0x1000, 0x1000, "FUN_6f631570≠0 ⇒ flash 位");
    assert_eq!(flags_5c & 0x800, 0x800);
    assert_eq!(flags_5c & 0x400, 0);
    assert_eq!(flags_5c & 0x1, 0);
}

// ═══════════════════════════
// 字节门（静态探针站＋原字节；机械转写自 `probe_e0336c_unitanim_ev3_static.py`）
// ═══════════════════════════

/// 摘要行身份＋sha 钉（语料缺席时仍可跑——文本在库）。
#[test]
fn summary_identity_pins() {
    assert_eq!(sha256_lf(emu().as_bytes()), EMU_SHA256_LF);
    assert_eq!(sha256_lf(static_summary().as_bytes()), STATIC_SHA256_LF);
    let l0 = static_line_starting("[PASS] 0 ");
    assert!(l0.contains(GAME_DLL_SHA256), "static 行 0 基准哈希");
    let k0 = pass_line("K0");
    assert!(k0.contains(GAME_DLL_SHA256), "emu K0 基准哈希");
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
        GAME_DLL_SHA256,
        "Game.dll 基准哈希"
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

/// E8 调用站的目标体（`call rel32`）。
fn call_target(img: &PeImage, site: u32) -> u32 {
    assert_eq!(bytes_at(img, site, 1)[0], 0xe8, "站 {site:#010x} 非 E8");
    let rel = u32_at(img, site + 1) as i32;
    (site + 5).wrapping_add(rel as u32)
}

/// 纯字节针脚表（`(名, 站, 期望 hex)`；逐条＝探针 `bytes_at` 行机械转写）。
const PINS_EV3: &[(&str, u32, &str)] = &[
    // 行 3：建单位体 FUN_6f65a140 站 0x6f65a3be=call [eax+0x1ac]（实参序四推）。
    ("3_call_1ac", 0x6f65_a3be, "ff90ac010000"),
    ("3_push_1c", 0x6f65_a3ac, "ff751c8b"),
    ("3_push_18", 0x6f65_a3b7, "ff7518"),
    ("3_push_local", 0x6f65_a3ba, "51568b"),
    // 行 4：FUN_6f66c930 尾段 push 1/push 1/push edi。
    ("4_push1_a", 0x6f66_ce9a, "6a01"),
    ("4_push1_b", 0x6f66_cea2, "6a01"),
    ("4_push_edi", 0x6f66_ceae, "57"),
    // 行 5：门与请求站。
    ("5_gate_call_13c", 0x6f6a_6059, "ff903c010000"),
    ("5_gate_test", 0x6f6a_605f, "85c0"),
    ("5_b7d3_mov", 0x6f66_b7d3, "8b808c000000"),
    ("5_b7d9_call", 0x6f66_b7d9, "ffd0"),
    // 行 6：CUnit vt+0x13c 体 9B（死亡位取值器）。
    ("6_vt13c_body", 0x6f67_1fc0, "8b415cc1e80883e001"),
    // 行 7：CDestructable/CItem vt+0x13c 体头。
    ("7_d_vt13c_head", 0x6f63_5550, "558bec518b018d"),
    // 行 15–18：K4 pins（FUN_6f183a30）。
    ("15_entry_clear", 0x6f183_a5d, "25fffffffb"),
    ("15_residual", 0x6f183_a62, "81e70000000489"),
    ("16_and_800", 0x6f183_ad1, "2500080000"),
    ("16_or_edi", 0x6f183_ad9, "0bf8"),
    ("16_rec_flags", 0x6f183_ac9, "8bc181e200010000"),
    ("17_third_form", 0x6f183_b37, "f7df1bff83e70857"),
    ("18_rec_clear", 0x6f183_ae4, "81e13ff5ffff"),
    // 行 20：0xD01DA case——or 两式（真字节命中其一；两式不在 PINS 逐钉，测试体做或断言）。
    ("20_case_b", 0x6f407_7e2, "83e809"),
    // 行 25：复生体两路。
    ("25_jz", 0x6f6a_6139, "7426"),
    ("25_mov_8c", 0x6f6a_613b, "8b928c000000"),
    ("25_push_eax_90", 0x6f6a_6156, "508b8290000000"),
    (
        "25_arg1_0_form",
        0x6f6a_6161,
        "33c085ff6a010f94c0508b828c0000",
    ),
    // 行 26：生命写站（无效参 edi）。
    ("26_push_edi", 0x6f6a_60c4, "57"),
    ("26_lea_70", 0x6f6a_60c1, "8d4e70"),
    // 行 27：'lga+' 状态域写核 FUN_6f03ed40（产品无承载——字节面登记）。
    ("27_head", 0x6f03_ed43, "8b510c8b4908"),
    ("27_mov_94", 0x6f03_ed4e, "8b9094000000"),
    ("27_not", 0x6f03_ed57, "f6d0"),
    ("27_and", 0x6f03_ed60, "23c8"),
];

/// E8 调用站目标表（`(名, 站, 目标体)`；目标＝探针行内 struct.pack 表达式展开）。
const CALLS_EV3: &[(&str, u32, u32)] = &[
    ("4_birth_stand_call", 0x6f66_ceb9, 0x6f66_b7b0),
    ("17_setseq_call", 0x6f183_b3f, 0x6f12_fa70),
    ("21_d01da_case_call", 0x6f407_7f0, 0x6f3d_be50),
    ("26_lifewrite_call", 0x6f6a_60ca, 0x6f03_ed90),
];

#[test]
fn byte_gates_ev3() {
    let Some(data) = game_dll() else {
        return;
    };
    let img = PeImage::parse(&data).expect("Game.dll PE 解析");
    // 行 1：CUnit vt 六槽。
    for (slot, want) in [
        (0x13c, 0x6f67_1fc0),
        (0x40, 0x6f67_3c30),
        (0x1ac, 0x6f66_c930),
        (0x80, 0x6f67_c4d0),
        (0x8c, 0x6f67_bb90),
        (0x90, 0x6f67_5e90),
    ] {
        assert_eq!(u32_at(&img, VT_UNIT + slot), want, "vt+{slot:#x}");
    }
    // 行 23：'modelColor' 列名（[0x6f98aa8c]）。
    assert_eq!(bytes_at(&img, 0x6f98_aa8c, 10), b"modelColor", "行 23 列名");
    for (name, va, want) in PINS_EV3 {
        let want = want.to_string();
        let n = want.len() / 2;
        assert_eq!(hex(bytes_at(&img, *va, n)), want, "针脚 {name} @{va:#010x}");
    }
    for (name, site, target) in CALLS_EV3 {
        assert_eq!(
            call_target(&img, *site),
            *target,
            "E8 站 {name} @{site:#010x}"
        );
    }
    // 行 20：or 两式其一（探针原断言形）。
    let case_a = hex(bytes_at(&img, 0x6f407_79e, 7)) == "83e809740d8b01";
    let case_b = hex(bytes_at(&img, 0x6f407_7e2, 3)) == "83e809";
    assert!(
        case_a || case_b,
        "行 20 or 两式皆不命中（a={case_a} b={case_b}）"
    );
}

/// 摘要 vt 槽行（行 1）文本身份（字节门之外的机械锚——语料缺席时也断言）。
#[test]
fn static_summary_anchor_lines() {
    let l1 = static_line_starting("[PASS] 1 ");
    assert!(
        l1.contains("6f671fc0") && l1.contains("0x13c"),
        "行 1：{l1}"
    );
    let l19 = static_line_starting("[PASS] 19 ");
    assert!(l19.contains("24"), "行 19：{l19}");
    let l22 = static_line_starting("[PASS] 22 ");
    assert!(l22.contains("0xD01DA"), "行 22：{l22}");
    let l27 = static_line_starting("[PASS] 27 ");
    assert!(l27.contains("0x3f") && l27.contains("0x3c"), "行 27：{l27}");
}
