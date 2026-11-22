//! E-0295 消费锚（w31 刀）：①层插入缺省宿主矩形 `DAT_6f964260`={0,0,1,1}
//! 字节锚（角层带正交域）；②`FUN_6f0d31d0` 透视构造器公式转录
//! （fov 修正式+D3D z 域；**w46 已接线**——fov 单位域闭 E-0297⑱ ⇒
//! `bg_camera_mvp_e0295`/`set_camera` 菜单背景相机支消费）。
//! 期望值全部手算（坑则：断言期望先手算）。

use war3::render::{
    bg_camera_mvp_e0295, look_at_d3d_z_up, look_at_z_up, mat_mul, ortho_e0233, perspective,
    perspective_e0295, SceneCamera, LAYER_DEFAULT_HOST_RECT_E0295,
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

/// 事实⑥：FUN_6f0d31d0 公式锚——手算期望（p1=1.0 rad、p2=h/w=0.75、n=1、f=500）：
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

/// w46 消费刀接线锚：`bg_camera_mvp_e0295`（`set_camera` 单一源）＝
/// [`perspective_e0295`]（fov 修正式+D3D z 域）×[`look_at_z_up`]——
/// ①与 GL 式泛型复合可分辨（m[11] 符号+m[5] 修正因子）；②h_over_w=
/// 600/800（帧 rect 高/宽，E-0295⑥ 实参序 p2——非 w/h）；③CAMS 三参
/// （fov/near/far）直传零换算（E-0297⑮⑱）。
#[test]
fn bg_camera_mvp_wiring_e0295() {
    let cam = SceneCamera {
        eye: [10.0, -20.0, 30.0],
        at: [0.0, 0.0, 5.0],
        fov: 0.54,
        near: 7.0,
        far: 900.0,
    };
    let mvp = bg_camera_mvp_e0295(&cam);
    let exp = mat_mul(
        &perspective_e0295(cam.fov, 600.0 / 800.0, cam.near, cam.far),
        &look_at_d3d_z_up(cam.eye, cam.at),
    );
    assert_eq!(mvp, exp, "单一源=透视×D3D 前向相机基复合");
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
    let m = perspective_e0295(cam.fov, 600.0 / 800.0, cam.near, cam.far);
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

/// near=100 运行期锚（2026-11-22 E-0297 增补·运行期观察）：CAMS 文件三
/// float={fov, far, 第三值透传}（MainMenu3d/_exp: {1.04656, 70000, 331}、
/// 主档 {0.5403, 35000, 500}——解析器 `cam_fields_probe` 实读）；运行期
/// 相机记录实值 near=**100.0**/far=70000.0（引擎侧常量，文件域零源）——
/// `SceneCamera::from_first` near 占位（1.0）退役消费面。
#[test]
fn camera_near_runtime_anchor_100() {
    use war3::render::CAMERA_NEAR_RUNTIME_100;
    assert_eq!(CAMERA_NEAR_RUNTIME_100, 100.0);
    // 构造面：from_first 消费常量（占位 1.0 防回退）。
    let cam = war3::model::Camera {
        name: "probe".into(),
        position: [4204.58, 506.313, 414.757],
        fov: 1.04656,
        far_z_hint: 331.0,
        unknown_f32: 70000.0,
        target: [-1802.13, 349.022, 940.456],
        translation: None,
        target_translation: None,
        roll: None,
        visibility: None,
    };
    let s = SceneCamera::from_first(&cam);
    assert_eq!(s.near, 100.0, "near=运行期记录实值（引擎侧常量）");
    assert_eq!(s.far, 70000.0, "far=文件 +4 float 零换算直传");
    assert_eq!(s.fov, 1.04656);
    // 运行期记录对合三要素（eye/target 逐位）。
    assert_eq!(s.eye, [4204.58, 506.313, 414.757]);
    assert_eq!(s.at, [-1802.13, 349.022, 940.456]);
}
