//! E-0250 增补六「落码契约」C18..C21 验收（B6 写码窗，2026-12-01；纯消费零新
//! 取证）。
//!
//! 期望值一律机械解析自在库产物 `evidence/summaries/e0250h-walk-emu.txt`
//! （unicorn 跑 Game.dll 真实字节的三场景逐帧位型；输出 sha256
//! `ae483f7e…deb1`），不手算不手抄：
//!
//! - **V-WK-01 直线**：帧 0..8／99..109（产物所列行）逐帧对拍世界坐标／速度／
//!   基点／记录 spd·hdg·fl 位型——记录速度 **逐位相等**，世界位置 ≤0.0503、速度
//!   向量 ≤0.0355、朝向 ≤0.0060 rad（C19）；到点帧 103、停止位型
//!   `c5f2b667/44c3ffbc`、记录旗 `00010000`；帧 104 簇清空、此后冻结。
//! - **V-WK-02 原地转向**：帧 0..10；记录速度逐位；容差 位置 ≤0.1000／速度
//!   ≤0.0090／朝向 ≤0.0015。
//! - **V-WK-03 速度渐升**：帧 0..13；前 6 帧记录速度位型逐位
//!   （`3f800000,3ffffffb,403ffffb,407ffff2,409ffffb,40be0000`）；容差 位置
//!   ≤0.0123／速度 ≤0.0291／朝向 ≤0.0051／速度标量 ≤3e-6。
//! - **V-WK-04 角度族钉值**：产物「角度原语」节四行——在库 `angle_of`（E-0250
//!   增补四 C3）对 R39 引擎钉值逐位；`fold_angle` 黑盒四值。
//! - **V-WK-05 读穿（C20）**：直线行世界坐标位型（证据档 C20 验收口径）。
//! - **V-WK-06 不挂再施加（C21）**：行走链两源文件零引用弹道核施加族符号。
//! - **V-WK-07 到点判定边界**（`FUN_6f11b060` asm：`|diff| ≤ [0x6fb593cc]`）。
//!
//! 适用范围：单成员簇、路径层退化（瞄点＝下单目标，C23 接口）；多成员簇、记录旗
//! 0x200000 支、航点切换帧不在向量内（e0250.md 增补六未决项）。

use std::collections::BTreeMap;

use war3::world_runtime::motion_angle::{angle_of, PI, TWO_PI};
use war3::world_runtime::motion_mapdomain::MapDomainRect;
use war3::world_runtime::motion_walk::{
    arrive_check, fold_angle, UnitWalkRuntime, WalkProvider, WalkRecord,
};

const PRODUCT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0250h-walk-emu.txt"
);

/// 产物一行（帧表）。
#[derive(Debug, Clone, Copy, PartialEq)]
struct Row {
    frame: u32,
    carry: u32,
    fno: u32,
    world: [u32; 2],
    vel: [u32; 2],
    base: [u32; 2],
    spd: u32,
    hdg: u32,
    flags: u32,
    a: u32,
    b: u32,
}

/// 一个场景（产物逐帧行＋到点行＋参考模型对拍行）。
#[derive(Debug, Clone)]
struct Scenario {
    name: String,
    /// 场景头：初始朝向（`0`／`π`）。
    facing_pi: bool,
    /// 场景头：每帧速度增量（`缺省=cap` 或数值）。
    accel: Option<f32>,
    /// P 行五位型：cap／accel／半径／最大转向／角度门。
    p_cells: [u32; 5],
    rows: Vec<Row>,
    /// 「到点帧＝N：世界 (…) 位型 (w x)；记录旗 F；下一帧簇清空＝是」。
    arrive: Option<(u32, [u32; 2], u32, bool)>,
    /// 参考模型对拍行：位置／速度向量／朝向／速度标量最大偏差与逐位帧数。
    dev: Option<[f64; 4]>,
    bit_frames: Option<(usize, usize)>,
}

fn hex(s: &str) -> u32 {
    u32::from_str_radix(s, 16).unwrap_or_else(|e| panic!("hex({s:?}): {e}"))
}

fn num(s: &str) -> f64 {
    s.parse().unwrap_or_else(|e| panic!("num({s:?}): {e}"))
}

/// 解析产物：合成输入行与三场景。
fn parse_product() -> (Agile, Vec<Scenario>) {
    let text = std::fs::read_to_string(PRODUCT).expect("e0250h-walk-emu.txt 在仓");
    assert!(
        text.contains(
            "Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
        ),
        "产物目标哈希行"
    );
    let mut agile = None;
    let mut scen: Vec<Scenario> = Vec::new();
    let mut cur: Option<Scenario> = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("合成输入：") {
            // Agile=(-12544.0, -6400.0, 12032.0, 5888.0) [Agile+0x80]=522 起点(世界)=(-8256.0, 1568.0) 目标(世界)=(-7744.0, 1568.0) 速度=190 dt=0.025
            let paren = |key: &str| -> [f64; 2] {
                let i = rest.find(key).unwrap();
                let a = rest[i + key.len()..].find('(').unwrap() + i + key.len();
                let b = rest[a..].find(')').unwrap() + a;
                let mut it = rest[a + 1..b].split(',').map(|s| num(s.trim()));
                [it.next().unwrap(), it.next().unwrap()]
            };
            let scalar = |key: &str| -> f64 {
                let i = rest.find(key).unwrap() + key.len();
                let end = rest[i..]
                    .find(|c: char| c == ' ' || c == '=')
                    .map(|e| e + i)
                    .unwrap_or(rest.len());
                num(rest[i..end].trim())
            };
            let rect = rest.find("Agile=(").map(|i| {
                let a = i + "Agile=".len();
                let b = rest[a..].find(')').unwrap() + a;
                let mut it = rest[a + 1..b].split(',').map(|s| num(s.trim()));
                [
                    it.next().unwrap(),
                    it.next().unwrap(),
                    it.next().unwrap(),
                    it.next().unwrap(),
                ]
            });
            if let Some(r) = rect {
                agile = Some(Agile {
                    rect: [r[0] as f32, r[1] as f32, r[2] as f32, r[3] as f32],
                    speed_cap: scalar("[Agile+0x80]=") as f32,
                    start: [
                        paren("起点(世界)=")[0] as f32,
                        paren("起点(世界)=")[1] as f32,
                    ],
                    target: [
                        paren("目标(世界)=")[0] as f32,
                        paren("目标(世界)=")[1] as f32,
                    ],
                    speed: scalar(" 速度=") as f32,
                    dt: scalar(" dt=") as f32,
                });
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("==== 场景 ") {
            // straight（帧数 110；初始朝向 0；每帧速度增量 缺省=cap） ====
            let name = rest[..rest.find("（").unwrap()].to_string();
            let facing_pi = rest.contains("初始朝向 π");
            let accel = if rest.contains("每帧速度增量 缺省=cap") {
                None
            } else {
                let i = rest.find("每帧速度增量 ").unwrap() + "每帧速度增量 ".len();
                let tok: String = rest[i..]
                    .chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
                    .collect();
                Some(num(&tok) as f32)
            };
            if let Some(prev) = cur.take() {
                scen.push(prev);
            }
            cur = Some(Scenario {
                name,
                facing_pi,
                accel,
                p_cells: [0; 5],
                rows: Vec::new(),
                arrive: None,
                dev: None,
                bit_frames: None,
            });
            continue;
        }
        let Some(sc) = cur.as_mut() else {
            continue;
        };
        if let Some(rest) = line.strip_prefix("P: cap[P+0x88]=") {
            // 40be0000 accel[P+0xb4]=40be0000 半径[P+0xb0]=3f4ccccd 最大转向[P+0xb8]=3ecccccd 角度门[P+0xbc]=3f99999a
            let toks: Vec<&str> = rest.split_whitespace().collect();
            let mut cells = [0u32; 5];
            for (k, t) in toks.iter().enumerate() {
                let v = t.rsplit('=').next().unwrap();
                cells[k] = hex(v);
            }
            sc.p_cells = cells;
            continue;
        }
        if let Some(rest) = line.strip_prefix("到点帧＝") {
            // 103：世界 (-7766.80029, 1567.99170) 位型 (c5f2b667, 44c3ffbc)；记录旗 00010000；下一帧簇清空＝是
            let fr: u32 = num(rest[..rest.find('：').unwrap()].trim()) as u32;
            let bi = rest.find("位型 (").unwrap() + "位型 (".len();
            let be = rest[bi..].find(')').unwrap() + bi;
            let w: Vec<u32> = rest[bi..be].split(',').map(|s| hex(s.trim())).collect();
            let fl = rest[rest.find("记录旗 ").unwrap() + "记录旗 ".len()..]
                .chars()
                .skip_while(|c| c.is_whitespace())
                .take_while(|c| c.is_ascii_hexdigit())
                .collect::<String>();
            let fl = hex(&fl);
            assert!(fl != 0, "记录旗须非零：{line}");
            let cleared = rest.contains("下一帧簇清空＝是");
            sc.arrive = Some((fr, [w[0], w[1]], fl, cleared));
            continue;
        }
        if let Some(rest) = line.strip_prefix("参考模型对拍（") {
            // 104 帧）：最大偏差 世界位置 0.05029、速度 0.03550、朝向 0.00598 rad、速度标量 0.000000；速度位型逐位相等帧数 104/104
            let n: usize = num(rest[..rest.find(" 帧").unwrap()].trim()) as usize;
            let pick = |key: &str| -> f64 {
                let i = rest.find(key).unwrap() + key.len();
                let end = rest[i..]
                    .find(|c: char| !char::is_ascii_digit(&c) && c != '.')
                    .unwrap()
                    + i;
                num(&rest[i..end])
            };
            let pos = pick("世界位置 ");
            let vel = pick("速度 ");
            let hdg = pick("朝向 ");
            let spdv = pick("速度标量 ");
            let bi = rest.find("逐位相等帧数 ").unwrap() + "逐位相等帧数 ".len();
            let mut it = rest[bi..].split_whitespace().next().unwrap().split('/');
            let nb: usize = it.next().unwrap().parse().unwrap();
            sc.dev = Some([pos, vel, hdg, spdv]);
            sc.bit_frames = Some((nb, n));
            continue;
        }
        if line.starts_with("调用计数：") {
            continue;
        }
        //   0 | 3ccccccd 1 |  -8256.00000   1568.00000 (c6010000 44c40000) |    5.937500   -0.000000 (40bdffff 80000000) | 43060000 43790000 | 40be0000 00000000 00000000 | 0 1
        let parts: Vec<&str> = line.split('|').map(str::trim).collect();
        if parts.len() == 7 && parts[0].chars().all(|c| c.is_ascii_digit()) && !parts[0].is_empty()
        {
            let frame: u32 = parts[0].parse().unwrap();
            let head: Vec<&str> = parts[1].split_whitespace().collect();
            let bits_of = |s: &str| -> [u32; 2] {
                let a = s.find('(').unwrap() + 1;
                let b = s.find(')').unwrap();
                let mut it = s[a..b].split_whitespace();
                [hex(it.next().unwrap()), hex(it.next().unwrap())]
            };
            let world = bits_of(parts[2]);
            let vel = bits_of(parts[3]);
            let base_t: Vec<&str> = parts[4].split_whitespace().collect();
            let rec_t: Vec<&str> = parts[5].split_whitespace().collect();
            let ab: Vec<&str> = parts[6].split_whitespace().collect();
            sc.rows.push(Row {
                frame,
                carry: hex(head[0]),
                fno: head[1].parse().unwrap(),
                world,
                vel,
                base: [hex(base_t[0]), hex(base_t[1])],
                spd: hex(rec_t[0]),
                hdg: hex(rec_t[1]),
                flags: hex(rec_t[2]),
                a: ab[0].parse().unwrap(),
                b: ab[1].parse().unwrap(),
            });
        }
    }
    if let Some(last) = cur.take() {
        scen.push(last);
    }
    (agile.expect("合成输入行"), scen)
}

/// 合成输入（产物头行）。
#[derive(Debug, Clone, Copy, PartialEq)]
struct Agile {
    rect: [f32; 4],
    speed_cap: f32,
    start: [f32; 2],
    target: [f32; 2],
    speed: f32,
    dt: f32,
}

fn f(bits: u32) -> f32 {
    f32::from_bits(bits)
}

fn bits(v: f32) -> u32 {
    v.to_bits()
}

/// 按执行台探针 `place_and_order` 的同序装配一个场景（R39 合成输入）：设速度
/// （SmartPosition vt+0x18：cap=accel=min(speed,[Agile+0x80])÷32）→复位站→
/// （合成输入）初始朝向→下单（单成员簇；半径保持 CPoPosCl 复位缺省）→（渐升
/// 场景）改写每帧增量。
fn open_scenario(ag: &Agile, sc: &Scenario) -> UnitWalkRuntime {
    let mut walk = UnitWalkRuntime::new();
    walk.set_map_domain(MapDomainRect {
        x_min: ag.rect[0],
        y_min: ag.rect[1],
        x_max: ag.rect[2],
        y_max: ag.rect[3],
    });
    walk.set_speed_cap(Some(ag.speed_cap));
    walk.attach(1, ag.start);
    assert_eq!(
        walk.position_world(1),
        Some(ag.start),
        "挂接位往返＝放置位（C12 P2W(W2P(w))==w）"
    );
    walk.set_unit_speed(1, ag.speed);
    walk.reset_station(1);
    if sc.facing_pi {
        walk.set_facing(1, PI);
    }
    assert!(walk.issue_move(1, ag.target), "下单受理");
    if let Some(a) = sc.accel {
        walk.set_accel(1, a);
    }
    let p = walk.provider_of(1).unwrap();
    assert_eq!(
        [
            bits(p.cap()),
            bits(p.accel),
            bits(p.radius),
            bits(p.maxturn),
            bits(p.gate)
        ],
        sc.p_cells,
        "{}：provider 五字段＝产物 P 行",
        sc.name
    );
    walk
}

/// 走一帧并取读数（与产物帧表同列）。
struct Obs {
    world: [u32; 2],
    vel: [u32; 2],
    base: [u32; 2],
    spd: u32,
    hdg: u32,
    flags: u32,
    cluster: bool,
}

fn observe(walk: &mut UnitWalkRuntime, ag: &Agile) -> Obs {
    walk.advance(ag.dt);
    let p = walk.provider_of(1).unwrap();
    let (rec, present) = match walk.record_of(1) {
        Some(r) => (Some((bits(r.spd), bits(r.hdg), r.flags)), true),
        None => (None, false),
    };
    Obs {
        world: [
            bits(walk.position_world(1).unwrap()[0]),
            bits(walk.position_world(1).unwrap()[1]),
        ],
        vel: [bits(p.vel()[0]), bits(p.vel()[1])],
        base: [bits(p.base()[0]), bits(p.base()[1])],
        spd: rec.map_or(0, |r| r.0),
        hdg: rec.map_or(bits(p.facing), |r| r.1),
        flags: rec.map_or(0, |r| r.2),
        cluster: present,
    }
}

fn wrap(a: f32) -> f32 {
    if a > PI {
        a - TWO_PI
    } else if a < -PI {
        a + TWO_PI
    } else {
        a
    }
}

fn max_abs(d: &[f32]) -> f32 {
    d.iter().fold(0.0f32, |m, v| m.max(v.abs()))
}

/// 一个场景的逐帧对拍（产物所列行）：记录速度位型逐位＋容差；返回逐位相等的
/// 世界坐标／速度向量／基点／朝向帧数（观察用，`--nocapture` 打印）。
fn check_scenario(ag: &Agile, sc: &Scenario, speed_bit_frames: usize) -> [usize; 4] {
    let mut walk = open_scenario(ag, sc);
    assert_eq!(sc.rows.first().unwrap().frame, 0);
    let dev = sc.dev.expect("参考模型对拍行");
    let (tol_pos, tol_vel, tol_hdg) = {
        // 容差＝产物参考模型的最大偏差上取到打印精度（C19 所列分场景）。
        let up = |v: f64, step: f64| ((v + step * 0.5) / step).floor() * step;
        (
            up(dev[0], 0.0001) as f32,
            up(dev[1], 0.0001) as f32,
            up(dev[2], 0.0001) as f32,
        )
    };
    let mut dpos = Vec::new();
    let mut dvel = Vec::new();
    let mut dhdg = Vec::new();
    let mut exact = [0usize; 4];
    let mut n_speed_exact = 0usize;
    let mut last_printed = 0u32;
    let mut prev_vel = [0u32; 2];
    let mut live_rows = 0usize;
    for (k, row) in sc.rows.iter().enumerate() {
        if row.frame != last_printed + if k == 0 { 0 } else { 1 } {
            // 产物只列部分帧（直线：0..8、99..109）：步到该帧。
            while walk.frame() < row.frame {
                walk.advance(ag.dt);
            }
        }
        let o = observe(&mut walk, ag);
        last_printed = row.frame;
        // 诊断（捕获失败时随 panic 打印）：前三行的两侧读数与 provider 内部量；
        // 朝向位型不等的行单列（朝向由上一帧速度向量经角度原语得出）。
        if k < 3 {
            let p = walk.provider_of(1).unwrap();
            eprintln!(
                "{} 帧 {}：我方 world={:08x?} vel={:08x?} base={:08x?} spd={:08x} hdg={:08x} fl={:08x} | 引擎 world={:08x?} vel={:08x?} base={:08x?} spd={:08x} hdg={:08x} | cap={:08x} accel={:08x} c0={:08x}",
                sc.name, row.frame, o.world, o.vel, o.base, o.spd, o.hdg, o.flags,
                row.world, row.vel, row.base, row.spd, row.hdg,
                bits(p.cap()), bits(p.accel), bits(p.speed_c0)
            );
        }
        // 朝向：记录在簇里；簇已清空的行（到点后一帧起）产物读的是已释放记录的
        // 残留值，不比——我方以 provider 朝向代报。
        let live = o.cluster;
        if live {
            dhdg.push(wrap(f(o.hdg) - f(row.hdg)));
            if o.hdg != row.hdg {
                eprintln!(
                    "{} 帧 {}：朝向位型不等 我方 hdg={:08x}（{}） 引擎 hdg={:08x}（{}）；上一帧 vel={:08x?}",
                    sc.name, row.frame, o.hdg, f(o.hdg), row.hdg, f(row.hdg), prev_vel
                );
            }
        }
        exact[3] += (live && o.hdg == row.hdg) as usize;
        live_rows += live as usize;
        prev_vel = o.vel;
        assert_eq!(walk.frame(), row.frame + 1, "帧计数＝帧号");
        assert_eq!(
            walk.now(),
            f(row.carry),
            "{} 帧 {} 时钟 carry",
            sc.name,
            row.frame
        );
        // 记录速度位型逐位（C19 验收口径）。
        if (k as usize) < speed_bit_frames {
            assert_eq!(o.spd, row.spd, "{} 帧 {}：记录速度位型", sc.name, row.frame);
        }
        n_speed_exact += (o.spd == row.spd) as usize;
        // 容差（C19）：世界位置／速度向量／朝向。
        let wp = [f(o.world[0]), f(o.world[1])];
        let wq = [f(row.world[0]), f(row.world[1])];
        dpos.push(wp[0] - wq[0]);
        dpos.push(wp[1] - wq[1]);
        dvel.push(f(o.vel[0]) - f(row.vel[0]));
        dvel.push(f(o.vel[1]) - f(row.vel[1]));
        // 位型吻合度（观察）。
        exact[0] += (o.world == row.world) as usize;
        exact[1] += (o.vel == row.vel) as usize;
        exact[2] += (o.base == row.base) as usize;
    }
    let dp = max_abs(&dpos);
    let dv = max_abs(&dvel);
    let dh = max_abs(&dhdg);
    eprintln!(
        "{}：{} 行 记录速度位型逐位 {}/{}；位型吻合 世界{} 速度{} 基点{} 朝向{}/{}（活跃记录行）；最大偏差 位置{:.5} 速度{:.5} 朝向{:.5}",
        sc.name,
        sc.rows.len(),
        n_speed_exact,
        sc.rows.len(),
        exact[0],
        exact[1],
        exact[2],
        exact[3],
        live_rows,
        dp,
        dv,
        dh
    );
    assert!(
        dp <= tol_pos,
        "{}：世界位置偏差 {dp:.5} > {tol_pos:.4}",
        sc.name
    );
    assert!(
        dv <= tol_vel,
        "{}：速度向量偏差 {dv:.5} > {tol_vel:.4}",
        sc.name
    );
    assert!(
        dh <= tol_hdg,
        "{}：朝向偏差 {dh:.5} > {tol_hdg:.4}",
        sc.name
    );
    exact
}

fn scenario<'a>(scen: &'a [Scenario], name: &str) -> &'a Scenario {
    scen.iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("场景 {name}"))
}

// ===== V-WK-01：直线 =====

/// C19 直线：每帧 +4.75、到点帧 103、停止位型 `c5f2b667/44c3ffbc`、记录旗
/// `00010000`、帧 104 簇清空、此后冻结；记录速度位型逐位、三角依赖量在 C19
/// 容差内。
#[test]
fn straight_line_walk_matches_engine_bytes() {
    let (ag, scen) = parse_product();
    let sc = scenario(&scen, "straight");
    assert_eq!(sc.rows.len(), 20, "产物直线行数（0..8＋99..109）");
    let exact = check_scenario(&ag, sc, 104);
    let (fr, world, flags, cleared) = sc.arrive.expect("直线有到点行");
    assert_eq!(fr, 103);
    assert_eq!(world, [0xc5f2_b667, 0x44c3_ffbc]);
    assert_eq!(flags, 0x0001_0000);
    assert!(cleared);
    // `exact`（世界／速度／基点／朝向位型吻合帧数）只作观察（上方 `--nocapture`
    // 打印）——逐位相等按任务书红线只在记录速度位型上主张；世界坐标位型的
    // 断言在 V-WK-05（证据档 C20 的明文验收）。
    let _ = exact;
}

// ===== V-WK-02：原地转向 =====

/// C19 原地转向（初始朝向 π）：帧 0..4 速度 0、朝向每帧 −0.4；帧 5 起步。
#[test]
fn turn_in_place_matches_engine_bytes() {
    let (ag, scen) = parse_product();
    let sc = scenario(&scen, "facing");
    assert_eq!(sc.rows.len(), 11);
    let exact = check_scenario(&ag, sc, 30);
    // 帧 0..4：速度位型 0；朝向每帧 −0.4（容差 2e-6＝探针自检口径）。
    for row in &sc.rows[1..5] {
        assert_eq!(row.vel, [0, 0], "帧 {}：速度 0", row.frame);
        let prev = &sc.rows[(row.frame - 1) as usize];
        assert!(
            (wrap(f(row.hdg) - f(prev.hdg)) + 0.4).abs() < 2e-6,
            "帧 {}：朝向每帧 −0.4",
            row.frame
        );
    }
    assert_eq!(sc.rows[0].vel, [0, 0]);
    // 帧 5：速度位型 408c1ad2/40805683、朝向 3f3dd8fd。
    assert_eq!(sc.rows[5].vel, [0x408c_1ad2, 0x4080_5683]);
    assert_eq!(sc.rows[5].hdg, 0x3f3d_d8fd);
    let _ = exact; // 观察（位型吻合帧数）——不作逐位主张。
}

// ===== V-WK-03：速度渐升 =====

/// C19 速度渐升（每帧增量 1.0）：记录速度位型 `3f800000,3ffffffb,403ffffb,
/// 407ffff2,409ffffb,40be0000`（第 5 帧触上限）；世界 x 序列。
#[test]
fn speed_ramp_matches_engine_bytes() {
    let (ag, scen) = parse_product();
    let sc = scenario(&scen, "ramp");
    assert_eq!(sc.accel, Some(1.0));
    assert_eq!(sc.p_cells[1], 0x3f80_0000, "accel[P+0xb4]＝1.0");
    assert_eq!(sc.rows.len(), 14);
    check_scenario(&ag, sc, 6);
    for (k, want) in [
        0x3f80_0000u32,
        0x3fff_fffb,
        0x403f_fffb,
        0x407f_fff2,
        0x409f_fffb,
        0x40be_0000,
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(sc.rows[k].spd, want, "渐升帧 {k} 记录速度位型（产物）");
    }
    let xs: Vec<f32> = sc.rows[..6].iter().map(|r| f(r.world[0])).collect();
    assert_eq!(xs[0], -8256.0);
    assert!((xs[1] - -8255.20020).abs() < 1e-4 && (xs[5] - -8244.00098).abs() < 1e-4);
}

// ===== V-WK-04：角度族钉值 =====

/// 产物「角度原语」节四行：在库 `angle_of`（FUN_6f1b6f70＋acos 核 FUN_6f052db0，
/// 增补四 C3/C4）对 R39 引擎真字节输出逐位——轴对齐向量配略大的软开方模长输出
/// 非零角（直线行走朝向抖动的来源）；`fold_angle`（FUN_6f11fe70）黑盒四值。
#[test]
fn angle_primitives_match_engine_pins() {
    let text = std::fs::read_to_string(PRODUCT).unwrap();
    let mut pins = Vec::new();
    for line in text.lines() {
        // 417da010 00000000 | 417da0f7 (15.851798) | 3bacabda (0.005270) | 0.005272
        let parts: Vec<&str> = line.split('|').map(str::trim).collect();
        if parts.len() == 4 && parts[0].len() == 17 && parts[0].as_bytes()[8] == b' ' {
            let mut v = parts[0].split_whitespace();
            let vx = hex(v.next().unwrap());
            let vy = hex(v.next().unwrap());
            let mag = hex(parts[1].split_whitespace().next().unwrap());
            let out = hex(parts[2].split_whitespace().next().unwrap());
            pins.push((vx, vy, mag, out));
        }
    }
    assert_eq!(pins.len(), 4, "产物角度原语四行");
    for (vx, vy, mag, out) in pins {
        assert_eq!(
            bits(angle_of(f(vx), f(vy), f(mag), 0.0)),
            out,
            "angle_of vec=({vx:08x},{vy:08x}) mag={mag:08x}"
        );
    }
    // fold(x−y)：|d|≤π 原值、d>π 减 2π、d<−π 加 2π（只折一次，±π 不动）。
    let ep = |x: f32, y: f32| fold_angle(x, y);
    assert_eq!(ep(PI, 0.0), PI, "fold(π)=π");
    assert_eq!(ep(-PI, 0.0), -PI, "fold(−π)=−π");
    assert!(
        (ep(6.0, 0.0) - -0.28319).abs() < 1e-4,
        "fold(6)={}",
        ep(6.0, 0.0)
    );
    assert!(
        (ep(12.0, 0.0) - 5.71681).abs() < 1e-4,
        "fold(12)={}",
        ep(12.0, 0.0)
    );
    // 实参角色（asm）：栈参＝x、edx＝y，结果 fold(x−y)。
    assert_eq!(ep(0.0, 0.5), -0.5);
    assert_eq!(ep(0.5, 0.0), 0.5);
    // d>π 减 2π／d<−π 加 2π：只折一次；减法走截断式软减（与 IEEE 差 ≤1 ulp，
    // 容差 1e-5）。
    assert!((ep(PI + 1.0, 0.0) - (-PI + 1.0)).abs() < 1e-5, "d>π：减 2π");
    assert!(
        (ep(-PI - 1.0, 0.0) - (PI - 1.0)).abs() < 1e-5,
        "d<−π：加 2π"
    );
    // 只折一次：4π−0.5 的 fold 仍是 >π 的值（不再折第二轮）。
    let big = ep(4.0 * PI - 0.5, 0.0);
    assert!((big - (2.0 * PI - 0.5)).abs() < 1e-4, "fold(4π−0.5)={big}");
}

// ===== V-WK-05：读穿（C20）=====

/// C20：读穿函数＝`provider_to_world(pos(now))`；直线行世界坐标位型（证据档
/// C20 验收口径）＋到点后冻结在停止位型。
#[test]
fn read_through_world_bits_straight_rows() {
    let (ag, scen) = parse_product();
    let sc = scenario(&scen, "straight");
    let mut walk = open_scenario(&ag, sc);
    let by_frame: BTreeMap<u32, &Row> = sc.rows.iter().map(|r| (r.frame, r)).collect();
    for fr in 0..=109u32 {
        let o = observe(&mut walk, &ag);
        if let Some(row) = by_frame.get(&fr) {
            assert_eq!(o.world, row.world, "帧 {fr}：读穿世界坐标位型");
        }
        if fr >= 104 {
            let (_, world, _, _) = sc.arrive.unwrap();
            assert_eq!(o.world, world, "帧 {fr}：到点后冻结");
            assert_eq!(o.vel, [0, 0], "帧 {fr}：速度 0");
            assert!(!o.cluster, "帧 {fr}：簇已清空");
        }
        if fr == 103 {
            assert!(o.cluster, "到点帧簇仍在（下一帧清）");
            assert_eq!(o.flags, 0x0001_0000);
            assert_eq!(o.spd, 0, "到点帧记录速度 0");
        }
    }
}

// ===== V-WK-06：不挂再施加（C21）=====

/// C21：单位行走的实现零再施加——两源文件零引用弹道核的施加／再施加族
/// （`apply_step`／`deferred_step`／`vt48_dispatch`／再施加核与发射分派体的
/// 地址锚／`re_arm`）。
#[test]
fn walk_chain_source_has_no_reapply_family() {
    for file in [
        "crates/war3/src/world_runtime/motion_walk.rs",
        "crates/war3/src/world_runtime/motion_walk_step.rs",
    ] {
        let path = format!("{}/../../{file}", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{file}: {e}"));
        for banned in [
            "apply_step(",
            "deferred_step(",
            "vt48_dispatch(",
            "FN_DUE_CALLBACK",
            "FN_DEFERRED_BODY",
            "FN_MOTION_DISPATCH",
            "FN_DELAY_LOADER",
            "6f6b_6700",
            "6f77_3bf0",
            "re_arm(",
        ] {
            assert!(
                !text.contains(banned),
                "{file} 引用了弹道核施加族符号 `{banned}`（C21：单位行走不得挂再施加）"
            );
        }
    }
}

// ===== V-WK-07：到点判定边界 =====

fn provider_at(x: f32, y: f32) -> WalkProvider {
    let mut walk = UnitWalkRuntime::new();
    walk.set_map_domain(MapDomainRect {
        x_min: -12544.0,
        y_min: -6400.0,
        x_max: 12032.0,
        y_max: 5888.0,
    });
    walk.attach(1, [x, y]);
    walk.set_unit_speed(1, 190.0);
    walk.provider_of(1).unwrap().clone()
}

/// `FUN_6f11b060`：未入半径→(0, in_radius=0)；入半径且 `|diff| ≤ [0x6fb593cc]`
/// （盘面 0x2）→返 1；入半径但朝向差 >0.2→返 0 且 in_radius=1（停止但继续
/// 转向）；`[P+0xda]` bit0→恒入半径。
#[test]
fn arrive_check_threshold_and_radius() {
    // aim 在正东 0.5（provider 域）处：半径 0.8 ⇒ 入半径；朝向 0（对齐）⇒ 返 1。
    let p = provider_at(-12544.0 + 32.0 * 100.0, -6400.0 + 32.0 * 200.0);
    let aim = [p.base()[0] + 0.5, p.base()[1]];
    let (r, in_radius, diff) = arrive_check(&p, p.base(), 0.0, aim);
    assert!(
        r && in_radius,
        "入半径且对齐：r={r} in={in_radius} diff={diff}"
    );
    assert!(diff.abs() < 1e-5);
    // 朝向差 0.25 > 0.2：入半径、不判到达。
    let (r, in_radius, diff) = arrive_check(&p, p.base(), 0.25, aim);
    assert!(
        !r && in_radius,
        "入半径未对齐：r={r} in={in_radius} diff={diff}"
    );
    assert!(diff.abs() > 0.24 && diff.abs() < 0.26, "diff={diff}");
    // 朝向差 0.15 < 0.2：判到达。
    let (r, in_radius, _) = arrive_check(&p, p.base(), 0.15, aim);
    assert!(r && in_radius);
    // 阈值恰为 0.2 的位型（盘面 [6fb593cc]=3e4ccccd）：0.2 → 判到达（`jb` 不跳）。
    let (r, _, _) = arrive_check(&p, p.base(), f32::from_bits(0x3e4c_cccd), aim);
    assert!(r, "|diff| == 0.2：到达");
    // 未入半径：aim 在 2.0 处。
    let far = [p.base()[0] + 2.0, p.base()[1]];
    let (r, in_radius, _) = arrive_check(&p, p.base(), 0.0, far);
    assert!(!r && !in_radius);
    // [P+0xda] bit0：忽略到达距离（未入半径亦判入半径）。
    let mut p2 = p.clone();
    p2.byte_da |= 1;
    let (r, in_radius, _) = arrive_check(&p2, p.base(), 0.0, far);
    assert!(r && in_radius);
}

// ===== 到点生命周期与步进原语（asm 直录面的结构锁）=====

/// 步进体逐句锁：`rec.spd=(4e-7≤|vel|)?|vel|:0`、`rec.hdg=(rec.spd≠0)?
/// angle(vel):P.facing`；速度积分基数＝记录速度（＝当前速度向量的模），不是上帧
/// 标量；装速 `[P+0xc0]=spd`、`[P+0xc4]=fold(hdg−P.facing)`；簇内 `T=min`。
#[test]
fn step_primitives_follow_asm() {
    use war3::script_runtime::jass_math::{soft_cos, soft_sin};
    use war3::world_runtime::motion_walk_step::{
        cluster_limit_install, integrate_turn, step_record, WalkPath, ARRIVE_FACING_BITS,
        RECORD_SPEED_EPS,
    };
    use war3::world_runtime::softfloat::soft_mul;
    assert_eq!(
        RECORD_SPEED_EPS.to_bits(),
        0x34d6_bf95,
        "[6fb5946c]＝4e-7（盘面）"
    );
    assert_eq!(ARRIVE_FACING_BITS, 0x3e4c_cccd, "[6fb593cc]＝0.2（盘面）");
    // integrate_turn（FUN_6f11cfd0）：gate=0 且 |diff|<gate_cell → spd+accel；否则 0；
    // |diff|≠0 → hdg += sign(diff)·min(|diff|, maxturn)。
    let mut walk = UnitWalkRuntime::new();
    walk.attach(1, [0.0, 0.0]);
    walk.set_unit_speed(1, 160.0); // cap=accel=5.0；maxturn 0.4；gate 1.2（复位缺省）
    let mut p = walk.provider_of(1).unwrap().clone();
    assert_eq!(bits(p.cap()), 0x40a0_0000);
    assert_eq!(bits(p.accel), 0x40a0_0000);
    assert_eq!(p.maxturn, 0.4);
    assert_eq!(p.gate, 1.2);
    let (spd, hdg) = integrate_turn(&p, 3.0, 0.0, 0.3, false);
    assert_eq!((spd, hdg), (8.0, 0.3), "累加基数是传入的记录速度");
    let (spd, hdg) = integrate_turn(&p, 3.0, 0.0, -5.0, false);
    assert_eq!((spd, hdg), (0.0, -0.4), "|diff|≥gate → 0；转向限幅 maxturn");
    let (spd, hdg) = integrate_turn(&p, 3.0, 0.0, 0.3, true);
    assert_eq!((spd, hdg), (0.0, 0.3), "gate=1 → 0");
    let (spd, hdg) = integrate_turn(&p, 3.0, 0.7, 0.0, false);
    assert_eq!((spd, hdg), (8.0, 0.7), "diff=0 → 不转");
    // 每帧增量改 1.0（避开「增量＝cap」的边界位形：v=cap·cos(0) 略小于 cap，
    // 软开方相对误差会把 |v| 高估到略超 cap 而触发 ce30 超上限缩放支——那也是
    // 引擎行为，但不适合当本测的期望）。
    p.accel = 1.0;
    // step_record：静止起步（|vel|=0 → rec.spd=0、rec.hdg=P.facing）。
    let mut rec = WalkRecord {
        aim: [16.0, 0.0],
        spd: 9.0,
        hdg: 9.0,
        flags: 0,
    };
    let mut path = WalkPath::default();
    let out = step_record(&mut p, &mut rec, &mut path, 0.025, 0.025);
    assert!(!out.arrived && !out.in_radius && !out.path_flag);
    assert_eq!(rec.spd, 1.0, "0 + accel");
    assert_eq!(rec.hdg, 0.0, "静止→P.facing");
    // cluster_limit_install（FUN_6f117d10/FUN_6f118cc0）：T=min(FLT_MAX, rec.spd)。
    let mut q = p.clone();
    cluster_limit_install(&mut q, &rec, 0.025);
    assert_eq!(bits(q.speed_c0), bits(1.0));
    assert_eq!(q.facing_diff_c4, 0.0, "fold(0 − 0)");
    // v=spd·(cos,sin)：期望直接用在库原语算（E-0269 sin/cos 核＋软乘），不手推。
    let expect = [soft_mul(1.0, soft_cos(0.0)), soft_mul(1.0, soft_sin(0.0))];
    assert_eq!(q.vel(), expect, "v={:?} expect={expect:?}", q.vel());
    assert!(
        expect[0] < 1.0 && expect[0] > 0.9999,
        "软 cos(0) 略小于 1：{}",
        expect[0]
    );
    assert_eq!(q.vel()[1].to_bits() & 0x7fff_ffff, 0, "v.y=spd·sin(0)=±0");
    assert_eq!(q.base(), [0.0, 0.0], "再锚定基点＝现位");
    assert_eq!(q.anchor_t(), 0.025, "锚＝now");
}
