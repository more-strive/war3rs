//! E-0311 任务（Quest）／排行榜（Leaderboard）／多面板（Multiboard）首批可落码契约
//! Q1–Q6 验收测试（Q2-W 写码窗，2026-12-02；纯消费零 REA job、零 War3.exe 启动）。
//!
//! 证据契约＝`docs/evidence/e0311.md`「首批可落码契约」Q1–Q6。预期值**全部由本套件机械
//! 解析在档证据**（不手抄）：
//! - `evidence/parsers/probe_e0311_quest_board_emu.py`（sha256 钉值）：96 组 `chk(name, got,
//!   exp)` 调用点——检查名与预期表达式取自探针原文，循环调用点按探针自身的 `specs`／
//!   `flag_natives` 数据表展开；驱动按探针源序把同一串 `m.call` 实参打到产品上，游标走完
//!   即输入侧同样不手抄。四份在档证据按 `e0311.md` 登记的 sha256 钉值。
//! - `evidence/summaries/e0311-quest-board-emu.txt`：自检行 `96/96 PASS` 与摘要行内全部
//!   字面值（二次对拍面）。
//! - `evidence/summaries/e0311-quest-board-static.txt` §2／§3／§7：类身份锚、`vt+0x5c` 槽、
//!   75 native 归档表（×`NATIVE_TABLE` 逐行互证；并作桥覆盖名单）。
//!
//! 对拍口径：探针在 `uc_emu32` 真字节执行台上读的是 32 位寄存器／内存 dword（无符号），
//! 产品读面为 `i32`／`bool`——比较统一按 32 位位型归一。探针 rig 的替身（队色表、皮肤
//! 查表、代理桶 (idx, tag)）不是引擎真值：产品侧对应面为显式供给（`add_item` 队色实参／
//! `set_skin_default_icon`），测试以探针 rig 的同一替身值驱动。rig 内部指针 ↔ 产品 id。

#![allow(dead_code)]

mod common;

#[path = "quest_board_e0311/bridge.rs"]
mod bridge;
#[path = "quest_board_e0311/bridge_flows.rs"]
mod bridge_flows;
#[path = "quest_board_e0311/driver.rs"]
mod driver;
#[path = "quest_board_e0311/harness.rs"]
mod harness;
#[path = "quest_board_e0311/probe.rs"]
mod probe;
#[path = "quest_board_e0311/vec_q1.rs"]
mod vec_q1;
#[path = "quest_board_e0311/vec_q2.rs"]
mod vec_q2;
#[path = "quest_board_e0311/vec_q3.rs"]
mod vec_q3;

use driver::{compare, Got};
use harness::{eval, norm, num_after, str_after, Env, Py};
use probe::*;

/// 四份在档证据的身份钉值（`docs/evidence/e0311.md` 登记）与自检行。
#[test]
fn evidence_identity_pins() {
    let ev = evidence();
    for (rel, sha, ok) in pin_results(ev) {
        assert!(ok, "{rel} sha256 {sha} ≠ 登记钉值");
        eprintln!("E0311 pin {rel} sha256={sha}");
    }
    let emu = ev
        .summary_emu
        .lines()
        .find(|l| l.contains("自检结果"))
        .expect("emu 摘要缺自检行");
    assert_eq!(&all_nums(emu)[..3], &[96, 96, 0], "emu 自检行 {emu}");
    let stat = ev
        .summary_static
        .lines()
        .find(|l| l.contains("自检结果"))
        .expect("static 摘要缺自检行");
    assert_eq!(&all_nums(stat)[..3], &[142, 142, 0], "static 自检行 {stat}");
    // 摘要 Game.dll sha256 行＝登记值；静态探针目标钉值同源。
    let dll = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
    assert!(
        ev.summary_emu.contains(dll) && ev.summary_static.contains(dll),
        "摘要 Game.dll sha256 行"
    );
    assert!(
        ev.probe_static.contains("EXPECTED_GAME_SHA256")
            && ev.probe_static.contains("GAME_DLL_REL"),
        "静态探针目标钉值常量名"
    );
}

/// 探针调用点抽取的结构对账：循环体内 `chk` 调用点恰 4 处（`specs` 1＋`flag_natives` 3），
/// 数据表行数 3／5／5；三段预期合计 96＝摘要自检总数。
#[test]
fn probe_call_sites_structure() {
    let ev = evidence();
    let probe = &ev.probe_emu;
    let sites = chk_sites(probe);
    let loops: Vec<LoopKind> = sites
        .iter()
        .filter(|s| s.kind != LoopKind::Single)
        .map(|s| s.kind)
        .collect();
    assert_eq!(
        loops,
        vec![
            LoopKind::Specs,
            LoopKind::Flags,
            LoopKind::Flags,
            LoopKind::Flags
        ],
        "循环体内 chk 调用点"
    );
    assert_eq!(probe_list(probe, "specs").items().len(), 3, "specs 三行");
    assert_eq!(
        probe_list(probe, "flag_natives").items().len(),
        5,
        "flag_natives 五行"
    );
    assert_eq!(
        probe_list(probe, "sample_items").items().len(),
        5,
        "sample_items 五行"
    );
    let [s1, s2, s3] = split_by_section(&sites, |s| s.line, probe);
    // 占位环境覆盖全部 rig 名（此处只数预期条数，不估值）。
    let mut ph = Env::new();
    for (k, v) in [
        ("q_ptrs", Py::List(vec![])),
        ("qi1", Py::Int(0)),
        ("qi2", Py::Int(0)),
        ("exp_c2", Py::Int(0)),
        ("lb_proxy", Py::Int(0)),
        ("mb", Py::Int(0)),
    ] {
        ph.insert(k.to_string(), v);
    }
    let total = expand_expected(
        &s1,
        probe_list(probe, "specs").items(),
        probe_list(probe, "flag_natives").items(),
        &ph,
    )
    .len()
        + expand_expected(&s2, &[], &[], &ph).len()
        + expand_expected(&s3, &[], &[], &ph).len();
    let declared = all_nums(
        ev.summary_emu
            .lines()
            .find(|l| l.contains("自检结果"))
            .unwrap(),
    )[1];
    assert_eq!(total as i64, declared, "三段预期数合计＝摘要自检总数");
    assert_eq!(
        (s1.len(), s2.len(), s3.len()),
        (20, 32, 30),
        "三段 chk 静态调用点数"
    );
}

/// Q1 任务系统 34 组（探针 `run_q1_quest`）。
#[test]
fn emu_vectors_q1_quest() {
    let ev = evidence();
    let probe = &ev.probe_emu;
    let [sites, _, _] = split_by_section(&chk_sites(probe), |s| s.line, probe);
    let [calls, _, _] = split_by_section(&m_calls(probe), |c| c.line, probe);
    let q1 = vec_q1::run(probe, &calls);
    let expected = expand_expected(
        &sites,
        probe_list(probe, "specs").items(),
        probe_list(probe, "flag_natives").items(),
        &q1.env,
    );
    assert_eq!(expected.len(), 34);
    compare("Q1 任务（emu 34 组）", &q1.got, &expected);
}

/// Q2 排行榜 32 组（探针 `run_q2_leaderboard`）。
#[test]
fn emu_vectors_q2_leaderboard() {
    let ev = evidence();
    let probe = &ev.probe_emu;
    let [_, sites, _] = split_by_section(&chk_sites(probe), |s| s.line, probe);
    let [_, calls, _] = split_by_section(&m_calls(probe), |c| c.line, probe);
    let (got, env) = vec_q2::run(probe, &calls);
    let expected = expand_expected(&sites, &[], &[], &env);
    assert_eq!(expected.len(), 32);
    compare("Q2 排行榜（emu 32 组）", &got, &expected);
}

/// Q3 多面板 30 组（探针 `run_q3_multiboard`）。
#[test]
fn emu_vectors_q3_multiboard() {
    let ev = evidence();
    let probe = &ev.probe_emu;
    let [_, _, sites] = split_by_section(&chk_sites(probe), |s| s.line, probe);
    let [_, _, calls] = split_by_section(&m_calls(probe), |c| c.line, probe);
    let (got, env) = vec_q3::run(probe, &calls);
    let expected = expand_expected(&sites, &[], &[], &env);
    assert_eq!(expected.len(), 30);
    compare("Q3 多面板（emu 30 组）", &got, &expected);
}

/// 摘要 `e0311-quest-board-emu.txt` 行内全部字面值 × 产品观察值（二次对拍），并双跑
/// 三段驱动对拍确定性。
#[test]
fn emu_summary_lines_cross_check() {
    let ev = evidence();
    let probe = &ev.probe_emu;
    let sum = &ev.summary_emu;
    let [c1, c2, c3] = split_by_section(&m_calls(probe), |c| c.line, probe);
    let q1 = vec_q1::run(probe, &c1);
    let (g2, _) = vec_q2::run(probe, &c2);
    let (g3, _) = vec_q3::run(probe, &c3);
    // 独立重跑：各段观察值须与首跑全等（确定性）。
    let q1b = vec_q1::run(probe, &c1);
    assert_eq!(q1b.got, q1.got, "Q1 双跑确定性");
    let (g2b, _) = vec_q2::run(probe, &c2);
    assert_eq!(g2b, g2, "Q2 双跑确定性");
    let (g3b, _) = vec_q3::run(probe, &c3);
    assert_eq!(g3b, g3, "Q3 双跑确定性");

    let get = |g: &Got, name: &str| -> Py {
        norm(g.get(name).unwrap_or_else(|| panic!("观察缺 {name}")))
    };
    let blank = Env::new();

    // 1) `CQuestManager_CreateQuest(E,D,R) -> 0x…, flags=0xNN (exp 0xNN)` ×3。
    let mut create_lines = 0;
    for line in sum
        .lines()
        .filter(|l| l.contains("CQuestManager_CreateQuest("))
    {
        let it = eval(
            &format!("({})", paren_after(line, "CQuestManager_CreateQuest")),
            &blank,
        )
        .items()
        .to_vec();
        let flags = num_after(line, "flags=");
        assert_eq!(flags, num_after(line, "(exp "), "探针 got==exp 行");
        let name = format!(
            "q1_create_{}_{}_{}_flags",
            it[0].as_i64(),
            it[1].as_i64(),
            it[2].as_i64()
        );
        assert_eq!(get(&q1.got, &name), Py::Int(flags), "摘要行 {name}");
        create_lines += 1;
    }
    assert_eq!(create_lines, 3);
    let q0f = num_after(sum, "q[0] 终态 flags=");
    assert_eq!(
        Py::Int(q1.q0_final_flags as i64),
        Py::Int(q0f),
        "摘要行 q[0] 终态 flags"
    );

    // 2) `ARGB8888 打包对拍: (R,G,B,A)->0x…, (R,G,B,A)->0x…`。
    let line = sum
        .lines()
        .find(|l| l.contains("ARGB8888 打包对拍"))
        .unwrap();
    let tail = line.split("ARGB8888 打包对拍: ").nth(1).unwrap();
    let pairs: Vec<&str> = tail.split(", ").collect();
    assert_eq!(pairs.len(), 2);
    for (pair, name) in pairs
        .iter()
        .zip(["q2_argb_label_trunc", "q2_argb_value_exact"])
    {
        let (tup, val) = pair.split_once("->").unwrap();
        let t = eval(tup, &blank).items().to_vec();
        assert_eq!(t.len(), 4);
        let packed = war3::world_runtime::quest_board::pack_argb(
            t[0].as_i64() as i32,
            t[1].as_i64() as i32,
            t[2].as_i64() as i32,
            t[3].as_i64() as i32,
        );
        assert_eq!(
            Py::Int(packed as i64),
            Py::Int(i64::from_str_radix(&val[2..], 16).unwrap()),
            "摘要 ARGB 行 {pair}"
        );
        assert_eq!(
            get(&g2, name),
            Py::Int(packed as i64),
            "摘要 ARGB 行 ↔ 观察值 {name}"
        );
    }

    // 3) `SortByValue(1/0)=([…], […])`／`SortByPlayer(1/0)=([…], […])`／
    //    `SortByLabel(1/0, 大小写敏感)=[…] / […]` ×3。
    for (key, asc, desc) in [
        ("SortByValue", "q2_sort_val_asc", "q2_sort_val_desc"),
        ("SortByPlayer", "q2_sort_player_asc", "q2_sort_player_desc"),
        ("SortByLabel", "q2_sort_label_asc", "q2_sort_label_desc"),
    ] {
        let line = sum
            .lines()
            .find(|l| l.contains(&format!("{key}(1/0")))
            .unwrap();
        // 取 `=` 之后：Value/Player 为二元组 `(升, 降)`；Label 为 `升 / 降`。
        let tail = line.split_once('=').unwrap().1.trim();
        let (a, b) = if tail.starts_with('(') {
            let t = eval(tail, &blank).items().to_vec();
            assert_eq!(t.len(), 2);
            (t[0].clone(), t[1].clone())
        } else {
            let (x, y) = tail.split_once(" / ").unwrap();
            (eval(x.trim(), &blank), eval(y.trim(), &blank))
        };
        assert_eq!(get(&g2, asc), norm(&a), "摘要行 {asc}");
        assert_eq!(get(&g2, desc), norm(&b), "摘要行 {desc}");
    }

    // 4) 扩容行：旧格(1,1)／新行(3,0)／新列(0,2) 的格值。
    let line = sum.lines().find(|l| l.contains("扩容 3x2->4x3")).unwrap();
    for (key, name) in [
        ("旧格(1,1)=", "q3_expand_keep_R1C1"),
        ("新行(3,0)=", "q3_expand_newrow_has_defval"),
        ("新列(0,2)=", "q3_expand_newcol_empty_val"),
    ] {
        let want = str_after(line, key);
        let first = match get(&g3, name) {
            Py::Str(s) => s,
            Py::Tuple(v) => match &v[0] {
                Py::Str(s) => s.clone(),
                other => panic!("{name} 首项须字符串，得 {other:?}"),
            },
            ref other => panic!("{name} 须字符串/元组，得 {other:?}"),
        };
        assert_eq!(first, want, "摘要扩容行 {key}");
    }

    // 5) 缩行行：`[mb+0x1b0]=N 但链表实存 count=N rows=[…]`。
    let line = sum.lines().find(|l| l.contains("缩行 4x1->1x1")).unwrap();
    assert_eq!(
        get(&g3, "q3_shrink_row_bug_field"),
        Py::Int(num_after(line, "[mb+0x1b0]=")),
        "摘要缩行字段"
    );
    assert_eq!(
        get(&g3, "q3_shrink_row_bug_list_cnt"),
        Py::Int(num_after(line, "count=")),
        "摘要缩行实存计数"
    );
    let at = line.find("rows=").unwrap() + "rows=".len();
    let end = at + line[at..].find(']').unwrap() + 1;
    let rows = eval(&line[at..end], &blank);
    assert_eq!(
        get(&g3, "q3_shrink_row_bug_survivors"),
        norm(&rows),
        "摘要缩行残留行"
    );
    // 缩列行在场（`缩列 4x3->4x1 精确保留列0`）——其操作实参已由 Q3 驱动游标核对。
    assert!(
        sum.lines().any(|l| l.contains("缩列 4x3->4x1")),
        "摘要缩列行"
    );
}
