//! 安装根定位器：定位 → 身份校验 → 四档开链（P4_PACK_RESEARCH §3.4 L1–L4 消费面）。
//!
//! 证据链：
//! - **E-0218（R1 定案，主锚）**：`-datadir` 缺省 → `Storm!270(空串)`（FUN_150236c0
//!   清 gamedir 缓存 `DAT_1504c330`）→ 下次相对档名解析懒重建（FUN_1501f2f0/
//!   15022460）＝**宿主 exe 目录＋尾反斜杠**：`GetModuleHandleA(NULL)` →
//!   `GetModuleFileNameA(hModule, buf, 0x104)` → strrchr `'\\'` 截断 → 补尾反斜杠 →
//!   `_fullpath(out, buf, 0x104)`。定位序 L3（相对路径回落）证据闭合，为
//!   **已证缺省**（基路径来源 A）。
//! - **E-0037**：壳自注册写 `InstallPath`（截断目录，带尾反斜杠）／`GamePath`
//!   （完整模块路径），键 `"Warcraft III"`——本模块复用 loader 段既有产品面常量
//!   [`super::REG_KEY`]/[`super::INSTALL_VALUE`]，不另立串。
//! - **E-0038**：Storm 读助手 `0x35e20` flags=0 形＝HKCU `0x80000001` 优先、读失败
//!   回落 HKLM `0x80000002`；根前缀 `Software\Blizzard Entertainment\`
//!   （`0x15043e7c`，flags bit1=0）。本模块把 hive 序/前缀拼接收敛为纯模型
//!   （[`HIVE_READ_ORDER`]/[`full_registry_key`]），win32 真后端
//!   `prefs::win32_registry` 消费同一模型（单一事实源）。**该读路线对
//!   `InstallPath` 值的读取本身未运行期证实**（P4_PACK_RESEARCH R2／E-0037 未决③
//!   沿留）——基路径来源 B 为显式注入分支，属「设计推断，非原版实测」档。
//! - **E-0001/E-0033/E-0038/E-0130（经 P4_PACK_RESEARCH §2 表）**：七件身份锚
//!   [`IDENTITY_ANCHORS`]（对齐复制自 §2 表＝EVIDENCE 基准表＋E-0130 面一清单，
//!   与 `tests/baseline_corpus_audit.rs` 的 `BIN_IDENTITY`/`ARCHIVE_BASELINE`
//!   已钉值逐字一致，不另立数字）。
//! - **E-0039/E-0132（经 P4 §4.2 映射）**：war3.mpq 缺失/开不了 → 归档闸致命码 3
//!   （startupstrings 行 3）；哈希不符 → 版本闸 `0x104`（code≥6 读满 6 行留末行
//!   ＝行 6）。行级文案实体未入引用面（P4 R5 未决）——错误类型只带致命码语义与
//!   行号接口（[`InstallRootError::fatal_code`]/[`InstallRootError::startupstrings_line`]），
//!   不硬编码文案。
//!
//! 定位序设计决策（按 E-0218 证据优先于预研设计，差异如实登记）：
//! - 来源 A（宿主 exe 目录）＝已证缺省（E-0218 R1 定案），永远可用作回落；
//! - 来源 B（注册表 `InstallPath`）＝调用方显式注入 [`crate::prefs::RegistryStore`]
//!   才启用（可注入/可关）；命中则优先于 A，未命中回落 A。该优先序是重建侧设计
//!   决策：注入即选择该路线（`InstallPath` 名义安装位置可与 exe 实际位置不同），
//!   原版对该值的读取路线未证（上注）；
//! - 来源 C（`-datadir` 命令行值）＝**已证面**（E-0039 槽 4/E-0044 勘误②/E-0218
//!   事实③）：在场非空先于 A/B，经 [`InstallRoot::locate_from_boot`]（boot 归档闸
//!   消费面）；基线总装见 [`super::baseline`]。
//!
//! 校验/失败面次序（P4 §4.1/§4.2）：
//! 1. 七件在档性（先廉价判定缺失）→ 任一缺失＝安装缺失面（码 3）。三二进制缺失
//!    →码 3 是 §4.2 表（显式覆盖「四档缺/首档开不了」）的重建侧扩展：不静默降级
//!    约束下缺失必须失败，登记为设计决策；
//! 2. war3.mpq 开档性探查（`Archive::open`）→「开不了」＝码 3（E-0039 闸1 首档
//!    失败致命面；先于哈希——哈希不等的档必然开不了，反例不成立，码 3 面优先）；
//! 3. 七件流式 SHA-256 全等 → 任一不符＝版本闸 `0x104` 面（P4 §4.2 注：「身份
//!    不符」映射版本闸是设计决策，原版版本闸比对版本旗标而非全量哈希）。
//!
//! 未证不实现（沿留登记）：`GetModuleFileNameA` 失败/截断面（E-0037 未决④）——
//! 超长路径本模块报错不截断；`_fullpath` 规范化未重实现（来源 A/B 输入恒为绝对
//! 路径，规范化为恒等；相对 `InstallPath` 值的规范化面未证）。

use std::path::{Path, PathBuf};

use crate::mpq::chain::ArchiveChain;
use crate::mpq::Archive;
use crate::prefs::RegistryStore;

use super::{INSTALL_VALUE, REG_KEY};

/// 基路径容量（含 NUL）：E-0218 三体共用上限——GMFA `nSize=0x104`、`_fullpath` 第三
/// 参 `0x104`、`Storm!270`（FUN_150236c0）非空拷入 `0x104`（溢出断言 `0xa1` 面）。
pub const MAX_PATH_CAP: usize = 0x104;

/// 目录分隔符（E-0218 strrchr `'\\'`；与 loader 段 [`super::DIR_SEPARATOR`] 同字节）。
pub const DIR_SEP: char = '\\';

/// E-0038 根前缀（flags bit1=0 档；串 @`0x15043e7c` 归 Storm，War3.exe 内 0 处）。
pub const REG_ROOT_PREFIX: &str = "Software\\Blizzard Entertainment\\";

/// 注册表 hive（E-0038：HKCU `0x80000001`／HKLM `0x80000002`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hive {
    Hkcu,
    Hklm,
}

/// 读侧 hive 序（E-0038 读助手 `0x35e20` flags=0 形）：HKCU 优先、失败回落 HKLM。
/// Game.dll 全部 `#423` 调用常量 flags=0 → 该形即偏好/安装根读面的缺省序。
pub const HIVE_READ_ORDER: [Hive; 2] = [Hive::Hkcu, Hive::Hklm];

/// 完整键名＝根前缀＋调用方相对键（E-0038 bit4=0 拼接形；prefs::RegistryStore 的
/// 键恒为相对形——hive/前缀不在 trait 内，由后端承载，见 prefs.rs trait 文档注记）。
pub fn full_registry_key(key: &str) -> String {
    let mut full = String::with_capacity(REG_ROOT_PREFIX.len() + key.len());
    full.push_str(REG_ROOT_PREFIX);
    full.push_str(key);
    full
}

/// 读侧 hive 走线纯模型（E-0038 `0x35e20` flags=0）：HKCU 命中优先，未命中回落
/// HKLM，双空＝读失败。win32 后端按本模型走线；Mock 测试按本模型断言。
pub fn hive_walk<T>(hkcu: Option<T>, hklm: Option<T>) -> Option<(T, Hive)> {
    hkcu.map(|v| (v, Hive::Hkcu))
        .or_else(|| hklm.map(|v| (v, Hive::Hklm)))
}

/// 七件身份锚（P4_PACK_RESEARCH §2 表顺序；出处=EVIDENCE 基准表＋E-0130 面一
/// 清单，与 tests/baseline_corpus_audit.rs 已钉值对齐复制）。
pub const IDENTITY_ANCHORS: [(&str, &str); 7] = [
    // War3.exe（E-0001/E-0034；514,536B）
    (
        "War3.exe",
        "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2",
    ),
    // Game.dll（E-0033；13,187,048B）
    (
        "Game.dll",
        "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
    ),
    // Storm.dll（E-0038/E-0044；334,312B）
    (
        "Storm.dll",
        "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb",
    ),
    // War3Patch.mpq（E-0130 面一清单；55,646,795B）
    (
        "War3Patch.mpq",
        "873825f51ea7213e6a62a40f52967036d6f980411d1f7d76172febe12723b53f",
    ),
    // War3xLocal.mpq（E-0130 面一清单；100,480,115B）
    (
        "War3xLocal.mpq",
        "973f32a69d4f4587eb386b85cf4a672be2e86e78e06307a4023b9d695094f86e",
    ),
    // War3x.mpq（E-0130 面一清单；356,761,476B）
    (
        "War3x.mpq",
        "511889af46359e9c01dd421c1d61818f0d5ea320f016cd281ef22e68d8bbd5da",
    ),
    // war3.mpq（E-0130 面一清单；451,831,950B）
    (
        "war3.mpq",
        "0516a94a2b31ddbf63a305ee59c95e602eee817c1e7f4eb6d1968f522c74799c",
    ),
];

/// 四档开链表（E-0003 装载序两表+Patch 档/E-0044 参形；档名=磁盘基线名，
/// 原版表串大小写形〔War3.mpq/War3X.mpq/War3XLocal.mpq〕在 Windows 大小写不敏感
/// 文件系统下同开一文件，登记为等价）。开档序＝表序：war3 → War3x → War3xLocal
/// → War3Patch；(名, key, flags)。
pub const ARCHIVE_OPEN_TABLE: [(&str, i32, u32); 4] = [
    ("war3.mpq", 0, 2),
    ("War3x.mpq", 1, 2),
    ("War3xLocal.mpq", 3, 2),
    ("War3Patch.mpq", 8, 6),
];

/// 基路径来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BasePathSource {
    /// A：宿主 exe 目录（E-0218 R1 定案，已证缺省）。
    ExeDir,
    /// B：注册表 `InstallPath`（E-0037 写入面+E-0038 读形状；读路线未运行期证实，
    /// 设计推断分支）。
    Registry,
    /// C：`-datadir` 命令行值（已证：E-0039 槽 4 选项族/E-0044 勘误②——`0x475b0(4)`
    /// 读回串**首字节非 0 才 `#270`**；E-0218 事实③ `#270` 非空分支）。boot 定位
    /// 序中先于 A/B。
    Datadir,
}

/// 安装缺失/归档闸失败的具体情形（错误面语义见 [`InstallRootError::ArchiveGate3`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveGateReason {
    /// 文件不在档（在档性检查未过）。
    Missing,
    /// war3.mpq 在档但开不了（MPQ 结构探查失败，E-0039 闸1 首档致命面）。
    Unopenable,
    /// 在档且可开但读取失败（哈希流读 IO 错；原版无此独立面，归入缺失面不细分）。
    Unreadable,
}

impl ArchiveGateReason {
    /// 诊断用短标签（工程面，非原版文案面）。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::Unopenable => "unopenable",
            Self::Unreadable => "unreadable",
        }
    }
}

/// 定位/校验/开链失败（错误类型带原版致命码语义；文案面留接口不硬编码——
/// startupstrings 行级文案未入引用面，P4 R5 未决）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallRootError {
    /// exe 完整路径无反斜杠（E-0218 strrchr `'\\'` 返回 NULL 的原版行为未证——
    /// 不猜，报错）。
    NoSeparator,
    /// 基路径超 `MAX_PATH_CAP`（含 NUL；E-0218 `0x104` 上限。原版 GMFA 截断面
    /// 未证〔E-0037 未决④〕——不静默截断，报错）。
    PathTooLong { len: usize },
    /// `std::env::current_exe` 失败（原版 GetModuleFileNameA 失败面未证，
    /// E-0037 未决④——工程面错误）。
    CurrentExeUnavailable,
    /// 归档闸致命码 3 面（E-0039 闸1 `0x277c0(3)`；E-0132 行 3 显示链）。
    ArchiveGate3 {
        file: &'static str,
        reason: ArchiveGateReason,
    },
    /// 版本闸致命码 `0x104` 面（E-0039 闸2 `0x277c0(0x104)`；E-0132 code≥6 读满
    /// 6 行留末行）。哈希不等≠原版会走 0x104——「重建程序拒绝非基准安装」的
    /// 策略落点借用原版失败显示链（P4 §4.2 设计决策）。
    VersionGate0x104 {
        file: &'static str,
        expected: &'static str,
        actual: String,
    },
}

impl InstallRootError {
    /// 原版致命码语义（E-0132 消费链 `0x277c0` 实参）：归档闸=3、版本闸=`0x104`；
    /// 前置工程错误（无反斜杠/超长/current_exe）无原版对应面，返回 `None`。
    pub fn fatal_code(&self) -> Option<u32> {
        match self {
            Self::NoSeparator | Self::PathTooLong { .. } | Self::CurrentExeUnavailable => None,
            Self::ArchiveGate3 { .. } => Some(3),
            Self::VersionGate0x104 { .. } => Some(0x104),
        }
    }

    /// `ui\startupstrings.txt` 行号（E-0132：码 3→行 3「不能打开 War3.mpq」；码
    /// ≥6→读满 6 行留末行＝行 6）。**只给行号，不硬编码行级文案**（P4 R5 未决：
    /// 行级实体须从 `evidence/` 登记产物取原文，不得手打）。工程错误无行对应
    /// （`None`）。
    pub fn startupstrings_line(&self) -> Option<usize> {
        match self {
            Self::ArchiveGate3 { .. } => Some(3),
            Self::VersionGate0x104 { .. } => Some(6),
            _ => None,
        }
    }
}

/// 宿主 exe 完整路径 → 基路径（E-0218 R1 定案的懒重建语义）：
/// strrchr `'\\'` 截断（保尾反斜杠）→ 补尾反斜杠 → `0x104` 容量检查。
///
/// `_fullpath` 规范化未重实现：输入恒为绝对路径（GMFA/current_exe 产物），规范
/// 化为恒等；相对输入的规范化面未证，不猜。
pub fn exe_dir_gamedir(exe_path: &str) -> Result<String, InstallRootError> {
    let cut = exe_path
        .rfind(DIR_SEP)
        .ok_or(InstallRootError::NoSeparator)?;
    // 截断＝保留最后一个反斜杠及其之前部分（E-0093「截名+'\''」同锚）。
    let mut dir = exe_path[..=cut].to_string();
    // 补尾反斜杠（E-0218 FUN_1503ac60 形；截断形已含尾杠，防御式保持同形）。
    if !dir.ends_with(DIR_SEP) {
        dir.push(DIR_SEP);
    }
    if dir.len() + 1 > MAX_PATH_CAP {
        return Err(InstallRootError::PathTooLong { len: dir.len() });
    }
    Ok(dir)
}

/// 注册表 `InstallPath` 值 → 基路径：缺尾反斜杠则补（`Storm!270` 非空分支
/// 「缺尾杠补」，E-0218 事实③），`0x104` 容量检查（同体拷入上限，溢出面为
/// 断言 `0xa1`，此处不猜实现、报错）。
fn base_from_install_path(value: &str) -> Result<String, InstallRootError> {
    let mut dir = value.to_string();
    if !dir.ends_with(DIR_SEP) {
        dir.push(DIR_SEP);
    }
    if dir.len() + 1 > MAX_PATH_CAP {
        return Err(InstallRootError::PathTooLong { len: dir.len() });
    }
    Ok(dir)
}

/// 定位成功的安装根。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallRoot {
    base: String,
    source: BasePathSource,
}

impl InstallRoot {
    /// 基路径（安装根目录，带尾反斜杠——E-0218 gamedir 形）。
    pub fn base(&self) -> &str {
        &self.base
    }

    /// 基路径来源（A/B，见 [`BasePathSource`]）。
    pub fn source(&self) -> BasePathSource {
        self.source
    }

    /// 相对名拼全路径（E-0218 `wsprintfA("%s%s", gamedir, name)` 形；`_fullpath`
    /// 规范化＝恒等，见模块注）。
    pub fn path_bytes(&self, name: &str) -> Vec<u8> {
        let mut full = String::with_capacity(self.base.len() + name.len());
        full.push_str(&self.base);
        full.push_str(name);
        full.into_bytes()
    }

    /// [`Self::path_bytes`] 的路径形（fs 操作用）。
    pub fn join(&self, name: &str) -> PathBuf {
        PathBuf::from(String::from_utf8_lossy(&self.path_bytes(name)).into_owned())
    }

    /// 来源 A（已证缺省）：显式 exe 完整路径（测试注入面——不在测试里真读
    /// current_exe）。
    pub fn locate_from_exe_path(exe_path: &str) -> Result<Self, InstallRootError> {
        Ok(Self {
            base: exe_dir_gamedir(exe_path)?,
            source: BasePathSource::ExeDir,
        })
    }

    /// 来源 A 的真运行入口：`std::env::current_exe()`。
    pub fn locate_from_current_exe() -> Result<Self, InstallRootError> {
        let exe = std::env::current_exe().map_err(|_| InstallRootError::CurrentExeUnavailable)?;
        Self::locate_from_exe_path(&exe.to_string_lossy())
    }

    /// 来源 B（设计推断分支，可注入/可关）：经注入的 [`RegistryStore`] 读
    /// `Software\Blizzard Entertainment\Warcraft III\InstallPath`（hive 序/前缀
    /// 由后端承载＝E-0038 读形状模型）。命中→B；未命中→回落 A（已证缺省）。
    pub fn locate_with_registry<S: RegistryStore>(
        exe_path: &str,
        store: &mut S,
    ) -> Result<Self, InstallRootError> {
        // 键/值名=E-0037 写入面常量（REG_KEY/INSTALL_VALUE，loader 段既有产品面）。
        if let Some(value) = store.read_text(REG_KEY, INSTALL_VALUE) {
            return Ok(Self {
                base: base_from_install_path(&value)?,
                source: BasePathSource::Registry,
            });
        }
        Self::locate_from_exe_path(exe_path)
    }

    /// boot 定位序（FUN_6f020e20 归档闸段，**已证面** C→A）：
    ///
    /// - `-datadir` 在场且串首字节非 0（E-0044 勘误②的门）→ `Storm!270(值)`
    ///   （#270 非空分支=0x104 容量+缺尾杠补，[`base_from_install_path`] 同形
    ///   承载）→ 来源 C；
    /// - 否则（缺省/空串）→ 来源 A。两路径**观测等价**：E-0218 事实④「缺省 →
    ///   `#270(空串)` → 清 gamedir 缓存 → 相对名解析懒重建=exe 目录」与 E-0044
    ///   勘误②「空串不带值调 #270、缓存保持空」殊途同归——下次相对解析都重建
    ///   exe 目录（如实注记，不区分建模）。
    pub fn locate_from_boot(
        exe_path: &str,
        datadir: Option<&str>,
    ) -> Result<Self, InstallRootError> {
        if let Some(v) = datadir {
            if !v.is_empty() {
                return Ok(Self {
                    base: base_from_install_path(v)?,
                    source: BasePathSource::Datadir,
                });
            }
        }
        Self::locate_from_exe_path(exe_path)
    }
}

// ---------------------------------------------------------------------------
// 流式 SHA-256（FIPS 180-4；crate 零 sha2 主依赖纪律）
// ---------------------------------------------------------------------------
//
// 流式实现参照 tests/mpq_effective_e0130.rs 与 tests/baseline_corpus_audit.rs 的
// 内置流式 Sha256 先例（同一 FIPS 180-4 转录）；tests/common/mod.rs 为整缓冲版本
// （测试侧交叉验证复用，不在此重写）。身份校验对象合计约 965MB，必须流式。

/// 流式 SHA-256 状态机（FIPS 180-4）。
#[derive(Clone)]
pub struct Sha256 {
    state: [u32; 8],
    buf: [u8; 64],
    buflen: usize,
    total: u64,
}

const SHA_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

impl Sha256 {
    pub fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            buf: [0; 64],
            buflen: 0,
            total: 0,
        }
    }

    fn compress(&mut self, block: &[u8]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut h = self.state;
        for i in 0..64 {
            let s1 = h[4].rotate_right(6) ^ h[4].rotate_right(11) ^ h[4].rotate_right(25);
            let ch = (h[4] & h[5]) ^ ((!h[4]) & h[6]);
            let t1 = h[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA_K[i])
                .wrapping_add(w[i]);
            let s0 = h[0].rotate_right(2) ^ h[0].rotate_right(13) ^ h[0].rotate_right(22);
            let maj = (h[0] & h[1]) ^ (h[0] & h[2]) ^ (h[1] & h[2]);
            let t2 = s0.wrapping_add(maj);
            h[7] = h[6];
            h[6] = h[5];
            h[5] = h[4];
            h[4] = h[3].wrapping_add(t1);
            h[3] = h[2];
            h[2] = h[1];
            h[1] = h[0];
            h[0] = t1.wrapping_add(t2);
        }
        for i in 0..8 {
            self.state[i] = self.state[i].wrapping_add(h[i]);
        }
    }

    pub fn update(&mut self, mut data: &[u8]) {
        self.total = self.total.wrapping_add(data.len() as u64);
        if self.buflen > 0 {
            let need = 64 - self.buflen;
            let take = need.min(data.len());
            self.buf[self.buflen..self.buflen + take].copy_from_slice(&data[..take]);
            self.buflen += take;
            data = &data[take..];
            if self.buflen == 64 {
                let b = self.buf;
                self.compress(&b);
                self.buflen = 0;
            }
        }
        while data.len() >= 64 {
            let (blk, rest) = data.split_at(64);
            self.compress(blk);
            data = rest;
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buflen = data.len();
        }
    }

    pub fn finalize(mut self) -> [u8; 32] {
        let bits = self.total.wrapping_mul(8);
        self.update(&[0x80]);
        while self.buflen != 56 {
            self.update(&[0]);
        }
        // 直接追加长度（不走 update，避免 total 再增长）。
        let mut blk = self.buf;
        blk[56..64].copy_from_slice(&bits.to_be_bytes());
        self.compress(&blk);
        let mut out = [0u8; 32];
        for i in 0..8 {
            out[i * 4..i * 4 + 4].copy_from_slice(&self.state[i].to_be_bytes());
        }
        out
    }
}

impl Default for Sha256 {
    fn default() -> Self {
        Self::new()
    }
}

/// 字节 → 小写十六进制串。
pub fn hex_lower(d: &[u8]) -> String {
    let mut s = String::with_capacity(d.len() * 2);
    for b in d {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 流式计算文件 SHA-256（十六进制小写）。读取失败原样上浮（由调用面归类）。
pub fn sha256_file(path: &Path) -> std::io::Result<String> {
    use std::io::Read;
    let mut f = std::fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(hex_lower(&h.finalize()))
}

// ---------------------------------------------------------------------------
// L4 身份校验 + 四档开链 + 运行时链总装
// ---------------------------------------------------------------------------

/// L4 身份校验（P4 §4.1）：七件在档性 → war3.mpq 开档性探查 → 流式 SHA-256 全等。
/// 失败面映射见模块注与 [`InstallRootError`]；任一不符即失败，不做「部分匹配
/// 继续」的尽力而为分支（P4 §4.2「不静默降级」）。
pub fn verify_identity(root: &InstallRoot) -> Result<(), InstallRootError> {
    // 1. 在档性（先廉价判定缺失，P4 §4.1 顺序建议）。
    for (name, _) in IDENTITY_ANCHORS {
        if !root.join(name).is_file() {
            return Err(InstallRootError::ArchiveGate3 {
                file: name,
                reason: ArchiveGateReason::Missing,
            });
        }
    }
    // 2. war3.mpq 开档性（「开不了」→码 3；E-0039 闸1。结构级静态校验不另做：
    // 哈希全等 ⇒ 字节全等 ⇒ 结构必然全等，P4 §4.1 3）。
    if Archive::open(&root.join("war3.mpq")).is_err() {
        return Err(InstallRootError::ArchiveGate3 {
            file: "war3.mpq",
            reason: ArchiveGateReason::Unopenable,
        });
    }
    // 3. 流式哈希全等（表序=P4 §2 表序）。
    for (name, want) in IDENTITY_ANCHORS {
        let got = sha256_file(&root.join(name)).map_err(|_| InstallRootError::ArchiveGate3 {
            file: name,
            reason: ArchiveGateReason::Unreadable,
        })?;
        if got != want {
            return Err(InstallRootError::VersionGate0x104 {
                file: name,
                expected: want,
                actual: got,
            });
        }
    }
    Ok(())
}

/// 四档开链（E-0003 装载序/E-0044 参形：key 0/1/3/8、flags 2/2/2/6）。
/// **仅 key 0（war3.mpq）失败致命**（码 3 面），其余档缺失静默 `None`
/// （E-0044 实测语义，非设计新增）。返回＝表序各档的链节点号。
/// 身份校验先行时四档已哈希全等，非 key0 失败仅剩 IO 竞态——契约照录。
pub fn open_archive_chain(
    chain: &mut ArchiveChain,
    root: &InstallRoot,
) -> Result<[Option<usize>; 4], InstallRootError> {
    let mut out = [None; 4];
    for (i, (name, key, flags)) in ARCHIVE_OPEN_TABLE.iter().enumerate() {
        match chain.open_archive(&root.path_bytes(name), *key, *flags) {
            Ok(id) => out[i] = Some(id),
            Err(_) if *key == 0 => {
                return Err(InstallRootError::ArchiveGate3 {
                    file: name,
                    reason: ArchiveGateReason::Unopenable,
                });
            }
            // 其余档缺失静默（E-0044）。
            Err(_) => {}
        }
    }
    Ok(out)
}

/// 「定位安装根 → 身份校验 → 四档开链」运行时链产物（喂给后续主菜单入口）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenedInstallRoot {
    /// 定位成功的安装根（基路径+来源）。
    pub root: InstallRoot,
    /// 四档链节点号（[`ARCHIVE_OPEN_TABLE`] 表序；非 key0 档缺席＝`None`）。
    pub chain_ids: [Option<usize>; 4],
}

/// 运行时链（来源 A 缺省档）：定位（exe 路径显式传入）→ 校验 → 开链。
pub fn open_install_root_default(
    exe_path: &str,
    chain: &mut ArchiveChain,
) -> Result<OpenedInstallRoot, InstallRootError> {
    let root = InstallRoot::locate_from_exe_path(exe_path)?;
    verify_identity(&root)?;
    let chain_ids = open_archive_chain(chain, &root)?;
    Ok(OpenedInstallRoot { root, chain_ids })
}

/// 运行时链（来源 B 注入档）：注册表 InstallPath 命中优先、未命中回落 exe 目录
/// （E-0218 已证缺省）→ 校验 → 开链。设计推断分支，见模块注。
pub fn open_install_root_with_registry<S: RegistryStore>(
    exe_path: &str,
    store: &mut S,
    chain: &mut ArchiveChain,
) -> Result<OpenedInstallRoot, InstallRootError> {
    let root = InstallRoot::locate_with_registry(exe_path, store)?;
    verify_identity(&root)?;
    let chain_ids = open_archive_chain(chain, &root)?;
    Ok(OpenedInstallRoot { root, chain_ids })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FIPS 180-4 标准向量自校验（实现错了就硬红——与库内测试先例同纪律）。
    #[test]
    fn sha256_fips_vectors() {
        assert_eq!(
            hex_lower(&Sha256::new().finalize()),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        let mut h = Sha256::new();
        h.update(b"abc");
        assert_eq!(
            hex_lower(&h.finalize()),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        // 分块喂入与整喂同值（流式正确性）。
        let mut a = Sha256::new();
        a.update(b"abcdef");
        let mut b = Sha256::new();
        b.update(b"abc");
        b.update(b"def");
        assert_eq!(a.finalize(), b.finalize());
    }
}
