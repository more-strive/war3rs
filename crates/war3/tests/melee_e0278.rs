//! E-0278 消费刀验收：melee 残 25 名 native 臂。
//!
//! 证据=e0278.md 面①..⑦（a/b/c 三批 raw+四体 asm 手解）+e0253/e0266 契约级。
//! 面：dialog 记录域（Create/SetMessage/AddButton×2/Display——本地玩家门）/
//! 限时文本记录（FromPlayer 前缀/ToPlayer 本地门）/锦标赛双读（ctx_event_key
//! 0x80302/0x80301 门+[-0x20] 载荷）/作弊门 bit0x40·0x80/TimerDialog
//! 双写（timer 绑定门）/CripplePlayer 掩码/GetLocalizedHotkey 显式输入/
//! goldmine 双体（'ngol' 隐藏基座＋'ugol' 返回体）/IssueTargetOrder 记录/TypedUnitCount 递归计数真臂
//! （E-0278m）；旧结构化拒 6 名已全部随消费翻真/入桥退役：
//! UnitAddItemById、CachePlayerHeroData 由 E-0309／E-0308 消费入桥，
//! StartMeleeAI 由 E-0330 R79 入桥，RecycleGuardPosition 由 E-0278 §Q6
//! JGAP-Q5-W R145 真臂落码，SetBlightLoc 由 E-0278 §Q5 JGAP-Q6-W R152 真臂
//! 落码，GetTournamentScore 由 E-0278 面③未决②定谳 JGAP-Q7-W 真臂落码
//! （消费验收=battle_tournament_score_e0278）——`structured_rejections_carry_
//! evidence` 测试随最后一名锚退役而摘除（2026-12-07）。

use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::TickExecCore;

fn i(v: i32) -> Slot {
    Slot {
        kind: 'I' as u8,
        value: v,
    }
}

fn r(v: f32) -> Slot {
    Slot {
        kind: 'R' as u8,
        value: v.to_bits() as i32,
    }
}

fn ret(v: Slot) -> i32 {
    v.value
}

/// 面① Dialog 族：工厂句柄/消息记录/按钮（quit+计分旗）/本地玩家门。
#[test]
fn dialog_family_records() {
    let mut core = TickExecCore::new();
    let d = ret(core.try_call("DialogCreate", &[]).unwrap());
    assert!(d != 0, "DialogCreate 返非空句柄（工厂+句柄注册形）");
    core.try_call("DialogSetMessage", &[i(d), i(77)]).unwrap();
    // AddButton：热键=param_3（0x6f1df9a0 FUN_6f209cc0 核第 2 参）。
    let b1 = ret(core
        .try_call("DialogAddButton", &[i(d), i(0), i(0x41)])
        .unwrap());
    assert!(b1 != 0);
    // AddQuitButton：热键=param_4+计分旗=param_2（quit 形第三参=1）。
    let b2 = ret(core
        .try_call("DialogAddQuitButton", &[i(d), i(1), i(0), i(0x51)])
        .unwrap());
    assert!(b2 != 0);
    let rec = core.dialogs().get(&d).unwrap();
    assert_eq!(rec.message_id, Some(77));
    assert_eq!(
        rec.buttons,
        vec![
            war3::script_runtime::tick_exec::DialogButtonRecord {
                hotkey: 0x41,
                quit: false,
                score_flag: None,
            },
            war3::script_runtime::tick_exec::DialogButtonRecord {
                hotkey: 0x51,
                quit: true,
                score_flag: Some(true),
            },
        ]
    );
    assert_eq!(core.dialog_buttons().get(&b1), Some(&(d, 0usize)));
    assert_eq!(core.dialog_buttons().get(&b2), Some(&(d, 1usize)));
    // 本地玩家门：缺省 local_slot=0 → 本地句柄=PLAYER_HANDLE_BASE+0。
    // 非本地玩家句柄（槽 3）→静默不写。
    let non_local = 0x3000_0000_i32.wrapping_add(3);
    core.try_call("DialogDisplay", &[i(non_local), i(d), i(1)])
        .unwrap();
    assert_eq!(core.dialogs().get(&d).unwrap().displayed, None);
    // 本地玩家→显示旗记录（UI 链沿留=记录承载）。
    let local = 0x3000_0000_i32;
    core.try_call("DialogDisplay", &[i(local), i(d), i(1)])
        .unwrap();
    assert_eq!(core.dialogs().get(&d).unwrap().displayed, Some(true));
    // 解析 miss 静默（FUN_6f1d08d0 门）。
    core.try_call("DialogSetMessage", &[i(0x7fff_0000), i(1)])
        .unwrap();
    assert_eq!(core.dialogs().get(&d).unwrap().message_id, Some(77));
}

/// 面② 限时文本：FromPlayer 前缀记录/ToPlayer 本地门（非本地零记录）。
#[test]
fn timed_text_records() {
    let mut core = TickExecCore::new();
    let p0 = 0x3000_0000_i32;
    let p3 = 0x3000_0000_i32.wrapping_add(3);
    core.try_call(
        "DisplayTimedTextFromPlayer",
        &[i(p3), r(0.1), r(0.2), r(5.0), i(42)],
    )
    .unwrap();
    core.try_call(
        "DisplayTimedTextToPlayer",
        &[i(p3), r(0.1), r(0.2), r(5.0), i(42)],
    )
    .unwrap();
    assert_eq!(core.timed_texts().len(), 1, "ToPlayer 非本地门=静默");
    core.try_call(
        "DisplayTimedTextToPlayer",
        &[i(p0), r(0.3), r(0.4), r(6.0), i(43)],
    )
    .unwrap();
    let texts = core.timed_texts();
    assert_eq!(texts.len(), 2);
    assert_eq!(texts[0].prefix_player_name, true);
    assert_eq!(texts[0].text_id, 42);
    assert_eq!((texts[0].x, texts[0].y, texts[0].duration), (0.1, 0.2, 5.0));
    assert_eq!(texts[1].prefix_player_name, false, "ToPlayer 无前缀");
    assert_eq!(texts[1].text_id, 43);
}

/// 面③ 锦标赛双读：键门 0x80302/0x80301+[-0x20] 载荷；不匹配=0（asm
/// 手解：`add eax,0x80200; cmp` 门形→xor eax→0）。
#[test]
fn tournament_readers_key_gates() {
    let mut core = TickExecCore::new();
    // 无事件上下文=两读恒 0。
    assert_eq!(
        ret(core.try_call("GetTournamentFinishNowRule", &[]).unwrap()),
        0
    );
    assert_eq!(
        ret(core
            .try_call("GetTournamentFinishSoonTimeRemaining", &[])
            .unwrap()),
        0
    );
    // 注入键 0x80302（finish now）+载荷：NowRule 返载荷；Soon 仍 0。
    core.set_event_ctx(0x80302, 0);
    core.set_event_ctx_field20(3);
    assert_eq!(
        ret(core.try_call("GetTournamentFinishNowRule", &[]).unwrap()),
        3
    );
    assert_eq!(
        ret(core
            .try_call("GetTournamentFinishSoonTimeRemaining", &[])
            .unwrap()),
        0
    );
    // 键 0x80301（finish soon）：real 位型返载荷。
    core.set_event_ctx(0x80301, 0);
    core.set_event_ctx_field20(7.5f32.to_bits() as i32);
    let v = core
        .try_call("GetTournamentFinishSoonTimeRemaining", &[])
        .unwrap();
    assert_eq!(f32::from_bits(v.value as u32), 7.5);
    assert_eq!(
        ret(core.try_call("GetTournamentFinishNowRule", &[]).unwrap()),
        0
    );
}

/// 面④ 作弊门：flags 字节 bit0x40=NoDefeat/bit0x80=NoVictory（手解
/// `f6 40 04 40`/`f6 40 04 80`）；缺省 0=双关。
#[test]
fn cheat_flag_bits() {
    let mut core = TickExecCore::new();
    assert_eq!(ret(core.try_call("IsNoDefeatCheat", &[]).unwrap()), 0);
    assert_eq!(ret(core.try_call("IsNoVictoryCheat", &[]).unwrap()), 0);
    core.set_cheat_flags(0x40);
    assert_eq!(ret(core.try_call("IsNoDefeatCheat", &[]).unwrap()), 1);
    assert_eq!(ret(core.try_call("IsNoVictoryCheat", &[]).unwrap()), 0);
    core.set_cheat_flags(0xC0);
    assert_eq!(ret(core.try_call("IsNoVictoryCheat", &[]).unwrap()), 1);
    assert_eq!(ret(core.try_call("IsNoDefeatCheat", &[]).unwrap()), 1);
}

/// 面⑤ TimerDialog 双写：timer 绑定门（null timer=CreateTimerDialog(null)
/// 用法面→门不写）；>0 置值/≤0 清零。
#[test]
fn timer_dialog_display_and_remaining() {
    let mut core = TickExecCore::new();
    // CreateTimerDialog(null)：timer=None（E-0253 事实面E 收纳面）。
    let td = ret(core.try_call("CreateTimerDialog", &[i(0)]).unwrap());
    assert!(td != 0);
    core.try_call("TimerDialogDisplay", &[i(td), i(1)]).unwrap();
    assert_eq!(
        core.timer_dialogs().get(&td).unwrap().displayed,
        None,
        "null timer=FUN_6f214810 门不写"
    );
    core.try_call("TimerDialogSetRealTimeRemaining", &[i(td), r(9.0)])
        .unwrap();
    assert_eq!(
        core.timer_dialogs().get(&td).unwrap().real_time_remaining,
        None
    );
    // 绑定 timer：CreateTimer→CreateTimerDialog(timer)→双写生效。
    let t = ret(core.try_call("CreateTimer", &[]).unwrap());
    let tdb = ret(core.try_call("CreateTimerDialog", &[i(t)]).unwrap());
    assert!(tdb != 0);
    core.try_call("TimerDialogDisplay", &[i(tdb), i(1)])
        .unwrap();
    assert_eq!(
        core.timer_dialogs().get(&tdb).unwrap().displayed,
        Some(true)
    );
    core.try_call("TimerDialogSetRealTimeRemaining", &[i(tdb), r(9.0)])
        .unwrap();
    assert_eq!(
        core.timer_dialogs().get(&tdb).unwrap().real_time_remaining,
        Some(9.0)
    );
    // ≤0.0=双清零支（FUN_6f3b2d90 负支）。
    core.try_call("TimerDialogSetRealTimeRemaining", &[i(tdb), r(-1.0)])
        .unwrap();
    assert_eq!(
        core.timer_dialogs().get(&tdb).unwrap().real_time_remaining,
        None
    );
}

/// 面⑥ 杂读：CripplePlayer 掩码（flag≠0=force 掩码/flag==0=清零）+
/// GetLocalizedHotkey 显式输入（miss→0；串 id 0→0）。
#[test]
fn cripple_mask_and_hotkey() {
    let mut core = TickExecCore::new();
    // 建 force+双成员（槽 0/3）→CripplePlayer flag=1 掩码=0b1001。
    let f = ret(core.try_call("CreateForce", &[]).unwrap());
    core.try_call("ForceAddPlayer", &[i(f), i(0x3000_0000_i32)])
        .unwrap();
    core.try_call(
        "ForceAddPlayer",
        &[i(f), i(0x3000_0000_i32.wrapping_add(3))],
    )
    .unwrap();
    let p1 = 0x3000_0000_i32.wrapping_add(1);
    core.try_call("CripplePlayer", &[i(p1), i(f), i(1)])
        .unwrap();
    assert_eq!(core.player_cripple_masks().get(&1), Some(&0x9u16));
    // flag==0：清零支（[player+0x328]=0）。
    core.try_call("CripplePlayer", &[i(p1), i(f), i(0)])
        .unwrap();
    assert_eq!(core.player_cripple_masks().get(&1), Some(&0u16));
    // 双门 miss（玩家句柄无效）=静默无记录。
    core.try_call("CripplePlayer", &[i(0x7fff_0000), i(f), i(1)])
        .unwrap();
    assert!(!core.player_cripple_masks().contains_key(&(-1)));
    // GetLocalizedHotkey：显式输入 miss→0；id 0（null 串）→0。
    assert_eq!(
        ret(core.try_call("GetLocalizedHotkey", &[i(0)]).unwrap()),
        0
    );
    assert_eq!(
        ret(core.try_call("GetLocalizedHotkey", &[i(1234)]).unwrap()),
        0
    );
}

/// 面⑦ goldmine 双体（'ngol' 隐藏基座＋'ugol' 返回体）+IssueTargetOrder 记录。
///
/// 旧钉「返回行 `unit_id=='ngol'`（`mov edx,'ngol'` 字节钉值）」只对站①（基座）成立——
/// UNIT-CREATE-W（2026-12-09，e0253.md 消费注记四 C-GM-2/5/8）按 E-0278c raw 288B 随证
/// 翻面：返回体＝站② `'ugol'`（`0x6f1dd95d mov edx,'ugol'`），基座 `'ngol'` 槽 0xf 隐藏
/// （逐站验收＝`battle_blight_goldmine_e0253_e0278`）。
#[test]
fn goldmine_factory_and_target_order() {
    let mut core = TickExecCore::new();
    // CreateBlightedGoldmine：返回 'ugol'；'ngol' 基座（站①）槽 0xf 且隐藏。
    let h = ret(core
        .try_call(
            "CreateBlightedGoldmine",
            &[i(0x3000_0000_i32), r(-128.0), r(256.0), r(0.0)],
        )
        .unwrap());
    assert!(h != 0);
    let rec = core.units().get(&h).unwrap();
    assert_eq!(
        rec.unit_id,
        war3::script_runtime::tick_exec::HAUNTED_MINE_ID,
        "mov edx,'ugol' 字节钉值（站② 0x6f1dd95d）"
    );
    assert_eq!(rec.owner, 0);
    assert_eq!((rec.x, rec.y), (-128.0, 256.0));
    let (&base, base_rec) = core
        .units()
        .iter()
        .find(|(_, r)| r.unit_id == war3::script_runtime::tick_exec::BASE_MINE_ID)
        .expect("'ngol' 基座行（站① 0x6f1dd93d）");
    assert_eq!(
        base_rec.owner,
        war3::script_runtime::tick_exec::BASE_MINE_SLOT,
        "mov ecx,0xf（0x6f1dd935）"
    );
    assert_eq!((base_rec.x, base_rec.y), (-128.0, 256.0));
    assert!(war3::world_runtime::unit_attrs::predicates::is_unit_hidden(
        &core.unit_attrs(),
        base
    ));
    assert_eq!(core.units().len(), 2);
    // E-0310: invalid strings and widgets do not submit.
    core.install_order_table();
    core.set_literal_strings(&["attack".to_owned(), "unknown attack order".to_owned()]);
    for (order, widget) in [(1, base), (0, 0)] {
        assert_eq!(ret(core.try_call("IssueTargetOrder", &[i(h), i(order), i(widget)]).unwrap()), 0);
    }
    assert_eq!(ret(core.try_call("IssueTargetOrder", &[i(h), i(0), i(base)]).unwrap()), 1);
    let rec = core.units().get(&h).unwrap();
    assert_eq!(
        rec.target_orders,
        vec![(0xd000f, base, true)]
    );
}

/// 结构化拒锚位测试（均带 E-0278 锚——域后置/写方未证，禁猜回退）已于
/// 2026-12-07 随最后一名锚退役摘除。旧锚按后续证据消费解锁的完整史：
/// - `UnitAddItemById`：E-0253 §3 native 体＋E-0309 核（`Unit_HasInventory`／
///   `Unit_CanAddItem` 真字节）已入桥——空参按「unit 解析→null→0」返回 null 句柄
///   （2026-12-02 I2-W，E-0309 消费窗移出）；
/// - `CachePlayerHeroData`：E-0308 H6（H2-W `3b7ffcd2`）已入桥——空参返回 nothing
///   （该旧锚自 H2-W 起即为基线红，后窗按证据移出）；
/// - `StartMeleeAI`：E-0330 R79（`5acbe048`）AI 入口 6 名入桥（≡ StartCampaignAI）
///   退役该旧锚；
/// - `RecycleGuardPosition`：E-0278 增补（JGAP-EV）§Q6＋JGAP-Q5-W（R145）真臂
///   落码（FUN_6f892d20 三体站级转录）——消费验收=battle_recycle_guard_e0278；
/// - `SetBlightLoc`：E-0278 增补（JGAP-EV）§Q5＋JGAP-Q6-W（R152）真臂落码
///   （FUN_6f472160 写方核站级转录）——消费验收=battle_blight_core_e0278；
/// - `GetTournamentScore`：E-0278 面③＋增补 e 批未决②定谳（visitor FUN_6f24d610
///   体级）＋JGAP-Q7-W 真臂落码（player 单位走查累加）——空参按「player 门→
///   null→返 0」返回 INTEGER 0；该最后旧锚自本窗起退役，测试随之摘除，
///   消费验收=battle_tournament_score_e0278。

/// R10 科技树计数域：显式注入（分类器键值面未转录——引擎=配置键读
/// +0xb4）→ GetPlayerStructureCount 真读（flag 合成/树缺席=0 门）+
/// add/remove 四计数器转移（FUN_6f211a10/21d400 形）。
#[test]
fn techtree_counter_domain() {
    let mut core = TickExecCore::new();
    let p1 = 0x3000_0000_i32.wrapping_add(1);
    // 树缺席=门不过→0（引擎空树同面）。
    assert_eq!(
        ret(core
            .try_call("GetPlayerStructureCount", &[i(p1), i(1)])
            .unwrap()),
        0
    );
    // 注入：'htow'（bit4 结构族）+'hpea'（无族旗）。
    core.techtree_register(1, 0x6874_6f77_i32, 4);
    core.techtree_register(1, 0x6870_6561_i32, 0);
    // 建成两座厅（complete 转换：54--/58++——但初值 0，转换前需队列态；
    // 引擎序=先队列态（20b240/211a10 param_2≠0）再完成——产品显式注入
    // 从 0 起，complete 转换在零队列基上做 = 计数可为负如实（引擎由
    // 队列面保证非负——产品注入序约束归宿主）。
    core.techtree_add(1, 0x6874_6f77_i32, true);
    core.techtree_add(1, 0x6874_6f77_i32, true);
    let (done, queued) = {
        let tree = core.tech_tree(1).unwrap();
        (tree.done_structures, tree.queued_structures)
    };
    assert_eq!(done, 2);
    assert_eq!(
        core.tech_tree(1).unwrap().regs[&0x6874_6f77_i32].total_28,
        2
    );
    // flag=true→done+queued；false→仅 done。
    let done_only = ret(core
        .try_call("GetPlayerStructureCount", &[i(p1), i(0)])
        .unwrap());
    let both = ret(core
        .try_call("GetPlayerStructureCount", &[i(p1), i(1)])
        .unwrap());
    assert_eq!(done_only, 2);
    assert_eq!(both, 2 + queued, "flag 合成面（54 域）");
    // 非结构单位不入聚合计数（total 域独走）。
    core.techtree_add(1, 0x6870_6561_i32, true);
    assert_eq!(core.tech_tree(1).unwrap().done_structures, 2);
    // 删除（21d400 形）：bit4→58--。
    core.techtree_remove(1, 0x6874_6f77_i32);
    assert_eq!(core.tech_tree(1).unwrap().done_structures, 1);
    // 解析失败=0（引擎面）。
    assert_eq!(
        ret(core
            .try_call("GetPlayerStructureCount", &[i(0x7fff_0000), i(1)])
            .unwrap()),
        0
    );
}

/// E-0292 DestroyTimer 消费：destroy_requested 一次性旗标（引擎=登记
/// CSiRequest<VPrRelation> 延迟关系解除请求——槽23 全族继承非销毁体）；
/// 无立即容器除名（后续 PauseTimer 仍命中=泵未跑行为）；miss→静默；
/// 重复调用幂等静默；返 null slot（引擎 void）。
#[test]
fn destroy_timer_relation_request_flag() {
    let mut core = TickExecCore::new();
    let h = ret(core.try_call("CreateTimer", &[]).unwrap());
    assert!(h != 0, "CreateTimer 工厂句柄");
    // 首 DestroyTimer：登记请求（桶+0x20 幂等门首过）。
    let out = core.try_call("DestroyTimer", &[i(h)]).unwrap();
    assert_eq!(out.kind, 0, "void native 返 null slot");
    let t = core.timers().get(&h).unwrap();
    assert!(t.destroy_requested, "首次调用登记关系解除请求");
    assert!(!t.paused, "无立即副作用：未触碰 paused 域");
    // 重复调用：桶+0x20 已设→解析门静默（幂等，仍成功无错）。
    core.try_call("DestroyTimer", &[i(h)]).unwrap();
    // miss 句柄：解析门静默（不 Err 不 panic）。
    core.try_call("DestroyTimer", &[i(0x9bad)]).unwrap();
    // 无立即容器除名：已请求销毁的 timer 仍可 PauseTimer（引擎=泵未跑，
    // E-0292 未决①）。
    core.try_call("PauseTimer", &[i(h)]).unwrap();
    let t = core.timers().get(&h).unwrap();
    assert!(t.destroy_requested && t.paused, "容器不除名+旗标并存");
}

/// R15（w36）：GetPlayerTypedUnitCount 真臂——E-0278m asm 定谳消费。
/// 名查（字面量表+typed_unit_names 显式供给——objdb 快照 U-D1 沿留）→
/// 旗装配（param_3?0x16:0x10，param_4→|8）→FUN_6f215f40 递归计数
/// （bit4→total/bit1→queued/bit2→other 旗选域；子项同旗；第二族+旗|2）。
#[test]
fn typed_unit_count_recursion() {
    let mut core = TickExecCore::new();
    let p1 = 0x3000_0000_i32.wrapping_add(1);
    const HTOW: i32 = 0x6874_6f77; // 'htow'
    const HKEE: i32 = 0x686b_6565; // 'hkee'
    const HHOU: i32 = 0x6868_6f75; // 'hhou'
                                   // 字面量串表：0="htow"、1="hkee"。
    core.set_literal_strings(&["htow".to_string(), "hkee".to_string()]);
    // 树缺席=门不过→0（引擎空树同面）。
    assert_eq!(
        ret(core
            .try_call("GetPlayerTypedUnitCount", &[i(p1), i(0), i(0), i(0)])
            .unwrap()),
        0
    );
    // 名未登记（objdb miss 面）→0。
    core.techtree_register(1, HTOW, 4);
    assert_eq!(
        ret(core
            .try_call("GetPlayerTypedUnitCount", &[i(p1), i(0), i(0), i(0)])
            .unwrap()),
        0
    );
    core.typed_unit_name_register("htow", HTOW);
    core.typed_unit_name_register("hkee", HKEE);
    // 计数注入：htow 完成×2（total=2/queued=-2 零基如实）、hkee 异态×1
    //（total=1/other=-1）。
    core.techtree_add(1, HTOW, true);
    core.techtree_add(1, HTOW, true);
    core.techtree_add(1, HKEE, false);
    // 基旗 0x10（param_3=0）：仅 total。
    assert_eq!(
        ret(core
            .try_call("GetPlayerTypedUnitCount", &[i(p1), i(0), i(0), i(0)])
            .unwrap()),
        2,
        "0x10=total_28 单域"
    );
    // 0x16（param_3=1）：total+queued+other。
    assert_eq!(
        ret(core
            .try_call("GetPlayerTypedUnitCount", &[i(p1), i(0), i(1), i(0)])
            .unwrap()),
        2 + (-2) + 0,
        "0x16=total+queued_20+other_24"
    );
    assert_eq!(
        ret(core
            .try_call("GetPlayerTypedUnitCount", &[i(p1), i(1), i(1), i(0)])
            .unwrap()),
        1 + 0 + (-1),
        "hkee 0x16 面"
    );
    // 子树递归：htow→[hkee]（config+0x16c/+0x170 域供给）。
    core.typed_children_register(HTOW, &[HKEE]);
    assert_eq!(
        ret(core
            .try_call("GetPlayerTypedUnitCount", &[i(p1), i(0), i(0), i(0)])
            .unwrap()),
        2 + 1,
        "子项同旗递归（EAX=子树和）"
    );
    // 第二族（param_4→|8）：旗|2 递归——hhou total=3/queued=-3。
    core.techtree_register(1, HHOU, 0);
    core.techtree_add(1, HHOU, true);
    core.techtree_add(1, HHOU, true);
    core.techtree_add(1, HHOU, true);
    core.typed_second_family_register(HTOW, &[HHOU]);
    assert_eq!(
        ret(core
            .try_call("GetPlayerTypedUnitCount", &[i(p1), i(0), i(0), i(1)])
            .unwrap()),
        2 + 1 + (3 + (-3)),
        "bit8=第二族+旗|2（子项加 queued 域）"
    );
    // 玩家解析失败=0（引擎面）。
    assert_eq!(
        ret(core
            .try_call(
                "GetPlayerTypedUnitCount",
                &[i(0x7fff_0000), i(0), i(0), i(0)]
            )
            .unwrap()),
        0
    );
}
