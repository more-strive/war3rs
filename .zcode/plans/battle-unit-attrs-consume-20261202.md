# U2-W 纯消费写码窗任务记录：E-0318 单位状态与属性 140 native 全量入桥

- **窗口身份**：U2-W 纯消费写码窗（对局线，接力 G2-W `b322552f`）
- **日期**：2026-12-02 / 2026-12-03
- **开工基线**：`HEAD = fbb9a143`（`git fetch origin` 确认 G2-W `b322552f` 已在 `origin/main`；提交前同步至最新 `43403eba`）
- **台账轮号**：**R64**（顺延避让 P1-EV R62 `fdb8b9a4` / M1-EV R63 `2505d7cf`）
- **目标二进制**：`testdata/WarcraftIIIFrozenThrone/Game.dll`（sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，size 13187048，ImageBase `0x6f000000`）
- **消费证据 ID**：**E-0318**（主契约 U1–U8、勘正 K-1..K-4、未决①..⑩），引用既有证据 E-0211 / E-0240 / E-0245 / E-0247 / E-0250 / E-0253 / E-0256 / E-0259 / E-0263 / E-0264 / E-0269 / E-0278 / E-0308 / E-0309 / E-0310 / E-0313 / E-0314 / E-0319
- **纯消费纪律**：零 REA job、零零桥新取证、零 War3.exe 启动/attach、零视觉模型/截图观感；不碰 `menuflow/`、`glue/`、`fdf/`、`prefs/`、`render/`、`harness/`。
- **摘要与探针 SHA-256 依赖**（LF 规范化实测）：
  - `evidence/summaries/e0318-unit-static.txt`：`6ced7953e57a96ca58ba20bc439e29d043ded7914181eb5de83c6835023749cb`（244 行，断言 99/99 PASS；140 名有序表 sha1 `8b8277e126580af12b3e048166cf83fe8e12a621`；`name=fn` 钉址表 sha1 `ab92099013d490ab0db36a3f4538c770f8eb0f98`）
  - `evidence/summaries/e0318-unit-uemu.txt`：`9a62eb79aa3d0b5c32e60bcf2d22bad455c8ada9a9c4e21b5c1a4e9824145daa`（143 行，断言 111/111 PASS，内嵌 payload sha256 `28aa23f39892d4a0ae399ca9c99d5f456fcd7a3a734404df12090c2b9771f524`）
  - `evidence/parsers/probe_e0318_unit_static.py`：`3504ca4044e16f6649569a9e38048279e68ed1cc106bfce5c891e2661836dfeb`
  - `evidence/parsers/probe_e0318_uemu.py`：`2b0bf1e5bf61d9649f0a2fab94eab791a2fc99eaad20c02a605aa62c70ab2030`
- **开工审计实测基线**（`.local/unit-attrs-e0318/baseline-audit.log`）：
  - 全表：`ArmedOk=529 ArmedReject=68 TableUnsupported=694 NotInTable=0 Panic=0` → 已入臂 **597/1291**（`common.j` 597/1160）
  - 「单位」族：**163 | 24 | 139**（E-0318 140 名中仅 `UnitResetCooldown` 已由 E-0310 `spell_natives.rs` 消费入臂；其余 139 名均为未入臂）。
  - 本窗目标：「单位」族清零至 **163/163**，全表推至 **736/1291**（`UnitResetCooldown` 保持 `spell_natives.rs` 优先接管不遮蔽）。
- **他窗在途改动（全程不碰）**：`docs/evidence/e0213.md`、`docs/evidence/e0247.md`、`docs/evidence/e0308.md`、`docs/evidence/e0309.md`、`docs/evidence/e0310.md`、`.zcode/plans/battle-rejects-k1-ev-20261202.md`、`evidence/parsers/probe_e0310_e0309_e0308_e0247_closure*.py`、`evidence/summaries/e0310-e0309-e0308-e0247-closure.txt`。

---

## 一、证据契约与验收输入／预期（写码前先钉）

### U1：140 名权威分派表与统一句柄门
- **契约**：按 `e0318-unit-static.txt` 140 名普查表建立 `UNIT_ATTRS_NATIVES: [UnitAttrNativeSpec; 140]`（名、fn_va、分桶 Q2..Q6、门类型、是否 11 个 tag 校验体）。
  - 单位门 `0x6f1d1550`（92+ 入口）、tag 门 `0x6f037350`＋魔数 `0x2b61676c`（11 入口）、组门 `0x6f1cfb10`、池门 `0x6f1d1690`、地点门 `0x6f1d0010`、玩家门 `0x6f1d03d0`、widget 门 `0x6f1d17d0`、缓存门 `0x6f1cf890`；K-3 `GetUnitPointValueByType` 无单位门。
  - 门失败静默不调用底层核（void 返回 `Ok(null)`，值入口返回原版 0/0.0f/false/null）。
  - K-1：`UnitApplyTimedLife`（`0x6f1fa950`）归 Timer 桶不计入 140，单独保留 `apply_timed_life_adjacent` 契约函数供 T24 真字节对拍及后续 Timer 窗消费。
- **验收**：140 名有序表 sha1 = `8b8277e126580af12b3e048166cf83fe8e12a621`；`name=fn` sha1 = `ab92099013d490ab0db36a3f4538c770f8eb0f98`；fn_va 与 `NATIVE_TABLE` 140/140 一致；Q2=21 / Q3=14 / Q4=36 / Q5=41 / Q6=28 严格划分。

### U2：位置三通道分叉（T01–T04）
- **契约**：
  - `SetUnitX`（`0x6f1f7c70`）/ `SetUnitY`（`0x6f1f7cd0`）：门→`vt+0xb8` 读当前位形→`0x6f03b720`→`vt+0xb8` 取移动体→`0x6f03b630` 直写（覆写目标轴、`z=0.0f`），**无打断、无 `vt+0x180`**；产品桥同步写回 `UnitRecord` 并经 `write_back_unit_position` 与 `motion_walk` 单一坐标源协同。
  - `SetUnitPosition`（`0x6f1f7930`）：门→打断 `0x6f662cc0(unit, 1)`→`vt+0x180` 下发 10 参移动令 `[x, y, 1, 1, -1, 0, 0, 0, -1, 0]`，**不直写 `0x6f03b630`**；产品桥记录移动令并同步位置写回。
  - `SetUnitPositionLoc`（`0x6f1f7990`）：地点门 `0x6f1d0010` 取 `+0x24/+0x28` → 委派 `SetUnitPosition` 原体。
- **验收**：
  - T01：`SetUnitX(u, 12.5)` 调用序 `b8#0 → b720 → b8#1 → b630`，写出 `(12.5, 7.0, 0.0)`，无 `0x6f662cc0`/`vt+0x180`。
  - T02：`SetUnitY(u, 23.75)` 同序写出 `(5.0, 23.75, 0.0)`。
  - T03：`SetUnitPosition(u, 100.0, 200.0)` 调用序 `int(1) → v180(100,200,1,1,-1,0,0,0,-1,0)`，无 `b8`/`b630`。
  - T04：`SetUnitPositionLoc(u, loc(1.5, 2.5))` 经地点门后委派 T03 序列。

### U3：朝向、翼高、寻路与移动参数（T05/T06/T17/T20/T27）
- **契约**：
  - 朝向：`RAD2DEG = 57.29578_f32`（`0x6fb59460`）、`DEG2RAD = 0.0174533_f32`（`0x6fb5943c`）经 `world_runtime::softfloat::soft_mul`（`0x6f0527e0`）；`GetUnitFacing` 过 tag 门→`vt+0xb8`→`vt+0x1c`→`soft_mul(rad, RAD2DEG)`；`SetUnitFacing` 过门→`soft_mul(deg, DEG2RAD)`→`0x6f03d5c0(mover, rad, 0)`。
  - 翼高：`GetUnitFlyHeight` 仅门→`[+0x208]`（空句柄 0.0f）；`SetUnitFlyHeight` 门→`height <= 0.0` 夹 `0.01f`（`0x6fb5939c`）→`0x6f67af50(&out, h, rate, 1)`。
  - 寻路：`SetUnitPathing` tag 门→真值支 `vt+0x164/+0x160/+0x15c` 链，假值支 `vt+0xb8→0x6f03da80→vt+0x15c(,0)`。
  - 移动参数：`Get/SetUnitMoveSpeed`（tag 门 `0x6f667be0`/`0x6f67b3c0`）、`Get/SetUnitPropWindow`（`0x6f03dc70`/`vt+0xc4`）、`Get/SetUnitTurnSpeed`（`0x6f03e0a0`/`vt+0xc0`）、`GetUnitAcquireRange`（`0x6f666a20` 出参）、`GetUnitDefault{AcquireRange,FlyHeight,MoveSpeed,PropWindow,TurnSpeed}`（`GetUnitDefaultMoveSpeed` 300 基值＋tag 英雄覆写）。
- **验收**：T05（正值透传、0/-5 夹 `0.01f`、selector=1）、T06（`+0x208=34.5`、null→0.0）、T17（`1.0 rad → 57.29578 deg`、`90.0 deg → 1.570797 rad` 经 `soft_mul`→`0x6f03d5c0`）、T20（`vt+0xc4` 实参 `10.0f.to_bits()`）、T27（`500.0`）。

### U4：生命状态面（T08/T10/T11/T12/T15/T19/T24）
- **契约**：
  - `GetUnitState`：有符号 `<4` 前置→门→无符号 `<4`→`0x6f669b40`（`4`/`-1`/null → `0.0f`）。
  - `KillUnit`：门（无 tag）→`vt+0x124(0.0f)`（产品桥同步 `terrain_widget.widgets` 的 `WidgetRecord::set_life(0.0)` 与 `UnitRecord.states[0]=0.0`）。
  - `SetUnitInvulnerable`（tag→`vt+0xa8`）、`PauseUnit`（tag→`0x6f67a040/0x6f67a090`→`0x6f3599f0`＋更新 `flags_5c` bit21）、`IsUnitPaused`（tag→`[+0x5c]>>21&1`）。
  - `SetUnitExploded`（tag→`flags_5c |= 0x2000` / `&= ~0x2000`）、`SetUnitCreepGuard`（`flags_60 |= 4` / `&= ~4`）、`UnitSetUsesAltIcon`（`flags_280 |= 0x200` / `&= ~0x200`）。
  - `UnitSetConstructionProgress`：门→无符号 `min(p as u32, 100)`（`-1 → 100`、`150 → 100`、`50 → 50`、`0 → 0`）→`0x6f471810`。
  - `UnitSuspendDecay`：门→前置 `([+0x5c] & 0xc00) != 0 && ([+0x5c] & 0x100) != 0`；arg=0 派 `0xd015a/0xd0159`→`0x6f6607d0`。
  - `SetUnitUseFood`：门→幂等位 `0x200`（E-0256）→切 `flags_64` `0x300` 位→两次食物结清核（`0x6f668890`/`0x6f662960`/`0x6f23dac0`）。
  - `UnitResetCooldown`：保持 `spell_natives.rs`（E-0310）优先接管，`state.rs` 提供 T19 尾跳 `0x6f471690` 核函数对拍。
- **验收**：T08、T10、T11、T12、T15、T19（冷却部分）、T24（邻接契约函数）。

### U5：伤害入口（复用 E-0240 `world_runtime::damage`）
- **契约**：
  - `UnitDamagePoint`：经 `world_runtime::damage::unit_damage_point` 执行参数界（`0x80000000`、类型码 `<=7` / `<=0x18` / `<=0x17`）与延迟 `>0` / 立即分流，经记录型 `DamageHost` 写入伤害包记录；内部结算公式留未决⑥不猜。
  - `UnitDamageTarget`：经 `world_runtime::damage::unit_damage_target` 过单位门＋widget 门→伤害包记录→`vt+0x120` 入口通知。
- **验收**：越界类型码/负位拒（false）、延迟 >0 进 deferred 包、延迟 ≤0 进 immediate 包（带事件域 `0xfdd1f00e` 与 flag `0x100`/`0x1`）、widget 门空拒、有效目标生成 `DamageTargetPacket`。

### U6：外观、动画、数据、库存、商店与池管理（T07/T16/T18/T19/T25/T26）
- **契约**：
  - `Get/SetUnitUserData` 直读写 `[+0x27c]`；`SetUnitVertexColor` 四通道无符号钳位 `0..=255` 打包 ARGB（K-2：`(-1,300,256,0) → 0x0000FFFF`）写 `[+0x2d4]` 并通知 `vt+0xb4`。
  - `UnitAddIndicator`（tag→`0x6f34f3a0(1,0)`→`0x6f364120(unit,0,&argb)`）、`SetUnitColor`（`vt+0x64`→`0x6f6a1200`→`0x6f3599b0(unit,1)`）、`SetUnitScale`（`0x6f6a0ad0`→`0x6f18ed50(model,2,scale_bits)`）。
  - 动画：`SetUnitAnimation`/`QueueUnitAnimation`/`SetUnitAnimationWithRarity` 共核 `0x6f1f7280`（rarity 1→`0x10` 其余→`0x20`）；`SetUnitAnimationByIndex`（`0x6f186820`）；`AddUnitAnimationProperties`（`0x6f64c440`/`0x6f6776c0`）；`SetUnitLookAt`/`ResetUnitLookAt`。
  - `ShowUnit`（tag 门＋更新 `flags_20` bit0；隐藏 `vt+0x84`/显示枚举子体 `vt+0xd0`→`vt+0x80`→`0x6f1205ce`，SEH 体记未决①）。
  - 名字/标识：`GetUnitName`（有显式注册名返回，否则空串/具名拒，不捏造）；`UnitId` 查 `typed_unit_names`（miss→0）；`UnitId2String` 反查名录（miss→null 串）。
  - 点值/食物/等级/种族：`GetUnitPointValue`（单位门→`[+0x30]`→`0x6f673a80`）与 `GetUnitPointValueByType`（无门直查 K-3）；`GetUnitFoodMade/Used`（`[+0x30]`→`0x6f662900`/`0x6f662960`）；`GetUnitLevel`（tag 门→英雄/单位等级面）；`GetUnitRace`（`0x6f668e40`）。
  - 集结/视野/库存：`GetUnitRallyPoint`/`GetUnitRallyUnit`（有显式集结目标返回，否则空/具名拒）；`UnitShareVision`（E-0259 `unit+0x24` 位图与引用计数门）；`UnitInventorySize`（接 E-0309 `unit_has_inventory` + `AbilityInventory::get_size()`，无背包返回 0）。
  - 商店与单位池：`AddUnitToStock`/`AddUnitToAllStock`/`RemoveUnitFromStock`/`RemoveUnitFromAllStock`/`SetUnitTypeSlots`；`CreateUnitPool`/`DestroyUnitPool`（句柄域 `UNITPOOL_HANDLE_BASE = 0x2F20_0000`，销毁记 `destroy_requested` per E-0292 `vt+0x5c`）/`UnitPoolAddUnitType`/`UnitPoolRemoveUnitType`。
- **验收**：T07、T16、T18、T19（库存 6）、T25、T26、K-2、K-3、商店库存增删、池增删销毁。

### U7：谓词、归属、同盟、型别、增益、睡眠与组（T09/T13/T14/T21/T22/T23）
- **契约**：
  - `IsUnit`（双门相等）、`IsUnitHidden`（`[+0x20]&1`）、`IsUnitLoaded`（`[+0x5c]>>4&1`）、`IsUnitIllusion`（`[+0x5c]>>30&1`）、`IsUnitOwnedByPlayer`（K-4：`vt+0xec` 属主 id == 玩家槽）、`IsUnitAlly`（属主 id→联盟掩码位测）、`IsUnitEnemy`（`IsUnitAlly` 取反规范化，门失败返回 false）、`IsUnitInForce`/`IsUnitInGroup`/`IsUnitRace`、`IsUnitInRange`/`XY`/`Loc`（欧氏距离平方比较，复用 `unit_position`）。
  - 未展开深核谓词：`IsUnitInvisible`/`IsUnitDetected`/`IsUnitMasked`（雾域 E-0323 未消费）、`IsUnitInTransport`（`0x6f4708c0` 未展开）、`IsUnitInRegion`（`0x6f0427f0` 未展开）、`IsUnitIdType`（深体 n=168 未展开）——门失败返回 false，门通过若无显式注入态返回具名 `NativeUnsupported`（ArmedReject，不猜语义）。
  - 型别掩码：`UnitAddType`/`UnitRemoveType` 按 `0x6f966448` 9 型表 `{9:0x1,10:0x4,14:0x2,15:0x8,16:0x10,17:0x20,18:0x40,19:0x80,20:0x800}`＋字节门 `00 00 01 01 01 00 00 00 00 00 00 00`（11/12/13 与 `<9`/`>20` 拒），写 `UnitRecord.class_bits_248`。
  - 增益：`UnitCountBuffsEx`/`UnitHasBuffsEx`/`UnitRemoveBuffs`/`UnitRemoveBuffsEx`（T22 九实参栈序 `d,c,e,f,g,a,b,0,1` 完整保留并记录）。
  - 睡眠/警觉：`UnitAddSleep`/`Perm`（T21 Can 查询 `0,0,1,1`、flag 0/1 与 attr 空分支、`0x6f471160`/`0x6f4e3a00`）、`UnitCanSleep`/`Perm`、`UnitIsSleeping`（T14 查询 `1,0,1,1`→`[+0x20]>>7&1`）、`UnitWakeUp`（`vt+0x300(1,0)`）、`UnitIgnoreAlarm`/`Toggled`（T13 查询 `0,0,1,1`→`[+0x20]` bit7 置清/读）。
  - 组：`GroupAddUnit`/`GroupRemoveUnit`（T23 组门＋单位门→`0x6f209ef0`/`0x6f2270f0`，与 `TickExecCore.groups` 统一）；`GroupEnumUnitsInRangeCounted`/`InRangeOfLocCounted`/`InRect`/`InRectCounted`/`OfType`/`OfTypeCounted`（与既有组域统一，未展开核记录边界）。
- **验收**：T09、T13、T14、T21、T22、T23、K-4。

### U8：事件取值 19 名、命名创建、恢复、随机放置、救援与批量归属
- **契约**：
  - 19 个事件取值经统一事件泵 `UnitEventPump`（`0x6f1e5d90`）：泵未激活→返回 0（空句柄/0）；泵激活且显式注槽→返回槽值；泵激活未注槽→具名 `NativeUnsupported`（未决⑦）。
  - `GetFilterUnit` 走独立 filter 槽（`0x6f1c3200→0x6f26b670`，缺省返回 0）。
  - `CreateUnitByName` / `CreateUnitAtLocByName`：查 `typed_unit_names`（miss→0）→委派既有 `CreateUnit` 建单位路径。
  - `RestoreUnit`：过缓存门（复用 G2-W `CacheHashtableState::gamecache`）＋玩家门→算 `soft_mul(deg, DEG2RAD)`、`z=0.0f`→查 `StoredKind::Unit` 条目→无条目返回 0；有条目记录 `RestoreUnitRequest` 并返回具名 `NativeUnsupported`（重建体 `0x6f227cb0` 未展开）。
  - `PlaceRandomUnit`：过池门＋玩家门→算 `soft_mul(deg, DEG2RAD)`→记录请求，随机抽取核 `0x6f222910` 未展开返回具名 `NativeUnsupported`（门失败或空池返回 0）。
  - `GetPlayerUnitCount`（玩家门→按 `units` 计该玩家存活单位数；`include_incomplete` 参数记录）、`SetPlayerUnitsOwner`（玩家门→记录请求并按既有 `SetUnitOwner` 策略具名拒）、`SetUnitRescuable`/`SetUnitRescueRange`（门→记录边界与状态）。

---

## 二、证据缺口与消费裁决（留档不猜）

1. **未决①..⑩沿用 E-0318**：仅实现已闭入口/分流/状态面；未展开内核（SEH `ShowUnit`/`GetUnitRallyUnit`、伤害域内部公式、`0x6f227cb0` 重建体、`0x6f222910` 池抽取、`0x6f1e5d90` 19 名事件偏移、雾域 `IsUnitInvisible/Detected/Masked`、深体 `IsUnitIdType`、`IsUnitInTransport/Region`、商店四核内部）均保留边界记录或具名 `NativeUnsupported`。
2. **新增勘正候选／消费发现（拟写入 `e0318.md` 消费注记一）**：
   - `GetUnitLevel`：E-0318 ④ 记 `0x40000000` 幻象位分流 `0x6f667a20`/`0x6f667100`，与 E-0308 `GetHeroLevel`「无 AHer 回退」存在口径张力，待后续取证窗核对 `0x6f1e6210` 与 `0x6f667a20`/`0x6f667100` 体；本窗按 E-0318 位判定分流，英雄态读 `get_hero_level`、单位态读显式 `base_level`。
   - `IsUnitAlly`：E-0318 ⑤ 给出 `vt+0xec`→`0x6f23de10([+0x38])`→`0x6f039860`，未展开默认联盟类型号实参；本窗沿 `ALLIANCE_PASSIVE = 0`（E-0245 既有同盟掩码位 0）并提供显式配置口径，留未决。
   - `GetFilterUnit`：ctx 槽号与 `E-0263` FilterUnitEvent 通道槽 0 对齐尚未逐字节证实，本窗用独立 `filter_unit` 槽承接。
   - `GroupEnumUnits*Counted`：`count_limit` 在 `0x6f211410`/`0x6f211470` 内的截断语义未取证，本窗保留枚举逻辑并记录 `count_limit` 到事件面，不猜测截断序。
   - `UnitResetCooldown` 已由 E-0310 `spell_natives.rs` 先行入臂，故本窗实增 139 臂（163|24|139 → 163|163|0），总表 597 → 736。

---

## 三、实现范围

- `crates/war3/src/world_runtime/unit_attrs/`（7 子模块，单文件 164–712 行）：
  - `mod.rs`（712 行）：`UnitAttrBucket`/`UnitGateKind`/`UnitAttrNativeSpec`、`UnitAttrState` 聚合根、`UnitAttrRecord` CUnit 字段面、`UnitKernelTrace`、事件泵与型别数据面、单位池与商店状态面。
  - `registry.rs`（164 行）：U1 140 名权威分派表 `UNIT_ATTRS_NATIVES`（sha1 机械钉死）。
  - `movement.rs`（354 行）：U2 位置三通道分叉 + U3 朝向/翼高/寻路/移动参数/Default* 21 名内核。
  - `state.rs`（475 行）：U4 生命状态面 + U5 伤害入口（复用 `world_runtime::damage`）+ T24 `UnitApplyTimedLife` 邻接契约函数。
  - `appearance.rs`（440 行）：U6 外观/顶点色/指示器/队色/缩放/动画/显示/名字标识/点值/食物/等级/种族/集结/视野/库存/商店/池增删 36 名内核。
  - `predicates.rs`（333 行）：U7 谓词/归属/同盟/距离/型别掩码/增益/睡眠警觉/组增删与枚举 41 名内核。
  - `pool_events.rs`（171 行）：U8 19 名事件取值/`GetFilterUnit`/命名创建/缓存恢复/随机放置/救援/玩家单位计数与批量归属 28 名内核。
- `crates/war3/src/script_runtime/unit_attrs_natives/{mod,q4,q5_q6}.rs`（3 子模块，521 / 375 / 650 行）：139 臂 JASS 桥适配器（`UnitResetCooldown` 由链路前部 `spell_natives.rs` 接管，合 140/140）。
- 最小接线：`crates/war3/src/world_runtime.rs`、`crates/war3/src/script_runtime.rs`、`crates/war3/src/script_runtime/tick_exec.rs`。
- 验收与审计：`crates/war3/tests/battle_unit_attrs_e0318.rs`、`crates/war3/tests/native_coverage_audit_e0211.rs`、`crates/war3/tests/jass_tick_exec_e0211_e0231.rs`（退役已入桥拒面样本 `UnitDamageTarget` → `CaptainAtGoal`）。
- 文档同步：`docs/evidence/e0318.md`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/matrix.md`、`.zcode/plans/battle-parity-ledger.md`。

---

## 四、验证结果

- **验证口径**：写码刀聚焦口径（全量套件未跑，收班/验收级另行执行）。
- **聚焦测试（9 套件，83 passed / 0 failed / 0 ignored，EXIT=0）**：
  - `battle_unit_attrs_e0318`：**6 passed / 0 failed**（四份在档文件 LF SHA-256、99/99 & 111/111 钉值、140 名有序表 & `name=fn` sha1 机械复算、T01–T27 27 组真字节向量、U5–U8 端到端、140 名 JASS 桥全覆）
  - `native_coverage_audit_e0211`：**9 passed / 0 failed**（新增 `unit_attrs_e0318_family_armed_163_of_163` 锁：`单位` 族 **163/163** 清零〔161 ArmedOk + 2 ArmedReject：`IsUnitIdType`/`SetUnitOwner`〕；全表 **736/1291**〔`ArmedOk=667, ArmedReject=69, TableUnsupported=555`〕；`common.j` **736/1160**）
  - `jass_tick_exec_e0211_e0231`：**18 passed / 0 failed**
  - `battle_cache_hashtable_e0319`：**8 passed / 0 failed**
  - `battle_terrain_widget_e0314`：**7 passed / 0 failed**
  - `battle_hero_e0308`：**7 passed / 0 failed**
  - `battle_item_e0309`：**15 passed / 0 failed**
  - `battle_spell_e0310`：**8 passed / 0 failed**
  - `evidence_index_format`：**5 passed / 0 failed**
- **编译与格式**：`cargo check --workspace --all-targets` **EXIT=0**（本窗新增模块零 warning）；全部 11 个新建 Rust 源码/测试文件 `rustfmt --edition 2021` **EXIT=0**，单源码文件行数 164–712 行（均 <1000 行）。
