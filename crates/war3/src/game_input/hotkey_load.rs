//! +0x5ac 设键装载链模型层（E-0335 增补 HOTKEYTRIG-EV2·对局台账 R605 消费，
//! 2026-12-20 BATTLE-HOTKEYLD-W——能力类构造期注册装载链五体＋record 热键
//! getter＋+0x5ac 写方普查 16 站常量面；**模型层先落**，运行期接线沿留不接线）。
//!
//! # 证据链（E-0335 增补 HOTKEYTRIG-EV2，`docs/evidence/e0335.md`；零新取证纯消费）
//!
//! - 权威面＝`evidence/summaries/e0335-hotkeytrig2-ev.txt`（sha256
//!   `ebeb9841…00e86` 6063B 纯 LF）＋探针
//!   `evidence/parsers/probe_e0335_hotkeytrig2_ev.py`（sha256 `0ca53802…fb85`
//!   57339B）90/90 PIN＝十体全 SEQ＋站锚表＋census×9＋带直方图。
//! - **装载链**（G1）：wrapper [`FN_WRAPPER_358750`]（fastcall 三参·CGameUI
//!   getter [`FN_CGAMEUI_GETTER`](1,0) 非零门→[`FN_DISPATCH_34DCB0`] 站
//!   [`SITE_WRAPPER_DISPATCH_CALL`]）→分派双臂（臂1 线性查读
//!   [`FN_LOOKUP_398780`] 命中→[`FN_SETWRAP_3B1060`]＝ability 主域写＋
//!   tooltip 刷新；臂2 FindButton [`FINDBUTTON_VA`] 命中→[`FN_SETTER_3B1090`]
//!   ＝record 自有域直写）＝**双路写两存并存如实**（ability 主域
//!   `[ability+0x5ac]`／record 自有 `[rec+0x5ac]` 同值异体域词分立）。
//! - **caller 谱**（PIN census）：wrapper caller E8 恰 **35** 宿主全落能力类
//!   构造带（band 直方图 [`WRAPPER_BAND_HIST`]＝92 类 ctor 域谱）＝**能力类
//!   构造期注册热键装载链坐实**；分派体 caller 恰 1＝wrapper；查读体 caller
//!   恰 13＝命令栏键域家族全簇；setwrap caller 恰 1；setter caller 恰 2
//!   {分派臂2/0x6f3b1073∈setwrap}；refresh caller 恰 7；孪生/getter E8=0
//!   （运行期 vt 槽候选＝沿留声明·R594 判零谱式）。
//! - **初始应用体** [`FN_LOADER_3AB180`]（2494B/695 extent/sha 钉·R605 档面
//!   边界口径；**R606 真界勘正＝[0x6f3ab180,0x6f3abb0d) 2445B/670 sha
//!   `eb47e3ee…`＝缝合假界吞并对齐 nop＋数据岛＋14B vt 转发 thunk
//!   0x6f3abb30**·逐句已闭 R606＝⑫域不在本件展开）＝+0x5ac 初始写站
//!   [`SITE_LOADER_WRITE_5AC`] `mov [eax+0x5ac],ecx`。
//! - **tooltip 刷新闭环** [`FN_REFRESH_AC790`]＝已消费在库单源
//!   [`crate::game_hud::resources::command_bar::PUSH_FACE_AC790`]（e0333 F3
//!   单源·caller 7 清单里 `0x6f3b1050` 标签行实为 setwrap 体内站
//!   [`SITE_SETWRAP_REFRESH_CALL`] 0x6f3b107a——extent 归容勘注：PIN 宿主
//!   标签系探针 host_of 回扫启发式产物，0x6f3b107a 落 [`FN_SETWRAP_3B1060`]
//!   extent [0x6f3b1060,0x6f3b1084) 内；机读宿主表按 PIN 原样登记不回改）。
//! - **getter** [`FN_GETTER_398D90`]（13B/3·E8=0 零直调＝vt 槽候选）＝
//!   `[rec+0x190]`→`[ability+0x5ac]` 与查读体同字段路。
//!
//! # 转录说明
//!
//! - **静态转录级**（沿 [`super::taker_prot`] 惯例）：纯核显式输入承载，
//!   步序逐条对齐 PIN SEQ；查读体二级槽读 `mov eax,[edx]`→`mov eax,[edi+eax]`
//!   ＝列 dword→列内存＋组内偏移（[`SLOT_SCAN_ORDER`] 机械扫序＝外层
//!   edi∈{0,4,8,0xc} 组优先×内层列步 0x10·界站 slot `cmp ecx,3` jb／group
//!   `cmp edi,0x10` jae）；指针域一律句柄承载不冒充（句柄缺表＝宿主输入
//!   缺失→跳过并注记，非引擎页行为）。
//! - **门槛域词防混淆**（有意不合并·CONVENTIONS §4 精神）：`[rec+0x190]`
//!   ability 指针槽＝[`command_bar::BAR_SLOT_OFF`] 同槽复用不重钉；
//!   `[rec+0x5ac]`（record 自有域）与 `[ability+0x5ac]`（ability 主域）
//!   同值异体两域词分立常量；`[bar+0x3c8]`＝[`layout_anchors::
//!   GAME_COMMANDBAR_FIELD`] join；FindButton 本体＝[`cmdbar_bind::
//!   FINDBUTTON_VA`] 既档单源（Hash8 {a0,orderId} 查读＝e0310 既档·臂2
//!   命中面由宿主显式供给不重转录）。
//! - **写方普查** [`HOTKEY_WRITE_SITES`]＝R605⑧ 勘正真值 16 站（89 disp32/
//!   SIB＋C7 imm 两形全 .text＝C7×10＋89×6）三分型：值写 4＋清零 9＋跨类
//!   噪声 3；R603 ⑦『恰 0 站＝零静态直写』系检查侧误读（recon11 输出截断）
//!   已由本节勘正（R581-9 摘要自相矛盾叙事重锁先例）。
//!
//! # 显式未决/UNPROVEN 边界
//!
//! - **值语义不发明**：a1/a2/v 实参与热键字符/订单键对的映射＝运行期他机
//!   （R605 沿留⑥承原样）；本件只承载键对查读与双路写承载面。
//! - **运行期接线沿留**：构造期 35 宿主调用链、loader 进入通道（全镜像零
//!   静态引用＝vt 槽候选·R606）、孪生 thunk 0x6f3b1050/0x6f3b1020 零引用
//!   运行期通道（R605 沿留⑤他机承原样）均不接线。
//! - loader FUN_6f3ab180 逐句＝⑫域（HOTKEYTRIG-EV3/R606 已闭）本件只钉
//!   extent＋初始写站锚，段级站序模型沿留归 hotkey 域窗。

use std::collections::BTreeMap;

use super::layout_anchors::GAME_COMMANDBAR_FIELD;

// ─────────────────────────
// 一、引擎锚（十体 extent＋join 单源·extent＝(VA, 字节长)；sha/SEQ＝套件对拍）
// ─────────────────────────

/// wrapper 入口体（FUN_6f358750·[0x6f358750,0x6f358778) 40B/20·sha
/// `923275af10d6b9d34379a3788bc3299abd1b718db7a807c03d7fe7713c9fb184`·
/// boundary ret+cc(8)·fastcall ecx=arg1/edx=arg2/[esp+4]=arg3·ret 4）。
pub const FN_WRAPPER_358750: (u32, usize) = (0x6f35_8750, 40);
/// 分派体（FUN_6f34dcb0·[0x6f34dcb0,0x6f34dcfe) 78B/28·sha `f0ba44c7…5e17`·
/// boundary ret+cc(2)·ret 0xc 三栈参·caller E8 恰 1＝wrapper）。
pub const FN_DISPATCH_34DCB0: (u32, usize) = (0x6f34_dcb0, 78);
/// 12 卡槽键值对线性查读体（FUN_6f398780·[0x6f398780,0x6f3987e9) 105B/42·
/// sha `f3cab4d0…21cb`·boundary ret+cc(7)·ret 8·caller E8 恰 13）。
pub const FN_LOOKUP_398780: (u32, usize) = (0x6f39_8780, 105);
/// setter 包裹体（FUN_6f3b1060·[0x6f3b1060,0x6f3b1084) 36B/14·sha
/// `67a10be6…3246`·boundary ret+cc(12)·ret 4·caller 恰 1＝分派臂1）。
pub const FN_SETWRAP_3B1060: (u32, usize) = (0x6f3b_1060, 36);
/// setter thunk（FUN_6f3b1090·[0x6f3b1090,0x6f3b10a0) 16B/6·boundary
/// ret+prologue·写站 0x6f3b1096·caller 恰 2）。
pub const FN_SETTER_3B1090: (u32, usize) = (0x6f3b_1090, 16);
/// setter 孪生 thunk（FUN_6f3b1050·16B/6·与 setter 字节恒等同 sha
/// `f23cc380…85a5e4`·E8=0 零静态引用·运行期 vt 槽候选沿留）。
pub const FN_SETTER_TWIN_1050: (u32, usize) = (0x6f3b_1050, 16);
/// setter 孪生变体（FUN_6f3b1020·16B/6·写 `[ecx+0x1ac]`·sha `91953bf1…95d42`·
/// E8=0 零静态引用·运行期通道 R605 沿留⑤他机承原样）。
pub const FN_SETTER_TWIN_1020: (u32, usize) = (0x6f3b_1020, 16);
/// record 热键 getter（FUN_6f398d90·[0x6f398d90,0x6f398d9d) 13B/3·sha
/// `2bbf6223…96ac7`·boundary ret+cc(3)·E8=0 零直调＝vt 槽候选）。
pub const FN_GETTER_398D90: (u32, usize) = (0x6f39_8d90, 13);
/// 初始应用体 loader（FUN_6f3ab180·R605 档面 extent [0x6f3ab180,0x6f3abb3e)
/// 2494B/695 sha `32d6687c…7dd9f` boundary jmp+cc(2)；R606 真界勘正 2445B/670
/// sha `eb47e3ee…` 至 0x6f3abb0d ret＝缝合假界勘正承档——**本件 extent/站锚
/// 承 R605 档面·逐句与真界段序归⑫域**）。
pub const FN_LOADER_3AB180: (u32, usize) = (0x6f3a_b180, 2494);

/// CGameUI 单例访问器（FUN_6f34f3a0·WSIM-EV19 R274 既档 join＝424 callers
/// 单源；wrapper 门站以 (1,0) 双实参调）。
pub const FN_CGAMEUI_GETTER: u32 = 0x6f34_f3a0;
/// FindButton（FUN_6f398950·join [`crate::game_hud::cmdbar_bind::
/// FINDBUTTON_VA`] 既档单源·Hash8 {a0,orderId} 两跳查读＝e0310 既档；
/// 臂2 查读本体不重转录）。
pub const FINDBUTTON_VA: u32 = crate::game_hud::cmdbar_bind::FINDBUTTON_VA;
/// tooltip 刷新体（FUN_6f3ac790·266B/82 sha `dabaf1e8…5c76`·join
/// [`crate::game_hud::resources::command_bar::PUSH_FACE_AC790`] 已消费在库
/// 单源＝链闭环复用不重写）。
pub const FN_REFRESH_AC790: u32 = crate::game_hud::resources::command_bar::PUSH_FACE_AC790.0;

// ===== 站锚（PIN stations 机读） =====

/// wrapper 内 CGameUI getter 调站（`call 0x6f34f3a0`）。
pub const SITE_WRAPPER_GETTER_CALL: u32 = 0x6f35_875d;
/// wrapper 内分派体调站（`call 0x6f34dcb0`＝E8 caller 恰 1）。
pub const SITE_WRAPPER_DISPATCH_CALL: u32 = 0x6f35_876d;
/// 分派臂1 查读调站（`call 0x6f398780`）。
pub const SITE_DISP_LOOKUP_CALL: u32 = 0x6f34_dcc2;
/// 分派臂1 setwrap 调站（`call 0x6f3b1060`）。
pub const SITE_DISP_SETWRAP_CALL: u32 = 0x6f34_dcd0;
/// 分派臂2 FindButton 调站（`call 0x6f398950`）。
pub const SITE_DISP_FIND_CALL: u32 = 0x6f34_dce6;
/// 分派臂2 setter 直写调站（`call 0x6f3b1090`）。
pub const SITE_DISP_SETTER_CALL: u32 = 0x6f34_dcf4;
/// 查读体槽基装载站（`mov eax,[ecx+0x154]`）。
pub const SITE_LOOKUP_BASE_LD: u32 = 0x6f39_8784;
/// 查读体 record 门槛站（`cmp dword ptr [eax+0x94],0`）。
pub const SITE_LOOKUP_GATE_94: u32 = 0x6f39_87a9;
/// 查读体 ability 指针装载站（`mov esi,[eax+0x190]`）。
pub const SITE_LOOKUP_ABILITY_LD: u32 = 0x6f39_87b2;
/// 查读体键0 比对站（`cmp dword ptr [esi+4],ebx`）。
pub const SITE_LOOKUP_KEY0_CMP: u32 = 0x6f39_87bb;
/// 查读体键1 比对站（`cmp dword ptr [esi+8],ebx`）。
pub const SITE_LOOKUP_KEY1_CMP: u32 = 0x6f39_87c3;
/// 查读体槽界站（`cmp ecx,3` jb＝内层 0..2）。
pub const SITE_LOOKUP_SLOT_BOUND: u32 = 0x6f39_87cc;
/// 查读体组界站（`cmp edi,0x10` jae＝外层 4 组耗尽）。
pub const SITE_LOOKUP_GROUP_BOUND: u32 = 0x6f39_87d4;
/// setwrap ability 指针装载站（`mov ecx,[esi+0x190]` 非零门）。
pub const SITE_SETWRAP_ABILITY_LD: u32 = 0x6f3b_1066;
/// setwrap setter 调站（`call 0x6f3b1090`＝setter caller 2 之一）。
pub const SITE_SETWRAP_SETTER_CALL: u32 = 0x6f3b_1073;
/// setwrap tooltip 刷新调站（`call 0x6f3ac790`）。
pub const SITE_SETWRAP_REFRESH_CALL: u32 = 0x6f3b_107a;
/// setter 写站（`mov dword ptr [ecx+0x5ac],eax`）。
pub const SITE_SETTER_WRITE: u32 = 0x6f3b_1096;
/// 孪生 0x6f3b1050 写站（同款 `mov [ecx+0x5ac],eax`）。
pub const SITE_TWIN_1050_WRITE: u32 = 0x6f3b_1056;
/// 孪生变体 0x6f3b1020 写站（`mov [ecx+0x1ac],eax`）。
pub const SITE_TWIN_1020_WRITE: u32 = 0x6f3b_1026;
/// getter record 指针装载站（`mov eax,[ecx+0x190]`）。
pub const SITE_GETTER_REC_LD: u32 = 0x6f39_8d90;
/// getter 热键装载站（`mov eax,[eax+0x5ac]`）。
pub const SITE_GETTER_HK_LD: u32 = 0x6f39_8d96;
/// refresh record 指针门站（`cmp [esi+0x190],0`）。
pub const SITE_REFRESH_GATE_190: u32 = 0x6f3a_c793;
/// refresh 模式槽门站（`mov eax,[esi+0x188]`）。
pub const SITE_REFRESH_GATE_188: u32 = 0x6f3a_c7a0;
/// refresh tooltip getter 调站（`call 0x6f399720`）。
pub const SITE_REFRESH_TOOLTIP_CALL: u32 = 0x6f3a_c7b4;
/// refresh 提示装载调站（`call 0x6f3aea90`）。
pub const SITE_REFRESH_LOAD_CALL: u32 = 0x6f3a_c7f1;
/// loader +0x5ac 初始写站（`mov dword ptr [eax+0x5ac],ecx`）。
pub const SITE_LOADER_WRITE_5AC: u32 = 0x6f3a_b81b;
/// loader 偏好懒初始化调站（`call 0x6f023e00`＝E-0005 join callee 锚）。
pub const SITE_LOADER_PREFS_CALL: u32 = 0x6f3a_b575;
/// loader 键串族调站（`call 0x6f324ad0`＝HUD-PRESENT-EV2 B4 图标键链 join）。
pub const SITE_LOADER_KEYSTR_CALL: u32 = 0x6f3a_b420;
/// loader 清位体调站（`call 0x6f3a7960`＝⑫域清位体·caller 恰 1 独占站）。
pub const SITE_LOADER_RESET_CALL: u32 = 0x6f3a_b2a1;

// ===== 偏移（既有单源复用＋本件新钉分立） =====

/// 命令卡宿主槽（`[CGameUI+0x3c8]`＝bar；join [`GAME_COMMANDBAR_FIELD`]）。
pub const CGAMEUI_BAR_OFF: u32 = GAME_COMMANDBAR_FIELD;
/// 槽表头域（`[bar+0x154]`→基址 +8）。
pub const BAR_SLOTS_HEAD_OFF: usize = 0x154;
/// 槽基址修正（引擎 `add eax,8`）。
pub const SLOTS_BASE_PLUS: usize = 8;
/// 列步距（内层 `add edx,0x10`＝三列 stride）。
pub const COL_STRIDE: usize = 0x10;
/// 列数（内层界 `cmp ecx,3` jb＝0..2）。
pub const COL_COUNT: usize = 3;
/// 组数（外层界 `cmp edi,0x10` jae＝组内偏移 {0,4,8,0xc}）。
pub const GROUP_COUNT: usize = 4;
/// 组内偏移步距（外层 `add edi,4`）。
pub const GROUP_STEP: u32 = 4;
/// record 查读门槛域（`[rec+0x94]` ≠0 才进键对比对）。
pub const REC_GATE_OFF: usize = 0x94;
/// record ability 指针槽（`[rec+0x190]`；join
/// [`crate::game_hud::resources::command_bar::BAR_SLOT_OFF`] 同槽复用）。
pub const REC_ABILITY_OFF: usize = crate::game_hud::resources::command_bar::BAR_SLOT_OFF;
/// record 自有热键域（`[rec+0x5ac]`＝分派臂2 直写目标；与 ability 主域
/// 同值异体·两存并存如实）。
pub const REC_HOTKEY_OFF: usize = 0x5ac;
/// ability 键0 域（`[ability+4]`＝FindButton 键对 a0 位）。
pub const ABILITY_KEY0_OFF: usize = 4;
/// ability 键1 域（`[ability+8]`＝FindButton 键对 orderId 位）。
pub const ABILITY_KEY1_OFF: usize = 8;
/// ability 主热键域（`[ability+0x5ac]`＝setwrap 写路目标）。
pub const ABILITY_HOTKEY_OFF: usize = 0x5ac;
/// ability 孪生变体写域（`[ability+0x1ac]`＝FUN_6f3b1020 面·零引用通道）。
pub const ABILITY_ALT_OFF: usize = 0x1ac;
/// refresh 模式槽域（`[rec+0x188]`＝∈{0,1} 分支门；join
/// `command_bar::BAR_TAIL_TAG_OFF` 同槽）。
pub const REC_REFRESH_MODE_OFF: usize = crate::game_hud::resources::command_bar::BAR_TAIL_TAG_OFF;

/// wrapper caller band 直方图（PIN `band_hist_wrapper` 机读·计数单位＝
/// 非空宿主键数 32〔35 站归容·0x6f415ef0 等三宿主双站〕按 `host>>12`
/// 分带＝92 类能力 ctor 域谱）。
pub const WRAPPER_BAND_HIST: [(&str, u32); 13] = [
    ("0x6f412", 1),
    ("0x6f415", 9),
    ("0x6f416", 7),
    ("0x6f417", 2),
    ("0x6f47f", 1),
    ("0x6f4d0", 1),
    ("0x6f506", 1),
    ("0x6f507", 1),
    ("0x6f50d", 2),
    ("0x6f54b", 2),
    ("0x6f590", 2),
    ("0x6f5e1", 1),
    ("0x6f62c", 2),
];

// ─────────────────────────
// 二、12 槽线性扫读序（查读体 FUN_6f398780 主环机械序）
// ─────────────────────────

/// 12 槽位扫读序（外层组内偏移 edi∈{0,4,8,0xc} 组优先×内层列 idx 0..2）；
/// 每槽位＝(列 idx, 组内偏移)：`v=[base+col*0x10]`→`rec=[v+edi]` 二级读。
pub const SLOT_SCAN_ORDER: [(usize, u32); 12] = [
    (0, 0x0),
    (1, 0x0),
    (2, 0x0),
    (0, 0x4),
    (1, 0x4),
    (2, 0x4),
    (0, 0x8),
    (1, 0x8),
    (2, 0x8),
    (0, 0xc),
    (1, 0xc),
    (2, 0xc),
];

// ─────────────────────────
// 三、+0x5ac 写方普查常量面（R605⑧ 勘正真值·16 站三分型）
// ─────────────────────────

/// +0x5ac 域写方三分型（R605⑧：89 disp32/SIB＋C7 imm 两形全 .text 恰 16
/// 站＝C7×10＋89×6）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyWriteKind {
    /// 值写（4 站＝三 thunk 体＋loader 初始写站）。
    ValueWrite,
    /// 清零/复位（9 站＝析构/复位域·含 0x6f38f410/0x6f3a7ba0 两 `-1`
    /// 复位形）。
    ClearReset,
    /// 跨类噪声（3 站＝非热键语义·EscMenu 模式帧槽域/结构拷贝带/0x80
    /// 旗结构域）。
    CrossNoise,
}

/// +0x5ac 域写方单站（站点＋三分型＋域词注记）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HotkeyWriteSite {
    /// 写站地址（指令起点）。
    pub site: u32,
    /// 三分型。
    pub kind: HotkeyWriteKind,
    /// 宿主/域词注记（R605⑧ 原文承载）。
    pub note: &'static str,
}

/// +0x5ac 域写方普查真值 16 站（值写 4＋清零 9＋跨类噪声 3；R603 ⑦
/// 『恰 0 站』系检查侧误读·本表＝R605⑧ 勘正承档）。
pub const HOTKEY_WRITE_SITES: [HotkeyWriteSite; 16] = [
    // ---- 值写 4 ----
    HotkeyWriteSite {
        site: SITE_TWIN_1020_WRITE,
        kind: HotkeyWriteKind::ValueWrite,
        note: "FUN_6f3b1020 写 [ecx+0x1ac]（孪生变体域）",
    },
    HotkeyWriteSite {
        site: SITE_TWIN_1050_WRITE,
        kind: HotkeyWriteKind::ValueWrite,
        note: "FUN_6f3b1050 写 [ecx+0x5ac]（setter 字节恒等孪生）",
    },
    HotkeyWriteSite {
        site: SITE_SETTER_WRITE,
        kind: HotkeyWriteKind::ValueWrite,
        note: "FUN_6f3b1090 写 [ecx+0x5ac]（ability 主域写站）",
    },
    HotkeyWriteSite {
        site: SITE_LOADER_WRITE_5AC,
        kind: HotkeyWriteKind::ValueWrite,
        note: "FUN_6f3ab180 初始写站 mov [eax+0x5ac],ecx",
    },
    // ---- 清零/复位 9 ----
    HotkeyWriteSite {
        site: 0x6f10_4093,
        kind: HotkeyWriteKind::ClearReset,
        note: "清零（析构/复位域）",
    },
    HotkeyWriteSite {
        site: 0x6f34_07df,
        kind: HotkeyWriteKind::ClearReset,
        note: "清零（析构/复位域）",
    },
    HotkeyWriteSite {
        site: 0x6f35_f438,
        kind: HotkeyWriteKind::ClearReset,
        note: "清零（析构/复位域）",
    },
    HotkeyWriteSite {
        site: 0x6f38_07b3,
        kind: HotkeyWriteKind::ClearReset,
        note: "清零（析构/复位域）",
    },
    HotkeyWriteSite {
        site: 0x6f38_2554,
        kind: HotkeyWriteKind::ClearReset,
        note: "清零（析构/复位域）",
    },
    HotkeyWriteSite {
        site: 0x6f38_f410,
        kind: HotkeyWriteKind::ClearReset,
        note: "写 -1 复位形",
    },
    HotkeyWriteSite {
        site: 0x6f3a_7ba0,
        kind: HotkeyWriteKind::ClearReset,
        note: "写 -1 复位形（FUN_6f3a7960 清位站·⑫域·caller 恰 1∈loader 独占）",
    },
    HotkeyWriteSite {
        site: 0x6f68_38cd,
        kind: HotkeyWriteKind::ClearReset,
        note: "清零（析构/复位域）",
    },
    HotkeyWriteSite {
        site: 0x6f68_4a51,
        kind: HotkeyWriteKind::ClearReset,
        note: "清零（析构/复位域）",
    },
    // ---- 跨类噪声 3 ----
    HotkeyWriteSite {
        site: 0x6f39_55a4,
        kind: HotkeyWriteKind::CrossNoise,
        note: "e0325 增补五十四 EscMenu 模式帧槽域既档 join",
    },
    HotkeyWriteSite {
        site: 0x6f34_775f,
        kind: HotkeyWriteKind::CrossNoise,
        note: "∈FUN_6f347665＝[esi+0x5a4..+0x5b8] 结构拷贝带",
    },
    HotkeyWriteSite {
        site: 0x6f35_f783,
        kind: HotkeyWriteKind::CrossNoise,
        note: "∈FUN_6f35f691＝0x80 旗结构域",
    },
];

// ─────────────────────────
// 四、显式输入承载模型（指针域一律句柄·缺表＝宿主输入缺失不冒充）
// ─────────────────────────

/// 命令卡 12 槽宿主模型（bar=[CGameUI+0x3c8] 句柄下的槽面显式承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandBarModel {
    /// 槽基址 `[bar+0x154]+8` 下三列 dword（列 idx 0..2·引擎 `[edx]` 读数
    /// 显式供给）。
    pub slot_cols: [u32; 3],
}

/// record（命令卡按钮记录）模型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecModel {
    /// `[rec+0x94]` 查读门槛（≠0 才进键对比对）。
    pub gate_94: u32,
    /// `[rec+0x190]` ability 句柄（0＝空）。
    pub ability: u32,
    /// `[rec+0x5ac]` record 自有热键域（分派臂2 直写目标）。
    pub hotkey: u32,
}

/// ability 模型（FindButton 键对＋热键域）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbilityModel {
    /// `[ability+4]` 键0（键对 a0 位）。
    pub key0: u32,
    /// `[ability+8]` 键1（键对 orderId 位）。
    pub key1: u32,
    /// `[ability+0x5ac]` 主热键域。
    pub hotkey: u32,
    /// `[ability+0x1ac]` 孪生变体域（零引用通道·模型承载默认 0）。
    pub alt: u32,
}

/// 列内存（dword 句柄→dword 值稀疏表；引擎 `[v+edi]` 第二级读承载）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SlotMem(pub BTreeMap<u32, u32>);

/// record 内存（句柄→[`RecModel`]）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecMem(pub BTreeMap<u32, RecModel>);

/// ability 内存（句柄→[`AbilityModel`]）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AbilityMem(pub BTreeMap<u32, AbilityModel>);

/// 二级槽读（查读体 `mov eax,[edx]`→`mov eax,[edi+eax]` 两站形态）：
/// 列 dword `v` 处句柄 `v+edi` 的槽 record；句柄缺表＝None（宿主输入缺失，
/// 非引擎空判——引擎 `[v+edi]` 无空门）。
pub fn slot_read(col_dword: u32, edi: u32, cols: &SlotMem) -> Option<u32> {
    cols.0.get(&(col_dword.wrapping_add(edi))).copied()
}

/// 12 卡槽键值对线性查读（[`FN_LOOKUP_398780`] 逐支转录）：按
/// [`SLOT_SCAN_ORDER`] 机械扫序遍历 12 槽位，每槽 `rec==0` 跳过→
/// `[rec+0x94]==0` 跳过→键对 `[ability+4]==a1 ∧ [ability+8]==a2` 命中返
/// rec；循环耗尽返 None（引擎 xor eax,eax）。ability 句柄缺表＝宿主输入
/// 缺失→跳过（引擎直读页行为不冒充）。
pub fn lookup_by_keypair(
    bar: &CommandBarModel,
    cols: &SlotMem,
    records: &RecMem,
    abilities: &AbilityMem,
    a1: u32,
    a2: u32,
) -> Option<u32> {
    for &(col, edi) in SLOT_SCAN_ORDER.iter() {
        let col_dword = match bar.slot_cols.get(col) {
            Some(&v) => v,
            None => continue,
        };
        let rec = match slot_read(col_dword, edi, cols) {
            Some(r) => r,
            None => continue,
        };
        if rec == 0 {
            continue; // test eax,eax → je next
        }
        let m = match records.0.get(&rec) {
            Some(&m) => m,
            None => continue, // 句柄缺表＝宿主输入缺失
        };
        if m.gate_94 == 0 {
            continue; // cmp [eax+0x94],0 → je next
        }
        let ab = match abilities.0.get(&m.ability) {
            Some(&a) => a,
            None => continue, // ability 句柄缺表＝宿主输入缺失
        };
        if ab.key0 != a1 {
            continue; // cmp [esi+4],ebx → jne next
        }
        if ab.key1 == a2 {
            return Some(rec); // cmp [esi+8],ebx → je hit
        }
    }
    None
}

/// 分派双臂结果（[`FN_DISPATCH_34DCB0`] ret 0xc 无命中臂＝无状态副作用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindOutcome {
    /// 臂1＝线性查读命中 rec→[`FN_SETWRAP_3B1060`]（ability 主域写＋
    /// tooltip 刷新旗·写结果见 [`SetWrapOutcome`]）。
    AbilityPath { rec: u32, wrote: SetWrapOutcome },
    /// 臂2＝FindButton 命中 rec→[`FN_SETTER_3B1090`] 直写 record 自有域。
    RecordPath { rec: u32 },
    /// 双臂未命中＝不写不刷（原体 je 落 ret）。
    NoBind,
}

/// 设键分派双臂（[`FN_DISPATCH_34DCB0`] 逐支转录）：臂1 线性查读命中→
/// [`set_wrap`] 路（ability 主域写＋刷新旗）；臂2 FindButton 命中
/// （[`FINDBUTTON_VA`] 本体既档·命中面宿主供给）→setter 直写 record 自有
/// 域；双臂未命中→[`BindOutcome::NoBind`]。
pub fn bind_dispatch(
    bar: &CommandBarModel,
    cols: &SlotMem,
    records: &mut RecMem,
    abilities: &mut AbilityMem,
    a1: u32,
    a2: u32,
    v: u32,
    find_button_hit: Option<u32>,
) -> BindOutcome {
    if let Some(rec) = lookup_by_keypair(bar, cols, records, abilities, a1, a2) {
        let m = match records.0.get(&rec) {
            Some(&m) => m,
            // 臂1 rec 缺表＝宿主输入缺失·臂归属如实（写路不冒充）。
            None => {
                return BindOutcome::AbilityPath {
                    rec,
                    wrote: SetWrapOutcome::AbilityMissing,
                }
            }
        };
        let wrote = set_wrap(&m, abilities, v);
        return BindOutcome::AbilityPath { rec, wrote };
    }
    if let Some(rec) = find_button_hit {
        match records.0.get_mut(&rec) {
            Some(m) => m.hotkey = v, // FUN_6f3b1090(rec,v)＝[rec+0x5ac]=v（record 自有域）
            None => {}               // 臂2 rec 缺表＝宿主输入缺失·臂归属如实
        }
        return BindOutcome::RecordPath { rec };
    }
    BindOutcome::NoBind
}

/// setwrap 路结果（[`FN_SETWRAP_3B1060`] ret 4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetWrapOutcome {
    /// `[rec+0x190]` 非零→写 `[ability+0x5ac]=v`＋tooltip 刷新旗（调用方
    /// 据 Wrote 驱动 [`FN_REFRESH_AC790`] 单源）。
    Wrote { ability: u32, value: u32 },
    /// ability 句柄 0（引擎 `test ecx,ecx → je ret`：不写不刷）。
    NoAbility,
    /// ability 句柄非零但缺表＝宿主输入缺失（引擎直读页行为不冒充；
    /// 不写不刷·如实分型）。
    AbilityMissing,
}

/// ability 主域写路（[`FN_SETWRAP_3B1060`] 逐支转录）：`[rec+0x190]` 非零
/// 门→setter 写（`[ability+0x5ac]=v`）→tooltip 刷新旗；门败不写不刷。
pub fn set_wrap(rec: &RecModel, abilities: &mut AbilityMem, v: u32) -> SetWrapOutcome {
    if rec.ability == 0 {
        return SetWrapOutcome::NoAbility;
    }
    match abilities.0.get_mut(&rec.ability) {
        Some(ab) => {
            ab.hotkey = v;
            SetWrapOutcome::Wrote {
                ability: rec.ability,
                value: v,
            }
        }
        None => SetWrapOutcome::AbilityMissing,
    }
}

/// record 热键 getter（[`FN_GETTER_398D90`] 转录）：`[rec+0x190]`→
/// `[ability+0x5ac]`；ability 句柄 0/缺表＝None（引擎无空判·模型侧宿主
/// 输入缺失语义不冒充页行为）。
pub fn record_hotkey(rec: &RecModel, abilities: &AbilityMem) -> Option<u32> {
    if rec.ability == 0 {
        return None;
    }
    abilities.0.get(&rec.ability).map(|a| a.hotkey)
}

/// wrapper CGameUI 门（[`FN_WRAPPER_358750`] 前段）：getter
/// [`FN_CGAMEUI_GETTER`](1,0) 返回非零→放行进分派（门败＝整链不触发）。
/// CGameUI 句柄由宿主显式供给。
pub fn wrapper_gate(cgameui: Option<u32>) -> bool {
    cgameui.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 模型冒烟：12 槽扫序常量与引擎机械序对齐（组优先×列次）。
    #[test]
    fn slot_scan_order_is_group_major() {
        assert_eq!(SLOT_SCAN_ORDER.len(), 12);
        // 外层 edi 组优先：前三槽位同组 0，组内偏移随外层三连递进。
        assert_eq!(SLOT_SCAN_ORDER[0], (0, 0x0));
        assert_eq!(SLOT_SCAN_ORDER[2], (2, 0x0));
        assert_eq!(SLOT_SCAN_ORDER[3], (0, 0x4));
        assert_eq!(SLOT_SCAN_ORDER[9], (0, 0xc));
    }

    /// 模型冒烟：写方普查三分型计数＝4+9+3（R605⑧ 勘正真值）。
    #[test]
    fn write_sites_census_16() {
        assert_eq!(HOTKEY_WRITE_SITES.len(), 16);
        let value = HOTKEY_WRITE_SITES
            .iter()
            .filter(|s| s.kind == HotkeyWriteKind::ValueWrite)
            .count();
        let clear = HOTKEY_WRITE_SITES
            .iter()
            .filter(|s| s.kind == HotkeyWriteKind::ClearReset)
            .count();
        let noise = HOTKEY_WRITE_SITES
            .iter()
            .filter(|s| s.kind == HotkeyWriteKind::CrossNoise)
            .count();
        assert_eq!((value, clear, noise), (4, 9, 3));
    }
}
