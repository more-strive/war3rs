//! 小地图 Update 站与重建触发（E-0333 增补（HUD-EV11，2026-12-14·对局台账
//! R337）面 A 消费；HUD-PRESENT-W 纯消费写码窗 R340；零 REA job、零
//! War3.exe 启动/attach、零运行期探针。**R343 HUD-EV12 增补消费（R344 窗）**
//! 见各节「R343」标注）。
//!
//! 证据锚（`docs/evidence/e0333.md`「增补（HUD-EV11）」节 A1/A3＋「增补
//! （HUD-EV12）」节 A1..A6；验收向量＝`evidence/summaries/e0333m-…`＋
//! `evidence/summaries/e0333n-hud-present-ev2.txt`；模型来源＝probe_e0333m/n
//! ＋REA ev59-a/ev60-a raw 伪码）：
//! - **vt 写站恰 2**（[`VT_WRITE_SITES`]：ctor 内 `C7 07` 0x6f382178／第二
//!   站 `C7 06` 0x6f387dfb——**R343 A1 归属定谳＝`FUN_6f387dd0`
//!   `CMinimap::~CMinimap` 析构体**（非连续 636B 区间，复位主/次 vtable
//!   惯形；勘正 R337「派生类/姊妹 ctor」沿留标签），体内调 [`RESET_VA`]
//!   释放全部资源＋遍历两 ping 表逐项释放）。
//! - **ping 表元素类＝`struct Ping`**（R343 A1：析构带 `Ordinal_403` 以
//!   RTTI 串 `.?AUPing@@`@0x6fb8df0c 释放两表＝`.?AUPing@@` 实锤；表对＝
//!   计数 `[+0x175]/[+0x17a]`＋数组 `[+0x176]/[+0x17b]`）。
//! - **Update [`UPDATE_VA`]（659B/37 块）**：脉冲时钟（[`super::PULSE_TIME_OFF`]
//!   `[+0x404]`）`+=dt` **上钳 2.0f**（仅上钳无下钳）；隐藏门
//!   [`HIDDEN_GATE_OFF`] `[+0xb0]&3` → 基类更新返 0 早退；**重建触发
//!   `[+0x1cc]==0 → [vt+0xe4]`**（返 0 → [`RESET_VA`]；否则
//!   [`BASE_UPD_VA`]＋双 [`LIFE_STEP_VA`] thunk）；ping 环 A 表
//!   [`PING_A_GATE_OFF`] 门——16 槽×[`super::PING_SLOT_STRIDE`]（0x280
//!   界）：每活槽 [`PING_STEP_VA`](obj,dt)（非零 → 脏旗 [`PING_DIRTY_OFF`]
//!   `[+0x18a]`=1）＋ `timer −= dt`；`timer<0`：首翻旗 0 → 置 1＋按变体域
//!   取 1/2 → [`PING_DUR_VA`] 重取时长；否则清活清变体。**B 表
//!   [`PING_B_BASE_OFF`]（R343 A2 尾段复核闭）＝256 槽（界 0x2800），
//!   每槽 `[+0]/[+0x20]/[+0x24]` 三非零门 → [`PING_STEP_VA`] 步 → 置
//!   `[+0x18a]=1`（无条件，非步返值门）**。
//! - **Update 尾段（R343 A2）**：`FUN_6f30e9a0()==0 ∨ !(旗位&1)` 门 →
//!   [`VIEWPORT_UPDATE_VA`] `FUN_6f3b89f0(dt,uVar3)`（视口指示更新：基矩阵
//!   `+0x750..+0x770` 投影定位/缩放/着色/步进动画，R343 A2 尾段在档）；
//!   `[+0x187]!=0`（=`+0x61c` 脏旗）→ [`CANVAS_SUBMIT_VA`] `FUN_6f0e38a0(0,0,0)`
//!   标脏提交——**R343 A4 勘正：其唯一 E8＝0x6f0e38be→[`DIRTY_MARK_VA`]
//!   `FUN_6f0e3890`**（14B 标脏转调→置需渲旗，E-0234/E-0300 在库对合）。
//! - **查库引闭（R343 A3）**：[`BASIS_FETCH_VA`] 内两核＝`FUN_6f1a85a0`
//!   （3×3 行列式五项式）＋`FUN_6f1a9110`（伴随/逆阵 `w=1.0f/f`）——
//!   E-0333 增补一（hudres-emu §1–§2）早已在档，勘正 R337 A6「角度/弧度」
//!   笔误；产品侧基构建体面仍以 [`super::base_matrix`] 显式输入承载不动。
//! - **u/v 填写站（R343 A6）＝与既有单源对合，不复制**：按下臂
//!   [`super::dispatch::PRESS_VA`]／拖拽臂 [`super::dispatch::DRAG_VA`] 皆以
//!   M(+0x72c) 六槽（列主序 m[0]/m[3]/m[6]/m[1]/m[4]/m[7]＝
//!   0x72c/0x738/0x744/0x730/0x73c/0x748）由鼠标 `(mx,my)` 内联算
//!   `(u,v)` 填事件——公式逐位＝[`super::uv_to_world`]（HUD-W7 已消费）；
//!   R343 为其在档锚补强（拖拽事件码 0x10065 内联构造亦在档）。
//!
//! 转录口径：门序/钳制/触发点/环槽生命周期逐句；[`BASE_UPDATE_VA`]/
//! [`RESET_VA`]/[`BASE_UPD_VA`]/[`LIFE_STEP_VA`]/[`PING_STEP_VA`]/
//! [`PING_DUR_VA`] 六 op＝显式输入（体未转录沿留）；重建体 [`REBUILD_VA`]
//! 4414B 全链（基矩阵三项式/地形图 0x40000B/+0x1cc 贴图/视口四角）＝数据
//! 面在档，GPU 接线归渲染线（[`rebuild_trigger`] 只承载门）。验收＝
//! `tests/battle_hud_e0333m.rs`（钳制向量/触发门/环槽生命周期三支）＋
//! `tests/battle_hud_e0333n.rs`（R343 面向量）。

// ─────────────────────────
// 锚（字节钉）
// ─────────────────────────

/// CMinimap vt（E-0333 §Q2① 在档）。
pub const MINIMAP_VT: u32 = 0x6f99_244c;
/// vt 全镜像指令写站恰 2：{ctor 内 `C7 07`／第二站 `C7 06`}（操作数位
/// −2 换算＝探针 A1；第二站归属＝R343 A1 定谳＝[`DTOR_VA`] 析构体）。
pub const VT_WRITE_SITES: [u32; 2] = [0x6f38_2178, 0x6f38_7dfb];
/// `CMinimap::~CMinimap` 析构体 `FUN_6f387dd0`（非连续 636B 区间
/// `[0x6f387dd0..0x6f387ec8] ∪ [0x6f387ed0..0x6f388052]`；R343 A1）。
pub const DTOR_VA: u32 = 0x6f38_7dd0;
/// ping 元素类 RTTI 串址（`.?AUPing@@`@0x6fb8df0c；两表释放各恰 1 站）。
pub const PING_RTTI_ADDR: u32 = 0x6fb8_df0c;
/// ping 两表（计数/数组 dword 偏移；析构带 0x28 步遍历逐项释放）。
pub const PING_A_COUNT_OFF: u32 = 0x175;
pub const PING_B_COUNT_OFF: u32 = 0x17a;
/// Update／重建体／重建触发 vt 槽偏移。
pub const UPDATE_VA: u32 = 0x6f3a_45a0;
pub const REBUILD_VT_SLOT_OFF: u32 = 0xe4;
pub const REBUILD_VA: u32 = 0x6f39_a680;
/// 重建体内三基阵取核（A6 变换核；三站 E8 复核）。
pub const BASIS_FETCH_VA: u32 = 0x6f0d_3340;
/// Update 段 op 目标（显式输入——体未转录沿留）。
pub const BASE_UPDATE_VA: u32 = 0x6f0a_2300;
pub const RESET_VA: u32 = 0x6f39_13b0;
pub const BASE_UPD_VA: u32 = 0x6f0a_2780;
pub const LIFE_STEP_VA: u32 = 0x6f0c_ab90;
pub const PING_STEP_VA: u32 = 0x6f0c_aa90;
pub const PING_DUR_VA: u32 = 0x6f18_6590;
/// 地形图字节量／分配量（重建体 A2§7：512×512 单字节索引；+0x178!=0 时
/// 分段 16×0x100 行复制等价形）。
pub const TERRAIN_BYTES: u32 = 0x40000;
pub const TERRAIN_ALLOC: u32 = 0x40040;
/// ping 事件码（ClickEvent ctor `[+8]`；单源=`dispatch::ClickEventBlock`）。
pub const PING_EVENT_CODE: u32 = 0x1_0064;
/// 拖拽事件码（拖拽臂内联 DragEvent `[+8]`；R343 A6＝同 M(+0x72c) 公式）。
pub const DRAG_EVENT_CODE: u32 = 0x1_0065;
/// Update 隐藏门／贴图槽／ping 环 A 表门／A 表步进界／B 表基／脏旗。
pub const HIDDEN_GATE_OFF: u32 = 0xb0;
pub const TERRAIN_TEX_OFF: u32 = 0x1cc;
pub const PING_A_GATE_OFF: u32 = 0x189;
pub const PING_A_BASE_OFF: u32 = 0x176;
pub const PING_A_END_OFF: u32 = 0x280;
pub const PING_B_BASE_OFF: u32 = 0x17b;
pub const PING_DIRTY_OFF: u32 = 0x18a;
/// B 表步进界与槽数（R343 A2：`uVar1 < 0x2800` 步 0x28＝256 槽）。
pub const PING_B_END_OFF: u32 = 0x2800;
pub const PING_B_SLOT_COUNT: usize = 256;
/// B 表槽门域（`[+0]/[+0x20]/[+0x24]` 三非零才步；步后置脏旗无条件）。
pub const PING_B_GATE_TAIL_OFF: usize = 0x24;
/// Update 尾段（R343 A2）：视口指示门两读／视口更新体／脏旗域／画布提交。
pub const TAIL_MODE_QUERY_VA: u32 = 0x6f30_e9a0;
pub const TAIL_FLAG_HOST_OFF: u32 = 0x34;
pub const TAIL_FLAG_BIT_OFF: u32 = 0x24;
pub const VIEWPORT_UPDATE_VA: u32 = 0x6f3b_89f0;
pub const TAIL_DIRTY_OFF: u32 = 0x187;
pub const CANVAS_SUBMIT_VA: u32 = 0x6f0e_38a0;
/// 画布提交真目标 `FUN_6f0e3890`（14B 标脏转调→置需渲旗；R343 A4 勘正：
/// `FUN_6f0e38a0` 唯一 E8＝0x6f0e38be→本址；`0x6f0e3880`＝FUN_6f0e3870
/// 尾段内点非独立函数）。
pub const DIRTY_MARK_VA: u32 = 0x6f0e_3890;
/// 视口指示基矩阵槽（`+0x750..+0x770`；R343 A2 尾段）。
pub const VIEWPORT_MATRIX_OFF: u32 = 0x750;
/// ping 槽生命周期域（Update 伪码 dword 索引 ×4B：`[0]=obj`/`[1]=timer`/
/// `[6]=首翻旗`/`[7]=变体`/`[8]=活`；与根 [`super::PING_SLOT_X_OFF`] 系
/// Draw 读面 {+8 x,+c y,+10 z} 分域不重叠）。
pub const PING_LIFE_OBJ: usize = 0x00;
pub const PING_LIFE_TIMER: usize = 0x04;
pub const PING_LIFE_FIRST: usize = 0x18;
pub const PING_LIFE_VARIANT: usize = 0x1c;
pub const PING_LIFE_ALIVE: usize = 0x20;
/// dt 上钳（伪码 `if 2.0 <= f { f = 2.0 }`——仅上钳无下钳）。
pub const DT_CLAMP_MAX: f32 = 2.0;

// ─────────────────────────
// Update 站模型
// ─────────────────────────

/// ping 环生命周期槽（A 表 16 槽的 Update 域；Draw 读面域见根常量）。
#[derive(Debug, Clone, PartialEq)]
pub struct PingLifeSlot {
    pub obj: u32,
    pub timer: f32,
    pub first_flip: u32,
    pub variant: u32,
    pub alive: u32,
    /// 本步 op 审计（顺序固定）。
    pub ops: Vec<&'static str>,
}

/// Update 单步出口。
#[derive(Debug, Default, PartialEq)]
pub struct UpdateOutcome {
    /// 脉冲时钟累计值（钳后）。
    pub clock: f32,
    /// 本步早退（隐藏门命中∧基类更新返 0 支）。
    pub early_return: bool,
    /// 重建触发（贴图槽 0 → `[vt+0xe4]`）。
    pub rebuild_triggered: bool,
    /// ping 脏旗（任一槽生命周期步非零）。
    pub ping_dirty: bool,
    /// A 表槽步记录（槽序保持）。
    pub ping_slots: Vec<PingLifeSlot>,
}

/// Update 站（[`UPDATE_VA`] 逐句；显式输入：隐藏门值／基类更新活性／
/// 贴图槽／A 表门／ping 步与时长两原语。B 表同构＝调用方按同函数重复
/// 调用承载，基址差 [`PING_B_BASE_OFF`]−[`PING_A_BASE_OFF`]）。
pub fn minimap_update(
    clock: f32,
    dt: f32,
    hidden_gate: u32,
    base_update_alive: bool,
    terrain_tex: u32,
    ping_a_gate: u32,
    mut slots: Vec<PingLifeSlot>,
    ping_step_alive: &dyn Fn(u32, f32) -> bool,
    ping_duration: &dyn Fn(u32) -> f32,
) -> UpdateOutcome {
    // ① 脉冲时钟 `+=dt` 上钳 2.0f。
    let mut c = clock + dt;
    if DT_CLAMP_MAX <= c {
        c = DT_CLAMP_MAX;
    }
    let mut out = UpdateOutcome {
        clock: c,
        ..UpdateOutcome::default()
    };
    // ② 隐藏门：`([+0xb0]&3)==0` → 基类更新；返 0 → 早退。
    if hidden_gate & 3 == 0 && !base_update_alive {
        out.early_return = true;
        return out;
    }
    // ③ 重建触发：`[+0x1cc]==0 → [vt+0xe4]`（返 0 支=调用方沿留域）。
    if terrain_tex == 0 {
        out.rebuild_triggered = true;
    }
    // ④ ping 环 A 表（`[+0x189]` 门；16 槽×0x28 步至 0x280 界）。
    if ping_a_gate != 0 {
        for slot in slots.iter_mut() {
            if slot.obj == 0 || slot.alive == 0 {
                continue;
            }
            if ping_step_alive(slot.obj, dt) {
                out.ping_dirty = true;
            }
            slot.ops.push("life_step");
            let t = slot.timer - dt;
            slot.timer = t;
            if t < 0.0 {
                if slot.first_flip == 0 {
                    slot.first_flip = 1;
                    let variant = if slot.variant == 0 { 1 } else { 2 };
                    slot.timer = ping_duration(variant);
                    slot.ops.push("duration_refresh");
                } else {
                    slot.alive = 0;
                    slot.variant = 0;
                    slot.ops.push("slot_release");
                }
            }
        }
        out.ping_slots = slots;
    }
    out
}

/// 重建触发谓词（门承载：贴图槽 0 → `[vt+0xe4]`；重建体 4414B 数据面在档
/// e0333 增补 A2；GPU 接线归渲染线消费窗）。
pub fn rebuild_trigger(terrain_tex: u32) -> bool {
    terrain_tex == 0
}

/// B 表槽门（R343 A2 逐句）：`[+0]/[+0x20]/[+0x24]` 三非零才步；步后置
/// `[+0x18a]=1`（无条件——与 A 表「步返值门」不同型）。
pub fn ping_b_gate(obj: u32, alive: u32, tail: u32) -> bool {
    obj != 0 && alive != 0 && tail != 0
}

/// 析构释放序（[`DTOR_VA`] 逐句模型；审计 op 面）：复位主/次 vtable →
/// [`RESET_VA`] 释放资源 → 两 ping 表 0x28 步逐项释放 → 数组 `Ordinal_403`
/// 以 [`PING_RTTI_ADDR`] 释放。
pub fn dtor_release_ops() -> [&'static str; 5] {
    [
        "vt_primary_secondary_reset",
        "release_resources",
        "ping_tables_item_release_stride_0x28",
        "ordinal_403_ping_a",
        "ordinal_403_ping_b",
    ]
}

/// Update 尾段门（R343 A2）：`FUN_6f30e9a0()==0 ∨ !(旗位&1)` → 视口指示
/// 更新；`[+0x187]!=0` → 画布标脏提交。
pub fn update_tail_ops(
    mode_query_zero: bool,
    flag_bit_set: bool,
    dirty: bool,
) -> Vec<&'static str> {
    let mut ops = Vec::new();
    if mode_query_zero || !flag_bit_set {
        ops.push("viewport_update");
    }
    if dirty {
        ops.push("canvas_submit_dirty");
    }
    ops
}
