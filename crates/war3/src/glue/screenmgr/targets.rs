/// 就绪门（FUN_6f06aef0；就绪位 `+0x48 & 2`）。
pub const FACTORY_GATE: u32 = crate::glue::gluemgr::FACTORY_GATE_VA;
/// 就绪位掩码（全局对象 +0x48 & 2）。
pub const READY_BIT: u32 = 2;
/// 工厂体（FUN_6f090750；`this+0x100` 构建器指针）。
pub const FACTORY_BODY: u32 = crate::glue::gluemgr::FACTORY_BODY_VA;
/// 构建器槽字段（this+0x100；装载路径细节=E-0059 未决⑥）。
pub const BUILDER_SLOT_FIELD: usize = 0x100;
/// 槽空惰性解析对（FUN_6f0516f0 + FUN_6f090e30）。
pub const LAZY_RESOLVE_A: u32 = 0x6f05_16f0;
pub const LAZY_RESOLVE_B: u32 = 0x6f09_0e30;
/// SetScreen 本体（ECX=屏枚举非 this、EDX 辅助参恒 0 观测）。
pub const SETSCREEN: u32 = crate::glue::setscreen::SETSCREEN_VA;
/// 无屏哨兵（构造初值/切屏中态）。
pub const NO_SCREEN: u32 = crate::glue::setscreen::NO_SCREEN;
/// SUSPEND 切屏挂起旗标（`or [0x6fb662e8],1` 位0）。
pub const SUSPEND_FLAG: u32 = crate::glue::setscreen::SUSPEND_FLAG_VA;
/// 当前屏全局（DAT_6fbba11c；CScreenFrame 槽28 写/槽29 清）。
pub const CURRENT_SCREEN_GLOBAL: usize = crate::glue::gluemgr::CURRENT_SCREEN_GLOBAL_VA as usize;
/// 卸载槽（slot54，vt+0xd8，实参 1；E-0008 旧屏卸载同槽）。
pub const UNLOAD_SLOT_VT_OFF: usize = 0xd8;
/// 延迟切屏字段（MainMenu +0x250 / Options +0x180；E-0121）。
pub const DELAYED_FIELD_MAIN: u32 = crate::glue::cases::DELAYED_SCREEN_FIELD_MAIN;
pub const DELAYED_FIELD_OPTIONS: u32 = crate::glue::cases::DELAYED_SCREEN_FIELD_OPTIONS;
/// 延迟切屏写函数（FUN_6f2e4470；MainMenu case0/4 用）。
pub const DELAYED_WRITE_FN: u32 = crate::glue::cases::FN_DELAYED_SCREEN_WRITE;
/// 延迟写守卫字段（this+0x5d0==0 门；E-0121 事实②）。
pub const DELAYED_GUARD_FIELD: usize = 0x5d0;
/// 延迟写前置注销（FUN_6f30fa20(0)×4）。
pub const DELAYED_UNREGISTER: u32 = 0x6f30_fa20;
/// 延迟写音频浮点 fire（事件 0x17 → +0x21c/0x10 → +0x220；E-0121②）。
pub const DELAYED_AUDIO_FIRE_EVENT: u32 = 0x17;
/// 全局切屏请求（DAT_6fb69028；MainMenu case0x16 写 2，FUN_6f2e2790 消费）。
pub const GLOBAL_SCREEN_REQUEST: usize = crate::glue::cases::GLOBAL_SCREEN_REQUEST_VA as usize;
/// Battle.net Gateways 延迟值哨兵（+0x250==0xf → 对话框链；沿留不实现）。
pub const DELAYED_BNET_GATEWAYS: u32 = 0xf;
/// CScreenFrame 构造（controls::CONTROL_FAMILY[7] 同址交叉锚）。
pub const SCREENFRAME_CTOR: u32 = 0x6f0c_9bf0;
