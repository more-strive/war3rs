//! 热键字符→按钮触发码换算链模型层（E-0335 增补 HOTKEYTRIG-EV·对局台账 R603
//! 消费，2026-12-20 BATTLE-HOTKEYCVT-W——CSelectMode slot3 的 0x40060064
//! 键臂换算分派体 FUN_6f376360 own-body 全链：键值域头三门＋数字键两级表
//! （[`super::ctrlgroup`] 单源复用不重钉）＋尾段模态双门/0x300 系薄壳臂/
//! 字母域事件克隆→12 卡槽热键查读→27 订单 id 对拍链→按钮动作子分派；
//! **模型层先落**，运行期接线沿留不落）。
//!
//! # 证据链（E-0335 增补 HOTKEYTRIG-EV，`docs/evidence/e0335.md`；零新取证纯消费）
//!
//! - 权威面＝`evidence/summaries/e0335-hotkeytrig-ev.txt`（sha256
//!   `eb9b9c3a…d7c91cd` 9681B 纯 LF）＋探针
//!   `evidence/parsers/probe_e0335_hotkeytrig_ev.py`（sha256 `7e9a78bd…25a813f`
//!   78762B）98/98 PIN＝六体全 SEQ＋两级跳表＋27 常量表＋站锚三表＋census×3
//!   ＋投递链站级机读。
//! - **投递链**（G5）：FUN_6f3519c0 extra 臂 `cmp [e+8],0x40060064`
//!   [`SITE_EXTRA_CMP_40060064`]→命中站 [`SITE_EXTRA_HIT_JCC`] 尾跳
//!   0x6f3520f0（键分发主臂·INPUT-EV4① 既档）→CSelectMode slot6=
//!   [`CSELECTMODE_SLOT6`] 转发门→slot3 [`FN_SLOT3_ARMTBL_3756A0`] 码域
//!   臂表（[`SLOT3_ARM_TABLE`]）→0x40060064 臂 [`SITE_SLOT3_CONV_CALL`]
//!   ＝本刀换算分派体。
//! - **换算分派体** [`FN_CONVERT_376360`]（G1）：互斥/使能门
//!   `[CGameUI+0x1ac]==0→返 0`（[`SITE_MUTEX_GATE`] `jne` 放行——0x1ac
//!   非零＝换算使能·R601④ 聊天互斥门写方 INPUT-EV4② 既档销案）→模态门
//!   FUN_6f0576f0(2)/(1)→键值域头三门（>0x113 尾段/0x112..0x113 模态臂/
//!   k−2≤0x37 两级表）＝数字键两级表面 [`super::ctrlgroup::route_ctrl_key`]
//!   **单源复用不重写**（R611 挂刀⑩明令）→尾段 [`convert_tail_route`]：
//!   模态双门→0x300..0x304 薄壳臂→在局门 FUN_6f30e9a0→0x307/0x100 薄壳臂
//!   →其余键值＝**字母域换算主臂**（[`SITE_CLONE_CALL_A`]）。
//! - **字母域主臂**（G1④）：事件克隆体 [`FN_CLONE_371760`]（vt 三段覆写
//!   [`CLONE_VT_TRIPLE`]＋[事件+4..+0x1f] 0x1cB 原样承载）→
//!   `[CGameUI+0x3c8]`（[`super::hotkey_load::CGAMEUI_BAR_OFF`] 单源）→
//!   12 卡槽热键查读体 [`FN_SCAN_39C5B0`]（[`SITE_SCAN_CALL`] 独占 caller
//!   E8 恰 1）→返 0＝信息条路（二次克隆 [`SITE_INFOBAR_CLONE_B`]＋
//!   `[CGameUI+0x3c4]+0x148` FUN_6f39c720）→返 1＝出参码过 **27 订单 id
//!   对拍链**（[`ORDER_ID_TABLE_27`] 23 站 [`ORDER_CMP_SITES`]）→
//!   FUN_6f33b410 声音→按钮动作子分派 [`FN_SUBDISP_3752C0`]。
//! - **12 卡槽查读体**（G2）：`[bar+0x154]+8` 基址（
//!   [`SITE_SCAN_BASE_LD`]）→4 组×3 槽双循环（扫序 [`super::hotkey_load::
//!   SLOT_SCAN_ORDER`] 单源复用）→双门槛 `{[rec+0x94]≠0·[rec+0x138]≠0}`→
//!   热键比对站 [`SITE_SCAN_HK_CMP`] `cmp [ecx+0x5ac],ebx`＝
//!   `[rec+0x190]→[ability+0x5ac]==按键值` 线性扫→命中读 ability 四域
//!   {+8/+0xc/+0x10/+0x14}＋FUN_6f3986c0(0)/(1) 主/次码＋哨兵
//!   [`SENTINEL_ADDR`]=0xd0142 两路对拍＋FUN_6f399230(ability,1) 位读→
//!   **五支出参装配** [`scan_outputs`]（机械五支：位读==1/位读≠1/主域
//!   哨兵/次域哨兵/双哨兵零写 ret 1）。
//! - **子分派体**（G3）：flags=[arg3]&0x3ff（[`SITE_SUB_FLAGS`]）：
//!   bit0/0x280/0x18 三臂→余下码−2 两级表（[`SUB_BYTE_TABLE`] 255B
//!   机械转录＋[`SUB_JUMP_TABLE`] 3 项）＝键值 {2,4,6,0x100}→
//!   FUN_6f377a50（FindButton 路）·0x20→FUN_6f377960（空格臂）·余默认退。
//! - **caller census**（G6）：换算体 E8 恰 3 {CSelectMode slot3
//!   [`SITE_SLOT3_CONV_CALL`]/0x6f3a1cb0 CSignalMode 0x40060064 臂（L156
//!   既档 join）/0x6f3a1f30 臂归属未裁沿留}；查读体 E8 恰 1＝
//!   [`SITE_SCAN_CALL`] 换算体独占；子分派 E8 恰 6（含换算体自呼
//!   [`SITE_SUB_CALL`]/0x6f3c2b90 未归容沿留）。
//!
//! # 转录说明
//!
//! - **静态转录级**（沿 [`super::hotkey_load`] 惯例）：纯核显式输入承载；
//!   指针域一律句柄承载不冒充（句柄缺表＝宿主输入缺失→跳过并注记）。
//! - **数字键两级表面＝[`super::ctrlgroup`] 单源**（BYTE_TABLE/JUMP_TABLE/
//!   ARM_GROUPS/route_ctrl_key 不重钉；本件测试与探针 PIN `tbl_key_byte`/
//!   `tbl_key_jump` 恒等对拍＝单源守护）。
//! - **extent 口径差如实**：[`FN_CONVERT_376360`]＝R603 own-body
//!   [0x6f376360,0x6f376cf6) 2454B/746（含 .text 数据岛带）；
//!   [`super::ctrlgroup`] 主代码口径 [0x6f376360,0x6f376bef) 2191B/634
//!   ＋数据岛 [0x6f376bef,0x6f376c60) 另计——同体两登记口径并存不回改。
//! - **查读体域词勘注**：摘要 G2⑤ 概称行「out0=[rec+4]·out1=主码」系
//!   esi 重载前读法；机械 `mov esi,ecx`（esi=ability）后五支出参源全
//!   ability 域 {+4/+8/+0xc/+0x10/+0x14}＋主/次码——登记级勘注不回改摘要。
//! - **子分派键值 6**：[`SUB_BYTE_TABLE`] bt[4]=0（机械 hex）→键值 6 同
//!   FUN_6f377a50 臂；档面总结行「键值 {2,4,0x100}」未列 6＝表值权威如实。
//!
//! # 显式未决/UNPROVEN 边界
//!
//! - **27 订单 id 业务名不发明**（0xD0xxx 带既档域词·R603⑦ 承档）；
//!   表尾 4 槽 {0xd0022,0xd0021,0xd0010,0xd0007} 不参与 cmp 链＝登记如实。
//! - **B/A 组汇合段差**（0x6f376b39..0x6f376b4a 间 B 组尾部指令）未逐句
//!   在档＝沿留；C 组交换形 `edi=[ebp+8];[ebp+8]=0` 机械在档已转录。
//! - **下游臂 own-body**（FUN_6f375ea0/0x6f375100/0x6f377a50/0x6f377960/
//!   0x6f376020/0x6f2529a0/0x6f252a10/0x6f39c720/0x6f37a570/FUN_6f3986c0/
//!   FUN_6f399230）＝R603 沿留②③承原样，本件只钉 extent/调站锚·命中面
//!   由宿主显式供给（FindButton 命中面先例同谱）。
//! - **运行期接线沿留**：投递链头段/转发门返回值、克隆体调用通道、
//!   信息条/声音/施令体副作用均不接线（模型层先落·R611 挂刀⑩明令）。
//! - FUN_6f0576f0(2)/(1) 实参两域词（modal2 带 `[CGameUI+0x24c]` edi 读）
//!   业务名沿留；`[CGameUI+0x1ac]` 互斥/使能域＝INPUT-EV4② 写方既档域。

use std::collections::BTreeMap;

use super::ctrlgroup::{route_ctrl_key, CtrlKeyRoute};
use super::hotkey_load::{slot_read, AbilityMem, CommandBarModel, SlotMem, SLOT_SCAN_ORDER};

// ─────────────────────────
// 一、引擎锚（七体 extent＋join 单源·extent＝(VA, 字节长)；sha/SEQ＝套件对拍）
// ─────────────────────────

/// 换算分派体（FUN_6f376360·[0x6f376360,0x6f376cf6) 2454B/746·sha
/// `70b51a0cd285298c9f501975d30e0c42fd9c736422201510341d3c25a6a02560`·
/// boundary ret+cc(10)·R603 own-body 口径含数据岛带；join
/// [`super::selection::FN_GROUP_DEFINE_UI`] 同体单源＝
/// [`super::ctrlgroup::FN_CSELECT_EVENT_HANDLER`]）。
pub const FN_CONVERT_376360: (u32, usize) = (0x6f37_6360, 2454);
/// 12 卡槽热键查读体（FUN_6f39c5b0·[0x6f39c5b0,0x6f39c71f) 367B/141·sha
/// `5ff1268b1c136af7dfd6e59a68be04ebfa6cedf8395897147b4ae5b3f6abe4bb`·
/// boundary ret+cc(1)·ret 0x30＝12 栈参·caller E8 恰 1＝换算体独占）。
pub const FN_SCAN_39C5B0: (u32, usize) = (0x6f39_c5b0, 367);
/// 按钮动作子分派体（FUN_6f3752c0·[0x6f3752c0,0x6f37568c) 972B/381·sha
/// `7e1fab5add262d2fa79be4dac8e4557aaba06397099856297f447aee9c73190a`·
/// boundary ret+cc(4)·caller E8 恰 6）。
pub const FN_SUBDISP_3752C0: (u32, usize) = (0x6f37_52c0, 972);
/// 事件克隆体（FUN_6f371760·[0x6f371760,0x6f37179a) 58B/17·sha
/// `46a5fb8bc36a3ae54b261b923f38ba1d473323825d291fb426f30bbeb2c5fd9e`·
/// boundary ret+cc(6)·ret 4＝0x20B 栈克隆）。
pub const FN_CLONE_371760: (u32, usize) = (0x6f37_1760, 58);
/// CSelectMode slot3 own-body（FUN_6f3756a0·[0x6f3756a0,0x6f375808) 392B/
/// 150·sha `8dd52e9c27d3aa941af91f63f64c360b5d00cb45975df4cc78a35967fde0fa2f`·
/// boundary ret+cc(8)·码域臂表宿主）。
pub const FN_SLOT3_ARMTBL_3756A0: (u32, usize) = (0x6f37_56a0, 392);
/// 薄壳臂 A（FUN_6f34e100·[0x6f34e100,0x6f34e10f) 15B/5·boundary jmp+cc(1)·
/// `[CGameUI+0x3dc]`→尾跳 0x6f38f9d0）。
pub const FN_THIN_34E100: (u32, usize) = (0x6f34_e100, 15);
/// 薄壳臂 B（FUN_6f34e180·[0x6f34e180,0x6f34e18f) 15B/5·boundary jmp+cc(1)·
/// `[CGameUI+0x3e0]`→尾跳 0x6f38faf0）。
pub const FN_THIN_34E180: (u32, usize) = (0x6f34_e180, 15);

/// CSelectMode vt（0x6f98e0ec·G5⑧ 机读前 11 槽＝[`CSELECTMODE_VT11`]）。
pub const CSELECTMODE_VT: u32 = 0x6f98_e0ec;
/// CSelectMode slot6（头段转发门谓词体·返回值运行期未证沿留）。
pub const CSELECTMODE_SLOT6: u32 = 0x6f35_0ba0;
/// 换算分派体 join 单源（[`super::selection::FN_GROUP_DEFINE_UI`]＝
/// [`super::ctrlgroup::FN_CSELECT_EVENT_HANDLER`] 同体不重钉）。
pub const CONVERT_DISPATCH_VA: u32 = super::selection::FN_GROUP_DEFINE_UI;

/// 键分发主臂尾跳靶（0x6f3520f0·INPUT-EV4① own-body 既档 join·extent 归
/// INPUT 域本件不重钉）。
pub const KEY_DISPATCH_MAIN_ARM: u32 = 0x6f35_20f0;
/// 27 订单 id 常量表基址（[0x6fa4a618..0x6fa4a670] 23 槽参与 cmp 链＋尾 4 槽）。
pub const ORDER_TABLE_ADDR: u32 = 0x6fa4_a618;
/// 哨兵常量槽（[0x6fa4a5d8]=0xd0142·G2 查读体两路对拍）。
pub const SENTINEL_ADDR: u32 = 0x6fa4_a5d8;
/// 哨兵值（0xd0142）。
pub const SENTINEL_VALUE: u32 = 0xD_0142;
/// 子分派字节表基址（.text 数据岛 255×byte @0x6f375400）。
pub const SUB_BYTE_TABLE_ADDR: u32 = 0x6f37_5400;
/// 子分派跳表基址（.text 数据岛 3×dword @0x6f3753f4）。
pub const SUB_JUMP_TABLE_ADDR: u32 = 0x6f37_53f4;
/// 事件克隆体 vt 三段覆写 {0x6f95214c→0x6f952160→0x6f956550}（G4⑦）。
pub const CLONE_VT_TRIPLE: [u32; 3] = [0x6f95_214c, 0x6f95_2160, 0x6f95_6550];

// ===== 站锚（PIN stations 机读＋机械 dump 逐站） =====

/// extra 臂键码比较站（`cmp [e+8],0x40060064`）。
pub const SITE_EXTRA_CMP_40060064: u32 = 0x6f35_1b7c;
/// extra 臂命中站（尾跳 0x6f3520f0 前 jcc）。
pub const SITE_EXTRA_HIT_JCC: u32 = 0x6f35_1bbe;
/// extra 臂尾跳站（`jmp 0x6f3520f0`）。
pub const SITE_EXTRA_JMP_3520F0: u32 = 0x6f35_1bc2;
/// slot3 0x40060064 比较站（L23/L45 既档·与本窗臂调站两站并存如实）。
pub const SITE_SLOT3_CODE_CMP: u32 = 0x6f37_5766;
/// slot3 0x40060064 臂调站（`call 0x6f376360`）。
pub const SITE_SLOT3_CONV_CALL: u32 = 0x6f37_57c7;
/// slot3 0x1a0064..68 五项表（@0x6f3757ec）。
pub const SLOT3_PENT_TABLE_ADDR: u32 = 0x6f37_57ec;

/// 换算体互斥/使能门比较站（`cmp [eax+0x1ac],0`）。
pub const SITE_MUTEX_GATE: u32 = 0x6f37_6392;
/// 互斥门放行站（`jne 0x6f3763b1`＝0x1ac 非零放行）。
pub const SITE_MUTEX_JNE: u32 = 0x6f37_6399;
/// 模态门 2 调站（`call 0x6f0576f0`·ecx=2·edi=[CGameUI+0x24c]）。
pub const SITE_MODAL2_CALL: u32 = 0x6f37_63c3;
/// 模态门 1 调站（`call 0x6f0576f0`·ecx=1）。
pub const SITE_MODAL1_CALL: u32 = 0x6f37_63d0;
/// 键值顶门站（`cmp 0x113` 后 `jg 0x6f3769b8`）。
pub const SITE_KV_TOP_JG: u32 = 0x6f37_63e4;
/// 键态直落门站（`cmp 0x112` 后 `jge 0x6f37693f`）。
pub const SITE_KEYSTATE_JGE: u32 = 0x6f37_63f0;
/// 数字臂公共段在局门调站（`call 0x6f30e9a0`）。
pub const SITE_IN_GAME_GATE_DIGIT: u32 = 0x6f37_6468;
/// 数字臂本机槽获取调站（`call 0x6f1c3330`）。
pub const SITE_SLOT_GETTER_1C3330: u32 = 0x6f37_6483;
/// 数字臂选集快照调站（`call 0x6f275ed0`）。
pub const SITE_SEL_SNAPSHOT: u32 = 0x6f37_64e8;
/// 按号施令写组调站（`call 0x6f2753f0`＝[`super::ctrlgroup::FN_GROUP_WRITE`]
/// caller 2 之一）。
pub const SITE_ISSUE_2753F0: u32 = 0x6f37_65ac;
/// 按号施令 wire 调站（`call 0x6f69f5f0`）。
pub const SITE_ISSUE_69F5F0: u32 = 0x6f37_65b6;
/// 子组臂快照调站（`call 0x6f272320`＝[`super::ctrlgroup::FN_GROUP_SNAPSHOT`]）。
pub const SITE_SUBGRP_272320: u32 = 0x6f37_6643;
/// 组唤回调站（`call 0x6f379b40`＝[`super::ctrlgroup::FN_GROUP_RECALL`]
/// caller 恰 1·join [`super::ctrlgroup::RECALL_KEY_CALLERS`] 站表）。
pub const SITE_GROUP_RECALL: u32 = 0x6f37_68a5;
/// 双击时间戳调站（`call 0x6f154da0`）。
pub const SITE_TIMESTAMP: u32 = 0x6f37_68b2;
/// 重复门调站（`call 0x6f34dae0`）。
pub const SITE_REPEAT_GATE: u32 = 0x6f37_6921;
/// 尾段 0x300 系换算站（`add eax,-0x300`）。
pub const SITE_KV300_SUB: u32 = 0x6f37_69de;
/// 薄壳臂 A 调站（`call 0x6f34e100`）。
pub const SITE_THIN100_CALL: u32 = 0x6f37_69e4;
/// 薄壳臂 A 尾跳回站（`jmp 0x6f376bd6`）。
pub const SITE_THIN100_TAIL_JMP: u32 = 0x6f37_69e9;
/// 尾段模态门 2 出站（`jne 0x6f376bd6`）。
pub const SITE_MODAL2_EXIT_JNE: u32 = 0x6f37_69bc;
/// 尾段模态门 1 出站（`jne 0x6f376bd6`）。
pub const SITE_MODAL1_EXIT_JNE: u32 = 0x6f37_69c4;
/// 尾段 0x300 带下界站（`cmp eax,0x300` jl）。
pub const SITE_300_BOUND_LOW: u32 = 0x6f37_69cd;
/// 尾段 0x300 带上界站（`cmp eax,0x305` jge＝带内 0x300..0x304）。
pub const SITE_300_BOUND_HIGH: u32 = 0x6f37_69d4;
/// 尾段在局门调站（`call 0x6f30e9a0`）。
pub const SITE_IN_GAME_GATE_TAIL: u32 = 0x6f37_69ee;
/// 尾段在局门出站（`jne 0x6f376bd6`）。
pub const SITE_IN_GAME_TAIL_JNE: u32 = 0x6f37_69f5;
/// 0x307 比较站（`cmp eax,0x307` je）。
pub const SITE_307_CMP: u32 = 0x6f37_69fe;
/// 0x100 比较站（`cmp eax,0x100` je）。
pub const SITE_100_CMP: u32 = 0x6f37_6a09;
/// 字母域克隆调站（`call 0x6f371760` 第一站）。
pub const SITE_CLONE_CALL_A: u32 = 0x6f37_6a2d;
/// 查读体调站（`call 0x6f39c5b0`＝caller E8 恰 1 独占）。
pub const SITE_SCAN_CALL: u32 = 0x6f37_6a4d;
/// 订单链首比较站（`cmp eax,[0x6fa4a618]`）。
pub const SITE_ORDER_CMP_FIRST: u32 = 0x6f37_6a5f;
/// A 组靶调站（`call 0x6f2529a0`）。
pub const SITE_NET_A_CALL: u32 = 0x6f37_6a67;
/// C 组汇合交换站（`mov edi,[ebp+8]; mov [ebp+8],0`）。
pub const SITE_C_MERGE_SWAP: u32 = 0x6f37_6b39;
/// B 组靶调站（`call 0x6f252a10`＝B 汇合点）。
pub const SITE_NET_B_CALL: u32 = 0x6f37_6b45;
/// A 组汇合/声音调站（`call 0x6f33b410`）。
pub const SITE_SOUND_CALL: u32 = 0x6f37_6b4a;
/// 子分派调站（`call 0x6f3752c0`＝换算体自呼臂）。
pub const SITE_SUB_CALL: u32 = 0x6f37_6b60;
/// 信息条路二次克隆调站（`call 0x6f371760`）。
pub const SITE_INFOBAR_CLONE_B: u32 = 0x6f37_6b92;
/// 信息条调站（`call 0x6f39c720`）。
pub const SITE_INFOBAR_CALL: u32 = 0x6f37_6bb8;
/// 薄壳臂 B 调站（`call 0x6f34e180`）。
pub const SITE_THIN180_CALL: u32 = 0x6f37_6bd1;
/// 尾出站（`mov eax,1`·ret 4）。
pub const SITE_TAIL_EXIT: u32 = 0x6f37_6bd6;

/// 查读体槽基装载站（`mov eax,[ecx+0x154]`）。
pub const SITE_SCAN_BASE_LD: u32 = 0x6f39_c5d2;
/// 查读体 record 门槛一站（`cmp [eax+0x94],0`）。
pub const SITE_SCAN_GATE_94: u32 = 0x6f39_c5ef;
/// 查读体 record 门槛二站（`cmp [eax+0x138],0`）。
pub const SITE_SCAN_GATE_138: u32 = 0x6f39_c5f8;
/// 查读体 ability 指针装载站（`mov ecx,[eax+0x190]`）。
pub const SITE_SCAN_ABILITY_LD: u32 = 0x6f39_c601;
/// 热键比对站（`cmp [ecx+0x5ac],ebx`＝[ability+0x5ac] vs 按键值）。
pub const SITE_SCAN_HK_CMP: u32 = 0x6f39_c607;
/// 查读体空槽/门败跳过站。
pub const SITE_SCAN_LOOP_SKIP: u32 = 0x6f39_c60f;
/// 查读体耗尽返 0 站（`xor eax,eax`）。
pub const SITE_SCAN_EXHAUST: u32 = 0x6f39_c714;
/// 主码读调站（`call 0x6f3986c0`·push 0）。
pub const SITE_SCAN_PRIMARY_CALL: u32 = 0x6f39_c63f;
/// 次路码读调站（`call 0x6f3986c0`·push 1）。
pub const SITE_SCAN_SECONDARY_CALL: u32 = 0x6f39_c64b;
/// 哨兵装载站（`mov ecx,[0x6fa4a5d8]`）。
pub const SITE_SCAN_SENTINEL_LD: u32 = 0x6f39_c650;
/// 哨兵对拍一站（`cmp ebx,ecx`＝[ability+8] 路）。
pub const SITE_SCAN_SENT_CMP_PRIMARY: u32 = 0x6f39_c65b;
/// 哨兵对拍二站（`cmp edi,ecx`＝[ability+0xc] 路）。
pub const SITE_SCAN_SENT_CMP_SECONDARY: u32 = 0x6f39_c663;
/// 位读调站（`call 0x6f399230`·push 1）。
pub const SITE_SCAN_BITREAD_CALL: u32 = 0x6f39_c66b;
/// 位读==1 支装配起点站。
pub const SITE_SCAN_ARM_BIT1: u32 = 0x6f39_c683;
/// 位读≠1 支装配起点站。
pub const SITE_SCAN_ARM_BIT0: u32 = 0x6f39_c6a0;
/// 次域哨兵支装配站（[ability+0xc]==哨兵·[ability+8] 非）。
pub const SITE_SCAN_ARM_SEC_SENT: u32 = 0x6f39_c6bd;
/// 主域哨兵支装配站（[ability+8]==哨兵）。
pub const SITE_SCAN_ARM_PRI_SENT: u32 = 0x6f39_c6e8;
/// 双哨兵零写支站（[ability+8]==[ability+0xc]==哨兵→ret 1 零出参写）。
pub const SITE_SCAN_ARM_BOTH_SENT: u32 = 0x6f39_c706;

/// 子分派 flags 掩码站（`and` 后 0x3ff 域·站 0x6f375308）。
pub const SITE_SUB_FLAGS: u32 = 0x6f37_5308;
/// 子分派 bit0 臂调站（`call 0x6f375ea0`·6 栈参）。
pub const SITE_SUB_ARM_BIT0: u32 = 0x6f37_532e;
/// 子分派 0x280 臂调站（`call 0x6f376020`·R429 六臂既档）。
pub const SITE_SUB_ARM_280: u32 = 0x6f37_5358;
/// 子分派 0x18 臂调站（`call 0x6f375100`·3 栈参）。
pub const SITE_SUB_ARM_18: u32 = 0x6f37_5385;
/// 子分派跳表项 0 臂站（→call 0x6f377a50＝FindButton 路·census1 join）。
pub const SITE_SUB_JTBL_0: u32 = 0x6f37_53ac;
/// 子分派跳表项 1 臂站（→call 0x6f377960＝空格臂·census1 join）。
pub const SITE_SUB_JTBL_1: u32 = 0x6f37_53cb;
/// 子分派跳表项 2 臂站（默认退）。
pub const SITE_SUB_JTBL_DEF: u32 = 0x6f37_53e6;

// ===== 偏移（既有单源复用＋本件新钉） =====

/// CGameUI 互斥/使能域（`[CGameUI+0x1ac]`·==0 禁用返 0/非零放行；写方
/// INPUT-EV4② FUN_6f34ebd0 toggle＋FUN_6f3900a0 站 0x6f390190 既档）。
pub const CGAMEUI_MUTEX_FIELD: usize = 0x1ac;
/// CGameUI 模态门第二实参域（`[CGameUI+0x24c]`·FUN_6f0576f0(2) edi 实参；
/// 业务名沿留）。
pub const CGAMEUI_MODAL_24C_FIELD: usize = 0x24c;
/// CGameUI 信息条宿主域（`[CGameUI+0x3c4]`·返 0 路宿主链头）。
pub const CGAMEUI_INFOBAR_FIELD: usize = 0x3c4;
/// 信息条内层偏移（`[+0x148]`）。
pub const INFOBAR_148_OFF: usize = 0x148;
/// 薄壳臂 A 宿主域（`[CGameUI+0x3dc]`→尾跳 0x6f38f9d0）。
pub const CGAMEUI_THIN_3DC_FIELD: usize = 0x3dc;
/// 薄壳臂 B 宿主域（`[CGameUI+0x3e0]`→尾跳 0x6f38faf0）。
pub const CGAMEUI_THIN_3E0_FIELD: usize = 0x3e0;
/// record 查读门槛二域（`[rec+0x138]` ≠0；与 [`REC_GATE_OFF`]+0x94 双门槛）。
pub const REC_GATE_138_OFF: usize = 0x138;
/// ability 查读四域（命中段 `mov esi,ecx`（esi=ability）后读）：
/// `[ability+8]`/`[ability+0xc]`/`[ability+0x10]`/`[ability+0x14]`。
pub const ABILITY_FIELD_8: usize = 8;
/// `[ability+0xc]`（次域·哨兵对拍二路）。
pub const ABILITY_FIELD_C: usize = 0xc;
/// `[ability+0x10]`（位读≠1 支 out1 源）。
pub const ABILITY_FIELD_10: usize = 0x10;
/// `[ability+0x14]`（位读==1 支 out1 源）。
pub const ABILITY_FIELD_14: usize = 0x14;

// ─────────────────────────
// 二、slot3 码域臂表＋CSelectMode vt（G5⑧⑨ 机读）
// ─────────────────────────

/// CSelectMode vt 前 11 槽（PIN `cselectmode_vt` 机读·slot2=0x6f056af0
/// 注册体/slot3=[`FN_SLOT3_ARMTBL_3756A0`]/slot6=[`CSELECTMODE_SLOT6`]）。
pub const CSELECTMODE_VT11: [u32; 11] = [
    0x6f03_1fb0,
    0x6f37_2530,
    0x6f05_6af0,
    0x6f37_56a0,
    0x6f05_62e0,
    0x6f05_6300,
    0x6f35_0ba0,
    0x6f35_0db0,
    0x6f35_0100,
    0x6f37_2590,
    0x6f37_3400,
];

/// slot3 码域臂表（G5⑨ 机读·9 项；0x1a0064..0x1a0068 五项另表
/// [`SLOT3_PENT_TABLE_ADDR`]）。
pub const SLOT3_ARM_TABLE: [(u32, u32); 9] = [
    (0x1_0064, 0x6f37_6d70),
    (0x1_0065, 0x6f3a_0250),
    (0x3_0064, 0x6f37_5500),
    (0x3_0065, 0x6f37_6170),
    (0x3_0066, 0x6f37_7c80),
    (0x5_0065, 0x6f37_5ca0),
    (0x5_006e, 0x6f37_7cf0),
    (0x400_60064, 0x6f37_6360), // 0x40060064→换算分派体（本刀）
    (0x400_60066, 0x6f37_6c60),
];

/// 0x1a0064..0x1a0068 五项表臂码（@ [`SLOT3_PENT_TABLE_ADDR`]·靶址运行期
/// 沿留）。
pub const SLOT3_PENT_CODES: [u32; 5] = [0x1a0064, 0x1a0065, 0x1a0066, 0x1a0067, 0x1a0068];

/// slot3 码域臂查找（G5⑨ 判序转录）：0x1a0064..0x1a0068∈五项表；其余查
/// [`SLOT3_ARM_TABLE`]；未命中 None（slot3 体内其余码走默认臂沿留）。
pub fn slot3_arm_for_code(code: u32) -> Option<u32> {
    if (0x1a0064..=0x1a0068).contains(&code) {
        return Some(SLOT3_PENT_TABLE_ADDR);
    }
    SLOT3_ARM_TABLE
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, target)| *target)
}

// ─────────────────────────
// 三、子分派体两级表（G3⑥ 机械转录·PIN tbl_sub_byte/tbl_sub_jump）
// ─────────────────────────

/// 子分派跳表 3 项（PIN `tbl_sub_jump` 机读：项 0→
/// [`SITE_SUB_JTBL_0`] FindButton 路／项 1→[`SITE_SUB_JTBL_1`] 空格臂／
/// 项 2→[`SITE_SUB_JTBL_DEF`] 默认退）。
pub const SUB_JUMP_TABLE: [u32; 3] = [0x6f37_53ac, 0x6f37_53cb, 0x6f37_53e6];

/// 子分派字节映射表 255 项（PIN `tbl_sub_byte` 机械转录 @
/// [`SUB_BYTE_TABLE_ADDR`]·索引=flags 码−2）：bt[0]=bt[2]=bt[4]=0（键值
/// {2,4,6}→项 0 FindButton 路）·bt[30]=1（键值 0x20 空格→项 1）·
/// bt[254]=0（键值 0x100→项 0）·余 2（默认退）。
pub const SUB_BYTE_TABLE: [u8; 255] = {
    let mut t = [2u8; 255];
    t[0] = 0;
    t[2] = 0;
    t[4] = 0;
    t[30] = 1;
    t[254] = 0;
    t
};

/// 子分派 flags 码掩码域（`[arg3]&0x3ff`）。
pub const SUB_FLAGS_MASK: u32 = 0x3ff;

/// 子分派臂（[`FN_SUBDISP_3752C0`] flags=[arg3]&0x3ff 判序转录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubDispatchRoute {
    /// flags bit0→FUN_6f375ea0（站 [`SITE_SUB_ARM_BIT0`]·6 栈参）。
    Bit0,
    /// flags==0x280→FUN_6f376020（站 [`SITE_SUB_ARM_280`]·R429 六臂既档）。
    Flag280,
    /// flags==0x18→FUN_6f375100（站 [`SITE_SUB_ARM_18`]·3 栈参）。
    Flag18,
    /// 码−2 表值 0→FUN_6f377a50（FindButton 路·键值 {2,4,6,0x100}）。
    FindButtonArm,
    /// 表值 1→FUN_6f377960（键值 0x20 空格臂）。
    SpaceArm,
    /// 表值 2/表域外→默认退（表域外＝模型侧保守承载·引擎界站未在档沿留）。
    Default,
}

/// 子分派路由纯函数（[`FN_SUBDISP_3752C0`] G3⑥ 判序转录）：flags bit0→
/// [`SubDispatchRoute::Bit0`]；==0x280→[`SubDispatchRoute::Flag280`]；
/// ==0x18→[`SubDispatchRoute::Flag18`]；余下 flags 码−2 查
/// [`SUB_BYTE_TABLE`]→0=[`SubDispatchRoute::FindButtonArm`]／1=
/// [`SubDispatchRoute::SpaceArm`]／2=[`SubDispatchRoute::Default`]。
pub fn subdispatch_route(flags: u32) -> SubDispatchRoute {
    let f = flags & SUB_FLAGS_MASK;
    if f & 1 != 0 {
        return SubDispatchRoute::Bit0;
    }
    if f == 0x280 {
        return SubDispatchRoute::Flag280;
    }
    if f == 0x18 {
        return SubDispatchRoute::Flag18;
    }
    // 码−2 两级表（flags 码域 2..=0x3ff；模型侧越界保守落 Default·
    // 引擎界站未在档＝沿留注记）。
    let idx = f.wrapping_sub(2);
    if idx > 254 {
        return SubDispatchRoute::Default;
    }
    match SUB_BYTE_TABLE[idx as usize] {
        0 => SubDispatchRoute::FindButtonArm,
        1 => SubDispatchRoute::SpaceArm,
        _ => SubDispatchRoute::Default,
    }
}

// ─────────────────────────
// 四、27 订单 id 对拍链（G1④ 机械转录·PIN tbl_const27）
// ─────────────────────────

/// 27 订单 id 常量表（PIN `tbl_const27` 机械读数 @[`ORDER_TABLE_ADDR`]：
/// 槽 0..22 参与 23 站 cmp 链·尾 4 槽 {0xd0022,0xd0021,0xd0010,0xd0007}
/// 不参与链＝登记如实·业务名不发明）。
pub const ORDER_ID_TABLE_27: [u32; 27] = [
    0xD0020, 0xD001A, 0xD001B, 0xD001C, 0xD001D, 0xD001E, 0xD01F3, 0xD003B, 0xD003C, 0xD003D,
    0xD003E, 0xD003F, 0xD0040, 0xD0041, 0xD0042, 0xD0043, 0xD0044, 0xD0045, 0xD0046, 0xD01EE,
    0xD01EF, 0xD01F0, 0xD01F1, 0xD0022, 0xD0021, 0xD0010, 0xD0007,
];

/// 23 站 cmp 站序（机械 dump 逐站·与 [`ORDER_ID_TABLE_27`] 槽 0..22 一一
/// 对应；站 22（末站）未命中 jne 直落 A 汇合点 [`SITE_SOUND_CALL`]）。
pub const ORDER_CMP_SITES: [u32; 23] = [
    0x6f37_6a5f,
    0x6f37_6a71,
    0x6f37_6a7d,
    0x6f37_6a89,
    0x6f37_6a95,
    0x6f37_6aa1,
    0x6f37_6aad,
    0x6f37_6ab9,
    0x6f37_6ac1,
    0x6f37_6ac9,
    0x6f37_6ad1,
    0x6f37_6ad9,
    0x6f37_6ae1,
    0x6f37_6ae9,
    0x6f37_6af1,
    0x6f37_6af9,
    0x6f37_6b01,
    0x6f37_6b09,
    0x6f37_6b11,
    0x6f37_6b19,
    0x6f37_6b21,
    0x6f37_6b29,
    0x6f37_6b31,
];

/// 订单链分组结果（G1④ 三分组＋耗尽汇合）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderChainOutcome {
    /// 槽 0（0xd0020）→FUN_6f2529a0（A 组靶 [`SITE_NET_A_CALL`]）。
    NetA,
    /// 槽 1..6（0xd001a..0xd001e＋0xd01f3）→FUN_6f252a10（B 组靶
    /// [`SITE_NET_B_CALL`]）。
    NetB,
    /// 槽 7..22（0xd003b..0xd0046＋0xd01ee..0xd01f1）→edi 交换
    /// （`edi=[ebp+8];[ebp+8]=0`·[`SITE_C_MERGE_SWAP`]）。
    Swap,
    /// 23 站耗尽→直落 A 汇合点（末站 jne [`SITE_SOUND_CALL`]·不交换
    /// 不调 A/B 靶·声音＋子分派续走）。
    NoMatch,
}

/// 订单 id 对拍链纯函数（G1④ 判序转录）：按 [`ORDER_ID_TABLE_27`] 槽序
/// 槽 0→A／槽 1..6→B／槽 7..22→C(交换)／耗尽→[`OrderChainOutcome::NoMatch`]。
pub fn order_id_chain_route(code: u32) -> OrderChainOutcome {
    for (i, &id) in ORDER_ID_TABLE_27.iter().enumerate().take(23) {
        if id == code {
            return match i {
                0 => OrderChainOutcome::NetA,
                1..=6 => OrderChainOutcome::NetB,
                _ => OrderChainOutcome::Swap,
            };
        }
    }
    OrderChainOutcome::NoMatch
}

// ─────────────────────────
// 五、事件克隆体模型（G4⑦）
// ─────────────────────────

/// 引擎事件克隆承载面（[事件+4..+0x1f] 0x1cB 原样拷贝域＋vt 三段覆写
/// [`CLONE_VT_TRIPLE`]＝宿主侧模型注记·0x20B 栈克隆帧不建模）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineEvent {
    /// `[e+4]`（dword 拷一站）。
    pub f4: u32,
    /// `[e+8]`＝事件码（0x40060064 键盘域）。
    pub code: u32,
    /// `[e+0xc]`（dword 拷三站）。
    pub f_c: u32,
    /// `[e+0x10]`＝键值（换算链键值源）。
    pub key_value: u32,
    /// `[e+0x14..+0x20]` movdqu 16B 尾域原样承载。
    pub tail: [u8; 16],
}

/// 事件克隆体字段拷贝（[`FN_CLONE_371760`] 0x1cB 域转录）：vt 三段覆写
/// 由宿主侧模型注记（指针域不冒充）；字段原样拷贝＝`*e`。
pub fn clone_event_fields(e: &EngineEvent) -> EngineEvent {
    *e
}

// ─────────────────────────
// 六、换算分派体门序路由（G1①②③④）
// ─────────────────────────

/// 换算分派体门输入（[`FN_CONVERT_376360`] 头段显式承载；CGameUI 句柄由
/// 宿主供给）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConvertGateInputs {
    /// `[CGameUI+0x1ac]` 互斥/使能域读数（==0→禁用返 0·非零放行）。
    pub mutex_1ac: u32,
    /// 模态门 2 读数（FUN_6f0576f0(2)·尾段双门出判据）。
    pub modal2: u32,
    /// 模态门 1 读数（FUN_6f0576f0(1)·数字臂两路判据＋尾段双门出判据）。
    pub modal1: u32,
    /// `[evt+0x10]` 键值。
    pub key_value: u32,
}

/// 换算分派体臂（头段三门＋两级表＋薄壳臂＋字母域·复用
/// [`super::ctrlgroup::CtrlKeyRoute`] 单源）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConvertArm {
    /// 互斥/使能门败（`[CGameUI+0x1ac]==0`→返 0·整链不触发）。
    MutexBlocked,
    /// 0x112/0x113 直落键态段（[`super::ctrlgroup::KEY_STATE_ENTRY`]·
    /// 模态对→FUN_6f37a570 选择循环）。
    KeyStateModal,
    /// 数字键→控制组命令号（[`super::ctrlgroup::route_ctrl_key`] 单源）。
    DigitGroup { group: u8 },
    /// 尾段 0x300..0x304→add −0x300→薄壳臂 A（[`FN_THIN_34E100`]）。
    Thin100 { sub: u8 },
    /// 尾段 0x307/0x100→薄壳臂 B（[`FN_THIN_34E180`]）。
    Thin180,
    /// 尾段其余键值＝字母域换算主臂（克隆→查读→订单链→子分派）。
    LetterDomain,
}

/// 头段路由（G1② 判序转录）：互斥门→键值顶门 0x113→键态带 0x112→
/// 两级表（[`super::ctrlgroup::route_ctrl_key`] 单源·Digit 臂组号对拍）。
pub fn convert_head_route(g: &ConvertGateInputs) -> Option<ConvertArm> {
    if g.mutex_1ac == 0 {
        return Some(ConvertArm::MutexBlocked);
    }
    match route_ctrl_key(g.key_value) {
        CtrlKeyRoute::KeyState => Some(ConvertArm::KeyStateModal),
        CtrlKeyRoute::Digit { group } => Some(ConvertArm::DigitGroup { group }),
        CtrlKeyRoute::Default => None, // 落尾段＝[`convert_tail_route`]
    }
}

/// 尾段路由（G1③④ 机械序转录）：模态双门出→0x300..0x304 薄壳臂 A→
/// 在局门→0x307/0x100 薄壳臂 B→字母域主臂。
pub fn convert_tail_route(
    modal2: u32,
    modal1: u32,
    in_game_gate: u32,
    key_value: u32,
) -> ConvertArm {
    // 尾段模态双门：modal2≠0 或 modal1≠0→尾出（SITE_MODAL2/1_EXIT_JNE）。
    if modal2 != 0 || modal1 != 0 {
        return ConvertArm::LetterDomain; // 尾出段＝不触发字母域·模型侧归并注记
    }
    // 0x300 系带（SITE_300_BOUND_LOW/HIGH＝[0x300,0x305)）在在局门前。
    if (0x300..0x305).contains(&key_value) {
        return ConvertArm::Thin100 {
            sub: (key_value - 0x300) as u8,
        };
    }
    // 在局门（SITE_IN_GAME_GATE_TAIL）：非零→尾出。
    if in_game_gate != 0 {
        return ConvertArm::LetterDomain; // 尾出段归并注记同上
    }
    // 0x307/0x100 特码（SITE_307_CMP/SITE_100_CMP）→薄壳臂 B。
    if key_value == 0x307 || key_value == 0x100 {
        return ConvertArm::Thin180;
    }
    ConvertArm::LetterDomain
}

// ─────────────────────────
// 七、12 卡槽热键查读模型（G2·复用 hotkey_load 单源）
// ─────────────────────────

/// ability 命中域读数（FUN_6f3986c0/FUN_6f399230 本体＝R603 沿留②③
/// 承原样·读数由宿主显式供给）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbilityCodeRead {
    /// `[ability+8]`（哨兵对拍一路＋位读≠1 支 out1 源）。
    pub field_8: u32,
    /// `[ability+0xc]`（哨兵对拍二路＋位读==1 支 out1 源）。
    pub field_c: u32,
    /// `[ability+0x10]`（位读≠1 支 out2 源）。
    pub field_10: u32,
    /// `[ability+0x14]`（位读==1 支 out2 源）。
    pub field_14: u32,
    /// `[ability+4]`（五支公共 out0 源）。
    pub field_4: u32,
    /// 主码＝FUN_6f3986c0(ability,0) 宿主预读。
    pub primary: u32,
    /// 次路码＝FUN_6f3986c0(ability,1) 宿主预读。
    pub secondary: u32,
    /// 位读＝FUN_6f399230(ability,1) 宿主预读。
    pub bit_read: u32,
}

/// 查读装配支（机械五支·[`SITE_SCAN_ARM_*`] 站序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanArm {
    /// 位读==1（两域非哨兵）：out={+4,+0xc,+0x14,次码}。
    BitSet1,
    /// 位读≠1：out={+4,+8,+0x10,主码}。
    BitClear0,
    /// `[ability+8]==哨兵` ∧ `[ability+0xc]` 非：out={+4,+0xc,+0x14,次码}。
    PrimarySentinel,
    /// `[ability+0xc]==哨兵` ∧ `[ability+8]` 非：out={+4,+8,+0x10,主码}。
    SecondarySentinel,
    /// 双哨兵：零出参写 ret 1（[`SITE_SCAN_ARM_BOTH_SENT`]）。
    BothSentinel,
}

/// 查读出参四写（机械五支·摘要 G2⑤ 概称行域词勘注见模块头）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanOutputs {
    /// out0＝`[ability+4]`（五支公共）。
    pub out0: u32,
    /// out1＝支形二源（+0xc 位读==1/主哨兵支｜+8 位读≠1/次哨兵支）。
    pub out1: u32,
    /// out2＝支形三源（+0x14 位读==1/主哨兵支｜+0x10 位读≠1/次哨兵支）。
    pub out2: u32,
    /// out3＝支形四源（次码｜主码｜双哨兵支零写＝None）。
    pub out3: Option<u32>,
}

/// 出参装配纯函数（G2 机械五支判序转录：主域哨兵→次域哨兵→位读两支；
/// 双哨兵零写）。哨兵对拍两路域＝[ability+8]/[ability+0xc]。
pub fn scan_outputs(r: &AbilityCodeRead, sentinel: u32) -> (ScanOutputs, ScanArm) {
    if r.field_8 == sentinel {
        if r.field_c == sentinel {
            (
                ScanOutputs {
                    out0: r.field_4,
                    out1: 0,
                    out2: 0,
                    out3: None,
                },
                ScanArm::BothSentinel,
            )
        } else {
            (
                ScanOutputs {
                    out0: r.field_4,
                    out1: r.field_c,
                    out2: r.field_14,
                    out3: Some(r.secondary),
                },
                ScanArm::PrimarySentinel,
            )
        }
    } else if r.field_c == sentinel {
        (
            ScanOutputs {
                out0: r.field_4,
                out1: r.field_8,
                out2: r.field_10,
                out3: Some(r.primary),
            },
            ScanArm::SecondarySentinel,
        )
    } else if r.bit_read == 1 {
        (
            ScanOutputs {
                out0: r.field_4,
                out1: r.field_c,
                out2: r.field_14,
                out3: Some(r.secondary),
            },
            ScanArm::BitSet1,
        )
    } else {
        (
            ScanOutputs {
                out0: r.field_4,
                out1: r.field_8,
                out2: r.field_10,
                out3: Some(r.primary),
            },
            ScanArm::BitClear0,
        )
    }
}

/// ability 命中读数表（句柄→宿主预读 [`AbilityCodeRead`]；FUN_6f3986c0/
/// FUN_6f399230 本体不在本件展开＝宿主供给）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AbilityCodeReadMem(pub BTreeMap<u32, AbilityCodeRead>);

/// 查读体 record 模型（双门槛域＋ability 句柄；门槛一 +0x94＝
/// [`REC_GATE_OFF`] 同槽·门槛二 +0x138＝[`REC_GATE_138_OFF`] 本件新钉）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecModelExt {
    /// `[rec+0x94]` 门槛一。
    pub gate_94: u32,
    /// `[rec+0x138]` 门槛二。
    pub gate_138: u32,
    /// `[rec+0x190]` ability 句柄。
    pub ability: u32,
}

/// record 内存表（句柄→[`RecModelExt`]）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecMemExt(pub BTreeMap<u32, RecModelExt>);

/// 12 卡槽热键查读（[`FN_SCAN_39C5B0`] 逐支转录）：[`SLOT_SCAN_ORDER`]
/// 机械扫序→`rec==0`/`[rec+0x94]==0`/`[rec+0x138]==0` 跳过→
/// `[rec+0x190]→[ability+0x5ac]==key` 比对（ability 句柄缺表＝宿主输入
/// 缺失→跳过）→命中返 (rec, 装配)；耗尽 None（引擎 xor eax,eax）。
/// 哨兵值沿 [`SENTINEL_VALUE`]（[0x6fa4a5d8] 机械读数）。
pub fn hotkey_scan_12slots(
    bar: &CommandBarModel,
    cols: &SlotMem,
    records: &RecMemExt,
    abilities: &AbilityMem,
    code_reads: &AbilityCodeReadMem,
    key: u32,
) -> Option<(u32, ScanOutputs, ScanArm)> {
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
            continue; // test eax,eax → je skip
        }
        let m = match records.0.get(&rec) {
            Some(&m) => m,
            None => continue, // 句柄缺表＝宿主输入缺失
        };
        if m.gate_94 == 0 {
            continue; // cmp [eax+0x94],0 → je skip
        }
        if m.gate_138 == 0 {
            continue; // cmp [eax+0x138],0 → je skip
        }
        let ab = match abilities.0.get(&m.ability) {
            Some(&a) => a,
            None => continue, // ability 句柄缺表＝宿主输入缺失
        };
        if ab.hotkey != key {
            continue; // cmp [ecx+0x5ac],ebx → jne next
        }
        let read = match code_reads.0.get(&m.ability) {
            Some(&r) => r,
            None => continue, // 读数缺表＝宿主输入缺失
        };
        let (outputs, arm) = scan_outputs(&read, SENTINEL_VALUE);
        return Some((rec, outputs, arm));
    }
    None
}

// ─────────────────────────
// 八、caller census 常量面（G6 PIN 转录）
// ─────────────────────────

/// 换算分派体 E8 caller 宿主谱（恰 3 站·PIN `census_conv`）。
pub const CONV_CALLERS: [(&str, u32); 3] = [
    ("0x6f3756a0", 0x6f37_57c7), // CSelectMode slot3
    ("0x6f3a1cb0", 0x6f3a_1cf8), // CSignalMode 0x40060064 臂（L156 既档 join）
    ("0x6f3a1f30", 0x6f3a_206d), // CSignal 域邻体（臂归属未裁沿留）
];

/// 查读体 E8 caller 宿主谱（恰 1＝换算体独占·PIN `census_lookup`）。
pub const SCAN_CALLERS: [(&str, u32); 1] = [("0x6f376a29", 0x6f37_6a4d)];

/// 子分派体 E8 caller 宿主谱（恰 6 站·PIN `census_sub`）。
pub const SUB_CALLERS: [(&str, u32); 6] = [
    ("0x6f375500", 0x6f37_5675), // CSelectMode 0x30064 臂
    ("0x6f376243", 0x6f37_62e0), // 回扫宿主（序言缺省如实）
    ("0x6f376a29", 0x6f37_6b60), // 换算体自呼
    ("0x6f377cf0", 0x6f37_7d34), // CSelectMode 0x5006e 臂
    ("0x6f39f3e0", 0x6f39_f4c7), // CDragScroll 0x30064 臂（L156 join）
    ("0x6f3c2b90", 0x6f3c_2c44), // 未归容沿留
];

#[cfg(test)]
mod tests {
    use super::*;

    /// 源值对拍：join 单源域词钉值（与 hotkey_load/ctrlgroup 单源恒等）。
    #[test]
    fn join_offsets_match_single_source() {
        assert_eq!(crate::game_input::hotkey_load::CGAMEUI_BAR_OFF, 0x3c8);
        assert_eq!(crate::game_input::hotkey_load::BAR_SLOTS_HEAD_OFF, 0x154);
        assert_eq!(crate::game_input::hotkey_load::SLOTS_BASE_PLUS, 8);
        assert_eq!(crate::game_input::hotkey_load::REC_GATE_OFF, 0x94);
        assert_eq!(crate::game_input::hotkey_load::REC_ABILITY_OFF, 0x190);
        assert_eq!(crate::game_input::hotkey_load::ABILITY_HOTKEY_OFF, 0x5ac);
        assert_eq!(crate::game_input::hotkey_load::ABILITY_KEY0_OFF, 4);
        assert_eq!(CONVERT_DISPATCH_VA, super::FN_CONVERT_376360.0);
        assert_eq!(
            CONVERT_DISPATCH_VA,
            super::super::selection::FN_GROUP_DEFINE_UI
        );
        // 换算分派体站锚与 ctrlgroup 单源派发站同域（0x6f3763f6..0x6f376409）。
        assert_eq!(
            crate::game_input::ctrlgroup::DISPATCH_SITES,
            [0x6f37_63f6, 0x6f37_63f9, 0x6f37_63fc]
        );
        assert_eq!(
            crate::game_input::ctrlgroup::DISPATCH_MOVCVT_SITES,
            [0x6f37_6402, 0x6f37_6409]
        );
        assert_eq!(crate::game_input::ctrlgroup::BYTE_TABLE_ADDR, 0x6f37_6c20);
        assert_eq!(crate::game_input::ctrlgroup::JUMP_TABLE_ADDR, 0x6f37_6bf0);
        assert_eq!(crate::game_input::ctrlgroup::KEY_STATE_ENTRY, 0x6f37_693f);
        assert_eq!(crate::game_input::ctrlgroup::DEFAULT_ARM, 0x6f37_69b5);
        assert_eq!(crate::game_input::ctrlgroup::DEFAULT_TAIL, 0x6f37_69b8);
    }

    /// 源值对拍：两级表单源守护（ctrlgroup::BYTE_TABLE/JUMP_TABLE 逐项）。
    #[test]
    fn two_level_tables_single_source() {
        let bt = crate::game_input::ctrlgroup::BYTE_TABLE;
        assert_eq!(bt.len(), 56);
        assert_eq!(bt[0], 0);
        assert_eq!(bt[46], 1);
        assert_eq!(bt[55], 10);
        assert_eq!(&bt[1..46], &[11u8; 45]);
        let jt = crate::game_input::ctrlgroup::JUMP_TABLE;
        assert_eq!(jt.len(), 12);
        assert_eq!(jt[0], crate::game_input::ctrlgroup::KEY_STATE_ENTRY);
        assert_eq!(jt[1], 0x6f37_6410);
        assert_eq!(jt[10], 0x6f37_6461);
        assert_eq!(jt[11], crate::game_input::ctrlgroup::DEFAULT_ARM);
    }

    /// 冒烟：子分派表例外值与机械五例外 {0,2,4,30,254} 对拍。
    #[test]
    fn sub_table_exceptions_match() {
        let exc: Vec<usize> = SUB_BYTE_TABLE
            .iter()
            .enumerate()
            .filter(|(_, &v)| v != 2)
            .map(|(i, _)| i)
            .collect();
        assert_eq!(exc, vec![0, 2, 4, 30, 254]);
        assert_eq!(SUB_BYTE_TABLE[254], 0);
        assert_eq!(
            SUB_JUMP_TABLE,
            [SITE_SUB_JTBL_0, SITE_SUB_JTBL_1, SITE_SUB_JTBL_DEF]
        );
    }
}
