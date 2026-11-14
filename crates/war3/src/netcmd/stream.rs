//! 泵侧命令流解析（刀9：parse_command_stream——FUN_6f3086a0 循环结构产品面）。
use super::*;

// ===== 泵侧命令流解析（刀9；FUN_6f3086a0 循环结构的产品面） =====

/// 流内单条命令（子码+原始载荷）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamCommand {
    pub subcode: u8,
    pub payload: Vec<u8>,
}

/// 流解析终止原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamStop {
    /// 全部长度耗尽（正常）。
    Exhausted,
    /// 缺席子码 → default 退出整包循环（FUN_6f3086a0 switch default）。
    /// E-0210 刀G 定谳③（未决④ 前半收口）：default=**静默记录边界重同步**
    /// ——goto caseD_8→FUN_6f04de90 释放拷贝→`(*store vt+0x18)()` 队列推进
    /// →return 消费字节数；**非错误、无重扫**（外层 `[子码][N u16][载荷]`
    /// 定界保证下一记录起点）。ParseError（FUN_6f310e40）=越界守卫专用
    /// （游标越界→日志后 break），同走边界重同步——见文末刀F4 节。
    DefaultExit(u8),
}

/// 流解析错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamError {
    /// 记录长度门前置拒（len==0 不入循环）。
    EmptyRecord,
    /// 载荷在记录长度前截断。
    Overrun {
        subcode: u8,
        need: usize,
        left: usize,
    },
    /// ArrayPrep 变长族（SelectionModify/DefineControlGroup）——流推进
    /// 依赖读域语义，未逐句沿留。
    ArrayPrepUnsupported(u8),
}

/// 解析一条泵侧记录的命令串：`len!=0` 循环 `[子码][载荷]`；载荷固定长=
/// [`payload_min_size`]；缺席子码退出整包。`len` 为记录命令域长度（记录头
/// u32 的 `>>8 & 0xffff` 域——发送者/低 8 位域归记录层，不在本函数）。
/// 实时门（FUN_6f30e460，param_2==0 宿主层）与门后推进行为未证不入。
pub fn parse_command_stream(
    len: u16,
    data: &[u8],
) -> Result<(Vec<StreamCommand>, StreamStop), StreamError> {
    if len == 0 {
        return Err(StreamError::EmptyRecord);
    }
    if data.len() < len as usize {
        return Err(StreamError::Overrun {
            subcode: 0,
            need: len as usize,
            left: data.len(),
        });
    }
    let body = &data[..len as usize];
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < body.len() {
        let sub = body[pos];
        pos += 1;
        if is_pump_default(sub) {
            return Ok((out, StreamStop::DefaultExit(sub)));
        }
        if payload(sub).contains(&WireField::ArrayPrep) {
            return Err(StreamError::ArrayPrepUnsupported(sub));
        }
        let need = payload_min_size(sub);
        let Some(slice) = body.get(pos..pos + need) else {
            return Err(StreamError::Overrun {
                subcode: sub,
                need,
                left: body.len() - pos,
            });
        };
        pos += need;
        out.push(StreamCommand {
            subcode: sub,
            payload: slice.to_vec(),
        });
    }
    Ok((out, StreamStop::Exhausted))
}
