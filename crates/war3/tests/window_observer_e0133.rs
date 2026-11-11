//! E-0133 证据检查：观察者子系统布局级产品化 × E-0115 摘要指令级互证。
//!
//! 期望值取自已登记证据（转录错位即红）：
//! - `evidence/summaries/e0115-observer-layout.txt`（E-0115：插入体/派发体/
//!   池/重排/单例 getter/类别键族 620 行指令级）
//! - `docs/evidence/e0117.md` 事实①（聚合注册形态+兄弟键族）
//! - `docs/evidence/e0101.md`（槽2 三参与插入体写序对合）

use std::collections::VecDeque;

use war3::window::observer::{
    aggregate_register, category_key_family, lazy_get, register_or_replace, regrow_gate, walk,
    Call, FamilyAction, Handlers, Node, NodePool, ObserverHost, ObserverTable, RegisterOutcome,
    TableInit, WalkOutcome,
};
use war3::window::pump::{targets as pt, GlueEvent};

/// 契约用真表初值（FUN_6f055d30 体未转录→初值显式给定，非猜默认：
/// E-0133 边界沿承）。
fn init() -> TableInit {
    TableInit {
        flag: 0,
        mask: 4,
        count: 0,
    }
}

fn table() -> ObserverTable {
    ObserverTable::new(init())
}

fn dq(v: Vec<WalkOutcome>) -> VecDeque<WalkOutcome> {
    v.into()
}

// ---------------------------------------------------------------------------
// ① 布局/VA 锚（摘要逐址；漂移即红）
// ---------------------------------------------------------------------------

#[test]
fn layout_anchors() {
    use war3::window::observer::targets as t;
    // 注册链 VA（E-0115 摘要 §插入体/§单例 getter/§0 槽2 定位）。
    assert_eq!(t::SLOT2_WRAPPER, 0x6F05_6AF0);
    assert_eq!(t::SLOT2_INSERT_BODY, 0x6F05_6B10);
    assert_eq!(t::TABLE_GETTER, 0x6F05_65E0);
    assert_eq!(t::TABLE_CTOR, 0x6F05_5D30);
    assert_eq!(t::INSERT_TAIL_MAINT, 0x6F05_66B0);
    assert_eq!(t::WALK_PRE_HELPER, 0x6F05_66C0);
    assert_eq!(t::SENTINEL_SPLICE, 0x6F05_6D60);
    assert_eq!(t::WALK_POST_HELPER, 0x6F05_62D0);
    assert_eq!(t::REHASH_WALK, 0x6F05_67E0);
    // 全局池与调试名（事实⑤/摘要 0x6f056bdf/0x6f056bd8/0x6f05661c）。
    assert_eq!(t::NODE_POOL, 0x6FBB_8784);
    assert_eq!(t::TABLE_POOL, 0x6FBB_8770);
    assert_eq!(t::REGROW_POOL_FREE, 0x6FBB_8798);
    assert_eq!(t::REGROW_POOL_ALLOC, 0x6FBB_87AC);
    assert_eq!(t::DEBUG_NAME_NODE, 0x6FB7_B5C0);
    assert_eq!(t::DEBUG_NAME_TABLE, 0x6FB7_B5A0);
    assert_eq!(t::DEBUG_NAME_BUCKETS, 0x6FB7_B5E0);
    // CControl 主 vt 槽2 锚（活档直读：+8 → FUN_6f056af0）。
    assert_eq!(t::CCONTROL_VTABLE, 0x6F95_CBF4);
    // 与 E-0104 既有锚合流（同一函数族不重复定义）。
    assert_eq!(pt::OBSERVER_WALK, 0x6F05_6340);
    assert_eq!(pt::OBSERVER_REGROW, 0x6F05_5FD0);
    assert_eq!(pt::NODE_FREE, 0x6F04_D1F0);
    // 布局偏移（事实①②⑤）。
    assert_eq!(
        (
            t::TABLE_FLAG,
            t::TABLE_MASK,
            t::TABLE_COUNT,
            t::TABLE_BUCKETS
        ),
        (0x0, 0x1, 0x2, 0x4)
    );
    assert_eq!(
        (t::NODE_NEXT, t::NODE_KEY, t::NODE_HANDLER, t::NODE_VALUE),
        (0x0, 0x4, 0x8, 0xC)
    );
    assert_eq!((t::WRAPPER_REAL_TABLE, t::HANDLER_REFCOUNT), (0x8, 0x4));
    assert_eq!(
        (
            t::POOL_OBJ_SIZE,
            t::POOL_BLOCK_COUNT,
            t::POOL_ACTIVE,
            t::POOL_BLOCK_TAIL,
            t::POOL_FREE_HEAD
        ),
        (0x0, 0x4, 0x8, 0xC, 0x10)
    );
    // 类别键族（E-0115 事实④ + E-0117 事实①）。
    assert_eq!(t::KEY_CONTROL, 0x4009_0064);
    assert_eq!(
        (t::KEY_SIBLING_65, t::KEY_SIBLING_66, t::KEY_SIBLING_6A),
        (0x4009_0065, 0x4009_0066, 0x4009_006A)
    );
    assert_eq!(
        (
            t::SIBLING_65_WRAPPER,
            t::SIBLING_66_WRAPPER,
            t::SIBLING_6A_WRAPPER
        ),
        (0x6F0B_F100, 0x6F0B_F250, 0x6F0B_F0C0)
    );
    assert_eq!(t::FAMILY_ROUTER, 0x6F0B_F020);
    assert_eq!(t::UNREGISTER_PRIMITIVE, 0x6F05_6E00);
    assert_eq!(t::AGGREGATE_SITES, [0x6F0B_27A1, 0x6F0B_3853, 0x6F0B_393C]);
    // 重排门常量（事实⑥）。
    assert_eq!(
        (t::REGROW_LOAD_PER_BUCKET, t::REGROW_MASK_CEILING),
        (4, 0x40)
    );
}

// ---------------------------------------------------------------------------
// ② 注册四路（插入体 0x6f056b10 逐分支）
// ---------------------------------------------------------------------------

#[test]
fn register_paths() {
    let mut tbl = table();
    let mut pool = NodePool::default();
    let mut hd = Handlers::default();

    // 未命中：插入 + 计数 +1 + handler inc + 池分配。
    let out = register_or_replace(&mut tbl, &mut pool, &mut hd, 0x4009_0064, 7, Some(0xA1));
    assert_eq!(out, RegisterOutcome::Inserted);
    assert_eq!(tbl.count, 1);
    assert_eq!(hd.counts.get(&0xA1), Some(&1));
    assert_eq!(pool.active, 1);
    assert!(tbl.calls.contains(&Call::NodeAlloc));
    assert!(tbl.calls.contains(&Call::HandlerInc(0xA1)));
    assert!(tbl.calls.contains(&Call::InsertTailMaint));
    assert_eq!(tbl.buckets[tbl.bucket_index(0x4009_0064)].len(), 1);
    // 写序：+4=键、+0xC=载荷号、+8=handler（E-0101 三参对合）。
    let n = tbl.buckets[tbl.bucket_index(0x4009_0064)][0];
    assert_eq!((n.key, n.value, n.handler), (0x4009_0064, 7, Some(0xA1)));

    // 同键异 handler：在位替换（节点不移动、计数不增）+ 旧 handler dec。
    let out = register_or_replace(&mut tbl, &mut pool, &mut hd, 0x4009_0064, 9, Some(0xB2));
    assert_eq!(out, RegisterOutcome::Replaced { old_handler: 0xA1 });
    assert_eq!(tbl.count, 1);
    assert_eq!(hd.counts.get(&0xA1), None); // dec 归零
    assert_eq!(hd.deleted, vec![0xA1]); // vt[0] 自删记录
    assert_eq!(hd.counts.get(&0xB2), Some(&1));
    let n = tbl.buckets[tbl.bucket_index(0x4009_0064)][0];
    assert_eq!((n.key, n.value, n.handler), (0x4009_0064, 9, Some(0xB2)));

    // 同键同 handler：去重——载荷号照写（0x6f056c25-28 无条件）、计数不增、
    // inc/dec 对净零（对象计数原 1 → inc 2 → dec 1，无自删）。
    let out = register_or_replace(&mut tbl, &mut pool, &mut hd, 0x4009_0064, 11, Some(0xB2));
    assert_eq!(out, RegisterOutcome::DedupUpdated);
    assert_eq!(tbl.count, 1);
    assert_eq!(hd.counts.get(&0xB2), Some(&1));
    assert_eq!(hd.deleted, vec![0xA1]);
    let n = tbl.buckets[tbl.bucket_index(0x4009_0064)][0];
    assert_eq!(n.value, 11);
    // 去重路无新池分配（active 仍 1）、无收尾维护。
    assert_eq!(pool.active, 1);
    assert_eq!(
        tbl.calls
            .iter()
            .filter(|c| matches!(c, Call::InsertTailMaint))
            .count(),
        1
    );

    // 去重特例（如实承载指令 inc→dec 对）：对象计数原 0 时先 inc 后 dec
    // 归零 → 自删记录（0x6f056c2f/c39 连续执行）。
    let mut hd0 = Handlers::default();
    let out = register_or_replace(&mut tbl, &mut pool, &mut hd0, 0x4009_0064, 12, Some(0xB2));
    assert_eq!(out, RegisterOutcome::DedupUpdated);
    assert!(hd0.deleted.contains(&0xB2));
}

#[test]
fn register_detach_dead_on_flag_zero() {
    // 消亡节点顺手摘链：插入体走查中 handler==0 节点在旗标==0 时
    // 摘链+池回收（0x6f056b5c-ba9）；旗标≠0 保留跳过。
    let mut tbl = table();
    let mut pool = NodePool::default();
    let mut hd = Handlers::default();
    let idx = tbl.bucket_index(0x4009_0064);
    // 手植消亡节点（pool_id=0x9990）后注册：旗标==0 → 走查顺手摘链，
    // 同一次调用未命中路插入新节点（消亡+新节点不并存——摘链先行）。
    tbl.buckets[idx].push(dead_node(0x4009_0060));
    let out = register_or_replace(&mut tbl, &mut pool, &mut hd, 0x4009_0064, 1, Some(0xA1));
    assert_eq!(out, RegisterOutcome::Inserted);
    assert_eq!(tbl.buckets[idx].len(), 1); // 消亡已摘，仅新节点
    assert!(tbl.calls.contains(&Call::DetachDead));
    assert!(tbl.calls.contains(&Call::NodeFree));
    // 池 LIFO 复用（原版同体内「走查回收→未命中分配」弹栈顶）：新节点
    // 复用刚回收的 0x9990，空闲链净空。
    assert!(!pool.free.contains(&0x9990));
    assert_eq!(tbl.buckets[idx][0].pool_id, 0x9990);
    assert_eq!(pool.active, 1); // 消亡回收后仅新节点活跃

    // 旗标≠0：消亡节点保留（走查跳过，未命中路照插）。
    let mut tbl2 = table();
    tbl2.flag = 1;
    let idx2 = tbl2.bucket_index(0x4009_0064);
    tbl2.buckets[idx2].push(dead_node(0x4009_0060));
    let calls_before = tbl2.calls.len();
    register_or_replace(&mut tbl2, &mut pool, &mut hd, 0x4009_0064, 3, Some(0xA1));
    assert!(!tbl2.calls[calls_before..].contains(&Call::DetachDead));
    assert!(tbl2.buckets[idx2].iter().any(|n| n.handler.is_none()));
    assert_eq!(tbl2.buckets[idx2].len(), 2); // 消亡保留 + 新节点
}

fn dead_node(key: u32) -> Node {
    Node {
        key,
        value: 0,
        handler: None,
        pool_id: 0x9990,
    }
}

// ---------------------------------------------------------------------------
// ③ 桶遍历序 = 注册序（哨兵法：走查从锚 next 起、锚=最新注册最后访问）
// ---------------------------------------------------------------------------

#[test]
fn bucket_visit_order_is_registration_order() {
    let mut tbl = table();
    let mut pool = NodePool::default();
    let mut hd = Handlers::default();
    // 同桶（mask=4 → 低 2 位同）四键注册，载荷号=注册序。
    let base = 0x4009_0064;
    for i in 0..4u32 {
        let key = base + i * 4; // 低 2 位全 0 → 同桶
        register_or_replace(&mut tbl, &mut pool, &mut hd, key, 100 + i, Some(0xA0 + i));
    }
    let idx = tbl.bucket_index(base);
    assert_eq!(tbl.buckets[idx].len(), 4);

    // 派发遍历序 = 注册序（回写令每个回调读到自己的载荷号）。
    // 逐键 fire 各自命中（键不匹配跳过）。
    for i in 0..4u32 {
        let key = base + i * 4;
        let mut ev = GlueEvent {
            key,
            ..Default::default()
        };
        let ret = walk(
            &mut tbl,
            &mut pool,
            key,
            &mut ev,
            &mut dq(vec![WalkOutcome::Done(true)]),
        );
        assert!(ret);
        assert_eq!(ev.key, 100 + i); // 回写=节点+0xC（E-0101 载荷号闭环）
    }

    // 同键多 handler 不可能（同键替换）；注册序可观测面：桶内顺序+锚语义。
    // 桶内 Vec 序 = 注册序（锚=最新注册在尾=最后访问）。
    let values: Vec<u32> = tbl.buckets[idx].iter().map(|n| n.value).collect();
    assert_eq!(values, vec![100, 101, 102, 103]);
}

// ---------------------------------------------------------------------------
// ④ 派发语义（FUN_6f056340 逐分支）
// ---------------------------------------------------------------------------

#[test]
fn dispatch_semantics() {
    let mut tbl = table();
    let mut pool = NodePool::default();
    let mut hd = Handlers::default();
    let key = 0x4009_0068;
    register_or_replace(&mut tbl, &mut pool, &mut hd, key, 0x11, Some(0xA1));
    register_or_replace(&mut tbl, &mut pool, &mut hd, key + 1, 0x22, Some(0xA2)); // 同桶异键

    // 回写先于回调：回调记录的事件键=覆写后载荷号。
    let mut ev = GlueEvent {
        key,
        ..Default::default()
    };
    let ret = walk(
        &mut tbl,
        &mut pool,
        key,
        &mut ev,
        &mut dq(vec![WalkOutcome::Done(false)]),
    );
    assert!(!ret);
    assert_eq!(ev.key, 0x11);
    assert_eq!(
        tbl.calls
            .iter()
            .filter(|c| matches!(c, Call::HandlerCallback(h, k) if *h == 0xA1 && *k == 0x11))
            .count(),
        1
    );

    // 布尔或：首回调真 → 结果 1；首假次真 → 仍 1（cmovne，任一非 0）。
    //（同键多回调需同键多节点——消亡+活可并存；此处以 Reenter 脚本走两次
    // 命中面：同键单节点重复 fire。）
    let ret = walk(
        &mut tbl,
        &mut pool,
        key,
        &mut ev,
        &mut dq(vec![WalkOutcome::Done(true)]),
    );
    assert!(ret);
    let ret = walk(
        &mut tbl,
        &mut pool,
        key,
        &mut ev,
        &mut dq(vec![WalkOutcome::Done(false)]),
    );
    assert!(!ret);

    // 键不匹配：以 key fire 时桶内异键节点（key+1 注册的 0xA2）不回调。
    let calls_before = tbl.calls.len();
    let mut ev3 = GlueEvent {
        key,
        ..Default::default()
    };
    walk(&mut tbl, &mut pool, key, &mut ev3, &mut dq(vec![]));
    assert!(!tbl.calls[calls_before..]
        .iter()
        .any(|c| matches!(c, Call::HandlerCallback(0xA2, _))));
}

#[test]
fn dispatch_detach_dead_on_flag_one() {
    // 派发体消亡节点：旗标==1 摘链+池回收；旗标≠1（含 0）保留。
    let mut tbl = table();
    let mut pool = NodePool::default();
    let mut hd = Handlers::default();
    let key = 0x4009_0064;
    let idx = tbl.bucket_index(key);
    // 先注册（旗标==0 无消亡可摘），再手植消亡节点，置旗标=1 后派发。
    register_or_replace(&mut tbl, &mut pool, &mut hd, key, 6, Some(0xA1));
    tbl.buckets[idx].push(Node {
        key,
        value: 5,
        handler: None,
        pool_id: 0x77,
    });

    tbl.flag = 1;
    let mut ev = GlueEvent {
        key,
        ..Default::default()
    };
    walk(
        &mut tbl,
        &mut pool,
        key,
        &mut ev,
        &mut dq(vec![WalkOutcome::Done(false)]),
    );
    assert!(tbl.calls.contains(&Call::DetachDead));
    assert!(pool.free.contains(&0x77));
    assert!(tbl.buckets[idx].iter().all(|n| n.handler.is_some()));

    // 旗标==0：派发体不摘（保留收尾重排语义）。
    let mut tbl2 = table();
    let idx2 = tbl2.bucket_index(key);
    register_or_replace(&mut tbl2, &mut pool, &mut hd, key, 7, Some(0xA2));
    tbl2.buckets[idx2].push(Node {
        key,
        value: 5,
        handler: None,
        pool_id: 0x78,
    });
    let mut ev2 = GlueEvent {
        key,
        ..Default::default()
    };
    walk(&mut tbl2, &mut pool, key, &mut ev2, &mut dq(vec![]));
    assert!(!tbl2.calls.contains(&Call::DetachDead));
    assert_eq!(tbl2.buckets[idx2].len(), 2);
}

// ---------------------------------------------------------------------------
// ⑤ 重排门边界（FUN_6f055fd0 两处跳出的合取）
// ---------------------------------------------------------------------------

#[test]
fn regrow_gate_boundaries() {
    // 触发 = 计数 ≥ 掩码×4 ∧ 掩码 < 0x40。
    assert!(!regrow_gate(15, 4), "count=mask*4-1 不触发");
    assert!(regrow_gate(16, 4), "count=mask*4 触发");
    assert!(regrow_gate(0xFFFF, 0x3F), "掩码 0x3f 负载满触发");
    assert!(!regrow_gate(0xFFFF, 0x40), "掩码达 0x40 上限不触发");
    assert!(!regrow_gate(0xFFFF, 0x80), "掩码超上限不触发");
    assert!(!regrow_gate(3, 1), "掩码 1×4=4 > 3 不触发");
    assert!(regrow_gate(4, 1));
}

#[test]
fn walk_tail_gate_and_regrow() {
    // E-0141 后语义：重排可在两路触发——插入收尾（FUN_6f0566b0 尾 jcc
    // FUN_6f055fd0）与派发收尾（旗标==0 ∧ 快照<当前）。重排真重分布
    // （rehash 摘链重桶保序，E-0141 定案）。
    let mut tbl = ObserverTable::new(TableInit {
        flag: 0,
        mask: 1,
        count: 0,
    });
    let mut pool = NodePool::default();
    let mut hd = Handlers::default();
    let key = 0x4009_0064;
    register_or_replace(&mut tbl, &mut pool, &mut hd, key, 1, Some(0xA1)); // count=1
    register_or_replace(&mut tbl, &mut pool, &mut hd, key + 4, 2, Some(0xA2)); // count=2
    register_or_replace(&mut tbl, &mut pool, &mut hd, key + 8, 3, Some(0xA3)); // count=3
    assert_eq!(tbl.mask, 1, "count=3 < 1×4：三次注册路径均未触发");

    // 派发收尾门（快照 3 + Reenter×1 = 4 ≥ 1×4）→ 内层门过 → 真重分布。
    let mut ev = GlueEvent {
        key,
        ..Default::default()
    };
    walk(
        &mut tbl,
        &mut pool,
        key,
        &mut ev,
        &mut dq(vec![WalkOutcome::Reenter(false)]),
    );
    assert!(tbl.calls.contains(&Call::WalkTailGate));
    assert!(tbl.calls.iter().any(|c| matches!(c, Call::Regrow(1, 2))));
    assert_eq!(tbl.mask, 2);
    // rehash（E-0141）：三节点按键&(新掩码−1) 重分布（保序）；无挂起。
    assert!(tbl.parked.is_empty());
    let total: usize = tbl.buckets.iter().map(|b| b.len()).sum();
    assert_eq!(total, 3);
    // key+8（低 2 位=0）与 key/key+4（低 2 位=0）同桶——mask=1→2 后
    // key+4 的低 2 位 = 0x64&3=0 / 0x68&3=0 …… 0x64、0x68、0x6c 低两位
    // 分别 0、0、0——三键仍同桶（键差 4 的倍数）。
    let idx = (key & 1) as usize;
    assert_eq!(tbl.buckets[idx].len(), 3, "三键同桶且注册序保持");
    let values: Vec<u32> = tbl.buckets[idx].iter().map(|n| n.value).collect();
    assert_eq!(values, vec![1, 2, 3], "rehash 重插保序（E-0141）");

    // 插入路径触发（FUN_6f0566b0 尾 jcc）：mask=2、count=4 → 第 5 次注册
    // 后 count=5 ≥ 2×4=8? 否。推到 8：再注册 4 个（count=8）→ 注册路径
    // count 达 8 时触发 Regrow(2,4)。
    for i in 0..4u32 {
        register_or_replace(
            &mut tbl,
            &mut pool,
            &mut hd,
            key + 0x40 + i * 4,
            10 + i,
            Some(0xB0 + i),
        );
    }
    // count 演进：4→5→6→7→8；mask=2 门=8 → 第 4 次注册（count=8）触发。
    assert!(
        tbl.calls.iter().any(|c| matches!(c, Call::Regrow(2, 4))),
        "插入路径重排（FUN_6f0566b0 jcc）触发 mask 2→4"
    );
    assert_eq!(tbl.mask, 4);

    // 旗标==1：派发收尾门不走。
    let mut tbl2 = ObserverTable::new(TableInit {
        flag: 1,
        mask: 1,
        count: 0,
    });
    tbl2.buckets[0].push(Node {
        key,
        value: 1,
        handler: Some(0xA1),
        pool_id: 1,
    });
    tbl2.count = 1;
    let mut ev2 = GlueEvent {
        key,
        ..Default::default()
    };
    walk(
        &mut tbl2,
        &mut pool,
        key,
        &mut ev2,
        &mut dq(vec![WalkOutcome::Reenter(true)]),
    );
    assert!(!tbl2.calls.contains(&Call::WalkTailGate));
}

#[test]
fn pool_lifecycle() {
    let mut pool = NodePool::default();
    let a = pool.alloc();
    let b = pool.alloc();
    assert_eq!((a, b), (0, 1));
    assert_eq!(pool.active, 2);
    pool.free(a);
    pool.free(b);
    assert_eq!(pool.active, 0);
    // LIFO：释放 b 后 a，分配先得 b（空闲链头弹出）。
    let c = pool.alloc();
    let d = pool.alloc();
    assert_eq!((c, d), (b, a));
    assert_eq!(pool.active, 2);
    // 分配清零语义（+0/+8 显式清）由插入体构造承载（见 register_paths
    // 新节点 handler 初 None、next 域由桶位置承载）。
}

// ---------------------------------------------------------------------------
// ⑦ 懒建单例（FUN_6f0565e0(this, arg)）
// ---------------------------------------------------------------------------

#[test]
fn lazy_table_getter() {
    let mut host = ObserverHost::default();
    // arg=0 且空：返 None 不建（0x6f05660d `cmp [ebp+8],0; je`）。
    assert!(lazy_get(&mut host, false, init()).is_none());
    assert!(host.table.is_none());
    // arg≠0 且空：建+挂宿主+8。
    let count_before = 1; // 拿可变引用后操作同一对象
    {
        let t = lazy_get(&mut host, true, init()).unwrap();
        assert_eq!((t.flag, t.mask), (0, 4));
        t.count = count_before;
    }
    assert!(host.table.is_some());
    // 已建：直取同一件（单例——不重建；arg=0 亦直取 0x6f056658 路）。
    let t = lazy_get(&mut host, false, init()).unwrap();
    assert_eq!(t.count, count_before);
    let t2 = lazy_get(&mut host, true, init()).unwrap();
    assert_eq!(t2.count, count_before);
    assert_eq!(t2.mask, 4); // 未重建（重建会丢 count 改动）
}

// ---------------------------------------------------------------------------
// ⑧ 类别键族分流 + 聚合注册（E-0115 事实④ + E-0117 事实①）
// ---------------------------------------------------------------------------

#[test]
fn category_family_dispatch() {
    // 全非零 → 槽2 展开三参逐位（vt[2](0x40090064, arg1, arg2)）。
    assert_eq!(
        category_key_family(0x42, Some(0x77), true),
        FamilyAction::Register {
            key: 0x4009_0064,
            value: 0x42,
            handler: 0x77
        }
    );
    // 任一为零 → 注销原语调用形状（FUN_6f056e00(0x40090064, arg2)）。
    assert_eq!(
        category_key_family(0x42, None, true),
        FamilyAction::Unregister {
            key: 0x4009_0064,
            value: 0
        }
    );
    assert_eq!(
        category_key_family(0x42, Some(0x77), false),
        FamilyAction::Unregister {
            key: 0x4009_0064,
            value: 0x77
        }
    );
    assert_eq!(
        category_key_family(0x42, None, false),
        FamilyAction::Unregister {
            key: 0x4009_0064,
            value: 0
        }
    );
}

#[test]
fn aggregate_register_shape() {
    // E-0117 事实①：FUN_6f0bf020(宿主,0x40090064,宿主,1) 展开
    // slot2(桶键=0x40090064, 载荷号=0x40090064, handler=宿主)——载荷号=键。
    assert_eq!(
        aggregate_register(0x1234),
        FamilyAction::Register {
            key: 0x4009_0064,
            value: 0x4009_0064,
            handler: 0x1234
        }
    );
    // 聚合观察者挂桶后 fire：event+8 覆写为 0x40090064（非事件号）。
    let mut tbl = table();
    let mut pool = NodePool::default();
    let mut hd = Handlers::default();
    if let FamilyAction::Register {
        key,
        value,
        handler,
    } = aggregate_register(0x1234)
    {
        register_or_replace(&mut tbl, &mut pool, &mut hd, key, value, Some(handler));
    }
    let mut ev = GlueEvent {
        key: 0x4009_0064,
        ..Default::default()
    };
    walk(
        &mut tbl,
        &mut pool,
        0x4009_0064,
        &mut ev,
        &mut dq(vec![WalkOutcome::Done(true)]),
    );
    assert_eq!(ev.key, 0x4009_0064);
}
