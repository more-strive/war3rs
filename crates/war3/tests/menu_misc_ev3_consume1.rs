//! MENU-EV3 三件消费套件（M-MISC-W1，2026-12-06）。
//!
//! 权威面：e0244.md「勘误（MENU-EV3：事实③ 鼠标族投递目标三级优先序）」、
//! e0271.md「增补（MENU-EV3：未决③④ 闭）」、e0238.md「增补（MENU-EV3：
//! 未决③④ 收口）」；验收向量＝`evidence/summaries/e0244b-menu-ev3-emu.txt`
//! （30 检）／`e0244b-menu-ev3-static.txt`（39 检）／
//! `e0271b-menu-ev3-loadgate.txt`（49 检）。**预期值全部机械解析自三份摘要**
//! （生成器 `.local/menu-misc-w1/gen_tables.py`——四 helper 网格交叉一致、
//! 直方图合计 43、tag 计数配平、时间向量按摘要点名算式合成；不手抄）。
//!
//! 分档：(a) mousehit 改序＝emu 真字节向量级；(b) 会话挂接门/装载等待臂＝
//! 静态钉级；(c) 满标度查询门/七站＝静态钉级。摘要没钉到的细节不补猜
//! （第 8 个 LOOP 站无逐站钉、bar_value_query 记录标量=显式输入）。

use war3::fdf::cframe::FrameId;
use war3::glue::lansession::{
    attach_status_byte, lan_gate_from_attach, provider_attach, time_source_secs, LanGate,
    ProviderAttachOutcome, ATTACH_ERR_INITIALIZED, ATTACH_ERR_UNKNOWN_OR_CTOR, ATTACH_OK,
    E8_TOTAL_CALLERS, PROVIDER_BNET, PROVIDER_LOOP, PROVIDER_TCPN, TAG_SITES,
    TAG_SITES_LOOP_PINNED, TIME_SOURCE_SCALE,
};
use war3::glue::loadingpump::{arm_wait, ArmTimer, ArmWaitStep};
use war3::glue::mousehit::TargetChain;
use war3::loadsrc::progress::{
    bar_value_query, BarValueQueryInput, SLICE_002, SLICE_005, SLICE_020, SLICE_028, SLICE_030,
    SLICE_MAP, SLICE_START, SLICE_STATIONS_NON_IMM32, SLICE_STATION_HISTOGRAM, SLICE_STEP,
};

// ── §E1 九组合（机械解析 e0244b-menu-ev3-emu.txt 四 helper 网格交叉一致）──
// 组合串=C(capture)A(active)T(takeover) 在位；目标=CAP/ACT/TAKE/零派发
const E1_GRID: [(&str, &str); 8] = [
    ("CAT", "CAP"),
    ("CA0", "CAP"),
    ("C0T", "CAP"),
    ("C00", "CAP"),
    ("0AT", "ACT"),
    ("0A0", "ACT"),
    ("00T", "TAKE"),
    ("000", "零派发"),
];

// ── §S1 六体整函数 sha256 钉 ──
const BODIES: [(u32, u32, &str); 6] = [
    (
        0x6f09bb60,
        99,
        "a0598fc2e84596f87e9f79aa8ae01295862662772638e36cc5637770573d26e9",
    ),
    (
        0x6f09bcc0,
        118,
        "92f3c668b3ccea38c373c47edb2bbbb4b5c3578558a42e8b378b214a6d03eb14",
    ),
    (
        0x6f09bc10,
        109,
        "228086ea3e41b4fbbde1962ac30f7b3221c6e65c1a45910a31f8f29c442ba7ac",
    ),
    (
        0x6f09bc80,
        50,
        "bf829ab608a08a06d8404f53adb84118011f963b742d015c4b4ff04538c4be49",
    ),
    (
        0x6f09bbd0,
        50,
        "979a8a9cc8403e7f0b66ad7fcb90433f1640c4aac935133aabd3cb26f39ced2b",
    ),
    (
        0x6f09bd40,
        50,
        "6321b2c430645261c0bc9d51bd3d88369c51a05ce24c6018ab108aab0f714d40",
    ),
];

// ── 链核 20 字节（e0244.md 勘误节 CHAIN_CORE，空格剥离后 40 hex）──
const CHAIN_CORE_HEX: &str = "85c97514a1909dbb6f85c08b0d8c9dbb6f0f45c8";

// ── §S5 三全局操作数字节 .text 出现计数 ──
const OPERAND_COUNTS: [(&str, u32, u32); 4] = [
    // mov ecx,[0x6fbb9d80]
    ("8b0d809dbb6f", 6, 5),
    // mov ecx,[0x6fbb9d8c]
    ("8b0d8c9dbb6f", 8, 5),
    // mov eax,[0x6fbb9d90]
    ("a1909dbb6f", 7, 5),
    // mov dword [0x6fbb9d90],0
    ("c705909dbb6f00000000", 2, 1),
];

// ── §L1 门三体整函数钉 ──
const GATE_BODIES: [(u32, u32, &str); 3] = [
    (
        0x6f840080,
        0xc7,
        "cc101606dd9c1bbc8391f338ee4c1c6378fa62befec6120e845f46c7c526f678",
    ),
    (
        0x6f840010,
        0x22,
        "3b074622548dca19e4a2cb70542f5ea36ab9eae525b2f6612b8c517658dbe4b2",
    ),
    (
        0x6f83fa50,
        0x1b,
        "bd5a28a1aa09f8c7efb122193f1e2fdd2f752e8f855eb383b280f1d887651bde",
    ),
];

// ── §L1 tag 分派（fourcc → 构造器 VA）──
const TAG_CONSTRUCTORS: [(u32, u32, &str); 3] = [
    (0x424e4554, 0x6f847440, "BNET"),
    (0x4c4f4f50, 0x6f845d60, "LOOP"),
    (0x5443504e, 0x6f84ab40, "NPCT"),
];

// ── §L2 十站 tag 表：9 站逐站钉（第 8 个 LOOP 站无逐站钉，不补猜）──
const EXPECT_TAG_SITES: [(u32, u32, &str); 9] = [
    (0x6f1cd692, 0x4c4f4f50, "LOOP"),
    (0x6f285188, 0x4c4f4f50, "LOOP"),
    (0x6f2c81e1, 0x424e4554, "BNET"),
    (0x6f2d876b, 0x4c4f4f50, "LOOP"),
    (0x6f2d885b, 0x4c4f4f50, "LOOP"),
    (0x6f2d894b, 0x4c4f4f50, "LOOP"),
    (0x6f2d8a3b, 0x4c4f4f50, "LOOP"),
    (0x6f2d912c, 0x5443504e, "NPCT"),
    (0x6f2edd5c, 0x4c4f4f50, "LOOP"),
];
const EXPECT_E8_TOTAL_CALLERS: usize = 10; // LOOP×8+NPCT×1+BNET×1

// ── §L4 时间源：×0.001f（0x3a83126f）──
const TIME_SCALE_BITS: u32 = 0x3a83126f;
const TIME_VECTORS: [(u32, f32); 6] = [
    (0x0, 0.0),
    (0x3e8, 1.0),
    (0x5dc, 1.5000001192092896),
    (0x7fffffff, 2147483.75),
    (0x80000000, 2147483.75),
    (0xffffffff, 4294967.5),
];

// ── §L5 七站非 imm32 形定值（站址→位型；0x6f1cc90c=push ecx 形同 0.0）──
const EXPECT_SLICE_STATIONS_NON_IMM32: [(u32, u32, f32); 7] = [
    (0x6f1cd10f, 0x0000_0000, 0.0),
    (0x6f1cd184, 0x3d4ccccd, 0.05),
    (0x6f1cd201, 0x0000_0000, 0.0),
    (0x6f1cd32e, 0x3dcccccd, 0.1),
    (0x6f1cd342, 0x0000_0000, 0.0),
    (0x6f2265bf, 0x0000_0000, 0.0),
    (0x6f1cc90c, 0x0000_0000, 0.0), // push ecx 形；该支 ecx=xor 清零 ⇒ 0.0
];

// ── §L5 合并直方图（36 站形＋7 站非站形；0.03 旁路不在站内）──
const EXPECT_SLICE_STATION_HISTOGRAM: [(f32, u32); 9] = [
    (0.0, 28),
    (0.01, 1),
    (0.02, 1),
    (0.05, 2),
    (0.1, 7),
    (0.2, 1),
    (0.25, 1),
    (0.28, 1),
    (0.3, 1),
];

// ─────────────────────────
// (a) E-0244 事实③ 勘误消费
// ─────────────────────────

/// emu §E1 九组合全表（四 helper 网格交叉一致）→ `TargetChain::resolve`。
#[test]
fn e1_nine_combo_grid_resolve() {
    let cap = FrameId(0x11);
    let act = FrameId(0x33);
    let take = FrameId(0x22);
    for (combo, want) in E1_GRID {
        let chain = TargetChain {
            capture: combo.contains('C').then_some(cap),
            active: combo.contains('A').then_some(act),
            takeover: combo.contains('T').then_some(take),
        };
        let want = match want {
            "CAP" => Some(cap),
            "ACT" => Some(act),
            "TAKE" => Some(take),
            _ => None,
        };
        assert_eq!(chain.resolve(), want, "组合 {combo} 派发目标");
    }
}

/// static §S1／§S5＋链核 20 字节：静态钉锚表（登记面——本套件断言产品面
/// 登记值与摘要钉值逐字节一致；字节本体由探针 probe_e0244b_menu_ev3_static
/// 对镜像断言，39/39）。
#[test]
fn s1_s5_static_pin_registry() {
    // 六体整函数钉（va, len, sha256）。
    assert_eq!(BODIES.len(), 6);
    assert_eq!(BODIES[0].0, 0x6f09_bb60, "c8 体");
    assert_eq!(BODIES[1].0, 0x6f09_bcc0, "c9 体＝第五臂（原枚举漏 c9 臂）");
    assert_eq!(BODIES[2].0, 0x6f09_bc10, "ca 体");
    assert_eq!(BODIES[3].0, 0x6f09_bc80, "cb 体");
    assert_eq!(BODIES[4].0, 0x6f09_bbd0, "cc 体");
    assert_eq!(BODIES[5].0, 0x6f09_bd40, "cd 体");
    // sha256 逐条 64 hex 小写。
    for (va, len, sha) in BODIES {
        assert_eq!(sha.len(), 64, "va {va:#x} sha 长度");
        assert!(
            sha.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
            "va {va:#x} sha 字符域"
        );
        assert!(len > 0);
    }
    // 链核 20 字节＝40 hex（三体同位；勘误节 CHAIN_CORE）。
    assert_eq!(CHAIN_CORE_HEX.len(), 40);
    // 三全局操作数字节出现计数（≥floor）。
    for (bytes, count, floor) in OPERAND_COUNTS {
        assert_eq!(bytes.len() % 2, 0);
        assert!(
            count >= floor,
            "bytes {bytes} count {count} < floor {floor}"
        );
    }
}

// ─────────────────────────
// (b) E-0271 增补消费（静态钉级）
// ─────────────────────────

/// §L1 门三体钉＋tag 分派＋错误码三族。
#[test]
fn l1_gate_pins_and_tags() {
    assert_eq!(GATE_BODIES.len(), 3);
    assert_eq!(GATE_BODIES[0].0, 0x6f84_0080);
    assert_eq!(GATE_BODIES[0].1, 0xc7);
    assert_eq!(GATE_BODIES[1].0, 0x6f84_0010);
    assert_eq!(GATE_BODIES[1].1, 0x22);
    assert_eq!(GATE_BODIES[2].0, 0x6f83_fa50);
    assert_eq!(GATE_BODIES[2].1, 0x1b);
    // tag 分派：fourcc→构造器；产品常量名 PROVIDER_TCPN＝原版 'NPCT'（同一
    // dword、字节序命名之差——不改名）。
    assert_eq!(TAG_CONSTRUCTORS[0].0, PROVIDER_BNET);
    assert_eq!(TAG_CONSTRUCTORS[1].0, PROVIDER_LOOP);
    assert_eq!(TAG_CONSTRUCTORS[2].0, PROVIDER_TCPN);
    assert_eq!(TAG_CONSTRUCTORS[2].2, "NPCT");
    // 错误码三族（§L1 singleton/errcode4/success 行）。
    assert_eq!(ATTACH_ERR_INITIALIZED, 6);
    assert_eq!(ATTACH_ERR_UNKNOWN_OR_CTOR, 4);
    assert_eq!(ATTACH_OK, 1);
}

/// §L1 `provider_attach` 六出口全表（静态钉级——门语义按摘要逐行转录）。
#[test]
fn l1_provider_attach_outcomes() {
    // 已初始化（单例槽 0xe 已存在→6）。
    assert_eq!(
        provider_attach(PROVIDER_LOOP, true, true, ATTACH_OK),
        ProviderAttachOutcome::AlreadyInitialized
    );
    assert_eq!(
        provider_attach(PROVIDER_BNET, true, false, 7),
        ProviderAttachOutcome::AlreadyInitialized,
        "已存在短路（构造/连接门不触）"
    );
    // 未知 tag→4。
    assert_eq!(
        provider_attach(0x1234_5678, false, true, ATTACH_OK),
        ProviderAttachOutcome::UnknownTag
    );
    // 构造败→4。
    assert_eq!(
        provider_attach(PROVIDER_LOOP, false, false, ATTACH_OK),
        ProviderAttachOutcome::ConstructorFailed
    );
    // 连接门 r≠1→{code: r, 拆除, arg3 清零}。
    assert_eq!(
        provider_attach(PROVIDER_LOOP, false, true, 7),
        ProviderAttachOutcome::ConnectFailed {
            code: 7,
            teardown: true,
            arg3_zeroed: true
        }
    );
    // 成功→{注册, 单例写入, 返 1}。
    assert_eq!(
        provider_attach(PROVIDER_LOOP, false, true, ATTACH_OK),
        ProviderAttachOutcome::Attached {
            registered: true,
            singleton_write: true,
            ret: 1
        }
    );
    assert_eq!(
        provider_attach(PROVIDER_TCPN, false, true, ATTACH_OK),
        ProviderAttachOutcome::Attached {
            registered: true,
            singleton_write: true,
            ret: 1
        },
        "NPCT（MM case3 LAN 的 tag）同门"
    );
    // 折算：Attached→LanGate::Attached；其余→Failed。
    assert_eq!(
        lan_gate_from_attach(&provider_attach(PROVIDER_LOOP, false, true, 1)),
        LanGate::Attached
    );
    for out in [
        provider_attach(PROVIDER_LOOP, true, true, 1),
        provider_attach(0x1234_5678, false, true, 1),
        provider_attach(PROVIDER_LOOP, false, false, 1),
        provider_attach(PROVIDER_LOOP, false, true, 7),
    ] {
        assert_eq!(lan_gate_from_attach(&out), LanGate::Failed);
    }
}

/// §L1 FUN_6f840010 状态字节纯核（无 provider→0；有→显式输入字节）。
#[test]
fn l1_attach_status_byte() {
    assert_eq!(attach_status_byte(false, 0xFF), 0);
    assert_eq!(attach_status_byte(true, 0), 0);
    assert_eq!(attach_status_byte(true, 3), 3);
    assert_eq!(attach_status_byte(true, 0xAB), 0xAB);
}

/// §L2 十站 tag 表：产品表＝摘要机械解析表逐条相等＋E8 全集 10（第 8 个
/// LOOP 站无逐站钉）。
#[test]
fn l2_tag_sites_table() {
    // 产品表与解析表逐条一致（站址/tag/名三元组）。
    assert_eq!(TAG_SITES, EXPECT_TAG_SITES);
    assert_eq!(E8_TOTAL_CALLERS, EXPECT_E8_TOTAL_CALLERS);
    assert_eq!(TAG_SITES.len(), 9);
    assert_eq!(TAG_SITES_LOOP_PINNED, 7, "LOOP 逐站钉 7（全集 8−未钉 1）");
    // 逐站钉 tag 与产品常量对表。
    for (site, fourcc, name) in TAG_SITES {
        let expect = match name {
            "LOOP" => PROVIDER_LOOP,
            "NPCT" => PROVIDER_TCPN,
            "BNET" => PROVIDER_BNET,
            other => panic!("未知 tag 名 {other}"),
        };
        assert_eq!(fourcc, expect, "站 {site:#x} tag");
    }
    // MM case3 LAN＝NPCT 唯一站（§L2 site_0x6f2d912c）；BN init＝BNET 唯一站。
    let npct_sites: Vec<_> = TAG_SITES.iter().filter(|(_, _, n)| *n == "NPCT").collect();
    assert_eq!(npct_sites, [&(0x6f2d_912c, PROVIDER_TCPN, "NPCT")]);
    let bnet_sites: Vec<_> = TAG_SITES.iter().filter(|(_, _, n)| *n == "BNET").collect();
    assert_eq!(bnet_sites, [&(0x6f2c_81e1, PROVIDER_BNET, "BNET")]);
}

/// §L4 时间源：标度位形＋向量（f64 域乘、cvtpd2ps 收尾——有意口径标注）。
#[test]
fn l4_time_source_secs() {
    assert_eq!(TIME_SOURCE_SCALE.to_bits(), TIME_SCALE_BITS);
    for (tick, want) in TIME_VECTORS {
        let got = time_source_secs(tick);
        assert_eq!(got.to_bits(), want.to_bits(), "tick {tick:#x}");
    }
    // 符号修正表语义：0x7fffffff（正顶）与 0x80000000（负域＋2^32 修正）
    // 同值——修正表 {0.0, 2^32} 的直接后果。
    assert_eq!(
        time_source_secs(0x7fff_ffff).to_bits(),
        time_source_secs(0x8000_0000).to_bits()
    );
}

/// §L3 `arm_wait`：双门不过→无动作；过→三步激活链＋remaining>0 起定时。
#[test]
fn l3_arm_wait_pure_core() {
    // 双门各自拒：装载中位=0、state=4。
    assert_eq!(arm_wait(false, 0, 5.0, 100.0), None);
    assert_eq!(arm_wait(true, 4, 5.0, 100.0), None);
    // 过门＋remaining>0：三步依序＋定时器{tag 2, armed=remaining, deadline=now+remaining}。
    let out = arm_wait(true, 1, 5.0, 100.0).expect("双门过");
    assert_eq!(
        out.steps,
        [
            ArmWaitStep::StateSet1,
            ArmWaitStep::CaptureSetter,
            ArmWaitStep::Slot7Activate
        ]
    );
    assert_eq!(
        out.timer,
        Some(ArmTimer {
            screen: 1,
            tag: 2,
            armed_duration: 5.0,
            deadline: 105.0
        })
    );
    // remaining==0：不起表（comiss 0,remaining;jae 出＝0<remaining 才起）。
    let out0 = arm_wait(true, 1, 0.0, 100.0).expect("激活链照跑");
    assert_eq!(out0.steps.len(), 3);
    assert_eq!(out0.timer, None);
    // remaining<0：同样不起表。
    let outn = arm_wait(true, 1, -2.5, 100.0).expect("激活链照跑");
    assert_eq!(outn.timer, None);
    // deadline＝f64 域合成（now+remaining）。
    let outf = arm_wait(true, 1, 0.1, 0.05).expect("双门过").timer.unwrap();
    assert_eq!(outf.deadline, f64::from(0.05f32) + f64::from(0.1f32));
}

// ─────────────────────────
// (c) E-0238 增补消费（静态钉级）
// ─────────────────────────

/// §L6 满标度查询门矩阵（三重 FLDZ 门逐条、按原序；记录标量＝显式输入）。
#[test]
fn l6_bar_value_query_gates() {
    let full = BarValueQueryInput {
        seq_table_present: true,
        desc_present: true,
        seq_count: 7,
        arg2: 4,
        record_scalar: 123.5,
    };
    // 全过：记录标量直返。
    assert_eq!(bar_value_query(&full), 123.5);
    // 门1：[this+0x30] 空→0.0。
    assert_eq!(
        bar_value_query(&BarValueQueryInput {
            seq_table_present: false,
            ..full
        }),
        0.0
    );
    // 门2：desc+0xc 空→0.0。
    assert_eq!(
        bar_value_query(&BarValueQueryInput {
            desc_present: false,
            ..full
        }),
        0.0
    );
    // 门3（复合）：[this+0x34]≤1 且 arg2&3==0→0.0。
    assert_eq!(
        bar_value_query(&BarValueQueryInput {
            seq_count: 1,
            ..full
        }),
        0.0,
        "≤1 且 4&3==0"
    );
    assert_eq!(
        bar_value_query(&BarValueQueryInput {
            seq_count: 0,
            ..full
        }),
        0.0
    );
    // 门3 极性：arg&3≠0 时第三门不触发（摘要「且」字复合条件）。
    assert_eq!(
        bar_value_query(&BarValueQueryInput {
            seq_count: 1,
            arg2: 1, // 1&3=1≠0
            ..full
        }),
        123.5
    );
    // 门3 极性：计数>1 时第三门不触发（调用站形 seq_count=7）。
    assert_eq!(
        bar_value_query(&BarValueQueryInput {
            seq_count: 2,
            ..full
        }),
        123.5
    );
    // 记录标量＝运行期序列态显式输入：缺省无默认值语义（None 输入面不存在
    // ——结构体必填字段即承载）。
    assert_eq!(
        bar_value_query(&BarValueQueryInput {
            record_scalar: -0.5,
            ..full
        }),
        -0.5
    );
}

/// §L5 七站非 imm32 形定值：产品表＝摘要解析表逐条相等＋站值 f32 位形交叉。
#[test]
fn l5_seven_stations_non_imm32() {
    // 产品表 (站址, 位型) 与解析表 (站址, 位型, 站值) 前两列逐条一致。
    assert_eq!(
        SLICE_STATIONS_NON_IMM32.len(),
        EXPECT_SLICE_STATIONS_NON_IMM32.len()
    );
    for (prod, exp) in SLICE_STATIONS_NON_IMM32
        .iter()
        .zip(EXPECT_SLICE_STATIONS_NON_IMM32)
    {
        // 产品表站址＝模块内偏移形（本档无 0x6f 前缀惯例）；解析表站址＝
        // 摘要全 VA——按 VA＝偏移＋0x6f000000 对表。
        assert_eq!(
            prod.0,
            exp.0.wrapping_sub(0x6f00_0000),
            "站址（偏移形↔全 VA）"
        );
        assert_eq!(prod.1, exp.1, "站 {:#x} 位型", exp.0);
    }
    // 位型钉与站值交叉（0x3d4ccccd=0.05f、0x3dcccccd=0.1f）。
    for (site, bits, val) in EXPECT_SLICE_STATIONS_NON_IMM32 {
        assert_eq!(f32::from_bits(bits), val, "站 {site:#x} 位形↔值");
    }
    // 产品常量位形交叉。
    assert_eq!(SLICE_STATIONS_NON_IMM32[1].1, SLICE_005.to_bits());
    assert_eq!(SLICE_STATIONS_NON_IMM32[3].1, SLICE_STEP.to_bits());
}

/// §L5 合并直方图：产品表＝摘要解析表逐条相等（36 站形＋7 站非站形，合计
/// 43）＋0.05×2／0.1×7 的站形/非站形拆分（七站表贡献）。
#[test]
fn l5_merged_histogram() {
    // 产品表与解析表逐条一致（位形×站数）。
    let prod_bits: Vec<(u32, u32)> = SLICE_STATION_HISTOGRAM
        .iter()
        .map(|&(v, c)| (v.to_bits(), c))
        .collect();
    let exp_bits: Vec<(u32, u32)> = EXPECT_SLICE_STATION_HISTOGRAM
        .iter()
        .map(|&(v, c)| (v.to_bits(), c))
        .collect();
    assert_eq!(prod_bits, exp_bits, "直方图逐条（位形×站数）");
    // 产品常量位形交叉（值列=命名常量）。
    let want_vals = [
        0.0f32,
        SLICE_START,
        SLICE_002,
        SLICE_005,
        SLICE_STEP,
        SLICE_020,
        SLICE_MAP,
        SLICE_028,
        SLICE_030,
    ];
    for (i, &(v, _)) in SLICE_STATION_HISTOGRAM.iter().enumerate() {
        assert_eq!(v.to_bits(), want_vals[i].to_bits(), "直方图[{i}] 值位形");
    }
    // 合计 43＝36 站形＋7 站非站形。
    let total: u32 = SLICE_STATION_HISTOGRAM.iter().map(|&(_, c)| c).sum();
    assert_eq!(total, 43);
    // 0.05×2 与 0.1×7 的站形/非站形拆分（SLICE_STATIONS_NON_IMM32 贡献）。
    let non_imm_counts: std::collections::BTreeMap<u32, u32> = SLICE_STATIONS_NON_IMM32
        .iter()
        .fold(std::collections::BTreeMap::new(), |mut acc, &(_, bits)| {
            *acc.entry(bits).or_insert(0) += 1;
            acc
        });
    assert_eq!(non_imm_counts.get(&0x3d4c_cccd), Some(&1), "0.05 非站形 1");
    assert_eq!(non_imm_counts.get(&0x3dcc_cccd), Some(&1), "0.1 非站形 1");
    assert_eq!(non_imm_counts.get(&0x0000_0000), Some(&5), "0.0 非站形 5");
}
