//! 0xd019c 实参供给层（E-0250 增补四事实X；B2 写码窗转录，中性命名；纯消费
//! 零新取证，2026-11-26）。
//!
//! asm 权威＝`evidence/summaries/e0250e-bodies-asm.txt`。
//!
//! **两条线索不是同一对象**（销 E-0250 增补三沿留⑰）：E-0250 记的「延迟
//! 对象 vtable 表窗 0x6f9ebe70..0x6f9ebf18」实为 **vftable 0x6f9ebe4c＝
//! `.?AVCMissileBounce@@`**（52 槽；COL 0x6faa35dc、TD 0x6fb9c358；构造
//! 0x6f51c5c0）的中段，0x6f9ebf08＝其 **+0xBC 槽＝`FUN_6f6b2480`**；队节点
//! entry+0x18 则是 `NIpse::CBhPoProjectile`（comp）。
//!
//! **连接边**：`FUN_6f773bf0(this=延迟对象+0x78 子对象)`：
//! `comp=FUN_6f773b90(this)`→地图域钳制→两臂以 `ECX=comp` 调
//! `FUN_6f11fba0`／`FUN_6f11fde0`→尾 `this->vt[0x14]()`→`FUN_6f039010`。
//! `FUN_6f773b90`：`X=FUN_6f037350([sub+8],[sub+0xc])`；`[X+0xb8]==0`→0；
//! 否则 `comp=*(*(X+0xa8))`。
//!
//! **触发侧**：CMissileBounce +0xB4 槽＝`FUN_6f6afb60`；+0xB4 基类实现是
//! thunk 0x6f6afb50（`mov eax,[ecx]; jmp [eax+0xbc]`，10 张 vtable 引用）。
//!
//! **域语义注记（勘正候选 4）**：`FUN_6f773bf0` 给 fba0 的实参全经
//! `clamp_bits`（÷2⁵ 指数域缩放），目标先减 `[Agile+0x6c/0x70]`。时间量
//! （OUT_C）对整体缩放不变；现行链以世界单位显式供给直入（E-0284 G1 既定
//! 口径），本模块只转录装配形，不改链的承载。provider 域是否为世界单位÷32、
//! 与 GetUnitX 的关系＝未证。
//!
//! 未闭（原样保留）：CMissileBounce 在单位移动订单里的角色、`X` 的类与
//! `X+0xa8` 写方、`FUN_6f661060` 跳表各臂、`FUN_6f6afb60` 主路各 callee。

use super::motion_exec::clamp_bits;
use super::motion_values::FLT_MAX_CELL_BITS;
use super::softfloat::{soft_add, soft_sub};

/// CMissileBounce vftable。
pub const BOUNCE_VFTABLE: u32 = 0x6f9e_be4c;
/// CMissileBounce 构造。
pub const BOUNCE_CTOR: u32 = 0x6f51_c5c0;
/// +0xBC 槽＝延迟体 FUN_6f6b2480（槽地址 0x6f9ebf08）。
pub const BOUNCE_VT_BC: u32 = 0x6f6b_2480;
/// +0xB4 更新体（CMissileBounce 覆写＝SEH 包裹）。
pub const BOUNCE_VT_B4: u32 = 0x6f6a_fb60;
/// +0xB4 基类实现 thunk（`jmp [eax+0xbc]`）。
pub const BOUNCE_VT_B4_BASE_THUNK: u32 = 0x6f6a_fb50;
/// 施加分发体（this=延迟对象+0x78 子对象；9 栈参；RET 0x24）。
pub const FN_MOTION_DISPATCH: u32 = 0x6f77_3bf0;
/// comp 解析（`comp=*(*(X+0xa8))`）。
pub const FN_COMP_OF_SUB: u32 = 0x6f77_3b90;
/// comp 在位（`FUN_6f11faf0(comp)≠0`）。
pub const FN_COMP_PRESENT: u32 = 0x6f77_3bb0;
/// 到期回调（`FUN_6f773bf0` 的唯一调用方；装载族亦直调）。
pub const FN_DUE_CALLBACK: u32 = 0x6f6b_6700;
/// 装载族（下单装载即直调 FUN_6f6b6700）。
pub const FN_LOADER: u32 = 0x6f6b_2c70;
/// 目标枚举（「更近者胜」查询）。
pub const FN_LOAD_TARGET: u32 = 0x6f6b_36a0;
/// 目标挂接。
pub const FN_BIND_TARGET: u32 = 0x6f6b_8b20;
/// 「更近者胜」探测回调。
pub const FN_CLOSER_WINS: u32 = 0x6f6b_3750;
/// 包装有效性。
pub const FN_WRAPPER_VALID: u32 = 0x6f66_7a80;
/// 句柄对→订单记录。
pub const FN_ORDER_RECORD: u32 = 0x6f04_4150;
/// 通用对象枚举查询。
pub const FN_ENUM_QUERY: u32 = 0x6f66_1060;
/// AGILE 族标签（`[o+0xc]==0x2b61676c`；内存字节 `lga+`）。
pub const AGILE_TAG: u32 = 0x2b61_676c;
/// 运动内部事件键。
pub const KEY_MOTION_EVENT: u32 = 0xd019c;

// ===== 触发侧路由（FUN_6f6afb60） =====

/// +0xB4 更新体路由。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BounceUpdateRoute {
    /// 落到 `FUN_6f6afb50`→`jmp [vt+0xbc]`＝延迟体 `FUN_6f6b2480`。
    DeferredBody,
    /// 主路（目标核对／`FUN_6f6b6e70`／`FUN_6f6526a0`／`FUN_6f46f0d0`／
    /// `FUN_6f6b2dd0`——各 callee 未档）；主路各失败口仍回落 DeferredBody。
    RetargetMainPath,
}

/// FUN_6f6afb60 头部门（`[this+0x20]` 旗）：含 0x20000000、含 0x10000000、
/// 或不含 bit1——三者任一即走 `vt+0xBC`；否则进主路。
pub fn bounce_update_route(flags_20: u32) -> BounceUpdateRoute {
    if flags_20 & 0x2000_0000 != 0 || flags_20 & 0x1000_0000 != 0 || flags_20 & 2 == 0 {
        BounceUpdateRoute::DeferredBody
    } else {
        BounceUpdateRoute::RetargetMainPath
    }
}

// ===== 解析门体（FUN_6f6b4aa0／6f044150／6f667a80） =====

/// 句柄对（`{+0,+4}` 两 dword）。
pub type HandlePair = [u32; 2];

/// `FUN_6f037350` 解析对象在门体里被读到的域。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolvedView {
    /// `[o+0xc]` 标签。
    pub tag_0c: u32,
    /// `[o+0x20]`。
    pub flag_20: u32,
    /// `[o+0x54]`（订单记录指针）。
    pub record_54: u32,
    /// `[o+0x14]`／`[o+0x18]` 锚对。
    pub anchor_14_18: [u32; 2],
}

/// FUN_6f6b4aa0（ECX=this；`[this+0xa0]/{+0xa4}`）：按位与全 1→0；否则
/// `FUN_6f044150(&this+0xa0)`。
pub fn bounce_target_4aa0(
    pair: HandlePair,
    resolve: impl FnOnce(HandlePair) -> Option<ResolvedView>,
) -> Option<u32> {
    if pair[0] & pair[1] == 0xffff_ffff {
        None
    } else {
        order_record_44150(pair, resolve)
    }
}

/// FUN_6f044150（ECX=句柄对）：对象解析→空或 `[o+0x20]≠0`→0；否则 `[o+0x54]`。
pub fn order_record_44150(
    pair: HandlePair,
    resolve: impl FnOnce(HandlePair) -> Option<ResolvedView>,
) -> Option<u32> {
    let o = resolve(pair)?;
    if o.flag_20 != 0 {
        None
    } else {
        Some(o.record_54)
    }
}

/// FUN_6f667a80（ECX=this）＝包装有效性门：this 空／解析空／标签非 AGILE／
/// `[o+0x20]≠0`／`vt[0x1c]()≠FUN_6f667470()`→0；`[this+0x5c]&0x100`→0 否则 this。
pub fn wrapper_valid_667a80(
    this_present: bool,
    resolved: Option<ResolvedView>,
    vt_1c: u32,
    expected: u32,
    flag_5c: u32,
) -> bool {
    if !this_present {
        return false;
    }
    let Some(o) = resolved else {
        return false;
    };
    if o.tag_0c != AGILE_TAG || o.flag_20 != 0 {
        return false;
    }
    if vt_1c != expected {
        return false;
    }
    flag_5c & 0x100 == 0
}

/// FUN_6f6b8b20 结局。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BindOutcome {
    /// 首调 `FUN_6f6b12e0(this)`（体未档——登记不建模）。
    pub callee_6b12e0_invoked: bool,
    /// `pair≠0` 时的 `FUN_6f6356a0(*pair,this,1)`（挂接原语，体未档——登记不建模）。
    pub attach_6356a0_invoked: bool,
    /// `this+0xa0/+0xa4`：AGILE 命中＝`{[o+0x14],[o+0x18]}`；否则 `{−1,−1}`
    /// （`pair==0` 时维持原值=None）。
    pub anchor_a0_a4: Option<[u32; 2]>,
}

/// FUN_6f6b8b20（ECX=this，&handlePair）。
pub fn bind_target_6b8b20(
    pair: Option<HandlePair>,
    resolve: impl FnOnce(HandlePair) -> Option<ResolvedView>,
) -> BindOutcome {
    let mut out = BindOutcome {
        callee_6b12e0_invoked: true,
        attach_6356a0_invoked: false,
        anchor_a0_a4: None,
    };
    let Some(pair) = pair else {
        return out;
    };
    out.attach_6356a0_invoked = true;
    out.anchor_a0_a4 = Some(match resolve(pair) {
        Some(o) if o.tag_0c == AGILE_TAG => o.anchor_14_18,
        _ => [u32::MAX; 2],
    });
    out
}

// ===== 目标枚举（FUN_6f6b36a0／6f6b3750／6f661060） =====

/// 「更近者胜」候选记录（FUN_6f6b36a0 栈构，作 ctx）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClosestCandidate {
    /// cand+0x00（探测对象；初值=this）。
    pub obj: u32,
    /// cand+0x04（自带点 x）。
    pub x: f32,
    /// cand+0x08（自带点 y）。
    pub y: f32,
    /// cand+0x0c（胜者；初值 0）。
    pub best: u32,
    /// cand+0x10（胜距；初值 FLT_MAX）。
    pub best_dist: f32,
    /// cand+0x14（键；`FUN_6f02a380(0x6f951b14,0x6fa507ac,0)`）。
    pub key: u32,
}

impl ClosestCandidate {
    /// FUN_6f6b36a0 的栈构初值（`this->vt[0xa0]()` 取自带点）。
    pub fn init(this: u32, self_point: [f32; 2], key: u32) -> Self {
        Self {
            obj: this,
            x: self_point[0],
            y: self_point[1],
            best: 0,
            best_dist: f32::from_bits(FLT_MAX_CELL_BITS),
            key,
        }
    }
}

/// FUN_6f6b3750（fastcall EDX=&cand、ECX=this）：`r=(*cand)->vt[0xcc]`
/// （`[cand+0x14]`,this）；`r==0`→返回 1；否则 `this->vt[0xb8](&out,&cand[4],
/// &cand[8],1)`→`FUN_6f03dfe0(r)`；`cand[0x10]>out`→`cand[0xc]=this`、
/// `cand[0x10]=out`；恒返回 1。
pub fn closer_wins_6b3750(
    cand: &mut ClosestCandidate,
    this: u32,
    calls: impl FnOnce(u32, f32, f32) -> (u32, f32),
) -> bool {
    let (r, out) = calls(cand.key, cand.x, cand.y);
    if r == 0 {
        return true;
    }
    // FUN_6f03dfe0(r)＝归还形（体未档——登记不建模）。
    if cand.best_dist > out {
        cand.best = this;
        cand.best_dist = out;
    }
    true
}

/// FUN_6f661060 枚举查询记录（写到跳表止的写方结果）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumQueryRecord {
    /// +0x00 回调∨缺省 0x6f671fb0。
    pub callback: u32,
    /// +0x04 ctx。
    pub ctx: u32,
    /// +0x08＝−1。
    pub word_08: u32,
    /// +0x0c＝0xffff。
    pub word_0c: u32,
    /// +0x10／+0x14＝0。
    pub words_10_14: [u32; 2],
    /// +0x30＝−1。
    pub word_30: u32,
    /// +0x34／+0x3c／+0x40／+0x48／+0x4c＝0。
    pub words_34_4c: [u32; 5],
    /// +0x38＝0x118。
    pub word_38: u32,
    /// +0x44＝−1。
    pub word_44: u32,
    /// +0x50／+0x54＝FLT_MAX。
    pub words_50_54: [u32; 2],
    /// +0x58＝0x80。
    pub word_58: u32,
    /// +0x5c＝`FUN_6f031020()` 非零？1:0（`neg; sbb; inc` 位形）。
    pub word_5c: u32,
}

/// 枚举查询记录缺省回调。
pub const ENUM_QUERY_DEFAULT_CALLBACK: u32 = 0x6f67_1fb0;
/// 枚举查询跳表基址（`jmp [ecx*4+0x6f661bf0]`；各臂未取）。
pub const ENUM_QUERY_JUMP_TABLE: u32 = 0x6f66_1bf0;

impl EnumQueryRecord {
    /// 写方序列（`FUN_6f666940()` 取记录＝池/构造原语，未档——产品直接承载
    /// 写方结果）。
    pub fn init(callback: Option<u32>, ctx: u32, flag_031020: bool) -> Self {
        let fmax = FLT_MAX_CELL_BITS;
        Self {
            callback: callback.unwrap_or(ENUM_QUERY_DEFAULT_CALLBACK),
            ctx,
            word_08: u32::MAX,
            word_0c: 0xffff,
            words_10_14: [0; 2],
            word_30: u32::MAX,
            words_34_4c: [0; 5],
            word_38: 0x118,
            word_44: u32::MAX,
            words_50_54: [fmax; 2],
            word_58: 0x80,
            word_5c: u32::from(flag_031020),
        }
    }
}

/// FUN_6f661060 可变参扫描结局：跳过值 ≤0x1f 的栈参，取首个 >0x1f 者为
/// 跳表标签。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumQueryScan {
    /// 跳过的栈参数。
    pub skipped: usize,
    /// 跳表标签（None=扫到表尾）。
    pub tag: Option<u32>,
}

/// FUN_6f661060 尾段（`[ebp+8]=DAT_6fbe4238` 后自 `[ebp+0xc]` 起
/// `while *edi<=0x1f { eax=1; edi+=4 }` → `jmp [ecx*4+0x6f661bf0]`）。
pub fn enum_query_scan(varargs: &[u32]) -> EnumQueryScan {
    let mut skipped = 0;
    for &v in varargs {
        if v > 0x1f {
            return EnumQueryScan {
                skipped,
                tag: Some(v),
            };
        }
        skipped += 1;
    }
    EnumQueryScan { skipped, tag: None }
}

// ===== 连接边（FUN_6f773b90／6f773bb0） =====

/// `FUN_6f037350` 解析对象 `X` 在 comp 解析里被读到的域。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompSourceView {
    /// `[X+0xb8]`（无符号比较：0→无 comp）。
    pub word_b8: u32,
    /// `*(*(X+0xa8))`＝comp 指针。
    pub comp: u32,
}

/// FUN_6f773b90（ECX=延迟对象+0x78 子对象）：`X=FUN_6f037350([sub+8],
/// [sub+0xc])`；`[X+0xb8]==0`→0；否则 `*(*(X+0xa8))`。
pub fn comp_of_sub_773b90(
    sub_pair: HandlePair,
    resolve: impl FnOnce(HandlePair) -> Option<CompSourceView>,
) -> Option<u32> {
    let x = resolve(sub_pair)?;
    if x.word_b8 == 0 {
        None
    } else {
        Some(x.comp)
    }
}

/// FUN_6f773bb0（ECX=子对象）：`comp_of_sub`→`FUN_6f11faf0(comp)` 非 0→1 否则 0。
pub fn comp_present_773bb0(comp: Option<u32>, faf0: impl FnOnce(u32) -> u32) -> bool {
    comp.is_some_and(|c| faf0(c) != 0)
}

// ===== 实参装配（FUN_6f6b6700→FUN_6f773bf0） =====

/// FUN_6f6b6700 装配的 9 栈参（`FUN_6f773bf0` 输入）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DispatchInputs {
    /// `&{订单点 x,y,z}`（arg1；订单记录经 `FUN_6f66edb0` 合成，缺记录时
    /// `this->vt[0xa0]()` 自带点）。
    pub order_point: [f32; 3],
    /// 按值三元组 `{目标 x, 目标 y, 速度′}`（arg2/3/4；速度′＝`vt[0xe4]`
    /// 速度＋`vt[0x118]` 混合，软加）。
    pub target: [f32; 3],
    /// `&speed`（arg5；`[this+0x54]`）。
    pub speed: f32,
    /// 事件键（arg6＝0xd019c）。
    pub key: u32,
    /// `&p5`（arg8；`[this+0x8c]`）。
    pub p5: f32,
    /// `*p4`（`push 0x6fbb8240`——cell 静态初值 60.0）。
    pub p4_cell: f32,
    /// arg9＝cb 指针（延迟体：`[this+8]&8` 时＝目标 `vt[0xb8]` 返回的
    /// provider，否则 0；装载族另经 `FUN_6f773bb0` 门：comp 不在位→0）。
    /// 臂 2 读其 `+8/+0xc` 句柄对解析跟随对象。
    pub cb: Option<u32>,
    /// 宿主 `[DAT_6fbb82bc+0x6c]`（目标 x 的原点减数）。
    pub host6c: f32,
    /// 宿主 `[DAT_6fbb82bc+0x70]`（目标 y 的原点减数）。
    pub host70: f32,
}

/// 臂 1 实参（`FUN_6f11fba0(comp,&p1,&p2,&p3,&DAT_6fbb8240,&p5)`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fba0Args {
    /// `*p1=clamp_bits(订单点 x)`。
    pub p1: f32,
    /// `*p2=clamp_bits(speed)`。
    pub p2: f32,
    /// `p3={clamp_bits(x−h6c), clamp_bits(y−h70), clamp_bits(速度′)}`（x/y＝
    /// 地图域钳制后的目标位）。
    pub p3: [f32; 3],
    /// `*p4`。
    pub p4: f32,
    /// `*p5`。
    pub p5: f32,
}

/// 臂 2 调用形（`FUN_6f11fde0(comp,&p1,&p2,resolved,&v9,&DAT_6fbb8240,&p5)`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fde0Call {
    /// cb 解析对象（`FUN_6f037350(cb+8,cb+0xc)`）。
    pub resolved: Option<u32>,
}

/// `FUN_6f773bf0` 的分派计划。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DispatchPlan {
    /// `arg9==0`：直接臂。
    Direct(Fba0Args),
    /// `arg9!=0`：跟随解析对象臂（p1/p2/p5 同臂 1 的 clamp 形；v9=
    /// `clamp_bits(速度′)`）。
    FollowResolved {
        /// p1。
        p1: f32,
        /// p2。
        p2: f32,
        /// v9（`[ebp+0x28]`）。
        v9: f32,
        /// p4。
        p4: f32,
        /// p5。
        p5: f32,
        /// cb 解析对象。
        call: Fde0Call,
    },
}

/// FUN_6f773bf0 分派计划（不含尾发射——尾=`this->vt[0x14]()`→
/// [`super::motion_exec::tail_dispatch`] 形）。
///
/// `map_clamp`＝`FUN_6f02f150`（目标 x/y 的地图域钳制）；
/// `cb_pair_of`＝cb 指针 `+8/+0xc` 句柄对读；`resolve_cb`＝`FUN_6f037350`。
pub fn dispatch_plan(
    inp: &DispatchInputs,
    map_clamp: impl FnOnce([f32; 2]) -> [f32; 2],
    cb_pair_of: impl FnOnce(u32) -> HandlePair,
    resolve_cb: impl FnOnce(HandlePair) -> Option<u32>,
) -> DispatchPlan {
    let [tx, ty] = map_clamp([inp.target[0], inp.target[1]]);
    let ts = inp.target[2];
    match inp.cb {
        None => DispatchPlan::Direct(Fba0Args {
            p1: clamp_bits(inp.order_point[0]),
            p2: clamp_bits(inp.speed),
            p3: [
                clamp_bits(soft_sub(tx, inp.host6c)),
                clamp_bits(soft_sub(ty, inp.host70)),
                clamp_bits(ts),
            ],
            p4: inp.p4_cell,
            p5: inp.p5,
        }),
        Some(cb) => DispatchPlan::FollowResolved {
            p1: clamp_bits(inp.order_point[0]),
            p2: clamp_bits(inp.speed),
            v9: clamp_bits(ts),
            p4: inp.p4_cell,
            p5: inp.p5,
            call: Fde0Call {
                resolved: resolve_cb(cb_pair_of(cb)),
            },
        },
    }
}

/// FUN_6f6b6700 的速度′（`add(dst,a=&speed,b=&vt[0x118] 结果)`）。
pub fn mixed_speed(speed: f32, vt_118_mixed: f32) -> f32 {
    soft_add(speed, vt_118_mixed)
}

/// FUN_6f6b2c70 装载族的 cb 门：`eax=FUN_6f773bb0(this+0x78)`，
/// `neg eax; sbb eax,eax`→(eax≠0 ? −1 : 0)；`and [cb]`→comp 不在位则 0。
pub fn loader_cb_arg(comp_present: bool, cb: u32) -> Option<u32> {
    comp_present.then_some(cb)
}

/// FUN_6f6b2480 的 cb 实参：`[this+0x20]&8` 时＝目标 `vt[0xb8]` 返回值，否则 0。
pub fn deferred_cb_arg(flag20_bit3: bool, target_vt_b8_ret: u32) -> u32 {
    if flag20_bit3 {
        target_vt_b8_ret
    } else {
        0
    }
}
