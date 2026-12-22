//! E-0157 认领刀（线三子窗·刀①）证据检查：资产链接入。
//!
//! 消费面：`assetreg` §⑧ 运行期对象模型（宿主/桶/节点 {+4 hash, +0x18 名,
//! +0x1c intern 值串}/负缓存/CustomSkin 域门/双池 bit22/安装点三站——
//! docs/evidence/e0157.md 认领块 + E-0156 ①② + E-0096 ③ + E-0149 §③ +
//! E-0159 事实⑤）+ `assetflow`（mpq 内容源 × 版本化名 `%s_V%d` × war3skins
//! 内容安装 × BLP 解码像素输出面——E-0160 ④/E-0183 ①/E-0051/E-0057）。
//!
//! 真档回放：testdata/WarcraftIIIFrozenThrone 语料（动前核哈希
//! War3.exe 487622df…/Game.dll e04d1716…；语料 MPQ 抽 war3skins/真档 BLP
//! 回放）。语料缺失/回放失败 = 测试红，不跳过。

mod common;

use common::sha256;
use std::path::{Path, PathBuf};
use war3::assetflow::{fnv1a, parse_skins_content, AssetFlow, AssetFlowError, DecodedSurface};
use war3::assetreg::{
    self, install_site, pool_select, primary_site_kind, resolve_name, CustomSkinGate, InstallSite,
    NodeInsert, NodeQuery, PrimaryAllocSite, RegistryHost, ResolveOutcome, SpritePool,
};
use war3::blp::Header;
use war3::mpq::{Archive, CryptTable};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const WAR3_EXE_SHA256: &str = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2";
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
/// war3.mpq 档级哈希（crates/war3/src/mpq/mod.rs 登记值）。
const WAR3_MPQ_SHA256: &str = "0516a94a2b31ddbf63a305ee59c95e602eee817c1e7f4eb6d1968f522c74799c";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn corpus_path(name: &str) -> PathBuf {
    let p = Path::new(CORPUS).join(name);
    assert!(p.exists(), "缺基准语料 {name}");
    p
}

fn load_hashed(name: &str, expect_sha: &str) -> Vec<u8> {
    let data = std::fs::read(corpus_path(name)).unwrap_or_else(|e| panic!("{name} 读取失败: {e}"));
    assert_eq!(hex(&sha256(&data)), expect_sha, "{name} 哈希与登记不符");
    data
}

/// 动前核哈希（认领块硬门）：War3.exe/Game.dll/war3.mpq 三基准；War3x.mpq/
/// War3Patch.mpq 在档性（档级哈希无登记面，不发明）。
#[test]
fn corpus_identity_gate() {
    load_hashed("War3.exe", WAR3_EXE_SHA256);
    load_hashed("Game.dll", GAME_DLL_SHA256);
    load_hashed("war3.mpq", WAR3_MPQ_SHA256);
    assert!(corpus_path("War3x.mpq").is_file());
    assert!(corpus_path("War3Patch.mpq").is_file());
}

// ---------------------------------------------------------------------------
// §⑧ 运行期对象模型（纯模型面）
// ---------------------------------------------------------------------------

#[test]
fn registry_model_host_bucket_node_shape() {
    // 未初始化态：掩码 -1（CORE_UNINIT_MASK）→ 查询恒 miss（宿主门关）。
    let mut host = RegistryHost::uninit(8);
    assert_eq!(host.mask(), u32::MAX);
    assert!(!host.is_installed());
    assert_eq!(host.query(fnv1a("X"), "X"), NodeQuery::Miss);

    // GetOrAdd 核：惰性扩容（rehash 桩语义）→ 掩码 = 桶数-1。
    let h = fnv1a("GlueMusic_V1");
    assert_eq!(
        host.get_or_add(h, "GlueMusic_V1", Some("v".into())),
        NodeInsert::Fresh
    );
    assert_eq!(host.mask(), 7);
    assert!(host.is_installed());
    assert_eq!(host.count(), 1);
    // 命中返已有（E-0159 事实⑤）：LRU 不动、不覆值。
    assert_eq!(
        host.get_or_add(h, "GlueMusic_V1", Some("其他".into())),
        NodeInsert::Existing
    );
    assert_eq!(host.query(h, "GlueMusic_V1"), NodeQuery::Hit("v"));
    assert_eq!(host.count(), 1);
    // 新项 LRU 头插（CORE_LRU_HEAD_FIELD 链头域语义）。
    host.get_or_add(
        fnv1a("CampaignFile_V1"),
        "CampaignFile_V1",
        Some("p".into()),
    );
    assert_eq!(host.lru_head_order(), ["CampaignFile_V1", "GlueMusic_V1"]);

    // 节点值写入体契约（FN_NODE_VALUE_WRITER）：同名覆值。
    host.write_value(h, "GlueMusic_V1", Some("v2".into()));
    assert_eq!(host.query(h, "GlueMusic_V1"), NodeQuery::Hit("v2"));
    assert_eq!(host.count(), 2, "覆值不新增节点");

    // 负缓存语义（E-0151 §④：装载失败路径 intern 名、柄留 0）。
    host.install_negative(fnv1a("MissSound"), "MissSound");
    assert_eq!(
        host.query(fnv1a("MissSound"), "MissSound"),
        NodeQuery::Negative
    );
    // 负条目解析判据：+0x1c==0 按 miss 处理 → 走缺省域 → 全 miss。
    let miss = host.query(fnv1a("MissSound"), "MissSound");
    assert_eq!(
        resolve_name(CustomSkinGate::Closed, None, miss, miss),
        ResolveOutcome::Miss
    );
}

#[test]
fn resolve_gate_order_matches_resolver() {
    // ① 域门关：域查询结果不消费（即便给了命中）。
    let reg = NodeQuery::Hit("注册表值");
    assert_eq!(
        resolve_name(
            CustomSkinGate::Closed,
            Some(Some("域值")),
            reg,
            NodeQuery::Miss
        ),
        ResolveOutcome::Hit("注册表值".into()),
        "门关时域命中不得截胡"
    );
    // ② 域门开 + 域命中 → 域值优先（CustomSkin 域优先，E-0147 §①）。
    assert_eq!(
        resolve_name(
            CustomSkinGate::Open,
            Some(Some("域值")),
            reg,
            NodeQuery::Miss
        ),
        ResolveOutcome::Hit("域值".into())
    );
    // ③ 域 miss → 注册表 → 二段缺省域。
    assert_eq!(
        resolve_name(
            CustomSkinGate::Open,
            Some(None),
            NodeQuery::Miss,
            NodeQuery::Hit("缺省域值")
        ),
        ResolveOutcome::Hit("缺省域值".into())
    );
    assert_eq!(
        resolve_name(CustomSkinGate::Open, None, reg, NodeQuery::Miss),
        ResolveOutcome::Hit("注册表值".into()),
        "域门开但无域查询面 → 直接注册表"
    );
}

#[test]
fn pool_predicate_and_install_sites() {
    // 双池分配对象模型（bit22 谓词，第二分配器原式）。
    assert_eq!(pool_select(0), SpritePool::Mini);
    assert_eq!(pool_select(0x4000_00), SpritePool::Uber);
    assert_eq!(pool_select(0xffff_ff | 0x4000_00), SpritePool::Uber);
    assert_eq!(assetreg::MINI_POOL_CAPACITY, 256);
    assert_eq!(assetreg::UBER_POOL_CAPACITY, 128);
    // CDataMgr 构造期置位（E-0156 ⑤）：构造后谓词翻转。
    let mut host = RegistryHost::uninit(8);
    assert_eq!(pool_select(host.pool_flags()), SpritePool::Mini);
    host.construct_cdatamgr();
    assert_eq!(pool_select(host.pool_flags()), SpritePool::Uber);

    // 第一分配器站点分类（33 站点中的两类登记站 + 30×MOV ECX,1 常量计数）。
    assert_eq!(
        primary_site_kind(assetreg::PRIMARY_CONDITIONAL_SITE),
        Some(PrimaryAllocSite::Conditional)
    );
    assert_eq!(
        primary_site_kind(assetreg::PRIMARY_REGISTER_SITE),
        Some(PrimaryAllocSite::Register)
    );
    assert_eq!(primary_site_kind(0x1234_5678), None);
    assert_eq!(assetreg::PRIMARY_ALLOC_SITES, 33);

    // 内容安装点三站语义：仅切屏主体消费 %s_V%d。
    let sites = assetreg::REGISTRY_INSTALL_SITES;
    assert_eq!(sites.len(), 3);
    assert_eq!(install_site(sites[0]), Some(InstallSite::GlueStateBranches));
    assert_eq!(install_site(sites[1]), Some(InstallSite::ScreenSwitchTail));
    assert_eq!(install_site(sites[2]), Some(InstallSite::ScreenSwitchMain));
    assert!(!InstallSite::GlueStateBranches.consumes_versioned_name());
    assert!(!InstallSite::ScreenSwitchTail.consumes_versioned_name());
    assert!(InstallSite::ScreenSwitchMain.consumes_versioned_name());
    assert_eq!(install_site(0x1234_5678), None);
}

/// E-0231a / E-0130：地形子卷覆盖同名贴图，缺卷及非覆盖项仍走四档。
#[test]
fn terrain_archive_resolves_cliff_by_w3i_letter() {
    let cliff = r"ReplaceableTextures\Cliff\Cliff0.blp";
    let base = "8aa48aaf1e492ef27986bc89269300c1fe1a0295326dfb29261eb3cbbf1f97f1";
    for (tileset, expected) in [
        (
            Some(b'C'),
            "aa0eef267f94241cb99aa07a959afde8606ad6aec7b6874dc07bd94ae95f9a8a",
        ),
        (
            Some(b'A'),
            "5464fc4526c03ca3dd8d25a961008f8a2a6e806258d8a3bf09865c44ab3fdf38",
        ),
        (Some(b'?'), base),
        (None, base),
    ] {
        let mut flow = AssetFlow::open_terrain(Path::new(CORPUS), tileset).unwrap();
        let bytes = flow.read_asset(cliff).unwrap();
        assert_eq!(hex(&sha256(&bytes)), expected, "tileset={tileset:?}");
        let ground = flow
            .read_asset(r"TerrainArt\Felwood\Felwood_Grass.blp")
            .unwrap();
        assert_eq!(
            hex(&sha256(&ground)),
            "9078f92bf78425ffde1199d5a3d43b1c28ae526ad99a9d00f35ddbab0d00e64f"
        );
    }
}

// ---------------------------------------------------------------------------
// 真档回放：war3skins 内容安装 + 版本化名解析（War3Patch.mpq 语料）
// ---------------------------------------------------------------------------

/// War3Patch.mpq `UI\war3skins.txt` 内容安装后的流（真档回放共用面）。
fn patch_skins_flow() -> AssetFlow {
    let mut archive = Archive::open(&corpus_path("War3Patch.mpq")).expect("War3Patch.mpq 开档");
    let crypt = CryptTable::new();
    let skins = archive
        .read_file(&crypt, b"UI\\war3skins.txt")
        .expect("patch war3skins.txt 抽取");
    let mut flow = AssetFlow::open(&[corpus_path("War3Patch.mpq")]).expect("AssetFlow 开源");
    flow.install_skins_content(&skins);
    flow
}

#[test]
fn skins_content_install_replay() {
    let skins = {
        let mut archive = Archive::open(&corpus_path("War3Patch.mpq")).expect("开档");
        archive
            .read_file(&CryptTable::new(), b"UI\\war3skins.txt")
            .expect("patch war3skins.txt 抽取")
    };
    let content = parse_skins_content(&skins);
    // 语料节结构（实测冻结）：[Main] 仅 "Skins"；四种族节 + [Default]。
    let names: Vec<&str> = content.sections.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        names,
        ["Main", "Human", "Orc", "NightElf", "Undead", "Default"]
    );
    // "Skins" 枚举（E-0096 ③ 计数循环源）+ 恒注册 Default。
    assert_eq!(content.skins_list, ["Orc", "Human", "NightElf", "Undead"]);
    let mut flow = AssetFlow::open(&[corpus_path("War3Patch.mpq")]).expect("开源");
    let installed = flow.install_skins_content(&skins);
    assert_eq!(
        flow.skins_list(),
        ["Orc", "Human", "NightElf", "Undead", "Default"],
        "恒注册 Default（E-0096 ③）"
    );
    // 安装键数 = 各节键合计（Main 的 Skins 键不装；实测冻结语料锚）。
    assert_eq!(installed, 360 + 36 + 60 + 61 + 62);
}

#[test]
fn versioned_name_resolution_replay() {
    let flow = patch_skins_flow();
    // E-0160 ④：CampaignFile_V%d 双文件（%s_V%d 消费契约；
    // version 原样透传——DAT_6fb592f0 运行期值未证，不解释 ROC/TFT）。
    assert_eq!(
        flow.resolve_versioned("CampaignFile", 1),
        ResolveOutcome::Hit("UI\\CampaignStrings_exp.txt".into())
    );
    assert_eq!(
        flow.resolve_versioned("CampaignFile", 0),
        ResolveOutcome::Hit("UI\\CampaignStrings.txt".into())
    );
    // E-0029 屏乐名（E-0129 ④ 再版本化消费的同族键）。
    assert_eq!(
        flow.resolve("GlueMusic_V1"),
        ResolveOutcome::Hit(
            "Sound\\Music\\mp3Music\\War3XMainScreen.mp3;Sound\\Music\\mp3Music\\War3XMainScreen.mp3"
                .into()
        )
    );
    // 值串变体切分（';'——语料注释行格式）。
    let v = flow.resolve_hit("GlueMusic_V1").expect("命中");
    assert_eq!(
        AssetFlow::split_variants(&v),
        [
            "Sound\\Music\\mp3Music\\War3XMainScreen.mp3",
            "Sound\\Music\\mp3Music\\War3XMainScreen.mp3"
        ]
    );
    // miss 面：未登记名解析 miss。
    assert_eq!(flow.resolve("No_Such_Key_Xyz"), ResolveOutcome::Miss);
    assert!(matches!(
        flow.resolve_hit("No_Such_Key_Xyz"),
        Err(AssetFlowError::NameMiss(_))
    ));
}

#[test]
fn skins_domain_gate_replay() {
    let mut flow = patch_skins_flow();
    // 域门关（缺省域）：IdlePeon → [Default] 值；EscMenuBorder → Human 路径
    // （[Default] 节值）。
    assert_eq!(
        flow.resolve("IdlePeon"),
        ResolveOutcome::Hit("ReplaceableTextures\\CommandButtons\\BTNPeon.blp".into())
    );
    assert_eq!(
        flow.resolve("EscMenuBorder"),
        ResolveOutcome::Hit("UI\\Widgets\\EscMenu\\Human\\human-options-menu-border.blp".into())
    );
    // 域门开（CustomSkin 域优先）：种族值截胡缺省值（E-0147 §① 门序）。
    flow.set_active_skin(Some("Orc"));
    assert_eq!(flow.active_skin(), Some("Orc"));
    assert_eq!(
        flow.resolve("IdlePeon"),
        ResolveOutcome::Hit("ReplaceableTextures\\CommandButtons\\BTNPeon.blp".into())
    );
    assert_eq!(
        flow.resolve("EscMenuBorder"),
        ResolveOutcome::Hit("UI\\Widgets\\EscMenu\\Orc\\orc-options-menu-border.blp".into())
    );
    flow.set_active_skin(Some("Human"));
    assert_eq!(
        flow.resolve("IdlePeon"),
        ResolveOutcome::Hit("ReplaceableTextures\\CommandButtons\\BTNPeasant.blp".into())
    );
    // 域在档但键 miss → 回落缺省域（二段）。
    assert_eq!(
        flow.resolve("CampaignFile_V1"),
        ResolveOutcome::Hit("UI\\CampaignStrings_exp.txt".into())
    );
    // 域门关回。
    flow.set_active_skin(None);
    assert_eq!(
        flow.resolve("EscMenuBorder"),
        ResolveOutcome::Hit("UI\\Widgets\\EscMenu\\Human\\human-options-menu-border.blp".into())
    );
}

// ---------------------------------------------------------------------------
// 真档回放：MPQ 抽真档 BLP → 解码像素输出面
// ---------------------------------------------------------------------------

/// 全链：注册表名 → 值串路径 → 跨源抽档（patch 优先、war3.mpq 兜底）→
/// BLP 调色板路解码 → 像素面（E-0183 ① 映射链 + E-0057 调色板路）。
#[test]
fn blp_replay_via_registry() {
    let mut flow = AssetFlow::open(&[
        corpus_path("War3Patch.mpq"),
        corpus_path("War3x.mpq"),
        corpus_path("war3.mpq"),
    ])
    .expect("三源开源");
    let skins = {
        let mut a = Archive::open(&corpus_path("War3Patch.mpq")).expect("开档");
        a.read_file(&CryptTable::new(), b"UI\\war3skins.txt")
            .expect("skins")
    };
    flow.install_skins_content(&skins);

    let s: DecodedSurface = flow
        .decode_by_name("EscMenuBorder", 0)
        .expect("EscMenuBorder 解码");
    assert_eq!((s.width, s.height), (512, 64));
    assert_eq!(s.bytes().len(), 65536, "2 B/px 16 位面（调色板 tag=4）");

    let s = flow
        .decode_by_name("PlacementCursor", 0)
        .expect("PlacementCursor 解码");
    assert_eq!((s.width, s.height), (256, 256));
    assert_eq!(s.bytes().len(), 131072);

    // 在档性检查（E-0151 case2 Ordinal_289 在档检查的流侧对应）：
    // patch 注册表值串 → 资产落其他档（war3.mpq/War3x.mpq）的跨源命中。
    assert!(flow.asset_present("EscMenuBorder").expect("解析"));
    assert!(flow.asset_present("CampaignFile_V1").expect("解析"));
    assert!(
        flow.asset_present("IdlePeon").expect("解析"),
        "BTNPeon.blp 在 war3.mpq"
    );
    assert!(
        flow.asset_present("GlueMusic_V1").expect("解析"),
        "War3XMainScreen.mp3 在 War3x.mpq（跨源兜底）"
    );
}

/// BLP 双路解码直回放（内容源抽档字节 → blp 公共 API；JPEG 路样本 =
/// E-0051 普查样本，调色板路样本 = 上测语料键值产物）。
#[test]
fn blp_dual_path_replay() {
    let mut archive = Archive::open(&corpus_path("war3.mpq")).expect("war3.mpq 开档");
    let crypt = CryptTable::new();
    // JPEG 路（type!=1）：E-0051 普查样本。
    let data = archive
        .read_file(&crypt, b"Abilities\\Spells\\Orc\\Reincarnation\\Vines1.blp")
        .expect("Vines1.blp 抽取");
    let header = Header::parse(&data).expect("头解析");
    assert_ne!(header.kind, 1, "JPEG 路样本");
    let s = war3::assetflow::decode_blp_bytes(&data, 0).expect("JPEG 路解码");
    assert_eq!((s.width, s.height), (header.width, header.height));
    assert_eq!(
        s.bytes().len(),
        (header.width * header.height * 4) as usize,
        "4 B/px BGRA"
    );

    // 调色板路（type==1）：语料键值产物（同 blp_replay_via_registry 样本）。
    let data = archive
        .read_file(
            &crypt,
            b"UI\\Widgets\\EscMenu\\Human\\human-options-menu-border.blp",
        )
        .expect("border 抽取");
    let header = Header::parse(&data).expect("头解析");
    assert_eq!(header.kind, 1, "调色板路样本");
    let s = war3::assetflow::decode_blp_bytes(&data, 0).expect("调色板路解码");
    assert_eq!((s.width, s.height), (512, 64));
    assert_eq!(s.bytes().len(), 65536, "2 B/px 16 位面");
}
