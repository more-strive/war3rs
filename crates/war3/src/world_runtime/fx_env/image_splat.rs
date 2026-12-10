//! E5 图像 0xa0 池与地面贴花 0x50 池（E-0313 Q4；`e0313-fx-env-emu.txt` D1–D2）。
//!
//! **U-5 显式安全口径**：
//! 1. 原版图像 9 个 setter/Destroy 仅判 `h == -1` 且无上界检查（越界直接写内存）。产品安全 Rust
//!    中对 `h < 0 || h >= images.len()` 一律静默忽略（禁止越界写）；
//! 2. 原版 `SetImageAboveWater(h, flag)` 读 native 第 3 栈槽置 bit10（JASS 签名仅 2 参→栈残留）。
//!    产品 JASS 桥调 [`ImageSplatManager::set_image_above_water`] 默认 `slot3_water_alpha = false`
//!    以消除栈残留 UB；同时提供 [`ImageSplatManager::set_image_above_water_raw`] 显式传入第 3 槽
//!    以机械对拍 D1 全部 4 组真字节位型 `[0x6b, 0x26b, 0x46b, 0x66b]`。

use std::collections::{BTreeMap, BTreeSet};

use crate::slk::{parse_slk, SlkError};

use super::{
    cvttss2si_i32, pack_argb_bytes, slk_cell_f32, slk_cell_i32, slk_cell_str, slk_header_map,
};

/// 图像位域旗标（`rec+0x04`）。
pub const IMG_FLAG_OCCUPIED: u32 = 0x0001;
pub const IMG_FLAG_VISIBLE: u32 = 0x0002;
pub const IMG_FLAG_UBERSPLAT_LINK: u32 = 0x0004;
pub const IMG_FLAG_DIRTY: u32 = 0x0008;
pub const IMG_FLAG_CONST_HEIGHT: u32 = 0x0010;
pub const IMG_FLAG_RENDER: u32 = 0x0020;
pub const IMG_FLAG_RENDER_ALWAYS: u32 = 0x0040;
pub const IMG_FLAG_ABOVE_WATER: u32 = 0x0200;
pub const IMG_FLAG_ABOVE_WATER_ALPHA: u32 = 0x0400;

/// 图像 `type == 0` 阴影前缀（`0x6fa5919c`）。
pub const IMAGE_SHADOWS_PREFIX: &str = "ReplaceableTextures\\Shadows\\";

/// E8 贴花推进 dt 门（`[0x6f95be14] = 0x3b800000 = 0.00390625f = 2^-8`；
/// `comiss gate, dt; jae ⇒ 跳过`＝dt ≤ 门值不推进，含恰等）。
pub const UBERSPLAT_DT_GATE: f32 = 0.003_906_25;

/// E8 贴花 dt→tick 系数（`[0x6f994ed0] = 0x43800000 = 256.0f`；与 E5 `trunc(v*256)` 同式）。
pub const UBERSPLAT_TICK_SCALE: f32 = 256.0;

/// UberSplatData 装载记录 Sound 列槽（`FUN_6f766f90` 列映射，E-0279 增补⑯②勘正：
/// **单槽非双槽**——勘正增补⑪「Sound→0x54/0x58 双槽」读法＝列映射体 edx→call→store
/// 错位一格的解析伪影）。
pub const UBER_RECORD_SOUND_SLOT: u32 = 0x58;
/// UberSplatData 装载记录 EndA 列槽（`0x54`；同上勘正——0x54=EndA 列槽）。
pub const UBER_RECORD_ENDA_SLOT: u32 = 0x54;

/// 图像记录（`0xa0` B，`FUN_6f70d8e0`）。
#[derive(Debug, Clone, PartialEq)]
pub struct ImageRecord {
    pub image_type: i32,
    pub flags: u32,
    pub const_height: f32,
    pub pos: [f32; 3],
    /// `+0x18/+0x1c`（`originZ` 丢弃）。
    pub origin_xy: [f32; 2],
    /// `+0x20/+0x24`（`sizeZ` 丢弃）。
    pub size_xy: [f32; 2],
    /// `+0x28/+0x2c = 2 - trunc(size * -0.0078125)`。
    pub subdiv_xy: [i32; 2],
    /// `+0x48` 颜色（初值 `0xffffffff`）。
    pub color: u32,
    /// `+0x4c` 纹理路径（`None` = 未装/已释放）。
    pub texture_path: Option<String>,
}

impl ImageRecord {
    /// 网格细分数公式：`2 - cvttss2si(size * -0.0078125f)`（`512→6, 128→3, 100→2`）。
    #[inline]
    pub fn calc_subdiv(size: f32) -> i32 {
        2i32.wrapping_sub(cvttss2si_i32(size * -0.0078125f32))
    }

    /// 纹理路径拼接（`FUN_6f73ca20`：`imageType == 0` 拼 Shadows 前缀，否则原样）。
    pub fn resolve_texture_path(file: &str, image_type: i32) -> String {
        if image_type == 0 {
            format!("{IMAGE_SHADOWS_PREFIX}{file}")
        } else {
            file.to_string()
        }
    }
}

/// `CUberSplatInfo`（`Splats\UberSplatData.slk` 22 列单行记录）。
#[derive(Debug, Clone, PartialEq)]
pub struct UberSplatDataRow {
    pub name: String,
    pub comment: String,
    pub dir: String,
    pub file: String,
    pub texture_path: String,
    pub scale: f32,
    pub birth_time: f32,
    pub pause_time: f32,
    pub decay: f32,
    pub blend_mode: i32,
    pub start_color: u32,
    pub middle_color: u32,
    pub end_color: u32,
    /// Sound 列原文格（E-0279 增补⑯②语料勘正：真档 53 行 {NULL 52, INIT 1}——
    /// INIT 行 Sound=INIT 自名，勘正增补⑪「全 NULL」；槽位见 [`UBER_RECORD_SOUND_SLOT`]）。
    pub sound: String,
}

/// `Splats\UberSplatData.slk` 表（`[0x6fbee134]`，22 列）。
#[derive(Debug, Clone, Default)]
pub struct UberSplatDataTable {
    rows: BTreeMap<String, UberSplatDataRow>,
}

impl UberSplatDataTable {
    /// 解析 `Splats\UberSplatData.slk` 原文字节（`FUN_6f766f90` 22 列）。
    pub fn from_slk_bytes(bytes: &[u8]) -> Result<Self, SlkError> {
        let doc = parse_slk(bytes)?;
        let col_of = slk_header_map(&doc);
        let idx = |k: &str| col_of.get(&k.to_ascii_lowercase()).copied();
        let pack_cols = |r: usize, kr: &str, kg: &str, kb: &str, ka: &str| -> u32 {
            let vr = idx(kr).map_or(0, |c| slk_cell_i32(doc.cell(c, r)));
            let vg = idx(kg).map_or(0, |c| slk_cell_i32(doc.cell(c, r)));
            let vb = idx(kb).map_or(0, |c| slk_cell_i32(doc.cell(c, r)));
            let va = idx(ka).map_or(0, |c| slk_cell_i32(doc.cell(c, r)));
            pack_argb_bytes(vr, vg, vb, va)
        };

        let (max_row, _) = doc.extent();
        let mut rows = BTreeMap::new();
        for r in 1..=max_row {
            let Some(name) = idx("Name").and_then(|c| slk_cell_str(doc.cell(c, r))) else {
                continue;
            };
            if name.is_empty() {
                continue;
            }
            let dir = idx("Dir")
                .and_then(|c| slk_cell_str(doc.cell(c, r)))
                .unwrap_or_default();
            let file = idx("file")
                .and_then(|c| slk_cell_str(doc.cell(c, r)))
                .unwrap_or_default();
            let texture_path = format!("{dir}\\{file}");
            let row = UberSplatDataRow {
                name: name.clone(),
                comment: idx("comment")
                    .and_then(|c| slk_cell_str(doc.cell(c, r)))
                    .unwrap_or_default(),
                dir,
                file,
                texture_path,
                scale: idx("Scale").map_or(0.0, |c| slk_cell_f32(doc.cell(c, r))),
                birth_time: idx("BirthTime").map_or(0.0, |c| slk_cell_f32(doc.cell(c, r))),
                pause_time: idx("PauseTime").map_or(0.0, |c| slk_cell_f32(doc.cell(c, r))),
                decay: idx("Decay").map_or(0.0, |c| slk_cell_f32(doc.cell(c, r))),
                blend_mode: idx("BlendMode").map_or(0, |c| slk_cell_i32(doc.cell(c, r))),
                start_color: pack_cols(r, "StartR", "StartG", "StartB", "StartA"),
                middle_color: pack_cols(r, "MiddleR", "MiddleG", "MiddleB", "MiddleA"),
                end_color: pack_cols(r, "EndR", "EndG", "EndB", "EndA"),
                sound: idx("Sound")
                    .and_then(|c| slk_cell_str(doc.cell(c, r)))
                    .unwrap_or_default(),
            };
            rows.insert(name, row);
        }
        Ok(Self { rows })
    }

    pub fn insert_row(&mut self, row: UberSplatDataRow) {
        self.rows.insert(row.name.clone(), row);
    }

    pub fn get(&self, name: &str) -> Option<&UberSplatDataRow> {
        self.rows.get(name)
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// 地面贴花记录（`0x50` B，`FUN_6f70cb70`）。
#[derive(Debug, Clone, PartialEq)]
pub struct UbersplatRecord {
    /// `+0x04` 相位起始 tick。
    pub phase_start_tick: i32,
    /// `+0x08` 总 tick。
    pub total_ticks: i32,
    /// `+0x0c..+0x18` 第一段色差（`[A, R, G, B]`）。
    pub delta1_argb: [i32; 4],
    /// `+0x1c..+0x28` 第二段色差（`[A, R, G, B]`）。
    pub delta2_argb: [i32; 4],
    /// `+0x2c` 内建图像槽号（`-1` = 无/已释）。
    pub image_slot: i32,
    /// `+0x30` 起始色（`ARGB`）。
    pub start_color: u32,
    /// `+0x34` 当前色（`ARGB`）。
    pub current_color: u32,
    /// `+0x38` 结束色（`ARGB`）。
    pub end_color: u32,
    /// `+0x3c` birth ticks（`trunc(birth * 256.0)`）。
    pub birth_ticks: i32,
    /// `+0x40` paused ticks（`trunc(paused * 256.0)`）。
    pub paused_ticks: i32,
    /// `+0x44` decay ticks（`trunc(decay * 256.0)`）。
    pub decay_ticks: i32,
    /// `+0x48` 暂停持续标志（`|paused| < 2^-22`）。
    pub paused_flag_48: bool,
    /// `+0x4c` 当前相位（`0`=birth、`1`=paused、`2`=decay）。
    pub phase_4c: u32,
}

/// 图像＋地面贴花联合管理器（共享 `[world+0x2c4]` 图像槽池；E5）。
#[derive(Debug, Clone, Default)]
pub struct ImageSplatManager {
    pub images: Vec<ImageRecord>,
    pub ubersplats: Vec<UbersplatRecord>,
    /// 贴花复用表（引擎 `[coll+0x14]` {+0x14 容量,+0x18 计数,+0x1c 数组}；**存槽号非指针**
    /// ——E-0313 增补（FXENV-EV3）D 节定谳）：尾弹（create）／尾压（destroy、装填失败回推、
    /// 逐帧完结）＝LIFO。
    pub ubersplat_free: Vec<usize>,
    pub ubersplat_table: UberSplatDataTable,
    /// 测试/宿主可注入的纹理装载失败名集合（含子串或精确路径失败）。
    pub fail_textures: BTreeSet<String>,
    /// 审计轨迹：纹理装载请求 `(resolved_path, load_flag)`。
    pub tex_load_log: Vec<(String, u32)>,
    /// 审计轨迹：纹理释放次数。
    pub tex_release_count: u32,
}

#[inline]
fn ticks_256(v: f32) -> i32 {
    cvttss2si_i32(v * 256.0f32)
}

#[inline]
fn unpack_argb(c: u32) -> [i32; 4] {
    [
        ((c >> 24) & 0xFF) as i32,
        ((c >> 16) & 0xFF) as i32,
        ((c >> 8) & 0xFF) as i32,
        (c & 0xFF) as i32,
    ]
}

impl ImageSplatManager {
    pub fn new() -> Self {
        Self::default()
    }

    fn texture_fails(&self, resolved_path: &str, raw_file: &str) -> bool {
        self.fail_textures.contains(resolved_path) || self.fail_textures.contains(raw_file)
    }

    /// `CreateImage@0x6f1de160 → FUN_6f713250`（`sizeZ`/`originZ` 丢弃；失败返 `-1` 且槽可立复用）。
    #[allow(clippy::too_many_arguments)]
    pub fn create_image(
        &mut self,
        file: &str,
        size_x: f32,
        size_y: f32,
        _size_z: f32,
        pos_x: f32,
        pos_y: f32,
        pos_z: f32,
        origin_x: f32,
        origin_y: f32,
        _origin_z: f32,
        image_type: i32,
    ) -> i32 {
        let slot_idx = if let Some(pos) = self
            .images
            .iter()
            .position(|r| (r.flags & IMG_FLAG_OCCUPIED) == 0)
        {
            pos
        } else {
            let idx = self.images.len();
            self.images.push(ImageRecord {
                image_type: 0,
                flags: IMG_FLAG_VISIBLE,
                const_height: 0.0,
                pos: [0.0; 3],
                origin_xy: [0.0; 2],
                size_xy: [0.0; 2],
                subdiv_xy: [0; 2],
                color: 0xFFFF_FFFF,
                texture_path: None,
            });
            idx
        };

        let resolved = ImageRecord::resolve_texture_path(file, image_type);
        let load_flag = if image_type == 4 { 2 } else { 1 };
        self.tex_load_log.push((resolved.clone(), load_flag));
        let fails = self.texture_fails(&resolved, file);

        let rec = &mut self.images[slot_idx];
        rec.image_type = image_type;
        rec.flags = IMG_FLAG_VISIBLE;
        rec.color = 0xFFFF_FFFF;

        if fails {
            rec.texture_path = None;
            return -1;
        }

        rec.texture_path = Some(resolved);
        rec.pos = [pos_x, pos_y, pos_z];
        rec.origin_xy = [origin_x, origin_y];
        rec.size_xy = [size_x, size_y];
        rec.subdiv_xy = [
            ImageRecord::calc_subdiv(size_x),
            ImageRecord::calc_subdiv(size_y),
        ];
        rec.flags = IMG_FLAG_OCCUPIED | IMG_FLAG_VISIBLE | IMG_FLAG_DIRTY; // 0x0b
        slot_idx as i32
    }

    fn image_mut(&mut self, handle: i32) -> Option<&mut ImageRecord> {
        if handle < 0 {
            return None;
        }
        self.images.get_mut(handle as usize)
    }

    pub fn image(&self, handle: i32) -> Option<&ImageRecord> {
        if handle < 0 {
            return None;
        }
        self.images.get(handle as usize)
    }

    /// `DestroyImage@0x6f1df660 → FUN_6f736750`：释放纹理、清 `bit0`（其余位与可见位不动）。
    pub fn destroy_image(&mut self, handle: i32) {
        let had_tex = match self.image_mut(handle) {
            Some(rec) => {
                rec.flags &= !IMG_FLAG_OCCUPIED;
                rec.texture_path.take().is_some()
            }
            None => return,
        };
        if had_tex {
            self.tex_release_count += 1;
        }
    }

    /// `ShowImage@0x6f1f7e00`（位 1 `0x2`，不置脏）。
    pub fn show_image(&mut self, handle: i32, flag: bool) {
        if let Some(rec) = self.image_mut(handle) {
            if flag {
                rec.flags |= IMG_FLAG_VISIBLE;
            } else {
                rec.flags &= !IMG_FLAG_VISIBLE;
            }
        }
    }

    /// `SetImagePosition@0x6f1f5a20`（写 pos + 置脏 `0x8`）。
    pub fn set_image_position(&mut self, handle: i32, x: f32, y: f32, z: f32) {
        if let Some(rec) = self.image_mut(handle) {
            rec.pos = [x, y, z];
            rec.flags |= IMG_FLAG_DIRTY;
        }
    }

    /// `SetImageConstantHeight@0x6f1f59f0`（位 4 `0x10` + 高度 + 脏）。
    pub fn set_image_constant_height(&mut self, handle: i32, flag: bool, height: f32) {
        if let Some(rec) = self.image_mut(handle) {
            if flag {
                rec.flags |= IMG_FLAG_CONST_HEIGHT;
            } else {
                rec.flags &= !IMG_FLAG_CONST_HEIGHT;
            }
            rec.const_height = height;
            rec.flags |= IMG_FLAG_DIRTY;
        }
    }

    /// `SetImageColor@0x6f1f59b0`（低字节打包，**不置脏**）。
    pub fn set_image_color(&mut self, handle: i32, r: i32, g: i32, b: i32, a: i32) {
        if let Some(rec) = self.image_mut(handle) {
            rec.color = pack_argb_bytes(r, g, b, a);
        }
    }

    /// `SetImageRender@0x6f1f5a60`（位 5 `0x20`）。
    pub fn set_image_render(&mut self, handle: i32, flag: bool) {
        if let Some(rec) = self.image_mut(handle) {
            if flag {
                rec.flags |= IMG_FLAG_RENDER;
            } else {
                rec.flags &= !IMG_FLAG_RENDER;
            }
        }
    }

    /// `SetImageRenderAlways@0x6f1f5a80`（位 6 `0x40`）。
    pub fn set_image_render_always(&mut self, handle: i32, flag: bool) {
        if let Some(rec) = self.image_mut(handle) {
            if flag {
                rec.flags |= IMG_FLAG_RENDER_ALWAYS;
            } else {
                rec.flags &= !IMG_FLAG_RENDER_ALWAYS;
            }
        }
    }

    /// `SetImageAboveWater@0x6f1f5990`（**U-5 安全口径**：`use_water_alpha` 显式或桥默认 `false`）。
    pub fn set_image_above_water_raw(&mut self, handle: i32, flag: bool, use_water_alpha: bool) {
        if let Some(rec) = self.image_mut(handle) {
            if flag {
                rec.flags |= IMG_FLAG_ABOVE_WATER;
            } else {
                rec.flags &= !IMG_FLAG_ABOVE_WATER;
            }
            if use_water_alpha {
                rec.flags |= IMG_FLAG_ABOVE_WATER_ALPHA;
            } else {
                rec.flags &= !IMG_FLAG_ABOVE_WATER_ALPHA;
            }
            rec.flags |= IMG_FLAG_DIRTY;
        }
    }

    /// `SetImageAboveWater` 安全默认入口（U-5：`use_water_alpha = false`，消除原版栈残留）。
    pub fn set_image_above_water(&mut self, handle: i32, flag: bool) {
        self.set_image_above_water_raw(handle, flag, false);
    }

    /// `SetImageType@0x6f1f5aa0`（写 `+0` 不置脏）。
    pub fn set_image_type(&mut self, handle: i32, image_type: i32) {
        if let Some(rec) = self.image_mut(handle) {
            rec.image_type = image_type;
        }
    }

    // ===== 地面贴花 Ubersplat（D2） =====

    /// `CreateUbersplat@0x6f1dee80 → FUN_6f76d800 → FUN_6f713ca0`（E-0313 增补（FXENV-EV3）
    /// D 节 E13 ①②）：SLK 行缺失在触表前返 `-1`（0x6f76d82d `or eax,-1`，不占槽）；复用表
    /// 非空 ⇒ **LIFO 尾弹**（0x6f713d37 `mov eax,[eax]`＝`[array+(count-1)*4]`、0x6f713d7c
    /// 计数 −1），空则新槽 `idx=[coll+8]++`；装填（内建图像创建）失败 ⇒ 槽号回推表尾
    /// （0x6f713e1d）并返 `-1`。句柄＝槽号。
    #[allow(clippy::too_many_arguments)]
    pub fn create_ubersplat(
        &mut self,
        x: f32,
        y: f32,
        name: &str,
        r: i32,
        g: i32,
        b: i32,
        a: i32,
        force_paused: bool,
        no_birth_time: bool,
    ) -> i32 {
        let Some(row) = self.ubersplat_table.get(name).cloned() else {
            return -1;
        };
        let slot = if let Some(idx) = self.ubersplat_free.pop() {
            idx
        } else {
            let idx = self.ubersplats.len();
            self.ubersplats.push(UbersplatRecord {
                phase_start_tick: 0,
                total_ticks: 0,
                delta1_argb: [0; 4],
                delta2_argb: [0; 4],
                image_slot: -1,
                start_color: 0,
                current_color: 0,
                end_color: 0,
                birth_ticks: 0,
                paused_ticks: 0,
                decay_ticks: 0,
                paused_flag_48: false,
                phase_4c: 0,
            });
            idx
        };

        let img_h = self.create_image(
            &row.texture_path,
            row.scale * 2.0f32,
            row.scale * 2.0f32,
            0.0,
            x,
            y,
            0.0,
            row.scale,
            row.scale,
            0.0,
            4,
        );
        if img_h == -1 {
            // 纹理装载失败：贴花槽立即回收入空闲表并返 -1
            self.ubersplat_free.push(slot);
            return -1;
        }

        let color = pack_argb_bytes(r, g, b, a);
        let birth = if no_birth_time { 0.0 } else { row.birth_time };
        let paused = if force_paused { 0.0 } else { row.pause_time };
        let decay = row.decay;
        let eps = f32::from_bits(0x3480_0000); // 2^-22
        let paused_flag_48 = paused.abs() < eps;
        let phase_4c = u32::from(birth.abs() < eps);
        let bt = ticks_256(birth);
        let pt = ticks_256(paused);
        let dt = ticks_256(decay);

        self.ubersplats[slot] = UbersplatRecord {
            phase_start_tick: 0,
            total_ticks: bt.wrapping_add(pt).wrapping_add(dt),
            delta1_argb: [0; 4],
            delta2_argb: [0; 4],
            image_slot: img_h,
            start_color: color,
            current_color: color,
            end_color: color,
            birth_ticks: bt,
            paused_ticks: pt,
            decay_ticks: dt,
            paused_flag_48,
            phase_4c,
        };
        slot as i32
    }

    pub fn ubersplat(&self, handle: i32) -> Option<&UbersplatRecord> {
        if handle < 0 {
            return None;
        }
        self.ubersplats.get(handle as usize)
    }

    pub fn ubersplat_mut(&mut self, handle: i32) -> Option<&mut UbersplatRecord> {
        if handle < 0 {
            return None;
        }
        self.ubersplats.get_mut(handle as usize)
    }

    /// `DestroyUbersplat@0x6f1df7f0 → FUN_6f76f020 → FUN_6f736910`（E13 ③）：`h == -1` 直返
    /// （0x6f76f020 `cmp ecx,-1; je`）、`h >= count` 无操作（0x6f73691a `cmp ebx,[esi+8]; jae`
    /// 无符号比较）；`FUN_6f736350` 有图像则释放并置 `-1`；其后**无条件**压表尾
    /// （0x6f73696d `mov [edx],ebx`）——复刻双销别名怪癖。
    pub fn destroy_ubersplat(&mut self, handle: i32) {
        if handle < 0 || (handle as usize) >= self.ubersplats.len() {
            return;
        }
        let idx = handle as usize;
        let img = self.ubersplats[idx].image_slot;
        if img != -1 {
            self.destroy_image(img);
            self.ubersplats[idx].image_slot = -1;
        }
        self.ubersplat_free.push(idx);
    }

    /// `SetUbersplatRender@0x6f1f7100`：转调图像槽 `SetImageRender` 并额外置图像 `bit2 (0x4)`。
    pub fn set_ubersplat_render(&mut self, handle: i32, flag: bool) {
        let Some(img) = self.ubersplat(handle).map(|u| u.image_slot) else {
            return;
        };
        if img == -1 {
            return;
        }
        self.set_image_render(img, flag);
        if let Some(rec) = self.image_mut(img) {
            rec.flags |= IMG_FLAG_UBERSPLAT_LINK;
        }
    }

    /// `SetUbersplatRenderAlways@0x6f1f7120`。
    pub fn set_ubersplat_render_always(&mut self, handle: i32, flag: bool) {
        let Some(img) = self.ubersplat(handle).map(|u| u.image_slot) else {
            return;
        };
        if img != -1 {
            self.set_image_render_always(img, flag);
        }
    }

    /// `ShowUbersplat@0x6f1f7e50`。
    pub fn show_ubersplat(&mut self, handle: i32, flag: bool) {
        let Some(img) = self.ubersplat(handle).map(|u| u.image_slot) else {
            return;
        };
        if img != -1 {
            self.show_image(img, flag);
        }
    }

    /// `ResetUbersplat@0x6f1f3160 → FUN_6f738df0`：
    /// `phase==0 → 0`、`phase==1 → birth_ticks`、否则 `birth_ticks + paused_ticks`。
    pub fn reset_ubersplat(&mut self, handle: i32) {
        let Some(u) = self.ubersplat_mut(handle) else {
            return;
        };
        u.phase_start_tick = match u.phase_4c {
            0 => 0,
            1 => u.birth_ticks,
            _ => u.birth_ticks.wrapping_add(u.paused_ticks),
        };
    }

    /// `FinishUbersplat@0x6f1e0830 → FUN_6f76db60 → FUN_6f73eb00`。
    pub fn finish_ubersplat(&mut self, handle: i32) {
        if handle < 0 || (handle as usize) >= self.ubersplats.len() {
            return;
        }
        self.set_ubersplat_render_always(handle, true);
        let u = &mut self.ubersplats[handle as usize];
        u.paused_flag_48 = false;
        u.phase_4c = 2;
        if u.phase_start_tick < u.birth_ticks && u.birth_ticks != 0 {
            let t = (u.phase_start_tick as f32) / (u.birth_ticks as f32);
            let start = unpack_argb(u.start_color);
            let end = unpack_argb(u.end_color);
            let mut cur = [0i32; 4];
            for i in 0..4 {
                cur[i] = (start[i] + cvttss2si_i32((u.delta1_argb[i] as f32) * t)) & 0xFF;
            }
            u.current_color = pack_argb_bytes(cur[1], cur[2], cur[3], cur[0]);
            for i in 0..4 {
                u.delta2_argb[i] = end[i] - cur[i];
            }
        }
        u.phase_start_tick = u.birth_ticks.wrapping_add(u.paused_ticks);
    }

    // ===== E8 逐帧相位推进（E-0313 增补 C 节；emu T2 14/14） =====

    /// **单记录推进核 `FUN_6f73ec80(rec, dt 值传参) → eax`**：`true`＝推进中（返 1，含门拦）、
    /// `false`＝完结（返 0）。
    /// 门① `[rec+0x2c] != -1`（有内建图像，`FUN_6f72e0e0`）；
    /// 门② `dt ≤ 2^-8` 不推进（`comiss gate, dt; jae ⇒ 跳`，含恰等；NaN 无序照走推进）；
    /// `tick = trunc(dt × 256.0f)`。三相位顺序判断，**相位切换的那一帧不连推 decay**：
    /// 0 birth：`+4 += tick`，`≥ birth_ticks ⇒ 相位 1`；
    /// 1 paused：暂停中 `+4 = birth_ticks`（钳到 birth 末），否则 `+4 += tick`、
    ///   `≥ paused_ticks + birth_ticks ⇒ 相位 2`；
    /// 2 decay：`+4 += tick`，`≥ total_ticks ⇒ DestroyImage(内建图像槽)、image_slot = −1、
    ///   +4 = 0、返 0`。
    ///
    /// 推进体不写 `current_color`（`+0x34` 的渐变在渲染提交边界算，U-11 沿留）。
    pub fn advance_ubersplat(&mut self, handle: i32, dt: f32) -> bool {
        if handle < 0 || (handle as usize) >= self.ubersplats.len() {
            return true;
        }
        let idx = handle as usize;
        if self.ubersplats[idx].image_slot == -1 {
            return true; // 门①
        }
        if UBERSPLAT_DT_GATE >= dt {
            return true; // 门②（NaN 无序 → `>=` 为 false → 照走推进，与 jae 极性一致）
        }
        let tick = ticks_256(dt); // FUN_6f7712e0(dt × 256.0f)＝trunc
        match self.ubersplats[idx].phase_4c {
            0 => {
                let u = &mut self.ubersplats[idx];
                u.phase_start_tick = u.phase_start_tick.wrapping_add(tick);
                if u.phase_start_tick >= u.birth_ticks {
                    u.phase_4c = 1;
                }
            }
            1 => {
                if self.ubersplats[idx].paused_flag_48 {
                    // 暂停支：钳到 birth 末，不推进
                    self.ubersplats[idx].phase_start_tick = self.ubersplats[idx].birth_ticks;
                } else {
                    let u = &mut self.ubersplats[idx];
                    u.phase_start_tick = u.phase_start_tick.wrapping_add(tick);
                    if u.phase_start_tick >= u.birth_ticks.wrapping_add(u.paused_ticks) {
                        u.phase_4c = 2;
                        // 相位切换帧 jmp（0x6f73ecf5）：不连推 decay
                    }
                }
            }
            2 => {
                let done = {
                    let u = &mut self.ubersplats[idx];
                    u.phase_start_tick = u.phase_start_tick.wrapping_add(tick);
                    u.phase_start_tick >= u.total_ticks
                };
                if done {
                    let img = self.ubersplats[idx].image_slot;
                    self.destroy_image(img); // FUN_6f736750(rec->world, img)
                    let u = &mut self.ubersplats[idx];
                    u.image_slot = -1;
                    u.phase_start_tick = 0;
                    return false;
                }
            }
            _ => {}
        }
        true
    }

    /// **集合宿主 `FUN_6f7426d0(mgr=ecx, dt 值传参)`**（E-0313 增补（FXENV-EV3）D 节 E13 ④；
    /// 遍历方向权威＝E-0300 增补十五 §A.1／增补十六 C8）：`ebx=[coll+8]` 计数取一次，
    /// **逆序** `count-1..0` 遍历（`dec ebx` @0x6f7426ea → `ecx=[arr+ebx*4]` →
    /// `call FUN_6f73ec80`；`test ebx,ebx; jne` @0x6f74276e 回环，下标 0 处理完止），逐记录
    /// [`Self::advance_ubersplat`]；**返 0 的完结记录压当前下标 `ebx`**（0x6f742769
    /// `mov [array+count*4],ebx`＋计数 +1＝存槽号非指针）到 [`Self::ubersplat_free`] 尾——
    /// E5 D2 已载同一张 LIFO 空闲表的弹出序与 DestroyUbersplat 的入表序，完结入表接到
    /// 同体（后续创建复用该槽）。
    ///
    /// **遍历方向即压尾序**：同帧多条完结时下标大者先压，其后创建按 LIFO 尾弹先复用
    /// **下标小者**。EV2 E8 首落时的「`Vec` 下标序遍历即等价」只对单条完结成立，
    /// 2026-12-09 FHDECAL-W 按 E-0300 在库证据（C8「计数逆序」）翻面为逆序。
    pub fn advance_ubersplats(&mut self, dt: f32) {
        for idx in (0..self.ubersplats.len()).rev() {
            if !self.advance_ubersplat(idx as i32, dt) {
                self.ubersplat_free.push(idx);
            }
        }
    }
}
