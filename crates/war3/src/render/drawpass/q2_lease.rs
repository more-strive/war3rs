//! E-0291 消费刀（R246·RENDER-LEASETASK-W·2026-12-20）：q2 租约任务域产品模型纯层
//! （`lease_exec_big` 七臂提交执行＋`owner_pre` 分态清理＋`task_lookup` 链走查）的
//! **消费端形状**（纯数据零 wgpu·运行期接线不落）。
//!
//! 证据契约（四段式）：
//! ① 定位：`0x6f7af0a0`（GS cookie 提交执行体·edi=[ebp+8] 任务记录·esi=this）七臂
//!    提交执行；`0x6f7b8390` `owner_pre`（0x3e4 锁域保护分态清理体）；`0x6f7b87e0`
//!    `task_lookup`（全局租约 ctx 0x6fbef820 任务链走查体）。「租约任务域」＝轨道
//!    称谓（Q2LEASE-EV 世系沿用）；对象业务名除 R243 承档 Storm!#403 tag
//!    `.?AUFileRequestUser@BattleNetChat@BattleNet@@` 域身份外**不发明**，一律地址锚。
//! ② 证据锚：`docs/evidence/e0291.md` 取证注记十五（R244·三主体 own-body 全 SEQ＋
//!    lock 二层＋subobj ctor＋锁域辅助面形状登记＋elem_dtor 复读互证＋drain 裁定）＋
//!    取证注记十四（R243·ctx 三槽首 0x6fbef824 既档 join＋栈属主 0x6f7adef0 pend>0
//!    支）＋取证注记十三（R241·租约元素三字段布局·`q2_farm` 已消费落码）＋**取证
//!    注记十七（R245·班中落库·本窗承档面）＝七臂 callee 六体 own-body＋三上游宿主
//!    （abd5c 伪宿主勘正→真身 0x6f7abce0）＋CAS 慢原子＋表布局＋owner_pre 六 callee
//!    〔契约源 `evidence/parsers/probe_render_q2lease_ev2.py` 245/245·sha256
//!    `a702d7d0…d94bad`〕**；**契约源
//!    ＝在档探针 PIN 表** `evidence/parsers/probe_render_q2lease_ev.py`（73/73
//!    SELF-CHECK ALL PASS·sha256 `43bf57df…149f4`）；验收入口＝摘要
//!    `evidence/summaries/render-q2lease-ev.txt`（双跑同哈希 sha256 `9000cd23…49ea`）；
//!    本窗 recon＝`.local/render-leasetask-w-r246/recon_pin.py`（全 jcc/jmp 靶图·站号
//!    vs VA 口径逐键机读）＋`vec_ref.py`（独立 python 位级参考实现·语义向量期望值
//!    产出·与 Rust 模型零共享代码）；锁域辅助表 sha＝PIN['aux'] 机械产出；cookie
//!    ／DwordMem／SparseDwords 复用 [`super::q2_farm`] 单源。
//! ③ 机械/语义转录：
//!    - 类型特判链：`[edi+0x14]` sub 7 三连 dec——t==7→ebx=0x35；t==8→ebx=0x33；
//!      t==9→ebx=1；默认 ebx=0x2d；**sete cl 的条件＝cmp ebx,1（汇合后重比较，
//!      站 76/79）＝cl=(ebx==1) ⟺ t==9**（[`type_dispatch`]）。
//!    - 七码门（站 82/87/90）：`add eax,0x7fffffff; cmp eax,6; ja`——**合法域机读＝
//!      `(code+0x7fffffff) mod 2^32 ≤ 6`（int32 解释 [-0x7fffffff,-0x7ffffff9]）**，
//!      臂号＝该余值（[`arm_of`]）；越界码 ja 直落公共收尾段（靶＝臂2 同靶 rel 706）。
//!      注记十五①「值域 [1,7]」为叙述简写（历史节不回改）——code=1..7 机读全部出界。
//!    - 七臂计划（[`lease_exec_plan`]）：臂划分＝跳表 `[eax*4+0x6f7af398]` 七靶
//!      {rel 103/523/706/546/443/473/653}；**公共收尾段 rel 706..755＝EnterCS→push
//!      任务记录→注册 0x6f7b8880(this=0x6fbef898)→LeaveCS→GS 检查→ret 4**，全部臂
//!      尾 jmp 0x6f7af362（706）汇合于此；臂2(type3) 跳表直落＝臂内空走公共收尾
//!      （注记①「空支直退」机读精化＝非空转直退·历史节不回改）；臂0(type1) cl 门
//!      {cl==0→共享锁段 rel 395..438｜cl!=0(t==9)→三 memset 0x103＋'game' 0x67616d65
//!      ＋格式化链 0x6f153f50/fb0/f70＋0x6f155f60→==1 支回调 0x6f7ba260·≠1 支 ebx
//!      细化 cmove 0x35/0x11→共享锁段}；共享锁段＝EnterCS→[esi+0x414] 门→
//!      `[esi+0x400]=ebx` 写码→0x6f1645b0→LeaveCS；臂1(type2) 三参 0x6f7b7590；
//!      臂3(type4) 位门选参＋0x6f7b7410 六参→EnterCS→[esi+0x620] 门→0x6f7bc660/
//!      0x6f7b9e80→LeaveCS；臂4(type5) cl 门＋[edi+0x2a4] 域门 {==0→续走臂5 入口
//!      rel 473｜≠0→0x6f156530}；臂5(type6) cl 门＋0x6f156110→==1 支回调
//!      0x6f7ba610；臂6(type7) 位门＋0x6f7b7410→直落公共收尾。
//!    - owner_pre 分态清理（[`owner_pre_plan`]）：[esi+0x418] 门→task_lookup＋清零；
//!      [esi+0x3fc] 状态码 cmp 链五站——==0→域门 [esi+0x630] 支；∈[2,4]→0x6f7b72f0
//!      （push 七参 {6×0＋[esi+0x400]}·**jmp@91 跳过 [esi+0x328]→0x6f7b73e0 段直落
//!      push 0→0x6f7b0310**——注记②「公共尾」机读精化·历史节不回改）；∈[7,8]→
//!      0x6f7b78e0(0xc,0)；==0xb→0x6f7b73b0(0xc)；余→直落；共享尾＝[esi+0x328]→
//!      0x6f7b73e0→push 0→0x6f7b0310→域门→对象门（[esi+0x414]≠0→0x6f1645b0＋
//!      0x6f1645f0＋清零）→LeaveCS→返 0。
//!    - task_lookup 链走查（[`task_lookup_walk`]）：入口 0x6f152ac0 原子门（计数 −1
//!      非零 busy 返 0）→esi=ctx+4（0x6fbef824·兼 vt 槽）→lock_enter(ctx+0x20·idx 1)
//!      →[ctx+4+0x34] 链头（test/jle 有符号 ≤0 即空）→链环 {[node+0xc]==key·
//!      next=[node+8]·jg 回边}→命中门 [node+0x10]==0→0x6f7bbe70 注销→lock_exit→
//!      vt[0](ctx+4, node) 虚回调→返 1；node 布局 {+8 next·+0xc key·+0x10 gate}。
//! ④ 显式未决（UNPROVEN·不落码猜测；U1–U4 落码时点为 R244 未决，班中 R245 注记十七
//!    已闭合 own-body＝身份/形状承档进 [`R245_CALLEE_BODIES`]，本模块计划步承载不变，
//!    深层语义归后续消费刀）：
//!    U1 七臂 callee 六体（0x6f155f60 CheckRevision 体/0x6f7ba260/0x6f7ba610/
//!       0x6f7b8880/0x6f156110/0x6f7b7410·R245① 闭合）与 owner_pre 分态清理六 callee
//!       （0x6f7b72f0 六参串拷贝分发体/0x6f7b78e0/0x6f7b73b0/0x6f7b73e0/0x6f7b7ae0/
//!       0x6f7b0310·R245⑤ 闭合）→own-body 已在档·体内深层语义未消费＝计划步整步
//!       承载；
//!    U2 三上游宿主（R245② 闭合＋**0x6f7abd5c 伪宿主勘正成立**＝该址系 arm3 尾跳
//!       `e9 cc000000` 的 rel32 操作数场址·真宿主 0x6f7abce0 393B/122 prev_cc＋
//!       558bec 坐实·caller 宿主锚已随勘正更新）→caller 锚＋真宿主身份承载；
//!    U3 CAS 慢原子 0x6f157a20/0x6f157b00＋修复原语（R245③ 闭合）→lock 二层只作
//!       形状登记，不模拟 CAS 内部；
//!    U4 index_entry 表 0x6fbe2098 256 项×0x14B 布局（R245④ 闭合）→零承载；
//!    U5 臂3 冲刷对 0x6f7bc660/0x6f7b9e80 own-body（R245 沿留①清单·未取证）→
//!       计划步整步承载；
//!    U6 vt[0] 虚回调目标（运行期分派）→合成内存 vt 槽承载，业务名不发明；
//!    U7 OS 语义（KERNEL32 SetEvent/WaitForSingleObject/GetCurrentThreadId/
//!       Enter/LeaveCriticalSection 体内）不模拟（IAT 名面登记）；
//!    U8 运行期接线（谁调 lease_exec/owner_pre·GS cookie 实值·事件表实值）→
//!       运行期他机，本模块零承载。

use super::q2_farm::{DwordMem, SparseDwords, FARM_SECURITY_COOKIE};

// ─────────────────────────
// 身份与体表（PIN bodies 全字段机械产出）
// ─────────────────────────

/// lease_exec_big（GS cookie 提交执行体·758B/208 条 ret_true_pad）。
pub const FN_LEASE_EXEC: u32 = 0x6f7a_f0a0;
/// owner_pre（0x3e4 锁域保护分态清理体·232B/68 条 ret_cc8）。
pub const FN_OWNER_PRE: u32 = 0x6f7b_8390;
/// task_lookup（全局租约 ctx 任务链走查体·153B/65 条 ret_cc7·rets [96,150]）。
pub const FN_TASK_LOOKUP: u32 = 0x6f7b_87e0;
/// lock 二层进入体（165B/52 条 hit_cc·形状登记）。
pub const FN_LOCK_ENTER_L2: u32 = 0x6f15_8610;
/// lock 二层退出体（52B/21 条 ret_cc12·形状登记）。
pub const FN_LOCK_EXIT_L2: u32 = 0x6f15_86d0;
/// 子对象 ctor（53B/14 条 jmp_tail_cc11·全局链头 0x6fbe2094 头插）。
pub const FN_SUBOBJ_CTOR: u32 = 0x6f15_74a0;
/// 元素析构体（61B/22 条 ret_cc3·R240 既档 R244 复读互证·`q2_farm::Q2_FARM_ELEM_DTORS`
/// 同体 join——不重复建表）。
pub const FN_ELEM_DTOR_7590: u32 = 0x6f7a_7590;
/// pool drain（81B/31 条 ret_cc15·R244 ⑧裁定面·`q2_farm::E0071_POOL_PRIMITIVES`
/// 同体 join）。
pub const FN_POOL_DRAIN: u32 = 0x6f04_d0f0;

/// 三主体＋lock 二层对＋subobj ctor＋对照面体形表（{名, 起, 止, 体长, 指令数, 尾形,
/// sha256, ret 站}·PIN bodies 机械产出零手抄）。
pub const Q2_LEASE_BODIES: [(
    &'static str,
    u32,
    u32,
    u32,
    u32,
    &'static str,
    &'static str,
    &[u32],
); 8] = [
    (
        "lease_exec",
        0x6f7af0a0,
        0x6f7af396,
        758,
        208,
        "ret_true_pad",
        "01d111b394fd0f31234954e788268eae98c9a2045a5394171442b009691653af",
        &[755],
    ),
    (
        "owner_pre",
        0x6f7b8390,
        0x6f7b8478,
        232,
        68,
        "ret_cc8",
        "840d21f1ed40c6a1ca57d0dd622f9d6da5a436244cf54f8eb827a2775d5446a3",
        &[231],
    ),
    (
        "task_lookup",
        0x6f7b87e0,
        0x6f7b8879,
        153,
        65,
        "ret_cc7",
        "cf61ed8f7efe7a95a721adc85ce2ad35773d838f249e46c5bb8655f549a1bf01",
        &[96, 150],
    ),
    (
        "lock_enter_L2",
        0x6f158610,
        0x6f1586b5,
        165,
        52,
        "hit_cc",
        "8478acee0fb2a12c0cb8a4e310dd9b493f12f0055fba149b4a3d1027d4df7cb3",
        &[83],
    ),
    (
        "lock_exit_L2",
        0x6f1586d0,
        0x6f158704,
        52,
        21,
        "ret_cc12",
        "b89eb2212cc7192c086a0d0aaae8dabb88afa20621cc768507468a509d12deb8",
        &[51],
    ),
    (
        "subobj_ctor",
        0x6f1574a0,
        0x6f1574d5,
        53,
        14,
        "jmp_tail_cc11",
        "f6299430de7836328d83113d3c73c0a0d7c53e0d913042edb5efc755ab07dbde",
        &[],
    ),
    (
        "elem_dtor",
        0x6f7a7590,
        0x6f7a75cd,
        61,
        22,
        "ret_cc3",
        "35bbf74bc58363bac44302fee7c0b6961e92a52feed74541d26e3d4ae3955a68",
        &[60],
    ),
    (
        "drain",
        0x6f04d0f0,
        0x6f04d141,
        81,
        31,
        "ret_cc15",
        "4733b1f1b771ca1d0f7e8050f3bf5db915cd67d02ee7b1247b9517958184d5d7",
        &[78],
    ),
];

// ─────────────────────────
// GS 帧与锁域通道
// ─────────────────────────

/// GS 帧 0x13a0（`mov eax,0x13a0`→`__chkstk` 探测）。
pub const LEASE_FRAME_SIZE: u32 = 0x13a0;
/// `__chkstk`（43B/19 hit_cc）。
pub const FN_CHKSTK: u32 = 0x6f77_12b0;
/// `__security_check_cookie`（尾 call 站 747）。
pub const FN_SECURITY_CHECK: u32 = 0x6f77_1125;
/// GS cookie 全局（三主体同读 `mov eax,[0x6fb6a774]`；与农场 SEH 群同全局＝
/// `q2_farm::FARM_SECURITY_COOKIE` 单源复用，非新常量）。
pub const LEASE_SECURITY_COOKIE: u32 = FARM_SECURITY_COOKIE;
/// EnterCriticalSection 包装壳（8B/3·`push ecx;call [IAT 0x6f94e280]`）。
pub const FN_CS_ENTER_WRAP: u32 = 0x6f15_77e0;
/// LeaveCriticalSection 包装壳（8B/3·`push ecx;call [IAT 0x6f94e284]`）。
pub const FN_CS_EXIT_WRAP: u32 = 0x6f15_8440;
/// lock 索引壳 enter（15B/6 ret 4·edx=索引透传二层）。
pub const FN_LOCK_ENTER_SHELL: u32 = 0x6f15_7840;
/// lock 索引壳 exit（15B/6 ret 4）。
pub const FN_LOCK_EXIT_SHELL: u32 = 0x6f15_8460;
/// InterlockedDecrement 自实现原子原语（11B/4·`lock xadd −1＋dec eax`）。
pub const FN_ATOMIC_DEC: u32 = 0x6f15_2ac0;

// ─────────────────────────
// this 域与任务记录域偏移
// ─────────────────────────

/// this 域：0x3e4 锁项（EnterCS/LeaveCS 包装壳 thiscall this 基）。
pub const THIS_LOCK_OFF: u32 = 0x3e4;
/// this 域：0x3fc 状态码（owner_pre 分态门 src）。
pub const THIS_STATE_OFF: u32 = 0x3fc;
/// this 域：0x400 字符码（共享锁段写码槽）。
pub const THIS_CHARCODE_OFF: u32 = 0x400;
/// this 域：0x414 对象槽（0x6f1645b0/0x6f1645f0 对·owner_pre 终清）。
pub const THIS_OBJ_OFF: u32 = 0x414;
/// this 域：0x418 task_lookup 门槽（非零→查询＋清零）。
pub const THIS_LOOKUP_OFF: u32 = 0x418;
/// this 域：0x618 冲刷 ctx（臂3 0x6f7bc660 this）。
pub const THIS_FLUSH_CTX_OFF: u32 = 0x618;
/// this 域：0x620 冲刷计数门（≤0 跳冲刷）。
pub const THIS_FLUSH_CNT_OFF: u32 = 0x620;
/// this 域：0x630 域门槽（≠0→0x6f7b7ae0＋清零）。
pub const THIS_DOMAIN_OFF: u32 = 0x630;
/// this 域：0x328 共享尾实参槽（push→0x6f7b73e0；72f0 支跳过）。
pub const THIS_TAIL_ARG_OFF: u32 = 0x328;
/// 任务记录域：0x14 类型码（特判链 src）。
pub const TASK_TYPE_OFF: u32 = 0x14;
/// 任务记录域：0x20 七码门 src（`[edi+0x20]`）。
pub const TASK_CODE_OFF: u32 = 0x20;
/// 任务记录域：0x24 位门 src（`>>1 & 1`·臂3/6）。
pub const TASK_FLAG_OFF: u32 = 0x24;
/// 任务记录域：0x28 通用载荷读（臂0 帧存＋臂1/3/6 `[+0x28]`·同域四站）。
pub const TASK_P28_OFF: u32 = 0x28;
/// 任务记录域：0x70 通道槽（臂1/4b/5 实参基）。
pub const TASK_P70_OFF: u32 = 0x70;
/// 任务记录域：0x40 臂3/6 六参第 3 参槽。
pub const TASK_SRC40_OFF: u32 = 0x40;
/// 任务记录域：0x18c 臂0 格式化链 this 基。
pub const TASK_FMT_CTX_OFF: u32 = 0x18c;
/// 任务记录域：0x38 臂0 edx 偏移（帧值+0x38）。
pub const TASK_FMT_ARG_OFF: u32 = 0x38;
/// 任务记录域：0x298 位门参数 A（位0 支）。
pub const TASK_ALT_A_OFF: u32 = 0x298;
/// 任务记录域：0x29c 位门参数 B（位0 支）。
pub const TASK_ALT_B_OFF: u32 = 0x29c;
/// 任务记录域：0x2a4 臂4 域门（==0 续走臂5 入口）。
pub const TASK_GATE_OFF: u32 = 0x2a4;

// ─────────────────────────
// 类型特判与七码门
// ─────────────────────────

/// 类型特判常量：t==7 字符码 0x35。
pub const CHARCODE_T7: u32 = 0x35;
/// t==8 字符码 0x33。
pub const CHARCODE_T8: u32 = 0x33;
/// t==9 字符码 1（＝cl 旗置位条件 `cmp ebx,1`）。
pub const CHARCODE_T9: u32 = 1;
/// 默认字符码 0x2d。
pub const CHARCODE_DEFAULT: u32 = 0x2d;
/// type1 t==9 fmt≠1 支：code==5 → 0x35（cmove 支）。
pub const CHARCODE_REFINE_EQ5: u32 = 0x35;
/// type1 t==9 fmt≠1 支：code≠5 → 0x11。
pub const CHARCODE_REFINE_NE5: u32 = 0x11;
/// 臂0 'game' 立即数串（`mov ecx,0x67616d65`）。
pub const GAME_TAG_IMM: u32 = 0x6761_6d65;
/// 臂0 三 memset 长度 0x103。
pub const FMT_MEMSET_LEN: u32 = 0x103;

/// 类型特判链（站 31..45＋76/79 机读）：`(字符码 ebx, cl 旗)`——cl=(ebx==1) ⟺ t==9。
pub fn type_dispatch(task_type: u32) -> (u32, bool) {
    let ebx = match task_type {
        7 => CHARCODE_T7,
        8 => CHARCODE_T8,
        9 => CHARCODE_T9,
        _ => CHARCODE_DEFAULT,
    };
    (ebx, ebx == CHARCODE_T9)
}

/// 七臂枚举（跳表 idx 0..6＝code−1 位形）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeaseArm {
    /// idx0·type1。
    Type1,
    /// idx1·type2。
    Type2,
    /// idx2·type3（臂内空·直落公共收尾）。
    Type3,
    /// idx3·type4。
    Type4,
    /// idx4·type5。
    Type5,
    /// idx5·type6。
    Type6,
    /// idx6·type7。
    Type7,
}

/// 七码门（站 82/87/90 机读位形）：合法域 `(code+0x7fffffff) mod 2^32 ≤ 6`；
/// 臂号＝余值。越界（含 code=1..7 的普通正数域）＝`None`（机读 ja 落公共收尾段）。
pub fn arm_index(code: u32) -> Option<u8> {
    let v = code.wrapping_add(0x7fff_ffff);
    if v <= 6 {
        Some(v as u8)
    } else {
        None
    }
}

/// 跳表 `[eax*4+0x6f7af398]` 七靶（VA·PIN jtable 机械产出）。
pub const LEASE_JTABLE_VA: u32 = 0x6f7a_f398;
/// 七臂靶（体入口 0x6f7af0a0＋rel {103,523,706,546,443,473,653}）。
pub const LEASE_JUMP_TABLE_ARMS: [u32; 7] = [
    0x6f7a_f107,
    0x6f7a_f2ab,
    0x6f7a_f362,
    0x6f7a_f2c2,
    0x6f7a_f25b,
    0x6f7a_f279,
    0x6f7a_f32d,
];

/// 由七码得臂（`arm_index` 映射；越界 `None`）。
pub fn arm_of(code: u32) -> Option<LeaseArm> {
    Some(match arm_index(code)? {
        0 => LeaseArm::Type1,
        1 => LeaseArm::Type2,
        2 => LeaseArm::Type3,
        3 => LeaseArm::Type4,
        4 => LeaseArm::Type5,
        5 => LeaseArm::Type6,
        6 => LeaseArm::Type7,
        _ => return None,
    })
}

// ─────────────────────────
// 全局与七臂 callee
// ─────────────────────────

/// 全局租约 ctx（task_lookup 走查基）。
pub const LEASE_CTX_GLOBAL: u32 = 0x6fbe_f820;
/// ctx+4＝0x6fbef824（R243 既档三槽首·task_lookup 内兼 vt 槽）。
pub const LEASE_CTX_HEAD: u32 = 0x6fbe_f824;
/// 索引锁项（ctx+0x20·lock_enter/exit idx 1）。
pub const LEASE_CTX_LOCK_OFF: u32 = 0x20;
/// 链头槽（ctx+4+0x34）。
pub const LEASE_CTX_HEADSLOT_OFF: u32 = 0x34;
/// 臂6／公共收尾段注册 ctx。
pub const LEASE_REG_CTX: u32 = 0x6fbe_f898;
/// 事件表（lock 二层慢路径 `[ebx*4+0x6fbdbc2c]`）。
pub const LEASE_EVENT_TABLE: u32 = 0x6fbd_bc2c;
/// 慢路径重试计数全局。
pub const LEASE_RETRY_COUNTER: u32 = 0x6fb6_84cc;
/// 慢路径等待超时 0xea60（60000ms）。
pub const LEASE_WAIT_TIMEOUT_MS: u32 = 0xea60;
/// 索引锁高位掩码门（`and edx,0xffe00000`）。
pub const LEASE_HIGH_MASK: u32 = 0xffe0_0000;
/// 子对象 ctor 全局链头（单链头插）。
pub const SUBOBJ_CHAIN_HEAD: u32 = 0x6fbe_2094;
/// 慢路径 tid 计数 this（0x6f152c10 站）。
pub const LEASE_TID_COUNTER: u32 = 0x6fbe_0c48;
/// 全局 CS 对（Leave 桩 0x6f1581a0 侧）。
pub const GLOBAL_CS_A: u32 = 0x6fbe_0c50;
/// 全局 CS 对（Leave 桩 0x6f1581b0 侧·subobj ctor 尾跳）。
pub const GLOBAL_CS_B: u32 = 0x6fbe_2078;

/// 臂0 格式化站 callee＝CheckRevision 体（428B/123·Storm!#266/#251/#252＋
/// LoadLibraryA/GetProcAddress 'CheckRevision'·R245① 承档）。
pub const FN_FMT_FORMAT: u32 = 0x6f15_5f60;
/// 臂0 ==1 支回调（565B/138·R245① 承档）。
pub const FN_CB_A260: u32 = 0x6f7b_a260;
/// 臂5 ==1 支回调（133B/41·R245① 承档）。
pub const FN_CB_A610: u32 = 0x6f7b_a610;
/// 臂1 三参提交（U1）。
pub const FN_ARM1_SUBMIT: u32 = 0x6f7b_7590;
/// 臂4 域门非零支（U1）。
pub const FN_ARM4B_CALL: u32 = 0x6f15_6530;
/// 臂5 查询（350B/106·R245① 承档）。
pub const FN_ARM5_QUERY: u32 = 0x6f15_6110;
/// 臂3/6 六参体（372B/91·R245① 承档）。
pub const FN_SIXARG: u32 = 0x6f7b_7410;
/// 公共收尾段注册体（201B/83·R245① 承档）。
pub const FN_REG_REGISTER: u32 = 0x6f7b_8880;
/// 臂3 冲刷 ctx 原语（U1）。
pub const FN_FLUSH_CTX: u32 = 0x6f7b_c660;
/// 臂3 冲刷 self 原语（U1）。
pub const FN_FLUSH_SELF: u32 = 0x6f7b_9e80;
/// 对象对 A（17B/7 hit_cc·臂0 格式化链成员／共享锁段·owner_pre 终清双用）。
pub const FN_OBJ_A: u32 = 0x6f16_45b0;
/// 对象对 B（17B/6 jmp_tail_cc15·owner_pre 终清）。
pub const FN_OBJ_B: u32 = 0x6f16_45f0;
/// task_lookup 注销体（唯一 E8 caller＝task_lookup 站 108）。
pub const FN_UNHASH: u32 = 0x6f7b_be70;
/// owner_pre 分态清理：v∈[2,4] 支＝六参串拷贝分发体（191B/60·Storm!#501×3·
/// R245⑤ 承档）。
pub const FN_CLN_72F0: u32 = 0x6f7b_72f0;
/// v∈[7,8] 支（0xc,0·113B/34·R245⑤ 承档）。
pub const FN_CLN_78E0: u32 = 0x6f7b_78e0;
/// v==0xb 支（0xc·40B/14·R245⑤ 承档）。
pub const FN_CLN_73B0: u32 = 0x6f7b_73b0;
/// 共享尾 [esi+0x328] 槽体（40B/14·R245⑤ 承档）。
pub const FN_CLN_73E0: u32 = 0x6f7b_73e0;
/// 共享尾 push 0 体（32B/15 ret_seamless_prologue·R245⑤ 承档）。
pub const FN_CLN_0310: u32 = 0x6f7b_0310;
/// 域门支（40B/14·R245⑤ 承档）。
pub const FN_CLN_7AE0: u32 = 0x6f7b_7ae0;
/// 臂0 格式化链成员（0x6f153f50）。
pub const FN_FMT_A: u32 = 0x6f15_3f50;
/// 臂0 格式化链成员（0x6f153fb0）。
pub const FN_FMT_B: u32 = 0x6f15_3fb0;
/// 臂0 格式化链成员（0x6f153f70·ecx='game'）。
pub const FN_FMT_C: u32 = 0x6f15_3f70;
/// 臂0 三 memset thunk（0x6f7716ba）。
pub const FN_MEMSET_THUNK: u32 = 0x6f77_16ba;

// ─────────────────────────
// caller 表与 census／IAT（PIN 机械产出）
// ─────────────────────────

/// lease_exec caller E8 恰 4 站 {站, 宿主}。
pub const LEASE_EXEC_CALLERS: [(u32, u32); 4] = [
    (0x6f7a_e087, 0x6f7a_def0),
    (0x6f7a_ea4d, 0x6f7a_e980),
    (0x6f7a_ec30, 0x6f7a_e980),
    (0x6f7b_9e68, 0x6f7b_9d50),
];
/// owner_pre caller 恰 2 站（第二站宿主＝R245② 勘正真身 0x6f7abce0——R244 归容
/// 0x6f7abd5c 系伪宿主·rel32 操作数场址）。
pub const OWNER_PRE_CALLERS: [(u32, u32); 2] =
    [(0x6f7a_df5d, 0x6f7a_def0), (0x6f7a_bddc, 0x6f7a_bce0)];
/// task_lookup caller 恰 2 站（0x6f7abce0＝owner_pre 共同上游真宿主·R245② 勘正）。
pub const TASK_LOOKUP_CALLERS: [(u32, u32); 2] =
    [(0x6f7a_be44, 0x6f7a_bce0), (0x6f7b_83af, 0x6f7b_8390)];
/// 真宿主 extent（R245②：0x6f7abce0 393B·caller 站 0x6f7abddc/0x6f7abe44 区间包含
/// 机读核）。
pub const OWNER2_HOST_EXTENT: (u32, u32) = (0x6f7a_bce0, 0x6f7a_be69);
/// 伪宿主字节形（R244 归容 0x6f7abd5c 处 8B＝arm3 尾跳 rel32 操作数场址·ev2 PIN
/// `true_start.abd5c_bytes` 机读）。
pub const ABSC_DATA_ADDR_BYTES: &str = "000000ff7514b920";

/// 锁域 census（PIN 机械产出；enter/exit_cs＝CS 包装壳族 E8 计数）。
pub const LOCK_CENSUS: [(&'static str, u32); 7] = [
    ("lock_enter_e8", 252),
    ("lock_exit_e8", 414),
    ("enter_cs_e8", 321),
    ("exit_cs_e8", 377),
    ("enter_l2_e8", 1),
    ("exit_l2_e8", 2),
    ("subobj_e8", 1),
];

/// IAT 名面（PIN 机械产出）。
pub const LEASE_IAT: [(u32, &'static str); 8] = [
    (0x6f94_e158, "KERNEL32.dll!SetEvent"),
    (0x6f94_e260, "KERNEL32.dll!WaitForSingleObject"),
    (0x6f94_e264, "KERNEL32.dll!GetCurrentThreadId"),
    (0x6f94_e280, "KERNEL32.dll!EnterCriticalSection"),
    (0x6f94_e284, "KERNEL32.dll!LeaveCriticalSection"),
    (0x6f94_e5c8, "Storm.dll!#403"),
    (0x6f94_e268, "KERNEL32.dll!InitializeCriticalSection"),
    (0x6f94_e288, "KERNEL32.dll!DeleteCriticalSection"),
];

/// 锁域辅助面形状表（PIN aux 按 VA 去重 25 体＝cmpxchg_a70/atomic_slow_a20 同体
/// 0x6f157a20 双键·{VA, 体长, 指令数, 尾形, sha256}·机械产出）。
pub const LOCK_AUX_TABLE: [(u32, u32, u32, &'static str, &'static str); 25] = [
    (
        0x6f152a70,
        11,
        3,
        "ret_cc5",
        "3faf94b12a065381c144cda9f54f144bbd470a9dffb95f2c4216979bf0ed0775",
    ),
    (
        0x6f152ac0,
        11,
        4,
        "ret_cc5",
        "bf237ff59a386d293687cbda949062ef212a6180d006b3b9f6dc9e09ba4bdd77",
    ),
    (
        0x6f152af0,
        6,
        3,
        "ret_cc10",
        "c15a80bfdc692453fe95522b9869d0d7f234bfde152e98a6771854ce08924461",
    ),
    (
        0x6f152c10,
        11,
        4,
        "ret_cc5",
        "798690f1d5bba715fc91c82a101e77702a9aa86b8343b56ffa523855941cfd23",
    ),
    (
        0x6f155800,
        41,
        41,
        "ret_cc7",
        "40313c2385dfaa3d72dbb37304994494645ec133346388bcf888b2fd5c63db96",
    ),
    (
        0x6f157680,
        15,
        3,
        "jmp_tail_cc1",
        "ebf1eb22dbdba89e2f43c5d79ea8481582e3e1ae48e975e9acdc54c0aefeb767",
    ),
    (
        0x6f157690,
        15,
        3,
        "jmp_tail_cc1",
        "b01d9c27a27012a4e2189b1a51198145e42335f53545632d039cebeb76b2f620",
    ),
    (
        0x6f1577e0,
        8,
        3,
        "ret_cc8",
        "b63fb794623e87560c9abd89bc89c56ef8c8f47a8006944f3925f40c021c8176",
    ),
    (
        0x6f157840,
        15,
        6,
        "ret_cc1",
        "06b7745affd9a5fa1fcdc00b378560e3b057b73d30d4b1a7604017118199f28b",
    ),
    (
        0x6f157a20,
        106,
        49,
        "ret_cc6",
        "61b2b71dd561153075a294a3deef4138ed41fc823049395654ba5138073db2df",
    ),
    (
        0x6f157b00,
        102,
        49,
        "ret_cc10",
        "a559947269c5d7bc3612110d5b34c33f8f682e15d820ab0a8e4656f2fbbc34da",
    ),
    (
        0x6f157f20,
        76,
        19,
        "ret_cc4",
        "f2749887ba6180affdee41529ded95503a241b98e89ff34ceadb5315b31d3d2f",
    ),
    (
        0x6f1581a0,
        13,
        3,
        "ret_cc3",
        "df28272a6e60e9f8d892c8dfa1be7267d7497420616b39234337c5a488ecf52f",
    ),
    (
        0x6f1581b0,
        13,
        3,
        "ret_cc3",
        "48aeb9af29c480494a32f1c3d41f4d3b57d2cbf9e550e4f79b14b06b891b1326",
    ),
    (
        0x6f158440,
        8,
        3,
        "ret_cc8",
        "357a3636a12232dd4bbb56eed8a0d3647c090d7e047c21e0bce7c8a7657c98f1",
    ),
    (
        0x6f158460,
        15,
        6,
        "ret_cc1",
        "4ba370b8e621790835860b6ebc59ad4d3be20aa2a94aafefe17a7f08acefd366",
    ),
    (
        0x6f1584e0,
        185,
        61,
        "ret_cc7",
        "819b668d8812b7da0ea6abb804f903dce0b33639a56ad87bb4cd6f1c0ee6a629",
    ),
    (
        0x6f1585b0,
        30,
        8,
        "ret_cc2",
        "519e4b37ee6ae2d7159c5859528915f0ab0323fdca70c10ad3a244708ccdb771",
    ),
    (
        0x6f158784,
        32,
        13,
        "ret_cc12",
        "4d839ec4b1c6466ec8cb2e786c4e0363b14f5ce6c108e06a2d9ab2d5fe9e3ffc",
    ),
    (
        0x6f1645b0,
        17,
        7,
        "hit_cc",
        "cb5715cd0a05f646c837bc18a87f0c0b1569500bde4edcbc4bc8cdf1f49cfa4b",
    ),
    (
        0x6f1645f0,
        17,
        6,
        "jmp_tail_cc15",
        "6cc4fad5e6c2518fb103db07a2ba2da811ad1622a07eea372db56f8a83438432",
    ),
    (
        0x6f7712b0,
        43,
        19,
        "hit_cc",
        "f8675b4976f7b8efc0bd917aebab734d11ca90222d20bcd2a166ce9914ed2b6e",
    ),
    (
        // R245② 勘正：R244 aux『owner2_host 0x6f7abd5c 269B』系伪宿主（arm3 尾跳
        // rel32 操作数场址·非指令起点）——表行随勘正更新为真宿主 0x6f7abce0
        // （prev_cc＋558bec 坐实·R244 节历史原文不回改）。
        0x6f7abce0,
        393,
        122,
        "ret_true_pad",
        "d4986360ff9f90af8d42898e84b13997aca27fd01d3b95228fab8d84bcb468c3",
    ),
    (
        0x6f7ae980,
        1602,
        420,
        "ret_true_pad",
        "ef0c892a7c27e9a26d7f26545573017077d6ba3027070e7efe0fb621bf01f12c",
    ),
    (
        0x6f7b9d50,
        291,
        78,
        "ret_cc13",
        "70804214bb1c94d3c29c89421149f3e435dd81876dada306b27b61ce8bacc041",
    ),
];

// ─────────────────────────
// R245 注记十七承档 callee own-body（班中取证窗闭合·身份/形状承载）
// ─────────────────────────

/// R245（RENDER-Q2LEASE-EV2）承档 own-body 形状表（{角色, VA, 体长, 指令数, 尾形,
/// sha256}·ev2 PIN 机械产出）＝七臂 callee 六体＋owner_pre 分态清理六 callee＋
/// owner_pre/task_lookup 真宿主（勘正真身）。本模块计划步承载不变；体内深层语义归
/// 后续消费刀。
pub const R245_CALLEE_BODIES: [(&'static str, u32, u32, u32, &'static str, &'static str); 13] = [
    (
        "CheckRevision 体（臂0 格式化站·R245①）",
        0x6f155f60,
        428,
        123,
        "ret_cc4",
        "95b09754d4575ea65426551853768807959be286a3b418e94d9130e8c152eecf",
    ),
    (
        "臂0 ==1 支回调（R245①）",
        0x6f7ba260,
        565,
        138,
        "ret_cc11",
        "c76491f1be5d4b70ab31533907eb00400693eeafdd2a94676417a034a5402393",
    ),
    (
        "臂5 ==1 支回调（R245①）",
        0x6f7ba610,
        133,
        41,
        "ret_cc11",
        "c87b249675c941809d931e01c8ee65ccebefe7ba77d2b583b0e04db0ef82aafc",
    ),
    (
        "公共收尾段注册体（R245①）",
        0x6f7b8880,
        201,
        83,
        "ret_cc7",
        "fb1d120b77b386f2718de7cbb98a912785198b61e61b7c22e0a37b452cdcd2a0",
    ),
    (
        "臂5 查询（R245①）",
        0x6f156110,
        350,
        106,
        "ret_cc2",
        "795fad06d2faa195be6459d6358a18bf7e1e0a383c8756c151386737907ab6cb",
    ),
    (
        "臂3/6 六参体（R245①）",
        0x6f7b7410,
        372,
        91,
        "ret_cc12",
        "6565a05453bb97786262a6a31410332d349ee973e9f13e69fa3073655cf96d96",
    ),
    (
        "owner_pre v∈[2,4] 支·六参串拷贝分发体（R245⑤·Storm!#501×3）",
        0x6f7b72f0,
        191,
        60,
        "ret_cc1",
        "bc4859a073065ebb5f6a11b6b76a4b1e28124de0ba6632bebf5f8b416ad8d7dc",
    ),
    (
        "owner_pre v∈[7,8] 支（R245⑤）",
        0x6f7b78e0,
        113,
        34,
        "ret_cc15",
        "11903bd0bd8d4017e3c70deb391c58b5e4e0a6e2673acb7cc12e9f70b5202ce3",
    ),
    (
        "owner_pre v==0xb 支（R245⑤）",
        0x6f7b73b0,
        40,
        14,
        "ret_cc8",
        "c0b7030776b63c3b2c93db54deaece3600330fdab59b1d2f70e022e189dd887a",
    ),
    (
        "owner_pre 共享尾 0x328 槽体（R245⑤）",
        0x6f7b73e0,
        40,
        14,
        "ret_cc8",
        "7624df1a1ccb995f2a3e9598f7d9cc51e44d117da2628d83fecaea70aefba5b5",
    ),
    (
        "owner_pre 域门支（R245⑤）",
        0x6f7b7ae0,
        40,
        14,
        "ret_cc8",
        "850eeb35fea89edb76368e8ea3d928d53c2bc8ccfb706dc6517afc0cc9ae3a69",
    ),
    (
        "owner_pre 共享尾 push 0 体（R245⑤）",
        0x6f7b0310,
        32,
        15,
        "ret_seamless_prologue",
        "8bc5058a8a28c45a3ccc348e4b920b20a05a4b47744c4cc40d29cba02f254e71",
    ),
    (
        "owner_pre/task_lookup 真宿主（R245②·abd5c 伪宿主勘正真身）",
        0x6f7abce0,
        393,
        122,
        "ret_true_pad",
        "d4986360ff9f90af8d42898e84b13997aca27fd01d3b95228fab8d84bcb468c3",
    ),
];

// ─────────────────────────
// lease_exec 七臂计划
// ─────────────────────────

/// 七臂计划步（recon 站序聚合·聚合序＝机读站序；分支两支按支属标记扁平展开）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeaseExecStep {
    /// 103：`mov eax,[edi+0x28]` 存帧槽（同域四站 {103,529,587,694}）。
    LoadPayload,
    /// cl==0（t≠9）支直达标记（je@114→rel 395）。
    FlagClearShort,
    /// 120..220：三 memset 0x103（0x6f7716ba thunk）布栈。
    MemsetsThree,
    /// 271：`mov ecx,0x67616d65`（'game'）。
    GameTagLoad,
    /// 239/255/276/338：0x6f153f50/fb0/f70＋0x6f155f60 格式化链。
    FmtChainCalls,
    /// 348..369：==1 支回调 0x6f7ba260（ecx=esi·push 三帧槽）。
    FmtEq1Callback,
    /// 379..392：ebx 细化 cmove 0x35/0x11（code==5→0x35·else 0x11）。
    FmtNe1Refine,
    /// 395..438：共享锁段（EnterCS→[esi+0x414] 门→[esi+0x400]=ebx 写码→
    /// 0x6f1645b0→LeaveCS；两入口 {114·346 路径}）。
    SharedLockSection,
    /// 523..536：臂1 三参提交 0x6f7b7590（ecx=esi·push {+0x70·ebx·[+0x28]+0xc}）。
    Arm1Submit,
    /// 位门选参＋push 六参（臂3 rel 574..591／臂6 rel 681..698）。
    SixArgPrepare,
    /// 594/701：0x6f7b7410 六参调用。
    SixArgCall,
    /// 610..618：[esi+0x620] 计数门（≤0 跳冲刷）。
    FlushCountGate,
    /// 620..627：0x6f7bc660（ecx=[esi+0x618]）。
    FlushCtxCall,
    /// 632..635：0x6f7b9e80（ecx=esi）。
    FlushSelfCall,
    /// 451..458：臂4 域门 [edi+0x2a4]（==0 续走臂5 入口 rel 473）。
    DomainGate,
    /// 460..463：0x6f156530（ecx=[edi+0x70]）。
    Arm4bCall,
    /// 481..490：0x6f156110（ecx=[edi+0x70]·edx=帧槽）。
    Arm5Query,
    /// 504..513：==1 支回调 0x6f7ba610（ecx=esi）。
    Arm5Eq1Callback,
    /// 706..755：公共收尾段（EnterCS→push 任务记录→注册 0x6f7b8880(this=0x6fbef898)
    /// →LeaveCS→GS 检查→ret 4）。臂2 直落此处；越界码 ja 同靶。
    SharedTail,
}

/// 臂计划输入（机读门的显式承载）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LeaseExecInputs {
    /// `[edi+0x20]` 七码门 src。
    pub code: u32,
    /// `[edi+0x14]` 类型码。
    pub task_type: u32,
    /// `[esi+0x414]` 对象门（共享锁段）。
    pub obj_nonzero: bool,
    /// 0x6f155f60 返回值（臂0 t==9 支）。
    pub fmt_result: u32,
    /// `[edi+0x24]>>1 & 1`（臂3/6 位门）。
    pub bit: u32,
    /// `[esi+0x620]`（臂3 冲刷计数门）。
    pub flush_count: i32,
    /// `[edi+0x2a4]`（臂4 域门）。
    pub domain_nonzero: bool,
    /// 0x6f156110 返回 ==1（臂5）。
    pub arm5_eq1: bool,
}

/// 七臂计划（recon 臂语义逐句聚合；越界码＝ja 直落 [LeaseExecStep::SharedTail]）。
pub fn lease_exec_plan(i: &LeaseExecInputs) -> Vec<LeaseExecStep> {
    let (_, flag) = type_dispatch(i.task_type);
    let Some(arm) = arm_of(i.code) else {
        return vec![LeaseExecStep::SharedTail];
    };
    let mut p = Vec::new();
    match arm {
        LeaseArm::Type1 => {
            p.push(LeaseExecStep::LoadPayload);
            if flag {
                // cl!=0（t==9）：格式化链→结果分支
                p.extend([
                    LeaseExecStep::MemsetsThree,
                    LeaseExecStep::GameTagLoad,
                    LeaseExecStep::FmtChainCalls,
                ]);
                if i.fmt_result == 1 {
                    p.push(LeaseExecStep::FmtEq1Callback);
                } else {
                    // ≠1 支：ebx 细化后落共享锁段（346 jne→379..392→395）
                    p.extend([
                        LeaseExecStep::FmtNe1Refine,
                        LeaseExecStep::SharedLockSection,
                    ]);
                }
            } else {
                // cl==0：je@114 直达共享锁段（ebx 保持特判值）
                p.extend([
                    LeaseExecStep::FlagClearShort,
                    LeaseExecStep::SharedLockSection,
                ]);
            }
        }
        LeaseArm::Type2 => p.push(LeaseExecStep::Arm1Submit),
        LeaseArm::Type3 => {} // 臂内空：跳表直落公共收尾
        LeaseArm::Type4 => {
            p.extend([LeaseExecStep::SixArgPrepare, LeaseExecStep::SixArgCall]);
            p.push(LeaseExecStep::FlushCountGate);
            if i.flush_count > 0 {
                p.extend([LeaseExecStep::FlushCtxCall, LeaseExecStep::FlushSelfCall]);
            }
        }
        LeaseArm::Type5 => {
            if !flag {
                // cl==0：je@445 直落公共收尾
                p.push(LeaseExecStep::SharedTail);
                return p;
            }
            p.push(LeaseExecStep::DomainGate);
            if i.domain_nonzero {
                p.push(LeaseExecStep::Arm4bCall);
            } else {
                // ==0：je@458 续走臂5 入口（rel 473·cl 已非零＝臂5 cl 门不中）
                p.push(LeaseExecStep::Arm5Query);
                if i.arm5_eq1 {
                    p.push(LeaseExecStep::Arm5Eq1Callback);
                }
            }
        }
        LeaseArm::Type6 => {
            if !flag {
                p.push(LeaseExecStep::SharedTail);
                return p;
            }
            p.push(LeaseExecStep::Arm5Query);
            if i.arm5_eq1 {
                p.push(LeaseExecStep::Arm5Eq1Callback);
            }
        }
        LeaseArm::Type7 => {
            p.extend([LeaseExecStep::SixArgPrepare, LeaseExecStep::SixArgCall]);
        }
    }
    p.push(LeaseExecStep::SharedTail);
    p
}

// ─────────────────────────
// owner_pre 分态清理
// ─────────────────────────

/// 分态支（`[esi+0x3fc]` 状态码 cmp 链五站机读：{==0·∈[2,4]·∈[7,8]·==0xb·余}）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnerPreBranch {
    /// v==0：跳域门支（je@54 直达 152）。
    Zero,
    /// 2≤v≤4：0x6f7b72f0 七参·jmp@91 跳过 73e0 段。
    Cln72f0,
    /// 7≤v≤8：0x6f7b78e0(0xc,0)。
    Cln78e0,
    /// v==0xb：0x6f7b73b0(0xc)。
    Cln73b0,
    /// 其余（1/5/6/9/a/≥c）：直落共享尾。
    Fallthrough,
}

/// 分态支划分（cmp 链机读位形：cmp2/jl＋cmp5/jge＋cmp7/jl＋cmp8/jle＋cmp0xb/jne）。
pub fn owner_pre_branch(state: i32) -> OwnerPreBranch {
    match state {
        0 => OwnerPreBranch::Zero,
        2..=4 => OwnerPreBranch::Cln72f0,
        7..=8 => OwnerPreBranch::Cln78e0,
        0xb => OwnerPreBranch::Cln73b0,
        _ => OwnerPreBranch::Fallthrough,
    }
}

/// owner_pre 计划步（recon 站序聚合）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnerPreStep {
    /// 4..10：EnterCS 包装壳（this=[esi+0x3e4]）。
    EnterLock,
    /// 25..31：[esi+0x418]≠0 支 task_lookup（ecx=0x6fbef820·arg=槽值）。
    TaskLookupCall,
    /// 36：[esi+0x418]=0 清零。
    ClearLookupSlot,
    /// 46..54：[esi+0x3fc] 状态码门。
    StateGate,
    /// 66..86：0x6f7b72f0 七参（push 序 {6×0＋[esi+0x400]}·cdecl 右到左＝首参字符码）。
    Cln72f0,
    /// 119..125：0x6f7b78e0（push 0·push 0xc＝f(0xc,0)）。
    Cln78e0,
    /// 108..112：0x6f7b73b0(0xc)。
    Cln73b0,
    /// 130..138：push [esi+0x328]→0x6f7b73e0（72f0 支与 v==0 支跳过）。
    TailArg73e0,
    /// 143..147：push 0→0x6f7b0310。
    Call0310,
    /// 152..175：[esi+0x630] 域门（≠0→push 0xc＋清零→0x6f7b7ae0）。
    DomainGate7ae0,
    /// 180..206：[esi+0x414] 对象门（≠0→0x6f1645b0＋0x6f1645f0＋[esi+0x414]=0）。
    ObjPairRelease,
    /// 216..222：LeaveCS 包装壳。
    ExitLock,
    /// 228..231：xor eax,eax 返 0。
    ReturnZero,
}

/// owner_pre 计划（输入＝机读门承载）。
pub fn owner_pre_plan(
    state: i32,
    lookup_arg_nonzero: bool,
    domain_nonzero: bool,
    obj_nonzero: bool,
) -> Vec<OwnerPreStep> {
    let mut p = vec![OwnerPreStep::EnterLock];
    if lookup_arg_nonzero {
        p.extend([OwnerPreStep::TaskLookupCall, OwnerPreStep::ClearLookupSlot]);
    }
    p.push(OwnerPreStep::StateGate);
    match owner_pre_branch(state) {
        // v==0：跳共享尾前段（130/138/143/147）直达 152 域门
        OwnerPreBranch::Zero => {}
        OwnerPreBranch::Cln72f0 => {
            // jmp@91：跳过 TailArg73e0 直落 Call0310（机读精化形）
            p.extend([OwnerPreStep::Cln72f0, OwnerPreStep::Call0310]);
        }
        OwnerPreBranch::Cln78e0 => p.extend([
            OwnerPreStep::Cln78e0,
            OwnerPreStep::TailArg73e0,
            OwnerPreStep::Call0310,
        ]),
        OwnerPreBranch::Cln73b0 => p.extend([
            OwnerPreStep::Cln73b0,
            OwnerPreStep::TailArg73e0,
            OwnerPreStep::Call0310,
        ]),
        OwnerPreBranch::Fallthrough => {
            p.extend([OwnerPreStep::TailArg73e0, OwnerPreStep::Call0310]);
        }
    }
    p.extend([
        OwnerPreStep::DomainGate7ae0,
        OwnerPreStep::ObjPairRelease,
        OwnerPreStep::ExitLock,
        OwnerPreStep::ReturnZero,
    ]);
    let _ = (domain_nonzero, obj_nonzero); // 门条件由 DomainGate7ae0/ObjPairRelease 步内承载
    p
}

// ─────────────────────────
// task_lookup 链走查（合成内存模型）
// ─────────────────────────

/// node 布局偏移（链环节机读承载）：next。
pub const NODE_NEXT_OFF: u32 = 0x8;
/// node：key（匹配域 `[node+0xc]`）。
pub const NODE_KEY_OFF: u32 = 0xc;
/// node：门（注销条件 `[node+0x10]==0`）。
pub const NODE_GATE_OFF: u32 = 0x10;

/// 走查产物（六场景 trace·机读语义承载）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TaskLookupTrace {
    /// 入口原子门 busy（计数 −1 非零→返 0·[arg+0x10] 递减副作用已生效）。
    pub busy: bool,
    /// key==0（[arg+0xc]·未取锁即返 0）。
    pub empty_key: bool,
    /// 链头槽 ≤0（有符号·取锁后返 0）。
    pub empty_chain: bool,
    /// 环出未命中（返 0·已解锁）。
    pub miss: bool,
    /// 命中门 [node+0x10]≠0（返 0·已解锁·不注销）。
    pub gate_nonzero: bool,
    /// 命中门零→0x6f7bbe70 注销→返 1。
    pub unhashed: bool,
    /// vt[0] 虚回调 {vt 槽=ctx+4·vt 表址·回调址·node}（仅 unhashed 支在场）。
    pub vt0: Option<(u32, u32, u32, u32)>,
    /// [arg+0x10] 原子递减写回值（副作用承载）。
    pub dec_wrote: u32,
    /// 返回值（0/1·机读 ret 站 {96,150} 双路）。
    pub ret: u32,
}

/// `task_lookup` 链走查（PIN 全靶图逐句·`arg`＝栈实参槽地址）：
/// `lock xadd [arg+0x10],-1`＋`dec` 原子门→key 取 [arg+0xc]（**先取 key 后原子门**·
/// 站 19/25）→busy 支→esi=ctx+4→空 key 支（未取锁）→lock_enter(ctx+0x20·idx 1)→
/// [ctx+4+0x34] 链头→链环→命中支／环出支→命中门→注销→lock_exit(ctx+0x24)→
/// vt[0](ctx+4, node)→返 1。
pub fn task_lookup_walk(arg: u32, mem: &mut dyn DwordMem) -> TaskLookupTrace {
    let mut tr = TaskLookupTrace::default();
    let key = mem.rd(arg.wrapping_add(NODE_KEY_OFF));
    // 入口原子门：lock xadd −1＋dec（0x6f152ac0·返回减后新值）
    let dec = mem.rd(arg.wrapping_add(0x10)).wrapping_sub(1);
    mem.wr(arg.wrapping_add(0x10), dec);
    tr.dec_wrote = dec;
    if dec != 0 {
        tr.busy = true; // jne@32→rel 88 mov eax,edi(0)→ret 4@96
        tr.ret = 0;
        return tr;
    }
    if key == 0 {
        tr.empty_key = true; // test ebx@40/je@42→88（未取锁）
        tr.ret = 0;
        return tr;
    }
    // lock_enter（lock_slot=ctx+0x20·idx=1）
    let head_slot = LEASE_CTX_HEAD.wrapping_add(LEASE_CTX_HEADSLOT_OFF);
    let mut node = mem.rd(head_slot);
    // 链头门 test/jle：有符号 ≤0 即空（0 或高位形负值）
    if node == 0 || node >= 0x8000_0000 {
        tr.empty_chain = true; // jle@64→rel 78 解锁→ret 0
        tr.ret = 0;
        return tr;
    }
    loop {
        if mem.rd(node.wrapping_add(NODE_KEY_OFF)) == key {
            break; // je@69→99 命中支
        }
        node = mem.rd(node.wrapping_add(NODE_NEXT_OFF));
        // test@74/jg@76 回边：>0 继续；≤0 出环＝miss（rel 78）
        if node == 0 || node >= 0x8000_0000 {
            tr.miss = true;
            tr.ret = 0;
            return tr;
        }
    }
    if mem.rd(node.wrapping_add(NODE_GATE_OFF)) != 0 {
        tr.gate_nonzero = true; // jne@102→118 解锁→133 je→88 返 0
        tr.ret = 0;
        return tr;
    }
    // 命中门零：call 0x6f7bbe70 注销→edi=1→lock_exit(ctx+0x24)→vt[0] 回调→返 1
    tr.unhashed = true;
    let vt_slot = LEASE_CTX_HEAD;
    let vt_table = mem.rd(vt_slot);
    let vt_fn = mem.rd(vt_table);
    tr.vt0 = Some((vt_slot, vt_table, vt_fn, node)); // call dword ptr [edx]@140
    tr.ret = 1; // mov eax,edi@142→ret 4@150
    tr
}

/// 合成走查便利构造（稀疏 dword 内存——`q2_farm::SparseDwords` 单源复用）。
pub fn lease_sparse_mem() -> SparseDwords {
    SparseDwords::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 表自洽：8 体 VA 升序（对照面体除外·按名序）＋ret 站闭合（尾站 off+len/2≤体长）。
    #[test]
    fn body_table_shape() {
        assert_eq!(Q2_LEASE_BODIES.len(), 8);
        for (name, start, end, size, insns, _kind, sha, rets) in Q2_LEASE_BODIES {
            assert_eq!(end - start, size, "{name} extent-体长恒等");
            assert_eq!(sha.len(), 64, "{name} sha 宽");
            if let Some(&last) = rets.last() {
                assert!(last <= size, "{name} ret 站≤体长");
            }
            assert!(insns > 0);
        }
    }

    /// 类型特判链：t∈{7,8,9,默认} 四支＋cl 旗 ⟺ t==9（vec_ref 期望 (53,F)/(51,F)/
    /// (1,T)/(45,F)）。
    #[test]
    fn type_dispatch_vectors() {
        assert_eq!(type_dispatch(7), (0x35, false));
        assert_eq!(type_dispatch(8), (0x33, false));
        assert_eq!(type_dispatch(9), (1, true));
        assert_eq!(type_dispatch(5), (0x2d, false));
        assert_eq!(type_dispatch(0), (0x2d, false));
        assert_eq!(type_dispatch(u32::MAX), (0x2d, false));
    }

    /// 七码门位形（vec_ref 机读期望）：合法域 [0x80000001,0x80000007]→idx 0..6；
    /// code=1..7（普通正数域）全部出界。
    #[test]
    fn arm_index_vectors() {
        for k in 0..=6u32 {
            assert_eq!(arm_index(0x8000_0001 + k), Some(k as u8));
        }
        for c in [1u32, 2, 3, 4, 5, 6, 7, 8, 0, 0x7fff_ffff, u32::MAX] {
            assert_eq!(arm_index(c), None, "code={c:#x} 应出界");
        }
        assert_eq!(arm_of(0x8000_0001), Some(LeaseArm::Type1));
        assert_eq!(arm_of(0x8000_0007), Some(LeaseArm::Type7));
        assert_eq!(arm_of(1), None);
    }

    /// owner_pre 分态支（vec_ref 全域期望 v=0..13）。
    #[test]
    fn owner_pre_branch_vectors() {
        use OwnerPreBranch::*;
        let expect = [
            (0, Zero),
            (1, Fallthrough),
            (2, Cln72f0),
            (3, Cln72f0),
            (4, Cln72f0),
            (5, Fallthrough),
            (6, Fallthrough),
            (7, Cln78e0),
            (8, Cln78e0),
            (9, Fallthrough),
            (10, Fallthrough),
            (0xb, Cln73b0),
            (12, Fallthrough),
            (13, Fallthrough),
        ];
        for (v, b) in expect {
            assert_eq!(owner_pre_branch(v), b, "v={v}");
        }
    }

    /// 走查六场景（vec_ref 位级参考实现期望·独立产出零共享代码）。
    #[test]
    fn task_lookup_walk_vectors() {
        // A busy：计数 2→1 非零
        let mut m = lease_sparse_mem();
        m.wr(0x2000 + NODE_KEY_OFF, 0xabcd);
        m.wr(0x2000 + 0x10, 2);
        let tr = task_lookup_walk(0x2000, &mut m);
        assert!(tr.busy && tr.ret == 0 && tr.dec_wrote == 1 && !tr.unhashed);
        // B 空 key：未取锁
        let mut m = lease_sparse_mem();
        m.wr(0x2100 + NODE_KEY_OFF, 0);
        m.wr(0x2100 + 0x10, 1);
        let tr = task_lookup_walk(0x2100, &mut m);
        assert!(tr.empty_key && tr.ret == 0 && tr.dec_wrote == 0);
        // C 空链
        let mut m = lease_sparse_mem();
        m.wr(0x2200 + NODE_KEY_OFF, 7);
        m.wr(0x2200 + 0x10, 1);
        let tr = task_lookup_walk(0x2200, &mut m);
        assert!(tr.empty_chain && tr.ret == 0);
        // D 未命中：链 {1→2}·找 9
        let (n1, n2) = (0x3000u32, 0x3100u32);
        let mut m = lease_sparse_mem();
        m.wr(0x2300 + NODE_KEY_OFF, 9);
        m.wr(0x2300 + 0x10, 1);
        m.wr(LEASE_CTX_HEAD.wrapping_add(LEASE_CTX_HEADSLOT_OFF), n1);
        m.wr(n1 + NODE_NEXT_OFF, n2);
        m.wr(n1 + NODE_KEY_OFF, 1);
        m.wr(n2 + NODE_NEXT_OFF, 0);
        m.wr(n2 + NODE_KEY_OFF, 2);
        let tr = task_lookup_walk(0x2300, &mut m);
        assert!(tr.miss && tr.ret == 0 && !tr.unhashed);
        // E 命中门非零：node(key=5, gate=3)
        let n = 0x3200u32;
        let mut m = lease_sparse_mem();
        m.wr(0x2400 + NODE_KEY_OFF, 5);
        m.wr(0x2400 + 0x10, 1);
        m.wr(LEASE_CTX_HEAD.wrapping_add(LEASE_CTX_HEADSLOT_OFF), n);
        m.wr(n + NODE_KEY_OFF, 5);
        m.wr(n + NODE_GATE_OFF, 3);
        let tr = task_lookup_walk(0x2400, &mut m);
        assert!(tr.gate_nonzero && tr.ret == 0 && !tr.unhashed);
        // F 命中注销＋vt[0]：node(key=5, gate=0)·vt 槽→表→回调
        let n = 0x3300u32;
        let mut m = lease_sparse_mem();
        m.wr(0x2500 + NODE_KEY_OFF, 5);
        m.wr(0x2500 + 0x10, 1);
        m.wr(LEASE_CTX_HEAD.wrapping_add(LEASE_CTX_HEADSLOT_OFF), n);
        m.wr(LEASE_CTX_HEAD, 0x6fbe_f900);
        m.wr(0x6fbe_f900, FN_UNHASH);
        m.wr(n + NODE_KEY_OFF, 5);
        m.wr(n + NODE_GATE_OFF, 0);
        let tr = task_lookup_walk(0x2500, &mut m);
        assert!(tr.unhashed && tr.ret == 1);
        assert_eq!(tr.vt0, Some((LEASE_CTX_HEAD, 0x6fbe_f900, FN_UNHASH, n)));
        // G 长链末位命中（环终止）
        let (n1, n2, n3) = (0x3400u32, 0x3500u32, 0x3600u32);
        let mut m = lease_sparse_mem();
        m.wr(0x2600 + NODE_KEY_OFF, 42);
        m.wr(0x2600 + 0x10, 1);
        m.wr(LEASE_CTX_HEAD.wrapping_add(LEASE_CTX_HEADSLOT_OFF), n1);
        m.wr(n1 + NODE_NEXT_OFF, n2);
        m.wr(n1 + NODE_KEY_OFF, 1);
        m.wr(n2 + NODE_NEXT_OFF, n3);
        m.wr(n2 + NODE_KEY_OFF, 2);
        m.wr(n2 + NODE_GATE_OFF, 9);
        m.wr(n3 + NODE_NEXT_OFF, 0);
        m.wr(n3 + NODE_KEY_OFF, 42);
        let tr = task_lookup_walk(0x2600, &mut m);
        assert!(tr.unhashed && tr.ret == 1 && tr.vt0.unwrap().3 == n3);
    }

    /// 七臂计划形状：越界码＝直落 SharedTail；臂2＝臂内空；臂3 计数门两形；
    /// 臂4/5 cl 门两形＋域门续走；臂6 六参后直落公共收尾。
    #[test]
    fn lease_exec_plan_shapes() {
        use LeaseExecStep as S;
        let base = LeaseExecInputs {
            code: 0x8000_0001,
            task_type: 5,
            obj_nonzero: true,
            fmt_result: 1,
            bit: 0,
            flush_count: 0,
            domain_nonzero: true,
            arm5_eq1: false,
        };
        // 越界码（普通正数域 1..7）＝ja→SharedTail
        for c in [1u32, 7, 0, u32::MAX] {
            assert_eq!(
                lease_exec_plan(&LeaseExecInputs { code: c, ..base }),
                vec![S::SharedTail]
            );
        }
        // 臂2＝臂内空直落公共收尾
        assert_eq!(
            lease_exec_plan(&LeaseExecInputs {
                code: 0x8000_0003,
                ..base
            }),
            vec![S::SharedTail]
        );
        // 臂0 t≠9 支：LoadPayload→FlagClearShort→SharedLockSection→SharedTail
        assert_eq!(
            lease_exec_plan(&LeaseExecInputs {
                code: 0x8000_0001,
                task_type: 7,
                ..base
            }),
            vec![
                S::LoadPayload,
                S::FlagClearShort,
                S::SharedLockSection,
                S::SharedTail
            ]
        );
        // 臂0 t==9 fmt==1 支：格式化链→回调→SharedTail
        assert_eq!(
            lease_exec_plan(&LeaseExecInputs {
                code: 0x8000_0001,
                task_type: 9,
                fmt_result: 1,
                ..base
            }),
            vec![
                S::LoadPayload,
                S::MemsetsThree,
                S::GameTagLoad,
                S::FmtChainCalls,
                S::FmtEq1Callback,
                S::SharedTail
            ]
        );
        // 臂0 t==9 fmt≠1 支：细化→共享锁段
        assert_eq!(
            lease_exec_plan(&LeaseExecInputs {
                code: 0x8000_0001,
                task_type: 9,
                fmt_result: 0,
                ..base
            }),
            vec![
                S::LoadPayload,
                S::MemsetsThree,
                S::GameTagLoad,
                S::FmtChainCalls,
                S::FmtNe1Refine,
                S::SharedLockSection,
                S::SharedTail
            ]
        );
        // 臂1：单步＋SharedTail
        assert_eq!(
            lease_exec_plan(&LeaseExecInputs {
                code: 0x8000_0002,
                ..base
            }),
            vec![S::Arm1Submit, S::SharedTail]
        );
        // 臂3：计数>0 走双冲刷／≤0 跳
        let a3 = LeaseExecInputs {
            code: 0x8000_0004,
            flush_count: 3,
            ..base
        };
        assert_eq!(
            lease_exec_plan(&a3),
            vec![
                S::SixArgPrepare,
                S::SixArgCall,
                S::FlushCountGate,
                S::FlushCtxCall,
                S::FlushSelfCall,
                S::SharedTail
            ]
        );
        assert_eq!(
            lease_exec_plan(&LeaseExecInputs {
                flush_count: -1,
                ..a3
            }),
            vec![
                S::SixArgPrepare,
                S::SixArgCall,
                S::FlushCountGate,
                S::SharedTail
            ]
        );
        // 臂4：cl==0 直落；域门≠0 走 6530；==0 续走臂5 语义
        assert_eq!(
            lease_exec_plan(&LeaseExecInputs {
                code: 0x8000_0005,
                task_type: 5,
                ..base
            }),
            vec![S::SharedTail]
        );
        assert_eq!(
            lease_exec_plan(&LeaseExecInputs {
                code: 0x8000_0005,
                task_type: 9,
                domain_nonzero: true,
                ..base
            }),
            vec![S::DomainGate, S::Arm4bCall, S::SharedTail]
        );
        assert_eq!(
            lease_exec_plan(&LeaseExecInputs {
                code: 0x8000_0005,
                task_type: 9,
                domain_nonzero: false,
                arm5_eq1: false,
                ..base
            }),
            vec![S::DomainGate, S::Arm5Query, S::SharedTail]
        );
        // 臂6：六参后直落公共收尾
        assert_eq!(
            lease_exec_plan(&LeaseExecInputs {
                code: 0x8000_0007,
                ..base
            }),
            vec![S::SixArgPrepare, S::SixArgCall, S::SharedTail]
        );
    }

    /// owner_pre 计划形状：72f0 支跳过 TailArg73e0（机读精化形）；v==0 支直达域门；
    /// 78e0/73b0/fallthrough 支走完整共享尾。
    #[test]
    fn owner_pre_plan_shapes() {
        use OwnerPreStep as S;
        // v==0：EnterLock→StateGate→域门→对象→Exit→返 0（无 lookup·无共享尾前段）
        assert_eq!(
            owner_pre_plan(0, false, false, false),
            vec![
                S::EnterLock,
                S::StateGate,
                S::DomainGate7ae0,
                S::ObjPairRelease,
                S::ExitLock,
                S::ReturnZero
            ]
        );
        // v∈[2,4]：72f0→Call0310（跳过 TailArg73e0）
        assert_eq!(
            owner_pre_plan(3, false, false, false),
            vec![
                S::EnterLock,
                S::StateGate,
                S::Cln72f0,
                S::Call0310,
                S::DomainGate7ae0,
                S::ObjPairRelease,
                S::ExitLock,
                S::ReturnZero
            ]
        );
        // v∈[7,8]：78e0→TailArg73e0→Call0310
        let p = owner_pre_plan(8, false, false, false);
        assert!(matches!(
            p.as_slice(),
            [
                S::EnterLock,
                S::StateGate,
                S::Cln78e0,
                S::TailArg73e0,
                S::Call0310,
                ..
            ]
        ));
        // v==0xb：73b0→TailArg73e0→Call0310
        let p = owner_pre_plan(0xb, false, false, false);
        assert!(matches!(
            p.as_slice(),
            [
                S::EnterLock,
                S::StateGate,
                S::Cln73b0,
                S::TailArg73e0,
                S::Call0310,
                ..
            ]
        ));
        // fallthrough（v=1）：TailArg73e0→Call0310
        let p = owner_pre_plan(1, false, false, false);
        assert!(matches!(
            p.as_slice(),
            [S::EnterLock, S::StateGate, S::TailArg73e0, S::Call0310, ..]
        ));
        // lookup 门：非零支插入 TaskLookupCall＋ClearLookupSlot
        let p = owner_pre_plan(0, true, false, false);
        assert!(matches!(
            p.as_slice(),
            [
                S::EnterLock,
                S::TaskLookupCall,
                S::ClearLookupSlot,
                S::StateGate,
                ..
            ]
        ));
    }
}
