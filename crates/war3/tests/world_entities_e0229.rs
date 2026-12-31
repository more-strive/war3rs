//! E-0229 增补十二 消费测试：有效对象定义→可审计实体实例（世界实体刀）。
//!
//! 预期权威 = `docs/evidence/e0229.md` 增补十二（事实X-1 记录头语义/施加规则/
//! 在库门 FUN_6f64e810/FUN_6f6c5990 last-wins/原版相位先于修改相位）+
//! `evidence/summaries/e0229-objdb-merge-chain.txt`（断言 86/86）。
//! 语料：testdata 安装根（生效链四档）+ Human01 war3map.w3u（war3.mpq 档内
//! 提取，内存态资产不入库）。
//!
//! 验收红线（任务边界）：实体=有效定义的物化审计面，**零行为**——无战斗/
//! 寻路/动画/AI/世界推进断言；doo 放置面沿留（vt+0x60 行读体未逐体）。

use std::path::Path;

use war3::entity_store::EntityStore;
use war3::mapload::MapArchive;
use war3::mpq::{Archive, CryptTable};
use war3::objdata::{W3uFile, W3uMod, W3uRecord, W3uValue};
use war3::objdb::{EffectChain, FieldValue, ModTable, QueryError, UnitObjDb};
use war3::world_entities::{EntityId, InstantiateError, TemplateField};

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

/// Human01 容器字节（war3.mpq 按名提取）。
fn human01_bytes() -> Vec<u8> {
    let p = Path::new(CORPUS).join("war3.mpq");
    assert!(p.exists(), "缺基准语料 war3.mpq");
    let mut archive = Archive::open(&p).expect("war3.mpq 打开失败");
    let crypt = CryptTable::new();
    archive
        .read_file(&crypt, b"Maps\\Campaign\\Human01.w3m")
        .expect("Human01 提取失败")
}

/// Human01 war3map.w3u（门关=语料钉值，objdata 测试另证）。
fn human01_w3u() -> W3uFile {
    let blob = human01_bytes();
    // 临时名带单调序号：套件内并发调用（多测各取 Human01）不再互踩固定名
    // （2026-11-14 收口班在档 flake 归本窗——本刀收口）。
    static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("world_entities_e0229_h01_{seq}.tmp"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let mut map = MapArchive::open(&tmp).expect("打开 Human01");
    let _ = std::fs::remove_file(&tmp);
    let bytes = map.read(b"war3map.w3u").expect("Human01 应有 war3map.w3u");
    war3::objdata::parse_w3u(&bytes, false).expect("Human01 w3u 解析（门关=语料钉值）")
}

fn open_db() -> UnitObjDb {
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    UnitObjDb::load(&mut chain).expect("单位/物品族装载")
}

/// 合成对象档构造器（同 objdb 测试口径）。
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

/// 生效值断言便捷投影（Int 面）。
fn int_of(b: &TemplateField) -> i32 {
    match b {
        TemplateField::Effective(eff) => match &eff.value {
            FieldValue::Int(v) => *v,
            other => panic!("期望 Int，实得 {other:?}"),
        },
        TemplateField::Unresolved(e) => panic!("期望解析成功，实得 {e:?}"),
    }
}

// ---------------------------------------------------------------------------
// ① 标准值实体（Human01 原版表 hfoo：纯标准值+原版表修改+Unset 三形态）
// ---------------------------------------------------------------------------

#[test]
fn standard_value_entity_hfoo() {
    let db = open_db();
    let map = human01_w3u();
    let mut store = EntityStore::new();
    assert!(store.is_empty());

    let id = store
        .instantiate(&db, &map, b"hfoo", &[cc("uhpm"), cc("uabi"), cc("uhab")])
        .expect("hfoo 实例化");
    assert_eq!(id.get(), 0, "首个实体 ID=0（单调分配）");
    assert_eq!(store.len(), 1);

    // —— 纯标准值：uhpm=420（UnitBalance hfoo HP 语料钉值），无修改命中 ——
    let b = store.field(id, cc("uhpm")).expect("uhpm 已请求");
    match b {
        TemplateField::Effective(eff) => {
            assert_eq!(eff.value, FieldValue::Int(420));
            assert_eq!(eff.standard, FieldValue::Int(420));
            assert!(eff.applied.is_none(), "无 HP 修改命中");
        }
        TemplateField::Unresolved(e) => panic!("uhpm 应解析，实得 {e:?}"),
    }

    // —— 原版表修改：uabi（abilList）语料值=空串，applied=Original ——
    let b = store.field(id, cc("uabi")).expect("uabi 已请求");
    match b {
        TemplateField::Effective(eff) => {
            let applied = eff.applied.expect("原版表 uabi 应命中");
            assert_eq!(applied.table, ModTable::Original);
            assert_eq!(applied.mod_id, cc("uabi"));
            assert_eq!(
                eff.value,
                FieldValue::Str(Box::from(&b""[..])),
                "语料值=空串"
            );
        }
        TemplateField::Unresolved(e) => panic!("uabi 应解析，实得 {e:?}"),
    }

    // —— Unset（行/列在档但格缺）：uhab→heroAbilList，hfoo 唯一单位带未写格
    //    （语料探针钉值）——已解析态非 unresolved。——
    let b = store.field(id, cc("uhab")).expect("uhab 已请求");
    match b {
        TemplateField::Effective(eff) => {
            assert_eq!(eff.value, FieldValue::Unset);
            assert_eq!(eff.standard, FieldValue::Unset);
            assert!(eff.applied.is_none());
        }
        TemplateField::Unresolved(e) => panic!("uhab 应为 Unset 解析态，实得 {e:?}"),
    }
    assert!(
        store.entity(id).expect("实体在档").unresolved.is_empty(),
        "三字段全解析，无未决"
    );

    // —— 来源引用（ObjectDefinition 位相）：原版表+0 键命中、基=自身 ——
    let inst = store.entity(id).expect("实体在档");
    assert_eq!(inst.obj_id, *b"hfoo");
    assert_eq!(inst.source_table(), Some(ModTable::Original));
    assert_eq!(inst.map_source().unwrap().base_id, *b"hfoo");
    let rec = &map.original[inst.map_source().unwrap().record_index];
    assert_eq!(rec.obj_id, cc("hfoo"), "来源下标指向原版表 hfoo 记录");
    assert_eq!(inst.source_file(), ".w3u");
}

// ---------------------------------------------------------------------------
// ② 地图修改值+继承对象（Human01 修改表：hC01 基 hfoo / nC00 基 nvlk）
// ---------------------------------------------------------------------------

#[test]
fn custom_inheritance_entities() {
    let db = open_db();
    let map = human01_w3u();
    let mut store = EntityStore::new();

    // —— hC01（基 hfoo）：uhpm 420→1000（Custom 相位）；ua1b 11→1 ——
    let h01 = store
        .instantiate(&db, &map, b"hC01", &[cc("uhpm"), cc("ua1b")])
        .expect("hC01 实例化");
    let inst = store.entity(h01).expect("实体在档");
    assert_eq!(
        inst.source_table(),
        Some(ModTable::Custom),
        "修改表 +4 键命中"
    );
    assert_eq!(
        inst.map_source().unwrap().base_id,
        *b"hfoo",
        "基=+0（事实X-1）"
    );
    let rec = &map.custom[inst.map_source().unwrap().record_index];
    assert_eq!(rec.level, cc("hC01"), "来源下标指向修改表 hC01 记录");
    assert_eq!(rec.obj_id, cc("hfoo"), "记录头基 id=hfoo");

    let b = store.field(h01, cc("uhpm")).expect("uhpm 已请求");
    match b {
        TemplateField::Effective(eff) => {
            assert_eq!(eff.standard, FieldValue::Int(420), "标准值=基 hfoo HP");
            assert_eq!(int_of(b), 1000, "最终值=修改 1000");
            let applied = eff.applied.expect("应命中修改");
            assert_eq!(applied.table, ModTable::Custom);
        }
        TemplateField::Unresolved(e) => panic!("uhpm 应解析，实得 {e:?}"),
    }
    assert_eq!(
        int_of(store.field(h01, cc("ua1b")).expect("ua1b 已请求")),
        1,
        "ua1b 11→1"
    );

    // —— nC00（基 nvlk）：umvs=200（继承基行标准值+修改覆盖）——
    let n00 = store
        .instantiate(&db, &map, b"nC00", &[cc("umvs")])
        .expect("nC00 实例化");
    assert_eq!(
        int_of(store.field(n00, cc("umvs")).expect("umvs 已请求")),
        200
    );
    assert_eq!(
        store
            .entity(n00)
            .expect("实体在档")
            .map_source()
            .unwrap()
            .base_id,
        *b"nvlk"
    );
    assert_eq!(store.len(), 2);
}

// ---------------------------------------------------------------------------
// ③ 合成继承链（原版相位先于修改相位 FUN_6f6e5ca0）+ 模板共享
// ---------------------------------------------------------------------------

#[test]
fn synthetic_inheritance_chain_and_template_sharing() {
    let db = open_db();
    // 原版改 hfoo（uhpm=999）→ 修改表 hfoo 基新建 zC09（uhpm=1）。
    let m = synth(
        vec![rec("hfoo", "\0\0\0\0", vec![int_mod("uhpm", 999)])],
        vec![rec("hfoo", "zC09", vec![int_mod("uhpm", 1)])],
    );
    let mut store = EntityStore::new();

    // —— 原版表相位：hfoo → 999（标准 420 被同族修改覆盖）——
    let hfoo = store
        .instantiate(&db, &m, b"hfoo", &[cc("uhpm")])
        .expect("hfoo 实例化");
    assert_eq!(int_of(store.field(hfoo, cc("uhpm")).expect("uhpm")), 999);

    // —— 继承+覆盖：zC09 继承基的原版相位（999）再被自身 Custom 相位（1）
    //    末次覆盖（last-wins）——
    let z1 = store
        .instantiate(&db, &m, b"zC09", &[cc("uhpm")])
        .expect("zC09 实例化");
    let b = store.field(z1, cc("uhpm")).expect("uhpm");
    assert_eq!(int_of(b), 1, "Custom 相位末次覆盖");
    match b {
        TemplateField::Effective(eff) => {
            assert_eq!(eff.standard, FieldValue::Int(420), "标准值仍=基行 420");
            assert_eq!(eff.applied.expect("命中").table, ModTable::Custom);
        }
        TemplateField::Unresolved(e) => panic!("uhpm 应解析，实得 {e:?}"),
    }
    assert_eq!(
        store
            .entity(z1)
            .expect("实体在档")
            .map_source()
            .unwrap()
            .base_id,
        *b"hfoo"
    );

    // —— 模板共享：同对象×同字段签名 → 同 TemplateId；不同签名 → 新模板 ——
    let z2 = store
        .instantiate(&db, &m, b"zC09", &[cc("uhpm")])
        .expect("zC09 二次实例化");
    assert_ne!(z1, z2, "实体 ID 唯一");
    assert_eq!(
        store.entity(z1).unwrap().template_id,
        store.entity(z2).unwrap().template_id,
        "同签名模板共享"
    );
    assert_eq!(store.template_count(), 2, "hfoo+zC09 两模板");
    let z3 = store
        .instantiate(&db, &m, b"zC09", &[cc("uhpm"), cc("umvs")])
        .expect("zC09 扩字段集");
    assert_eq!(
        store.template_count(),
        3,
        "字段签名变=新模板（签名序=字段序）"
    );
    assert_ne!(
        store.entity(z3).unwrap().template_id,
        store.entity(z1).unwrap().template_id
    );
    assert_eq!(store.by_object(b"zC09").len(), 3, "对象反查实例集");
    assert_eq!(store.by_object(b"hfoo"), [hfoo].as_slice());
    assert!(store.by_object(b"hpea").is_empty());
}

// ---------------------------------------------------------------------------
// ④ 缺失/失败路径（来源门/定义门/字段级未决三段分流）
// ---------------------------------------------------------------------------

#[test]
fn error_paths_and_unresolved_fields() {
    let db = open_db();
    let map = human01_w3u();
    let mut store = EntityStore::new();

    // —— 来源门：纯标准库对象无地图记录（hpea 农民在五带、不在 Human01 双表）——
    let err = store
        .instantiate(&db, &map, b"hpea", &[cc("uhpm")])
        .expect_err("hpea 应拒：无地图来源");
    assert_eq!(err, InstantiateError::NoMapSource(*b"hpea"));
    assert_eq!(err.reason(), "对象无地图记录（来源门）");

    // —— 来源门（Booty Bay 面）：零 w3u 会话（合成空档）任何对象拒 ——
    let empty = synth(vec![], vec![]);
    let err = store
        .instantiate(&db, &empty, b"hfoo", &[cc("uhpm")])
        .expect_err("空档 hfoo 应拒");
    assert!(matches!(err, InstantiateError::NoMapSource(_)));
    assert!(store.is_empty(), "拒绝路径零登记");

    // —— 定义门：地图有记录但五带全缺（XXXX 原版表记录）——
    let m3 = synth(
        vec![rec("XXXX", "\0\0\0\0", vec![int_mod("uhpm", 5)])],
        vec![],
    );
    let err = store
        .instantiate(&db, &m3, b"XXXX", &[cc("uhpm")])
        .expect_err("XXXX 应拒：五带全缺");
    assert_eq!(err.reason(), "对象五带全缺（定义门）");
    match err {
        InstantiateError::UnknownObject { id, missing_bands } => {
            assert_eq!(id, *b"XXXX");
            assert_eq!(missing_bands.len(), 5, "五带全缺清单");
        }
        other => panic!("UnknownObject 期望，实得 {other:?}"),
    }

    // —— 定义门：修改表新对象基不在库（zC08 基 XXXX）——
    let m4 = synth(vec![], vec![rec("XXXX", "zC08", vec![int_mod("uhpm", 5)])]);
    let err = store
        .instantiate(&db, &m4, b"zC08", &[cc("uhpm")])
        .expect_err("基不在库应拒");
    assert!(matches!(err, InstantiateError::UnknownObject { .. }));

    // —— 字段级未决（不阻断实例化）：虚带/未知 fourCC/辅对 ——
    // Human01：unam→Profile 虚带（e0229 沿留面）。
    let id = store
        .instantiate(&db, &map, b"hC01", &[cc("unam"), cc("zzzz")])
        .expect("字段级失败不阻断");
    match store.field(id, cc("unam")).expect("unam 已请求") {
        TemplateField::Unresolved(QueryError::ProfileBand) => {}
        other => panic!("unam 应 Unresolved(ProfileBand)，实得 {other:?}"),
    }
    match store.field(id, cc("zzzz")).expect("zzzz 已请求") {
        TemplateField::Unresolved(QueryError::UnknownField(f)) => assert_eq!(*f, cc("zzzz")),
        other => panic!("zzzz 应 Unresolved(UnknownField)，实得 {other:?}"),
    }
    assert_eq!(
        store.entity(id).unwrap().unresolved.as_ref(),
        [cc("unam"), cc("zzzz")].as_slice(),
        "实例级未决清单（请求序）"
    );

    // type 2 覆盖生效，辅对施加仍未决。
    let m5 = synth(
        vec![],
        vec![rec(
            "hfoo",
            "zC07",
            vec![W3uMod {
                id: cc("ucol"),
                vtype: 2,
                aux: None,
                value: W3uValue::Unreal(48.5),
                tail: None,
            }],
        )],
    );
    let id = store
        .instantiate(&db, &m5, b"zC07", &[cc("ucol")])
        .expect("type 2 覆盖进入实体模板");
    let Some(TemplateField::Effective(field)) = store.field(id, cc("ucol")) else {
        panic!("ucol 应取 type 2 的生效值");
    };
    assert_eq!(field.value, FieldValue::Real(48.5));
    assert!(store.entity(id).unwrap().unresolved.is_empty());
    let m6 = synth(
        vec![],
        vec![rec(
            "hfoo",
            "zC06",
            vec![W3uMod {
                id: cc("uhpm"),
                vtype: 0,
                aux: Some((1, 1)),
                value: W3uValue::Int(5),
                tail: None,
            }],
        )],
    );
    let id = store
        .instantiate(&db, &m6, b"zC06", &[cc("uhpm")])
        .expect("辅对不阻断实例化");
    assert!(matches!(
        store.field(id, cc("uhpm")),
        Some(TemplateField::Unresolved(QueryError::UnprovenAux))
    ));
}

// ---------------------------------------------------------------------------
// ⑤ 查询接口稳定面（GameTick 前置：ID/迭代/反查/字段/越界）
// ---------------------------------------------------------------------------

#[test]
fn query_interface_stability() {
    let db = open_db();
    let map = human01_w3u();
    let mut store = EntityStore::new();
    let a = store
        .instantiate(&db, &map, b"hfoo", &[cc("uhpm")])
        .unwrap();
    let b = store
        .instantiate(&db, &map, b"hC01", &[cc("uhpm")])
        .unwrap();
    let c = store
        .instantiate(&db, &map, b"hC01", &[cc("uhpm")])
        .unwrap();
    assert_eq!((a.get(), b.get(), c.get()), (0, 1, 2), "ID 单调连续");

    // 全量迭代=登记序。
    let ids: Vec<_> = store.entities().map(|e| e.entity_id).collect();
    assert_eq!(ids, vec![a, b, c]);

    // ID 直查与越界。
    assert_eq!(store.entity(a).unwrap().obj_id, *b"hfoo");
    assert!(store.entity(EntityId::new(9999)).is_none());

    // 模板审计访问。
    let tid = store.entity(b).unwrap().template_id;
    let tpl = store.template(tid).expect("模板在池");
    assert_eq!(tpl.obj_id, *b"hC01");
    assert_eq!(tpl.base_id, *b"hfoo");
    assert!(store
        .template(war3::world_entities::TemplateId::new(9999))
        .is_none());

    // 字段查询：未请求字段 None；绑定序内命中。
    assert!(store.field(a, cc("umvs")).is_none());
    assert_eq!(int_of(store.field(b, cc("uhpm")).unwrap()), 1000);

    // 对象反查。
    assert_eq!(store.by_object(b"hC01"), [b, c].as_slice());
    assert_eq!(store.len(), 3);
    assert!(!store.is_empty());
}

// ---------------------------------------------------------------------------
// ⑥ 语料钉值字段样例集（UNIT_PINNED_FIELDS 全集消费：六绑定结局逐位对位）
// ---------------------------------------------------------------------------

#[test]
fn pinned_field_set_acceptance() {
    assert_eq!(
        war3::world_entities::UNIT_PINNED_FIELDS,
        [
            cc("uhpm"),
            cc("umvs"),
            cc("ua1b"),
            cc("uabi"),
            cc("uhab"),
            cc("unam"),
        ],
        "样例集=e0229 语料锚六字段（模块常量纪律）"
    );

    let db = open_db();
    let map = human01_w3u();
    let mut store = EntityStore::new();
    let id = store
        .instantiate(
            &db,
            &map,
            b"hC01",
            &war3::world_entities::UNIT_PINNED_FIELDS,
        )
        .expect("hC01 全字段集实例化");

    // uhpm：420→1000（Custom 相位，继承基行标准值）。
    assert_eq!(int_of(store.field(id, cc("uhpm")).unwrap()), 1000);
    // umvs：基 hfoo 行标准值（无修改命中——已解析态，值不在此另钉）。
    assert!(matches!(
        store.field(id, cc("umvs")),
        Some(TemplateField::Effective(_))
    ));
    // ua1b：11→1。
    assert_eq!(int_of(store.field(id, cc("ua1b")).unwrap()), 1);
    // uabi：继承链串值面——hC01 继承基的原版表相位（hfoo uabi=空串）。
    match store.field(id, cc("uabi")).unwrap() {
        TemplateField::Effective(eff) => {
            assert_eq!(eff.value, FieldValue::Str(Box::from(&b""[..])));
            assert_eq!(
                eff.applied.expect("基原版表相位命中").table,
                ModTable::Original
            );
        }
        TemplateField::Unresolved(e) => panic!("uabi 应解析，实得 {e:?}"),
    }
    // uhab：基行未写格=Unset 解析态（非未决）。
    match store.field(id, cc("uhab")).unwrap() {
        TemplateField::Effective(eff) => assert_eq!(eff.value, FieldValue::Unset),
        TemplateField::Unresolved(e) => panic!("uhab 应 Unset，实得 {e:?}"),
    }
    // unam：Profile 虚带=唯一未决。
    assert_eq!(
        store.entity(id).unwrap().unresolved.as_ref(),
        [cc("unam")].as_slice()
    );
}
