//! 单位命令提交接缝（E-0210 表1/表3+E-0250 事实G/I 消费；2026-11-16 P2 世界
//! 模拟刀面，2026-11-17 命令执行域消费刀勘正 0x11 wire）。
//!
//! 产品化**载荷已定谳**的两族出站命令（零新取证）：
//! - `0xa0010 UnitOrderBasic`——wire 序 `[word, dword, dword, dword]`（表3；
//!   四域语义 UNPROVEN，raw 透传）；
//! - `0xa0011 UnitOrderTargetPoint`——wire 序 **22B**
//!   `[u16][u32 订单id][u32 x位型][u32 y位型][f32][f32]`（E-0250 事实G 勘误：
//!   收侧 FUN_6f314190+发侧 FUN_6f3144c0 双侧独立对合；消费带读法=E-0250 增补
//!   事实I：订单id=cmd+0x1c、目标点=cmd+0x20/+0x24 按 f32 位读，+0x18 u16 与
//!   末两 f32=次级域消费未证）。x/y=世界单位目标点（E-0250 契约 C2；世界→格
//!   映射 FUN_6f7231a0 已证，1 格=128.0）。
//!
//! 边界（勿越）：
//! 1. **零执行**：编码→出站缓冲→（调用方显式 `flush_outbox`）记录链→时钟泵
//!    信用→命令泵 fire 为止；[`crate::world_runtime::unit_orders`] 仅为独立
//!    接单/Pending 审计接口，尚未接线；
//!    战斗伤害/AI=`world_events` Unsupported 在册，本模块不提供任何执行钩。
//! 2. **Basic 四域语义未证**（E-0250 增补只精化 0x11）：按 raw 透传，不猜布局。
//! 3. **选择族不上线**：`0x16/0x17` SelectionModify/DefineControlGroup 数组域
//!    读法已由 E-0250 事实F 定谳（[u8][u16 N][N×(u32,u32)][u32][u32]），但
//!    [`crate::netcmd::wire`] ArrayPrep 编解码沿留不变——本模块不造伪编码；
//!    本地选择=模型层（[`crate::world_state::SelectionModel`]）。
//! 4. 发送核锚=通用发送门面 [`crate::netcmd::FN_SEND`]（表4 67 发送体共通门）；
//!    Unit 族逐体发送带 VA（0x6f699 带）未按子码与到发送核的对应列，故不冒充。

use crate::netcmd::{self, WireError, WireValue};

/// 单位命令（E-0210 表1 两张命令名+表3 载荷序；0x11 勘正=E-0250 事实G）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnitOrder {
    /// `UnitOrderBasic`（0xa0010）——四域 raw，语义 UNPROVEN（边界 2）。
    Basic { a: u16, b: u32, c: u32, d: u32 },
    /// `UnitOrderTargetPoint`（0xa0011）——22B（E-0250 事实G/I）。
    TargetPoint {
        /// cmd+0x18 u16（0 预置；次级域，消费带零读）。
        a: u16,
        /// cmd+0x1c 订单id（引擎特殊值全集见
        /// [`crate::world_runtime::unit_orders`]；-1 预置）。
        order_id: u32,
        /// cmd+0x20 目标点 x（dword 位型 f32，世界单位）。
        x: f32,
        /// cmd+0x24 目标点 y（dword 位型 f32，世界单位）。
        y: f32,
        /// cmd+0x28/+0x2c 两 f32（0.0 预置；次级域，消费带零读）。
        tail: [f32; 2],
    },
}

impl UnitOrder {
    /// 点单构造（预置域按命令对象 0x30B 布局的 0/0.0 初值，E-0250 事实I）。
    pub fn point_order(order_id: u32, x: f32, y: f32) -> Self {
        UnitOrder::TargetPoint {
            a: 0,
            order_id,
            x,
            y,
            tail: [0.0, 0.0],
        }
    }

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

    /// wire 载荷编码（字段序=表3 勘正形；ArrayPrep 族不入本枚举）。
    pub fn encode(self) -> Result<Vec<u8>, WireError> {
        let values = match self {
            UnitOrder::Basic { a, b, c, d } => vec![
                WireValue::Word(a),
                WireValue::Dword(b),
                WireValue::Dword(c),
                WireValue::Dword(d),
            ],
            UnitOrder::TargetPoint {
                a,
                order_id,
                x,
                y,
                tail,
            } => vec![
                WireValue::Word(a),
                WireValue::Dword(order_id),
                // 目标点两 dword=按 f32 位型上线（消费带 FUN_6f216530 按 f32 位读）。
                WireValue::Dword(x.to_bits()),
                WireValue::Dword(y.to_bits()),
                WireValue::Float(tail[0]),
                WireValue::Float(tail[1]),
            ],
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
        let tp = UnitOrder::point_order(0xd0012, 1.5, -2.25);
        let bytes = tp.encode().expect("22B 可编码");
        assert_eq!(bytes.len(), 22, "E-0250 事实G：0x11 wire=22B");
        assert_eq!(u16::from_le_bytes(bytes[0..2].try_into().unwrap()), 0);
        assert_eq!(
            u32::from_le_bytes(bytes[2..6].try_into().unwrap()),
            0xd0012,
            "cmd+0x1c=订单id（消费带读法，事实I）"
        );
        // 目标点=按 f32 位型的 dword（cmd+0x20/+0x24）。
        assert_eq!(
            u32::from_le_bytes(bytes[6..10].try_into().unwrap()),
            1.5f32.to_bits()
        );
        assert_eq!(
            u32::from_le_bytes(bytes[10..14].try_into().unwrap()),
            (-2.25f32).to_bits()
        );
        // 末两 f32=次级域 0.0 预置。
        assert_eq!(f32::from_le_bytes(bytes[14..18].try_into().unwrap()), 0.0);
        assert_eq!(f32::from_le_bytes(bytes[18..22].try_into().unwrap()), 0.0);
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
        assert_eq!(
            u32::from_le_bytes(bytes[2..6].try_into().unwrap()),
            0xaabb_ccdd
        );
        assert_eq!(basic.code(), 0x000a_0010);
        assert_eq!(basic.name(), "UnitOrderBasic");
    }

    #[test]
    fn decode_roundtrip_is_identity() {
        let tp = UnitOrder::point_order(0xd0012, 10.0, 20.0);
        let values = netcmd::decode_payload(tp.subcode(), &tp.encode().unwrap()).unwrap();
        assert_eq!(
            values,
            vec![
                WireValue::Word(0),
                WireValue::Dword(0xd0012),
                WireValue::Dword(10.0f32.to_bits()),
                WireValue::Dword(20.0f32.to_bits()),
                WireValue::Float(0.0),
                WireValue::Float(0.0),
            ]
        );
    }
}
