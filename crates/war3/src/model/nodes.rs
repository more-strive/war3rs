//! 模型节点记录、节点注册表及骨骼、灯光、挂接点和碰撞分节。

use super::reader::{f32_at, fixed_str_at, u32_at};
use super::tracks::read_key_track;
use super::{KeyTrackF32, MdlxError, MdlxModel};

/// 节点（gen-object 核 FUN_6f81d7b0：`[len u32 含自身][name 0x50]
/// [objectId][parentId][flags]`+子块族{KGSC/KGTR/KGRT/未知跳段}；
/// HELP/BONE/CLID/SNEM/EVTS/LITE/RIBB/PRE2/PREM/ATCH 十节共用——本刀
/// 转录 BONE/HELP 面，余节沿留区间承载）。
#[derive(Debug, Clone, PartialEq)]
pub struct GenObject {
    pub name: String,
    pub object_id: u32,
    /// 0xffffffff=根（真档首族实测）；父域=节点拓扑。
    pub parent_id: u32,
    pub flags: u32,
    /// KGTR 位移（dim3）。
    pub translation: Option<KeyTrackF32>,
    /// KGRT 旋转（dim4 四元数）。
    pub rotation: Option<KeyTrackF32>,
    /// KGSC 缩放（dim3）。
    pub scale: Option<KeyTrackF32>,
}

/// 骨节点（FUN_6f82f6e0：gen 核+尾双 u32→运行期 bone+0xa4/+0xa8；尾语义
/// 未证=原样承载；id 表注册面 FUN_6f81d900(index, 0x30000000)）。
#[derive(Debug, Clone, PartialEq)]
pub struct BoneNode {
    pub node: GenObject,
    /// 尾双 u32（节体层；真档 MainMenu3d 首骨 [0xffffffff;2]）。
    pub tail: [u32; 2],
}

/// 光源节点（FUN_6f831740 体：gen 核+`[type u32][6×f32][v>699 追加环境光
/// 四元]`+KLAI/KLBI（dim1「intensity」）/KLAC/KLBC（dim3「color」）/
/// KLAS/KLAE（dim1「attenstart/attenend」）/KLAV（dim1「visibility」）
/// 子块族；LITE 节体 FUN_6f8319f0 注册 typeId 0x20000000，运行期槽
/// 0x178 步长）。
#[derive(Debug, Clone, PartialEq)]
pub struct LightNode {
    pub node: GenObject,
    pub light_type: u32,
    /// 六 f32（域序 +0xc0/+0xdc/+0x100/+0xfc/+0xf8/+0x11c；真档模式
    /// [80,200,r,g,b,强度带]——语义细分未证=原样承载）。
    pub floats: [f32; 6],
    /// v>699 环境光四元（零售 800 恒在；真档 [1,1,1,0]）。
    pub ambient: Option<[f32; 4]>,
    /// KLAI（dim1；FUN_6f82fd50「intensity keys」）。
    pub intensity: Option<KeyTrackF32>,
    /// KLBI（dim1；同读体）。
    pub intensity_b: Option<KeyTrackF32>,
    /// KLAC（dim3；FUN_6f82ab80「color keys」）。
    pub color: Option<KeyTrackF32>,
    /// KLBC（dim3；同读体）。
    pub color_b: Option<KeyTrackF32>,
    /// KLAS（dim1；FUN_6f82fc40「attenstart keys」）。
    pub atten_start: Option<KeyTrackF32>,
    /// KLAE（dim1；同读体「attenend keys」）。
    pub atten_end: Option<KeyTrackF32>,
    /// KLAV（dim1；FUN_6f826dc0「visibility keys」——与 KCVS 同读体）。
    pub visibility: Option<KeyTrackF32>,
}

/// 挂接点（ATCH：FUN_6f832be0 节体+FUN_6f832ad0 读体——gen 核+`[路径
/// 0x104][u32]`+KATV（dim1 可见性）子块族；id 表注册 typeId
/// 0x50000000；越界面「Attachment visKeys/Attachment」）。
#[derive(Debug, Clone, PartialEq)]
pub struct AttachmentNode {
    pub node: GenObject,
    /// 路径（0x104 定长串；语料两形在档：挂接点名族=空串、发射器族=
    /// `.MDL` 大写形——E-0183 装载链改写 'x' 机制的输入面）。
    pub path: String,
    /// 尾 u32（真档 HeroArchMage=0..15 顺列挂接位；语义细分未证）。
    pub residual: u32,
    /// KATV（dim1；FUN_6f826dc0「visibility keys in attachment」）。
    pub visibility: Option<KeyTrackF32>,
}

/// 碰撞形状（CLID：FUN_6f839920 节体——**无 incl 无子块族**：gen 核
/// 直读+`[shape u32]`+四型变体字段；id 表注册 typeId 0x90000000）。
#[derive(Debug, Clone, PartialEq)]
pub struct CollisionShape {
    pub node: GenObject,
    pub shape: u32,
    /// 四型变体字段（shape 定有效宽：0=6×f32〔双角〕/1=5×f32/2=4×f32/
    /// 3=2×f32；余位零填充；语义=真档值域模式注记非断言）。
    pub fields: [f32; 6],
}

/// 注册节点种类（终结体 FUN_6f81dd60 十臂；GEOA 无注册面不入）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Helper,
    Light,
    Bone,
    SoundEmitter,
    Attachment,
    Emitter1,
    Event,
    Emitter2,
    Collision,
    Ribbon,
}

/// 节点注册表条目（id=跨节全局带：注册序=声明序×节内序——终结体解析表
/// 语义面；id 值即文件 objectId 域）。
#[derive(Debug, Clone, PartialEq)]
pub struct NodeRegistryEntry {
    pub id: u32,
    pub kind: NodeKind,
    pub name: String,
    pub parent_id: u32,
}

impl MdlxModel {
    /// 节点 id 注册表（终结体 FUN_6f81dd60 语义面：id 表=「注册序=声明序×
    /// 节内序」的跨节全局带；条目 id 即文件 objectId 域，按 id 升序返回）。
    /// GEOA 无 id 注册面不入（FUN_6f82dd50 无 FUN_6f81d900 调用）。
    pub fn node_registry(&self) -> Vec<NodeRegistryEntry> {
        let mut out = Vec::new();
        let mut push = |kind: NodeKind, id: u32, name: &str, parent: u32| {
            out.push(NodeRegistryEntry {
                id,
                kind,
                name: name.to_string(),
                parent_id: parent,
            });
        };
        for b in &self.bones {
            push(
                NodeKind::Bone,
                b.node.object_id,
                &b.node.name,
                b.node.parent_id,
            );
        }
        for l in &self.lights {
            push(
                NodeKind::Light,
                l.node.object_id,
                &l.node.name,
                l.node.parent_id,
            );
        }
        for h in &self.helpers {
            push(NodeKind::Helper, h.object_id, &h.name, h.parent_id);
        }
        for a in &self.attachments {
            push(
                NodeKind::Attachment,
                a.node.object_id,
                &a.node.name,
                a.node.parent_id,
            );
        }
        for e in &self.particle_emitters1 {
            push(
                NodeKind::Emitter1,
                e.node.object_id,
                &e.node.name,
                e.node.parent_id,
            );
        }
        for e in &self.events {
            push(
                NodeKind::Event,
                e.node.object_id,
                &e.node.name,
                e.node.parent_id,
            );
        }
        for e in &self.particle_emitters2 {
            push(
                NodeKind::Emitter2,
                e.node.object_id,
                &e.node.name,
                e.node.parent_id,
            );
        }
        for c in &self.collision_shapes {
            push(
                NodeKind::Collision,
                c.node.object_id,
                &c.node.name,
                c.node.parent_id,
            );
        }
        for r in &self.ribbon_emitters {
            push(
                NodeKind::Ribbon,
                r.node.object_id,
                &r.node.name,
                r.node.parent_id,
            );
        }
        for e in &self.sound_emitters {
            push(
                NodeKind::SoundEmitter,
                e.node.object_id,
                &e.node.name,
                e.node.parent_id,
            );
        }
        out.sort_by_key(|e| e.id);
        out
    }
}

/// gen-object 核（FUN_6f81d7b0 转录：定长头 0x60+KGSC/KGTR/KGRT 子块族+
/// 未知子块跳段 FUN_6f81e7f0〔len−4 截余量钳制〕；消费计数自 0x60 起，
/// 越节点总长=「Genobject keys」错误面）。
pub(super) fn parse_gen_object(
    section: &[u8],
    p: &mut usize,
    tag: u32,
) -> Result<GenObject, MdlxError> {
    let len = section.len();
    if *p + 0x60 > len {
        return Err(MdlxError::Truncated { offset: *p });
    }
    let total = u32_at(section, *p) as usize;
    let name = fixed_str_at(section, *p + 4, 0x50);
    let object_id = u32_at(section, *p + 0x54);
    let parent_id = u32_at(section, *p + 0x58);
    let flags = u32_at(section, *p + 0x5c);
    *p += 0x60;
    let mut node = GenObject {
        name,
        object_id,
        parent_id,
        flags,
        translation: None,
        rotation: None,
        scale: None,
    };
    let mut consumed = 0x60usize;
    while consumed < total {
        if *p + 4 > len {
            return Err(MdlxError::Truncated { offset: *p });
        }
        let subtag = u32_at(section, *p);
        *p += 4;
        consumed += 4;
        match subtag {
            // KGSC（缩放 dim3）。
            0x4353_474b => node.scale = Some(read_key_track(section, p, &mut consumed, 3, subtag)?),
            // KGTR（位移 dim3）。
            0x5254_474b => {
                node.translation = Some(read_key_track(section, p, &mut consumed, 3, subtag)?)
            }
            // KGRT（旋转 dim4）。
            0x5452_474b => {
                node.rotation = Some(read_key_track(section, p, &mut consumed, 4, subtag)?)
            }
            // 未知子块跳段（FUN_6f81e7f0：len 含长度域，跳 len−4 钳余量）。
            _ => {
                if *p + 4 > len {
                    return Err(MdlxError::Truncated { offset: *p });
                }
                let l = u32_at(section, *p);
                *p += 4;
                consumed += 4;
                let want = l.wrapping_sub(4) as usize;
                let skip = want.min(len - *p);
                *p += skip;
                consumed += skip;
            }
        }
        if consumed > total {
            return Err(MdlxError::GenObjectKeysOverrun { tag, offset: *p });
        }
    }
    Ok(node)
}

/// HELP 节（FUN_6f832300 转录：纯 gen 无尾；id 表注册 typeId 0x10000000）。
pub(super) fn parse_gen_section(
    section: &[u8],
    tag: u32,
    out: &mut Vec<GenObject>,
) -> Result<(), MdlxError> {
    let mut p = 0usize;
    while p < section.len() {
        out.push(parse_gen_object(section, &mut p, tag)?);
    }
    Ok(())
}

/// BONE 节（FUN_6f82f6e0 转录：gen 核+尾双 u32（累计计入节长）；id 表
/// 注册 typeId 0x30000000）。
pub(super) fn parse_bones(section: &[u8], out: &mut Vec<BoneNode>) -> Result<(), MdlxError> {
    let tag = u32::from_le_bytes(*b"BONE");
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        let node = parse_gen_object(section, &mut p, tag)?;
        if p + 8 > len {
            return Err(MdlxError::GenObjectSectionOverrun { tag, offset: p });
        }
        let tail = [u32_at(section, p), u32_at(section, p + 4)];
        p += 8;
        out.push(BoneNode { node, tail });
    }
    Ok(())
}

/// LITE 节（FUN_6f8319f0/6f831740 转录：`[incl u32][gen 核][type u32]
/// [6×f32][v>699 环境光四元][KLA* 子块族]`；消费越 incl=「Lights」/
/// 「Light」错误面族）。
pub(super) fn parse_lights(
    section: &[u8],
    out: &mut Vec<LightNode>,
    version: u32,
) -> Result<(), MdlxError> {
    let tag = u32::from_le_bytes(*b"LITE");
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        let incl = u32_at(section, p) as usize;
        let rec_start = p;
        p += 4;
        let mut consumed = 4usize;
        // gen 核（自计总长；消耗量=incl 之内按 gen 总长推进）。
        let gen_total = u32_at(section, p) as usize;
        let node = parse_gen_object(section, &mut p, tag)?;
        consumed += gen_total;
        // 尾字段序（FUN_6f831740 体：type+6×f32+版本门四元）。
        if p + 28 > len {
            return Err(MdlxError::Truncated { offset: p });
        }
        let light_type = u32_at(section, p);
        p += 4;
        let mut floats = [0.0f32; 6];
        for (i, f) in floats.iter_mut().enumerate() {
            *f = f32_at(section, p + i * 4);
        }
        p += 24;
        consumed += 28;
        let ambient = if version > 699 {
            if p + 16 > len {
                return Err(MdlxError::Truncated { offset: p });
            }
            let a = [
                f32_at(section, p),
                f32_at(section, p + 4),
                f32_at(section, p + 8),
                f32_at(section, p + 12),
            ];
            p += 16;
            consumed += 16;
            Some(a)
        } else {
            None
        };
        let mut light = LightNode {
            node,
            light_type,
            floats,
            ambient,
            intensity: None,
            intensity_b: None,
            color: None,
            color_b: None,
            atten_start: None,
            atten_end: None,
            visibility: None,
        };
        // KLA* 子块族（FUN_6f831740 分派：dim1/dim3 读体+未知跳段）。
        while consumed < incl {
            if p + 4 > len {
                return Err(MdlxError::Truncated { offset: p });
            }
            let subtag = u32_at(section, p);
            p += 4;
            consumed += 4;
            let read = |dim: usize,
                        light_field: &mut Option<KeyTrackF32>,
                        p: &mut usize,
                        consumed: &mut usize|
             -> Result<(), MdlxError> {
                let t = read_key_track(section, p, consumed, dim, subtag).map_err(|e| match e {
                    MdlxError::GenObjectKeyRead { subtag, offset } => {
                        MdlxError::LightKeyRead { subtag, offset }
                    }
                    other => other,
                })?;
                *light_field = Some(t);
                Ok(())
            };
            match subtag {
                // KLAI/KLBI（强度 dim1）。
                0x4941_4c4b => read(1, &mut light.intensity, &mut p, &mut consumed)?,
                0x4942_4c4b => read(1, &mut light.intensity_b, &mut p, &mut consumed)?,
                // KLAC/KLBC（色 dim3）。
                0x4341_4c4b => read(3, &mut light.color, &mut p, &mut consumed)?,
                0x4342_4c4b => read(3, &mut light.color_b, &mut p, &mut consumed)?,
                // KLAS/KLAE（衰减起/止 dim1）。
                0x5341_4c4b => read(1, &mut light.atten_start, &mut p, &mut consumed)?,
                0x4541_4c4b => read(1, &mut light.atten_end, &mut p, &mut consumed)?,
                // KLAV（可见性 dim1）。
                0x5641_4c4b => read(1, &mut light.visibility, &mut p, &mut consumed)?,
                // 未知子块跳段（FUN_6f81e7f0 钳制跳段同义）。
                _ => {
                    if p + 4 > len {
                        return Err(MdlxError::Truncated { offset: p });
                    }
                    let l = u32_at(section, p);
                    p += 4;
                    consumed += 4;
                    let want = l.wrapping_sub(4) as usize;
                    let skip = want.min(len - p);
                    p += skip;
                    consumed += skip;
                }
            }
            if consumed > incl {
                return Err(MdlxError::GenObjectSectionOverrun { tag, offset: p });
            }
        }
        out.push(light);
        p = rec_start + consumed;
    }
    Ok(())
}

/// ATCH 节（FUN_6f832be0/6f832ad0 转录：`[incl][gen 核][路径 0x104]
/// [u32]`+KATV 子块族）。
pub(super) fn parse_attachments(
    section: &[u8],
    out: &mut Vec<AttachmentNode>,
) -> Result<(), MdlxError> {
    let tag = u32::from_le_bytes(*b"ATCH");
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        let incl = u32_at(section, p) as usize;
        let rec_start = p;
        p += 4;
        let mut consumed = 4usize;
        let gen_total = u32_at(section, p) as usize;
        let node = parse_gen_object(section, &mut p, tag)?;
        consumed += gen_total;
        if p + 0x108 > len {
            return Err(MdlxError::Truncated { offset: p });
        }
        let path = fixed_str_at(section, p, 0x104);
        p += 0x104;
        let residual = u32_at(section, p);
        p += 4;
        consumed += 0x108;
        let mut att = AttachmentNode {
            node,
            path,
            residual,
            visibility: None,
        };
        // KATV 子块族（FUN_6f832ad0 分派：dim1 读体+未知跳段）。
        while consumed < incl {
            if p + 4 > len {
                return Err(MdlxError::Truncated { offset: p });
            }
            let subtag = u32_at(section, p);
            p += 4;
            consumed += 4;
            match subtag {
                // KATV（可见性 dim1）。
                0x5654_414b => {
                    att.visibility =
                        Some(read_key_track(section, &mut p, &mut consumed, 1, subtag)?)
                }
                _ => {
                    if p + 4 > len {
                        return Err(MdlxError::Truncated { offset: p });
                    }
                    let l = u32_at(section, p);
                    p += 4;
                    consumed += 4;
                    let want = l.wrapping_sub(4) as usize;
                    let skip = want.min(len - p);
                    p += skip;
                    consumed += skip;
                }
            }
            if consumed > incl {
                return Err(MdlxError::GenObjectKeysOverrun { tag, offset: p });
            }
        }
        out.push(att);
        p = rec_start + consumed;
    }
    Ok(())
}

/// CLID 节（FUN_6f839920 转录：gen 核直读+shape u32+四型变体；无 incl
/// 无子块族——记录推进=gen 总长+4+变体宽）。
pub(super) fn parse_collision_shapes(
    section: &[u8],
    out: &mut Vec<CollisionShape>,
) -> Result<(), MdlxError> {
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        let gen_total = u32_at(section, p) as usize;
        let node = parse_gen_object(section, &mut p, u32::from_le_bytes(*b"CLID"))?;
        if p + 4 > len {
            return Err(MdlxError::Truncated { offset: p });
        }
        let shape = u32_at(section, p);
        p += 4;
        // 四型变体宽（switch 无 default——未知 shape=零字段读、原样推进）。
        let field_count = match shape {
            0 => 6,
            1 => 5,
            2 => 4,
            3 => 2,
            _ => 0,
        };
        if p + field_count * 4 > len {
            return Err(MdlxError::Truncated { offset: p });
        }
        let mut fields = [0.0f32; 6];
        for f in fields.iter_mut().take(field_count) {
            *f = f32_at(section, p);
            p += 4;
        }
        let _ = gen_total;
        out.push(CollisionShape {
            node,
            shape,
            fields,
        });
    }
    Ok(())
}
