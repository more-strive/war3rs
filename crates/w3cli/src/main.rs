//! w3cli —— war3rs 命令行工具集
//!
//! 模块划分（一个命令域一个文件，main 只做分发）：
//! [`mpq`]（归档读取）｜[`map`]（地图段结构化 dump）｜[`map_render`]（俯视图）｜
//! [`objdata`]（对象合并）｜[`jass`]（脚本检查/执行）｜[`coverage`]（真图
//! native 覆盖率剖面）｜[`sim`]（无头对局/录像）｜
//! [`bake`]（地形底图）｜[`render`]（无头出帧/实时观战）｜
//! [`art`]（游戏资产抽取）｜[`mdx`]（MDX 模型结构走读）｜[`blp`]（BLP 贴图体检）｜
//! [`audio`]（WAV/MP3 声音体检）｜
//! [`png`]（PNG 写盘小工具）。
//! `client`/`watch` 的客户端组装层在 `w3game`（本 crate 只留胶水）。

mod art;
mod audio;
mod bake;
mod blp;
mod cli;
mod coverage;
mod desync;
mod jass;
mod map;
mod map_render;
mod mdx;
mod mpq;
mod objdata;
mod png;
mod props;
mod render;
mod sim;
mod terrain3d;
#[cfg(feature = "window")]
mod view;

use clap::Parser;
use cli::{AudioCmd, BlpCmd, Cli, Command, MapCmd, MdxCmd, MpqCmd};

fn main() {
    if let Err(e) = run() {
        eprintln!("错误: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    match Cli::parse().command {
        Command::TickBench {
            map,
            game,
            warmup,
            ticks,
            out,
        } => {
            let default_game = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../testdata/WarcraftIIIFrozenThrone");
            w3cli::benchmark::run(
                map.as_deref(),
                game.as_deref().unwrap_or(&default_game),
                warmup,
                ticks,
                &out,
            )
        }
        Command::Mpq { cmd } => match cmd {
            MpqCmd::Info { archive } => mpq::info(&archive),
            MpqCmd::List { archive, blocks } => mpq::list(&archive, blocks),
            MpqCmd::Extract { archive, name, out } => mpq::extract(&archive, &name, out),
            MpqCmd::Unpack { archive, out } => mpq::unpack(&archive, out),
            MpqCmd::Blp { archive, name, out } => mpq::blp_to_png(&archive, &name, out),
        },
        Command::Ledger { file } => {
            let text = std::fs::read_to_string(&file)
                .map_err(|e| format!("读台账 {}: {e}", file.display()))?;
            print!(
                "{}",
                w3cli::ledger::render(&w3cli::ledger::summarize(&text))
            );
            Ok(())
        }
        Command::Map { cmd } => match cmd {
            MapCmd::Load { archive } => map::load(&archive),
            MapCmd::Info { archive } => map::info(&archive),
            MapCmd::Terrain { archive } => map::terrain(&archive),
            MapCmd::Pathing { archive } => map::pathing(&archive),
            MapCmd::Objects { archive, top } => map::objects(&archive, top),
            MapCmd::Shadow { archive } => map::shadow(&archive),
            MapCmd::Minimap { archive } => map::minimap(&archive),
            MapCmd::Render { archive, out, size } => map_render::run(&archive, out, size),
            MapCmd::ObjData { archive, file, top } => map::objdata(&archive, &file, top),
            MapCmd::Render3d {
                archive,
                out,
                size,
                yaw,
                pitch,
                scale,
                center,
                game,
                time,
                no_blend,
                no_shadows,
                fog,
                no_fog,
                no_doodads,
                no_water_tex,
                no_mip,
                no_cliffs,
            } => terrain3d::run(
                &archive,
                out,
                size,
                yaw,
                pitch,
                scale,
                center.and_then(|v| match v[..] {
                    [x, y] => Some([x, y]),
                    _ => None,
                }),
                game.as_deref(),
                !no_doodads,
                time,
                !no_blend,
                !no_shadows,
                fog,
                !no_fog,
                !no_water_tex,
                !no_mip,
                !no_cliffs,
            ),
        },
        Command::Sim {
            max_ticks,
            save_replay,
            checkpoint_every,
        } => sim::run(max_ticks, save_replay.as_deref(), checkpoint_every),
        Command::Replay { file, map, game } => {
            w3cli::replay::replay_run(&file, map.as_deref(), game.as_deref())
        }
        Command::Desync { a, b } => desync::run(&a, &b),
        Command::Bake {
            archive,
            out,
            px_per_tile,
            game,
        } => bake::run(&archive, out, px_per_tile, game.as_deref()),
        Command::Render {
            ticks,
            every,
            out,
            player,
            width,
            height,
            scale,
            art,
            three_d,
            game,
            yaw,
            pitch,
            no_units,
            map,
        } => match (three_d, game.as_deref()) {
            (true, Some(game)) => {
                let stats = w3cli::render3d::run(
                    ticks,
                    every,
                    &out,
                    player,
                    [width, height],
                    scale.unwrap_or(0.0),
                    game,
                    yaw,
                    pitch,
                    !no_units,
                    map.as_deref(),
                )?;
                println!("统计     : {stats:?}");
                Ok(())
            }
            (true, None) => Err("render --3d 需要 --game <安装目录>".into()),
            _ => render::run(
                ticks,
                every,
                &out,
                player,
                [width, height],
                scale,
                art.as_deref(),
            ),
        },
        #[cfg(feature = "window")]
        Command::View {
            archive,
            game,
            px_per_tile,
            width,
            height,
            scale,
            shot,
            shot_after,
        } => view::run(
            &archive,
            game.as_deref(),
            px_per_tile,
            [width as f32, height as f32],
            scale,
            shot,
            shot_after,
        ),
        #[cfg(feature = "window")]
        Command::Watch {
            map,
            addr,
            name,
            width,
            height,
            scale,
            shot,
            shot_after,
            demo,
            spectate,
            art,
            flat_units,
            flat_terrain,
        } => render::watch_run(
            map.as_deref(),
            w3game::window::WatchArgs {
                map: None,
                addr,
                name,
                viewport: [width as f32, height as f32],
                scale,
                shot: shot.map(|path| w3render::app::ShotPlan {
                    at: shot_after,
                    path,
                }),
                demo,
                spectate,
                // R7 成品图由 watch_run 按 --art+--map 双全预烘焙回填
                terrain_image: None,
                // GPU 3D 供给同款由 watch_run 回填（--flat-terrain 关）
                terrain3d: None,
            },
            art.as_deref(),
            !flat_units,
            !flat_terrain,
        ),
        Command::Serve {
            addr,
            replay_dir,
            ledger,
            spectate_delay,
            map,
            game,
            assisted,
            solo,
            tick_ms,
            burst,
        } => {
            // ADR-0010：--map 给出则组装真图脚本对局（构造器在模拟线程内
            // 执行装载——w3net 不依赖 w3bridge，组装函数在 w3cli::serve）
            // solo（轨道⑩ S1）：组装回执经 channel 交驱动线程（tenhumans
            // 同款出队；驱动器见 w3cli::solo）
            let (solo_tx, solo_rx) = std::sync::mpsc::channel::<w3cli::serve::ScriptedServeInfo>();
            let make: Option<Box<dyn FnOnce() -> w3server::Match + Send>> = map.map(|m| {
                let game_dir = game.unwrap_or_else(|| {
                    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                        .join("../../testdata/WarcraftIIIFrozenThrone")
                });
                let solo_tx = if solo { Some(solo_tx.clone()) } else { None };
                // 辅助链只在诊断时显式启用，默认不迁移归属、不覆盖玩家命令。
                // 默认（assisted=false）走**裸组装**（180 刀翻转）：不注入
                // `-ap`——模式选择交给真人聊天（173/176/180 链闭环：真客户端
                // 自打 -ap → 酒馆 BuyItem 选人）。诊断链维持注入 + 英雄进场。
                // solo 与裸组装同基（模式/选人全走真人/bot 聊天路径）。
                Box::new(move || {
                    let built = if assisted {
                        w3cli::serve::scripted_match_opts(&m, &game_dir, true)
                    } else {
                        w3cli::serve::scripted_match_raw(&m, &game_dir)
                    };
                    match built {
                        Ok(Some((m, info))) => {
                            if let Some(tx) = solo_tx {
                                let _ = tx.send(info);
                            }
                            m
                        }
                        Ok(None) => panic!("地图不存在：{}", m.display()),
                        Err(e) => panic!("脚本对局组装失败：{e}"),
                    }
                }) as Box<dyn FnOnce() -> w3server::Match + Send>
            });
            // 单人驱动线程（轨道⑩ S1）：std 线程 + 自有 current_thread
            // runtime（156 intapi host 先例——对调用方上下文无要求）。
            // **先连后等**（第二百三十七刀，座位竞速修复）：connect_bots
            // 的 100ms 重试兜住「监听未起」连接拒绝窗——bots 在 accept
            // 开启瞬间落座 0..8，真人后连必得第 10 座。旧序（先等组装
            // 回执再连）留出 listen→组装完成的 ~25s 竞速窗，真人先连
            // 会抢走 bot 座位（E1 实证：人类得座 0 → 6/9 bot 错位失
            // 驱动）。终局后驱动器退出、服务器继续服务（人类客户端
            // 还在看结算）
            if solo {
                let addr_s = addr.clone();
                std::thread::Builder::new()
                    .name("solo-driver".into())
                    .spawn(move || {
                        let rt = match tokio::runtime::Builder::new_current_thread()
                            .enable_all()
                            .build()
                        {
                            Ok(rt) => rt,
                            Err(e) => {
                                eprintln!("单人驱动器：runtime 构建失败：{e}");
                                return;
                            }
                        };
                        let opts = w3cli::solo::SoloOpts::default();
                        let mut bots = match rt.block_on(w3cli::solo::connect_bots(
                            &addr_s,
                            opts.bots,
                            opts.connect_timeout,
                        )) {
                            Ok(b) => b,
                            Err(e) => {
                                eprintln!("单人驱动器退出：{e}");
                                return;
                            }
                        };
                        let info = match solo_rx.recv_timeout(std::time::Duration::from_secs(300)) {
                            Ok(info) => info,
                            Err(_) => {
                                eprintln!("单人驱动器：组装回执 5 分钟内未送达，退出");
                                return;
                            }
                        };
                        match rt.block_on(w3cli::solo::drive_with(&mut bots, &info.world, &opts)) {
                            Ok(o) => eprintln!(
                                "单人驱动器：终局 winner={:?} tick={}（bot 令 {}）",
                                o.winner, o.end_tick, o.sent
                            ),
                            Err(e) => eprintln!("单人驱动器退出：{e}"),
                        }
                    })
                    .expect("单人驱动线程应可起");
            }
            w3net::run_blocking_with_sim(
                &addr,
                replay_dir,
                ledger,
                spectate_delay,
                tick_ms,
                burst,
                make,
            )
            .map_err(Into::into)
        }
        #[cfg(feature = "intapi")]
        Command::Intapi {
            addr,
            map,
            game,
            heroes,
            tick_ms,
            burst,
            lobby,
            gs_id,
            room_key,
            internal_key,
            replay_dir,
        } => {
            let addr: std::net::SocketAddr = addr.parse().map_err(|e| format!("addr 解析：{e}"))?;
            w3cli::intapi_serve::run(w3cli::intapi_serve::IntapiCli {
                addr,
                game,
                map,
                heroes,
                tick_ms,
                burst,
                lobby,
                gs_id,
                room_key: w3cli::intapi_serve::parse_hex_key(&room_key)?,
                internal_key: w3cli::intapi_serve::parse_hex_key(&internal_key)?,
                replay_dir,
                on_bound: None,
            })
            .map_err(Into::into)
        }
        Command::Client {
            addr,
            name,
            watch,
            spectate,
            seconds,
        } => {
            let mode = if spectate {
                w3game::ClientMode::Spectate
            } else if watch {
                w3game::ClientMode::Watch
            } else {
                w3game::ClientMode::Play
            };
            w3game::run_headless(&addr, &name, mode, seconds)
        }
        Command::Objdata {
            game,
            map,
            kind,
            ids,
            top,
        } => objdata::run(&game, &map, &kind, &ids, top),
        Command::Jass {
            path,
            name,
            game,
            run,
        } => jass::run(&path, &name, game.as_deref(), run.as_deref()),
        Command::Coverage {
            archive,
            game,
            chat,
            ticks,
            top,
            out,
        } => coverage::run(&archive, &game, &chat, ticks, top, out.as_deref()),
        Command::Mdx { cmd } => match cmd {
            MdxCmd::Info {
                file,
                game,
                name,
                sequences,
            } => mdx::info(file.as_deref(), game.as_deref(), name.as_deref(), sequences),
            MdxCmd::Scan {
                game,
                filter,
                limit,
            } => mdx::scan(&game, &filter, limit),
            MdxCmd::Render {
                file,
                game,
                name,
                unit,
                out,
                size,
                yaw,
                pitch,
                team,
                no_shade,
                double_sided,
                only_geoset,
                no_billboard,
                no_fx,
                sequence,
                time,
            } => mdx::render(
                file.as_deref(),
                game.as_deref(),
                name.as_deref(),
                unit.as_deref(),
                &out,
                size,
                yaw,
                pitch,
                team,
                !no_shade,
                double_sided,
                only_geoset,
                !no_billboard,
                !no_fx,
                sequence.as_deref(),
                time,
            ),
        },
        Command::Blp { cmd } => match cmd {
            BlpCmd::Info {
                file,
                game,
                name,
                out,
            } => blp::info(
                file.as_deref(),
                game.as_deref(),
                name.as_deref(),
                out.as_deref(),
            ),
            BlpCmd::Scan {
                game,
                filter,
                limit,
                no_decode,
            } => blp::scan(&game, &filter, limit, !no_decode),
        },
        Command::Audio { cmd } => match cmd {
            AudioCmd::Info { file, game, name } => {
                audio::info(file.as_deref(), game.as_deref(), name.as_deref())
            }
            AudioCmd::Scan {
                game,
                filter,
                limit,
                decode,
            } => audio::scan(&game, &filter, limit, decode),
        },
    }
}
