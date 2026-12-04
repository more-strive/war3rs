//! 粒子与条带发射器的模型记录及分节解析。

use super::nodes::parse_gen_object;
use super::reader::{f32_at, fixed_str_at, u32_at};
use super::tracks::read_key_track;
use super::{GenObject, KeyTrackF32, MdlxError};

/// 粒子发射器 2（PRE2：FUN_6f836d80 节体+FUN_6f836840 读体——gen 核+
/// 171B 尾（8×f32+4×u32+11×f32〔2 独立+3×vec3〕+3 字节+3×f32+12×u32+
/// 4×u32）+KP2R「variation」/KP2L「latitude」/KP2E「emission rate」/
/// KP2G「gravity」/KP2N「length」/KP2S「speed」/KP2W「width」（均 dim1，
/// FUN_6f833320）/KP2V「visibility」（dim1，FUN_6f826dc0）子块族；id 表
/// 注册 typeId 0x80000000。尾字段语义细分未证=原样承载。
#[derive(Debug, Clone, PartialEq)]
pub struct ParticleEmitter2 {
    pub node: GenObject,
    pub floats8: [f32; 8],
    pub dwords4: [u32; 4],
    pub floats11: [f32; 11],
    pub bytes3: [u8; 3],
    pub floats3: [f32; 3],
    pub dwords12: [u32; 12],
    pub dwords4b: [u32; 4],
    /// KP2R（dim1「variation portion」）。
    pub variation: Option<KeyTrackF32>,
    /// KP2L（dim1「latitude portion」）。
    pub latitude: Option<KeyTrackF32>,
    /// KP2E（dim1「emission rate portion」）。
    pub emission_rate: Option<KeyTrackF32>,
    /// KP2G（dim1「gravity portion」）。
    pub gravity: Option<KeyTrackF32>,
    /// KP2N（dim1「length keys portion」）。
    pub length: Option<KeyTrackF32>,
    /// KP2S（dim1「speed portion」）。
    pub speed: Option<KeyTrackF32>,
    /// KP2W（dim1「width keys portion」）。
    pub width: Option<KeyTrackF32>,
    /// KP2V（dim1「visibility keys portion」）。
    pub visibility: Option<KeyTrackF32>,
}

/// 粒子发射器 1（PREM：FUN_6f834910 节体+FUN_6f834630 读体——gen 核+
/// `[4×f32][路径 0x104][2×f32]`+KPLN「longitude」/KPEE「emission rate」/
/// KPEG「gravity」/KPEL「particle life」/KPES「particle speed」/KPLT
/// 「latitude」（dim1，FUN_6f833320）/KPEV「visibility」（dim1，
/// FUN_6f826dc0）子块族；id 表注册 typeId 0x60000000）。
#[derive(Debug, Clone, PartialEq)]
pub struct ParticleEmitter1 {
    pub node: GenObject,
    pub floats4: [f32; 4],
    pub path: String,
    pub floats2: [f32; 2],
    pub longitude: Option<KeyTrackF32>,
    pub emission_rate: Option<KeyTrackF32>,
    pub gravity: Option<KeyTrackF32>,
    pub particle_life: Option<KeyTrackF32>,
    pub speed: Option<KeyTrackF32>,
    pub latitude: Option<KeyTrackF32>,
    pub visibility: Option<KeyTrackF32>,
}

/// 条带发射器（RIBB：FUN_6f83b730 节体+FUN_6f83b440 读体——gen 核+
/// 52B 尾（7×f32+4×u32+1×u32〔FUN_6f8ae980 读变体〕+1×f32）+KRCO
/// 「color」（dim3，FUN_6f82ab80）/KRHA「height above」/KRHB「height
/// below」/KRAL「alpha」（dim1，FUN_6f833320）/KRVS「visibility」（dim1，
/// FUN_6f826dc0）/KRTX「texture slot keys」（**整型值族** FUN_6f83a360
/// 经 FUN_6f81d9a0——字节模板与 dim1 同构，值域=int 按位承载）子块族；
/// id 表注册 typeId 0xa0000000）。
#[derive(Debug, Clone, PartialEq)]
pub struct RibbonEmitter {
    pub node: GenObject,
    pub floats7: [f32; 7],
    pub dwords4: [u32; 4],
    /// 第五 u32（FUN_6f8ae980 读变体；真档值 6=纹理槽数带）。
    pub dword5: u32,
    pub float8: f32,
    pub color: Option<KeyTrackF32>,
    pub height_above: Option<KeyTrackF32>,
    pub height_below: Option<KeyTrackF32>,
    pub alpha: Option<KeyTrackF32>,
    pub visibility: Option<KeyTrackF32>,
    /// KRTX（整型值按位承载；语义=纹理槽索引族）。
    pub texture_slot: Option<KeyTrackF32>,
}

/// PRE2 节（FUN_6f836d80/6f836840 转录：`[incl][gen 核][171B 尾]`+KP2
/// 子块族；消费越 incl=「ParticleEmitters2」面）。
pub(super) fn parse_particle_emitters2(
    section: &[u8],
    out: &mut Vec<ParticleEmitter2>,
) -> Result<(), MdlxError> {
    let tag = u32::from_le_bytes(*b"PRE2");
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
        if p + 171 > len {
            return Err(MdlxError::Truncated { offset: p });
        }
        let mut floats8 = [0.0f32; 8];
        for (i, f) in floats8.iter_mut().enumerate() {
            *f = f32_at(section, p + i * 4);
        }
        p += 32;
        let mut dwords4 = [0u32; 4];
        for (i, d) in dwords4.iter_mut().enumerate() {
            *d = u32_at(section, p + i * 4);
        }
        p += 16;
        let mut floats11 = [0.0f32; 11];
        for (i, f) in floats11.iter_mut().enumerate() {
            *f = f32_at(section, p + i * 4);
        }
        p += 44;
        let bytes3 = [section[p], section[p + 1], section[p + 2]];
        p += 3;
        let mut floats3 = [0.0f32; 3];
        for (i, f) in floats3.iter_mut().enumerate() {
            *f = f32_at(section, p + i * 4);
        }
        p += 12;
        let mut dwords12 = [0u32; 12];
        for (i, d) in dwords12.iter_mut().enumerate() {
            *d = u32_at(section, p + i * 4);
        }
        p += 48;
        let mut dwords4b = [0u32; 4];
        for (i, d) in dwords4b.iter_mut().enumerate() {
            *d = u32_at(section, p + i * 4);
        }
        p += 16;
        consumed += 171;
        let mut emitter = ParticleEmitter2 {
            node,
            floats8,
            dwords4,
            floats11,
            bytes3,
            floats3,
            dwords12,
            dwords4b,
            variation: None,
            latitude: None,
            emission_rate: None,
            gravity: None,
            length: None,
            speed: None,
            width: None,
            visibility: None,
        };
        // KP2 子块族（FUN_6f836840 分派：dim1 读体+未知跳段）。
        let read_dim1 = |field: &mut Option<KeyTrackF32>,
                         p: &mut usize,
                         consumed: &mut usize,
                         subtag: u32|
         -> Result<(), MdlxError> {
            let t = read_key_track(section, p, consumed, 1, subtag).map_err(|e| match e {
                MdlxError::GenObjectKeyRead { subtag, offset } => {
                    MdlxError::Emitter2KeyRead { subtag, offset }
                }
                other => other,
            })?;
            *field = Some(t);
            Ok(())
        };
        while consumed < incl {
            if p + 4 > len {
                return Err(MdlxError::Truncated { offset: p });
            }
            let subtag = u32_at(section, p);
            p += 4;
            consumed += 4;
            match subtag {
                0x5232_504b => read_dim1(&mut emitter.variation, &mut p, &mut consumed, subtag)?, // KP2R
                0x4c32_504b => read_dim1(&mut emitter.latitude, &mut p, &mut consumed, subtag)?, // KP2L
                0x4532_504b => {
                    read_dim1(&mut emitter.emission_rate, &mut p, &mut consumed, subtag)?
                } // KP2E
                0x4732_504b => read_dim1(&mut emitter.gravity, &mut p, &mut consumed, subtag)?, // KP2G
                0x4e32_504b => read_dim1(&mut emitter.length, &mut p, &mut consumed, subtag)?, // KP2N
                0x5332_504b => read_dim1(&mut emitter.speed, &mut p, &mut consumed, subtag)?, // KP2S
                0x5732_504b => read_dim1(&mut emitter.width, &mut p, &mut consumed, subtag)?, // KP2W
                0x5632_504b => read_dim1(&mut emitter.visibility, &mut p, &mut consumed, subtag)?, // KP2V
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
        out.push(emitter);
        p = rec_start + consumed;
    }
    Ok(())
}

/// PREM 节（FUN_6f834910/6f834630 转录：`[incl][gen 核][4×f32][路径
/// 0x104][2×f32]`〔尾 0x11c=284B〕+KPE 族子块族）。
pub(super) fn parse_particle_emitters1(
    section: &[u8],
    out: &mut Vec<ParticleEmitter1>,
) -> Result<(), MdlxError> {
    let tag = u32::from_le_bytes(*b"PREM");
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
        if p + 0x11c > len {
            return Err(MdlxError::Truncated { offset: p });
        }
        let mut floats4 = [0.0f32; 4];
        for (i, f) in floats4.iter_mut().enumerate() {
            *f = f32_at(section, p + i * 4);
        }
        p += 16;
        let path = fixed_str_at(section, p, 0x104);
        p += 0x104;
        let floats2 = [f32_at(section, p), f32_at(section, p + 4)];
        p += 8;
        consumed += 0x11c;
        let mut emitter = ParticleEmitter1 {
            node,
            floats4,
            path,
            floats2,
            longitude: None,
            emission_rate: None,
            gravity: None,
            particle_life: None,
            speed: None,
            latitude: None,
            visibility: None,
        };
        // KPE 子块族（FUN_6f834630 分派：dim1 读体+未知跳段）。
        while consumed < incl {
            if p + 4 > len {
                return Err(MdlxError::Truncated { offset: p });
            }
            let subtag = u32_at(section, p);
            p += 4;
            consumed += 4;
            let field = match subtag {
                0x4e4c_504b => &mut emitter.longitude,     // KPLN
                0x4545_504b => &mut emitter.emission_rate, // KPEE
                0x4745_504b => &mut emitter.gravity,       // KPEG
                0x4c45_504b => &mut emitter.particle_life, // KPEL
                0x5345_504b => &mut emitter.speed,         // KPES
                0x544c_504b => &mut emitter.latitude,      // KPLT
                0x5645_504b => &mut emitter.visibility,    // KPEV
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
                    if consumed > incl {
                        return Err(MdlxError::GenObjectKeysOverrun { tag, offset: p });
                    }
                    continue;
                }
            };
            *field = Some(read_key_track(section, &mut p, &mut consumed, 1, subtag)?);
            if consumed > incl {
                return Err(MdlxError::GenObjectKeysOverrun { tag, offset: p });
            }
        }
        out.push(emitter);
        p = rec_start + consumed;
    }
    Ok(())
}

/// RIBB 节（FUN_6f83b730/6f83b440 转录：`[incl][gen 核][52B 尾]`+KRCO/
/// KRHA/KRHB/KRAL/KRVS/KRTX 子块族）。
pub(super) fn parse_ribbon_emitters(
    section: &[u8],
    out: &mut Vec<RibbonEmitter>,
) -> Result<(), MdlxError> {
    let tag = u32::from_le_bytes(*b"RIBB");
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
        if p + 52 > len {
            return Err(MdlxError::Truncated { offset: p });
        }
        let mut floats7 = [0.0f32; 7];
        for (i, f) in floats7.iter_mut().enumerate() {
            *f = f32_at(section, p + i * 4);
        }
        p += 28;
        let mut dwords4 = [0u32; 4];
        for (i, d) in dwords4.iter_mut().enumerate() {
            *d = u32_at(section, p + i * 4);
        }
        p += 16;
        let dword5 = u32_at(section, p);
        p += 4;
        let float8 = f32_at(section, p);
        p += 4;
        consumed += 52;
        let mut ribbon = RibbonEmitter {
            node,
            floats7,
            dwords4,
            dword5,
            float8,
            color: None,
            height_above: None,
            height_below: None,
            alpha: None,
            visibility: None,
            texture_slot: None,
        };
        // KR* 子块族（FUN_6f83b440 分派：dim1/dim3 读体+未知跳段）。
        while consumed < incl {
            if p + 4 > len {
                return Err(MdlxError::Truncated { offset: p });
            }
            let subtag = u32_at(section, p);
            p += 4;
            consumed += 4;
            let (dim, field): (usize, &mut Option<KeyTrackF32>) = match subtag {
                0x4f43_524b => (3, &mut ribbon.color),        // KRCO
                0x4148_524b => (1, &mut ribbon.height_above), // KRHA
                0x4248_524b => (1, &mut ribbon.height_below), // KRHB
                0x4c41_524b => (1, &mut ribbon.alpha),        // KRAL
                0x5356_524b => (1, &mut ribbon.visibility),   // KRVS
                0x5854_524b => (1, &mut ribbon.texture_slot), // KRTX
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
                    if consumed > incl {
                        return Err(MdlxError::GenObjectKeysOverrun { tag, offset: p });
                    }
                    continue;
                }
            };
            *field = Some(read_key_track(section, &mut p, &mut consumed, dim, subtag)?);
            if consumed > incl {
                return Err(MdlxError::GenObjectKeysOverrun { tag, offset: p });
            }
        }
        out.push(ribbon);
        p = rec_start + consumed;
    }
    Ok(())
}
