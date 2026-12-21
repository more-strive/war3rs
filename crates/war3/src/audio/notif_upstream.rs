//! JASS 通知链上游宿主带五体转录模型（E-0291 取证注记五十一＋五十四；audio 台账
//! 轮 113 落码 AUDIO-FWDPAD-W 第 2 刀·tr-audio 可写刀⑦·纯模型层）。
//!
//! ① 定位：通知链上游宿主带——`0x6f0f23b0`（CRlAgent/CAgentBaseAbs/
//!    CLinkedList<CRlAgent@NIpse> 三表 slot4(+0x10) 虚方法·静态代码零调用＝运行期
//!    虚调入口）＝旗 bit24 写＋族体四派发（[`super::notif_fwdpad`] 承⑥）＋四转发
//!    分发＋容器逆序遍历＋双链摘除＋四域清零＋收尾释放的**域清扫编排核**；四伴体
//!    `0x6f0f2d30`（四转发分发）／`0x6f0f2dd0`（容器逆序遍历·逐元素 slot4 虚调）／
//!    `0x6f0f2420`（摘除＋数组段删除＝CRlAgentDef 族 slot4）／`0x6f0f2380`（会话
//!    注册＝CRlAgentDef 族 slot3）。派发终端承⑥（族体四 const=1→转发垫→
//!    [[mgr+0x254]]＝[`super::notif_fwdpad::family_dispatch`] 单源复用）。
//! ② 证据锚：
//!    - 注记五十一（`docs/evidence/e0291.md`·audio 台账轮 110·AUDIO-23B0-EV
//!      d37b6e357）：0x6f0f23b0 own-body 30 条 SEQ＋census 三通道 E8=0/E9=0/dw=3
//!      三虚表槽 COL/TD 机读归容＋四站窗＋邻域带钉＋链 join。
//!    - 注记五十四（轮 111·AUDIO-2D30-EV da74b93ef）：0x6f0f2d30 21 条／
//!      0x6f0f2dd0 34 条／0x6f0f2420 31 条／0x6f0f2380 13 条 own-body 全 SEQ＋
//!      census＋邻域带九体＋0x6f960f54 锚区勘正候选（CRlAgentDef/CLinkedList
//!      双真表 slot3/4 机读定谳）。
//!    - 摘要：`evidence/summaries/e0291-23b0-ev.txt`（64/64·sha256
//!      `10cee6caa41450ef00ca60cd8072c328229d76f5f23bb44e4c50f74739be2d8c`）／
//!      `e0291-2d30-ev.txt`（136/136·sha256
//!      `b2b5c0cc98e5a08d5a59e6e40ab70b847745ecfbf324a045d9c4bc4aa4100056`）；
//!      探针 `probe_audio_23b0_ev.py`/`probe_audio_2d30_ev.py`（SEQ 机读源·双跑
//!      同哈希 --check 复跑 PASS）。
//!    - 既档 join：轮 106 体 B 0x6f035cc0 数组段删除原语（[`FN_SEG_DELETE`]＝
//!      [`super::notif_fwdpad::FN_CHAIN_SEG_DELETE`] 单源）＋轮 108 mgr 单例
//!      [0x6fbc5fb0]＋e0231:397 s17/s18＋blight-ev4:1079（0x6f0f2350 slot3 既档）
//!      ＋e0211:232/e0278:929/1032（slot3/slot17 谱）。
//! ③ 机械转录：五体 thiscall 原语逐句（[`UPSTREAM_PINS`] 钉表＋各转录函数按 SEQ
//!    站序落码）——23b0 站序＝旗 bit24 写→族体四派发（i4 push 0·i6 call，与
//!    [`super::notif_fwdpad::FN_FAM_CONST1`] 站 0x6f0f23bf 单源 join）→四转发分发
//!    →容器遍历→双链摘除**有门形**（{+4,+8} 非零门各一）→四域清零站序 {+4,+8,
//!    +0x50,+0x54}→收尾释放（0x6f109f90）；2420＝旗写→双链摘除**无门直挂形**（与
//!    23b0 机械形差如实）→0x6f0f38f0→[esi+0x124] 非零门→段删除 (this+0x108,0,
//!    [esi+0x124])＝轮 106 B 原语 join→收尾释放；2d30＝四同形转发 {push esi·
//!    mov ecx,edi·call X}×4→{2ca0,2cd0,2d00,2c70}；2dd0＝帧外 prologue·裸 ret＝
//!    count 空门→count−1 clamp→逆序逐元素非零门→`call [vt+0x10]`＝slot4 签名
//!    同形逐元素虚调（元素类运行期归属 UNPROVEN）→出口 count 重读非零门→收尾
//!    批量 (this+0x58,0,count)；2380＝0x6f109f60→mgr 单例读→mgr+0x25c 注册。
//!    摘除形对邻对象写站＝事件承载（模型不持邻对象镜像）。
//! ④ 未决/UNPROVEN（不补猜）：
//!    - [esi+0x4c] bit24 旗域写方语义＝注册域窗沿留（两体 i4/i5 同形写站·模型
//!      只承载 `flags_4c |= 0x0100_0000` 位形）。
//!    - 体 B 元素类运行期归属 UNPROVEN（`call [vt+0x10]` 槽位形机读·分发走
//!      [`UpstreamEvent::ElementSlot4`] 事件＋替身）。
//!    - 运行期虚调分发通道（三表 slot4 进入通道）＝他机承原样。
//!    - 双链域 {+4,+8}／清零域 {+0x50,+0x54}／子树域 +0x108／待删数域 +0x124／
//!      注册域 mgr+0x25c 的业务语义＝注册域窗沿留（模型按偏移域词承载不解释）。
//!    - 收尾族 callee {0x6f109f90/0x6f109f60/0x6f0f38f0/0x6f0f3180/0x6f0f33c0}
//!      own-body＝按需域窗承原样（注记五十四 沿留⑨）——其中四 callee＋交错对
//!      元素删除已于轮 119 闭合＝[`TAIL_PINS`]＋转录函数族（见下方「收尾族」
//!      分区；0x6f109f90 仍承原样＝注记六十四 域窗）。
//! ⑤ 承载边界：宿主对象自身域＝[`HostMirror`] 可写镜像（+偏移注记）；邻对象写
//!    站（摘除形 [p+8]/[n+4]）＝[`UpstreamEvent::LinkRewrite`] 事件承载；mgr
//!    单例＝显式入参（同⑥承载形）；无进程级单源（零引擎全局写站·除摘除对邻
//!    对象站外全部站内）。

use super::drain_circ::{BITGATE_PINS, FN_BITGATE14, FN_BITGATE15};
use super::notif_fwdpad::{
    family_dispatch, FamilyPin, FwdpadHooks, FAMILY_PINS, FN_FAM_CONST1, FN_HOST_23B0, IAT_MEMMOVE,
    MGR_PTR_SLOT,
};

// ---------------------------------------------------------------------------
// 地址锚（机读；注记五十一/五十四）
// ---------------------------------------------------------------------------

/// 四转发分发体 `FUN_6f0f2d30`（46B/21 ret_cc2·四同形转发）。
pub const FN_FWD_DISPATCH: u32 = 0x6f0f_2d30;
/// 容器逆序遍历体 `FUN_6f0f2dd0`（69B/34 ret_cc11·逐元素 slot4 虚调）。
pub const FN_WALK_REVERSE: u32 = 0x6f0f_2dd0;
/// 摘除＋数组段删除体 `FUN_6f0f2420`（96B/31 seamless·CRlAgentDef 族 slot4）。
pub const FN_REMOVE_SEGDEL: u32 = 0x6f0f_2420;
/// 会话注册体 `FUN_6f0f2380`（37B/13 ret_cc11·CRlAgentDef 族 slot3）。
pub const FN_SESSION_REGISTER: u32 = 0x6f0f_2380;
/// 四转发 callee {0x6f0f2ca0/0x6f0f2cd0/0x6f0f2d00/0x6f0f2c70}（体 A SEQ 站序）。
pub const FWD_CALLEES: [u32; 4] = [0x6f0f_2ca0, 0x6f0f_2cd0, 0x6f0f_2d00, 0x6f0f_2c70];
/// 收尾批量 callee `FUN_6f0f33c0`（92B/41 ret 8·(this+0x58,0,count) 形）。
pub const FN_TAIL_BATCH: u32 = 0x6f0f_33c0;
/// ④体 callee `FUN_6f0f38f0`（69B/35 ret 4 机读）。
pub const FN_CALL_38F0: u32 = 0x6f0f_38f0;
/// 数组段删除原语 `FUN_6f035cc0`（轮 106 体 B·91B/42 ret 8·
/// [`super::notif_fwdpad::FN_CHAIN_SEG_DELETE`] 同址单源）。
pub const FN_SEG_DELETE: u32 = super::notif_fwdpad::FN_CHAIN_SEG_DELETE;
/// 收尾释放 callee `FUN_6f109f90`（82B/24 ret 4 机读）。
pub const FN_RELEASE: u32 = 0x6f10_9f90;
/// ⑤体首 callee `FUN_6f109f60`（41B/13 ret 4·0x6f109 系兄弟）。
pub const FN_CALL_109F60: u32 = 0x6f10_9f60;
/// 会话注册 callee `FUN_6f0f3180`（32B/13 seamless ret 4·mgr+0x25c 域）。
pub const FN_REGISTER_3180: u32 = 0x6f0f_3180;
/// mgr 注册容器偏移 +0x25c（⑤体 i8 lea 机读）。
pub const MGR_REG_CONTAINER_OFF: u32 = 0x25c;
/// 旗 bit24 写值 0x01000000（23b0 i5／2420 i4 同形站 `or [esi+0x4c],0x1000000`）。
pub const FLAG_BIT24: u32 = 0x0100_0000;

/// 0x6f0f23b0 三虚表槽 slot4(+0x10)（census dw=3·COL/TD 机读归容）。
pub const VT_23B0_SLOTS: [(u32, u32, &'static str); 3] = [
    (0x6f95_2844, 0x6f95_2834, "CRlAgent@NIpse（COL 0x6fa6c2d0）"),
    (0x6f95_289c, 0x6f95_288c, "CAgentBaseAbs（COL 0x6fa6c50c）"),
    (
        0x6f96_0de4,
        0x6f96_0dd4,
        "CLinkedList<CRlAgent@NIpse>（COL 0x6fa71a40）",
    ),
];
/// CRlAgentDef@NIpse 真表（0x6f960f54 勘正候选定谳＝slot3/4 成对谱族形）。
#[allow(non_upper_case_globals)] // 名内嵌 RTTI 类名 CRlAgentDef 原版拼写（小写 l），保留证据写法
pub const VT_CRlAGENTDEF: (u32, u32, u32, u32) = (
    0x6f96_0e34, // vt 起
    0x6f96_0e7c, // vt 末
    0x6f0f_2380, // slot3(+0xc)
    0x6f0f_2420, // slot4(+0x10)
);
/// CLinkedList<CRlAgentDef@NIpse> 真表（slot3/4 同值）。
#[allow(non_upper_case_globals)] // 同上：内嵌 RTTI 类名 CRlAgentDef 原版拼写
pub const VT_LINKEDLIST_CRlAGENTDEF: (u32, u32, u32, u32) =
    (0x6f96_0f8c, 0x6f96_0fd4, 0x6f0f_2380, 0x6f0f_2420);
/// 23b0 出站四站（注记五十一 S3 站窗机读）。
pub const HOST_CALL_SITES: [(u32, u32); 4] = [
    (0x6f0f_23bf, FN_FAM_CONST1), // i6 call 0x6f0f3560（族体四唯一 e8 站·承⑥）
    (0x6f0f_23c8, FN_FWD_DISPATCH), // i9 call 体 A
    (0x6f0f_23cf, FN_WALK_REVERSE), // i11 call 体 B
    (0x6f0f_2409, FN_RELEASE),    // i26 call 0x6f109f90
];

// ---------------------------------------------------------------------------
// 钉表（extent/尾形；注记五十一 S1/S5＋注记五十四 S1/S3/S8/S9/S6 机读）
// ---------------------------------------------------------------------------

/// 一条五体 extent 钉。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpstreamPin {
    /// 体名（转录函数对位）。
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
    /// 体 sha256（机读）。
    pub sha256: &'static str,
}

/// 五体钉表（23b0／体 A／体 B／④体／⑤体）。
pub const UPSTREAM_PINS: [UpstreamPin; 5] = [
    UpstreamPin {
        name: "host_23b0",
        start: FN_HOST_23B0,
        size: 99,
        count: 30,
        kind: "ret_cc13",
        pre_cc: 11,
        sha256: "7fa9a39fcb8101cacd1e20f0d958122fd405b0d1d1766acc30d9c7e3fb5d8367",
    },
    UpstreamPin {
        name: "fwd_dispatch",
        start: FN_FWD_DISPATCH,
        size: 46,
        count: 21,
        kind: "ret_cc2",
        pre_cc: 1,
        sha256: "69c676e0755a856c4bc4df7d2402a4606f8b66b82319a825e828a539887f83f6",
    },
    UpstreamPin {
        name: "walk_reverse",
        start: FN_WALK_REVERSE,
        size: 69,
        count: 34,
        kind: "ret_cc11",
        pre_cc: 8,
        sha256: "5b4fec54f3a83ec063be26da1defb109445979114b69f189546a72aaff3b6cae",
    },
    UpstreamPin {
        name: "remove_segdel",
        start: FN_REMOVE_SEGDEL,
        size: 96,
        count: 31,
        kind: "ret_seamless_prologue",
        pre_cc: 13,
        sha256: "341fba786dbbba3cb65d5cf6e2dabcc73c0c97bfb23eefa9fef37077e3eca85e",
    },
    UpstreamPin {
        name: "session_register",
        start: FN_SESSION_REGISTER,
        size: 37,
        count: 13,
        kind: "ret_cc11",
        pre_cc: 5,
        sha256: "3eb54561ae11567734c6bd144093085c5df803a582bc6142acd144629e522807",
    },
];

/// 一条邻域带体钉（注记五十四 S6 九体同带复读）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BandPin {
    /// 起址。
    pub start: u32,
    /// 体长。
    pub size: u32,
    /// 指令数。
    pub count: u32,
    /// 尾形。
    pub kind: &'static str,
}

/// 邻域带九体钉（0x6f0f2c7/2d 段·S6 机读复读）。
pub const BAND_PINS: [BandPin; 9] = [
    BandPin {
        start: 0x6f0f_2c70,
        size: 41,
        count: 20,
        kind: "ret_cc7",
    },
    BandPin {
        start: 0x6f0f_2ca0,
        size: 47,
        count: 20,
        kind: "ret_cc1",
    },
    BandPin {
        start: 0x6f0f_2cd0,
        size: 47,
        count: 20,
        kind: "ret_cc1",
    },
    BandPin {
        start: 0x6f0f_2d00,
        size: 47,
        count: 20,
        kind: "ret_cc1",
    },
    BandPin {
        start: FN_FWD_DISPATCH,
        size: 46,
        count: 21,
        kind: "ret_cc2",
    },
    BandPin {
        start: 0x6f0f_2d60,
        size: 34,
        count: 14,
        kind: "ret_cc14",
    },
    BandPin {
        start: 0x6f0f_2d90,
        size: 56,
        count: 21,
        kind: "ret_cc8",
    },
    BandPin {
        start: FN_WALK_REVERSE,
        size: 69,
        count: 34,
        kind: "ret_cc11",
    },
    BandPin {
        start: 0x6f0f_2e20,
        size: 30,
        count: 14,
        kind: "ret_cc2",
    },
];

// ---------------------------------------------------------------------------
// 转录模型（镜像＋注入面＋五体）
// ---------------------------------------------------------------------------

/// 宿主对象自身域镜像（五体读写面·+偏移注记；域业务语义＝注册域窗沿留不解释）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HostMirror {
    /// +0x04 双链前指（23b0 i12 装载／i21 清零）。
    pub link_prev: u32,
    /// +0x08 双链后指（23b0 i13 装载／i23 清零）。
    pub link_next: u32,
    /// +0x4c 旗域（bit24 写站·语义 UNPROVEN）。
    pub flags_4c: u32,
    /// +0x50 清零域（23b0 i24）。
    pub clear_50: u32,
    /// +0x54 清零域（23b0 i25）。
    pub clear_54: u32,
    /// +0x64 数组基域（体 B i12 读）。
    pub arr_base: u32,
    /// +0x74 计数域（体 B i3/i6/i23 读）。
    pub count_74: u32,
    /// +0x108 子树基域（④体 i19 lea 读）。
    pub subtree_108: u32,
    /// +0x124 待删数域（④体 i18 读）。
    pub pend_124: u32,
    /// +0x1c 节点域（0x6f109f90 i8 读／i12 清零；bit24 旗域写方语义同注册
    /// 域窗沿留）。
    pub node_1c: u32,
    /// +0x20 节点域（0x6f109f90 i13 读／i17 清零）。
    pub node_20: u32,
}

/// 一次上游带站序的可观察事件（未证语义＝事件承载不解释）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpstreamEvent {
    /// 四转发分发 callee 调用（体 A·(callee, this, arg) 形）。
    FwdCall(u32),
    /// 体 B 逐元素 slot4(+0x10) 虚调（元素类运行期归属 UNPROVEN）。
    ElementSlot4(u32),
    /// 收尾批量 0x6f0f33c0（ecx=this+0x58·栈参 (0,count)）。
    TailBatch {
        container: u32,
        stack0: u32,
        count: u32,
    },
    /// 摘除形对邻对象写站（obj, off, val·模型不持邻对象镜像）。
    LinkRewrite { obj: u32, off: u32, val: u32 },
    /// 0x6f0f38f0 调用（this, arg）。
    Call38F0 { this: u32, arg: u32 },
    /// 数组段删除 0x6f035cc0（轮 106 B 原语·(子树, 起, 数)）。
    SegDelete { base: u32, start: u32, count: u32 },
    /// 0x6f109f90 收尾释放（this, arg）。
    Release { this: u32, arg: u32 },
    /// 0x6f109f60 调用（this, arg）。
    Call109F60 { this: u32, arg: u32 },
    /// 0x6f0f3180 会话注册（mgr+0x25c 容器, this）。
    SessionRegister { container: u32, this: u32 },
    /// 终收体位门孪生 bit15 调用（0x6f10afe0·ecx=this 直传无门直呼形）。
    BitGate15(u32),
    /// 终收体位门孪生 bit14 调用（0x6f10af80·ecx=this 直传形）。
    BitGate14(u32),
    /// 终收体节点 bit16 读改写站（obj, off, mask＝or 站·非绝对写站）。
    NodeBitOr { obj: u32, off: u32, mask: u32 },
    /// 终收转发 0x6f1a7790（this, arg·extent 登记替身承载）。
    FinalCall7790 { this: u32, arg: u32 },
}

/// 注入面（元素读替身＋未证语义原语替身＋事件记录；mgr 单例与派发终端走
/// [`FwdpadHooks`] 承⑥）。
pub struct UpstreamHooks<'a> {
    /// 元素指针读替身 (数组基, 下标)→元素指针（体 B [eax+esi*4] 站）。
    pub elem_at: &'a mut dyn FnMut(u32, u32) -> u32,
    /// 体 B 逐元素 slot4 虚调替身（非零元素·`call [vt+0x10]` 槽位形）。
    pub element_slot4: &'a mut dyn FnMut(u32),
    /// 四转发 callee 替身 (callee, this, arg)。
    pub fwd_callee: &'a mut dyn FnMut(u32, u32, u32),
    /// 0x6f0f38f0 替身 (this, arg)。
    pub call_38f0: &'a mut dyn FnMut(u32, u32),
    /// 数组段删除替身 (子树, 起, 数)→返值（轮 106 B 原语·返 1 成功形）。
    pub seg_delete: &'a mut dyn FnMut(u32, u32, u32) -> u32,
    /// 0x6f109f90 替身 (this, arg)。
    pub release: &'a mut dyn FnMut(u32, u32),
    /// 0x6f109f60 替身 (this, arg)。
    pub call_109f60: &'a mut dyn FnMut(u32, u32),
    /// 0x6f0f3180 替身 (容器, this)。
    pub register_3180: &'a mut dyn FnMut(u32, u32),
    /// 位门孪生 bit15 替身 (this)（0x6f10afe0·[`super::drain_circ::BITGATE_PINS`]
    /// extent 单源 join·own-body 替身承载）。
    pub bit_gate_15: &'a mut dyn FnMut(u32),
    /// 位门孪生 bit14 替身 (this)（0x6f10af80·同上单源）。
    pub bit_gate_14: &'a mut dyn FnMut(u32),
    /// 终收转发替身 (this, arg)（0x6f1a7790·extent 登记承原样）。
    pub call_7790: &'a mut dyn FnMut(u32, u32),
    /// 事件记录。
    pub events: &'a mut Vec<UpstreamEvent>,
}

/// 族体四钉（承⑥单源 join＝[`FN_FAM_CONST1`] 行）。
fn fam_const1_pin() -> &'static FamilyPin {
    FAMILY_PINS
        .iter()
        .find(|p| p.start == FN_FAM_CONST1)
        .expect("notif_fwdpad FAMILY_PINS contains fam_const1")
}

/// 宿主 `0x6f0f23b0` 转录（SEQ 30 条·注记五十一 S2/S2b）：thiscall 单栈参。
///
/// 站序＝i5 旗 bit24 写→i4/i6 族体四派发（[`family_dispatch`] 承⑥·tail_arg=0）
/// →i7/i9 四转发分发（arg=0）→i10/i11 容器逆序遍历→i12–i19 双链摘除**有门形**
/// （{+4,+8} 非零门各一·邻对象写站事件承载）→i20 push 栈参→i21/i23/i24/i25 四域
/// 清零站序 {+4,+8,+0x50,+0x54}→i26 收尾释放（0x6f109f90）。ret 4。
pub fn host_23b0(
    this: u32,
    st: &mut HostMirror,
    arg: u32,
    up: &mut UpstreamHooks,
    fwd: &mut FwdpadHooks,
) {
    st.flags_4c |= FLAG_BIT24; // i5 or [esi+0x4c],0x1000000
                               // i4 push 0 ＋ i6 call 0x6f0f3560＝族体四（承⑥·站 0x6f0f23bf）
    family_dispatch(this, 0, fam_const1_pin(), fwd);
    // i7 push 0 ＋ i9 call 0x6f0f2d30（thiscall (esi,0)）
    fwd_dispatch(this, 0, up);
    // i10 mov ecx,esi ＋ i11 call 0x6f0f2dd0（thiscall (esi)）
    walk_reverse(this, st, up);
    // i12–i19 双链摘除有门形（邻对象写站＝事件承载）
    let (p, n) = (st.link_prev, st.link_next); // i12/i13 装载
    if p != 0 {
        up.events.push(UpstreamEvent::LinkRewrite {
            obj: p,
            off: 8,
            val: n,
        }); // i14–i16
    }
    if n != 0 {
        up.events.push(UpstreamEvent::LinkRewrite {
            obj: n,
            off: 4,
            val: p,
        }); // i17–i19
    }
    // i20 push [ebp+8]（i26 栈参装填）＋i21–i25 四域清零站序
    st.link_prev = 0; // i21
    st.link_next = 0; // i23
    st.clear_50 = 0; // i24
    st.clear_54 = 0; // i25
    up.events.push(UpstreamEvent::Release { this, arg }); // i26 call 0x6f109f90
    (up.release)(this, arg);
}

/// 四转发分发体 [`FN_FWD_DISPATCH`] 转录（SEQ 21 条·注记五十四 S2/S2b）：
/// thiscall 双参 (ecx=this, arg1)＝四同形转发 {push arg1·mov ecx,this·call X}×4
/// →{2ca0,2cd0,2d00,2c70}（SEQ 站序）·ret 4。四 callee own-body＝族域窗承原样
/// （替身承载）。
pub fn fwd_dispatch(this: u32, arg: u32, up: &mut UpstreamHooks) {
    for &callee in FWD_CALLEES.iter() {
        up.events.push(UpstreamEvent::FwdCall(callee)); // call X 站序
        (up.fwd_callee)(callee, this, arg);
    }
}

/// 容器逆序遍历体 [`FN_WALK_REVERSE`] 转录（SEQ 34 条·注记五十四 S4/S4b）：
/// thiscall 单参无栈参·裸 ret。count 空门（je→直跳出口·零批量）→count−1 clamp
/// 形（守门于 count≥1 恒不触发·机读如实）→逆序逐元素：非零门→`call [vt+0x10]`
/// ＝slot4 签名同形虚调（元素类 UNPROVEN＝替身）→出口 count 重读非零门→收尾
/// 批量 (this+0x58, 0, count)。
pub fn walk_reverse(this: u32, st: &mut HostMirror, up: &mut UpstreamHooks) {
    let count = st.count_74; // i3 [edi+0x74]
    if count == 0 {
        return; // i4/i5 空门 je→出口（零遍历零批量）
    }
    let mut i = count - 1; // i6/i7（count≥1→clamp 守门恒不触发·机读形如实）
    let base = st.arr_base; // i12 [edi+0x64]
    loop {
        // i13 逐元素 [eax+esi*4]（读替身）＋i14/i15 非零门
        let elem = (up.elem_at)(base, i);
        if elem != 0 {
            // i16 eax=[ecx]=元素 vt＋i17/i18 push 0·call [eax+0x10]＝slot4 形
            up.events.push(UpstreamEvent::ElementSlot4(elem));
            (up.element_slot4)(elem);
        }
        if i == 0 {
            break; // i19/i20 test esi/je 退
        }
        i -= 1; // i21 dec＋i22 jmp 回环
    }
    let count2 = st.count_74; // i23 出口重读 [edi+0x74]
    if count2 != 0 {
        // i24–i29 push count·push 0·lea ecx,[edi+0x58]·call 0x6f0f33c0
        up.events.push(UpstreamEvent::TailBatch {
            container: this.wrapping_add(0x58),
            stack0: 0,
            count: count2,
        });
    }
}

/// 摘除＋数组段删除体 [`FN_REMOVE_SEGDEL`] 转录（SEQ 31 条·注记五十四 S8/S8b）：
/// thiscall 单栈参。旗 bit24 写→双链摘除**无门直挂形**（与 23b0 有门形机械形差
/// 如实·邻对象写站事件承载）→push 栈参→{+4,+8} 清零→0x6f0f38f0→[esi+0x124]
/// 非零门→段删除 (this+0x108, 0, [esi+0x124])＝轮 106 B 原语 join→收尾释放。
/// ret 4。
pub fn remove_segdel(this: u32, st: &mut HostMirror, arg: u32, up: &mut UpstreamHooks) {
    st.flags_4c |= FLAG_BIT24; // i4 or [esi+0x4c],0x1000000
                               // i5–i12 双链摘除无门直挂形
    let (p, n) = (st.link_prev, st.link_next); // i5/i6 装载
    up.events.push(UpstreamEvent::LinkRewrite {
        obj: p,
        off: 8,
        val: n,
    }); // i7–i9 无门
    up.events.push(UpstreamEvent::LinkRewrite {
        obj: n,
        off: 4,
        val: p,
    }); // i10–i12 无门
        // i13 push [ebp+8]（两栈参装填）＋i15/i16 {+4,+8} 清零
    st.link_prev = 0; // i15
    st.link_next = 0; // i16
    up.events.push(UpstreamEvent::Call38F0 { this, arg }); // i17 call 0x6f0f38f0
    (up.call_38f0)(this, arg);
    let pend = st.pend_124; // i18 [esi+0x124]
    if pend != 0 {
        // i19 lea ecx,[esi+0x108]＋i20/i21 门＋i22/i23 (子树,0,pend)
        let subtree = this.wrapping_add(0x108);
        up.events.push(UpstreamEvent::SegDelete {
            base: subtree,
            start: 0,
            count: pend,
        });
        (up.seg_delete)(subtree, 0, pend); // i24 call 0x6f035cc0（轮 106 B join）
    }
    up.events.push(UpstreamEvent::Release { this, arg }); // i27 call 0x6f109f90
    (up.release)(this, arg);
}

/// 会话注册体 [`FN_SESSION_REGISTER`] 转录（SEQ 13 条·注记五十四 S9/S9b）：
/// thiscall 单栈参。0x6f109f60(this,arg)→mgr 单例读（[0x6fbc5fb0]·轮 108 既钉
/// join）→0x6f0f3180(mgr+0x25c, this)＝mgr+0x25c 域单参 thiscall 形。ret 4。
pub fn session_register(this: u32, arg: u32, mgr: u32, up: &mut UpstreamHooks) {
    up.events.push(UpstreamEvent::Call109F60 { this, arg }); // i3/i5
    (up.call_109f60)(this, arg);
    let container = mgr.wrapping_add(MGR_REG_CONTAINER_OFF); // i6/i8 lea [ecx+0x25c]
    up.events
        .push(UpstreamEvent::SessionRegister { container, this }); // i7/i9
    (up.register_3180)(container, this);
}

/// [`MGR_PTR_SLOT`] 再导出（⑤体 i6 mgr 单例读锚·承⑥单源）。
pub const MGR_SLOT: u32 = MGR_PTR_SLOT;

// ---------------------------------------------------------------------------
// 收尾族 own-body 转录（audio 台账轮 119 AUDIO-NOTIFTAIL-W·tr-audio 可写刀⑨
// 消费落码；E-0291 取证注记六十三〔c6e13253b·audio 轮 115〕＋摘要
// evidence/summaries/e0291-notif9-ev.txt〔109/109·sha256
// c079ac36e17d0d55f2c25d539eb0127e97f81ec792934a24fa6b92cd9687d49e〕＋探针
// probe_audio_notif9_ev.py〔109/109·sha256
// ec10774f92becfb326f3b509d4c2ff4f2aed06d4548069bffe7d9aa38e540bd9·SEQ 机读
// 源〕——收尾族四替身承载替换：0x6f0f33c0/0x6f0f38f0/0x6f109f60/0x6f0f3180
// 四 callee own-body 逐句转录＋交错对删除元素 0x6f105f10＋第二站宿主薄壳
// 0x6f0f3420；域词不猜·UNPROVEN 显式；沿留不自取＝{0x6f1a76f0/0x6f1205ce/
// 0x6f1a72f0/0x6f0f3160/0x6f0f2b80} own-body 逐句归域窗〔extent/机读锚本区
// 承载引用级〕、[arg+0x24] 节流载体域语义＋[0x6fbb81d4] 全域读值语义＝注册
// 域窗、体 B 元素类运行期归属＝他机承原样。）
// ---------------------------------------------------------------------------

/// 体 G `FUN_6f105f10`＝CDynTable<CSiRequest> 元素删除形（43B/18 ret_cc5·
/// 交错对数组元素·census dw 恰 1＝0x6f960f54）。
pub const FN_DYN_TABLE_DELETE: u32 = 0x6f10_5f10;
/// 第二站宿主薄壳清空包装体 `FUN_6f0f3420`（22B/9 ret_cc10·(this,0,cap)
/// 全段清空包装形·体 C census E8 第二站宿主）。
pub const FN_CLEAR_ALL_SHIM: u32 = 0x6f0f_3420;
/// 孪生体 `FUN_6f105f40`（43B/18 ret_cc5·与体 G 18 条 SEQ 逐位恒等·唯 call
/// 站偏移差 1 字节＝交错对数组相邻函数元素同模板实锤）。
pub const FN_TWIN_105F40: u32 = 0x6f10_5f40;
/// 体 F 次体 +0x50 转发垫 `FUN_6f0f31a0`（12B/5 jmp_tail_cc4·this+0x50 直传
/// ＝轮 112 +0x40 转发垫同族）。
pub const FN_INSERT_PAD_31A0: u32 = 0x6f0f_31a0;
/// 垫靶 `FUN_6f0f3160`（extent 锚·own-body 沿留不自取＝注记六十三 沿留④）。
pub const FN_PAD_TARGET_3160: u32 = 0x6f0f_3160;
/// 体 F 第二站宿主 `FUN_6f0f2b80`（51B/16 ret_cc13·与⑤体同编排形·extent＋
/// 站对齐既钉·own-body 逐句沿留不自取＝注记六十三 沿留⑤）。
pub const FN_INSERT_HOST_2B80: u32 = 0x6f0f_2b80;
/// 体 E 前置单参 callee `FUN_6f1a76f0`（153B/63 ret_cc7·extent 新登记·
/// own-body 逐句沿留不自取＝注记六十三 沿留①）。
pub const FN_CAL_76F0: u32 = 0x6f1a_76f0;
/// 体 G 析构链桩 callee `FUN_6f1a6fd0`（22B/7 裸 ret·两段虚表覆写析构形·
/// 全 SEQ 在档＝注记六十三 主面⑦）。
pub const FN_CAL_6FD0: u32 = 0x6f1a_6fd0;
/// 析构链桩内 callee `FUN_6f1a72f0`（extent 锚·own-body 沿留不自取＝注记
/// 六十三 沿留③）。
pub const FN_CAL_72F0: u32 = 0x6f1a_72f0;
/// 体 G 四参删除原语 callee `FUN_6f1205ce`（408B/70 ret_cc10·head8
/// ff25c8e5946f＝ff25 [`IAT_STORM_403`]＝Storm.dll!#403 走链·own-body 沿留
/// 不自取＝注记六十三 沿留②）。
pub const FN_CAL_05CE: u32 = 0x6f12_05ce;
/// 体 G 删除原语走链 IAT 槽 `0x6f94e5c8`＝Storm.dll!#403（head8 ff25 机读·
/// PE 导入表走链）。
pub const IAT_STORM_403: u32 = 0x6f94_e5c8;
/// 体 G 删除名 cstr `'delete'` 字面量地址 `0x6f950b70`（push 站机读）。
pub const STR_DELETE: u32 = 0x6f95_0b70;
/// 体 C memmove IAT 槽再导出（承⑥ [`IAT_MEMMOVE`] 单源·体 C i32
/// `call [0x6f94e46c]` 槽 join＝轮 106 体 B 同槽）。
pub const SEG_DEL_IAT_MEMMOVE: u32 = IAT_MEMMOVE;
/// 体 E 全域读槽 `0x6fbb81d4`（mov eax,[0x6fbb81d4]·值语义 UNPROVEN＝注册
/// 域窗沿留）。
pub const GLOBAL_READ_SLOT: u32 = 0x6fbb_81d4;
/// 析构链桩 D2 vt 覆写值 `0x6f964df8`（桩 i3 [esi]=D2 vt）。
pub const DTOR_D2_VT: u32 = 0x6f96_4df8;
/// 析构链桩基类 vt 覆写值 `0x6f952158`（桩 i5 [esi]=基类 vt）。
pub const DTOR_BASE_VT: u32 = 0x6f95_2158;

/// 一条收尾族体钉（extent/尾形/masked；注记六十三 S1/S4/S6/S9/S11 机读）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TailPin {
    /// 体名（转录函数对位）。
    pub name: &'static str,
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
    /// 前壁 cc 字节数。
    pub pre_cc: u32,
    /// 体 sha256（机读）。
    pub sha256: &'static str,
    /// 地址归一 masked sha256（机读·空串＝未钉）。
    pub masked: &'static str,
}

/// 收尾族五体钉表（体 C/D/E/F/G·注记六十三 机读零手抄）。
pub const TAIL_PINS: [TailPin; 5] = [
    TailPin {
        name: "seg_delete_range",
        start: FN_TAIL_BATCH, // 0x6f0f33c0＝体 C（轮 113 [`FN_TAIL_BATCH`] 同址单源）
        iend: 0x6f0f_341c,
        size: 92,
        count: 41,
        kind: "ret_cc4",
        pre_cc: 7,
        sha256: "0b71b0e70497be49705ed4e33b98efc6ae3a45cc22ca634e33b5fea65dabd196",
        masked: "fc9801ac1b67a9ba1b249c0b12f367d70105a03cbdf63f5d7766bca931f427c3",
    },
    TailPin {
        name: "broadcast_walk",
        start: FN_CALL_38F0, // 0x6f0f38f0＝体 D（轮 113 [`FN_CALL_38F0`] 同址单源）
        iend: 0x6f0f_3935,
        size: 69,
        count: 35,
        kind: "ret_cc11",
        pre_cc: 15,
        sha256: "1b409cf9f090977a5fda985760ff98c3d6b3babd0972379b07454bef784b2417",
        masked: "1b409cf9f090977a5fda985760ff98c3d6b3babd0972379b07454bef784b2417",
    },
    TailPin {
        name: "session_reset",
        start: FN_CALL_109F60, // 0x6f109f60＝体 E（轮 113 [`FN_CALL_109F60`] 同址单源）
        iend: 0x6f109_f89,
        size: 41,
        count: 13,
        kind: "ret_cc7",
        pre_cc: 6,
        sha256: "360d064f47ffd7e95980e0bf993b29012f8ebb52b6c99de425fc953bae0ee8b0",
        masked: "8ced1eef002b8abd88e1ef9a8007e44d2823527a3b979330e21c510b6585f407",
    },
    TailPin {
        name: "list_head_insert",
        start: FN_REGISTER_3180, // 0x6f0f3180＝体 F（轮 113 [`FN_REGISTER_3180`] 同址单源）
        iend: 0x6f0f_31a0,
        size: 32,
        count: 13,
        kind: "ret_seamless_prologue",
        pre_cc: 0,
        sha256: "d823eb8890a76309f574941f8feb8181b0762fe75c87191d10eab272cf259dc1",
        masked: "d823eb8890a76309f574941f8feb8181b0762fe75c87191d10eab272cf259dc1",
    },
    TailPin {
        name: "dyn_table_delete",
        start: FN_DYN_TABLE_DELETE,
        iend: 0x6f105_f3b,
        size: 43,
        count: 18,
        kind: "ret_cc5",
        pre_cc: 15,
        sha256: "9693bf1d9506932ed57f6899fb45f7d5023b94ba7d6e3ed88ade7f0941abcf04",
        masked: "e03dd4e7469d70b439c4313991c66137b94364b33040c9c5812684d90e37f100",
    },
];

/// 薄壳清空包装体 [`FN_CLEAR_ALL_SHIM`] extent 钉（注记六十三 主面②机读·
/// 无 pre_cc/masked 字段＝探针 HOST_C2 形如实）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShimPin {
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
    /// 体 sha256（机读）。
    pub sha256: &'static str,
}

/// 薄壳 [`FN_CLEAR_ALL_SHIM`] 钉（22B/9 ret_cc10）。
pub const SHIM_PIN: ShimPin = ShimPin {
    start: FN_CLEAR_ALL_SHIM,
    iend: 0x6f0f_3436,
    size: 22,
    count: 9,
    kind: "ret_cc10",
    sha256: "9bc82938307b4bc4e44797bdec11c7be59647d9ad28bdaf94aa1f4d0efd5b477",
};

/// CPrRelation@NIpse 虚表挂载（体 E census dw 恰 1＝0x6f9527d4 走链解码机读；
/// slot3=体 E／slot4=0x6f109f90〔轮 110 CALLEES 形机锚·own-body＝注记六十四
/// 域窗承原样〕＝slot3/4 成对谱族第三例；19 槽全表表形域窗沿留不自取——本表
/// 只承载探针 VT_PIN slots {0..9} 机读十槽＋base/COL/TD）。
pub const VT_CPRRELATION: (u32, u32, u32, [u32; 10]) = (
    0x6f95_27c8, // vt base
    0x6fa6_c42c, // COL
    0x6fb7_ad88, // TD（.?AVCPrRelation@NIpse@@）
    [
        0x6f03_a930, // slot0
        0x6f03_a510, // slot1
        0x6f03_a060, // slot2
        0x6f10_9f60, // slot3＝体 E（session_reset）
        0x6f10_9f90, // slot4（注记六十四 域窗承原样）
        0x6f03_a750, // slot5
        0x6f03_a830, // slot6
        0x6f03_a970, // slot7
        0x6f03_a450, // slot8
        0x6f10_a610, // slot9
    ],
);

/// 体 E census dw 槽（.rdata 0x6f9527d4＝vt+0xc＝slot3 挂载槽）。
pub const DW_SLOT_E: u32 = 0x6f95_27d4;
/// 体 G census dw 槽（.rdata 0x6f960f54＝轮 111 ANCHORPIN 交错对 2 函数元素
/// 既钉·COL 0x6fa7229c/TD 0x6fb7f378 CDynTable<CSiRequest> 归属承档）。
pub const DW_SLOT_G: u32 = 0x6f96_0f54;
/// 体 G 交错对归属（COL/TD 机读既档 join）。
pub const TWIN_PAIR_TYPES: (u32, u32) = (0x6fa7_229c, 0x6fb7_f378);

/// 一条 11 宿主谱钉（体 E census E8 站谱宿主 extent·注记六十三 主面⑤机读）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostEPin {
    /// 起址。
    pub start: u32,
    /// 体终点（排他）。
    pub iend: u32,
    /// 体长。
    pub size: u32,
    /// 指令数。
    pub count: u32,
    /// 尾形。
    pub kind: &'static str,
    /// 头 8 字节 hex（帧序族形）。
    pub head8: &'static str,
}

/// 11 宿主谱钉表（体 E E8 站谱宿主 extent 全钉·0x6f10b/d 段九宿主＋0x6f11dcb0
/// 一宿主＋0x6f0f2350 slot3 虚方法体＋0x6f0f2380 ⑤体·head8 全 558bec 帧序族形）。
pub const HOSTS_E11: [HostEPin; 11] = [
    HostEPin {
        start: 0x6f0f_2350,
        iend: 0x6f0f_237b,
        size: 43,
        count: 17,
        kind: "ret_cc5",
        head8: "558bec57ff75088b",
    },
    HostEPin {
        start: 0x6f0f_2380,
        iend: 0x6f0f_23a5,
        size: 37,
        count: 13,
        kind: "ret_cc11",
        head8: "558bec56ff75088b",
    },
    HostEPin {
        start: 0x6f10_b400,
        iend: 0x6f10_b43d,
        size: 61,
        count: 19,
        kind: "ret_cc3",
        head8: "558bec57ff75088b",
    },
    HostEPin {
        start: 0x6f10_b440,
        iend: 0x6f10_b486,
        size: 70,
        count: 27,
        kind: "ret_cc10",
        head8: "558bec83ec08568b",
    },
    HostEPin {
        start: 0x6f10_d0a0,
        iend: 0x6f10_d0c5,
        size: 37,
        count: 13,
        kind: "ret_cc11",
        head8: "558bec57ff75088b",
    },
    HostEPin {
        start: 0x6f10_d0d0,
        iend: 0x6f10_d121,
        size: 81,
        count: 28,
        kind: "ret_cc15",
        head8: "558bec568b750857",
    },
    HostEPin {
        start: 0x6f10_d6a0,
        iend: 0x6f10_d6ba,
        size: 26,
        count: 11,
        kind: "ret_cc6",
        head8: "558bec56ff75088b",
    },
    HostEPin {
        start: 0x6f10_d970,
        iend: 0x6f10_d9ab,
        size: 59,
        count: 23,
        kind: "ret_cc5",
        head8: "558bec568b750857",
    },
    HostEPin {
        start: 0x6f10_d9b0,
        iend: 0x6f10_d9fc,
        size: 76,
        count: 27,
        kind: "ret_cc4",
        head8: "558bec568b750857",
    },
    HostEPin {
        start: 0x6f10_da00,
        iend: 0x6f10_da36,
        size: 54,
        count: 21,
        kind: "ret_cc10",
        head8: "558bec568b750857",
    },
    HostEPin {
        start: 0x6f11_dcb0,
        iend: 0x6f11_dcca,
        size: 26,
        count: 10,
        kind: "ret_cc6",
        head8: "558bec56ff75088b",
    },
];

/// 体 E census E8 站谱（11 站·与 [`HOSTS_E11`] 逐行同宿主）。
pub const CEN_E_SITES: [u32; 11] = [
    0x6f0f_2359,
    0x6f0f_2389,
    0x6f10_b409,
    0x6f10_b44e,
    0x6f10_d0a9,
    0x6f10_d0db,
    0x6f10_d6a9,
    0x6f10_d97b,
    0x6f10_d9bb,
    0x6f10_da0b,
    0x6f11_dcb9,
];
/// 体 C census E8 站谱（恰 2＝{轮 111 体 B 尾站既档 join·B33C0 第二站}）。
pub const CEN_C_SITES: [u32; 2] = [0x6f0f_2e0c, 0x6f0f_3430];
/// 体 D census E8 站谱（恰 1＝唯一静态 caller·轮 111 ④体 i17 站既档 join）。
pub const CEN_D_SITES: [u32; 1] = [0x6f0f_2454];
/// 体 F census E8 站谱（恰 2＝{⑤体 i9 站既档 join·0x6f0f2b80 新站}）。
pub const CEN_F_SITES: [u32; 2] = [0x6f0f_239b, 0x6f0f_2ba9];

/// 收尾族 callee extent 登记钉（引用级承载·own-body 逐句沿留不自取）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalleeRegPin {
    /// 起址。
    pub start: u32,
    /// 体长（0＝extent 未钉·仅锚）。
    pub size: u32,
    /// 指令数（0＝未钉）。
    pub count: u32,
    /// 头 8 字节 hex（空串＝未钉）。
    pub head8: &'static str,
    /// 体 sha256（空串＝未钉）。
    pub sha256: &'static str,
}

/// 收尾族 callee 登记表（76F0/05CE extent 新钉＋6FD0 全 SEQ 在档＋72F0/3160
/// extent 锚·注记六十三 机读）。
pub const CALLEE_REG_PINS: [(&'static str, CalleeRegPin); 5] = [
    (
        "cal_76f0",
        CalleeRegPin {
            start: FN_CAL_76F0,
            size: 153,
            count: 63,
            head8: "558bec56578b7d08",
            sha256: "01b79beeae2f46a1cb5e3493c593724080d6be836bf47a5131d6488284cc5be4",
        },
    ),
    (
        "cal_05ce",
        CalleeRegPin {
            start: FN_CAL_05CE,
            size: 408,
            count: 70,
            head8: "ff25c8e5946fff25",
            sha256: "3f3ffcd44c9bfceab9ba83616531838562425f243bf107d3a841ab5dc338be0f",
        },
    ),
    (
        "cal_6fd0",
        CalleeRegPin {
            start: FN_CAL_6FD0,
            size: 22,
            count: 7,
            head8: "",
            sha256: "c6aab43a4af8175e33841aa1b257af3e8c1d8f7eea94d5568662ad68d8cc8e11",
        },
    ),
    (
        "cal_72f0",
        CalleeRegPin {
            start: FN_CAL_72F0,
            size: 0,
            count: 0,
            head8: "",
            sha256: "",
        },
    ),
    (
        "pad_target_3160",
        CalleeRegPin {
            start: FN_PAD_TARGET_3160,
            size: 0,
            count: 0,
            head8: "",
            sha256: "",
        },
    ),
];

/// 体 F 第二站宿主 [`FN_INSERT_HOST_2B80`] extent 钉（51B/16 ret_cc13·
/// own-body 逐句沿留不自取）。
pub const INSERT_HOST_2B80_PIN: (u32, u32, u32, u32, &'static str) =
    (FN_INSERT_HOST_2B80, 0x6f0f_2bb3, 51, 16, "ret_cc13");
/// 体 F 次体 +0x50 转发垫 [`FN_INSERT_PAD_31A0`] 钉（12B/5 jmp_tail_cc4·
/// this+0x50 直传·靶 [`FN_PAD_TARGET_3160`] extent 锚）。
pub const INSERT_PAD_31A0_PIN: (u32, u32, u32, u32, &'static str) =
    (FN_INSERT_PAD_31A0, 0x6f0f_31ac, 12, 5, "jmp_tail_cc4");
/// 孪生体 [`FN_TWIN_105F40`] 钉（43B/18 ret_cc5·体 G 同形·唯 call 站偏移差
/// 1 字节 {e885/e8b5}）。
pub const TWIN_105F40_PIN: (u32, u32, u32, u32, &'static str) =
    (FN_TWIN_105F40, 0x6f105_f6b, 43, 18, "ret_cc5");

// ---------------------------------------------------------------------------
// 收尾族镜像＋事件＋注入面＋转录函数族（SEQ 站序·注记六十三 主面①③④⑥⑦）
// ---------------------------------------------------------------------------

/// 体 C 容器域镜像（[`FN_TAIL_BATCH`] this {+0xc 数组基, +0x1c 容量}；薄壳
/// [`FN_CLEAR_ALL_SHIM`] 同容器形）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SegContainer {
    /// +0x0c 数组基域（体 C i24 读·薄壳不读）。
    pub base_0c: u32,
    /// +0x1c 容量域（体 C i6 读／i34 扣减·薄壳 i0 读）。
    pub cap_1c: u32,
}

/// 体 E 三域镜像（[`FN_CALL_109F60`] this {+0x44, +0x48, +0x4c} 重置站；域
/// 业务语义＝注册域窗沿留不解释）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResetMirror {
    /// +0x44 重置域←[0x6fbb81d4] 全域读值（体 E i7）。
    pub d44: u32,
    /// +0x48 重置域←0xffffffff（体 E i8）。
    pub d48: u32,
    /// +0x4c 重置域←0（体 E i9·与 [`HostMirror::flags_4c`] 同偏移异写站·
    /// bit24 旗域写方语义同注册域窗沿留）。
    pub flags_4c: u32,
}

/// 体 F 链头域镜像（[`FN_REGISTER_3180`] ecx {+8}·只读写首结点槽）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HeadCell {
    /// +0x08 首结点槽（体 F i4/i6 读·i10 写）。
    pub next_08: u32,
}

/// 体 F 结点镜像（[`FN_REGISTER_3180`] node {+4 prev, +8 next}·prev 存储
/// 链头域地址＝哨兵头形机读）。邻对象（旧首）写站＝事件承载不持邻镜像。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListNode {
    /// +0x04 前指（体 F i3 写＝链头域地址）。
    pub prev_04: u32,
    /// +0x08 后指（体 F i5 写＝旧首）。
    pub next_08: u32,
}

/// 一次收尾族站序的可观察事件（未证语义＝事件承载不解释）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TailEvent {
    /// 体 C memmove 搬移站（src/dst/size cdecl 形·`call [IAT_MEMMOVE]`）。
    MemMove {
        base: u32,
        src: u32,
        dst: u32,
        size: u32,
    },
    /// 体 D 逐结点 slot4(+0x10) 虚调（node·arg 每结点重入栈）。
    NodeSlot4 { node: u32, arg: u32 },
    /// 体 D 节流到达 call edi＝[arg+0x24] 载体无参调用（第 0x41 次）。
    ThrottleCall { target: u32 },
    /// 体 E 前置单参调用 [`FN_CAL_76F0`]（thiscall (this, arg)·ecx 未重载
    /// 直传形机读）。
    Call76F0 { this: u32, arg: u32 },
    /// 体 F 旧首.prev 写站（邻对象·obj=旧首·off=4·val=node 地址）。
    LinkRewrite { obj: u32, off: u32, val: u32 },
    /// 体 G 析构链桩 [`FN_CAL_6FD0`] 调用（桩内 [`FN_CAL_72F0`]＝沿留）。
    DtorStub { this: u32 },
    /// 体 G 四参删除原语 [`FN_CAL_05CE`] 调用 (this, 'delete', -1, 0)。
    DeleteCall {
        this: u32,
        name: u32,
        arg3: i32,
        arg4: u32,
    },
    /// 薄壳→体 C 全段清空组合站 (this, 0, cap)。
    SegDeleteCall {
        container: u32,
        start: u32,
        count: u32,
    },
}

/// 收尾族注入面（未证语义原语替身＋事件记录；零引擎全局写站＝无进程级
/// 单源承载）。
pub struct TailHooks<'a> {
    /// 体 C memmove 替身 (src, dst, size)（cdecl 形·[`IAT_MEMMOVE`] 槽）。
    pub memmove: &'a mut dyn FnMut(u32, u32, u32),
    /// 体 D 链头读替身 this→[this+0x58]（i14/i28 重读站）。
    pub chain_head: &'a mut dyn FnMut(u32) -> u32,
    /// 体 D 节流载体读替身 arg→[arg+0x24]（i11·域语义 UNPROVEN）。
    pub throttle_reader: &'a mut dyn FnMut(u32) -> u32,
    /// 体 D 结点 vt 读替身 node→[node]（i18）。
    pub node_vt: &'a mut dyn FnMut(u32) -> u32,
    /// 体 D 逐结点 slot4 替身 (node, arg)（`call [eax+0x10]` 槽位形·元素类
    /// 运行期归属＝他机承原样）。
    pub node_slot4: &'a mut dyn FnMut(u32, u32),
    /// 体 D 节流调用替身 (target)（i26 call edi·无参形）。
    pub throttle_call: &'a mut dyn FnMut(u32),
    /// 体 E 全域读替身 slot→值（i6 [`GLOBAL_READ_SLOT`]·值语义 UNPROVEN）。
    pub global_read: &'a mut dyn FnMut(u32) -> u32,
    /// 体 E 前置单参调用替身 (this, arg)（[`FN_CAL_76F0`]）。
    pub call_76f0: &'a mut dyn FnMut(u32, u32),
    /// 体 G 析构链桩替身 (this)（[`FN_CAL_6FD0`]）。
    pub dtor_stub: &'a mut dyn FnMut(u32),
    /// 体 G 四参删除原语替身 (this, name, arg3, arg4)（[`FN_CAL_05CE`]·
    /// Storm!#403 走链）。
    pub delete_call: &'a mut dyn FnMut(u32, u32, i32, u32),
    /// 事件记录。
    pub events: &'a mut Vec<TailEvent>,
}

/// 体 C [`FN_TAIL_BATCH`] 转录（SEQ 41 条·注记六十三 主面①）：thiscall 双参
/// (ecx=容器, start, count)·ret 8＝**数组段删除/收缩原语形**——容量域
/// [`SegContainer::cap_1c`]→start≥容量 jb 早退臂返 0→count clamp（esi=
/// cap−start 截断到容量尾）→尾部剩余 edx=(cap−start)−clamped→je 跳过搬移→
/// [`SegContainer::base_0c`] 数组基→`call [IAT_MEMMOVE]`（承⑥单源·轮 106
/// 体 B 同槽 join）＝memmove(src, dst, size) 三参 cdecl→容量域扣减 clamped
/// →mov eax,1 返 1。轮 111 体 B 出口 call(this+0x58, 0, count) 逐位 join＝
/// 清空 [0, count) 段形。
pub fn seg_delete_range(
    cont: &mut SegContainer,
    start: u32,
    count: u32,
    tail: &mut TailHooks,
) -> u32 {
    let cap = cont.cap_1c; // i6 [ebx+0x1c]
    if start >= cap {
        return 0; // i7/i8 jb 早退臂（i9–i13 返 0）
    }
    let mut clamped = count; // i15 [ebp+0xc]
    let end = start.wrapping_add(clamped); // i16 lea eax,[edi+esi]
    if end > cap {
        // i17/i18 jbe 直落；ja 侧 clamp
        clamped = cap - start; // i19/i20
    }
    let tail_elems = (cap - start) - clamped; // i21/i22
    if tail_elems != 0 {
        // i23 je 跳过搬移
        let base = cont.base_0c; // i24 [ebx+0xc]
        let size = tail_elems.wrapping_mul(4); // i25/i26
        let dst = base.wrapping_add(start.wrapping_add(clamped).wrapping_mul(4)); // i27–i29
        let src = base.wrapping_add(start.wrapping_mul(4)); // i30/i31
        tail.events.push(TailEvent::MemMove {
            base,
            src,
            dst,
            size,
        });
        (tail.memmove)(src, dst, size); // i32 call dword ptr [IAT_MEMMOVE]
    }
    cont.cap_1c -= clamped; // i34 [ebx+0x1c] -= esi
    1 // i35 mov eax,1
}

/// 薄壳清空包装体 [`FN_CLEAR_ALL_SHIM`] 转录（SEQ 9 条·注记六十三 主面②）：
/// thiscall 单参裸 ret 族形——容量读 [`SegContainer::cap_1c`]/test/jne→零臂
/// mov eax,1/ret＝返 1 空；非零臂 push cap/push 0/`call 0x6f0f33c0`＝
/// thiscall (this, 0, cap) 全段清空包装形（真体直连 [`seg_delete_range`]
/// 单源·[`TailEvent::SegDeleteCall`] 事件承载）。
pub fn clear_all_shim(this: u32, cont: &mut SegContainer, tail: &mut TailHooks) -> u32 {
    let cap = cont.cap_1c; // i0 [ecx+0x1c]
    if cap == 0 {
        return 1; // i1–i4 test/jne→零臂返 1 空
    }
    tail.events.push(TailEvent::SegDeleteCall {
        container: this,
        start: 0,
        count: cap,
    }); // i5–i8 push cap/push 0/call 体 C
    seg_delete_range(cont, 0, cap, tail) // i8 call 0x6f0f33c0 真体直连
}

/// 体 D [`FN_CALL_38F0`] 转录（SEQ 35 条·注记六十三 主面③）：thiscall 双参
/// (ecx=this, arg)·ret 4＝**通知广播遍历形**——arg 非零门→edi=[arg+0x24]
/// 域读（节流回调载体·域语义 UNPROVEN＝注册域窗沿留）→[ebx+0x58] 链头空门→
/// **重读形循环** {结点 vt [ecx]→push arg→`call [eax+0x10]`＝slot4(+0x10)
/// 签名同形逐结点虚调→edi 非零门→inc esi→cmp esi,0x40 节流门（第 0x41 次
/// 触发）→call edi＝载体无参调用→esi 清零→链头/arg 重读 test/jne 回环}＝
/// 虚调中结点被摘除安全形（推进由虚调副作用·未证＝机读形如实）。ret 4。
pub fn broadcast_walk(this: u32, arg: u32, tail: &mut TailHooks) {
    let mut throttle: u32 = 0; // i7 xor edi,edi
    let mut counter: u32 = 0; // i6 xor esi,esi
    let mut cur = arg; // i3 edx=[ebp+8]
    if cur != 0 {
        // i9/i10 arg 非零门
        throttle = (tail.throttle_reader)(cur); // i11 [edx+0x24]
    }
    loop {
        // 循环头 0x6f0f3910
        let node = (tail.chain_head)(this); // i14 [ebx+0x58]
        if node == 0 {
            break; // i15/i16 je 0x6f0f392e 出口
        }
        let vt = (tail.node_vt)(node); // i18 mov eax,[ecx]
        let _ = vt; // vt 只作 slot4 载体（call [eax+0x10] 槽位形·元素类 UNPROVEN）
        tail.events.push(TailEvent::NodeSlot4 { node, arg: cur }); // i19/i20
        (tail.node_slot4)(node, cur); // i20 call [eax+0x10]
        if throttle != 0 {
            // i21/i22 edi 非零门
            counter += 1; // i23 inc esi
            if counter > 0x40 {
                // i24/i25 cmp esi,0x40; jbe→跳过（第 0x41 次触发）
                tail.events
                    .push(TailEvent::ThrottleCall { target: throttle }); // i26
                (tail.throttle_call)(throttle); // i26 call edi
                counter = 0; // i27 xor esi,esi
            }
        }
        let next = (tail.chain_head)(this); // i28 链头重读
        cur = arg; // i29 arg 重读
        if next == 0 {
            break; // i30/i31 test/jne 回环断
        }
    }
}

/// 体 E [`FN_CALL_109F60`] 转录（SEQ 13 条·注记六十三 主面④）：thiscall 单参
/// (ecx=this, arg)·ret 4＝**会话收尾重置形**——push arg→`call 0x6f1a76f0`
/// 前置单参调用（extent 登记替身承载·own-body 沿留不自取）→mov eax,
/// [`GLOBAL_READ_SLOT`] 全域读（值语义 UNPROVEN）→{+0x44←全域读值·+0x48←
/// 0xffffffff·+0x4c←0}＝[`ResetMirror`] 三域重置→ret 4。
pub fn session_reset(this: u32, arg: u32, rm: &mut ResetMirror, tail: &mut TailHooks) {
    tail.events.push(TailEvent::Call76F0 { this, arg }); // i3/i5
    (tail.call_76f0)(this, arg); // i4/i5 call 0x6f1a76f0（ecx 直传形）
    let v = (tail.global_read)(GLOBAL_READ_SLOT); // i6 mov eax,[0x6fbb81d4]
    rm.d44 = v; // i7 [esi+0x44]=eax
    rm.d48 = 0xffff_ffff; // i8 [esi+0x48]=-1
    rm.flags_4c = 0; // i9 [esi+0x4c]=0
}

/// 体 F [`FN_REGISTER_3180`] 转录（SEQ 13 条·注记六十三 主面⑥）：thiscall
/// 单参 (ecx=链头域, node)·ret 4＝**双链头插形**——[node+4]=链头域地址
/// （node.prev＝哨兵头形）→[node+8]=旧首→旧首非零门→旧首.prev 写站（邻
/// 对象＝[`TailEvent::LinkRewrite`] 事件承载）→[链头+8]=node＝四站头插＝
/// 轮 108 mgr 单例 +0x25c 域 thiscall 接收形。`head_addr`/`node_addr`＝两
/// 镜像的机读地址（i3/i9/i10 写站值）。旧首域值双读站（i4/i6 [ecx+8] 两次
/// 读）机读形如实。
pub fn list_head_insert(
    head_addr: u32,
    node_addr: u32,
    head: &mut HeadCell,
    node: &mut ListNode,
    tail: &mut TailHooks,
) {
    node.prev_04 = head_addr; // i3 [edx+4]=ecx
    let old1 = head.next_08; // i4 [ecx+8] 第一读
    node.next_08 = old1; // i5 [edx+8]=eax
    let old2 = head.next_08; // i6 [ecx+8] 第二读（机读形如实）
    if old2 != 0 {
        // i7/i8 旧首非零门
        tail.events.push(TailEvent::LinkRewrite {
            obj: old2,
            off: 4,
            val: node_addr,
        }); // i9 [eax+4]=edx 邻对象写站
    }
    head.next_08 = node_addr; // i10 [ecx+8]=edx
}

/// 体 G [`FN_DYN_TABLE_DELETE`] 转录（SEQ 18 条·注记六十三 主面⑦）：thiscall
/// 双参 (ecx=this, flags byte 测试)·ret 4＝**CDynTable<CSiRequest> 元素删除
/// 形**——`call 0x6f1a6fd0` 析构链桩（两段虚表覆写析构形·extent/SEQ 在档
/// 替身承载）→flags bit0 门（test byte [ebp+8],1）→this 非零门→push {0, −1,
/// [`STR_DELETE`]='delete', this}→`call 0x6f1205ce` 四参删除原语（Storm!#403
/// 走链 [`IAT_STORM_403`]·extent 登记替身承载）→mov eax,esi 返 this。唯一
/// 挂载通道＝交错对数组元素（census dw 恰 1＝[`DW_SLOT_G`]·零静态直呼零 E9）。
pub fn dyn_table_delete(this: u32, flags: u32, tail: &mut TailHooks) -> u32 {
    tail.events.push(TailEvent::DtorStub { this });
    (tail.dtor_stub)(this); // i4 call 0x6f1a6fd0
    if flags & 1 == 0 {
        return this; // i5/i6 test byte [ebp+8],1; je 出口（返 this）
    }
    if this == 0 {
        return this; // i7/i8 test esi,esi; je 出口
    }
    tail.events.push(TailEvent::DeleteCall {
        this,
        name: STR_DELETE,
        arg3: -1,
        arg4: 0,
    }); // i9–i13 push {0,−1,'delete',esi}
    (tail.delete_call)(this, STR_DELETE, -1, 0); // i13 call 0x6f1205ce
    this // i14 mov eax,esi
}

// ---------------------------------------------------------------------------
// CPrRelation slot4 终收体 own-body 转录（audio 台账轮 120 AUDIO-NOTIFTAIL-W
// 续棒第 2 刀·tr-audio 可写刀⑩消费落码；E-0291 取证注记六十四〔77ba2b1ea·
// audio 轮 117 AUDIO-NOTIFMGR-EV〕＋摘要 evidence/summaries/e0291-notifmgr-ev
// .txt〔83/83·sha256 a6252b9578f12ed69b4bbe8886af1b2953a669a310f55ab1279192
// 39fd7d4662〕＋探针 probe_audio_notifmgr_ev.py〔83/83·sha256
// 405abc64cccb362f452abf3a27beac0e0451fd9ae78962e2433e5a74de5b4d72·SEQ 机读
// 源〕＝0x6f109f90 24 条 SEQ thiscall (esi,[ebp+8]) ret 4＋bit24 旗写＋位门
// 孪生双调＋{+0x1c,+0x20} 节点 bit16 取消旗＋清零＋0x6f1a7790 终收转发·双
// 宿主 {0x6f0f23b0/0x6f0f2420} 接线；域词不猜·UNPROVEN 显式；沿留不自取＝
// 0x6f109 系邻域带 11 体 own-body 逐句〔取证窗沿留〕、注册域窗、终收 callee
// 0x6f1a7790/0x6f1a76f0 own-body〔extent 登记承原样〕。）
// ---------------------------------------------------------------------------

/// 终收 callee `FUN_6f1a7790`（49B/16 ret_cc15 pre_cc7·extent 登记不展开＝
/// 注记六十四 S6·own-body 沿留不自取）。
pub const FN_FINAL_CAL_7790: u32 = 0x6f1a_7790;
/// 节点取消旗 bit16 掩码 0x10000（终收体 i11/i16 `or [eax+0x10],0x10000`）。
pub const NODE_BIT16_MASK: u32 = 0x0001_0000;
/// 节点取消旗写站偏移 +0x10（节点对象域·wsim_ev13 S8 join）。
pub const NODE_BIT16_OFF: u32 = 0x10;

/// 终收体 [`FN_RELEASE`] extent 钉（注记六十四 S1 机读·82B/24 ret_cc14
/// pre_cc7 post_cc14·head8 558bec568bf1814e＝0x6f0f2420 同 8B 序言族＝轮 110
/// NEXT_PIN first8 live join）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FinalPin {
    /// 起址。
    pub start: u32,
    /// 体终点（排他）。
    pub iend: u32,
    /// 体长。
    pub size: u32,
    /// 指令数。
    pub count: u32,
    /// 尾形。
    pub kind: &'static str,
    /// 前壁 cc。
    pub pre_cc: u32,
    /// 后壁 cc。
    pub post_cc: u32,
    /// 头 8 字节 hex。
    pub head8: &'static str,
    /// 体 sha256。
    pub sha256: &'static str,
    /// 地址归一 masked sha256。
    pub masked: &'static str,
}

/// 终收体钉（0x6f109f90·注记六十四 S1/S2m 机读零手抄）。
pub const FINAL_PIN: FinalPin = FinalPin {
    start: FN_RELEASE, // 0x6f109f90＝轮 113 [`FN_RELEASE`] 同址单源
    iend: 0x6f109_fe2,
    size: 82,
    count: 24,
    kind: "ret_cc14",
    pre_cc: 7,
    post_cc: 14,
    head8: "558bec568bf1814e",
    sha256: "b148e34716eb3a5bf76e1dcee7c68abfc73fb0b6817ee66e8b4bfbe504878eac",
    masked: "1a2023b4c346343404c7f1407cfa3c186bd387a1534ce6643b035272ec5a5184",
};

/// 终收 callee extent 钉（0x6f1a7790·注记六十四 S6 登记机读）。
pub const FINAL_CAL_7790_PIN: (u32, u32, u32, u32, u32, &str) =
    (FN_FINAL_CAL_7790, 0x6f1a_77c1, 49, 16, 7, "ret_cc15");
/// 终收 callee 体 sha256（注记六十四 S6 机读）。
pub const FINAL_CAL_7790_SHA: &str =
    "4a242f22bed5ce24521b53f2c8606f3c268b1e08dfad0d0646042002c0cc5aae";

/// 终收体 census E8 四站（注记六十四 S3 机读·前两站＝双宿主既档 join）。
pub const FINAL_CEN_E8: [u32; 4] = [
    0x6f0f_2409, // ∈0x6f0f23b0（轮 110 STATIONS 逐位 live join）
    0x6f0f_2476, // ∈0x6f0f2420（站窗 after 头 558bec＝次体 0x6f0f2480 后壁）
    0x6f10_b594, // 0x6f10b 域上游（宿主归容域窗沿留）
    0x6f10_d6d7, // 0x6f10d 域上游（同上）
];
/// 终收体 census E9 七站（尾跳通道·0x6f10b/0x6f10d/0x6f11d 域·归容域窗沿留）。
pub const FINAL_CEN_E9: [u32; 7] = [
    0x6f10_b5a4,
    0x6f10_d154,
    0x6f10_d164,
    0x6f10_dab4,
    0x6f10_dac4,
    0x6f10_dad4,
    0x6f11_dcd4,
];
/// 终收体 census dw 槽（0x6f9527d8＝CPrRelation vt slot4 挂载·S4 机读）。
pub const FINAL_CEN_DW: u32 = 0x6f95_27d8;
/// 双宿主 E8 站窗机读（注记六十四 S3b：站/e8 字节/before/after hex·共享终收
/// 体定谳＝两站窗 after 尾同族 5e5dc20400）。
pub const FINAL_STATION_WINDOWS: [(&str, u32, &str, &str, &str); 4] = [
    (
        "6f0f2409",
        0x6f0f_2409,
        "e8827b0100",
        "00c7465400000000",
        "5e5dc20400cccccc",
    ),
    (
        "6f0f2476",
        0x6f0f_2476,
        "e8157b0100",
        "38f4ffff75088bce",
        "5e5dc20400558bec",
    ),
    (
        "6f10b594",
        0x6f10_b594,
        "e8f7e9ffff",
        "4e4c000000018bce",
        "5e5dc20400cccc55",
    ),
    (
        "6f10d6d7",
        0x6f10_d6d7,
        "e8b4c8ffff",
        "010000ff75088bce",
        "5e5dc20400cccccc",
    ),
];
/// CPrRelation vt slot4 挂载槽读回 join（S4/S4b 机读：0x6f9527d8→0x6f109f90＝
/// [`VT_CPRRELATION`] slot4 行恒等·19 槽全表表形域窗沿留不自取＝沿留④）。
pub const FINAL_VT_SLOT4: (u32, u32) = (0x6f95_27d8, FN_RELEASE);

/// 终收体 [`FN_RELEASE`] 转录（SEQ 24 条·注记六十四 S2/S2b）：thiscall 单栈参
/// (ecx=this, arg)·ret 4＝i4 旗 bit24 写（与 23b0 i5/2420 i4 同形同域 +0x4c）
/// →i5 位门孪生 bit15 调用（0x6f10afe0·ecx=esi 直传**无门直呼形**·对照
/// 0x6f0f2d90 有域门形·门在 callee 体内＝机读形差如实）→i6/i7 位门 bit14
/// 调用（0x6f10af80）→i8–i12 {+0x1c} 域非零门→节点 [eax+0x10] bit16 取消旗
/// 读改写站→域清零→i13–i17 {+0x20} 域同形→i18–i20 终收转发 0x6f1a7790
/// (this, arg)（extent 登记替身承载）→ret 4。双宿主 {0x6f0f23b0 i26/
/// 0x6f0f2420 尾站} 共享终收体（注记六十四 S6 定谳·静态接线演示＝套件 U10）。
pub fn final_release(this: u32, st: &mut HostMirror, arg: u32, up: &mut UpstreamHooks) {
    st.flags_4c |= FLAG_BIT24; // i4 or [esi+0x4c],0x1000000
    up.events.push(UpstreamEvent::BitGate15(this));
    (up.bit_gate_15)(this); // i5 call 0x6f10afe0（ecx=esi 直传）
    up.events.push(UpstreamEvent::BitGate14(this));
    (up.bit_gate_14)(this); // i6/i7 mov ecx,esi·call 0x6f10af80
    let n1 = st.node_1c; // i8 [esi+0x1c]
    if n1 != 0 {
        // i9/i10 域 A 零门
        up.events.push(UpstreamEvent::NodeBitOr {
            obj: n1,
            off: NODE_BIT16_OFF,
            mask: NODE_BIT16_MASK,
        }); // i11 节点 bit16 读改写站 A
        st.node_1c = 0; // i12 域 A 清零（门内）
    }
    let n2 = st.node_20; // i13 [esi+0x20]
    if n2 != 0 {
        // i14/i15 域 B 零门
        up.events.push(UpstreamEvent::NodeBitOr {
            obj: n2,
            off: NODE_BIT16_OFF,
            mask: NODE_BIT16_MASK,
        }); // i16 节点 bit16 读改写站 B
        st.node_20 = 0; // i17 域 B 清零（门内）
    }
    up.events.push(UpstreamEvent::FinalCall7790 { this, arg }); // i18–i20
    (up.call_7790)(this, arg); // i20 call 0x6f1a7790
}

/// [`BITGATE_PINS`] 再导出 join 断言锚（位门 extent 承⑧ [`super::drain_circ`]
/// 单源·终收体 i5/i7 callee 同体）。
pub const FINAL_BITGATE_PINS: [(u32, u32, u32, u32, u32, &str, &str); 2] = BITGATE_PINS;
/// 位门孪生锚再导出（承⑧单源·终收体 i5/i7 直调靶）。
pub const FINAL_BITGATE15: u32 = FN_BITGATE15;
/// 位门孪生锚再导出（承⑧单源）。
pub const FINAL_BITGATE14: u32 = FN_BITGATE14;
