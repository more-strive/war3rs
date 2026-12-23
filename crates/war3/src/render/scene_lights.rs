//! 区域灯计算站（`CGxuLight` 8 槽选灯容器与块级提交）——E-0235 增补 bb..bk（w40 R2）＋
//! W16 事实㊶–㊷（w44⑯ W17-W 消费刀；零新 REA job）。
//!
//! 证据源（`docs/evidence/e0235.md` 增补·bb..bi + bk + W16 事实㊶–㊷；
//! 摘要 `evidence/summaries/e0235-partlight-r1.txt` 与 `evidence/summaries/e0300-w16-shore-ribb-static.txt`）：
//!
//! - **全局容器（事实㊶）**：`DAT_6fbba15c` = `NTempest::CPriorityQ<CGxuLight*, CGxuLight>`。
//!   - 基构造 `FUN_6f0cb500`：头 `{+0: cap, +4: grow}`，对象 `{+0: vfptr=0x6f95d4a4, +0xc: data, +0x14: grow, +0x18: cap, +0x1c: used=0}`；
//!   - 派生构造 `FUN_6f0cb5a0`：设 `vfptr=0x6f95d4ac` 并调 `FUN_6f0cc190(this, NULL, 1)` 种入 1 个零槽；
//!   - 追加 `FUN_6f0cc190(this, valuePtr, n)`：`n==0` 直接返回 1；`used+n>cap` 按 `max(grow, used+n-cap)` 扩容；
//!     `valuePtr≠0` 时把 `*valuePtr` **重复填 n 份**（非拷贝数组）；
//!   - 虚表簇（每表前 4 字节为 COL 指针）：`0x6f95d4a4`（slot0 `6f0cbc00`）、`0x6f95d4ac`（slot0 `6f0cbc60`）、
//!     `0x6f95d4b4`（4 槽 `6f0ccb00, 6f0ccb40, 6f0cbd20, 6f0cc080`）。
//! - **选灯体 `FUN_6f0cc650(req_count, x, y, z)`（事实㊷）**：
//!   - 格键 `ix = trunc((x + bias) * inv_scale)`、`iy` 同式、`key = (iy<<16)|(ix&0xffff)`、桶 `key % 8191`（`0x6fbba18c` 经 `6f0cd010` 查/建）；
//!   - 逐灯衰减 `div = 1.0 + d·B + d²·A`（`A`/`B` 经 `6f0e3430` 读全局衰减系数），`score = intensity/div + base`；
//!     方向光（`+4==0`，`!atten_gate`）`score = intensity + base` 且类型 0 优先；点光位置恰为 `(0,0,1)` 跳过不参选
//!     （E-0304 事实③、㉓ v5 勘正：仅点光原位跳过，方向光不受此特判影响）；
//!   - 上限 `cap = min(ecx, [0x6fb6653c])`（设置器 `FUN_6f0cc9a0(v)=min(v,8)`，静态初值 8）；堆 1 基、下标 0 占位，
//!     稳态上传 `n = min(cap, 入堆灯数 k)`（E-0304 事实㉓ v5 勘正，替代旧 `min(req, max_lights-1)` 误读），经 `6f0e3410`
//!     上传并经 `6f0e33f0` **强制补零至 8 槽**；
//!   - 脏标记 `0x6fb66538`＋最近格键 `0x6fbba1b4` 命中则短路。
//! - **块级提交 `FUN_6f73a830`（勘正复核）**：`0x6f73a874 call 6f0cc650` 以 `ecx=8` 提交块中心 `(x, y, z)`，
//!   属地形/水体块级灯中心提交，与 `RIBB` 丝带域（`render::ribbon`）完全解耦。
//! - **与模型 LITE 对接勘误（E-0304）**：模型灯经 `FUN_6f13d9c0→CreateLight(6f0cc450)` 入同一全局灯表与选灯堆。

use std::collections::HashMap;

use crate::render::terrain_block_bounds::BlockSphere;

/// 设备灯槽环计数（cc650 施加环上界 `CMP ESI, 0x8`）。
pub const LIGHT_SLOT_COUNT_E0235: usize = 8;

/// tile 量化倒数（cc650：`(world+origin)·0.0009765625`；1024 倒数）。
pub const TILE_SCALE_E0235: f32 = 1.0 / 1024.0;

// ── W16 事实㊶–㊷ 地址与常量锚 ──

/// `FUN_6f0cb500`（`CGxuLight` 容器基构造）。
pub const FN_CGXU_LIGHT_ARRAY_CTOR_BASE: u32 = 0x6f0c_b500;
/// `FUN_6f0cb5a0`（`CGxuLight` 容器派生构造：设 `0x6f95d4ac`＋种 1 零槽）。
pub const FN_CGXU_LIGHT_ARRAY_CTOR_DERIVED: u32 = 0x6f0c_b5a0;
/// `FUN_6f0cc190`（追加 n 份同值槽）。
pub const FN_CGXU_LIGHT_ARRAY_APPEND: u32 = 0x6f0c_c190;
/// `FUN_6f0cc650`（8 槽选灯与上传主入口）。
pub const FN_CGXU_LIGHT_SELECT: u32 = 0x6f0c_c650;
/// `FUN_6f0cd010`（格键哈希表查/建，`0x6fbba18c`）。
pub const FN_CGXU_LIGHT_CELL_LOOKUP: u32 = 0x6f0c_d010;
/// `FUN_6f0cc0e0`（候选灯入堆 `CPriorityQ::push`，全 `.text` 唯一调用方 `0x6f0cc87e`）。
pub const FN_CGXU_LIGHT_HEAP_PUSH: u32 = 0x6f0c_c0e0;
/// `FUN_6f0cbfa0`（候选灯出堆 `CPriorityQ::pop`）。
pub const FN_CGXU_LIGHT_HEAP_POP: u32 = 0x6f0c_bfa0;
/// `FUN_6f0cc9c0`（`CPriorityQ` 堆比较辅助体）。
pub const FN_CGXU_LIGHT_HEAP_CMP_AUX: u32 = 0x6f0c_c9c0;
/// `0x6f0cc87e`：`FUN_6f0cc0e0` 在全 `.text` 中的唯一调用站点（位于 `FUN_6f0cc650` 内）。
pub const VA_CGXU_LIGHT_HEAP_PUSH_SOLE_CALLER: u32 = 0x6f0c_c87e;
/// `FUN_6f0e3410`（整灯槽上传 thunk→设备槽 33）。
pub const FN_CGXU_LIGHT_UPLOAD_SLOT: u32 = 0x6f0e_3410;
/// `FUN_6f0e33f0`（单域禁用/清零槽 thunk→设备槽 34）。
pub const FN_CGXU_LIGHT_CLEAR_SLOT: u32 = 0x6f0e_33f0;
/// `FUN_6f73a830`（地形/水体块级灯中心提交：`ecx=8`→`FUN_6f0cc650`；非 RIBB）。
pub const FN_TERRAIN_BLOCK_LIGHT_SUBMIT: u32 = 0x6f73_a830;

/// 基容器虚表地址（1 槽 `0x6f0cbc00`）。
pub const VFT_CGXU_LIGHT_ARRAY_BASE: u32 = 0x6f95_d4a4;
/// 基容器虚表槽 0 函数地址。
pub const VFT_CGXU_LIGHT_ARRAY_BASE_SLOT0: u32 = 0x6f0c_bc00;
/// 派生容器虚表地址（1 槽 `0x6f0cbc60`）。
pub const VFT_CGXU_LIGHT_ARRAY_DERIVED: u32 = 0x6f95_d4ac;
/// 派生容器虚表槽 0 函数地址。
pub const VFT_CGXU_LIGHT_ARRAY_DERIVED_SLOT0: u32 = 0x6f0c_bc60;
/// 节点族 4 槽虚表地址（`0x6f95d4b4`）。
pub const VFT_CGXU_LIGHT_NODE_SLOTS: [u32; 4] =
    [0x6f0c_cb00, 0x6f0c_cb40, 0x6f0c_bd20, 0x6f0c_c080];
/// 格键哈希表全局地址。
pub const LIGHT_CELL_TABLE_GLOBAL_VA: u32 = 0x6fbb_a18c;
/// 格键取模素数（`8191 = 0x1FFF`，magic `0x80041`＋`imul -0x1FFF`）。
pub const LIGHT_CELL_HASH_MOD: u32 = 8191;
/// 节点分配头部附加大小（`6f0ccb40`：`size + 0x2c`）。
pub const LIGHT_NODE_HEADER_SIZE: usize = 0x2c;
/// `FUN_6f73a830` 块级提交固定请求灯数（`ecx = 8`）。
pub const BLOCK_LIGHT_REQ_COUNT: usize = 8;

/// CGxuLight 灯对象（cc650/bg 批伪码 + bk 批 asm 域表 + W18-EV 事实㊻终裁）。
///
/// dword 域序=设备槽33 九 dword 源（`[0..8]` 整体直传）；`[5]/[6]`
/// 消费未证（保留位型）；`[10]`（`+0x28`）恒为 **`f32` 选灯权重**（`movss dword ptr [esi+0x28], xmm0`，
/// 勘正旧 `computed: i32` 误标；方向光初值 `+inf`）。
#[derive(Debug, Clone, PartialEq)]
pub struct CgxuLight {
    /// `[0]!=0` 启用门。
    pub enabled: bool,
    /// `[1]`（`+0x04`）：类型/衰减门（`false` = `0` 方向光/恒强度；`true` = `1` 点光/衰减）。
    pub atten_gate: bool,
    /// `[2]/[3]/[4]`（asm `[ESI+0x8/+0xc/+0x10]`）世界位置。
    pub pos: [f32; 3],
    /// `[5]` 未证域（九 dword 组成，位型保留）。
    pub unk_5: u32,
    /// `[6]` 未证域。
    pub unk_6: u32,
    /// `[7]`（asm `[ESI+0x1c]`）基值。
    pub base: f32,
    /// `[8]`（asm `[ESI+0x20]`）强度。
    pub intensity: f32,
    /// `[10]`（asm `[ESI+0x28]`）帧选灯 `f32` 权重（`movss` 写回；`CPriorityQ` `comiss; setae` 消费）。
    pub weight: f32,
}

impl CgxuLight {
    /// `+0x04` 类型码：`0` = 方向光（堆主键最高优先），`1` = 点光。
    pub const fn light_type(&self) -> u32 {
        if self.atten_gate {
            1
        } else {
            0
        }
    }
}

/// `NTempest::CPriorityQ<CGxuLight*>` 堆元素（`[+0x04]` 类型码 + `[+0x28]` `f32` 权重）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightHeapItem<T> {
    pub payload: T,
    /// `[+0x04]`：`0` 方向光恒优先于非 0 点光。
    pub light_type: u32,
    /// `[+0x28]`：`f32` 选灯权重（含 `+inf` 与负值）。
    pub weight: f32,
}

/// `FUN_6f0cc0e0` / `FUN_6f0cbfa0` 比较器：`type==0` 优先，同类型按 `comiss; setae`（`a.weight >= b.weight`）。
pub fn light_pq_ge<T>(a: &LightHeapItem<T>, b: &LightHeapItem<T>) -> bool {
    if a.light_type != b.light_type {
        a.light_type == 0
    } else {
        a.weight >= b.weight
    }
}

/// `NTempest::CPriorityQ<CGxuLight*>` 1-based 二叉大根堆（`FUN_6f0cc0e0` push / `FUN_6f0cbfa0` pop）。
///
/// 严格按 W18-EV 事实㊻与 `Q1_emu_light_pq_f32_order` 真字节转录：
/// 槽 0 为哨兵，插入上浮与弹出下沉均采用 `>=`（`comiss; setae`）比较。
#[derive(Debug, Clone)]
pub struct LightPriorityQueue<T> {
    /// 1-based 堆数组（索引 0 恒为 `None` 哨兵）。
    heap: Vec<Option<LightHeapItem<T>>>,
}

impl<T> Default for LightPriorityQueue<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> LightPriorityQueue<T> {
    /// 创建空 1-based 堆（含槽 0 哨兵）。
    pub fn new() -> Self {
        Self { heap: vec![None] }
    }

    /// 当前堆内有效元素数。
    pub fn len(&self) -> usize {
        self.heap.len().saturating_sub(1)
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// `FUN_6f0cc0e0` 入堆：以 `light_pq_ge`（`type==0` 优先 + `f32 >=`）上浮。
    pub fn push(&mut self, item: LightHeapItem<T>) {
        self.heap.push(None);
        let mut i = self.heap.len() - 1;
        while i > 1 {
            let p = i >> 1;
            let parent_ref = self.heap[p].as_ref().expect("1-based heap parent present");
            if light_pq_ge(&item, parent_ref) {
                self.heap[i] = self.heap[p].take();
                i = p;
            } else {
                break;
            }
        }
        self.heap[i] = Some(item);
    }

    /// `FUN_6f0cbfa0` 出堆：弹出堆顶，末元素下沉，选右子条件为 `light_pq_ge(right, left)`。
    pub fn pop(&mut self) -> Option<LightHeapItem<T>> {
        if self.heap.len() <= 1 {
            return None;
        }
        let top = self.heap[1].take();
        let last = self.heap.pop().flatten();
        if self.heap.len() <= 1 {
            return top;
        }
        let last = last.expect("last heap element present");
        let n = self.heap.len() - 1;
        let mut i = 1usize;
        while i <= (n >> 1) {
            let mut c = i << 1;
            if c < n {
                let left_ref = self.heap[c].as_ref().expect("left child present");
                let right_ref = self.heap[c + 1].as_ref().expect("right child present");
                if light_pq_ge(right_ref, left_ref) {
                    c += 1;
                }
            }
            let child_ref = self.heap[c].as_ref().expect("selected child present");
            if light_pq_ge(&last, child_ref) {
                break;
            }
            self.heap[i] = self.heap[c].take();
            i = c;
        }
        self.heap[i] = Some(last);
        top
    }
}

/// 点光原位特判（cc650 / E-0304 ㉓：**点光**（`+4≠0`）位置恰为 `(0,0,1.0)` 时跳过不参选）。
/// 方向光（`!atten_gate`，`+4==0`）即使 `pos==(0,0,1)` 也参与选灯（权重 `intensity + base`）。
pub fn is_skipped_point_light(light: &CgxuLight) -> bool {
    light.atten_gate && light.pos == [0.0, 0.0, 1.0]
}

/// 衰减系数对（thunk FUN_6f0e3430 双出参；设备通道全局值=显式输入）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AttenCoeffs {
    /// d² 系数（asm `[ESP+0x34]`）。
    pub a: f32,
    /// d 系数（asm `[ESP+0x38]`）。
    pub b: f32,
}

/// tile 键（cc650：`floor((world+origin)·1/1024)` → `(iy<<0x10)|(ix&0xffff)`）。
pub fn tile_key(world: [f32; 2], origin: f32) -> u32 {
    let ix = ((world[0] + origin) * TILE_SCALE_E0235).floor() as i32;
    let iy = ((world[1] + origin) * TILE_SCALE_E0235).floor() as i32;
    ((iy as u32) << 0x10) | ((ix as u32) & 0xffff)
}

/// 逐灯强度计算+写回（帧戳门内环转录；W18-EV 事实㊻勘正：`+0x28` 写 `f32` 权重 `movss`）。
///
/// - `!enabled` 或「点光原位 `(0,0,1)`」→ 不写（`weight` 原样保留）。
/// - 方向光（`!atten_gate`，`+4==0`）→ `weight = intensity + base`（E-0304 ③）。
/// - 点光（`atten_gate`）→ `d=|obs−pos|`、`I = intensity/(1 + d·b + d²·a)`、`weight = I + base`。
pub fn evaluate_tile_intensity(light: &mut CgxuLight, obs: [f32; 3], coeffs: AttenCoeffs) {
    if !light.enabled || is_skipped_point_light(light) {
        return;
    }
    let i = if !light.atten_gate {
        light.intensity
    } else {
        let dx = obs[0] - light.pos[0];
        let dy = obs[1] - light.pos[1];
        let dz = obs[2] - light.pos[2];
        let d2 = dx * dx + dy * dy + dz * dz;
        let d = d2.sqrt();
        light.intensity / (d2 * coeffs.a + d * coeffs.b + 1.0)
    };
    light.weight = i + light.base;
}

/// 施加槽动作（键变化门两 thunk 的结构化投影）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotApply {
    /// `FUN_6f0e3410(idx, light_ptr)`——整灯施加（→设备槽33，九 dword
    /// =`[0..8]` 本体直传）。
    SetLight { slot: usize, light: usize },
    /// `FUN_6f0e33f0(idx, 0)`——单域 setter 收空=禁用槽（→槽34 域）。
    Disable { slot: usize },
}

/// 施加序（cc650 键变化门）：前 `selected` 灯逐槽整灯施加；补满至
/// 8 槽禁用。`selected` 来自 tile 邻域选择器 FUN_6f0cbfa0 产物
/// （`puVar3[7]`，钳 `DAT_6fbba178−1`）=调用方显式输入。
pub fn slot_apply_order(selected: usize) -> Vec<SlotApply> {
    let n = selected.min(LIGHT_SLOT_COUNT_E0235);
    let mut out = Vec::with_capacity(LIGHT_SLOT_COUNT_E0235);
    for i in 0..n {
        out.push(SlotApply::SetLight { slot: i, light: i });
    }
    for i in n..LIGHT_SLOT_COUNT_E0235 {
        out.push(SlotApply::Disable { slot: i });
    }
    out
}

// ── W16 事实㊶：`CGxuLight` 容器（FUN_6f0cb500 / 6f0cb5a0 / 6f0cc190） ──

/// `FUN_6f0cb500` 容器构造头（`{+0: cap, +4: grow}`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CgxuLightArrayHdr {
    /// `+0x00`：初始容量（槽数）。
    pub cap: usize,
    /// `+0x04`：增长粒度（扩容下限）。
    pub grow: usize,
}

/// `CGxuLight` 指针/槽动态容器（`FUN_6f0cb500` 基构造 / `FUN_6f0cb5a0` 派生构造 / `FUN_6f0cc190` 追加）。
///
/// 对象布局：`{+0x00: vfptr, +0x0c: data, +0x14: grow, +0x18: cap, +0x1c: used}`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CgxuLightArray {
    /// `+0x00`：虚表地址（基 `0x6f95d4a4`／派生 `0x6f95d4ac`）。
    pub vfptr: u32,
    /// `+0x0c`：底层 dword 槽数组（长度恒等于 `cap`）。
    pub data: Vec<u32>,
    /// `+0x14`：增长粒度。
    pub grow: usize,
    /// `+0x18`：容量。
    pub cap: usize,
    /// `+0x1c`：已用槽数。
    pub used: usize,
}

impl CgxuLightArray {
    /// `FUN_6f0cb500(this, hdr, ...)`：按头 `{cap, grow}` 建裸数组，置基虚表 `0x6f95d4a4`，`used = 0`。
    pub fn new_base(hdr: CgxuLightArrayHdr) -> Self {
        Self {
            vfptr: VFT_CGXU_LIGHT_ARRAY_BASE,
            data: vec![0; hdr.cap],
            grow: hdr.grow,
            cap: hdr.cap,
            used: 0,
        }
    }

    /// `FUN_6f0cb5a0(this, hdr)`：先调基构造 → 置派生虚表 `0x6f95d4ac` → `FUN_6f0cc190(this, NULL, 1)` 种入 1 个零槽。
    pub fn new_derived(hdr: CgxuLightArrayHdr) -> Self {
        let mut arr = Self::new_base(hdr);
        arr.vfptr = VFT_CGXU_LIGHT_ARRAY_DERIVED;
        let ok = arr.append_fill(None, 1);
        debug_assert!(ok);
        arr
    }

    /// `FUN_6f0cc190(this, valuePtr, n)`：
    /// - `n == 0` 直接短路返回 `true`，不动 `used` 与 `data`；
    /// - `used + n > cap` 时以 `max(grow, (used + n) - cap)` 扩容；
    /// - 成功后 `used += n`；当 `value` 为 `Some(v)` 时把 `v` **重复填 n 份**入 `[old_used..new_used]`
    ///   （当 `value` 为 `None` 即 `valuePtr == NULL` 时仅推进 `used` 并保留零槽）。
    pub fn append_fill(&mut self, value: Option<u32>, n: usize) -> bool {
        if n == 0 {
            return true;
        }
        let target = match self.used.checked_add(n) {
            Some(t) => t,
            None => return false,
        };
        if target > self.cap {
            let deficit = target - self.cap;
            let inc = self.grow.max(deficit);
            let new_cap = match self.cap.checked_add(inc) {
                Some(c) => c,
                None => return false,
            };
            self.data.resize(new_cap, 0);
            self.cap = new_cap;
        }
        let old_used = self.used;
        self.used = target;
        if let Some(v) = value {
            for slot in &mut self.data[old_used..target] {
                *slot = v;
            }
        }
        true
    }

    /// 已用槽切片（`0..used`）。
    pub fn active_slots(&self) -> &[u32] {
        &self.data[..self.used]
    }
}

// ── W16 事实㊷：`FUN_6f0cc650` 完整 8 槽选灯器与 `FUN_6f73a830` 块级提交 ──

/// `FUN_6f0cc650` 格键计算（事实㊷：`ix = trunc((x + bias) * inv_scale)`，`key = (iy<<16)|(ix&0xffff)`）。
pub fn cell_key_trunc(world_xy: [f32; 2], origin_bias: f32, inv_scale: f32) -> u32 {
    let ix = ((world_xy[0] + origin_bias) * inv_scale) as i32;
    let iy = ((world_xy[1] + origin_bias) * inv_scale) as i32;
    ((iy as u32) << 16) | ((ix as u32) & 0xffff)
}

/// `FUN_6f0cc650` 格键哈希桶（`key % 8191`，对应 `imul -0x1FFF` 还原）。
pub const fn cell_hash_bucket(key: u32) -> u32 {
    key % LIGHT_CELL_HASH_MOD
}

/// `0x6fbba18c` 格缓存表节点（`[node]=bucket, [node+0x14]=key, [node+0x20]=选中灯索引, [node+0x28]=frame_stamp`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LightCellCacheNode {
    /// `+0x00`：哈希桶号 `key % 8191`。
    pub bucket: u32,
    /// `+0x14`：完整 32 位格键。
    pub key: u32,
    /// `+0x20`：堆弹出保留的前 N 盏灯在全局灯表中的下标。
    pub selected_indices: Vec<usize>,
    /// `+0x28`：最近计算时的帧戳。
    pub frame_stamp: u32,
}

/// `FUN_6f0cc650` 单次选灯结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LightSelectionResult {
    /// 本次查询格键。
    pub key: u32,
    /// 哈希桶号 `key % 8191`。
    pub bucket: u32,
    /// 是否命中「未脏 ∧ 最近格键一致」短路（`0x6fb66538 == 0 && key == 0x6fbba1b4`）。
    pub short_circuited: bool,
    /// 是否命中格缓存同帧复用（无需重扫灯表与重排堆）。
    pub cell_cache_hit: bool,
    /// 本次选出的灯下标列表（长度 `<= min(req, max_lights, 入堆灯数 k)` 且 `<= 8`）。
    pub selected_indices: Vec<usize>,
    /// 设备上传动作（未短路时恒为 **8 槽**：前 N 盏 `SetLight`＋其余强制补 `Disable`；短路时为空）。
    pub upload_actions: Vec<SlotApply>,
}

/// `FUN_6f0cc650` 状态化 8 槽选灯器（格表 `0x6fbba18c`＋脏标记 `0x6fb66538`＋最近格键 `0x6fbba1b4`＋帧戳 `0x6fbba1b8`）。
#[derive(Debug, Clone)]
pub struct LightCellSelector {
    /// `[0x6fb66540]` 世界原点偏置。
    pub origin_bias: f32,
    /// `[0x6f95d4d4]` 格宽倒数（缺省 `1.0 / 1024.0`）。
    pub inv_scale: f32,
    /// `[0x6fb6653c]` 灯上限设置（E-0304 ③：静态初值 8，设置器 `FUN_6f0cc9a0(v)=min(v,8)`；
    /// 实际 `cap=min(req, max_lights)`，不额外减 1——下标 0 占位在堆内而非上限）。
    pub max_lights: usize,
    /// `[0x6fb66538]` 脏标记（为 `true` 时禁止最近格键短路）。
    pub dirty: bool,
    /// `[0x6fbba1b4]` 最近一次上传的格键。
    pub last_key: Option<u32>,
    /// `[0x6fbba1b8]` 当前帧戳。
    pub frame_stamp: u32,
    /// `[0x6fbba18c]` 格缓存表（以完整格键索引，内部记录 `bucket = key % 8191`）。
    pub cell_cache: HashMap<u32, LightCellCacheNode>,
    /// 上一次实际选出的灯下标（供短路态审计）。
    last_selected: Vec<usize>,
}

impl LightCellSelector {
    /// 构造 8 槽选灯器（`max_lights = [0x6fb6653c]` 上限设置，缺省/最大 8，按 `FUN_6f0cc9a0` 钳到 8；
    /// `min(req, max_lights, k)` 盏，初始 `dirty = true`）。
    pub fn new(origin_bias: f32, inv_scale: f32, max_lights: usize) -> Self {
        Self {
            origin_bias,
            inv_scale,
            max_lights: max_lights.min(LIGHT_SLOT_COUNT_E0235),
            dirty: true,
            last_key: None,
            frame_stamp: 1,
            cell_cache: HashMap::new(),
            last_selected: Vec::new(),
        }
    }

    /// 推进帧戳并标脏（新帧或灯表变动时调用）。
    pub fn begin_frame(&mut self, frame_stamp: u32) {
        self.frame_stamp = frame_stamp;
        self.dirty = true;
    }

    /// 标记状态脏（强制下次选灯不走最近格键短路）。
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// `FUN_6f0cc650(req_count, x, y, z)`：
    /// 1. 计算格键 `key` 与桶 `key % 8191`；
    /// 2. 若 `!dirty && last_key == Some(key)`，直接短路返空上传动作；
    /// 3. 否则查 `cell_cache`：同帧命中则复用 `selected_indices`，未命中则按 E-0304 ③/㉓
    ///    逐使能灯计算权重（方向光 `intensity+base` 类型 0 优先；点光 `r²·A + r·B + 1.0` 衰减，
    ///    原位 `(0,0,1)` 点光跳过），写回 `light.weight` 后入堆；堆取前 `min(req_count, max_lights, 8)`
    ///    盏（实际 `min(cap, k)`）写入格节点；
    /// 4. 生成 8 槽上传动作（前 N 槽 `SetLight`，余槽 `Disable` **强制补零至 8 槽**），清脏并记录 `last_key`。
    pub fn select(
        &mut self,
        req_count: usize,
        point: [f32; 3],
        lights: &mut [CgxuLight],
        coeffs: AttenCoeffs,
    ) -> LightSelectionResult {
        let key = cell_key_trunc([point[0], point[1]], self.origin_bias, self.inv_scale);
        let bucket = cell_hash_bucket(key);

        if !self.dirty && self.last_key == Some(key) {
            return LightSelectionResult {
                key,
                bucket,
                short_circuited: true,
                cell_cache_hit: true,
                selected_indices: self.last_selected.clone(),
                upload_actions: Vec::new(),
            };
        }

        // E-0304 ③/㉓：cap=min(ecx, [0x6fb6653c])，稳态 n=min(cap, 入堆灯数 k)。
        let limit = req_count
            .min(self.max_lights)
            .min(LIGHT_SLOT_COUNT_E0235);

        let (selected, cell_cache_hit) = match self.cell_cache.get(&key) {
            Some(node) if node.frame_stamp == self.frame_stamp => {
                let reused: Vec<usize> =
                    node.selected_indices.iter().copied().take(limit).collect();
                (reused, true)
            }
            _ => {
                let mut pq = LightPriorityQueue::new();
                for (idx, light) in lights.iter_mut().enumerate() {
                    if !light.enabled || is_skipped_point_light(light) {
                        continue;
                    }
                    let intensity_term = if !light.atten_gate {
                        light.intensity
                    } else {
                        let dx = point[0] - light.pos[0];
                        let dy = point[1] - light.pos[1];
                        let dz = point[2] - light.pos[2];
                        let r2 = dx * dx + dy * dy + dz * dz;
                        let r = r2.sqrt();
                        light.intensity / (r2 * coeffs.a + r * coeffs.b + 1.0)
                    };
                    let score = intensity_term + light.base;
                    light.weight = score;
                    pq.push(LightHeapItem {
                        payload: idx,
                        light_type: light.light_type(),
                        weight: score,
                    });
                }
                let mut chosen = Vec::with_capacity(limit);
                while chosen.len() < limit {
                    match pq.pop() {
                        Some(item) => chosen.push(item.payload),
                        None => break,
                    }
                }
                self.cell_cache.insert(
                    key,
                    LightCellCacheNode {
                        bucket,
                        key,
                        selected_indices: chosen.clone(),
                        frame_stamp: self.frame_stamp,
                    },
                );
                (chosen, false)
            }
        };

        let mut upload_actions = Vec::with_capacity(LIGHT_SLOT_COUNT_E0235);
        for (slot, &light_idx) in selected.iter().enumerate() {
            upload_actions.push(SlotApply::SetLight {
                slot,
                light: light_idx,
            });
        }
        for slot in selected.len()..LIGHT_SLOT_COUNT_E0235 {
            upload_actions.push(SlotApply::Disable { slot });
        }

        self.dirty = false;
        self.last_key = Some(key);
        self.last_selected = selected.clone();

        LightSelectionResult {
            key,
            bucket,
            short_circuited: false,
            cell_cache_hit,
            selected_indices: selected,
            upload_actions,
        }
    }
}

/// `FUN_6f73a830` 地形/水体块级灯中心提交入口：以固定请求数 `8` 经 `FUN_6f0cc650` 提交块球心。
///
/// 勘正复核（E-0300 增补十二／E-0235 事实㊷）：`FUN_6f73a830` 只负责块中心 8 灯提交，
/// 与 `RIBB` 丝带绘制域（`render::ribbon`）完全无关。
pub fn submit_block_center_lights(
    selector: &mut LightCellSelector,
    sphere: BlockSphere,
    lights: &mut [CgxuLight],
    coeffs: AttenCoeffs,
) -> LightSelectionResult {
    selector.select(BLOCK_LIGHT_REQ_COUNT, sphere.center, lights, coeffs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skipped_point_light_keeps_weight() {
        // 点光（atten_gate=true）恰在 (0,0,1)：跳过不写 weight。
        let mut l = CgxuLight {
            enabled: true,
            atten_gate: true,
            pos: [0.0, 0.0, 1.0],
            unk_5: 0,
            unk_6: 0,
            base: 5.0,
            intensity: 100.0,
            weight: 0.0,
        };
        evaluate_tile_intensity(&mut l, [500.0, 500.0, 0.0], AttenCoeffs { a: 0.5, b: 0.25 });
        assert_eq!(l.weight, 0.0, "原位 (0,0,1) 点光跳过不写 weight");

        // 方向光（atten_gate=false）即使在 (0,0,1) 也参与：weight=intensity+base。
        let mut d = CgxuLight {
            enabled: true,
            atten_gate: false,
            pos: [0.0, 0.0, 1.0],
            unk_5: 0,
            unk_6: 0,
            base: 5.0,
            intensity: 100.0,
            weight: 0.0,
        };
        evaluate_tile_intensity(&mut d, [500.0, 500.0, 0.0], AttenCoeffs { a: 0.5, b: 0.25 });
        assert_eq!(d.weight, 105.0, "方向光权重=intensity+base");
    }

    #[test]
    fn disabled_gate_skips() {
        let mut l = CgxuLight {
            enabled: false,
            atten_gate: true,
            pos: [3.0, 4.0, 0.0],
            unk_5: 0,
            unk_6: 0,
            base: 0.0,
            intensity: 100.0,
            weight: 7.0,
        };
        evaluate_tile_intensity(&mut l, [0.0; 3], AttenCoeffs { a: 1.0, b: 1.0 });
        assert_eq!(l.weight, 7.0);
    }

    #[test]
    fn constant_intensity_branch() {
        let mut l = CgxuLight {
            enabled: true,
            atten_gate: false,
            pos: [30.0, 40.0, 0.0],
            unk_5: 0,
            unk_6: 0,
            base: 2.0,
            intensity: 97.5,
            weight: 0.0,
        };
        evaluate_tile_intensity(&mut l, [0.0; 3], AttenCoeffs { a: 9.0, b: 9.0 });
        assert_eq!(
            l.weight, 99.5,
            "恒强度支=intensity+base（f32），衰减系数不参与"
        );
    }

    #[test]
    fn attenuation_exact_value() {
        // d=5（3-4-5 三角）：I=100/(25·0.5+5·0.25+1)=100/14.75；+base 0.5。
        let mut l = CgxuLight {
            enabled: true,
            atten_gate: true,
            pos: [3.0, 4.0, 0.0],
            unk_5: 0,
            unk_6: 0,
            base: 0.5,
            intensity: 100.0,
            weight: 0.0,
        };
        evaluate_tile_intensity(&mut l, [0.0; 3], AttenCoeffs { a: 0.5, b: 0.25 });
        let expected = 100.0f32 / 14.75 + 0.5;
        assert_eq!(
            l.weight.to_bits(),
            expected.to_bits(),
            "精确 f32 衰减权重写回"
        );
    }

    #[test]
    fn slot_apply_order_shapes() {
        assert_eq!(
            slot_apply_order(0),
            (0..8)
                .map(|i| SlotApply::Disable { slot: i })
                .collect::<Vec<_>>(),
            "0 灯=8 槽全禁用（goto 补槽段）"
        );
        let three = slot_apply_order(3);
        assert_eq!(three.len(), 8);
        assert_eq!(three[0], SlotApply::SetLight { slot: 0, light: 0 });
        assert_eq!(three[2], SlotApply::SetLight { slot: 2, light: 2 });
        assert_eq!(three[3], SlotApply::Disable { slot: 3 });
        assert_eq!(three[7], SlotApply::Disable { slot: 7 });
        assert!(slot_apply_order(8)
            .iter()
            .all(|a| matches!(a, SlotApply::SetLight { .. })));
        // 越界钳制：>8 按 8 处理（调用方输入异常防御；原版上界=puVar3[7]≤8）。
        assert_eq!(slot_apply_order(9).len(), 8);
    }

    #[test]
    fn tile_key_lands() {
        // (2049.0, 1024.0)，origin=0 → ix=2、iy=1 → 键 0x00010002。
        assert_eq!(tile_key([2049.0, 1024.0], 0.0), 0x0001_0002);
        // 负向：(-1.0, -1.0) → ix=-1(0xffff 截断)、iy=-1(<<16 保留符号位)。
        let k = tile_key([-1.0, -1.0], 0.0);
        assert_eq!(k, ((-1i32 as u32) << 0x10) | ((-1i32 as u32) & 0xffff));
    }
}
