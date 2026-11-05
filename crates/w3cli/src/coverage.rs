//! `w3cli coverage` —— 真图 native 覆盖率剖面（M4 验收项：覆盖率报告
//! 以 6.83d 为基准）。
//!
//! 与 `w3cli jass --run` 的分工：jass 面向单脚本检查/单入口，本命令面向
//! **整图行为面**——按 e2e 同构链路（前奏 + war3map.j → 空世界 + 地形桥
//! → config+main → 可选逐槽 chat 注入与逐 tick 泵）跑真实地图，然后报告
//! 哪些 native 调用落了桩（分配桩/零值桩）、按调用次数降序——即数据驱动
//! 选刀的下一刀依据。
//!
//! 注意这是**运行时剖面**：只有跑到的行为面才计入；未触达的调用点不在册
//! （探针地图/更长泵程补深度）。类型检查走 `w3cli jass --game`，此处不重复。

use std::path::Path;
use w3mpq::Archive;

/// 归档内定位地图主脚本：根名缺席时试 scripts\ 前缀（与 jass.rs 同一
/// 兼容逻辑——DotA 6.83d 条目挂 scripts\war3map.j，密钥用裸名）
fn map_script(arc: &Archive) -> Result<(String, Vec<u8>), String> {
    let mut name = "war3map.j";
    if arc.find(name).is_none() {
        let alt = "scripts\\war3map.j";
        if arc.find(alt).is_some() {
            name = alt;
        }
    }
    arc.read(name)
        .map(|d| (name.to_string(), d))
        .map_err(|e| format!("读 {name}: {e}"))
}

/// 跑图并出覆盖率剖面。chat 逐槽 0..=11 注入（对 GetPlayerSlotState 桩
/// 免疫，与 e2e 同理——宿主无须预判注册者）。
pub(crate) fn run(
    archive: &Path,
    game: &Path,
    chat: &[String],
    ticks: u32,
    top: usize,
    out: Option<&Path>,
) -> Result<(), Box<dyn std::error::Error>> {
    let started = std::time::Instant::now();
    let arc = Archive::open(archive)?;
    let (script_name, d) = map_script(&arc)?;
    let src = String::from_utf8(d).map_err(|_| format!("{script_name} 非 UTF-8"))?;

    // 前奏装载序与 jass.rs 共用一条链
    let war3 = Archive::open(game.join("war3.mpq"))?;
    let mut unit = Vec::new();
    for pn in ["Scripts\\common.j", "Scripts\\Blizzard.j"] {
        let d = crate::jass::read_effective(game, pn, &war3)?;
        let s = String::from_utf8(d).map_err(|_| format!("{pn} 非 UTF-8"))?;
        unit.push(w3jass::parse(&s).map_err(|ds| format!("前奏 {pn} 语法诊断 {ds:?}"))?);
    }
    match w3jass::parse(&src) {
        Ok(p) => unit.push(p),
        Err(ds) => {
            for x in &ds {
                eprintln!("{script_name}:{x}");
            }
            return Err(format!("{} 条语法诊断", ds.len()).into());
        }
    }
    let units: &'static [w3jass::Program] = Box::leak(Box::new(unit));

    // e2e 同构：空世界（脚本驱动内容）+ 真图地形桥 + 整图燃料预算。
    // 真图 arena（2.3b）：wpm 可走性网格 → sim Arena（原点 = w3e 偏移）——
    // 兵线指令自此落在真实边界内；无 wpm 的图退回合成开阔场（缺席段兜底）
    let (map, _report) = w3map::Map::load(&arc).map_err(|e| format!("整图装载失败：{e:?}"))?;
    let mut game_data = w3objdata::GameData::open(game)?;
    // SLK 优化保护图（DotA 6.83d 类）：图内 Units\*.slk 影子覆盖——自定义
    // rawcode 的数值真值源；普通图不含这些路径 = 纯透传零影响
    game_data.overlay_map(arc);
    let unit_data = game_data.unit_catalog(map.objects.units.as_ref())?;
    let item_data = game_data.item_catalog(map.objects.items.as_ref())?;
    // 技能目录（3.3/3.11c）：施法闸与 buff 落地的画像来源。**必须在
    // overlay_map 之后建**——DotA 的自定义技能与数值调整只在图内
    // AbilityData.slk 里（w3a 是 1364 条 original、0 条 custom，且不含
    // AHtb），吃安装包的表会得到原版数值（AHtb 5s 晕 / 75 蓝 / 9s CD）
    let ability_data = game_data.ability_catalog(map.objects.abilities.as_ref())?;
    let ability_count = ability_data.abilities.len();
    // 画像条数 = Σ 等级（with_abilities 逐级展开；报告面用来确认真的注入了）
    let spell_profiles: usize = ability_data
        .abilities
        .values()
        .map(|a| a.levels.max(1) as usize)
        .sum();
    let unit_count = unit_data.units.len();
    let orphan_count = unit_data.orphans.len();
    let walk = map.walkable_grid();
    let arena = walk
        .clone()
        .map_or(w3sim::Arena::from_cells(64, 64, vec![1; 64 * 64]), |g| {
            w3sim::Arena::from_cells_with_origin(g.width, g.height, g.cells, g.left, g.bottom)
        });
    let world = w3sim::World::empty(arena);
    let mut vm = w3jassvm::Interp::with_fuel(4_000_000_000);
    vm.load(units);
    vm.init_globals()
        .map_err(|e| format!("全局初始化失败：{e}"))?;
    let g = w3bridge::ScriptedGame::with_unit_data(vm, world, Some(map.terrain), unit_data)
        .with_item_catalog(&item_data)
        .with_abilities(&ability_data);
    let mut g = if let Some(w) = walk {
        g.with_pathing(w3bridge::PathGrid {
            width: w.width,
            height: w.height,
            cells: w.cells,
            left: w.left,
            bottom: w.bottom,
        })
    } else {
        g
    };
    // 槽位真值（2.6）：DotA 12 人局布局——0..=11 在局 USER、12..=15 空
    //（与 dota e2e 同构；未注入走独立 VM 默认）
    for slot in 0..16usize {
        let (state, control) = if slot < 12 {
            (w3jassvm::SlotState::Playing, w3jassvm::PlayerControl::User)
        } else {
            (w3jassvm::SlotState::Empty, w3jassvm::PlayerControl::None)
        };
        g.set_player_slot_state(slot, state);
        g.set_player_control(slot, control);
    }
    g.call("config")
        .map_err(|e| format!("执行 config 失败：{e}"))?;
    g.call("main").map_err(|e| format!("执行 main 失败：{e}"))?;
    let initial_units = g.vm().sim_bridged_units();
    // 真图经 0.01s 初始化计时器注册聊天触发器；先泵两次，再注入模式指令。
    let warmup = if chat.is_empty() { 0 } else { 2 };
    for i in 0..warmup {
        g.step()
            .map_err(|e| format!("聊天注册预热第 {i} tick 失败：{e}"))?;
    }
    for msg in chat {
        for slot in 0..=11u8 {
            g.chat(slot, msg)
                .map_err(|e| format!("chat 槽 {slot} 注入 {msg} 失败：{e}"))?;
        }
    }
    let after_chat_units = g.vm().sim_bridged_units();
    for i in 0..ticks {
        g.step().map_err(|e| format!("泵第 {i} tick 失败：{e}"))?;
    }

    // 兵线验证信号（2.3b 真图 arena 的观测面）：开拔 = 位移超 4 格的单位数，
    // 接触 = 世界累计交战事件数（&mut 透传，须在 vm() 只读借用前取好）
    let displaced = g.units_displaced_total();
    let combat_events = g.combat_events_total();

    // 报告（墙钟只进报告——本命令就是报告，§5.5 合规）
    let it = g.vm();
    let total = it.native_call_total();
    let stubs = it.stub_natives();
    let stub_calls: u64 = stubs.iter().map(|(_, c)| c).sum();
    let real_calls = total - stub_calls;
    let distinct = it.top_natives(usize::MAX).len();
    let distinct_real = distinct.saturating_sub(stubs.len());
    let pct = |part: u64, whole: u64| {
        if whole == 0 {
            0.0
        } else {
            part as f64 * 100.0 / whole as f64
        }
    };
    if let Some(out) = out {
        let stub_rows = stubs
            .iter()
            .map(|(name, calls)| format!(r#"{{"name":"{name}","calls":{calls}}}"#))
            .collect::<Vec<_>>()
            .join(",");
        let report = format!(
            r#"{{"schema":1,"ticks":{ticks},"warmup_ticks":{warmup},"calls":{total},"implemented_calls":{real_calls},"stub_calls":{stub_calls},"distinct_names":{distinct},"implemented_names":{distinct_real},"weighted_percent":{},"name_percent":{},"semantic_parity_verified":false,"stubs":[{stub_rows}]}}
"#,
            pct(real_calls, total),
            pct(distinct_real as u64, distinct as u64)
        );
        if let Some(parent) = out.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(out, report)?;
    }
    println!("覆盖率剖面：{}", archive.display());
    println!("单位对象目录：{unit_count} 个定义，{orphan_count} 个缺父本对象");
    println!("技能对象目录：{ability_count} 个定义，注入施法画像 {spell_profiles} 条（逐级展开）");
    println!(
        "累计桥接单位（初始/聊天后/结束）：{initial_units}/{after_chat_units}/{}",
        it.sim_bridged_units()
    );
    // 兵线观测（打印预先取好的计数）
    println!("兵线观测：位移>4格单位 {displaced} ｜交战事件 {combat_events}");
    let chat_label = if chat.is_empty() {
        "无".to_string()
    } else {
        chat.join("、")
    };
    println!(
        "预热 {warmup} tick，随后泵 {ticks} tick ｜chat 注入：{chat_label} ｜wall {:.2}s ｜燃料余 {}",
        started.elapsed().as_secs_f64(),
        it.fuel_remaining()
    );
    println!(
        "native 调用 {total}（真实现 {real_calls} + 桩 {stub_calls}）｜\
         不同名 {distinct}（真 {distinct_real} + 桩 {}）",
        stubs.len()
    );
    println!(
        "调用加权覆盖率 {:.1}% ｜名覆盖率 {:.1}%",
        pct(real_calls, total),
        pct(distinct_real as u64, distinct as u64)
    );
    if stubs.is_empty() {
        println!("桩化清单：空——跑到的调用面已全真实现");
    } else {
        println!("桩化清单（按调用次数降序，top {top}）：");
        for (n, c) in stubs.iter().take(top) {
            println!("  {n} ×{c}");
        }
        let more = stubs.len().saturating_sub(top);
        if more > 0 {
            println!("  …另有 {more} 个桩化名未列（--top 调整）");
        }
    }
    Ok(())
}
