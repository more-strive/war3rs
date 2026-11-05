//! 对象修改表（w3u/w3t/w3b/w3d/w3a/w3h/w3q，统称 w3o）
//!
//! 规格：wc3-file-formats「w3u_w3t_w3b_w3d_w3a_w3h_w3q」。
//! 七种文件共用同一结构：版本 + 「标准对象修改段」+「自定义对象段」；
//! 每对象 = 原始 ID + 新 ID + 修改字段列表。仅 w3a/w3q/w3d 的字段带
//! 等级/变体号与 DataA/B/C 列号（**w3d 是 v2 起才有**，见 `has_level_data`）。
//! 这是 DotA 自定义技能的实体数据所在
//! （6.83d 的 war3map.w3a 约 1 MB，真图验证）。
//!
//! SLK 基础数据（UnitData.slk 等）来自游戏安装 MPQ，与修改表的**合并**
//! 属 w3objdata crate 职责，不在此层。

use crate::{FormatError, Reader, Result};

/// 哪一种修改表（决定字段是否带等级数据）
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ObjKind {
    /// w3u 单位
    Units,
    /// w3t 物品
    Items,
    /// w3b 可破坏物
    Destructables,
    /// w3d 装饰物（字段带变体号）
    Doodads,
    /// w3a 技能（字段带等级号）
    Abilities,
    /// w3h buff/效果
    Buffs,
    /// w3q 升级（字段带等级号）
    Upgrades,
}

impl ObjKind {
    /// w3a/w3q/w3d 的字段额外带 [level, which] 两个 int。
    ///
    /// **装饰物是版本相关的**：w3d 的等级数据从 v2（TFT）才引入，v1（RoC 起
    /// 到 TFT 战役图）没有这两个 int。真语料实测：安装目录里 32 张带 w3d 的
    /// 官方图**全部是 v1**，按「无条件带等级数据」解析 → 100% 失败（首个字
    /// 段后即错位，读到的「修改字段数」是 `dmas` 的字节 0x73616D64）。
    /// 对照：w3a(29)/w3q(13) 同样全是 v1 但**带**等级数据，解析正常——所以
    /// 这条版本前提只对 Doodads 成立，不能扩大到整族。
    fn has_level_data(self, format_version: u32) -> bool {
        match self {
            ObjKind::Doodads => format_version >= 2,
            ObjKind::Abilities | ObjKind::Upgrades => true,
            ObjKind::Units | ObjKind::Items | ObjKind::Destructables | ObjKind::Buffs => false,
        }
    }

    /// 按归档内文件名推断类型（接受 war3map.w3x 或直接 w3x 形式）
    pub fn from_file_name(name: &str) -> Option<Self> {
        let stem = name.rsplit(['\\', '/']).next()?.to_ascii_lowercase();
        match stem.trim_start_matches("war3map") {
            ".w3u" => Some(ObjKind::Units),
            ".w3t" => Some(ObjKind::Items),
            ".w3b" => Some(ObjKind::Destructables),
            ".w3d" => Some(ObjKind::Doodads),
            ".w3a" => Some(ObjKind::Abilities),
            ".w3h" => Some(ObjKind::Buffs),
            ".w3q" => Some(ObjKind::Upgrades),
            _ => None,
        }
    }
}

/// 字段值（读取时的四种类型）
#[derive(Debug, Clone)]
pub enum FieldValue {
    Int(i32),
    Real(f32),
    /// unreal：约束 0.0~1.0，存储同 f32
    Unreal(f32),
    Str(String),
}

impl FieldValue {
    fn read(r: &mut Reader, ty: i32) -> Result<Self> {
        Ok(match ty {
            0 => FieldValue::Int(r.i32()?),
            1 => FieldValue::Real(r.f32()?),
            2 => FieldValue::Unreal(r.f32()?),
            3 => FieldValue::Str(r.cstring()?),
            other => {
                return Err(FormatError::Invalid(format!("字段值类型非法: {other}")));
            }
        })
    }
}

/// 单条字段修改
#[derive(Debug, Clone)]
pub struct ChangedField {
    /// 字段 ID（如 unam=名称、ua1c=技能参数）
    pub field: [u8; 4],
    pub value: FieldValue,
    /// w3a/w3q=等级；w3d=变体；其余恒 0
    pub level: i32,
    /// DataA=1/B=2/C=3… 列号；其余恒 0
    pub which: i32,
    /// 尾随 4 字节：0、或原始 ID、或新 ID（写入时应放新 ID）
    pub trailing: [u8; 4],
}

/// 一个被修改/新建的对象
#[derive(Debug, Clone)]
pub struct ObjectModification {
    /// 基于的原始对象（对自定义对象 = 父本）
    pub original: [u8; 4],
    /// 新对象 ID（标准对象段里与 original 相同，忽略）
    pub new: [u8; 4],
    pub fields: Vec<ChangedField>,
}

#[derive(Debug, Clone)]
pub struct ObjectTable {
    pub format_version: u32,
    pub kind: ObjKind,
    /// 对标准对象的修改
    pub original: Vec<ObjectModification>,
    /// 新建的自定义对象
    pub custom: Vec<ObjectModification>,
}

impl ObjectTable {
    pub fn parse(data: &[u8], kind: ObjKind) -> Result<Self> {
        let mut r = Reader::new(data);
        let format_version = r.u32()?;
        if !(1..=2).contains(&format_version) {
            return Err(FormatError::UnsupportedVersion(
                format_version,
                "w3o 版本应为 1/2",
            ));
        }
        let read_section = |r: &mut Reader| -> Result<Vec<ObjectModification>> {
            let n = r.count("对象", 200_000)?;
            let mut out = Vec::with_capacity(n);
            for _ in 0..n {
                let original = r.fourcc()?;
                let new = r.fourcc()?;
                let j = r.count("修改字段", 4096)?;
                let mut fields = Vec::with_capacity(j);
                for _ in 0..j {
                    let field = r.fourcc()?;
                    let ty = r.i32()?;
                    let (level, which) = if kind.has_level_data(format_version) {
                        (r.i32()?, r.i32()?)
                    } else {
                        (0, 0)
                    };
                    let value = FieldValue::read(&mut *r, ty)?;
                    let trailing = r.fourcc()?;
                    fields.push(ChangedField {
                        field,
                        value,
                        level,
                        which,
                        trailing,
                    });
                }
                out.push(ObjectModification {
                    original,
                    new,
                    fields,
                });
            }
            Ok(out)
        };

        let original = read_section(&mut r)?;
        let custom = read_section(&mut r)?;
        Ok(Self {
            format_version,
            kind,
            original,
            custom,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field(field: &[u8; 4], ty: i32, value_bytes: &[u8], level: i32, which: i32) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(field);
        b.extend_from_slice(&ty.to_le_bytes());
        if level != 0 || which != 0 {
            b.extend_from_slice(&level.to_le_bytes());
            b.extend_from_slice(&which.to_le_bytes());
        }
        b.extend_from_slice(value_bytes);
        b.extend_from_slice(&[0, 0, 0, 0]); // trailing
        b
    }

    #[test]
    fn unit_table_roundtrip() {
        // w3u：标准段 1 个（hfoo 改名），自定义段 1 个（基于 hfoo 新建 h000）
        let mut b = Vec::new();
        b.extend_from_slice(&2u32.to_le_bytes());
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(b"hfoo");
        b.extend_from_slice(b"hfoo");
        b.extend_from_slice(&1u32.to_le_bytes()); // 1 个字段
        b.extend_from_slice(&field(b"unam", 3, b"Footman X\0", 0, 0));
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(b"hfoo");
        b.extend_from_slice(b"h000");
        b.extend_from_slice(&2u32.to_le_bytes());
        b.extend_from_slice(&field(b"uhpm", 0, &600i32.to_le_bytes(), 0, 0));
        b.extend_from_slice(&field(b"ucol", 3, b"CLRB\0", 0, 0));

        let t = ObjectTable::parse(&b, ObjKind::Units).unwrap();
        assert_eq!(t.format_version, 2);
        assert_eq!(t.original.len(), 1);
        assert_eq!(t.custom.len(), 1);
        assert_eq!(&t.original[0].original, b"hfoo");
        match &t.original[0].fields[0].value {
            FieldValue::Str(s) => assert_eq!(s, "Footman X"),
            v => panic!("值类型错误: {v:?}"),
        }
        let c = &t.custom[0];
        assert_eq!((c.original, c.new), (*b"hfoo", *b"h000"));
        assert_eq!(c.fields.len(), 2);
        assert!(matches!(c.fields[0].value, FieldValue::Int(600)));
    }

    #[test]
    fn doodad_level_data_only_from_v2() {
        // w3d v1 的真值字节形状（取自官方图 HumanX01）：字段 = id + type + 值 + 尾 4CC，
        // **没有 level/which**。同样的字节当 v2 解就必须错位——下面两条互为反证。
        let mut b = Vec::new();
        b.extend_from_slice(&1u32.to_le_bytes()); // v1
        b.extend_from_slice(&0u32.to_le_bytes()); // 标准段空
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(b"BOth");
        b.extend_from_slice(&[0, 0, 0, 0]); // 新 ID
        b.extend_from_slice(&1u32.to_le_bytes()); // 1 个字段
        b.extend_from_slice(b"dmas");
        b.extend_from_slice(&2i32.to_le_bytes()); // unreal
        b.extend_from_slice(&1.3f32.to_le_bytes());
        b.extend_from_slice(&[0, 0, 0, 0]); // 尾 4CC

        let t = ObjectTable::parse(&b, ObjKind::Doodads).unwrap();
        assert_eq!(t.format_version, 1);
        let f = &t.custom[0].fields[0];
        assert_eq!((f.level, f.which), (0, 0), "v1 的 w3d 不许读等级数据");
        assert!(matches!(f.value, FieldValue::Unreal(v) if (v - 1.3).abs() < 1e-6));

        // 反证：版本号改成 2，同样的字节就该被吃成 level/which 而读崩
        let mut v2 = b.clone();
        v2[0..4].copy_from_slice(&2u32.to_le_bytes());
        assert!(
            ObjectTable::parse(&v2, ObjKind::Doodads).is_err(),
            "v2 带等级数据的形状与 v1 字节相同，必须读不出（否则这条判据无效）"
        );
    }

    #[test]
    fn ability_table_has_level_data() {
        // w3a：字段带等级 + Data 列号
        let mut b = Vec::new();
        b.extend_from_slice(&2u32.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes()); // 标准段空
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(b"AHhb"); // 圣光
        b.extend_from_slice(b"A000");
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(&field(b"a1d0", 1, &0.5f32.to_le_bytes(), 3, 1));

        let t = ObjectTable::parse(&b, ObjKind::Abilities).unwrap();
        let f = &t.custom[0].fields[0];
        assert_eq!((f.level, f.which), (3, 1));
        assert!(matches!(f.value, FieldValue::Real(v) if (v - 0.5).abs() < 1e-6));
    }

    #[test]
    fn rejects_bad_version_and_type() {
        let mut b = Vec::new();
        b.extend_from_slice(&9u32.to_le_bytes());
        assert!(ObjectTable::parse(&b, ObjKind::Units).is_err());

        // 值类型 7 非法
        let mut b = Vec::new();
        b.extend_from_slice(&2u32.to_le_bytes());
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(b"hfoo");
        b.extend_from_slice(b"hfoo");
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(&field(b"uhpm", 7, &1i32.to_le_bytes(), 0, 0));
        assert!(ObjectTable::parse(&b, ObjKind::Units).is_err());
    }
}
