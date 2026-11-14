/// ① CFrame +0x148/+0x154 两对链表头消费方（收窄：非帧树子容器；
/// 本面闭合析构摘链侧）。
pub const SIBLING_CHAIN_CONSUMERS: [usize; 2] = [0x148, 0x154];
/// ② CLayer+0x78 第二对链表头消费方。
pub const CLAYER_CHAIN2_CONSUMER: usize = 0x78;
/// ③ FUN_6f2e2fc0 体（重载配套注册表通道）。
pub const INI_RELOAD_REGISTRY_PATH: u32 = 0x6f2e_2fc0;
/// ④ 6f2f0860 的 param_2 与 6f18b1c0 直接解析变体域语义。
pub const INI_THIRD_ENTRY_PARAM2_UNRESOLVED: u32 = 0x6f2f_0860;
/// ⑤ CFrame ctor 6f0bc420（GS cookie 子）与拆卸带逐体。
pub const CFRAME_GS_CTOR: u32 = 0x6f0b_c420;
/// AddChild 通知体与条件重排（E-0017 残沿⑤前半）。
pub const ADD_CHILD_NOTIFY_BODY: u32 = 0x6f09_c7e0;
/// 通知 fade/blob 计数位（+0x178/+0x17c/+0x188 置 1 语义）。
pub const NOTIFY_FADE_FIELDS: [usize; 3] = [0x178, 0x17c, 0x188];
/// Storm provider 表（0x15041000-0x15041030 thunk 逐项身份）。
pub const STORM_PROVIDER_TABLE: (usize, usize) = (0x1504_1000, 0x1504_1030);
/// Ordinal_421 flags bit7（0x80 自身位未在解码窗消费）。
pub const ORDINAL_421_FLAG_BIT7: u32 = 0x80;
/// 注册表 blob 第二 int（**已证·勘正** e0017v 事实V-B：=网关选中索引
/// 初值→对象+0x04，非计数；常量名保留历史，语义以注释为准）。
pub const REGISTRY_BLOB_SECOND_INT: &str = "local_250=INTSTR02→对象+0x04 选中索引";
