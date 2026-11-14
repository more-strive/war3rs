//! E-0231 世界初始化序模型场景向量（FUN_6f1c5bb0 十三段+尾四体转录验收）。
//!
//! 消费证据：docs/evidence/e0231.md 事实A+认领块（刀2）；编排体全文=E-0212 raw i
//! （out-20261112083545）；内层 46 体=e0231a raw。模块经 lib 正式面消费
//! （2026-11-14 运行时班起；此前 `#[path]` 双编译）。

use war3::worldstart;

use worldstart::{
    callee as ca, cgameui_face, clear_timer_fire_event, finalize_start, lazy_get_001c, GameObject,
    WorldStartHost,
};

/// 记录型 host：log=全序观测（c:<VA十六进制>/p:<进度>/h:<钩名>）。
#[derive(Default)]
struct RecHost {
    log: Vec<String>,
    gate_flag: bool,
    build: u32,
    campaign: Option<String>,
    world_init: bool,
    session_switch: bool,
    gate_0x104: bool,
    mapset_ready: bool,
    extras_pending: bool,
    jass_ok: bool,
    read_u32_vals: Vec<u32>,
    read_u32_idx: usize,
    loop_count: u32,
    probe_0210a0: bool,
    cgameui_present: bool,
    in_game_mode: bool,
    gfx_ok: bool,
    has_pending: bool,
    jass_seen: Option<(u32, bool)>,
}

impl RecHost {
    fn full() -> Self {
        RecHost {
            gate_flag: true,
            build: 0x17ab,
            world_init: true,
            session_switch: true,
            gate_0x104: true,
            mapset_ready: true,
            jass_ok: true,
            read_u32_vals: vec![1, 7],
            loop_count: 3,
            probe_0210a0: true,
            cgameui_present: true,
            in_game_mode: true,
            gfx_ok: true,
            has_pending: true,
            ..Default::default()
        }
    }
}

macro_rules! hook {
    ($self:expr, $name:expr) => {{
        $self.log.push(format!("h:{}", $name));
    }};
}

impl WorldStartHost for RecHost {
    fn call(&mut self, va: u32) {
        self.log.push(format!("c:{:x}", va));
    }
    fn progress(&mut self, value: f32) {
        self.log.push(format!("p:{:?}", value));
    }
    fn teardown_existing(&mut self, _game: &mut GameObject) {
        hook!(self, "teardown");
    }
    fn gate_flag(&mut self) -> bool {
        hook!(self, "gate_flag");
        self.gate_flag
    }
    fn get_build(&mut self) -> u32 {
        hook!(self, "build");
        self.build
    }
    fn current_map_path(&mut self) -> u32 {
        hook!(self, "map_path");
        0x1111_2222
    }
    fn campaign_name(&mut self) -> Option<String> {
        hook!(self, "campaign_name");
        self.campaign.clone()
    }
    fn world_init(&mut self) -> bool {
        hook!(self, "world_init");
        self.world_init
    }
    fn session_switch_reset(&mut self) -> bool {
        hook!(self, "session_switch");
        self.session_switch
    }
    fn gate_0x104(&mut self) -> bool {
        hook!(self, "gate_0x104");
        self.gate_0x104
    }
    fn mapset_ready(&mut self) -> bool {
        hook!(self, "mapset_ready");
        self.mapset_ready
    }
    fn extras_pending(&mut self) -> bool {
        hook!(self, "extras_pending");
        self.extras_pending
    }
    fn jass_arg(&mut self, extras_ok: bool) -> u32 {
        hook!(self, "jass_arg");
        u32::from(extras_ok)
    }
    fn jass_session(&mut self, arg: u32, extras_ok: bool) -> bool {
        hook!(self, "jass_session");
        self.jass_seen = Some((arg, extras_ok));
        self.jass_ok
    }
    fn read_byte(&mut self) -> u8 {
        hook!(self, "read_byte");
        0x5a
    }
    fn read_u32(&mut self) -> u32 {
        hook!(self, "read_u32");
        let v = *self.read_u32_vals.get(self.read_u32_idx).unwrap_or(&0);
        self.read_u32_idx += 1;
        v
    }
    fn loop_count(&mut self) -> u32 {
        self.loop_count
    }
    fn rate_idx_param(&mut self) -> u32 {
        2
    }
    fn probe_0210a0(&mut self) -> bool {
        hook!(self, "probe_0210a0");
        self.probe_0210a0
    }
    fn game_vt14(&mut self, _game: &mut GameObject) {
        hook!(self, "game_vt14");
    }
    fn game_obj34_vt10(&mut self, _game: &mut GameObject) {
        hook!(self, "obj34_vt10");
    }
    fn cgameui_present(&mut self) -> bool {
        self.cgameui_present
    }
    fn set_listener_dirty(&mut self) {
        hook!(self, "listener_dirty");
    }
    fn lga_sweep(&mut self) {
        hook!(self, "lga_sweep");
    }
    fn camera_clear_pan(&mut self) {
        hook!(self, "camera_clear_pan");
    }
    fn in_game_mode(&mut self) -> bool {
        self.in_game_mode
    }
    fn gfx_adapter_ok(&mut self) -> bool {
        self.gfx_ok
    }
    fn has_pending_result(&mut self) -> bool {
        self.has_pending
    }
}

fn c(s: &str) -> String {
    // "6f023e00" → "c:6f023e00"
    format!("c:{}", s)
}

/// T1 全链 happy path：全门真→true；全序与状态面逐项对合。
#[test]
fn t1_full_sequence() {
    let mut g = GameObject::default();
    let mut h = RecHost::full();
    let ok = worldstart::world_start(&mut g, &mut h, true, 0xaa, 0xbb).is_ok();
    assert!(ok);
    // 状态面
    assert!(g.exists);
    assert_eq!(g.build_0024, 0x17ab);
    assert_eq!(g.running_03e0, 1);
    assert_eq!(g.started_0324, 1);
    assert_eq!(g.flag_03dc, 1);
    assert_eq!(g.flag_03e4, 0);
    assert_eq!(g.timer_03e8, 0);
    assert_eq!(g.session.flags_0038, 0x80000);
    assert_eq!(g.session.flags_0034, 8);
    assert_eq!(h.jass_seen, Some((1, true)));
    // 全序（十三段+尾体逐项）
    let want: Vec<String> = [
        "p:0.01",
        "c:6f023e00",
        "c:6f024af0",
        "c:6f7e2e40",
        "c:6f1e9a50",
        "h:gate_flag",
        "h:build",
        "h:map_path",
        "c:6f051310",
        "h:campaign_name",
        "c:6f1cb4e0",
        "h:world_init",
        "c:6f76ee40",
        "c:6f632370",
        "c:6f68b420",
        "c:6f6aaac0",
        "c:6f706140",
        "c:6f76eee0",
        "c:6f68b6d0",
        "p:0.1",
        "c:6f691190",
        "c:6f68edb0",
        "c:6f632260",
        "h:session_switch",
        "c:6f35c420",
        "p:0.1",
        "h:game_vt14",
        "c:6f051310",
        "p:0.1",
        "h:gate_0x104",
        "c:6f1c6260",
        "p:0.25",
        "h:mapset_ready",
        "c:6f76f7c0",
        "c:6f1cccc0",
        "h:extras_pending",
        "h:jass_arg",
        "h:jass_session",
        "c:6f1c31a0",
        "c:6f21e5a0",
        "p:0.1",
        "c:6f89d040",
        "c:6f33a340",
        "c:6f34f3a0",
        "c:6f30d610",
        "c:6f186d60",
        "c:6f0308b0",
        "h:obj34_vt10",
        "h:read_byte",
        "c:6f1b8ab0",
        "h:read_u32", // 值 1≠0 → 无 F_6F356480
        "h:read_u32", // build>0x178a 第二读（值 7）
        "c:6f357ec0",
        "c:6f3558e0",
        "c:6f366e10",
        "c:6f39d7b0", // build>0x1783
        "c:6f30ea80",
        "c:6f35a220",
        "c:6f35a220",
        "c:6f35a220", // loop_count=3
        "c:6f30f6e0",
        "c:6f76f860",
        "c:6f34ebd0",
        "h:probe_0210a0",
        // 尾体 1 FUN_6f1cd100
        "p:0.0",
        "c:6f6a05c0",
        "c:6f030ab0",
        "p:0.0",
        "c:6f2537d0",
        "p:0.0",
        "c:6f030ed0",
        "p:0.0",
        "p:0.02",
        "c:6f34f3a0",
        "p:0.05",
        "p:0.0",
        "c:6f232390",
        "c:6f3618f0",
        "p:0.0",
        "c:6f364a40",
        "p:0.0",
        "c:6f233e90",
        "p:0.0",
        "c:6f36ffb0",
        "h:listener_dirty",
        "p:0.0",
        "p:0.05",
        "p:0.0",
        "p:0.0",
        "c:6f630f60",
        "h:lga_sweep",
        "c:6f0bd630",
        "c:6f1c96b0",
        "c:6f7e38c0",
        "c:6f34ebd0",
        "p:0.1",
        "c:6f34da20",
        "h:camera_clear_pan",
        "p:0.0",
        "c:6f356f30",
        "c:6f27cf10",
        "c:6f057510",
        "c:6f1c3330",
        "c:6f3c2890",
        // 尾体 2/3/4
        "c:6f1c1380",
        "c:6f268720",
        "c:6f266e10",
        "c:6f354fc0",
        "c:6f1bbf60",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    assert_eq!(h.log, want, "全序逐项（含尾体内层）");
    assert_eq!(ca::F_6F1C9460, 0x6f1c9460, "复位清扫回调 VA 在表");
}

/// T2 世界初始化失败：止步于 world_init 钩，false。
#[test]
fn t2_world_init_fail() {
    let mut g = GameObject::default();
    let mut h = RecHost {
        world_init: false,
        ..RecHost::full()
    };
    assert!(worldstart::world_start(&mut g, &mut h, true, 0, 0).is_err());
    assert_eq!(h.log.last().unwrap(), "h:world_init");
    assert!(!h.log.iter().any(|e| e == &c("6f76ee40")));
}

/// T3 会话门（gate_flag=false）：FUN_6f02fcf0 仍被调用（不可短路）但块被跳过。
#[test]
fn t3_session_gate_short_circuit_semantics() {
    let mut g = GameObject::default();
    let mut h = RecHost {
        gate_flag: false,
        ..RecHost::full()
    };
    assert!(worldstart::world_start(&mut g, &mut h, true, 0, 0).is_err());
    assert!(
        h.log.iter().any(|e| e == "h:session_switch"),
        "原版无条件调用后合取"
    );
    assert!(!h.log.iter().any(|e| e == "h:game_vt14"));
    assert_eq!(g.session.flags_0038, 0, "旗标写入被门挡");
}

/// T4 会话切换失败：同 T3 面。
#[test]
fn t4_session_switch_fail() {
    let mut g = GameObject::default();
    let mut h = RecHost {
        session_switch: false,
        ..RecHost::full()
    };
    assert!(worldstart::world_start(&mut g, &mut h, true, 0, 0).is_err());
    assert!(!h.log.iter().any(|e| e == &c("6f1c6260")));
}

/// T5 会话门 0x104 失败：旗标已写但 war3map/SHA-1/JASS 全不达。
#[test]
fn t5_gate_0x104_fail() {
    let mut g = GameObject::default();
    let mut h = RecHost {
        gate_0x104: false,
        ..RecHost::full()
    };
    assert!(worldstart::world_start(&mut g, &mut h, true, 0, 0).is_err());
    assert_eq!(g.session.flags_0038, 0x80000, "旗标写入先于该门");
    assert!(!h.log.iter().any(|e| e == "p:0.25"));
}

/// T6 JASS 合取语义：mapset 假+jass 真→false 且 jass_session 已调；旗标位参数传递。
#[test]
fn t6_jass_conjunction() {
    let mut g = GameObject::default();
    let mut h = RecHost {
        mapset_ready: false,
        ..RecHost::full()
    };
    assert!(worldstart::world_start(&mut g, &mut h, true, 0, 0).is_err());
    assert_eq!(h.jass_seen, Some((1, true)), "无条件调用后合取");
    assert!(!h.log.iter().any(|e| e == &c("6f89d040")));

    // extras 未清→jass_arg(0,false)
    let mut g2 = GameObject::default();
    let mut h2 = RecHost {
        extras_pending: true,
        ..RecHost::full()
    };
    assert!(worldstart::world_start(&mut g2, &mut h2, true, 0, 0).is_ok());
    assert_eq!(h2.jass_seen, Some((0, false)));
}

/// T7 build 分支与读段门：低 build 三门全关+读 0→F_6F356480；高 build 全开。
#[test]
fn t7_build_gates_and_reads() {
    let mut g = GameObject::default();
    let mut h = RecHost {
        build: 0x1000,
        read_u32_vals: vec![0],
        ..RecHost::full()
    };
    assert!(worldstart::world_start(&mut g, &mut h, true, 0, 0).is_ok());
    assert!(h.log.iter().any(|e| e == &c("6f356480")));
    assert!(!h.log.iter().any(|e| e == &c("6f1c31a0")));
    assert!(!h.log.iter().any(|e| e == &c("6f39d7b0")));
    assert_eq!(
        h.log.iter().filter(|e| *e == "h:read_u32").count(),
        1,
        "build≤0x178a 只有一次 u32 读"
    );

    // 边界恰等于门槛：>0x17aa 严格大于。
    let mut g2 = GameObject::default();
    let mut h2 = RecHost {
        build: 0x17aa,
        ..RecHost::full()
    };
    assert!(worldstart::world_start(&mut g2, &mut h2, true, 0, 0).is_ok());
    assert!(!h2.log.iter().any(|e| e == &c("6f1c31a0")));
}

/// T8 战役支与拆除门。
#[test]
fn t8_campaign_and_teardown() {
    let mut g = GameObject::default();
    g.exists = true;
    let mut h = RecHost {
        campaign: Some("Human01".into()),
        ..RecHost::full()
    };
    assert!(worldstart::world_start(&mut g, &mut h, true, 0, 0).is_ok());
    let i_teardown = h.log.iter().position(|e| e == "h:teardown").unwrap();
    assert_eq!(i_teardown, 1, "进度 0.01 后即拆除");
    let want_set = [
        "c:6f1bb290",
        "c:6f76dd60",
        "c:6f214220",
        "c:6f20e230",
        "c:6f229da0",
        "c:6f1bbd70",
    ];
    let seq: Vec<&String> = h
        .log
        .iter()
        .filter(|e| want_set.contains(&e.as_str()))
        .collect();
    assert_eq!(
        seq,
        vec![
            &c("6f1bb290"),
            &c("6f76dd60"),
            &c("6f214220"),
            &c("6f20e230"),
            &c("6f229da0"),
            &c("6f1bbd70")
        ]
    );
}

/// T9 惰建 getter 与尾体独立面。
#[test]
fn t9_tails() {
    let mut g = GameObject::default();
    let mut h = RecHost::full();
    assert_eq!(lazy_get_001c(&mut g, &mut h), 0);
    assert!(h.log.iter().any(|e| e == &c("6f1c1380")));
    g.field_001c = 5;
    h.log.clear();
    assert_eq!(lazy_get_001c(&mut g, &mut h), 5);
    assert!(h.log.is_empty(), "已建不再构造");

    g.timer_03e8 = 77;
    h.log.clear();
    clear_timer_fire_event(&mut g, &mut h);
    assert_eq!(g.timer_03e8, 0);
    assert_eq!(h.log, vec![c("6f266e10")]);

    h.log.clear();
    cgameui_face(&g, &mut h);
    assert_eq!(h.log, vec![c("6f354fc0")]);
    h.cgameui_present = false;
    h.log.clear();
    cgameui_face(&g, &mut h);
    assert!(h.log.is_empty());

    // finalize 门面：in_game/gfx/pending 三门关。
    let mut g2 = GameObject::default();
    let mut h2 = RecHost {
        in_game_mode: false,
        gfx_ok: false,
        has_pending: false,
        ..RecHost::full()
    };
    finalize_start(&mut g2, &mut h2);
    assert_eq!(g2.started_0324, 1);
    assert_eq!(g2.flag_03dc, 1);
    assert_eq!(g2.flag_03e4, 0);
    assert!(!h2.log.iter().any(|e| e == &c("6f356f30")));
    assert!(!h2.log.iter().any(|e| e == &c("6f057510")));
    assert!(!h2.log.iter().any(|e| e == &c("6f3c2890")));
}

/// T10 常量锚（callee 表与进度位形）。
#[test]
fn t10_constants() {
    assert_eq!(ca::F_6F76E960, 0x6f76e960);
    assert_eq!(ca::F_6F7E3200, 0x6f7e3200);
    assert_eq!(ca::F_6F2698B0, 0x6f2698b0);
    assert_eq!(ca::F_6F269860, 0x6f269860);
    assert_eq!(ca::F_6F1CCCC0, 0x6f1cccc0);
    assert_eq!(ca::F_6F266E10, 0x6f266e10);
    assert_eq!(worldstart::WORLD_START_FLAG, 0x80000);
    assert_eq!(worldstart::progress::P0_25.to_bits(), 0x3E80_0000);
    assert_eq!(worldstart::progress::P0_02.to_bits(), 0x3CA3_D70A);
    assert_eq!(worldstart::build_gate::POST_17AA, 0x17aa);
}
