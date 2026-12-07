//! E-0221 `PreloadGenEnd` 落盘字节契约定向验收（2026-12-07 消费写码窗）。
//!
//! 对拍源：
//! - `evidence/summaries/e0221-preloadgen-end.txt`（sha256 `fb0ed3ea…064f3db`，
//!   118/118 双跑同哈希）——S5（四格式串字节/Storm!548 通道 CRLF/全文件样例）、
//!   S16（写支结构站）、S17（AddRequest FIFO/查重）；
//! - REA raw `evidence/raw/out-20261207023045-e0221d-preloadgen-writer2-atui.json`
//!   （六体 6/6）与本窗零桥反汇编交叉（End 体 `0x6f1f2110`/写支头/取时站
//!   `0x6f212632..644`/conv `0x6f1550b0`/`FUN_6f216050`/`_aulldiv 0x6f772180`/
//!   浮点管线 `0x6f212858..88e`；契约全文见任务记录
//!   `.zcode/plans/preloadgen-end-consume-20261207.md`）。
//!
//! 计时向量＝机械管线（conv ×10^7 偏置相消→`_aulldiv` ÷10^7→u32 修正→f32 ÷1000.0f）
//! 的 Python 位精确独立计算（f64 位型+`%.1f` 串双双硬编码）；E-0221 摘要 S14
//! 「u32(d×10^7)/1000」为漏除 ÷10^7 的误建模（勘误候选①归取证窗复核，本窗按
//! 原始字节链落码）。真机落盘对拍归 harness/他机（任务记录未决 7）。

use std::fs;
use std::path::PathBuf;

use war3::script_runtime::stream_vm::{NativeBridge, NativeUnsupported, Slot};
use war3::script_runtime::tick_exec::TickExecCore;
use war3::world_runtime::misc_ui_flow::flow_save;

// ===== S5 格式串字节钉（逐条独立于产品构造路径） =====

#[test]
fn s5_format_string_constants_byte_exact() {
    assert_eq!(
        flow_save::PRELOAD_GEN_HEADER,
        "function PreloadFiles takes nothing returns nothing\n",
        "0x6f970ccc"
    );
    assert_eq!(
        flow_save::PRELOAD_GEN_ITEM_FMT,
        "\tcall Preload( \"%s\" )",
        "0x6f970d04"
    );
    assert_eq!(
        flow_save::PRELOAD_GEN_END_FMT,
        "\tcall PreloadEnd( %.01f )",
        "0x6f970d1c"
    );
    assert_eq!(
        flow_save::PRELOAD_GEN_FOOTER,
        "\nendfunction\n\n",
        "0x6f970d38"
    );
    assert_eq!(
        flow_save::PRELOAD_GEN_CHANNEL_EOL,
        "\r\n",
        "Storm!548 行尾常量 0x150433ac"
    );
}

// ===== S5 全文件样例（entries=[Trigger1.w3m, a\b.blp]，delta=500ms） =====

#[test]
fn s5_full_file_bytes_match() {
    let mut p = flow_save::PreloadState::default();
    // S5 样例条目 `Trigger1.w3m`＝Storm!268 回调路径入队（AddRequest 无后缀门——
    // 门在 JASS `Preload` native 侧，E-0328 §5.3）；产品 `requests`＝管理器队列，
    // 回调面未接（登记未决），直入模型面承载该通道条目。
    p.requests.push("Trigger1.w3m".to_string());
    assert!(p.preload("a\\b.blp"));
    p.preload_gen_start(1000);
    p.preload_gen_end("C:\\Logs\\preload.txt", 1500); // delta=500ms → 0.5
    assert_eq!(
        p.generated_script.as_deref(),
        Some(
            "function PreloadFiles takes nothing returns nothing\n\r\n\
             \tcall Preload( \"Trigger1.w3m\" )\r\n\
             \tcall Preload( \"a\\\\b.blp\" )\r\n\
             \tcall PreloadEnd( 0.5 )\r\n\
             \nendfunction\n\n\r\n",
        ),
        "S5 组成：头串(自带\\n)+CRLF｜条目(\\x5c 加倍)+CRLF｜尾行+CRLF｜收尾串+CRLF"
    );
    assert_eq!(
        p.gen_filename.as_deref(),
        Some("C:\\Logs\\preload.txt"),
        "文件名实参原样保留"
    );
}

// ===== 空表骨架 / End 无 Start 形状 =====

#[test]
fn empty_list_skeleton_and_end_without_start() {
    let mut p = flow_save::PreloadState::default();
    // End 无 Start：[mgr+0xC]=0 → 数值 = now/1000（确定性形状）。
    p.preload_gen_end("out.txt", 300000);
    assert_eq!(
        p.generated_script.as_deref(),
        Some(concat!(
            "function PreloadFiles takes nothing returns nothing\n\r\n",
            "\tcall PreloadEnd( 300.0 )\r\n",
            "\nendfunction\n\n\r\n",
        )),
        "空表仍写骨架（[mgr+8]≤0 跳条目循环；头/尾/收尾照写）"
    );
}

// ===== 空名两道门（0x6f1f211e 取串零 ∨ 0x6f1f2122 首字节零） =====

#[test]
fn empty_filename_two_gates_early_exit() {
    let mut p = flow_save::PreloadState::default();
    assert!(p.preload("Keep.mdx"));
    p.preload_gen_start(1000);
    p.preload_gen_end("", 1500);
    assert_eq!(p.gen_empty_name_rejects, 1, "空名早退计数");
    assert!(p.generated_script.is_none(), "不建文件不写");
    assert!(p.gen_filename.is_none());
    assert_eq!(p.requests.len(), 1, "早退不动队列");
    // 门 2＝首字节零：Rust `&str` 的空串判据与「取串结果零 ∨ [esi]==0」两道门同一承载面。
}

// ===== AddRequest：FIFO 序＋大小写敏感查重（E-0221 事实③/摘要 S17） =====

#[test]
fn fifo_order_and_case_sensitive_dedup() {
    let mut p = flow_save::PreloadState::default();
    assert!(p.preload("war3mapImported\\A.mdx"));
    assert!(p.preload("B.tga"));
    assert!(!p.preload("readme.txt"), "后缀门拒");
    assert!(
        p.preload("war3mapImported\\A.mdx"),
        "同内容再请求：后缀门仍过"
    );
    assert_eq!(
        p.requests,
        vec!["war3mapImported\\A.mdx", "B.tga"],
        "查重命中整条跳过、序不变（FIFO 尾插）"
    );
    assert_eq!(
        p.gen_dedup_skips, 1,
        "intern 等值（Storm!508 大小写敏感）命中计数"
    );
    assert!(
        p.preload("war3mapImported\\a.mdx"),
        "大小写不同＝不同串，入队"
    );
    assert_eq!(p.requests.len(), 3, "大小写敏感：a.mdx ≠ A.mdx");
    assert_eq!(p.gen_dedup_skips, 1);
}

// ===== 转义内环界（写支 0x6f2126 转义环字节转录） =====

#[test]
fn escape_backslash_bounds_exact() {
    let esc = |s: &str| flow_save::escape_preload_entry(s.as_bytes());
    // 唯一转义种类 \ → \\。
    assert_eq!(esc("a\\b.blp"), b"a\\\\b.blp");
    assert_eq!(esc("plain.blp"), b"plain.blp");
    // 源界 min(len,0x104)＋目的位守卫合流：259 普通字符全保留；第 260 普通字符
    // 被守卫截（写前 dest=259 > 0x102——守护先于写，逐字符成立）。
    let plain259: String = "x".repeat(259);
    assert_eq!(esc(&plain259).len(), 259, "目的位 0..=0x102 全写");
    let plain260: String = "x".repeat(260);
    assert_eq!(
        esc(&plain260),
        plain259.as_bytes(),
        "第 260 普通字符被守卫截停"
    );
    let plain300: String = "x".repeat(300);
    assert_eq!(
        esc(&plain300),
        plain259.as_bytes(),
        "源界 0x104＋守卫合流截断"
    );
    // 目的位 >0x102 停：130 个反斜杠恰产 130 对（260 字节）；第 131 停（同输出）。
    let bs130: String = "\\".repeat(130);
    let bs131: String = "\\".repeat(131);
    assert_eq!(esc(&bs130).len(), 260, "转义对终止于 0x103");
    assert_eq!(esc(&bs131), esc(&bs130), "第 131 对被目的位守卫截停");
    // 259 普通字符后的转义：目的位 259 > 0x102 → 该字符连同转义被截（守护先于写）。
    let mixed: String = format!("{}\\", "x".repeat(259));
    assert_eq!(esc(&mixed), "x".repeat(259).as_bytes());
}

// ===== 计时链向量（Python 位精确独立计算；勘误候选①见任务记录） =====

#[test]
fn timing_value_bits_and_format() {
    let v = |now: u32, start: u32| flow_save::preload_end_value(now, start);
    // f64 位型（struct.pack '<d' 独立计算）＋盘上 %.1f 串双钉。
    let cases: [(u32, u32, u64, &str); 8] = [
        (1000, 1000, 0x0000_0000_0000_0000, "0.0"),
        (1100, 1000, 0x3fb9_9999_a000_0000, "0.1"),
        (1500, 1000, 0x3fe0_0000_0000_0000, "0.5"),
        (2500, 1000, 0x3ff8_0000_0000_0000, "1.5"),
        (6000, 1000, 0x4014_0000_0000_0000, "5.0"),
        (100, 200, 0x4140_46de_a000_0000, "2133437.2"), // 回绕形状（无符号除负差）
        (u32::MAX, 0, 0x4150_624d_e000_0000, "4294967.5"), // f32 升 2^32 形状
        (301_000, 1000, 0x4072_c000_0000_0000, "300.0"),
    ];
    for (now, start, bits, text) in cases {
        let value = v(now, start);
        assert_eq!(value.to_bits(), bits, "now={now} start={start}");
        assert_eq!(format!("{value:.1}"), text, "vsprintf %.01f 盘上串");
    }
}

// ===== 宿主落盘边界：受控临时目录截断语义与路径边界 =====

#[test]
fn write_truncates_existing_file() {
    let dir = temp_root("write");
    fs::create_dir_all(&dir).expect("建临时目录");
    let target = "preload_out.txt";
    // 预置长内容——CREATE_ALWAYS 截断=清零重写。
    fs::write(
        dir.join(target),
        b"PREEXISTING-LONG-CONTENT-0123456789".repeat(16),
    )
    .unwrap();
    let script = "function PreloadFiles takes nothing returns nothing\n\r\n";
    let written = flow_save::write_preload_gen_file(&dir, target, script).expect("落盘");
    assert_eq!(written, script.len());
    assert_eq!(
        fs::read(dir.join(target)).unwrap(),
        script.as_bytes(),
        "已有文件被截断重写"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn write_path_boundary_rejects_escape() {
    let dir = temp_root("boundary");
    fs::create_dir_all(&dir).expect("建临时目录");
    // 产品安全边界（复用 0x6f1e2580 拒 .. / :＋起分隔符拒）：不触目录外。
    for bad in ["..\\evil.txt", "C:\\evil.txt", "\\evil.txt", "/evil.txt"] {
        match flow_save::write_preload_gen_file(&dir, bad, "x") {
            Err(flow_save::PreloadGenWriteError::PathEscape) => {}
            other => panic!("{bad} 应边界拒，实得 {other:?}"),
        }
    }
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 0, "边界拒零盘面副作用");
    let _ = fs::remove_dir_all(&dir);
}

// ===== JASS 入口（TickExecCore 桥）：注入钟接线与空名门机械序 =====

fn slot(kind: u8, value: i32) -> Slot {
    Slot { kind, value }
}
fn s(v: i32) -> Slot {
    slot(war3::jass::slot_kind::STRING, v)
}
fn call(core: &mut TickExecCore, name: &str, args: &[Slot]) -> Slot {
    core.try_call(name, args)
        .unwrap_or_else(|e| panic!("{name}: {}", e.what))
}
fn err(core: &mut TickExecCore, name: &str, args: &[Slot]) -> NativeUnsupported {
    match core.try_call(name, args) {
        Ok(v) => panic!("{name} 应结构化拒，实得 {v:?}"),
        Err(e) => e,
    }
}
fn literals(core: &mut TickExecCore, names: &[&str]) {
    let mut v = vec!["#null".to_string()];
    v.extend(names.iter().map(|n| n.to_string()));
    core.set_literal_strings(&v);
}

fn temp_root(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("war3rs-pge0221-{}-{tag}", std::process::id()))
}

#[test]
fn bridge_clock_wiring_and_empty_gate_order() {
    let mut core = TickExecCore::new();
    literals(&mut core, &["Session.mdx", "out.txt"]);
    // 注入钟未接线：非空名结构化拒（禁静默 0）。
    err(&mut core, "PreloadGenStart", &[]);
    err(&mut core, "PreloadGenEnd", &[s(2)]);
    // 空名门先于取时站（0x6f212632 在写支体内）——钟未接线时空名仍按原版早退。
    call(&mut core, "PreloadGenEnd", &[s(0)]);
    assert_eq!(core.misc_ui_flow().preload.gen_empty_name_rejects, 1);
    assert!(core.misc_ui_flow().preload.generated_script.is_none());
    // 接线后全链：Start 存钟 → Preload 入队 → End 全文件字节。
    core.set_preload_clock_ms(2000);
    call(&mut core, "PreloadGenStart", &[]);
    call(&mut core, "Preload", &[s(1)]);
    core.set_preload_clock_ms(3000);
    call(&mut core, "PreloadGenEnd", &[s(2)]);
    let p = &core.misc_ui_flow().preload;
    assert_eq!(p.gen_start_tick, 2000, "Start 取时站存 [mgr+0xC]");
    assert_eq!(
        p.generated_script.as_deref(),
        Some(concat!(
            "function PreloadFiles takes nothing returns nothing\n\r\n",
            "\tcall Preload( \"Session.mdx\" )\r\n",
            "\tcall PreloadEnd( 1.0 )\r\n",
            "\nendfunction\n\n\r\n",
        ))
    );
}
