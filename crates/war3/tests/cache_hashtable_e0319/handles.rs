//! E-0319 契约 H4（67 独立核心：统一句柄表＋存活门、跨类型覆盖与销毁防悬空）与
//! H5（5 共享核心：tag 2..6 门、无门直写、5×5 矩阵与 67 型共存）验收。

use std::collections::BTreeSet;

use war3::script_runtime::stream_vm::NativeBridge;
use war3::script_runtime::tick_exec::PLAYER_HANDLE_BASE;
use war3::world_runtime::cache_hashtable::{
    ConstGate, HandleValueTable, SharedHandleKind, TAG_INDEPENDENT_CORE,
};

use super::{core_with_strings, parse_static_roster, slot_b, slot_h, slot_i, slot_r, slot_s};

#[test]
fn h4_emu_vectors_and_bridge_liveness_and_cross_type() {
    // 1. 重放 B-1/B-2/B-3 与 F2 真字节向量（模型层）。
    let mut tbl = HandleValueTable::new();
    assert!(tbl.save_independent(&ConstGate(true), 10, 20, 0x1234_0000));
    assert_eq!(tbl.write_log().len(), 1);
    assert_eq!(
        tbl.write_log()[0],
        (10, 20, 0x1234_0000, TAG_INDEPENDENT_CORE)
    );
    // B-3：gate=0 不写、保留原槽。
    assert!(!tbl.save_independent(&ConstGate(false), 10, 20, 0xDEAD_BEEF_u32 as i32));
    assert_eq!(tbl.write_log().len(), 1);
    // F2：存活门 0 -> None（eax=0x0），存活门 1 -> Some（eax=0xdead00）。
    assert!(tbl.save_independent(&ConstGate(true), 10, 21, 0x00DE_AD00));
    assert_eq!(tbl.load_independent(&ConstGate(false), 10, 21), None);
    assert_eq!(
        tbl.load_independent(&ConstGate(true), 10, 21),
        Some(0x00DE_AD00)
    );

    // 2. 经 JASS 桥测试各域活句柄：跨类型不判型＋覆盖＋销毁后防悬空返 null。
    let mut c = core_with_strings(&["", "Abilities\\Spells\\Human\\Heal\\HealTarget.mdl"]);
    let ht = c.try_call("InitHashtable", &[]).unwrap().value;

    let timer = c.try_call("CreateTimer", &[]).unwrap().value;
    let group = c.try_call("CreateGroup", &[]).unwrap().value;
    let loc = c
        .try_call("Location", &[slot_r(10.0), slot_r(20.0)])
        .unwrap()
        .value;
    let quest = c.try_call("CreateQuest", &[]).unwrap().value;
    let eff = c
        .try_call("AddSpecialEffect", &[slot_s(1), slot_r(0.0), slot_r(0.0)])
        .unwrap()
        .value;
    let item = c
        .try_call(
            "CreateItem",
            &[
                slot_i(u32::from_be_bytes(*b"phea") as i32),
                slot_r(0.0),
                slot_r(0.0),
            ],
        )
        .unwrap()
        .value;
    let unit = c
        .try_call(
            "CreateUnit",
            &[
                slot_h(PLAYER_HANDLE_BASE),
                slot_i(u32::from_be_bytes(*b"hfoo") as i32),
                slot_r(0.0),
                slot_r(0.0),
                slot_r(0.0),
            ],
        )
        .unwrap()
        .value;
    let player0 = PLAYER_HANDLE_BASE;

    for (label, h) in [
        ("timer", timer),
        ("group", group),
        ("loc", loc),
        ("quest", quest),
        ("eff", eff),
        ("item", item),
        ("unit", unit),
    ] {
        assert_ne!(h, 0, "{label} handle nonzero");
    }

    // 跨类型读无类型门：SaveUnitHandle -> LoadTimerHandle 返同一句柄。
    assert_eq!(
        c.try_call(
            "SaveUnitHandle",
            &[slot_h(ht), slot_i(1), slot_i(1), slot_h(unit)]
        )
        .unwrap()
        .value,
        1
    );
    assert_eq!(
        c.try_call("LoadTimerHandle", &[slot_h(ht), slot_i(1), slot_i(1)])
            .unwrap()
            .value,
        unit
    );
    // 跨类型同键覆盖：SaveTimerHandle 覆盖原 unit，LoadUnitHandle 读回 timer。
    assert_eq!(
        c.try_call(
            "SaveTimerHandle",
            &[slot_h(ht), slot_i(1), slot_i(1), slot_h(timer)]
        )
        .unwrap()
        .value,
        1
    );
    assert_eq!(
        c.try_call("LoadUnitHandle", &[slot_h(ht), slot_i(1), slot_i(1)])
            .unwrap()
            .value,
        timer
    );

    // 标量与句柄互不干扰（同 parent=1, child=1）。
    c.try_call(
        "SaveInteger",
        &[slot_h(ht), slot_i(1), slot_i(1), slot_i(9876)],
    )
    .unwrap();
    assert_eq!(
        c.try_call("LoadInteger", &[slot_h(ht), slot_i(1), slot_i(1)])
            .unwrap()
            .value,
        9876
    );
    assert_eq!(
        c.try_call("LoadTimerHandle", &[slot_h(ht), slot_i(1), slot_i(1)])
            .unwrap()
            .value,
        timer
    );

    // 存入各域活句柄，随后逐一销毁并校验 Load 防悬空返 null。
    let live_slots = [
        (
            10,
            "SaveTimerHandle",
            "LoadTimerHandle",
            "DestroyTimer",
            timer,
        ),
        (
            11,
            "SaveGroupHandle",
            "LoadGroupHandle",
            "DestroyGroup",
            group,
        ),
        (
            12,
            "SaveLocationHandle",
            "LoadLocationHandle",
            "RemoveLocation",
            loc,
        ),
        (
            13,
            "SaveQuestHandle",
            "LoadQuestHandle",
            "DestroyQuest",
            quest,
        ),
        (15, "SaveItemHandle", "LoadItemHandle", "RemoveItem", item),
        (16, "SaveUnitHandle", "LoadUnitHandle", "RemoveUnit", unit),
    ];
    for (ck, save_n, load_n, destroy_n, h) in live_slots {
        assert_eq!(
            c.try_call(save_n, &[slot_h(ht), slot_i(5), slot_i(ck), slot_h(h)])
                .unwrap()
                .value,
            1,
            "save live {save_n}"
        );
        assert_eq!(
            c.try_call(load_n, &[slot_h(ht), slot_i(5), slot_i(ck)])
                .unwrap()
                .value,
            h,
            "load live {load_n}"
        );
        c.try_call(destroy_n, &[slot_h(h)]).unwrap();
        assert_eq!(
            c.try_call(load_n, &[slot_h(ht), slot_i(5), slot_i(ck)])
                .unwrap()
                .value,
            0,
            "dangling {load_n} after {destroy_n} must return null"
        );
        // 销毁后重新 Save 被门拒（false）。
        assert_eq!(
            c.try_call(
                save_n,
                &[slot_h(ht), slot_i(5), slot_i(ck + 100), slot_h(h)]
            )
            .unwrap()
            .value,
            0,
            "re-save dead {save_n} must be rejected"
        );
    }

    // 特效（E-0313 E3）：默认 DestroyEffect 进 TimedDeathAnim 仍存活；宿主已死＋dur==0 进
    // ImmediateDestroy（vt+0x5c）后 LoadEffectHandle 返 null 且重 Save 被门拒。
    assert_eq!(
        c.try_call(
            "SaveEffectHandle",
            &[slot_h(ht), slot_i(5), slot_i(14), slot_h(eff)]
        )
        .unwrap()
        .value,
        1
    );
    c.try_call("DestroyEffect", &[slot_h(eff)]).unwrap();
    assert_eq!(
        c.try_call("LoadEffectHandle", &[slot_h(ht), slot_i(5), slot_i(14)])
            .unwrap()
            .value,
        eff,
        "TimedDeathAnim branch remains alive until expiry"
    );
    let eff_imm = c
        .try_call("AddSpecialEffect", &[slot_s(1), slot_r(0.0), slot_r(0.0)])
        .unwrap()
        .value;
    {
        let rec = c.fx_env_mut().effects.records.get_mut(&eff_imm).unwrap();
        rec.domain.state_14 = 0x8000_0000;
        rec.death_anim_duration = 0.0;
    }
    assert_eq!(
        c.try_call(
            "SaveEffectHandle",
            &[slot_h(ht), slot_i(5), slot_i(17), slot_h(eff_imm)]
        )
        .unwrap()
        .value,
        1
    );
    c.try_call("DestroyEffect", &[slot_h(eff_imm)]).unwrap();
    assert_eq!(
        c.try_call("LoadEffectHandle", &[slot_h(ht), slot_i(5), slot_i(17)])
            .unwrap()
            .value,
        0,
        "ImmediateDestroy effect must return null"
    );
    assert_eq!(
        c.try_call(
            "SaveEffectHandle",
            &[slot_h(ht), slot_i(5), slot_i(117), slot_h(eff_imm)]
        )
        .unwrap()
        .value,
        0,
        "re-save ImmediateDestroy effect must be rejected"
    );

    // 伪造死句柄 Save 被门拒，且不覆盖已有活玩家槽。
    assert_eq!(
        c.try_call(
            "SavePlayerHandle",
            &[slot_h(ht), slot_i(6), slot_i(1), slot_h(player0)]
        )
        .unwrap()
        .value,
        1
    );
    assert_eq!(
        c.try_call(
            "SavePlayerHandle",
            &[slot_h(ht), slot_i(6), slot_i(1), slot_h(0x55AA_1122)]
        )
        .unwrap()
        .value,
        0
    );
    assert_eq!(
        c.try_call("LoadPlayerHandle", &[slot_h(ht), slot_i(6), slot_i(1)])
            .unwrap()
            .value,
        player0
    );

    // HaveSavedHandle / RemoveSavedHandle 只作用句柄表，不伤同键 Integer。
    c.try_call(
        "SaveInteger",
        &[slot_h(ht), slot_i(6), slot_i(1), slot_i(33)],
    )
    .unwrap();
    assert_eq!(
        c.try_call("HaveSavedHandle", &[slot_h(ht), slot_i(6), slot_i(1)])
            .unwrap()
            .value,
        1
    );
    c.try_call("RemoveSavedHandle", &[slot_h(ht), slot_i(6), slot_i(1)])
        .unwrap();
    assert_eq!(
        c.try_call("HaveSavedHandle", &[slot_h(ht), slot_i(6), slot_i(1)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        c.try_call("LoadInteger", &[slot_h(ht), slot_i(6), slot_i(1)])
            .unwrap()
            .value,
        33
    );
}

#[test]
fn h5_shared_five_tag_matrix_and_coexistence_with_67() {
    // 1. 重放 F1 与 B-5 真字节向量（模型层）。
    let mut tbl = HandleValueTable::new();
    assert!(tbl.save_shared(1, 1, SharedHandleKind::Lightning, 0x00C0_FFEE));
    assert_eq!(tbl.load_shared(1, 1, SharedHandleKind::FogState), None);
    assert!(tbl.save_shared(1, 2, SharedHandleKind::FogState, 0x00C0_FFEE));
    assert_eq!(
        tbl.load_shared(1, 2, SharedHandleKind::FogState),
        Some(0x00C0_FFEE)
    );

    // 2. 经 JASS 桥验证 5 共享型 5×5 tag 矩阵（含 B-5 无门直写：任意非活句柄也能写入读回）。
    let mut c = core_with_strings(&[""]);
    let ht = c.try_call("InitHashtable", &[]).unwrap().value;

    let shared = [
        (
            "SaveTextTagHandle",
            "LoadTextTagHandle",
            SharedHandleKind::TextTag,
            0x2000_0002,
        ),
        (
            "SaveLightningHandle",
            "LoadLightningHandle",
            SharedHandleKind::Lightning,
            0x3000_0003,
        ),
        (
            "SaveImageHandle",
            "LoadImageHandle",
            SharedHandleKind::Image,
            0x4000_0004,
        ),
        (
            "SaveUbersplatHandle",
            "LoadUbersplatHandle",
            SharedHandleKind::Ubersplat,
            0x5000_0005,
        ),
        (
            "SaveFogStateHandle",
            "LoadFogStateHandle",
            SharedHandleKind::FogState,
            0x00C0_FFEE,
        ),
    ];

    for (i, &(save_n, _, kind, val)) in shared.iter().enumerate() {
        let ck = (i + 1) as i32;
        // B-5：共享 Save 绕过类型门，非注册句柄值照样写成功。
        assert_eq!(
            c.try_call(save_n, &[slot_h(ht), slot_i(100), slot_i(ck), slot_h(val)])
                .unwrap()
                .value,
            1,
            "{save_n} bypasses type gate"
        );
        for &(_, load_n, req_kind, _) in &shared {
            let got = c
                .try_call(load_n, &[slot_h(ht), slot_i(100), slot_i(ck)])
                .unwrap()
                .value;
            let expected = if req_kind == kind { val } else { 0 };
            assert_eq!(
                got, expected,
                "stored={:?} req={:?} ({load_n})",
                kind, req_kind
            );
        }
    }

    // 3. 与 67 型共存于同一句柄表：
    //    (a) 67 型写 tag=1 -> 5 共享型 Load 全部 tag 失配返 0。
    let timer = c.try_call("CreateTimer", &[]).unwrap().value;
    assert_eq!(
        c.try_call(
            "SaveTimerHandle",
            &[slot_h(ht), slot_i(200), slot_i(1), slot_h(timer)]
        )
        .unwrap()
        .value,
        1
    );
    for &(_, load_n, _, _) in &shared {
        assert_eq!(
            c.try_call(load_n, &[slot_h(ht), slot_i(200), slot_i(1)])
                .unwrap()
                .value,
            0,
            "{load_n} rejects tag=1 slot"
        );
    }

    //    (b) 5 共享型写 tag=6 覆盖同一键 -> 若存量是活句柄，67 型 Load 不校验 tag 且过存活门返原值；
    //        若存量非活句柄，67 型 Load 被存活门拒返 0，而对应共享型 Load 仍返原值。
    assert_eq!(
        c.try_call(
            "SaveFogStateHandle",
            &[slot_h(ht), slot_i(200), slot_i(1), slot_h(timer)]
        )
        .unwrap()
        .value,
        1
    );
    assert_eq!(
        c.try_call("LoadTimerHandle", &[slot_h(ht), slot_i(200), slot_i(1)])
            .unwrap()
            .value,
        timer,
        "67-core Load ignores tag=6 and passes liveness gate"
    );
    assert_eq!(
        c.try_call("LoadFogStateHandle", &[slot_h(ht), slot_i(200), slot_i(1)])
            .unwrap()
            .value,
        timer
    );

    assert_eq!(
        c.try_call(
            "SaveFogStateHandle",
            &[slot_h(ht), slot_i(200), slot_i(2), slot_h(0x00C0_FFEE)]
        )
        .unwrap()
        .value,
        1
    );
    assert_eq!(
        c.try_call("LoadTimerHandle", &[slot_h(ht), slot_i(200), slot_i(2)])
            .unwrap()
            .value,
        0,
        "67-core Load rejects non-live handle"
    );
    assert_eq!(
        c.try_call("LoadFogStateHandle", &[slot_h(ht), slot_i(200), slot_i(2)])
            .unwrap()
            .value,
        0x00C0_FFEE
    );
    // 67 型再写同键把 tag=6 覆盖回 tag=1 -> FogState 读回立刻失效返 0。
    assert_eq!(
        c.try_call(
            "SaveTimerHandle",
            &[slot_h(ht), slot_i(200), slot_i(2), slot_h(timer)]
        )
        .unwrap()
        .value,
        1
    );
    assert_eq!(
        c.try_call("LoadFogStateHandle", &[slot_h(ht), slot_i(200), slot_i(2)])
            .unwrap()
            .value,
        0
    );
}

#[test]
fn h4_h5_all_77_handle_natives_roundtrip_on_bridge() {
    let (_, handle_77) = parse_static_roster();
    assert_eq!(handle_77.len(), 77);

    let shared_saves: BTreeSet<&str> = BTreeSet::from([
        "SaveTextTagHandle",
        "SaveLightningHandle",
        "SaveImageHandle",
        "SaveUbersplatHandle",
        "SaveFogStateHandle",
    ]);
    let shared_loads: BTreeSet<&str> = BTreeSet::from([
        "LoadTextTagHandle",
        "LoadLightningHandle",
        "LoadImageHandle",
        "LoadUbersplatHandle",
        "LoadFogStateHandle",
    ]);

    let mut c = core_with_strings(&[""]);
    let ht = c.try_call("InitHashtable", &[]).unwrap().value;
    let live = c.try_call("CreateTimer", &[]).unwrap().value;
    let dead = 0x7777_0001_i32;

    let mut saves = 0usize;
    let mut loads = 0usize;
    for (idx, name) in handle_77.iter().enumerate() {
        let ck = (idx + 1) as i32;
        if name.starts_with("Save") {
            saves += 1;
            let got_dead = c
                .try_call(name, &[slot_h(ht), slot_i(1), slot_i(ck), slot_h(dead)])
                .unwrap()
                .value;
            let got_live = c
                .try_call(name, &[slot_h(ht), slot_i(2), slot_i(ck), slot_h(live)])
                .unwrap()
                .value;
            assert_eq!(got_live, 1, "{name} live handle");
            let exp_dead = i32::from(shared_saves.contains(name.as_str()));
            assert_eq!(got_dead, exp_dead, "{name} dead handle gate behavior");
        } else if name.starts_with("Load") {
            loads += 1;
            // parent=2, ck=1 处先写一个 tag=1 活句柄测试独立 Load。
            c.try_call(
                "SaveTimerHandle",
                &[slot_h(ht), slot_i(3), slot_i(ck), slot_h(live)],
            )
            .unwrap();
            let got = c
                .try_call(name, &[slot_h(ht), slot_i(3), slot_i(ck)])
                .unwrap()
                .value;
            let exp = if shared_loads.contains(name.as_str()) {
                0
            } else {
                live
            };
            assert_eq!(got, exp, "{name} on tag=1 live slot");
            // null 句柄读必返 0。
            assert_eq!(
                c.try_call(name, &[slot_h(0), slot_i(3), slot_i(ck)])
                    .unwrap()
                    .value,
                0
            );
        } else {
            panic!("unexpected HANDLE family name: {name}");
        }
    }
    assert_eq!((saves, loads), (39, 38));
    // 顺手确认 bool 槽帮助器在外部测试路径可用（防止 unused）。
    assert_eq!(slot_b(true).value, 1);
}
