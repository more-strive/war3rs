//! 效果发布体（FUN_6f3ff2e0）的坐标合成/发布与公共尾（FUN_6f3f6cc0）。

use super::*;

/// 发布体坐标合成输入（FUN_6f66edb0 的无体被调读数——显式供给；体本身
/// R31 转录，三分量软浮点加真算）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PublishCoordsInputs {
    /// FUN_6f66ed10(owner, &base) 写出的基准（体不在库——读数显式；只被
    /// 6f4df530 消费，0x6f3f66edb9..c4）。
    pub base_6f66ed10: [u32; 3],
    /// owner `vt+0xb8()`→位置提供者 `vt+0x1c(&h)` 写回的 h 位型（虚槽读数；
    /// 0x6f66edd9..e9——与发布体自己的 vt+0x1c float 出参为两次独立调用）。
    pub h_vt1c: u32,
    /// FUN_6f8826f0(&t, &h, &v, 1) 写出（体不在库——读数显式，0x6f66edec..fd）。
    pub t_6f8826f0: [u32; 3],
    /// FUN_6f4df530(&v, &base, &t) 返值 12B（体不在库——读数显式；
    /// 0x6f66ee00..07 返回后被 12 字节拷入基准位，即 soft_add 的基准侧）。
    pub r_6f4df530: [u32; 3],
    /// FUN_6f669be0(owner, &v, 1, -1, 0) 附件点三浮点位型（体不在库——读数
    /// 显式，0x6f66ee0e..27；体内 `param_2≠0→owner vt+0xe4(&v,p3,p4,0)` 返
    /// float10→out[2]——**vt+0xe4=附件高度查询槽**，R33 增补六余量面注记）。
    pub attach_6f669be0: [u32; 3],
    /// DAT_6fbb81d4 运行期值（位型；默认向量 {D, D, DAT_6fbb81d8} 的前两元）。
    pub dat_6fbb81d4: u32,
    /// DAT_6fbb81d8 运行期值（位型；默认向量第三元）。
    pub dat_6fbb81d8: u32,
}

/// FUN_6f66edb0 发布体坐标合成（0x6f66edb0..0x6f66ee75 asm 逐句）：
/// `6f66ed10(owner,&base)`→v={DAT_6fbb81d4, DAT_6fbb81d4, DAT_6fbb81d8}→
/// `owner vt+0xb8()`（位置提供器同槽 E-0250 事实B）→`provider vt+0x1c(&h)`→
/// `6f8826f0(&t,&h,&v,1)`→`6f4df530(&v,&base,&t)` 取 12B 拷入基准→
/// `6f669be0(owner,&v,1,-1,0)` 附件点→三分量 `6f0529d0` 软浮点加（基准+附件，
/// `softfloat::soft_add` 真算）写 out vec3。
pub fn coords_66edb0(i: &PublishCoordsInputs) -> [u32; 3] {
    let add = |a: u32, b: u32| soft_add(f32::from_bits(a), f32::from_bits(b)).to_bits();
    [
        add(i.r_6f4df530[0], i.attach_6f669be0[0]),
        add(i.r_6f4df530[1], i.attach_6f669be0[1]),
        add(i.r_6f4df530[2], i.attach_6f669be0[2]),
    ]
}

/// 发布体 owner 面（owner 非空时的虚调/无体读数——显式供给）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectPublishOwner {
    /// owner `vt+0xb8()`→位置提供者 `vt+0x1c(&out)` 写回的 float 位型。
    pub pos_vt1c_out: u32,
    /// FUN_6f66edb0(&out) 坐标 vec3 输入面（R31 转录——真算 [`coords_66edb0`]）。
    pub coords: PublishCoordsInputs,
    /// `[owner+0x280]` 字节（bit4=缩放链门）。
    pub byte_280: u8,
    /// 缩放链 `FUN_6f6a0ad0→FUN_6f185a40`（=vt+0x44 转发）float10→float。
    pub scale_vt44: f32,
    /// owner `vt+0xec()` 返值。
    pub vt_ec: u32,
}

/// 发布体输入（FUN_6f3ff2e0 的栈参+寄存器参——R33 六参对位后 param_3..6=四虚槽
/// 真算值 B1/A1/r2/r1，经 [`effect_tail`] 供给）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectPublishInputs {
    /// param_2 位型（→`[this+0x38]`；owner 非空时该栈槽复用作 vt+0x1c 输出缓冲、
    /// 覆写后值再入 `[this+0x0c]`——0x6f3ff355 `LEA ECX,[EBP+0xc]`）。
    pub p2: u32,
    /// param_3=B1（vt+0x2c8 出参区写入值——rangeMissileSpeed arr[]）→`[this+0x4c]`。
    pub p3: u32,
    /// param_4=A1（vt+0x2c4 出参区写入值——rangeMissileArc arr[]）→`[this+0x50]`。
    pub p4: u32,
    /// param_5=r2（vt+0x2cc 返值——rangeMissileHoming arr[]）→`[this+0x64]`。
    pub p5: u32,
    /// param_6=r1（vt+0x2d0 返值——attacktype；2cc 不清驻栈至此）→`[this+0x54]`。
    pub p6: u32,
    /// param_1 owner（0=null）。
    pub owner: u32,
    /// owner 面（owner≠0 时必须已供给）。
    pub owner_face: Option<EffectPublishOwner>,
    /// EDX 串句柄（FUN_6f051310 换串源；0=空串单例）。
    pub string_edx: u32,
    /// DAT_6fbb81d4 运行期值（位型；三处）。
    pub dat_6fbb81d4: u32,
}

/// 效果发布体（FUN_6f3ff2e0；ECX=效果对象、EDX=串句柄——逐句转录）。
///
/// 序：换串→12 域（`[0x38]=p2,[0x4c]=p3,[0x50]=p4,[0x64]=p5,[0x54]=p6,
/// [0x58]=0,[0x44]=D,[0x3c]=0x10,[0x48]=D,[0x40]=0,[0x5c]=0,[0x60]=0`）→
/// owner 空 `p2'=D`，否则 `vt+0xb8()→vt+0x1c(&p2)`→`[0x18]=0,[0x0c]=p2',
/// [0x68]=0`（合 15 域）→坐标 vec3→`[0x00..0x08]`→缩放（owner 空或
/// `[owner+0x280]&0x10==0`→1.0f，否则缩放链）`[0x10]`、`[0x14]=-1`→
/// `[0x28]=owner 空?0xf:vt+0xec()`。共 21 写。
pub fn effect_publish(
    inp: &EffectPublishInputs,
    out: &mut EffectObjectAssembly,
) -> Result<(), EffectAssemblyUnsupported> {
    // FUN_6f051310(in_EDX)：[this+8] 引用计数串赋值（库内有体——记为调用）。
    out.calls.push(EffectAssemblyCall::PublishStringAssign {
        source: inp.string_edx,
    });
    out.store(0x38, inp.p2);
    out.store(0x4c, inp.p3);
    out.store(0x50, inp.p4);
    out.store(0x64, inp.p5);
    out.store(0x54, inp.p6);
    out.store(0x58, 0);
    out.store(0x44, inp.dat_6fbb81d4);
    out.store(0x3c, 0x10);
    out.store(0x48, inp.dat_6fbb81d4);
    out.store(0x40, 0);
    out.store(0x5c, 0);
    out.store(0x60, 0);
    // owner 空→p2'=D；否则 `vt+0xb8()→vt+0x1c(&p2)` 写回。
    let (p2, face) = if inp.owner == 0 {
        (inp.dat_6fbb81d4, None)
    } else {
        let face = inp
            .owner_face
            .ok_or(EffectAssemblyUnsupported::PublishOwnerFaceMissing)?;
        out.calls.push(EffectAssemblyCall::PublishOwnerVtB8);
        out.calls.push(EffectAssemblyCall::PublishPosVt1c);
        (face.pos_vt1c_out, Some(face))
    };
    out.store(0x18, 0);
    out.store(0x0c, p2);
    out.store(0x68, 0);
    let coords = match face {
        Some(f) => {
            out.calls.push(EffectAssemblyCall::PublishCoords);
            coords_66edb0(&f.coords)
        }
        None => [0; 3],
    };
    out.store(0x00, coords[0]);
    out.store(0x04, coords[1]);
    out.store(0x08, coords[2]);
    let scale = match face {
        Some(f) if f.byte_280 & 0x10 != 0 => {
            out.calls.push(EffectAssemblyCall::PublishScale);
            f.scale_vt44
        }
        _ => 1.0,
    };
    out.store(0x10, scale.to_bits());
    out.store(0x14, 0xffff_ffff);
    match face {
        Some(f) => {
            out.calls.push(EffectAssemblyCall::PublishOwnerVtEc);
            out.store(0x28, f.vt_ec);
        }
        None => out.store(0x28, 0xf),
    }
    Ok(())
}

/// 公共尾 owner 解析来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectOwnerVia {
    /// param_3 直取。
    Param3,
    /// param_3==0→能力对象 `[this+0x30]`。
    AbilitySlot30,
    /// 两处皆 0→FUN_6f038ae0() 返值（R31 真算 [`owner_fallback_038ae0`]）。
    Fallback038ae0,
}

/// 公共尾产出。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectTailResult {
    pub owner: u32,
    pub owner_via: EffectOwnerVia,
}

/// 公共尾输入（能力对象面+四虚槽真算面——R33 增补六消费）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectTailInputs {
    /// 能力对象 `[this+0x30]`（ECX=能力对象；param_3==0 时第一回退；亦为槽族
    /// owner 解析第一取）。
    pub ability_owner_30: u32,
    /// FUN_6f038ae0() 真算面（R31 转录——两处皆 0 时第二回退）。
    pub fallback_038ae0: OwnerFallback038ae0,
    /// 默认弹道艺术串面（param_2==0 臂 FUN_6f3f88b0 真算——R31 转录）。
    pub missile_art: MissileArtFace,
    /// 四虚槽真算面（R33——E-0257 增补六 C1/C2：attacktype 直读+rangeMissile
    /// 三表；产出 r1/r2/A1/B1 即发布体 param_6/5/4/3）。
    pub slots: TailVtSlotsFace,
    /// owner 面（owner 解析非空时发布体需要）。
    pub owner_face: Option<EffectPublishOwner>,
    /// DAT_6fbb81d4 运行期值（位型）。
    pub dat_6fbb81d4: u32,
}

impl Default for EffectTailInputs {
    /// 全零面（owner 解析必落回退值 0=null owner；四虚槽产出全 0）。
    fn default() -> Self {
        EffectTailInputs {
            ability_owner_30: 0,
            fallback_038ae0: OwnerFallback038ae0::default(),
            missile_art: MissileArtFace::default(),
            slots: TailVtSlotsFace::default(),
            owner_face: None,
            dat_6fbb81d4: 0,
        }
    }
}

/// 效果装配公共尾（FUN_6f3f6cc0；thiscall+3 栈参 `RET 0xc`，ECX=能力对象——raw
/// e0257k #2 asm 逐句转录；R29 按增补五改正四虚槽连调形与发布尾调实参；R31
/// owner 回退/串句柄解析两臂真算；**R33 增补六 C1/C2 四虚槽真算+发布体六参对位**）。
///
/// 序：owner 解析（p3→`[this+0x30]`→FUN_6f038ae0〔ECX=能力，0x6f3f6cd6——真算
/// [`owner_fallback_038ae0`]〕）→`p2==0`→FUN_6f3f88b0(能力, 0)→EBX=返值（真算
/// [`missile_art_6f3f88b0`]，此后 **EBX=p2∨默认串**=发布体 EDX——0x6f3f6d1f
/// `MOV EDX,EBX` 直证）→四虚槽
/// `vt+0x2d0()`→r1；`PUSH r1`→`vt+0x2cc(this, r1)`→r2；`PUSH r2; PUSH ECX; PUSH ESP`
/// →`vt+0x2c4(this, &区₁)`；`PUSH ECX; PUSH ESP`→`vt+0x2c8(this, &区₂)`→发布尾调
/// （`MOV ECX,[EBP+8]`、`MOV EDX,EBX`、`PUSH EDI`×2、`CALL 6f3ff2e0`）。
///
/// **发布体六参对位（R32 增补六栈平衡机械直证+本班 asm 复核；R29/R31 两处判读
/// 翻案）**：被调侧读六栈参 `RET 0x18`——param_1=param_2=两次 `PUSH EDI`（owner）；
/// param_3=**B1**（vt+0x2c8 出参区写入值=rangeMissileSpeed arr[]）、param_4=**A1**
/// （vt+0x2c4 出参区写入值=rangeMissileArc arr[]）、param_5=**r2**（rangeMissileHoming
/// arr[]）、param_6=**r1**（attacktype）。PUSH ECX 压的寄存器残值槽恰为出参区首址、
/// 被写入值覆写——R29「{this,r2} 压栈」半翻案（r2 驻 param_5 ✓、「this」✗）；
/// R31「发布体清 5 参/r1 已被 2cc 清不驻栈」翻案（2cc 尾跳 6f3256c0 裸 RET 不清
/// r1、驻 param_6）。四虚槽产出经 [`tail_vt_slots`] 真算（attacktype 带+三查表面
/// 显式——查表核 6f327020 哈希层沿留）。
pub fn effect_tail(
    p2: u32,
    p3: u32,
    t: &EffectTailInputs,
    out: &mut EffectObjectAssembly,
) -> (EffectTailResult, Option<EffectAssemblyUnsupported>) {
    let (mut owner, mut via) = (p3, EffectOwnerVia::Param3);
    if p3 == 0 {
        owner = t.ability_owner_30;
        via = EffectOwnerVia::AbilitySlot30;
        if owner == 0 {
            out.calls.push(EffectAssemblyCall::OwnerFallback);
            owner = owner_fallback_038ae0(&t.fallback_038ae0);
            via = EffectOwnerVia::Fallback038ae0;
        }
    }
    let string_edx = if p2 == 0 {
        // 0x6f3f6ce4..0x6f3f6cec：PUSH EBX(0)、CALL 6f3f88b0 → EBX=EAX。
        let art = missile_art_6f3f88b0(&t.missile_art, 0);
        out.calls.push(EffectAssemblyCall::TailF3f88b0 { art });
        art
    } else {
        p2
    };
    // 四虚槽（0x6f3f6cee..0x6f3f6d16）真算（R33——槽族 owner 解析独立于 p3）：
    // r1=attacktype；r2=Homing arr[]；A1=Arc 写出参；B1=Speed 写出参。
    let slots = tail_vt_slots(
        &t.slots,
        t.ability_owner_30,
        &t.fallback_038ae0,
        t.dat_6fbb81d4,
    );
    out.calls
        .push(EffectAssemblyCall::TailVt2d0 { out: slots.r1 });
    out.calls.push(EffectAssemblyCall::TailVt2cc {
        arg: slots.r1,
        out: slots.r2,
    });
    out.calls
        .push(EffectAssemblyCall::TailVt2c4 { out: slots.a1 });
    out.calls
        .push(EffectAssemblyCall::TailVt2c8 { out: slots.b1 });
    // 发布尾调（0x6f3f6d1c..0x6f3f6d23）：六参真值 {owner, owner, B1, A1, r2, r1}。
    let unsupported = effect_publish(
        &EffectPublishInputs {
            p2: owner,
            p3: slots.b1,
            p4: slots.a1,
            p5: slots.r2,
            p6: slots.r1,
            owner,
            owner_face: t.owner_face,
            string_edx,
            dat_6fbb81d4: t.dat_6fbb81d4,
        },
        out,
    )
    .err();
    (
        EffectTailResult {
            owner,
            owner_via: via,
        },
        unsupported,
    )
}
