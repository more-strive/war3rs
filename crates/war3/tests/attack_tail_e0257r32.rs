//! E-0257 增补六消费刀（R33，2026-11-26）：四虚槽全链/发布体六参对位/门宿主
//! 常量与 FindAbility/unit 域槽体——C5 oracle 向量。
//!
//! raw：`evidence/raw/out-20261125030220-e0257p-atk-vt-targets-e46h.json`（四槽体+
//! 6f3ff2e0 asm）、`out-20261125031821-e0257u-atk-tail-targets-p9yj.json`（三查表体
//! asm+回退名串三读）、`out-20261125030329-e0257r-atk-writers-ymm8.json`（位组装
//! asm+CUnit/CWidget vtable）、`out-20261125033759-e0257v-atk-writers2-oem9.json`
//! （四槽体伪码+asm+6f327020 asm+表名串三读）、`out-20261125030255-e0257q-atk-dcallees-k4o9.json`
//! （D 七件）。期望值由 raw asm 机械转录直算（位组装/查表面两侧同出一份转录，
//! 边界向量钉 CMOV 语义）；栈对位双源=tailsim_r32.py（n 扫描唯一解）+vtable 双
//! dump（a6m9+e0257p）。

use war3::world_runtime::attack_chain::{
    assemble_effect, effect_tail, EffectAssemblyCall, EffectAssemblyInputs, EffectObjectAssembly,
    EffectOwnerVia, EffectPublishOwner, EffectTailInputs, OwnerFallback038ae0,
};
use war3::world_runtime::attack_exec::{attack_bits_assemble, AttackBitsInputs, NonUnitBitsFace};
use war3::world_runtime::attack_find_ability::{
    find_ability_6f46f440, is_derived_6f02fbf0, record_contains_6f52b590, FindAbilityEntry,
    FindAbilityHit, FindAbilityInputs, FindAbilityVia, UnitAbilityFastSlots, FN_FIND_ABILITY,
    FN_FOURCC_AINV, FN_FOURCC_ITEM, FN_IS_DERIVED, FN_RECORD_CONTAINS, FOURCC_AHRE, FOURCC_AINV,
    FOURCC_AMOV, FOURCC_ATAK, FOURCC_ITEM, FOURCC_ROOT_AGAP, FOURCC_SHOP_FAMILY,
};
use war3::world_runtime::attack_tail_slots::{
    missile_table_read_homing_6f3256c0, missile_table_write_arc_6f325670,
    missile_table_write_speed_6f3256f0, tail_vt_2d0, tail_vt_slots, PlayDataMissileFace,
    TailVtSlotsFace, DAT_6FBE617C, FN_MISSILE_TABLE_HOMING, FN_MISSILE_TABLE_WRITE_ARC,
    FN_MISSILE_TABLE_WRITE_SPEED, FN_PLAYDATA_LOOKUP_6F327020, FN_TAIL_VT_2C4, FN_TAIL_VT_2C8,
    FN_TAIL_VT_2CC, FN_TAIL_VT_2D0, NAME_RANGE_MISSILE_ARC, NAME_RANGE_MISSILE_HOMING,
    NAME_RANGE_MISSILE_SPEED, TAIL_RET_N_SEQUENCE,
};

// ── A 面：四虚槽站点锚+表项三态×索引三态×三键矩阵 ──────────────────────────

#[test]
fn r33_a_site_anchors_pinned() {
    // vtable 双 dump（a6m9 #0 + e0257p 复核）四槽值+三尾体+查表核+名串。
    assert_eq!(
        (
            FN_TAIL_VT_2D0,
            FN_TAIL_VT_2CC,
            FN_TAIL_VT_2C4,
            FN_TAIL_VT_2C8
        ),
        (0x6f47_b870, 0x6f47_b4d0, 0x6f47_b4a0, 0x6f47_b4f0)
    );
    assert_eq!(
        (
            FN_MISSILE_TABLE_HOMING,
            FN_MISSILE_TABLE_WRITE_ARC,
            FN_MISSILE_TABLE_WRITE_SPEED,
            FN_PLAYDATA_LOOKUP_6F327020
        ),
        (0x6f32_56c0, 0x6f32_5670, 0x6f32_56f0, 0x6f32_7020)
    );
    assert_eq!(
        (
            NAME_RANGE_MISSILE_ARC,
            NAME_RANGE_MISSILE_SPEED,
            NAME_RANGE_MISSILE_HOMING,
            DAT_6FBE617C
        ),
        (0x6f98_aa00, 0x6f98_aa10, 0x6f98_aa24, 0x6f_be_617c)
    );
    // RET n 序（asm 直读）：2d0 裸 RET；2cc 尾跳 6f3256c0 裸 RET（r1 幽灵参不清）；
    // 2c4/2c8 各 RET 0x4；发布体 RET 0x18 清 6 参。查表核 6f327020 两出口均裸 RET
    // （e0257v asm 0x6f327095/0x6f32709e——升格 R32 平衡推导）。
    assert_eq!(TAIL_RET_N_SEQUENCE, [0, 0, 4, 4, 0x18]);
}

#[test]
fn r33_a_three_keys_matrix() {
    // 表项三态（entry=0/count=0/正常）×索引三态（<count−1/≥count−1/巨值）×三键。
    // 巨值=u32::MAX；正常表 count=3 数组 [0x11,0x22,0x33]。
    let ok = |arr: [u32; 4]| PlayDataMissileFace {
        entry: 1,
        count: 3,
        array: arr,
    };
    let arr = ok([0x11, 0x22, 0x33, 0]);
    let zero_entry = PlayDataMissileFace {
        entry: 0,
        count: 3,
        array: [0x11, 0x22, 0x33, 0],
    };
    let zero_count = PlayDataMissileFace {
        entry: 1,
        count: 0,
        array: [0x11, 0x22, 0x33, 0],
    };
    for idx in [0u32, 2, 3, u32::MAX] {
        // Homing 两零路径→0；正常→arr[min(idx,2)]。
        assert_eq!(
            missile_table_read_homing_6f3256c0(&zero_entry, idx),
            0,
            "entry=0 idx={idx:#x}"
        );
        assert_eq!(
            missile_table_read_homing_6f3256c0(&zero_count, idx),
            0,
            "count=0 idx={idx:#x}"
        );
        let want = match idx {
            0 => 0x11,
            _ => 0x33, // ≥count−1 一律夹取末位（CMOVC 无符号）。
        };
        assert_eq!(
            missile_table_read_homing_6f3256c0(&arr, idx),
            want,
            "homing idx={idx:#x}"
        );
        // Arc/Speed 写体同形（缺省臂读数区分）。
        assert_eq!(
            missile_table_write_arc_6f325670(&zero_entry, idx, 0x77),
            0x77
        );
        assert_eq!(
            missile_table_write_arc_6f325670(&zero_count, idx, 0x77),
            0x77
        );
        assert_eq!(
            missile_table_write_arc_6f325670(&arr, idx, 0x77),
            want,
            "arc idx={idx:#x}"
        );
        assert_eq!(
            missile_table_write_speed_6f3256f0(&zero_entry, idx, 0x88),
            0x88
        );
        assert_eq!(
            missile_table_write_speed_6f3256f0(&zero_count, idx, 0x88),
            0x88
        );
        assert_eq!(
            missile_table_write_speed_6f3256f0(&arr, idx, 0x88),
            want,
            "speed idx={idx:#x}"
        );
    }
    // 缺省臂两读数各一向量（arc=[0x6fbb81d4] 运行期值、speed=[0x6fbe617c]）。
    let empty = PlayDataMissileFace::default();
    assert_eq!(
        missile_table_write_arc_6f325670(&empty, 0, 0x3f80_0000),
        0x3f80_0000
    );
    assert_eq!(
        missile_table_write_speed_6f3256f0(&empty, 0, 0x41a0_0000),
        0x41a0_0000
    );
    // attacktype 直读两槽。
    assert_eq!(
        (tail_vt_2d0(&[0x11, 0x99], 0), tail_vt_2d0(&[0x11, 0x99], 1)),
        (0x11, 0x99)
    );
}

#[test]
fn r33_a_slot_owner_resolution_independent() {
    // 槽族 owner 解析独立于发布尾 p3：p3=0x999 时槽族仍取 [能力+0x30]=0x555；
    // [能力+0x30]=0 时走 FUN_6f038ae0 真算（R31 面复用）。
    let face = TailVtSlotsFace {
        weapon_idx_2b8: 1,
        attacktype_band_e8: [0x11, 0x99],
        owner_field_30: 0x585,
        homing: PlayDataMissileFace {
            entry: 1,
            count: 1,
            array: [0x22, 0, 0, 0],
        },
        arc: PlayDataMissileFace {
            entry: 1,
            count: 1,
            array: [0x2c4, 0, 0, 0],
        },
        speed: PlayDataMissileFace {
            entry: 1,
            count: 1,
            array: [0x2c8, 0, 0, 0],
        },
        dat_6fbe617c: 0,
    };
    let r = tail_vt_slots(&face, 0x555, &OwnerFallback038ae0::default(), 0);
    assert_eq!(
        (r.slot_owner, r.lookup_ecx, r.r1, r.r2, r.a1, r.b1),
        (0x555, 0x585, 0x99, 0x22, 0x2c4, 0x2c8)
    );
    // fallback 臂：[能力+0x30]=0→6f038ae0 真算面（零面→0）。
    let r = tail_vt_slots(&face, 0, &OwnerFallback038ae0::default(), 0);
    assert_eq!(r.slot_owner, 0);
}

// ── 对位：发布体六参真值序+journal 调用序+RET n 序 ────────────────────────

#[test]
fn r33_align_six_params_and_journal_order() {
    // owner≠0（p3=0 → [能力+0x30]=0x555）：六参 {owner,owner,B1,A1,r2,r1} 落
    // [0x38]/[0x0c 间接]/[0x4c]/[0x50]/[0x64]/[0x54]；调用序 2d0→2cc→2c4→2c8→
    // publish；RET n 序 [0,0,4,4,0x18]。
    let t = EffectTailInputs {
        ability_owner_30: 0x555,
        slots: TailVtSlotsFace {
            weapon_idx_2b8: 0,
            attacktype_band_e8: [0x11, 0],
            owner_field_30: 0x585,
            homing: PlayDataMissileFace {
                entry: 1,
                count: 1,
                array: [0x22, 0, 0, 0],
            },
            arc: PlayDataMissileFace {
                entry: 1,
                count: 1,
                array: [0x2c4, 0, 0, 0],
            },
            speed: PlayDataMissileFace {
                entry: 1,
                count: 1,
                array: [0x2c8, 0, 0, 0],
            },
            dat_6fbe617c: 0,
        },
        owner_face: Some(EffectPublishOwner {
            pos_vt1c_out: 0x3fc0_0000,
            coords: Default::default(),
            byte_280: 0,
            scale_vt44: 2.0,
            vt_ec: 9,
        }),
        ..EffectTailInputs::default()
    };
    let mut out = EffectObjectAssembly::default();
    let (res, stopped) = effect_tail(0x4444, 0, &t, &mut out);
    assert_eq!(
        res,
        war3::world_runtime::attack_chain::EffectTailResult {
            owner: 0x555,
            owner_via: EffectOwnerVia::AbilitySlot30
        }
    );
    assert_eq!(stopped, None);
    // journal 调用序（引擎序 0x6f3f6cee..0x6f3f6d23）。
    assert_eq!(
        out.calls,
        vec![
            EffectAssemblyCall::TailVt2d0 { out: 0x11 },
            EffectAssemblyCall::TailVt2cc {
                arg: 0x11,
                out: 0x22
            },
            EffectAssemblyCall::TailVt2c4 { out: 0x2c4 },
            EffectAssemblyCall::TailVt2c8 { out: 0x2c8 },
            EffectAssemblyCall::PublishStringAssign { source: 0x4444 },
            EffectAssemblyCall::PublishOwnerVtB8,
            EffectAssemblyCall::PublishPosVt1c,
            EffectAssemblyCall::PublishCoords,
            EffectAssemblyCall::PublishOwnerVtEc,
        ]
    );
    // 六参真值序：p1=p2=owner；p3=B1/p4=A1/p5=r2/p6=r1。
    assert_eq!(
        out.last_write(0x38),
        Some(0x555),
        "param_1/2=owner → [0x38]"
    );
    assert_eq!(out.last_write(0x4c), Some(0x2c8), "param_3=B1(speed)");
    assert_eq!(out.last_write(0x50), Some(0x2c4), "param_4=A1(arc)");
    assert_eq!(out.last_write(0x64), Some(0x22), "param_5=r2(homing)");
    assert_eq!(out.last_write(0x54), Some(0x11), "param_6=r1(attacktype)");
    assert_eq!(TAIL_RET_N_SEQUENCE, [0, 0, 4, 4, 0x18]);
}

#[test]
fn r33_align_assemble_effect_wires_slots() {
    // execute 效果臂全链（case 2 基体 A）：装配→公共尾→发布，B1/A1/r2/r1 真算入
    // 发布四写位（attack_chain_e0257_e0247 G7 同构——此处钉 R33 对位）。
    let inputs = EffectAssemblyInputs {
        target: 0x3333,
        local_48: 0x4444,
        tail: EffectTailInputs {
            ability_owner_30: 0x555,
            slots: TailVtSlotsFace {
                weapon_idx_2b8: 0,
                attacktype_band_e8: [0x11, 0],
                homing: PlayDataMissileFace {
                    entry: 1,
                    count: 1,
                    array: [0x22, 0, 0, 0],
                },
                arc: PlayDataMissileFace {
                    entry: 1,
                    count: 1,
                    array: [0x2c4, 0, 0, 0],
                },
                speed: PlayDataMissileFace {
                    entry: 1,
                    count: 1,
                    array: [0x2c8, 0, 0, 0],
                },
                ..TailVtSlotsFace::default()
            },
            owner_face: Some(EffectPublishOwner {
                pos_vt1c_out: 0x3fc0_0000,
                coords: Default::default(),
                byte_280: 0,
                scale_vt44: 2.0,
                vt_ec: 9,
            }),
            ..EffectTailInputs::default()
        },
        ..EffectAssemblyInputs::default()
    };
    let report = assemble_effect(2, &inputs);
    let last = |off: u32| {
        report
            .writes
            .iter()
            .rev()
            .find(|w| w.offset == off)
            .map(|w| w.value)
    };
    assert_eq!(
        (last(0x4c), last(0x50), last(0x64), last(0x54)),
        (Some(0x2c8), Some(0x2c4), Some(0x22), Some(0x11))
    );
    assert_eq!(report.owner.map(|o| o.owner), Some(0x555));
}

// ── D 面：常量体+FindAbility/容器包含/is-derived 边界 ──────────────────────

#[test]
fn r33_d_constants_and_derived() {
    // 两常量体（e0257q #3/#4）+根通配+快表 kind 族。
    assert_eq!((FOURCC_ITEM, FOURCC_AINV), (0x6974_656d, 0x4149_6e76));
    assert_eq!(
        (FOURCC_ATAK, FOURCC_AMOV, FOURCC_AHRE),
        (0x4161_746b, 0x416d_6f76, 0x4148_6572)
    );
    assert_eq!(
        FOURCC_SHOP_FAMILY,
        [
            0x414e_6275,
            0x4148_6275,
            0x4145_6275,
            0x4147_6275,
            0x414f_6275,
            0x4155_6275
        ]
    );
    assert_eq!(FOURCC_ROOT_AGAP, 0x2b61_6761);
    // is-derived 三臂。
    assert!(is_derived_6f02fbf0(1, FOURCC_ROOT_AGAP, false));
    assert!(is_derived_6f02fbf0(7, 7, false));
    assert!(is_derived_6f02fbf0(7, 8, true));
    assert!(!is_derived_6f02fbf0(7, 8, false));
    assert_eq!(
        (
            FN_FOURCC_ITEM,
            FN_FOURCC_AINV,
            FN_FIND_ABILITY,
            FN_RECORD_CONTAINS,
            FN_IS_DERIVED
        ),
        (
            0x6f63_a8d0,
            0x6f53_b6f0,
            0x6f46_f440,
            0x6f52_b590,
            0x6f02_fbf0
        )
    );
}

#[test]
fn r33_d_find_ability_boundary() {
    // 快表五 kind 直返（六商店族同槽 +0x1f4）+链遍历命中/门二分/is-derived 兜底
    // 的边界（详细矩阵见 attack_find_ability 内联测试）。
    let fast = UnitAbilityFastSlots {
        atak_1e8: 0xa1,
        amov_1ec: 0xa2,
        ahre_1f0: 0xa3,
        shop_1f4: 0xa4,
        ainv_1f8: 0xa5,
    };
    for kind in [FOURCC_AINV, FOURCC_AHRE, FOURCC_ATAK, FOURCC_AMOV]
        .into_iter()
        .chain(FOURCC_SHOP_FAMILY)
    {
        let r = find_ability_6f46f440(
            kind,
            &FindAbilityInputs {
                fast,
                chain_closed: true,
                ..FindAbilityInputs::default()
            },
        );
        assert!(
            matches!(r.hit, Some(FindAbilityHit::Fast { .. })),
            "kind={kind:#x}"
        );
    }
    // 尾判=链尽返 0（walker 空转）。
    let r = find_ability_6f46f440(
        0x9999,
        &FindAbilityInputs {
            chain: vec![
                FindAbilityEntry {
                    field_34: 0,
                    type_id: 0x1111,
                    byte20_bit5: false,
                },
                FindAbilityEntry {
                    field_34: 0,
                    type_id: 0x2222,
                    byte20_bit5: false,
                },
            ],
            gate_bit5_clear: 1,
            gate_bit5_set: 1,
            ..FindAbilityInputs::default()
        },
    );
    assert_eq!(r.hit, None);
    assert_eq!(r.ops.len(), 2, "两成员各进门评估一次");
    // 门二分：bit5 置位成员被 gate_bit5_set 门住、清位成员被 gate_bit5_clear 门住。
    let r = find_ability_6f46f440(
        0x1111,
        &FindAbilityInputs {
            chain: vec![FindAbilityEntry {
                field_34: 0,
                type_id: 0x1111,
                byte20_bit5: true,
            }],
            gate_bit5_clear: 1,
            gate_bit5_set: 0,
            ..FindAbilityInputs::default()
        },
    );
    assert_eq!(r.hit, None, "bit5 置位成员被栈参5=0 跳过");
    // is-derived 兜底命中（param_2≠0+kind_derived_walk）。
    let r = find_ability_6f46f440(
        0x2222,
        &FindAbilityInputs {
            chain: vec![FindAbilityEntry {
                field_34: 0,
                type_id: 0x1111,
                byte20_bit5: false,
            }],
            use_derived_fallback: true,
            gate_bit5_clear: 1,
            gate_bit5_set: 1,
            kind_derived_walk: true,
            ..FindAbilityInputs::default()
        },
    );
    assert_eq!(
        r.hit,
        Some(FindAbilityHit::Chain {
            idx: 0,
            via: FindAbilityVia::IsDerived
        })
    );
}

#[test]
fn r33_d_record_contains_boundary() {
    // 命中/容量 0/item 空（降序扫描）。
    let items = [0x31, 0x32, 0x33, 0x99];
    assert_eq!(
        record_contains_6f52b590(0, &items, 0x31),
        Default::default()
    );
    assert!(
        !record_contains_6f52b590(3, &items, 0x99).contains,
        "容量 3 只扫 idx 2..0——idx3 值不可见"
    );
    let hit = record_contains_6f52b590(3, &items, 0x31);
    assert_eq!(
        (hit.contains, hit.hit_idx, hit.scanned),
        (true, Some(0), 3),
        "idx0 命中需降序扫完全容量"
    );
    assert_eq!(record_contains_6f52b590(3, &items, 0x33).hit_idx, Some(2));
}

// ── E 面：位组装边界+非自目标两支真算 ─────────────────────────────────────

#[test]
fn r33_e_byte33_boundary_per_asm() {
    // asm（e0257r 直读，R33 复核）：`CMP 0x19, c-0x41; SBB ESI,ESI; INC ESI;
    // CMOVNZ ECX(0x800000), EAX(0x400000)`——'A'..='Z'→0x400000、其余→0x800000
    // （增补六摘要「≤'Z'→0x800000」极性与 asm 反向=勘正候选，见 e0257.md 注记八）。
    let base = |c: u8| AttackBitsInputs {
        obj_type_id: war3::world_runtime::attack_exec::UNIT_CLASS_TYPE_ID,
        first_letter_33: c,
        ..AttackBitsInputs::default()
    };
    for (c, want) in [
        (0x41u8, 0x0040_0000u32),
        (0x5a, 0x0040_0000),
        (0x5b, 0x0080_0000),
        (0xff, 0x0080_0000),
    ] {
        let m = attack_bits_assemble(&base(c));
        assert_eq!(m & 0x00c0_0000, want, "c={c:#04x}");
    }
    // 'A'-'Z' 区间两端内点。
    for c in [0x42u8, 0x5a - 1] {
        assert_eq!(
            attack_bits_assemble(&base(c)) & 0x00c0_0000,
            0x0040_0000,
            "c={c:#04x}"
        );
    }
    // 'Z'+1 与 <'A' 各一。
    for c in [0x5bu8, 0x40] {
        assert_eq!(
            attack_bits_assemble(&base(c)) & 0x00c0_0000,
            0x0080_0000,
            "c={c:#04x}"
        );
    }
}

#[test]
fn r33_e_field248_low_byte_eight_combos() {
    // `[+0x248]` 低字节 bit5/bit3/bit7 → 三位段 28-29/26-27/30-31（0x6f6912b0..
    // 0x6f6912d8：TEST CL,0x20/0x8/0x80 + CMOVNZ）。8 组合=0..8 对三位真值。
    let base = |c248: u32| AttackBitsInputs {
        obj_type_id: war3::world_runtime::attack_exec::UNIT_CLASS_TYPE_ID,
        class_bits_248: c248,
        ..AttackBitsInputs::default()
    };
    for n in 0u32..8 {
        let c248 = (n & 1) << 5 | (n & 2) << 2 | (n & 4) << 5; // bit5/bit3/bit7 排布。
        let m = attack_bits_assemble(&base(c248));
        let want_28_29 = if n & 1 != 0 { 0x2000_0000 } else { 0x1000_0000 };
        let want_26_27 = if n & 2 != 0 { 0x0800_0000 } else { 0x0400_0000 };
        let want_30_31 = if n & 4 != 0 { 0x8000_0000 } else { 0x4000_0000 };
        assert_eq!(m & 0x3000_0000, want_28_29, "n={n}");
        assert_eq!(m & 0x0c00_0000, want_26_27, "n={n}");
        assert_eq!(m & 0xc000_0000, want_30_31, "n={n}");
    }
    // [+0x24c] 整字 OR 维持（0x6f691293——R27 勘正⑥ asm 复核通过）。
    let m = attack_bits_assemble(&AttackBitsInputs {
        obj_type_id: war3::world_runtime::attack_exec::UNIT_CLASS_TYPE_ID,
        word_24c: 0x0000_0abc,
        ..AttackBitsInputs::default()
    });
    assert_eq!(m & 0x0abc, 0x0abc);
}

#[test]
fn r33_e_nonunit_branches_typed() {
    // 非自目标支真算对拍（C4）：CUnit/CWidget 两类经 NonUnitBitsFace 解出喂
    // AttackBitsInputs；其他类显式。
    let asm = |vt_114: u32, vt_13c: i32, byte_08: u8| AttackBitsInputs {
        obj_type_id: 0x1111_1111,
        byte_08,
        vt_114,
        vt_13c,
        ..AttackBitsInputs::default()
    };
    // CUnit：vt_114=[+0x24c] 直读（0x6f6693e0）；vt_13c=[+0x5c]>>8&1（0x6f671fc0
    // ——与自目标支 [+0x5c]&0x100 同一位汇合）。
    for (word_24c, flags_5c) in [(0x0000_07e1u32, 0x100u32), (0, 0)] {
        let (a, b) = NonUnitBitsFace::CUnit { word_24c, flags_5c }.resolve();
        assert_eq!((a, b), (word_24c, ((flags_5c >> 8) & 1) as i32));
        assert_eq!(
            attack_bits_assemble(&asm(a, b, 0)) & 0x0fff,
            word_24c & 0x0fff
        );
        // bit8 置位→0x2000000（与自目标支同判）。
        let seg = if b != 0 { 0x0200_0000 } else { 0x0100_0000 };
        assert_eq!(attack_bits_assemble(&asm(a, b, 0)) & 0x0300_0000, seg);
    }
    // CWidget：vt_114 恒 0（0x6f634ea0）；vt_13c=`vt+0x12c()` 出参 ≤ D 谓词
    // （0x6f635550——COMISS [0x6fbb81d4]+SETNC；NaN→0）。
    assert_eq!(
        NonUnitBitsFace::CWidget {
            vt_12c_out: 0.0,
            dat_6fbb81d4: 0.0
        }
        .resolve(),
        (0, 1)
    );
    assert_eq!(
        NonUnitBitsFace::CWidget {
            vt_12c_out: -1.0,
            dat_6fbb81d4: 0.0
        }
        .resolve(),
        (0, 1)
    );
    assert_eq!(
        NonUnitBitsFace::CWidget {
            vt_12c_out: 1.0,
            dat_6fbb81d4: 0.0
        }
        .resolve(),
        (0, 0)
    );
    assert_eq!(
        NonUnitBitsFace::CWidget {
            vt_12c_out: f32::NAN,
            dat_6fbb81d4: 0.0
        }
        .resolve(),
        (0, 0),
        "NaN→COMISS CF=1→SETNC=0"
    );
    // 其他类显式透传。
    assert_eq!(
        NonUnitBitsFace::Other {
            vt_114: 0x1234,
            vt_13c: 5
        }
        .resolve(),
        (0x1234, 5)
    );
}
