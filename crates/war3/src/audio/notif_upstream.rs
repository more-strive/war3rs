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
//!      own-body＝按需域窗承原样（注记五十四 沿留⑨）。
//! ⑤ 承载边界：宿主对象自身域＝[`HostMirror`] 可写镜像（+偏移注记）；邻对象写
//!    站（摘除形 [p+8]/[n+4]）＝[`UpstreamEvent::LinkRewrite`] 事件承载；mgr
//!    单例＝显式入参（同⑥承载形）；无进程级单源（零引擎全局写站·除摘除对邻
//!    对象站外全部站内）。

use super::notif_fwdpad::{
    family_dispatch, FamilyPin, FwdpadHooks, FAMILY_PINS, FN_FAM_CONST1, FN_HOST_23B0, MGR_PTR_SLOT,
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
pub const VT_CRlAGENTDEF: (u32, u32, u32, u32) = (
    0x6f96_0e34, // vt 起
    0x6f96_0e7c, // vt 末
    0x6f0f_2380, // slot3(+0xc)
    0x6f0f_2420, // slot4(+0x10)
);
/// CLinkedList<CRlAgentDef@NIpse> 真表（slot3/4 同值）。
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
