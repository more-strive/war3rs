//! Campaign 屏（屏 7）`SlidingDoors` 淡入淡出精灵（`Campaign-Fade.mdx`）的定时器时长源
//! （2026-12-20 R514 MENU-CAMPFADE-W 消费刀）。
//!
//! 证据锚（全部在库；消费窗零 REA job）：
//! - E-0270 增补·MENU-CAMPLOAD-EV 事实⑥（`docs/evidence/e0270.md`；摘要
//!   `evidence/summaries/menu-campload-ev.txt` 117/117）：`CCampaignMenu [+0x3d4]`＝
//!   `SlidingDoors` SPRITE 帧（FDF `BackgroundArt` 直告 `.mdl`，资产 `.mdx` 生效
//!   War3Patch.mpq）；站级序列请求 {0}/{1}/{1}/{2}（`glue::evtrt::CAMPAIGN_FADE_REQ_*`）。
//! - E-0306 事实③⑦⑲⑭㉑（`crates/war3/src/seqreq.rs`）：请求 id＝胶合词表 id、
//!   `FUN_6f186590(精灵,&ids,个数,旗)` 返回首候选时长。
//! - E-0243 §②（`fdf::slot55::tables_ext::EXT_EXTRAS` 屏 7 `register_temps`）：帧名单源。
//!
//! 转录说明：时长＝把站级请求 id 原样喂 [`crate::seqreq::SequenceQueue::submit`]（旗 0＝
//! 替换，与角层 `MenuRuntime::query_corner_media_duration` 同型）；不手推「取哪条媒体
//! 序列」。模型缺席（装配 `None`）＝各站 0.0——如实落 `FUN_6f7c0480` 媒体缺席停摆臂。
//!
//! 未决/不在本刀：精灵旗位与序列实际播放（渲染域窗，R513 沿留③）；入场跟进站 arm 0x13
//! 取字面 0.001f（不读本时长表）。

use crate::glue::evtrt;
use crate::seqreq::{MediaSeqMeta, SequenceQueue, SpriteRng, SubmitOutcome, FLAG_REPLACE};

/// 屏 7 `SlidingDoors` 精灵装配体（`menuflow::assemble` 的 `assemble_campaign_fade_sprite`）。
#[derive(Debug, Clone)]
pub struct CampaignFadeSprite {
    /// FDF `BackgroundArt` 字面（`.mdl` 名）。
    pub art: String,
    /// 实际开档路径（`.mdl` 链读 miss → `.mdx` 变体，E-0183）。
    pub open_path: String,
    /// 序列名表（审计面；媒体序列号＝下标）。
    pub sequences: Vec<String>,
    /// 逐媒体序列运行时元数据（时长源）。
    pub seq_meta: Vec<MediaSeqMeta>,
}

/// 屏 7 三定时器 tag 的淡入淡出精灵媒体时长（秒）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CampaignFadeTimerDurations {
    /// 延迟退场路 `FUN_6f2ee7a0` 请求 {0} 返回时长（`(7,0x13)`；arm 时另加 0.2）。
    pub delay_path_013: f32,
    /// Back 拆卸支请求 {1} 返回时长（`(7,0x15)`）。
    pub back_teardown_015: f32,
    /// 进任务尾请求 {1} 返回时长（`(7,0x14)`）。
    pub mission_tail_014: f32,
}

impl CampaignFadeTimerDurations {
    /// 模型缺席（装配 `None`）＝全 0.0。
    pub const ABSENT: Self = Self {
        delay_path_013: 0.0,
        back_teardown_015: 0.0,
        mission_tail_014: 0.0,
    };
}

/// 一次序列请求的首候选时长（`FUN_6f186590` 返回值；零匹配＝0.0）。
pub fn request_duration(meta: &[MediaSeqMeta], request_ids: &[u32]) -> f32 {
    let mut queue = SequenceQueue::new();
    let mut rng = SpriteRng::default();
    match queue.submit(request_ids, FLAG_REPLACE, meta, &mut rng) {
        SubmitOutcome::Submitted { duration_sec, .. } => duration_sec,
        SubmitOutcome::NoMatch => 0.0,
    }
}

/// 由装配体求三站媒体时长（站级请求 id 单源 [`evtrt::CAMPAIGN_FADE_REQ_*`]）。
pub fn timer_durations(sprite: Option<&CampaignFadeSprite>) -> CampaignFadeTimerDurations {
    let Some(sprite) = sprite else {
        return CampaignFadeTimerDurations::ABSENT;
    };
    CampaignFadeTimerDurations {
        delay_path_013: request_duration(&sprite.seq_meta, &evtrt::CAMPAIGN_FADE_REQ_DELAY_PATH),
        back_teardown_015: request_duration(
            &sprite.seq_meta,
            &evtrt::CAMPAIGN_FADE_REQ_BACK_TEARDOWN,
        ),
        mission_tail_014: request_duration(
            &sprite.seq_meta,
            &evtrt::CAMPAIGN_FADE_REQ_MISSION_TAIL,
        ),
    }
}

#[cfg(test)]
mod tests;
