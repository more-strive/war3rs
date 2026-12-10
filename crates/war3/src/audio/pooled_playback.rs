use super::{
    distance_cutoff, master, select_variant, AudioBackend, AudioDirector, AudioPool,
    AudioPoolError, NameResolver, PlayChannel, PlayRequest, PooledSound, ScreenMusicOutcome,
    SoundKind, SoundSource, VariantMode,
};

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
    /// 会话交接旗（[`crate::audio::chain::SESSION_STORE`] 形）随播置位。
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
        if !self.screen_music_enabled() {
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

    /// 过渡音·循环帧契约（E-0129 事实⑥ [`crate::audio::chain::LOOP_FRAME`] 环 + 池装载步）：
    /// 旗标门（[`LoopFrameState::flag`]）→ 旧柄停（先停后建——原版查询→旧柄
    /// 停→懒建序）→ 版本化名解析（失败回退原柄；两段 miss = 资源缺失面
    /// [`AudioPoolError::Missing`]——池消费视角统一口径）→ 池装载（失败零播放）
    /// → Sample 播放（音量 0 启动 = [`crate::audio::strings::ZERO_VOLUME`] 告警路仍播、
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
        self.stop_loop_frame();
        if !self.loop_frame_enabled() {
            return play;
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

    /// 单位音效契约（E-0129 事实⑤ 播放核 [`crate::audio::chain::PLAY_CORE`] 内序 + 池装载
    /// 步）：master 门（**bit3 清＝禁音**——事实⑤ 播放核头部门，[`crate::audio::strings::ALL_DISABLED`]
    /// 路；E-0279 增补⑯③ 执行台定极性）
    /// → 3D 距离裁剪（源位姿 vs 听者，越限 = [`crate::audio::strings::CUTOFF`] 断言路**不装载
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
        if !self.category_enabled(master::SFX_ENABLED) {
            return play; // master 门（事实⑤ 播放核头部；bit3 清=禁）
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
        if !self.category_enabled(master::SFX_ENABLED) {
            return play; // master 门（事实⑤ 播放核头部；bit3 清=禁）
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
    /// 标签查表 [`crate::soundinfo::SoundInfoTable`]（**大小写不敏感**——E-0283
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
        if !self.category_enabled(master::SFX_ENABLED) {
            return PooledPlay::empty(SoundFamily::Unit, label);
        }
        let Some(entry) = table.entry(label) else {
            // 标签 miss = 资源缺失（池消费视角统一面）；零装载零播放。
            let mut play = PooledPlay::empty(SoundFamily::Unit, label);
            play.error = Some(AudioPoolError::Missing(label.to_string()));
            return play;
        };
        let variants = entry.variant_paths();
        self.play_unit_sound_variant_pooled(pool, source, &entry.label, &variants, req, mode, rand)
    }

    /// 事件音效契约（E-0129 事实③ [`crate::audio::chain::CLICK_FIND`]→[`crate::audio::chain::CHECK_FIND`]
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
        if !self.category_enabled(master::SFX_ENABLED) {
            return play; // bit3 清=禁（事实③ 总门——`FUN_6f33bc20` 清位早退）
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
        if !(check && self.category_enabled(master::CLICK_DIRECT)) {
            req.volume = 1.0; // 非 bit8 直配线：正常参播（扰动前值满幅）
        }
        play.handle = self.backend.play(&req);
        play
    }
}
