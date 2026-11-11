//! Storm.dll 序号语义表：游戏代码里出现的 `Ordinal_N` 逐个落到 Storm 导出 + 已取证的调用形状。
//!
//! 证据：E-0033（序号→导出 RVA 的静态归属：Storm 导出 Base=101/814 项/54 具名，本表所列
//! 序号**全部是「仅序号」导出**，不存在可静态命名的答案）、E-0032（`421/422/423/425/426`
//! 在偏好读写四链上的实参形状）、E-0006（`503`=strncat、`507`=带分配器 strdup）、
//! E-0017/E-0016（`421` 七参枚举形状）、E-0019（`578` 格式化形状）。
//!
//! **口径**：`role` 是「按调用点实参形状对齐」的**推断**，不是反编译结论；`Unknown` 表示
//! 只有序号归属、没有形状证据。凡推断均在 [`StormOrdinal::evidence`] 里写明依据来源。

use crate::pe::{PeError, PeImage};

/// 提供方 DLL 名（Game.dll 的 112 个序号导入全归它，E-0033）。
pub const PROVIDER: &str = "Storm.dll";

/// 序号在游戏侧被使用时的调用形状分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StormRole {
    /// 注册表值**枚举**：七参 `(键, 子键, 0x80, 索引, 名缓冲, 尺寸缓冲[, &size])`。
    RegEnumerate,
    /// 注册表读 DWORD：四参 `(键, 值名, 0, &int)`，出参只写 4 字节。
    RegReadInt,
    /// 注册表读字符串：五参 `(键, 值名, 0, buf, cap)`，调用点 cap 恒 `0x1000`。
    RegReadString { cap: u32 },
    /// 注册表写 DWORD：四参 `(键, 值名, 0, val)`。
    RegWriteInt,
    /// 注册表写字符串：四参 `(键, 值名, 0, str)`（长度由串自身决定）。
    RegWriteString,
    /// 有界串拷贝：三参 `(dst, src, cap)`，函数体内无 IAT/字符串引用（纯循环形）。
    /// `cap` 是**调用点实参**（偏好侧 0x104/0x1000 都出现），不是函数固有上限。
    StrCopyN,
    /// 有界串拼接：三参 `(dst, src, cap)`（E-0006 已证 strncat 语义）。
    StrConcat,
    /// 带分配器 strdup（E-0006 已证）。
    StrDup,
    /// 格式化：`(dst, cap, fmt, ...)`（E-0019 `Ordinal_578("%d", 序号)` 形状）。
    StrFormat,
    /// 只有序号归属，调用形状未取证。
    Unknown,
}

impl StormRole {
    /// 是否属于注册表族（用于把「偏好 IO 走哪些序号」筛出来）。
    pub fn is_registry(self) -> bool {
        matches!(
            self,
            StormRole::RegEnumerate
                | StormRole::RegReadInt
                | StormRole::RegReadString { .. }
                | StormRole::RegWriteInt
                | StormRole::RegWriteString
        )
    }
}

/// 一个序号条目：序号、Storm 侧入口 RVA、形状分类、依据来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StormOrdinal {
    pub ordinal: u32,
    /// 入口 RVA（Storm image_base `0x15000000`，故 VA = 0x15000000 + rva）。
    pub rva: u32,
    pub role: StormRole,
    /// 该分类的依据（证据号 + 调用点形状），供复核。
    pub evidence: &'static str,
}

/// 偏好系统（CPreferencesWar3）读写链用到的序号 + 两族 CRT 串helper。
///
/// 顺序按序号升序；`424` 无形状证据，标 `Unknown` 保留归属。
pub const PREFERENCES_ORDINALS: &[StormOrdinal] = &[
    StormOrdinal {
        ordinal: 421,
        rva: 0x0003_6480,
        role: StormRole::RegEnumerate,
        evidence: "E-0016/E-0017 七参形状 (键,子键,0x80,索引,名buf,尺寸buf[,&size])",
    },
    StormOrdinal {
        ordinal: 422,
        rva: 0x0003_64d0,
        role: StormRole::RegReadString { cap: 0x1000 },
        evidence: "E-0032 FUN_6f024bf0 / FUN_6f023cc0：类型 1 走 (键,值名,0,buf,0x1000)",
    },
    StormOrdinal {
        ordinal: 423,
        rva: 0x0003_6570,
        role: StormRole::RegReadInt,
        evidence: "E-0032 同上：类型 0 走 (键,值名,0,&int)；E-0006 记 REG_DWORD 直取",
    },
    StormOrdinal {
        ordinal: 424,
        rva: 0x0003_6640,
        role: StormRole::Unknown,
        evidence: "E-0033 仅序号归属；本档未取到调用点",
    },
    StormOrdinal {
        ordinal: 425,
        rva: 0x0003_66a0,
        role: StormRole::RegWriteString,
        evidence: "E-0032 FUN_6f025550：类型 1 走 (键,值名,0,str)",
    },
    StormOrdinal {
        ordinal: 426,
        rva: 0x0003_6700,
        role: StormRole::RegWriteInt,
        evidence: "E-0032 FUN_6f025550：类型 0 走 (键,值名,0,val)",
    },
    StormOrdinal {
        ordinal: 501,
        rva: 0x0003_a6c0,
        role: StormRole::StrCopyN,
        evidence:
            "E-0032 键构造 (dst,\"Warcraft III\",0x104)/(dst,子键,0x104)；函数体内无 IAT 引用",
    },
    StormOrdinal {
        ordinal: 503,
        rva: 0x0003_ac60,
        role: StormRole::StrConcat,
        evidence: "E-0006 已证 strncat；E-0032 键构造第二段拼接",
    },
    StormOrdinal {
        ordinal: 507,
        rva: 0x0003_a810,
        role: StormRole::StrDup,
        evidence: "E-0006 已证带分配器 strdup",
    },
    StormOrdinal {
        ordinal: 578,
        rva: 0x0003_ae30,
        role: StormRole::StrFormat,
        evidence: "E-0019 (dst,cap,fmt,...) 形状；E-0004c 生成 %s_V%d 屏幕名",
    },
];

/// 按序号查表。
pub fn lookup(ordinal: u32) -> Option<&'static StormOrdinal> {
    PREFERENCES_ORDINALS.iter().find(|e| e.ordinal == ordinal)
}

/// 本表里属于注册表族的条目。
pub fn registry_entries() -> impl Iterator<Item = &'static StormOrdinal> {
    PREFERENCES_ORDINALS.iter().filter(|e| e.role.is_registry())
}

/// 校验：表内每个序号在 `provider`（应是 Storm.dll）的导出表里都落在 `rva` 上。
///
/// 返回 `(序号, 实际 RVA)` 的不符项；空表示表与二进制一致。用于测试与「换档必查」。
pub fn verify_against(provider: &PeImage<'_>) -> Result<Vec<(u32, Option<u32>)>, PeError> {
    let Some(exports) = provider.export_directory()? else {
        return Ok(PREFERENCES_ORDINALS
            .iter()
            .map(|e| (e.ordinal, None))
            .collect());
    };
    let mut bad = Vec::new();
    for entry in PREFERENCES_ORDINALS {
        let got = exports.by_ordinal(entry.ordinal).map(|s| s.rva);
        if got != Some(entry.rva) {
            bad.push((entry.ordinal, got));
        }
    }
    Ok(bad)
}
