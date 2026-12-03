//! 音频消费链静态契约（E-0129 产品化，摘要 `evidence/summaries/e0129-audio.txt`）。
//!
//! 六环消费链——查找（点击音/复选音同体异门）→ 屏乐变体枚举/加载 → 播放引擎核
//! （3D 距离裁剪+优先级+随机音量扰动+HSOUND 提交）→ 停止/按类停 → 循环帧
//! （HLOOPINGSOUND）→ 音量/静音（UI 音状态机+通道类位门）——加 SND 资产装载与
//! 屏切换会话对，及 mss32 边界包装层 18 行映射。
//!
//! 未取证面不实现（E-0129 未决①-⑤原样保留）：`DAT_6fb694a4` 位表逐位语义
//! （bit↔偏好键）、`_DAT_6fb696b0` 通道总门逐位、Storm Ordinal_501/504/507/508/509
//! 语义名、引擎核中间层 FUN_6f16f0d0/FUN_6f171ba0、Mss32 序号导出通道。运行时
//! 行为（混音实参/时序/3D 提供器枚举）不在本表，留 harness。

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
    /// master 旗标字（bit3=master sounds disabled、bit8=点击音直配门、bit9=屏乐门；
    /// 逐位↔偏好键未决②）。
    pub const MASTER_FLAGS: u32 = 0x6fb6_94a4;
    /// master 对象指针对（虚槽+0xc 断言宿主）。
    pub const MASTER_OBJECT: u32 = 0x6fb6_9490;
    /// master 备门（bit9 配合）。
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

// ---------------------------------------------------------------------------
// § 注入接口与编排（E-0029/E-0129 认领刀·刀②）：AudioBackend 注入 trait +
// null/可测后端 + 查找→资产域解析（assetreg 只读消费）→ 播放编排状态机。
//
// **边界（认领块硬边界）**：
// - 真实输出设备面（WASAPI/mss32 本体）**不实现**——归 TR-HARNESS 后置；
//   本节接口即替换点（mss32 不随包，成品资产策略）；
// - 播放核运行期行为（E-0151 +0x10e 生产者/负缓存活插入消费端）沿留不实现
//   ——本节对注册表域只读（解析经注入 resolver），不写负缓存；
// - `DAT_6fb694a4` 位↔偏好键逐位语义（E-0129 未决②）原样透传，不解释。
// ---------------------------------------------------------------------------

/// 播放通道（E-0129 事实⑧：流（音乐）/样本（音效）双通道——`_AIL_open_stream
/// (...,0x60000)` → 柄 +0x164/就绪 +0x174 vs `_AIL_set_named_sample_file` +
/// EOS 回调 + start/resume）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayChannel {
    /// 流通道（音乐；[`mss::OPEN_STREAM`]）。
    Stream,
    /// 样本通道（音效/循环帧；[`mss::PLAY_STATE_MACHINE`]）。
    Sample,
}

/// 播放请求（播放核 [`chain::PLAY_CORE`] → 变体选择+名解析
/// [`chain::NAME_BUILD`]〔**E-0280 勘误**：非路径拼装，是变体表项名解析〕
/// → HSOUND 提交 [`chain::SUBMIT_ENGINE`] 的请求面；字段逐项对 E-0129
/// 事实⑤ 播放核内序）。
#[derive(Debug, Clone, PartialEq)]
pub struct PlayRequest {
    /// 通道（流/样本双通道，事实⑧）。
    pub channel: PlayChannel,
    /// 名解析产物（变体表项/资产域解析后的名或路径——[`chain::NAME_BUILD`] 形）。
    pub name: String,
    /// 音量（随机扰动 [`chain::VOLUME_JITTER`] 后值；0 = 循环帧零音量告警
    /// 路 [`strings::ZERO_VOLUME`]）。
    pub volume: f32,
    /// 优先级（播放核 +0x38 基值 + flags&0x400 加 +0x70 槽值；E-0129 事实⑤）。
    pub priority: u32,
    /// 声明旗标（播放核 flags 域；位语义未决②原样透传）。
    pub flags: u32,
    /// 通道类 tag（[`chain::CHANNEL_GATE`] tag 域；逐位语义未决②原样）。
    pub class_tag: u32,
    /// 循环（HSOUND 状态机 loop 域，E-0129 事实⑧）。
    pub looping: bool,
    /// 3D 源位姿（播放核 3D 距离裁剪源 +0xc/+0x10/+0x14；None = 2D）。
    pub position3d: Option<[f32; 3]>,
}

impl PlayRequest {
    /// 全零参播（E-0129 事实③：`FUN_6f32da10(0,0,0,0,0,0)`——点击音直配
    /// bit8 线；数值域全零 + 名仍随请求）。
    pub fn zeroed(channel: PlayChannel, name: impl Into<String>) -> Self {
        Self {
            channel,
            name: name.into(),
            volume: 0.0,
            priority: 0,
            flags: 0,
            class_tag: 0,
            looping: false,
            position3d: None,
        }
    }
}

/// 停止范围（E-0129 事实④/⑧三形态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopScope {
    /// 按句柄停（[`mss::PLAY_STATE_MACHINE`] 停支 / `FUN_6f1712d0` 形）。
    Handle(u32),
    /// 按类停（[`chain::STOP_BY_CLASS`]：虚槽+0x18 + 类表
    /// [`global::CLASS_TABLE_A`]/[`global::CLASS_TABLE_B`] 可达判定）。
    ByClass(u32),
    /// 音乐全停（[`chain::SCREEN_MUSIC_STOP`]：门 [`global::MUSIC_ACTIVE`]
    /// → 内层 + 三全局句柄逐清）。
    AllMusic,
}

/// 音频后端注入接口（mss32 包装层边界替身——[`mss::AIL_WRAPPERS`] 18 行
/// 的下游）。形状对齐静态契约：play = 流/样本双通道路（E-0129 事实⑧）、
/// stop = 三形态（事实④/⑧）、set_volume = 句柄音量（`FUN_6f1712d0`
/// set_sample_volume 支）。真实输出设备后端归 TR-HARNESS。
pub trait AudioBackend {
    /// 播放：返句柄；`None` = 引擎拒（HSOUND 槽上限 [`global::HSOUND_CAP`]
    /// /驱动缺位 [`strings::NO_DRIVER`] 路等——运行期判定归 harness）。
    fn play(&mut self, req: &PlayRequest) -> Option<u32>;
    /// 停止（三形态）。
    fn stop(&mut self, scope: &StopScope);
    /// 音量（`handle=None` = 会话/流级——屏乐音量面 [`chain::SCREEN_MUSIC_PLAY`]）。
    fn set_volume(&mut self, handle: Option<u32>, volume: f32);
}

impl<T: AudioBackend + ?Sized> AudioBackend for &mut T {
    fn play(&mut self, req: &PlayRequest) -> Option<u32> {
        (**self).play(req)
    }
    fn stop(&mut self, scope: &StopScope) {
        (**self).stop(scope);
    }
    fn set_volume(&mut self, handle: Option<u32>, volume: f32) {
        (**self).set_volume(handle, volume);
    }
}

/// null 后端（无输出设备替身：play 恒 `None`、stop/set_volume 空转）——
/// 无设备环境下的编排放水面（TR-HARNESS 真设备后端替换点）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct NullBackend;

impl AudioBackend for NullBackend {
    fn play(&mut self, _req: &PlayRequest) -> Option<u32> {
        None
    }
    fn stop(&mut self, _scope: &StopScope) {}
    fn set_volume(&mut self, _handle: Option<u32>, _volume: f32) {}
}

/// 可测后端的一次调用记录（`Play` 带分配句柄）。
#[derive(Debug, Clone, PartialEq)]
pub enum BackendCall {
    Play(PlayRequest, u32),
    Stop(StopScope),
    Volume(Option<u32>, f32),
}

/// 记录后端（测试替身：调用序全录，play 自 1 起自增发柄）。
#[derive(Debug, Default, Clone)]
pub struct RecordingBackend {
    pub calls: Vec<BackendCall>,
    next_handle: u32,
}

impl RecordingBackend {
    pub fn new() -> Self {
        Self::default()
    }

    /// 末次播放请求名（测试便捷）。
    pub fn last_play_name(&self) -> Option<&str> {
        self.calls.iter().rev().find_map(|c| match c {
            BackendCall::Play(r, _) => Some(r.name.as_str()),
            _ => None,
        })
    }
}

impl AudioBackend for RecordingBackend {
    fn play(&mut self, req: &PlayRequest) -> Option<u32> {
        self.next_handle += 1;
        let h = self.next_handle;
        self.calls.push(BackendCall::Play(req.clone(), h));
        Some(h)
    }

    fn stop(&mut self, scope: &StopScope) {
        self.calls.push(BackendCall::Stop(*scope));
    }

    fn set_volume(&mut self, handle: Option<u32>, volume: f32) {
        self.calls.push(BackendCall::Volume(handle, volume));
    }
}

/// master 旗标字位掩码（`DAT_6fb694a4`；E-0129 事实③④登记三位；位↔偏好键
/// 逐位语义 = 未决②，原样透传）。
pub mod master {
    /// bit3：master sounds disabled（点击/复选音总门）。
    pub const DISABLED: u32 = 0x8;
    /// bit8：点击音直配（播放核全零参播一线）。
    pub const CLICK_DIRECT: u32 = 0x100;
    /// bit9：屏乐门（与 [`super::global::MASTER_ALT_GATE`] 配合）。
    pub const SCREEN_MUSIC: u32 = 0x200;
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

/// 3D 距离裁剪（E-0129 事实⑤：源三维（+0xc/+0x10/+0x14）与听者
/// [`global::LISTENER_3D`] 距离**平方** vs 源对象 +0x50 上限；越限走
/// [`strings::CUTOFF`] 断言路）。
pub fn distance_cutoff(source: [f32; 3], listener: [f32; 3], cap: f32) -> bool {
    let dx = source[0] - listener[0];
    let dy = source[1] - listener[1];
    let dz = source[2] - listener[2];
    dx * dx + dy * dy + dz * dz > cap
}

/// 变体选择（E-0129 事实④：param_1<0 → 随机 % 计数〔`FUN_6f199400` 形，
/// rand 由调用方注入〕；否则 param_1 模选；零变体 → `None` =「零即退」）。
pub fn select_variant<'a>(variants: &[&'a str], pick: i32, rand: u32) -> Option<&'a str> {
    let n = variants.len();
    if n == 0 {
        return None;
    }
    let idx = if pick < 0 {
        (rand as usize) % n
    } else {
        (pick as u32 as usize) % n
    };
    Some(variants[idx])
}

/// 变体选择模式（E-0280 事实①：声音对象 flags 三位分流——`flags&4` 优先
/// 于 `flags&1`，两者皆无走随机）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VariantMode {
    /// `flags&4`：顺序轮转 `(last+1) % count`（last=-1 回绕 → 0）。
    Sequential,
    /// `flags&1`（无 bit2）：显式索引——**越界即败**（last 置 -1）。
    Explicit(u32),
    /// 默认：`hi32(rand × count)` 无偏模选，重试 ≤11 次避免与上次同曲；
    /// count==1 → 0（不抽 RNG）。
    Random,
}

/// E-0280 变体选择核（`FUN_6f3327a0` 体级转录，142B/14 块）：
/// 零变体 → `(None, last 原样)`（出柄保持 0、尾序号不动——「零即退」）；
/// 显式索引越界 → `(None, -1)`；成功 → `(Some(idx), idx)`（尾序号记忆
/// 写回 `this+0x70`）。随机重试 11 次仍同曲则沿用当前值（体：循环退出后
/// 直接消费）。名解析（体尾 `Ordinal_501(出柄, 表[idx], 容量)`）归调用方
/// ——池面以变体表项即名承载。
pub fn select_variant_core(
    count: usize,
    last: i32,
    mode: VariantMode,
    mut rand: impl FnMut() -> u32,
) -> (Option<usize>, i32) {
    if count == 0 {
        return (None, last);
    }
    let n = count as u32;
    let idx = match mode {
        VariantMode::Sequential => (last as u32).wrapping_add(1) % n,
        VariantMode::Explicit(i) => {
            if n <= i {
                return (None, -1); // 越界即败：出柄 0 + last=-1
            }
            i
        }
        VariantMode::Random => {
            if n == 1 {
                0
            } else {
                let mut picked = 0u32;
                for _ in 0..11 {
                    picked = (((rand() as u64) * (n as u64)) >> 32) as u32;
                    if picked as i32 != last {
                        break;
                    }
                }
                picked
            }
        }
    };
    (Some(idx as usize), idx as i32)
}

/// UI 音状态机路由（E-0129 事实⑦ [`chain::UI_VOLUME`]：+0x34 三态——
/// 2=忙拒；0=收尾路〔先 `FUN_6f09ca50(0xff,0)` 再收尾 [`chain::UI_VOLUME_FINISH`]〕；
/// 1=直配 (0,0)；域外 → `None`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiVolumeRoute {
    /// +0x34==2：忙拒。
    BusyRejected,
    /// +0x34==0：收尾后置（先 (0xff,0) 预呼再应用）。
    FinishThenSet,
    /// +0x34==1：直配 (0,0)。
    DirectSet,
}

/// 状态机态值 → 路由。
pub fn ui_volume_route(state: u32) -> Option<UiVolumeRoute> {
    match state {
        2 => Some(UiVolumeRoute::BusyRejected),
        0 => Some(UiVolumeRoute::FinishThenSet),
        1 => Some(UiVolumeRoute::DirectSet),
        _ => None,
    }
}

/// UI 音量寄存五字段（E-0129 事实⑦：+0x28 时间/+0x2c 音量/+0x38 柄/
/// +0x3c 回调对象/+0x40 tag；注册原语 `FUN_6f7c0480`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiVolumeEntry {
    pub time: u32,
    pub volume: f32,
    pub handle: u32,
    pub callback_obj: u32,
    pub tag: u32,
}

/// 循环帧状态（E-0129 事实⑥ [`chain::LOOP_FRAME`] 域镜像）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoopFrameState {
    /// 旗标字 [`global::LOOP_FLAG`]（bit0 门）。
    pub flag: bool,
    /// 懒建单例句柄 [`global::LOOP_SINGLETON`]（0 = 未建）。
    pub handle: u32,
}

/// 资产域解析（E-0029/E-0129 认领：查找→**资产域解析**〔E-0151/E-0156 域，
/// assetreg API 只读消费〕）。实现方 = assetflow/注册表绑定（只读）。
pub trait NameResolver {
    /// 注册表名 → 值串（miss → `None`；负条目判据归实现方）。
    fn resolve(&self, name: &str) -> Option<String>;
}

impl<F> NameResolver for F
where
    F: Fn(&str) -> Option<String>,
{
    fn resolve(&self, name: &str) -> Option<String> {
        self(name)
    }
}

/// 屏乐编排结果（E-0129 事实④ 环2-3 的会话级产物）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenMusicOutcome {
    /// 屏无音频槽名（槽 music = NULL 指针——E-0029 槽 0 形）。
    NoMusic,
    /// 变体枚举零即退（解析值串无变体）。
    NoVariant,
    /// 屏乐门关（master bit9/备门）。
    Gated,
    /// 已播（含音量 0 告警路——仍播）。
    Played,
    /// 引擎拒（后端 None；装载失败旗标 [`global::MUSIC_LOAD_FAILED`] 置位
    /// + 0.08f 定时形）。
    Rejected,
}

/// 屏切换音频会话编排器（E-0029 描述符表消费 + E-0129 六环状态机接线；
/// 后端注入，真实输出设备归 TR-HARNESS）。
pub struct AudioDirector<B: AudioBackend, R: NameResolver> {
    /// 注入后端。
    pub backend: B,
    /// 资产域解析（只读消费）。
    pub resolver: R,
    /// master 旗标字（[`global::MASTER_FLAGS`] 镜像；未决②原样透传）。
    pub master_flags: u32,
    /// master 备门（[`global::MASTER_ALT_GATE`] 镜像，bit9 配合）。
    pub master_alt_gate: bool,
    /// 3D 听者位姿（[`global::LISTENER_3D`] 镜像）。
    pub listener: [f32; 3],
    /// 距离裁剪上限（源对象 +0x50 域镜像）。
    pub cutoff_cap: f32,
    /// 循环帧状态。
    pub loop_frame: LoopFrameState,
    /// UI 音寄存位（`FUN_6f7c0480` 注册模型镜像；`None` = 空）。
    pub ui_volume: Option<UiVolumeEntry>,
    /// 屏乐装载失败旗标（[`global::MUSIC_LOAD_FAILED`] 镜像；0.08f 定时
    /// [`chain::SCREEN_MUSIC_TRACK`] 形）。
    pub music_load_failed: bool,
    /// 屏乐会话在场旗（[`global::AUDIO_SESSION`] 会话交接——SetScreen 存
    /// [`chain::SESSION_STORE`] / CGlueMgr 构造懒单例 [`chain::SESSION_INIT`]）。
    pub session_present: bool,
}

impl<B: AudioBackend, R: NameResolver> AudioDirector<B, R> {
    /// 入屏编排（E-0129 事实④⑤⑥ 转录）：
    /// ① 会话交接（[`chain::SESSION_STORE`] 形——屏乐会话在场置位）；
    /// ② 屏乐：`music_base`（E-0029 音频槽 music 名）→ 再版本化
    ///    `%s_V%d`（`version` 原样透传——`DAT_6fb592f0` 运行期值未证）→
    ///    资产域解析（**失败回退原名**，E-0129 事实④ `FUN_6f324ad0` 失败
    ///    回退原柄）→ 变体枚举（`';'` 列切分，零即退）→ 变体选择（pick<0
    ///    随机/否则模选）→ master bit9+备门 → [`PlayChannel::Stream`] 播放；
    ///    引擎拒 → 装载失败旗标置位（0.08f 定时形）；
    /// ③ 循环帧：`loop_frame` 名（E-0029 槽 loop_frame）→ 版本化名解析
    ///    （语料键 `GlueScreenLoop_V0/V1` 同族——绑定声明）→ 旗标门
    ///    [`LoopFrameState::flag`] → 旧柄停 → 新柄 0 音量启动
    ///    （[`strings::ZERO_VOLUME`] 告警路仍播）。
    pub fn enter_screen(
        &mut self,
        music_base: Option<&str>,
        loop_frame: Option<&str>,
        version: u32,
        pick: i32,
        rand: u32,
    ) -> ScreenMusicOutcome {
        self.session_present = true;
        let mut outcome = ScreenMusicOutcome::NoMusic;
        if let Some(base) = music_base {
            let versioned = crate::glue::versioned_name(base, version);
            // 失败回退原柄 = 原名（E-0129 事实④）。
            let value = self
                .resolver
                .resolve(&versioned)
                .or_else(|| self.resolver.resolve(base));
            let variants: Vec<&str> = value
                .as_deref()
                .map(crate::assetflow::AssetFlow::split_variants)
                .unwrap_or_default();
            if variants.is_empty() {
                return ScreenMusicOutcome::NoVariant;
            }
            if let Some(name) = select_variant(&variants, pick, rand) {
                if self.master_flags & master::SCREEN_MUSIC == 0 || !self.master_alt_gate {
                    return ScreenMusicOutcome::Gated;
                }
                let req = PlayRequest {
                    channel: PlayChannel::Stream,
                    name: name.to_string(),
                    volume: 1.0,
                    priority: 0,
                    flags: 0,
                    class_tag: 0,
                    looping: false,
                    position3d: None,
                };
                outcome = match self.backend.play(&req) {
                    Some(_) => ScreenMusicOutcome::Played,
                    None => {
                        self.music_load_failed = true;
                        ScreenMusicOutcome::Rejected
                    }
                };
            }
        }
        // 循环帧（事实⑥：flag 门 → 旧柄停 → 新柄 0 音量启动）。
        if let Some(frame) = loop_frame {
            if self.loop_frame.flag {
                let versioned = crate::glue::versioned_name(frame, version);
                let name = self
                    .resolver
                    .resolve(&versioned)
                    .or_else(|| self.resolver.resolve(frame));
                if let Some(name) = name {
                    if self.loop_frame.handle != 0 {
                        self.backend
                            .stop(&StopScope::Handle(self.loop_frame.handle));
                    }
                    let req = PlayRequest {
                        channel: PlayChannel::Sample,
                        name,
                        volume: 0.0,
                        priority: 0,
                        flags: 0x408,
                        class_tag: 0,
                        looping: true,
                        position3d: None,
                    };
                    if let Some(h) = self.backend.play(&req) {
                        self.loop_frame.handle = h;
                    }
                }
            }
        }
        outcome
    }

    /// 离屏停链（E-0129 事实④ + case2 体 vt+0x14c(-1,0) 当前屏音频停形 +
    /// [`chain::SCREEN_MUSIC_STOP`] 三全局句柄逐清）：按类停屏乐 + 循环帧
    /// 柄停 + 会话在场旗清。
    pub fn leave_screen(&mut self) {
        self.backend.stop(&StopScope::ByClass(0));
        if self.loop_frame.handle != 0 {
            self.backend
                .stop(&StopScope::Handle(self.loop_frame.handle));
            self.loop_frame.handle = 0;
        }
        self.backend.stop(&StopScope::AllMusic);
        self.session_present = false;
    }

    /// 屏乐停（FUN_6f33d870=[`chain::SCREEN_MUSIC_STOP`] 单体调用形状——
    /// E-0273 事实③：FUN_6f2e6520 音频槽 -1 支与屏乐查找 miss 支均直调本体）。
    ///
    /// 模型边界：原版体首 [`global::MUSIC_ACTIVE`] 门=运行期读数域未建模，
    /// 停调用形状如实承载；与 [`AudioDirector::leave_screen`]（复合离屏链）
    /// 非同体——SetScreen 体内无前置 leave（E-0273 raw 复读定谳）。
    pub fn stop_screen_music(&mut self) {
        self.backend.stop(&StopScope::AllMusic);
    }

    /// 点击/复选音查找（E-0129 事实③ [`chain::CLICK_FIND`]→
    /// [`chain::CHECK_FIND`] 门序）：bit3 总门 → （复选路 bit8 → 全零参播
    /// [`PlayRequest::zeroed`]）→ 资产域解析 → 样本通道播放。
    pub fn play_click_sound(&mut self, name: &str, check: bool) -> Option<u32> {
        if self.master_flags & master::DISABLED != 0 {
            return None;
        }
        let resolved = self
            .resolver
            .resolve(name)
            .unwrap_or_else(|| name.to_string());
        let mut req = PlayRequest::zeroed(PlayChannel::Sample, resolved);
        if !(check && self.master_flags & master::CLICK_DIRECT != 0) {
            // 非 bit8 直配线：正常参播（音量满幅/常规旗标——播放核随机扰动
            // 前值，扰动本体运行期归 harness）。
            req.volume = 1.0;
        }
        self.backend.play(&req)
    }

    /// 3D 音效播放（E-0129 事实⑤：3D 距离裁剪先行，越限 = [`strings::
    /// CUTOFF`] 断言路不播；2D 直播）。
    pub fn play_sound_3d(&mut self, req: &PlayRequest) -> Option<u32> {
        if let (Some(src), cap) = (req.position3d, self.cutoff_cap) {
            if distance_cutoff(src, self.listener, cap) {
                return None;
            }
        }
        self.backend.play(req)
    }

    /// UI 音量应用（E-0129 事实⑦ [`chain::UI_VOLUME`] 状态机）：双门
    /// （音量非零/柄域）→ 三态路由 → 五字段寄存 → 后端音量。
    pub fn apply_ui_volume(&mut self, state: u32, entry: UiVolumeEntry) -> Option<UiVolumeRoute> {
        let route = ui_volume_route(state)?;
        if entry.volume == 0.0 {
            return Some(route); // 双门：音量 0 → 存寄不应用（事实⑦「柄/音量非零」门）
        }
        match route {
            UiVolumeRoute::BusyRejected => {}
            UiVolumeRoute::FinishThenSet | UiVolumeRoute::DirectSet => {
                self.ui_volume = Some(entry);
                self.backend.set_volume(Some(entry.handle), entry.volume);
            }
        }
        Some(route)
    }
}

// ---------------------------------------------------------------------------
// § 音频资源池（E-0237 × E-0029/E-0129 消费刀）：MPQ 解码产物（多法链
// Huffman/ADPCM，`mpq::CHAIN_ORDER`）→ 池装载驻留 → 查找/播放契约。
//
// **模型边界（逐处锚定）**：
// - 池 = 原版引擎侧「Storm 文件读」阶段的消费侧镜像——原版 Miles 经
//   `_AIL_set_file_callbacks` 挂 Storm 四钩子读档（E-0129 事实⑧），装载失败
//   = 引擎侧 open 失败 → 无播放；本池对装载失败同型（不播 + 显式错误）。
// - 同名单次装载驻留 = E-0129 事实⑨ SND 哈希查重表（`DAT_6fbe61e0`）+ 事实⑤
//   HSOUND 池的消费侧镜像；驻留含字节（HSOUND 池持样本数据同型）。
// - 内容摘要 FNV-1a 64 位 = **自产验证摘要**（与 E-0237 测试锚同算法），
//   非原版算法声明——headless「资源哈希」断言面。
// - WAV 头字段（声道/采样率/位深/data 长）全部机械取自 RIFF 头字节，
//   **非听感推断**；循环点、音量、播放顺序不在池面（无证据不猜——
//   循环帧 flags|0x408 面 E-0129 事实⑥既有承载）。
// - 真机声音验证（设备输出/混音实参）归 TR-HARNESS 单独登记；headless
//   只验证事件序与资源哈希。
// ---------------------------------------------------------------------------

use std::collections::BTreeMap;

use crate::assetflow::{AssetFlow, SoundReadError};

/// 音频内容源（资源池读取面）。产品实现 = [`AssetFlow::read_sound`]
/// （逐源 find 先行的缺失/解码失败二分）；测试实现 = 内存映射源。
pub trait SoundSource {
    /// 名 → 解码后文件字节（E-0237 多法链经 `mpq::Archive::read_file` 出）。
    fn read_sound(&mut self, name: &str) -> Result<Vec<u8>, SoundReadError>;
}

impl SoundSource for AssetFlow {
    fn read_sound(&mut self, name: &str) -> Result<Vec<u8>, SoundReadError> {
        AssetFlow::read_sound(self, name)
    }
}

impl<F> SoundSource for F
where
    F: FnMut(&str) -> Result<Vec<u8>, SoundReadError>,
{
    fn read_sound(&mut self, name: &str) -> Result<Vec<u8>, SoundReadError> {
        self(name)
    }
}

/// RIFF/WAVE 头解析产物（字段全取自文件头字节——非听感推断）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WavFormat {
    /// 格式 tag（1=PCM；其余原样登记不猜——语料全量 PCM，E-0237 事实⑤ A1/A2 面）。
    pub format_tag: u16,
    /// 声道数（fmt 块 +2）。
    pub channels: u16,
    /// 采样率 Hz（fmt 块 +4）。
    pub sample_rate_hz: u32,
    /// 位深（fmt 块 +14）。
    pub bits_per_sample: u16,
    /// data 载荷文件内偏移。
    pub data_offset: usize,
    /// data 载荷长。
    pub data_len: usize,
}

/// RIFF/WAVE 头解析（机械规则，不猜原始解析器行为）：
/// - 块体以**文件实长**为界（真档存在 RIFF 头声明与块声明不一致的容器——
///   如 `PeasantDeath.wav`：data 声明超出 RIFF 头容器值 + 尾随非块区 76 B；
///   按块声明取载荷、以实长判截断）；
/// - fmt 与 data 双得即停（data 后尾随区不解析——载荷域已闭合）；
/// - 非 RIFF/WAVE、块截断、缺 fmt/缺 data 显式错误串。调用方仅对 RIFF 起头
///   字节调用——非 RIFF 归 [`SoundKind::Opaque`]。
pub fn parse_wav(data: &[u8]) -> Result<WavFormat, String> {
    if data.len() < 12 || &data[0..4] != b"RIFF" {
        return Err("非 RIFF 容器".to_string());
    }
    if &data[8..12] != b"WAVE" {
        return Err("RIFF 非 WAVE 形".to_string());
    }
    let mut fmt: Option<WavFormat> = None;
    let mut data_chunk: Option<(usize, usize)> = None;
    let mut pos = 12usize;
    while pos + 8 <= data.len() {
        let id = &data[pos..pos + 4];
        let size = u32::from_le_bytes([data[pos + 4], data[pos + 5], data[pos + 6], data[pos + 7]])
            as usize;
        let body = pos + 8;
        if body + size > data.len() {
            return Err(format!(
                "块 '{:?}' 截断（声明 {size} 超出文件）",
                &data[pos..pos + 4]
            ));
        }
        if id == b"fmt " {
            if size < 16 {
                return Err("fmt 块不足 16 字节".to_string());
            }
            fmt = Some(WavFormat {
                format_tag: u16::from_le_bytes([data[body], data[body + 1]]),
                channels: u16::from_le_bytes([data[body + 2], data[body + 3]]),
                sample_rate_hz: u32::from_le_bytes([
                    data[body + 4],
                    data[body + 5],
                    data[body + 6],
                    data[body + 7],
                ]),
                bits_per_sample: u16::from_le_bytes([data[body + 14], data[body + 15]]),
                data_offset: 0,
                data_len: 0,
            });
        } else if id == b"data" {
            data_chunk = Some((body, size));
        }
        if fmt.is_some() && data_chunk.is_some() {
            break; // 载荷域闭合：尾随区不解析
        }
        pos = body + size + (size & 1); // 块字对齐（奇长补 1）
    }
    let mut wav = fmt.ok_or_else(|| "缺 fmt 块".to_string())?;
    let (off, len) = data_chunk.ok_or_else(|| "缺 data 块".to_string())?;
    wav.data_offset = off;
    wav.data_len = len;
    Ok(wav)
}

/// 池装载产物形态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundKind {
    /// RIFF/WAVE：头字段机械解析（[`parse_wav`]）。
    Wav(WavFormat),
    /// 非 RIFF 载荷（mp3 等）：**不解析**（Miles ASI 解码域 `_AIL_decompress_ASI`
    /// ——E-0129 事实⑧），字节+摘要承载；前 4 字节登记识别面（如 `ID3\x03`）。
    Opaque { lead4: [u8; 4] },
}

/// 自产内容摘要（FNV-1a 64 位；E-0237 测试锚同算法）——headless「资源哈希」
/// 断言面，**非原版算法**（原版查重哈希 = E-0129 事实⑨ 0xc 步进桶表语义，
/// 算法未逐体，池以名做查重键）。
pub fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// 池驻留资源（E-0129 事实⑤ HSOUND 池驻留模型的消费侧镜像：装载一次、
/// 字节驻留；同名单次读取 = 事实⑨ SND 哈希查重面）。
#[derive(Debug, Clone, PartialEq)]
pub struct PooledSound {
    /// 装载名（变体选择/解析产物）。
    pub name: String,
    /// 内容摘要（[`fnv1a_64`]）。
    pub fnv1a_64: u64,
    /// 文件总长（字节）。
    pub byte_len: usize,
    /// 形态（WAV 头字段或非 RIFF 识别面）。
    pub kind: SoundKind,
    /// 解码后文件字节（E-0237 多法链产物；真设备后端消费面）。
    pub bytes: Vec<u8>,
}

/// 音频资源池错误面（三态显式，不静默）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AudioPoolError {
    /// 名不在任何内容源（逐源 find 未命中；含注册表 miss 统一归本面的
    /// 池消费视角口径——查找链两段 miss 与档内 miss 同为「资源缺失」）。
    Missing(String),
    /// 在档但 MPQ 抽取/多法链解码失败（E-0237 错误面透传；含归档缺陷扇区
    /// `GhoulWarcry1.wav` 末扇区形——**E-0237 未决④ 本刀定谳：消费面不容忍
    /// 缺陷扇区，显式报错不做拼接猜测**）。
    Decode { name: String, detail: String },
    /// RIFF 起头但容器畸形（缺 fmt/缺 data/块截断——[`parse_wav`] 错误串）。
    Format { name: String, detail: String },
}

impl std::fmt::Display for AudioPoolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing(n) => write!(f, "音频资源缺失: {n}"),
            Self::Decode { name, detail } => write!(f, "音频资源解码失败: {name}: {detail}"),
            Self::Format { name, detail } => write!(f, "音频资源格式错误: {name}: {detail}"),
        }
    }
}

impl std::error::Error for AudioPoolError {}

/// 音频资源池：名 → 单次装载驻留（查重面）+ 三错误面显式。
#[derive(Debug, Default, Clone)]
pub struct AudioPool {
    entries: BTreeMap<String, PooledSound>,
    /// 装载计数（命中不增——查重面断言：同名单次读取）。
    pub loads: usize,
    /// 变体尾序号记忆（E-0280：声音对象 `+0x70` 域镜像——标签 → 上次播放
    /// 索引，-1 = 无/越界即败复位；零变体不写）。池=声音对象表的消费侧
    /// 镜像（事实⑨/⑤），记忆随池驻留。
    pub variant_last: BTreeMap<String, i32>,
}

impl AudioPool {
    pub fn new() -> Self {
        Self::default()
    }

    /// E-0280 池面变体选择：[`select_variant_core`] + 尾序号记忆写回
    /// （含显式越界即败的 -1 复位；零变体零即退不写记忆）。返回
    /// `(Some(选中索引), 新 last)`；调用方以变体表项组装装载名。
    pub fn pick_variant(
        &mut self,
        label: &str,
        count: usize,
        mode: VariantMode,
        mut rand: impl FnMut() -> u32,
    ) -> (Option<usize>, i32) {
        let (idx, last) = select_variant_core(
            count,
            *self.variant_last.get(label).unwrap_or(&-1),
            mode,
            &mut rand,
        );
        if count != 0 {
            self.variant_last.insert(label.to_string(), last);
        }
        (idx, last)
    }

    /// 装载（命中即复用——同名单次读取，E-0129 事实⑨ 查重面镜像）。
    /// 读取失败/容器畸形 → 显式错误**不入池**（下次装载重试读取）。
    pub fn load<S: SoundSource + ?Sized>(
        &mut self,
        source: &mut S,
        name: &str,
    ) -> Result<&PooledSound, AudioPoolError> {
        if self.entries.contains_key(name) {
            return Ok(self.entries.get(name).expect("contains_key 已核"));
        }
        let bytes = source.read_sound(name).map_err(|e| match e {
            SoundReadError::Missing(n) => AudioPoolError::Missing(n),
            SoundReadError::Decode { name, detail } => AudioPoolError::Decode { name, detail },
        })?;
        let kind = if bytes.starts_with(b"RIFF") {
            SoundKind::Wav(parse_wav(&bytes).map_err(|detail| AudioPoolError::Format {
                name: name.to_string(),
                detail,
            })?)
        } else {
            let mut lead4 = [0u8; 4];
            let n = bytes.len().min(4);
            lead4[..n].copy_from_slice(&bytes[..n]);
            SoundKind::Opaque { lead4 }
        };
        let pooled = PooledSound {
            name: name.to_string(),
            fnv1a_64: fnv1a_64(&bytes),
            byte_len: bytes.len(),
            kind,
            bytes,
        };
        self.loads += 1;
        self.entries.insert(name.to_string(), pooled);
        Ok(self.entries.get(name).expect("刚插入"))
    }

    /// 已装载资源查询（只读）。
    pub fn get(&self, name: &str) -> Option<&PooledSound> {
        self.entries.get(name)
    }
}

/// 四契约家族（查找/播放面锚；headless 事件序断言的域标注）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundFamily {
    /// 页面音乐（E-0029 屏乐槽 + E-0129 事实④ 屏乐环；Stream 通道）。
    PageMusic,
    /// 过渡音循环帧（E-0129 事实⑥ HLOOPINGSOUND；Sample 通道）。
    LoopFrame,
    /// 单位音效（E-0129 事实⑤ 播放核：master 门→3D 距离裁剪→提交；Sample）。
    Unit,
    /// 事件音效（E-0129 事实③ 点击/复选链：bit3 总门→bit8 直配/满幅；Sample）。
    Event,
}

/// 池装载摘要（[`PooledSound`] 的无字节投影——报告/断言面）。
#[derive(Debug, Clone, PartialEq)]
pub struct PooledSummary {
    pub name: String,
    pub fnv1a_64: u64,
    pub byte_len: usize,
    pub kind: SoundKind,
}

impl From<&PooledSound> for PooledSummary {
    fn from(p: &PooledSound) -> Self {
        Self {
            name: p.name.clone(),
            fnv1a_64: p.fnv1a_64,
            byte_len: p.byte_len,
            kind: p.kind,
        }
    }
}

/// 一次池面播放的报告（headless 事件序+资源哈希断言面）：
/// `pooled=None` = 未达装载步（门关/零变体/无槽/裁剪）；
/// `error=Some` = 装载失败（此时**零后端调用**——原版引擎 open 失败同型）；
/// `handle=Some` = 后端已受理。
#[derive(Debug, Clone, PartialEq)]
pub struct PooledPlay {
    pub family: SoundFamily,
    /// 提交装载的名（变体选择/解析产物；未达装载步 = 请求名或空）。
    pub name: String,
    pub pooled: Option<PooledSummary>,
    pub error: Option<AudioPoolError>,
    pub handle: Option<u32>,
}

impl PooledPlay {
    /// 空报告（未达装载步：门关/无槽/裁剪——零后端调用零装载）。
    fn empty(family: SoundFamily, name: impl Into<String>) -> Self {
        Self {
            family,
            name: name.into(),
            pooled: None,
            error: None,
            handle: None,
        }
    }

    /// 后端是否已受理（快捷断言面）。
    pub fn played(&self) -> bool {
        self.handle.is_some()
    }
}

/// 页面音乐池面产物（[`ScreenMusicOutcome`] 复用——语义面与 name-based
/// [`AudioDirector::enter_screen`] 对齐）。
#[derive(Debug, Clone, PartialEq)]
pub struct PageMusicPlay {
    pub outcome: ScreenMusicOutcome,
    pub play: PooledPlay,
}

/// 过渡音产物（离屏停链 → 页面音乐 → 循环帧；与
/// `glue::GlueMgr::set_screen_with_audio` 同序的纯音频面）。
#[derive(Debug, Clone, PartialEq)]
pub struct TransitionReport {
    pub music: PageMusicPlay,
    pub loop_frame: PooledPlay,
}

impl<B: AudioBackend, R: NameResolver> AudioDirector<B, R> {
    /// 页面音乐契约（E-0029 槽名 + E-0129 事实④ 屏乐环 + 池装载步）：
    /// 槽名 → 版本化 `%s_V%d`（失败回退原柄）→ 变体枚举（`;` 切分，零即退）
    /// → 变体选择 → bit9+备门 → **池装载**（原版建乐轨 `FUN_6f33b770` 载名步：
    /// 失败 → 置 [`AudioDirector::music_load_failed`]（`DAT_6fb69494` + 0.08f
    /// 定时形）+ 零播放）→ Stream 播放。引擎拒（后端 None）→ Rejected + 旗标。
    /// 会话交接旗（[`chain::SESSION_STORE`] 形）随播置位。
    #[allow(clippy::too_many_arguments)]
    pub fn play_page_music_pooled<S: SoundSource + ?Sized>(
        &mut self,
        pool: &mut AudioPool,
        source: &mut S,
        music_base: Option<&str>,
        version: u32,
        pick: i32,
        rand: u32,
    ) -> PageMusicPlay {
        let Some(base) = music_base else {
            return PageMusicPlay {
                outcome: ScreenMusicOutcome::NoMusic,
                play: PooledPlay::empty(SoundFamily::PageMusic, ""),
            };
        };
        self.session_present = true;
        let versioned = crate::glue::versioned_name(base, version);
        let value = self
            .resolver
            .resolve(&versioned)
            .or_else(|| self.resolver.resolve(base));
        let variants: Vec<&str> = value
            .as_deref()
            .map(crate::assetflow::AssetFlow::split_variants)
            .unwrap_or_default();
        let Some(name) = select_variant(&variants, pick, rand) else {
            return PageMusicPlay {
                outcome: ScreenMusicOutcome::NoVariant,
                play: PooledPlay::empty(SoundFamily::PageMusic, base),
            };
        };
        let mut play = PooledPlay::empty(SoundFamily::PageMusic, name);
        if self.master_flags & master::SCREEN_MUSIC == 0 || !self.master_alt_gate {
            return PageMusicPlay {
                outcome: ScreenMusicOutcome::Gated,
                play,
            };
        }
        match pool.load(source, name) {
            Ok(p) => play.pooled = Some(PooledSummary::from(p)),
            Err(e) => {
                // 建乐轨载名失败（E-0129 事实④）：旗标 + 0.08f 定时形 + 零播放。
                self.music_load_failed = true;
                play.error = Some(e);
                return PageMusicPlay {
                    outcome: ScreenMusicOutcome::Rejected,
                    play,
                };
            }
        }
        let req = PlayRequest {
            channel: PlayChannel::Stream,
            name: name.to_string(),
            volume: 1.0,
            priority: 0,
            flags: 0,
            class_tag: 0,
            looping: false,
            position3d: None,
        };
        let outcome = match self.backend.play(&req) {
            Some(h) => {
                play.handle = Some(h);
                ScreenMusicOutcome::Played
            }
            None => {
                self.music_load_failed = true;
                ScreenMusicOutcome::Rejected
            }
        };
        PageMusicPlay { outcome, play }
    }

    /// 过渡音·循环帧契约（E-0129 事实⑥ [`chain::LOOP_FRAME`] 环 + 池装载步）：
    /// 旗标门（[`LoopFrameState::flag`]）→ 旧柄停（先停后建——原版查询→旧柄
    /// 停→懒建序）→ 版本化名解析（失败回退原柄；两段 miss = 资源缺失面
    /// [`AudioPoolError::Missing`]——池消费视角统一口径）→ 池装载（失败零播放）
    /// → Sample 播放（音量 0 启动 = [`strings::ZERO_VOLUME`] 告警路仍播、
    /// flags|0x408、looping）。
    pub fn play_loop_frame_pooled<S: SoundSource + ?Sized>(
        &mut self,
        pool: &mut AudioPool,
        source: &mut S,
        loop_frame: Option<&str>,
        version: u32,
    ) -> PooledPlay {
        let Some(frame) = loop_frame else {
            return PooledPlay::empty(SoundFamily::LoopFrame, "");
        };
        let mut play = PooledPlay::empty(SoundFamily::LoopFrame, frame);
        if !self.loop_frame.flag {
            return play; // 旗标门关（DAT_6fbe5494 bit0）
        }
        // 旧柄停（先停后建——原版序：查询→旧柄停→懒建）。
        if self.loop_frame.handle != 0 {
            self.backend
                .stop(&StopScope::Handle(self.loop_frame.handle));
            self.loop_frame.handle = 0;
        }
        let versioned = crate::glue::versioned_name(frame, version);
        let name = self
            .resolver
            .resolve(&versioned)
            .or_else(|| self.resolver.resolve(frame));
        let Some(name) = name else {
            // 两段 miss = 资源缺失（池消费视角统一面；原版拼装体 FUN_6f3327a0
            // 未逐体——标签名直查档不中即显式缺失，不猜路径拼装规则）。
            play.error = Some(AudioPoolError::Missing(frame.to_string()));
            return play;
        };
        play.name = name.clone();
        match pool.load(source, &name) {
            Ok(p) => play.pooled = Some(PooledSummary::from(p)),
            Err(e) => {
                play.error = Some(e);
                return play;
            }
        }
        let req = PlayRequest {
            channel: PlayChannel::Sample,
            name,
            volume: 0.0,
            priority: 0,
            flags: 0x408,
            class_tag: 0,
            looping: true,
            position3d: None,
        };
        if let Some(h) = self.backend.play(&req) {
            play.handle = Some(h);
            self.loop_frame.handle = h;
        }
        play
    }

    /// 过渡音契约（切屏音频生命周期，与 `glue::GlueMgr::set_screen_with_audio`
    /// 同序的纯音频面——headless/后续宿主消费入口；glue 面保持 name-based
    /// 既有契约不动）：离屏停链 [`AudioDirector::leave_screen`]（按类停→
    /// 循环帧柄停→音乐全停→会话旗清；E-0129 事实④ 三形态 + E-0126 事实①③
    /// 「音频停先于 SetScreen」序）→ 页面音乐 → 循环帧（事实④⑥ 环序）。
    #[allow(clippy::too_many_arguments)]
    pub fn screen_transition_pooled<S: SoundSource + ?Sized>(
        &mut self,
        pool: &mut AudioPool,
        source: &mut S,
        music_base: Option<&str>,
        loop_frame: Option<&str>,
        version: u32,
        pick: i32,
        rand: u32,
    ) -> TransitionReport {
        self.leave_screen();
        let music = self.play_page_music_pooled(pool, source, music_base, version, pick, rand);
        let loop_frame = self.play_loop_frame_pooled(pool, source, loop_frame, version);
        TransitionReport { music, loop_frame }
    }

    /// 单位音效契约（E-0129 事实⑤ 播放核 [`chain::PLAY_CORE`] 内序 + 池装载
    /// 步）：master 门（bit3——事实⑤ 播放核头部门，[`strings::ALL_DISABLED`] 路）
    /// → 3D 距离裁剪（源位姿 vs 听者，越限 = [`strings::CUTOFF`] 断言路**不装载
    /// 不播**）→ 池装载（失败零播放）→ Sample 播放（优先级/旗标/类 tag 域
    /// 原样透传——逐位语义未决②不解释）。请求名 = 变体选择后的完整名
    /// （单位音效名→文件路径链 = 档内全路径直查，变体枚举体未取证不猜）。
    pub fn play_unit_sound_pooled<S: SoundSource + ?Sized>(
        &mut self,
        pool: &mut AudioPool,
        source: &mut S,
        req: &PlayRequest,
    ) -> PooledPlay {
        let mut play = PooledPlay::empty(SoundFamily::Unit, req.name.as_str());
        if self.master_flags & master::DISABLED != 0 {
            return play; // master 门（事实⑤ 播放核头部）
        }
        if let (Some(src), cap) = (req.position3d, self.cutoff_cap) {
            if distance_cutoff(src, self.listener, cap) {
                return play; // 3D 距离裁剪断言路（不装载不播）
            }
        }
        match pool.load(source, &req.name) {
            Ok(p) => play.pooled = Some(PooledSummary::from(p)),
            Err(e) => {
                play.error = Some(e);
                return play;
            }
        }
        play.handle = self.backend.play(req);
        play
    }

    /// 单位音效变体全链（E-0280 `FUN_6f3327a0` 接入 [`Self::play_unit_sound_pooled`]
    /// 的装载步前置——`FUN_6f32da10` 体序：master 门 → 3D 裁剪 → **变体选择
    /// （池尾序号记忆按标签键）** → 池装载（选中变体名）→ Sample 提交）。
    /// `variants` = 全路径变体表（E-0279 `DirectoryBase`+`FileNames` 拼接产物）；
    /// 零变体/显式越界 → 未达装载步（出柄 0 路，[`PooledPlay::empty`]——
    /// 原版名缓冲保持空走断言路不播）。`req.name` 被选中变体覆写，其余域
    /// 原样透传（优先级/旗标/类 tag 位语义未决②不解释）。
    #[allow(clippy::too_many_arguments)]
    pub fn play_unit_sound_variant_pooled<S: SoundSource + ?Sized>(
        &mut self,
        pool: &mut AudioPool,
        source: &mut S,
        label: &str,
        variants: &[String],
        req: &PlayRequest,
        mode: VariantMode,
        rand: impl FnMut() -> u32,
    ) -> PooledPlay {
        let mut play = PooledPlay::empty(SoundFamily::Unit, label);
        if self.master_flags & master::DISABLED != 0 {
            return play; // master 门（事实⑤ 播放核头部）
        }
        if let (Some(src), cap) = (req.position3d, self.cutoff_cap) {
            if distance_cutoff(src, self.listener, cap) {
                return play; // 3D 距离裁剪断言路（不装载不播）
            }
        }
        let (Some(idx), _) = pool.pick_variant(label, variants.len(), mode, rand) else {
            return play; // 零变体/越界即败：未达装载步
        };
        let name = variants[idx].clone();
        match pool.load(source, &name) {
            Ok(p) => play.pooled = Some(PooledSummary::from(p)),
            Err(e) => {
                play.error = Some(e);
                return play;
            }
        }
        let mut req = req.clone();
        req.name = name.clone();
        play.name = name;
        play.handle = self.backend.play(&req);
        play
    }

    /// 单位音效标签全链（E-0279 变体表数据源接入 E-0280 选择核）：
    /// 标签查表 [`soundinfo::SoundInfoTable`]（**大小写不敏感**——E-0283
    /// 增补事实⑤ `FUN_6f332c80` 哈希+strnicmp 双验证净语义；miss = 资源
    /// 缺失面 [`AudioPoolError::Missing`]，不播不装载）→ 条目变体全路径表
    /// （`DirectoryBase`+`FileNames`）→ [`Self::play_unit_sound_variant_pooled`]
    /// 全链。**池记忆键=条目 `label` 规范名**（同一标签的大小写变体=同一
    /// 实例，+0x70 变体序号记忆不分叉）。flags 取值归调用方显式输入
    /// （slk 静态位域见 `soundinfo::parse_flags`，播放模式参数与 slk
    /// 旗标两域分立）。
    ///
    /// 标签 miss 警告面注记（E-0283 增补事实③⑧）：`FUN_6f3262e0` 双段
    /// 尝试+`"Warning, unrecognized sound label %s!"`（门=param_1==0 ∧
    /// `DAT_6fbe5d74&1` 调试位）——**播放核 da10 面 param_1=ECX|0x10 恒
    /// 非零=警告门恒闭**（本链=da10 面不建模警告通道；活面=6f33cfa0，
    /// 该面未建模不造）。两段尝试在确定性表上行为不可区分，不建模。
    #[allow(clippy::too_many_arguments)]
    pub fn play_unit_sound_label_pooled<S: SoundSource + ?Sized>(
        &mut self,
        pool: &mut AudioPool,
        source: &mut S,
        table: &crate::soundinfo::SoundInfoTable,
        label: &str,
        req: &PlayRequest,
        mode: VariantMode,
        rand: impl FnMut() -> u32,
    ) -> PooledPlay {
        let Some(entry) = table.entry(label) else {
            // 标签 miss = 资源缺失（池消费视角统一面）；零装载零播放。
            let mut play = PooledPlay::empty(SoundFamily::Unit, label);
            play.error = Some(AudioPoolError::Missing(label.to_string()));
            return play;
        };
        let variants = entry.variant_paths();
        self.play_unit_sound_variant_pooled(pool, source, &entry.label, &variants, req, mode, rand)
    }

    /// 事件音效契约（E-0129 事实③ [`chain::CLICK_FIND`]→[`chain::CHECK_FIND`]
    /// 门序 + 池装载步）：bit3 总门 → 资产域解析（miss 回退原名）→ **池装载**
    /// （失败零播放——原版引擎 open 失败同型）→ Sample 播放（复选路 bit8 →
    /// 全零参播 [`PlayRequest::zeroed`]；正常参播音量满幅——随机扰动本体
    /// 运行期归 harness）。
    pub fn play_event_sound_pooled<S: SoundSource + ?Sized>(
        &mut self,
        pool: &mut AudioPool,
        source: &mut S,
        name: &str,
        check: bool,
    ) -> PooledPlay {
        let mut play = PooledPlay::empty(SoundFamily::Event, name);
        if self.master_flags & master::DISABLED != 0 {
            return play; // bit3 总门（事实③）
        }
        let resolved = self
            .resolver
            .resolve(name)
            .unwrap_or_else(|| name.to_string());
        play.name = resolved.clone();
        match pool.load(source, &resolved) {
            Ok(p) => play.pooled = Some(PooledSummary::from(p)),
            Err(e) => {
                play.error = Some(e);
                return play;
            }
        }
        let mut req = PlayRequest::zeroed(PlayChannel::Sample, resolved);
        if !(check && self.master_flags & master::CLICK_DIRECT != 0) {
            req.volume = 1.0; // 非 bit8 直配线：正常参播（扰动前值满幅）
        }
        play.handle = self.backend.play(&req);
        play
    }
}
