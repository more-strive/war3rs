// ── E 节 8（条目生成末段）：类型纹理 ──

use super::*;

/// `FUN_6f725bc0` 的记录（`ctx+0x134[类型号×0x150]+4` 惰建槽）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeTexture {
    /// 纹理键（`FUN_6f6fe6d0` 命中＝Resolved；返 0＝缺省纯色桶）。
    pub key: TextureKey,
    /// `FUN_6f6fe6d0` 旗标指针值 `(类型号&~0x2e)|0x11`（位命名＝`terrain_cliff_device::texture_flag_bits`）。
    pub load_flags: u32,
    /// 缺省纯色桶色 dword（`FUN_6f703460(&记录+8,2,3)`；走缺省支时有值；通道命名 `0xAARRGGBB`）。
    pub default_color: Option<u32>,
}

/// `FUN_6f725bc0` 的旗标实参：`(类型号 & ~0x2e) | 0x11`（类型号 0..15 域内恒 0x11）。
pub const fn type_texture_flags(type_no: u32) -> u32 {
    (type_no & !0x2e) | 0x11
}

/// 类型纹理惰建缓存（按类型号）。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TypeTextureCache {
    slots: BTreeMap<u32, TypeTexture>,
}

impl TypeTextureCache {
    /// `FUN_6f725bc0(类型号)`：行 +0x24 组合纹理→`FUN_6f6fe6d0(path,&flags,1,1)`（去扩展名
    /// 依次拼 `.tga`／`.blp`，E-0252 事实③）；返 0→缺省纯色桶（`FUN_6f703b80`→
    /// `FUN_6f703410` 色类 2；`记录+8=FUN_6f703460(&槽,2,3)`）。`row`=None（ref 下标无行）
    /// 直接走缺省支。
    pub fn get<S: ModelSource>(
        &mut self,
        src: &mut S,
        row: Option<&CliffTypesRow>,
        type_no: u32,
    ) -> TypeTexture {
        if let Some(t) = self.slots.get(&type_no) {
            return t.clone();
        }
        let flags = type_texture_flags(type_no);
        let hit = row.and_then(|r| resolve_texture_path(src, &r.combo_path));
        let tex = match hit {
            Some(path) => TypeTexture {
                key: TextureKey::Resolved(path),
                load_flags: flags,
                default_color: None,
            },
            None => TypeTexture {
                key: TextureKey::DefaultBucket,
                load_flags: flags,
                default_color: Some(DEFAULT_BUCKET_COLOR),
            },
        };
        self.slots.insert(type_no, tex.clone());
        tex
    }

    /// 惰建槽数。
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    /// 空判定。
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    /// 全部槽（类型号升序）。
    pub fn iter(&self) -> impl Iterator<Item = (u32, &TypeTexture)> {
        self.slots.iter().map(|(k, v)| (*k, v))
    }
}
