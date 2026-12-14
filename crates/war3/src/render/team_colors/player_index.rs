//! 玩家→TeamColor 纹理索引解析站与消费链（E-0264 增补节 ④；面③ 总装体 `FUN_6f335e90` 的逐模型
//! 施加端）。
//!
//! - **解析站 `FUN_6f324c90(ecx=slot)`**（执行台 §2 11 例一致）：`slot ≥ 0x10`→`[0x6fbe6184]−1`；
//!   否则 `v = FUN_6f1c3330(game, slot)` 的槽记录缺／`[记录+0x264]==-1` 时取 slot 本身、否则取
//!   `[记录+0x264]`，结果＝`v mod [0x6fbe6184]`（「槽本身」支同样落入 `div`——族计数 16 下与
//!   摘要句同值）。
//! - **消费链 `FUN_6f31f0d0(ecx=idx, edx=fallback)`**：`idx ≥ 0x10`／`idx == 0xf`／
//!   `[0x6fbe61ec]≠0`（TeamColor 面板当前对象，E-0194）→fallback；game 缺／本机槽
//!   `u16[game+0x28] ≥ 0x10` 亦 fallback（字节读数）；本机槽记录 `FUN_6f32df50≠0` 时扫
//!   `i∈0..0xc`——`FUN_6f1c4fe0(idx,i) ∧ FUN_6f1c4fe0(i,idx)` 命中→`FUN_6f324c90(i)`；否则
//!   `idx==本机`→`[0x6fbe62f0]`、`FUN_6f1c4fe0(本机,idx)≠0`→`[0x6fbe62f4]`、`idx ≥ 0xc`→
//!   `[0x6fbe62f8]`、其余→`[0x6fbe62fc]`（四域＝总装体尾 `FUN_6f02a380(0)`×4 所赋关系色索引）。
//! - **施加 `FUN_6f339390(模型, idx, fallback)`**：`TeamColor[索引]`→匹配键 1、`TeamGlow[索引]`→
//!   匹配键 2（两跳 `FUN_6f186f40`——「(1)/(2)」记法经 e0279 增补（SPLAT-EV，2026-12-06）定谳为
//!   材质 replaceableId 匹配键，**非纹理槽号**，旧读作废；索引无界检）。
//!
//! `FUN_6f1c4fe0(game, cand, ref)`＝读 `Player(cand)` 的 `ALLIANCE_PASSIVE (type=0)` 位掩码测
//! `1 << (ref & 31)`（E-0328）——增补节称「观察者扫描／本机观察 idx」，按该定性即「cand 视 ref
//! 为盟友」。`FUN_6f1c3330`＝`game+0x58+idx*4` 槽记录域（E-0213）。`FUN_6f32df50` 体未读——其
//! 返回值作显式输入。
//!
//! 容器口径（**E-0223 RENDER-EV-99 事实①互证**）：`[game+0x58]` 槽带＝16 元引用
//! 计数槽（ctor `FUN_6f1bab90` `[+0x54]=0x10` 容量），12＝有效玩家槽（三广播体循环
//! 界 `cmp esi,0xc`）；填装体 `FUN_6f1ca1e0` 第二段写 `[记录+0x264]=槽序号`——与
//! [`SLOT_RECORD_COLOR`] 读法同址；元素对象＝`InstanceGenerator<CPlayerWar3>` 生成。

use std::collections::{BTreeMap, BTreeSet};

use super::texture_slot::{KEY_TEAM_COLOR, KEY_TEAM_GLOW};
use super::TeamColorAssembly;
use crate::model::MdlxModel;

/// 解析站（FUN_6f324c90：ecx=slot）。
pub const FN_COLOR_INDEX: u32 = 0x6f32_4c90;
/// 槽记录取体（FUN_6f1c3330(game, slot)——E-0213）。
pub const FN_SLOT_RECORD: u32 = 0x6f1c_3330;
/// 消费链（FUN_6f31f0d0：ecx=idx，edx=fallback）。
pub const FN_RESOLVE_COLOR_INDEX: u32 = 0x6f31_f0d0;
/// 本机槽记录判据（FUN_6f32df50——增补节「观察者」判据；体未读）。
pub const FN_LOCAL_RECORD_FLAG: u32 = 0x6f32_df50;
/// 联盟被动位测试（FUN_6f1c4fe0(game, cand, ref)——E-0328）。
pub const FN_ALLIANCE_PASSIVE_TEST: u32 = 0x6f1c_4fe0;
/// 双纹理槽施加（FUN_6f339390：ecx=模型，edx=idx，栈参 fallback）。
pub const FN_APPLY_TEAM_TEXTURES: u32 = 0x6f33_9390;
/// 纹理槽写体（FUN_6f186f40(model, edx=纹理句柄, [esp+4]=材质 replaceableId 匹配键)
/// ret 4——e0279 增补（SPLAT-EV）A 节参数向定谳，2026-12-06；旧读「(模型, 名, 槽)」
/// 作废。承载见 [`super::texture_slot`]）。
pub const FN_TEXTURE_SLOT_SET: u32 = 0x6f18_6f40;
/// 变体：`(ecx, edx=fallback)`→消费链→`TeamColor[索引]` 名（FUN_6f3266d0；语义未落码——增补节
/// 该句与字节有出入，登记取证窗）。
pub const FN_VARIANT_RESOLVE_TO_NAME: u32 = 0x6f32_66d0;
/// 变体：`FUN_6f324c90` 后以结果作 fallback 尾跳上行（FUN_6f3266e0；ecx 来源未读）。
pub const FN_VARIANT_SLOT_TO_NAME: u32 = 0x6f32_66e0;

/// CGameState 单例（`[0x6fbe4238]`——E-0257）。
pub const DAT_GAME_STATE: u32 = 0x6fbe_4238;
/// 队色族计数（`[0x6fbe6184]`）。
pub const DAT_TEAM_COLOR_COUNT: u32 = 0x6fbe_6184;
/// 'TeamColor%02u' 名数组（`[0x6fbe6188]`）。
pub const DAT_TEAM_COLOR_ARRAY: u32 = 0x6fbe_6188;
/// 'TeamGlow%02u' 名数组（`[0x6fbe61a0]`）。
pub const DAT_TEAM_GLOW_ARRAY: u32 = 0x6fbe_61a0;
/// TeamColor 面板当前对象全局（`[0x6fbe61ec]`——E-0194；≠0 即消费链整体回退）。
pub const DAT_TEAMCOLOR_PANEL_CURRENT: u32 = 0x6fbe_61ec;
/// 关系色域：`idx==本机`。
pub const DAT_DOMAIN_SELF: u32 = 0x6fbe_62f0;
/// 关系色域：本机视 idx 为盟友（增补节「本机观察 idx」）。
pub const DAT_DOMAIN_ALLY_OF_LOCAL: u32 = 0x6fbe_62f4;
/// 关系色域：`idx ≥ 0xc`。
pub const DAT_DOMAIN_SLOT_GE_C: u32 = 0x6fbe_62f8;
/// 关系色域：其余。
pub const DAT_DOMAIN_OTHER: u32 = 0x6fbe_62fc;

/// 本机槽 `u16[game+0x28]`。
pub const GAME_FIELD_LOCAL_SLOT: u32 = 0x28;
/// 槽记录数组 `[game+0x58+4*slot]`（E-0213）。
pub const GAME_FIELD_SLOT_RECORDS: u32 = 0x58;
/// 槽记录队色覆盖索引 `[记录+0x264]`。
pub const SLOT_RECORD_COLOR: u32 = 0x264;
/// 槽号上限（`slot ≥ 0x10` 走「族计数−1」／消费链回退）。
pub const SLOT_LIMIT: u32 = 0x10;
/// 强制回退的槽号（`idx == 0xf`）。
pub const FALLBACK_SLOT_0F: u32 = 0xf;
/// 互盟扫描的 `i` 上界（`i < 0xc`）。
pub const MUTUAL_ALLY_SCAN_LIMIT: u32 = 0xc;
/// 「槽 ≥ 0xc」域下界。
pub const DOMAIN_SLOT_MIN_C: u32 = 0xc;
/// 纹理槽：TeamColor。
pub const TEXTURE_SLOT_TEAM_COLOR: u32 = 1;
/// 纹理槽：TeamGlow。
pub const TEXTURE_SLOT_TEAM_GLOW: u32 = 2;

/// 槽记录（`FUN_6f1c3330(game, slot)` 的读面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SlotRecord {
    /// `[记录+0x264]`：队色覆盖索引；`-1`＝未设（→槽本身）。
    pub color_264: i32,
    /// `FUN_6f32df50(记录)` 返回值（非零＝进互盟扫描；体未读——显式输入）。
    pub local_flag: u32,
}

/// game 状态读面（运行期值的显式供给形）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameStateView {
    /// `u16[game+0x28]` 本机槽。
    pub local_slot: u16,
    /// 槽记录（缺＝空记录）。
    pub slot_records: BTreeMap<u32, SlotRecord>,
    /// `FUN_6f1c4fe0(game, cand, ref)≠0` 的 `(cand, ref)` 对集。
    pub alliance_passive: BTreeSet<(u32, u32)>,
}

/// 解析站与消费链的读面环境（全局单元值＝显式输入）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorIndexEnv {
    /// `[0x6fbe6184]` 队色族计数。
    pub family_count: u32,
    /// `[0x6fbe61ec]`（≠0→回退）。
    pub teamcolor_panel_current: u32,
    /// `[0x6fbe62f0]`。
    pub domain_self: u32,
    /// `[0x6fbe62f4]`。
    pub domain_ally_of_local: u32,
    /// `[0x6fbe62f8]`。
    pub domain_slot_ge_c: u32,
    /// `[0x6fbe62fc]`。
    pub domain_other: u32,
    /// `[0x6fbe4238]`（缺＝无 game）。
    pub game: Option<GameStateView>,
}

/// 解析站 `FUN_6f324c90(ecx=slot)`：槽→队色族索引。
///
/// `family_count == 0` 且走取余支＝引擎 `div` 零（#DE）——不在建模集，显式拒绝。
pub fn team_color_index(slot: u32, env: &ColorIndexEnv) -> u32 {
    // 6f324c93 cmp esi,0x10；6f324c96 jb → 6f324c98 mov eax,[0x6fbe6184]；6f324c9d dec eax
    if slot >= SLOT_LIMIT {
        return env.family_count.wrapping_sub(1);
    }
    let value = match env.game.as_ref().and_then(|g| g.slot_records.get(&slot)) {
        // 6f324ca8 / 6f324cb2 je 0x6f324cbf → mov eax,esi（槽本身）
        None => slot,
        // 6f324cba cmp eax,-1；6f324cbd jne → 6f324cbf mov eax,esi
        Some(rec) if rec.color_264 == -1 => slot,
        // 6f324cb4 mov eax,[eax+0x264]
        Some(rec) => rec.color_264 as u32,
    };
    // 6f324cc1 xor edx,edx；6f324cc3 div [0x6fbe6184]；6f324cca mov eax,edx
    assert!(
        env.family_count != 0,
        "FUN_6f324c90：[0x6fbe6184]==0 时为 div 零（#DE）——不在建模集"
    );
    value % env.family_count
}

/// 消费链 `FUN_6f31f0d0(ecx=idx, edx=fallback)`：idx→关系色索引。
///
/// `None`＝未定：本机槽记录缺时引擎对空记录调 `FUN_6f32df50(0)`，该体未读——不建模。
pub fn resolve_color_index(idx: u32, fallback: u32, env: &ColorIndexEnv) -> Option<u32> {
    let fb = || Some(fallback);
    // 6f31f0d9 cmp edi,0x10；6f31f0e2 cmp edi,0xf；6f31f0eb cmp [0x6fbe61ec],0 → 6f31f1a0 回退
    if idx >= SLOT_LIMIT || idx == FALLBACK_SLOT_0F || env.teamcolor_panel_current != 0 {
        return fb();
    }
    // 6f31f0f8 mov ebx,[0x6fbe4238]；6f31f0fe test ebx,ebx → 回退
    let Some(game) = env.game.as_ref() else {
        return fb();
    };
    // 6f31f106 movzx esi,word [ebx+0x28]；6f31f10d cmp esi,0x10 → 回退
    let local = u32::from(game.local_slot);
    if local >= SLOT_LIMIT {
        return fb();
    }
    // 6f31f119 call 0x6f1c3330；6f31f120 call 0x6f32df50
    let Some(local_rec) = game.slot_records.get(&local) else {
        return None;
    };
    let allied = |cand: u32, referent: u32| game.alliance_passive.contains(&(cand, referent));
    // 6f31f125 test eax,eax；6f31f127 je → 跳过扫描
    if local_rec.local_flag != 0 {
        // 6f31f129 xor esi,esi；循环 6f31f130 (edi,esi)→6f31f13d (esi,edi)；6f31f14b cmp esi,0xc
        for i in 0..MUTUAL_ALLY_SCAN_LIMIT {
            if allied(idx, i) && allied(i, idx) {
                // 6f31f163 mov ecx,esi；6f31f165 call 0x6f324c90
                return Some(team_color_index(i, env));
            }
        }
    }
    // 6f31f153 cmp edi,esi → 6f31f157 mov eax,[0x6fbe62f0]
    if idx == local {
        return Some(env.domain_self);
    }
    // 6f31f171 push edi；push esi → FUN_6f1c4fe0(esi=本机, edi=idx) → 6f31f17e mov eax,[0x6fbe62f4]
    if allied(local, idx) {
        return Some(env.domain_ally_of_local);
    }
    // 6f31f18a mov eax,[0x6fbe62fc]；6f31f18f cmp edi,0xc；6f31f193 cmovae eax,[0x6fbe62f8]
    Some(if idx >= DOMAIN_SLOT_MIN_C {
        env.domain_slot_ge_c
    } else {
        env.domain_other
    })
}

/// 双纹理槽施加结果（`FUN_6f339390`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamTextureSlots {
    /// 消费链落定的索引。
    pub index: u32,
    /// `TeamColor[索引]`→槽 1。
    pub team_color: String,
    /// `TeamGlow[索引]`→槽 2。
    pub team_glow: String,
}

/// `FUN_6f339390(模型, idx, fallback)` 的纹理名面：TeamColor[索引]→槽 1、TeamGlow[索引]→槽 2。
///
/// `None`＝未定（消费链未定）或索引越出数组——引擎 `lea esi,[eax*4]` 无界检（越界＝越界读，
/// 不建模）。
pub fn apply_team_textures(
    team: &TeamColorAssembly,
    idx: u32,
    fallback: u32,
    env: &ColorIndexEnv,
) -> Option<TeamTextureSlots> {
    let index = resolve_color_index(idx, fallback, env)?;
    // 6f3393ad lea esi,[eax*4]；6f3393ab push 1；6f3393c4 push 2
    let team_color = team.team_color.get(index as usize)?.clone();
    let team_glow = team.team_glow.get(index as usize)?.clone();
    Some(TeamTextureSlots {
        index,
        team_color,
        team_glow,
    })
}

// ===== (b) 替换算子与逐层有效纹理表（e0279 增补（SPLAT-EV）B 节消费，2026-12-06） =====

/// 单条替换算子：匹配键 ← TeamColor／TeamGlow 名（`FUN_6f339390` 两跳
/// `FUN_6f186f40` 各自的（匹配键, 名）对；S10 第 64 行）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamTextureReplacement {
    /// 匹配键（TeamColor=1／TeamGlow=2——MDLX replaceableId 由匹配键字节背书）。
    pub key: u32,
    /// 纹理名（`TeamColor%02u`／`TeamGlow%02u`，取自总装配）。
    pub name: String,
}

/// 两条替换算子（键 1←`TeamColor[索引]`、键 2←`TeamGlow[索引]`）。
///
/// 名字面与 [`apply_team_textures`] 同源同解析（消费链未定／索引越出数组＝
/// `None` 同步）；键 0x15/0x16/0x1f 与运行期解析值键的纹理语义不在证据内——
/// 只登记不实现（[`super::texture_slot`] 站点表）。
pub fn replacement_operators(
    team: &TeamColorAssembly,
    idx: u32,
    fallback: u32,
    env: &ColorIndexEnv,
) -> Option<[TeamTextureReplacement; 2]> {
    let slots = apply_team_textures(team, idx, fallback, env)?;
    Some([
        TeamTextureReplacement {
            key: KEY_TEAM_COLOR,
            name: slots.team_color,
        },
        TeamTextureReplacement {
            key: KEY_TEAM_GLOW,
            name: slots.team_glow,
        },
    ])
}

/// 队色／队辉已装纹理句柄（对 [`TeamTextureHandles::index`] 的两张队色纹理——
/// 装载域归 render 装载面，句柄值显式输入）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TeamTextureHandles {
    /// 队色下标（句柄对应 `[index]`——caller 侧对应关系入参化）。
    pub index: u32,
    /// 键 1（`TeamColor[index]`）已装纹理句柄。
    pub color: u32,
    /// 键 2（`TeamGlow[index]`）已装纹理句柄。
    pub glow: u32,
}

/// 一层的施加后有效纹理（B 节「施加后的逐层有效纹理表」读面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerEffectiveTexture {
    /// 键命中且有输入 ⇒ 队色纹理句柄。
    Replaced {
        /// 命中键（1=TeamColor／2=TeamGlow）。
        key: u32,
        /// 队色纹理句柄。
        texture: u32,
    },
    /// 无输入或键未命中 ⇒ 维持层自身（层 texture_id 越 TEXS 界同此态——越界读
    /// 不建模，登记）。
    KeepLayer,
}

/// 施加后的逐层有效纹理表（模型＋队色下标＋队色纹理句柄 ⇒ 每层有效纹理；
/// 无队色输入（`None`）⇒ 全层维持层自身＝「维持现状」）。
///
/// 层序＝geoset 主序 × 层 0..n（`MaterialLayer` 序）。键匹配语义＝层引用 TEXS
/// 记录的 replaceable（B 节：1=TeamColor、2=TeamGlow 由匹配键字节背书）；
/// 其余 replaceable 值（站点键 0x15/0x16/0x1f/运行期键）纹理语义不在证据内＝
/// 维持层自身。
pub fn effective_layer_textures(
    model: &MdlxModel,
    handles: Option<&TeamTextureHandles>,
) -> Vec<Vec<LayerEffectiveTexture>> {
    model
        .geosets
        .iter()
        .map(|gs| {
            model
                .materials
                .get(gs.material_index() as usize)
                .map(|m| {
                    m.layers
                        .iter()
                        .map(|l| {
                            let key = model
                                .textures
                                .get(l.texture_id as usize)
                                .map(|t| t.replaceable);
                            match (handles, key) {
                                (Some(h), Some(k)) if k == KEY_TEAM_COLOR => {
                                    LayerEffectiveTexture::Replaced {
                                        key: k,
                                        texture: h.color,
                                    }
                                }
                                (Some(h), Some(k)) if k == KEY_TEAM_GLOW => {
                                    LayerEffectiveTexture::Replaced {
                                        key: k,
                                        texture: h.glow,
                                    }
                                }
                                _ => LayerEffectiveTexture::KeepLayer,
                            }
                        })
                        .collect()
                })
                .unwrap_or_default()
        })
        .collect()
}
