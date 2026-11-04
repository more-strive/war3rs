# 第七十六刀：3.5 三围换算消费半边——桥侧 definition 同点换算 + misc 第三腿

## Context

串行链（Cast ✅ → buff ✅ → **三围换算** → 组局）的最后一节。数据半边已落（75 刀 6426758：MiscData 八键 + DotA 语料锁——StrHitPointBonus=19/IntManaBonus=13/AgiDefenseBase=-1.0/AgiDefenseBonus=0.14/AgiMoveBonus=0.0）。现在把三围 → 派生战斗数值在**出生路径**生效：英雄的 max_hp/max_mana/护甲/移速 = objdata 平衡表基值 + 三围×misc 加成。探针确认的最优形态：**桥侧换算**——`definition()` 的入参 `UnitData` 已含 hero_str/agi/int（38 刀 ustr 族）与 base 数值，加成在同一函数并入即世界与 VM 同源（`unit_initial_state` 同点），`UnitDefinition::hash()` 覆盖全字段 → **w3sim 零改**；长泵 e2e（d7c6b5d）是双跑自洽断言、无数值固定值，不受数值变化影响。

## 四件

### 1. wire（`w3jassvm/src/interp/sim.rs` + lib re-export）

- `AttributeBonusesWire { str_hit_point, int_mana, agi_defense_base, agi_defense_bonus, agi_move }`（f32×5，Copy）——五键；regen/攻速两键数据已在 MiscData 但**消费挂对应管线未接**（回蓝/攻速管线均未接，余量记档）。
- `SimBackend::set_attribute_bonuses(AttributeBonusesWire)` 默认空转（ADR-0004 缺席链路不破坏）。`Default` = 原版缺省假设档 `{25.0, 15.0, 0.0, 0.3, 0.0}`（引擎底表 Units\Misc.txt 本机 MPQ 缺席——**假设档记档**，社区口径「每敏捷 0.3 护甲」；DotA 覆盖层实测值优先）。

### 2. 桥换算（`w3bridge/src/definition.rs` + `backend.rs`）

- `definition(type_id, data, bonuses)`：`is_hero` 门控下——
  - `max_hp += round(str × str_hit_point)`（StrHitPointBonus）
  - `max_mana += round(int × int_mana)`（IntManaBonus）
  - `armor += agi_defense_base + agi × agi_defense_bonus`（AgiDefenseBase + AgiDefenseBonus）
  - `speed += agi × agi_move`（AgiMoveBonus；DotA=0 即关）
  - 取整口径假设档记档（round）
- `WorldBackend` 加 `attr_bonuses: AttributeBonusesWire` 字段（默认缺省）+ trait 方法实现写入；`spawn_unit` 与 `unit_initial_state` **同点**用加成后值（VM `GetUnitState(MAX_LIFE/MAX_MANA)` 与世界一致；世界 `hp = base.max_hp` 自然取加成后值）。

### 3. 宿主第三腿（`w3bridge/src/game.rs apply_misc`）

- 现有两腿（hero_xp_needed/hero_xp_range）旁加第三条：五键 `unwrap_or(缺省)` 组 `AttributeBonusesWire` → `with_sim_backend` 注入。config/main 前调（同 apply_misc 契约）。

### 4. 测试

- **w3bridge backend/tests.rs**：Hamg 语料口径单测——`UnitData{hero_str:14, hero_agi:17, hero_int:19, max_life:X, max_mana:Y, armor:Z}` + DotA bonuses → `max_hp==X+266`（14×19）、`max_mana==Y+247`（19×13）、`armor==Z+1.38`（-1.0+17×0.14）；非英雄（is_hero=false）零加成。
- **game/tests.rs e2e**：`apply_misc`（合成 MiscData 带 DotA 五键）→ 造英雄 → 世界 hp/armor/移速断言 + `game.vm()` 的 GetUnitState(MAX_LIFE) 同值断言（双侧一致）。
- **回归**：`cargo test -p w3bridge -p w3jassvm` + build w3cli；dota 12 测试预期仍绿（兵线断言为不等式护栏，长泵双跑自洽断无数值固定）；coverage 数字不动。

## 记档

- **假设档**：原版缺省五键（底表缺席，待他机语料）；三围加成取整 = round。
- **余量**：升级成长跟随（VM 三围成长后世界/VM max_life 不跟随——需世界→VM 派生同步链，另刀）；StrRegenBonus/IntRegenBonus/AgiAttackSpeedBonus 消费挂回蓝/攻速管线（均未接）；旧录像检查点失效（数值变，先例多次）。
- 世界数值变化 → d7c6b5d 长泵 e2e 的双跑哈希值本身会变，但断言是自洽比较，预期绿。

## 文件面（w3sim 零改）

`w3jassvm/src/{interp/sim.rs, lib.rs}`、`w3bridge/src/{definition.rs, backend.rs, game.rs, backend/tests.rs, game/tests.rs}`、docs 双板。

## 验证与提交

- 分仓：`cargo test -p w3bridge -p w3jassvm` + `cargo build -p w3cli`；fmt/clippy 两 crate。
- 认领行（当前占用表空，含 3d9509a 勘误后的 74/75 双号背景）→ 原子核号（现 HEAD 3d9509a，下一空号 **76**）→ pathspec 提交 → 双板回写（ROADMAP 波次③行标消费半边闭、3.5 余量更新）。