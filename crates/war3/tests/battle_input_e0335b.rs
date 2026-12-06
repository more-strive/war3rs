//! 对局输入链 INPUT-EV3 增补消费验收（INPUT-W2 纯消费写码窗 2026-12-06）。
//!
//! 预期值**全自两摘要机械解析**（`evidence/summaries/e0335c-input-ev3-emu.txt`
//! 22 断言＋`evidence/summaries/e0335c-input-ev3-static.txt` 107 断言）与**探针
//! 源**（`probe_e0335c_input_ev3_emu.py` 的 `cmp_vector` 实参表、
//! `probe_e0335c_input_ev3_static.py` 的 b"…" 字节门），以及权威档
//! `docs/evidence/e0335.md`「增补（INPUT-EV3）」／`docs/evidence/e0334.md`
//! 未决8 的 VA 行机械抽取，不手抄。行为面期望产出＝契约形状（INPUT-EV3
//! Q1–Q4 转录），不携带实现输出。
//!
//! 摘要 sha256 身份钉＝**LF 归一后哈希**（隔离树 `git archive` 检出形免疫，
//! ATTRPUB-W 实案口径）。
//!
//! 分节：S1 摘要身份与解析器自检；S2 比较器真值（(a)，A1–A5）；S3 注册体
//! （(b)，B1–B8 形）；S4 走查体（(b)，C1–C8 形）；S5 slot5 三形状＋注册序
//! 12 站（(b)）；S6 三目标写站与 setter 纯核（(c)）；S7 拾取 NaN 分组（(a)
//! 表示法）。

use std::path::Path;

mod common;

use war3::game_input::{ability_button as ab, input_targets as it, pickup, router_arms as ra};

const SUM_E: &str = "evidence/summaries/e0335c-input-ev3-emu.txt";
const SUM_S: &str = "evidence/summaries/e0335c-input-ev3-static.txt";
const PROBE_E: &str = "evidence/parsers/probe_e0335c_input_ev3_emu.py";
const PROBE_S: &str = "evidence/parsers/probe_e0335c_input_ev3_static.py";
const DOC: &str = "docs/evidence/e0335.md";
const DOC_E0334: &str = "docs/evidence/e0334.md";
/// LF 归一后哈希（两摘要本体纯 LF——与 e0335.md 增补节所载 sha256 同值）。
const SHA_E: &str = "c76b641bbb6d69819dfea0e9cc5a44c3b0ec0fb355884c41a08ad6786d8f4e1b";
const SHA_S: &str = "742927e8b32ace8f9f021ebe097d17d502320908894112fee8cd1017ec0ee634";

// ─────────────────────────
// 机械解析器（行定位＋hex token＋FUN_ VA＋探针实参/字节解码）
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

/// 行内全部 `FUN_` 后裸十六进制体 VA（顺序保留）。
fn fun_vas(line: &str) -> Vec<u32> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(p) = rest.find("FUN_") {
        let after = &rest[p + 4..];
        let end = after
            .find(|c: char| !c.is_ascii_hexdigit())
            .unwrap_or(after.len());
        out.push(u32::from_str_radix(&after[..end], 16).unwrap());
        rest = &after[end..];
    }
    out
}

/// 探针源 `b"…"` 字面解码（\xNN 转义＋直通 ASCII；marker 后首个）。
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
                let n = chars.next().expect("转义残缺");
                assert_eq!(n, 'x', "仅支持 \\xNN 转义（机械解码自检）");
                let h1 = chars.next().unwrap();
                let h2 = chars.next().unwrap();
                out.push(u8::from_str_radix(&format!("{h1}{h2}"), 16).unwrap());
            }
            other => out.push(other as u8),
        }
    }
    out
}

/// emu 摘要 A 行 `want=` 尾值（十进制 u32）。
fn want_of(line: &str) -> u32 {
    let p = line.rfind("want=").expect("缺 want=") + "want=".len();
    line[p..]
        .trim()
        .trim_end_matches(|c: char| !c.is_ascii_digit())
        .parse()
        .unwrap_or_else(|_| panic!("want 解析失败：{line}"))
}

/// 测试用 TRefCnt 台账（[`ab::KeyTableRefs`] 显式回调承载）。
#[derive(Default)]
struct RefTally {
    retained: Vec<u32>,
    released: Vec<u32>,
}

impl ab::KeyTableRefs for RefTally {
    fn retain(&mut self, obj: u32) {
        self.retained.push(obj);
    }
    fn release(&mut self, obj: u32) {
        self.released.push(obj);
    }
}

// ─────────────────────────
// S1 摘要身份与解析器自检
// ─────────────────────────

#[test]
fn s1_summary_identity_and_parser() {
    assert_sha_lf(SUM_E, SHA_E);
    assert_sha_lf(SUM_S, SHA_S);
    let e = read_repo(SUM_E);
    let s = read_repo(SUM_S);
    // 摘要断言总数（22/107）——验收向量完整性钉。
    assert_eq!(e.matches("[PASS]").count(), 22, "emu 摘要断言数");
    assert_eq!(s.matches("[PASS]").count(), 107, "static 摘要断言数");
    assert!(line_of(&e, "合计 22 PASS").contains("0 FAIL"));
    assert!(line_of(&s, "合计 107 PASS").contains("0 FAIL"));
    // 目标哈希（开工基线行）。
    let sha_line = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
    assert!(
        e.contains(sha_line) && s.contains(sha_line),
        "目标 sha256 锚"
    );
    // 解析器自检：emu B4 行 key、B6 行注册码（B6 行内 node+0xc 先吃一个
    // 0xc token——取行内末位 hex）。
    assert_eq!(first_hex(line_of(&e, "B4 node+4=key")), 0x4006_0064);
    let b6 = hexes(line_of(&e, "B6 node+0xc=regCode"));
    assert_eq!(*b6.last().unwrap(), 0x000d_0012);
}

// ─────────────────────────
// S2 比较器真值（(a)——emu A1–A5 五向量机械对拍）
// ─────────────────────────

#[test]
fn s2_comparator_vectors_a1_a5() {
    let e = read_repo(SUM_E);
    let pe = read_repo(PROBE_E);
    // 探针 NaN 位型（struct.pack("<I", 0x…) 行机械解析）。
    let nan_bits = first_hex(line_of(&pe, "struct.pack(\"<I\", 0x"));
    // 探针 cmp_vector 实参表（名, a, b, want）逐条机械解析。
    let mut vecs: Vec<(String, f32, f32, u32)> = Vec::new();
    let mut rest = pe.as_str();
    while let Some(p) = rest.find("cmp_vector(\"") {
        let after = &rest[p + "cmp_vector(\"".len()..];
        let q = after.find('"').expect("cmp_vector 名未闭合");
        let name = after[..q].to_string();
        let args_seg = &after[q + 1..];
        let close = args_seg.find(')').expect("cmp_vector 实参未闭合");
        // 名后首个逗号产生空首段——滤空段后恰三实参。
        let args: Vec<String> = args_seg[..close]
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        assert_eq!(args.len(), 3, "cmp_vector 三实参：{name}");
        let nan_val = f32::from_bits(nan_bits);
        let val = |s: &str, ctx: &str| -> f32 {
            if s == "nan" {
                nan_val
            } else {
                s.parse().unwrap_or_else(|_| panic!("浮点实参 {s}：{ctx}"))
            }
        };
        let want = if args[2].starts_with("-1") {
            u32::MAX
        } else {
            args[2]
                .parse()
                .unwrap_or_else(|_| panic!("want 实参 {name}"))
        };
        let a = val(&args[0], &name);
        let b = val(&args[1], &name);
        vecs.push((name, a, b, want));
        rest = &after[q + 1 + close..];
    }
    assert_eq!(vecs.len(), 5, "A1–A5 五向量");
    // 摘要 want 交叉钉＋比较器逐向量对拍（pickup::comparator 真值纯核）。
    for (i, (name, a, b, want)) in vecs.iter().enumerate() {
        let l = line_of(&e, &format!("A{} ", i + 1));
        assert_eq!(want_of(l), *want, "摘要 want 交叉钉：{name}");
        assert_eq!(
            pickup::comparator(*a, *b) as u32,
            *want,
            "比较器向量 {name}"
        );
    }
    // 永不返 0（真值形状）＋ static 站链（域序 prologue→comiss 站）。
    let s = read_repo(SUM_S);
    assert_ne!(pickup::comparator(4.0, 4.0), 0, "等距永不返 0（A3）");
    assert_ne!(pickup::comparator(f32::from_bits(nan_bits), 2.0), 0);
    // 比较器域序字节：元素基址 {+0 句柄, +4 f32}（8B 45 08＝a、8B 4D 0C＝b、
    // F3 0F 10 40 04＝movss xmm0,[eax+4]——d² 域 +4；字节串在（…）内取段，
    // 免「域序（55」粘 token）。
    let prologue = line_of(&s, "Q4 比较器域序");
    let po = prologue.find('（').expect("缺（") + '（'.len_utf8();
    let pc = prologue[po..].find('）').expect("缺）") + po;
    let bytes: Vec<u8> = prologue[po..pc]
        .split_whitespace()
        .filter(|t| t.len() == 2 && t.chars().all(|c| c.is_ascii_hexdigit()))
        .map(|t| u8::from_str_radix(t, 16).unwrap())
        .collect();
    assert_eq!(bytes.len(), 16, "域序 16 字节");
    assert_eq!(&bytes[3..6], &[0x8b, 0x45, 0x08], "mov eax,[ebp+8]＝a");
    assert_eq!(&bytes[6..9], &[0x8b, 0x4d, 0x0c], "mov ecx,[ebp+0xc]＝b");
    assert_eq!(
        &bytes[9..14],
        &[0xf3, 0x0f, 0x10, 0x40, 0x04],
        "movss xmm0,[eax+4]（d²=+4 域）"
    );
    // comiss 站＝比较器体+0x10（0x6f373170）。
    assert_eq!(
        pickup::FN_COMPARATOR + 0x10,
        first_hex(line_of(&s, "Q4 comiss xmm0,[ecx+4]"))
    );
}

// ─────────────────────────
// S3 注册体（(b)——emu B1–B8 形＋INPUT-EV3 Q1 锚）
// ─────────────────────────

#[test]
fn s3_register_body_shape_b1_b8() {
    let e = read_repo(SUM_E);
    let doc = read_repo(DOC);
    let s = read_repo(SUM_S);
    // emu 向量值机械解析（B4 key／B6 注册码）。
    let key = first_hex(line_of(&e, "B4 node+4=key"));
    let reg = first_hex(line_of(&e, "B6 node+0xc=regCode"));
    // B1：新建路触发首节点钩→扩容检查（byte0==0）。
    assert!(line_of(&e, "B1 新建路").contains("扩容体 0x6f055fd0"));
    // 注册体／内段锚（e0335.md Q1/Q3 节）。
    let reg_line = line_of(&doc, "注册体 FUN_6f056af0");
    assert_eq!(fun_vas(reg_line)[0], ab::FN_REGISTER_BODY);
    assert!(reg_line.contains("0x6f056b10"), "内段 0x6f056b10 在档");
    let reg_site = hexes(line_of(&s, "Q1 注册体 node+0xc=第2实参 站字节"));
    assert_eq!(*reg_site.last().unwrap(), 0x6f05_6c25);
    assert_eq!(
        first_hex(line_of(&s, "Q1 首节点钩 0x6f0566b0")),
        ab::FN_FIRST_NODE_HOOK
    );
    // 桶上限 0x40（e0335.md 桶数倍增行——锚后子串首 token）。
    assert_eq!(
        first_hex(after(line_of(&doc, "≤0x40 桶上限"), "≤0x40")),
        ab::MAX_BUCKETS as u32
    );

    // B1–B7：新建路——节点四域落位＋自环形状（单元素桶）＋TRefCnt +1。
    let mut refs = RefTally::default();
    let mut t = ab::KeyTable::new();
    assert_eq!(
        t.register(key, reg, 0x1000, &mut refs),
        ab::RegisterOutcome::Created {
            bucket: 0,
            resize_check: true
        },
        "B1 首节点钩→byte0==0→扩容检查触发"
    );
    assert_eq!(t.buckets[0].len(), 1, "B2 桶头=新节点");
    assert_eq!(
        t.buckets[0][0],
        ab::KeyTableNode {
            key,
            obj: 0x1000,
            reg_code: reg
        },
        "B4 node+4=key／B5 node+8=obj／B6 node+0xc=regCode"
    );
    assert_eq!(refs.retained, vec![0x1000], "B7 obj TRefCnt +1（换持入边）");
    assert_eq!(t.bucket_keys, 1, "首节点钩 inc word[+2] 桶键数");
    // B8：同 key 同 obj 命中路——跳过首节点钩、桶头不变、+0xc 重写同值。
    let out2 = t.register(key, reg, 0x1000, &mut refs);
    assert_eq!(out2, ab::RegisterOutcome::Replaced { bucket: 0 });
    assert_eq!(t.buckets[0].len(), 1, "B8 桶头不变");
    assert_eq!(t.buckets[0][0].reg_code, reg, "B8 +0xc 重写同值");
    assert_eq!(t.bucket_keys, 1, "B8 命中路跳过首节点钩");
    // B8 同 obj 换持＝retain(新 0x1000)＋release(旧 0x1000)（净零）。
    assert_eq!(refs.released, vec![0x1000], "B8 旧 TRefCnt −1（同值）");
    // 异 obj 换持：retain 新→release 旧（序＝模型承载，B8 同 obj 形两序同效）。
    let out3 = t.register(key, reg, 0x2000, &mut refs);
    assert_eq!(out3, ab::RegisterOutcome::Replaced { bucket: 0 });
    assert_eq!(t.buckets[0][0].obj, 0x2000, "[node+8] 换持");
    assert_eq!(
        refs.released,
        vec![0x1000, 0x1000],
        "B8 与异 obj 两路旧值各 −1"
    );
    assert_eq!(refs.retained.last(), Some(&0x2000));
    // 走查期注册（byte0≠0）→首节点钩仍在（word[+2]+1）但扩容检查不触发。
    t.walk_depth = 1;
    let out4 = t.register(0x4005_00c9, reg, 0x3000, &mut refs);
    assert_eq!(
        out4,
        ab::RegisterOutcome::Created {
            bucket: 0,
            resize_check: false
        },
        "byte0≠0→扩容检查不触发（触发条件面）"
    );
    assert_eq!(t.bucket_keys, 2);
    t.walk_depth = 0;
}

// ─────────────────────────
// S4 走查体（(b)——emu C1–C8 形＋INPUT-EV3 Q3 锚）
// ─────────────────────────

#[test]
fn s4_walk_body_shape_c1_c8() {
    let e = read_repo(SUM_E);
    let s = read_repo(SUM_S);
    let doc = read_repo(DOC);
    let key = first_hex(line_of(&e, "B4 node+4=key"));
    let reg = first_hex(line_of(&e, "B6 node+0xc=regCode"));
    // 走查体锚（站链机械解析）。
    assert_eq!(
        first_hex(line_of(&s, "Q3 走查命中站 0x6f056446")),
        ab::WALK_MATCH_SITE
    );
    assert_eq!(
        first_hex(line_of(&s, "Q3 走查 slot3 虚调 0x6f056454")),
        ab::WALK_CALL_SITE
    );
    assert_eq!(
        first_hex(line_of(&s, "Q3 走查死节点摘链门 0x6f0563ea")),
        ab::WALK_DEAD_GATE_SITE
    );
    assert_eq!(
        hexes(line_of(&s, "Q3 节点分配池名 push 0x6fb7b5c0"))[1],
        ab::NODE_POOL_NAME_SITE
    );
    let pool = line_of(&s, "Q3 节点分配池名");
    assert_eq!(hexes(pool)[0], ab::NODE_POOL_NAME);
    assert_eq!(
        hexes(line_of(&s, "Q3 节点释放池 mov ecx,0x6fbb8784"))[0],
        ab::KEY_TABLE_GLOBAL
    );
    // 深度计数钩与游标拆卸（e0335.md Q1/Q3 节长行——锚后子串定位抽取）。
    let depth = line_of(&doc, "入口钩 0x6f0566c0");
    let hs = hexes(after(depth, "入口钩 0x6f0566c0"));
    assert_eq!(hs[0], ab::FN_WALK_ENTER_HOOK);
    assert_eq!(hs[1], ab::FN_WALK_EXIT_HOOK);
    let tear = line_of(&doc, "尾段游标拆卸 0x6f056d60");
    let tt = hexes(after(tear, "尾段游标拆卸 0x6f056d60"));
    assert_eq!(tt[0], ab::FN_CURSOR_TEARDOWN);
    assert_eq!(tt[1], ab::FN_RESIZE_CHECK);

    // 合成表：同 key 双节点（emu C 节同款合成承载——注册体同 key 换持不出
    // 双节点，多命中域以直构桶承载走查序）。
    let mut refs = RefTally::default();
    let mut t = ab::KeyTable::new();
    t.register(key, 0xd0012, 0x11, &mut refs);
    t.buckets[0].insert(
        0,
        ab::KeyTableNode {
            key,
            obj: 0x22,
            reg_code: 0xd0014,
        },
    );
    assert_eq!(t.buckets[0].len(), 2);
    let mut ev = ab::WalkEvent {
        code: 0x1122_3344,
        stamp_c: 0,
    };
    // C1/C2/C3/C4：handler 返 0→走查返 0；环形一 circum 每节点恰一次；
    // [事件+8] 被改写为命中节点注册码；ecx=obj。
    let mut calls: Vec<(u32, u32)> = Vec::new();
    let rep = t.walk(key, &mut ev, &mut |obj, code| {
        calls.push((obj, code));
        false
    });
    assert_eq!(rep.hits, vec![0xd0014, 0xd0012], "命中不即停——整桶走完");
    assert_eq!(calls.len(), 2, "C2 环形一 circum 即出");
    assert_eq!(ev.code, 0xd0012, "C3 [事件+8] 改写＝注册码");
    assert_eq!(calls[1].0, 0x11, "C4 ecx=node+8 obj");
    assert_eq!(rep.any_nonzero, false, "C1 走查返回 0（handler 返 0）");
    // C6：任一 handler 返非零→走查返回 1。
    let rep6 = t.walk(key, &mut ev, &mut |_, _| true);
    assert!(rep6.any_nonzero, "C6 任一非零累积");
    // C7：顶层（深度==1）死节点摘除——不调 handler、桶清、游标拆卸复原。
    t.buckets[0][0].obj = 0; // 头节点死
    let mut calls7: Vec<(u32, u32)> = Vec::new();
    let rep7 = t.walk(key, &mut ev, &mut |obj, code| {
        calls7.push((obj, code));
        false
    });
    assert_eq!(
        calls7,
        vec![(0x11, 0xd0012)],
        "死节点不调 handler——仅活节点命中"
    );
    assert_eq!(rep7.unlinked.len(), 1, "C7 顶层摘除");
    assert_eq!(t.walk_depth, 0, "出口钩 dec");
    assert!(rep7.resize_check, "深度归 0→扩容检查到达");
    // C8：嵌套（预置 byte0=1→入口 2）死节点跳过——环不变、byte0 恢复 1。
    let mut t2 = ab::KeyTable::new();
    t2.register(key, reg, 0x44, &mut refs);
    t2.buckets[0][0].obj = 0;
    t2.walk_depth = 1;
    let rep8 = t2.walk(key, &mut ev, &mut |_, _| false);
    assert_eq!(rep8.unlinked.len(), 0, "C8 嵌套只跳过");
    assert_eq!(t2.buckets[0].len(), 1, "C8 环不变");
    assert_eq!(t2.walk_depth, 1, "C8 byte0 恢复 1");
    assert!(!rep8.resize_check, "嵌套不触发深度归 0 检查");
    t2.walk_depth = 0;
}

/// 死门逐节点序的模型承载（衍生形状——C7/C8 向量为匹配键形，非匹配键死
/// 节点按站 0x6f0563ea 逐节点门承载并注记；测试名标明非向量形）。
#[test]
fn s4b_dead_gate_per_node_derived_shape() {
    let mut refs = RefTally::default();
    let mut t = ab::KeyTable::new();
    t.register(0x10, 0xa0010, 0x11, &mut refs);
    t.register(0x12, 0xa0012, 0x22, &mut refs);
    t.buckets[0][0].obj = 0; // 头节点（key=0x12）死
    let mut ev = ab::WalkEvent {
        code: 0,
        stamp_c: 0,
    };
    let rep = t.walk(0x10, &mut ev, &mut |_, _| false);
    assert_eq!(
        rep.unlinked.len(),
        1,
        "非匹配键死节点同过逐节点死门（模型承载）"
    );
    // 死门不拦活节点命中——key=0x10 的活节点照常走（门序＝逐节点先后）。
    assert_eq!(rep.hits, vec![0xa0010]);
}

// ─────────────────────────
// S5 slot5 三形状＋注册序 12 站（(b)）
// ─────────────────────────

#[test]
fn s5_slot5_shapes_and_registration_chain() {
    let doc = read_repo(DOC);
    let s = read_repo(SUM_S);
    let ps = read_repo(PROBE_S);
    // 三形状体锚（e0335.md Q1/Q3 节长行——锚后子串定位抽取）。
    let wrap = line_of(&doc, "slot5 包装 0x6f056300");
    assert_eq!(hexes(wrap)[0], ab::FN_SLOT5_WRAP);
    let fwd = line_of(&doc, "slot4→slot5 形＝0x6f0562e0");
    let fhs = hexes(after(fwd, "slot4→slot5 形＝0x6f0562e0"));
    assert_eq!(fhs[0], ab::FN_SLOT4_FORWARD);
    assert_eq!(fhs[1], ab::SLOT4_FORWARD_SLOT_OFF, "call [vt+0x14]");
    let thunk = line_of(&doc, "别名 thunk 0x6f0991f0");
    let ths = hexes(after(thunk, "别名 thunk 0x6f0991f0"));
    assert_eq!(ths[0], ab::FN_ALIAS_THUNK);
    assert_eq!(ths[1], ab::EVT_STAMP_OFF, "[事件+0xc]=this 戳记域");
    // wf slot2 虚调站与初始 handler push 站（static 摘要 Q3）。
    assert_eq!(
        hexes(line_of(&s, "经 wf slot2 虚调（FF 50 08）"))[1],
        ab::WF_SLOT2_CALL_SITE
    );
    let slot2 = py_bytes_after(&ps, "bytes_at(0x6F34B6BA, 3)");
    assert_eq!(slot2.last(), Some(&0x08), "FF 50 08＝vt+0x8＝slot2");
    assert_eq!(ab::WF_SLOT2_VT_OFF, 0x8);
    assert_eq!(
        first_hex(line_of(&s, "初始 handler push 1 @0x6f34b6d8")),
        ab::CGAMEUI_INIT_HANDLER_PUSH_SITE
    );
    // push 站全表（11 站）逐项对拍。
    let mut parsed: Vec<(u32, u32)> = Vec::new();
    for l in s.lines() {
        let hit = l.contains("Q3 CGameUI ctor 自注册 push")
            || l.contains("Q3 wf ctor 注册 push")
            || l.contains("Q3 CGameUI ctor 0x1a0066 注册 push");
        if hit {
            let hs = hexes(l);
            assert_eq!(hs.len(), 2, "push 站行 (码, 站)：{l}");
            parsed.push((hs[0], hs[1]));
        }
    }
    assert_eq!(
        parsed.len(),
        11,
        "11 push 站＝CGameUI 六自注册＋wf 四注册＋0x1a0066"
    );
    assert_eq!(parsed, ab::SLOT5_REG_PUSH_STATIONS, "push 站全表逐项对拍");
    // E8 恰 12 站全表＋模式不入链（e0335.md 收窄登记行；恰后跳过空格再取数字）。
    let verdict = line_of(&doc, "E8 恰");
    let p = verdict.find("E8 恰").unwrap() + "E8 恰".len();
    let digits: String = verdict[p..]
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    assert_eq!(
        digits.parse::<usize>().unwrap(),
        ab::SLOT5_REG_E8_STATIONS,
        "E8 站总数"
    );
    assert!(verdict.contains("模式不入链定性"));
    assert!(!ab::MODE_OBJECTS_IN_REG_CHAIN, "模式对象不入注册链");

    // slot5 包装行为：容器空→None 不走查；锁计 inc→dec；归零→slot0 回调。
    let key = 0x1a_0065;
    let reg = 0x000d_0012;
    let mut ev = ab::WalkEvent {
        code: 0x1122,
        stamp_c: 0,
    };
    let mut host = ab::Slot5Host {
        lock: 0,
        table: None,
    };
    let mut called = false;
    let mut slot0 = 0;
    assert!(
        host.slot5(
            key,
            &mut ev,
            &mut |_, _| {
                called = true;
                false
            },
            &mut || slot0 += 1
        )
        .is_none(),
        "[this+8]==0→返 0 形不走查"
    );
    assert!(!called && slot0 == 0);
    let mut refs = RefTally::default();
    {
        let t = host.table.get_or_insert_with(ab::KeyTable::new);
        t.register(key, reg, 0x33, &mut refs);
    }
    assert_eq!(
        host.slot5(key, &mut ev, &mut |_, _| true, &mut || slot0 += 1),
        Some(true),
        "走查返回透传"
    );
    assert_eq!(host.lock, 0, "锁计 inc→walk→dec 复原");
    assert_eq!(slot0, 1, "归零→call [this vt+0]");
    // 锁计未归零不回调。
    host.lock = 1;
    host.slot5(key, &mut ev, &mut |_, _| false, &mut || slot0 += 1);
    assert_eq!(host.lock, 1);
    assert_eq!(slot0, 1, "未归零不回调");
    host.lock = 0;
    // slot4 转发形（key=调用时 [事件+8] 现值、槽 0x14）。
    let ev4 = ab::WalkEvent {
        code: 0x1a_0065,
        stamp_c: 0,
    };
    assert_eq!(
        ab::slot4_forward(&ev4),
        (0x1a_0065, ab::SLOT4_FORWARD_SLOT_OFF)
    );
    // 别名 thunk：戳记 [事件+0xc]=this 后转 slot4 形。
    let mut ev5 = ev4;
    assert_eq!(
        ab::alias_thunk(0xBEEF, &mut ev5),
        (0x1a_0065, ab::SLOT4_FORWARD_SLOT_OFF)
    );
    assert_eq!(ev5.stamp_c, 0xBEEF);
}

// ─────────────────────────
// S6 三目标写站与 setter 纯核（(c)——静态字节钉级）
// ─────────────────────────

#[test]
fn s6_target_stations_static_pin() {
    let s = read_repo(SUM_S);
    let doc = read_repo(DOC);
    let d4 = read_repo(DOC_E0334);
    // 全局单源交叉（Q2 摘要行首 hex＝router_arms 常量）。
    assert_eq!(
        first_hex(line_of(&s, "Q2 写站 0x6fbb9d80 @0x6f09c750")),
        ra::GLOBAL_CAPTURE
    );
    assert_eq!(
        first_hex(line_of(&s, "Q2 写站 0x6fbb9d8c @0x6f099077")),
        ra::GLOBAL_TAKEOVER
    );
    assert_eq!(
        first_hex(line_of(&s, "Q2 写站 0x6fbb9d90 @0x6f099093")),
        ra::GLOBAL_ACTIVE
    );
    assert_eq!(
        first_hex(line_of(&s, "Q2 写站 0x6fbb9d94 @0x6f0990af")),
        ra::GLOBAL_KEY_94
    );
    // setter 体锚（e0335.md Q2 五行逐行机械抽取：hexes＝站序、fun_vas＝体序）。
    let l80 = line_of(&doc, "9d80 捕获：2 站");
    let h80 = hexes(l80);
    let f80 = fun_vas(l80);
    assert_eq!(h80[0], it::CAPTURE_SET_SITE);
    assert_eq!(h80[1], it::CAPTURE_COND_CLEAR_SITE);
    assert_eq!(h80[2], it::DEMOLITION_COND_CLEAR_SITE);
    assert_eq!(f80[0], it::FN_CAPTURE_SETTER_BODY);
    assert_eq!(f80[1], it::FN_CAPTURE_COND_CLEAR);
    assert_eq!(f80[2], it::FN_DEMOLITION);
    let l8c = line_of(&doc, "9d8c 接管者：3 站");
    let h8c = hexes(l8c);
    let f8c = fun_vas(l8c);
    assert_eq!(h8c[0], it::DEMOLITION_CLEAR_8C);
    assert_eq!(h8c[1], it::TAKEOVER_CLEAR2_SITE);
    assert_eq!(h8c[2], it::TAKEOVER_SET_SITE);
    assert_eq!(h8c[3], it::TAKEOVER_OFF_DEACTIVATE, "call [eax+0x8c] 停用");
    assert_eq!(h8c[4], it::TAKEOVER_OFF_ACTIVATE, "尾跳 [eax+0x88] 激活");
    assert_eq!(f8c[2], it::FN_TAKEOVER_SETTER);
    assert_eq!(f8c[1], it::FN_TAKEOVER_CLEAR2);
    let l90 = line_of(&doc, "9d90 活动控件：3 站");
    let h90 = hexes(l90);
    let f90 = fun_vas(l90);
    assert_eq!(h90[0], it::DEMOLITION_CLEAR_90);
    assert_eq!(h90[1], it::ACTIVE_CLEAR_HELPER_SITE);
    assert_eq!(h90[2], it::ACTIVE_SET_SITE);
    assert_eq!(f90[2], it::FN_ACTIVE_SETTER);
    assert_eq!(f90[1], it::FN_ACTIVE_CLEAR_HELPER);
    let l94 = line_of(&doc, "9d94 全局焦点帧：2 站");
    let h94 = hexes(l94);
    let f94 = fun_vas(l94);
    assert_eq!(h94[0], it::DEMOLITION_CLEAR_94);
    assert_eq!(h94[1], it::FOCUS_SET_SITE);
    assert_eq!(f94[1], it::FN_FOCUS_SETTER);
    assert_eq!(f94[2], it::FN_FOCUS_COND);
    let l88 = line_of(&doc, "键广播目标：2 站");
    let h88 = hexes(l88);
    let f88 = fun_vas(l88);
    assert_eq!(h88[0], it::KEY_BROADCAST_SET_SITE);
    assert_eq!(h88[1], it::KEY_BROADCAST_OFF_OLD, "call [eax+0x74]");
    assert_eq!(h88[2], it::KEY_BROADCAST_OFF_NEW, "call [eax+0x70]");
    assert_eq!(h88[3], it::KEY_BROADCAST_CACHE, "清 [0x6fbb9e18]");
    assert_eq!(h88[4], it::RESET_9D88_CLEAR_SITE);
    assert_eq!(f88[0], it::FN_KEY_BROADCAST_SETTER);
    assert_eq!(f88[1], it::FN_RESET);
    assert_eq!(
        f88[2],
        it::FN_CAPTURE_COND_CLEAR,
        "9d80 经 FUN_6f09ddf0 外调"
    );
    assert_eq!(
        first_hex(line_of(&s, "Q2 9d88 条件清置零站 @0x6f09905b")),
        it::RESET_9D88_CLEAR_SITE
    );
    assert_eq!(
        first_hex(line_of(&s, "Q2 9d88 写站 @0x6f09ca06")),
        it::KEY_BROADCAST_SET_SITE
    );
    assert_eq!(
        first_hex(line_of(&s, "Q2 setter 清 [0x6fbb9e18]")),
        it::KEY_BROADCAST_CACHE
    );
    // 9d94 通知槽（e0334 未决8 行：vt+0xa0／vt+0x9c——行内 hex 序 [全局,0xa0,全局,0x9c]）。
    let fline = line_of(&d4, "换全局焦点帧 0x6fbb9d94");
    let fhs = hexes(fline);
    assert_eq!(fhs[0], ra::GLOBAL_KEY_94);
    assert_eq!(fhs[1], it::FOCUS_OFF_OLD, "旧焦点 vt+0xa0（槽 40）");
    assert_eq!(fhs[3], it::FOCUS_OFF_NEW, "新焦点 vt+0x9c（槽 39）");
    assert!(fline.contains("target==old no-op"));
    assert!(
        line_of(&d4, "FUN_6f09cf10").contains("全局==this"),
        "条件清语义行"
    );

    // 摘要 12 写站全集逐站对拍（10 循环行＋2 个 9d88 行）。
    let mut parsed: Vec<(u32, u32, WriteFormProbe)> = Vec::new();
    for l in s.lines() {
        if l.contains("Q2 写站 0x") {
            let hs = hexes(l);
            assert_eq!(hs.len(), 2, "写站行 (全局, 站)：{l}");
            parsed.push((hs[0], hs[1], form_probe(l)));
        } else if l.contains("Q2 9d88 写站 @") {
            parsed.push((ra::GLOBAL_KEY_88, first_hex(l), form_probe(l)));
        } else if l.contains("Q2 9d88 条件清置零站 @") {
            parsed.push((ra::GLOBAL_KEY_88, first_hex(l), form_probe(l)));
        }
    }
    assert_eq!(parsed.len(), 12, "12 写站全集（2+3+3+2+2）");
    let mut mine: Vec<(u32, u32, WriteFormProbe)> = Vec::new();
    let groups: [(&u32, &[it::WriteStation]); 5] = [
        (&ra::GLOBAL_CAPTURE, it::CAPTURE_WRITE_STATIONS.as_slice()),
        (&ra::GLOBAL_TAKEOVER, it::TAKEOVER_WRITE_STATIONS.as_slice()),
        (&ra::GLOBAL_ACTIVE, it::ACTIVE_WRITE_STATIONS.as_slice()),
        (&ra::GLOBAL_KEY_94, it::FOCUS_WRITE_STATIONS.as_slice()),
        (
            &ra::GLOBAL_KEY_88,
            it::KEY_BROADCAST_WRITE_STATIONS.as_slice(),
        ),
    ];
    for (glob, arr) in groups {
        for st in arr.iter() {
            mine.push((*glob, st.site, WriteFormProbe(st.form)));
        }
    }
    let mut p_sorted = parsed.clone();
    p_sorted.sort_unstable();
    let mut m_sorted = mine.clone();
    m_sorted.sort_unstable();
    assert_eq!(p_sorted, m_sorted, "12 站 (全局, 站, 字形) 逐项对拍");
}

/// 字形探针（摘要（…）内形文本→四形分类；WriteForm 的机械对拍代理——
/// enum 不带摘要文本映射，测试侧以同判据转译）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct WriteFormProbe(it::WriteForm);

fn form_probe(line: &str) -> WriteFormProbe {
    let open = line.find('（').expect("缺（");
    let close = line[open..].find('）').expect("缺）") + open;
    let shape = &line[open..close + '）'.len_utf8()];
    if shape.contains("89 0D") {
        WriteFormProbe(it::WriteForm::StoreEcx)
    } else if shape.contains("A3 ") || shape.contains("A3<") || shape.trim_end().ends_with("A3") {
        WriteFormProbe(it::WriteForm::StoreEax)
    } else if shape.contains("C7 05") {
        WriteFormProbe(it::WriteForm::StoreZero)
    } else if shape.contains("89 35") {
        WriteFormProbe(it::WriteForm::StoreEsi)
    } else {
        panic!("未知写形文本：{shape}")
    }
}

#[test]
fn s6_setter_pure_cores_static_semantics() {
    // 9d8c 接管者 setter（FUN_6f09cf40 通知对）：同值不动；异值＝旧 0x8c→
    // 写→新 0x88；旧空/新 0 边。
    let mut cell: Option<u32> = Some(5);
    let out = it::takeover_set(&mut cell, 5);
    assert!(!out.written && out.notifies.is_empty(), "实参==现值不动");
    let out = it::takeover_set(&mut cell, 7);
    assert!(out.written);
    assert_eq!(cell, Some(7));
    assert_eq!(
        out.notifies,
        vec![
            it::NotifyCall {
                obj: 5,
                vt_off: it::TAKEOVER_OFF_DEACTIVATE
            },
            it::NotifyCall {
                obj: 7,
                vt_off: it::TAKEOVER_OFF_ACTIVATE
            },
        ],
        "slot34/35 通知对（停用→激活序）"
    );
    let mut empty: Option<u32> = None;
    let out = it::takeover_set(&mut empty, 9);
    assert_eq!(out.notifies.len(), 1, "旧 0 无停用通知");
    assert_eq!(out.notifies[0].obj, 9);
    let mut held: Option<u32> = Some(9);
    let out = it::takeover_set(&mut held, 0);
    assert_eq!(out.notifies.len(), 1, "新 0 无激活通知");
    assert_eq!(out.notifies[0].obj, 9);
    assert_eq!(held, None, "写 0＝None（0⇔空归一）");

    // 9d94 焦点 setter（FUN_6f09cee0；e0334 未决8）：target==old no-op；
    // 0xa0→写→0x9c；条件清包装（FUN_6f09cf10）。
    let mut focus: Option<u32> = Some(0xf0);
    assert!(
        !it::focus_set(&mut focus, 0xf0).written,
        "target==old no-op"
    );
    let out = it::focus_set(&mut focus, 0xf1);
    assert_eq!(
        out.notifies,
        vec![
            it::NotifyCall {
                obj: 0xf0,
                vt_off: it::FOCUS_OFF_OLD
            },
            it::NotifyCall {
                obj: 0xf1,
                vt_off: it::FOCUS_OFF_NEW
            },
        ],
        "slot40/39 通知对"
    );
    let mut focus2: Option<u32> = Some(0xf0);
    let out = it::focus_cond(&mut focus2, 0xf0, 0);
    assert!(
        out.written && out.notifies.len() == 1,
        "arg==0 ∧ 全局==this→清"
    );
    assert_eq!(focus2, None);
    assert_eq!(out.notifies[0].vt_off, it::FOCUS_OFF_OLD);
    let mut focus3: Option<u32> = Some(0xf5);
    assert!(
        !it::focus_cond(&mut focus3, 0xf0, 0).written,
        "非持有者不清"
    );
    assert_eq!(focus3, Some(0xf5));
    let mut focus4: Option<u32> = None;
    assert!(
        it::focus_cond(&mut focus4, 0xf0, 1).written,
        "arg≠0→setter(this)"
    );

    // 9d88 键广播 setter（FUN_6f09c9f0）：同值不动；0x74→写→0x70→清缓存。
    let mut kb: Option<u32> = Some(0x88);
    assert!(
        !it::key_broadcast_set(&mut kb, 0x88).written,
        "旧==实参不动"
    );
    let out = it::key_broadcast_set(&mut kb, 0x89);
    assert!(out.written && out.cache_9e18_cleared);
    assert_eq!(
        out.notifies,
        vec![
            it::NotifyCall {
                obj: 0x88,
                vt_off: it::KEY_BROADCAST_OFF_OLD
            },
            it::NotifyCall {
                obj: 0x89,
                vt_off: it::KEY_BROADCAST_OFF_NEW
            },
        ],
        "slot29/28 通知对"
    );
    let mut kb2: Option<u32> = Some(0x88);
    let out = it::key_broadcast_set(&mut kb2, 0);
    assert!(out.cache_9e18_cleared && out.notifies.len() == 1);
    assert_eq!(kb2, None);

    // 9d80：主 setter 直写＋条件清（现值==实参才清 0）。
    let mut cap: Option<u32> = None;
    assert!(it::capture_set(&mut cap, 0xc0).written);
    assert_eq!(cap, Some(0xc0));
    assert!(!it::capture_cond_clear(&mut cap, 0xc1), "现值≠实参保持");
    assert_eq!(cap, Some(0xc0));
    assert!(it::capture_cond_clear(&mut cap, 0xc0), "现值==实参才清");
    assert_eq!(cap, None);
    // 9d90：直写核（通知面未在档不造）。
    let mut act: Option<u32> = None;
    let out = it::active_set(&mut act, 0x90);
    assert!(out.written && out.notifies.is_empty());
    assert_eq!(act, Some(0x90));
}

// ─────────────────────────
// S7 拾取 NaN 分组（(a) 表示法——INPUT-W2 消费注记登记形）
// ─────────────────────────

#[test]
fn s7_pickup_nan_grouping_representation() {
    let e = read_repo(SUM_E);
    // A4 向量行在档（NaN 形）。
    assert!(line_of(&e, "A4 a=NaN").contains("−1"));
    // NaN d² 条目单独成组：有限照常近优先、NaN 输入序保留、零 panic。
    let units = [
        pickup::PickupUnit {
            id: 1,
            proj: (13.0, 20.0),
            selectable: true,
        }, // d²=9
        pickup::PickupUnit {
            id: 2,
            proj: (f32::NAN, 20.0),
            selectable: true,
        }, // d²=NaN
        pickup::PickupUnit {
            id: 3,
            proj: (10.0, 21.0),
            selectable: true,
        }, // d²=1
    ];
    let scan = pickup::pick_nearest(&units, (10.0, 20.0), pickup::SortStability::Stable);
    assert_eq!(scan.nan_unplaced, vec![2], "NaN 条目单列（位置未取证）");
    assert_eq!(scan.nearest.as_ref().unwrap().id, 3, "有限域近优先不变");
    assert_eq!(scan.nearest.as_ref().unwrap().dist_sq, 1.0);
    // 全 NaN：nearest=None 不 panic。
    let all_nan = [pickup::PickupUnit {
        id: 9,
        proj: (f32::NAN, 0.0),
        selectable: true,
    }];
    let scan2 = pickup::pick_nearest(&all_nan, (0.0, 0.0), pickup::SortStability::Unstable);
    assert!(scan2.nearest.is_none());
    assert_eq!(scan2.nan_unplaced, vec![9]);
    // NaN 在前不扰动有限序（分组隔离）。
    let head_nan = [
        pickup::PickupUnit {
            id: 7,
            proj: (f32::NAN, f32::NAN),
            selectable: true,
        },
        pickup::PickupUnit {
            id: 8,
            proj: (10.0, 21.0),
            selectable: true,
        },
    ];
    let scan3 = pickup::pick_nearest(&head_nan, (10.0, 20.0), pickup::SortStability::Stable);
    assert_eq!(scan3.nan_unplaced, vec![7]);
    assert_eq!(scan3.nearest.unwrap().id, 8);
    // 全 NaN＋不可选：零结果。
    let none = pickup::pick_nearest(
        &[pickup::PickupUnit {
            id: 5,
            proj: (f32::NAN, 1.0),
            selectable: false,
        }],
        (0.0, 0.0),
        pickup::SortStability::Stable,
    );
    assert!(none.nearest.is_none());
}
