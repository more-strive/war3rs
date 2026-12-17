//! DotA v6.83d「三路出兵与防御塔」子模块（DOTA-LANE-W，2026-12-17）：脚本钉值
//! （[`pins`]）＋行级对拍助手。台架复用 `tests/dota_lane/mod.rs`（本地槽 1），
//! 世界态读数走 `WorldEntryChain::world_state().script_units`。

pub mod pins;

/// 逐行所属函数名表（先例 `dota_firstattack/harness::function_owners` 同形）。
pub fn function_owners(script: &str) -> Vec<Option<&str>> {
    let mut owners = Vec::new();
    let mut current: Option<&str> = None;
    for raw in script.lines() {
        let t = raw.trim_start();
        if let Some(rest) = t.strip_prefix("function ") {
            let name = rest.split_whitespace().next().unwrap_or("");
            if !name.is_empty() {
                current = Some(name);
            }
        }
        owners.push(current);
        if t.starts_with("endfunction") {
            current = None;
        }
    }
    owners
}

/// 1-based 行号取行（行文本＋所属函数名）。
pub fn line_at<'a>(lines: &[&'a str], owners: &[Option<&'a str>], n: usize) -> (&'a str, &'a str) {
    (
        lines[n - 1],
        match owners[n - 1] {
            Some(owner) => owner,
            None => "<函数体外>",
        },
    )
}

/// JASS 整型 unit id 字面量→fourCC 字节（big-endian 字节序；四字节十进制形）。
pub fn fourcc(v: u32) -> [u8; 4] {
    v.to_be_bytes()
}
