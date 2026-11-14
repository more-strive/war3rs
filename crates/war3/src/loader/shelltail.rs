//! War3.exe 壳尾部与 Game.dll 闸门记录源静态面（E-0232）。
//!
//! 覆盖五块证据：
//! ① **CRT 退出门控**：`0x46c214`（主返回值槽）/`0x46c218`（managedapp 形标志，
//!    写站宿主=`_initterm_e` 表1 首成员 0x44a0 体内联 PE 自检：MZ→PE→0x10b→
//!    目录数>14→COM 描述符≠0→setne）/`0x46c210`（has_cctor 形标志，写站=启动体
//!    `[0x476e40]==1` 重入臂）；本语料静态取值 (0,0) ⇒ GameMain 返回值（恒 0）
//!    → `exit(0)`。
//! ② **blizzard.ax 降级支**四态：读失败/摘要不等/装载失败/取址失败——全部静默
//!    汇聚到 Game.dll 装载，无 MessageBox；h4 无第二比较点。
//! ③ **初始化器表**：`_initterm_e` 表1（3 项）与 `_initterm` 表2（88 槽 87 非零，
//!    82 含 `call 0x4469`、5 个 SSE 浮点全局初始化器=非注册形）。
//! ④ **BN CheckRevision/ExtraWork 装载宿主死码负证据**（三面零引用）。
//! ⑤ **Game.dll 闸门记录源**：`font\font.gid/.exp/.clh/.ccd`（版本/语言闸输入）
//!    + `srand(0x150b)` 解码密钥流（msvcr120 rand=LCG，字节级钉定）。
//!
//! 只做静态结构读取与决策模型；不做运行期行为推断。坐标：RVA（`loader` 同口径）。

use crate::loader::LoadError;
use crate::pe::PeImage;

// ---------------------------------------------------------------------------
// ① CRT 退出门控（E-0232 事实①）
// ---------------------------------------------------------------------------

/// 主返回值槽（GameMain 返回值落此；双写一读=E-0154）。
pub const FLAG_MAINRET_RVA: u32 = 0x46c214;
/// managedapp 形标志（COM 描述符目录非空）。
pub const FLAG_MANAGED_RVA: u32 = 0x46c218;
/// has_cctor 形标志（启动状态机重入臂）。
pub const FLAG_CCTOR_RVA: u32 = 0x46c210;
/// `0x46c218` 写指令 RVA（`a3` 形；disp 位 0x44e9）。
pub const MANAGED_WRITE_INSN_RVA: u32 = 0x44e8;
/// `0x46c210` 写指令 RVA（`89 35` 形；disp 位 0x4648）。
pub const CCTOR_WRITE_INSN_RVA: u32 = 0x4646;
/// `0x46c218` 写站宿主（`_initterm_e` 表1 首成员；体内联 PE 自检）。
pub const MANAGED_CHECK_HOST_RVA: u32 = 0x44a0;
/// 宿主体首指令锚（`mov eax, 0x5a4d`）。
pub const MANAGED_CHECK_HOST_PROLOGUE: [u8; 5] = [0xb8, 0x4d, 0x5a, 0x00, 0x00];
/// 宿主体内 `mov [0x46c218], eax`（`a3 18 c2 46 00`）。
pub const MANAGED_WRITE_BYTES: [u8; 5] = [0xa3, 0x18, 0xc2, 0x46, 0x00];
/// `0x46c210` 写站上下文锚（`89 35 10 c2 46 00`）。
pub const CCTOR_WRITE_BYTES: [u8; 6] = [0x89, 0x35, 0x10, 0xc2, 0x46, 0x00];

/// CRT 退出门控读数：三槽的 `.text` disp32 引用位（RVA）与两个判据位。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrtExitGate {
    /// `0x46c214` 引用位（写 2+读 1=E-0154）。
    pub mainret_refs: Vec<u32>,
    /// `0x46c218` 引用位（写 1+cmp 2）。
    pub managed_refs: Vec<u32>,
    /// `0x46c210` 引用位（写 1+cmp 1）。
    pub cctor_refs: Vec<u32>,
    /// `0x46c218` 写指令位（= [`MANAGED_WRITE_INSN_RVA`]）。
    pub managed_write: u32,
    /// `0x46c210` 写指令位（= [`CCTOR_WRITE_INSN_RVA`]）。
    pub cctor_write: u32,
}

/// disp32 扫描：`.text` 内 4 字节等值命中位（RVA）。
fn disp32_refs(image: &PeImage<'_>, va: u32) -> Result<Vec<u32>, LoadError> {
    let (blob, base) = super::text_span(image)?;
    let pat = va.to_le_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 4 <= blob.len() {
        if &blob[i..i + 4] == &pat {
            out.push(base + i as u32);
        }
        i += 1;
    }
    Ok(out)
}

/// 读 CRT 退出门控三槽引用全景并校验写站唯一性（一处不符即 [`LoadError`]）。
pub fn observe_crt_exit(image: &PeImage<'_>) -> Result<CrtExitGate, LoadError> {
    let shape = |what: &'static str, at: u32| LoadError::Shape { what, at };
    let mainret_refs = disp32_refs(image, FLAG_MAINRET_RVA)?;
    let managed_refs = disp32_refs(image, FLAG_MANAGED_RVA)?;
    let cctor_refs = disp32_refs(image, FLAG_CCTOR_RVA)?;
    if mainret_refs.len() != 3 {
        return Err(LoadError::Pattern {
            what: "E-0232：0x46c214 引用数（E-0154 双写一读=3）",
            found: mainret_refs.len(),
        });
    }
    // 写站唯一性：0x46c218 写=`a3`（前缀 1B）；0x46c210 写=`89 35`（前缀 2B）。
    let managed_writes: Vec<u32> = managed_refs
        .iter()
        .copied()
        .filter(|&r| image.read(r - 1, 1).map(|b| b[0]) == Some(0xa3))
        .collect();
    let cctor_writes: Vec<u32> = cctor_refs
        .iter()
        .copied()
        .filter(|&r| {
            image
                .read(r - 2, 2)
                .map(|b| b == [0x89, 0x35])
                .unwrap_or(false)
        })
        .collect();
    if managed_writes != [MANAGED_WRITE_INSN_RVA + 1] {
        return Err(shape(
            "E-0232：0x46c218 写站唯一=0x44e8",
            MANAGED_WRITE_INSN_RVA,
        ));
    }
    if cctor_writes != [CCTOR_WRITE_INSN_RVA + 2] {
        return Err(shape(
            "E-0232：0x46c210 写站唯一=0x4646",
            CCTOR_WRITE_INSN_RVA,
        ));
    }
    // 宿主锚：首指令与写指令字节。
    if image.read(MANAGED_CHECK_HOST_RVA, 5) != Some(&MANAGED_CHECK_HOST_PROLOGUE[..]) {
        return Err(shape("E-0232：0x44a0 宿主首指令锚", MANAGED_CHECK_HOST_RVA));
    }
    if image.read(MANAGED_WRITE_INSN_RVA, 5) != Some(&MANAGED_WRITE_BYTES[..]) {
        return Err(shape("E-0232：0x44e8 写指令字节锚", MANAGED_WRITE_INSN_RVA));
    }
    if image.read(CCTOR_WRITE_INSN_RVA, 6) != Some(&CCTOR_WRITE_BYTES[..]) {
        return Err(shape("E-0232：0x4646 写指令字节锚", CCTOR_WRITE_INSN_RVA));
    }
    Ok(CrtExitGate {
        mainret_refs,
        managed_refs,
        cctor_refs,
        managed_write: MANAGED_WRITE_INSN_RVA,
        cctor_write: CCTOR_WRITE_INSN_RVA,
    })
}

/// managedapp 形标志的**本映像静态取值**（0x44a0 内联自检判据）：
/// 数据目录 14（COM 描述符）非空 ⇒ true。
pub fn managed_app_flag(image: &PeImage<'_>) -> bool {
    image.data_dir(14) != (0, 0)
}

/// CRT 退出路由（启动体两尾的决策模型；字节面=E-0049 事实③）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrtExitRoute {
    /// `!managed` → 正常尾 `exit(mainret)` / 异常尾 `_exit(mainret)`。
    Terminate { code: u32, exception_path: bool },
    /// managed 且无 cctor → `_cexit()` 后以 mainret 返回。
    CexitReturn { mainret: u32 },
}

/// 决策：`if (!managed) exit/_exit(mainret); if (!cctor) _cexit(); return mainret`。
pub fn crt_exit_route(
    managed: bool,
    cctor: bool,
    mainret: u32,
    exception_path: bool,
) -> CrtExitRoute {
    if !managed {
        return CrtExitRoute::Terminate {
            code: mainret,
            exception_path,
        };
    }
    if !cctor {
        return CrtExitRoute::CexitReturn { mainret };
    }
    CrtExitRoute::CexitReturn { mainret }
}

// ---------------------------------------------------------------------------
// ② blizzard.ax 降级支（E-0232 事实④）
// ---------------------------------------------------------------------------

/// 读失败判位（`test eax,eax; je 0x2338`——ptr==0 跳释放，SHA1 走空输入）。
pub const DEGRADE_READ_TEST_RVA: u32 = 0x2323;
/// 摘要比较不等跳转（`jne 0x237e`）。
pub const DEGRADE_DIGEST_JNE_RVA: u32 = 0x2347;
/// LoadLibraryA 失败跳转（`je 0x237e`）。
pub const DEGRADE_LOAD_JE_RVA: u32 = 0x2363;
/// GetProcAddress 失败跳转（`je 0x2377`，跳注册但仍 FreeLibrary）。
pub const DEGRADE_PROC_JE_RVA: u32 = 0x2373;
/// 降级汇聚点（= `push "Game.dll"`）。
pub const DEGRADE_CONVERGE_RVA: u32 = 0x237e;
/// h4 立即数（第 5 dword 0xdeeefc6a 小端；全 `.text` 唯一=桩内写入点）。
pub const H4_IMMEDIATE: [u8; 4] = [0x6a, 0xfc, 0xee, 0xde];

/// blizzard.ax 分支路径（四态；全部静默继续 Game.dll 装载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlizzardAxPath {
    /// Storm!279 读失败：不释放、SHA1(空)→不等→跳过装载。
    NoFile,
    /// 摘要不等：跳过 LoadLibrary。
    DigestMismatch,
    /// 指纹命中且 LoadLibrary 成功，但 GetProcAddress 失败：不注册、仍 FreeLibrary。
    LoadedWithoutRegister,
    /// LoadLibrary + GetProcAddress + DllRegisterServer 全成。
    Registered,
}

/// 分支模型（输入=四段判定的布尔；返回值恒「继续装载 Game.dll」）。
pub fn blizzard_ax_path(
    read_ok: bool,
    digest16_eq: bool,
    load_ok: bool,
    proc_ok: bool,
) -> BlizzardAxPath {
    if !read_ok {
        return BlizzardAxPath::NoFile;
    }
    if !digest16_eq {
        return BlizzardAxPath::DigestMismatch;
    }
    if !load_ok {
        return BlizzardAxPath::DigestMismatch; // 0x2363 je 0x237e：与摘要不等同汇聚
    }
    if !proc_ok {
        return BlizzardAxPath::LoadedWithoutRegister;
    }
    BlizzardAxPath::Registered
}

// ---------------------------------------------------------------------------
// ③ 初始化器表（E-0232 事实⑤）
// ---------------------------------------------------------------------------

/// `_initterm_e` 表1 区间（VA 域：3 项；首成员=0x4044a0 宿主）。
pub const INITTERM_E_RANGE: (u32, u32) = (0x45c960, 0x45c970);
/// `_initterm` 表2 区间（VA 域：88 槽 87 非零；首项=0x404559）。
pub const INITTERM_RANGE: (u32, u32) = (0x45c7fc, 0x45c95c);
/// 表2 五个非注册形成员（SSE `movss/divss` 浮点全局初始化器；无析构故无 atexit）。
pub const SSE_INITIALIZER_ENTRIES: [u32; 5] = [0x4012e0, 0x401320, 0x401360, 0x4016c0, 0x401f30];
/// SSE 初始化器入口形锚（`f3 0f 10 05 <disp32>`）。
pub const SSE_INITIALIZER_PROLOGUE: [u8; 4] = [0xf3, 0x0f, 0x10, 0x05];
/// RTC 终结器（0x404e3a）遍历区间：空（本档零动作）。
pub const RTC_WALK_RANGE: (u32, u32) = (0x462074, 0x462074);

/// 读初始化器两表的非零成员（区间常量为 VA 域，内部换算 RVA；成员返回 VA）。
pub fn initterm_entries(image: &PeImage<'_>) -> Result<(Vec<u32>, Vec<u32>), LoadError> {
    let base = image.image_base();
    let read_table = |(lo, hi): (u32, u32)| -> Result<Vec<u32>, LoadError> {
        let mut out = Vec::new();
        let mut va = lo;
        while va < hi {
            let v = image.read_u32(va - base).ok_or(LoadError::Shape {
                what: "E-0232：初始化器表读数",
                at: va,
            })?;
            if v != 0 {
                out.push(v);
            }
            va += 4;
        }
        Ok(out)
    };
    Ok((read_table(INITTERM_E_RANGE)?, read_table(INITTERM_RANGE)?))
}

/// 表2 中 SSE 浮点初始化器入口（按入口形锚分类）。
pub fn sse_initializer_entries(image: &PeImage<'_>, table2: &[u32]) -> Vec<u32> {
    table2
        .iter()
        .copied()
        .filter(|&va| {
            image
                .read(va - image.image_base(), 4)
                .map(|b| b == SSE_INITIALIZER_PROLOGUE)
                .unwrap_or(false)
        })
        .collect()
}

// ---------------------------------------------------------------------------
// ④ BN 装载宿主死码负证据（E-0232 事实⑥）
// ---------------------------------------------------------------------------

/// BN CheckRevision/ExtraWork 装载宿主（静态不可达死码孤岛；三面零引用）。
pub const BN_LOADER_HOSTS: [u32; 2] = [0x31040, 0x311f0];
/// 装载名构造体（仅被岛内 0x3110f/0x31287 调用）。
pub const BN_NAME_BUILDER_RVA: u32 = 0x30a80;

/// 原始映像 4 字节等值扫描（函数指针引用保守上界；命中返回文件偏移）。
pub fn pointer_references(data: &[u8], va: u32) -> Vec<usize> {
    let pat = va.to_le_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 4 <= data.len() {
        if &data[i..i + 4] == &pat {
            out.push(i);
        }
        i += 1;
    }
    out
}

// ---------------------------------------------------------------------------
// ⑤ Game.dll 闸门记录源（E-0232 事实⑦⑧）
// ---------------------------------------------------------------------------

/// 版本/语言闸记录源四名（Game.dll .rdata 0x6f987fe4..0x6f988014）。
pub const GATE_RECORD_NAMES: [&str; 4] = [
    "font\\font.gid",
    "font\\font.exp",
    "font\\font.clh",
    "font\\font.ccd",
];
/// 四名常量 VA（与 [`GATE_RECORD_NAMES`] 同序）。
pub const GATE_RECORD_NAME_VAS: [u32; 4] = [0x6f987fe4, 0x6f987ff4, 0x6f988004, 0x6f988014];
/// 标记串（="nobugs" 逆序；事实性死出参，见 e0232.md 事实⑧）。
pub const GATE_MARKER: &str = "sgubon";
/// 期望表（组 0=War3.mpq/rec1(gid)、组 1=War3X.mpq/rec2(exp)）。
pub const GATE_EXPECTED_IDS: [[u32; 3]; 2] = [[0xe, 0xf, 0x10], [0x12, 0x13, 0]];
/// 阈值表（旗标条件=期望命中 ∧ `count ≥ threshold`，无符号 ≥）。
pub const GATE_THRESHOLDS: [u32; 2] = [1, 2];
/// 记录档每件长度（=8+0x40，解码器尺寸门）。
pub const GATE_RECORD_FILE_SIZE: u32 = 72;
/// 解码密钥种子（FUN_6f314e50 `srand(0x150b)`）。
pub const GATE_KEY_SEED: u32 = 0x150b;
/// 密钥缓冲长（0x13 有效字节+尾 NUL）。
pub const GATE_KEY_LEN: usize = 0x14;
/// msvcr120 rand LCG（字节级钉定：`imul 0x343fd`/`add 0x269ec3`/`shr 0x10`/`and 0x7fff`）。
pub const RAND_MUL: u32 = 0x343fd;
pub const RAND_ADD: u32 = 0x269ec3;

/// msvcr120 `rand()` 单步：`(h*0x343fd+0x269ec3)` 态推进，返回 `(h>>16)&0x7fff`。
pub fn rand_next(state: u32) -> (u32, u32) {
    let h = state.wrapping_mul(RAND_MUL).wrapping_add(RAND_ADD);
    (h, (h >> 16) & 0x7fff)
}

/// FUN_6f314e50 密钥流：`srand(seed)` 后取 rand 低 8 位非零者填 0x13 字节+尾 NUL。
pub fn gate_prng_key(seed: u32) -> [u8; GATE_KEY_LEN] {
    let mut out = [0u8; GATE_KEY_LEN];
    let mut h = seed;
    let mut n = 0;
    while n < GATE_KEY_LEN - 1 {
        let (nh, r) = rand_next(h);
        h = nh;
        let b = (r & 0xff) as u8;
        if b != 0 {
            out[n] = b;
            n += 1;
        }
    }
    out
}
