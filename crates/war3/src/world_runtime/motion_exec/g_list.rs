// ===== E-0284 G 清单消费（clamp 装配/锚域/预步/键分发/装载 setup；2026-11-19） =====

use super::*;

/// G1 位级 clamp（FUN_6f773bf0 asm 直录，`evidence/summaries/e0284a-motion-g.txt`）：
/// `~((v_bits+0xfd000000 ^ v_bits)>>0x1f) & (v_bits+0xfd800000)`——SAR 符号位
/// 扩展取 NOT 成选择掩码（同号→全 1 保留 `v+0xfd800000`；异号→0）。位型域
/// 直录（`+0xfd800000`＝指数域减 5＝÷2⁵，符号保留；`lea` 借位翻号者→0——
/// 旧注「指数域 −3」与位型加法不符，`motion_g_e0284` 的向量即 2⁻⁵）。
///
/// 增补五事实 AA：这六指令正是**世界→provider** 的位形（全库 150 站／63 函数
/// 的紧邻形）——套在「世界−下界」的软减结果上＝
/// [`super::super::motion_convert::world_to_provider_axis`]。
pub fn clamp_bits(v: f32) -> f32 {
    let b = v.to_bits();
    let t1 = b.wrapping_add(0xfd00_0000);
    let t2 = b.wrapping_add(0xfd80_0000);
    let mask = !(((t1 ^ b) as i32) >> 31) as u32;
    f32::from_bits(mask & t2)
}

/// G1 五连装配产物（两臂公用；臂 1 中 clamp(param_4)/clamp(cfg_70) 计算
/// 未传 fba0——asm 局部死值如实承载）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClampPentad {
    /// clamp(param_9)（臂 1=cfg_70 读值经 FUN_6f0528b0 软浮点；臂 2=param_4）。
    pub v9: f32,
    /// clamp(cfg_70)（DAT_6fbb82bc+0x70 读）。
    pub cfg70: f32,
    /// clamp(cfg_6c)（DAT_6fbb82bc+0x6c 读；fba0 第三实参）。
    pub cfg6c: f32,
    /// clamp(param_4)。
    pub p4: f32,
    /// clamp(*param_5)（fba0 第二实参源）。
    pub p5: f32,
    /// clamp(*param_1)（fba0 第一实参源）。
    pub p1: f32,
}

/// G1 五连 clamp 装配（两臂的位级公式五连应用；`arm2=false`→臂 1
/// param_9==0 支）。fba0 实参映射=臂 1 (p1,p2,cfg6c)；臂 2 走 fde0
/// （p1,p5,v9=clamp(param_4) 三值+FUN_6f037350 解析产物）。
pub fn clamp_pentad(cfg70: f32, cfg6c: f32, p4: f32, p5: f32, p1: f32, arm2: bool) -> ClampPentad {
    ClampPentad {
        v9: clamp_bits(if arm2 { p4 } else { cfg70 }),
        cfg70: clamp_bits(cfg70),
        cfg6c: clamp_bits(cfg6c),
        p4: clamp_bits(p4),
        p5: clamp_bits(p5),
        p1: clamp_bits(p1),
    }
}

/// 无效锚位型（G2/G9 共用 0xFFFFFFFF=NaN 位）。
pub const ANCHOR_INVALID_BITS: u32 = 0xffff_ffff;

/// G2 步进尾段锚写（FUN_6f11fde0 尾段）：p3≠0→[comp+0x68]=[p3+0x14]、
/// [comp+0x6c]=[p3+0x18]（锚对象 {+0x14,+0x18}）；p3==0→双槽 0xFFFFFFFF
/// 无效锚。返恒 1（fde0 双支同值）。
pub fn set_anchor_current(comp: &mut MotionComp, anchor: Option<[f32; 2]>) -> u32 {
    comp.anchor_current = match anchor {
        Some([x, y]) => [x.to_bits(), y.to_bits()],
        None => [ANCHOR_INVALID_BITS; 2],
    };
    1
}

/// G4 预步 a（FUN_6f11e060）：`[comp+0x1c]≠0`→**该条目 |=0x10000 抑制旗
/// （在队才标记；已弹出的池节点=零效果）+comp+0x1c 摘链（置空）**；==0→
/// 无操作。返=是否摘链。（+0x10000 与 re_arm 旧条目旗同值同域——挂起/重臂
/// 共用条目旗位；增补四事实W：comp+0x1c＝定时条目指针，产品=serial 身份。）
pub fn prestep_detach(comp: &mut MotionComp, queue: &mut MotionQueue) -> bool {
    match comp.timer_entry.take() {
        Some(serial) => {
            if let Some(e) = queue.entry_mut_by_serial(serial) {
                e.flags |= REARM_OLD_FLAG;
            }
            true
        }
        None => false,
    }
}

/// G4 预步 b 惰建请求（FUN_6f1203a0 的 FUN_6f11df40 调用形）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SchedRequest {
    /// DAT_6fbb81d4 零元 cell（df40 首参——BSS 零镜像纪律经 cells 供给）。
    pub zero_cell: f32,
    /// fourCC 键 0x706a7e65（字节 65 7e 6a 70）。
    pub key: u32,
}

/// G4 预步 b（FUN_6f1203a0）：`[comp+0x20]==0`→`FUN_6f11df40(&zero_cell,
/// 0x706a7e65)` 惰建后续请求；≠0→无操作（返 None）。请求执行（入队+
/// `sched_entry` 置位）见 [`super::super::motion_dispatch::ensure_follow_up_3a0`]。
pub fn ensure_scheduled(comp: &MotionComp, cells: &MotionCells) -> Option<SchedRequest> {
    if comp.sched_entry.is_none() {
        Some(SchedRequest {
            zero_cell: cells.zero_cell,
            key: super::super::motion_dispatch::KEY_FOLLOW_UP_EJP,
        })
    } else {
        None
    }
}

/// G7 键分发站键（FUN_6f039010：`vt+8(0x40190065, p1, p2)`——0xd019c
/// 到期链下游观察者带事件键）。
pub const DISPATCH_KEY_40190065: u32 = 0x4019_0065;

/// G7 键分发调用形（FUN_6f039010 直录：宿主 vt+8 虚调三实参）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DispatchCall {
    /// 键 0x40190065。
    pub key: u32,
    /// param_1（G1 尾=param_6）。
    pub target: u32,
    /// param_2（G1 尾=vt+0x14 结果，param_7≠0 时覆写）。
    pub result: i32,
}

/// G1/G7 尾段（FUN_6f773bf0 尾）：`vt+0x14()` 虚调结果→param_7≠0 覆写
/// →FUN_6f039010(param_6, result) 键分发。
pub fn tail_dispatch(vt_result: i32, override_p7: Option<i32>, target: u32) -> DispatchCall {
    DispatchCall {
        key: DISPATCH_KEY_40190065,
        target,
        result: override_p7.unwrap_or(vt_result),
    }
}

/// G9 装载锚对（+0x2c/+0x30 位对；与 G2 +0x68/+0x6c 步进锚对同构——
/// 装载期 vs 步进期两锚对）。
pub type LoadAnchorPair = [u32; 2];

/// AGILE 域对象（FUN_6f037350 解析产物，tag 0x2b61676c 门；G9b 取
/// {+0x14,+0x18}）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AgileAnchorObj {
    /// +0x14。
    pub x: f32,
    /// +0x18。
    pub y: f32,
}

/// G9 装载 setup a（FUN_6f6b1280）：复位锚对=[0xFFFFFFFF;2]。
/// （FUN_6f6b4a60()≠0→FUN_6f6356a0(0) 前置段=域级宿主链，产品沿留。）
pub fn load_setup_reset() -> LoadAnchorPair {
    [ANCHOR_INVALID_BITS; 2]
}

/// G9 装载 setup b（FUN_6f6b8a40）：头部先 setup_a 复位→param_1≠0→
/// FUN_6f6356a0(1)+FUN_6f037350 解析→tag==0x2b61676c 门→锚对=
/// [obj+0x14,obj+0x18]；解析 null/门不过→[0xFFFFFFFF;2]。param_1==0
/// →维持复位对（体尾 return 前置段）。
pub fn load_setup_b(param_1: bool, resolved: Option<&AgileAnchorObj>) -> LoadAnchorPair {
    let base = load_setup_reset();
    if !param_1 {
        return base;
    }
    match resolved {
        Some(obj) => [obj.x.to_bits(), obj.y.to_bits()],
        None => base,
    }
}

/// G10 CUnit vt 槽值钉（read_bytes 0x6fa4a7e8/0x6fa4a81c）：
/// +0xe4=0x6f650050（=E-0264 vt+0xe0 渲染位置同体——「速度 getter」
/// 假说对位失败：槽标号差 4，速度 getter 在邻槽或任务档标号错位）。
pub const CUNIT_VT_E4: u32 = 0x6f65_0050;
/// +0x118=0x6f66b120（增补二定谳：混合双域读出器，见 [`vt118_mixed_read`]）。
pub const CUNIT_VT_118: u32 = 0x6f66_b120;
