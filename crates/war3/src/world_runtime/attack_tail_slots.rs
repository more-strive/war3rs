//! 公共尾四虚槽目标体全链（E-0257 增补六消费，2026-11-26 R33；纯消费零新取证）。
//!
//! CAbilityAttack vtable `0x6f9addbc` 四槽（+0x2d0/+0x2cc/+0x2c4/+0x2c8）与三张
//! rangeMissile 查表体的行为转录——raw `out-20261125030220-e0257p-atk-vt-targets-e46h.json`
//! #2..#5（四槽体 asm）、`out-20261125031821-e0257u-atk-tail-targets-p9yj.json` #2..#4
//! （6f3256c0/670/6f0 asm）、`out-20261125033759-e0257v-atk-writers2-oem9.json`
//! （6f327020 asm+表名串三读）；vtable 槽值双源=a6m9 #0 read_bytes 与本班复核。
//!
//! 栈约定（asm RET n 直读）：2d0 裸 RET 零栈参；2cc 尾跳 `JMP 0x6f3256c0`（裸 RET
//! ——公共尾先压的 r1 幽灵栈参不清、驻栈至发布体）；2c4/2c8 `RET 0x4`（自清出参
//! 地址栈参，内层 6f325670/6f0 各 `RET 0x4` 清武器索引压栈）；查表核 6f327020
//! **两出口均裸 RET（asm 直读，0x6f327095/0x6f32709e）**——升格 R32 的栈平衡推导
//! （tailsim_r32.py n∈{0,4,8} 唯一解 n=0）；发布体 `RET 0x18` 清 6 参。
//!
//! Evasion 同四槽对照（vtable `0x6fa26b44`，登记面不建模）：+0x2d0=`0x6f3fae20`
//! 恒 0；+0x2cc=`0x6f3f8910`（6f3fac30 主路→0→6f322c30 回退名串
//! `0x6f995f78="CAbility::GetMissileHoming"`→返 `[表+0x70]`，裸 RET）；
//! +0x2c4=`0x6f3f8840`（回退名 `0x6f995f60="CAbility::GetMissileArc"`→`[表+0x6c]`
//! 写出参，**两表全空时不写出参**）；+0x2c8=`0x6f3f8980`（回退名
//! `0x6f995f44="CAbility::GetMissileSpeed"`→`[表+0x68]`，同形）。
//!
//! 增补七勘正一（2026-12-03 battle R67，A7-1 消费）：查表核 `0x6f327020`（128 槽
//! `UnitUIDef` @ `0x6fbe6114`）与 `0x6f322c30`（32 槽 `AbilityUIDef` @ `0x6fbe613c`）
//! 均为 `u32 __thiscall(u32 key_4cc)`、裸 `RET 0`，**完全不读取 `EDX`（增补六曾误读为键名串）**；
//! 哈希核 `FUN_6f17a710`（`HASHKEY_4CC::Hash`，16 项 LUT @ `0x6f964420`）已按精确位级实现为
//! [`hash_4cc`] 与 [`FourccUiDefCache`]。`[0x6fbb81d4]`/`[0x6fbe617c]` 运行期值仍显式供给。

use super::attack_chain::{owner_fallback_038ae0, OwnerFallback038ae0};

// ===== 站点锚（asm 直读） =====

/// vt+0x2d0 目标体（`MOV EAX,[ECX+0x2b8]; MOV EAX,[ECX+EAX*4+0xe8]; RET`）。
pub const FN_TAIL_VT_2D0: u32 = 0x6f47_b870;
/// vt+0x2cc 目标体（owner 解析→尾跳 6f3256c0）。
pub const FN_TAIL_VT_2CC: u32 = 0x6f47_b4d0;
/// vt+0x2c4 目标体（出参区写 rangeMissileArc）。
pub const FN_TAIL_VT_2C4: u32 = 0x6f47_b4a0;
/// vt+0x2c8 目标体（出参区写 rangeMissileSpeed）。
pub const FN_TAIL_VT_2C8: u32 = 0x6f47_b4f0;
/// rangeMissileHoming 读体（RET 0——返值 r2）。
pub const FN_MISSILE_TABLE_HOMING: u32 = 0x6f32_56c0;
/// rangeMissileArc 写体（RET 0x4——清武器索引压栈）。
pub const FN_MISSILE_TABLE_WRITE_ARC: u32 = 0x6f32_5670;
/// rangeMissileSpeed 写体（RET 0x4）。
pub const FN_MISSILE_TABLE_WRITE_SPEED: u32 = 0x6f32_56f0;
/// `UnitUIDef` 4CC 缓存查表核（`0x6f327020`，裸 `RET 0`，仅以 `ECX=4cc` 为键，`EDX` 未读）。
pub const FN_PLAYDATA_LOOKUP_6F327020: u32 = 0x6f32_7020;
/// `AbilityUIDef` 4CC 缓存查表核（`0x6f322c30`，裸 `RET 0`，仅以 `ECX=4cc` 为键，`EDX` 未读）。
pub const FN_ABILITY_UI_DEF_LOOKUP_6F322C30: u32 = 0x6f32_2c30;
/// `HASHKEY_4CC::Hash`（31 条指令，`RET 0`；`ECX` 指向 `u32` 4CC 键）。
pub const FN_HASH_4CC: u32 = 0x6f17_a710;
/// `HASHKEY_4CC::Hash` 16 项 LUT 基址（`.rdata`）。
pub const HASH_4CC_LUT_VA: u32 = 0x6f96_4420;
/// `HASHKEY_4CC::Hash` 16 项 LUT 精确真字节表（E-0257 增补七 §一）。
pub const HASH_4CC_LUT: [u32; 16] = [
    0x98aa_3d0c,
    0xf67b_ca9e,
    0xc46c_a84c,
    0x2ac9_d845,
    0x9a1c_f1dd,
    0x6450_148e,
    0x8516_213d,
    0xc088_2bbf,
    0xf10c_2a9c,
    0x9d7c_f013,
    0xcd84_5f5e,
    0x1d4b_d837,
    0x1055_f69a,
    0xa6a8_7dcd,
    0x312d_8d9e,
    0x645a_1cec,
];
/// `UnitUIDef` 128 槽哈希缓存表基址（RTTI `TAllocatorHashTable<UnitUIDef, HASHKEY_4CC, 128>`）。
pub const UNIT_UI_DEF_TABLE_BASE: u32 = 0x6fbe_6114;
pub const UNIT_UI_DEF_BUCKETS: usize = 128;
pub const UNIT_UI_DEF_VT: u32 = 0x6f98_94ec;
pub const FN_UNIT_UI_DEF_ALLOC: u32 = 0x6f32_d970;
/// `AbilityUIDef` 32 槽哈希缓存表基址（RTTI `TAllocatorHashTable<AbilityUIDef, HASHKEY_4CC, 32>`）。
pub const ABILITY_UI_DEF_TABLE_BASE: u32 = 0x6fbe_613c;
pub const ABILITY_UI_DEF_BUCKETS: usize = 32;
pub const ABILITY_UI_DEF_VT: u32 = 0x6f98_9514;
pub const FN_ABILITY_UI_DEF_ALLOC: u32 = 0x6f32_d330;
/// 外层辅助函数字段选择语境串："rangeMissileArc"（0x6f98aa00；增补七勘正一：不传入 `6f327020` 哈希核）。
pub const NAME_RANGE_MISSILE_ARC: u32 = 0x6f98_aa00;
/// 外层辅助函数字段选择语境串："rangeMissileSpeed"（0x6f98aa10；不传入 `6f327020` 哈希核）。
pub const NAME_RANGE_MISSILE_SPEED: u32 = 0x6f98_aa10;
/// 外层辅助函数字段选择语境串："rangeMissileHoming"（0x6f98aa24；不传入 `6f327020` 哈希核）。
pub const NAME_RANGE_MISSILE_HOMING: u32 = 0x6f98_aa24;
/// speed 缺省臂读数地址（`[0x6fbe617c]` 运行期值——arc 缺省=`[0x6fbb81d4]`，由
/// 尾部输入既有 `dat_6fbb81d4` 域承载）。
pub const DAT_6FBE617C: u32 = 0x6f_be_617c;
/// 四槽+发布体的 RET n 序（公共尾调用序 2d0→2cc→2c4→2c8→publish）。
pub const TAIL_RET_N_SEQUENCE: [u32; 5] = [0, 0, 4, 4, 0x18];

// ===== A7-1：FUN_6f17a710 精确位级 4CC 哈希与 UnitUIDef/AbilityUIDef 双缓存表 =====

/// `FUN_6f17a710`（`HASHKEY_4CC::Hash`，31 条指令）精确位级实现。
///
/// 仅消费 `u32` 4CC 键（按低字节逐次右移 8 位直至 `ebx == 0`），查 16 项 LUT [`HASH_4CC_LUT`]；
/// `key == 0` 直接返回初值 `0x7fed_7fed`。
pub fn hash_4cc(key: u32) -> u32 {
    let mut ebx = key;
    let mut esi = 0x7fed_7fed_u32;
    let mut edi = 0xeeee_eeee_u32;
    while ebx != 0 {
        let edx = ebx & 0xff;
        esi = esi.wrapping_add(edi);
        ebx >>= 8;
        let hi = (edx >> 4) as usize;
        let lo = (edx & 0xf) as usize;
        let diff = HASH_4CC_LUT[hi].wrapping_sub(HASH_4CC_LUT[lo]);
        esi ^= diff;
        let ecx = edi.wrapping_shl(5).wrapping_add(edx).wrapping_add(edi);
        edi = esi.wrapping_add(3).wrapping_add(ecx);
    }
    esi
}

/// 缓存节点（对应引擎 `[+4]=hash`、`[+0x18]=key_4cc` 与数据载荷）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FourccCacheNode<T> {
    pub hash: u32,
    pub key_4cc: u32,
    pub value: T,
}

/// 4CC 桶哈希缓存表（`TAllocatorHashTable<T, HASHKEY_4CC, BUCKETS>` 模型；仅以 `u32` 4CC 为键，
/// 不接收或消费任何 `EDX` 字符串参数）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FourccUiDefCache<T, const BUCKETS: usize> {
    buckets: Vec<Vec<FourccCacheNode<T>>>,
    lazy_init_count: u32,
}

impl<T, const BUCKETS: usize> Default for FourccUiDefCache<T, BUCKETS> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, const BUCKETS: usize> FourccUiDefCache<T, BUCKETS> {
    pub fn new() -> Self {
        assert!(
            BUCKETS.is_power_of_two(),
            "TAllocatorHashTable bucket count must be power of two"
        );
        let mut buckets = Vec::with_capacity(BUCKETS);
        for _ in 0..BUCKETS {
            buckets.push(Vec::new());
        }
        Self {
            buckets,
            lazy_init_count: 0,
        }
    }

    /// 桶索引：`hash_4cc(key_4cc) & (BUCKETS - 1)`。
    pub fn bucket_index(key_4cc: u32) -> usize {
        (hash_4cc(key_4cc) as usize) & (BUCKETS - 1)
    }

    /// 只读查找（不触发惰建）。
    pub fn get(&self, key_4cc: u32) -> Option<&T> {
        let h = hash_4cc(key_4cc);
        let idx = (h as usize) & (BUCKETS - 1);
        self.buckets[idx]
            .iter()
            .find(|n| n.hash == h && n.key_4cc == key_4cc)
            .map(|n| &n.value)
    }

    /// 查找或惰建（对齐 `FUN_6f327020` / `FUN_6f322c30`：命中直返，未命中分配节点并调 `init(key_4cc)`）。
    /// 返回 `(&T, lazy_inited)`；仅消费 `key_4cc: u32`。
    pub fn lookup_or_init(&mut self, key_4cc: u32, init: impl FnOnce(u32) -> T) -> (&T, bool) {
        let h = hash_4cc(key_4cc);
        let idx = (h as usize) & (BUCKETS - 1);
        if let Some(pos) = self.buckets[idx]
            .iter()
            .position(|n| n.hash == h && n.key_4cc == key_4cc)
        {
            return (&self.buckets[idx][pos].value, false);
        }
        let value = init(key_4cc);
        self.lazy_init_count += 1;
        self.buckets[idx].push(FourccCacheNode {
            hash: h,
            key_4cc,
            value,
        });
        let last = self.buckets[idx].len() - 1;
        (&self.buckets[idx][last].value, true)
    }

    /// 惰建调用次数（审计锚）。
    pub fn lazy_init_count(&self) -> u32 {
        self.lazy_init_count
    }

    /// 桶数常量（`UnitUIDef=128` / `AbilityUIDef=32`）。
    pub const fn bucket_count(&self) -> usize {
        BUCKETS
    }
}

/// `UnitUIDef` 128 槽哈希缓存（`0x6fbe6114` / `FUN_6f327020`）。
pub type UnitUIDefCache<T> = FourccUiDefCache<T, UNIT_UI_DEF_BUCKETS>;
/// `AbilityUIDef` 32 槽哈希缓存（`0x6fbe613c` / `FUN_6f322c30`）。
pub type AbilityUIDefCache<T> = FourccUiDefCache<T, ABILITY_UI_DEF_BUCKETS>;

// ===== 查表面 =====

/// 一张 rangeMissile 表面（`6f327020(key_4cc)` 查表产物+count/数组两域；增补七勘正一：
/// `6f327020` 仅以 4CC 为键、不读 `EDX` 名串；count/数组偏移逐字段不同：Homing +0x78/+0x7c、
/// Arc +0x6c/+0x70、Speed +0x60/+0x64；测试域数组上界 4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PlayDataMissileFace {
    /// `6f327020(key_4cc)` 返值（0=查表落空/惰建失败——两零路径行为同形）。
    pub entry: u32,
    /// 表项 count 域现值。
    pub count: u32,
    /// 表项数组域现值（idx 升序）。
    pub array: [u32; 4],
}

/// 无符号夹取索引（asm `DEC ECX; CMP ECX,ESI; CMOVC`——CMOVC=无符号小于才取
/// count−1）。
fn clamp_idx(idx: u32, count: u32) -> u32 {
    if count == 0 {
        return 0; // 调用方先门 count==0，此处仅防御。
    }
    idx.min(count - 1)
}

/// vt+0x2d0（FUN_6f47b870，3 指令全闭）：返 `[能力+0x2b8]` 索引的武器记录
/// attacktype `[能力+0xe8+idx*4]`（事实B 拷贝表 +0xe8+i*4←rec[0x12]）。
/// 裸 RET 零栈参；武器索引物理域 i∈{0,1}（带外=测试域外读 0 承载）。
pub fn tail_vt_2d0(attacktype_band_e8: &[u32; 2], weapon_idx: u32) -> u32 {
    attacktype_band_e8
        .get(weapon_idx as usize)
        .copied()
        .unwrap_or(0)
}

/// vt+0x2cc 内层（FUN_6f3256c0，RET 0——r1 幽灵栈参不清）：查表
/// "rangeMissileHoming"→`entry==0 ∨ count==0 → 0`；否则返
/// `array[min(idx, count−1)]`（0x6f3256d1..0x6f3256e1）。
pub fn missile_table_read_homing_6f3256c0(face: &PlayDataMissileFace, weapon_idx: u32) -> u32 {
    if face.entry == 0 || face.count == 0 {
        return 0; // 0x6f3256cd..0x6f3256d6 两零路径 → XOR EAX,EAX。
    }
    let idx = clamp_idx(weapon_idx, face.count);
    face.array.get(idx as usize).copied().unwrap_or(0)
}

/// vt+0x2c4 内层（FUN_6f325670，RET 0x4——清武器索引压栈）：查表
/// "rangeMissileArc"→`entry==0 ∨ count==0 → *out=缺省`；否则
/// `*out=array[min(idx, count−1)]`（0x6f325688..0x6f32569e）。返出参写入值。
pub fn missile_table_write_arc_6f325670(
    face: &PlayDataMissileFace,
    weapon_idx: u32,
    default_6fbb81d4: u32,
) -> u32 {
    if face.entry == 0 || face.count == 0 {
        return default_6fbb81d4; // 0x6f3256a7：MOV EAX,[0x6fbb81d4]; MOV [ESI],EAX。
    }
    let idx = clamp_idx(weapon_idx, face.count);
    face.array.get(idx as usize).copied().unwrap_or(0)
}

/// vt+0x2c8 内层（FUN_6f3256f0，RET 0x4）：同 6f325670 形，键
/// "rangeMissileSpeed"、count=[+0x60]/数组=[+0x64]、缺省=`[0x6fbe617c]`
/// （0x6f325727）。返出参写入值。
pub fn missile_table_write_speed_6f3256f0(
    face: &PlayDataMissileFace,
    weapon_idx: u32,
    default_6fbe617c: u32,
) -> u32 {
    if face.entry == 0 || face.count == 0 {
        return default_6fbe617c; // 0x6f325727：MOV EAX,[0x6fbe617c]。
    }
    let idx = clamp_idx(weapon_idx, face.count);
    face.array.get(idx as usize).copied().unwrap_or(0)
}

// ===== 公共尾四虚槽聚合面 =====

/// 四虚槽真算面（公共尾 FUN_6f3f6cc0 四连调的读点——槽族与发布体独立解析 owner）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TailVtSlotsFace {
    /// `[能力+0x2b8]` 武器索引（2d0 读带+三查表体共用）。
    pub weapon_idx_2b8: u32,
    /// 武器记录 attacktype 带 `[能力+0xe8+i*4]`（i∈{0,1}——2d0 返值 r1）。
    pub attacktype_band_e8: [u32; 2],
    /// `[槽 owner+0x30]`——三查表体共用的查表对象（6f327020 的 ECX 读点；
    /// 查表产物 entry 以三表面显式承载，本读数随 [`TailVtSlotsResult::lookup_ecx`]
    /// 回传供 journal/审计）。
    pub owner_field_30: u32,
    /// "rangeMissileHoming" 面（6f3256c0——count=[+0x78]/数组=[+0x7c]）。
    pub homing: PlayDataMissileFace,
    /// "rangeMissileArc" 面（6f325670——count=[+0x6c]/数组=[+0x70]）。
    pub arc: PlayDataMissileFace,
    /// "rangeMissileSpeed" 面（6f3256f0——count=[+0x60]/数组=[+0x64]）。
    pub speed: PlayDataMissileFace,
    /// `[0x6fbe617c]` 运行期值（speed 缺省臂；arc 缺省=DAT_6fbb81d4 由
    /// `EffectTailInputs::dat_6fbb81d4` 既有域承载）。
    pub dat_6fbe617c: u32,
}

/// 四虚槽聚合产出（公共尾压栈序 r1→r2→区₁/区₂→发布六参 {owner,owner,B1,A1,r2,r1}）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TailVtSlotsResult {
    /// 槽 owner（`[能力+0x30]`∨FUN_6f038ae0——独立于发布尾 p3 优先的 owner 解析）。
    pub slot_owner: u32,
    /// 6f327020 的 ECX（=[槽 owner+0x30] 显式读数回传）。
    pub lookup_ecx: u32,
    /// r1=vt+0x2d0 返值（attacktype；幽灵参——2cc 不清、驻发布体 param_6）。
    pub r1: u32,
    /// r2=vt+0x2cc 返值（rangeMissileHoming arr[]；驻发布体 param_5）。
    pub r2: u32,
    /// A1=vt+0x2c4 出参区写入值（rangeMissileArc arr[]/缺省；驻发布体 param_4）。
    pub a1: u32,
    /// B1=vt+0x2c8 出参区写入值（rangeMissileSpeed arr[]/缺省；驻发布体 param_3）。
    pub b1: u32,
}

/// 四虚槽聚合（公共尾 0x6f3f6cee..0x6f3f6d16 连调序真算）。槽族 owner 解析=
/// `[能力+0x30]`≠0 直取、否则 FUN_6f038ae0() 真算（R31 转录复用）——与发布尾
/// 的 owner 解析（p3 优先）相互独立。`default_arc_6fbb81d4`=arc 缺省臂运行期值
/// （与发布体共用的 `DAT_6fbb81d4` 同源——由调用方尾部输入域承载）。
pub fn tail_vt_slots(
    face: &TailVtSlotsFace,
    ability_owner_30: u32,
    fallback_038ae0: &OwnerFallback038ae0,
    default_arc_6fbb81d4: u32,
) -> TailVtSlotsResult {
    let slot_owner = if ability_owner_30 != 0 {
        ability_owner_30 // 0x6f47b4da TEST EAX,EAX; JNZ。
    } else {
        owner_fallback_038ae0(fallback_038ae0) // CALL 0x6f038ae0。
    };
    let r1 = tail_vt_2d0(&face.attacktype_band_e8, face.weapon_idx_2b8);
    let r2 = missile_table_read_homing_6f3256c0(&face.homing, face.weapon_idx_2b8);
    let a1 = missile_table_write_arc_6f325670(&face.arc, face.weapon_idx_2b8, default_arc_6fbb81d4);
    let b1 =
        missile_table_write_speed_6f3256f0(&face.speed, face.weapon_idx_2b8, face.dat_6fbe617c);
    TailVtSlotsResult {
        slot_owner,
        lookup_ecx: face.owner_field_30,
        r1,
        r2,
        a1,
        b1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn homing_table_three_states() {
        let f = |entry: u32, count: u32| PlayDataMissileFace {
            entry,
            count,
            array: [0x22, 0x33, 0x44, 0x55],
        };
        // entry=0 / count=0 → 0；正常 → arr[min(idx,count−1)]。
        assert_eq!(missile_table_read_homing_6f3256c0(&f(0, 2), 0), 0);
        assert_eq!(missile_table_read_homing_6f3256c0(&f(1, 0), 0), 0);
        assert_eq!(missile_table_read_homing_6f3256c0(&f(1, 2), 0), 0x22);
        assert_eq!(missile_table_read_homing_6f3256c0(&f(1, 2), 1), 0x33);
        // idx≥count−1 → 夹取末位（CMOVC 无符号）。
        assert_eq!(missile_table_read_homing_6f3256c0(&f(1, 2), 9), 0x33);
        assert_eq!(
            missile_table_read_homing_6f3256c0(&f(1, 2), u32::MAX),
            0x33,
            "idx 巨值夹取"
        );
    }

    #[test]
    fn write_tables_default_arms() {
        let arc = PlayDataMissileFace {
            entry: 0,
            count: 3,
            array: [1, 2, 3, 0],
        };
        assert_eq!(missile_table_write_arc_6f325670(&arc, 0, 0x77), 0x77);
        let speed = PlayDataMissileFace {
            entry: 5,
            count: 0,
            array: [9, 9, 9, 9],
        };
        assert_eq!(missile_table_write_speed_6f3256f0(&speed, 0, 0x88), 0x88);
        let ok = PlayDataMissileFace {
            entry: 5,
            count: 1,
            array: [0x2c8, 0, 0, 0],
        };
        assert_eq!(missile_table_write_speed_6f3256f0(&ok, 0, 0x88), 0x2c8);
        assert_eq!(
            missile_table_write_speed_6f3256f0(&ok, 5, 0x88),
            0x2c8,
            "夹取"
        );
    }

    #[test]
    fn attacktype_direct_read() {
        // 0x6f47b870：MOV EAX,[ECX+0x2b8]; MOV EAX,[ECX+EAX*4+0xe8]; RET。
        assert_eq!(tail_vt_2d0(&[0x11, 0x99], 0), 0x11);
        assert_eq!(tail_vt_2d0(&[0x11, 0x99], 1), 0x99);
    }
}
