//! 视觉环境与特效子系统（E-0313 首批可落码契约 E1–E6；2026-12-02 E2-W 纯消费写码窗）。
//!
//! 覆盖 6 组 headless 数据面（与 `evidence/summaries/e0313-fx-env-emu.txt` 90/90 对拍）：
//! - [`daynight`]（**E1**）：`CGameState` 昼夜时钟、`Units\MiscData.txt` 常量、软浮点推进率、
//!   19 键事件跳表、`Dawn/Dusk±0.01` 昼夜切换与光照域昼夜复用/天空重建；
//! - [`lightning`]（**E2**）：`LightningData.slk` 13 列、`Add/Move/Destroy/Color` 10 native、
//!   无钳制颜色打包、软浮点分量读取与双销别名怪癖；
//! - [`effect`]（**E3**）：`AddSpecialEffect*`、`AddSpellEffect*`、`GetAbilityEffect*`、
//!   `effecttype` 6+1 跳表、`DestroyEffect` 三分支与 Fogged 宿主通知链；
//! - [`weather`]（**E4**）：`Weather.slk` 44 列、512 格网列主序、最小未用句柄（首条 0）、
//!   `effectId` 字节翻转、使能去重与音区回调、末条覆盖删除与本地化警告；
//! - [`image_splat`]（**E5**）：图像 0xa0 池（U-5 显式安全口径）＋地面贴花 0x50 池
//!   （`UberSplatData.slk` 22 列、内建 `imageType=4` 图像槽、`Reset/Finish`、双销别名）；
//! - [`texttag`]（**E6**）：漂浮文字内嵌池硬上限 100（`99→0` 分配序、位域分离、双销拦截安全）；
//!
//! E-0313 增补（FXENV-EV2 → FXENV-W 消费，2026-12-06）：[`FxEnvState::advance_frame`]
//! 显式逐帧推进入口＋E7 TextTag 逐帧老化/淡出/自动销毁（[`texttag`]）＋E8 贴花相位推进
//! （[`image_splat`]）＋E9 闪电段几何生成核（[`lightning`]，专用 RNG 显式播种）＋
//! E10 ctor 初值钉值注记（[`daynight`]，行为面不变）。
//! E-0313 增补（FXENV-EV3 → FXENV-W4 消费，2026-12-07）：E9b 闪电每帧体与壳
//! （fmod 相位／脏位门重生成＋UV·索引装配缓存键／全局缓冲二次生成＋0.75·0.25 抖动；
//! 壳逆序遍历＋旗表跳过）与 E12 专用 RNG 开局 `{0,0}`（[`lightning`]）入
//! [`FxEnvState::advance_frame`]（环境总推进 `FUN_6f770670` 内序：贴花链先、闪电尾段
//! 0x6f770705 后）；pool₂ TextTag／天气仍不进本入口（另窗）。
//! E-0313 增补（FXENV-EV3）E11 光照回调三条读数（[`daynight`]：`read_light_day_blend`／
//! `read_light_colormap_slot`／`read_light_snapshot`，勘后读式）接现有昼夜光照域可调用
//! 边界（2026-12-07 E11-W；装配槽显式输入，消费站接线归帧宿主/渲染窗）。
//! E-0313 增补（FXENV-EV4 → EV4-W 消费，2026-12-07）：门位勘误定谳（刷新门 bit2=0x04、
//! 臂选 bit1=0x02）＋槽刷新分派全式（[`daynight::DayNightState::read_host_slot`]——
//! vt+4 臂预置→cb A/B/C 本体→提交→只清门；vt+8 臂回调→只清门无提交）＋注册原语
//! `FUN_6f18ecd0`（模型槽 0/1 与宿主槽 7/8 各用自己的记录）＋`MiscData` 两键装配
//! （`ScaledAnimTime`/`DayHours`→`[+0x398]/[+0x39c]`）＋帧宿主内序勘正（EV4 E
//! ⑬环境推进先于⑭池₁ TextTag）。

pub mod daynight;
pub mod effect;
pub mod image_splat;
pub mod lightning;
pub mod texttag;
pub mod weather;

use std::collections::BTreeMap;

use crate::slk::{SlkCell, SlkDoc};

use daynight::DayNightState;
use effect::EffectManager;
use image_splat::ImageSplatManager;
use lightning::LightningManager;
use texttag::TextTagPool;
use weather::WeatherManager;

/// 0-based 表头列号表（键统一小写 ASCII）。
pub(crate) fn slk_header_map(doc: &SlkDoc<'_>) -> BTreeMap<String, usize> {
    let (_, max_col) = doc.extent();
    let mut map = BTreeMap::new();
    for c in 0..=max_col {
        if let Some(raw) = doc.column_name(c) {
            if let Ok(s) = core::str::from_utf8(raw) {
                map.insert(s.trim().to_ascii_lowercase(), c);
            }
        }
    }
    map
}

pub(crate) fn slk_cell_str(cell: Option<SlkCell<'_>>) -> Option<String> {
    let c = cell?;
    Some(String::from_utf8_lossy(c.value).into_owned())
}

pub(crate) fn slk_cell_f32(cell: Option<SlkCell<'_>>) -> f32 {
    let Some(c) = cell else {
        return 0.0;
    };
    core::str::from_utf8(c.value)
        .ok()
        .and_then(|s| s.trim().parse::<f32>().ok())
        .unwrap_or(0.0)
}

pub(crate) fn slk_cell_i32(cell: Option<SlkCell<'_>>) -> i32 {
    let Some(c) = cell else {
        return 0;
    };
    let Ok(s) = core::str::from_utf8(c.value) else {
        return 0;
    };
    let t = s.trim();
    if let Ok(i) = t.parse::<i32>() {
        i
    } else if let Ok(f) = t.parse::<f32>() {
        cvttss2si_i32(f)
    } else {
        0
    }
}

/// x86 `cvttss2si` 语义原语（向零截断；NaN/Inf/越界 → `i32::MIN = 0x80000000`）。
///
/// 2026-12-07 架构刀 R3：实现已迁 [`crate::math::cvtt::cvttss2si_i32`]，此处仅
/// 转发——`fx_env` 内 `super::cvttss2si_i32` 与外部既有路径均零改动。迁移原因
/// ＝`render/terrain_cliff_fallback` 三处消费它，使渲染层反向依赖本内部模块。
pub use crate::math::cvtt::cvttss2si_i32;

/// 打包 4 个整型颜色通道低字节为引擎 `ARGB` dword：`A<<24 | R<<16 | G<<8 | B`。
#[inline]
pub const fn pack_argb_bytes(r: i32, g: i32, b: i32, a: i32) -> u32 {
    (((a as u32) & 0xFF) << 24)
        | (((r as u32) & 0xFF) << 16)
        | (((g as u32) & 0xFF) << 8)
        | ((b as u32) & 0xFF)
}

/// 闪电颜色无钳制打包（`FUN_6f1f5e00` / 常量 `0x6f956ab0 = 255.0f`）：
/// 逐分量 `cvttss2si(c * 255.0f) & 0xff`，拼 `A<<24 | R<<16 | G<<8 | B`。
#[inline]
pub fn pack_argb_unclamped_f32(r: f32, g: f32, b: f32, a: f32) -> u32 {
    let ch = |c: f32| (cvttss2si_i32(c * 255.0f32) as u32) & 0xFF;
    (ch(a) << 24) | (ch(r) << 16) | (ch(g) << 8) | ch(b)
}

/// 32 位字节序翻转（JASS big-endian fourCC ↔ 内存序 `effectId`）。
#[inline]
pub const fn bswap_u32(v: u32) -> u32 {
    v.swap_bytes()
}

/// E-0313 聚合根（供 `TickExecCore` 单一持有）。
#[derive(Debug, Clone)]
pub struct FxEnvState {
    pub daynight: DayNightState,
    pub lightning: LightningManager,
    pub effects: EffectManager,
    pub weather: WeatherManager,
    pub image_splat: ImageSplatManager,
    pub texttags: TextTagPool,
}

impl Default for FxEnvState {
    fn default() -> Self {
        Self::new()
    }
}

impl FxEnvState {
    pub fn new() -> Self {
        Self {
            daynight: DayNightState::new(),
            lightning: LightningManager::new(),
            effects: EffectManager::new(),
            weather: WeatherManager::default(),
            image_splat: ImageSplatManager::new(),
            texttags: TextTagPool::new(),
        }
    }

    /// **显式逐帧推进入口**（E-0313 增补 B 节；环境总推进 `FUN_6f770670` 内序＝贴花
    /// 相位推进链（`FUN_6f770670 → FUN_6f771060 → FUN_6f742860 → FUN_6f7426d0`
    /// ＝[`ImageSplatManager::advance_ubersplats`]）→ 尾段闪电逐帧链
    /// （`FUN_6f770670` 尾段 0x6f770705 → 壳 `FUN_6f87b640`＝[`LightningManager::advance`]，
    /// FXENV-EV3 A 节调用边）→ 池₁ TextTag 推进（`FUN_6f26e900`）。
    ///
    /// **内序勘正（FXENV-EV4 E 节定谳）**：EV2 B「中段 TextTag→`FUN_6f770670`」
    /// 列举序作废——帧宿主字节钉站序＝⑬`FUN_6f770670(&A,&B,[+0x238])` @0x6f368892
    /// **先于** ⑭`FUN_6f26e900(game,[+0x238])` @0x6f3688ba（地址序即执行序），产品
    /// 内序改为贴花→闪电→池₁ TextTag（2026-12-07 EV4 消费窗）。
    ///
    /// 引擎 dt 源＝`[CGameUI+0x238]`（IdleTick 载荷累计，E-0231 事实G 写站；帧尾清零
    /// @0x6f368a51 字节钉；**U-FH-1 闭合＝FUN_6f770670 实参确为 `[+0x238]`**，
    /// EV4 E ⑬站 `movss xmm0,[esi+0x238]` @0x6f368878 钉）——**调用点已接**
    /// （2026-12-07 FXHOST-W：`world_entry::frame` 帧宿主步；门=cgameui_present；
    /// 缺证调用边 U-FH-2..3 见 `evidence/e0313.md` 消费注记四）；pool₂ TextTag／
    /// 天气的逐帧推进不进本入口（另窗）。`FUN_6f770670` 的 `(&A,&B)` 前两实参
    /// （槽 7/8 快照）消费体未逐＝登记（EV4 E A/B 二元组消费面＝两站实参）。
    pub fn advance_frame(&mut self, dt: f32) {
        self.image_splat.advance_ubersplats(dt);
        self.lightning.advance(dt);
        self.texttags.advance(dt);
    }
}
