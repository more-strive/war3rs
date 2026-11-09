//! AOre 重生族画像（⑪ G6 复活链勘察定案，2026-11-09）：`code==AOre`
//! （Reincarnation——牛头人酋长重生基族）的 **DataA{lv} = 重生延迟秒**。
//! 引擎语义档：单位死亡后延迟 N 秒**原地满血重生**——复活的本体在
//! 引擎技能行为，脚本零复活动作（DotA 6.83d 实证见下）。
//!
//! 真档铁证（图内导入版 AbilityData.slk——listfile 删减致 `mpq list`
//! 不可见，块表 1298 项，`mpq extract` 按名可取）：
//! - `A29M`（DotA 信使本命重生技）：DataA1=**140**——与真图脚本 BRO
//!   倒数 `BUO=140`（非升级档）**互证闭合**；
//! - `A2XL`（升级信使重生技）：DataA1=**180**——与 BRO `BUO=180`
//!   （RXI 升级形态判定）互证；升级壳 A2XM（Aspb）DataA1 内含 A2XL，
//!   基础壳 A29N 内含 A29M（壳链两态）；
//! - 基表本名 `AOre`（牛头人酋长重生）：DataA1=**7**（四槽同值）。
//!   图内 SLK 整表替换（239 刀定案）——图局基表本名行不可见，melee
//!   局自然落基表，两态皆由级联正确呈现；
//! - 脚本侧（war3map.j）：CIO 死亡播报+全队赏金 → BRO 1s 周期纯
//!   leaderboard 倒数 UI（GetTriggerEvalCount 当秒表）+BQO==2 时
//!   SetUnitPosition 挪尸至泉 → BQO==0 销毁计时触发——**复活不在
//!   脚本**，等引擎 AOre 行为到期重生。
//!
//! 消费面（世界死亡重生引擎语义）挂 sim 腿刀认领（死亡计时+翻活+
//! 满血满魔），本模块只承诺「重生延迟可查」的数据语义；其余图内
//! AOre 族（A01Y 3s/A1AZ 2s/A2NG 10s）同径读面，消费语义不预判。

use super::AbilityData;

/// 重生基族码（SLK `code` 列字面）
const REINCARNATION_CODE: [u8; 4] = *b"AOre";

impl AbilityData {
    /// 重生延迟（秒，等级 1 基）：`code==AOre` 族门 + DataA 槽读原值。
    /// 非 AOre 技能 / 越级 / 列缺席答 None——消费方（世界重生计时）
    /// 以 None 判「无重生语义」。
    pub fn reincarnation_delay(&self, level: u32) -> Option<u32> {
        if self.code != Some(REINCARNATION_CODE) {
            return None;
        }
        self.slot_idx(level)
            .and_then(|i| self.data_a[i])
            .map(|secs| secs.max(0.0) as u32)
    }
}
