//! 命令行界面定义（clap）。
//!
//! 只放参数结构，不放实现——分发在 `main.rs`，各命令域的实现
//! 在同名模块（mpq/map/bake/render/...）里。

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "w3cli", version, about = "war3rs 工具集")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// 测量对局 tick、视图投影与独立寻路的 p95/p99（墙钟仅用于报告）
    TickBench {
        #[arg(long)]
        map: Option<PathBuf>,
        #[arg(long)]
        game: Option<PathBuf>,
        #[arg(long, default_value_t = 200)]
        warmup: u32,
        #[arg(long,default_value_t=1000,value_parser=clap::value_parser!(u32).range(1..=1000000))]
        ticks: u32,
        #[arg(long)]
        out: PathBuf,
    },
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
    /// 验收台账分析：serve --ledger 落盘的 ledger.tsv 汇总
    /// （进出场/逐玩家操作/拒绝分解/帧账/终局——真人链第 4 条的分析面）
    Ledger {
        /// 台账文件（serve --ledger <dir> 下的 ledger.tsv）
        file: PathBuf,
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
    /// 校验录像：在全新世界上重放，逐检查点比对哈希（分叉即非零退出）。
    /// 脚本局录像（serve --map 落盘）另需 --map/--game 重建世界
    Replay {
        /// 录像文件（.w3r）
        file: PathBuf,
        /// 地图路径（脚本局重放：组装链重建世界）
        #[arg(long)]
        map: Option<PathBuf>,
        /// 游戏安装目录（脚本局重放：引擎脚本/对象数据）
        #[arg(long)]
        game: Option<PathBuf>,
    },
    /// desync 对拍：两份录像逐记录比对，把"何时开始不一样"钉到 tick 与命令
    /// （逐条一致 = 零退出；不可比/分叉 = 非零退出，可当门禁用）
    Desync {
        /// 录像 A（.w3r）
        a: PathBuf,
        /// 录像 B（.w3r）
        b: PathBuf,
    },
    /// 起服务端：TCP 长度前缀传输，20Hz 推送按迷雾过滤的快照（Ctrl-C 退出）
    Serve {
        /// 监听地址
        #[arg(long, default_value = "127.0.0.1:7777")]
        addr: String,
        /// 录像输出目录（对局结束时写 .w3r；不填则不落盘）
        #[arg(long)]
        replay_dir: Option<PathBuf>,
        /// 验收台账目录（全程写 ledger.tsv：进出场/逐令提交/受理与生效期
        /// 拒绝/帧账/终局——真人链第 4 条「记录每项操作、拒绝和网络流」）
        #[arg(long)]
        ledger: Option<PathBuf>,
        /// 观战延迟窗（tick，20Hz）：观察位看到的帧恒滞后实况 N tick（4.2；0 = 直播）
        #[arg(long, default_value_t = 0)]
        spectate_delay: u32,
        /// 地图路径（ADR-0010）：给出则跑真图脚本世界（serve --map），
        /// 缺省为合成 3v3
        #[arg(long)]
        map: Option<PathBuf>,
        /// 游戏安装目录（--map 时装载对象数据/前奏用；缺省探测 testdata）
        #[arg(long)]
        game: Option<PathBuf>,
        /// 启用辅助选人、归属补丁和 AI（诊断用途，不能作为真人验收）
        #[arg(long, requires = "map")]
        assisted: bool,
        /// 单人组局（轨道⑩ S1，docs/SOLO.md）：裸组装 + 9 个内置 bot 客户端
        /// 走真人 TCP 径驱动（先连占 0..8 座）；人类 = 之后连入的第一个
        /// 客户端（第 10 座），聊天 -ap/-random 自主参与，驱动器零介入
        #[arg(long, requires = "map", conflicts_with = "assisted")]
        solo: bool,
        /// 模拟步长（毫秒）：默认 50 = 实时 20Hz；快进档调小（e2e 形 5）
        #[arg(long, default_value_t = 50)]
        tick_ms: u64,
        /// 每次唤醒推进的 tick 数：默认 1 = 实时；快进档 >1（e2e 形 20）。
        /// 模拟语义不变——下发/背压/关键帧逐 tick 照旧，只是时钟被快进
        #[arg(long, default_value_t = 1)]
        burst: u32,
    },
    /// 平台内网面（4.5 P1-d2b）：lobby 分配 → 起对局 → 名册定槽 → 终局
    /// 战报/缺席上报（gs 进程形态；feature intapi）
    #[cfg(feature = "intapi")]
    Intapi {
        /// 内网面监听地址
        #[arg(long, default_value = "127.0.0.1:9100")]
        addr: String,
        /// 地图路径（给出则跑真图脚本世界；缺省 builtin 3v3）
        #[arg(long)]
        map: Option<PathBuf>,
        /// 游戏安装目录（--map 时用；缺省探测 testdata）
        #[arg(long)]
        game: Option<PathBuf>,
        /// 辅助选人、归属补丁和 AI（显式启用，仅诊断用途）
        #[arg(long)]
        heroes: bool,
        /// 模拟步长（毫秒，默认 50 实时；快进档调小）
        #[arg(long, default_value_t = 50)]
        tick_ms: u64,
        /// 每次唤醒推进 tick 数（默认 1；快进档 >1）
        #[arg(long, default_value_t = 1)]
        burst: u32,
        /// lobby 内网面地址（战报/缺席上报目标；缺省不上报）
        #[arg(long)]
        lobby: Option<String>,
        /// gs 身份（心跳载荷用；与 --lobby 双全才启 10s 心跳循环）
        #[arg(long)]
        gs_id: Option<String>,
        /// 房间令牌 HS256 密钥（hex；缺省空 = 本地演示）
        #[arg(long, default_value = "")]
        room_key: String,
        /// 内网调用 HMAC 密钥（hex；缺省空 = 本地演示）
        #[arg(long, default_value = "")]
        internal_key: String,
        /// 录像输出目录
        #[arg(long)]
        replay_dir: Option<PathBuf>,
    },
    /// 真客户端：连上服务器，用只读视图驱动机器人打一局（组装层 w3game；Bevy 客户端的无头前身）
    Client {
        /// 服务器地址
        #[arg(long, default_value = "127.0.0.1:7777")]
        addr: String,
        /// 昵称
        #[arg(long, default_value = "w3cli")]
        name: String,
        /// 沉默玩家：占玩家槽但不发命令（单侧迷雾流）
        #[arg(long)]
        watch: bool,
        /// 观察位：不占玩家槽、全量无迷雾流（与 --watch 互斥，同时给出以本旗为准）
        #[arg(long)]
        spectate: bool,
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
        /// 3D 出帧：地形三角面 + 真地表贴图 + 圆影 + 真模型单位（要 --game）
        #[arg(long = "3d", requires = "game")]
        three_d: bool,
        /// 3D 用的游戏安装目录（地形贴图与单位模型都从这里读）
        #[arg(long)]
        game: Option<PathBuf>,
        /// 3D 视角方位角（度）
        #[arg(long = "3d-yaw", default_value_t = 35.0, requires = "three_d")]
        yaw: f32,
        /// 3D 俯视角（度，90 = 正俯视）
        #[arg(long = "3d-pitch", default_value_t = 52.0, requires = "three_d")]
        pitch: f32,
        /// 不画单位（只看地形与镜头，排查用）
        #[arg(long, requires = "three_d")]
        no_units: bool,
        /// 真图局（R3.3）：复用 serve 组装链跑真图脚本世界（选人/AI 全链），
        /// 观察位视角看全图；单位模型按 rawcode 逐英雄取型（惰性装载）
        #[arg(long, requires = "three_d")]
        map: Option<PathBuf>,
    },
    /// 实时观战：连服务器开窗口看对局（需 --features window，组装层 w3game，先起 serve）
    #[cfg(feature = "window")]
    Watch {
        /// 服务器使用的同一地图归档；连接真实地图对局时必填，握手校验指纹。
        #[arg(long)]
        map: Option<PathBuf>,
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
        /// 以观察位加入：全量无迷雾视图、不可发命令
        #[arg(long)]
        spectate: bool,
        /// 游戏安装目录：从 war3.mpq 等抽单位图标做美术（缺省色块）
        #[arg(long)]
        art: Option<PathBuf>,
        /// 旧版 2D 单位观感（色块/图标）：默认已用 3D 模型渲染（需 --art
        /// 与 --map 双全，缺档单位本就回退 2D）——本旗标是低配机/对照档
        #[arg(long)]
        flat_units: bool,
        /// 平面 2D 地形档（W7 前的默认观感）：默认已用 GPU 斜视 3D 地形
        /// （需 --art 与 --map 双全）——本旗标是低配机/像素对照档
        #[arg(long)]
        flat_terrain: bool,
    },
    /// 地图漫游窗口（M1）：烘焙底图 + WASD/滚轮漫游，免服务器（需 --features window）
    #[cfg(feature = "window")]
    View {
        /// 地图归档（.w3x/.w3m；只需 w3i+w3e，保护图也能看）
        archive: PathBuf,
        /// 游戏安装目录：给出则铺真地形贴图（缺图地块回退程序配色）
        #[arg(long)]
        game: Option<PathBuf>,
        /// 每地块像素数（烘焙分辨率）
        #[arg(long, default_value_t = 8)]
        px_per_tile: u32,
        #[arg(long, default_value_t = 1280)]
        width: u32,
        #[arg(long, default_value_t = 720)]
        height: u32,
        /// 初始缩放（像素/世界单位；缺省整图入画与游戏视角取大者）
        #[arg(long)]
        scale: Option<f32>,
        /// 无人值守：开窗 N 秒后截图到该路径并退出
        #[arg(long)]
        shot: Option<PathBuf>,
        /// 截图前等待的秒数
        #[arg(long, default_value_t = 3.0)]
        shot_after: f32,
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
    /// 真图 native 覆盖率剖面：e2e 同构链路跑 config+main（可注入 chat/泵），
    /// 桩化 native 按调用频次降序——数据驱动选刀的依据（M4 验收项）
    Coverage {
        /// 地图归档（.w3x/.w3m）
        archive: PathBuf,
        /// 游戏安装目录（前奏 common.j/Blizzard.j、war3.mpq 来源）
        #[arg(long)]
        game: PathBuf,
        /// 逐槽注入的聊天指令（如 -ap；可多次，缺省不注入）
        #[arg(long = "chat", allow_hyphen_values = true)]
        chat: Vec<String>,
        /// 泵的 tick 数（20Hz；0 = 只跑 config+main 的初始化剖面）
        #[arg(long, default_value_t = 0)]
        ticks: u32,
        /// 桩化清单列出条数
        #[arg(long, default_value_t = 20)]
        top: usize,
        /// 独立 native 调用覆盖报告（JSON）；不代表机制对拍或真人可玩。
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// 模型资产：MDX 结构走读（轨道⑧ R0——chunk 目录 + 动画序列 + 贴图表）
    Mdx {
        #[command(subcommand)]
        cmd: MdxCmd,
    },
    /// 贴图资产：BLP 结构走读与全量体检（轨道⑧——1:1 复刻的前置覆盖率检查）
    Blp {
        #[command(subcommand)]
        cmd: BlpCmd,
    },
    /// 声音资产：WAV/MP3 结构走读与全量体检（轨道⑨ A0——格式实证清点）
    Audio {
        #[command(subcommand)]
        cmd: AudioCmd,
    },
}

#[derive(Subcommand)]
pub enum AudioCmd {
    /// 单条声音明细：格式 tag / 声道 / 采样率 / chunk 目录（或 MP3 帧直方图）
    Info {
        /// 磁盘上的声音文件；与 --game/--name 二选一
        file: Option<PathBuf>,
        /// 游戏安装目录（从 MPQ 级联里取声音）
        #[arg(long, requires = "name")]
        game: Option<PathBuf>,
        /// 归档内条目名（如 units\\human\\footman\\footmanyesattack1.wav）
        #[arg(long, requires = "game")]
        name: Option<String>,
    },
    /// 全量扫描：MPQ 级联里所有 .wav/.mp3 走一遍，报格式分布与失败点（A0 验收工具）
    Scan {
        /// 游戏安装目录（含 war3.mpq 等）
        #[arg(long)]
        game: PathBuf,
        /// 条目名前缀（大小写不敏感；空串 = 全部）
        #[arg(long, default_value = "")]
        filter: String,
        /// 最多解析多少条（0 = 不限）
        #[arg(long, default_value_t = 0)]
        limit: usize,
        /// 逐条解码全样本（A2 验收）：WAV 直取 / MP3 经 symphonia，报时长/峰值/静音
        #[arg(long, default_value_t = false)]
        decode: bool,
    },
}

#[derive(Subcommand)]
pub enum BlpCmd {
    /// 单张贴图清单：存储变体 / 尺寸 / mip / alpha（可顺带解成 PNG）
    Info {
        /// 磁盘上的 .blp 文件；与 --game/--name 二选一
        file: Option<PathBuf>,
        /// 游戏安装目录（从 MPQ 级联里取贴图）
        #[arg(long, requires = "name")]
        game: Option<PathBuf>,
        /// 归档内条目名（如 replaceabletextures\teamcolor\teamcolor00.blp）
        #[arg(long, requires = "game")]
        name: Option<String>,
        /// 把 mip0 解成 PNG 写到这里
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
    /// 全量扫描：安装目录里所有 .blp 走一遍，报覆盖率与失败点
    Scan {
        /// 游戏安装目录（含 war3.mpq 等）
        #[arg(long)]
        game: PathBuf,
        /// 条目名前缀（大小写不敏感；空串 = 全部）
        #[arg(long, default_value = "")]
        filter: String,
        /// 最多处理多少张（0 = 不限）
        #[arg(long, default_value_t = 0)]
        limit: usize,
        /// 只解结构不解像素（快，但查不出 JPEG 熵流问题）
        #[arg(long)]
        no_decode: bool,
    },
}

#[derive(Subcommand)]
pub enum MdxCmd {
    /// 单模型结构清单：chunk 目录 + 动画序列 + 贴图表
    Info {
        /// 磁盘上的 .mdx 文件；与 --game/--name 二选一
        file: Option<PathBuf>,
        /// 游戏安装目录（从 MPQ 级联里抽模型）
        #[arg(long, requires = "name")]
        game: Option<PathBuf>,
        /// 归档内条目名（如 units\human\footman\footman.mdx）
        #[arg(long, requires = "game")]
        name: Option<String>,
        /// 逐条列出动画序列（缺省只列前 12 个名字）
        #[arg(long)]
        sequences: bool,
    },
    /// 全量扫描：安装目录里所有 .mdx 走一遍，报结构统计与失败点（R0 验收工具）
    Scan {
        /// 游戏安装目录（含 war3.mpq 等）
        #[arg(long)]
        game: PathBuf,
        /// 条目名前缀（大小写不敏感；默认 units\）
        #[arg(long, default_value = "units\\")]
        filter: String,
        /// 最多解析多少个（0 = 不限）
        #[arg(long, default_value_t = 0)]
        limit: usize,
    },
    /// 静帧渲染：按绑定姿势把模型画成一张 PNG（R1 验收工具，无需 GPU）
    Render {
        /// 磁盘上的 .mdx 文件；与 --game/--name 二选一
        file: Option<PathBuf>,
        /// 游戏安装目录（贴图从 MPQ 级联里取；给 --file 时也要它才带贴图）
        #[arg(long)]
        game: Option<PathBuf>,
        /// 归档内条目名（如 units\human\footman\footman.mdx）
        #[arg(long, requires = "game")]
        name: Option<String>,
        /// 按单位 rawcode 渲染（如 hfoo/Hamg）——走对象数据的 umdl 模型路径，
        /// R3 的数据半边
        #[arg(long, requires = "game")]
        unit: Option<String>,
        /// 输出 PNG 路径
        #[arg(short, long, default_value = "model.png")]
        out: PathBuf,
        /// 画布边长（像素）
        #[arg(long, default_value_t = 512)]
        size: u32,
        /// 观察方位角，单位度（0 = 从模型正面看）
        #[arg(long, default_value_t = 35.0)]
        yaw: f32,
        /// 俯视角，单位度
        #[arg(long, default_value_t = 30.0)]
        pitch: f32,
        /// 队伍色序号（0..=23），用于 ReplaceableTextures\TeamColor
        #[arg(long, default_value_t = 0)]
        team: u8,
        /// 关闭光照（只出贴图原色，排查 UV）
        #[arg(long)]
        no_shade: bool,
        /// 全部双面（排查面朝向反了）
        #[arg(long)]
        double_sided: bool,
        /// 只画某个 geoset（排查用）
        #[arg(long)]
        only_geoset: Option<usize>,
        /// 关掉 billboard（面片不再转向镜头，排查"朝向"用）
        #[arg(long)]
        no_billboard: bool,
        /// 关掉特效（R5：粒子/飘带不画，对照用）
        #[arg(long)]
        no_fx: bool,
        /// 播放哪个动画序列（如 Stand / Walk / Attack；不给就是绑定姿势）
        #[arg(long)]
        sequence: Option<String>,
        /// 序列内的归一化位置（0 = 起始帧，1 = 末帧）
        #[arg(long, default_value_t = 0.0)]
        time: f32,
    },
}

#[derive(Subcommand)]
pub enum MapCmd {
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
    /// 地形 3D 斜视出图（w3e 高度场 + 真贴图 + 水面）
    Render3d {
        archive: PathBuf,
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// 输出边长（像素）
        #[arg(short, long, default_value_t = 1024)]
        size: u32,
        /// 观察方位角（度）
        #[arg(long, default_value_t = 35.0)]
        yaw: f32,
        /// 俯视角（度，90 = 正俯视，0 = 平视）
        #[arg(long, default_value_t = 52.0)]
        pitch: f32,
        /// 每世界单位像素数；不给则按整图自动取景
        #[arg(long, default_value_t = 0.0)]
        scale: f32,
        /// 取景中心（世界坐标 x,y）；配合 --scale 就是放大看某一处
        #[arg(long, num_args = 2, value_names = ["X", "Y"], allow_hyphen_values = true)]
        center: Option<Vec<f32>>,
        /// 游戏安装目录：给出则铺真地形贴图（Terrain.slk + 地形 BLP）与装饰物
        #[arg(long)]
        game: Option<PathBuf>,
        /// 关掉地表类型过渡层（回到按地块硬切，对照/排查用）
        #[arg(long)]
        no_blend: bool,
        /// 关掉装饰物阴影贴花（对照用）
        #[arg(long)]
        no_shadows: bool,
        /// 强制开距离雾（用图的 w3i 参数——DotA 自身 fog_type=0，默认不雾）
        #[arg(long)]
        fog: bool,
        /// 强制关距离雾（图的 fog_type 非 0 时默认会开）
        #[arg(long)]
        no_fog: bool,
        /// 地图动画时钟（毫秒）：装饰物按各自的 stand 序列 + 相位采样这一刻；
        /// 0 也会因相位不同而不同于绑定姿势
        #[arg(long, default_value_t = 0.0)]
        time: f32,
        /// 不画装饰物（只看地形，出图更快）
        #[arg(long)]
        no_doodads: bool,
        /// 关掉水面真贴图（回到按深度分档的程序配色，对照/排查用）
        #[arg(long)]
        no_water_tex: bool,
        /// 关掉 mip（永远采第 0 级贴图）：对照远景噪点用
        #[arg(long)]
        no_mip: bool,
        /// 关掉崖面模型（悬崖层跳变处回到陡插值坡，对照/排查用）
        #[arg(long)]
        no_cliffs: bool,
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
pub enum MpqCmd {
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
