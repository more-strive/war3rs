//! 动作负载逐 id 长度推断表 + 走读（4.3 驱动刀前置）。
//!
//! 命令块（TimeSlot 内 {u8 玩家, u16 长, 动作字节}）的动作串是变长记录的
//! 串接：`{u8 动作 id, 载荷…}`×n——**动作条数只能靠逐 id 长度表切出来**
//! （社区文档原话）。长度表出处：blue/nagger《WarCraft III Replay action
//! format description》v1.01（2006，w3g_format.txt 的姊妹文档）§2.0，
//! ≥1.14b 编号——1.26 语料全此口径；文档另载 ≤1.13 字节版 AbilityFlags、
//! ≤1.14b 的 0x1B..0x1E 下移一位等旧编号，不支持（v1 头语料本就 ≥1.07，
//! 1.26 目标只认新口径，撞旧 id 即 [`W3gError::UnknownAction`]）。
//!
//! **文档头标字节数自相矛盾，以字段清单逐项求和为准**：全部条目的头标
//! = 字段和 + 1（含 id，如 0x10 标 15 = 2+4+4+4+1），唯独 0x11..0x14 标
//! 22/30/38/43 = 字段和本身（不含 id）——按字段清单 0x10..0x14 载荷 =
//! 14/22/30/38/43（总长 15/23/31/39/44），0x10 与 0x11..0x14 头标口径
//! 互斥、字段清单自洽，取字段和。真语料整局逐块「恰好耗尽」验证测试
//! 在场即验（语料缺席环境跳过），撞矛盾即数据说话。
//!
//! 变长四类：0x06 SaveGame = cstr；0x16/0x17 = `1 模式/组号 + 2 计数 n +
//! n×8 对象对`；0x60 场景触发聊天 = `8 + cstr`；**0x6B gamecache 同步记录
//! = 3×cstr + 4 字节值**（真 1.26 语料实证定案——双局逐块恰好耗尽铁证；
//! 社区文档缺席此条，「2 字节长度前缀」说被语料证伪）。走读不变式：
//! 动作串必须**恰好耗尽**命令块自述长——余字节或越界即
//! [`W3gError::Malformed`]（布局漂移不硬解，与时间线同纪律）。
//!
//! 字段语义（AbilityFlags/ItemID/坐标）解析属喂模拟器的驱动刀；本刀出
//! 结构：`(id, 载荷切片)` + 整文件时间线 [`walk_actions`]。

use super::timeline;
use super::W3gError;

/// 一条动作：id + 载荷切片（零拷贝，借用解压后命令流）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W3gAction<'a> {
    pub id: u8,
    pub payload: &'a [u8],
}

/// 带时刻与归属的动作（[`walk_actions`] 产物）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimedAction<'a> {
    /// 所在 TimeSlot 累计时刻（毫秒）
    pub ms: u32,
    pub player: u8,
    pub action: W3gAction<'a>,
}

/// 动作名（报告/诊断用；未在册答 None——与 [`payload_len`] 的未知判定同源）
pub fn action_name(id: u8) -> Option<&'static str> {
    Some(match id {
        0x01 => "暂停",
        0x02 => "恢复",
        0x03 => "设速度",
        0x04 => "提速",
        0x05 => "减速",
        0x06 => "存档",
        0x07 => "存档完成",
        0x10 => "技能无参",
        0x11 => "技能对点",
        0x12 => "技能对点对物",
        0x13 => "递/丢物品",
        0x14 => "技能双点双ID",
        0x16 => "改选",
        0x17 => "编组",
        0x18 => "选组",
        0x19 => "选子组",
        0x1A => "子选前置",
        0x1B => "场景未知1B",
        0x1C => "拾取地面物品",
        0x1D => "取消英雄复活",
        0x1E => "移出生产队列",
        0x20 => "作弊快冷却",
        0x21 => "未知21",
        0x22 => "作弊即败",
        0x23 => "作弊速建",
        0x24 => "作弊速朽",
        0x25 => "作弊免人口",
        0x26 => "作弊无敌",
        0x27 => "作弊加金",
        0x28 => "作弊加木",
        0x29 => "作弊无限魔",
        0x2A => "作弊免败",
        0x2B => "作弊免胜条",
        0x2C => "作弊免科技",
        0x2D => "作弊加金木",
        0x2E => "作弊设时辰",
        0x2F => "作弊开图",
        0x30 => "作弊免科技树",
        0x31 => "作弊升研究",
        0x32 => "作弊即胜",
        0x50 => "改结盟项",
        0x51 => "转让资源",
        0x60 => "场景触发聊天",
        0x61 => "ESC",
        0x62 => "场景触发",
        0x66 => "进技能子菜单",
        0x67 => "进建筑子菜单",
        0x68 => "小地图信号",
        0x69 => "继续游戏B",
        0x6A => "继续游戏A",
        0x6B => "同步存储",
        0x75 => "场景未知75",
        _ => return None,
    })
}

/// 载荷字节数（id 之后）：定长查表，变长按规则读载荷自身。
/// `rest` = id 之后的剩余字节（供变长规则取计数/找终止符）
fn payload_len(id: u8, rest: &[u8]) -> Result<usize, W3gError> {
    match id {
        0x06 => cstr_len(rest, "存档串无终止"),
        0x60 => {
            let Some(tail) = rest.get(8..) else {
                return Err(W3gError::Malformed("动作载荷越出命令块"));
            };
            Ok(8 + cstr_len(tail, "触发聊天串无终止")?)
        }
        // gamecache 同步记录（真 1.26 语料实证定案）：3×cstr + 4 字节值——
        // 语料样例 "U","A","__0x0244__"+u32 / "dr.x","Data","Modeimsp"+u32 /
        // "dr.x","11","9"+4CC。三元组语义（missionKey/key/存档键）归驱动刀，
        // 此处锁长度。与 ADR-0009 决策 5 的 SyncStored×5 宿主同步流量对上
        // （DotA stats 存档同步落录像即此动作，一条动作一条记录、成串出现）。
        // 假设档：值恒 4 字节、串恒 3 条（类型变体未见于语料）
        0x6B => {
            let a = cstr_len(rest, "同步记录串一无终止")?;
            let b = cstr_len(rest.get(a..).unwrap_or(&[]), "同步记录串二无终止")?;
            let c = cstr_len(rest.get(a + b..).unwrap_or(&[]), "同步记录串三无终止")?;
            let n = a + b + c + 4;
            if rest.len() < n {
                return Err(W3gError::Malformed("动作载荷越出命令块"));
            }
            Ok(n)
        }
        // 改选/编组：1 模式或组号 + 2 计数 + n×8 对象对
        0x16 | 0x17 => {
            let Some(n) = rest.get(1..3) else {
                return Err(W3gError::Malformed("选择/编组头越出命令块"));
            };
            let n = u16::from_le_bytes([n[0], n[1]]) as usize;
            Ok(3 + n * 8)
        }
        _ => {
            let n = match id {
                // 基本流控（载荷 0）
                0x01 | 0x02 | 0x04 | 0x05 | 0x1A | 0x61 | 0x66 | 0x67 => 0,
                0x03 => 1, // 设速度
                0x07 => 4, // 存档完成 dword
                // 技能五形（字段清单求和，见模块注释）
                0x10 => 14,
                0x11 => 22,
                0x12 => 30,
                0x13 => 38,
                0x14 => 43,
                0x18 => 2,  // 选组：组号 + 未知恒 3
                0x19 => 12, // 选子组：ItemID + 对象对
                0x1B => 9,  // 场景未知：1 + 对象对
                0x1C => 9,  // 拾取地面物品：旗标 + 对象对
                0x1D => 8,  // 取消英雄复活：对象对
                0x1E => 5,  // 移出生产队列：槽号 + ItemID
                // 单人作弊族（多人语料零出现，照文档入册）
                0x20 | 0x22..=0x26 | 0x29..=0x2C | 0x2F..=0x32 => 0,
                0x27 | 0x28 | 0x2D => 5, // 加资源：0xFF + dword
                0x2E => 4,               // 设时辰：float
                0x21 => 8,               // 未知（1.04/1.05 语料）
                0x50 => 5,               // 改结盟项：槽号 + 旗标 dword
                0x51 => 9,               // 转让资源：槽号 + 金 + 木
                0x62 => 12,              // 场景触发：三 dword
                0x68 => 12,              // 小地图信号：X/Y/未知
                0x69 | 0x6A => 16,       // 继续游戏 A/B：四 dword
                0x75 => 1,               // 场景未知75
                unknown => return Err(W3gError::UnknownAction(unknown)),
            };
            Ok(n)
        }
    }
}

/// cstr 长度（含终止符）；无终止即坏块
fn cstr_len(rest: &[u8], msg: &'static str) -> Result<usize, W3gError> {
    rest.iter()
        .position(|&b| b == 0)
        .map(|p| p + 1)
        .ok_or(W3gError::Malformed(msg))
}

/// 单命令块动作串走读（块内区间版）：`(id, 载荷在块内的区间)`，
/// 表逻辑单源——公开借视图与整文件索引两侧共用
fn action_spans(block: &[u8]) -> Result<Vec<(u8, std::ops::Range<usize>)>, W3gError> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < block.len() {
        let id = block[pos];
        let rest = &block[pos + 1..];
        let n = payload_len(id, rest)?;
        if rest.len() < n {
            return Err(W3gError::Malformed("动作载荷越出命令块"));
        }
        out.push((id, pos + 1..pos + 1 + n));
        pos += 1 + n;
    }
    Ok(out)
}

/// 单命令块动作串走读：按长度表逐条切出，恰好耗尽自述长
pub fn parse_actions(block: &[u8]) -> Result<Vec<W3gAction<'_>>, W3gError> {
    Ok(action_spans(block)?
        .into_iter()
        .map(|(id, span)| W3gAction {
            id,
            payload: &block[span],
        })
        .collect())
}

/// 一条动作索引项：载荷区间在 [`W3gActionTimeline::stream`] 内（id 后一字节起）
struct ActionEntry {
    ms: u32,
    player: u8,
    id: u8,
    span: std::ops::Range<usize>,
}

/// 整文件动作时间线：解压流随行（动作载荷以区间记账，取用时现场借用——
/// 无自引用的安全零拷贝）。任一命令块动作解码失败整局报错——宁拒不硬解
pub struct W3gActionTimeline {
    stream: Vec<u8>,
    actions: Vec<ActionEntry>,
}

impl W3gActionTimeline {
    /// 动作条数
    pub fn len(&self) -> usize {
        self.actions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.actions.is_empty()
    }

    /// 第 i 条动作（载荷借自内部流）
    pub fn get(&self, i: usize) -> Option<TimedAction<'_>> {
        let e = self.actions.get(i)?;
        Some(TimedAction {
            ms: e.ms,
            player: e.player,
            action: W3gAction {
                id: e.id,
                payload: &self.stream[e.span.clone()],
            },
        })
    }

    /// 全量迭代（报告/驱动刀消费面）
    pub fn iter(&self) -> impl Iterator<Item = TimedAction<'_>> {
        (0..self.actions.len()).map(|i| self.get(i).expect("下标在建表时已核"))
    }
}

/// 整文件动作走读：头 → 全块解压 → 启动段 → 记录走读 → 逐命令块解码。
/// 与 [`parse_timeline`](super::parse_timeline) 同链路（包络/计数共用一次
/// 走读），动作载荷仍按 id+区间记账
pub fn walk_actions(data: &[u8]) -> Result<W3gActionTimeline, W3gError> {
    let (header_size, blocks, game_version, build) = super::header(data)?;
    let stream = super::decompress_all(data, header_size, blocks)?;
    let (_, replay_pos) = super::walk_startup(&stream, game_version, build)?;
    let walk = timeline::walk_stream(&stream, replay_pos)?;
    let mut actions = Vec::with_capacity(walk.commands.len());
    for (ms, player, span) in walk.commands {
        let base = span.start;
        for (id, payload) in action_spans(&stream[span])? {
            // 块内区间 + 块首偏移 = 流内区间
            let at = base + payload.start;
            actions.push(ActionEntry {
                ms,
                player,
                id,
                span: at..at + payload.len(),
            });
        }
    }
    Ok(W3gActionTimeline { stream, actions })
}

#[cfg(test)]
mod tests;
