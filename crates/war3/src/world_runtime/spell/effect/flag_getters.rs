//! U-S20 第六批：`vt+0x42c` 逐类常量旗取值器＋槽值表＋`vt+0x430` 挂 Buff 通道
//! （转录级闭合，E-0310 增补八）。
//!
//! **定位**：`CAbility*` 家族 `vt+0x42c`（slot267）＝逐类「常量旗」取值器槽——微体
//! `mov eax,<imm32>; ret` 群（6 类）＋3B 零返体＋唯一非微体 Ablo 36B 特例（bit20 门＋
//! 事件订阅）；`vt+0x430`＝挂 Buff 工厂槽（AHtc/AOws/AUfn 三体体级＋其余类槽值）。
//! BATTLE-TAIL443-EV（battle 台账 R443）11 体转录与 16 类槽值表的消费落码。
//!
//! **证据锚**：
//! - `docs/evidence/e0310.md` 增补八：extent/站点/槽值表 16 类（探针 Q5 全钉）、
//!   四体四形槽位矩阵、勘正候选⑤（AUfn 旗 `0x40` 被微体忽略·dt 位掩码第 2 参＝
//!   `vt+0x42c` 返值 `0x200`）；caller 普查 11 体全镜像零 E8/E9 直调站（纯 vt 间接形）；
//! - 摘要 `evidence/summaries/battle-tail443-ev.txt`（6,897B，sha256
//!   `6b6c509000611d01…` 121/121 PASS）；探针源
//!   `evidence/parsers/probe_battle_tail443_ev.py`（extent/sha 全值）。
//! - 查库 join（只引不重证）：`0x6f46f440`（FindAbility·E-0310）、`0x6f3f74d0`/
//!   `0x6f3f7530`（DataC/DataD·E-0309）、`0x6f3cdc00`（记录）、`0x6f5e38f0`（V37–V38）。
//!
//! **转录说明**：动作序＝真字节调用序；「语义候选」＝字节形态定谳、业务语义待运行期
//! 面。vtable 短界观察＝三类 vtable 在部分槽位读到 RTTI 类名串（`'CMis'`/`'CAbi'`）＝
//! **越界形态**（该类未实现该槽·表列槽号非全类有效）。**零执行向量**（仅静态转录）。
//!
//! **显式未决**：`0x6f57b8f0`/`0x6f511f10`/`0x6f4b8db0`/`0x6f54fb00`/`0x6f483a10`/
//! `0x6f483890`/`0x6f043700`/`0x6fb593a0` 八新登记面体级；`0x6f4d2b70`（AOcl 挂 Buff
//! 体）与其余五类挂 Buff 体余量（增补八沿留⑤）；BSS `0x6fbb81d4` 运行期值；全链
//! 执行向量（运行期他机）。

// ==== vt+0x42c 微体群与 Ablo 特例（Q0/Q4 钉）====

/// 微体取值器行（`mov eax,<imm32>; ret` 6B/2 条；`constant`＝imm32；`None`＝3B 零返体）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlagGetter {
    /// 类 fourCC。
    pub four_cc: &'static str,
    /// 体入口。
    pub addr: u32,
    /// extent 字节数。
    pub size: u32,
    /// extent 指令数。
    pub insns: u32,
    /// 恒返常量（`None`＝`xor eax,eax; ret` 3B/2 条）。
    pub constant: Option<u32>,
    /// extent sha256（探针源机械值）。
    pub sha: &'static str,
}

/// 微体群七体＋AOcl 零返体（字节级同构对：AHtb≡AHtc/AOws 共用体、AUdc≡AHhb——
/// sha 两两相同＝真字节级）。
pub const FLAG_GETTERS: &[FlagGetter] = &[
    FlagGetter {
        four_cc: "ANfb",
        addr: 0x6F56_D490,
        size: 6,
        insns: 2,
        constant: Some(0x100),
        sha: "25ff45d2bdbdad46ccf283e963949d7cec8227add86b092e7b66b7a2b480a8f6",
    },
    FlagGetter {
        four_cc: "AUfn",
        addr: 0x6F56_D4A0,
        size: 6,
        insns: 2,
        constant: Some(0x200),
        sha: "d0f2091217f5955af9c639b7911ef3580225445cca8a16c35058b55d003c8b43",
    },
    FlagGetter {
        four_cc: "AHtb",
        addr: 0x6F56_D4B0,
        size: 6,
        insns: 2,
        constant: Some(0x8000),
        sha: "5b5cbb49213cf9550748053f6a76871e915421f273441673e5d2e7133854b4b6",
    },
    FlagGetter {
        four_cc: "AHtc",
        addr: 0x6F56_D4C0,
        size: 6,
        insns: 2,
        constant: Some(0x8000),
        sha: "5b5cbb49213cf9550748053f6a76871e915421f273441673e5d2e7133854b4b6",
    },
    FlagGetter {
        four_cc: "AOws",
        addr: 0x6F56_D4C0,
        size: 6,
        insns: 2,
        constant: Some(0x8000),
        sha: "5b5cbb49213cf9550748053f6a76871e915421f273441673e5d2e7133854b4b6",
    },
    FlagGetter {
        four_cc: "AUdc",
        addr: 0x6F5D_C650,
        size: 6,
        insns: 2,
        constant: Some(0x1),
        sha: "2db31f4e09597946e56e859813bfdad7046d457c32332c3a882654d1e3ffdf67",
    },
    FlagGetter {
        four_cc: "AHhb",
        addr: 0x6F5D_C660,
        size: 6,
        insns: 2,
        constant: Some(0x1),
        sha: "2db31f4e09597946e56e859813bfdad7046d457c32332c3a882654d1e3ffdf67",
    },
    FlagGetter {
        four_cc: "AOcl",
        addr: 0x6F4B_F1D0,
        size: 3,
        insns: 2,
        constant: Some(0),
        sha: "4bc724f3b1d0caf4fe369c18cba3102e6c4ea057f63fe1587e3973134a7f755e",
    },
];

/// Ablo 取值器（唯一非微体；`[0x6f4050e0,0x6f405104)` 36B/10 条·sha 探针源机械值）。
pub const ABLO_FLAG_GETTER: u32 = 0x6F40_50E0;
/// Ablo extent sha256。
pub const ABLO_FLAG_GETTER_SHA: &str =
    "8b8a1740b2d0a5bf1a05e4cc6c81eb3f10d58ecdff0751dc68aa1983c48fb074";
/// bit20 门掩码（`test dword ptr [ecx+0x20], 0x100000` 站 `0x6f4050e0`）。
pub const ABLO_BIT20_MASK: u32 = 0x10_0000;
/// 新事件码 `0xd01c2`（在库首钉；`push 0xd01c2` 站 `0x6f4050ee`）。
pub const ABLO_EVENT_CODE: u32 = 0xD01C2;
/// 订阅表槽（`push 0x6fb593a0`；新登记面）。
pub const ABLO_SUBSCRIBE_TABLE: u32 = 0x6FB5_93A0;
/// 订阅原语 `0x6f043700`（新登记面；`this = ecx + 0x124`）。
pub const FN_EVENT_SUBSCRIBE: u32 = 0x6F04_3700;
/// 订阅目标的自身偏移（`add ecx, 0x124`）。
pub const ABLO_SELF_OFF: u32 = 0x124;

/// Ablo 取值器的两臂（真字节 10 条：`jne 0x6f405103` 非零直落 `ret`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbloFlagOutcome {
    /// bit20 置位：无订阅直接返回（`jne` 短路；增补八记「非零即 ret 0」语义候选）。
    Bit20Set,
    /// bit20 为零：订阅 `0x6f043700(ecx+0x124, 0x6fb593a0, 0xd01c2, this, 0, 0)` 后返回
    /// （eax＝订阅原语返回值透传）。
    Subscribe,
}

/// Ablo 取值器 bit20 门（`self_flags`＝`[this+0x20]` 位域）。
pub fn ablo_flag_outcome(self_flags: u32) -> AbloFlagOutcome {
    if self_flags & ABLO_BIT20_MASK != 0 {
        AbloFlagOutcome::Bit20Set
    } else {
        AbloFlagOutcome::Subscribe
    }
}

// ==== 槽值表 16 类（探针 Q5 全钉）====

/// `vt+0x42c` 逐类槽值表（16 类·槽值＝体入口；AHbz＝`0x6f3dccc0` CanCommitEffect
/// **继承基类槽**＝E-0310 `vt+0x394` 定谳值）。
pub const VT42C_SLOT_TABLE: &[(&str, u32)] = &[
    ("AHbz", 0x6F3D_CCC0),
    ("AHtb", 0x6F56_D4B0),
    ("ANfb", 0x6F56_D490),
    ("AUdc", 0x6F5D_C650),
    ("AHtc", 0x6F56_D4C0),
    ("AOws", 0x6F56_D4C0),
    ("AUfn", 0x6F56_D4A0),
    ("AOcl", 0x6F4B_F1D0),
    ("Ablo", 0x6F40_50E0),
    ("Aply", 0x6F5C_5770),
    ("AHwe", 0x6F03_8BB0),
    ("AOsf", 0x6F03_8BA0),
    ("AOsh", 0x6F4F_C810),
    ("AUcs", 0x6F4F_C6F0),
    ("AHhb", 0x6F5D_C660),
];

/// `vt+0x430` 槽值表（9 类在库钉值；AHwe/AOsf 值同址交叉＝`0x6f038ba0` 双属，探针原样）。
pub const VT430_SLOT_TABLE: &[(&str, u32)] = &[
    ("AHtc", 0x6F56_2000),
    ("AOws", 0x6F56_1D10),
    ("AUfn", 0x6F56_1B30),
    ("AOcl", 0x6F4D_2B70),
    ("Ablo", 0x6F40_50C0),
    ("Aply", 0x6F5C_5750),
    ("AHwe", 0x6F03_8BA0),
    ("AOsh", 0x6F4E_BAF0),
    ("AUcs", 0x6F4A_9210),
];

/// vtable 短界越界观察（三类·`(fourCC, 槽, 读到的 ASCII)`）：该类未实现该槽＝表列
/// 槽号非全类有效（越界读到相邻 RTTI 类名串）。
pub const VTABLE_SHORT_BOUNDS: &[(&str, u32, u32)] = &[
    ("ANfb", 0x430, 0x7369_4D43), // 'CMis'
    ("AUdc", 0x430, 0x6962_4143), // 'CAbi'
    ("AEbl", 0x42C, 0x6962_4143), // 'CAbi'
];

/// 查 `vt+0x42c` 槽值（按 fourCC）。
pub fn vt42c_slot(four_cc: &str) -> Option<u32> {
    VT42C_SLOT_TABLE
        .iter()
        .find(|(cc, _)| *cc == four_cc)
        .map(|(_, v)| *v)
}

/// 查 `vt+0x430` 槽值（按 fourCC）。
pub fn vt430_slot(four_cc: &str) -> Option<u32> {
    VT430_SLOT_TABLE
        .iter()
        .find(|(cc, _)| *cc == four_cc)
        .map(|(_, v)| *v)
}

// ==== vt+0x430 挂 Buff 三体（S 站序；四体四形槽位矩阵）====

/// AHtc 挂 Buff 体（`[0x6f562000,0x6f562133)` 307B/118 条·`ret 4`）。
pub const FN_BUFF_AHTC: u32 = 0x6F56_2000;
/// AOws 挂 Buff 体（`[0x6f561d10,0x6f561e12)` 258B/101 条·`ret 4`）。
pub const FN_BUFF_AOWS: u32 = 0x6F56_1D10;
/// AUfn 挂 Buff 体（`[0x6f561b30,0x6f561c15)` 229B/93 条·`ret 4`）。
pub const FN_BUFF_AUFN: u32 = 0x6F56_1B30;

/// 挂 Buff 体动作（顺序＝真字节调用序；`slot`＝施加路径的虚槽偏移）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuffApplyStep {
    /// DataC `0x6f3f74d0`（仅 AHtc；后续 `xor eax,0x80000000` 取负）。
    DataCNeg,
    /// DataD `0x6f3f7530`（仅 AHtc；后续取负）。
    DataDNeg,
    /// 存活谓词批量循环（仅 AHtc：`ucomiss [0x6fbb81d4]`＋lahf/test ah,0x44 惯式）。
    HeroLoop,
    /// 记录 `0x6f3cdc00`（仅 AHtc）。
    Record,
    /// ID 工厂（AHtc `0x6f57b8f0`／AOws `0x6f511f10`／AUfn `0x6f4b8db0`）。
    IdFactory,
    /// `0x6f46f440` FindAbility（E-0310 已档）。
    FindAbility,
    /// 既有路径：`call [edx+<existing_slot>]`。
    ExistingApply { slot: u32 },
    /// 新造工厂（AHtc `0x6f54fb00`／AOws `0x6f483a10`／AUfn `0x6f483890`）。
    NewFactory,
    /// 新造路径：`call [vt+0x324]`（仅 AHtc/Ablo 系双站形）。
    NewStage1,
    /// 新造路径：`call [edx+<new_slot>]`。
    NewApply { slot: u32 },
    /// 注册 `0x6f46e090`。
    Register,
}

/// 四体四形槽位矩阵（增补八定谳；Ablo 行＝R442 已转录的通用施加原语 `0x6f49c530` 同形）。
pub const BUFF_APPLY_MATRIX: &[(&str, u32, u32, u32, u32, u32)] = &[
    // (体, ID 工厂, 既有槽, 新造工厂, 新造路径, 注册)
    ("AHtc", 0x6F57_B8F0, 0x358, 0x6F54_FB00, 0x354, 0x6F46_E090),
    ("AOws", 0x6F51_1F10, 0x360, 0x6F48_3A10, 0x358, 0x6F46_E090),
    ("AUfn", 0x6F4B_8DB0, 0x360, 0x6F48_3890, 0x35C, 0x6F46_E090),
    // Ablo 系＝通用 GetOrAdd 能力施加原语（0x6f49c530·R442 转录；勘正候选③泛化）
    ("Ablo", 0x6F4B_8CC0, 0x358, 0x6F48_2D50, 0x35C, 0x6F46_E090),
];

/// 能力施加四连槽族（`vt+0x354/0x358/0x35c/0x360`＝增补八定谳）。
pub const APPLY_SLOT_FAMILY: [u32; 4] = [0x354, 0x358, 0x35C, 0x360];

/// AHtc 挂 Buff 体的真字节动作序（其余两体同构、按 [`BUFF_APPLY_MATRIX`] 差异化）。
pub const BUFF_AHTC_STEPS: [BuffApplyStep; 10] = [
    BuffApplyStep::HeroLoop,
    BuffApplyStep::Record,
    BuffApplyStep::DataCNeg,
    BuffApplyStep::DataDNeg,
    BuffApplyStep::IdFactory,
    BuffApplyStep::FindAbility,
    BuffApplyStep::ExistingApply { slot: 0x358 },
    BuffApplyStep::NewFactory,
    BuffApplyStep::NewStage1,
    BuffApplyStep::NewApply { slot: 0x354 },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn micro_getters_constants_and_twin_shas() {
        // Q4 微体形：恒返常量与 extent。
        let get = |cc: &str| {
            FLAG_GETTERS
                .iter()
                .find(|g| g.four_cc == cc)
                .unwrap_or_else(|| panic!("{cc}"))
        };
        assert_eq!(get("ANfb").constant, Some(0x100));
        assert_eq!(get("AUfn").constant, Some(0x200));
        assert_eq!(get("AHtb").constant, Some(0x8000));
        assert_eq!(get("AHtc").constant, Some(0x8000));
        assert_eq!(get("AOws").constant, Some(0x8000));
        assert_eq!(get("AUdc").constant, Some(0x1));
        assert_eq!(get("AHhb").constant, Some(0x1));
        assert_eq!(get("AOcl").constant, Some(0));
        // 字节级同构对：AHtb≡AHtc≡AOws、AUdc≡AHhb（sha 两两相同）。
        assert_eq!(get("AHtb").sha, get("AHtc").sha);
        assert_eq!(get("AHtc").sha, get("AOws").sha);
        assert_eq!(get("AUdc").sha, get("AHhb").sha);
        // AHtc/AOws 共用同址（Q5 槽值双行同址）。
        assert_eq!(get("AHtc").addr, get("AOws").addr);
    }

    #[test]
    fn ablo_gate_matches_body_transcript() {
        // test [ecx+0x20],0x100000；jne→直落 ret（无订阅）。
        assert_eq!(ablo_flag_outcome(0x10_0000), AbloFlagOutcome::Bit20Set);
        assert_eq!(ablo_flag_outcome(0x4010_0000), AbloFlagOutcome::Bit20Set);
        // 零支：订阅 0xd01c2。
        assert_eq!(ablo_flag_outcome(0), AbloFlagOutcome::Subscribe);
        assert_eq!(ablo_flag_outcome(0x8_0000), AbloFlagOutcome::Subscribe);
    }

    #[test]
    fn slot_tables_match_probe_q5() {
        // Q5 vt+0x42c：16 类钉值抽查＋AHbz 继承基类槽。
        assert_eq!(vt42c_slot("AHbz"), Some(0x6F3D_CCC0));
        assert_eq!(vt42c_slot("Ablo"), Some(ABLO_FLAG_GETTER));
        assert_eq!(vt42c_slot("AOcl"), Some(0x6F4B_F1D0));
        assert_eq!(vt42c_slot("AOsh"), Some(0x6F4F_C810));
        assert_eq!(vt42c_slot("Aply"), Some(0x6F5C_5770));
        assert_eq!(
            VT42C_SLOT_TABLE.len(),
            15,
            "共用槽 AHtc/AOws 分行·合计 15 行 16 类语义"
        );
        // Q5 vt+0x430：9 类。
        assert_eq!(vt430_slot("AHtc"), Some(FN_BUFF_AHTC));
        assert_eq!(vt430_slot("AUfn"), Some(FN_BUFF_AUFN));
        assert_eq!(vt430_slot("AOcl"), Some(0x6F4D_2B70));
        assert_eq!(vt430_slot("AHwe"), Some(0x6F03_8BA0));
        assert_eq!(vt430_slot("AUcs"), Some(0x6F4A_9210));
        // 短界越界观察三类。
        assert_eq!(VTABLE_SHORT_BOUNDS.len(), 3);
        assert_eq!(VTABLE_SHORT_BOUNDS[0].2, 0x7369_4D43);
    }

    #[test]
    fn buff_apply_matrix_four_shapes() {
        // 四体四形：既有槽 {0x358, 0x360, 0x360, 0x358}、新造路径 {0x354, 0x358, 0x35C, 0x35C}。
        assert_eq!(BUFF_APPLY_MATRIX.len(), 4);
        assert_eq!(
            BUFF_APPLY_MATRIX[0],
            ("AHtc", 0x6F57_B8F0, 0x358, 0x6F54_FB00, 0x354, 0x6F46_E090)
        );
        assert_eq!(
            BUFF_APPLY_MATRIX[1],
            ("AOws", 0x6F51_1F10, 0x360, 0x6F48_3A10, 0x358, 0x6F46_E090)
        );
        assert_eq!(
            BUFF_APPLY_MATRIX[2],
            ("AUfn", 0x6F4B_8DB0, 0x360, 0x6F48_3890, 0x35C, 0x6F46_E090)
        );
        assert_eq!(
            BUFF_APPLY_MATRIX[3],
            ("Ablo", 0x6F4B_8CC0, 0x358, 0x6F48_2D50, 0x35C, 0x6F46_E090)
        );
        assert_eq!(APPLY_SLOT_FAMILY, [0x354, 0x358, 0x35C, 0x360]);
    }
}
