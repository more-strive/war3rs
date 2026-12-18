//! 集成宿主链验收（`game_host` 纯消费·结构级集成，2026-11-14；同日运行宿主
//! 班晋升：宿主唯一源=`src/runtime_host.rs`，本套件经 `tests/game_host/`
//! 适配层消费正式模块，行为面零语义改动）。
//!
//! 链路：菜单装载边沿（E-0121②/E-0229⑤）→ `LoadSession::from_play_request`
//! 装载（E-0212）→ `GameSession` 会话持有（WaitWorld，**不注入 Live**）→
//! `HudRuntime` 绑定+首帧 DrawList（E-0209/E-0193）→ 输入泵 Pause（E-0213/
//! E-0094④）→ WARP 离屏呈现（E-0216/E-0135 机械像素：逐位恒等/覆盖数/
//! sha256）→ `ExitToMenu` 离场三段（E-0177/E-0126）→ `resume_menu` 释放收尾。
//!
//! 验收面（任务书口径）：
//! 1. **装载与返回实际走完**（Booty Bay 全政策正链）；
//! 2. **旧会话/纹理释放+重复进入**（两轮全周期：缓存清空→重建→epoch 递增）；
//! 3. **失败返回**（不存在路径/Replay/Idle 分流/战役 .w3n/安装根路径源 Play/
//!    HUD 绑定语料失败/对局域内重复 Play——全部结构化，宿主状态零残留）；
//! 4. **HUD DrawList 呈现**（DotA 语料钉值 14 quads + 宿主离屏与
//!    `GpuUiRenderer` 直绘双路径逐位恒等，game_hud_render_e0209 同口径）；
//! 5. **不注入 LiveObservation/不编造世界状态**（相位恒 WaitWorld、
//!    `live_entry` 恒 None 机械断言；宿主无注入面）；
//! 6. **世界驱动单路径**（2026-12-07 架构刀 R4 销账：旧 `WorldRuntime`/
//!    `TickConsumer`/`world_tick`/`world_ticks` 产品调用点为 0，整段删除）；
//!    世界推进只剩 `world_tick_frame` 单泵，Live 纪律（逐帧 `session_phase
//!    ==WaitWorld`）、拒绝面与收尾释放由 `runtime_assembly_e0231` 覆盖。
//!
//! 基线同步（2026-12-19 TESTVEC-SYNC-W）：218ceacb（R191）`PlayRequest` 增
//! `game_type_flags`（`[setup+0xa0]` 域；E-0338 S3 双形表：LAN 读档源直调形
//! =0x200 字面／LAN 创房源=1／Skirmish 9 参形全值 UNPROVEN 产品传 0）后，
//! 本套件全部构造点按 Skirmish 臂产品形补 `game_type_flags: 0`（bit9 清＝
//! 带门证据）——门位判定/分流/失败面与存档局路由无涉，各场景原意零漂移。
//!
//! 语料/WARP 不可得=显式 skip-with-reason（不静默绿）。

mod common;

#[path = "game_host/game_host.rs"]
mod game_host;

use common::sha256;
use game_host::{GameHost, HostEvent, HostPhase, HostPresentError, HostStartResult};
use std::path::{Path, PathBuf};
use war3::game_input::{InputEvent, KeyKind, Outcome};
use war3::game_session::{
    CommandResult, LoadPolicy, LoadStage, PlayRequest, SessionCommand, PLAY_REQUEST_GATE_BIT,
};
use war3::glue::ingame::Phase;
use war3::mapload::loadchain_flow::Branch;
use war3::mpq::{Archive, CryptTable};
use war3::render::pollster;
use war3::render::wgpu;
use war3::render::{upload_rgba8_mips, GpuUiRenderer, MAX_QUADS_PER_BATCH};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const DOTA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/DotA v6.83d.w3x"
);

/// 提取 Booty Bay 到临时盘（game_input_e0094 同 fixture；缺语料=None→skip）。
fn extract_booty(tag: &str) -> Option<PathBuf> {
    let src = Path::new(INSTALL).join("war3.mpq");
    if !src.exists() {
        eprintln!("SKIP_ENV 缺基准语料 war3.mpq：{}", src.display());
        return None;
    }
    let mut archive = Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp: PathBuf = std::env::temp_dir().join(format!("game_host_chain_booty_{tag}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    Some(tmp)
}

/// 安装根在场门（Game.dll+四 MPQ；HUD 绑定前置）。
fn install_ready() -> bool {
    let base = Path::new(INSTALL);
    base.join("Game.dll").exists()
        && ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
            .iter()
            .all(|n| base.join(n).exists())
}

fn key(vk: u32, kind: KeyKind) -> InputEvent {
    InputEvent::Key {
        vk,
        kind,
        gate: war3::game_input::ACTIVATE_GATE_OPEN,
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn label(e: &HostEvent) -> &'static str {
    match e {
        HostEvent::MenuLoadingEdge { .. } => "edge",
        HostEvent::SessionStarted { .. } => "started",
        HostEvent::HudBound { .. } => "hud-bound",
        HostEvent::HudBindFailed { .. } => "hud-bind-failed",
        HostEvent::LoadFailed { .. } => "load-failed",
        HostEvent::LoadUnsupported { .. } => "unsupported",
        HostEvent::LoadBranchRejected { .. } => "branch-rejected",
        HostEvent::PlayRejected { .. } => "play-rejected",
        HostEvent::HudFrame { .. } => "hud-frame",
        HostEvent::TextureDegraded { .. } => "texture-degraded",
        HostEvent::Presented { .. } => "presented",
        HostEvent::PresentBlocked { .. } => "present-blocked",
        HostEvent::ExitCompleted { .. } => "exit",
        HostEvent::MenuResumed { .. } => "resumed",
        HostEvent::WorldTick { .. } => "world-tick",
        HostEvent::WorldBlocked { .. } => "world-blocked",
    }
}

/// 有序子列断言（want 按序出现在 labels 中，中间可夹其他行）。
fn assert_in_order(labels: &[&'static str], want: &[&'static str]) {
    let mut idx = 0;
    for w in want {
        match labels[idx..].iter().position(|l| l == w) {
            Some(p) => idx += p + 1,
            None => panic!("事件序缺 {w:?}（尾窗口 {:?}）", &labels[idx..]),
        }
    }
}

// ── 直绘对拍辅助（game_hud_render_e0209 同形） ─────────────────────────

fn warp_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = war3::render::headless_instance();
    match pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::None,
        force_fallback_adapter: true,
        compatible_surface: None,
        apply_limit_buckets: false,
    })) {
        Ok(adapter) => {
            let info = adapter.get_info();
            assert_eq!(
                info.device_type,
                wgpu::DeviceType::Cpu,
                "无头验收要求软件适配器（ADR-0002 §3），枚举到 {info:?}"
            );
            let (device, queue) =
                pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                    .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            eprintln!("SKIP_ENV: game_host_chain WARP 适配器不可得（{e:?}）");
            None
        }
    }
}

fn read_target(device: &wgpu::Device, queue: &wgpu::Queue, tex: &wgpu::Texture) -> Vec<u8> {
    let w = tex.size().width;
    let h = tex.size().height;
    let bytes_per_row = w * 4;
    let padded = bytes_per_row.next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("game-host-readback"),
        size: (padded as u64) * h as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder =
        device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    encoder.copy_texture_to_buffer(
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
                bytes_per_row: Some(padded),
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
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("poll");
    let data = slice.get_mapped_range().expect("map");
    let mut out = Vec::with_capacity((bytes_per_row * h) as usize);
    for row in 0..h as usize {
        let start = row * padded as usize;
        out.extend_from_slice(&data[start..start + bytes_per_row as usize]);
    }
    drop(data);
    readback.unmap();
    out
}

/// ① 全链：装载→（不注入 Live）→HUD 帧→Pause→呈现→退出→收尾释放。
#[test]
fn chain_load_pause_present_exit_resume_booty_bay() {
    let Some(booty) = extract_booty("chain") else {
        return;
    };
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{INSTALL}");
        return;
    }
    let mut host = GameHost::new(INSTALL);
    assert_eq!(host.phase(), HostPhase::Menu);
    assert_eq!(host.texture_epoch(), 0);
    assert!(host.texture_entries().is_empty());

    // 先验失败面（结构化不假成功）：门位清位=安装根路径源支（E-0229⑤
    // FUN_6f76ed90 探测面，库内既有 Unsupported 透传）。
    match host.begin_play(
        PlayRequest {
            map_path: booty.clone(),
            flags: 0,
            // Skirmish 臂形（E-0338 S3 值域：bit9 清＝带门证据；全值 UNPROVEN 不冒充）。
            game_type_flags: 0,
        },
        LoadPolicy::default(),
    ) {
        HostStartResult::Unsupported { what } => {
            assert!(what.contains("安装根"), "安装根支语义：{what}");
        }
        other => panic!("门位清位应 Unsupported：{other:?}"),
    }
    assert_eq!(host.phase(), HostPhase::Menu);
    assert!(host.session().is_none());

    // 正链：菜单装载边沿（门位置位=档内路径支）。
    match host.menu_loading_edge(&booty, LoadPolicy::default()) {
        HostStartResult::Started {
            map_name,
            players,
            phase,
        } => {
            assert!(!map_name.is_empty());
            assert!(players > 0);
            assert_eq!(phase, Phase::WaitWorld);
        }
        other => panic!("Booty Bay 装载应 Started：{other:?}"),
    }
    assert_eq!(host.phase(), HostPhase::InGame);

    // 不注入 Live／不编造世界状态（机械断言）：WaitWorld、无进入登记。
    let session = host.session().expect("会话在持");
    assert_eq!(session.phase(), Phase::WaitWorld);
    assert!(
        session.live_entry().is_none(),
        "宿主不得注入 LiveObservation"
    );
    let snap = host.snapshot().expect("快照");
    assert_eq!(snap.phase, Phase::WaitWorld);
    assert_eq!(snap.screen_enum, 0x11, "对局内无屏哨兵（E-0008）");
    assert!(!snap.paused);
    assert!(!snap.exited);

    // HUD 首帧（ctor 直建四帧发射集；表恒等→缓存单次重建）。
    let (list, stats) = host.hud_frame().expect("HUD 帧");
    assert_eq!(
        stats.emission,
        vec![
            "ConsoleUI",
            "ResourceBarFrame",
            "UpperButtonBarFrame",
            "CinematicPanel"
        ]
    );
    assert!(stats.ui_built);
    assert!(stats.quads > 0, "Booty Bay HUD 首帧应有 quad");
    assert!(
        stats.missing_textures.is_empty(),
        "缺失：{:?}",
        stats.missing_textures
    );
    assert_eq!(stats.phase, Some(Phase::WaitWorld));
    assert_eq!(host.texture_epoch(), 1);
    assert_eq!(host.texture_rebuilds(), 1);
    assert_eq!(host.texture_entries().len(), list.textures.len());
    // 表恒等复用（失效边界正向验证）：重复帧不重建。
    let _ = host.hud_frame().expect("HUD 帧2");
    assert_eq!(host.texture_rebuilds(), 1, "同表复用不重建");
    assert_eq!(host.texture_epoch(), 1);

    // 输入经泵：Return press→release 完整激活=Pause（E-0094④/E-0213 面②）。
    let rec = host
        .feed_input(key(0x0D, KeyKind::Press))
        .expect("InGame 输入");
    assert_eq!(
        rec.outcome,
        Outcome::KeyDown {
            face: war3::glue::evtrt::KeyFace::Return
        }
    );
    let rec = host
        .feed_input(key(0x0D, KeyKind::Release))
        .expect("InGame 输入");
    let Outcome::ToggleSubmitted { direction, .. } = rec.outcome else {
        panic!("释放后应 ToggleSubmitted：{}", rec.summary());
    };
    assert_eq!(direction, war3::game_input::ToggleDirection::Pause);
    assert!(host.session().unwrap().lifecycle().paused());
    assert_eq!(host.input_records().len(), 2);

    // 呈现 ×2：逐位恒等（WARP 确定性）+覆盖+探针行。
    let (p1, px1) = host.present_hud().expect("呈现1");
    let (p2, px2) = host.present_hud().expect("呈现2");
    assert_eq!(p1.quads, list.quads.len());
    assert!(p1.coverage > 0, "首帧应有点亮像素");
    assert_eq!(p1.run + 1, p2.run);
    assert_eq!(px1, px2, "双 run 逐位全等（WARP 确定性）");
    println!(
        "HOST-CHAIN-PRESENT map=booty quads={} textures={} coverage={} sha256={}",
        p1.quads,
        p1.textures,
        p1.coverage,
        hex(&sha256(&px1))
    );
    // 相位仍在 WaitWorld（暂停/呈现不推进世界）。
    assert_eq!(host.session().unwrap().phase(), Phase::WaitWorld);
    assert!(host.session().unwrap().live_entry().is_none());

    // 退出：离场三段（E-0177 GOM→结算屏→E-0126 收尾）。
    match host
        .submit(SessionCommand::ExitToMenu)
        .expect("InGame 命令")
    {
        CommandResult::Exited(phases) => assert_eq!(
            phases,
            vec![Phase::Ending, Phase::ScoreScreen, Phase::BackToGlue]
        ),
        other => panic!("ExitToMenu 应 Exited：{other:?}"),
    }
    assert!(host.session_exited());
    let snap = host.snapshot().expect("快照");
    assert_eq!(snap.phase, Phase::BackToGlue);
    assert_eq!(snap.screen_enum, 2, "BackToGlue→主菜单投影");
    assert!(snap.exited);
    // 退出后重复退出=库内既有拒绝（每会话一次）。
    match host
        .submit(SessionCommand::ExitToMenu)
        .expect("InGame 命令")
    {
        CommandResult::Rejected(why) => assert!(why.contains("一次")),
        other => panic!("重复退出应 Rejected：{other:?}"),
    }

    // 收尾释放：HUD/纹理/会话整体落，回 Menu。
    let released = host.texture_entries().len();
    let epoch_released = host.texture_epoch();
    let report = host.resume_menu().expect("收尾");
    assert_eq!(report.released_textures, released);
    assert!(report.released_textures > 0);
    assert_eq!(report.epoch_released, epoch_released);
    assert_eq!(report.sessions_total, 1);
    assert_eq!(host.phase(), HostPhase::Menu);
    assert!(host.session().is_none());
    assert!(host.texture_entries().is_empty(), "HUD 纹理域已释放");
    assert!(host.hud_frame().is_none());
    assert_eq!(host.present_hud(), Err(HostPresentError::NoSession));
    assert!(host.submit(SessionCommand::Pause).is_none());
    assert!(host.feed_input(key(0x0D, KeyKind::Press)).is_none());
    // epoch 单调不重置（代数可审计）。
    assert_eq!(host.texture_epoch(), epoch_released);

    // 事件序（核心里程碑有序）。
    let labels: Vec<&'static str> = host.events().iter().map(label).collect();
    assert_in_order(
        &labels,
        &[
            "edge",
            "started",
            "hud-bound",
            "hud-frame",
            "exit",
            "resumed",
        ],
    );
    assert_in_order(&labels, &["presented", "presented"]);
}

/// ② 重复进入：旧会话/纹理释放→第二轮重建（epoch/重建计数递增、映射切换）。
#[test]
fn repeat_entry_releases_old_session_and_rebuilds_textures() {
    let Some(booty) = extract_booty("repeat") else {
        return;
    };
    if !install_ready() || !Path::new(DOTA).exists() {
        eprintln!("SKIP_ENV 语料不全（安装根或 DotA）：{DOTA}");
        return;
    }
    let mut host = GameHost::new(INSTALL);

    // 一轮全周期（Booty Bay 全政策）：返回释放后的纹理数。
    let first = full_cycle(&mut host, &booty, LoadPolicy::default(), "booty");
    assert!(first > 0);
    assert!(host.texture_entries().is_empty(), "轮间释放边界");

    // 二轮（DotA 放宽政策）：新会话新表→重建+epoch 递增。
    let second = full_cycle(&mut host, Path::new(DOTA), dota_policy(), "dota");
    assert!(second > 0);
    assert_eq!(host.sessions_total(), 2);
    assert_eq!(host.texture_rebuilds(), 2, "每会话绑定各重建一次");
    assert_eq!(host.texture_epoch(), 2, "epoch 单调递增");

    // 事件面：两轮边沿/建立/收尾各两笔。
    let labels: Vec<&'static str> = host.events().iter().map(label).collect();
    assert_in_order(
        &labels,
        &["edge", "started", "resumed", "edge", "started", "resumed"],
    );
}

/// 一轮全周期：边沿→HUD 帧→呈现→退出→收尾；返回该轮纹理数。
fn full_cycle(host: &mut GameHost, map: &Path, policy: LoadPolicy, tag: &str) -> usize {
    let started = host.menu_loading_edge(map, policy);
    let HostStartResult::Started { map_name, .. } = &started else {
        panic!("{tag} 轮装载应 Started：{started:?}");
    };
    assert!(!map_name.is_empty());
    let (list, stats) = host.hud_frame().expect_or(tag, "HUD 帧");
    assert!(stats.quads > 0);
    assert!(stats.missing_textures.is_empty());
    let textures = list.textures.len();
    let (proof, pixels) = host.present_hud().expect_or(tag, "呈现");
    assert!(proof.coverage > 0, "{tag} 轮应有点亮像素");
    assert_eq!(proof.quads, stats.quads);
    println!(
        "HOST-CYCLE-PRESENT tag={tag} quads={} textures={} coverage={} sha256={}",
        proof.quads,
        proof.textures,
        proof.coverage,
        hex(&sha256(&pixels))
    );
    match host
        .submit(SessionCommand::ExitToMenu)
        .expect_or(tag, "退出命令")
    {
        CommandResult::Exited(phases) => assert_eq!(
            phases,
            vec![Phase::Ending, Phase::ScoreScreen, Phase::BackToGlue]
        ),
        other => panic!("{tag} 轮退出应 Exited：{other:?}"),
    }
    let report = host.resume_menu().expect_or(tag, "收尾");
    assert_eq!(report.released_textures, textures);
    textures
}

/// expect 的 tag 前缀便捷面（失败消息标轮次）。
trait ExpectOr {
    type T;
    fn expect_or(self, tag: &str, what: &str) -> Self::T;
}
impl<T> ExpectOr for Option<T> {
    type T = T;
    fn expect_or(self, tag: &str, what: &str) -> T {
        match self {
            Some(v) => v,
            None => panic!("{tag} 轮 {what} 不可得"),
        }
    }
}
impl<T, E: std::fmt::Debug> ExpectOr for Result<T, E> {
    type T = T;
    fn expect_or(self, tag: &str, what: &str) -> T {
        match self {
            Ok(v) => v,
            Err(e) => panic!("{tag} 轮 {what} 失败：{e:?}"),
        }
    }
}

fn dota_policy() -> LoadPolicy {
    LoadPolicy {
        base_files: &["war3map.w3i"],
    }
}

/// ③ 失败/未支持分支：结构化结果+宿主零残留（不假成功）。
#[test]
fn failure_and_unsupported_branches_stay_structured() {
    let Some(booty) = extract_booty("fails") else {
        return;
    };
    let mut host = GameHost::new(INSTALL);

    // a) 不存在路径：Locate 失败（锚②存在门）。
    let missing = std::env::temp_dir().join("game_host_chain_missing.w3m");
    match host.begin_play(
        PlayRequest {
            map_path: missing.clone(),
            flags: PLAY_REQUEST_GATE_BIT,
            // Skirmish 臂形（E-0338 S3 值域：bit9 清＝带门证据；全值 UNPROVEN 不冒充）。
            game_type_flags: 0,
        },
        LoadPolicy::default(),
    ) {
        HostStartResult::Failed {
            stage,
            reason,
            transitions,
        } => {
            assert_eq!(stage, LoadStage::Locate);
            assert!(reason.contains("不存在"), "{reason}");
            assert_eq!(transitions, 1, "失败保留到失败点为止的转换（Dispatched）");
        }
        other => panic!("缺图应 Failed：{other:?}"),
    }
    assert_eq!(host.phase(), HostPhase::Menu);
    assert!(host.session().is_none());
    assert_eq!(host.sessions_total(), 0);
    assert_eq!(host.texture_epoch(), 0);

    // b) .w3g 尾缀：分流 Replay 支拒绝（分流本身=引擎正确行为）。
    match host.menu_loading_edge(Path::new("demo.w3g"), LoadPolicy::default()) {
        HostStartResult::BranchRejected { branch } => assert_eq!(branch, Branch::Replay),
        other => panic!(".w3g 应 BranchRejected：{other:?}"),
    }
    // c) 空路径：Idle 支。
    match host.begin_play(
        PlayRequest {
            map_path: PathBuf::new(),
            flags: PLAY_REQUEST_GATE_BIT,
            // Skirmish 臂形（E-0338 S3 值域：bit9 清＝带门证据；全值 UNPROVEN 不冒充）。
            game_type_flags: 0,
        },
        LoadPolicy::default(),
    ) {
        HostStartResult::BranchRejected { branch } => assert_eq!(branch, Branch::Idle),
        other => panic!("空路径应 Idle：{other:?}"),
    }
    // d) 战役 .w3n：引擎支未支持（E-0212 未决⑩）。
    let w3n = std::env::temp_dir().join("game_host_chain_campaign.w3n");
    std::fs::write(&w3n, b"junk").expect("临时 .w3n");
    match host.menu_loading_edge(&w3n, LoadPolicy::default()) {
        HostStartResult::Unsupported { what } => assert!(what.contains("w3n"), "{what}"),
        other => panic!(".w3n 应 Unsupported：{other:?}"),
    }
    assert_eq!(host.phase(), HostPhase::Menu);
    assert_eq!(host.sessions_total(), 0);

    // e) HUD 绑定语料失败：结构化 HudBindFailed+弃会话（锚③宿主级镜像）。
    {
        let empty = std::env::temp_dir().join("game_host_chain_empty_install");
        std::fs::create_dir_all(&empty).expect("空安装根");
        let mut host2 = GameHost::new(&empty);
        match host2.begin_play(
            PlayRequest {
                map_path: booty.clone(),
                flags: PLAY_REQUEST_GATE_BIT,
                // Skirmish 臂形（E-0338 S3 值域：bit9 清＝带门证据；全值 UNPROVEN 不冒充）。
                game_type_flags: 0,
            },
            LoadPolicy::default(),
        ) {
            HostStartResult::HudBindFailed { error } => {
                assert!(error.contains("Game.dll"), "{error}")
            }
            other => panic!("空安装根应 HudBindFailed：{other:?}"),
        }
        assert_eq!(host2.phase(), HostPhase::Menu);
        assert!(host2.session().is_none());
        assert_eq!(host2.sessions_total(), 0, "语料失败不计数会话");
        assert!(host2.texture_entries().is_empty());
    }

    // f) 对局域内重复 Play：屏态门宿主级拒绝（FUN_6f0be360(1)）。
    if install_ready() {
        match host.menu_loading_edge(&booty, LoadPolicy::default()) {
            HostStartResult::Started { .. } => {}
            other => panic!("Booty Bay 装载应 Started：{other:?}"),
        }
        match host.menu_loading_edge(&booty, LoadPolicy::default()) {
            HostStartResult::Rejected { reason } => assert!(reason.contains("Play"), "{reason}"),
            other => panic!("对局域重复 Play 应 Rejected：{other:?}"),
        }
        // 退出未 resume 也拒绝。
        host.submit(SessionCommand::ExitToMenu).expect("退出");
        match host.begin_play(
            PlayRequest {
                map_path: booty.clone(),
                flags: PLAY_REQUEST_GATE_BIT,
                // Skirmish 臂形（E-0338 S3 值域：bit9 清＝带门证据；全值 UNPROVEN 不冒充）。
                game_type_flags: 0,
            },
            LoadPolicy::default(),
        ) {
            HostStartResult::Rejected { .. } => {}
            other => panic!("未 resume 应 Rejected：{other:?}"),
        }
    }
}

/// ④ HUD 呈现双路径逐位恒等（DotA 语料钉值 12 quads＝CAM-CONSOLE 控制台
/// 基线；宿主离屏==GpuUiRenderer 直绘，game_hud_render_e0209 同口径）。
#[test]
fn hud_present_dual_path_bit_identity_dota() {
    if !Path::new(DOTA).exists() || !install_ready() {
        eprintln!("SKIP_ENV 缺语料（安装根或 DotA）：{DOTA}");
        return;
    }
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mut host = GameHost::new(INSTALL);
    match host.menu_loading_edge(DOTA, dota_policy()) {
        HostStartResult::Started { .. } => {}
        other => panic!("DotA 装载应 Started：{other:?}"),
    }
    let (_, stats) = host.hud_frame().expect("HUD 帧");
    // 基线链：54b4ca05b（WORLD-BLANK-W）CinematicPanel ctor 期 vt+0xd0 隐藏
    // ⇒面板 18 quads 出基线；e9df2f937（CAM-CONSOLE R268）控制台 Texture 面
    // 发射＝WaitWorld 首帧权威基线 12（ConsoleUI 9 面＋ResourceBarFrame 3
    // 图标；CinematicPanel ctor 隐藏照旧）——game_hud_render_e0209 首帧同链
    // 同语料现役钉 12（其 L197·绿）。宿主链面无 world-apply＝game_hud_world
    // 「空选遮盖 +1」项不命中（其面 13=12+1 分解）。
    assert_eq!(
        stats.quads, 12,
        "DotA HUD 首帧语料钉值（CAM-CONSOLE 控制台基线 12；CinematicPanel ctor 隐藏）"
    );
    assert!(stats.missing_textures.is_empty());
    assert_eq!(
        stats.skins_resolved.len(),
        7,
        "控制台 7 裸名全经 E-0183① 链解析（CAM-CONSOLE）"
    );
    assert_eq!(
        stats.textures.len(),
        7,
        "首帧纹理表=控制台 7 键（CAM-CONSOLE）"
    );

    // 宿主离屏呈现（present 内部取新帧=last_draw_list 同帧）。
    let (proof, px_host) = host.present_hud().expect("呈现");
    assert_eq!(proof.quads, 12);
    assert!(proof.coverage > 0, "覆盖应非零（WARP 在场）");

    // 直绘对拍：宿主同帧 DrawList+同缓存载荷 → GpuUiRenderer。
    let list = host.last_draw_list().expect("同帧 DrawList").clone();
    let mut textures = Vec::new();
    for e in host.texture_entries() {
        textures.push(upload_rgba8_mips(
            &device,
            &queue,
            e.width,
            e.height,
            &[(0, e.payload.clone())],
        ));
    }
    assert_eq!(textures.len(), list.textures.len());
    let mut renderer = GpuUiRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("game-host-dual-target"),
        size: wgpu::Extent3d {
            width: 800,
            height: 600,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder =
        device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    renderer
        .render_list_to_view(
            &device,
            &queue,
            &mut encoder,
            &view,
            &list,
            &textures,
            Some(wgpu::Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            }),
            MAX_QUADS_PER_BATCH,
        )
        .expect("直绘");
    queue.submit(Some(encoder.finish()));
    let px_direct = read_target(&device, &queue, &target);
    assert_eq!(px_host.len(), px_direct.len(), "双路径尺寸一致");
    assert_eq!(
        px_host, px_direct,
        "宿主离屏与直绘逐位全等（HUD 首帧 12 quads·CAM-CONSOLE 基线）"
    );
    println!(
        "HOST-CHAIN-DUAL quads={} coverage={} sha256={}",
        proof.quads,
        proof.coverage,
        hex(&sha256(&px_host))
    );
}

// （2026-12-07 架构刀 R4：原「⑤ 世界接缝预留面」验收段随接缝面整体销账——
// 旧 `WorldRuntime`/`TickConsumer`/`world_tick`/`world_ticks` 产品调用点为
// 0，世界驱动只剩 `world_tick_frame` 单泵；Live 纪律（逐帧
// `session_phase==WaitWorld`）、拒绝面与收尾释放由 `runtime_assembly_e0231`
// 覆盖。计划：`.zcode/plans/refactor-arch-20261207.md` R4。）
