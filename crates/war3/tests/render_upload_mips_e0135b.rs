//! E-0135 批次 b：mip 链上传输入校验与回归（RENDER-TXUP-W 窗，2026-12-10）。
//!
//! 权威面：`docs/evidence/e0135.md` 契约映射表 6（mip 链实有级全传，上限
//! 1+floor(log2(max(w,h)))=FUN_6f7bea60）+ `docs/evidence/e0186.md` 事实①
//! 16bpp 暂存展开（本窗按 raw pseudocode 机械对拍，源
//! `evidence/raw/out-20261111075618-e111a-blp-tail-8fmc.json`
//! normalized_result.items[0]）+ `docs/evidence/e0057.md` 文件位布局。
//!
//! 验收向量＝自造 RGBA8 字节（程序构造，非资产）；坏输入期望＝任务记录
//! RENDER-TXUP-W「复现登记」表（坏输入失效模式先经临时件
//! render_upload_repro_tmp 对旧实现实测在案，收刀删除）。钉值机械引用；
//! 消费窗零 REA job、零 War3.exe、零 attach；适配器只接受 `DeviceType::Cpu`
//! （ADR-0002 §3，无则失败不静默退硬件）。全量未跑（多窗口令）。

use std::panic::{catch_unwind, set_hook, take_hook, AssertUnwindSafe};

use war3::render::quad::upload_rgba8_mips_checked;
use war3::render::texture::{mip_level_cap, validate_mip_chain, UploadError};
use war3::render::upload_rgba8_mips; // legacy 壳（原签名，调用方未迁移）
use war3::render::{pollster, wgpu};

// ── 纯校验层（无 GPU）──

/// 8×2 基准：cap=4（FUN_6f7bea60=log2(8)+1）；三级链（8×2/4×1/2×1）逐级
/// 精确字节通过；256 对齐行（64 宽→行 256B）与非对齐行两分支合法载荷均过。
#[test]
fn e0135b_validate_valid_chains() {
    assert_eq!(mip_level_cap(8, 2), 4, "8×2 链上限");
    assert_eq!(mip_level_cap(1, 1), 1, "1×1 单级");
    let l0 = vec![0u8; 8 * 2 * 4];
    let l1 = vec![1u8; 4 * 1 * 4];
    let l2 = vec![2u8; 2 * 1 * 4];
    validate_mip_chain(8, 2, &[(0, l0), (1, l1), (2, l2)])
        .expect("非方形三级链（行非对齐分支）合法");
    // 行 256B 对齐分支：64×2 → 行 256=对齐；次级 32×1 → 行 128=非对齐。
    let a0 = vec![3u8; 64 * 2 * 4];
    let a1 = vec![4u8; 32 * 1 * 4];
    validate_mip_chain(64, 2, &[(0, a0), (1, a1)]).expect("行 256 对齐+次级非对齐链合法");
    validate_mip_chain(64, 1, &[(0, vec![5u8; 256])]).expect("单行 256B 对齐合法");
    validate_mip_chain(7, 5, &[(0, vec![6u8; 7 * 5 * 4])]).expect("非对齐单级合法");
}

/// 零维 / 空链：原实现分别死于 wgpu 验证 panic / 静默产出未写纹理
/// （复现登记 ⑥⑦），新契约=结构化错误且先于任何 GPU 资源创建。
#[test]
fn e0135b_validate_zero_dim_and_empty_chain() {
    assert_eq!(
        validate_mip_chain(0, 4, &[(0, vec![0u8; 16])]),
        Err(UploadError::ZeroDimension {
            width: 0,
            height: 4
        }),
        "宽 0（复现⑦）"
    );
    assert_eq!(
        validate_mip_chain(4, 0, &[(0, vec![0u8; 16])]),
        Err(UploadError::ZeroDimension {
            width: 4,
            height: 0
        }),
        "高 0"
    );
    assert_eq!(
        validate_mip_chain(8, 2, &[]),
        Err(UploadError::EmptyMipChain),
        "空链（复现⑥）"
    );
}

/// 层号契约：非连续（复现④：缺口层永未写入）与越上限（复现⑤：层号 40
/// 在无校验路径死于 `dim>>level` 移位越界 panic——校验序=连续性先于上限，
/// 孤立层号 40 以 LevelNotContiguous 拒绝；连续超限链以 LevelBeyondCap
/// 拒绝，两门合拢保证校验通过后 `dim>>level` 移位必合法）。
#[test]
fn e0135b_validate_level_numbers() {
    let l0 = vec![0u8; 8 * 2 * 4];
    let l2 = vec![2u8; 2 * 1 * 4];
    assert_eq!(
        validate_mip_chain(8, 2, &[(0, l0.clone()), (2, l2)]),
        Err(UploadError::LevelNotContiguous {
            expected_level: 1,
            actual_level: 2
        }),
        "跳层（复现④）"
    );
    assert_eq!(
        validate_mip_chain(1, 1, &[(40, vec![0u8; 4])]),
        Err(UploadError::LevelNotContiguous {
            expected_level: 0,
            actual_level: 40
        }),
        "孤立层号 40（复现⑤移位越界面的结构化替身）"
    );
    // 连续 0..4 超出 8×2 cap=4：前四级逐级精确载荷放行，级 4 被 cap 拒。
    let full: Vec<(u32, Vec<u8>)> = [(0u32, 64usize), (1, 16), (2, 8), (3, 4), (4, 4)]
        .into_iter()
        .map(|(lv, n)| (lv, vec![lv as u8; n]))
        .collect();
    assert_eq!(
        validate_mip_chain(8, 2, &full),
        Err(UploadError::LevelBeyondCap { level: 4, cap: 4 }),
        "连续链级 4=cap 越界（8×2 cap=4）"
    );
}

/// 载荷长度契约：短行（复现①②：切片越界/wgpu 验证 panic）、超长（复现③：
/// 静默截断）、次级尺寸错（复现⑨：静默只传前缀）——全部拒绝，不静默。
#[test]
fn e0135b_validate_payload_lengths() {
    let exact = vec![0u8; 64];
    // 短行，行非 256 对齐（原实现 panic「range end index 64 out of range」）。
    assert_eq!(
        validate_mip_chain(8, 2, &[(0, exact[..32].to_vec())]),
        Err(UploadError::ByteCountMismatch {
            level: 0,
            expected: 64,
            actual: 32
        }),
        "短载荷（复现①）"
    );
    // 短行，行 256 对齐（原实现 wgpu write_texture 验证 panic，复现②）。
    assert_eq!(
        validate_mip_chain(64, 1, &[(0, vec![7u8; 128])]),
        Err(UploadError::ByteCountMismatch {
            level: 0,
            expected: 256,
            actual: 128
        }),
        "行对齐分支短载荷（复现②）"
    );
    // 超长（原实现静默接受只传前缀，复现③）。
    let mut long = exact.clone();
    long.extend_from_slice(&[0xEE; 8]);
    assert_eq!(
        validate_mip_chain(8, 2, &[(0, long)]),
        Err(UploadError::ByteCountMismatch {
            level: 0,
            expected: 64,
            actual: 72
        }),
        "超长载荷（复现③）"
    );
    // 次级尺寸错（原实现静默只传前 16B，复现⑨）。
    assert_eq!(
        validate_mip_chain(8, 2, &[(0, exact), (1, vec![0u8; 32])]),
        Err(UploadError::ByteCountMismatch {
            level: 1,
            expected: 16,
            actual: 32
        }),
        "次级 32B≠4×1×4（复现⑨）"
    );
}

/// 尺寸乘法溢出面（复现⑧：无校验路径 create_texture 维超限先于循环乘法
/// panic；校验路径=checked_mul 结构化拒绝，同时保证循环内 `w*4` 不溢出）。
#[test]
fn e0135b_validate_dim_arithmetic() {
    assert_eq!(
        validate_mip_chain(0xFFFF_FFFF, 0xFFFF_FFFF, &[(0, vec![0u8; 4])]),
        Err(UploadError::DimTooLarge {
            width: 0xFFFF_FFFF,
            height: 0xFFFF_FFFF
        }),
        "维乘法溢出（复现⑧）"
    );
}

// ── WARP 层（DeviceType::Cpu 硬门）──

/// 软件适配器 + 设备/队列（沿 render_e0135 口径：只接受 Cpu，无则失败）。
fn warp_device() -> (wgpu::Device, wgpu::Queue) {
    let instance = war3::render::headless_instance();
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
        "无头验收要求软件适配器（ADR-0002 §3），枚举到 {info:?}"
    );
    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        .expect("request_device")
}

/// 每级独立图案的自造字节（level 标记进字节，抓跨级串写）。
fn level_bytes(level: u32, w: u32, h: u32) -> Vec<u8> {
    let n = (w * h * 4) as usize;
    (0..n)
        .map(|i| ((i * 7 + level as usize * 37 + 1) & 0xFF) as u8)
        .collect()
}

/// 逐级 copy read back（去 256B 行填充），返回行主序字节。
fn read_mip_level(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    level: u32,
    w: u32,
    h: u32,
) -> Vec<u8> {
    let bpr = (w * 4).next_multiple_of(256);
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("war3-e0135b-level-readback"),
        size: (bpr as u64) * h as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("war3-e0135b-level-enc"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: level,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bpr),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(encoder.finish()));
    let slice = buf.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("poll");
    let data = slice.get_mapped_range().expect("map");
    let row = (w * 4) as usize;
    let mut out = Vec::with_capacity(row * h as usize);
    for y in 0..h as usize {
        out.extend_from_slice(&data[y * bpr as usize..y * bpr as usize + row]);
    }
    drop(data);
    buf.unmap();
    out
}

/// 非方形多级 mip 链（8×2→4×1→2×1，行非对齐分支）checked 上传逐级 read back
/// 逐字节对拍——mip 行布局/级尺寸/载荷长度/级间独立四方同时验收。
#[test]
fn e0135b_checked_nonsquare_mip_chain_readback() {
    let (device, queue) = warp_device();
    let chain: Vec<(u32, Vec<u8>)> = [(0u32, 8u32, 2u32), (1, 4, 1), (2, 2, 1)]
        .into_iter()
        .map(|(lv, w, h)| (lv, level_bytes(lv, w, h)))
        .collect();
    let texture =
        upload_rgba8_mips_checked(&device, &queue, 8, 2, &chain).expect("非方形三级链上传");
    assert_eq!(texture.mip_level_count(), 3, "mip 层数=链长");
    for (lv, w, h) in [(0u32, 8u32, 2u32), (1, 4, 1), (2, 2, 1)] {
        let got = read_mip_level(&device, &queue, &texture, lv, w, h);
        assert_eq!(got, chain[lv as usize].1, "级 {lv}（{w}×{h}）逐字节对拍");
    }
}

/// 行 256B 对齐分支（64×2 行 256=对齐 → 直传路径）+ 次级非对齐（32×1 行
/// 128→重排路径）同链覆盖；逐级 read back 逐字节对拍。
#[test]
fn e0135b_checked_row_aligned_branch_readback() {
    let (device, queue) = warp_device();
    let chain: Vec<(u32, Vec<u8>)> = [(0u32, 64u32, 2u32), (1, 32, 1)]
        .into_iter()
        .map(|(lv, w, h)| (lv, level_bytes(lv, w, h)))
        .collect();
    let texture =
        upload_rgba8_mips_checked(&device, &queue, 64, 2, &chain).expect("行对齐+次级非对齐链上传");
    assert_eq!(texture.mip_level_count(), 2, "mip 层数=链长");
    for (lv, w, h) in [(0u32, 64u32, 2u32), (1, 32, 1)] {
        let got = read_mip_level(&device, &queue, &texture, lv, w, h);
        assert_eq!(got, chain[lv as usize].1, "级 {lv}（{w}×{h}）逐字节对拍");
    }
}

/// checked 路径坏输入=结构化 Err（不 panic、不触 wgpu 验证——校验先于
/// create_texture，全部坏输入类抽验）；失败后设备仍可正常上传。
#[test]
fn e0135b_checked_rejects_bad_inputs_before_gpu() {
    let (device, queue) = warp_device();
    let cases: [(u32, u32, Vec<(u32, Vec<u8>)>, UploadError, &str); 7] = [
        (
            8,
            2,
            vec![(0, vec![0u8; 32])],
            UploadError::ByteCountMismatch {
                level: 0,
                expected: 64,
                actual: 32,
            },
            "短载荷",
        ),
        (8, 2, vec![], UploadError::EmptyMipChain, "空链"),
        (
            0,
            4,
            vec![(0, vec![0u8; 16])],
            UploadError::ZeroDimension {
                width: 0,
                height: 4,
            },
            "零维",
        ),
        (
            8,
            2,
            vec![(0, vec![0u8; 64]), (2, vec![0u8; 8])],
            UploadError::LevelNotContiguous {
                expected_level: 1,
                actual_level: 2,
            },
            "跳层",
        ),
        (
            1,
            1,
            vec![(40, vec![0u8; 4])],
            UploadError::LevelNotContiguous {
                expected_level: 0,
                actual_level: 40,
            },
            "孤立层号 40（移位越界面的结构化替身）",
        ),
        (
            8,
            2,
            vec![
                (0, vec![0u8; 64]),
                (1, vec![1u8; 16]),
                (2, vec![2u8; 8]),
                (3, vec![3u8; 4]),
                (4, vec![4u8; 4]),
            ],
            UploadError::LevelBeyondCap { level: 4, cap: 4 },
            "连续链越 cap",
        ),
        (
            0xFFFF_FFFF,
            0xFFFF_FFFF,
            vec![(0, vec![0u8; 4])],
            UploadError::DimTooLarge {
                width: 0xFFFF_FFFF,
                height: 0xFFFF_FFFF,
            },
            "维乘法溢出",
        ),
    ];
    for (w, h, mips, want, tag) in cases {
        let got = upload_rgba8_mips_checked(&device, &queue, w, h, &mips);
        assert_eq!(got.unwrap_err(), want, "坏输入拒绝：{tag}");
    }
    // 校验门之后设备照常可用（未触任何 wgpu 验证错误）。
    let texture = upload_rgba8_mips_checked(&device, &queue, 8, 2, &[(0, vec![9u8; 64])])
        .expect("坏输入串后合法上传仍成功");
    assert_eq!(texture.mip_level_count(), 1);
}

/// legacy 壳（原签名）坏输入=受控 panic 且消息携带结构化诊断（区别于原实现
/// 的偶发 panic 文案；复现①对照「range end index …」）；合法输入行为零变化。
#[test]
fn e0135b_legacy_wrapper_controlled_panic() {
    let (device, queue) = warp_device();
    let prev = take_hook();
    set_hook(Box::new(|_| {}));
    let result = catch_unwind(AssertUnwindSafe(|| {
        upload_rgba8_mips(&device, &queue, 8, 2, &[(0, vec![0u8; 32])])
    }));
    set_hook(prev);
    let msg = result
        .err()
        .and_then(|e| e.downcast_ref::<String>().cloned())
        .expect("legacy 壳坏输入应受控 panic");
    assert!(
        msg.starts_with("upload_rgba8_mips: 无效 mip 链输入 8x2: ")
            && msg.contains("ByteCountMismatch"),
        "受控 panic 消息带结构化诊断：{msg}"
    );
    // 合法输入对照（原签名语义零变化；全像素恒等沿 render_e0135 面）。
    let texels: Vec<u8> = (0..7 * 5 * 4).map(|i| (i * 3 & 0xFF) as u8).collect();
    let texture = upload_rgba8_mips(&device, &queue, 7, 5, &[(0, texels.clone())]);
    assert_eq!(texture.mip_level_count(), 1, "legacy 合法单级上传存活");
    let got = read_mip_level(&device, &queue, &texture, 0, 7, 5);
    assert_eq!(got, texels, "legacy 合法上传逐字节对拍");
}
