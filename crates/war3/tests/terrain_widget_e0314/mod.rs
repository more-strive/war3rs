//! E-0314 Q3（形变）与 Q4（Widget）逐位机械对拍子模块。

use std::collections::BTreeMap;

use war3::world_runtime::terrain_widget::deform::{
    eval_crater, eval_random, eval_ripple, eval_wave, DeformManager, DeformStepKind,
};
use war3::world_runtime::terrain_widget::widget::{WidgetEvent, WidgetKind, WidgetRecord};
use war3::world_runtime::terrain_widget::F32_PI;

use super::{make_test_terrain, sha256_hex};

struct Lcg(u32);
impl Lcg {
    fn next_u32(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        self.0
    }
    fn next_raw31(&mut self) -> u32 {
        self.next_u32() & 0x7FFF_FFFF
    }
    fn uniform(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (f64::from(self.next_u32()) / 4_294_967_296.0) * (hi - lo)
    }
}

pub fn run_q3_checks() {
    // 1) 四高度函数机械网格逐位对拍
    let mut rng = Lcg(0x314159);
    let mut buf = Vec::new();
    for k in [
        [0.0f32, 0.0, 200.0, 96.0, 0.2, 0.8, 0.0],
        [-500.0, -300.0, 128.0, -48.0, 1.0, 1.0, 0.0],
        [100.0, -50.0, 64.0, 32.0, 0.0, 0.5, 4.0],
    ] {
        for t in [0.0f32, 0.1, 0.2, 0.5, 0.8, 0.95, 1.0] {
            for _ in 0..30 {
                let px = (f64::from(k[0]) + rng.uniform(-1.2, 1.2) * f64::from(k[2])) as f32;
                let py = (f64::from(k[1]) + rng.uniform(-1.2, 1.2) * f64::from(k[2])) as f32;
                buf.extend_from_slice(&eval_crater(px, py, t, &k).to_bits().to_le_bytes());
            }
        }
    }
    for (x, y, rad, dep, sw, tw, pct, lneg) in [
        (100.0f32, 50.0, 300.0, 60.0, 2.0, 3.0, 0.25, 1u32),
        (-200.0, 100.0, 150.0, -40.0, 1.5, 2.5, 0.0, 0),
    ] {
        let k = [
            x,
            y,
            rad,
            dep,
            sw * F32_PI,
            tw * F32_PI,
            pct,
            f32::from_bits(lneg),
        ];
        for s in [0.0f32, 0.25, 0.5, 0.9, 1.0] {
            for t in [0.0f32, 0.3, 0.7, 1.0] {
                for _ in 0..25 {
                    let px = (f64::from(k[0]) + rng.uniform(-1.2, 1.2) * f64::from(k[2])) as f32;
                    let py = (f64::from(k[1]) + rng.uniform(-1.2, 1.2) * f64::from(k[2])) as f32;
                    buf.extend_from_slice(&eval_ripple(px, py, t, &k, s).to_bits().to_le_bytes());
                }
            }
        }
    }
    let dummy_t = make_test_terrain(|_, _| 128, |_, _| 0);
    for (x, y, dx, dy, dist, spd, rad, dep, trail, cnt) in [
        (
            -800.0f32, 400.0, 1.0, 0.5, 900.0, 150.0, 128.0, 96.0, 400, 2,
        ),
        (-800.0, 400.0, -1.0, -1.0, 400.0, 200.0, 128.0, 96.0, 250, 3),
        (0.0, 0.0, 0.0, 1.0, 500.0, 100.0, 64.0, 48.0, 200, 1),
    ] {
        let mut tmp_dm = DeformManager::new();
        tmp_dm.create_wave(&dummy_t, x, y, dx, dy, dist, spd, rad, dep, trail, cnt);
        let k = tmp_dm.entries[0].keys.clone();
        let (sx, sy, ex, ey, r) = (k[0], k[1], k[2], k[3], k[4]);
        let (lo_x, hi_x) = (f64::from(sx.min(ex)), f64::from(sx.max(ex)));
        let (lo_y, hi_y) = (f64::from(sy.min(ey)), f64::from(sy.max(ey)));
        for t in [0.0f32, 0.1, 0.4, 0.7, 0.9, 0.95, 1.0] {
            for _ in 0..30 {
                let px = rng.uniform(lo_x - f64::from(r), hi_x + f64::from(r)) as f32;
                let py = rng.uniform(lo_y - f64::from(r), hi_y + f64::from(r)) as f32;
                buf.extend_from_slice(&eval_wave(px, py, t, &k).to_bits().to_le_bytes());
            }
        }
    }
    for k in [
        [500.0f32, 300.0, 200.0, -20.0, 40.0],
        [300.0, 200.0, 128.0, 5.0, 5.0],
        [700.0, 500.0, 300.0, -90.0, -10.0],
    ] {
        for t in [
            0.0f32,
            0.3,
            0.5,
            0.9,
            (0.9f64 + 2.0f64.powi(-20)) as f32,
            0.95,
            1.0,
        ] {
            for raw in [
                0u32, 1, 0x123456, 0x3FFFFF, 0x400000, 0x7FFFFF, 0x40000001, 0x7FFFFFFF, 0x2345678,
            ] {
                let px = (f64::from(k[0]) + rng.uniform(-1.2, 1.2) * f64::from(k[2])) as f32;
                let py = (f64::from(k[1]) + rng.uniform(-1.2, 1.2) * f64::from(k[2])) as f32;
                buf.extend_from_slice(&eval_random(px, py, t, &k, raw).to_bits().to_le_bytes());
            }
        }
    }
    assert_eq!(
        sha256_hex(&buf),
        "ee0796b2d7aa8b4ec05b7913de64637fd35e167d5d7b829281bc066e03ec1302"
    );

    // 2) 13 条并发 26 帧演化
    let mut g = make_test_terrain(|c, r| ((c * 7 + r * 13) % 512) as u16, |_, _| 0);
    let mut dm = DeformManager::new();
    dm.create_crater(&g, -500.0, -300.0, 200.0, 96.0, 1500, true);
    dm.create_crater(&g, -900.0, -700.0, 64.0, -50.0, 900, false);
    dm.create_random(&g, -200.0, -100.0, 150.0, -20.0, 40.0, 1200, 0);
    dm.create_ripple(&g, 100.0, 50.0, 300.0, 60.0, 2000, 3, 2.0, 3.0, 0.25, true);
    dm.create_wave(
        &g, -800.0, 400.0, 1.0, 0.5, 900.0, 150.0, 128.0, 96.0, 400, 2,
    );
    dm.create_crater(&g, 0.0, 0.0, 100.0, 10.0, 0, true);
    dm.create_crater(&g, 5000.0, 5000.0, 300.0, 10.0, 500, true);
    dm.create_crater(&g, -5000.0, -5000.0, 300.0, 10.0, 500, false);
    dm.create_random(&g, -500.0, -300.0, 100.0, 5.0, -5.0, 800, 250);
    dm.create_ripple(
        &g, -500.0, -300.0, 256.0, -30.0, 600, 0, 0.0, 0.0, 0.0, false,
    );
    dm.create_wave(
        &g, -800.0, 400.0, 0.0, 0.0, 900.0, 150.0, 128.0, 96.0, 400, 2,
    );
    dm.create_wave(&g, -800.0, 400.0, 1.0, 0.0, 900.0, 0.0, 128.0, 96.0, 0, 1);
    dm.create_wave(
        &g, -800.0, 400.0, -1.0, -1.0, 400.0, 200.0, 128.0, 96.0, 250, 3,
    );
    assert_eq!(dm.entries.len(), 13);

    let mut lcg = Lcg(0xE0314);
    let dts = [0.016f32, 0.05, 0.1, 0.25, 0.3, 0.5, 0.75, 1.0];
    let mut first: BTreeMap<String, i32> = BTreeMap::new();
    for k in 0..26 {
        let mut raws: Vec<u32> = (0..512).map(|_| lcg.next_raw31()).collect();
        let evs = dm.step(&mut g, dts[k % 8], &mut raws.drain(..));
        for ev in evs {
            let tag = match ev.kind {
                DeformStepKind::Eval => "eval",
                DeformStepKind::Deactivated => "deactivated",
                DeformStepKind::Bake => "bake",
                DeformStepKind::End => "end",
            };
            first
                .entry(format!("{tag}:h{}", ev.handle))
                .or_insert(dm.now_ms);
        }
    }
    assert_eq!(dm.now_ms, 8964);
    let still: Vec<u32> = dm
        .entries
        .iter()
        .filter(|e| e.active)
        .map(|e| e.handle)
        .collect();
    assert_eq!(still, vec![4, 5, 10, 11]);
    assert_eq!(first["bake:h6"], 716);
    assert_eq!(first["end:h6"], 716);
    assert_eq!(first["bake:h0"], 1966);
    assert_eq!(first["end:h0"], 1966);
    assert_eq!(first["end:h3"], 6098);
    assert_eq!(first["end:h12"], 7148);

    let mut snap = Vec::new();
    for e in &dm.entries {
        for w in [
            e.handle,
            u32::from(e.active),
            u32::from(e.permanent),
            u32::from(e.neg_total),
            e.row_a,
            e.col_a,
            e.row_b,
            e.col_b,
            e.flag,
            e.cx.to_bits(),
            e.cy.to_bits(),
            e.half.to_bits(),
            e.max_loops as u32,
            e.loops as u32,
            e.total as u32,
            e.start as u32,
            e.interval as u32,
            e.last_update as u32,
            u32::from(e.stopping),
            e.fade_dur as u32,
        ] {
            snap.extend_from_slice(&w.to_le_bytes());
        }
        for &gv in &e.grid {
            snap.extend_from_slice(&gv.to_bits().to_le_bytes());
        }
    }
    for rec in g.records() {
        snap.extend_from_slice(&rec.rec0.to_le_bytes());
    }
    assert_eq!(
        sha256_hex(&snap),
        "dd6c1b3beec5e390cc8186b711a057d9b354b1cfc312e1bd24f70dfa7ab062d0"
    );

    // 3) Stop / StopAll / 淡出中到期烘焙 / 叠加与负时长负间隔
    // 复用 step 2 烘焙后的地形 `g`（与 probe_e0314_terrain_widget_emu.py::main 顺序一致，
    // 直接复现摘要行 163 的 11/25 与行 201 的 recs_changed=11）
    let mut dm = DeformManager::new();
    let ha = dm.create_crater(&g, -500.0, -300.0, 300.0, 80.0, 2000, true);
    let hb = dm.create_ripple(&g, 100.0, 50.0, 400.0, 60.0, 4000, 5, 2.0, 3.0, 0.25, true);
    let hc = dm.create_random(&g, -200.0, -100.0, 200.0, -20.0, 40.0, 3000, 0);
    let mut zero_rng = std::iter::repeat(0u32);
    for _ in 0..3 {
        dm.step(&mut g, 0.1, &mut zero_rng);
    }
    let grid_b_before = dm.entries[1].grid.clone();
    assert!(!dm.stop(999, 250));
    assert!(dm.stop(ha, 250));
    assert!(dm.stop(hb, 0));
    assert_eq!(
        (dm.entries[0].fade_dur, dm.entries[0].fade_start),
        (250, 300)
    );
    dm.step(&mut g, 0.1, &mut zero_rng);
    assert!(!dm.entries[1].active);
    assert_eq!(
        dm.entries[1].grid, grid_b_before,
        "duration=0 失活不重算网格"
    );
    assert_eq!(dm.entries[0].grid.len(), 25);
    assert_eq!(dm.entries[0].grid.iter().filter(|&&v| v != 0.0).count(), 11);
    dm.step(&mut g, 0.1, &mut zero_rng);
    dm.step(&mut g, 0.1, &mut zero_rng);
    assert!(!dm.entries[0].active);
    assert!(!dm.stop(ha, 100));
    assert!(dm.stop(hc, 500));
    dm.step(&mut g, 0.05, &mut zero_rng);
    assert!(dm.stop(hc, 1000));
    assert_eq!(
        (dm.entries[2].fade_dur, dm.entries[2].fade_start),
        (1000, 650)
    );
    let hd = dm.create_crater(&g, 200.0, 200.0, 100.0, 40.0, 1000, false);
    assert_eq!(hd, 3);
    assert_eq!(
        dm.entries.iter().map(|e| e.handle).collect::<Vec<_>>(),
        vec![3, 1, 2]
    );

    // 独立新地形上同样例严格对应 17/25 非零单元（e0314_models.py 实测）
    let mut g_fresh = make_test_terrain(|c, r| ((c * 7 + r * 13) % 512) as u16, |_, _| 0);
    let mut dm_fresh = DeformManager::new();
    let ha_f = dm_fresh.create_crater(&g_fresh, -500.0, -300.0, 300.0, 80.0, 2000, true);
    for _ in 0..3 {
        dm_fresh.step(&mut g_fresh, 0.1, &mut zero_rng);
    }
    dm_fresh.stop(ha_f, 250);
    dm_fresh.step(&mut g_fresh, 0.1, &mut zero_rng);
    assert_eq!(
        dm_fresh.entries[0]
            .grid
            .iter()
            .filter(|&&v| v != 0.0)
            .count(),
        17
    );

    // StopAll: 不淡出不烘焙、4 次矩形通知、复用槽 0
    let mut dm = DeformManager::new();
    dm.create_crater(&g, -500.0, -300.0, 300.0, 80.0, 700, true);
    dm.create_crater(&g, 300.0, 300.0, 200.0, 60.0, 2000, false);
    dm.create_ripple(&g, 100.0, 50.0, 400.0, 60.0, 4000, 5, 2.0, 3.0, 0.25, true);
    dm.create_wave(
        &g, -800.0, 400.0, 1.0, 0.5, 900.0, 150.0, 128.0, 96.0, 400, 2,
    );
    dm.step(&mut g, 0.25, &mut zero_rng);
    dm.step(&mut g, 0.25, &mut zero_rng);
    let recs_before = g.records().to_vec();
    dm.rect_notifies = 0;
    assert_eq!(dm.stop_all(), 4);
    assert_eq!(dm.rect_notifies, 4);
    assert_eq!(g.records(), recs_before.as_slice());
    let he = dm.create_crater(&g, 0.0, 0.0, 100.0, 40.0, 1000, false);
    assert_eq!(he, 4);
    assert_eq!(
        dm.entries.iter().map(|e| e.handle).collect::<Vec<_>>(),
        vec![4, 1, 2, 3]
    );

    // 永久形变淡出途中到期仍烘焙（摘要行 201: t=1200, recs_changed=11）
    let mut dm = DeformManager::new();
    let h0 = dm.create_crater(&g, -500.0, -300.0, 300.0, 80.0, 800, true);
    let recs0 = g.records().to_vec();
    dm.step(&mut g, 0.3, &mut zero_rng);
    assert_eq!(g.records(), recs0.as_slice());
    dm.stop(h0, 2000);
    for _ in 0..9 {
        dm.step(&mut g, 0.1, &mut zero_rng);
    }
    assert!(!dm.entries[0].active && dm.entries[0].stopping && dm.now_ms == 1200);
    let changed_n = g
        .records()
        .iter()
        .zip(recs0.iter())
        .filter(|(a, b)| a != b)
        .count();
    assert_eq!(changed_n, 11);

    // 叠加 + 负时长 + 负间隔（摘要行 210: active=[0,0,0,1,1] neg=1 loops=3 rand_last=200）
    let mut g = make_test_terrain(|c, r| ((c * 7 + r * 13) % 512) as u16, |_, _| 0);
    let mut dm = DeformManager::new();
    dm.create_crater(&g, -500.0, -300.0, 300.0, 80.0, 1000, true);
    dm.create_crater(&g, -350.0, -250.0, 200.0, -40.0, 1300, true);
    dm.create_crater(&g, -450.0, -280.0, 250.0, 60.0, 1600, false);
    dm.create_crater(&g, -500.0, -300.0, 200.0, 20.0, -600, true);
    dm.create_random(&g, 200.0, 200.0, 150.0, -20.0, 40.0, 1500, -250);
    for dt in [0.2f32, 0.25, 0.3, 0.25, 0.3, 0.25, 0.3, 0.25] {
        dm.step(&mut g, dt, &mut zero_rng);
    }
    assert_eq!(
        dm.entries.iter().map(|e| e.active).collect::<Vec<_>>(),
        vec![false, false, false, true, true]
    );
    assert!(dm.entries[3].neg_total && dm.entries[3].loops == 3);
    assert_eq!(dm.entries[4].last_update, 200);
    assert_eq!(dm.entries[4].loops, 0);
}

pub fn run_q4_checks() {
    // 1) CWidget 基槽
    let mut base = WidgetRecord::new(
        WidgetKind::Base,
        100.0,
        0.0,
        1000.0,
        0.0,
        (0.0, 0.0),
        (0.0, 0.0),
    );
    assert_eq!(base.get_life(), 0.0);
    assert!(base.set_life(50.0).is_empty());
    assert_eq!(base.get_pos(-1024.0, -768.0), (0.0, 0.0, 0.0));

    // 2) CUnit 12 例读＋写序列逐位对拍
    let unit_cases: &[(f32, f32, f32, f32, &[f32])] = &[
        (100.0, 0.0, 0.0, 1000.0, &[-50.0, 650.0, 0.0, 1e9, 3.25]),
        (5000.0, 0.0, 0.0, 1000.0, &[500.0, -1.0, 20.0]),
        (-5.0, 0.0, 0.0, 1000.0, &[100.0, 100.0, 100.0]),
        (100.0, 37.5, 0.0, 1000.0, &[2.0, 0.0]),
        (30.0, 0.0, 50.0, 20.0, &[0.5, 0.1, 0.05]),
        (100.0, -300.0, 0.0, 1000.0, &[1e20, -1e20]),
        (0.1, 0.2, -1.0, 1.0, &[f32::NAN, 0.25]),
        (100.0, 0.3, 0.0, 1000.0, &[7.0]),
        (2.5, 0.0, 2.5, 2.5, &[0.0, 0.0]),
        (100.0, 1e-7, 0.0, 1000.0, &[1.0, 2.0]),
        (1e30, 0.0, 0.0, 1e-30, &[1e30, 1e-30]),
        (100.0, 0.0, -1e30, 1e30, &[50.0, -50.0]),
    ];
    let mut ubuf = Vec::new();
    for &(b, bon, lo, hi, seq) in unit_cases {
        let mut w = WidgetRecord::new(WidgetKind::Unit, b, lo, hi, bon, (0.0, 0.0), (0.0, 0.0));
        ubuf.extend_from_slice(&w.get_life().to_bits().to_le_bytes());
        for &v in seq {
            let ev = w.set_life(v);
            assert_eq!(
                ev,
                vec![
                    WidgetEvent::Scale,
                    WidgetEvent::Scale,
                    WidgetEvent::Reset,
                    WidgetEvent::Diff,
                    WidgetEvent::Event
                ]
            );
            ubuf.extend_from_slice(&w.unit_stat.base.to_bits().to_le_bytes());
            ubuf.extend_from_slice(&w.get_life().to_bits().to_le_bytes());
        }
    }
    assert_eq!(
        sha256_hex(&ubuf),
        "80d1c5f35a6b2267dd440b2a2f73c8cb85b0efdad0ba3da890034d851bfc4717"
    );

    // 3) CDestructable 5 例 × 24 边界步（摘要行 215/277: deaths=[9,9,9,2,9]）
    let dstr_cases = [
        (100.0f32, 0.0, 1000.0),
        (5000.0, 0.0, 1000.0),
        (0.3, 0.0, 1000.0),
        (30.0, 50.0, 20.0),
        (-7.0, -10.0, 10.0),
    ];
    let dseq: [f32; 24] = [
        0.5,
        0.4009,
        0.5,
        0.401,
        0.5,
        0.4012,
        0.5,
        0.4015,
        0.5,
        0.4005,
        0.5,
        0.40099,
        0.5,
        0.3,
        0.5,
        0.4,
        0.39,
        2000.0,
        -5.0,
        -5.0,
        0.5,
        f32::NAN,
        f32::NAN,
        10.0,
    ];
    let mut death_counts = Vec::new();
    for (ci, &(life, lo, hi)) in dstr_cases.iter().enumerate() {
        let mut w = WidgetRecord::new(
            WidgetKind::Destructable,
            life,
            lo,
            hi,
            0.0,
            (0.0, 0.0),
            (0.0, 0.0),
        );
        assert_eq!(w.get_life().to_bits(), life.to_bits());
        let mut deaths = 0usize;
        let mut triggers = Vec::new();
        for &v in &dseq {
            let ev = w.set_life(v);
            assert!(ev.contains(&WidgetEvent::Event), "dstr 每次 Set 必发 event");
            if ev.contains(&WidgetEvent::Death) {
                deaths += 1;
                triggers.push(v);
            }
        }
        if ci == 0 {
            assert_eq!(triggers.len(), 9);
            assert!(triggers.contains(&0.4009));
            assert!(triggers.contains(&0.401));
            assert!(triggers.contains(&0.40099));
            assert!(!triggers.contains(&0.4012));
            assert!(!triggers.contains(&0.4015));
            assert!(!triggers.contains(&0.39));
        }
        death_counts.push(deaths);
    }
    assert_eq!(death_counts, vec![9, 9, 9, 2, 9]);

    // 4) CItem 4 例 × 10 步（摘要行 279: deaths=[5,5,4,1]，零 event，NaN 保留）
    let item_cases = [
        (100.0f32, 0.0, 1000.0),
        (5000.0, 0.0, 1000.0),
        (0.3, 0.0, 1000.0),
        (30.0, 50.0, 20.0),
    ];
    let iseq: [f32; 10] = [
        -5.0,
        50.0,
        0.4,
        0.4009,
        1000.0,
        f32::NAN,
        0.39,
        0.4005,
        0.0,
        70.0,
    ];
    let mut item_deaths = Vec::new();
    for &(life, lo, hi) in &item_cases {
        let mut w = WidgetRecord::new(WidgetKind::Item, life, lo, hi, 0.0, (0.0, 0.0), (0.0, 0.0));
        let mut deaths = 0usize;
        for &v in &iseq {
            let ev = w.set_life(v);
            assert!(!ev.contains(&WidgetEvent::Event), "item 不发 event");
            if ev.contains(&WidgetEvent::Death) {
                deaths += 1;
            }
            if v.is_nan() {
                assert!(w.get_life().is_nan(), "item NaN 必须保留");
            }
        }
        item_deaths.push(deaths);
    }
    assert_eq!(item_deaths, vec![5, 5, 4, 1]);

    // 5) 180 组坐标逐位对拍
    let pos_cases: &[((f32, f32), (f32, f32))] = &[
        ((13.37, 2.25), (0.0, 0.0)),
        ((13.37, 2.25), (1.5, -0.25)),
        ((0.0, 0.0), (0.0, 0.0)),
        ((0.0, 0.0), (3.3, 4.4)),
        ((0.1, 0.2), (0.3, 0.4)),
        ((1e6, -1e6), (1e-3, -1e-3)),
        ((-0.0, 0.0), (0.0, 0.0)),
        ((768.0, 384.0), (0.0, 0.0)),
        ((12345.678, -901.234), (-0.5, 0.125)),
        ((0.03125, 0.001), (0.0, 0.0)),
        ((16_777_216.0, 5.0), (1.0, 0.0)),
        ((1.0, 1.0), (-1.0, -1.0)),
    ];
    let origins: &[(f32, f32)] = &[
        (-1024.0, -768.0),
        (-8256.0, 1568.0),
        (0.0, 0.0),
        (123.45, -0.5),
        (-0.1, 7.03),
    ];
    let mut pbuf = Vec::with_capacity(180 * 12);
    for &(ox, oy) in origins {
        for kind in [WidgetKind::Unit, WidgetKind::Destructable, WidgetKind::Item] {
            for &(pos, vel) in pos_cases {
                let w = WidgetRecord::new(kind, 100.0, 0.0, 1000.0, 0.0, pos, vel);
                let (x, y, z) = w.get_pos(ox, oy);
                pbuf.extend_from_slice(&x.to_bits().to_le_bytes());
                pbuf.extend_from_slice(&y.to_bits().to_le_bytes());
                pbuf.extend_from_slice(&z.to_bits().to_le_bytes());
            }
        }
    }
    assert_eq!(
        sha256_hex(&pbuf),
        "174a54ed16f53d2fe226de6df91bef6c77658ac41653154191d9431949772a6f"
    );
}
