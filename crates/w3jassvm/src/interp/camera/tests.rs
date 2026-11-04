//! 相机域测试：Convert memo 同柄 / setup 字段与目标写读 / 当前目标点真读回 /
//! 假设档零值面

use crate::Interp;

const NATIVES: &str = "
constant native ConvertCameraField takes integer i returns camerafield
native CreateCameraSetup takes nothing returns camerasetup
native CameraSetupSetField takes camerasetup whichSetup, camerafield whichField, real value, real duration returns nothing
native CameraSetupSetDestPosition takes camerasetup whichSetup, real x, real y, real duration returns nothing
native SetCameraPosition takes real x, real y returns nothing
native PanCameraToTimed takes real x, real y, real duration returns nothing
native GetCameraTargetPositionX takes nothing returns real
native GetCameraTargetPositionY takes nothing returns real
native GetCameraEyePositionX takes nothing returns real
native GetCameraField takes camerafield whichField returns real
";

fn load(src: &str) -> Interp<'static> {
    let prog = w3jass::parse(&format!("{NATIVES}\n{src}")).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    it.call("main").expect("main");
    it
}

#[test]
fn camera_target_and_setup_fields() {
    let mut it = load(
        "
globals
    camerasetup cam
    camerafield DIST = ConvertCameraField(0)
    integer memo_same
    real tx
    real ty
    real eye
endglobals
function main takes nothing returns nothing
endfunction
function probe takes nothing returns nothing
    set memo_same = 1
    set cam = CreateCameraSetup()
    call CameraSetupSetField(cam, DIST, 1650.0, 0.0)
    call CameraSetupSetDestPosition(cam, 512.0, 768.0, 0.0)
    call SetCameraPosition(100.0, 200.0)
    set tx = GetCameraTargetPositionX()
    set ty = GetCameraTargetPositionY()
    call PanCameraToTimed(-256.0, 128.0, 0.5)
    set eye = GetCameraEyePositionX()
endfunction",
    );
    it.call("probe").expect("probe");
    // 记账态直断：setup 字段与目标
    let cam = it.camera.setups.first().expect("setup 已建档");
    assert_eq!(
        cam.fields.get(&0),
        Some(&1650.0),
        "CameraSetupSetField 记账"
    );
    assert_eq!(cam.dest, (512.0, 768.0), "CameraSetupSetDestPosition 记账");
    // target 真读回：SetCameraPosition 先写、Get 读回；随后 Pan 覆写
    let tx = matches!(it.global("tx"), Some(crate::Value::Real(v)) if (*v - 100.0).abs() < 1e-4);
    let ty = matches!(it.global("ty"), Some(crate::Value::Real(v)) if (*v - 200.0).abs() < 1e-4);
    assert!(tx && ty, "SetCameraPosition 后目标点应真读回");
    assert_eq!(
        it.camera.target,
        (-256.0, 128.0),
        "PanCameraToTimed 覆写目标点"
    );
    // 假设档：eye 无写入面记 0
    let eye = matches!(it.global("eye"), Some(crate::Value::Real(v)) if *v == 0.0);
    assert!(eye, "GetCameraEyePosition 假设档 0");
}

#[test]
fn convert_camera_field_memo_same_handle() {
    let mut it = load(
        "
globals
    camerafield A = ConvertCameraField(3)
    camerafield B = ConvertCameraField(3)
    boolean same
endglobals
function main takes nothing returns nothing
endfunction
function probe takes nothing returns nothing
    set same = (A == B)
endfunction",
    );
    it.call("probe").expect("probe");
    assert!(
        matches!(it.global("same"), Some(crate::Value::Bool(true))),
        "同码同柄（== 惯用法）"
    );
}
