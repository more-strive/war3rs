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

/// 播放请求（播放核 [`chain::PLAY_CORE`] → 文件名拼装 [`chain::NAME_BUILD`]
/// → HSOUND 提交 [`chain::SUBMIT_ENGINE`] 的请求面；字段逐项对 E-0129
/// 事实⑤ 播放核内序）。
#[derive(Debug, Clone, PartialEq)]
pub struct PlayRequest {
    /// 通道（流/样本双通道，事实⑧）。
    pub channel: PlayChannel,
    /// 文件名拼装产物（资产域解析后的名/路径——[`chain::NAME_BUILD`] 形）。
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
