//! 单位命令提交接缝（E-0210 表1/表3 消费；2026-11-16 P2 世界模拟刀面）。
//!
//! 只产品化**载荷已定谳**的两族出站命令（零新取证）：
//! - `0xa0010 UnitOrderBasic`——wire 序 `[word, dword, dword, dword]`（表3）；
//! - `0xa0011 UnitOrderTargetPoint`——wire 序 `[float, float]`（表3）。
//!
//! 边界（勿越）：
//! 1. **零执行**：编码→出站缓冲→（调用方显式 `flush_outbox`）记录链→时钟泵
//!    信用→命令泵 fire 为止；单位移动/寻路/战斗伤害/AI=`world_events`
//!    Unsupported 在册，本模块不提供任何执行钩。
//! 2. **Basic 三 dword 语义未证**：E-0210 只给读域原语序，各域业务含义未逐句
//!    ——按 raw 透传，不猜 order id/目标/参数布局。TargetPoint 两 float 只按
//!    命令名「目标点」记 (x,y)，坐标系与用法未证——值原样上线。
//! 3. **选择族不上线**：`0x16/0x17` SelectionModify/DefineControlGroup 的数组域
//!    （ArrayPrep）读法未逐句（E-0210 未决④）——[`crate::netcmd::wire::
//!    encode_payload`] 显式拒绝，本模块不造伪编码；本地选择=模型层
//!    （[`crate::world_state::SelectionModel`]）。
//! 4. 发送核锚=通用发送门面 [`crate::netcmd::FN_SEND`]（表4 67 发送体共通门）；
//!    Unit 族逐体发送带 VA（0x6f699 带）未按子码与到发送核的对应列，故不冒充。

use crate::netcmd::{self, WireError, WireValue};

/// 单位命令（E-0210 表1 两张命令名 + 表3 载荷序）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnitOrder {
    /// `UnitOrderBasic`（0xa0010）——四域 raw，语义 UNPROVEN（边界 2）。
    Basic {
        a: u16,
        b: u32,
        c: u32,
        d: u32,
    },
    /// `UnitOrderTargetPoint`（0xa0011）——目标点两 float（坐标系未证，边界 2）。
    TargetPoint { x: f32, y: f32 },
}

impl UnitOrder {
    /// 子码（命令对象 `+0x14` 字节）。
    pub fn subcode(self) -> u8 {
        match self {
            UnitOrder::Basic { .. } => 0x10,
            UnitOrder::TargetPoint { .. } => 0x11,
        }
    }

    /// 命令码 dword（`0x000a0000|子码`，E-0210 事实①）。
    pub fn code(self) -> u32 {
        netcmd::code(self.subcode())
    }

    /// 命令名（COMMANDS 表单一源）。
    pub fn name(self) -> &'static str {
        netcmd::command_name(self.subcode()).expect("0x10/0x11 必在 COMMANDS 表")
    }

    /// wire 载荷编码（字段序=表3；ArrayPrep 族不入本枚举）。
    pub fn encode(self) -> Result<Vec<u8>, WireError> {
        let values = match self {
            UnitOrder::Basic { a, b, c, d } => vec![
                WireValue::Word(a),
                WireValue::Dword(b),
                WireValue::Dword(c),
                WireValue::Dword(d),
            ],
            UnitOrder::TargetPoint { x, y } => vec![WireValue::Float(x), WireValue::Float(y)],
        };
        netcmd::encode_payload(self.subcode(), &values)
    }
}

/// 提交失败（编码层/出站门层各自结构化透出）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderSubmitError {
    /// wire 编码失败（本枚举两族正常不可达——防御面）。
    Wire(WireError),
    /// 出站门拒绝（发送门三条件/数据量门；netcmd 单一源）。
    Outbox(netcmd::OutboxReject),
}

/// 提交回执（入出站缓冲的数据面；线上环回由调用方显式驱动）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderReceipt {
    /// 出站缓冲序号（1 起，单调）。
    pub seq: u32,
    pub subcode: u8,
    pub code: u32,
    pub name: &'static str,
    /// 已编码载荷（=链上命令流体的载荷段）。
    pub payload: Vec<u8>,
}

/// 出站条目来源标签（netcmd 不反向依赖；审计直读）。
pub const ORDER_ORIGIN: &str = "world_order 命令接缝";
/// 发射路径注记。
pub const ORDER_PATH: &str = "WorldEntryChain::submit_unit_order（E-0210 0x10/0x11 载荷）";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_layouts_encode_exactly() {
        let tp = UnitOrder::TargetPoint { x: 1.5, y: -2.25 };
        let bytes = tp.encode().expect("两 float 可编码");
        assert_eq!(bytes.len(), 8);
        assert_eq!(f32::from_le_bytes(bytes[0..4].try_into().unwrap()), 1.5);
        assert_eq!(f32::from_le_bytes(bytes[4..8].try_into().unwrap()), -2.25);
        assert_eq!(tp.code(), 0x000a_0011);
        assert_eq!(tp.name(), "UnitOrderTargetPoint");

        let basic = UnitOrder::Basic {
            a: 0x1234,
            b: 0xaabb_ccdd,
            c: 0x0102_0304,
            d: 0xdead_beef,
        };
        let bytes = basic.encode().expect("四域可编码");
        assert_eq!(bytes.len(), 14);
        assert_eq!(u16::from_le_bytes(bytes[0..2].try_into().unwrap()), 0x1234);
        assert_eq!(u32::from_le_bytes(bytes[2..6].try_into().unwrap()), 0xaabb_ccdd);
        assert_eq!(basic.code(), 0x000a_0010);
        assert_eq!(basic.name(), "UnitOrderBasic");
    }

    #[test]
    fn decode_roundtrip_is_identity() {
        let tp = UnitOrder::TargetPoint { x: 10.0, y: 20.0 };
        let values = netcmd::decode_payload(tp.subcode(), &tp.encode().unwrap()).unwrap();
        assert_eq!(values, vec![WireValue::Float(10.0), WireValue::Float(20.0)]);
    }
}
