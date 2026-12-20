//! JASS 通知链转发垫族转录模型（E-0291 取证注记四十九＋四十三/四十五/四十六；
//! audio 台账轮 112 落码 AUDIO-FWDPAD-W·tr-audio 可写刀⑥·纯模型层）。
//!
//! ① 定位：通知链下游派发终端族——`0x6f0f34` 系四联同构派发体族＋第五族体
//!    `0x6f10ab20`（同族 22 条模板五形：常量变体 {2,0,3,1}＋第五件装配反转）
//!    →转发垫 `0x6f107f80`（[[`MGR_PTR_SLOT`]+[`MGR_DISPATCH_OFF`]] 函数指针
//!    分发·空槽直回 ret 0xc）→下游派发靶（既档运行期直证
//!    [`MGR_DISPATCH_ARCHIVED`]·**下游行为 UNPROVEN**＝事件承载不解释）。
//!    上游链（轮 106 三体＋shell＋孪生）＝链级 PIN 复读承载（[`CHAIN_PINS`]/
//!    [`CHAIN_SITES`]），体级逐句承档不重转录。
//! ② 证据锚：
//!    - 注记四十九（`docs/evidence/e0291.md`·audio 台账轮 109·AUDIO-FWDPAD-EV
//!      f45458834）：五站宿主归容总表＋第五宿主 own-body 22 条 SEQ＋装配形对拍
//!      ＋caller 谱＋垫轮 108 PIN live join。
//!    - 注记四十六（轮 108）：转发垫 own-body 新钉（28B/11 ret_cc4 pre_cc8）＋
//!      尾调靶 `FUN_6f0f3510` 22 条 SEQ＋族形 census（间隔 0x50·常量变体）。
//!    - 注记四十三（轮 106）：通知链三体 A/B/C own-body＋shell＋全链机械模型；
//!      注记四十五（轮 107）：孪生体 0x6f0f3220 73 条＋跳表六路＋对偶壳。
//!    - 既档 join：e0250 增补十八③（垫＝mgr+0x254 回调分发体 28B/3 块 RET 0xc）、
//!      e0278 C-B30（孪生既档）/C-B34（`FUN_6f0f3470` 站表）/G5（slot17 尾委托
//!      核 E8 唯一 0x6f0f337a）/:299（双掩码对空哨兵同形）、e0231:1288
//!      （slot17=0x6f0f3350）、e0211:972（Ipse 指针 [0x6fbc5fb0] 非空·+0x254=
//!      0x6f0307e0 Z7 覆写运行期直证）、e0269:65（RNG 单例=*0x6fbc5fb0＝JASS
//!      会话管理器对象首域）。
//!    - 摘要/探针：`evidence/summaries/e0291-fwdpad-ev.txt`（60/60·sha256
//!      `27705ee8ca483fc991edb9eef095286dd898e784d187a38508f5f2a0e2b062b6`）＋
//!      `e0291-notifchain3-ev.txt`（52/52）＋`e0291-notifchain2-ev.txt`
//!      （113/113）＋`e0291-notifchain-ev.txt`（124/124）；探针
//!      `evidence/parsers/probe_audio_fwdpad_ev.py`（sha256
//!      `2b70e26121fcdb038d1200f77010d79d11cc5ba0eea047a28eda3dd6593d6705`）。
//! ③ 机械转录：五体＝同族 22 步模板（实例门→{+0x14,+0x18} 双域装载栈 8B 对／
//!    双 −1 哨兵〔e0278:299 join〕→[ebp-4]=0 第三局部槽→mgr 槽读→三装配 push
//!    →call 垫）；装配形差异机读如实——四件 (实参,&对,const) 序且 mgr 装载在
//!    push [ebp+8] 之后（`FUN_6f0f3510` SEQ 机读），第五件 (0,&对,实参) 反转序
//!    且 mgr 装载在装配之前（SEQPIN 机读）——装配后垫收到的栈参恒 (a1,a2,a3)
//!    ＝四件 (const,&对,实参)／第五件 (实参,&对,0)。垫＝11 条转发形（eax=
//!    [mgr+0x254] 槽读→test/je 空槽直回 ret 0xc→call eax 转发 (ecx=a1·edx=
//!    &对·栈参=a3)）；8B 对以 [`PairRef`] 值承载（指针身份不仿真·下游
//!    UNPROVEN 不解引用）。族四体全 SEQ 逐句沿留承原样（注记四十九 沿留②
//!    族域窗另刀）——本面按模板形＋机读装配序/常量/masked 形五 distinct 转录。
//! ④ 未决/UNPROVEN（不补猜）：
//!    - 下游派发行为（[`MGR_DISPATCH_ARCHIVED`] own-body）＝Ipse/事件总线归属
//!      窗承原样（注记四十九 沿留②）→[`FwdpadEvent::Dispatch`] 事件承载。
//!    - 族常量 {2,0,3,1} 与反转形的业务语义不猜（机读装配差异如实登记）。
//!    - 实例 {+0x14,+0x18} 域写方＝注册域窗沿留；mgr 单例与 +0x254 槽值＝运行
//!      期读数（注入承载·既档直证值见 [`MGR_DISPATCH_ARCHIVED`]）。
//!    - [`FN_FAM_CONST0`]/[`FN_FAM_INVERTED`] E8/E9/dword 三通道静态零引用＝
//!      运行期注册通道未证（注记四十九 S4b）。
//!    - 上游链运行期虚调/壳进入通道＝他机承原样（轮 110/111 census）。
//! ⑤ 承载边界：五体/垫体内零引擎全局写站（[ebp-4]=0 为局部槽；mgr 与 +0x254
//!    均为读）＝纯函数承载，不设进程级单源（对比 [`super::music_cascade`]
//!    `CASCADE_STATE`＝彼族体写全局；本族零写＝载体缺位如实）；宿主接线归接线
//!    窗；运行期/真设备归 TR-HARNESS。

// ---------------------------------------------------------------------------
// 地址锚（机读；`0x6fXX_XXXX` 分隔同 [`super::music_cascade`] 体址形）
// ---------------------------------------------------------------------------

/// JASS 会话管理器对象指针槽 [0x6fbc5fb0]（e0211:972/e0269:65 既档·运行期非空
/// 直证）。
pub const MGR_PTR_SLOT: u32 = 0x6fbc_5fb0;
/// 管理器对象派发函数指针槽偏移 +0x254（e0211:972 既档 join）。
pub const MGR_DISPATCH_OFF: u32 = 0x254;
/// +0x254 槽既档运行期直证值 0x6f0307e0（e0211:972『Z7 覆写的运行期直证』；
/// own-body＝Ipse 归属窗承原样·本模块不展开）。
pub const MGR_DISPATCH_ARCHIVED: u32 = 0x6f03_07e0;
/// 转发垫 `0x6f107f80`（28B/11 ret_cc4 pre_cc8·[`PAD_PIN`]；e0250 增补十八③
/// ＋注记四十六 新钉 join）。
pub const FN_FWD_PAD: u32 = 0x6f10_7f80;
/// 族体一 `FUN_6f0f3470`（const 2·slot17 包装体 [`FN_SLOT17_WRAPPER`] 尾委托）。
pub const FN_FAM_CONST2: u32 = 0x6f0f_3470;
/// 族体二 `FUN_6f0f34c0`（const 0·静态零引用）。
pub const FN_FAM_CONST0: u32 = 0x6f0f_34c0;
/// 族体三 `FUN_6f0f3510`（const 3·孪生体 [`FN_TWIN`] 尾调·增量尾处理派发体）。
pub const FN_FAM_CONST3: u32 = 0x6f0f_3510;
/// 族体四 `FUN_6f0f3560`（const 1·宿主 [`FN_HOST_23B0`] 唯一 E8 站）。
pub const FN_FAM_CONST1: u32 = 0x6f0f_3560;
/// 第五族体 `0x6f10ab20`（装配反转·静态零引用）。
pub const FN_FAM_INVERTED: u32 = 0x6f10_ab20;
/// slot17 包装体 `FUN_6f0f3350`（52B/21 ret_cc12·e0231:1288/e0278:853/G5 既档
/// join＝引用级·本模块不展开）。
pub const FN_SLOT17_WRAPPER: u32 = 0x6f0f_3350;
/// 宿主 `FUN_6f0f23b0`（99B/30 ret_cc13·注记五十一 宿主域窗既档·引用级承原样）。
pub const FN_HOST_23B0: u32 = 0x6f0f_23b0;
/// 体 A `FUN_6f038a60` 节点→[+0x6c] 惰性类型数据对象原语（轮 106 PIN）。
pub const FN_CHAIN_TYPE_DATA: u32 = 0x6f03_8a60;
/// 体 B `FUN_6f035cc0` 数组段删除原语（轮 106 PIN·IAT [`IAT_MEMMOVE`]）。
pub const FN_CHAIN_SEG_DELETE: u32 = 0x6f03_5cc0;
/// 体 C `FUN_6f0f3320` 活实例链遍历通知体（轮 106 PIN·链头 [this+0x58]）。
pub const FN_CHAIN_INSTANCE_WALK: u32 = 0x6f0f_3320;
/// shell `FUN_6f0f3300`（arg1 门＋eax+=0x108 子树改写＋E9 尾跳缝）。
pub const FN_SHELL: u32 = 0x6f0f_3300;
/// 孪生体 `FUN_6f0f3220`（增量更新条目遍历·版本过滤＋跳表六路＋尾调族体三）。
pub const FN_TWIN: u32 = 0x6f0f_3220;
/// 体 B memmove IAT 槽 `0x6f94e46c`＝MSVCR120.dll!memmove（轮 106 机读）。
pub const IAT_MEMMOVE: u32 = 0x6f94_e46c;

/// slot17 包装体→族体一 站 `0x6f0f337a`（e0278 G5 尾委托核 E8 唯一）。
pub const ST_SLOT17_TO_F1: u32 = 0x6f0f_337a;
/// 宿主 [`FN_HOST_23B0`]→族体四 站 `0x6f0f23bf`（注记五十一 i6 push 0 装配）。
pub const ST_HOST23B0_TO_F4: u32 = 0x6f0f_23bf;
/// 孪生体→族体三 尾调站 `0x6f0f32d3`（轮 107/108 idx67 站逐位 join）。
pub const ST_TWIN_TO_F3: u32 = 0x6f0f_32d3;
/// 体 C→shell 环站 `0x6f0f3336`（轮 106 体 C 内环独占）。
pub const ST_C_TO_SHELL: u32 = 0x6f0f_3336;
/// shell→孪生体 E9 尾跳缝站 `0x6f0f3313`（轮 107＝孪生唯一进入通道）。
pub const ST_SHELL_E9: u32 = 0x6f0f_3313;

// ---------------------------------------------------------------------------
// 钉表（extent/尾形/masked 形；机读值自注记四十九 S1/S2/S4＋注记四十六 S4）
// ---------------------------------------------------------------------------

/// 一条族体钉（注记四十九 S1 五宿主形态 PIN＋S4 装配形对拍机读）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FamilyPin {
    /// 体名（转录函数对位）。
    pub name: &'static str,
    /// 起址。
    pub start: u32,
    /// 体长（字节）。
    pub size: u32,
    /// 指令数。
    pub count: u32,
    /// 尾形（探针 kind）。
    pub kind: &'static str,
    /// 前壁 cc 填充字节数。
    pub pre_cc: u32,
    /// 机读装配常量（四件＝转发 ecx 位·第五件＝push 0 字面量）。
    pub const_val: u32,
    /// 装配反转（true＝(0,&对,实参) 序·false＝(实参,&对,const) 序）。
    pub inverted: bool,
    /// 垫调用站（转发垫 census E8 五站）。
    pub call_site: u32,
    /// 静态零引用（E8/E9/dword 三通道全零·注记四十九 S4b）。
    pub static_zero_ref: bool,
    /// 体 sha256（机读）。
    pub sha256: &'static str,
    /// 地址归一 masked sha256（机读·五枚互异＝装配形差异）。
    pub masked_sha256: &'static str,
}

/// 五族体钉表（注记四十九 S1/S2/S4 机读·四件间隔 0x50 跨打包区五联）。
pub const FAMILY_PINS: [FamilyPin; 5] = [
    FamilyPin {
        name: "fam_const2",
        start: FN_FAM_CONST2,
        size: 71,
        count: 22,
        kind: "ret_cc9",
        pre_cc: 9,
        const_val: 2,
        inverted: false,
        call_site: 0x6f0f_34ac,
        static_zero_ref: false,
        sha256: "d20ead29625d4109c2742f8f1d0b10b0b8cb34f593482185d332906cf8cbb588",
        masked_sha256: "8b3593ce15ea8014ef4d40cf1624f4ef3df997fa6684921819b1c8e43a41b967",
    },
    FamilyPin {
        name: "fam_const0",
        start: FN_FAM_CONST0,
        size: 71,
        count: 22,
        kind: "ret_cc9",
        pre_cc: 9,
        const_val: 0,
        inverted: false,
        call_site: 0x6f0f_34fc,
        static_zero_ref: true,
        sha256: "121bc6b11f30c81bd121cab5281bfedfcc1452cc2f0ba357e983936c8364b923",
        masked_sha256: "39a2c70e7668c6055394d710f5d52d551ecf70c14c0c639942ba0dde0506dd2c",
    },
    FamilyPin {
        name: "fam_const3",
        start: FN_FAM_CONST3,
        size: 71,
        count: 22,
        kind: "ret_cc9",
        pre_cc: 9,
        const_val: 3,
        inverted: false,
        call_site: 0x6f0f_354c,
        static_zero_ref: false,
        sha256: "7e3124b64801d949da66423f644e91a5dc44510754224bb0e752eb1e99e1e75c",
        masked_sha256: "9f4b288d7ec0bd46942e924f004c99318f4dea114a9aa98b3da7ddcf33a7cbaa",
    },
    FamilyPin {
        name: "fam_const1",
        start: FN_FAM_CONST1,
        size: 71,
        count: 22,
        kind: "ret_cc9",
        pre_cc: 9,
        const_val: 1,
        inverted: false,
        call_site: 0x6f0f_359c,
        static_zero_ref: false,
        sha256: "d05bb2fd2bbfffda75a0426d94c1556fecd88abb989f97f50b985218a016dc88",
        masked_sha256: "d685616e80b3943b371eb156008e94c0a2373d68505058ba46ede13308a96a37",
    },
    FamilyPin {
        name: "fam_inverted",
        start: FN_FAM_INVERTED,
        size: 71,
        count: 22,
        kind: "ret_cc9",
        pre_cc: 12,
        const_val: 0,
        inverted: true,
        call_site: 0x6f10_ab5c,
        static_zero_ref: true,
        sha256: "b007ddf7469cb201dc997e36197a8134ba35191462038a7f70626bb7d0b8e68f",
        masked_sha256: "b7eed30445cb7308a6a0a1342f9d134ccdc62945241c985c90eaa2c348269039",
    },
];

/// 转发垫 extent/尾形钉（注记四十六 S4 新钉·注记四十九 S5 live join·机读）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PadPin {
    /// 起址。
    pub start: u32,
    /// 体终点（排他）。
    pub iend: u32,
    /// 体长（字节）。
    pub size: u32,
    /// 指令数。
    pub count: u32,
    /// 尾形。
    pub kind: &'static str,
    /// 前壁 cc 填充字节数。
    pub pre_cc: u32,
    /// 体 sha256。
    pub sha256: &'static str,
}

/// 转发垫 [`FN_FWD_PAD`] 钉（28B/11 ret_cc4 pre_cc8·sha 机读）。
pub const PAD_PIN: PadPin = PadPin {
    start: FN_FWD_PAD,
    iend: 0x6f10_7f9c,
    size: 28,
    count: 11,
    kind: "ret_cc4",
    pre_cc: 8,
    sha256: "cf22871e256317d255ed9b8ba7f5ee34c54860f5f16a436580390ecee7d45478",
};

/// 一条上游链体 extent 钉（轮 106/107 PIN 复读·链级承载不逐句）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainPin {
    /// 体名。
    pub name: &'static str,
    /// 起址。
    pub start: u32,
    /// 体长（字节）。
    pub size: u32,
    /// 指令数。
    pub count: u32,
    /// 尾形。
    pub kind: &'static str,
    /// 前壁 cc 字节数。
    pub pre_cc: u32,
}

/// 上游链五体钉（轮 106 三体 A/B/C＋shell＋轮 107 孪生·摘要 PIN 复读）。
pub const CHAIN_PINS: [ChainPin; 5] = [
    ChainPin {
        name: "chain_type_data",
        start: FN_CHAIN_TYPE_DATA,
        size: 109,
        count: 47,
        kind: "ret_cc3",
        pre_cc: 1,
    },
    ChainPin {
        name: "chain_seg_delete",
        start: FN_CHAIN_SEG_DELETE,
        size: 91,
        count: 42,
        kind: "ret_cc5",
        pre_cc: 4,
    },
    ChainPin {
        name: "chain_instance_walk",
        start: FN_CHAIN_INSTANCE_WALK,
        size: 41,
        count: 22,
        kind: "ret_cc7",
        pre_cc: 4,
    },
    ChainPin {
        name: "shell_subtree_bias",
        start: FN_SHELL,
        size: 28,
        count: 11,
        kind: "ret_cc4",
        pre_cc: 8,
    },
    ChainPin {
        name: "twin_version_walk",
        start: FN_TWIN,
        size: 192,
        count: 73,
        kind: "ret_true_pad",
        pre_cc: 12,
    },
];

/// 一条站链边（通道·站·靶·承载注记；轮 106–109 站链机读复读）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainSite {
    /// 通道名。
    pub channel: &'static str,
    /// 站址。
    pub site: u32,
    /// 靶体址。
    pub target: u32,
    /// 机读承载注记。
    pub note: &'static str,
}

/// 站链表（C→shell→孪生→族体三→垫；slot17 包装→族体一；宿主 23b0→族体四）。
pub const CHAIN_SITES: [ChainSite; 5] = [
    ChainSite {
        channel: "C 环站 E8",
        site: ST_C_TO_SHELL,
        target: FN_SHELL,
        note: "体 C 逐实例派发内环·shell E8 恰 1 独占（轮 106/107 live join）",
    },
    ChainSite {
        channel: "shell E9 尾跳缝",
        site: ST_SHELL_E9,
        target: FN_TWIN,
        note: "孪生体唯一进入通道（E9 恰 1·轮 107 census 封口）",
    },
    ChainSite {
        channel: "孪生尾调 E8",
        site: ST_TWIN_TO_F3,
        target: FN_FAM_CONST3,
        note: "尾调 (实例,0)＝族体三 E8 恰 1 独占（轮 108 census 封口）",
    },
    ChainSite {
        channel: "slot17 包装 E8",
        site: ST_SLOT17_TO_F1,
        target: FN_FAM_CONST2,
        note: "e0231:1288/e0278 G5 尾委托核 E8 唯一既档 join",
    },
    ChainSite {
        channel: "宿主 23b0 E8",
        site: ST_HOST23B0_TO_F4,
        target: FN_FAM_CONST1,
        note: "注记五十一 i6 push 0 装配站＝族体四唯一 caller（虚表入口承原样）",
    },
];

/// 一条第五族体 SEQ 行（址·hex·助记·操作数；SEQPIN 机读转抄）。
pub type SeqRow = (&'static str, &'static str, &'static str, &'static str);

/// 第五族体 [`FN_FAM_INVERTED`] 全 22 条 SEQ（注记四十九 S3/SEQPIN 机读·同族
/// 模板第五件权威形）。
pub const FIFTH_BODY_SEQ: [SeqRow; 22] = [
    ("6f10ab20", "55", "push", "ebp"),
    ("6f10ab21", "8bec", "mov", "ebp, esp"),
    ("6f10ab23", "83ec0c", "sub", "esp, 0xc"),
    ("6f10ab26", "85c9", "test", "ecx, ecx"),
    ("6f10ab28", "740e", "je", "0x6f10ab38"),
    ("6f10ab2a", "8b4114", "mov", "eax, dword ptr [ecx + 0x14]"),
    ("6f10ab2d", "8945f4", "mov", "dword ptr [ebp - 0xc], eax"),
    ("6f10ab30", "8b4118", "mov", "eax, dword ptr [ecx + 0x18]"),
    ("6f10ab33", "8945f8", "mov", "dword ptr [ebp - 8], eax"),
    ("6f10ab36", "eb0e", "jmp", "0x6f10ab46"),
    (
        "6f10ab38",
        "c745f8ffffffff",
        "mov",
        "dword ptr [ebp - 8], 0xffffffff",
    ),
    (
        "6f10ab3f",
        "c745f4ffffffff",
        "mov",
        "dword ptr [ebp - 0xc], 0xffffffff",
    ),
    (
        "6f10ab46",
        "8b0db05fbc6f",
        "mov",
        "ecx, dword ptr [0x6fbc5fb0]",
    ),
    ("6f10ab4c", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("6f10ab4f", "6a00", "push", "0"),
    ("6f10ab51", "50", "push", "eax"),
    ("6f10ab52", "ff7508", "push", "dword ptr [ebp + 8]"),
    (
        "6f10ab55",
        "c745fc00000000",
        "mov",
        "dword ptr [ebp - 4], 0",
    ),
    ("6f10ab5c", "e81fd4ffff", "call", "0x6f107f80"),
    ("6f10ab61", "8be5", "mov", "esp, ebp"),
    ("6f10ab63", "5d", "pop", "ebp"),
    ("6f10ab64", "c20400", "ret", "4"),
];

// ---------------------------------------------------------------------------
// 转录模型（注入面＋垫＋族模板）
// ---------------------------------------------------------------------------

/// 栈 8B 对 {[[ebp-0xc],[ebp-8]]} 值承载（对址 edx=&pair 不仿真——下游
/// UNPROVEN 不解引用；值序＝(首槽 [+0x14]/[ebp-0xc], 次槽 [+0x18]/[ebp-8])）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PairRef(pub i32, pub i32);

/// 一次垫派发面的事件（下游行为 UNPROVEN＝事件承载不解释）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FwdpadEvent {
    /// [[mgr+0x254]](ecx, edx=&pair, 栈参) 调用已发（call eax 转发形）。
    Dispatch {
        /// 槽读靶（运行期直证 [`MGR_DISPATCH_ARCHIVED`]）。
        target: u32,
        /// 转发 ecx 位（四件=装配常量／第五件=尾调实参）。
        ecx: u32,
        /// 转发 edx 位＝栈 8B 对（值承载）。
        pair: PairRef,
        /// 转发栈参位（四件=尾调实参／第五件=0）。
        stack_arg: u32,
    },
}

/// 转发垫分支产物。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadOutcome {
    /// 空槽直回（test/je→ret 0xc·零派发）。
    EmptySlot,
    /// 派发已发（call eax 转发形·[`FwdpadEvent::Dispatch`]）。
    Dispatched,
}

/// 注入面（运行期读数显式注入；本族零全局写＝无状态镜像载体）。
pub struct FwdpadHooks<'a> {
    /// JASS 会话管理器对象指针读数（[0x6fbc5fb0]·i12 机读站）。
    pub mgr: u32,
    /// [mgr+0x254] 槽读替身（垫 eax=[ecx+0x254] 机读站）。
    pub slot_reader: &'a mut dyn FnMut(u32) -> u32,
    /// 实例域读替身 (实例, 偏移)→值（族模板 i5/i7 = {+0x14,+0x18} 装载站；
    /// 域写方＝注册域窗沿留）。
    pub inst_reader: &'a mut dyn FnMut(u32, u32) -> u32,
    /// 事件记录。
    pub events: &'a mut Vec<FwdpadEvent>,
}

/// 实例 {+0x14,+0x18} 双域装载／双 −1 哨兵原语（族模板 i3–i11；e0278:299
/// 双掩码对空哨兵同形 join）。哨兵存储序机读＝先次槽后首槽（i10 [ebp-8]／
/// i11 [ebp-0xc]·值同形）。
pub fn pair_or_sentinel(fields: Option<(u32, u32)>) -> PairRef {
    match fields {
        Some((first, second)) => PairRef(first as i32, second as i32),
        None => PairRef(-1, -1),
    }
}

/// 转发垫 [`FN_FWD_PAD`] 转录（11 条·注记四十六 S4/e0250 增补十八③）：
/// eax=[mgr+0x254] 槽读→test/je 空槽直回 ret 0xc（零派发零事件）→call eax
/// ＝派发至 [[mgr+0x254]]，转发形 (ecx=a1·edx=&pair·栈参=a3)（垫栈参
/// [ebp+8]/[ebp+0xc]/[ebp+0x10] 机读序）·ret 0xc 弹三栈参。下游行为
/// UNPROVEN＝[`FwdpadEvent::Dispatch`] 事件承载。
pub fn fwd_pad(a1: u32, pair: PairRef, a3: u32, hooks: &mut FwdpadHooks) -> PadOutcome {
    let slot = (hooks.slot_reader)(hooks.mgr); // mov eax,[ecx+0x254]
    if slot == 0 {
        return PadOutcome::EmptySlot; // test eax,eax; je→ret 0xc
    }
    hooks.events.push(FwdpadEvent::Dispatch {
        target: slot,
        ecx: a1,
        pair,
        stack_arg: a3,
    }); // call eax（ecx/edx/栈参转发形）
    PadOutcome::Dispatched
}

/// 族体转录（同族 22 步模板·[`FIFTH_BODY_SEQ`] 权威形＋注记四十六 S2 四件形）：
/// `instance`=ecx、`tail_arg`=[esp+4]（孪生体/宿主 23b0 恒 0·机读）、
/// `member`=族钉行。装配差异机读如实——四件 (实参,&对,const) 序且 mgr 装载在
/// push [ebp+8] 之后、第五件 (0,&对,实参) 反转序且 mgr 装载在装配之前（SEQ
/// 指令序差异·装配后垫收到的栈参 (a1,a2,a3) 如 [`FwdpadEvent`] 字段）；第三
/// 局部槽 [ebp-4]=0（i17·无行为副作用机读）。族四体全 SEQ 逐句沿留承原样
/// （族域窗另刀）——本函数按模板形转录，装配常量/反转形由 [`FamilyPin`] 机读
/// 行承载。
pub fn family_dispatch(
    instance: u32,
    tail_arg: u32,
    member: &FamilyPin,
    hooks: &mut FwdpadHooks,
) -> PadOutcome {
    // i3 test ecx,ecx; i4 je 哨兵支；i5–i11 双域装载／双 −1 哨兵
    let pair = pair_or_sentinel(if instance == 0 {
        None
    } else {
        Some((
            (hooks.inst_reader)(instance, 0x14), // i5/i6 mov eax,[ecx+0x14]→[ebp-0xc]
            (hooks.inst_reader)(instance, 0x18), // i7/i8 mov eax,[ecx+0x18]→[ebp-8]
        ))
    });
    // i12–i16 三装配 push（反转形差异·见函数头注）＋i12' mgr 槽读（hooks.mgr）
    let (a1, a3) = if member.inverted {
        (tail_arg, 0) // 第五件：常量 0 落转发 stack 位/尾调实参落转发 ecx 位
    } else {
        (member.const_val, tail_arg) // 四件：常量落 ecx 位/尾调实参落栈参位
    };
    // i18 call 0x6f107f80（垫 thiscall：ecx=mgr·三栈参 (a1,&pair,a3)·ret 4 族尾）
    fwd_pad(a1, pair, a3, hooks)
}
