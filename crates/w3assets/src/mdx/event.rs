//! EVTS：事件对象（R5）——序列时间轴上的"闹钟"，攻击命中音效/爆点就靠它。
//!
//! 记录布局（hexdump 定案，2026-11-04）：**没有外层 size，按内容走读**——
//!
//! ```text
//! [u32 节点部 size][name 80][oid][pid][flags][KGTR/KGRT/KGSC …节点部止]
//! [KEVT][u32 count][i32 globalSeqId][count × u32 帧时刻]
//! ```
//!
//! 一条记录的结束由 KEVT 自己的 count 决定，chunk 层只能逐条推。这与
//! PRE2/RIBB（双层 size）、BONE/HELP（单层 size + 8 B 尾）是**三种不同的
//! 走读形态**——战3 格式的"惯例"到这里已经第三次不成立，别再外推。
//!
//! 语义：名字以 `SND` 开头 = 声音事件（真语料主流，如 `SNDXAESE`）；帧时刻
//! 是模型全局时间轴上的毫秒点。**特效"何时播"由此或服务器事件决定，客户端
//! 不自播**（ART3D §5 的纪律）——本模块只提供时刻表，消费方在 w3render/fx
//! 与未来的服务器事件链。

use super::node::{read_node_part, NodeBase};
use w3formats::{FormatError, Reader, Result};

/// 一个事件对象
#[derive(Debug, Clone, PartialEq)]
pub struct EventObject {
    pub base: NodeBase,
    /// 全局序列下标（-1 = 挂在具体序列的时间轴上）
    pub global_sequence: i32,
    /// 触发时刻（毫秒，模型全局时间轴，升序不保证——按需排序再查）
    pub frames: Vec<u32>,
}

impl EventObject {
    /// `[a, b)`（毫秒）窗口内有没有触发点
    pub fn fires_between(&self, a: f32, b: f32) -> bool {
        self.frames
            .iter()
            .any(|f| (*f as f32) >= a && (*f as f32) < b)
    }
}

/// 解一块 `EVTS` 载荷（按内容走读）
pub fn parse(payload: &[u8]) -> Result<Vec<EventObject>> {
    let mut r = Reader::new(payload);
    let mut out = Vec::new();
    while r.remaining() >= super::node::HEAD_LEN {
        let start = r.pos();
        let base = read_node_part(&mut r).map_err(|e| {
            FormatError::Invalid(format!("EVTS 第 {} 条（@{start:#x}）：{e}", out.len() + 1))
        })?;
        let tag = r.fourcc()?;
        if &tag != b"KEVT" {
            return Err(FormatError::Invalid(format!(
                "EVTS {}：期望 KEVT，实际 {}",
                base.name,
                String::from_utf8_lossy(&tag)
            )));
        }
        let count = r.count("事件帧", 1_000_000)?;
        let global_sequence = r.i32()?;
        let mut frames = Vec::with_capacity(count);
        for _ in 0..count {
            frames.push(r.u32()?);
        }
        out.push(EventObject {
            base,
            global_sequence,
            frames,
        });
    }
    if r.remaining() > 0 {
        return Err(FormatError::Invalid(format!(
            "EVTS 尾部残余 {} B（记录边界推错）",
            r.remaining()
        )));
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
