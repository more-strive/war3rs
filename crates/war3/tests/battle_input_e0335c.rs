//! 对局输入链 INPUT-W3 纯消费写码窗验收（2026-12-07）——E-0335 INPUT-EV3
//! 三件沿留消费：Q5 FUN_6f373c00 逐句（预算 0xc 消费点）／Q1 注入链与
//! handler 栈（末跳=显式回调）／Q8 三型 +0x340 覆写体。
//!
//! 预期值**全自机械解析**：两摘要（`evidence/summaries/e0335c-input-ev3-
//! {static,emu}.txt`，LF 归一 sha256 身份钉）＋探针源字节门
//! (`probe_e0335c_input_ev3_static.py`)＋权威档 `docs/evidence/e0335.md`
//! 增补节（三模式臂表行／Q8 普查行），不手抄、不取自本实现输出。行为面
//! 期望产出＝契约形状（INPUT-EV3 Q1/Q5/Q8 转录），产品承载见
//! `game_input::{selection_commit, handler_stack, modes, ability_override}`。
//!
//! 摘要 sha256 身份钉＝**LF 归一后哈希**（隔离树 git archive 检出形免疫，
//! INPUT-W2 同口径）。
//!
//! 分节：S1 摘要身份与解析器自检；S2 Q5 提交原语逐句（预算点/四路/大环/
//! 零路/快照输出）；S3 注入链闭环（slot14→CGameUI 门→[0x1b4]→模式臂→
//! 存档栈顶直调）＋三模式臂表；S4 Q8 普查与三型覆写核。

use std::path::Path;

mod common;

use war3::game_input::{
    ability_override as ao, handler_stack as hs, modes as md, selection_commit as sc,
};

const SUM_E: &str = "evidence/summaries/e0335c-input-ev3-emu.txt";
const SUM_S: &str = "evidence/summaries/e0335c-input-ev3-static.txt";
const PROBE_S: &str = "evidence/parsers/probe_e0335c_input_ev3_static.py";
const DOC: &str = "docs/evidence/e0335.md";
/// LF 归一后哈希（e0335.md 增补节所载值同源——本件身份钉重算对拍）。
const SHA_E: &str = "c76b641bbb6d69819dfea0e9cc5a44c3b0ec0fb355884c41a08ad6786d8f4e1b";
const SHA_S: &str = "742927e8b32ace8f9f021ebe097d17d502320908894112fee8cd1017ec0ee634";
/// 断言计数（两摘要「-- 合计」行机械解析对拍）。
const COUNT_S: u32 = 107;
const COUNT_E: u32 = 22;

// ─────────────────────────
// 机械解析器（INPUT-W2 b 件同形助手）
// ─────────────────────────

fn read_repo(p: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../").join(p);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("读 {p} 失败：{e}"))
}

fn assert_sha_lf(p: &str, want: &str) {
    use std::fmt::Write as _;
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../").join(p))
        .unwrap_or_else(|e| panic!("读 {p} 失败：{e}"));
    let lf: Vec<u8> = bytes.into_iter().filter(|&b| b != b'\r').collect();
    let digest = common::sha256(&lf);
    let mut h = String::new();
    for b in &digest {
        write!(&mut h, "{b:02x}").unwrap();
    }
    assert_eq!(h, want, "{p} 身份钉（LF 归一）");
}

/// 首个含 needle 的行（无则 panic——解析器自检）。
fn line_of<'a>(text: &'a str, needle: &str) -> &'a str {
    text.lines()
        .find(|l| l.contains(needle))
        .unwrap_or_else(|| panic!("摘要行缺失：{needle}"))
}

/// 行内全部 `0x` 十六进制 token（顺序保留）。
fn hexes(line: &str) -> Vec<u32> {
    let mut out = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b'0' && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X') {
            let start = i + 2;
            let mut end = start;
            while end < bytes.len() && bytes[end].is_ascii_hexdigit() {
                end += 1;
            }
            if end > start {
                out.push(u32::from_str_radix(&line[start..end], 16).unwrap());
                i = end;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn first_hex(line: &str) -> u32 {
    hexes(line)
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("行无 0x token：{line}"))
}

/// needle 起的行内子串（长行的定位抽取——hex 序随 needle 起算）。
fn after<'a>(text: &'a str, needle: &str) -> &'a str {
    let p = text
        .find(needle)
        .unwrap_or_else(|| panic!("缺锚：{needle}"));
    &text[p..]
}

/// 摘要 hits=['…'] 行的全部站值。
fn hits_line(text: &str, needle: &str) -> Vec<u32> {
    hexes(line_of(text, needle))
}

/// 行内最后一个 0x token（`@站址` 形行取站址；行首体 VA 形行须配合 first_hex）。
fn last_hex(line: &str) -> u32 {
    hexes(line)
        .into_iter()
        .last()
        .unwrap_or_else(|| panic!("行无 0x token：{line}"))
}

/// needle 之后首个 hex token（DOC 站址形——needle 定位到「站 」止、
/// 「站 」后紧跟站址；needle 内 0x token 不误采，多站行各自用精确 needle）。
fn site_after(text: &str, needle: &str) -> u32 {
    let p = text
        .find(needle)
        .unwrap_or_else(|| panic!("缺锚：{needle}"));
    first_hex(&text[p + needle.len()..])
}

/// start_needle 起（**含 needle 本体**）、end_needle 前的段（DOC 多臂同行
/// 的段切割；needle 须选唯一出现或带前缀消歧）。
fn segment<'a>(text: &'a str, start_needle: &str, end_needle: &str) -> &'a str {
    let all = after(text, start_needle);
    match all.find(end_needle) {
        Some(p) => &all[..p],
        None => panic!("段切割 end 缺失：{end_needle}"),
    }
}

/// start_needle **之后**（不含 needle）、end_needle 前的段（名单段切割）。
fn segment_after<'a>(text: &'a str, start_needle: &str, end_needle: &str) -> &'a str {
    let p = text
        .find(start_needle)
        .unwrap_or_else(|| panic!("缺锚：{start_needle}"));
    let rest = &text[p + start_needle.len()..];
    match rest.find(end_needle) {
        Some(q) => &rest[..q],
        None => panic!("段切割 end 缺失：{end_needle}"),
    }
}

/// 探针源 b"…" 字面解码（\xNN 转义＋直通 ASCII；marker 后首个）。
fn py_bytes_after(probe: &str, marker: &str) -> Vec<u8> {
    let pos = probe
        .find(marker)
        .unwrap_or_else(|| panic!("探针缺 marker：{marker}"));
    let rest = &probe[pos..];
    let open = rest.find("b\"").expect("缺 b\"");
    let body = &rest[open + 2..];
    let mut out = Vec::new();
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => break,
            '\\' => {
                let e = chars.next().expect("转义截断");
                match e {
                    'x' => {
                        let h1 = chars.next().expect("\\x 截断");
                        let h2 = chars.next().expect("\\x 截断");
                        out.push(u8::from_str_radix(&format!("{h1}{h2}"), 16).expect("坏 \\x"));
                    }
                    'n' => out.push(b'\n'),
                    't' => out.push(b'\t'),
                    'r' => out.push(b'\r'),
                    '\\' => out.push(b'\\'),
                    '"' => out.push(b'"'),
                    '0' => out.push(0),
                    other => panic!("未支持转义 \\{other}"),
                }
            }
            other => out.extend_from_slice(other.to_string().as_bytes()),
        }
    }
    out
}

// ─────────────────────────
// S1 摘要身份与解析器自检
// ─────────────────────────

#[test]
fn s1_summary_identity_and_counter() {
    assert_sha_lf(SUM_E, SHA_E);
    assert_sha_lf(SUM_S, SHA_S);
    // 合计行计数对拍（解析器自检＋数量钉）。
    let s = read_repo(SUM_S);
    let e = read_repo(SUM_E);
    let count_line = |t: &str| -> (u32, u32) {
        let l = line_of(t, "-- 合计");
        let nums: Vec<u32> = l
            .split(|c: char| !c.is_ascii_digit())
            .filter(|w| !w.is_empty())
            .filter_map(|w| w.parse().ok())
            .collect();
        (nums[0], nums[1])
    };
    let (ps, fs) = count_line(&s);
    assert_eq!((ps, fs), (COUNT_S, 0), "static 合计行");
    let (pe, fe) = count_line(&e);
    assert_eq!((pe, fe), (COUNT_E, 0), "emu 合计行");
    // 目标哈希＝两摘要首行 title（哈希在 title 行，不在断言行）。
    assert!(
        s.lines().next().unwrap().contains("e04d1716"),
        "static 首行目标哈希"
    );
    assert!(
        e.lines().next().unwrap().contains("e04d1716"),
        "emu 首行目标哈希"
    );
}

// ─────────────────────────
// S2 Q5 提交原语逐句（预算点/四路/大环/零路/快照输出）
// ─────────────────────────

/// 'lga+' 门站＝0x6f373c7f（权威面＝探针 bytes_at 实参＋档面原文；static
/// 摘要行标签 0x6f373c7e 为标签笔误——bytes_at 实参为准，登记注记）。
#[test]
fn s2_lga_gate_site_probe_cross() {
    let doc = read_repo(DOC);
    let probe = read_repo(PROBE_S);
    // 档面原文站值（Q5 步2 行「'lga+' 门（站 0x6f373c7f …」）。
    assert_eq!(
        site_after(&doc, "'lga+' 门**（站 "),
        sc::LGA_GATE_SITE,
        "档面站==产品锚（0x6f373c7f）"
    );
    // 探针 bytes_at 实参交叉（权威字节读取站址；check 标签 0x6f373c7e＝
    // 标签笔误，不采）。
    let marker = "Q5 'lga+' 门";
    let pp = &probe[probe.find(marker).expect("探针缺 lga marker")..];
    let ba = pp.find("bytes_at(").expect("探针缺 bytes_at");
    let p_site = first_hex(&pp[ba..]);
    assert_eq!(p_site, sc::LGA_GATE_SITE, "探针 bytes_at 站==产品锚");
    // 探针字节门＝拼接形 `b"\x81\x78\x0c" + struct.pack("<I", 0x2B61676C)`：
    // 三字节字面＋pack 立即数（LE）两源交叉。
    let three = py_bytes_after(&probe, marker);
    assert_eq!(
        three,
        [0x81, 0x78, 0x0c],
        "探针字节门前三字节（cmp [eax+0xc], imm32）"
    );
    assert!(
        pp.contains("struct.pack(\"<I\", 0x2B61676C)"),
        "pack 立即数在探针"
    );
    assert_eq!(sc::LGA_TAG, 0x2b61_676c, "'lga+' 立即数（LE 字节序读回）");
    // 摘要行标签笔误形状核（0x6f373c7e 在摘要行——与 bytes_at 实参互异＝
    // 登记注记的机械证据）。
    let sum = read_repo(SUM_S);
    let sline = line_of(&sum, "'lga+' 门");
    assert_eq!(first_hex(sline), 0x6f37_3c7e, "摘要行标签（笔误形状在档）");
    assert_ne!(first_hex(sline), p_site, "标签≠bytes_at 实参＝笔误判据");
}

/// 预算 0xc 消费点站族（摘要四站行机械解析）与产品锚＋契约行为。
#[test]
fn s2_budget_station_family_and_contract() {
    let sum = read_repo(SUM_S);
    // 站族行（cmp/mov/cmove/cmovl——行首槽/立即数 token、行尾 @站址＝last_hex）。
    let cmp_line = line_of(&sum, "预算门 cmp byte [ecx],3");
    assert_eq!(last_hex(&cmp_line), sc::BUDGET_CMP_SITE);
    assert_eq!(
        last_hex(line_of(&sum, "预算值 mov edx,0xc")),
        sc::BUDGET_MOV_SITE
    );
    assert_eq!(
        last_hex(line_of(&sum, "cmove eax,edx")),
        sc::BUDGET_CMOVE_SITE
    );
    assert_eq!(
        last_hex(line_of(&sum, "min 钳 cmovl ecx,eax")),
        sc::BUDGET_CMOVL_SITE
    );
    // 提交数原语站（hits 恰 1）。
    let hits = hits_line(&sum, "call 0x6f1cb860 恰");
    assert_eq!(
        hits,
        vec![sc::FN_SUBMIT_COUNT, sc::BUDGET_SUBMIT_SITE],
        "行首体 VA＋体内恰 1 站 0x6f374359"
    );
    // 门族/slot 查询/容量两体站表恰值（「恰 N 站」字面＋hits 长度双源；
    // hits 行首＝体 VA，站数=len-1）。
    for (needle, fn_va, want_n) in [
        ("call 0x6f66e460 恰", sc::FN_GATE_A, 5usize),
        ("call 0x6f66ea60 恰", sc::FN_GATE_B, 5),
        ("call 0x6f651540 恰", sc::FN_SLOT_QUERY, 6),
        ("call 0x6f1bf980 恰", sc::FN_GRAN_QUERY, 2),
        ("call 0x6f1c8d30 恰", sc::FN_CAPACITY_ENSURE, 2),
    ] {
        let line = line_of(&sum, needle);
        assert_eq!(first_hex(line), fn_va, "{needle} 体 VA 行首");
        let n: u32 = line
            .split("恰 ")
            .nth(1)
            .and_then(|r| r.split_whitespace().next())
            .and_then(|w| w.parse().ok())
            .unwrap_or_else(|| panic!("恰 N 解析失败：{line}"));
        assert_eq!(n as usize, want_n, "{needle} 恰值");
        let stations = hits_line(&sum, needle);
        assert_eq!(
            stations.len(),
            want_n + 1,
            "{needle} hits 表长＝体 VA＋站表"
        );
        assert_eq!(stations[0], fn_va);
    }
    // 契约行为：kind==3 → 预算强制 0xc（emu 语义＝cmove eax,edx）＋min。
    use war3::game_input::selection::{COMMIT_KIND_FORCE_BUDGET, SEL_BUDGET};
    assert_eq!(SEL_BUDGET, 0xc, "预算值 0xc＝mov edx,0xc");
    assert_eq!(COMMIT_KIND_FORCE_BUDGET, 3, "预算门 cmp byte [ecx],3");
    assert_eq!(sc::PRIMARY_ZERO_GATE_SITE, 0x6f37_3c94);
}

/// Q5 行为面：四路＋大环＋零路的 kind 写序与收集/聚集面（契约形状向量，
/// 输入构造自 dump 控制流；期望产出独立推导）。
#[test]
fn s2_commit_path_vectors() {
    use sc::{CommitInputs, CommitMember, MemberFacts, SlotValidBits};
    #[derive(Default)]
    struct NoRefs;
    impl sc::CommitRefs for NoRefs {
        fn retain(&mut self, _o: u32) {}
        fn release(&mut self, _o: u32) {}
    }
    struct T;
    impl sc::CommitRefs for T {
        fn retain(&mut self, _o: u32) {}
        fn release(&mut self, _o: u32) {}
    }
    let m = |id: u32, f: MemberFacts| CommitMember { id, facts: f };
    let gate = MemberFacts {
        owner_match: true,
        gate_hit: true,
        valid_after_check: true,
        ..MemberFacts::default()
    };
    let mut refs = NoRefs;
    fn base<'a>(members: &'a [sc::CommitMember]) -> sc::CommitInputs<'a> {
        sc::CommitInputs {
            slot: 0,
            members,
            valid: SlotValidBits::default(),
            pflag: false,
            pflag2: false,
            arg7: false,
            arg8: false,
            arg9: false,
            budget: 0,
            gran: 0,
        }
    }

    // V1 早退：count==0 → None（不写 pByte）。
    let empty = base(&[]);
    assert!(sc::commit(&empty, &mut refs).is_none(), "V1 早退");

    // V2 路 1（owner==门通）：kind=1（pflag∧primary_valid）、预算透传。
    let members = [m(1, gate), m(2, gate)];
    let v2 = CommitInputs {
        valid: SlotValidBits {
            primary_valid: true,
            slot_query: true,
            primary_obj: 1,
            primary_check: true,
            ..SlotValidBits::default()
        },
        pflag: true,
        arg7: true,
        budget: 5,
        ..base(&members)
    };
    let r = sc::commit(&v2, &mut refs).expect("V2 非早退");
    assert_eq!(r.path, sc::CommitPath::GateMatchAll);
    assert_eq!(r.kind_byte, 1);
    assert_eq!(r.budget_effective, 5, "kind≠3 → 预算透传（cmovl min）");
    assert_eq!(
        r.collected,
        vec![1],
        "主对象=句柄解析（primary_valid→primary_obj）"
    );
    assert_eq!(r.aggregated, vec![2]);
    assert_eq!(r.submitted, 1);
    assert_eq!(
        r.out,
        sc::CommitSnapshot {
            cap: 1,
            count: 1,
            arr: vec![1],
            gran: 0
        }
    );

    // V3 路 1 收尾反形：primary_valid==0 → kind=3 → 预算强制 0xc；主对象
    // 回落 arr[0]（句柄解析对象不换用——dump `if ((param_4 != 0) &&
    // (local_1c != 0)) piVar5 = local_24;` 的 else 支＝piVar5 保持 arr[0]）。
    let members3 = [
        m(9, gate),
        m(
            8,
            MemberFacts {
                owner_match: false,
                ..gate
            },
        ),
    ];
    let v3 = CommitInputs {
        valid: SlotValidBits {
            slot_query: true,
            primary_check: true,
            ..SlotValidBits::default()
        },
        pflag: true,
        arg7: true,
        budget: 2,
        ..base(&members3)
    };
    let r3 = sc::commit(&v3, &mut refs).expect("V3 非早退");
    assert_eq!(r3.kind_byte, 3, "pflag∧primary_valid 不成立 → 3");
    assert_eq!(r3.budget_effective, 0xc, "kind==3 → cmove 预算:=0xc");
    assert_eq!(
        r3.collected,
        vec![9],
        "主对象回落 arr[0]（primary_check 投影三体尾判）"
    );

    // V4 路 2（owner==旗数）：无缓冲写入 → submitted=0、快照空；kind=pflag?1:3。
    let sub = MemberFacts {
        owner_match: true,
        subflag_4000: true,
        key_eq_primary: true,
        ..MemberFacts::default()
    };
    let members4 = [m(1, sub), m(2, sub)];
    let v4 = CommitInputs {
        members: &members4,
        valid: SlotValidBits {
            slot_query: true,
            ..SlotValidBits::default()
        },
        pflag: false,
        budget: 8,
        ..base(&[])
    };
    let r4 = sc::commit(&v4, &mut refs).expect("V4 非早退");
    assert_eq!(r4.path, sc::CommitPath::SubflagMatchAll);
    assert_eq!(
        r4.kind_byte, 3,
        "dump L346：pflag==0 → 3（不看 slot_query）"
    );
    assert!(r4.collected.is_empty(), "路 2 无缓冲写入（dump 直读）");
    assert_eq!(r4.aggregated, vec![1, 2]);
    assert_eq!(r4.submitted, 0, "min(预算, 收集数 0)");
    assert!(r4.out.arr.is_empty());

    // V5 大环形 A：kind 覆写门（primary_valid → 3）＋遍 1 清槽＋遍 2 收集。
    let sweep_a = MemberFacts {
        owner_match: true,
        owner_slot_eq: true,
        ..MemberFacts::default()
    };
    let members5 = [
        m(1, sweep_a),
        m(
            2,
            MemberFacts {
                owner_slot_eq: true,
                valid_after_check: true,
                ..MemberFacts::default()
            },
        ),
    ];
    let v5 = CommitInputs {
        members: &members5,
        valid: SlotValidBits {
            primary_valid: true,
            slot_query: true,
            ..SlotValidBits::default()
        },
        arg9: true,
        budget: 4,
        ..base(&[])
    };
    let r5 = sc::commit(&v5, &mut refs).expect("V5 非早退");
    assert_eq!(r5.path, sc::CommitPath::BroadSweep { param8_zero: true });
    assert_eq!(r5.kind_byte, 3, "形 A 覆写门：primary_valid → 3");
    assert_eq!(
        r5.cleared_slots,
        vec![1, 2],
        "遍 1＝直比∧门族全零→聚集＋清槽"
    );
    assert_eq!(r5.collected, vec![2], "遍 2＝slot 查询∧门族全零∧收集有效");
    assert_eq!(r5.submitted, 1);

    // V6 大环形 B：kind=初写保持、逐员容量保障事件序。
    let members6 = [
        m(1, sweep_a),
        m(
            2,
            MemberFacts {
                owner_match: true,
                valid_after_check: true,
                ..MemberFacts::default()
            },
        ),
        m(
            3,
            MemberFacts {
                owner_match: true,
                valid_after_check: true,
                ..MemberFacts::default()
            },
        ),
    ];
    let v6 = CommitInputs {
        members: &members6,
        valid: SlotValidBits {
            slot_query: true,
            ..SlotValidBits::default()
        },
        arg8: true,
        arg9: true,
        budget: 0xc,
        gran: 2,
        ..base(&[])
    };
    let r6 = sc::commit(&v6, &mut T).expect("V6 非早退");
    assert_eq!(r6.path, sc::CommitPath::BroadSweep { param8_zero: false });
    assert_eq!(r6.kind_byte, 3, "形 B 不覆写＝初写（pflag=false→3）");
    assert_eq!(r6.cleared_slots, vec![1], "形 B 遍 1 仅直比");
    assert_eq!(r6.collected, vec![2, 3]);
    assert_eq!(
        r6.capacity_events,
        vec![
            sc::FN_GRAN_QUERY,
            sc::FN_CAPACITY_ENSURE,
            sc::FN_GRAN_QUERY,
            sc::FN_CAPACITY_ENSURE
        ],
        "逐员容量保障两体"
    );

    // V7 零路：owner_count==0 → 首成员收集＋kind=3＋容量保障。
    let members7 = [m(
        7,
        MemberFacts {
            valid_after_check: true,
            ..MemberFacts::default()
        },
    )];
    let v7 = CommitInputs {
        members: &members7,
        budget: 3,
        ..base(&[])
    };
    let r7 = sc::commit(&v7, &mut refs).expect("V7 非早退");
    assert_eq!(r7.path, sc::CommitPath::FirstMember);
    assert_eq!(r7.kind_byte, 3, "零路尾写 3");
    assert_eq!(r7.budget_effective, 0xc);
    assert_eq!(r7.collected, vec![7]);
    assert_eq!(
        r7.capacity_events,
        vec![sc::FN_GRAN_QUERY, sc::FN_CAPACITY_ENSURE]
    );
    // dump L352：FUN_6f1bf980(1) 需要量=1。
}

// ─────────────────────────
// S3 注入链闭环（slot14→CGameUI 门→[0x1b4]→模式臂→存档栈顶直调）
// ─────────────────────────

/// 注入链站族（static 摘要 Q1 节行机械解析→产品锚逐项对拍；摘要行无站址
/// 的锚（域偏移字节形行）改从 DOC 增补节「站 0x…」token 抽取——两源互补）。
#[test]
fn s3_inject_chain_station_anchors() {
    let sum = read_repo(SUM_S);
    let doc = read_repo(DOC);
    // 使能门/转发读/尾跳三站（摘要行=字节形、站址=DOC「站 」token——needle
    // 避开 markdown 反引号交界）。
    assert!(line_of(&sum, "使能门 cmp [ecx+0x1ac],0").contains("83 B9 AC 01 00 00 00"));
    assert_eq!(site_after(&doc, "==0→返 0`（站 "), hs::ENABLE_GATE_SITE);
    assert!(line_of(&sum, "转发目标读 [ecx+0x1b4]").contains("8B 89 B4 01 00 00"));
    assert_eq!(site_after(&doc, "（读站 "), hs::FORWARD_READ_SITE);
    assert!(line_of(&sum, "转发尾跳 slot3").contains("FF 60 0C"));
    assert_eq!(
        site_after(&doc, "尾跳 [eax+0xc] 站 "),
        hs::FORWARD_TAILJMP_SITE
    );
    // 存档栈 push 原语两站（摘要行带站址）。
    assert_eq!(
        first_hex(line_of(&sum, "存档栈 push 原语")),
        hs::ARCHIVE_PUSH_WRITE_SITE,
        "0x6f34cd93（8B 45 08 8B 00 89 01）"
    );
    assert_eq!(
        first_hex(line_of(&sum, "存档栈 count++")),
        hs::ARCHIVE_COUNT_INC_SITE,
        "0x6f34cd9a（FF 46 04）"
    );
    // 取顶器两站（体 VA 行＋数组寻址字节行——站址在 DOC）。
    assert_eq!(
        first_hex(line_of(&sum, "栈顶取顶器 0x6f34f760 首读")),
        hs::FN_ARCHIVE_TOP,
        "cmp [game+0x1bc],0"
    );
    assert!(line_of(&sum, "取顶器 数组寻址").contains("8B 81 C0 01 00 00 8D 04 90"));
    assert_eq!(site_after(&doc, "数组寻址站 "), hs::ARCHIVE_TOP_ADDR_SITE);
    // 切换体三站（写站/ebx 取址站——ebx 站址在 DOC；写站行首 [g+0x1b4]
    // 域 token 在前＝last_hex）。
    assert_eq!(
        last_hex(line_of(&sum, "[g+0x1b4] 写站")),
        hs::SWITCH_WRITE_SITE
    );
    assert!(line_of(&sum, "ebx=&[g+0x1b4] 站").contains("8D 9E B4 01 00 00"));
    assert_eq!(site_after(&doc, "ebx=&[0x1b4] 站 "), hs::SWITCH_EBX_SITE);
    assert!(line_of(&sum, "FUN_6f356e50 恢复形").contains("0x6f34f760"));
    // 注入体三门一直调（==1/==4 两门字节行——站址在 DOC；直调站带站址）。
    assert!(line_of(&sum, "注入体 [e+0x28]==1 门").contains("8B 47 28 83 F8 01"));
    assert!(line_of(&sum, "注入体 ==4 比对").contains("83 F8 04"));
    assert_eq!(
        site_after(&doc, "[事件+0x28]∈{1,4} 门（站 "),
        hs::INJECT_GATE1_SITE
    );
    assert_eq!(
        site_after(&doc, "`8B 47 28 83 F8 01`、"),
        hs::INJECT_GATE4_SITE
    );
    assert_eq!(
        first_hex(line_of(&sum, "注入体 直调栈顶 slot3")),
        hs::INJECT_DIRECT_CALL_SITE,
        "FF 52 0C @0x6f3a0f8c"
    );
    // 事件构造链：ctor/按键位写站（站址在 DOC）/fire 站。
    assert_eq!(
        first_hex(line_of(&sum, "事件 ctor 调用")),
        0x6f36_7f6e,
        "E8 →0x6f35edb0 调用站"
    );
    assert_eq!(hs::SIGNAL_EVT_CTOR, 0x6f35_edb0);
    assert_eq!(
        last_hex(line_of(&sum, "slot14 0x1a0065 push")),
        0x6f36_7f63,
        "0x1a0065 码 push 站（行首码 token＝last_hex）"
    );
    assert!(line_of(&sum, "事件 +0x28←[鼠标事件+0x14]").contains("89 85 78 FF FF FF"));
    assert_eq!(site_after(&doc, "（写站 "), hs::SIGNAL_EVT_KEYBIT_SITE);
    assert_eq!(
        last_hex(line_of(&sum, "slot14 fire 经 vt+0x10")),
        hs::WF_SLOT4_FIRE_SITE,
        "@0x6f368013（行首 vt+0x10 槽 token＝last_hex）"
    );
    // 域锚自洽。
    assert_eq!(hs::CGAMEUI_ENABLED_FIELD, 0x1ac);
    assert_eq!(hs::CGAMEUI_HANDLER_FIELD, 0x1b4);
    assert_eq!(
        (
            hs::ARCHIVE_CAPACITY_FIELD,
            hs::ARCHIVE_COUNT_FIELD,
            hs::ARCHIVE_BASE_FIELD
        ),
        (0x1b8, 0x1bc, 0x1c0),
        "内联容器 {{容量,计数,基址}} 三连续域"
    );
    assert_eq!(hs::DRAGSCROLL_MGR_FIELD, 0x250);
    assert_eq!(hs::INIT_HANDLER_FIELD, 0x214);
    assert_eq!(hs::INIT_HANDLER_PUSH_SITE, 0x6f34_b6d8);
}

/// 三模式 slot3 臂表（DOC 增补节臂表段机械抽取→产品表逐项对拍；三模式
/// 同处一行——segment 切段；「五臂」列名四的档面不一致＝登记形状测试）。
#[test]
fn s3_mode_arm_tables_doc_cross() {
    let doc = read_repo(DOC);
    // CDragScrollMode 段（唯一锚「…五臂」；至「}；CSignalMode」）：标「五臂」
    // 而列名恰四。
    let scroll_seg = segment(
        &doc,
        "CDragScrollMode slot3=0x6f39fcd0 五臂",
        "}；CSignalMode",
    );
    assert!(scroll_seg.contains("五臂"), "档面「五臂」字面在档");
    let vals = hexes(scroll_seg);
    assert_eq!(vals[0], 0x6f39_fcd0, "段首 slot3 体 VA");
    assert_eq!(vals.len(), 9, "体 VA＋四 (码,体) 偶对＝9 个 0x token");
    assert_eq!(
        md::DRAG_SCROLL_ARMS.len(),
        4,
        "档面列名恰四——第五臂未转录登记"
    );
    for (code, body) in md::DRAG_SCROLL_ARMS {
        assert!(
            vals.contains(&code) && vals.contains(&body),
            "臂 ({code:#x},{body:#x}) 在档面段"
        );
    }
    // CSignalMode 段（start 带「}；」前缀消歧正文 L20 同名段；五项）。
    let sig_seg = segment(&doc, "}；CSignalMode slot3=0x6f3a0920", "}；CTargetMode");
    let sv = hexes(sig_seg);
    assert_eq!(sv[0], 0x6f3a_0920);
    assert_eq!(sv.len(), 11, "体 VA＋五偶对＝11 token");
    assert_eq!(md::SIGNAL_ARMS.len(), 5);
    for (code, body) in md::SIGNAL_ARMS {
        assert!(
            sv.contains(&code) && sv.contains(&body),
            "臂 ({code:#x},{body:#x})"
        );
    }
    // CTargetMode 段（六项，至「}。模式事件」）。
    let tgt_seg = segment(&doc, "}；CTargetMode slot3=0x6f3a09b0", "}。模式事件");
    let tv = hexes(tgt_seg);
    assert_eq!(tv[0], 0x6f3a_09b0);
    assert_eq!(tv.len(), 13, "体 VA＋六偶对＝13 token");
    assert_eq!(md::TARGET_ARMS.len(), 6);
    for (code, body) in md::TARGET_ARMS {
        assert!(
            tv.contains(&code) && tv.contains(&body),
            "臂 ({code:#x},{body:#x})"
        );
    }
    // 分派核：0x1a0065 注入臂归属（CDragScroll=0x6f3a0f50／CSignal=0x6f3a0fa0）。
    assert_eq!(
        md::dispatch_mode_arm(md::ModeKind::DragScroll, md::SIG_BUTTON_PRESS),
        Some(hs::FN_INJECT_SCROLL_PRESS)
    );
    assert_eq!(
        md::dispatch_mode_arm(md::ModeKind::Signal, md::SIG_BUTTON_PRESS),
        Some(hs::FN_SIGNAL_PRESS_ARM)
    );
    assert_eq!(md::SIG_BUTTON_PRESS, 0x1a_0065);
    assert_eq!(md::SIG_BUTTON_RELEASE, 0x1a_0064);
}

/// 注入链闭环行为面：slot14 构造→CGameUI 门→切换体→存档栈→栈顶直调
/// （端到端契约形状；期望产出独立推导）。
#[test]
fn s3_inject_chain_end_to_end() {
    use hs::{
        slot3_gate, switch_handler, DispatchOutcome, GameUiState, HandlerArchiveStack, HandlerOps,
        InjectOutcome, Slot14ArmInputs, Slot14Outcome,
    };
    struct Ops;
    impl HandlerOps for Ops {
        fn slot6_query(&mut self) -> u32 {
            1
        }
        fn slot10_cancel(&mut self) {}
        fn slot7_flag(&mut self) -> u32 {
            1
        }
        fn slot9_query(&mut self) -> u32 {
            1
        }
        fn slot3(&mut self, _code: u32) -> bool {
            false
        }
    }
    // 端 1：slot14 0x1a0065 臂构造（域4/5 movq＋按键位）。
    let cursor = hs::CursorInfoFrame {
        d2: 0x20,
        d3_handle: 0x30,
        d4: 0x40,
        d5: 0x50,
        d6: 0x60,
    };
    let inp = Slot14ArmInputs {
        result_command_button: true,
        send_1a0065: true,
        cursor_handle_nonempty: true,
        ..Slot14ArmInputs::default()
    };
    let out = hs::slot14_signal_arm(&inp, &cursor, 1);
    let evt = match out {
        Slot14Outcome::SignalFired { event } => event,
        other => panic!("意外 {other:?}"),
    };
    assert_eq!(
        (evt.xy, evt.d6, evt.d2, evt.d3, evt.key_bit),
        ((0x40, 0x50), 0x60, 0x20, 0x30, 1),
        "域填充序＝dump L152"
    );
    // 端 2：CGameUI slot3 门（使能门关→返 0；开→转发）。
    let mut st = GameUiState::default();
    assert_eq!(slot3_gate(&st), DispatchOutcome::Disabled);
    st.ui_enabled = true;
    // 端 3：切换体（初始 handler=CSelectMode 经 ctor push 1——模型直设）。
    let rec = switch_handler(&mut st, 0x6f98_e0ec, true, &mut Ops);
    assert_eq!(rec.archived, None, "初始切换无旧 handler＝不存档");
    assert_eq!(st.handler, Some(0x6f98_e0ec));
    // 端 4：切到 CDragScroll 模式——旧（CSelectMode）入存档栈。
    let rec2 = switch_handler(&mut st, 0x6f98_bee0, true, &mut Ops);
    assert_eq!(rec2.archived, Some(0x6f98_e0ec));
    assert_eq!(st.archive.items, vec![0x6f98_e0ec]);
    // 端 5：注入体 0x6f3a0f50＝栈顶 slot3 直调（末跳显式回调）。
    let o = hs::inject_scroll_press(&evt, &st, &mut |top, e| {
        assert_eq!(top, 0x6f98_e0ec, "末跳 ecx=栈顶对象");
        assert_eq!(e.code(), 0x1a_0065);
        true
    });
    assert_eq!(
        o,
        InjectOutcome::DirectCalled {
            top: 0x6f98_e0ec,
            handler_ret: true
        }
    );
    // 端 6：恢复（FUN_6f356e50 形＝取顶器→递归切换 (game,0,栈顶)）。
    let r = hs::restore_top(&mut st, &mut Ops).expect("栈非空");
    assert_eq!(r.old_handler, Some(0x6f98_bee0));
    assert_eq!(st.handler, Some(0));
    assert_eq!(
        st.archive.items,
        vec![0x6f98_e0ec, 0x6f98_bee0],
        "恢复把当前压回"
    );
    // 取顶器语义复核：items[count*4-4]。
    let stack = HandlerArchiveStack {
        capacity: 2,
        items: vec![1, 2, 3],
    };
    assert_eq!(stack.top(), Some(3));
    assert_eq!(stack.count(), 3);
}

// ─────────────────────────
// S4 Q8 普查与三型覆写核
// ─────────────────────────

/// Q8 锚（static 摘要 Q8 节行机械解析→产品锚逐项对拍）。
#[test]
fn s4_override_anchors_static() {
    let sum = read_repo(SUM_S);
    // 基两体行（行首槽偏移 token +0x340/+0x344 在前——取后两值）。
    let base_line = line_of(&sum, "基 +0x340/+0x344＝");
    let bv = hexes(base_line);
    assert_eq!(
        &bv[2..],
        &[ao::FN_BASE_PRESS, ao::FN_BASE_RELEASE],
        "0x6f3ea1d0/0x6f3ea220"
    );
    assert_eq!(&bv[..2], &[0x340, 0x344], "行首槽偏移 token");
    // 基按下动作字节行（jmp [eax+0x318]）。
    let jmp_line = line_of(&sum, "基按下动作＝mov eax,[ecx]; jmp [eax+0x318]");
    assert!(jmp_line.contains("FF A0 18 03 00 00"), "基按下尾跳字节在档");
    assert_eq!(ao::BASE_TAIL_SLOT, 0x318);
    // 基释放＝裸 ret。
    assert!(
        line_of(&sum, "基释放动作").contains("C3"),
        "裸 ret 字节在档"
    );
    // Spell 族四站行（行首槽偏移 token、行尾 @站址＝last_hex）。
    let spell_first = line_of(&sum, "Spell 族 +0x340 覆写体首 3B");
    assert!(spell_first.contains("57 8B F9"), "序言字节在档");
    assert_eq!(last_hex(spell_first), ao::FN_SPELL_PRESS, "@0x6f3ea1e0");
    let gate_line = line_of(&sum, "Spell 族 +0x314 门");
    assert_eq!(
        first_hex(&gate_line),
        ao::SPELL_GATE_SLOT,
        "行首槽偏移 +0x314"
    );
    assert_eq!(last_hex(&gate_line), 0x6f3e_a1e5, "门站");
    let launch_line = line_of(&sum, "Spell 族尾跳 [eax+0x378]");
    assert_eq!(first_hex(&launch_line), ao::SPELL_LAUNCH_SLOT);
    assert_eq!(last_hex(&launch_line), 0x6f3e_a1f4, "尾跳站");
    let casting_line = line_of(&sum, "Spell 族 +0x348 读");
    assert_eq!(first_hex(&casting_line), ao::SPELL_CASTING_SLOT);
    assert!(casting_line.contains("+0x308"), "主触发码对拍同段");
    assert_eq!(last_hex(&casting_line), 0x6f3e_a207, "对拍站");
    // InProgress＝B8 01 00 00 00 C3（行首槽 token——站址 last_hex）。
    let ip_line = line_of(&sum, "InProgress 族 +0x340＝");
    assert!(ip_line.contains("B8 01 00 00 00 C3"), "恒受理字节在档");
    assert_eq!(last_hex(&ip_line), ao::FN_INPROGRESS_PRESS);
    // Aura 门序行。
    assert!(
        line_of(&sum, "Aura 族 +0x340 覆写体门序").contains("0x6f3e1640"),
        "Aura 体 VA 行"
    );
    assert_eq!(ao::FN_AURA_PRESS, 0x6f3e_1640);
    assert_eq!(ao::AURA_REJECT_CODE, 0xdd, "and eax,0xdd 折返拒码");
    // Spell +0x344 首 2B（56 57）——逐句沿留锚。
    let rel_line = line_of(&sum, "Spell 族 +0x344 覆写体");
    assert!(rel_line.contains("56 57"), "释放对称体首 2B 在档");
    assert_eq!(
        last_hex(&rel_line),
        ao::FN_SPELL_RELEASE,
        "0x6f3ea290（行首 +0x344 为槽 token）"
    );
    // 92 基写站复现。
    let c92 = line_of(&sum, "92 基写站复现");
    assert!(c92.contains("count=92"), "92 站恰值在档");
    // 基表八槽族锚行。
    let fam = line_of(&sum, "基表八槽族锚");
    assert!(fam.contains("0x6f405a10") && fam.contains("0x6f405ab0"));
    assert!(fam.contains("0x6f40a510") && fam.contains("0x6f41d170"));
    // 订单直发五站（Q8 部分交付注记）。
    assert_eq!(
        ao::SUBMIT_ORDER_PRESS_RELEASE_SITES,
        [
            0x6f40_9025,
            0x6f40_90d8,
            0x6f40_a5cf,
            0x6f41_ce8a,
            0x6f41_d1f2
        ]
    );
    assert_eq!(ao::FN_SUBMIT_ORDER, 0x6f67_4540);
}

/// Q8 普查表（DOC 增补节 Q8 节文本机械抽取→OVERRIDE_CENSUS 逐项对拍）。
#[test]
fn s4_override_census_doc_cross() {
    let doc = read_repo(DOC);
    // Spell 族行：类名清单抽取（「最大群：」..「等」之间按「/」切）。
    let spell_line = line_of(&doc, "CAbilitySpell 最大群");
    let names_seg = spell_line
        .split("最大群：")
        .nth(1)
        .and_then(|r| r.split(" 等）").next())
        .expect("Spell 族名单段");
    let doc_names: Vec<&str> = names_seg.split('/').map(|s| s.trim()).collect();
    let census_spell: Vec<&str> = ao::OVERRIDE_CENSUS
        .iter()
        .filter(|r| r.kind == ao::OverrideKind::Spell)
        .map(|r| r.class)
        .collect();
    assert_eq!(doc_names, census_spell, "Spell 族列名逐名对拍");
    assert!(spell_line.contains(" 等）"), "档面「等」＝名单未穷尽登记");
    assert_eq!(doc_names.first().copied(), Some("Spell"));
    assert_eq!(doc_names.last().copied(), Some("AttackMod"));
    // Aura 族段：四名全列（段至「）逐句」——同行为逐句转录段）。
    let aura_seg = segment_after(&doc, "Aura 族：", "）逐句");
    let aura_names: Vec<&str> = aura_seg.split('/').map(|s| s.trim()).collect();
    let census_aura: Vec<&str> = ao::OVERRIDE_CENSUS
        .iter()
        .filter(|r| r.kind == ao::OverrideKind::Aura)
        .map(|r| r.class)
        .collect();
    assert_eq!(aura_names, census_aura, "Aura 族四名全列对拍");
    // 定名覆写余表行：名字＋VA 交替（Harvest 双体；ModalSpell 三名同体）。
    let named_line = line_of(&doc, "Alarm 0x6f410f10");
    let nv = hexes(named_line);
    assert_eq!(nv[0], 0x6f41_0f10, "Alarm 体 VA 行首");
    for v in [
        0x6f41_0b70,
        0x6f41_4620,
        0x6f41_46b0,
        0x6f53_f000,
        0x6f3f_3310,
        0x6f3f_2640,
        0x6fa8_b164,
        0x6f02_1ca0,
        0x6f61_0f40,
    ] {
        assert!(nv.contains(&v), "定名 VA {v:#x} 在档面行");
    }
    // 普查表分型总量（Spell 10＋Aura 4＋Named 12；InProgress 族定性＝表内
    // 无成员行＝登记形状）。
    let (mut sp, mut au, mut nm) = (0, 0, 0);
    for r in ao::OVERRIDE_CENSUS {
        match r.kind {
            ao::OverrideKind::Spell => sp += 1,
            ao::OverrideKind::Aura => au += 1,
            ao::OverrideKind::Named(_) => nm += 1,
            _ => panic!("普查表不应含 BaseNoOp/InProgress/ShortTable 行（族定性在档面）"),
        }
    }
    assert_eq!((sp, au, nm), (10, 4, 12));
    assert_eq!(ao::OVERRIDE_CENSUS.len(), 26);
}

/// Q8 三型覆写核行为面（契约形状；期望产出独立推导）。
#[test]
fn s4_override_cores_behavior() {
    // Spell 三路（门≠0 启动/同码再按启动/码不等 idle）。
    let mut launches = 0;
    assert_eq!(
        ao::spell_press(0x1, 0x11, 0x22, &mut || launches += 1),
        ao::SpellPressOutcome::GateLaunch
    );
    assert_eq!(
        ao::spell_press(0, 0x33, 0x33, &mut || launches += 1),
        ao::SpellPressOutcome::SameKeyRelaunch,
        "同码再按＝续招/停招路"
    );
    assert_eq!(
        ao::spell_press(0, 0x44, 0x55, &mut || launches += 1),
        ao::SpellPressOutcome::Idle
    );
    assert_eq!(launches, 2, "idle 不触发启动槽");
    // Aura 折返位级（neg eax; sbb eax,eax; and eax,0xdd 三步独立复算）。
    assert_eq!(ao::aura_press(false, 0), Some(0), "受理门 0 → 0");
    assert_eq!(ao::aura_press(false, 1), Some(0xdd));
    assert_eq!(ao::aura_press(false, 0x8000_0000), Some(0xdd));
    assert_eq!(
        ao::aura_press(true, 0),
        None,
        "单位-事件检查≠0 → return（早退）"
    );
    // InProgress 恒受理。
    assert_eq!(ao::inprogress_press(), 1);
    // 基 no-op 两体：+0x340 返次键取值器读数（基类=哨兵）、+0x344 透传。
    let sentinel = war3::game_input::ABILITY_SENTINEL;
    assert_eq!(ao::base_press(sentinel), sentinel);
    assert_eq!(ao::base_press(0x42), 0x42);
    assert_eq!(ao::base_release(0x7), 0x7);
    assert_eq!(ao::base_release(0), 0);
}
