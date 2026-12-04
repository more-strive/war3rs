// ===== E-0257 增补三/四消费（2026-11-23 R27：效果装配族+公共尾+发布体+到期发射体） =====
//
// raw（库内只有伪码、无 asm）：e0257h #5=FUN_6f3f8930、#6=FUN_6f3f6a50、#0=
// FUN_6f4eded0；e0257i #0=FUN_6f3f6cc0、#2..#6=前缀五体；e0257j #4=
// FUN_6f3ff2e0；Execute case 臂=`evidence/parsers/_dump/e0257-atk/6f476f80.txt`
// L144..L391。契约 G7..G10 见任务档
// `.zcode/plans/battle-r27-attack-consume-20261123.md`。
//
// 红线：体不在库被调（6f3fac30/6f322c30/6f68edf0/6f66ed10/6f8826f0/6f4df530/
// 6f669be0/6f052b50 及四虚槽/发布体目标体）以读数显式供给、按地址命名，不发明
// 域语义；域语义未证=偏移承载不发明名字；DAT_6fbb81d4/81d8 等运行期值显式供给。
//
// R29（2026-11-24，增补五消费）：公共尾 FUN_6f3f6cc0 asm 在库（e0257k #2）——四虚槽
// 连调形与发布尾调实参按 asm 改正（见 [`effect_tail`]）。
//
// R31（2026-11-25，e0257k #4..#8 消费）：基体 B′ FUN_6f3f6a00、串句柄解析
// FUN_6f3f88b0、记录表取条目 FUN_6f3fa750、坐标合成 FUN_6f66edb0（软浮点加
// 6f0529d0=e0250-d1 dump 真算）、owner 回退 FUN_6f038ae0（+句柄解析 6f037350
// =e0211r #8）五体转录——结构化未支持面收窄至 owner 面缺省一项。

/// 效果对象域写（偏移承载；`value`=原始位型；序=引擎写序）。
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectFieldWrite {
    pub offset: u32,
    pub value: u32,
}

/// 装配调用序行（引擎调用序 journal 面；虚槽/无体被调只记调用形状）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectAssemblyCall {
    /// 基体 B：`target vt+0xb8(&vec)`（EAX 返值被丢弃）。
    TargetVtB8,
    /// 基体 B：向量初始化 FUN_6f03b720→FUN_6f03d790（产物 x',y',DAT_6fbb81d4）。
    VecInit { vec: [u32; 3] },
    /// 公共尾 owner 回退 FUN_6f038ae0()（R31 转录=e0257k #8+e0211r #8 真算）。
    OwnerFallback,
    /// 公共尾 FUN_6f3f88b0(能力, 0)（param_2==0 臂；R31 转录=e0257k #5——返值
    /// 即发布体 EDX 串句柄，0x6f3f6ce4..0x6f3f6cec）。
    TailF3f88b0 { art: u32 },
    /// FUN_6f3fa750(能力, [能力+0x50]) 记录表取条目（R31 转录=e0257k #6；基体
    /// B/B′ 与 case6/7 前缀三消费站同源）。
    RecordEntry3fa750 { idx: u32, entry: u32 },
    /// [能力+0x54]==0 时的惰建 FUN_6f68edf0([能力+0x34], 0)（体不在库——读数
    /// 显式 `AbilityRecordFace::lazy_table`，0x6f3fa764..0x6f3fa76e）。
    LazyTable6f68edf0 { out: u32 },
    /// 公共尾能力虚槽 vt+0x2d0()（ECX=能力；返值 r1=attacktype 真算=下一槽栈参，
    /// 0x6f3f6cf2——R33 真算 [`attack_tail_slots::tail_vt_2d0`]）。
    TailVt2d0 { out: u32 },
    /// 公共尾能力虚槽 vt+0x2cc(this, r1)（返值 r2=rangeMissileHoming arr[] 真算，
    /// 0x6f3f6cfd/0x6f3f6d03——r1 幽灵栈参不清、驻发布体 param_6）。
    TailVt2cc { arg: u32, out: u32 },
    /// 公共尾能力虚槽 vt+0x2c4(this, &区₁)（区₁首字被 Arc 写入值覆写——`PUSH ECX;
    /// PUSH ESP`，0x6f3f6d06..0x6f3f6d0a；`out`=写回值 A1 真算=`missile_table_write_arc`）。
    TailVt2c4 { out: u32 },
    /// 公共尾能力虚槽 vt+0x2c8(this, &区₂)（`PUSH ECX; PUSH ESP`，0x6f3f6d12..
    /// 0x6f3f6d16；`out`=写回值 B1 真算=`missile_table_write_speed`，驻发布体 param_3）。
    TailVt2c8 { out: u32 },
    /// 发布体首动作 FUN_6f051310(EDX)：引用计数串赋值 `[this+8]`。
    PublishStringAssign { source: u32 },
    /// 发布体 owner `vt+0xb8()`→位置提供者。
    PublishOwnerVtB8,
    /// 发布体位置提供者 `vt+0x1c(&out)` 写回 float。
    PublishPosVt1c,
    /// 发布体 FUN_6f66edb0(&out) 坐标 vec3（R31 转录=e0257k #7——三分量软浮点加
    /// 6f0529d0 真算，读数显式 [`PublishCoordsInputs`]）。
    PublishCoords,
    /// 发布体缩放链 FUN_6f6a0ad0→FUN_6f185a40（=vt+0x44 转发壳）。
    PublishScale,
    /// 发布体 owner `vt+0xec()`。
    PublishOwnerVtEc,
}

/// 装配路径（Execute case 臂→per-case 前缀→基体）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectAssemblyPath {
    /// case 2：直调基体 A FUN_6f3f8930。
    Case2BaseA,
    /// case 5：直通壳 FUN_6f3f8790→基体 A。
    Case5Thunk8790,
    /// case 6：前缀 FUN_6f3f86f0（`+0x80←1`）→基体 A。
    Case6Prefix86f0,
    /// case 7：前缀 FUN_6f3f8740（`+0x80←DAT_6fbb81d4`）→基体 A。
    Case7Prefix8740,
    /// case 3：`[this+0x20]&0x200==0`→直调基体 B FUN_6f3f6a50。
    Case3BaseB,
    /// case 3：0x200 位置位→基体 B′ FUN_6f3f6a00（R31 转录）。
    Case3BaseBPrime6a00,
    /// case 8：0x200 位清→三零前缀 FUN_6f3f6750→基体 B。
    Case8Prefix6750,
    /// case 8：0x200 位置位→三零前缀 FUN_6f3f6720→基体 B′（R31 转录）。
    Case8Prefix6720BaseBPrime6a00,
}

impl EffectAssemblyPath {
    /// 武器类型→路径（非效果 case=None）。
    pub fn for_weapon(wtype: i32, ability_flag_0x200: bool) -> Option<Self> {
        match (wtype, ability_flag_0x200) {
            (2, _) => Some(Self::Case2BaseA),
            (5, _) => Some(Self::Case5Thunk8790),
            (6, _) => Some(Self::Case6Prefix86f0),
            (7, _) => Some(Self::Case7Prefix8740),
            (3, false) => Some(Self::Case3BaseB),
            (3, true) => Some(Self::Case3BaseBPrime6a00),
            (8, false) => Some(Self::Case8Prefix6750),
            (8, true) => Some(Self::Case8Prefix6720BaseBPrime6a00),
            _ => None,
        }
    }
}

/// 装配未支持面（输入缺省——结构化拒，不静默；R31 后仅此一项：五体已转录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectAssemblyUnsupported {
    /// owner 解析非空但 owner 面未供给（发布体 owner 虚调读数）。
    PublishOwnerFaceMissing,
}

/// 效果对象装配累积（写序+调用序）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EffectObjectAssembly {
    pub writes: Vec<EffectFieldWrite>,
    pub calls: Vec<EffectAssemblyCall>,
}

impl EffectObjectAssembly {
    pub(super) fn store(&mut self, offset: u32, value: u32) {
        self.writes.push(EffectFieldWrite { offset, value });
    }

    /// 末次写入值（未写=None）。
    pub fn last_write(&self, offset: u32) -> Option<u32> {
        self.writes
            .iter()
            .rev()
            .find(|w| w.offset == offset)
            .map(|w| w.value)
    }
}

/// 效果装配输入（Execute case 2/3/5/6/7/8 臂实参面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectAssemblyInputs {
    /// this+0x20&0x200（case 3/8 基体 B↔B′ 分流）。
    pub ability_flag_0x200: bool,
    /// Execute param_1（目标）。
    pub target: u32,
    /// 向量初始化产物 FUN_6f03b720→FUN_6f03d790=(x',y',z')（基体 B；内部读数
    /// 不可见=显式）。
    pub vec_init: [u32; 3],
    /// 能力记录表面（FUN_6f3fa750 真算——R31 转录；基体 B/B′ 与 case6/7 前缀
    /// 三消费站同源 `[能力+0x50]`）。
    pub ability_records: AbilityRecordFace,
    /// local_48=FUN_6f3246d0() 返值（基体 param_3/param_4→公共尾 param_2；0
    /// 时公共尾走 FUN_6f3f88b0 默认串臂——R31 真算）。
    pub local_48: u32,
    /// case 3/8 `&param_1` 现值（FUN_6f475ca0()!=0→DAT_6fbb81d4，否则 0；→
    /// `[obj+0x78]`——基体 B 的 `*p` 与 B′ 的 `*p4` 同源）。
    pub param_1_value: u32,
    /// B′ 前两坐标 `*p2/*p3`（Execute 栈局部=&local_20/&param_3——外部源
    /// FUN_6f67ef60() 返值对象的 +0x38/+0x40 两域；体不在库=读数显式）。
    pub b_prime_source_67ef60: [u32; 2],
    pub tail: EffectTailInputs,
}

impl Default for EffectAssemblyInputs {
    /// 全零面（0x200 位清；记录表面全零→三消费站取 0）。
    fn default() -> Self {
        EffectAssemblyInputs {
            ability_flag_0x200: false,
            target: 0,
            vec_init: [0; 3],
            ability_records: AbilityRecordFace::default(),
            local_48: 0,
            param_1_value: 0,
            b_prime_source_67ef60: [0; 2],
            tail: EffectTailInputs::default(),
        }
    }
}

/// 效果装配报告。
#[derive(Debug, Clone, PartialEq)]
pub struct EffectAssemblyReport {
    pub path: EffectAssemblyPath,
    pub writes: Vec<EffectFieldWrite>,
    pub calls: Vec<EffectAssemblyCall>,
    /// 公共尾 owner 解析（未达公共尾=None）。
    pub owner: Option<EffectTailResult>,
    /// 未支持面（None=全链落定）。
    pub unsupported: Option<EffectAssemblyUnsupported>,
}

/// 基体 A（FUN_6f3f8930：`[0x6c]=p2,[0x70]=D,[0x74]=D,[0x78]=0`→尾(p3,p4)）。
fn effect_base_a(
    p2: u32,
    p3: u32,
    p4: u32,
    i: &EffectAssemblyInputs,
    out: &mut EffectObjectAssembly,
) -> (EffectTailResult, Option<EffectAssemblyUnsupported>) {
    out.store(0x6c, p2);
    out.store(0x70, i.tail.dat_6fbb81d4);
    out.store(0x74, i.tail.dat_6fbb81d4);
    out.store(0x78, 0);
    effect_tail(p3, p4, &i.tail, out)
}

/// 基体 B（FUN_6f3f6a50：`target vt+0xb8(&vec)`→向量初始化→`[0x6c]=target,
/// [0x7c]=f3fa750([this+0x50]),[0x70]=x',[0x74]=y',[0x78]=*p`→尾(p4,p5)）。
fn effect_base_b(
    target: u32,
    p_p: u32,
    p4: u32,
    p5: u32,
    i: &EffectAssemblyInputs,
    out: &mut EffectObjectAssembly,
) -> (EffectTailResult, Option<EffectAssemblyUnsupported>) {
    out.calls.push(EffectAssemblyCall::TargetVtB8);
    out.calls
        .push(EffectAssemblyCall::VecInit { vec: i.vec_init });
    let (entry, mut calls) = record_entry_3fa750(&i.ability_records);
    out.calls.append(&mut calls);
    out.store(0x6c, target);
    out.store(0x7c, entry);
    out.store(0x70, i.vec_init[0]);
    out.store(0x74, i.vec_init[1]);
    out.store(0x78, p_p);
    effect_tail(p4, p5, &i.tail, out)
}

/// 基体 B′（FUN_6f3f6a00——R31 转录，e0257k #4 asm 逐句：`[obj+0x6c]=0`(6a0a)
/// →CALL 6f3fa750(ECX=能力, [能力+0x50])(6a11..14)→`[obj+0x7c]=EAX`(6a1c)→
/// `[obj+0x70]=*p2/[0x74]=*p3/[0x78]=*p4` 三指针解引用写坐标（6a21..3a，无空检
/// ——Execute 站三坐标=FUN_6f67ef60()+0x38/+0x40+`&param_1` 现值）→CALL
/// 6f3f6cc0(ECX=EDI=能力, 栈=obj,p5,p6)(6a3d)）。
fn effect_base_b_prime(
    i: &EffectAssemblyInputs,
    out: &mut EffectObjectAssembly,
) -> (EffectTailResult, Option<EffectAssemblyUnsupported>) {
    out.store(0x6c, 0);
    let (entry, mut calls) = record_entry_3fa750(&i.ability_records);
    out.calls.append(&mut calls);
    out.store(0x7c, entry);
    out.store(0x70, i.b_prime_source_67ef60[0]);
    out.store(0x74, i.b_prime_source_67ef60[1]);
    out.store(0x78, i.param_1_value);
    effect_tail(i.local_48, 0, &i.tail, out)
}

/// 效果装配族（Execute case 2/3/5/6/7/8 臂：per-case 前缀→基体→公共尾→发布体
/// ——逐句转录；dump 6f476f80 L144..L391）。
///
/// case 2 `A(obj,target,local_48,0)`；case 5 经直通壳同形；case 6 前缀
/// `+0x7c=f3fa750,[+0x80]=1,+0x84/+0x88=D`→A；case 7 前缀同但 `+0x80=D`→A；
/// case 3 `B(obj,target,&param_1,local_48,0)`／0x200 位置位→B′（R31 转录）；
/// case 8 三零前缀 `+0x94..+0x9c=D`→B／0x200 位置位→三零前缀 FUN_6f3f6720→B′。
pub fn assemble_effect(wtype: i32, i: &EffectAssemblyInputs) -> EffectAssemblyReport {
    let path = EffectAssemblyPath::for_weapon(wtype, i.ability_flag_0x200)
        .expect("effect case weapon type");
    let mut out = EffectObjectAssembly::default();
    let (owner, unsupported): (Option<EffectTailResult>, Option<EffectAssemblyUnsupported>) =
        match path {
            EffectAssemblyPath::Case3BaseBPrime6a00 => {
                let (reached, stopped) = effect_base_b_prime(i, &mut out);
                (Some(reached), stopped)
            }
            EffectAssemblyPath::Case8Prefix6720BaseBPrime6a00 => {
                // FUN_6f3f6720：三零元已写→FUN_6f3f6a00。
                for offset in [0x94u32, 0x98, 0x9c] {
                    out.store(offset, i.tail.dat_6fbb81d4);
                }
                let (reached, stopped) = effect_base_b_prime(i, &mut out);
                (Some(reached), stopped)
            }
            base_a @ (EffectAssemblyPath::Case2BaseA
            | EffectAssemblyPath::Case5Thunk8790
            | EffectAssemblyPath::Case6Prefix86f0
            | EffectAssemblyPath::Case7Prefix8740) => {
                // case 5=FUN_6f3f8790 纯转发（零域写）；case 6/7=per-case 前缀。
                match base_a {
                    EffectAssemblyPath::Case6Prefix86f0 => {
                        // FUN_6f3f86f0：`[p1+0x7c]=f3fa750,[p1+0x80]=1,
                        // [p1+0x84]=D,[p1+0x88]=D`。
                        let (entry, mut calls) = record_entry_3fa750(&i.ability_records);
                        out.calls.append(&mut calls);
                        out.store(0x7c, entry);
                        out.store(0x80, 1);
                        out.store(0x84, i.tail.dat_6fbb81d4);
                        out.store(0x88, i.tail.dat_6fbb81d4);
                    }
                    EffectAssemblyPath::Case7Prefix8740 => {
                        // FUN_6f3f8740：同 case 6 头但 `+0x80/+0x84/+0x88=D`。
                        let (entry, mut calls) = record_entry_3fa750(&i.ability_records);
                        out.calls.append(&mut calls);
                        out.store(0x7c, entry);
                        out.store(0x80, i.tail.dat_6fbb81d4);
                        out.store(0x84, i.tail.dat_6fbb81d4);
                        out.store(0x88, i.tail.dat_6fbb81d4);
                    }
                    _ => {}
                }
                // FUN_6f3f8930(obj,target,local_48,0)。
                let (reached, stopped) = effect_base_a(i.target, i.local_48, 0, i, &mut out);
                (Some(reached), stopped)
            }
            base_b @ (EffectAssemblyPath::Case3BaseB | EffectAssemblyPath::Case8Prefix6750) => {
                if matches!(base_b, EffectAssemblyPath::Case8Prefix6750) {
                    // FUN_6f3f6750：`[p1+0x94..0x9c]=D×3`→基体 B（实参透传）。
                    for offset in [0x94u32, 0x98, 0x9c] {
                        out.store(offset, i.tail.dat_6fbb81d4);
                    }
                }
                // FUN_6f3f6a50(obj,target,&param_1,local_48,0)。
                let (reached, stopped) =
                    effect_base_b(i.target, i.param_1_value, i.local_48, 0, i, &mut out);
                (Some(reached), stopped)
            }
        };
    EffectAssemblyReport {
        path,
        writes: out.writes,
        calls: out.calls,
        owner,
        unsupported,
    }
}
