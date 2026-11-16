//! E-0229 独立合入模型测试（原版表+修改表→有效定义；任务书七类覆盖面）。
//!
//! 预期权威 = `docs/evidence/e0229.md` 增补十二（事实X-1 记录头语义/事实T-1
//! 归一化双相位+在库门丢弃/事实U-1 键控 last-wins=整槽替换——raw
//! `ev_4fe7445f…` FUN_6f6c5990 伪码直读复核）+ 增补五 事实I-1（条目 type
//! 0..3+辅对门）+ 增补十二适用范围（cell 写侧未逐体=条目序/组合序未证）。
//!
//! 覆盖面（任务书七类，不越界）：空修改表／单字段覆盖／多字段覆盖（含
//! 同键多记录整替=覆盖序已闭合面）／未知字段／冲突字段（+Pending 三态断言
//! 不可进入 Effective）／缺少定义拒绝实例化／相同输入双跑一致。
//!
//! 模块挂载注记：`object_merge.rs` 未入 lib 模块树（`game_session` 声明位
//! 不在本刀白名单），本测试经 `#[path]` 双编译（objdata_e0229 先例同型）；
//! objdata 镜像 mod 的 allow(dead_code)=双编译域吞未消费静态锚面。

#[path = "../src/objdata.rs"]
#[allow(dead_code)]
mod objdata;

#[path = "../src/game_session/object_merge.rs"]
#[allow(dead_code)]
mod object_merge;

use objdata::{W3uFile, W3uMod, W3uRecord, W3uValue};
use object_merge::{
    ConflictReason, EffectiveValue, FieldBinding, FieldSource, MergeModel, PendingReason,
    RecordRelation, RecordTable, UnresolvedReason, MERGE_ORDER_GAPS,
};

// ─────────────────────────
// 合成构造器（零语料依赖；字段锚名取 e0229 增补十二样例族）
// ─────────────────────────

/// fourCC → LE u32 键（objdb/meta 同口径）。
fn fcc(s: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*s)
}

fn int_mod(id: &[u8; 4], v: u32) -> W3uMod {
    W3uMod {
        id: fcc(id),
        vtype: 0,
        aux: None,
        value: W3uValue::Int(v),
        tail: None,
    }
}

fn real_mod(id: &[u8; 4], v: f32) -> W3uMod {
    W3uMod {
        id: fcc(id),
        vtype: 1,
        aux: None,
        value: W3uValue::Real(v),
        tail: None,
    }
}

fn str_mod(id: &[u8; 4], v: &str) -> W3uMod {
    W3uMod {
        id: fcc(id),
        vtype: 3,
        aux: None,
        value: W3uValue::Str(v.to_string()),
        tail: None,
    }
}

/// type 2 条目（读体 FUN_6f0527b0 未开——e0229 增补五沿留）。
fn code2_mod(id: &[u8; 4], v: u32) -> W3uMod {
    W3uMod {
        id: fcc(id),
        vtype: 2,
        aux: None,
        value: W3uValue::Code2(v),
        tail: None,
    }
}

/// 携辅对条目（w3a/w3d 语料形：aux=(5,level)——施加语义未证）。
fn aux_int_mod(id: &[u8; 4], v: u32, aux: (u32, u32)) -> W3uMod {
    W3uMod {
        aux: Some(aux),
        ..int_mod(id, v)
    }
}

/// 记录（obj=+0 键、new_id=+4 键；原版表 +4=空=X-1 语料形）。
fn rec(obj: &[u8; 4], new_id: &[u8; 4], mods: Vec<W3uMod>) -> W3uRecord {
    W3uRecord {
        obj_id: fcc(obj),
        level: fcc(new_id),
        mods,
    }
}

/// 原版表 +4 空 dword（X-1：第二 dword 空白）。
const EMPTY_NEW_ID: &[u8; 4] = b"\0\0\0\0";

fn file(original: Vec<W3uRecord>, custom: Vec<W3uRecord>) -> W3uFile {
    W3uFile {
        version: 1,
        original,
        custom,
    }
}

// ─────────────────────────
// ① 空修改表（语料锚：DotA w3a 1364+0——修改表可为空，e0229 消费注记二）
// ─────────────────────────

#[test]
fn empty_custom_table_original_only() {
    let f = file(
        vec![rec(b"hfoo", EMPTY_NEW_ID, vec![int_mod(b"uhpm", 420)])],
        vec![],
    );
    let m = MergeModel::new(&f);

    let t = m.resolve(b"hfoo", &[fcc(b"uhpm"), fcc(b"umvs")]).unwrap();
    assert_eq!(t.obj_id, *b"hfoo");
    // 原版表对象基=自身（X-1）。
    assert_eq!(t.base_id, *b"hfoo");
    // 来源标识：胜者=原版表 Own 记录。
    assert_eq!(
        t.winners.as_ref(),
        &[object_merge::WinnerRecord {
            table: RecordTable::Original,
            key: *b"hfoo",
            record_index: 0,
            relation: RecordRelation::Own,
        }]
    );
    assert_eq!(
        t.binding(fcc(b"uhpm")),
        Some(&FieldBinding::Effective {
            value: EffectiveValue::Int(420),
            source: FieldSource {
                table: RecordTable::Original,
                record_index: 0,
                entry_index: 0,
                relation: RecordRelation::Own,
            },
        })
    );
    // 双表均无该字段条目 → 缺失态（标准库值不在独立模型域）。
    assert_eq!(t.binding(fcc(b"umvs")), Some(&FieldBinding::Missing));
    assert!(!t.binding(fcc(b"umvs")).unwrap().is_effective());
}

// ─────────────────────────
// ② 单字段覆盖（修改表新对象：{基=+0, 新 id=+4}——X-1）
// ─────────────────────────

#[test]
fn single_field_override() {
    let f = file(
        vec![],
        vec![rec(b"hfoo", b"hC01", vec![int_mod(b"umvs", 200)])],
    );
    let m = MergeModel::new(&f);

    let t = m.resolve(b"hC01", &[fcc(b"umvs")]).unwrap();
    // 修改表对象基=+0（hC01←hfoo：Human01 前缀族同形）。
    assert_eq!(t.base_id, *b"hfoo");
    // 基 hfoo 在两表均无记录（标准库基）→ 胜者清单仅 Own。
    assert_eq!(t.winners.len(), 1);
    assert_eq!(
        t.binding(fcc(b"umvs")),
        Some(&FieldBinding::Effective {
            value: EffectiveValue::Int(200),
            source: FieldSource {
                table: RecordTable::Custom,
                record_index: 0,
                entry_index: 0,
                relation: RecordRelation::Own,
            },
        })
    );
}

// ─────────────────────────
// ③ 多字段覆盖 + 同键多记录整替（覆盖序已闭合面：FUN_6f6c5990 raw 伪码）
// ─────────────────────────

#[test]
fn multi_field_override_and_record_level_last_wins() {
    let f = file(
        vec![
            rec(
                b"hfoo",
                EMPTY_NEW_ID,
                vec![int_mod(b"uhpm", 999), int_mod(b"umvs", 5)],
            ),
            // 同键（+0=hfoo）第二记录：整槽替换——末记录胜出，早记录条目不存活。
            rec(b"hfoo", EMPTY_NEW_ID, vec![real_mod(b"usca", 1.5)]),
        ],
        vec![rec(
            b"hfoo",
            b"hC01",
            vec![str_mod(b"uabi", "A000,A001"), int_mod(b"ua1b", 1)],
        )],
    );
    let m = MergeModel::new(&f);

    // 原版表对象：胜者=末记录（下标 1）。
    let t = m
        .resolve(b"hfoo", &[fcc(b"uhpm"), fcc(b"umvs"), fcc(b"usca")])
        .unwrap();
    assert_eq!(t.winners.as_ref()[0].record_index, 1);
    // 早记录独有字段不存活（整槽替换语义——objdb 全量贡献读法分歧见模块注记）。
    assert_eq!(t.binding(fcc(b"uhpm")), Some(&FieldBinding::Missing));
    assert_eq!(t.binding(fcc(b"umvs")), Some(&FieldBinding::Missing));
    assert_eq!(
        t.binding(fcc(b"usca")),
        Some(&FieldBinding::Effective {
            value: EffectiveValue::Real(1.5),
            source: FieldSource {
                table: RecordTable::Original,
                record_index: 1,
                entry_index: 0,
                relation: RecordRelation::Own,
            },
        })
    );

    // 修改表对象多字段：Own 记录内逐条目绑定（条目下标随文件序）。
    let t2 = m.resolve(b"hC01", &[fcc(b"uabi"), fcc(b"ua1b")]).unwrap();
    assert_eq!(t2.base_id, *b"hfoo");
    // 基 hfoo 原版表胜者在列（组合面来源）+Own=2 来源。
    assert_eq!(t2.winners.len(), 2);
    assert_eq!(
        t2.binding(fcc(b"uabi")),
        Some(&FieldBinding::Effective {
            value: EffectiveValue::Str("A000,A001".to_string()),
            source: FieldSource {
                table: RecordTable::Custom,
                record_index: 0,
                entry_index: 0,
                relation: RecordRelation::Own,
            },
        })
    );
    assert_eq!(
        t2.binding(fcc(b"ua1b")),
        Some(&FieldBinding::Effective {
            value: EffectiveValue::Int(1),
            source: FieldSource {
                table: RecordTable::Custom,
                record_index: 0,
                entry_index: 1,
                relation: RecordRelation::Own,
            },
        })
    );
}

// ─────────────────────────
// ④ 未知字段（值/施加语义未证：Code2+辅对——原始值原样保留）
// ─────────────────────────

#[test]
fn unknown_fields_code2_and_aux() {
    let f = file(
        vec![],
        vec![rec(
            b"hfoo",
            b"hC01",
            vec![
                code2_mod(b"ucd2", 0x1234),
                aux_int_mod(b"ua1b", 7, (5, 2)),
                int_mod(b"uhpm", 42),
            ],
        )],
    );
    let m = MergeModel::new(&f);

    let t = m
        .resolve(b"hC01", &[fcc(b"ucd2"), fcc(b"ua1b"), fcc(b"uhpm")])
        .unwrap();
    // type 2：读体未开——值语义未知，原始 dword 保留。
    assert_eq!(
        t.binding(fcc(b"ucd2")),
        Some(&FieldBinding::Unknown {
            source: FieldSource {
                table: RecordTable::Custom,
                record_index: 0,
                entry_index: 0,
                relation: RecordRelation::Own,
            },
            reason: object_merge::UnknownReason::Code2,
            value: W3uValue::Code2(0x1234),
            aux: None,
        })
    );
    // 辅对（w3a 语料形 (5,level)）：施加语义未证——值+辅对保留。
    assert_eq!(
        t.binding(fcc(b"ua1b")),
        Some(&FieldBinding::Unknown {
            source: FieldSource {
                table: RecordTable::Custom,
                record_index: 0,
                entry_index: 1,
                relation: RecordRelation::Own,
            },
            reason: object_merge::UnknownReason::UnprovenAux,
            value: W3uValue::Int(7),
            aux: Some((5, 2)),
        })
    );
    // 同记录可解条目不受未证条目影响。
    assert!(t.binding(fcc(b"uhpm")).unwrap().is_effective());
    assert!(!t.binding(fcc(b"ucd2")).unwrap().is_effective());
    assert!(!t.binding(fcc(b"ua1b")).unwrap().is_effective());
}

// ─────────────────────────
// ⑤ 冲突字段 + Pending 三态（施加序未闭合面：断言不可进入 Effective）
// ─────────────────────────

#[test]
fn conflict_and_pending_never_effective() {
    // 缺口登记面：四类未闭合根因+两边界注记（任务纪律：显式清单在册）。
    assert_eq!(MERGE_ORDER_GAPS.len(), 6);

    // (a) 同一记录内同 fourCC 多条目——条目级施加序未证。
    let fa = file(
        vec![],
        vec![rec(
            b"hfoo",
            b"hC01",
            vec![int_mod(b"uhpm", 1), int_mod(b"uhpm", 2)],
        )],
    );
    let ta = MergeModel::new(&fa)
        .resolve(b"hC01", &[fcc(b"uhpm")])
        .unwrap();
    assert_eq!(
        ta.binding(fcc(b"uhpm")),
        Some(&FieldBinding::Conflict {
            reason: ConflictReason::SameRecordEntryOrder,
            entries: Box::from([
                FieldSource {
                    table: RecordTable::Custom,
                    record_index: 0,
                    entry_index: 0,
                    relation: RecordRelation::Own,
                },
                FieldSource {
                    table: RecordTable::Custom,
                    record_index: 0,
                    entry_index: 1,
                    relation: RecordRelation::Own,
                },
            ]),
        })
    );
    assert!(!ta.binding(fcc(b"uhpm")).unwrap().is_effective());

    // (b) 跨来源竞逐（基侧原版表 × 本记录）+ 基侧独占定义。
    let fb = file(
        vec![rec(
            b"hfoo",
            EMPTY_NEW_ID,
            vec![int_mod(b"uhpm", 420), int_mod(b"umvs", 200)],
        )],
        vec![rec(b"hfoo", b"hC01", vec![int_mod(b"uhpm", 1000)])],
    );
    let mb = MergeModel::new(&fb);
    let tb = mb.resolve(b"hC01", &[fcc(b"uhpm")]).unwrap();
    // 双源均有条目：组合施加序未证——不裁胜负（来源序=Own→BaseOriginal 固定序）。
    assert_eq!(
        tb.binding(fcc(b"uhpm")),
        Some(&FieldBinding::Conflict {
            reason: ConflictReason::CrossSourceComposition,
            entries: Box::from([
                FieldSource {
                    table: RecordTable::Custom,
                    record_index: 0,
                    entry_index: 0,
                    relation: RecordRelation::Own,
                },
                FieldSource {
                    table: RecordTable::Original,
                    record_index: 0,
                    entry_index: 0,
                    relation: RecordRelation::BaseOriginal,
                },
            ]),
        })
    );
    assert!(!tb.binding(fcc(b"uhpm")).unwrap().is_effective());
    // 仅基侧定义：适用性未证 → Pending。
    let tb2 = mb.resolve(b"hC01", &[fcc(b"umvs")]).unwrap();
    assert_eq!(
        tb2.binding(fcc(b"umvs")),
        Some(&FieldBinding::Pending {
            reason: PendingReason::BaseSideApplication,
            source: FieldSource {
                table: RecordTable::Original,
                record_index: 0,
                entry_index: 1,
                relation: RecordRelation::BaseOriginal,
            },
        })
    );
    assert!(!tb2.binding(fcc(b"umvs")).unwrap().is_effective());

    // (c) 同 id 双表并存（遮蔽）+ custom→custom 基链。
    let fc = file(
        vec![rec(b"hC01", EMPTY_NEW_ID, vec![int_mod(b"uhpm", 7)])],
        vec![
            rec(b"hfoo", b"hC01", vec![int_mod(b"ua1b", 1)]),
            rec(b"hC01", b"zC09", vec![int_mod(b"umvs", 3)]),
        ],
    );
    let mc = MergeModel::new(&fc);
    // hC01：修改表 Own 胜者 + 被遮蔽的同 id 原版表记录。
    let tc = mc.resolve(b"hC01", &[fcc(b"uhpm"), fcc(b"ua1b")]).unwrap();
    assert_eq!(tc.winners.len(), 2);
    assert_eq!(
        tc.binding(fcc(b"uhpm")),
        Some(&FieldBinding::Pending {
            reason: PendingReason::ShadowedOriginalRecord,
            source: FieldSource {
                table: RecordTable::Original,
                record_index: 0,
                entry_index: 0,
                relation: RecordRelation::ShadowedOriginal,
            },
        })
    );
    assert!(!tc.binding(fcc(b"uhpm")).unwrap().is_effective());
    assert!(tc.binding(fcc(b"ua1b")).unwrap().is_effective());
    // zC09（基=hC01 亦有修改表记录=custom 基链）：胜者清单三来源固定序。
    let tz = mc
        .resolve(b"zC09", &[fcc(b"umvs"), fcc(b"uhpm"), fcc(b"ua1b")])
        .unwrap();
    assert_eq!(tz.winners.len(), 3);
    assert_eq!(tz.winners.as_ref()[0].relation, RecordRelation::Own);
    assert_eq!(
        tz.winners.as_ref()[1],
        object_merge::WinnerRecord {
            table: RecordTable::Original,
            key: *b"hC01",
            record_index: 0,
            relation: RecordRelation::BaseOriginal,
        }
    );
    assert_eq!(
        tz.winners.as_ref()[2],
        object_merge::WinnerRecord {
            table: RecordTable::Custom,
            key: *b"hC01",
            record_index: 0,
            relation: RecordRelation::BaseCustom,
        }
    );
    // Own 字段可解；基侧两来源字段各自 Pending（适用性/基链零证据）。
    assert!(tz.binding(fcc(b"umvs")).unwrap().is_effective());
    assert_eq!(
        tz.binding(fcc(b"uhpm")),
        Some(&FieldBinding::Pending {
            reason: PendingReason::BaseSideApplication,
            source: FieldSource {
                table: RecordTable::Original,
                record_index: 0,
                entry_index: 0,
                relation: RecordRelation::BaseOriginal,
            },
        })
    );
    assert_eq!(
        tz.binding(fcc(b"ua1b")),
        Some(&FieldBinding::Pending {
            reason: PendingReason::CustomBaseChain,
            source: FieldSource {
                table: RecordTable::Custom,
                record_index: 0,
                entry_index: 0,
                relation: RecordRelation::BaseCustom,
            },
        })
    );
}

// ─────────────────────────
// ⑥ 缺少定义时拒绝实例化（双表均无记录——对位来源门 NoMapSource 口径）
// ─────────────────────────

#[test]
fn missing_definition_rejects_instantiation() {
    let f = file(
        vec![rec(b"nvlk", EMPTY_NEW_ID, vec![int_mod(b"uhpm", 1)])],
        vec![rec(b"nvlk", b"nC00", vec![])],
    );
    let m = MergeModel::new(&f);

    // 未知 id：原版表 +0 键与修改表 +4 键均无 → 拒绝实例化。
    assert_eq!(
        m.resolve(b"zzzz", &[fcc(b"uhpm")]),
        Err(object_merge::UnresolvedDefinition {
            obj_id: *b"zzzz",
            reason: UnresolvedReason::NoRecordInTables,
        })
    );
    // 仅作修改表 +0 基出现的 id（hfoo）不是定义键 → 同拒（纯标准库对象）。
    let f2 = file(vec![], vec![rec(b"hfoo", b"hC01", vec![])]);
    assert!(MergeModel::new(&f2)
        .resolve(b"hfoo", &[fcc(b"uhpm")])
        .is_err());
    // 对照：+0 键原版表对象/+4 键修改表对象均可解析。
    assert!(m.resolve(b"nvlk", &[fcc(b"uhpm")]).is_ok());
    assert!(m.resolve(b"nC00", &[]).is_ok());
}

// ─────────────────────────
// ⑦ 相同输入双跑结果一致（确定性：全部扫描按文件序，零哈希迭代）
// ─────────────────────────

#[test]
fn deterministic_double_run() {
    let f = file(
        vec![
            rec(
                b"hfoo",
                EMPTY_NEW_ID,
                vec![int_mod(b"uhpm", 999), int_mod(b"umvs", 5)],
            ),
            rec(b"hfoo", EMPTY_NEW_ID, vec![real_mod(b"usca", 1.5)]),
            rec(b"hC01", EMPTY_NEW_ID, vec![int_mod(b"uhpm", 7)]),
        ],
        vec![
            rec(
                b"hfoo",
                b"hC01",
                vec![
                    int_mod(b"uhpm", 1),
                    int_mod(b"uhpm", 2),
                    aux_int_mod(b"ua1b", 7, (5, 2)),
                    code2_mod(b"ucd2", 9),
                ],
            ),
            rec(b"hC01", b"zC09", vec![str_mod(b"uabi", "A000")]),
        ],
    );
    let fields = [
        fcc(b"uhpm"),
        fcc(b"umvs"),
        fcc(b"usca"),
        fcc(b"ua1b"),
        fcc(b"ucd2"),
    ];

    let m1 = MergeModel::new(&f);
    let m2 = MergeModel::new(&f);
    for id in [b"hfoo", b"hC01", b"zC09"] {
        let t1 = m1.resolve(id, &fields).unwrap();
        let t2 = m2.resolve(id, &fields).unwrap();
        assert_eq!(
            t1,
            t2,
            "双实例同输入不一致: {}",
            String::from_utf8_lossy(id)
        );
        // 同实例复跑亦一致。
        assert_eq!(t1, m1.resolve(id, &fields).unwrap());
        // 非平凡内容：混合输入下 hC01 至少含一个 Conflict 与一个 Unknown。
        if *id == *b"hC01" {
            assert!(t1
                .bindings
                .iter()
                .any(|b| matches!(b, FieldBinding::Conflict { .. })));
            assert!(t1
                .bindings
                .iter()
                .any(|b| matches!(b, FieldBinding::Unknown { .. })));
        }
    }
}
