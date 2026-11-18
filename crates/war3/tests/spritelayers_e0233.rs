//! E-0233 主菜单全屏背景层证据检查：三层精灵帧资源身份+装配契约+绘制序常量。
//!
//! 消费面（docs/evidence/e0233.md）：
//! - 事实①：注册表键空间=war3skins.txt [Default] 版本化键——
//!   `GlueSpriteLayer{Background,TopLeft,TopRight}_V{0,1,1Beta}` 全部解析到
//!   MDL 模型键面（Background=MainMenu3D 3D 场景/角板）；字面 .mdl 全档
//!   MISS、.mdx 变体在档（MDLX 魔数）=E-0183③ 现象族；
//! - 事实②：FUN_6f2c2d10 装配契约（建序/字段偏移/槽58 安装参形/alpha 0.5/
//!   "Color" 偏好键/门实参/flags/显隐对极性=E-0177）；
//! - 事实③：绘制序常量（CGlueMgr 槽11 渲染覆写 VA/清屏序）。
//!
//! 真档回放：testdata 语料（War3Patch.mpq war3skins 装载→AssetFlow 解析→
//! build_layers；四档 .mdx 在档性）。语料缺失/回放失败=测试红，不跳过。

mod common;

use common::sha256;
use std::path::Path;

use war3::assetflow::AssetFlow;
use war3::glue::spritelayers::{
    build_layers, visibility_slot, GlueSpriteLayerId, SpriteLayerContent, BACKGROUND_ALPHA,
    BACKGROUND_COLOR_PREF_KEY, BACKGROUND_GATE_ARGS_ON, CONTENT_INSTALL_VT_OFF, CORNER_STATE_ARGS,
    FN_ALPHA_SETTER, FN_GLUEMGR_RENDER_OVERRIDE, FN_LAYER_INIT, FN_MAGIC_DISPATCH,
    FN_NAME_RESOLVER_VA, FN_SPRITEFRAME_BASE_CTOR, HIDE_SLOT_VA_OFF, LAYER_ALLOC_SIZE,
    LAYER_BUILD_ORDER, MENU_LOGO_BASE, SHOW_SLOT_VA_OFF,
};
use war3::glue::versioned_name;
use war3::mpq::{Archive, CryptTable};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
/// 生效档 war3skins（War3Patch.mpq 内 `UI\war3skins.txt`，E-0233① 基线）。
const PATCH_SKINS_SHA256: &str = "53cedda87d59c6d27ad2d30680d37faa410d37e9917c00b21d473cce9eed70c7";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

// ---------------------------------------------------------------------------
// 装配契约（事实②；纯模型面，零语料依赖）
// ---------------------------------------------------------------------------

/// 建序=Background→TopLeft→TopRight（FUN_6f2c2d10 三段幂等建声明序）。
#[test]
fn layer_build_order_and_identity() {
    assert_eq!(
        LAYER_BUILD_ORDER,
        [
            GlueSpriteLayerId::Background,
            GlueSpriteLayerId::TopLeft,
            GlueSpriteLayerId::TopRight
        ]
    );
    let cases = [
        (
            GlueSpriteLayerId::Background,
            "GlueSpriteLayerBackground",
            0x190u32,
            0x2acu32,
        ),
        (
            GlueSpriteLayerId::TopLeft,
            "GlueSpriteLayerTopLeft",
            0x194,
            0x2d8,
        ),
        (
            GlueSpriteLayerId::TopRight,
            "GlueSpriteLayerTopRight",
            0x198,
            0x2e5,
        ),
    ];
    for (id, name, field, line) in cases {
        assert_eq!(id.base_name(), name);
        assert_eq!(id.glue_field(), field);
        assert_eq!(id.assert_line(), line);
    }
}

/// 槽58 安装参形（Background=(0, 分派回调)；角层=(-1, 0)——E-0134②
/// param_2≠-1 走 FUN_6f185810 替换支；param_3=FUN_6f765130 仅 Background）。
#[test]
fn install_params_flags_state() {
    assert_eq!(GlueSpriteLayerId::Background.install_param2(), 0);
    assert_eq!(
        GlueSpriteLayerId::Background.install_param3(),
        FN_MAGIC_DISPATCH
    );
    assert_eq!(GlueSpriteLayerId::TopLeft.install_param2(), -1);
    assert_eq!(GlueSpriteLayerId::TopLeft.install_param3(), 0);
    assert_eq!(GlueSpriteLayerId::TopRight.install_param2(), -1);
    assert_eq!(GlueSpriteLayerId::TopRight.install_param3(), 0);
    // flags：Background |1 再 |2（0x3）；角层仅 |2。
    assert_eq!(GlueSpriteLayerId::Background.flags_mask(), 0x3);
    assert_eq!(GlueSpriteLayerId::TopLeft.flags_mask(), 0x2);
    assert_eq!(GlueSpriteLayerId::TopRight.flags_mask(), 0x2);
    // 状态实参：Background=DAT_6fbe548c 门 on 支 (2,0x200)；角层=(1,0)。
    assert_eq!(
        GlueSpriteLayerId::Background.state_args(),
        BACKGROUND_GATE_ARGS_ON
    );
    assert_eq!(BACKGROUND_GATE_ARGS_ON, (2, 0x200));
    assert_eq!(GlueSpriteLayerId::TopLeft.state_args(), CORNER_STATE_ARGS);
    assert_eq!(CORNER_STATE_ARGS, (1, 0));
}

/// Background 专属面：alpha 0.5f（FUN_6f0a3930(0x3f000000)）+"Color" 偏好键。
#[test]
fn background_alpha_and_color_pref() {
    assert!((BACKGROUND_ALPHA - 0.5).abs() < f32::EPSILON);
    assert_eq!(BACKGROUND_COLOR_PREF_KEY, "Color");
    assert!(GlueSpriteLayerId::Background.background_face());
    assert!(!GlueSpriteLayerId::TopLeft.background_face());
    assert!(!GlueSpriteLayerId::TopRight.background_face());
}

/// 显隐对极性（FUN_6f2c2d10 尾段：param_1==0→vt+0xd0 隐；非 0→vt+0xd4 显
/// ——E-0177 帧显隐极性定案）。
#[test]
fn visibility_polarity() {
    assert_eq!(visibility_slot(true), HIDE_SLOT_VA_OFF);
    assert_eq!(visibility_slot(false), SHOW_SLOT_VA_OFF);
    assert_eq!(HIDE_SLOT_VA_OFF, 0xd0);
    assert_eq!(SHOW_SLOT_VA_OFF, 0xd4);
}

/// 活档锚常量（体全文在库摘要的 VA 集）。
#[test]
fn anchor_constants() {
    assert_eq!(FN_LAYER_INIT, 0x6f2c_2d10);
    assert_eq!(LAYER_ALLOC_SIZE, 0x1b0);
    assert_eq!(FN_SPRITEFRAME_BASE_CTOR, 0x6f0a_2c20);
    assert_eq!(CONTENT_INSTALL_VT_OFF, 0xe8);
    assert_eq!(FN_MAGIC_DISPATCH, 0x6f76_5130);
    assert_eq!(FN_NAME_RESOLVER_VA, 0x6f32_4ad0);
    assert_eq!(FN_ALPHA_SETTER, 0x6f0a_3930);
    assert_eq!(FN_GLUEMGR_RENDER_OVERRIDE, 0x6f2d_8110);
    assert_eq!(MENU_LOGO_BASE, "MainMenuLogo");
}

/// 纯模型解析（stub 解析器）：版本化名拼装、Miss 形、Background 专属施加。
#[test]
fn build_layers_stub_resolver() {
    let layers = build_layers(
        1,
        |name| {
            (name == "GlueSpriteLayerBackground_V1")
                .then(|| "UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdl".to_string())
        },
        true,
    );
    assert_eq!(layers.len(), 3);
    // 建序与版本化名（%s_V%d 格式）。
    assert_eq!(
        layers[0].versioned_name,
        versioned_name("GlueSpriteLayerBackground", 1)
    );
    assert_eq!(layers[1].versioned_name, "GlueSpriteLayerTopLeft_V1");
    assert_eq!(layers[2].versioned_name, "GlueSpriteLayerTopRight_V1");
    // 命中/miss 形。
    assert_eq!(
        layers[0].content,
        SpriteLayerContent::Model {
            skin_key_path: "UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdl".to_string()
        }
    );
    assert_eq!(layers[1].content, SpriteLayerContent::Miss);
    assert_eq!(layers[2].content, SpriteLayerContent::Miss);
    // 安装参形/专属面镜像。
    assert_eq!(layers[0].install_param2, 0);
    assert_eq!(layers[0].alpha, Some(BACKGROUND_ALPHA));
    assert_eq!(layers[0].color_pref, Some(BACKGROUND_COLOR_PREF_KEY));
    assert_eq!(layers[1].alpha, None);
    assert_eq!(layers[1].color_pref, None);
    assert!(layers.iter().all(|l| l.visible));
}

// ---------------------------------------------------------------------------
// 真档回放（事实①：war3skins 键值 + .mdx 在档性）
// ---------------------------------------------------------------------------

/// 生效档 war3skins 哈希门 + 打开资产流（War3Patch 装载，链序消费）。
fn open_flow() -> (AssetFlow, Vec<Archive>, CryptTable) {
    let base = Path::new(CORPUS);
    let mut patch = Archive::open(&base.join("War3Patch.mpq")).expect("War3Patch.mpq 开档");
    let crypt = CryptTable::new();
    let skins = patch
        .read_file(&crypt, b"UI\\war3skins.txt")
        .expect("war3skins 抽档");
    assert_eq!(
        hex(&sha256(&skins)),
        PATCH_SKINS_SHA256,
        "生效档 war3skins 哈希与 E-0233① 基线不符"
    );
    let mut flow = AssetFlow::open(&[
        base.join("War3Patch.mpq"),
        base.join("War3xLocal.mpq"),
        base.join("War3x.mpq"),
        base.join("war3.mpq"),
    ])
    .expect("资产流开档");
    flow.install_skins_content(&skins);
    let arcs = [
        base.join("War3Patch.mpq"),
        base.join("War3xLocal.mpq"),
        base.join("War3x.mpq"),
        base.join("war3.mpq"),
    ]
    .into_iter()
    .map(|p| Archive::open(&p).expect("链档开档"))
    .collect();
    (flow, arcs, crypt)
}

/// 三层×{V0,V1} + MainMenuLogo×{V0,V1,V1Beta} 真档键值表（E-0233① 逐键）。
#[test]
fn corpus_resolution_v0_v1() {
    let (flow, _arcs, _crypt) = open_flow();
    let expected_v0 = [
        (
            GlueSpriteLayerId::Background,
            "UI\\Glues\\MainMenu\\MainMenu3D\\MainMenu3D.mdl",
        ),
        (
            GlueSpriteLayerId::TopLeft,
            "UI\\Glues\\SpriteLayers\\TopLeftPanel.mdl",
        ),
        (
            GlueSpriteLayerId::TopRight,
            "UI\\Glues\\SpriteLayers\\TopRightPanel.mdl",
        ),
    ];
    let expected_v1 = [
        (
            GlueSpriteLayerId::Background,
            "UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdl",
        ),
        (
            GlueSpriteLayerId::TopLeft,
            "UI\\Glues\\SpriteLayers\\Expansion\\TopLeftPanel-Expansion.mdl",
        ),
        (
            GlueSpriteLayerId::TopRight,
            "UI\\Glues\\SpriteLayers\\Expansion\\TopRightPanel-Expansion.mdl",
        ),
    ];
    for (version, table) in [(0u32, expected_v0), (1, expected_v1)] {
        let layers = build_layers(version, |name| flow.resolve_hit(name).ok(), true);
        assert_eq!(layers.len(), 3, "V{version} 三层装配");
        for (layer, (id, path)) in layers.iter().zip(table) {
            assert_eq!(layer.id, id, "V{version} 建序");
            assert_eq!(
                layer.content,
                SpriteLayerContent::Model {
                    skin_key_path: path.to_string()
                },
                "V{version} {:?} 键值",
                layer.id
            );
        }
    }
    // MainMenuLogo（CMainMenu 槽55 安装面基名；E-0166①/E-0233① 表）。
    for (version, path) in [
        (
            0u32,
            "UI\\Glues\\MainMenu\\WarCraftIIILogo\\WarCraftIIILogo.mdl",
        ),
        (
            1,
            "UI\\Glues\\MainMenu\\WarCraftIIILogo_exp\\WarCraftIIILogo_exp.mdl",
        ),
        (
            2, // V1Beta 键面（war3skins 后缀字面量；解析器按名拼接，无枚举约束）
            "UI\\Glues\\MainMenu\\WarCraftIIILogo_exp\\WarCraftIIILogo_expbeta.mdl",
        ),
    ] {
        let name = match version {
            2 => format!("{MENU_LOGO_BASE}_V1Beta"),
            v => versioned_name(MENU_LOGO_BASE, v),
        };
        assert_eq!(
            flow.resolve_hit(&name).ok().as_deref(),
            Some(path),
            "{name} 键值"
        );
    }
}

/// .mdx 在档性（字面 .mdl 全档 MISS 的现象族承载面）：键值 .mdl → .mdx 变体
/// 在四档之一在档且头 4 字节=MDLX（E-0233① 断言镜像；大小写不敏感按
/// (listfile) 小写映射解析——MainMenu3D/MainMenu3d 异写）。
#[test]
fn corpus_mdx_presence_and_magic() {
    let (_flow, mut arcs, crypt) = open_flow();
    let mdx_paths = [
        "UI\\Glues\\MainMenu\\MainMenu3d\\MainMenu3d.mdx",
        "UI\\Glues\\MainMenu\\MainMenu3d_exp\\MainMenu3d_exp.mdx",
        "UI\\Glues\\SpriteLayers\\TopLeftPanel.mdx",
        "UI\\Glues\\SpriteLayers\\Expansion\\TopLeftPanel-Expansion.mdx",
        "UI\\Glues\\SpriteLayers\\TopRightPanel.mdx",
        "UI\\Glues\\SpriteLayers\\Expansion\\TopRightPanel-Expansion.mdx",
        "UI\\Glues\\MainMenu\\WarCraftIIILogo\\WarCraftIIILogo.mdx",
        "UI\\Glues\\MainMenu\\WarCraftIIILogo_exp\\WarCraftIIILogo_exp.mdx",
    ];
    for path in mdx_paths {
        let mut found = false;
        for arc in arcs.iter_mut() {
            // (listfile) 小写映射解析（档案实存异写承载）。
            let list = arc
                .read_file(&crypt, b"(listfile)")
                .expect("(listfile) 抽档");
            let names = String::from_utf8_lossy(&list).replace("\r\n", "\n");
            let Some(stored) = names
                .split('\n')
                .map(str::trim)
                .find(|n| n.eq_ignore_ascii_case(path))
            else {
                continue;
            };
            let stored = stored.to_string();
            let data = arc.read_file(&crypt, stored.as_bytes()).expect(".mdx 抽档");
            assert_eq!(&data[..4], b"MDLX", "{stored} 魔数");
            found = true;
            break;
        }
        assert!(found, "{path} 在四档零命中（.mdx 在档性 E-0233①）");
    }
}

// ---------------------------------------------------------------------------
// 增补刀（2026-11-18）：三层实例/装载/帧矩形/幂等/显隐/失败分支
// （E-0233①②+E-0235⑧+E-0273 复核勘误消费面）
// ---------------------------------------------------------------------------

use war3::fdf::layout::LayoutRect;
use war3::glue::spritelayers::{
    extension_probe, layer_frame_eval, load_layer_asset, mdx_open_path, SpriteLayerAsset,
    SpriteLayerOpenRoute, SpriteLayerSet, EXT_PROBE_MDL, EXT_PROBE_MDX, EXT_PROBE_OTHER,
};

/// 尾扩展名探针 + `.mdl` 尾字符改写（FUN_6f819e50/FUN_6f81ab30 消费面，
/// E-0235⑧：`&0xdf` 大小写不敏感；仅 probe==0 可改写）。
#[test]
fn mdx_rewrite_and_probe() {
    assert_eq!(extension_probe("UI\\X\\A.mdl"), EXT_PROBE_MDL);
    assert_eq!(extension_probe("UI\\X\\A.MDL"), EXT_PROBE_MDL);
    assert_eq!(extension_probe("UI\\X\\A.mdx"), EXT_PROBE_MDX);
    assert_eq!(extension_probe("UI\\X\\A.MDX"), EXT_PROBE_MDX);
    // 无 '.'/前缀不符/第三字符他者→2。
    assert_eq!(extension_probe("UI\\X\\A"), EXT_PROBE_OTHER);
    assert_eq!(extension_probe("UI\\X\\A.mdz"), EXT_PROBE_OTHER);
    assert_eq!(extension_probe("UI\\X\\A.txt"), EXT_PROBE_OTHER);
    assert_eq!(
        mdx_open_path("UI\\Glues\\SpriteLayers\\TopLeftPanel.mdl").as_deref(),
        Some("UI\\Glues\\SpriteLayers\\TopLeftPanel.mdx")
    );
    // 大写键面尾字符直写 'x'（0x78 非大小写保持；MPQ 名解析大小写不敏感）。
    assert_eq!(
        mdx_open_path("UI\\X\\Panel.MDL").as_deref(),
        Some("UI\\X\\Panel.MDx")
    );
    assert_eq!(mdx_open_path("UI\\X\\A.mdx"), None);
    assert_eq!(mdx_open_path("UI\\X\\A"), None);
}

/// 装载分派体全分支（stub 读闭包；E-0235⑧ 路径族 + 失败面结构化承载）。
#[test]
fn load_layer_asset_stub_branches() {
    /// 魔数不过的最小 .mdx 桩（ParseFailed 面）。
    const BAD_MDX: &[u8] = b"MDLX junk";
    let hit = |p: &str| -> std::io::Result<Vec<u8>> {
        match p {
            "k\\a.mdx" => Ok(BAD_MDX.to_vec()),
            "k\\b.mdx" => Err(std::io::Error::other("mdx miss")),
            "k\\b.mdl" => Ok(Vec::new()),
            "k\\c.mdx" => Err(std::io::Error::other("mdx miss")),
            "k\\c.mdl" => Err(std::io::Error::other("mdl miss")),
            _ => Err(std::io::Error::other("no stub")),
        }
    };
    // .mdx 命中但解析失败（魔数门：File is not a binary model file）。
    match load_layer_asset("k\\a.mdl", hit) {
        SpriteLayerAsset::ParseFailed { open_path, error } => {
            assert_eq!(open_path, "k\\a.mdx");
            assert!(!error.is_empty());
        }
        other => panic!("a: {other:?}"),
    }
    // .mdx miss→原名重开命中=文本面未证 Pending（不实现解析）。
    match load_layer_asset("k\\b.mdl", hit) {
        SpriteLayerAsset::MdlTextFace { open_path } => assert_eq!(open_path, "k\\b.mdl"),
        other => panic!("b: {other:?}"),
    }
    // 双开档 miss。
    match load_layer_asset("k\\c.mdl", hit) {
        SpriteLayerAsset::OpenMiss { mdx_path, key_path } => {
            assert_eq!(mdx_path, "k\\c.mdx");
            assert_eq!(key_path, "k\\c.mdl");
        }
        other => panic!("c: {other:?}"),
    }
    // 键面 .mdx 直开失败=OpenMiss（无改写回退支——回退支属 .mdl 分支）。
    match load_layer_asset("k\\c.mdx", hit) {
        SpriteLayerAsset::OpenMiss { mdx_path, key_path } => {
            assert_eq!(mdx_path, "k\\c.mdx");
            assert_eq!(key_path, "k\\c.mdx");
        }
        other => panic!("c-mdx: {other:?}"),
    }
    // probe==2 分支未证=结构化未闭（不实现不猜）。
    match load_layer_asset("k\\e.txt", hit) {
        SpriteLayerAsset::KeyFaceUnclosed { probe } => assert_eq!(probe, EXT_PROBE_OTHER),
        other => panic!("e: {other:?}"),
    }
}

/// 三层集合：幂等门/实例独立性/尾段显隐统一施加（FUN_6f2c2d10 体级镜像）。
#[test]
fn set_idempotent_independent_and_visibility() {
    let host = LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    };
    let mut set = SpriteLayerSet::default();
    // 最小 MDLX 桩（魔数门+VERS 节=E-0235 装载头最小可解析形；语料 VERS 恒 800）。
    let minimal_mdlx: Vec<u8> = {
        let mut v = b"MDLXVERS".to_vec();
        v.extend_from_slice(&4u32.to_le_bytes());
        v.extend_from_slice(&800u32.to_le_bytes());
        v
    };
    // 首调：解析器只认 Background——三层全建（FUN_6f2c2d10 帧分配+存指针
    // **先于**名解析：键 miss 层同样建帧，门即闭）；只有 Background 拿到
    // 模型资产，角层=NameMiss——三层实例状态独立。
    set.ensure_layers(
        1,
        |name| {
            (name == "GlueSpriteLayerBackground_V1")
                .then(|| "UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdl".to_string())
        },
        |path| {
            (path == "UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdx")
                .then(|| minimal_mdlx.clone())
                .ok_or_else(|| std::io::Error::other("stub miss"))
        },
        host,
        true,
    );
    assert_eq!(set.built_count(), 3);
    assert!(matches!(
        &set.layer(GlueSpriteLayerId::Background).unwrap().asset,
        SpriteLayerAsset::Model { .. }
    ));
    for id in [GlueSpriteLayerId::TopLeft, GlueSpriteLayerId::TopRight] {
        assert!(
            matches!(&set.layer(id).unwrap().asset, SpriteLayerAsset::NameMiss),
            "{id:?} 残缺解析器下=NameMiss"
        );
    }
    let bg0 = set.layer(GlueSpriteLayerId::Background).unwrap().clone();
    let tl0 = set.layer(GlueSpriteLayerId::TopLeft).unwrap().clone();

    // 二调：全量解析器——三层零重建（指针门语义；键 miss 层不重装载、
    // 版本不复查）。显隐仍每调必施（尾段循环独立于建段）。
    set.ensure_layers(
        1,
        |name| Some(format!("UI\\{name}.mdl")),
        |_| Err(std::io::Error::other("stub miss")),
        host,
        true,
    );
    assert_eq!(set.built_count(), 3);
    assert_eq!(*set.layer(GlueSpriteLayerId::Background).unwrap(), bg0);
    assert!(matches!(
        &set.layer(GlueSpriteLayerId::TopLeft).unwrap().asset,
        SpriteLayerAsset::NameMiss
    ));
    // 单层幂等重入=false 且实例不变。
    assert!(!set.ensure_layer(
        GlueSpriteLayerId::TopLeft,
        1,
        |_| None,
        |_| Err(std::io::Error::other("stub miss")),
        host
    ));
    assert_eq!(*set.layer(GlueSpriteLayerId::TopLeft).unwrap(), tl0);

    // 三层安装参形差异镜像（E-0273 勘误：Background 专属面不落角层）。
    let bg = set.layer(GlueSpriteLayerId::Background).unwrap();
    assert_eq!(
        (bg.frame.install_param2, bg.frame.install_param3),
        (0, FN_MAGIC_DISPATCH)
    );
    assert_eq!(bg.frame.flags_mask, 0x3);
    assert_eq!(bg.frame.alpha, Some(BACKGROUND_ALPHA));
    assert_eq!(bg.frame.color_pref, Some(BACKGROUND_COLOR_PREF_KEY));
    for id in [GlueSpriteLayerId::TopLeft, GlueSpriteLayerId::TopRight] {
        let l = set.layer(id).unwrap();
        assert_eq!((l.frame.install_param2, l.frame.install_param3), (-1, 0));
        assert_eq!(l.frame.flags_mask, 0x2);
        assert_eq!(l.frame.state_args, CORNER_STATE_ARGS);
        assert_eq!(l.frame.alpha, None);
        assert_eq!(l.frame.color_pref, None);
    }

    // 尾段显隐统一施加（param_1==0→vt+0xd0 全隐；非 0→vt+0xd4 全显）。
    set.set_visible_all(false);
    assert!(set.built_layers().all(|l| !l.frame.visible));
    set.set_visible_all(true);
    assert!(set.built_layers().all(|l| l.frame.visible));

    // 帧矩形=宿主（bd750 子填父形求值）。
    for l in set.built_layers() {
        assert_eq!(l.frame_rect, Some(host));
    }
}

/// 帧矩形求值器直测（bd750 默认双锚槽 0/8→四分量全落宿主；E-0140③/E-0222③）。
#[test]
fn layer_frame_eval_solves_host() {
    let host = LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    };
    assert_eq!(layer_frame_eval(host).solve(), Some(host));
    // 非零原点宿主同样满填（锚定分量直取宿主四角）。
    let off = LayoutRect {
        c: [10.0, 20.0, 610.0, 820.0],
    };
    assert_eq!(layer_frame_eval(off).solve(), Some(off));
}

/// 真档三层独立装载（V1 键面；E-0233① 尺寸锚：Background=War3x 798240B、
/// TopLeft-Expansion=War3x 360016B、TopRight-Expansion=War3Patch 339976B
/// 覆盖序胜出；全部经 .mdl→.mdx 改写首开=E-0235⑧ 主路径）。
#[test]
fn corpus_three_layer_load_v1() {
    let (flow, _arcs, _crypt) = open_flow();
    let flow = std::cell::RefCell::new(flow);
    let host = LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    };
    let mut set = SpriteLayerSet::default();
    set.ensure_layers(
        1,
        |name| flow.borrow().resolve_hit(name).ok(),
        |path| flow.borrow_mut().read_asset(path),
        host,
        true,
    );
    assert_eq!(set.built_count(), 3);
    let expected = [
        (
            GlueSpriteLayerId::Background,
            "UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdx",
            798_240usize,
        ),
        (
            GlueSpriteLayerId::TopLeft,
            "UI\\Glues\\SpriteLayers\\Expansion\\TopLeftPanel-Expansion.mdx",
            360_016,
        ),
        (
            GlueSpriteLayerId::TopRight,
            "UI\\Glues\\SpriteLayers\\Expansion\\TopRightPanel-Expansion.mdx",
            339_976,
        ),
    ];
    for (id, open_path, bytes) in expected {
        let inst = set.layer(id).expect("三层全建");
        assert_eq!(inst.frame.id, id);
        match &inst.asset {
            SpriteLayerAsset::Model {
                open_path: got_path,
                via,
                bytes_len,
                model,
            } => {
                assert_eq!(got_path, open_path, "{id:?} 开档路径（键面改写）");
                assert_eq!(*via, SpriteLayerOpenRoute::MdxRewrite);
                assert_eq!(*bytes_len, bytes, "{id:?} 开档字节=E-0233① 尺寸锚");
                assert!(
                    !model.geosets.is_empty(),
                    "{id:?} MDLX 解析产物非空（E-0235⑨ 全语料精确 EOF）"
                );
            }
            other => panic!("{id:?} 装载 {other:?}"),
        }
        assert_eq!(inst.frame_rect, Some(host), "{id:?} 层帧=宿主满屏域");
        assert!(inst.frame.visible);
    }
}

/// 真档 V0 键面（ROC 面；E-0233①：TopLeft_V0/V1Beta 共面 TopLeftPanel.mdl
/// →War3x 344228B；Background_V0→war3.mpq MainMenu3d.mdx 2142419B）。
#[test]
fn corpus_three_layer_load_v0() {
    let (flow, _arcs, _crypt) = open_flow();
    let flow = std::cell::RefCell::new(flow);
    let mut set = SpriteLayerSet::default();
    set.ensure_layers(
        0,
        |name| flow.borrow().resolve_hit(name).ok(),
        |path| flow.borrow_mut().read_asset(path),
        LayoutRect {
            c: [0.0, 0.0, 600.0, 800.0],
        },
        true,
    );
    let expected = [
        (
            GlueSpriteLayerId::Background,
            "UI\\Glues\\MainMenu\\MainMenu3D\\MainMenu3D.mdx",
            2_142_419usize,
        ),
        (
            GlueSpriteLayerId::TopLeft,
            "UI\\Glues\\SpriteLayers\\TopLeftPanel.mdx",
            344_228,
        ),
        (
            GlueSpriteLayerId::TopRight,
            "UI\\Glues\\SpriteLayers\\TopRightPanel.mdx",
            319_376,
        ),
    ];
    for (id, open_path, bytes) in expected {
        match &set.layer(id).unwrap().asset {
            SpriteLayerAsset::Model {
                open_path: got,
                bytes_len,
                ..
            } => {
                assert_eq!(got, open_path, "{id:?} V0 开档路径");
                assert_eq!(*bytes_len, bytes, "{id:?} V0 尺寸锚");
            }
            other => panic!("{id:?} V0 装载 {other:?}"),
        }
    }
}
