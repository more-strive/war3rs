//! war3map.w3i —— 地图信息（版本、名称、玩家/势力、规则配置）
//!
//! 字段序与版本分支对齐 w3x2lni frontend_w3i.lua（事实标准实现）：
//! 版本 18 = RoC，25+ = TFT，28+ = 1.31（脚本类型），31+ = 1.32（含 2 个未知字段）。
//! **v18 的尾部只有三段表**（升级 / 科技 / 随机单位组）——随机**物品**组是 TFT
//! 新增的第四段，RoC 文件到第三段就结束（`war3.mpq` 88 张官方 RoC 图逐张恰好
//! 耗尽即证；无条件读第四段会让它们全部报「数据不足」）。
//! 文本可能是 `TRIGSTR_xxx` 引用（war3map.wts），此处返回原始串，wts 解析在后续版本接入。

use crate::{Reader, Result};

/// w3i 标志位（CONFIG 区）
pub mod w3i_flag {
    pub const HIDE_MINIMAP_PREVIEW: u32 = 1 << 0;
    pub const CUSTOM_ALLY: u32 = 1 << 1;
    pub const MELEE_MAP: u32 = 1 << 2;
    pub const LARGE_MAP: u32 = 1 << 3;
    pub const MASKED_AREA_SHOW_TERRAIN: u32 = 1 << 4;
    pub const FIXED_FORCE_SETTING: u32 = 1 << 5;
    pub const CUSTOM_FORCE: u32 = 1 << 6;
    pub const CUSTOM_TECHTREE: u32 = 1 << 7;
    pub const CUSTOM_ABILITY: u32 = 1 << 8;
    pub const CUSTOM_UPGRADE: u32 = 1 << 9;
    pub const MAP_MENU_MARK: u32 = 1 << 10;
    pub const SHOW_WAVE_ON_CLIFF: u32 = 1 << 11;
    pub const SHOW_WAVE_ON_ROLLING: u32 = 1 << 12;
    /// 启用水体染色：`water_rgba` 才被引擎用来乘到水色上（R5.4 实证自 HiveWE
    /// `map_info.water_tinting = flags & 0x10000`）。置位才乘，不置位时那 4 个
    /// 字节是编辑器留下的惰性值，不去动它
    pub const WATER_TINTING: u32 = 1 << 16;
}

/// 玩家类型
pub mod player_type {
    pub const HUMAN: i32 = 1;
    pub const COMPUTER: i32 = 2;
    pub const NEUTRAL: i32 = 3;
    pub const RESCUABLE: i32 = 4;
}

/// 玩家种族
pub mod player_race {
    pub const HUMAN: i32 = 1;
    pub const ORC: i32 = 2;
    pub const UNDEAD: i32 = 3;
    pub const NIGHT_ELF: i32 = 4;
}

/// 势力标志
pub mod force_flag {
    pub const ALLY: u32 = 1 << 0;
    pub const ALLY_WIN: u32 = 1 << 1;
    pub const SHARE_VISIBLE: u32 = 1 << 3;
    pub const SHARE_CONTROL: u32 = 1 << 4;
    pub const SHARE_ADVANCE: u32 = 1 << 5;
}

#[derive(Debug, Clone, Default)]
pub struct PlayerInfo {
    /// 玩家编号（0-15，红色=0…）
    pub id: i32,
    /// player_type
    pub kind: i32,
    /// player_race
    pub race: i32,
    /// 固定出生点（1 = 固定）
    pub fixed_start: i32,
    pub name: String,
    pub start_x: f32,
    pub start_y: f32,
    /// 低同盟掩码（bit i = 与玩家 i+1 结盟？语义按 w3i 惯例）
    pub ally_low_flag: u32,
    pub ally_high_flag: u32,
}

#[derive(Debug, Clone, Default)]
pub struct ForceInfo {
    /// force_flag 组合
    pub flags: u32,
    /// 势力包含玩家的位掩码（bit i = 玩家 i）
    pub players_bitmask: u32,
    pub name: String,
}

#[derive(Debug, Clone, Default)]
pub struct UpgradeInfo {
    pub players_bitmask: u32,
    pub id: [u8; 4],
    pub level: i32,
    pub available: i32,
}

#[derive(Debug, Clone, Default)]
pub struct TechInfo {
    pub players_bitmask: u32,
    pub id: [u8; 4],
}

#[derive(Debug, Clone, Default)]
pub struct RandomGroup {
    pub id: i32,
    pub name: String,
    pub positions: Vec<i32>,
    /// (权重, 每位置的单位 rawcode)
    pub lines: Vec<(i32, Vec<[u8; 4]>)>,
}

#[derive(Debug, Clone, Default)]
pub struct RandomItem {
    pub id: i32,
    pub name: String,
    /// 每组掉落：若干 (概率, 物品 rawcode)
    pub sets: Vec<Vec<(i32, [u8; 4])>>,
}

#[derive(Debug, Clone, Default)]
pub struct MapInfo {
    pub format_version: u32,
    /// 保存次数
    pub map_version: i32,
    pub editor_version: i32,
    /// 1.31+：四个游戏版本段
    pub war3_version: [i32; 4],
    pub name: String,
    pub author: String,
    pub description: String,
    pub recommended_players: String,
    /// 相机边界（世界坐标）
    pub camera_bounds: [f32; 8],
    pub camera_complements: [i32; 4],
    /// 地图宽（地块）
    pub width: i32,
    /// 地图高（地块）
    pub height: i32,
    /// w3i_flag 组合
    pub flags: u32,
    /// 主地块类型字符
    pub main_ground: u8,
    pub loading_screen_id: i32,
    pub loading_screen_path: String,
    pub loading_screen_text: String,
    pub loading_screen_title: String,
    pub loading_screen_subtitle: String,
    pub game_data_set: i32,
    pub prologue_path: String,
    pub prologue_text: String,
    pub prologue_title: String,
    pub prologue_subtitle: String,
    /// 地形雾类型（0=无）
    pub fog_type: i32,
    pub fog_start_z: f32,
    pub fog_end_z: f32,
    pub fog_density: f32,
    pub fog_rgba: [u8; 4],
    pub weather_id: [u8; 4],
    pub sound_environment: String,
    pub light_environment: u8,
    /// 水体染色色，**BGRA** 字节序（与 BLP 调色板同一习惯），仅在
    /// [`w3i_flag::WATER_TINTING`] 置位时有意义。
    ///
    /// 字节序证据（R5.4）：DotA 的 `flags` bit16 置位（明确开了染色），
    /// 这里读出 `[255, 0, 0, 255]`。按 RGBA 解是纯红，会把整片水染红；
    /// 按 BGRA 解是纯蓝，与该图实际的水色、以及它自带小地图上"水面比陆地
    /// 蓝一倍多、红几乎不变"的签名都对得上。见 [`Self::water_tint_rgba`]
    pub water_rgba: [u8; 4],
    /// 1.31+：0 = JASS，1 = Lua
    pub script_type: Option<i32>,
    pub players: Vec<PlayerInfo>,
    pub forces: Vec<ForceInfo>,
    pub upgrades: Vec<UpgradeInfo>,
    pub techs: Vec<TechInfo>,
    pub random_groups: Vec<RandomGroup>,
    pub random_items: Vec<RandomItem>,
}

impl MapInfo {
    /// 这张图是否启用了水体染色（`flags` bit16）
    pub fn water_tinting(&self) -> bool {
        self.flags & w3i_flag::WATER_TINTING != 0
    }

    /// 水体染色色，已从 BGRA 换到 **RGBA** 并归一化到 0..=1。
    ///
    /// 只有 [`Self::water_tinting`] 为真时调用它才有意义——否则那是编辑器
    /// 留下的惰性值（DotA 里是纯蓝的字节，但很多图的默认值并不代表作者意图）
    pub fn water_tint_rgba(&self) -> [f32; 4] {
        let [b, g, r, a] = self.water_rgba;
        [
            r as f32 / 255.0,
            g as f32 / 255.0,
            b as f32 / 255.0,
            a as f32 / 255.0,
        ]
    }
    pub fn parse(data: &[u8]) -> Result<Self> {
        let mut r = Reader::new(data);
        let format_version = r.u32()?;
        if !(18..=31).contains(&format_version) {
            return Err(crate::FormatError::UnsupportedVersion(
                format_version,
                "w3i 支持 18(RoC)/25+(TFT)～31",
            ));
        }
        let tft = format_version >= 25;

        let mut m = MapInfo {
            format_version,
            map_version: r.i32()?,
            editor_version: r.i32()?,
            ..Default::default()
        };
        if format_version >= 28 {
            for v in m.war3_version.iter_mut() {
                *v = r.i32()?;
            }
        }
        m.name = r.cstring()?;
        m.author = r.cstring()?;
        m.description = r.cstring()?;
        m.recommended_players = r.cstring()?;
        for v in m.camera_bounds.iter_mut() {
            *v = r.f32()?;
        }
        for v in m.camera_complements.iter_mut() {
            *v = r.i32()?;
        }
        m.width = r.i32()?;
        m.height = r.i32()?;
        m.flags = r.u32()?;
        m.main_ground = r.u8()?;

        if tft {
            m.loading_screen_id = r.i32()?;
            m.loading_screen_path = r.cstring()?;
            m.loading_screen_text = r.cstring()?;
            m.loading_screen_title = r.cstring()?;
            m.loading_screen_subtitle = r.cstring()?;
            m.game_data_set = r.i32()?;
            m.prologue_path = r.cstring()?;
            m.prologue_text = r.cstring()?;
            m.prologue_title = r.cstring()?;
            m.prologue_subtitle = r.cstring()?;
            m.fog_type = r.i32()?;
            m.fog_start_z = r.f32()?;
            m.fog_end_z = r.f32()?;
            m.fog_density = r.f32()?;
            m.fog_rgba = [r.u8()?, r.u8()?, r.u8()?, r.u8()?];
            m.weather_id = r.fourcc()?;
            m.sound_environment = r.cstring()?;
            m.light_environment = r.u8()?;
            m.water_rgba = [r.u8()?, r.u8()?, r.u8()?, r.u8()?];
            if format_version >= 28 {
                m.script_type = Some(r.i32()?);
            }
            if format_version >= 31 {
                r.i32()?; // 1.32 未知字段 ×2
                r.i32()?;
            }
        } else {
            // RoC：装载/序章各为 id + 3 段文本（无路径）
            m.loading_screen_id = r.i32()?;
            m.loading_screen_text = r.cstring()?;
            m.loading_screen_title = r.cstring()?;
            m.loading_screen_subtitle = r.cstring()?;
            r.i32()?; // prologue id
            m.prologue_text = r.cstring()?;
            m.prologue_title = r.cstring()?;
            m.prologue_subtitle = r.cstring()?;
        }

        // ---- 玩家 ----
        let n = r.count("玩家", 64)?;
        m.players = (0..n)
            .map(|_| {
                Ok(PlayerInfo {
                    id: r.i32()?,
                    kind: r.i32()?,
                    race: r.i32()?,
                    fixed_start: r.i32()?,
                    name: r.cstring()?,
                    start_x: r.f32()?,
                    start_y: r.f32()?,
                    ally_low_flag: r.u32()?,
                    ally_high_flag: r.u32()?,
                })
            })
            .collect::<Result<_>>()?;
        if format_version >= 31 {
            for _ in 0..n {
                r.i32()?; // 1.32 未知字段 ×2/玩家
                r.i32()?;
            }
        }

        // ---- 势力 ----
        let n = r.count("势力", 64)?;
        m.forces = (0..n)
            .map(|_| {
                Ok(ForceInfo {
                    flags: r.u32()?,
                    players_bitmask: r.u32()?,
                    name: r.cstring()?,
                })
            })
            .collect::<Result<_>>()?;

        // ---- 尾部表（旧版地图可能以 0xFF 结束，跳过余下解析） ----
        if r.peek_u8() == Some(0xFF) {
            return Ok(m);
        }
        let n = r.count("升级", 1024)?;
        m.upgrades = (0..n)
            .map(|_| {
                Ok(UpgradeInfo {
                    players_bitmask: r.u32()?,
                    id: r.fourcc()?,
                    level: r.i32()?,
                    available: r.i32()?,
                })
            })
            .collect::<Result<_>>()?;

        if r.peek_u8() == Some(0xFF) {
            return Ok(m);
        }
        let n = r.count("科技", 1024)?;
        m.techs = (0..n)
            .map(|_| {
                Ok(TechInfo {
                    players_bitmask: r.u32()?,
                    id: r.fourcc()?,
                })
            })
            .collect::<Result<_>>()?;

        if r.peek_u8() == Some(0xFF) {
            return Ok(m);
        }
        let n = r.count("随机单位组", 1024)?;
        m.random_groups = (0..n)
            .map(|_| {
                let mut g = RandomGroup {
                    id: r.i32()?,
                    name: r.cstring()?,
                    ..Default::default()
                };
                let positions = r.count("随机单位位置", 1024)?;
                g.positions = (0..positions).map(|_| r.i32()).collect::<Result<_>>()?;
                let lines = r.count("随机单位行", 1024)?;
                g.lines = (0..lines)
                    .map(|_| {
                        let chance = r.i32()?;
                        let ids = (0..positions).map(|_| r.fourcc()).collect::<Result<_>>()?;
                        Ok((chance, ids))
                    })
                    .collect::<Result<_>>()?;
                Ok(g)
            })
            .collect::<Result<_>>()?;

        // v18（RoC）到随机单位组为止——随机**物品**组表是 TFT 才有的第四段，
        // RoC 文件在前面已经耗尽（88 张官方 RoC 图逐张「恰好读完」即证）。
        if !tft {
            return Ok(m);
        }

        if r.peek_u8() == Some(0xFF) {
            return Ok(m);
        }
        let n = r.count("随机物品组", 1024)?;
        m.random_items = (0..n)
            .map(|_| {
                let mut it = RandomItem {
                    id: r.i32()?,
                    name: r.cstring()?,
                    ..Default::default()
                };
                let sets = r.count("随机物品集合", 1024)?;
                it.sets = (0..sets)
                    .map(|_| {
                        let items = r.count("随机物品", 1024)?;
                        (0..items)
                            .map(|_| {
                                let chance = r.i32()?;
                                let id = r.fourcc()?;
                                Ok((chance, id))
                            })
                            .collect::<Result<_>>()
                    })
                    .collect::<Result<_>>()?;
                Ok(it)
            })
            .collect::<Result<_>>()?;

        Ok(m)
    }

    pub fn is_melee(&self) -> bool {
        self.flags & w3i_flag::MELEE_MAP != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 构造最小合法 TFT v25 w3i
    fn build_v25() -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(&25u32.to_le_bytes());
        b.extend_from_slice(&7i32.to_le_bytes()); // map_version
        b.extend_from_slice(&6072i32.to_le_bytes()); // editor
        b.extend(b"Test Map\0");
        b.extend(b"Author\0");
        b.extend(b"Desc\0");
        b.extend(b"Any\0");
        for _ in 0..8 {
            b.extend_from_slice(&0f32.to_le_bytes()); // camera bounds
        }
        for _ in 0..4 {
            b.extend_from_slice(&0i32.to_le_bytes());
        }
        b.extend_from_slice(&64i32.to_le_bytes()); // width
        b.extend_from_slice(&64i32.to_le_bytes()); // height
        b.extend_from_slice(&(1u32 << 6).to_le_bytes()); // custom force
        b.push(b'A');
        b.extend_from_slice(&(-1i32).to_le_bytes()); // loading id
        b.extend(b"\0\0\0\0"); // 4 空串
        b.extend_from_slice(&0i32.to_le_bytes()); // game data set
        b.extend(b"\0\0\0\0"); // prologue 4 空串
        b.extend_from_slice(&0i32.to_le_bytes()); // fog type
        b.extend_from_slice(&3000f32.to_le_bytes());
        b.extend_from_slice(&5000f32.to_le_bytes());
        b.extend_from_slice(&0.5f32.to_le_bytes());
        b.extend_from_slice(&[10, 20, 30, 40]); // fog rgba
        b.extend_from_slice(b"RLrf"); // weather
        b.extend(b"\0"); // sound env 空串
        b.push(b'N'); // light
        b.extend_from_slice(&[1, 2, 3, 4]); // water rgba
                                            // 玩家 ×2
        b.extend_from_slice(&2u32.to_le_bytes());
        for (id, race) in [(0i32, 1i32), (1, 2)] {
            b.extend_from_slice(&id.to_le_bytes());
            b.extend_from_slice(&1i32.to_le_bytes()); // human
            b.extend_from_slice(&race.to_le_bytes());
            b.extend_from_slice(&1i32.to_le_bytes()); // fixed
            b.extend(b"User\0");
            b.extend_from_slice(&(100.0f32 + id as f32).to_le_bytes());
            b.extend_from_slice(&200.0f32.to_le_bytes());
            b.extend_from_slice(&0u32.to_le_bytes());
            b.extend_from_slice(&0u32.to_le_bytes());
        }
        // 势力 ×2
        b.extend_from_slice(&2u32.to_le_bytes());
        b.extend_from_slice(&(1u32).to_le_bytes()); // ally
        b.extend_from_slice(&0b11u32.to_le_bytes()); // 玩家 0、1
        b.extend(b"Force 1\0");
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend(b"Force 2\0");
        // 四个尾部表全为 0
        for _ in 0..4 {
            b.extend_from_slice(&0u32.to_le_bytes());
        }
        b
    }

    #[test]
    fn parse_v25() {
        let m = MapInfo::parse(&build_v25()).unwrap();
        assert_eq!(m.format_version, 25);
        assert_eq!(m.name, "Test Map");
        assert_eq!((m.width, m.height), (64, 64));
        assert!(m.flags & w3i_flag::CUSTOM_FORCE != 0);
        assert_eq!(m.main_ground, b'A');
        assert_eq!(&m.weather_id, b"RLrf");
        assert_eq!(m.players.len(), 2);
        assert_eq!(m.players[1].race, player_race::ORC);
        assert_eq!(m.players[1].start_x, 101.0);
        assert_eq!(m.forces.len(), 2);
        assert_eq!(m.forces[0].players_bitmask, 0b11);
        assert!(m.script_type.is_none());
        assert!(m.upgrades.is_empty());
    }

    /// 构造最小合法 RoC v18 w3i：**尾部只有三段表，没有随机物品组**
    /// （TFT 才加第四段——v18 无条件读它就会撞 EOF，88 张官方 RoC 图即此症状）
    fn build_v18() -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(&18u32.to_le_bytes());
        b.extend_from_slice(&91i32.to_le_bytes()); // map_version
        b.extend_from_slice(&4448i32.to_le_bytes()); // editor 版本（RoC 期）
        b.extend(b"RoC Map\0");
        b.extend(b"Author\0");
        b.extend(b"Desc\0");
        b.extend(b"Any\0");
        for _ in 0..8 {
            b.extend_from_slice(&0f32.to_le_bytes()); // camera bounds
        }
        for _ in 0..4 {
            b.extend_from_slice(&0i32.to_le_bytes());
        }
        b.extend_from_slice(&52i32.to_le_bytes()); // width
        b.extend_from_slice(&52i32.to_le_bytes()); // height
        b.extend_from_slice(&0x63u32.to_le_bytes()); // flags（非 melee）
        b.push(b'D'); // 洛丹伦夏
                      // RoC 分支：装载屏 / 序章各为 id + 3 段文本（无路径、无 game data set 等）
        b.extend_from_slice(&16i32.to_le_bytes());
        b.extend(b"Load text\0Load title\0Load sub\0");
        b.extend_from_slice(&0i32.to_le_bytes());
        b.extend(b"\0\0\0");
        // 玩家 ×1
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(&0i32.to_le_bytes()); // id
        b.extend_from_slice(&2i32.to_le_bytes()); // 电脑
        b.extend_from_slice(&1i32.to_le_bytes()); // human
        b.extend_from_slice(&1i32.to_le_bytes()); // fixed start
        b.extend(b"Player\0");
        b.extend_from_slice(&1856f32.to_le_bytes());
        b.extend_from_slice(&576f32.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes()); // ally low
        b.extend_from_slice(&2u32.to_le_bytes()); // ally high
                                                  // 势力 ×1
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(&0x3bu32.to_le_bytes()); // flags
        b.extend_from_slice(&0xffff_ffffu32.to_le_bytes()); // 玩家位掩码
        b.extend(b"Force\0");
        // 三段表：升级 1 / 科技 1 / 随机单位组 0 ← 到此结束（无随机物品组）
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(&0x3bu32.to_le_bytes()); // 玩家位掩码
        b.extend(b"Rhss"); // 4CC
        b.extend_from_slice(&1i32.to_le_bytes()); // level
        b.extend_from_slice(&1i32.to_le_bytes()); // available
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(&0x3bu32.to_le_bytes());
        b.extend(b"Rhme");
        b.extend_from_slice(&0u32.to_le_bytes());
        b
    }

    /// RoC v18：三段表读完即结束，**不读第四段**（随机物品组）——否则 88 张官方
    /// RoC 图全部撞 EOF（`数据不足：还需要 4 字节（剩余 0）`）
    #[test]
    fn parse_v18_roc_has_no_random_item_section() {
        let m = MapInfo::parse(&build_v18()).expect("RoC v18 应解析成功");
        assert_eq!(m.format_version, 18);
        assert_eq!(m.name, "RoC Map");
        assert_eq!((m.width, m.height), (52, 52));
        assert_eq!(m.main_ground, b'D');
        // RoC 无装载屏路径/雾/水色——那些字段不该被读到（读到就是错位）
        assert!(m.loading_screen_path.is_empty());
        assert_eq!(m.fog_rgba, [0; 4]);
        assert_eq!(m.water_rgba, [0; 4]);
        assert_eq!(m.players.len(), 1);
        assert_eq!(m.players[0].name, "Player");
        assert_eq!(m.players[0].ally_high_flag, 2);
        assert_eq!(m.forces.len(), 1);
        assert_eq!(m.upgrades.len(), 1);
        assert_eq!(&m.upgrades[0].id, b"Rhss");
        assert_eq!(m.techs.len(), 1);
        assert_eq!(&m.techs[0].id, b"Rhme");
        assert!(m.random_groups.is_empty());
        assert!(m.random_items.is_empty());
    }

    #[test]
    fn rejects_future_version() {
        let mut b = build_v25();
        b[0..4].copy_from_slice(&99u32.to_le_bytes());
        assert!(MapInfo::parse(&b).is_err());
    }
}
