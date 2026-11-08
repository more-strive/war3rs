//! 消息编解码助记族（file_size_limit 拆分刀自 server.rs 迁入——纯搬家
//! 零语义）：文本/事件/实体快照的字节面（encode 的 put_* 与 decode 的
//! read_* 共用原语）。`pub(crate)` 供 server.rs 主 match 直呼；
//! `SCOREBOARD_TEXT_CAP` 经 supply 既有 pub use 链可见。

use super::supply::SCOREBOARD_TEXT_CAP;
use crate::entity::{EntityKind, EntityState, GameEvent};
use crate::wire::{Cur, ProtoError, Put};

/// 写文本：u8 长度前缀 + UTF-8 字节（与 ClientMsg Join 同款）。按**字节**
/// 钳到 SCOREBOARD_TEXT_CAP 并在字符边界回退——半截 UTF-8 会让解码侧
/// from_utf8_lossy 出替换符（可容忍但不诚实，发送侧就不该造）
pub(crate) fn put_text(out: &mut Vec<u8>, s: &str) {
    let mut cut = s.len().min(SCOREBOARD_TEXT_CAP).min(u8::MAX as usize);
    while cut > 0 && !s.is_char_boundary(cut) {
        cut -= 1;
    }
    out.put(cut as u8);
    out.extend_from_slice(&s.as_bytes()[..cut]);
}

pub(crate) fn read_text(c: &mut Cur) -> Result<String, ProtoError> {
    let n = c.u8()? as usize;
    let bytes = c.take(n)?;
    Ok(String::from_utf8_lossy(bytes).into_owned())
}

pub(crate) fn put_event(out: &mut Vec<u8>, e: &GameEvent) {
    match *e {
        GameEvent::Damage {
            source,
            target,
            amount,
        } => {
            out.put(1);
            out.put_u32(source);
            out.put_u32(target);
            out.put_u32(amount);
        }
        GameEvent::Died { unit, killer } => {
            out.put(2);
            out.put_u32(unit);
            out.put_u32(killer.unwrap_or(u32::MAX));
        }
    }
}

pub(crate) fn put_entity(out: &mut Vec<u8>, e: &EntityState) {
    out.put_u32(e.id);
    out.put(e.kind.tag());
    out.put(e.team);
    out.put_i16(e.x);
    out.put_i16(e.y);
    out.put_u32(e.hp);
    out.put_u32(e.max_hp);
    out.put_u32(e.mana);
    out.put_u32(e.max_mana);
    out.put(u8::from(e.ghost));
    out.put(u8::from(e.illusion));
    out.put(e.action as u8);
    out.put(e.facing);
}

/// 读实体数组（计数上限 4096：单帧实体数不可能过千，超了就是坏负载）
pub(crate) fn read_entities(c: &mut Cur) -> Result<Vec<EntityState>, ProtoError> {
    let n = c.u16()? as usize;
    if n > 4096 {
        return Err(ProtoError::TooMany {
            what: "实体",
            n,
            cap: 4096,
        });
    }
    let mut entities = Vec::with_capacity(n);
    for _ in 0..n {
        let id = c.u32()?;
        let kind = EntityKind::from_tag(c.u8()?).ok_or(ProtoError::BadTag(255))?;
        let team = c.u8()?;
        let x = c.i16()?;
        let y = c.i16()?;
        let hp = c.u32()?;
        let max_hp = c.u32()?;
        let mana = c.u32()?;
        let max_mana = c.u32()?;
        let ghost = c.u8()?;
        if ghost > 1 {
            // 残影标志只有 0/1 两个合法值，其余按坏负载拒收而不是"猜一个"
            return Err(ProtoError::BadTag(ghost));
        }
        let illusion = c.u8()?;
        if illusion > 1 {
            // 幻象位同 ghost 纪律：非法值拒收（切片④）
            return Err(ProtoError::BadTag(illusion));
        }
        let action = crate::entity::ActionCode::from_tag(c.u8()?).ok_or(ProtoError::BadTag(255))?;
        let facing = c.u8()?;
        if facing >= 16 && facing != crate::entity::FACING_KEEP {
            return Err(ProtoError::BadTag(facing));
        }
        entities.push(EntityState {
            id,
            kind,
            team,
            x,
            y,
            hp,
            max_hp,
            mana,
            max_mana,
            ghost: ghost != 0,
            illusion: illusion != 0,
            action,
            facing,
        });
    }
    Ok(entities)
}

/// 读事件数组（计数上限 8192）
pub(crate) fn read_events(c: &mut Cur) -> Result<Vec<GameEvent>, ProtoError> {
    let m = c.u16()? as usize;
    if m > 8192 {
        return Err(ProtoError::TooMany {
            what: "事件",
            n: m,
            cap: 8192,
        });
    }
    let mut events = Vec::with_capacity(m);
    for _ in 0..m {
        events.push(read_event(c)?);
    }
    Ok(events)
}

pub(crate) fn read_event(c: &mut Cur) -> Result<GameEvent, ProtoError> {
    match c.u8()? {
        1 => Ok(GameEvent::Damage {
            source: c.u32()?,
            target: c.u32()?,
            amount: c.u32()?,
        }),
        2 => {
            let unit = c.u32()?;
            let killer = c.u32()?;
            Ok(GameEvent::Died {
                unit,
                killer: (killer != u32::MAX).then_some(killer),
            })
        }
        t => Err(ProtoError::BadTag(t)),
    }
}
