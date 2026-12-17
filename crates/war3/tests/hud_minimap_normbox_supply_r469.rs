//! 小地图 NormBox/m72c 真供给层套件（DOTA-NORMBOX-W R469 消费；E-0333 增补
//! MINIMAP-NORMBOX-EV2 §A1/A2/A4；2026-12-17；零 REA job）。
//!
//! 权威面＝§A2 站钉 hex（锚偏移位型为证据本体）＋§A2 静态参考矩形（推演值
//! 标注：800×600 基准 (9.375, 148.75, 6.875, 145.0) px）＋§A4 diag 组合契约
//! （「单位域矩阵＝局部域矩阵×diag(rect_w, rect_h)」）。期望值全为锚位型×
//! 定标与恒等/偏移矩阵的代数直算——不取自实现输出以外的演绎；供给路径与引
//! 擎局部域直入路径的同值性按精确二进制夹具位型钉、一般夹具容差钉（单位域
//! 组合系乘序重排＝A4 产品级代数等价，非位型恒等）。

#![allow(dead_code)]

use war3::fdf::layout::UiScale;
use war3::game_hud::minimap::click_route::{click_world, minimap_pan_target};
use war3::game_hud::minimap::dispatch::{norm_u, norm_v};
use war3::game_hud::minimap::normbox_supply::{
    norm_box_from_scale, pan_target_supplied, pan_target_supplied_os, rect_size, supply,
    unit_domain_matrix, ANCHOR_BL_X_BITS, ANCHOR_BL_Y_BITS, ANCHOR_DECL_SITE_BL,
    ANCHOR_DECL_SITE_TR, ANCHOR_INVALIDATE, ANCHOR_REL_SLOT, ANCHOR_SLOT_BOTTOMLEFT,
    ANCHOR_SLOT_TOPRIGHT, ANCHOR_TR_X_BITS, ANCHOR_TR_Y_BITS, CONTAINER_FILL_SITE_FN,
    CONTAINER_OFF,
};
use war3::game_hud::minimap::{mat_mul, Mat3};
use war3::game_input::mouse_event::scale_os_to_ui;

/// 恒等＋偏移局部阵（列主序：m[0]=m[4]=1、m[6]=10、m[7]=20）——wx=u+10、
/// wy=v+20（hud_minimap_click_r351 同款代数参照）。
fn offset_matrix() -> Mat3 {
    [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 10.0, 20.0, 0.0]
}

#[test]
fn t01_anchor_bits_match_archived_hex() {
    // §A2 站钉位型逐字（hex 为证据本体）。
    assert_eq!(ANCHOR_BL_X_BITS, 0x3c19_999a, "T01a BL.x=0.009375f");
    assert_eq!(ANCHOR_BL_Y_BITS, 0x3be1_47ae, "T01b BL.y=0.006875f");
    assert_eq!(ANCHOR_TR_X_BITS, 0x3e18_51ec, "T01c TR.x=0.14875f");
    assert_eq!(ANCHOR_TR_Y_BITS, 0x3e14_7ae1, "T01d TR.y=0.145f");
    // 声明面：own 槽 6/2、rel to=6、inv=1、站钉区间、容器槽与 fill 站。
    assert_eq!(ANCHOR_SLOT_BOTTOMLEFT, 6, "T01e own=6");
    assert_eq!(ANCHOR_SLOT_TOPRIGHT, 2, "T01f own=2");
    assert_eq!(ANCHOR_REL_SLOT, 6, "T01g to=6");
    assert_eq!(ANCHOR_INVALIDATE, 1, "T01h inv=1");
    assert_eq!(
        ANCHOR_DECL_SITE_BL,
        (0x6f34_aa44, 0x6f34_aa63),
        "T01i BL 站钉"
    );
    assert_eq!(
        ANCHOR_DECL_SITE_TR,
        (0x6f34_aa68, 0x6f34_aaa0),
        "T01j TR 站钉"
    );
    assert_eq!(CONTAINER_OFF, 0x41c, "T01k 容器槽");
    assert_eq!(CONTAINER_FILL_SITE_FN, 0x6f0b_d750, "T01l fill CGameUI 站");
    // 位型→值→位型回转（换算规则自证）。
    let a = war3::game_hud::minimap::normbox_supply::MinimapAnchors::from_bits();
    assert_eq!(
        a.bottom_left.0.to_bits(),
        ANCHOR_BL_X_BITS,
        "T01m BL.x 回转"
    );
    assert_eq!(
        a.bottom_left.1.to_bits(),
        ANCHOR_BL_Y_BITS,
        "T01n BL.y 回转"
    );
    assert_eq!(a.top_right.0.to_bits(), ANCHOR_TR_X_BITS, "T01o TR.x 回转");
    assert_eq!(a.top_right.1.to_bits(), ANCHOR_TR_Y_BITS, "T01p TR.y 回转");
    // 解算几何序：TR 偏移 > BL 偏移（右/上锚）。
    assert!(
        a.top_right.0 > a.bottom_left.0 && a.top_right.1 > a.bottom_left.1,
        "T01q 锚序 TR>BL"
    );
}

#[test]
fn t02_norm_box_solve_800x600_reference() {
    // §A2 静态参考矩形（推演值标注）：4:3 800×600 基准＝(9.375, 148.75,
    // 6.875, 145.0) px。UiScale 单源＝from_size(800,600)⇒(1000,1000)。
    let scale = UiScale::from_size(800.0, 600.0);
    assert!(
        (scale.x - 1000.0).abs() <= 1e-3 && (scale.y - 1000.0).abs() <= 1e-3,
        "T02a 分轴定标 1000/1000（实际 {:?}）",
        (scale.x, scale.y)
    );
    let b = norm_box_from_scale(scale);
    assert!(
        (b.x0 - 9.375).abs() <= 1e-3,
        "T02b x0=9.375（实际 {}）",
        b.x0
    );
    assert!(
        (b.x1 - 148.75).abs() <= 1e-3,
        "T02c x1=148.75（实际 {}）",
        b.x1
    );
    assert!(
        (b.y0 - 6.875).abs() <= 1e-3,
        "T02d y0=6.875（实际 {}）",
        b.y0
    );
    assert!(
        (b.y1 - 145.0).abs() <= 1e-3,
        "T02e y1=145.0（实际 {}）",
        b.y1
    );
    // 宽屏 1280×720：定标 (1600,1200) ⇒ x1=0.14875·1600=238、y1=0.145·1200=174
    // （锚偏移×定标代数直算）。
    let s2 = UiScale::from_size(1280.0, 720.0);
    let b2 = norm_box_from_scale(s2);
    assert!(
        (b2.x1 - 238.0).abs() <= 1e-2 && (b2.y1 - 174.0).abs() <= 1e-2,
        "T02f 宽屏解算（实际 {:?}）",
        (b2.x1, b2.y1)
    );
    // §A4 diag rect 语义：rect 取自同一箱。
    let (rw, rh) = rect_size(&b);
    assert!(
        (rw - (148.75 - 9.375)).abs() <= 1e-3 && (rh - (145.0 - 6.875)).abs() <= 1e-3,
        "T02g rect=139.375×138.125（实际 {:?}）",
        (rw, rh)
    );
}

#[test]
fn t03_unit_domain_matrix_column_scale() {
    // §A4：单位域矩阵＝局部域矩阵×diag(rect_w, rect_h)——列 0/1 乘、常数列
    // [6..9] 不动。恒等局部阵＋rect(200,100) ⇒ 位钉。
    let m = offset_matrix();
    let mu = unit_domain_matrix(&m, 200.0, 100.0);
    assert_eq!(mu[0].to_bits(), 200.0f32.to_bits(), "T03a m0=200");
    assert_eq!(mu[1].to_bits(), 0.0f32.to_bits(), "T03b m1=0");
    assert_eq!(mu[2].to_bits(), 0.0f32.to_bits(), "T03c m2=0");
    assert_eq!(mu[3].to_bits(), 0.0f32.to_bits(), "T03d m3=0");
    assert_eq!(mu[4].to_bits(), 100.0f32.to_bits(), "T03e m4=100");
    assert_eq!(mu[5].to_bits(), 0.0f32.to_bits(), "T03f m5=0");
    assert_eq!(mu[6].to_bits(), 10.0f32.to_bits(), "T03g m6 不动");
    assert_eq!(mu[7].to_bits(), 20.0f32.to_bits(), "T03h m7 不动");
    assert_eq!(mu[8].to_bits(), 0.0f32.to_bits(), "T03i m8 不动");
    // 代数恒等自证：与 mat_mul(m, diag(w,h,1)) 逐位相等（A4「×diag」读法＝
    // 列缩放）。
    let diag: Mat3 = [200.0, 0.0, 0.0, 0.0, 100.0, 0.0, 0.0, 0.0, 1.0];
    let via_mul = mat_mul(&m, &diag);
    for (i, (a, b)) in mu.iter().zip(via_mul.iter()).enumerate() {
        assert_eq!(a.to_bits(), b.to_bits(), "T03j 恒等 diag 位型 idx={}", i);
    }
}

#[test]
fn t04_supply_self_consistent_domain() {
    // 真供给：箱与单位域矩阵同源自洽——rect 取自同一解算箱。
    let m = offset_matrix();
    let s = supply(800.0, 600.0, &m).expect("T04a 正常宿主必有供给");
    let (rw, rh) = rect_size(&s.box_);
    assert_eq!(
        s.m_unit[0].to_bits(),
        (m[0] * rw).to_bits(),
        "T04b 列0=rect_w"
    );
    assert_eq!(
        s.m_unit[4].to_bits(),
        (m[4] * rh).to_bits(),
        "T04c 列1=rect_h"
    );
    assert_eq!(s.m_unit[6].to_bits(), m[6].to_bits(), "T04d 常数列不动");
    assert_eq!(s.m_unit[7].to_bits(), m[7].to_bits(), "T04e 常数列不动");
}

#[test]
fn t05_pan_target_centre_algebra() {
    // 箱中心 (x,y)=((x0+x1)/2,(y0+y1)/2) ⇒ (u,v)=(0.5,0.5)；恒等局部阵供给 ⇒
    // wx=0.5·rect_w+10、wy=0.5·rect_h+20（代数直算，位型可钉）。
    let m = offset_matrix();
    let s = supply(800.0, 600.0, &m).expect("T05a 供给在场");
    let cx = (s.box_.x0 + s.box_.x1) * 0.5;
    let cy = (s.box_.y0 + s.box_.y1) * 0.5;
    let u = norm_u(cx, &s.box_);
    let v = norm_v(cy, &s.box_);
    assert_eq!(u.to_bits(), 0.5f32.to_bits(), "T05b u=0.5");
    assert_eq!(v.to_bits(), 0.5f32.to_bits(), "T05c v=0.5");
    let t = pan_target_supplied(cx, cy, &s).expect("T05d 目标在场");
    let rw = rect_size(&s.box_).0;
    let rh = rect_size(&s.box_).1;
    let ewx = 0.5 * rw + 10.0;
    let ewy = 0.5 * rh + 20.0;
    assert_eq!(
        t[0].to_bits(),
        ewx.to_bits(),
        "T05e wx 位型（实际 {}）",
        t[0]
    );
    assert_eq!(
        t[1].to_bits(),
        ewy.to_bits(),
        "T05f wy 位型（实际 {}）",
        t[1]
    );
    // 与显式输入路径（既有 minimap_pan_target）同值（数学面单源复用回归）。
    let t2 = minimap_pan_target(cx, cy, &s.box_, &s.m_unit).expect("T05g 显式路径在场");
    assert_eq!(t, t2, "T05h 供给路径＝显式路径");
}

#[test]
fn t06_supply_matches_engine_local_path() {
    // §A4 同值性：供给路径（先归一→单位域矩阵）与引擎局部域直入路径
    // （u_l=u·rect_w、v_l=v·rect_h→m_local）同值。精确二进制夹具（恒等局部
    // 阵＋中心点：所有中间积均精确）⇒ 位型相等；一般夹具（乱值矩阵）⇒ 乘序
    // 重排容差 ≤1e-4 相对差。
    let m = offset_matrix();
    let s = supply(800.0, 600.0, &m).expect("T06a 供给在场");
    let (rw, rh) = rect_size(&s.box_);
    // 精确二进制点：箱左下角+半格（u=0.25, v=0.25 均精确二进制）。
    let x = s.box_.x0 + rw * 0.25;
    let y = s.box_.y0 + rh * 0.25;
    let u = norm_u(x, &s.box_);
    let v = norm_v(y, &s.box_);
    assert_eq!(u.to_bits(), 0.25f32.to_bits(), "T06b u=0.25 精确");
    assert_eq!(v.to_bits(), 0.25f32.to_bits(), "T06c v=0.25 精确");
    let supplied = pan_target_supplied(x, y, &s).expect("T06d 供给路径在场");
    let local = click_world(u * rw, v * rh, &m);
    assert_eq!(
        supplied, local,
        "T06e 精确夹具位型相等（实际 {:?} vs {:?})",
        supplied, local
    );
    // 一般夹具：非精确值 ⇒ 乘序重排容差。
    let m2: Mat3 = [3.0, 1.5, 0.0, 2.25, 4.0, 0.0, -7.5, 11.0, 0.0];
    let s2 = supply(800.0, 600.0, &m2).expect("T06f 供给在场");
    let x2 = s2.box_.x0 + rect_size(&s2.box_).0 * 0.618;
    let y2 = s2.box_.y0 + rect_size(&s2.box_).1 * 0.333;
    let sup2 = pan_target_supplied(x2, y2, &s2).expect("T06g 供给路径在场");
    let u2 = norm_u(x2, &s2.box_);
    let v2 = norm_v(y2, &s2.box_);
    let (rw2, rh2) = rect_size(&s2.box_);
    let loc2 = click_world(u2 * rw2, v2 * rh2, &m2);
    for (a, b) in sup2.iter().zip(loc2.iter()) {
        let d = (a - b).abs();
        let scale = a.abs().max(b.abs()).max(1.0);
        assert!(d / scale <= 1e-4, "T06h 一般夹具同值域（{} vs {}）", a, b);
    }
}

#[test]
fn t07_os_arm_composition() {
    // §A4 OS 域臂＝先 ×(0.8,0.6)（scale_os_to_ui 单源）再同路——组合面位型
    // 等于手工先换算路径。
    let m = offset_matrix();
    let s = supply(800.0, 600.0, &m).expect("T07a 供给在场");
    let (ux, uy) = scale_os_to_ui(400.0, 300.0);
    let manual = pan_target_supplied(ux, uy, &s).expect("T07b 手工路径在场");
    let via = pan_target_supplied_os(400.0, 300.0, 800.0, 600.0, &m).expect("T07c OS 臂在场");
    assert_eq!(
        manual, via,
        "T07d OS 臂＝先换算再同路（实际 {:?} vs {:?})",
        manual, via
    );
    // 换算常数复用自证：scale_os_to_ui(1,1)＝(0.8f, 0.6f) 位型（E-0313 常数钉
    // 已有套件对拍，此处只钉复用一致）。
    let (sx, sy) = scale_os_to_ui(1.0, 1.0);
    assert_eq!(
        sx.to_bits(),
        f32::from_bits(0x3f4c_cccd).to_bits(),
        "T07e ×0.8"
    );
    assert_eq!(
        sy.to_bits(),
        f32::from_bits(0x3f19_999a).to_bits(),
        "T07f ×0.6"
    );
}

#[test]
fn t08_degenerate_and_host_gate_outcome_alignment() {
    // 退化箱（宽/高 ==0.0）⇒ None＝宿主门链宽门 outcome（dispatch::host_gate
    // ==0 ⇒ 拒）。真锚解算永不退化（TR>BL 锚序）⇒ 正宿主必有供给；此处以
    // 极小宿主仍非退化自证，退化守卫面由 norm 直接验证（0 除＝inf 形）。
    let m = offset_matrix();
    let s = supply(2.0, 2.0, &m).expect("T08a 极小宿主仍非退化");
    assert!(
        s.box_.x1 > s.box_.x0 && s.box_.y1 > s.box_.y0,
        "T08b 箱正形"
    );
    // UiScale::from_size 钳 max(1.0)：host=0 ⇒ 定标 (1/0.8, 1/0.6)（单源既
    // 有语义，复用回归）。
    let sc = UiScale::from_size(0.0, 0.0);
    assert!(sc.x > 0.0 && sc.y > 0.0, "T08c from_size 钳正");
}
