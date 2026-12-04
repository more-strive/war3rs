// ===== R31 五体转录（e0257k #4..#8 + e0211r #8 + e0250-d1 dump） =====

use super::*;

/// 记录表条目面（FUN_6f3fa750 输入；ECX=能力、栈参 idx、RET 4——asm 逐句）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AbilityRecordFace {
    /// [ability+0x50]（记录索引——基体 B/B′ 与 case6/7 前缀三消费站同源）。
    pub idx_50: u32,
    /// [ability+0x54] 缓存现值（0→惰建，0x6f3fa75e..62）。
    pub cache_54: u32,
    /// 惰建 FUN_6f68edf0([ability+0x34], 0) 返值（体不在库——读数显式；
    /// 0x6f3fa764..6e 存回 [ability+0x54]）。
    pub lazy_table: u32,
    /// 表域 [table+0x2c]（0x6f3fa778..7c 门）。
    pub t_2c: u32,
    /// 表域 [table+0x50]（记录数上界——idx 无符号小于才过，0x6f3fa77e..81）。
    pub t_50: u32,
    /// [[table+0x54]+i*0x68] 条目数组（步长 0x68 与 E-0257 事实B 武器记录带
    /// 同值——测试域上界 4）。
    pub entries: [u32; 4],
}

/// FUN_6f3fa750 记录表取条目（0x6f3fa750..0x6f3fa797）：idx<0（有符号）→0；
/// [能力+0x54]==0→惰建存回；表空/[表+0x2c]==0/[表+0x50]<=idx（无符号）→0；
/// 否则返 `[[表+0x54]+idx*0x68]`。返回 (条目, journal 调用行)。
pub fn record_entry_3fa750(face: &AbilityRecordFace) -> (u32, Vec<EffectAssemblyCall>) {
    let mut calls = Vec::new();
    let idx = face.idx_50 as i32;
    if idx < 0 {
        return (0, calls); // 0x6f3fa75c JS。
    }
    let table = if face.cache_54 == 0 {
        calls.push(EffectAssemblyCall::LazyTable6f68edf0 {
            out: face.lazy_table,
        });
        face.lazy_table
    } else {
        face.cache_54
    };
    if table == 0 || face.t_2c == 0 || (idx as u32) >= face.t_50 {
        return (0, calls); // 0x6f3fa776/7c/781 三门。
    }
    let entry = face.entries.get(idx as usize).copied().unwrap_or(0);
    calls.push(EffectAssemblyCall::RecordEntry3fa750 {
        idx: face.idx_50,
        entry,
    });
    (entry, calls)
}

/// 单张弹道艺术表（[表+0xec]=count、[[表+0xf0]+i*4]=数组——测试域上界 4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MissileArtTable {
    pub count_ec: u32,
    pub arts: [u32; 4],
}

/// 默认弹道艺术串面（FUN_6f3f88b0 输入；ECX=能力、栈参 idx、RET 4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MissileArtFace {
    /// FUN_6f3fac30(能力) 返值（主路表；体不在库——读数显式，0x6f3f88b7）。
    pub t_6f3fac30: u32,
    /// FUN_6f322c30([能力+0x34], 0x6f995f2c="CAbility::GetMissileArt") 返值
    /// （主路 0 时的回退表；体不在库——读数显式，0x6f3f88c2..ce）。
    pub t_6f322c30: u32,
    /// 主路表面（t_6f3fac30≠0 时用）。
    pub primary: MissileArtTable,
    /// 回退表面（t_6f3fac30==0 时用）。
    pub fallback: MissileArtTable,
}

/// FUN_6f3f88b0 默认弹道艺术串（0x6f3f88b0..0x6f3f88f2）：主路 0→回退；
/// count=[表+0xec]==0→0；否则 `idx=min(idx,count-1)`（无符号夹取，CMOVC
/// 0x6f3f88e5）→返 `[[表+0xf0]+idx*4]`。
pub fn missile_art_6f3f88b0(face: &MissileArtFace, idx: u32) -> u32 {
    let (count, arts) = if face.t_6f3fac30 != 0 {
        (face.primary.count_ec, &face.primary.arts)
    } else {
        (face.fallback.count_ec, &face.fallback.arts)
    };
    if count == 0 {
        return 0; // 0x6f3f88d7..db。
    }
    let clamped = idx.min(count - 1);
    arts.get(clamped as usize).copied().unwrap_or(0)
}

/// 句柄表槽（步 8：`[i]`=-2 有效、`[i+4]`=对象；`[obj+0x18]`=校验域）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HandleSlot {
    pub tag: u32,
    pub obj_18: u32,
    pub obj: u32,
}

/// 句柄解析表面（FUN_6f037350——引擎级共用原语 xrefs 3048 站；全局
/// [0x6fbe40a8] 读数显式；主/副条目数组测试域上界 4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HandleResolveFace {
    /// [table+0x1c]（主界——handle 无符号小于才查）。
    pub bound_1c: u32,
    /// [table+0xc] 主条目数组。
    pub main_slots: [HandleSlot; 4],
    /// [table+0x3c]（副界——handle bit31 置位时，索引=handle&0x7fffffff）。
    pub bound_3c: u32,
    /// [table+0x2c] 副条目数组。
    pub alt_slots: [HandleSlot; 4],
}

/// FUN_6f037350 句柄解析（0x6f037350..0x6f037bd，e0211r #8 asm 逐句——ev-r2h
/// #7 同文复核）：bit31 清→主表（界 [表+0x1c]、数组 [表+0xc]）；置→副表
/// （handle&0x7fffffff，界 [表+0x3c]、数组 [表+0x2c]）；界外或条目≠-2→0；
/// 否则取 `[数组+idx*8+4]` 对象，`[obj+0x18]==check`（CMOVZ）才返对象。
pub fn resolve_6f037350(face: &HandleResolveFace, handle: u32, check: u32) -> u32 {
    let (bound, slots, idx) = if handle & 0x8000_0000 == 0 {
        (face.bound_1c, &face.main_slots, handle)
    } else {
        (face.bound_3c, &face.alt_slots, handle & 0x7fff_ffff)
    };
    if idx >= bound {
        return 0; // 0x6f037364..67 / 0x6f037380..83（JNC/JBE 界门）。
    }
    let slot = match slots.get(idx as usize) {
        Some(s) => s,
        None => return 0,
    };
    if slot.tag != 0xffff_fffe {
        return 0; // 0x6f03736c..70（==−2 才走提取）。
    }
    if slot.obj_18 != check {
        return 0; // 0x6f0373a3/3b6 CMOVZ。
    }
    slot.obj
}

/// 6f037350 命中对象的域面（None=解析必返 0——域读数不被消费）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OwnerFallbackObjFace {
    /// [obj+0xc]（fourCC 类型——须 0x2b61676c "lga+"）。
    pub type_c: u32,
    /// [obj+0x30]（内层对象指针）。
    pub field_30: u32,
    /// [[obj+0x30]+0x20]（非 0→返 0）。
    pub f30_20: u32,
    /// [[obj+0x30]+0x54]（终值）。
    pub f30_54: u32,
}

/// owner 回退面（FUN_6f038ae0 输入；ECX=能力、零栈参、裸 RET）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OwnerFallback038ae0 {
    /// [ability+0xc]（→6f037350 的 ECX handle）。
    pub handle_c: u32,
    /// [ability+0x10]（→6f037350 的 EDX 校验值）。
    pub check_10: u32,
    /// 全局句柄表面（[0x6fbe40a8] 读数）。
    pub resolve: HandleResolveFace,
    /// 命中对象域面。
    pub resolved: Option<OwnerFallbackObjFace>,
}

/// FUN_6f038ae0 owner 回退原语（0x6f038ae0..0x6f038b10 asm 逐句）：
/// `EDX=[能力+0x10]、ECX=[能力+0xc]→6f037350`→对象 0 或 `[obj+0xc]!=
/// 0x2b61676c`→0（asm 对 EAX=0 的 `[+0x30]` 为未防护读——按登记判读以返 0
/// 承载，见 e0257.md 增补五 §三.5）→`[obj+0x30]` 0→0→`[+0x20]!=0`→0→返
/// `[+0x54]`。
pub fn owner_fallback_038ae0(i: &OwnerFallback038ae0) -> u32 {
    let obj = resolve_6f037350(&i.resolve, i.handle_c, i.check_10);
    let face = match (obj, &i.resolved) {
        (0, _) | (_, None) => return 0,
        (_, Some(f)) => f,
    };
    if face.type_c != 0x2b61_676c {
        return 0; // 0x6f038af3..fa CMOVZ。
    }
    if face.field_30 == 0 || face.f30_20 != 0 {
        return 0; // 0x6f038b00..08。
    }
    face.f30_54
}
