//! P0 资源装载基线总装：Allow Local Files 门 × 定位序（`-datadir`/注册表/exe
//! 目录）× 四档开链（FUN_6f020e20 归档闸的产品装配面）。
//!
//! 证据链：
//! - **E-0003（装载序主体）**：`FUN_6f020e20`＝`#423("Warcraft III","Allow Local
//!   Files")` → `FUN_6f021080` → 两表循环 `#266`（idx 0/1 与 NULL 跳过的 idx 3）
//!   → Patch 直开 `#266(8,6)`；
//! - **E-0044（REA 互证①/勘误②）**：`FUN_6f021080` 桩体＝`DAT_6fbb7ff8=ECX` →
//!   `0x497d0()` → `Storm#263(-(DAT!=0)&3)`（#423 成功且值非 0 的布尔经 ECX 进）；
//!   `-datadir` 槽 4 读取串**首字节非 0 才 `#270`**；
//! - **E-0172**：`Storm#263`＝模式全局 `[0x1504c44c]` 唯一 setter（0x22220）；
//!   **E-0181 事实⑤**：0x22a90 mode 派生三则（bit0/bit1/链空∧0 兜底）＝#288 同序；
//! - **E-0218（定位序定案）**＋installroot 定位刀（L1–L4 已落码）；
//! - **E-0130（覆盖序生效清单）**：键序 War3Patch(8)→War3xLocal(3)→War3x(1)→
//!   war3(0)；teen 分支死（磁盘无 t.mpq/tx.mpq、语料 "(teen)" 不命中）；
//!   E-0203（运行期负证据：嵌套挂载不写档本体，裸启句柄面仅四档案 MPQ）。
//!
//! 不实现（沿留）：`FUN_6f021080` 中段 callee `0x497d0` 体（未逐体，仅记调用
//! 形状）；Allow Local Files 的运行期实测（E-0130 未决⑦ 静态半边在此闭合、
//! 运行态门开时散文件覆盖实测沿留）；本地散文件层的运行时枚举（清单面在
//! E-0130 测试）。

use crate::mpq::chain::ArchiveChain;
use crate::mpq::lookup::LocaleKey;
use crate::prefs::RegistryStore;

use super::installroot::{
    open_archive_chain, verify_identity, InstallRoot, InstallRootError, OpenedInstallRoot,
};
use super::REG_KEY;

// ---------------------------------------------------------------------------
// 地址/序号锚（Game.dll RVA，image_base 0x6f000000；Storm 序号=E-0033 序号表）
// ---------------------------------------------------------------------------

/// 装载序主体/归档闸 `FUN_6f020e20`（boot.rs `CHECK_ARCHIVE_RVA` 同锚）。
pub const FN_BOOT_LOADER: u32 = 0x20e20;
/// Allow Local Files 门 `FUN_6f021080`（E-0044 REA 互证①）。
pub const FN_ALLOW_LOCAL_GATE: u32 = 0x21080;
/// `FUN_6f021080` 首指令的 store 槽（`DAT_6fbb7ff8=ECX`）。
pub const DAT_ALLOW_LOCAL_FLAG: u32 = 0x6fbb_7ff8;
/// `FUN_6f021080` 中段 callee（`0x497d0()` 零参形；**体未逐体**＝边界注记）。
pub const CALLEE_497D0: u32 = 0x497d0;
/// `-datadir` 命令行槽号（`0x475b0(4)`；boot.rs `CMDLINE_NAMES[4]="datadir"` 同锚）。
pub const DATADIR_CMD_SLOT: u32 = 4;

/// Storm 序号：模式全局唯一 setter（E-0172；0x22220 体=E-0098 常量锚）。
pub const STORM_263_MODE_SETTER: u32 = 263;
/// Storm 序号：设基路径（E-0218 事实③；FUN_150236c0）。
pub const STORM_270_SET_BASE_PATH: u32 = 270;
/// Storm 序号：存在性查询（E-0048 导出锚 0x22250；chain `exists_288` 消费）。
pub const STORM_288_QUERY_EXISTS: u32 = 288;
/// Storm 序号：注册表读值（REG_SZ→strtoul/REG_DWORD，E-0006）。
pub const STORM_423_REG_READ: u32 = 423;
/// Storm 序号：取字符串选项（`(index, buf, cap)`，E-0039）。
pub const STORM_474_CMDLINE_STR: u32 = 474;

/// `Allow Local Files` 值名（storm.rs `GAME_PINNED_CALLS[0]`＝(0x20e38, 423, 0,
/// "Warcraft III", "Allow Local Files") 同锚，键名=`REG_KEY`）。
pub const ALLOW_LOCAL_VALUE: &str = "Allow Local Files";

// ---------------------------------------------------------------------------
// Allow Local Files 门（FUN_6f021080 产品面）
// ---------------------------------------------------------------------------

/// `#423` 读值 → 门布尔（E-0044 互证①：「#423 成功且值非 0」）。读 miss/值 0 →
/// false（与原版布尔合成同形：`test eax,eax; cmp [ebp-4],ebx; setne bl`）。
pub fn allow_local_files_value<S: RegistryStore>(store: &mut S) -> bool {
    store
        .read_int(REG_KEY, ALLOW_LOCAL_VALUE)
        .is_some_and(|v| v != 0)
}

/// `FUN_6f021080` 装配结果（`DAT_6fbb7ff8` 存值 + 施加后的模式全局值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AllowLocalFilesGate {
    /// `DAT_6fbb7ff8` 的模型承载（ECX 存值）。
    pub dat_flag: bool,
    /// `#263` 施加后的 `[0x1504c44c]` 值（3=bit0|bit1 两路本地盘检查全开/0=全关）。
    pub mode_global: u32,
}

/// `FUN_6f021080` 转录：`DAT_6fbb7ff8=ECX` →（`0x497d0()` 未逐体＝零参形状记录，
/// 不承载语义）→ `Storm#263(-(DAT!=0)&3)`。`#263` 产品面＝
/// [`ArchiveChain::set_mode_global`]（0x22220 体）。返回施加后的门状态。
pub fn apply_allow_local_files(
    chain: &mut ArchiveChain,
    allow_local_files: bool,
) -> AllowLocalFilesGate {
    let mode = (allow_local_files as u32).wrapping_neg() & 3;
    chain.set_mode_global(mode);
    AllowLocalFilesGate {
        dat_flag: allow_local_files,
        mode_global: mode,
    }
}

// ---------------------------------------------------------------------------
// 基线总装
// ---------------------------------------------------------------------------

/// 基线定位序：C（`-datadir`，已证）→ B（注册表注入，设计推断）→ A（exe 目录，
/// 已证缺省）。
pub fn locate_baseline<S: RegistryStore>(
    exe_path: &str,
    datadir: Option<&str>,
    store: Option<&mut S>,
) -> Result<InstallRoot, InstallRootError> {
    if datadir.is_some_and(|v| !v.is_empty()) {
        return InstallRoot::locate_from_boot(exe_path, datadir);
    }
    match store {
        Some(st) => InstallRoot::locate_with_registry(exe_path, st),
        None => InstallRoot::locate_from_exe_path(exe_path),
    }
}

/// 基线装配产物：安装根 + 四档链 + Allow Local Files 门状态 + 覆盖优先序。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenedBaseline {
    /// 安装根与四档链节点号（[`OpenedInstallRoot`] 原样）。
    pub install: OpenedInstallRoot,
    /// 门读值（`None`＝未注入 [`RegistryStore`]——模型缺省 false；原版恒走 `#423`
    /// 读注册表，miss → false → `#263(0)`，同观）。
    pub allow_local_files: Option<bool>,
    /// 门施加后的模式全局值（查询 flags 派生源）。
    pub mode_global: u32,
    /// 装配后链键降序（覆盖优先序，0x1f850 查找序；缺席档不列）。基线四档
    /// 全开时＝`[8, 3, 1, 0]`（E-0044 覆盖方向/E-0130 生效链）。
    pub override_keys: Vec<i32>,
}

/// 定位后的装配段（不重跑身份校验——L4 归 [`open_baseline`]；轻量组装面）：
/// 四档开链（[`open_archive_chain`]，仅 key0 失败致命）→ Allow Local Files 门
/// （store 未注入＝门关缺省）→ 覆盖序审计。
pub fn assemble_baseline<S: RegistryStore>(
    root: &InstallRoot,
    store: Option<&mut S>,
    chain: &mut ArchiveChain,
) -> Result<OpenedBaseline, InstallRootError> {
    let chain_ids = open_archive_chain(chain, root)?;
    let allow = store.map(allow_local_files_value);
    let gate = apply_allow_local_files(chain, allow.unwrap_or(false));
    let override_keys = chain
        .order
        .iter()
        .map(|&id| chain.archives[id].key)
        .collect();
    Ok(OpenedBaseline {
        install: OpenedInstallRoot {
            root: root.clone(),
            chain_ids,
        },
        allow_local_files: allow,
        mode_global: gate.mode_global,
        override_keys,
    })
}

/// 完整基线链：定位（C→B→A）→ L4 身份校验（七件流式 SHA-256）→ 四档开链 →
/// Allow Local Files 门。任一失败面见 [`InstallRootError`]（码 3/0x104 语义）。
pub fn open_baseline<S: RegistryStore>(
    exe_path: &str,
    datadir: Option<&str>,
    mut store: Option<&mut S>,
    chain: &mut ArchiveChain,
) -> Result<OpenedBaseline, InstallRootError> {
    // 定位段与 [`locate_baseline`] 同序（C→B→A）；store 经 as_deref_mut 重借用，
    // 门段再读 Allow Local Files。
    let root = if datadir.is_some_and(|v| !v.is_empty()) {
        InstallRoot::locate_from_boot(exe_path, datadir)?
    } else {
        match store.as_deref_mut() {
            Some(st) => InstallRoot::locate_with_registry(exe_path, st)?,
            None => InstallRoot::locate_from_exe_path(exe_path)?,
        }
    };
    verify_identity(&root)?;
    assemble_baseline(&root, store, chain)
}

/// 基线查询缺省 locale：`LocaleKey::NEUTRAL` 的语义别名（四档 existing 条目
/// locale_platform 全 0x0＝en-US 中性语料定案，E-0130 语言维；运行期缺省槽
/// `[0x1504c2f0]/[0x1504c2f2]` 写方未登记——显式传参不猜，E-0093 纪律）。
pub const BASELINE_LOCALE: LocaleKey = LocaleKey::NEUTRAL;
