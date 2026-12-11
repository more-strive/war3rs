//! E-0231 增补（WSIM-EV/EV2/EV3）世界模拟本体·订阅面消费验收（WSIM-W 纯消费写码窗
//! R222，对局线——零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读）。
//!
//! 权威面＝`docs/evidence/e0231.md`「增补（2026-12-10 WSIM-EV…R219）」§WS1–WS5。
//! 预期值一律**机械解析**（不手抄）：
//! - `evidence/summaries/e0231-wsimsub-ev-static.txt`（sha256 钉值）§A（直接站
//!   23 站全表＋站窗）、§B（订阅容器 vtable RTTI 全表）、§C（vt+0x48 槽18 实现类
//!   普查全表＋分组表）、§D.1/§D.2/§D.3（FUN_6f0fa7b0 86 条＋FUN_6f0fa210
//!   16 条＋FUN_6f0fa680 call 面）、§E.1–E.5（族1 载体全站/门体重钉/泵 (l)
//!   偏移/五队列构造站窗/comp 构造直接站）、自检 a..i＋TOTAL PASS；
//! - 探针 `evidence/parsers/probe_e0231_wsimsub_ev_static.py`（sha256 钉值）；
//! - 产品消费面＝`world_runtime::world_sim_sub::{subscription, dispatch48,
//!   prmaps_patrol}`＋`tick_consumers::{WS3_FIRE_CHAIN, …}`（WS3 族映射重排）
//!   ＋`world_runtime::motion_dispatch::COMP_SIBLING_VT48`（WS2 join 锚）。
//!
//! WS4 巡检向量（§D.1 86 条逐指令推导，逐步指令址入注释）：空链早退／无实体
//! 摘链／实体 gen==现行代摘链＋复检／陈代挂起＋代数重验／退役虚调触发／
//! 引用残留掩码不触发／三节点链 prev 补丁链路——期望值全部按 §D.1 指令序
//! 独立推演后落字面量（不经产品代码），再与 [`PrMapsPatrol::patrol_flat_id`]
//! 输出逐位对拍。声明：钉值机械引用／转录逐句对照；消费窗零 REA job。

mod common;

use std::path::Path;

use war3::tick_consumers::va;
use war3::tick_consumers::{
    TIMER_FAMILY1_PTR_SLOT_E0231, TIMER_FAMILY_OFFSETS_E0231, TIMER_FOUR_STEPS,
    WS10_QUEUE_WALK_HOSTS, WS3_ASYNC_IDLE_L_OFFSETS, WS3_DOOR_LEA_OFFSETS,
    WS3_FAMILY1_EXTERNAL_SLOT, WS3_FAMILY1_SLOT_SITES, WS3_FIRE_CHAIN, WS3_QUEUE_CONSTRUCTIONS,
    WS6_AGILE_QUEUE_ALLOC_SIZE, WS6_AGILE_QUEUE_NAME_STRINGS, WS6_FAMILY1_WRITER,
    WS6_FAMILY1_WRITE_SITES,
};
use war3::world_runtime::motion_dispatch;
use war3::world_runtime::world_sim_sub::dispatch48;
use war3::world_runtime::world_sim_sub::prmaps_patrol;
use war3::world_runtime::world_sim_sub::prmaps_patrol::{
    PatrolEntities, PatrolError, PatrolNode, PatrolVisit, PrMapsPatrol, CHAIN_END, TAG_ENTITY,
    TAG_NO_ENTITY,
};
use war3::world_runtime::world_sim_sub::subscription::{self, SubDomain};

const SHA_SUMMARY: &str = "c6dd16c8162836d27ed35b3d45579c8d3e2b93cd36133161abce6b743d4b52ca";
const SHA_PROBE: &str = "63ca5921123dbd874738db8e833e38c1de36b2814b51242f572bd869cc3f5c9f";
const SUMMARY_PATH: &str = "evidence/summaries/e0231-wsimsub-ev-static.txt";

fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_evidence(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn sha256_lf_hex(bytes: &[u8]) -> String {
    // LF 归一后再哈希（git archive 文本件 autocrlf 出 CRLF——e0264 sha256_lf 同例）。
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    common::sha256(&lf)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn summary_text() -> String {
    String::from_utf8(read_evidence(SUMMARY_PATH)).unwrap()
}

// ── E0：证据文件钉值＋权威文本 token（机械解析面） ──

#[test]
fn e0_evidence_pins_and_authority_tokens() {
    let summary = read_evidence(SUMMARY_PATH);
    assert_eq!(sha256_lf_hex(&summary), SHA_SUMMARY, "摘要钉值");
    assert_eq!(
        sha256_lf_hex(&read_evidence(
            "evidence/parsers/probe_e0231_wsimsub_ev_static.py"
        )),
        SHA_PROBE,
        "探针钉值"
    );
    let text = String::from_utf8(summary).unwrap();
    for tok in [
        "# subject: Game.dll",
        "# sha256: e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
        "# .rdata RTTI 佐证 vtable 计：3680",
        "## §A 订阅原语 FUN_6f0437e0 直接站全表（容器模板；班十六）",
        "## §B 订阅容器 vtable（RTTI 全表）",
        "## §C 派发槽 vt+0x48（槽18）实现类普查（RTTI 佐证 vftable；purecall=0x6f771134）",
        "## §D 族4 直调回调业务一跳（班十六/十七轮廓的下游）",
        "## §E 族1 载体与构造对合",
        "## 自检汇总",
        "TOTAL PASS（0 fail）",
    ] {
        assert!(text.contains(tok), "摘要缺 token：{tok}");
    }

    // 详情档增补节 token（原文不改，只消费）。
    let md = String::from_utf8(read_evidence("docs/evidence/e0231.md")).unwrap();
    for tok in [
        "### WS1／订阅原语与订阅面全表（定谳一）",
        "### WS2／派发槽 vt+0x48 实现类普查（定谳二）",
        "### WS3／族4＝PrMaps Optimizer（定谳三·勘误候选坐实）",
        "### WS4／族4 业务一跳＝按平铺 id 的实体句柄链 LRU/代数巡检（定谳四）",
        "结构性定谳＝订阅容器全部是宿主内嵌的 CAgentTimer 族对象",
        "订阅路径不经 CSiDispatch 槽2 直订",
        "皆取址读；写站＝寄存器形（disp32 扫描不可达）＝沿留",
        "族4（+0x164）=PrMaps Optimizer",
    ] {
        assert!(md.contains(tok), "详情档缺 token：{tok}");
    }
}

// ── W1：直接站 23 站全表——摘要 §A 集合机械对拍 ──

#[test]
fn w1_station_table_set_matches_summary() {
    let text = summary_text();
    let line = text
        .lines()
        .find(|l| l.contains("call 站 23："))
        .expect("§A 站表行在档");
    let mut sites: Vec<(u32, u32)> = Vec::new();
    for tok in line.split_whitespace() {
        let tok = tok.strip_prefix("23：").unwrap_or(tok);
        if let Some((site, host)) = tok.split_once('@') {
            sites.push((
                u32::from_str_radix(site.trim_start_matches("0x"), 16).unwrap(),
                u32::from_str_radix(host.trim_start_matches("0x"), 16).unwrap(),
            ));
        }
    }
    assert_eq!(sites.len(), 23, "摘要站数 23");
    let mut product: Vec<(u32, u32)> = subscription::STATIONS
        .iter()
        .map(|s| (s.site, s.host))
        .collect();
    product.sort_unstable();
    sites.sort_unstable();
    assert_eq!(product, sites, "产品站表 (site,host) 全集==摘要 §A");

    // 域分类计数（§WS1 分类行：JASS 10／商店 6／buff 6〔详情档列表行漏记
    // 0x6f5158e6 一站——摘要 §A 为权威〕／AI 1）。
    let count = |d: SubDomain| {
        subscription::STATIONS
            .iter()
            .filter(|s| s.domain == d)
            .count()
    };
    assert_eq!(count(SubDomain::JassChannel), 10, "JASS 通道 10 站");
    assert_eq!(count(SubDomain::Store), 6, "商店域 6 站");
    assert_eq!(count(SubDomain::Buff), 6, "buff 域 6 站");
    assert_eq!(count(SubDomain::Ai), 1, "AI 域 1 站");
    assert_eq!(subscription::STATIONS.len(), 23);
}

#[test]
fn w1_station_keys_pinned_from_windows() {
    let text = summary_text();
    // Some(key) 站＝站窗 push 立即数逐字面（表内 call 站址 ↔ 窗内 push 指令址
    // 显式配对——push 指令在 call 站前数条，两者地址不同）。
    for (site, push_line, key) in [
        (0x6f227ebf, "0x6f227eb3: push   0x80272", 0x80272u32),
        (0x6f22c0b3, "0x6f22c0ad: push   0x80204", 0x80204),
        (0x6f25ccf6, "0x6f25ccee: push   0x80204", 0x80204),
        (0x6f3fe86b, "0x6f3fe865: push   0xd01c1", 0xd01c1),
        (0x6f3fe9bb, "0x6f3fe9b5: push   0xd01c1", 0xd01c1),
        (0x6f51296f, "0x6f51295a: push   0xd01e2", 0xd01e2),
        (0x6f5158c4, "0x6f5158af: push   0xd01e2", 0xd01e2),
        (0x6f5158e6, "0x6f5158d1: push   0xd01c1", 0xd01c1),
        (0x6f513a3e, "0x6f513a29: push   0xd01c1", 0xd01c1),
        (0x6f513a90, "0x6f513a7b: push   0xd01c1", 0xd01c1),
        (0x6f51542a, "0x6f51541c: push   0xd01c4", 0xd01c4),
        (0x6f892373, "0x6f892368: push   0xd01bf", 0xd01bf),
    ] {
        assert!(text.contains(push_line), "摘要缺键值指令行：{push_line}");
        let st = subscription::station_by_site(site).expect("站在产品表");
        assert_eq!(st.site, site, "站址在表");
        assert_eq!(st.key, Some(key), "站 {site:#x} 键==站窗 push 值");
    }
    // None 站＝键 push 在窗前（窗内未示——不猜）：抽查 Miles 站窗无 push 0x 立即键。
    let miles = subscription::station_by_site(0x6f222a32).unwrap();
    assert_eq!(miles.key, None, "Miles 站窗内未示键=None");

    // 自检 a/b/c（§A 三件）。
    for tok in [
        "自检 a TimerStart 站 0x6f22c0b3 恰一且在表：OK",
        "自检 b TimerStart 宿主 FUN_6f22c070 在直接站宿主集：OK",
        "自检 c 订阅原语体=恰一 0x6f037ca0＋≥1 槽2 间接调用（班十六）：OK",
        "订阅原语本体 0x6f0437e0：call 0x6f037ca0×1；间接 call（槽2 虚调形）×3",
    ] {
        assert!(text.contains(tok), "摘要缺：{tok}");
    }
    assert_eq!(subscription::FN_SUBSCRIBE, 0x6f043_7e0);
    assert_eq!(subscription::FN_SOURCE_WRAPPER, 0x6f037_ca0);
}

// ── W1 结构性定谳：订阅容器 vtable＋JASS timer 容器身份 ──

#[test]
fn w1_structural_containers_and_jass_timer() {
    let text = summary_text();
    // §B 四行机械解析（vftable/RTTI 名/slot2 体）与产品表逐行对拍。
    let mut parsed: Vec<(u32, u32)> = Vec::new();
    for line in text.lines() {
        let l = line.trim_start();
        if l.starts_with("vftable 0x") && l.contains("slot2(+0x08)=0x") {
            let mut it = l.split_whitespace();
            let vt = u32::from_str_radix(&it.nth(1).unwrap()[2..], 16).unwrap();
            let slot2 = u32::from_str_radix(
                &it.next_back()
                    .unwrap()
                    .trim_start_matches("slot2(+0x08)=0x"),
                16,
            )
            .unwrap();
            parsed.push((vt, slot2));
        }
    }
    assert_eq!(parsed.len(), 4, "§B 命名 vtable 4 张");
    let product: Vec<(u32, u32)> = subscription::CSI_DISPATCH_VTABLES
        .iter()
        .map(|(vt, _, slot2)| (*vt, *slot2))
        .collect();
    assert_eq!(product, parsed, "产品 CSiDispatch 表==§B 解析集");

    for tok in [
        "vftable 0x6f952360  .?AV?$CSiDispatch@VCAgentTimer@@K@NIpse@@  slot2(+0x08)=0x69542f65",
        "==== slot2：0x69542f65 不在盘面 ====",
        "JASS timer 容器槽2 体 0x6f0430d0 归属 vtable：0x6f952aa0 .?AVCAgentTimerExtended@@",
        "==== 函数体 0x6f0430d0..0x6f043255（20 条；体共 137 条；只取前 20 条，余略）",
        "==== 函数体 0x6f101fe0..0x6f101fe6（2 条；体共 2 条）",
        "0x6f101fe0: mov    eax, 0x6f960e80",
        "==== 函数体 0x6f106140..0x6f10616b（18 条；体共 18 条）",
        "==== 函数体 0x6f1061a0..0x6f1061cb（18 条；体共 18 条）",
        "自检 d 0x6f0430d0 出现在某 RTTI vtable 槽2（容器类归属）：OK",
    ] {
        assert!(text.contains(tok), "摘要缺：{tok}");
    }
    let (vt, slot2, total) = subscription::JASS_TIMER_CONTAINER;
    assert_eq!((vt, slot2), (0x6f952aa0, 0x6f0430d0));
    assert_eq!(total, 137, "JASS timer 槽2 订阅体 137 条");
    // Extended 撤布防体同体互证（tick_consumers 既有锚）。
    assert_eq!(va::FN_EXTENDED_DISARM, 0x6f0434f0);
}

// ── W2：vt+0x48（槽18）实现类普查——基数机械复数＋恰两类 join ──

#[test]
fn w2_census_counts_recounted_from_summary() {
    let text = summary_text();
    assert!(
        text.contains("# .rdata RTTI 佐证 vtable 计：3680"),
        "佐证 vtable 总数头行"
    );
    assert_eq!(dispatch48::COL_VTABLE_TOTAL, 3680);

    // §C 段内机械复数：vft= 行数／分组目标行数（同摘要生成口径）。
    let mut in_c = false;
    let mut rows = 0u32;
    let mut targets = 0u32;
    for line in text.lines() {
        if line.starts_with("## §C") {
            in_c = true;
        } else if line.starts_with("## §D") {
            in_c = false;
        } else if in_c {
            if line.contains("vft=") {
                rows += 1;
            }
            if line.starts_with("  0x6f") && line.contains('→') {
                targets += 1;
            }
        }
    }
    assert_eq!(rows, dispatch48::SLOT18_IMPLEMENT_ROWS, "实现行==机械复数");
    assert_eq!(
        targets,
        dispatch48::SLOT18_TARGET_GROUPS,
        "分组数==机械复数"
    );
    assert_eq!(dispatch48::SLOT18_IMPLEMENT_ROWS, 3191);
    assert_eq!(dispatch48::SLOT18_TARGET_GROUPS, 1068);
}

#[test]
fn w2_lineage_two_implementers_and_joins() {
    let text = summary_text();
    for tok in [
        "vft=0x6f960a98 s17(+44)=0x6f771134 s18(+48)=0x6f102770",
        "vft=0x6f960af8 s17(+44)=0x6f120520 s18(+48)=0x6f120440",
        "vft=0x6f9601e4 s17(+44)=0x6f771134 s18(+48)=0x6f102770",
        "vft=0x6f995710 s17(+44)=0x6fa89df4 s18(+48)=0x6f0218c0",
        "0x6f102770 →位置行为带0x6f0f-111  ×2：0x6f960a98, 0x6f9601e4",
        "0x6f120440 →投射行为带0x6f11a-120  ×1：0x6f960af8",
        "自检 e CBhPoProjectile vft 0x6f960af8 槽18=0x6f120440（E-0250 C6）：OK",
        "自检 f CPrBehavior 基 vft+0x44=0x6f771134（E-0250）：OK",
    ] {
        assert!(text.contains(tok), "摘要缺：{tok}");
    }
    // 产品谱系表（恰两类）与 E-0250 motion_dispatch 单源 const join。
    let impls = dispatch48::lineage_implementers();
    assert_eq!(
        impls,
        [(0x6f960a98, 0x6f102770), (0x6f960af8, 0x6f120440)],
        "谱系内实现者恰两类"
    );
    assert_eq!(
        dispatch48::VFT_CBH_PO_BEHAVIOR,
        motion_dispatch::COMP_SIBLING_VFTABLE
    );
    assert_eq!(
        dispatch48::CBH_PO_BEHAVIOR_SLOT18,
        motion_dispatch::COMP_SIBLING_VT48
    );
    assert_eq!(
        dispatch48::VFT_CBH_PO_PROJECTILE,
        motion_dispatch::COMP_VFTABLE
    );
    assert_eq!(
        dispatch48::CBH_PO_PROJECTILE_SLOT18,
        motion_dispatch::COMP_VT_48
    );
    assert_eq!(motion_dispatch::FN_VT48_TARGET, 0x6f12_0440);
    assert_eq!(
        dispatch48::VFT_CPR_BEHAVIOR_BASE,
        motion_dispatch::COMP_BASE_VFTABLE
    );
    // 基表 purecall 与单位侧负结论行值（登记面；不建行为）。
    assert_eq!(dispatch48::CPR_BEHAVIOR_BASE_SLOT17_PURECALL, 0x6f771134);
    assert_eq!(motion_dispatch::COMP_BASE_VFTABLE, 0x6f96_01e4);
    assert_eq!(dispatch48::SMART_POSITION_SLOT18_ROW, 0x6f0218c0);
}

// ── W3：族映射 WS3 全链表——门体/泵/五队列构造/族1 载体机械对拍 ──

#[test]
fn w3_fire_chain_tables_consistent() {
    let text = summary_text();
    for tok in [
        "重钉：ESI=[0x6fbc5fb0]×1；族偏移 lea×3（['0x14', '0x164', '0xbc']）；族1 源形态×1",
        "自检 h 门体=ESI,[0x6fbc5fb0]＋族偏移 {0x14,0xbc,0x164}（班十七）：OK",
        "泵内 lea 偏移集：['0x110', '0x68']（期望含 0x68/0x110——E-0250 C7）",
        "0x6f02efd9: push   edi",
        "0x6f02eff5: lea    ecx, [esi + 0x164]",
        "自检 i Ipse ctor 五队列构造站恰 5 且名字串全抽（班十九+本窗）：OK",
        "五队列名字串总表（构造站→名串）：",
    ] {
        assert!(text.contains(tok), "摘要缺：{tok}");
    }
    // 五队列构造站逐块解析（块头→ECX 偏移→名串）并与产品表逐行对拍。
    let lines: Vec<&str> = text.lines().collect();
    for (site, ctor, off, name) in WS3_QUEUE_CONSTRUCTIONS {
        let head = format!("---- 构造站 {site:#x} → {ctor:#x} ----");
        let idx = lines
            .iter()
            .position(|l| l.contains(&head))
            .unwrap_or_else(|| panic!("§E.4 缺构造站块：{head}"));
        let arrow = lines[idx + 1..]
            .iter()
            .find(|l| l.contains("ECX 偏移="))
            .expect("构造站块含 => 行");
        let want_off = format!("ECX 偏移=['{off:#x}']");
        assert!(arrow.contains(&want_off), "块 {site:#x} 偏移：{arrow}");
        let want_name = format!("名字串='{name}'");
        assert!(arrow.contains(&want_name), "块 {site:#x} 名串：{arrow}");
    }
    // 门体 walk↔步进对与 fire 体族序勘定三表一致性。
    for (i, (walker, stepper, fire)) in WS3_FIRE_CHAIN.iter().enumerate() {
        assert_eq!(*walker, TIMER_FOUR_STEPS[i].0, "族{} walk 同", i + 1);
        assert_eq!(*stepper, TIMER_FOUR_STEPS[i].1, "族{} 步进同", i + 1);
    }
    let mut fires = WS3_FIRE_CHAIN
        .iter()
        .map(|(_, _, f)| *f)
        .collect::<Vec<_>>();
    fires.sort_unstable();
    let mut fn_fire = va::FN_FIRE;
    fn_fire.sort_unstable();
    assert_eq!(fires, fn_fire, "fire 体集合==FN_FIRE 升序表");
    // 族序勘定（WS3）：族2=0x6f037190、族3=0x6f037140（详情档 §WS3 行）。
    assert_eq!(WS3_FIRE_CHAIN[1].2, 0x6f037190, "族2 fire");
    assert_eq!(WS3_FIRE_CHAIN[2].2, 0x6f037140, "族3 fire");
    assert_eq!(
        WS3_FIRE_CHAIN[3].2, 0x6f0371e0,
        "族4 fire（直调 0x6f0fa680）"
    );
    assert_eq!(WS3_DOOR_LEA_OFFSETS, TIMER_FAMILY_OFFSETS_E0231);
    assert_eq!(WS3_ASYNC_IDLE_L_OFFSETS, [0x68, 0x110]);
    assert_eq!(va::FN_FAMILY4_DIRECT, 0x6f0fa680);
    assert_eq!(
        prmaps_patrol::SITE_DISPATCHER_CALL_PATROL,
        0x6f0fa6e8,
        "分发器内巡检调用站"
    );
}

#[test]
fn w3_family1_external_slot_sites() {
    let text = summary_text();
    for site in WS3_FAMILY1_SLOT_SITES {
        let hex = format!("{site:#x}");
        let found = text
            .lines()
            .any(|l| l.starts_with(&format!("  {hex}: ")) && l.contains("0x6fbb82fc"));
        assert!(found, "§E.1 缺族1 载体站行：{hex}");
    }
    assert_eq!(
        WS3_FAMILY1_SLOT_SITES,
        [0x6f001fd6, 0x6f6b21a0, 0x6f6b292c, 0x6f6b5a0e]
    );
    assert_eq!(WS3_FAMILY1_EXTERNAL_SLOT, TIMER_FAMILY1_PTR_SLOT_E0231);
    assert_eq!(TIMER_FAMILY1_PTR_SLOT_E0231, 0x6fbb_82fc);
    assert!(
        text.contains("0x6f001fd6: mov ecx, 0x6fbb82fc"),
        "init 带 mov ecx,&slot"
    );
}

// ── W4：族4 巡检体——§D 逐指令钉值＋机械向量对拍 ──

#[test]
fn w4_transcription_pins() {
    let text = summary_text();
    for tok in [
        "### D.1 FUN_6f0fa7b0（平铺 id 业务体）全文",
        "==== 函数体 0x6f0fa7b0..0x6f0fa8be（86 条；体共 86 条）  《族4 平铺 id 业务体》====",
        "### D.2 FUN_6f0fa210（访问器，班十七沿留）全文",
        "==== 函数体 0x6f0fa210..0x6f0fa23b（16 条；体共 16 条）  《访问器》====",
        "### D.3 FUN_6f0fa680（id 位集分发器，班十六）call 面",
        "call 面（有序）：0x6f0fa895→0x6f0fa210",
        "自检 g 族4 两体可解码且非空：OK",
        // §D.1 关键指令（分支/字段读式/摘链段/复检站）。
        "0x6f0fa7b0: push   ebp",
        "0x6f0fa7bb: ret    4", // 占位防误配（不存在——应失败）
    ] {
        // 最后一项是有意负检：0x6f0fa7bb 不是 ret 4（体尾 ret 在 0x6f0fa8bb）。
        if tok == "0x6f0fa7bb: ret    4" {
            assert!(!text.contains(tok), "负检应不命中：{tok}");
        } else {
            assert!(text.contains(tok), "摘要缺：{tok}");
        }
    }
    for tok in [
        "0x6f0fa7c8: and    ecx, 0xffffff",
        "0x6f0fa7d1: cmp    ecx, 0xffffff",
        "0x6f0fa7d7: je     0x6f0fa8b7",
        "0x6f0fa7dd: inc    dword ptr [ebx + 0xb4]",
        "0x6f0fa7fc: mov    edi, dword ptr [esi + ecx*8]",
        "0x6f0fa801: and    eax, 0xff000000",
        "0x6f0fa80c: cmp    eax, 0x2000000",
        "0x6f0fa813: mov    esi, dword ptr [esi + ecx*8 + 4]",
        "0x6f0fa81b: cmp    eax, 0x1000000",
        "0x6f0fa822: mov    eax, dword ptr [esi + 0x38]",
        "0x6f0fa82f: mov    dword ptr [ebp - 4], ecx",
        "0x6f0fa842: mov    eax, dword ptr [eax + edx*8]",
        "0x6f0fa857: mov    eax, dword ptr [eax]",
        "0x6f0fa86e: xor    eax, dword ptr [ebx + 0xac]",
        "0x6f0fa87c: dec    dword ptr [ebx + 0xb0]",
        "0x6f0fa885: mov    dword ptr [ebx + 0xac], ecx",
        "0x6f0fa88f: dec    dword ptr [esi + 0x3c]",
        "0x6f0fa895: call   0x6f0fa210",
        "0x6f0fa8a4: mov    dword ptr [esi + 0x38], eax",
        "0x6f0fa8bb: ret    4",
        // §D.2。
        "0x6f0fa216: cmp    dword ptr [ecx + 0x38], -1",
        "0x6f0fa225: test   dword ptr [ecx + 0x3c], 0xffffff",
        "0x6f0fa232: call   dword ptr [eax + 0x10]",
        // §D.3。
        "0x6f0fa6e8: call   0x6f0fa7b0",
    ] {
        assert!(text.contains(tok), "摘要缺指令行：{tok}");
    }
    assert_eq!(prmaps_patrol::FN_FLAT_ID_PATROL, 0x6f0fa7b0);
    assert_eq!(prmaps_patrol::FN_ENTITY_LIVE_CHECK, 0x6f0fa210);
    assert_eq!(prmaps_patrol::TAG_NO_ENTITY, 0x0200_0000);
    assert_eq!(prmaps_patrol::TAG_ENTITY, 0x0100_0000);
    assert_eq!(CHAIN_END, 0x00ff_ffff);
}

/// 巡检台架构造辅助（节点表基长≥32；字段名=引擎偏移注记）。
fn rig(nodes: &[(usize, PatrolNode)], head: u32, count: u32, lru: u32) -> PrMapsPatrol {
    let mut slot_heads = vec![CHAIN_END; 8];
    slot_heads[0] = head;
    let mut table = vec![PatrolNode { word: 0, extra: 0 }; 32];
    for (i, n) in nodes {
        table[*i] = *n;
    }
    PrMapsPatrol {
        slot_heads_028: slot_heads,
        nodes_078: table,
        bitmap_098: Vec::new(),
        group_count_0a8: 0,
        lru_last_0ac: lru,
        count_0b0: count,
        gen_0b4: 0,
    }
}

#[test]
fn w4_vector_v1_empty_chain_early_return() {
    // §D.1 0x6f0fa7d1 cmp ecx,0xffffff / 0x6f0fa7d7 je 0x6f0fa8b7：链空早退
    // 不经 0x6f0fa7dd——[this+0xb4] 不 ++。
    let mut st = rig(&[], CHAIN_END, 0, CHAIN_END);
    let mut ents = PatrolEntities::default();
    let r = st.patrol_flat_id(0, &mut ents).unwrap();
    assert_eq!(r, Default::default(), "空链报告空");
    assert_eq!(st.gen_0b4, 0, "代数不 ++");
    assert_eq!(st.count_0b0, 0);
    assert_eq!(st.lru_last_0ac, CHAIN_END);
    assert_eq!(ents.retire_vt10_calls, 0);
}

#[test]
fn w4_vector_v2_bare_node_unlink() {
    // 单无实体节点：0x6f0fa80c tag==0x2000000→extra=0；0x6f0fa834 prev==0xffffff
    // →0x6f0fa851 槽头补丁；xor 改写（0x6f0fa86e）；0x6f0fa88b esi==0→跳过复检。
    let mut st = rig(&[(5, PatrolNode::bare(CHAIN_END))], 5, 1, CHAIN_END);
    let mut ents = PatrolEntities::default();
    let r = st.patrol_flat_id(0, &mut ents).unwrap();
    assert_eq!(
        r.visits,
        vec![prmaps_patrol_visit(5, TAG_NO_ENTITY, true, false)]
    );
    assert!(r.gen_refreshed.is_empty() && r.retired.is_empty());
    assert_eq!(st.slot_heads_028[0], CHAIN_END, "槽头补丁←next=0xffffff");
    assert_eq!(
        st.nodes_078[5].word, 0x02ff_ffff,
        "xor 改写：低24←LRU(0xffffff)"
    );
    assert_eq!((st.count_0b0, st.lru_last_0ac, st.gen_0b4), (0, 5, 1));
    assert_eq!(ents.retire_vt10_calls, 0);
}

#[test]
fn w4_vector_v3_entity_live_unlink_refresh_noop() {
    // 实体 gen==现行代：0x6f0fa82d je 0x6f0fa834 摘链；0x6f0fa88f 引用--；
    // 复检 0x6f0fa216 gen≠-1→返 1；0x6f0fa8a4 gen 写（值不变→报告不录）。
    let mut st = rig(&[(2, PatrolNode::entity(CHAIN_END, 100))], 2, 1, CHAIN_END);
    let mut ents = PatrolEntities::default();
    ents.table.insert(100, (1, 3));
    let r = st.patrol_flat_id(0, &mut ents).unwrap();
    assert_eq!(
        r.visits,
        vec![prmaps_patrol_visit(2, TAG_ENTITY, true, false)]
    );
    assert!(r.gen_refreshed.is_empty(), "gen 已==现行代：无写变");
    assert!(r.retired.is_empty());
    assert_eq!(st.slot_heads_028[0], CHAIN_END);
    assert_eq!((st.count_0b0, st.lru_last_0ac, st.gen_0b4), (0, 2, 1));
    assert_eq!(ents.table[&100], (1, 2), "引用 3--→2；gen 写回同值");
    assert_eq!(ents.retire_vt10_calls, 0);
}

#[test]
fn w4_vector_v4_stale_gen_hold_and_refresh() {
    // 陈代挂起：0x6f0fa822 gen=0≠-1 且≠现行代1→0x6f0fa82f prev:=自身、
    // jmp 0x6f0fa892 复检（不摘链、不减引用）；0x6f0fa8a4 gen←现行代。
    let mut st = rig(&[(4, PatrolNode::entity(CHAIN_END, 200))], 4, 1, CHAIN_END);
    let mut ents = PatrolEntities::default();
    ents.table.insert(200, (0, 1));
    let r = st.patrol_flat_id(0, &mut ents).unwrap();
    assert_eq!(
        r.visits,
        vec![prmaps_patrol_visit(4, TAG_ENTITY, false, true)],
        "不摘链＝stale hold"
    );
    assert_eq!(r.gen_refreshed, vec![200]);
    assert!(r.retired.is_empty());
    // 链与 LRU 对全不动（0x6f0fa834 段未走）。
    assert_eq!(st.slot_heads_028[0], 4);
    assert_eq!(
        (st.count_0b0, st.lru_last_0ac, st.gen_0b4),
        (1, CHAIN_END, 1)
    );
    assert_eq!(ents.table[&200], (1, 1), "gen 0→1；引用不动");
    assert_eq!(ents.retire_vt10_calls, 0);
}

#[test]
fn w4_vector_v5_retired_entity_fires_vt10() {
    // gen==-1（0x6f0fa828 je 摘链）→引用 1--→0；复检 FUN_6f0fa210：
    // 0x6f0fa225 test [ent+0x3c],0xffffff==0 → 0x6f0fa232 call [eax+0x10]
    // ＝退役虚调（形状计数）；返 0→无 gen 写。
    let mut st = rig(&[(3, PatrolNode::entity(CHAIN_END, 300))], 3, 1, CHAIN_END);
    let mut ents = PatrolEntities::default();
    ents.table.insert(300, (-1, 1));
    let r = st.patrol_flat_id(0, &mut ents).unwrap();
    assert_eq!(
        r.visits,
        vec![prmaps_patrol_visit(3, TAG_ENTITY, true, false)]
    );
    assert_eq!(r.retired, vec![300]);
    assert!(r.gen_refreshed.is_empty());
    assert_eq!(st.slot_heads_028[0], CHAIN_END);
    assert_eq!((st.count_0b0, st.lru_last_0ac), (0, 3));
    assert_eq!(ents.table[&300], (-1, 0));
    assert_eq!(ents.retire_vt10_calls, 1, "vt 槽 +0x10 退役虚调恰 1");
}

#[test]
fn w4_vector_v6_residual_ref_mask_blocks_retire() {
    // gen==-1 但引用残留（掩码读≠0）：0x6f0fa225 test 后 jne 0x6f0fa235——
    // 不触发 vt+0x10；引用按全 32 位递减（dec dword）。
    let mut st = rig(&[(3, PatrolNode::entity(CHAIN_END, 400))], 3, 1, CHAIN_END);
    let mut ents = PatrolEntities::default();
    ents.table.insert(400, (-1, 0x0100_0002));
    let r = st.patrol_flat_id(0, &mut ents).unwrap();
    assert_eq!(
        r.visits,
        vec![prmaps_patrol_visit(3, TAG_ENTITY, true, false)]
    );
    assert!(r.retired.is_empty(), "掩码≠0→无退役虚调");
    assert_eq!(ents.table[&400], (-1, 0x0100_0001), "全 32 位 dec");
    assert_eq!(ents.retire_vt10_calls, 0);
}

#[test]
fn w4_vector_v7_three_node_chain_prev_patch() {
    // 三节点链 10→20→30（10/30 无实体、20=陈代实体）：
    // - 节点10：prev==0xffffff→槽头补丁←20；xor（LRU=0xffffff→低24←0xffffff）；
    // - 节点20：陈代挂起（prev:=20）；复检存活→gen 0→1（报告录写变）；
    // - 节点30：prev==20→0x6f0fa842 nodes[20] 低24←next(0xffffff)；xor 低24←LRU(10)；
    //   槽头保持 20、计数 3→1、LRU=30。
    let mut st = rig(
        &[
            (10, PatrolNode::bare(20)),
            (20, PatrolNode::entity(30, 500)),
            (30, PatrolNode::bare(CHAIN_END)),
        ],
        10,
        3,
        CHAIN_END,
    );
    st.slot_heads_028[0] = 10;
    let mut ents = PatrolEntities::default();
    ents.table.insert(500, (0, 2));
    let r = st.patrol_flat_id(0, &mut ents).unwrap();
    assert_eq!(
        r.visits,
        vec![
            prmaps_patrol_visit(10, TAG_NO_ENTITY, true, false),
            prmaps_patrol_visit(20, TAG_ENTITY, false, true),
            prmaps_patrol_visit(30, TAG_NO_ENTITY, true, false),
        ]
    );
    assert_eq!(r.gen_refreshed, vec![500]);
    assert!(r.retired.is_empty());
    assert_eq!(st.slot_heads_028[0], 20, "槽头补丁两跳后指向陈代节点");
    assert_eq!(
        st.nodes_078[10].word, 0x02ff_ffff,
        "节点10 低24←LRU(0xffffff)"
    );
    assert_eq!(
        st.nodes_078[20].word, 0x01ff_ffff,
        "节点20 低24←next(0xffffff) prev 补丁"
    );
    assert_eq!(st.nodes_078[30].word, 0x0200_000a, "节点30 低24←LRU(10)");
    assert_eq!((st.count_0b0, st.lru_last_0ac, st.gen_0b4), (1, 30, 1));
    assert_eq!(ents.table[&500], (1, 2), "陈代：引用不减、gen 刷新");
    assert_eq!(ents.retire_vt10_calls, 0);
}

#[test]
fn w4_vector_v8_live_check_direct() {
    // FUN_6f0fa210 直呼三分支结局（0x6f0fa216/0x6f0fa225/0x6f0fa232）。
    use prmaps_patrol::LiveCheckOutcome;
    let mut ents = PatrolEntities::default();
    assert_eq!(
        ents.live_check_fa210(5, 0),
        LiveCheckOutcome::Live,
        "gen≠-1→1"
    );
    assert_eq!(
        ents.live_check_fa210(-1, 0x0100_0001),
        LiveCheckOutcome::DeadQuiet,
        "gen==-1 且掩码≠0→0 无虚调"
    );
    assert_eq!(ents.retire_vt10_calls, 0);
    assert_eq!(
        ents.live_check_fa210(-1, 0),
        LiveCheckOutcome::RetiredCalled,
        "gen==-1 且掩码==0→退役虚调后 0"
    );
    assert_eq!(ents.retire_vt10_calls, 1);
}

#[test]
fn w4_error_paths_structured() {
    // 结构化拒绝：平铺 id 越界／节点越界／实体句柄缺域。
    let mut st = rig(&[(5, PatrolNode::entity(CHAIN_END, 999))], 5, 1, CHAIN_END);
    let mut ents = PatrolEntities::default();
    assert_eq!(
        st.patrol_flat_id(9, &mut ents),
        Err(PatrolError::FlatIdOutOfRange(9)),
        "槽头数组界外"
    );
    assert_eq!(
        st.patrol_flat_id(0, &mut ents),
        Err(PatrolError::UnknownEntity(999)),
        "节点 extra 句柄不在显式输入表"
    );
    let mut st2 = rig(&[], 31, 1, CHAIN_END); // 节点表长 32→id 31 在界；改越界 id
    st2.slot_heads_028[0] = 77;
    assert_eq!(
        st2.patrol_flat_id(0, &mut ents),
        Err(PatrolError::NodeOutOfRange(77)),
        "节点表界外"
    );
}

fn prmaps_patrol_visit(id: u32, tag: u32, unlinked: bool, stale: bool) -> PatrolVisit {
    PatrolVisit {
        id,
        tag,
        unlinked,
        stale_gen_hold: stale,
    }
}

// ── W6/W7/W8/W10/W11：WSIM-EV2（R220）／WSIM-EV3（R221）定谳消费 ──

const SHA_SUMMARY_EV2: &str = "39d22976beb249a5887f635437d531f7e4fc8e6a1fe4336863ff471b17547299";
const SHA_PROBE_EV2: &str = "2d439235562ae8baa328b46add664e449342c394f0165041553963245307fe75";
const SHA_SUMMARY_EV3: &str = "d6e0762dbafd35073e3c383eec0394da9f6f104d017de3779b3aea2e54e05999";
const SHA_PROBE_EV3: &str = "ce40cf147ff9f2def919bf86dc6cd48771862ed42e5aca81fd091e5f38ddb3b3";

fn ev2_text() -> String {
    let bytes = read_evidence("evidence/summaries/e0231-wsimsub2-ev-static.txt");
    assert_eq!(sha256_lf_hex(&bytes), SHA_SUMMARY_EV2, "EV2 摘要钉值");
    assert_eq!(
        sha256_lf_hex(&read_evidence(
            "evidence/parsers/probe_e0231_wsimsub2_ev_static.py"
        )),
        SHA_PROBE_EV2,
        "EV2 探针钉值"
    );
    String::from_utf8(bytes).unwrap()
}

fn ev3_text() -> String {
    let bytes = read_evidence("evidence/summaries/e0231-wsimsub3-ev-static.txt");
    assert_eq!(sha256_lf_hex(&bytes), SHA_SUMMARY_EV3, "EV3 摘要钉值");
    assert_eq!(
        sha256_lf_hex(&read_evidence(
            "evidence/parsers/probe_e0231_wsimsub3_ev_static.py"
        )),
        SHA_PROBE_EV3,
        "EV3 探针钉值"
    );
    String::from_utf8(bytes).unwrap()
}

#[test]
fn w6_family1_writer_and_queue_identity() {
    let s2 = ev2_text();
    for tok in [
        "0x6f031d85: mov    dword ptr [edi + 0x40], eax",
        "0x6f031dc2: mov    dword ptr [edi + 0x44], eax",
        "0x6f031dd6: mov    dword ptr [edi + 0x44], 0",
        "0x6f02cfbd: call   0x6f031ce0",
        "0x6f952364",
        "0x6f952384",
        "0x6f9523a0",
        "0x6f9523c4",
    ] {
        assert!(s2.contains(tok), "EV2 摘要缺：{tok}");
    }
    assert_eq!(WS6_FAMILY1_WRITER, 0x6f031ce0);
    assert_eq!(
        WS6_FAMILY1_WRITE_SITES,
        [0x6f031d85, 0x6f031dc2, 0x6f031dd6]
    );
    assert_eq!(
        WS6_AGILE_QUEUE_NAME_STRINGS,
        [0x6f952364, 0x6f952384, 0x6f9523a0, 0x6f9523c4]
    );
    assert_eq!(WS6_AGILE_QUEUE_ALLOC_SIZE, 0x54, "0xA8 之半");
}

#[test]
fn w7_cagentimer_fall_route_and_fill_sites() {
    let s2 = ev2_text();
    let s3 = ev3_text();
    assert!(s2.contains("0x6f042fc6"), "EV2 缺 plain 订阅体带站");
    for tok in [
        "CAgentTimer（0x6f95254c）vtable 装填站 25：",
        "CAgentTimerExtended（0x6f952aa0）vtable 装填站 2：",
        "站 0x6f042ebb  宿主=0x6f042e90  容器偏移=0x0",
        "站 0x6f88b9fa  宿主=0x6f88b930  容器偏移=0x44",
    ] {
        assert!(s3.contains(tok), "EV3 摘要缺：{tok}");
    }
    // md WS9 闭死行。
    let md = String::from_utf8(read_evidence("docs/evidence/e0231.md")).unwrap();
    assert!(
        md.contains(
            "JASS/触发器/timer/音效/ability/buff/商店/AI 键控订阅全部走族1 Agile/Timer Dispatch 域"
        ),
        "详情档缺 WS9 闭死行"
    );
    let names: Vec<u32> = subscription::CAGENT_TIMER_FAMILY_VTABLES
        .iter()
        .map(|(_, v)| *v)
        .collect();
    assert_eq!(
        names,
        [0x6f952348, 0x6f952350, 0x6f952358, 0x6f952360, 0x6f95254c, 0x6f952aa0, 0x6f952acc],
        "族 vtable 全表 7 张"
    );
    assert_eq!(subscription::FALL_ROUTE_PLAIN_SUB_BODY, 0x6f042fc6);
    assert_eq!(subscription::FALL_ROUTE_EXTENDED_SUB_BODY, 0x6f0430d0);
    assert_eq!(subscription::CAGENT_TIMER_FILL_SITES_PLAIN, 25);
    assert_eq!(subscription::CAGENT_TIMER_FILL_SITES_EXTENDED, 2);
    assert_eq!(subscription::CAGENT_TIMER_EVENT_VTABLE, 0x6f952acc);
    assert_eq!(
        subscription::JASS_TIMER_CONTAINER.1,
        subscription::FALL_ROUTE_EXTENDED_SUB_BODY
    );
}

#[test]
fn w8_behavior_slot18_stub_and_dispatcher_pins() {
    let s2 = ev2_text();
    for tok in [
        "==== 函数体 0x6f102770..0x6f102773（1 条；体共 1 条）  《CBhPoBehavior slot18》====",
        "0x6f102770: ret    4",
        "0x6f0fbc20 的直接调用/尾跳站与函数指针字出现点（CBhPoBehavior comp ctor）",
        "call 站 2：0x6f0fd474@0x6f0fd450 0x6f1013a6@0x6f101380",
        "==== 函数体 0x6f0fa680..0x6f0fa715（50 条；体共 50 条）  《族4 分发器》====",
        "0x6f0fa689: cmp    dword ptr [edi + 0xb4], 0x7fffffff",
        "0x6f0fa695: mov    dword ptr [edi + 0xb4], 0",
        "0x6f0fa69f: mov    ecx, dword ptr [edi + 0xa8]",
        "0x6f0fa6c0: mov    ebx, dword ptr [edi + 0x98]",
        "0x6f0fa6d9: shl    esi, 5",
        "0x6f0fa6e0: test   bl, 1",
        "0x6f0fa6f2: mov    eax, dword ptr [edi + 0x98]",
        "0x6f0fa6fb: mov    dword ptr [ecx + eax], 0",
        "自检 f CBhPoBehavior vft/slot18 锚（E-0250+R219）：OK",
        "自检 g slot18 体非空：OK",
        "自检 h FUN_6f0fa680 体含 0x6f0fa7b0 引用≥1：OK",
    ] {
        assert!(s2.contains(tok), "EV2 摘要缺：{tok}");
    }
    // md WS8 勘自产行。
    let md = String::from_utf8(read_evidence("docs/evidence/e0231.md")).unwrap();
    assert!(
        md.contains("「零直接 call 站」＝产物范围截断伪影"),
        "详情档缺 WS8 勘自产行"
    );
    assert_eq!(
        dispatch48::CBH_PO_BEHAVIOR_SLOT18,
        motion_dispatch::COMP_SIBLING_VT48
    );
    assert_eq!(dispatch48::CBH_PO_BEHAVIOR_CTOR, 0x6f0fbc20);
    assert_eq!(
        dispatch48::CBH_PO_PROJECTILE_CTOR_SITES,
        [0x6f0fd474, 0x6f1013a6]
    );
    assert_eq!(motion_dispatch::COMP_CTOR, 0x6f0f_bc40);
    assert_eq!(prmaps_patrol::FN_FAMILY4_DISPATCHER, 0x6f0fa680);
    assert_eq!(prmaps_patrol::SITE_DISPATCHER_CALL_PATROL, 0x6f0fa6e8);
}

#[test]
fn w10_queue_walk_hosts_panorama() {
    let s3 = ev3_text();
    for tok in [
        "宿主 0x6f02eef0  走查目标={0x6f0325c0,0x6f0325e0,0x6f032600}",
        "宿主 0x6f02efc0  走查目标={0x6f0325c0,0x6f0325e0,0x6f032600,0x6f032620}",
        "宿主 0x6f035f30  走查目标={0x6f0325e0,0x6f032600}",
        "宿主 0x6f0325c0  走查目标={0x6f036e70}",
        "宿主 0x6f032600  走查目标={0x6f036fb0}",
        "宿主 0x6f0325e0  走查目标={0x6f036f10}",
        "宿主 0x6f032620  走查目标={0x6f037050}",
        "自检 e 门体 FUN_6f02efc0 在走查宿主集（R219 锚）：OK",
        "TOTAL PASS（0 fail）",
    ] {
        assert!(s3.contains(tok), "EV3 摘要缺：{tok}");
    }
    assert_eq!(WS10_QUEUE_WALK_HOSTS.len(), 7, "七队列全景");
    // 槽/偏移集＝{0x40,0x44}＋五队列偏移集对合。
    let mut offs: Vec<u32> = WS10_QUEUE_WALK_HOSTS.iter().map(|(_, o, _)| *o).collect();
    offs.sort_unstable();
    assert_eq!(offs, [0x14, 0x40, 0x44, 0x68, 0xbc, 0x110, 0x164]);
    // GameTick 门体四主队＝WS3_FIRE_CHAIN 四族；泵三 (l)＝族1(l)+两 (l) 副本。
    let pump: Vec<&str> = WS10_QUEUE_WALK_HOSTS
        .iter()
        .filter(|(_, _, h)| h.contains("6f02eef0"))
        .map(|(n, _, _)| *n)
        .collect();
    assert_eq!(pump.len(), 3, "泵走查三 (l) 队");
    let door: Vec<&str> = WS10_QUEUE_WALK_HOSTS
        .iter()
        .filter(|(_, _, h)| *h == "GameTick 门体 FUN_6f02efc0")
        .map(|(n, _, _)| *n)
        .collect();
    assert_eq!(door.len(), 4, "门体走查四主队");
}

#[test]
fn w11_dispatch_vtable_slot00_only() {
    let s3 = ev3_text();
    for tok in [
        "slot00 (+0x00) = 0x6f02e8f0",
        "slot01 (+0x04) = 0x6c696741",
        "自检 f 槽边界扫描收敛：OK",
    ] {
        assert!(s3.contains(tok), "EV3 摘要缺：{tok}");
    }
    // md WS11 判读行。
    let md = String::from_utf8(read_evidence("docs/evidence/e0231.md")).unwrap();
    assert!(md.contains("真实表＝仅 slot00"), "详情档缺 WS11 判读行");
    // 产品表第四行读数保留为登记值（不作槽位消费——doc 面）。
    assert_eq!(subscription::CSI_DISPATCH_VTABLES[3].0, 0x6f960f84);
}

// ── W8 分发器向量（EV2 §D 50 条逐指令推导） ──

#[test]
fn w8_vector_d1_gen_wrap_guard() {
    // 0x6f0fa689 cmp [edi+0xb4],0x7fffffff（无符号）／0x6f0fa695 复位：
    // gen=0x80000000>0x7fffffff→0；位图全零→零巡检零清组。
    let mut st = rig(&[], CHAIN_END, 0, CHAIN_END);
    st.gen_0b4 = 0x8000_0000;
    st.bitmap_098 = vec![0, 0];
    st.group_count_0a8 = 2;
    let mut ents = PatrolEntities::default();
    let r = st.dispatch_dirty_tiles(&mut ents).unwrap();
    assert!(r.gen_wrapped, "回绕守卫触发");
    assert!(r.patrolled.is_empty());
    assert_eq!(r.groups_cleared, 0, "零位图组不清零");
    assert_eq!(st.gen_0b4, 0);
}

#[test]
fn w8_vector_d2_bitmap_walk_compose_and_clear() {
    // 组0=0b101（位0/2）→巡检 id0/id2；组1=0→跳过不清。
    // id=组<<5|位（0x6f0fa6d9 shl esi,5）；走查后位图[组]=0（0x6f0fa6fb）。
    let mut st = rig(
        &[
            (0, PatrolNode::bare(CHAIN_END)),
            (2, PatrolNode::bare(CHAIN_END)),
        ],
        CHAIN_END,
        2,
        CHAIN_END,
    );
    st.slot_heads_028[0] = 0;
    st.slot_heads_028[2] = 2;
    st.bitmap_098 = vec![0b101, 0];
    st.group_count_0a8 = 2;
    let mut ents = PatrolEntities::default();
    let r = st.dispatch_dirty_tiles(&mut ents).unwrap();
    assert!(!r.gen_wrapped);
    let ids: Vec<u32> = r.patrolled.iter().map(|(id, _)| *id).collect();
    assert_eq!(ids, vec![0, 2], "置位位序巡检（组0 位0→id0、位2→id2）");
    assert_eq!(r.groups_cleared, 1, "组1 零位图不清");
    assert_eq!(st.bitmap_098, vec![0, 0], "走查后清零＝一次性变更旗");
    assert_eq!(st.gen_0b4, 2, "两次巡检各 ++");
    assert_eq!((st.count_0b0, st.lru_last_0ac), (0, 2));
    assert_eq!(st.slot_heads_028[0], CHAIN_END);
    assert_eq!(st.nodes_078[0].word, 0x02ff_ffff);
}

#[test]
fn w8_vector_d3_high_bit_id63_empty_chain() {
    // 组1 位31→id=1<<5|31=63（0x6f0fa6d9/0x6f0fa6ed 语义）；空链早退不 bump 代数。
    let mut st = rig(&[], CHAIN_END, 0, CHAIN_END);
    st.slot_heads_028 = vec![CHAIN_END; 64];
    st.bitmap_098 = vec![0, 0x8000_0000];
    st.group_count_0a8 = 2;
    let mut ents = PatrolEntities::default();
    let r = st.dispatch_dirty_tiles(&mut ents).unwrap();
    let ids: Vec<u32> = r.patrolled.iter().map(|(id, _)| *id).collect();
    assert_eq!(ids, vec![63], "组<<5|位 平铺 id 组合");
    assert!(r.patrolled[0].1.visits.is_empty(), "空链巡检空报告");
    assert_eq!(st.gen_0b4, 0, "空链早退不经 ++（§D.1 0x6f0fa7d7）");
    assert_eq!(r.groups_cleared, 1);
}

#[test]
fn w8_vector_d4_guard_boundary_7fffffff() {
    // gen==0x7fffffff：0x6f0fa693 jbe 跳过复位（边界不触发）。
    let mut st = rig(&[], CHAIN_END, 0, CHAIN_END);
    st.gen_0b4 = 0x7fff_ffff;
    st.bitmap_098 = vec![0];
    st.group_count_0a8 = 1;
    let mut ents = PatrolEntities::default();
    let r = st.dispatch_dirty_tiles(&mut ents).unwrap();
    assert!(!r.gen_wrapped);
    assert_eq!(st.gen_0b4, 0x7fff_ffff);
}

#[test]
fn w8_vector_d5_error_keeps_flag_set() {
    // 巡检结构化拒绝上抛：位图不清＝旗保持（产品误差面约定——该批未消费）。
    let mut st = rig(&[(5, PatrolNode::entity(CHAIN_END, 999))], 5, 1, CHAIN_END);
    st.bitmap_098 = vec![1];
    st.group_count_0a8 = 1;
    let mut ents = PatrolEntities::default();
    let err = st.dispatch_dirty_tiles(&mut ents).unwrap_err();
    assert_eq!(err, PatrolError::UnknownEntity(999));
    assert_eq!(st.bitmap_098[0], 1, "未走查组位图不清");
}

// ===== GAME-TICK-W R226 整合窗接线消费（E-0231 WS10 七队列全景＋族2/3/4
// 执行位＋候选 A 收割窗执行＋供给修正；纯消费零 REA job） =====
//
// 权威面＝`docs/evidence/e0231.md` §WS3/§WS10/§WS6/§WS8＋WSIM-W 消费注记
// （缺席登记「world_events GAME_TICK 表按 WS10 七队列全景的产品侧重排」）＋
// AI-REDRESS-W R224 移交裁决（候选 A＝引擎真值形）。产品面＝
// `world_events::{consumers_for, seven_queue_panorama}`＋
// `script_runtime::tick_exec::{family_dispatch_lane, FamilyDispatchShape}`＋
// `tick_consumers::{EPOCH_WRAP_PERIOD, WS10_MAIN_QUEUE_ROW_BY_FAMILY,
// step_family_with_exec}`＋`TickExecCore::{prmaps_patrol, prmaps_entities,
// prmaps_mark_dirty_tile}`。

#[path = "../src/script_runtime/compiler.rs"]
mod compiler226;

use compiler226::{compile_unit, CompileOptions, SourceFile};
use war3::script_runtime::boot::CompiledProgram;
use war3::script_runtime::tick_exec::{
    family_dispatch_lane, FamilyDispatchShape, TickExecDomain, TriggerJournalOp,
};
use war3::tick_consumers::{
    FamilyCallback, TimerDomain, TimerNode, EPOCH_WRAP_PERIOD, VALUE_SOURCE_INIT_BITS,
    WS10_MAIN_QUEUE_ROW_BY_FAMILY,
};
use war3::world_events::{seven_queue_panorama, ConsumerStatus};
use war3::worldclock;

/// 空程序（编译面承载——on_game_tick 需 &CompiledProgram；本节不跑 JASS 函数）。
fn compile226(src: &str) -> compiler226::CompileOutput {
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    let out = compile_unit(
        &[SourceFile {
            name: "t.j",
            text: src,
        }],
        &opts,
    )
    .unwrap();
    assert!(out.unsupported.is_empty(), "{:?}", out.unsupported);
    out
}

/// 装配（所有权件——program 租借形，jass_tick_exec 同构）。
struct Assembled226<'a> {
    loaded: war3::jass::stream::LoadedStream,
    words: &'a [u32],
    symbols: &'a [String],
}

impl Assembled226<'_> {
    fn program(&self) -> CompiledProgram<'_> {
        CompiledProgram {
            words: self.words,
            loaded: &self.loaded,
            symbol_names: self.symbols,
        }
    }
}

fn assemble226(out: &compiler226::CompileOutput) -> Assembled226<'_> {
    let loaded =
        war3::jass::stream::load_stream(&out.words, &|k| out.symbol_names.get(k as usize).cloned())
            .expect("装载遍");
    Assembled226 {
        loaded,
        words: &out.words,
        symbols: &out.symbol_names,
    }
}

fn tick_node226(due: f32, seq: u32, callback: FamilyCallback) -> TimerNode {
    TimerNode {
        due_04: due,
        flags_010: 0,
        enabled_012: 1,
        seq_014: seq,
        callback,
        period: 0.0,
        tier: None,
    }
}

/// GAME_TICK 表 WS10 重排：world-simulation-body 行 chain 重写带七队列全景/
/// WS3 有序表/执行位 token＋evidence 指向 WS 节与 R226（行序/状态精确列表钉
/// =tick_runtime_e0231 单源，此处不重复）。
#[test]
fn g1_world_events_game_tick_panorama() {
    let gt = war3::world_events::consumers_for(worldclock::key::GAME_TICK);
    let wsb = gt
        .iter()
        .find(|e| e.name == "world-simulation-body")
        .expect("world-simulation-body 行在档");
    assert_eq!(wsb.status, ConsumerStatus::Pending);
    for tok in [
        "FUN_6f34d430",
        "6f037050", // 族4 步进锚（tick_runtime_e0231 pin 沿守）
        "[mgr+0x40] Agile/Timer Dispatch/Queue",
        "+0x14 Ipse/Relation Dispatch/Queue",
        "+0xbc Ipse/Behavior Dispatch/Queue",
        "+0x164 Ipse/PrMaps Optimizer/Queue",
        "6f037190",             // 族2 fire（WS3 消歧）
        "6f037140",             // 族3 fire（WS3 消歧）
        "6f0371e0",             // 族4 fire
        "FUN_6f02eef0",         // AsyncIdle 泵（三 (l) 队）
        "FUN_6f035f30",         // 重建体冲刷族2(l)/族3(l)
        "dispatch_dirty_tiles", // 族4 真执行接线
        "WS7/WS9",              // 订阅落族闭网
    ] {
        assert!(wsb.chain.contains(tok), "wsb.chain 缺 token {tok}");
    }
    assert!(
        wsb.evidence.contains("WS10") && wsb.evidence.contains("R226"),
        "evidence 指向 WS 节＋R226"
    );

    // 七队列全景：行 join 单源（WS10_QUEUE_WALK_HOSTS 三列逐行机械对合）＋
    // 产品承载/执行位列＋完备性。
    let pano = seven_queue_panorama();
    assert_eq!(pano.len(), WS10_QUEUE_WALK_HOSTS.len(), "七行");
    for (i, row) in pano.iter().enumerate() {
        let (q, s, h) = WS10_QUEUE_WALK_HOSTS[i];
        assert_eq!(row.queue, q, "行{i} 队列名 join");
        assert_eq!(row.slot, s, "行{i} 槽 join");
        assert_eq!(row.walk_host, h, "行{i} 走查宿主 join");
        assert!(!row.carrier.is_empty() && !row.execution.is_empty());
    }
    assert_eq!(pano[0].status, ConsumerStatus::Closed, "族1 main=Closed");
    assert_eq!(pano[6].status, ConsumerStatus::Closed, "族4=Closed");
    assert!(pano[0].execution.contains("execute_family1_fire"));
    assert!(pano[6].execution.contains("dispatch_dirty_tiles"));
    assert!(pano[6].carrier.contains("prmaps_patrol"));
    for i in [1usize, 3, 4, 5] {
        assert_eq!(pano[i].status, ConsumerStatus::Pending, "行{i}=Pending");
    }
    // R231 WSIM-W2：(l) 队承载位升级 async_idle（缺席登记消解；内容侧仍 Pending）。
    assert!(pano[1].carrier.contains("async_idle"), "族1(l) R231 承载位");
    assert!(pano[3].carrier.contains("async_idle"), "族2(l) R231 承载位");
    assert!(pano[5].execution.contains("FUN_6f035f30"), "重建冲刷面在档");
    assert!(pano[2].execution.contains("FamilyDispatch"), "族2 执行位边");
    assert!(pano[4].execution.contains("vt48_dispatch"), "族3 委托单源");
}

/// ASYNC_IDLE 表 (l) 队注记：泵走查三 (l) 队＋重建冲刷 token（Closed 沿守）。
#[test]
fn g2_async_idle_l_queue_walk_note() {
    let ai = war3::world_events::consumers_for(worldclock::key::ASYNC_IDLE_TICK);
    let io = ai
        .iter()
        .find(|e| e.name == "idle-observers")
        .expect("idle-observers 行在档");
    assert_eq!(io.status, ConsumerStatus::Closed);
    for tok in [
        "FUN_6f02eef0",
        "mgr+0x44",
        "+0x68",
        "+0x110",
        "FUN_6f035f30",
        "seven_queue_panorama",
    ] {
        assert!(io.chain.contains(tok), "io.chain 缺 token {tok}");
    }
    assert!(io.evidence.contains("WS10"));
}

/// 族执行位=WS3_FIRE_CHAIN×WS10 主队行 const join（零复制——逐族机械对合；
/// 族1=None＝分立 DispatchStation 执行面；域外=None）。
#[test]
fn g3_family_dispatch_lanes_join() {
    assert!(family_dispatch_lane(0).is_none(), "族1 不在本表");
    for family in 1..4usize {
        let lane = family_dispatch_lane(family).expect("族2/3/4 恒有执行位");
        let (w, s, f) = WS3_FIRE_CHAIN[family];
        assert_eq!(
            (lane.walk_shell, lane.step_body, lane.fire_body),
            (w, s, f),
            "族{family} walk/步进/fire 三锚=WS3_FIRE_CHAIN[{family}]"
        );
        let row = WS10_MAIN_QUEUE_ROW_BY_FAMILY[family];
        let (qn, qo, _) = WS10_QUEUE_WALK_HOSTS[row];
        assert_eq!(
            (lane.queue_name, lane.queue_offset),
            (qn, qo),
            "族{family} 队列身份=WS10 行{row}"
        );
    }
    assert!(matches!(
        family_dispatch_lane(1).map(|l| l.shape),
        Some(FamilyDispatchShape::VtSlot48)
    ));
    assert!(matches!(
        family_dispatch_lane(2).map(|l| l.shape),
        Some(FamilyDispatchShape::VtSlot48)
    ));
    assert!(matches!(
        family_dispatch_lane(3).map(|l| l.shape),
        Some(FamilyDispatchShape::DirectPatrol)
    ));
    assert!(family_dispatch_lane(4).is_none(), "域外 None");
}

/// 族2/3 fire 执行位边：lane 记录＋FamilyDispatch journal 边（VA/队列身份精
/// 确）＋**委托登记零执行**（target/dispatch/action_runs/patrol 全空＝不伪造
/// vt48 执行——单源 motion_dispatch 委托注记）。
#[test]
fn g4_family23_fire_lane_records() {
    let src = "function noop takes nothing returns nothing\nendfunction\n";
    let out = compile226(src);
    let asm = assemble226(&out);
    let program = asm.program();
    let mut domain = TickExecDomain::new();
    domain
        .core
        .timer_domain
        .insert(1, tick_node226(5.0, 11, FamilyCallback::VtSlot18));
    domain
        .core
        .timer_domain
        .insert(2, tick_node226(5.0, 12, FamilyCallback::VtSlot18));
    let r = domain.on_game_tick(&program, true, false, 10.0);
    assert_eq!(
        r.fires.len(),
        2,
        "族2/3 各一 fire（同 due 平键=seq tiebreak）"
    );
    for (i, f) in r.fires.iter().enumerate() {
        let family = i + 1;
        let lane = f.lane.expect("族2/3 lane 在档");
        let (w, s, fire_body) = WS3_FIRE_CHAIN[family];
        assert_eq!(
            (lane.walk_shell, lane.step_body, lane.fire_body),
            (w, s, fire_body)
        );
        assert!(matches!(lane.shape, FamilyDispatchShape::VtSlot48));
        assert!(
            f.target.is_none()
                && f.dispatch.is_none()
                && f.action_runs.is_empty()
                && f.patrol.is_none(),
            "族{family}=委托登记零执行（不伪造 vt48）"
        );
    }
    // journal 边：FamilyDispatch×2（family/walk/step/fire/队列身份逐字段精确）。
    let mut seen = Vec::new();
    for e in domain.core.trigger_journal() {
        if let TriggerJournalOp::FamilyDispatch {
            family,
            walk_shell,
            step_body,
            fire_body,
            queue_name,
            queue_offset,
            shape,
        } = &e.op
        {
            let (w, s, fb) = WS3_FIRE_CHAIN[*family as usize];
            assert_eq!((*walk_shell, *step_body, *fire_body), (w, s, fb));
            let row = WS10_MAIN_QUEUE_ROW_BY_FAMILY[*family as usize];
            let (qn, qo, _) = WS10_QUEUE_WALK_HOSTS[row];
            assert_eq!((*queue_name, *queue_offset), (qn, qo));
            assert!(matches!(shape, FamilyDispatchShape::VtSlot48));
            seen.push(*family);
        }
    }
    assert_eq!(seen, vec![1, 2], "FamilyDispatch 边=族序（到期序）");
}

/// 族4 fire 真执行：变更旗位图一次性消费（mark→fire→走查后清零；空链早退
/// 不经代数站＝gen 不动）＋Family4Patrol 边。
#[test]
fn g5_family4_fire_patrol_wiring() {
    let src = "function noop takes nothing returns nothing\nendfunction\n";
    let out = compile226(src);
    let asm = assemble226(&out);
    let program = asm.program();
    let mut domain = TickExecDomain::new();
    domain.core.prmaps_patrol = PrMapsPatrol {
        slot_heads_028: vec![CHAIN_END; 64],
        nodes_078: Vec::new(),
        bitmap_098: vec![0, 0],
        group_count_0a8: 2,
        lru_last_0ac: CHAIN_END,
        count_0b0: 0,
        gen_0b4: 0,
    };
    assert!(domain.core.prmaps_mark_dirty_tile(0).is_ok());
    assert_eq!(
        domain.core.prmaps_mark_dirty_tile(65),
        Err(PatrolError::GroupOutOfRange(2)),
        "组号超位图界=结构化拒（显式输入面同界）"
    );
    domain
        .core
        .timer_domain
        .insert(3, tick_node226(5.0, 21, FamilyCallback::Direct));
    let r = domain.on_game_tick(&program, true, false, 10.0);
    assert_eq!(r.fires.len(), 1, "族4 一 fire");
    let f = &r.fires[0];
    assert!(matches!(
        f.lane.map(|l| l.shape),
        Some(FamilyDispatchShape::DirectPatrol)
    ));
    let rep = f.patrol.as_ref().expect("族4 分发执行结果在档");
    assert_eq!(rep.patrolled.len(), 1, "平铺 id 0 一趟巡检");
    assert_eq!(rep.patrolled[0].0, 0);
    assert!(rep.patrolled[0].1.visits.is_empty(), "空链早退（零节点）");
    assert_eq!(rep.groups_cleared, 1, "走查后清零=一次性变更旗");
    assert!(!rep.gen_wrapped);
    assert_eq!(
        domain.core.prmaps_patrol.bitmap_098,
        vec![0, 0],
        "位图已清（一次性旗消费）"
    );
    assert_eq!(domain.core.prmaps_patrol.gen_0b4, 0, "空链早退不经代数站");
    // journal：FamilyDispatch(family=3)＋Family4Patrol 边。
    let mut saw_dispatch = false;
    let mut saw_patrol = false;
    for e in domain.core.trigger_journal() {
        match &e.op {
            TriggerJournalOp::FamilyDispatch { family, shape, .. } => {
                assert_eq!(*family, 3);
                assert!(matches!(shape, FamilyDispatchShape::DirectPatrol));
                saw_dispatch = true;
            }
            TriggerJournalOp::Family4Patrol {
                patrolled,
                groups_cleared,
                gen_wrapped,
            } => {
                assert_eq!(
                    (patrolled.as_slice(), *groups_cleared, *gen_wrapped),
                    (&[0u32][..], 1, false)
                );
                saw_patrol = true;
            }
            _ => {}
        }
    }
    assert!(saw_dispatch && saw_patrol);
    // 每 fire 一趟分发（FUN_6f0371e0 直调形）：再置旗＋再 fire=再消费一趟。
    assert!(domain.core.prmaps_mark_dirty_tile(33).is_ok());
    domain
        .core
        .timer_domain
        .insert(3, tick_node226(20.0, 22, FamilyCallback::Direct));
    let r2 = domain.on_game_tick(&program, true, false, 30.0);
    let rep2 = r2.fires[0].patrol.as_ref().expect("第二趟分发在档");
    assert_eq!(rep2.patrolled.len(), 1);
    assert_eq!(rep2.patrolled[0].0, 33);
    assert_eq!(domain.core.prmaps_patrol.bitmap_098[1], 0, "第二趟清零");
}

/// 族4 巡检结构化拒：转录核错误通道上抛＝Family4PatrolRejected 边＋位图保持
/// （旗保持＝该批未消费）＋patrol 字段 None。
#[test]
fn g5b_family4_patrol_rejected_keeps_flag() {
    let src = "function noop takes nothing returns nothing\nendfunction\n";
    let out = compile226(src);
    let asm = assemble226(&out);
    let program = asm.program();
    let mut domain = TickExecDomain::new();
    domain.core.prmaps_patrol = PrMapsPatrol {
        slot_heads_028: vec![CHAIN_END; 33],
        // 平铺 id 32 槽头=节点 id 0（nodes_078 空→NodeOutOfRange 结构化拒）。
        nodes_078: Vec::new(),
        bitmap_098: vec![0, 0],
        group_count_0a8: 2,
        lru_last_0ac: CHAIN_END,
        count_0b0: 0,
        gen_0b4: 0,
    };
    domain.core.prmaps_patrol.slot_heads_028[32] = 0;
    assert!(domain.core.prmaps_mark_dirty_tile(32).is_ok());
    domain
        .core
        .timer_domain
        .insert(3, tick_node226(5.0, 31, FamilyCallback::Direct));
    let r = domain.on_game_tick(&program, true, false, 10.0);
    assert_eq!(r.fires.len(), 1);
    assert!(r.fires[0].patrol.is_none(), "拒=无分发结果");
    let mut saw = false;
    for e in domain.core.trigger_journal() {
        if let TriggerJournalOp::Family4PatrolRejected { family, error } = &e.op {
            assert_eq!(*family, 3);
            assert_eq!(*error, PatrolError::NodeOutOfRange(0));
            saw = true;
        }
    }
    assert!(saw, "Family4PatrolRejected 边在档");
    assert_ne!(
        domain.core.prmaps_patrol.bitmap_098[1], 0,
        "未走查组位图不清＝旗保持（后续族4 fire 可再消费）"
    );
}

/// 产品侧沿留面取舍登记四件（R221/R222 移交件裁定落档——GAME-TICK-W R226）。
#[test]
fn g6_product_retention_faces() {
    let faces = &subscription::PRODUCT_RETENTION_FACES;
    assert_eq!(faces.len(), 4);
    assert!(faces[0].face.contains("CAgentTimerEvent"), "移交①");
    assert!(faces[0].ruling.contains("不建模"), "取舍=不建模登记");
    assert!(faces[1].face.contains("装填"), "移交③（C7 零站）");
    assert!(faces[2].face.contains("FUN_6f03e790"), "移交②（WS11 判定）");
    assert!(faces[2].ruling.contains("E-0250"), "运动域归属注记");
    assert!(faces[3].face.contains("CBhPoBehavior"), "WS8 惰建面");
    assert!(faces[3].ruling.contains("ret4 空桩"), "零可观察效应注记");
}

/// 候选 A＝收割窗执行（引擎形）：`step_family_with_exec` 每弹即调 exec——
/// 推进支 exec 内插入节点被同支重基平移＋收割②重弹（同收割可重弹＝R224
/// 「handler 同收割内执行→重排被重基平移」机械对拍）；空转支 exec 内插入
/// due≤cand 节点同收割重弹。期望值由步进核六步/空转结构独立推演。
#[test]
fn g7_candidate_a_collect_window_exec() {
    use war3::math::softfloat::{soft_add, soft_sub};
    // ── 推进支（src=10、dt=20→cand=20≥src）：exec 插入 due=5 节点→重基平移
    //    （5−10=−5）→收割② T=carry=10 重弹。
    let mut td = TimerDomain::default();
    td.insert(0, tick_node226(10.0, 1, FamilyCallback::Direct));
    let mut inserted = false;
    let report = td.step_family_with_exec(0, false, 10.0, 20.0, &mut |tdm, fire| {
        if fire.seq == 1 && !inserted {
            inserted = true;
            tdm.insert(0, tick_node226(5.0, 2, FamilyCallback::Direct));
        }
    });
    assert!(inserted);
    assert_eq!(report.fired.len(), 2, "候选 A：同收割重弹");
    assert_eq!(report.fired[0].seq, 1);
    assert_eq!(report.fired[1].seq, 2);
    assert_eq!(
        report.fired[1].due.to_bits(),
        5.0f32.to_bits(),
        "同收割重弹原值（due 5≤收割①阈值 10——TIMER-EV2 ② 引擎形）"
    );
    assert_eq!(td.families[0].tick_count_044, 1, "重基伴生纪元跨越 +1");
    // ── 推进支·重基平移支：exec 插入 due=15＞收割①阈值 10→逃逸本收割→
    //    被同支重基平移（15−10=5）→收割② T=carry=10 重弹（R224「重排被重基
    //    平移」机械对拍——AI 分块重排缝的核形）。
    let mut td3 = TimerDomain::default();
    td3.insert(0, tick_node226(10.0, 1, FamilyCallback::Direct));
    let report3 = td3.step_family_with_exec(0, false, 10.0, 20.0, &mut |tdm, fire| {
        if fire.seq == 1 {
            tdm.insert(0, tick_node226(15.0, 2, FamilyCallback::Direct));
        }
    });
    assert_eq!(report3.fired.len(), 2, "重基平移支：收割②重弹");
    assert_eq!(
        report3.fired[1].due.to_bits(),
        soft_sub(15.0, 10.0).to_bits(),
        "重基平移=soft_sub(due, src)（E-0231 事实J/emu EM2 形）"
    );
    assert_eq!(td3.families[0].tick_count_044, 1);
    assert_eq!(td.families[0].tick_count_044, 1, "重基伴生纪元跨越 +1");
    // 尾值=carry（推进支⑤ FUN_6f036efb 站形）：carry=soft_sub(cand, src)。
    assert_eq!(
        td.families[0].now_040.to_bits(),
        soft_sub(soft_add(0.0, 20.0), 10.0).to_bits(),
        "推进支尾写 carry"
    );
    // ── 空转支（src=300、dt=10→cand=10）：exec 插入 due=8≤cand 节点→同收割
    //    重弹（零重基、零纪元跨越）。
    let mut td2 = TimerDomain::default();
    td2.insert(0, tick_node226(10.0, 1, FamilyCallback::Direct));
    let report2 = td2.step_family_with_exec(0, false, 300.0, 10.0, &mut |tdm, fire| {
        if fire.seq == 1 {
            tdm.insert(0, tick_node226(8.0, 2, FamilyCallback::Direct));
        }
    });
    assert_eq!(report2.fired.len(), 2, "空转支同收割重弹");
    assert_eq!(report2.fired[1].seq, 2);
    assert_eq!(report2.fired[1].due.to_bits(), 8.0f32.to_bits());
    assert_eq!(td2.families[0].tick_count_044, 0, "空转支零重基");
}

/// 纪元回绕周期常量 join：EPOCH_WRAP_PERIOD 位型=VALUE_SOURCE_INIT_BITS
/// （TIMER-EV4 G1 [堆+0x48]=固定 300.0f——const 求值位型对合）。
#[test]
fn g8_epoch_period_const_join() {
    assert_eq!(
        EPOCH_WRAP_PERIOD.to_bits(),
        VALUE_SOURCE_INIT_BITS,
        "300.0f 纪元回绕周期=G1 位钉"
    );
}

// ── H 节：WSIM-EV4（R230）WS12/WS13＋E-0267b 消费验收（WSIM-W2 纯消费写码
//    窗 R231，2026-12-11；权威面=e0231.md 增补 WS12–WS15＋e0267.md 增补 b＋
//    e0250.md 消费注记八/九；零 REA job） ──

use war3::script_runtime::tick_exec::RectRecord;
use war3::tick_consumers::TIMER_FAMILY_PAIRS;
use war3::world_runtime::player_trig_geom::geom_region::{
    GeomRegionStore, RegionWriteChainStations,
};
use war3::world_runtime::world_sim_sub::async_idle::WS12_LANE_BODIES;
use war3::world_runtime::world_sim_sub::async_idle::{AsyncIdlePump, AsyncIdlePumpInput};
use war3::world_runtime::world_sim_sub::rebuild_flush::{
    rebuild_flush_execute, RebuildFlushInput, RebuildFlushReport, REBUILD_FLUSH_CALLERS,
    REBUILD_FLUSH_PASSES,
};

const SHA_SUMMARY_WS12: &str = "2b3ee3b206300c9112a7a0569defcb6ad27e2462433cddf93779e3fb13dbc272";
const SHA_SUMMARY_E0267B: &str = "2086cbd1c87d9036420ecadadb4373b38650c6958a7dff692ad691651d48bd10";

fn ws12_text() -> String {
    let bytes = read_evidence("evidence/summaries/e0231-ws12-static.txt");
    assert_eq!(sha256_lf_hex(&bytes), SHA_SUMMARY_WS12, "WS12 摘要钉值");
    String::from_utf8(bytes).unwrap()
}

fn e0267b_text() -> String {
    let bytes = read_evidence("evidence/summaries/e0267b-region-static.txt");
    assert_eq!(
        sha256_lf_hex(&bytes),
        SHA_SUMMARY_E0267B,
        "E-0267b 摘要钉值"
    );
    String::from_utf8(bytes).unwrap()
}

/// H0：WS12/E-0267b 双摘要钉值＋权威 token（机械解析面；摘要行直引）。
#[test]
fn h0_wsim_ev4_summary_pins_and_tokens() {
    let ws12 = ws12_text();
    for tok in [
        "checks=93 fails=0",
        "game.dll sha256=e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
        "pump FUN_6f02eef0",
        "epoch-loop while(0x6fbb82d4<dt)",
        "tail gate DAT_6fbb81d4<=dt",
        "walker x3 isomorphic (52 instr",
        "advance gate [fam+0x48]<=cand",
        "guard |source|<DAT_6fb59470",
        "pop core FUN_6f0321e0",
        "serial tie-break on equal due",
        "flags=(flags&~0x10000)|0x20000",
        "rebuild FUN_6f035f30",
        "NO family1(l) shell walk",
        "rebuild callers=[0x6f02e180, 0x6f02fcf0 session-switch, 0x6f030ac0]",
        "CBhPoBehavior ctor 0x6f0fbc20",
        "xrefs=[] (zero-reference",
        "tag dwords 0x3e202062,0x3e70726a",
        "subscribe base FUN_6f037ca0",
        "0x6f0437e0(TimerStart self-sub)",
    ] {
        assert!(ws12.contains(tok), "WS12 摘要缺 token {tok}");
    }
    let e0267b = e0267b_text();
    for tok in [
        "checks=53 fails=0",
        "RegionAddRect 0x6f1f2a00",
        "RegionClearRect 0x6f1f2ab0",
        "FUN_6f042b10",
        "clamp formula constants 0xfd000000/0xfd800000",
        "max+1 closed interval",
        "flag 0x1000000=enter bit",
        "FUN_6f037350() 'lga+' object resolve",
        "0x6f952a60 = 9027046f",
        "FUN_6f042790",
        "[entry+0x40]&0x10000000",
        "CSiRequest<CProximityMap> pool FUN_6f0fa290",
    ] {
        assert!(e0267b.contains(tok), "E-0267b 摘要缺 token {tok}");
    }
}

/// H1：三 (l) 队身份 const join——WS12_LANE_BODIES 三列与 WS10 (l) 行/四步表/
/// 族对表逐行机械对合；重建冲刷四趟站表与 WS10 主队行对合（零复制锁）。
#[test]
fn h1_lane_identity_const_joins() {
    // 槽位=WS10 (l) 行（行1/3/5）；走查宿主=泵。
    for (lane_idx, pano_row) in [(0usize, 1usize), (1, 3), (2, 5)] {
        let (shell, walker, ring, rearm, slot) = WS12_LANE_BODIES[lane_idx];
        let (q, s, h) = WS10_QUEUE_WALK_HOSTS[pano_row];
        assert_eq!(slot, s, "lane{lane_idx} 槽=WS10 行{pano_row} ({q})");
        assert!(h.contains("AsyncIdle"), "lane{lane_idx} 走查宿主=泵");
        // 壳/walker=TIMER_FOUR_STEPS 同族行（壳序 25c0/600/5e0）。
        assert_eq!(
            (shell, walker),
            TIMER_FOUR_STEPS[lane_idx],
            "lane{lane_idx} 壳/walker=四步表行{lane_idx}"
        );
        // 弹环/重臂=TIMER_FAMILY_PAIRS 行（行序=摘要 walker 地址序：行0=族1、
        // 行1=族3、行2=族2——WS12 复钉 f2=0351a0/035010、f3=035150/034fd0）。
        let pair_row = match lane_idx {
            0 => 0usize, // 族1(l)→族1 族对=表行0
            1 => 2usize, // 族2(l)→族2 族对=表行2
            _ => 1usize, // 族3(l)→族3 族对=表行1
        };
        assert_eq!(
            (ring, rearm),
            TIMER_FAMILY_PAIRS[pair_row],
            "lane{lane_idx} 弹环/重臂=族对表行{pair_row}"
        );
    }
    // 族1(l) 弹环/重臂=族对表行0（035100/034f90）。
    assert_eq!(
        (WS12_LANE_BODIES[0].2, WS12_LANE_BODIES[0].3),
        TIMER_FAMILY_PAIRS[0],
        "lane0 弹环/重臂=族对表行0"
    );
    // 重建冲刷四趟：队名/槽=WS10 行2/3/4/5；壳/弹环=对应族体（族2 两趟同、
    // 族3 两趟同——WS13「每族主队槽+伴队槽各一趟」）。
    for (pass_idx, pano_row) in [(0usize, 2usize), (1, 3), (2, 4), (3, 5)] {
        let (name, clear_site, slot, shell, ring) = REBUILD_FLUSH_PASSES[pass_idx];
        let (q, s, _) = WS10_QUEUE_WALK_HOSTS[pano_row];
        assert_eq!(name, q, "趟{pass_idx} 队列名=WS10 行{pano_row}");
        assert_eq!(slot, s, "趟{pass_idx} 队槽=WS10 行{pano_row}");
        // 位旗清站=队槽+0x4c 律（WS13 四位旗偏移律）。
        assert_eq!(clear_site, slot + 0x4c, "趟{pass_idx} 位旗=队槽+0x4c");
        let lane = if pass_idx < 2 { 1usize } else { 2usize };
        assert_eq!(
            shell, WS12_LANE_BODIES[lane].0,
            "趟{pass_idx} 壳=族{lane} 体"
        );
        assert_eq!(
            ring, WS12_LANE_BODIES[lane].2,
            "趟{pass_idx} 弹环=族{lane} 体"
        );
    }
    // 族1 堆级释放不走查壳（0x6f0325c0 零在趟表）＋callers 三面。
    for (_, _, _, shell, _) in REBUILD_FLUSH_PASSES {
        assert_ne!(shell, 0x6f03_25c0, "族1 走查壳不在冲刷趟表");
    }
    assert_eq!(
        REBUILD_FLUSH_CALLERS,
        [0x6f02_e180, 0x6f02_fcf0, 0x6f03_0ac0],
        "重建体 callers（会话切换体在列）"
    );
}

/// H2：泵结构（WS12 摘要行 6 机械对拍）——门关零走查／量子推进供给缺席=
/// 结构化 Pending 止轮（量子与尾段同停）／量子轮序 0x6f0325c0→600→5e0＋
/// 尾段三壳 dt 主域单轮。
#[test]
fn h2_pump_structure_gate_quantum_tail() {
    // 门关：零走查（[DAT_6fbb82bc+0x3c]!=0 拦截）。
    let mut pump = AsyncIdlePump::default();
    let r = pump.pump_step(AsyncIdlePumpInput {
        gate_mgr_3c_open: false,
        dt: 700.0,
        ..Default::default()
    });
    assert!(r.gate_blocked, "门拦截标记");
    assert!(r.quantum_walks.is_empty() && r.tail_walks.iter().all(|t| t.is_none()));
    assert_eq!(pump.quantum_iterations + pump.tail_shell_calls, 0);

    // 量子推进供给缺席且钟<dt＝结构化 Pending 止轮（不猜推进量；尾段同停）。
    pump = AsyncIdlePump::default();
    let r = pump.pump_step(AsyncIdlePumpInput {
        dt: 10.0,
        epoch_clock_advance: None,
        ..Default::default()
    });
    assert!(r.quantum_advance_pending, "推进供给缺席=Pending 止轮");
    assert!(r.quantum_walks.is_empty() && r.tail_walks.iter().all(|t| t.is_none()));

    // 量子循环 while([0x6fbb82d4]<dt)：钟 0→300→600→900（软加精确域），
    // 650.0 dt 下 0/300/600 三轮各走查三壳（序=族1(l)→族2(l)→族3(l)）；
    // 尾段门 DAT_6fbb81d4(+0.0f)<=650 → 三壳单轮（dt 主域）。
    pump = AsyncIdlePump::default();
    let r = pump.pump_step(AsyncIdlePumpInput {
        gate_mgr_3c_open: true,
        dt: 650.0,
        epoch_clock_advance: Some(300.0),
        lane_paused: [false; 3],
        lane_src_048: [EPOCH_WRAP_PERIOD; 3],
    });
    assert_eq!(r.quantum_walks.len(), 3, "0<650/300<650/600<650 三轮");
    assert_eq!(pump.quantum_iterations, 3);
    assert_eq!(pump.epoch_clock_6fbb82d4.to_bits(), 900.0f32.to_bits());
    assert_eq!(r.epoch_clock_after.to_bits(), 900.0f32.to_bits());
    // 走查形状（cand=now+dt_arg；值源 300≤cand→推进支 (2,1)，否则空转 (1,0)）：
    // 轮0 dt_arg=0→cand=0<300 空转；轮1 dt_arg=300→cand=300≥300 推进支
    // （now←carry=0）；轮2 dt_arg=600→cand=600≥300 推进支。堆空=零 fire。
    for (iter, expected) in [(0usize, (1u32, 0u32)), (1, (2, 1)), (2, (2, 1))] {
        for (lane_i, lane_rep) in r.quantum_walks[iter].iter().enumerate() {
            assert_eq!(
                (lane_rep.pair_6f035100_calls, lane_rep.pair_6f034f90_calls),
                expected,
                "量子轮{iter} lane{lane_i} 走查支形状"
            );
        }
    }
    // 尾段三走查（每壳恰一轮；审计=3）。
    assert!(r.tail_walks.iter().all(|t| t.is_some()), "尾段三壳单轮");
    assert_eq!(pump.tail_shell_calls, 3);
}

/// H3：伴队 walker 族力学＝单源步进核（WS12「推进支门 [族+0x48]<=cand 真跨
/// 纪元才走」对 R226 供给修正印证；EM2 六步推进支位级形）——族3(l) 跨 300.0f
/// 纪元帧：收割①（旧纪元 due≤值源）→重基（纪元计数+1）→余差→收割②。
#[test]
fn h3_lane_walk_advance_branch_epoch_cross() {
    let mut pump = AsyncIdlePump::default();
    // 族3(l)（lane2）单发节点 due=250.0：量子趟（dt_arg=0）空转不 fire；
    // 尾段（dt=300）值源 300≤cand(0+300) → 推进支六步。
    pump.lanes
        .insert(2, tick_node226(250.0, 7, FamilyCallback::VtSlot18));
    let r = pump.pump_step(AsyncIdlePumpInput {
        gate_mgr_3c_open: true,
        dt: 300.0,
        epoch_clock_advance: Some(300.0),
        lane_paused: [false; 3],
        lane_src_048: [EPOCH_WRAP_PERIOD; 3],
    });
    // 量子趟：0<300 一轮，空转支（cand=0；300>0）零 fire。
    assert_eq!(r.quantum_walks.len(), 1);
    assert!(r.quantum_walks[0][2].fired.is_empty(), "量子趟空转零 fire");
    // 尾段（dt=300）：cand=300；300<=300 → 推进支：carry=0（ε 冲零）→
    // 收割①（due 250≤300 fire，epoch_044=0 旧纪元）→重基（纪元计数 0→1）→
    // 收割②（阈值 carry=0 零 fire）。
    let tail = r.tail_walks[2].as_ref().expect("族3(l) 尾段走查");
    assert_eq!(tail.fired.len(), 1, "收割①单发");
    let f = &tail.fired[0];
    assert_eq!(f.seq, 7);
    assert_eq!(f.due.to_bits(), 250.0f32.to_bits());
    assert_eq!(f.epoch_044, 0, "收割①=旧纪元号");
    assert!(
        f.callback == Some(FamilyCallback::VtSlot18),
        "族3 fire 体身份"
    );
    assert!(!f.rearmed && f.freed_to_freelist, "单发入自由链");
    // 推进支形状计数（T6/EM2：收割体×2＋重基体×1）＋堆/钟终态。
    assert_eq!((tail.pair_6f035100_calls, tail.pair_6f034f90_calls), (2, 1));
    assert_eq!(pump.lanes.families[2].tick_count_044, 1, "重基纪元计数+1");
    assert_eq!(
        pump.lanes.families[2].now_040.to_bits(),
        0.0f32.to_bits(),
        "尾钟=carry"
    );
    assert!(pump.lanes.families[2].heap.is_empty(), "单发已回收");
}

/// H4：重建冲刷执行域（WS13 五趟对机械对拍）——趟序（族2 主→族2(l)→族3 主→
/// 族3(l)）＋位旗清强制（paused=false 走查）＋族1 堆级释放（自身钟弹环、不走
/// 查壳）＋Ipse mgr 销毁支（五队残余清空）。
#[test]
fn h4_rebuild_flush_five_pass_sequence() {
    let mut main = TimerDomain::default();
    let mut lanes = TimerDomain::default();
    // 族2 主队 due=7 / 族2(l) due=5 / 族3 主队 due=8（flush_dt=10 全在域）；
    // 族1 主堆 due=3（自身钟 5.0——堆级释放收割域，非走查域）。
    main.insert(1, tick_node226(7.0, 21, FamilyCallback::VtSlot18));
    lanes.insert(1, tick_node226(5.0, 22, FamilyCallback::VtSlot18));
    main.insert(2, tick_node226(8.0, 23, FamilyCallback::VtSlot18));
    main.insert(0, tick_node226(3.0, 31, FamilyCallback::DispatchStation));
    main.families[0].now_040 = 5.0;
    let report: RebuildFlushReport = rebuild_flush_execute(
        &mut main,
        &mut lanes,
        &RebuildFlushInput {
            flush_dt: 10.0,
            main_src_048: [EPOCH_WRAP_PERIOD; 3],
            lane_src_048: [EPOCH_WRAP_PERIOD; 3],
        },
    );
    // 趟序（REBUILD_FLUSH_PASSES=族2 主→族2(l)→族3 主→族3(l)）与 fired 归属。
    assert_eq!(report.walk_passes[0].fired.len(), 1, "族2 主队趟 fire");
    assert_eq!(report.walk_passes[0].fired[0].seq, 21);
    assert_eq!(report.walk_passes[1].fired.len(), 1, "族2(l) 趟 fire");
    assert_eq!(report.walk_passes[1].fired[0].seq, 22);
    assert_eq!(report.walk_passes[2].fired.len(), 1, "族3 主队趟 fire");
    assert_eq!(report.walk_passes[2].fired[0].seq, 23);
    assert!(report.walk_passes[3].fired.is_empty(), "族3(l) 空");
    // 走查形：flush_dt=10<值源 300＝空转支（pair 1/0）——位旗清=paused=false
    // 强制（执行器无 paused 入参=结构面），收割照走。
    for (i, rep) in report.walk_passes.iter().enumerate() {
        assert_eq!(
            (rep.pair_6f035100_calls, rep.pair_6f034f90_calls),
            (1, 0),
            "趟{i} 空转支形状（清位旗后走查）"
        );
    }
    // 族1 堆级释放：自身钟 5.0 弹环收割 due=3（不走查壳＝无步进无重基——
    // 纪元计数不变）；(l) 堆空。
    assert_eq!(report.family1_ring_drains[0].len(), 1, "族1 主堆堆级弹环");
    assert_eq!(report.family1_ring_drains[0][0].seq, 31);
    assert_eq!(
        report.family1_ring_drains[0][0].due.to_bits(),
        3.0f32.to_bits()
    );
    assert!(report.family1_ring_drains[1].is_empty(), "族1(l) 堆空");
    // 销毁支：五队残余随堆对象销毁丢弃（堆清空）＋mgr 销毁标记。
    assert!(report.ipse_mgr_destroyed, "Ipse mgr 销毁站");
    for fam in 0..3usize {
        assert!(main.families[fam].heap.is_empty(), "主队{fam} 销毁清空");
        assert!(lanes.families[fam].heap.is_empty(), "伴队{fam} 销毁清空");
    }
}

/// H5：E-0267b 注册侧写链产品面——七站锚钉值（摘要行直引）＋set_rect 写链
/// 审计（逐格旗 add=0x1000000/clear=0＋视窗钳制标记＋触及数；格效果零变化）。
#[test]
fn h5_e0267b_region_write_chain_audit() {
    // 七站锚=摘要行钉值（native→042b10→041c60→0fa0c0→0fa140；句柄写站/释放镜像）。
    let s = RegionWriteChainStations::NATIVE_ADD_RECT;
    assert_eq!(s, 0x6f1f_2a00, "RegionAddRect native");
    assert_eq!(RegionWriteChainStations::NATIVE_CLEAR_RECT, 0x6f1f_2ab0);
    assert_eq!(RegionWriteChainStations::NATIVE_CREATE, 0x6f1d_e660);
    assert_eq!(
        RegionWriteChainStations::FN_REGION_HANDLE_RESOLVE,
        0x6f1d_12d0
    );
    assert_eq!(
        RegionWriteChainStations::FN_RECT_HANDLE_RESOLVE,
        0x6f1d_0790
    );
    assert_eq!(RegionWriteChainStations::FN_SPACE_WRITE_CORE, 0x6f04_2b10);
    assert_eq!(
        RegionWriteChainStations::FN_WORLD_TO_CELL_BOUNDS,
        0x6f04_1c60
    );
    assert_eq!(RegionWriteChainStations::FN_SPACE_GRID_FILL, 0x6f0f_a0c0);
    assert_eq!(RegionWriteChainStations::FN_SPACE_CELL_MARK, 0x6f0f_a140);
    assert_eq!(
        RegionWriteChainStations::FN_SLOT24_HANDLE_WRITE,
        0x6f04_2790
    );
    assert_eq!(RegionWriteChainStations::CT_REGION_SLOT24_CELL, 0x6f95_2a60);
    assert_eq!(RegionWriteChainStations::FN_SPACE_RELEASE, 0x6f0f_a240);
    assert_eq!(
        RegionWriteChainStations::CELL_FLAG_ENTER,
        0x100_0000,
        "enter 位旗"
    );

    let mut store = GeomRegionStore::new();
    let h = store.create_region();
    // 96×64 世界矩形→格域 (0,0)-(4,3)（C7 量化+max+1 闭区间）＝12 格。
    let rect = RectRecord {
        min_x: 0.0,
        min_y: 0.0,
        max_x: 96.0,
        max_y: 64.0,
        destroy_requested: false,
    };
    let touched = store.set_rect(h, rect, 0.0, 0.0, true);
    assert_eq!(touched, 12, "96/32+1=4 × 64/32+1=3 闭区间格数");
    let rec = store.region_rect_log.last().copied().expect("写链审计在档");
    assert_eq!(rec.region_handle, h);
    assert!(rec.add);
    assert_eq!(rec.cell_flag, 0x100_0000, "add 趟逐格旗=enter 位");
    assert!(!rec.viewport_clamped, "未供视窗=无钳制标记");
    assert_eq!(rec.cells_touched, 12);
    // clear 趟：旗=0（FUN_6f0fa0c0 第三参 -(p2!=0)&0x1000000）。
    let touched = store.set_rect(h, rect, 0.0, 0.0, false);
    assert_eq!(touched, 12);
    let rec = store.region_rect_log.last().copied().unwrap();
    assert!(!rec.add && rec.cell_flag == 0, "clear 趟旗=0");
    // 视窗钳制（[空间 mgr+0x54..0x60] 面=region_grid_bounds 供给）：
    // (0,0)-(2,2) 窗钳 96×64 矩形（原界 (0,0)-(4,3) 半开）→半开 (0,0)-(2,2)
    // ＝2×2=4 格，标记 viewport_clamped。
    store.region_grid_bounds = Some((0, 0, 2, 2));
    let touched = store.set_rect(h, rect, 0.0, 0.0, true);
    assert_eq!(touched, 4, "钳后半开区间 2×2 格");
    let rec = store.region_rect_log.last().copied().unwrap();
    assert!(rec.viewport_clamped, "视窗钳制标记");
    assert_eq!(rec.cells_touched, 4);
}

/// H6：WS15 勘正消费落位（源码红线）——②站 comp 派发链 tuple 勘正
/// （6f036f10/035150/034fd0）与同因 comp 链站（motion_chain 族）已落；①③站
/// （行走链时钟=时钟头 lane）保留 6f036fb0 钉＋相抵登记注记
/// （e0250.md 消费注记九）。
#[test]
fn h6_ws15_correction_source_redlines() {
    let root = repo_root();
    let read = |p: &str| String::from_utf8(std::fs::read(root.join(p)).expect(p)).unwrap();
    // ②站（comp 派发链）：tuple 勘正已落（WS12 复钉值）。
    let wr = read("crates/war3/src/world_runtime.rs");
    assert!(
        wr.contains("6f036f10/035150/034fd0"),
        "motion_exec 档 walker tuple=族3 值"
    );
    assert!(!wr.contains("6f036fb0/0351a0/035010"), "旧混搭 tuple 已消");
    // 同因 comp 链站：motion_chain 域 walker 钉=0x6f036f10。
    let mc = read("crates/war3/src/world_runtime/motion_chain.rs");
    assert!(mc.contains("FUN_6f036f10 walker"), "comp 链 walker 勘正");
    assert!(!mc.contains("FUN_6f036fb0 walker"), "comp 链旧钉已消");
    let mcd = read("crates/war3/src/world_runtime/motion_chain/drive.rs");
    assert!(mcd.contains("FUN_6f036f10"), "comp 驱动 walker 勘正");
    assert!(!mcd.contains("FUN_6f036fb0"), "comp 驱动旧钉已消");
    // ①③站（行走链时钟=时钟头 lane）：6f036fb0 钉保留＋相抵登记注记在档。
    let mw = read("crates/war3/src/world_runtime/motion_walk.rs");
    assert!(mw.contains("FUN_6f036fb0"), "时钟头 lane 钉保留");
    assert!(mw.contains("消费注记九"), "相抵登记指针在档");
    let ed = read("crates/war3/src/world_entry/drive.rs");
    assert!(ed.contains("消费注记九"), "C18 站相抵登记指针在档");
    // 模板载体注记（motion_exec/queue.rs 转录基 lane 身份）。
    let q = read("crates/war3/src/world_runtime/motion_exec/queue.rs");
    assert!(q.contains("0x6f034fd0"), "模板 lane 身份注记在档");
}

// ── I 节：WSIM-EV5（R232）WS16–WS20 消费验收（WSIM-W3 纯消费写码窗
//    R233，2026-12-11；权威面=e0231.md 增补 WS16–WS20＋e0267.md 增补 c＋
//    e0250.md 对账注记；摘要=evidence/summaries/e0231-ws16-static.txt
//    214/214；预期值机械解析摘要/探针向量表——期望不经产品代码；零 REA
//    job、零 War3.exe 启动/attach、零运行期探针、零视觉判读） ──

use war3::world_runtime::motion_cluster::flush_div32;
use war3::world_runtime::motion_convert::grow_exp5;
use war3::world_runtime::motion_exec::clamp_bits;
use war3::world_runtime::player_trig_geom::blight_core::{
    HANDLE_RESOLVE_BODY, HANDLE_TABLE_SINGLETON,
};
use war3::world_runtime::player_trig_geom::geom_region::{
    region_rect_cell_bounds, world_to_region_cell, LgaResolveChainStations,
};
use war3::world_runtime::region_detect::{obj_flags, FN_DETECT_STATION};
use war3::world_runtime::world_sim_sub::dispatch48::{
    BEHAVIOR_DESC_KEY_SLOTS, BEHAVIOR_DESC_STUB_COUNT, BEHAVIOR_DESC_STUB_SIZE,
    BEHAVIOR_DESC_STUB_TABLE_WINDOW, STUB_0X6F1004C0_ADDR, STUB_0X6F1004C0_BYTES,
    TAG_KEY_PRIMARY_0X6F1004C0, TAG_KEY_SECONDARY_0X6F1004C0,
};
use war3::world_runtime::world_sim_sub::rebuild_flush::{
    AGILE_DATA_DTOR_RTTI_RELEASES, FN_AGILE_DATA_DTOR, FN_INCREMENTAL_FLUSH_SHELL,
    FN_SCALAR_DELETING_DTOR, FN_SESSION_ORCHESTRATION_HOST, REBUILD_PARAM_FULL,
    REBUILD_PARAM_INCREMENTAL,
};

const SHA_SUMMARY_WS16: &str = "7f9477df0ee2aab3c020e893dc83a800ecb47e3091a9f84b4b4e22d116a39229";
const SHA_PROBE_WS16: &str = "124aa7d408d48a6a7c2475e07daf0056ffbe7fab298adb15a5ebe889056be988";
const SUMMARY_PATH_WS16: &str = "evidence/summaries/e0231-ws16-static.txt";

fn ws16_text() -> String {
    let bytes = read_evidence(SUMMARY_PATH_WS16);
    assert_eq!(sha256_lf_hex(&bytes), SHA_SUMMARY_WS16, "WS16 摘要钉值");
    String::from_utf8(bytes).unwrap()
}

/// I0：WS16 摘要/探针双钉值＋权威 token（机械解析面——摘要 17 行逐 token
/// 直引＋e0231.md WS16–WS20 节题）。
#[test]
fn i0_wsim_ev5_summary_pins_and_tokens() {
    assert_eq!(
        sha256_lf_hex(&read_evidence("evidence/parsers/probe_e0231ws16_static.py")),
        SHA_PROBE_WS16,
        "探针钉值"
    );
    let text = ws16_text();
    for tok in [
        "WSIM-EV5 probe_e0231ws16_static — E-0231 WS16-WS20 / E-0267 增补 c (2026-12-11)",
        "target Game.dll sha256=e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
        "S1 mechanical vectors=38",
        "S1 chain anchors: E-0327 C7.4 [0,64]x[0,32]->3x2; E-0250G Booty Bay 0/768/384/767/383",
        "S2 flush-host census: 6f02e180=AGILE_DATA dtor(full,0,0) <- 6f02ec70(vt deleting dtor); 6f030ac0=incr shell(1,ECX) <- 6f1c1f20 session-orchestration",
        "S3 lga-chain census: 6f037350 dual-table resolver; 6f108280=[obj+0x238] getter x5; 6f0f96d0 wrapper |=0x10000000 x2; 6f0f9680 CSiRequest fill+pool x2; 6f047290 slot-rebuild x2; 6f02ec70 scalar-deleting dtor (vt only)",
        "S4 stub window [0x6f100400,0x6f100600): 21 key-pair setter stubs (int3-separated); 0x6f1004c0 = ('b  >','jrp>')",
        "S5 re-arm family 6f034f90/6f034fd0/6f035010/6f035050: 30-instruction isomorphic; sole call = FUN_6f0528b0 (soft_sub) at matching site; data[1..count) due -= [heap+0x48]",
        "TOTAL pass=214 fail=0",
    ] {
        assert!(text.contains(tok), "WS16 摘要缺 token：{tok}");
    }
    let md = String::from_utf8(read_evidence("docs/evidence/e0231.md")).unwrap();
    for tok in [
        "### WS16／FUN_6f042b10 rect→格域链 asm 级定谳——「clamp 公式组」正名＝除 32 位门（沿留①闭合）",
        "### WS17／重建冲刷双宿主定谳（沿留②闭合）",
        "### WS18／'lga+' 对象解析链六体转录（沿留③闭合）",
        "### WS19／comp 池 tag 键对消费面定谳（沿留④闭合；普查主体 E-0250G 命中即引）",
        "### WS20／重臂族四体字节级同构（沿留⑤闭合；TIMER-EV3 ④ 软减语义在档引）",
        "指数减 5 位型（Inf→0x7d000000/0xfd000000 有限大、NaN 0x7fc00000→0x7d400000）＝引擎真实退化形",
        "mgr+0x6c/0x70 基准 cell 语义定谳**＝**地图矩形左下角世界坐标（格域换算基）",
        "resolve_containing_procedure(0x6f1004c0)=not_in_procedure",
        "ISOMORPHIC_ALL=True",
    ] {
        assert!(md.contains(tok), "e0231 详情档缺 token：{tok}");
    }
}

/// I1：WS16 div32 位门 38 向量＋6 链锚机械对拍——产品单源 [`flush_div32`]
/// 位型（期望值=测试内独立 f32 除法/位钉，不经产品代码）＋双承载
/// （E-0284 G1 [`clamp_bits`]）位型恒等 join＋逆门 [`grow_exp5`] ×32 位型；
/// 链锚经产品量化面（[`region_rect_cell_bounds`]/[`world_to_region_cell`]）。
///
/// 向量表机械转录自探针 `probe_e0231ws16_static.py` S1（20 valid＋6 zero
/// ＋±0/boundary/±Inf/NaN 5＋mul32 6+1＝38）；±Inf/NaN=指数减 5 位型＝
/// 引擎真实退化形（Inf→0x7d000000/−Inf→0xfd000000/NaN→0x7d400000 位钉），
/// **不得当浮点除法建模**；bits<0x03000000 保守归零域（含 ±0/denormal/
/// exp<6）；0x03000000 边界=精确 2^−126。
#[test]
fn i1_ws16_div32_gate_vectors_and_chain_anchors() {
    // 门==f32 除 32 位型（正/负 normal 全域——20 向量）。
    const VALID: [f32; 20] = [
        1.0, 2.0, 32.0, 640.0, 0.03125, 24576.0, 12288.0, 12345.678, 1e30, 8388608.0, 50331648.0,
        1e-30, 5.8e-37, -1.0, -32.0, -12544.0, -6400.0, -12032.0, -5888.0, -1e30,
    ];
    for f in VALID {
        let expect = (f / 32.0).to_bits();
        assert_eq!(
            flush_div32(f.to_bits()),
            expect,
            "S1.gate==div32 {f}（期望 bits({f}/32)）"
        );
        // 双承载位型恒等（E-0284 G1 clamp_bits=FUN_6f773bf0 直录；WS16
        // inline 站=第三副本——三副本同位型、有意不合并各注其址）。
        assert_eq!(clamp_bits(f).to_bits(), expect, "S1 clamp_bits 同位型 {f}");
    }
    // 下溢归零域（bits<0x03000000：±0/denormal/exp<6 小 normal）→0（6 向量）。
    const UNDERFLOW: [f32; 6] = [
        0.0,
        1e-40,
        1e-38,
        f32::from_bits(0x0100_0000),
        f32::from_bits(0x0280_0000),
        f32::from_bits(0x02ff_ffff),
    ];
    for f in UNDERFLOW {
        assert_eq!(
            flush_div32(f.to_bits()),
            0,
            "S1.gate==0 {f} bits={:08x}",
            f.to_bits()
        );
    }
    // ±0／0x03000000 边界／±Inf/NaN 引擎退化形位钉（5 锚）。
    assert_eq!(flush_div32(0x0000_0000), 0, "S1.gate +0");
    assert_eq!(flush_div32(0x8000_0000), 0, "S1.gate -0");
    assert_eq!(
        flush_div32(0x0300_0000),
        (f32::from_bits(0x0300_0000) / 32.0).to_bits(),
        "S1.gate boundary 0x03000000=2^−121（÷32=2^−126 精确）"
    );
    assert_eq!(
        flush_div32(0x7f80_0000),
        0x7d00_0000,
        "S1.gate +Inf→0x7d000000"
    );
    assert_eq!(
        flush_div32(0xff80_0000),
        0xfd00_0000,
        "S1.gate -Inf→0xfd000000"
    );
    assert_eq!(
        flush_div32(0x7fc0_0000),
        0x7d40_0000,
        "S1.gate NaN→0x7d400000"
    );
    // 逆门（FUN_6f03d790/E-0314）：exp≠0 位型 +0x02800000==×32（6+1 向量；
    // 零/denormal 不缩放）。
    const MUL32: [f32; 6] = [1.0, 32.0, -12544.0, 24576.0, 0.03125, 1e30];
    for f in MUL32 {
        let v = f.to_bits();
        let expect = (f * 32.0).to_bits();
        assert_eq!(grow_exp5(v), expect, "S1.mul32 {f}");
    }
    assert_eq!(grow_exp5(0), 0, "S1.mul32 zero 不缩放");
    // 链锚 6 件经产品量化面（E-0327 C7.4 3×2＋E-0250G Booty Bay
    // 0/768/384/767/383——edge−origin 操作数序由锚值反证）。
    let rect = RectRecord {
        min_x: 0.0,
        min_y: 0.0,
        max_x: 64.0,
        max_y: 32.0,
        destroy_requested: false,
    };
    assert_eq!(
        region_rect_cell_bounds(rect, 0.0, 0.0),
        (0, 0, 3, 2),
        "S1.chain C7.4 [0,64]x[0,32]→3x2（max+1 闭区间）"
    );
    let (ox, oy) = (-12544.0f32, -6400.0f32);
    let qx = |x: f32| world_to_region_cell(x, 0.0, ox, oy).0;
    let qy = |y: f32| world_to_region_cell(0.0, y, ox, oy).1;
    assert_eq!(qx(-12544.0), 0, "S1.chain bb.xmin");
    assert_eq!(qx(12032.0), 768, "S1.chain bb.xmax");
    assert_eq!(qy(-6400.0), 0, "S1.chain bb.ymin");
    assert_eq!(qy(5888.0), 384, "S1.chain bb.ymax");
    assert_eq!(qx(12000.0), 767, "S1.chain bb.xclamp");
    assert_eq!(qy(5856.0), 383, "S1.chain bb.yclamp");
    // WS16 正名产品落注红线（geom_region 模块档+站常量）。
    let src = String::from_utf8(read_evidence(
        "crates/war3/src/world_runtime/player_trig_geom/geom_region.rs",
    ))
    .unwrap();
    for tok in [
        "浮点位域除 32（指数减 5）",
        "地图矩形左下角世界坐标",
        "引擎真实退化形，不得当浮点除法建模",
        "ST_DIV32_GATE_BLOCK",
        "ORIGIN_SLOT_X",
    ] {
        assert!(src.contains(tok), "geom_region WS16 落注缺 token：{tok}");
    }
}

/// I2：WS17 重建冲刷双宿主分派语义（站值钉＋RTTI 释放名＋param 分派
/// 常量＋宿主 census 对合——摘要 S2 行直引在 I0）。
#[test]
fn i2_ws17_flush_host_stations() {
    assert_eq!(
        FN_AGILE_DATA_DTOR, 0x6f02_e180,
        "AGILE_DATA 析构体（全量支宿主）"
    );
    assert_eq!(
        FN_SCALAR_DELETING_DTOR, 0x6f02_ec70,
        "标量删除析构器（vt 槽虚调零直接站）"
    );
    assert_eq!(
        FN_INCREMENTAL_FLUSH_SHELL, 0x6f03_0ac0,
        "增量冲刷壳（增量支宿主）"
    );
    assert_eq!(
        FN_SESSION_ORCHESTRATION_HOST, 0x6f1c_1f20,
        "会话编排体＝增量壳唯一 caller"
    );
    assert_eq!(REBUILD_PARAM_FULL, 0, "param_1=0＝全量支（析构路径）");
    assert_eq!(
        REBUILD_PARAM_INCREMENTAL, 1,
        "param_1=1＝增量支（会话编排拆除路径）"
    );
    assert_eq!(
        AGILE_DATA_DTOR_RTTI_RELEASES,
        ["s___PAVAgileAgentQuery___6fb7a8c0", "s___E_6fb7a8b4"],
        "析构体两数组 Ordinal_403 RTTI 名（WS13 重注册支对偶面）"
    );
    // 宿主调用形=WS13/WS17 两支分派直接印证（摘要 S2 token 在 I0；此处钉
    // callers 事实对）：dtor.callers=[0x6f02ec70]、shell.callers=[0x6f1c1f20]、
    // deleting-dtor.callers=[]（vt 槽虚调）。
    assert_eq!(
        REBUILD_FLUSH_CALLERS[0], FN_AGILE_DATA_DTOR,
        "callers[0]=析构体"
    );
    assert_eq!(
        REBUILD_FLUSH_CALLERS[2], FN_INCREMENTAL_FLUSH_SHELL,
        "callers[2]=增量壳"
    );
    // 源码红线：rebuild_flush 模块档含 WS17 双宿主段＋param 分派语义补全。
    let src = String::from_utf8(read_evidence(
        "crates/war3/src/world_runtime/world_sim_sub/rebuild_flush.rs",
    ))
    .unwrap();
    for tok in [
        "WS17（WSIM-EV5 R232）双宿主定谳",
        "param_1 分派语义补全",
        "AGILE_DATA vt 槽虚调进入",
    ] {
        assert!(src.contains(tok), "rebuild_flush WS17 落注缺 token：{tok}");
    }
}

/// I3：WS18 'lga+' 解析链六体登记面——站值钉＋三向 const join（blight_core
/// C-B25 体级转录单源零复制／region_detect 可通知旗同域／跨格检测站同址）
/// ＋getter 五站＋槽重排 flag 律。
#[test]
fn i3_ws18_lga_chain_stations_and_joins() {
    // 解析器同体 join（blight_core C-B25=体级转录单源；geom_region=链路登记面）。
    assert_eq!(
        LgaResolveChainStations::FN_HANDLE_RESOLVE,
        0x6f03_7350,
        "双表句柄解析器"
    );
    assert_eq!(
        HANDLE_RESOLVE_BODY.0,
        LgaResolveChainStations::FN_HANDLE_RESOLVE,
        "C-B25 体界 join"
    );
    assert_eq!(
        LgaResolveChainStations::HANDLE_TABLE_SINGLETON,
        HANDLE_TABLE_SINGLETON,
        "句柄表单例 DAT_6fbe40a8 同址 join"
    );
    // [obj+0x238] getter＋callers 恰五站（序=摘要 S3 行）。
    assert_eq!(LgaResolveChainStations::FN_SPACE_MGR_GETTER, 0x6f10_8280);
    assert_eq!(
        LgaResolveChainStations::GETTER_CALLERS,
        [
            0x6f02_f680,
            0x6f04_2790,
            0x6f04_7290,
            0x6f10_b490,
            0x6f11_c150
        ],
        "getter callers 五站"
    );
    // 跨格检测站同址 join（E-0267 §4）＋slot24 写站 join（E-0267b 七站表）。
    assert_eq!(
        FN_DETECT_STATION,
        LgaResolveChainStations::GETTER_CALLERS[4],
        "检测站同址"
    );
    assert_eq!(
        RegionWriteChainStations::FN_SLOT24_HANDLE_WRITE,
        LgaResolveChainStations::GETTER_CALLERS[1],
        "slot24 写站同址"
    );
    // 可通知旗闭环：获取侧置位↔释放侧检清；旗位=region_detect::obj_flags::
    // NOTIFIABLE 同域（产品级 const join）。
    assert_eq!(LgaResolveChainStations::FN_NOTIFY_ACQUIRE, 0x6f0f_96d0);
    assert_eq!(LgaResolveChainStations::NOTIFY_FLAG, 0x1000_0000);
    assert_eq!(
        obj_flags::NOTIFIABLE,
        LgaResolveChainStations::NOTIFY_FLAG,
        "NOTIFIABLE 同旗域 join"
    );
    // CSiRequest 模板装填（rect −1 哨兵×4/mgr/+lga 对象槽）＋槽重排体。
    assert_eq!(LgaResolveChainStations::FN_CSI_REQUEST_FILL, 0x6f0f_9680);
    assert_eq!(LgaResolveChainStations::CSI_REQUEST_RECT_SENTINEL, -1);
    assert_eq!(
        (
            LgaResolveChainStations::CSI_REQUEST_SLOT_RECT,
            LgaResolveChainStations::CSI_REQUEST_SLOT_MGR,
            LgaResolveChainStations::CSI_REQUEST_SLOT_LGA_OBJ,
        ),
        (0x1c, 0x2c, 0x30),
        "CSiRequest 槽律（+0x2c=空间 mgr＝WS16 EBX 读站来源）"
    );
    assert_eq!(LgaResolveChainStations::FN_SLOT_REBUILD, 0x6f04_7290);
    assert_eq!(
        LgaResolveChainStations::SLOT_REBUILD_CALLERS,
        [0x6f04_6870, 0x6f63_60d0],
        "槽重排体 callers 两站"
    );
    assert_eq!(
        LgaResolveChainStations::SLOT_REBUILD_ENTRY_FLAG_SLOT,
        0x34,
        "[条目+0x34]=(mask&0xffffff)|高字节|0x1000000 槽位"
    );
    assert_eq!(
        RegionWriteChainStations::CELL_FLAG_ENTER,
        0x100_0000,
        "enter 位族旗同域（槽重排尾段律）"
    );
}

/// I4：WS19 行为描述键对 setter 桩表登记面——桩字节逐位（两 `mov [ecx+K],
/// imm32`＋ret）＋键对 dword 解码恒等＋('b  >','jrp>') 字面解码＋登记位
/// 非函数（摘要 S4 行直引在 I0）。
#[test]
fn i4_ws19_behavior_desc_stub_table() {
    assert_eq!(STUB_0X6F1004C0_ADDR, 0x6f10_04c0, "桩址（非函数）");
    assert_eq!(
        BEHAVIOR_DESC_STUB_TABLE_WINDOW,
        (0x6f10_0400, 0x6f10_0600),
        "桩表窗 [0x6f100400,0x6f100600)"
    );
    assert_eq!(BEHAVIOR_DESC_STUB_COUNT, 21, "窗内 int3 分隔微桩 21 枚");
    assert_eq!(BEHAVIOR_DESC_STUB_SIZE, 15, "微桩体长 15B");
    // 桩字节＝`c7410c imm32 / c74110 imm32 / c3`（ECX=描述记录）。
    assert_eq!(STUB_0X6F1004C0_BYTES[0], 0xc7, "mov r/m32 opcode");
    assert_eq!(STUB_0X6F1004C0_BYTES[1], 0x41, "modrm=ECX 基址");
    assert_eq!(
        STUB_0X6F1004C0_BYTES[2], BEHAVIOR_DESC_KEY_SLOTS[0] as u8,
        "主键槽 +0xc"
    );
    assert_eq!(STUB_0X6F1004C0_BYTES[7], 0xc7, "第二 mov opcode");
    assert_eq!(STUB_0X6F1004C0_BYTES[8], 0x41, "modrm=ECX 基址");
    assert_eq!(
        STUB_0X6F1004C0_BYTES[9], BEHAVIOR_DESC_KEY_SLOTS[1] as u8,
        "伴键槽 +0x10"
    );
    assert_eq!(STUB_0X6F1004C0_BYTES[14], 0xc3, "ret");
    // 键对 dword LE 解码恒等（主键=池分配节点特征字同值；伴键=E-0267 §4
    // 标签白名单同族键域）。
    let primary = u32::from_le_bytes(STUB_0X6F1004C0_BYTES[3..7].try_into().unwrap());
    let secondary = u32::from_le_bytes(STUB_0X6F1004C0_BYTES[10..14].try_into().unwrap());
    assert_eq!(
        primary, TAG_KEY_PRIMARY_0X6F1004C0,
        "主键 0x3e202062('b  >')"
    );
    assert_eq!(
        secondary, TAG_KEY_SECONDARY_0X6F1004C0,
        "伴键 0x3e70726a('jrp>')"
    );
    assert_eq!(primary, 0x3e20_2062);
    assert_eq!(secondary, 0x3e70_726a);
    assert_eq!(
        std::str::from_utf8(&STUB_0X6F1004C0_BYTES[3..7]).unwrap(),
        "b  >",
        "主键字面（摘要 S4 ('b  >','jrp>')）"
    );
    assert_eq!(
        std::str::from_utf8(&STUB_0X6F1004C0_BYTES[10..14]).unwrap(),
        "jrp>",
        "伴键字面"
    );
}

/// I5：WS20 重臂族四体同构登记＋TIMER-EV4 旁证锚——四族重臂列=WS20 族表
/// 恰四体（含族4=0x6f035050）＋三 (l) 队重臂列子集 join＋纪元平移语义
/// 注记红线（值源同槽 [堆+0x48]——g8 位钉）。
#[test]
fn i5_ws20_rearm_family_isomorphic() {
    let ws20_family: [u32; 4] = [0x6f03_4f90, 0x6f03_4fd0, 0x6f03_5010, 0x6f03_5050];
    // 四族族对重臂列（行序=族1/族3/族2/族4）恰=WS20 四体集合。
    let rearm_col: Vec<u32> = TIMER_FAMILY_PAIRS.iter().map(|p| p.1).collect();
    let mut sorted = rearm_col.clone();
    sorted.sort_unstable();
    let mut expect = ws20_family;
    expect.sort_unstable();
    assert_eq!(
        sorted, expect,
        "重臂列四体=WS20 族表（ISOMORPHIC_ALL 四族推广）"
    );
    // 三 (l) 队重臂列=WS20 子集（族1(l)/族2(l)/族3(l)——h1 行 join 已锁行
    // 序，此处锁集合归属＋族4 重臂=0x6f035050 在档）。
    for lane in 0..3usize {
        assert!(
            ws20_family.contains(&WS12_LANE_BODIES[lane].3),
            "lane{lane} 重臂∈WS20 四体"
        );
    }
    assert_eq!(TIMER_FAMILY_PAIRS[3].1, 0x6f03_5050, "族4 重臂=0x6f035050");
    // 旁证锚注记红线：anchors.rs 含 WS20 同构/纪元平移语义落注。
    let src =
        String::from_utf8(read_evidence("crates/war3/src/tick_consumers/anchors.rs")).unwrap();
    for tok in [
        "WS20（WSIM-EV5 R232）重臂列四体字节级同构定谳",
        "ISOMORPHIC_ALL=True",
        "唯一 call 同指 FUN_6f0528b0（软减）同位点",
        "旧绝对域 due 整体减值源（300.0f）平移进新纪元域",
        "旁证锚升级",
    ] {
        assert!(src.contains(tok), "anchors WS20 落注缺 token：{tok}");
    }
}

// ── J 节：WSIM-EV6（R234）WS21–WS24 消费验收（WSIM-W4 纯消费写码窗
//    R236，2026-12-11；权威面=e0231.md 增补 WS21–WS24；摘要=
//    evidence/summaries/e0231-ev6-static.txt 205/205 双跑同哈希；预期值
//    机械解析摘要/详情档/探针——期望不经产品代码；零 REA job、零 War3.exe
//    启动/attach、零运行期探针、零视觉判读） ──

use war3::math::softfloat::{soft_add, soft_sub};
use war3::world_runtime::player_trig_geom::geom_region::ProvCompReaderDomains;
use war3::world_runtime::world_sim_sub::async_idle::{
    DIV32_INLINE_FAMILY_PAGE1, FN_EPOCH_READBACK, FN_QUEUE_SOFT_ADD, FN_REARM_F2,
    REARM_SRC_048_DIRECT_PIN_NOT_RELEASED, SOFTSUB_CENSUS_MAX, SOFTSUB_CENSUS_MIN,
    SOFTSUB_CENSUS_STATIONS, SOFTSUB_PUMP_STATION, SOFTSUB_ZERO_SHORTCUT_SUB_ZERO_BITS,
};
use war3::world_runtime::world_sim_sub::dispatch48::{
    BEHAVIOR_DESC_STUB_COUNT_FULL, BEHAVIOR_DESC_STUB_TABLE_WINDOW_FULL, STUB_0X6F100600_KEYS,
    STUB_0X6F100610_KEYS, STUB_0X6F100620_KEYS, STUB_SAME_KEY_ADDRS, STUB_SAME_KEY_TAG_TAIL,
    STUB_TABLE_PAD_ROW, STUB_TABLE_PAD_WINDOW, UNLINK_BODY_FIRST, UNLINK_BODY_HEAD,
    UNLINK_BODY_LAST, UNLINK_BODY_SIZE, UNLINK_BODY_TAIL, UNLINK_FAMILY_COUNT,
    UNLINK_FAMILY_STRIDE, UNLINK_FAMILY_WINDOW_START, UNLINK_PARTIAL_HEAD,
};
use war3::world_runtime::world_sim_sub::region_pool::{
    slot_capacity_align, slot_capacity_po2_floor, CONTAINER_SIZE_COPY_SLOTS,
    DEFAULT_FEATURE_PRIMARY, DEFAULT_FEATURE_SECONDARY, FN_POOL_ALLOC_NEW, FN_POOL_CONTEXT,
    FN_POOL_LINK, FN_POOL_POP, FN_PROXY_ANCHOR_SYNC, FN_PROXY_POS_RESET, FN_REGION_POOL_TAKE,
    FN_REGION_QUERY_ENTRY, FN_REQUEST_MGR_RESOLVE, FN_SLOT_CONTAINER_INIT, FN_SLOT_REBUILD_JOIN,
    FN_WIDGET_POS_HOST, FN_WIDGET_POS_READ, FN_WIDGET_QUERY_CALLBACK, IPSE_MGR_SINGLETON,
    POOL_OBJECT_FEATURE_SLOTS, POOL_OBJECT_RTTI, POOL_OBJECT_ZERO_SLOTS, POOL_SLOT_OFFSET,
    POOL_TAKE_ABI_STATIONS, PROXY_DESC_BIT31_CLEAR, PROXY_DESC_BIT31_SET,
    PROXY_DESC_BIT31_STATIONS, PROXY_DESC_SLOT_20, PROXY_DESC_SLOT_24, PROXY_DESC_SLOT_28,
    PROXY_RESET_PROV88_STATIONS, PROXY_RESET_REQUEST_SLOTS, PROXY_RESET_REQUEST_STATIONS,
    PROXY_RESET_TAIL_STATION, PROXY_SECOND_ENTRY_FLAG, PROXY_SECOND_ENTRY_FLAG_STATION,
    SLOT_ARRAY_ELEMENT_RTTI, WIDGET_ALLOC_LINE, WIDGET_LAZY_GUARD_SLOT, WIDGET_POS_SENTINEL,
    WIDGET_REBUILD_BRANCH_OFFSET, WIDGET_SLOTS_LAZY_3, WIDGET_SLOTS_REBUILD_3,
    WIDGET_SLOTS_REBUILD_4, WIDGET_SOFTSUB_STATIONS, WIDGET_SOFTSUB_STATION_P4, WIDGET_SOURCE_FILE,
};

const SHA_SUMMARY_EV6: &str = "592402b748abff65500ecfa650d49558fa9b7937b5ea0228c4fb475919bdf31d";
const SHA_PROBE_EV6: &str = "6ee9958f0c6cc7e4f7561c9b091ad74d58df7038741c5e5f183ed600532e5979";
const SUMMARY_PATH_EV6: &str = "evidence/summaries/e0231-ev6-static.txt";

fn ev6_text() -> String {
    let bytes = read_evidence(SUMMARY_PATH_EV6);
    assert_eq!(sha256_lf_hex(&bytes), SHA_SUMMARY_EV6, "WSIM-EV6 摘要钉值");
    String::from_utf8(bytes).unwrap()
}

/// J0：WSIM-EV6 摘要/探针双钉值＋权威 token（机械解析面——摘要关键行逐
/// token 直引＋e0231.md WS21–WS24 节题与定谳行）。
#[test]
fn j0_wsim_ev6_summary_pins_and_tokens() {
    assert_eq!(
        sha256_lf_hex(&read_evidence("evidence/parsers/probe_e0231ev6_static.py")),
        SHA_PROBE_EV6,
        "探针钉值"
    );
    let text = ev6_text();
    for tok in [
        "# WSIM-EV6 静态复核摘要（对局台账 R234；e0231 WS21–WS24）",
        "# Game.dll sha256=e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
        "==== S1 WS21 六体转录（池/扩容对/双宿主/CWidget/CPoPos 复位） ====",
        "[PASS] S1.bodies_resolved — 6/6 ok",
        "[PASS] S1.6f0f8610.abi_ecx_out",
        "[PASS] S1.6f0f8610.abi_edx_ctx",
        "[PASS] S1.6f046aa0.pc:return 0x40;",
        "[PASS] S1.6f046870.pc:uVar2 = (uVar1 - param_3 % uVar1) ",
        "[PASS] S1.6f046870.pc:if (param_5 == 0) {",
        "[PASS] S1.6f6360d0.pc:Ordinal_401(0x18,\"CWidget.cpp\",0x215",
        "[PASS] S1.6f6360d0.pc:FUN_6f0528b0(DAT_6fbb82bc + 0x6c);",
        "[PASS] S1.6f6360d0.pc:FUN_6f02f3f0(0,0,FUN_6f636960,&local",
        "[PASS] S1.6f10b490.asm:0x6f10b4f7",
        "[PASS] S1.6f10b490.asm:0x6f10b551",
        "[PASS] S1.6f10b490.asm:0x6f10b55a",
        "==== S2 WS22 桩表续表 [0x6f100600,0x6f100a00) ====",
        "[PASS] S2.stub@6f100600 — k1=5e706d61 k2=5e706d61 b'amp^'",
        "[PASS] S2.stub@6f100610 — k1=5e61676e k2=5e61676e b'nga^'",
        "[PASS] S2.stub@6f100620 — k1=5e616466 k2=5e616466 b'fda^'",
        "[PASS] S2.pad_6f100630..70 — 4×(c20400+13cc) 填充行（形态未定名）",
        "[PASS] S2.unlink@6f100670 — 56578bf1e8e7ec00008b…8b47148901ff4f18894f145f5ec3",
        "[PASS] S2.unlink_family_14 — 0x40 步进同构 63B 体×14（0x6f100670..0x6f1009b0）",
        "[PASS] S2.unlink_partial_0x6f1009f0 — 第 15 体截窗头",
        "==== S3 WS23 软减双体＋callers 普查＋div32 内联族普查 ====",
        "[PASS] S3.6f0528b0:uVar2 = *param_1 ^ 0x80000000;",
        "[PASS] S3.6f0528b0.zero_a_arm — a 零域→−b 直取",
        "[PASS] S3.softsub_census_1358 — min 0x6f02e6de max 0x6f8abae0",
        "[PASS] S3.census:0x6f02ef61",
        "[PASS] S3.census:0x6f6363cf",
        "[PASS] S3.div32_page100 — add eax,0xfd800000 首页 100 站未穷尽＝普遍内联族",
        "==== S4 WS24 prov/comp 选域链 readers 全景 ====",
        "[PASS] S4.callers_6f108da0_9 — 0x6f108de0 0x6f108e10 0x6f108e40 0x6f109e40 0x6f109ef0 0x6f10a480 0x6f10a830 0x6f11eb30 0x6f11f280",
        "[PASS] S4.callers_6f108e40_1 — 0x6f10d7e0",
        "[PASS] S4.callers_6f10d7e0_3 — 0x6f10cb20 0x6f10d6a0 0x6f10ea90",
        "[PASS] S4.callers_6f1064a0_8 — 0x6f1064c0 0x6f1064f0 0x6f106520 0x6f11df40 0x6f11dfc0 0x6f11e260 0x6f11fba0 0x6f120130",
        "[PASS] S4.domain_disjoint — prov lane 域读者与 comp 队列域读者集合互斥",
        "[PASS] S4.6f1064a0.same_shape_as_6f108da0 — test [arg+0x14] bit31→lea 二选一＝FUN_6f108da0(e0250e 9条) 同位形",
        "[PASS] S5.6f0f8fe0:puVar1[4] = 0x5e706d61;",
        "[PASS] S5.6f0f8fe0:puVar1[5] = 0x5e706d72;",
        "[PASS] S5.6f0f92c0.pool_ctx — 池上下文=CIpse mgr+0x5d8",
        "==== 总计 205 PASS / 0 FAIL ====",
    ] {
        assert!(text.contains(tok), "WSIM-EV6 摘要缺 token：{tok}");
    }
    let md = String::from_utf8(read_evidence("docs/evidence/e0231.md")).unwrap();
    for tok in [
        "### WS21／沿留六体转录（沿留①闭合）",
        "### WS22／桩表续表收口（沿留②闭合）",
        "### WS23／软减体级＋普查与沿留取舍（沿留③闭合——按可静态性取舍）",
        "### WS24／④链 readers 全景核（R232 消费注记十「同位形异对象」readers 级闭合）",
        "**FUN_6f0f8610＝池取原语全形**（ret 0x4；ABI＝ECX 出参槽/EDX 上下文透传/栈 [EBP+8] 臂门",
        "FUN_6f10b490＝CPoPos vt+0x0c 复位体（代理 init）asm 级",
        "**[+0x24]=bit31?0xfffffffe:0xffffffff**（TEST [prov+0x14] bit31→CMOVNZ，站 0x6f10b4f7/0x6f10b504）",
        "**仅第二条目 `[条目+0x34]|=0x1000000`（enter 位族旗，站 0x6f10b55a）**",
        "0x6f100600=('amp^','amp^') 0x5e706d61²",
        "0x6f100610=('nga^','nga^') 0x5e61676e²",
        "0x6f100620=('fda^','fda^') 0x5e616466²",
        "'nga^'/'fda^' 无分派臂（纯描述桩＝普查面差异登记）",
        "62B 同构体（头 56578bf1e8＋e8<rel32 助手>＋尾 8b47148901ff4f18894f145f5ec3 字节钉",
        "**同算法族两独立体**",
        "sub＝a 零域→`−b 直取`（0−0=−0 位型 0x80000000＝TIMER-EV3 emu 在档对合）",
        "**软减 callers 全普查＝1358 站**（0x6f02e6de..0x6f8abae0",
        "**0x6f100670 起＝列表 unlink 成员函数族**：0x40 步进×14 全体（0x6f100670..0x6f1009b0）",
        "FUN_6f108da0 恰 **9 站全 prov lane 域**",
        "**comp 域镜像恰 8 站全 comp 队列域**",
        "两 caller 集合互斥（9∩8=∅）——「同位形异对象」域分界在 readers 级闭合",
        "FUN_6f10d7e0 callers 恰三（0x6f10cb20/0x6f10d6a0/0x6f10ea90）＝e0250 L481 调用站",
    ] {
        assert!(md.contains(tok), "e0231 详情档缺 token：{tok}");
    }
}

/// J1：WS21 六体消费——池取原语登记面（ABI/站序/池上下文/默认特征字/工厂
/// 臂闭环 join）＋扩容对建模独立算术对拍＋容器初始化/CWidget 宿主/CPoPos
/// 复位站序钉（期望值=摘要 S1/S5 token 机械引＋测试内独立算术，不经产品
/// 代码）。
#[test]
fn j1_ws21_pool_grow_container_widget_proxy() {
    // 池取原语：ABI 站序五站＋池上下文=CIpse mgr+0x5d8。
    assert_eq!(FN_REGION_POOL_TAKE, 0x6f0f_8610, "S1 池取原语");
    assert_eq!(
        POOL_TAKE_ABI_STATIONS,
        [
            0x6f0f_8619,
            0x6f0f_861d,
            0x6f0f_8624,
            0x6f0f_8636,
            0x6f0f_863c
        ],
        "S1.6f0f8610.asm 五站"
    );
    assert_eq!(FN_POOL_CONTEXT, 0x6f0f_92c0, "池上下文 getter");
    assert_eq!(IPSE_MGR_SINGLETON, 0x6fbc_5fb0, "S5.pool_ctx DAT_6fbc5fb0");
    assert_eq!(POOL_SLOT_OFFSET, 0x5d8, "池挂 CIpse mgr+0x5d8");
    assert_eq!(FN_POOL_POP, 0x6f0f_8fe0, "S5 弹出体");
    assert_eq!(FN_POOL_ALLOC_NEW, 0x6f04_d150, "S5 新建（RTTI/−2 形）");
    assert_eq!(
        POOL_OBJECT_RTTI, "s___AVCPmRegion_NIpse___6fb7e7f0",
        "S5 RTTI token"
    );
    assert_eq!(FN_POOL_LINK, 0x6f0f_8930, "S5 挂链（体未开＝沿留登记站）");
    // 默认特征字（S5 puVar1[4]/[5] 双写）＋零清槽。
    assert_eq!(DEFAULT_FEATURE_PRIMARY, 0x5e70_6d61, "'amp^'");
    assert_eq!(DEFAULT_FEATURE_SECONDARY, 0x5e70_6d72, "'rmp^'");
    assert_eq!(POOL_OBJECT_FEATURE_SLOTS, [0x10, 0x14], "特征字槽对");
    assert_eq!(POOL_OBJECT_ZERO_SLOTS, [0x8, 0xc], "S5 obj+0x8/+0xc=0");
    // 工厂双键对臂闭环（E-0250G 站 0x6f10210c call 池取——命中即引）。
    assert_eq!(
        war3::world_runtime::world_sim_sub::region_pool::FACTORY_DUAL_KEY_SITE,
        0x6f102_10c,
        "E-0250G 工厂臂站"
    );
    // 扩容对建模：独立算术对拍（期望不经产品代码——测试内朴素实现）。
    let naive_floor = |n: u32| -> u32 {
        if n == 0 {
            return 1;
        }
        if n > 63 {
            return 64;
        }
        let mut p = 1;
        while p * 2 <= n {
            p *= 2;
        }
        p
    };
    for n in [
        0u32, 1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65, 100, 4096,
    ] {
        let f = naive_floor(n);
        assert_eq!(slot_capacity_po2_floor(n), f, "FUN_6f046aa0 n={n}");
        let expect = if n <= 1 {
            n
        } else if n % f == 0 {
            n
        } else {
            n + (f - n % f)
        };
        assert_eq!(slot_capacity_align(n), expect, "FUN_6f046870 补差 n={n}");
    }
    assert_eq!(slot_capacity_po2_floor(63), 32, "剥最低位锚");
    assert_eq!(slot_capacity_po2_floor(64), 64, "伪码 0x3f<→0x40 锚");
    assert_eq!(slot_capacity_align(5), 8, "floor 4 补差锚");
    assert_eq!(slot_capacity_align(63), 64, "floor 32 补差 1→64 锚");
    assert_eq!(slot_capacity_align(4), 4, "整除不补差锚");
    // 容器初始化体：尺寸对拷槽＋param_5==0 门补挂（WS18 槽重排体 join）。
    assert_eq!(FN_SLOT_CONTAINER_INIT, 0x6f04_6870, "S1 容器初始化体");
    assert_eq!(CONTAINER_SIZE_COPY_SLOTS, [0x10, 0x14], "in_ECX[4]/[5]");
    assert_eq!(FN_SLOT_REBUILD_JOIN, 0x6f04_7290, "param_5==0 门补挂目标");
    assert_eq!(
        LgaResolveChainStations::FN_SLOT_REBUILD,
        FN_SLOT_REBUILD_JOIN,
        "WS18 const join 同址"
    );
    assert_eq!(
        SLOT_ARRAY_ELEMENT_RTTI, "s__PAVCPmRegion_NIpse___6fb7b008",
        "槽表元素 RTTI"
    );
    // CWidget 位置/区域宿主（S1 6f6360d0 token 组）。
    assert_eq!(FN_WIDGET_POS_HOST, 0x6f63_60d0, "S1 CWidget 宿主");
    assert_eq!(WIDGET_SOURCE_FILE, "CWidget.cpp", "分配串 token");
    assert_eq!(WIDGET_ALLOC_LINE, 0x215, "Ordinal_401 行号");
    assert_eq!(WIDGET_LAZY_GUARD_SLOT, 0xd, "in_ECX[0xd]==0 门");
    assert_eq!(WIDGET_SLOTS_LAZY_3, [0xc2, 0x10, 0xc], "懒建槽参 3 形");
    assert_eq!(WIDGET_SLOTS_REBUILD_3, [0xc2, 0x10, 8], "重排槽参 3 形");
    assert_eq!(WIDGET_SLOTS_REBUILD_4, [0xc2, 0x10, 8, 4], "重排槽参 4 形");
    assert_eq!(WIDGET_REBUILD_BRANCH_OFFSET, 100, "[iVar5+100]&1 分支");
    assert_eq!(WIDGET_POS_SENTINEL, -99999.0, "+0x1c 哨兵门");
    assert_eq!(FN_WIDGET_POS_READ, 0x6f03_b720, "现位读");
    assert_eq!(
        WIDGET_SOFTSUB_STATIONS,
        [0x6f63_6396, 0x6f63_63cf],
        "WS16 位门第二实例 trunc 站对"
    );
    assert_eq!(WIDGET_SOFTSUB_STATION_P4, 0x6f63_619d, "param_4 臂软减站");
    assert_eq!(FN_WIDGET_QUERY_CALLBACK, 0x6f63_6960, "查询回调");
    assert_eq!(
        FN_REGION_QUERY_ENTRY, 0x6f02_f3f0,
        "E-0267 域第二查询面入口"
    );
    // CPoPos vt+0x0c 复位体（S1 6f10b490 asm 站组＋描述符 bit31 域）。
    assert_eq!(FN_PROXY_POS_RESET, 0x6f10_b490, "S1 复位体");
    assert_eq!(
        FN_PROXY_ANCHOR_SYNC, 0x6f10_d6a0,
        "锚同步前置（0x6f10d7e0 三 caller 之一）"
    );
    assert_eq!(
        PROXY_RESET_PROV88_STATIONS,
        [0x6f10_b4ce, 0x6f10_b4dd],
        "[prov+0x88] 站对"
    );
    assert_eq!(
        FN_REQUEST_MGR_RESOLVE, 0x6f10_8190,
        "ECX=DAT_6fbc5fb0 请求管理器解析"
    );
    assert_eq!(
        PROXY_DESC_BIT31_STATIONS,
        [0x6f10_b4f7, 0x6f10_b504],
        "TEST [prov+0x14] bit31→CMOVNZ 站对"
    );
    assert_eq!(PROXY_DESC_BIT31_SET, 0xffff_fffe, "bit31 置支");
    assert_eq!(PROXY_DESC_BIT31_CLEAR, 0xffff_ffff, "bit31 清支");
    assert_eq!(
        (PROXY_DESC_SLOT_20, PROXY_DESC_SLOT_24, PROXY_DESC_SLOT_28),
        (0x20, 0x24, 0x28),
        "描述符 slot map"
    );
    assert_eq!(PROXY_RESET_REQUEST_SLOTS, [0x94, 0x98], "双请求面槽对");
    assert_eq!(
        PROXY_RESET_REQUEST_STATIONS,
        [0x6f10_b535, 0x6f10_b551],
        "双请求写站对"
    );
    assert_eq!(
        PROXY_SECOND_ENTRY_FLAG, 0x100_0000,
        "仅第二条目 enter 位族旗"
    );
    assert_eq!(PROXY_SECOND_ENTRY_FLAG_STATION, 0x6f10_b55a, "旗站");
    assert_eq!(PROXY_RESET_TAIL_STATION, 0x6f10_b56a, "ret 4 前末站");
    // WS18 五站 join：getter callers 含复位体（体已开对合）＋enter 旗同旗域。
    assert!(
        LgaResolveChainStations::GETTER_CALLERS.contains(&FN_PROXY_POS_RESET),
        "WS18 GETTER_CALLERS 五站含 FUN_6f10b490"
    );
    assert_eq!(
        RegionWriteChainStations::CELL_FLAG_ENTER,
        PROXY_SECOND_ENTRY_FLAG,
        "enter 位族旗同旗域 join"
    );
}

/// J2：WS22 桩表续表收口——全域 24 枚＋三同键双写桩＋填充行＋unlink 族钉
/// （期望值=摘要 S2 逐行机械引；62B=详情档/探针断言——摘要描述行「63B」
/// ＝探针消息串残留，本测双面同钉存证）。
#[test]
fn j2_ws22_stub_table_closure_and_unlink_family() {
    assert_eq!(
        BEHAVIOR_DESC_STUB_TABLE_WINDOW_FULL,
        (0x6f10_0400, 0x6f10_0630),
        "S2 桩表全域窗收口"
    );
    assert_eq!(BEHAVIOR_DESC_STUB_COUNT_FULL, 24, "窗一 21＋续窗 3");
    assert_eq!(
        STUB_SAME_KEY_ADDRS,
        [0x6f10_0600, 0x6f10_0610, 0x6f10_0620],
        "同键双写桩三枚"
    );
    assert_eq!(
        STUB_0X6F100600_KEYS,
        (0x5e70_6d61, 0x5e70_6d61),
        "('amp^')²"
    );
    assert_eq!(
        STUB_0X6F100610_KEYS,
        (0x5e61_676e, 0x5e61_676e),
        "('nga^')²"
    );
    assert_eq!(
        STUB_0X6F100620_KEYS,
        (0x5e61_6466, 0x5e61_6466),
        "('fda^')²"
    );
    assert_eq!(STUB_SAME_KEY_TAG_TAIL, 0x5e, "'^'(0x5e) 尾主键族");
    // 两池键族分立：续窗主键＝区域条目池默认特征字（region_pool join），
    // ≠ WS19 comp 节点池键对（'b  >'/'jrp>'）。
    assert_eq!(
        STUB_0X6F100600_KEYS.0, DEFAULT_FEATURE_PRIMARY,
        "'amp^' 与池默认特征字同 dword"
    );
    assert_ne!(
        STUB_0X6F100600_KEYS.0, TAG_KEY_PRIMARY_0X6F1004C0,
        "两池键族分立（WS21 定谳）"
    );
    // 表后填充行（形态未定名＝登记不造）。
    assert_eq!(STUB_TABLE_PAD_WINDOW, (0x6f10_0630, 0x6f10_0670), "填充窗");
    assert_eq!(
        &STUB_TABLE_PAD_ROW[0..4],
        &[0xc2, 0x04, 0x00, 0xcc],
        "c20400cc 行头"
    );
    assert!(
        STUB_TABLE_PAD_ROW[4..].iter().all(|&b| b == 0xcc),
        "12cc 尾"
    );
    // unlink 族（0x40 步进×14；头/尾字节钉；62B=探针断言）。
    assert_eq!(UNLINK_FAMILY_WINDOW_START, 0x6f10_0670, "族窗起点");
    assert_eq!(UNLINK_FAMILY_STRIDE, 0x40, "步进");
    assert_eq!(UNLINK_FAMILY_COUNT, 14, "全体数");
    assert_eq!(UNLINK_BODY_FIRST, 0x6f10_0670, "首体");
    assert_eq!(UNLINK_BODY_LAST, 0x6f10_09b0, "第 14 体");
    assert_eq!(
        (UNLINK_BODY_LAST - UNLINK_BODY_FIRST) / UNLINK_FAMILY_STRIDE,
        (UNLINK_FAMILY_COUNT - 1) as u32,
        "首末体距＝13 步"
    );
    assert_eq!(UNLINK_PARTIAL_HEAD, 0x6f10_09f0, "第 15 体截窗头");
    assert_eq!(UNLINK_BODY_HEAD, [0x56, 0x57, 0x8b, 0xf1, 0xe8], "体头钉");
    assert_eq!(
        UNLINK_BODY_TAIL,
        [0x8b, 0x47, 0x14, 0x89, 0x01, 0xff, 0x4f, 0x18, 0x89, 0x4f, 0x14, 0x5f, 0x5e, 0xc3],
        "体尾钉"
    );
    assert_eq!(
        UNLINK_BODY_SIZE, 62,
        "体长=62B（详情档/探针断言 tail@+0x30..+0x3E）"
    );
    // 摘要描述行残留存证（非断言值——消息串「63B」＝勘误候选登记）。
    let text = ev6_text();
    assert!(
        text.contains("[PASS] S2.unlink_family_14 — 0x40 步进同构 63B 体×14"),
        "摘要描述行 63B 残留在钉（62B 为准——勘误候选）"
    );
}

/// J3：WS23 软减双体级＋普查＋取舍——产品单源零捷径位型对拍（期望=WS23
/// 定谳＋TIMER-EV3 emu 在档对合）＋census/泵站/div32 面外登记钉＋重臂族
/// FUN_6f036530 取舍对齐。
#[test]
fn j3_ws23_softsub_body_level_and_tradeoffs() {
    assert_eq!(SOFTSUB_CENSUS_STATIONS, 1358, "S3 callers 全普查站数");
    assert_eq!(SOFTSUB_CENSUS_MIN, 0x6f02_e6de, "普查 min");
    assert_eq!(SOFTSUB_CENSUS_MAX, 0x6f8a_bae0, "普查 max");
    assert_eq!(SOFTSUB_PUMP_STATION, 0x6f02_ef61, "泵/GameTick 域站在册");
    assert!(
        SOFTSUB_CENSUS_MIN <= SOFTSUB_PUMP_STATION && SOFTSUB_PUMP_STATION <= SOFTSUB_CENSUS_MAX,
        "泵站落在普查域内"
    );
    // 软减零捷径不对称（引擎退化域）——产品单源 soft_sub/addsub 零域臂位型：
    // sub a 零域→−b 直取＝0−0=−0（位型 0x80000000，TIMER-EV3 emu 对合）；
    // add a 零域→b＝0+0=+0。
    assert_eq!(
        SOFTSUB_ZERO_SHORTCUT_SUB_ZERO_BITS, 0x8000_0000,
        "0−0=−0 位型钉"
    );
    assert_eq!(
        soft_sub(0.0, 0.0).to_bits(),
        0x8000_0000,
        "引擎 sub 0−0=−0 位型"
    );
    assert_eq!(soft_add(0.0, 0.0).to_bits(), 0, "引擎 add 0+0=+0 位型");
    assert_eq!(
        soft_sub(0.0, 5.0).to_bits(),
        (-5.0f32).to_bits(),
        "sub a 零域→−b 直取"
    );
    assert_eq!(
        soft_sub(5.0, 0.0).to_bits(),
        5.0f32.to_bits(),
        "sub b 零域→a"
    );
    assert_eq!(
        soft_add(0.0, 5.0).to_bits(),
        5.0f32.to_bits(),
        "add a 零域→b"
    );
    assert_eq!(
        soft_add(5.0, 0.0).to_bits(),
        5.0f32.to_bits(),
        "add b 零域→a"
    );
    // 泵域读回/软加站＝两独立体（WS23 体级闭合——非字面共享体）。
    assert_eq!(FN_EPOCH_READBACK, 0x6f05_28b0, "软减体");
    assert_eq!(
        FN_QUEUE_SOFT_ADD, 0x6f05_29d0,
        "软加体（同算法族第二独立体）"
    );
    // div32 普遍内联形（首页 100 站未穷尽＝面外登记）。
    assert_eq!(DIV32_INLINE_FAMILY_PAGE1, 100, "S3.div32_page100");
    // 重臂族取舍：FUN_6f036530（族2 重插臂）在 WS12 lane 表；[队+0x48] 直钉
    // 不放（写站归 CIpse 构造域＝登记沿留红线）。
    assert_eq!(FN_REARM_F2, 0x6f03_6530, "族2 重插臂（事实W 对合）");
    assert_eq!(
        WS12_LANE_BODIES[1].3, 0x6f03_5010,
        "族2(l) 重臂列（WS20 join）"
    );
    assert!(
        REARM_SRC_048_DIRECT_PIN_NOT_RELEASED.contains("withheld"),
        "[队+0x48] 直钉不放红线（写站归 CIpse 构造域）"
    );
}

/// J4：WS24 readers 全景——prov 9 站/comp 8 站逐站序＋域封闭机械复数＋镜像
/// 对＋锚同步宿主 callers 恰三＋队槽 const join（族2/族3＝rebuild_flush
/// 两趟对）（期望值=摘要 S4 逐行机械引）。
#[test]
fn j4_ws24_readers_panorama_domain_closure() {
    assert_eq!(
        ProvCompReaderDomains::PROV_LANE_READERS,
        [
            0x6f10_8de0,
            0x6f10_8e10,
            0x6f10_8e40,
            0x6f10_9e40,
            0x6f10_9ef0,
            0x6f10_a480,
            0x6f10_a830,
            0x6f11_eb30,
            0x6f11_f280,
        ],
        "S4.callers_6f108da0_9 逐站序"
    );
    assert_eq!(
        ProvCompReaderDomains::COMP_QUEUE_READERS,
        [
            0x6f10_64c0,
            0x6f10_64f0,
            0x6f10_6520,
            0x6f11_df40,
            0x6f11_e260,
            0x6f11_dfc0,
            0x6f11_fba0,
            0x6f12_0130,
        ],
        "S4.callers_6f1064a0_8 逐站序"
    );
    assert_eq!(
        ProvCompReaderDomains::FN_PROV_LANE_SELECTOR,
        0x6f10_8da0,
        "prov 选域原语（e0250e 9 条在档）"
    );
    assert_eq!(
        ProvCompReaderDomains::FN_COMP_QUEUE_SELECTOR,
        0x6f10_64a0,
        "comp 选队原语（体级第三重同位形）"
    );
    // 域封闭：测试内独立集合交复数（不经产品谓词）。
    let prov = ProvCompReaderDomains::PROV_LANE_READERS;
    let comp = ProvCompReaderDomains::COMP_QUEUE_READERS;
    let intersect: Vec<u32> = prov.iter().filter(|p| comp.contains(p)).copied().collect();
    assert!(intersect.is_empty(), "9∩8=∅ 机械复数（交集={intersect:?}）");
    assert!(ProvCompReaderDomains::domains_disjoint(), "产品谓词同判");
    // 锚同步宿主：callers 恰三＋0x6f10d6a0=复位体锚同步前置 join。
    assert_eq!(
        ProvCompReaderDomains::FN_ANCHOR_SYNC,
        0x6f10_d7e0,
        "锚同步宿主"
    );
    assert_eq!(
        ProvCompReaderDomains::ANCHOR_SYNC_CALLERS,
        [0x6f10_cb20, 0x6f10_d6a0, 0x6f10_ea90],
        "S4.callers_6f10d7e0_3"
    );
    assert_eq!(
        ProvCompReaderDomains::ANCHOR_SYNC_PROXY_RESET_CALLER,
        FN_PROXY_ANCHOR_SYNC,
        "0x6f10d6a0=WS21 复位体锚同步前置 const join"
    );
    // 快照出参唯一 caller=锚同步宿主（prov readers[2]=0x6f108e40）。
    assert_eq!(
        prov[2], 0x6f10_8e40,
        "快照出参（唯一 caller=0x6f10d7e0 在档坐实）"
    );
    // 五对镜像：四显式对＋出参形面（证据按形登记）。
    assert_eq!(
        ProvCompReaderDomains::mirror_pairs(),
        [
            (0x6f10_8de0, 0x6f10_64c0),
            (0x6f10_8e40, 0x6f10_64f0),
            (0x6f10_9e40, 0x6f11_df40),
            (0x6f10_a480, 0x6f11_e260),
        ],
        "四对显式镜像（定谳行地址序）"
    );
    assert_eq!(
        ProvCompReaderDomains::SNAPSHOT_OUTPARAM_FACE,
        (0x6f10_6520, 0x6f10_8e40),
        "第五对=出参形面（未钉逐站伙伴＝不造）"
    );
    // 插入原语对/撤销旗/钳 eps/快照喂入槽（两域同形钉）。
    assert_eq!(
        ProvCompReaderDomains::INSERT_PRIMITIVES,
        (0x6f10_aa60, 0x6f11_e410),
        "插入原语对（同构）"
    );
    assert_eq!(ProvCompReaderDomains::UNDO_FLAG, 0x1_0000, "撤销旗两侧一致");
    assert_eq!(
        ProvCompReaderDomains::QUEUE_EPS_CELL,
        0x6fb5_9394,
        "钳 eps cell"
    );
    assert_eq!(
        ProvCompReaderDomains::COMP_SNAPSHOT_FEED_SLOTS,
        [0x40, 0x44],
        "快照喂入槽对"
    );
    // 队槽 const join：prov lane 域=族2 主/伴队（0x14/0x68）、comp 队列域=
    // 族3 主/伴队（0xbc/0x110）＝rebuild_flush 两趟对槽位行。
    assert_eq!(
        REBUILD_FLUSH_PASSES[0].2, 0x14,
        "族2 主队槽（prov lane 域时钟头）"
    );
    assert_eq!(REBUILD_FLUSH_PASSES[1].2, 0x68, "族2(l) 槽（prov lane 域）");
    assert_eq!(
        REBUILD_FLUSH_PASSES[2].2, 0xbc,
        "族3 主队槽（comp 队列域请求队列）"
    );
    assert_eq!(REBUILD_FLUSH_PASSES[3].2, 0x110, "族3(l) 槽（comp 队列域）");
}
