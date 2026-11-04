//! 4.3 驱动器 v1 e2e（#[ignore]）：真 w3g 命令流喂组装世界。
//!
//! **这条链路证明什么**：真局录像的动作语义（83 刀 order_of + 本刀
//! SelectionTracker 归因）能翻译成 [`w3server::SimOrder`] 并经与实况
//! 同一道受理闸（`Match::submit_seq`）注入 6.83d 组装世界（ADR-0010
//! 装载链），世界全程消化不炸、**双跑同哈希**——后者是防我们自己
//! 行为漂移的自回归基线（w3g 无检查点，与原版引擎对拍是长线 parity 项）。
//!
//! **v1 假设档**（记档，逐条待后续刀收紧）：
//! - 命令作用于当前选区首个单位（英雄局选区≈恒单元素）；
//! - 录像命令块的玩家字节是 1 基槽号（语料观测 1..=10），我方槽 = p-1；
//! - 每玩家「主单位」= 其命令归因的众数单位（英雄局即该玩家英雄），
//!   重映射 replay 世界 id → 我方进场英雄 id；目标单位仅当落在十英雄
//!   重映射表内才翻译（小兵/塔/信使目标 v1 弃置计数）；
//! - 技能 4CC 翻译按 level=1（等级权威在 VM 技能册，录像不带等级）；
//! - 组装世界的英雄 AI 与录像命令并存（87-89 刀链原样）——原版行为
//!   逐位复刻不是本刀目标，管线与确定性才是。
//!
//! 墙钟：组装泵（~3246 tick）+ 5 分钟驱动窗（6000 tick）×2 跑 ≈ 4-6min
//! （88 刀实测 ~15ms/tick 晚期）——`--ignored` 显式跑（74/93/99 刀先例）。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use w3replay::w3g::{order_of, walk_actions, OrderKind, SelectionTracker, W3gActionTimeline};
use w3server::SimOrder;

const MAP: &str = "../../testdata/DotA v6.83d.w3x";
const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
const REPLAYS: &str = "../../testdata/replays";
/// 驱动窗口（真局分钟）：整局 30-60 分钟双跑不划算，窗口内已足够
/// 锚定「翻译-注入-消化-确定」全链。批量回归 v1 取 10min——覆盖对线
/// 早期（补刀/消耗/换血）而非纯走路期
const DRIVE_MINUTES: u32 = 10;
/// 模拟步长（20Hz）
const TICK_HZ: u32 = 20;

/// 解析侧计数锁表（文件名首段 → (translated, unmapped_actor,
/// unmapped_target, unsupported)）：纯 w3g 解析面的回归锚，sim 无关。
/// 新语料首跑打印计数后入表
/// 解析侧四计数（翻译/执行者未映射/目标未映射/不支持族）
type ParseCounts = (usize, usize, usize, usize);
const PARSE_LOCKS: &[(&str, ParseCounts)] = &[
    // NEVERMORE：5min 闪电局——命令在窗内全部耗尽（10min 窗锁值与 5min 同）
    ("NEVERMORE", (4169, 110, 83, 140)),
    ("愤怒小仙儿", (11793, 249, 431, 876)),
];

/// 一次驱动的产出（双跑对拍的比较面）
#[derive(Debug, Default, PartialEq)]
struct DriveReport {
    end_tick: u32,
    final_hash: u64,
    translated: usize,
    unmapped_actor: usize,
    unmapped_target: usize,
    unsupported: usize,
    submitted: usize,
    accepted: usize,
    /// 拒因直方图（Debug 前缀聚合）
    rejects: BTreeMap<String, usize>,
    /// 窗口内命令的语义档直方图（翻译覆盖率诊断面）
    kinds: BTreeMap<String, usize>,
}

/// 翻译产物：槽位 + 模拟令
struct Planned {
    slot: u8,
    order: SimOrder,
}

#[test]
#[ignore = "w3g 批量回归（双局×双跑 10min 窗，墙钟 ~15-20min）——显式 --ignored 跑"]
fn w3g_orders_drive_assembled_world_deterministically() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = base.join(MAP);
    let game = base.join(GAME);
    if !map.is_file() || !game.is_dir() {
        eprintln!("跳过：缺 {} 或 {}", map.display(), game.display());
        return;
    }
    // 批量回归 v1：语料全部局驱动（体积升序、上限 2 局控墙钟——
    // 语料库扩容后按需上调或分文件）。单局形状：双跑一致 + 解析侧
    // 计数锁；接受率/哈希打印不锁（sim 演进有意漂移，人工跨刀比对）
    let games = corpus_w3g(&base.join(REPLAYS), 2);
    if games.is_empty() {
        eprintln!("跳过：{} 无真局语料", REPLAYS);
        return;
    }
    for (gi, replay) in games.iter().enumerate() {
        let name = replay.file_name().unwrap().to_string_lossy().to_string();
        let bytes = std::fs::read(replay).unwrap_or_else(|e| panic!("读 {name} 失败：{e}"));
        let tl = walk_actions(&bytes).unwrap_or_else(|e| panic!("{name} 走读失败：{e}"));
        eprintln!("== 语料 {gi}：{name}（{} 动作）", tl.len());

        // —— 预扫：选区跟踪 + 命令归因 → 每玩家主单位（众数）——
        let dominant = dominant_units(&tl);
        assert!(
            dominant.len() >= 8,
            "{name}：10 人局应有至少 8 名玩家归因到主单位（实际 {}）",
            dominant.len()
        );

        // —— 双跑：组装 → 重映射 → 翻译 → 注入 → 逐拍推进 ——
        let started = std::time::Instant::now();
        let first = drive_once(&map, &game, &tl, &dominant);
        let second = drive_once(&map, &game, &tl, &dominant);
        assert_eq!(
            first, second,
            "{name}：同一命令流两次驱动必须逐位一致（自回归基线）"
        );
        assert!(
            first.accepted >= 1,
            "{name}：至少有令被世界接受（否则重映射/受理闸有断点）"
        );
        // 解析侧计数锁：translated/unmapped/unsupported 是纯 w3g 解析面
        // （选区跟踪 + 翻译表），不随 sim 演进漂移——精确锁值即管线
        // 回归锚（语料缺席环境本测试整体跳过，锁只在本机生效——
        // real_corpus_actions 同款口径）
        let key = replay
            .file_stem()
            .unwrap()
            .to_string_lossy()
            .split('_')
            .next()
            .unwrap_or("?")
            .to_string();
        let locked: Option<&(&str, ParseCounts)> = PARSE_LOCKS.iter().find(|(k, _)| *k == key);
        if let Some((_, want)) = locked {
            assert_eq!(
                (
                    first.translated,
                    first.unmapped_actor,
                    first.unmapped_target,
                    first.unsupported
                ),
                *want,
                "{name}：解析侧计数漂移——w3g 解析/选区/翻译表行为变化（sim 无关）"
            );
        } else {
            eprintln!(
                "（新语料未入锁表：translated={} actor={} target={} unsupported={} ——跑绿后入 PARSE_LOCKS）",
                first.translated, first.unmapped_actor, first.unmapped_target, first.unsupported
            );
        }
        eprintln!(
            "w3g 驱动 ：{name} 窗口 {}min，翻译 {} / 提交 {} / 接受 {} / 拒 {:?}，终局 tick {} 哈希 {:#018x}（双跑一致，{:.0}s）",
            DRIVE_MINUTES,
            first.translated,
            first.submitted,
            first.accepted,
            first.rejects,
            first.end_tick,
            first.final_hash,
            started.elapsed().as_secs_f64()
        );
    }
}

/// 语料 w3g 清单（体积升序，前 n 局；缺席返空）
fn corpus_w3g(dir: &Path, n: usize) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("w3g")))
                .collect()
        })
        .unwrap_or_default();
    v.sort_by_key(|p| std::fs::metadata(p).map(|m| m.len()).unwrap_or(u64::MAX));
    v.truncate(n);
    v
}

/// 预扫：逐玩家选区状态机推进，命令动作归因到选区首个单位，
/// 众数即该玩家的主单位（英雄局 = 其英雄的 replay 世界 id）
fn dominant_units(tl: &W3gActionTimeline) -> BTreeMap<u8, (u32, u32)> {
    let mut trackers: BTreeMap<u8, SelectionTracker> = BTreeMap::new();
    let mut tally: BTreeMap<(u8, (u32, u32)), usize> = BTreeMap::new();
    for t in tl.iter() {
        let tr = trackers.entry(t.player).or_default();
        tr.feed(&t.action);
        if let Some(info) = order_of(&t.action) {
            if let Some(p) = tr.primary() {
                *tally.entry((t.player, p)).or_default() += 1;
                let _ = info; // 归因只看动作发生时选区，OrderInfo 留给翻译趟
            }
        }
    }
    let mut best: BTreeMap<u8, ((u32, u32), usize)> = BTreeMap::new();
    for ((p, unit), n) in tally {
        match best.get(&p) {
            Some((_, bn)) if *bn >= n => {}
            _ => {
                best.insert(p, (unit, n));
            }
        }
    }
    best.into_iter().map(|(p, (u, _))| (p, u)).collect()
}

/// 一次完整驱动：组装（进场链）→ 主单位重映射 → 翻译 → 受理闸注入 →
/// 逐拍推进到窗口尾。世界哈希双跑对拍是本函数的存在理由。
fn drive_once(
    map: &Path,
    game: &Path,
    tl: &W3gActionTimeline,
    dominant: &BTreeMap<u8, (u32, u32)>,
) -> DriveReport {
    let (mut m, info) = w3cli::serve::scripted_match_opts(map, game, true)
        .expect("脚本世界组装失败")
        .unwrap_or_else(|| panic!("地图缺席：{}", map.display()));
    // 重映射：replay 主单位 id → 我方进场英雄 id（槽 = 录像玩家 - 1，
    // 1 基假设档）；目标单位同样只认十英雄
    let mut remap: BTreeMap<u32, u32> = BTreeMap::new();
    for (p, (replay_unit, _)) in dominant {
        let slot = p.saturating_sub(1);
        if let Some((_, id)) = info.heroes.iter().find(|(s, _)| *s == slot) {
            remap.insert(*replay_unit, *id);
        }
    }

    // 翻译趟：状态机重放 + 逐令翻译，按 replay tick 分桶
    let mut trackers: BTreeMap<u8, SelectionTracker> = BTreeMap::new();
    let mut plan: BTreeMap<u32, Vec<Planned>> = BTreeMap::new();
    let mut rep = DriveReport {
        end_tick: info.entry_tick,
        ..Default::default()
    };
    let window_ticks = DRIVE_MINUTES * 60 * TICK_HZ;
    for t in tl.iter() {
        let tr = trackers.entry(t.player).or_default();
        tr.feed(&t.action);
        let Some(info_o) = order_of(&t.action) else {
            continue;
        };
        let tick = t.ms / (1000 / TICK_HZ);
        if tick >= window_ticks {
            continue; // 窗口外（后续动作仍要喂状态机——选区是跨窗状态）
        }
        *rep.kinds.entry(kind_label(&info_o.kind)).or_default() += 1;
        let Some(actor) = tr.primary() else {
            rep.unmapped_actor += 1;
            continue;
        };
        let Some(&unit) = remap.get(&actor.0) else {
            rep.unmapped_actor += 1;
            continue;
        };
        let slot = t.player.saturating_sub(1);
        let target = info_o
            .target
            .filter(|(id, _)| *id != 0xFFFF_FFFF)
            .and_then(|(id, _)| remap.get(&id).copied());
        let order = match info_o.kind {
            OrderKind::Stop => SimOrder::Stop { unit },
            OrderKind::Move | OrderKind::Patrol | OrderKind::RightClick => match target {
                // 右键/攻击点到已知单位 = 定点攻击；否则走到点位
                Some(tg) if matches!(info_o.kind, OrderKind::RightClick) => {
                    SimOrder::Attack { unit, target: tg }
                }
                _ => match info_o.point {
                    Some((x, y)) => SimOrder::Move { unit, x, y },
                    None => SimOrder::Stop { unit },
                },
            },
            OrderKind::Attack | OrderKind::AttackGround => match target {
                Some(tg) => SimOrder::Attack { unit, target: tg },
                None => match info_o.point {
                    Some((x, y)) => SimOrder::AttackMove { unit, x, y },
                    None => SimOrder::Stop { unit },
                },
            },
            OrderKind::Ability(code) => SimOrder::Cast {
                unit,
                ability: i32::from_be_bytes(code),
                level: 1,
                target,
                x: info_o.point.map(|(x, _)| x).unwrap_or(0.0),
                y: info_o.point.map(|(_, y)| y).unwrap_or(0.0),
            },
            // v1 不翻译族：物品槽/编组集结/采集/未知数值 id——计数记档
            OrderKind::GiveItem
            | OrderKind::SwapItemSlot(_)
            | OrderKind::UseItemSlot(_)
            | OrderKind::SetRally
            | OrderKind::Cancel
            | OrderKind::ReturnResources
            | OrderKind::Harvest
            | OrderKind::NumericUnknown(_)
            | OrderKind::Hold => {
                rep.unsupported += 1;
                continue;
            }
        };
        if info_o.target.is_some_and(|(id, _)| id != 0xFFFF_FFFF) && target.is_none() {
            rep.unmapped_target += 1; // 目标在十英雄之外（小兵/塔/信使）——如实弃置
        }
        rep.translated += 1;
        plan.entry(tick).or_default().push(Planned { slot, order });
    }

    // 注入 + 推进：命令在拍边界前经受理闸（与实况同径）
    let mut seq: u64 = 1; // 服务器侧 seq 1 基（0 撞 StaleSeq）
    let end = info.entry_tick + window_ticks;
    for t in (info.entry_tick + 1)..=end {
        if let Some(batch) = plan.get(&(t - info.entry_tick)) {
            for p in batch {
                let rejects = m.submit_seq(p.slot, seq, std::slice::from_ref(&p.order));
                seq += 1;
                rep.submitted += 1;
                if rejects.is_empty() {
                    rep.accepted += 1;
                } else {
                    for r in rejects {
                        let key = reject_kind(&r);
                        *rep.rejects.entry(key).or_default() += 1;
                    }
                }
            }
        }
        m.tick();
    }
    let w = m.world();
    rep.end_tick = w.tick;
    rep.final_hash = w.hash();
    drop(w);
    rep
}

/// 拒因直方图键：枚举名去掉负载（NotYourUnit(3) → "NotYourUnit"）
fn reject_kind(r: &w3server::Reject) -> String {
    let s = format!("{r:?}");
    s.split('(').next().unwrap_or(&s).to_string()
}

/// 语义档直方图键：SwapItemSlot(7)/NumericUnknown(id) 聚成带参名
fn kind_label(k: &OrderKind) -> String {
    match *k {
        OrderKind::Ability(c) => format!("Ability({})", c.escape_ascii()),
        OrderKind::NumericUnknown(id) => format!("Numeric({id:#010x})"),
        OrderKind::SwapItemSlot(n) | OrderKind::UseItemSlot(n) => {
            format!("{k:?}({n})")
        }
        _ => format!("{k:?}"),
    }
}
