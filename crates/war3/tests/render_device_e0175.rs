//! E-0175 五项闭合 + E-0106 §⑩ 消费检查：设备层 gamma ramp 应用+重应用四点。
//!
//! 期望值取自 docs/evidence/e0175.md（摘要 `evidence/summaries/e0175-gamma
//! -residual.txt` sha256 `b30862d9…`，42 断言双跑同哈希）、e0106.md §⑩/
//! 摘要 `e0106-gamma-chain.txt`（22b5d386）、e0056.md 事实①（存值器字节），
//! 不从实现输出倒推。活档字节锚全中为绿；模型测试不涉 War3.exe。

mod common;

use std::path::Path;
use war3::devchain::{self, gamma_convert, GAMMA_REAPPLY_SITES, GAMMA_SECOND_BODY};
use war3::pe::PeImage;
use war3::render::device::d3d_shape::{CGxDeviceD3d, D3dEvent};
use war3::render::device::gamma::{
    apply_gamma_model, device_active_reverse_query, gamma_thunk_apply, gray_ramp, perturbed_exp,
    ramp_level, wm_setfocus_reapply_allowed, GammaRand, GammaReapplySite, D3D_CAPS_GATE_SITE,
    D3D_DEV_LOAD_SITE, D3D_SETGAMMARAMP_SITE, GAMMA_EPSILON, GAMMA_EPSILON_VA, GL_HDC_PUSH_SITE,
    GL_SETGAMMARAMP_SITE, PERTURB_DIV_VA, RAMP_BASE_DIV_VA, RAMP_SCALE_VA, RAND_CALL_SITE,
    RAND_IAT_VA, RAND_MAX_DIV_VA, SETTER_CALL_SITE, SLIDER_VALUE_FIELD_OFF,
};
use war3::render::device::{CGxDevice, CGxDeviceOpenGL, GlCall};

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn load() -> Vec<u8> {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(
        hex(&common::sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与登记不符"
    );
    data
}

fn bytes_at<'a>(image: &'a PeImage<'a>, data: &'a [u8], va: u32, len: usize) -> &'a [u8] {
    let rva = image.va_to_rva(va).expect("VA 不在映射内");
    let off = image.rva_to_offset(rva).expect("RVA 无文件偏移") as usize;
    &data[off..off + len]
}

fn f32_bits(image: &PeImage<'_>, data: &[u8], va: u32) -> f32 {
    f32::from_bits(u32::from_le_bytes(
        bytes_at(image, data, va, 4).try_into().unwrap(),
    ))
}

/// 确定性 rand 注入（恒值）。
fn const_rand(v: i32) -> GammaRand {
    Box::new(move || v)
}

/// ① E-0175 E2：扰动指数模型与界（rand≥0 → δ∈[0,0.001)）。
#[test]
fn perturbation_model_and_bounds() {
    assert_eq!(perturbed_exp(0.7, 0), 0.7);
    assert_eq!(
        perturbed_exp(0.7, 32767),
        0.7 + 32767.0f32 / 32767.0 / 1000.0
    );
    let delta = perturbed_exp(0.7, 20000) - 0.7;
    assert!((0.0..0.001).contains(&delta));
    // ramp 模型：两端精确；灰度三通道同值；exp>0 时单调非降。
    assert_eq!(ramp_level(0, 0.7), 0);
    assert_eq!(ramp_level(255, 0.7), 65535);
    let ramp = gray_ramp(0.7);
    assert_eq!(ramp[0], ramp[1]);
    assert_eq!(ramp[1], ramp[2]);
    for i in 1..256 {
        assert!(ramp[0][i - 1] <= ramp[0][i], "exp>0 单调非降 @{i}");
    }
    // γ=1.0 恒等性**不设断言**：底数 i/255 在 f32 域先舍入（伪码 DIVSS
    // 255.0f→CVTPS2PD），多数级非精确恒等——转录忠实性高于数学理想，沿留。
}

/// ② gamma 真值链：状态机换算（30→0.7）→thunk 面→槽7 存储。
#[test]
fn gamma_truth_chain_via_thunk() {
    let mut dev = CGxDeviceOpenGL::new();
    dev.active = true;
    dev.rand_source = Some(const_rand(0)); // δ=0 → exp=0.7 精确
    gamma_thunk_apply(&mut dev, 30); // FUN_6f0e3310((100−30)/100.0, 0)
    assert_eq!(dev.gamma_cache, 0.7);
    // ramp 落点=SetDeviceGammaRamp（GL 落点面）。
    assert_eq!(dev.log.len(), 1);
    let GlCall::SetDeviceGammaRamp { ramp } = &dev.log[0] else {
        panic!("应为 SetDeviceGammaRamp 记录");
    };
    assert_eq!(ramp[0][255], 65535);
    assert_eq!(ramp[0][128], ramp_level(128, 0.7));
    // 边界：pref=0→1.0（恒等 ramp）；pref=100→0.0。
    let mut dev0 = CGxDeviceOpenGL::new();
    dev0.active = true;
    dev0.rand_source = Some(const_rand(0));
    gamma_thunk_apply(&mut dev0, 0);
    assert_eq!(dev0.gamma_cache, 1.0);
    assert_eq!(gamma_convert(100), 0.0);
}

/// ③ 双门语义（E-0175 E4/E-0022）：激活门（this+0x9c）与 epsilon 门+force。
#[test]
fn activation_and_epsilon_gates() {
    // 激活门：未激活→零副作用（不存值不落 ramp）。
    let mut dev = CGxDeviceOpenGL::new();
    dev.active = false;
    dev.rand_source = Some(const_rand(0));
    dev.gamma_apply(0.7, false);
    assert_eq!(dev.gamma_cache, 0.0);
    assert!(dev.log.is_empty());
    // epsilon 门：缓存未变且非 force→跳过（无存值副作用差异、无 ramp）。
    let mut dev = CGxDeviceOpenGL::new();
    dev.active = true;
    dev.gamma_cache = 0.7;
    dev.rand_source = Some(const_rand(0));
    dev.gamma_apply(0.7 + GAMMA_EPSILON / 2.0, false);
    assert_eq!(dev.log.len(), 0);
    // force=1 绕过 epsilon 门（BlizPlay TAB 语义）。
    dev.gamma_apply(0.7 + GAMMA_EPSILON / 2.0, true);
    assert_eq!(dev.log.len(), 1);
    // 缓存差异超门限→正常落 ramp。
    let mut dev2 = CGxDeviceOpenGL::new();
    dev2.active = true;
    dev2.gamma_cache = 0.3;
    dev2.rand_source = Some(const_rand(0));
    dev2.gamma_apply(0.7, false);
    assert_eq!(dev2.log.len(), 1);
    assert_eq!(dev2.gamma_cache, 0.7);
    // rand 未接线：门/存值照走、ramp 跳过（模型不冒充 rand 序列）。
    let mut dev3 = CGxDeviceOpenGL::new();
    dev3.active = true;
    dev3.gamma_cache = 0.3;
    dev3.gamma_apply(0.7, false);
    assert_eq!(dev3.gamma_cache, 0.7);
    assert!(dev3.log.is_empty());
    // 核心模型与后端接线同构（E-0175 E2「完全同构」面）。
    let mut cache = 0.3f32;
    let mut active = true;
    let mut landed = 0;
    apply_gamma_model(
        &mut active,
        &mut cache,
        Some(&mut const_rand(0)),
        |_| landed += 1,
        0.7,
        false,
    );
    assert_eq!((cache, landed), (0.7, 1));
}

/// ④ E-0175 E4：设备激活反查询（勘误「最小化查询」）+ WM_SETFOCUS 三守卫。
#[test]
fn active_reverse_query_and_setfocus_guards() {
    // FUN_6f0e51f0：return *(this+0x9c)==0——true=未激活。
    assert!(device_active_reverse_query(0));
    assert!(!device_active_reverse_query(1));
    assert_eq!(device_active_reverse_query(-1), false);
    // 三守卫：全局旗==0 && 激活 && 非最小化。
    assert!(wm_setfocus_reapply_allowed(false, true, false));
    assert!(!wm_setfocus_reapply_allowed(true, true, false));
    assert!(!wm_setfocus_reapply_allowed(false, false, false));
    assert!(!wm_setfocus_reapply_allowed(false, true, true));
}

/// ⑤ 重应用四点：VA 对齐+重应用面语义（getter→槽7）+BlizPlay 强制 1.0。
#[test]
fn reapply_sites_and_faces() {
    assert_eq!(
        GammaReapplySite::WndprocSetFocus.va(),
        GAMMA_REAPPLY_SITES[0]
    );
    assert_eq!(
        GammaReapplySite::ModeSwitchSuccess.va(),
        GAMMA_REAPPLY_SITES[1]
    );
    assert_eq!(GammaReapplySite::EightLights.va(), GAMMA_REAPPLY_SITES[2]);
    assert_eq!(GammaReapplySite::BlizPlayTab.va(), GAMMA_REAPPLY_SITES[3]);
    assert_eq!(
        GAMMA_REAPPLY_SITES,
        [0x6f0e_7e50, 0x6f0e_7670, 0x6f0e_f590, 0x6f0e_c940]
    );
    // 重应用面：缓存已同值+非 force→epsilon 门跳过（原版同构——重绑定后
    // 缓存变化才落 ramp）；force=1→落 ramp。
    let mut dev = CGxDeviceOpenGL::new();
    dev.active = true;
    dev.gamma_cache = 0.7;
    dev.rand_source = Some(const_rand(0));
    dev.gamma_reapply(false);
    assert_eq!(dev.log.len(), 0);
    dev.gamma_reapply(true);
    assert_eq!(dev.log.len(), 1);
    // BlizPlay TAB：强制 1.0+force=1（唯一已证 force=1 点）。
    let mut dev2 = CGxDeviceOpenGL::new();
    dev2.active = true;
    dev2.gamma_cache = 0.7;
    dev2.rand_source = Some(const_rand(0));
    dev2.blizplay_tab_gamma_reset();
    assert_eq!(dev2.gamma_cache, 1.0);
    assert_eq!(dev2.log.len(), 1);
}

/// ⑥ E-0175 E5：D3D 能力门（0x20000=D3DCAPS2_FULLSCREENGAMMA，运行期填写
/// 无游戏侧置位方）+落点面（this+0x584 vt+0x54 槽21）。
#[test]
fn d3d_capability_gate_and_landing() {
    // 能力位关（模型缺省=运行期 D3D 未采集）→双门全关零记录。
    let mut d3d = CGxDeviceD3d::new();
    d3d.rand_source = Some(const_rand(0));
    d3d.gamma_apply(0.7, false);
    assert!(d3d.log.is_empty());
    assert_eq!(d3d.gamma_cache, 0.0);
    // 能力位开但未激活→零记录（E-0175 E4：D3D 双体门含 51f0）。
    d3d.caps2_fullscreen_gamma = true;
    d3d.gamma_apply(0.7, false);
    assert!(d3d.log.is_empty());
    // 全门通过→SetGammaRamp 事件（落点形状=this+0x584×vt+0x54）。
    d3d.active = true;
    d3d.gamma_apply(0.7, false);
    assert_eq!(d3d.log.len(), 1);
    assert_eq!(d3d.gamma_cache, 0.7);
    assert!(matches!(d3d.log[0], D3dEvent::SetGammaRamp { .. }));
    // GL 版无能力门（E-0175 E5 双后端能力差异）：仅激活门——GL 后端
    // （CGxDeviceOpenGL）不含能力位字段，对照见 ③（激活即落，无能力门前置）。
    let _ = CGxDeviceOpenGL::new();
}

/// ⑦ 活档字节锚（E-0175 摘要指令流/常量位型直读）。
#[test]
fn live_byte_anchors() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    // 存值器调用站点 rel32 反算：0x6f0e77ba CALL → 0x6f0e50a0（GAMMA_SETTER）。
    let call = bytes_at(&image, &data, SETTER_CALL_SITE, 5);
    assert_eq!(call[0], 0xe8);
    let rel = i32::from_le_bytes(call[1..5].try_into().unwrap());
    assert_eq!(
        (SETTER_CALL_SITE as i64 + 5 + rel as i64) as u32,
        devchain::GAMMA_SETTER
    );
    // rand IAT 调用站点操作数：0x6f0e77cf FF 15 <IAT VA>。
    let rand_call = bytes_at(&image, &data, RAND_CALL_SITE, 6);
    assert_eq!((rand_call[0], rand_call[1]), (0xff, 0x15));
    let iat = u32::from_le_bytes(rand_call[2..6].try_into().unwrap());
    assert_eq!(iat, RAND_IAT_VA);
    // 常量位型：epsilon/32767.0f/1000.0f/65535.0f/255.0f。
    assert_eq!(f32_bits(&image, &data, GAMMA_EPSILON_VA), GAMMA_EPSILON);
    assert_eq!(GAMMA_EPSILON_VA, 0x6f95_a884);
    assert_eq!(f32_bits(&image, &data, RAND_MAX_DIV_VA), 32767.0);
    assert_eq!(RAND_MAX_DIV_VA, 0x6f95_d870);
    assert_eq!(f32_bits(&image, &data, PERTURB_DIV_VA), 1000.0);
    assert_eq!(PERTURB_DIV_VA, 0x6f95_668c);
    assert_eq!(f32_bits(&image, &data, RAMP_SCALE_VA), 65535.0);
    assert_eq!(RAMP_SCALE_VA, 0x6f95_d874);
    assert_eq!(f32_bits(&image, &data, RAMP_BASE_DIV_VA), 255.0);
    assert_eq!(RAMP_BASE_DIV_VA, 0x6f95_6ab0);
    // GL 落点：PUSH [EDI+0x57c]（FF B7 7C 05 00 00）→CALL [IAT]。
    let push = bytes_at(&image, &data, GL_HDC_PUSH_SITE, 6);
    assert_eq!(push, &[0xff, 0xb7, 0x7c, 0x05, 0x00, 0x00]);
    assert_eq!(GL_SETGAMMARAMP_SITE, 0x6f0e_7860);
    // D3D 落点：TEST [EDI+0x594],0x20000（F7 87 94 05 00 00 00 00 02 00；
    // modrm F7 87=disp32、disp=0x594、imm32=0x00020000）。
    let test = bytes_at(&image, &data, D3D_CAPS_GATE_SITE, 10);
    assert_eq!(
        test,
        &[0xf7, 0x87, 0x94, 0x05, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00]
    );
    // D3D 设备指针装载：MOV EAX,[EDI+0x584]（8B 87 84 05 00 00）→CALL [ECX+0x54]。
    let mov = bytes_at(&image, &data, D3D_DEV_LOAD_SITE, 6);
    assert_eq!(mov, &[0x8b, 0x87, 0x84, 0x05, 0x00, 0x00]);
    let call21 = bytes_at(&image, &data, D3D_SETGAMMARAMP_SITE, 3);
    assert_eq!(call21, &[0xff, 0x51, 0x54], "CALL [ECX+0x54]=vt+0x54 槽21");
    // 槽7 派生体身份（GL/D3D 对偶）。
    assert_eq!(devchain::GAMMA_APPLY_BODY, 0x6f0e_7750);
    assert_eq!(GAMMA_SECOND_BODY, 0x6f0e_c0d0);
    // 滑条帧值域偏移（E-0175 E1：arg2=ftol(滑条帧+0x1f4)）。
    assert_eq!(SLIDER_VALUE_FIELD_OFF, 0x1f4);
    assert_eq!(SETTER_CALL_SITE, 0x6f0e_77ba);
}
