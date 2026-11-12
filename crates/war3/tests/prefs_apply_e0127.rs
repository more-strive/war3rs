//! E-0127 偏好应用分发逐 id 语义：`FUN_6f023310` 全 switch + 装载/批量/对局重应用路径。
//!
//! 证据：`evidence/summaries/e0032-prefs-{rw,sites,callers}.txt`（raw
//! `out-20261110064724-e32-prefs-rw-7sdr.json` 等）+ `evidence/summaries/e0106-gamma-chain.txt`
//! + 本地字节复核（gamma 常量 0x6f9517bc = 0.0f）。零桥，未投新 REA job。

mod common;

use common::sha256;
use std::path::Path;
use war3::prefs::{
    apply_action, apply_dispatch, ApplyAction, ApplySink, EngineProbe, LiveValues, ReapplyCompare,
    RuntimePreferences, ValueKind, APPLY_ACTIONS, BATCH_APPLY_ORDER, ENTRY_DATA,
    GAMEPLAY_REAPPLY_ORDER, MAX_ID, VA_AUDIO_TOGGLE, VA_CREEPFILTER_APPLY, VA_FUN_6F023E00,
    VA_FUN_6F0AB3B0, VA_FUN_6F0BE2D0, VA_FUN_6F0BF2F0, VA_FUN_6F771125, VA_GAMEPLAY_QUERY,
    VA_GAMMA_THUNK, VA_MODELDETAIL_APPLY, VA_MUSICVOLUME_SET, VA_PARTICLES_B, VA_PARTICLES_C,
    VA_PARTICLES_D, VA_PARTICLES_E, VA_PARTICLES_SET, VA_SCROLL_SETTER, VA_SFXVOLUME_SET,
    VA_TEXDEPTH_APPLY, VA_TEXDEPTH_QUERY,
};

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const GAME_DLL_LEN: usize = 13_187_048;

#[test]
fn game_dll_identity_matches_registry() {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    let mut hex = String::with_capacity(64);
    for b in sha256(&data) {
        hex.push_str(&format!("{b:02x}"));
    }
    assert_eq!(data.len(), GAME_DLL_LEN);
    assert_eq!(hex, GAME_DLL_SHA256);
}

/// gamma 换算常量字节定案（E-0127 勘误的物证）：
/// `.rdata` 0x6f9517b8=100.0f（除数）、0x6f9517bc=**0.0f**（加法项）、
/// 0x6f9517c0=0.0f64（无符号→double 修正）。e0032 raw 反编译文本的
/// `+ 0.2` 为反编译器伪影；E-0106 结论 `(100-v)/100` 由此字节背书。
/// RVA→文件偏移按 .rdata 节表换算（delta 0xc00，E-0009 口径）。
#[test]
fn gamma_constants_byte_verified() {
    let data = std::fs::read(Path::new(GAME_DLL)).expect("Game.dll 读取失败");
    let rdata = |rva: u32| -> u32 { rva - 0xc00 };
    let f32_at = |off: u32| -> f32 {
        f32::from_le_bytes(data[off as usize..off as usize + 4].try_into().unwrap())
    };
    let f64_at = |off: u32| -> f64 {
        f64::from_le_bytes(data[off as usize..off as usize + 8].try_into().unwrap())
    };
    assert_eq!(f32_at(rdata(0x951_7b8)), 100.0, "gamma 除数");
    assert_eq!(f32_at(rdata(0x951_7bc)), 0.0, "gamma 加法项（+0.2 为伪影）");
    assert_eq!(f64_at(rdata(0x951_7c0)), 0.0, "无符号→double 修正");
}

/// E-0032 定案的分支集合：29 项有分支，其余 50 项 NoBranch。
const BRANCH_IDS: [u32; 29] = [
    0x05, 0x06, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0e, 0x0f, 0x15, 0x16, 0x18, 0x19, 0x1a, 0x1b, 0x1c,
    0x1d, 0x1e, 0x1f, 0x20, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0x30, 0x38, 0x39, 0x3f,
];

#[test]
fn dispatch_table_membership_matches_e0032() {
    for id in BRANCH_IDS {
        assert!(
            !matches!(apply_action(id), Some(ApplyAction::NoBranch) | None),
            "id {id:#x} 应有分支"
        );
    }
    for id in 0..=MAX_ID {
        if BRANCH_IDS.contains(&id) {
            continue;
        }
        assert_eq!(
            apply_action(id),
            Some(&ApplyAction::NoBranch),
            "id {id:#x} 应为 NoBranch"
        );
    }
    assert_eq!(APPLY_ACTIONS.len(), MAX_ID as usize + 1);
}

/// 全部 12 项字符串型偏好无应用分支（与 `FUN_6f023300` 恒 0 一致，E-0032/E-0036）。
#[test]
fn string_kind_ids_never_dispatch() {
    let text_ids: Vec<u32> = (0..=MAX_ID)
        .filter(|&id| ENTRY_DATA[id as usize].kind == ValueKind::Text)
        .collect();
    assert_eq!(text_ids.len(), 12);
    for id in text_ids {
        assert_eq!(
            apply_action(id),
            Some(&ApplyAction::NoBranch),
            "字符串型 id {id:#x} 不应有应用分支"
        );
    }
}

/// 分支行与真档表项名称逐条对合（绑定 id ↔ 语义行 ↔ 注册表名）。
#[test]
fn branch_rows_bind_entry_names() {
    let expected: [(u32, &str, ApplyAction); 29] = [
        (0x05, "gamma", ApplyAction::Gamma),
        (0x06, "modeldetail", ApplyAction::ModelDetail),
        (0x08, "texquality", ApplyAction::TexQuality),
        (0x09, "miplevel", ApplyAction::MipLevel),
        (0x0a, "texcolordepth", ApplyAction::TexColorDepth),
        (0x0b, "particles", ApplyAction::Particles),
        (0x0c, "lights", ApplyAction::Lights),
        (0x0e, "unitshadows", ApplyAction::UnitShadows),
        (0x0f, "occlusion", ApplyAction::Occlusion),
        (0x15, "spellfilter", ApplyAction::SpellFilter),
        (0x16, "maxfps", ApplyAction::MaxFps),
        (0x18, "positional", ApplyAction::AudioApply),
        (0x19, "environmental", ApplyAction::AudioApply),
        (0x1a, "music", ApplyAction::AudioApply),
        (0x1b, "musicvolume", ApplyAction::MusicVolume),
        (0x1c, "sfx", ApplyAction::AudioApply),
        (0x1d, "sfxvolume", ApplyAction::SfxVolume),
        (0x1e, "ambient", ApplyAction::AudioApply),
        (0x1f, "movement", ApplyAction::AudioApply),
        (0x20, "unit", ApplyAction::AudioApply),
        (0x27, "mousescroll", ApplyAction::MouseScroll),
        (0x28, "mousescrolldisable", ApplyAction::MouseScrollDisable),
        (0x29, "keyscroll", ApplyAction::KeyScroll),
        (0x2a, "tooltips", ApplyAction::Tooltips),
        (0x2b, "healthbars", ApplyAction::HealthBars),
        (0x30, "inputsprocket", ApplyAction::InputSprocket),
        (0x38, "allyFilter", ApplyAction::AllyFilter),
        (0x39, "creepFilter", ApplyAction::CreepFilter),
        (0x3f, "autosaveReplay", ApplyAction::AutosaveReplay),
    ];
    for (id, name, action) in expected {
        assert_eq!(ENTRY_DATA[id as usize].name, name, "id {id:#x} 名称漂移");
        assert_eq!(apply_action(id), Some(&action), "id {id:#x} 语义行漂移");
    }
}

fn probe_32bit(present: bool) -> EngineProbe {
    EngineProbe {
        texcolordepth_32bit: true,
        gameplay_object_present: present,
    }
}

fn calls_of(record: &war3::prefs::DispatchRecord) -> Vec<(u32, war3::prefs::CallArg)> {
    record
        .calls
        .iter()
        .flatten()
        .map(|c| (c.callee, c.arg))
        .collect()
}

/// case 5 gamma：(100-30)/100 = 0.7（字节复核：0x6f9517bc = 0.0f，非 e0032 raw 文本的 +0.2）。
#[test]
fn gamma_case5_transform() {
    let record = apply_dispatch(&probe_32bit(false), 5, 30);
    assert!(record.returned);
    assert_eq!(
        calls_of(&record),
        vec![(VA_GAMMA_THUNK, war3::prefs::CallArg::Float(0.7))]
    );
    let record = apply_dispatch(&probe_32bit(false), 5, 0);
    assert!(record.returned);
    assert_eq!(
        calls_of(&record),
        vec![(VA_GAMMA_THUNK, war3::prefs::CallArg::Float(1.0))]
    );
}

/// case 0xb particles：0→0.25、1→0.5、2→0.9、其余→1.0（32 位浮点位形直取），五连调用。
#[test]
fn particles_case11_float_table() {
    let expected = [
        f32::from_bits(0x3e80_0000),
        f32::from_bits(0x3f00_0000),
        f32::from_bits(0x3f66_6666),
        f32::from_bits(0x3f80_0000),
    ];
    for (value, want) in [
        (0, expected[0]),
        (1, expected[1]),
        (2, expected[2]),
        (3, expected[3]),
        (0xff, expected[3]),
    ] {
        let record = apply_dispatch(&probe_32bit(false), 0xb, value);
        assert!(record.returned, "particles v={value} 应返回 1");
        let calls = calls_of(&record);
        assert_eq!(calls.len(), 5);
        assert_eq!(
            calls[0],
            (VA_PARTICLES_SET, war3::prefs::CallArg::Float(want))
        );
        assert_eq!(calls[1], (VA_PARTICLES_B, war3::prefs::CallArg::Bare));
        assert_eq!(calls[2], (VA_PARTICLES_C, war3::prefs::CallArg::Bare));
        assert_eq!(calls[3], (VA_PARTICLES_D, war3::prefs::CallArg::Bare));
        assert_eq!(calls[4], (VA_PARTICLES_E, war3::prefs::CallArg::Bare));
    }
}

/// case 0x1b/0x1d 音量换算 v/100。
#[test]
fn volume_transforms_divide_by_100() {
    let record = apply_dispatch(&probe_32bit(false), 0x1b, 45);
    assert!(record.returned);
    assert_eq!(
        calls_of(&record),
        vec![(VA_MUSICVOLUME_SET, war3::prefs::CallArg::Float(0.45))]
    );
    let record = apply_dispatch(&probe_32bit(false), 0x1d, 100);
    assert!(record.returned);
    assert_eq!(
        calls_of(&record),
        vec![(VA_SFXVOLUME_SET, war3::prefs::CallArg::Float(1.0))]
    );
}

/// case 6 守卫：v<3 才应用，否则返回 0 无调用（无符号比较）。
#[test]
fn modeldetail_guard_value_lt_3() {
    for v in [0, 1, 2] {
        let record = apply_dispatch(&probe_32bit(false), 6, v);
        assert!(record.returned, "modeldetail v={v} 应返回 1");
        assert_eq!(
            calls_of(&record),
            vec![(VA_MODELDETAIL_APPLY, war3::prefs::CallArg::Bare)]
        );
    }
    for v in [3, 4, 0xffff_ffffu32 as i32] {
        let record = apply_dispatch(&probe_32bit(false), 6, v);
        assert!(!record.returned, "modeldetail v={v} 应回落 0");
        assert_eq!(calls_of(&record), vec![]);
    }
}

/// case 0xa：v ∈ {0x10, 0x20} 才有效；当前档已满足返回 1 无施加，否则施加后返回 1。
#[test]
fn texcolordepth_guard_and_state_matrix() {
    for v in [0, 8, 0x11, 0x30, -1] {
        let record = apply_dispatch(&probe_32bit(false), 0xa, v);
        assert!(!record.returned, "texcolordepth v={v:#x} 应拒绝");
        assert_eq!(calls_of(&record), vec![]);
    }
    // v=0x10（16 位档）：当前 32 位 → 施加；当前 16 位 → 已满足。
    let record = apply_dispatch(&probe_32bit(false), 0xa, 0x10);
    assert!(record.returned);
    assert_eq!(
        calls_of(&record),
        vec![
            (VA_TEXDEPTH_QUERY, war3::prefs::CallArg::Bare),
            (VA_TEXDEPTH_APPLY, war3::prefs::CallArg::Bare),
        ]
    );
    let mut satisfied = probe_32bit(false);
    satisfied.texcolordepth_32bit = false;
    let record = apply_dispatch(&satisfied, 0xa, 0x10);
    assert!(record.returned);
    assert_eq!(
        calls_of(&record),
        vec![(VA_TEXDEPTH_QUERY, war3::prefs::CallArg::Bare)]
    );
    // v=0x20（32 位档）：当前 32 位 → 已满足。
    let record = apply_dispatch(&probe_32bit(false), 0xa, 0x20);
    assert!(record.returned);
    assert_eq!(
        calls_of(&record),
        vec![(VA_TEXDEPTH_QUERY, war3::prefs::CallArg::Bare)]
    );
}

/// 对局对象守卫族：对象缺席 → 守卫失败返回 0 无施加；在场 → 施加。
#[test]
fn gameplay_object_guard_family() {
    let absent = EngineProbe {
        texcolordepth_32bit: true,
        gameplay_object_present: false,
    };
    let present = EngineProbe {
        texcolordepth_32bit: true,
        gameplay_object_present: true,
    };
    // 0x27 mousescroll：守卫失败无调用；在场两连施加。
    let record = apply_dispatch(&absent, 0x27, 50);
    assert!(!record.returned);
    assert_eq!(
        calls_of(&record),
        vec![(VA_GAMEPLAY_QUERY, war3::prefs::CallArg::Bare)]
    );
    let record = apply_dispatch(&present, 0x27, 50);
    assert!(record.returned);
    assert_eq!(
        calls_of(&record),
        vec![
            (VA_GAMEPLAY_QUERY, war3::prefs::CallArg::Bare),
            (VA_SCROLL_SETTER, war3::prefs::CallArg::Float(0.5)),
            (0x6f34_61e0, war3::prefs::CallArg::Float(0.5)),
        ]
    );
    // 0x28 mousescrolldisable：在场 → +0x30 写原值。
    let record = apply_dispatch(&present, 0x28, 1);
    assert!(record.returned);
    assert_eq!(
        record.write,
        Some(war3::prefs::ObjectWrite {
            source: war3::prefs::ObjectSource::ScrollSetter,
            offset: 0x30,
            value: 1,
        })
    );
    let record = apply_dispatch(&absent, 0x28, 1);
    assert!(!record.returned);
    assert_eq!(record.write, None);
    // 0x2a/0x2b/0x3f 写偏移逐项。
    for (id, offset) in [(0x2a, 0x1d0), (0x2b, 0x1d8), (0x3f, 0x1d4)] {
        let record = apply_dispatch(&present, id, 1);
        assert!(record.returned, "id {id:#x} 在场应返回 1");
        assert_eq!(
            record.write,
            Some(war3::prefs::ObjectWrite {
                source: war3::prefs::ObjectSource::GameplayQuery,
                offset,
                value: 1,
            }),
            "id {id:#x} 写偏移漂移"
        );
    }
}

/// case 0x38/0x39：施加后仍返回 0（伪码直译）；0x30 恒 1 无调用。
#[test]
fn filter_cases_return_zero_and_inputsprocket_returns_one() {
    let present = probe_32bit(true);
    let record = apply_dispatch(&present, 0x38, 1);
    assert!(!record.returned, "0x38 施加后仍返回 0");
    assert_eq!(
        calls_of(&record),
        vec![
            (VA_GAMEPLAY_QUERY, war3::prefs::CallArg::Bare),
            (0x6f34_d480, war3::prefs::CallArg::Int(1)),
        ]
    );
    let record = apply_dispatch(&present, 0x39, 2);
    assert!(!record.returned, "0x39 施加后仍返回 0");
    assert_eq!(
        calls_of(&record),
        vec![
            (VA_GAMEPLAY_QUERY, war3::prefs::CallArg::Bare),
            (VA_CREEPFILTER_APPLY, war3::prefs::CallArg::Int(2)),
        ]
    );
    let record = apply_dispatch(&present, 0x30, 7);
    assert!(record.returned, "0x30 恒返回 1");
    assert_eq!(calls_of(&record), vec![]);
    assert_eq!(record.write, None);
}

/// 域外 id：负 id、0x4f、0x50 及无分支域（0..4、0x40..0x4e）返回 0 无调用。
#[test]
fn out_of_domain_ids_return_zero() {
    let probe = probe_32bit(true);
    for id in [-1i32, -100, 0, 1, 4, 0x07, 0x0d, 0x10, 0x40, 0x4e] {
        let record = apply_dispatch(&probe, id, 1);
        assert!(!record.returned, "id {id:#x} 应回落 0");
        assert_eq!(calls_of(&record), vec![], "id {id:#x} 不应有调用");
        assert_eq!(record.write, None);
    }
    for id in [0x4fi32, 0x50, 0x51, 0x1000] {
        let record = apply_dispatch(&probe, id, 1);
        assert!(!record.returned, "id {id:#x} 应回落 0");
        assert_eq!(calls_of(&record), vec![]);
    }
}

/// `FUN_6f026df0` 批量应用序逐项对合 + 行为（前置未追踪 + 尾调恒触发 + 0x30 恒 1）。
#[test]
fn batch_apply_order_matches_fun_6f026df0() {
    assert_eq!(
        BATCH_APPLY_ORDER,
        [
            0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x18, 0x19, 0x05, 0x09, 0x0a, 0x0b, 0x15,
            0x16, 0x30,
        ]
    );
    let mut prefs = RuntimePreferences::new();
    let probe = probe_32bit(false);
    let mut sink = ApplySink::default();
    let out = prefs.apply_batch(&probe, &mut sink);
    assert_eq!(out.len(), 16);
    // 0x30 inputsprocket 恒 1；0x1a..0x20 音频族恒 1；gamma/miplevel/texcolordepth(拒绝)/
    // particles/spellfilter/maxfps 全部返回 1（0x0a v=16 拒绝 → false）。
    assert_eq!(out[15].dispatched, Some(true), "0x30 恒 1");
    // 16 项全部返回 1：0x0a texcolordepth 默认 16（=0x10）在守卫域内，返回 1。
    for (i, o) in out.iter().enumerate().take(15) {
        assert_eq!(
            o.dispatched,
            Some(true),
            "第 {i} 项 id {:#x}",
            BATCH_APPLY_ORDER[i]
        );
    }
    assert_eq!(
        sink.untraced.first(),
        Some(&VA_FUN_6F023E00),
        "前置 FUN_6f023e00"
    );
    let tail_ticks = sink
        .untraced
        .iter()
        .filter(|&&v| v == VA_FUN_6F771125)
        .count();
    assert_eq!(tail_ticks, 16, "FUN_6f023240 尾调每项恒触发");
    // 音频族 7 项 + gamma + miplevel + particles + spellfilter + maxfps 均有施加调用。
    assert!(sink.calls.iter().any(|c| c.callee == VA_AUDIO_TOGGLE));
    assert!(sink.calls.iter().any(|c| c.callee == VA_GAMMA_THUNK));
    assert!(sink.calls.iter().any(|c| c.callee == VA_PARTICLES_SET));
}

/// `FUN_6f38e650` 重应用序与比较来源逐项对合 + 行为。
#[test]
fn gameplay_reapply_order_and_fixups() {
    let expected: [(u32, ReapplyCompare); 7] = [
        (0x27, ReapplyCompare::ScrollSpeed),
        (0x28, ReapplyCompare::GameplayFlag),
        (0x29, ReapplyCompare::ScrollSpeed),
        (0x2a, ReapplyCompare::GameplayFlag),
        (0x2b, ReapplyCompare::GameplayFlag),
        (0x3b, ReapplyCompare::GameplayFlag),
        (0x2d, ReapplyCompare::GameplayFlag),
    ];
    assert_eq!(GAMEPLAY_REAPPLY_ORDER.len(), expected.len());
    for (spec, (id, compare)) in GAMEPLAY_REAPPLY_ORDER.iter().zip(expected) {
        assert_eq!((spec.id, spec.compare), (id, compare));
    }
    // 0x3b subgrouporder / 0x2d formationtoggle 不在 switch 内：分派恒 0 无引擎调用。
    for id in [0x3b, 0x2d] {
        assert_eq!(apply_action(id), Some(&ApplyAction::NoBranch));
    }

    let mut prefs = RuntimePreferences::new();
    let probe = probe_32bit(true);
    let mut sink = ApplySink::default();
    let live = LiveValues {
        scroll_speed: 50,
        gameplay_flag: 0,
    };
    // 预置缓存：mousescroll=30（≠实时 50 → 触发）、keyscroll=50（=实时 → 不触发）、
    // tooltips=1（≠实时 0 → 触发）、healthbars=0（=实时 → 不触发）。
    assert!(prefs.write_int(0x27, 30));
    assert!(prefs.write_int(0x29, 50));
    assert!(prefs.write_int(0x2a, 1));
    assert!(prefs.write_int(0x2b, 0));
    let out = prefs.apply_gameplay_reapply(&probe, &live, &mut sink);
    assert_eq!(out.len(), 7);
    assert_eq!(
        out[0],
        war3::prefs::ReapplyOutcome {
            id: 0x27,
            differed: true,
            dispatched: Some(true)
        }
    );
    // 0x28: 缓存 read_int 物化默认 0，实时 0 → 相等不触发。
    assert_eq!(
        out[1],
        war3::prefs::ReapplyOutcome {
            id: 0x28,
            differed: false,
            dispatched: None
        }
    );
    assert_eq!(
        out[2],
        war3::prefs::ReapplyOutcome {
            id: 0x29,
            differed: false,
            dispatched: None
        }
    );
    assert_eq!(out[3].differed, true);
    assert_eq!(out[4].differed, false);
    assert_eq!(out[5].differed, false, "0x3b 缓存默认 0 = 标志 0");
    assert_eq!(
        out[6],
        war3::prefs::ReapplyOutcome {
            id: 0x2d,
            differed: true,
            dispatched: Some(false)
        },
        "0x2d 缓存物化默认 1 ≠ 标志 0 → 触发；分派 NoBranch 恒 0"
    );

    // 修正形状：0x27 滚动项 FUN_6f0ab3b0(30,0)（不除 100）；0x2a/0x2d 标志项缓存 1 → FUN_6f0be2d0(0x20)。
    let fixups: Vec<(u32, war3::prefs::CallArg)> = sink
        .calls
        .iter()
        .filter(|c| {
            matches!(
                c.callee,
                VA_FUN_6F0AB3B0 | VA_FUN_6F0BE2D0 | VA_FUN_6F0BF2F0
            )
        })
        .map(|c| (c.callee, c.arg))
        .collect();
    assert_eq!(
        fixups,
        vec![
            (VA_FUN_6F0AB3B0, war3::prefs::CallArg::Float(30.0)),
            (VA_FUN_6F0BE2D0, war3::prefs::CallArg::Int(0x20)),
            (VA_FUN_6F0BE2D0, war3::prefs::CallArg::Int(0x20)),
        ]
    );
    // 0x2a 分派本身施加：写 +0x1d0。
    assert!(sink.writes.contains(&war3::prefs::ObjectWrite {
        source: war3::prefs::ObjectSource::GameplayQuery,
        offset: 0x1d0,
        value: 1,
    }));
    // 前置：FUN_6f023e00 + FUN_6f0ab3b0 预lude（宿主字节未建模，形状登记）。
    assert!(sink.untraced.contains(&VA_FUN_6F023E00));
    assert!(sink.untraced.contains(&VA_FUN_6F0AB3B0));
}

/// 守卫对象缺席：`FUN_6f38e650` 全跳过（伪码：`FUN_6f34f3a0()==0` 直接返回）。
#[test]
fn gameplay_reapply_skipped_without_object() {
    let mut prefs = RuntimePreferences::new();
    let probe = EngineProbe {
        texcolordepth_32bit: true,
        gameplay_object_present: false,
    };
    let mut sink = ApplySink::default();
    let live = LiveValues {
        scroll_speed: 1,
        gameplay_flag: 1,
    };
    let out = prefs.apply_gameplay_reapply(&probe, &live, &mut sink);
    assert!(out.is_empty());
    assert!(sink.calls.is_empty());
    assert!(sink.untraced.is_empty());
}

/// `FUN_6f023240` 接线：字符串型走 `FUN_6f023300` 恒 0；越界不分发；尾调恒触发。
#[test]
fn apply_loaded_wiring() {
    let mut prefs = RuntimePreferences::new();
    let probe = probe_32bit(false);
    let mut sink = ApplySink::default();

    // 字符串型 id 0x40 userbnet：分派 Some(false)。
    let out = prefs.apply_loaded(&probe, 0x40, &mut sink);
    assert_eq!(out.and_then(|o| o.dispatched), Some(false));
    // 整型 id 5 gamma：分派 Some(true)。
    let out = prefs.apply_loaded(&probe, 5, &mut sink);
    assert_eq!(out.and_then(|o| o.dispatched), Some(true));
    // 越界：None（但尾调仍登记）。
    let out = prefs.apply_loaded(&probe, 0x4f, &mut sink);
    assert!(out.is_none());
    let out = prefs.apply_loaded(&probe, -1, &mut sink);
    assert!(out.is_none());
    assert_eq!(
        sink.untraced
            .iter()
            .filter(|&&v| v == VA_FUN_6F771125)
            .count(),
        4,
        "四条路径各一次尾调"
    );
}
