# 购买后选取与 HUD 20261222
契约 E-0323 OPENING-A 酒馆表、E-0328 SELL 与 DN、E-0335 Q4、E-0318 Q5。取证边界为同位拾取不造优先级，SELL 不代替 QP1。预期英雄单独可选时投影命中，world_data / project_info 共用世界句柄、所有权及运行属性，选取不改镜头。

## 证据与实现
核对 War3.exe 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2、Game.dll e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a、DotA v6.83d.w3x f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c。E-0323 evidence/summaries/e0323-opening-camera-a.txt、E-0328 DN 区域进入、E-0318 Q5 0x6f1e8a30→0x6f0427f0、E-0333 信息条、E-0308 英雄运行数据。未投新 REA。
新增 crates/war3/tests/dota_sale_hero_hud.rs，复用 tests/dota_lane::boot_dota_lane_with、dota_purchase/harness::summary_sellunits、world_entry::pick_script_unit_at、game_hud::data::world_data 与 selection_info::project_info。带地形车道，显式装载首馆表，purchase_for_entity 无资源门，构造投影取英雄位置，独立于菜单验收。没有改写生产行为。

## 结果及缺口
n008 的 Hmbr 落点 (-7360,6464) 与酒馆重合，首次拾取返回酒馆。只在测试里关卖家可选位后才命中英雄。验证绑定句柄、owner=1、controlled=true、运行态等级与三围以及清选后去除快照，无镜头变动。孤立车道观测 level=1 三围 0 主属性 Str，HP/MP 和名称缺席。script_runtime/tick_exec/state.rs 创建用 HeroState::default()，该车道未装对象表，不能据此代表真实面板数据。技能、背包未验。不得改为同位英雄优先，等距规则未证。SELL 本身不触发 K1 登记及自动选择，DN→QX1→QP1 被 IsUnitInRegion 阻断，需区域核证据和进入事件支持，不补猜测镜头与出生点。
WAR3_REQUIRE_DOTA_CORPUS=1 CARGO_PROFILE_TEST_DEBUG=0 cargo test -p war3 --test dota_sale_hero_hud -- --nocapture 通过 1/1。全量未跑（多窗口令）。
