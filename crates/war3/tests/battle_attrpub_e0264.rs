//! E-0264 增补⑥ 属性提供者发布体消费验收（ATTRPUB-W 纯消费写码窗，对局线——
//! 零 REA job、零 War3.exe 启动/attach）。
//!
//! 权威面＝`docs/evidence/e0264.md`「增补：UPRES-EV 取证窗对未决①②④⑤⑥⑦⑧⑨⑩的
//! 收窄」节 ⑥（死亡期双属性「清零」翻案＝属性提供者发布体）。预期值一律**机械解析**
//! （不手抄）：
//! - `evidence/summaries/e0264b-emu.txt`（sha256 钉值）§3：门序规则两行（死亡位
//!   `[u+0x5c]&0x100`→退订；生命侧 `[u+0x20]&0x40` ∧ 符号非负；法力侧 上限
//!   `[prov+0x84]>0` 经 `FUN_6f03ae60` 读 `[u+0xc0/0xc4]` 句柄对）与落点行
//!   （`FUN_6f045670(节点,&值)` 推送／`FUN_6f03af40(容器,&out,&值,0x6fbb81d4)`
//!   建节点存 `[u+0xb4]/[u+0xd8]`）与 PASS 行（生命侧 6 例＋法力侧 3 例）；
//! - 案例表＝探针 `evidence/parsers/probe_e0264b_emu.py`（sha256 钉值；可复跑不改）
//!   §3 的 `run(F_PUBHP/F_PUBMP, u, flags5c, flags20, value, node, cap, pair)` 逐行
//!   regex 级解析——8 跑＋hp-create-arg 形例＝摘要 6＋3 九例；
//! - 详情档增补节 ⑥ 行 token（`unit+0xb0`／`unit+0xd4`、容器 `[u+0x98]/[u+0xb8]`、
//!   节点 `vt=0x6f952910`、`FUN_6f0454d0`、**非清零语义**）。
//!
//! 期望落点（退订／推送／建节点）由摘要规则行**独立复述**推导（字面常量不经
//! `provider_publish`——库侧常量漂移即红），再与纯核输出逐例对拍。
//!
//! 衔接验收：`kill_unit` 死亡退订两站（只退订＋句柄清零、不清属性值——值域归
//! E-0240 生命链；E-0264 面⑤旧读「清零站」已翻案，产品本无清零行为，零行为改动）。

mod common;

use std::path::Path;

use war3::world_runtime::unit_attrs::provider_publish::{
    self as pp, AttrPublishEnv, AttrValue, PublishOutcome, PublishSlot,
};
use war3::world_runtime::unit_attrs::{state, unit_flags_5c, UnitAttrState, UnitBoundaryEvent};

const SHA_SUMMARY: &str = "2043292d00a01a110a0248aa2b883ed40d10e540092ed48161b66c413f9bdb27";
const SHA_PROBE: &str = "72322e67ed1dee7c6cb0f083d5741a8dfc30927cda7c595745c4341649db9f04";

/// 探针 hp-push 例的预置节点句柄替身（探针侧为堆分配非零指针；位值任意非零）。
const NODE_SENTINEL: u32 = 0x0b0b_0001;
/// MockEnv 建节点句柄基（探针 FUN_6f0454d0 替身回 rig.alloc 非零柄）。
const CREATED_HANDLE_BASE: u32 = 0x0c0c_0000;

fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_evidence(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn sha256_lf_hex(bytes: &[u8]) -> String {
    // LF 归一后再哈希（git archive 对文本件按 autocrlf 出 CRLF——e0318 sha256_lf 同例）。
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    common::sha256(&lf)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

// ── E0：证据文件钉值＋权威文本 token（机械解析面） ──

#[test]
fn e0_evidence_pins_and_authority_tokens() {
    let summary = read_evidence("evidence/summaries/e0264b-emu.txt");
    assert_eq!(sha256_lf_hex(&summary), SHA_SUMMARY, "摘要钉值");
    let summary = String::from_utf8(summary).unwrap();
    for tok in [
        "§3 属性发布体 FUN_6f67fc20（生命侧）/ FUN_6f67fd40（法力侧）",
        "FUN_6f037350 解析、FUN_6f045670 推送、FUN_6f0454d0 建表、FUN_6f3c64f0 退订替身",
        "门=死亡位([u+0x5c]&0x100)→退订；生命侧 [u+0x20]&0x40 ∧ 符号非负；法力侧 上限([prov+0x84])>0（FUN_6f03ae60 读 [u+0xc0/0xc4] 句柄对）",
        "有提供者→FUN_6f045670(节点,&值)；无→FUN_6f03af40(容器,&out,&值,0x6fbb81d4) 建节点存 [u+0xb4]/[u+0xd8]",
        "[PASS] 生命侧 6 例＋法力侧 3 例门序/实参/落点一致",
    ] {
        assert!(summary.contains(tok), "摘要缺 token：{tok}");
    }

    let probe = read_evidence("evidence/parsers/probe_e0264b_emu.py");
    assert_eq!(sha256_lf_hex(&probe), SHA_PROBE, "探针钉值");

    // 详情档增补节 ⑥ 行（token 在档；原文不改，只消费）。
    let md = String::from_utf8(read_evidence("docs/evidence/e0264.md")).unwrap();
    let line = md
        .lines()
        .find(|l| l.contains("翻案＝属性提供者发布体"))
        .expect("详情档 ⑥ 翻案行在档");
    for tok in [
        "FUN_67fc20（+0xb0 生命侧）/FUN_67fd40（+0xd4 法力侧）＝同构双体",
        "死亡位([u+0x5c]&0x100)→**只退订**（FUN_6f3c64f0(&句柄)）",
        "[u+0x20]&0x40∧符号非负",
        "上限(FUN_6f03ae60 读 [u+0xc0/0xc4] 句柄对→[prov+0x84])>0",
        "有提供者（[u+0xb4]/[u+0xd8] 句柄解析）→FUN_6f045670(节点,&值) 推送",
        "FUN_6f03af40/FUN_6f404e60(容器 [u+0x98]/[u+0xb8],&out,&值,0x6fbb81d4) 建句柄",
        "节点 {vt=0x6f952910,引用计数,-1,-1} 经 FUN_6f0454d0 入容器表",
        "**非清零语义**",
    ] {
        assert!(line.contains(tok), "详情档 ⑥ 行缺 token：{tok}");
    }
}

// ── E1：§3 案例表机械解析＋纯核九例对拍 ──

/// 探针 §3 单案例（自 `run(F_PUBxx, unit, flags5c, flags20, value, node, cap, pair)` 行）。
struct ProbeCase {
    side: PublishSlot,
    flags5c: u32,
    flags20: u32,
    /// 第 5 参字面量（生命侧=生命值；法力侧写 [u+0xb0] 与法力无关）。
    value: f64,
    /// 第 6 参非零（探针 `node` 标识符=预置非零句柄；`0`=无句柄）。
    has_node: bool,
    /// 第 7 参 cap（探针写 [prov+0x84]；pair 恒 True——断言于解析处）。
    cap: f64,
}

fn parse_int_expr(s: &str) -> u32 {
    s.split('|')
        .map(|p| {
            let p = p.trim();
            let v = if let Some(h) = p.strip_prefix("0x") {
                u32::from_str_radix(h, 16)
            } else {
                p.parse::<u32>()
            };
            v.unwrap_or_else(|_| panic!("整数字面量：{p}"))
        })
        .sum()
}

fn parse_probe_cases(src: &str) -> Vec<ProbeCase> {
    let mut out = Vec::new();
    for line in src.lines() {
        let Some(i) = line.find("run(F_PUB") else {
            continue;
        };
        let inside = &line[i + 4..];
        let Some(j) = inside.rfind(')') else { continue };
        let args: Vec<&str> = inside[..j].split(',').map(str::trim).collect();
        assert_eq!(args.len(), 8, "探针 run() 形参面变化：{line}");
        let side = match args[0] {
            "F_PUBHP" => PublishSlot::Life,
            "F_PUBMP" => PublishSlot::Mana,
            other => panic!("未知发布体选择器：{other}"),
        };
        assert_eq!(args[7], "True", "pair 恒 True：{line}");
        let node = args[5];
        assert!(node == "0" || node == "node", "node 参形变化：{line}");
        out.push(ProbeCase {
            side,
            flags5c: parse_int_expr(args[2]),
            flags20: parse_int_expr(args[3]),
            value: args[4].parse().expect("value 浮点字面量"),
            has_node: node != "0",
            cap: parse_int_expr(args[6]) as f64,
        });
    }
    out
}

/// 摘要 §3 规则行独立复述（字面常量不经 `provider_publish`——常量漂移即红）。
fn expected_outcome(c: &ProbeCase) -> PublishOutcome {
    const DEATH_BIT: u32 = 0x100; // [u+0x5c]&0x100 → 退订
    const LIFE_GATE_BIT: u32 = 0x40; // [u+0x20]&0x40 ∧ 符号非负
    let dead = c.flags5c & DEATH_BIT != 0;
    let gate = match c.side {
        PublishSlot::Life => {
            (c.flags20 & LIFE_GATE_BIT) != 0 && !((c.value as f32).is_sign_negative())
        }
        PublishSlot::Mana => c.cap > 0.0, // 上限 [prov+0x84] > 0
    };
    if dead || !gate {
        PublishOutcome::Unsubscribed
    } else if c.has_node {
        // [u+0xb4]/[u+0xd8] 句柄已有节点 → 推送。
        PublishOutcome::Pushed
    } else {
        // 句柄为零 → 建节点＋句柄存回。
        PublishOutcome::Created
    }
}

#[derive(Default)]
struct MockEnv {
    calls: Vec<MockCall>,
    created: u32,
    /// 最近一次建节点回柄（create 返回值原样记录）。
    last_created: u32,
}

#[derive(Debug, Clone, PartialEq)]
enum MockCall {
    Unsub(PublishSlot),
    Push(PublishSlot, u32, AttrValue),
    Create(PublishSlot, AttrValue),
}

impl AttrPublishEnv for MockEnv {
    fn unsubscribe(&mut self, slot: PublishSlot) {
        self.calls.push(MockCall::Unsub(slot));
    }

    fn push(&mut self, slot: PublishSlot, node: u32, value: AttrValue) {
        self.calls.push(MockCall::Push(slot, node, value));
    }

    fn create(&mut self, slot: PublishSlot, value: AttrValue) -> u32 {
        self.calls.push(MockCall::Create(slot, value));
        self.created += 1;
        self.last_created = CREATED_HANDLE_BASE + self.created;
        self.last_created
    }
}

#[test]
fn e1_publish_gate_sequence_nine_cases() {
    let probe = String::from_utf8(read_evidence("evidence/parsers/probe_e0264b_emu.py")).unwrap();
    let cases = parse_probe_cases(&probe);
    // 探针 §3：生命侧 5 跑＋法力侧 3 跑；摘要 PASS 行 6＋3 例＝生命 5 跑＋create-arg 形例。
    assert_eq!(cases.len(), 8, "案例跑数");
    assert_eq!(
        cases.iter().filter(|c| c.side == PublishSlot::Life).count(),
        5,
        "生命侧跑数"
    );
    assert_eq!(
        cases.iter().filter(|c| c.side == PublishSlot::Mana).count(),
        3,
        "法力侧跑数"
    );

    let mut unsub = 0usize;
    let mut pushed = 0usize;
    let mut created = 0usize;
    for (idx, case) in cases.iter().enumerate() {
        let want = expected_outcome(case);
        let mut node = if case.has_node { NODE_SENTINEL } else { 0 };
        let mut env = MockEnv::default();
        let got = match case.side {
            PublishSlot::Life => pp::publish_life(
                &mut env,
                case.flags5c,
                case.flags20,
                case.value as f32,
                &mut node,
            ),
            PublishSlot::Mana => {
                // 探针 rig 未写 [u+0xd4]（值面恒 0，摘要未钉 MP 值内容）；cap=案例第 7 参。
                pp::publish_mana(&mut env, case.flags5c, case.cap as f32, 0, &mut node)
            }
        };
        assert_eq!(got, want, "case {idx} 落点不符");
        match want {
            PublishOutcome::Unsubscribed => {
                unsub += 1;
                assert_eq!(
                    env.calls,
                    vec![MockCall::Unsub(case.side)],
                    "case {idx} 退订支调用序"
                );
                assert_eq!(node, 0, "case {idx} 退订后句柄清零（hp-dead 例钉）");
            }
            PublishOutcome::Pushed => {
                pushed += 1;
                let value = match case.side {
                    PublishSlot::Life => AttrValue::Life(case.value as f32),
                    PublishSlot::Mana => AttrValue::Mana(0),
                };
                assert_eq!(
                    env.calls,
                    vec![MockCall::Push(case.side, NODE_SENTINEL, value)],
                    "case {idx} 推送实参（ECX=句柄值本身）"
                );
                assert_eq!(node, NODE_SENTINEL, "case {idx} 推送后句柄保持");
            }
            PublishOutcome::Created => {
                created += 1;
                assert_eq!(env.calls.len(), 1, "case {idx} 建节点支调用序");
                let (slot, value) = match &env.calls[0] {
                    MockCall::Create(s, v) => (*s, *v),
                    other => panic!("case {idx} 首调非建节点：{other:?}"),
                };
                assert_eq!(slot, case.side, "case {idx} 容器侧别");
                match slot {
                    // hp-create-arg 例：create 值位型＝案例值位型（探针 rig.r32(logi[0][3])==bits(1.0)）。
                    PublishSlot::Life => assert_eq!(
                        value,
                        AttrValue::Life(case.value as f32),
                        "case {idx} 生命值位型直传"
                    ),
                    // 法力侧值域 [u+0xd4]＝rig 恒 0（执行台未钉值内容）。
                    PublishSlot::Mana => assert_eq!(value, AttrValue::Mana(0), "case {idx} 法力值"),
                }
                assert_eq!(node, env.last_created, "case {idx} 句柄存回");
                assert_ne!(node, 0, "case {idx} 句柄非零");
            }
        }
    }
    // 落点分布＝探针 9 例：5 退订（hp-dead/hp-no40/hp-neg/mp-cap0/mp-dead）
    // ＋1 推送（hp-push）＋2 建节点（hp-create/mp-create）＋hp-create-arg 形例＝6＋3。
    assert_eq!((unsub, pushed, created), (5, 1, 2), "落点分布");
}

// ── E2：kill_unit 死亡退订衔接 ──

#[test]
fn e2_kill_unit_death_unsubscribe_hookup() {
    let mut st = UnitAttrState::new();
    st.record_or_default_mut(0x1).life_attr_node = 0x1111_1111;
    st.record_or_default_mut(0x1).mana_attr_node = 0x2222_2222;
    st.enable_trace();
    state::kill_unit(&mut st, 0x1);

    // E-0240 契约保持：SetLife{0.0} 事件原样且不新增事件族（死亡不清属性值——值域
    // 归生命链/hero 域，翻案结论：死亡期不清零）。
    assert_eq!(st.events.len(), 1, "衔接不新增事件族");
    assert!(matches!(
        &st.events[0],
        UnitBoundaryEvent::SetLife { unit: 0x1, life } if *life == 0.0
    ));

    // 步迹五跳：vt_124＋两侧（发布体站＋退订原语站，旧句柄入参）。
    let steps = st.take_trace();
    let expect: [(&str, u32, i32, &[u32]); 5] = [
        ("vt_124", 0x124, 0x1, &[0.0f32.to_bits()]),
        (
            "attr_publish_station",
            pp::FN_PUBLISH_LIFE,
            0x1,
            &[0x1111_1111],
        ),
        (
            "attr_unsubscribe",
            pp::FN_UNSUBSCRIBE,
            0x1,
            &[pp::OFF_LIFE_NODE, 0x1111_1111],
        ),
        (
            "attr_publish_station",
            pp::FN_PUBLISH_MANA,
            0x1,
            &[0x2222_2222],
        ),
        (
            "attr_unsubscribe",
            pp::FN_UNSUBSCRIBE,
            0x1,
            &[pp::OFF_MANA_NODE, 0x2222_2222],
        ),
    ];
    assert_eq!(steps.len(), 5, "步迹跳数");
    for (i, (site, va, this, args)) in expect.iter().enumerate() {
        assert_eq!(steps[i].site, *site, "step {i} site");
        assert_eq!(steps[i].target_va, *va, "step {i} target_va");
        assert_eq!(steps[i].this_handle, *this, "step {i} this_handle");
        assert_eq!(steps[i].args, args.to_vec(), "step {i} args");
    }

    // 句柄字段清零（hp-dead 例钉的落点）。
    let r = st.record(0x1).unwrap();
    assert_eq!((r.life_attr_node, r.mana_attr_node), (0, 0));
}

#[test]
fn e3_kill_unit_without_record_stays_recordless() {
    let mut st = UnitAttrState::new();
    state::kill_unit(&mut st, 0x7);
    // 衔接不为未登记单位凭空建档（退订站步迹照记、句柄本为零）。
    assert!(st.record(0x7).is_none());
    assert_eq!(st.events.len(), 1);
    assert!(matches!(
        &st.events[0],
        UnitBoundaryEvent::SetLife { unit: 0x7, life } if *life == 0.0
    ));
}

// ── E3：记录缺省与锚常量面 ──

#[test]
fn e4_record_defaults_and_anchor_constants() {
    let mut st = UnitAttrState::new();
    let r = st.record_or_default_mut(0x9);
    assert_eq!((r.life_attr_node, r.mana_attr_node), (0, 0), "缺省零句柄");

    // 锚常量（文本面已由 E0 锁；此处锁库侧常量不漂移）。
    assert_eq!(pp::FN_PUBLISH_LIFE, 0x6f67_fc20);
    assert_eq!(pp::FN_PUBLISH_MANA, 0x6f67_fd40);
    assert_eq!(pp::FN_UNSUBSCRIBE, 0x6f3c_64f0);
    assert_eq!(pp::FN_PUSH, 0x6f04_5670);
    assert_eq!(pp::FN_CREATE_LIFE, 0x6f03_af40);
    assert_eq!(pp::FN_CREATE_MANA, 0x6f40_4e60);
    assert_eq!(pp::FN_TABLE_INSERT, 0x6f04_54d0);
    assert_eq!(pp::FN_HANDLE_RESOLVE, 0x6f03_7350);
    assert_eq!(pp::FN_MANA_CAP, 0x6f03_ae60);
    assert_eq!(pp::CREATE_KEY_DEFAULT, 0x6fbb_81d4);
    assert_eq!(pp::NODE_VTABLE, 0x6f95_2910);
    assert_eq!(pp::OFF_LIFE_VALUE, 0xb0);
    assert_eq!(pp::OFF_LIFE_NODE, 0xb4);
    assert_eq!(pp::OFF_MANA_VALUE, 0xd4);
    assert_eq!(pp::OFF_MANA_NODE, 0xd8);
    assert_eq!(pp::OFF_LIFE_CONTAINER, 0x98);
    assert_eq!(pp::OFF_MANA_CONTAINER, 0xb8);
    assert_eq!(pp::OFF_PROVIDER_PAIR, 0xc0);
    // 死亡位与 E-0318 同位名互证（[u+0x5c] bit 0x100）。
    assert_eq!(unit_flags_5c::DECAY_GUARD_100, pp::FLAG_DEATH);
    assert_eq!(pp::FLAG_DEATH, 0x0100);
    assert_eq!(pp::FLAG_LIFE_PUBLISH, 0x0040);
}
