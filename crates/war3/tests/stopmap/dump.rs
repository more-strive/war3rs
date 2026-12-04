//! 原始条目落盘：TSV 写出、单元格消毒、variant 名切分、帧归属。

use std::path::Path;

/// 文本单元格消毒（TSV 行完整性的唯一改写）：制表/回车/换行→空格，替换计数
/// 回报给 `meta.txt`。
#[derive(Default)]
pub struct Sanitize {
    pub replaced: usize,
}

impl Sanitize {
    pub fn cell(&mut self, s: &str) -> String {
        if !s.contains(['\t', '\r', '\n']) {
            return s.to_string();
        }
        self.replaced += s
            .chars()
            .filter(|c| matches!(c, '\t' | '\r' | '\n'))
            .count();
        s.replace(['\t', '\r', '\n'], " ")
    }
}

/// TSV 写出器（UTF-8、LF 行尾、首行表头）。
pub struct Tsv {
    buf: String,
    pub rows: usize,
}

impl Tsv {
    pub fn new(header: &[&str]) -> Self {
        let mut buf = String::new();
        buf.push_str(&header.join("\t"));
        buf.push('\n');
        Tsv { buf, rows: 0 }
    }

    /// 追加一行；列数与表头不符即 panic（落盘面自带形状闸）。
    pub fn row(&mut self, cells: &[String]) {
        assert_eq!(cells.len(), self.columns(), "TSV 列数与表头不符：{cells:?}");
        self.buf.push_str(&cells.join("\t"));
        self.buf.push('\n');
        self.rows += 1;
    }

    fn columns(&self) -> usize {
        self.buf
            .lines()
            .next()
            .map(|h| h.split('\t').count())
            .unwrap_or(0)
    }

    pub fn write(self, path: &Path) -> std::io::Result<usize> {
        std::fs::write(path, self.buf)?;
        Ok(self.rows)
    }
}

/// `Debug` 文本的 variant 名（首个 `{`／`(` 之前，去尾空白）。
pub fn kind_of(debug: &str) -> &str {
    let end = debug.find(['{', '(']).unwrap_or(debug.len());
    debug[..end].trim_end()
}

/// 引导阶段帧号（开跑前的六站；真帧自 0 起）：编译／`<init>`／config／世界启动／main／
/// 开跑站链。
pub const F_COMPILE: i32 = -6;
pub const F_INIT: i32 = -5;
pub const F_CONFIG: i32 = -4;
pub const F_WORLD: i32 = -3;
pub const F_MAIN: i32 = -2;
pub const F_GATE: i32 = -1;

/// 引导阶段名（下标＝`frame - F_COMPILE`）。
pub const BOOT_STAGES: [&str; 6] = ["compile", "<init>", "config", "world-start", "main", "gate"];

/// 帧号→阶段标签（`F_COMPILE..F_GATE` 引导阶段；`>=0` 帧）。
pub fn stage_label(frame: i32) -> String {
    if frame < 0 {
        let idx = (frame - F_COMPILE).clamp(0, BOOT_STAGES.len() as i32 - 1) as usize;
        format!("boot:{}", BOOT_STAGES[idx])
    } else {
        format!("frame:{frame}")
    }
}

/// 实数的位型若是「小整数被按位型当实数读」（denormal：指数域 0、尾数非 0），
/// 返回该整数位型；正常实数／零＝`None`。JASS 语料不用 denormal，命中＝读数异常的
/// 机械特征（非停点，登记用）。
pub fn int_bits_misread(f: f32) -> Option<u32> {
    let b = f.to_bits();
    (b != 0 && b & 0x7f80_0000 == 0).then_some(b)
}

/// journal 下标→(帧, 阶段) 的阶段标记（单调追加；标记之前的下标归首标记）。
#[derive(Default)]
pub struct Origins {
    marks: Vec<(usize, i32)>,
}

impl Origins {
    /// 自 `len` 起的新条目属 `frame`（引导阶段用负帧号）。
    pub fn mark(&mut self, len: usize, frame: i32) {
        self.marks.push((len, frame));
    }

    pub fn locate(&self, idx: usize) -> i32 {
        if self.marks.is_empty() {
            return F_INIT;
        }
        let pos = self.marks.partition_point(|m| m.0 <= idx);
        let m = if pos == 0 {
            &self.marks[0]
        } else {
            &self.marks[pos - 1]
        };
        m.1
    }
}

/// 16 进制地址锚（`0x6f1f2020`；零＝无锚→空串）。
pub fn hex_opt(v: u32) -> String {
    if v == 0 {
        String::new()
    } else {
        format!("0x{v:08x}")
    }
}
