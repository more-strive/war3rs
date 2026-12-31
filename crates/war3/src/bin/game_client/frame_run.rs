//! 无头与窗口模式共用的 HUD 纹理缓存、帧记账和退出流程。

use std::time::Instant;

use war3::assetflow::decode_blp_bytes;
use war3::frame_driver::{FrameDriver, FrameInput};
use war3::game_hud::HudRuntime;
use war3::game_input::queue::BusLedgerRow;
use war3::game_session::{CommandResult, SessionCommand};
use war3::render::{rgba8_payload, DrawList};
use war3::world_events::ConsumerStatus;

use super::client_host::ClientHost;
use super::session_hud::{self, HudSessionLink};
use super::{EXIT_OK, EXIT_WORLD};

// ---------------------------------------------------------------------------
// HUD 纹理面（CPU 载荷缓存；GameHost::refresh_texture_cache 同形——表恒等
// 复用/表变全量重建/缺档 1×1 透明降级不静默）
// ---------------------------------------------------------------------------

#[derive(Default)]
pub(super) struct HudTextureCache {
    // R532：Art 可以指向地图自带图标。仅对单位图标使用嵌套档和后缀搜索。
    map_archive: Option<war3::mapload::MapArchive>,
    terrain: Option<(String, (u32, u32, Vec<u8>))>,
    unit_icons: std::collections::BTreeSet<String>,
    /// 表恒等键（DrawList.textures 路径序）。
    paths: Vec<String>,
    /// CPU 载荷（RGBA8）。
    pub(super) entries: Vec<(u32, u32, Vec<u8>)>,
    /// 重建代数（epoch 单调）。
    pub(super) epoch: u64,
}

impl HudTextureCache {
    pub(super) fn with_map_assets(
        mut map: Option<war3::mapload::MapArchive>,
        table: &war3::objtxt::TxtObjectTable,
    ) -> Self {
        // E-0333 +0x17c 地形源。排除开局前的 Preview 图及编辑器标记。
        let terrain = map.as_mut().and_then(|archive| {
            war3::glue::mapinfo::MINIMAP_PREVIEW_CANDIDATES
                .into_iter()
                .filter(|name| war3::menuflow::minimap::is_map_bottom_entry(name))
                .find_map(|name| {
                    let bytes = archive.read(name.as_bytes()).ok()?;
                    let (w, h, bgra) =
                        war3::menuflow::minimap::decode_minimap_image(name, &bytes).ok()?;
                    Some((
                        format!(
                            "{}{name}",
                            war3::menuflow::minimap::MINIMAP_TEXTURE_KEY_PREFIX
                        ),
                        (w, h, war3::render::bgra_to_rgba(&bgra)),
                    ))
                })
        });
        Self {
            terrain,
            map_archive: map,
            unit_icons: table
                .ids()
                .filter_map(|id| table.art(id))
                .map(str::to_owned)
                .collect(),
            ..Self::default()
        }
    }

    /// E-0333 R469 两锚统一转为左上原点，绘制和输入共享可见区域。
    fn map_rect(&self, hud: &HudRuntime) -> Option<[f32; 4]> {
        self.terrain.as_ref()?;
        if !hud.snapshot().phase.is_in_game() {
            return None;
        }
        let ctx = hud.asset_context();
        Some(
            war3::game_hud::minimap::interaction::MinimapScreenRect::from_host(
                ctx.width as f32,
                ctx.height as f32,
            )
            .rect(),
        )
    }

    /// E-0333：窗口 y 向下，局部 v 从绘制框底边向上增长。
    pub(super) fn map_uv(&self, hud: &HudRuntime, [x, y]: [f32; 2]) -> Option<[f32; 2]> {
        use war3::game_hud::minimap::dispatch::{norm_u, norm_v, NormBox};
        use war3::glue::mousehit::{rect_contains, HitRect};
        let [x0, top, x1, bottom] = self.map_rect(hud)?;
        let rect = HitRect {
            x0,
            x1,
            y0: top,
            y1: bottom,
        };
        if x1 <= x0 || bottom <= top || !rect_contains(&rect, x, y) {
            return None;
        }
        let bounds = NormBox {
            x0,
            x1,
            y0: bottom,
            y1: top,
        };
        Some([norm_u(x, &bounds), norm_v(y, &bounds)])
    }

    pub(super) fn append_map(&self, hud: &HudRuntime, list: &mut DrawList) {
        let (Some(dst), Some((key, _))) = (self.map_rect(hud), &self.terrain) else {
            return;
        };
        let texture = list.textures.len() as u32;
        list.textures.push(key.clone());
        list.texture_flags.push(0x11);
        list.texture_modes.push(0);
        list.quads.push(war3::render::frameui::DrawQuad {
            dst,
            uv: [0., 0., 1., 1.],
            uv_corners: None,
            texture,
            color: [1.; 4],
            frame_alpha: 1.,
            z: None,
        });
    }

    /// E-0252 FUN_6f6fe6d0 去扩展名后按 .tga / .blp 查找，E-0098 地图优先。
    /// 缓存命中成员字节，避免 resolve_texture_path 成功后重复解压。
    fn read_icon(&mut self, hud: &mut HudRuntime, path: &str) -> Option<(String, Vec<u8>)> {
        let mut bytes = None;
        let mut probe = |name: &str| -> std::io::Result<Vec<u8>> {
            let embedded = self
                .map_archive
                .as_mut()
                .and_then(|map| map.read(name.as_bytes()).ok());
            bytes = Some(match embedded {
                Some(raw) => raw,
                None => hud.read_texture_bytes(name)?,
            });
            // ModelSource::exists 只消费成功位，字节留给本次解码。
            Ok(Vec::new())
        };
        let resolved = war3::render::terrain_model_load::resolve_texture_path(&mut probe, path)?;
        Some((resolved, bytes?))
    }

    /// 表恒等→复用；表变/空→全量重建+epoch+1（降级行结构化打印）。
    pub(super) fn refresh(&mut self, hud: &mut HudRuntime, list: &DrawList) {
        if self.paths == list.textures && !self.entries.is_empty() {
            return;
        }
        let mut entries = Vec::with_capacity(list.textures.len());
        for path in &list.textures {
            // 产品内建纯色载体（SELINFO-PORTRAIT-FACE-W：肖像双条条带——
            // LMCREATE-W 先例同族）：1×1 不透明白载荷＝顶点色承载底色的采样
            // 源；缺档降级透明档不适用于载体（transparent 载荷会把条块画
            // 没），混合档由 texture_modes 的 SOLID_FILL_BLEND_MODE 承载。
            if path == war3::render::frameui::SOLID_WHITE_TEX_KEY {
                entries.push((1, 1, vec![255, 255, 255, 255]));
                continue;
            }
            if let Some((_, image)) = self.terrain.as_ref().filter(|(key, _)| key == path) {
                entries.push(image.clone());
                continue;
            }
            let entry = (|| -> Option<(u32, u32, Vec<u8>)> {
                let raw = if self.unit_icons.contains(path) {
                    let (resolved, raw) = self.read_icon(hud, path)?;
                    if resolved.ends_with(".tga") {
                        let img = war3::tga::decode(&raw).ok()?;
                        return Some((
                            img.width as u32,
                            img.height as u32,
                            war3::render::bgra_to_rgba(&img.bgra),
                        ));
                    }
                    raw
                } else {
                    hud.read_texture_bytes(path).ok()?
                };
                let surface = decode_blp_bytes(&raw, 0).ok()?;
                let payload = rgba8_payload(&surface.pixels, 0).ok()?;
                Some((surface.width, surface.height, payload))
            })();
            match entry {
                Some(e) => entries.push(e),
                None => {
                    println!("TEXTURE-DEGRADED path={path} fallback=1x1-transparent");
                    entries.push((1, 1, vec![0, 0, 0, 0]));
                }
            }
        }
        self.paths = list.textures.clone();
        self.entries = entries;
        self.epoch += 1;
    }
}

// ---------------------------------------------------------------------------
// 运行记账与收尾
// ---------------------------------------------------------------------------

/// 帧循环累计（SUMMARY 数据源）。
#[derive(Debug, Clone, Default)]
pub(super) struct Tally {
    pub(super) frames: u64,
    game_ticks: u32,
    pub(super) last_quads: usize,
    pub(super) presented: u64,
    live_violations: u32,
    pub(super) exit_reason: &'static str,
}

/// 本地命令回流、单帧驱动及 `WaitWorld` 相位审计。
pub(super) fn push_frame_audited(
    driver: &mut FrameDriver<ClientHost>,
    mut input: FrameInput,
    tally: &mut Tally,
) {
    if input.outbox_flush.is_none() {
        input.outbox_flush = super::local_match::command_flush(driver.chain());
    }
    let report = driver.push_frame(input);
    if report.session_phase != war3::glue::ingame::Phase::WaitWorld {
        println!(
            "LIVE-DISCIPLINE-VIOLATION frame={} session_phase={:?}",
            report.frame, report.session_phase
        );
        tally.live_violations += 1;
    }
    if let Some(drive) = &report.drive {
        tally.game_ticks += drive.cause.game_ticks;
    }
    tally.frames += 1;
}

/// 退出链+PLAYABILITY+SUMMARY（双模式共用尾段；码 0/7）。
pub(super) fn finish_run(
    driver: &mut FrameDriver<ClientHost>,
    hud: &mut HudRuntime,
    tally: &Tally,
    adapter: &str,
    started: Instant,
    local_slot: i32,
) -> i32 {
    match driver
        .chain_mut()
        .session_mut()
        .submit(SessionCommand::ExitToMenu)
    {
        CommandResult::Exited(phases) => {
            println!(
                "EXITED phases={} chain_phase={:?}",
                phases.len(),
                driver.chain().chain_phase()
            );
        }
        other => {
            println!("EXIT-UNEXPECTED result={other:?}");
            return EXIT_WORLD;
        }
    }
    let audit = driver.chain().playability();
    let pending = audit
        .game_tick_consumers
        .iter()
        .filter(|e| e.status == ConsumerStatus::Pending)
        .count();
    let unsupported = audit
        .game_tick_consumers
        .iter()
        .filter(|e| e.status == ConsumerStatus::Unsupported)
        .count();
    let closed = audit
        .game_tick_consumers
        .iter()
        .filter(|e| e.status == ConsumerStatus::Closed)
        .count();
    println!(
        "PLAYABILITY playable={} closed={} pending={} unsupported={} gaps={}",
        audit.playable(),
        closed,
        pending,
        unsupported,
        audit.missing_inputs.len()
    );
    // 输入环消费记账（总线 ledger 单一源；P1 客户端窗口输入面）。
    let ledger = driver.chain().input_bus().ledger();
    let inputs_pushed = ledger
        .iter()
        .filter(|r| !matches!(r, BusLedgerRow::TickRead { .. }))
        .count();
    let input_notes = ledger
        .iter()
        .filter(|r| matches!(r, BusLedgerRow::Noted { .. }))
        .count();
    let pause_outbound = ledger
        .iter()
        .filter(|r| matches!(r, BusLedgerRow::OutboundEnqueued { .. }))
        .count();
    // 退出后 HUD 快照（ctor 四帧照发口径——库内已知行为，退出段照常投影）。
    // 会话→HUD 接线三腿（W2 班线F）：相位快照→资源读数→结果码投影→发射级
    // （HUD-SESSION-W：缺省域=发射显式输入域未收口=零发射记录如实）。
    let (list, stats) = {
        let domain = session_hud::domain_snapshot(
            &driver.chain().world_state(),
            &session_hud::domain_slots(local_slot, None),
        );
        let mut link = HudSessionLink::new(local_slot);
        let wiring = link.apply(hud, driver.chain().session(), &domain);
        println!("{}", session_hud::wiring_line(&wiring));
        let emission = link.emit(&session_hud::EmissionInputs::absent());
        println!("{}", session_hud::emission_line(&emission));
        hud.first_frame()
    };
    println!(
        "SUMMARY frames={} game_ticks={} game_ticks_pumped={} hud_refresh_notices={} hud_quads={} hud_textures={} presented={} live_violations={} inputs_pushed={} input_notes={} pause_outbound={} elapsed_ms={} adapter={} exit={}",
        tally.frames,
        tally.game_ticks,
        driver.host().game_ticks_pumped,
        driver.host().hud_refreshes,
        if tally.last_quads > 0 { tally.last_quads } else { stats.quads },
        stats.textures.len(),
        tally.presented,
        tally.live_violations,
        inputs_pushed,
        input_notes,
        pause_outbound,
        started.elapsed().as_millis(),
        adapter,
        tally.exit_reason,
    );
    let _ = list; // 退出段 DrawList 已产（结构面）；呈现归对局帧路径。
    EXIT_OK
}
