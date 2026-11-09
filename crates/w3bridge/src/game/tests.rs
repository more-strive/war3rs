//! 宿主域测试：出生状态先于 region 回调 / 分类位经目录进 VM /
//! Issue* 经 sim 域分派 / 施法管线 e2e（法力同步 + 五相位）。
//!
//! 分文件按测试域（§4.1 体量）：assembly 组装与读面 / catalog 对象目录 /
//! orders 命令 / spell 施法相位 / hero 英雄数值 / effects 技能效果 /
//! items 物品库存 / dust 尘链全链（ADR-0011 验收件）/ time 昼夜时钟。

mod assembly;
mod authority;
mod catalog;
mod cooldowns;
mod cooldowns_items;
mod courier;
mod dust;
mod eattree;
mod effects;
mod grounditems;
mod hero;
mod invulnerability;
mod items;
mod itemslots;
mod learn;
mod names;
mod orderev;
mod orders;
mod player_layout;
mod resources;
mod sellunit;
mod shop;
mod spell;
mod time;
mod useitem;
