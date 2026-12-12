//! E-0240 承伤数值管线测试（消费刀 2026-11-17；纯消费零新取证）。
//!
//! oracle 来源（**非实现表达式回抄**）：
//! - 软浮点除/护甲公式钉值=仓外 python 独立按 E-0211 增补N §2 登记转录
//!   （FUN_6f053ff0 表法+FUN_6f052af0 位同快路径）预计算；div(1,3)=0x3EAAAAAB
//!   与 `jass_compiler_e0211` 既有钉值跨套件互证；
//! - 死亡跨越 K-1 带下沿 0.4f（位型 0x3ECC_CCCD）+半宽 0.005f=DAT_6fb593e0
//!   （E-0247 增补三勘误；原 0.1f 为增益监听者 0xd01e6 臂）；
//! - 差报满写窗勘正=0x2C/11 dword（tag×3/域指针@+0xc/值@+0x10·+0x14/0×3/−1×2；
//!   「36B/9 dword」旧记法勘误=e0240.md 勘误登记（R217）+勘误登记二+e0247.md
//!   勘误注记一(a)）；下方 dwords() 断言=9 dword 登记面像（E-0240 §⑤，
//!   逐 dword 对拍=evidence/summaries/e0247w-diffimg-parity.txt）；
//! - Ethereal 乱序槽映射=班I 伪码逐行（cfg0→槽1…cfg5→槽0）；
//! - 门序/夹取/封顶形态=班H FUN_6f67dc40 伪码逐步（h-slots 登记档）；
//! - 两级 getter 优先序+缺省 0.0=班J FUN_6f02a4b0 伪码。

use std::collections::BTreeMap;

use war3::entity_store::{death_gate_e0247, DeathGateOutcome};
use war3::script_runtime::trigger_events::{death_gate as te_death_gate, DeathGate as TeDeathGate};
use war3::world_runtime::damage::{
    unit_damage_target, DamageHost, DeferredAreaRequest, ImmediateAreaRequest, ReceiveDamageCall,
    ReceiveDamageOutcome, UnitRef, WidgetDamageData, WidgetRef,
};
use war3::world_runtime::receive_damage::{
    clamp_band_6f10e2c0, defense_armor_multiplier, engine_div_6f052af0, gameplay_constant,
    life_heal, life_set, receive_damage, DamageApplied, DamageBlocked, DamageModifier,
    DamageRefused, GamePlaySource, LifeStat, NumericRefusal, RdStep, ReceiveDamageInputs,
    RuntimeGlobals, UnitDamageState,
};

// ── GamePlay 常量源（字典两级；键=String 免生存期戏法） ──────────────────

#[derive(Default)]
struct DictSource {
    custom_present: bool,
    custom: BTreeMap<(String, u32), f32>,
    default: BTreeMap<(String, u32), f32>,
}

impl DictSource {
    fn with_full_ones() -> Self {
        // 产品面=游戏数据表（DamageBonus 族=1.0 量级）；此处=测试显式供给。
        let mut s = DictSource::default();
        for key in [
            "DamageBonusSpells",
            "DamageBonusNormal",
            "DamageBonusPierce",
            "DamageBonusSiege",
            "DamageBonusMagic",
            "DamageBonusChaos",
            "DamageBonusHero",
        ] {
            for idx in 0..8u32 {
                s.default.insert((key.to_string(), idx), 1.0);
            }
        }
        for idx in 0..7u32 {
            s.default
                .insert(("EtherealDamageBonus".to_string(), idx), 1.0);
        }
        s.default.insert(("DefenseArmor".to_string(), 0), 0.06);
        s
    }
}

impl GamePlaySource for DictSource {
    fn custom_table_present(&self) -> bool {
        self.custom_present
    }
    fn custom_read(&self, key: &str, index: u32) -> Option<f32> {
        self.custom.get(&(key.to_string(), index)).copied()
    }
    fn default_read(&self, key: &str, index: u32) -> Option<f32> {
        self.default.get(&(key.to_string(), index)).copied()
    }
}

// ── 场景助手 ────────────────────────────────────────────────────────────

/// 在世单位域（掩码对非全一=链使能；计数零=豁免/Ethereal 门关）。
fn unit(armor: f32, armor_class: i32, life: f32) -> UnitDamageState {
    UnitDamageState::new(
        0,
        0,
        0,
        armor,
        armor_class,
        0xffff_fffe,
        0xffff_fffe,
        LifeStat::new(life, 0.0, 100.0),
    )
}

fn globals(cap: f32) -> RuntimeGlobals {
    RuntimeGlobals::new(cap)
}

fn packet(source: u32, amount: f32, attack_type: u32, damage_type: u32) -> WidgetDamageData {
    WidgetDamageData::new(
        UnitRef::new(source),
        0,
        0,
        amount,
        1u32 << (damage_type & 31),
        attack_type,
    )
}

fn run(
    state: &mut UnitDamageState,
    globals: &mut RuntimeGlobals,
    gameplay: &dyn GamePlaySource,
    inputs: &ReceiveDamageInputs,
    modifiers: &mut [&mut dyn DamageModifier],
    pkt: &mut WidgetDamageData,
) -> Result<DamageApplied, DamageRefused> {
    receive_damage(state, globals, gameplay, inputs, modifiers, pkt)
}

// ── 软浮点除钉值（独立 python 预计算） ──────────────────────────────────

#[test]
fn engine_div_pins_and_bitwise_equal_fast_path() {
    // div(1,3)=0x3EAAAAAB——jass_compiler_e0211 既有钉值跨套件互证（增补N 表法）。
    assert_eq!(engine_div_6f052af0(1.0, 3.0).to_bits(), 0x3eaa_aaab);
    // 位同（b==c 含 ±0/相等）→恰 1.0f。
    assert_eq!(engine_div_6f052af0(7.5, 7.5).to_bits(), 0x3f80_0000);
    assert_eq!(engine_div_6f052af0(0.0, 0.0).to_bits(), 0x3f80_0000);
    assert_eq!(engine_div_6f052af0(1.0, 1.0).to_bits(), 0x3f80_0000);
}

// ── 护甲正支公式钉值（python 独立预计算；DA=0.06） ─────────────────────

#[test]
fn armor_positive_multiplier_pins() {
    let g = globals(0.0);
    let src = DictSource::with_full_ones();
    for (armor, bits) in [
        (0.0f32, 0x3f80_0000u32), // 1/(1+0)=1 位同→恰 1.0
        (1.0, 0x3f71_826f),
        (2.0, 0x3f64_924a),
        (5.0, 0x3f44_ec52),
        (10.0, 0x3f20_0002),
        (25.0, 0x3ecc_ccce),
        (100.0, 0x3e12_4925),
    ] {
        let m = defense_armor_multiplier(armor, &g, &src).expect("positive branch");
        assert_eq!(m.to_bits(), bits, "armor={armor}");
    }
    // −0.0 ∈ 正支（0.0<=−0.0 比较取等）。
    let m = defense_armor_multiplier(-0.0, &g, &src).expect("negative-zero in positive branch");
    assert_eq!(m.to_bits(), 0x3f80_0000);
    // NaN 护甲=原版 INT_MIN 野表索引 UB→结构化拒绝（不伪造）。
    assert_eq!(
        defense_armor_multiplier(f32::NAN, &g, &src),
        Err(NumericRefusal::NanArmorWildTableIndex)
    );
}

#[test]
fn armor_negative_table_paths() {
    let mut g = globals(0.0);
    let src = DictSource::with_full_ones();
    // 表=显式供给（运行期初始化域——内容任取，查表算术=证据）。
    let mut table = [0.0f32; 21];
    for (i, v) in table.iter_mut().enumerate() {
        *v = 2.0 + i as f32; // 表[i]=2+i 可辨识
    }
    g.negative_armor_table = Some(table);
    // armor=−5 → trunc −5 → idx 5。
    assert_eq!(defense_armor_multiplier(-5.0, &g, &src).unwrap(), 7.0);
    // armor=−19.5 → trunc −19 → idx 19（不夹）。
    assert_eq!(defense_armor_multiplier(-19.5, &g, &src).unwrap(), 21.0);
    // armor=−20.5 → trunc −20 == −0x14 → 例外不夹 → idx 20。
    assert_eq!(defense_armor_multiplier(-20.5, &g, &src).unwrap(), 22.0);
    // armor=−25.7 → trunc −25 → −(−25)=25>19 → 夹 0x14=20。
    assert_eq!(defense_armor_multiplier(-25.7, &g, &src).unwrap(), 22.0);
    // armor=−0.5 → trunc 0 → idx 0。
    assert_eq!(defense_armor_multiplier(-0.5, &g, &src).unwrap(), 2.0);
    // −∞ → trunc i32::MIN → 出带=原版野读域→结构化拒绝。
    assert_eq!(
        defense_armor_multiplier(f32::NEG_INFINITY, &g, &src),
        Err(NumericRefusal::NegativeArmorIndexOutOfRange { index: i32::MIN })
    );
    // 表未供给=结构化拒绝（不拿磁盘零顶替）。
    let mut g2 = globals(0.0);
    assert_eq!(
        defense_armor_multiplier(-5.0, &mut g2, &src),
        Err(NumericRefusal::NegativeArmorTableNotSupplied)
    );
}

// ── GamePlay 两级 getter 优先序（班J 伪码） ─────────────────────────────

#[test]
fn gameplay_constant_two_tier_priority() {
    let mut src = DictSource::with_full_ones();
    src.custom_present = true;
    src.custom.insert(("DefenseArmor".to_string(), 0), 0.5); // 自定义命中
    assert_eq!(gameplay_constant(&src, "DefenseArmor", 0), 0.5);
    src.custom.clear(); // 在场但 miss→默认表
    assert_eq!(gameplay_constant(&src, "DefenseArmor", 0), 0.06);
    src.custom_present = false; // 不在场→默认表
    assert_eq!(gameplay_constant(&src, "DefenseArmor", 0), 0.06);
    let empty = DictSource::default(); // 两表全缺→引擎缺省 0.0（DAT_6fbb81d4）
    assert_eq!(gameplay_constant(&empty, "DefenseArmor", 0), 0.0);
}

// ── 生命写终端（FUN_6f10e2c0 夹取位形） ────────────────────────────────

#[test]
fn life_write_terminal_clamp_shape() {
    // min≤v 保留；v>max 夹 max；v==max 原值保留；v<min 取 min；NaN 取 min 带。
    assert_eq!(clamp_band_6f10e2c0(50.0, 0.0, 100.0), 50.0);
    assert_eq!(clamp_band_6f10e2c0(150.0, 0.0, 100.0), 100.0);
    assert_eq!(clamp_band_6f10e2c0(100.0, 0.0, 100.0), 100.0); // ==max 不重复夹
    assert_eq!(clamp_band_6f10e2c0(-1.0, 0.0, 100.0), 0.0);
    assert_eq!(clamp_band_6f10e2c0(f32::NAN, 0.0, 100.0), 0.0); // min≤NaN 假→min 带
                                                                // Heal：溢出=上带；致死=下带；actual=written−old。
    let mut st = LifeStat::new(80.0, 0.0, 100.0);
    let out = life_heal(&mut st, 500.0);
    assert_eq!((out.written, out.actual), (100.0, 20.0));
    let mut st = LifeStat::new(80.0, 0.0, 100.0);
    let out = life_heal(&mut st, -200.0);
    assert_eq!((out.written, out.actual), (0.0, -80.0));
    // SetLife=max(v,0)（NaN→0）；KillUnit≡SetLife(0.0) 形。
    let mut st = LifeStat::new(80.0, 0.0, 100.0);
    let out = life_set(&mut st, f32::NAN);
    assert_eq!(out.written, 0.0);
    let mut st = LifeStat::new(80.0, 0.0, 100.0);
    let out = life_set(&mut st, 40.0);
    assert_eq!((out.requested, out.written), (40.0, 40.0));
}

// ── 死亡跨越门互证（entity_store 与 trigger_events 两独立落码对拍） ─────

#[test]
fn death_gate_crosscheck_entity_store_vs_trigger_events() {
    // 同证据（E-0247 crossnotify＋增补三 K-1：带下沿 DAT_6fb593e0=0.4f、
    // 半宽 0.005f＋守卫 FUN_6f470310）双落码，跨模块逐值对拍=既有互证纪律。
    for life in [
        f32::NEG_INFINITY,
        -1.0,
        0.0,
        0.05,
        0.1,
        0.1 + f32::EPSILON,
        0.11,
        0.2,
        1.0,
        100.0,
        f32::INFINITY,
    ] {
        for resist in [false, true] {
            let a = death_gate_e0247(10.0, life, false, resist);
            let b = te_death_gate(10.0, life, false, resist);
            let b_mapped = match b {
                TeDeathGate::AboveEarlyWarn => DeathGateOutcome::AboveEarlyWarn,
                TeDeathGate::BlockedByWatcher => DeathGateOutcome::BlockedByWatcher,
                TeDeathGate::Died => DeathGateOutcome::Died,
            };
            assert_eq!(a, b_mapped, "life={life} resist={resist}");
        }
    }
}

// ── 管线门序端到端 ──────────────────────────────────────────────────────

#[test]
fn nonlethal_full_path_with_armor() {
    let mut g = globals(0.0);
    let src = DictSource::with_full_ones();
    let mut st = unit(5.0, 0, 100.0); // 护甲 5→乘数 0x3f44ec52（python 钉值）
    let inputs = ReceiveDamageInputs::none();
    let mut no_mods: [&mut dyn DamageModifier; 0] = [];
    let mut pkt = packet(0x55aa, 100.0, 1, 1); // dt=1→位掩码 0x2=护甲支位
    let out = run(&mut st, &mut g, &src, &inputs, &mut no_mods, &mut pkt).expect("apply");
    let m = f32::from_bits(0x3f44_ec52);
    assert_eq!(out.armor_multiplier, Some(m));
    // final=100×m（终值 min 不截：76.9<夹取值 100）；落血 written=100−final。
    let final_amount = 100.0 * m;
    assert_eq!(out.final_amount.to_bits(), final_amount.to_bits());
    assert_eq!(out.applied.to_bits(), final_amount.to_bits());
    assert_eq!(st.life.value_78.to_bits(), (100.0 - final_amount).to_bits());
    assert_eq!(out.death, DeathGateOutcome::AboveEarlyWarn);
    // out 契约：*out=−实际（Heal actual=−final → out=+final）。
    assert_eq!(out.out_after.to_bits(), final_amount.to_bits());
}

#[test]
fn lethal_boundary_and_repeated_death_defense() {
    let mut g = globals(0.0);
    let src = DictSource::with_full_ones();
    let inputs = ReceiveDamageInputs::none();
    let mut no_mods: [&mut dyn DamageModifier; 0] = [];
    // 100−99.95=0.05 跌破带下沿 0.4f（K-1）→ Died。
    let mut st = unit(0.0, 0, 100.0);
    let mut pkt = packet(0x55aa, 99.95, 1, 1);
    let out = run(&mut st, &mut g, &src, &inputs, &mut no_mods, &mut pkt).expect("apply");
    assert_eq!(out.death, DeathGateOutcome::Died);
    assert_eq!(st.life.value_78.to_bits(), (100.0f32 - 99.95f32).to_bits());
    // 管线不自动置死亡位（位=G 侧跨越面）——模拟 G 置位后：重复承伤=首门拒绝。
    st.flags_0x5c |= 0x100;
    let mut pkt2 = packet(0x55aa, 1.0, 1, 1);
    let err = run(&mut st, &mut g, &src, &inputs, &mut no_mods, &mut pkt2).unwrap_err();
    assert_eq!(err.blocked, DamageBlocked::DeadGate);
    assert!(err.journal.is_empty());
    // 100−99.5=0.5 > 0.4 → AboveEarlyWarn（边界上方）。
    let mut st2 = unit(0.0, 0, 100.0);
    let mut pkt3 = packet(0x55aa, 99.5, 1, 1);
    let out2 = run(&mut st2, &mut g, &src, &inputs, &mut no_mods, &mut pkt3).expect("apply");
    assert_eq!(out2.death, DeathGateOutcome::AboveEarlyWarn);
    assert_eq!(st2.life.value_78.to_bits(), (100.0f32 - 99.5f32).to_bits());
    // 阻死观察者：跌破 0.4 但 ≥1 支 → BlockedByWatcher（生命保持，不死亡）。
    let mut st3 = unit(0.0, 0, 100.0);
    let mut res = ReceiveDamageInputs::none();
    res.resist_watcher = true;
    let mut pkt4 = packet(0x55aa, 99.95, 1, 1);
    let out3 = run(&mut st3, &mut g, &src, &res, &mut no_mods, &mut pkt4).expect("apply");
    assert_eq!(out3.death, DeathGateOutcome::BlockedByWatcher);
    assert_eq!(st3.life.value_78.to_bits(), (100.0f32 - 99.95f32).to_bits());
    // 死亡位未置（后置簿记支照走：death≠Died）。
    assert_eq!(st3.flags_0x5c & 0x100, 0);
}

#[test]
fn immunity_paths_and_dt_magic_classification() {
    let mut g = globals(0.0);
    let src = DictSource::with_full_ones();
    let mut no_mods: [&mut dyn DamageModifier; 0] = [];
    // dt=0x1（非四魔数）+配置门关→bv1：vt+0x11c 命中→拒。
    let mut st = unit(0.0, 0, 100.0);
    st.vt_11c_hit = true;
    let mut pkt = packet(0x55aa, 10.0, 1, 0); // dt=0→位掩码 0x1
    let err = run(
        &mut st,
        &mut g,
        &src,
        &ReceiveDamageInputs::none(),
        &mut no_mods,
        &mut pkt,
    )
    .unwrap_err();
    assert_eq!(
        err.blocked,
        DamageBlocked::DtImmunity {
            class: war3::world_runtime::receive_damage::DtImmunityClass::Class1,
            source: war3::world_runtime::receive_damage::ImmunitySource::Vt11c,
        }
    );
    assert!(err.journal.is_empty()); // 免疫链先于一切意图
                                     // +0x15c>0 同类拒。
    let mut st = unit(0.0, 0, 100.0);
    st.counter_15c = 1;
    let mut pkt = packet(0x55aa, 10.0, 1, 0);
    let err = run(
        &mut st,
        &mut g,
        &src,
        &ReceiveDamageInputs::none(),
        &mut no_mods,
        &mut pkt,
    )
    .unwrap_err();
    assert_eq!(
        err.blocked,
        DamageBlocked::DtImmunity {
            class: war3::world_runtime::receive_damage::DtImmunityClass::Class1,
            source: war3::world_runtime::receive_damage::ImmunitySource::Counter15c,
        }
    );
    // 四魔数位（dt=1→0x2）+配置门关→(false,false)=零豁免检查→照常承伤。
    let mut st = unit(0.0, 0, 100.0);
    st.counter_15c = 5;
    st.counter_158 = 5;
    let mut pkt = packet(0x55aa, 10.0, 1, 1); // 0x2
    run(
        &mut st,
        &mut g,
        &src,
        &ReceiveDamageInputs::none(),
        &mut no_mods,
        &mut pkt,
    )
    .expect("0x2 magic bit skips immunity");
    assert_eq!(st.life.value_78, 90.0);
    // dt=2→0x4 四魔数：同样零豁免检查。
    let mut st = unit(0.0, 0, 100.0);
    st.counter_15c = 5;
    let mut pkt = packet(0x55aa, 10.0, 1, 2); // 0x4
    run(
        &mut st,
        &mut g,
        &src,
        &ReceiveDamageInputs::none(),
        &mut no_mods,
        &mut pkt,
    )
    .expect("0x4 magic bit skips immunity");
    // 配置门开→bVar2（6f6952b0）→+0x158>0 拒。
    let mut st = unit(0.0, 0, 100.0);
    st.counter_158 = 1;
    let mut res = ReceiveDamageInputs::none();
    res.q_02a380_nonzero = true;
    res.q_6f6952b0_nonzero = true;
    let mut pkt = packet(0x55aa, 10.0, 1, 1);
    let err = run(&mut st, &mut g, &src, &res, &mut no_mods, &mut pkt).unwrap_err();
    assert_eq!(
        err.blocked,
        DamageBlocked::DtImmunity {
            class: war3::world_runtime::receive_damage::DtImmunityClass::Class2,
            source: war3::world_runtime::receive_damage::ImmunitySource::Counter158,
        }
    );
}

// ── 修正器两轮边界 ──────────────────────────────────────────────────────

struct Scale(f32, u32);
impl DamageModifier for Scale {
    fn category(&self) -> u32 {
        self.1
    }
    fn apply(&self, packet: &mut WidgetDamageData) {
        packet.amount *= self.0;
    }
}
struct SetFlag(u32, u32);
impl DamageModifier for SetFlag {
    fn category(&self) -> u32 {
        self.1
    }
    fn apply(&self, packet: &mut WidgetDamageData) {
        packet.flags |= self.0;
    }
}
struct Zero(u32);
impl DamageModifier for Zero {
    fn category(&self) -> u32 {
        self.0
    }
    fn apply(&self, packet: &mut WidgetDamageData) {
        packet.amount = 0.0;
    }
}

#[test]
fn modifier_two_round_boundary_and_order() {
    let mut g = globals(0.0);
    let src = DictSource::with_full_ones();
    let inputs = ReceiveDamageInputs::none();
    // 一轮：cat3（×0.5 聚位）/cat1（即时 ×1）/cat5（×2 聚位）。
    // 二轮：位升序 3→5 → ×0.5 后 ×2.0 = 原量。
    let mut st = unit(0.0, 0, 100.0);
    let mut m_a = Scale(0.5, 3);
    let mut m_b = Scale(1.0, 1);
    let mut m_c = Scale(2.0, 5);
    let mut refs: [&mut dyn DamageModifier; 3] = [&mut m_a, &mut m_b, &mut m_c];
    let mut pkt = packet(0x55aa, 40.0, 1, 1);
    let out = run(&mut st, &mut g, &src, &inputs, &mut refs, &mut pkt).expect("apply");
    let seq: Vec<(u8, u32)> = out
        .journal
        .iter()
        .filter_map(|s| match s {
            RdStep::ModifierApplied { round, category } => Some((*round, *category)),
            _ => None,
        })
        .collect();
    assert_eq!(seq, vec![(1, 1), (2, 3), (2, 5)]);
    assert_eq!(out.final_amount, 40.0);
    assert_eq!(st.life.value_78, 60.0);
    // 二轮改零即断：cat2×0.0 → ModifierZeroed{2}（零事件已发）。
    let mut st = unit(0.0, 0, 100.0);
    let mut m_z = Zero(2);
    let mut refs2: [&mut dyn DamageModifier; 1] = [&mut m_z];
    let mut pkt = packet(0x55aa, 40.0, 1, 1);
    let err = run(&mut st, &mut g, &src, &inputs, &mut refs2, &mut pkt).unwrap_err();
    assert_eq!(err.blocked, DamageBlocked::ModifierZeroed { category: 2 });
    assert!(err.journal.contains(&RdStep::ZeroDamageEvent));
    // 掩码对全一=链跳过（一轮/二轮都不走）。
    let mut st = unit(0.0, 0, 100.0);
    st.mask_1dc = 0xffff_ffff;
    st.mask_1e0 = 0xffff_ffff;
    let mut m_z1 = Zero(1);
    let mut refs3: [&mut dyn DamageModifier; 1] = [&mut m_z1];
    let mut pkt = packet(0x55aa, 40.0, 1, 1);
    let out = run(&mut st, &mut g, &src, &inputs, &mut refs3, &mut pkt).expect("chain skipped");
    assert_eq!(out.final_amount, 40.0);
    // 一轮即置格挡位→BlockFlag 拒（一轮后判定）。
    let mut st = unit(0.0, 0, 100.0);
    let mut m_f = SetFlag(0x4, 1);
    let mut refs4: [&mut dyn DamageModifier; 1] = [&mut m_f];
    let mut pkt = packet(0x55aa, 40.0, 1, 1);
    let err = run(&mut st, &mut g, &src, &inputs, &mut refs4, &mut pkt).unwrap_err();
    assert_eq!(err.blocked, DamageBlocked::BlockFlag);
}

#[test]
fn absorb_flag_direct() {
    let mut g = globals(0.0);
    let src = DictSource::with_full_ones();
    let mut st = unit(0.0, 0, 100.0);
    let mut no_mods: [&mut dyn DamageModifier; 0] = [];
    // 吸收位 0x10→零事件+AbsorbFlag。
    let mut pkt = packet(0x55aa, 40.0, 1, 1);
    pkt.flags |= 0x10;
    let err = run(
        &mut st,
        &mut g,
        &src,
        &ReceiveDamageInputs::none(),
        &mut no_mods,
        &mut pkt,
    )
    .unwrap_err();
    assert_eq!(err.blocked, DamageBlocked::AbsorbFlag);
    assert!(err.journal.contains(&RdStep::ZeroDamageEvent));
}

// ── 夹取/上限/负值形 ────────────────────────────────────────────────────

#[test]
fn final_max_form_and_negative_shapes() {
    // 终值形钉（班H 伪码）：final = (post ≤ min(原量, cap)) ? min(原量, cap) : post。
    // cap=3000/amount=10000 → clamped=3000、post=10000 → final=10000（max 形；
    // cap 运行期语义=未决②，显式供给）。
    let src = DictSource::with_full_ones();
    let mut no_mods: [&mut dyn DamageModifier; 0] = [];
    let inputs = ReceiveDamageInputs::none();
    let mut g = globals(3000.0);
    let mut st = unit(0.0, 0, 5000.0);
    st.life.max_band_84 = 6000.0;
    let mut pkt = packet(0x55aa, 10000.0, 1, 1);
    let out = run(&mut st, &mut g, &src, &inputs, &mut no_mods, &mut pkt).expect("apply");
    assert_eq!(out.clamped, 3000.0);
    assert_eq!(out.final_amount, 10000.0);
    assert_eq!(st.life.value_78, 0.0); // 5000−10000 → 下带
    assert_eq!(out.death, DeathGateOutcome::Died);
    // cap=0（显式选值）：正量=乘积直过（伤害不封顶）。
    let mut g = globals(0.0);
    let mut st = unit(0.0, 0, 5000.0);
    st.life.max_band_84 = 6000.0;
    let mut pkt = packet(0x55aa, 10000.0, 1, 1);
    let out = run(&mut st, &mut g, &src, &inputs, &mut no_mods, &mut pkt).expect("apply");
    assert_eq!(out.clamped, 0.0);
    assert_eq!(out.final_amount, 10000.0);
    // 负值∧attacktype≠0→夹 0：final=0、通知 0、落血 delta=−0 → 生命不变、out=−0.0。
    let mut g = globals(0.0);
    let mut st = unit(0.0, 0, 100.0);
    let mut pkt = packet(0x55aa, -50.0, 3, 1); // attacktype 3≠0
    let out = run(&mut st, &mut g, &src, &inputs, &mut no_mods, &mut pkt).expect("apply");
    assert_eq!(out.clamped, 0.0);
    assert_eq!(out.final_amount, 0.0);
    assert_eq!(st.life.value_78, 100.0);
    assert_eq!(out.out_after.to_bits(), 0x8000_0000u32); // −(±0)=−0.0 位型
                                                         // 负值∧attacktype==0→不夹：伤害入口=治疗形（+50 → 上带 100）。
    let mut st = unit(0.0, 0, 50.0);
    let mut pkt = packet(0x55aa, -50.0, 0, 1);
    let out = run(&mut st, &mut g, &src, &inputs, &mut no_mods, &mut pkt).expect("apply");
    assert_eq!(st.life.value_78, 100.0); // 上带夹取
    assert_eq!(out.applied, -50.0); // applied=−actual=−(+50)
                                    // 治疗形×护甲乘数（dt=0x2）：post=−50×0.769=−38.46、clamped=min(−50,0)=−50
                                    // → final=max(−38.46,−50)=−38.46——治疗幅被护甲乘数缩小（max 形自洽位）。
    let mut st = unit(5.0, 0, 50.0);
    let mut pkt = packet(0x55aa, -50.0, 0, 1);
    let out = run(&mut st, &mut g, &src, &inputs, &mut no_mods, &mut pkt).expect("apply");
    let m = f32::from_bits(0x3f44_ec52);
    let expect_final = (-50.0f32 * m).to_bits();
    assert_eq!(out.final_amount.to_bits(), expect_final);
    assert_eq!(
        st.life.value_78.to_bits(),
        (50.0f32 - (-50.0f32 * m)).to_bits() // delta=−final=+50m → 88.46… 上带内
    );
}

#[test]
fn zero_amount_and_flag20_gates() {
    let mut g = globals(0.0);
    let src = DictSource::with_full_ones();
    let mut no_mods: [&mut dyn DamageModifier; 0] = [];
    let inputs = ReceiveDamageInputs::none();
    // amount==0 → 零门。
    let mut st = unit(0.0, 0, 100.0);
    let mut pkt = packet(0x55aa, 0.0, 1, 1);
    let err = run(&mut st, &mut g, &src, &inputs, &mut no_mods, &mut pkt).unwrap_err();
    assert_eq!(
        err.blocked,
        DamageBlocked::ZeroAmount {
            zero_packet: true,
            unit_flag_gate: false
        }
    );
    assert!(err.journal.contains(&RdStep::ZeroDamageEvent));
    // +0x20 bit8 ∧ flags&0x20==0 → 零门（unit_flag_gate）。
    let mut st = unit(0.0, 0, 100.0);
    st.byte_20_bit8 = true;
    let mut pkt = packet(0x55aa, 40.0, 1, 1);
    let err = run(&mut st, &mut g, &src, &inputs, &mut no_mods, &mut pkt).unwrap_err();
    assert_eq!(
        err.blocked,
        DamageBlocked::ZeroAmount {
            zero_packet: false,
            unit_flag_gate: true
        }
    );
    // flags&0x20 置位→门过→正常落血。
    let mut pkt = packet(0x55aa, 40.0, 1, 1);
    pkt.flags |= 0x20;
    run(&mut st, &mut g, &src, &inputs, &mut no_mods, &mut pkt).expect("flag20 pass");
    assert_eq!(st.life.value_78, 60.0);
}

#[test]
fn nan_amount_abnormal_input() {
    // NaN 量：零门（==0 假）不触发；夹取/终值比较全假→final=NaN；
    // 写终端夹取 NaN→min 带（生命=min_band）；死亡门按 written 判定。
    let mut g = globals(0.0);
    let src = DictSource::with_full_ones();
    let mut st = unit(0.0, 0, 100.0);
    let mut no_mods: [&mut dyn DamageModifier; 0] = [];
    let mut pkt = packet(0x55aa, f32::NAN, 1, 1);
    let out = run(
        &mut st,
        &mut g,
        &src,
        &ReceiveDamageInputs::none(),
        &mut no_mods,
        &mut pkt,
    )
    .expect("NaN flows per-step semantics");
    assert_eq!(st.life.value_78, 0.0); // NaN 写→min 带
    assert_eq!(out.death, DeathGateOutcome::Died);
    assert!(out.final_amount.is_nan());
}

// ── DamageBonus/Ethereal 表 ────────────────────────────────────────────

#[test]
fn damage_bonus_lookup_and_priority_and_cache() {
    let mut no_mods: [&mut dyn DamageModifier; 0] = [];
    let inputs = ReceiveDamageInputs::none();
    // 自定义命中：DamageBonusPierce(class 2) idx 3 → flat[2*8+3]=flat[19]。
    let mut src = DictSource::with_full_ones();
    src.custom_present = true;
    src.custom.insert(("DamageBonusPierce".to_string(), 3), 1.5);
    let mut g = globals(0.0);
    let mut st = unit(0.0, 3, 100.0); // armor_idx=3
    let mut pkt = packet(0x55aa, 100.0, 2, 1); // attack_class=2（Pierce）
    let out = run(&mut st, &mut g, &src, &inputs, &mut no_mods, &mut pkt).expect("apply");
    assert_eq!(out.bonus_multiplier, Some(1.5));
    // 自定义在场 miss→默认 1.0。
    let mut src2 = DictSource::with_full_ones();
    src2.custom_present = true;
    let mut g2 = globals(0.0);
    let mut st2 = unit(0.0, 3, 100.0);
    let mut pkt2 = packet(0x55aa, 100.0, 2, 1);
    let out2 = run(&mut st2, &mut g2, &src2, &inputs, &mut no_mods, &mut pkt2).expect("apply");
    assert_eq!(out2.bonus_multiplier, Some(1.0));
    // 两表全缺→缺省 0.0（getter 证据缺省）→账门 `bonus != cap`（cap=0 读法）=
    // 零跳过：×0 不发生、伤害直过（乘数账面 None=门未过审计位）。
    let empty = DictSource::default();
    let mut g3 = globals(0.0);
    let mut st3 = unit(0.0, 3, 100.0);
    let mut pkt3 = packet(0x55aa, 100.0, 2, 1);
    let out3 = run(&mut st3, &mut g3, &empty, &inputs, &mut no_mods, &mut pkt3)
        .expect("zero bonus skipped");
    assert_eq!(out3.bonus_multiplier, None);
    assert_eq!(out3.final_amount, 100.0);
    assert_eq!(st3.life.value_78, 0.0); // 100−100 → Died（早警下界下）
    assert_eq!(out3.death, DeathGateOutcome::Died);
    // 一次性惰缓存（DAT_6fb69e6c 旗形）：首查后换源不改缓存。
    let mut src_a = DictSource::with_full_ones();
    src_a.custom_present = true;
    src_a
        .custom
        .insert(("DamageBonusPierce".to_string(), 3), 2.0);
    let mut src_b = DictSource::with_full_ones();
    src_b.custom_present = true;
    src_b
        .custom
        .insert(("DamageBonusPierce".to_string(), 3), 9.0);
    let mut g4 = globals(0.0);
    let mut st4 = unit(0.0, 3, 100.0);
    let mut pkt4 = packet(0x55aa, 100.0, 2, 1);
    let out4 = run(&mut st4, &mut g4, &src_a, &inputs, &mut no_mods, &mut pkt4).expect("apply");
    assert_eq!(out4.bonus_multiplier, Some(2.0));
    let mut pkt5 = packet(0x55aa, 100.0, 2, 1);
    let out5 = run(&mut st4, &mut g4, &src_b, &inputs, &mut no_mods, &mut pkt5).expect("apply");
    assert_eq!(out5.bonus_multiplier, Some(2.0)); // 缓存未刷新
                                                  // logging 模式（q66ea60+stats 位）→armor 类恒 4：flat[2*8+4]=Pierce idx4。
    let mut src_c = DictSource::with_full_ones();
    src_c
        .default
        .insert(("DamageBonusPierce".to_string(), 4), 1.25);
    let mut g5 = globals(0.0);
    let mut st5 = unit(0.0, 6, 100.0);
    st5.flags_0x5c |= 0x0200_0000;
    let mut res = ReceiveDamageInputs::none();
    res.q_66ea60_nonzero = true;
    let mut pkt6 = packet(0x55aa, 100.0, 2, 1);
    let out6 = run(&mut st5, &mut g5, &src_c, &res, &mut no_mods, &mut pkt6).expect("apply");
    assert_eq!(out6.bonus_multiplier, Some(1.25));
    assert_eq!(out6.armor_multiplier, None); // logging 模式=护甲公式跳过
                                             // 越带拒绝：armor_idx=100，attack_class=2 → idx=100+16=116 ≥56 → 结构化拒绝。
    let mut g6 = globals(0.0);
    let mut st6 = unit(0.0, 100, 100.0);
    let mut pkt7 = packet(0x55aa, 100.0, 2, 1);
    let err = run(&mut st6, &mut g6, &src, &inputs, &mut no_mods, &mut pkt7).unwrap_err();
    assert_eq!(
        err.blocked,
        DamageBlocked::Unclosed(NumericRefusal::DamageBonusIndexOutOfRange { index: 116 })
    );
}

#[test]
fn ethereal_scrambled_slots_and_gates() {
    let mut no_mods: [&mut dyn DamageModifier; 0] = [];
    let inputs = ReceiveDamageInputs::none();
    // 乱序槽映射：cfg0→槽1/1→2/2→3/3→4/4→5/5→0/6→6。
    let mut src = DictSource::with_full_ones();
    for (cfg, v) in [
        (0u32, 1.1f32),
        (1, 1.2),
        (2, 1.3),
        (3, 1.4),
        (4, 1.5),
        (5, 1.6),
        (6, 1.7),
    ] {
        src.default
            .insert(("EtherealDamageBonus".to_string(), cfg), v);
    }
    let mut g = globals(0.0);
    // attacktype=0 → 槽0 = cfg5 = 1.6（源==0 支进门）。
    let mut st = unit(0.0, 0, 100.0);
    st.counter_158 = 1;
    let mut pkt = packet(0, 100.0, 0, 1);
    let out = run(&mut st, &mut g, &src, &inputs, &mut no_mods, &mut pkt).expect("apply");
    assert_eq!(out.ethereal_multiplier, Some(1.6));
    // attacktype=5 → 槽5 = cfg4 = 1.5。
    let mut st = unit(0.0, 0, 100.0);
    st.counter_158 = 1;
    let mut pkt5 = packet(0, 100.0, 5, 1);
    let out5 = run(&mut st, &mut g, &src, &inputs, &mut no_mods, &mut pkt5).expect("apply");
    assert_eq!(out5.ethereal_multiplier, Some(1.5));
    // attacktype=1 → 槽1 = cfg0 = 1.1。
    let mut st = unit(0.0, 0, 100.0);
    st.counter_158 = 1;
    let mut pkt1 = packet(0, 100.0, 1, 1);
    let out1 = run(&mut st, &mut g, &src, &inputs, &mut no_mods, &mut pkt1).expect("apply");
    assert_eq!(out1.ethereal_multiplier, Some(1.1));
    // 门不满足：counter_158==0 → 不记账。
    let mut st = unit(0.0, 0, 100.0);
    let mut pkt = packet(0, 100.0, 0, 1);
    let out = run(&mut st, &mut g, &src, &inputs, &mut no_mods, &mut pkt).expect("apply");
    assert_eq!(out.ethereal_multiplier, None);
    // 源在场∧配置关∧q66e630 假 → 不记账。
    let mut st = unit(0.0, 0, 100.0);
    st.counter_158 = 1;
    let mut pkt = packet(0x55aa, 100.0, 0, 1);
    let out = run(&mut st, &mut g, &src, &inputs, &mut no_mods, &mut pkt).expect("apply");
    assert_eq!(out.ethereal_multiplier, None);
    // q66e630 真 → 进门（源在场支）。
    let mut st = unit(0.0, 0, 100.0);
    st.counter_158 = 1;
    let mut res = ReceiveDamageInputs::none();
    res.q_66e630_nonzero = true;
    let mut pkt = packet(0x55aa, 100.0, 0, 1);
    let out = run(&mut st, &mut g, &src, &res, &mut no_mods, &mut pkt).expect("apply");
    assert_eq!(out.ethereal_multiplier, Some(1.6));
}

// ── 归因域切换（+0x268 旗对四分支） ────────────────────────────────────

#[test]
fn friendly_fire_switch_four_branches() {
    let mut no_mods: [&mut dyn DamageModifier; 0] = [];
    let src = DictSource::with_full_ones();
    let mut g = globals(0.0);
    // fa==0 ∧ fb≠0 → ×DAT_6fbb8248。
    let mut st = unit(0.0, 0, 100.0);
    let mut res = ReceiveDamageInputs::none();
    res.session_gate_04efb0_record_flag2 = true;
    res.record_flag_a_268 = 0;
    res.record_flag_b_268 = 1;
    g.friendly_mult_6fbb8248 = Some(0.5);
    let mut pkt = packet(0x55aa, 40.0, 1, 1);
    let out = run(&mut st, &mut g, &src, &res, &mut no_mods, &mut pkt).expect("apply");
    assert_eq!(out.final_amount, 20.0);
    assert_eq!(st.life.value_78, 80.0);
    // fa≠0 ∧ fb==0 → final=0。
    let mut st = unit(0.0, 0, 100.0);
    let mut res = ReceiveDamageInputs::none();
    res.session_gate_04efb0_record_flag2 = true;
    res.record_flag_a_268 = 3;
    res.record_flag_b_268 = 0;
    let mut pkt = packet(0x55aa, 40.0, 1, 1);
    let out = run(&mut st, &mut g, &src, &res, &mut no_mods, &mut pkt).expect("apply");
    assert_eq!(out.final_amount, 0.0);
    assert_eq!(st.life.value_78, 100.0); // delta=−0
                                         // 同旗→不变。
    let mut st = unit(0.0, 0, 100.0);
    let mut res = ReceiveDamageInputs::none();
    res.session_gate_04efb0_record_flag2 = true;
    res.record_flag_a_268 = 2;
    res.record_flag_b_268 = 2;
    let mut pkt = packet(0x55aa, 40.0, 1, 1);
    let out = run(&mut st, &mut g, &src, &res, &mut no_mods, &mut pkt).expect("apply");
    assert_eq!(out.final_amount, 40.0);
    // 会话门关→整块跳过。
    let mut st = unit(0.0, 0, 100.0);
    let mut res = ReceiveDamageInputs::none();
    res.record_flag_a_268 = 0;
    res.record_flag_b_268 = 1;
    let mut g2 = globals(0.0);
    g2.friendly_mult_6fbb8248 = Some(0.5);
    let mut pkt = packet(0x55aa, 40.0, 1, 1);
    let out = run(&mut st, &mut g2, &src, &res, &mut no_mods, &mut pkt).expect("apply");
    assert_eq!(out.final_amount, 40.0);
    // 分支触发而乘数未供给→结构化拒绝。
    let mut g3 = globals(0.0); // friendly_mult=None
    let mut st = unit(0.0, 0, 100.0);
    let mut res = ReceiveDamageInputs::none();
    res.session_gate_04efb0_record_flag2 = true;
    res.record_flag_a_268 = 0;
    res.record_flag_b_268 = 1;
    let mut pkt = packet(0x55aa, 40.0, 1, 1);
    let err = run(&mut st, &mut g3, &src, &res, &mut no_mods, &mut pkt).unwrap_err();
    assert_eq!(
        err.blocked,
        DamageBlocked::Unclosed(NumericRefusal::FriendlyMultiplierNotSupplied)
    );
}

// ── 差报布局与 journal 序 ──────────────────────────────────────────────

#[test]
fn diff_report_layout_and_journal_order() {
    let mut g = globals(0.0);
    let src = DictSource::with_full_ones();
    let mut st = unit(0.0, 0, 100.0);
    st.life.listener_count_64 = 2;
    let mut res = ReceiveDamageInputs::none();
    res.event_80234_registered = true;
    res.attack_flag = true;
    let mut no_mods: [&mut dyn DamageModifier; 0] = [];
    let mut pkt = packet(0x55aa, 30.0, 1, 1);
    let out = run(&mut st, &mut g, &src, &res, &mut no_mods, &mut pkt).expect("apply");
    // journal 序：DamageEvent80234 → LifeWritten → CEvent01e6 → DeathCrossing。
    let pos = |p: &dyn Fn(&RdStep) -> bool| out.journal.iter().position(|s| p(s)).unwrap();
    let i_evt = pos(&|s| matches!(s, RdStep::DamageEvent80234 { .. }));
    let i_wr = pos(&|s| matches!(s, RdStep::LifeWritten { .. }));
    let i_cev = pos(&|s| matches!(s, RdStep::CEvent01e6));
    let i_death = pos(&|s| matches!(s, RdStep::DeathCrossing { .. }));
    assert!(i_evt < i_wr && i_wr < i_cev && i_cev < i_death);
    // 差报 wire 像：满写窗勘正 0x2C/11 dword（R217+勘误登记二）；下方数组=
    // 9 dword 登记面像（「36B」旧记法见 e0247.md 勘误注记一(a)）。
    let report = out
        .journal
        .iter()
        .find_map(|s| match s {
            RdStep::LifeWritten { report, .. } => Some(*report),
            _ => None,
        })
        .expect("LifeWritten carries report");
    assert_eq!(
        report.dwords(),
        [
            0x5e70_726f,
            0x6072_656c,
            0x6072_6c64,
            70.0f32.to_bits(), // new=100−30
            0,
            0,
            100.0f32.to_bits(), // old
            0xffff_ffff,
            0xffff_ffff,
        ]
    );
    // 对象级监听封顶：final 30 < life@notify 100 → capped=30（attack+源+掩码对）。
    assert!(out
        .journal
        .contains(&RdStep::ObjectListenerNotify { capped: 30.0 }));
    // 抑制门/监听计数审计承载。
    let entry = out.journal.iter().find_map(|s| match s {
        RdStep::LifeWritten {
            diff_suppressed_4f,
            listener_count_64,
            ..
        } => Some((*diff_suppressed_4f, *listener_count_64)),
        _ => None,
    });
    assert_eq!(entry, Some((false, 2)));
}

// ── G 窄接口组合（damage::DamageHost 适配示例） ────────────────────────

struct AdapterHost {
    unit_state: UnitDamageState,
    globals: RuntimeGlobals,
    gameplay: DictSource,
    applied: Vec<f32>,
}

impl DamageHost for AdapterHost {
    fn resolve_unit(&mut self, _handle: u32) -> Option<UnitRef> {
        Some(UnitRef::new(1))
    }
    fn resolve_widget(&mut self, _handle: u32) -> Option<WidgetRef> {
        Some(WidgetRef::new(2))
    }
    fn receive_damage(&mut self, _t: WidgetRef, call: ReceiveDamageCall) -> ReceiveDamageOutcome {
        let mut pkt = call.packet;
        let inputs = ReceiveDamageInputs::none();
        let mut no_mods: [&mut dyn DamageModifier; 0] = [];
        match receive_damage(
            &mut self.unit_state,
            &mut self.globals,
            &self.gameplay,
            &inputs,
            &mut no_mods,
            &mut pkt,
        ) {
            Ok(applied) => {
                self.applied.push(applied.applied);
                ReceiveDamageOutcome {
                    out_after: applied.out_after,
                    applied: applied.applied,
                }
            }
            Err(_) => ReceiveDamageOutcome {
                out_after: 0.0, // 门序早退：*out=0.0f 覆写（班H 各早退支）
                applied: 0.0,
            },
        }
    }
    fn damage_area_immediate(&mut self, _r: ImmediateAreaRequest) {}
    fn damage_area_deferred(&mut self, _r: DeferredAreaRequest) {}
}

#[test]
fn e2e_damage_entry_adapter_composition() {
    let mut host = AdapterHost {
        unit_state: unit(0.0, 0, 100.0),
        globals: globals(1.0e6),
        gameplay: DictSource::with_full_ones(),
        applied: Vec::new(),
    };
    // UnitDamageTarget(源, 目标, 40, attack=false, ranged=false, at=1, dt=1, wt=0)。
    let ok = unit_damage_target(&mut host, 1, 2, 40.0, false, false, 1, 1, 0);
    assert!(ok);
    assert_eq!(host.applied, vec![40.0]);
    assert_eq!(host.unit_state.life.value_78, 60.0);
}
