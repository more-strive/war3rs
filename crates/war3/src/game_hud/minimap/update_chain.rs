//! 小地图 Update 站与重建触发（E-0333 增补（HUD-EV11，2026-12-14·对局台账
//! R337）面 A 消费；HUD-PRESENT-W 纯消费写码窗 R340；零 REA job、零
//! War3.exe 启动/attach、零运行期探针）。
//!
//! 证据锚（`docs/evidence/e0333.md`「增补（HUD-EV11）」节 A1/A3；验收向量
//! ＝`evidence/summaries/e0333m-hud-present-ev.txt`；模型来源＝probe_e0333m
//! ＋REA ev59-a raw 伪码）：
//! - **vt 写站恰 2**（[`VT_WRITE_SITES`]：ctor 内 `C7 07` 0x6f382178／第二
//!   站 `C7 06` 0x6f387dfb——第二站归属＝增补未决① 沿留）。
//! - **Update [`UPDATE_VA`]（659B/37 块）**：脉冲时钟（[`super::PULSE_TIME_OFF`]
//!   `[+0x404]`）`+=dt` **上钳 2.0f**（仅上钳无下钳）；隐藏门
//!   [`HIDDEN_GATE_OFF`] `[+0xb0]&3` → 基类更新返 0 早退；**重建触发
//!   `[+0x1cc]==0 → [vt+0xe4]`**（返 0 → [`RESET_VA`]；否则
//!   [`BASE_UPD_VA`]＋双 [`LIFE_STEP_VA`] thunk）；ping 环 A 表
//!   [`PING_A_GATE_OFF`] 门——16 槽×[`super::PING_SLOT_STRIDE`]（0x280
//!   界）：每活槽 [`PING_STEP_VA`](obj,dt)（非零 → 脏旗 [`PING_DIRTY_OFF`]
//!   `[+0x18a]`=1）＋ `timer −= dt`；`timer<0`：首翻旗 0 → 置 1＋按变体域
//!   取 1/2 → [`PING_DUR_VA`] 重取时长；否则清活清变体。B 表
//!   [`PING_B_BASE_OFF`] 同构（伪码截断＝结构登记面）。
//! - **ClickEvent ctor 面**＝单源在 [`super::dispatch::ClickEventBlock`]
//!   （HUD-W7 F2 已消费「ctor `+0x24` 不写」）；本件不复制（CONVENTIONS §6
//!   单源原则——R337 A1 vt 写站恰 1 复核为其在档锚补强）。
//!
//! 转录口径：门序/钳制/触发点/环槽生命周期逐句；[`BASE_UPDATE_VA`]/
//! [`RESET_VA`]/[`BASE_UPD_VA`]/[`LIFE_STEP_VA`]/[`PING_STEP_VA`]/
//! [`PING_DUR_VA`] 六 op＝显式输入（体未转录沿留）；重建体 [`REBUILD_VA`]
//! 4414B 全链（基矩阵三项式/地形图 0x40000B/+0x1cc 贴图/视口四角）＝数据
//! 面在档，GPU 接线归渲染线（[`rebuild_trigger`] 只承载门）。验收＝
//! `tests/battle_hud_e0333m.rs`（钳制向量/触发门/环槽生命周期三支）。

// ─────────────────────────
// 锚（字节钉）
// ─────────────────────────

/// CMinimap vt（E-0333 §Q2① 在档）。
pub const MINIMAP_VT: u32 = 0x6f99_244c;
/// vt 全镜像指令写站恰 2：{ctor 内 `C7 07`／第二站 `C7 06`}（操作数位
/// −2 换算＝探针 A1；第二站归属＝增补未决① 沿留）。
pub const VT_WRITE_SITES: [u32; 2] = [0x6f38_2178, 0x6f38_7dfb];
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
/// Update 隐藏门／贴图槽／ping 环 A 表门／A 表步进界／B 表基／脏旗。
pub const HIDDEN_GATE_OFF: u32 = 0xb0;
pub const TERRAIN_TEX_OFF: u32 = 0x1cc;
pub const PING_A_GATE_OFF: u32 = 0x189;
pub const PING_A_BASE_OFF: u32 = 0x176;
pub const PING_A_END_OFF: u32 = 0x280;
pub const PING_B_BASE_OFF: u32 = 0x17b;
pub const PING_DIRTY_OFF: u32 = 0x18a;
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
