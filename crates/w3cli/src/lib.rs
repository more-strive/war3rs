//! w3cli 库面（命令实现与集成测试共享）：serve --map 的脚本对局组装
//! （ADR-0010）与 replay 的脚本局重放驱动器。binary 侧经 `w3cli::serve`
//! / `w3cli::replay` 调用同一份实现（装载链/泵/槽位布局单一来源）。
//! render3d（R3.3 起）：3D 出图链入 lib 供 e2e 断言逐英雄选型
//! （art/png 是它的叶子依赖，随行入册）。

mod art;
pub mod benchmark;
/// 验收台账分析面（第一百六十九刀 `serve --ledger` 的消费端）
pub mod fonts;
/// 4.5 P1-d2b：平台内网面 CLI（feature `intapi`）
#[cfg(feature = "intapi")]
pub mod intapi_serve;
pub mod ledger;
mod png;
#[cfg(feature = "window")]
pub mod props;
pub mod render3d;
pub mod replay;
pub mod serve;
/// 单人组局 bot 驱动器（轨道⑩ S1，docs/SOLO.md）：serve --solo 的
/// 「另外九个人」——真人 TCP 受理径驱动，人类座位零介入
pub mod solo;
/// watch 实时窗口的单位 3D 模型供给（ART3D R3 收官）：kind 档种子 +
/// rawcode 惰性装载探针，装配在宿主、成品直传 w3game（客户端壳不碰
/// MPQ）；缺席回退 2D 精灵
pub mod watch_models;
/// watch 实时窗口的预烘焙成品底图（ART3D R7）：真贴图烘焙上移 CLI，
/// 成品直传 w3game（客户端壳不碰 MPQ）；缺席回退内置烘焙
pub mod watch_terrain;
/// watch 实时窗口的 GPU 3D 地形供给（W7 / ADR-0016）：地表/水面/岸浪/
/// 装饰物/崖面全链装载，成品直传 w3render boot_3d；缺席回退平面 2D 档
#[cfg(feature = "window")]
pub mod watch_terrain3d;
