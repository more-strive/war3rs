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

/// 播放请求（播放核 [`crate::audio::chain::PLAY_CORE`] → 变体选择+名解析
/// [`crate::audio::chain::NAME_BUILD`]〔**E-0280 勘误**：非路径拼装，是变体表项名解析〕
/// → HSOUND 提交 [`crate::audio::chain::SUBMIT_ENGINE`] 的请求面；字段逐项对 E-0129
/// 事实⑤ 播放核内序）。
#[derive(Debug, Clone, PartialEq)]
pub struct PlayRequest {
    /// 通道（流/样本双通道，事实⑧）。
    pub channel: PlayChannel,
    /// 名解析产物（变体表项/资产域解析后的名或路径——[`crate::audio::chain::NAME_BUILD`] 形）。
    pub name: String,
    /// 音量（随机扰动 [`crate::audio::chain::VOLUME_JITTER`] 后值；0 = 循环帧零音量告警
    /// 路 [`crate::audio::strings::ZERO_VOLUME`]）。
    pub volume: f32,
    /// 优先级（播放核 +0x38 基值 + flags&0x400 加 +0x70 槽值；E-0129 事实⑤）。
    pub priority: u32,
    /// 声明旗标（播放核 flags 域；位语义未决②原样透传）。
    pub flags: u32,
    /// 通道类 tag（[`crate::audio::chain::CHANNEL_GATE`] tag 域；逐位语义未决②原样）。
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
    /// 按类停（[`crate::audio::chain::STOP_BY_CLASS`]：虚槽+0x18 + 类表
    /// [`crate::audio::global::CLASS_TABLE_A`]/[`crate::audio::global::CLASS_TABLE_B`] 可达判定）。
    ByClass(u32),
    /// 音乐全停（[`crate::audio::chain::SCREEN_MUSIC_STOP`]：门 [`crate::audio::global::MUSIC_ACTIVE`]
    /// → 内层 + 三全局句柄逐清）。
    AllMusic,
}

/// 音频后端注入接口（mss32 包装层边界替身——[`mss::AIL_WRAPPERS`] 18 行
/// 的下游）。形状对齐静态契约：play = 流/样本双通道路（E-0129 事实⑧）、
/// stop = 三形态（事实④/⑧）、set_volume = 句柄音量（`FUN_6f1712d0`
/// set_sample_volume 支）。真实输出设备后端归 TR-HARNESS。
pub trait AudioBackend {
    /// 播放：返句柄；`None` = 引擎拒（HSOUND 槽上限 [`crate::audio::global::HSOUND_CAP`]
    /// /驱动缺位 [`crate::audio::strings::NO_DRIVER`] 路等——运行期判定归 harness）。
    fn play(&mut self, req: &PlayRequest) -> Option<u32>;
    /// 停止（三形态）。
    fn stop(&mut self, scope: &StopScope);
    /// 音量（`handle=None` = 会话/流级——屏乐音量面 [`crate::audio::chain::SCREEN_MUSIC_PLAY`]）。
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
