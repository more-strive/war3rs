//! E-0229 增补十二 消费测试：对象数据库标准库装载 + 有效定义查询
//! （对象数据班·刀O-W 消费）。
//!
//! 预期权威 = `docs/evidence/e0229.md` 增补十二（事实P-2/P-3/W-1/X-1 +
//! 施加规则）+ `evidence/summaries/e0229-objdb-merge-chain.txt`（断言 86/86）。
//! 语料：testdata 安装根（生效链四档）+ Human01 war3map.w3u（war3.mpq 档内
//! 提取，内存态资产不入库）。
//!
//! 验收红线：**对象定义可查询≠单位已实例化或具备战斗行为**——本面纯只读
//! 组合查询，无任何模拟。

use std::path::Path;

use war3::mapload::MapArchive;
use war3::mpq::{Archive, CryptTable};
use war3::objdata::{W3uFile, W3uMod, W3uRecord, W3uValue};
use war3::objdb::{EffectChain, FieldValue, ModTable, QueryError, UnitObjDb, EFFECTIVE_CHAIN};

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

/// Human01 war3map.w3u（已解析；gate=关为语料钉值，objdata 测试另证）。
fn human01_w3u() -> W3uFile {
    use std::sync::atomic::{AtomicU32, Ordering};
    static TMP_SEQ: AtomicU32 = AtomicU32::new(0);
    let blob = human01_bytes();
    // 调用唯一临时名：写后即删型容器在并行 cargo 跑下互踩固定名——
    // 2026-11-15 全量跑实案（UnexpectedEof）以 pid 后缀隔离了跨进程第二
    // 实例；2026-11-16 门禁复跑暴露**同进程内多测试线程**共用 pid 名仍互踩
    // （并发 write/open/delete 交错 → 半态文件 EOF），补原子序号做到每次
    // 调用唯一（pid×seq 两维隔离）。
    let tmp = std::env::temp_dir().join(format!(
        "objdb_e0229_h01_{}_{}.tmp",
        std::process::id(),
        TMP_SEQ.fetch_add(1, Ordering::Relaxed)
    ));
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

// ---------------------------------------------------------------------------
// ① 生效链覆盖序（E-0044/E-0130）
// ---------------------------------------------------------------------------

#[test]
fn effect_chain_priority() {
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    // 标准 SLK：War3Patch 胜出（E-0130 清单：Units\UnitData.slk|War3Patch）。
    let hit = chain
        .read_effective(b"Units\\UnitData.slk")
        .expect("UnitData 在档");
    assert_eq!(hit.winner, 0, "标准带胜出档=War3Patch（链首）");
    assert!(!hit.bytes.is_empty());
    // 大小写折叠：canonical 名（选择器拼名形 Units\UnitUI）命中档内实名
    // Units\unitUI.slk（CryptTable::hash_string to_ascii_uppercase）。
    let hit = chain
        .read_effective(b"Units\\UnitUI.slk")
        .expect("大小写折叠应命中");
    assert_eq!(hit.winner, 0);
    // 仅 war3.mpq 在档的条目：胜出档=war3（链尾）——优先序方向验证
    // （E-0130：H01Arthas02.mp3|war3.mpq；战役地图 w3m 本体胜出=War3Patch）。
    let hit = chain
        .read_effective(b"Sound\\Dialogue\\HumanCampaign\\Human01\\H01Arthas02.mp3")
        .expect("war3 独有条目在档");
    assert_eq!(hit.winner, 3, "war3 独有条目胜出档=war3（链尾）");
    let hit = chain
        .read_effective(b"Maps\\Campaign\\Human01.w3m")
        .expect("Human01 在档");
    assert_eq!(hit.winner, 0, "战役地图胜出=War3Patch（war3 份被覆盖）");
    // 全链未命中。
    assert!(chain.read_effective(b"NO\\SUCH\\FILE.bin").is_none());
    // 链序常量（E-0044 键值降序）。
    assert_eq!(EFFECTIVE_CHAIN[0], "War3Patch.mpq");
    assert_eq!(
        EFFECTIVE_CHAIN,
        ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
    );
}

// ---------------------------------------------------------------------------
// ② 标准带索引化 + MetaData 映射（事实P-3/W-1）
// ---------------------------------------------------------------------------

#[test]
fn unit_family_bands_and_meta() {
    let db = open_db();
    // 五带行键在档（hfoo）；键列=列 0 'S' 格（HDBENTRY 寻址）。
    for band in [
        "UnitUI",
        "UnitData",
        "UnitBalance",
        "UnitAbilities",
        "UnitWeapons",
    ] {
        assert!(
            db.band(band).expect(band).has_row(b"hfoo"),
            "{band} 应有 hfoo 行"
        );
    }
    // ItemData 独立主档（物品行键族）。
    let item = db.band("ItemData").expect("ItemData");
    assert!(item.has_row(b"ckng"), "ItemData 应有 ckng 行（语料键样本）");
    // UnitBalance 稀疏表头：HP 列可达（事实W-1：X23；表头空洞≠无列）。
    let bal = db.band("UnitBalance").expect("UnitBalance");
    assert!(bal.cell(b"hfoo", b"HP").is_some(), "hfoo×HP 格应在档");
    assert!(
        bal.cell(b"hfoo", b"HP").expect("格").as_cell().as_int() == 420,
        "hfoo HP=420（语料钉值）"
    );
    // 六带与 CUnitDB 装载带交叉（objdata::CUNITDB_AUX_SLKS ⊂ 本库基名面）。
    for base in war3::objdata::CUNITDB_AUX_SLKS {
        assert!(
            war3::objdb::UNIT_FAMILY_BANDS
                .iter()
                .any(|(_, b)| *b == base),
            "CUnitDB 辅档 {base} 应在库面"
        );
    }
    // MetaData（UnitMetaData 267 行语料钉值；事实W-1）。
    let meta = db.meta();
    assert_eq!(meta.len(), 267, "UnitMetaData 行数（语料钉值）");
    assert_eq!(meta.base, "Units\\UnitMetaData");
    let uhpm = meta.field(cc("uhpm")).expect("uhpm 映射");
    assert_eq!(uhpm.field.as_ref(), b"HP");
    assert_eq!(uhpm.slk.as_ref(), b"UnitBalance");
    assert_eq!(uhpm.typ.as_ref(), b"int");
    assert_eq!(uhpm.index, -1, "非分级字段 index=-1");
    let umvs = meta.field(cc("umvs")).expect("umvs");
    assert_eq!(umvs.field.as_ref(), b"spd");
    assert_eq!(umvs.slk.as_ref(), b"UnitBalance");
    let ua1b = meta.field(cc("ua1b")).expect("ua1b");
    assert_eq!(ua1b.field.as_ref(), b"dmgplus1");
    assert_eq!(ua1b.slk.as_ref(), b"UnitWeapons");
    // 虚带样例（"Profile"=单位串面）。
    assert_eq!(
        meta.field(cc("unam")).expect("unam").slk.as_ref(),
        b"Profile"
    );
    // 未知 fourCC（引擎映射面外）。
    assert!(meta.field(cc("zzzz")).is_none());
}

// ---------------------------------------------------------------------------
// ③ 有效定义查询验收（标准值→修改施加→最终值；Human01 语料）
// ---------------------------------------------------------------------------

#[test]
fn effective_human01_acceptance() {
    let db = open_db();
    let map = human01_w3u();

    // —— 验收字段 1：hC01（基 hfoo）uhpm（HP/UnitBalance/int）——
    // 标准值：UnitBalance hfoo HP=420 → 修改施加：uhpm:i1000 → 最终 1000。
    let eff = db
        .effective_field(b"hC01", cc("uhpm"), &map)
        .expect("hC01 uhpm 查询");
    assert_eq!(eff.standard, FieldValue::Int(420), "标准值=hfoo HP 420");
    assert_eq!(eff.value, FieldValue::Int(1000), "最终值=修改 1000");
    let applied = eff.applied.expect("应命中修改");
    assert_eq!(applied.table, ModTable::Custom, "修改表相位（+4 键 hC01）");
    assert_eq!(applied.mod_id, cc("uhpm"));

    // —— 验收字段 2：hC01 ua1b（dmgplus1/UnitWeapons/int）：11→1 ——
    let eff = db
        .effective_field(b"hC01", cc("ua1b"), &map)
        .expect("hC01 ua1b 查询");
    assert_eq!(eff.standard, FieldValue::Int(11));
    assert_eq!(eff.value, FieldValue::Int(1));

    // —— 基对象无 HP 修改：hfoo uhpm 纯标准值（原版表 mods=uabi 不及 HP）——
    let eff = db
        .effective_field(b"hfoo", cc("uhpm"), &map)
        .expect("hfoo uhpm 查询");
    assert_eq!(eff.value, FieldValue::Int(420));
    assert_eq!(eff.standard, FieldValue::Int(420));
    assert!(eff.applied.is_none(), "无 HP 修改命中");

    // —— 原版表相位：hfoo uabi（abilList/UnitAbilities/string）串值覆盖
    //    （语料值=空串=清空技能表；TRIGSTR 形态见 nC00 unam=Profile 虚带）。——
    let eff = db
        .effective_field(b"hfoo", cc("uabi"), &map)
        .expect("hfoo uabi 查询");
    let applied = eff.applied.expect("原版表 uabi 应命中");
    assert_eq!(applied.table, ModTable::Original);
    assert_eq!(
        eff.value,
        FieldValue::Str(Box::from(&b""[..])),
        "语料值=空串"
    );

    // —— nC00（基 nvlk）umvs（spd/UnitBalance/int）：修改 200 ——
    let eff = db
        .effective_field(b"nC00", cc("umvs"), &map)
        .expect("nC00 umvs 查询");
    assert_eq!(eff.value, FieldValue::Int(200));
    assert!(eff.applied.is_some());

    // —— 虚带：unam→Profile 显式分流（wts/TRIGSTR 链沿留）——
    let err = db
        .effective_field(b"hC01", cc("unam"), &map)
        .expect_err("unam 应走 ProfileBand");
    assert!(matches!(err, QueryError::ProfileBand));
}

// ---------------------------------------------------------------------------
// ④ 失败/缺失路径（已证失败面+合成沿留面）
// ---------------------------------------------------------------------------

/// 合成对象档构造器。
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

#[test]
fn effective_missing_and_failure_paths() {
    let db = open_db();
    let map = human01_w3u();

    // —— 未知对象：五带全缺（引擎口径：UnitUI 缺=致命 not valid in game；
    //    本面统一 UnknownObject 报缺失带清单）。——
    let err = db
        .effective_field(b"XXXX", cc("uhpm"), &map)
        .expect_err("未知对象应失败");
    match err {
        QueryError::UnknownObject { id, missing_bands } => {
            assert_eq!(id, *b"XXXX");
            assert_eq!(missing_bands.len(), 5, "五带全缺清单");
        }
        other => panic!("UnknownObject 期望，实得 {other:?}"),
    }

    // —— 未知 fourCC：MetaData 映射面外（事实V/W——引擎无字面量表，
    //    未含即不可解，不猜）。——
    let err = db
        .effective_field(b"hfoo", cc("zzzz"), &map)
        .expect_err("未知 fourCC 应失败");
    assert!(matches!(err, QueryError::UnknownField(f) if f == cc("zzzz")));

    // —— 缺档路径：Booty Bay 0/7（对象族缺档=纯标准值查询面）。——
    let empty = synth(vec![], vec![]);
    let eff = db
        .effective_field(b"hfoo", cc("uhpm"), &empty)
        .expect("缺档=纯标准值");
    assert_eq!(eff.value, FieldValue::Int(420));
    assert_eq!(eff.standard, FieldValue::Int(420));
    assert!(eff.applied.is_none());

    // —— 相位序+继承（FUN_6f6e5ca0 原版相位先于修改相位；item 支直证，
    //    单位族按同一规则承载）：原版改 hfoo→修改表 hfoo 基新建 zC09 ——
    //    zC09 继承基的原版修改再被自身修改覆盖（last-wins）。——
    let m = synth(
        vec![rec("hfoo", "\0\0\0\0", vec![int_mod("uhpm", 999)])],
        vec![rec("hfoo", "zC09", vec![int_mod("uhpm", 1)])],
    );
    let eff = db
        .effective_field(b"hfoo", cc("uhpm"), &m)
        .expect("原版表修改");
    assert_eq!(eff.standard, FieldValue::Int(420));
    assert_eq!(eff.value, FieldValue::Int(999));
    let eff = db
        .effective_field(b"zC09", cc("uhpm"), &m)
        .expect("修改表继承+覆盖");
    assert_eq!(eff.value, FieldValue::Int(1), "Custom 相位末次覆盖");
    // 同相位内同字段多条目：后条目覆盖先条目（序列化序推断，沿留注记）。
    let m2 = synth(
        vec![],
        vec![rec(
            "hfoo",
            "zC09",
            vec![int_mod("uhpm", 5), int_mod("uhpm", 7)],
        )],
    );
    let eff = db
        .effective_field(b"zC09", cc("uhpm"), &m2)
        .expect("双条目覆盖序");
    assert_eq!(eff.value, FieldValue::Int(7));

    // —— 在库门：修改表基不在库（引擎门 FUN_6f6d5740 丢弃同形）→
    //    查询该新 id=UnknownObject。——
    let m3 = synth(vec![], vec![rec("XXXX", "zC08", vec![int_mod("uhpm", 5)])]);
    let err = db
        .effective_field(b"zC08", cc("uhpm"), &m3)
        .expect_err("基不在库应失败");
    assert!(matches!(err, QueryError::UnknownObject { .. }));

    // —— type 2 浮点覆盖与辅对门。——
    let m4 = synth(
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
    let eff = db.effective_field(b"zC07", cc("ucol"), &m4).unwrap();
    assert_eq!(eff.standard, FieldValue::Real(31.0));
    assert_eq!(eff.value, FieldValue::Real(48.5));
    let m5 = synth(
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
    let err = db
        .effective_field(b"zC06", cc("uhpm"), &m5)
        .expect_err("辅对应显式沿留");
    assert!(matches!(err, QueryError::UnprovenAux));

    // —— 标准查询面独立验证（无修改入参路径）。——
    assert_eq!(
        db.standard_field(b"hfoo", cc("uhpm")).expect("标准查询"),
        FieldValue::Int(420)
    );
    let err = db
        .standard_field(b"XXXX", cc("uhpm"))
        .expect_err("标准查询未知对象");
    assert!(matches!(err, QueryError::UnknownObject { .. }));
}
