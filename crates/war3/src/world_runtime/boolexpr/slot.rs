//! 过滤／枚举上下文槽号（C7／Z6；静态摘要 §8「取值原生→槽号」——vm 惰建→
//! push idx→读顶）。被枚举物经 VM 槽栈入槽，过滤式 vt+0x78 求值期间在栈。

/// GetTriggeringTrigger（TriggerEvaluate／TriggerExecute／分发站压槽 2）。
pub const TRIGGERING_TRIGGER: u32 = 2;
/// GetFilterUnit（组枚举回调 `push(vm,7,引用,0)`）。
pub const FILTER_UNIT: u32 = 7;
/// GetFilterPlayer（ForceEnumPlayers 体 `push(vm,8,玩家)`）。
pub const FILTER_PLAYER: u32 = 8;
/// GetFilterDestructable（可破坏物枚举回调压槽 9）。
pub const FILTER_DESTRUCTABLE: u32 = 9;
/// GetEnumUnit（ForGroup 逐成员回调压槽 0xa）。
pub const ENUM_UNIT: u32 = 10;
/// GetEnumPlayer（ForForce 逐玩家压槽 0xb）。
pub const ENUM_PLAYER: u32 = 11;
/// GetEnumDestructable（可破坏物枚举动作侧压槽 0xc）。
pub const ENUM_DESTRUCTABLE: u32 = 12;
/// GetEnumItem（物品枚举动作侧压槽 0xd）。
pub const ENUM_ITEM: u32 = 13;
/// GetFilterItem（物品枚举回调压槽 0xe）。
pub const FILTER_ITEM: u32 = 14;
