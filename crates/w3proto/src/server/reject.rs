//! 拒因词表（G3 破坏物下行刀自 server.rs 按职责迁出——server.rs 顶 800
//! 行硬上限，第二百八十六刀 supply.rs 同型拆分；路径经 server.rs
//! re-export 保持 `crate::RejectCode` 不变）。编解码与 tag 表仍留
//! server.rs 单点。

/// 命令被拒的**原因码**（服务器 → 客户端）。
///
/// 为什么需要这条消息：上行命令是"发出去没回音"的单向流，客户端**无法**从快照
/// 推断"这条命令是被拒了、还是还没生效"。缺了它，所有输入侧的失败在玩家眼里
/// 都长成同一个样子——点了没反应。它只带原因码、不回显单位 id：
/// 客户端自己知道刚点了谁，回显只是白占带宽。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RejectCode {
    /// 不是你的单位（所有权红线）
    NotYourUnit,
    /// 命令序号不递增（重复投递/乱序/重放）
    StaleSeq,
    /// 本 tick 命令配额已满
    Budget,
    /// 目标点在地图之外
    OutOfBounds,
    /// 单位已阵亡
    UnitDead,
    /// 单位不存在（可能已被清理）
    NoSuchUnit,
    /// 该玩家不在本对局
    NotInMatch,
    /// 目标不可见（隐身/雾外/残影/不存在——**刻意同码不区分**：
    /// 客户端能靠"哪种拒绝"探测出"这个 id 存在但隐身"，本身就是情报）
    UnseenTarget,
    /// 施法五闸任一不过（施法中断/冷却/法力/目标已死/超距——**同码不分类**，
    /// 理由同上：分类即让客户端拿到"你现在缺蓝还是目标太远"的免费探针）
    CastRejected,
    /// 购买规则不满足；不区分不存在、无权限、距离、库存等内部原因。
    BuyRejected,
    /// 用物品规则不满足（空槽/物品无主动/目标不可用——类内不细分，
    /// 理由同上）。与购买分码：类间分码防探测，类内同码不给探针
    UseItemRejected,
    /// 座位非真人控制（AI 接管/脚本翻控）——该座不再受理玩家命令。
    /// 不属探测面：座位控制权是公开信息（原版 UI 里看得见）
    NotUserControlled,
}

impl RejectCode {
    pub(super) fn tag(self) -> u8 {
        match self {
            RejectCode::NotYourUnit => 1,
            RejectCode::StaleSeq => 2,
            RejectCode::Budget => 3,
            RejectCode::OutOfBounds => 4,
            RejectCode::UnitDead => 5,
            RejectCode::NoSuchUnit => 6,
            RejectCode::NotInMatch => 7,
            RejectCode::UnseenTarget => 8,
            RejectCode::CastRejected => 9,
            RejectCode::BuyRejected => 10,
            RejectCode::UseItemRejected => 11,
            RejectCode::NotUserControlled => 12,
        }
    }

    pub(super) fn from_tag(t: u8) -> Option<Self> {
        Some(match t {
            1 => RejectCode::NotYourUnit,
            2 => RejectCode::StaleSeq,
            3 => RejectCode::Budget,
            4 => RejectCode::OutOfBounds,
            5 => RejectCode::UnitDead,
            6 => RejectCode::NoSuchUnit,
            7 => RejectCode::NotInMatch,
            8 => RejectCode::UnseenTarget,
            9 => RejectCode::CastRejected,
            10 => RejectCode::BuyRejected,
            11 => RejectCode::UseItemRejected,
            12 => RejectCode::NotUserControlled,
            _ => return None,
        })
    }

    /// 给玩家看的一行说明。**刻意用 ASCII**：窗口侧用的是 Bevy 自带字体，
    /// 没有 CJK 字形，中文会渲染成一排方框（HUD 因此全 ASCII）。
    pub fn text(self) -> &'static str {
        match self {
            RejectCode::NotYourUnit => "not your unit",
            RejectCode::StaleSeq => "stale order seq",
            RejectCode::Budget => "order budget for this tick",
            RejectCode::OutOfBounds => "target out of map",
            RejectCode::UnitDead => "unit is dead",
            RejectCode::NoSuchUnit => "no such unit",
            RejectCode::NotInMatch => "not in this match",
            RejectCode::UnseenTarget => "target not visible",
            RejectCode::CastRejected => "cannot cast",
            RejectCode::BuyRejected => "cannot buy",
            RejectCode::UseItemRejected => "cannot use item",
            RejectCode::NotUserControlled => "seat not player-controlled",
        }
    }
}
