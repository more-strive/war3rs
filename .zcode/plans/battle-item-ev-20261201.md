# I1 窗任务记录：对局线物品与库存系统（E-0309）纯静态全链取证

- **窗口**：I1（纯取证，对局线新域开辟——物品与库存系统；台账预计 R45）
- **开工日期**：2026-12-01
- **开工基**：`998d0f81`（`HEAD == origin/main`，工作树 clean）
- **目标二进制**：`testdata/WarcraftIIIFrozenThrone/Game.dll`（sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`）
- **红线**：零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach；读 asm 得到的公式一律过 `uc_emu32.py` 真字节对拍。

## 目标

打通 `docs/matrix.md` §3.3 空白面「物品与库存系统（Item & Inventory）」并承接 E-0308 未决 U-H5 中物品对英雄三围绿字加成（`vt+0x2d4`）的写入面，回答 Q1–Q5，交付新登证据 `docs/evidence/e0309.md`、零桥探针与摘要（双跑同哈希）及首批可落码契约 I1–I6：

- **Q1**：`CItem` 对象布局与创建/销毁链 + `Units\ItemData.slk`（覆盖序）逐列对账
- **Q2**：`CAbilityInventory`（`'AInv'`, `[CUnit+0x1f8]`）6 格槽、增删查、神符分流、事件码与真字节对拍
- **Q3**：物品使用、充能消耗、`perishable`、`cooldownID`、`abilList` 与 `GetManipulatedItem`
- **Q4**：物品被动属性加成能力（`'AIa1'`/`'AIs1'`/`'AIx1'`/`'AIm1'` 等）对 `CAbility vt+0x2d4` 的写入面（闭合 E-0308 U-H5 物品侧）
- **Q5**：商店库存（`AddItemToStock`/`AddItemToAllStock`）与物品池（`CreateItemPool`/`ChooseRandomItem`/`Ex`）概览闭合

## 证据 ID 与查库复用

- **新登**：`E-0309`（`docs/evidence/e0309.md`，全库核号零占用）
- **引用既有证据（不重复取证）**：
  - `E-0002`：RTTI 名表（`CItem`/`CAbilityInventory`/`CItemPool`/`CItemDB`/`CItemCustomData`/`CAgentPtr<CItem>`）
  - `E-0130`：MPQ 覆盖序清单（`Units\ItemData.slk` 在 `War3Patch.mpq` 胜出，130848B）
  - `E-0229`：`CItemDB` (`0x6f6bfae0`) 装载 `Units\ItemData`+键 `itemID`；`CItemCustomData` getter `0x6f68ec00`
  - `E-0250` 增补八：`CItem::vt[+0x16c]` (`0x6f63d170`) 碰撞半径 1.0、占格 `0x18`；`FUN_6f635de0` 放置体（`CWidget vt+0xd8`）
  - `E-0253` §3：`UnitAddItemById(0x6f1fa700)` 概览（沿留 CItem 域 ⑱）
  - `E-0257` 增补六 D 面：`0x6f63a8d0`='item'、`0x6f53b6f0`='AInv'、`FindAbility(0x6f46f440)` 快表 `'AInv'→[CUnit+0x1f8]`、`FUN_6f52b590` 容器含 item 检查（`[+0x6c]` 容量、`FUN_6f53bbf0(idx)`）
  - `E-0308` Q3：`Unit_CollectHeroBonuses(0x6f46f570)` 遍历单位 `CAbility` 调 `vt+0x2d4` 汇总绿字三围（未决 U-H5）

## 资源 / REA 依赖

- 零 REA job；纯本地 `Game.dll` 零桥 capstone + `uc_emu32.py` 真字节执行台 + 本地四档 MPQ（`War3Patch.mpq`/`War3x.mpq`/`war3.mpq`）解析 `Units\ItemData.slk` / `Units\ItemFunc.txt` / `Units\ItemAbilityFunc.txt`。

## 进行中记录

- 进行中：Q1–Q5 入口反汇编与内层函数追踪。

## 未决项

- `U-I1`：主动物品施法完成回调中的 `charges--` 与 `perishable` 归零销毁站点。
- `U-I2`：`CAbilityAttributeBonus` 从 `AbilityData.slk` 装载 `Iagi/Iint/Istr` 到 `+0x8c/+0x90/+0x94` 的初始化体。
- `U-I3`：商店购买扣钱、购买距离门与补货计时器周期。
- `U-I4`：`PlaceRandomItem` 权重抽取与 RNG 对接。

## 实现范围

- 纯取证，零 `crates/` 行为码。
- 产出：`evidence/parsers/probe_e0309_item_static.py`、`evidence/parsers/probe_e0309_item_emu.py`、`evidence/summaries/e0309-item-static.txt`、`evidence/summaries/e0309-item-emu.txt`、`docs/evidence/e0309.md`，更新 `docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/matrix.md` §3.3、`.zcode/plans/battle-parity-ledger.md`（R45）。

## 验证结果

- 聚焦口径（纯取证窗，零行为码不跑全量）：
  - `python -I evidence/parsers/probe_e0309_item_static.py --write`：**50/50 PASS**，双跑同哈希 `fe93698c701d2b035f575a521b0f08d2a6a56f2b64e3d36d67b60009957a53d5`。
  - `python -I evidence/parsers/probe_e0309_item_emu.py --write`：**45/45 PASS**，双跑同哈希 `9d01cccffa588546765a118155c1fbe8c37335ce81e9449092664c08c8393826`。
  - `evidence_index_format`（直接运行已编译 `target/debug/deps/evidence_index_format-d9cc3636b9edcd12.exe`，避开他窗 M12 在途 `crates/war3/src/glue/seqreq.rs` 暂破编译）：**5/5 PASS**。
