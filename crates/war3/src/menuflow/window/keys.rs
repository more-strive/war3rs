//! menuflow 在窗·首帧回读落盘/键码映射/编辑框按键路由/IME 提交（2026-12-11 自 `window.rs` 外移）。

use super::*;

/// 首帧回读落盘（呈现面原始字节零重排——通道序随呈现面格式，见行内
/// `DUMP-FRAME` 标注；menu_preview `--dump-frame` 同源诊断面）。
pub(super) fn dump_frame_to(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    view: &wgpu::TextureView,
    path: &str,
) {
    let tex = view.texture();
    let w = tex.size().width;
    let h = tex.size().height;
    let bpr = (w * 4).next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("menuflow-dump"),
        size: bpr as u64 * h as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("menuflow-dump-enc"),
    });
    enc.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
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
    queue.submit(Some(enc.finish()));
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("dump poll");
    let data = slice.get_mapped_range().expect("dump map");
    let mut out = Vec::with_capacity(w as usize * h as usize * 4);
    for row in 0..h as usize {
        let start = row * bpr as usize;
        out.extend_from_slice(&data[start..start + w as usize * 4]);
    }
    drop(data);
    readback.unmap();
    let mut hh = crate::loader::installroot::Sha256::new();
    hh.update(&out);
    let digest = crate::loader::installroot::hex_lower(&hh.finalize());
    // 通道序如实标注（第 43 轮勘误）：回读对象=呈现面纹理、零重排——
    // `Bgra8Unorm`/`Bgra8UnormSrgb` 面的字节序=B,G,R,A（窗口呈现面格式=
    // 「首个非 sRGB」选择，Intel/NVIDIA Vulkan 下即 Bgra8Unorm）；此前恒印
    // `rgba` 致读数脚本 R/B 对调。文件字节保持不变（历轮帧 sha256 与读数
    // 口径可比性维持），只改标签——通道语义以本标注为准。
    let channels = if matches!(
        tex.format(),
        wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
    ) {
        "bgra"
    } else {
        "rgba"
    };
    match std::fs::write(path, &out) {
        Ok(()) => println!(
            "DUMP-FRAME path={path} {w}x{h} {channels} bytes={} sha256={digest}",
            out.len()
        ),
        Err(e) => println!("DUMP-FRAME-ERROR path={path} detail={e:?}"),
    }
}

/// winit VK 映射（物理键码→VK；导航键=已证键面域 {0x09,0x0D,0x20,0x1B}，
/// 修饰键=0x10/0x11/0x12（E-0117 两段体入参侧）——读数喂入用，非键面）。
pub(super) fn vk_of(code: KeyCode) -> Option<u32> {
    match code {
        KeyCode::Tab => Some(0x09),
        KeyCode::Enter => Some(0x0D),
        KeyCode::Space => Some(0x20),
        KeyCode::Escape => Some(0x1B),
        KeyCode::ShiftLeft | KeyCode::ShiftRight => Some(0x10),
        KeyCode::ControlLeft | KeyCode::ControlRight => Some(0x11),
        KeyCode::AltLeft | KeyCode::AltRight => Some(0x12),
        _ => None,
    }
}

/// 文本编辑框与列表目录上行编辑键映射（CEditBox / CMapList 键码域，E-0315/E-0317/E-0325）。
/// 须在 `vk_of` 导航键早退门之前分发，否则字母/数字/Backspace/方向键会被截断。
pub(super) fn edit_engine_key_of(code: KeyCode) -> Option<u32> {
    match code {
        KeyCode::Escape => Some(0x200),
        KeyCode::Enter | KeyCode::NumpadEnter => Some(0x201),
        KeyCode::Backspace => Some(0x202),
        KeyCode::ArrowLeft => Some(0x204),
        KeyCode::ArrowRight => Some(0x206),
        KeyCode::Delete => Some(0x209),
        KeyCode::Home => Some(0x20a),
        KeyCode::End => Some(0x20b),
        _ => None,
    }
}

/// 未路由键去重键（KeyCode 无序数值面——Debug 串做去重键）。
pub(super) fn vk_of_unrouted(code: KeyCode) -> u32 {
    let s = format!("{code:?}");
    let mut h: u32 = 2166136261;
    for b in s.as_bytes() {
        h = h.wrapping_mul(16777619).wrapping_add(u32::from(*b));
    }
    h
}

/// 编辑框屏按下事件路由（屏 3 选项／屏 4 档案板／屏 8|11 LAN·聊天／屏 5|6|9|10|13|14
/// 文件列表）：已证编辑键先于 `vk_of` 导航门分发，消费即止（返回 `true`）；未消费返回
/// `false` 落回调用方导航尾（`vk_of`→`feed_face`）。多字符文本逐字全喂（consume-stop
/// 语义落在单字投递，E-0244① sink 链）。
///
/// 键码域=`edit_engine_key_of`（E-0174 D7 键码门表在档落码单源）；字符域=宿主文本逐码位
/// （E-0122b F5 case2 字符流形）；Ctrl/Alt 按住=字符域不放行（组合键不入编辑框）。
/// 屏 4 臂=C-SP4-KB（E-0315 收口注记五）：ESC `0x200` 由本函数过滤、保留给弹窗关闭/屏
/// 退回导航链（与屏 8|11 同形）。
pub(in crate::menuflow) fn route_editbox_press(
    menu: &mut MenuRuntime,
    now: f64,
    mods: &InputReadings,
    code: KeyCode,
    text: Option<&str>,
) -> bool {
    menu.rt.set_timer_clock(now);
    match menu.rt.mgr.current {
        Some(3) => {
            if let Some(ek) = edit_engine_key_of(code) {
                if menu.feed_options_key(ek) {
                    return true;
                }
            }
            if !mods.ctrl && !mods.alt {
                if let Some(text) = text {
                    let mut consumed = false;
                    for ch in text.chars().filter(|c| !c.is_control()) {
                        if menu.feed_options_char(ch) {
                            consumed = true;
                        }
                    }
                    if consumed {
                        return true;
                    }
                }
            }
            false
        }
        Some(4) => {
            // C-SP4-KB（E-0315 收口注记五）：屏 4 档案板 `NewProfileEditBox` 键入——
            // `feed_profile_key`（槽 21 键表）／`feed_profile_char`（槽 20 插入形）为
            // runtime.rs R128 备接口。ESC (0x200) 保留给弹窗关闭/屏退回导航链。
            if let Some(ek) = edit_engine_key_of(code).filter(|&k| k != 0x200) {
                if menu.feed_profile_key(ek) {
                    return true;
                }
            }
            if !mods.ctrl && !mods.alt {
                if let Some(text) = text {
                    let mut consumed = false;
                    for ch in text.chars().filter(|c| !c.is_control()) {
                        if menu.feed_profile_char(ch) {
                            consumed = true;
                        }
                    }
                    if consumed {
                        return true;
                    }
                }
            }
            false
        }
        Some(8 | 11) => {
            // E-0325 C2/C5：LMJoin (8) PlayerNameEditBox 与 GameChatroom (11) ChatEditBox 键入。
            // ESC (0x200) 保留给下方弹窗关闭 / 屏退回导航链。
            if let Some(ek) = edit_engine_key_of(code).filter(|&k| k != 0x200) {
                if menu.feed_lan_key(ek) {
                    return true;
                }
            }
            if !mods.ctrl && !mods.alt {
                if let Some(text) = text {
                    let mut consumed = false;
                    for ch in text.chars().filter(|c| !c.is_control()) {
                        if menu.feed_lan_char(ch) {
                            consumed = true;
                        }
                    }
                    if consumed {
                        return true;
                    }
                }
            }
            false
        }
        Some(5 | 6 | 9 | 10 | 13 | 14) => {
            // E-0317/E-0320/E-0325：单人/局域网文件列表屏 Backspace → CMapList::vt[3] 目录上行。
            if code == KeyCode::Backspace {
                return menu.feed_skirmish_key(0x202);
            }
            false
        }
        _ => false,
    }
}

/// IME 提交文本路由：沿用现有字符域（逐码位过滤控制字符），扩 `Some(4)`（C-SP4-KB；
/// E-0244③ `0x40060068` 槽 24 OS 泵/IME 域→槽 20 OnChar 形）；无 Ctrl/Alt 门（提交文本
/// 已过组合域，与屏 3/8|11 既有 IME 臂同形）。
pub(super) fn route_ime_commit(menu: &mut MenuRuntime, now: f64, text: &str) {
    menu.rt.set_timer_clock(now);
    match menu.rt.mgr.current {
        Some(3) => {
            for ch in text.chars().filter(|c| !c.is_control()) {
                let _ = menu.feed_options_char(ch);
            }
        }
        Some(4) => {
            // C-SP4-KB：屏 4 档案板 IME 提交＝case2 字符流形逐字（槽 20）。
            for ch in text.chars().filter(|c| !c.is_control()) {
                let _ = menu.feed_profile_char(ch);
            }
        }
        Some(8 | 11) => {
            for ch in text.chars().filter(|c| !c.is_control()) {
                let _ = menu.feed_lan_char(ch);
            }
        }
        _ => {}
    }
}
