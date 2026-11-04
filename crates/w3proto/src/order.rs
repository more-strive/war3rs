//! 玩家指令（上行/录像存储单元）及其线格式。
//!
//! 编解码公开为流式原语（[`Order::encode_into`]/[`Order::decode`]）：
//! **命令流与录像共用同一份编码**，两处各写一份的话，新增指令类型时
//! 必然漏改一处，而录像的错误往往是几个月后才被发现。

use crate::wire::{Cur, ProtoError, Put};
use crate::EntityId;

/// 玩家指令（上行/录像存储单元）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// 移动到世界坐标（量化后的）
    Move { unit: EntityId, x: i16, y: i16 },
    /// 攻击目标
    Attack { unit: EntityId, target: EntityId },
    /// 停止
    Stop { unit: EntityId },
    /// 攻击移动（A 键姿态令）：走到目标点 + 途中自动索敌交战，敌灭恢复行军
    AttackMove { unit: EntityId, x: i16, y: i16 },
}

pub(crate) fn put_order(out: &mut Vec<u8>, o: &Order) {
    match *o {
        Order::Move { unit, x, y } => {
            out.put(1);
            out.put_u32(unit);
            out.put_i16(x);
            out.put_i16(y);
        }
        Order::Attack { unit, target } => {
            out.put(2);
            out.put_u32(unit);
            out.put_u32(target);
        }
        Order::Stop { unit } => {
            out.put(3);
            out.put_u32(unit);
        }
        Order::AttackMove { unit, x, y } => {
            out.put(4);
            out.put_u32(unit);
            out.put_i16(x);
            out.put_i16(y);
        }
    }
}

pub(crate) fn read_order(c: &mut Cur) -> Result<Order, ProtoError> {
    match c.u8()? {
        1 => Ok(Order::Move {
            unit: c.u32()?,
            x: c.i16()?,
            y: c.i16()?,
        }),
        2 => Ok(Order::Attack {
            unit: c.u32()?,
            target: c.u32()?,
        }),
        3 => Ok(Order::Stop { unit: c.u32()? }),
        4 => Ok(Order::AttackMove {
            unit: c.u32()?,
            x: c.i16()?,
            y: c.i16()?,
        }),
        t => Err(ProtoError::BadTag(t)),
    }
}

impl Order {
    /// 把一条指令追加到字节流末尾。
    ///
    /// 公开出来是为了让**命令流与录像共用同一份编码**：两处各写一份的话，
    /// 新增指令类型时必然漏改一处，而录像的错误往往是几个月后才被发现。
    pub fn encode_into(&self, out: &mut Vec<u8>) {
        put_order(out, self)
    }

    /// 从字节流头部解出一条指令，返回 `(指令, 消耗字节数)`。
    /// 余下字节不消费——录像记录是流式的，解码方自己决定边界。
    pub fn decode(data: &[u8]) -> Result<(Self, usize), ProtoError> {
        let mut c = Cur::new(data);
        let o = read_order(&mut c)?;
        Ok((o, c.pos))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attack_move_roundtrip() {
        let o = Order::AttackMove {
            unit: 7,
            x: -123,
            y: 456,
        };
        let mut buf = Vec::new();
        o.encode_into(&mut buf);
        let (back, used) = Order::decode(&buf).unwrap();
        assert_eq!(back, o);
        assert_eq!(used, buf.len());
        // tag 4 定档（既有 1/2/3 不动）
        assert_eq!(buf[0], 4);
    }
}
