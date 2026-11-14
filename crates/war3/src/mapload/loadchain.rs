//! 装载序静态契约地址锚表（E-0212 事实A；运行期编排面见 [`loadchain_flow`]）。

/// A1：启动 wrapper（FUN_6f2d7c70 → FUN_6f2c4c30 尾缀分流）。
pub const FN_LAUNCH_WRAPPER: u32 = 0x6f2d7c70;
/// A1：E-0190 启动装载消费体（非录像名 → 版本探测 → 请求发起）。
pub const FN_LOADFILE_CONSUMER: u32 = 0x6f2c4c30;
/// A1-2：请求全局带落桩（旗标 DAT_6fbe5248/路径 DAT_6fbe5250）。
pub const FN_REQUEST_SETUP: u32 = 0x6f2876a0;
/// A1-2：地图路径全局（260B 栈规约）。
pub const GLOBAL_MAP_PATH: u32 = 0x6fbe5250;
/// A1-3：地图信息块装配（路径尾缀规范化 + 装载核入口）。
pub const FN_INFO_BLOCK: u32 = 0x6f287510;
/// A1-5：会话请求登记（失败面锚点①：Ordinal_289 查档失败即返 0）。
pub const FN_SESSION_REQUEST: u32 = 0x6f2850c0;
/// A2-6：启动体（表派发；失败面锚点②：路径空 ∨ 289 失败 → 失败块）。
pub const FN_START_BODY: u32 = 0x6f2848d0;
/// A2-7：装载核（8 文件双校验 + war3map 前缀 + common.j/blizzard.j 装载）。
pub const FN_LOAD_CORE: u32 = 0x6f1c60a0;
/// A2-8：世界启动编排。
pub const FN_WORLD_START: u32 = 0x6f1c5bb0;
/// A2-9：世界初始化（.w3e 地形走查 + w3i 旗标段）。
pub const FN_WORLD_INIT: u32 = 0x6f76e960;
/// A3-10：嵌套 MPQ 开档（.w3m/.w3x/.w3n 尾缀分流；失败面锚点③）。
pub const FN_NESTED_OPEN: u32 = 0x6f6f1060;
/// A3-11：`<前缀>.wts` 串表装载（BOM 剥离 + 状态机）。
pub const FN_WTS_LOADER: u32 = 0x6f6d7e70;
/// A3-12：war3map.* 走查引擎（存在判定 288/289 → 装载 279/281）。
pub const FN_WALK_ENGINE: u32 = 0x6f702d60;
/// A3-13：w3i 解析核（version 先读；版本门 >25 失败）。
pub const FN_W3I_PARSER: u32 = 0x6f708620;
/// A4-14：rotate<<3 哈希编排（`"war3map"+ext` 逐文件装载）。
pub const FN_ROTATE_HASH_ORCH: u32 = 0x6f1c07e0;
/// A4-14：rotate 哈希单体（`Ordinal_578 "%s%s"` 拼装载名）。
pub const FN_ROTATE_HASH_UNIT: u32 = 0x6f1c0710;
/// A4-15：SHA-1 编排。
pub const FN_SHA1_ORCH: u32 = 0x6f1cce00;
/// A4-15：SHA-1 单体（FUN_6f02b540 0x40 块流 update）。
pub const FN_SHA1_UNIT: u32 = 0x6f1ccd70;
/// A5：扩展名槽表首址（16B 间隔）。**字节实况 4 槽**（本刀零桥直读勘正
/// e0212.md A5「8 槽」描述）：.w3e/.doo/.w3b/.w3a @0x6f965e58/68/78/88；
/// 其后相邻串（'Human'/'tElf'/'Demon'/campaign 路径）非本表。8 扩展名
/// **校验集**（CHECKSUM_EXTS）证据=A4 编排 8 引用站（行为事实），
/// .wpm/.w3u/.w3d/.w3q 的引用体 VA 归后续消费刀核对。
pub const EXT_TABLE: u32 = 0x6f965e58;
/// A5：拼装格式串 `"%s%s"`。
pub const STR_FMT_SSS: u32 = 0x6f952d1c;
/// A5：基名 `"war3map"`。
pub const STR_WAR3MAP: u32 = 0x6f950d34;
/// A5：串表扩展名 `".wts"`（FUN_6f6d7e70 附加串）。
pub const STR_WTS_EXT: u32 = 0x6fa522ec;
