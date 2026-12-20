//! OsTcp 连接构造分派双宿主域转录模型（E-0291 取证注记五十九；render 台账 R273
//! RENDER-HST2ST-EV·tr-render 可写刀「OsTcp 连接构造分派双宿主域转录刀」消费落码
//! RENDER-OSTCPHOST-W 2026-12-20·纯模型层·消费窗零 REA job）。
//!
//! ① 定位：W32\OsTcp.cpp 域连接对象构造三体——容器 [`FN_CONTAINER`]（thiscall
//!    7 栈参 ret 0x18·`[esi+0x618]` 门双臂构造分派＝臂1 alloc 0x650→宿主 A·
//!    臂2 alloc 0x630→宿主 B·两臂 alloc 败共享退口）＋宿主 A [`FN_HOST_A`]
//!    （thiscall 8 栈参 ret 0x20·IOCP 关联臂＝IAT [`IAT_IOCP_SLOT`]
//!    KERNEL32!CreateIoCompletionPort 机读解名）＋宿主 B [`FN_HOST_B`]（thiscall
//!    7 栈参 ret 0x1c·体内零 IAT 调＝非 IOCP 构造臂）；两宿主共享前置站
//!    [`FN_INIT5`]（5 栈参 ret 0x14·own-body＝沿留②承原样替身承载）。
//! ② 证据锚：
//!    - 注记五十九（`docs/evidence/e0291.md`·render 台账 R273·RENDER-HST2ST-EV
//!      fb626a8cc）：宿主 A own-body 全 SEQ 210B/72 条 ret0x20_cc sha
//!      `8fa945e7…e63f8`／宿主 B 166B/59 条 ret0x1c_cc sha `390e674b…ed28`／
//!      容器 219B/68 条 ret0x18_cc sha `0de9cb23…4258f`＋R268 候选
//!      0x6f15aac3/0x6f15af93 非函数边界勘正证伪（真界各前 3B＝55 8b ec SEH 帧
//!      起点 6aff 形态学近似）＋census 三通道＋SEH 三 eh 桩＋vt 双表 8 槽＋
//!      caller 谱＋边界链四件（→[`R270_JOIN_BODY`] pre4 join）。
//!    - 摘要：`evidence/summaries/render-hst2st-ev.txt`（197/197·sha256
//!      `2ddf1d74faa93bbdd85dd97658c9485646b8ca5d0958fa949853d803c56101de`）；
//!      探针 `evidence/parsers/probe_render_hst2st_ev.py`（SEQ 机读源·双跑同
//!      哈希 --check 复跑 PASS）。
//!    - 既档 join：R268 注记五十三（census 站窗＋候选启发式）＋R270 注记五十七
//!      （查体 [`FN_BODY_CHECK`]＋断开辅助 [`FN_FAIL_HELPER`]＋标签
//!      [`ALLOC_FILE_TAG`]＋分配垫 [`FN_STORM_ALLOC`]＝Storm!#401）＋R268 send 面
//!      [`FN_SEND_GUARDED`]＋R266 槽窗（vt B 槽 6/7）＋e0278（__CxxFrameHandler3
//!      thunk/cookie check）＋e0341（0x6f166ba0 引用级→own-body 接合）。
//! ③ 机械转录：三体 thiscall 原语逐句（[`OSTCP_PINS`] 钉表＋转录函数按 SEQ 站序
//!    落码）——宿主 A＝init5（栈参 (p1,p3..p6)＝(容器this,c1..c4)）→vt 写
//!    [`VT_HOST_A`]＋[+0x630]=1→CreateIoCompletionPort(sock=[+0x04],
//!    port=p2=门旗值, key=this, 尾参 0 机械形)→eax==0 败臂 [`FN_FAIL_HELPER`]
//!    (this,0)→门 {p7,p8} 非零→[`FN_SEND_GUARDED`](this,c5,c6)（站
//!    [`HOST_A_SITE`] 偏 0x95）→查体→eax!=0 断开臂 0x162280(ecx=[+0x60],1,this)
//!    ＋[`FN_CALL_166220`]→两路汇合 [`FN_JOIN`]→返 this（双出口）；宿主 B＝init5
//!    （栈参 (p1..p5)）→ecx=p6→vt 写 [`VT_HOST_B`]（无 0x630 写＝机械差）→门
//!    {p6,p7} 非零→send(this,c5,c6)（站 [`HOST_B_SITE`] 偏 0x5c）→查体→eax!=0
//!    断开 0x162280(ecx=[+0x60],this) 单参形／eax==0 败臂 (this,1)（与 A
//!    push eax 形机械差如实）→返 this（双出口·不走汇合＝机械差）；容器＝门
//!    [+0x618]→臂1 alloc(0x650,file,0xadc,0)→站 [`STATION_A`] call 宿主 A
//!    8 参 {this·门旗·c1..c6}／臂2 alloc(0x630,file,0xae6,0)→站 [`STATION_B`]
//!    call 宿主 B 7 参 {this·c1..c6}→返新块（alloc 败返 0·共享退口 epilogue）。
//!    栈参序按 push 站序机械还原（近→远）。
//! ④ 未决/UNPROVEN（不补猜）：
//!    - vt 域词：[+0x00] 双表 [`VT_HOST_A`]/[`VT_HOST_B`] 8 槽机读在档（
//!      [`VT_A_SLOTS`]/[`VT_B_SLOTS`]）·槽语义与双具体类归属＝表形域窗沿留
//!      （注记五十九 沿留⑤·只落槽值常量不解释）。
//!    - IOCP 接线：CreateIoCompletionPort IAT 解名既档（机械形四参 sock/port/
//!      key/尾参 0·「flags」措辞承档不升级）·完成端口运行期通道＝他机承原样
//!      （沿留⑨）。
//!    - 容器 [+0x618] 门旗写方＝域窗沿留⑧；容器三站上游 {0x6f15f3f6/0x6f15f434/
//!      0x6f1664bb} 宿主归容＝沿留①（本模型只承载容器转录面不追上游）。
//!    - SEH/GS 帧：三体 /GS+SEH 帧结构（eh 桩 [`EH_A`]/[`EH_B`]/[`EH_C`]＋
//!      FuncInfo .rdata×3 magic 0x19930522＋cookie 0x6fb6a774）＝注记级不落行为
//!      （异常路径静态不闭合·tryLevel 写 [ebp-4] 同注记级）。
//!    - init5 own-body 逐句＝沿留②承原样（替身承载调用面 5 参形；其内部写站
//!      含 [this]=0x6f9638d0 基表先行＝C++ 构造覆写序机械形态·由替身域承载）。
//!    - 断开臂 callee {0x6f162280/0x6f166220/0x6f160040/0x6f1604a0/0x6f164140}
//!      own-body＝按需域窗承原样（沿留⑦等·替身承载）。
//! ⑤ 承载边界：容器域＝[`ContainerMirror`]（+0x618 门旗镜像·写方沿留）；连接
//!    对象域＝[`ConnMirror`] 可写镜像（+偏移注记）；IAT 调与外部 callee＝
//!    [`OsTcpEvent`] 事件＋[`OsTcpHooks`] 替身承载；容器→宿主＝真转录链直调
//!    （站事件 [`OsTcpEvent::HostConstruct`] 记位）。alloc 败返 0＝机械形。

// ---------------------------------------------------------------------------
// 地址锚（机读；注记五十九）
// ---------------------------------------------------------------------------

/// 宿主 A `FUN_6f15aac0`（210B/72 ret0x20_cc·thiscall 8 栈参·IOCP 关联臂）。
pub const FN_HOST_A: u32 = 0x6f15_aac0;
/// 宿主 B `FUN_6f15af90`（166B/59 ret0x1c_cc·thiscall 7 栈参·非 IOCP 构造臂）。
pub const FN_HOST_B: u32 = 0x6f15_af90;
/// 容器 `FUN_6f166ba0`（219B/68 ret0x18_cc·thiscall 7 栈参·双臂构造分派）。
pub const FN_CONTAINER: u32 = 0x6f16_6ba0;
/// 共享前置站 init5 `FUN_6f15b0d0`（130B/37 ret0x14_cc·5 栈参·own-body 沿留②）。
pub const FN_INIT5: u32 = 0x6f15_b0d0;
/// Storm!#401 分配垫 `FUN_6f120628`（R267/R270 既档 join·垫带头桩）。
pub const FN_STORM_ALLOC: u32 = 0x6f12_0628;
/// R268 临界区保护 send 面 `FUN_6f165800`（R268 既档 own-body join）。
pub const FN_SEND_GUARDED: u32 = 0x6f16_5800;
/// 查体 `FUN_6f164140`（R270 既档 join）。
pub const FN_BODY_CHECK: u32 = 0x6f16_4140;
/// 断开 `FUN_6f162280`（R270 形 join·A 双参形/B 单参形机械差如实）。
pub const FN_DISCONNECT: u32 = 0x6f16_2280;
/// 断开臂第二 callee `FUN_6f166220`（宿主 A 独有·own-body 沿留⑦）。
pub const FN_CALL_166220: u32 = 0x6f16_6220;
/// 汇合 `FUN_6f160040`（宿主 A 双路汇合站·A 槽 7 vt 同址 join）。
pub const FN_JOIN: u32 = 0x6f16_0040;
/// 败臂断开辅助 `FUN_6f1604a0`（e0341 既档·A 栈参 (0,)/B 栈参 (1,) 机械差）。
pub const FN_FAIL_HELPER: u32 = 0x6f16_04a0;

/// 宿主 A vt 表（[esi] 写·R273 机读）。
pub const VT_HOST_A: u32 = 0x6f96_3918;
/// 宿主 B vt 表（[esi] 写·R273 机读）。
pub const VT_HOST_B: u32 = 0x6f96_3960;
/// IAT 槽（宿主 A `call dword ptr [0x6f94e2f0]` 站 ff15f0e2946f）。
pub const IAT_IOCP_SLOT: u32 = 0x6f94_e2f0;
/// IAT 解名（探针 S10 机读 live 解名既档）。
pub const IAT_IOCP_NAME: &str = "KERNEL32.dll!CreateIoCompletionPort";
/// 分配标签 `"W32\OsTcp.cpp"` 指针（R267/R270 既档 join）。
pub const ALLOC_FILE_TAG: u32 = 0x6f96_36dc;
/// 臂1 块尺寸 0x650（alloc 第一参·push 0x650 站 6850060000）。
pub const ARM1_SIZE: u32 = 0x650;
/// 臂1 分配行号参 0xadc（push 0xadc 站 68dc0a0000）。
pub const ARM1_TAG: u32 = 0xadc;
/// 臂2 块尺寸 0x630。
pub const ARM2_SIZE: u32 = 0x630;
/// 臂2 分配行号参 0xae6。
pub const ARM2_TAG: u32 = 0xae6;
/// 分配垫第 4 参（门 cmp 前共享 `push 0` 站 6a00·机械形恒 0）。
pub const ALLOC_LAST_ARG: u32 = 0;
/// 连接对象 +0x630 尺寸旗（宿主 A 写 1·宿主 B 不写＝机械差）。
pub const SIZE_FLAG_630_OFF: u32 = 0x630;
/// 连接对象 +0x04 sock 句柄域（宿主 A IOCP FileHandle 读）。
pub const SOCK_OFF: u32 = 0x4;
/// 连接对象 +0x60 断开臂实参域（宿主 A/B 断开臂 ecx 读）。
pub const FIELD_60_OFF: u32 = 0x60;
/// 容器 +0x618 门旗（双臂选臂门·写方域窗沿留⑧）。
pub const GATE_618_OFF: u32 = 0x618;

/// 宿主 A send 站（体起点+0x95·指令边界机读证·call [`FN_SEND_GUARDED`]）。
pub const HOST_A_SITE: u32 = 0x6f15_ab55;
/// 宿主 B send 站（体起点+0x5c·call [`FN_SEND_GUARDED`]）。
pub const HOST_B_SITE: u32 = 0x6f15_afec;
/// 容器→宿主 A 站（体起点+0x73·8 参）。
pub const STATION_A: u32 = 0x6f16_6c13;
/// 容器→宿主 B 站（体起点+0xc4·7 参）。
pub const STATION_B: u32 = 0x6f16_6c64;
/// 容器 alloc 败共享退口（体起点+0xc9·臂2 epilogue 序列起点·两臂 je 同靶）。
pub const CONTAINER_FAIL_EXIT: u32 = 0x6f16_6c69;
/// 宿主 A 门失败跳靶（体起点+0x9a·跳过 send 直达查体）。
pub const HOST_A_GATE_TARGET: u32 = 0x6f15_ab5a;
/// 宿主 B 门失败跳靶（体起点+0x61·同形）。
pub const HOST_B_GATE_TARGET: u32 = 0x6f15_aff1;
/// R270 边界链尾 join 体 `FUN_6f15ac40`（pre4 0400cccc 逐位 join）。
pub const R270_JOIN_BODY: u32 = 0x6f15_ac40;

/// SEH eh 桩 A（宿主 A handler·`FUN_6f8ba328`·同构 7 条·FuncInfo .rdata）。
pub const EH_A: u32 = 0x6f8b_a328;
/// SEH eh 桩 B（宿主 B handler）。
pub const EH_B: u32 = 0x6f8b_a388;
/// SEH eh 桩 C（容器 handler·`mov ecx,[edx-0x10]` 异形机械差如实）。
pub const EH_C: u32 = 0x6f8b_a9f2;
/// FuncInfo 三件（magic 0x19930522·.rdata 机读×3）。
pub const FUNCINFOS: [u32; 3] = [0x6fad_a974, 0x6fad_a9a0, 0x6fad_abd0];
/// /GS cookie（三体共用·既档 join）。
pub const GS_COOKIE: u32 = 0x6fb6_a774;
/// MSVCR120!__CxxFrameHandler3 IAT thunk（e0278 既档 join）。
pub const FN_FRAME_HANDLER: u32 = 0x6f77_1234;
/// __security_check_cookie（e0278 既档 join）。
pub const FN_SEC_COOKIE_CHECK: u32 = 0x6f77_1125;

/// 宿主 A census E8 站（恰 1＝容器站·E9/dw 双通道零）。
pub const HOST_A_CENSUS_E8: [u32; 1] = [STATION_A];
/// 宿主 B census E8 站。
pub const HOST_B_CENSUS_E8: [u32; 1] = [STATION_B];
/// 容器 census E8 三站（宿主归容＝沿留①域窗·本面只登记不追）。
pub const CONTAINER_CENSUS_E8: [u32; 3] = [0x6f15_f3f6, 0x6f15_f434, 0x6f16_64bb];

/// vt 宿主 A 表 8 槽（R273 S9 机读·槽语义表形域窗沿留⑤）。
pub const VT_A_SLOTS: [u32; 8] = [
    0x6f16_55d0,
    0x6f16_1dd0,
    0x6f15_db40,
    0x6f15_ef50,
    0x6f15_d510,
    0x6f16_11d0,
    0x6f16_0040,
    0x6f15_f860,
];
/// vt 宿主 B 表 8 槽（槽 6/7＝R266 槽窗既钉 join）。
pub const VT_B_SLOTS: [u32; 8] = [
    0x6f16_5600,
    0x6f16_1dd0,
    0x6f15_db70,
    0x6f15_ef50,
    0x6f15_d890,
    0x6f16_11e0,
    0x6f16_0080,
    0x6f15_f860,
];

// ---------------------------------------------------------------------------
// 钉表（extent/尾形；注记五十九 S2/S3/S6/S12＋候选勘正 S1 机读）
// ---------------------------------------------------------------------------

/// 一条三体 extent 钉。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OstcpPin {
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

/// 三体＋init5 钉表（注记五十九 S2/S3/S6/S12 机读）。
pub const OSTCP_PINS: [OstcpPin; 4] = [
    OstcpPin {
        name: "host_A",
        start: FN_HOST_A,
        size: 210,
        count: 72,
        kind: "ret0x20_cc",
        pre_cc: 0,
        sha256: "8fa945e7418a1b8781dee175620bffeb947eb481f12d4d4492384107428e63f8",
    },
    OstcpPin {
        name: "host_B",
        start: FN_HOST_B,
        size: 166,
        count: 59,
        kind: "ret0x1c_cc",
        pre_cc: 2,
        sha256: "390e674bfe3dcff947b256ab6a50c81feeb0c0bb3b06fb2ce8b5c1ab1ec4ed28",
    },
    OstcpPin {
        name: "container",
        start: FN_CONTAINER,
        size: 219,
        count: 68,
        kind: "ret0x18_cc",
        pre_cc: 2,
        sha256: "0de9cb23299f2575b94ae8787a13c3f1a3a28ccbd9be721e1860a4e35eb4258f",
    },
    OstcpPin {
        name: "init5",
        start: FN_INIT5,
        size: 130,
        count: 37,
        kind: "ret0x14_cc",
        pre_cc: 7,
        sha256: "a72b15feadbebf65842e11b4e1be8ab1111fff55b0579deb0df0d53435e8d22c",
    },
];

/// R268 候选勘正对（非函数边界证伪＝SEH 帧起点 6aff 形态学近似·真界=候选−3）。
pub const CANDIDATE_CORRECTIONS: [(&'static str, u32, u32, u32, u32, &'static str); 2] = [
    // (名, 候选址, 候选 extent 长/条数, 真界, 真界 head8 前缀)
    (
        "cand_A",
        0x6f15_aac3,
        207,
        FN_HOST_A,
        210,
        "558bec6aff6828a3",
    ),
    (
        "cand_B",
        0x6f15_af93,
        163,
        FN_HOST_B,
        166,
        "558bec6aff6888a3",
    ),
];

// ---------------------------------------------------------------------------
// 转录模型（镜像＋注入面＋三体）
// ---------------------------------------------------------------------------

/// 容器域镜像（[+0x618] 门旗·写方域窗沿留⑧不解释）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContainerMirror {
    /// +0x618 门旗（≠0 臂1 IOCP／==0 臂2 非 IOCP）。
    pub gate_618: u32,
}

/// 连接对象域镜像（宿主 A/B 读写面·+偏移注记；vt 槽语义＝表形域窗沿留⑤）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConnMirror {
    /// +0x00 vt 槽（init5 先写基表 0x6f9638d0＝替身承载·宿主覆写子类表）。
    pub vt: u32,
    /// +0x04 sock 句柄域（宿主 A IOCP FileHandle 读）。
    pub sock_4: u32,
    /// +0x60 断开臂实参域（宿主 A/B 断开臂 ecx 读）。
    pub field_60: u32,
    /// +0x630 尺寸旗（宿主 A 写 1·B 不写）。
    pub size_flag_630: u32,
}

/// 宿主 A 8 栈参（[ebp+8]..[ebp+0x24]·push 站序机械还原·ret 0x20）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostAArgs {
    /// p1=[ebp+8]＝容器 this 透传（臂1 站 `push esi`）。
    pub container_this: u32,
    /// p2=[ebp+0xc]＝容器 [+0x618] 门旗值（IOCP ExistingPort 机械形参）。
    pub gate_618: u32,
    /// p3..p8＝容器栈参透传 c1..c6。
    pub c: [u32; 6],
}

/// 宿主 B 7 栈参（[ebp+8]..[ebp+0x20]·ret 0x1c）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostBArgs {
    /// p1=[ebp+8]＝容器 this 透传（臂2 站 `push esi`）。
    pub container_this: u32,
    /// p2..p7＝容器栈参透传 c1..c6。
    pub c: [u32; 6],
}

/// 一次三体站序的可观察事件（未证语义＝事件承载不解释）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OsTcpEvent {
    /// Storm!#401 分配垫调用（容器两臂·(size, file, tag, 0) 机械形）。
    StormAlloc { size: u32, file: u32, tag: u32 },
    /// init5 前置站调用（宿主 A/B·(this, 5 栈参)）。
    Init5 { this: u32, args: [u32; 5] },
    /// IAT [`IAT_IOCP_SLOT`] CreateIoCompletionPort 调用（宿主 A·机械形四参）。
    IocpAssociate {
        sock: u32,
        port: u32,
        key: u32,
        last: u32,
    },
    /// send 面 [`FN_SEND_GUARDED`] 调用（宿主 A 站 [`HOST_A_SITE`]／B 站
    /// [`HOST_B_SITE`]·(this, c5, c6) 同参形）。
    SendGuarded { this: u32, a1: u32, a2: u32 },
    /// 查体 [`FN_BODY_CHECK`] 调用（R270 既档 join）。
    BodyCheck { this: u32 },
    /// 断开 [`FN_DISCONNECT`]（A 形·ecx=[this+0x60]·栈参 (1, this)）。
    Dis280TwoArg { ecx: u32, s1: u32, s2: u32 },
    /// 断开 [`FN_DISCONNECT`]（B 形·ecx=[this+0x60]·栈参 (this,)·与 A 机械差
    /// 如实）。
    Dis280OneArg { ecx: u32, s1: u32 },
    /// [`FN_CALL_166220`] 调用（宿主 A 断开臂第二 callee·own-body 沿留⑦）。
    Call166220 { this: u32 },
    /// 汇合 [`FN_JOIN`] 调用（宿主 A 双路汇合站）。
    Join160040 { this: u32 },
    /// 败臂 [`FN_FAIL_HELPER`]（e0341 断开辅助·A 栈参 (0,)/B 栈参 (1,) 机械差）。
    FailHelper { this: u32, arg: u32 },
    /// 容器→宿主站调用（站 [`STATION_A`]/[`STATION_B`]·真转录链直调记位）。
    HostConstruct { host: u32, block: u32 },
}

/// 注入面（分配/init5/IOCP/send/查体/断开两形/第二 callee/汇合/败臂替身＋事件
/// 记录；容器→宿主走真转录链不经替身）。
pub struct OsTcpHooks<'a> {
    /// Storm!#401 分配垫替身 (size, file, tag)→块指针（第 4 参恒
    /// [`ALLOC_LAST_ARG`] 机械形）。
    pub storm_alloc: &'a mut dyn FnMut(u32, u32, u32) -> u32,
    /// init5 替身 (this, 5 栈参)（own-body＝沿留②承原样）。
    pub init5: &'a mut dyn FnMut(u32, [u32; 5]),
    /// CreateIoCompletionPort 替身 (sock, port, key, last)→0=败（机械形）。
    pub iocp_associate: &'a mut dyn FnMut(u32, u32, u32, u32) -> u32,
    /// send 面替身 (this, a1, a2)。
    pub send_guarded: &'a mut dyn FnMut(u32, u32, u32),
    /// 查体替身 (this)→非零=断开臂。
    pub body_check: &'a mut dyn FnMut(u32) -> u32,
    /// [`FN_DISCONNECT`] A 形替身 (ecx, 1, this)。
    pub disconnect_280_a: &'a mut dyn FnMut(u32, u32, u32),
    /// [`FN_DISCONNECT`] B 形替身 (ecx, this)。
    pub disconnect_280_b: &'a mut dyn FnMut(u32, u32),
    /// [`FN_CALL_166220`] 替身 (this)。
    pub call_166220: &'a mut dyn FnMut(u32),
    /// [`FN_JOIN`] 替身 (this)。
    pub join_160040: &'a mut dyn FnMut(u32),
    /// [`FN_FAIL_HELPER`] 替身 (this, arg)。
    pub fail_helper: &'a mut dyn FnMut(u32, u32),
    /// 事件记录。
    pub events: &'a mut Vec<OsTcpEvent>,
}

/// 宿主 A [`FN_HOST_A`] 转录（SEQ 72 条·注记五十九 主面②）：thiscall 8 栈参
/// ret 0x20·SEH+GS 帧注记级不落行为。
///
/// 站序＝i0x29–0x38 init5（栈参 (p1,p3,p4,p5,p6)＝(容器this,c1..c4)）→i0x43 vt
/// 写 [`VT_HOST_A`]→i0x49 [+0x630]=1→i0x3d–0x5d CreateIoCompletionPort(
/// sock=[+0x04], port=p2 门旗, key=this, 0)＝[`IAT_IOCP_SLOT`]→eax==0 败臂
/// [`FN_FAIL_HELPER`](this,0) 返 this／eax!=0→门 {p7,p8}（[`HOST_A_GATE_TARGET`]
/// je 跳过 send 直达查体）→send([`HOST_A_SITE`]·(this,c5,c6))→查体→eax!=0
/// 断开臂 0x162280(ecx=[+0x60],1,this)＋[`FN_CALL_166220`]→两路汇合
/// [`FN_JOIN`]→返 this（双出口对称）。
pub fn host_a_construct(this: u32, a: HostAArgs, st: &mut ConnMirror, oc: &mut OsTcpHooks) -> u32 {
    // SEQ 29–38：init5 前置站（push {p6,p5,p4,p3,p1}·栈参近→远 (p1,p3,p4,p5,p6)）
    let i5 = [a.container_this, a.c[0], a.c[1], a.c[2], a.c[3]];
    oc.events.push(OsTcpEvent::Init5 { this, args: i5 });
    (oc.init5)(this, i5);
    st.vt = VT_HOST_A; // SEQ 43 mov [esi],0x6f963918
    st.size_flag_630 = 1; // SEQ 49 mov [esi+0x630],1
                          // SEQ 3d/53/5d：CreateIoCompletionPort(sock=[esi+4], port=p2, key=esi, 0)
    oc.events.push(OsTcpEvent::IocpAssociate {
        sock: st.sock_4,
        port: a.gate_618,
        key: this,
        last: ALLOC_LAST_ARG,
    });
    let ok = (oc.iocp_associate)(st.sock_4, a.gate_618, this, ALLOC_LAST_ARG);
    if ok == 0 {
        // SEQ 67–6a：败臂 push eax(0)·ecx=esi·call 0x6f1604a0
        oc.events.push(OsTcpEvent::FailHelper { this, arg: 0 });
        (oc.fail_helper)(this, 0);
        return this; // SEQ 6f eax=esi·出口 ret 0x20
    }
    // SEQ 83–8f：门 p7/p8 非零（je 0x6f15ab5a＝跳过 send 直达查体）
    if a.c[4] != 0 && a.c[5] != 0 {
        // SEQ 91–95：push ecx/push eax·站 0x6f15ab55 call 0x6f165800
        oc.events.push(OsTcpEvent::SendGuarded {
            this,
            a1: a.c[4],
            a2: a.c[5],
        });
        (oc.send_guarded)(this, a.c[4], a.c[5]);
    }
    // SEQ 9a–9c：查体 0x6f164140（R270 join）
    let body = (oc.body_check)(this);
    oc.events.push(OsTcpEvent::BodyCheck { this });
    if body != 0 {
        // SEQ a5–b2：断开臂 0x162280(ecx=[esi+0x60],1,esi)＋0x6f166220(esi)
        oc.events.push(OsTcpEvent::Dis280TwoArg {
            ecx: st.field_60,
            s1: 1,
            s2: this,
        });
        (oc.disconnect_280_a)(st.field_60, 1, this);
        oc.events.push(OsTcpEvent::Call166220 { this });
        (oc.call_166220)(this);
    }
    // SEQ b7–b9：两路汇合 0x6f160040（查体 eax==0 je 直达此处）
    oc.events.push(OsTcpEvent::Join160040 { this });
    (oc.join_160040)(this);
    this // SEQ be eax=esi·出口 ret 0x20
}

/// 宿主 B [`FN_HOST_B`] 转录（SEQ 59 条·注记五十九 主面③）：thiscall 7 栈参
/// ret 0x1c·同 SEH+GS 帧（handler [`EH_B`]）·零 IAT 调。
///
/// 站序＝i0x29–0x38 init5（栈参 (p1..p5)＝(容器this,c1..c4)）→i0x3d ecx=p6→
/// i0x47 vt 写 [`VT_HOST_B`]（无 0x630 写＝与 A 机械差）→门 {p6,p7}
/// （[`HOST_B_GATE_TARGET`] je 跳过 send 直达查体）→send([`HOST_B_SITE`]·
/// (this,c5,c6))→查体→push 1 无条件共享→eax!=0 jne 断开臂 0x162280(
/// ecx=[+0x60],this) 单参形／eax==0 败臂 [`FN_FAIL_HELPER`](this,1)→返 this
/// （双出口对称·不走汇合＝与 A 机械差）。
pub fn host_b_construct(this: u32, a: HostBArgs, st: &mut ConnMirror, oc: &mut OsTcpHooks) -> u32 {
    // SEQ 29–38：init5 前置站（push {p5..p1}·栈参近→远 (p1,p2,p3,p4,p5)）
    let i5 = [a.container_this, a.c[0], a.c[1], a.c[2], a.c[3]];
    oc.events.push(OsTcpEvent::Init5 { this, args: i5 });
    (oc.init5)(this, i5);
    let g1 = a.c[4]; // SEQ 3d mov ecx,[ebp+0x1c]＝p6
    st.vt = VT_HOST_B; // SEQ 47 mov [esi],0x6f963960（B 无 0x630 写）
                       // SEQ 4d–56：门 p6/p7 非零（je 0x6f15aff1＝跳过 send 直达查体）
    if g1 != 0 && a.c[5] != 0 {
        // SEQ 58–5c：push eax/push ecx·站 0x6f15afec call 0x6f165800
        oc.events.push(OsTcpEvent::SendGuarded {
            this,
            a1: g1,
            a2: a.c[5],
        });
        (oc.send_guarded)(this, g1, a.c[5]);
    }
    // SEQ 61–63：查体 0x6f164140
    let body = (oc.body_check)(this);
    oc.events.push(OsTcpEvent::BodyCheck { this });
    // SEQ 68：push 1（两臂共享前置 push）
    if body != 0 {
        // SEQ 89–8d：jne 0x6f15b019 断开臂 0x162280(ecx=[esi+0x60],esi) 单参形
        oc.events.push(OsTcpEvent::Dis280OneArg {
            ecx: st.field_60,
            s1: this,
        });
        (oc.disconnect_280_b)(st.field_60, this);
    } else {
        // SEQ 6e–70：败臂 0x6f1604a0(esi,1)（与 A push eax 形机械差如实）
        oc.events.push(OsTcpEvent::FailHelper { this, arg: 1 });
        (oc.fail_helper)(this, 1);
    }
    this // SEQ 92 eax=esi·出口 ret 0x1c（双出口对称）
}

/// 容器 [`FN_CONTAINER`] 转录（SEQ 68 条·注记五十九 主面④）：thiscall 7 栈参
/// ret 0x18·SEH+GS 帧（handler [`EH_C`]）·`[esi+0x618]` 门双臂构造分派。
///
/// 站序＝i0x26 门 cmp [+0x618],0→i0x2f `push 0`（分配垫第 4 参·两臂共享）→
/// 臂1（非零）＝alloc(0x650,file,0xadc,0)·[`FN_STORM_ALLOC`]→败 je
/// [`CONTAINER_FAIL_EXIT`]（共享退口 epilogue eax=0）→站 [`STATION_A`] call
/// 宿主 A 8 参 {this·门旗·c1..c6}／臂2（零）＝alloc(0x630,file,0xae6,0)→站
/// [`STATION_B`] call 宿主 B 7 参 {this·c1..c6}→返新块。tryLevel 臂1=0/臂2=1
/// ＝SEH 注记级；帧槽 [ebp-0x10]/[ebp-0x14] 写序两臂互反＝注记级。
pub fn container_dispatch(
    this: u32,
    c: [u32; 6],
    ct: &ContainerMirror,
    conn: &mut ConnMirror,
    oc: &mut OsTcpHooks,
) -> u32 {
    // SEQ 26–31：门 cmp [esi+0x618],0·je 0x6f166c2a＝臂2
    if ct.gate_618 != 0 {
        // 臂1 SEQ 33–42：push {0xadc,file,0x650}（+共享 push 0）call 0x6f120628
        oc.events.push(OsTcpEvent::StormAlloc {
            size: ARM1_SIZE,
            file: ALLOC_FILE_TAG,
            tag: ARM1_TAG,
        });
        let block = (oc.storm_alloc)(ARM1_SIZE, ALLOC_FILE_TAG, ARM1_TAG);
        if block == 0 {
            return 0; // SEQ 54–56 je 0x6f166c69 共享退口（epilogue eax=0）
        }
        // SEQ 58–73：站 0x6f166c13 call 宿主 A（8 参 {esi·[esi+0x618]·c1..c6}）
        oc.events.push(OsTcpEvent::HostConstruct {
            host: FN_HOST_A,
            block,
        });
        let a = HostAArgs {
            container_this: this,
            gate_618: ct.gate_618,
            c,
        };
        host_a_construct(block, a, conn, oc);
        block // SEQ 87 ret 0x18（eax=新块）
    } else {
        // 臂2 SEQ 8a–99：push {0xae6,file,0x630} call 0x6f120628
        oc.events.push(OsTcpEvent::StormAlloc {
            size: ARM2_SIZE,
            file: ALLOC_FILE_TAG,
            tag: ARM2_TAG,
        });
        let block = (oc.storm_alloc)(ARM2_SIZE, ALLOC_FILE_TAG, ARM2_TAG);
        if block == 0 {
            return 0; // SEQ ad je 0x6f166c69 同共享退口
        }
        // SEQ af–c4：站 0x6f166c64 call 宿主 B（7 参 {esi·c1..c6}）
        oc.events.push(OsTcpEvent::HostConstruct {
            host: FN_HOST_B,
            block,
        });
        let b = HostBArgs {
            container_this: this,
            c,
        };
        host_b_construct(block, b, conn, oc);
        block // SEQ d8 ret 0x18
    }
}
