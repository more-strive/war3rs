//! OsTcp 连接构造分派双宿主域转录模型验收向量（E-0291 取证注记五十九；
//! render 台账 R273·RENDER-OSTCPHOST-W 消费窗 2026-12-20·tr-render 可写刀
//! 「OsTcp 连接构造分派双宿主域转录刀」落码验收）。
//!
//! 证据契约（在档，零新取证——消费窗零 REA job）：
//! - 权威面＝`docs/evidence/e0291.md` 取证注记五十九（R273 RENDER-HST2ST-EV
//!   fb626a8cc）：宿主 A 0x6f15aac0 own-body 全 SEQ 210B/72 条 ret0x20_cc＋宿主 B
//!   0x6f15af90 166B/59 条 ret0x1c_cc＋容器 0x6f166ba0 219B/68 条 ret0x18_cc＋
//!   R268 候选 0x6f15aac3/0x6f15af93 非函数边界勘正证伪（真界各前 3B＝55 8b ec
//!   SEH 帧起点）＋census 三通道＋SEH 三 eh 桩＋vt 双表 8 槽＋caller 谱。
//! - 既档 join＝R268 注记五十三（send 面 0x6f165800/census 站窗）＋R270 注记五十
//!   七（查体 0x6f164140/断开辅助 0x6f1604a0/标签/Storm!#401 0x6f120628）＋R266
//!   槽窗（vt B 槽 6/7）＋e0278（__CxxFrameHandler3/cookie）＋e0341（容器引用级）。
//! - 摘要检查计数：`evidence/summaries/render-hst2st-ev.txt` 197/197（sha256
//!   `2ddf1d74faa93bbdd85dd97658c9485646b8ca5d0958fa949853d803c56101de`）。
//! - 模型来源＝在库探针 PIN 机械引用（`probe_render_hst2st_ev.py` SEQ 表·双跑同
//!   哈希 --check 复跑 PASS）：模型逐句转录、钉值机械引用，期望值绝不取自本实现
//!   输出（测试内期望表逐条自注记/摘要原文转抄）。
//! - UNPROVEN＝vt 域词（表形域窗沿留⑤）／IOCP 运行期接线（沿留⑨他机）／容器
//!   [+0x618] 门旗写方（沿留⑧）／容器三站上游归容（沿留①）／init5 own-body
//!   （沿留②）／断开臂 callee own-body（沿留⑦）——全部事件/替身承载不解释。
//!
//! 验收向量：U0 体锚钉表＋候选勘正；U1 宿主 A 站序（败臂/门零/断开臂三路径）；
//! U2 宿主 B 站序（门零/断开臂/败臂机械差）；U3 容器双臂分派（臂1/臂2/alloc 败
//! 共享退口）；U4 vt 双表＋共享槽 join；U5 SEH/GS 域＋站表＋边界链 join；
//! U6 census 三通道常量；U7 摘要哈希门。`--nocapture` 输出 `OSTCP-HOST` 行。

use std::path::Path;

mod common;

use war3::render::ostcp_host::{
    container_dispatch, host_a_construct, host_b_construct, ConnMirror, ContainerMirror, HostAArgs,
    HostBArgs, OsTcpEvent, OsTcpHooks, ALLOC_FILE_TAG, ALLOC_LAST_ARG, ARM1_SIZE, ARM1_TAG,
    ARM2_SIZE, ARM2_TAG, CANDIDATE_CORRECTIONS, CONTAINER_CENSUS_E8, CONTAINER_FAIL_EXIT, EH_A,
    EH_B, EH_C, FIELD_60_OFF, FN_BODY_CHECK, FN_CALL_166220, FN_CONTAINER, FN_DISCONNECT,
    FN_FAIL_HELPER, FN_FRAME_HANDLER, FN_HOST_A, FN_HOST_B, FN_INIT5, FN_JOIN, FN_SEC_COOKIE_CHECK,
    FN_SEND_GUARDED, FN_STORM_ALLOC, FUNCINFOS, GATE_618_OFF, GS_COOKIE, HOST_A_CENSUS_E8,
    HOST_A_GATE_TARGET, HOST_A_SITE, HOST_B_CENSUS_E8, HOST_B_GATE_TARGET, HOST_B_SITE,
    IAT_IOCP_NAME, IAT_IOCP_SLOT, OSTCP_PINS, R270_JOIN_BODY, SIZE_FLAG_630_OFF, SOCK_OFF,
    STATION_A, STATION_B, VT_A_SLOTS, VT_B_SLOTS, VT_HOST_A, VT_HOST_B,
};

/// 仓库根（读摘要钉值用）。
fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// 注入替身记录面（返回值可配·事件顺记）。
struct Rig {
    allocs: Vec<(u32, u32, u32)>,
    init5s: Vec<(u32, [u32; 5])>,
    iocps: Vec<(u32, u32, u32, u32)>,
    sends: Vec<(u32, u32, u32)>,
    bodies: Vec<u32>,
    dis_a: Vec<(u32, u32, u32)>,
    dis_b: Vec<(u32, u32)>,
    c166220s: Vec<u32>,
    joins: Vec<u32>,
    fails: Vec<(u32, u32)>,
    events: Vec<OsTcpEvent>,
    alloc_ret: u32,
    iocp_ret: u32,
    body_ret: u32,
}

impl Rig {
    fn new() -> Self {
        Self {
            allocs: Vec::new(),
            init5s: Vec::new(),
            iocps: Vec::new(),
            sends: Vec::new(),
            bodies: Vec::new(),
            dis_a: Vec::new(),
            dis_b: Vec::new(),
            c166220s: Vec::new(),
            joins: Vec::new(),
            fails: Vec::new(),
            events: Vec::new(),
            alloc_ret: 0x7000_0001,
            iocp_ret: 0x7000_0002,
            body_ret: 0,
        }
    }
}

/// 在调用方作用域展开 OsTcpHooks（edition 2021 逐字段精确捕获 disjoint 面·
/// 同 audio_notifup make_up 形）。
macro_rules! make_oc {
    ($rig:expr, $name:ident) => {
        let alloc_ret = $rig.alloc_ret;
        let iocp_ret = $rig.iocp_ret;
        let body_ret = $rig.body_ret;
        let mut storm_alloc = |size: u32, file: u32, tag: u32| {
            $rig.allocs.push((size, file, tag));
            alloc_ret
        };
        let mut init5 = |this: u32, args: [u32; 5]| $rig.init5s.push((this, args));
        let mut iocp_associate = |sock: u32, port: u32, key: u32, last: u32| {
            $rig.iocps.push((sock, port, key, last));
            iocp_ret
        };
        let mut send_guarded = |this: u32, a1: u32, a2: u32| $rig.sends.push((this, a1, a2));
        let mut body_check = |this: u32| {
            $rig.bodies.push(this);
            body_ret
        };
        let mut disconnect_280_a = |ecx: u32, s1: u32, s2: u32| $rig.dis_a.push((ecx, s1, s2));
        let mut disconnect_280_b = |ecx: u32, s1: u32| $rig.dis_b.push((ecx, s1));
        let mut call_166220 = |this: u32| $rig.c166220s.push(this);
        let mut join_160040 = |this: u32| $rig.joins.push(this);
        let mut fail_helper = |this: u32, arg: u32| $rig.fails.push((this, arg));
        let mut $name = OsTcpHooks {
            storm_alloc: &mut storm_alloc,
            init5: &mut init5,
            iocp_associate: &mut iocp_associate,
            send_guarded: &mut send_guarded,
            body_check: &mut body_check,
            disconnect_280_a: &mut disconnect_280_a,
            disconnect_280_b: &mut disconnect_280_b,
            call_166220: &mut call_166220,
            join_160040: &mut join_160040,
            fail_helper: &mut fail_helper,
            events: &mut $rig.events,
        };
    };
}

/// 宿主 A 测试参（c5/c6 即门参对·注记 SEQ [ebp+0x20]/[ebp+0x24]）。
fn args_a(c5: u32, c6: u32) -> HostAArgs {
    HostAArgs {
        container_this: 0x1111,
        gate_618: 0x2222,
        c: [0x0101, 0x0202, 0x0303, 0x0404, c5, c6],
    }
}

/// 宿主 B 测试参（c5 即 ecx 参·c6 即门第二参）。
fn args_b(c5: u32, c6: u32) -> HostBArgs {
    HostBArgs {
        container_this: 0x1111,
        c: [0x0101, 0x0202, 0x0303, 0x0404, c5, c6],
    }
}

/// 带初值镜像。
fn conn() -> ConnMirror {
    ConnMirror {
        vt: 0,
        sock_4: 0xaaaa,
        field_60: 0xbbbb,
        size_flag_630: 0,
    }
}

/// U0 体锚钉表（注记五十九 主面②③④＋S12 原文转抄）＋R268 候选勘正对。
#[test]
fn u0_pins_and_candidate_corrections() {
    let exp: [(&str, u32, u32, u32, &str, u32, &str); 4] = [
        (
            "host_A",
            0x6f15aac0,
            210,
            72,
            "ret0x20_cc",
            0,
            "8fa945e7418a1b8781dee175620bffeb947eb481f12d4d4492384107428e63f8",
        ),
        (
            "host_B",
            0x6f15af90,
            166,
            59,
            "ret0x1c_cc",
            2,
            "390e674bfe3dcff947b256ab6a50c81feeb0c0bb3b06fb2ce8b5c1ab1ec4ed28",
        ),
        (
            "container",
            0x6f166ba0,
            219,
            68,
            "ret0x18_cc",
            2,
            "0de9cb23299f2575b94ae8787a13c3f1a3a28ccbd9be721e1860a4e35eb4258f",
        ),
        (
            "init5",
            0x6f15b0d0,
            130,
            37,
            "ret0x14_cc",
            7,
            "a72b15feadbebf65842e11b4e1be8ab1111fff55b0579deb0df0d53435e8d22c",
        ),
    ];
    assert_eq!(OSTCP_PINS.len(), 4, "OSTCP-HOST U0: four pins");
    for (i, pin) in OSTCP_PINS.iter().enumerate() {
        let (name, start, size, count, kind, pre_cc, sha) = exp[i];
        assert_eq!(pin.name, name, "OSTCP-HOST U0 [{}]: name", name);
        assert_eq!(pin.start, start, "OSTCP-HOST U0 [{}]: start", name);
        assert_eq!(pin.size, size, "OSTCP-HOST U0 [{}]: size", name);
        assert_eq!(pin.count, count, "OSTCP-HOST U0 [{}]: insns", name);
        assert_eq!(pin.kind, kind, "OSTCP-HOST U0 [{}]: form", name);
        assert_eq!(pin.pre_cc, pre_cc, "OSTCP-HOST U0 [{}]: pre-wall cc", name);
        assert_eq!(pin.sha256, sha, "OSTCP-HOST U0 [{}]: sha256", name);
    }
    // 候选勘正（注记五十九 主面①）：候选 extent 207B/70 与 163B/57·真界=候选−3
    assert_eq!(
        CANDIDATE_CORRECTIONS.len(),
        2,
        "OSTCP-HOST U0: two candidates"
    );
    let (name, cand, cand_size, true_start, true_size, head8) = CANDIDATE_CORRECTIONS[0];
    assert_eq!(name, "cand_A", "OSTCP-HOST U0 [cand_A]: label");
    assert_eq!(cand, 0x6f15aac3, "OSTCP-HOST U0 [cand_A]: candidate addr");
    assert_eq!(cand_size, 207, "OSTCP-HOST U0 [cand_A]: candidate extent");
    assert_eq!(true_start, 0x6f15aac0, "OSTCP-HOST U0 [cand_A]: true start");
    assert_eq!(cand - true_start, 3, "OSTCP-HOST U0 [cand_A]: cand-3 delta");
    assert_eq!(true_size, 210, "OSTCP-HOST U0 [cand_A]: true size");
    assert_eq!(
        head8, "558bec6aff6828a3",
        "OSTCP-HOST U0 [cand_A]: true head8"
    );
    let (name2, cand2, cand2_size, true2, true2_size, head82) = CANDIDATE_CORRECTIONS[1];
    assert_eq!(name2, "cand_B", "OSTCP-HOST U0 [cand_B]: label");
    assert_eq!(cand2, 0x6f15af93, "OSTCP-HOST U0 [cand_B]: candidate addr");
    assert_eq!(cand2_size, 163, "OSTCP-HOST U0 [cand_B]: candidate extent");
    assert_eq!(true2, 0x6f15af90, "OSTCP-HOST U0 [cand_B]: true start");
    assert_eq!(cand2 - true2, 3, "OSTCP-HOST U0 [cand_B]: cand-3 delta");
    assert_eq!(true2_size, 166, "OSTCP-HOST U0 [cand_B]: true size");
    assert_eq!(
        head82, "558bec6aff6888a3",
        "OSTCP-HOST U0 [cand_B]: true head8"
    );
    println!("OSTCP-HOST U0 ok: 4 pins + candidate corrections (R268 refuted)");
}

/// U1 宿主 A 站序三路径（注记五十九 主面② SEQ 站序）。
#[test]
fn u1_host_a_station_order() {
    // 路径① IOCP 败臂：[Init5, IocpAssociate, FailHelper(0)]·返 this
    let mut rig = Rig::new();
    rig.iocp_ret = 0;
    let mut st = conn();
    make_oc!(rig, oc);
    let ret = host_a_construct(0x5000, args_a(0x77, 0x88), &mut st, &mut oc);
    assert_eq!(ret, 0x5000, "OSTCP-HOST U1 [败臂]: returns this");
    assert_eq!(
        rig.events,
        vec![
            OsTcpEvent::Init5 {
                this: 0x5000,
                args: [0x1111, 0x0101, 0x0202, 0x0303, 0x0404]
            },
            OsTcpEvent::IocpAssociate {
                sock: 0xaaaa,
                port: 0x2222,
                key: 0x5000,
                last: 0
            },
            OsTcpEvent::FailHelper {
                this: 0x5000,
                arg: 0
            },
        ],
        "OSTCP-HOST U1 [败臂]: event order"
    );
    assert_eq!(
        rig.iocps[0],
        (0xaaaa, 0x2222, 0x5000, 0),
        "OSTCP-HOST U1 [败臂]: iocp args (sock,port,key,0)"
    );
    assert_eq!(
        rig.fails,
        vec![(0x5000, 0)],
        "OSTCP-HOST U1 [败臂]: fail helper (this,0)"
    );
    assert!(
        rig.sends.is_empty() && rig.joins.is_empty(),
        "OSTCP-HOST U1 [败臂]: no send/join"
    );
    assert_eq!(st.vt, VT_HOST_A, "OSTCP-HOST U1 [败臂]: vt write");
    assert_eq!(st.size_flag_630, 1, "OSTCP-HOST U1 [败臂]: +0x630=1");

    // 路径② 门零（c5=0→[ebp+0x20]==0 je 跳 send）＋查体零→汇合
    let mut rig = Rig::new();
    rig.body_ret = 0;
    let mut st = conn();
    make_oc!(rig, oc);
    let ret = host_a_construct(0x5001, args_a(0, 0x88), &mut st, &mut oc);
    assert_eq!(ret, 0x5001, "OSTCP-HOST U1 [门零]: returns this");
    assert_eq!(
        rig.events,
        vec![
            OsTcpEvent::Init5 {
                this: 0x5001,
                args: [0x1111, 0x0101, 0x0202, 0x0303, 0x0404]
            },
            OsTcpEvent::IocpAssociate {
                sock: 0xaaaa,
                port: 0x2222,
                key: 0x5001,
                last: 0
            },
            OsTcpEvent::BodyCheck { this: 0x5001 },
            OsTcpEvent::Join160040 { this: 0x5001 },
        ],
        "OSTCP-HOST U1 [门零]: skip send, still body-check, join"
    );

    // 路径③ 门非零＋查体非零→断开臂双 callee＋汇合
    let mut rig = Rig::new();
    rig.body_ret = 0x1234;
    let mut st = conn();
    make_oc!(rig, oc);
    let ret = host_a_construct(0x5002, args_a(0x77, 0x88), &mut st, &mut oc);
    assert_eq!(ret, 0x5002, "OSTCP-HOST U1 [断开臂]: returns this");
    assert_eq!(
        rig.events[2..],
        [
            OsTcpEvent::SendGuarded {
                this: 0x5002,
                a1: 0x77,
                a2: 0x88
            },
            OsTcpEvent::BodyCheck { this: 0x5002 },
            OsTcpEvent::Dis280TwoArg {
                ecx: 0xbbbb,
                s1: 1,
                s2: 0x5002
            },
            OsTcpEvent::Call166220 { this: 0x5002 },
            OsTcpEvent::Join160040 { this: 0x5002 },
        ],
        "OSTCP-HOST U1 [断开臂]: send→body→dis(1,this)→166220→join"
    );
    assert_eq!(
        rig.sends[0],
        (0x5002, 0x77, 0x88),
        "OSTCP-HOST U1 [断开臂]: send args (c5,c6)"
    );
    assert_eq!(
        rig.dis_a[0],
        (0xbbbb, 1, 0x5002),
        "OSTCP-HOST U1 [断开臂]: 0x162280 A-form (ecx=[+0x60],1,this)"
    );
    println!("OSTCP-HOST U1 ok: host A three paths");
}

/// U2 宿主 B 站序三路径（注记五十九 主面③·与 A 机械差如实）。
#[test]
fn u2_host_b_station_order() {
    // 路径① 门零＋查体零→败臂 (this,1)·不走 send/汇合
    let mut rig = Rig::new();
    rig.body_ret = 0;
    let mut st = conn();
    make_oc!(rig, oc);
    let ret = host_b_construct(0x6000, args_b(0, 0x99), &mut st, &mut oc);
    assert_eq!(ret, 0x6000, "OSTCP-HOST U2 [门零]: returns this");
    assert_eq!(
        rig.events,
        vec![
            OsTcpEvent::Init5 {
                this: 0x6000,
                args: [0x1111, 0x0101, 0x0202, 0x0303, 0x0404]
            },
            OsTcpEvent::BodyCheck { this: 0x6000 },
            OsTcpEvent::FailHelper {
                this: 0x6000,
                arg: 1
            },
        ],
        "OSTCP-HOST U2 [门零]: skip send, body, fail helper (this,1)"
    );
    assert_eq!(st.vt, VT_HOST_B, "OSTCP-HOST U2 [门零]: vt write");
    assert_eq!(
        st.size_flag_630, 0,
        "OSTCP-HOST U2 [门零]: B does not write +0x630 (mechanical diff vs A)"
    );
    assert!(
        rig.joins.is_empty(),
        "OSTCP-HOST U2 [门零]: B never joins 0x6f160040"
    );

    // 路径② 门非零＋查体非零→断开臂单参形
    let mut rig = Rig::new();
    rig.body_ret = 0x5678;
    let mut st = conn();
    make_oc!(rig, oc);
    let ret = host_b_construct(0x6001, args_b(0x33, 0x99), &mut st, &mut oc);
    assert_eq!(ret, 0x6001, "OSTCP-HOST U2 [断开臂]: returns this");
    assert_eq!(
        rig.events[1..],
        [
            OsTcpEvent::SendGuarded {
                this: 0x6001,
                a1: 0x33,
                a2: 0x99
            },
            OsTcpEvent::BodyCheck { this: 0x6001 },
            OsTcpEvent::Dis280OneArg {
                ecx: 0xbbbb,
                s1: 0x6001
            },
        ],
        "OSTCP-HOST U2 [断开臂]: send→body→dis one-arg form"
    );
    assert!(
        rig.dis_a.is_empty() && rig.fails.is_empty(),
        "OSTCP-HOST U2 [断开臂]: no A-form disconnect / no fail helper"
    );

    // 路径③ 门零＋查体非零→仍查体＋断开（门只跳 send）
    let mut rig = Rig::new();
    rig.body_ret = 1;
    let mut st = conn();
    make_oc!(rig, oc);
    let ret = host_b_construct(0x6002, args_b(0, 0x99), &mut st, &mut oc);
    assert_eq!(ret, 0x6002, "OSTCP-HOST U2 [门零断开]: returns this");
    assert_eq!(
        rig.events[1..],
        [
            OsTcpEvent::BodyCheck { this: 0x6002 },
            OsTcpEvent::Dis280OneArg {
                ecx: 0xbbbb,
                s1: 0x6002
            },
        ],
        "OSTCP-HOST U2 [门零断开]: gate skips send only"
    );
    println!("OSTCP-HOST U2 ok: host B three paths");
}

/// U3 容器双臂分派（注记五十九 主面④·[+0x618] 门选臂＋alloc 败共享退口）。
#[test]
fn u3_container_dual_arm_dispatch() {
    // 臂1（gate!=0）：alloc 0x650/tag 0xadc→站 A call 宿主 A
    let mut rig = Rig::new();
    rig.body_ret = 0;
    let ct = ContainerMirror { gate_618: 0x2222 };
    let mut st = conn();
    make_oc!(rig, oc);
    let block = container_dispatch(
        0x1111,
        [0x0101, 0x0202, 0x0303, 0x0404, 0x77, 0x88],
        &ct,
        &mut st,
        &mut oc,
    );
    assert_eq!(block, 0x7000_0001, "OSTCP-HOST U3 [臂1]: returns new block");
    assert_eq!(
        rig.allocs[0],
        (ARM1_SIZE, ALLOC_FILE_TAG, ARM1_TAG),
        "OSTCP-HOST U3 [臂1]: alloc (0x650, file, 0xadc)"
    );
    assert_eq!(
        rig.events[0],
        OsTcpEvent::StormAlloc {
            size: 0x650,
            file: ALLOC_FILE_TAG,
            tag: 0xadc
        },
        "OSTCP-HOST U3 [臂1]: storm alloc event"
    );
    assert_eq!(
        rig.events[1],
        OsTcpEvent::HostConstruct {
            host: FN_HOST_A,
            block: 0x7000_0001
        },
        "OSTCP-HOST U3 [臂1]: station A host construct"
    );
    // 宿主 A init5 收 (容器this, c1..c4)·门旗进 IOCP port
    assert_eq!(
        rig.init5s[0],
        (0x7000_0001, [0x1111, 0x0101, 0x0202, 0x0303, 0x0404]),
        "OSTCP-HOST U3 [臂1]: host A init5 (this,(p1,c1..c4))"
    );
    assert_eq!(
        rig.iocps[0],
        (0xaaaa, 0x2222, 0x7000_0001, 0),
        "OSTCP-HOST U3 [臂1]: iocp port==gate_618 value"
    );

    // 臂2（gate==0）：alloc 0x630/tag 0xae6→站 B call 宿主 B
    let mut rig = Rig::new();
    rig.body_ret = 0;
    let ct = ContainerMirror { gate_618: 0 };
    let mut st = conn();
    make_oc!(rig, oc);
    let block = container_dispatch(
        0x1111,
        [0x0101, 0x0202, 0x0303, 0x0404, 0x33, 0x99],
        &ct,
        &mut st,
        &mut oc,
    );
    assert_eq!(block, 0x7000_0001, "OSTCP-HOST U3 [臂2]: returns new block");
    assert_eq!(
        rig.allocs[0],
        (ARM2_SIZE, ALLOC_FILE_TAG, ARM2_TAG),
        "OSTCP-HOST U3 [臂2]: alloc (0x630, file, 0xae6)"
    );
    assert_eq!(
        rig.events[1],
        OsTcpEvent::HostConstruct {
            host: FN_HOST_B,
            block: 0x7000_0001
        },
        "OSTCP-HOST U3 [臂2]: station B host construct"
    );
    assert_eq!(
        rig.init5s[0],
        (0x7000_0001, [0x1111, 0x0101, 0x0202, 0x0303, 0x0404]),
        "OSTCP-HOST U3 [臂2]: host B init5 (this,(p1..p5))"
    );
    assert!(
        rig.iocps.is_empty(),
        "OSTCP-HOST U3 [臂2]: no IOCP (B 零 IAT 调)"
    );

    // alloc 败共享退口：返 0·无宿主站
    let mut rig = Rig::new();
    rig.alloc_ret = 0;
    let ct = ContainerMirror { gate_618: 0x2222 };
    let mut st = conn();
    make_oc!(rig, oc);
    let block = container_dispatch(
        0x1111,
        [0x0101, 0x0202, 0x0303, 0x0404, 0x77, 0x88],
        &ct,
        &mut st,
        &mut oc,
    );
    assert_eq!(block, 0, "OSTCP-HOST U3 [败退]: returns 0 (shared exit)");
    assert_eq!(
        rig.events,
        vec![OsTcpEvent::StormAlloc {
            size: 0x650,
            file: ALLOC_FILE_TAG,
            tag: 0xadc
        }],
        "OSTCP-HOST U3 [败退]: only alloc event (je 0x6f166c69)"
    );
    println!("OSTCP-HOST U3 ok: container dual-arm + fail exit");
}

/// U4 vt 双表 8 槽（注记五十九 S9 机读）＋共享槽 join＋R266 槽窗 join。
#[test]
fn u4_vt_tables() {
    assert_eq!(VT_HOST_A, 0x6f963918, "OSTCP-HOST U4: host A vt table");
    assert_eq!(VT_HOST_B, 0x6f963960, "OSTCP-HOST U4: host B vt table");
    let exp_a = [
        0x6f1655d0, 0x6f161dd0, 0x6f15db40, 0x6f15ef50, 0x6f15d510, 0x6f1611d0, 0x6f160040,
        0x6f15f860,
    ];
    let exp_b = [
        0x6f165600, 0x6f161dd0, 0x6f15db70, 0x6f15ef50, 0x6f15d890, 0x6f1611e0, 0x6f160080,
        0x6f15f860,
    ];
    assert_eq!(VT_A_SLOTS, exp_a, "OSTCP-HOST U4: vt A 8 slots");
    assert_eq!(VT_B_SLOTS, exp_b, "OSTCP-HOST U4: vt B 8 slots");
    // 共享槽 idx1/3/7＝0x6f161dd0/0x6f15ef50/0x6f15f860（摘要 S9 断言同谱）
    assert_eq!(VT_A_SLOTS[1], VT_B_SLOTS[1], "OSTCP-HOST U4: shared slot 1");
    assert_eq!(VT_A_SLOTS[3], VT_B_SLOTS[3], "OSTCP-HOST U4: shared slot 3");
    assert_eq!(VT_A_SLOTS[7], VT_B_SLOTS[7], "OSTCP-HOST U4: shared slot 7");
    assert_ne!(
        VT_A_SLOTS[0], VT_B_SLOTS[0],
        "OSTCP-HOST U4: slot0 differ (two concrete classes)"
    );
    // A 槽 7＝宿主 A 汇合 call 靶同址 join（0x6f160040）
    assert_eq!(
        VT_A_SLOTS[6], 0x6f160040,
        "OSTCP-HOST U4: vt A slot6 == join callee 0x6f160040 (机读同址 join)"
    );
    // B 槽 5/6＝R266 槽窗既钉 0x6f1611e0/0x6f160080 join
    assert_eq!(
        VT_B_SLOTS[5], 0x6f1611e0,
        "OSTCP-HOST U4: vt B slot5 == R266 槽窗 join"
    );
    assert_eq!(
        VT_B_SLOTS[6], 0x6f160080,
        "OSTCP-HOST U4: vt B slot6 == R266 槽窗 join"
    );
    println!("OSTCP-HOST U4 ok: vt tables + shared slots + joins");
}

/// U5 SEH/GS 域＋站表＋门靶＋边界链 join（注记五十九 主面⑤·e0278 join）。
#[test]
fn u5_seh_gs_and_stations() {
    assert_eq!(EH_A, 0x6f8ba328, "OSTCP-HOST U5: eh stub A");
    assert_eq!(EH_B, 0x6f8ba388, "OSTCP-HOST U5: eh stub B");
    assert_eq!(EH_C, 0x6f8ba9f2, "OSTCP-HOST U5: eh stub C");
    assert_eq!(
        FUNCINFOS,
        [0x6fada974, 0x6fada9a0, 0x6fadabd0],
        "OSTCP-HOST U5: three FuncInfo (magic 0x19930522 .rdata×3·地址面)"
    );
    assert_eq!(GS_COOKIE, 0x6fb6a774, "OSTCP-HOST U5: /GS cookie");
    assert_eq!(
        FN_FRAME_HANDLER, 0x6f771234,
        "OSTCP-HOST U5: __CxxFrameHandler3 thunk"
    );
    assert_eq!(
        FN_SEC_COOKIE_CHECK, 0x6f771125,
        "OSTCP-HOST U5: security_check_cookie"
    );
    // 站内偏移（机读证·指令边界）
    assert_eq!(
        HOST_A_SITE,
        FN_HOST_A + 0x95,
        "OSTCP-HOST U5: host A site off 0x95"
    );
    assert_eq!(
        HOST_B_SITE,
        FN_HOST_B + 0x5c,
        "OSTCP-HOST U5: host B site off 0x5c"
    );
    assert_eq!(
        STATION_A,
        FN_CONTAINER + 0x73,
        "OSTCP-HOST U5: station A off 0x73"
    );
    assert_eq!(
        STATION_B,
        FN_CONTAINER + 0xc4,
        "OSTCP-HOST U5: station B off 0xc4"
    );
    assert_eq!(
        CONTAINER_FAIL_EXIT,
        FN_CONTAINER + 0xc9,
        "OSTCP-HOST U5: shared fail exit off 0xc9 (臂2 epilogue 序列起点)"
    );
    // 门失败跳靶（je 靶＝跳过 send 直达查体）
    assert_eq!(
        HOST_A_GATE_TARGET,
        FN_HOST_A + 0x9a,
        "OSTCP-HOST U5: host A gate target off 0x9a"
    );
    assert_eq!(
        HOST_B_GATE_TARGET,
        FN_HOST_B + 0x61,
        "OSTCP-HOST U5: host B gate target off 0x61"
    );
    // send 站靶面恒等
    assert_eq!(
        FN_SEND_GUARDED, 0x6f165800,
        "OSTCP-HOST U5: send face (R268 join)"
    );
    assert_eq!(
        FN_BODY_CHECK, 0x6f164140,
        "OSTCP-HOST U5: body check (R270 join)"
    );
    assert_eq!(
        FN_DISCONNECT, 0x6f162280,
        "OSTCP-HOST U5: disconnect (R270 form)"
    );
    assert_eq!(
        FN_FAIL_HELPER, 0x6f1604a0,
        "OSTCP-HOST U5: fail helper (e0341)"
    );
    assert_eq!(FN_JOIN, 0x6f160040, "OSTCP-HOST U5: join callee");
    assert_eq!(
        FN_CALL_166220, 0x6f166220,
        "OSTCP-HOST U5: second disconnect callee"
    );
    assert_eq!(FN_INIT5, 0x6f15b0d0, "OSTCP-HOST U5: init5 anchor");
    assert_eq!(
        FN_STORM_ALLOC, 0x6f120628,
        "OSTCP-HOST U5: Storm!#401 pad (R267/R270 join)"
    );
    // IAT
    assert_eq!(IAT_IOCP_SLOT, 0x6f94e2f0, "OSTCP-HOST U5: IAT slot");
    assert_eq!(
        IAT_IOCP_NAME, "KERNEL32.dll!CreateIoCompletionPort",
        "OSTCP-HOST U5: IAT live resolve name"
    );
    // 域偏移
    assert_eq!(SOCK_OFF, 0x4, "OSTCP-HOST U5: sock field off");
    assert_eq!(
        FIELD_60_OFF, 0x60,
        "OSTCP-HOST U5: disconnect arg field off"
    );
    assert_eq!(SIZE_FLAG_630_OFF, 0x630, "OSTCP-HOST U5: size flag off");
    assert_eq!(GATE_618_OFF, 0x618, "OSTCP-HOST U5: container gate off");
    assert_eq!(
        ALLOC_FILE_TAG, 0x6f9636dc,
        "OSTCP-HOST U5: W32\\OsTcp.cpp tag"
    );
    assert_eq!(
        ALLOC_LAST_ARG, 0,
        "OSTCP-HOST U5: alloc 4th arg (共享 push 0)"
    );
    // 边界链 A→R270 0x6f15ac40（pre4 join 锚体）
    assert_eq!(
        R270_JOIN_BODY, 0x6f15ac40,
        "OSTCP-HOST U5: R270 chain tail join body"
    );
    println!("OSTCP-HOST U5 ok: SEH/GS + stations + joins");
}

/// U6 census 三通道常量（注记五十九 主面⑤：宿主 E8 各恰 1＝容器站·容器 E8 恰 3）。
#[test]
fn u6_census_constants() {
    assert_eq!(
        HOST_A_CENSUS_E8,
        [STATION_A],
        "OSTCP-HOST U6: host A E8 == [station A]"
    );
    assert_eq!(
        HOST_B_CENSUS_E8,
        [STATION_B],
        "OSTCP-HOST U6: host B E8 == [station B]"
    );
    assert_eq!(
        CONTAINER_CENSUS_E8,
        [0x6f15f3f6, 0x6f15f434, 0x6f1664bb],
        "OSTCP-HOST U6: container E8 == three stations (归容沿留①)"
    );
    println!("OSTCP-HOST U6 ok: census constants");
}

/// U7 摘要哈希门：sha256 钉＋首行 marker（197/197 检查计数在探针 stdout·
/// 摘要文件字节恒等即钉）。
#[test]
fn u7_summary_hash_gate() {
    let path = repo_root()
        .join("evidence")
        .join("summaries")
        .join("render-hst2st-ev.txt");
    let data =
        std::fs::read(&path).unwrap_or_else(|e| panic!("OSTCP-HOST U7: read {:?}: {}", path, e));
    let got = common::sha256(&data);
    assert_eq!(
        got.iter().map(|b| format!("{:02x}", b)).collect::<String>(),
        "2ddf1d74faa93bbdd85dd97658c9485646b8ca5d0958fa949853d803c56101de",
        "OSTCP-HOST U7: summary sha256 pin"
    );
    let text = String::from_utf8(data).expect("OSTCP-HOST U7: utf-8");
    assert!(
        text.contains("RENDER-HST2ST-EV R273 probe"),
        "OSTCP-HOST U7: header marker"
    );
    assert!(
        text.contains("0x6f166ba0"),
        "OSTCP-HOST U7: container anchor marker"
    );
    println!("OSTCP-HOST U7 ok: summary hash gate");
}
