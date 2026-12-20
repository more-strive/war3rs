//! 死亡守卫体门序三支站序模型＋+0x40 偏移转发垫（E-0335 增补
//! TAILJUMP-EV R608 消费，2026-12-20 BATTLE-DEATHGRD-W——FUN_6f65c480
//! 0xd019f 守卫 own-body 全 SEQ＋FUN_6f6ba9a0 转发垫＋census 通道封口；
//! **模型层只落守卫体门序站序，死亡链 callee 链不重写**
//! （E-0264 面⑤单源＝[`super::death_process`] 七步既有建模））。
//!
//! # 证据链（E-0335 增补 TAILJUMP-EV，对局台账 R608；零新取证纯消费）
//!
//! - 权威面＝`docs/evidence/e0335.md`「增补（TAILJUMP-EV）」；验收入口＝
//!   `evidence/summaries/e0335-tailjump-ev.txt`（sha256
//!   `38dbb3145202f2555c2e6d543c4b5b5ad09358661ce3dd8b08eda362a99227e1`
//!   3610B 纯 LF）＋探针 `evidence/parsers/probe_e0335_tailjump_ev.py`
//!   （sha256 `a64a013dea1a72f768f1eb89daee2d977dac531eafdc1b7e213bd8b787270344`
//!   27896B——两靶全 SEQ 59 条＋census×2＋RTTI＋宿主 join＋closure×3＋
//!   stub 带断言·45/45 SELF-CHECK ALL PASS 同源承载档）。
//! - 邻接 join（引用不重录）：e0247:186（extent/尾跳既档 join）·e0247:189
//!   （守卫再检体门 join）·e0247:190（体尾序 join）·e0247:247（死亡转移
//!   (1,1) 站 join）·e0247:248（跳转表表基 join）·e0250:679（死亡域置旗
//!   站 join）·e0213:540（250ms 节流撤销站 join）·e0336:191（stub 带
//!   D019F 臂 join）·e0336:193（五货运 vtable 共用成员 join）·e0328:90
//!   （转尸体体语义承）·e0264:51（死亡处理器七步 callee 对 join）；
//!   **R609 AFB0-EV 销案裁定**＝守卫站 0x6f65c4dd 定性 SetLife(0.0) 成立
//!   （值源 *(0x6fbb81d4)=0.0f 零填充双通道＋节点 [esi+0x98] 与 CUnit
//!   vt+0x124 SetLife 槽体 FUN_6f67b310 体内调站容器逐字节同址三重机读）。
//!
//! # 机械/语义转录说明
//!
//! - **全 57 条 SEQ 零改动转录**（[`GUARD_STATIONS`]，文本＝探针机读形）；
//!   门序三支极性逐条对齐 SEQ（①test/jne 早退②test eax/je 放行·非 0
//!   阻死③阻死支双槽 −1 机读序**先 +0x254 后 +0x250**）。
//! - **站序级模型**（任务口径＝守卫体门序站序模型，callee 链不重写）：
//!   [`death_guard_run`] 纯核显式输入承载（守卫再检体返回值/宿主内存不
//!   冒充），只落站序与旗域直接写面（0x100/0x20 置位·阻死支 0x2000 清
//!   ＋缺省对 −1 双写）；各 callee own-body 不转录（closure 三快照只钉
//!   extent/boundary/census——转尸体 0x6f6607d0/死亡链 callee
//!   0x6f3c64c0/守卫再检体 0x6f470310）。
//! - **语义不发明**：守卫三投 0xd0153/0xd0178/0xd0144（[`GUARD_EMISSION_KEYS`]，
//!   经 FUN_6f6747f0）＝守卫体自身引擎消息族，与死亡处理器七步⑦的三键
//!   发射契约 0x80214/0x80235/0x80259（[`DeathEmissionContract`]）**异族
//!   异站不合并**（§4 有意不合并）；+0x254/+0x250 复合缺省对＝EV25 五槽
//!   复合缺省门形 join（域语义沿留不猜）；死亡转移 (1,1) 站 0x6f65c51a＝
//!   [`death_process_with_death_transition`] 文档既记的守卫内站（行为单
//!   源＝`unit_anim::lifecycle` death_transition，本档只站序承载不重写）。
//! - **转发垫双源合流承档**（[`PAD_*`]）：代码通道＝CAbilityHero s340
//!   覆写体尾跳（站 0x6f50a8ec·R607 committed PIN join）＋数据通道＝
//!   CEffectProcedural vtable 0x6f9e81e0 slot13（.rdata 站 0x6f9e8214·
//!   RTTI 机读）同承接 0x6f3c64c0；宿主双子对象偏移各调一次
//!   （+0x44 直调站 0x6f50a8e4＋+0x40 经垫）。
//!
//! # 显式未决/UNPROVEN 边界
//!
//! - E9 站 0x6f49ae4b 宿主归容沿留（16KB 深扫无覆盖 prologue 墙＝R608
//!   沿留①·域窗）；0x6f03afb0 own-body 定性张力已由 R609 销案裁定闭合，
//!   e0213:71「定时器族移除」＝其自站域级读法（异站同构·原文不回改）。
//! - closure 三体 own-body 逐句（R608 沿留③④⑤）承原样：守卫再检体
//!   0x6f470310（e0247 未决⑧）/死亡链 callee 0x6f3c64c0/转尸体体
//!   0x6f6607d0（33 直调＋18 尾跳宿主谱）；CEffectProcedural vtable
//!   0x6f9e81e0 全表归属与 slot13 语义（沿留⑦）承原样。
//! - 0x6f671540/0x6f676670/0x6f6338e0/0x6f633650/0x6f655ee0/0x6f6747f0/
//!   0x6f675070/0x6f03ed90 八 callee own-body 未取证（本档站序承载，
//!   返回值/副作用不冒充）；`pad_forward` 只表偏移加法（+0x40）与零返回
//!   直跳，转发靶 own-body 归死亡链域单源。
//! - 运行期接线（谁触发守卫体/vtable 表驱动派发序）＝模型层不接线。

use super::*;

// ─────────────────────────
// 一、体界身份锚（extent/条数/sha 全 PIN）
// ─────────────────────────

/// 守卫体 own-body：[0x6f65c480,0x6f65c554) 212B/57·boundary=jmp+cc(12)
/// （e0247:186 extent/尾跳既档逐位 join）。
pub const GUARD_BODY_EXT: (u32, u32) = (0x6f65_c480, 0x6f65_c554);
/// 守卫体字节数/条数（PIN g480）。
pub const GUARD_BODY_FACTS: (usize, usize) = (212, 57);
/// 守卫体 boundary 形（尾条 jmp 0x6f6607d0＋尾后 cc 填充 12B）。
pub const GUARD_BODY_BOUNDARY: &str = "jmp+cc(12)";
/// 守卫体 SHA-256（PIN g480.sha）。
pub const GUARD_BODY_SHA: &str = "8fc4b173479e27c8504a14f95a0410105f8711c6a933f7de0cf665db7d34b26e";
/// 守卫体尾跳靶＝转尸体体 0x6f6607d0（ecx=this 直传）。
pub const GUARD_TAILJUMP_TARGET: u32 = 0x6f66_07d0;

/// +0x40 偏移转发垫 own-body：[0x6f6ba9a0,0x6f6ba9a8) 8B/2·
/// boundary=jmp+cc(8)（零既档·R608 新钉）。
pub const PAD_EXT: (u32, u32) = (0x6f6b_a9a0, 0x6f6b_a9a8);
/// 转发垫字节数/条数（PIN t9a0）。
pub const PAD_FACTS: (usize, usize) = (8, 2);
/// 转发垫 boundary 形（尾条直跳＋尾后 cc 填充 8B）。
pub const PAD_BOUNDARY: &str = "jmp+cc(8)";
/// 转发垫 SHA-256（PIN t9a0.sha）。
pub const PAD_SHA: &str = "7cbb1d002c401fcc4c3c2feabe57bf4990a684c1baa534ff143554249556cd51";
/// 垫偏移常量（`add ecx, 0x40`——thiscall ecx 前向加）。
pub const PAD_OFFSET: u32 = 0x40;
/// 垫转发靶＝死亡链 callee 0x6f3c64c0（e0264:51 七步 callee 对成员既档
/// join＝closure 快照 [`DEATH_CHAIN_CALLEE`] 同体）。
pub const PAD_TARGET: u32 = 0x6f3c_64c0;

// ─────────────────────────
// 二、门序三支常量（SEQ 机读）
// ─────────────────────────

/// ①bit8 已死门位（`test [esi+0x5c], 0x100`→jne 早退零调用；位面单源＝
/// `rd::gates::FLAG_DEAD`，此处只记站常量）。
pub const GUARD_DEAD_GATE_SITE: u32 = 0x6f65_c483;
/// 早退臂（pop esi; ret@0x6f65c4b0——零调用退场）。
pub const GUARD_EARLY_EXIT_SITE: u32 = 0x6f65_c4b0;
/// ②守卫再检体调站（`call 0x6f470310`；e0247 L189 join·非 0＝阻死）。
pub const GUARD_RECHECK_SITE: u32 = 0x6f65_c48c;
/// ②放行臂（je 0x6f65c4b2——eax==0 进死亡主路）。
pub const GUARD_PASS_SITE: u32 = 0x6f65_c4b2;
/// 守卫再检体 FUN_6f470310（own-body 逐句＝e0247 未决⑧沿留承原样）。
pub const FN_GUARD_RECHECK: u32 = 0x6f47_0310;
/// 阻死支清位掩码（`and [esi+0x5c], 0xffffdfff`＝清 0x2000 位）。
pub const GUARD_BLOCKED_CLEAR_MASK: u32 = 0xffff_dfff;
/// 阻死支清位目标位（0x2000——域语义沿留不猜）。
pub const GUARD_BLOCKED_BIT: u32 = 0x2000;
/// 阻死支清位站（`and`@0x6f65c495）。
pub const GUARD_BLOCKED_AND_SITE: u32 = 0x6f65_c495;
/// 复合缺省对槽一 +0x254（EV25 五槽复合缺省门形 join——阻死支写 −1）。
pub const GUARD_PAIR_OFF_254: usize = 0x254;
/// 复合缺省对槽二 +0x250（同上——**机读序先 0x254 后 0x250**）。
pub const GUARD_PAIR_OFF_250: usize = 0x250;
/// 缺省对写入值（0xffffffff＝−1）。
pub const GUARD_PAIR_RESET_VALUE: u32 = 0xffff_ffff;
/// 缺省对写站一（`mov [esi+0x254], -1`@0x6f65c49c）。
pub const GUARD_PAIR_SITE_254: u32 = 0x6f65_c49c;
/// 缺省对写站二（`mov [esi+0x250], -1`@0x6f65c4a6）。
pub const GUARD_PAIR_SITE_250: u32 = 0x6f65_c4a6;

/// ③死亡域置旗站（`or [esi+0x5c], 0x100`@0x6f65c4b9——e0250:679 逐位
/// join；位面单源＝`rd::gates::FLAG_DEAD`）。
pub const GUARD_SET_DEAD_SITE: u32 = 0x6f65_c4b9;
/// 第二旗位站（`or [esi+0x5c], 0x20`@0x6f65c4cc；位面单源＝
/// `chain_gates::DEATH_FLAG_0X20`）。
pub const GUARD_SET_FLAG20_SITE: u32 = 0x6f65_c4cc;
/// vt+0xa0(0) 虚调站（`call dword ptr [eax+0xa0]`@0x6f65c4c6·push 0）。
pub const GUARD_VT_A0_SITE: u32 = 0x6f65_c4c6;
/// +0x164 节点调 callee FUN_6f03ed90（站 0x6f65c4d8·lea ecx,[esi+0x164]＋
/// push 1——own-body 未取证）。
pub const FN_NODE164_CALL: u32 = 0x6f03_ed90;
/// +0x164 节点域（`lea ecx, [esi + 0x164]`——own-body 未取证）。
pub const NODE_OFF_164: usize = 0x164;
/// SetLife 站值源全局 0x6fbb81d4（*(…)=0.0f——静态零填充＋CRT thunk
/// 动态初始化写 0 双通道一致＝R609 三重机读①）。
pub const SETLIFE_ZERO_GLOBAL: u32 = 0x6fbb_81d4;
/// SetLife 站节点域 `[this+0x98]`（与 CUnit vt+0x124 SetLife 槽体
/// FUN_6f67b310 体内调站容器逐字节同址＝R609 三重机读②）。
pub const SETLIFE_NODE_OFF: usize = 0x98;
/// SetLife 站（push 0x6fbb81d4@0x6f65c4dd→lea ecx,[esi+0x98]→call
/// FUN_6f03afb0@0x6f65c4e8；callee 同体＝[`chain_va::FN_LIFE_ZERO`] 单源
/// join 不复制；R609 销案裁定＝SetLife(0.0) 定谳）。
pub const GUARD_SETLIFE_SITE: u32 = 0x6f65_c4dd;
/// 250ms 节流撤销站（`call 0x6f33c290`@0x6f65c508——e0213:540 逐位 join；
/// own-body 未取证）。
pub const GUARD_THROTTLE_SITE: u32 = 0x6f65_c508;
/// 死亡转移站（`call 0x6f65ab50`@0x6f65c51a·push 1;push 1——e0247:247
/// (1,1) 逐位 join；行为单源＝`unit_anim::lifecycle` death_transition，
/// [`death_process_with_death_transition`] 文档既记守卫内站）。
pub const GUARD_TRANSITION_SITE: u32 = 0x6f65_c51a;
/// 守卫三投键（引擎 push 序 0xd0153→0xd0178→0xd0144——经 FUN_6f6747f0；
/// **异族不合并**：非死亡处理器七步⑦三键 0x80214/0x80235/0x80259）。
pub const GUARD_EMISSION_KEYS: [u32; 3] = [0xd_0153, 0xd_0178, 0xd_0144];
/// 三投发射垫 callee FUN_6f6747f0（首站 0x6f65c526——own-body 未取证）。
pub const FN_EMISSION_FWD: u32 = 0x6f67_47f0;
/// 尾段调 callee FUN_6f675070（站 0x6f65c547·push 4——own-body 未取证）。
pub const FN_TAIL_ARG4: u32 = 0x6f67_5070;
/// 尾段调实参常量（4）。
pub const TAIL_ARG4: u32 = 4;
/// 主路前置 callee FUN_6f671540（站 0x6f65c4b4——own-body 未取证）。
pub const FN_PRELUDE: u32 = 0x6f67_1540;

// ─────────────────────────
// 三、守卫体全 SEQ 站序表（57 行零改动转录·PIN g480.seq）
// ─────────────────────────

/// 守卫体 own-body 全 SEQ（57 行·站址＋探针机读文本逐条转录）。
pub const GUARD_STATIONS: [(u32, &str); 57] = [
    (0x6f65_c480, "push esi"),
    (0x6f65_c481, "mov esi, ecx"),
    (0x6f65_c483, "test dword ptr [esi + 0x5c], 0x100"),
    (0x6f65_c48a, "jne 0x6f65c4b0"),
    (0x6f65_c48c, "call 0x6f470310"),
    (0x6f65_c491, "test eax, eax"),
    (0x6f65_c493, "je 0x6f65c4b2"),
    (0x6f65_c495, "and dword ptr [esi + 0x5c], 0xffffdfff"),
    (0x6f65_c49c, "mov dword ptr [esi + 0x254], 0xffffffff"),
    (0x6f65_c4a6, "mov dword ptr [esi + 0x250], 0xffffffff"),
    (0x6f65_c4b0, "pop esi"),
    (0x6f65_c4b1, "ret"),
    (0x6f65_c4b2, "mov ecx, esi"),
    (0x6f65_c4b4, "call 0x6f671540"),
    (0x6f65_c4b9, "or dword ptr [esi + 0x5c], 0x100"),
    (0x6f65_c4c0, "mov ecx, esi"),
    (0x6f65_c4c2, "mov eax, dword ptr [esi]"),
    (0x6f65_c4c4, "push 0"),
    (0x6f65_c4c6, "call dword ptr [eax + 0xa0]"),
    (0x6f65_c4cc, "or dword ptr [esi + 0x5c], 0x20"),
    (0x6f65_c4d0, "lea ecx, [esi + 0x164]"),
    (0x6f65_c4d6, "push 1"),
    (0x6f65_c4d8, "call 0x6f03ed90"),
    (0x6f65_c4dd, "push 0x6fbb81d4"),
    (0x6f65_c4e2, "lea ecx, [esi + 0x98]"),
    (0x6f65_c4e8, "call 0x6f03afb0"),
    (0x6f65_c4ed, "mov ecx, esi"),
    (0x6f65_c4ef, "call 0x6f676670"),
    (0x6f65_c4f4, "push -1"),
    (0x6f65_c4f6, "push -1"),
    (0x6f65_c4f8, "mov ecx, esi"),
    (0x6f65_c4fa, "call 0x6f6338e0"),
    (0x6f65_c4ff, "mov ecx, esi"),
    (0x6f65_c501, "call 0x6f633650"),
    (0x6f65_c506, "mov ecx, esi"),
    (0x6f65_c508, "call 0x6f33c290"),
    (0x6f65_c50d, "mov ecx, esi"),
    (0x6f65_c50f, "call 0x6f655ee0"),
    (0x6f65_c514, "push 1"),
    (0x6f65_c516, "push 1"),
    (0x6f65_c518, "mov ecx, esi"),
    (0x6f65_c51a, "call 0x6f65ab50"),
    (0x6f65_c51f, "push 0xd0153"),
    (0x6f65_c524, "mov ecx, esi"),
    (0x6f65_c526, "call 0x6f6747f0"),
    (0x6f65_c52b, "push 0xd0178"),
    (0x6f65_c530, "mov ecx, esi"),
    (0x6f65_c532, "call 0x6f6747f0"),
    (0x6f65_c537, "push 0xd0144"),
    (0x6f65_c53c, "mov ecx, esi"),
    (0x6f65_c53e, "call 0x6f6747f0"),
    (0x6f65_c543, "push 4"),
    (0x6f65_c545, "mov ecx, esi"),
    (0x6f65_c547, "call 0x6f675070"),
    (0x6f65_c54c, "mov ecx, esi"),
    (0x6f65_c54e, "pop esi"),
    (0x6f65_c54f, "jmp 0x6f6607d0"),
];

// ─────────────────────────
// 四、census 通道封口（PIN g480_census/t9a0_census）
// ─────────────────────────

/// 守卫体 census E8 恰 4 站（`{0x6f4e29fa∈FUN_6f4e2900〔e0333:1438 slot41
/// 直调谱成员〕·0x6f57dc50∈FUN_6f57dac0〔e0336:193〕·0x6f5b6b05∈
/// FUN_6f5b6ac0〔e0336:193〕·0x6f672f85∈stub 带 D019F 臂〔e0336:191〕}`）。
pub const GUARD_CENSUS_E8: [u32; 4] = [0x6f4e_29fa, 0x6f57_dc50, 0x6f5b_6b05, 0x6f67_2f85];
/// 守卫体 census E9 恰 2 站（`{0x6f49ae4b〔宿主归容沿留·R608 沿留①〕·
/// 0x6f4e934f∈0x6f4e92d0 CAbilitySacrifice s344 尾跳〔R607 join〕}`）。
pub const GUARD_CENSUS_E9: [u32; 2] = [0x6f49_ae4b, 0x6f4e_934f];
/// 守卫体 .text imm32 通道恰 0（纯代码通道·无函数指针直载）。
pub const GUARD_CENSUS_TEXT_IMM32: usize = 0;
/// 守卫体全文件 dword 通道恰 0（数据通道经 stub 带间接＝跳转表槽值＝stub
/// 地址非守卫本体·e0336:191 join）。
pub const GUARD_CENSUS_FILE_DWORD: usize = 0;

/// stub 带 D019F 臂三站（mov ecx,esi@0x6f672f83→call 0x6f65c480@0x6f672f85
/// →mov eax,1——e0336:191 stub 形逐位 join）。
pub const STUB_ARM_SITES: (u32, u32) = (0x6f67_2f83, 0x6f67_2f85);
/// stub 带全域（e0336:191 join——0x6f672e41..0x6f673050）。
pub const STUB_BAND_SPAN: (u32, u32) = (0x6f67_2e41, 0x6f67_3050);
/// 跳转表数据岛起点（e0247:248 表基 join）。
pub const JUMP_TABLE_ISLAND: u32 = 0x6f67_2fe8;
/// 跳转表首 dword 槽值（＝stub 带内 VA 0x6f672f52·槽值＝stub 地址非本体）。
pub const JUMP_TABLE_FIRST_DWORD: u32 = 0x6f67_2f52;

/// 转发垫 census E8 恰 0。
pub const PAD_CENSUS_E8: usize = 0;
/// 转发垫 census E9 恰 1 站（0x6f50a8ec＝CAbilityHero s340 覆写体尾跳
/// 独占·R607 join）。
pub const PAD_CENSUS_E9: [u32; 1] = [0x6f50_a8ec];
/// 转发垫 .text imm32 通道恰 0。
pub const PAD_CENSUS_TEXT_IMM32: usize = 0;
/// 转发垫全文件 dword 通道恰 1（数据站∈.rdata）。
pub const PAD_CENSUS_FILE_DWORD: usize = 1;
/// 转发垫数据站＝.rdata 0x6f9e8214（vtable 0x6f9e81e0 slot13 槽值）。
pub const PAD_DATA_STATION: u32 = 0x6f9e_8214;
/// 数据通道 vtable VA。
pub const PAD_VTABLE_VA: u32 = 0x6f9e_81e0;
/// vtable 槽号（slot13）。
pub const PAD_VTABLE_SLOT: usize = 13;
/// vtable 槽内偏移（0x34＝13×4）。
pub const PAD_VTABLE_SLOT_OFFSET: usize = 0x34;
/// COL VA（CompleteObjectLocator@0x6faa1ad0）。
pub const PAD_RTTI_COL_VA: u32 = 0x6faa_1ad0;
/// COL signature（0＝x86 32 位）。
pub const PAD_RTTI_SIG: u32 = 0;
/// COL pTD（TypeDescriptor@0x6fb9b7b4）。
pub const PAD_RTTI_PTD: u32 = 0x6fb9_b7b4;
/// COL pCD（ClassDescriptor@0x6faa1ae4）。
pub const PAD_RTTI_PCD: u32 = 0x6faa_1ae4;
/// TD 名字（机读）＝CEffectProcedural 类。
pub const PAD_RTTI_TD_NAME: &str = ".?AVCEffectProcedural@@";

// ─────────────────────────
// 五、宿主通道（R607 committed PIN join）
// ─────────────────────────

/// CAbilityHero s340 +0x340 覆写体：[0x6f50a8b0,0x6f50a8f1) 65B/21。
pub const HERO_S340_BODY_EXT: (u32, u32) = (0x6f50_a8b0, 0x6f50_a8f1);
/// s340 覆写体字节数/条数（PIN host_a8b0）。
pub const HERO_S340_BODY_FACTS: (usize, usize) = (65, 21);
/// s340 覆写体 SHA-256（PIN·R607 committed join）。
pub const HERO_S340_BODY_SHA: &str =
    "86958fe8098063d0bea425518ebc69b4d14124c35ff7690e753309bd579893cc";
/// s340 +0x44 子对象直调站（`lea ecx,[esi+0x44]; call 0x6f3c64c0`）。
pub const HERO_S340_DIRECT_SITE: u32 = 0x6f50_a8e4;
/// s340 尾跳站（`mov ecx,esi; pop esi; jmp 0x6f6ba9a0`——垫 E9 独占）。
pub const HERO_S340_PAD_SITE: u32 = 0x6f50_a8ec;
/// s340 复合缺省对门域（`[esi+0x38]&[esi+0x34] cmp -1`→je 尾段）。
pub const HERO_S340_GATE_FIELDS: (usize, usize) = (0x38, 0x34);

/// CAbilitySacrifice s344 体：[0x6f4e92d0,0x6f4e9354) 132B/44。
pub const SACRIFICE_S344_BODY_EXT: (u32, u32) = (0x6f4e_92d0, 0x6f4e_9354);
/// s344 体字节数/条数（PIN host_92d0）。
pub const SACRIFICE_S344_BODY_FACTS: (usize, usize) = (132, 44);
/// s344 体 SHA-256（PIN·R607 committed join）。
pub const SACRIFICE_S344_BODY_SHA: &str =
    "d3e8c7f7b09772860796c7dc1f4aa1ba9234d40d14d3dd02df061660cd91c239";
/// s344 尾跳站（`jmp 0x6f65c480`@0x6f4e934f——能力执行毕直入守卫，
/// ecx=edi＝记录）。
pub const SACRIFICE_S344_GUARD_SITE: u32 = 0x6f4e_934f;

// ─────────────────────────
// 六、closure 三快照（封口级——只钉 extent/boundary/census 不逐句）
// ─────────────────────────

/// closure 快照钉行（extent/字节数条数/boundary/sha/census 三通道计数）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClosurePin {
    /// own-body extent [start, end)。
    pub ext: (u32, u32),
    /// 字节数/指令条数。
    pub facts: (usize, usize),
    /// boundary 形（探针机读）。
    pub boundary: &'static str,
    /// own-body SHA-256。
    pub sha256: &'static str,
    /// census 三通道计数（E8/E9/全文件 dword）。
    pub census: (usize, usize, usize),
}

/// 转尸体体 0x6f6607d0：[0x6f6607d0,0x6f66089e) 206B/60 ret+cc(2)·
/// E8=33/E9=18/dw=0（守卫体尾跳靶·e0328:90 语义承）。
pub const CORPSE_TAIL_BODY: ClosurePin = ClosurePin {
    ext: (0x6f66_07d0, 0x6f66_089e),
    facts: (206, 60),
    boundary: "ret+cc(2)",
    sha256: "8ec0c2e82b22b7aab3b9f89c60718e85ad80904aa0d8ea816a02c485837d15e4",
    census: (33, 18, 0),
};

/// 死亡链 callee 0x6f3c64c0：[0x6f3c64c0,0x6f3c64e5) 37B/17 ret+cc(11)·
/// E8=30/E9=7/dw=0（e0264:51 七步 callee 对成员·转发垫靶同体）。
pub const DEATH_CHAIN_CALLEE: ClosurePin = ClosurePin {
    ext: (0x6f3c_64c0, 0x6f3c_64e5),
    facts: (37, 17),
    boundary: "ret+cc(11)",
    sha256: "95b2515a0a3550b1bbfa725391f8ffb35c3842105f99006b2d98e7b81b95edde",
    census: (30, 7, 0),
};

/// 守卫再检体 0x6f470310：[0x6f470310,0x6f470398) 136B/58 ret+cc(8)·
/// E8=1/E9=0/dw=0（E8 站＝守卫体 0x6f65c48c 独占·own-body 逐句＝e0247
/// 未决⑧沿留承原样）。
pub const GUARD_RECHECK_BODY: ClosurePin = ClosurePin {
    ext: (0x6f47_0310, 0x6f47_0398),
    facts: (136, 58),
    boundary: "ret+cc(8)",
    sha256: "2a7142cba6cc47a0b59f71f094a9debf6b23f1414199221df703367596517c67",
    census: (1, 0, 0),
};

// ─────────────────────────
// 七、门序行为纯核（显式输入承载）
// ─────────────────────────

/// 守卫门序三支（极性＝SEQ 机读）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardBranch {
    /// ①bit8 已死门命中（`test [esi+0x5c],0x100`→jne 0x6f65c4b0 pop esi;
    /// ret——早退零调用）。
    AlreadyDead,
    /// ②守卫再检体返非 0（`test eax,eax`；jne 侧＝阻死返非 0）→阻死支
    /// {and 清 0x2000＋缺省对双 −1〔先 0x254 后 0x250〕}→pop esi; ret。
    Blocked,
    /// ②守卫再检体返 0（je 0x6f65c4b2 放行）→死亡主路（置旗→vt+0xa0(0)
    /// →or 0x20→SetLife(0.0)→节流撤销→死亡转移 (1,1)→三投→尾段(4)→
    /// 转尸体尾跳）。
    DeathMainPath,
}

/// 守卫体站序 journal 行（站序＝SEQ 机读序；各 callee own-body 不转录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardStep {
    /// 阻死支旗域清位（`and [esi+0x5c],0xffffdfff`——站 0x6f65c495）。
    BlockedFlagCleared,
    /// 阻死支缺省对槽一写 −1（站 0x6f65c49c——**机读序第一**）。
    PairSlot254Reset,
    /// 阻死支缺省对槽二写 −1（站 0x6f65c4a6——机读序第二）。
    PairSlot250Reset,
    /// 主路前置调（`call 0x6f671540`——站 0x6f65c4b4·ecx=this）。
    PreludeCall,
    /// 死亡域置旗（`or 0x100`——站 0x6f65c4b9·e0250:679 join）。
    DeadFlagSet,
    /// vt+0xa0(0) 虚调（站 0x6f65c4c6·push 0）。
    VtA0Call,
    /// 第二旗位置位（`or 0x20`——站 0x6f65c4cc）。
    Flag0x20Set,
    /// +0x164 节点调（站 0x6f65c4d8·lea ecx,[esi+0x164]＋push 1）。
    Node164Call,
    /// SetLife(0.0) 站（站 0x6f65c4dd/0x6f65c4e8——R609 销案裁定；值源
    /// *(0x6fbb81d4)=0.0f·节点 [esi+0x98]）。
    SetLifeStation,
    /// FUN_6f676670(this)（站 0x6f65c4ef）。
    Call6f676670,
    /// FUN_6f6338e0(-1,-1)(this)（站 0x6f65c4fa——双 push -1）。
    Call6f6338e0,
    /// FUN_6f633650(this)（站 0x6f65c501——e0247 L190 CEvent{0x80259} 承）。
    Call6f633650,
    /// 250ms 节流撤销（站 0x6f65c508·e0213:540 join）。
    ThrottleRevoke,
    /// FUN_6f655ee0(this)（站 0x6f65c50f）。
    Call6f655ee0,
    /// 死亡转移 (1,1)（站 0x6f65c51a·e0247:247 join；行为单源＝
    /// `unit_anim::lifecycle` death_transition——本档只站序承载）。
    DeathTransition,
    /// 守卫三投（0xd0153/0xd0178/0xd0144 经 FUN_6f6747f0——站
    /// 0x6f65c51f..0x6f65c53e·引擎 push 序）。
    GuardEmissions,
    /// FUN_6f675070(4)（站 0x6f65c547·push 4）。
    Call6f675070,
    /// 转尸体尾跳（`mov ecx,esi; pop esi; jmp 0x6f6607d0`——ecx=this
    /// 直传·站 0x6f65c54c..0x6f65c54f）。
    TailJumpCorpse,
}

/// 守卫体运行产出（分支＋站序 journal＋旗域影像）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardRun {
    /// 门序分支裁定。
    pub branch: GuardBranch,
    /// 站序 journal（引擎序；早退支＝空）。
    pub steps: Vec<GuardStep>,
    /// 运行后 [this+0x5c] 影像（主路＝入旗|0x100|0x20；阻死支＝入旗&
    /// 0xffffdfff；早退支＝入旗不变——写入面与 [`DEATH_WRITE_FACE_5C`] 的
    /// {0x100,0x20} 子集一致，0x200 腐化就绪位＝死亡处理器七步⑤写面不在
    /// 守卫体）。
    pub flags_5c: u32,
}

/// 守卫体门序纯核（显式输入承载——宿主内存/守卫再检体返回值不冒充）。
///
/// - `flags_5c`：[this+0x5c] 状态旗域（入/出影像）。
/// - `pair_254`/`pair_250`：复合缺省对槽（阻死支写 −1·机读序先 0x254
///   后 0x250）。
/// - `recheck_nonzero`：守卫再检体 FUN_6f470310 返回值显式供给（非 0＝
///   阻死返非 0——e0247 L189 门序）。
///
/// 死亡主路的八 callee（[`FN_PRELUDE`]/vt+0xa0/[`FN_NODE164_CALL`]/
/// FUN_6f03afb0（SetLife 站）/FUN_6f676670/FUN_6f6338e0/FUN_6f633650/
/// FUN_6f33c290/FUN_6f655ee0/FUN_6f65ab50/[`FN_EMISSION_FWD`]/[`FN_TAIL_ARG4`]）
/// 与转尸体体（[`GUARD_TAILJUMP_TARGET`]）own-body 不转录——**callee 链
/// 不重写**（死亡链七步＝[`death_process`] 单源；死亡转移＝
/// [`death_process_with_death_transition`] 通道既有建模）。
pub fn death_guard_run(
    flags_5c: &mut u32,
    pair_254: &mut u32,
    pair_250: &mut u32,
    recheck_nonzero: bool,
) -> GuardRun {
    // ①bit8 已死门（test/jne——早退零调用）。
    if *flags_5c & rd::gates::FLAG_DEAD != 0 {
        return GuardRun {
            branch: GuardBranch::AlreadyDead,
            steps: Vec::new(),
            flags_5c: *flags_5c,
        };
    }
    // ②守卫再检体（test eax/je 放行——非 0＝阻死）。
    if recheck_nonzero {
        // 阻死支：清 0x2000＋缺省对双 −1（机读序先 0x254 后 0x250）。
        *flags_5c &= GUARD_BLOCKED_CLEAR_MASK;
        *pair_254 = GUARD_PAIR_RESET_VALUE;
        *pair_250 = GUARD_PAIR_RESET_VALUE;
        return GuardRun {
            branch: GuardBranch::Blocked,
            steps: vec![
                GuardStep::BlockedFlagCleared,
                GuardStep::PairSlot254Reset,
                GuardStep::PairSlot250Reset,
            ],
            flags_5c: *flags_5c,
        };
    }
    // ③死亡主路（站序＝SEQ 机读序）。
    let mut steps = Vec::with_capacity(15);
    steps.push(GuardStep::PreludeCall);
    *flags_5c |= rd::gates::FLAG_DEAD;
    steps.push(GuardStep::DeadFlagSet);
    steps.push(GuardStep::VtA0Call);
    *flags_5c |= chain_gates::DEATH_FLAG_0X20;
    steps.push(GuardStep::Flag0x20Set);
    steps.push(GuardStep::Node164Call);
    steps.push(GuardStep::SetLifeStation);
    steps.push(GuardStep::Call6f676670);
    steps.push(GuardStep::Call6f6338e0);
    steps.push(GuardStep::Call6f633650);
    steps.push(GuardStep::ThrottleRevoke);
    steps.push(GuardStep::Call6f655ee0);
    steps.push(GuardStep::DeathTransition);
    steps.push(GuardStep::GuardEmissions);
    steps.push(GuardStep::Call6f675070);
    steps.push(GuardStep::TailJumpCorpse);
    GuardRun {
        branch: GuardBranch::DeathMainPath,
        steps,
        flags_5c: *flags_5c,
    }
}

// ─────────────────────────
// 八、+0x40 偏移转发垫（零返回直跳·双源合流）
// ─────────────────────────

/// +0x40 偏移转发垫纯核（`add ecx, 0x40; jmp 0x6f3c64c0`——thiscall ecx
/// 前向加后零返回直跳；转发靶 own-body＝死亡链域单源
/// [`DEATH_CHAIN_CALLEE`]）。
pub fn pad_forward(this: u32) -> u32 {
    this.wrapping_add(PAD_OFFSET)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 模型自洽：全 SEQ 站址升序＋门序站行在表＋尾跳末行（编译期外自检）。
    #[test]
    fn stations_self_check() {
        assert_eq!(GUARD_STATIONS.len(), GUARD_BODY_FACTS.1, "站表行数");
        assert!(
            GUARD_STATIONS.windows(2).all(|w| w[0].0 < w[1].0),
            "站表升序"
        );
        assert_eq!(GUARD_STATIONS.last().unwrap().0, 0x6f65_c54f, "尾跳站址");
        assert_eq!(
            PAD_VTABLE_SLOT_OFFSET,
            PAD_VTABLE_SLOT * std::mem::size_of::<u32>(),
            "slot13×4=0x34"
        );
    }
}
