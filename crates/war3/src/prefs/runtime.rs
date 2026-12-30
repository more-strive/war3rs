//! 运行时缓存与注册表后端：RuntimePreferences（装载/保存/selector_ids）+RegistryStore trait+RuntimeError。
use super::*;

/// 注册表后端（hive 与根前缀由真后端按 E-0038/E-0218 承载）。
///
/// 键为 `"Warcraft III" + 子键名`（E-0032 `Ordinal_501`/`Ordinal_503` 构造形状），
/// 值名为表项名称。整型宽度按注册表 DWORD（32 位）。
pub trait RegistryStore {
    /// 读 DWORD（`Ordinal_423` 形状）；值不存在或读取失败返回 `None`。
    fn read_int(&mut self, key: &str, value: &str) -> Option<i32>;
    /// 读字符串（`Ordinal_422` 形状，容量 `0x1000`）；失败返回 `None`。
    fn read_text(&mut self, key: &str, value: &str) -> Option<String>;
    /// 写 DWORD（`Ordinal_426` 形状）。
    fn write_int(&mut self, key: &str, value: &str, data: i32) -> bool;
    /// 写字符串（`Ordinal_425` 形状）。
    fn write_text(&mut self, key: &str, value: &str, data: &str) -> bool;
}

/// 数值直读探测的安全边界；不推断原版越界或型 1 返回值。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistryProbeError {
    /// 表域之外，不访问注册表。
    InvalidId(u32),
    /// 型 1 的返回值仍沿留（E-0184 事实⑤）。
    UnsupportedText(u32),
}

/// 数值注册表直读探测（E-0161 面② `FUN_6f023cc0` 型 0 分支）。
///
/// 用编入表构键后调用 `Ordinal_423` 形后端，只返回读取是否成功。
/// DWORD 为 0 也算成功；不取默认、不触及运行时缓存、不写注册表。
/// 字符串型与表域外输入显式拒绝，原版该两面的返回语义不在本契约内。
pub fn probe_registry_int<S: RegistryStore>(
    store: &mut S,
    id: u32,
) -> Result<bool, RegistryProbeError> {
    let entry = static_entry(id).ok_or(RegistryProbeError::InvalidId(id))?;
    if entry.kind != ValueKind::Int {
        return Err(RegistryProbeError::UnsupportedText(id));
    }
    Ok(store.read_int(&entry.registry_key(), entry.name).is_some())
}

/// 运行时装载/保存的失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeError {
    /// 形参 > `0x50`：E-0032 写侧未见上界校验，行为未取证，不猜。
    UnsupportedSelector(u32),
}

/// 偏好运行时缓存（接口级行为，非桶布局等价）。
///
/// E-0032：数值与字符串是两套独立缓存，写入函数只按 id 域校验、不看值类型；
/// 读未命中时数值项取 `atol(默认值)`、字符串项取默认值串（**不查注册表**），
/// 并立即回存。注册表只经 [`RuntimePreferences::load_from_registry`] 进入缓存；
/// [`probe_registry_int`] 仅探测后端读取状态，独立于缓存。
#[derive(Debug, Default)]
pub struct RuntimePreferences {
    pub(crate) ints: HashMap<u32, i32>,
    pub(crate) texts: HashMap<u32, String>,
}

impl RuntimePreferences {
    /// 空缓存（原始构造后、首次读取前）。
    pub fn new() -> Self {
        Self::default()
    }

    /// 读整型（`FUN_6f023ed0`）：越界返回 0；未命中以 `atol(默认值)` 回存。
    pub fn read_int(&mut self, id: u32) -> i32 {
        if id > MAX_ID {
            return 0;
        }
        if let Some(&value) = self.ints.get(&id) {
            return value;
        }
        let value = ENTRY_DATA[id as usize].default_int() as i32;
        self.ints.insert(id, value);
        value
    }

    /// 读字符串（`FUN_6f023e60`）：越界返回 `None`；未命中取默认值串并回存。
    ///
    /// 未命中路径**不查注册表**（E-0032：字符串型注册表装载只在装载入口）。
    pub fn read_text(&mut self, id: u32) -> Option<String> {
        if id > MAX_ID {
            return None;
        }
        if let Some(text) = self.texts.get(&id) {
            return Some(text.clone());
        }
        let text = ENTRY_DATA[id as usize].default_text().to_string();
        self.texts.insert(id, text.clone());
        Some(text)
    }

    /// 写整型缓存（`FUN_6f025a70`）：越界返回 false；不校验值类型。
    pub fn write_int(&mut self, id: u32, value: i32) -> bool {
        if id > MAX_ID {
            return false;
        }
        self.ints.insert(id, value);
        true
    }

    /// 写字符串缓存（`FUN_6f025930`）：越界或 `None` 源返回 false。
    pub fn write_text(&mut self, id: u32, value: Option<&str>) -> bool {
        let Some(value) = value else {
            return false;
        };
        if id > MAX_ID {
            return false;
        }
        self.texts.insert(id, value.to_string());
        true
    }

    /// 已缓存的整型值（测试/诊断用；`None` = 尚未命中）。
    pub fn cached_int(&self, id: u32) -> Option<i32> {
        self.ints.get(&id).copied()
    }

    /// 已缓存的字符串值（测试/诊断用）。
    pub fn cached_text(&self, id: u32) -> Option<&str> {
        self.texts.get(&id).map(String::as_str)
    }

    /// 注册表装载（`FUN_6f024bf0`）：按值类型读对应注册表值，成功才回存。
    ///
    /// `0x4f` 无操作、`0x50` 全量、其余单 id；> `0x50` 返回错误（E-0032 留开）。
    /// 读取失败不回存，保持缓存原状——默认值只在读缓存时物化。
    pub fn load_from_registry<S: RegistryStore>(
        &mut self,
        store: &mut S,
        selector: Selector,
    ) -> Result<(), RuntimeError> {
        for id in selector_ids(selector)? {
            let entry = &ENTRY_DATA[id as usize];
            let key = entry.registry_key();
            match entry.kind {
                ValueKind::Int => {
                    if let Some(value) = store.read_int(&key, entry.name) {
                        self.ints.insert(id, value);
                    }
                }
                ValueKind::Text => {
                    if let Some(text) = store.read_text(&key, entry.name) {
                        self.texts.insert(id, text);
                    }
                }
            }
        }
        Ok(())
    }

    /// 注册表保存（`FUN_6f025550`）：先读缓存（未命中即物化默认值）再写。
    ///
    /// 原始写侧不消费写入返回值，本实现同样只返回选择器错误。
    pub fn save_to_registry<S: RegistryStore>(
        &mut self,
        store: &mut S,
        selector: Selector,
    ) -> Result<(), RuntimeError> {
        for id in selector_ids(selector)? {
            let entry = &ENTRY_DATA[id as usize];
            let key = entry.registry_key();
            match entry.kind {
                ValueKind::Int => {
                    let value = self.read_int(id);
                    let _ = store.write_int(&key, entry.name, value);
                }
                ValueKind::Text => {
                    let Some(text) = self.read_text(id) else {
                        continue;
                    };
                    let _ = store.write_text(&key, entry.name, &text);
                }
            }
        }
        Ok(())
    }
}

/// 选择器 → id 序列；`> 0x50` 为未取证形参，显式报错。
fn selector_ids(selector: Selector) -> Result<Vec<u32>, RuntimeError> {
    match selector {
        Selector::None => Ok(Vec::new()),
        Selector::All => Ok((0..=MAX_ID).collect()),
        Selector::One(id) => Ok(vec![id]),
        Selector::OutOfRange(param) => Err(RuntimeError::UnsupportedSelector(param)),
    }
}
