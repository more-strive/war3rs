//! EVIDENCE 索引格式回归锁（2026-11-13 索引瘦身后立）。
//!
//! 依据：`docs/EVIDENCE.md`「登记格式（两级制）」列字数纪律（2026-11-13 定案，
//! 执行记录 `docs/evidence/_index-slim-20261113.md`；2026-12-10 索引瘦身二追加整格
//! 上限——单段合规但段数无限累积同样把索引写成叙事，执行记录
//! `docs/evidence/_index-slim-20261210.md`）。索引行只做总览与定位：
//! 叙事（刀面/验证经过/事实细节）一律写详情档，索引列只留枚举与引用 token。
//! 本测试把该纪律变成硬约束——任何窗口新登记/勘误/收口时把叙事写进索引行、
//! 插错行序、破坏表格结构，`war3rs.ps1 test` 即红。
//!
//! 纯文档守卫，无行为代码语义（AGENTS.md：纯文档/构建配置更改不伪造行为证据）。

use std::collections::HashSet;
use std::path::{Path, PathBuf};

fn evidence_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/EVIDENCE.md")
}

struct Row {
    line_no: usize,
    id: String,
    cells: Vec<String>, // 7 列：ID/标题/状态/开发/登记日期/增补/详情
}

fn rows() -> Vec<Row> {
    let text = std::fs::read_to_string(evidence_path())
        .expect("读 docs/EVIDENCE.md（git 管理档，应在仓库内）");
    let mut out = Vec::new();
    for (i, line) in text.split('\n').enumerate() {
        let line = line.trim_end_matches('\r');
        if !line.starts_with("| E-") {
            continue;
        }
        let parts = split_unescaped_pipes(line);
        // parts[0]/parts[末] 为行首行尾空串；中间 7 段为单元格
        assert_eq!(
            parts.len(),
            9,
            "EVIDENCE.md:{} 索引行列数={}（应为 7 列；单元格内字面 `|` 必须转义为 `\\|`）",
            i + 1,
            parts.len() - 2
        );
        let mut cells: Vec<String> = parts[1..8].iter().map(|c| c.trim().to_string()).collect();
        for c in &mut cells {
            *c = c.replace("\\|", "|");
        }
        out.push(Row {
            line_no: i + 1,
            id: cells[0].clone(),
            cells,
        });
    }
    out
}

/// 按未转义 `|` 切分（`\|` 是单元格内的字面管道符）。
fn split_unescaped_pipes(line: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            i += 2; // 转义序列整体跳过
            continue;
        }
        if bytes[i] == b'|' {
            out.push(&line[start..i]);
            start = i + 1;
        }
        i += 1;
    }
    out.push(&line[start..]);
    out
}

/// 顶层切分：`；`/`。` 在中文/西文括号嵌套深度 0 处才断段。
fn split_top_segments(s: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut depth: i32 = 0;
    for ch in s.chars() {
        match ch {
            '（' | '〔' | '[' | '{' | '(' => depth += 1,
            '）' | '〕' | ']' | '}' | ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
        if (ch == '；' || ch == '。') && depth == 0 {
            out.push(cur.clone());
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    out.push(cur);
    out
}

fn id_key(id: &str) -> (u32, String) {
    // "E-0008" / "E-0004b" -> (8, "") / (4, "b")
    let body = id
        .strip_prefix("E-")
        .unwrap_or_else(|| panic!("E-ID 前缀异常: {id}"));
    let digits: String = body.chars().take_while(|c| c.is_ascii_digit()).collect();
    let suffix: String = body.chars().skip_while(|c| c.is_ascii_digit()).collect();
    assert!(
        suffix.chars().all(|c| c.is_ascii_lowercase()),
        "E-ID 后缀异常: {id}"
    );
    (digits.parse().expect("E-ID 数字段解析"), suffix)
}

const STATUS_ENUMS: [&str; 7] = [
    "待取证",
    "部分证据",
    "契约闭合",
    "实现待验",
    "已验证",
    "部分闭合",
    "首版交付",
];

#[test]
fn 表结构_连续无空行且行数与索引头计数一致() {
    let text = std::fs::read_to_string(evidence_path()).expect("读 docs/EVIDENCE.md");
    let lines: Vec<&str> = text.split('\n').map(|l| l.trim_end_matches('\r')).collect();
    let first = lines
        .iter()
        .position(|l| l.starts_with("| E-"))
        .expect("无索引行");
    let last = lines.iter().rposition(|l| l.starts_with("| E-")).unwrap();
    for (i, l) in lines.iter().enumerate().take(last + 1).skip(first) {
        assert!(
            l.starts_with("| E-"),
            "EVIDENCE.md:{} 表区内出现非索引行（空行会截断 GFM 表格，详见 _index-slim-20261113.md）: {:?}",
            i + 1,
            l
        );
    }
    // 索引头计数一致性
    let head = lines
        .iter()
        .find(|l| l.starts_with("## 证据索引（"))
        .expect("缺「## 证据索引（N 条）」标题");
    let num: String = head
        .chars()
        .skip_while(|c| *c != '（')
        .filter(|c| c.is_ascii_digit())
        .collect();
    let actual = lines.iter().filter(|l| l.starts_with("| E-")).count();
    assert_eq!(
        num.parse::<usize>().unwrap(),
        actual,
        "索引头条数与实际行数不符（新登记须同步计数）"
    );
}

#[test]
fn 行序_id升序且唯一() {
    let rs = rows();
    let mut seen = HashSet::new();
    for pair in rs.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        assert!(
            id_key(&a.id) < id_key(&b.id),
            "EVIDENCE.md:{} {} 应排在 {} 之前（按 ID 升序插行）",
            b.line_no,
            b.id,
            a.id
        );
    }
    for r in &rs {
        assert!(seen.insert(r.id.clone()), "E-ID 重复: {}", r.id);
    }
}

#[test]
fn 列内容_标题56状态枚举日期规范() {
    for r in rows() {
        let title = &r.cells[1];
        assert!(
            title.chars().count() <= 56,
            "{} 标题 {} 字超 56（冒号/破折号前主名，细节入详情档）: {}…",
            r.id,
            title.chars().count(),
            &title[..title.len().min(30)]
        );
        for part in r.cells[2].split('→') {
            assert!(
                STATUS_ENUMS.contains(&part),
                "{} 状态列含非枚举段 {:?}（仅 {} 以 → 串联）",
                r.id,
                part,
                STATUS_ENUMS.join("/")
            );
        }
        let date = &r.cells[4];
        let ok = date == "-"
            || (date.len() == 10
                && date.as_bytes()[4] == b'-'
                && date.as_bytes()[7] == b'-'
                && date.chars().filter(|c| c.is_ascii_digit()).count() == 8);
        assert!(ok, "{} 登记日期格式异常: {:?}", r.id, date);
    }
}

#[test]
fn 列内容_开发增补单段上限() {
    for r in rows() {
        for seg in split_top_segments(&r.cells[3]) {
            let seg = seg.trim();
            assert!(
                seg.chars().count() <= 45,
                "{} 开发列单段 {} 字超 45（刀面/验证/日期叙述入详情档消费注记）: {}…",
                r.id,
                seg.chars().count(),
                seg.chars().take(30).collect::<String>()
            );
        }
        for seg in split_top_segments(&r.cells[5]) {
            let seg = seg.trim();
            assert!(
                seg.chars().count() <= 50,
                "{} 增补列单段 {} 字超 50（事实与经过入详情档增补段，索引只留引用 token）: {}…",
                r.id,
                seg.chars().count(),
                seg.chars().take(30).collect::<String>()
            );
        }
    }
}

#[test]
fn 列内容_开发增补整格上限() {
    for r in rows() {
        assert!(
            r.cells[3].chars().count() <= 100,
            "{} 开发列整格 {} 字超 100（较早的段迁详情档「索引行迁移」节，格内留最新段）",
            r.id,
            r.cells[3].chars().count()
        );
        assert!(
            r.cells[5].chars().count() <= 160,
            "{} 增补列整格 {} 字超 160（较早的段迁详情档「索引行迁移」节，格内留最新段）",
            r.id,
            r.cells[5].chars().count()
        );
    }
}

#[test]
fn 链接_格式与详情档在档() {
    let docs_dir = evidence_path().parent().unwrap().to_path_buf();
    for r in rows() {
        let link = &r.cells[6];
        let (name, path) = link
            .strip_prefix('[')
            .and_then(|l| l.split_once("]("))
            .map(|(n, p)| (n, p.strip_suffix(')').expect("链接缺右括号")))
            .unwrap_or_else(|| panic!("{} 详情列格式异常: {:?}", r.id, link));
        let expect_name = format!(
            "e{}.md",
            r.id.strip_prefix("E-").unwrap_or(&r.id).to_lowercase()
        );
        assert_eq!(
            name, expect_name,
            "{} 详情列名与 ID 不对应: {:?}",
            r.id, link
        );
        assert!(
            path.starts_with("evidence/") && path.ends_with(".md"),
            "{} 详情列路径异常: {:?}",
            r.id,
            link
        );
        let target = docs_dir.join(path);
        assert!(
            target.is_file(),
            "{} 详情档缺失: {}",
            r.id,
            target.display()
        );
    }
}
