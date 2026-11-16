//! E-0229 增补十二 消费测试：同表同键记录覆盖=**末记录整槽替换**
//! （objdb 归属窗纠错刀，2026-11-16）。
//!
//! 预期权威 = `docs/evidence/e0229.md` 增补十二 事实U-1/T-1/X-1 +
//! raw `evidence/raw/out-20261114050739-e0229u-apply-core-tuaa.json`
//! （`ev_4fe7445f…` FUN_6f6c5990 伪码：0x18 步长槽，键命中=+0/+4/mods/
//! 计数全来自末记录——早记录不相交字段不存活）。
//!
//! 验收红线：同键早记录字段不得存活（回落标准值路径）；末记录字段照常施加；
//! 单记录行为不变；不夹带跨表竞争规则（继承面结构不动）。

use std::path::Path;

use war3::objdata::{W3uFile, W3uMod, W3uRecord, W3uValue};
use war3::objdb::{EffectChain, FieldValue, ModTable, UnitObjDb};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// fourCC 构造（LE）。
fn cc(s: &str) -> u32 {
    let b = s.as_bytes();
    assert_eq!(b.len(), 4);
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

/// 合成对象档构造器（零语料依赖；标准值仍取真档钉值 hfoo×uhpm=420）。
fn synth(original: Vec<W3uRecord>, custom: Vec<W3uRecord>) -> W3uFile {
    W3uFile {
        version: 1,
        original,
        custom,
    }
}

fn rec(obj: &str, second: &str, mods: Vec<W3uMod>) -> W3uRecord {
    W3uRecord {
        obj_id: cc(obj),
        level: cc(second),
        mods,
    }
}

fn int_mod(id: &str, v: i32) -> W3uMod {
    W3uMod {
        id: cc(id),
        vtype: 0,
        aux: None,
        value: W3uValue::Int(v as u32),
        tail: None,
    }
}

/// 原版表记录（+4 空=事实X-1 原版表头形态）。
fn orig_rec(obj: &str, mods: Vec<W3uMod>) -> W3uRecord {
    rec(obj, "\0\0\0\0", mods)
}

fn open_db() -> UnitObjDb {
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    UnitObjDb::load(&mut chain).expect("单位/物品族装载")
}

// ---------------------------------------------------------------------------
// ① 直接 original 查询：同键两记录=末记录整槽替换
// ---------------------------------------------------------------------------

#[test]
fn original_same_key_last_record_replaces() {
    let db = open_db();
    // 早记录 uhpm=999（A），末记录仅 umvs=77（B）。
    let map = synth(
        vec![
            orig_rec("hfoo", vec![int_mod("uhpm", 999)]),
            orig_rec("hfoo", vec![int_mod("umvs", 77)]),
        ],
        vec![],
    );

    // 查询 A（uhpm）：早记录覆盖不存活 → 回落既有标准值查询路径。
    let eff = db
        .effective_field(b"hfoo", cc("uhpm"), &map)
        .expect("hfoo uhpm 查询");
    assert_eq!(eff.standard, FieldValue::Int(420), "标准值=hfoo HP 420");
    assert_eq!(eff.value, FieldValue::Int(420), "早记录 uhpm=999 不存活");
    assert!(eff.applied.is_none(), "末记录无 uhpm 条目→无施加命中");

    // 查询 B（umvs）：末记录值照常施加。
    let eff = db
        .effective_field(b"hfoo", cc("umvs"), &map)
        .expect("hfoo umvs 查询");
    assert_eq!(eff.value, FieldValue::Int(77), "末记录 umvs=77 施加");
    let applied = eff.applied.expect("末记录 umvs 应命中");
    assert_eq!(applied.table, ModTable::Original);
    assert_eq!(applied.mod_id, cc("umvs"));
}

// ---------------------------------------------------------------------------
// ② custom 基侧 original 查询：基键末记录选择一致
// ---------------------------------------------------------------------------

#[test]
fn custom_base_side_original_last_record() {
    let db = open_db();
    let map = synth(
        vec![
            orig_rec("hfoo", vec![int_mod("uhpm", 999)]),
            orig_rec("hfoo", vec![int_mod("umvs", 77)]),
        ],
        vec![zc09_custom_record()],
    );

    // 查询 A（uhpm）经 custom 对象（基 hfoo 早记录）：不继承。
    let eff = db
        .effective_field(b"zC09", cc("uhpm"), &map)
        .expect("zC09 uhpm 查询");
    assert_eq!(eff.standard, FieldValue::Int(420), "标准值=基 hfoo HP 420");
    assert_eq!(eff.value, FieldValue::Int(420), "基早记录 uhpm=999 不继承");
    assert!(eff.applied.is_none(), "本记录无 uhpm 条目");

    // 查询 B（umvs）经 custom 对象：基末记录施加（继承面结构不动）。
    let eff = db
        .effective_field(b"zC09", cc("umvs"), &map)
        .expect("zC09 umvs 查询");
    assert_eq!(eff.value, FieldValue::Int(77), "基末记录 umvs=77 继承");
    let applied = eff.applied.expect("基末记录 umvs 应命中");
    assert_eq!(applied.table, ModTable::Original);

    // 本记录（Custom 相位）施加不受基侧选择影响。
    let eff = db
        .effective_field(b"zC09", cc("ua1b"), &map)
        .expect("zC09 ua1b 查询");
    assert_eq!(eff.standard, FieldValue::Int(11), "标准值=hfoo dmgplus1 11");
    assert_eq!(eff.value, FieldValue::Int(3), "本记录 ua1b=3");
    let applied = eff.applied.expect("本记录 ua1b 应命中");
    assert_eq!(applied.table, ModTable::Custom);
}

/// ②的 custom 记录：基 hfoo→新 id zC09，仅携 ua1b=3。
fn zc09_custom_record() -> W3uRecord {
    rec("hfoo", "zC09", vec![int_mod("ua1b", 3)])
}

// ---------------------------------------------------------------------------
// ③ custom 同键末记录选择
// ---------------------------------------------------------------------------

#[test]
fn custom_same_key_last_record_selection() {
    let db = open_db();
    // custom 同 +4 键（zC09）两记录：早 uhpm=5，末仅 umvs=66。
    let map = synth(
        vec![],
        vec![
            rec("hfoo", "zC09", vec![int_mod("uhpm", 5)]),
            rec("hfoo", "zC09", vec![int_mod("umvs", 66)]),
        ],
    );

    // 查询 A（uhpm）：早 custom 记录被整替 → 回落基标准值。
    let eff = db
        .effective_field(b"zC09", cc("uhpm"), &map)
        .expect("zC09 uhpm 查询");
    assert_eq!(eff.standard, FieldValue::Int(420), "标准值=基 hfoo HP 420");
    assert_eq!(
        eff.value,
        FieldValue::Int(420),
        "早 custom 记录 uhpm=5 不存活"
    );
    assert!(eff.applied.is_none(), "末记录无 uhpm 条目");

    // 查询 B（umvs）：末记录值施加。
    let eff = db
        .effective_field(b"zC09", cc("umvs"), &map)
        .expect("zC09 umvs 查询");
    assert_eq!(eff.value, FieldValue::Int(66), "末 custom 记录 umvs=66");
    let applied = eff.applied.expect("末 custom 记录应命中");
    assert_eq!(applied.table, ModTable::Custom);
}

// ---------------------------------------------------------------------------
// ④ 单记录行为不变
// ---------------------------------------------------------------------------

#[test]
fn single_record_behavior_unchanged() {
    let db = open_db();

    // 原版表单记录：照常施加。
    let map = synth(vec![orig_rec("hfoo", vec![int_mod("uhpm", 999)])], vec![]);
    let eff = db
        .effective_field(b"hfoo", cc("uhpm"), &map)
        .expect("单记录施加");
    assert_eq!(eff.value, FieldValue::Int(999));
    assert_eq!(eff.applied.expect("单记录命中").table, ModTable::Original);

    // custom 单记录：照常施加（继承基标准值）。
    let map = synth(vec![], vec![rec("hfoo", "zC09", vec![int_mod("uhpm", 5)])]);
    let eff = db
        .effective_field(b"zC09", cc("uhpm"), &map)
        .expect("custom 单记录施加");
    assert_eq!(eff.standard, FieldValue::Int(420));
    assert_eq!(eff.value, FieldValue::Int(5));
    assert_eq!(eff.applied.expect("命中").table, ModTable::Custom);

    // 空表：纯标准值路径。
    let map = synth(vec![], vec![]);
    let eff = db
        .effective_field(b"hfoo", cc("uhpm"), &map)
        .expect("空表纯标准值");
    assert_eq!(eff.value, FieldValue::Int(420));
    assert!(eff.applied.is_none());
}

// ---------------------------------------------------------------------------
// ⑤ map_record 与 effective_field 记录选择一致性
// ---------------------------------------------------------------------------

#[test]
fn map_record_selection_consistency() {
    let db = open_db();
    let map = synth(
        vec![
            orig_rec("hfoo", vec![int_mod("uhpm", 999)]),
            orig_rec("hfoo", vec![int_mod("umvs", 77)]),
        ],
        vec![
            rec("hfoo", "zC09", vec![int_mod("uhpm", 5)]),
            rec("hfoo", "zC09", vec![int_mod("umvs", 66)]),
        ],
    );

    // original 面：末记录下标（1），基=自身。
    let r = db.map_record(b"hfoo", &map).expect("hfoo 应有记录");
    assert_eq!(r.table, ModTable::Original);
    assert_eq!(r.base_id, *b"hfoo");
    assert_eq!(r.record_index, 1, "末记录下标=1（早=0）");
    // 一致性：该下标处记录正是 effective_field 的施加来源（umvs=77 在末记录）。
    assert!(map.original[r.record_index]
        .mods
        .iter()
        .any(|m| m.id == cc("umvs") && matches!(m.value, W3uValue::Int(77))));

    // custom 面：末记录下标（1），基=+0（hfoo）。
    let r = db.map_record(b"zC09", &map).expect("zC09 应有记录");
    assert_eq!(r.table, ModTable::Custom);
    assert_eq!(r.base_id, *b"hfoo");
    assert_eq!(r.record_index, 1, "末 custom 记录下标=1（早=0）");
    assert!(map.custom[r.record_index]
        .mods
        .iter()
        .any(|m| m.id == cc("umvs") && matches!(m.value, W3uValue::Int(66))));

    // 施加值对合（同一 map：hfoo umvs=77 / zC09 umvs=66 均来自末记录）。
    assert_eq!(
        db.effective_field(b"hfoo", cc("umvs"), &map)
            .expect("hfoo umvs")
            .value,
        FieldValue::Int(77)
    );
    assert_eq!(
        db.effective_field(b"zC09", cc("umvs"), &map)
            .expect("zC09 umvs")
            .value,
        FieldValue::Int(66)
    );

    // 无记录对象=None。
    assert!(db.map_record(b"hC01", &map).is_none());
}
