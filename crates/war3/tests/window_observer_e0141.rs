//! E-0141 证据检查：观察者未决四体定案 × e0141-observer-undec.txt 互证。
//!
//! 期望值取自已登记证据（转录错位即红）：
//! - `evidence/summaries/e0141-observer-undec.txt`（五体：插入收尾
//!   FUN_6f0566b0/rehash FUN_6f0567e0/注销 FUN_6f056e00+0x6f056e20/
//!   构造器 FUN_6f055d30/计数减 FUN_6f0562c0）
//! - `docs/evidence/e0141.md`（契约+验收输入/预期）

use std::collections::VecDeque;

use war3::window::observer::{
    register_or_replace, targets, unregister, walk, Call, Handlers, Node, NodePool, ObserverTable,
    RegisterOutcome, TableInit, WalkOutcome,
};
use war3::window::pump::GlueEvent;

fn dq(v: Vec<WalkOutcome>) -> VecDeque<WalkOutcome> {
    v.into()
}

// ---------------------------------------------------------------------------
// ① 锚断言（e0141 摘要逐址）
// ---------------------------------------------------------------------------

#[test]
fn e0141_anchors() {
    assert_eq!(targets::INSERT_TAIL_MAINT, 0x6F05_66B0);
    assert_eq!(targets::REHASH_WALK, 0x6F05_67E0);
    assert_eq!(targets::UNREGISTER_PRIMITIVE, 0x6F05_6E00);
    assert_eq!(targets::UNREGISTER_BODY, 0x6F05_6E20);
    assert_eq!(targets::COUNT_DEC_HELPER, 0x6F05_62C0);
    assert_eq!(targets::TABLE_CTOR, 0x6F05_5D30);
    assert_eq!(targets::TABLE_INIT_PACKED, 0x400);
    // 池锚（rehash 消亡回收/构造器桶表分配同族）。
    assert_eq!(targets::NODE_POOL, 0x6FBB_8784);
    assert_eq!(targets::REGROW_POOL_FREE, 0x6FBB_8798);
    assert_eq!(targets::DEBUG_NAME_BUCKETS, 0x6FB7_B5E0);
}

// ---------------------------------------------------------------------------
// ② 真表初值（FUN_6f055d30：mov [esi],0x400）
// ---------------------------------------------------------------------------

#[test]
fn constructor_initial_value() {
    // 0x400 逐字段解包：旗标 0 / 掩码 4 / 计数 0。
    assert_eq!(
        (
            TableInit::DEFAULT.flag,
            TableInit::DEFAULT.mask,
            TableInit::DEFAULT.count
        ),
        (0, 4, 0)
    );
    let t = ObserverTable::new(TableInit::DEFAULT);
    assert_eq!(
        t.buckets.len(),
        4,
        "掩码 4 = 4 槽桶表（构造器池分配 0x10B）"
    );
    assert!(
        t.buckets.iter().all(|b| b.is_empty()),
        "新桶表 memset=1 清零"
    );
}

// ---------------------------------------------------------------------------
// ③ rehash（FUN_6f0567e0）：重分布保序 + 消亡节点无条件回收
// ---------------------------------------------------------------------------

#[test]
fn rehash_redistribution_and_dead_recycle() {
    let mut tbl = ObserverTable::new(TableInit {
        flag: 0,
        mask: 1,
        count: 0,
    });
    let mut pool = NodePool::default();
    let mut hd = Handlers::default();
    // mask=1 单桶：三活节点（注册序 1,2,3）+ 一消亡手植（注册全部完成后
    // 手植——避免被注册走查的顺手摘链回收）。
    let key = 0x4009_0060; // 低 2 位 0
    register_or_replace(&mut tbl, &mut pool, &mut hd, key, 1, Some(0xA1));
    register_or_replace(&mut tbl, &mut pool, &mut hd, key + 4, 2, Some(0xA2));
    register_or_replace(&mut tbl, &mut pool, &mut hd, key + 0xC, 3, Some(0xA3));
    tbl.buckets[0].push(Node {
        key: key + 8,
        value: 0,
        handler: None,
        pool_id: 0xDD0,
    });
    tbl.count = tbl.count.wrapping_add(1); // 手植计入负载（count=4 ≥ 1×4）
    assert_eq!(
        tbl.buckets[0]
            .iter()
            .filter(|n| n.handler.is_none())
            .count(),
        1
    );

    // 手动触发重排（E-0141 后真重分布；count=4 ≥ 1×4）。
    tbl.regrow(&mut pool);
    assert!(tbl.calls.iter().any(|c| matches!(c, Call::Regrow(1, 2))));
    assert_eq!(tbl.mask, 2);
    // 消亡节点无条件池回收（rehash 无旗标门，0x6f056810-830）。
    assert!(pool.free.contains(&0xDD0));
    assert!(tbl.buckets.iter().flatten().all(|n| n.handler.is_some()));
    // 活节点按键&(新掩码−1) 重分布：四键低 2 位均 0 → 全落桶 0，保注册序。
    let values: Vec<u32> = tbl.buckets[0].iter().map(|n| n.value).collect();
    assert_eq!(values, vec![1, 2, 3]);
    // 跨新桶分布：mask=2 → 桶索引=键&1；奇偶翻转的键进桶 1。
    register_or_replace(&mut tbl, &mut pool, &mut hd, key + 1, 9, Some(0xA4));
    assert_eq!(tbl.buckets[1].len(), 1);
    assert_eq!(tbl.buckets[1][0].value, 9);
}

// ---------------------------------------------------------------------------
// ④ 注销（FUN_6f056e00+0x6f056e20）：双匹配/通配/软硬摘链/计数减
// ---------------------------------------------------------------------------

#[test]
fn unregister_hard_path_and_count_dec() {
    // 旗标==0：硬摘链+池回收+handler dec+计数回绕减一。
    let mut tbl = ObserverTable::new(TableInit::DEFAULT);
    let mut pool = NodePool::default();
    let mut hd = Handlers::default();
    let key = 0x4009_0068;
    register_or_replace(&mut tbl, &mut pool, &mut hd, key, 0x11, Some(0xA1));
    register_or_replace(&mut tbl, &mut pool, &mut hd, key + 4, 0x22, Some(0xA2)); // 同桶异键
    let count0 = tbl.count;
    let victim_id = tbl.buckets[tbl.bucket_index(key)][0].pool_id;

    // 精确匹配（值=handler）：命中硬摘（key 节点离桶；同桶异键保留）。
    assert!(unregister(&mut tbl, &mut pool, &mut hd, key, 0xA1));
    let bucket = &tbl.buckets[tbl.bucket_index(key)];
    assert!(bucket.iter().all(|n| n.key != key));
    assert!(pool.free.contains(&victim_id));
    assert_eq!(hd.counts.get(&0xA1), None);
    assert!(hd.deleted.contains(&0xA1)); // 归零自删记录
    assert_eq!(tbl.count, count0.wrapping_sub(1), "FUN_6f0562c0 回绕减一");
    assert!(tbl.calls.contains(&Call::UnregisterTailMaint));

    // 值不匹配（≠handler 且 ≠0）：不命中、无副作用。
    assert!(!unregister(&mut tbl, &mut pool, &mut hd, key + 4, 0xFF));
    assert_eq!(tbl.count, count0 - 1);

    // 通配（值=0）：匹配任意 handler。
    assert!(unregister(&mut tbl, &mut pool, &mut hd, key + 4, 0));
    assert_eq!(tbl.buckets[tbl.bucket_index(key + 4)].len(), 0);
    assert_eq!(tbl.count, count0 - 2);

    // 键不匹配：不命中。
    assert!(!unregister(&mut tbl, &mut pool, &mut hd, 0x4009_0070, 0));
}

#[test]
fn unregister_soft_path_flag_nonzero() {
    // 旗标≠0：软标记——handler 置空成消亡节点（物理保留）、dec 照走、
    // 计数照减；后续插入走查（旗标仍≠0）不摘、改旗标==0 后摘。
    let mut tbl = ObserverTable::new(TableInit {
        flag: 1,
        mask: 4,
        count: 0,
    });
    let mut pool = NodePool::default();
    let mut hd = Handlers::default();
    let key = 0x4009_0064;
    register_or_replace(&mut tbl, &mut pool, &mut hd, key, 7, Some(0xA1));
    let count0 = tbl.count;

    assert!(unregister(&mut tbl, &mut pool, &mut hd, key, 0));
    let idx = tbl.bucket_index(key);
    assert_eq!(tbl.buckets[idx].len(), 1, "物理节点保留（软标记）");
    assert_eq!(tbl.buckets[idx][0].handler, None, "+8 置空（0x6f056f85）");
    assert!(hd.deleted.contains(&0xA1));
    assert_eq!(tbl.count, count0 - 1);
    assert!(pool.free.is_empty(), "未触池（软标记路）");
    assert!(!tbl.calls.contains(&Call::NodeFree));

    // 旗标仍=1：派发走查保留消亡节点（0x6f0563ea 旗标==1 摘——但派发体
    // 判旗标==1 时摘！注意：派发体与注销/插入体旗标语义相反——此测试
    // 走 walk 旗标==1 摘链）。
    let mut ev = GlueEvent {
        key,
        ..Default::default()
    };
    walk(&mut tbl, &mut pool, key, &mut ev, &mut dq(vec![]));
    assert!(
        tbl.calls.contains(&Call::DetachDead),
        "派发体旗标==1 摘消亡（与注销软标记衔接）"
    );
    assert_eq!(tbl.buckets[idx].len(), 0);
}

#[test]
fn unregister_dead_sweep_on_flag_zero() {
    // 注销走查中消亡节点顺手摘链（旗标==0，同插入体 0x6f056e7a-c9）。
    let mut tbl = ObserverTable::new(TableInit::DEFAULT);
    let mut pool = NodePool::default();
    let mut hd = Handlers::default();
    let key = 0x4009_0064;
    register_or_replace(&mut tbl, &mut pool, &mut hd, key, 7, Some(0xA1));
    let idx = tbl.bucket_index(key);
    tbl.buckets[idx].push(Node {
        key: key + 4,
        value: 0,
        handler: None,
        pool_id: 0xEE,
    });

    // 注销不存在的键：不命中，但走查扫过消亡节点顺手摘除。
    assert!(!unregister(&mut tbl, &mut pool, &mut hd, 0x4009_0074, 0));
    assert!(tbl.calls.contains(&Call::DetachDead));
    assert!(pool.free.contains(&0xEE));
    assert!(tbl.buckets[idx].iter().all(|n| n.handler.is_some()));
    // 不命中：计数不减。
    assert_eq!(tbl.count, 1);
    assert!(!tbl.calls.contains(&Call::UnregisterTailMaint));
}

// ---------------------------------------------------------------------------
// ⑤ 插入收尾（FUN_6f0566b0）：inc 计数 + jcc 重排（e0133 套件已覆盖
// 行为面——此处断言调用记录形态）
// ---------------------------------------------------------------------------

#[test]
fn insert_tail_maint_call_shape() {
    let mut tbl = ObserverTable::new(TableInit::DEFAULT);
    let mut pool = NodePool::default();
    let mut hd = Handlers::default();
    register_or_replace(&mut tbl, &mut pool, &mut hd, 0x4009_0064, 1, Some(0xA1));
    // 未命中路恰一次 InsertTailMaint（FUN_6f0566b0 调用）。
    assert_eq!(
        tbl.calls
            .iter()
            .filter(|c| matches!(c, Call::InsertTailMaint))
            .count(),
        1
    );
    // 去重路无收尾（0x6f056c45-4a 短路）。
    register_or_replace(&mut tbl, &mut pool, &mut hd, 0x4009_0064, 2, Some(0xA1));
    assert_eq!(
        tbl.calls
            .iter()
            .filter(|c| matches!(c, Call::InsertTailMaint))
            .count(),
        1
    );
    assert_eq!(
        tbl.calls
            .iter()
            .filter(|c| matches!(c, Call::Regrow(..)))
            .count(),
        0,
        "count=2 < 4×4：插入路径 jcc 到重排体后门内自判不触发"
    );
    assert_eq!(tbl.count, 1);
    assert_eq!(
        register_or_replace(&mut tbl, &mut pool, &mut hd, 0x4009_0064, 2, Some(0xA1)),
        RegisterOutcome::DedupUpdated
    );
}
