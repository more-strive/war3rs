//! `serve --map` 组装（ADR-0010 A）：真图脚本世界 → [`ScriptedPump`] →
//! `Match`（10 玩家槽 5v5）。装载链与 `w3cli coverage` / dota e2e 同构
//! （前奏 common.j+Blizzard.j → war3map.j → 空世界 + 真图地形/寻格 →
//! config+main → 逐槽 `-ap`）。`heroes = true` 显式启用历史辅助链：
//! `-random` → team 分槽 select/归属补丁 → AI。该链不能代表真人选人；
//! 必须先验证对象目录的英雄身份，普通单位不得作为英雄候补。真图对局由脚本
//! 胜负判定与古树拆除驱动——终局链（古树受击 → winner）归长泵刀定案。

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
    fn authorize_order(&mut self, order: w3sim::Order) -> Result<w3sim::Order, w3sim::ApplyError> {
        self.game.authorize_player_order(order)
    }
    fn pump(&mut self, _world: &Arc<Mutex<World>>) -> Vec<SimEvent> {
        self.game.step().expect("脚本泵执行");
        self.game.take_step_events()
    }

    /// 自家英雄面板（3.14 第二件）：桥的活体英雄提取直通——服务器侧
    /// 缓存对拍、变更才下发
    fn panels(&mut self) -> Vec<(w3proto::PlayerId, w3proto::HeroPanel)> {
        self.game
            .hero_panels()
            .into_iter()
            .map(|(slot, id, abilities, items)| {
                (
                    slot,
                    w3proto::HeroPanel {
                        hero: id,
                        abilities,
                        items,
                    },
                )
            })
            .collect()
    }

    /// 单规范 VM 只能证明自己的本地板；其他玩家的 UI 路由尚未实现。
    fn scoreboards(&mut self) -> Vec<(w3proto::PlayerId, w3proto::Scoreboard)> {
        let recipient = self.game.vm().local_player_slot();
        self.game
            .scoreboard()
            .map(|b| {
                (
                    recipient,
                    w3proto::Scoreboard {
                        title: b.title,
                        rows: b.rows,
                        cols: b.cols,
                        cells: b.cells,
                    },
                )
            })
            .into_iter()
            .collect()
    }

    /// 商店目录（客户端商店面 v1）：桥的 VM 库存 × 价目提取直通
    fn shops(&mut self) -> Vec<w3proto::ShopCatalog> {
        self.game
            .shop_catalogs()
            .into_iter()
            .map(|(shop, entries)| w3proto::ShopCatalog {
                shop,
                entries: entries
                    .into_iter()
                    .map(|(item, price, stock, max)| w3proto::ShopEntry {
                        item,
                        price,
                        stock,
                        max,
                    })
                    .collect(),
            })
            .collect()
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

/// 英雄进场链（85 刀 e2e 移植，`-ap` 注入后调用）：`-random` 自动选 →
/// 选择圈泵程 → 选圈扫描 → 逐槽 select（EVENT_PLAYER_UNIT_SELECTED +
/// 英雄册登记）→ 进场泵。返回逐槽 (槽, VM 句柄)。
///
/// 旧的 speed/HP/前五过滤会把 e00R/e011/ugho 当英雄，不能沿用。
/// 辅助分槽仍非脚本选人：只接纳存活且有目录英雄标记的候补，缺员报错，
/// 不以小兵补位。真人选人必须验证脚本自身归属迁移，不能依赖此编排。
fn enter_heroes(g: &mut w3bridge::ScriptedGame<'_>) -> Result<Vec<(u8, w3jassvm::Handle)>, String> {
    // 6.83d 的 RI2 在初始化后 14s 才打开 B0；G52 在此之前拒绝 -random。
    // 旧链在两拍后发命令，实际从未选出英雄。等待 15s 后再模拟玩家输入，
    // 不直接改脚本全局标志。
    for _ in 0..300 {
        g.step().map_err(|e| format!("模式段泵：{e}"))?;
    }
    for slot in 0..=11u8 {
        g.chat(slot, "-random")
            .map_err(|e| format!("-random 注入槽 {slot}：{e:?}"))?;
    }
    for i in 0..3200 {
        g.step()
            .map_err(|e| format!("选英雄段泵第 {i} tick：{e}"))?;
    }
    // 选择圈泵：候选落世界
    for _ in 0..2 {
        g.step().map_err(|e| format!("选择圈泵：{e}"))?;
    }
    let circle: Vec<(u8, w3jassvm::Handle)> = {
        let w = g.world();
        let vm = g.vm();
        let mut t0 = Vec::new();
        let mut t1 = Vec::new();
        for e in &w.entities {
            let Some(d) = e.unit_definition else { continue };
            if e.team > 1 {
                continue;
            }
            if !e.is_alive() || !d.base.class.is_some_and(|c| c.is_hero) {
                continue;
            }
            if let Some(h) = vm.handle_of_world(e.id) {
                if e.team == 0 {
                    t0.push(h);
                } else {
                    t1.push(h);
                }
            }
        }
        if t0.len() < 5 || t1.len() < 5 {
            return Err(format!(
                "辅助选人失败：每队需要 5 个目录确认的存活英雄，实际 {}+{}；禁止将普通单位认领为英雄",
                t0.len(), t1.len()
            ));
        }
        // 仅用于显式辅助场景，固定创建序保持确定性。
        t0.into_iter()
            .take(5)
            .enumerate()
            .map(|(i, h)| (i as u8, h))
            .chain(
                t1.into_iter()
                    .take(5)
                    .enumerate()
                    .map(|(i, h)| (5 + i as u8, h)),
            )
            .collect()
    };
    if circle.is_empty() {
        return Err("选人圈为空：无英雄候补（team0/1 皆空？）".to_string());
    }
    for (slot, h) in circle.iter() {
        g.select_unit(*slot, *h)
            .map_err(|e| format!("槽 {slot} select 失败：{e:?}"))?;
    }
    // 历史辅助分槽的归属覆盖，只在显式诊断模式内执行。
    // 它不能证明脚本选人归属正确；真人链须以统一槽位映射替代该补丁。
    for (slot, h) in circle.iter() {
        if let Some(id) = g.vm().world_id_of(*h) {
            g.assign_hero(*slot, id);
        }
    }
    for _ in 0..40 {
        g.step().map_err(|e| format!("进场泵：{e}"))?;
    }
    Ok(circle)
}

/// `scripted_match_opts(heroes = true)` 的组装回执：测试/观测面用
/// （世界句柄与 ADR-0010 D 同款借用纪律——仅在两拍之间短暂加锁）。
pub struct ScriptedServeInfo {
    /// 与 Match 共享的世界句柄（投影读面同源）
    pub world: Arc<Mutex<World>>,
    /// 进场英雄（槽, 世界 id）——复活会换 id（38 刀 spawn 语义），消费方
    /// 以 is_alive 过滤、勿缓存跨复活
    pub heroes: Vec<(u8, u32)>,
    /// 进场链完成时的世界 tick（serve 侧时序锚）
    pub entry_tick: u32,
    /// 图内地形（R3.3：render3d --map 的 3D 战场网格——组装链已解析过一次，
    /// 消费方不必重读整图；`heroes = false` 时同样有值）
    pub terrain: Option<w3formats::w3e::Terrain>,
}

/// 装载真图并组装脚本对局（无英雄进场——87 刀行为逐位不变）。
/// 要选人流程贯通（进场链 + AI）用 [`scripted_match_opts`]。
pub fn scripted_match(map: &Path, game_dir: &Path) -> Result<Option<Match>, String> {
    Ok(scripted_match_opts(map, game_dir, false)?.map(|(m, _)| m))
}

/// [`scripted_match`] 的带旗版：`heroes = true` 在 `-ap` 后追加分场泵程——
/// 英雄进场链（选圈 select + 册登记 + AI 开拔），返回组装回执供观测
/// （进场英雄世界 id 与时序锚）。`Ok(None)` = 地图文件缺席
pub fn scripted_match_opts(
    map: &Path,
    game_dir: &Path,
    heroes: bool,
) -> Result<Option<(Match, ScriptedServeInfo)>, String> {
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
    // R3.3：地形随回执交出（组装链解析过的同一份——with_unit_data 要
    // move，先留克隆给回执）
    let terrain_copy = map_data.terrain.clone();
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
    // 英雄进场链（heroes 旗）：选人流程贯通——进场 select + AI 开拔。
    // 世界 id 在复活后会换（38 刀 spawn 语义），消费方按 is_alive 过滤
    let (hero_ids, entry_tick) = if heroes {
        let circle = enter_heroes(&mut g)?;
        let ids: Vec<(u8, u32)> = circle
            .iter()
            .filter_map(|(slot, h)| g.vm().world_id_of(*h).map(|id| (*slot, id)))
            .collect();
        g.set_hero_ai(true);
        (ids, g.world().tick)
    } else {
        (Vec::new(), 0)
    };
    // 组装：同一世界实例 + 脚本泵
    let handle = g.world_handle();
    let info = ScriptedServeInfo {
        world: handle.clone(),
        heroes: hero_ids,
        entry_tick,
        terrain: Some(terrain_copy),
    };
    Ok(Some((
        Match::new_scripted(handle, Box::new(ScriptedPump { game: g })).with_map_hash(
            w3proto::map_fingerprint(&std::fs::read(map).map_err(|e| format!("地图指纹：{e}"))?),
        ),
        info,
    )))
}
