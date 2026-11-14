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
