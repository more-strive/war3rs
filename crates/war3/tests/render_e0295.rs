//! E-0295 消费锚（w31 刀）：①层插入缺省宿主矩形 `DAT_6f964260`={0,0,1,1}
//! 字节锚（角层带正交域）；②`FUN_6f0d31d0` 透视构造器公式转录
//! （fov 修正式+D3D z 域，未接线=+0x114 fov 域单位=E-0295 未决③）。
//! 期望值全部手算（坑则：断言期望先手算）。

use war3::render::{ortho_e0233, perspective, perspective_e0295, LAYER_DEFAULT_HOST_RECT_E0295};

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
