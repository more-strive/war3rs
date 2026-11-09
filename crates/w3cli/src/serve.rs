//! `serve --map` 组装（ADR-0010 A）：真图脚本世界 → [`ScriptedPump`] →
//! `Match`（槽布局由 w3i 推导——[`match_layout`]；DotA 6.83d 即 5v5 十座，
//! 12 人图不再被硬编码挡住）。装载链与 `w3cli coverage` / dota e2e 同构
//! （前奏 common.j+Blizzard.j → war3map.j → 空世界 + 真图地形/寻格 →
//! config+main → 逐槽 `-ap`）。`heroes = true` 显式启用历史辅助链：
//! `-random` → 按脚本所有者识别英雄 → select → AI。该链不能代表真人选人；
//! 必须先验证对象目录的英雄身份，普通单位不得作为英雄候补。真图对局由脚本
//! 胜负判定与古树拆除驱动——终局链（古树受击 → winner）归长泵刀定案。

use std::path::Path;
use std::sync::{Arc, Mutex};

use w3mpq::Archive;
use w3server::{Match, Pump};
use w3sim::{SimEvent, World};

#[cfg(test)]
mod tests;

/// 组装层的脚本泵：一拍 = `ScriptedGame::step`（内部完成 VM 时钟/世界/
/// 死亡-buff-相位回灌），世界事件经 `take_step_events` 交回 Match 投影
pub struct ScriptedPump {
    game: w3bridge::ScriptedGame<'static>,
    /// 控制器影子（VM 槽 → 上次上报码，AI 接管刀）：`controller_flips`
    /// 的差分基准——缺席 = 未上报过（首报即基准，非 USER 视作已接管）
    control_shadow: std::collections::BTreeMap<usize, i32>,
}

impl Pump for ScriptedPump {
    fn authorize_order(&mut self, order: w3sim::Order) -> Result<w3sim::Order, w3sim::ApplyError> {
        self.game.authorize_player_order(order)
    }
    fn pump(&mut self, _world: &Arc<Mutex<World>>) -> Vec<SimEvent> {
        self.game.step().expect("脚本泵执行");
        self.game.take_step_events()
    }

    /// 真人聊天上行（真人聊天链）：网络座位 → 原生槽（PlayerLayout 逆
    /// 映射）→ VM 聊天触发器点火（DotA `-ap` 等模式命令的真人入口）。
    /// 无映射座位（布局外/观察位）如实丢弃；VM 执行错误打日志不炸对局
    fn chat(&mut self, player: w3proto::PlayerId, text: &str) {
        if let Some(native) = self.game.player_layout().native(player) {
            if let Err(e) = self.game.chat(native, text) {
                eprintln!("聊天注入失败（native 槽 {native}）：{e:?}");
            }
        }
    }

    /// 座位控制器翻转供给面（AI 接管刀）：逐 VM 槽读 `player_control`
    /// 与影子差分，变更经 `player_layout().player(native)` 换网络座位
    /// 上报。无座位的槽（DotA 电脑 0/6/13/14、布局外）只记影子零上报。
    /// 首报即基准——缺席按服务器默认 USER 起步，只有非 USER 首报才算
    /// 已落地的接管（config 期脚本先行翻座也接得住）
    fn controller_flips(&mut self) -> Vec<(w3proto::PlayerId, i32)> {
        let mut flips = Vec::new();
        for slot in 0..w3server::VM_SLOTS {
            let code = self.game.vm().player_control(slot).code();
            let changed = match self.control_shadow.insert(slot, code) {
                Some(prev) => prev != code,
                None => code != w3server::CONTROL_USER,
            };
            if changed {
                if let Some(seat) = self.game.player_layout().player(slot as u8) {
                    flips.push((seat, code));
                }
            }
        }
        flips
    }

    /// 自家英雄面板（3.14 第二件）：桥的活体英雄提取直通——服务器侧
    /// 缓存对拍、变更才下发
    fn cooldowns(&mut self) -> Vec<(w3proto::PlayerId, w3proto::Cooldowns)> {
        self.game
            .hero_cooldowns()
            .into_iter()
            .map(|r| {
                (
                    r.slot,
                    w3proto::Cooldowns {
                        hero: r.hero,
                        entries: r.entries,
                        items: r.items,
                    },
                )
            })
            .collect()
    }

    /// 地面物品供给（G4 地面物品下行）：VM 地面表直提——服务器侧全表
    /// 缓存对拍、变更才发（快照口径）。量化与 id 序在会话侧
    fn ground_items(&mut self) -> Vec<w3proto::GroundItemEntry> {
        self.game
            .vm()
            .ground_items()
            .into_iter()
            .map(|(id, code, x, y)| w3proto::GroundItemEntry {
                id,
                code,
                x: w3proto::quant::encode_pos(x),
                y: w3proto::quant::encode_pos(y),
            })
            .collect()
    }

    fn resources(&mut self) -> Vec<(w3proto::PlayerId, w3proto::PlayerResources)> {
        self.game
            .player_resources()
            .into_iter()
            .map(|r| {
                (
                    r.slot,
                    w3proto::PlayerResources {
                        gold: r.gold,
                        lumber: r.lumber,
                        food_used: r.food_used,
                        food_cap: r.food_cap,
                    },
                )
            })
            .collect()
    }

    fn panels(&mut self) -> Vec<(w3proto::PlayerId, w3proto::HeroPanel)> {
        self.game
            .hero_panels()
            .into_iter()
            .map(|r| {
                (
                    r.slot,
                    w3proto::HeroPanel {
                        hero: r.hero,
                        skill_points: r.skill_points,
                        abilities: r.abilities,
                        items: r.items,
                        // S4 数值面：缺席如实 0/0/0（观战无面板/未建档）
                        stats: r.stats.unwrap_or((0, 0, 0)),
                        // 耗魔行（W2 法力门）：槽序对齐 abilities
                        mana_costs: r.mana_costs,
                        // 战斗属性四件（333 余量·数据半边）：护甲 ×10
                        // 量化在线侧一次完成（bridge 保 f32，线型一位小数档）
                        damage: r.damage.unwrap_or((0, 0)),
                        armor_deci: (r.armor.unwrap_or(0.0) * 10.0).round() as i32,
                        move_speed: r.move_speed.unwrap_or(0),
                        level: r.level,
                    },
                )
            })
            .collect()
    }

    /// 单规范 VM 只能证明自己的本地板；其他玩家的 UI 路由尚未实现。
    fn scoreboards(&mut self) -> Vec<(w3proto::PlayerId, w3proto::Scoreboard)> {
        let Some(recipient) = self
            .game
            .player_layout()
            .player(self.game.vm().local_player_slot())
        else {
            return Vec::new();
        };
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

    /// 本玩家己方单位列表（酒馆选人链）：桥活体扫描直通——选人期
    /// buyer（非英雄代理）的客户端归属面
    fn player_units(&mut self) -> Vec<(w3proto::PlayerId, Vec<w3proto::EntityId>)> {
        // 世界 owner 已是网络座位（176 落座语义）；名册外目标由 server
        // 侧 outbox 自滤（观察位不在 slots）
        self.game.player_units()
    }

    /// 技能文本供给（tooltip 刀下行）：桥的 AbilityStrings 查表直通——
    /// 桥侧行 → w3proto 条目（物理隔离的转换臂，shops 同款）
    fn ability_texts(&mut self) -> Vec<w3proto::AbilityTextEntry> {
        self.game
            .ability_texts()
            .into_iter()
            .map(|r| w3proto::AbilityTextEntry {
                code: r.code,
                level: r.level,
                name: r.name,
                tip: r.tip,
                ubertip: r.ubertip,
                hotkey: r.hotkey,
            })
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
                    .map(|(item, price, stock, max, name)| w3proto::ShopEntry {
                        item,
                        price,
                        stock,
                        max,
                        name,
                    })
                    .collect(),
            })
            .collect()
    }
}

/// 6.83d 的原生人类槽为 1..5 / 7..11；0/6 以及图中 BO[0]/CO[0]
/// 后续使用的 13/14 为两方电脑，12/15 为中立。网络座位始终为 0..9。
///
/// 换装刀后这组数组兼任**宿主缺省基线**（[`world_player_layout`]）：
/// w3i 只对在册人类有发言权，非人类槽（DotA 电脑 0/6 脚本自建）的
/// 座位/队号是图行为事实——**勿按 w3i 势力掩码推导非人类槽队号**：
/// 掩码对非人类槽撒谎（6.83d slot 6 掩码属近卫、实为天灾电脑，学技
/// 窗探针实证 0/6 名下有泉水/商店，队号改中立即索敌破坏）。
const DOTA_OWNERS: [Option<u8>; 16] = [
    None,
    Some(0),
    Some(1),
    Some(2),
    Some(3),
    Some(4),
    None,
    Some(5),
    Some(6),
    Some(7),
    Some(8),
    Some(9),
    None,
    None,
    None,
    None,
];
const DOTA_TEAMS: [u8; 16] = [0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 2, 0, 1, 2];

pub fn dota_player_layout() -> w3bridge::PlayerLayout {
    w3bridge::PlayerLayout::new(DOTA_OWNERS, DOTA_TEAMS).expect("固定 DotA 槽位配置合法")
}

/// config/main 前注入玩家身份；不把两方电脑冒充为第十一/十二名真人。
/// （DotA 专用基线——泛化版见 [`configure_slots`]，coverage/dota_map
/// 诊断链仍走本函数）
pub fn configure_dota_slots(g: &mut w3bridge::ScriptedGame<'_>) {
    for slot in 0..16usize {
        let (state, control) = match slot {
            0 | 6 => (
                w3jassvm::SlotState::Playing,
                w3jassvm::PlayerControl::Computer,
            ),
            1..=5 | 7..=11 => (w3jassvm::SlotState::Playing, w3jassvm::PlayerControl::User),
            _ => (w3jassvm::SlotState::Empty, w3jassvm::PlayerControl::None),
        };
        g.set_player_slot_state(slot, state);
        g.set_player_control(slot, control);
    }
    g.set_local_player(1);
}

/// w3i 人类槽枚举（世界侧槽位换装刀的单一事实源）：`(原生槽, 座位, 队)`——
/// 人类按 id 升序枚举成座位（0 起连续——w3i 玩家号 1..15 不直接当座位用，
/// 传输层按 0..SLOT_COUNT 认座）；队 = 所在势力按首现序映射 0/1（Match
/// `last_seen` 视野记忆恒两份——三组以上如实拒），不在任何势力的人类
/// 自成尾组（同受二组上限）。Match 槽布局（[`match_layout`]）与世界侧
/// `PlayerLayout` 同源消费本枚举——两侧座位/队号不漂移是闸与回灌对位
/// 的前提（chat/panels/controller_flips 全走 `native(player)` 逆映射）。
///
/// 人类 id 必须落在 VM 16 槽空间（0..16）——越界 = 坏图如实拒（座位可
/// 枚举但世界侧无处安放，两侧一起拒胜过错位挂接）。DotA 6.83d 实测
/// w3i 恰 10 人（#1-5 近卫 / #7-11 天灾）——枚举与原硬编码逐位同形。
fn human_slots(info: &w3formats::w3i::MapInfo) -> Result<Vec<(i32, u8, u8)>, String> {
    let mut humans: Vec<&w3formats::w3i::PlayerInfo> = info
        .players
        .iter()
        .filter(|p| p.kind == w3formats::w3i::player_type::HUMAN)
        .collect();
    humans.sort_unstable_by_key(|p| p.id);
    if humans.len() > w3net::SLOT_COUNT {
        return Err(format!(
            "w3i 人类玩家 {} 人超出传输槽容量 {}（SLOT_COUNT）",
            humans.len(),
            w3net::SLOT_COUNT
        ));
    }
    if let Some(p) = humans.iter().find(|p| !(0..16).contains(&p.id)) {
        return Err(format!(
            "w3i 人类玩家号 {} 越出 VM 16 槽空间（坏图如实拒）",
            p.id
        ));
    }
    // 组键：所属势力下标；不在任何势力（编辑器总会分组，防御面）= 尾键。
    // 位掩码按玩家号移位——id 越界（≥32/负数，坏图）checked_shl 落 None
    // 即不命中，归尾组不炸
    let group_of = |p: &w3formats::w3i::PlayerInfo| -> usize {
        info.forces
            .iter()
            .position(|f| {
                1u32.checked_shl(p.id as u32)
                    .is_some_and(|m| f.players_bitmask & m != 0)
            })
            .unwrap_or(info.forces.len())
    };
    let mut order: Vec<usize> = Vec::new(); // 组键首现序 → 队号
    let slots = humans
        .into_iter()
        .enumerate()
        .map(|(seat, p)| {
            let key = group_of(p);
            let team = match order.iter().position(|&k| k == key) {
                Some(i) => i as u8,
                None => {
                    order.push(key);
                    (order.len() - 1) as u8
                }
            };
            (p.id, seat as u8, team)
        })
        .collect();
    if order.len() > 2 {
        return Err(format!(
            "w3i 人类分属 {} 组势力，超出二队视野模型（Match last_seen 恒两份；多势力归后续刀）",
            order.len()
        ));
    }
    Ok(slots)
}

/// 由 w3i 推导对局网络槽布局（serve 12 槽换装刀）：`(座位, 队)` 序列——
/// [`human_slots`] 的消费面之一（Match 侧）；超 12 人如实拒
/// （`w3net::SLOT_COUNT` 传输玩家池容量——观察位另走 12..=15 独立池）
pub fn match_layout(
    info: &w3formats::w3i::MapInfo,
) -> Result<Vec<(w3proto::PlayerId, u8)>, String> {
    Ok(human_slots(info)?
        .into_iter()
        .map(|(_, seat, team)| (seat, team))
        .collect())
}

/// 由 w3i 推导世界侧槽布局（世界侧槽位换装刀，203 余量①的兑现）：
/// [`DOTA_OWNERS`]/[`DOTA_TEAMS`] 宿主缺省为基，w3i 在册人类覆写
/// （原生槽 → 网络座位 + 势力队号）。非 w3i 槽保缺省——DotA 电脑
/// 0/6/13/14 脚本自建无 w3i 事实，缺省队号即图行为事实（见
/// [`DOTA_OWNERS`] 文档）。DotA 6.83d 下与 [`dota_player_layout`]
/// 逐位同形 = 行为保持（真图语料锁钉）。
pub fn world_player_layout(
    info: &w3formats::w3i::MapInfo,
) -> Result<w3bridge::PlayerLayout, String> {
    let mut owners = DOTA_OWNERS;
    let mut teams = DOTA_TEAMS;
    for (native, seat, team) in human_slots(info)? {
        owners[native as usize] = Some(seat);
        teams[native as usize] = team;
    }
    w3bridge::PlayerLayout::new(owners, teams).map_err(|e| e.to_string())
}

/// config/main 前注入玩家身份（世界侧槽位换装刀泛化）：w3i 在册玩家为
/// 准——人类 Playing+User、COMPUTER Playing+Computer、中立/救援 Empty
/// （不占对局座）；w3i 缺席槽保 DotA 宿主缺省（0/6 两方电脑，图行为
/// 事实——同 [`DOTA_TEAMS`] 的告诫），余槽 Empty。本地视点 = 首位
/// 人类（DotA 同为 1，行为保持）。DotA 6.83d 下与 [`configure_dota_slots`]
/// 逐槽同形。
pub fn configure_slots(g: &mut w3bridge::ScriptedGame<'_>, info: &w3formats::w3i::MapInfo) {
    for slot in 0..16i32 {
        let (state, control) = match info.players.iter().find(|p| p.id == slot) {
            Some(p) => match p.kind {
                w3formats::w3i::player_type::HUMAN => {
                    (w3jassvm::SlotState::Playing, w3jassvm::PlayerControl::User)
                }
                w3formats::w3i::player_type::COMPUTER => (
                    w3jassvm::SlotState::Playing,
                    w3jassvm::PlayerControl::Computer,
                ),
                // 中立/救援不占对局座（与座位枚举只收 HUMAN 一致）
                _ => (w3jassvm::SlotState::Empty, w3jassvm::PlayerControl::None),
            },
            // w3i 缺席 = 脚本自建槽，保 DotA 宿主缺省
            None => match slot {
                0 | 6 => (
                    w3jassvm::SlotState::Playing,
                    w3jassvm::PlayerControl::Computer,
                ),
                _ => (w3jassvm::SlotState::Empty, w3jassvm::PlayerControl::None),
            },
        };
        g.set_player_slot_state(slot as usize, state);
        g.set_player_control(slot as usize, control);
    }
    let local = info
        .players
        .iter()
        .filter(|p| p.kind == w3formats::w3i::player_type::HUMAN)
        .map(|p| p.id)
        .min()
        .unwrap_or(1);
    g.set_local_player(local.clamp(0, 15) as usize);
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
/// 选择圈泵程 → 按脚本归属查英雄 → 逐槽 select（EVENT_PLAYER_UNIT_SELECTED +
/// 英雄册登记）→ 进场泵。返回逐网络座位 (座位, VM 句柄)。
///
/// 旧的 speed/HP/前五过滤会把 e00R/e011/ugho 当英雄，不能沿用。
/// 只接纳存活、有目录英雄标记且所有者已经对应该座位的单位，缺员报错，
/// 不修改单位所有者。自动聊天和 AI 仍属于辅助编排，不能代表真人对局。
pub fn enter_assisted_heroes(
    g: &mut w3bridge::ScriptedGame<'_>,
) -> Result<Vec<(u8, w3jassvm::Handle)>, String> {
    // 6.83d 的 RI2 在初始化后 14s 才打开 B0；G52 在此之前拒绝 -random。
    // 旧链在两拍后发命令，实际从未选出英雄。等待 15s 后再模拟玩家输入，
    // 不直接改脚本全局标志。
    for _ in 0..300 {
        g.step().map_err(|e| format!("模式段泵：{e}"))?;
    }
    for player in 0..10u8 {
        let native = g
            .player_layout()
            .native(player)
            .ok_or("缺少玩家的原生槽位")?;
        g.chat(native, "-random")
            .map_err(|e| format!("-random 注入槽 {native}：{e:?}"))?;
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
        (0..10u8)
            .map(|player| {
                let e = w
                    .entities
                    .iter()
                    .find(|e| {
                        e.is_alive()
                            && e.owner == Some(player)
                            && e.team == player / 5
                            && e.unit_definition
                                .is_some_and(|d| d.base.class.is_some_and(|c| c.is_hero))
                    })
                    .ok_or_else(|| {
                        format!(
                            "辅助选人失败：座位 {player} 无脚本归属的存活英雄；禁止普通单位补位"
                        )
                    })?;
                let handle = vm.handle_of_world(e.id).ok_or("英雄缺少 VM 句柄")?;
                Ok((player, handle))
            })
            .collect::<Result<_, String>>()?
    };
    if circle.is_empty() {
        return Err("选人圈为空：无英雄候补（team0/1 皆空？）".to_string());
    }
    for (slot, h) in circle.iter() {
        let native = g
            .player_layout()
            .native(*slot)
            .ok_or("缺少玩家的原生槽位")?;
        g.select_unit(native, *h)
            .map_err(|e| format!("槽 {slot} select 失败：{e:?}"))?;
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
    scripted_match_impl(map, game_dir, heroes, true)
}

/// **裸组装**（真人聊天链 e2e 用）：不注入 `-ap`、无英雄进场——模式
/// 选择完全交给真人聊天（`Client::chat` → Pump::chat → VM 聊天触发器）。
/// 生产 serve 不用本入口（默认链仍逐槽注入 `-ap`，翻转归聊天链验收后）
pub fn scripted_match_raw(
    map: &Path,
    game_dir: &Path,
) -> Result<Option<(Match, ScriptedServeInfo)>, String> {
    scripted_match_impl(map, game_dir, false, false)
}

fn scripted_match_impl(
    map: &Path,
    game_dir: &Path,
    heroes: bool,
    inject_mode: bool,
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
    // S3 物品名：脚本文本快照（后续 script_bytes 被 move 进解析链）
    let script_text = String::from_utf8_lossy(&script_bytes).into_owned();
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
    // serve 12 槽换装：对局槽布局与世界侧 PlayerLayout 同源由 w3i 推导
    // （199 组局刀备好的 new_scripted_with_slots 在此接线；世界侧换装刀
    // 把 dota_player_layout 硬编码一并换装——两侧同 human_slots 枚举，
    // 座位/队号不漂移）。放 config/main 之前——布局非法（超容量/超二队/
    // 玩家号越界）早失败，不白跑脚本前奏
    let layout = match_layout(&map_data.info)?;
    let world_layout = world_player_layout(&map_data.info)?;
    let mut game_data =
        w3objdata::GameData::open(game_dir).map_err(|e| format!("游戏数据目录：{e:?}"))?;
    game_data.overlay_map(arc);
    let unit_data = game_data
        .unit_catalog(map_data.objects.units.as_ref())
        .map_err(|e| format!("单位目录：{e:?}"))?;
    let mut item_data = game_data
        .item_catalog(map_data.objects.items.as_ref())
        .map_err(|e| format!("物品目录：{e:?}"))?;
    let ability_data = game_data
        .ability_catalog(map_data.objects.abilities.as_ref())
        .map_err(|e| format!("技能目录：{e:?}"))?;
    // 三围层联查（第二百零二刀）：物品携带技能里 AIab 族的和——必须
    // 在 ability_catalog 定稿后（覆盖链可能改 abilList/Data 槽）
    item_data.apply_attribute_bonuses(&ability_data);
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
    // 地图边界注入（192 刀 QP1 进场地基）：playable = w3i 相机边界，
    // entire 外扩 640（5 格边界带——DotA playable 118×120 vs 全图 128×128
    // 的差；假设档记档）。InitMapRects（config 前）要拿到真值——全图
    // enter 注册（QP1 进场流/K1 记录）自此可触发
    {
        let cb = map_data.info.camera_bounds;
        let (minx, miny, maxx, maxy) = (
            cb[0].min(cb[4]),
            cb[1].min(cb[5]),
            cb[2].max(cb[6]),
            cb[3].max(cb[7]),
        );
        // 相机边界（Blizzard.j InitMapRects 的 playable 源——margin 640
        // 外扩后覆盖 DotA 边界带的选圈/酒馆区，QP1 全图 enter 自此可触发）
        vm.set_camera_bounds(minx, miny, maxx, maxy);
        // GetPlayableMapRect/GetEntireMapRect 槽（真图 InitMapRects 不走
        // 它们，其他地图惯例面保留）
        vm.set_map_bounds(minx, miny, maxx, maxy, 640.0);
    }
    let g = w3bridge::ScriptedGame::with_unit_data_and_layout(
        vm,
        world,
        Some(map_data.terrain),
        unit_data,
        world_layout,
    )
    .with_item_catalog(&item_data)
    // S3 物品名：图脚本 dummy↔物品字面量表（Recipe_Definitions——
    // 货架 h0XX dummy → 真物品，shop_catalogs 显示层取名用）
    .with_dummy_item_map(&w3objdata::parse_shop_item_map(&script_text))
    .with_abilities(&ability_data)
    // 技能文本侧表（tooltip 刀）：AbilityStrings 级联（238 刀）——
    // 泵供给查表源；缺席 = HUD 回退 4CC
    .with_ability_strings(&game_data.ability_strings());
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
    // G2 破坏物进世界（GAMEPLAY.md 刀表）：doo 放置 x 破坏物目录直读
    // （302）——树实体/寻路遮挡/哈希自此成立；目录读失败降级（精简安装
    // 无 DestructableData = 无树，诚实缺位不阻断组装链）
    if let Some(doo) = &map_data.doodads {
        // 图内 w3b 合并册（G1b——B0xx 脚本树模板真值源）：None=无修改表
        // 直通基表；种子/模板同册（创建树与预置树同真值口径）
        match game_data.destructible_catalog_with_mods(map_data.objects.destructibles.as_ref()) {
            Ok((catalog, _)) => g = g.with_doodads(doo, &catalog),
            Err(e) => println!("破坏物   : 目录读失败降级无树（{e}）"),
        }
    }
    configure_slots(&mut g, &map_data.info);
    // gameplay constants（XP 门槛/分摊圈/三围加成键）
    if let Some(misc_bytes) = misc_bytes {
        g.apply_misc(&w3objdata::MiscData::parse(&misc_bytes));
    }
    g.call("config").map_err(|e| format!("config：{e}"))?;
    g.call("main").map_err(|e| format!("main：{e}"))?;
    // 聊天触发器注册在 0.01s 初始化计时器上：先泵两拍再注入模式指令
    g.step().map_err(|e| format!("预热 1：{e}"))?;
    g.step().map_err(|e| format!("预热 2：{e}"))?;
    // 裸组装（真人聊天链）不注入：模式选择留给真人聊天（Pump::chat 路径）
    if inject_mode {
        for slot in 0..=11u8 {
            g.chat(slot, "-ap")
                .map_err(|e| format!("-ap 注入槽 {slot}：{e}"))?;
        }
    }
    // 英雄进场链（heroes 旗）：选人流程贯通——进场 select + AI 开拔。
    // 世界 id 在复活后会换（38 刀 spawn 语义），消费方按 is_alive 过滤
    let (hero_ids, entry_tick) = if heroes {
        let circle = enter_assisted_heroes(&mut g)?;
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
        Match::new_scripted_with_slots(
            handle,
            Box::new(ScriptedPump {
                game: g,
                control_shadow: Default::default(),
            }),
            layout,
        )
        .with_map_hash(w3proto::map_fingerprint(
            &std::fs::read(map).map_err(|e| format!("地图指纹：{e}"))?,
        )),
        info,
    )))
}
