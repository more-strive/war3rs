//! 相机记录及其变换、滚转和可见性键轨。

use super::reader::{f32_at, fixed_str_at, read_vec3, u32_at};
use super::tracks::read_key_track;
use super::{KeyTrackF32, MdlxError};

/// 相机（FUN_6f837b10 体：`[incl][名 0x50][pos vec3][f32×3][target vec3]`
/// 定长头 0x78+KCTR/KTTR（dim3）/KCRL/KCVS（dim1）子块族+未知跳段〔刀5
/// 全链转录〕；E-0189 契约=模型相机节点）。三 f32 语义（E-0295 事实⑱⑳：
/// 转换站 `FUN_6f13f240` 把节点三浮点零换算写入 `CCamera` 轨——**字段名
/// 2026-11-25 勘正**：旧 `unknown_f32`/`far_z_hint` 系语义未证时的占位名）：
/// 节点 +0x5c=**fov**（轨 #4 → +0x114）、+0x60=**far**（轨 #2 → +0xac）、
/// +0x64=**near**（轨 #3 → +0xcc）；运行期对合=E-0297 运行期注记三
/// （`_exp` 相机 +0xac=70000.0/+0xcc=331.0）。
#[derive(Debug, Clone, PartialEq)]
pub struct Camera {
    pub name: String,
    pub position: [f32; 3],
    /// 视场角（E-0189 FieldOfView 域；节点 +0x5c，零换算）。
    pub fov: f32,
    /// 远裁剪（节点 +0x60，零换算；`_exp` 真档 70000.0）。
    pub far_clip: f32,
    /// 近裁剪（节点 +0x64，零换算；`_exp` 真档 331.0/基档 500.0）。
    pub near_clip: f32,
    pub target: [f32; 3],
    /// KCTR 位移键轨（dim3；FUN_6f81bd40 消费面——「translation keys」错串）。
    pub translation: Option<KeyTrackF32>,
    /// KTTR 目标位移键轨（dim3——「target translation keys」）。
    pub target_translation: Option<KeyTrackF32>,
    /// KCRL roll 键轨（dim1；FUN_6f833320 消费面——「roll keys」）。
    pub roll: Option<KeyTrackF32>,
    /// KCVS 可见性键轨（dim1；FUN_6f826dc0 消费面——「visibility keys」；
    /// 四字符=asm 常量 0x5356434b 的 LE 字节序「KCVS」）。
    pub visibility: Option<KeyTrackF32>,
}

pub(super) fn parse_cameras(section: &[u8], out: &mut Vec<Camera>) -> Result<(), MdlxError> {
    let mut p = 0usize;
    let len = section.len();
    while p < len {
        // 记录头定长 0x78（越节尾=截断面；原版读原语失败面同义）。
        if p + 0x78 > len {
            return Err(MdlxError::Truncated { offset: p });
        }
        let rec_start = p;
        let incl = u32_at(section, p) as usize;
        let c_end = p + incl;
        if c_end > len {
            return Err(MdlxError::SectionLengthOverrun {
                tag: u32::from_le_bytes(*b"CAMS"),
                offset: p,
                length: incl as u32,
            });
        }
        p += 4;
        let name = fixed_str_at(section, p, 0x50);
        p += 0x50;
        let position = read_vec3(section, &mut p)?;
        // 三 f32 定长域（记录 +0x60 起，紧随 position）：fov / far / near——
        // 与引擎节点域 +0x5c/+0x60/+0x64 字段序一一对应（E-0295 事实⑱⑳）。
        let fov = f32_at(section, p);
        let far_clip = f32_at(section, p + 4);
        let near_clip = f32_at(section, p + 8);
        p += 12;
        let target = read_vec3(section, &mut p)?;
        let mut cam = Camera {
            name,
            position,
            fov,
            far_clip,
            near_clip,
            target,
            translation: None,
            target_translation: None,
            roll: None,
            visibility: None,
        };
        // 子块族（FUN_6f837b10 定长头 0x78 后循环；dim1/dim3 读体+
        // 未知跳段 FUN_6f81e7f0；消费越 incl=「Camera」错误面）。
        let mut consumed = 0x78usize;
        while consumed < incl {
            if p + 4 > len {
                return Err(MdlxError::Truncated { offset: p });
            }
            let subtag = u32_at(section, p);
            p += 4;
            consumed += 4;
            match subtag {
                // KCTR（位移 dim3）。
                0x5254_434b => {
                    cam.translation = Some(read_camera_track(
                        section,
                        &mut p,
                        &mut consumed,
                        3,
                        subtag,
                    )?)
                }
                // KTTR（目标位移 dim3）。
                0x5254_544b => {
                    cam.target_translation = Some(read_camera_track(
                        section,
                        &mut p,
                        &mut consumed,
                        3,
                        subtag,
                    )?)
                }
                // KCRL（roll dim1）。
                0x4c52_434b => {
                    cam.roll = Some(read_camera_track(
                        section,
                        &mut p,
                        &mut consumed,
                        1,
                        subtag,
                    )?)
                }
                // KCVS（可见性 dim1；asm 0x5356434b）。
                0x5356_434b => {
                    cam.visibility = Some(read_camera_track(
                        section,
                        &mut p,
                        &mut consumed,
                        1,
                        subtag,
                    )?)
                }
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
                return Err(MdlxError::CameraOverrun { offset: p });
            }
        }
        out.push(cam);
        // 游标=消费计数推进（FUN_6f837b10 成功出口 `*param_2 += local_8`；
        // 常规 consumed==incl；incl<0x78 退化记录按 0x78 走——原版形）。
        p = rec_start + consumed;
    }
    Ok(())
}

/// 相机键轨读面（读体族同构；错误面换「camera section」串族）。
fn read_camera_track(
    section: &[u8],
    p: &mut usize,
    consumed: &mut usize,
    dim: usize,
    subtag: u32,
) -> Result<KeyTrackF32, MdlxError> {
    read_key_track(section, p, consumed, dim, subtag).map_err(|e| match e {
        MdlxError::GenObjectKeyRead { subtag, offset } => {
            MdlxError::CameraKeyRead { subtag, offset }
        }
        other => other,
    })
}
