//! E-0304 增补四契约 v4 消费验收（菜单模型批光照＋雾；2026-11-29 写码窗；纯消费零 REA job）。
//!
//! 证据契约＝`docs/evidence/e0304.md` 增补四「消费契约（v4 改订）」第 1–7 条；事实㉓–㉘；摘要
//! `evidence/summaries/e0304-model-light-chain.txt` R–U 段；运行期实验档 `evidence/experiments/e0304-rt-menu-lights-fog.md`。
//!
//! 契约要点（逐条对应下方测试）：
//! - ㉓ 稳态上传 `n=min(上限, 使能候选数)`；位置恰为 (0,0,1) 的点光跳过；权重＝`强度/(1+d·线性+d²·二次)+环境强度`。
//! - ㉔㉗ 雾＝`UI\MiscData.txt` `[MenuZFog]` 第 `[0x6fb592f0]` 组（本安装＝第 2 组）：线性、起 0、终 7000、密 1、
//!   色 (A,R,G,B)=(255,178,178,204)；`[DefaultZFog]`＝(0, 20000, 50000, 0, 0,0,0,0)。
//! - ㉘ 运行期：五盏 Omni 全上传；漫反射字节＝`int(f32(色)×255)` 按 B,G,R；强度＝LITE 强度。
//! - 契约 3（2026-12-02 GL 1.2.1 §2.13.1 勘误）：受光层逐顶点 `C=clamp(Σ att·dif·(N·L)⊗趟色,0,1)`、
//!   `A=clamp(趟色A,0,1)`（光照不改 alpha，灯 alpha 乘子恒 1.0）；
//!   契约 4：Unshaded 仅 EMISSION；契约 5：光照钳位→纹理 MODULATE→雾只混 RGB（GL 1.2.1 §2.13.7/§3.10）。
//!
//! 预期值来源：契约第 7 条（单元数值例）＋运行期读数表（事实㉘）。语料缺席＝skip-with-reason 早退；语料在场时
//! 开档／提取／解析失败硬红。WARP 合成例＝契约文字的直接推论。

mod common;

use std::path::Path;

use war3::model::{GenObject, Geoset, LightNode, Material, MaterialLayer, MdlxModel, Texture};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::model3d::{Mat4, Model3dRenderer, ModelMesh, SceneCamera, TexturePayload};
use war3::render::model_shading::{
    attenuation_e0304, compose_fragment_e0304, select_lights_e0304, upload_count_e0304,
    vertex_light_e0304, EngineLight, LightKind, SceneFog, ATTEN_QUADRATIC_E0304,
};
use war3::render::wgpu;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GSEQ_NONE: u32 = 0xffff_ffff;

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 语料装载：只有 MPQ 缺席才 skip；开档／提取失败硬红；字节数与 sha256 前 16 位＝在档锚。
fn mpq_file(archive: &str, inner: &str, bytes: usize, sha16: &str) -> Option<Vec<u8>> {
    let path = Path::new(INSTALL).join(archive);
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&path).unwrap_or_else(|e| panic!("{archive} open {e:?}"));
    let data = arch
        .read_file(&crypt, inner.as_bytes())
        .unwrap_or_else(|e| panic!("{archive}!{inner} extract {e:?}"));
    assert_eq!(data.len(), bytes, "{archive}!{inner} 档内字节数");
    assert!(
        hex(&common::sha256(&data)).starts_with(sha16),
        "{archive}!{inner} SHA-256 前 16 位"
    );
    Some(data)
}

fn menu_model() -> Option<MdlxModel> {
    // E-0304 事实⑨：解密档 MainMenu3d_exp（798,240 字节）。
    let data = mpq_file(
        "War3x.mpq",
        "UI\\Glues\\MainMenu\\MainMenu3d_exp\\MainMenu3d_exp.mdx",
        798_240,
        "d974d4863220d6ef",
    )?;
    Some(war3::model::parse(&data).expect("MainMenu3d_exp parse"))
}

// ═════════════════════════
// 事实㉓：上传灯数、权重、跳过规则
// ═════════════════════════

fn point(pos: [f32; 3], intensity: f32) -> EngineLight {
    EngineLight {
        enabled: true,
        kind: LightKind::Point,
        pos,
        diffuse: [1.0; 3],
        diffuse_scale: intensity,
        ambient: [0.0; 3],
        ambient_scale: 0.0,
    }
}

/// 稳态 `n=min(上限, 候选)`：5 候选上限 8 ⇒ 5（v1「候选−1」读错的回归锚）；超上限取权重前 N，方向光在前。
#[test]
fn upload_count_is_min_of_cap_and_candidates() {
    assert_eq!(
        upload_count_e0304(5, 8),
        5,
        "五盏 Omni 全上传（运行期五槽全使能）"
    );
    assert_eq!(upload_count_e0304(0, 8), 0);
    assert_eq!(upload_count_e0304(9, 8), 8);
    // 跳过规则：禁用灯、位置恰为 (0,0,1) 的点光不参选（0x6f0cc7fb jnp）。
    let mut stale = point([0.0, 0.0, 1.0], 240.0);
    stale.enabled = false;
    let lights = [
        point([10.0, 0.0, 0.0], 100.0),
        point([0.0, 0.0, 1.0], 240.0),
        stale,
        point([50.0, 0.0, 0.0], 100.0),
    ];
    let got = select_lights_e0304(&lights, [0.0; 3], 8);
    assert_eq!(got.len(), 2, "原位点光跳过、禁用灯跳过");
    assert_eq!(got[0].pos, [10.0, 0.0, 0.0], "权重降序：近灯在前");
    assert_eq!(got[1].pos, [50.0, 0.0, 0.0]);
    // 超上限：方向光在前，其后点光权重降序。
    let dir = EngineLight {
        kind: LightKind::Directional,
        pos: [0.0, 0.0, 1.0],
        diffuse_scale: 0.5,
        ..point([0.0; 3], 0.0)
    };
    let mut many = vec![dir];
    for i in 0..4 {
        many.push(point([100.0 * (i + 1) as f32, 0.0, 0.0], 100.0));
    }
    let got = select_lights_e0304(&many, [0.0; 3], 3);
    assert_eq!(got.len(), 3);
    assert_eq!(got[0].kind, LightKind::Directional, "方向光压过点光");
    assert_eq!(
        (got[1].pos[0], got[2].pos[0]),
        (100.0, 200.0),
        "点光权重降序"
    );
}

/// 衰减 `att=1/(1+0·d+0.0005·d²)`（事实⑤：线性 0／二次 0.0005）。
#[test]
fn attenuation_pair_is_linear_zero_quadratic_half_milli() {
    assert_eq!(ATTEN_QUADRATIC_E0304, 0.0005);
    assert!((attenuation_e0304(0.0) - 1.0).abs() < 1e-6);
    assert!(
        (attenuation_e0304(100.0) - 1.0 / 6.0).abs() < 1e-7,
        "d=100 ⇒ 1/6"
    );
    assert!(
        (attenuation_e0304(300.0) - 1.0 / 46.0).abs() < 1e-7,
        "d=300 ⇒ 1/46"
    );
    assert!(
        (attenuation_e0304(1000.0) - 1.0 / 501.0).abs() < 1e-7,
        "d=1000 ⇒ 1/501"
    );
}

// ═════════════════════════
// 契约 7(a)：光照与 alpha 数值例
// ═════════════════════════

/// N·L=1、d=0/100/1000 的灯项（白光强度 240）；背光面 RGB=0；GL 1.2.1 §2.13.1 光照不改 alpha（a 恒 1.0）。
#[test]
fn vertex_light_numerics() {
    let l = point([0.0, 0.0, 0.0], 240.0);
    // 顶点在 (0,0,d)、法线指向灯 (0,0,−1)：N·L=1、灯项＝240/(1+0.0005·d²)（浮点不钳）。契约例的 d=0 为退化
    // （顶点与灯重合＝方向未定义）故取 d=1／300／1000。
    let at = |d: f32| vertex_light_e0304([0.0, 0.0, d], [0.0, 0.0, -1.0], &[l]);
    let v1 = at(1.0);
    let want = 240.0 / 1.0005;
    assert!(
        (v1[0] - want).abs() < 1e-3 && (v1[3] - 1.0).abs() < 1e-6,
        "d=1 ⇒ RGB=240/1.0005（超 1 不钳）、alpha 乘子恒 1.0"
    );
    let v300 = at(300.0);
    let want = 240.0 / 46.0;
    assert!(
        (v300[0] - want).abs() < 1e-3 && (v300[3] - 1.0).abs() < 1e-6,
        "d=300 ⇒ RGB=240/46、alpha 乘子恒 1.0"
    );
    let v1000 = at(1000.0);
    let want = 240.0 / 501.0;
    assert!((v1000[1] - want).abs() < 1e-4, "d=1000 ⇒ 240/501");
    // 背光面：法线背离灯 ⇒ (N·L)+=0 ⇒ RGB=0，alpha 乘子仍为 1.0（GL 1.2.1 §2.13.1）。
    let back = vertex_light_e0304([0.0, 0.0, 100.0], [0.0, 0.0, 1.0], &[l]);
    assert_eq!(back, [0.0, 0.0, 0.0, 1.0], "N·L<0 RGB 取 0、alpha 恒 1.0");
    // 斜向：N·L=1/3 的合成例（渲染例同式：顶点到灯 (200,−100,200)）。
    let l = point([0.0, -100.0, 0.0], 69.0);
    let v = vertex_light_e0304([-200.0, 0.0, -200.0], [0.0, -1.0, 0.0], &[l]);
    assert!(
        (v[0] - 0.5).abs() < 1e-4 && (v[3] - 1.0).abs() < 1e-6,
        "69×(1/46)×(1/3)=0.5，alpha 恒 1.0"
    );
    // 有色灯：RGB 各乘漫反射色字节/255，alpha 恒 1.0。
    let l = EngineLight {
        diffuse: [96.0 / 255.0, 1.0, 196.0 / 255.0],
        diffuse_scale: 240.0,
        ..point([0.0, 0.0, 0.0], 240.0)
    };
    let v = vertex_light_e0304([0.0, 0.0, 100.0], [0.0, 0.0, -1.0], &[l]);
    let att = 1.0 / 6.0;
    assert!((v[0] - att * 240.0 * 96.0 / 255.0).abs() < 1e-3);
    assert!((v[2] - att * 240.0 * 196.0 / 255.0).abs() < 1e-3);
    assert!(
        (v[3] - 1.0).abs() < 1e-6,
        "GL 1.2.1 §2.13.1：光照不改变 alpha"
    );
}

/// 片元合成序（契约 3/4/5＋2026-12-02 勘误）：光照钳位在纹理之前；alpha 严格取 d_cm.a；Unshaded 仅 EMISSION；雾只混 RGB。
#[test]
fn fragment_composition_order() {
    let texel = [0.5, 0.5, 0.5, 1.0];
    // 受光层：灯项 40（超 1）× 趟色 0.5 ⇒ 钳到 1.0 再乘纹素 0.5 ⇒ 0.5（不是 40×0.5×0.5=10）。
    let c = compose_fragment_e0304(
        [40.0, 40.0, 40.0, 1.0],
        [0.5; 3],
        1.0,
        false,
        true,
        None,
        texel,
    );
    assert!((c[0] - 0.5).abs() < 1e-6, "光照后先钳 [0,1] 再进纹理");
    assert_eq!(c[3], 1.0, "alpha 保持趟色 A");
    // 未饱和：灯 0.4 × 趟色 0.5 = 0.2 × 纹素 0.5 = 0.1。
    let c = compose_fragment_e0304(
        [0.4, 0.4, 0.4, 1.0],
        [0.5; 3],
        1.0,
        false,
        true,
        None,
        texel,
    );
    assert!((c[0] - 0.1).abs() < 1e-6);
    // GL 1.2.1 §2.13.1：背光透明受光层 N·L=0 ⇒ RGB=0 但 alpha 仍为趟色 A（锁链/飞鸟不因背光被 alpha 测试丢弃）。
    let c = compose_fragment_e0304([0.0; 4], [1.0; 3], 1.0, false, true, None, texel);
    assert_eq!(c[0], 0.0);
    assert_eq!(
        c[3], 1.0,
        "GL 1.2.1 §2.13.1：A_v = d_cm.a（背光面保持趟色 alpha，不受 N·L 衰减）"
    );
    let c = compose_fragment_e0304([0.5; 4], [1.0; 3], 0.8, false, true, None, texel);
    assert!((c[3] - 0.8).abs() < 1e-6, "0.8(趟色A)×1.0(纹素A)");
    // Unshaded：EMISSION=趟色，无灯项，alpha=趟色A。
    let c = compose_fragment_e0304([40.0; 4], [0.5; 3], 1.0, true, true, None, texel);
    assert!(
        (c[0] - 0.25).abs() < 1e-6 && (c[3] - 1.0).abs() < 1e-6,
        "EMISSION=趟色 × 纹素、alpha=趟色A×纹素A（灯项不参与）"
    );
    // 光照关（记录 bit0 置）：现行恒等承载。
    let c = compose_fragment_e0304([0.0; 4], [0.5; 3], 1.0, false, false, None, texel);
    assert!((c[0] - 0.25).abs() < 1e-6);
    // 雾：z=500、起 0 终 1000 ⇒ f=0.5；只混 RGB，alpha 不变。
    let fog = SceneFog {
        mode: 0,
        start: 0.0,
        end: 1000.0,
        density: 1.0,
        color: [51.0 / 255.0, 102.0 / 255.0, 153.0 / 255.0],
    };
    let c = compose_fragment_e0304(
        [1.0; 4],
        [1.0; 3],
        0.75,
        false,
        true,
        Some((&fog, 500.0)),
        [200.0 / 255.0, 200.0 / 255.0, 200.0 / 255.0, 1.0],
    );
    assert!((c[0] * 255.0 - 125.5).abs() < 0.05, "R=0.5×200+0.5×51");
    assert!((c[1] * 255.0 - 151.0).abs() < 0.05, "G=0.5×200+0.5×102");
    assert!((c[2] * 255.0 - 176.5).abs() < 0.05, "B=0.5×200+0.5×153");
    assert!((c[3] - 0.75).abs() < 1e-6, "雾不改 alpha");
}

// ═════════════════════════
// 事实㉔㉗：雾因子与数据源
// ═════════════════════════

/// 线性雾因子 z=0/700/3500/7000 ⇒ 1.0/0.9/0.5/0.0；越界钳位；EXP/EXP2 式。
#[test]
fn fog_factor_linear_exp_exp2() {
    let lin = SceneFog {
        mode: 0,
        start: 0.0,
        end: 7000.0,
        density: 1.0,
        color: [178.0 / 255.0, 178.0 / 255.0, 204.0 / 255.0],
    };
    for (z, want) in [(0.0, 1.0), (700.0, 0.9), (3500.0, 0.5), (7000.0, 0.0)] {
        assert!((lin.factor(z) - want).abs() < 1e-5, "z={z}");
    }
    assert_eq!(lin.factor(-5.0), 1.0, "近平面外钳 1");
    assert_eq!(lin.factor(9000.0), 0.0, "终点外钳 0");
    let exp = SceneFog {
        mode: 1,
        start: 0.0,
        end: 7000.0,
        density: 0.5,
        color: [0.0; 3],
    };
    assert!(
        (exp.factor(2.0) - (-1.0f32).exp()).abs() < 1e-6,
        "EXP=exp(−d·z)"
    );
    let exp2 = SceneFog { mode: 2, ..exp };
    assert!(
        (exp2.factor(2.0) - (-1.0f32).exp()).abs() < 1e-6,
        "EXP2=exp(−(d·z)²)＝exp(−1)"
    );
}

/// `UI\MiscData.txt` 元组读法：第 2 组＝模型批雾、第 1 组＝(0,100,5500,1,(11,20,11))、DefaultZFog 单值；色文件序 A,R,G,B。
#[test]
fn miscdata_fog_sections() {
    // 在档原文（War3Patch.mpq 版 9954 字节 sha256 d097d3cb… 的两节；CRLF 行尾）。
    let text = b"[DefaultZFog]\r\nStyle=0\r\nStart=20000\r\nEnd=50000\r\nDensity=0\r\nColor=0,0,0,0\r\n\
                \r\n[MenuZFog]\r\nStyle=0,0\r\nStart=100,0\r\nEnd=5500,7000\r\nDensity=1,1\r\n\
                Color=255,11,20,11,255,178,178,204\r\n\r\n[TerrainZFog]\r\nStyle=0\r\nStart=3000\r\n\
                End=5000\r\nDensity=0.5\r\nColor=255,0,0,0\r\n";
    let m2 = SceneFog::from_miscdata(text, "MenuZFog", 1).expect("MenuZFog 第 2 组");
    assert_eq!(m2.mode, 0);
    assert_eq!((m2.start, m2.end, m2.density), (0.0, 7000.0, 1.0));
    let want = [178.0 / 255.0, 178.0 / 255.0, 204.0 / 255.0];
    for k in 0..3 {
        assert!((m2.color[k] - want[k]).abs() < 1e-6, "色通道 {k}");
    }
    let m1 = SceneFog::from_miscdata(text, "MenuZFog", 0).expect("MenuZFog 第 1 组");
    assert_eq!((m1.start, m1.end, m1.density), (100.0, 5500.0, 1.0));
    assert_eq!(m1.color, [11.0 / 255.0, 20.0 / 255.0, 11.0 / 255.0]);
    let d = SceneFog::from_miscdata(text, "DefaultZFog", 0).expect("DefaultZFog");
    assert_eq!(
        (d.mode, d.start, d.end, d.density),
        (0, 20000.0, 50000.0, 0.0)
    );
    assert_eq!(d.color, [0.0; 3]);
    assert!(
        SceneFog::from_miscdata(text, "MenuZFog", 2).is_err(),
        "越界组=Err 不猜"
    );
    assert!(
        SceneFog::from_miscdata(text, "NoZFog", 0).is_err(),
        "缺节=Err 不猜"
    );
    // 真档：War3Patch.mpq!UI\MiscData.txt（9954 字节）。
    if let Some(data) = mpq_file(
        "War3Patch.mpq",
        "UI\\MiscData.txt",
        9_954,
        "d097d3cbb4a03719",
    ) {
        let m2 = SceneFog::from_miscdata(&data, "MenuZFog", 1).expect("真档 MenuZFog 第 2 组");
        assert_eq!(
            (m2.mode, m2.start, m2.end, m2.density),
            (0, 0.0, 7000.0, 1.0)
        );
        assert!(
            (m2.color[0] - 178.0 / 255.0).abs() < 1e-6
                && (m2.color[2] - 204.0 / 255.0).abs() < 1e-6,
            "真档色 (178,178,204)＝运行期 0xffb2b2cc"
        );
    }
}

// ═════════════════════════
// 事实⑨㉘：语料五盏 Omni（字节／强度／权重）
// ═════════════════════════

#[test]
fn menu_model_lights_match_runtime_table() {
    let Some(m) = menu_model() else {
        return;
    };
    assert_eq!(m.lights.len(), 5, "LITE 5 条");
    // (名, 枢轴, 运行期漫反射 BGRA 字节, 强度)——实验档表。
    let table: [(&str, [f32; 3], [u8; 4], f32); 5] = [
        (
            "Omni06",
            [2517.73, 1063.21, 386.932],
            [196, 255, 96, 255],
            240.0,
        ),
        (
            "Omni01",
            [343.514, -229.192, 1671.56],
            [255, 255, 242, 255],
            280.0,
        ),
        (
            "Omni03",
            [-306.761, 905.153, 436.063],
            [110, 253, 42, 255],
            170.0,
        ),
        (
            "Omni04",
            [-745.16, -1213.25, 487.806],
            [244, 98, 191, 255],
            265.0,
        ),
        (
            "Omni05",
            [1840.36, -455.749, 448.272],
            [253, 230, 214, 255],
            240.0,
        ),
    ];
    let mesh = ModelMesh::build_menu(&m);
    assert_eq!(mesh.lights.len(), 5);
    for (name, pivot, bgra, intensity) in table {
        let l = mesh
            .lights
            .iter()
            .find(|l| l.node == name)
            .unwrap_or_else(|| panic!("缺灯 {name}"));
        for k in 0..3 {
            assert!(
                (l.light.pos[k] - pivot[k]).abs() < 2e-3,
                "{name} 位置＝枢轴（模型实例矩阵恒等）"
            );
            // B,G,R 字节＝int(f32(色)×255)。
            let want = f32::from(bgra[2 - k]) / 255.0;
            assert!(
                (l.light.diffuse[k] - want).abs() < 1e-6,
                "{name} 漫反射通道 {k}：{} vs {want}",
                l.light.diffuse[k]
            );
        }
        assert_eq!(l.light.diffuse_scale, intensity, "{name} 强度");
        assert!(
            l.light.enabled && l.light.kind == LightKind::Point,
            "{name} Omni 点光"
        );
        assert_eq!(l.light.ambient_scale, 0.0, "{name} 环境强度 0");
    }
    // 权重序（契约 7(a)：模型空间原点到五灯）：Omni03>Omni04>Omni01>Omni05>Omni06。
    let lights: Vec<EngineLight> = mesh.lights.iter().map(|l| l.light).collect();
    let w = |name: &str| {
        let l = mesh.lights.iter().find(|l| l.node == name).unwrap();
        l.light.weight([0.0; 3]).unwrap()
    };
    for (name, want) in [
        ("Omni03", 0.308),
        ("Omni04", 0.234),
        ("Omni01", 0.189),
        ("Omni05", 0.126),
        ("Omni06", 0.063),
    ] {
        assert!(
            (w(name) - want).abs() < 1e-3,
            "{name} 权重 {} vs {want}",
            w(name)
        );
    }
    assert_eq!(
        select_lights_e0304(&lights, [0.0; 3], 8).len(),
        5,
        "五盏全上传"
    );
    // 法线流：逐顶点一一对应、单位长（GL 缺省不归一化——语料须自带单位法线）。
    assert_eq!(mesh.normals.len(), mesh.vertices.len(), "法线数＝顶点数");
    let mut non_unit = 0usize;
    for n in &mesh.normals {
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if (len - 1.0).abs() > 1e-3 {
            non_unit += 1;
        }
    }
    assert_eq!(non_unit, 0, "语料法线全为单位向量");
}

// ═════════════════════════
// WARP 接线：渲染器把光照与雾写进片元
// ═════════════════════════

const SIZE: u32 = 32;
const GRAY: [u8; 3] = [200, 200, 200];

fn warp_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = war3::render::headless_instance();
    match war3::render::pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::None,
        force_fallback_adapter: true,
        compatible_surface: None,
        apply_limit_buckets: false,
    })) {
        Ok(adapter) => {
            let (device, queue) = war3::render::pollster::block_on(
                adapter.request_device(&wgpu::DeviceDescriptor::default()),
            )
            .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            eprintln!("SKIP_ENV: menu_shading_e0304 WARP 测试空转绿——适配器不可得（{e:?}）");
            None
        }
    }
}

fn target(device: &wgpu::Device) -> (wgpu::TextureView, wgpu::TextureView) {
    let extent = wgpu::Extent3d {
        width: SIZE,
        height: SIZE,
        depth_or_array_layers: 1,
    };
    let color = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("shading-target"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("shading-depth"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth24Plus,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    (
        color.create_view(&wgpu::TextureViewDescriptor::default()),
        depth.create_view(&wgpu::TextureViewDescriptor::default()),
    )
}

/// 清屏（黑）——独立无深度 pass。
fn clear_black(
    device: &wgpu::Device,
    encoder: &mut wgpu::CommandEncoder,
    view: &wgpu::TextureView,
) {
    let _ = device;
    let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("shading-clear"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 1.0,
                }),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
}

/// 提交编码器并回读中心像素。
fn finish_and_center(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    mut encoder: wgpu::CommandEncoder,
    view: &wgpu::TextureView,
) -> [u8; 4] {
    let padded = (SIZE * 4).next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("shading-readback"),
        size: u64::from(padded * SIZE),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: view.texture(),
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(encoder.finish()));
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("poll");
    let data = slice.get_mapped_range().expect("map");
    let start = (SIZE / 2) as usize * padded as usize + (SIZE / 2) as usize * 4;
    let px = [
        data[start],
        data[start + 1],
        data[start + 2],
        data[start + 3],
    ];
    drop(data);
    readback.unmap();
    px
}

/// 清屏（黑）→模型绘制→回读中心像素。
fn center_pixel(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Model3dRenderer,
    view: &wgpu::TextureView,
    depth: &wgpu::TextureView,
) -> [u8; 4] {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("shading-enc"),
    });
    clear_black(device, &mut encoder, view);
    renderer.render(&mut encoder, view, depth);
    finish_and_center(device, queue, encoder, view)
}

fn shade_camera() -> SceneCamera {
    SceneCamera {
        eye: [0.0, -500.0, 0.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.9,
        near: 1.0,
        far: 35000.0,
    }
}

/// x–z 平面 ±200 四边形（法线 −y 朝相机）；灯 Omni00 在 (0,−100,0)、白光强度 `intensity`——四顶点到灯
/// (200,−100,200)：d²=90000 ⇒ att=1/46、N·L=1/3 ⇒ 逐顶点灯项恒 `intensity/138`（69 ⇒ 0.5）。
fn shade_model(filter: u32, shading: u32, intensity: f32) -> MdlxModel {
    let mut m = MdlxModel::default();
    let mut gs = Geoset::default();
    gs.positions = vec![
        [-200.0, 0.0, -200.0],
        [200.0, 0.0, -200.0],
        [200.0, 0.0, 200.0],
        [-200.0, 0.0, 200.0],
    ];
    gs.normals = vec![[0.0, -1.0, 0.0]; 4];
    gs.indices = vec![0, 1, 2, 0, 2, 3];
    // PTYP 文件域 4＝三角形（E-0285 映射 PTYP4→mode3）。
    gs.primitive_types = vec![4];
    gs.primitive_counts = vec![6];
    gs.uv_sets.push(vec![[0.0, 0.0]; 4]);
    gs.matrix_indices = vec![0; 4];
    gs.matrix_group_counts = vec![1];
    gs.matrix_nodes = vec![0];
    m.geosets.push(gs);
    m.materials.push(Material {
        priority: 0,
        flags1: 0,
        layers: vec![MaterialLayer {
            filter_mode: filter,
            shading_flags: shading,
            texture_id: 0,
            uv_slot: GSEQ_NONE,
            alpha_u32: 0,
            alpha_f32: 1.0,
            flipbook: None,
            alpha_track: None,
        }],
    });
    m.textures.push(Texture {
        replaceable: 0,
        path: "syn.blp".into(),
        flags: 3,
    });
    m.lights.push(LightNode {
        node: GenObject {
            name: "Omni00".into(),
            object_id: 0,
            parent_id: GSEQ_NONE,
            flags: 0,
            translation: None,
            rotation: None,
            scale: None,
        },
        light_type: 0,
        floats: [80.0, 200.0, 1.0, 1.0, 1.0, intensity],
        ambient: Some([1.0, 1.0, 1.0, 0.0]),
        intensity: None,
        intensity_b: None,
        color: None,
        color_b: None,
        atten_start: None,
        atten_end: None,
        visibility: None,
    });
    m.pivots = vec![[0.0, -100.0, 0.0]];
    m
}

fn fog_1000() -> SceneFog {
    SceneFog {
        mode: 0,
        start: 0.0,
        end: 1000.0,
        density: 1.0,
        color: [51.0 / 255.0, 102.0 / 255.0, 153.0 / 255.0],
    }
}

fn near_px(got: [u8; 4], want: [i32; 4], label: &str) {
    for k in 0..4 {
        assert!(
            (i32::from(got[k]) - want[k]).abs() <= 4,
            "{label}：通道 {k} 得 {} 应≈ {want:?}",
            got[k]
        );
    }
}

/// 渲染器逐帧把逐顶点灯项写进顶点缓冲；片元＝光照钳位→纹理→雾→混合。
#[test]
fn warp_renderer_applies_lighting_and_fog() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let empty: Vec<u32> = Vec::new();
    let textures = [TexturePayload {
        width: 1,
        height: 1,
        rgba: vec![GRAY[0], GRAY[1], GRAY[2], 255],
    }];
    // (filter, shading, 灯强度, 雾, 预期中心像素)。GL 1.2.1 §2.13.1 光照只作用 RGB、alpha 恒取趟色 A（=1.0→255）；
    // 雾不改 alpha。
    let cases: [(u32, u32, f32, Option<SceneFog>, [i32; 4], &str); 6] = [
        // 受光不透明、无雾：rgb=0.5×200=100、a=255。
        (0, 0, 69.0, None, [100, 100, 100, 255], "受光·无雾"),
        // 受光不透明、雾 z=500 f=0.5：(0.5×100+0.5×51, …)=(76,101,127,255)。
        (0, 0, 69.0, Some(fog_1000()), [76, 101, 127, 255], "受光·雾"),
        // Unshaded（shading 0x1）：仅 EMISSION，不受灯；雾照混：0.5×200+0.5×雾色；alpha=趟色A。
        (
            0,
            0x1,
            69.0,
            Some(fog_1000()),
            [126, 151, 177, 255],
            "Unshaded·雾",
        ),
        // Unfogged（shading 0x20 ⇒ 记录 bit1）：灯在、雾不混 ⇒ 同「受光·无雾」。
        (
            0,
            0x20,
            69.0,
            Some(fog_1000()),
            [100, 100, 100, 255],
            "Unfogged",
        ),
        // 透明受光（filter 1，alpha_ref=192/255）：即便灯项仅 0.5（<0.753），GL §2.13.1 保持 alpha=趟色A=1.0 > 192/255，
        // 锁链（GEOS[9]/GEOS[15]）与飞鸟（GEOS[0]）不因低光被丢弃，产出 rgb=0.5×200=100。
        (
            1,
            0,
            69.0,
            None,
            [100, 100, 100, 255],
            "透明受光·GL§2.13.1保留alpha",
        ),
        // 加色件（filter 3 ⇒ 记录 bit1+bit3）：雾不混；混合 (SRC_ALPHA=1.0, ONE) over 黑＝1.0×(0.5×200)=100。
        (
            3,
            0,
            69.0,
            Some(fog_1000()),
            [100, 100, 100, 255],
            "加色件·雾关·GL§2.13.1保留alpha",
        ),
    ];
    for (filter, shading, intensity, fog, want, label) in cases {
        let m = shade_model(filter, shading, intensity);
        let mesh = ModelMesh::build_menu(&m);
        let light_factor = intensity / 138.0;
        assert_eq!(mesh.normals.len(), mesh.vertices.len(), "{label} 法线流");
        assert_eq!(mesh.lights.len(), 1, "{label} 灯表");
        let mut r = Model3dRenderer::with_menu_skeleton(
            &device,
            &queue,
            wgpu::TextureFormat::Rgba8Unorm,
            &mesh,
            &shade_camera(),
            &textures,
            None,
            Default::default(),
        );
        // 未开场景着色＝现行承载：贴图原色。
        r.render_animated_in_sequence(0, &empty);
        let (view, depth) = target(&device);
        let px = center_pixel(&device, &queue, &r, &view, &depth);
        near_px(
            px,
            [200, 200, 200, 255],
            &format!("{label}·着色前（现行承载）"),
        );
        r.set_scene_shading(fog);
        r.render_animated_in_sequence(0, &empty);
        // 逐顶点灯项（CPU 侧）：四顶点 RGB 恒 light_factor、alpha 恒 1.0（GL 1.2.1 §2.13.1）。
        let lv = r.last_vertex_lights();
        assert_eq!(lv.len(), 4, "{label} 顶点灯项数");
        for (i, v) in lv.iter().enumerate() {
            assert!(
                (v[0] - light_factor).abs() < 1e-3 && (v[3] - 1.0).abs() < 1e-6,
                "{label} 顶点 {i} 灯项 {v:?}"
            );
        }
        let px = center_pixel(&device, &queue, &r, &view, &depth);
        near_px(px, want, label);
    }
}

/// 真档回归（E-0304 2026-12-02 勘误）：MainMenu3d_exp.mdx 全部 3 个受光透明（filter=1）几何集——
/// GEOS[0]（Albatross 飞鸟 624 顶点）、GEOS[9]（塔身锁链 444 顶点）、GEOS[15]（塔身锁链 700 顶点）——
/// 在 5 盏 Omni 光照下全部顶点保持 `light[3] == 1.0`（不再因低光照被 alpha_ref=192/255 裁掉）。
#[test]
fn menu_model_lit_transparent_geosets_survive_alpha_test() {
    let Some(m) = menu_model() else {
        return;
    };
    let mesh = ModelMesh::build_menu(&m);
    let lights: Vec<EngineLight> = mesh.lights.iter().map(|l| l.light).collect();
    let selected = select_lights_e0304(&lights, [0.0; 3], 8);
    assert_eq!(selected.len(), 5);
    for (gs_idx, want_verts) in [(0usize, 624usize), (9, 444), (15, 700)] {
        let gs = &m.geosets[gs_idx];
        assert_eq!(gs.positions.len(), want_verts, "GEOS[{gs_idx}] 顶点数");
        let mat = &m.materials[gs.material_index() as usize];
        assert_eq!(
            mat.layers[0].filter_mode, 1,
            "GEOS[{gs_idx}] 为 filter=1 透明层"
        );
        assert_eq!(
            mat.layers[0].shading_flags & 1,
            0,
            "GEOS[{gs_idx}] 为受光层"
        );
        let survived = gs
            .positions
            .iter()
            .zip(gs.normals.iter())
            .filter(|(&p, &n)| {
                let lv = vertex_light_e0304(p, n, &selected);
                let frag = compose_fragment_e0304(
                    lv,
                    [1.0; 3],
                    mat.layers[0].alpha_f32,
                    false,
                    true,
                    None,
                    [1.0; 4],
                );
                (lv[3] - 1.0).abs() < 1e-6 && frag[3] > 192.0 / 255.0
            })
            .count();
        assert_eq!(
            survived, want_verts,
            "GEOS[{gs_idx}] 全部顶点必须通过 alpha_ref=192/255"
        );
    }
}

/// 多实例绘制面（对局实体路径）：实例数超过初始容量 16 ⇒ 实例缓冲与部件×实例绑组**重建**——重建绑组的 uniform
/// 段尺寸须随档 uniform 有效负载同步（2026-11-29 门禁实案：漏改重建站 ⇒ wgpu 校验失败「bound with size 80
/// where the shader expects 112」，`game_client_entry` 无头链三测红）。第 0 实例恒等盖住中心像素，其余平移出视锥。
#[test]
fn warp_instance_growth_rebind_matches_uniform_payload() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let textures = [TexturePayload {
        width: 1,
        height: 1,
        rgba: vec![GRAY[0], GRAY[1], GRAY[2], 255],
    }];
    let m = shade_model(0, 0, 69.0);
    let mesh = ModelMesh::build_menu(&m);
    let mut r = Model3dRenderer::with_menu_skeleton(
        &device,
        &queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &mesh,
        &shade_camera(),
        &textures,
        None,
        Default::default(),
    );
    let view_proj = Model3dRenderer::view_proj_of(&shade_camera());
    let identity: Mat4 = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    let mut worlds = vec![identity; 40];
    for (i, w) in worlds.iter_mut().skip(1).enumerate() {
        w[12] = 100_000.0 + i as f32;
    }
    r.write_instance_uniforms(&view_proj, &worlds);
    let (view, depth) = target(&device);
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("shading-inst-enc"),
    });
    clear_black(&device, &mut encoder, &view);
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("shading-inst-pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        r.draw_instances(&mut pass, worlds.len());
    }
    let px = finish_and_center(&device, &queue, encoder, &view);
    near_px(px, [200, 200, 200, 255], "实例路·容量重建后");
}
