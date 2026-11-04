//! `w3cli desync`：双录像对拍薄前转——报告打印与退出码语义（可当门禁），
//! 对拍逻辑在 `w3replay::desync`（纯文件分析，本文件零模拟依赖）。

use std::path::Path;

use w3replay::{diff, Replay};

/// 退出语义：逐记录一致 → Ok；不可比或任何分叉 → Err（门禁可拦）
pub(crate) fn run(a: &Path, b: &Path) -> Result<(), Box<dyn std::error::Error>> {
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
