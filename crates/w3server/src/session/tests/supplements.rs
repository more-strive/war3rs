//! 下行伴随族（客户端壳 supplements）：定向/变更才发的慢变编成数据——
//! PlayerUnits/HeroPanel/ShopCatalog/Scoreboard/AbilityTexts 五泵测族，
//! 自 `tests.rs` 迁出（体量门禁刀；authority/chat/… 同族目录；
//! Pump 路径迁层改 crate::——原 super::super 在二层模块内指向 session）。

use super::*;

/// 本玩家单位列表下发（酒馆选人链）：变更才发、按玩家定向
#[test]
fn player_units_sends_on_change_only() {
    struct UnitsPump {
        calls: usize,
    }
    impl crate::Pump for UnitsPump {
        fn pump(&mut self, _world: &Arc<Mutex<World>>) -> Vec<SimEvent> {
            Vec::new()
        }
        fn player_units(&mut self) -> Vec<(PlayerId, Vec<EntityId>)> {
            self.calls += 1;
            match self.calls {
                1 | 2 => vec![(0, vec![201, 264])],
                3 => vec![(0, vec![201, 264, 302])],
                _ => vec![],
            }
        }
    }
    let world = Arc::new(std::sync::Mutex::new(World::empty(
        w3sim::Arena::from_cells(64, 64, vec![1; 64 * 64]),
    )));
    let mut m = Match::new_scripted(world, Box::new(UnitsPump { calls: 0 }));
    for p in 0..10u8 {
        m.drain(p);
    }
    let has_units = |msgs: &[ServerMsg]| {
        msgs.iter().find_map(|x| match x {
            ServerMsg::PlayerUnits(p) => Some(p.units.clone()),
            _ => None,
        })
    };
    // 第一拍：列表到达玩家 0（且只有玩家 0——定向）
    m.tick();
    assert_eq!(
        has_units(&m.drain(0)).expect("首拍应下列表"),
        vec![201, 264]
    );
    assert!(has_units(&m.drain(1)).is_none(), "单位列表按玩家定向");
    // 第二拍：同值重复 → 抑制
    m.tick();
    assert!(has_units(&m.drain(0)).is_none(), "同值列表不该重发");
    // 第三拍：英雄出生列表变化 → 下发
    m.tick();
    assert_eq!(
        has_units(&m.drain(0)).expect("变更应下发"),
        vec![201, 264, 302]
    );
}

/// 玩家资源下发（W5 资源下行）：变更才发（被动收入/购买触发重发）、
/// 按玩家定向（观察位/他人不收）、同值抑制
#[test]
fn player_resources_sends_on_change_only() {
    struct ResPump {
        calls: usize,
    }
    impl crate::Pump for ResPump {
        fn pump(&mut self, _world: &Arc<Mutex<World>>) -> Vec<SimEvent> {
            Vec::new()
        }
        fn resources(&mut self) -> Vec<(PlayerId, w3proto::PlayerResources)> {
            self.calls += 1;
            let base = w3proto::PlayerResources {
                gold: 875,
                lumber: 5000,
                food_used: 0,
                food_cap: 10,
            };
            match self.calls {
                // 第一/二拍同值；第三拍被动收入 +1 金；其后清空（终态）
                1 | 2 => vec![(0, base), (1, base)],
                3 => vec![(0, w3proto::PlayerResources { gold: 876, ..base })],
                _ => vec![],
            }
        }
    }
    let world = Arc::new(std::sync::Mutex::new(World::empty(
        w3sim::Arena::from_cells(64, 64, vec![1; 64 * 64]),
    )));
    let mut m = Match::new_scripted(world, Box::new(ResPump { calls: 0 }));
    for p in 0..10u8 {
        m.drain(p);
    }
    let res_of = |msgs: &[ServerMsg]| {
        msgs.iter().find_map(|x| match x {
            ServerMsg::PlayerResources(r) => Some(*r),
            _ => None,
        })
    };
    // 第一拍：两名玩家各自收到自己的资源（定向）
    m.tick();
    assert_eq!(
        res_of(&m.drain(0)).map(|r| r.gold),
        Some(875),
        "首拍应下资源"
    );
    assert_eq!(
        res_of(&m.drain(1)).map(|r| r.gold),
        Some(875),
        "定向：玩家 1 收到自己的"
    );
    // 第二拍：同值 → 抑制
    m.tick();
    assert!(res_of(&m.drain(0)).is_none(), "同值资源不该重发");
    // 第三拍：金 +1（被动收入粒度）→ 重发
    m.tick();
    assert_eq!(
        res_of(&m.drain(0)).map(|r| r.gold),
        Some(876),
        "变更（收入 +1 金）应重发"
    );
}

/// 英雄冷却下发（W5 冷却下行）：变更才发（每 tick 递减近乎恒变——
/// 本测用静态泵值锁对拍语义）、按玩家定向、空表也发（清空那拍）
#[test]
fn hero_cooldowns_sends_on_change_including_clear() {
    struct CdPump {
        calls: usize,
    }
    impl crate::Pump for CdPump {
        fn pump(&mut self, _world: &Arc<Mutex<World>>) -> Vec<SimEvent> {
            Vec::new()
        }
        fn cooldowns(&mut self) -> Vec<(PlayerId, w3proto::Cooldowns)> {
            self.calls += 1;
            let storm = w3proto::Cooldowns {
                hero: 9,
                entries: vec![(i32::from_be_bytes(*b"A0LK"), 27, 54)],
                items: vec![(2, 40, 80)],
            };
            match self.calls {
                1 | 2 => vec![(0, storm)],
                3 => vec![(
                    0,
                    w3proto::Cooldowns {
                        hero: 9,
                        entries: vec![(i32::from_be_bytes(*b"A0LK"), 26, 54)],
                        items: vec![(2, 39, 80)],
                    },
                )],
                4 => vec![(
                    0,
                    w3proto::Cooldowns {
                        hero: 9,
                        entries: vec![],
                        items: vec![],
                    },
                )],
                _ => vec![],
            }
        }
    }
    let world = Arc::new(std::sync::Mutex::new(World::empty(
        w3sim::Arena::from_cells(64, 64, vec![1; 64 * 64]),
    )));
    let mut m = Match::new_scripted(world, Box::new(CdPump { calls: 0 }));
    for p in 0..10u8 {
        m.drain(p);
    }
    let cds_of = |msgs: &[ServerMsg]| {
        msgs.iter().find_map(|x| match x {
            ServerMsg::Cooldowns(c) => Some(c.entries.clone()),
            _ => None,
        })
    };
    // 第一拍：全集到达（定向）
    m.tick();
    assert_eq!(
        cds_of(&m.drain(0)),
        Some(vec![(i32::from_be_bytes(*b"A0LK"), 27, 54)]),
        "首拍应下冷却全集"
    );
    assert!(cds_of(&m.drain(1)).is_none(), "冷却按玩家定向");
    // 第二拍：同值 → 抑制
    m.tick();
    assert!(cds_of(&m.drain(0)).is_none(), "同值冷却不重发");
    // 第三拍：剩余 27→26（递减粒度）→ 重发
    m.tick();
    assert_eq!(
        cds_of(&m.drain(0)),
        Some(vec![(i32::from_be_bytes(*b"A0LK"), 26, 54)]),
        "递减即变更应重发"
    );
    // 第四拍：空表（全冷却结束）→ 发（清空那拍客户端遮罩全隐）
    m.tick();
    assert_eq!(cds_of(&m.drain(0)), Some(vec![]), "空表清空要发");
    // 第五拍：泵停报 → 缓存仍是空表 → 抑制
    m.tick();
    assert!(cds_of(&m.drain(0)).is_none(), "空表对拍稳定后不重发");
}

/// 英雄面板下发（3.14 第二件）：变更才发、缓存抑制重复
#[test]
fn hero_panel_sends_on_change_only() {
    use w3proto::HeroPanel;
    /// 带拍次的 stub 泵：第 1 拍给 v1、第 2 拍重复 v1、第 3 拍升级 v2
    struct PanelPump {
        calls: usize,
    }
    impl crate::Pump for PanelPump {
        fn pump(&mut self, _world: &Arc<Mutex<World>>) -> Vec<SimEvent> {
            Vec::new()
        }
        fn panels(&mut self) -> Vec<(PlayerId, HeroPanel)> {
            self.calls += 1;
            let ab = |lvl: u8| HeroPanel {
                hero: 7,
                skill_points: 0,
                abilities: vec![(i32::from_be_bytes(*b"A000"), lvl)],
                items: vec![],
                // 230 刀字段：本测只锁面板「变更才发」节拍，三围零值即可
                stats: (0, 0, 0),
                mana_costs: vec![],
                // 333 战斗属性四件：同上——只锁节拍，零值即可（level 面板
                // 口径恒 ≥1，取 1 守不变量；31fde70 同形复发之补）
                damage: (0, 0),
                armor_deci: 0,
                move_speed: 0,
                level: 1,
            };
            match self.calls {
                1 | 2 => vec![(0, ab(1))],
                3 => vec![(0, ab(2))],
                _ => vec![],
            }
        }
    }
    let world = Arc::new(std::sync::Mutex::new(World::empty(
        w3sim::Arena::from_cells(64, 64, vec![1; 64 * 64]),
    )));
    let mut m = Match::new_scripted(world, Box::new(PanelPump { calls: 0 }));
    for p in 0..10u8 {
        m.drain(p);
    }
    let has_panel = |msgs: &[ServerMsg]| {
        msgs.iter().find_map(|x| match x {
            ServerMsg::HeroPanel(p) => Some(p.clone()),
            _ => None,
        })
    };
    // 第一拍：v1 到达玩家 0（且只有玩家 0——定向）
    m.tick();
    assert_eq!(
        has_panel(&m.drain(0)).expect("首拍应下面板").abilities[0].1,
        1
    );
    assert!(has_panel(&m.drain(1)).is_none(), "面板按玩家定向");
    // 第二拍：同值重复 → 抑制
    m.tick();
    assert!(has_panel(&m.drain(0)).is_none(), "同值面板不该重发");
    // 第三拍：升级 v2 → 下发
    m.tick();
    assert_eq!(
        has_panel(&m.drain(0)).expect("变更应下发").abilities[0].1,
        2
    );
}

/// 商店目录广播（客户端商店面 v1）：变更才发、全玩家广播、观察位不发
#[test]
fn shop_catalog_broadcast_on_change() {
    use w3proto::{ShopCatalog, ShopEntry};
    struct ShopPump {
        calls: usize,
    }
    impl crate::Pump for ShopPump {
        fn pump(&mut self, _world: &Arc<Mutex<World>>) -> Vec<SimEvent> {
            Vec::new()
        }
        fn shops(&mut self) -> Vec<ShopCatalog> {
            self.calls += 1;
            let entry = |stock: u8| ShopEntry {
                item: i32::from_be_bytes(*b"cklg"),
                price: 90,
                stock,
                max: 4,
                name: String::new(),
            };
            match self.calls {
                1 | 2 => vec![ShopCatalog {
                    shop: 3,
                    entries: vec![entry(2)],
                }],
                3 => vec![ShopCatalog {
                    shop: 3,
                    entries: vec![entry(1)],
                }],
                _ => vec![],
            }
        }
    }
    let world = Arc::new(std::sync::Mutex::new(World::new_single_lane_3v3()));
    let mut m = Match::new_scripted(world, Box::new(ShopPump { calls: 0 }));
    m.join_observer(12);
    for p in 0..10u8 {
        m.drain(p);
    }
    m.drain(12);
    let catalog = |msgs: &[ServerMsg]| {
        msgs.iter().find_map(|x| match x {
            ServerMsg::ShopCatalog(c) => Some(c.clone()),
            _ => None,
        })
    };
    m.tick();
    let got = catalog(&m.drain(0)).expect("首拍广播目录");
    assert_eq!(got.entries[0].stock, 2);
    assert!(catalog(&m.drain(5)).is_none(), "雾外店铺不能收到库存");
    assert!(catalog(&m.drain(12)).is_none(), "观察位不发");
    m.tick();
    assert!(catalog(&m.drain(0)).is_none(), "同值抑制");
    m.tick();
    assert_eq!(
        catalog(&m.drain(0)).expect("售出变更应广播").entries[0].stock,
        1
    );
}

/// 计分板：变更才发、显式收件玩家、观察位不发。
#[test]
fn scoreboard_broadcast_on_change() {
    use w3proto::Scoreboard;
    struct BoardPump {
        calls: usize,
    }
    impl crate::Pump for BoardPump {
        fn pump(&mut self, _world: &Arc<Mutex<World>>) -> Vec<SimEvent> {
            Vec::new()
        }
        fn scoreboards(&mut self) -> Vec<(w3proto::PlayerId, Scoreboard)> {
            self.calls += 1;
            let board = match self.calls {
                1 | 2 => Some(Scoreboard {
                    title: "SCORE".into(),
                    rows: 1,
                    cols: 1,
                    cells: vec![(0, 0, "1".into())],
                }),
                3 => Some(Scoreboard {
                    title: "SCORE".into(),
                    rows: 1,
                    cols: 1,
                    cells: vec![(0, 0, "2".into())],
                }),
                _ => None,
            };
            board.map(|b| (0, b)).into_iter().collect()
        }
    }
    let world = Arc::new(std::sync::Mutex::new(World::empty(
        w3sim::Arena::from_cells(64, 64, vec![1; 64 * 64]),
    )));
    let mut m = Match::new_scripted(world, Box::new(BoardPump { calls: 0 }));
    m.join_observer(12);
    for p in 0..10u8 {
        m.drain(p);
    }
    m.drain(12);
    let board = |msgs: &[ServerMsg]| {
        msgs.iter().find_map(|x| match x {
            ServerMsg::Scoreboard(b) => Some(b.clone()),
            _ => None,
        })
    };
    m.tick();
    assert_eq!(board(&m.drain(0)).expect("首拍下榜").cells[0].2, "1");
    assert!(board(&m.drain(7)).is_none(), "他人本地板不得广播");
    assert!(board(&m.drain(12)).is_none(), "观察位不发");
    m.tick();
    assert!(board(&m.drain(0)).is_none(), "同值抑制");
    m.tick();
    assert_eq!(board(&m.drain(0)).expect("变更应广播").cells[0].2, "2");
}

/// 技能文本伴随发射（tooltip 刀）：供给条目全局去重（(code,level) 一发
/// 到位）+ 广播 slots 与观察位 + 升级换级号补发新级
#[test]
fn ability_texts_broadcast_once_per_level() {
    use crate::Pump;
    use std::sync::{Arc, Mutex};
    use w3proto::AbilityTextEntry;
    struct TextPump {
        level: std::sync::Arc<std::sync::atomic::AtomicU8>,
    }
    impl Pump for TextPump {
        fn pump(&mut self, _world: &Arc<Mutex<w3sim::World>>) -> Vec<w3sim::SimEvent> {
            Vec::new()
        }
        fn ability_texts(&mut self) -> Vec<AbilityTextEntry> {
            let level = self.level.load(std::sync::atomic::Ordering::Relaxed);
            vec![AbilityTextEntry {
                code: i32::from_be_bytes(*b"Aamk"),
                level,
                name: "Attribute Bonus".into(),
                tip: String::new(),
                ubertip: format!("level {level} points"),
                // hotkey 字段（6027fdc/288 刀热键下行）漏改本初始化——
                // 其圈定门禁不含 w3server 的 compile 破窗，随 291 刀机械补
                hotkey: String::new(),
            }]
        }
    }
    let level = std::sync::Arc::new(std::sync::atomic::AtomicU8::new(1));
    let world = Arc::new(std::sync::Mutex::new(w3sim::World::empty(
        w3sim::Arena::from_cells(64, 64, vec![1; 64 * 64]),
    )));
    let mut m = Match::new_scripted(
        world,
        Box::new(TextPump {
            level: level.clone(),
        }),
    );
    for p in 0..10u8 {
        m.drain(p);
    }
    let texts = |msgs: &[ServerMsg]| -> Vec<AbilityTextEntry> {
        msgs.iter()
            .flat_map(|x| match x {
                ServerMsg::AbilityTexts { entries } => entries.clone(),
                _ => Vec::new(),
            })
            .collect()
    };
    // 首拍：L1 一发（玩家 0 收到）
    m.tick();
    let got = texts(&m.drain(0));
    assert_eq!(got.len(), 1, "首拍发 L1");
    assert_eq!(got[0].level, 1);
    // 再拍：同 (code,level) 去重抑制
    m.tick();
    assert!(texts(&m.drain(0)).is_empty(), "同键抑制");
    m.tick();
    assert!(texts(&m.drain(0)).is_empty(), "持续抑制");
    // 升级（泵供给 L3）：新级号补发
    level.store(3, std::sync::atomic::Ordering::Relaxed);
    m.tick();
    let got = texts(&m.drain(0));
    assert_eq!(got.len(), 1, "新级号补发");
    assert_eq!(got[0].level, 3);
}
