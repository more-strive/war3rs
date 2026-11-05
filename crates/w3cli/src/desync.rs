//! `w3cli desync`：双录像对拍薄前转——报告打印与退出码语义（可当门禁），
//! 对拍逻辑在 `w3replay::desync`（纯文件分析，本文件零模拟依赖）。
//! 按扩展名分派：`.w3r`（自家录像：命令流 + 世界哈希检查点）与
//! `.w3g`（原版录像：命令流对拍，无检查点面——4.4 余量）。

use std::path::Path;

use w3replay::{diff, diff_w3g, Replay};

/// 退出语义：逐记录一致 → Ok；不可比或任何分叉 → Err（门禁可拦）
pub(crate) fn run(a: &Path, b: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let is_w3g = |p: &Path| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("w3g"));
    match (is_w3g(a), is_w3g(b)) {
        (false, false) => run_w3r(a, b),
        (true, true) => run_w3g(a, b),
        _ => Err("desync：两份录像须同为 .w3r 或同为 .w3g（混用不可比）".into()),
    }
}

/// 原版 w3g 对拍（4.4 余量）：同局两份录制的命令流应逐条一致
fn run_w3g(a: &Path, b: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let (ba, bb) = (std::fs::read(a)?, std::fs::read(b)?);
    let report = diff_w3g(&ba, &bb)?;

    for (side, p, n, ms) in [
        ('A', a, report.action_counts.0, report.end_ms.0),
        ('B', b, report.action_counts.1, report.end_ms.1),
    ] {
        println!("录像 {side}   : {}（{n} 动作，{ms} ms）", p.display());
    }

    if report.identical() {
        println!("判读    : ✅ 动作流逐条一致（命令字节 + 时刻 + 归属）");
        return Ok(());
    }

    if let Some(why) = &report.incomparable {
        println!("判读    : ⚠ 不可比——{why}");
    }
    if let Some(d) = &report.first_action_diff {
        println!(
            "★ 动作差异 @ 流序 {}（录制侧：客户端版本/写盘中断；解析侧漂移亦现形于此）",
            d.index
        );
        for (side, r) in [('A', &d.a), ('B', &d.b)] {
            match r {
                Some(x) => println!(
                    "   {side}: {} ms 玩家 {} 动作 {}（{}，载荷 {} 字节）",
                    x.ms,
                    x.player,
                    format!("{:#04x}", x.id),
                    w3replay::w3g::action_name(x.id).unwrap_or("未在册"),
                    x.payload.len()
                ),
                None => println!("   {side}: （无对应动作——一侧命令流先尽）"),
            }
        }
    }
    if !report.players_only_a.is_empty() || !report.players_only_b.is_empty() {
        println!(
            "△ 单侧独有玩家：A {:#?} / B {:#?}（玩家表/槽位漂移形）",
            report.players_only_a, report.players_only_b
        );
    }
    if report.chat_differs {
        println!("△ 聊天流不一致（信息位：聊天非模拟输入，不影响上面的判读）");
    }

    Err("desync：两份录像不一致（详见上述分叉点）".into())
}

/// 自家 W3RP 对拍（55 刀原径，零改动）
fn run_w3r(a: &Path, b: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let ra = Replay::open(a)?;
    let rb = Replay::open(b)?;
    let report = diff(&ra, &rb);

    println!(
        "录像 A   : {}（{} tick，{} 命令）",
        a.display(),
        ra.last_tick(),
        ra.counts().0
    );
    println!(
        "录像 B   : {}（{} tick，{} 命令）",
        b.display(),
        rb.last_tick(),
        rb.counts().0
    );

    if report.identical() {
        println!("判读    : ✅ 逐记录一致（命令流 + 检查点 + 终局）");
        return Ok(());
    }

    if let Some(why) = &report.incomparable {
        println!("判读    : ⚠ 不可比——{why}");
    }
    if let Some(d) = &report.first_order_diff {
        println!(
            "★ 命令差异 @ tick {}（输入侧：网络定序/客户端版本/命令注入）",
            d.tick
        );
        for (side, r) in [('A', &d.a), ('B', &d.b)] {
            match r {
                Some(o) => println!(
                    "   {side}: tick {} 玩家 {} 序号 {} 指令 {:?}",
                    o.tick, o.player, o.seq, o.order
                ),
                None => println!("   {side}: （无对应命令——一侧命令流先尽）"),
            }
        }
    }
    if let Some(h) = &report.first_hash_divergence {
        println!(
            "★ 哈希分叉 @ tick {}：A {:#018x} vs B {:#018x}",
            h.tick, h.a, h.b
        );
        if report.first_order_diff.is_none() {
            println!("   命令流逐条一致而状态分叉 = 模拟非确定性/版本漂移铁证（查 §5.5：遍历序/浮点/RNG）");
        }
    }
    if let Some(side) = report.longer_side {
        println!(
            "△ 前缀一致，{side} 侧更长（截断/写入中断形）；共同前缀至 tick {}",
            report.common_end_tick
        );
    }

    Err("desync：两份录像不一致（详见上述分叉点）".into())
}
