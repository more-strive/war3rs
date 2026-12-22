# DotA 英雄初始状态对象数据装配 20261222

目标：在既有酒馆售表、购买执行域与单位库存链上，把「购买/创建英雄」时引擎 `CAbilityHero` 的已登记对象数据初值装配进 `HeroState`，使新购英雄的三围/成长、主属性、5 槽技能定义、技能点、能力标志位、初始法力和人口占用来自真实生效对象数据，而不是 `HeroState::default()` 占位；不硬编码英雄列表/数值。

## 证据与实现

- 证据（在库、零新 REA job、零 War3.exe 启动/attach、零截图/OCR/视觉推断）：
  - E-0308 Q1 事实 1/4/5：英雄 ID 判定 `IsHeroUnitId`；`Primary` 编码 `'I'/'i'→INT(2)`、`'A'/'a'→AGI(3)`、其余 `STR(1)`；`CAbilityHero` `+0x20` 能力标志 bit7 `0x80` 由 `Setup` 置位；`+0x90` 技能点初值 `min(1, sum(max_lv))`；`+0xf0..+0x104` 5 槽技能 ID 由 `heroAbilList` 按 `" ,-_"` 拆分，最大等级/基础需求等级/跳级步长取 `AbilityDef+0x3c/+0x40/+0x44`；`+0x94/+0xa8/+0x7c` 三围基础＋绿字、`+0xd0..+0xe4` 成长、`+0xcc` 主属性。
  - E-0333 段二：`AbilityMetaData` 四字节 LE 键 `alev`→levels、`arlv`→reqLevel、`alsk`→levelSkip，对应 `AbilityDef+0x3c/+0x40/+0x44`。
  - E-0308 Q5：`Unit_ReviveFinalize` 法力初值 `FUN_6f67cec0(type_id)`＝`UnitBalance.slk::mana0`（缺省 100.0）；人口上限门用 `Unit_GetFoodUsed`＝`UnitBalance.slk::fused`（`ufoo`）。
  - 对象库供给：`UnitObjDb::load_effective(..., Some(map))` 生效覆盖档 + `AbilityObjDb::load_effective(..., Some(map))` + `load_ability_profile` 串表（已登记对象文件解析数据）。
- 生产改动：
  - 新增 `crates/war3/src/world_runtime/hero/setup.rs`：`HeroSetupProfile`（主属性、三围、三项成长、5 槽 `HeroAbilitySlot`、`mana0`、`food_used`）、`HeroSetupTable`、`split_hero_abil_list`、`build_hero_setup_table(unit_db, ability_db, profile)`。遍历生效 `UnitBalance` 行键中 `is_hero_unit_id` 行，经 `resolve_unit_obj_fields` 取 `upra/ustr/uagi/uint/ustp/uagp/uinp/umpi/ufoo`，经 `uhab` 拆槽并以 `standard_field(alev/arlv/alsk)` 查能力数据；缺行/缺格按 0/默认值如实承载。
  - `crates/war3/src/world_runtime/hero.rs`：新增 `HeroState::from_setup(&HeroSetupProfile)`，按 `Setup` 语义设置 `abil_flags |= 0x80`、`skill_points = min(1, sum(max_lv))`、主属性/三围/成长/5 槽/`mana0`/`food_used`。
  - `crates/war3/src/script_runtime/tick_exec.rs`、`tick_exec/state.rs`、`hero_natives.rs`：`TickExecCore` 增 `hero_setup_table: Option<HeroSetupTable>`（缺省 None 回退 `HeroState::default()`）；`create_unit_world` 英雄创建站按 `unit_id` 取档走 `from_setup`；提供 `install_hero_setup_table`／`hero_setup_table` 读写面。
  - `crates/war3/src/world_entry.rs`、`world_entry/script.rs`：`WorldEntryChain` 增 `hero_setup_table_supply` 与 `install_hero_setup_table`／`hero_setup_table`，车道在场即绑定、未在场链级暂存、`install_script_lane` 重装自动绑定（与 `unit_stock_defaults_supply` 同形）。
  - `crates/war3/src/bin/game_client/world_build.rs`：在 `cmd_prices::install_costs` 之后（单位对象库、能力对象库、串表均在场）从生效库构建并安装英雄初始状态表，输出 `HERO-SETUP rows=N (E-0308 Q1/Q5 object-data hero init)`／缺库 `HERO-SETUP absent`。
  - 新增 `crates/war3/tests/dota_hero_setup_e0308.rs`（2 测）：
    - `hero_setup_table_covers_effective_hero_rows_and_fields`：表行集合＝生效 `UnitBalance` 所有 `A..Z` 英雄行（≥89）；逐行对拍 `upra/ustr/uagi/uint/ustp/uagp/uinp`、`uhab` 拆槽与 `alev/arlv/alsk` 真档值，并断言有技能槽行。
    - `purchased_hero_state_and_hud_projection_carry_object_data`：真实 DotA 车道装表后，以 `summary_sellunits()[0]` 售表首项执行购买；断言英雄状态主属性/三围/成长/5 槽/技能点/`0x80`/`mana0`/`food_used` 与原始对象&能力数据一致；选中英雄后世界态 `selected_unit_attrs` 投影 `level=1` 与三围/主属性一致。
- 边界：不修改通用命令卡实现与 HUD 皮肤/肖像；未硬编码英雄列表、购买结果、金币或出生位置；`max_life` 不冒充完整最大生命（见缺口）。

## 已通过流程

1. `cargo test -p war3 --test dota_hero_setup_e0308 -- --nocapture` → 2 passed / 0 failed。
2. 同域回归（真实语料）：
   - `cargo test -p war3 --test battle_hero_e0308 -- --nocapture` → 14 passed / 0 failed。
   - `cargo test -p war3 --test dota_sale_entry_e0256 -- --nocapture` → 8 passed / 0 failed。
   - `cargo test -p war3 --test dota_sale_hero_hud -- --nocapture` → 1 passed / 0 failed。
3. 触及面编译：`cargo check -p war3 --lib --bin game_client` → Finished（仅既有 warning）。
4. 格式：新件 `setup.rs`、`dota_hero_setup_e0308.rs` 经 `rustfmt --edition 2021 --check` 通过；本刀新增 `hero_natives.rs` 两方法格式按 rustfmt 输出；未改他窗既有格式残留。

## 未通过/未覆盖（既有红与证据缺口）

- `cargo test -p war3 --test dota_buy_hero_e0328 dota_sold_hero_keeps_buyer_and_gets_tech_cap_zero -- --nocapture` 红（既有，非本刀引入）：失败点 `dota_buy_hero_e0328.rs:265`「window-1 世界态选集为空」，临时观测显示开火前 `world_state().selection` 已含 `EntityId(2147483857)`＝脚本句柄 `0x80000011`（单位类型 `n01F`）；本刀不改选择域，该断言与近期他窗「创建链可选旗供给」后脚本可选项出现不一致，留归归属窗处理。
- `max_life` 仍为默认占位：`ReviveHero` 需要 `CUnit vt+0x130` 的完整最大生命（含 Str 加成），其初始化链未取证；`uhpm` 只是基础值，不冒充。
- `derived_cache`、`level_0based`、`xp` 保持构造器初值；`Setup` 安装器 `0x6f50b930` 体级执行序未逐指令转录；创建站调用衍生刷新 `0x6f50cfa0` 的证据未取。
- 称谓索引/后缀 `proper_name_idx/suffix` 分配器 `0x6f26c800` 未展开（U-H1）。
- 生成站只装配 `HeroState`，不创建运行期能力实例（`hero_learned_abilities`/`spell_abilities`/命令卡技能格需后续学习或挂接链产生）。
- 技能定义缺行/缺格按 0 承载，不套 `GetMaxLevel` 的无效回退 1（避免产品层补充引擎未证行为）。
- 开局库存/库存预检门、补货计时器循环与展示刷新、购买后区域进入/选中/相机登记、重复点击去重等沿既有记录缺口未在本刀实现。
- 未运行全量测试/构建（多窗口令），未打包、未推送、未创建 worktree。

## 追加：悬停英雄 tooltip 内容修复 20261222

- 问题（用户报「hover英雄的弹窗内容显示不对」）：真档地图 `Units\CampaignUnitStrings.txt` 的 `[Hmbr]` 行 `UberTip="...Movement speed of 295."," adept at offensive combat and disrupting enemy troops. Can learn Storm Bolt"," Thunder Clap"," Bash and Avatar. |n|n|cffffcc00Attacks land units.|r"` 是一键多值（引号感知逗号拆分后 4 个值）。旧 `cmd_tooltip` 只剥最外层引号，把后面 Mountain King 残段拼入 Zeus 描述，悬停 Hmbr 时行3显示错误内容；其余 11 英雄未见残段（逐条临时打印核验后已撤）。
- 证据（在库）：E-0055 / E-0095 / E-0227 记录引擎 Profile 值切分 `FUN_6f18bde0`：逗号切分＋双引号感知（引号内逗号不拆、剥引号）、一键多值保序；与 `crates/war3/src/profile.rs`、`objability::split_profile_elements` 实现一致。展示域取首值符合该多值形态。
- 修复（`crates/war3/src/bin/game_client/cmd_tooltip.rs`）：新增 `first_profile_element`（复用 `war3::objability::split_profile_elements` 取首值）；单位 `Name`/`Tip`/`Ubertip`/`Description` 与 `Hotkey` 清洗改走首值（`clean_profile_value` 或 `first_profile_element` 后再 `clean`）；`Requires*` 条件仍保持原 `clean` 不清首值（既有条件拼接契约不变）；能力 tooltip 的逐级取级 0 路径改用同一 helper，语义不变。
- 回归：
  - `cmd_tooltip::tests::multi_value_profile_tooltip_uses_first_element`（新增，合成 Profile 逗号多值，验证首值保留引号内逗号且不混入残段；热键多值取首）。
  - `dota_cmdbar_interact_r650.rs::real_dota_prices_and_tooltip_texts_r650`（追加）：从真实地图包读出原行断言含 `"Movement speed of 295.\",\" adept at offensive combat and disrupting enemy troops."` 残段；断言解析后 `hmbr.ubertip` 以 `Movement speed of 295.` 结尾且不含 `adept at offensive combat`/`Thunder Clap`/`Bash and Avatar`/`Attacks land units`。
- 通过流程：
  - `cargo test -p war3 --bin game_client cmd_tooltip::tests` → 5 passed。
  - `cargo test -p war3 --test dota_cmdbar_interact_r650` → 11 passed。
  - `cargo test -p war3 --test dota_cmdbar_cards_r655` → 10 passed。
  - `cargo test -p war3 --test dota_hero_setup_e0308` → 2 passed。
  - `cargo test -p war3 --test dota_sale_hero_hud` → 1 passed。
  - `cargo test -p war3 --test dota_sale_entry_e0256` → 8 passed。
  - `cargo check -p war3 --lib --bin game_client` → Finished（仅既有 warning）。
  - `rustfmt --edition 2021 --check` 触及两文件（隔离子模块检查）通过；未动 `cmd_prices.rs` 既有格式残留。
- 未运行全量（多窗口令）。

## 验证命令（本机）

```bash
export PATH="/d/c-migrated/cargo/bin:$PATH"
export WAR3_REQUIRE_DOTA_CORPUS=1 CARGO_PROFILE_TEST_DEBUG=0 \
  TEMP='D:\code\GameCode\war3rs\.local\tmp' TMP='D:\code\GameCode\war3rs\.local\tmp'
cargo test -p war3 --test dota_hero_setup_e0308 -- --nocapture
cargo test -p war3 --test battle_hero_e0308 -- --nocapture
cargo test -p war3 --test dota_sale_entry_e0256 -- --nocapture
cargo test -p war3 --test dota_sale_hero_hud -- --nocapture
cargo check -p war3 --lib --bin game_client
```

全量未跑（多窗口令）。
