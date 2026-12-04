//! MDLX 容器的区间检查与分节分派。

use super::camera::parse_cameras;
use super::emitters::{parse_particle_emitters1, parse_particle_emitters2, parse_ribbon_emitters};
use super::events::{parse_events, parse_sound_emitters, parse_sounds};
use super::mesh::{
    parse_geoset_animations, parse_geosets, parse_materials, parse_texture_animations,
};
use super::nodes::{
    parse_attachments, parse_bones, parse_collision_shapes, parse_gen_section, parse_lights,
};
use super::{MdlxError, MdlxModel, ModelHeader, SectionSpan, SectionTag, Sequence, Texture};

/// 字节游标（读原语族 `FUN_6f8ae920/940/980/aa0/8d0` 转录面）。
struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn u32(&mut self) -> Option<u32> {
        let b = self.bytes.get(self.pos..self.pos + 4)?;
        self.pos += 4;
        Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn f32(&mut self) -> Option<f32> {
        self.u32().map(f32::from_bits)
    }

    fn vec3(&mut self) -> Option<[f32; 3]> {
        Some([self.f32()?, self.f32()?, self.f32()?])
    }

    /// 定长串（NUL 填充；截 NUL 首现，Latin-1 承载——路径 ASCII 域）。
    fn fixed_str(&mut self, n: usize) -> Option<String> {
        let b = self.bytes.get(self.pos..self.pos + n)?;
        self.pos += n;
        Some(
            b.split(|&c| c == 0)
                .next()
                .unwrap_or(&[])
                .iter()
                .map(|&c| c as char)
                .collect(),
        )
    }
}

/// 解析（装载头 `FUN_6f819a80` 走查序转录：魔数门→循环「标记+节长→越界门→
/// 分派」→总长门；未知标记=保留区间跳段=Warning 语义不致命）。
pub fn parse(bytes: &[u8]) -> Result<MdlxModel, MdlxError> {
    let total = bytes.len();
    if total < 4 || &bytes[..4] != b"MDLX" {
        return Err(MdlxError::NotBinaryModel);
    }
    let mut cur = Cursor { bytes, pos: 4 };
    let mut model = MdlxModel::default();
    // 走查累计（装载头 uVar7 同义：节头 8B+节长累计，与总长对账）。
    let mut walked = 4usize;
    loop {
        if walked == total {
            break;
        }
        if total - walked < 8 {
            return Err(MdlxError::Truncated { offset: walked });
        }
        let tag = cur.u32().unwrap();
        let length = cur.u32().unwrap();
        walked += 8;
        let start = walked;
        let end = start
            .checked_add(length as usize)
            .ok_or(MdlxError::SectionLengthOverrun {
                tag,
                offset: start,
                length,
            })?;
        if end > total {
            return Err(MdlxError::SectionLengthOverrun {
                tag,
                offset: start,
                length,
            });
        }
        let span = SectionSpan {
            tag: SectionTag::from_u32(tag),
            start,
            end,
        };
        // 零长节不分派（FUN_6f819a80 `if (iVar2 != 0)`：越界门之后仅非零节进
        // 装载头——2026-11-26 w44④ 对账补丁，伪码 e235f 在档）；区间照录。
        if length == 0 {
            model.sections.push(span);
            walked = end;
            continue;
        }
        // 分派（FUN_6f81b330 等值臂；未知=区间保留跳段）。
        match SectionTag::from_u32(tag) {
            SectionTag::Vers => {
                if length != 4 {
                    return Err(MdlxError::InvalidVersLength { length });
                }
                model.version = Some(cur.u32().unwrap());
            }
            SectionTag::Modl => {
                if length != 0x174 {
                    return Err(MdlxError::InvalidModlLength { length });
                }
                let name = cur.fixed_str(0x50).unwrap();
                let path = cur.fixed_str(0x104).unwrap();
                let scalar = cur.f32().unwrap();
                let bounds_min = cur.vec3().unwrap();
                let bounds_max = cur.vec3().unwrap();
                let trailing = cur.u32().unwrap();
                model.header = Some(ModelHeader {
                    name,
                    path,
                    scalar,
                    bounds_min,
                    bounds_max,
                    trailing,
                });
            }
            SectionTag::Seqs => {
                if length % 0x84 != 0 {
                    return Err(MdlxError::NonIntegralSequences { length });
                }
                for _ in 0..(length / 0x84) {
                    let name = cur.fixed_str(0x50).unwrap();
                    let a = cur.u32().unwrap();
                    let b = cur.u32().unwrap();
                    let move_speed = cur.f32().unwrap();
                    let non_looping = cur.u32().unwrap();
                    let rarity = cur.f32().unwrap();
                    let sync_point = cur.u32().unwrap();
                    let extent = cur.f32().unwrap();
                    let bounds_min = cur.vec3().unwrap();
                    let bounds_max = cur.vec3().unwrap();
                    model.sequences.push(Sequence {
                        name,
                        interval: (a, b),
                        move_speed,
                        non_looping,
                        rarity,
                        sync_point,
                        extent,
                        bounds_min,
                        bounds_max,
                    });
                }
            }
            SectionTag::Glbs => {
                if length % 4 != 0 {
                    return Err(MdlxError::NonIntegralGlobalSequences { length });
                }
                for _ in 0..(length / 4) {
                    model.global_sequences.push(cur.u32().unwrap());
                }
            }
            SectionTag::Texs => {
                if length % 0x10c != 0 {
                    return Err(MdlxError::NonIntegralTextures { length });
                }
                for _ in 0..(length / 0x10c) {
                    let replaceable = cur.u32().unwrap();
                    let path = cur.fixed_str(0x104).unwrap();
                    let flags = cur.u32().unwrap();
                    model.textures.push(Texture {
                        replaceable,
                        path,
                        flags,
                    });
                }
            }
            SectionTag::Pivt => {
                for _ in 0..(length / 0xc) {
                    model.pivots.push(cur.vec3().unwrap());
                }
                // 不足 0xc 的尾零头：区间保留（原版循环以 0xc 步进消费）。
                cur.pos = end;
            }
            SectionTag::Geos => {
                parse_geosets(&bytes[start..end], &mut model.geosets)?;
                cur.pos = end;
            }
            SectionTag::Mtls => {
                parse_materials(&bytes[start..end], &mut model.materials)?;
                cur.pos = end;
            }
            SectionTag::Cams => {
                parse_cameras(&bytes[start..end], &mut model.cameras)?;
                cur.pos = end;
            }
            SectionTag::Bone => {
                parse_bones(&bytes[start..end], &mut model.bones)?;
                cur.pos = end;
            }
            SectionTag::Help => {
                parse_gen_section(
                    &bytes[start..end],
                    u32::from_le_bytes(*b"HELP"),
                    &mut model.helpers,
                )?;
                cur.pos = end;
            }
            SectionTag::Txan => {
                parse_texture_animations(&bytes[start..end], &mut model.texture_animations)?;
                cur.pos = end;
            }
            SectionTag::Evts => {
                parse_events(&bytes[start..end], &mut model.events)?;
                cur.pos = end;
            }
            SectionTag::Snds => {
                parse_sounds(&bytes[start..end], &mut model.sounds)?;
                cur.pos = end;
            }
            SectionTag::Snem => {
                parse_sound_emitters(&bytes[start..end], &mut model.sound_emitters)?;
                cur.pos = end;
            }
            SectionTag::Ribb => {
                parse_ribbon_emitters(&bytes[start..end], &mut model.ribbon_emitters)?;
                cur.pos = end;
            }
            SectionTag::Clid => {
                parse_collision_shapes(&bytes[start..end], &mut model.collision_shapes)?;
                cur.pos = end;
            }
            SectionTag::Atch => {
                parse_attachments(&bytes[start..end], &mut model.attachments)?;
                cur.pos = end;
            }
            SectionTag::Prem => {
                parse_particle_emitters1(&bytes[start..end], &mut model.particle_emitters1)?;
                cur.pos = end;
            }
            SectionTag::Pre2 => {
                parse_particle_emitters2(&bytes[start..end], &mut model.particle_emitters2)?;
                cur.pos = end;
            }
            SectionTag::Geoa => {
                parse_geoset_animations(&bytes[start..end], &mut model.geoset_animations)?;
                cur.pos = end;
            }
            SectionTag::Lite => {
                // 版本门：model+0x3a8 运行值>699 追加环境光四元（FUN_6f831740
                // param_3；VERS 已见值——声明序在前的运行态）。
                let version = model.version.unwrap_or(0);
                parse_lights(&bytes[start..end], &mut model.lights, version)?;
                cur.pos = end;
            }
            _ => {
                // 容器级/未知：跳段（FUN_6f8ae880 同义；游标直达节尾）。
                cur.pos = end;
            }
        }
        walked = end;
        model.sections.push(span);
    }
    if walked != total {
        return Err(MdlxError::FileOverrun { end: walked, total });
    }
    Ok(model)
}
