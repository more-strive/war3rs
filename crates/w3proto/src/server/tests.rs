//! 下行线格式往返与坏负载拒收：关键帧/增量/终局/Welcome 尾追位/
//! 残影位 0/1 纪律/计数上限，及增量合并语义（先删后插、关键帧覆盖）。

use std::collections::BTreeMap;

use crate::apply_snapshot;
use crate::{
    ClientMsg, Delta, EntityKind, EntityState, GameEvent, ProtoError, ServerMsg, Snapshot,
};

#[test]
fn server_msg_roundtrip() {
    let m = ServerMsg::Snapshot(Snapshot {
        tick: 42,
        entities: vec![
            EntityState {
                id: 1,
                kind: EntityKind::Hero,
                team: 1,
                x: -100,
                y: 200,
                hp: 500,
                max_hp: 600,
                mana: 284,
                max_mana: 400,
                ghost: false,
                illusion: false,
                action: Default::default(),
                facing: 255,
            },
            // 残影：冻结的最后所见（建筑走出视野后仍留在客户端画面上）
            EntityState {
                id: 2,
                kind: EntityKind::Ancient,
                team: 1,
                x: 500,
                y: -200,
                hp: 1200,
                max_hp: 2000,
                mana: 0,
                max_mana: 0,
                ghost: true,
                illusion: true,
                action: Default::default(),
                facing: 255,
            },
        ],
        events: vec![
            GameEvent::Damage {
                source: 1,
                target: 2,
                amount: 33,
            },
            GameEvent::Died {
                unit: 2,
                killer: None,
            },
        ],
    });
    assert_eq!(ServerMsg::decode(&m.encode()).unwrap(), m);
    let m = ServerMsg::GameOver { winner: 0 };
    assert_eq!(ServerMsg::decode(&m.encode()).unwrap(), m);
}

#[test]
fn delta_roundtrip_and_apply() {
    let d = Delta {
        tick: 77,
        removed: vec![5, 6],
        upsert: vec![EntityState {
            id: 7,
            kind: EntityKind::Melee,
            team: 0,
            x: 10,
            y: -20,
            hp: 300,
            max_hp: 550,
            mana: 10,
            max_mana: 60,
            ghost: false,
            illusion: false,
            action: Default::default(),
            facing: 255,
        }],
        events: vec![GameEvent::Damage {
            source: 7,
            target: 0,
            amount: 45,
        }],
    };
    let msg = ServerMsg::Delta(d.clone());
    assert_eq!(ServerMsg::decode(&msg.encode()).unwrap(), msg);

    // 合并语义：先删后插；关键帧重建覆盖全部
    let mut state = BTreeMap::new();
    apply_snapshot(
        &mut state,
        &Snapshot {
            tick: 1,
            entities: vec![
                EntityState {
                    id: 5,
                    kind: EntityKind::Melee,
                    team: 0,
                    x: 0,
                    y: 0,
                    hp: 1,
                    max_hp: 1,
                    mana: 0,
                    max_mana: 0,
                    ghost: false,
                    illusion: false,
                    action: Default::default(),
                    facing: 255,
                },
                EntityState {
                    id: 7,
                    kind: EntityKind::Melee,
                    team: 0,
                    x: 0,
                    y: 0,
                    hp: 1,
                    max_hp: 1,
                    mana: 0,
                    max_mana: 0,
                    ghost: false,
                    illusion: false,
                    action: Default::default(),
                    facing: 255,
                },
            ],
            events: vec![],
        },
    );
    d.apply_to(&mut state);
    assert!(!state.contains_key(&5), "removed 应被删除");
    assert_eq!(state[&7].hp, 300, "upsert 应覆盖");
    assert_eq!(state.len(), 1);
}

#[test]
fn delta_decoder_rejects_oversized_counts() {
    // tag=4, tick, removed 计数 65535（> 4096）
    let bad = vec![4u8, 0, 0, 0, 0, 0xFF, 0xFF];
    assert!(matches!(
        ServerMsg::decode(&bad),
        Err(ProtoError::TooMany { cap: 4096, .. })
    ));
}

#[test]
fn ghost_flag_must_be_zero_or_one() {
    // 手工拼一条 Snapshot：单个实体记录，末位残影标志 = 2（只允许 0/1）
    let mut buf = vec![2u8]; // tag = Snapshot
    buf.extend_from_slice(&0u32.to_le_bytes()); // tick
    buf.extend_from_slice(&1u16.to_le_bytes()); // 实体数
    buf.extend_from_slice(&7u32.to_le_bytes()); // id
    buf.push(1); // kind = Ancient
    buf.push(0); // team
    buf.extend_from_slice(&0i16.to_le_bytes()); // x
    buf.extend_from_slice(&0i16.to_le_bytes()); // y
    buf.extend_from_slice(&0u32.to_le_bytes()); // hp
    buf.extend_from_slice(&0u32.to_le_bytes()); // max_hp
    buf.extend_from_slice(&0u32.to_le_bytes()); // mana
    buf.extend_from_slice(&0u32.to_le_bytes()); // max_mana
    buf.push(2); // ghost = 2：非法取值
    buf.push(0); // illusion = 0（切片④）
    buf.push(0); // action = Stand
    buf.push(0); // facing = 0
    buf.extend_from_slice(&0u16.to_le_bytes()); // 事件数 = 0
    assert!(matches!(
        ServerMsg::decode(&buf),
        Err(ProtoError::BadTag(2))
    ));
    // 记录内第 27 字节 = 残影位（mana/max_mana 自 3.14 起在 max_hp 之后）：
    // 合法取值必须能解回 ghost=true（其后 action/facing 两字节补 0/0）
    buf[7 + 26] = 1;
    let ServerMsg::Snapshot(s) = ServerMsg::decode(&buf).unwrap() else {
        panic!("合法负载必须可解");
    };
    assert!(s.entities[0].ghost);
}

#[test]
fn entity_types_roundtrip_and_oversized_rejected() {
    // 类型册（R3 收口）：静态属性首见下行——rawcode 是 4CC 的 u32 直读
    // （i32::from_be_bytes(*b"hfoo") 同口径）
    let m = ServerMsg::EntityTypes(vec![
        (1, u32::from_be_bytes(*b"Hamg")),
        (7, u32::from_be_bytes(*b"hfoo")),
    ]);
    let bytes = m.encode();
    // 形状锁：tag + u16 计数 + 每对 8 B（id + rawcode）
    assert_eq!(bytes.len(), 1 + 2 + 8 * 2);
    assert_eq!(ServerMsg::decode(&bytes).unwrap(), m);
    // 空表合法（服务器只在有首见实体时才发，但空帧不得炸）
    let m = ServerMsg::EntityTypes(vec![]);
    assert_eq!(ServerMsg::decode(&m.encode()).unwrap(), m);

    // 计数上限与实体/事件同纪律：超 4096 即坏负载
    let bad = vec![6u8, 0xFF, 0xFF];
    assert!(matches!(
        ServerMsg::decode(&bad),
        Err(ProtoError::TooMany { cap: 4096, .. })
    ));
    // 截断（声明两条只给一对的载荷）：Truncated 而不是 panic
    let cut = &bytes[..bytes.len() - 4];
    assert!(ServerMsg::decode(cut).is_err());
}

#[test]
fn spectator_welcome_and_join_spectate_roundtrip() {
    // 上行：JoinSpectate 与 Join 同款名字负载，只差 tag=3
    let m = ClientMsg::JoinSpectate {
        name: "看戏".into(),
    };
    assert_eq!(ClientMsg::decode(&m.encode()).unwrap(), m);

    // 下行：Welcome 尾追 spectator 一字节（tag+player+tick_rate+hero+bool = 11B）
    let w = ServerMsg::Welcome {
        player: 6,
        tick_rate: 20,
        hero: 0, // 观察位哨兵：不指挥任何实体
        spectator: true,
        map_hash: 0,
    };
    assert_eq!(w.encode().len(), 19);
    assert_eq!(ServerMsg::decode(&w.encode()).unwrap(), w);
    let w = ServerMsg::Welcome {
        player: 0,
        tick_rate: 20,
        hero: 3,
        spectator: false,
        map_hash: 0,
    };
    assert_eq!(ServerMsg::decode(&w.encode()).unwrap(), w);

    // 手工拼 Welcome：spectator = 2（照 ghost 位纪律，非法取值拒收）
    let mut buf = vec![1u8]; // tag = Welcome
    buf.push(6); // player
    buf.extend_from_slice(&20u32.to_le_bytes()); // tick_rate
    buf.extend_from_slice(&0u32.to_le_bytes()); // hero
    buf.push(2); // spectator = 2：非法取值
    assert!(matches!(
        ServerMsg::decode(&buf),
        Err(ProtoError::BadTag(2))
    ));
    buf[10] = 1;
    buf.extend_from_slice(&0u64.to_le_bytes());
    let ServerMsg::Welcome {
        hero, spectator, ..
    } = ServerMsg::decode(&buf).unwrap()
    else {
        panic!("合法负载必须可解");
    };
    assert!(spectator);
    assert_eq!(hero, 0);
}

#[test]
fn player_units_roundtrip_and_cap() {
    use crate::PlayerUnits;
    use crate::server::PLAYER_UNITS_CAP;
    let m = ServerMsg::PlayerUnits(PlayerUnits {
        units: vec![201, 202, 264],
    });
    let bytes = m.encode();
    assert_eq!(ServerMsg::decode(&bytes).unwrap(), m);
    // 截断拒收（声明三只只给两只的载荷）
    assert!(ServerMsg::decode(&bytes[..bytes.len() - 4]).is_err());
    // 超容量拒收（> PLAYER_UNITS_CAP）
    let bad = {
        let mut b = vec![10u8];
        b.extend_from_slice(&((PLAYER_UNITS_CAP + 1) as u16).to_le_bytes());
        b
    };
    assert!(ServerMsg::decode(&bad).is_err());
}

#[test]
fn cooldowns_roundtrip_cap_and_view_replace() {
    use crate::{Cooldowns, server::COOLDOWN_CAP};
    let m = ServerMsg::Cooldowns(Cooldowns {
        hero: 134,
        entries: vec![
            (i32::from_be_bytes(*b"A0LK"), 27, 54),
            (i32::from_be_bytes(*b"AItb"), 3, 30),
        ],
        items: vec![(2, 40, 80)],
    });
    let bytes = m.encode();
    assert_eq!(bytes[0], 14, "tag 14（PlayerResources 下一个空闲位）");
    assert_eq!(ServerMsg::decode(&bytes).unwrap(), m);
    // 截断拒收（声明两条只给一条的载荷：一条 12B）
    assert!(ServerMsg::decode(&bytes[..bytes.len() - 12]).is_err());
    // 超容量拒收（> COOLDOWN_CAP）
    let bad = {
        let mut b = vec![14u8];
        b.extend_from_slice(&134u32.to_le_bytes());
        b.push((COOLDOWN_CAP + 1) as u8);
        b
    };
    assert!(ServerMsg::decode(&bad).is_err());
    // view 侧：整表覆盖语义（后一条顶掉前一条全集；空表清空）
    let mut v = crate::ClientView::new();
    v.apply(&m);
    assert_eq!(
        v.cooldowns.get(&i32::from_be_bytes(*b"A0LK")),
        Some(&(27, 54))
    );
    v.apply(&ServerMsg::Cooldowns(Cooldowns {
        hero: 134,
        entries: vec![(i32::from_be_bytes(*b"A0LK"), 26, 54)],
        items: vec![(2, 39, 80)],
    }));
    assert_eq!(v.cooldown_items, vec![(2, 39, 80)], "物品格 join 到位");
    assert_eq!(v.cooldowns.len(), 1, "整表覆盖：旧条目不残留");
    v.apply(&ServerMsg::Cooldowns(Cooldowns {
        hero: 134,
        entries: vec![],
        items: vec![],
    }));
    assert!(v.cooldown_items.is_empty(), "空表物品格同步清空");
    assert!(v.cooldowns.is_empty(), "空表 = 冷却全部结束");
}

#[test]
fn player_resources_roundtrip_and_negative() {
    use crate::PlayerResources;
    // 负值环回（JASS i32 全域：脚本可写出负金——客户端如实显示，
    // 不在编解码层猜钳制）
    let m = ServerMsg::PlayerResources(PlayerResources {
        gold: -25,
        lumber: 5000,
        food_used: 5,
        food_cap: 10,
    });
    let bytes = m.encode();
    assert_eq!(bytes[0], 13, "tag 13（HeroPanel 族下一个空闲位）");
    assert_eq!(ServerMsg::decode(&bytes).unwrap(), m);
    // 截断拒收（四元少一字节即残帧）
    assert!(ServerMsg::decode(&bytes[..bytes.len() - 4]).is_err());
    // view 侧：定向覆盖（后一条顶前一条，选人期也照收）
    let mut v = crate::ClientView::new();
    v.apply(&m);
    assert_eq!(
        v.resources,
        Some(PlayerResources {
            gold: -25,
            lumber: 5000,
            food_used: 5,
            food_cap: 10
        })
    );
    v.apply(&ServerMsg::PlayerResources(PlayerResources {
        gold: 900,
        ..Default::default()
    }));
    assert_eq!(v.resources.map(|r| r.gold), Some(900), "每条覆盖前值");
}

#[test]
fn hero_panel_roundtrip_and_caps() {
    use crate::HeroPanel;
    let m = ServerMsg::HeroPanel(HeroPanel {
        hero: 134,
        skill_points: 2,
        abilities: vec![
            (i32::from_be_bytes(*b"A0LK"), 3),
            (i32::from_be_bytes(*b"Aamk"), 0),
        ],
        items: vec![(1, i32::from_be_bytes(*b"ckg "), 3)],
        stats: (18, 24, 15),
        mana_costs: vec![100, 0],
        // 战斗属性四件（333 余量·数据半边）：护甲 4.6 → ×10 量化
        damage: (13, 14),
        armor_deci: 46,
        move_speed: 295,
        level: 6,
    });
    let bytes = m.encode();
    assert_eq!(ServerMsg::decode(&bytes).unwrap(), m);
    // 耗魔行尾追：1 计数字节 + 2×4B（其后还有战斗四件 4+4+4+4+1B）
    assert_eq!(bytes[bytes.len() - 26], 2, "尾追计数字节=2");
    // 战斗四件再尾追 17B：等级在末字节
    assert_eq!(bytes[bytes.len() - 1], 6, "等级=尾字节");
    // 截断拒收（声明两条技能只给一条的载荷）
    assert!(ServerMsg::decode(&bytes[..bytes.len() - 5]).is_err());
    // 技能计数超上限（>16）拒收（学技余量 4 字节在技能计数前）
    let bad = {
        let mut b = vec![7u8];
        b.extend_from_slice(&134u32.to_le_bytes());
        b.extend_from_slice(&2u32.to_le_bytes());
        b.push(17);
        b
    };
    assert!(matches!(
        ServerMsg::decode(&bad),
        Err(ProtoError::TooMany { cap: 16, .. })
    ));
    // 物品计数超上限（>6）拒收：合法技能 0 条 + 物品 7 条
    let bad = {
        let mut b = vec![7u8];
        b.extend_from_slice(&134u32.to_le_bytes());
        b.extend_from_slice(&2u32.to_le_bytes());
        b.push(0);
        b.push(7);
        b
    };
    assert!(matches!(
        ServerMsg::decode(&bad),
        Err(ProtoError::TooMany { cap: 6, .. })
    ));
}

#[test]
fn shop_catalog_roundtrip_and_cap() {
    use crate::{ShopCatalog, ShopEntry};
    let m = ServerMsg::ShopCatalog(ShopCatalog {
        shop: 77,
        entries: vec![
            ShopEntry {
                item: i32::from_be_bytes(*b"cklg"),
                price: 90,
                stock: 2,
                max: 4,
                name: "Claws of Attack".to_string(),
            },
            ShopEntry {
                item: i32::from_be_bytes(*b"cket"),
                price: 250,
                stock: 0,
                max: 1,
                name: String::new(),
            },
        ],
    });
    let bytes = m.encode();
    assert_eq!(ServerMsg::decode(&bytes).unwrap(), m);
    assert!(
        ServerMsg::decode(&bytes[..bytes.len() - 4]).is_err(),
        "截断拒收"
    );
    // 条目超上限（>24）拒收
    let bad = {
        let mut b = vec![8u8];
        b.extend_from_slice(&77u32.to_le_bytes());
        b.push(25);
        b
    };
    assert!(matches!(
        ServerMsg::decode(&bad),
        Err(ProtoError::TooMany { cap: 24, .. })
    ));
}

#[test]
fn scoreboard_roundtrip_strings_and_caps() {
    use crate::Scoreboard;
    let m = ServerMsg::Scoreboard(Scoreboard {
        title: "DotA - 计分板".into(), // 混合宽度 UTF-8
        rows: 12,
        cols: 9,
        cells: vec![
            (0, 0, "玩家".into()),
            (0, 1, "K".into()),
            (1, 0, "NEVERMORE".into()),
            (1, 1, "7".into()),
        ],
    });
    let bytes = m.encode();
    assert_eq!(ServerMsg::decode(&bytes).unwrap(), m);
    assert!(
        ServerMsg::decode(&bytes[..bytes.len() - 2]).is_err(),
        "截断拒收"
    );
    // 格计数超上限（>256）拒收
    let bad = {
        let mut b = vec![9u8];
        b.push(0); // 空标题
        b.push(12);
        b.push(9);
        b.extend_from_slice(&257u16.to_le_bytes());
        b
    };
    assert!(matches!(
        ServerMsg::decode(&bad),
        Err(ProtoError::TooMany { cap: 256, .. })
    ));
    // 超长文本发送侧按字符边界截断（不产生半截 UTF-8）
    let long = "长".repeat(200); // 3B/字 → 600B，钳 120B = 40 字
    let m = ServerMsg::Scoreboard(Scoreboard {
        title: long,
        ..Default::default()
    });
    let ServerMsg::Scoreboard(back) = ServerMsg::decode(&m.encode()).unwrap() else {
        panic!()
    };
    assert_eq!(back.title.chars().count(), 40, "120 字节 = 40 个三字节汉字");
    assert!(
        back.title.chars().all(|c| c == '长'),
        "无替换符（截断在字符边界）"
    );
}

#[test]
fn chat_roundtrip_and_truncated_rejected() {
    let m = ServerMsg::Chat {
        player: 7,
        text: "-ap".to_string(),
    };
    let bytes = m.encode();
    assert_eq!(ServerMsg::decode(&bytes).unwrap(), m);
    // 截断拒收（声明的文本长度长于实给载荷）
    assert!(ServerMsg::decode(&bytes[..bytes.len() - 2]).is_err());
    // 空文本合法（上行 Enter 空行不发，但协议面不该替业务层设限）
    let m = ServerMsg::Chat {
        player: 0,
        text: String::new(),
    };
    assert_eq!(ServerMsg::decode(&m.encode()).unwrap(), m);
}

/// 技能文本下行（tooltip 刀 + S6 热键半边）：往返含空/满文本两形
/// （热键缺席=空串同形）+ 截断拒 + 上限拒
#[test]
fn ability_texts_roundtrip_and_cap() {
    use crate::{AbilityTextEntry, ServerMsg};
    let m = ServerMsg::AbilityTexts {
        entries: vec![
            AbilityTextEntry {
                code: i32::from_be_bytes(*b"Aamk"),
                level: 3,
                name: "Attribute Bonus".into(),
                tip: "Attribute Bonus - [Level 3]".into(),
                ubertip: "Gives a total of 6 points, with <Aamk,DataA3> per level".into(),
                hotkey: "B".into(),
            },
            AbilityTextEntry {
                code: i32::from_be_bytes(*b"A0BF"),
                level: 1,
                ..Default::default()
            },
        ],
    };
    let bytes = m.encode();
    assert_eq!(ServerMsg::decode(&bytes).unwrap(), m);
    assert!(
        ServerMsg::decode(&bytes[..bytes.len() - 3]).is_err(),
        "截断拒收"
    );
    // 条目超上限拒收（>24）
    let mut bad = vec![12u8, 25];
    bad.extend_from_slice(&1u32.to_le_bytes());
    assert!(matches!(
        ServerMsg::decode(&bad),
        Err(ProtoError::TooMany { cap: 24, .. })
    ));
}

/// 幻象位同 ghost 纪律：只认 0/1，非法值拒收（切片④）
#[test]
fn illusion_flag_must_be_zero_or_one() {
    // 复用 ghost 测试的骨架：ghost=0 合法，illusion=2 非法
    let mut buf = vec![2u8]; // Snapshot
    buf.extend_from_slice(&0u32.to_le_bytes()); // tick
    buf.extend_from_slice(&1u16.to_le_bytes()); // 实体数
    buf.extend_from_slice(&7u32.to_le_bytes()); // id
    buf.push(1); // kind = Ancient
    buf.push(0); // team
    buf.extend_from_slice(&0i16.to_le_bytes());
    buf.extend_from_slice(&0i16.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes()); // hp
    buf.extend_from_slice(&0u32.to_le_bytes()); // max_hp
    buf.extend_from_slice(&0u32.to_le_bytes()); // mana
    buf.extend_from_slice(&0u32.to_le_bytes()); // max_mana
    buf.push(0); // ghost = 0
    buf.push(2); // illusion = 2：非法取值
    buf.push(0); // action
    buf.push(0); // facing
    buf.extend_from_slice(&0u16.to_le_bytes()); // 事件数
    assert!(matches!(
        ServerMsg::decode(&buf),
        Err(ProtoError::BadTag(2))
    ));
    // 记录内第 28 字节 = 幻象位：合法取值解回 illusion=true
    buf[7 + 27] = 1;
    let ServerMsg::Snapshot(s) = ServerMsg::decode(&buf).unwrap() else {
        panic!("合法负载必须可解");
    };
    assert!(s.entities[0].illusion);
}

/// 破坏物下行往返（轨道⑪ G3 下行腿）：静态册逐字段 + 4CC/数值位型往返
/// + 存活位 0/1 纪律 + 死亡增量 + 计数上限拒收
#[test]
fn destructables_roundtrip_and_discipline() {
    let entry = |id: u32, alive: bool| crate::DestructibleEntry {
        id,
        kind: i32::from_be_bytes(*b"ATtr"),
        variation: 3,
        x: -100,
        y: 200,
        z: 1,
        hp: 50,
        alive,
    };
    let m = ServerMsg::Destructables(crate::Destructables {
        entries: vec![entry(0, true), entry(7, false)],
    });
    let back = ServerMsg::decode(&m.encode()).unwrap();
    assert_eq!(back, m, "静态册逐字段往返");
    if let ServerMsg::Destructables(d) = &back {
        assert_eq!(
            d.entries[0].kind,
            i32::from_be_bytes(*b"ATtr"),
            "4CC 位型往返"
        );
        assert!(!d.entries[1].alive);
    } else {
        panic!("应为静态册");
    }

    let delta = ServerMsg::DestructableDelta(crate::DestructableDelta {
        killed: vec![0, 3, 9],
        born: vec![entry(7, true), entry(8, false)],
    });
    assert_eq!(ServerMsg::decode(&delta.encode()).unwrap(), delta);

    // 存活位非法值拒收（ghost 位纪律同款）：负载尾部 alive=2
    let mut bad = ServerMsg::Destructables(crate::Destructables {
        entries: vec![entry(0, true)],
    })
    .encode();
    let last = bad.len() - 1;
    bad[last] = 2;
    assert!(matches!(
        ServerMsg::decode(&bad),
        Err(ProtoError::BadTag(2))
    ));

    // 计数上限：count 超容即 TooMany（头 3 字节后无负载体也先拒计数）
    let mut over = vec![15u8];
    over.extend_from_slice(&((crate::DESTRUCTABLES_CAP + 1) as u16).to_le_bytes());
    assert!(matches!(
        ServerMsg::decode(&over),
        Err(ProtoError::TooMany {
            what: "破坏物条目",
            ..
        })
    ));
    let mut over = vec![16u8];
    over.extend_from_slice(&((crate::DESTRUCT_KILL_CAP + 1) as u16).to_le_bytes());
    assert!(matches!(
        ServerMsg::decode(&over),
        Err(ProtoError::TooMany {
            what: "破坏物死亡条目",
            ..
        })
    ));
}

/// 地面物品册往返（G4 地面物品下行）：逐字段 + 4CC 位型 + 空表 + 计数
/// 上限拒收
#[test]
fn ground_items_roundtrip_and_discipline() {
    let m = ServerMsg::GroundItems(crate::GroundItems {
        entries: vec![
            crate::GroundItemEntry {
                id: 90_017,
                code: i32::from_be_bytes(*b"rde1"),
                x: -100,
                y: 200,
            },
            crate::GroundItemEntry {
                id: 90_018,
                code: i32::from_be_bytes(*b"ratc"),
                x: 1,
                y: -2,
            },
        ],
    });
    let back = ServerMsg::decode(&m.encode()).unwrap();
    assert_eq!(back, m, "地面物品册逐字段往返");
    if let ServerMsg::GroundItems(g) = &back {
        assert_eq!(
            g.entries[0].code,
            i32::from_be_bytes(*b"rde1"),
            "4CC 位型往返"
        );
    } else {
        panic!("应为地面物品册");
    }

    // 空表照常往返（拾取清空那拍要发）
    assert_eq!(
        ServerMsg::decode(&ServerMsg::GroundItems(crate::GroundItems { entries: vec![] }).encode())
            .unwrap(),
        ServerMsg::GroundItems(crate::GroundItems { entries: vec![] })
    );

    // 计数上限：count 超容即 TooMany
    let mut over = vec![17u8];
    over.extend_from_slice(&((crate::GROUND_ITEMS_CAP + 1) as u16).to_le_bytes());
    assert!(matches!(
        ServerMsg::decode(&over),
        Err(ProtoError::TooMany {
            what: "地面物品条目",
            ..
        })
    ));
}
