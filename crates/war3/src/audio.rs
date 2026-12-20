//! 音频消费链静态契约（E-0129 产品化，摘要 `evidence/summaries/e0129-audio.txt`）。
//!
//! 六环消费链——查找（点击音/复选音同体异门）→ 屏乐变体枚举/加载 → 播放引擎核
//! （3D 距离裁剪+优先级+随机音量扰动+HSOUND 提交）→ 停止/按类停 → 循环帧
//! （HLOOPINGSOUND）→ 音量/静音（UI 音状态机+通道类位门）——加 SND 资产装载与
//! 屏切换会话对，及 mss32 边界包装层 18 行映射。
//!
//! 位表逐位语义（`DAT_6fb694a4` bit↔偏好键）＝E-0129 未决②，2026-12-10 由
//! E-0279 增补⑮/⑯③ 收口（执行级），产品面见 [`category`]：七键掩码、清/置/差集
//! 语义与联动体；播放入口按位判读（**bit3 置=开、清=禁**）。
//!
//! 未取证面不实现（E-0129 未决①③④⑤原样保留）：`_DAT_6fb696b0` 通道总门逐位、
//! Storm Ordinal_501/504/507/508/509 语义名、引擎核中间层 FUN_6f16f0d0/FUN_6f171ba0、
//! Mss32 序号导出通道。运行时行为（混音实参/时序/3D 提供器枚举/真设备输出）不在
//! 本表，留 harness。

mod backend;
pub mod category;
pub mod drain_circ;
mod director;
pub mod music_cascade;
pub mod notif_fwdpad;
pub mod notif_upstream;
mod pool;
mod pooled_playback;
pub mod sm_console;

pub use backend::{
    AudioBackend, BackendCall, NullBackend, PlayChannel, PlayRequest, RecordingBackend, StopScope,
};
pub use director::{
    distance_cutoff, select_variant, select_variant_core, ui_volume_route, AudioDirector,
    LoopFrameState, NameResolver, ScreenMusicOutcome, UiVolumeEntry, UiVolumeRoute, VariantMode,
};
pub use pool::{
    fnv1a_64, parse_wav, AudioPool, AudioPoolError, PooledSound, SoundKind, SoundSource, WavFormat,
};
pub use pooled_playback::{
    PageMusicPlay, PooledPlay, PooledSummary, SoundFamily, TransitionReport,
};

/// 消费链 FUN 锚（E-0129 事实③-⑩；callers 计数为 e129a raw 实测）。
pub mod chain {
    /// 环1 查找：点击音（纯转发 [`CHECK_FIND`]，体 67B；callers=57——E-0064/E-0108
    /// 槽59 双包装 0x6f296000/0x6f296030 在表）。与
    /// [`crate::glue::controls::behavior::CLICK_SOUND`] 同址。
    pub const CLICK_FIND: u32 = 0x6f33_b500;
    /// 环1 查找：复选音/通用查找（master 门 `DAT_6fb694a4 bit3`；bit8 →
    /// [`PLAY_CORE`] 全零参播=点击音直配一线；callers=36）。与
    /// [`crate::glue::controls::behavior::CHECK_SOUND`] 同址。
    pub const CHECK_FIND: u32 = 0x6f33_bc20;
    /// 环2 屏乐查找/变体枚举（1030B：`%s_V%d` 再版本化→`Ordinal_504` find-first
    /// 循环收集→随机/模选变体；callers=6 含 SetScreen `0x6f2e6520`）。
    pub const SCREEN_MUSIC_LOOKUP: u32 = 0x6f33_b540;
    /// 环2 变体枚举域设定（`Ordinal_501("Music"@0x6fb69510)`）。
    pub const VARIANT_ENUM_START: u32 = 0x6f33_ce60;
    /// 环3 变体播放（清挂起句柄→gate bit9→建乐轨）。
    pub const SCREEN_MUSIC_PLAY: u32 = 0x6f33_b670;
    /// 环3 乐轨体（`FUN_6f1445d0` 建轨+`Ordinal_501` 载名；失败置
    /// `DAT_6fb69494`+0.08f 定时）。
    pub const SCREEN_MUSIC_TRACK: u32 = 0x6f33_b770;
    /// 环3 播放引擎核（5,828B：master 门→系统对象→**3D 距离裁剪**（听者
    /// `DAT_6fbe61b0/b8` 与源 +0xc/+0x10/+0x14 三维距离平方 vs 上限 +0x50）→
    /// 优先级（+0x38 基值+flags&0x400 加 +0x70）→随机音量扰动→文件名拼装→提交）。
    pub const PLAY_CORE: u32 = 0x6f32_da10;
    /// 环3 随机音量扰动体（+0x30/+0x34 边界，`(rand&0x7fffff|0x3f800000)` 插值）。
    pub const VOLUME_JITTER: u32 = 0x6f32_4bd0;
    /// 环3 文件名拼装体。
    pub const NAME_BUILD: u32 = 0x6f33_27a0;
    /// 环3.5 HSOUND 引擎核（2,585B：槽上限 `DAT_6fbda534`、HSOUND 池、提交/收尾；
    /// 体中零 AIL 直呼——mss32 边界在包装层）。
    pub const SUBMIT_ENGINE: u32 = 0x6f14_4e30;
    /// 环4 音乐全停（`DAT_6fbe5b60` 门→按类停+三全局句柄逐清；callers=5 含
    /// CModelCinematic 清场 `0x6f1c2a10`）。
    pub const SCREEN_MUSIC_STOP: u32 = 0x6f33_d870;
    /// 环4 停止内层。
    pub const STOP_INNER: u32 = 0x6f33_d940;
    /// 环4 按类停（虚槽+0x18+类表 `0x6f988670`/`0x6f988338` 可达判定）。
    pub const STOP_BY_CLASS: u32 = 0x6f32_f200;
    /// 环5 循环帧入口（`DAT_6fbe5494 bit0` 门；callers=2：SetScreen+战役场景装载
    /// `FUN_6f2ce650`——E-0123 事实③互证）。
    pub const LOOP_FRAME: u32 = 0x6f2a_fb60;
    /// 环5 HLOOPINGSOUND 创建（`Ordinal_401(0x1d4,"HLOOPINGSOUND")` 分配）。
    pub const LOOP_CREATE: u32 = 0x6f33_9670;
    /// 环5 循环帧启动（音量 0 告警串）。
    pub const LOOP_START: u32 = 0x6f33_ba00;
    /// 环6 UI 音量状态机（630B：双门→+0x34 三态 {忙拒/收尾/直配}→存五字段→注册；
    /// callers=32=每屏点击音量面+E-0120 三 tab/模式应用）。
    pub const UI_VOLUME: u32 = 0x6f32_25f0;
    /// 环6 UI 音收尾体。
    pub const UI_VOLUME_FINISH: u32 = 0x6f33_e070;
    /// 环6 通道类位屏蔽包装（`_DAT_6fb696b0&tag` 总门+逐位
    /// {0x20→bit4,0x40→bit5,0x80→bit6,0x100→bit31,0x200→bit8,0x400→bit10}→[`PLAY_CORE`]）。
    pub const CHANNEL_GATE: u32 = 0x6f33_b890;
    /// SND 资产装载（E-0125 魔数分派 'SND' 支路：首字符 F/A/M/K 位屏蔽→哈希查重
    /// →类位门播；callers=2 与 E-0125 完全一致）。
    pub const SND_LOAD: u32 = 0x6f33_b210;
    /// 屏切换会话交接·存（`DAT_6fbe5d88`；callers=3 含 SetScreen）。
    pub const SESSION_STORE: u32 = 0x6f33_92c0;
    /// 屏切换会话交接·懒单例（callers=3 含 CGlueMgr 构造 `0x6f2a78c0`=入场音乐面）。
    pub const SESSION_INIT: u32 = 0x6f2c_2720;
}

/// 全局/数据表锚（E-0129 事实③-⑩；位语义逐位未决②）。
pub mod global {
    /// master 旗标字（类别位字；bit3=音效总门、bit8=点击直配门、bit9=屏乐门；
    /// 初值与七键掩码单源见 [`category`]，E-0129 未决② 已由 E-0279 增补⑯③ 收口）。
    pub const MASTER_FLAGS: u32 = 0x6fb6_94a4;
    /// master 对象指针对（虚槽+0xc 断言宿主）。
    pub const MASTER_OBJECT: u32 = 0x6fb6_9490;
    /// 屏乐独立锁存 `0x6fb6949c`（bit9 差集经 `FUN_6f339290` 写；与 bit9 两位齐才放行）。
    pub const MASTER_ALT_GATE: u32 = 0x6fb6_949c;
    /// 屏乐装载失败旗标。
    pub const MUSIC_LOAD_FAILED: u32 = 0x6fb6_9494;
    /// 3D 听者位姿对（+8=`0x6fbe61b8`）。
    pub const LISTENER_3D: u32 = 0x6fb_e61b0;
    /// HSOUND 槽上限。
    pub const HSOUND_CAP: u32 = 0x6fb_da534;
    /// Miles 数字驱动对象（`_AIL_open_stream` 引用）。
    pub const DIGITAL_DRIVER: u32 = 0x6fb_da510;
    /// 按类停类表 A（[`chain::STOP_BY_CLASS`] 消费）。
    pub const CLASS_TABLE_A: u32 = 0x6f98_8670;
    /// 按类停类表 B。
    pub const CLASS_TABLE_B: u32 = 0x6f98_8338;
    /// SND 名哈希查重表（0xc 步进桶+4 键比较）。
    pub const SND_HASH_TABLE: u32 = 0x6fb_e61e0;
    /// 音频会话对象槽（SetScreen 写）。
    pub const AUDIO_SESSION: u32 = 0x6fb_e5d88;
    /// 屏乐挂起句柄对（+cc）。
    pub const PENDING_MUSIC: u32 = 0x6fb_e61d0;
    /// 音乐活动门（停止链头消费）。
    pub const MUSIC_ACTIVE: u32 = 0x6fb_e5b60;
    /// 音乐全局句柄组（+0x5b5c）。
    pub const MUSIC_HANDLES: u32 = 0x6fb_e5b5c;
    /// 循环帧单例（HLOOPINGSOUND 懒建）。
    pub const LOOP_SINGLETON: u32 = 0x6fb_e5490;
    /// 循环帧旗标（bit0 门）。
    pub const LOOP_FLAG: u32 = 0x6fb_e5494;
    /// 循环帧查询句柄。
    pub const LOOP_QUERY: u32 = 0x6fb_e5498;
    /// 屏乐变体计数/容量对。
    pub const VARIANT_COUNT: u32 = 0x6fb_e5f7c;
    pub const VARIANT_CAPACITY: u32 = 0x6fb_e5f78;
    /// UI 音 tag 存（收尾体写）。
    pub const UI_AUDIO_TAG: u32 = 0x6fb6_9680;
    /// 通道类位总门（`DAT_6fb696b0`，逐位语义未决②）。
    pub const CHANNEL_GATE_FLAGS: u32 = 0x6fb6_96b0;
}

/// mss32 边界（E-0129 事实①②⑧）。
pub mod mss {
    /// 双二进制（Game.dll/War3.exe）各按名导入 mss32.dll 的函数总数（名集完全同一）。
    pub const IMPORT_TOTAL: usize = 110;
    /// FF15 直呼数（双二进制各 184，逐函数分布完全一致）。
    pub const DIRECT_CALL_SITES: usize = 184;
    /// 仅经 FF25 thunk 转发、零 FF15 直呼的两函数。
    pub const THUNK_ONLY: [&str; 2] = ["_AIL_DLS_open@28", "_AIL_enumerate_3D_providers@12"];

    /// 八族分族计数（事实②；和=110）。
    pub const FAMILY_COUNTS: [(&str, usize); 8] = [
        ("A-system-device-mem", 10),
        ("B-seq-midi-dls", 25),
        ("C-stream", 15),
        ("D-3d-provider-listener-pose", 14),
        ("E-3d-sample", 20),
        ("F-2d-sample", 19),
        ("G-decode-file", 5),
        ("H-callback", 2),
    ];

    /// 一条 AIL 包装层映射（事实⑧/摘要 §3：AIL 名 → 首个 FF15 调用点 → 包装体）。
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct AilWrapper {
        /// mss32 导入名（含 @n 修饰）。
        pub ail_name: &'static str,
        /// 首个 `FF15` 直呼点 VA（IAT 槽前缀调用）。
        pub first_call_va: u32,
        /// 包装体 VA（`0x6f141000–0x6f172000` 音频模块区）。
        pub wrapper_va: u32,
    }

    /// 包装层 18 行（摘要 §3 全表；FF15 计数>0 的映射行）。
    pub const AIL_WRAPPERS: [AilWrapper; 18] = [
        AilWrapper {
            ail_name: "_AIL_startup@0",
            first_call_va: 0x6f14_2412,
            wrapper_va: 0x6f14_23c0,
        },
        AilWrapper {
            ail_name: "_AIL_shutdown@0",
            first_call_va: 0x6f14_5c62,
            wrapper_va: 0x6f14_5a60,
        },
        AilWrapper {
            ail_name: "_AIL_open_digital_driver@16",
            first_call_va: 0x6f14_244a,
            wrapper_va: 0x6f14_23c0,
        },
        AilWrapper {
            ail_name: "_AIL_close_digital_driver@4",
            first_call_va: 0x6f14_2422,
            wrapper_va: 0x6f14_23c0,
        },
        AilWrapper {
            ail_name: "_AIL_set_redist_directory@4",
            first_call_va: 0x6f14_2407,
            wrapper_va: 0x6f14_23c0,
        },
        AilWrapper {
            ail_name: "_AIL_mem_free_lock@4",
            first_call_va: 0x6f14_1c01,
            wrapper_va: 0x6f14_1b50,
        },
        AilWrapper {
            ail_name: "_AIL_last_error@0",
            first_call_va: 0x6f14_25b5,
            wrapper_va: 0x6f14_2570,
        },
        AilWrapper {
            ail_name: "_AIL_allocate_sample_handle@4",
            first_call_va: 0x6f16_ec69,
            wrapper_va: 0x6f16_ec30,
        },
        AilWrapper {
            ail_name: "_AIL_set_named_sample_file@20",
            first_call_va: 0x6f14_1da9,
            wrapper_va: 0x6f14_1d10,
        },
        AilWrapper {
            ail_name: "_AIL_start_sample@4",
            first_call_va: 0x6f17_18c1,
            wrapper_va: 0x6f17_1750,
        },
        AilWrapper {
            ail_name: "_AIL_stop_sample@4",
            first_call_va: 0x6f17_12ec,
            wrapper_va: 0x6f17_12d0,
        },
        AilWrapper {
            ail_name: "_AIL_set_sample_volume@8",
            first_call_va: 0x6f17_12e0,
            wrapper_va: 0x6f17_12d0,
        },
        AilWrapper {
            ail_name: "_AIL_register_EOS_callback@8",
            first_call_va: 0x6f17_18a0,
            wrapper_va: 0x6f17_1750,
        },
        AilWrapper {
            ail_name: "_AIL_open_stream@12",
            first_call_va: 0x6f16_f3b7,
            wrapper_va: 0x6f16_f390,
        },
        AilWrapper {
            ail_name: "_AIL_allocate_3D_sample_handle@4",
            first_call_va: 0x6f16_edf9,
            wrapper_va: 0x6f16_edc0,
        },
        AilWrapper {
            ail_name: "_AIL_set_3D_position@16",
            first_call_va: 0x6f14_5545,
            wrapper_va: 0x6f14_54a0,
        },
        AilWrapper {
            ail_name: "_AIL_set_3D_sample_obstruction@8",
            first_call_va: 0x6f16_cddf,
            wrapper_va: 0x6f16_cbe0,
        },
        AilWrapper {
            ail_name: "_AIL_decompress_ASI@24",
            first_call_va: 0x6f16_8fdb,
            wrapper_va: 0x6f16_8fb0,
        },
    ];

    /// 音频子系统启动一体体（startup+open/close+redist；失败串
    /// `"Error, cannot open Miles digital sound driver!"`）。
    pub const SUBSYS_STARTUP: u32 = 0x6f14_23c0;
    /// HSOUND 播放状态机体（`_AIL_set_named_sample_file`→loop/rate→EOS 回调→start）。
    pub const PLAY_STATE_MACHINE: u32 = 0x6f17_1750;
    /// 流通道体（音乐：`_AIL_open_stream(...,0x60000)`→柄 +0x164/就绪 +0x174）。
    pub const OPEN_STREAM: u32 = 0x6f16_f390;
}

/// 消费链断言/告警串（E-0129 事实⑤⑥⑧；活档 `.rdata` find 验证面）。
pub mod strings {
    /// 3D 距离裁剪断言（播放引擎核）。
    pub const CUTOFF: &str = "sound cutoff at %g, current distance at %g, aborting";
    /// 全局禁音忽略（HSOUND 引擎核）。
    pub const ALL_DISABLED: &str = "All sounds disabled, ignoring play request for sound %s";
    /// Miles 数字驱动打开失败（子系统启动一体）。
    pub const NO_DRIVER: &str = "Error, cannot open Miles digital sound driver!";
    /// 循环帧零音量告警。
    pub const ZERO_VOLUME: &str = "Sound: %s has 0 volume.";
}

/// master 旗标字位掩码（`DAT_6fb694a4`）——**极性以 [`category`] 为准**：
/// bit3 置=音效开、清=禁（`FUN_6f33bc20` 清位时打印 "master sounds disabled,
/// aborting"）；bit8 置=点击全零参直配；bit9 置=屏乐门开（且需独立锁存
/// [`category::MUSIC_LATCH`]）。本模块只作旧名别名，掩码与初值单源在 [`category`]。
pub mod master {
    pub use super::category::{
        CLICK_DIRECT, MUSIC as SCREEN_MUSIC, SFX as SFX_ENABLED, WORD_INITIAL,
    };
}

/// 点击音标签权威表（2026-12-03 E-0279 增补 Q2；`FUN_6f33bc20` 直接 E8 调用
/// 站 34 = 30 静态标签 + 4 动态）。
///
/// 站点= `FUN_6f33bc20("InterfaceClick")` 等直接 E8 对齐指令起点；宿主=所在
/// 函数的连续代码起点（标签装载带锚）。本表=静态语义锚（E-0279 增补②：
/// 站→宿主→标签映射），动态站见 [`ClickDynamicSites`]。
pub mod click_stations {
    /// 点击音查找体 `FUN_6f33bc20`（E-0279 增补①：34 直接 E8 调用站；
    /// 门=全局 `0x6fb694a4` bit3 master sounds disabled）。
    pub const LOOKUP: u32 = 0x6f33_bc20;
    /// master sounds disabled 全局 `0x6fb694a4`（bit3）。
    pub const MASTER_FLAGS: u32 = 0x6fb6_94a4;
    /// master sounds disabled 位掩码（bit3）。
    pub const MASTER_DISABLED: u32 = 0x8;

    /// 一条静态点击音站（E-0279 增补② 30 站表逐行）。
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct StaticStation {
        /// 直接 E8 调用站（指令起点）。
        pub site: u32,
        /// 所在函数连续体起点（标签装载带锚）。
        pub host: u32,
        /// 标签串（`FUN_6f33bc20` 首参 ecx）。
        pub label: &'static str,
    }

    /// 30 静态标签站（E-0279 增补② 站→宿主→标签逐行转录）。
    pub const STATIC_STATIONS: [StaticStation; 30] = [
        StaticStation {
            site: 0x6f29_601b,
            host: 0x6f29_6010,
            label: "InterfaceClick",
        },
        StaticStation {
            site: 0x6f29_656b,
            host: 0x6f29_64a0,
            label: "InterfaceClick",
        },
        StaticStation {
            site: 0x6f29_681f,
            host: 0x6f29_67c0,
            label: "InterfaceClick",
        },
        StaticStation {
            site: 0x6f2c_783b,
            host: 0x6f2c_77b0,
            label: "GameFound",
        },
        StaticStation {
            site: 0x6f2c_7a7e,
            host: 0x6f2c_79d0,
            label: "GameFound",
        },
        StaticStation {
            site: 0x6f2c_9fca,
            host: 0x6f2c_9f20,
            label: "ClanInvitation",
        },
        StaticStation {
            site: 0x6f2c_ab0a,
            host: 0x6f2c_aa60,
            label: "ClanInvitation",
        },
        StaticStation {
            site: 0x6f2d_2979,
            host: 0x6f2d_2950,
            label: "ScoreScreenTabClick",
        },
        StaticStation {
            site: 0x6f2d_cf16,
            host: 0x6f2d_ce30,
            label: "ArrangedTeamInvitation",
        },
        StaticStation {
            site: 0x6f2d_d4e2,
            host: 0x6f2d_d3d0,
            label: "ChatroomTimerTick",
        },
        StaticStation {
            site: 0x6f2e_cb1e,
            host: 0x6f2e_c950,
            label: "NewTournament",
        },
        StaticStation {
            site: 0x6f34_e378,
            host: 0x6f34_e2c0,
            label: "UpkeepLevel",
        },
        StaticStation {
            site: 0x6f34_f241,
            host: 0x6f34_f230,
            label: "QuestLogModified",
        },
        StaticStation {
            site: 0x6f35_164b,
            host: 0x6f35_15c0,
            label: "InGameChatWhat",
        },
        StaticStation {
            site: 0x6f35_7e57,
            host: 0x6f35_7d90,
            label: "SubGroupSelectionChange",
        },
        StaticStation {
            site: 0x6f35_818f,
            host: 0x6f35_8120,
            label: "UpkeepLevel",
        },
        StaticStation {
            site: 0x6f36_dff1,
            host: 0x6f36_da30,
            label: "WayPoint",
        },
        StaticStation {
            site: 0x6f36_e13c,
            host: 0x6f36_e010,
            label: "WayPoint",
        },
        StaticStation {
            site: 0x6f36_e2b5,
            host: 0x6f36_e010,
            label: "WayPoint",
        },
        StaticStation {
            site: 0x6f36_e63d,
            host: 0x6f36_e480,
            label: "WayPoint",
        },
        StaticStation {
            site: 0x6f36_e898,
            host: 0x6f36_e480,
            label: "WayPoint",
        },
        StaticStation {
            site: 0x6f37_5e1f,
            host: 0x6f37_5ca0,
            label: "SubGroupSelectionChange",
        },
        StaticStation {
            site: 0x6f38_bb13,
            host: 0x6f38_ba80,
            label: "PauseGame",
        },
        StaticStation {
            site: 0x6f38_bca0,
            host: 0x6f38_bbf0,
            label: "PauseGame",
        },
        StaticStation {
            site: 0x6f38_be42,
            host: 0x6f38_bd50,
            label: "PauseGame",
        },
        StaticStation {
            site: 0x6f39_34de,
            host: 0x6f39_3280,
            label: "MapPing",
        },
        StaticStation {
            site: 0x6f40_9b7d,
            host: 0x6f40_9aa0,
            label: "RallyPointPlace",
        },
        StaticStation {
            site: 0x6f52_4a3e,
            host: 0x6f52_4870,
            label: "ItemGet",
        },
        StaticStation {
            site: 0x6f54_e599,
            host: 0x6f54_e550,
            label: "ItemGet",
        },
        StaticStation {
            site: 0x6f67_362a,
            host: 0x6f67_35c0,
            label: "AutoCastButtonClick",
        },
    ];

    /// 单一静态站查询（按调用站）。
    pub fn static_label(site: u32) -> Option<&'static str> {
        STATIC_STATIONS
            .iter()
            .find(|s| s.site == site)
            .map(|s| s.label)
    }

    /// 全部静态标签清单（断言面：标签正则出现序）。
    pub fn labels_sorted() -> Vec<&'static str> {
        let mut v: Vec<&'static str> = STATIC_STATIONS.iter().map(|s| s.label).collect();
        v.sort_unstable();
        v
    }

    /// 一条动态点击音站（E-0279 增补① 4 动态站分类）。
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct DynamicSite {
        pub site: u32,
        pub host: u32,
        /// 动态标签类别：命令反馈 switch / 调用方参数 / 构建体种族后缀。
        pub kind: DynamicKind,
    }

    /// 动态站类别（E-0279 增补① 4 动态站）。
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum DynamicKind {
        /// 0x6f34fd0c 命令反馈 switch（8 错音标签，无命中→stop `FUN_6f33b4f0`）。
        CommandFeedback,
        /// 0x6f35a0d9 调用方参数（ecx=ebx 标签实参承接）。
        CallArg,
        /// 0x6f3c401a/0x6f3c420f "PlaceBuilding"+种族后缀（构建体 `6f3255d0`）。
        PlaceBuilding,
    }

    /// 4 动态站（E-0279 增补①）。
    pub const DYNAMIC_SITES: [DynamicSite; 4] = [
        DynamicSite {
            site: 0x6f34_fd0c,
            host: 0x6f34_fc10,
            kind: DynamicKind::CommandFeedback,
        },
        DynamicSite {
            site: 0x6f35_a0d9,
            host: 0x6f35_a010,
            kind: DynamicKind::CallArg,
        },
        DynamicSite {
            site: 0x6f3c_401a,
            host: 0x6f3c_3c90,
            kind: DynamicKind::PlaceBuilding,
        },
        DynamicSite {
            site: 0x6f3c_420f,
            host: 0x6f3c_4040,
            kind: DynamicKind::PlaceBuilding,
        },
    ];

    /// "PlaceBuilding" + 种族后缀构建体 `FUN_6f3255d0`（E-0279 增补①：
    /// 五族 → 0x6f965e98/ea0/eb0/ea4/eb8 串）。
    pub const PLACE_BUILDING_BUILDER: u32 = 0x6f32_55d0;

    /// 命令反馈 8 错音标签（E-0279 增补①：switch 无命中 → stop `FUN_6f33b4f0`）。
    pub const COMMAND_FEEDBACK_LABELS: [&str; 8] = [
        "NoFoodSound",
        "NoGoldSound",
        "NoLumberSound",
        "NoManaSound",
        "InventoryFullSound",
        "CantPlaceSound",
        "OffBlightUndead",
        "CantRootNightElf",
    ];

    /// 构建体种族后缀（"PlaceBuilding"+后缀——E-0279 增补① 五族串表 0x6f965e98 族）。
    pub const BUILD_RACE_SUFFIXES: [&str; 5] = ["Human", "Orc", "Undead", "NightElf", "Demon"];
}

/// 点击音包装体（E-0279 增补①：三包装体标签/调用站计数）。
pub mod click_wrappers {
    /// `FUN_6f33b500` = `bc20("GlueScreenClick")`（68 直接 E8 调用站——与
    /// [`crate::glue::controls::behavior::CLICK_SOUND`] 同址）。
    pub const GLUE_SCREEN_CLICK: u32 = 0x6f33_b500;
    /// `FUN_6f33b4f0` = `bc20("InterfaceError")`（3 站；命令反馈 no-hit stop 目标）。
    pub const INTERFACE_ERROR: u32 = 0x6f33_b4f0;
    /// `FUN_6f33b330` = `bc20("ConstructingBuilding"+种族后缀)`（3 站）。
    pub const CONSTRUCTING_BUILDING: u32 = 0x6f33_b330;
    /// "InterfaceError" 标签。
    pub const LABEL_INTERFACE_ERROR: &str = "InterfaceError";
    /// "ConstructingBuilding" 标签前缀。
    pub const LABEL_CONSTRUCTING_BUILDING: &str = "ConstructingBuilding";
    /// "GlueScreenClick" 标签。
    pub const LABEL_GLUE_SCREEN_CLICK: &str = "GlueScreenClick";
    /// `FUN_6f33b500` 直接 E8 调用站计数（68）。
    pub const GLUE_SCREEN_CLICK_STATIONS: usize = 68;
    /// `FUN_6f33b4f0` 直接 E8 调用站计数（3）。
    pub const INTERFACE_ERROR_STATIONS: usize = 3;
    /// `FUN_6f33b330` 直接 E8 调用站计数（3）。
    pub const CONSTRUCTING_BUILDING_STATIONS: usize = 3;
}
