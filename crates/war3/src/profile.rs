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

/// `FUN_6f18ac30`（E-0300 增补九 B8）：首字节为单引号时，按序移入至多四字节；
/// 其他输入走 MSVCR120 的 32 位 `strtol`，base 0。
pub fn int_value(raw: &str) -> i32 {
    if let Some(quoted) = raw.strip_prefix('\'') {
        return quoted
            .bytes()
            .take(4)
            .take_while(|&b| b != 0 && b != b'\'')
            .fold(0i32, |value, b| (value << 8) | i32::from(b));
    }

    let raw = raw.trim_start_matches(|c| matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0b' | '\x0c'));
    let (negative, digits) = match raw.strip_prefix('-') {
        Some(digits) => (true, digits),
        None => (false, raw.strip_prefix('+').unwrap_or(raw)),
    };
    let (radix, digits) = match digits.as_bytes() {
        [b'0', b'x' | b'X', ..] => (16, &digits[2..]),
        [b'0', ..] => (8, digits),
        _ => (10, digits),
    };
    let limit = i64::from(i32::MAX) + i64::from(negative);
    let mut value = 0i64;
    for digit in digits.chars().map_while(|c| c.to_digit(radix)) {
        value = (value * i64::from(radix) + i64::from(digit)).min(limit);
    }
    if negative {
        (-value) as i32
    } else {
        value as i32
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

// ============================================================================
// E-0227 追加段：PROFILE 60B 全布局模型 + 畸形行静默丢弃原版形 + AUGATEWAY
// 516B 语料侧 + 网关迭代边界 + 持久化写侧序列化链 + FUN_6f156cc0 GetFileTime
// 读取器（docs/evidence/e0227.md 定谳；桥 job e227a..e227g + 在档 e52a/e52b/
// e52c/e19a raw 复用 + 零桥 e0227-corpus-augateway.txt）。
//
// 既有面零改动：上方 E-0095 段（`Document`/`parse`/`gateways` 族）原样保留，
// 本段为独立并列模型——`LayoutDocument` 按 60B 布局语义（键节点 +0x18 首值
// 内联、+0x1c KEYVALUE 链、重名节/键 get-or-add 合并、畸形行静默丢弃）落形，
// 与 E-0095 语义近似面的差异（unparsed 可观测 vs 静默丢弃、重名保留 vs 合并、
// 空值 `[""]` vs 零 token、网关异常保前缀 vs 整池释放）均以 e0227 勘误候选
// ①②③ 为据，原档结论零改动。
// ============================================================================

/// E-0227 事实①/③ 已钉字节域锚（登记偏移，不落内存布局）。
pub mod layout_anchor {
    /// PROFILE 根对象 60B（FUN_6f18ae80，e0026-loadsrc 在档）。
    pub const PROFILE_SIZE: usize = 60;
    /// 哈希子对象基=+0x08（FUN_6f187ad0）⇒ PROFILE 域桶数组=+0x28、mask=+0x2c。
    pub const PROFILE_HASH_BASE: usize = 0x08;
    pub const PROFILE_BUCKETS: usize = 0x28;
    pub const PROFILE_MASK: usize = 0x2c;
    /// 池缓冲 TLinkedList 链头 +0x34（FUN_6f1897f0 段②头插，E-0055 已证）。
    pub const PROFILE_POOL_HEAD: usize = 0x34;
    /// 节点形状前段：{+0x00 hash, +0x04 next~, +0x14 名指针}（查找判据
    /// `*p==hash ∧ (p[5]==名 ∨ 509(p[5],名)==0)`）。
    pub const NODE_HASH: usize = 0x00;
    pub const NODE_NAME: usize = 0x14;
    /// 键节点 KEY 槽：{+0x18 首值内联（单值不分配 KEYVALUE）, +0x1c KEYVALUE
    /// 链头}（FUN_6f189b20 逐句，e52c 在档）。
    pub const KEY_FIRST_VALUE: usize = 0x18;
    pub const KEY_KV_CHAIN: usize = 0x1c;
    /// KEYVALUE 池节点 0x20B（s___AUKEYVALUE_ProfileInternal___）：
    /// {+4..+0x14 清零, +0x18 值, +0x1c next}——仅一键多值时存在。
    pub const KEYVALUE_SIZE: usize = 0x20;
    pub const KEYVALUE_VALUE: usize = 0x18;
    pub const KEYVALUE_NEXT: usize = 0x1c;
    /// AUGATEWAY 槽 516B（E-0106）：{i32 zone@+0x00, address[256]@+0x04,
    /// enu[256]@+0x104}=0x204；FUN_6f2f0560 以 0x81 dword 连续复制入池。
    pub const GATEWAY_SLOT_SIZE: usize = 0x204;
    pub const GATEWAY_ZONE: usize = 0x00;
    pub const GATEWAY_ADDRESS: usize = 0x04;
    pub const GATEWAY_ENU: usize = 0x104;
}

/// 60B 布局键节点模型：+0x18 首值内联 + +0x1c KEYVALUE 链（FUN_6f189b20
/// 尾插语义——值序列=[内联首值, 链节点…]；单值时链空=零 KEYVALUE 分配）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutKey {
    /// +0x14 名（intern 后指针语义，模型持字符串）。
    pub name: String,
    /// +0x18 内联首值（写入即 intern 池指针，永非空槽）。
    first: String,
    /// +0x1c KEYVALUE 链（{+0x18 值, +0x1c next} 尾插保序；单值=空）。
    chain: Vec<String>,
}

impl LayoutKey {
    /// FUN_6f1897b0 按序号读值消费面：序号 0=键节点自身 +0x18；序号 n>0=
    /// 沿 +0x1c 链走 n 步（每步判空，链断返 0 → None）取 +0x18。
    pub fn value(&self, index: usize) -> Option<&str> {
        match index {
            0 => Some(&self.first),
            n => self.chain.get(n - 1).map(|s| s.as_str()),
        }
    }

    /// 全值序列（内联首值在前，KEYVALUE 链随后；尾插保序）。
    pub fn values(&self) -> Vec<&str> {
        let mut out = Vec::with_capacity(1 + self.chain.len());
        out.push(self.first.as_str());
        out.extend(self.chain.iter().map(|s| s.as_str()));
        out
    }

    /// KEYVALUE 池节点数（0=单值零分配——60B 布局「首值内联」锚）。
    pub fn chain_len(&self) -> usize {
        self.chain.len()
    }
}

/// 60B 布局节：名 + 键节点表（插入序；查找大小写不敏感=509 `_strnicmp`
/// 复核语义）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutSection {
    pub name: String,
    keys: Vec<LayoutKey>,
}

impl LayoutSection {
    /// 键节点列表（文件出现序）。
    pub fn keys(&self) -> &[LayoutKey] {
        &self.keys
    }

    /// 键节点查找（大小写不敏感，首个命中）。
    pub fn key(&self, name: &str) -> Option<&LayoutKey> {
        self.keys.iter().find(|k| eq_ignore_case(&k.name, name))
    }

    /// 键的全值序列（大小写不敏感；无此键返回空切片——FUN_6f18afb0 读缺
    /// 形态对应）。
    pub fn values(&self, key: &str) -> Vec<&str> {
        self.key(key).map(|k| k.values()).unwrap_or_default()
    }

    /// 键的第 `index` 个值（FUN_6f1897b0 序号口径；越界/缺键 None）。
    pub fn value(&self, key: &str, index: usize) -> Option<&str> {
        self.key(key).and_then(|k| k.value(index))
    }
}

/// PROFILE 60B 全布局文档模型：节表（插入序；get-or-add 合并语义）。
///
/// 与原版哈希表（TAllocatorHashTable&lt;SECTION,HASHKEY_CONSTSTRI,128&gt;）的
/// 差异同 E-0095 存储视图口径：Ordinal_590 哈希体未证（Storm 域沿留）——
/// 插入序容器 + 大小写不敏感查找，不冒充 128 桶哈希等价；桶遍历序亦不冒充
/// （序列化遍历序=插入序，见 [`serialize_layout`]）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayoutDocument {
    sections: Vec<LayoutSection>,
}

impl LayoutDocument {
    /// 节查找（大小写不敏感，首个命中）。
    pub fn section(&self, name: &str) -> Option<&LayoutSection> {
        self.sections.iter().find(|s| eq_ignore_case(&s.name, name))
    }

    /// 节列表（文件出现序）。
    pub fn sections(&self) -> &[LayoutSection] {
        &self.sections
    }

    /// FUN_6f189b20 消费面（EDX=节, 键, 替换标志, 值 token）：节 get-or-add
    /// → 键 get-or-add → 替换标志=1 先清旧值（+0x18 释放 + KEYVALUE 链回收，
    /// FUN_6f189030/FUN_6f188340/FUN_6f04d1f0 链）→ 尾插：目标 +0x18 空=
    /// 值直写内联，否则新 KEYVALUE 尾插 +0x1c 链（+0x1c=0 哨兵）。同一键重复
    /// 插入=值追加（get-or-add 不去重——重名键行与逗号多值同构汇入同链）。
    pub fn insert_value(&mut self, section: &str, key: &str, value: &str, replace: bool) {
        let sec = match self
            .sections
            .iter_mut()
            .find(|s| eq_ignore_case(&s.name, section))
        {
            Some(s) => s,
            None => {
                self.sections.push(LayoutSection {
                    name: section.to_string(),
                    keys: Vec::new(),
                });
                self.sections.last_mut().expect("刚推入的节")
            }
        };
        let k = match sec.keys.iter_mut().find(|k| eq_ignore_case(&k.name, key)) {
            Some(k) => k,
            None => {
                sec.keys.push(LayoutKey {
                    name: key.to_string(),
                    first: String::new(),
                    chain: Vec::new(),
                });
                sec.keys.last_mut().expect("刚推入的键")
            }
        };
        if replace {
            // 替换族（param_3=1）：沿键节点+0x18/键+0x1c 链清旧值再插。
            k.first = String::new();
            k.chain.clear();
        }
        if k.first.is_empty() {
            // +0x18 空槽 → 值直写内联（单值零 KEYVALUE 分配）。
            k.first = value.to_string();
        } else {
            // +0x18 已占 → 新 KEYVALUE 池节点尾插 +0x1c 链。
            k.chain.push(value.to_string());
        }
    }
}

/// 解析 profile 文本为 60B 布局模型（E-0227 事实② 畸形行三态=静默丢弃
/// 原版形；FUN_6f1897f0 六态 + FUN_6f18bde0 三重 NULL 门消费面）。
///
/// 与 [`parse`]（E-0095 面）的处置差异（均 e0227 定谳，勘误候选②③）：
/// - 无 `']'` 节头行：静默吞（不建节不记名，态2 遇行尾直接回态0），后续键值
///   对发往 EDX 节名寄存器旧值（此前最后一个成功 `']'` 的节名）；
/// - 无 `'='` 键行：静默丢（态4 遇行尾 local_8 显式清 0 回态0）；
/// - 无前导节键行：三重 NULL 门整对静默丢（不发往任何节）；
/// - 空值（`key=`）：FUN_6f18bde0 `while(*p)` 零迭代=零 token——键节点不建、
///   不写 +0x18、不分配 KEYVALUE；
/// - `unparsed` 不存在：原版无任何畸形记录面。
///
/// 其余文法面同 E-0055/E-0058 定案：UTF-8 BOM 仅缓冲起点跳过、行尾集
/// {CR,LF,NUL}（CRLF 单行尾、NUL 终止解析）、行首 `//` 注释、键/值整段原样、
/// 值切分 FUN_6f18bde0 逗号+引号感知（见 [`tokens_bde0`] 逐句转录）。
pub fn parse_layout(bytes: &[u8]) -> LayoutDocument {
    let mut body = bytes;
    if body.len() >= 3 && body[..3] == [0xef, 0xbb, 0xbf] {
        body = &body[3..];
    }
    let mut doc = LayoutDocument::default();
    // EDX 节名寄存器模型：最后成功 `']'` 的节名文本（get-or-add 按名解析，
    // 重名节头合并入同节）。None=尚未有任何成功节 → 三重 NULL 门整对丢。
    let mut current: Option<String> = None;
    let mut pos = 0usize;
    while pos < body.len() {
        let start = pos;
        let mut end = body.len();
        let mut stop = false;
        while pos < body.len() {
            let b = body[pos];
            if b == 0 {
                // NUL=行尾且整个解析终止（SET 含 NUL，C 串口径，E-0058）。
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
        let line = &body[start..end];
        if line.is_empty() {
            // 空行：态0 原样（571 命中零消费）。
        } else if line.len() >= 2 && &line[..2] == b"//" {
            // 态0：508 前缀判定 → 态1 → 行尾回态0（注释整行跳过）。
        } else if line[0] == b'[' {
            match line.iter().position(|&b| b == b']') {
                // 态2 `]` NUL 截断 → 态3：节名捕入 EDX（名=`[` 后至 `]` 整段）。
                Some(close) => {
                    current = Some(String::from_utf8_lossy(&line[1..close]).into_owned());
                }
                // 态2 遇行尾（无 `']'`）→ 回态0：静默吞，EDX 保持旧值。
                None => {}
            }
        } else {
            // 态4：键=起始字符至 `'='` 整段；无 `'='` → local_8=0 回态0（静默丢）。
            if let Some(eq) = line.iter().position(|&b| b == b'=') {
                let key = String::from_utf8_lossy(&line[..eq]).into_owned();
                let raw = &line[eq + 1..];
                match &current {
                    // 三重 NULL 门：节（EDX）/键/值任一 NULL 整对静默丢。
                    Some(name) if !name.is_empty() => {
                        for token in tokens_bde0(raw) {
                            // FUN_6f18bde0 逐 token 调 FUN_6f189b20(追加=0)。
                            doc.insert_value(name, &key, &token, false);
                        }
                    }
                    _ => {}
                }
            }
        }
        if stop {
            break;
        }
    }
    doc
}

/// FUN_6f18bde0 值切分逐句转录（e52b 在档伪码；与 E-0095 `split_values` 的
/// 差异=引号态判定）：引号态由 **token 首字符** 单独决定——首字符 `"` 则剥
/// 两端引号、引号内逗号不分隔、闭引号后紧随逗号则续切；非引号 token 内的
/// `"` 属值内容；行尾即 token 边界。空值（首字符即 NUL）=零 token；
/// `a,,b` 中间空 token 逐个发送；行尾逗号（`a,`）后无字符=不产生尾空 token
/// （外层 `while(cVar1)` 见 NUL 即止）；闭引号后非逗号残字（`"a"b`）=残字
/// 另起新 token。空串 token 合法（`=,` 产一个空 token；`=""` 引号空串同）。
fn tokens_bde0(value: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    let mut p = 0usize;
    while p < value.len() {
        let quoted = value[p] == b'"';
        if quoted {
            p += 1; // 开引号跳过
        }
        let start = p;
        let mut end = value.len();
        let mut next = value.len();
        let mut j = start;
        while j < value.len() {
            if quoted {
                if value[j] == b'"' {
                    // 闭引号：token 止于此（两端引号剥除）。
                    end = j;
                    j += 1;
                    if j < value.len() && value[j] == b',' {
                        j += 1; // 逗号紧随 → 跳过续切
                    }
                    next = j;
                    break;
                }
            } else if value[j] == b',' {
                // 非引号逗号=token 边界。
                end = j;
                next = j + 1;
                break;
            }
            j += 1;
        }
        out.push(String::from_utf8_lossy(&value[start..end]).into_owned());
        p = next;
    }
    out
}

/// AUGATEWAY 接收者池模型（FUN_6f2f0560 in_ECX 域已钉字段；全对象布局
/// 见 fdf::cframe::BattleNetGateways 0x28B 模型——此处只承载迭代语义所需
/// 字段，不重复落全布局）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatewayReceiver {
    /// +0x00 已装载 VER（*in_ECX；bnserver 正常尾写 VER）。
    pub ver: i64,
    /// +0x04 选中索引（in_ECX[1]；恢复门不过=-1，过=FUN_6f2b6d90 恢复值）。
    pub selected: i64,
    /// +0x0c bnserver 池头容量位（in_ECX[3]；选择恢复门 `≠0 ∧ selected<此值`）。
    pub bnserver_pool_cap: i64,
    /// 池内网关（bnserver 域 +0x08 起；槽=516B，E-0106）。
    pub gateways: Vec<Gateway>,
}

impl Default for GatewayReceiver {
    /// ctor 全零形（FUN_6f097050 族零构造口径；选中哨兵 -1 语义见各消费面，
    /// 原版初值 0——本字段只被恢复门消费，初值沿原版零）。
    fn default() -> Self {
        GatewayReceiver {
            ver: 0,
            selected: 0,
            bnserver_pool_cap: 0,
            gateways: Vec::new(),
        }
    }
}

/// FUN_6f2f0560 装载结果（接收者改动面显式化）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GatewayLoad {
    /// 零装载零释放静默返回：进门未过（bnserver VER 键缺 / `1000<VER` 不成立 /
    /// 已装载版本 ≥ VER）、realms 文档无键 1、[Server Gateways] 节缺失
    /// （首键查不到同形）——接收者不变。
    Idle,
    /// 迭代异常整池释放（勘误候选①，非保前缀）：任一轮地址空 / ZONE 查失败 /
    /// ENU 查失败 / ENU 空串 → goto LAB_6f2f07d6 → 池 base≠0 时
    /// Ordinal_403(base,".?AUGATEWAY@@",-2,0)——丢弃全部已收集网关，接收者
    /// 不变（局部池释放，模型=清空后弃置）。
    Released,
    /// 正常装载 n 个网关：bnserver 分支 VER 落接收者 +0x00；+0x04 选中写=
    /// 恢复门（in_ECX[3]≠0 ∧ in_ECX[1]<in_ECX[3]）不过 → Some(-1)，过 →
    /// None（FUN_6f2b6d90 恢复值——体未开，未决沿留，模型不写）；realms
    /// 分支两者皆 None（+0x18 池域，无版本/选中写）。
    Loaded {
        count: usize,
        ver_write: Option<i64>,
        selected_write: Option<i64>,
    },
}

/// FUN_6f2f0560 网关装载消费面（e0019-pseudo.txt 在档零桥精读）：
/// `realms=false`（bnserver）先进三门 VER 键存在 ∧ `1000 < VER`（575 atoi）
/// ∧ 接收者已装载版本 < VER；随后 n=1,2,… 键 `%d`（Ordinal_578 16B sprintf
/// 口径，无硬编码上界——数据驱动，键缺失即正常终止）查 [Server Gateways]
/// 得地址，地址名节读 ZONE（int）/ENU（串）；任一轮地址空 / ZONE 缺 / ENU 缺 /
/// ENU 空串 = 异常整池释放（[`GatewayLoad::Released`]）。
///
/// 读取接口对应：FUN_6f18afb0（键→256B 串缓冲）/FUN_6f18aff0（键→int）——
/// 模型按节名/键名直接读首值（节绑定机制在 e0019 伪码为隐藏寄存器实参，
/// 语料面按 E-0021/E-0025 校正口径）；256B 缓冲截断语义未证，语料值均短，
/// 不建模截断。
pub fn load_gateway_pool(
    pool: &mut GatewayReceiver,
    doc: &LayoutDocument,
    realms: bool,
) -> GatewayLoad {
    let mut ver = pool.ver;
    if !realms {
        // 进入门（param_2=0）：VER≠0 ∧ 1000<VER ∧ *in_ECX<VER。
        ver = match doc
            .section("Server List Version")
            .and_then(|s| s.value("VER", 0))
        {
            Some(v) => atoi(v),
            None => return GatewayLoad::Idle,
        };
        if !(1000 < ver) || !(pool.ver < ver) {
            return GatewayLoad::Idle;
        }
    }
    let list = match doc.section("Server Gateways") {
        Some(s) => s,
        None => return GatewayLoad::Idle,
    };
    let mut collected: Vec<Gateway> = Vec::new();
    let mut n: u32 = 1;
    // e0019 伪码形：首键 "1" 读成功才进 do-while（`if (iVar2 != 0) { do … }`）；
    // 首键缺失=整个装载尾（含成功尾/释放尾）跳过=零装载零释放静默返回。
    let mut address = list.value("1", 0).map(|s| s.to_string());
    let entered = address.is_some();
    while let Some(addr) = address {
        // 异常门（逐轮）：地址空 → 释放。
        if addr.is_empty() {
            return GatewayLoad::Released;
        }
        let section = match doc.section(&addr) {
            Some(s) => s,
            None => return GatewayLoad::Released, // ZONE 查失败形态
        };
        let zone = match section.value("ZONE", 0) {
            Some(z) => atoi(z),
            None => return GatewayLoad::Released,
        };
        let enu = match section.value("ENU", 0) {
            Some(e) if !e.is_empty() => e.to_string(),
            _ => return GatewayLoad::Released, // ENU 查失败或空串
        };
        // 0x81 dword 连续复制入池（zone/address/enu 三域 contiguous）。
        collected.push(Gateway {
            index: n,
            address: addr,
            zone,
            enu,
        });
        n += 1;
        address = list.value(&n.to_string(), 0).map(|s| s.to_string());
    }
    if !entered {
        return GatewayLoad::Idle;
    }
    // 正常终止尾：bnserver 写 *in_ECX=VER 与选中；realms 两写皆无。
    let (ver_write, selected_write) = if realms {
        (None, None)
    } else {
        let restore = pool.bnserver_pool_cap != 0 && pool.selected < pool.bnserver_pool_cap;
        let selected = if restore {
            // FUN_6f2b6d90 选择恢复——体未开（未决沿留），模型不写恢复值。
            None
        } else {
            Some(-1i64)
        };
        (Some(ver), selected)
    };
    if let Some(v) = ver_write {
        pool.ver = v;
    }
    if let Some(s) = selected_write {
        pool.selected = s;
    }
    let count = collected.len();
    pool.gateways = collected;
    GatewayLoad::Loaded {
        count,
        ver_write,
        selected_write,
    }
}

/// AUGATEWAY 516B 槽编码（E-0106 布局 + FUN_6f2f0560 0x81 dword 连续复制）：
/// zone=i32 LE@+0x00（[`Gateway::zone`] 为 atoi i64 口径，槽域按 i32 截断——
/// 语料 8/6/-9/-1 无损）、address UTF-8@+0x04、ENU@+0x104（256B 串槽 NUL 终止，
/// 超 255 字节截断留 NUL——槽容量口径）。
pub fn encode_gateway_slot(g: &Gateway) -> [u8; layout_anchor::GATEWAY_SLOT_SIZE] {
    let mut slot = [0u8; layout_anchor::GATEWAY_SLOT_SIZE];
    slot[layout_anchor::GATEWAY_ZONE..layout_anchor::GATEWAY_ZONE + 4]
        .copy_from_slice(&(g.zone as i32).to_le_bytes());
    let addr = g.address.as_bytes();
    let n = addr.len().min(255);
    slot[layout_anchor::GATEWAY_ADDRESS..layout_anchor::GATEWAY_ADDRESS + n]
        .copy_from_slice(&addr[..n]);
    let enu = g.enu.as_bytes();
    let n = enu.len().min(255);
    slot[layout_anchor::GATEWAY_ENU..layout_anchor::GATEWAY_ENU + n].copy_from_slice(&enu[..n]);
    slot
}

/// FUN_6f18c430 的输出缓冲对象模型（e227f 伪码 in_EDX 域）：
/// {+0 容量, +4 长度, +8 数据, +0xc 粒度}；扩容内联块逐句转录——
/// needed=长+1，容量<needed 时：粒度 0 且 needed<0x100 → 粒度=
/// lowbit(长 & needed)（逐位降特判，0 退 needed）；needed≥0x100 → 粒度域
/// 固定 0x100；needed 向上取整到粒度倍数后 FUN_6f07e480 落位。
/// 粒度域仅在 ≥0x100 路径写入（<0x100 每次局部重算——伪码原样）。
#[derive(Debug, Clone, Default)]
pub struct OutBuffer {
    capacity: usize,
    len: usize,
    data: Vec<u8>,
    gran: usize,
}

impl OutBuffer {
    pub fn new() -> Self {
        OutBuffer::default()
    }

    /// 单字节写口径扩容块（e227f 逐句；FUN_6f18c430 串追加逐字节等价展开）。
    fn ensure(&mut self) {
        let needed = self.len + 1;
        if self.capacity < needed {
            let mut gran = self.gran;
            if gran == 0 {
                if needed < 0x100 {
                    gran = needed;
                    let mut b = self.len & needed;
                    while b != 0 {
                        gran = b;
                        b = b.wrapping_sub(1) & b;
                    }
                    if gran == 0 {
                        gran = 1;
                    }
                } else {
                    self.gran = 0x100;
                    gran = 0x100;
                }
            }
            let mut target = needed;
            if target % gran != 0 {
                target += gran - target % gran;
            }
            self.capacity = target;
            self.data.resize(target, 0);
        }
    }

    /// 直写字节（0x22 引号 / 0x2c 逗号口径）。
    pub fn push_byte(&mut self, b: u8) {
        self.ensure();
        self.data[self.len] = b;
        self.len += 1;
    }

    /// FUN_6f18c430 追加原语面（逐字节 ensure 等价展开）。
    pub fn push_bytes(&mut self, s: &[u8]) {
        for &b in s {
            self.push_byte(b);
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// 粒度域（仅 ≥0x100 扩容路径后非 0——伪码原样）。
    pub fn gran(&self) -> usize {
        self.gran
    }

    pub fn written(&self) -> &[u8] {
        &self.data[..self.len]
    }
}

/// FUN_6f18c280 消费面（节内键值序列化，体 0x6f18c280..0x6f18c421）：键名经
/// `"%s="`@0x6f964a04（唯一引用站 0x6f18c28a）落 `键=` 前缀；沿值序列每值
/// 两端直写 0x22='"'、值间直写 0x2c=','——多值输出 `"v1","v2"`。
///
/// 行尾由调用层显式给定：值行行尾格式归顶层 FUN_6f189740（未决②沿留，
/// e227f 伪码尾部 FUN_6f18c430 追加内容未钉——`serialize_layout` 以参数
/// 显式化该未决，不猜默认）。e227f 伪码 Ordinal_569 空判分支（空值是否免
/// 引号）语义未钉——模型按格式定案全值加引号（语料零空值样本）。
pub fn serialize_key_line(key: &str, values: &[&str]) -> Vec<u8> {
    let mut buf = OutBuffer::new();
    buf.push_bytes(key.as_bytes());
    buf.push_byte(b'=');
    for (i, v) in values.iter().enumerate() {
        if i > 0 {
            buf.push_byte(0x2c);
        }
        buf.push_byte(0x22);
        buf.push_bytes(v.as_bytes());
        buf.push_byte(0x22);
    }
    buf.written().to_vec()
}

/// FUN_6f18c4e0 消费面（全桶遍历器，唯一 caller=FUN_6f189740 顶层——体未开
/// 未决②）：逐节 节头 `[名]\n`（`"[%s]\n"`@0x6f964a08 格式定案串证）+ 节内
/// 键行（[`serialize_key_line`]）+ `value_line_terminator`。
///
/// 遍历序=插入序：原版桶遍历序依赖 Ordinal_590 哈希（Storm 域沿留），模型
/// 不冒充桶序等价（循 E-0095 存储视图同一口径）。`value_line_terminator`
/// 即未决②（值行行尾格式待顶层定；候选串证 `"\n"`=[%s]\n 同款、
/// `"\r\n"`@0x6f9649fc=分隔集 SET 同址）的显式参数化。落盘原语/触发时机
/// （CreateFileA 写侧/ FUN_6f189740 体）沿留未决②——本函数只组装内存缓冲，
/// 不实现 IO。
pub fn serialize_layout(doc: &LayoutDocument, value_line_terminator: &str) -> Vec<u8> {
    let mut buf = OutBuffer::new();
    for section in doc.sections() {
        buf.push_byte(b'[');
        buf.push_bytes(section.name.as_bytes());
        buf.push_byte(b']');
        buf.push_byte(b'\n');
        for key in section.keys() {
            let values = key.values();
            buf.push_bytes(&serialize_key_line(&key.name, &values));
            buf.push_bytes(value_line_terminator.as_bytes());
        }
    }
    buf.written().to_vec()
}

/// FUN_6f156cc0 实参常量（e227b 逐句）：CreateFileA 包装 FUN_6f1564f0
/// 访问=3（GENERIC_READ|WRITE）、共享=3（FILE_SHARE_READ|WRITE）、
/// 处置=3（OPEN_EXISTING）、标志=0x8000000（FILE_FLAG_NO_BUFFERING）。
pub const FILE_TIME_READER_ACCESS: u32 = 3;
pub const FILE_TIME_READER_SHARE: u32 = 3;
pub const FILE_TIME_READER_DISPOSITION: u32 = 3;
pub const FILE_TIME_READER_FLAGS: u32 = 0x0800_0000;
/// 第 5 实参 0x3f3f3f3f（"????"）未被体消费（Ghidra 多恢复一参或调用方压栈
/// 残余——如实登记，不参与语义）。
pub const FILE_TIME_READER_EXTRA_ARG: u32 = 0x3f3f_3f3f;

/// FUN_6f1564f0 三重门消费面：名非空 ∧ 访问≠0 ∧ 处置−1<5（无符号判定=
/// 处置 ∈ 1..=5；0 与 ≥6 拒），否则返 -1（INVALID_HANDLE_VALUE 口径）。
pub fn create_file_a_gate(name: &str, access: u32, disposition: u32) -> bool {
    !name.is_empty() && access != 0 && disposition.wrapping_sub(1) < 5
}

/// GetFileTime 出参槽：Null=调用方传 NULL（null-guard 不触碰不回填）；
/// Value=槽内容（FUN_6f156cc0 先 null-guard 清零，成功后被 GetFileTime 回填）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileTimeSlot {
    Null,
    Value(u64),
}

/// FUN_6f156ca0 GetFileTime 包装后端面（FUN_6f156cc0 消费链）：
/// [`read_file_timestamp`] 以此注入 Win32 三原语（真 Win32 绑定需 windows-sys
/// Win32_Storage 门——本刀不改依赖清单，模型侧只承载调用序与实参常量）。
pub trait FileTimeOps {
    /// FUN_6f1564f0 CreateFileA 包装（含 [`create_file_a_gate`] 三重门，
    /// 失败返 -1）；实现方须以 [`FILE_TIME_READER_*`] 常量核对实参。
    fn create_file(&self, name: &str, access: u32, share: u32, disposition: u32, flags: u32)
        -> i32;
    /// FUN_6f156ca0 GetFileTime 包装（ECX=句柄；创建/访问/写三 FILETIME 出参；
    /// None=BOOL FALSE）。
    fn get_file_time(&self, handle: i32) -> Option<[u64; 3]>;
    /// FUN_6f156400 CloseHandle。
    fn close_handle(&self, handle: i32);
}

/// FUN_6f156cc0 文件时间戳读取器消费面（E-0180 未决③闭合，勘误候选⑤：
/// 非文件映射/大分配）：出参槽 null-guard 清零（Null 槽不触碰）→
/// CreateFileA(OPEN_EXISTING) 失败返 0（FALSE，句柄=-1）→ GetFileTime →
/// CloseHandle → 返回 GetFileTime 的 BOOL。
///
/// 消费方（callers 全集 e227b）：0x6f04a9d0=FileCache\*.pre 对账回调
/// （E-0180 事实⑥——时间戳来源闭合）；0x6f7ae650=BattleNetChat 升级档管理
/// （注册表 LastUpgradeFile 读改 + FileRequestParamUpgrade 新档写时间）。
pub fn read_file_timestamp(ops: &dyn FileTimeOps, name: &str, out: &mut [FileTimeSlot; 3]) -> bool {
    // 出参槽 null-guard 清零（e227b：三槽逐一判空清零）。
    for slot in out.iter_mut() {
        if let FileTimeSlot::Value(v) = slot {
            *v = 0;
        }
    }
    let handle = ops.create_file(
        name,
        FILE_TIME_READER_ACCESS,
        FILE_TIME_READER_SHARE,
        FILE_TIME_READER_DISPOSITION,
        FILE_TIME_READER_FLAGS,
    );
    if handle == -1 {
        return false;
    }
    let ok = match ops.get_file_time(handle) {
        Some(times) => {
            for (slot, t) in out.iter_mut().zip(times) {
                if let FileTimeSlot::Value(v) = slot {
                    *v = t;
                }
            }
            true
        }
        None => false,
    };
    ops.close_handle(handle);
    ok
}
