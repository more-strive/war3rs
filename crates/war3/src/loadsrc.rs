//! Game.dll 资源装载序剩余三支（E-0138，主契约 E-0132）。
//!
//! 三支=质量三态（`FUN_6f021140`：modeldetail 偏好驱动的 MPQ 覆盖档重开决策）、
//! teen 分支（`FUN_6f020e20` 中段的 `"(teen)"` 标记重开对，本机零样本死支）、
//! 版本门失败面（`FUN_6f029960/6f029930/6f0277c0`：版本闸→旗标归并→
//! `ui\startupstrings.txt` 按退出码行显示）；外加 Storm 错误日志回调对
//! （`FUN_6f029090/6f0291f0`）的常量与纯装配面。
//!
//! 本模块只落**静态契约与决策语义**：地址锚、数据表常量（字节级实测对
//! Game.dll .data/.rdata 直读复核）、闸序状态机。运行期行为（真开档/句柄真值/
//! 消息泵）不在本面；重开计划由调用方交给 [`crate::mpq::chain`]（E-0110）执行。
//!
//! 证据锚：`docs/evidence/e0132.md`（事实A/B/C/D）、
//! `evidence/summaries/e0127-loadsrc.txt`（断言 95/95，伪码直录 G 节）、
//! raw `out-20261111095454-e127a-loadsrc-nf77.json` /
//! `out-20261111100046-e127b-loadsrc2-5x7m.json`；
//! 装载序互证 E-0003/E-0044；偏好 id 6=modeldetail 见 E-0009/E-0032/E-0127
//! （`prefs` 侧已登记调用点与 `(u32)v<3` 守卫）。
//!
//! E-0232 面B 记录解码器（`font\font.*` 闸门记录读出后的混淆解除）在
//! [`codec`]：版本/语言闸的输入侧=解码物（见 `VersionGate::probe` 注记）。
//!
//! 对 E-0132 的三处字节级勘误（详见 e0138.md 勘误节）：
//! ① `FUN_6f029930` 合并=`0f 45 f7 cmovnz` 覆盖扫描，**末命中胜**（非「首个命中」）；
//! ② 名字指针表实为 **12 槽**（0x00..0x2c；槽 12 起指向开档槽区，非名表成员）；
//! ③ 幂等位/质量高槽/版本旗标对（`0x6fbb8000`/`0x6fbb8004`/`0x6fbb80e0`，及 teen
//!    槽 `0x6fbb8008/c`）落 .data **BSS 区**（节内偏移 ≥ SizeOfRawData=0x5f000，
//!    运行清零）——「文件初值 0xfffff/0xffffffff 哨兵」系取证按 VirtualSize 越界
//!    映射读到毗邻 _RDATA 首字节的伪影（值巧合同形），运行初值全 0、闸序语义不变。

use crate::pe::PeImage;

pub mod codec;
pub mod keyfold;
pub mod progress;

// ---------------------------------------------------------------------------
// 地址锚（Game.dll RVA；image_base 0x6f000000；E-0132 逐址登记）
// ---------------------------------------------------------------------------

/// 装载序主体 `FUN_6f020e20`（四档开档→Patch→teen→偏好读→质量三态）。
pub const FN_LOAD_MAIN: u32 = 0x2_0e20;
/// 质量三态 `FUN_6f021140`（幂等/关旧/覆盖档重开决策；thiscall ecx=偏好值）。
pub const FN_APPLY_QUALITY: u32 = 0x2_1140;
/// 版本闸主体 `0x29470`（序言后双连发 `0x6f029475→0x6f029960`、`0x6f02947a→0x6f029930`）。
pub const FN_VERSION_GATE: u32 = 0x2_9470;
/// 版本探测 `FUN_6f029960`（逐组查档→折叠 id 比对→旗标写）。
pub const FN_PROBE_VERSION: u32 = 0x2_9960;
/// 旗标直读 `FUN_6f029ba0`（`(&DAT_6fbb80e0)[ecx]`）。
pub const FN_FLAG_READ: u32 = 0x2_9ba0;
/// 旗标归并 `FUN_6f029930`（缓存 −1 直返；否则 cmovnz 覆盖扫描末命中胜）。
pub const FN_MERGE_FLAGS: u32 = 0x2_9930;
/// 失败显示 `FUN_6f0277c0`（startupstrings 按退出码行 → MessageBox 形状）。
pub const FN_FAIL_DISPLAY: u32 = 0x2_77c0;
/// Storm 错误日志回调 `FUN_6f029090`。
pub const FN_STORM_LOG_CALLBACK: u32 = 0x2_9090;
/// Storm 通知回调 `FUN_6f0291f0`（转发 `DAT_6fbe4238` vt+0xc，恒返 1）。
pub const FN_STORM_NOTIFY_CALLBACK: u32 = 0x2_91f0;
/// replay 自动存档支 `FUN_6f027480`（特码两值的去向；体未取证）。
pub const FN_REPLAY_AUTOSAVE: u32 = 0x2_7480;
/// hwnd 解析 `FUN_6f14d670`（0=全局/1=GetActiveWindow/2=GetForegroundWindow）。
pub const FN_RESOLVE_HWND: u32 = 0x14_d670;
/// 消息框 `FUN_6f14d980`（uType switch + caption 选通）。
pub const FN_MESSAGE_BOX: u32 = 0x14_d980;

/// 质量三态调用点：`mov ecx,[ebp-0xc]`（字节 `8b 4d f4`）紧邻 `call 0x21140`（E-0127/E-0132 字节锚）。
pub const CALL_APPLY_QUALITY_RVA: u32 = 0x2_0f42;
/// 版本闸→探测的第一调用点。
pub const CALL_PROBE_VERSION_RVA: u32 = 0x2_9475;
/// 版本闸→归并的第二调用点（背靠背）。
pub const CALL_MERGE_FLAGS_RVA: u32 = 0x2_947a;

// ---------------------------------------------------------------------------
// 名字指针表（事实B；12 槽字节实测，勘误②）
// ---------------------------------------------------------------------------

/// 名字指针表 VA（每项 4B 指针；空=NULL）。
pub const VA_NAME_TABLE: u32 = 0x6fb5_9000;
/// 名字指针表槽数（0x00..0x2c；槽 12 起指向开档槽区 0x6fbb7fe0 族，非名表成员）。
pub const NAME_TABLE_LEN: usize = 12;

/// 名字指针表 12 槽（探针 B 节 + 本窗字节直读双证）。
///
/// 槽位语义：0/1=基档（War3/War3X，pri=idx）；2/3=本地档族（仅 3=War3XLocal 装载，
/// pri 3）；4..7=质量覆盖档（4/5=low 对、6/7=med 对）；10/11=teen 对（t.mpq/tx.mpq）。
pub const NAME_TABLE: [Option<&str>; NAME_TABLE_LEN] = [
    Some("War3.mpq"),
    Some("War3X.mpq"),
    None,
    Some("War3XLocal.mpq"),
    Some("War3_low.mpq"),
    Some("War3X_low.mpq"),
    Some("War3_med.mpq"),
    Some("War3X_med.mpq"),
    None,
    None,
    Some("t.mpq"),
    Some("tx.mpq"),
];

/// 基档 flags（`Ordinal_266(名, idx, 2, 槽)`；E-0003/E-0044 装载序互证）。
pub const BASE_ARCHIVE_FLAGS: u32 = 2;
/// 本地档（War3XLocal）优先级 = 槽位 3。
pub const LOCAL_ARCHIVE_PRI: u32 = 3;
/// 补丁档名（装载序中为字面量直开，非名表引用）。
pub const PATCH_ARCHIVE_NAME: &str = "War3Patch.mpq";
/// 补丁档优先级/flags。
pub const PATCH_ARCHIVE_PRI: u32 = 8;
pub const PATCH_ARCHIVE_FLAGS: u32 = 6;

/// teen 标记文件名（`Ordinal_267("(teen)")` 探测；本机四档全 miss=死支，语料断言钉）。
pub const TEEN_MARKER: &str = "(teen)";
/// teen 重开对（逆序 i=2..1，pri=i+0x11，flags 6，槽 `&DAT_6fbb8008+(i-1)`）：
/// 先 tx.mpq（pri 0x13→槽 0x6fbb800c）、后 t.mpq（pri 0x12→槽 0x6fbb8008）。
pub const TEEN_PAIR: [TeenReopen; 2] = [
    TeenReopen {
        archive: "tx.mpq",
        priority: 0x13,
        slot_va: 0x6fbb_800c,
    },
    TeenReopen {
        archive: "t.mpq",
        priority: 0x12,
        slot_va: 0x6fbb_8008,
    },
];
pub const TEEN_FLAGS: u32 = 6;

/// teen 重开计划一条（数组序=伪码执行序：先 i=2 后 i=1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TeenReopen {
    pub archive: &'static str,
    pub priority: u32,
    /// 槽 VA（`&DAT_6fbb8008+(i-1)`）。
    pub slot_va: u32,
}

// ---------------------------------------------------------------------------
// 质量三态（事实A；FUN_6f021140 逐伪码转录）
// ---------------------------------------------------------------------------

/// 幂等位 VA（`DAT_6fbb8004`，存 v+1）。
///
/// **BSS 勘误（e0138 勘误③）**：`0x6fbb8000` 起落在 .data 的 BSS 区
/// （节内偏移 ≥ SizeOfRawData=0x5f000，磁盘无字节、装载清零），运行初值 **0**；
/// E-0132「文件初值 0xfffff / 0xffffffff 哨兵」系取证映射伪影（按 VirtualSize
/// 越界映射读到毗邻 _RDATA 首字节 `ff ff ff ff`/`ff ff 0f 00`，值巧合同形）。
/// 语义不变：0 ≠ v+1∈{1,2,3}，首次调用同样不短路。
pub const VA_QUALITY_IDEMPOTENT: u32 = 0x6fbb_8004;
/// 幂等位运行初值（BSS 零）。
pub const QUALITY_IDEMPOTENT_INIT: u32 = 0;
/// 低优先级覆盖档槽 VA（`0x6fbb7ffc`，非 X 档/pri 4；raw 区内，磁盘值 0）。
pub const VA_QUALITY_SLOT_LO: u32 = 0x6fbb_7ffc;
/// 高优先级覆盖档槽 VA（`0x6fbb8000`，X 档/pri 5；BSS 区，运行初值 0——
/// 见 [`VA_QUALITY_IDEMPOTENT`] 的勘误注）。
pub const VA_QUALITY_SLOT_HI: u32 = 0x6fbb_8000;
/// 质量覆盖档重开 flags。
pub const QUALITY_REOPEN_FLAGS: u32 = 6;
/// X 档（War3X_low/War3X_med）优先级（`iVar3=2` 起算 `iVar3+3`）。
pub const QUALITY_PRI_HI: u32 = 5;
/// 非 X 档（War3_low/War3_med）优先级（`iVar3` 递减后）。
pub const QUALITY_PRI_LO: u32 = 4;

/// modeldetail 偏好值域（调用方守卫 `(u32)v<3` 在 prefs 面 E-0127；本体不设守卫，
/// 输入域用枚举强制三值，杜绝越界猜测）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quality {
    /// v=0：low 覆盖档对。
    Low,
    /// v=1：med 覆盖档对。
    Medium,
    /// v=2：高画质，无覆盖档。
    High,
}

impl Quality {
    /// 偏好原始值（FUN_6f020e20 尾部读出的 modeldetail id 6 值）。
    pub fn raw(self) -> u32 {
        match self {
            Quality::Low => 0,
            Quality::Medium => 1,
            Quality::High => 2,
        }
    }
}

/// 一次覆盖档重开计划（`Ordinal_293(0, 名, pri, flags, &槽)` 五参的决策面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReopenPlan {
    /// 名表槽位（4..7）。
    pub name_slot: usize,
    pub archive: &'static str,
    pub priority: u32,
    pub flags: u32,
    /// 槽序：0=低优先级槽（0x6fbb7ffc）、1=高优先级槽（0x6fbb8000）。
    pub slot: usize,
}

/// `FUN_6f021140` 决策结果（槽真值更新属运行期 Storm 面，由调用方回填
/// [`QualityGate::note_reopen`]）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplyOutcome {
    /// 幂等位命中（`DAT_6fbb8004 == v+1`）——函数立即返回 1，无关旧无重开。
    pub short_circuit: bool,
    /// 关旧清单（执行序；原值非零的槽——含 `0xffffffff` 哨兵，原版字节行为：
    /// 循环体只判 `!= 0`，哨兵同被关）。
    pub closed_slots: Vec<usize>,
    /// 重开计划（执行序：先 pri 5 高槽、后 pri 4 低槽；NULL 槽跳过）。
    pub reopens: Vec<ReopenPlan>,
    /// 返回值语义（恒真：uVar2 初值 1，全跳过两轮也保持 1）。
    pub returns_one: bool,
}

/// 质量三态状态机（幂等位 + 两槽）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QualityGate {
    /// `DAT_6fbb8004`（存最近一次 v+1）。
    idempotent: u32,
    /// `[0]`=0x6fbb7ffc（低槽，raw 区磁盘 0）、`[1]`=0x6fbb8000（高槽，BSS 运行初值 0）。
    slots: [u32; 2],
}

impl Default for QualityGate {
    fn default() -> Self {
        Self::new()
    }
}

impl QualityGate {
    /// 运行初值态（低槽 raw 区磁盘 0；幂等位/高槽 BSS 清零——e0138 勘误③）。
    pub fn new() -> Self {
        QualityGate {
            idempotent: QUALITY_IDEMPOTENT_INIT,
            slots: [0, 0],
        }
    }

    /// 当前幂等位（`DAT_6fbb8004` 读值）。
    pub fn idempotent(&self) -> u32 {
        self.idempotent
    }

    /// 当前槽值。
    pub fn slot(&self, idx: usize) -> u32 {
        self.slots[idx]
    }

    /// `FUN_6f021140(ecx=v)` 全决策序（逐伪码）：
    ///
    /// 1. `idempotent == v+1` → 短路返 1；
    /// 2. 存 `v+1`；关旧两槽（`<0x6fbb8004` 上界恰 0x6fbb7ffc/0x6fbb8000），
    ///    非零即关（循环体只判 `!= 0`；运行初值全 0 时首调无旧可关）；
    /// 3. 重开两轮逆序（基名表[6]+v·2 递减）：NULL 跳过、否则计划一条并按位与累积；
    /// 4. 恒返 1。
    pub fn apply(&mut self, v: Quality) -> ApplyOutcome {
        let raw = v.raw();
        if self.idempotent == raw + 1 {
            return ApplyOutcome {
                short_circuit: true,
                closed_slots: Vec::new(),
                reopens: Vec::new(),
                returns_one: true,
            };
        }
        self.idempotent = raw + 1;

        // 关旧（执行序：低槽→高槽）。
        let mut closed_slots = Vec::new();
        for (i, s) in self.slots.iter_mut().enumerate() {
            if *s != 0 {
                closed_slots.push(i);
                *s = 0;
            }
        }

        // 重开两轮逆序（通用式：第一轮名表[5+2v] pri 5 高槽、第二轮名表[4+2v] pri 4 低槽）：
        // v=0→[5]/[4]（War3X_low/War3_low）、v=1→[7]/[6]（War3X_med/War3_med）、
        // v=2→[9]/[8]（均 NULL 跳过）。NULL 项不重开（返回值保持初值 1）。
        let mut reopens = Vec::new();
        for (name_slot, priority, slot) in [
            ((5 + raw * 2) as usize, QUALITY_PRI_HI, 1usize),
            ((4 + raw * 2) as usize, QUALITY_PRI_LO, 0usize),
        ] {
            if let Some(name) = NAME_TABLE[name_slot] {
                reopens.push(ReopenPlan {
                    name_slot,
                    archive: name,
                    priority,
                    flags: QUALITY_REOPEN_FLAGS,
                    slot,
                });
            }
        }

        ApplyOutcome {
            short_circuit: false,
            closed_slots,
            reopens,
            returns_one: true,
        }
    }

    /// 重开结果回填（运行期 `Ordinal_293` 第五参写槽；决策与执行分离）。
    pub fn note_reopen(&mut self, slot: usize, handle: u32) {
        self.slots[slot] = handle;
    }
}

// ---------------------------------------------------------------------------
// 版本门闸序（事实C；FUN_6f029960/6f029ba0/6f029930）
// ---------------------------------------------------------------------------

/// 版本阈值表 VA（`[1, 2]`）。
pub const VA_VERSION_THRESHOLDS: u32 = 0x6fb5_92c8;
/// 版本门名表 VA（两项指针→`["War3.mpq","War3X.mpq"]`，串即 0x6f950ae8 四元组表同源，E-0003）。
pub const VA_VERSION_ARCHIVE_NAMES: u32 = 0x6fb5_92d0;
/// 期望版本 id 表 VA（2 组×3 值）。
pub const VA_EXPECTED_VERSION_IDS: u32 = 0x6fb5_92d8;
/// 旗标对 VA（**BSS 区**，运行初值 (0,0)——磁盘无字节；结论与 E-0132 登记一致）。
pub const VA_VERSION_FLAGS: u32 = 0x6fbb_80e0;
/// 归并缓存 VA（`DAT_6fb592f4`，raw 区磁盘值 −1）。
pub const VA_MERGE_CACHE: u32 = 0x6fb5_92f4;

/// 版本阈值（组 0=War3/组 1=War3X）。
pub const VERSION_THRESHOLDS: [u32; 2] = [1, 2];
/// 版本门档名。
pub const VERSION_ARCHIVE_NAMES: [&str; 2] = ["War3.mpq", "War3X.mpq"];
/// 期望版本 id（三值任一**非零**相等即命中；组 1 第三值 0=哨兵永不命中）。
pub const EXPECTED_VERSION_IDS: [[u32; 3]; 2] = [[0xe, 0xf, 0x10], [0x12, 0x13, 0]];
/// 归并缓存文件初值。
pub const MERGE_CACHE_INIT: i32 = -1;

/// `FUN_6f029930` 末命中语义字节锚（`0x29949: cmovnz esi,edi`——覆盖式扫描；
/// E-0132「首个命中」勘误①的锁）。
pub const MERGE_CMOVNZ_BYTES: [u8; 3] = [0x0f, 0x45, 0xf7];
/// `FUN_6f029930` 序言字节锚（`mov esi,[DAT_6fb592f4]; cmp esi,-1; jne +0x1d`）。
pub const MERGE_PROLOGUE_BYTES: [u8; 12] = [
    0x56, 0x8b, 0x35, 0xf4, 0x92, 0xb5, 0x6f, 0x83, 0xfe, 0xff, 0x75, 0x1d,
];
/// 归并失败哨兵（`FUN_6f0277c0(0x104)` 的触发值；版本门专用退出码）。
pub const MERGE_FAILED_EXIT_CODE: u32 = 0x104;

/// 版本门状态机（旗标对 + 归并缓存）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionGate {
    /// `DAT_6fbb80e0[2]`（0=false/1=true；文件初值 (0,0)）。
    flags: [bool; 2],
    /// `DAT_6fb592f4`（−1=未算）。
    merge_cache: i32,
}

impl Default for VersionGate {
    fn default() -> Self {
        Self::new()
    }
}

impl VersionGate {
    /// 运行初值态（旗标对 BSS 清零；缓存 raw 区磁盘值 −1）。
    pub fn new() -> Self {
        VersionGate {
            flags: [false, false],
            merge_cache: MERGE_CACHE_INIT,
        }
    }

    /// 旗标读值（`FUN_6f029ba0`）。
    pub fn flag(&self, group: usize) -> bool {
        self.flags[group]
    }

    /// `FUN_6f029960` 单组闸序（逐伪码条件链；**任一条件不满足即不写旗标**，
    /// 保持原值）：
    ///
    /// 1. `Ordinal_289` 查档命中（`archive_hit`）；
    /// 2. 外门 `group < record_count`（**record_count=记录族到手的条数**：
    ///    font.gid=rec1、font.exp=rec2，E-0232 事实⑦⑧——原「版本 holder 数值域
    ///    未决」沿 E-0132 事实C④ 就此定案）；
    /// 3. 折叠版本 id ∈ 期望集（非零值比对；`FUN_6f0545c0` 折叠提取链已取证
    ///    E-0232 事实⑨，id 仍为注入输入——位级转录归消费刀）；
    /// 4. 全满足 → 旗标 = `record_count ≥ 阈值[group]`（CMP/SBB/INC=无符号 ≥）。
    ///
    /// 输入侧真身（E-0232 面B 消费刀，[`crate::loadsrc::codec`]）：记录先经
    /// `FUN_6f314ec0` 解码（srand(0x150b) 密钥流；ccd 密钥=同档首记录解码物），
    /// 语料解码物=26 字符 CD-Key 形串（gid=`444NJRRBRXVXE9G6TFCFMW68ZK`、
    /// exp=`X9K79PWXRK7YDPGTP84K24VGCD`）——`FUN_6f0545c0` 折叠链的 26 字符
    /// 输入域就此对合（事实⑨）；rec 的 0x20B 记录域=26 键符+NUL+零垫。
    pub fn probe(
        &mut self,
        group: usize,
        archive_hit: bool,
        record_count: u32,
        folded_version_id: u32,
    ) {
        if !archive_hit {
            return;
        }
        if (group as u32) >= record_count {
            return;
        }
        let hit = EXPECTED_VERSION_IDS[group]
            .iter()
            .any(|&want| want != 0 && want == folded_version_id);
        if !hit {
            return;
        }
        self.flags[group] = VERSION_THRESHOLDS[group] <= record_count;
    }

    /// `FUN_6f029930` 归并：缓存非 −1 直返不写回；−1 → 两旗标 cmovnz 覆盖扫描
    /// （**末命中胜**，勘误①）→ 写回。返回 −1 或命中组号。
    pub fn merged_result(&mut self) -> i32 {
        if self.merge_cache != MERGE_CACHE_INIT {
            return self.merge_cache;
        }
        let mut winner = MERGE_CACHE_INIT;
        for (i, &f) in self.flags.iter().enumerate() {
            if f {
                winner = i as i32;
            }
        }
        self.merge_cache = winner;
        winner
    }
}

// ---------------------------------------------------------------------------
// 失败面（事实C③；FUN_6f0277c0 + FUN_6f14d670/6f14d980）
// ---------------------------------------------------------------------------

/// startupstrings 档内路径（`Ordinal_279` 开档实参）。
pub const STARTUP_STRINGS_PATH: &str = "ui\\startupstrings.txt";
/// 行分隔参数 `&DAT_6f951dec` 的字节（`0a 0d 00`）。
///
/// 语义=**分隔字符集**（strpbrk 形）：语料实测换行为 CRLF（0d0a×6）、按 {0a,0d}
/// 集断行恰得 6 行；「序连串 "\n\r"」解释与 CRLF 语料矛盾（语义澄清，e0138.md）。
pub const LINE_DELIMITER_SET: &[u8] = b"\n\r";
/// 行读取上限（do-while `i<6`；code≥6 读满 6 行留末行）。
pub const STARTUP_MAX_LINES: usize = 6;
/// 行空回退常量（`strncpy` 0x27 预置）。
pub const FALLBACK_MESSAGE: &str = "Warcraft III was unable to initialize.";
/// 消息框 caption（`FUN_6f0277c0` 第二实参 "Warcraft III"）。
pub const FAIL_CAPTION: &str = "Warcraft III";

/// 行↔退出码互证表（E-0132 事实C③；索引=退出码）。
///
/// 版本门失败码 `0x104 ≥ 6` → 末行（行 5）；归档闸以码 3 调本面（E-0039）。
pub const EXIT_CODE_LINE_SUMMARY: [&str; 6] = [
    "already running",
    "DirectX init",
    "OpenGL init",
    "cannot open War3.mpq",
    "CD Key",
    "specific Windows language",
];

/// 按分隔字符集断行并跳连续分隔（读侧装配；Ordinal_504 逐字节体属 Storm 侧未取证）。
///
/// BOM 不在本函数职责（调用方剥）。
pub fn split_startup_lines(body: &str) -> Vec<&str> {
    let bytes = body.as_bytes();
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == 0x0a || bytes[i] == 0x0d {
            if i > start {
                out.push(&body[start..i]);
            }
            i += 1;
            while i < bytes.len() && (bytes[i] == 0x0a || bytes[i] == 0x0d) {
                i += 1;
            }
            start = i;
        } else {
            i += 1;
        }
    }
    if start < bytes.len() {
        out.push(&body[start..]);
    }
    out
}

/// `FUN_6f0277c0(ecx=code)` 的行选择语义（do-while 转录）：
///
/// 逐行读到第 `code` 行断出；`i<6` 上限——`code ≥ 6` 时读满 6 行，取末行；
/// 行不足取末个成功行；选出空行 → 回退 [`FALLBACK_MESSAGE`]。
pub fn select_startup_line<'a>(lines: &[&'a str], code: u32) -> &'a str {
    let n = lines.len().min(STARTUP_MAX_LINES);
    if n == 0 {
        return FALLBACK_MESSAGE;
    }
    let idx = (code as usize).min(n - 1);
    let picked = lines[idx];
    if picked.is_empty() {
        FALLBACK_MESSAGE
    } else {
        picked
    }
}

/// `FUN_6f14d670` hwnd 解析四支。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HwndSource {
    /// 0 → 全局 `DAT_6fbda9cc`。
    Global,
    /// 1 → `GetActiveWindow`。
    ActiveWindow,
    /// 2 → `GetForegroundWindow`。
    ForegroundWindow,
    /// 其他 → NULL。
    Null,
}

/// hwnd 解析（`FUN_6f14d670`：0=全局/1=ActiveWindow/2=ForegroundWindow/其他=NULL）。
pub fn resolve_hwnd_source(kind: u32) -> HwndSource {
    match kind {
        0 => HwndSource::Global,
        1 => HwndSource::ActiveWindow,
        2 => HwndSource::ForegroundWindow,
        _ => HwndSource::Null,
    }
}

/// `FUN_6f14d980` uType 映射（edx switch：0→0、1→1、2→4、3→3）。
pub fn map_message_utype(kind: u32) -> u32 {
    match kind {
        0 => 0,
        1 => 1,
        2 => 4,
        3 => 3,
        // switch 无 default 臂：初值 uType=0 保持（switch 落空路径，伪码直录）。
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// Storm 回调对（事实D；FUN_6f029090/6f0291f0 常量与装配）
// ---------------------------------------------------------------------------

/// 错误日志格式串（`Ordinal_578` 五元格式化）。
pub const STORM_LOG_FORMAT: &str = "%d : %s : %s(%d) : %s\n";
/// 日志写格式（`0x6f95193c` 字节实测 `"%s\0"`）。
pub const STORM_WRITE_FORMAT: &str = "%s";
/// replay 自动存档特码两值（补码 `0x85100000`/`0x85100084`，即伪码十进制
/// `-0x7af00000`/`-0x7aefff7c`；命中 → `FUN_6f027480`）。
pub const SPECIAL_REPLAY_CODES: [i32; 2] = [-0x7af0_0000i32, -0x7aef_ff7ci32];

/// 是否 replay 自动存档特码。
pub fn is_replay_special(code: i32) -> bool {
    SPECIAL_REPLAY_CODES.contains(&code)
}

/// `FUN_6f029090` 日志行装配（`Ordinal_578(buf, 0x104, fmt, 五元)` 纯格式面；
/// IO（懒开/写/flush）属运行期未实现面）。
pub fn format_storm_log(code: i32, facility: &str, file: &str, line: i32, message: &str) -> String {
    format!("{code} : {facility} : {file}({line}) : {message}\n")
}

// ---------------------------------------------------------------------------
// Game.dll 数据面直读（测试锚供源；与常量表互证）
// ---------------------------------------------------------------------------

/// 映像某 VA 读一个 u32（`read` 以节 RVA 寻址——loader.rs 同口径；越节返回 None）。
fn read_u32_at_va(image: &PeImage<'_>, va: u32) -> Option<u32> {
    let rva = va.checked_sub(image.image_base())?;
    let b = image.read(rva, 4)?;
    Some(u32::from_le_bytes(b.try_into().ok()?))
}

/// 映像某 VA 读 NUL 结尾 ASCII 串（最长 64B 截断；非 ASCII 字节原样入串）。
fn read_cstr_at_va(image: &PeImage<'_>, va: u32) -> Option<String> {
    let rva = va.checked_sub(image.image_base())?;
    let blob = image.read(rva, 64)?;
    let end = blob.iter().position(|&b| b == 0).unwrap_or(blob.len());
    Some(String::from_utf8_lossy(&blob[..end]).into_owned())
}

/// 名字指针表 12 槽直读（NULL 槽保留为 None；指针越节读不出也归 None——
/// 测试侧对常量表逐槽断言）。
pub fn read_name_table(image: &PeImage<'_>) -> Vec<Option<String>> {
    (0..NAME_TABLE_LEN)
        .map(|i| {
            let ptr = read_u32_at_va(image, VA_NAME_TABLE + (i * 4) as u32)?;
            if ptr == 0 {
                return None;
            }
            read_cstr_at_va(image, ptr)
        })
        .collect()
}

/// 版本门数据面直读（阈值/期望 id/缓存初值；与常量互证）。
///
/// 旗标对 `VA_VERSION_FLAGS` 落 BSS 区（磁盘无字节、运行清零），不在直读面——
/// 初值以 [`VersionGate::new`] 表达（e0138 勘误③同款口径）。
pub fn read_version_tables(image: &PeImage<'_>) -> Option<([u32; 2], [[u32; 3]; 2], i32)> {
    let mut thresholds = [0u32; 2];
    for (i, t) in thresholds.iter_mut().enumerate() {
        *t = read_u32_at_va(image, VA_VERSION_THRESHOLDS + (i * 4) as u32)?;
    }
    let mut expected = [[0u32; 3]; 2];
    for (g, row) in expected.iter_mut().enumerate() {
        for (k, cell) in row.iter_mut().enumerate() {
            *cell = read_u32_at_va(image, VA_EXPECTED_VERSION_IDS + ((g * 3 + k) * 4) as u32)?;
        }
    }
    let cache = read_u32_at_va(image, VA_MERGE_CACHE)? as i32;
    Some((thresholds, expected, cache))
}
