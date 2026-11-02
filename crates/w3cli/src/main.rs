//! w3cli —— war3rs 命令行工具集
//!
//! M0：`mpq info|list|extract|unpack`，服务于 MPQ 读取链路的人工验收与调试。

use clap::{Parser, Subcommand};
use std::collections::HashMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use w3mpq::VirtualFileSystem as _;
use w3mpq::{Archive, MpqError};

#[derive(Parser)]
#[command(name = "w3cli", version, about = "war3rs 工具集")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// MPQ 归档检查与读取
    Mpq {
        #[command(subcommand)]
        cmd: MpqCmd,
    },
    /// 地图结构化解析（w3i/w3e/wpm）
    Map {
        #[command(subcommand)]
        cmd: MapCmd,
    },
    /// 无头对局：自制单路 3v3，机器人打完一局（含迷雾泄漏自检）
    Sim {
        /// 对局 tick 上限（20Hz，防挂死）
        #[arg(long, default_value_t = 60_000)]
        max_ticks: u32,
        /// 录像输出路径（写完后立刻读回并重放自校验）
        #[arg(long)]
        save_replay: Option<PathBuf>,
        /// 哈希检查点间隔（tick，0 = 关闭；设 1 可把 bug 钉到单 tick）
        #[arg(long, default_value_t = w3server::HASH_CHECKPOINT_EVERY)]
        checkpoint_every: u32,
    },
    /// 校验录像：在全新世界上重放，逐检查点比对哈希（分叉即非零退出）
    Replay {
        /// 录像文件（.w3r）
        file: PathBuf,
    },
    /// 起服务端：TCP 长度前缀传输，20Hz 推送按迷雾过滤的快照（Ctrl-C 退出）
    Serve {
        /// 监听地址
        #[arg(long, default_value = "127.0.0.1:7777")]
        addr: String,
        /// 录像输出目录（对局结束时写 .w3r；不填则不落盘）
        #[arg(long)]
        replay_dir: Option<PathBuf>,
    },
    /// 真客户端：连上服务器，用只读视图驱动机器人打一局（Bevy 客户端的无头前身）
    Client {
        /// 服务器地址
        #[arg(long, default_value = "127.0.0.1:7777")]
        addr: String,
        /// 昵称
        #[arg(long, default_value = "w3cli")]
        name: String,
        /// 只观战不发命令
        #[arg(long)]
        watch: bool,
        /// 最长运行秒数
        #[arg(long, default_value_t = 120)]
        seconds: u64,
    },
    /// 地形底图烘焙：w3e → PNG（只依赖必需段，保护图也能出图）
    Bake {
        /// 地图归档（.w3x/.w3m）
        archive: PathBuf,
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// 每地块像素数（8 → 128×128 的地图得 1024²）
        #[arg(long, default_value_t = 8)]
        px_per_tile: u32,
        /// 游戏安装目录：给出则铺真地形贴图（Terrain.slk + 地形 BLP），
        /// 缺图的地表自动回退程序配色
        #[arg(long)]
        game: Option<PathBuf>,
    },
    /// 无头渲染：跑一局并把指定 tick 的画面写成 PNG 序列（无需 GPU/窗口）
    Render {
        /// 对局 tick 上限
        #[arg(long, default_value_t = 600)]
        ticks: u32,
        /// 每 N tick 落一帧
        #[arg(long, default_value_t = 20)]
        every: u32,
        /// 输出目录（帧名 frame_0001.png）
        #[arg(short, long)]
        out: PathBuf,
        /// 视角玩家（0..5；决定看得到什么）
        #[arg(long, default_value_t = 0)]
        player: u8,
        #[arg(long, default_value_t = 960)]
        width: u32,
        #[arg(long, default_value_t = 540)]
        height: u32,
        /// 缩放（像素/世界单位；缺省让整张图入画）
        #[arg(long)]
        scale: Option<f32>,
        /// 游戏安装目录：从 war3.mpq 等抽单位图标做美术（缺省色块）
        #[arg(long)]
        art: Option<PathBuf>,
    },
    /// 实时观战：连服务器开窗口看对局（需 --features window，先起 serve）
    #[cfg(feature = "window")]
    Watch {
        /// 服务器地址
        #[arg(long, default_value = "127.0.0.1:7777")]
        addr: String,
        /// 昵称
        #[arg(long, default_value = "w3cli-watch")]
        name: String,
        #[arg(long, default_value_t = 1280)]
        width: u32,
        #[arg(long, default_value_t = 720)]
        height: u32,
        /// 初始缩放（像素/世界单位；缺省 0.5，约 2560 世界单位满屏）
        #[arg(long)]
        scale: Option<f32>,
        /// 无人值守：开窗 N 秒后截图到该路径并退出（验收窗口渲染用）
        #[arg(long)]
        shot: Option<PathBuf>,
        /// 截图前等待的秒数（默认 3：留出连上服务器并跑起来的时间）
        #[arg(long, default_value_t = 3.0)]
        shot_after: f32,
        /// 无人值守演示：自动选中英雄并向东发一条移动命令。
        /// 没有人在键盘前时用它验证"点击 → 命令 → 服务器 → 画面"整条链路
        #[arg(long)]
        demo: bool,
        /// 游戏安装目录：从 war3.mpq 等抽单位图标做美术（缺省色块）
        #[arg(long)]
        art: Option<PathBuf>,
    },
    /// 对象数据合并：游戏 SLK 底表 × 地图修改表（需游戏安装目录）
    Objdata {
        /// 游戏安装目录（含 war3.mpq 等）
        #[arg(long)]
        game: PathBuf,
        /// 地图归档
        #[arg(long)]
        map: PathBuf,
        /// 对象类别：ability/unit/item/destructable/doodad/buff/upgrade
        #[arg(long, default_value = "ability")]
        kind: String,
        /// 只看这些对象 id（如 Aamk、B005）
        #[arg(long = "id")]
        ids: Vec<String>,
        /// 样例对象数
        #[arg(long, default_value_t = 8)]
        top: usize,
    },
    /// JASS 脚本检查：解析 .j 文件或地图里的脚本，报诊断/打印统计
    Jass {
        /// 脚本文件（.j/.ai）或地图/MPQ 归档（读归档内脚本）
        path: PathBuf,
        /// 归档内脚本名（path 是归档时用，默认地图主脚本）
        #[arg(long, default_value = "war3map.j")]
        name: String,
        /// 游戏安装目录：给出则做类型检查（.j 配 common.j+Blizzard.j 前奏，
        /// .ai 配 common.j+common.ai；缺省只做语法层）
        #[arg(long)]
        game: Option<PathBuf>,
        /// 装载后执行的入口函数（--game 时生效：先全局初始化，再调它；
        /// 如 InitBlizzardGlobals / war3map.j 的 main）
        #[arg(long, requires = "game")]
        run: Option<String>,
    },
}

#[derive(Subcommand)]
enum MapCmd {
    /// 整图装载清单（一次装载全部段并汇总；保护图缺席段如实标注）
    Load { archive: PathBuf },
    /// war3map.w3i：地图信息、玩家、势力
    Info { archive: PathBuf },
    /// war3map.w3e：地形统计
    Terrain { archive: PathBuf },
    /// war3map.wpm：寻路图统计
    Pathing { archive: PathBuf },
    /// war3map.doo + units.doo：地图实体统计
    Objects {
        archive: PathBuf,
        #[arg(short, long, default_value_t = 15)]
        top: usize,
    },
    /// war3map.shd：静态阴影统计
    Shadow { archive: PathBuf },
    /// war3map.mmp：小地图图标（商店/金矿/出生点）
    Minimap { archive: PathBuf },
    /// 渲染俯视图 PNG（地形/水/阴影/禁走/树木/出生点叠加）
    Render {
        archive: PathBuf,
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// 输出边长（像素）
        #[arg(short, long, default_value_t = 512)]
        size: u32,
    },
    /// 对象修改表（w3a/w3b/w3d/w3u/w3t…）：自定义对象/字段统计
    ObjData {
        archive: PathBuf,
        /// 归档内文件名
        #[arg(short, long, default_value = "war3map.w3a")]
        file: String,
        #[arg(short, long, default_value_t = 10)]
        top: usize,
    },
}

#[derive(Subcommand)]
enum MpqCmd {
    /// 显示归档头部信息
    Info { archive: PathBuf },
    /// 列出归档内文件（--blocks 按块表原始列出）
    List {
        archive: PathBuf,
        #[arg(long)]
        blocks: bool,
    },
    /// 提取单个文件（缺省 -o 时写 stdout）
    Extract {
        archive: PathBuf,
        name: String,
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
    /// 解包全部文件到目录（默认 <归档名>_unpacked）
    Unpack {
        archive: PathBuf,
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
    /// BLP 贴图 → PNG（看一眼 MPQ 里的贴图长什么样）
    Blp {
        archive: PathBuf,
        name: String,
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
}

fn main() {
    if let Err(e) = run() {
        eprintln!("错误: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    match Cli::parse().command {
        Command::Mpq { cmd } => match cmd {
            MpqCmd::Info { archive } => info(&archive),
            MpqCmd::List { archive, blocks } => list(&archive, blocks),
            MpqCmd::Extract { archive, name, out } => extract(&archive, &name, out),
            MpqCmd::Unpack { archive, out } => unpack(&archive, out),
            MpqCmd::Blp { archive, name, out } => blp_to_png(&archive, &name, out),
        },
        Command::Map { cmd } => match cmd {
            MapCmd::Load { archive } => map_load(&archive),
            MapCmd::Info { archive } => map_info(&archive),
            MapCmd::Terrain { archive } => map_terrain(&archive),
            MapCmd::Pathing { archive } => map_pathing(&archive),
            MapCmd::Objects { archive, top } => map_objects(&archive, top),
            MapCmd::Shadow { archive } => map_shadow(&archive),
            MapCmd::Minimap { archive } => map_minimap(&archive),
            MapCmd::Render { archive, out, size } => map_render(&archive, out, size),
            MapCmd::ObjData { archive, file, top } => map_objdata(&archive, &file, top),
        },
        Command::Sim {
            max_ticks,
            save_replay,
            checkpoint_every,
        } => sim_run(max_ticks, save_replay.as_deref(), checkpoint_every),
        Command::Replay { file } => replay_run(&file),
        Command::Bake {
            archive,
            out,
            px_per_tile,
            game,
        } => bake_run(&archive, out, px_per_tile, game.as_deref()),
        Command::Render {
            ticks,
            every,
            out,
            player,
            width,
            height,
            scale,
            art,
        } => render_run(
            ticks,
            every,
            &out,
            player,
            [width, height],
            scale,
            art.as_deref(),
        ),
        #[cfg(feature = "window")]
        Command::Watch {
            addr,
            name,
            width,
            height,
            scale,
            shot,
            shot_after,
            demo,
            art,
        } => watch_run(
            &addr,
            &name,
            [width as f32, height as f32],
            scale,
            shot.map(|p| w3render::app::ShotPlan {
                at: shot_after,
                path: p,
            }),
            demo,
            art.as_deref(),
        ),
        Command::Serve { addr, replay_dir } => {
            w3net::run_blocking(&addr, replay_dir).map_err(Into::into)
        }
        Command::Client {
            addr,
            name,
            watch,
            seconds,
        } => client_run(&addr, &name, watch, seconds),
        Command::Objdata {
            game,
            map,
            kind,
            ids,
            top,
        } => objdata_run(&game, &map, &kind, &ids, top),
        Command::Jass {
            path,
            name,
            game,
            run,
        } => jass_run(&path, &name, game.as_deref(), run.as_deref()),
    }
}

/// JASS 脚本检查（w3jass 前端）：.j/.ai 直接读；归档则按名取成员（默认 war3map.j）。
/// 有诊断逐条打印（pjass 风格 行号+消息），全净则打印语料统计。
/// `--game` 给出时再做类型检查并装载执行（全局初始化 + 可选 `--run` 入口）
fn jass_run(
    path: &Path,
    name: &str,
    game: Option<&Path>,
    run: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let is_file = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("j") || e.eq_ignore_ascii_case("ai"));
    let src = if is_file {
        std::fs::read_to_string(path)?
    } else {
        let arc = Archive::open(path)?;
        let d = arc.read(name).map_err(|e| format!("读取 {name}: {e}"))?;
        String::from_utf8(d).map_err(|_| format!("{name} 非 UTF-8"))?
    };
    let prog = match w3jass::parse(&src) {
        Ok(p) => p,
        Err(diags) => {
            for d in &diags {
                eprintln!("{name}:{d}");
            }
            return Err(format!("{} 条语法诊断", diags.len()).into());
        }
    };
    let s = prog.stats();
    println!(
        "解析通过：类型 {} 原生 {} 函数 {} 全局 {} 局部 {} 语句 {}",
        s.types, s.natives, s.functions, s.globals, s.locals, s.stmts
    );

    if let Some(game) = game {
        let war3 = Archive::open(game.join("war3.mpq"))?;
        let ai_like = (is_file
            && path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("ai")))
            || name.ends_with(".ai");
        // 引擎装载顺序：.j 配 common.j+Blizzard.j；AI 脚本配 common.j+common.ai。
        // 目标本身就是前奏一员时（如直接查 Blizzard.j）跳过该前奏，否则自我重复定义
        let prelude_names: &[&str] = if ai_like {
            &["Scripts\\common.j", "Scripts\\common.ai"]
        } else {
            &["Scripts\\common.j", "Scripts\\Blizzard.j"]
        };
        let target_is = |pn: &str| {
            is_file
                && path
                    .file_name()
                    .is_some_and(|f| f.eq_ignore_ascii_case(pn.rsplit('\\').next().unwrap_or(pn)))
        };
        let mut unit: Vec<w3jass::Program> = Vec::new();
        let mut used = 0;
        for pn in prelude_names {
            if target_is(pn) {
                continue;
            }
            let d = war3.read(pn).map_err(|e| format!("读前奏 {pn}: {e}"))?;
            let src = String::from_utf8(d).map_err(|_| format!("{pn} 非 UTF-8"))?;
            unit.push(w3jass::parse(&src).map_err(|ds| format!("前奏 {pn} 语法诊断 {ds:?}"))?);
            used += 1;
        }
        unit.push(prog);
        let diags = w3jass::check(&unit);
        if diags.is_empty() {
            println!("类型检查通过（{used} 个前奏 + 目标）");
            // 装载执行：引擎行为 = 先全局初始化，再按需调入口函数
            let mut it = w3jassvm::Interp::new();
            it.load(&unit);
            it.init_globals()
                .map_err(|e| format!("全局初始化失败：{e}"))?;
            println!(
                "全局初始化完成：{} 个全局，原生调用 {} 次，燃料余 {}",
                it.stats().globals_init,
                it.stats().native_calls,
                it.fuel_remaining()
            );
            if let Some(entry) = run {
                it.call(entry)
                    .map_err(|e| format!("执行 {entry} 失败：{e}"))?;
                println!("执行 {entry} 完毕，燃料余 {}", it.fuel_remaining());
            }
            let top = it.top_natives(8);
            if !top.is_empty() {
                let fmt: Vec<String> = top.iter().map(|(n, c)| format!("{n}×{c}")).collect();
                println!("原生 top：{}", fmt.join("  "));
            }
        } else {
            let label = if is_file {
                path.display().to_string()
            } else {
                name.to_string()
            };
            for d in &diags {
                eprintln!("{label}:{d}");
            }
            return Err(format!("{} 条语义诊断", diags.len()).into());
        }
    }
    Ok(())
}

/// BLP → PNG：抽出来、解码 mip0、落盘。看美术资产最短路径
fn blp_to_png(
    archive: &Path,
    name: &str,
    out: Option<PathBuf>,
) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(archive)?;
    let bytes = arc.read_file(name)?;
    let tex = w3formats::blp::Blp::parse(&bytes)?.decode(0)?;
    let out = out.unwrap_or_else(|| {
        PathBuf::from(".w3cli-out").join(format!(
            "{}.png",
            name.rsplit(['\\', '/'])
                .next()
                .unwrap_or("blp")
                .trim_end_matches(".blp")
        ))
    });
    println!(
        "{name}: {}×{} {} → {}",
        tex.width,
        tex.height,
        match w3formats::blp::Blp::parse(&bytes)?.storage {
            w3formats::blp::BlpStorage::Jpeg => "JPEG",
            w3formats::blp::BlpStorage::Palette => "调色板",
        },
        out.display()
    );
    write_png(&out, tex.width, tex.height, &tex.rgba)?;
    Ok(())
}

fn info(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    let exists = arc.block_count()
        - arc
            .blocks()
            .filter(|b| b.flags & w3mpq::archive::FLAG_DELETE_MARKER != 0)
            .count();
    println!("归档       : {}", path.display());
    println!("MPQ 起点   : {:#x}", arc.mpq_offset());
    println!("格式       : v1（经典）");
    println!("扇区大小   : {} B", arc.sector_size());
    println!("哈希表     : {} 项", arc.hash_table_size());
    println!("块表       : {} 项（有效 {}）", arc.block_count(), exists);
    println!("声明大小   : {} B", arc.archive_size());
    println!(
        "(listfile) : {}",
        if arc.find("(listfile)").is_some() {
            "有"
        } else {
            "无（保护图？）"
        }
    );
    if arc.is_truncated() {
        println!(
            "⚠ 归档被截断（声明 {:#x} > 实际），部分文件不可读",
            arc.archive_size()
        );
    }
    Ok(())
}

fn list(path: &Path, blocks: bool) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    if blocks {
        for (i, b) in arc.blocks().enumerate() {
            let state = if b.flags & w3mpq::archive::FLAG_EXISTS == 0 {
                "缺失"
            } else if b.flags & w3mpq::archive::FLAG_DELETE_MARKER != 0 {
                "删除"
            } else {
                "有效"
            };
            println!(
                "#{i:4} [{state}] {:>10} -> {:<10} {:#010x} @{:#010x}",
                b.file_size, b.compressed_size, b.flags, b.file_position
            );
        }
        return Ok(());
    }
    for name in arc.file_names() {
        match arc.find(&name).and_then(|i| arc.block(i)) {
            Some(b) => println!("{:>10}  {:>10}  {}", b.file_size, b.compressed_size, name),
            None => println!("{:>10}  {:>10}  {}", "?", "?", name),
        }
    }
    Ok(())
}

fn extract(
    path: &Path,
    name: &str,
    out: Option<PathBuf>,
) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    let data = arc.read_file(name).map_err(|e| match e {
        MpqError::NotFound(_) => format!("{e}\n  提示: 用 `w3cli mpq list` 查看实际文件名"),
        other => other.to_string(),
    })?;
    match out {
        Some(p) => {
            if let Some(dir) = p.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&p, &data)?;
            println!("已写出 {} ({} B)", p.display(), data.len());
        }
        None => {
            std::io::stdout().write_all(&data)?;
            std::io::stdout().flush()?;
        }
    }
    Ok(())
}

/// map load：整图装载（w3map 聚合）+ 逐段清单
fn map_load(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    use w3map::SegmentState;
    let arc = Archive::open(path)?;
    let (map, report) = w3map::Map::load(&arc)?;

    let b = map.bounds();
    println!(
        "地图       : {}（作者：{}）",
        map.display_name(),
        map.display_author()
    );
    println!(
        "玩家/势力  : {} / {}",
        map.info.players.len(),
        map.info.forces.len()
    );
    println!(
        "地形       : {}×{} 地块，世界 [{:.0},{:.0}]~[{:.0},{:.0}]",
        map.terrain.tile_width(),
        map.terrain.tile_height(),
        b.left,
        b.bottom,
        b.right,
        b.top
    );
    if let Some(p) = &map.pathing {
        println!(
            "寻路       : {}×{} 格（可行走 {:.1}%）",
            p.width,
            p.height,
            p.walkable_ratio() * 100.0
        );
    }
    if let Some(d) = &map.doodads {
        println!("装饰物     : {} 个", d.doodads.len());
    }
    if let Some(u) = &map.units {
        println!("预置单位   : {} 个", u.units.len());
    }
    if let Some(m) = &map.minimap {
        println!("小地图     : {} 图标", m.icons.len());
    }
    if let Some(r) = &map.regions {
        println!("区域       : {} 个", r.regions.len());
    }
    let tables = [
        ("w3u", &map.objects.units),
        ("w3t", &map.objects.items),
        ("w3b", &map.objects.destructibles),
        ("w3d", &map.objects.doodads),
        ("w3a", &map.objects.abilities),
        ("w3h", &map.objects.buffs),
        ("w3q", &map.objects.upgrades),
    ];
    let present: Vec<String> = tables
        .iter()
        .filter_map(|(n, t)| {
            t.as_ref()
                .map(|t| format!("{n}({}+{})", t.original.len(), t.custom.len()))
        })
        .collect();
    if !present.is_empty() {
        println!("修改表     : {}（标准+自定义）", present.join(" "));
    }
    if !map.strings.is_empty() {
        println!("字符串表   : {} 条", map.strings.len());
    }

    println!();
    println!(
        "段清单     : {} 装载 / {} 缺席 / {} 损坏（共 {}）",
        report.loaded_count(),
        report.absent().len(),
        report.failures().len(),
        report.segments.len()
    );
    for (name, state) in &report.segments {
        match state {
            SegmentState::Loaded => println!("  ✓ {name}"),
            SegmentState::Absent => println!("  — {name}（缺席）"),
            SegmentState::Failed(why) => println!("  ✗ {name}：{why}"),
        }
    }
    Ok(())
}

fn map_info(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    let wts = match arc.read_file("war3map.wts") {
        Ok(data) => w3formats::wts::StringTable::parse(&data),
        Err(_) => w3formats::wts::StringTable::default(),
    };
    let m = w3formats::w3i::MapInfo::parse(&arc.read_file("war3map.w3i")?)?;
    let name = wts.resolve(&m.name);
    println!("地图名     : {name}");
    println!("作者       : {}", wts.resolve(&m.author));
    println!("推荐玩家   : {}", wts.resolve(&m.recommended_players));
    if !wts.is_empty() {
        println!("字符串表   : {} 条", wts.len());
    }
    println!("格式版本   : {}", m.format_version);
    println!("可玩尺寸   : {}×{} 地块", m.width, m.height);
    println!("主地块     : {}", m.main_ground as char);
    println!(
        "脚本类型   : {}",
        match m.script_type {
            Some(0) => "JASS",
            Some(1) => "Lua",
            _ => "-",
        }
    );
    println!("相机边界   : {:?}", m.camera_bounds);
    println!(
        "规则标志   : melee={} custom_force={} custom_tech={} custom_ability={}",
        m.is_melee(),
        m.flags & w3formats::w3i::w3i_flag::CUSTOM_FORCE != 0,
        m.flags & w3formats::w3i::w3i_flag::CUSTOM_TECHTREE != 0,
        m.flags & w3formats::w3i::w3i_flag::CUSTOM_ABILITY != 0,
    );
    println!("玩家 ({}):", m.players.len());
    for p in &m.players {
        println!(
            "  #{:<2} {:<8} {:<10} 出生=({}, {}) 名=\"{}\"",
            p.id,
            match p.kind {
                w3formats::w3i::player_type::HUMAN => "人",
                w3formats::w3i::player_type::COMPUTER => "电脑",
                w3formats::w3i::player_type::NEUTRAL => "中立",
                _ => "?",
            },
            match p.race {
                w3formats::w3i::player_race::HUMAN => "人族",
                w3formats::w3i::player_race::ORC => "兽族",
                w3formats::w3i::player_race::UNDEAD => "亡灵",
                w3formats::w3i::player_race::NIGHT_ELF => "暗夜",
                _ => "任意",
            },
            p.start_x,
            p.start_y,
            p.name
        );
    }
    println!("势力 ({}):", m.forces.len());
    for f in &m.forces {
        println!(
            "  \"{}\" 玩家掩码={:#06x} 同盟={}",
            wts.resolve(&f.name),
            f.players_bitmask,
            f.flags & w3formats::w3i::force_flag::ALLY != 0
        );
    }
    println!(
        "自定义表  : 升级 {} 科技 {} 随机单位组 {} 随机物品组 {}",
        m.upgrades.len(),
        m.techs.len(),
        m.random_groups.len(),
        m.random_items.len()
    );
    Ok(())
}

fn map_terrain(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    let t = w3formats::w3e::Terrain::parse(&arc.read_file("war3map.w3e")?)?;
    println!("格式版本   : {}", t.format_version);
    println!(
        "地块网格   : {}×{} 地块（tilepoint {}×{}）",
        t.tile_width(),
        t.tile_height(),
        t.width,
        t.height
    );
    println!("基础地块   : '{}'", t.base_tileset as char);
    println!(
        "地块表     : 自定义={} 地面 {} 个 {:?} / 悬崖 {} 个",
        t.custom_tileset,
        t.ground_tilesets.len(),
        t.ground_tilesets
            .iter()
            .map(|s| String::from_utf8_lossy(s))
            .collect::<Vec<_>>(),
        t.cliff_tilesets.len()
    );
    println!(
        "世界偏移   : left={} bottom={}",
        t.offset_left, t.offset_bottom
    );
    let mut z_min = f32::MAX;
    let mut z_max = f32::MIN;
    let (mut water, mut ramp, mut blight, mut boundary) = (0usize, 0usize, 0usize, 0usize);
    for c in &t.cells {
        z_min = z_min.min(c.z_world());
        z_max = z_max.max(c.z_world());
        water += c.is_water() as usize;
        ramp += c.is_ramp() as usize;
        blight += c.is_blight() as usize;
        boundary += c.is_boundary() as usize;
    }
    println!("高度范围   : {:.1} ~ {:.1}", z_min, z_max);
    println!(
        "标志统计   : 水={} 坡道={} 荒芜={} 边界={} / 共 {}",
        water,
        ramp,
        blight,
        boundary,
        t.cells.len()
    );
    Ok(())
}

fn map_pathing(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    let p = w3formats::wpm::PathingMap::parse(&arc.read_file("war3map.wpm")?)?;
    let count = |f: u8| p.cells.iter().filter(|c| *c & f != 0).count();
    println!(
        "寻路网格   : {}×{}（每格 {} 单位）",
        p.width,
        p.height,
        w3formats::wpm::CELL_SIZE
    );
    println!("对应地块   : {}×{}", p.width / 4, p.height / 4);
    println!("可行走占比 : {:.1}%", p.walkable_ratio() * 100.0);
    println!(
        "标志统计   : 禁走={} 禁飞={} 禁建={} 荒芜={} 禁泳={} 边界={}",
        count(w3formats::wpm::pf_flag::CANT_WALK),
        count(w3formats::wpm::pf_flag::CANT_FLY),
        count(w3formats::wpm::pf_flag::CANT_BUILD),
        count(w3formats::wpm::pf_flag::BLIGHT),
        count(w3formats::wpm::pf_flag::CANT_SWIM),
        count(w3formats::wpm::pf_flag::BORDER),
    );
    Ok(())
}

fn cc(id: &[u8; 4]) -> String {
    String::from_utf8_lossy(id).into_owned()
}

fn map_objects(path: &Path, top: usize) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    let doo = w3formats::doo::DoodadFile::parse(&arc.read_file("war3map.doo")?)?;
    println!(
        "== war3map.doo（装饰物 {} 个，特殊 {} 个）==",
        doo.doodads.len(),
        doo.specials.len()
    );
    let mut by_id: std::collections::BTreeMap<[u8; 4], usize> = Default::default();
    for d in &doo.doodads {
        *by_id.entry(d.id).or_default() += 1;
    }
    let mut rows: Vec<_> = by_id.into_iter().collect();
    rows.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    for (id, n) in rows.iter().take(top) {
        println!("  {:>6} × {n}", cc(id));
    }

    match arc.read_file("war3mapUnits.doo") {
        Ok(data) => {
            let units = w3formats::doo::UnitFile::parse(&data)?;
            println!("\n== war3mapUnits.doo（单位 {} 个）==", units.units.len());
            let mut by_owner: std::collections::BTreeMap<i32, usize> = Default::default();
            let mut by_id: std::collections::BTreeMap<[u8; 4], usize> = Default::default();
            let mut sloc = 0usize;
            for u in &units.units {
                *by_owner.entry(u.owner).or_default() += 1;
                if &u.id == b"sloc" {
                    sloc += 1;
                } else {
                    *by_id.entry(u.id).or_default() += 1;
                }
            }
            println!("出生点 sloc × {sloc}");
            println!("按所有者: {:?}", by_owner);
            println!("数量 Top {top}:");
            let mut rows: Vec<_> = by_id.into_iter().collect();
            rows.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
            for (id, n) in rows.iter().take(top) {
                println!("  {} × {n}", cc(id));
            }
        }
        Err(_) => println!("\n== war3mapUnits.doo 不存在（保护图改名或单位全由脚本生成）=="),
    }
    Ok(())
}

fn map_shadow(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    let t = w3formats::w3e::Terrain::parse(&arc.read_file("war3map.w3e")?)?;
    let s = w3formats::shd::ShadowMap::parse(
        &arc.read_file("war3map.shd")?,
        t.tile_width(),
        t.tile_height(),
    )?;
    println!(
        "阴影网格   : {}×{}（每地块 {}×{} 格）",
        s.width,
        s.height,
        w3formats::shd::SHADOWS_PER_TILE,
        w3formats::shd::SHADOWS_PER_TILE
    );
    println!("有阴影占比 : {:.1}%", s.shadowed_ratio() * 100.0);
    Ok(())
}

fn map_minimap(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    let m = w3formats::mmp::MinimapPreview::parse(&arc.read_file("war3map.mmp")?)?;
    use w3formats::mmp::icon_type;
    println!("图标总数   : {}", m.icons.len());
    println!(
        "  金矿={} 中立建筑={} 出生点={} 营地={}",
        m.count_of(icon_type::GOLD_MINE),
        m.count_of(icon_type::NEUTRAL_BUILDING),
        m.count_of(icon_type::START_POSITION),
        m.count_of(icon_type::CAMP) + m.count_of(icon_type::CAMP2),
    );
    for i in &m.icons {
        if i.ty == icon_type::START_POSITION {
            println!(
                "  出生点 ({:3},{:3}) RGBA=({:3},{:3},{:3},{:3})",
                i.x, i.y, i.bgra[2], i.bgra[1], i.bgra[0], i.bgra[3]
            );
        }
    }
    Ok(())
}

fn map_render(
    path: &Path,
    out: Option<PathBuf>,
    size: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    // 整图装载（w3map 聚合）；渲染需要的层缺席时报可读错误
    let (map, _report) = w3map::Map::load(&arc)?;
    let t = &map.terrain;
    let p = map
        .pathing
        .as_ref()
        .ok_or("缺 war3map.wpm：无法渲染禁走层")?;
    let s = map
        .shadows
        .as_ref()
        .ok_or("缺 war3map.shd：无法渲染阴影层")?;
    let doo = map
        .doodads
        .as_ref()
        .ok_or("缺 war3map.doo：无法渲染树木层")?;
    let mmp = map
        .minimap
        .as_ref()
        .ok_or("缺 war3map.mmp：无法渲染出生点")?;
    let w3i = &map.info;

    // 世界范围（w3e 原点 + 地块尺寸）；wpm/shd 网格与地块网格共原点
    let (span_x, span_y) = (
        t.tile_width() as f32 * w3formats::w3e::TILE_SIZE,
        t.tile_height() as f32 * w3formats::w3e::TILE_SIZE,
    );
    let (left, bottom) = (t.offset_left, t.offset_bottom);
    // wpm 网格 → 世界：每寻路格 32 单位，原点同 w3e
    let px_of = |wx: f32| ((wx - left) / span_x * size as f32) as i64;
    let py_of = |wy: f32| ((1.0 - (wy - bottom) / span_y) * size as f32) as i64;

    // 高度范围（着色用）
    let (mut z_min, mut z_max) = (f32::MAX, f32::MIN);
    for c in &t.cells {
        z_min = z_min.min(c.z_world());
        z_max = z_max.max(c.z_world());
    }

    // 双线性采样地形高度/水面
    let sample = |wx: f32, wy: f32| -> (f32, bool, f32) {
        let gx = ((wx - left) / w3formats::w3e::TILE_SIZE) as usize;
        let gy = ((wy - bottom) / w3formats::w3e::TILE_SIZE) as usize;
        let gx = gx.min(t.width - 2);
        let gy = gy.min(t.height - 2);
        let c00 = t.cell(gx, gy);
        let c10 = t.cell(gx + 1, gy);
        let c01 = t.cell(gx, gy + 1);
        let c11 = t.cell(gx + 1, gy + 1);
        let z = (c00.z_world() + c10.z_world() + c01.z_world() + c11.z_world()) / 4.0;
        let water = c00.is_water() || c10.is_water() || c01.is_water() || c11.is_water();
        let depth = if water {
            ((c00.water_z_world()
                + c10.water_z_world()
                + c01.water_z_world()
                + c11.water_z_world())
                / 4.0)
                - z
        } else {
            0.0
        };
        (z, water, depth)
    };

    let mut img = vec![0u8; (size as usize) * (size as usize) * 4];
    // 寻路格/阴影格 → 像素缩放（网格 512 固定 = 地块×4）
    let grid = p.width; // 512
    let scale = size as usize / grid;
    for py in 0..size as usize {
        // 网格行从南起；图像行从北起
        let grow = grid - 1 - py / scale.max(1);
        for px in 0..size as usize {
            let gcol = (px / scale.max(1)).min(grid - 1);
            let wx = left + (px as f32 + 0.5) / size as f32 * span_x;
            let wy = bottom + (1.0 - (py as f32 + 0.5) / size as f32) * span_y;
            let (z, water, depth) = sample(wx, wy);

            let mut r;
            let mut g;
            let mut b;
            if water {
                // 按深度加深的蓝
                let d = (depth / 64.0).clamp(0.0, 1.0);
                r = 50.0 - 20.0 * d;
                g = 110.0 - 40.0 * d;
                b = 170.0 - 40.0 * d;
            } else {
                // 高度灰阶 → 暖色坡
                let hgt = ((z - z_min) / (z_max - z_min).max(1.0)).clamp(0.0, 1.0);
                r = 60.0 + 160.0 * hgt;
                g = 58.0 + 154.0 * hgt;
                b = 42.0 + 130.0 * hgt;
            }
            // 荒芜（不死地面）
            if p.cell(gcol, grow) & w3formats::wpm::pf_flag::BLIGHT != 0 {
                r = r * 0.75 + 60.0 * 0.25;
                b = b * 0.75 + 30.0 * 0.25;
            }
            // 静态阴影
            if s.has_shadow(gcol, grow) {
                r *= 0.78;
                g *= 0.78;
                b *= 0.80;
            }
            // 不可行走
            if p.cell(gcol, grow) & w3formats::wpm::pf_flag::CANT_WALK != 0 {
                r = r * 0.55 + 95.0 * 0.45;
                g = g * 0.55 + 40.0 * 0.45;
                b = b * 0.55 + 40.0 * 0.45;
            }
            let o = (py * size as usize + px) * 4;
            img[o] = r.clamp(0.0, 255.0) as u8;
            img[o + 1] = g.clamp(0.0, 255.0) as u8;
            img[o + 2] = b.clamp(0.0, 255.0) as u8;
            img[o + 3] = 255;
        }
    }

    // 对齐自检：树落在禁走格的比例（应显著高于全域禁走占比）
    let tree_ids: &[[u8; 4]] = &[
        *b"ATtr", *b"NTtw", *b"YTlb", *b"NTtc", *b"AOsr", *b"AOnt", *b"APms",
    ];
    let (mut tree_n, mut tree_blocked) = (0usize, 0usize);
    let dot = |img: &mut Vec<u8>, px: i64, py: i64, c: [u8; 3], rad: i64| {
        for dy in -rad..=rad {
            for dx in -rad..=rad {
                let (x, y) = (px + dx, py + dy);
                if (0..size as i64).contains(&x) && (0..size as i64).contains(&y) {
                    let o = (y as usize * size as usize + x as usize) * 4;
                    img[o..o + 3].copy_from_slice(&c);
                }
            }
        }
    };
    for d in &doo.doodads {
        let tree = tree_ids.contains(&d.id);
        let (px, py) = (px_of(d.x), py_of(d.y));
        // 网格坐标换算（wpm/shd 系）
        let gcol = ((d.x - left) / span_x * grid as f32) as i64;
        let grow = grid as i64 - 1 - ((d.y - bottom) / span_y * grid as f32) as i64;
        if tree {
            tree_n += 1;
            if (0..grid as i64).contains(&gcol)
                && (0..grid as i64).contains(&grow)
                && p.cell(gcol as usize, grow as usize) & w3formats::wpm::pf_flag::CANT_WALK != 0
            {
                tree_blocked += 1;
            }
            dot(&mut img, px, py, [26, 78, 22], 0);
        } else {
            dot(&mut img, px, py, [120, 118, 108], 0);
        }
    }

    // mmp：出生点（大点，玩家色）与商店（白点）
    use w3formats::mmp::icon_type;
    for i in &mmp.icons {
        let px = i.x as i64 * (size as i64 - 1) / 255;
        let py = i.y as i64 * (size as i64 - 1) / 255;
        let (rad, c) = if i.ty == icon_type::START_POSITION {
            (2, [i.bgra[2], i.bgra[1], i.bgra[0]]) // BGRA→RGB
        } else {
            (1, [235, 235, 235])
        };
        dot(&mut img, px, py, c, rad);
    }
    // w3i 出生点（世界坐标，画空心框）
    for pl in &w3i.players {
        let (px, py) = (px_of(pl.start_x), py_of(pl.start_y));
        for d in -3..=3 {
            for (x, y) in [
                (px + d, py - 3),
                (px + d, py + 3),
                (px - 3, py + d),
                (px + 3, py + d),
            ] {
                dot(&mut img, x, y, [255, 255, 120], 0);
            }
        }
    }

    let out = out.unwrap_or_else(|| PathBuf::from(".w3cli-out/render.png"));
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let file = std::fs::File::create(&out)?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), size, size);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&img)?;
    println!("已渲染 {}×{} → {}", size, size, out.display());
    println!("图层     : 高度({z_min:.0}~{z_max:.0}) 水 阴影 禁走 树木 荒芜 出生点");
    if tree_n > 0 {
        // 参考值：树是可破坏物，碰撞为动态、未必烙进静态 wpm，此值只作对照不作对齐判据
        println!(
            "树木×禁走重合: {tree_blocked}/{tree_n}（{:.0}%，仅参考：树碰撞是动态的）",
            tree_blocked as f64 / tree_n as f64 * 100.0
        );
    }
    Ok(())
}

fn map_objdata(path: &Path, file: &str, top: usize) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    let kind = w3formats::w3o::ObjKind::from_file_name(file)
        .ok_or_else(|| format!("无法识别修改表类型：{file}（须为 w3u/w3t/w3b/w3d/w3a/w3h/w3q）"))?;
    let t = w3formats::w3o::ObjectTable::parse(&arc.read_file(file)?, kind)?;
    println!("== {file}（{:?}，版本 {}）==", t.kind, t.format_version);
    println!(
        "标准对象修改 {} 个，自定义对象 {} 个",
        t.original.len(),
        t.custom.len()
    );
    // 字段总数与最常被改的字段
    use std::collections::BTreeMap;
    let mut by_field: BTreeMap<[u8; 4], usize> = BTreeMap::new();
    let mut total = 0usize;
    for o in t.original.iter().chain(t.custom.iter()) {
        total += o.fields.len();
        for f in &o.fields {
            *by_field.entry(f.field).or_default() += 1;
        }
    }
    println!("修改字段总计 {total} 条");
    let mut rows: Vec<_> = by_field.into_iter().collect();
    rows.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    if !rows.is_empty() {
        println!("最常改字段 Top {top}:");
        for (f, n) in rows.iter().take(top) {
            println!("  {} × {n}", cc(f));
        }
    }
    // 自定义对象样例（父本 → 新 ID）
    for o in t.custom.iter().take(top) {
        println!(
            "  {} -> {}（{} 个字段）",
            cc(&o.original),
            cc(&o.new),
            o.fields.len()
        );
    }
    Ok(())
}

/// 真客户端（无头版）：连服务器 → 用 `ClientView` 维护自己的世界 →
/// 按**只读视图**决策并发命令。与 Bevy 客户端共用同一套协议与视图类型，
/// 区别只在渲染——所以这条路径能先一步验穿整条链路。
fn client_run(
    addr: &str,
    name: &str,
    watch: bool,
    seconds: u64,
) -> Result<(), Box<dyn std::error::Error>> {
    use w3proto::{ClientView, ServerMsg};

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    rt.block_on(async move {
        let mut c = w3net::Client::connect(addr, name).await?;
        println!(
            "已加入   : 玩家 {} / 英雄 {} / {}Hz（服务器 {addr}）",
            c.player, c.hero, c.tick_rate
        );
        let team = c.player / 3;
        let mut view = ClientView::new();
        let mut last_send = u32::MAX;
        let mut commands = 0u32;
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(seconds);

        while tokio::time::Instant::now() < deadline {
            // 吃干净积压的帧（真实客户端在渲染循环里做同样的事）
            while let Some(msg) = c.try_recv() {
                view.apply(&msg);
                if let ServerMsg::GameOver { winner } = msg {
                    println!(
                        "对局结束 : {}队胜（本地视图 tick {}，关键帧 {} / 增量 {} / 过期 {}）",
                        if winner == 0 { "西" } else { "东" },
                        view.tick,
                        view.keyframes,
                        view.deltas,
                        view.stale_frames
                    );
                    // 收尾：打印自己视角的最后一眼
                    dump_view(&view);
                    return Ok(());
                }
            }

            // 决策：每 20 tick 一次（与服务器机器人同节奏），只用自己的视图
            if !watch && view.tick != last_send && view.tick.is_multiple_of(20) {
                if let Some(o) = bot_order(&view, c.hero, team) {
                    last_send = view.tick;
                    if c.send_orders(view.tick, &[o]).await.is_ok() {
                        commands += 1;
                    }
                }
            }
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        println!("超时退出 : tick {}，命令 {commands} 条", view.tick);
        dump_view(&view);
        Ok::<(), Box<dyn std::error::Error>>(())
    })
}

/// 客户端 lawful 策略：视野内有敌人就打最近的，否则往敌方半场推进。
/// 注意它**只读 `ClientView`**——客户端拿不到的东西，机器人也拿不到。
fn bot_order(view: &w3proto::ClientView, hero: u32, team: u8) -> Option<w3proto::Order> {
    const ENGAGE_R2: i64 = 600 * 600;
    let me = view.entities.get(&hero)?;
    let mut best: Option<(i64, u32)> = None;
    for e in view.entities.values() {
        if e.team == team {
            continue;
        }
        let (dx, dy) = (e.x as i64 - me.x as i64, e.y as i64 - me.y as i64);
        let d2 = dx * dx + dy * dy;
        if d2 > ENGAGE_R2 {
            continue;
        }
        if best.map(|(bd, _)| d2 < bd).unwrap_or(true) {
            best = Some((d2, e.id));
        }
    }
    match best {
        Some((_, target)) => Some(w3proto::Order::Attack { unit: hero, target }),
        None => Some(w3proto::Order::Move {
            unit: hero,
            x: if team == 0 { 1920 } else { 128 },
            y: 1024,
        }),
    }
}

/// 打印客户端视角的世界（无头客户端的"画面"）
fn dump_view(view: &w3proto::ClientView) {
    use w3proto::EntityKind;
    println!(
        "本地视图 : tick {}，可见 {} 个实体（关键帧 {} / 增量 {} / 过期 {}）",
        view.tick,
        view.entities.len(),
        view.keyframes,
        view.deltas,
        view.stale_frames
    );
    let mut counts = std::collections::BTreeMap::new();
    for e in view.entities.values() {
        let k = match e.kind {
            EntityKind::Ancient => "古树",
            EntityKind::Hero => "英雄",
            EntityKind::Melee => "小兵",
        };
        *counts.entry((e.team, k)).or_insert(0usize) += 1;
    }
    for ((team, k), n) in &counts {
        println!(
            "           {}队 {k} × {n}",
            if *team == 0 { "西" } else { "东" }
        );
    }
}

/// 无头对局：自制单路 3v3，机器人（西队推进 / 东队挂机）打完一局。
/// 每 tick 用几何 oracle 复核全部玩家的下行快照——迷雾泄漏自检，发现即报错。
/// 墙钟只进报告，不进模拟（§5.5：模拟时间 = tick 数）。
fn sim_run(
    max_ticks: u32,
    save_replay: Option<&Path>,
    checkpoint_every: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::collections::{BTreeMap, BTreeSet};
    use std::time::Instant;
    use w3proto::GameEvent;
    use w3proto::ServerMsg;
    use w3server::{bots, Match, ViewAudit};

    println!("无头对局：单路 3v3（自制竞技场），西队推进 vs 东队挂机，tick 上限 {max_ticks}");
    let started = Instant::now();
    let mut m = Match::new_3v3();
    if checkpoint_every != w3server::HASH_CHECKPOINT_EVERY {
        m.set_hash_checkpoints(checkpoint_every);
    }
    let roster: Vec<(u8, u8)> = m.slots.iter().map(|s| (s.player, s.team)).collect();
    for (p, _) in &roster {
        m.drain(*p); // 丢弃 Welcome
    }
    let mut views: BTreeMap<u8, ViewAudit> = roster
        .iter()
        .map(|(p, t)| (*p, ViewAudit::new(*t)))
        .collect();

    let mut ticks = 0u32;
    let (mut keyframes, mut deltas) = (0u64, 0u64);
    let (mut entity_sum, mut event_sum, mut died_sum) = (0u64, 0u64, 0u64);
    let (mut bytes_sent, mut bytes_full_equiv) = (0u64, 0u64);
    // 关键帧引发的单 tick 突发：错峰前后对比（未错峰相位下 tick%100==0 六人同时收全量）
    let (mut peak_keyframe_tick, mut peak_keyframe_tick_unstaggered) = (0u64, 0u64);
    let mut game_over_to: Vec<u8> = Vec::new();
    while m.world().winner.is_none() && ticks < max_ticks {
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            if let Some(r) = m.submit(p, &[o]).into_iter().next() {
                return Err(format!("tick {}: 机器人指令被拒：{r}", m.world().tick).into());
            }
        }
        // tick 前可见集合：事件负载审计的白名单；tick 后再取一份 post，
        // 残影审计靠它判定"成影的实体此刻确实不在雾外"
        let pre: Vec<BTreeSet<w3proto::EntityId>> = (0..2).map(|t| m.visible_ids(t)).collect();
        m.tick();
        ticks += 1;
        let post: Vec<BTreeSet<w3proto::EntityId>> = (0..2).map(|t| m.visible_ids(t)).collect();
        let tick_now = m.world().tick;
        let (mut kf_tick, mut kf_tick_unstaggered) = (0u64, 0u64);
        for (p, team) in &roster {
            let view = views.get_mut(p).expect("每个玩家都有视角");
            for msg in m.drain(*p) {
                let n = msg.encode().len() as u64;
                bytes_sent += n;
                // 关键帧导致的单 tick 突发：错峰只影响这一项（增量与事件突发不受影响）
                if matches!(&msg, ServerMsg::Snapshot(_)) {
                    kf_tick += n;
                    kf_tick_unstaggered += n;
                } else if tick_now.is_multiple_of(w3server::KEYFRAME_INTERVAL) {
                    // 未错峰相位：这个 tick 六人本该同时收全量
                    kf_tick_unstaggered += 6 + 19 * m.visible_state(*team).len() as u64;
                }
                match &msg {
                    ServerMsg::Snapshot(s) => {
                        keyframes += 1;
                        entity_sum += s.entities.len() as u64;
                        event_sum += s.events.len() as u64;
                        died_sum += s
                            .events
                            .iter()
                            .filter(|e| matches!(e, GameEvent::Died { .. }))
                            .count() as u64;
                        view.apply_snapshot(
                            m.world(),
                            &pre[*team as usize],
                            &post[*team as usize],
                            s,
                        )
                        .map_err(|leak| format!("{leak}（玩家 {p} 下行）"))?;
                        // 全量口径：假如同 tick 发全量快照要多少字节（19 B/实体 + 6 B 头）
                        bytes_full_equiv += 6 + 19 * s.entities.len() as u64;
                    }
                    ServerMsg::Delta(d) => {
                        deltas += 1;
                        event_sum += d.events.len() as u64;
                        died_sum += d
                            .events
                            .iter()
                            .filter(|e| matches!(e, GameEvent::Died { .. }))
                            .count() as u64;
                        view.apply_delta(m.world(), &pre[*team as usize], &post[*team as usize], d)
                            .map_err(|leak| format!("{leak}（玩家 {p} 下行）"))?;
                        let visible = m.visible_state(*team).len() as u64;
                        bytes_full_equiv += 6 + 19 * visible;
                    }
                    ServerMsg::GameOver { winner: _ } => game_over_to.push(*p),
                    // 拒因回执不参与带宽账：它按需发送、量级是"每玩家几次"
                    ServerMsg::Rejected { .. } => {}
                    ServerMsg::Welcome { .. } => unreachable!("Welcome 只在开局"),
                }
            }
        }
        // 跳过开局 6 tick 的首次同步（那时人人都是关键帧，峰值不代表稳态）
        if ticks > 6 {
            peak_keyframe_tick = peak_keyframe_tick.max(kf_tick);
            peak_keyframe_tick_unstaggered =
                peak_keyframe_tick_unstaggered.max(kf_tick_unstaggered);
        }
    }
    let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
    let frames = keyframes + deltas;
    let quiet = 6 * ticks as u64 - frames;

    let winner = m.world().winner;
    let secs = ticks / w3proto::TICK_RATE_HZ;
    println!(
        "结束     : tick {ticks}（{}:{:02}，{}Hz），胜者 {}",
        secs / 60,
        secs % 60,
        w3proto::TICK_RATE_HZ,
        winner.map_or_else(
            || "无（达上限）".to_string(),
            |w| format!("{}队", if w == 0 { "西" } else { "东" })
        )
    );
    if winner.is_none() {
        println!("警告     : 达到 tick 上限未分胜负（对局设计或机器人策略有 bug 的信号）");
    } else {
        println!("终局送达 : 玩家 {game_over_to:?}");
    }
    println!(
        "录像     : 命令 {} 条（重放可逐 tick 复现，见 w3server 泄漏测试）",
        m.replay().len()
    );
    println!(
        "下行     : 关键帧 {keyframes} / 增量 {deltas} / 静默 {quiet}（6 玩家 × {ticks} tick），实体均 {}/关键帧，事件合计 {event_sum}（阵亡 {died_sum}）",
        entity_sum / keyframes.max(1)
    );
    println!(
        "带宽     : 实发 {:.1} KiB，逐 tick 全量口径 {:.1} KiB（省 {:.0}%）",
        bytes_sent as f64 / 1024.0,
        bytes_full_equiv as f64 / 1024.0,
        if bytes_full_equiv == 0 {
            0.0
        } else {
            (1.0 - bytes_sent as f64 / bytes_full_equiv as f64) * 100.0
        }
    );
    println!(
        "突发     : 关键帧单 tick 峰值 {} B（未错峰相位 {} B，降 {:.0}%）",
        peak_keyframe_tick,
        peak_keyframe_tick_unstaggered,
        if peak_keyframe_tick_unstaggered == 0 {
            0.0
        } else {
            (1.0 - peak_keyframe_tick as f64 / peak_keyframe_tick_unstaggered as f64) * 100.0
        }
    );
    println!("模拟哈希 : {:#018x}（确定性指纹）", m.world().hash());
    println!("泄漏自检 : ✓ 几何 oracle + 事件 id 白名单 + 增量重建，全部 {frames} 帧（§6.1）");

    if let Some(path) = save_replay {
        // 半份录像不许落盘：没分出胜负就没有终局哈希，重放无法断言"是否复现"
        let doc = m
            .replay_doc()
            .ok_or("对局未结束（达到 tick 上限）：拒绝写出半份录像")?;
        doc.save(path)?;
        // 写完立刻读回重放：写盘成功不等于内容可用
        let back = w3replay::Replay::open(path)?;
        let (orders, cps) = back.counts();
        let pb = back.play()?;
        let size = std::fs::metadata(path)?.len();
        println!(
            "录像     : {} （{} 字节：命令 {orders} 条 + 检查点 {cps} 个，{:.1} 字节/tick）",
            path.display(),
            size,
            size as f64 / pb.tick.max(1) as f64
        );
        println!(
            "录像自检 : ✓ 在全新世界上重放 {} tick / {} 个检查点全过，终局哈希 {:#018x}",
            pb.tick, pb.checkpoints, pb.final_hash
        );
    }
    println!(
        "耗时     : {elapsed_ms:.0} ms（{:.2} µs/tick，墙钟仅报告）",
        elapsed_ms * 1000.0 / ticks.max(1) as f64
    );
    Ok(())
}

/// 校验一份录像：解码 → 在全新世界上重放 → 逐检查点比哈希。
/// 失败时刻意打印分叉 tick —— 这正是录像存在的意义（把 bug 钉到一个可复现的 tick）
fn replay_run(file: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let size = std::fs::metadata(file)?.len();
    let r = w3replay::Replay::open(file)?;
    let (orders, cps) = r.counts();
    let span = r.last_tick().max(1);
    println!("录像     : {} （{} 字节）", file.display(), size);
    println!(
        "格式     : W3RP v1，{}Hz，初始化 {:?}，槽位 {} 个",
        r.tick_rate,
        r.setup,
        r.slots.len()
    );
    println!(
        "内容     : 命令 {orders} 条 + 检查点 {cps} 个，跨度 {} tick（{:.1} s）",
        r.last_tick(),
        r.last_tick() as f64 / r.tick_rate.max(1) as f64
    );
    println!(
        "密度     : {:.1} 字节/tick（{:.1} KiB/s），初始哈希 {:#018x}",
        size as f64 / span as f64,
        size as f64 / span as f64 * r.tick_rate.max(1) as f64 / 1024.0,
        r.start_hash
    );
    for s in &r.slots {
        println!(
            "           玩家 {} → {}队，英雄 {}",
            s.player,
            if s.team == 0 { "西" } else { "东" },
            s.hero
        );
    }
    match r.play() {
        Ok(pb) => {
            println!(
                "重放     : ✓ {} tick / {} 条命令 / {} 个检查点全部一致，终局哈希 {:#018x}，胜者 {}",
                pb.tick,
                pb.orders,
                pb.checkpoints,
                pb.final_hash,
                pb.winner
                    .map_or_else(|| "无（未分胜负）".to_string(), |w| format!("{}队", if w == 0 { "西" } else { "东" }))
            );
            Ok(())
        }
        Err(e) => Err(format!(
            "{e}\n这条录像无法被本程序精确复现——先怀疑模拟逻辑改动，而不是录像损坏"
        )
        .into()),
    }
}

/// 写 PNG（RGBA8）
fn write_png(
    path: &Path,
    width: u32,
    height: u32,
    rgba: &[u8],
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(dir) = path.parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir)?;
        }
    }
    let file = std::fs::File::create(path)?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(rgba)?;
    Ok(())
}

/// 地形底图烘焙：把 w3e 压成一张 PNG。
///
/// 与 `map render` 的区别：只要 w3i/w3e 两个必需段。保护图（DotA 6.83d）
/// 没有 units.doo/w3r/imp，`map render` 会直接拒绝——而客户端必须能画出来。
/// 打开游戏 MPQ 级联（按游戏加载序，后开优先）。目录下一个 MPQ 都没有才算用法错误
fn open_cascade(game: &Path) -> Result<Vec<Archive>, Box<dyn std::error::Error>> {
    // Patch127 是民间整合包补档，官方序里没有；放最后（优先级最高）以防覆盖贴图
    const LOAD_ORDER: [&str; 5] = [
        "war3.mpq",
        "war3x.mpq",
        "War3Patch.mpq",
        "War3xLocal.mpq",
        "Patch127.mpq",
    ];
    let arcs: Vec<Archive> = LOAD_ORDER
        .iter()
        .filter_map(|n| Archive::open(game.join(n)).ok())
        .collect();
    if arcs.is_empty() {
        return Err(format!("{} 下找不到任何游戏 MPQ（war3.mpq 等）", game.display()).into());
    }
    Ok(arcs)
}

fn bake_run(
    archive: &Path,
    out: Option<PathBuf>,
    px_per_tile: u32,
    game: Option<&Path>,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::time::Instant;
    let started = Instant::now();
    let arc = Archive::open(archive)?;
    let (map, report) = w3map::Map::load(&arc)?;
    let t = &map.terrain;

    // 真贴图：--game 给安装目录时铺暴雪地形贴图，否则程序配色
    let art = if let Some(game) = game {
        let arcs = open_cascade(game)?;
        let a = w3render::TileArt::load(&t.ground_tilesets, |path| {
            arcs.iter().rev().find_map(|x| x.read_file(path).ok())
        });
        for (i, code) in t.ground_tilesets.iter().enumerate() {
            let tag = String::from_utf8_lossy(code);
            if a.has(i as u8) {
                println!("地块 {i} {tag} : 真贴图");
            } else {
                println!("地块 {i} {tag} : 缺图，回退程序配色");
            }
        }
        Some(a)
    } else {
        None
    };

    let img = match &art {
        Some(a) => w3render::bake_with_art(
            t,
            a,
            w3render::BakeOptions {
                px_per_tile,
                shading: true,
            },
        ),
        None => w3render::bake(
            t,
            w3render::BakeOptions {
                px_per_tile,
                shading: true,
            },
        ),
    };
    let out = out.unwrap_or_else(|| PathBuf::from(".w3cli-out/terrain.png"));
    write_png(&out, img.width, img.height, &img.rgba)?;

    println!(
        "地形底图 : {}×{} 像素 → {}",
        img.width,
        img.height,
        out.display()
    );
    println!(
        "每地块   : {px_per_tile} px（地块 {}×{}，世界 {:.0}×{:.0}）",
        t.tile_width(),
        t.tile_height(),
        img.bounds.width(),
        img.bounds.height()
    );
    println!(
        "世界范围 : x [{:.0}, {:.0}]  y [{:.0}, {:.0}]",
        img.bounds.min[0], img.bounds.max[0], img.bounds.min[1], img.bounds.max[1]
    );
    println!(
        "依赖段   : w3i + w3e（缺席 {} 段不影响出图：{:?}）",
        report.absent().len(),
        report.absent()
    );
    let (lo, p1, p99, hi) = w3render::terrain::height_stats(t);
    println!(
        "高度分布 : min {lo:.2} / p1 {p1:.2} / p99 {p99:.2} / max {hi:.2}  → 映射区间 {:.2}（全量程 {:.2}）",
        p99 - p1,
        hi - lo
    );
    println!("耗时     : {:?}", started.elapsed());
    Ok(())
}

/// 用竞技场的可走网格造一份 w3e 地形，让底图与实体**共用同一坐标系**。
///
/// 渲染层只认 `w3formats::w3e::Terrain`（它不该知道有 Arena 这种东西），
/// 所以"竞技场 → 地形"的翻译放在 CLI：这是工具层该干的活。
/// 可走格抬高一档 → 落在暖色土路；不可走落到最低档 → 暗绿森林。
fn arena_terrain(a: &w3sim::arena::Arena) -> w3formats::w3e::Terrain {
    use w3formats::w3e::TilePoint;
    const TILES_PER_CELL: usize = 4; // 128 / 32
    let tw = a.width / TILES_PER_CELL;
    let th = a.height / TILES_PER_CELL;
    let (w, h) = (tw + 1, th + 1);
    let mut cells = Vec::with_capacity(w * h);
    for row in 0..h {
        for col in 0..w {
            let cx = (col * TILES_PER_CELL).min(a.width.saturating_sub(1));
            let cy = (row * TILES_PER_CELL).min(a.height.saturating_sub(1));
            let walkable = a.walkable(cx, cy);
            // 高度决定明暗，地表类型决定色相（渲染层两样都吃）：
            // 森林 = 低 + "林下"，兵线/基地 = 高 + "踩实的土路"
            cells.push(TilePoint {
                ground_height: if walkable { 0x2100 } else { 0x2000 },
                water_raw: 0,
                texture_flags: if walkable { 7 } else { 2 },
                variations: 0,
                layer_cliff: 0,
            });
        }
    }
    w3formats::w3e::Terrain {
        format_version: 11,
        base_tileset: b'L',
        custom_tileset: false,
        ground_tilesets: vec![*b"Ldrt"],
        cliff_tilesets: vec![],
        width: w,
        height: h,
        offset_left: a.left,
        offset_bottom: a.bottom,
        cells,
    }
}

/// 一张单位美术：（类别, 阵营) → 解码好的贴图。渲染层只认这个成品
type UnitArt = (w3proto::EntityKind, u8, w3formats::blp::Texture);

/// 从游戏安装目录抽单位图标（`--art`）。
///
/// 归档按游戏加载序级联（后开者覆盖，与 w3objdata 同一套规则）。
/// 单张缺图只降级不报错——美术是增益不是门槛，`Renderer` 没挂图的
/// 类别自动回退色块。目录下一个 MPQ 都没有才算用法错误。
fn load_unit_art(game: &Path) -> Result<Vec<UnitArt>, Box<dyn std::error::Error>> {
    use w3formats::blp::Blp;
    use w3mpq::VirtualFileSystem as _;
    use w3proto::EntityKind;
    // (类别, 阵营) → 图标。古树/小兵两队同图（阵营靠底衬分），
    // 英雄各持本族脸：西圣骑士、东恶魔猎手，一眼认出双方主将
    let want: [(EntityKind, u8, &str); 6] = [
        (
            EntityKind::Ancient,
            0,
            r"ReplaceableTextures\CommandButtons\BTNTreeOfEternity.blp",
        ),
        (
            EntityKind::Ancient,
            1,
            r"ReplaceableTextures\CommandButtons\BTNTreeOfEternity.blp",
        ),
        (
            EntityKind::Melee,
            0,
            r"ReplaceableTextures\CommandButtons\BTNFootman.blp",
        ),
        (
            EntityKind::Melee,
            1,
            r"ReplaceableTextures\CommandButtons\BTNFootman.blp",
        ),
        (
            EntityKind::Hero,
            0,
            r"ReplaceableTextures\CommandButtons\BTNHeroPaladin.blp",
        ),
        (
            EntityKind::Hero,
            1,
            r"ReplaceableTextures\CommandButtons\BTNHeroDemonHunter.blp",
        ),
    ];

    let arcs = open_cascade(game)?;

    let mut out = Vec::new();
    for (kind, team, path) in want {
        // 倒序找：级联里最后开的归档优先
        match arcs.iter().rev().find_map(|a| a.read_file(path).ok()) {
            Some(bytes) => {
                let tex = Blp::parse(&bytes)?.decode(0)?;
                println!(
                    "美术     : {kind:?} 队{team} ← {path}（{}×{}）",
                    tex.width, tex.height
                );
                out.push((kind, team, tex));
            }
            None => eprintln!("美术     : 缺 {path}，{kind:?} 队{team} 回退色块"),
        }
    }
    Ok(out)
}

/// 无头渲染：跑一局，按 tick 出 PNG 帧。
///
/// 这条路径刻意**不经过网络**（直接 Match → drain → ClientView），
/// 它验证的是"过滤后的视图能不能画成正确的画面"，与传输层解耦；
/// 传输层另有真 TCP 端到端测试。要联机看画面请用 `w3cli watch`（需 bevy 特性）。
fn render_run(
    ticks_max: u32,
    every: u32,
    out: &Path,
    player: u8,
    viewport: [u32; 2],
    scale: Option<f32>,
    art_dir: Option<&Path>,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::time::Instant;
    use w3server::{bots, Match};

    let every = every.max(1);
    let started = Instant::now();
    let mut m = Match::new_3v3();
    let hero = m
        .slot_of(player)
        .ok_or_else(|| format!("玩家 {player} 没有槽位（0..=5）"))?
        .hero;

    let terrain = arena_terrain(&m.world().arena);
    let viewport = [viewport[0] as f32, viewport[1] as f32];
    let mut r = w3render::Renderer::new(&terrain, viewport, w3render::BakeOptions::default());
    r.hero = Some(hero);
    r.me = Some(player);
    if let Some(s) = scale {
        r.camera.scale = s.clamp(w3render::Camera::MIN_SCALE, w3render::Camera::MAX_SCALE);
    }
    if let Some(dir) = art_dir {
        for (kind, team, tex) in load_unit_art(dir)? {
            r.set_art(kind, team, tex);
        }
    }
    // 开局先对准英雄出生点，否则第一帧是整图缩略图，看不出发生了什么
    if let Some(e) = m.world().entities.iter().find(|e| e.id == hero) {
        r.snap_to([e.x, e.y]);
    }
    for p in 0..6u8 {
        m.drain(p); // 丢弃 Welcome
    }

    let mut view = w3proto::ClientView::new();
    view.apply(&w3proto::ServerMsg::Welcome {
        player,
        tick_rate: w3proto::TICK_RATE_HZ,
        hero,
    });

    std::fs::create_dir_all(out)?;
    let dt = 1.0 / w3proto::TICK_RATE_HZ as f32;
    let mut frames = 0usize;
    let mut ticks = 0u32;
    let mut worst_entities = 0usize;
    while m.world().winner.is_none() && ticks < ticks_max {
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            m.submit(p, &[o]);
        }
        m.tick();
        ticks += 1;
        for msg in m.drain(player) {
            view.apply(&msg);
        }
        let scene = r.update(&view, dt);
        worst_entities = worst_entities.max(scene.entities.len());
        if m.world().tick.is_multiple_of(every) {
            let img = w3render::Raster::render(&scene);
            let name = format!("frame_{:04}.png", m.world().tick / every);
            write_png(&out.join(name), img.width, img.height, &img.rgba)?;
            frames += 1;
        }
    }

    let last = r.update(&view, dt);
    println!("无头渲染 : 玩家 {player}（英雄 {hero}），tick {ticks}");
    println!(
        "输出     : {} 帧 → {}（{}×{}）",
        frames,
        out.display(),
        viewport[0] as u32,
        viewport[1] as u32
    );
    println!(
        "视角     : 视野 {:.0}×{:.0} 世界单位，当前可见 {} 个实体（峰值 {}），视野外剔除 {}",
        last.camera.visible(viewport).width(),
        last.camera.visible(viewport).height(),
        last.entities.len(),
        worst_entities,
        last.culled
    );
    println!(
        "对局     : 胜者 {}，收到关键帧 {} / 增量 {} / 过期帧 {}",
        last.game_over
            .map_or_else(|| "无".to_string(), |w| format!("{w} 队")),
        view.keyframes,
        view.deltas,
        view.stale_frames
    );
    println!("耗时     : {:?}", started.elapsed());
    Ok(())
}

/// 实时观战：连服务器并开窗口。
///
/// 线程边界很硬：**tokio 在后台线程，Bevy 在主线程**，两者之间只有两条
/// `std::sync::mpsc` 通道（下行帧 / 上行命令）。渲染层因此完全不知道
/// 网络的存在，也就不会有人"顺手在网络回调里改一下世界"。
#[cfg(feature = "window")]
fn watch_run(
    addr: &str,
    name: &str,
    viewport: [f32; 2],
    scale: Option<f32>,
    shot: Option<w3render::app::ShotPlan>,
    demo: bool,
    art_dir: Option<&Path>,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::sync::mpsc;
    use std::time::Duration;
    use w3proto::{Order, ServerMsg};

    let (frame_tx, frame_rx) = mpsc::channel::<ServerMsg>();
    let (order_tx, order_rx) = mpsc::channel::<Vec<Order>>();
    let (meta_tx, meta_rx) = mpsc::channel::<(u8, w3proto::EntityId, u32)>();

    let addr_shown = addr.to_string();
    let (addr, name) = (addr.to_string(), name.to_string());
    std::thread::spawn(move || {
        let rt = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(e) => {
                eprintln!("无法创建 tokio runtime: {e}");
                return;
            }
        };
        rt.block_on(async move {
            let mut c = match w3net::Client::connect(&addr, &name).await {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("连接 {addr} 失败: {e}（先跑 `w3cli serve`）");
                    return;
                }
            };
            let _ = meta_tx.send((c.player, c.hero, c.tick_rate));
            // Welcome 既是给渲染层的会话参数，也是 ClientView 的初始化
            if frame_tx
                .send(ServerMsg::Welcome {
                    player: c.player,
                    tick_rate: c.tick_rate,
                    hero: c.hero,
                })
                .is_err()
            {
                return;
            }
            let mut ack = 0u32;
            loop {
                let mut idle = true;
                // 收：把积压帧全吃掉（渲染侧只关心最新状态）
                while let Some(msg) = c.try_recv() {
                    idle = false;
                    match &msg {
                        ServerMsg::Snapshot(s) => ack = s.tick,
                        ServerMsg::Delta(d) => ack = d.tick,
                        _ => {}
                    }
                    if frame_tx.send(msg).is_err() {
                        return; // 窗口关了
                    }
                }
                // 发：窗口侧攒的命令
                while let Ok(orders) = order_rx.try_recv() {
                    idle = false;
                    if c.send_orders(ack, &orders).await.is_err() {
                        return;
                    }
                }
                // 必须让出：忙等会把 current_thread runtime 饿死（这里踩过）
                if idle {
                    tokio::time::sleep(Duration::from_millis(3)).await;
                }
            }
        });
    });

    let (player, hero, tick_rate) = meta_rx
        .recv()
        .map_err(|_| "无法连接服务器（先跑 `w3cli serve`）")?;
    println!("已加入   : 玩家 {player} / 英雄 {hero} / {tick_rate}Hz（服务器 {addr_shown}）");

    // 服务器跑的是自制单路 3v3，地形也用同一份几何——两边坐标系必须同源，
    // 否则单位会画到地图外的黑边里（这条比"用真地图好看"重要）
    let terrain = arena_terrain(&w3sim::arena::single_lane_3v3());
    // 目标底图边长约 2048 px：再大是浪费显存，再小放大后糊成色块
    let px_per_tile = (2048 / terrain.tile_width().max(1)).clamp(1, 64) as u32;
    let img = w3render::bake(
        &terrain,
        w3render::BakeOptions {
            px_per_tile,
            shading: true,
        },
    );
    println!(
        "地形     : {}×{} 像素（{} px/地块），范围 {:.0}×{:.0} 世界单位",
        img.width,
        img.height,
        px_per_tile,
        img.bounds.width(),
        img.bounds.height()
    );
    println!("操作     : WASD/方向键平移 · 滚轮缩放 · 左键选中 · 右键移动/攻击 · 空格停止 · F 跟随 · Esc 退出");

    let art = match art_dir {
        Some(dir) => load_unit_art(dir)?,
        None => Vec::new(),
    };
    w3render::app::run(
        w3render::app::WatchConfig {
            viewport,
            title: format!("war3rs — 玩家 {player}（英雄 {hero}）"),
            scale,
            player,
            hero,
            tick_rate,
            shot,
            demo,
        },
        img,
        art,
        frame_rx,
        order_tx,
    );
    Ok(())
}

/// 对象数据合并：游戏 SLK 底表 × 地图修改表
fn objdata_run(
    game: &Path,
    map: &Path,
    kind: &str,
    ids: &[String],
    top: usize,
) -> Result<(), Box<dyn std::error::Error>> {
    use w3formats::w3o::{FieldValue, ObjKind};
    use w3objdata::{id4, merge_table, BaseSource, GameData};

    let (kind, file) = match kind {
        "ability" => (ObjKind::Abilities, "war3map.w3a"),
        "unit" => (ObjKind::Units, "war3map.w3u"),
        "item" => (ObjKind::Items, "war3map.w3t"),
        "destructable" => (ObjKind::Destructables, "war3map.w3b"),
        "doodad" => (ObjKind::Doodads, "war3map.w3d"),
        "buff" => (ObjKind::Buffs, "war3map.w3h"),
        "upgrade" => (ObjKind::Upgrades, "war3map.w3q"),
        other => {
            return Err(format!(
                "未知类别 {other:?}（ability/unit/item/destructable/doodad/buff/upgrade）"
            )
            .into())
        }
    };

    let mut g = GameData::open(game)?;
    print!("级联     : {}", g.archive_names().join(" → "));
    let arc = Archive::open(map)?;
    let table = w3formats::w3o::ObjectTable::parse(&arc.read_file(file)?, kind)?;

    let report = merge_table(&mut g, &table)?;
    let n_std = report.objects.iter().filter(|o| !o.is_custom).count();
    let n_custom = report.objects.len() - n_std;
    println!();
    println!("修改对象 : {n_std} 标准 + {n_custom} 自定义（{file}）");
    println!(
        "字段     : {} 条 = SLK {} + Profile {} + 未知 {}",
        report.total_fields(),
        report.slk_fields,
        report.non_slk_fields,
        report.unknown_fields.len()
    );
    println!(
        "孤儿     : {}（底表无行；DotA 平铺技能是常态，见 w3objdata 测试注）",
        report.orphans.len()
    );

    let fmt_v = |v: &FieldValue| match v {
        FieldValue::Int(i) => i.to_string(),
        FieldValue::Real(f) | FieldValue::Unreal(f) => format!("{f}"),
        FieldValue::Str(s) => format!("{s:?}"),
    };

    // 指定 id：逐字段全量打印
    for want in ids {
        let bytes: [u8; 4] = want.as_bytes().try_into().map_err(|_| "id 须 4 字符")?;
        let Some(o) = report.find(bytes) else {
            println!("（{want} 不在修改表中）");
            continue;
        };
        println!(
            "{}{}：{} 字段，底表{}",
            id4(o.id),
            if o.is_custom {
                format!("（父本 {}）", id4(o.parent))
            } else {
                String::new()
            },
            o.fields.len(),
            if o.base_exists { "有行" } else { "无行" }
        );
        for f in &o.fields {
            let base = f
                .base
                .as_ref()
                .map(fmt_v)
                .unwrap_or_else(|| match f.base_source {
                    BaseSource::Slk => "—".into(),
                    _ => "（非 SLK）".into(),
                });
            let lv = if f.level > 0 {
                format!("L{}", f.level)
            } else {
                String::new()
            };
            println!("  {}{lv}: {base} → {}", id4(f.field), fmt_v(&f.value));
        }
    }

    // 样例：前 top 个有基值差异的对象
    if ids.is_empty() {
        let mut shown = 0;
        for o in &report.objects {
            if shown >= top {
                break;
            }
            let diffs: Vec<_> = o
                .fields
                .iter()
                .filter(|f| {
                    f.base
                        .as_ref()
                        .map(|b| fmt_v(b) != fmt_v(&f.value))
                        .unwrap_or(false)
                })
                .collect();
            if diffs.is_empty() {
                continue;
            }
            shown += 1;
            println!(
                "  {}：{} 字段，改值 {} 条（底表{}）",
                id4(o.id),
                o.fields.len(),
                diffs.len(),
                if o.base_exists { "有行" } else { "无行" }
            );
            for f in diffs.iter().take(3) {
                let lv = if f.level > 0 {
                    format!("L{}", f.level)
                } else {
                    String::new()
                };
                println!(
                    "    {}{lv}: {} → {}",
                    id4(f.field),
                    fmt_v(f.base.as_ref().unwrap()),
                    fmt_v(&f.value)
                );
            }
        }
    }
    Ok(())
}

/// 把归档内文件名转成安全的相对路径（拒绝 `..`、盘符等逃逸成分）
fn safe_rel_path(name: &str) -> PathBuf {
    let mut p = PathBuf::new();
    for part in name.replace('\\', "/").split('/') {
        if part.is_empty() || part == "." || part == ".." || part.contains(':') {
            continue;
        }
        p.push(part);
    }
    p
}

fn unpack(path: &Path, out: Option<PathBuf>) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    let dir = out.unwrap_or_else(|| {
        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "archive".into());
        PathBuf::from(format!("{stem}_unpacked"))
    });
    std::fs::create_dir_all(&dir)?;

    // 名字 → 块索引（listfile + 探测）
    let mut by_block: HashMap<usize, String> = HashMap::new();
    for name in arc.file_names() {
        if let Some(i) = arc.find(&name) {
            by_block.insert(i, name);
        }
    }

    let mut ok = 0usize;
    let mut failed: Vec<(String, String)> = Vec::new();
    for i in 0..arc.block_count() {
        let Some(b) = arc.block(i) else { continue };
        if b.flags & w3mpq::archive::FLAG_EXISTS == 0
            || b.flags & w3mpq::archive::FLAG_DELETE_MARKER != 0
        {
            continue;
        }
        let name = by_block
            .get(&i)
            .cloned()
            .unwrap_or_else(|| format!("block_{i:04}.bin"));
        let data = arc.read_block(i).or_else(|_| arc.read_file(&name));
        match data {
            Ok(d) => {
                let target = dir.join(safe_rel_path(&name));
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(&target, d)?;
                ok += 1;
            }
            Err(e) => failed.push((name, e.to_string())),
        }
    }
    println!("解包完成: {ok} 个文件 → {}", dir.display());
    if !failed.is_empty() {
        println!("失败 {} 个:", failed.len());
        for (name, err) in failed.iter().take(20) {
            println!("  {name}: {err}");
        }
        if failed.len() > 20 {
            println!("  ...（其余 {} 个略）", failed.len() - 20);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use w3proto::EntityKind;

    /// 真档端到端：MPQ 级联 → BLP 解析 → JPEG 变体解码全通
    /// （依赖 `testdata/WarcraftIIIFrozenThrone`，缺失时跳过）
    #[test]
    fn load_unit_art_from_real_install() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../testdata/WarcraftIIIFrozenThrone");
        if !dir.is_dir() {
            eprintln!("跳过：缺少 {}", dir.display());
            return;
        }
        let art = load_unit_art(&dir).unwrap();
        assert_eq!(art.len(), 6, "TFT 安装应集齐 6 张图标");
        for (kind, team, tex) in &art {
            assert_eq!(
                (tex.width, tex.height),
                (64, 64),
                "{kind:?} 队{team} 图标尺寸"
            );
            assert_eq!(tex.rgba.len(), 64 * 64 * 4);
            assert!(
                tex.rgba
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|p| p[..3] != [0, 0, 0]),
                "{kind:?} 队{team} 解出全黑贴图"
            );
        }
        let tex_of = |k: EntityKind, t: u8| {
            art.iter()
                .find(|(kind, team, _)| *kind == k && *team == t)
                .unwrap()
                .2
                .clone()
        };
        // 古树/小兵两队同图（阵营靠底衬分），英雄两队异脸
        assert_eq!(
            tex_of(EntityKind::Ancient, 0),
            tex_of(EntityKind::Ancient, 1)
        );
        assert_eq!(tex_of(EntityKind::Melee, 0), tex_of(EntityKind::Melee, 1));
        assert_ne!(tex_of(EntityKind::Hero, 0), tex_of(EntityKind::Hero, 1));
    }

    /// 一个 MPQ 都没有的目录是用法错误，不悄悄回退
    #[test]
    fn load_unit_art_rejects_dir_without_mpq() {
        let dir = std::env::temp_dir().join(format!("war3rs-art-empty-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let r = load_unit_art(&dir);
        std::fs::remove_dir(&dir).ok();
        assert!(r.is_err(), "无 MPQ 目录应报错");
    }

    /// 真档端到端：级联 → Terrain.slk → 地形 BLP → bake_with_art。
    /// testdata 只有 War3x/Patch 两个 MPQ：Ruins 系有图、Felwood 系缺图，
    /// 正好验证"有图铺图、缺图回退程序配色"的混合路径
    #[test]
    fn bake_terrain_art_from_real_install() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../testdata/WarcraftIIIFrozenThrone");
        if !dir.is_dir() {
            eprintln!("跳过：缺少 {}", dir.display());
            return;
        }
        let arcs = open_cascade(&dir).unwrap();
        let fetch = |p: &str| arcs.iter().rev().find_map(|a| a.read_file(p).ok());
        let art_full = w3render::TileArt::load(&DOTA_TILESETS, fetch);
        assert!(
            art_full.art_count() >= 2,
            "testdata 级联至少应有 Ruins 系贴图"
        );

        // 混合回退：拒掉 Ruins 路径 → Zbks/Zvin 缺图，其余照铺
        let art = w3render::TileArt::load(&DOTA_TILESETS, |p| {
            (!p.contains("Ruins")).then(|| fetch(p)).flatten()
        });
        assert!(!art.has(6), "被拒的 Zbks 应缺图");
        assert!(art.has(0), "未拒的 Cdrt 应有图");

        // 2×2 地块：西列 Cdrt（有图）、东列 Zbks（回退）
        use w3formats::w3e::TilePoint;
        let cells = (0..9)
            .map(|i| {
                let col = i % 3;
                TilePoint {
                    ground_height: 0x2000,
                    water_raw: 0,
                    texture_flags: if col == 0 { 0 } else { 6 },
                    variations: 0,
                    layer_cliff: 0,
                }
            })
            .collect();
        let t = w3formats::w3e::Terrain {
            format_version: 11,
            base_tileset: b'C',
            custom_tileset: true,
            ground_tilesets: DOTA_TILESETS.to_vec(),
            cliff_tilesets: vec![],
            width: 3,
            height: 3,
            offset_left: 0.0,
            offset_bottom: 0.0,
            cells,
        };
        let opts = w3render::BakeOptions {
            px_per_tile: 8,
            shading: false,
        };
        let with_art = w3render::bake_with_art(&t, &art, opts);
        let plain = w3render::bake(&t, opts);
        // 16×16 图：西半 (px 0..8) = tile 0 有图，东半 (px 8..16) = tile 1 回退
        let west = with_art.pixel(3, 8);
        let east = with_art.pixel(12, 8);
        assert_ne!(west, plain.pixel(3, 8), "有图槽位应与程序配色不同 {west:?}");
        assert_eq!(east, plain.pixel(12, 8), "缺图槽位应与程序配色完全一致");
    }

    /// DotA 6.83d 的 w3e 地块表（w3cli map terrain 实测）；与真图相关的测试共用
    const DOTA_TILESETS: [[u8; 4]; 9] = [
        *b"Cdrt", *b"Cdrd", *b"Cvin", *b"Cgrs", *b"Clvg", *b"Zvin", *b"Zbks", *b"Ndrd", *b"Arck",
    ];
}
