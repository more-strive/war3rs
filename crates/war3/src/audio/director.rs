use super::category::{self, CategoryApply, MusicEntry};
use super::music_cascade;
use super::{master, AudioBackend, PlayChannel, PlayRequest, StopScope};

/// 3D 距离裁剪（E-0129 事实⑤：源三维（+0xc/+0x10/+0x14）与听者
/// [`crate::audio::global::LISTENER_3D`] 距离**平方** vs 源对象 +0x50 上限；越限走
/// [`crate::audio::strings::CUTOFF`] 断言路）。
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

/// UI 音状态机路由（E-0129 事实⑦ [`crate::audio::chain::UI_VOLUME`]：+0x34 三态——
/// 2=忙拒；0=收尾路〔先 `FUN_6f09ca50(0xff,0)` 再收尾 [`crate::audio::chain::UI_VOLUME_FINISH`]〕；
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

/// 循环帧状态（E-0129 事实⑥ [`crate::audio::chain::LOOP_FRAME`] 域镜像）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoopFrameState {
    /// 旗标字 [`crate::audio::global::LOOP_FLAG`]（bit0 门）。
    pub flag: bool,
    /// 懒建单例句柄 [`crate::audio::global::LOOP_SINGLETON`]（0 = 未建）。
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
    /// 引擎拒（后端 None；装载失败旗标 [`crate::audio::global::MUSIC_LOAD_FAILED`] 置位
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
    /// master 旗标字——**类别位字进程单源 [`category::WordView`] 视图**（承载形乙·
    /// E-0279 消费注记十八④ 裁决：引擎侧 `DAT_6fb694a4`＝
    /// [`crate::audio::global::MASTER_FLAGS`] 进程全局，产品不持逐实例副本；初值
    /// [`crate::audio::category::WORD_INITIAL`]＝全类别开，七键掩码单源见
    /// [`crate::audio::category`]）。
    pub master_flags: category::WordView,
    /// 屏乐独立锁存（[`crate::audio::category::MUSIC_LATCH`] 镜像＝`0x6fb6949c`；
    /// 与位字 bit9 两位齐才放行屏乐——`FUN_6f33b670` 门，E-0129 事实④）。
    /// 承载形：级联进程单源 [`music_cascade::CASCADE_STATE`] 的**读出镜像**
    /// （轮 104 承载形裁决·同步点＝[`Self::apply_audio_toggle`] 接线站——引擎侧
    /// 旗/三句柄为进程全局，产品不持逐实例副本）。
    pub master_alt_gate: bool,
    /// 3D 听者位姿（[`crate::audio::global::LISTENER_3D`] 镜像）。
    pub listener: [f32; 3],
    /// 距离裁剪上限（源对象 +0x50 域镜像）。
    pub cutoff_cap: f32,
    /// 循环帧状态。
    pub loop_frame: LoopFrameState,
    /// UI 音寄存位（`FUN_6f7c0480` 注册模型镜像；`None` = 空）。
    pub ui_volume: Option<UiVolumeEntry>,
    /// 屏乐装载失败旗标（[`crate::audio::global::MUSIC_LOAD_FAILED`] 镜像；0.08f 定时
    /// [`crate::audio::chain::SCREEN_MUSIC_TRACK`] 形）。
    pub music_load_failed: bool,
    /// 屏乐会话在场旗（[`crate::audio::global::AUDIO_SESSION`] 会话交接——SetScreen 存
    /// [`crate::audio::chain::SESSION_STORE`] / CGlueMgr 构造懒单例 [`crate::audio::chain::SESSION_INIT`]）。
    pub session_present: bool,
}

impl<B: AudioBackend, R: NameResolver> AudioDirector<B, R> {
    /// 传入的类别位均置位才放行。
    pub(super) fn category_enabled(&self, mask: u32) -> bool {
        self.master_flags.get() & mask == mask
    }

    pub(super) fn screen_music_enabled(&self) -> bool {
        self.category_enabled(master::SCREEN_MUSIC) && self.master_alt_gate
    }

    /// E-0129⑥：33ba00 检查 master 与循环帧记录 flags|0x408 携带的环境音门。
    pub(super) fn loop_frame_enabled(&self) -> bool {
        self.category_enabled(master::SFX_ENABLED | category::AMBIENT)
    }

    /// 音频偏好生效（`FUN_6f023310` 音频臂 → `FUN_6f33d2c0(ecx=掩码, edx=偏好值)`）：
    /// 位字按 [`category::apply_pref`] 改写；差集非零才走联动——
    ///
    /// - bit9 差集双臂同走音乐停链入口 `FUN_6f339290` 旗门形（E-0291 注记十六③：
    ///   位字原语清/置体 E9 尾跳站 {0x6f339a54/0x6f339ae6} 进旗门；t7 机读 bit9
    ///   双态 ecx=0/1）——**级联链面**（轮 104 接线刀，替换 R82 `FUN_6f33d870`
    ///   `StopScope::AllMusic` 形）：差集清＝存锁存→判定门 `FUN_6f33a250`→停链
    ///   助手 `FUN_6f33b120`→B 单句柄停播 [`StopScope::Handle`]（`FUN_6f1712d0`
    ///   形单源复用）；差集置＝存锁存→装载臂 `FUN_6f33c360`（检查体替身恒 1 →
    ///   「检查体非零 ret」SEQ 机读支＝零后端站；**就地重播未证沿守**，重建边界＝
    ///   下一次屏乐评估 `FUN_6f33b670` 门重入）。R82 全停面（`FUN_6f33d870` 形）
    ///   沿守 [`Self::stop_screen_music`]（`leave_screen` 复合链）。
    /// - bit3/bit4/bit5/bit10 差集 → 从动位字更新 [`category::DRIVER_UPDATE`] 触发面
    ///   （产品只记门，不掐已播样本：bit3 清是否停正在播的样本无证据——未决）。
    ///
    /// 同值重写的差集为空，后台没有新调用。级联态＝进程级单源
    /// [`music_cascade::CASCADE_STATE`]（承载形乙同族·轮 104 裁决）；未证面接线
    /// 替身与未决登记见 [`Self::drive_music_cascade`]。
    pub fn apply_audio_toggle(&mut self, toggle: crate::prefs::AudioToggle) -> CategoryApply {
        let applied = self.master_flags.apply(toggle.mask, toggle.enable);
        if let Some(MusicEntry { rebuild }) = applied.music_entry() {
            self.drive_music_cascade(rebuild);
        }
        applied
    }

    /// bit9 差集臂级联链接线（轮 104 AUDIO-HOSTWIRE-W）：进程单源上跑旗门
    /// [`music_cascade::flag_gate`]，后同步 [`Self::master_alt_gate`] 读出镜像。
    ///
    /// 未证面替身（不补猜·事件就地丢弃）：检查体 `FUN_6f144c10` 本体语义未证
    /// （轮 100 沿留②承原样）→ 恒 1（停播级联可达＝R82 停播效果沿守）；杀柄/
    /// 定时/清核替身 no-op/0。旗门第二实参 edx 实参态未证（轮 100 沿留③承原样）
    /// → 接线取 0＝等值零联动面（与「同值重写零差集零联动」契约同族）。
    fn drive_music_cascade(&mut self, rebuild: bool) {
        let mut events = Vec::new();
        let backend = &mut self.backend;
        music_cascade::cascade_with(|st| {
            let mut checker = |_: u32| -> u32 { 1 };
            let mut kill = |_: u32| {};
            let mut timer_arm = |_: u32, _: u32| -> u32 { 0 };
            let mut clear_core = |_: u32| -> u32 { 0 };
            let mut hooks = music_cascade::CascadeHooks {
                checker: &mut checker,
                kill: &mut kill,
                timer_arm: &mut timer_arm,
                clear_core: &mut clear_core,
                events: &mut events,
                backend,
            };
            music_cascade::flag_gate(st, u32::from(rebuild), 0, &mut hooks)
        });
        self.master_alt_gate = music_cascade::cascade_state().alt_gate != 0;
    }

    /// 入屏编排（E-0129 事实④⑤⑥ 转录）：
    /// ① 会话交接（[`crate::audio::chain::SESSION_STORE`] 形——屏乐会话在场置位）；
    /// ② 屏乐：`music_base`（E-0029 音频槽 music 名）→ 再版本化
    ///    `%s_V%d`（`version` 原样透传——`DAT_6fb592f0` 运行期值未证）→
    ///    资产域解析（**失败回退原名**，E-0129 事实④ `FUN_6f324ad0` 失败
    ///    回退原柄）→ 变体枚举（`';'` 列切分，零即退）→ 变体选择（pick<0
    ///    随机/否则模选）→ master bit9+备门 → [`PlayChannel::Stream`] 播放；
    ///    引擎拒 → 装载失败旗标置位（0.08f 定时形）；
    /// ③ 循环帧：`loop_frame` 名（E-0029 槽 loop_frame）→ 版本化名解析
    ///    （语料键 `GlueScreenLoop_V0/V1` 同族——绑定声明）→ 旗标门
    ///    [`LoopFrameState::flag`] → 旧柄停 → 新柄 0 音量启动
    ///    （[`crate::audio::strings::ZERO_VOLUME`] 告警路仍播）。
    pub fn enter_screen(
        &mut self,
        music_base: Option<&str>,
        loop_frame: Option<&str>,
        version: u32,
        pick: i32,
        rand: u32,
    ) -> ScreenMusicOutcome {
        self.session_present = true;
        let outcome = self.enter_screen_music(music_base, version, pick, rand);

        // 循环帧与屏乐的选择结果独立（E-0129⑥）。
        if let Some(frame) = loop_frame.filter(|_| self.loop_frame.flag) {
            let versioned = crate::glue::versioned_name(frame, version);
            let name = self
                .resolver
                .resolve(&versioned)
                .or_else(|| self.resolver.resolve(frame));
            if let Some(name) = name {
                self.stop_loop_frame();
                if self.loop_frame_enabled() {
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

    fn enter_screen_music(
        &mut self,
        music_base: Option<&str>,
        version: u32,
        pick: i32,
        rand: u32,
    ) -> ScreenMusicOutcome {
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
                if !self.screen_music_enabled() {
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
                    // 屏乐柄入级联进程单源主句柄（引擎 [0x6fbe5b5c]＝停播级联/判定
                    // 门/装载臂读面的当前乐柄——E-0291 注记十六③/十八④读站机读；
                    // 写站未证〔登记未决·取证域窗〕，产品承载点＝播放成功即位，
                    // 轮 104 接线刀承载形）。
                    Some(h) => {
                        music_cascade::cascade_with(|st| st.main_handle = h);
                        ScreenMusicOutcome::Played
                    }
                    None => {
                        self.music_load_failed = true;
                        ScreenMusicOutcome::Rejected
                    }
                };
            }
        }
        outcome
    }

    pub(super) fn stop_loop_frame(&mut self) {
        if self.loop_frame.handle != 0 {
            self.backend
                .stop(&StopScope::Handle(self.loop_frame.handle));
            self.loop_frame.handle = 0;
        }
    }

    /// 离屏停链（E-0129 事实④ + case2 体 vt+0x14c(-1,0) 当前屏音频停形 +
    /// [`crate::audio::chain::SCREEN_MUSIC_STOP`] 三全局句柄逐清）：按类停屏乐 + 循环帧
    /// 柄停 + 会话在场旗清。
    pub fn leave_screen(&mut self) {
        self.backend.stop(&StopScope::ByClass(0));
        self.stop_loop_frame();
        self.stop_screen_music();
        self.session_present = false;
    }

    /// 屏乐停（FUN_6f33d870=[`crate::audio::chain::SCREEN_MUSIC_STOP`] 单体调用形状——
    /// E-0273 事实③：FUN_6f2e6520 音频槽 -1 支与屏乐查找 miss 支均直调本体）：
    /// 后端 [`StopScope::AllMusic`] ＋ **三全局句柄逐清**（e0129 事实④停止链机读：
    /// `DAT_6fbe61cc`/`DAT_6fbe61d0`/`DAT_6fbe5b5c`——级联进程单源承载，轮 104）。
    ///
    /// 模型边界：原版体首 [`crate::audio::global::MUSIC_ACTIVE`] 门=运行期读数域未建模，
    /// 停调用形状如实承载；与 [`AudioDirector::apply_audio_toggle`]（bit9 级联链面）
    /// 非同体——SetScreen 体内无前置 leave（E-0273 raw 复读定谳）。
    pub fn stop_screen_music(&mut self) {
        music_cascade::cascade_with(|st| {
            st.armed_handle = 0; // mov [0x6fbe61cc],0
            st.pending_handle = 0; // mov [0x6fbe61d0],0
            st.main_handle = 0; // mov [0x6fbe5b5c],0
        });
        self.backend.stop(&StopScope::AllMusic);
    }

    /// 点击/复选音查找（E-0129 事实③ [`crate::audio::chain::CLICK_FIND`]→
    /// [`crate::audio::chain::CHECK_FIND`] 门序）：**bit3 清＝禁音**（`FUN_6f33bc20`
    /// 清位即打印 "master sounds disabled, aborting"，E-0279 增补⑯③ 执行台）→
    /// （复选路 bit8 置 → 全零参播 [`PlayRequest::zeroed`]）→ 资产域解析 → 样本通道播放。
    pub fn play_click_sound(&mut self, name: &str, check: bool) -> Option<u32> {
        if !self.category_enabled(master::SFX_ENABLED) {
            return None;
        }
        let resolved = self
            .resolver
            .resolve(name)
            .unwrap_or_else(|| name.to_string());
        let mut req = PlayRequest::zeroed(PlayChannel::Sample, resolved);
        if !(check && self.category_enabled(master::CLICK_DIRECT)) {
            // 非 bit8 直配线：正常参播（音量满幅/常规旗标——播放核随机扰动
            // 前值，扰动本体运行期归 harness）。
            req.volume = 1.0;
        }
        self.backend.play(&req)
    }

    /// 3D 音效播放（E-0129 事实⑤：3D 距离裁剪先行，越限 = [`crate::audio::strings::
    /// CUTOFF`] 断言路不播；2D 直播）。
    pub fn play_sound_3d(&mut self, req: &PlayRequest) -> Option<u32> {
        if !self.category_enabled(master::SFX_ENABLED) {
            return None;
        }
        if let (Some(src), cap) = (req.position3d, self.cutoff_cap) {
            if distance_cutoff(src, self.listener, cap) {
                return None;
            }
        }
        self.backend.play(req)
    }

    /// UI 音量应用（E-0129 事实⑦ [`crate::audio::chain::UI_VOLUME`] 状态机）：双门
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
