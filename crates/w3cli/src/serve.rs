//! `serve --map` 组装（ADR-0010 A）：真图脚本世界 → [`ScriptedPump`] →
//! `Match`（10 玩家槽 5v5）。装载链与 `w3cli coverage` / dota e2e 同构
//! （前奏 common.j+Blizzard.j → war3map.j → 空世界 + 真图地形/寻格 →
//! config+main → 逐槽 `-ap`）。**GameOver 可达性**：真图对局由脚本胜负
//! 判定与古树拆除驱动——英雄进场（选人事件）落地前 AI 无英雄可推，
//! 整局终局归英雄进场链 v2 之后（84 刀实证记档）；本组装的验收面 =
//! 连接 → 视图 → 命令 → 脚本世界推进全链。

use std::path::Path;
use std::sync::{Arc, Mutex};

use w3mpq::Archive;
use w3server::{Match, Pump};
use w3sim::{SimEvent, World};

/// 组装层的脚本泵：一拍 = `ScriptedGame::step`（内部完成 VM 时钟/世界/
/// 死亡-buff-相位回灌），世界事件经 `take_step_events` 交回 Match 投影
pub struct ScriptedPump {
    game: w3bridge::ScriptedGame<'static>,
}

impl Pump for ScriptedPump {
    fn pump(&mut self, _world: &Arc<Mutex<World>>) -> Vec<SimEvent> {
        self.game.step().expect("脚本泵执行");
        self.game.take_step_events()
    }
}

/// 归档内定位地图主脚本（根名缺席时试 scripts\ 前缀，coverage 同款兼容）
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

/// 装载真图并组装脚本对局。`Ok(None)` = 地图文件缺席（调用方跳过/报错）；
/// `Err` = 装载或脚本执行失败
pub fn scripted_match(map: &Path, game_dir: &Path) -> Result<Option<Match>, String> {
    if !map.is_file() {
        return Ok(None);
    }
    let arc = Archive::open(map).map_err(|e| format!("打开地图失败：{e}"))?;
    // 前奏：common.j + Blizzard.j（引擎装载序逆序 = 补丁包最优先）
    let read_effective = |name: &str| -> Option<Vec<u8>> {
        for m in ["War3Patch.mpq", "war3xlocal.mpq", "war3x.mpq"] {
            if let Ok(a) = Archive::open(game_dir.join(m)) {
                if let Ok(d) = a.read(name) {
                    return Some(d);
                }
            }
        }
        Archive::open(game_dir.join("war3.mpq"))
            .ok()
            .and_then(|a| a.read(name).ok())
    };
    let mut unit = Vec::new();
    for pn in ["Scripts\\common.j", "Scripts\\Blizzard.j"] {
        let d = read_effective(pn).ok_or_else(|| format!("游戏目录缺 {pn}"))?;
        unit.push(
            w3jass::parse(&String::from_utf8(d).map_err(|e| format!("{pn} 非 UTF-8：{e}"))?)
                .map_err(|e| format!("{pn} 语法：{e:?}"))?,
        );
    }
    let (script_name, script_bytes) = map_script(&arc)?;
    unit.push(
        w3jass::parse(
            &String::from_utf8(script_bytes).map_err(|e| format!("{script_name} 非 UTF-8：{e}"))?,
        )
        .map_err(|e| format!("{script_name} 语法：{e:?}"))?,
    );
    let units: &'static [w3jass::Program] = Box::leak(Box::new(unit));

    // gameplay constants 先读（overlay_map 消费 arc）
    let misc_bytes = arc.read("war3mapMisc.txt").ok();
    // 整图装载：对象数据（SLK 影子覆盖）+ 真图 arena（wpm 网格）与地形
    let (map_data, _report) = w3map::Map::load(&arc).map_err(|e| format!("整图装载失败：{e:?}"))?;
    let mut game_data =
        w3objdata::GameData::open(game_dir).map_err(|e| format!("游戏数据目录：{e:?}"))?;
    game_data.overlay_map(arc);
    let unit_data = game_data
        .unit_catalog(map_data.objects.units.as_ref())
        .map_err(|e| format!("单位目录：{e:?}"))?;
    let item_data = game_data
        .item_catalog(map_data.objects.items.as_ref())
        .map_err(|e| format!("物品目录：{e:?}"))?;
    let ability_data = game_data
        .ability_catalog(map_data.objects.abilities.as_ref())
        .map_err(|e| format!("技能目录：{e:?}"))?;
    let walk = map_data.walkable_grid();
    let arena = walk
        .clone()
        .map_or(w3sim::Arena::from_cells(64, 64, vec![1; 64 * 64]), |g| {
            w3sim::Arena::from_cells_with_origin(g.width, g.height, g.cells, g.left, g.bottom)
        });
    let world = w3sim::World::empty(arena);
    let mut vm = w3jassvm::Interp::with_fuel(4_000_000_000);
    vm.load(units);
    vm.init_globals().map_err(|e| format!("全局初始化：{e}"))?;
    let g = w3bridge::ScriptedGame::with_unit_data(vm, world, Some(map_data.terrain), unit_data)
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
    // 槽位真值（2.6）：DotA 12 人布局（0..=11 在局 USER、12..=15 空）；
    // 视点槽 1（WO，ADR-0009 泵建议，假设档）
    for slot in 0..16usize {
        let (state, control) = if slot < 12 {
            (w3jassvm::SlotState::Playing, w3jassvm::PlayerControl::User)
        } else {
            (w3jassvm::SlotState::Empty, w3jassvm::PlayerControl::None)
        };
        g.set_player_slot_state(slot, state);
        g.set_player_control(slot, control);
    }
    g.set_local_player(1);
    // gameplay constants（XP 门槛/分摊圈/三围加成键）
    if let Some(misc_bytes) = misc_bytes {
        g.apply_misc(&w3objdata::MiscData::parse(&misc_bytes));
    }
    g.call("config").map_err(|e| format!("config：{e}"))?;
    g.call("main").map_err(|e| format!("main：{e}"))?;
    // 聊天触发器注册在 0.01s 初始化计时器上：先泵两拍再注入模式指令
    g.step().map_err(|e| format!("预热 1：{e}"))?;
    g.step().map_err(|e| format!("预热 2：{e}"))?;
    for slot in 0..=11u8 {
        g.chat(slot, "-ap")
            .map_err(|e| format!("-ap 注入槽 {slot}：{e}"))?;
    }
    // 组装：同一世界实例 + 脚本泵
    let handle = g.world_handle();
    Ok(Some(Match::new_scripted(
        handle,
        Box::new(ScriptedPump { game: g }),
    )))
}
