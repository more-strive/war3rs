//! ProfileInternal 文法层产品化（bnserver/realms 装载域的 INI 式 profile）。
//!
//! 证据锚（docs/EVIDENCE.md，零桥）：
//! - E-0055：PROFILE 解析主体 FUN_6f1897f0 定案——UTF-8 BOM（EF BB BF）跳过、
//!   六态状态机（态0 行首 `//` 注释判定/`[` 节/键起点；态2 `]` 终止节名；态4
//!   `=` 终止键名记值起点；态5 行尾发 FUN_6f18bde0(键,值)；节名经 EDX 传参）、
//!   值语法 FUN_6f18bde0=逗号切分+双引号感知（引号段可含逗号且剥引号）→
//!   逐 token 一键多值（KEYVALUE 链表尾插 {+0x18 值串,+0x1c next}）、池缓冲
//!   节点 memcpy+NUL 终止。
//! - E-0058：分隔集终裁——571=strchr、SET=`0d 0a 00`（**行尾集含 NUL**，
//!   strchr 对 0 恒命中=C 串终止）、态0 只跳 CR/LF（空白不是分隔符）、
//!   `//` 与节尾 `]` 至行尾、值=`'='` 后至行尾**整段可含空格**、键=起始字符至
//!   `'='` 整段、509=_strnicmp（哈希命中复核**大小写不敏感**）、575=atoi
//!   （可选 `'-'`）。
//! - E-0021/E-0025：AUGATEWAY 消费面（`1000 < VER` 版本门控、`"%d"` 从 1
//!   递增迭代、每网关 ZONE(int)+ENU(str)）+ bnserver-WAR3.ini 语料实体
//!   （357B：[Server List Version] VER=1001；[Server Gateways] 数字键 1..4=
//!   地址；地址名节 ZONE=8/6/-9/-1 + ENU 显示名）。
//! - E-0026：节哈希表 TAllocatorHashTable<SECTION,HASHKEY_CONSTSTRI,128>
//!   （常量串键）、键值链表步进查找（+0x1c 链走 param_2 步取 +0x18 值=按序号
//!   取值）、装载路径 _ismbcspace 倒扫裁尾空白（作用于**文件路径**非键值）。
//!
//! 实现口径：
//! - **语义等价而非状态槽等价**：六态的跳转表槽序是 E-0058 未决④
//!   （0x6f1899d8 六槽布局与态序对应未证）——本模块按已定案的文法语义实现，
//!   不复刻状态编号。
//! - **存储不冒充哈希等价**：Ordinal_590 哈希函数体未取证（E-0055 未决沿）——
//!   节/键用插入序容器 + ASCII 大小写不敏感查找（509 `_strnicmp` 语义），
//!   不复刻 128 桶哈希与 +4 补码链。多值按序号取值对齐 FUN_6f1897b0
//!   「走 param_2 步取 +0x18 值」。
//! - **E-0021「数字节名」按 E-0025 实体校正**：语料无数字**节**，数字 1..4 是
//!   [Server Gateways] 的键名、节名为服务器地址——AUGATEWAY 视图按
//!   「键 `%d` 查 [Server Gateways] → 地址 → 地址名节读 ZONE/ENU」实现。
//! - **未证处置如实留开**：无 `'='` 的键行、无 `']'` 的节头行、文件中段出现
//!   的 BOM、行中（非行首）的 `//`（属值内容）——前三者记入
//!   [`Document::unparsed`] 可观测不静默丢弃，处置语义待取证；行中 `//`
//!   按态5 值语义保留为值内容。

/// 解析后的 profile 文档：节按文件出现序，键按文件出现序，一键多值保序
/// （KEYVALUE 链表尾插语义，E-0055）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    sections: Vec<Section>,
    /// 语义未决行的原文（无 `']'` 节头 / 无 `'='` 键行；不含已定案的 `//`
    /// 注释行——注释是已定案的「跳过」而非未决）。BOM 只在缓冲起点跳过。
    unparsed: Vec<String>,
}

/// 节：名 + 键值条目（插入序）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub name: String,
    entries: Vec<Entry>,
}

/// 键值条目：一键多值（逗号切分，FUN_6f18bde0）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub key: String,
    pub values: Vec<String>,
}

/// 解析 profile 文本（bytes 按字节处理；行尾集 {CR,LF,NUL}，CRLF 视为单个
/// 行尾；NUL 终止整个解析=C 串口径，E-0058 SET 终裁）。
///
/// 行首 `//` 注释行跳过（E-0055 态0；508 strncmp 前缀判定）；`[` 节头捕名至
/// `]`（态2）后 `]` 至行尾跳过（E-0058）；键=行首至 `'='` 整段（态4，原样不
/// 裁剪），值=`'='` 后至行尾整段（态5）再按逗号+引号切分为多值（FUN_6f18bde0）。
pub fn parse(bytes: &[u8]) -> Document {
    let mut body = bytes;
    // UTF-8 BOM 跳过（E-0055 ③；仅缓冲起点）。
    if body.len() >= 3 && body[..3] == [0xef, 0xbb, 0xbf] {
        body = &body[3..];
    }
    let mut doc = Document {
        sections: Vec::new(),
        unparsed: Vec::new(),
    };
    let mut pos = 0usize;
    while pos < body.len() {
        // 行定界：至 CR/LF/NUL；CRLF 合并为单个行尾。
        let start = pos;
        let mut end = body.len();
        let mut stop = false;
        while pos < body.len() {
            let b = body[pos];
            if b == 0 {
                // NUL=行尾且整个解析终止（SET 含 NUL，C 串口径：strchr 对
                // NUL 恒命中，且池缓冲 memcpy+NUL 终止，NUL 后不再读）。
                end = pos;
                stop = true;
                break;
            }
            if b == b'\r' || b == b'\n' {
                end = pos;
                pos += 1;
                if b == b'\r' && pos < body.len() && body[pos] == b'\n' {
                    pos += 1;
                }
                break;
            }
            pos += 1;
        }
        parse_line(&body[start..end], &mut doc);
        if stop {
            break;
        }
    }
    doc
}

/// 单行语义（态0 注释/节/键起点 → 态2 节名 → 态4 键名 → 态5 值切分）。
fn parse_line(line: &[u8], doc: &mut Document) {
    if line.is_empty() {
        return; // 空行（含 CRLF 空行）
    }
    // 态0：行首 `//` 注释（508 strncmp(p,"//",2)==0）。
    if line.len() >= 2 && &line[..2] == b"//" {
        return;
    }
    // 态0/态2：`[` 节头，节名至 `]`，`]` 后至行尾跳过（E-0058）。
    if line[0] == b'[' {
        match line.iter().position(|&b| b == b']') {
            Some(close) => {
                let name = String::from_utf8_lossy(&line[1..close]).into_owned();
                doc.sections.push(Section {
                    name,
                    entries: Vec::new(),
                });
            }
            None => {
                // 无 `']'` 的节头：处置语义未证，记 Unparsed 可观测。
                doc.unparsed
                    .push(String::from_utf8_lossy(line).into_owned());
            }
        }
        return;
    }
    // 态4：键 = 起始字符至 `'='` 整段；无 `'='` 记 Unparsed（处置未证）。
    let eq = match line.iter().position(|&b| b == b'=') {
        Some(p) => p,
        None => {
            doc.unparsed
                .push(String::from_utf8_lossy(line).into_owned());
            return;
        }
    };
    let key = String::from_utf8_lossy(&line[..eq]).into_owned();
    let raw = &line[eq + 1..];
    // 无前导节头的键行：节名实参形态未证（EDX 未初始化语义），记 Unparsed
    // 不猜归属。
    match doc.sections.last_mut() {
        Some(section) => section.entries.push(Entry {
            key,
            values: split_values(raw),
        }),
        None => doc
            .unparsed
            .push(String::from_utf8_lossy(line).into_owned()),
    }
}

/// FUN_6f18bde0 值切分：逗号切分 + 双引号感知（引号段可含逗号且剥引号）。
///
/// 一键多值（KEYVALUE 链表尾插保序）。空 token 保留为空串（逗号即 token
/// 边界的直读语义；语料无逗号样本，边界形态由合成用例覆盖）。
fn split_values(raw: &[u8]) -> Vec<String> {
    let mut values = Vec::new();
    let mut cur = Vec::new();
    let mut in_quotes = false;
    for &b in raw {
        match b {
            b'"' => in_quotes = !in_quotes, // 剥引号
            b',' if !in_quotes => {
                values.push(String::from_utf8_lossy(&cur).into_owned());
                cur.clear();
            }
            _ => cur.push(b),
        }
    }
    values.push(String::from_utf8_lossy(&cur).into_owned());
    values
}

/// ASCII 大小写折叠相等（509 `_strnicmp` 复核语义；非 ASCII 行为未证，
/// 语料为 ASCII）。
fn eq_ignore_case(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .all(|(x, y)| x.to_ascii_uppercase() == y.to_ascii_uppercase())
}

impl Document {
    /// 节按名查找（大小写不敏感，首个命中；重名节保留多条，查找取首条）。
    pub fn section(&self, name: &str) -> Option<&Section> {
        self.sections.iter().find(|s| eq_ignore_case(&s.name, name))
    }

    /// 语义未决行原文（见 [`Document`] 字段注记）。
    pub fn unparsed(&self) -> &[String] {
        &self.unparsed
    }

    /// 节列表（文件出现序）。
    pub fn sections(&self) -> &[Section] {
        &self.sections
    }
}

impl Section {
    /// 键值条目（文件出现序；重名键保留多条，查找取首条——链表步进查找
    /// 语义按首值口径，E-0026）。
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// 键的全部值（大小写不敏感；无此键返回空切片）。
    pub fn values(&self, key: &str) -> &[String] {
        self.entries
            .iter()
            .find(|e| eq_ignore_case(&e.key, key))
            .map(|e| e.values.as_slice())
            .unwrap_or(&[])
    }

    /// 键的第 `index` 个值（FUN_6f1897b0「走 param_2 步取 +0x18 值」的接口
    /// 级对应；越界返回 None）。
    pub fn value(&self, key: &str, index: usize) -> Option<&str> {
        self.values(key).get(index).map(|s| s.as_str())
    }
}

/// 575 = atoi 等价（可选 `'-'`，×10 累加；E-0058）。前导空白按 atoi 口径
/// 跳过；非数字即止；无数字返 0。
pub fn atoi(s: &str) -> i64 {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
        i += 1;
    }
    let neg = i < b.len() && b[i] == b'-';
    if neg {
        i += 1;
    }
    let mut v: i64 = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        v = v * 10 + (b[i] - b'0') as i64;
        i += 1;
    }
    if neg {
        -v
    } else {
        v
    }
}

/// AUGATEWAY 网关实体（E-0021 消费面字段；516B 内部布局未证——ENU 串落位
/// 未证，本结构只承载键值语义不冒充内存布局）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gateway {
    /// 序号 n（键 `%d` 的 n，从 1 递增）。
    pub index: u32,
    /// [Server Gateways] 键 `%d` 的值（服务器地址）。
    pub address: String,
    /// 地址名节 ZONE 首值（atoi 语义，可负；语料 8/6/-9/-1）。
    pub zone: i64,
    /// 地址名节 ENU 首值（显示名，可含空格括号）。
    pub enu: String,
}

/// `1000 < VER` 版本门（E-0021；VER 经 575 atoi）。
pub fn server_list_version(doc: &Document) -> Option<i64> {
    doc.section("Server List Version")
        .and_then(|s| s.value("VER", 0))
        .map(atoi)
}

/// AUGATEWAY 网关列表提取（E-0021/E-0025 校正面）：
/// `1000 < VER` 不过 → None；否则 n=1,2,… 查 [Server Gateways] 键 `%d` 得
/// 地址，再查地址名节取 ZONE/ENU 首值；键缺失即止（迭代上界未证，异常形态
/// 处置未证——键在而节/键值缺时同样即止，已提取部分不产出）。
pub fn gateways(doc: &Document) -> Option<Vec<Gateway>> {
    let ver = server_list_version(doc)?;
    if !(1000 < ver) {
        return None;
    }
    let list = doc.section("Server Gateways")?;
    let mut out = Vec::new();
    for n in 1u32.. {
        let key = n.to_string();
        let address = match list.value(&key, 0) {
            Some(a) => a.to_string(),
            None => break,
        };
        let section = match doc.section(&address) {
            Some(s) => s,
            None => break,
        };
        let (zone, enu) = match (section.value("ZONE", 0), section.value("ENU", 0)) {
            (Some(z), Some(e)) => (atoi(z), e.to_string()),
            _ => break,
        };
        out.push(Gateway {
            index: n,
            address,
            zone,
            enu,
        });
    }
    Some(out)
}
