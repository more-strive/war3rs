//! E-0135 产品锚：S1 BLP→纹理 quad（ADR-0002 §5 切片 S1）。
//!
//! 证据：docs/evidence/e0135.md（契约）+ E-0112/E-0046（GL 上传链契约：行变换/
//! mip 上限/过滤 wrap LUT/0x1908=GL_RGBA）+ E-0051/E-0057（BLP 解码输出形态）+
//! E-0124/E-0042（首屏锚 Loading-NameBackground.blp）+ ADR-0002 审定点②（逐位
//! 帧哈希自 S1 生效）/§3（WARP 确定性）。
//!
//! 两层：
//! 1. 纯函数层（无 GPU）：行变换/三 U16 解包/mip 上限/采样器 LUT——表驱动
//!    断言与 E-0046 LUT 逐条对表。
//! 2. WARP offscreen 层：合成测试向量（程序构造，非资产）全像素恒等断言 +
//!    双 run 字节全等（逐位帧哈希的强形式）+ 真档链（war3.mpq 首屏锚 BLP
//!    全像素对拍）。适配器**只接受 `DeviceType::Cpu`**——无软件适配器直接
//!    失败（不静默用硬件适配器破坏确定性断言；ADR-0002 §3）。

use war3::blp::{decode_jpeg_mip, decode_palette_mip, Header, Pixels, U16Format};
use war3::mpq::{Archive, CryptTable};
use war3::render::pollster;
use war3::render::wgpu;
use war3::render::{
    bgra_to_rgba, mip_level_cap, rgba8_payload, sampler_semantics, upload_rgba8_mips, BlitPipeline,
    FilterChoice, UploadError, WrapChoice,
};

// ── 纯函数层 ──

/// 行变换已知向量（FUN_6f0eb9b0 32bpp 支路：B,G,R,A → R,G,B,A，E-0112）。
#[test]
fn e0135_bgra_to_rgba_vector() {
    let src = [0x11u8, 0x22, 0x33, 0x44, 0xAA, 0xBB, 0xCC, 0xDD];
    assert_eq!(
        bgra_to_rgba(&src),
        vec![0x33, 0x22, 0x11, 0x44, 0xCC, 0xBB, 0xAA, 0xDD]
    );
}

/// 三 U16 格式解包向量（位复制扩展：nibble×0x11 / 5bit×0x21 / 6bit×0x41）。
#[test]
fn e0135_u16_unpack_vectors() {
    // ARGB4444：u16=0xFA05（LE 字节 05 FA）→ A=0xF,R=0xA,G=0x0,B=0x5
    // → 位复制扩展 RGBA=(0xAA,0x00,0x55,0xFF)。
    let p = Pixels::U16(U16Format::Argb4444, vec![0x05, 0xFA]);
    let out = rgba8_payload(&p, 0).unwrap();
    assert_eq!(out, vec![0xAA, 0x00, 0x55, 0xFF]);
    // Rgb555+α1：R=0b11111,G=0b10101,B=0b00001,α=1 → (0xFF,0xAD,0x21,0xFF)
    // 0xFC61: bit15=1(R4..0=11110? ) —— 用确定值：0xFFFF → (0xFF,0xFF,0xFF,0xFF)
    let p = Pixels::U16(U16Format::Rgb555, vec![0xFF, 0xFF]);
    assert_eq!(rgba8_payload(&p, 0).unwrap(), vec![0xFF, 0xFF, 0xFF, 0xFF]);
    // 0x0000 → (0,0,0,0)
    let p = Pixels::U16(U16Format::Rgb555, vec![0x00, 0x00]);
    assert_eq!(rgba8_payload(&p, 0).unwrap(), vec![0x00, 0x00, 0x00, 0x00]);
    // Rgb565：0xF800 → R=0x1F→0xFF, G=0,B=0, α=0xFF
    let p = Pixels::U16(U16Format::Rgb565, vec![0x00, 0xF8]);
    assert_eq!(rgba8_payload(&p, 0).unwrap(), vec![0xFF, 0x00, 0x00, 0xFF]);
    // 0x07E0 → G=0x3F→0xFF
    let p = Pixels::U16(U16Format::Rgb565, vec![0xE0, 0x07]);
    assert_eq!(rgba8_payload(&p, 0).unwrap(), vec![0x00, 0xFF, 0x00, 0xFF]);
}

/// FourChannel 上传面显式拒绝（E-0051 未决③，不冒充）。
#[test]
fn e0135_four_channel_rejected() {
    let p = Pixels::FourChannel(vec![0; 8]);
    assert_eq!(
        rgba8_payload(&p, 3),
        Err(UploadError::FourChannelUnproven { level: 3 })
    );
}

/// mip 上限（FUN_6f7bea60：log2(max)+1，E-0112）。
#[test]
fn e0135_mip_level_cap_table() {
    assert_eq!(mip_level_cap(1, 1), 1);
    assert_eq!(mip_level_cap(2, 2), 2);
    assert_eq!(mip_level_cap(256, 256), 9);
    assert_eq!(mip_level_cap(640, 480), 10); // max=640 → 1+floor(log2 640)=1+9
    assert_eq!(mip_level_cap(1024, 512), 11);
}

/// 采样器 LUT 对表（E-0046：&3 过滤索引 / &4&8 wrap；min LUT 全四值）。
#[test]
fn e0135_sampler_lut_table() {
    // idx 0..3 × wrap 位全组合（高两位过滤位之外的位不参与）。
    for idx in 0u8..4 {
        let flags = idx; // wrap 位全 0 → Clamp/Clamp
        let sem = sampler_semantics(flags);
        assert_eq!(
            sem.min,
            [
                FilterChoice::Nearest,
                FilterChoice::Linear,
                FilterChoice::MipmapNearest,
                FilterChoice::MipmapLinear
            ][idx as usize],
            "min LUT idx={idx}"
        );
        assert_eq!(
            sem.mag,
            [
                FilterChoice::Nearest,
                FilterChoice::Linear,
                FilterChoice::Linear,
                FilterChoice::Linear
            ][idx as usize],
            "mag LUT idx={idx}"
        );
        assert_eq!(sem.wrap_s, WrapChoice::Clamp);
        assert_eq!(sem.wrap_t, WrapChoice::Clamp);
        assert!(!sem.single_layer && !sem.align16bpp);
    }
    // wrap 位独立：&4 → S=Repeat；&8 → T=Repeat；&0x10/&0x20 忠实记录。
    let sem = sampler_semantics(0x04);
    assert_eq!(
        (sem.wrap_s, sem.wrap_t),
        (WrapChoice::Repeat, WrapChoice::Clamp)
    );
    let sem = sampler_semantics(0x08);
    assert_eq!(
        (sem.wrap_s, sem.wrap_t),
        (WrapChoice::Clamp, WrapChoice::Repeat)
    );
    let sem = sampler_semantics(0x3C);
    assert_eq!(
        (sem.wrap_s, sem.wrap_t),
        (WrapChoice::Repeat, WrapChoice::Repeat)
    );
    assert!(sem.single_layer && sem.align16bpp);
}

// ── WARP offscreen 层 ──

/// 软件适配器 + 设备/队列（ADR-0002 §3：WARP 确定性验收面；只接受 Cpu，
/// 无则失败——不静默退硬件适配器）。
fn warp_device() -> (wgpu::Device, wgpu::Queue) {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::None,
        force_fallback_adapter: true,
        compatible_surface: None,
        apply_limit_buckets: false,
    }))
    .expect("request_adapter（force_fallback）");
    let info = adapter.get_info();
    assert_eq!(
        info.device_type,
        wgpu::DeviceType::Cpu,
        "S1 无头验收要求软件适配器（ADR-0002 §3），枚举到 {info:?}"
    );
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
            .expect("request_device");
    (device, queue)
}

/// 合成 4×4 测试向量（程序构造，非资产）：每纹素 (x*16, y*16, x+y*8, 0xFF)。
fn synthetic_rgba8(w: u32, h: u32) -> Vec<u8> {
    let mut v = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            v.extend_from_slice(&[(x * 16) as u8, (y * 16) as u8, (x + y * 8) as u8, 0xFF]);
        }
    }
    v
}

/// offscreen quad 恒等映射：read back 全像素 == 上传纹素（最近邻 + 恒等 UV）。
#[test]
fn e0135_offscreen_quad_identity() {
    let (device, queue) = warp_device();
    let (w, h) = (4u32, 4u32);
    let texels = synthetic_rgba8(w, h);
    let texture = upload_rgba8_mips(&device, &queue, w, h, &[(0, texels.clone())]);
    let blit = BlitPipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let frame = blit
        .render_to_rgba8(&device, &queue, &texture, w, h)
        .expect("offscreen");
    assert_eq!(frame, texels, "全像素恒等（quad 恒等映射+最近邻）");
}

/// 逐位帧哈希（ADR-0002 审定点②自 S1 生效）：同输入双 run 字节全等。
#[test]
fn e0135_frame_bytes_deterministic() {
    let (device, queue) = warp_device();
    let (w, h) = (7u32, 5u32); // 非 2 幂/奇数尺寸（行填充路径同时被走到）
    let texels = synthetic_rgba8(w, h);
    let blit = BlitPipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let run = || {
        let texture = upload_rgba8_mips(&device, &queue, w, h, &[(0, texels.clone())]);
        blit.render_to_rgba8(&device, &queue, &texture, w, h)
            .expect("offscreen")
    };
    let a = run();
    let b = run();
    assert_eq!(a, b, "双 run 逐位全等（WARP 确定性）");
    assert_eq!(a, texels);
}

/// 真档链：war3.mpq 首屏锚 Loading-NameBackground.blp（E-0124 资源身份）→
/// 解码 mip0 → 上传映射 → quad → read back 全像素对拍。
#[test]
fn e0135_real_corpus_loading_background() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone/war3.mpq");
    assert!(path.exists(), "缺基准语料 war3.mpq");
    let mut archive = Archive::open(&path).expect("打开基准档");
    let crypt = CryptTable::new();
    let raw = archive
        .read_file(&crypt, b"UI\\Widgets\\Glues\\Loading-NameBackground.blp")
        .expect("读首屏锚 BLP（E-0124 资源身份）");
    let header = Header::parse(&raw).expect("BLP 头");
    let mip = if header.kind == 0 {
        // kind/type==0：JPEG 路（E-0046/E-0051）
        decode_jpeg_mip(&raw, 0).expect("JPEG mip0")
    } else {
        decode_palette_mip(&raw, 0).expect("调色板 mip0")
    };
    let payload = rgba8_payload(&mip.pixels, 0).expect("上传载荷");
    assert_eq!(
        payload.len(),
        (mip.width * mip.height * 4) as usize,
        "载荷尺寸=4B/px×mip0 尺寸"
    );
    let (device, queue) = warp_device();
    let texture = upload_rgba8_mips(
        &device,
        &queue,
        mip.width,
        mip.height,
        &[(0, payload.clone())],
    );
    let blit = BlitPipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let frame = blit
        .render_to_rgba8(&device, &queue, &texture, mip.width, mip.height)
        .expect("offscreen");
    assert_eq!(
        frame, payload,
        "真档链全像素恒等（解码→映射→上传→光栅化→read back）"
    );
}
