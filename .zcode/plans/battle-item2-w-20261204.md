# battle-item2-w（2026-12-04）E-0309 增补五消费写码窗：物品族余 33 名 native 入桥

## 目标与范围

消费 E-0309 **增补五**（提交 `dbbf6c89`，battle 台账 R81）契约 I20–I24，将物品族剩余
33 名 `TableUnsupported` native 接入真实脚本/世界运行链，使全表 `TableUnsupported` 归零。

- 证据 ID：**E-0309**（`docs/evidence/e0309.md` 增补五 事实一～五＋契约 I20–I24；
  摘要 `evidence/summaries/e0309-item2-{static,emu}.txt`，静 47/47、真 136/136）。
- 目标身份（开工核对）：War3.exe `487622df…e0f2`、Game.dll `e04d1716…d0c3a`（均与
  EVIDENCE 基准一致，`testdata/WarcraftIIIFrozenThrone/` 实测）。
- 复用：E-0310 S8 订单三核（`world_runtime::spell::issue_core`）与订单变体
  (`order_variants`)；E-0309 I1–I19 既有物品/库存/商店模型；E-0257 六格库存扫描语义。
- 不新增 E-ID、不投 REA job、零 War3.exe 启动/attach；纯静态＋headless 验证。
- 本窗文件：`crates/war3/src/script_runtime/item_natives.rs`、
  `crates/war3/src/world_runtime/item/`（含新 `enumerate.rs`/`restock_timer.rs`）、
  `crates/war3/src/world_runtime/hero/tables.rs`（域表容器）、
  `crates/war3/tests/battle_item_e0309.rs` 及其子模块。
  `tick_exec.rs`/`tick_exec/*` 存在他窗（E-0328）未提交改动——**零触碰**；
  枚举/名称/激活能力表寄放 `DomainTables`。

## 33 名清单（ROSTER_SHA1 `d37dd807…8473`）

- I20（6）：`UnitAddItem` `0x6f1fa610`、`UnitAddItemToSlotById` `0x6f1fa7b0`、
  `UnitRemoveItem` `0x6f1fb170`、`UnitRemoveItemFromSlot` `0x6f1fb1b0`、
  `UnitHasItem` `0x6f1fad90`、`UnitItemInSlot` `0x6f1faf50`。
- I21（6）：`UnitDropItemPoint` `0x6f1fac20`、`UnitDropItemSlot` `0x6f1fac80`、
  `UnitDropItemTarget` `0x6f1facf0`、`UnitUseItem` `0x6f1fb430`、
  `UnitUseItemPoint` `0x6f1fb4a0`、`UnitUseItemTarget` `0x6f1fb510`。
- I22（15＋2）：`GetItemLevel` `0x6f1e2c00`、`GetItemName` `0x6f1e2c20`、
  `GetItemPlayer` `0x6f1e2c50`、`GetItemType` `0x6f1e2ca0`、`IsItemIdPawnable`
  `0x6f1e7be0`、`IsItemIdPowerup` `0x6f1e7bf0`、`IsItemIdSellable` `0x6f1e7c00`、
  `IsItemSellable` `0x6f1e7cb0`、`SetItemDropID` `0x6f1f5bb0`、
  `SetItemInvulnerable` `0x6f1f5c30`、`SetItemPawnable` `0x6f1f5c50`、
  `SetItemPlayer` `0x6f1f5c80`、`SetItemPosition` `0x6f1f5cb0`、
  `SetItemUserData` `0x6f1f5d70`、`SetItemVisible` `0x6f1f5d90`；
  事件取值：`GetOrderTargetItem` `0x6f1e38e0`、`GetSoldItem` `0x6f1e4ad0`。
- I23（3）：`EnumItemsInRect` `0x6f1e0230`、`GetEnumItem` `0x6f1e2170`、
  `GetFilterItem` `0x6f1e2490`。
- I24（1）：`RemoveItemFromStock` `0x6f1f2d40`。

## 证据契约与验收输入/预期（先于行为）

### I20 库存环

| 输入 | 预期 | 依据 |
|---|---|---|
| `UnitAddItem(u,i)`，i 原属活单位 p（外壳不比 p 与 u 异同，含 p＝u） | 先 `Unit_RemoveItem(p,i)`（发 DROP），再 `Unit_AddItem(u,i,1)`（发 PICKUP、入首空槽）；成功返 i 句柄（bool 真） | 事实一 1 |
| `UnitAddItem` 门败（死亡位/无库存/满库） | 返 false，零事件；原持有者不剥离 | 事实一 1＋`Unit_CanAddItem` 6/6 |
| `UnitAddItemToSlotById(u,id,slot)` | 先在单位位置造物；门败物品留地面返 false；成功置 `0x100`→`AddToSlot` 返 true | 事实一 1 |
| `UnitItemInSlot(u,-1)` / `(u,6)` | 无符号越界→0 | 事实一 2 |
| `AInv_AddToSlot(slot=-1)` | 有符号 `jl` 过门但无符号取槽空→怪癖写 `+0x64/+0x68`；产品按安全门拒绝并显式记边界 | 事实一 2（U-I20 注） |
| 非幻象 owner 入槽成功 | 发 PICKUP（`0x80231/0x80256`）；幻象（`[unit+0x5c]&0x40000000`）不发 | 事实一 2（U-I11 闭） |
| `CItem_Activate` 分词语料 `" ,-_\t"` 第 5 段 | 挂 4 槽、第 5 段告警截断 | 事实一 2 |
| powerup 激活失败（`vt+0x98!=0`） | 倒序卸载回滚、清持有者 `(-1,-1)`、不销毁 | 事实一 2 |
| `Unit_AddItemToSlot` 且库存 `DataC==0` | 即便 `[item+0x20]&0x800` 也回落 `AInv_AddToSlot` | 事实一 2 |

### I21 派发

统一 4 重门：`unit!=0 ∧ HasInventory ∧ item!=0 ∧ AInv_HasItem`；任一失败返 0。

| 输入 | 预期 | 依据 |
|---|---|---|
| `UnitDropItemPoint(u,x,y,i)`，点门 0/0xdc | 订单 `0xd0021`，Widget 构造（widget=item），提交→true | 事实二/e0310 S8 |
| `UnitDropItemSlot(u,slot,i)`，`0<=slot<inv_size` | 订单 `0xd0022+slot` 经 `IssueTgt_Core`（widget=item） | 事实二 |
| `UnitDropItemSlot` 越界（含负） | false、零下发 | 事实二 |
| `UnitDropItemTarget(u,w,i)`，目标门过 | 订单 `0xd0021` 目标形提交→true | 事实二 |
| `UnitDropItemTarget` 目标门败、点门 0/0xdc | 降级点形（target=0）提交→true；双败 false | 事实二 |
| `UnitUseItem(u,i)`，usable+主动能力 | `CItem_GetOrder` → slot+`0xd0028` → Imm 核（门 0/0xdc）；提交记入单位订单队列 | 事实二 |
| `UnitUseItem` 非 usable / 无主动能力 | 订单 `0xd0142` | 事实二 |
| `UnitUseItemTarget` widget==0 | false（额外门） | 事实二 |

### I22 读写与事件

| 输入 | 预期 |
|---|---|
| `GetItemLevel` 未知/nil | 0 |
| `GetItemType` 未知/nil | **7**（ITEM_TYPE_ANY） |
| `GetItemName` nil | 0（不 intern）；有类型无名称 | intern("Default string") |
| `GetItemPlayer` nil | 0；`player_74>=0` | `0x30000000+idx` |
| `IsItemIdPawnable/Powerup/Sellable` 未知 id | false |
| `IsItemSellable` | 读**类型级** `+0x50`（非实例 `+0x20`）；nil false |
| `SetItemDropID` | 写 `drop_id_cc` |
| `SetItemInvulnerable/Pawnable` | bit3/bit13 置清 |
| `SetItemPlayer(u,change)` | 写 `player_74`；nil 玩家静默 no-op（变色呈现臂不入模型） |
| `SetItemPosition` 被活持有 | 先 `Unit_RemoveItem`（发 DROP）再写位置 |
| `SetItemVisible` 被持有 | 静默 no-op；地面 show 写 bit0 |
| `GetOrderTargetItem` 键 `0x80228/0x8024d` + 活 item | 句柄；错键/非物品/已销毁 → 0 |
| `GetSoldItem` 键 `0x8030f/0x80315/0x80320/0x80326` | `ctx_event_item`；其余/空 → 0 |

### I23 枚举

| 输入 | 预期 |
|---|---|
| `EnumItemsInRect(rect=0,…)` | 静默、零计划 |
| rect 内 3 件，其中 1 件被持有 | 快照含 3；执行序跳过持有→filter 槽 0xe→（null filter 必过/非 null 返回假则跳）→枚举槽 0xd→action；每件弹栈复原 |
| 嵌套两层 | 内层执行后外层 filter/enum 值复原 |
| `GetEnumItem/GetFilterItem` 空栈 | 0 |

### I24 商店与计时器

| 输入 | 预期 |
|---|---|
| `RemoveItemFromStock(u,id)`，有 `'Asid'` | 全 12 槽首个同 id：清 id/cancel/清售罄位（值不动） |
| nil 店/无店 | 静默 |
| `stock_is_full(stock,max)`：`|soft_sub(stock,max)|<0.001` | 边界 `0x3a83126e→true`、`0x3a83126f→false` |
| `AgentTimer` arm 250.5s | chunks=2、tail=10.5、bit4 置、入队 120；duration=250.5 |
| arm 0.0s | chunks=0、清 bit4、入队 1e-4 |
| cancel | 节点非周期→`|=0x10000`；清节点；`flags&=~6` 保留 bit4 |
| remove remaining | `(rem>1? (rem-1)*120:0)+ₛ(expire−ₛnow)+ₛ(rem>0?tail:0)` |
| `Unit_EmitSellItem(shop,buyer,item)` | 先 `0x8030f` 后 `0x80320`，`GetSoldItem` 两键读回同 item |
| `SellItem_OtherEvents` `0xd0008/0xd000a`（vt+0x324 非空）/`0xd01a2` | 1；其余 0 |

## 未决项（证据缺口，登记不移交行为猜测）

- **U-I20**：`0x6f02f3f0→0x6f042110` 格网遍历顺序未证；产品按 `items` 表（BTreeMap 句柄序）
  枚举，过滤/跳过持有/压弹契约不受影响。
- **`0x6f053df0` 位型**：分块/余数函数的精确 f32 位结果未取证；模型用
  `(dur/120).trunc()`＋`dur % 120.0`，并保留 `split_chunks` 为单一接入点，后续可替换。
- **U-I6 沿留**：`AInv_UsePowerup` 即用效果体、`AInv_IsFull/CanPowerup/6528a0` 体仍注入；
  `DataC` 以 `AbilityInventory::data_c_50` 显式承载（缺省 0）。
- **U-I11 沿留**：物品事件 wrapper 填充体未逐；事件仅记录键对。
- **订单载荷**：`COrderTarget` 的 `obj` 槽（item 指针）在产品 `CtorArgs.obj_present` 布尔面
  不携句柄；`IssueImm_Core` 的 item 参数不入模型（U-S19 同谱系）。
- **U-I5**：`CItem_InitFromType` 未逐——`player_74` 缺省 `-1`（地面未持有），
  `drop_id_cc` 缺省 0，均为产品初值。
- **GetItemName**：`ItemData.slk` 无 `name` 列；名称由宿主注入 `DomainTables.item_names`，
  缺省 "Default string"（UI 缓存缺省串）。
- **'AAsp' 派生**：主动能力判定无类链数据；由宿主登记 `DomainTables.item_active_abilities`，
  未登记能力视作非主动（订单 `0xd0142`）。
- `SetItemPlayer` 的 `0x6f6a1230` 变色呈现臂不入模型。

## 实现范围与验证（收尾填写）

- 实现：`item_natives.rs` 33 臂；`world_runtime/item/{inventory,enumerate,restock_timer,shop}.rs`；
  `hero/tables.rs` 域表三字段；测试子模块 `battle_item_e0309/remain.rs`。
- 验证：`cargo check -p war3 --tests`（EXIT=0，仅既有告警）＋窗口套件与物品库单测
  （见「收尾实测」），日志 `.local/battle-item2-w-20261204/`；全工作区 `./war3rs.ps1 test`
  外部终止经过见文末。

### 33 名逐项桥接结果与关联测试

33 名全部有实臂；验收测试＝`remain.rs`（真实 native 分派）与 `enumerate.rs`/`restock_timer.rs`
模块内单测（`cargo test --workspace` 连跑）。

| 名 | 桥接体（`item_natives.rs`） | 验收面测试（`remain.rs`） |
|---|---|---|
| **I20** | | |
| `UnitAddItem` | `unit_add_item_native`（门→剥离原活持有者→`unit_add_item`） | `i20_cross_unit_transfer_…` |
| `UnitAddItemToSlotById` | `unit_add_item_to_slot_by_id` | `i20_slot_natives_…` |
| `UnitRemoveItem` | `unit_remove_item_native` | `i20_slot_natives_…` |
| `UnitRemoveItemFromSlot` | `unit_remove_item_from_slot_native` | `i20_slot_natives_…` |
| `UnitHasItem` | `unit_has_item_native` | `i20_cross_unit_transfer_…` |
| `UnitItemInSlot` | `unit_item_in_slot_native` | `i20_slot_natives_…` |
| **I21** | | |
| `UnitDropItemPoint` | `item_dispatch_gate`＋`issue_pt_core`（widget=item） | `i21_drop_and_use_dispatch_orders` |
| `UnitDropItemSlot` | 同上，单号 `0xd0022+slot`（顺序门拒越界槽） | 同上 |
| `UnitDropItemTarget` | `item_dispatch_gate`＋`issue_tgt_core`，目标门败降级点形 | 同上 |
| `UnitUseItem` | `item_get_order`→立即核（`0xd0142` 缺省） | 同上 |
| `UnitUseItemPoint` | `item_get_order`→`issue_pt_core`（F==0 已下发返 false） | 同上（含注册 F=2 后返 1） |
| `UnitUseItemTarget` | `item_get_order`→`issue_tgt_core` | 同上 |
| **I22** | | |
| `GetItemLevel` | `item_db[+0x38]`；nil/查无→0 | `i22_item_property_read_write` |
| `GetItemName` | 宿主注入名→intern；nil→0 | 同上 |
| `GetItemPlayer` | `player_74`→`0x30000000+idx`；缺省 -1→0 | 同上 |
| `GetItemType` | `item_db[+0x3c]`；查无→7 | 同上 |
| `IsItemIdPawnable`/`Powerup`/`Sellable` | `item_db[+0x54/+0x4c/+0x50]` | 同上 |
| `IsItemSellable` | **类型级** `+0x50`（非实例位） | 同上 |
| `SetItemDropID` | 直写 `drop_id_cc` | 同上 |
| `SetItemInvulnerable`/`Pawnable` | bit3/bit13 置清 | 同上 |
| `SetItemPlayer` | 玩家句柄→槽→写 `player_74`；nil 静默 | 同上 |
| `SetItemPosition` | 活持有者先剥离（发 DROP）再落点 | `i20_slot_natives_…` |
| `SetItemUserData` | 直写 `user_data_80` | `i22_item_property_read_write` |
| `SetItemVisible` | 持有中 no-op；地面翻转 bit0 | 同上 |
| `GetOrderTargetItem` | 双键 `0x80228/0x8024d`＋活物品解引用 | `i22_event_getters_…` |
| `GetSoldItem` | 四键跳表（玩家级读 target_widget／单位级读 ordered_unit） | `i22_event_getters_…`＋`i24_remove_item_from_stock_native` |
| **I23** | | |
| `EnumItemsInRect` | 地面快照计划（跳过持有/矩形外，含端点） | `i23_enum_items_in_rect_…` |
| `GetEnumItem`/`GetFilterItem` | 槽 0xd/0xe 栈顶（空栈→0） | 同上（含嵌套恢复） |
| **I24** | | |
| `RemoveItemFromStock` | `shop_remove_item_from_stock_native`（全槽自 0 取首个同 id） | `i24_remove_item_from_stock_native` |

模型侧新增模块伴随单测：`enumerate.rs`（4 测试：快照/嵌套/弹栈）与 `restock_timer.rs`
（5 测试：`split_chunks` 对 `0x6f053df0` 契约、arm 短/长、cancel 位、rearm）。

### 证据缺口约束的分支（移交取证窗）

- **U-I20**：格网遍历顺序未证——产品按物品句柄表序（BTreeMap）枚举；过滤/跳过持有/弹栈
  语义不受影响。
- **`0x6f053df0` 位型**：`split_chunks` 用 `(dur/120).trunc()`＋`dur % 120.0` 承载，
  单一接入点已留，替换不改调用面。
- **U-I6**：native 桥 `CanAddProbes.powerup_vt98_error` 固定 false；激活失败回滚分支经
  `unit_add_item` 原语级注入验证（同一函数体，仅探针位不同）。
- **U-I11**：物品事件 wrapper 填充体未逐——产品只记录键对；`'AAsp'` 主动能力判定由宿主
  登记 `DomainTables.item_active_abilities` 承载。
- **U-I5**：`CItem_InitFromType` 未逐——`player_74=-1`/`drop_id_cc=0` 为产品初值。
- **订单载荷**：`COrderTarget.obj`（item 指针）不在产品 `CtorArgs` 句中携句柄（U-S19 同谱系）。
- **GetItemName**：`ItemData.slk` 无 `name` 列——名称走宿主注入，缺省 `"Default string"`。

## 收尾实测（2026-12-04）

- HEAD 核对：开工证据提交 `dbbf6c89`；提交基点 `577570de`（REMAIN7-W 落库后），提交
  `02e19595`（11 文件）。本窗按 `window_stage.py` 圈定文件提交，零卷入他窗改动。
- 证据身份：War3.exe `487622df…e0f2`、Game.dll `e04d1716…d0c3a`（与 EVIDENCE 基准一致）；
  证据静态 47/47（sha256 `3bb9d153…6c84`）、emu 136/136（sha256 `6d36f74c…c7a3`）。
- `cargo test -p war3 --test battle_item_e0309` → **39 passed; 0 failed**（EXIT=0；含
  remain 8 例＋既有 integration/v5 用例；日志 `.local/battle-item2-w-20261204/targeted-test.log`）。
  首跑 1 例旧断言红灯：`integration::hero_pickup_drop_aiab_refreshes_attrs_and_derived`
  仍按「非 powerup 入槽不发 PICKUP（U-I11 未取）」旧状态断言；E-0309 增补五 事实一/二
  已证非幻象入槽发 PICKUP（键 `0x80231/0x80256`）——按证据改为断言 PICKUP→DROP
  两事件序后转绿（非放宽：事件值逐项命中证据）。
- `cargo test -p war3 --lib world_runtime::item` → **58 passed; 0 failed**（EXIT=0；
  含 `enumerate`／`restock_timer` 模块单测；日志 `lib-item-tests.log`）。
- `./war3rs.ps1 test`（全工作区）：两次执行均在编译完成后被外部终止（EXIT=127，
  日志无任何失败项、无 `Running` 行；`test.log` 留档）。经用户指示「只确认当前窗口的
  可以进行提交」后改用上两条窗口范围验收；`./war3rs.ps1 build` 同因未执行。
- 结论：33 名全部实臂；窗口套件 39/39、物品库单测 58/58 全绿；证据缺口（U-I5/I6/I11/I20、
  `0x6f053df0` 位型、订单载荷 `obj` 槽、`'AAsp'` 类链）登记移交取证窗。

## 接管收尾补记（2026-12-04，ZCode 接管窗）

用户令「把 workbuddy 和 qoder 的都开发完进行提交」。Qoder 会话按用户「只确认当前窗口的可以进行提交」以窗口范围验收提交 `02e19595` 后收口；以下由接管窗补齐（台账 R95）：

- **证据对位修正**：`UnitAddItem` 外壳原实现带 `prev != unit`（原持有者≠目标单位才剥离），本记录上方契约表亦曾误写为「p≠u」——E-0309 增补五 事实一 1 的外壳是 `ref != 0 && IsLiveAgile(ref)` 即调 `Unit_RemoveItem`，**不比较目标单位**。已去掉该条件：同持有者对已在包内的物品再调 `UnitAddItem`＝先卸（DROP）后入首空槽（PICKUP）；原实现会往第二个槽重复写同一物品、满包时误拒。新增验收 `remain::i20_same_holder_readd_strips_first_then_restores`（首空槽落位、原槽清空、满包仍成功、事件序逐项）。
- **格式**：rustfmt 清掉本刀引入的 54 处格式差异（`item_natives.rs` 8、`inventory.rs` 8、`remain.rs` 33、`enumerate.rs` 2、`restock_timer.rs` 2、`integration.rs` 1）——只动行布局与尾逗号。
- **共享审计**（REMAIN7-W 任务书约定「按两边实际合入后的审计结果报告全表数字」）：`native_coverage_audit_e0211.rs` 新增 `whole_table_zero_unsupported_and_item_e0309_remain33_armed`（全表零 `TableUnsupported`＋物品族 63/63＋增补五 33 名逐名在册；不锁全表 ArmedOk/ArmedReject 分配）。合并后实测：E-0211 注册表全表 **1291 名＝ArmedOk 1157／ArmedReject 134／TableUnsupported 0**（common.j 声明面 1160 名＝1108／52／0）。
- **文档**：`docs/evidence/e0309.md` 消费注记三、`docs/EVIDENCE.md` E-0309 行、`docs/TRACKS.md` TR-BATTLE 己句两处、`.zcode/plans/battle-parity-ledger.md` R95 节。
- **验证（隔离树 `.local/takeover-20261204/isoA`，独立 target；落库父提交 `0009c235`＋本补记）**：`battle_item_e0309` 40/40；`--lib world_runtime::item` 58/58；`native_coverage_audit_e0211` 15/15；`evidence_index_format` 5/5；`melee_closure_audit_e0269` 1/1；`cargo check -p war3 --all-targets` 退出码 0；触及文件 rustfmt `--check` 零差异。全量 `./war3rs.ps1 test`／`build` 按用户令（窗口范围验收、多窗在途）未跑，归收班/验收级。日志 `.local/takeover-20261204/{audit-final,focused-C,focused-D,focused-E}.log`。
- **新增未决**：`restock_timer::split_chunks` 现用 IEEE `(dur/120).trunc()`＋`dur % 120.0`——E-0330 增补三（R93）已给出位级模型（软 fmod 尾差 12 ulp、整倍数多排 `1e-4f` 微段），接入点已留，替换归后续刀。
- **补记提交**：`f5a03a80`（基点 `0009c235`，12 文件；提交字节与隔离树验证字节逐一相同）。

