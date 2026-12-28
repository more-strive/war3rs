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

use war3::script_runtime::compiler as compiler226;

use war3::script_runtime::boot::CompiledProgram;
use war3::script_runtime::compiler::{compile_unit, CompileOptions, SourceFile};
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
    FN_POOL_POP, FN_PROXY_ANCHOR_SYNC, FN_PROXY_POS_RESET, FN_REGION_POOL_TAKE,
    FN_REGION_QUERY_ENTRY, FN_SLOT_CONTAINER_INIT, FN_SLOT_REBUILD_JOIN, FN_WIDGET_POS_HOST,
    FN_WIDGET_POS_READ, FN_WIDGET_QUERY_CALLBACK, IPSE_MGR_SINGLETON, POOL_OBJECT_FEATURE_SLOTS,
    POOL_OBJECT_RTTI, POOL_OBJECT_ZERO_SLOTS, POOL_SLOT_OFFSET, POOL_TAKE_ABI_STATIONS,
    PROXY_DESC_BIT31_CLEAR, PROXY_DESC_BIT31_SET, PROXY_DESC_BIT31_STATIONS, PROXY_DESC_SLOT_20,
    PROXY_DESC_SLOT_24, PROXY_DESC_SLOT_28, PROXY_RESET_MGR234_GETTER, PROXY_RESET_PROV88_STATIONS,
    PROXY_RESET_REQUEST_SLOTS, PROXY_RESET_REQUEST_STATIONS, PROXY_RESET_TAIL_STATION,
    PROXY_SECOND_ENTRY_FLAG, PROXY_SECOND_ENTRY_FLAG_STATION, SLOT_ARRAY_ELEMENT_RTTI,
    WIDGET_ALLOC_LINE, WIDGET_LAZY_GUARD_SLOT, WIDGET_POS_SENTINEL, WIDGET_REBUILD_BRANCH_OFFSET,
    WIDGET_SLOTS_LAZY_3, WIDGET_SLOTS_REBUILD_3, WIDGET_SLOTS_REBUILD_4, WIDGET_SOFTSUB_STATIONS,
    WIDGET_SOFTSUB_STATION_P4, WIDGET_SOURCE_FILE,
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
    // 池内层构造体（R236 旧记「挂链」）＝WS25 正名，落 K 节 k1
    // （`region_pool_inner::FN_POOL_OBJECT_CTOR`）。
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
        PROXY_RESET_MGR234_GETTER, 0x6f10_8190,
        "ECX=DAT_6fbc5fb0 调 FUN_6f108190＝[CIpse+0x234] getter（WS25 正名，K 节 k3）"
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

// ── K 节：WSIM-EV7（R237）WS25 消费验收（WSIM-W5 纯消费写码窗 R238，
//    2026-12-11；权威面=e0231.md 增补 WS25＋对账定谳节；摘要=
//    evidence/summaries/e0231-ev7-static.txt 90/90 双跑同哈希；raw 四件
//    sha256 钉值——vftable/工厂臂字节小端机械解码、asm 行逐站 token、
//    列表型 normalized_result（callers/xrefs）全解——期望不经产品代码；另含
//    geom_region max+1 站 i32::MAX 格界裁决的类分割穷举（k6）与 R236 两常量
//    正名同步（j1 同批改）；零 REA job、零 War3.exe 启动/attach、零运行期
//    探针、零视觉判读） ──

use war3::world_runtime::terrain_widget::trunc_from_bits;
use war3::world_runtime::world_sim_sub::region_pool::{
    FACTORY_DUAL_KEY_SITE, POOL_FREELIST_SLOT, POOL_INUSE_COUNT_SLOT, POOL_LENT_COUNT_SLOT,
};
use war3::world_runtime::world_sim_sub::region_pool_inner::{
    AGILE_AGENT_QUERY_RTTI, BIND_DESC_KEY_SLOT, BIND_DESC_SEQ_SLOT, BIND_KEY_NEW_HANDLE,
    BIND_KEY_REREGISTER, BIND_OBJ_HANDLE_SLOT, BIND_OBJ_SEQ_SLOT, CPMREGION_POOL_ARM_VT_OFFSET,
    CPMREGION_VFTABLE, CPMREGION_VFTABLE_COL, CPMREGION_VFTABLE_COL_SLOT, CPMREGION_VFTABLE_SLOTS,
    DATA_ALLOCATOR_SOURCE_FILE, DATA_ALLOCATOR_SOURCE_LINE, DATA_ALLOC_NODE_HEADER_BYTES,
    DATA_ALLOC_TAG_NEG2, FACTORY_ARM_BYTES_WINDOW, FACTORY_CALL_REL32, FACTORY_CALL_STATION,
    FACTORY_CMP_PRIMARY_STATION, FACTORY_CMP_SECONDARY_STATION, FACTORY_JNE_PRIMARY_STATION,
    FACTORY_JNE_SECONDARY_STATION, FACTORY_LEA_OUT_STATION, FACTORY_MISS_TARGET,
    FACTORY_MOV_EDX_CTX_STATION, FACTORY_OUT_LOAD_STATION, FACTORY_PREV_RET_STATION,
    FACTORY_PUSH_ARM_STATION, FN_CPMREGION_VT0C_THUNK, FN_HANDLE_ALLOC, FN_HANDLE_BIND,
    FN_HANDLE_REREGISTER, FN_MGR_SLOT234_GETTER, FN_POOL_OBJECT_CTOR, FN_POOL_TAKE_SIMPLE,
    FN_QUERY_OBJECT_CREATE, FN_QUERY_RECT_QUANTIZE, HANDLE_ALLOC_CALL_STATIONS,
    HANDLE_BIND_CALLERS, HANDLE_BIND_RET_STATIONS, HANDLE_BIND_SIZE,
    HANDLE_REREGISTER_CALL_STATION, HANDLE_TABLE_NEG_COUNTER_SLOT, HANDLE_TABLE_POS_COUNTER_SLOT,
    HANDLE_TABLE_SINGLETON_JOIN, MGR_QUERY_SLOT, MGR_SLOT234_GETTER_SIZE, POOL_ALLOC_FAIL_BASE,
    POOL_OBJECT_CTOR_CALLERS, POOL_OBJECT_CTOR_RET_STATION, POOL_OBJECT_CTOR_SENTINEL,
    POOL_OBJECT_CTOR_SENTINEL_SLOTS, POOL_OBJECT_CTOR_SENTINEL_STATIONS, POOL_OBJECT_CTOR_SIZE,
    POOL_OBJECT_CTOR_STORE_COUNT, POOL_OBJECT_CTOR_UNCLEARED_SLOTS, POOL_OBJECT_CTOR_VT_STATION,
    POOL_OBJECT_CTOR_ZERO_SLOTS, POOL_OBJECT_CTOR_ZERO_STATIONS, POOL_OBJECT_OFFSET_IN_NODE,
    POOL_OBJECT_RTTI_ADDR, POOL_TAKE_SIMPLE_ALLOC_CALL_STATION,
    POOL_TAKE_SIMPLE_ALLOC_TAG_STATIONS, POOL_TAKE_SIMPLE_COUNT_STATIONS,
    POOL_TAKE_SIMPLE_CTOR_STATION, POOL_TAKE_SIMPLE_FAIL_TEST_STATIONS,
    POOL_TAKE_SIMPLE_FREE_LOAD_STATION, POOL_TAKE_SIMPLE_ORPHAN, POOL_TAKE_SIMPLE_RET_STATIONS,
    POOL_TAKE_SIMPLE_SIZE, QUERY_CELL_BOUNDS_FN_JOIN, QUERY_FAMILY_FUNCTION_COUNT,
    QUERY_MGR_GETTER_CALLERS, SAME_TEMPLATE_CONTAINER_SLOTS, SAME_TEMPLATE_POOL_TAKE_JOIN,
    VT0C_THUNK_SIZE, VT0C_THUNK_STATIONS,
};

const SHA_SUMMARY_EV7: &str = "29646bd834a9d39e9a84ae61ab5c2af147be241fed74b620cbc39f3f478d457a";
const SHA_PROBE_EV7: &str = "a145c0ce623948649272db96030a1595af4baf07a09afb643ec59011cedae1ff";
const SUMMARY_PATH_EV7: &str = "evidence/summaries/e0231-ev7-static.txt";
const RAW_L: &str = "evidence/raw/out-20261211111221-ws16l-ev7a-poolinner-ynkq.json";
const RAW_M: &str = "evidence/raw/out-20261211111342-ws16m-ev7b-poolvt-3q7e.json";
const RAW_N: &str = "evidence/raw/out-20261211111436-ws16n-ev7c-vt0c-return-0tr2.json";
const RAW_O: &str = "evidence/raw/out-20261211111521-ws16o-ev7d-tailtarget-afbz.json";
/// WSIM-EV7 raw 四件 LF 归一 sha256（L 池内层双体／M vt 槽＋读方族＋工厂臂／
/// N vt+0x0c 目标＋简形体／O 尾跳目标＋xrefs＋COL）。
const SHA_RAW_L: &str = "0942a82a40f45e4ba16ece102142490e526c1f51952bf47b0d7536fc533e6c62";
const SHA_RAW_M: &str = "a936a09814dd68a4b937caed3009a96caca88f8e6c0fac95cefb77c286563faa";
const SHA_RAW_N: &str = "c8e3e108e6afbb90ca033e8e7f3a00d8978951e95990a5e7a22119efb3fc989f";
const SHA_RAW_O: &str = "a79a783f45e4cbb8db12fc38fb6a5cc912742571cb8f29b279b4d3011bdd80ab";

fn ev7_text() -> String {
    let bytes = read_evidence(SUMMARY_PATH_EV7);
    assert_eq!(sha256_lf_hex(&bytes), SHA_SUMMARY_EV7, "WSIM-EV7 摘要钉值");
    String::from_utf8(bytes).unwrap()
}

fn raw_ev7(path: &str, sha: &str) -> String {
    let bytes = read_evidence(path);
    assert_eq!(sha256_lf_hex(&bytes), sha, "WSIM-EV7 raw 钉值 {path}");
    String::from_utf8(bytes).unwrap()
}

/// 地址表→`0x…` 字符串表（与 raw 列表型 normalized_result 的书写形对拍）。
fn hex_strings(v: &[u32]) -> Vec<String> {
    v.iter().map(|x| format!("{x:#x}")).collect()
}

/// raw JSON 内自 `first_line_prefix` 起的 asm 行表（至该 JSON 字符串闭合引号；
/// 行界＝字面 `\n` 两字符；content.text 副本的行尾反斜杠一并剥除）。
fn raw_asm_lines(json: &str, first_line_prefix: &str) -> Vec<String> {
    let start = json
        .find(first_line_prefix)
        .unwrap_or_else(|| panic!("raw 无 asm 首行 {first_line_prefix}"));
    let end = start + json[start..].find('"').expect("asm 字符串闭合");
    json[start..end]
        .split("\\n")
        .map(|l| l.trim_end_matches('\\').trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

/// raw JSON（pretty 形）列表型 `normalized_result` 全集（callers/xrefs——
/// content.text 内为转义形 `\"normalized_result\":[`，不命中本模式）。
fn raw_string_lists(json: &str) -> Vec<Vec<String>> {
    let key = "\"normalized_result\": [";
    let mut out = Vec::new();
    let mut from = 0usize;
    while let Some(p) = json[from..].find(key) {
        let start = from + p + key.len();
        let end = start
            + json[start..]
                .find(']')
                .expect("列表型 normalized_result 闭合");
        let items: Vec<String> = json[start..end]
            .lines()
            .map(str::trim)
            .filter(|l| l.starts_with('"'))
            .map(|l| l.trim_end_matches(',').trim_matches('"').to_string())
            .collect();
        out.push(items);
        from = start;
    }
    out
}

/// raw JSON（pretty 形）`read_bytes` 结果的 `bytes_hex`（按 address 定位）。
fn raw_bytes_hex(json: &str, address: &str) -> Vec<u8> {
    let key = "\"bytes_hex\": \"";
    let addr_key = format!("\"address\": \"{address}\"");
    let mut from = 0usize;
    while let Some(p) = json[from..].find(key) {
        let at = from + p;
        let ctx_start = at.saturating_sub(240);
        if json[ctx_start..at].contains(&addr_key) {
            let start = at + key.len();
            let end = start + json[start..].find('"').expect("bytes_hex 闭合引号");
            return json[start..end]
                .as_bytes()
                .chunks(2)
                .map(|c| {
                    u8::from_str_radix(std::str::from_utf8(c).expect("hex"), 16).expect("hex 字节")
                })
                .collect();
        }
        from = at + key.len();
    }
    panic!("raw 无 address={address} 的 read_bytes bytes_hex");
}

/// asm 行 `MOV dword ptr [ECX (+ 0xS)], 0xV` 机械解码→(站, 槽, 值)。
fn parse_dword_store(line: &str) -> Option<(u32, u32, u32)> {
    let (addr, rest) = line.split_once(": ")?;
    let rest = rest.strip_prefix("MOV dword ptr [ECX")?;
    let (slot_part, val) = rest.split_once("], ")?;
    let hexu = |s: &str| u32::from_str_radix(s.trim().trim_start_matches("0x"), 16).ok();
    let slot = if slot_part.is_empty() {
        0
    } else {
        hexu(slot_part.trim().trim_start_matches("+ "))?
    };
    Some((hexu(addr)?, slot, hexu(val)?))
}

/// 测试内独立参照：`FUN_6f052f30` 移位形的整数算术重述（E-0269 asm 全录：
/// 24 位尾数按 `0x96−exp` SHR/SHL＋符号 XOR/SUB——期望不经产品代码；实现
/// 路径与产品 `trunc_from_bits` 不同：u64 乘幂取低 32 位＋二补）。
fn trunc_ref(v: u32) -> i32 {
    let e = ((v >> 23) & 0xFF) as i32;
    if e < 0x7F {
        return 0;
    }
    let m0 = u64::from((v & 0x007F_FFFF) | 0x0080_0000);
    let sh = e - 150;
    // 幅值＝m0·2^sh mod 2^32：sh≥32 时 m0<2^24 ⇒ 低 32 位恒 0（数学归约）。
    let mag: u64 = if sh >= 32 {
        0
    } else if sh >= 0 {
        (m0 << sh) & 0xFFFF_FFFF
    } else {
        m0 >> (-sh)
    };
    let signed: u64 = if (v >> 31) != 0 {
        0u64.wrapping_sub(mag) & 0xFFFF_FFFF
    } else {
        mag
    };
    signed as u32 as i32
}

/// K0：WSIM-EV7 摘要/探针/raw 四件钉值＋权威 token（摘要关键行逐 token 直引＋
/// e0231.md WS25 节题与定谳行＋对账定谳节审计注记）。
#[test]
fn k0_wsim_ev7_summary_pins_and_tokens() {
    assert_eq!(
        sha256_lf_hex(&read_evidence("evidence/parsers/probe_e0231ev7_static.py")),
        SHA_PROBE_EV7,
        "探针钉值"
    );
    let text = ev7_text();
    for tok in [
        "# WSIM-EV7 静态复核摘要（对局台账 R237；e0231 WS25 池内层闭环）",
        "# Game.dll sha256=e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
        "==== S1 FUN_6f0f8930＝CPmRegion@NIpse 构造体（WS21「挂链」记法勘正） ====",
        "[PASS] S1.6f0f8930.store_count — 12 stores（含 vt 存储）",
        // 摘要 PASS 行＝探针消息串 `stn[:34]` 截断形（断言在探针内查全串；
        // 全行对拍见 k1 raw asm 机械解码）。
        "[PASS] S1.6f0f8930.asm:0x6f0f895c: MOV dword ptr [ECX], 0",
        "==== S2 FUN_6f108190＝[ECX+0x234] getter＋callers 11 站（查询域） ====",
        "[PASS] S2.6f108190.callers_11 — 11 sites",
        "[PASS] S3.6f0f8610.callers — ['0x6f0f9680', '0x6f102000']",
        "[PASS] S3.6f0f8610.xrefs — ['0x6f0f968e', '0x6f10210c']",
        "==== S4 CPmRegion vftable@0x6f960008 八槽＋COL@0x6fa70ccc ====",
        "[PASS] S4.vt.slots — 0x6f0faaa0 0x6f0f9eb0 0x6f0f8f20 0x6f0f90e0 0x6f0f9210 0x6f03a750 0x6f03a830 0x6f03a970",
        "[PASS] S4.col.value — COL=0x6fa70ccc",
        "[PASS] S5.6f0f8930.callers — ['0x6f0f8fe0', '0x6f0fa2d0']",
        "==== S6 读方族代表双体＝Agile 空间查询域（创建支＋量化支） ====",
        "[PASS] S6.6f0413e0.pc:div32_x4 — 4 gates",
        "==== S7 工厂臂字节级解码（CMP 键对→PUSH EDX 臂→CALL 0x6f0f8610） ====",
        "[PASS] S7.factory.cmp_amp — CMP EAX,0x5e706d61 @0x6f1020f6",
        "[PASS] S7.factory.push_edx_arm — PUSH EDX（臂值）@0x6f102106",
        "[PASS] S7.factory.call_target — rel32=-39681 → 0x6f0f8610",
        "==== S8 FUN_6f0f90e0（CPmRegion vt+0x0c）＝纯尾跳 thunk→FUN_6f1a76f0 ====",
        "==== S9 FUN_6f0fa2d0＝池取简形兄弟体（零引用孤儿：callers/xrefs 皆空） ====",
        "[PASS] S9.6f0fa2d0.callers_empty — []",
        "[PASS] S9.6f0fa2d0.xrefs_empty — []",
        "==== S10 FUN_6f1a76f0＝句柄绑定体（描述符 +0x24/+0x28 请求键闭环） ====",
        "[PASS] S10.asm:ret4_count — 4 rets",
        "[PASS] S10.callers_12 — 12 sites",
        "[PASS] S10.callers_incl_thunk — 池臂 thunk 在册",
        "==== 总计 90 PASS / 0 FAIL ====",
    ] {
        assert!(text.contains(tok), "WSIM-EV7 摘要缺 token：{tok}");
    }
    for (path, sha) in [
        (RAW_L, SHA_RAW_L),
        (RAW_M, SHA_RAW_M),
        (RAW_N, SHA_RAW_N),
        (RAW_O, SHA_RAW_O),
    ] {
        let _ = raw_ev7(path, sha);
    }
    let md = String::from_utf8(read_evidence("docs/evidence/e0231.md")).unwrap();
    for tok in [
        "### WS25／池内层闭环（R232/R234/R236 沿留移交清账——池内层三体＋分配器查库 join＋vtable＋句柄绑定）",
        "**FUN_6f0f8930＝CPmRegion@NIpse 池对象构造体（体级首开；86B [0x6f0f8930,0x6f0f8986)）**",
        "**勘正候选（WS21/R236 记法）＝「FUN_6f0f8930 挂链」系 caller 侧误读——本体系构造体非挂链体**",
        "vt@[+0x0]=`NIpse::CPmRegion::vftable`（0x6f960008，站 0x6f0f895c）",
        "**+0x2c/+0x30 两槽构造不清**",
        "**FUN_6f0fa2d0＝CPmRegion 池取原语简形兄弟体（72B [0x6f0fa2d0,0x6f0fa318)）**",
        "**返回=分配基+0x4＝对象指针（池节点带 4B 空闲链头域＝E-0115「节点+0 复用为空闲链域」对合）**",
        "**callers=[]/xrefs=[]＝零引用孤儿体**",
        "**FUN_6f04d150＝E-0017/E-0055/E-0115 在档命中即引零重证**",
        "**FUN_6f108190＝[ECX+0x234] getter（7B [0x6f108190,0x6f108197)）**",
        "**callers 恰 11 站＝[0x6f03f9c0..0x6f0413e0] 十函数族＋0x6f10b490＝Agile 空间查询域定性**",
        "**CPmRegion vftable＝0x6f960008（COL@0x6fa70ccc）八槽落钉**",
        "**vt+0x0c＝FUN_6f0f90e0＝9B 纯尾跳 thunk",
        "**FUN_6f1a76f0＝句柄绑定体（153B [0x6f1a76f0,0x6f1a7789)；callers 恰 12＝句柄绑定共享体，池臂 thunk 为其一进站）**",
        "**[obj+0x14]=句柄槽/[obj+0x18]=序号槽**",
        "描述符 **+0x24＝请求键三分支**",
        "零描述符/−1 键支尾＝序数计数器分配（DAT_6fbe40a8+0x50 正域/+0x54 负域递增＝句柄表单例新面槽）",
        "`PUSH EDX`（臂值透传，0x6f102106）→`MOV EDX,ECX`（上下文=描述对象，0x6f102107）→`LEA ECX,[EBP-4]`（出参槽，0x6f102109）→`CALL FUN_6f0f8610`（0x6f10210c，rel32=−0x9b01 探针独立解码对合）",
        "### 对账定谳／任务书①②已被 R232/R233 消费（零重复落码）＋任务②产品承载只读审计",
        "i32::MAX 格界极端角形差：trunc 出 0x7FFFFFFF 后 +1——引擎",
        "产品 `saturating_add(1)` 钳制于 i32::MAX（实图不可达域；引擎侧软取整越界行为本身未取证，沿留归 E-0250 软取整域）",
        "(l) 队内容注册面与执行域接线＝非静态可闭面维持",
    ] {
        assert!(md.contains(tok), "e0231 详情档缺 token：{tok}");
    }
}

/// K1：WS25 池对象构造体——raw asm 逐行机械解码（站/槽/值）对产品登记面＋
/// 写集算术闭包（vt 1＋哨兵 2＋零清 9＝12；写集∪不清集恰覆盖
/// [+0,+0x34]）＋callers 恰二（raw 列表）＋「挂链」记法勘正落注红线。
#[test]
fn k1_ws25_pool_object_ctor() {
    let l = raw_ev7(RAW_L, SHA_RAW_L);
    let m = raw_ev7(RAW_M, SHA_RAW_M);
    assert_eq!(FN_POOL_OBJECT_CTOR, 0x6f0f_8930, "S1 构造体");
    assert_eq!(POOL_OBJECT_CTOR_SIZE, 86, "S1 体长 86B");
    assert_eq!(
        FN_POOL_OBJECT_CTOR + POOL_OBJECT_CTOR_SIZE,
        0x6f0f_8986,
        "体域右开端 [0x6f0f8930,0x6f0f8986)"
    );
    assert_eq!(POOL_OBJECT_CTOR_RET_STATION, 0x6f0f_8985, "RET 站");
    // raw asm 行表（ws16l [1]）——逐行机械解码，不手抄槽/值。
    let asm = raw_asm_lines(&l, "0x6f0f8930: MOV dword ptr [ECX + 0x4], 0x0");
    assert_eq!(asm.len(), 14, "12 存储＋MOV EAX,ECX＋RET");
    assert_eq!(asm[1], "0x6f0f8937: MOV EAX, ECX", "返 this");
    assert_eq!(asm.last().map(String::as_str), Some("0x6f0f8985: RET"));
    let stores: Vec<(u32, u32, u32)> = asm.iter().filter_map(|x| parse_dword_store(x)).collect();
    assert_eq!(
        stores.len(),
        POOL_OBJECT_CTOR_STORE_COUNT as usize,
        "12 dword 存储（含 vt）"
    );
    let zero: Vec<(u32, u32)> = stores
        .iter()
        .filter(|(_, _, v)| *v == 0)
        .map(|(a, s, _)| (*a, *s))
        .collect();
    assert_eq!(
        zero.iter().map(|x| x.1).collect::<Vec<u32>>(),
        POOL_OBJECT_CTOR_ZERO_SLOTS.to_vec(),
        "零清槽（站序）"
    );
    assert_eq!(
        zero.iter().map(|x| x.0).collect::<Vec<u32>>(),
        POOL_OBJECT_CTOR_ZERO_STATIONS.to_vec(),
        "零清站（站序）"
    );
    let sentinel: Vec<(u32, u32)> = stores
        .iter()
        .filter(|(_, _, v)| *v == POOL_OBJECT_CTOR_SENTINEL)
        .map(|(a, s, _)| (*a, *s))
        .collect();
    let sentinel_expect: Vec<(u32, u32)> = POOL_OBJECT_CTOR_SENTINEL_STATIONS
        .iter()
        .zip(POOL_OBJECT_CTOR_SENTINEL_SLOTS.iter())
        .map(|(a, s)| (*a, *s))
        .collect();
    assert_eq!(sentinel, sentinel_expect, "−1 哨兵站/槽对");
    assert_eq!(
        stores
            .iter()
            .copied()
            .filter(|(_, s, _)| *s == 0)
            .collect::<Vec<_>>(),
        [(POOL_OBJECT_CTOR_VT_STATION, 0, CPMREGION_VFTABLE)],
        "vt 存储站/值"
    );
    // 伪码双证（ws16l [0]）。
    for tok in [
        "in_ECX[5] = 0xffffffff;",
        "in_ECX[6] = 0xffffffff;",
        "*in_ECX = NIpse::CPmRegion::vftable;",
        "in_ECX[0xd] = 0;",
    ] {
        assert!(l.contains(tok), "构造体伪码缺 token：{tok}");
    }
    // 写集算术闭包：写集∪不清集＝[+0,+0x34] 14 dword 全窗。
    assert_eq!(
        1 + POOL_OBJECT_CTOR_SENTINEL_SLOTS.len() + POOL_OBJECT_CTOR_ZERO_SLOTS.len(),
        POOL_OBJECT_CTOR_STORE_COUNT as usize,
        "vt 1＋哨兵 2＋零清 9＝12"
    );
    let mut window: Vec<u32> = vec![0];
    window.extend_from_slice(&POOL_OBJECT_CTOR_ZERO_SLOTS);
    window.extend_from_slice(&POOL_OBJECT_CTOR_SENTINEL_SLOTS);
    window.extend_from_slice(&POOL_OBJECT_CTOR_UNCLEARED_SLOTS);
    window.sort_unstable();
    assert_eq!(
        window,
        (0..=0x34u32).step_by(4).collect::<Vec<u32>>(),
        "写集∪不清集恰覆盖 [+0,+0x34] 14 dword"
    );
    // 偏移 join（观察登记）：构造不清槽＝WS18 CSiRequest 模板直写槽。
    assert_eq!(
        POOL_OBJECT_CTOR_UNCLEARED_SLOTS,
        [
            LgaResolveChainStations::CSI_REQUEST_SLOT_MGR,
            LgaResolveChainStations::CSI_REQUEST_SLOT_LGA_OBJ
        ],
        "不清槽 +0x2c/+0x30＝模板装填直写槽同偏"
    );
    // callers 恰二（raw ws16m 列表型 normalized_result 唯一一条）。
    assert_eq!(
        raw_string_lists(&m),
        vec![hex_strings(&POOL_OBJECT_CTOR_CALLERS)],
        "构造体 callers＝[借出新建支, 池取简形兄弟体]"
    );
    assert_eq!(POOL_OBJECT_CTOR_CALLERS, [FN_POOL_POP, FN_POOL_TAKE_SIMPLE]);
    // 「挂链」记法勘正落注红线：旧常量名定义已消、正名常量在档。
    let src = String::from_utf8(read_evidence(
        "crates/war3/src/world_runtime/world_sim_sub/region_pool.rs",
    ))
    .unwrap();
    assert!(
        !src.contains("pub const FN_POOL_LINK"),
        "旧名 FN_POOL_LINK 已消"
    );
    assert!(
        src.contains("R236 旧记「挂链」系 caller 侧误读"),
        "池弹出体注记升级在档"
    );
    assert!(
        src.contains("CDataAllocator::Allocate（WS25 在档 join"),
        "分配器 join 注记在档"
    );
    assert!(
        !src.contains("pub const FN_REQUEST_MGR_RESOLVE"),
        "旧名 FN_REQUEST_MGR_RESOLVE 已消"
    );
}

/// K2：WS25 池取原语简形兄弟体＋分配器在档 join——raw asm 逐站 token＋
/// 孤儿双验（callers/xrefs 列表型 normalized_result 双空）＋分配失败支
/// 共用尾 `INC [池+0x18]`（raw 对读补记候选）＋E-0017/E-0055/E-0115/
/// E-0133 档内 token 直引＋同模板池取体族 join（E-0211/blight_core）。
#[test]
fn k2_ws25_pool_take_simple_and_allocator_join() {
    let n = raw_ev7(RAW_N, SHA_RAW_N);
    let o = raw_ev7(RAW_O, SHA_RAW_O);
    assert_eq!(FN_POOL_TAKE_SIMPLE, 0x6f0f_a2d0, "S9 简形体");
    assert_eq!(POOL_TAKE_SIMPLE_SIZE, 72, "S9 体长 72B");
    assert_eq!(
        FN_POOL_TAKE_SIMPLE + POOL_TAKE_SIMPLE_SIZE,
        0x6f0f_a318,
        "体域右开端 [0x6f0fa2d0,0x6f0fa318)"
    );
    // 孤儿双验：N＝[callers([])]；O＝[绑定体 callers(12), 简形体 xrefs([])]。
    assert!(POOL_TAKE_SIMPLE_ORPHAN, "孤儿判据登记");
    assert_eq!(
        raw_string_lists(&n),
        vec![Vec::<String>::new()],
        "callers=[]（N 文件唯一列表）"
    );
    let o_lists = raw_string_lists(&o);
    assert_eq!(o_lists.len(), 2, "O 文件两列表（callers12/xrefs）");
    assert_eq!(o_lists[1], Vec::<String>::new(), "xrefs=[]（简形体）");
    // raw asm 行表（ws16n [2]）——站→行逐站对拍。
    let asm = raw_asm_lines(&n, "0x6f0fa2d0: PUSH EBP");
    let line_at = |station: u32| -> String {
        asm.iter()
            .find(|l| l.starts_with(&format!("{station:#x}: ")))
            .cloned()
            .unwrap_or_else(|| panic!("简形体无站 {station:#x}"))
    };
    assert_eq!(
        asm.len(),
        31,
        "S9 asm 31 行（PUSH EBP..RET 0x4，两 RET 0x4）"
    );
    assert_eq!(
        line_at(POOL_TAKE_SIMPLE_FREE_LOAD_STATION),
        "0x6f0fa2d7: MOV EDI, dword ptr [ESI + 0x14]",
        "freelist 头装载"
    );
    assert_eq!(
        [
            line_at(POOL_TAKE_SIMPLE_ALLOC_TAG_STATIONS[0]),
            line_at(POOL_TAKE_SIMPLE_ALLOC_TAG_STATIONS[1]),
        ],
        [
            "0x6f0fa2de: PUSH -0x2".to_string(),
            format!("0x6f0fa2e0: PUSH 0x{:x}", POOL_OBJECT_RTTI_ADDR),
        ],
        "分配实参压栈（−2 标签／RTTI 名地址）"
    );
    assert_eq!(
        line_at(POOL_TAKE_SIMPLE_ALLOC_CALL_STATION),
        "0x6f0fa2e8: CALL 0x6f04d150",
        "分配调用站"
    );
    assert_eq!(
        line_at(POOL_TAKE_SIMPLE_CTOR_STATION),
        "0x6f0fa2f6: CALL 0x6f0f8930",
        "构造调用站"
    );
    assert_eq!(
        line_at(0x6f0f_a2f6),
        format!("0x6f0fa2f6: CALL {:#x}", FN_POOL_OBJECT_CTOR)
    );
    assert_eq!(
        line_at(POOL_TAKE_SIMPLE_COUNT_STATIONS[0]),
        "0x6f0fa2fb: INC dword ptr [ESI + 0x18]",
        "新建支借出计数自增"
    );
    assert_eq!(
        [
            line_at(POOL_TAKE_SIMPLE_RET_STATIONS[0]),
            line_at(POOL_TAKE_SIMPLE_RET_STATIONS[1]),
        ],
        [
            "0x6f0fa304: RET 0x4".to_string(),
            "0x6f0fa315: RET 0x4".to_string()
        ],
        "RET 0x4 两站"
    );
    // 分配失败支＝raw 对读补记候选：判别站 JZ→共用尾 INC 后返 0。
    assert_eq!(
        line_at(POOL_TAKE_SIMPLE_FAIL_TEST_STATIONS[2]),
        "0x6f0fa2f4: JZ 0x6f0fa30c",
        "分配基 −4 判别跳转站"
    );
    assert_eq!(
        line_at(POOL_TAKE_SIMPLE_COUNT_STATIONS[1]),
        "0x6f0fa30c: INC dword ptr [ESI + 0x18]",
        "共用尾借出计数自增（弹出支与失败支同落）"
    );
    assert_eq!(
        line_at(0x6f0f_a30f),
        "0x6f0fa30f: LEA EAX, [EDI + 0x4]",
        "共用尾返回分配基+4"
    );
    // 分配失败支＝raw 对读补记候选：判别站 JZ 目标（自 raw 行解码）＝共用尾
    // 自增站——弹出支与分配失败支同落该尾（INC [池+0x18] 后返 0）。
    let jz = line_at(POOL_TAKE_SIMPLE_FAIL_TEST_STATIONS[2]);
    assert_eq!(jz, "0x6f0fa2f4: JZ 0x6f0fa30c", "分配基 −4 判别跳转站");
    let jz_target = u32::from_str_radix(jz.split("JZ 0x").nth(1).expect("JZ 目标"), 16)
        .expect("JZ 目标十六进制");
    assert_eq!(
        jz_target, POOL_TAKE_SIMPLE_COUNT_STATIONS[1],
        "JZ rel8 目标＝共用尾自增站"
    );
    // 伪码双证（ws16n [0]）：失败哨兵门后共用尾自增语句两处×两副本。
    assert!(
        n.contains("if (puVar1 != (undefined4 *)0xfffffffc) {"),
        "失败哨兵门"
    );
    assert_eq!(
        n.matches("*(int *)(in_ECX + 0x18) = *(int *)(in_ECX + 0x18) + 1;")
            .count(),
        4,
        "自增语句两处×两副本"
    );
    assert!(n.contains("FUN_6f04d150(param_1,s___AVCPmRegion_NIpse___6fb7e7f0,0xfffffffe);"));
    // 哨兵算术：分配基 −4 → +4 恰 0（返 0 判别形；对象偏移＝节点头 4B）。
    assert_eq!(
        POOL_ALLOC_FAIL_BASE.wrapping_add(POOL_OBJECT_OFFSET_IN_NODE),
        0,
        "−4+4＝0"
    );
    assert_eq!(POOL_OBJECT_OFFSET_IN_NODE, DATA_ALLOC_NODE_HEADER_BYTES);
    assert!(POOL_OBJECT_RTTI.ends_with(&format!("{:x}", POOL_OBJECT_RTTI_ADDR)));
    // 分配器在档 join（命中即引零重证——档内 token 直引）。
    assert_eq!(DATA_ALLOCATOR_SOURCE_FILE, "CDataAllocator.cpp");
    assert_eq!(DATA_ALLOCATOR_SOURCE_LINE, 0x98, "Ordinal_401 行号");
    assert_eq!(DATA_ALLOC_TAG_NEG2, 0xffff_fffe, "tag −2 形");
    assert_eq!(FN_POOL_ALLOC_NEW, 0x6f04_d150);
    let read = |p: &str| String::from_utf8(read_evidence(p)).unwrap();
    let e0017 = read("docs/evidence/e0017.md");
    assert!(e0017.contains("**FUN_6f04d150=CDataAllocator::Allocate**"));
    assert!(e0017.contains("\"CDataAllocator.cpp\"**, 0x98)"));
    assert!(read("docs/evidence/e0055.md").contains(
        "池分配器 FUN_6f04d150（CDataAllocator.cpp）：`Ordinal_401(count*size+4,名,行,0)`+空闲链+可选 memset"
    ));
    let e0115 = read("docs/evidence/e0115.md");
    assert!(e0115.contains("**节点+0 即空闲链域**"));
    assert!(e0115.contains("FUN_6f04d150（池分配：freelist 弹出/空池扩容）"));
    assert!(read("docs/evidence/e0133.md").contains("**节点+0 复用为空闲链域**"));
    // 同模板池取体族 join（E-0211 FUN_6f03a170＝blight_core 在档）：容器槽三联同位。
    assert_eq!(SAME_TEMPLATE_POOL_TAKE_JOIN, 0x6f03_a170);
    assert_eq!(
        SAME_TEMPLATE_CONTAINER_SLOTS,
        [
            POOL_FREELIST_SLOT,
            POOL_LENT_COUNT_SLOT,
            POOL_INUSE_COUNT_SLOT
        ],
        "容器槽 +0x14/+0x18/+0x1c 同位"
    );
    let e0211 = read("docs/evidence/e0211.md");
    assert!(e0211.contains("FUN_6f03a170（**自由链 [容器+0x14] pop"));
    assert!(e0211.contains("[容器+0x18]++/[+0x1c]++**"));
}

/// asm 行站地址（`0x…: ` 前缀）机械解码。
fn station_of(line: &str) -> u32 {
    u32::from_str_radix(
        line.split_once(':')
            .expect("asm 行含冒号")
            .0
            .trim()
            .trim_start_matches("0x"),
        16,
    )
    .expect("站地址十六进制")
}

/// K3：WS25 [CIpse+0x234] getter 与读方族——raw asm 两行全等＋callers 恰 11
/// 逐站序（raw 列表型 normalized_result）＋池取原语 callers/xrefs 对合＋
/// 代表双体伪码 token＋FUN_6f041c60 同址 join＋R236 getter 常量正名红线。
#[test]
fn k3_ws25_mgr_slot234_getter_and_query_family() {
    let l = raw_ev7(RAW_L, SHA_RAW_L);
    let m = raw_ev7(RAW_M, SHA_RAW_M);
    assert_eq!(FN_MGR_SLOT234_GETTER, 0x6f10_8190, "S2 getter");
    assert_eq!(MGR_SLOT234_GETTER_SIZE, 7, "S2 体长 7B");
    assert_eq!(
        FN_MGR_SLOT234_GETTER + MGR_SLOT234_GETTER_SIZE,
        0x6f108197,
        "体域右开端 [0x6f108190,0x6f108197)"
    );
    assert_eq!(
        raw_asm_lines(&l, "0x6f108190: MOV EAX, dword ptr [ECX + 0x234]"),
        [
            "0x6f108190: MOV EAX, dword ptr [ECX + 0x234]".to_string(),
            "0x6f108196: RET".to_string(),
        ],
        "getter 两行全等"
    );
    assert!(
        l.contains("return *(undefined4 *)(in_ECX + 0x234);"),
        "getter 伪码"
    );
    // 列表型 normalized_result 三条（ws16l [5]/[6]/[7]）。
    let lists = raw_string_lists(&l);
    assert_eq!(lists.len(), 3, "L 文件三列表");
    assert_eq!(
        lists[0],
        hex_strings(&[0x6f0f_9680, 0x6f10_2000]),
        "S3 池取原语 callers"
    );
    assert_eq!(
        lists[2],
        hex_strings(&[0x6f0f_968e, 0x6f10_210c]),
        "S3 池取原语 xrefs"
    );
    assert_eq!(
        lists[1],
        hex_strings(&QUERY_MGR_GETTER_CALLERS),
        "S2 getter callers 11 逐站序（raw 序）"
    );
    assert_eq!(QUERY_MGR_GETTER_CALLERS.len(), 11);
    assert_eq!(
        QUERY_FAMILY_FUNCTION_COUNT as usize + 1,
        QUERY_MGR_GETTER_CALLERS.len(),
        "十函数族＋复位体"
    );
    assert_eq!(
        QUERY_MGR_GETTER_CALLERS[10], FN_PROXY_POS_RESET,
        "第 11 站＝CPoPos 复位体"
    );
    assert_eq!(QUERY_MGR_GETTER_CALLERS[0], FN_QUERY_OBJECT_CREATE);
    assert_eq!(QUERY_MGR_GETTER_CALLERS[9], FN_QUERY_RECT_QUANTIZE);
    assert!(
        lists[2].contains(&format!("{:#x}", FACTORY_DUAL_KEY_SITE)),
        "工厂臂站∈池取原语 xrefs"
    );
    // 槽对相邻：+0x234 getter ↔ +0x238 getter（WS18 FUN_6f108280）。
    assert_eq!(MGR_QUERY_SLOT, 0x234);
    assert_eq!(MGR_QUERY_SLOT + 4, 0x238, "相邻槽对");
    assert_eq!(
        LgaResolveChainStations::FN_SPACE_MGR_GETTER - FN_MGR_SLOT234_GETTER,
        0xf0,
        "0x6f108280−0x6f108190"
    );
    assert_eq!(
        PROXY_RESET_MGR234_GETTER, FN_MGR_SLOT234_GETTER,
        "复位体站 const join"
    );
    assert_eq!(
        QUERY_CELL_BOUNDS_FN_JOIN,
        RegionWriteChainStations::FN_WORLD_TO_CELL_BOUNDS,
        "读方族格区间核＝区域写链 FUN_6f041c60 同址"
    );
    assert_eq!(AGILE_AGENT_QUERY_RTTI, "s__PAVAgileAgentQuery___6fb7a8c0");
    // 代表双体伪码 token（raw ws16m [2]）。
    for tok in [
        "local_14 = DAT_6fbc5fb0;",
        "FUN_6f0528b0(DAT_6fbb82bc + 0x70);",
        "FUN_6f0528b0(DAT_6fbb82bc + 0x6c);",
        "FUN_6f0529d0(&param_1);",
        "local_20 = (int *)FUN_6f041c60(puVar14,uVar4);",
        "param_2 = (undefined4 *)FUN_6f041c60(puVar14,uVar9);",
    ] {
        assert!(m.contains(tok), "读方族代表体伪码缺 token：{tok}");
    }
    assert_eq!(
        m.matches("+ 0xfd000000").count(),
        14,
        "div32 位门 7 处×两副本（创建支 3＋量化支 4）"
    );
    // R236 getter 常量正名红线（const join 形在档）。
    let src = String::from_utf8(read_evidence(
        "crates/war3/src/world_runtime/world_sim_sub/region_pool.rs",
    ))
    .unwrap();
    assert!(
        src.contains(
            "pub const PROXY_RESET_MGR234_GETTER: u32 = super::region_pool_inner::FN_MGR_SLOT234_GETTER;"
        ),
        "复位体站 const join 定义在档"
    );
}

/// K4：WS25 CPmRegion vftable 八槽＋vt+0x0c thunk＋句柄绑定体——raw read_bytes
/// 小端机械解码（vftable 32B/COL 4B）对产品槽表、thunk 四行全等、绑定体站表
/// （RET 0x4 恰四／句柄分配调用恰三／复登记单站双进站）、callers 恰 12、
/// 描述符请求键消费语义闭环 const join。
#[test]
fn k4_ws25_vftable_thunk_handle_bind() {
    let m = raw_ev7(RAW_M, SHA_RAW_M);
    let n = raw_ev7(RAW_N, SHA_RAW_N);
    let o = raw_ev7(RAW_O, SHA_RAW_O);
    // vftable 八槽：raw 32B 小端解码（不手抄——R237「vt 槽手抄转置错」教训）。
    let vt = raw_bytes_hex(&m, "0x6f960008");
    assert_eq!(vt.len(), 32, "vftable 32B");
    let slots: Vec<u32> = vt
        .chunks(4)
        .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    assert_eq!(
        slots,
        CPMREGION_VFTABLE_SLOTS.to_vec(),
        "八槽＝raw 字节解码"
    );
    assert_eq!(CPMREGION_POOL_ARM_VT_OFFSET, 0xc);
    assert_eq!(
        slots[CPMREGION_POOL_ARM_VT_OFFSET as usize / 4],
        FN_CPMREGION_VT0C_THUNK,
        "vt+0x0c＝thunk"
    );
    assert_eq!(&vt[..4], &[0xa0, 0xaa, 0x0f, 0x6f], "首槽字节序");
    let col = raw_bytes_hex(&o, "0x6f960004");
    assert_eq!(col.len(), 4, "COL 4B");
    assert_eq!(
        u32::from_le_bytes([col[0], col[1], col[2], col[3]]),
        CPMREGION_VFTABLE_COL,
        "COL@0x6fa70ccc"
    );
    assert_eq!(
        CPMREGION_VFTABLE_COL_SLOT + 4,
        CPMREGION_VFTABLE,
        "COL 槽＝vftable−4"
    );
    // thunk 四行全等（raw ws16n [1]）。
    let thunk = raw_asm_lines(&n, "0x6f0f90e0: PUSH EBP");
    assert_eq!(
        thunk,
        [
            "0x6f0f90e0: PUSH EBP",
            "0x6f0f90e1: MOV EBP, ESP",
            "0x6f0f90e3: POP EBP",
            "0x6f0f90e4: JMP 0x6f1a76f0",
        ],
        "S8 thunk 四站"
    );
    let thunk_stations: Vec<u32> = thunk.iter().map(|x| station_of(x)).collect();
    assert_eq!(thunk_stations, VT0C_THUNK_STATIONS.to_vec());
    assert_eq!(
        FN_CPMREGION_VT0C_THUNK + VT0C_THUNK_SIZE,
        0x6f0f_90e9,
        "thunk 9B"
    );
    assert_eq!(
        VT0C_THUNK_STATIONS[3] + 5,
        FN_CPMREGION_VT0C_THUNK + VT0C_THUNK_SIZE,
        "JMP rel32 5B 收尾"
    );
    // 句柄绑定体站表（raw ws16o [1] asm 全行）。
    assert_eq!(FN_HANDLE_BIND, 0x6f1a_76f0, "S10 绑定体");
    assert_eq!(HANDLE_BIND_SIZE, 153, "S10 体长 153B");
    assert_eq!(
        FN_HANDLE_BIND + HANDLE_BIND_SIZE,
        0x6f1a_7789,
        "体域右开端 [0x6f1a76f0,0x6f1a7789)"
    );
    let asm = raw_asm_lines(&o, "0x6f1a76f0: PUSH EBP");
    assert_eq!(asm.len(), 63, "绑定体 asm 63 行");
    let stations: Vec<u32> = asm.iter().map(|x| station_of(x)).collect();
    assert_eq!(stations.first(), Some(&FN_HANDLE_BIND));
    assert_eq!(stations.last(), Some(&HANDLE_BIND_RET_STATIONS[3]));
    assert!(stations.windows(2).all(|w| w[0] < w[1]), "站地址严格升序");
    let by_op = |op: &str| -> Vec<u32> {
        asm.iter()
            .filter(|x| x.contains(op))
            .map(|x| station_of(x))
            .collect()
    };
    assert_eq!(
        by_op("RET 0x4"),
        HANDLE_BIND_RET_STATIONS.to_vec(),
        "RET 0x4 恰四站"
    );
    assert_eq!(FN_HANDLE_ALLOC, 0x6f1a_e1c0);
    assert_eq!(
        by_op("CALL 0x6f1ae1c0"),
        HANDLE_ALLOC_CALL_STATIONS.to_vec(),
        "句柄分配调用恰三站"
    );
    assert_eq!(
        by_op(&format!("CALL {:#x}", FN_HANDLE_ALLOC)),
        HANDLE_ALLOC_CALL_STATIONS.to_vec(),
        "句柄分配调用站（产品地址形）"
    );
    assert_eq!(FN_HANDLE_REREGISTER, 0x6f1a_79b0);
    assert_eq!(
        by_op("CALL 0x6f1a79b0"),
        [HANDLE_REREGISTER_CALL_STATION],
        "复登记体单站"
    );
    // 复登记体单站双进站（raw 对读补记候选）：−2 键支直落＋实值键支
    // [+0x28]==−1 回跳（JZ→MOV ECX,ESI 站→同 CALL）。
    assert_eq!(
        HANDLE_REREGISTER_CALL_STATION - 0x6f1a_771e,
        2,
        "−2 键支：MOV ECX,ESI→CALL 两字节后"
    );
    assert!(
        asm.iter().any(|x| x == "0x6f1a771e: MOV ECX, ESI"),
        "复登记前置站"
    );
    assert!(
        asm.iter().any(|x| x == "0x6f1a773d: JZ 0x6f1a771e"),
        "实值键支回跳至复登记前置站"
    );
    assert_eq!(
        o.matches("FUN_6f1a79b0();").count(),
        2,
        "伪码复登记调用一处×两副本"
    );
    // 三分支站级 token。
    for tok in [
        "0x6f1a76f5: MOV EDI, dword ptr [EBP + 0x8]",
        "0x6f1a76fe: MOV EAX, dword ptr [EDI + 0x24]",
        "0x6f1a7701: CMP EAX, -0x1",
        "0x6f1a770c: CMP EAX, -0x2",
        "0x6f1a7711: PUSH -0x1",
        "0x6f1a7713: PUSH 0x1",
        "0x6f1a7737: MOV EAX, dword ptr [EDI + 0x28]",
        "0x6f1a773a: CMP EAX, -0x1",
        "0x6f1a7761: TEST EAX, EAX",
        "0x6f1a7763: JNS 0x6f1a7777",
        "uVar1 = FUN_6f1ae1c0(in_ECX,1,0xffffffff);",
        "uVar1 = FUN_6f1ae1c0(in_ECX,0,iVar2);",
        "iVar2 = FUN_6f1ae1c0(in_ECX,0,0xffffffff);",
        "*(int *)(DAT_6fbe40a8 + 0x54) = iVar2 + 1;",
        "*(int *)(DAT_6fbe40a8 + 0x50) = iVar2 + 1;",
    ] {
        assert!(o.contains(tok), "绑定体缺 token：{tok}");
    }
    // 槽偏移↔asm 操作数逐一机械对拍。
    let has = |station: u32, needle: &str| {
        let line = asm
            .iter()
            .find(|x| station_of(x) == station)
            .unwrap_or_else(|| panic!("绑定体无站 {station:#x}"));
        assert!(
            line.contains(needle),
            "站 {station:#x} 行「{line}」缺「{needle}」"
        );
    };
    has(0x6f1a_76fe, &format!("+ {:#x}]", BIND_DESC_KEY_SLOT));
    has(0x6f1a_7737, &format!("+ {:#x}]", BIND_DESC_SEQ_SLOT));
    has(0x6f1a_771b, &format!("+ {:#x}]", BIND_OBJ_HANDLE_SLOT));
    has(0x6f1a_7740, &format!("+ {:#x}]", BIND_OBJ_SEQ_SLOT));
    has(
        0x6f1a_7765,
        &format!("+ {:#x}]", HANDLE_TABLE_NEG_COUNTER_SLOT),
    );
    has(
        0x6f1a_7777,
        &format!("+ {:#x}]", HANDLE_TABLE_POS_COUNTER_SLOT),
    );
    has(0x6f1a_7701, "-0x1");
    has(0x6f1a_770c, "-0x2");
    // callers 恰 12（raw ws16o [2]）＋池臂 thunk 在册。
    let lists = raw_string_lists(&o);
    assert_eq!(lists.len(), 2, "O 文件两列表（callers12/xrefs）");
    assert_eq!(
        lists[0],
        hex_strings(&HANDLE_BIND_CALLERS),
        "S10 绑定体 callers 12 逐站序"
    );
    assert_eq!(HANDLE_BIND_CALLERS.len(), 12);
    assert_eq!(
        HANDLE_BIND_CALLERS[2], FN_CPMREGION_VT0C_THUNK,
        "池臂 thunk 在册"
    );
    // 描述符请求键消费语义闭环（WS21 复位体描述符↔WS25 绑定体请求键域）。
    assert_eq!(
        (BIND_DESC_KEY_SLOT, BIND_DESC_SEQ_SLOT),
        (PROXY_DESC_SLOT_24, PROXY_DESC_SLOT_28),
        "描述符 +0x24/+0x28 同偏"
    );
    assert_eq!(
        (BIND_KEY_REREGISTER, BIND_KEY_NEW_HANDLE),
        (PROXY_DESC_BIT31_SET, PROXY_DESC_BIT31_CLEAR),
        "请求键两支值＝复位体 bit31 选择值"
    );
    assert_eq!(
        (BIND_OBJ_HANDLE_SLOT, BIND_OBJ_SEQ_SLOT),
        (
            POOL_OBJECT_CTOR_SENTINEL_SLOTS[0],
            POOL_OBJECT_CTOR_SENTINEL_SLOTS[1]
        ),
        "句柄槽/序号槽＝构造体 −1 哨兵槽"
    );
    assert_eq!(POOL_OBJECT_CTOR_SENTINEL, BIND_KEY_NEW_HANDLE, "−1 同值");
    assert_eq!(
        HANDLE_TABLE_SINGLETON_JOIN,
        LgaResolveChainStations::HANDLE_TABLE_SINGLETON,
        "句柄表单例同址"
    );
    assert_eq!(HANDLE_TABLE_POS_COUNTER_SLOT, 0x50);
    assert_eq!(
        HANDLE_TABLE_NEG_COUNTER_SLOT - HANDLE_TABLE_POS_COUNTER_SLOT,
        4,
        "计数器槽对相邻"
    );
}

/// K5：WS25 工厂臂字节级——raw read_bytes 40B @0x6f1020ec 独立解码（opcode／
/// imm32／rel8 落点／rel32 目标均自字节算出，不手抄）对产品站表＋键对字面。
#[test]
fn k5_ws25_factory_arm_bytes() {
    let m = raw_ev7(RAW_M, SHA_RAW_M);
    let (base, len) = FACTORY_ARM_BYTES_WINDOW;
    assert_eq!(
        (base, len),
        (0x6f102_0ec, 40),
        "S7 read_bytes 40B @0x6f1020ec"
    );
    let b = raw_bytes_hex(&m, "0x6f1020ec");
    assert_eq!(b.len(), len as usize, "40B");
    let at = |station: u32| (station - base) as usize;
    let le32 = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    // 臂前序 epilogue：MOV EAX,[EBP-4]/MOV ESP,EBP/POP EBP/RET。
    assert_eq!(FACTORY_PREV_RET_STATION, 0x6f102_0f5);
    assert_eq!(
        &b[at(0x6f102_0ef)..at(FACTORY_PREV_RET_STATION) + 1],
        &[0x8b, 0x45, 0xfc, 0x8b, 0xe5, 0x5d, 0xc3],
        "臂前序 epilogue 7B"
    );
    // CMP EAX,'amp^'（3d＋imm32）。
    let i = at(FACTORY_CMP_PRIMARY_STATION);
    assert_eq!(b[i], 0x3d, "CMP EAX,imm32 opcode");
    assert_eq!(le32(i + 1), DEFAULT_FEATURE_PRIMARY, "主键 imm32");
    // JNE rel8 → 键对不命中落点。
    let i = at(FACTORY_JNE_PRIMARY_STATION);
    assert_eq!(&b[i..i + 2], &[0x75, 0x1b], "JNE +0x1b");
    let miss_primary = FACTORY_JNE_PRIMARY_STATION + 2 + u32::from(b[i + 1]);
    // CMP [ECX+4],'rmp^'（81 /0 disp8 imm32）。
    let i = at(FACTORY_CMP_SECONDARY_STATION);
    assert_eq!(&b[i..i + 3], &[0x81, 0x79, 0x04], "CMP [ECX+4],imm32");
    assert_eq!(le32(i + 3), DEFAULT_FEATURE_SECONDARY, "伴键 imm32");
    let i = at(FACTORY_JNE_SECONDARY_STATION);
    assert_eq!(&b[i..i + 2], &[0x75, 0x12], "JNE +0x12");
    let miss_secondary = FACTORY_JNE_SECONDARY_STATION + 2 + u32::from(b[i + 1]);
    assert_eq!(
        (miss_primary, miss_secondary),
        (FACTORY_MISS_TARGET, FACTORY_MISS_TARGET),
        "两 JNE 同指不命中落点（rel8 自 raw 字节解码）"
    );
    assert_eq!(FACTORY_MISS_TARGET, 0x6f102_118);
    // PUSH EDX / MOV EDX,ECX / LEA ECX,[EBP-4]。
    assert_eq!(b[at(FACTORY_PUSH_ARM_STATION)], 0x52, "PUSH EDX");
    assert_eq!(
        &b[at(FACTORY_MOV_EDX_CTX_STATION)..at(FACTORY_MOV_EDX_CTX_STATION) + 2],
        &[0x8b, 0xd1],
        "MOV EDX,ECX"
    );
    assert_eq!(
        &b[at(FACTORY_LEA_OUT_STATION)..at(FACTORY_LEA_OUT_STATION) + 3],
        &[0x8d, 0x4d, 0xfc],
        "LEA ECX,[EBP-4]"
    );
    // CALL rel32 → 目标独立解码（next＋rel32）。
    let i = at(FACTORY_CALL_STATION);
    assert_eq!(b[i], 0xe8, "CALL rel32 opcode");
    let rel = i32::from_le_bytes([b[i + 1], b[i + 2], b[i + 3], b[i + 4]]);
    assert_eq!(rel, FACTORY_CALL_REL32, "rel32=−39681");
    let target = FACTORY_CALL_STATION
        .wrapping_add(5)
        .wrapping_add(rel as u32);
    assert_eq!(target, FN_REGION_POOL_TAKE, "CALL 目标＝池取原语");
    assert_eq!(
        FACTORY_DUAL_KEY_SITE, FACTORY_CALL_STATION,
        "E-0250G 臂站 const join"
    );
    // 调用后出参装载 MOV EAX,[EBP-4]。
    assert_eq!(
        &b[at(FACTORY_OUT_LOAD_STATION)..at(FACTORY_OUT_LOAD_STATION) + 3],
        &[0x8b, 0x45, 0xfc],
        "MOV EAX,[EBP-4]"
    );
    assert_eq!(FACTORY_CALL_STATION + 5, FACTORY_OUT_LOAD_STATION);
    // 站序＋键对字面（'amp^'/'rmp^'）。
    let order = [
        FACTORY_PREV_RET_STATION,
        FACTORY_CMP_PRIMARY_STATION,
        FACTORY_JNE_PRIMARY_STATION,
        FACTORY_CMP_SECONDARY_STATION,
        FACTORY_JNE_SECONDARY_STATION,
        FACTORY_PUSH_ARM_STATION,
        FACTORY_MOV_EDX_CTX_STATION,
        FACTORY_LEA_OUT_STATION,
        FACTORY_CALL_STATION,
        FACTORY_OUT_LOAD_STATION,
    ];
    assert!(order.windows(2).all(|w| w[0] < w[1]), "臂站严格升序");
    let fourcc = |v: u32| String::from_utf8(v.to_le_bytes().to_vec()).unwrap();
    assert_eq!(
        (
            fourcc(DEFAULT_FEATURE_PRIMARY),
            fourcc(DEFAULT_FEATURE_SECONDARY),
        ),
        ("amp^".to_string(), "rmp^".to_string()),
        "键对字面"
    );
}

/// K6：geom_region max+1 站 i32::MAX 格界裁决（R237 审计注记→R238 消费窗
/// 注释级裁决）——`FUN_6f052f30` 移位形像集的结构分割穷举：
/// ①512 个 (sign, exp) 类×采样尾数上产品核≡测试内独立参照、像不含
/// i32::MAX、`saturating_add(1)`≡`wrapping_add(1)`；②每类端点极值/倍数性
/// 精确核；③边界事实（2^31 以下正侧最大输出 0x7FFFFF80）；④产品
/// `region_rect_cell_bounds` 于该角的实值；⑤裁决落注红线（行为维持）。
#[test]
fn k6_cell_bounds_plus_one_i32max_ruling() {
    // ① 类分割穷举（512 类×8197 采样＝4,196,864 点）。
    let mut checked = 0u64;
    for sign in [0u32, 1] {
        for e in 0u32..256 {
            let mut mants: Vec<u32> = (0..(1u32 << 23)).step_by(1024).collect();
            for m in [1u32, 2, 0x3f_ffff, 0x7f_fffe, 0x7f_ffff] {
                if !mants.contains(&m) {
                    mants.push(m);
                }
            }
            for mant in mants {
                let v = (sign << 31) | (e << 23) | mant;
                let p = trunc_from_bits(v);
                assert_eq!(p, trunc_ref(v), "FUN_6f052f30 移位形 bits={v:#010x}");
                assert_ne!(p, i32::MAX, "像集不含 i32::MAX bits={v:#010x}");
                assert_eq!(
                    p.saturating_add(1),
                    p.wrapping_add(1),
                    "+1 两形恒等 bits={v:#010x}"
                );
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 512 * 8197, "512 类×8197 采样");
    // ② 每类端点即极值的精确核（SHR 支单调→端点即界；SHL 支 2^sh 倍数）。
    for sign in [0u32, 1] {
        for e in 0x7fu32..=0xff {
            let c = 0x96i32 - e as i32;
            let ends = [
                (sign << 31) | (e << 23),
                (sign << 31) | (e << 23) | 0x7f_ffff,
            ];
            if c >= 0 {
                // SHR 支（exp∈[0x7f,0x96]）：|out| ≤ 0xFFFFFF>>c < 2^24。
                for v in ends {
                    let r = trunc_ref(v);
                    assert!(r.unsigned_abs() < (1 << 24), "SHR 支界 bits={v:#010x}");
                    assert_eq!(trunc_from_bits(v), r);
                }
            } else {
                let sh = (-c) as u32;
                if sh >= 32 {
                    for v in ends {
                        assert_eq!(trunc_ref(v), 0, "sh≥32 类 m=0");
                        assert_eq!(trunc_from_bits(v), 0);
                    }
                } else {
                    // SHL 支（sh≥1）：±((m0<<sh) mod 2^32) 恒为 2^sh 倍数→恒偶。
                    let modulus = 1u32 << sh;
                    for v in ends {
                        assert_eq!(
                            trunc_ref(v) as u32 % modulus,
                            0,
                            "SHL 支 2^{sh} 倍数 bits={v:#010x}"
                        );
                    }
                }
            }
        }
    }
    // ③ 边界事实。
    assert_eq!(
        trunc_from_bits(0x4EFF_FFFF),
        0x7FFF_FF80,
        "2^31 以下正侧最大输出（exp=157 尾数全 1）"
    );
    assert_eq!(
        trunc_from_bits(0x4EFF_FFFF).wrapping_add(1),
        0x7FFF_FF81,
        "+1 无回绕（引擎 LEA [EDI+1] 同值）"
    );
    assert_eq!(
        trunc_from_bits(0x4F00_0000),
        i32::MIN,
        "2^31→移位回绕形 i32::MIN"
    );
    assert_eq!(
        trunc_from_bits(0x4F00_0000).saturating_add(1),
        trunc_from_bits(0x4F00_0000).wrapping_add(1),
        "+1 两形同值"
    );
    // ④ 产品承载：量化链顶值→max+1 站实值（soft_sub(v,0)→flush_div32→
    //    floor→trunc→+1）。div32 前位型＝顶值位型指数 +5（机械推导：
    //    0x4EFFFFFF+(5<<23)=0x517FFFFF，尾数进位自然入指数——不手算）。
    let top_bits = 0x4EFF_FFFFu32;
    let v = f32::from_bits(top_bits.wrapping_add(5 << 23));
    assert_eq!(v.to_bits(), 0x517F_FFFF, "div32 前位型");
    let (q, _) = world_to_region_cell(v, 0.0, 0.0, 0.0);
    assert_eq!(q, 0x7FFF_FF80, "量化链顶值");
    let rect = RectRecord {
        min_y: 0.0,
        min_x: 0.0,
        max_y: 0.0,
        max_x: v,
        destroy_requested: false,
    };
    assert_eq!(
        region_rect_cell_bounds(rect, 0.0, 0.0),
        (0, 0, 0x7FFF_FF81, 1),
        "max+1 站实值（钳制臂不触发）"
    );
    // ⑤ 裁决落注红线：注释在档、行为维持 saturating_add(1)；引擎核形锚在档。
    let src = String::from_utf8(read_evidence(
        "crates/war3/src/world_runtime/player_trig_geom/geom_region.rs",
    ))
    .unwrap();
    for tok in [
        "max+1 站 i32::MAX 格界裁决",
        "该操作数位级不可达",
        "`saturating_add(1)` ≡",
        "位级不可达」（勘正候选归取证窗）",
        "c1.saturating_add(1), r1.saturating_add(1)",
    ] {
        assert!(src.contains(tok), "geom_region 裁决落注缺 token：{tok}");
    }
    assert!(
        String::from_utf8(read_evidence("docs/evidence/e0269.md"))
            .unwrap()
            .contains("**FUN_6f052f30（float→定点 int，Sin/Cos 归约子核）asm 全录**"),
        "E-0269 FUN_6f052f30 asm 全录在档"
    );
}

// ── L 节：WSIM-EV8（R239）WS26/WS27 定谳＋WSIM-EV8B（R240）增量消费＋(l) 队
//    内容注册面→执行域接线验收（WSIM-W6 纯消费写码窗 R241，2026-12-11；权威
//    面=e0231.md 增补 WS26/WS27＋增补 R240；摘要=e0231-ev8-static.txt 56/56
//    ＋e0231-ev8b-static.txt 82/82 双跑同哈希；raw 四件 ws16p/q/r/s sha256
//    钉值——asm 逐站 token、列表型 callers 全解、read_bytes 独立小端解码、
//    search_bytes 负普查；期望不经产品代码。任务③对账：四件 ws16p–s job＝
//    并行取证窗 WSIM-EV8B R240 作业，其登记面与本窗开工 raw 对读逐面双跑
//    互证＝零重复登记、零卷入其件；新件 request_queue.rs＝R240 判定升级
//    「机制层静态闭合可达」的机制层闭合项落码，命名面/tick 路钩接不承载；
//    零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读） ──

use war3::script_runtime::tick_exec::va as tick_exec_va;
use war3::script_runtime::trigger_events::va as trigger_va;
use war3::world_runtime::world_sim_sub::async_idle::{
    FN_POP_CORE, FN_REARM_F3, FN_SIFT_UP_F2, FN_SIFT_UP_F3,
};
use war3::world_runtime::world_sim_sub::dispatch48::{
    CBH_PO_BEHAVIOR_SLOT18, CBH_PO_PROJECTILE_SLOT18, VFT_CBH_PO_PROJECTILE,
};
use war3::world_runtime::world_sim_sub::region_pool_inner;
use war3::world_runtime::world_sim_sub::region_pool_inner::{
    FN_HANDLE_ALLOC_AUTO, FN_HANDLE_ALLOC_PROBE, FN_QUERY_DISPATCH_INNER,
    FN_QUERY_FAMILY_TAIL_GATE, FN_QUERY_SOFTMUL, HANDLE_ALLOC_CALLERS,
    HANDLE_ALLOC_NEG_CAST_STATIONS, HANDLE_ALLOC_NEG_TABLE_SLOTS, HANDLE_ALLOC_POS_TABLE_SLOTS,
    HANDLE_REREGISTER_CALLERS, HANDLE_REREGISTER_SIZE, HANDLE_REREGISTER_STATIONS,
    QUERY_CELL_BOUNDS_CALLER_COUNT, QUERY_FAMILY_TEN, QUERY_SOFTMUL_CROSS_STATIONS,
    QUERY_SOFTMUL_SIZE,
};
use war3::world_runtime::world_sim_sub::request_queue;
use war3::world_runtime::world_sim_sub::request_queue::{
    dequeue_pool_free_tail, fire_gate_decision, prov_far_due, FireGateOutcome, QueuePoolView,
    CBH_PO_PROJECTILE_VT0C_CROSS, COMP_ENQUEUE_ZERO_CELL, COMP_ENQUEUE_ZERO_CELL_CALLERS,
    COMP_MIRROR_SIBLING, COMP_MIRROR_SIBLING_CALLERS, COMP_SIFT_UP, COMP_SIFT_UP_CALLERS,
    CSI_REQUEST_NODE_HEADER_BYTES, CSI_REQUEST_POOL_ALLOC_CTX_SLOT,
    CSI_REQUEST_POOL_FREE_HEAD_SLOT, CSI_REQUEST_POOL_INUSE_COUNT_SLOT, CSI_REQUEST_SLOT_DUE,
    CSI_REQUEST_SLOT_FLAGS, CSI_REQUEST_SLOT_OBJECT, CSI_REQUEST_SLOT_QUEUE, ENTRY_FLAG_IN_HEAP,
    ENTRY_FLAG_PERIODIC, ENTRY_FLAG_SUPPRESS, F1_DISPATCH_JOIN, F1_FIRE_JOIN, F3_COMP_SLOT18_JOIN,
    F4_DISPATCH_JOIN, FIRE_GATE_FAMILIES, FIRE_GATE_WORD_GATE_OFFSET, FN_INSERT_WRAPPER_F1_ORPHAN,
    FN_INSERT_WRAPPER_F2, FN_INSERT_WRAPPER_F3, FN_PROV_ENQUEUE, FN_PROV_ENQUEUE_SELECT,
    FN_PROV_INSERT_PRIMITIVE, HANDLE_BIT31_IMM_FORM_PATTERNS, INSERT_FLAGS_CLEAR_MASK,
    INSERT_FLAGS_SET, INSERT_WRAPPER_F1_ORPHAN_SIZE, MOTION_MANAGER, PROV_ENQUEUE_EPS_CELL,
    PROV_FAR_DUE_THRESHOLD_CELL, PROV_INSERT_CALLERS, PROV_OBJECT_SLOT_FILL_STATIONS,
    PROV_OLD_ENTRY_SLOT, PROV_PERIOD_FLAG_SLOT, PROV_POOL_TAG, PROV_PRODUCER_FORMS,
    PROV_STATIC_LANE_FAR_OFFSETS,
};

const SHA_SUMMARY_EV8: &str = "a917803311b270b29f17c7da21bbcd275cf7e10eacae10593e9ce80fd36a5012";
const SHA_PROBE_EV8: &str = "b51ac4723758347ef2961ea521327c6a11bdff1ada8292531075259e55ac0966";
const SHA_SUMMARY_EV8B: &str = "d6b6ae0623e77549a712f63457d74b72ab828d5fac02fda7734a9d10987a5e97";
const SHA_PROBE_EV8B: &str = "394440ed971cd40c514f4500f334acfa7deca6b730ffa5de4ca9623bcd8c0f5e";
const SUMMARY_PATH_EV8: &str = "evidence/summaries/e0231-ev8-static.txt";
const SUMMARY_PATH_EV8B: &str = "evidence/summaries/e0231-ev8b-static.txt";
const RAW_P: &str = "evidence/raw/out-20261211131253-ws16p-ev8a-handledomain-7xfa.json";
const RAW_Q: &str = "evidence/raw/out-20261211131258-ws16q-ev8b-lqueue-reg-lp1i.json";
const RAW_R: &str = "evidence/raw/out-20261211131655-ws16r-ev8c-regface-id-axqx.json";
const RAW_S: &str = "evidence/raw/out-20261211132553-ws16s-ev8d-provhosts-ja5q.json";
/// WSIM-EV8B raw 四件 LF 归一 sha256（P 句柄域双体／Q (l) 队注册面／R 注册面
/// id＋三生产方／S 六生产方＋0x6f036490）——本窗开工独立复算＝EV8B 探针 §I
/// PIN 行双跑互证（e0231.md 行文「ws16s 2d107720」＝其窗手抄笔误，以探针
/// PIN 行 7181c7ca 为准——勘误候选归其窗）。
const SHA_RAW_P: &str = "b0f348162c55ec89c9b17c5ed063bd61c3d8d6c321b4500a85183dd984df83aa";
const SHA_RAW_Q: &str = "fc911637c7e81c827bb63481007cff9ee4b9e69933d8818fbc362ec9e9f91214";
const SHA_RAW_R: &str = "ae6f7de3dbd82a2782e4a5ab7ae74139201bd35da24904f8961add0527b67d79";
const SHA_RAW_S: &str = "7181c7cadc7efa7a0a53075cc6f154aeb4abf913c6da5b686cd5896425a379cf";

fn ev8_raw(path: &str, sha: &str) -> String {
    let bytes = read_evidence(path);
    assert_eq!(sha256_lf_hex(&bytes), sha, "WSIM-EV8B raw 钉值 {path}");
    String::from_utf8(bytes).unwrap()
}

/// L0：两摘要＋两探针＋四 raw 钉值全链（EV8 56/56／EV8B 82/82 双跑同哈希；
/// raw 钉值＝本窗独立复算与 EV8B 探针 §I PIN 行对合——双窗双跑互证）。
#[test]
fn l0_ev8_ev8b_summary_probe_raw_pins() {
    let bytes = read_evidence(SUMMARY_PATH_EV8);
    assert_eq!(sha256_lf_hex(&bytes), SHA_SUMMARY_EV8, "EV8 摘要钉值");
    let bytes = read_evidence(SUMMARY_PATH_EV8B);
    assert_eq!(sha256_lf_hex(&bytes), SHA_SUMMARY_EV8B, "EV8B 摘要钉值");
    let bytes = read_evidence("evidence/parsers/probe_e0231ev8_static.py");
    assert_eq!(sha256_lf_hex(&bytes), SHA_PROBE_EV8, "EV8 探针钉值");
    let bytes = read_evidence("evidence/parsers/probe_e0231ev8b_static.py");
    assert_eq!(sha256_lf_hex(&bytes), SHA_PROBE_EV8B, "EV8B 探针钉值");
    for (path, sha) in [
        (RAW_P, SHA_RAW_P),
        (RAW_Q, SHA_RAW_Q),
        (RAW_R, SHA_RAW_R),
        (RAW_S, SHA_RAW_S),
    ] {
        ev8_raw(path, sha);
    }
    // 摘要自检计数行（56/56 与 82/82——摘要文本 token 机械核）。
    let ev8 = String::from_utf8(read_evidence(SUMMARY_PATH_EV8)).unwrap();
    assert!(ev8.contains("56"), "EV8 摘要 56 自检计数 token");
    let ev8b = String::from_utf8(read_evidence(SUMMARY_PATH_EV8B)).unwrap();
    assert!(ev8b.contains("82"), "EV8B 摘要 82 自检计数 token");
}

/// L1：WS26ⓐ 定谳——FUN_6f0fa2d0 三出口全递增 [池+0x18]＝池取请求总次数
/// （不分成败）。raw ws16n（EV7 在库件，K 节钉值复用）asm 逐站：失败支
/// `0x6f0fa2f4: JZ 0x6f0fa30c`／共用尾 `0x6f0fa30c: INC [ESI+0x18]`／新建支
/// `0x6f0fa2fb: INC`＝三出口对合；产品注记 token 落档。
#[test]
fn l1_ws26a_fail_branch_counts_all_exits() {
    assert_eq!(
        POOL_TAKE_SIMPLE_FAIL_TEST_STATIONS,
        [0x6f0f_a2ef, 0x6f0f_a2f2, 0x6f0f_a2f4],
        "失败支三站 LEA/TEST/JZ"
    );
    assert_eq!(
        POOL_TAKE_SIMPLE_COUNT_STATIONS,
        [0x6f0f_a2fb, 0x6f0f_a30c],
        "计数站对：新建支／共用尾"
    );
    let json = ev8_raw(
        "evidence/raw/out-20261211111436-ws16n-ev7c-vt0c-return-0tr2.json",
        SHA_RAW_N,
    );
    let asm = raw_asm_lines(&json, "0x6f0fa2d0: PUSH EBP");
    let joined = asm.join("\n");
    for tok in [
        "0x6f0fa2f4: JZ 0x6f0fa30c",
        "0x6f0fa2fb: INC dword ptr [ESI + 0x18]",
        "0x6f0fa30c: INC dword ptr [ESI + 0x18]",
        "0x6f0fa307: MOV EAX, dword ptr [EDI]",
        "0x6f0fa304: RET 0x4",
        "0x6f0fa315: RET 0x4",
    ] {
        assert!(
            joined.contains(tok),
            "ws16n FUN_6f0fa2d0 asm 缺 token：{tok}"
        );
    }
    let src = String::from_utf8(read_evidence(
        "crates/war3/src/world_runtime/world_sim_sub/region_pool_inner.rs",
    ))
    .unwrap();
    for tok in [
        "三条出口（新建成功",
        "freelist 弹出 fall-through／分配失败支站",
        "池取请求总次数（不分成败）",
        "非「成功借出计数」",
    ] {
        assert!(
            src.contains(tok),
            "region_pool_inner WS26ⓐ 定谳落注缺 token：{tok}"
        );
    }
}

/// L2：WS26ⓑ 定谳＋R240 体级勘正——FUN_6f1a79b0＝序号补配体（54B；按
/// [obj+0x14] 句柄符号位选 DAT_6fbe40a8+0x54/+0x50 计数器后置递增写
/// [obj+0x18]；站表八站 raw asm 逐行对拍；单站 0x6f1a7720 双进站调用语义；
/// callers 恰一＝绑定体私有；「序号计数器分配非表再登记」注释级落注）。
#[test]
fn l2_ws26b_reregister_seq_alloc_body() {
    assert_eq!(FN_HANDLE_REREGISTER, 0x6f1a_79b0);
    assert_eq!(HANDLE_REREGISTER_SIZE, 54, "体长 54B");
    assert_eq!(HANDLE_REREGISTER_CALL_STATION, 0x6f1a_7720, "单调用站");
    assert_eq!(HANDLE_REREGISTER_CALLERS, [FN_HANDLE_BIND], "callers 恰一");
    assert_eq!(
        HANDLE_REREGISTER_STATIONS,
        [
            0x6f1a_79b3,
            0x6f1a_79ba,
            0x6f1a_79c3,
            0x6f1a_79c9,
            0x6f1a_79cd,
            0x6f1a_79d8,
            0x6f1a_79db,
            0x6f1a_79e1
        ],
        "序号补配体八站"
    );
    let json = ev8_raw(RAW_P, SHA_RAW_P);
    let asm = raw_asm_lines(&json, "0x6f1a79b0: PUSH EDI");
    let joined = asm.join("\n");
    for tok in [
        "0x6f1a79b3: TEST dword ptr [EDI + 0x14], 0x80000000",
        "0x6f1a79ba: JZ 0x6f1a79d2",
        "0x6f1a79c3: MOV EDX, dword ptr [ESI + 0x54]",
        "0x6f1a79c9: MOV dword ptr [ESI + 0x54], EAX",
        "0x6f1a79cd: MOV dword ptr [EDI + 0x18], EDX",
        "0x6f1a79d8: MOV ECX, dword ptr [EDX + 0x50]",
        "0x6f1a79db: LEA EAX, [ECX + 0x1]",
        "0x6f1a79de: MOV dword ptr [EDX + 0x50], EAX",
        "0x6f1a79e1: MOV dword ptr [EDI + 0x18], ECX",
    ] {
        assert!(
            joined.contains(tok),
            "ws16p FUN_6f1a79b0 asm 缺 token：{tok}"
        );
    }
    // callers 列表（raw 列表序 [4]=0x6f1a79b0）。
    let lists = raw_string_lists(&json);
    assert_eq!(
        lists[0],
        vec!["0x6f1a76f0"],
        "FUN_6f1a79b0 callers 恰绑定体"
    );
    // 注释级裁决落注（R240 路由「归消费窗注释级」＝R241 本窗落定）。
    let src = String::from_utf8(read_evidence(
        "crates/war3/src/world_runtime/world_sim_sub/region_pool_inner.rs",
    ))
    .unwrap();
    for tok in [
        "序号计数器分配非表再登记",
        "归消费窗注释级＝R241 本注落定",
        "常量名锚定调用点语义（复登记），体级读法以本注为准",
    ] {
        assert!(
            src.contains(tok),
            "region_pool_inner WS26ⓑ 勘正落注缺 token：{tok}"
        );
    }
    // 计数器槽双消费者注记（句柄表单例 +0x50/+0x54）。
    assert_eq!(HANDLE_TABLE_POS_COUNTER_SLOT, 0x50);
    assert_eq!(HANDLE_TABLE_NEG_COUNTER_SLOT, 0x54);
    assert!(
        src.contains("**第二消费者**＝序号补配体"),
        "计数器槽双消费者注记缺位"
    );
}

/// L3：R240 FUN_6f1ae1c0 体级——句柄分配原语两域表（正 {+0x40,+0x48}／负
/// {+0x20,+0x44,+0x4c}；key=−1 自动 arg2 选域；负域剥位 AND 0x7fffffff／
/// 返回 OR 0x80000000 铸位站 0x6f1ae1e9/0x6f1ae222；内原语 0x6f1ae160 查占/
/// 0x6f1ae240 自动分配；RET 0xc×4；callers 恰绑定体）。−2 键支＝负域自动
/// 句柄与 WS24 描述符律对合。
#[test]
fn l3_handle_alloc_two_domain_tables() {
    assert_eq!(FN_HANDLE_ALLOC, 0x6f1a_e1c0);
    assert_eq!(HANDLE_ALLOC_POS_TABLE_SLOTS, [0x40, 0x48], "正域表槽对");
    assert_eq!(
        HANDLE_ALLOC_NEG_TABLE_SLOTS,
        [0x20, 0x44, 0x4c],
        "负域表槽三元"
    );
    assert_eq!(
        HANDLE_ALLOC_NEG_CAST_STATIONS,
        [0x6f1a_e1e9, 0x6f1a_e222],
        "负域返回铸位站对"
    );
    assert_eq!(FN_HANDLE_ALLOC_PROBE, 0x6f1a_e160, "查占内原语");
    assert_eq!(FN_HANDLE_ALLOC_AUTO, 0x6f1a_e240, "自动分配内原语");
    assert_eq!(HANDLE_ALLOC_CALLERS, [FN_HANDLE_BIND], "callers 恰绑定体");
    assert_eq!(
        HANDLE_ALLOC_CALL_STATIONS,
        [0x6f1a_7716, 0x6f1a_772f, 0x6f1a_7753],
        "绑定体三调用站"
    );
    let json = ev8_raw(RAW_P, SHA_RAW_P);
    let asm = raw_asm_lines(&json, "0x6f1ae1c0: PUSH EBP");
    let joined = asm.join("\n");
    for tok in [
        "0x6f1ae1c6: CMP EAX, -0x1",
        "0x6f1ae1cf: AND EAX, 0x7fffffff",
        "0x6f1ae1e4: CALL 0x6f1ae160",
        "0x6f1ae1e9: OR EAX, 0x80000000",
        "0x6f1ae1ff: CALL 0x6f1ae160",
        "0x6f1ae208: CMP dword ptr [EBP + 0xc], 0x0",
        "0x6f1ae21d: CALL 0x6f1ae240",
        "0x6f1ae222: OR EAX, 0x80000000",
        "0x6f1ae237: CALL 0x6f1ae240",
    ] {
        assert!(
            joined.contains(tok),
            "ws16p FUN_6f1ae1c0 asm 缺 token：{tok}"
        );
    }
    assert_eq!(
        joined.matches("RET 0xc").count(),
        4,
        "RET 0xc 恰四站（四支各一）"
    );
    let lists = raw_string_lists(&json);
    assert_eq!(
        lists[1],
        vec!["0x6f1a76f0"],
        "FUN_6f1ae1c0 callers 恰绑定体"
    );
}

/// L4：WS26ⓒ 定谳＋R240 普查收口——FUN_6f041860＝四分量逐元素软乘原语
/// （120B；callers 恰 16＝读方族十函数 10/10＋prov/comp 六站＝汇聚原语非
/// 分发站）；FUN_6f041c60 全族直调（callers 恰 19）；FUN_6f041940＝族私有
/// 尾站（callers 恰＝十函数本身；rect 合法门→FUN_6f041e30 下发）。
#[test]
fn l4_ws26c_softmul_and_convergence_census() {
    assert_eq!(FN_QUERY_SOFTMUL, 0x6f04_1860);
    assert_eq!(QUERY_SOFTMUL_SIZE, 120, "软乘原语 120B");
    assert_eq!(
        QUERY_CELL_BOUNDS_CALLER_COUNT, 19,
        "格域换算原语 callers 恰 19"
    );
    assert_eq!(FN_QUERY_FAMILY_TAIL_GATE, 0x6f04_1940, "族私有尾站");
    assert_eq!(FN_QUERY_DISPATCH_INNER, 0x6f04_1e30, "尾站下发内层");
    let family10 = QUERY_MGR_GETTER_CALLERS
        .iter()
        .take(10)
        .copied()
        .collect::<Vec<u32>>();
    assert_eq!(
        QUERY_FAMILY_TEN,
        family10.as_slice(),
        "十函数族=getter callers 前 10"
    );
    let json = ev8_raw(RAW_P, SHA_RAW_P);
    let lists = raw_string_lists(&json);
    // callers 列表序 [6]=0x6f041860（16 站）／[7]=0x6f041940（10 站）。
    let mut softmul_expected = family10.clone();
    softmul_expected.extend_from_slice(&QUERY_SOFTMUL_CROSS_STATIONS);
    let softmul_raw: Vec<String> = lists[2].iter().map(|s| s.to_lowercase()).collect();
    let softmul_expect: Vec<String> = softmul_expected.iter().map(|x| format!("{x:#x}")).collect();
    assert_eq!(
        softmul_raw, softmul_expect,
        "FUN_6f041860 callers 恰 16（族 10＋旁站 6）"
    );
    let tail_raw: Vec<String> = lists[3].iter().map(|s| s.to_lowercase()).collect();
    let tail_expect: Vec<String> = QUERY_FAMILY_TEN.iter().map(|x| format!("{x:#x}")).collect();
    assert_eq!(tail_raw, tail_expect, "FUN_6f041940 callers 恰＝十函数族");
    // 尾站体：rect 合法门→FUN_6f041e30 下发（伪码 token）。
    assert!(
        json.contains("FUN_6f041e30(iVar2,piVar3)"),
        "尾站下发站伪码 token"
    );
    // 软乘原语 asm：RET 0x4／四站 CALL 0x6f0527e0。
    let asm = raw_asm_lines(&json, "0x6f041860: PUSH EBP");
    let joined = asm.join("\n");
    assert_eq!(joined.matches("CALL 0x6f0527e0").count(), 4, "四站软乘");
    assert!(joined.contains("0x6f0418d5: RET 0x4"), "RET 0x4 出参形");
}

/// L5：三族 fire 门站表 join——族号=WS10/WS12 全景同序；fire 门=WS3_FIRE_CHAIN
/// fire 列（族1=tick_exec va FN_FAMILY1_FIRE 同址）＋弹环=WS12_LANE_BODIES
/// 弹环列＋族2/3 pop core/重插臂/sift-up=async_idle 同址 join＋族1 vt 槽3/
/// 族2/3 vt 槽18＋族1 执行域=CTriggerWar3 分发站 join＋族4 直调 join。
#[test]
fn l5_fire_gate_families_single_source_joins() {
    let fire = WS3_FIRE_CHAIN;
    let lanes = WS12_LANE_BODIES;
    for i in 0..3usize {
        assert_eq!(
            FIRE_GATE_FAMILIES[i].fire_gate, fire[i].2,
            "fire 门列 join（族{i}）"
        );
        assert_eq!(
            FIRE_GATE_FAMILIES[i].pop_loop, lanes[i].2,
            "弹环列 join（族{i}(l)）"
        );
    }
    assert_eq!(FIRE_GATE_FAMILIES[0].fire_gate, 0x6f03_70f0);
    assert_eq!(FIRE_GATE_FAMILIES[0].vt_dispatch_offset, 0x0c, "族1=vt 槽3");
    assert_eq!(FIRE_GATE_FAMILIES[0].pop_core, 0x6f03_1fc0);
    assert_eq!(FIRE_GATE_FAMILIES[0].reinsert_arm, 0x6f03_6450);
    assert_eq!(FIRE_GATE_FAMILIES[0].sift_up_core, 0x6f03_2650);
    assert_eq!(FIRE_GATE_FAMILIES[1].fire_gate, 0x6f03_7190);
    assert_eq!(
        FIRE_GATE_FAMILIES[1].vt_dispatch_offset, 0x48,
        "族2=vt 槽18"
    );
    assert_eq!(
        FIRE_GATE_FAMILIES[1].pop_core, FN_POP_CORE,
        "族2 pop core=async_idle 同址"
    );
    assert_eq!(
        FIRE_GATE_FAMILIES[1].reinsert_arm, FN_REARM_F2,
        "族2 重插臂 join"
    );
    assert_eq!(
        FIRE_GATE_FAMILIES[1].sift_up_core, FN_SIFT_UP_F2,
        "族2 sift-up join"
    );
    assert_eq!(FIRE_GATE_FAMILIES[2].fire_gate, 0x6f03_7140);
    assert_eq!(
        FIRE_GATE_FAMILIES[2].pop_core, 0x6f03_20d0,
        "族3 pop core（ws16q callees）"
    );
    assert_eq!(
        FIRE_GATE_FAMILIES[2].reinsert_arm, FN_REARM_F3,
        "族3 重插臂 join"
    );
    assert_eq!(
        FIRE_GATE_FAMILIES[2].sift_up_core, FN_SIFT_UP_F3,
        "族3 sift-up join"
    );
    // ws16q 弹环 callees 双联：各=本族 pop core＋本族 fire 门（callers 封闭
    // 对偶面——raw 列表序 [5..7]=callees 0x6f035100/0x6f0351a0/0x6f035150）。
    let json = ev8_raw(RAW_Q, SHA_RAW_Q);
    let lists = raw_string_lists(&json);
    for i in 0..3usize {
        let expect = [
            format!("{:#x}", FIRE_GATE_FAMILIES[i].pop_core),
            format!("{:#x}", FIRE_GATE_FAMILIES[i].fire_gate),
        ];
        assert_eq!(lists[5 + i], expect, "弹环{i} callees 双联");
    }
    // 执行域 join（族1 分发站／族4 直调）。
    assert_eq!(
        F1_FIRE_JOIN,
        tick_exec_va::FN_FAMILY1_FIRE,
        "族1 fire join tick_exec"
    );
    assert_eq!(
        F1_DISPATCH_JOIN,
        trigger_va::FN_DISPATCH_STATION,
        "族1 分发站 join"
    );
    assert_eq!(F1_DISPATCH_JOIN, 0x6f27_b0b0, "CTriggerWar3 分发站");
    assert_eq!(
        F4_DISPATCH_JOIN,
        prmaps_patrol::FN_FAMILY4_DISPATCHER,
        "族4 直调 join"
    );
    assert_eq!(F4_DISPATCH_JOIN, 0x6f0f_a680);
}

/// L6：fire 门三旗决策行为核（FUN_6f037140 asm 逐位机械转录）——前门撤旗
/// （bit16）→不派发即出队；派发后周期（bit0）→复门撤旗重读（派发回调可置
/// 旗）；全过→重插臂。四结局全可达＋全输入面行为表。
#[test]
fn l6_fire_gate_decision_truth_table() {
    // 前门：撤旗已置＝不派发直接出队（MOVZX word[+0x12];NOT;TEST AL,1;JZ）。
    assert_eq!(
        fire_gate_decision(ENTRY_FLAG_SUPPRESS, ENTRY_FLAG_SUPPRESS),
        FireGateOutcome::SuppressedDequeue
    );
    // 派发后非周期＝出队（TEST AL,1;JZ）。
    assert_eq!(fire_gate_decision(0, 0), FireGateOutcome::DispatchedDequeue);
    // 派发回调置撤旗（周期位仍置）＝复门失败出队（SHR 0x10;NOT;TEST AL,1;JZ
    // ——引擎先判周期、后判撤旗；周期位已清时走周期臂）。
    assert_eq!(
        fire_gate_decision(0, ENTRY_FLAG_SUPPRESS),
        FireGateOutcome::DispatchedDequeue,
        "周期位清＝周期臂先败"
    );
    assert_eq!(
        fire_gate_decision(0, ENTRY_FLAG_PERIODIC | ENTRY_FLAG_SUPPRESS),
        FireGateOutcome::DispatchedCallbackSuppressedDequeue,
        "周期置＋回调置撤旗＝复门败"
    );
    // 周期 ∧ 未撤旗＝重插臂回注。
    assert_eq!(
        fire_gate_decision(0, ENTRY_FLAG_PERIODIC),
        FireGateOutcome::DispatchedRearm
    );
    assert_eq!(
        fire_gate_decision(0, ENTRY_FLAG_PERIODIC | ENTRY_FLAG_IN_HEAP),
        FireGateOutcome::DispatchedRearm,
        "bit17 在堆旗不参与门判"
    );
    // 高位噪声不越判（bit1..15/bit17..31 任意置位不影响三旗）。
    let noise = 0x7ffeu32 | 0xfffc_0000;
    assert_eq!(
        fire_gate_decision(
            noise & !ENTRY_FLAG_SUPPRESS,
            (noise & !ENTRY_FLAG_SUPPRESS) | ENTRY_FLAG_PERIODIC
        ),
        FireGateOutcome::DispatchedRearm
    );
    // 位形 join：word[+0x12] bit0 ＝ flags bit16（算术恒等——asm 两读同指）。
    assert_eq!(FIRE_GATE_WORD_GATE_OFFSET, 0x12);
    assert_eq!(0x12, 0x10 + 2);
    assert_eq!(
        ((1u32 << 16) >> 16) as u16,
        1,
        "flags bit16 → word[+0x12] bit0（旗 dword 高半算术）"
    );
}

/// L7：出队=池 free 回插尾段行为核（asm 四站 LEA ECX,[ESI-0x4]→MOV [ECX],旧头
/// →DEC [EDX+0x3c]→MOV [EDX+0x38],ECX 机械转录）：节点基=条目−4／旧头存入
/// 节点／头换节点／在用计数 −1（u32 回绕域同引擎 DEC）。
#[test]
fn l7_pool_free_tail_transcription() {
    let r = dequeue_pool_free_tail(
        QueuePoolView {
            free_head: 0x0f00,
            inuse_count: 3,
        },
        0x1000,
    );
    assert_eq!(r.node_addr, 0x0ffc, "节点基=条目−4");
    assert_eq!(r.stored_old_head, 0x0f00, "旧头存入节点");
    assert_eq!(r.new_free_head, 0x0ffc, "头换节点");
    assert_eq!(r.new_inuse_count, 2, "在用计数 −1");
    // 零计数回绕域＝引擎 DEC 形（产品转录同 u32 wrapping）。
    let r0 = dequeue_pool_free_tail(
        QueuePoolView {
            free_head: 0,
            inuse_count: 0,
        },
        0x8000_0004,
    );
    assert_eq!(r0.node_addr, 0x8000_0000);
    assert_eq!(r0.new_inuse_count, u32::MAX);
    assert_eq!(CSI_REQUEST_NODE_HEADER_BYTES, 4);
    assert_eq!(
        CSI_REQUEST_NODE_HEADER_BYTES,
        region_pool_inner::POOL_OBJECT_OFFSET_IN_NODE,
        "节点头域 4B=E-0115 join（池取原语返回=分配基+4 对合）"
    );
    assert_eq!(CSI_REQUEST_POOL_FREE_HEAD_SLOT, 0x38);
    assert_eq!(CSI_REQUEST_POOL_INUSE_COUNT_SLOT, 0x3c);
    assert_eq!(CSI_REQUEST_POOL_ALLOC_CTX_SLOT, 0x24);
}

/// L8：首入堆包装旗形＋族1 孤儿孪生体（R240 缺口2 收口）——旗形
/// `(flags&0xfffeffff)|0x20000` 机械核；FUN_6f036490 43B／callers=[]＝零直接
/// 引用站（ws16s raw callers 空列表＋info 43B）／伪码 due 键写+旗形+sift-up
/// 三 token；与 FUN_6f0fa2d0 孤儿判据同款。
#[test]
fn l8_insert_wrapper_flags_and_f1_orphan() {
    assert_eq!(FN_INSERT_WRAPPER_F2, 0x6f03_6570);
    assert_eq!(FN_INSERT_WRAPPER_F3, 0x6f03_6500);
    assert_eq!(FN_INSERT_WRAPPER_F1_ORPHAN, 0x6f03_6490);
    assert_eq!(INSERT_WRAPPER_F1_ORPHAN_SIZE, 43);
    // 旗形机械核（位 16 清/bit 17 置）。
    assert_eq!(INSERT_FLAGS_CLEAR_MASK, 0xfffe_ffff);
    assert_eq!(INSERT_FLAGS_SET, 0x2_0000);
    assert_eq!(INSERT_FLAGS_SET, ENTRY_FLAG_IN_HEAP, "入堆旗 join");
    for (flags, want) in [
        (0x1_0000u32, 0x2_0000),
        (0x0, 0x2_0000),
        (0x3_0001, 0x2_0001),
        (0x2_0001, 0x2_0001),
    ] {
        assert_eq!(
            (flags & INSERT_FLAGS_CLEAR_MASK) | INSERT_FLAGS_SET,
            want,
            "旗形核 flags={flags:#x}"
        );
    }
    let json = ev8_raw(RAW_S, SHA_RAW_S);
    // callers=[]＝零直接引用站（ws16s 唯一列表型 normalized_result＝callers
    // 0x6f036490，空表＝孤儿形）。
    let lists = raw_string_lists(&json);
    assert_eq!(lists.len(), 1, "ws16s 唯一列表型 callers");
    assert!(lists[0].is_empty(), "FUN_6f036490 callers 空＝孤儿形");
    // info 43B（体域 [0x6f036490,0x6f0364ba)）。
    assert!(
        json.contains("\"total_bytes\": 43"),
        "ws16s FUN_6f036490 info 43B"
    );
    // 伪码三 token：due 键写／旗形／族1 sift-up。
    for tok in ["FUN_6f032650(param_1)", "0xfffeffff", "0x20000"] {
        assert!(json.contains(tok), "ws16s FUN_6f036490 伪码缺 token：{tok}");
    }
}

/// L9：prov 排队体九生产方注册形表（R240 缺口1 收口）——表 body 集=ws16q
/// callers(0x6f109e40) 恰九全列表（序对合）；阈值分裂门 IEEE ≤ 形（等号→远
/// 域）；mgr 静道偏移对 =0x6fbc5fb0+0x1c/+0x24 算术对合。
#[test]
fn l9_prov_producer_forms_and_threshold() {
    let json = ev8_raw(RAW_Q, SHA_RAW_Q);
    let lists = raw_string_lists(&json);
    let enqueue_callers: Vec<String> = lists[0].iter().map(|s| s.to_lowercase()).collect();
    let form_bodies: Vec<String> = PROV_PRODUCER_FORMS
        .iter()
        .map(|f| format!("{:#x}", f.body))
        .collect();
    assert_eq!(
        enqueue_callers, form_bodies,
        "九生产方=callers 恰九全列表逐位"
    );
    assert_eq!(FN_PROV_ENQUEUE, 0x6f10_9e40);
    // 阈值分裂门：DAT_6fb59478 <= *param_1（等号→远域；NaN 域沿留不入向量）。
    assert_eq!(PROV_FAR_DUE_THRESHOLD_CELL, 0x6fb5_9478);
    assert!(prov_far_due(1.0, 0.5), "远 due");
    assert!(prov_far_due(0.5, 0.5), "等号→远域（<= 形）");
    assert!(!prov_far_due(0.4, 0.5), "近 due");
    // mgr 静道算术对合。
    assert_eq!(MOTION_MANAGER, motion_dispatch::MOTION_MANAGER);
    assert_eq!(MOTION_MANAGER, 0x6fbc_5fb0);
    assert_eq!(PROV_STATIC_LANE_FAR_OFFSETS, [0x1c, 0x24]);
    assert_eq!(0x6fbc_5fb0 + 0x1c, 0x6fbc_5fcc, "近道远支静道 1 算术");
    assert_eq!(0x6fbc_5fb0 + 0x24, 0x6fbc_5fd4, "近道远支静道 2 算术");
    // 表内形抽查（三枚代表：阈值孪生/内嵌道/钳值）。
    assert_eq!(
        PROV_PRODUCER_FORMS[3].form,
        request_queue::ProvLaneForm::ThresholdSplit {
            far_static_lane: 0x6fbc_5fcc
        },
        "FUN_6f10c440 阈值分裂·远支静道 1"
    );
    assert_eq!(
        PROV_PRODUCER_FORMS[8].form,
        request_queue::ProvLaneForm::ThresholdSplit {
            far_static_lane: 0x6fbc_5fd4
        },
        "FUN_6f10e450 阈值分裂·远支静道 2"
    );
    assert_eq!(
        PROV_PRODUCER_FORMS[2].form,
        request_queue::ProvLaneForm::EmbeddedLane(0x44),
        "FUN_6f10ad60 自道"
    );
    assert_eq!(
        PROV_PRODUCER_FORMS[7].form,
        request_queue::ProvLaneForm::ClampedLocal,
        "FUN_6f10e380 钳值"
    );
    assert_eq!(
        PROV_PRODUCER_FORMS[1].form,
        request_queue::ProvLaneForm::CallerParam,
        "FUN_6f045040 包装 API 直转"
    );
    // ws16r/ws16s 键值 token（'beg^'/'rel^'/'sig^'——语义名归沿留，位钉在册）。
    let r_json = ev8_raw(RAW_R, SHA_RAW_R);
    assert!(r_json.contains("0x5e626567"), "ws16r 'beg^' 键值 token");
    assert!(r_json.contains("0x200000"), "ws16r 刷新扇出 0x200000 窗");
    let s_json = ev8_raw(RAW_S, SHA_RAW_S);
    assert!(s_json.contains("0x5e72656c"), "ws16s 'rel^' 键值 token");
    assert!(s_json.contains("0x5e736967"), "ws16s 'sig^' 键值 token");
}

/// L10：条目/池槽布局 join（E-0250 事实W 单源零复制）＋prov 排队体/插入
/// 原语站面（R239 定谳）。
#[test]
fn l10_entry_layout_and_prov_stations() {
    assert_eq!(CSI_REQUEST_SLOT_DUE, motion_dispatch::ENTRY_OFF_DUE);
    assert_eq!(CSI_REQUEST_SLOT_DUE, 0x04);
    assert_eq!(CSI_REQUEST_SLOT_QUEUE, motion_dispatch::ENTRY_OFF_QUEUE);
    assert_eq!(CSI_REQUEST_SLOT_QUEUE, 0x0c);
    assert_eq!(CSI_REQUEST_SLOT_FLAGS, motion_dispatch::ENTRY_OFF_FLAGS);
    assert_eq!(CSI_REQUEST_SLOT_FLAGS, 0x10);
    assert_eq!(CSI_REQUEST_SLOT_OBJECT, motion_dispatch::ENTRY_OFF_COMP);
    assert_eq!(CSI_REQUEST_SLOT_OBJECT, 0x18);
    assert_eq!(ENTRY_FLAG_PERIODIC, motion_dispatch::ENTRY_FLAG_PERIODIC);
    assert_eq!(ENTRY_FLAG_SUPPRESS, motion_dispatch::ENTRY_FLAG_SUPPRESS);
    assert_eq!(ENTRY_FLAG_IN_HEAP, motion_dispatch::ENTRY_FLAG_IN_HEAP);
    // prov 排队体/插入原语站面。
    assert_eq!(FN_PROV_ENQUEUE_SELECT, 0x6f10_8da0, "选域体");
    assert_eq!(PROV_ENQUEUE_EPS_CELL, 0x6fb5_9394, "eps 钳 cell");
    assert_eq!(PROV_PERIOD_FLAG_SLOT, 0x4e, "prov 宿主周期旗槽");
    assert_eq!(PROV_OLD_ENTRY_SLOT, 0x1c, "prov 宿主旧条目槽");
    assert_eq!(FN_PROV_INSERT_PRIMITIVE, 0x6f10_aa60, "插入原语");
    assert_eq!(PROV_POOL_TAG, 0x6fb7_f040, "CSiRequest<CPrRelation> 池标签");
    assert_eq!(
        PROV_OBJECT_SLOT_FILL_STATIONS,
        [0x6f10_aaa7, 0x6f10_aaaa],
        "对象指针槽装填站对"
    );
}

/// L11：comp 普查与 vt+0x0c 三源互证——prov 插入原语 callers 恰 6 全列表／
/// comp 零元写站 callers 恰 1／镜像兄弟体恰 2／入堆核恰 4（ws16q 列表序
/// [1..4]）；族3 槽18 两类 join；CBhPoProjectile vt+0x0c=0x6f11f730 三源互证
/// （raw bytes 小端独立解码＝dispatch48 VFT+0xc 槽址＝motion_dispatch
/// COMP_VT_0C_RESET）。
#[test]
fn l11_comp_census_lists_and_vt0c_decode() {
    let json = ev8_raw(RAW_Q, SHA_RAW_Q);
    let lists = raw_string_lists(&json);
    assert_eq!(COMP_ENQUEUE_ZERO_CELL, 0x6f11_df40);
    assert_eq!(
        lists[1],
        COMP_ENQUEUE_ZERO_CELL_CALLERS
            .iter()
            .map(|x| format!("{x:#x}"))
            .collect::<Vec<_>>(),
        "FUN_6f11df40 callers 恰 1"
    );
    assert_eq!(
        lists[2],
        COMP_MIRROR_SIBLING_CALLERS
            .iter()
            .map(|x| format!("{x:#x}"))
            .collect::<Vec<_>>(),
        "FUN_6f11dfc0 callers 恰 2"
    );
    assert_eq!(
        lists[3],
        PROV_INSERT_CALLERS
            .iter()
            .map(|x| format!("{x:#x}"))
            .collect::<Vec<_>>(),
        "prov 插入原语 callers 恰 6 全列表"
    );
    assert_eq!(
        lists[4],
        COMP_SIFT_UP_CALLERS
            .iter()
            .map(|x| format!("{x:#x}"))
            .collect::<Vec<_>>(),
        "comp 入堆核 callers 恰 4"
    );
    // 族3 槽18 两类 join（dispatch48 单源）。
    assert_eq!(F3_COMP_SLOT18_JOIN, motion_dispatch::FN_VT48_TARGET);
    assert_eq!(
        F3_COMP_SLOT18_JOIN, CBH_PO_PROJECTILE_SLOT18,
        "CBhPoProjectile slot18=真体"
    );
    assert_eq!(
        CBH_PO_BEHAVIOR_SLOT18, 0x6f10_2770,
        "CBhPoBehavior slot18=ret 4 空桩"
    );
    // vt+0x0c 三源互证：raw read_bytes 小端独立解码＝VFT+0xc 槽址值＝单源值。
    let r_json = ev8_raw(RAW_R, SHA_RAW_R);
    let bytes = raw_bytes_hex(&r_json, "0x6f960b04");
    let decoded = u32::from_le_bytes(bytes.try_into().expect("4B"));
    assert_eq!(decoded, 0x6f11_f730, "read_bytes 30f7116f 小端解码");
    assert_eq!(VFT_CBH_PO_PROJECTILE + 0x0c, 0x6f96_0b04, "槽址=VFT+0xc");
    assert_eq!(
        CBH_PO_PROJECTILE_VT0C_CROSS,
        motion_dispatch::COMP_VT_0C_RESET
    );
    assert_eq!(CBH_PO_PROJECTILE_VT0C_CROSS, decoded, "三源同值");
    assert_eq!(COMP_SIFT_UP, 0x6f11_e410);
    assert_eq!(COMP_MIRROR_SIBLING, 0x6f11_dfc0);
}

/// L12：句柄域 bit31 立即形写方双形全域零普查（R240 §G；ws16q 七 OR 形＋
/// ws16r 七 MOV 形＝14 pattern 零命中）——登记面负结果：铸位源=句柄分配
/// 原语 OR 铸位＋ctor −1 哨兵（判读候选＝句柄域符号位）。
#[test]
fn l12_bit31_imm_form_zero_census() {
    assert_eq!(HANDLE_BIT31_IMM_FORM_PATTERNS, 14);
    let q = ev8_raw(RAW_Q, SHA_RAW_Q);
    let r = ev8_raw(RAW_R, SHA_RAW_R);
    // 每件 raw 恰七笔 search_bytes 且全零命中。
    assert_eq!(q.matches("\"matches\": []").count(), 7, "ws16q 七笔零命中");
    assert_eq!(r.matches("\"matches\": []").count(), 7, "ws16r 七笔零命中");
    for pat in [
        "81 88 14 00 00 00 00 00 00 80",
        "81 8f 14 00 00 00 00 00 00 80",
    ] {
        assert!(q.contains(pat), "ws16q OR 形 pattern 在钉：{pat}");
    }
    for pat in [
        "c7 80 14 00 00 00 00 00 00 80",
        "c7 87 14 00 00 00 00 00 00 80",
    ] {
        assert!(r.contains(pat), "ws16r MOV 形 pattern 在钉：{pat}");
    }
    // 铸位源在档（L3 已对拍 OR 站）＋负普查登记注记。
    let src = read_request_queue_module_src();
    assert!(
        src.contains("句柄域 bit31 立即形写方双形全域零命中"),
        "bit31 负普查登记注记缺位"
    );
}

/// 读 request_queue 模块全树源码（根＋WS29/WS30/WS31-32 子模块；供模块档红线与勘误反查同口径覆盖）。
fn read_request_queue_module_src() -> String {
    let mut out = String::new();
    for rel in [
        "crates/war3/src/world_runtime/world_sim_sub/request_queue.rs",
        "crates/war3/src/world_runtime/world_sim_sub/request_queue/ws29_prov_arms.rs",
        "crates/war3/src/world_runtime/world_sim_sub/request_queue/ws30_threshold_timer.rs",
        "crates/war3/src/world_runtime/world_sim_sub/request_queue/ws31_ws32_joins.rs",
    ] {
        out.push_str(&String::from_utf8(read_evidence(rel)).unwrap());
        out.push('\n');
    }
    out
}

/// L13：模块档红线——request_queue.rs 判定升级消费边界（机制层闭合项承载/
/// 命名面·tick 路钩接不承载）＋region_pool_inner.rs 定谳注记升级（R239 WS26
/// 候选块→定谳＋R240 增量）落注 token。
#[test]
fn l13_module_doc_redlines() {
    let rq = read_request_queue_module_src();
    for tok in [
        "机制层静态闭合可达",
        "命名面非机制面，不阻塞消费写码窗落码",
        "E-0250 事实W 单源 const join，零",
        "tick 路钩接（`tick_consumers` 域外",
        "孤儿形",
    ] {
        assert!(rq.contains(tok), "request_queue 档红线缺 token：{tok}");
    }
    let rpi = String::from_utf8(read_evidence(
        "crates/war3/src/world_runtime/world_sim_sub/region_pool_inner.rs",
    ))
    .unwrap();
    for tok in [
        "raw 对读补记候选→定谳（R239 WS26 三条裁决＋R240 增量；本窗 R241 消费落注）",
        "汇聚原语非分发站",
        "全族直调、非",
        "R240 起沿留细一级",
    ] {
        assert!(
            rpi.contains(tok),
            "region_pool_inner 定谳注记缺 token：{tok}"
        );
    }
}

// ── M 节：WSIM-EV9（R242）WS29 增补面消费验收（WSIM-W7 纯消费写码窗 R243，
//    2026-12-12；权威面=e0231.md 增补 WS29＋消费注记六＋勘误注记一；摘要=
//    e0231-ev9-static.txt 159/159 双跑同哈希；raw 四件 ws16t/u/v/w sha256
//    钉值——ws16w asm 全列表机械解码（三臂报基址=LEA EDX,[EBP-0x30]→满写窗
//    0x2C＋1/0 位站三＋报+0xc=this 站对＋getter 三体字节全等）、列表型
//    callers 全解、items 伪码 token（内层两件/句柄原语对/孤儿关系）、勘误
//    注记 token；期望不经产品代码。任务⑤沿留面（0x6f039940 孪生/0x6f10d670/
//    三臂共有双站/6f10dc00·6f10dff0/软减四操作数形/CAgentTimer 新站对/表拷
//    贝尾站对/FUN_6f1a7430/FUN_6f041a60 掩码语义名）＝登记不取证零落码。
//    零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读） ──

use war3::world_runtime::world_sim_sub::region_pool_inner::{
    FN_HANDLE_TABLE_GROW, FN_QUERY_CELL_WALK, FN_QUERY_INTEREST_MASK, FN_QUERY_REPORT_APPEND,
    FN_TABLE_GROW_PRIMITIVE, HANDLE_ALLOC_AUTO_SIZE, HANDLE_ALLOC_PROBE_SENTINEL,
    HANDLE_ALLOC_PROBE_SIZE, QUERY_CELL_WALK_SIZE, QUERY_CHAIN_BASE_SLOT,
    QUERY_DISPATCH_INNER_SIZE, QUERY_FLAG_ENTER, QUERY_FLAG_TOMBSTONE, QUERY_GEN_COUNTER_SLOT,
    QUERY_INTEREST_MASK_CONSTS, QUERY_REPORT_APPEND_CONTAINER_SLOTS, QUERY_ROW_STRIDE_SLOT,
    QUERY_SLOT_HEAD_EMPTY_MASK, QUERY_SLOT_HEAD_TABLE_SLOT, QUERY_VIEWPORT_SLOTS,
};
use war3::world_runtime::world_sim_sub::request_queue::{
    FN_PROV_FLOAT_SETTER, FN_PROV_INT_EMITTER, FN_PROV_LER_DISPATCH_ARM1,
    FN_PROV_LER_DISPATCH_ARM2, FN_PROV_LER_DISPATCH_SELF, FN_PROV_LIVE_COMMIT, FN_PROV_QUANTIZER,
    PROV_FLOAT_SETTER_CALLERS, PROV_FLOAT_SETTER_CLAMP_STATIONS, PROV_FLOAT_SETTER_HEAD_STATION,
    PROV_FLOAT_SETTER_REPORT_STATION, PROV_FLOAT_SETTER_SIZE, PROV_FLOAT_SETTER_SOFTADD_STATION,
    PROV_FLOAT_SETTER_WRITEBACK_STATION, PROV_INT_EMITTER_CALLERS, PROV_INT_EMITTER_GATE_STATION,
    PROV_INT_EMITTER_HEAD_STATION, PROV_INT_EMITTER_SIZE, PROV_INT_EMITTER_WALK_STATION,
    PROV_LER_DISPATCH_ARM1_CALLERS, PROV_LER_DISPATCH_ARM2_CALLERS,
    PROV_LER_DISPATCH_BASE_LEA_STATIONS, PROV_LER_DISPATCH_BIT10_STATIONS,
    PROV_LER_DISPATCH_SELF_CALLERS, PROV_LER_DISPATCH_SELF_HEAD_STATIONS,
    PROV_LER_DISPATCH_SHARED_CALLERS, PROV_LER_DISPATCH_SIZES,
    PROV_LER_DISPATCH_THIS_SLOT_STATIONS, PROV_LIVE_COMMIT_TAIL, PROV_QUANTIZER_CALLERS,
    PROV_QUANTIZER_DOMAIN_STATIONS, PROV_QUANTIZER_OUT_OF_BAND_CELL,
    PROV_QUANTIZER_OUT_OF_BAND_STATION, PROV_QUANTIZER_SIZE, PROV_QUANTIZER_SOFTSUB_STATION,
    PROV_REPORT_WINDOW_BYTES, PROV_TARGET_GETTER_RET_STATIONS, PROV_TARGET_GETTER_SIZE,
    PROV_TARGET_GETTER_SLOT, PROV_TARGET_GETTER_TRIPLE,
};

const SHA_SUMMARY_EV9: &str = "d2f37fcff9a1e63679725c1e49e8effd3f7b2eecfc6aa34289276f84161225a5";
const SHA_PROBE_EV9: &str = "3cfb3c65694542b0c96e79bce6502e9869ac053267d103b634cfdf7ee0d4dddc";
const SUMMARY_PATH_EV9: &str = "evidence/summaries/e0231-ev9-static.txt";
const RAW_T: &str = "evidence/raw/out-20261211224031-ws16t-ev9a-arms-x8h5.json";
const RAW_U: &str = "evidence/raw/out-20261211224036-ws16u-ev9b-inner-tjhe.json";
const RAW_V: &str = "evidence/raw/out-20261211224040-ws16v-ev9c-handle-xstn-kine.json";
const RAW_W: &str = "evidence/raw/out-20261211224622-ws16w-ev9d-asm-face-i7tz.json";
/// WSIM-EV9 raw 四件 sha256（本窗开工独立复算＝探针 §0 PIN 行对合；四件纯
/// LF，raw 哈希=LF 归一哈希同值；在库对拍源 ws16s 复用 [`SHA_RAW_S`]）。
const SHA_RAW_T: &str = "cd3228c42b679e77f0d60a0c099abbc20f8d01daa308e740af01c68869bc6de8";
const SHA_RAW_U: &str = "37ef2cb491978f66c019eed530917f839ddb739ca0ed4a7551b68b70f6b9a89d";
const SHA_RAW_V: &str = "12e2be6ef10c08b47d829630f2ee8a20c7bf05f626d3fb30ab09a4d4887f9dd4";
const SHA_RAW_W: &str = "1db9a59b894e0fa3aa68360e9da17a9bcc00e36a93dc98d516916593116cfe31";

fn ev9_raw(path: &str, sha: &str) -> String {
    let bytes = read_evidence(path);
    assert_eq!(sha256_lf_hex(&bytes), sha, "WSIM-EV9 raw 钉值 {path}");
    String::from_utf8(bytes).unwrap()
}

/// JSON 字符串转义解包（`\n` `\t` `\r` `\"` `\\` 单遍机械处理——raw 件
/// pretty 形内嵌转义文本的读法；其余转义保形）。
fn json_unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// ws16w 第 `idx` 个 result 的 string 型 normalized_result（asm 全列表）→
/// (站址, 指令文本) 有序表（索引＝string 形 normalized_result 出现序）。
fn ev9_asm_map(json: &str, idx: usize) -> Vec<(String, String)> {
    let key = "\"normalized_result\": \"";
    let mut from = 0usize;
    let mut cur = 0usize;
    let bytes = json.as_bytes();
    while let Some(p) = json[from..].find(key) {
        let start = from + p + key.len();
        let mut end = start;
        while end < bytes.len() {
            if bytes[end] == b'\\' {
                end += 2;
            } else if bytes[end] == b'"' {
                break;
            } else {
                end += 1;
            }
        }
        if cur == idx {
            return json_unescape(&json[start..end])
                .lines()
                .filter_map(|l| l.split_once(": "))
                .map(|(a, t)| (a.trim().to_string(), t.trim().to_string()))
                .collect();
        }
        cur += 1;
        from = start;
    }
    panic!("ws16w string normalized_result#{idx} 不存在");
}

/// items 型 normalized_result（dict）中 `addr` 条目的 pseudocode（转义解包）。
fn ev9_item_pseudocode(json: &str, addr: &str) -> String {
    let needle = format!("\"address\": \"{addr}\"");
    let at = json.find(&needle).expect("items 条目在钉");
    let key = "\"pseudocode\": \"";
    let rel = json[at..].find(key).expect("pseudocode 字段在钉");
    let start = at + rel + key.len();
    let bytes = json.as_bytes();
    let mut end = start;
    while end < bytes.len() {
        if bytes[end] == b'\\' {
            end += 2;
        } else if bytes[end] == b'"' {
            break;
        } else {
            end += 1;
        }
    }
    json_unescape(&json[start..end])
}

/// 站址十六进制解析（asm 列表站址带 `0x` 前缀；`parse::<u32>` 为十进制）。
fn parse_hex_station(s: &str) -> u32 {
    u32::from_str_radix(s.trim_start_matches("0x"), 16).expect("站址十六进制")
}

/// dword LE 四字符机械转写（探针 le4 同式：字节位 (0,8,16,24)——零手抄）。
fn le4(dword: u32) -> String {
    (0..4).map(|s| (dword >> (s * 8)) as u8 as char).collect()
}

/// 三臂报体写站位移集（`MOV dword ptr [EBP + -0xNN], …` 的 NN 集合；cookie
/// `[EBP-0x4]` 面外）。
fn report_write_disps(asm: &[(String, String)]) -> Vec<u32> {
    let mut out = Vec::new();
    for (_sta, text) in asm {
        if let Some(rest) = text.strip_prefix("MOV dword ptr [EBP + -0x") {
            if let Some(hex) = rest.split("],").next() {
                if let Ok(v) = u32::from_str_radix(hex, 16) {
                    if v != 0x4 {
                        out.push(v);
                    }
                }
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// M0：EV9 摘要/探针/raw 四件钉值全链（摘要 159/159 双跑同哈希；raw 钉值＝
/// 本窗开工独立复算与探针 §0 PIN 行对合）。
#[test]
fn m0_ev9_summary_probe_raw_pins() {
    assert_eq!(
        sha256_lf_hex(&read_evidence(SUMMARY_PATH_EV9)),
        SHA_SUMMARY_EV9,
        "EV9 摘要钉值"
    );
    assert_eq!(
        sha256_lf_hex(&read_evidence("evidence/parsers/probe_e0231ev9_static.py")),
        SHA_PROBE_EV9,
        "EV9 探针钉值"
    );
    for (path, sha) in [
        (RAW_T, SHA_RAW_T),
        (RAW_U, SHA_RAW_U),
        (RAW_V, SHA_RAW_V),
        (RAW_W, SHA_RAW_W),
    ] {
        let bytes = read_evidence(path);
        assert_eq!(sha256_lf_hex(&bytes), sha, "EV9 raw 钉值 {path}");
    }
    // 摘要 §0 PIN 行与本窗复算对合（双窗双跑互证）。
    let summary = summary_ev9_text();
    for (tag, sha) in [
        ("ws16t", SHA_RAW_T),
        ("ws16u", SHA_RAW_U),
        ("ws16v", SHA_RAW_V),
        ("ws16w", SHA_RAW_W),
        ("ws16s(in-lib)", SHA_RAW_S),
    ] {
        let pin = format!("PIN {tag} {sha} ");
        assert!(summary.contains(&pin), "摘要 PIN 行缺：{tag}");
    }
    assert!(summary.contains("TOTAL pass=159 fail=0"), "摘要总数行");
}

fn summary_ev9_text() -> String {
    String::from_utf8(read_evidence(SUMMARY_PATH_EV9)).unwrap()
}

/// M1：getter 三体字节全等（B1）＋整数差报发射体（B2）——asm 站级机械解码
/// ＋callers 全列表＋产品常量 join。
#[test]
fn m1_getter_triple_and_int_emitter() {
    // getter 三体：ws16w result[0..2] asm 全等 MOV EAX,[ECX+0x40];RET。
    for (idx, body) in PROV_TARGET_GETTER_TRIPLE.iter().enumerate() {
        let asm = ev9_asm_map(&ev9_raw(RAW_W, SHA_RAW_W), idx);
        assert_eq!(asm.len(), 2, "getter#{idx} 两指令");
        assert_eq!(
            asm[0],
            (
                format!("{body:#x}"),
                "MOV EAX, dword ptr [ECX + 0x40]".to_string()
            ),
            "getter#{idx} 读 TARGET 槽"
        );
        assert_eq!(asm[1].1, "RET", "getter#{idx} 返回");
        assert_eq!(
            parse_hex_station(&asm[1].0),
            body + PROV_TARGET_GETTER_SIZE - 1,
            "getter 返回站=入口+3"
        );
    }
    assert_eq!(PROV_TARGET_GETTER_SLOT, 0x40);
    assert_eq!(
        PROV_TARGET_GETTER_RET_STATIONS,
        [0x6f10_d4a3, 0x6f10_e1d3, 0x6f10_e1c3]
    );
    // ws16t 列表[0/2/4]＝三 getter 各自 callers（d240/E 域双新站/db90）。
    let lists = raw_string_lists(&ev9_raw(RAW_T, SHA_RAW_T));
    assert_eq!(lists.len(), 9, "ws16t 列表型恰九");
    assert_eq!(lists[0], ["0x6f10d240"], "getter#1 callers");
    assert_eq!(
        lists[2],
        ["0x6f10dc00", "0x6f10dff0", "0x6f10e380"],
        "getter#2 callers"
    );
    assert_eq!(lists[4], ["0x6f10db90"], "getter#3 callers");
    // 整数差报发射体（B2）：ws16w result[3] asm 站级。
    let asm = ev9_asm_map(&ev9_raw(RAW_W, SHA_RAW_W), 3);
    let amap: std::collections::HashMap<&str, &str> =
        asm.iter().map(|(a, t)| (a.as_str(), t.as_str())).collect();
    assert_eq!(
        amap["0x6f10d5d6"], "MOV EAX, [0x6fb6a774]",
        "栈 cookie E-0169"
    );
    assert_eq!(
        amap["0x6f10d5e6"], "CMP EAX, dword ptr [ECX + 0x78]",
        "值变化门 [this+0x78]"
    );
    assert_eq!(
        amap["0x6f10d5eb"],
        "MOV dword ptr [EBP + -0x30], 0x5e70726f"
    );
    assert_eq!(le4(0x5e70_726f), "orp^", "报头 +0 LE 转写");
    assert_eq!(
        amap["0x6f10d5f5"],
        "MOV dword ptr [EBP + -0x2c], 0x60666c67"
    );
    assert_eq!(le4(0x6066_6c67), "glf`", "报头 +4 LE 转写");
    assert_eq!(
        amap["0x6f10d5fc"],
        "MOV dword ptr [EBP + -0x28], 0x60666c63"
    );
    assert_eq!(le4(0x6066_6c63), "clf`", "报头 +8 LE 转写");
    assert_eq!(
        amap["0x6f10d603"], "MOV dword ptr [EBP + -0x24], ECX",
        "报+0xc=this"
    );
    assert_eq!(
        amap["0x6f10d606"], "MOV dword ptr [EBP + -0x20], EAX",
        "报+0x10=旧值"
    );
    assert_eq!(
        amap["0x6f10d609"], "MOV dword ptr [EBP + -0x8], 0xffffffff",
        "报尾 +0x28=−1"
    );
    assert_eq!(
        amap["0x6f10d610"], "MOV dword ptr [EBP + -0xc], 0xffffffff",
        "报尾 +0x24=−1"
    );
    assert!(
        amap["0x6f10d617"].starts_with("MOVDQU xmmword ptr [EBP + -0x1c]"),
        "报中段 16B 零写 MOVDQU"
    );
    assert_eq!(amap["0x6f10d61c"], "TEST EDX, EDX", "直投门 param_2");
    assert_eq!(
        amap["0x6f10d628"], "CALL dword ptr [EAX + 0x20]",
        "直投 vt+0x20"
    );
    assert_eq!(amap["0x6f10d63f"], "CALL 0x6f10d800", "走查支 E-0240 join");
    assert_eq!(amap["0x6f10d651"], "RET 0x8", "两栈参");
    // 报体满写窗 0x2C：MOV dword 站七＋MOVDQU 16B 中段零写（覆盖
    // [EBP-0x1c..-0x10] 四 dword）＝十一 dword 全窗（基址 EBP-0x30..EBP-0x8+4）。
    let disps = report_write_disps(&asm);
    assert_eq!(
        disps,
        vec![0x8, 0xc, 0x20, 0x24, 0x28, 0x2c, 0x30],
        "d5d0 MOV dword 写站七"
    );
    assert!(
        amap["0x6f10d617"].starts_with("MOVDQU xmmword ptr [EBP + -0x1c]"),
        "MOVDQU 16B 中段零写覆盖 +0x14..+0x20"
    );
    let mut full = disps.clone();
    full.extend([0x10, 0x14, 0x18, 0x1c]);
    full.sort_unstable();
    assert_eq!(
        full,
        vec![0x8, 0xc, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30],
        "d5d0 报体十一 dword 全窗"
    );
    assert_eq!(0x30 - 0x8 + 4, PROV_REPORT_WINDOW_BYTES, "满写窗=0x2C");
    assert_eq!(PROV_REPORT_WINDOW_BYTES, 0x2c);
    // 产品常量 join＋callers 全列表。
    assert_eq!(FN_PROV_INT_EMITTER, 0x6f10_d5d0);
    assert_eq!(PROV_INT_EMITTER_SIZE, 132);
    assert_eq!(PROV_INT_EMITTER_GATE_STATION, 0x6f10_d5e6);
    assert_eq!(PROV_INT_EMITTER_HEAD_STATION, 0x6f10_d5eb);
    assert_eq!(PROV_INT_EMITTER_WALK_STATION, 0x6f10_d63f);
    assert_eq!(
        lists[1],
        PROV_INT_EMITTER_CALLERS
            .iter()
            .map(|x| format!("{x:#x}"))
            .collect::<Vec<_>>(),
        "d5d0 callers 恰 4 全列表"
    );
    // E-0247 勘误候选锚（满写窗记法）已落 e0247.md 勘误注记一。
    let e0247 = String::from_utf8(read_evidence("docs/evidence/e0247.md")).unwrap();
    assert!(
        e0247.contains("勘误注记一（2026-12-12 WSIM-W7 对局线纯消费写码窗 R243"),
        "e0247 勘误注记一在档"
    );
    assert!(
        e0247.contains("满写窗 0x2C"),
        "e0247 勘误 (a) 满写窗读法在档"
    );
}

/// M2：float 写终端（B3）＋量化体（B4）＋live 收敛提交体——asm 站级＋
/// callers 全列表＋产品常量 join（操作数序候选＝登记面，机械对拍前不定谳）。
#[test]
fn m2_float_setter_quantizer_and_live_commit() {
    let w = ev9_raw(RAW_W, SHA_RAW_W);
    // float 写终端（B3）：ws16w result[4]。
    let asm = ev9_asm_map(&w, 4);
    let amap: std::collections::HashMap<&str, &str> =
        asm.iter().map(|(a, t)| (a.as_str(), t.as_str())).collect();
    assert_eq!(
        amap["0x6f10e2c8"], "CALL 0x6f10ea90",
        "头部收敛提交前置（新面）"
    );
    assert_eq!(
        amap["0x6f10e2cd"], "MOV EAX, dword ptr [EDI + 0x78]",
        "旧值读"
    );
    assert_eq!(amap["0x6f10e2d8"], "MOV dword ptr [EBP + -0x4], EAX");
    assert_eq!(amap["0x6f10e2d6"], "MOV EDX, ESI", "EDX=&[+0x78]");
    assert_eq!(amap["0x6f10e2db"], "LEA ECX, [EBP + 0x8]", "ECX=&param 槽");
    assert_eq!(amap["0x6f10e2de"], "CALL 0x6f0529d0", "软加核");
    assert_eq!(amap["0x6f10e2f7"], "COMISS XMM0, XMM1", "夹取 COMISS 对");
    assert_eq!(amap["0x6f10e2fa"], "JA 0x6f10e308");
    assert_eq!(amap["0x6f10e305"], "CMOVA ECX, EAX");
    assert_eq!(amap["0x6f10e2d0"], "LEA ESI, [EDI + 0x78]");
    assert_eq!(amap["0x6f10e30c"], "MOV dword ptr [ESI], EAX", "写回钳值");
    assert_eq!(amap["0x6f10e311"], "PUSH 0x0", "差报尾参 0");
    assert_eq!(amap["0x6f10e313"], "PUSH EAX");
    assert_eq!(
        amap["0x6f10e315"], "CALL 0x6f10e820",
        "float 差报尾站 E-0240"
    );
    assert_eq!(amap["0x6f10e31f"], "RET 0x4");
    let lists = raw_string_lists(&ev9_raw(RAW_T, SHA_RAW_T));
    assert_eq!(
        lists[5],
        PROV_FLOAT_SETTER_CALLERS
            .iter()
            .map(|x| format!("{x:#x}"))
            .collect::<Vec<_>>(),
        "e2c0 callers 恰 3 全列表"
    );
    assert_eq!(FN_PROV_FLOAT_SETTER, 0x6f10_e2c0);
    assert_eq!(PROV_FLOAT_SETTER_SIZE, 98);
    assert_eq!(PROV_FLOAT_SETTER_HEAD_STATION, 0x6f10_e2c8);
    assert_eq!(PROV_FLOAT_SETTER_SOFTADD_STATION, 0x6f10_e2de);
    assert_eq!(
        PROV_FLOAT_SETTER_CLAMP_STATIONS,
        [0x6f10_e2f7, 0x6f10_e2fa, 0x6f10_e305]
    );
    assert_eq!(PROV_FLOAT_SETTER_WRITEBACK_STATION, 0x6f10_e30c);
    assert_eq!(PROV_FLOAT_SETTER_REPORT_STATION, 0x6f10_e315);
    // 量化体（B4）：ws16w result[5]。
    let asm = ev9_asm_map(&w, 5);
    let amap: std::collections::HashMap<&str, &str> =
        asm.iter().map(|(a, t)| (a.as_str(), t.as_str())).collect();
    assert_eq!(
        amap["0x6f10e9f8"], "COMISS XMM1, dword ptr [ESI]",
        "域门下界"
    );
    assert_eq!(amap["0x6f10e9fb"], "JC 0x6f10ea74");
    assert_eq!(amap["0x6f10ea02"], "COMISS XMM0, XMM1", "域门上界");
    assert_eq!(amap["0x6f10ea05"], "JC 0x6f10ea74");
    assert_eq!(
        amap["0x6f10ea74"], "MOV EAX, [0x6fbb81d0]",
        "出域支 BSS 槽（NaN CF=1 入支）"
    );
    assert_eq!(amap["0x6f10ea0b"], "CALL 0x6f10d790", "live 读链 E-0323 ⑸");
    assert_eq!(amap["0x6f10ea10"], "LEA EDX, [EDI + 0x7c]", "rate 槽");
    assert_eq!(amap["0x6f10ea17"], "CALL 0x6f0527e0", "软乘");
    assert_eq!(amap["0x6f10ea1d"], "LEA EDX, [EDI + 0x78]");
    assert_eq!(amap["0x6f10ea23"], "CALL 0x6f0529d0", "软加");
    assert_eq!(amap["0x6f10ea40"], "CMOVA ESI, EAX");
    assert_eq!(
        amap["0x6f10ea48"], "MOV dword ptr [EBP + 0xc], EAX",
        "钳值覆写"
    );
    assert_eq!(amap["0x6f10ea4b"], "MOV EDX, EBX", "EDX=param_2 原值指针");
    assert_eq!(amap["0x6f10ea4d"], "LEA EAX, [EDI + 0x7c]");
    assert_eq!(amap["0x6f10ea50"], "PUSH EAX", "双栈推 &[+0x7c]");
    assert_eq!(amap["0x6f10ea54"], "PUSH EAX", "双栈推 &[EBP+0xc]");
    assert_eq!(
        amap["0x6f10ea55"], "CALL 0x6f0528b0",
        "软减（栈参链接形 R244 emu 定谳）"
    );
    assert_eq!(
        amap["0x6f10ea5f"], "CALL 0x6f052af0",
        "尾除法原语（WS30 ⑧ 勘正）"
    );
    assert_eq!(amap["0x6f10ea6c"], "MOV dword ptr [EAX], ECX", "出参");
    assert_eq!(amap["0x6f10ea71"], "RET 0x8");
    assert_eq!(FN_PROV_QUANTIZER, 0x6f10_e9e0);
    assert_eq!(PROV_QUANTIZER_SIZE, 175);
    assert_eq!(PROV_QUANTIZER_DOMAIN_STATIONS, [0x6f10_e9f8, 0x6f10_ea02]);
    assert_eq!(PROV_QUANTIZER_OUT_OF_BAND_STATION, 0x6f10_ea74);
    assert_eq!(PROV_QUANTIZER_OUT_OF_BAND_CELL, 0x6fbb_81d0);
    assert_eq!(PROV_QUANTIZER_SOFTSUB_STATION, 0x6f10_ea55);
    assert_eq!(
        lists[3],
        PROV_QUANTIZER_CALLERS
            .iter()
            .map(|x| format!("{x:#x}"))
            .collect::<Vec<_>>(),
        "e9e0 callers 恰 1（距离监视私有）"
    );
    // live 收敛提交体（新体；ws16w result[4] 头站＋尾调目标常量 join）。
    assert_eq!(FN_PROV_LIVE_COMMIT, 0x6f10_ea90);
    assert_eq!(PROV_LIVE_COMMIT_TAIL, 0x6f10_d7e0, "E-0323 ⑹ 提交体 join");
}

/// M3：'ler^'² 差报三分投（B5）——三臂 asm 全列表机械解码：报基址=
/// `LEA EDX,[EBP-0x30]`→满写窗 0x2C（十一 dword 全写域）；1/0 位＝报+0x10
/// （自投/臂2=0、臂1=1）；报+0xc=this（臂2/臂1 写 ECX、自投写 0）；报头
/// 'ler^'² LE 转写；callers 全列表＋三臂共有旁站对＋产品常量 join。
#[test]
fn m3_ler_dispatch_full_window_decode() {
    let w = ev9_raw(RAW_W, SHA_RAW_W);
    let lists = raw_string_lists(&ev9_raw(RAW_T, SHA_RAW_T));
    assert_eq!(le4(0x5e72_656c), "ler^", "三键 LE 读法机械转写");
    assert_eq!(le4(0x5e73_6967), "gis^", "'gis^' LE 读法");
    assert_eq!(le4(0x5e62_6567), "geb^", "'geb^' LE 读法");
    let bodies = [0x6f10_af00, 0x6f10_ace0, 0x6f10_ade0];
    assert_eq!(
        bodies,
        [
            FN_PROV_LER_DISPATCH_SELF,
            FN_PROV_LER_DISPATCH_ARM2,
            FN_PROV_LER_DISPATCH_ARM1
        ]
    );
    assert_eq!(PROV_LER_DISPATCH_SIZES, [116, 118, 118]);
    for idx in 0..3 {
        let asm = ev9_asm_map(&w, 6 + idx);
        // 报基址装载站（LEA EDX,[EBP-0x30]）。
        let base_lea = format!(
            "{:#x}",
            parse_hex_station(
                &asm.iter()
                    .find(|(_a, t)| t == "LEA EDX, [EBP + -0x30]")
                    .expect("报基址 LEA 站")
                    .0
            )
        );
        assert_eq!(
            base_lea,
            format!("{:#x}", PROV_LER_DISPATCH_BASE_LEA_STATIONS[idx]),
            "臂#{idx} 报基址=EBP-0x30"
        );
        // 满写窗：十一 dword 全写域 0x30..0x8 → 0x2C。
        let disps = report_write_disps(&asm);
        assert_eq!(
            disps,
            vec![0x8, 0xc, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30],
            "臂#{idx} 报体满写窗十一 dword"
        );
        assert_eq!(0x30 - 0x8 + 4, PROV_REPORT_WINDOW_BYTES, "满写窗=0x2C");
        // 报头 'ler^'²（+0/+4）与 +0xc/+0x10 位位。
        let head = "MOV dword ptr [EBP + -0x30], 0x5e72656c";
        let head2 = "MOV dword ptr [EBP + -0x2c], 0x5e72656c";
        assert!(
            asm.iter().any(|(_, t)| t == head) && asm.iter().any(|(_, t)| t == head2),
            "臂#{idx} 报头 'ler^'²"
        );
        // 1/0 位＝报+0x10（[EBP-0x20]）：af00/ace0=0、ade0=1。
        let bit10 = asm
            .iter()
            .find(|(a, _)| parse_hex_station(a) == PROV_LER_DISPATCH_BIT10_STATIONS[idx])
            .expect("1/0 位站在钉")
            .1
            .clone();
        let want_bit10 = if idx == 2 { "1" } else { "0" };
        assert_eq!(
            bit10,
            format!("MOV dword ptr [EBP + -0x20], 0x{want_bit10}"),
            "臂#{idx} 1/0 位＝报+0x10"
        );
        // 报+0xc（[EBP-0x24]）：臂2/臂1=this(ECX)、自投=0（自投站
        // 0x6f10af30＝asm 在钉；站对常量两枚＝臂2/臂1）。
        let this_station = PROV_LER_DISPATCH_THIS_SLOT_STATIONS
            .get(idx.wrapping_sub(1))
            .copied()
            .unwrap_or(0x6f10_af30);
        let this_slot = asm
            .iter()
            .find(|(a, _)| parse_hex_station(a) == this_station)
            .expect("+0xc 站在钉")
            .1
            .clone();
        if idx == 0 {
            assert_eq!(
                this_slot, "MOV dword ptr [EBP + -0x24], 0x0",
                "自投体报+0xc=0"
            );
        } else {
            assert_eq!(
                this_slot, "MOV dword ptr [EBP + -0x24], ECX",
                "臂#{idx} 报+0xc=this"
            );
        }
        // callers 全列表。
        let want: Vec<String> = match idx {
            0 => PROV_LER_DISPATCH_SELF_CALLERS.to_vec(),
            1 => PROV_LER_DISPATCH_ARM2_CALLERS.to_vec(),
            _ => PROV_LER_DISPATCH_ARM1_CALLERS.to_vec(),
        }
        .iter()
        .map(|x| format!("{x:#x}"))
        .collect();
        assert_eq!(lists[6 + idx], want, "臂#{idx} callers 全列表");
    }
    assert_eq!(
        PROV_LER_DISPATCH_SELF_HEAD_STATIONS,
        [0x6f10_af22, 0x6f10_af29]
    );
    assert_eq!(
        PROV_LER_DISPATCH_BIT10_STATIONS,
        [0x6f10_af37, 0x6f10_ad13, 0x6f10_ae13]
    );
    assert_eq!(
        PROV_LER_DISPATCH_THIS_SLOT_STATIONS,
        [0x6f10_acf9, 0x6f10_adf9]
    );
    assert_eq!(
        PROV_LER_DISPATCH_BASE_LEA_STATIONS,
        [0x6f10_af13, 0x6f10_ad3f, 0x6f10_ae3f]
    );
    // 三臂共有旁站对（体未逐＝沿留）与三 callers 表交集。
    for shared in PROV_LER_DISPATCH_SHARED_CALLERS {
        assert!(
            PROV_LER_DISPATCH_SELF_CALLERS.contains(&shared)
                && PROV_LER_DISPATCH_ARM2_CALLERS.contains(&shared)
                && PROV_LER_DISPATCH_ARM1_CALLERS.contains(&shared),
            "旁站 {shared:#x} 三臂共有"
        );
    }
}

/// M4：内层两件（WS29 ②）——6f041e30 视窗夹取→世代戳→写穿→逐格下发／
/// 6f041d60 槽头表+墓碑/enter 旗+漏报检＋关注掩码合成体＋stride8 追加表
/// 原语；E-0267 §4/§5 布局对合句；产品常量 join。
#[test]
fn m4_query_inner_two_bodies() {
    let u = ev9_raw(RAW_U, SHA_RAW_U);
    for end in ["\"end\": \"0x6f041ee1\"", "\"end\": \"0x6f041e27\""] {
        assert!(u.contains(end), "内层体界在钉：{end}");
    }
    // callees/callers 全列表（ws16u 列表序 [0..5]）。
    let lists = raw_string_lists(&u);
    assert_eq!(lists.len(), 6, "ws16u 列表型恰六");
    assert_eq!(lists[0], ["0x6f041d60"], "6f041e30 callees 恰一");
    assert_eq!(
        lists[1],
        ["0x6f041a60", "0x6f041af0"],
        "6f041d60 callees 恰二"
    );
    assert_eq!(
        lists[2],
        ["0x6f032650", "0x6f04d150"],
        "6f043670 callees（D1）"
    );
    assert_eq!(lists[3], ["0x6f041940"], "6f041e30 callers 恰一＝族链封闭");
    assert_eq!(lists[4], ["0x6f041e30"], "6f041d60 callers 恰一");
    assert_eq!(
        lists[5],
        [
            "0x6f042fc0",
            "0x6f0430d0",
            "0x6f043260",
            "0x6f0432c0",
            "0x6f043b70"
        ],
        "6f043670 callers 恰 5（e0330 G2 join）"
    );
    // 6f041e30 伪码 token（视窗四槽/世代戳/写穿/行步长）。
    let pc = ev9_item_pseudocode(&u, "0x6f041e30");
    for tok in [
        "param_1 + 0x54",
        "param_1 + 0x58",
        "param_1 + 0x5c",
        "param_1 + 0x60",
        "param_1 + 0xb4",
        "in_ECX + 0x20",
        "+ 0x38) = uVar1",
        "param_1 + 0x3c",
    ] {
        assert!(pc.contains(tok), "6f041e30 缺 token：{tok}");
    }
    // 6f041d60 伪码 token（槽头表/墓碑/enter 位/可通知旗/漏报上报）。
    let pc = ev9_item_pseudocode(&u, "0x6f041d60");
    for tok in [
        "param_1 + 0x28",
        "0xffffff",
        "param_1 + 0x78",
        "0x2000000",
        "0x1000000",
        "local_8 + 0x44",
        "iVar1 + 0x40) >> 0x1c & 1",
        "iVar1 + 0x38",
        "FUN_6f041af0(&local_10,1)",
    ] {
        assert!(pc.contains(tok), "6f041d60 缺 token：{tok}");
    }
    // 关注掩码合成体＋stride8 追加表原语（ws16w result[10] items）。
    let w = ev9_raw(RAW_W, SHA_RAW_W);
    let pc = ev9_item_pseudocode(&w, "0x6f041a60");
    for tok in ["0x10000 << (bVar1 >> 4 & 7)", "0x10000000", "0x4000000"] {
        assert!(pc.contains(tok), "6f041a60 缺 token：{tok}");
    }
    let pc = ev9_item_pseudocode(&w, "0x6f041af0");
    for tok in ["FUN_6f1a7430", "FUN_6f041f40"] {
        assert!(pc.contains(tok), "6f041af0 缺 token：{tok}");
    }
    // 产品常量 join。
    assert_eq!(FN_QUERY_DISPATCH_INNER, 0x6f04_1e30);
    assert_eq!(QUERY_DISPATCH_INNER_SIZE, 178);
    assert_eq!(QUERY_VIEWPORT_SLOTS, [0x54, 0x58, 0x5c, 0x60]);
    assert_eq!(QUERY_GEN_COUNTER_SLOT, 0xb4);
    assert_eq!(QUERY_ROW_STRIDE_SLOT, 0x3c);
    assert_eq!(FN_QUERY_CELL_WALK, 0x6f04_1d60);
    assert_eq!(QUERY_CELL_WALK_SIZE, 200);
    assert_eq!(QUERY_SLOT_HEAD_TABLE_SLOT, 0x28);
    assert_eq!(QUERY_CHAIN_BASE_SLOT, 0x78);
    assert_eq!(QUERY_FLAG_TOMBSTONE, 0x200_0000);
    assert_eq!(QUERY_FLAG_ENTER, 0x100_0000);
    assert_eq!(QUERY_SLOT_HEAD_EMPTY_MASK, 0x00ff_ffff);
    assert_eq!(FN_QUERY_INTEREST_MASK, 0x6f04_1a60);
    assert_eq!(
        QUERY_INTEREST_MASK_CONSTS,
        [0x1_0000, 0x1000_0000, 0x400_0000, 0x100_0000]
    );
    assert_eq!(FN_QUERY_REPORT_APPEND, 0x6f04_1af0);
    assert_eq!(QUERY_REPORT_APPEND_CONTAINER_SLOTS, [0xc, 0x14, 0x18, 0x1c]);
    assert_eq!(FN_TABLE_GROW_PRIMITIVE, 0x6f1a_7430);
}

/// M5：句柄原语对（WS29 ⑩）＋交叉站（WS29 ⑨）＋孤儿关系（WS29 ⑧）——
/// 伪码 token＋callers 列表＋体界＋产品常量 join（句柄表扩容填充原语尾
/// FUN_6f1092a0＝表拷贝尾站对同形族）。
#[test]
fn m5_handle_primitives_cross_and_orphan() {
    let v = ev9_raw(RAW_V, SHA_RAW_V);
    for end in [
        "\"end\": \"0x6f1ae1b5\"",
        "\"end\": \"0x6f1ae2a6\"",
        "\"end\": \"0x6f11ec9a\"",
    ] {
        assert!(v.contains(end), "句柄/交叉站体界在钉：{end}");
    }
    let lists = raw_string_lists(&v);
    assert_eq!(lists.len(), 3, "ws16v 列表型恰三");
    assert_eq!(lists[0], ["0x6f1ae1c0"], "6f1ae160 callers 恰分配原语私有");
    assert_eq!(lists[1], ["0x6f1ae1c0"], "6f1ae240 callers 恒分配原语私有");
    assert!(
        lists[2].is_empty(),
        "6f11eb30 callers=[]＝纯虚槽进入形非孤儿"
    );
    // 6f1ae160 伪码 token（指定 key 占位写）。
    let pc = ev9_item_pseudocode(&v, "0x6f1ae160");
    for tok in [
        "param_2 + 0x1c",
        "FUN_6f1080b0",
        "0xfffffffe",
        "param_5 * 8 + 4) = param_1",
        "*param_4 + 1",
        "return param_5",
    ] {
        assert!(pc.contains(tok), "6f1ae160 缺 token：{tok}");
    }
    // 6f1ae240 伪码 token（空闲链游标自动分配）。
    let pc = ev9_item_pseudocode(&v, "0x6f1ae240");
    for tok in [
        "*param_3",
        "== -1",
        "param_2 + 0x1c",
        "0xfffffffe",
        "FUN_6f1080b0(&local_c,1)",
        "*param_3 = *piVar1",
        "piVar1[1] = param_1",
        "*piVar1 = -2",
        "return iVar2",
    ] {
        assert!(pc.contains(tok), "6f1ae240 缺 token：{tok}");
    }
    // 6f11eb30 伪码 token（锚同步/选桶/重排队/provider 行为数组追加）。
    let pc = ev9_item_pseudocode(&v, "0x6f11eb30");
    for tok in [
        "FUN_6f10b7c0",
        "FUN_6f108da0",
        "FUN_6f10aa60",
        "FUN_6f11ee80",
    ] {
        assert!(pc.contains(tok), "6f11eb30 缺 token：{tok}");
    }
    // 句柄表 stride8 扩容填充原语（ws16w result[10] items）。
    let w = ev9_raw(RAW_W, SHA_RAW_W);
    let pc = ev9_item_pseudocode(&w, "0x6f1080b0");
    for tok in ["FUN_6f1a7430", "FUN_6f1092a0"] {
        assert!(pc.contains(tok), "6f1080b0 缺 token：{tok}");
    }
    // 产品常量 join。
    assert_eq!(FN_HANDLE_ALLOC_PROBE, 0x6f1a_e160);
    assert_eq!(HANDLE_ALLOC_PROBE_SIZE, 86);
    assert_eq!(HANDLE_ALLOC_PROBE_SENTINEL, 0xffff_fffe);
    assert_eq!(FN_HANDLE_ALLOC_AUTO, 0x6f1a_e240);
    assert_eq!(HANDLE_ALLOC_AUTO_SIZE, 103);
    assert_eq!(FN_HANDLE_TABLE_GROW, 0x6f10_80b0);
    // 孤儿关系定谳（WS29 ⑧）：6f043670 伪码 token（ws16u）——族1 堆首入
    // 包装体＋CSiRequest<CAgentTimer,K> 第四池模板族＋族1 sift-up 共享；
    // 在库 6f036490 复钉（R240 ws16s）已由 L8 锁定（43B/callers=[]/伪码三
    // token），此处只锁同族两支对合源 token。
    let u = ev9_raw(RAW_U, SHA_RAW_U);
    let pc = ev9_item_pseudocode(&u, "0x6f043670");
    for tok in [
        "in_ECX + 0x38",
        "in_ECX + 0x3c",
        "s___AV__CSiRequest_VCAgentTimer__K_6fb7a8e0",
        "0xfffffffe",
        "FUN_6f032650",
        "0x20000",
        "puVar2[2] = *param_4",
        "puVar2[4] = in_ECX",
        "puVar2[7] = param_1",
    ] {
        assert!(pc.contains(tok), "6f043670 缺 token：{tok}");
    }
}

/// M6：模块档红线＋勘误注记 token——request_queue.rs WS29 登记面/三键 LE
/// 勘正/孤儿孪生定谳/交叉站定谳＋region_pool_inner.rs 体级收口＋e0231.md
/// 消费注记六/勘误注记一＋e0247.md 勘误注记一（36B→0x2C／+0xc=1/0 位位）。
#[test]
fn m6_module_doc_redlines_and_errata() {
    let rq = read_request_queue_module_src();
    for tok in [
        "WS29 prov 臂内九件体级登记面",
        "PROV_REPORT_WINDOW_BYTES",
        "LE 值序读法，WS28 'beg^' 记法勘正",
        "LE 值序读法，WS28 'rel^' 记法勘正",
        "WS29 ⑧ 孤儿关系定谳",
        "WS29 ⑨ 交叉站定谳",
        "同族第三实例",
        "量化体语义定谳（WS30 ⑧",
    ] {
        assert!(rq.contains(tok), "request_queue WS29 红线缺 token：{tok}");
    }
    let rpi = String::from_utf8(read_evidence(
        "crates/war3/src/world_runtime/world_sim_sub/region_pool_inner.rs",
    ))
    .unwrap();
    for tok in [
        "WS29 ②体级收口",
        "视窗四槽",
        "E-0267 §5 槽头表同布局",
        "WS29 ⑩",
        "句柄表 stride8 扩容填充原语",
        "体级收口＝R243 落注",
    ] {
        assert!(
            rpi.contains(tok),
            "region_pool_inner WS29 红线缺 token：{tok}"
        );
    }
    let e0231 = String::from_utf8(read_evidence("docs/evidence/e0231.md")).unwrap();
    for tok in [
        "消费注记六（2026-12-12 WSIM-W7 对局线纯消费写码窗 R243",
        "勘误注记一（2026-12-12 WSIM-W7 R243",
        "0x5e72656c='ler^'",
        "dword 值序读法勘正",
    ] {
        assert!(e0231.contains(tok), "e0231 消费/勘误注记缺 token：{tok}");
    }
    let e0247 = String::from_utf8(read_evidence("docs/evidence/e0247.md")).unwrap();
    for tok in [
        "勘误注记一（2026-12-12 WSIM-W7 对局线纯消费写码窗 R243",
        "1/0 位实在报 +0x10",
        "报 +0xc=this 指针",
    ] {
        assert!(e0247.contains(tok), "e0247 勘误注记缺 token：{tok}");
    }
    // 生产方表三键 LE 勘正落注。
    let forms: Vec<&str> = PROV_PRODUCER_FORMS.iter().map(|f| f.note).collect();
    assert!(
        forms
            .iter()
            .any(|n| n.contains("'ler^'(0x5e72656c；LE 值序读法")),
        "生产方表 'ler^' LE 勘正注缺位"
    );
    assert!(
        forms
            .iter()
            .any(|n| n.contains("'geb^'(0x5e626567；LE 值序读法")),
        "生产方表 'geb^' LE 勘正注缺位"
    );
    assert!(
        forms.iter().any(|n| n.contains("'gis^'(0x5e736967)")),
        "生产方表 'gis^' LE 注缺位"
    );
    // 旧三键串形记法仅可存于勘正注（含旧形的行必须带「记法勘正/LE 值序
    // 读法」——旧形作主读法即红）。
    for old in ["'rel^'", "'beg^'", "'sig^'"] {
        let bad = rq
            .lines()
            .filter(|l| l.contains(old))
            .any(|l| !(l.contains("记法勘正") || l.contains("LE 值序读法")));
        assert!(!bad, "旧三键记法作主读法残留：{old}");
    }
}

// ── N 节：WSIM-EV10（R244）WS30 增补面消费验收（WSIM-W8 纯消费写码窗 R245，
//    2026-12-12；权威面=e0231.md 增补 WS30＋消费注记七＋勘误注记二；摘要=
//    e0231-ev10-static.txt 129/129 双跑同哈希；raw 五件 ws17a–e sha256 钉值
//    ＋在库 ws16w 复用（e9e0 尾链推序钉值源）＋emu 探针 23/23（C 组掩码 5
//    向量真字节直跑期望值源，机械解析不经产品代码）；站级 asm 机械解码（双
//    微体／三臂旁站双体／ThresholdLis 域／尾链推序／表尾站对字节全等／扩容
//    原语／掩码合成）；列表型 callers/xrefs 全解；勘误注记 token。任务⑤
//    沿留面（0x6f10e5b0/0x6f10e660/0x6f11f510/0x6f037be0/0x6f043590·
//    0x6f3c4e30·0x6f4c0c90/6f1a7410·6f1a73f0·6f1a75c0/mgr+0x28 阈值槽语义
//    名/三选择支业务语义名/6f11eb30 param_1/FUN_6f10d700）＝登记不取证零
//    落码。零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读） ──

use war3::world_runtime::world_sim_sub::region_pool_inner::{
    query_interest_mask, FN_STRIDE8_FILL_HANDLE, FN_STRIDE8_FILL_QUERY, QUERY_INTEREST_MASK_SIZE,
    STRIDE8_FILL_HEX_59, STRIDE8_FILL_SIZE, TABLE_GROW_ALLOC_FN, TABLE_GROW_CALLER_COUNT,
    TABLE_GROW_CONTAINER_SLOTS, TABLE_GROW_EH_HELPERS, TABLE_GROW_FREE_FN, TABLE_GROW_RESIZE_FN,
    TABLE_GROW_SIZE, TABLE_GROW_ZERO_FILL_FN,
};
use war3::world_runtime::world_sim_sub::request_queue::{
    CAGENT_TIMER_CLOCK_SEL_SHELL_CALLERS, CAGENT_TIMER_CLOCK_SEL_SHELL_CALLS,
    CAGENT_TIMER_CLOCK_SLOTS, CAGENT_TIMER_SCHEDULE_SHELL_INSERT,
    CAGENT_TIMER_SCHEDULE_SHELL_PERIODIC, CAGENT_TIMER_SCHEDULE_SHELL_SIZE,
    FN_CAGENT_TIMER_CLOCK_SEL_SHELL, FN_CAGENT_TIMER_SCHEDULE_SHELL, FN_CTIMER_WAR3_SCHEDULE_IMPL,
    FN_FLOAT_LISTENER_ON_CHANGE, FN_PROV_ARMSIDE_DNE_DISPATCH, FN_PROV_ARMSIDE_GIS_DISPATCH,
    FN_PROV_INT_WRITE_TWIN_DIRECT, FN_PROV_INT_XOR_FLIP, FN_SOFT_DIV, FN_SOFT_SUB,
    FN_THRESHOLD_LIS_EMITTER, FN_THRESHOLD_LIS_LIVE_COMMIT, FN_THRESHOLD_LIS_PREDICATE,
    PROV_ARMSIDE_DNE_ARM_CALLS, PROV_ARMSIDE_DNE_ARM_FLAG_BYTES, PROV_ARMSIDE_DNE_BIT_CLEAR,
    PROV_ARMSIDE_DNE_BIT_SET, PROV_ARMSIDE_DNE_ENTRY_SITES, PROV_ARMSIDE_DNE_SIZE,
    PROV_ARMSIDE_DNE_TAG, PROV_ARMSIDE_GIS_ARM_CALLS, PROV_ARMSIDE_GIS_ARM_FLAG_GATES,
    PROV_ARMSIDE_GIS_BIT_CLEAR, PROV_ARMSIDE_GIS_BIT_SET, PROV_ARMSIDE_GIS_SIZE,
    PROV_ARMSIDE_GIS_TAG, PROV_INT_WRITE_TWIN_DIRECT_SIZE, PROV_INT_WRITE_TWIN_EMIT,
    PROV_INT_WRITE_TWIN_OLD_READ, PROV_INT_WRITE_TWIN_WRITE, PROV_INT_XOR_FLIP_EMIT,
    PROV_INT_XOR_FLIP_SIZE, PROV_INT_XOR_FLIP_XOR, PROV_QUANTIZER_TAIL_CHAIN,
    SOFT_DIV_EQUAL_FAST_STATION, THRESHOLD_LIS_EMITTER_CALLERS, THRESHOLD_LIS_EMITTER_OOB,
    THRESHOLD_LIS_EMITTER_PREDICATE_CALL, THRESHOLD_LIS_EMITTER_SIZE,
    THRESHOLD_LIS_EMITTER_TAG_HEAD, THRESHOLD_LIS_EMITTER_TAG_PAIR, THRESHOLD_LIS_EMITTER_UNDO,
    THRESHOLD_LIS_LIVE_COMMIT_CALLERS, THRESHOLD_LIS_LIVE_COMMIT_FLAG_GATE,
    THRESHOLD_LIS_LIVE_COMMIT_GETTER, THRESHOLD_LIS_LIVE_COMMIT_SIZE,
    THRESHOLD_LIS_LIVE_COMMIT_TAIL, THRESHOLD_LIS_MGR_THRESHOLD_CELL, THRESHOLD_LIS_PREDICATE_SIZE,
    THRESHOLD_LIS_PRED_ABS, THRESHOLD_LIS_PRED_COMISS, THRESHOLD_LIS_PRED_SOFTSUB,
};

const SHA_SUMMARY_EV10: &str = "b2bcdaa31add4e3a05c7e99211ffa1efb1dec030f6b452bc9f7310cd581f23a4";
const SHA_PROBE_EV10: &str = "3fc8df0f90bb666d737932d345447bc15fda47a89085bfa5481e549967b6e511";
const SHA_PROBE_EMU_EV10: &str = "6d077c09724a461d7de913be397354127d7fe475385a088d6f4c40b3e381ec6d";
const SUMMARY_PATH_EV10: &str = "evidence/summaries/e0231-ev10-static.txt";
const RAW_A10: &str = "evidence/raw/out-20261211234644-ws17a-ev10a-stations-sjk0.json";
const RAW_B10: &str = "evidence/raw/out-20261211234644-ws17b-ev10b-timerface-s0ax.json";
const RAW_C10: &str = "evidence/raw/out-20261211235612-ws17c-ev10c-xrefs-tails-y3ru.json";
const RAW_D10: &str = "evidence/raw/out-20261211235725-ws17d-ev10d-tailasm-fctg.json";
const RAW_E10: &str = "evidence/raw/out-20261212000034-ws17e-ev10e-growasm-c0pn.json";
/// WSIM-EV10 raw 五件 sha256（摘要 §0 PIN 行对合；ws16w 复用 M 节
/// [`SHA_RAW_W`]）。
const SHA_RAW_A10: &str = "1c0ca3ccba2bf3733edd243d380a8f30db51ebca1a41345e447c12f8678a33e1";
const SHA_RAW_B10: &str = "f971075ec294e4c4f29fb2082150e4e99b9c18e19523aba7f3f8706adeff3a03";
const SHA_RAW_C10: &str = "67c187736ead718da19299406246bb2b19b7355eef3ec98304bc9f4c8386b048";
const SHA_RAW_D10: &str = "d186166aa58cc7509df651d749dc28a232d07c9b945f3fefb40bfbd61ff9d0a0";
const SHA_RAW_E10: &str = "d9ef57552e246732e428daec52f2678e3ff604b179d5362cd39d19b25f757826";

fn ev10_raw(path: &str, sha: &str) -> String {
    let bytes = read_evidence(path);
    assert_eq!(sha256_lf_hex(&bytes), sha, "WSIM-EV10 raw 钉值 {path}");
    String::from_utf8(bytes).unwrap()
}

fn summary_ev10_text() -> String {
    String::from_utf8(read_evidence(SUMMARY_PATH_EV10)).unwrap()
}

/// asm 有序表 → 站址查找表。
fn asm_lookup(asm: Vec<(String, String)>) -> std::collections::HashMap<String, String> {
    asm.into_iter().collect()
}

/// N0：EV10 摘要/双探针/raw 五件钉值全链（摘要 129/129；PIN 行对合含在库
/// ws16w 复用件）。
#[test]
fn n0_ev10_summary_probe_raw_pins() {
    assert_eq!(
        sha256_lf_hex(&read_evidence(SUMMARY_PATH_EV10)),
        SHA_SUMMARY_EV10,
        "EV10 摘要钉值"
    );
    assert_eq!(
        sha256_lf_hex(&read_evidence("evidence/parsers/probe_e0231ev10_static.py")),
        SHA_PROBE_EV10,
        "EV10 静态探针钉值"
    );
    assert_eq!(
        sha256_lf_hex(&read_evidence("evidence/parsers/probe_e0231ev10_emu.py")),
        SHA_PROBE_EMU_EV10,
        "EV10 emu 探针钉值"
    );
    for (path, sha) in [
        (RAW_A10, SHA_RAW_A10),
        (RAW_B10, SHA_RAW_B10),
        (RAW_C10, SHA_RAW_C10),
        (RAW_D10, SHA_RAW_D10),
        (RAW_E10, SHA_RAW_E10),
    ] {
        let bytes = read_evidence(path);
        assert_eq!(sha256_lf_hex(&bytes), sha, "EV10 raw 钉值 {path}");
    }
    let summary = summary_ev10_text();
    for (tag, sha) in [
        ("ws17a", SHA_RAW_A10),
        ("ws17b", SHA_RAW_B10),
        ("ws17c", SHA_RAW_C10),
        ("ws17d", SHA_RAW_D10),
        ("ws17e", SHA_RAW_E10),
        ("ws16w(in-lib R242)", SHA_RAW_W),
    ] {
        let pin = format!("PIN {tag} {sha} ");
        assert!(summary.contains(&pin), "摘要 PIN 行缺：{tag}");
    }
    assert!(summary.contains("PASS=129 FAIL=0"), "摘要总数行");
}

/// N1：双微体（WS30 ①）——站级 asm 机械解码（直写形/XOR 翻转形）＋零引用
/// 三验（callers/xrefs/零桥摘要行）＋产品常量 join＋发射体 callers 全表。
#[test]
fn n1_int_write_twin_and_xor_flip() {
    let a = ev10_raw(RAW_A10, SHA_RAW_A10);
    // 9940 直写形（ws17a asm#0）。
    let amap = asm_lookup(ev9_asm_map(&a, 0));
    assert_eq!(
        amap["0x6f039943"], "MOV EDX, dword ptr [ECX + 0x78]",
        "旧值读"
    );
    assert_eq!(
        amap["0x6f039946"], "MOV EAX, dword ptr [EBP + 0x8]",
        "栈参新值"
    );
    assert_eq!(
        amap["0x6f03994c"], "MOV dword ptr [ECX + 0x78], EAX",
        "直写"
    );
    assert_eq!(amap["0x6f03994f"], "CALL 0x6f10d5d0", "整数差报发射体 join");
    assert_eq!(amap["0x6f039955"], "RET 0x4");
    // d670 XOR 翻转形（ws17a asm#1）。
    let amap = asm_lookup(ev9_asm_map(&a, 1));
    assert_eq!(
        amap["0x6f10d679"], "XOR dword ptr [ECX + 0x78], EAX",
        "XOR 翻转站"
    );
    assert_eq!(amap["0x6f10d67f"], "CALL 0x6f10d5d0");
    assert_eq!(amap["0x6f10d685"], "RET 0x4");
    // callers（ws17a 列表型五件序＝9940/d670/ac50/ae60/dff0）。
    let lists_a = raw_string_lists(&a);
    assert_eq!(lists_a.len(), 5, "ws17a 列表型恰五");
    assert_eq!(lists_a[0], Vec::<String>::new(), "6f039940 callers=[]");
    assert_eq!(lists_a[1], Vec::<String>::new(), "6f10d670 callers=[]");
    assert_eq!(lists_a[2], ["0x6f11f510"], "ac50 callers 恰 1（直调宿主）");
    assert_eq!(
        lists_a[3],
        ["0x6f10af80", "0x6f10afe0"],
        "ae60 callers 恰 e0278 摘链对"
    );
    assert_eq!(
        lists_a[4],
        ["0x6f10e5b0", "0x6f10e660"],
        "dff0 callers 恰 2"
    );
    // xrefs（ws17c 列表型序＝9940/d670/df50/43530）。
    let c = ev10_raw(RAW_C10, SHA_RAW_C10);
    let lists_c = raw_string_lists(&c);
    assert_eq!(lists_c.len(), 4, "ws17c 列表型恰四");
    assert_eq!(lists_c[0], Vec::<String>::new(), "9940 REA xrefs=[]");
    assert_eq!(lists_c[1], Vec::<String>::new(), "d670 REA xrefs=[]");
    assert_eq!(
        lists_c[2],
        ["0x6f10dc00", "0x6f10dff0"],
        "df50 callers 恰 FloatListener+dff0"
    );
    assert_eq!(
        lists_c[3],
        ["0x6f043590", "0x6f3c4e30", "0x6f4c0c90"],
        "43530 callers 恰 3"
    );
    // 零引用判读（零桥双扫描＝摘要行）。
    let s = summary_ev10_text();
    assert!(s.contains("0x6f039940 callers=[]（零直调）"));
    assert!(s.contains("0x6f10d670 callers=[]（零直调）"));
    assert!(s.contains("零桥 E8/E9 站=0"));
    assert!(s.contains("零桥 dword 指针字=0（非 vtable 槽值）"));
    // 产品常量 join。
    assert_eq!(FN_PROV_INT_WRITE_TWIN_DIRECT, 0x6f03_9940);
    assert_eq!(PROV_INT_WRITE_TWIN_DIRECT_SIZE, 24);
    assert_eq!(PROV_INT_WRITE_TWIN_OLD_READ, 0x6f03_9943);
    assert_eq!(PROV_INT_WRITE_TWIN_WRITE, 0x6f03_994c);
    assert_eq!(PROV_INT_WRITE_TWIN_EMIT, 0x6f03_994f);
    assert_eq!(FN_PROV_INT_XOR_FLIP, 0x6f10_d670);
    assert_eq!(PROV_INT_XOR_FLIP_SIZE, 24);
    assert_eq!(PROV_INT_XOR_FLIP_XOR, 0x6f10_d679);
    assert_eq!(PROV_INT_XOR_FLIP_EMIT, 0x6f10_d67f);
    assert_eq!(
        PROV_INT_EMITTER_CALLERS,
        [0x6f03_9900, 0x6f03_9940, 0x6f10_d240, 0x6f10_d670],
        "发射体 callers 全表（两原语在内）"
    );
}

/// N2：三臂旁站双体（WS30 ②）——ac50 'gis^'／ae60 'dne^' 站级 asm 机械解码
/// ＋ws17e xrefs（ac50=22 广泛虚槽／ae60=2 体内站对）＋产品常量 join。
#[test]
fn n2_armside_gis_dne_dispatchers() {
    let a = ev10_raw(RAW_A10, SHA_RAW_A10);
    // ac50（ws17a asm#2）。
    let amap = asm_lookup(ev9_asm_map(&a, 2));
    assert_eq!(
        amap["0x6f10ac5a"], "CMP EDI, dword ptr [ESI + 0x20]",
        "当前项门"
    );
    assert_eq!(
        amap["0x6f10ac63"], "CALL dword ptr [EAX + 0x10]",
        "同项支虚调即返"
    );
    assert_eq!(
        amap["0x6f10ac6c"], "OR dword ptr [ESI + 0x4c], 0x800000",
        "置 bit23"
    );
    assert_eq!(
        amap["0x6f10ac73"], "TEST dword ptr [ESI + 0x4c], 0x400",
        "旗门 bit10"
    );
    assert_eq!(amap["0x6f10ac81"], "PUSH 0x5e736967", "'gis^' 报头");
    assert_eq!(amap["0x6f10ac86"], "CALL 0x6f10af00", "自投臂");
    assert_eq!(
        amap["0x6f10ac8b"], "TEST dword ptr [ESI + 0x4c], 0x100",
        "旗门 bit8"
    );
    assert_eq!(amap["0x6f10ac9e"], "CALL 0x6f10ace0", "臂2");
    assert_eq!(
        amap["0x6f10aca3"], "TEST dword ptr [ESI + 0x4c], 0x200",
        "旗门 bit9"
    );
    assert_eq!(amap["0x6f10acb6"], "CALL 0x6f10ade0", "臂1");
    assert_eq!(
        amap["0x6f10acc3"], "TEST byte ptr [EAX + 0x10], 0x1",
        "撤销门 entry bit0"
    );
    assert_eq!(amap["0x6f10accb"], "CALL 0x6f109ef0", "撤销");
    assert_eq!(
        amap["0x6f10acd0"], "AND dword ptr [ESI + 0x4c], 0xff7fffff",
        "清 bit23"
    );
    assert_eq!(amap["0x6f10acda"], "RET 0x4");
    // ae60（ws17a asm#3）。
    let amap = asm_lookup(ev9_asm_map(&a, 3));
    assert_eq!(
        amap["0x6f10ae63"], "CMP dword ptr [ESI + 0x30], 0x0",
        "双目标空门 1"
    );
    assert_eq!(
        amap["0x6f10ae69"], "CMP dword ptr [ESI + 0x40], 0x0",
        "双目标空门 2"
    );
    assert_eq!(
        amap["0x6f10ae6f"], "MOV EAX, dword ptr [ESI + 0x4c]",
        "旗 dword 装载"
    );
    assert_eq!(amap["0x6f10ae72"], "SHR EAX, 0x16", "bit22 移位");
    assert_eq!(amap["0x6f10ae75"], "NOT EAX", "反相门");
    assert_eq!(
        amap["0x6f10ae7b"], "OR dword ptr [ESI + 0x4c], 0x400000",
        "置 bit22"
    );
    assert_eq!(
        amap["0x6f10ae82"], "TEST byte ptr [ESI + 0x4c], 0x20",
        "旗门 bit5"
    );
    assert_eq!(amap["0x6f10ae8c"], "PUSH 0x5e656e64", "'dne^' 报头");
    assert_eq!(amap["0x6f10ae91"], "CALL 0x6f10ade0", "臂1");
    assert_eq!(
        amap["0x6f10ae96"], "TEST byte ptr [ESI + 0x4c], 0x10",
        "旗门 bit4"
    );
    assert_eq!(amap["0x6f10aea7"], "CALL 0x6f10ace0", "臂2");
    assert_eq!(
        amap["0x6f10aeac"], "TEST byte ptr [ESI + 0x4c], 0x40",
        "旗门 bit6"
    );
    assert_eq!(amap["0x6f10aebb"], "CALL 0x6f10af00", "自投");
    assert_eq!(
        amap["0x6f10aec0"], "TEST dword ptr [ESI + 0x4c], 0x100000",
        "bit20 撤销门"
    );
    assert_eq!(amap["0x6f10aecb"], "CALL 0x6f109ef0");
    assert_eq!(
        amap["0x6f10aed0"], "AND dword ptr [ESI + 0x4c], 0xffbfffff",
        "清 bit22"
    );
    assert_eq!(amap["0x6f10aed8"], "RET", "无栈参返回");
    // xrefs（ws17e）：ac50=22（首站＝唯一直调宿主体内站）／ae60=2。
    let e = ev10_raw(RAW_E10, SHA_RAW_E10);
    let lists_e = raw_string_lists(&e);
    assert_eq!(lists_e.len(), 2, "ws17e 列表型恰二");
    assert_eq!(lists_e[0].len(), 22, "ac50 xrefs 恰 22（1 直调+21 槽值）");
    assert_eq!(lists_e[0][0], "0x6f11f52b", "首站＝唯一直调");
    assert_eq!(lists_e[1].len(), 2, "ae60 xrefs 恰 2");
    assert_eq!(
        lists_e[1],
        ["0x6f10afc7", "0x6f10b027"],
        "ae60 xrefs＝体内 call 站对"
    );
    // '^' 尾键族第四键 le4 机械转写。
    assert_eq!(le4(PROV_ARMSIDE_GIS_TAG), "gis^");
    assert_eq!(le4(PROV_ARMSIDE_DNE_TAG), "dne^");
    // 产品常量 join。
    assert_eq!(FN_PROV_ARMSIDE_GIS_DISPATCH, 0x6f10_ac50);
    assert_eq!(PROV_ARMSIDE_GIS_SIZE, 141);
    assert_eq!(PROV_ARMSIDE_GIS_BIT_SET, 0x80_0000);
    assert_eq!(PROV_ARMSIDE_GIS_BIT_CLEAR, 0xff7f_ffff);
    assert_eq!(PROV_ARMSIDE_GIS_ARM_FLAG_GATES, [0x400, 0x100, 0x200]);
    assert_eq!(
        PROV_ARMSIDE_GIS_ARM_CALLS,
        [0x6f10_af00, 0x6f10_ace0, 0x6f10_ade0]
    );
    assert_eq!(FN_PROV_ARMSIDE_DNE_DISPATCH, 0x6f10_ae60);
    assert_eq!(PROV_ARMSIDE_DNE_SIZE, 121);
    assert_eq!(PROV_ARMSIDE_DNE_BIT_SET, 0x40_0000);
    assert_eq!(PROV_ARMSIDE_DNE_BIT_CLEAR, 0xffbf_ffff);
    assert_eq!(PROV_ARMSIDE_DNE_ARM_FLAG_BYTES, [0x20, 0x10, 0x40]);
    assert_eq!(
        PROV_ARMSIDE_DNE_ARM_CALLS,
        [0x6f10_ade0, 0x6f10_ace0, 0x6f10_af00]
    );
    assert_eq!(PROV_ARMSIDE_DNE_ENTRY_SITES, [0x6f10_af80, 0x6f10_afe0]);
    assert_eq!(
        PROV_LER_DISPATCH_SHARED_CALLERS,
        [0x6f10_ac50, 0x6f10_ae60],
        "三臂共有旁站对＝两分发体"
    );
    // E-0278 摘链 join 在档（'dne^' 进入形宿主面）＋ThresholdLis 域名 join
    // 在档（N3 用）。
    let e0278 = String::from_utf8(read_evidence("docs/evidence/e0278.md")).unwrap();
    assert!(
        e0278.contains("先 `0x6f10af80` 摘 list1"),
        "e0278 摘链站在档"
    );
    assert!(e0278.contains("CPoReThresholdLis"), "ThresholdLis 域名在档");
    assert!(e0278.contains("0x6f960724"), "ThresholdLis 代理类址在档");
}

/// N3：ThresholdLis 域（WS30 ③）——dff0 头三站链／df50 报体满写窗 0x2C
/// 站级解码（尾三 dword 值＝WS30 ⑥ 记法勘正 (d)）＋e9a0 谓词单推形＋产品
/// 常量 join。
#[test]
fn n3_threshold_lis_domain() {
    let a = ev10_raw(RAW_A10, SHA_RAW_A10);
    // dff0（ws17a asm#4）：头三站同算法形第四实例。
    let amap = asm_lookup(ev9_asm_map(&a, 4));
    assert_eq!(
        amap["0x6f10dffa"], "CALL 0x6f10e1d0",
        "TARGET getter（WS29 ① 三体之一）"
    );
    assert_eq!(
        amap["0x6f10e005"], "TEST byte ptr [ESI + 0x4f], 0x1",
        "旗门 [target+0x4f] bit0"
    );
    assert_eq!(amap["0x6f10e011"], "CALL 0x6f10d790", "live 读");
    assert_eq!(amap["0x6f10e017"], "LEA EDX, [ESI + 0x7c]", "rate 槽");
    assert_eq!(amap["0x6f10e01d"], "CALL 0x6f0527e0", "软乘");
    assert_eq!(amap["0x6f10e023"], "LEA EDX, [ESI + 0x78]", "base 槽");
    assert_eq!(amap["0x6f10e029"], "CALL 0x6f0529d0", "软加");
    assert_eq!(amap["0x6f10e05e"], "CALL 0x6f10df50", "尾投 'sil^' 发射体");
    assert_eq!(amap["0x6f10e06b"], "CALL 0x6f109ef0", "撤销支");
    // df50（ws17c asm#0）：报体满写窗站级解码。
    let c = ev10_raw(RAW_C10, SHA_RAW_C10);
    let asm = ev9_asm_map(&c, 0);
    let amap = asm_lookup(asm.clone());
    assert_eq!(
        amap["0x6f10dfb5"], "LEA EDX, [EBP + -0x30]",
        "报基址（直投参）"
    );
    assert_eq!(
        amap["0x6f10df7d"], "MOV dword ptr [EBP + -0x30], 0x5e6c6973",
        "+0x00='sil^'"
    );
    assert_eq!(
        amap["0x6f10df84"], "MOV dword ptr [EBP + -0x2c], 0x6072746c",
        "+0x04='ltr`'"
    );
    assert_eq!(
        amap["0x6f10df8b"], "MOV dword ptr [EBP + -0x28], 0x6072746c",
        "+0x08='ltr`'"
    );
    assert_eq!(
        amap["0x6f10df92"], "MOV dword ptr [EBP + -0x24], ESI",
        "+0x0c=this"
    );
    assert!(
        asm.iter()
            .any(|(a, t)| a == "0x6f10dfaa" && t.starts_with("MOVDQU xmmword ptr [EBP + -0x20]")),
        "MOVDQU 16B 零窗 +0x10..+0x1f"
    );
    // 尾三 dword 值（站级；WS30 ⑥「0x28 窗／+0x20/+0x24=−1」记法勘正 (d)
    // 依据——raw 实读 +0x20=0／+0x24=−1／+0x28=−1，满写窗 0x2C）。
    assert_eq!(
        amap["0x6f10df95"], "MOV dword ptr [EBP + -0x10], 0x0",
        "+0x20=0"
    );
    assert_eq!(
        amap["0x6f10dfa3"], "MOV dword ptr [EBP + -0xc], 0xffffffff",
        "+0x24=−1"
    );
    assert_eq!(
        amap["0x6f10df9c"], "MOV dword ptr [EBP + -0x8], 0xffffffff",
        "+0x28=−1"
    );
    // 满写窗端距机械复数：dword 写域 {−0x30..−0x8}＋MOVDQU 覆盖段——extent
    // ＝(0x30−0x8)+4＝0x2C＝整数差报同构窗。
    let disps = report_write_disps(&asm);
    assert_eq!(
        disps,
        vec![0x8, 0xc, 0x10, 0x24, 0x28, 0x2c, 0x30],
        "df50 dword 写位移集（cookie −0x4 面外）"
    );
    let extent = disps[disps.len() - 1] - disps[0] + 4;
    assert_eq!(
        extent, PROV_REPORT_WINDOW_BYTES,
        "满写窗 0x2C（整数差报同构）"
    );
    // 判定/撤销/出界/直投/返回。
    assert_eq!(amap["0x6f10df67"], "CALL 0x6f10e9a0", "阈值判定");
    assert_eq!(amap["0x6f10df72"], "CALL 0x6f109ef0", "撤销（返 1 支）");
    assert_eq!(
        amap["0x6f10dfcd"], "CALL 0x6f10e380",
        "出界支距离监视（R240 在档）"
    );
    assert_eq!(
        amap["0x6f10dfb9"], "CALL dword ptr [EAX + 0x20]",
        "直投 vt+0x20"
    );
    assert_eq!(amap["0x6f10dfca"], "RET 0x4");
    // e9a0（ws17d asm#1）：soft_sub 标准三参形单推＋mgr 阈值槽。
    let d = ev10_raw(RAW_D10, SHA_RAW_D10);
    let amap = asm_lookup(ev9_asm_map(&d, 1));
    assert_eq!(
        amap["0x6f10e9a3"], "MOV EDX, dword ptr [EBP + 0x8]",
        "param_1（值指针）透传"
    );
    assert_eq!(amap["0x6f10e9a6"], "LEA EAX, [ECX + 0x50]", "零元槽");
    assert_eq!(amap["0x6f10e9aa"], "LEA ECX, [EBP + 0x8]", "dst=自参槽复用");
    assert_eq!(
        amap["0x6f10e9ad"], "CALL 0x6f0528b0",
        "soft_sub 标准三参形（单推）"
    );
    assert_eq!(
        amap["0x6f10e9b2"], "MOVSS XMM0, dword ptr [0x6fbc5fd8]",
        "mgr+0x28 阈值槽装载"
    );
    assert_eq!(amap["0x6f10e9bc"], "AND EAX, 0x7fffffff", "abs 位");
    assert_eq!(
        amap["0x6f10e9c6"], "COMISS XMM0, dword ptr [EBP + 0x8]",
        "阈值 vs |value−零元|"
    );
    assert_eq!(amap["0x6f10e9ca"], "SETA AL");
    assert_eq!(amap["0x6f10e9ce"], "RET 0x4");
    // 产品常量 join。
    assert_eq!(FN_FLOAT_LISTENER_ON_CHANGE, 0x6f10_dc00);
    assert_eq!(FN_THRESHOLD_LIS_LIVE_COMMIT, 0x6f10_dff0);
    assert_eq!(THRESHOLD_LIS_LIVE_COMMIT_SIZE, 134);
    assert_eq!(
        THRESHOLD_LIS_LIVE_COMMIT_CALLERS,
        [0x6f10_e5b0, 0x6f10_e660]
    );
    assert_eq!(THRESHOLD_LIS_LIVE_COMMIT_GETTER, 0x6f10_dffa);
    assert_eq!(THRESHOLD_LIS_LIVE_COMMIT_FLAG_GATE, 0x6f10_e005);
    assert_eq!(THRESHOLD_LIS_LIVE_COMMIT_TAIL, 0x6f10_e05e);
    assert_eq!(FN_THRESHOLD_LIS_EMITTER, 0x6f10_df50);
    assert_eq!(THRESHOLD_LIS_EMITTER_SIZE, 147);
    assert_eq!(
        THRESHOLD_LIS_EMITTER_CALLERS,
        [0x6f10_dc00, 0x6f10_dff0],
        "FloatListener 域与 dff0 收敛域共享发射体"
    );
    assert_eq!(le4(THRESHOLD_LIS_EMITTER_TAG_HEAD), "sil^");
    assert_eq!(le4(THRESHOLD_LIS_EMITTER_TAG_PAIR), "ltr`");
    assert_eq!(THRESHOLD_LIS_EMITTER_PREDICATE_CALL, 0x6f10_df67);
    assert_eq!(THRESHOLD_LIS_EMITTER_UNDO, 0x6f10_df72);
    assert_eq!(THRESHOLD_LIS_EMITTER_OOB, 0x6f10_dfcd);
    assert_eq!(FN_THRESHOLD_LIS_PREDICATE, 0x6f10_e9a0);
    assert_eq!(THRESHOLD_LIS_PREDICATE_SIZE, 49);
    assert_eq!(THRESHOLD_LIS_PRED_SOFTSUB, 0x6f10_e9ad);
    assert_eq!(THRESHOLD_LIS_PRED_ABS, 0x6f10_e9bc);
    assert_eq!(THRESHOLD_LIS_PRED_COMISS, 0x6f10_e9c6);
    assert_eq!(THRESHOLD_LIS_MGR_THRESHOLD_CELL, 0x6fbc_5fd8);
    // 摘要 join 行（CPoReThresholdLis／R240 距离监视）。
    let s = summary_ev10_text();
    assert!(s.contains("'sil^'/'ltr`' 标签对在档 join（E-0278 → CPoReThresholdLis）"));
    assert!(s.contains("df50 出界支 CALL 0x6f10e380（R240 距离监视在档）"));
    // E-0247 FloatListener 同域互证（dc00 在档即引）。
    let e0247 = String::from_utf8(read_evidence("docs/evidence/e0247.md")).unwrap();
    assert!(e0247.contains("FloatListener_OnChange"), "dc00 在档锚");
}

/// N4：软减/除 ABI emu 定谳（WS30 ⑧）——sub/div 站级 asm（ws17b）＋e9e0
/// 尾链推序机械复数（在库 ws16w）＋量化语义/勘正 token＋emu 探针 B 组窗。
#[test]
fn n4_soft_sub_div_abi_and_quantizer_tail_chain() {
    let b = ev10_raw(RAW_B10, SHA_RAW_B10);
    // sub（ws17b asm#2）：ABI (ECX=&dst, EDX=&minuend, 栈arg1=&subtrahend)。
    let amap = asm_lookup(ev9_asm_map(&b, 2));
    assert_eq!(
        amap["0x6f0528b4"], "MOV EAX, dword ptr [EBP + 0x8]",
        "arg1=&subtrahend"
    );
    assert_eq!(
        amap["0x6f0528b7"], "MOV EDX, dword ptr [EDX]",
        "*minuend 读入"
    );
    assert_eq!(amap["0x6f0528bd"], "MOV ESI, ECX", "dst=ECX");
    assert_eq!(
        amap["0x6f0528c4"], "XOR EAX, 0x80000000",
        "b 取负号位对阶（E-0250 L301）"
    );
    assert_eq!(amap["0x6f052999"], "MOV EAX, ESI", "返 &dst");
    assert_eq!(amap["0x6f0529b1"], "RET 0x4", "只清 1 参");
    // div（ws17b asm#3）：ABI (ECX=&dst, EDX=&num, 栈arg1=&den)。
    let amap = asm_lookup(ev9_asm_map(&b, 3));
    assert_eq!(amap["0x6f052af5"], "MOV EDI, EDX", "分子指针");
    assert_eq!(amap["0x6f052af7"], "MOV ESI, ECX", "dst");
    assert_eq!(
        amap["0x6f052af9"], "MOV EDX, dword ptr [EBP + 0x8]",
        "分母指针"
    );
    assert_eq!(amap["0x6f052afe"], "CMP EAX, dword ptr [EDX]", "相等比较");
    assert_eq!(amap["0x6f052b00"], "JZ 0x6f052b1c", "相等快路分支");
    assert_eq!(amap["0x6f052b05"], "CALL 0x6f053ff0", "rcp");
    assert_eq!(amap["0x6f052b0f"], "CALL 0x6f0527e0", "软乘");
    assert_eq!(
        amap["0x6f052b1d"], "MOV dword ptr [ESI], 0x3f800000",
        "相等→1.0f 快路（E-0254 对合）"
    );
    assert_eq!(amap["0x6f052b27"], "RET 0x4");
    // 产品 join。
    assert_eq!(FN_SOFT_SUB, 0x6f05_28b0);
    assert_eq!(FN_SOFT_DIV, 0x6f05_2af0);
    assert_eq!(SOFT_DIV_EQUAL_FAST_STATION, 0x6f05_2b1d);
    // e9e0 尾链推序（在库 ws16w 复用 M 节钉值源）：先推 rate→后推 clamp→
    // CALL sub→EDX=&sub 结果→LEA ECX=&div dst→CALL div（残栈=&rate）。
    let w = ev9_raw(RAW_W, SHA_RAW_W);
    let asm = ev9_asm_map(&w, 5);
    let pos = |addr: &str| -> usize {
        asm.iter()
            .position(|(a, _)| a == addr)
            .unwrap_or_else(|| panic!("站址在钉：{addr}"))
    };
    let (p_rate, p_clamp, p_sub, p_div_dst, p_div) = (
        pos("0x6f10ea50"),
        pos("0x6f10ea54"),
        pos("0x6f10ea55"),
        pos("0x6f10ea5c"),
        pos("0x6f10ea5f"),
    );
    assert!(
        p_rate < p_clamp && p_clamp < p_sub,
        "先推 &[+0x7c](rate)→后推 [EBP+0xc](clamp)→CALL sub"
    );
    assert!(
        p_sub < p_div_dst && p_div_dst < p_div,
        "sub RET 0x4 消费后推参→div（残先推参恰成分母）"
    );
    let amap = asm_lookup(asm);
    assert_eq!(
        amap["0x6f10ea5a"], "MOV EDX, EAX",
        "EDX=&sub 结果（div 分子）"
    );
    assert_eq!(amap["0x6f10ea5c"], "LEA ECX, [EBP + -0x14]", "div dst 槽");
    assert_eq!(amap["0x6f10ea45"], "LEA ECX, [EBP + -0x10]", "sub dst 槽");
    // 切片窗＝emu B 组 emu_start 端点。
    let (w0, w1) = PROV_QUANTIZER_TAIL_CHAIN;
    assert_eq!(w0, parse_hex_station("0x6f10ea45"));
    assert_eq!(w1, parse_hex_station("0x6f10ea64"));
    // emu 探针 B 组（期望值源；窗端点＋链式公式 token）。
    let emu = String::from_utf8(read_evidence("evidence/parsers/probe_e0231ev10_emu.py")).unwrap();
    assert!(
        emu.contains("mu.emu_start(0x6F10EA45, 0, 0, 100000)"),
        "B 组起点"
    );
    assert!(emu.contains("*out = (v − clamp) / rate"), "链式公式 token");
    // 量化语义定谳＋勘正 token（产品注）。
    let rq = read_request_queue_module_src();
    assert!(
        rq.contains("*out=(v−clamp(base+rate·live))/rate"),
        "量化体语义定谳 token"
    );
    assert!(rq.contains("栈参链接形非四参 ABI"), "R244 定谳 token");
    assert!(rq.contains("除法原语（E-0254"), "6f052af0 勘正 token");
    // WS29 ⑤旧不定谳面已销案（产品注零残留）。
    assert!(
        !rq.contains("机械对拍前不定谳"),
        "旧「操作数序候选不定谳」残留"
    );
}

/// N5：表尾站对＋扩容原语（WS30 ⑩）——59B 字节全等孪生（read_bytes 双件
/// 机械对拍）＋callers 恰一／39＋grow asm 三支站级＋Ghidra Ordinal 销案。
#[test]
fn n5_stride8_fill_twins_and_table_grow() {
    let b = ev10_raw(RAW_B10, SHA_RAW_B10);
    // read_bytes 双件前 59B hex 全等＋产品钉值（摘要 S6 同串）。
    let h1 = raw_bytes_hex(&b, "0x6f041f40");
    let h2 = raw_bytes_hex(&b, "0x6f1092a0");
    let hex = |bytes: &[u8]| -> String { bytes.iter().map(|x| format!("{x:02x}")).collect() };
    assert!(h1.len() >= 59 && h2.len() >= 59, "read_bytes 足 59B");
    assert_eq!(hex(&h1[..59]), hex(&h2[..59]), "孪生前 59B 字节全等");
    assert_eq!(hex(&h1[..59]), STRIDE8_FILL_HEX_59, "产品 hex 钉值");
    assert!(STRIDE8_FILL_HEX_59.ends_with("c20c00"), "RET 0xc 尾");
    let s = summary_ev10_text();
    assert!(s.contains("双体 read_bytes 前 59B hex 全等（含 RET 0xc 尾 c20c00）"));
    assert!(s.contains("循环源不推进＝重复填充语义（E-0235「重复填 n 份」join）"));
    // callers（ws17b 列表型序＝32c0/1f40/92a0/1a7430/1a60）。
    let lists_b = raw_string_lists(&b);
    assert_eq!(lists_b.len(), 5, "ws17b 列表型恰五");
    assert_eq!(lists_b[0], ["0x6f043530"], "32c0 callers 恒 clock_sel 上壳");
    assert_eq!(lists_b[1], ["0x6f041af0"], "1f40 callers 恰追加表私有");
    assert_eq!(lists_b[2], ["0x6f1080b0"], "92a0 callers 恰句柄表扩容私有");
    assert_eq!(lists_b[3].len() as u32, 39, "1a7430 callers 恰 39");
    assert_eq!(lists_b[4], ["0x6f041d60"], "1a60 callers 恰逐格走查私有");
    // grow asm（ws17e asm#0）：三支＋回写＋清零回调＋RET 0x8。
    let e = ev10_raw(RAW_E10, SHA_RAW_E10);
    let amap = asm_lookup(ev9_asm_map(&e, 0));
    assert_eq!(
        amap["0x6f1a743a"], "MOV EAX, dword ptr [ESI + 0x10]",
        "容量元数装载"
    );
    assert_eq!(
        amap["0x6f1a743d"], "CMP EBX, EAX",
        "尺寸门 param_1 vs [+0x10]"
    );
    assert_eq!(
        amap["0x6f1a7445"], "SUB EDI, EAX",
        "前保留区=[+0x8]−[+0x10]"
    );
    assert_eq!(amap["0x6f1a744c"], "JZ 0x6f1a747f", "零尺寸支");
    assert_eq!(amap["0x6f1a7450"], "CALL 0x6f1a7410", "EH 帧助手(8)");
    assert_eq!(amap["0x6f1a7458"], "CALL 0x6f1a73f0", "EH 头");
    assert_eq!(
        amap["0x6f1a745d"], "CMP dword ptr [ESI + 0x4], -0x1",
        "首分配门柄=−1"
    );
    assert_eq!(amap["0x6f1a746b"], "CALL 0x6f12062e", "重分配支");
    assert_eq!(amap["0x6f1a7475"], "CALL 0x6f120628", "首分配支");
    assert_eq!(amap["0x6f1a7492"], "CALL 0x6f1205ce", "零尺寸支释放");
    assert_eq!(
        amap["0x6f1a7497"], "MOV dword ptr [ESI + 0x4], 0xffffffff",
        "零尺寸支柄=−1"
    );
    assert_eq!(
        amap["0x6f1a74a3"], "MOV dword ptr [ESI + 0x10], EBX",
        "回写容量"
    );
    assert_eq!(
        amap["0x6f1a74a6"], "MOV dword ptr [ESI + 0xc], EAX",
        "回写数据基=柄+保留"
    );
    assert_eq!(
        amap["0x6f1a74ac"], "MOV dword ptr [ESI + 0x8], EAX",
        "回写总元数"
    );
    assert_eq!(amap["0x6f1a74bc"], "XOR DL, DL", "清零回调 DL=0");
    assert_eq!(amap["0x6f1a74be"], "CALL 0x6f1a75c0", "清零回调");
    assert_eq!(amap["0x6f1a74cb"], "RET 0x8");
    // 产品 join。
    assert_eq!(FN_STRIDE8_FILL_QUERY, 0x6f04_1f40);
    assert_eq!(FN_STRIDE8_FILL_HANDLE, 0x6f10_92a0);
    assert_eq!(STRIDE8_FILL_SIZE, 59);
    assert_eq!(FN_TABLE_GROW_PRIMITIVE, 0x6f1a_7430);
    assert_eq!(TABLE_GROW_SIZE, 158);
    assert_eq!(TABLE_GROW_CALLER_COUNT, 39);
    assert_eq!(TABLE_GROW_CONTAINER_SLOTS, [0x4, 0x8, 0xc, 0x10]);
    assert_eq!(TABLE_GROW_RESIZE_FN, 0x6f120_62e);
    assert_eq!(TABLE_GROW_ALLOC_FN, 0x6f120_628);
    assert_eq!(TABLE_GROW_FREE_FN, 0x6f120_5ce);
    assert_eq!(TABLE_GROW_ZERO_FILL_FN, 0x6f1a_75c0);
    assert_eq!(TABLE_GROW_EH_HELPERS, [0x6f1a_7410, 0x6f1a_73f0]);
    // E-0235 join 在档（重复填 n 份＋6f1a7430 重分配）＋Ghidra 序数销案
    // token（e0231 WS30）。
    let e0235 = String::from_utf8(read_evidence("docs/evidence/e0235.md")).unwrap();
    assert!(e0235.contains("重复填 n 份"), "E-0235 语义 join");
    assert!(e0235.contains("6f1a7430(cap+扩)*4"), "E-0235 扩容 join");
    assert!(
        s.contains("6f1a7430 三支 6f12062e(重分配)/6f120628(分配)/6f1205ce(释放)"),
        "摘要三支行"
    );
}

/// N6：掩码合成全形（WS30 ⑪）——1a60 站级 asm＋转录 fn 对拍 emu C 组 5 向
/// 量（机械解析自 emu 探针 VECT2，不经产品代码）＋E-0267 §4 旗域 join。
#[test]
fn n6_interest_mask_full_form_vectors() {
    let b = ev10_raw(RAW_B10, SHA_RAW_B10);
    // 1a60（ws17b asm#1）站级。
    let amap = asm_lookup(ev9_asm_map(&b, 1));
    assert_eq!(
        amap["0x6f041a69"], "MOVZX EDX, byte ptr [EAX + 0x3f]",
        "选择器字节"
    );
    assert_eq!(amap["0x6f041a6d"], "MOV EBX, 0x10000", "键域基");
    assert_eq!(
        amap["0x6f041a72"], "MOV ESI, dword ptr [EAX + 0x34]",
        "旗域读"
    );
    assert_eq!(amap["0x6f041a7a"], "AND ECX, 0x7", "高 nib&7");
    assert_eq!(amap["0x6f041a80"], "SHL EBX, CL", "键域移位");
    assert_eq!(amap["0x6f041a89"], "SHR EDI, 0x11", "bit17 位选");
    assert_eq!(amap["0x6f041a91"], "AND EDI, 0x1");
    assert_eq!(amap["0x6f041a9a"], "SHR ECX, 0x1a", "bit26");
    assert_eq!(amap["0x6f041aa0"], "SHR ESI, 0x19", "bit25");
    assert_eq!(amap["0x6f041ab4"], "SHR EAX, 0x7", "byte bit7");
    assert_eq!(amap["0x6f041ad0"], "RET", "无栈参返回");
    // emu C 组 VECT2 机械解析（(b3f, d34, want) 三元组行）。
    let emu = String::from_utf8(read_evidence("evidence/parsers/probe_e0231ev10_emu.py")).unwrap();
    let mut vecs: Vec<(u8, u32, u32)> = Vec::new();
    for line in emu.lines() {
        // 先剥行尾注释（VECT2 行带 `# 全零…` 等尾注）。
        let code = line.split('#').next().unwrap_or("").trim();
        let code = code.strip_suffix(',').unwrap_or(code).trim();
        let Some(inner) = code.strip_prefix('(').and_then(|s| s.strip_suffix(')')) else {
            continue;
        };
        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        if parts.len() != 3 {
            continue;
        }
        let (Ok(b3f), Ok(d34), Ok(want)) = (
            u8::from_str_radix(parts[0].trim_start_matches("0x"), 16),
            u32::from_str_radix(parts[1].trim_start_matches("0x"), 16),
            u32::from_str_radix(parts[2].trim_start_matches("0x"), 16),
        ) else {
            continue;
        };
        // VECT2 形判别：b3f 两 hex 位＋d34/want 八 hex 位（B 组浮点向量不
        // 入此形）。
        if parts[0].len() == 4 && parts[1].len() == 10 && parts[2].len() == 10 {
            vecs.push((b3f, d34, want));
        }
    }
    assert_eq!(vecs.len(), 5, "emu C 组向量恰五");
    for (b3f, d34, want) in vecs {
        assert_eq!(
            query_interest_mask(b3f, d34),
            want,
            "掩码向量 b3f={b3f:#04x} d34={d34:#010x}"
        );
    }
    // 产品常量 join。
    assert_eq!(FN_QUERY_INTEREST_MASK, 0x6f04_1a60);
    assert_eq!(QUERY_INTEREST_MASK_SIZE, 113);
    assert_eq!(
        QUERY_INTEREST_MASK_CONSTS,
        [0x1_0000, 0x1000_0000, 0x400_0000, 0x100_0000]
    );
    // E-0267 §4 旗域 join（可通知/墓碑/enter 同旗域）。
    let e0267 = String::from_utf8(read_evidence("docs/evidence/e0267.md")).unwrap();
    assert!(e0267.contains("可通知旗"), "E-0267 可通知旗域");
    assert!(e0267.contains("墓碑"), "E-0267 墓碑域");
    assert!(e0267.contains("enter 位"), "E-0267 enter 位");
    assert!(e0267.contains("NOTIFIABLE"), "E-0267 NOTIFIABLE");
    // 摘要选择支行。
    let s = summary_ev10_text();
    assert!(s.contains("bit26/bit25 二选一支（SHR 0x1a/0x19 AND 1＋SUB 2＋SHL 0x1c/0x1a）"));
    assert!(s.contains("byte bit7 二选一支（SHR 0x7 AND 1＋SUB 2＋SHL 0x18）"));
    // 语义名不取（域界沿留 token）。
    let rpi = String::from_utf8(read_evidence(
        "crates/war3/src/world_runtime/world_sim_sub/region_pool_inner.rs",
    ))
    .unwrap();
    assert!(rpi.contains("语义名不取"), "域界标注沿留 token");
}

/// N7：CAgentTimer 调度上壳对（WS30 ⑨）＋模块档红线＋勘误注记二＋台账/
/// 轨道行 token。
#[test]
fn n7_cagent_timer_shells_and_redlines() {
    let b = ev10_raw(RAW_B10, SHA_RAW_B10);
    // 32c0（ws17b asm#0）：堆首入包装上壳站级。
    let amap = asm_lookup(ev9_asm_map(&b, 0));
    assert_eq!(amap["0x6f0432d0"], "CALL 0x6f04d4f0", "首读原语");
    assert_eq!(amap["0x6f0432e0"], "CALL 0x6f0527b0", "读档写穿链 1");
    assert_eq!(amap["0x6f0432ea"], "CALL 0x6f0527b0", "读档写穿链 2");
    assert_eq!(amap["0x6f0432f5"], "CALL 0x6f04d4f0");
    assert_eq!(amap["0x6f043300"], "CALL 0x6f04d4f0");
    assert_eq!(amap["0x6f04330b"], "CALL 0x6f04d4f0");
    assert_eq!(
        amap["0x6f043328"], "CALL 0x6f043670",
        "AI 域堆首入（R242 join）"
    );
    assert_eq!(
        amap["0x6f043333"], "OR dword ptr [EAX + 0x10], 0x1",
        "周期旗"
    );
    assert_eq!(amap["0x6f04333f"], "XOR EAX, EAX", "零门返 0");
    assert_eq!(amap["0x6f043346"], "RET 0x4");
    // 43530（ws17d asm#0）：clock_sel 分派上壳站级。
    let d = ev10_raw(RAW_D10, SHA_RAW_D10);
    let amap = asm_lookup(ev9_asm_map(&d, 0));
    assert_eq!(
        amap["0x6f043534"], "MOV EBX, dword ptr [0x6fbb82bc]",
        "mgr 单例"
    );
    assert_eq!(amap["0x6f043541"], "LEA EDX, [EDI + 0x8]", "前置 &[this+8]");
    assert_eq!(amap["0x6f043544"], "CALL 0x6f037be0", "前置站（沿留）");
    assert_eq!(amap["0x6f04354f"], "PUSH ESI", "&[this+0x10] 读参");
    assert_eq!(amap["0x6f043550"], "CALL 0x6f04d4f0", "读 [this+0x10]");
    assert_eq!(amap["0x6f043555"], "TEST byte ptr [ESI], 0x4", "bit2 门");
    assert_eq!(
        amap["0x6f04355a"], "MOV EDX, dword ptr [EBX + 0x44]",
        "实时队列槽"
    );
    assert_eq!(
        amap["0x6f043570"], "MOV EDX, dword ptr [EBX + 0x40]",
        "游戏时队列槽"
    );
    assert_eq!(amap["0x6f043561"], "CALL 0x6f0432c0", "分派支 1");
    assert_eq!(amap["0x6f043577"], "CALL 0x6f0432c0", "分派支 2");
    assert_eq!(
        amap["0x6f043566"], "MOV dword ptr [EDI + 0xc], EAX",
        "[this+0xc]=条目"
    );
    assert_eq!(amap["0x6f043583"], "RET 0x4");
    // 产品 join。
    assert_eq!(FN_CTIMER_WAR3_SCHEDULE_IMPL, 0x6f04_2fc0);
    assert_eq!(FN_CAGENT_TIMER_SCHEDULE_SHELL, 0x6f04_32c0);
    assert_eq!(CAGENT_TIMER_SCHEDULE_SHELL_SIZE, 137);
    assert_eq!(CAGENT_TIMER_SCHEDULE_SHELL_INSERT, 0x6f04_3328);
    assert_eq!(CAGENT_TIMER_SCHEDULE_SHELL_PERIODIC, 0x6f04_3333);
    assert_eq!(FN_CAGENT_TIMER_CLOCK_SEL_SHELL, 0x6f04_3530);
    assert_eq!(CAGENT_TIMER_CLOCK_SEL_SHELL_CALLERS.len(), 3);
    assert_eq!(
        CAGENT_TIMER_CLOCK_SEL_SHELL_CALLERS,
        [0x6f04_3590, 0x6f3c_4e30, 0x6f4c_0c90]
    );
    assert_eq!(CAGENT_TIMER_CLOCK_SLOTS, [0x44, 0x40]);
    assert_eq!(
        CAGENT_TIMER_CLOCK_SEL_SHELL_CALLS,
        [0x6f04_3561, 0x6f04_3577]
    );
    // 摘要 join 行（E-0310/timerev3/e0330）。
    let s = summary_ev10_text();
    assert!(s.contains("E-0310 CTimerWar3 vt+0x08 ScheduleImpl"));
    assert!(
        s.contains("clock_sel 分派 [mgr+0x44]／[mgr+0x40]"),
        "E-0310 同槽摘要行"
    );
    assert!(s.contains("timerev3 J2"));
    assert!(s.contains("e0330 G2"));
    // 模块档红线（WS30 全节 token）。
    let rq = read_request_queue_module_src();
    for tok in [
        "WS30 双微体＋三臂旁站双体",
        "零引用站＝遗留构建变体候选",
        "已解析对象直写省解析",
        "WS30 ②体级收口",
        "'^'(0x5e) 尾键族第四键新面",
        "NIpse::CPoReThresholdLis（0x6f960724）",
        "头三站同算法形第四实例",
        "标准三参形单推",
        "两槽两源两谓词",
        "R244 emu 机械定谳",
        "除法原语（E-0254",
        "WS30 CAgentTimer 调度上壳对",
        "E-0310 同 mgr 槽对合",
        "R244 沿留新面",
        "读档写穿",
    ] {
        assert!(rq.contains(tok), "request_queue WS30 红线缺 token：{tok}");
    }
    let rpi = String::from_utf8(read_evidence(
        "crates/war3/src/world_runtime/world_sim_sub/region_pool_inner.rs",
    ))
    .unwrap();
    for tok in [
        "WS30 ⑩体级收口",
        "stride8 重复填充原语",
        "前 59B hex 118 字符全等",
        "fill 非 copy",
        "E-0235「重复填 n 份」语义 join",
        "两尺寸域前保留区扩容原语",
        "Ghidra「Ordinal_401/403/405」实指",
        "WS30 ⑪全形",
        "emu 直跑真字节 5 向量",
        "可通知旗 0x10000000",
        "enter 位 0x1000000",
        "bit17 选通单 bit",
    ] {
        assert!(
            rpi.contains(tok),
            "region_pool_inner WS30 红线缺 token：{tok}"
        );
    }
    // 旧读法残留检查（勘正面）。
    assert!(
        !rpi.contains("表拷贝尾站对，本体沿留"),
        "旧「表拷贝尾站对本体沿留」残留"
    );
    assert!(!rpi.contains("在档面未核＝沿留"), "旧「扩容原语未核」残留");
    // e0231 消费注记七＋勘误注记二＋台账 R245＋轨道前沿行。
    let e0231 = String::from_utf8(read_evidence("docs/evidence/e0231.md")).unwrap();
    for tok in [
        "消费注记七（2026-12-12 WSIM-W8 对局线纯消费写码窗 R245",
        "勘误注记二（2026-12-12 WSIM-W8 R245",
        "6f052af0＝除法原语非「规格化」",
        "6f0527b0＝读档写穿原语非「链式软加」",
        "重复填充原语非「拷贝」",
        "报体满写窗实为 0x2C",
    ] {
        assert!(e0231.contains(tok), "e0231 消费/勘误注记缺 token：{tok}");
    }
    let ledger = String::from_utf8(read_evidence(
        ".zcode/plans/battle-parity-ledger-archive.md",
    ))
    .unwrap();
    assert!(
        ledger.contains("## R245（2026-12-12 WSIM-W8 对局线纯消费写码窗"),
        "台账 R245 节"
    );
    let tr = String::from_utf8(read_evidence("docs/tracks/tr-battle-flow.md")).unwrap();
    assert!(tr.contains("R245"), "tr-battle 流水档 R245");
}

// ── O 节：WSIM-EV11（R246）WS31 ①②③④⑤⑥⑦＋WSIM-EV12（R248）WS32 增补面
//    消费验收（WSIM-W9 纯消费写码窗 R249，2026-12-12；权威面=e0231.md 增补
//    WS31＋WS32＋消费注记八＋勘误注记三＋e0250.md 勘误注记；摘要=
//    e0231-ev11-static.txt 134/134＋e0231-ev12-static.txt 64/64 双跑同哈希；
//    raw ws18a–e 五件（R246）＋ws19a–c 三件（R248）sha256 钉值——asm 全列表
//    机械解码（取消旗写方两变体／双旗装载体／CPoPosBh 薄宿主／装载头段/
//    调度域四体／朝向查询体／格域四通道更新对／区间移除／视窗矩形变更扫/
//    grow 助体）、search_bytes 18 站普查＋word/byte 14 形全零＋vtable dword
//    零命中、callers/xrefs 列表全解（slot19 算术互证 0x6f9cfae4＝vft+0x4c）；
//    勘误注记三 (a)(b) token＋两旗三测位形位算。期望不经产品代码；沿留面
//    （6f3c4e30 handler 对象类/6f4c0c90 子对象类/流 reader RTTI/取消旗 12 体/
//    6f11e850 内层/6f045060 上游 callers/6f053a90 伴站/dff0 条件提交体）＝
//    登记不取证零落码。零 REA job、零 War3.exe 启动/attach、零运行期探针、
//    零视觉判读） ──

use war3::world_runtime::world_sim_sub::region_pool_inner::{
    COMP_TWIN_FILLER_SIZE, DOMAIN_VIEWPORT_NEW_FLAG, DOMAIN_VIEWPORT_RESWEEP_SIZE,
    DOMAIN_VIEWPORT_RESWEEP_TAIL, ENTRY_RANGE_REMOVE_CLAMP, ENTRY_RANGE_REMOVE_IAT,
    ENTRY_RANGE_REMOVE_MEMMOVE, ENTRY_RANGE_REMOVE_OOB, ENTRY_RANGE_REMOVE_SHRINK,
    ENTRY_RANGE_REMOVE_SIZE, FN_COMP_TWIN_FILLER, FN_DOMAIN_VIEWPORT_RESWEEP,
    FN_ENTRY_RANGE_REMOVE, FN_FOURNEIGH_CELL_PROBE, FN_FOURNEIGH_KEY_PROBE, FN_GENERIC_MEMSET,
    FN_GRID_MARK_WRITER, FN_GRID_WINDOW_REMARK, FN_GROW_EH_FRAME_HELPER, FN_GROW_EH_TYPE_HELPER,
    FN_MARK_CLEAR_FOURCHANNEL, FN_MEMSET_DWORD_INNER, FN_PARAM_FOURCHANNEL,
    FN_PROV_DIFF_AGG_DISPATCH, FN_PROV_REQUEST_DOMAIN_FILLER, FOURNEIGH_CELL_PROBE_SIZE,
    FOURNEIGH_KEY_PROBE_CALLS, FOURNEIGH_KEY_PROBE_SIZE, FOURNEIGH_KEY_PROBE_TAIL,
    GENERIC_MEMSET_INNER_CALL, GENERIC_MEMSET_SIZE, GRID_FOURCHANNEL_ALLFAIL,
    GRID_FOURCHANNEL_FIXED_TABLE, GRID_FOURCHANNEL_FULL, GRID_FOURCHANNEL_MASK,
    GRID_FOURCHANNEL_OFFSETS, GRID_MARK_WRITER_CELL6, GRID_MARK_WRITER_REMARK,
    GRID_MARK_WRITER_SIZE, GRID_WINDOW_REMARK_SIZE, GRID_WINDOW_REMARK_SOFTPAIRS,
    GRID_WINDOW_REMARK_WRITES, GROW_EH_FRAME_ELEM_STRIDE, GROW_EH_FRAME_HELPER_CALLS,
    GROW_EH_TYPE_CONST, GROW_EH_TYPE_HELPER_CALLS, MARK_CLEAR_CELL7, MARK_CLEAR_FOURCHANNEL_SIZE,
    MEMSET_DWORD_INNER_LOOP, MEMSET_DWORD_INNER_SHR, MEMSET_DWORD_INNER_SIZE,
    PARAM_FOURCHANNEL_SIZE, PROV_DIFF_AGG_DISPATCH_SIZE, PROV_DIFF_AGG_RESWEEP,
    PROV_REQUEST_DOMAIN_FILLER_SIZE,
};
use war3::world_runtime::world_sim_sub::request_queue::{
    CAGENT_TIMER_AGL_SYNC_GATE, CAGENT_TIMER_AGL_SYNC_INSTALL, CAGENT_TIMER_AGL_SYNC_READS,
    CAGENT_TIMER_AGL_SYNC_RESOLVE, CAGENT_TIMER_AGL_SYNC_SIZE, CAGENT_TIMER_DTOR_CANCEL,
    CAGENT_TIMER_DTOR_SIZE, CAGENT_TIMER_EXT_SLOT9_BASE_CALL, CAGENT_TIMER_EXT_SLOT9_SIZE,
    CAGENT_TIMER_EXT_SLOT9_WORD_READS, CAGENT_TIMER_VT, CAGENT_TIMER_VT_SLOT9,
    CAGENT_TIMER_VT_SLOT9_TARGET, CPOPOSBH_VT48_CUR_GATE, CPOPOSBH_VT48_HOST_SIZE,
    CPOPOSBH_VT48_QUICK_CALL, CPOPOSBH_VT48_TAILJMP, CPRLPROPERTY_LOAD_FIELDS_SIZE,
    CRRLPROP_HDR_CALLERS, CRRLPROP_HDR_FLOAT_CALL, CRRLPROP_HDR_MGR_LOAD,
    CRRLPROP_LOAD_HEADER_CALL, CRRLPROP_LOAD_HEADER_SIZE, FLOAT_LISTENER_DIR_SLOT,
    FLOAT_LISTENER_L_SLOT, FN_CAGENT_TIMER_AGL_SYNC, FN_CAGENT_TIMER_DTOR,
    FN_CPAGENT_TIMER_EXTENDED_SLOT9, FN_CPOPOSBH_VT48_GIS_HOST, FN_CPRLPROPERTY_LOAD_FIELDS,
    FN_CRRLPROP_LOAD_HEADER, FN_HANDLE_SLOT_INSTALL, FN_INSTGEN_CBUFFCRIPPLE,
    FN_PROV_CANCEL_PRIMITIVE, FN_PROV_CANCEL_THIN, FN_PROV_DIR_WRITE_VARIANT,
    FN_PROV_DOUBLE_FLAG_LOADER, FN_PROV_L_WRITE_VARIANT, FN_PROV_ORIENTATION_QUERY,
    FN_PROV_OUTPARAM_TWIN_D, FN_PROV_OUTPARAM_TWIN_F, FN_PROV_QUICK_LANE,
    FN_VERSION_BRACKET_HELPER, HANDLE_SLOT_INSTALL_ADAPT, HANDLE_SLOT_INSTALL_INCREF,
    HANDLE_SLOT_INSTALL_PREP, HANDLE_SLOT_INSTALL_RELEASE, HANDLE_SLOT_INSTALL_SIZE,
    HANDLE_SLOT_INSTALL_SLOT7, HANDLE_SLOT_INSTALL_STORE, INSTGEN_CBUFFCRIPPLE_CALLER,
    INSTGEN_CBUFFCRIPPLE_SIZE, INSTGEN_CBUFFCRIPPLE_SLOT19_ADDR, INSTGEN_CBUFFCRIPPLE_VFT,
    INSTGEN_VERSION_GATE_6047, PROV_CANCEL_FLAG_CENSUS, PROV_CANCEL_FLAG_SET,
    PROV_CANCEL_PRIMITIVE_SIZE, PROV_CANCEL_PRIM_IDEM, PROV_CANCEL_PRIM_MASK,
    PROV_CANCEL_PRIM_RELEASE, PROV_CANCEL_PRIM_SET, PROV_CANCEL_PRIM_UNLINK, PROV_CANCEL_THIN_SET,
    PROV_CANCEL_THIN_SIZE, PROV_CANCEL_THIN_UNLINK, PROV_DIR_WRITE_COMMIT, PROV_DIR_WRITE_GATE,
    PROV_DIR_WRITE_STATION, PROV_DIR_WRITE_VARIANT_SIZE, PROV_DOUBLE_FLAG_DIR_CALL,
    PROV_DOUBLE_FLAG_LOADER_SIZE, PROV_DOUBLE_FLAG_L_CALL, PROV_DOUBLE_FLAG_RESOLVE,
    PROV_L_WRITE_COMMIT, PROV_L_WRITE_DEREF, PROV_L_WRITE_STATION, PROV_L_WRITE_VARIANT_SIZE,
    PROV_ORIENT_CLAMP_CONST, PROV_ORIENT_COMMIT, PROV_ORIENT_COOKIE, PROV_ORIENT_FE70_CALL,
    PROV_ORIENT_LOOP_HEAD, PROV_ORIENT_SIZE, PROV_ORIENT_TAG_STATION, PROV_ORIENT_VT8_CALL,
    PROV_ORIENT_WRITEBACK_D4, PROV_ORIENT_WRITEBACK_D8, PROV_OUTPARAM_CURSOR_STATIONS,
    PROV_OUTPARAM_TWIN_SIZE, PROV_QUICK_LANE_ADVANCE_CALL, PROV_QUICK_LANE_CANCEL_CALL,
    PROV_QUICK_LANE_ORIENT_CALL, PROV_QUICK_LANE_SIZE, VERSION_BRACKET_HELPER_CALLER_COUNT,
    VERSION_BRACKET_HELPER_SIZE, VERSION_BRACKET_HELPER_XREF_COUNT,
};

const SHA_SUMMARY_EV12: &str = "df69b27fbf6501788fd644aa40237680508d5e5eca3b7677d95254bc6de97e58";
const SHA_PROBE_EV12: &str = "1de9e94992d33f8781946eabcb12be252c5497a1130b989af2ed1776d5555cff";
const SHA_PROBE_EV11: &str = "70a994d6de80dc9f5b411fcb6902ae14b0091eb9049b5d378e0c8b7e2c20c9ab";
const SHA_SUMMARY_EV11: &str = "e115d62cd0d38caa36a3eb4ac9ca12765be445e908834b2cc16d923d736bb98e";
const SUMMARY_PATH_EV12: &str = "evidence/summaries/e0231-ev12-static.txt";
const SUMMARY_PATH_EV11: &str = "evidence/summaries/e0231-ev11-static.txt";
const RAW_A12: &str = "evidence/raw/out-20261212013431-ws19a-ev12a-sidebodies-dloy.json";
const RAW_B12: &str = "evidence/raw/out-20261212013436-ws19b-ev12b-callers-vtable-flags-0wqp.json";
const RAW_C12: &str = "evidence/raw/out-20261212013849-ws19c-ev12c-dualwrite-caller-gq4n.json";
const RAW_A11: &str = "evidence/raw/out-20261212005044-ws18a-ev11a-provbodies-sz8j.json";
const RAW_C11: &str = "evidence/raw/out-20261212005108-ws18c-ev11c-growhelpers-3kzy.json";
const RAW_E11: &str = "evidence/raw/out-20261212005714-ws18e-ev11e-aggsides-ec5t.json";
/// WSIM-EV11/EV12 raw 钉值（摘要 §0 PIN 行对合；ws18b/d/ws17e 复用 N 节钉）。
const SHA_RAW_A12: &str = "a26b239af7707c5b1e39512e5eaf4fa46dc0d4e4baf27bb9ba7dd259a012a70e";
const SHA_RAW_B12: &str = "b6b0cdf50df3d263693dcbd44ee9d95ab9a0823a2f7344020de8411e817d8c44";
const SHA_RAW_C12: &str = "80a5c07918ef4647143419106c0570b1d59986ba04e9a7d35967406aa723e696";
const SHA_RAW_A11: &str = "6a46c4fb621479927048af222481e518e4a1d13aef2f15794bbabc4135853909";
const SHA_RAW_C11: &str = "26d0754eeee0595ace3e1c269bc38a4d8b7de3f6c451c9e014cb2dc4c5a876c7";
const SHA_RAW_E11: &str = "e0a7bddf979b382cced13e5a6da870e5902c5042a1ef699d40f78375deb24bfe";

fn ev12_raw(path: &str, sha: &str) -> String {
    let bytes = read_evidence(path);
    assert_eq!(sha256_lf_hex(&bytes), sha, "WSIM-EV11/EV12 raw 钉值 {path}");
    String::from_utf8(bytes).unwrap()
}

/// ws19b search_bytes dict normalized_result → matches 地址有序表（structured
/// Content 展开形：pattern 定位→首个 `"matches": [` 块逐条取 `"0x…"`）。
fn ev12_search_matches(json: &str, pat: &str) -> Vec<String> {
    let pat_key = format!("\"pattern\": \"{pat}\"");
    let at = json
        .find(&pat_key)
        .unwrap_or_else(|| panic!("search_bytes pattern {pat} 在钉"));
    let mk = "\"matches\": [";
    let open = at + json[at..].find(mk).expect("matches 块在钉") + mk.len();
    let close = open + json[open..].find(']').expect("matches 块闭合");
    // matches 条目＝对象形 `{"address": "0x…", ...}`（内嵌 procedure 对象亦带
    // address——括深扫描：depth==1（条目顶层）首个 address 键＝条目址）。
    let block = &json[open..close];
    let key = "\"address\": \"0x";
    let bytes = block.as_bytes();
    let mut out: Vec<String> = Vec::new();
    let mut depth: i32 = 0;
    let mut i = 0usize;
    while i < block.len() {
        match bytes[i] {
            b'{' => depth += 1,
            b'}' => depth -= 1,
            b'"' if depth == 1 && block[i..].starts_with(key) => {
                let rest = &block[i + key.len()..];
                let end = rest.find('"').expect("address 值闭合");
                out.push(rest[..end].to_string());
                i += key.len() + end;
            }
            _ => {}
        }
        i += 1;
    }
    out
}

fn parse_u32_hex(s: &str) -> u32 {
    u32::from_str_radix(s.trim().trim_start_matches("0x"), 16).expect("hex 站址")
}

/// O0：EV11/EV12 摘要/探针/raw 钉值全链（134/134＋64/64；PIN 行对合）。
#[test]
fn o0_ev11_ev12_summary_probe_raw_pins() {
    assert_eq!(
        sha256_lf_hex(&read_evidence(SUMMARY_PATH_EV11)),
        SHA_SUMMARY_EV11,
        "EV11 摘要钉值"
    );
    assert_eq!(
        sha256_lf_hex(&read_evidence(SUMMARY_PATH_EV12)),
        SHA_SUMMARY_EV12,
        "EV12 摘要钉值"
    );
    assert_eq!(
        sha256_lf_hex(&read_evidence("evidence/parsers/probe_e0231ev11_static.py")),
        SHA_PROBE_EV11,
        "EV11 静态探针钉值"
    );
    assert_eq!(
        sha256_lf_hex(&read_evidence("evidence/parsers/probe_e0231ev12_static.py")),
        SHA_PROBE_EV12,
        "EV12 静态探针钉值"
    );
    for (path, sha) in [
        (RAW_A12, SHA_RAW_A12),
        (RAW_B12, SHA_RAW_B12),
        (RAW_C12, SHA_RAW_C12),
        (RAW_A11, SHA_RAW_A11),
        (RAW_C11, SHA_RAW_C11),
        (RAW_E11, SHA_RAW_E11),
    ] {
        let bytes = read_evidence(path);
        assert_eq!(sha256_lf_hex(&bytes), sha, "EV11/EV12 raw 钉值 {path}");
    }
    let s12 = String::from_utf8(read_evidence(SUMMARY_PATH_EV12)).unwrap();
    // EV12 摘要 PIN 行＝截断 16 hex＋…形（`[PASS] S0 ws19a sha256 PIN — …`）。
    for (tag, sha) in [
        ("ws19a", SHA_RAW_A12),
        ("ws19b", SHA_RAW_B12),
        ("ws19c", SHA_RAW_C12),
        ("ws16q(in-lib)", SHA_RAW_Q),
    ] {
        let pin = format!("{tag} sha256 PIN — {}…", &sha[..16]);
        assert!(s12.contains(&pin), "EV12 摘要 PIN 行缺：{tag}");
    }
    assert!(s12.contains("PASS=64 FAIL=0"), "EV12 摘要总数行");
    let s11 = String::from_utf8(read_evidence(SUMMARY_PATH_EV11)).unwrap();
    assert!(s11.contains("PASS=134 FAIL=0"), "EV11 摘要总数行");
}

/// O1：取消旗写读闭环（WS32 ⑤③）——写方两变体站级 asm 机械解码（幂等门/
/// 置旗/断链/引用释放/bit1·bit2 清）＋普查 18 站（两 ModRM 形 14+4 与产品
/// census 表逐位对合）＋word/byte 小形 14 式全零＋vtable dword 零命中＋
/// 一旗两测位形位算（word[+0x12] bit0 ⇔ dword[+0x10] bit16）＋comp 零元
/// 写站/镜像兄弟体普查成员 join。
#[test]
fn o1_cancel_flag_write_read_closure() {
    let a = ev12_raw(RAW_A12, SHA_RAW_A12);
    // 434f0（ws19a STR#6）：取消/注销原语站级。
    let amap = asm_lookup(ev9_asm_map(&a, 6));
    assert_eq!(
        amap["0x6f0434f3"], "MOV EAX, dword ptr [ESI + 0xc]",
        "关联条目装载"
    );
    assert_eq!(
        amap["0x6f0434fa"], "TEST byte ptr [EAX + 0x12], 0x1",
        "幂等门（word+0x12 bit0）"
    );
    assert_eq!(
        amap["0x6f043500"], "OR dword ptr [EAX + 0x10], 0x10000",
        "取消旗置位（写方独占 dword OR imm32 形）"
    );
    assert_eq!(amap["0x6f043507"], "MOV dword ptr [ESI + 0xc], 0x0", "断链");
    assert_eq!(
        amap["0x6f043515"], "DEC dword ptr [ECX + 0x4]",
        "关联对象引用释放"
    );
    assert_eq!(amap["0x6f04351c"], "CALL dword ptr [EAX]", "vt slot0 释放");
    assert_eq!(
        amap["0x6f043525"], "AND dword ptr [ESI + 0x10], 0xfffffff9",
        "bit1/bit2 清除"
    );
    // 11f530（ws19a STR#7）：+0xbc 槽薄变体站级。
    let amap = asm_lookup(ev9_asm_map(&a, 7));
    assert_eq!(amap["0x6f11f530"], "MOV EAX, dword ptr [ECX + 0xbc]");
    assert_eq!(
        amap["0x6f11f53a"], "OR dword ptr [EAX + 0x10], 0x10000",
        "薄变体置旗"
    );
    assert_eq!(amap["0x6f11f541"], "MOV dword ptr [ECX + 0xbc], 0x0");
    // 普查 18 站（ws19b search_bytes 两 ModRM 形 14+4）＋产品 census 表对合。
    let b = ev12_raw(RAW_B12, SHA_RAW_B12);
    let form48 = ev12_search_matches(&b, "81 48 10 00 00 01");
    let form49 = ev12_search_matches(&b, "81 49 10 00 00 01");
    assert_eq!(form48.len(), 14, "81 48 形 14 站");
    assert_eq!(form49.len(), 4, "81 49 形 4 站");
    let mut census_raw: Vec<u32> = form48.iter().map(|s| parse_u32_hex(s)).collect();
    census_raw.extend(form49.iter().map(|s| parse_u32_hex(s)));
    assert_eq!(
        PROV_CANCEL_FLAG_CENSUS,
        census_raw.as_slice(),
        "产品 census 表＝raw 18 站逐位（14+4 序）"
    );
    for pat in [
        "81 4a 10 00 00 01",
        "81 4b 10 00 00 01",
        "81 4d 10 00 00 01",
        "81 4e 10 00 00 01",
        "81 4f 10 00 00 01",
    ] {
        assert!(
            ev12_search_matches(&b, pat).is_empty(),
            "其余 ModRM 形零命中：{pat}"
        );
    }
    for pat in [
        "66 83 48 12 01",
        "66 83 49 12 01",
        "66 83 4a 12 01",
        "66 83 4b 12 01",
        "66 83 4d 12 01",
        "66 83 4e 12 01",
        "66 83 4f 12 01",
        "c6 48 12 01",
        "c6 49 12 01",
        "c6 4a 12 01",
        "c6 4b 12 01",
        "c6 4d 12 01",
        "c6 4e 12 01",
        "c6 4f 12 01",
    ] {
        assert!(
            ev12_search_matches(&b, pat).is_empty(),
            "word/byte 小形零命中（写方独占 dword 形）：{pat}"
        );
    }
    // 一旗两测位形位算（勘误注记三 (b)）：前门＝MOVZX word [+0x12]→NOT→
    // TEST AL,1；后门＝MOV dword [+0x10]→SHR 0x10→NOT→TEST AL,1——两测读数
    // 对任意旗值恒等（均＝!bit16），旗总数 2 非 3。
    assert_eq!(
        PROV_CANCEL_FLAG_SET, ENTRY_FLAG_SUPPRESS,
        "取消旗＝bit16 同值"
    );
    assert_eq!(FIRE_GATE_WORD_GATE_OFFSET, 0x12);
    for flags in [
        0x8abc_1234u32,
        0x0001_0000,
        0x0000_0000,
        0xffff_ffff,
        0x0001_0001,
        0x0002_0000,
    ] {
        let word_at_12 = (flags >> 16) & 0xffff; // MOVZX word [+0x12]（旗 dword 高半）
        let front = (!word_at_12) & 1; // 前门 TEST AL,1（0＝bit16 已置→不派发直接 free）
        let back = (!(flags >> 0x10)) & 1; // 后门复检（SHR 0x10 后 NOT；TEST AL,1）
        assert_eq!(front, back, "一旗两测恒等：flags={flags:#x}");
        assert_eq!(
            front,
            u32::from(flags & ENTRY_FLAG_SUPPRESS == 0),
            "前门失败 ⇔ 取消旗 bit16 已置：flags={flags:#x}"
        );
    }
    // 产品常量 join（写方两变体全站）。
    assert_eq!(FN_PROV_CANCEL_PRIMITIVE, 0x6f04_34f0);
    assert_eq!(PROV_CANCEL_PRIMITIVE_SIZE, 59);
    assert_eq!(PROV_CANCEL_PRIM_IDEM, 0x6f04_34fa);
    assert_eq!(PROV_CANCEL_PRIM_SET, 0x6f04_3500);
    assert_eq!(PROV_CANCEL_PRIM_UNLINK, 0x6f04_3507);
    assert_eq!(PROV_CANCEL_PRIM_RELEASE, 0x6f04_3515);
    assert_eq!(PROV_CANCEL_PRIM_MASK, 0x6f04_3525);
    assert_eq!(FN_PROV_CANCEL_THIN, 0x6f11_f530);
    assert_eq!(PROV_CANCEL_THIN_SIZE, 28);
    assert_eq!(PROV_CANCEL_THIN_SET, 0x6f11_f53a);
    assert_eq!(PROV_CANCEL_THIN_UNLINK, 0x6f11_f541);
    // comp 零元写站/镜像兄弟体＝普查族成员（站级 join；本体沿留不变）。
    assert!(PROV_CANCEL_FLAG_CENSUS.contains(&0x6f11_df4f));
    assert!(PROV_CANCEL_FLAG_CENSUS.contains(&0x6f11_dfcf));
    assert_eq!(COMP_ENQUEUE_ZERO_CELL, 0x6f11_df40);
    assert_eq!(COMP_MIRROR_SIBLING, 0x6f11_dfc0);
    // 排队体/撤销体站＝L 节在档站 join。
    assert!(PROV_CANCEL_FLAG_CENSUS.contains(&0x6f10_9e4f));
    assert!(PROV_CANCEL_FLAG_CENSUS.contains(&0x6f10_9efa));
}

/// O2：dff0 双上游＋双旗装载体（WS31 ①＋WS32 ⑥）——e5b0/e660 站级 asm
/// 机械解码（flag 门/写槽 dir=[lis+0x54]·L=[lis+0x50]/条件提交）＋6f045060
/// 站级（句柄解析/dir 臂 flag=0/L 臂 flag=1）＋e5b0/e660 callers 恰一共享。
#[test]
fn o2_dff0_upstream_dual_flag_loader() {
    let a11 = ev12_raw(RAW_A11, SHA_RAW_A11);
    // e5b0（ws18a result#1＝STR#0）。
    let amap = asm_lookup(ev9_asm_map(&a11, 0));
    assert_eq!(
        amap["0x6f10e5b3"], "CMP dword ptr [EBP + 0xc], 0x0",
        "flag 门"
    );
    assert_eq!(
        amap["0x6f10e5ba"], "MOV dword ptr [ECX + 0x54], EAX",
        "dir=[lis+0x54] 直写"
    );
    assert_eq!(amap["0x6f10e5bf"], "CALL 0x6f10dff0", "flag≠0 条件提交");
    // e660（ws18a result#3＝STR#1）。
    let amap = asm_lookup(ev9_asm_map(&a11, 1));
    assert_eq!(amap["0x6f10e66a"], "MOV EAX, dword ptr [EAX]", "解参");
    assert_eq!(
        amap["0x6f10e66c"], "MOV dword ptr [ECX + 0x50], EAX",
        "L=[lis+0x50] 解引用写"
    );
    assert_eq!(amap["0x6f10e671"], "CALL 0x6f10dff0");
    // 6f045060（ws19c STR#0）双旗装载体。
    let c = ev12_raw(RAW_C12, SHA_RAW_C12);
    let amap = asm_lookup(ev9_asm_map(&c, 0));
    assert_eq!(amap["0x6f04506a"], "CALL 0x6f037350", "句柄解析");
    assert_eq!(
        amap["0x6f045078"], "CALL 0x6f10e5b0",
        "dir 臂（flag=0 延迟写）"
    );
    assert_eq!(
        amap["0x6f045084"], "CALL 0x6f10e660",
        "L 臂（flag=1 提交写）"
    );
    // e5b0/e660 自身 callers＝单一共享 6f045060（ws19b callers 两件）。
    let b = ev12_raw(RAW_B12, SHA_RAW_B12);
    let lists = raw_string_lists(&b);
    assert_eq!(lists[0], vec!["0x6f045060"], "e5b0 callers 恰一");
    assert_eq!(lists[1], vec!["0x6f045060"], "e660 callers 恰一");
    // 产品常量 join＋E-0247 L180 字段槽单源。
    assert_eq!(FN_PROV_DOUBLE_FLAG_LOADER, 0x6f04_5060);
    assert_eq!(PROV_DOUBLE_FLAG_LOADER_SIZE, 46);
    assert_eq!(PROV_DOUBLE_FLAG_RESOLVE, 0x6f04_506a);
    assert_eq!(PROV_DOUBLE_FLAG_DIR_CALL, 0x6f04_5078);
    assert_eq!(PROV_DOUBLE_FLAG_L_CALL, 0x6f04_5084);
    assert_eq!(FN_PROV_DIR_WRITE_VARIANT, 0x6f10_e5b0);
    assert_eq!(PROV_DIR_WRITE_VARIANT_SIZE, 24);
    assert_eq!(PROV_DIR_WRITE_GATE, 0x6f10_e5b3);
    assert_eq!(PROV_DIR_WRITE_STATION, 0x6f10_e5ba);
    assert_eq!(PROV_DIR_WRITE_COMMIT, 0x6f10_e5bf);
    assert_eq!(FN_PROV_L_WRITE_VARIANT, 0x6f10_e660);
    assert_eq!(PROV_L_WRITE_VARIANT_SIZE, 26);
    assert_eq!(PROV_L_WRITE_DEREF, 0x6f10_e66a);
    assert_eq!(PROV_L_WRITE_STATION, 0x6f10_e66c);
    assert_eq!(PROV_L_WRITE_COMMIT, 0x6f10_e671);
    assert_eq!(FLOAT_LISTENER_DIR_SLOT, 0x54);
    assert_eq!(FLOAT_LISTENER_L_SLOT, 0x50);
    assert_eq!(
        THRESHOLD_LIS_LIVE_COMMIT_CALLERS,
        [FN_PROV_DIR_WRITE_VARIANT, FN_PROV_L_WRITE_VARIANT],
        "dff0 callers＝双上游写变体（WS31 ①升级）"
    );
}

/// O3：CPoPosBh 薄宿主＋快路体＋CRlProperty 装载链（WS31 ①④⑦＋WS32 ③④）
/// ——6f11f510 站级（同条目门/快路/尾跳）＋6f10d700 头站＋a480 站级（float/
/// 双 dword/双子容器/mgr/句柄×2）＋callers 11 站含 0x6f10d700＋出参读原语对
/// 游标推进站对。
#[test]
fn o3_cpoposhb_host_and_crlproperty_load_chain() {
    let a11 = ev12_raw(RAW_A11, SHA_RAW_A11);
    // 6f11f510（ws18a result#5＝STR#2）。
    let amap = asm_lookup(ev9_asm_map(&a11, 2));
    assert_eq!(
        amap["0x6f11f516"], "CMP EAX, dword ptr [ECX + 0xbc]",
        "同条目门"
    );
    assert_eq!(amap["0x6f11f51e"], "CALL 0x6f11ea40", "快路");
    assert_eq!(
        amap["0x6f11f52b"], "JMP 0x6f10ac50",
        "尾跳＝WS30 ②「1 直调站」本体"
    );
    // 6f10d700（ws18a result#7＝STR#3）。
    let amap = asm_lookup(ev9_asm_map(&a11, 3));
    assert_eq!(amap["0x6f10d70b"], "CALL 0x6f10a480", "装载头段头站");
    assert_eq!(amap["0x6f10d715"], "CALL 0x6f10a580", "dest+0x50");
    assert_eq!(amap["0x6f10d71f"], "CALL 0x6f10a580", "dest+0x60");
    assert_eq!(amap["0x6f10d729"], "CALL 0x6f0527b0", "dest+0x70");
    assert_eq!(amap["0x6f10d739"], "JMP 0x6f04d4f0", "dest+0x74 尾跳");
    // 出参读原语对（ws18a result#9/11＝STR#4/5）：游标推进站对。
    let amap = asm_lookup(ev9_asm_map(&a11, 4));
    assert_eq!(
        amap["0x6f04d4e5"], "ADD dword ptr [ESI + 0x14], 0x4",
        "d4c0 游标推进"
    );
    let amap = asm_lookup(ev9_asm_map(&a11, 5));
    assert_eq!(
        amap["0x6f04d515"], "ADD dword ptr [ESI + 0x14], 0x4",
        "d4f0 游标推进"
    );
    // a480（ws19a STR#10）装载头段站级＋callers 11 站。
    let a12 = ev12_raw(RAW_A12, SHA_RAW_A12);
    let amap = asm_lookup(ev9_asm_map(&a12, 10));
    assert_eq!(amap["0x6f10a48d"], "LEA EDX, [EBX + 0x44]");
    assert_eq!(amap["0x6f10a490"], "CALL 0x6f0527b0", "float→dest+0x44");
    assert_eq!(amap["0x6f10a49b"], "CALL 0x6f04d4f0", "dest+0x48 dword");
    assert_eq!(amap["0x6f10a4a6"], "CALL 0x6f04d4c0", "dest+0x4c dword");
    assert_eq!(
        amap["0x6f10a4bd"], "MOV ECX, dword ptr [0x6fbc5fb0]",
        "全局 mgr"
    );
    assert_eq!(amap["0x6f10a4c4"], "CALL 0x6f108da0", "句柄");
    assert_eq!(amap["0x6f10a4d8"], "MOV dword ptr [EBX + 0x1c], EAX");
    assert_eq!(amap["0x6f10a4e4"], "MOV dword ptr [EBX + 0x20], EAX");
    let callers_a480: Vec<u32> = raw_string_lists(&a12)
        .into_iter()
        .next()
        .expect("a480 callers 列表")
        .iter()
        .map(|s| parse_u32_hex(s))
        .collect();
    assert_eq!(callers_a480, CRRLPROP_HDR_CALLERS, "a480 callers 恰 11");
    assert!(callers_a480.contains(&0x6f10_d700), "0x6f10d700∈中");
    // 产品常量 join。
    assert_eq!(FN_CPOPOSBH_VT48_GIS_HOST, 0x6f11_f510);
    assert_eq!(CPOPOSBH_VT48_HOST_SIZE, 32);
    assert_eq!(CPOPOSBH_VT48_CUR_GATE, 0x6f11_f516);
    assert_eq!(CPOPOSBH_VT48_QUICK_CALL, 0x6f11_f51e);
    assert_eq!(CPOPOSBH_VT48_TAILJMP, 0x6f11_f52b);
    assert_eq!(FN_PROV_QUICK_LANE, 0x6f11_ea40);
    assert_eq!(PROV_QUICK_LANE_SIZE, 35);
    assert_eq!(PROV_QUICK_LANE_CANCEL_CALL, 0x6f11_ea43);
    assert_eq!(PROV_QUICK_LANE_ORIENT_CALL, 0x6f11_ea4a);
    assert_eq!(PROV_QUICK_LANE_ADVANCE_CALL, 0x6f11_ea5c);
    assert_eq!(FN_CPRLPROPERTY_LOAD_FIELDS, 0x6f10_d700);
    assert_eq!(CPRLPROPERTY_LOAD_FIELDS_SIZE, 62);
    assert_eq!(CRRLPROP_LOAD_HEADER_CALL, 0x6f10_d70b);
    assert_eq!(FN_CRRLPROP_LOAD_HEADER, 0x6f10_a480);
    assert_eq!(CRRLPROP_LOAD_HEADER_SIZE, 108);
    assert_eq!(CRRLPROP_HDR_FLOAT_CALL, 0x6f10_a490);
    assert_eq!(CRRLPROP_HDR_MGR_LOAD, 0x6f10_a4bd);
    assert_eq!(FN_PROV_OUTPARAM_TWIN_D, 0x6f04_d4c0);
    assert_eq!(FN_PROV_OUTPARAM_TWIN_F, 0x6f04_d4f0);
    assert_eq!(PROV_OUTPARAM_TWIN_SIZE, 48);
    assert_eq!(PROV_OUTPARAM_CURSOR_STATIONS, [0x6f04_d4e5, 0x6f04_d515]);
    assert!(PROV_INSERT_CALLERS.contains(&0x6f11_eb30));
}

/// O4：调度域四体＋CAgentTimer vt slot9 新钉＋类属双钉（WS31 ②＋WS32 ④）
/// ——slot19 vft 算术互证（xref 0x6f9cfae4＝0x6f9cfa98+0x4c）＋3c4e30 非槽
/// 三验（callers 39 全 .text/xrefs 41 无 .rdata/vtable dword 形零命中）＋
/// 4c0c90 唯一 caller＋调度域/句柄槽安装产品常量 join（6f037be0 站级 asm
/// 属 ws18b 在库件——站值自 WS31 ② 摘要 token 断言 O8 承载）。
#[test]
fn o4_sched_domain_and_class_genera() {
    let b = ev12_raw(RAW_B12, SHA_RAW_B12);
    let lists = raw_string_lists(&b);
    // callers：3c4e30 恰 39／4c0c90 恰 [0x6f5cea60]。
    assert_eq!(lists[2].len(), 39, "3c4e30 callers 恰 39");
    assert_eq!(lists[3], vec!["0x6f5cea60"], "4c0c90 唯一 caller");
    // xrefs：3c4e30 恰 41 全 .text（无 .rdata vtable 项）；4c0c90 含 slot19
    // 算术互证站。
    assert_eq!(lists[4].len(), 41, "3c4e30 xrefs 恰 41");
    let text_lo = 0x6f00_1000u32;
    let text_hi = 0x6f94_e000u32;
    for x in &lists[4] {
        let v = parse_u32_hex(x);
        assert!(v >= text_lo && v < text_hi, "3c4e30 xref 全 .text：{x}");
    }
    assert_eq!(
        lists[5],
        vec!["0x6f5cea69", "0x6f9cfae4"],
        "4c0c90 xrefs 双站"
    );
    assert_eq!(
        parse_u32_hex(&lists[5][1]) - INSTGEN_CBUFFCRIPPLE_VFT,
        0x4c,
        "slot19 算术互证＝vft+0x4c"
    );
    // vtable dword 两形 search 零命中（search 域不含未分析 .rdata 局限注记）。
    assert!(
        ev12_search_matches(&b, "30 4e 3c 6f").is_empty(),
        "3c4e30 dword"
    );
    assert!(
        ev12_search_matches(&b, "90 c0 4c 6f").is_empty(),
        "4c0c90 dword"
    );
    // 产品常量 join。
    assert_eq!(FN_INSTGEN_CBUFFCRIPPLE, 0x6f4c_0c90);
    assert_eq!(INSTGEN_CBUFFCRIPPLE_SIZE, 277);
    assert_eq!(INSTGEN_CBUFFCRIPPLE_VFT, 0x6f9c_fa98);
    assert_eq!(INSTGEN_CBUFFCRIPPLE_SLOT19_ADDR, 0x6f9c_fae4);
    assert_eq!(INSTGEN_CBUFFCRIPPLE_CALLER, 0x6f5c_ea60);
    assert_eq!(INSTGEN_VERSION_GATE_6047, 0x179f);
    assert_eq!(FN_VERSION_BRACKET_HELPER, 0x6f3c_4e30);
    assert_eq!(VERSION_BRACKET_HELPER_SIZE, 197);
    assert_eq!(VERSION_BRACKET_HELPER_CALLER_COUNT, 39);
    assert_eq!(VERSION_BRACKET_HELPER_XREF_COUNT, 41);
    assert_eq!(
        CAGENT_TIMER_CLOCK_SEL_SHELL_CALLERS,
        [0x6f04_3590, 0x6f3c_4e30, 0x6f4c_0c90],
        "1 直调＋2 vt slot9 虚调"
    );
    // slot9 新钉＋调度域产品常量（站值＝WS31 ② 摘要/asm 在库件对合）。
    assert_eq!(CAGENT_TIMER_VT, 0x6f95_254c);
    assert_eq!(CAGENT_TIMER_VT_SLOT9, 0x6f95_2570);
    assert_eq!(CAGENT_TIMER_VT_SLOT9_TARGET, 0x6f04_3530);
    assert_eq!(
        CAGENT_TIMER_VT_SLOT9_TARGET, FN_CAGENT_TIMER_CLOCK_SEL_SHELL,
        "slot9 槽值＝clock_sel 分派上壳"
    );
    assert_eq!(FN_CPAGENT_TIMER_EXTENDED_SLOT9, 0x6f04_3590);
    assert_eq!(CAGENT_TIMER_EXT_SLOT9_SIZE, 54);
    assert_eq!(CAGENT_TIMER_EXT_SLOT9_BASE_CALL, 0x6f04_359b);
    assert_eq!(
        CAGENT_TIMER_EXT_SLOT9_WORD_READS,
        [0x6f04_35a6, 0x6f04_35b1]
    );
    assert_eq!(FN_CAGENT_TIMER_AGL_SYNC, 0x6f03_7be0);
    assert_eq!(CAGENT_TIMER_AGL_SYNC_SIZE, 103);
    assert_eq!(CAGENT_TIMER_AGL_SYNC_READS, [0x6f03_7bf0, 0x6f03_7bfb]);
    assert_eq!(CAGENT_TIMER_AGL_SYNC_RESOLVE, 0x6f03_7c06);
    assert_eq!(CAGENT_TIMER_AGL_SYNC_GATE, 0x6f03_7c2c);
    assert_eq!(CAGENT_TIMER_AGL_SYNC_INSTALL, 0x6f03_7c3a);
    assert_eq!(FN_CAGENT_TIMER_DTOR, 0x6f04_2e10);
    assert_eq!(CAGENT_TIMER_DTOR_SIZE, 101);
    assert_eq!(CAGENT_TIMER_DTOR_CANCEL, 0x6f04_2e46);
    assert_eq!(FN_HANDLE_SLOT_INSTALL, 0x6f03_80b0);
    assert_eq!(HANDLE_SLOT_INSTALL_SIZE, 89);
    assert_eq!(HANDLE_SLOT_INSTALL_PREP, 0x6f03_80bf);
    assert_eq!(HANDLE_SLOT_INSTALL_SLOT7, 0x6f03_80ca);
    assert_eq!(HANDLE_SLOT_INSTALL_ADAPT, 0x6f03_80d1);
    assert_eq!(HANDLE_SLOT_INSTALL_RELEASE, 0x6f03_80ea);
    assert_eq!(HANDLE_SLOT_INSTALL_INCREF, 0x6f03_80fb);
    assert_eq!(HANDLE_SLOT_INSTALL_STORE, 0x6f03_80fe);
}

/// O5：六汇聚旁站体（WS31 ⑤）站级机械解码（ws18e）——格域标记写体
/// （汇聚/格窗重标/[cell+6]=CL 字节写）＋标记清零 [cell+7]=0＋固定表首推＋
/// prov 请求域装载体（live 读＋pos(v) 求值/格区间/16B 窗）＋域差汇聚尾投
/// 视窗矩形变更扫。
#[test]
fn o5_grid_side_bodies_ws31_5() {
    let e11 = ev12_raw(RAW_E11, SHA_RAW_E11);
    // 6f108780（ws18e result#1＝STR#0）。
    let amap = asm_lookup(ev9_asm_map(&e11, 0));
    assert_eq!(amap["0x6f1087f1"], "CALL 0x6f041860", "四分量软乘汇聚");
    assert_eq!(amap["0x6f108803"], "CALL 0x6f1081d0", "格窗重标");
    assert_eq!(
        amap["0x6f10883e"], "MOV byte ptr [EAX + 0x6], CL",
        "[cell+6]=CL 通道字节写"
    );
    // 6f1096d0（ws18e result#3＝STR#1）。
    let amap = asm_lookup(ev9_asm_map(&e11, 1));
    assert_eq!(
        amap["0x6f1097a2"], "MOV byte ptr [EAX + 0x7], 0x0",
        "[cell+7]=0 标记清零"
    );
    assert_eq!(amap["0x6f1097b5"], "PUSH 0x6fb66dd8", "四通道固定表首推");
    // 6f10bfc0（ws18e result#7＝STR#3）。
    let amap = asm_lookup(ev9_asm_map(&e11, 3));
    assert_eq!(amap["0x6f10bfd0"], "MOV dword ptr [EBX + 0x40], ESI");
    assert_eq!(amap["0x6f10bfdc"], "MOV dword ptr [EBX + 0x44], EAX");
    assert_eq!(amap["0x6f10bfe3"], "CALL 0x6f10d790", "live 读");
    assert_eq!(
        amap["0x6f10bfef"], "CALL 0x6f03ebf0",
        "pos(v) 参数化现位求值器"
    );
    assert_eq!(amap["0x6f10c084"], "CALL 0x6f041860");
    assert_eq!(amap["0x6f10c0b7"], "CALL 0x6f041c60", "格区间");
    assert_eq!(
        amap["0x6f10c0d3"], "MOVDQU xmmword ptr [EBX + 0x24], XMM0",
        "WS21 描述符 16B 窗"
    );
    assert_eq!(amap["0x6f10c0ee"], "MOV dword ptr [EBX + 0x34], ESI");
    // 6f10cc20（ws18e result#9＝STR#4）。
    let amap = asm_lookup(ev9_asm_map(&e11, 4));
    assert_eq!(amap["0x6f10ccaa"], "CALL 0x6f041860");
    assert_eq!(amap["0x6f10ccba"], "CALL 0x6f041c60");
    assert_eq!(amap["0x6f10ccc9"], "CALL 0x6f0faed0", "尾投视窗矩形变更扫");
    // 产品常量 join。
    assert_eq!(FN_GRID_MARK_WRITER, 0x6f10_8780);
    assert_eq!(GRID_MARK_WRITER_SIZE, 216);
    assert_eq!(GRID_MARK_WRITER_REMARK, 0x6f10_8803);
    assert_eq!(GRID_MARK_WRITER_CELL6, 0x6f10_883e);
    assert_eq!(FN_MARK_CLEAR_FOURCHANNEL, 0x6f10_96d0);
    assert_eq!(MARK_CLEAR_FOURCHANNEL_SIZE, 343);
    assert_eq!(MARK_CLEAR_CELL7, 0x6f10_97a2);
    assert_eq!(FN_PARAM_FOURCHANNEL, 0x6f10_9bc0);
    assert_eq!(PARAM_FOURCHANNEL_SIZE, 325);
    assert_eq!(FN_PROV_REQUEST_DOMAIN_FILLER, 0x6f10_bfc0);
    assert_eq!(PROV_REQUEST_DOMAIN_FILLER_SIZE, 314);
    assert_eq!(FN_PROV_DIFF_AGG_DISPATCH, 0x6f10_cc20);
    assert_eq!(PROV_DIFF_AGG_DISPATCH_SIZE, 183);
    assert_eq!(PROV_DIFF_AGG_RESWEEP, 0x6f10_ccc9);
    assert_eq!(FN_COMP_TWIN_FILLER, 0x6f11_d0b0);
    assert_eq!(COMP_TWIN_FILLER_SIZE, 318);
    assert_eq!(
        QUERY_SOFTMUL_CROSS_STATIONS,
        [
            FN_GRID_MARK_WRITER,
            FN_MARK_CLEAR_FOURCHANNEL,
            FN_PARAM_FOURCHANNEL,
            FN_PROV_REQUEST_DOMAIN_FILLER,
            FN_PROV_DIFF_AGG_DISPATCH,
            FN_COMP_TWIN_FILLER,
        ],
        "六旁站表＝六体常量 join"
    );
}

/// O6：WS32 ① 调用链新站（ws19a）——格窗重标（软对×4/max 边 INC）＋四邻
/// 键探测键容器变体（四邻探×4/尾写双位域 9 站）＋格域直查变体（越界门/
/// IMUL·LEA 寻址）＋区间移除（越界/钳制/memmove IAT/收缩）＋视窗矩形变更扫
/// （尾 MOVDQU＋新旧旗）＋四通道位形位算（CL 0/2/4/6）。
#[test]
fn o6_ws32_callee_chain_grid() {
    let a = ev12_raw(RAW_A12, SHA_RAW_A12);
    // 6f1081d0（ws19a STR#0）。
    let amap = asm_lookup(ev9_asm_map(&a, 0));
    for st in GRID_WINDOW_REMARK_SOFTPAIRS {
        let line = amap
            .get(&format!("0x{st:x}"))
            .unwrap_or_else(|| panic!("软对站 0x{st:x} 在钉"));
        assert!(line.contains("CALL"), "软对站为调用站：0x{st:x} {line}");
    }
    assert_eq!(
        amap["0x6f108231"], "MOV dword ptr [EDX + 0x8], ECX",
        "dest+8=v(rect+8)+1（INC 后 ECX=EDI+1）"
    );
    assert_eq!(amap["0x6f108237"], "MOV dword ptr [EDX + 0x4], ESI");
    assert_eq!(amap["0x6f10823c"], "MOV dword ptr [EDX], EAX");
    assert_eq!(amap["0x6f108240"], "MOV dword ptr [EDX + 0xc], ECX");
    assert_eq!(amap["0x6f108247"], "RET 0x8");
    assert_eq!(
        GRID_WINDOW_REMARK_WRITES,
        [0x6f10_823c, 0x6f10_8237, 0x6f10_8231, 0x6f10_8240],
        "格窗四槽写站表（[+0]/+4/+8/+0xc 序）"
    );
    // 6f109830（ws19a STR#1）。
    let amap = asm_lookup(ev9_asm_map(&a, 1));
    for st in FOURNEIGH_KEY_PROBE_CALLS {
        assert_eq!(
            amap[&format!("0x{st:x}")],
            "CALL 0x6f0f5b30",
            "四邻探 0x6f0f5b30"
        );
    }
    assert_eq!(amap["0x6f1098d6"], "MOV EDX, 0xc0000000");
    assert_eq!(amap["0x6f1098db"], "SHR EDX, CL");
    assert_eq!(amap["0x6f1098e5"], "NOT EDX");
    assert_eq!(amap["0x6f1098e2"], "CMP ESI, 0x4", "全败判别");
    assert_eq!(amap["0x6f1098ec"], "MOV EAX, 0x80000000", "部分败旗");
    assert_eq!(amap["0x6f1098dd"], "MOV EAX, 0x40000000", "全败旗");
    assert_eq!(amap["0x6f1098f1"], "AND EDX, dword ptr [ESI + 0x4]");
    assert_eq!(amap["0x6f1098f4"], "SHR EAX, CL");
    assert_eq!(amap["0x6f1098f6"], "OR EDX, EAX");
    assert_eq!(amap["0x6f1098f8"], "MOV dword ptr [ESI + 0x4], EDX");
    assert_eq!(amap["0x6f109901"], "RET 0x14");
    assert_eq!(
        FOURNEIGH_KEY_PROBE_TAIL,
        [
            0x6f10_98d6,
            0x6f10_98db,
            0x6f10_98e5,
            0x6f10_98e2,
            0x6f10_98ec,
            0x6f10_98f1,
            0x6f10_98f4,
            0x6f10_98f6,
            0x6f10_98f8,
        ],
        "四邻键探测尾写 9 站表"
    );
    // 四通道位形位算（bits(31,30)/(29,28)/(27,26)/(25,24)×CL 0/2/4/6）。
    for (cl, expect) in [
        (0u32, 0x8000_0000u32),
        (2, 0x2000_0000),
        (4, 0x0800_0000),
        (6, 0x0200_0000),
    ] {
        assert_eq!(GRID_FOURCHANNEL_FULL >> cl, expect, "部分败旗 CL={cl}");
        assert_eq!(
            GRID_FOURCHANNEL_ALLFAIL >> cl,
            expect >> 1,
            "全败旗 CL={cl}"
        );
        assert_eq!(GRID_FOURCHANNEL_MASK >> cl, 0xC000_0000u32 >> cl);
    }
    assert_eq!(GRID_FOURCHANNEL_OFFSETS, [0, 2, 4, 6]);
    assert_eq!(
        GRID_FOURCHANNEL_FIXED_TABLE,
        [0x6fb6_6dd8, 0x6fb6_6ddc, 0x6fb6_6de0, 0x6fb6_6de4]
    );
    // 6f109910（ws19a STR#2）。
    let amap = asm_lookup(ev9_asm_map(&a, 2));
    assert_eq!(amap["0x6f10991e"], "MOV ESI, dword ptr [EDI + 0x3c]", "W");
    assert_eq!(
        amap["0x6f109921"], "CMP dword ptr [EBP + 0x14], ESI",
        "x<W 门"
    );
    assert_eq!(
        amap["0x6f109929"], "CMP EAX, dword ptr [EDI + 0x40]",
        "y<H 门"
    );
    assert_eq!(amap["0x6f109930"], "IMUL ECX, EAX", "W·y");
    assert_eq!(
        amap["0x6f109933"], "MOV EAX, dword ptr [EDI + 0x28]",
        "cell 基"
    );
    assert_eq!(
        amap["0x6f109939"], "LEA EAX, [EAX + ECX*0x8]",
        "cell=[+0x28]+(W·y+x)·8"
    );
    // 6f035c60（ws19a STR#3）。
    let amap = asm_lookup(ev9_asm_map(&a, 3));
    assert_eq!(amap["0x6f035c6d"], "CMP EDI, EDX", "start vs 计数");
    assert_eq!(amap["0x6f035c80"], "CMP EAX, EDX", "count 钳制比较");
    assert_eq!(
        amap["0x6f035c82"], "JBE 0x6f035c88",
        "count 钳制跳（钳制站）"
    );
    assert_eq!(
        amap["0x6f035ca4"], "CALL dword ptr [0x6f94e46c]",
        "memmove IAT"
    );
    assert_eq!(amap["0x6f035cad"], "SUB dword ptr [EBX + 0x1c], ESI");
    assert_eq!(amap["0x6f035cb9"], "RET 0x8");
    // 6f0faed0（ws19a STR#4）。
    let amap = asm_lookup(ev9_asm_map(&a, 4));
    assert_eq!(amap["0x6f0faff0"], "PUSH 0x0", "旧旗 0");
    assert_eq!(amap["0x6f0faff4"], "CALL 0x6f0fa0c0");
    assert_eq!(amap["0x6f0faffc"], "PUSH 0x1000000", "新旗");
    assert_eq!(amap["0x6f0fb003"], "CALL 0x6f0fa0c0");
    assert_eq!(
        amap["0x6f0fb00f"], "MOVDQU xmmword ptr [EAX], XMM0",
        "尾 16B 窗写 [this+0x1c]"
    );
    assert_eq!(amap["0x6f0fb023"], "RET 0x4");
    // 产品常量 join。
    assert_eq!(FN_GRID_WINDOW_REMARK, 0x6f10_81d0);
    assert_eq!(GRID_WINDOW_REMARK_SIZE, 122);
    assert_eq!(FN_FOURNEIGH_KEY_PROBE, 0x6f10_9830);
    assert_eq!(FOURNEIGH_KEY_PROBE_SIZE, 212);
    assert_eq!(FN_FOURNEIGH_CELL_PROBE, 0x6f10_9910);
    assert_eq!(FOURNEIGH_CELL_PROBE_SIZE, 402);
    assert_eq!(FN_ENTRY_RANGE_REMOVE, 0x6f03_5c60);
    assert_eq!(ENTRY_RANGE_REMOVE_SIZE, 92);
    assert_eq!(ENTRY_RANGE_REMOVE_OOB, 0x6f03_5c6f);
    assert_eq!(ENTRY_RANGE_REMOVE_CLAMP, 0x6f03_5c82);
    assert_eq!(ENTRY_RANGE_REMOVE_MEMMOVE, 0x6f03_5ca4);
    assert_eq!(ENTRY_RANGE_REMOVE_SHRINK, 0x6f03_5cad);
    assert_eq!(ENTRY_RANGE_REMOVE_IAT, 0x6f94_e46c);
    assert_eq!(FN_DOMAIN_VIEWPORT_RESWEEP, 0x6f0f_aed0);
    assert_eq!(DOMAIN_VIEWPORT_RESWEEP_SIZE, 342);
    assert_eq!(DOMAIN_VIEWPORT_NEW_FLAG, 0x100_0000);
    assert_eq!(DOMAIN_VIEWPORT_RESWEEP_TAIL, [0x6f0f_b00b, 0x6f0f_b00f]);
}

/// O7：朝向查询体（WS32 ①）＋grow 助体闭合（WS31 ③）＋memset 内层
/// （ws19a）——'orp^' 查询记录三键 le4 机械转写＋vt slot8 查询循环＋提交/
/// 双写回＋常量窗；grow 双 getter 6B 体（ws18c）＋6f1a7430 调用序站对
/// （ws17e 复用 N 节钉）＋memset 内层循环站。
#[test]
fn o7_orientation_grow_memset() {
    let a = ev12_raw(RAW_A12, SHA_RAW_A12);
    // 6f11e850（ws19a STR#8）。
    let amap = asm_lookup(ev9_asm_map(&a, 8));
    assert_eq!(
        amap["0x6f11e856"], "MOV EAX, [0x6fb6a774]",
        "栈 cookie（E-0169 join；REA asm 无 size 前缀）"
    );
    assert_eq!(
        amap["0x6f11e8a8"], "MOVSS XMM0, dword ptr [0x6fb59468]",
        "常量窗 clamp"
    );
    assert_eq!(
        amap["0x6f11e96c"], "MOV dword ptr [EBP + -0x30], 0x5e70726f",
        "'orp^' 查询记录首键"
    );
    assert_eq!(
        amap["0x6f11e973"],
        "MOV dword ptr [EBP + -0x2c], 0x60706268"
    );
    assert_eq!(
        amap["0x6f11e97a"],
        "MOV dword ptr [EBP + -0x28], 0x60627065"
    );
    assert_eq!(
        amap["0x6f11e9a7"], "MOV ECX, dword ptr [EDI + 0xa8]",
        "查询循环头"
    );
    assert_eq!(
        amap["0x6f11e9c6"], "CALL dword ptr [EAX + 0x20]",
        "vt slot8 虚调"
    );
    assert_eq!(amap["0x6f11ea02"], "CALL 0x6f11e680", "提交");
    assert_eq!(amap["0x6f11ea0f"], "MOV dword ptr [EDI + 0xd4], EAX");
    assert_eq!(amap["0x6f11ea1c"], "CALL 0x6f11fe70");
    assert_eq!(amap["0x6f11ea28"], "MOV dword ptr [EDI + 0xd8], EAX");
    // 'orp^' le4 机械转写（'o'=0x6f/'r'=0x72/'p'=0x70/'^'=0x5e）。
    let le4 = |b: [u8; 4]| {
        u32::from(b[0]) | u32::from(b[1]) << 8 | u32::from(b[2]) << 16 | u32::from(b[3]) << 24
    };
    assert_eq!(le4(*b"orp^"), 0x5e70_726f);
    // 产品常量 join。
    assert_eq!(FN_PROV_ORIENTATION_QUERY, 0x6f11_e850);
    assert_eq!(PROV_ORIENT_SIZE, 496);
    assert_eq!(PROV_ORIENT_COOKIE, 0x6f11_e856);
    assert_eq!(PROV_ORIENT_CLAMP_CONST, 0x6f11_e8a8);
    assert_eq!(PROV_ORIENT_TAG_STATION, 0x6f11_e96c);
    assert_eq!(PROV_ORIENT_LOOP_HEAD, 0x6f11_e9a7);
    assert_eq!(PROV_ORIENT_VT8_CALL, 0x6f11_e9c6);
    assert_eq!(PROV_ORIENT_COMMIT, 0x6f11_ea02);
    assert_eq!(PROV_ORIENT_WRITEBACK_D4, 0x6f11_ea0f);
    assert_eq!(PROV_ORIENT_FE70_CALL, 0x6f11_ea1c);
    assert_eq!(PROV_ORIENT_WRITEBACK_D8, 0x6f11_ea28);
    // grow 助体 6B getter 对（ws18c STR#0/1）＋6f1a7430 调用序站对（ws17e 复用）。
    let c11 = ev12_raw(RAW_C11, SHA_RAW_C11);
    let amap = asm_lookup(ev9_asm_map(&c11, 0));
    assert_eq!(amap["0x6f1a7410"], "MOV EAX, 0x174", "元素步长 372B");
    let amap = asm_lookup(ev9_asm_map(&c11, 1));
    assert_eq!(amap["0x6f1a73f0"], "MOV EAX, 0x6f964dfc", "型常量");
    let e10 = ev10_raw(RAW_E10, SHA_RAW_E10);
    let amap = asm_lookup(ev9_asm_map(&e10, 0));
    assert_eq!(amap["0x6f1a7450"], "CALL 0x6f1a7410");
    assert_eq!(amap["0x6f1a7481"], "CALL 0x6f1a7410");
    assert_eq!(amap["0x6f1a7458"], "CALL 0x6f1a73f0");
    assert_eq!(amap["0x6f1a7489"], "CALL 0x6f1a73f0");
    assert_eq!(amap["0x6f1a74bc"], "XOR DL, DL");
    assert_eq!(amap["0x6f1a74be"], "CALL 0x6f1a75c0");
    assert_eq!(FN_GROW_EH_FRAME_HELPER, 0x6f1a_7410);
    assert_eq!(GROW_EH_FRAME_ELEM_STRIDE, 0x174);
    assert_eq!(GROW_EH_FRAME_HELPER_CALLS, [0x6f1a_7450, 0x6f1a_7481]);
    assert_eq!(FN_GROW_EH_TYPE_HELPER, 0x6f1a_73f0);
    assert_eq!(GROW_EH_TYPE_CONST, 0x6f96_4dfc);
    assert_eq!(GROW_EH_TYPE_HELPER_CALLS, [0x6f1a_7458, 0x6f1a_7489]);
    assert_eq!(
        TABLE_GROW_EH_HELPERS,
        [FN_GROW_EH_FRAME_HELPER, FN_GROW_EH_TYPE_HELPER]
    );
    assert_eq!(TABLE_GROW_ZERO_FILL_FN, 0x6f1a_75c0);
    // memset 内层 dword 循环（ws19a STR#9）＋通用 memset 内层调用站（ws18c STR#3）。
    let amap = asm_lookup(ev9_asm_map(&a, 9));
    assert_eq!(amap["0x6f1a7558"], "SHR EDI, 0x2", "dword 数");
    assert_eq!(
        amap["0x6f1a7570"], "MOV dword ptr [ECX], EDX",
        "16B 组循环头"
    );
    assert_eq!(amap["0x6f1a7595"], "RET 0x4");
    let amap = asm_lookup(ev9_asm_map(&c11, 3));
    assert_eq!(amap["0x6f1a7529"], "CALL 0x6f1a7550", "6f1a74d0 内层调用站");
    assert_eq!(FN_GENERIC_MEMSET, 0x6f1a_74d0);
    assert_eq!(GENERIC_MEMSET_SIZE, 123);
    assert_eq!(GENERIC_MEMSET_INNER_CALL, 0x6f1a_7529);
    assert_eq!(FN_MEMSET_DWORD_INNER, 0x6f1a_7550);
    assert_eq!(MEMSET_DWORD_INNER_SIZE, 72);
    assert_eq!(MEMSET_DWORD_INNER_SHR, 0x6f1a_7558);
    assert_eq!(MEMSET_DWORD_INNER_LOOP, 0x6f1a_7570);
}

/// O8：勘误注记三 (a)(b)＋e0250 勘误注记 token＋消费注记八＋台账 R249＋
/// 轨道前沿行＋产品面红线 token＋旧读法残留检查。
#[test]
fn o8_errata_and_ledger_tokens() {
    let e0231 = String::from_utf8(read_evidence("docs/evidence/e0231.md")).unwrap();
    for tok in [
        "勘误注记三（2026-12-12 WSIM-EV12 R248",
        "(a) 6f053b90＝int→float 非「float→int」",
        "(b) fire 三门「两取反旗」＝一旗两测",
        "旗总数＝2（bit0 周期＋bit16 取消），非 3",
        "bit16＝条目取消旗",
        "WS32／六旁站十件体级",
        "消费注记八（2026-12-12 WSIM-W9 对局线纯消费写码窗 R249",
    ] {
        assert!(e0231.contains(tok), "e0231 WS32/勘误/消费 token 缺：{tok}");
    }
    let e0250 = String::from_utf8(read_evidence("docs/evidence/e0250.md")).unwrap();
    for tok in [
        "勘误注记（2026-12-12 WSIM-EV12 对局线纯取证窗·R248",
        "裁定＝勘正成立",
        "应读 ≈8e-7（0x3556bf95 位级复算＝7.9965e-7）",
        "后续消费窗读数以 ≈8e-7 为准",
    ] {
        assert!(e0250.contains(tok), "e0250 勘误注记 token 缺：{tok}");
    }
    let rq = read_request_queue_module_src();
    for tok in [
        "WS31 prov 域四体＋调度域四体＋WS32 类属/取消旗写读闭环",
        "R244 沿留新面已闭账",
        "条目取消旗（cancel）",
        "两旗三测",
        "一旗两测",
        "CPoPosBh@NIpse",
        "CRlProperty::LoadFieldsFromStream",
        "InstanceGenerator<CBuffCripple> vt+0x4c（slot19）",
        "非槽方法＝共享版本括号分派帮助体",
        "双旗装载体",
        "两槽两源两谓词",
        "取消旗写方普查 18 站",
        "写方独占 dword OR imm32 形",
        "朝向查询体",
        "尾 ^ fourCC 族新钉",
        "'orp^'(0x5e70726f)",
        "取消旗写方普查族成员",
        "mgr+0x28 阈值槽语义名与 DAT_6fb59470 双阈值源（WS31 ⑥ 定谳",
    ] {
        assert!(
            rq.contains(tok),
            "request_queue WS31/WS32 红线缺 token：{tok}"
        );
    }
    // 旧读法残留检查（勘正面——两旗三测语义已闭，旧「三旗」称谓不再承载）。
    assert!(!rq.contains("fire 门三旗决策"), "旧「fire 门三旗决策」残留");
    assert!(!rq.contains("三旗续订门逐位"), "旧「三旗续订门逐位」残留");
    assert!(
        !rq.contains("旗在 fire 门处语义名＝R239/R240 沿留不猜"),
        "旧「语义名沿留不猜」残留"
    );
    assert!(
        !rq.contains("体未逐＝登记不取证归下一取证窗"),
        "旧「R244 沿留新面体未逐」残留"
    );
    let rpi = String::from_utf8(read_evidence(
        "crates/war3/src/world_runtime/world_sim_sub/region_pool_inner.rs",
    ))
    .unwrap();
    for tok in [
        "WS31 ⑤ 六汇聚旁站体＋WS32 ① 调用链新站",
        "六体体级收口＝WS31 ⑤",
        "浮点指数标度打包",
        "[dest+4] 四通道双位域",
        "830/910 对＝「格域四通道更新对」体级坐实",
        "`memmove`（IAT",
        "6f0fa0c0/6f1b6dd0 内部不展开（R248 任务⑤）",
        "WS31 ③ 体级收口",
        "memset 内层 dword 循环",
        "旧域释放」体级",
        "grow 助体·元素步长 getter",
        "E-0211 L456 体真相",
        "WS31 ⑤「float→int」方向",
    ] {
        assert!(
            rpi.contains(tok),
            "region_pool_inner WS31⑤/WS32① 红线缺 token：{tok}"
        );
    }
    assert!(
        !rpi.contains("体未逐＝沿留——FUN_6f041860 消费面面外，R240"),
        "旧「六旁站体未逐」残留"
    );
    // 台账 R249＋轨道前沿行。
    let ledger = String::from_utf8(read_evidence(
        ".zcode/plans/battle-parity-ledger-archive.md",
    ))
    .unwrap();
    assert!(
        ledger.contains("## R249（2026-12-12 WSIM-W9 对局线纯消费写码窗"),
        "台账 R249 节"
    );
    let tr = String::from_utf8(read_evidence("docs/tracks/tr-battle-flow.md")).unwrap();
    assert!(tr.contains("R249"), "tr-battle 流水档 R249");
}
