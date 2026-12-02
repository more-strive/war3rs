# I2-W 写码窗任务记录：对局线物品与库存域 E-0309 契约 I1–I6＋增补一消费（2026-12-02）

- **窗口身份**：I2-W（纯消费写码窗；零 REA job、零 War3.exe 启动/attach）
- **开工基线**：`git fetch` 后 `HEAD == origin/main == 6932967a5f0d41ec5d53d17bf1d142b6a5098303`（工作树开工瞬间干净）。任务书所记基线 `6ce6e3d4` 已被菜单 M13 `6932967a`、W15 `c10e6729` 两次提交前移（两窗均已落库，不再在途）；隔离树按公共段「最新 main」口径取 `6932967a`。
- **目标二进制**：`testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`、`War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（均与 E-0001 登记吻合）
- **消费证据 ID**：E-0309（`docs/evidence/e0309.md` Q1–Q5、首批契约 I1–I6、增补一 U-I1/U-I2/U-I4；U-I3 商店扣金/距离/补货沿留不猜）。查库命中引用（不重证）：E-0253 §3（`UnitAddItemById@0x6f1fa700` native 体）、E-0257 增补六（`FUN_6f52b590` 容器包含、`FindAbility` 快表槽 `[CUnit+0x1f8]`='AInv'）、E-0263（fire 核 `FUN_6f245080`、带发射 wrapper 族、common.j 常量表 `ev-p2-deathsource_commonj.txt`：48/49/50 与 85/86/87）、E-0269（RNG 单例、软浮点族）、E-0308 Q3（`[+0x94]` 等三槽=base_plus_bonuses、`Unit_CollectHeroBonuses` 扣回）、E-0310 Q1（vt+0x268=能力可用谓词族）、E-0229（SLK 解析器 `slk.rs`）。
- **资源/摘要依赖**：
  - `evidence/summaries/e0309-item-emu.txt`（62/62 PASS；sha256 `1505d86906de720e5cf11c91cabae015ed3d2949199f19dcbda8c3ee26d2d051`——测试内钉值）
  - `evidence/parsers/probe_e0309_item_emu.py`（向量输入表所在；sha256 `e6c8360346f1f79004dd18038ae5e0e366213c529cd4fec091bbe5a477e6291b`——测试内钉值；本窗只读运行一次确认 62/62，未带 `--write`）
  - `evidence/summaries/e0309-item-static.txt`（65/65 PASS；sha256 `486d349eefdc52f35b68592afea83adfd5cca14b88498507304700b9a99d7413`——真档 `Units\ItemData.slk` 钉值来源）
  - `testdata/WarcraftIIIFrozenThrone/{War3Patch,War3xLocal,War3x,war3}.mpq`（覆盖序 `War3Patch > War3xLocal > War3x > war3`，E-0130）

## 撞面与错峰（多窗实况）

- 开工数分钟后工作树出现他窗在途：Q2-W（E-0311 消费窗，07:35 认领；文件面含 `tick_exec.rs`/`script_runtime.rs`/`world_runtime.rs` 注册增量与 `native_coverage_audit_e0211.rs`）与 T1 取证窗（E-0314，零 `crates/` 行为码）。任务书前置条件「不可与 Q2-W 同时开」的撞面面已触发。
- 本窗处置：**纯新文件先行**（`world_runtime/item*.rs`、`hero/attrs.rs`、`hero_natives.rs`、`script_runtime/item_natives.rs`、新测试——与 Q2-W 零交集）；三个共享文件（`world_runtime.rs`/`script_runtime.rs`/`tick_exec.rs`）的增量**排到最后一次性错峰叠加**，提交前重取 HEAD 重放、只提交本窗增量；`native_coverage_audit_e0211.rs` 不动（该审计按其档头不锁具体支持数，H2-W 亦未改；物品族有臂断言放本窗新套件，避免与 Q2-W 撞同一文件）。
- 文件面较任务书的必要增补：`script_runtime/hero_natives.rs`（`GetHeroStr/Agi/Int`、`SetHeroStr/Agi/Int`、`CachePlayerHeroData` 九处由 `HeroAttrBonuses::default()` 改接真实绿字收集——「直连绿字加成收集接口」的必要面，Q2-W 不触及）；`tests/melee_e0278.rs`（其 `structured_rejections_carry_evidence` 断言 `UnitAddItemById` 空参必须结构化拒——该 native 本刀经 E-0253 体＋E-0309 核解锁，空参按 E-0253「unit 解析→null→0」返回 null 句柄，旧锚按证据更新并注明）。任务书所称 `script_runtime/mod.rs` 实为单文件模块 `script_runtime.rs`。

## 实现范围（只认 E-0309 I1–I6 与增补一）

1. `crates/war3/src/world_runtime/item.rs`：模块档＋`CItem` 数据模型（`+0x20` 10 标志位、`+0x30/+0x80/+0x84/+0x8c..90/+0x98/+0x9c` 字段）、`SetItemCharges` 夹紧＋`0x1000` 哨兵、`CItem_ConsumeCharge` 四态、6 枚物品事件码与三发射体键对、`GetManipulatedItem` 跳表两路。
2. `item/slk.rs`（I1）：`CItemClass` 串→枚举 0..7、`Units\ItemData.slk` 行模型与四档覆盖序加载。
3. `item/inventory.rs`（I2/I3/I4）：`AbilityInventory`（'AInv' 6 格槽）、`Unit_HasInventory` 5 态、`AInv_GetSize`、`Unit_CanAddItem` 6 路错误码、`Unit_AddItem`（入槽 vs powerup 分流）、`Unit_RemoveItem`、`CItem_Activate`/`CItem_Detach`（abilList 4 槽/倒序卸载）、`CItem_GetOrder` usable 门、`UnitDropItemPoint/Slot` 派发命令。
4. `item/bonus.rs`（I5＋U-I2）：`vt+0x2d4` 写入槽（`CAbilityAttributeBonus` 'AIab'／`CAbilityAttributeModSkill` 'Aamk'／Defense／MoveSpeed／AttackSpeed 五实现＋基类空桩）、`'AIab'` `DataA1/B1/C1` 装载、`Unit_CollectHeroBonuses` 汇总。
5. `item/pool.rs`（I6＋U-I4）：`CItemPool` 权重表（新增/同键覆写/`RemoveItemType` 保序左移）、`PlaceRandomItem` 抽取核（严格 `acc > r`、兜底槽 0）。
6. `world_runtime/hero/attrs.rs`：绿字加成收集接口与物品属性装注入（`[+0x94]/[+0xa8]/AGILE[+0x7c]` 三槽）＋8 项衍生缓存刷新。
7. `crates/war3/src/script_runtime/item_natives.rs`＋`tick_exec.rs` 最小增量：物品/库存/物品池容器、物品事件发射与 `GetManipulatedItem` 现场、证据闭合 native 入桥。
8. 验收测试：`crates/war3/tests/battle_item_e0309.rs`（机械解析 emu 摘要与探针向量表 62 断言全量对拍＋static 摘要真档 `ItemData.slk`＋英雄拾取/丢弃 'AIab' 联调＋JASS 桥 e2e）。

## 未决项（证据空洞，不猜测填补；编号顺延 E-0309 既有 U-I1..U-I4——全文见 `docs/evidence/e0309.md` 消费注记一）

- `U-I3`（沿留）：商店购买扣金／距离门／补货计时器——本域零落码。
- `U-I5`：`CItem_InitFromType@0x6f63b4e0` 的 `ItemData` 行→实例装载规则未逐——`ItemState::new` 不装载标志位；桥上只取 `abilList` 列。
- `U-I6`：`Unit_AddItem@0x6f64be90` 内层 `Unit_CanAddItem` 实参与 `flag` 形参语义；`AInv_IsFull@0x6f540cc0`／`AInv_CanPowerup@0x6f5272e0`／`FUN_6f6528a0` 三谓词体；`AInv_UsePowerup@0x6f54e550` 即用效果体——三谓词显式注入，桥路径以首空槽搜索兜底满库拒。
- `U-I7`：`FUN_6f639ed0` 冷却组键读取体与 `AInv+0xc0/+0xbc` 分组同步（Q3 沿留）。
- `U-I8`：`0x6f8806a0`（`PlaceRandomItem` 阈值 r 生成体）未取证——抽取核落码、r 显式给定，native 桥显式拒。
- `U-I9`：`ChooseRandomItem/Ex` 过滤核 `0x6f639b20`（含随机过滤字段读取体 `0x6f639420/0x6f639480`）未逐。
- `U-I10`：`'Aamk'`（`CAbilityAttributeModSkill`）装载字段未证。
- `U-I11`：物品事件包装体族填充体（`FUN_6f24d0b0/24d3c0/24ce50`）内部、`GetManipulatedItem` 两路解析体（`0x6f248040`/`0x6f6678d0`）内部与跳表 default 臂；非 powerup 入槽路径的 PICKUP 发射站（`Unit_EmitPickup@0x6f65d5c0` callers）未取；`abilList` 分隔符按正文「逗号」（static check `sep_str_abillist`＝`" ,-_\t"`@`0x6F9B7C08` 的实参归属待核）。
- `U-I12`：物品挂载→绿字注入 `[+0x94]/[+0xa8]/AGILE[+0x7c]` 的调用站实参（`AHer_ModifyStr/Agi/Int` 的 `permanent` 取值）未证——桥路径只刷 8 项衍生缓存，不产最大生命/法力 targets。
- `U-I13`：`CreateItemPool@0x6f1de230`／`DestroyItemPool@0x6f1df680` 构造/析构体未取证——池由 Rust 面建立，native 不入桥。
- 显式边界：`UnitHasItem`／`UnitItemInSlot`／`UnitRemoveItem`／`UnitAddItem`／`UnitUseItem*`／`UnitDropItem*` 等 native **入口体**不在 E-0309 证据档（只登记其核函数）——不入桥；`UnitRemoveItem` 核已落 Rust 面。
- 消费中确认的原版文件解析事实：`War3Patch.mpq\Units\AbilityData.slk` 里 `'AIab'` 是 `code` 列值（能力类 fourCC）**不是行键**——数据行是各实例 alias（`'AIx1'..'AIx5'` 等，`DataA1/B1/C1`＝1..5）；行→类绑定（`code` 列）引擎规则未证，产品由宿主显式登记。
- **任务书与实际的出入**：(a) 基线 `6ce6e3d4` 已前移至 `6932967a`；(b) `script_runtime/mod.rs` 实为 `script_runtime.rs`；(c) `native_coverage_audit_e0211.rs` 按其档头不锁具体支持数、H2-W 亦未改——未改该文件，物品族有臂/显式边界名单断言放本窗新套件（避免与 Q2-W 撞面）；(d) 文件面增补 `hero_natives.rs`（九臂接真实绿字收集）与三个既有测试的必要适配（`melee_e0278` 拒名单、两个 journal 判别函数补物品事件两边）。

## 基线既有红（同基 `6932967a`，不含本窗改动）

- 隔离树 `./war3rs.ps1 test`：**EXIT=101**（fail-fast：`melee_e0278` 处停，其后目标未跑；160 块 2042/1/0）；`./war3rs.ps1 build`：EXIT=0。
- 隔离树 `cargo test --workspace --no-fail-fast`：327 块 **3267 passed／2 failed／0 ignored**：
  1. `melee_e0278::structured_rejections_carry_evidence`——H2-W（`3b7ffcd2`）接入 `CachePlayerHeroData` 后未更新「结构化拒名单」（聚焦口径未跑本套件）；本窗因同一断言的 `UnitAddItemById` 解锁一并按证据更新 → 修复。
  2. `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`——WARP 像素基线 `4331≠4446`（三次复跑稳定红；菜单线面，本窗不代修，如实上报）。
- 环境注记：`git archive`（`core.autocrlf=true`）把隔离树文本导出为 CRLF——证据文本档的 sha256 钉值断言在测试里按 CRLF→LF 归一化后计算（LF 检出下与登记值相同）。

## 验证结果

（隔离树 `.local/i2w-iso/`＝`git archive 6932967a`＋本窗文件叠加＋共享文件补丁，`testdata` Junction；日志 `.local/i2w/`）

- **定向套件** `cargo test --workspace --test battle_item_e0309`：**15 passed / 0 failed / 0 ignored**
  - v0 总账 62；v1–v9＝探针九节全部 62 断言向量（输入取探针 Python 字面量表、期望取摘要行，两源逐项互拍后对产品断言）；
  - s1＝`War3Patch.mpq\Units\ItemData.slk` 真档（胜出档/字节数/sha256/273 行×35 列/列名序/6 样本行全字段＋`class` 经 `CItemClass` 映射）与 `AbilityData.slk`（`'AIab'` 非行键、按 `code` 列取实例行装载对拍独立读格）；s2＝`GetManipulatedItem` 跳表六键→case/臂地址与 CItem 七槽 vtable、三类 vtable；
  - 联调＝英雄拾取/丢弃 `'AIab'` 物品：`GetHeroStr/Agi/Int(true/false)`、8 项衍生缓存刷新（整数事实 25/625/390 与公式直算逐位）、丢弃后逐位复原、`SetHeroStr` 保留绿字、显式 targets 形 mode=2；
  - JASS 桥 e2e（19 入桥名读写/门控/物品池/`GetManipulatedItem` fire 窗口/显式拒锚/有臂与显式边界名单审计）；物品事件 fire 窗口（编译 JASS 触发器动作：玩家键→单位键两键序、`GetManipulatedItem`/`GetTriggerUnit` 动作体内读回、在册门短路、journal 两边）。
- **同域回归**（隔离树）：`battle_hero_e0308` 7/7、`melee_e0278` 11/11、`melee_closure_audit_e0269` 1/1（Armed=116）、`native_coverage_audit_e0211` 2/2（全表 `ArmedOk=238 ArmedReject=36 TableUnsupported=1017 NotInTable=0 Panic=0`；物品族 63｜24｜39；英雄族 21｜20｜1）、`melee_parity_e2e_b8` 4/4、`death_source_e0263` 5/5、`trigger_journal_e0211_e0231` 5/5、`player_result_e0266` 4/4、`region_fire_e0267` 5/5、`jass_tick_exec_e0211_e0231` 18/18、`jass_enum_rng_e0269` 19/19、`melee_world_units_e0253` 3/3、`attack_chain_e0257_e0247` 47/47、`evidence_index_format` 5/5。
- `cargo check --workspace --all-targets`：**exit 0**，本窗文件零告警；单文件 `rustfmt --edition 2021` 已对全部新增 Rust 源与测试文件执行（既有文件只做最小增量，未整文件格式化；`melee_e0278.rs` 保持 CRLF）。
- **全量门（正式口径，隔离树）**：
  - `./war3rs.ps1 test`：**EXIT=101**——176 块 2148 passed／1 failed／0 ignored；fail-fast 停在**基线既有红** `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`（菜单线 WARP 像素基线 4331≠4446，非本窗刀面），其后测试目标未运行。
  - 同树 `cargo test --workspace --no-fail-fast`：**328 块 3297 passed／1 failed／0 ignored**；唯一失败＝上述基线既有红。对基线（327 块 3267/2）：+1 块＝新套件目标；passed +30＝新套件 15＋lib 内单元测试 14＋`melee_e0278` 修复 1；failed −1。**本窗零新增红**。
  - `./war3rs.ps1 build`：**EXIT=0**（lib 13 warnings，与基线同数同集）。
- **基线对照**见上「基线既有红」节。