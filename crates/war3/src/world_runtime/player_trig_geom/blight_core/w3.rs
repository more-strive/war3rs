//! blight 写方域核·BLIGHT-W3（R166 增补（BLIGHT-EV3）契约消费 C-B8..C-B14；
//! 2026-12-11 自 `blight_core.rs` 外移）。

use super::*;

// ===== BLIGHT-W3（R166 增补（BLIGHT-EV3）契约消费 C-B8..C-B14，2026-12-08） =====
//
// 主证：docs/evidence/e0278.md 增补（BLIGHT-EV3，R166）＋
// evidence/summaries/blight-ev3-static.txt（S0/F/G/A/B/C/D/E 节，sha256
// 1398a65c…）＋probe_e0278_blight_ev3_static.py（17/17）。查库命中即引＝
// e0323 K-2③④＋B3／e0259 §40/§58/§106/§127/§224/§235／e0328 GetWorldBounds／
// e0298 §326/§582／e0211 增补S＋boot 注册形／e0239 §2/§4/§5／e0245 §33／
// e0178 §47／E-0333／E-0308（零重复取证）。C-B11 死码＝零消费不转录（注记见
// [`FN_TWO_POINT_BRUSH_6F473A10`]／[`FN_GENERATOR_DISPOSE_CANDIDATE_6F473080`]）。

// ---- C-B8：行窗表生成链显式输入承载 ----

/// 缓存槽取数体 `FUN_6f231e40`（DAT_6fbe47a8 容量/DAT_6fbe47ac 基址，
/// miss→[`FN_ROW_WINDOW_REBUILD_6F2331D0`] 重建；产品不镜像缓存＝纯
/// memoization，每调生成位等价——缓存/重建体沿留）。
pub const FN_ROW_WINDOW_CACHE_6F231E40: u32 = 0x6f23_1e40;
/// Bresenham 八分弧重建体 `FUN_6f2331d0`（标准 1/8 圆弧 d=3−2R/dE=6/
/// dSE=10−4R；体沿留——生成式经 fog 单源镜像）。
pub const FN_ROW_WINDOW_REBUILD_6F2331D0: u32 = 0x6f23_31d0;
/// 行窗缓存容量槽 DAT_6fbe47a8。
pub const ROW_WINDOW_CACHE_CAPACITY: u32 = 0x6fbe_47a8;
/// 行窗缓存基址槽 DAT_6fbe47ac。
pub const ROW_WINDOW_CACHE_BASE: u32 = 0x6fbe_47ac;
/// Span 数组扩展体 `FUN_6f232c20`（r·2+1 项×8B；tag s___AUSpan___6fb8302c
/// ＝[`TILE_CORE_ROW_TABLE_TAG`] 同 tag 对合）。
pub const FN_SPAN_ARRAY_GROW_6F232C20: u32 = 0x6f23_2c20;
/// tile 核内行窗表调用形站窗（EV2 B 节站级：[ebp-0xa0..0x98] 先零→ecx=r/
/// edx=&[ebp-0xa0]；EV3 体头 24 条含 FUN_6f231e40 钉形复验）。
pub const TILE_CORE_ROW_TABLE_CALL_WINDOW: (u32, u32) = (0x6f47_35e4, 0x6f47_3611);

/// C-B8：blight 行窗表生成（FUN_6f231ea0 消费形转录）：行
/// edi=max(cy−r,0)..min(cy+r,H)、跨度行基 ebx=max(0,r−cy)×8、
/// x0c=max(span0+cx,0)/x1c=min(span1+cx,W)（EV2 B 节已录；row=H 尾行由
/// [`row_fill_set`]/[`row_fill_clear`] 自带 row≥H jae 退守卫）。表内容=单源
/// `camera_fog::fog_map::bresenham_circle_spans`（FUN_6f2331d0+FUN_6f231ea0
/// 严格镜像，e0323 B3.4–B3.6；中心 Span[r]={−r,+r} 半宽内插含）。返回
/// `(row, x0off, x1off)`＝[`blight_tile_core_fill`] `row_window` 实参形。
/// 引擎缓存槽（DAT_6fbe47a8/47ac）＝纯 memoization（沿留）。
pub fn row_window_table(r: i32, cy: i32, h: i32) -> Vec<(i32, i32, i32)> {
    let spans = bresenham_circle_spans(r);
    if spans.is_empty() {
        return Vec::new();
    }
    let r0 = (cy - r).max(0);
    let r1 = (cy + r).min(h);
    let mut rows = Vec::new();
    let mut edi = r0;
    while edi <= r1 {
        let idx = (edi - cy + r) as usize;
        let [dx0, dx1] = spans[idx];
        rows.push((edi, dx0, dx1));
        edi += 1;
    }
    rows
}

// ---- C-B9：0x6f41 两建造消费站深体站级转录 ----

/// 能力侧腐地同步体 `FUN_6f41da10`（体=[0x6f41da10,0x6f41dac5) 78 条 ret；
/// 0x6f41da8e 站宿主＝[`PATH_BIT_0X20_READERS`] 第 3 站）。
pub const FN_BUILD_CONSUME_HOST_2: u32 = 0x6f41_da10;
/// 单位 null 兜底 `FUN_6f038ae0`（监视体 [this+0x30]==0 支；体沿留）。
pub const FN_UNIT_FALLBACK_6F038AE0: u32 = 0x6f03_8ae0;
/// 点解包核 `FUN_6f03b720`（[unit vt+0xb8](&out3) 出参→点；两体共用）。
pub const FN_POINT_UNWRAP_6F03B720: u32 = 0x6f03_b720;
/// 单位位置提供者 vtable 槽（[unit vt+0xb8]；两体同形）。
pub const VT_SLOT_UNIT_POSITION_B8: u32 = 0xb8;
/// 失配前置通知 `FUN_6f66ea60(unit,1)`（**C-B19 定谳＝创建旗查询体**：谓词
/// [`create_flag_query_6f66ea60`]＝bit16∧(arg==0∨bit7清∨bit27置) 站级在档；
/// 返 0＝直接进施加支）。
pub const FN_MISMATCH_NOTIFY_6F66EA60: u32 = 0x6f66_ea60;
/// 失配双门位（[unit+0x5c]：前置通知≠0 后须 0x2000000 置；0x4000000 缺＝
/// 静默跳过——业务名沿留）。
pub const UNIT_MISMATCH_GATES: [u32; 2] = [0x0200_0000, 0x0400_0000];
/// 单位 0x5c 字节门 0x10（**C-B16 机制级定谳＝'Acrg' 携带旗，C-B35 EV6 正名定谳
/// ＝`IS_IN_CARGO`（在载具/装载内标志，见 [`UNIT_FLAG_IS_IN_CARGO`]）**——置位体
/// [`FN_CARRY_FLAG_SET_6F4718C0`] or 0x10／清位体 [`FN_CARRY_FLAG_CLEAR_6F46E570`]
/// and ~0x10 与 `'Acrg'`（`.?AVCAbilityCargo@@`）能力挂/摘配对；消费站
/// [`CARRY_GATE_SITES`]；13 项宿主类虚槽锚见 [`CARGO_AND_BLIGHT_REGEN_HOST_SLOTS`]）。
pub const UNIT_FLAG_GATE_0X10: u32 = 0x10;
/// 腐地需求旗位（[this+0x20] bit7＝0x80；[能力+0x20] bit0x80 同形清面）。
pub const ABILITY_BLIGHT_REQ_BIT: u32 = 0x80;
/// 能力初始化 vtable 槽（[ability vt+0x84]＝同步体缺支建路径；体沿留）。
pub const VT_SLOT_ABILITY_INIT_84: u32 = 0x84;
/// 能力键构造体（监视体 blighted 支=`FUN_6f3f8360(0,0,1,1)`／同步体=
/// `FUN_6f3f7fb0(0,0,1,1)`；体沿留）。
pub const FN_ABILITY_KEY_BUILD_A_6F3F8360: u32 = 0x6f3f_8360;
pub const FN_ABILITY_KEY_BUILD_B_6F3F7FB0: u32 = 0x6f3f_7fb0;
/// FindAbility 同形原语 `FUN_6f46f440`（E-0308 同形；体沿留）。
pub const FN_FIND_ABILITY_6F46F440: u32 = 0x6f46_f440;
/// 能力摘除 `FUN_6f471160`（两体共用；体沿留）。
pub const FN_ABILITY_REMOVE_6F471160: u32 = 0x6f47_1160;
/// 能力建 `FUN_6f3c5870`（同步体缺支；体沿留）。
pub const FN_ABILITY_CREATE_6F3C5870: u32 = 0x6f3c_5870;
/// 单位能力挂通知 `FUN_6f46dd80(unit,能力)`（体沿留）。
pub const FN_ABILITY_ATTACH_6F46DD80: u32 = 0x6f46_dd80;
/// blighted 支单位通知 `FUN_6f67ceb0`（体沿留）。
pub const FN_UNIT_NOTIFY_BLIGHTED_6F67CEB0: u32 = 0x6f67_ceb0;
/// 非 blighted 支单位通知 `FUN_6f67d180`（体沿留）。
pub const FN_UNIT_NOTIFY_PLAIN_6F67D180: u32 = 0x6f67_d180;
/// 监视体 E8 调用者恰 4 站（建造/订单域 0x6f3f/0x6f40/0x6f41＋同步体回入站）。
pub const BUILD_MONITOR_CALL_SITES: [u32; 4] = [0x6f3f_b7c7, 0x6f40_654c, 0x6f41_9072, 0x6f41_daa6];
/// 同步体 E8 调用者恰 1 站（0x6f64 单位域）＝建造/订单域对账站锁定。
pub const BUILD_SYNC_CALL_SITE: u32 = 0x6f64_c9f8;

/// C-B9：监视体 `FUN_6f41cac0` 站级转录产物（86 条 ret；期望/实测/门全显式
/// 输入——深 callee 体＝依赖接口沿留：[`FN_ABILITY_KEY_BUILD_A_6F3F8360`] 键
/// 构造、[`FN_FIND_ABILITY_6F46F440`]、通知族）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildBlightMonitorOutcome {
    /// 期望＝[this+0x20] bit7（腐地需求旗）。
    pub expected: bool,
    /// 实测＝FUN_6f030e80(&点,0x20,0)≠0 ∧ [unit+0x5c]&0x10==0（站 0x6f41cb16）。
    pub actual: bool,
    /// expected==actual → 静默 ret（零写面零通知）。
    pub silent: bool,
    /// 失配路径被门拦（前置通知≠0∧0x2000000 置∧0x4000000 缺）＝静默跳过。
    pub gated_out: bool,
    /// blighted 支（actual≠expected∧actual）：键→FindAbility 命中→摘除＋
    /// or bit0x80＋[`FN_UNIT_NOTIFY_BLIGHTED_6F67CEB0`]。
    pub blighted_support: bool,
    /// 非 blighted 支：and ~bit0x80＋[`FN_UNIT_NOTIFY_PLAIN_6F67D180`]。
    pub plain_side: bool,
    /// blighted 支 FindAbility 命中（宿主查询显式输入）→摘除站实达。
    pub ability_removed: bool,
}

/// C-B9：监视体转录（输入＝宿主显式域：`expected`=[this+0x20] bit7、
/// `blighted_raw`=FUN_6f030e80 实测≠0、`unit_flag_0x10`=[unit+0x5c]&0x10、
/// `notify_ok`=FUN_6f66ea60(unit,1)≠0、双门位、`ability_hit`=FUN_6f46f440
/// 键查命中）。分支序＝0x6f41cb1b..0x6f41cb8b 直录。
pub fn build_blight_monitor_6f41cac0(
    expected: bool,
    blighted_raw: bool,
    unit_flag_0x10: bool,
    notify_ok: bool,
    gate_0x2000000: bool,
    gate_0x4000000: bool,
    ability_hit: bool,
) -> BuildBlightMonitorOutcome {
    // 0x6f41cb1b..0x6f41cb2e：ebx=(实测≠0 ∧ 门 0x10 未置)。
    let actual = blighted_raw && !unit_flag_0x10;
    let out =
        |silent: bool, gated_out: bool, blighted: bool, removed: bool| BuildBlightMonitorOutcome {
            expected,
            actual,
            silent,
            gated_out,
            blighted_support: blighted,
            plain_side: !silent && !gated_out && !blighted,
            ability_removed: removed,
        };
    // 0x6f41cb2e：cmp ebx,expected；je 静默 ret。
    if expected == actual {
        return out(true, false, false, false);
    }
    // 0x6f41cb33..0x6f41cb4f：前置通知≠0→0x2000000 置→0x4000000 缺＝静默。
    if notify_ok && gate_0x2000000 && !gate_0x4000000 {
        return out(false, true, false, false);
    }
    // 0x6f41cb51：blighted 支 or bit0x80＋FUN_6f67ceb0／0x6f41cb8b 非 blighted
    // 支 and ~bit0x80＋FUN_6f67d180。
    out(false, false, actual, actual && ability_hit)
}

/// C-B9：同步体 `FUN_6f41da10` 站级转录产物（78 条 ret；FUN_6f3f7fb0 键→
/// FUN_6f46f440 查 `found` 为宿主显式输入）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildBlightSyncOutcome {
    /// esi==0（能力实参空）0x6f41dab2 支：found≠0→[`FN_ABILITY_REMOVE_6F471160`]
    /// 摘除；否则零写（ret）。
    NoAbilityArg { removed: bool },
    /// esi≠0∧found==0（缺支）0x6f41da3c 支：[`FN_ABILITY_CREATE_6F3C5870`] 建
    /// →[vt+0x84] 初始化→[`FN_ABILITY_ATTACH_6F46DD80`] 挂通知。
    AbilityCreated { init_slot: u32, attach: u32 },
    /// esi≠0∧found≠0∧实测≠0∧0x10 门通 0x6f41da9d 支：[能力+0x20] bit0x80 清
    /// ＋FUN_6f41cac0(能力) 重入监视（站 0x6f41daa6）。
    ClearedAndMonitored,
    /// esi≠0∧found≠0∧（实测==0∨0x10 门拦）：保持零写。
    Kept,
}

/// C-B9：同步体转录（`ability_arg`=edx 能力非空、`found`=FUN_6f46f440 键查
/// 命中、`blighted_raw`/`unit_flag_0x10` 同监视体形＝0x6f41da8e 站实测）。
pub fn build_blight_sync_6f41da10(
    ability_arg: bool,
    found: bool,
    blighted_raw: bool,
    unit_flag_0x10: bool,
) -> BuildBlightSyncOutcome {
    // 0x6f41da34：test esi,esi；je 0x6f41dab2。
    if !ability_arg {
        return BuildBlightSyncOutcome::NoAbilityArg { removed: found };
    }
    // 0x6f41da38：test edi,edi；jne 0x6f41da5d 双全支。
    if !found {
        return BuildBlightSyncOutcome::AbilityCreated {
            init_slot: VT_SLOT_ABILITY_INIT_84,
            attach: FN_ABILITY_ATTACH_6F46DD80,
        };
    }
    // 0x6f41da93..0x6f41da9b：实测≠0∧0x10 未置→清＋重入监视；否则保持。
    if blighted_raw && !unit_flag_0x10 {
        BuildBlightSyncOutcome::ClearedAndMonitored
    } else {
        BuildBlightSyncOutcome::Kept
    }
}

// ---- C-B10：效果注册/派发通道显式输入（Agile tag 树域定谳） ----

/// 类注册桩 `0x6f4730b0`（6 条无序言碎片；体=[0x6f4730b0,0x6f4730c7)）＝
/// push 0x6fbe7988→call [`FN_PARENT_TAG_GETTER_6F0219A0`]→mov edx,eax→
/// mov ecx,'Xbli'（站 0x6f4730bd）→call [`FN_AGILE_TAG_REGISTER_6F0308C0`]→ret。
pub const FN_BLIGHT_CLASS_REG_STUB: u32 = 0x6f47_30b0;
/// 父 tag 常量 getter `FUN_6f0219a0`（体=mov eax,0x2b773361;ret 2 条；E8
/// 调用者 56 站泛域）。
pub const FN_PARENT_TAG_GETTER_6F0219A0: u32 = 0x6f02_19a0;
/// 父 tag 常量 0x2b773361（BE='+w3a'；**C-B18 业务名定谳＝JASS/native 对象
/// 全域父 tag**——子 tag 全谱 54 枚=[`W3A_CHILD_TAGS`]、父链=+aga
/// [`W3A_PARENT_TAG_AGA`] 根注册 [`W3A_ROOT_REG_SITE`]（e0211 Z1 库引）；
/// 'w3a' 字面展开无字符串证据＝引擎内部命名登记）。
pub const BLIGHT_PARENT_TAG: u32 = 0x2b77_3361;
/// Agile tag 注册站 `FUN_6f0308c0`（ECX=own tag/EDX=父 tag/栈参=工厂单例＝
/// E-0211 boot 注册形；节点 {+0x70=域对象,+0x78=父tag}＝e0239 §2）。
pub const FN_AGILE_TAG_REGISTER_6F0308C0: u32 = 0x6f03_08c0;
/// 注册桩唯一调用者 0x6f4695ee（E-0333 0x6f469571 起 5 字节步距纯 call 带
/// delta=0x7d=25×5；真派发方=FUN_6f1c9460 域选择子带——勿按线性解码伪宿主
/// 归属）＝类注册 boot 带站。
pub const CLASS_REG_STUB_CALLER: u32 = 0x6f46_95ee;
/// Agile 借出链核 `FUN_6f1012b0`（30 条 ret 4：eax=[`LEND_MANAGER_SLOT`]→
/// call [eax+0x10]（＝[`FN_LEND_RESOLVER_6F02F040`] 装机体）→edi=q→esi(arg2)
/// ≠0→[q vt+0xc]（[`LEND_Q_VT_SLOT3`]）；[ebp+8]≠0→[q vt+0x44]
/// （[`LEND_Q_VT_SLOT17`] 包装体）→ret q；调用方取实例=[q+0x54]
/// （[`LEND_INSTANCE_SLOT`]）＝**C-B20 借出链全链闭合注记**
/// （FUN_6f1012b0→解析器→q→槽17 包装→0x6f0f3470 事件→处理器
/// [`FN_LEND_EVENT_HANDLER_6F0307E0`] kind2→生成器槽0 create）。
pub const FN_LEND_CHAIN_CORE_6F1012B0: u32 = 0x6f10_12b0;
/// 借出管理器 BSS 单例槽 0x6fbc5fb0（无文件镜像——EV3「[mgr+0x10] 体静态
/// 不可达」**C-B20 翻面闭合**：函数体恒在镜像（[`FN_LEND_RESOLVER_6F02F040`]），
/// 唯 BSS 装机值属运行期＝create 槽零 E8 成因维持定谳；E-0211 沿留既档）。
pub const LEND_MANAGER_SLOT: u32 = 0x6fbc_5fb0;
/// 生成器 vt 0x6f9adc98——**C-B15 边界定谳（EV4 GV 节）：恰 3 槽**
/// {slot0=FUN_6f472c80 create（全文件唯一 imm 引用=vt 槽本身＝纯虚调面）／
/// slot1=FUN_6f472b80 destroy（[`FN_GENERATOR_DESTROY_6F472B80`]）／slot2=
/// FUN_6f472a90 池管理（[`FN_GENERATOR_POOL_MGMT_6F472A90`]）}，两侧 COL 场
/// （[`GENERATOR_COL_FIELD`]/[`EFFECT_COL_FIELD`]）封界；**EV3「slot3..19」
/// 表实为 CEffectBlight vt 区＝归属勘误候选**（EV3「slot11=FUN_6f472d90」值
/// 所在址 0x6f9adcc4=[`EFFECT_VT_BASE`]+0x1c slot7；旧证原文不改随
/// [`EFFECT_VT_SLOTS`] 注记登记）；'AUnP' 生成器同 3 槽形（R172 ④）跨域同构。
pub const GENERATOR_VT: u32 = 0x6f9a_dc98;
/// 生成器 vt 3 槽值表（GV 节「生成器 vt 实槽表」直录；机械对拍见套件 w4）。
pub const GENERATOR_VT_SLOTS: [u32; 3] = [0x6f47_2c80, 0x6f47_2b80, 0x6f47_2a90];

/// C-B10：'Xbli' 类注册通道转录记录（EV3 ③——EV2「chunk-save tag 写站」读法
/// 随注册站定谳退役）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlightClassRegistration {
    /// 工厂单例（[`EFFECT_GENERATOR_SINGLETON`]＝注册栈参＝域对象）。
    pub factory: u32,
    /// 父 tag getter（[`FN_PARENT_TAG_GETTER_6F0219A0`]）。
    pub parent_tag_getter: u32,
    /// 父 tag（[`BLIGHT_PARENT_TAG`]）。
    pub parent_tag: u32,
    /// own tag（[`FOURCC_XBLI`]；站 0x6f4730bd∈桩内 mov ecx）。
    pub own_tag: u32,
    /// Agile tag 注册站（[`FN_AGILE_TAG_REGISTER_6F0308C0`]）。
    pub register: u32,
    /// 注册桩（[`FN_BLIGHT_CLASS_REG_STUB`]）。
    pub stub: u32,
    /// 桩唯一调用者（[`CLASS_REG_STUB_CALLER`]＝E-0333 call 带站）。
    pub caller: u32,
}

/// C-B10 在库定谳值。
pub const BLIGHT_CLASS_REGISTRATION: BlightClassRegistration = BlightClassRegistration {
    factory: EFFECT_GENERATOR_SINGLETON,
    parent_tag_getter: FN_PARENT_TAG_GETTER_6F0219A0,
    parent_tag: BLIGHT_PARENT_TAG,
    own_tag: FOURCC_XBLI,
    register: FN_AGILE_TAG_REGISTER_6F0308C0,
    stub: FN_BLIGHT_CLASS_REG_STUB,
    caller: CLASS_REG_STUB_CALLER,
};

// ---- C-B12：esi≥3 支世界重建公式（y-first rect＋origin 对显式输入） ----

/// 四界 getter `FUN_6f76d960`（edx=0 支直通 [`FN_WORLD_BOUNDS_CORE_6F724E60`]
/// ＝e0298 §326；GetWorldBounds 0x6f1e6910 同源＝e0328；CFogOfWarMap
/// +0x44..+0x50 即此 4 dword＝e0259 §40）。
pub const FN_WORLD_BOUNDS_6F76D960: u32 = 0x6f76_d960;
/// 四界 getter 核 `FUN_6f724e60`（体=[0x6f724e60,0x6f724ef3) 51 条 ret 4；
/// **C-B21 同源注记：全体恰 4× call [`FN_ANGLE_TO_WORLD_6F7203E0`]**
/// （角→世界 T(n)=128·(n−256)＝e0250 Agile 矩形与地形管理器原点同源）——
/// 零新代码注记＋T 原语常量登记；四界值＝地图运行期数据＝显式输入域沿守）。
pub const FN_WORLD_BOUNDS_CORE_6F724E60: u32 = 0x6f72_4e60;
/// flag≠0 支每行世界重建站窗（0x6f4736ac..0x6f4737a4）。
pub const WORLD_REBUILD_SITES_ADD: (u32, u32) = (0x6f47_36ac, 0x6f47_37a4);
/// flag==0 镜像支站窗（0x6f47382b..0x6f47391f）。
pub const WORLD_REBUILD_SITES_CLEAR: (u32, u32) = (0x6f47_382b, 0x6f47_391f);
/// 单格支世界重建站窗（0x6f473988..0x6f4739f6——对齐中心 ±128 不加基面）。
pub const WORLD_REBUILD_SITES_SINGLE: (u32, u32) = (0x6f47_3988, 0x6f47_39f6);

/// C-B12：esi≥3 支每行世界矩形重建（EV3 ⑤公式全转录）。`edi`=行、`x0c`/`x1c`
/// =外层钳后格界、`origin`=[origin_x, origin_y]（[`GridGeom::origin`] 形：
/// +0x48/+0x44；**四界值＝地图运行期数据**〔装载期 FUN_6f76e960 站 0x6f76ebcc
/// 填充＝e0298 §582〕＝宿主显式输入）。软链=int→f32（FUN_6f053b90）→×128.0f
/// （FUN_6f0527e0）→+origin（FUN_6f0529d0）。返回 **y-first
/// {y_min,x_min,y_max,x_max}**（0x6f0304f0 站 ecx=&rect 实参序）：
/// y_min=(edi−1)×128+origin_y／x_min=(x0c−1)×128+origin_x／y_max=(edi+1)×128+
/// origin_y／x_max=(x1c+1)×128+origin_x。**±384 不在 esi≥3 支**（384.0f=
/// [ebp-0x50]=3.0f×128.0f 仅 esi==2 十字臂——EV2 已录，勘正面）。
pub fn world_rect_row_6f4736ac(edi: i32, x0c: i32, x1c: i32, origin: [f32; 2]) -> [f32; 4] {
    [
        soft_add(soft_mul(int_to_f32(edi - 1), BLIGHT_STEP), origin[1]),
        soft_add(soft_mul(int_to_f32(x0c - 1), BLIGHT_STEP), origin[0]),
        soft_add(soft_mul(int_to_f32(edi + 1), BLIGHT_STEP), origin[1]),
        soft_add(soft_mul(int_to_f32(x1c + 1), BLIGHT_STEP), origin[0]),
    ]
}

/// C-B12：单格支世界矩形（同构 y-first；对齐中心 ±128 不加基面——
/// [`WORLD_REBUILD_SITES_SINGLE`] 站级）。
pub fn world_rect_single_6f473988(ax: f32, ay: f32) -> [f32; 4] {
    [
        soft_sub(ay, BLIGHT_STEP),
        soft_sub(ax, BLIGHT_STEP),
        soft_add(ay, BLIGHT_STEP),
        soft_add(ax, BLIGHT_STEP),
    ]
}

// ---- C-B13：格网 bit15 位域机制承载（清除 AND 0x8000 保留形已在 C-B2） ----

/// 对账写回体 `FUN_6f233960`（体=[0x6f233960,0x6f233b10) 157 条 ret＝对
/// (+0x30 可见表,+0x34 blight 表) 逐 dword 双 cell 按 [+0x3c] u16 掩码对账
/// 0x8000/0x80000000 位（A 侧掩码命中∧B 侧 0x7fff 位合取、写回 +0x34）＋
/// [+0x24] bit0／[+0x10][+0x14] 门；产品不镜像（引擎内表对账面登记）。
pub const FN_BLIGHT_GRID_RECONCILE_6F233960: u32 = 0x6f23_3960;
/// 地形上传驱动 `FUN_6f233dc0`（14 条：FUN_6f233960 对账→mask=u16([+0x3c])|
/// 0x8000→[`FN_UPLOAD_SINK_6F770710`]([+0x64],[+0x6c],mask)＝**腐地纹理渲染
/// 上传参与位**（业务名候选三证：清除保留∧上传 0x8000∧对账面——e0259 §224）。
pub const FN_TERRAIN_UPLOAD_6F233DC0: u32 = 0x6f23_3dc0;
/// 渲染上传接收核 `FUN_6f770710`（库引 e0259 §224）。**C-B27 归属翻面定谳
/// （EV5 G4）：本体为薄转发壳**（12 条 `ret 0xc`：5 参透传→
/// [`FN_WORLD_FRAME_IMAGE_CTX_6F771060`]→[`FN_BIT15_RENDER_BODY_6F73F140`]），
/// 「6f770710 深体」沿留退役＝深体链既有 e0259 §224 档承载。
pub const FN_UPLOAD_SINK_6F770710: u32 = 0x6f77_0710;
/// 上传掩码恒置位 bit15（u16([+0x3c])|0x8000；站 [`BIT15_UPLOAD_FORCE_SITE`]）。
/// **C-B17 业务名翻面：[+0x3c]=本地玩家白掩码**（[`FN_LOCAL_MASK_INIT_6F233DF0`]
/// 三臂式）；**C-B23 bit15 定谳＝玩家 15 位共用**（写 [`BIT15_WRITE_MOVZX_SITE`]
/// 可达／清 [`BIT15_CLEAR_RETAIN_SITE`] 保留＝玩家 15 腐地不可经清路清除怪
/// 癖／噪点 [`BIT15_NOISE_AVOID_SITE`] 避让／上传强制＝四站复钉；白掩码
/// 0xfff 制下 bit15 仅由上传强制位呈现；渲染消费深体 C-B27 已定谳＝转发壳
/// [`FN_UPLOAD_SINK_6F770710`]→真消费体 [`FN_BIT15_RENDER_BODY_6F73F140`]）。
pub const GRID_UPLOAD_MASK_BIT15: u16 = 0x8000;
/// 噪点/随机纹理带写核 `FUN_6f2322b0`（78 条：4×FUN_6f02f5a0(0,0x20,0,0)
/// and al,0x20 随机→`or word,0x7fff` 站 0x6f232347 确写 [+0x34]＝**同表双
/// 生产者勘正候选**（e0259 §58）——bits0-14 与 blight 玩家位同表共存、
/// bit15 不触；产品格网侧噪点位不建模〔渲染域沿留〕位等价成立）。
pub const FN_NOISE_PRODUCER_6F2322B0: u32 = 0x6f23_22b0;

// ---- C-B14：收敛阈值 0.001f＋扩张动画模型 ----

/// 清理支阈值定谳值（0x6fb59398 文件镜像 u32=0x3a83126f=(float)0.001；
/// .data raw 文件镜像 raw=6f12833a〔小端字节序〕）。
pub const EFFECT_STEP_CLEANUP_THRESHOLD: f32 = 0.001;
/// 步进体末址补录（体=[0x6f472930,0x6f472a0d) 74 条 ret 4；EV2 记 65 条＝
/// 计数口径差——EV3 体末址勘正）。
pub const FN_EFFECT_STEP_BODY_END: u32 = 0x6f47_2a0d;
/// CEffectBlight 扩张动画模型字段语义定谳（EV3 ⑦）：[+0x40] 目标半径／
/// [+0x50] 每步增量／[+0x48] 周期／[+0x54] 步数＝动画模型完整。
pub const EFFECT_FIELD_TARGET_RADIUS: u32 = 0x40;
pub const EFFECT_FIELD_STEP_INCREMENT: u32 = 0x50;
pub const EFFECT_FIELD_PERIOD: u32 = 0x48;
pub const EFFECT_FIELD_STEPS: u32 = 0x54;

/// C-B14：清理支到达谓词（站 0x6f4729bb..0x6f4729e8 直录）：d=r'−[+0x40]
/// （FUN_6f0528b0）取 |d|（and 0x7fffffff）；**0.001>|d| → 收尾**（comiss
/// 0x6fb59398 ja）；否则 **r'>[+0x40] → 收尾**（comiss jbe 反门）＝扩张动画
/// 半径到达/越过目标即收尾。
#[inline]
pub fn effect_step_cleanup_reached(step_radius: f32, target_radius: f32) -> bool {
    let d = soft_sub(step_radius, target_radius);
    let abs_d = f32::from_bits(d.to_bits() & 0x7fff_ffff);
    if EFFECT_STEP_CLEANUP_THRESHOLD > abs_d {
        return true; // comiss xmm0(0.001),|d|; ja 0x6f4729ea
    }
    step_radius > target_radius // comiss xmm0(r'),[+0x40]; jbe skip
}

/// C-B14：FUN_6f472930 全体流站级转录产物（步进＋重驱＋清理支）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectStepFullOutcome {
    /// 步进段（[`effect_step_6f472930`] 单源；steps/inc→r'/flag/mask）。
    pub step: EffectStepOutcome,
    /// [+0x30]≠0 门（清理检查支是否执行——cmp/je 0x6f472a06 直录）。
    pub cleanup_gate: bool,
    /// 门开且到达/越过目标（0.001>|d| ∨ r'>[+0x40]）。
    pub cleanup_reached: bool,
    /// 撤布防站实达（FUN_6f0434f0(&[+0x24])）。
    pub disarm: bool,
    /// stat 通知 tag 走查实达（FUN_6f3f7f90(esi,0)→FUN_6f02f230 edx=
    /// [`EFFECT_STEP_STAT_TAG`]）。
    pub stat_walk: u32,
}

/// C-B14：全体流转录（前五参＝[`effect_step_6f472930`] 形；`target_radius`/
/// `cleanup_gate`＝宿主载入 [+0x40]/[+0x30] 显式输入）。
pub fn effect_step_full_6f472930(
    steps_before: u32,
    mult: f32,
    step: i32,
    add_flag: bool,
    mask: u16,
    target_radius: f32,
    cleanup_gate: bool,
) -> EffectStepFullOutcome {
    let step_out = effect_step_6f472930(steps_before, mult, step, add_flag, mask);
    let reached = cleanup_gate
        && effect_step_cleanup_reached(f32::from_bits(step_out.radius_step_bits), target_radius);
    EffectStepFullOutcome {
        cleanup_gate,
        cleanup_reached: reached,
        disarm: reached,
        stat_walk: if reached { EFFECT_STEP_STAT_TAG } else { 0 },
        step: step_out,
    }
}
