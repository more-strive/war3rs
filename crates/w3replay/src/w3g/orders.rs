//! 动作语义层（4.3 驱动刀的语义半）：五形技能动作（0x10..0x14）的
//! ItemID 解码 + 标准化 APM 分类。
//!
//! **数值 ItemID 表**出处：action 文档 v1.01 §4.2（「？？ 0D 00」形 = 引擎
//! 内建指令；字符串形 = 技能 4CC，如 AHbz）。本层只解码通用移动/战斗/
//! 物品槽族——技能 4CC 的语义路由在模拟侧（3.11b：order 串真值源 =
//! aord=Profile 段 Order= 键），此处透传 4CC 原文。
//!
//! **标准化 APM**（文档 §1.1「Standardized APMs」——社区跨工具可比口径）：
//! 只数游戏内动作（不含聊天/地图信号）；0x16 改选的 deselect→select
//! **同一命令块内紧邻配对**只计一次（引擎自动生成的换选惯用法）；
//! 暂停/恢复/菜单/作弊族不计；0x19 选子组按文档 [APM?] TODO 记档为不计。
//! 逐玩家各持一个 [`ApmCounter`]（配对状态是玩家内序列性质）。

use super::W3gAction;

/// 数值 ItemID（小端 u32，形如 0x0D00_0003）的语义档。
/// 字符串形（四可打印字符）用 [`OrderKind::Ability`] 透传 4CC。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderKind {
    /// 03——右键（上下文智能令：移动/攻击/采集……语义由目标定，引擎侧解）
    RightClick,
    /// 04——停止
    Stop,
    /// 08——取消（训练/研究，常前导 ESC）
    Cancel,
    /// 0C——设集结点
    SetRally,
    /// 0F——攻击
    Attack,
    /// 10——攻击地面
    AttackGround,
    /// 12——移动
    Move,
    /// 16——巡逻
    Patrol,
    /// 19——站定
    Hold,
    /// 21——递/丢物品（0x13 形专属）
    GiveItem,
    /// 22..=27——换物品槽 {7,8,4,5,1,2}（slot 号 = 引擎槽位 1 基）
    SwapItemSlot(u8),
    /// 28..=2D——用物品槽 {7,8,4,5,1,2}
    UseItemSlot(u8),
    /// 31——交还资源
    ReturnResources,
    /// 32——采矿（食尸鬼伐木）
    Harvest,
    /// 字符串 4CC 技能（如 AHbz）——语义路由归模拟侧（3.11b order 串）
    Ability([u8; 4]),
    /// 数值形但不在本表——记 raw（§4.2 长尾：英雄/兵种技能的数值 id，
    /// 驱动器接真值源时扩充此表即可）
    NumericUnknown(u32),
}

/// 一次技能形动作的语义投影（0x10..0x14 之外的动作为 None——
/// 选择/界面族不产生世界指令）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrderInfo {
    pub kind: OrderKind,
    /// AbilityFlags（0x10..0x14 载荷首 word——shift 排队位 0x01 等）
    pub flags: u16,
    /// 目标点（0x11+：世界坐标，IEEE f32 对）
    pub point: Option<(f32, f32)>,
    /// 目标对象对（0x12+：objectID1/2；0xFFFFFFFF = 无对象）
    pub target: Option<(u32, u32)>,
    /// 物品对象对（0x13 专属：被递/丢的物品）
    pub item: Option<(u32, u32)>,
}

/// 数值 ItemID → 语义档（§4.2 表）。**族前缀真语料定案**（第一百零五刀）：
/// 引擎内建指令的 ItemID = `0x000D_NNNN`（LE 字节 `[NN,NN,0D,00]`——
/// 文档「？？ 0D 00」形）：高 u16 恒 0x000D、低 u16 是指令码。
/// 四十一刀转录成 `0x0D00_NNNN` 是语料缺席期的字节序误读——真局
/// 直方图一次照亮（右键 0x000D0003 ×3986 / 停止 0004 / 攻击 000F……），
/// 16 位码口径同时容纳 0x0208/0x022E 长尾（原表 8 位低字节装不下）。
fn order_kind(item_id: u32) -> OrderKind {
    // 字符串形：四字节全可打印 → 4CC 技能
    let b = item_id.to_le_bytes();
    if b.iter().all(|c| c.is_ascii_graphic()) {
        return OrderKind::Ability(b);
    }
    let code = item_id & 0xFFFF;
    match (item_id & 0xFFFF0000, code) {
        (0x000D_0000, 0x03) => OrderKind::RightClick,
        (0x000D_0000, 0x04) => OrderKind::Stop,
        (0x000D_0000, 0x08) => OrderKind::Cancel,
        (0x000D_0000, 0x0C) => OrderKind::SetRally,
        (0x000D_0000, 0x0F) => OrderKind::Attack,
        (0x000D_0000, 0x10) => OrderKind::AttackGround,
        (0x000D_0000, 0x12) => OrderKind::Move,
        (0x000D_0000, 0x16) => OrderKind::Patrol,
        (0x000D_0000, 0x19) => OrderKind::Hold,
        (0x000D_0000, 0x21) => OrderKind::GiveItem,
        // 换槽 22..=27 ↔ 槽 {7,8,4,5,1,2}（§4.2 原表顺序）
        (0x000D_0000, 0x22..=0x27) => {
            OrderKind::SwapItemSlot([7, 8, 4, 5, 1, 2][code as usize - 0x22])
        }
        // 用槽 28..=2D ↔ 同一槽表
        (0x000D_0000, 0x28..=0x2D) => {
            OrderKind::UseItemSlot([7, 8, 4, 5, 1, 2][code as usize - 0x28])
        }
        (0x000D_0000, 0x31) => OrderKind::ReturnResources,
        (0x000D_0000, 0x32) => OrderKind::Harvest,
        _ => OrderKind::NumericUnknown(item_id),
    }
}

/// 五形技能动作（0x10..0x14）→ 语义投影。载荷布局（41 刀长度表的字段面）：
/// word flags + dword ItemID + dword unkA + dword unkB [+ X/Y(0x11+)]
/// [+ 对象对(0x12+)] [+ 目标对象对 + 物品对象对(0x13)] [+ 双点位双 ID(0x14)]
pub fn order_of(action: &W3gAction<'_>) -> Option<OrderInfo> {
    let p = action.payload;
    let base = match action.id {
        0x10 => 14,
        0x11 => 22,
        0x12 => 30,
        0x13 => 38,
        0x14 => 43,
        _ => return None,
    };
    debug_assert_eq!(p.len(), base, "长度表保证五形载荷恰为文档定长");
    if p.len() < 14 {
        return None; // 防御：fuzz 变异体不走 parse_actions 成功路径后不会到这
    }
    let flags = u16::from_le_bytes([p[0], p[1]]);
    let item_id = u32::from_le_bytes([p[2], p[3], p[4], p[5]]);
    let f32_at = |off: usize| f32::from_le_bytes(p[off..off + 4].try_into().unwrap());
    let u32_at = |off: usize| u32::from_le_bytes(p[off..off + 4].try_into().unwrap());
    let mut info = OrderInfo {
        kind: order_kind(item_id),
        flags,
        point: None,
        target: None,
        item: None,
    };
    if action.id >= 0x11 {
        info.point = Some((f32_at(14), f32_at(18)));
    }
    if action.id >= 0x12 {
        info.target = Some((u32_at(22), u32_at(26)));
    }
    if action.id == 0x13 {
        info.item = Some((u32_at(30), u32_at(34)));
    }
    Some(info)
}

/// 逐玩家**选区跟踪器**（4.3 驱动器的归因半）：RTS 录像的命令动作
/// （0x10..0x14）本身不带执行单位——单位在选择族动作里，命令作用于
/// **当前选区**。状态机按动作序维护选区，[`SelectionTracker::primary`]
/// 即命令的归因单位（英雄局选区几乎恒单元素；多选时引擎对全选区下发，
/// 取首个记假设档）。
///
/// 语义（社区口径 + 驱动 v1 假设档，见各分支注释）：
/// - 0x16 mode1 = 增选、mode2 = 去选（引擎 deselect→select 紧邻对的
///   净效果 = 换选，增/减语义对单元素选区等价于替换）；
/// - 0x17 编组：记组表（不清选区）；0x18 选组：选区换为该组内容；
/// - 0x19 选子组：聚焦到载荷里的那个对象对。
#[derive(Debug, Default)]
pub struct SelectionTracker {
    selection: Vec<(u32, u32)>,
    groups: std::collections::BTreeMap<u8, Vec<(u32, u32)>>,
}

/// 0x16/0x17 载荷共用形：`1 模式/组号 + 2 计数 n + n×8 对象对`。
/// 返回 (模式/组号, 计数, 对象对表)
fn pairs_payload(payload: &[u8]) -> Option<(u8, u16, ObjectPairs)> {
    if payload.len() < 3 {
        return None;
    }
    let tag = payload[0];
    let n = u16::from_le_bytes([payload[1], payload[2]]) as usize;
    let body = payload.get(3..3 + n * 8)?;
    let mut pairs = ObjectPairs::with_capacity(n);
    for c in body.as_chunks::<8>().0 {
        let a = u32::from_le_bytes([c[0], c[1], c[2], c[3]]);
        let b = u32::from_le_bytes([c[4], c[5], c[6], c[7]]);
        pairs.push((a, b));
    }
    Some((tag, n as u16, pairs))
}

/// 对象对表（war3 录像里的 (对象类型, 对象实例) 双 u32——选择/编组族载荷
/// 的基本单位）。别名只为签名可读（type_complexity）
type ObjectPairs = Vec<(u32, u32)>;

impl SelectionTracker {
    /// 喂一条动作（只消费选择族；其余动作原样穿过不动状态）
    pub fn feed(&mut self, action: &W3gAction<'_>) {
        match action.id {
            0x16 => {
                let Some((mode, _, pairs)) = pairs_payload(action.payload) else {
                    return;
                };
                match mode {
                    0x01 => {
                        // 增选：去重追加
                        for p in pairs {
                            if !self.selection.contains(&p) {
                                self.selection.push(p);
                            }
                        }
                    }
                    0x02 => {
                        // 去选
                        self.selection.retain(|s| !pairs.contains(s));
                    }
                    _ => self.selection = pairs, // 未知模式：按整替处理
                }
            }
            0x17 => {
                let Some((group, _, pairs)) = pairs_payload(action.payload) else {
                    return;
                };
                self.groups.insert(group, pairs);
            }
            0x18 => {
                let Some(group) = action.payload.first() else {
                    return;
                };
                // 未知组号：清空选区（无法归因，宁可保守）
                self.selection = self.groups.get(group).cloned().unwrap_or_default();
            }
            0x19 => {
                // 选子组：ItemID(4) + 对象对(8)——聚焦该单位
                if let Some(p) = action.payload.get(4..12) {
                    let a = u32::from_le_bytes([p[0], p[1], p[2], p[3]]);
                    let b = u32::from_le_bytes([p[4], p[5], p[6], p[7]]);
                    self.selection = vec![(a, b)];
                }
            }
            _ => {}
        }
    }

    /// 当前选区（对象对原序）
    pub fn current(&self) -> &[(u32, u32)] {
        &self.selection
    }

    /// 归因单位：选区首个（空选区 = 无从归因）
    pub fn primary(&self) -> Option<(u32, u32)> {
        self.selection.first().copied()
    }
}

/// 逐玩家 APM 计数器（文档 §1.1 标准化口径的状态机——deselect/select
/// 配对是玩家内序列性质，跨玩家不可混）
#[derive(Debug, Default)]
pub struct ApmCounter {
    counted: u64,
    last_was_deselect: bool,
}

impl ApmCounter {
    /// 喂一条动作，返回它是否计入 APM（调用方逐命令块喂同一玩家的动作串）
    pub fn feed(&mut self, action: &W3gAction<'_>) -> bool {
        let counted = self.classify(action);
        // 配对状态机只在 0x16 族上推进（其他动作打断配对）
        self.last_was_deselect =
            matches!((action.id, decode_select_mode(action)), (0x16, Some(0x02)));
        if counted {
            self.counted += 1;
        }
        counted
    }

    /// 已计入的动作数（分钟均除由调用方拿时长算——时长口径也在 §1.1）
    pub fn counted(&self) -> u64 {
        self.counted
    }

    fn classify(&self, action: &W3gAction<'_>) -> bool {
        match action.id {
            // 技能五形：全计
            0x10..=0x14 => true,
            // 改选：deselect 计、select 在「紧邻 deselect 之后」不计
            0x16 => match decode_select_mode(action) {
                Some(0x02) => true,
                Some(0x01) => !self.last_was_deselect,
                _ => true,
            },
            // 编组/选组/拾取/取消复活/移出队列/ESC/子菜单两件：计
            0x17 | 0x18 | 0x1C | 0x1D | 0x1E | 0x61 | 0x66 | 0x67 => true,
            // 0x19 选子组：文档 [APM?] TODO（自动生成为主）——记档不计
            0x19 => false,
            // 流控/存档/作弊/UI/信号/结盟/资源/触发聊天/继续游戏：不计
            _ => false,
        }
    }
}

/// 0x16 载荷首字节 = select mode（0x01 add / 0x02 remove；41 刀长度表）
fn decode_select_mode(action: &W3gAction<'_>) -> Option<u8> {
    (action.id == 0x16).then(|| action.payload.first().copied().unwrap_or(0))
}

#[cfg(test)]
mod tests;
