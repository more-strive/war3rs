/// fire 公共入口（CControl 槽4 vt+0x10；纯虚槽入口零直接调用方）。
pub const FIRE_ENTRY: u32 = crate::glue::evtchain::targets::FIRE_ENTRY;
/// fire 唯一下游桶走查。
pub const FIRE_WALK: u32 = crate::glue::evtchain::targets::FIRE_WALK;
/// 控件标准类别键（观察者桶键；0x40090064）。
pub const KEY_CONTROL: u32 = crate::glue::events::KEY_CONTROL_STANDARD;
/// 槽7 激活基体（this≠全局活动控件三步）。
pub const SLOT7_BODY: u32 = crate::glue::evtchain::targets::SLOT7_BODY;
/// Options OK=写偏好+音频应用（体 134B；E-0120② 定案）。
pub const OPTIONS_OK_HANDLER: u32 = crate::glue::cases::OPTIONS_OK_HANDLER;
/// OK 偏好大清单（FUN_6f29b260 3006B；逐项应用序=未决⑥沿留）。
pub const OPTIONS_OK_PREF_BODY: u32 = 0x6f29_b260;
/// OK 音频应用入口（FUN_6f29b6b0）→ 音效（FUN_6f3225f0）。
pub const OPTIONS_OK_AUDIO: u32 = 0x6f29_b6b0;
pub const AUDIO_APPLY: u32 = 0x6f32_25f0;
/// Cancel=放弃并回读（体 2093B；FUN_6f023e00 比较读+FUN_6f023240 条件重读
/// +FUN_6f0e3290 刷新；E-0120②/E-0121④）。
pub const OPTIONS_CANCEL_HANDLER: u32 = crate::glue::cases::OPTIONS_CANCEL_HANDLER;
pub const CANCEL_REFRESH: u32 = 0x6f0e_3290;
/// 退出链首体（MainMenu case0xc；终结语义=E-0121 未决②沿留）。
pub const EXIT_CHAIN: u32 = 0x6f05_7820;
/// 三 tab 核心（FUN_6f29cb60；E-0120③）。
pub const OPTIONS_TAB_CORE: u32 = 0x6f29_cb60;
/// 模式选择入口（SinglePlayer FUN_6f2e4580；E-0122②）。
pub const SP_MODE_SELECT: u32 = crate::glue::cases::FN_MODE_SELECT;
/// 点击音（E-0029 锚；Cancel 携点击音，E-0122）。
pub const CLICK_SOUND: u32 = crate::glue::cases::FN_CLICK_SOUND;
/// 注册对三步链（集挂/查名/分流——[`evtchain::targets`] 同值交叉锚）。
pub const CONTROL_SET_ADD: u32 = crate::glue::evtchain::targets::CONTROL_SET_ADD;
pub const FIND_CHILD: u32 = crate::glue::evtchain::targets::FIND_CHILD;
pub const FAMILY_ROUTER: u32 = crate::glue::evtchain::targets::FAMILY_ROUTER;
/// 观察者节点池/真表池全局（模型以单池承载）。
pub const NODE_POOL_GLOBAL: usize = crate::window::observer::targets::NODE_POOL;
/// 真表初值打包字（0x400；FUN_6f055d30 定案）。
pub const TABLE_INIT_PACKED: u32 = crate::window::observer::targets::TABLE_INIT_PACKED;
