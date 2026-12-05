//! 维护费：阈值表／档位／文案查表链（E-0333 ③／落码契约 H3；HUD-W 纯消费
//! 写码，2026-12-05）。
//!
//! - 阈值表 `FUN_6f02ac00(idx)`：idx≥10 ⇒ 0 且不触发表装填；十元缓存
//!   `[0x6fb59310]`（首元＝哨兵 −1，复位 `FUN_6f02b330` 写 −1）；装填＝两源
//!   按例合成——源 A 含键则整体取 A，否则取 B，逐下标越界补 0；两源皆缺
//!   取缺省表 `0x6f951e40` 的行（行选择子 1 ⇒ 行 1，其余 ⇒ 行 0）。
//! - 档位 `FUN_6f3beb90(资源条)`：食物占用对阈值表逐档比较。
//! - 文案 `FUN_6f3bec10(资源条, 档, 缓冲, 容量)`：跳转表四项（档 0／1 同指）
//!   ＋回退链＋观察者路。
//!
//! **键名面（E-0333 原未决⑥；增补契约 C2 取证，HUD-W2 已接入）**：本模块
//! 零键名字符串，只落阈值表／档位计算与「选了哪一路」的枚举输出
//! （[`TextKey`]／[`TextPlan`]）；键名映射＝[`super::tooltip_keys`]（四键构造
//! `UPKEEP_NONE/LOW/HIGH/HIGH%d` 与查表体 `FUN_6f090b00` 的 A／B 两张串表——
//! 与阈值表两源 A／B 不是同一对象）；引擎形单轮文案面＝
//! [`super::tooltip::tier_text`]（本模块 `text_plan`+`render_plan` 两段式与
//! 其文本逐值一致，套件对拍）。
//!
//! **有意口径**：契约句「档＝1＋`#{T[i] ≤ used}`」在等值边界与 hudres-emu §4
//! 冲突（地图表 [10000×8]、占用 10000 ⇒ 档 1；「≤」给 9）——按摘要向量取
//! 循环式：`T[i] ≥ used ⇒ i+1`，零阈早停。
//!
//! 验收＝`tests/battle_hud_e0333.rs`（hudres-emu §3–§5）。

use super::read_chain;

/// 阈值项读体 `FUN_6f02ac00`。
pub const TABLE_VA: u32 = 0x6f02_ac00;
/// 档位体 `FUN_6f3beb90`。
pub const TIER_VA: u32 = 0x6f3b_eb90;
/// 文案体 `FUN_6f3bec10` 与其跳转表。
pub const TEXT_VA: u32 = 0x6f3b_ec10;
/// 文案体跳转表（四项：0／1 同指、2、3）。
pub const TEXT_JUMP_TABLE_VA: u32 = 0x6f3b_eda4;
/// 观察者路名字截断调用站（call 0x6f2a2540）。
pub const NAME_TRUNC_CALL_VA: u32 = 0x6f3b_eca3;
/// 观察者路空名占位（单空格串）。
pub const OBSERVER_SPACE_VA: u32 = 0x6f96_5c00;
/// 缺省表（2 行 × 10 int）。
pub const DEFAULT_TABLE_VA: u32 = 0x6f95_1e40;
/// 缺省表行选择子（写方 `FUN_6f029470`；上游＝回放检测＋源序号，E-0333 增补
/// Q-C 已证、本窗未转录——显式输入）。
pub const ROW_SELECTOR_VA: u32 = 0x6fb5_92f0;
/// 十元缓存首元（哨兵）。
pub const CACHE_VA: u32 = 0x6fb5_9310;
/// 缓存复位体（写 −1）。
pub const CACHE_RESET_VA: u32 = 0x6f02_b330;

/// 缺省表 `0x6f951e40`（hudres-emu §3 头行；Game.dll 字节门）。
pub const DEFAULT_TABLE: [[i32; 10]; 2] = [
    [
        40, 70, 10000, 10000, 10000, 10000, 10000, 10000, 10000, 10000,
    ],
    [
        50, 80, 10000, 10000, 10000, 10000, 10000, 10000, 10000, 10000,
    ],
];
/// 缓存哨兵（像内初值；首元）。
pub const SENTINEL: i32 = -1;

/// 两源（注册表 A、B）：各为「含键⇒列表」或「不含键」。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sources<'a> {
    /// 源 A。
    pub first: Option<&'a [i32]>,
    /// 源 B。
    pub second: Option<&'a [i32]>,
}

impl<'a> Sources<'a> {
    /// 两源皆不含键。
    pub const EMPTY: Sources<'a> = Sources {
        first: None,
        second: None,
    };

    /// 生效源（A 含键整体取 A，否则取 B）。
    pub const fn list(&self) -> Option<&'a [i32]> {
        match self.first {
            Some(list) => Some(list),
            None => self.second,
        }
    }
}

/// 行选择子→缺省表行（1 ⇒ 行 1，其余 ⇒ 行 0）。
pub const fn default_row(row_selector: i32) -> usize {
    (row_selector == 1) as usize
}

/// 表装填（十元）：源在 ⇒ 逐下标取值、越界补 0；否则缺省表行。
pub fn fill_table(row_selector: i32, sources: Sources) -> [i32; 10] {
    match sources.list() {
        Some(list) => {
            let mut table = [0; 10];
            for (slot, want) in table.iter_mut().zip(list.iter()) {
                *slot = *want;
            }
            table
        }
        None => DEFAULT_TABLE[default_row(row_selector)],
    }
}

/// 十元缓存（首元＝哨兵）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableCache {
    /// 十元表（未装填时全 −1）。
    pub table: [i32; 10],
}

impl TableCache {
    /// 哨兵态。
    pub const fn new() -> Self {
        Self {
            table: [SENTINEL; 10],
        }
    }

    /// 缓存复位体 `FUN_6f02b330`（写 −1）。
    pub fn reset(&mut self) {
        self.table = [SENTINEL; 10];
    }

    /// 已装填（`cmp dword ptr [0x6fb59310], -1`：首元非 −1）。
    pub const fn is_filled(&self) -> bool {
        self.table[0] != SENTINEL
    }

    /// 装填（已装填则不动）。
    pub fn fill(&mut self, row_selector: i32, sources: Sources) {
        if !self.is_filled() {
            self.table = fill_table(row_selector, sources);
        }
    }

    /// 阈值项读体 `FUN_6f02ac00(idx)`：idx≥10（或负）⇒ 0 且不触发表装填；
    /// 否则首读装填后取表项。
    pub fn threshold(&mut self, idx: i32, row_selector: i32, sources: Sources) -> i32 {
        if !(0..10).contains(&idx) {
            return 0;
        }
        self.fill(row_selector, sources);
        self.table[idx as usize]
    }
}

impl Default for TableCache {
    fn default() -> Self {
        Self::new()
    }
}

/// 档位 `FUN_6f3beb90`：食物占用对阈值表逐档比较——首阈 0 ⇒ 档 1；否则
/// 首个 `T[i] ≥ used` 处得 `i+1`，途中零阈早停（`i+1`）；i≥10 恒 0。
pub fn tier(table: &[i32; 10], used: i32) -> i32 {
    let value = |i: usize| table.get(i).copied().unwrap_or(0);
    let mut i = 0;
    if value(0) == 0 {
        return 1;
    }
    loop {
        if value(i) >= used {
            return i as i32 + 1;
        }
        i += 1;
        if value(i) == 0 {
            return i as i32 + 1;
        }
    }
}

/// 读数站档位：门（本机容器 OBSERVER 格）选容器后读食物占用再比表。
/// 门格缺席、或门≠0 而观察槽容器缺席＝结构化缺席（`None`）。
pub fn station_tier(
    cells: &dyn Fn(i32) -> Option<i32>,
    observed: Option<&dyn Fn(i32) -> Option<i32>>,
    table: &mut TableCache,
    row_selector: i32,
    sources: Sources,
) -> Option<i32> {
    let gate = cells(read_chain::PS_OBSERVER)?;
    let used = if gate != 0 {
        observed?(read_chain::PS_FOOD_USED)?
    } else {
        cells(read_chain::PS_FOOD_USED)?
    };
    table.threshold(0, row_selector, sources);
    Some(tier(&table.table, used))
}

/// 文案查表链的键位（**枚举——键名串不入本模块**；键名取证＝E-0333 增补
/// 契约 C2，本窗未接入）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TextKey {
    /// 第一键（档 0／1）。
    None,
    /// 第二键（档 2）。
    Low,
    /// 第三键（档 3；档 >3 的回退文本源）。
    High,
    /// 第四键族：第三键名后缀十进制 n（档 n+2；n＝档−2）。
    HighN(u32),
}

/// 文案查表链的「选了哪一路」。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextPlan {
    /// 取该键文本（缺键 ⇒ 空串）。
    Text(TextKey),
    /// 第三键文本＋空格＋十进制 n（第四键族缺键时的回退）。
    HighTextThenNumber(u32),
    /// 观察者路：观察槽玩家名（空名 ⇒ 单空格）截断到容量 −1 字节。
    ObserverName,
}

/// 档≤3 的键位（跳转表 `0x6f3beda4`：项 0／1 同指）。
pub const fn text_key(tier: i32) -> TextKey {
    match tier {
        2 => TextKey::Low,
        3 => TextKey::High,
        _ => TextKey::None,
    }
}

/// 文案分支选择：观察者门≠0 ⇒ 观察者路（先于档位分支）；档≤3 ⇒ 该档键位；
/// 档 >3 ⇒ 第四键族命中取之，否则第三键文本＋空格＋(档−2)。
/// `has`＝查表闭包（键名映射由调用方接入——本模块零键名串）。
pub fn text_plan(tier: i32, observer: bool, has: impl Fn(TextKey) -> bool) -> TextPlan {
    if observer {
        return TextPlan::ObserverName;
    }
    if tier <= 3 {
        return TextPlan::Text(text_key(tier));
    }
    let n = (tier - 2) as u32;
    if has(TextKey::HighN(n)) {
        TextPlan::Text(TextKey::HighN(n))
    } else {
        TextPlan::HighTextThenNumber(n)
    }
}

/// 观察者路文本：空名 ⇒ 单空格；否则名的前 `size−1` 字节（按字节截断；
/// 非 ASCII 尾字节以替换符呈现——原版按字节拷贝，建模集为 ASCII 名）。
pub fn observer_name_text(name: &str, size: usize) -> String {
    if name.is_empty() {
        return " ".to_string();
    }
    let keep = name.len().min(size.saturating_sub(1));
    String::from_utf8_lossy(&name.as_bytes()[..keep]).into_owned()
}

/// 计划→文本（`lookup`＝键位→文本的查表闭包；观察者路取观察槽名）。
pub fn render_plan(
    plan: TextPlan,
    lookup: &dyn Fn(TextKey) -> Option<String>,
    observer_name: &str,
    size: usize,
) -> String {
    match plan {
        TextPlan::Text(key) => lookup(key).unwrap_or_default(),
        TextPlan::HighTextThenNumber(n) => {
            format!("{} {n}", lookup(TextKey::High).unwrap_or_default())
        }
        TextPlan::ObserverName => observer_name_text(observer_name, size),
    }
}
