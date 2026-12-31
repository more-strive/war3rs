// ===== C25: 格对象与单格通行（FUN_6f0f5100） =====

use super::*;
use crate::mapload::{wpm_byte_pathing_flags, WpmGrid};

/// 覆盖链 8 字节节点（`[grid+0x78] + idx*8`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverlayEntry {
    /// 高字节＝标签（`0x01` 对象 / `0x02` 搜索缓存），低 24 位＝下一项下标（`0xffffff`＝尾）。
    pub word0: u32,
    /// `+0x04` 载荷：`tag==0x01` 为对象表下标；`tag==0x02` 为 `(node_idx << 16) | gen`。
    pub payload: u32,
}

impl OverlayEntry {
    pub const fn tag(self) -> u32 {
        self.word0 & CELL_TAG_MASK
    }

    pub const fn next_idx(self) -> u32 {
        self.word0 & CELL_OVERLAY_EMPTY
    }
}

/// 覆盖链上挂接的对象记录（`FUN_6f0f5100` 读取 `+0x34/+0x37/+0x38/+0x40`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverlayObject {
    /// `[obj+0x34]` 自身占格阻挡掩码（低 24 位与 `[pf+0xa4]` 按位与）。
    pub mask_34: u32,
    /// `[obj+0x37]` 字节旗（bit0 为 1 才参与碰撞测试）。
    pub byte_37: u8,
    /// `[obj+0x38]` 去重访问戳（`u32::MAX`＝无效/忽略）。
    pub stamp_38: u32,
    /// `[obj+0x40]` 忽略/特殊状态旗（`& 0x8fffffff != 0` 跳过；`d4==0 && & 0x60000000 != 0` 跳过）。
    pub flags_40: u32,
}

/// 单格通行测试上下文（镜像路径器 `pf` 的 `+0xa4/+0xa8/+0xcc/+0xd0/+0xd4`）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PassableContext {
    /// `[pf+0xa4]` 查询阻挡掩码（高字节比格值高字节，低 24 位比对象 `[obj+0x34]`）。
    pub mask_a4: u32,
    /// `[pf+0xa8]` 目标对象下标（命中时置 `hit_target_cc`）。
    pub target_obj_a8: Option<usize>,
    /// `[pf+0xd4]` 放置模式旗（`0`＝寻路模式，`1`＝放置检查模式）。
    pub flag_d4: u32,
    /// `[pf+0xcc]` 命中目标对象标记。
    pub hit_target_cc: bool,
    /// `[pf+0xd0]` 最近一次阻挡标记。
    pub blocked_flag_d0: bool,
}

impl PassableContext {
    pub const fn new(mask_a4: u32) -> Self {
        Self {
            mask_a4,
            target_obj_a8: None,
            flag_d4: 0,
            hit_target_cc: false,
            blocked_flag_d0: false,
        }
    }
}

/// 路径器格对象（`[pf+0x1c]`：默认 768×384，4 字节/格，行主序 `y * width + x`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathGrid {
    width: u32,
    height: u32,
    cells: Vec<u32>,
    overlays: Vec<OverlayEntry>,
    objects: Vec<OverlayObject>,
    visit_stamp_b4: u32,
}

impl PathGrid {
    /// 创建指定尺寸的全空可走网格（每格 `0x00ff_ffff`）。
    pub fn new(width: u32, height: u32) -> Self {
        let len = (width as usize).saturating_mul(height as usize);
        Self {
            width,
            height,
            cells: vec![CELL_EMPTY_WALKABLE; len],
            overlays: Vec::new(),
            objects: Vec::new(),
            visit_stamp_b4: 0,
        }
    }

    /// 地图静态阻挡位与空覆盖链（E-0298 事实⑥、E-0250 C25）。
    pub(crate) fn from_wpm(wpm: &WpmGrid) -> Option<Self> {
        let count = wpm.width.checked_mul(wpm.height)? as usize;
        if count == 0 || count != wpm.cells.len() {
            return None;
        }
        let mut grid = Self::new(wpm.width, wpm.height);
        for (cell, &byte) in grid.cells.iter_mut().zip(&wpm.cells) {
            *cell |= wpm_byte_pathing_flags(byte);
        }
        Some(grid)
    }

    /// 创建引擎默认尺寸 768×384 网格（`e0250i-pathev-emu.txt` 实测 `+0x3c=768, +0x40=384`）。
    pub fn new_default() -> Self {
        Self::new(DEFAULT_GRID_WIDTH, DEFAULT_GRID_HEIGHT)
    }

    pub const fn width(&self) -> u32 {
        self.width
    }

    pub const fn height(&self) -> u32 {
        self.height
    }

    pub fn cell_count(&self) -> usize {
        self.cells.len()
    }

    fn cell_index(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 {
            return None;
        }
        let ux = x as u32;
        let uy = y as u32;
        if ux >= self.width || uy >= self.height {
            return None;
        }
        Some((uy as usize) * (self.width as usize) + (ux as usize))
    }

    pub fn get_cell(&self, x: u32, y: u32) -> Option<u32> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(self.cells[(y as usize) * (self.width as usize) + (x as usize)])
    }

    pub fn set_cell(&mut self, x: u32, y: u32, value: u32) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        let idx = (y as usize) * (self.width as usize) + (x as usize);
        self.cells[idx] = value;
        true
    }

    /// 按 `probe_e0250i_pathev_emu.py` 口径写高字节不可走墙格（`0x01ff_ffff`）。
    pub fn set_high_tag_blocked(&mut self, x: u32, y: u32) -> bool {
        self.set_cell(x, y, CELL_TAG_OBJECT | CELL_OVERLAY_EMPTY)
    }

    /// 登记一个覆盖对象，返回对象表下标（供 `push_overlay_entry(..., CELL_TAG_OBJECT, id)` 使用）。
    pub fn register_overlay_object(&mut self, obj: OverlayObject) -> usize {
        let idx = self.objects.len();
        self.objects.push(obj);
        idx
    }

    /// 在指定格低 24 位覆盖链表头插入一项（保持格高字节不变）。
    pub fn push_overlay_entry(&mut self, x: u32, y: u32, tag: u32, payload: u32) -> Option<u32> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let entry_idx = u32::try_from(self.overlays.len()).ok()?;
        if entry_idx >= CELL_OVERLAY_EMPTY {
            return None;
        }
        let ci = (y as usize) * (self.width as usize) + (x as usize);
        let old_cell = self.cells[ci];
        let old_head = old_cell & CELL_OVERLAY_EMPTY;
        self.overlays.push(OverlayEntry {
            word0: (tag & CELL_TAG_MASK) | old_head,
            payload,
        });
        self.cells[ci] = (old_cell & CELL_TAG_MASK) | entry_idx;
        Some(entry_idx)
    }

    /// 单格通行测试 `FUN_6f0f5100`（`e0250h-walk-asm.txt` 行 9728..9818 逐指令转录）。
    pub fn cell_passable(&mut self, x: i32, y: i32, ctx: &mut PassableContext) -> bool {
        let Some(ci) = self.cell_index(x, y) else {
            ctx.blocked_flag_d0 = true;
            return false;
        };
        let cell = self.cells[ci];
        if ((cell & ctx.mask_a4) & CELL_TAG_MASK) != 0 {
            ctx.blocked_flag_d0 = true;
            return false;
        }
        let mut cur = cell & CELL_OVERLAY_EMPTY;
        if cur == CELL_OVERLAY_EMPTY {
            return true;
        }
        self.visit_stamp_b4 = self.visit_stamp_b4.wrapping_add(1);
        let stamp = self.visit_stamp_b4;
        let mut guard = 0usize;
        while cur != CELL_OVERLAY_EMPTY && guard <= self.overlays.len() {
            guard += 1;
            let Some(&entry) = self.overlays.get(cur as usize) else {
                break;
            };
            let tag = entry.tag();
            let next = entry.next_idx();
            if tag != CELL_TAG_SEARCH_CACHE {
                let obj_idx = entry.payload as usize;
                if let Some(obj) = self.objects.get_mut(obj_idx) {
                    if obj.stamp_38 != u32::MAX && (obj.byte_37 & 1) != 0 && obj.stamp_38 != stamp {
                        obj.stamp_38 = stamp;
                        if tag == CELL_TAG_OBJECT {
                            if ctx.target_obj_a8 == Some(obj_idx) {
                                ctx.hit_target_cc = true;
                            }
                            let skip_flags = (obj.flags_40 & 0x8fff_ffff) != 0
                                || (ctx.flag_d4 == 0 && (obj.flags_40 & 0x6000_0000) != 0);
                            if !skip_flags && ((obj.mask_34 & ctx.mask_a4) & 0x00ff_ffff) != 0 {
                                ctx.blocked_flag_d0 = true;
                                return false;
                            }
                        }
                    }
                }
            }
            cur = next;
        }
        true
    }

    /// 显式覆盖链检查接口（C25）：高字节命中即阻、低 24 位 `== 0xffffff` 放行，
    /// 否则把非空覆盖链表头下标交给调用方 `overlay_blocks` 裁决（返回 `true`＝阻挡）。
    pub fn cell_passable_with_overlay_hook<F>(
        &self,
        x: i32,
        y: i32,
        mask_a4: u32,
        mut overlay_blocks: F,
    ) -> bool
    where
        F: FnMut(u32) -> bool,
    {
        let Some(ci) = self.cell_index(x, y) else {
            return false;
        };
        let cell = self.cells[ci];
        if ((cell & mask_a4) & CELL_TAG_MASK) != 0 {
            return false;
        }
        let head = cell & CELL_OVERLAY_EMPTY;
        if head == CELL_OVERLAY_EMPTY {
            return true;
        }
        !overlay_blocks(head)
    }

    /// 环 8 邻位采样 `FUN_6f0f5460(x, y, radius=1, span=3)`：返回 8 位阻挡位图
    /// （位置 1＝阻挡）：
    /// - bit0: `(x-1, y-1)`，bit1: `(x, y-1)`，bit2: `(x+1, y-1)`
    /// - bit3: `(x+1, y)`，  bit4: `(x+1, y+1)`
    /// - bit5: `(x, y+1)`，  bit6: `(x-1, y+1)`，bit7: `(x-1, y)`
    pub fn ring8_blocked_mask(
        &mut self,
        x: i32,
        y: i32,
        ctx: &mut PassableContext,
        passable_calls: &mut u32,
    ) -> u8 {
        self.ring_blocked_mask(x, y, 1, 3, ctx, passable_calls) as u8
    }

    /// `FUN_6f0f5460` 顺上、右、下、左四边采样，四角各检查一次。
    pub(super) fn ring_blocked_mask(
        &mut self,
        x: i32,
        y: i32,
        offset: i32,
        span: i32,
        ctx: &mut PassableContext,
        passable_calls: &mut u32,
    ) -> u32 {
        let first = -offset;
        let last = first + span - 1;
        let top = (first..=last).map(|dx| (dx, first));
        let right = (first + 1..=last).map(|dy| (last, dy));
        let bottom = (first..last).rev().map(|dx| (dx, last));
        let left = (first + 1..last).rev().map(|dy| (first, dy));
        let mut mask = 0u32;
        for (bit, (ox, oy)) in top.chain(right).chain(bottom).chain(left).enumerate() {
            *passable_calls = passable_calls.wrapping_add(1);
            if !self.cell_passable(x.wrapping_add(ox), y.wrapping_add(oy), ctx) {
                mask |= 1u32 << bit;
            }
        }
        mask
    }
}
