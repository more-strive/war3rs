/// 公共头 `FUN_6f09c700`：名字哈希桶表（DAT_6fbb9dc0/9dc8）查/建后
/// node[6]=this——FDF 节点→屏幕持有者登记（与查名步进器两表并存，E-0163 ②）。
pub const HOLDER_REGISTER: u32 = 0x6f09_c700;
/// 屏幕持有者登记桶表/掩码全局（DAT_6fbb9dc0/DAT_6fbb9dc8）。
pub const HOLDER_BUCKET_TABLE: usize = 0x6fbb_9dc0;
pub const HOLDER_BUCKET_MASK: usize = 0x6fbb_9dc8;
/// 持有者节点 [6]=屏幕（dword idx 6）。
pub const HOLDER_NODE_SCREEN: usize = 6;

/// helper 三参变体 `FUN_6f2c3840(名,id,使能态)`：查名+注册+vt+0x10c(使能)
/// +FUN_6f7c0920 音频挂接（MainMenu/BNMain 用）。
pub const HELPER_THREE_PARAM: u32 = 0x6f2c_3840;
/// helper 变体 `FUN_6f2c38c0(名,id)`：查名+注册（无使能位；SP 用）。
pub const HELPER_NO_ENABLE: u32 = 0x6f2c_38c0;
/// 音频挂接 `FUN_6f7c0920`（CControlSet 集加挂；E-0101 事实①——E-0070
/// 「音频挂接」假设已由 E-0163 勘误为 CControlSet 挂链）。
pub const CONTROL_SET_ADD: u32 = 0x6f7c_0920;
/// 事件注册原语 `FUN_6f0bf020(id, 屏, 1)`（0x40090064 标准通道）。
pub const EVENT_REGISTER: u32 = 0x6f0b_f020;
/// 列族注册原语 `FUN_6f0ac5f0`（0x400c0064；SS 列族/TeamsButton）。
pub const EVENT_REGISTER_COLUMN: u32 = 0x6f0a_c5f0;
/// 禁用/显示调用形状（vt+0x10c / vt+0xd0；SS ReplaySavedButton）。
pub const VT_ENABLE_OFF: usize = 0x10c;
pub const VT_SHOW_OFF: usize = 0xd0;

/// **Hilighted 装载表 @0x6f95cbc0**：8B 记录对 `{dword 名指针, dword 值}`，
/// 恰 2 条 +NULL 名指针终止（E-0163 ③）。表头名串 "Hilighted"@0x6f95cbd8、
/// "Disabled"@0x6f95cbe4。
pub const HILIGHT_TABLE_VA: u32 = 0x6f95_cbc0;
pub const HILIGHT_NAME_VA: u32 = 0x6f95_cbd8;
pub const DISABLED_NAME_VA: u32 = 0x6f95_cbe4;
/// 表记录值：Hilighted→0x64(100)、Disabled→0x65(101)。
pub const SKIN_VALUE_HILIGHTED: u32 = 0x64;
pub const SKIN_VALUE_DISABLED: u32 = 0x65;
/// 槽63 遍历体 `FUN_6f0bf210`（do-while：i*8 步进，终止查 PTR[i*2]==0）。
pub const SKIN_TABLE_WALK: u32 = 0x6f0b_f210;
/// intern 登记体 `FUN_6f18e490`（Ordinal_590 取键→FUN_6f18dc30 GetOrAdd→
/// node[0]=键；node[5] 变更释放旧柄+intern 新串；node[6]=值）。
pub const SKIN_INTERN: u32 = 0x6f18_e490;
/// 0x18 带 GetOrAdd `FUN_6f18dc30`（与 E-0149 五孪生同构异带）。
pub const SKIN_GET_OR_ADD: u32 = 0x6f18_dc30;
/// 版本化资产名格式（E-0166 ①：WarCraftIIILogo "MainMenuLogo_V%d" 经
/// FUN_6f324ad0→vt+0xe8 安装）。
pub const LOGO_INSTALL_VT_OFF: usize = 0xe8;
/// BattleNet 可用门 `FUN_6f029ab0`（返回值业务名=未决②沿留）。
pub const BATTLE_NET_GATE: u32 = 0x6f02_9ab0;
