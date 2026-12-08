//! 创建链深体：句柄注册表 `FUN_6f2651d0` 与朝向换算/归一链 `FUN_6f0527e0` → `FUN_6f10c720`
//! （E-0336 增补 UANIM-EV6 面③ C-EV6-3；UANIM-W7 纯消费写码，2026-12-08）。
//!
//! 证据契约（`docs/evidence/e0336.md`「增补（UANIM-EV6）」§(三)；摘要
//! `evidence/summaries/e0336e-uanim-ev6-static.txt` 面③ F3-1/F3-2 与
//! `evidence/summaries/e0336e-uanim-ev6-emu.txt` E1-1..E1-4 / E2-1..E2-2）：
//! - **句柄注册深体**（`FUN_6f1c3200` → `FUN_6f2651d0`、`FUN_6f2662e0`、`FUN_6f26c6a0`）：
//!   1. 四门控：`obj_ptr == 0` ∨ `FUN_6f037350([obj+0xc],[obj+0x10])` 返回空 ∨
//!      `[rec+0xc] != 0x2b61676c`（`'lga+'`）∨ `[rec+0x20] != 0` ⇒ 返 `0` 且零副作用；
//!   2. 幂等查：按 `obj_id = [obj+0x10]` 在哈希桶走链并核 `[table[h-0x100000]+4] == obj`
//!      （`0x6f265253` 字节钉 `399c91040040ff`），命中即直返 `h`（不增 `[slot+0]`、不覆 `[slot+8]`、
//!      不重挂 `0x80267` 销毁监听）；
//!   3. 分配：空闲栈空时 `h = slot_count + 0x100000` 扩槽；否则 LIFO 弹空闲句柄并先清 `[slot+0] = 0`；
//!   4. 登记：挂 `0x80267` 监听（`FUN_6f039050`）、绑 `[slot+4] = obj`、`inc [slot+0]`、`[slot+8] = auto_destroy`；
//!   5. 释放（`FUN_6f2662e0` → `FUN_6f26c6a0`）：`h >= 0x100000` 且 `ref_count > 0` 时递减；归零后仅
//!      `[slot+8] != 0` 且对象有效才调 `obj->vt[+0x5c]()`（`CreateUnit`/`CreateBlightedGoldmine`/
//!      `CreateCorpse`/`Player`/`GetUnitRallyUnit` 传 `false`，`CreateTimer`/`CreateSoundFromLabel` 传 `true`），
//!      随后解绑、摘表并将句柄压回空闲栈。
//! - **创建期朝向换算与真实归一**（勘正 R187 沿留③：`FUN_6f0527e0` 是度→弧乘法非归一，真归一在下游
//!   `FUN_6f10c720`）：
//!   1. `deg_to_rad_6f0527e0(deg)`＝`soft_mul(deg, 0x3c8efa35)`（站 `0x6f1def18`，常量 `0x6fb5943c`）；
//!   2. `normalize_facing_6f10c720(rad)`（`CPoPosBh::vt[+0x4c]`）：
//!      - `|x|`（清除符号位）经 `comiss |x|, 2π(0x40c90fdb); jb skip`：仅有序且 `|x| >= 2π` 调 `soft_fmod(x, 2π)`
//!        （NaN 跳过）；
//!      - `comiss 0.0f, x; jbe skip`：仅有序且 `x < 0.0f` 调 `soft_add(x, 2π)` 折入 `[0, 2π)`
//!        （NaN 与 `-0.0` 均跳过）；
//!   3. `FUN_6f03d5c0(container, &rad, snap_visual)` → `CPoPosCl::vt[+0x4c]`（`FUN_6f11d8c0`：调归一并挂插值链）
//!      → `snap_visual != 0` 时调 `CPoPosCl::vt[+0x58]`（`FUN_6f11d440`：`[P+0xc8] = [P+0x8c]`、`[P+0xcc] = 0.0f` 并摘链）。
//!   全部软浮点运算复用单源 `crate::math::softfloat::{soft_mul, soft_fmod, soft_add}`，禁止 IEEE `rem_euclid`。
//!
//! 边界（如实，未证处不外推）：`FUN_6f268720` 惰建内部容量、`FUN_6f037810` 存活判定细节与 `FUN_6f11cf50`
//! 插值链表全局头归对应子系统，本模块按显式门输入承载其可观测状态转移。

use std::collections::BTreeMap;

use crate::math::softfloat::{soft_add, soft_fmod, soft_mul};

/// 截断软浮点乘 `FUN_6f0527e0`（创建臂 `0x6f1def18`：度→弧换算，非归一）。
pub const FN_SOFT_MUL: u32 = 0x6f05_27e0;
/// 软浮点取模 `FUN_6f053df0`（`FUN_6f10c720@0x6f10c755` 归一步①）。
pub const FN_SOFT_FMOD: u32 = 0x6f05_3df0;
/// 软浮点加 `FUN_6f0529d0`（`FUN_6f10c720@0x6f10c779` 归一步②）。
pub const FN_SOFT_ADD: u32 = 0x6f05_29d0;

/// 度→弧度板载常量地址（`0x6fb5943c`）。
pub const CONST_DEG2RAD_VA: u32 = 0x6fb5_943c;
/// 度→弧度常量 IEEE-754 位型（`0x3c8efa35` ≈ `0.01745329238`）。
pub const DEG2RAD_BITS: u32 = 0x3c8e_fa35;
/// `2π` 板载常量地址（`0x6fb5945c`）。
pub const CONST_TWO_PI_VA: u32 = 0x6fb5_945c;
/// `2π` 常量 IEEE-754 位型（`0x40c90fdb` ≈ `6.283185482`）。
pub const TWO_PI_BITS: u32 = 0x40c9_0fdb;

/// 容器设朝向包装 `FUN_6f03d5c0(container, &rad, snap_visual)`。
pub const FN_CONTAINER_SET_FACING: u32 = 0x6f03_d5c0;
/// `CPoPosCl::vt[+0x4c]` 设朝向入口 `FUN_6f11d8c0`。
pub const FN_CPOPOSCL_SET_FACING: u32 = 0x6f11_d8c0;
/// `CPoPosBh::vt[+0x4c]` 真实朝向归一 `FUN_6f10c720`（写 `[P+0x8c]`）。
pub const FN_NORMALIZE_FACING: u32 = 0x6f10_c720;
/// `CPoPosCl::vt[+0x58]` 视觉朝向即刻对齐 `FUN_6f11d440`（`[P+0xc8]←[P+0x8c]`、`[P+0xcc]←0.0f`、摘链）。
pub const FN_CPOPOSCL_SYNC_VISUAL_FACING: u32 = 0x6f11_d440;

/// 句柄表惰建 getter `FUN_6f1c3200`（取 `[host+0x1c]`）。
pub const FN_HANDLE_TABLE_GETTER: u32 = 0x6f1c_3200;
/// 句柄注册体 `FUN_6f2651d0(table, obj, param_2)`（322B，`ret 8`）。
pub const FN_HANDLE_REGISTER: u32 = 0x6f26_51d0;
/// 句柄释放递减体 `FUN_6f2662e0(table, handle)`（55B，`ret 4`）。
pub const FN_HANDLE_RELEASE_DEC: u32 = 0x6f26_62e0;
/// 句柄归零回收体 `FUN_6f26c6a0(table, handle)`（227B，`ret 4`；检 `[slot+8] != 0` 调 `vt[+0x5c]`）。
pub const FN_HANDLE_RECYCLE: u32 = 0x6f26_c6a0;
/// 句柄基址（`0x100000`；索引 = `handle - HANDLE_BASE`）。
pub const HANDLE_BASE: u32 = 0x0010_0000;
/// `'lga+'` 记录魔数（`0x2b61676c`）。
pub const LGA_MAGIC: u32 = 0x2b61_676c;
/// 句柄销毁事件 ID（`FUN_6f039050` 挂接 `0x80267`）。
pub const EVENT_HANDLE_DESTROY_0X80267: u32 = 0x0008_0267;
/// 自动销毁对象虚槽偏移（`obj->vt[+0x5c]()`）。
pub const VT_DESTROY_SLOT_0X5C: u32 = 0x5c;

/// 创建期度→弧换算 `FUN_6f0527e0(&rad, &deg, 0x6fb5943c)`（复用单源 `crate::math::softfloat::soft_mul`）。
///
/// 截断式软浮点乘：`-0.0` 冲 `+0.0`（指数域 0 支），`NaN`（`0x7fc00000`）按原版整数尾数乘得 `0x7cd6774f`，
/// `360.0` 得 `0x40c90fda`（低于 `2π` 1 ULP）。
pub fn deg_to_rad_6f0527e0(deg: f32) -> f32 {
    soft_mul(deg, f32::from_bits(DEG2RAD_BITS))
}

/// 真实朝向归一 `FUN_6f10c720`（`CPoPosBh::vt[+0x4c]`，写 `[P+0x8c]`；复用单源 `crate::math::softfloat`）。
///
/// 逐指令语义：
/// 1. `abs = f32::from_bits(rad.to_bits() & 0x7fff_ffff)`；`comiss abs, 2π; jb skip`：
///    仅有序且 `abs >= 2π`（`0x40c90fdb`）调 `soft_fmod(rad, 2π)`（`NaN` 置 `CF=1` 跳过）；
/// 2. `comiss 0.0f, cur; jbe skip`：
///    仅有序且 `cur < 0.0f` 调 `soft_add(cur, 2π)`（`NaN` 置 `CF=ZF=1`、`-0.0`/`+0.0` 置 `ZF=1` 均跳过）。
///
/// 特殊边界（E2-2 逐位对拍）：`-0.0` 保留 `0x80000000`、`NaN` 透传 `0x7fc00000`、`+2π` 得 `0x35490fdb`
/// （软倒数表微段非 0）、`-2π` 得 `0x40c90fdb`（负微段软加 `2π` 阶差直胜）。
pub fn normalize_facing_6f10c720(rad: f32) -> f32 {
    let two_pi = f32::from_bits(TWO_PI_BITS);
    let mut cur = rad;
    let abs_cur = f32::from_bits(cur.to_bits() & 0x7fff_ffff);
    if abs_cur >= two_pi {
        cur = soft_fmod(cur, two_pi);
    }
    if cur < 0.0 {
        cur = soft_add(cur, two_pi);
    }
    cur
}

/// 创建全链朝向换算＋归一：`FUN_6f0527e0(deg, DEG2RAD)` → `FUN_6f10c720(rad)`（E2-1 13 点 0 ULP）。
pub fn create_facing_6f1deef0(deg: f32) -> f32 {
    normalize_facing_6f10c720(deg_to_rad_6f0527e0(deg))
}

/// 位置提供者朝向态（`CPoPosBh`/`CPoPosCl`：`+0x8c` 逻辑朝向、`+0xc8` 视觉朝向、`+0xcc` 插值计时、
/// `+0x04/+0x08` 插值链表挂接态）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FacingState {
    /// `[P+0x8c]` 逻辑朝向（弧度，`FUN_6f10c720` 写入）。
    pub logic_facing_8c: f32,
    /// `[P+0xc8]` 视觉朝向（`FUN_6f11d440` 即刻对齐写入）。
    pub visual_facing_c8: f32,
    /// `[P+0xcc]` 视觉插值剩余/速度槽（`FUN_6f11d440` 清零为 `0.0f`）。
    pub visual_interp_cc: f32,
    /// `[P+0x04]/[P+0x08]` 是否挂入视觉朝向插值链表（`FUN_6f11d8c0` 挂链、`FUN_6f11d440` 摘链）。
    pub interp_linked: bool,
}

impl FacingState {
    /// 容器设朝向链 `FUN_6f03d5c0(container, &rad, snap_visual)`：
    /// 1. `CPoPosCl::vt[+0x4c]`（`FUN_6f11d8c0`）→ `FUN_6f10c720` 归一写 `[P+0x8c]`；未挂链则挂入插值链；
    /// 2. `snap_visual != 0`（创建期 `FUN_6f634ef0@0x6f634f3e` 传 `1`）→ `CPoPosCl::vt[+0x58]`
    ///    （`FUN_6f11d440`）：`[P+0xc8] = [P+0x8c]`、`[P+0xcc] = 0.0f` 并摘除插值链。
    pub fn set_facing_6f03d5c0(&mut self, rad: f32, snap_visual: bool) -> f32 {
        let normalized = normalize_facing_6f10c720(rad);
        self.logic_facing_8c = normalized;
        if !self.interp_linked {
            self.interp_linked = true;
        }
        if snap_visual {
            self.visual_facing_c8 = self.logic_facing_8c;
            self.visual_interp_cc = 0.0;
            self.interp_linked = false;
        }
        normalized
    }
}

/// `FUN_6f037350([obj+0xc],[obj+0x10])` 解析出的 `'lga+'` 记录门读数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LgaRecordGate {
    /// `[rec+0x0c]` 魔数（须为 [`LGA_MAGIC`] = `0x2b61676c`）。
    pub magic: u32,
    /// `[rec+0x20]` 死亡/失效标记（须为 `0`）。
    pub dead_flag_20: u32,
}

impl LgaRecordGate {
    /// 正常存活 `'lga+'` 记录。
    pub const fn live() -> Self {
        Self {
            magic: LGA_MAGIC,
            dead_flag_20: 0,
        }
    }
}

/// 待注册对象输入（镜像 `FUN_6f2651d0` 对 `obj` 的门控与标识读数）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandleCandidate {
    /// 对象指针（`0` = null ⇒ 门拒返 `0`）。
    pub obj_ptr: u32,
    /// `[obj+0x0c]` 标签 A。
    pub tag_a: u32,
    /// `[obj+0x10]` 对象 ID（哈希桶键）。
    pub obj_id: u32,
    /// `FUN_6f037350(tag_a, obj_id)` 解析结果（`None` ⇒ 门拒返 `0`）。
    pub lga_rec: Option<LgaRecordGate>,
}

/// 句柄表 12B 槽（`[table+0x19c][handle - 0x100000]`：`+0` 引用计数、`+4` 对象指针、`+8` 自动销毁旗）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HandleSlot {
    /// `[slot+0x00]` 引用计数。
    pub ref_count: u32,
    /// `[slot+0x04]` 绑定对象指针（`0` = 空闲/已解绑）。
    pub obj_ptr: u32,
    /// `[slot+0x08]` 自动销毁标志（`true` ⇒ 归零回收时调 `obj->vt[+0x5c]()`）。
    pub auto_destroy: bool,
}

/// 句柄注册表深体模型（`FUN_6f2651d0` / `FUN_6f2662e0` / `FUN_6f26c6a0`；E1-1..E1-4 逐项闭合）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HandleTable6f2651d0 {
    slots: Vec<HandleSlot>,
    free_stack: Vec<u32>,
    /// 哈希桶镜像：`obj_id -> 绑定句柄列表`（同 `obj_id` 走链比对 `[slot+4] == obj_ptr`）。
    by_obj_id: BTreeMap<u32, Vec<u32>>,
    /// 句柄反查 `obj_id`（供 `FUN_6f26c6a0` 摘链）。
    handle_obj_id: BTreeMap<u32, u32>,
    /// `FUN_6f039050` 注册的 `(obj_ptr, 0x80267)` 销毁监听记录。
    destroy_listeners: Vec<(u32, u32)>,
    /// `FUN_6f26c6a0` 触发 `obj->vt[+0x5c]()` 自动销毁的对象指针序。
    vt5c_destroy_calls: Vec<u32>,
}

impl HandleTable6f2651d0 {
    pub fn new() -> Self {
        Self::default()
    }

    /// 句柄槽只读视图（`handle < HANDLE_BASE` 或越界返 `None`）。
    pub fn slot_of(&self, handle: u32) -> Option<HandleSlot> {
        let idx = handle.checked_sub(HANDLE_BASE)? as usize;
        self.slots.get(idx).copied()
    }

    /// 当前已分配槽总数（`[table+0x198]`）。
    pub fn slot_count(&self) -> usize {
        self.slots.len()
    }

    /// 空闲栈深度（`[table+0x188]`）。
    pub fn free_count(&self) -> usize {
        self.free_stack.len()
    }

    /// 已挂接的 `0x80267` 销毁监听记录（`(obj_ptr, event_id)`）。
    pub fn destroy_listeners(&self) -> &[(u32, u32)] {
        &self.destroy_listeners
    }

    /// 回收阶段触发 `obj->vt[+0x5c]()` 的对象指针序列。
    pub fn vt5c_destroy_calls(&self) -> &[u32] {
        &self.vt5c_destroy_calls
    }

    /// 预置一条空闲栈槽位（含旧残余计数，供 E1-4 LIFO 复用对拍校验先清零再 `inc`）。
    pub fn seed_free_slot(&mut self, handle: u32, stale_ref_count: u32) {
        let Some(idx) = handle.checked_sub(HANDLE_BASE).map(|v| v as usize) else {
            return;
        };
        if self.slots.len() <= idx {
            self.slots.resize(idx + 1, HandleSlot::default());
        }
        self.slots[idx] = HandleSlot {
            ref_count: stale_ref_count,
            obj_ptr: 0,
            auto_destroy: false,
        };
        self.free_stack.push(handle);
    }

    /// `FUN_6f2651d0(table, obj, param_2)` 主注册体：
    /// 四门控失败返 `0` 且零副作用；同对象已注册直返旧句柄（不增计数、不覆 `auto_destroy`、
    /// 不重挂监听）；新注册优先 LIFO 弹空闲栈（清零旧计数后 `inc` 得 1），空栈则从 `HANDLE_BASE` 顺序扩槽。
    pub fn register(&mut self, cand: &HandleCandidate, auto_destroy: bool) -> u32 {
        // 门控①–④：obj!=null、lga 记录存在、magic=='lga+'、dead_flag_20==0。
        if cand.obj_ptr == 0 {
            return 0;
        }
        let Some(rec) = cand.lga_rec else {
            return 0;
        };
        if rec.magic != LGA_MAGIC || rec.dead_flag_20 != 0 {
            return 0;
        }

        // 幂等查询：桶内按 obj_id 走链，验 [table[h - 0x100000] + 4] == obj_ptr。
        if let Some(handles) = self.by_obj_id.get(&cand.obj_id) {
            for &h in handles {
                if let Some(slot) = self.slot_of(h) {
                    if slot.obj_ptr == cand.obj_ptr {
                        return h;
                    }
                }
            }
        }

        // 分配句柄：空闲栈 LIFO 优先（站 0x6f265285..0x6f2652b4：弹栈并清 [slot+0]=0），否则扩槽。
        let (handle, idx) = if let Some(h) = self.free_stack.pop() {
            let idx = (h - HANDLE_BASE) as usize;
            if self.slots.len() <= idx {
                self.slots.resize(idx + 1, HandleSlot::default());
            }
            self.slots[idx].ref_count = 0;
            (h, idx)
        } else {
            let idx = self.slots.len();
            let h = HANDLE_BASE + idx as u32;
            self.slots.push(HandleSlot::default());
            (h, idx)
        };

        // 登记哈希节点、挂 0x80267 销毁监听、绑引用、inc [slot+0]、写 [slot+8]=param_2。
        self.by_obj_id.entry(cand.obj_id).or_default().push(handle);
        self.handle_obj_id.insert(handle, cand.obj_id);
        self.destroy_listeners
            .push((cand.obj_ptr, EVENT_HANDLE_DESTROY_0X80267));
        let slot = &mut self.slots[idx];
        slot.obj_ptr = cand.obj_ptr;
        slot.ref_count = slot.ref_count.wrapping_add(1);
        slot.auto_destroy = auto_destroy;
        handle
    }

    /// 单位注册快捷形（`CreateUnit`/`CreateBlightedGoldmine`/`CreateCorpse`/`Player`/`GetUnitRallyUnit`：
    /// `param_2 = 0`，`auto_destroy = false`）。
    pub fn register_unit(&mut self, cand: &HandleCandidate) -> u32 {
        self.register(cand, false)
    }

    /// 计时器/声音注册快捷形（`CreateTimer`/`CreateSoundFromLabel`：`param_2 = 1`，`auto_destroy = true`）。
    pub fn register_timer(&mut self, cand: &HandleCandidate) -> u32 {
        self.register(cand, true)
    }

    /// `FUN_6f2662e0(handle)` → `FUN_6f26c6a0(handle)` 释放递减与归零回收：
    /// `ref_count` 归零时检 `[slot+8] != 0` 且对象仍有效（`FUN_6f037810` 显式输入 `obj_valid`）
    /// 才调 `obj->vt[+0x5c]()`，随后清 `[slot+4] = 0`、摘哈希节点并将 `handle` 压回空闲栈。
    /// 返回是否发生了归零回收。
    pub fn release_dec(&mut self, handle: u32, obj_valid: bool) -> bool {
        let Some(idx) = handle.checked_sub(HANDLE_BASE).map(|v| v as usize) else {
            return false;
        };
        let Some(slot) = self.slots.get_mut(idx) else {
            return false;
        };
        if slot.ref_count == 0 {
            return false;
        }
        slot.ref_count -= 1;
        if slot.ref_count != 0 {
            return false;
        }
        let obj_ptr = slot.obj_ptr;
        let auto_destroy = slot.auto_destroy;
        if auto_destroy && obj_ptr != 0 && obj_valid {
            self.vt5c_destroy_calls.push(obj_ptr);
        }
        slot.obj_ptr = 0;
        if let Some(obj_id) = self.handle_obj_id.remove(&handle) {
            if let Some(list) = self.by_obj_id.get_mut(&obj_id) {
                list.retain(|&h| h != handle);
                if list.is_empty() {
                    self.by_obj_id.remove(&obj_id);
                }
            }
        }
        if self.slots[idx].ref_count == 0 {
            self.free_stack.push(handle);
        }
        true
    }
}
