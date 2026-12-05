//! UberSplat 地面叠层句柄（E-0264 增补节 ⑦；执行台 §4）。
//!
//! `FUN_6f65a0f0(ecx=unit)`：`FUN_6f677720(unit)` 清旧（释放；本地玩家可见位门分路＝另面）→
//! `cfg = FUN_6f326810(ecx=[unit+0x30])`（`FUN_6f327020(edx='uberSplat'@0x6f98a94c)` 查表未命中→0、
//! 命中→`[node+0x48]`）→ **`cfg==0` 止（只清旧、`unit+0x2d0` 不动）**→`FUN_6f666d50(unit,&out,0)`
//! 目标点（E-0254 原语）→`h = FUN_6f76d8d0(&out, cfg, 1)`→`[unit+0x2d0]=h`。
//!
//! `unit+0x2d0`＝叠层句柄：复位体 `FUN_6f67f060` 置 -1（t26）；`>=0` 显示站 `FUN_6f67c060`、-4 哨兵
//! setter `FUN_6f678150`（t35）＝另面。外观定义字段的值作显式输入（查表本体＝E-0333 H21）。

/// 叠层刷新体（FUN_6f65a0f0：ecx=unit）。
pub const FN_UBERSPLAT_REFRESH: u32 = 0x6f65_a0f0;
/// 清旧／释放（FUN_6f677720：`+0x2c u16 & 1<<([world+0x28]&0x1f)` 本地玩家可见位门分路）。
pub const FN_UBERSPLAT_CLEAR: u32 = 0x6f67_7720;
/// 配置读（FUN_6f326810：ecx=外观定义配置；未命中→0）。
pub const FN_UBERSPLAT_CONFIG: u32 = 0x6f32_6810;
/// 目标点原语（FUN_6f666d50(unit,&out,arg)——E-0254）。
pub const FN_TARGET_POINT: u32 = 0x6f66_6d50;
/// 叠层创建（FUN_6f76d8d0(&out,cfg,flag)：`FUN_6f764ac0` thunk）。
pub const FN_SPLAT_CREATE: u32 = 0x6f76_d8d0;
/// 外观定义键串 'uberSplat'@0x6f98a94c。
pub const STR_APPEARANCE_UBERSPLAT: u32 = 0x6f98_a94c;
/// 外观定义节点字段 `[node+0x48]`。
pub const APPEARANCE_FIELD_UBERSPLAT: u32 = 0x48;
/// 外观定义配置槽 `[unit+0x30]`。
pub const APPEARANCE_CONFIG_SLOT: u32 = 0x30;
/// 叠层句柄槽 `[unit+0x2d0]`。
pub const UNIT_FIELD_UBERSPLAT: u32 = 0x2d0;
/// 目标点实参（`push 0`）。
pub const TARGET_ARG: u32 = 0;
/// 创建实参（`push 1`）。
pub const CREATE_FLAG: u32 = 1;
/// 空句柄（复位体 FUN_6f67f060 置值，t26）。
pub const HANDLE_NONE: i32 = -1;

/// 叠层刷新的被调面（叠层对象系统＝render 装载域——显式供给）。
pub trait UberSplatIo {
    /// `FUN_6f677720(unit)`：清旧。
    fn clear_old(&mut self, unit: u32);
    /// `FUN_6f666d50(unit, &out, arg)`：目标点写入 `out`。
    fn target_point(&mut self, unit: u32, out: &mut [f32; 3], arg: u32);
    /// `FUN_6f76d8d0(&out, cfg, flag)`：创建，返回句柄。
    fn create(&mut self, point: &[f32; 3], splat_id: u32, flag: u32) -> u32;
}

/// 叠层刷新 `FUN_6f65a0f0(unit)`：清旧→门→目标点→创建→写 `unit+0x2d0`。
///
/// `cfg_value`＝`FUN_6f326810` 的返回值（查表未命中与节点 `+0x48` 为 0 同归 0——门为
/// `test edi,edi`）。目标点槽为栈上临时（引擎不预置；本面预置零）。
pub fn refresh(unit: u32, cfg_value: u32, slot_2d0: &mut i32, io: &mut impl UberSplatIo) {
    // 6f65a0fa call 0x6f677720
    io.clear_old(unit);
    // 6f65a0ff mov ecx,[esi+0x30]；6f65a102 call 0x6f326810；6f65a109 test edi,edi；6f65a10b je 止
    if cfg_value == 0 {
        return;
    }
    let mut out = [0.0f32; 3];
    // 6f65a10d push 0；6f65a10f lea eax,[ebp-0xc]；6f65a114 push eax；6f65a115 call 0x6f666d50
    io.target_point(unit, &mut out, TARGET_ARG);
    // 6f65a11a push 1；6f65a11c mov edx,edi；6f65a11e lea ecx,[ebp-0xc]；6f65a121 call 0x6f76d8d0
    let handle = io.create(&out, cfg_value, CREATE_FLAG);
    // 6f65a126 mov [esi+0x2d0],eax
    *slot_2d0 = handle as i32;
}
