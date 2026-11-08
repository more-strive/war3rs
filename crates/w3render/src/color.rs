//! 颜色：一个不依赖 GPU 类型的最小 RGBA，以及全项目唯一的调色板。
//!
//! 渲染层刻意不用 `bevy_color` 做中间表示：颜色要先在**无 bevy 的路径**上算出来
//! （headless 出 PNG 做视觉回归），所以它必须是本 crate 自己的类型，
//! 到 Bevy 边界再一次性转 `Color`。

/// 0..=255 的 RGBA，直通用 sRGB 字节（与 PNG 一致，Bevy 侧按 sRGB 解释）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const TRANSPARENT: Self = Self::rgba(0, 0, 0, 0);

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    #[allow(clippy::self_named_constructors)] // `Rgba::rgba(..)` 读起来比 `new_rgba` 自然
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const fn to_array(self) -> [u8; 4] {
        [self.r, self.g, self.b, self.a]
    }

    /// 线性插值（`t` 先夹到 0..=1，越界不产生绕回）
    pub fn lerp(a: Self, b: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
        Self {
            r: mix(a.r, b.r),
            g: mix(a.g, b.g),
            b: mix(a.b, b.b),
            a: mix(a.a, b.a),
        }
    }

    /// 按系数调亮度（>1 提亮，<1 压暗），用于坡度光照
    pub fn shaded(self, k: f32) -> Self {
        let f = |v: u8| (v as f32 * k).clamp(0.0, 255.0).round() as u8;
        Self {
            r: f(self.r),
            g: f(self.g),
            b: f(self.b),
            a: self.a,
        }
    }
}

/// 阵营色：v0 只有两队。红/蓝是 RTS 的默认对立色，
/// 且**仅按阵营区分**——不要引入"红涨绿跌"那套金融语义，这是战场不是盘口。
pub const TEAM_COLORS: [Rgba; 2] = [
    Rgba::rgb(0xd0, 0x52, 0x4a), // 0 西侧：朱红
    Rgba::rgb(0x4a, 0x86, 0xd0), // 1 东侧：钢蓝
];

/// 自己的英雄描边（金），让"哪个是我"在满屏色块里一眼可辨
pub const SELF_OUTLINE: Rgba = Rgba::rgb(0xf2, 0xc4, 0x4a);
/// 商店/酒馆描边（青铜，223 余量①）：店与单位同为 Script 色块时靠
/// 体积+这圈描边认出「这栋可点」——青铜落在金的自家描边旁边不混淆
pub const SHOP_OUTLINE: Rgba = Rgba::rgb(0xb8, 0x7a, 0x2e);
/// 商店/酒馆填充（石青铜）：店不画队伍色——队伍色回答「谁的兵」，
/// 建筑回答「这是结构不是部队」，两个问题别用同一个颜色（选中环
/// 白/自家金/店青铜三色语义互斥，同款纪律）
pub const SHOP_FILL: Rgba = Rgba::rgb(0x6e, 0x54, 0x2e);

/// 地面物品图标（G4 交互腿）：暖金——与自英雄描边同族但更深，压单位层
/// 之下也醒目；真图标 BLP 归美术链余量
pub const GROUND_ITEM: Rgba = Rgba::rgb(0xd8, 0xa8, 0x3c);
/// 血条底色 / 血条
pub const HP_BACK: Rgba = Rgba::rgb(0x14, 0x14, 0x16);
pub const HP_FILL: Rgba = Rgba::rgb(0x5f, 0xc9, 0x5a);
/// 高亮（选中/受击闪烁）
pub const FLASH: Rgba = Rgba::rgb(0xff, 0xf2, 0xd0);
/// 选中环：白亮，和金色"自己的描边"区分开——
/// 金描边回答"这是我的单位"，白环回答"我当前选了它"，两个问题别用同一个颜色
pub const SELECT_RING: Rgba = Rgba::rgb(0xf4, 0xf6, 0xf2);
/// 移动落点标记：绿
pub const MOVE_MARK: Rgba = Rgba::rgb(0x6f, 0xd0, 0x78);
/// 攻击落点标记：橙红
pub const ATTACK_MARK: Rgba = Rgba::rgb(0xe8, 0x6c, 0x4a);
/// 施法瞄准指示（S6-W3）：AoE 范围圈 + 单位目标脚圈——琥珀色，
/// 与移动绿/攻击橙红/选中白三色语义互斥（瞄准回答「这一下落哪」）
pub const AIM_RING: Rgba = Rgba::rgb(0xe8, 0xb4, 0x3a);
/// 伤害飘字
pub const DAMAGE_TEXT: Rgba = Rgba::rgb(0xff, 0x6b, 0x5e);
/// 阵亡飘字
pub const DEATH_TEXT: Rgba = Rgba::rgb(0xd8, 0xd0, 0xc0);
/// 迷雾残影：石灰色。残影不是"淡出的当前状态"，是一段冻结的记忆——
/// 它不闪烁、不更新血条，颜色也要和一切实况拉开距离
pub const GHOST: Rgba = Rgba::rgb(0x8a, 0x8f, 0x99);

/// 地形分层色（自低到高）。高度按地图相对高差归一化后查表。
///
/// 这组色值是照着洛丹伦夏天那种"深水—河岸—草甸—枯草—裸岩"的观感调的，
/// 目的不是还原暴雪贴图，而是**让高差和可走性一眼可读**：
/// 水面与陆地的色相差最大，陆地内部靠明度递进。
const GROUND_RAMP: [Rgba; 5] = [
    Rgba::rgb(0x2f, 0x3d, 0x26), // 低洼湿地
    Rgba::rgb(0x44, 0x58, 0x31), // 草地
    Rgba::rgb(0x5e, 0x6b, 0x3c), // 高草/荒芜
    Rgba::rgb(0x77, 0x74, 0x54), // 枯土
    Rgba::rgb(0x8f, 0x8a, 0x78), // 裸岩
];

/// 地表类型色板：按 `TilePoint::ground_texture()` 的索引取色。
///
/// **不解析 tileset 语义**——ground_tilesets 里那张表是地图作者刷的顺序
/// （DotA 是 Cdrt/Cdrd/Cvin/Cgrs/Clvg/Zvin/Zbks/Ndrd/Arck 九种），
/// 硬编码"索引 3 必是草地"在下一张图上就会错。
/// 这里只保证**不同类型必然不同色**，让道路、草甸、石地、熔岩在俯视图上分得开。
/// 分辨率的极限就是地块（128 世界单位）——原版地形贴图也是这个粒度。
const TILE_PALETTE: [Rgba; 9] = [
    Rgba::rgb(0x44, 0x58, 0x31), // 草甸
    Rgba::rgb(0x5a, 0x4c, 0x33), // 深土
    Rgba::rgb(0x3c, 0x4e, 0x34), // 林下
    Rgba::rgb(0x6c, 0x74, 0x42), // 亮草
    Rgba::rgb(0x60, 0x36, 0x2c), // 熔岩/红土
    Rgba::rgb(0x34, 0x48, 0x3a), // 阴暗灌丛
    Rgba::rgb(0x70, 0x68, 0x58), // 砖石
    Rgba::rgb(0x7e, 0x6e, 0x4e), // 踩实的土路
    Rgba::rgb(0x68, 0x68, 0x64), // 裸岩
];

/// 地表类型 → 色。索引越界（保护图可能引用未声明的地块）时按取模回退，
/// 绝不返回黑色——那会在地图上凭空长出"洞"。
pub fn tile_color(index: u8) -> Rgba {
    TILE_PALETTE[index as usize % TILE_PALETTE.len()]
}

/// 深水 → 浅水。色相比陆地拉得足够远，但明度不压到黑：
/// 太深的蓝会和大片绿地打架，看着像挖了个洞。
const WATER_DEEP: Rgba = Rgba::rgb(0x17, 0x3b, 0x5c);
const WATER_SHALLOW: Rgba = Rgba::rgb(0x3a, 0x7d, 0xa8);

/// 高度归一化值（0..=1）→ 地表色（未叠光照/水）
pub fn ground_color(h01: f32) -> Rgba {
    let h = h01.clamp(0.0, 1.0) * (GROUND_RAMP.len() - 1) as f32;
    let i = (h as usize).min(GROUND_RAMP.len() - 2);
    Rgba::lerp(GROUND_RAMP[i], GROUND_RAMP[i + 1], h - i as f32)
}

/// 水深归一化值（0 = 岸边，1 = 最深）→ 水色
pub fn water_color(depth01: f32) -> Rgba {
    Rgba::lerp(WATER_SHALLOW, WATER_DEEP, depth01)
}

/// 地图外/无地形：纯黑，作为边框
pub const VOID: Rgba = Rgba::rgb(0x0a, 0x0c, 0x0f);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lerp_endpoints_are_exact() {
        let a = Rgba::rgb(10, 20, 30);
        let b = Rgba::rgb(200, 210, 220);
        assert_eq!(Rgba::lerp(a, b, 0.0), a);
        assert_eq!(Rgba::lerp(a, b, 1.0), b);
    }

    #[test]
    fn lerp_clamps_out_of_range_t() {
        let a = Rgba::rgb(0, 0, 0);
        let b = Rgba::rgb(100, 100, 100);
        // 越界不得绕回成"反向插值"
        assert_eq!(Rgba::lerp(a, b, -3.0), a);
        assert_eq!(Rgba::lerp(a, b, 9.0), b);
    }

    #[test]
    fn shaded_saturates_instead_of_wrapping() {
        // u8 乘系数若不夹取会溢出绕回（255 * 2 = 254），表现为地图上随机黑洞
        assert_eq!(Rgba::rgb(200, 200, 200).shaded(4.0).r, 255);
        assert_eq!(Rgba::rgb(200, 200, 200).shaded(-1.0).r, 0);
    }

    #[test]
    fn ground_ramp_covers_whole_range_monotonically() {
        let mut prev = ground_color(0.0).r;
        for i in 1..=100 {
            let c = ground_color(i as f32 / 100.0);
            assert!(c.r >= prev, "地表亮度应随高度单调不减（i={i}）");
            prev = c.r;
        }
    }

    #[test]
    fn ramp_clamps_beyond_unit_interval() {
        assert_eq!(ground_color(-5.0), ground_color(0.0));
        assert_eq!(ground_color(5.0), ground_color(1.0));
    }
}
