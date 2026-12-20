//! JASS 通知链上游排水循环族＋域门助体转录模型（E-0291 取证注记六十；audio 台账
//! 轮 118 落码 AUDIO-DRAINCIRC-W·tr-audio 可写刀⑧·纯模型层）。
//!
//! ① 定位：通知链上游 0x6f0f2c7/2d 段七邻体 own-body 逐句——排水循环族四体
//!    `0x6f0f2c70`/`0x6f0f2ca0`/`0x6f0f2cd0`/`0x6f0f2d00`（同模板 20 条·域驱动
//!    while 形：域 {+0x7c disp8/+0x8c/+0x9c/+0xac disp32} 步距 0x10 四槽·域非零
//!    回环逐圈重读→call [`FN_GATE_2D90`]）＋界查元装载体 twin
//!    [`FN_ELEM_LOAD_2D60`]/[`TWIN_ELEM_LOAD_2740`]（count `[ecx+0x74]`/数组基
//!    `[ecx+0x64]`/arg 槽改写/E9 尾跳 2d90 ret 8 清参纪律保持）＋vt[0] 释放清域
//!    体 [`FN_FREE_2E20`]（静态孤儿）＋双域对门助体 [`FN_GATE_2D90`]。四 callee
//!    上游＝体 A `0x6f0f2d30` 四转发分发（[`super::notif_upstream::fwd_dispatch`]
//!    替身承载面）；助体下游＝位门孪生对 [`FN_BITGATE15`]/[`FN_BITGATE14`]
//!    （own-body 登记不展开＝替身承载）。
//! ② 证据锚：
//!    - 注记六十（`docs/evidence/e0291.md`·audio 台账轮 114·AUDIO-NEIGH7-EV
//!      82993a2a7）：七体 extent PIN＋129 条 SEQ（主面②③④⑤）＋census 三通道×7
//!      ＋jcc/rel 第二通道×8（主面⑥）＋站窗×5（主面④）＋twin/位门孪生/桩
//!      extent（主面⑦/S5）＋带界链逐壁 cc 闭合（主面①）。
//!    - 摘要/探针：`evidence/summaries/e0291-neigh7-ev.txt`（9784B·sha256
//!      `bedd186ca8584fbc6a3ca2849b53741f9feb629c3d289c1c795e075d09de1c0c`·
//!      TOTAL 244）＋`evidence/parsers/probe_audio_neigh7_ev.py`（sha256
//!      `dc06f185e98207963a44f258548180e4fdf424058d64623405122413ed244112`·
//!      244/244 双跑同哈希）＝PIN/SEQ 机读源。
//!    - 既档 join：[`super::notif_upstream::FWD_CALLEES`]（注记五十四 体 A SEQ
//!      站序四 callee 单源）＋[`super::notif_upstream::BAND_PINS`]（同带九体
//!      extent·本模块七体行 live join）＋注记五十四 OUT_A 站窗（体 A→四排水族
//!      站＝[`BODYA_CALL_SITES`]）。
//! ③ 机械转录：七体 thiscall 原语逐句（[`DRAIN_PINS`] 钉表＋[`DRAIN_SEQ_2C70`]/
//!    [`DRAIN_SEQ_2CA0`] 两编码形权威模板＋[`ELEM_LOAD_SEQ_2D60`]/[`GATE_SEQ_2D90`]/
//!    [`FREE_SEQ_2E20`] 各自 SEQ·转录函数按 SEQ 站序落码）——排水体＝域读→空门
//!    直出→{push 转发参→push [域头+8]→ecx=this→call 助体}×N（域逐圈重读＝i14–i17
//!    机读）；助体＝arg2 零门（je 靶＝第二对门块入口 0x6f0f2db0·SEQ 机读＝arg2 零
//!    仍达第二对·散文「直退」不采）→{+0x34,+0x38} 双零才跳过→bit15 位门孪生→
//!    {+0x24,+0x28} 双零才跳过→bit14 位门孪生→ret 8；界查元装载体＝越界/null 元
//!    两退路→arg 槽改写→E9 尾跳（尾调续走＝转录直调·ret 8 清参纪律）；释放清域
//!    体＝[esi] 非零门→vt[0] 间接虚调（arg=1）→[esi]=0 清域写站（槽镜像＝事件
//!    承载）。体 A 四站序列内的四 callee own-body＝本模块转录（替身承载的转录
//!    替换载体＝[`fwd_dispatch_transcribed`]·站序/事件/替身注入面契约恒等保持）。
//! ④ 未决/UNPROVEN（不补猜）：
//!    - 位门孪生 [`FN_BITGATE15`]（bit15 门 `test [esi+0x4c],0x8000`·标签常量
//!      0x5e202d6c）／[`FN_BITGATE14`]（bit14 门·同标签）own-body＝登记不展开
//!      （注记六十 沿留①·逐句另刀）＝替身承载；{+0x34,+0x38}↔bit15 与
//!      {+0x24,+0x28}↔bit14 对应＝机械形差互证·域词语义 UNPROVEN＝注册域窗。
//!    - 四域 {+0x7c,+0x8c,+0x9c,+0xac} 域写方＝注册域窗沿留（模型只读重读形·
//!      排水推进靠替身侧域写）；count +0x74/数组基 +0x64 域词＝同族既有镜像域
//!      （[`super::notif_upstream::HostMirror`] 注记）承原样。
//!    - [`FN_ELEM_LOAD_2D60`]/[`FN_FREE_2E20`] 静态孤儿（E8/E9/dw 三通道零）＝
//!      运行期引用通道未证＝他机承原样（注记六十 沿留④）。
//!    - twin [`TWIN_ELEM_LOAD_2740`]（尾臂唯一静态 caller [`TWIN_CALLER_2EA0`]）/
//!      尾臂宿主 [`FN_TAIL_HOST_39440`]／桩 [`FN_STUB_2E40`]＝登记不展开 extent
//!      （注记六十 主面⑦/S5）。
//! ⑤ 承载边界：纯函数承载·零进程级单源·零引擎全局写站（模型内全部外部域读＝
//!    注入替身·全部外部写＝事件/替身侧）；宿主接线归接线窗；运行期/真设备归
//!    TR-HARNESS（2d60/2e20 运行期通道含内）。

use super::notif_upstream::{UpstreamEvent, FWD_CALLEES};

// ---------------------------------------------------------------------------
// 地址锚（机读；注记六十 主面①③④⑤⑦）
// ---------------------------------------------------------------------------

/// 排水循环族体一 `0x6f0f2c70`（域 +0x7c disp8 短形＝两处 mov 共 −6B）。
pub const FN_DRAIN_2C70: u32 = 0x6f0f_2c70;
/// 排水循环族体二 `0x6f0f2ca0`（域 +0xac disp32）。
pub const FN_DRAIN_2CA0: u32 = 0x6f0f_2ca0;
/// 排水循环族体三 `0x6f0f2cd0`（域 +0x9c disp32）。
pub const FN_DRAIN_2CD0: u32 = 0x6f0f_2cd0;
/// 排水循环族体四 `0x6f0f2d00`（域 +0x8c disp32）。
pub const FN_DRAIN_2D00: u32 = 0x6f0f_2d00;
/// 界查元装载体 `0x6f0f2d60`（静态孤儿·E9 尾跳助体）。
pub const FN_ELEM_LOAD_2D60: u32 = 0x6f0f_2d60;
/// twin 界查元装载体 `0x6f0f2740`（同模板 SEQ 逐条恒等唯尾跳 disp32 一条差·
/// 唯一静态 caller [`TWIN_CALLER_2EA0`]·登记不展开）。
pub const TWIN_ELEM_LOAD_2740: u32 = 0x6f0f_2740;
/// 双域对门助体 `0x6f0f2d90`（21 条·ecx 全程不用·ret 8）。
pub const FN_GATE_2D90: u32 = 0x6f0f_2d90;
/// vt[0] 释放清域体 `0x6f0f2e20`（静态孤儿·slot0(+0x0) 间接虚调）。
pub const FN_FREE_2E20: u32 = 0x6f0f_2e20;
/// 位门孪生 bit15 `0x6f10afe0`（93B/30 ret_cc3 pre_cc3·test [esi+0x4c],0x8000·
/// own-body 登记不展开＝替身承载）。
pub const FN_BITGATE15: u32 = 0x6f10_afe0;
/// 位门孪生 bit14 `0x6f10af80`（93B/30 ret_cc3 pre_cc12·test 0x4000·同标签）。
pub const FN_BITGATE14: u32 = 0x6f10_af80;
/// 尾臂宿主体 `0x6f039440`（98B/37 ret_cc14 pre_cc3·尾片段 0x6f039492 共享臂→
/// 2d90·登记不展开）。
pub const FN_TAIL_HOST_39440: u32 = 0x6f03_9440;
/// twin [`TWIN_ELEM_LOAD_2740`] 唯一静态 caller 体 `0x6f0f2ea0`（带后域·
/// 登记不展开）。
pub const TWIN_CALLER_2EA0: u32 = 0x6f0f_2ea0;
/// 带后桩 `0x6f0f2e40`（3B ret 4＝c20400 非序言形·登记不展开）。
pub const FN_STUB_2E40: u32 = 0x6f0f_2e40;

/// 排水族→助体 call 站（census E8 站·四体逐件）。
pub const ST_2C70_TO_GATE: u32 = 0x6f0f_2c87;
/// [`FN_DRAIN_2CA0`]→助体站。
pub const ST_2CA0_TO_GATE: u32 = 0x6f0f_2cba;
/// [`FN_DRAIN_2CD0`]→助体站。
pub const ST_2CD0_TO_GATE: u32 = 0x6f0f_2cea;
/// [`FN_DRAIN_2D00`]→助体站。
pub const ST_2D00_TO_GATE: u32 = 0x6f0f_2d1a;
/// [`FN_ELEM_LOAD_2D60`]→助体 E9 尾跳站（体尾前站）。
pub const ST_2D60_E9: u32 = 0x6f0f_2d79;
/// twin [`TWIN_ELEM_LOAD_2740`]→助体 E9 尾跳站。
pub const ST_2740_E9: u32 = 0x6f0f_2759;
/// 助体→bit15 位门孪生 call 站。
pub const ST_GATE_TO_15: u32 = 0x6f0f_2dab;
/// 助体→bit14 位门孪生 call 站。
pub const ST_GATE_TO_14: u32 = 0x6f0f_2dbe;
/// [`FN_FREE_2E20`] vt[0] 间接虚调站（arg=1）。
pub const ST_FREE_VT0: u32 = 0x6f0f_2e31;
/// [`FN_FREE_2E20`] 清域写站（`mov dword [esi],0`）。
pub const ST_FREE_CLEAR: u32 = 0x6f0f_2e33;

/// 体 A `0x6f0f2d30`→四排水族站窗（注记五十四 OUT_A join＝四体 census E8 唯一站
/// ×4·站序与 [`super::notif_upstream::FWD_CALLEES`] 逐位配对）。
pub const BODYA_CALL_SITES: [(u32, u32); 4] = [
    (0x6f0f_2d3b, FN_DRAIN_2CA0),
    (0x6f0f_2d43, FN_DRAIN_2CD0),
    (0x6f0f_2d4b, FN_DRAIN_2D00),
    (0x6f0f_2d53, FN_DRAIN_2C70),
];

/// 排水域槽偏移（族体一/二/三/四 承载域·步距 0x10 四槽）。
pub const DOM_2C70: u32 = 0x7c;
/// [`FN_DRAIN_2CA0`] 域。
pub const DOM_2CA0: u32 = 0xac;
/// [`FN_DRAIN_2CD0`] 域。
pub const DOM_2CD0: u32 = 0x9c;
/// [`FN_DRAIN_2D00`] 域。
pub const DOM_2D00: u32 = 0x8c;
/// 数组基域 +0x64（界查元装载体 i6·[`super::notif_upstream::HostMirror::arr_base`]
/// 同域族）。
pub const DOM_ARR_BASE: u32 = 0x64;
/// 计数域 +0x74（界查元装载体 i4·同族既有镜像域）。
pub const DOM_COUNT: u32 = 0x74;
/// 域步距 0x10（四槽 {+0x7c,+0x8c,+0x9c,+0xac} 机读谱）。
pub const DOM_STEP: u32 = 0x10;
/// 助体工作体第一对门域（→bit15 位门孪生）。
pub const GATE_PAIR_A: (u32, u32) = (0x34, 0x38);
/// 助体工作体第二对门域（→bit14 位门孪生）。
pub const GATE_PAIR_B: (u32, u32) = (0x24, 0x28);
/// bit15 位门孪生体内门形 `test [esi+0x4c],0x8000`（own-body 机读·语义 UNPROVEN）。
pub const NODE_BIT15_MASK: u32 = 0x8000;
/// bit14 位门孪生体内门形 `test [esi+0x4c],0x4000`（同上）。
pub const NODE_BIT14_MASK: u32 = 0x4000;
/// 助体工作体链域读 `[域头+8]`（排水体 i11 push [eax+8] 装载位）。
pub const NODE_WORKER_OFF: u32 = 0x8;

// ---------------------------------------------------------------------------
// 钉表（extent/head8/tail6/masked；注记六十 主面①②③④⑤＋S2/S5 机读）
// ---------------------------------------------------------------------------

/// 一条七邻体 extent 钉（族体行带域/站列；机读）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrainPin {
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
    /// 后壁 cc 填充字节数（带界链逐壁闭合）。
    pub post_cc: u32,
    /// head8（序言 8B 机读）。
    pub head8: &'static str,
    /// tail6（体尾 6B 机读）。
    pub tail6: &'static str,
    /// 排水域偏移（非族体行＝0）。
    pub domain_off: u32,
    /// 域编码形（"disp8"/"disp32"；非族体行＝""）。
    pub disp_form: &'static str,
    /// →助体 call 站（非族体行＝0）。
    pub call_site: u32,
    /// 静态孤儿（E8/E9/dw 三通道全零·注记六十 主面⑥）。
    pub orphan: bool,
    /// 体 sha256（机读）。
    pub sha256: &'static str,
    /// 地址归一 masked sha256（机读·四族体互异＝域差）。
    pub masked_sha256: &'static str,
}

/// 七邻体钉表（址序·注记六十 主面① extent＋S2 masked 机读）。
pub const DRAIN_PINS: [DrainPin; 7] = [
    DrainPin {
        name: "drain_2c70",
        start: FN_DRAIN_2C70,
        size: 41,
        count: 20,
        kind: "ret_cc7",
        pre_cc: 15,
        post_cc: 7,
        head8: "558bec568bf18b46",
        tail6: "5f5e5dc20400",
        domain_off: DOM_2C70,
        disp_form: "disp8",
        call_site: ST_2C70_TO_GATE,
        orphan: false,
        sha256: "c6ef3db5bdb8b8ddbd350143d7118b9f6eb35410d202e92b2fd7ae1c73ef9c14",
        masked_sha256: "452eefda2b2598c689b77fb223efcf36ca4e2710e9c8307d7c0dacd92f07ccf8",
    },
    DrainPin {
        name: "drain_2ca0",
        start: FN_DRAIN_2CA0,
        size: 47,
        count: 20,
        kind: "ret_cc1",
        pre_cc: 7,
        post_cc: 1,
        head8: "558bec568bf18b86",
        tail6: "5f5e5dc20400",
        domain_off: DOM_2CA0,
        disp_form: "disp32",
        call_site: ST_2CA0_TO_GATE,
        orphan: false,
        sha256: "640a7585b96f701497f919e66203ba49f134ac62b8ae75c111d83a3863766ad6",
        masked_sha256: "57e8c2abbd775b98fba0e169f2b4bff098f89612dc90dce921cce396b427b364",
    },
    DrainPin {
        name: "drain_2cd0",
        start: FN_DRAIN_2CD0,
        size: 47,
        count: 20,
        kind: "ret_cc1",
        pre_cc: 1,
        post_cc: 1,
        head8: "558bec568bf18b86",
        tail6: "5f5e5dc20400",
        domain_off: DOM_2CD0,
        disp_form: "disp32",
        call_site: ST_2CD0_TO_GATE,
        orphan: false,
        sha256: "145527cfd5aa55b189e939997bbb29204ce2fdb3464f9e633728d99f1e1c2f0c",
        masked_sha256: "b8beaac9ebea8af50f1787957bc90fe510a78ac45a0e90fb39fcc5af3227c514",
    },
    DrainPin {
        name: "drain_2d00",
        start: FN_DRAIN_2D00,
        size: 47,
        count: 20,
        kind: "ret_cc1",
        pre_cc: 1,
        post_cc: 1,
        head8: "558bec568bf18b86",
        tail6: "5f5e5dc20400",
        domain_off: DOM_2D00,
        disp_form: "disp32",
        call_site: ST_2D00_TO_GATE,
        orphan: false,
        sha256: "67adda54ec45823c11d12b33ce660db118ddc82eb1ba81598074a98119fd5b28",
        masked_sha256: "8a8bd5868618c9f4c9fa68988025304aa5490ee2d9e6fc8a8f4dbeb890debb61",
    },
    DrainPin {
        name: "elem_load_2d60",
        start: FN_ELEM_LOAD_2D60,
        size: 34,
        count: 14,
        kind: "ret_cc14",
        pre_cc: 2,
        post_cc: 14,
        head8: "558bec8b55083b51",
        tail6: "00005dc20800",
        domain_off: 0,
        disp_form: "",
        call_site: 0,
        orphan: true,
        sha256: "2d7aafb3dbb0723e02e0092ece8554a2bca9c81c1d7ce2c6f210ee5ede8af18b",
        masked_sha256: "631b7e1fa6bc37afc6614a085d45d91e778243c87e8c44eb44caf733d8f32f25",
    },
    DrainPin {
        name: "gate_2d90",
        start: FN_GATE_2D90,
        size: 56,
        count: 21,
        kind: "ret_cc8",
        pre_cc: 14,
        post_cc: 8,
        head8: "558bec837d0c0056",
        tail6: "005e5dc20800",
        domain_off: 0,
        disp_form: "",
        call_site: 0,
        orphan: false,
        sha256: "b38243ee19c6e81d09102e729ba77865e8c09510a0af23287f015c1d1a776a25",
        masked_sha256: "4d128add93a30fa1b3b6ca0557ce9d16f36ce710a2a48c34aa88c93b6e724ccf",
    },
    DrainPin {
        name: "free_2e20",
        start: FN_FREE_2E20,
        size: 30,
        count: 14,
        kind: "ret_cc2",
        pre_cc: 11,
        post_cc: 2,
        head8: "558bec568b75088b",
        tail6: "005e5dc20400",
        domain_off: 0,
        disp_form: "",
        call_site: 0,
        orphan: true,
        sha256: "36d5c14c15032ef365a0657b742e64be9a7742abf030b6f0432e8c2e8a98d1d6",
        masked_sha256: "36d5c14c15032ef365a0657b742e64be9a7742abf030b6f0432e8c2e8a98d1d6",
    },
];

/// twin [`TWIN_ELEM_LOAD_2740`] extent 钉（登记不展开＝extent 级承载·与
/// [`FN_ELEM_LOAD_2D60`] 全 SEQ 逐条恒等唯尾跳 disp32 一条差）。
pub const TWIN_PIN: DrainPin = DrainPin {
    name: "twin_2740",
    start: TWIN_ELEM_LOAD_2740,
    size: 34,
    count: 14,
    kind: "ret_cc14",
    pre_cc: 15,
    post_cc: 0,                // twin post_cc 未在档（登记不展开·extent 级承原样）
    head8: "558bec8b55083b51", // 同模板序言（注记六十 主面③ 逐条恒等形）
    tail6: "",
    domain_off: 0,
    disp_form: "",
    call_site: 0,
    orphan: false, // E8 恰 1 [0x6f0f2ea0]（TWIN_CALLER_2EA0 体）
    sha256: "d387e023489c6298f9ad8a519db58dec9a9d253c188c4ff5314b06df85144947",
    masked_sha256: "",
};

/// 一条 census 行（E8/E9/dw 三通道入站站址表·jcc/rel 第二通道恒零另注）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CensusRow {
    /// 体名。
    pub name: &'static str,
    /// 体址。
    pub body: u32,
    /// E8 入站站址（站所在体＝宿主）。
    pub e8_sites: &'static [u32],
    /// E9 入站站址（尾跳通道）。
    pub e9_sites: &'static [u32],
    /// .rdata dw 槽（虚表挂载；七邻体全零＝非虚方法）。
    pub dw_sites: &'static [u32],
}

/// census 三通道×7＋twin（注记六十 S3/S5 机读·jcc/rel 第二通道八靶全零＝
/// 负结论双通道成立·[`JCC_REL_NOTE`]）。
pub const CENSUS: [CensusRow; 8] = [
    CensusRow {
        name: "drain_2c70",
        body: FN_DRAIN_2C70,
        e8_sites: &[0x6f0f_2d53],
        e9_sites: &[],
        dw_sites: &[],
    },
    CensusRow {
        name: "drain_2ca0",
        body: FN_DRAIN_2CA0,
        e8_sites: &[0x6f0f_2d3b],
        e9_sites: &[],
        dw_sites: &[],
    },
    CensusRow {
        name: "drain_2cd0",
        body: FN_DRAIN_2CD0,
        e8_sites: &[0x6f0f_2d43],
        e9_sites: &[],
        dw_sites: &[],
    },
    CensusRow {
        name: "drain_2d00",
        body: FN_DRAIN_2D00,
        e8_sites: &[0x6f0f_2d4b],
        e9_sites: &[],
        dw_sites: &[],
    },
    CensusRow {
        name: "elem_load_2d60",
        body: FN_ELEM_LOAD_2D60,
        e8_sites: &[],
        e9_sites: &[],
        dw_sites: &[],
    },
    CensusRow {
        name: "gate_2d90",
        body: FN_GATE_2D90,
        e8_sites: &[
            0x6f03_9498,
            0x6f0f_2c87,
            0x6f0f_2cba,
            0x6f0f_2cea,
            0x6f0f_2d1a,
        ],
        e9_sites: &[0x6f0f_2759, 0x6f0f_2d79],
        dw_sites: &[],
    },
    CensusRow {
        name: "free_2e20",
        body: FN_FREE_2E20,
        e8_sites: &[],
        e9_sites: &[],
        dw_sites: &[],
    },
    CensusRow {
        name: "twin_2740",
        body: TWIN_ELEM_LOAD_2740,
        e8_sites: &[TWIN_CALLER_2EA0],
        e9_sites: &[],
        dw_sites: &[],
    },
];

/// jcc/rel 第二通道注记（.text 全扫 0F 8x/7x/EB 解码复核·八靶全零＝静态零引用
/// 双通道成立；2d60/2e20 全三通道零＝静态孤儿体）。
pub const JCC_REL_NOTE: &str =
    "注记六十 S3：2d60/2e20（＋2c70/2ca0/2cd0/2d00/2d90/2740）jcc/rel 第二通道零";

/// 位门孪生对 extent 钉（登记不展开·注记六十 主面⑦/S5 机读·同 56 8b f1 f7 46 4c
/// 序言模板形 imm32 差）。
pub const BITGATE_PINS: [(u32, u32, u32, u32, u32, &str, &str); 2] = [
    (
        FN_BITGATE15,
        93,
        30,
        3,
        NODE_BIT15_MASK,
        "568bf1f7464c0080",
        "37ec7b47a45029f2375c8e6ce89485df91c8125751381e9be8b10b52bb0bacaf",
    ),
    (
        FN_BITGATE14,
        93,
        30,
        12,
        NODE_BIT14_MASK,
        "568bf1f7464c0040",
        "0acecc9af5b7ee59c3738eba0780e99a4d0d677590e8312aa412eded9b264a9d",
    ),
];

/// 一条排水族槽行（转录函数对位·族钉域/站列投影）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrainSlot {
    /// 体名。
    pub name: &'static str,
    /// 体址。
    pub start: u32,
    /// 排水域偏移。
    pub domain_off: u32,
    /// 域编码形。
    pub disp_form: &'static str,
    /// →助体 call 站。
    pub call_site: u32,
}

/// 四排水族槽表（体 A SEQ 站序＝[`super::notif_upstream::FWD_CALLEES`] 同序；
/// 与 [`DRAIN_PINS`] 前四行逐字段一致）。
pub const DRAIN_SLOTS: [DrainSlot; 4] = [
    DrainSlot {
        name: "drain_2ca0",
        start: FN_DRAIN_2CA0,
        domain_off: DOM_2CA0,
        disp_form: "disp32",
        call_site: ST_2CA0_TO_GATE,
    },
    DrainSlot {
        name: "drain_2cd0",
        start: FN_DRAIN_2CD0,
        domain_off: DOM_2CD0,
        disp_form: "disp32",
        call_site: ST_2CD0_TO_GATE,
    },
    DrainSlot {
        name: "drain_2d00",
        start: FN_DRAIN_2D00,
        domain_off: DOM_2D00,
        disp_form: "disp32",
        call_site: ST_2D00_TO_GATE,
    },
    DrainSlot {
        name: "drain_2c70",
        start: FN_DRAIN_2C70,
        domain_off: DOM_2C70,
        disp_form: "disp8",
        call_site: ST_2C70_TO_GATE,
    },
];

/// [`FWD_CALLEES`] 成员→槽行（站序配对）。
pub fn slot_for(callee: u32) -> Option<&'static DrainSlot> {
    DRAIN_SLOTS.iter().find(|s| s.start == callee)
}

// ---------------------------------------------------------------------------
// SEQ 权威表（S2 机读转抄·一行＝(址, hex, 助记, 操作数)）
// ---------------------------------------------------------------------------

/// 一条 SEQ 行（址·hex·助记·操作数）。
pub type SeqRow = (&'static str, &'static str, &'static str, &'static str);

/// 排水族体一 [`FN_DRAIN_2C70`] 全 20 条 SEQ（disp8 短形权威模板）。
pub const DRAIN_SEQ_2C70: [SeqRow; 20] = [
    ("6f0f2c70", "55", "push", "ebp"),
    ("6f0f2c71", "8bec", "mov", "ebp, esp"),
    ("6f0f2c73", "56", "push", "esi"),
    ("6f0f2c74", "8bf1", "mov", "esi, ecx"),
    ("6f0f2c76", "8b467c", "mov", "eax, dword ptr [esi + 0x7c]"),
    ("6f0f2c79", "85c0", "test", "eax, eax"),
    ("6f0f2c7b", "7417", "je", "0x6f0f2c94"),
    ("6f0f2c7d", "57", "push", "edi"),
    ("6f0f2c7e", "8b7d08", "mov", "edi, dword ptr [ebp + 8]"),
    ("6f0f2c81", "57", "push", "edi"),
    ("6f0f2c82", "ff7008", "push", "dword ptr [eax + 8]"),
    ("6f0f2c85", "8bce", "mov", "ecx, esi"),
    ("6f0f2c87", "e804010000", "call", "0x6f0f2d90"),
    ("6f0f2c8c", "8b467c", "mov", "eax, dword ptr [esi + 0x7c]"),
    ("6f0f2c8f", "85c0", "test", "eax, eax"),
    ("6f0f2c91", "75ee", "jne", "0x6f0f2c81"),
    ("6f0f2c93", "5f", "pop", "edi"),
    ("6f0f2c94", "5e", "pop", "esi"),
    ("6f0f2c95", "5d", "pop", "ebp"),
    ("6f0f2c96", "c20400", "ret", "4"),
];

/// 排水族体二 [`FN_DRAIN_2CA0`] 全 20 条 SEQ（disp32 权威模板·2cd0/2d00 同模板
/// 唯域操作数差＝钉行承载）。
pub const DRAIN_SEQ_2CA0: [SeqRow; 20] = [
    ("6f0f2ca0", "55", "push", "ebp"),
    ("6f0f2ca1", "8bec", "mov", "ebp, esp"),
    ("6f0f2ca3", "56", "push", "esi"),
    ("6f0f2ca4", "8bf1", "mov", "esi, ecx"),
    (
        "6f0f2ca6",
        "8b86ac000000",
        "mov",
        "eax, dword ptr [esi + 0xac]",
    ),
    ("6f0f2cac", "85c0", "test", "eax, eax"),
    ("6f0f2cae", "741a", "je", "0x6f0f2cca"),
    ("6f0f2cb0", "57", "push", "edi"),
    ("6f0f2cb1", "8b7d08", "mov", "edi, dword ptr [ebp + 8]"),
    ("6f0f2cb4", "57", "push", "edi"),
    ("6f0f2cb5", "ff7008", "push", "dword ptr [eax + 8]"),
    ("6f0f2cb8", "8bce", "mov", "ecx, esi"),
    ("6f0f2cba", "e8d1000000", "call", "0x6f0f2d90"),
    (
        "6f0f2cbf",
        "8b86ac000000",
        "mov",
        "eax, dword ptr [esi + 0xac]",
    ),
    ("6f0f2cc5", "85c0", "test", "eax, eax"),
    ("6f0f2cc7", "75eb", "jne", "0x6f0f2cb4"),
    ("6f0f2cc9", "5f", "pop", "edi"),
    ("6f0f2cca", "5e", "pop", "esi"),
    ("6f0f2ccb", "5d", "pop", "ebp"),
    ("6f0f2ccc", "c20400", "ret", "4"),
];

/// 界查元装载体 [`FN_ELEM_LOAD_2D60`] 全 14 条 SEQ。
pub const ELEM_LOAD_SEQ_2D60: [SeqRow; 14] = [
    ("6f0f2d60", "55", "push", "ebp"),
    ("6f0f2d61", "8bec", "mov", "ebp, esp"),
    ("6f0f2d63", "8b5508", "mov", "edx, dword ptr [ebp + 8]"),
    ("6f0f2d66", "3b5174", "cmp", "edx, dword ptr [ecx + 0x74]"),
    ("6f0f2d69", "7313", "jae", "0x6f0f2d7e"),
    ("6f0f2d6b", "8b4164", "mov", "eax, dword ptr [ecx + 0x64]"),
    ("6f0f2d6e", "8b0490", "mov", "eax, dword ptr [eax + edx*4]"),
    ("6f0f2d71", "85c0", "test", "eax, eax"),
    ("6f0f2d73", "7409", "je", "0x6f0f2d7e"),
    ("6f0f2d75", "894508", "mov", "dword ptr [ebp + 8], eax"),
    ("6f0f2d78", "5d", "pop", "ebp"),
    ("6f0f2d79", "e912000000", "jmp", "0x6f0f2d90"),
    ("6f0f2d7e", "5d", "pop", "ebp"),
    ("6f0f2d7f", "c20800", "ret", "8"),
];

/// 双域对门助体 [`FN_GATE_2D90`] 全 21 条 SEQ。
pub const GATE_SEQ_2D90: [SeqRow; 21] = [
    ("6f0f2d90", "55", "push", "ebp"),
    ("6f0f2d91", "8bec", "mov", "ebp, esp"),
    ("6f0f2d93", "837d0c00", "cmp", "dword ptr [ebp + 0xc], 0"),
    ("6f0f2d97", "56", "push", "esi"),
    ("6f0f2d98", "8b7508", "mov", "esi, dword ptr [ebp + 8]"),
    ("6f0f2d9b", "7413", "je", "0x6f0f2db0"),
    ("6f0f2d9d", "837e3400", "cmp", "dword ptr [esi + 0x34], 0"),
    ("6f0f2da1", "7506", "jne", "0x6f0f2da9"),
    ("6f0f2da3", "837e3800", "cmp", "dword ptr [esi + 0x38], 0"),
    ("6f0f2da7", "7407", "je", "0x6f0f2db0"),
    ("6f0f2da9", "8bce", "mov", "ecx, esi"),
    ("6f0f2dab", "e830820100", "call", "0x6f10afe0"),
    ("6f0f2db0", "837e2400", "cmp", "dword ptr [esi + 0x24], 0"),
    ("6f0f2db4", "7506", "jne", "0x6f0f2dbc"),
    ("6f0f2db6", "837e2800", "cmp", "dword ptr [esi + 0x28], 0"),
    ("6f0f2dba", "7407", "je", "0x6f0f2dc3"),
    ("6f0f2dbc", "8bce", "mov", "ecx, esi"),
    ("6f0f2dbe", "e8bd810100", "call", "0x6f10af80"),
    ("6f0f2dc3", "5e", "pop", "esi"),
    ("6f0f2dc4", "5d", "pop", "ebp"),
    ("6f0f2dc5", "c20800", "ret", "8"),
];

/// vt[0] 释放清域体 [`FN_FREE_2E20`] 全 14 条 SEQ。
pub const FREE_SEQ_2E20: [SeqRow; 14] = [
    ("6f0f2e20", "55", "push", "ebp"),
    ("6f0f2e21", "8bec", "mov", "ebp, esp"),
    ("6f0f2e23", "56", "push", "esi"),
    ("6f0f2e24", "8b7508", "mov", "esi, dword ptr [ebp + 8]"),
    ("6f0f2e27", "8b0e", "mov", "ecx, dword ptr [esi]"),
    ("6f0f2e29", "85c9", "test", "ecx, ecx"),
    ("6f0f2e2b", "740c", "je", "0x6f0f2e39"),
    ("6f0f2e2d", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("6f0f2e2f", "6a01", "push", "1"),
    ("6f0f2e31", "ff10", "call", "dword ptr [eax]"),
    ("6f0f2e33", "c70600000000", "mov", "dword ptr [esi], 0"),
    ("6f0f2e39", "5e", "pop", "esi"),
    ("6f0f2e3a", "5d", "pop", "ebp"),
    ("6f0f2e3b", "c20400", "ret", "4"),
];

// ---------------------------------------------------------------------------
// 转录模型（注入面＋四函数族＋转录替换载体）
// ---------------------------------------------------------------------------

/// 一次七邻体站序的可观察事件（未证语义＝事件承载不解释）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrainEvent {
    /// 助体 [`FN_GATE_2D90`] 调用已发（站·arg1=[域头+8] 工作体·arg2=转发参）。
    GateCall {
        /// call 站（族体行 [`DrainPin::call_site`]）。
        site: u32,
        /// 工作体（[域头+8] 装载值）。
        worker: u32,
        /// 转发参（族体 [ebp+8]·edi 承载）。
        arg2: u32,
    },
    /// bit15 位门孪生 [`FN_BITGATE15`] 调用（站 [`ST_GATE_TO_15`]·ecx=工作体）。
    BitGate15 {
        /// call 站。
        site: u32,
        /// 工作体（ecx 位）。
        worker: u32,
    },
    /// bit14 位门孪生 [`FN_BITGATE14`] 调用（站 [`ST_GATE_TO_14`]）。
    BitGate14 {
        /// call 站。
        site: u32,
        /// 工作体（ecx 位）。
        worker: u32,
    },
    /// 界查元装载体 arg 槽改写＋E9 尾跳续走（站 [`ST_2D60_E9`]·ret 8 清参纪律）。
    ElemTailJump {
        /// 尾跳站。
        site: u32,
        /// 改写后的 arg1＝数组元素（[基+下标*4]）。
        element: u32,
        /// 透传 arg2（[ebp+0xc] 保持）。
        arg2: u32,
    },
    /// vt[0] 间接虚调释放（站 [`ST_FREE_VT0`]·slot0(+0x0) 形·arg=1）。
    VtSlot0Release {
        /// call 站。
        site: u32,
        /// 槽内对象（[esi] 读值）。
        obj: u32,
        /// 虚调栈参（push 1 机读）。
        arg: u32,
    },
    /// 域槽清零写站（站 [`ST_FREE_CLEAR`]·模型不持槽镜像＝事件承载）。
    SlotClear {
        /// 写站。
        site: u32,
        /// 被清槽指针（[ebp+8]）。
        slot: u32,
    },
}

/// 界查元装载体双臂产物（退路臂＝ret 8 零事件·尾跳臂＝ret 8 清参续走）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElemLoadOutcome {
    /// 退路臂（越界 "bounds"／null 元 "null"·jae/je→ret 8）。
    Rejected(&'static str),
    /// 尾跳臂（E9→助体续走已转录执行）。
    TailJumped(u32),
}

/// 注入面（对象域读替身＋元素读替身＋位门孪生替身＋vt[0] 替身＋事件记录；
/// 零全局写＝无状态镜像载体）。
pub struct DrainHooks<'a> {
    /// 对象域读替身 (对象, 偏移)→值（排水域 {+0x7c..}/工作体 {+0x34,+0x38,
    /// +0x24,+0x28}/+0x74 计数/+0x64 数组基/[域头+8]/[esi] 槽对象/vt 基）。
    pub obj_reader: &'a mut dyn FnMut(u32, u32) -> u32,
    /// 数组元素读替身 (基, 下标)→元素（界查元装载体 [eax+edx*4] 站）。
    pub elem_at: &'a mut dyn FnMut(u32, u32) -> u32,
    /// bit15 位门孪生替身 (ecx=工作体)〔own-body 登记不展开〕。
    pub bitgate15: &'a mut dyn FnMut(u32),
    /// bit14 位门孪生替身 (ecx=工作体)。
    pub bitgate14: &'a mut dyn FnMut(u32),
    /// vt[0] slot0 虚调替身 (对象, 栈参)（[eax] 间接形·元素类归属 UNPROVEN）。
    pub vt_slot0: &'a mut dyn FnMut(u32, u32),
    /// 事件记录。
    pub events: &'a mut Vec<DrainEvent>,
}

/// 排水循环族体转录（20 条同模板·域驱动 while 形·[`DRAIN_SEQ_2CA0`] 权威）：
/// 域读→空门直出（i6/i7 je·零事件零工作体读）→循环 {arg2=转发参·arg1=[域头+8]
/// 装载→[`DrainEvent::GateCall`]→call 助体（[`gate_helper`] 直调转录）→域逐圈
/// 重读（i14/i15 机读·非零回环 jne 循环头＝push edi 站）}→域零出口 pop×2/ret 4。
pub fn drain_body(this: u32, arg: u32, slot: &DrainSlot, h: &mut DrainHooks) {
    let mut head = (h.obj_reader)(this, slot.domain_off); // i5 mov eax,[esi+域]
    if head == 0 {
        return; // i6/i7 test/je 出口（edi 未压＝空门直出）
    }
    // i8 push edi＋i9 mov edi,[ebp+8]（转发参入 edi·转录按参承载）
    loop {
        // i10 push edi（arg2 位）＋i11 push [eax+8]（arg1=工作体）
        let worker = (h.obj_reader)(head, NODE_WORKER_OFF);
        h.events.push(DrainEvent::GateCall {
            site: slot.call_site,
            worker,
            arg2: arg,
        });
        // i12 mov ecx,esi＋i13 call 0x6f0f2d90（助体转录直调）
        gate_helper(worker, arg, h);
        // i14/i15 域重读＋i16/i17 test/jne 回环（逐圈重读机读）
        head = (h.obj_reader)(this, slot.domain_off);
        if head == 0 {
            break;
        }
    }
    // i17 pop edi＋i18–i20 pop esi/pop ebp/ret 4（出口）
}

/// 双域对门助体 [`FN_GATE_2D90`] 转录（21 条·[`GATE_SEQ_2D90`] 权威）：arg2 零
/// 门（i6 je 靶＝0x6f0f2db0＝第二对门块入口·SEQ 机读＝arg2 零仍达第二对·注记
/// 散文「直退」不采）→第一对 {+0x34,+0x38} 双零才跳过（首非零短路＝f38 不读·
/// 机读序）→[`DrainEvent::BitGate15`]＋替身→第二对 {+0x24,+0x28} 同形→
/// [`DrainEvent::BitGate14`]＋替身→出口 ret 8。ecx 位机读「全程不用」＝不建模。
pub fn gate_helper(worker: u32, arg2: u32, h: &mut DrainHooks) {
    if arg2 != 0 {
        // i7 cmp [esi+0x34],0→jne 直入；i9 cmp [esi+0x38],0→je 跳过（双零才跳过）
        let f34 = (h.obj_reader)(worker, GATE_PAIR_A.0);
        if f34 != 0 || (h.obj_reader)(worker, GATE_PAIR_A.1) != 0 {
            h.events.push(DrainEvent::BitGate15 {
                site: ST_GATE_TO_15,
                worker,
            });
            (h.bitgate15)(worker);
        }
    }
    // 第二对（arg2 零路径亦到达＝i6 je 靶机读）
    let f24 = (h.obj_reader)(worker, GATE_PAIR_B.0);
    if f24 != 0 || (h.obj_reader)(worker, GATE_PAIR_B.1) != 0 {
        h.events.push(DrainEvent::BitGate14 {
            site: ST_GATE_TO_14,
            worker,
        });
        (h.bitgate14)(worker);
    }
    // i19–i21 pop esi/pop ebp/ret 8
}

/// 界查元装载体 [`FN_ELEM_LOAD_2D60`] 转录（14 条·[`ELEM_LOAD_SEQ_2D60`] 权威）：
/// 越界门（jae→退路臂 ret 8 零事件）→数组基装载→元素读→null 元门（je→退路）→
/// arg 槽改写（元转参·i10）→E9 尾跳助体（站 [`ST_2D60_E9`]·尾调续走＝转录直调
/// [`gate_helper`]·ret 8 清参纪律保持）。
pub fn elem_load(this: u32, idx: u32, arg2: u32, h: &mut DrainHooks) -> ElemLoadOutcome {
    let count = (h.obj_reader)(this, DOM_COUNT); // i3/i4 cmp edx,[ecx+0x74]
    if idx >= count {
        return ElemLoadOutcome::Rejected("bounds"); // i5 jae 退路臂
    }
    let base = (h.obj_reader)(this, DOM_ARR_BASE); // i6 mov eax,[ecx+0x64]
    let elem = (h.elem_at)(base, idx); // i7 mov eax,[eax+edx*4]
    if elem == 0 {
        return ElemLoadOutcome::Rejected("null"); // i8/i9 test/je 退路臂
    }
    h.events.push(DrainEvent::ElemTailJump {
        site: ST_2D60_E9,
        element: elem,
        arg2,
    }); // i10 arg 槽改写＋i11/i12 E9 尾跳
    gate_helper(elem, arg2, h); // 尾调续走（助体转录直调）
    ElemLoadOutcome::TailJumped(elem)
}

/// vt[0] 释放清域体 [`FN_FREE_2E20`] 转录（14 条·[`FREE_SEQ_2E20`] 权威·静态
/// 孤儿＝运行期引用通道他机沿留）：[esi] 非零门→vt 基读→push 1→`call [eax]`
/// ＝slot0(+0x0) 间接虚调（元素类归属 UNPROVEN＝替身）→[esi]=0 清域写站
/// （模型不持槽镜像＝[`DrainEvent::SlotClear`] 事件承载）→出口 ret 4。
pub fn free_slot(slot: u32, h: &mut DrainHooks) {
    let obj = (h.obj_reader)(slot, 0); // i4/i5 mov ecx,[esi]
    if obj == 0 {
        return; // i6/i7 test/je 出口
    }
    let _vt = (h.obj_reader)(obj, 0); // i8 mov eax,[ecx]＝vt 基
    h.events.push(DrainEvent::VtSlot0Release {
        site: ST_FREE_VT0,
        obj,
        arg: 1,
    }); // i9 push 1＋i10 call [eax]
    (h.vt_slot0)(obj, 1);
    h.events.push(DrainEvent::SlotClear {
        site: ST_FREE_CLEAR,
        slot,
    }); // i11 mov dword [esi],0
}

/// 体 A 四转发分发 [`super::notif_upstream::fwd_dispatch`] 四替身承载的**逐句
/// 转录替换载体**（tr-audio 可写刀⑧·站序/事件/替身注入面契约恒等保持）：站序
/// ＝[`FWD_CALLEES`]（2ca0→2cd0→2d00→2c70）逐站 [`UpstreamEvent::FwdCall`]＋
/// 替身缝通知（`notif_upstream::UpstreamHooks::fwd_callee` 契约形·缝名转承）＋
/// [`drain_body`] own-body 转录执行。`notif_upstream::fwd_dispatch` 本体替身
/// 承载保留＝既有套件契约形（同轮姊妹窗文件面·零触碰）；本载体为其逐句转录
/// 形＝接线归后续域窗（一行委托）。
pub fn fwd_dispatch_transcribed(
    this: u32,
    arg: u32,
    fwd_seam: &mut dyn FnMut(u32, u32, u32),
    fwd_events: &mut Vec<UpstreamEvent>,
    h: &mut DrainHooks,
) {
    for &callee in FWD_CALLEES.iter() {
        fwd_events.push(UpstreamEvent::FwdCall(callee)); // call X 站序
        fwd_seam(callee, this, arg); // 替身注入面契约保持
        let slot = slot_for(callee).expect("FWD_CALLEES member has drain slot row");
        drain_body(this, arg, slot, h); // own-body 逐句转录
    }
}
