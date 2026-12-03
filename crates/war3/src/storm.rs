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

/// E-0038 注册表配置面静态契约（序号 303 读 / 304 写 + 四内部助手 + 八包装 + Game.dll
/// 调用面普查）。
///
/// 证据：E-0038（Storm.dll `f8f519cf…7d408e63eb`，image_base `0x15000000`；摘要
/// `evidence/summaries/e0038-storm-registry.txt` 284 项断言全量数据）。与上面的
/// E-0033 序号表分工：E-0033 只按 Game.dll 调用形状归角色，本段落**指令级字节事实**
/// ——flags 位语义、case→全局映射、包装 ret/实参序、调用点计数与常量 flags 集。
///
/// **口径**：纯静态契约 + 常量面，不实现任何运行期注册表读写；未决②③④
/// （`0x20a20`/`0x3ab50` 语义、两处 `edx` flags 真值、bit7 `REG_MULTI_SZ` 消费方）
/// 沿 E-0038 原样保留，不写猜测。
pub mod registry {
    // ── 根前缀与公共串（E-0038「根前缀字符串」节） ────────────────────────────

    /// 根前缀串 `Software\Battle.net\` 的 VA（flags bit1 选中）。
    pub const ROOT_BATTLE_NET_VA: u32 = 0x1504_3e64;
    /// 根前缀串 `Software\Blizzard Entertainment\` 的 VA（默认根）。
    pub const ROOT_BLIZZARD_VA: u32 = 0x1504_3e7c;
    /// bit1 选中时的根前缀。
    pub const ROOT_BATTLE_NET: &str = "Software\\Battle.net\\";
    /// 默认根前缀。
    pub const ROOT_BLIZZARD: &str = "Software\\Blizzard Entertainment\\";
    /// 空串 VA（#424 数据为 NULL 时的回落串）。
    pub const EMPTY_STRING_VA: u32 = 0x1504_1612;
    /// 键路径拼接缓冲上限（四助手共同局部缓冲尺寸）。
    pub const KEY_PATH_BUF_CAP: u32 = 0x104;

    // ── flags 位语义（E-0038「flags 位语义（指令级）」节） ─────────────────────

    /// bit0：读助手 HKCU 失败后**跳过** HKLM 回落（删值/删键/读三助手 `test bl,0x1`）。
    pub const FLAG_SKIP_HKLM_FALLBACK: u32 = 0x1;
    /// bit1：根前缀用 `Software\Battle.net\`（否则 `Software\Blizzard Entertainment\`）。
    pub const FLAG_ROOT_BATTLE_NET: u32 = 0x2;
    /// bit2：HKLM（`0x80000002`）优先于 HKCU（`0x80000001`）尝试。
    pub const FLAG_HKLM_FIRST: u32 = 0x4;
    /// bit3：写助手成功后置 `RegFlushKey`（仅写助手 `test bl,0x8`）。
    pub const FLAG_FLUSH_KEY: u32 = 0x8;
    /// bit4：键实参即完整路径，跳过根前缀拼接。
    pub const FLAG_FULL_PATH_KEY: u32 = 0x10;
    /// bit7：仅包装 424 生效——类型从 REG_BINARY(3) 改 REG_MULTI_SZ(7)。
    pub const FLAG_MULTI_SZ_TYPE: u32 = 0x80;

    /// 位语义表（位、语义），供查表消费；数值即上面六个常量。
    pub const FLAG_BITS: [(u32, &str); 6] = [
        (FLAG_SKIP_HKLM_FALLBACK, "读失败后跳过 HKLM 回落"),
        (FLAG_ROOT_BATTLE_NET, "根前缀 Software\\Battle.net\\"),
        (FLAG_HKLM_FIRST, "HKLM 优先于 HKCU"),
        (FLAG_FLUSH_KEY, "写后 RegFlushKey"),
        (FLAG_FULL_PATH_KEY, "键为完整路径（跳过前缀拼接）"),
        (FLAG_MULTI_SZ_TYPE, "仅 #424：REG_BINARY→REG_MULTI_SZ"),
    ];

    /// HKCU 根（`HKEY_CURRENT_USER`；bit2 未置时的第一尝试）。
    pub const HKEY_HKCU: u32 = 0x8000_0001;
    /// HKLM 根（`HKEY_LOCAL_MACHINE`；回落目标或 bit2 时的优先根）。
    pub const HKEY_HKLM: u32 = 0x8000_0002;

    // ── 导出对 303/304 分发面（E-0038「导出对 303/304」节） ────────────────────

    /// 序号 303：读。VA `0x15035860`（RVA `0x35860`）。
    pub const ORDINAL_READ: u32 = 303;
    /// 序号 304：写。VA `0x150359c0`（RVA `0x359c0`）。
    pub const ORDINAL_WRITE: u32 = 304;
    /// #303 入口 VA。
    pub const READ_ENTRY_VA: u32 = 0x1503_5860;
    /// #304 入口 VA。
    pub const WRITE_ENTRY_VA: u32 = 0x1503_59c0;
    /// 两导出共同的合法 case 域：arg1 ∈ 1..=10（入口 `dec eax; cmp eax,9` 越界即失败）。
    pub const CASE_MIN: u32 = 1;
    /// 同上（上界含）。
    pub const CASE_MAX: u32 = 10;
    /// #303 十项跳转表 VA（`jmp [eax*4+0x15035998]`）。
    pub const READ_JUMP_TABLE_VA: u32 = 0x1503_5998;
    /// #304 十项跳转表 VA（`jmp [eax*4+0x15035b48]`）。
    pub const WRITE_JUMP_TABLE_VA: u32 = 0x1503_5b48;
    /// #303 跳转表十项目标 VA（按 case 1..=10 序）。
    pub const READ_CASE_TARGETS: [u32; 10] = [
        0x1503_589f,
        0x1503_58ae,
        0x1503_58bd,
        0x1503_58cc,
        0x1503_58db,
        0x1503_58ea,
        0x1503_5916,
        0x1503_5926,
        0x1503_595d,
        0x1503_596d,
    ];
    /// #304 跳转表十项目标 VA（按 case 1..=10 序；case 8 即失败块 `0x35b3f`）。
    pub const WRITE_CASE_TARGETS: [u32; 10] = [
        0x1503_59ea,
        0x1503_5a0c,
        0x1503_5a4b,
        0x1503_5a6d,
        0x1503_5a8f,
        0x1503_5ab1,
        0x1503_5adb,
        0x1503_5b3f,
        0x1503_5af9,
        0x1503_5b1c,
    ];

    /// case 特例语义（指令级定性，E-0038 摘要逐 case 块）。
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CaseKind {
        /// 单 dword 存/取全局。
        SingleDword,
        /// 单 dword + 二次幂检查（`((v-1)^v) <= (v*2-1)` 且 v≠0）。
        PowerOfTwoDword,
        /// 双 dword（要求尺寸 8；写=两全局、读=两全局回填）。
        DoubleDword,
        /// 写方向无处理器（跳失败块）；读方向先调 `0x20a20` 再取两 dword。
        Case8,
        /// `[esi]!=0` 布尔化写入（读方向原样 dword 读出）。
        Booleanized,
    }

    /// 一个 case 的静态契约：目标全局 VA 组 + 特例语义 + 尺寸门槛。
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct CaseContract {
        /// case 号（1..=10）。
        pub case_no: u32,
        /// 该 case 关联的全局 VA 组（#304 写入目标 = #303 读取来源，同组）。
        /// case 8 无全局（写失败/读走 `0x20a20` 形状）。
        pub globals: &'static [u32],
        /// 特例语义。
        pub kind: CaseKind,
        /// #303 读的尺寸门槛：`*arg3` 缓冲尺寸下限（case 6/8 为 8，其余 4）。
        pub read_size_min: u32,
        /// #304 写的尺寸实参要求（单 dword case =4、case 6 =8）。
        pub write_size_req: u32,
    }

    /// 十 case 全表（顺序 = case 1..=10）。全局 VA 与语义均取自 E-0038 摘要逐 case 块：
    /// 1→`0x15057708`、2→`0x1505770c`（二次幂）、3→`0x15057704`、4→`0x15057710`、
    /// 5→`0x15057714`、6→`0x15057724`+`0x15057728`（双 dword）、7→`0x15057718`、
    /// 8→失败、9→`0x1505771c`、10→`0x15057720`（9/10 写侧 `[esi]!=0` 布尔化）。
    pub const CASES: [CaseContract; 10] = [
        CaseContract {
            case_no: 1,
            globals: &[0x1505_7708],
            kind: CaseKind::SingleDword,
            read_size_min: 4,
            write_size_req: 4,
        },
        CaseContract {
            case_no: 2,
            globals: &[0x1505_770c],
            kind: CaseKind::PowerOfTwoDword,
            read_size_min: 4,
            write_size_req: 4,
        },
        CaseContract {
            case_no: 3,
            globals: &[0x1505_7704],
            kind: CaseKind::SingleDword,
            read_size_min: 4,
            write_size_req: 4,
        },
        CaseContract {
            case_no: 4,
            globals: &[0x1505_7710],
            kind: CaseKind::SingleDword,
            read_size_min: 4,
            write_size_req: 4,
        },
        CaseContract {
            case_no: 5,
            globals: &[0x1505_7714],
            kind: CaseKind::SingleDword,
            read_size_min: 4,
            write_size_req: 4,
        },
        CaseContract {
            case_no: 6,
            globals: &[0x1505_7724, 0x1505_7728],
            kind: CaseKind::DoubleDword,
            read_size_min: 8,
            write_size_req: 8,
        },
        CaseContract {
            case_no: 7,
            globals: &[0x1505_7718],
            kind: CaseKind::SingleDword,
            read_size_min: 4,
            write_size_req: 4,
        },
        CaseContract {
            case_no: 8,
            globals: &[],
            kind: CaseKind::Case8,
            read_size_min: 8,
            write_size_req: 4,
        },
        CaseContract {
            case_no: 9,
            globals: &[0x1505_771c],
            kind: CaseKind::Booleanized,
            read_size_min: 4,
            write_size_req: 4,
        },
        CaseContract {
            case_no: 10,
            globals: &[0x1505_7720],
            kind: CaseKind::Booleanized,
            read_size_min: 4,
            write_size_req: 4,
        },
    ];

    /// #303 case 8 先调的内部函数（`ecx=&arg2`、`edx=&arg3`，产出两 dword）；
    /// 语义仅按调用形状记录（E-0038 未决②）。
    pub const READ_CASE8_HELPER_VA: u32 = 0x1502_0a20;
    /// #303 共享尾 VA（case 1–5/7/9/10 落点：写 arg2、回填 `*arg3=4`）。
    pub const READ_SHARED_TAIL_VA: u32 = 0x1503_597b;
    /// #304 失败块 VA（case 8 与越界共用：`xor eax,eax; ret 0xc`）。
    pub const WRITE_FAIL_BLOCK_VA: u32 = 0x1503_5b3f;

    // ── 四个内部助手（E-0038「四个内部助手」节） ──────────────────────────────

    /// 删值助手 VA（`ecx=键, edx=值名, stack=flags`；RegDeleteValueA 双根尝试）。
    pub const HELPER_DELETE_VALUE_VA: u32 = 0x1503_5b70;
    /// 删键助手 VA（`ecx=键, edx=flags`；RegDeleteKeyA 双根尝试）。
    pub const HELPER_DELETE_KEY_VA: u32 = 0x1503_5cd0;
    /// 读助手 VA（`ecx=键, edx=值名`；stack=flags,lpType,lpData,cbData,lpcbData）。
    pub const HELPER_READ_VA: u32 = 0x1503_5e20;
    /// 写助手 VA（`ecx=键, edx=值名`；stack=flags,type,data,size）。
    pub const HELPER_WRITE_VA: u32 = 0x1503_5fd0;
    /// 读助手默认错误码（`mov esi,0x3f3` 预置，失败路径经 SetLastError 报出）。
    pub const READ_DEFAULT_ERROR: u32 = 0x3f3;
    /// 写助手 `RegCreateKeyExA` 的 samDesired（READ_CONTROL|KEY_SET_VALUE|KEY_CREATE_SUB_KEY）。
    pub const WRITE_SAM_DESIRED: u32 = 0x2_0006;
    /// 删值/删键/读助手 `RegOpenKeyExA` 的 samDesired（0x20019）。
    pub const OPEN_SAM_DESIRED: u32 = 0x2_0019;
    /// 读助手 lpType/lpcbData 预置：`*lpType=4`、`*lpcbData=0`（查询前清零）。
    pub const READ_PRESET_TYPE: u32 = 4;
    /// 错误码记录器 VA（`mov [0x1504bfdc],eax; jmp SetLastError`；包装层空参即记 0x57）。
    pub const ERROR_RECORDER_VA: u32 = 0x1501_d770;
    /// 空参错误码（包装/助手对 NULL 串指针统一 `push 0x57`）。
    pub const ERROR_CODE_NULL_ARGS: u32 = 0x57;
    /// 路径拼接前半（`#501` 有界拷贝）VA。
    pub const STR_COPY_VA: u32 = 0x1503_a6c0;
    /// 路径拼接后半（`#503` 有界追加）VA。
    pub const STR_APPEND_VA: u32 = 0x1503_ac60;

    // ── 八个包装（E-0038「八个包装（ret 立即数/实参/助手）」节） ─────────────────

    /// 包装落到哪个内部助手。
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum WrapperHelper {
        /// 读助手 `0x35e20`。
        Read,
        /// 写助手 `0x35fd0`。
        Write,
        /// 删值助手 `0x35b70`。
        DeleteValue,
        /// 删键助手 `0x35cd0`。
        DeleteKey,
    }

    /// 一个序号包装的静态契约。
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Wrapper {
        /// Storm 序号。
        pub ordinal: u32,
        /// `ret imm16` 立即数（字节数 = 实参数×4）。
        pub ret_imm: u32,
        /// 实参数。
        pub arg_count: u32,
        /// 落到的内部助手。
        pub helper: WrapperHelper,
        /// flags 是第几个实参（1 起；421–426/428 为第 3、584 为第 2）。
        pub flags_arg: u32,
        /// 契约注记（类型公式/特判，照抄 E-0038 措辞口径）。
        pub note: &'static str,
    }

    /// 八包装全表（顺序 = 421/422/423/424/425/426/428/584）。
    pub const WRAPPERS: [Wrapper; 8] = [
        Wrapper {
            ordinal: 421,
            ret_imm: 0x18,
            arg_count: 6,
            helper: WrapperHelper::Read,
            flags_arg: 3,
            note: "读包装；上层调用形状（E-0016/E-0017 七参推断）见上表序号面，本行 ret/实参数为 Storm 侧指令级事实",
        },
        Wrapper {
            ordinal: 422,
            ret_imm: 0x14,
            arg_count: 5,
            helper: WrapperHelper::Read,
            flags_arg: 3,
            note: "读包装；类型 4 走 %u 格式化、类型 1 截断 NUL",
        },
        Wrapper {
            ordinal: 423,
            ret_imm: 0x10,
            arg_count: 4,
            helper: WrapperHelper::Read,
            flags_arg: 3,
            note: "读包装；REG_SZ 走 strtoul（base 0）、REG_DWORD 原样",
        },
        Wrapper {
            ordinal: 424,
            ret_imm: 0x14,
            arg_count: 5,
            helper: WrapperHelper::Write,
            flags_arg: 3,
            note: "写包装；type=((flags&0x80)|0x60)>>5，NULL 数据用空串 0x15041612",
        },
        Wrapper {
            ordinal: 425,
            ret_imm: 0x10,
            arg_count: 4,
            helper: WrapperHelper::Write,
            flags_arg: 3,
            note: "写串；strlen+1（0x3ab50），type=REG_SZ(1)",
        },
        Wrapper {
            ordinal: 426,
            ret_imm: 0x10,
            arg_count: 4,
            helper: WrapperHelper::Write,
            flags_arg: 3,
            note: "写 DWORD；type=REG_DWORD(4)、size=4",
        },
        Wrapper {
            ordinal: 428,
            ret_imm: 0xc,
            arg_count: 3,
            helper: WrapperHelper::DeleteValue,
            flags_arg: 3,
            note: "删值包装",
        },
        Wrapper {
            ordinal: 584,
            ret_imm: 0x8,
            arg_count: 2,
            helper: WrapperHelper::DeleteKey,
            flags_arg: 2,
            note: "删键包装；空键拒绝（0x57）",
        },
    ];

    /// REG_SZ 类型码（#425 写、读助手预置类型对照）。
    pub const REG_SZ: u32 = 1;
    /// REG_BINARY 类型码（#424 默认类型）。
    pub const REG_BINARY: u32 = 3;
    /// REG_DWORD 类型码（#426 写、读助手 lpType 预置）。
    pub const REG_DWORD: u32 = 4;
    /// REG_MULTI_SZ 类型码（#424 flags bit7 时）。
    pub const REG_MULTI_SZ: u32 = 7;

    /// #424 的类型公式（指令级：`and 0x80; or 0x60; shr 5`）——flags 无 bit7 得
    /// REG_BINARY(3)、带 bit7 得 REG_MULTI_SZ(7)。纯静态换算，无注册表副作用。
    pub const fn wrapper_424_type(flags: u32) -> u32 {
        ((flags & FLAG_MULTI_SZ_TYPE) | 0x60) >> 5
    }

    // ── Game.dll 调用面普查（E-0038「Game.dll 调用点普查」节） ──────────────────

    /// Game.dll 内八包装 FF25 thunk RVA（序号→thunk）。
    pub const GAME_THUNK_RVAS: [(u32, u32); 8] = [
        (421, 0x0081_9100),
        (422, 0x0012_0640),
        (423, 0x0012_061c),
        (424, 0x0081_9172),
        (425, 0x0012_0646),
        (426, 0x0012_064c),
        (428, 0x0081_919c),
        (584, 0x0081_91ba),
    ];

    /// Game.dll 调用点计数（序号→E8 调用数）。
    pub const GAME_CALL_COUNTS: [(u32, u32); 8] = [
        (421, 3),
        (422, 13),
        (423, 13),
        (424, 2),
        (425, 12),
        (426, 4),
        (428, 1),
        (584, 1),
    ];

    /// Game.dll 侧全部常量 flags 集合（符号位跳过后的去重集）；**无任何常量带
    /// bit3(flush) 或 bit4(全路径)**。
    pub const GAME_CONSTANT_FLAGS_SET: [u32; 4] = [0x0, 0x2, 0x80, 0x82];

    /// 钉死调用点（Game.dll RVA，序号，flags，键，值名——E-0038「钉死调用点」节）。
    pub const GAME_PINNED_CALLS: [(u32, u32, u32, &str, &str); 5] = [
        (0x0020_e38, 423, 0x0, "Warcraft III", "Allow Local Files"),
        (0x7ae_6ce, 422, 0x2, "Download", "LastUpgradeFile"),
        (0x7bc_953, 424, 0x82, "Patch", "Patches"),
        (0x7bc_934, 584, 0x2, "Patch", "—"),
        (0x155_077, 421, 0x0, "Internal", "CpuTicksPerSecond"),
    ];

    /// flags 由 `edx` 传入、真值未定的两处调用点 RVA（E-0038 未决③，不按 0 计）。
    pub const GAME_FLAGS_VIA_EDX_RVAS: [u32; 2] = [0x6f_fed0, 0x700_11d];

    // ── 负证据（E-0038「负证据」节） ──────────────────────────────────────────

    /// `InstallPath` 串命中数：Game.dll=0、Storm.dll=0、War3.exe=1（GamePath 同形）。
    pub const NEG_INSTALLPATH_HITS: [(&str, u32); 3] =
        [("Game.dll", 0), ("Storm.dll", 0), ("War3.exe", 1)];
    /// `GamePath` 串命中数（与 InstallPath 同形三模块）。
    pub const NEG_GAMEPATH_HITS: [(&str, u32); 3] =
        [("Game.dll", 0), ("Storm.dll", 0), ("War3.exe", 1)];
    /// Game.dll 与 War3.exe 均**不**按序号导入 Storm 303/304（引擎侧不按名读安装根，
    /// 写入方见 E-0037）。
    pub const GAME_WAR3_IMPORT_303_304: bool = false;
    /// Game.dll 导入全部八个包装；War3.exe 只导入 421/425。
    pub const WAR3_EXE_WRAPPER_IMPORTS: [u32; 2] = [421, 425];
}

/// Storm.dll 序号 590 的字符串哈希核（`StringHash` 的底层，E-0221 事实④＋E-0328 §4.2）。
///
/// **单源**：`StringHash`（Game.dll native `0x6f1f8450`）只是 null/空串早退壳，
/// 非空串尾调本核。字节级事实（E-0221 探针⑥/E-0328 `SH-01..12` 15 组真字节）：
/// - 入口 `stdcall(str)` 按 NUL 结尾的 C 字符串读取，`sub esp,0x404`，逐字节拷入 0x400 栈缓冲：
///   `'a'..'z'` → `-0x20` 转大写；`'/'`(0x2f) → `'\\'`(0x5c)；送到索引 `0x3ff`
///   （1023 字节）即截停；末尾补 NUL；
/// - 尾调哈希核 `0x1503ba80`，即标准 Bob Jenkins **`lookup2`**：`a=b=0x9e3779b9`、
///   `c=initval(0)`，12 字节块主路 + 尾段字节合成 + `mix` 混合，返回 `c`。
///
/// 与探针 `py_jenkins_lookup2` 逐位一致（`StringHash("a") == StringHash("A") ==
/// 0xa1614b4d`、`"a/b/c" == "A\\B\\C" == 0xb8f6e3d7`、`1023B == 1050B == 0xa1665f91`）。
///
/// Storm 哈希核对空输入返回 `0xbd49d10d`（E-0328 `SH-01`）。
pub fn string_hash_storm_590(bytes: &[u8]) -> u32 {
    const MAX: usize = 0x3ff;
    // 规范化：ASCII 小写转大写、'/' → '\\'，到 NUL 或 1023 字节停止。
    let mut norm: Vec<u8> = Vec::with_capacity(bytes.len().min(MAX));
    for &b in bytes.iter().take(MAX) {
        if b == 0 {
            break;
        }
        norm.push(match b {
            b'a'..=b'z' => b - 0x20,
            0x2f => 0x5c,
            other => other,
        });
    }
    string_hash_lookup2(&norm, 0)
}

/// Bob Jenkins `lookup2`（Storm 哈希核 `0x1503ba80` 的位精确转录）。
///
/// 机械：`a = b = 0x9e3779b9`；对每 12 字节块做 `a += w0; b += w1; c += w2; mix()`；
/// 尾段按剩余字节数逐字节回卷进 `a/b/c`；`c += len`；末次 `mix()` 返回 `c`。
pub fn string_hash_lookup2(data: &[u8], initval: u32) -> u32 {
    #[inline]
    fn mix(mut a: u32, mut b: u32, mut c: u32) -> (u32, u32, u32) {
        a = a.wrapping_sub(b).wrapping_sub(c);
        a ^= c >> 13;
        b = b.wrapping_sub(c).wrapping_sub(a);
        b ^= a << 8;
        c = c.wrapping_sub(a).wrapping_sub(b);
        c ^= b >> 13;
        a = a.wrapping_sub(b).wrapping_sub(c);
        a ^= c >> 12;
        b = b.wrapping_sub(c).wrapping_sub(a);
        b ^= a << 16;
        c = c.wrapping_sub(a).wrapping_sub(b);
        c ^= b >> 5;
        a = a.wrapping_sub(b).wrapping_sub(c);
        a ^= c >> 3;
        b = b.wrapping_sub(c).wrapping_sub(a);
        b ^= a << 10;
        c = c.wrapping_sub(a).wrapping_sub(b);
        c ^= b >> 15;
        (a, b, c)
    }

    let mut a: u32 = 0x9e37_79b9;
    let mut b: u32 = 0x9e37_79b9;
    let mut c: u32 = initval;
    let len = data.len();
    let mut pos = 0usize;

    while len - pos >= 12 {
        a = a.wrapping_add(u32::from_le_bytes([
            data[pos],
            data[pos + 1],
            data[pos + 2],
            data[pos + 3],
        ]));
        b = b.wrapping_add(u32::from_le_bytes([
            data[pos + 4],
            data[pos + 5],
            data[pos + 6],
            data[pos + 7],
        ]));
        c = c.wrapping_add(u32::from_le_bytes([
            data[pos + 8],
            data[pos + 9],
            data[pos + 10],
            data[pos + 11],
        ]));
        let (na, nb, nc) = mix(a, b, c);
        a = na;
        b = nb;
        c = nc;
        pos += 12;
    }

    c = c.wrapping_add(len as u32);
    let rem = &data[pos..];
    let n = rem.len();
    // 尾段（与探针同序；加法回卷可交换，序不影响结果）。
    if n >= 11 {
        c = c.wrapping_add((rem[10] as u32) << 24);
    }
    if n >= 10 {
        c = c.wrapping_add((rem[9] as u32) << 16);
    }
    if n >= 9 {
        c = c.wrapping_add((rem[8] as u32) << 8);
    }
    if n >= 8 {
        b = b.wrapping_add((rem[7] as u32) << 24);
    }
    if n >= 7 {
        b = b.wrapping_add((rem[6] as u32) << 16);
    }
    if n >= 6 {
        b = b.wrapping_add((rem[5] as u32) << 8);
    }
    if n >= 5 {
        b = b.wrapping_add(rem[4] as u32);
    }
    if n >= 4 {
        a = a.wrapping_add((rem[3] as u32) << 24);
    }
    if n >= 3 {
        a = a.wrapping_add((rem[2] as u32) << 16);
    }
    if n >= 2 {
        a = a.wrapping_add((rem[1] as u32) << 8);
    }
    if n >= 1 {
        a = a.wrapping_add(rem[0] as u32);
    }
    let (_, _, c) = mix(a, b, c);
    c
}

#[cfg(test)]
mod tests {
    use super::string_hash_storm_590;

    #[test]
    fn storm_hash_stops_at_first_nul() {
        assert_eq!(string_hash_storm_590(b"a\0ignored"), 0xa161_4b4d);
        assert_eq!(string_hash_storm_590(b"\0ignored"), 0xbd49_d10d);
    }

    #[test]
    fn storm_hash_normalizes_and_truncates_paths() {
        assert_eq!(string_hash_storm_590(b"a/b/c"), 0xb8f6_e3d7);
        assert_eq!(string_hash_storm_590(b"A\\B\\C"), 0xb8f6_e3d7);
        assert_eq!(string_hash_storm_590(&[b'x'; 1023]), 0xa166_5f91);
        assert_eq!(string_hash_storm_590(&[b'x'; 1050]), 0xa166_5f91);
    }
}
