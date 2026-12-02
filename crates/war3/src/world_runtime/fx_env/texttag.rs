//! E6 漂浮文字 TextTag 内嵌池（E-0313 Q4；`e0313-fx-env-emu.txt` D3 全量对拍）。
//!
//! 关键证据锚：
//! - 池硬上限 **100**（静态 cell `[0x6fb78224] = 100`，内嵌于 `CGameState+0x2c8`）；
//! - 预填 100 槽、空闲栈初序 `0..99`，LIFO 弹出故**创建句柄序为 `99 → 0`**；满池再建返 `0`；
//! - 记录 0x34 B 初值：`lifespan=100.0`, `fadepoint=90.0`, `color=0xffffffff`, `alpha_aux=0xff`,
//!   `has_frame=false`, `flags=0x9`（`ACTIVE | PERMANENT`）；
//! - `Suspended`（`bit1 = 0x2`）与 `Visibility`（`bit2 = 0x4 = !visible`）分属两位；
//! - **`DestroyTextTag` 双销安全**：`bit4 (0x10)` 拦截二次销毁，不重复入空闲表、不重复减活跃数。

use super::pack_argb_bytes;

/// 漂浮文字池硬上限（`[0x6fb78224] = 100`）。
pub const TEXTTAG_POOL_CAPACITY: usize = 100;

/// TextTag 记录位域（`+0x30`）。
pub const TT_FLAG_ACTIVE: u32 = 0x01;
pub const TT_FLAG_SUSPENDED: u32 = 0x02;
pub const TT_FLAG_HIDDEN: u32 = 0x04;
pub const TT_FLAG_PERMANENT: u32 = 0x08;
pub const TT_FLAG_DESTROYED: u32 = 0x10;

/// TextTag 槽记录（`0x34` B）。
#[derive(Debug, Clone, PartialEq)]
pub struct TextTagRecord {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub age: f32,
    pub lifespan: f32,
    pub fadepoint: f32,
    /// `+0x24` 颜色 `ARGB`（`SetTextTagColor` 写此槽）。
    pub color: u32,
    /// `+0x28` 辅助 alpha 字节（初 `0xff`，`SetTextTagColor` 不改此槽）。
    pub alpha_aux_28: u32,
    /// `+0x2c` UI 帧存在性（`CreateTextTag` 时 `false`，仅 `SetTextTagText` 重建）。
    pub frame_id: u32,
    /// `+0x30` 位域（初 `0x9 = ACTIVE | PERMANENT`）。
    pub flags: u32,
    /// 最近 `SetTextTagText` 写入文本与字高（headless 数据面）。
    pub text: String,
    pub text_height: f32,
}

impl TextTagRecord {
    fn destroyed_slot() -> Self {
        Self {
            pos: [0.0; 3],
            vel: [0.0; 3],
            age: 0.0,
            lifespan: 0.0,
            fadepoint: 0.0,
            color: 0,
            alpha_aux_28: 0,
            frame_id: 0,
            flags: TT_FLAG_DESTROYED,
            text: String::new(),
            text_height: 0.0,
        }
    }

    fn fresh_active() -> Self {
        Self {
            pos: [0.0; 3],
            vel: [0.0; 3],
            age: 0.0,
            lifespan: 100.0,
            fadepoint: 90.0,
            color: 0xFFFF_FFFF,
            alpha_aux_28: 0xFF,
            frame_id: 0,
            flags: TT_FLAG_ACTIVE | TT_FLAG_PERMANENT, // 0x9
            text: String::new(),
            text_height: 0.0,
        }
    }
}

/// 漂浮文字池（`CTextTagManager`，`CGameState+0x2c8` 内嵌，硬上限 100）。
#[derive(Debug, Clone)]
pub struct TextTagPool {
    pub slots: Vec<TextTagRecord>,
    pub free_stack: Vec<usize>,
    pub active_count: usize,
    pub next_frame_id: u32,
    pub frame_delete_count: u32,
}

impl Default for TextTagPool {
    fn default() -> Self {
        Self::new()
    }
}

impl TextTagPool {
    /// `FUN_6f876550 → FUN_6f878170`：预填 100 槽（`flags=0x10`），空闲栈初序 `0..100`（LIFO 弹 `99→0`）。
    pub fn new() -> Self {
        Self {
            slots: vec![TextTagRecord::destroyed_slot(); TEXTTAG_POOL_CAPACITY],
            free_stack: (0..TEXTTAG_POOL_CAPACITY).collect(),
            active_count: 0,
            next_frame_id: 0,
            frame_delete_count: 0,
        }
    }

    /// `CreateTextTag@0x6f1dea90 → FUN_6f876c70`：满池返 `0`（JASS null）；成功返槽号 `99→0`。
    pub fn create_text_tag(&mut self) -> i32 {
        let Some(slot) = self.free_stack.pop() else {
            return 0;
        };
        self.slots[slot] = TextTagRecord::fresh_active();
        self.active_count += 1;
        slot as i32
    }

    fn live_slot_mut(&mut self, handle: i32) -> Option<&mut TextTagRecord> {
        if handle < 0 || (handle as usize) >= self.slots.len() {
            return None;
        }
        let rec = &mut self.slots[handle as usize];
        if (rec.flags & TT_FLAG_DESTROYED) != 0 {
            return None;
        }
        Some(rec)
    }

    pub fn get(&self, handle: i32) -> Option<&TextTagRecord> {
        if handle < 0 || (handle as usize) >= self.slots.len() {
            return None;
        }
        Some(&self.slots[handle as usize])
    }

    /// `DestroyTextTag@0x6f1df760 → FUN_6f877060`：
    /// bit4 (`0x10`) 拦截双销；首次销毁删帧、置 bit4、压回空闲栈、活跃数 `-1`。
    pub fn destroy_text_tag(&mut self, handle: i32) -> bool {
        if handle < 0 || (handle as usize) >= self.slots.len() {
            return false;
        }
        let idx = handle as usize;
        if (self.slots[idx].flags & TT_FLAG_DESTROYED) != 0 {
            return false;
        }
        if self.slots[idx].frame_id != 0 {
            self.slots[idx].frame_id = 0;
            self.frame_delete_count += 1;
        }
        self.slots[idx].flags |= TT_FLAG_DESTROYED;
        self.free_stack.push(idx);
        self.active_count = self.active_count.saturating_sub(1);
        true
    }

    /// `SetTextTagText@0x6f1f6f70 → FUN_6f878010`（删旧帧、重建新帧、flags 不动）。
    pub fn set_text(&mut self, handle: i32, text: &str, height: f32) {
        if handle < 0 || (handle as usize) >= self.slots.len() {
            return;
        }
        let idx = handle as usize;
        if (self.slots[idx].flags & TT_FLAG_DESTROYED) != 0 {
            return;
        }
        if self.slots[idx].frame_id != 0 {
            self.frame_delete_count += 1;
        }
        self.next_frame_id += 1;
        let fid = self.next_frame_id;
        let rec = &mut self.slots[idx];
        rec.frame_id = fid;
        rec.text = text.to_string();
        rec.text_height = height;
    }

    /// `SetTextTagPos@0x6f1f6e30`（`z = ground_z + height_offset`）。
    pub fn set_pos(&mut self, handle: i32, x: f32, y: f32, height_offset: f32, ground_z: f32) {
        if let Some(rec) = self.live_slot_mut(handle) {
            rec.pos = [x, y, ground_z + height_offset];
        }
    }

    /// `SetTextTagPosUnit@0x6f1f6ed0`（`z = unit_z + fly_height + height_offset`）。
    pub fn set_pos_unit(
        &mut self,
        handle: i32,
        unit_pos: [f32; 3],
        fly_height: f32,
        height_offset: f32,
    ) {
        if let Some(rec) = self.live_slot_mut(handle) {
            rec.pos = [
                unit_pos[0],
                unit_pos[1],
                unit_pos[2] + fly_height + height_offset,
            ];
        }
    }

    /// `SetTextTagColor@0x6f1f6d30`（`+0x24 = A<<24|R<<16|G<<8|B`，**不改 `+0x28`**）。
    pub fn set_color(&mut self, handle: i32, r: i32, g: i32, b: i32, a: i32) {
        if let Some(rec) = self.live_slot_mut(handle) {
            rec.color = pack_argb_bytes(r, g, b, a);
        }
    }

    /// `SetTextTagVelocity@0x6f1f6fc0`（`(xvel, yvel, 0.0)`）。
    pub fn set_velocity(&mut self, handle: i32, xvel: f32, yvel: f32) {
        if let Some(rec) = self.live_slot_mut(handle) {
            rec.vel = [xvel, yvel, 0.0];
        }
    }

    /// `SetTextTagVisibility@0x6f1f7020`（位 2 `0x4` = `!visible`，独立于 Suspended）。
    pub fn set_visibility(&mut self, handle: i32, visible: bool) {
        if let Some(rec) = self.live_slot_mut(handle) {
            if visible {
                rec.flags &= !TT_FLAG_HIDDEN;
            } else {
                rec.flags |= TT_FLAG_HIDDEN;
            }
        }
    }

    /// `SetTextTagSuspended@0x6f1f6f40`（位 1 `0x2` = `suspended`，独立于 Visibility）。
    pub fn set_suspended(&mut self, handle: i32, suspended: bool) {
        if let Some(rec) = self.live_slot_mut(handle) {
            if suspended {
                rec.flags |= TT_FLAG_SUSPENDED;
            } else {
                rec.flags &= !TT_FLAG_SUSPENDED;
            }
        }
    }

    /// `SetTextTagPermanent@0x6f1f6e00`（位 3 `0x8`）。
    pub fn set_permanent(&mut self, handle: i32, permanent: bool) {
        if let Some(rec) = self.live_slot_mut(handle) {
            if permanent {
                rec.flags |= TT_FLAG_PERMANENT;
            } else {
                rec.flags &= !TT_FLAG_PERMANENT;
            }
        }
    }

    /// `SetTextTagAge@0x6f1f6cf0`（`+0x18`）。
    pub fn set_age(&mut self, handle: i32, age: f32) {
        if let Some(rec) = self.live_slot_mut(handle) {
            rec.age = age;
        }
    }

    /// `SetTextTagLifespan@0x6f1f6dc0`（`+0x1c`）。
    pub fn set_lifespan(&mut self, handle: i32, lifespan: f32) {
        if let Some(rec) = self.live_slot_mut(handle) {
            rec.lifespan = lifespan;
        }
    }

    /// `SetTextTagFadepoint@0x6f1f6d80`（`+0x20`）。
    pub fn set_fadepoint(&mut self, handle: i32, fadepoint: f32) {
        if let Some(rec) = self.live_slot_mut(handle) {
            rec.fadepoint = fadepoint;
        }
    }
}
