//! E-0295 消费锚（w31 刀）：①层插入缺省宿主矩形 `DAT_6f964260`={0,0,1,1}
//! 字节锚（角层带正交域）；②`FUN_6f0d31d0` 透视构造器公式转录
//! （fov 修正式+D3D z 域；**w46 已接线**——fov 单位域闭 E-0297⑱ ⇒
//! `bg_camera_mvp_e0295`/`set_camera` 菜单背景相机支消费）。
//! 期望值全部手算（坑则：断言期望先手算）。

use war3::render::{
    bg_camera_mvp_e0295, look_at_d3d_z_up, look_at_z_up, mat_mul, ndc_z_unit_range, ortho_e0233,
    perspective, perspective_e0295, SceneCamera, LAYER_DEFAULT_HOST_RECT_E0295,
};

/// 事实②：缺省宿主矩形=归一化全域（read_bytes 64B 直证，位级）。
#[test]
fn layer_default_host_rect_bytes() {
    assert_eq!(LAYER_DEFAULT_HOST_RECT_E0295, [0.0, 0.0, 1.0, 1.0]);
    // 位级（0x00000000/0x3f800000——与 raw bytes_hex 前缀逐 dword 对合）
    let bits: [u32; 4] = LAYER_DEFAULT_HOST_RECT_E0295.map(f32::to_bits);
    assert_eq!(bits, [0x0000_0000, 0x0000_0000, 0x3f80_0000, 0x3f80_0000]);
}

/// 事实②消费：角层带正交域自缺省宿主矩形常量装配（x0,x1,y0,y1 顺序映射）。
#[test]
fn corner_band_ortho_from_host_rect() {
    let [x0, y0, x1, y1] = LAYER_DEFAULT_HOST_RECT_E0295;
    let m = ortho_e0233(x0, x1, y0, y1, 0.0, 500.0);
    // [0,1]→NDC 平移=−1 非 0（手算：m0=2/(1−0)=2、m12=−(0+1)/1=−1）
    assert_eq!(m[0], 2.0);
    assert_eq!(m[5], 2.0);
    assert_eq!(m[10], 2.0 / 500.0);
    assert_eq!(m[12], -1.0);
    assert_eq!(m[13], -1.0);
    assert_eq!(m[14], -(0.0 + 500.0) / 500.0);
    assert_eq!(m[15], 1.0);
    // 与 w30 刀10 硬编码域逐位一致（域值相同，来源换成字节锚常量）
    let prev = ortho_e0233(0.0, 1.0, 0.0, 1.0, 0.0, 500.0);
    assert_eq!(m, prev);
}

/// 事实⑥：FUN_6f0d31d0 公式锚——手算期望（p1=1.0 rad、p2=0.75、n=1、f=500；
/// p2 此处为公式数值锚——参数域语义=宽/高见 `bg_camera_aspect_axis_e0295w51`）：
/// k=(1/√(0.75²+1))·1.0·0.5=0.4；t=tan(0.4)；
/// m[5]=1/t；m[0]=1/(t·0.75)；m[10]=501/499；m[14]=−1000/499；m[11]=+1（D3D）。
#[test]
fn perspective_e0295_formula_oracle() {
    let m = perspective_e0295(1.0f32, 0.75f32, 1.0f32, 500.0f32);
    let k = 0.4f64;
    let t = k.tan();
    let exp_m5 = (1.0 / t) as f32;
    let exp_m0 = (1.0 / (t * 0.75)) as f32;
    assert!((m[5] - exp_m5).abs() < 1e-5, "m[5]={} exp={}", m[5], exp_m5);
    assert!((m[0] - exp_m0).abs() < 1e-5, "m[0]={} exp={}", m[0], exp_m0);
    assert_eq!(m[10], 501.0 / 499.0);
    assert_eq!(m[11], 1.0, "D3D z 域 w 拷贝=+1（GL 式为 −1）");
    assert_eq!(m[14], -1000.0 / 499.0);
    // 结构面：除对角/w/z 元素外全零
    for (i, v) in m.iter().enumerate() {
        if !matches!(i, 0 | 5 | 10 | 11 | 14) {
            assert_eq!(*v, 0.0, "index {i}");
        }
    }
}

/// 事实⑥：fov 修正式与朴素 GL 透视可分辨（同 fov 下 m[5] 不同——
/// 1/√(aspect²+1) 因子使有效半角更小 ⇒ m[5] 更大）。
#[test]
fn perspective_e0295_differs_from_gl_form() {
    let d3d = perspective_e0295(1.0, 0.75, 1.0, 500.0);
    let gl = perspective(1.0, 1.0 / 0.75, 1.0, 500.0);
    assert!(d3d[5] > gl[5], "d3d m5={} gl m5={}", d3d[5], gl[5]);
    assert_eq!(gl[11], -1.0);
    assert_eq!(d3d[11], 1.0);
}

/// 事实⑥ aspect 极限：h_over_w=1（方形）时修正因子=1/√2——公式退化为
/// tan(p1·0.5/√2)，仍非朴素 tan(p1/2)。
#[test]
fn perspective_e0295_square_aspect_factor() {
    let m = perspective_e0295(1.0f32, 1.0f32, 1.0f32, 100.0f32);
    let exp = (1.0 / (2.0f64).sqrt() * 0.5).tan();
    assert!((m[5] - (1.0 / exp) as f32).abs() < 1e-5);
}

/// w46 消费刀接线锚（w51 aspect 轴序随勘正）：`bg_camera_mvp_e0295`
/// （`set_camera` 单一源）＝ [`perspective_e0295`]（fov 修正式+D3D z 域）
/// ×[`look_at_d3d_z_up`]——①与 GL 式泛型复合可分辨（m[11] 符号+m[5]
/// 修正因子）；②aspect=**800/600（帧 rect 宽/高）**——E-0295 增补注记五
/// 勘误候选（w51：asm 字节公式 `([rect+0xc]−[rect+4])/([rect+8]−[rect])`
/// =X 界/Y 界，原⑥注文「高/宽」作废）；③CAMS 三参（fov/near/far）直传
/// 零换算（E-0297⑮⑱）。
#[test]
fn bg_camera_mvp_wiring_e0295() {
    let cam = SceneCamera {
        eye: [10.0, -20.0, 30.0],
        at: [0.0, 0.0, 5.0],
        fov: 0.54,
        near: 7.0,
        far: 900.0,
    };
    let mvp = bg_camera_mvp_e0295(&cam, 800.0 / 600.0);
    let exp = ndc_z_unit_range(&mat_mul(
        &perspective_e0295(cam.fov, 800.0 / 600.0, cam.near, cam.far),
        &look_at_d3d_z_up(cam.eye, cam.at),
    ));
    assert_eq!(mvp, exp, "单一源=透视×D3D 前向相机基复合×z 域适配");
    // D3D 前向基=GL 基第三行取反（x/y 行保持——屏幕方位不变）
    let v_d3d = look_at_d3d_z_up(cam.eye, cam.at);
    let v_gl = look_at_z_up(cam.eye, cam.at);
    assert_eq!(v_d3d[0], v_gl[0]);
    assert_eq!(v_d3d[5], v_gl[5]);
    assert_eq!(v_d3d[2], -v_gl[2]);
    assert_eq!(v_d3d[10], -v_gl[10]);
    assert_eq!(v_d3d[14], -v_gl[14]);
    // 与 GL 式复合可分辨（两式异——z 域/fov 修正双差异必显于复合）
    let gl = mat_mul(
        &perspective(cam.fov, 800.0 / 600.0, cam.near, cam.far),
        &look_at_z_up(cam.eye, cam.at),
    );
    assert_ne!(mvp, gl, "e0295 复合≠GL 复合（接线防回退锚）");
    // 因子级特征（复合元素混入 view 分量，特征断言在投影因子上）：
    // z 域 D3D 型逐位（手算）——m[10]=(n+f)/(f−n)=907/893、m[11]=+1、
    // m[14]=−2fn/(f−n)；fov 修正因子使 m[5] 大于 GL 式同位。
    let m = perspective_e0295(cam.fov, 800.0 / 600.0, cam.near, cam.far);
    let g = perspective(cam.fov, 800.0 / 600.0, cam.near, cam.far);
    assert!((m[10] - 907.0 / 893.0).abs() < 1e-6, "m[10]={}", m[10]);
    assert_eq!(m[11], 1.0);
    assert_eq!(g[11], -1.0);
    assert!(
        (m[14] - -(2.0 * 7.0 * 900.0) / 893.0).abs() < 1e-4,
        "m[14]={}",
        m[14]
    );
    assert!(m[5] > g[5], "fov 修正因子：{} vs {}", m[5], g[5]);
}

/// near=文件域（2026-11-25 勘误·E-0297 运行期注记三+E-0295 事实⑱⑳）：
/// CAMS 文件三 float={fov, far, near}（`_exp`={1.04656, 70000, 331}、
/// 主档 {0.5403, 35000, 500}——解析器 `cam_fields_probe` 实读）；运行期
/// `CCamera` 全字段转储：近裁剪轨 #3 域 +0xcc=**331.0**（文件域）、
/// +0x8c=100.0=轨 id1 ctor 缺省（非近裁剪域——E-0297 运行期注记二
/// 「near=100」定谳=误读）。`SceneCamera::from_first` near=文件域零换算
/// （旧 `CAMERA_NEAR_RUNTIME_100` 退役）；`animated_from` 经 from_first
/// 同源。
#[test]
fn camera_near_file_domain_e0297() {
    let cam = war3::model::Camera {
        name: "probe".into(),
        position: [4204.58, 506.313, 414.757],
        fov: 1.04656,
        far_clip: 70000.0,
        near_clip: 331.0,
        target: [-1802.13, 349.022, 940.456],
        translation: None,
        target_translation: None,
        roll: None,
        visibility: None,
    };
    let s = SceneCamera::from_first(&cam);
    assert_eq!(s.near, 331.0, "near=文件域 +0x64 零换算（非 100）");
    assert_eq!(s.far, 70000.0, "far=文件域 +0x60 零换算直传");
    assert_eq!(s.fov, 1.04656);
    // 运行期记录对合三要素（eye/target 逐位）。
    assert_eq!(s.eye, [4204.58, 506.313, 414.757]);
    assert_eq!(s.at, [-1802.13, 349.022, 940.456]);
    // animated_from（无键轨）与 from_first 同源。
    let (a, face) = SceneCamera::animated_from(&cam, 110_000.0);
    assert_eq!((a.near, a.far, a.fov), (331.0, 70000.0, 1.04656));
    assert!(!face.translation_sampled);
    // 文件域非正=不可用值 → ctor 缺省钉值兜底（工程守卫，语料零触）。
    let bad = war3::model::Camera {
        near_clip: 0.0,
        far_clip: -1.0,
        ..cam.clone()
    };
    let s = SceneCamera::from_first(&bad);
    assert_eq!(s.near, war3::render::model3d::CAMS_CTOR_F32_0X64);
    assert_eq!(s.far, 35000.0);
}

/// NDC z 域适配（2026-11-25 勘误）：原版 z 行为 GL 域式（z/w∈[−1,+1]），
/// wgpu 裁剪体 z/w∈[0,1]——`ndc_z_unit_range` 使视深 n→0、f→1、中点单调；
/// 未适配形的等效近裁剪=2fn/(n+f)（n=331,f=70000→659.0）。
#[test]
fn ndc_z_unit_range_near_far_anchors() {
    let (n, f) = (331.0f32, 70000.0f32);
    let m = perspective_e0295(1.04656, 800.0 / 600.0, n, f);
    // 未适配：视深 n → z/w=−1、f → +1（GL 域）。
    let zw = |m: &[f32; 16], z: f32| (m[10] * z + m[14]) / (m[11] * z);
    assert!(
        (zw(&m, n) + 1.0).abs() < 1e-4,
        "未适配 near z/w={}",
        zw(&m, n)
    );
    assert!(
        (zw(&m, f) - 1.0).abs() < 1e-4,
        "未适配 far z/w={}",
        zw(&m, f)
    );
    // 未适配形在 wgpu [0,1] 裁剪体下的等效近平面。
    let eff = 2.0 * f * n / (n + f);
    assert!((eff - 659.0).abs() < 0.5, "等效近裁剪={eff}");
    assert!((zw(&m, eff)).abs() < 1e-4);
    // 适配后：n→0、f→1、半程严格介于其间。
    let a = ndc_z_unit_range(&m);
    assert!(zw(&a, n).abs() < 1e-5, "适配 near z/w={}", zw(&a, n));
    assert!((zw(&a, f) - 1.0).abs() < 1e-5, "适配 far z/w={}", zw(&a, f));
    let mid = zw(&a, 0.5 * (n + f));
    assert!(mid > 0.0 && mid < 1.0, "mid={mid}");
    // 适配前被裁掉的视段（n..eff）适配后落在可见域内。
    let z_in_slab = 0.5 * (n + eff);
    assert!(zw(&a, z_in_slab) > 0.0 && zw(&a, z_in_slab) < 1.0);
    assert!(zw(&m, z_in_slab) < 0.0);
    // x/y/w 行不动（仅行 2 变）。
    for i in 0..16 {
        if i % 4 != 2 {
            assert_eq!(a[i], m[i], "index {i}");
        }
    }
    assert_eq!(a[15], m[15]);
}

/// E-0295 增补注记五·事实⑭⑮（w51 取证窗；job e0295o，raw
/// out-20261123012227-e0295o-viewbasis-gb2j.json 704dce68…）：原版
/// `FUN_6f190210`（相机支渲染装配）实参——at=rec[+0x64/+0x68/+0x6c]、
/// eye=rec[+0x3c/+0x40/+0x44]、up=正弦对 sin/cos(fov/2)=[+0x144]/[+0x140]
/// ×记录域 [+0xf0]/[+0xf4]/[+0x168]/[+0x16c]（**未决④：源域值未证**——
/// +0x168/+0x16c 越 0x164 记录界；缺省 (0,0,0,1) 型 ⇒ v∥ẑ，与运行期
/// 「记录基=identity」观察〔E-0297 增补二〕相容）；`FUN_6f0d2ad0`=
/// 通用 lookAt 基构造器（D3D LH 形）：f=norm(at−eye)、s=norm(cross(f,up))、
/// u=norm(cross(s,f))，行主 3×4 行=(s,u,f)，平移=尾调 `FUN_6f1ab2d0`
/// 写 −(s,u,f)·eye。**契约结论：与我方 [`look_at_d3d_z_up`] 逐元素等价
/// （up∥ẑ 前提）——view 基非根因，本刀不改基**。验收输入=运行期记录
/// 实值（E-0297 运行期事实⑤ eye/at 逐位对合）。
#[test]
fn view_basis_FUN_6f0d2ad0_contract_e0295w51() {
    let eye = [4204.58f32, 506.313, 414.757];
    let at = [-1802.13f32, 349.022, 940.456];
    let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let norm = |v: [f32; 3]| {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        [v[0] / l, v[1] / l, v[2] / l]
    };
    let cross = |a: [f32; 3], b: [f32; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    // 契约公式逐句转录（FUN_6f0d2ad0；up=ẑ=未决④缺省假设承载）。
    let up = [0.0f32, 0.0, 1.0];
    let f = norm(sub(at, eye));
    let s = norm(cross(f, up));
    let u = norm(cross(s, f));
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    // 行主 3×4 行=(s,u,f)+平移 −(s,u,f)·eye → 列主 16 float 手排。
    let mut exp = [0f32; 16];
    for (r, row) in [s, u, f].iter().enumerate() {
        for c in 0..3 {
            exp[c * 4 + r] = row[c];
        }
    }
    exp[12] = -dot(s, eye);
    exp[13] = -dot(u, eye);
    exp[14] = -dot(f, eye);
    exp[15] = 1.0;
    let got = look_at_d3d_z_up(eye, at);
    for i in 0..16 {
        assert!(
            (got[i] - exp[i]).abs() < 1e-4,
            "index {i}: got={} exp={}",
            got[i],
            exp[i]
        );
    }
    // LH 定谳自检（事实⑮）：cross(s,u)=−f（左手系，f=+z 前向）。
    let su = cross(s, u);
    for i in 0..3 {
        assert!((su[i] + f[i]).abs() < 1e-4, "cross(s,u)=−f（LH）分量 {i}");
    }
}

/// E-0295 增补注记五·勘误候选（w51；asm 字节公式直证——`FUN_6f190210`
/// 投影段 `aspect=([rect+0xc]−[rect+4])/([rect+8]−[rect])`=X 界/Y 界=
/// **宽/高**〔⑤轴序 (c1,c3)=X 对/(c0,c2)=Y 对；800×600⇒4/3〕）：原⑥
/// 注文「aspect=高/宽」作废；对角 fov 语义（E-0297⑤：m[5]=1/tan((fov·0.5)/
/// √(aspect²+1))、m[0]=m[5]/aspect）仅在 w/h 读法下自洽（vHalf<diagHalf
/// 恒成立）。域值验收（fov=1.047 运行期记录值）：**vFOV=36.0°/hFOV=46.8°
/// （原版域）**；旧读法 h/w=0.75 ⇒ ~48°/~37°=vFOV/hFOV 双倒置（台账
/// 第 37/38 轮口径 48.2°/37°）。
#[test]
fn bg_camera_aspect_axis_e0295w51() {
    let fov = 1.047f64;
    let aspect = 4.0f64 / 3.0;
    let t = (fov * 0.5 / (aspect * aspect + 1.0).sqrt()).tan();
    let v_fov = 2.0 * t.atan().to_degrees();
    let h_fov = 2.0 * (t * aspect).atan().to_degrees();
    assert!((v_fov - 36.0).abs() < 0.1, "vFOV={}°（原版域 36.0）", v_fov);
    assert!((h_fov - 46.8).abs() < 0.1, "hFOV={}°（原版域 46.8）", h_fov);
    // 接线面：bg_camera_mvp_e0295 传 w/h=800/600（w46 的 600/800 退役）。
    let cam = SceneCamera {
        eye: [4204.58, 506.313, 414.757],
        at: [-1802.13, 349.022, 940.456],
        fov: 1.04656,
        near: 100.0,
        far: 70000.0,
    };
    let mvp = bg_camera_mvp_e0295(&cam, 800.0 / 600.0);
    let exp = ndc_z_unit_range(&mat_mul(
        &perspective_e0295(cam.fov, 800.0 / 600.0, cam.near, cam.far),
        &look_at_d3d_z_up(cam.eye, cam.at),
    ));
    assert_eq!(mvp, exp, "单一源=透视（w/h 域）×D3D 前向基×z 域适配");
    let old = ndc_z_unit_range(&mat_mul(
        &perspective_e0295(cam.fov, 600.0 / 800.0, cam.near, cam.far),
        &look_at_d3d_z_up(cam.eye, cam.at),
    ));
    assert_ne!(mvp, old, "轴序勘误防回退锚（h/w 读法退役）");
    // 投影因子直证（E-0297⑤ asm 域）：m[5]=1/t、m[0]=m[5]/aspect。
    let m = perspective_e0295(1.047, 800.0 / 600.0, 100.0, 70000.0);
    let t32 = (1.047f32 * 0.5 / ((800.0f32 / 600.0) * (800.0f32 / 600.0) + 1.0).sqrt()).tan();
    assert!((m[5] - 1.0 / t32).abs() < 1e-4, "m[5]={}", m[5]);
    assert!(
        (m[0] - m[5] / (800.0 / 600.0)).abs() < 1e-4,
        "m[0]={}",
        m[0]
    );
}
