//! JASS 动画 native 族→请求载荷的桥映射（E-0332 落码契约 8「JASS 桥映射」；事实⑨）。
//!
//! 模型无关面（脚本运行域内无媒体在场）：只产「请求 id 向量＋旗」或「按索引」的边界载荷
//! [`crate::world_runtime::unit_attrs::AnimRequest`]，媒体在场侧（呈现域）以
//! [`super::UnitAnim::request_ids`]／[`super::UnitAnim::request_index`]／[`super::UnitAnim::slot_8c`] 解析候选
//! （请求体不耗全局面：`UnitAnimGlobals` 只在绘制帧的选序与推进里用到）。
//!
//! 证据契约（S3 pins；D 节 13 例＋末组执行）：
//! - **共核 `FUN_6f1f7280`**：句柄→单位→精灵→串读取→分词 [`super::wordtable::jass_tokenize`]（空格）→追加对象数据
//!   `animPropsCount`（`FUN_6f322e40`，记录 `[unit+0x30]`+0x100）／`animProps`（`FUN_6f322e10`，+0x104）逐词 id →
//!   `FUN_6f186590(精灵, &向量, (数, 旗))`→丢弃返回值。**不经 CUnit 槽 ⇒ 标签表 `unit+0x2e0` 不被改写**（D 节 13 例
//!   标签表皆保持初值）。
//! - **旗**：`SetUnitAnimation`（0x6f1f7230）→ 0；`QueueUnitAnimation`（0x6f1f26f0）→ 2；`SetUnitAnimationWithRarity`
//!   （0x6f1f73c0）＝`dec [rarity]; mov eax,0x10; jne; mov eax,0x20` ⇒ **rarity==1 → 0x20（留最小权重）、其余 → 0x10**
//!   （留最大权重）。
//! - **`SetUnitAnimationByIndex`**（0x6f1f7250）→ `FUN_6f6a0ad0`→`FUN_6f186820(精灵, idx, 0)`。
//! - **`AddUnitAnimationProperties`**（0x6f1da540）：逐空格词查词表（表外→stand 4），`add≠0` ⇒ 加次标签，否则撤；
//!   **每处理一词即经 CUnit 槽 `+0x8c` 以主标签重发请求** `(FUN_6f668db0(unit), 0, 1)`（站 0x6f1da5c6，S8.38）——
//!   重发载荷＝当时的整张标签表（槽体 `(&unit+0x2e0, [unit+0x2d8], 旗)`）。
//!
//! 边界：`animProps` 的装载来源（对象数据字段串在库，SLK 列与装载体未逐——E-0332 未决 2）作记录字段
//! [`crate::world_runtime::unit_attrs::UnitAttrRecord::anim_props`] 的显式输入，缺省空；本体的分词形只沿 D 节向量
//! （单词与空格分隔双词），与共核分词体是否同体未证。

use crate::world_runtime::unit_attrs::{
    unit_attrs_va, AnimRequest, UnitAttrState, UnitBoundaryEvent,
};

use super::engine::{tag_add, tag_remove};
use super::wordtable::{jass_tokenize, lookup_word, JASS_DEFAULT_TAG};

/// `SetUnitAnimation` 交共核的旗。
pub const NATIVE_FLAG_SET: u32 = 0;
/// `QueueUnitAnimation` 交共核的旗（0x6f1f26f9 `push 2`）。
pub const NATIVE_FLAG_QUEUE: u32 = 0x2;
/// `SetUnitAnimationByIndex` 交按索引体的旗。
pub const NATIVE_FLAG_BY_INDEX: u32 = 0;

/// `SetUnitAnimationWithRarity` 的稀有度旗（S3 pins 6）：rarity==1 → 0x20（留最小权重），其余 → 0x10（留最大权重）。
pub const fn rarity_flag(rarity: i32) -> u32 {
    if rarity == 1 {
        super::ring::FLAG_MIN_WEIGHT
    } else {
        super::ring::FLAG_MAX_WEIGHT
    }
}

/// 动画四式共核 `FUN_6f1f7280`：请求 id 向量＝分词 id（表外词取 4）后接对象数据 animProps 词；不写标签表。
pub fn common_core(state: &mut UnitAttrState, unit: i32, anim_name: &str, flag: u32) -> Vec<u32> {
    let mut ids = jass_tokenize(anim_name);
    ids.extend_from_slice(&state.record_or_default_mut(unit).anim_props);
    state.push_trace(
        "anim_common",
        unit_attrs_va::ANIM_COMMON_CORE,
        unit,
        &[ids.len() as u32, flag],
    );
    state.push_event(UnitBoundaryEvent::AnimRequest {
        unit,
        request: AnimRequest {
            ids: ids.clone(),
            flag,
            index: None,
            via_unit_slot: false,
        },
    });
    ids
}

/// `SetUnitAnimationByIndex`：`0x6f6a0ad0`→`FUN_6f186820(精灵, idx, 0)`（按索引体自做越界门）。
pub fn by_index(state: &mut UnitAttrState, unit: i32, index: u32) {
    state.push_event(UnitBoundaryEvent::AnimRequest {
        unit,
        request: AnimRequest {
            ids: Vec::new(),
            flag: NATIVE_FLAG_BY_INDEX,
            index: Some(index),
            via_unit_slot: false,
        },
    });
}

/// `AddUnitAnimationProperties`：逐词加／撤次标签，每词后经槽 `+0x8c` 以主标签重发（载荷＝当时整张标签表）。
/// 返回逐词的请求载荷。
pub fn add_properties(
    state: &mut UnitAttrState,
    unit: i32,
    prop: &str,
    add: bool,
) -> Vec<Vec<u32>> {
    let mut out = Vec::new();
    for word in prop.split(' ').filter(|w| !w.is_empty()) {
        let tag = lookup_word(word, JASS_DEFAULT_TAG);
        {
            let rec = state.record_or_default_mut(unit);
            if add {
                tag_add(&mut rec.anim_tags, tag);
            } else {
                tag_remove(&mut rec.anim_tags, tag);
            }
        }
        let ids = state
            .record(unit)
            .map_or_else(Vec::new, |r| r.anim_tags.clone());
        state.push_event(UnitBoundaryEvent::AnimRequest {
            unit,
            request: AnimRequest {
                ids: ids.clone(),
                flag: 0,
                index: None,
                via_unit_slot: true,
            },
        });
        out.push(ids);
    }
    out
}
