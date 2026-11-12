//! [`super::RegistryStore`] 的 Win32 真后端（`win32` feature 门内；定位刀
//! E-0218 消费面落地，门内编译即验收）。
//!
//! 证据：E-0038（Storm 注册表配置面）——
//! - 读助手 `0x35e20` flags=0 形：HKCU `0x80000001` 优先、读失败回落 HKLM
//!   `0x80000002`（默认错误 `0x3f3`）。Game.dll 全部 `#423` 调用常量 flags=0，
//!   该形即偏好/安装根读面的缺省序；
//! - 根前缀 `Software\Blizzard Entertainment\`（`0x15043e7c`，flags bit1=0；
//!   bit4=键全路径不拼前缀——prefs 键恒为相对形，不走该位）；
//! - 开键 samDesired `0x20019`（storm registry 收口注记）；写助手 `0x35fd0`
//!   `RegCreateKeyExA` samDesired `0x20006`（边界：绑定在 windows-sys
//!   `Win32_Security` feature 门后，写侧暂落 `RegCreateKeyA` 等价面，见
//!   [`write_hkcu`] 注）；
//! - `#423` 读形状：REG_SZ→strtoul、REG_DWORD 原样；`#422` 读串容量 `0x1000`；
//!   `#425` 写串形状 strlen+1、type 1（REG_SZ）；`#426` 写 DWORD type 4。
//!
//! hive 序/前缀常量复用 [`crate::loader::installroot`] 的 E-0038 形状模型
//! （单一事实源）；Mock 侧对同一模型的断言见 tests/installroot_e0218.rs。
//!
//! 张力沿留（不裁决）：E-0037 壳 `#425` 第三实参 `0x4` 与 E-0038 位表
//! bit2=HKLM 优先未逐参互证（P4_PACK_RESEARCH R2）——本后端读侧按读助手默认形
//! HKCU→HKLM、写侧按 flags=0 默认形落 HKCU（bit2 未置），标注为设计推断档。
//!
//! 不猜实现的面：读值类型非 REG_SZ/REG_DWORD → `None`（`#423` 双路之外未证）；
//! `ERROR_MORE_DATA`（缓冲不足）→ `None` 不静默截断（截断面未证）。

use crate::loader::installroot::{full_registry_key, Hive, HIVE_READ_ORDER};

use super::{atol, RegistryStore};

use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyA, RegOpenKeyExA, RegQueryValueExA, RegSetValueExA, HKEY, REG_DWORD,
    REG_SZ,
};

/// 读串缓冲容量（E-0038 `#422` 形状 `0x1000`）。
const READ_BUF_CAP: usize = 0x1000;
/// 开键 samDesired（E-0038 开键实参 `0x20019`）。
const SAM_OPEN_READ: u32 = 0x2_0019;

/// Win32 注册表后端（无状态；hive/前缀承载见模块注）。
#[derive(Debug, Default, Clone, Copy)]
pub struct Win32Registry;

impl Win32Registry {
    pub fn new() -> Self {
        Self
    }
}

/// NUL 结尾字节串（注册表 ANSI 面）。
fn cstr(s: &str) -> Vec<u8> {
    let mut v = Vec::with_capacity(s.len() + 1);
    v.extend_from_slice(s.as_bytes());
    v.push(0);
    v
}

fn raw_hive(hive: Hive) -> HKEY {
    match hive {
        Hive::Hkcu => windows_sys::Win32::System::Registry::HKEY_CURRENT_USER,
        Hive::Hklm => windows_sys::Win32::System::Registry::HKEY_LOCAL_MACHINE,
    }
}

/// 打开 hive 下的完整键（前缀拼接＝[`full_registry_key`]）。
unsafe fn open_key(hive: Hive, key: &str) -> Option<HKEY> {
    let full = cstr(&full_registry_key(key));
    let mut h: HKEY = core::ptr::null_mut();
    let rc = RegOpenKeyExA(raw_hive(hive), full.as_ptr(), 0, SAM_OPEN_READ, &mut h);
    if rc == 0 {
        Some(h)
    } else {
        None
    }
}

/// 单键原始读（`RegQueryValueExA`）：返回 (值类型, 数据)。开键/查询任一失败＝
/// `None`（＝读失败，驱动 hive 回落）。
unsafe fn query_raw(hive: Hive, key: &str, value: &str) -> Option<(u32, Vec<u8>)> {
    let h = open_key(hive, key)?;
    let name = cstr(value);
    let mut buf = [0u8; READ_BUF_CAP];
    let mut cb = buf.len() as u32;
    let mut ty: u32 = 0;
    let rc = RegQueryValueExA(
        h,
        name.as_ptr(),
        core::ptr::null(),
        &mut ty,
        buf.as_mut_ptr(),
        &mut cb,
    );
    RegCloseKey(h);
    if rc == 0 {
        Some((ty, buf[..cb as usize].to_vec()))
    } else {
        None // 含 ERROR_MORE_DATA：缓冲不足不静默截断（截断面未证）。
    }
}

/// 按 [`HIVE_READ_ORDER`] 走线读原始值（E-0038 `0x35e20` flags=0 形；走线模型
/// 纯形见 [`crate::loader::installroot::hive_walk`]——后端按同序循环实现）。
fn query_walk_hives(key: &str, value: &str) -> Option<(u32, Vec<u8>)> {
    for hive in HIVE_READ_ORDER {
        if let Some(hit) = unsafe { query_raw(hive, key, value) } {
            return Some(hit);
        }
    }
    None
}

/// 写值到 HKCU（flags=0 默认形：bit2 未置→HKCU；R2 张力注见模块注）。
/// 建键 `RegCreateKeyA`（键不存在即建）+ `RegSetValueExA`。
///
/// 边界：E-0038 写助手 `0x35fd0` 走 `RegCreateKeyExA` 且 samDesired 实参
/// `0x20006`——该绑定在 windows-sys 0.59 的 `Win32_Security` feature 门后，
/// 而 Cargo.toml 的 windows-sys feature 集（含 `Win32_System_Registry`）由
/// 预铺提交钉定、本刀勿改。写侧落 `RegCreateKeyA`（开或建等价面，
/// `REG_OPTION_NON_VOLATILE` 缺省），samDesired `0x20006` 实参语义**登记为
/// 边界未决**，feature 补铺后换回 ExA 形。
fn write_hkcu(key: &str, value: &str, ty: u32, data: &[u8]) -> bool {
    unsafe {
        let full = cstr(&full_registry_key(key));
        let mut h: HKEY = core::ptr::null_mut();
        let rc = RegCreateKeyA(raw_hive(Hive::Hkcu), full.as_ptr(), &mut h);
        if rc != 0 {
            return false;
        }
        let name = cstr(value);
        let rc = RegSetValueExA(h, name.as_ptr(), 0, ty, data.as_ptr(), data.len() as u32);
        RegCloseKey(h);
        rc == 0
    }
}

/// REG_SZ 数据 → 串（首个 NUL 截断；ANSI 面，丢失式解码）。
fn reg_sz_to_string(data: &[u8]) -> String {
    let end = data.iter().position(|&b| b == 0).unwrap_or(data.len());
    String::from_utf8_lossy(&data[..end]).into_owned()
}

impl RegistryStore for Win32Registry {
    /// 读 DWORD（`Ordinal_423` 形状）：REG_DWORD 原样；REG_SZ 走数值解析
    /// （原版 strtoul；此处复用 prefs::atol〔E-0005 模型〕——负串边角语义差异
    /// 登记为未决）；其余类型未证 → `None`。
    fn read_int(&mut self, key: &str, value: &str) -> Option<i32> {
        let (ty, data) = query_walk_hives(key, value)?;
        match ty {
            REG_DWORD if data.len() >= 4 => {
                Some(i32::from_le_bytes([data[0], data[1], data[2], data[3]]))
            }
            REG_SZ => Some(atol(&reg_sz_to_string(&data)) as i32),
            _ => None,
        }
    }

    /// 读字符串（`Ordinal_422` 形状，容量 `0x1000`）：REG_SZ → 串；其余未证 →
    /// `None`。
    fn read_text(&mut self, key: &str, value: &str) -> Option<String> {
        let (ty, data) = query_walk_hives(key, value)?;
        if ty == REG_SZ {
            Some(reg_sz_to_string(&data))
        } else {
            None
        }
    }

    /// 写 DWORD（`Ordinal_426` 形状：type 4、size 4）。
    fn write_int(&mut self, key: &str, value: &str, data: i32) -> bool {
        write_hkcu(key, value, REG_DWORD, &data.to_le_bytes())
    }

    /// 写字符串（`Ordinal_425` 形状：strlen+1、type 1）。
    fn write_text(&mut self, key: &str, value: &str, data: &str) -> bool {
        let mut bytes = data.as_bytes().to_vec();
        bytes.push(0); // strlen+1
        write_hkcu(key, value, REG_SZ, &bytes)
    }
}
