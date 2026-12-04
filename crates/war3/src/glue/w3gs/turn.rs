//! 对局内动作/回合记录编解码（泵批次与 `0x26`/回合下发通道）。

use super::*;

/// 泵批次记录（E-0219 定谳②：`[sender u8][len u16 LE][cmd_stream]`）经
/// `0x26`/回合下发通道到达的单条动作（事实⑨ + 契约 C12 命令泵边界）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnActionRecord {
    pub sender: u8,
    pub tick: u32,
    pub cmd_stream: Vec<u8>,
}

/// `0x26` 载荷体（CRC 之后）：`ChatHdr(u8 count + count×u8 dst + u8 src)
/// + u32 tick + payload`（事实⑨ `0x6f866690`/`0x6f867170`）。
pub fn encode_action_body(dst_pids: &[u8], src_pid: u8, tick: u32, payload: &[u8]) -> Vec<u8> {
    let n = dst_pids.len().min(u8::MAX as usize);
    let mut out = Vec::with_capacity(n + 2 + 4 + payload.len());
    out.push(n as u8);
    out.extend_from_slice(&dst_pids[..n]);
    out.push(src_pid);
    out.extend_from_slice(&tick.to_le_bytes());
    out.extend_from_slice(payload);
    out
}

/// 解 `0x26` 载荷体；返回 `(dst_pids, src, tick, payload)`。
pub fn decode_action_body(body: &[u8]) -> Option<(Vec<u8>, u8, u32, &[u8])> {
    let mut off = 0usize;
    let n = read_u8(body, &mut off)? as usize;
    if off + n + 1 + 4 > body.len() {
        return None;
    }
    let dsts = body[off..off + n].to_vec();
    off += n;
    let src = read_u8(body, &mut off)?;
    let tick = read_u32_le(body, &mut off)?;
    Some((dsts, src, tick, &body[off..]))
}

/// 按泵批文法切回合下发数据（`[sender u8][len u16 LE][bytes]` 序列）；
/// 严格整段消费，越界返回 `None`。
pub fn split_pump_batches(data: &[u8]) -> Option<Vec<(u8, Vec<u8>)>> {
    let mut off = 0usize;
    let mut out = Vec::new();
    while off < data.len() {
        let sender = read_u8(data, &mut off)?;
        let len = read_u16_le(data, &mut off)? as usize;
        if off + len > data.len() {
            return None;
        }
        out.push((sender, data[off..off + len].to_vec()));
        off += len;
    }
    Some(out)
}

/// 回合下发数据 → 命令泵记录（C12 边界）：泵批次逐条解 `0x26` 体，产出
/// `{sender, tick, cmd_stream}`；体形不符则 `None`（整批拒）。
pub fn split_turn_records(data: &[u8]) -> Option<Vec<TurnActionRecord>> {
    let batches = split_pump_batches(data)?;
    let mut out = Vec::with_capacity(batches.len());
    for (sender, body) in batches {
        let (_dsts, _src, tick, payload) = decode_action_body(&body)?;
        out.push(TurnActionRecord {
            sender,
            tick,
            cmd_stream: payload.to_vec(),
        });
    }
    Some(out)
}
