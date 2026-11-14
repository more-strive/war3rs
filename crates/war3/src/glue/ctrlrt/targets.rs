/// 域A set `FUN_6f0be2d0`（new=(cur|sticky|p)，变则尾跳 vt[60]）。
pub const DOM_A_SET: u32 = 0x6f0b_e2d0;
/// 域A clear `FUN_6f0bf2f0`（new=(~p & cur)|sticky，同尾跳 vt[60]）。
pub const DOM_A_CLEAR: u32 = 0x6f0b_f2f0;
/// 域B set `FUN_6f0be300`（同形 +0x1cc/+0x1d0，尾跳 vt[61]）。
pub const DOM_B_SET: u32 = 0x6f0b_e300;
/// 域B clear `FUN_6f0bf320`（新锚，同形）。
pub const DOM_B_CLEAR: u32 = 0x6f0b_f320;
/// 域A 读谓词 `FUN_6f0be360`（`((+0x1d4 & p)==p)`）。
pub const DOM_A_TEST: u32 = 0x6f0b_e360;
/// 域B 读谓词 `FUN_6f0be380`（`((+0x1cc & p)==p)`；E-0163「写传播」定性
/// 已由 E-0169 勘误为读谓词）。
pub const DOM_B_TEST: u32 = 0x6f0b_e380;

/// 按下位（域A bit2）set 体 `FUN_6f0bec20`（命中 set）。
pub const PRESS_SET: u32 = 0x6f0b_ec20;
/// 抬起位 clear 体 `FUN_6f0bedf0`。
pub const RELEASE_CLEAR: u32 = 0x6f0b_edf0;
/// 按住跟踪门 `FUN_6f0bedb0`（命中门 域B(8)∧域A(8)；抬起 clear）。
pub const HOLD_GATE: u32 = 0x6f0b_edb0;
/// MouseEnter `FUN_6f0beac0`（set 0x10 + fire 0x40090066 载荷1 +
/// FUN_6f09b830 光标/背景子件 52/53）。
pub const MOUSE_ENTER: u32 = 0x6f0b_eac0;
/// MouseLeave `FUN_6f0beb10`（对）。
pub const MOUSE_LEAVE: u32 = 0x6f0b_eb10;
/// MouseEnter fire 类别键（0x40090066；载荷 1/0）。
pub const HOVER_FIRE_KEY: u32 = 0x4009_0066;
/// MouseEnter fire 静态事件件（PTR_vftable_6fb664ec；载荷 _DAT_6fb664fc）。
pub const HOVER_FIRE_MIRROR: usize = 0x6fb6_64ec;
/// 激活显示态（域A bit1）微件对 `FUN_6f0bec00`/`FUN_6f0bec10` +
/// 公共包装 `FUN_6f0ae140`（汇编双分支立即数 2）；失活 clear 体
/// `FUN_6f0beba0`。
pub const ACTIVE_SET_A: u32 = 0x6f0b_ec00;
pub const ACTIVE_SET_B: u32 = 0x6f0b_ec10;
pub const ACTIVE_WRAPPER: u32 = 0x6f0a_e140;
pub const ACTIVE_CLEAR: u32 = 0x6f0b_eba0;
/// SetVisible(v,prop) `FUN_6f095350`（谓词→set/clear 域A 0x20）。
pub const SET_VISIBLE: u32 = 0x6f09_5350;
/// CEditBox 带内部位（域A bit6）体 `FUN_6f0b0660`。
pub const EDITBOX_INNER: u32 = 0x6f0b_0660;

/// 槽60 基体（E-0074 通知对基值）。
pub const SLOT60_BASE: u32 = 0x6f0b_efd0;
/// 槽61 基体。
pub const SLOT61_BASE: u32 = 0x6f0b_f010;
/// 槽60 基体中段 `FUN_6f0be4f0`（查询 `FUN_6f0566d0(0x40090068)` 非零 →
/// `DAT_6fb664c4=0x40090068` → vt[4] fire——焦点位处理→fire→尾跳槽66）。
pub const SLOT60_MID: u32 = 0x6f0b_e4f0;
/// 槽60 fire 类别键（0x40090068）。
pub const SLOT60_FIRE_KEY: u32 = 0x4009_0068;
/// 槽60 fire 静态事件件（&PTR_vftable_6fb664bc）。
pub const SLOT60_FIRE_MIRROR: usize = 0x6fb6_64bc;
/// 观察者查询体（FUN_6f0566d0；E-0102 事实④）。
pub const OBSERVER_QUERY: u32 = 0x6f05_66d0;
/// 槽66 基体（E-0101 可见性传播；[`evtchain::targets::SLOT66_BASE`] 同值）。
pub const SLOT66_BASE: u32 = crate::glue::evtchain::targets::SLOT66_BASE;
/// 槽67 基体（焦点位传播器；param 门极性 E-0169⑤ 定案）。
pub const SLOT67_BASE: u32 = crate::glue::evtchain::targets::SLOT67_BASE;
/// 活动控件全局（DAT_6fbb9d90；槽7 语义）。
pub const ACTIVE_CONTROL_GLOBAL: usize = crate::glue::evtchain::targets::ACTIVE_CONTROL_GLOBAL;

/// tooltip 挂接（槽34 起 `FUN_6f29f460`/槽35 撤 `FUN_6f292290`；
/// 内部体=E-0108 未决⑥，形状面）。
pub const TOOLTIP_START: u32 = crate::glue::controls::behavior::TOOLTIP_START;
pub const TOOLTIP_STOP: u32 = crate::glue::controls::behavior::TOOLTIP_STOP;
/// 槽59 点击音（Button/TextButton）与复选音（CheckBox）。
pub const CLICK_SOUND: u32 = crate::glue::controls::behavior::CLICK_SOUND;
pub const CHECK_SOUND: u32 = crate::glue::controls::behavior::CHECK_SOUND;
/// Button 槽3 状态写 `FUN_6f0be3a0(1)`（点击分发尾）。
pub const CLICK_STATE_WRITE: u32 = 0x6f0b_e3a0;
/// 槽3 点击分发键族（E-0108 事实④）。
pub const CLICK_KEY_SELF: u32 = crate::glue::controls::event_key::BUTTON_BASE_SELF; // 0x40060064
pub const CLICK_KEY_ACTIVATE: u32 = crate::glue::controls::event_key::CONTROL_ACTIVATE; // 0x40090069
/// 槽7 激活双侧通知槽位（vt+0x90/0x94）。
pub const SLOT36_ACTIVATE_VT: usize = crate::glue::evtchain::targets::SLOT36_ACTIVATE_VT;
pub const SLOT37_DEACTIVATE_VT: usize = crate::glue::evtchain::targets::SLOT37_DEACTIVATE_VT;

// ---- 通知域字段偏移（E-0169 ①） ----
pub const OFF_DOM_B_CUR: usize = 0x1cc;
pub const OFF_DOM_B_STICKY: usize = 0x1d0;
pub const OFF_DOM_A_CUR: usize = 0x1d4;
pub const OFF_DOM_A_STICKY: usize = 0x1d8;
/// CListBoxWar3 行帧数组（+0x224/+0x228=槽72；E-0169 ⑦——列表框细节沿留）。
pub const OFF_ROW_FRAMES: [usize; 2] = [0x224, 0x228];
/// 装配链位 FDF 旗标字（+0x18c 的 0x200/0x400 条件置/清；域B bit9/10）。
pub const OFF_FDF_FLAG_WORD: usize = 0x18c;
/// Hilighted 高亮贴图名表锚（CListBoxWar3 槽63 DAT_6f95cbc4）。
pub const HILIGHT_NAME_TABLE: u32 = 0x6f95_cbc4;
