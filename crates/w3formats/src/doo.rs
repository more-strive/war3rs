//! war3map.doo（装饰物/可破坏物）与 war3mapUnits.doo（预置单位/物品/出生点）
//!
//! 规格：wc3-file-formats「doo-both-formats」。经典时代 format∈{7,8}（RoC/TFT）、
//! sub∈{9,10,11}；可选字段的开关**两个文件不同**：装饰物看 format（8 才有物品表+掉落集），
//! 单位看 sub（11 才有物品表+英雄三属性，掉落集恒有）。1.32+ 变体不支持。
//! 真实样本：DotA 6.83d 的 doo 是 7/11 混合（RoC 装饰物布局）。
//!
//! `sloc`（出生点）也住在 units.doo 里；掉落集/背包/技能子表见各自结构体。

use crate::{FormatError, Reader, Result};

/// 一组掉落：若干 (物品 rawcode, 掉落概率 %)
pub type ItemDropSet = Vec<([u8; 4], i32)>;

fn read_drop_sets(r: &mut Reader) -> Result<Vec<ItemDropSet>> {
    let n = r.count("掉落集", 256)?;
    let mut sets = Vec::with_capacity(n);
    for _ in 0..n {
        let k = r.count("掉落物品", 256)?;
        let mut set = Vec::with_capacity(k);
        for _ in 0..k {
            let id = r.fourcc()?;
            let chance = r.i32()?;
            set.push((id, chance));
        }
        sets.push(set);
    }
    Ok(sets)
}

// ---------------- war3map.doo ----------------

#[derive(Debug, Clone)]
pub struct Doodad {
    pub id: [u8; 4],
    pub variation: i32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// 弧度
    pub angle: f32,
    pub scale: [f32; 3],
    /// 0=隐形可穿越 1=可见可穿越 2=普通
    pub flags: u8,
    /// 生命（经典格式按 0-255 存）
    pub life: u8,
    /// 关联随机物品表（-1 无）
    pub item_table: i32,
    pub drops: Vec<ItemDropSet>,
    /// 编辑器编号
    pub editor_id: i32,
}

/// 特殊装饰（斜坡/地形修饰，坐标为 w3e tilepoint 下标）
#[derive(Debug, Clone)]
pub struct SpecialDoodad {
    pub id: [u8; 4],
    pub variation: i32,
    pub tile_x: i32,
    pub tile_y: i32,
}

#[derive(Debug, Clone)]
pub struct DoodadFile {
    pub format_version: u32,
    pub sub_version: u32,
    pub doodads: Vec<Doodad>,
    pub special_version: u32,
    pub specials: Vec<SpecialDoodad>,
}

impl DoodadFile {
    pub fn parse(data: &[u8]) -> Result<Self> {
        let mut r = Reader::new(data);
        r.expect_magic(b"W3do", "W3do")?;
        let format_version = r.u32()?;
        let sub_version = r.u32()?;
        if !(7..=8).contains(&format_version) || !(7..=11).contains(&sub_version) {
            return Err(FormatError::UnsupportedVersion(
                format_version,
                "doo 仅支持经典 RoC/TFT（format 7/8，sub 9~11）",
            ));
        }
        // 布局由 format 决定：8=TFT 带「物品表+掉落集」；7=RoC 无。
        // DotA 6.83d 实为 7/11 混合：42 字节/条、无掉落字段（218,340 B 整除验证）
        let has_item_data = format_version == 8;
        let n = r.count("装饰物", 100_000)?;
        let mut doodads = Vec::with_capacity(n);
        for _ in 0..n {
            doodads.push(Doodad {
                id: r.fourcc()?,
                variation: r.i32()?,
                x: r.f32()?,
                y: r.f32()?,
                z: r.f32()?,
                angle: r.f32()?,
                scale: [r.f32()?, r.f32()?, r.f32()?],
                flags: r.u8()?,
                life: r.u8()?,
                item_table: if has_item_data { r.i32()? } else { -1 },
                drops: if has_item_data {
                    read_drop_sets(&mut r)?
                } else {
                    Vec::new()
                },
                editor_id: r.i32()?,
            });
        }
        let special_version = r.u32()?;
        if special_version != 0 {
            return Err(FormatError::UnsupportedVersion(
                special_version,
                "doo 特殊装饰版本须为 0",
            ));
        }
        let n = r.count("特殊装饰", 100_000)?;
        let mut specials = Vec::with_capacity(n);
        for _ in 0..n {
            specials.push(SpecialDoodad {
                id: r.fourcc()?,
                variation: r.i32()?,
                tile_x: r.i32()?,
                tile_y: r.i32()?,
            });
        }
        Ok(Self {
            format_version,
            sub_version,
            doodads,
            special_version,
            specials,
        })
    }
}

// ---------------- war3mapUnits.doo ----------------

/// 随机类型段（sloc 之外的条目尾部）
#[derive(Debug, Clone)]
pub enum RandomData {
    /// 无随机（文件里写作 -1）
    ///
    /// RoC 官方图实测：`war3.mpq` 的 88 张 v7 图里 52 张用 -1，且 -1 后面
    /// 直接跟着 custom_color/portal/editor_id，**没有额外字节**——它是
    /// 「未设随机」的合法标记，不是损坏。TFT（v8/sub11）样本里只出现 0/1/2，
    /// 所以旧实现把它当非法值时从未被真语料打到。
    None,
    /// 固定对象：24 位随机等级 + 物品类别
    Fixed { level: [u8; 3], item_class: u8 },
    /// 随机组（定义于 w3i 的 random_groups）
    Group { group_id: i32, position: i32 },
    /// 随机战斗单位候选
    Candidates(Vec<([u8; 4], i32)>),
}

#[derive(Debug, Clone)]
pub struct UnitEntry {
    pub id: [u8; 4],
    pub variation: i32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// 弧度
    pub angle: f32,
    pub scale: [f32; 3],
    pub flags: u8,
    /// 所属玩家（0-15）
    pub owner: i32,
    /// 两个未知字节（恒 0，经典规格如此）
    pub unknown: [u8; 2],
    pub hp: i32,
    pub mp: i32,
    pub item_table: i32,
    pub drops: Vec<ItemDropSet>,
    /// 金矿储量（金矿对象）
    pub gold: i32,
    /// 主动获取范围（-1 常规，-2 常驻营地）
    pub target_acquisition: f32,
    /// 英雄等级（非英雄/物品 = 1）
    pub hero_level: i32,
    /// 力量/敏捷/智力（0 = 默认）
    pub hero_stats: [i32; 3],
    /// 背包：(格位, 物品)
    pub inventory: Vec<(i32, [u8; 4])>,
    /// 技能：(技能, 自动施放, 等级)
    pub abilities: Vec<([u8; 4], i32, i32)>,
    pub random: RandomData,
    /// 自定义颜色（-1 无）
    pub custom_color: i32,
    /// 传送门关联区域（w3r），-1 无
    pub portal: i32,
    pub editor_id: i32,
}

#[derive(Debug, Clone)]
pub struct UnitFile {
    pub format_version: u32,
    pub sub_version: u32,
    pub units: Vec<UnitEntry>,
}

impl UnitFile {
    pub fn parse(data: &[u8]) -> Result<Self> {
        let mut r = Reader::new(data);
        r.expect_magic(b"W3do", "W3do")?;
        let format_version = r.u32()?;
        let sub_version = r.u32()?;
        if !(7..=8).contains(&format_version) || !(7..=11).contains(&sub_version) {
            return Err(FormatError::UnsupportedVersion(
                format_version,
                "units.doo 仅支持经典 RoC/TFT（format 7/8，sub 9~11）",
            ));
        }
        // 单位布局由 sub_version 决定：11=TFT 带「物品表+英雄三属性」；
        // 掉落集/背包/技能/随机段无条件存在（与装饰物的条件分支不同）
        let tft = sub_version == 11;
        let n = r.count("单位", 200_000)?;
        let mut units = Vec::with_capacity(n);
        for _ in 0..n {
            let e = UnitEntry {
                id: r.fourcc()?,
                variation: r.i32()?,
                x: r.f32()?,
                y: r.f32()?,
                z: r.f32()?,
                angle: r.f32()?,
                scale: [r.f32()?, r.f32()?, r.f32()?],
                flags: r.u8()?,
                owner: r.i32()?,
                unknown: [r.u8()?, r.u8()?],
                hp: r.i32()?,
                mp: r.i32()?,
                item_table: if tft { r.i32()? } else { -1 },
                drops: read_drop_sets(&mut r)?,
                gold: r.i32()?,
                target_acquisition: r.f32()?,
                hero_level: r.i32()?,
                hero_stats: if tft {
                    [r.i32()?, r.i32()?, r.i32()?]
                } else {
                    [0, 0, 0]
                },
                inventory: {
                    let k = r.count("背包物品", 24)?;
                    let mut v = Vec::with_capacity(k);
                    for _ in 0..k {
                        let slot = r.i32()?;
                        v.push((slot, r.fourcc()?));
                    }
                    v
                },
                abilities: {
                    let k = r.count("技能", 32)?;
                    let mut v = Vec::with_capacity(k);
                    for _ in 0..k {
                        let id = r.fourcc()?;
                        let autocast = r.i32()?;
                        let level = r.i32()?;
                        v.push((id, autocast, level));
                    }
                    v
                },
                random: {
                    let kind = r.i32()?;
                    match kind {
                        -1 => RandomData::None,
                        0 => RandomData::Fixed {
                            level: [r.u8()?, r.u8()?, r.u8()?],
                            item_class: r.u8()?,
                        },
                        1 => RandomData::Group {
                            group_id: r.i32()?,
                            position: r.i32()?,
                        },
                        2 => {
                            let k = r.count("随机候选", 256)?;
                            let mut v = Vec::with_capacity(k);
                            for _ in 0..k {
                                let id = r.fourcc()?;
                                v.push((id, r.i32()?));
                            }
                            RandomData::Candidates(v)
                        }
                        other => {
                            return Err(FormatError::Invalid(format!("随机类型非法: {other}")))
                        }
                    }
                },
                custom_color: r.i32()?,
                portal: r.i32()?,
                editor_id: r.i32()?,
            };
            units.push(e);
        }
        Ok(Self {
            format_version,
            sub_version,
            units,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doodad_roc7_roundtrip() {
        // DotA 6.83d 同款布局：format 7（无物品表/掉落集），每条 42 字节
        let mut b = Vec::new();
        b.extend_from_slice(b"W3do");
        b.extend_from_slice(&7u32.to_le_bytes());
        b.extend_from_slice(&11u32.to_le_bytes());
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(b"ATtr");
        b.extend_from_slice(&0i32.to_le_bytes());
        b.extend_from_slice(&6848.0f32.to_le_bytes());
        b.extend_from_slice(&6656.0f32.to_le_bytes());
        b.extend_from_slice(&1152.0f32.to_le_bytes());
        b.extend_from_slice(&std::f32::consts::FRAC_PI_2.to_le_bytes());
        b.extend_from_slice(&1.0f32.to_le_bytes());
        b.extend_from_slice(&1.0f32.to_le_bytes());
        b.extend_from_slice(&1.0f32.to_le_bytes());
        b.push(2);
        b.push(100);
        b.extend_from_slice(&1i32.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes()); // 特殊版本
        b.extend_from_slice(&0u32.to_le_bytes()); // 特殊数量
        assert_eq!(b.len(), 16 + 42 + 8); // 布局自检

        let d = DoodadFile::parse(&b).unwrap();
        assert_eq!(d.doodads.len(), 1);
        assert_eq!(&d.doodads[0].id, b"ATtr");
        assert_eq!(d.doodads[0].x, 6848.0);
        assert_eq!(d.doodads[0].item_table, -1);
        assert!(d.doodads[0].drops.is_empty());
        assert!(d.specials.is_empty());
    }

    #[test]
    fn unit_roc9_roundtrip() {
        // RoC 单位：sub=9 → 无物品表、无英雄三属性；其余（含掉落集计数）保留
        let mut b = Vec::new();
        b.extend_from_slice(b"W3do");
        b.extend_from_slice(&7u32.to_le_bytes());
        b.extend_from_slice(&9u32.to_le_bytes());
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(b"sloc");
        b.extend_from_slice(&0i32.to_le_bytes());
        for _ in 0..7 {
            b.extend_from_slice(&0.0f32.to_le_bytes()); // xyz/angle/scale
        }
        b.push(2); // flags
        b.extend_from_slice(&0i32.to_le_bytes()); // owner
        b.extend_from_slice(&[0, 0]); // unknown
        b.extend_from_slice(&(-1i32).to_le_bytes()); // hp
        b.extend_from_slice(&(-1i32).to_le_bytes()); // mp
                                                     // item_table 缺失
        b.extend_from_slice(&0u32.to_le_bytes()); // 掉落集 0
        b.extend_from_slice(&0i32.to_le_bytes()); // gold
        b.extend_from_slice(&(-1.0f32).to_le_bytes());
        b.extend_from_slice(&1i32.to_le_bytes()); // hero_level
                                                  // hero_stats 缺失
        b.extend_from_slice(&0u32.to_le_bytes()); // 背包 0
        b.extend_from_slice(&0u32.to_le_bytes()); // 技能 0
        b.extend_from_slice(&0i32.to_le_bytes()); // 随机类型 0
        b.push(0xFF); // level[0]
        b.push(0xFF); // level[1]
        b.push(0xFF); // level[2]
        b.push(0); // item_class
        b.extend_from_slice(&(-1i32).to_le_bytes()); // 颜色
        b.extend_from_slice(&(-1i32).to_le_bytes()); // 传送门
        b.extend_from_slice(&1i32.to_le_bytes()); // 编号

        let u = UnitFile::parse(&b).unwrap();
        assert_eq!(u.units.len(), 1);
        let e = &u.units[0];
        assert_eq!(&e.id, b"sloc");
        assert_eq!(e.item_table, -1);
        assert_eq!(e.hero_stats, [0, 0, 0]);
        assert!(matches!(e.random, RandomData::Fixed { .. }));
    }

    /// RoC 官方图真值：随机类型 -1 = 「无随机」，后面**没有**等级/类别四字节
    ///
    /// 真语料：`war3.mpq` 88 张 v7 图里 52 张这么写；-1 之后直接是
    /// custom_color/portal/editor_id，读多四个字节就会落到错位的 -1/0 上，
    /// 于是整张图从这条记录起全线崩。旧实现把它当非法值抛错。
    #[test]
    fn unit_roc9_random_none() {
        let mut b = Vec::new();
        b.extend_from_slice(b"W3do");
        b.extend_from_slice(&7u32.to_le_bytes());
        b.extend_from_slice(&9u32.to_le_bytes());
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(b"sloc");
        b.extend_from_slice(&0i32.to_le_bytes());
        for _ in 0..7 {
            b.extend_from_slice(&0.0f32.to_le_bytes());
        }
        b.push(2);
        b.extend_from_slice(&0i32.to_le_bytes());
        b.extend_from_slice(&[0, 0]);
        b.extend_from_slice(&(-1i32).to_le_bytes());
        b.extend_from_slice(&(-1i32).to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes()); // 掉落集 0
        b.extend_from_slice(&0i32.to_le_bytes()); // gold
        b.extend_from_slice(&(-1.0f32).to_le_bytes());
        b.extend_from_slice(&1i32.to_le_bytes()); // hero_level
        b.extend_from_slice(&0u32.to_le_bytes()); // 背包 0
        b.extend_from_slice(&0u32.to_le_bytes()); // 技能 0
        b.extend_from_slice(&(-1i32).to_le_bytes()); // 随机类型 = -1（无随机）
        b.extend_from_slice(&(-1i32).to_le_bytes()); // 颜色
        b.extend_from_slice(&(-1i32).to_le_bytes()); // 传送门
        b.extend_from_slice(&7i32.to_le_bytes()); // 编号

        let u = UnitFile::parse(&b).unwrap();
        assert_eq!(u.units.len(), 1);
        let e = &u.units[0];
        assert!(matches!(e.random, RandomData::None));
        // 关键：-1 之后没有随机载荷，三个尾字段必须原样读到（错位就会变形）
        assert_eq!((e.custom_color, e.portal, e.editor_id), (-1, -1, 7));
    }

    #[test]
    fn doodad_roundtrip() {
        let mut b = Vec::new();
        b.extend_from_slice(b"W3do");
        b.extend_from_slice(&8u32.to_le_bytes());
        b.extend_from_slice(&11u32.to_le_bytes());
        b.extend_from_slice(&2u32.to_le_bytes()); // 2 个装饰物
        for i in 0..2i32 {
            b.extend_from_slice(b"ATtr"); // 树
            b.extend_from_slice(&i.to_le_bytes());
            b.extend_from_slice(&(i as f32 * 100.0).to_le_bytes());
            b.extend_from_slice(&200.0f32.to_le_bytes());
            b.extend_from_slice(&0.0f32.to_le_bytes());
            b.extend_from_slice(&1.5f32.to_le_bytes()); // 角度
            b.extend_from_slice(&1.0f32.to_le_bytes());
            b.extend_from_slice(&1.0f32.to_le_bytes());
            b.extend_from_slice(&1.0f32.to_le_bytes());
            b.push(2); // 普通
            b.push(255); // 生命
            b.extend_from_slice(&(-1i32).to_le_bytes()); // 无掉落表
            b.extend_from_slice(&0u32.to_le_bytes()); // 掉落集 0
            b.extend_from_slice(&(1000 + i).to_le_bytes());
        }
        b.extend_from_slice(&0u32.to_le_bytes()); // 特殊版本
        b.extend_from_slice(&1u32.to_le_bytes()); // 1 个特殊
        b.extend_from_slice(b"OOcl");
        b.extend_from_slice(&0i32.to_le_bytes());
        b.extend_from_slice(&10i32.to_le_bytes());
        b.extend_from_slice(&20i32.to_le_bytes());

        let d = DoodadFile::parse(&b).unwrap();
        assert_eq!(d.doodads.len(), 2);
        assert_eq!(&d.doodads[0].id, b"ATtr");
        assert_eq!(d.doodads[1].x, 100.0);
        assert_eq!(d.specials.len(), 1);
        assert_eq!((d.specials[0].tile_x, d.specials[0].tile_y), (10, 20));
    }

    #[test]
    fn unit_roundtrip() {
        let mut b = Vec::new();
        b.extend_from_slice(b"W3do");
        b.extend_from_slice(&8u32.to_le_bytes());
        b.extend_from_slice(&11u32.to_le_bytes());
        b.extend_from_slice(&1u32.to_le_bytes());
        // 英雄 + 背包 + 技能 + 随机组
        b.extend_from_slice(b"Hpal");
        b.extend_from_slice(&0i32.to_le_bytes());
        b.extend_from_slice(&0.0f32.to_le_bytes());
        b.extend_from_slice(&0.0f32.to_le_bytes());
        b.extend_from_slice(&0.0f32.to_le_bytes());
        b.extend_from_slice(&std::f32::consts::PI.to_le_bytes());
        b.extend_from_slice(&1.0f32.to_le_bytes());
        b.extend_from_slice(&1.0f32.to_le_bytes());
        b.extend_from_slice(&1.0f32.to_le_bytes());
        b.push(2);
        b.extend_from_slice(&1i32.to_le_bytes()); // 红方
        b.extend_from_slice(&[0, 0]); // 两个未知字节
        b.extend_from_slice(&(-1i32).to_le_bytes()); // hp
        b.extend_from_slice(&(-1i32).to_le_bytes()); // mp
        b.extend_from_slice(&(-1i32).to_le_bytes()); // item table
        b.extend_from_slice(&1u32.to_le_bytes()); // 1 个掉落集
        b.extend_from_slice(&2u32.to_le_bytes()); // 2 件
        b.extend_from_slice(b"gold");
        b.extend_from_slice(&100i32.to_le_bytes());
        b.extend_from_slice(b"ratf");
        b.extend_from_slice(&50i32.to_le_bytes());
        b.extend_from_slice(&0i32.to_le_bytes()); // 金矿
        b.extend_from_slice(&(-1.0f32).to_le_bytes());
        b.extend_from_slice(&10i32.to_le_bytes()); // 英雄等级
        b.extend_from_slice(&5i32.to_le_bytes()); // 力
        b.extend_from_slice(&4i32.to_le_bytes()); // 敏
        b.extend_from_slice(&3i32.to_le_bytes()); // 智
        b.extend_from_slice(&1u32.to_le_bytes()); // 背包 1 件
        b.extend_from_slice(&0i32.to_le_bytes()); // 格位 0
        b.extend_from_slice(b"odef");
        b.extend_from_slice(&1u32.to_le_bytes()); // 1 个技能
        b.extend_from_slice(b"AHhb");
        b.extend_from_slice(&1i32.to_le_bytes()); // 自动施放开
        b.extend_from_slice(&2i32.to_le_bytes()); // 等级
        b.extend_from_slice(&1i32.to_le_bytes()); // 随机组
        b.extend_from_slice(&7i32.to_le_bytes()); // 组 id
        b.extend_from_slice(&2i32.to_le_bytes()); // 位置
        b.extend_from_slice(&(-1i32).to_le_bytes()); // 颜色
        b.extend_from_slice(&(-1i32).to_le_bytes()); // 传送门
        b.extend_from_slice(&42i32.to_le_bytes()); // 编号

        let u = UnitFile::parse(&b).unwrap();
        assert_eq!(u.units.len(), 1);
        let e = &u.units[0];
        assert_eq!(&e.id, b"Hpal");
        assert_eq!(e.owner, 1);
        assert_eq!(e.hero_level, 10);
        assert_eq!(e.hero_stats, [5, 4, 3]);
        assert_eq!(e.inventory, vec![(0, *b"odef")]);
        assert_eq!(e.abilities, vec![(*b"AHhb", 1, 2)]);
        assert_eq!(e.drops.len(), 1);
        assert_eq!(e.drops[0].len(), 2);
        match &e.random {
            RandomData::Group { group_id, position } => {
                assert_eq!((*group_id, *position), (7, 2));
            }
            other => panic!("随机类型错误: {other:?}"),
        }
    }
}
