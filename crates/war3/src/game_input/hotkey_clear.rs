//! 热键清位体＋能力数据应用编排段级站序模型层（E-0335 增补
//! HOTKEYTRIG-EV3 R606 消费，2026-12-20 BATTLE-HOTKEYCLR-W——FUN_6f3a7960
//! 清位复合体门序纯核＋FUN_6f3ab180 真界段 A–J 站序表；**模型层先落**，
//! 670 条逐句行为不落、运行期接线沿留不接线）。
//!
//! # 证据链（E-0335 增补 HOTKEYTRIG-EV3，对局台账 R606；零新取证纯消费）
//!
//! - 权威面＝`docs/evidence/e0335.md`「增补（HOTKEYTRIG-EV3）」；验收入口＝
//!   `evidence/summaries/e0335-hotkeytrig3-ev.txt`（sha256 `8a4610c5…4fb7`
//!   5322B 纯 LF）＋探针 `evidence/parsers/probe_e0335_hotkeytrig3_ev.py`
//!   （sha256 `66e9fdae…03245` 61834B——ab180 真界 670 条＋a7960 219 条全
//!   SEQ PIN＋STATIONS 站表＋census×2 同源承载档）。
//! - 邻接 join（引用不重录）：E-0335 增补 HOTKEYTRIG-EV2（R605——+0x5ac
//!   写方普查 16 站域＋哨兵 [0x6fa4a5d8]=0xd0142）；E-0333 增补
//!   （FUN_6f3a7960 +0x144『置 1』单站跨类注记；FUN_6f3aea90 tooltip 装载
//!   核＝③销案依据，消费单源 `game_hud::resources::command_bar::
//!   PUSH_FACE_AC790`）；E-0005（FUN_6f023e00 偏好懒初始化既档）；e0335
//!   EV2-B4（0x6f3b5810 冷却遮罩驱动链首体）。
//!
//! # 机械/语义转录说明
//!
//! - **真界勘正承档**（缝合假界第三例·R578 勘正 R577/R581 同谱）：R605
//!   提交 extent [0x6f3ab180,0x6f3abb3e) 2494B/695＝walk 于 14B vt 转发
//!   thunk 尾 jmp+cc 截止的**缝合假界**（吞并对齐 nop＋数据岛＋thunk
//!   分立）；本件按 R606 真界 [0x6f3ab180,0x6f3abb0d) 2445B/670 承载
//!   （末条 ret@0x6f3abb0c，GS check FUN_6f771125 站 0x6f3abb04 先行）。
//! - **段级站序级**（任务口径＝只落段级站序不落 670 条逐句行为）：段
//!   A–J 划分＝证据档逐段 callee 序叙事机械转录（48 条首现 callee 全
//!   表＋19 站站表逐站对齐 PIN）；`clear_body` 纯核显式输入承载（宿主
//!   内存/句柄解析/双读结果不冒充），门序极性逐条对齐 SEQ（五门
//!   je/jne→0x6f3a7c1a 退场臂机读）。
//! - **归判承档不发明**：FUN_6f3ab180＝命令卡记录/按钮装配编排体（能力
//!   数据→按钮 UI→热键→冷却→刷新全编排）；FUN_6f3a7960＝清位＋旗写＋
//!   子链环复合体；0x6f347665＝布局/位置结构域（非命令卡记录/非能力
//!   类——R605 16 站跨类噪声定性维持）；段字母 A–J＝证据档原字母，
//!   段 G＝热键写站、段 I＝证据档未命名段（只录 callee 对，语义不猜）。
//!
//! # 显式未决/UNPROVEN 边界
//!
//! - FUN_6f3ab180 **全镜像零静态引用**（caller E8 恰 0＋imm32/dword 全
//!   .text 恰 0）＝进入通道 vt 槽/表驱动候选（R606 沿留①·运行期他机）。
//! - FUN_6f3a7960 逐句深面（旗域语义/子链载荷——R606 沿留②）与段内
//!   callee own-body（R606 沿留③ 12 件）承原样；0x6f3abb30 thunk slot
//!   0x12c/4=75 归属类（R606 沿留④）承原样。
//! - `clear_body` 门序各分支**只表站序与极性**，退场臂/环空臂地址为 SEQ
//!   机读注记（0x6f3a7c1a/0x6f3a7c11），不冒充更高层语义；环内逐条目
//!   处理臂（0x6f6678b0→0x6f3b1c90/0x6f3b1d20→…→清位站）按证据档
//!   「子链环→热键清位站」叙事落**环级一步**，不逐条目展开。
//! - 运行期接线（谁触发编排体/清位体的调用序）＝模型层不接线。

// ─────────────────────────
// 一、体界身份锚（extent/条数/sha 全 PIN）
// ─────────────────────────

/// 清位复合体 own-body：[0x6f3a7960,0x6f3a7c33) 723B/219·boundary=ret+cc(12)。
pub const CLEAR_BODY_EXT: (u32, u32) = (0x6f3a_7960, 0x6f3a_7c33);
/// 清位复合体字节数/条数（PIN b_a7960）。
pub const CLEAR_BODY_FACTS: (usize, usize) = (723, 219);
/// 清位复合体 SHA-256（PIN）。
pub const CLEAR_BODY_SHA: &str = "981d3f5918b922eddf223f8054f29c60e82e72cc1a3b519a5d7c803c2f33b9ff";

/// 编排体**真界**（R606 勘正）：[0x6f3ab180,0x6f3abb0d) 2445B/670·
/// boundary=hard-end（末条 ret@0x6f3abb0c）。
pub const ORCH_BODY_EXT: (u32, u32) = (0x6f3a_b180, 0x6f3a_bb0d);
/// 编排体真界字节数/条数（PIN b_ab180_true）。
pub const ORCH_BODY_FACTS: (usize, usize) = (2445, 670);
/// 编排体真界 SHA-256（PIN）。
pub const ORCH_BODY_SHA: &str = "eb47e3ee967fbd205b51365755ec182c376c17bb244e10db3be0c92ed55f233c";

/// R605 提交**缝合假界**（勘正对照·不回改）：[0x6f3ab180,0x6f3abb3e)
/// 2494B——walk 于 thunk 尾 jmp+cc 截止。
pub const SEWN_R605_EXT: (u32, u32) = (0x6f3a_b180, 0x6f3a_bb3e);
/// 缝合假界字节数（PIN sewn.bytes）。
pub const SEWN_R605_BYTES: usize = 2494;
/// 缝合假界 SHA-256（PIN sewn.sha——勘正对照钉值）。
pub const SEWN_R605_SHA: &str = "32d6687ce1e010f4c5d6144523b2bdba0a274e3fd0b9f85335f75b392f97dd9f";

/// vt 转发 thunk（假界缝合根因·分立定谳）：[0x6f3abb30,0x6f3abb3e) 14B/3
/// 条 {mov ecx,[ecx+0x178]; mov eax,[ecx]; jmp [eax+0x12c]}＝slot
/// 0x12c/4=75（归属类＝R606 沿留④）。
pub const VT_THUNK_ABB30_EXT: (u32, u32) = (0x6f3a_bb30, 0x6f3a_bb3e);

/// ④归判体 0x6f347665：[0x6f347665,0x6f347896) 561B/126·boundary=ret+cc(10)
/// ＝**布局/位置结构域**（esi 场廓 {0x3c×3,0xe4,0x15c,0x5a4×2,0x5a8,
/// 0x5ac×2,0x5b0×2,0x5b4×2,0x5b8×2}＝非命令卡记录/非能力类·业务名不发明）。
pub const NOISE_BODY_347665_EXT: (u32, u32) = (0x6f34_7665, 0x6f34_7896);
/// ④归判体字节数/条数（PIN b_body_347665）。
pub const NOISE_BODY_347665_FACTS: (usize, usize) = (561, 126);
/// ④归判体 SHA-256（PIN）。
pub const NOISE_BODY_347665_SHA: &str =
    "e2e2dc87c418514f28c3e7bfee1a77994f2f764037bd253f67c121934b5b198b";

// ─────────────────────────
// 二、FUN_6f3a7960 清位复合体（门序→旗写→vt 通知→双读→子链环→清位站）
// ─────────────────────────

/// 句柄解析体 FUN_6f037350（门序首站 callee；句柄对 [arg+0xc/0x10] 入参）。
pub const FN_HANDLE_PARSE: u32 = 0x6f03_7350;
/// 双读 callee 一（站 0x6f3a79d4；ecx=arg——SEQ 机读）。
pub const FN_DUAL_C1: u32 = 0x6f65_18d0;
/// 双读 callee 二（站 0x6f3a79e0；ecx=arg——SEQ 机读）。
pub const FN_DUAL_C2: u32 = 0x6f66_dfe0;
/// R605 哨兵全局 [0x6fa4a5d8]=0xd0142（SEQ 环内条目臂 +8/+0xc 双写源——
/// HOTKEYTRIG-EV join）。
pub const SENTINEL_6FA4A5D8: u32 = 0x6fa4_a5d8;

/// 句柄对象 'lga+' 标签域 `[handle+0xc]`（站 0x6f3a798d 比对值；0x2b61676c
/// ＝LE 'lga+'——R529 two-档读法同一 fourCC 注记）。
pub const TAG_FIELD: usize = 0xc;
/// 'lga+' 标签常量（`cmp dword ptr [eax+0xc], 0x2b61676c`）。
pub const LGA_TAG: u32 = 0x2b61_676c;
/// 句柄对 arg 域 {`[arg+0xc]`,`[arg+0x10]`}（FUN_6f037350 入参对）。
pub const HANDLE_PAIR_FIELDS: (usize, usize) = (0xc, 0x10);
/// 句柄对象忙碌域 `[handle+0x20]`（站 0x6f3a799f；==0 才放行）。
pub const BUSY_FIELD: usize = 0x20;
/// this 状态旗域 `[this+0x5c]`（站 0x6f3a79a9；bit 0x100 置位即早退）。
pub const STATE_FIELD: usize = 0x5c;
/// this 状态旗位（0x100）。
pub const STATE_BIT: u32 = 0x100;
/// 旗写域一 `[this+0x144]=1`（站 0x6f3a79bb；e0333:590 +0x144『置 1』
/// 单站跨类注记 join）。
pub const FLAG_FIELD_144: usize = 0x144;
/// 旗写域二 `[this+0x90]=1`（站 0x6f3a79c5）。
pub const FLAG_FIELD_90: usize = 0x90;
/// vt 通知槽偏移（站 0x6f3a79cf `call dword ptr [vt+0x68]`；退场臂同族
/// `[vt+0x64]`＝SEQ 0x6f3a7c28）。
pub const VT_NOTIFY_OFF: usize = 0x68;
/// 子链环计数域 `[this+0x12c]`（==0＝环空→干净退 0x6f3a7c11）。
pub const RING_COUNT_FIELD: usize = 0x12c;
/// 子链环数组基域 `[this+0x130]`（条目 8B 步进 {ptr,obj}——SEQ
/// `[eax+edx]/[eax+edx+4]`·edx=i×8）。
pub const RING_BASE_FIELD: usize = 0x130;
/// 环条目对象→记录域 `[entry+0x190]`（清位站写靶 `mov [eax+0x5ac],-1`
/// 的 eax 载体——SEQ 0x6f3a7b8c）。
pub const REC_FIELD_190: usize = 0x190;
/// 记录热键域 +0x5ac（== 环条目记录热键域；R605 +0x5ac 写方域 join）。
pub const REC_HOTKEY_OFF: usize = 0x5ac;
/// 清位站写入值（0xffffffff＝-1）。
pub const CLEAR_VALUE: u32 = 0xffff_ffff;

/// 清位站（站 0x6f3a7ba0 `mov dword ptr [eax+0x5ac], 0xffffffff`；**caller
/// E8 恰 1＝0x6f3ab2a1∈FUN_6f3ab180 独占**——①②互为专属单元）。
pub const SITE_CLEAR_WRITE: u32 = 0x6f3a_7ba0;
/// 门序站：句柄解析调（站 0x6f3a797e `call 0x6f037350`）。
pub const SITE_HANDLE_CALL: u32 = 0x6f3a_797e;
/// 门序站：'lga+' 门（站 0x6f3a798d `cmp dword ptr [eax+0xc], 0x2b61676c`）。
pub const SITE_LGA_CMP: u32 = 0x6f3a_798d;
/// 门序站：忙碌门（站 0x6f3a799f `cmp dword ptr [ecx+0x20], 0`）。
pub const SITE_BUSY_GATE: u32 = 0x6f3a_799f;
/// 门序站：状态旗门（站 0x6f3a79a9 `test dword ptr [edi+0x5c], 0x100`）。
pub const SITE_STATE_GATE: u32 = 0x6f3a_79a9;
/// 旗写站一（站 0x6f3a79bb `mov dword ptr [esi+0x144], 1`）。
pub const SITE_FLAG_144: u32 = 0x6f3a_79bb;
/// 旗写站二（站 0x6f3a79c5 `mov dword ptr [esi+0x90], 1`）。
pub const SITE_FLAG_90: u32 = 0x6f3a_79c5;
/// vt 通知站（站 0x6f3a79cf `call dword ptr [eax+0x68]`）。
pub const SITE_VT68_NOTIFY: u32 = 0x6f3a_79cf;
/// 双读站一（站 0x6f3a79d4 `call 0x6f6518d0`）。
pub const SITE_DUAL_C1: u32 = 0x6f3a_79d4;
/// 双读站二（站 0x6f3a79e0 `call 0x6f66dfe0`）。
pub const SITE_DUAL_C2: u32 = 0x6f3a_79e0;
/// 门败退场臂（SEQ 五门 je/jne 汇合点 0x6f3a7c1a：`[esi+0x90]=0`→
/// `call [vt+0x64]`→ret 4——机读注记，语义不猜）。
pub const SITE_GATE_FAIL_EXIT: u32 = 0x6f3a_7c1a;
/// caller 站（唯一 E8 caller＝编排体内 0x6f3ab2a1）。
pub const CLEAR_CALLER_SITE: u32 = 0x6f3a_b2a1;
/// caller 宿主（FUN_6f3ab180——caller census {0x6f3ab180:[0x6f3ab2a1]}/n=1）。
pub const CLEAR_CALLER_HOST: u32 = 0x6f3a_b180;

/// 清位复合体步（PIN a7960 STATIONS 站序＋SEQ 门极性；显式输入承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClearStep {
    /// arg 为空（`test edi,edi` je 0x6f3a7c1a）。
    ArgNull,
    /// 句柄解析调（站 0x6f3a797e）。
    HandleResolve,
    /// 解析为空（`test eax,eax` je 0x6f3a7c1a）。
    HandleNull,
    /// 'lga+' 门不中（站 0x6f3a798d cmove 零→je 0x6f3a7c1a）。
    TagMismatch,
    /// 忙碌门拦（站 0x6f3a799f `[ecx+0x20]`≠0 jne 0x6f3a7c1a）。
    Busy,
    /// 状态旗拦（站 0x6f3a79a9 `[edi+0x5c]&0x100`≠0 jne 0x6f3a7c1a）。
    StateBusy,
    /// 门败退场臂（SEQ 0x6f3a7c1a：`[esi+0x90]=0`＋`call [vt+0x64]`）。
    GateFailExit,
    /// 旗写双站（0x6f3a79bb `[esi+0x144]=1`／0x6f3a79c5 `[esi+0x90]=1`）。
    FlagsSet,
    /// vt 通知（站 0x6f3a79cf `call [vt+0x68]`）。
    VtNotify,
    /// 双读（站 0x6f3a79d4/0x6f3a79e0；c1/c2＝显式输入回显）。
    DualRead { c1: u32, c2: u32 },
    /// 子链环走查一步（计数域 0x12c／数组基 0x130／8B 条目——`count`＝
    /// 显式输入；环空即干净退 0x6f3a7c11 不落清位）。
    RingWalk { count: u32 },
    /// 热键清位站（0x6f3a7ba0 `[record+0x5ac]=-1`；record＝
    /// `[entry+0x190]` 载体）。
    HotkeyClear,
}

/// 清位复合体纯核（FUN_6f3a7960 门序静态转录；宿主读数显式承载不冒充）。
///
/// `arg`=句柄对对象（None＝空指针读数）；`handle_tag`/`busy`＝句柄对象
/// +0xc/+0x20 读数；`state`＝this+0x5c 读数；`c1`/`c2`＝双读结果；
/// `ring_count`＝`[this+0x12c]` 读数。门序极性逐条对齐 SEQ
/// （test/cmp→je/jne 0x6f3a7c1a）；五门任一不中即 `[GateFailExit]` 收尾。
pub fn clear_body(
    arg: Option<u32>,
    handle_tag: u32,
    busy: u32,
    state: u32,
    c1: u32,
    c2: u32,
    ring_count: u32,
) -> Vec<ClearStep> {
    let arg = match arg {
        None => return vec![ClearStep::ArgNull, ClearStep::GateFailExit],
        Some(a) => a,
    };
    let mut out = vec![ClearStep::HandleResolve];
    if arg == 0 {
        out.push(ClearStep::HandleNull);
        out.push(ClearStep::GateFailExit);
        return out;
    }
    if handle_tag != LGA_TAG {
        out.push(ClearStep::TagMismatch);
        out.push(ClearStep::GateFailExit);
        return out;
    }
    if busy != 0 {
        out.push(ClearStep::Busy);
        out.push(ClearStep::GateFailExit);
        return out;
    }
    if state & STATE_BIT != 0 {
        out.push(ClearStep::StateBusy);
        out.push(ClearStep::GateFailExit);
        return out;
    }
    out.push(ClearStep::FlagsSet);
    out.push(ClearStep::VtNotify);
    out.push(ClearStep::DualRead { c1, c2 });
    out.push(ClearStep::RingWalk { count: ring_count });
    if ring_count != 0 {
        out.push(ClearStep::HotkeyClear);
    }
    out
}

// ─────────────────────────
// 三、FUN_6f3ab180 编排体（真界段 A–J 站序表＋caller census）
// ─────────────────────────

/// GS check 体 FUN_6f771125（真界勘正行既档词：站 0x6f3abb04 先行——
/// 栈 cookie 检查，末条 ret@0x6f3abb0c 前置）。
pub const FN_GS_CHECK: u32 = 0x6f77_1125;

/// 编排体内 FUN_6f3a7960 清位调站（段 A 末臂——caller census 唯一站）。
pub const SITE_ORCH_CLEAR_CALL: u32 = 0x6f3a_b2a1;
/// 段 B CGameUI getter 站（`call 0x6f34f3a0`＝0x6f3ab332）。
pub const SITE_ORCH_GAMEUI_CALL: u32 = 0x6f3a_b332;
/// 段 C 键串族站（`call 0x6f324ad0`＝0x6f3ab420）。
pub const SITE_ORCH_KEYSTR_CALL: u32 = 0x6f3a_b420;
/// 段 D 偏好懒初始化站（`call 0x6f023e00`＝0x6f3ab575；E-0005 join）。
pub const SITE_ORCH_PREFS_INIT: u32 = 0x6f3a_b575;
/// 段 D 偏好读取器站（`call 0x6f023ed0`＝0x6f3ab585）。
pub const SITE_ORCH_PREFS_READ: u32 = 0x6f3a_b585;
/// 段 G 热键写站（`mov dword ptr [eax+0x5ac], ecx`＝0x6f3ab81b；R605
/// +0x5ac 写方域值写站 join）。
pub const SITE_ORCH_WRITE_5AC: u32 = 0x6f3a_b81b;
/// 段 H 按钮 UI 装载族四站（`0x6f3b45b0/0x6f3b45f0/0x6f3aec60/0x6f3aeca0`
/// ＝FUN_6f3ac790 caller 家族四件·R605⑤ 既档 join）。
pub const SITE_ORCH_BTN_CALLS: [u32; 4] = [0x6f3a_b84f, 0x6f3a_b888, 0x6f3a_b8cc, 0x6f3a_b907];
/// 段 J 刷新壳站（`call 0x6f358b10`＝0x6f3ab96e；census1/R605 引用站）。
pub const SITE_ORCH_REFRESH_CALL: u32 = 0x6f3a_b96e;
/// 段 J 冷却遮罩驱动链首体站（`call 0x6f3b5810`＝0x6f3ab9be；EV2-B4 join）。
pub const SITE_ORCH_COOLDOWN_CALL: u32 = 0x6f3a_b9be;
/// 段 J 记录解绑清帧站（`call 0x6f3925a0`＝0x6f3ab9e8）。
pub const SITE_ORCH_UNBIND_CALL: u32 = 0x6f3a_b9e8;
/// 段 J 选择应用站（`call 0x6f356e50`＝0x6f3abad9）。
pub const SITE_ORCH_APPLY_CALL: u32 = 0x6f3a_bad9;
/// GS check 站（`call 0x6f771125`＝0x6f3abb04——段 J 后、末条 ret 前）。
pub const SITE_ORCH_GS_CALL: u32 = 0x6f3a_bb04;
/// 末条 ret（0x6f3abb0c——真界 hard-end 终点）。
pub const SITE_ORCH_TAIL_RET: u32 = 0x6f3a_bb0c;

/// 编排体段字母（证据档原字母 A–J 承档；G＝热键写站段零 callee；
/// GsCheck＝段 J 后 GS check「既档词」非新段）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentKind {
    /// 段 A：门＋能力域读＋清位调（0x6f037350 句柄解析→0x6f6518d0/
    /// 0x6f66e700→0x6f30e9a0 门→0x6f3f82c0/0x6f46f440/0x6f3f8140/
    /// 0x6f3f9370 能力域读→**FUN_6f3a7960 站 0x6f3ab2a1**→0x6f66dfe0/
    /// 0x6f652900）。
    SegmentA,
    /// 段 B：CGameUI getter（0x6f34f3a0 站 0x6f3ab332→0x6f6678b0→
    /// 0x6f3b1c90/0x6f3b1d20 tooltip 邻域→0x6f38f370〔其内 +0x5ac 清 0
    /// 站 0x6f38f410＝R605 16 站清零域成员〕）。
    SegmentB,
    /// 段 C：键串（0x6f0bb8d0→FUN_6f324ad0 站 0x6f3ab420→0x6f336d50→
    /// 0x6f0bfa30×2/0x6f0bb4e0/0x6f3af030×2/0x6f326ae0）。
    SegmentC,
    /// 段 D：偏好（FUN_6f023e00 懒初始化站 0x6f3ab575 E-0005 join＋
    /// FUN_6f023ed0 读取器站 0x6f3ab585→0x6f326ba0/0x6f3270a0）。
    SegmentD,
    /// 段 E：帧创建＋Storm 序（0x6f63cb00/0x6f63cb60→0x6f090b00→
    /// 0x6f1205d4/0x6f120634）。
    SegmentE,
    /// 段 F：0x6f63a8a0→0x6f37d800→0x6f052f30（证据档未命名段·只录对）。
    SegmentF,
    /// 段 G：热键写站 0x6f3ab81b `mov [eax+0x5ac],ecx`（零 callee 段）。
    SegmentG,
    /// 段 H：按钮 UI 装载族（0x6f3b45b0/0x6f3b45f0/0x6f3aec60/0x6f3aeca0
    /// ＝FUN_6f3ac790 caller 家族四件）。
    SegmentH,
    /// 段 I：0x6f63ab40/0x6f63ac50（证据档未命名段·只录对）。
    SegmentI,
    /// 段 J：收尾（0x6f358b10 刷新壳站 0x6f3ab96e＋0x6f359d60＋0x6f3b5810
    /// 冷却遮罩驱动链首体站 0x6f3ab9be＋0x6f3925a0 记录解绑清帧＋
    /// 0x6f350bb0＋0x6f356e50 选择应用）。
    SegmentJ,
    /// 段 J 后 GS check（`call FUN_6f771125` 站 0x6f3abb04——真界勘正行
    /// 既档词「GS check」，非证据档字母段）。
    GsCheck,
}

/// 段 A–J 首现 callee 全表（PIN ab180_callees 48 行零改动转录；行序＝
/// 站址升序＝段序）。段 G＝热键写站零 callee；GS check 单列。
pub const SEGMENT_CALLEES: [(u32, u32, SegmentKind); 48] = [
    // 段 A（11）
    (0x6f3a_b1d0, 0x6f03_7350, SegmentKind::SegmentA),
    (0x6f3a_b21b, 0x6f65_18d0, SegmentKind::SegmentA),
    (0x6f3a_b228, 0x6f66_e700, SegmentKind::SegmentA),
    (0x6f3a_b231, 0x6f30_e9a0, SegmentKind::SegmentA),
    (0x6f3a_b24f, 0x6f3f_82c0, SegmentKind::SegmentA),
    (0x6f3a_b257, 0x6f46_f440, SegmentKind::SegmentA),
    (0x6f3a_b271, 0x6f3f_8140, SegmentKind::SegmentA),
    (0x6f3a_b295, 0x6f3f_9370, SegmentKind::SegmentA),
    (0x6f3a_b2a1, 0x6f3a_7960, SegmentKind::SegmentA),
    (0x6f3a_b2d1, 0x6f66_dfe0, SegmentKind::SegmentA),
    (0x6f3a_b2ef, 0x6f65_2900, SegmentKind::SegmentA),
    // 段 B（5）
    (0x6f3a_b332, 0x6f34_f3a0, SegmentKind::SegmentB),
    (0x6f3a_b399, 0x6f66_78b0, SegmentKind::SegmentB),
    (0x6f3a_b3b7, 0x6f3b_1c90, SegmentKind::SegmentB),
    (0x6f3a_b3cc, 0x6f3b_1d20, SegmentKind::SegmentB),
    (0x6f3a_b3fc, 0x6f38_f370, SegmentKind::SegmentB),
    // 段 C（7）
    (0x6f3a_b410, 0x6f0b_b8d0, SegmentKind::SegmentC),
    (0x6f3a_b420, 0x6f32_4ad0, SegmentKind::SegmentC),
    (0x6f3a_b429, 0x6f33_6d50, SegmentKind::SegmentC),
    (0x6f3a_b465, 0x6f0b_fa30, SegmentKind::SegmentC),
    (0x6f3a_b4b2, 0x6f0b_b4e0, SegmentKind::SegmentC),
    (0x6f3a_b4f3, 0x6f3a_f030, SegmentKind::SegmentC),
    (0x6f3a_b51b, 0x6f32_6ae0, SegmentKind::SegmentC),
    // 段 D（4）
    (0x6f3a_b575, 0x6f02_3e00, SegmentKind::SegmentD),
    (0x6f3a_b585, 0x6f02_3ed0, SegmentKind::SegmentD),
    (0x6f3a_b58e, 0x6f32_6ba0, SegmentKind::SegmentD),
    (0x6f3a_b5a8, 0x6f32_70a0, SegmentKind::SegmentD),
    // 段 E（5）
    (0x6f3a_b5e5, 0x6f63_cb00, SegmentKind::SegmentE),
    (0x6f3a_b5f6, 0x6f63_cb60, SegmentKind::SegmentE),
    (0x6f3a_b615, 0x6f09_0b00, SegmentKind::SegmentE),
    (0x6f3a_b696, 0x6f12_05d4, SegmentKind::SegmentE),
    (0x6f3a_b747, 0x6f12_0634, SegmentKind::SegmentE),
    // 段 F（3）
    (0x6f3a_b7b2, 0x6f63_a8a0, SegmentKind::SegmentF),
    (0x6f3a_b7c0, 0x6f37_d800, SegmentKind::SegmentF),
    (0x6f3a_b7ef, 0x6f05_2f30, SegmentKind::SegmentF),
    // 段 G（0——热键写站见 SITE_ORCH_WRITE_5AC）
    // 段 H（4）
    (0x6f3a_b84f, 0x6f3b_45b0, SegmentKind::SegmentH),
    (0x6f3a_b888, 0x6f3b_45f0, SegmentKind::SegmentH),
    (0x6f3a_b8cc, 0x6f3a_ec60, SegmentKind::SegmentH),
    (0x6f3a_b907, 0x6f3a_eca0, SegmentKind::SegmentH),
    // 段 I（2）
    (0x6f3a_b914, 0x6f63_ab40, SegmentKind::SegmentI),
    (0x6f3a_b92a, 0x6f63_ac50, SegmentKind::SegmentI),
    // 段 J（6）
    (0x6f3a_b96e, 0x6f35_8b10, SegmentKind::SegmentJ),
    (0x6f3a_b981, 0x6f35_9d60, SegmentKind::SegmentJ),
    (0x6f3a_b9be, 0x6f3b_5810, SegmentKind::SegmentJ),
    (0x6f3a_b9e8, 0x6f39_25a0, SegmentKind::SegmentJ),
    (0x6f3a_ba03, 0x6f35_0bb0, SegmentKind::SegmentJ),
    (0x6f3a_bad9, 0x6f35_6e50, SegmentKind::SegmentJ),
    // 段 J 后 GS check（1）
    (0x6f3a_bb04, 0x6f77_1125, SegmentKind::GsCheck),
];

/// 编排体 PIN 站表（PIN STATIONS ab180_true 19 行零改动转录：站址＋
/// objdump 形指令文本）。
pub const ORCH_STATIONS: [(u32, &str); 19] = [
    (0x6f3a_b1d0, "call 0x6f037350"),
    (0x6f3a_b2a1, "call 0x6f3a7960"),
    (0x6f3a_b332, "call 0x6f34f3a0"),
    (0x6f3a_b420, "call 0x6f324ad0"),
    (0x6f3a_b575, "call 0x6f023e00"),
    (0x6f3a_b585, "call 0x6f023ed0"),
    (0x6f3a_b696, "call 0x6f1205d4"),
    (0x6f3a_b747, "call 0x6f120634"),
    (0x6f3a_b81b, "mov dword ptr [eax + 0x5ac], ecx"),
    (0x6f3a_b84f, "call 0x6f3b45b0"),
    (0x6f3a_b888, "call 0x6f3b45f0"),
    (0x6f3a_b8cc, "call 0x6f3aec60"),
    (0x6f3a_b907, "call 0x6f3aeca0"),
    (0x6f3a_b96e, "call 0x6f358b10"),
    (0x6f3a_b9be, "call 0x6f3b5810"),
    (0x6f3a_b9e8, "call 0x6f3925a0"),
    (0x6f3a_bad9, "call 0x6f356e50"),
    (0x6f3a_bb04, "call 0x6f771125"),
    (0x6f3a_bb0c, "ret"),
];

/// 清位复合体 PIN 站表（PIN STATIONS a7960 10 行零改动转录）。
pub const CLEAR_STATIONS: [(u32, &str); 10] = [
    (0x6f3a_797e, "call 0x6f037350"),
    (0x6f3a_798d, "cmp dword ptr [eax + 0xc], 0x2b61676c"),
    (0x6f3a_799f, "cmp dword ptr [ecx + 0x20], 0"),
    (0x6f3a_79a9, "test dword ptr [edi + 0x5c], 0x100"),
    (0x6f3a_79bb, "mov dword ptr [esi + 0x144], 1"),
    (0x6f3a_79c5, "mov dword ptr [esi + 0x90], 1"),
    (0x6f3a_79cf, "call dword ptr [eax + 0x68]"),
    (0x6f3a_79d4, "call 0x6f6518d0"),
    (0x6f3a_79e0, "call 0x6f66dfe0"),
    (0x6f3a_7ba0, "mov dword ptr [eax + 0x5ac], 0xffffffff"),
];

/// caller census（PIN）：编排体 E8 恰 **0**＝全镜像零静态引用（进入通道
/// vt 槽/表驱动候选·沿留）；清位复合体 E8 恰 **1**＝
/// {0x6f3ab180:[0x6f3ab2a1]}（①②互为专属单元）。
pub const CALLER_CENSUS: (&'static [(u32, &'static [u32])], usize) =
    (&[(CLEAR_CALLER_HOST, &[CLEAR_CALLER_SITE])], 1);
