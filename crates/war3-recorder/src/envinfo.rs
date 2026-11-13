//! 环境清单（K2 标定期执行包 §1 产物行：「每跑 bundle 附环境清单
//! （GPU/驱动/OS/刷新率/DPI）」）。
//!
//! 采集纪律：全部走系统 API/注册表**机械**读取（公开 SDK 面），取不到的
//! 字段=null（留空不猜，不编造缺省值）；读取失败不中止捕获会话。
//! headless 可测部分=纯函数（FILETIME↔epoch 换算、u16 NUL 串解码、
//! 主显示刷新率选择规则），设备/注册表读取面真机核验。

#![cfg(windows)]

use windows::core::{Interface, PCWSTR};
use windows::Win32::Foundation::FILETIME;
use windows::Win32::Graphics::Direct3D11::ID3D11Device;
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIAdapter1, IDXGIFactory1, DXGI_ADAPTER_DESC1, DXGI_ERROR_NOT_FOUND,
};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayDevicesW, EnumDisplaySettingsW, DEVMODEW, DISPLAY_DEVICEW,
    DISPLAY_DEVICE_ATTACHED_TO_DESKTOP, DISPLAY_DEVICE_PRIMARY_DEVICE, ENUM_CURRENT_SETTINGS,
};
use windows::Win32::System::Registry::{
    RegGetValueW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RRF_RT_REG_SZ,
};
use windows::Win32::UI::HiDpi::GetDpiForSystem;

use war3::harness::{json_object, JsonValue};

/// FILETIME（1601-01-01 起 100ns 计数）与 UNIX epoch 的偏移秒数
/// （公开换算常数：11_644_473_600 s）。
const FILETIME_EPOCH_OFFSET_100NS: u64 = 11_644_473_600 * 10_000_000;

/// FILETIME 64 位计数 → UNIX epoch 微秒（1601 纪元早于 1970 纪元的输入
/// 钳为 0——会话时钟只出现在当代，不出现负 epoch）。
pub fn filetime_to_epoch_us(ft: u64) -> u64 {
    if ft <= FILETIME_EPOCH_OFFSET_100NS {
        0
    } else {
        (ft - FILETIME_EPOCH_OFFSET_100NS) / 10
    }
}

/// `GetSystemTimePreciseAsFileTime` 当前时刻的 UNIX epoch 微秒。
pub fn now_epoch_us() -> Result<u64, String> {
    let ft = unsafe { windows::Win32::System::SystemInformation::GetSystemTimePreciseAsFileTime() };
    Ok(filetime_to_epoch_us(filetime64(&ft)))
}

fn filetime64(ft: &FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
}

/// UTF-16 NUL 结尾定长缓冲（DXGI/DISPLAY_DEVICE 描述串）→ String
/// （首 NUL 截断；无 NUL 取全缓冲）。
pub fn u16_nul_string(ws: &[u16]) -> String {
    let len = ws.iter().position(|&c| c == 0).unwrap_or(ws.len());
    String::from_utf16_lossy(&ws[..len])
}

/// 环境清单总入口：子项各自独立采集，单项失败=null，绝不中止调用方。
pub fn gather() -> JsonValue {
    let dpi = unsafe { GetDpiForSystem() };
    // dpi_registry=登录用户会话 DPI（HKCU WindowMetrics AppliedDPI；进程
    // 上下文无关）；dpi_system=本进程 GetDpiForSystem 原样返回（recorder
    // 未声明 DPI 感知时被虚拟化为 96——两者并记，消费方按需取用）。
    let dpi_registry = reg_dword_at(
        HKEY_CURRENT_USER,
        "Control Panel\\Desktop\\WindowMetrics",
        "AppliedDPI",
    );
    json_object(vec![
        ("gpu", gather_gpus()),
        ("os", gather_os()),
        ("displays", gather_displays()),
        ("dpi_system", JsonValue::Int(dpi as i128)),
        (
            "dpi_registry",
            match dpi_registry {
                Some(v) => JsonValue::Int(v as i128),
                None => JsonValue::Null,
            },
        ),
    ])
}

/// GPU 适配器清单（全部枚举，非只适配器 0）：描述串/厂商/设备 ID/显存/
/// LUID/驱动版本。驱动版本双源：CheckInterfaceSupport 公开接口（现代驱动
/// 常拒，取不到=null）+ 注册表显示类安装键按 PCI VEN/DEV 机械对合
/// （MatchingDeviceId 内嵌 ID 与 DXGI VendorId/DeviceId 相等才挂接，不做
/// 任何非 ID 推断）。
fn gather_gpus() -> JsonValue {
    let entry = || -> Result<Vec<JsonValue>, String> {
        let factory: IDXGIFactory1 =
            unsafe { CreateDXGIFactory1() }.map_err(|e| format!("CreateDXGIFactory1 失败：{e}"))?;
        let class_drivers = display_class_drivers();
        let mut out = Vec::new();
        let mut i = 0u32;
        loop {
            let adapter: IDXGIAdapter1 = match unsafe { factory.EnumAdapters1(i) } {
                Ok(a) => a,
                Err(e) if e.code() == DXGI_ERROR_NOT_FOUND => break,
                Err(_e) => break, // 枚举中断：已收条目照登，中断事实由数量呈现
            };
            let desc: DXGI_ADAPTER_DESC1 =
                unsafe { adapter.GetDesc1() }.map_err(|e| format!("GetDesc1({i}) 失败：{e}"))?;
            // 驱动版本：IDXGIAdapter::CheckInterfaceSupport(ID3D11Device)。
            let driver_version = unsafe { adapter.CheckInterfaceSupport(&ID3D11Device::IID) };
            let registry_driver = class_drivers
                .iter()
                .find(|d| d.ven == Some(desc.VendorId) && d.dev == Some(desc.DeviceId));
            out.push(json_object(vec![
                (
                    "description",
                    JsonValue::Str(u16_nul_string(&desc.Description)),
                ),
                ("vendor_id", JsonValue::Int(desc.VendorId as i128)),
                ("device_id", JsonValue::Int(desc.DeviceId as i128)),
                (
                    "dedicated_video_bytes",
                    JsonValue::Int(desc.DedicatedVideoMemory as i128),
                ),
                (
                    "luid",
                    json_object(vec![
                        ("high", JsonValue::Int(desc.AdapterLuid.HighPart as i128)),
                        ("low", JsonValue::Int(desc.AdapterLuid.LowPart as i128)),
                    ]),
                ),
                (
                    "driver_version",
                    match driver_version {
                        Ok(v) => JsonValue::Int(v as i128),
                        Err(_) => JsonValue::Null,
                    },
                ),
                (
                    "registry_driver",
                    match registry_driver {
                        Some(d) => json_object(vec![
                            ("registry_key", JsonValue::Str(d.registry_key.clone())),
                            (
                                "matching_device_id",
                                JsonValue::Str(d.matching_device_id.clone()),
                            ),
                            (
                                "driver_version",
                                match &d.driver_version {
                                    Some(v) => JsonValue::Str(v.clone()),
                                    None => JsonValue::Null,
                                },
                            ),
                            (
                                "provider_name",
                                match &d.provider_name {
                                    Some(v) => JsonValue::Str(v.clone()),
                                    None => JsonValue::Null,
                                },
                            ),
                            (
                                "driver_date",
                                match &d.driver_date {
                                    Some(v) => JsonValue::Str(v.clone()),
                                    None => JsonValue::Null,
                                },
                            ),
                        ]),
                        None => JsonValue::Null,
                    },
                ),
            ]));
            i += 1;
        }
        Ok(out)
    };
    match entry() {
        Ok(list) => JsonValue::Array(list),
        Err(_) => JsonValue::Null,
    }
}

/// 注册表 SZ 值（任意键路径）。
fn reg_sz_at(hkey: HKEY, subkey: &str, value: &str) -> Option<String> {
    let subkey = windows::core::HSTRING::from(subkey);
    let value = windows::core::HSTRING::from(value);
    let mut buf = [0u16; 512];
    let mut cb = (buf.len() * 2) as u32;
    let hr = unsafe {
        RegGetValueW(
            hkey,
            &subkey,
            &value,
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr() as *mut core::ffi::c_void),
            Some(&mut cb),
        )
    };
    if hr.is_err() {
        return None;
    }
    let chars = (cb as usize) / 2;
    let chars = chars.min(buf.len());
    Some(u16_nul_string(&buf[..chars]))
}

/// 注册表 DWORD 值（任意键路径）。
fn reg_dword_at(hkey: HKEY, subkey: &str, value: &str) -> Option<u32> {
    let subkey = windows::core::HSTRING::from(subkey);
    let value = windows::core::HSTRING::from(value);
    let mut out = 0u32;
    let mut cb = 4u32;
    let hr = unsafe {
        RegGetValueW(
            hkey,
            &subkey,
            &value,
            RRF_RT_REG_DWORD,
            None,
            Some((&mut out as *mut u32) as *mut core::ffi::c_void),
            Some(&mut cb),
        )
    };
    if hr.is_err() || cb != 4 {
        return None;
    }
    Some(out)
}

/// 注册表 SZ 值（HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion 族）。
fn reg_sz(value: &str) -> Option<String> {
    reg_sz_at(
        HKEY_LOCAL_MACHINE,
        "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion",
        value,
    )
}

/// 注册表 DWORD 值（HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion 族）。
fn reg_dword(value: &str) -> Option<u32> {
    reg_dword_at(
        HKEY_LOCAL_MACHINE,
        "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion",
        value,
    )
}

/// 显示适配器类安装子键的驱动记录（注册表机械读取）：
/// HKLM\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\00NN。
#[derive(Debug, Clone, PartialEq, Eq)]
struct DisplayClassDriver {
    /// MatchingDeviceId 内嵌的 PCI 厂商/设备 ID（VEN_/DEV_ 十六进制；解析不出=None）。
    ven: Option<u32>,
    dev: Option<u32>,
    registry_key: String,
    matching_device_id: String,
    driver_version: Option<String>,
    provider_name: Option<String>,
    driver_date: Option<String>,
}

/// Display 类安装键枚举（00NN 顺序子键；首个缺失即止——类安装键按序连续）。
fn display_class_drivers() -> Vec<DisplayClassDriver> {
    const CLASS_KEY: &str =
        "SYSTEM\\CurrentControlSet\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}";
    let mut out = Vec::new();
    for idx in 0u32..64 {
        let sub = format!("{CLASS_KEY}\\{idx:04}");
        let Some(matching) = reg_sz_at(HKEY_LOCAL_MACHINE, &sub, "MatchingDeviceId") else {
            break;
        };
        let (ven, dev) = parse_ven_dev(&matching);
        out.push(DisplayClassDriver {
            ven,
            dev,
            registry_key: format!("{idx:04}"),
            matching_device_id: matching,
            driver_version: reg_sz_at(HKEY_LOCAL_MACHINE, &sub, "DriverVersion"),
            provider_name: reg_sz_at(HKEY_LOCAL_MACHINE, &sub, "ProviderName"),
            driver_date: reg_sz_at(HKEY_LOCAL_MACHINE, &sub, "DriverDate"),
        });
    }
    out
}

/// 从 MatchingDeviceId 串解析内嵌 PCI ID（`VEN_XXXX&DEV_YYYY` 十六进制；
/// 大小写不敏感；解析不出=None 不猜）。
fn parse_ven_dev(matching: &str) -> (Option<u32>, Option<u32>) {
    let upper = matching.to_ascii_uppercase();
    let ven = upper.split(['&', '\\', ';']).find_map(|seg| {
        seg.strip_prefix("VEN_")
            .and_then(|h| u32::from_str_radix(h, 16).ok())
    });
    let dev = upper.split(['&', '\\', ';']).find_map(|seg| {
        seg.strip_prefix("DEV_")
            .and_then(|h| u32::from_str_radix(h, 16).ok())
    });
    (ven, dev)
}

/// OS 清单（注册表 CurrentVersion 族机械读取；缺值=null）。
fn gather_os() -> JsonValue {
    let sz = |k: &str| match reg_sz(k) {
        Some(v) => JsonValue::Str(v),
        None => JsonValue::Null,
    };
    let dw = |k: &str| match reg_dword(k) {
        Some(v) => JsonValue::Int(v as i128),
        None => JsonValue::Null,
    };
    json_object(vec![
        ("product_name", sz("ProductName")),
        ("display_version", sz("DisplayVersion")),
        ("current_build_number", sz("CurrentBuildNumber")),
        ("ubr", dw("UBR")),
    ])
}

/// 显示设备清单（EnumDisplayDevices/EnumDisplaySettings 机械枚举；含主显
/// 与虚拟屏；当前模式取不到时 mode=null）。
fn gather_displays() -> JsonValue {
    let mut out = Vec::new();
    let mut i = 0u32;
    loop {
        let mut dd = DISPLAY_DEVICEW::default();
        dd.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
        if unsafe { EnumDisplayDevicesW(PCWSTR::null(), i, &mut dd, 0) }.as_bool() == false {
            break;
        }
        let device_name = u16_nul_string(&dd.DeviceName);
        let mut mode = JsonValue::Null;
        let mut dm = DEVMODEW::default();
        dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
        let name_h = windows::core::HSTRING::from(&device_name);
        if unsafe { EnumDisplaySettingsW(&name_h, ENUM_CURRENT_SETTINGS, &mut dm) }.as_bool() {
            mode = json_object(vec![
                ("width", JsonValue::Int(dm.dmPelsWidth as i128)),
                ("height", JsonValue::Int(dm.dmPelsHeight as i128)),
                ("refresh_hz", JsonValue::Int(dm.dmDisplayFrequency as i128)),
            ]);
        }
        out.push(json_object(vec![
            ("device_name", JsonValue::Str(device_name)),
            (
                "device_string",
                JsonValue::Str(u16_nul_string(&dd.DeviceString)),
            ),
            (
                "attached_to_desktop",
                JsonValue::Bool((dd.StateFlags & DISPLAY_DEVICE_ATTACHED_TO_DESKTOP).0 != 0),
            ),
            (
                "primary",
                JsonValue::Bool((dd.StateFlags & DISPLAY_DEVICE_PRIMARY_DEVICE).0 != 0),
            ),
            ("mode", mode),
        ]));
        i += 1;
    }
    JsonValue::Array(out)
}

/// 主显示当前刷新率（A 案固定节拍的节拍源）：优先 PRIMARY_DEVICE 旗标，
/// 次选 ATTACHED_TO_DESKTOP 旗标，二者皆无=错误（不猜）。
/// 返回 0 视为无效（虚拟屏可能报 0/1——调用方按错误处置）。
pub fn primary_refresh_hz() -> Result<u64, String> {
    let mut fallback_attached: Option<u64> = None;
    let mut i = 0u32;
    loop {
        let mut dd = DISPLAY_DEVICEW::default();
        dd.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
        if unsafe { EnumDisplayDevicesW(PCWSTR::null(), i, &mut dd, 0) }.as_bool() == false {
            break;
        }
        let name_h = windows::core::HSTRING::from(u16_nul_string(&dd.DeviceName));
        let mut dm = DEVMODEW::default();
        dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
        if unsafe { EnumDisplaySettingsW(&name_h, ENUM_CURRENT_SETTINGS, &mut dm) }.as_bool() {
            let hz = dm.dmDisplayFrequency as u64;
            if (dd.StateFlags & DISPLAY_DEVICE_PRIMARY_DEVICE).0 != 0 {
                return Ok(hz); // 主显优先直返（0 由调用方判无效）
            }
            if (dd.StateFlags & DISPLAY_DEVICE_ATTACHED_TO_DESKTOP).0 != 0
                && fallback_attached.is_none()
            {
                fallback_attached = Some(hz);
            }
        }
        i += 1;
    }
    fallback_attached.ok_or_else(|| "枚举不到附桌面的显示设备（刷新率取不到，不猜）".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filetime_epoch_conversion_known_anchors() {
        // 公开换算常数锚：FILETIME=11_644_473_600s ↔ epoch 0。
        assert_eq!(filetime_to_epoch_us(FILETIME_EPOCH_OFFSET_100NS), 0);
        // epoch 2024-01-01T00:00:00Z = 1_704_067_200 s。
        let ft = (1_704_067_200u64 + 11_644_473_600) * 10_000_000;
        assert_eq!(filetime_to_epoch_us(ft), 1_704_067_200_000_000);
        // 纪元前钳 0。
        assert_eq!(filetime_to_epoch_us(0), 0);
    }

    #[test]
    fn u16_nul_string_truncates_at_first_nul() {
        let mut buf = vec![0u16; 32];
        let s: Vec<u16> = "NVIDIA GeForce RTX 3060".encode_utf16().collect();
        buf[..s.len()].copy_from_slice(&s);
        assert_eq!(u16_nul_string(&buf), "NVIDIA GeForce RTX 3060");
        // 无 NUL：取全缓冲。
        let none: Vec<u16> = "abcd".encode_utf16().collect();
        assert_eq!(u16_nul_string(&none), "abcd");
    }

    #[test]
    fn fixed_tick_period_math() {
        // A 案节拍换算（session 侧同式）：div*1e6/refresh_hz。
        // 60Hz div=2 → 30fps → 33_333us。
        assert_eq!(2u64 * 1_000_000 / 60, 33_333);
        // 60Hz div=4 → 15fps → 66_666us。
        assert_eq!(4u64 * 1_000_000 / 60, 66_666);
    }

    #[test]
    fn parse_ven_dev_from_matching_device_id() {
        // 本机实测形态（envinfo 冒烟核验）：PCI\VEN_8086&DEV_7D51&SUBSYS_...。
        let (ven, dev) =
            parse_ven_dev("PCI\\VEN_8086&DEV_7D51&SUBSYS_512D17AA&REV_08\\3&11583659&0&10");
        assert_eq!(ven, Some(0x8086));
        assert_eq!(dev, Some(0x7D51));
        // 小写混合。
        let (ven2, dev2) = parse_ven_dev("pci\\ven_10de&dev_2547");
        assert_eq!(ven2, Some(0x10DE));
        assert_eq!(dev2, Some(0x2547));
        // 解析不出=None。
        assert_eq!(parse_ven_dev("ACPI\\PNP0501"), (None, None));
    }
}
