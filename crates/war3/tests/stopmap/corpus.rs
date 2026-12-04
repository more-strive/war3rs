//! 语料闭包事实（机械计数）：只回答「谁调谁」「哪些 real 声明用整数字面量做初值」，
//! 不解释语义。数据＝生效三文件单元（[`super::lane::script_unit`]，覆盖序同 B8
//! `EffectiveStore`：地图档链首＋安装根键降序）。行扫＋字符扫，不依赖 regex。
//!
//! 三文件全扫（`common.j`／`blizzard.j`／地图脚本）：melee 八链动作体在**地图脚本**的
//! `Trig_Melee_Initialization_Actions` 里（E-0269 §1），只扫 blizzard.j 会把
//! `MeleeStartingAI` 误判成零调用方——本窗首版即踩此坑，故调用位带文件名。

use std::collections::BTreeMap;

use war3::script_runtime::boot::ScriptUnit;

use crate::common::jass_corpus::call_site_names;

/// 一个调用位（文件／所在函数／1 基行号／去首尾空白的行文本）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallSite {
    pub file: String,
    pub func: String,
    pub line: usize,
    pub text: String,
}

/// 一条「real 声明、整数字面量初值」。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RealIntLiteral {
    pub file: String,
    /// `constant`／`global`／`local`。
    pub kind: &'static str,
    /// 所在函数（global／constant 为空串）。
    pub func: String,
    pub name: String,
    pub line: usize,
    pub value: i32,
}

/// AI 线链根（`main` 同步路径经地图脚本动作体调入）。
pub const MELEE_STARTING_AI: &str = "MeleeStartingAI";

/// 目标函数名（调用位逐名计数）。
pub const TARGETS: [&str; 4] = [
    MELEE_STARTING_AI,
    "PickMeleeAI",
    "StartMeleeAI",
    "StartCampaignAI",
];

/// 生效脚本的事实集（三文件合计）。
#[derive(Clone, Debug, Default)]
pub struct Facts {
    pub chain_hash: u32,
    /// （文件名, 字节数, sha256）。
    pub files: Vec<(String, usize, String)>,
    /// 目标函数名→是否有 `function` 定义行。
    pub defined: BTreeMap<String, bool>,
    /// 目标名→是否有 `native` 声明行（`native` 无函数体：定义恒 false，声明在
    /// `common.j`）。
    pub native_declared: BTreeMap<String, bool>,
    /// 目标函数名→调用位。
    pub callers: BTreeMap<String, Vec<CallSite>>,
    pub real_int_literals: Vec<RealIntLiteral>,
}

fn sha256_hex(b: &[u8]) -> String {
    crate::common::sha256(b)
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect()
}

/// `tokens` 形如 [`real`, 名, `=`, 整数字面量]（整数字面量＝纯十进制数字，无点）。
fn real_int_literal<'a>(tokens: &'a [&'a str]) -> Option<(&'a str, i32)> {
    if tokens.len() == 4 && tokens[0] == "real" && tokens[2] == "=" {
        let v = tokens[3];
        if !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()) {
            return Some((tokens[1], v.parse().unwrap_or(i32::MAX)));
        }
    }
    None
}

fn real_int_row(
    file: &str,
    kind: &'static str,
    func: &str,
    tokens: &[&str],
    line: usize,
) -> Option<RealIntLiteral> {
    let (name, value) = real_int_literal(tokens)?;
    Some(RealIntLiteral {
        file: file.to_string(),
        kind,
        func: if kind == "local" {
            func.to_string()
        } else {
            String::new()
        },
        name: name.to_string(),
        line,
        value,
    })
}

/// 逐行扫一个文件：目标函数的调用位＋real 声明的整数字面量初值（就地累加进 `f`）。
fn scan_file(file: &str, text: &str, f: &mut Facts) {
    let mut func = String::new();
    let mut in_globals = false;
    for (no, raw) in text.lines().enumerate() {
        let t = raw.trim();
        let line = no + 1;
        if let Some(rest) = t.strip_prefix("function ") {
            func = rest.split_whitespace().next().unwrap_or("").to_string();
            if TARGETS.contains(&func.as_str()) {
                f.defined.insert(func.clone(), true);
            }
        } else if let Some(name) = t.strip_prefix("native ") {
            let name = name.split_whitespace().next().unwrap_or("");
            if TARGETS.contains(&name) {
                f.native_declared.insert(name.to_string(), true);
            }
        } else if t.starts_with("endfunction") {
            func.clear();
        } else if t == "globals" {
            in_globals = true;
        } else if t == "endglobals" {
            in_globals = false;
        }
        let names = call_site_names(t);
        for name in TARGETS.iter().filter(|n| names.contains(n)) {
            f.callers
                .entry((*name).to_string())
                .or_default()
                .push(CallSite {
                    file: file.to_string(),
                    func: func.clone(),
                    line,
                    text: t.to_string(),
                });
        }
        let row = if let Some(rest) = t.strip_prefix("constant ") {
            real_int_row(
                file,
                "constant",
                &func,
                &rest.split_whitespace().collect::<Vec<_>>(),
                line,
            )
        } else if let Some(rest) = t.strip_prefix("local ") {
            real_int_row(
                file,
                "local",
                &func,
                &rest.split_whitespace().collect::<Vec<_>>(),
                line,
            )
        } else if in_globals {
            real_int_row(
                file,
                "global",
                &func,
                &t.split_whitespace().collect::<Vec<_>>(),
                line,
            )
        } else {
            None
        };
        if let Some(r) = row {
            f.real_int_literals.push(r);
        }
    }
}

/// 生效三文件单元的语料闭包事实。
pub fn facts(unit: &ScriptUnit) -> Facts {
    let mut f = Facts {
        chain_hash: unit.chain_hash,
        ..Default::default()
    };
    let third_name = unit.third_name.clone();
    let files: [(&str, &[u8]); 3] = [
        ("common.j", &unit.common_j),
        ("blizzard.j", &unit.blizzard_j),
        (third_name.as_str(), &unit.third),
    ];
    for (file, bytes) in files {
        f.files
            .push((file.to_string(), bytes.len(), sha256_hex(bytes)));
        scan_file(file, &String::from_utf8_lossy(bytes), &mut f);
    }
    f
}

fn sites(s: &[CallSite]) -> String {
    if s.is_empty() {
        return "0 处".to_string();
    }
    format!(
        "{} 处：{}",
        s.len(),
        s.iter()
            .map(|c| {
                format!(
                    "{}:{}:{}（{}）",
                    c.file,
                    if c.func.is_empty() { "-" } else { &c.func },
                    c.line,
                    c.text
                )
            })
            .collect::<Vec<_>>()
            .join("；")
    )
}

impl Facts {
    /// 某目标函数「有定义、零调用位」（三文件合计）。
    pub fn defined_uncalled(&self, name: &str) -> bool {
        self.defined.get(name).copied().unwrap_or(false)
            && self.callers.get(name).map(Vec::is_empty).unwrap_or(true)
    }

    /// 「AI 线未启动」行的明细（`MeleeStartingAI` 有定义且三文件零调用位时给）。
    pub fn no_launch_detail(&self) -> Option<String> {
        if !self.defined_uncalled(MELEE_STARTING_AI) {
            return None;
        }
        Some(format!(
            "chain_hash {:#010x}；{MELEE_STARTING_AI} 定义=true、三文件调用位 0；PickMeleeAI 调用位 {}；StartMeleeAI 调用位 {}",
            self.chain_hash,
            self.callers.get("PickMeleeAI").map(Vec::len).unwrap_or(0),
            self.callers.get("StartMeleeAI").map(Vec::len).unwrap_or(0)
        ))
    }

    /// 文本落盘（`corpus_facts.txt`）。
    pub fn render(&self) -> String {
        let mut s = String::new();
        s.push_str(&format!("chain_hash {:#010x}\n", self.chain_hash));
        for (file, len, sha) in &self.files {
            s.push_str(&format!("{file}: {len} B sha256 {sha}\n"));
        }
        for name in TARGETS {
            s.push_str(&format!(
                "{name}：函数体定义={}；native 声明={}；调用位 {}\n",
                self.defined.get(name).copied().unwrap_or(false),
                self.native_declared.get(name).copied().unwrap_or(false),
                sites(self.callers.get(name).map(Vec::as_slice).unwrap_or(&[]))
            ));
        }
        let nonzero = self
            .real_int_literals
            .iter()
            .filter(|r| r.value != 0)
            .count();
        s.push_str(&format!(
            "三文件内 real 声明＋整数字面量初值：{} 条（非零 {} 条）\n",
            self.real_int_literals.len(),
            nonzero
        ));
        for r in &self.real_int_literals {
            s.push_str(&format!(
                "  {:<12} {:<8} {}:{} {} = {}\n",
                r.file,
                r.kind,
                if r.func.is_empty() { "-" } else { &r.func },
                r.line,
                r.name,
                r.value
            ));
        }
        s
    }
}
