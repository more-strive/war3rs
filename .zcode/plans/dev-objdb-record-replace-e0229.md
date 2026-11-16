# 任务记录：objdb 同表同键记录覆盖纠错（末记录整槽替换；2026-11-16）

## 目标

修正 `objdb::effective_field` 的同表同键记录选择：现状遍历**全部**同键 original
记录并拼接 mods，早记录中不相交字段继续存活；按 raw 证据改为**末记录整槽
替换**——先按 +0/+4 键选末记录，再消费且仅消费该记录的条目。同时核对
`map_record` 与 `effective_field` 的记录选择一致性。**只修查询路径的记录选择，
不新增对象合入模型、不扩张任何未证语义。**

## 证据 ID 与依赖（纯消费，零新 REA job；先查库后开工）

- 开工核对：Game.dll SHA256 =
  `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
  （实测吻合）。
- **E-0229**（`docs/evidence/e0229.md`）：
  - 增补十二 **事实U-1**（键控施加 FUN_6f6c5990=last-wins 去重）：phase0 按
    +0 objId 键（`CWiauPropertyList::LookupPropId`）命中**覆写**/miss 尾插；
    phase1 按 +4 新 id 键（FUN_6f6cb5e0）同构——后写覆盖（last-wins）。
  - 增补十二 **事实T-1**（FUN_6f6e5ca0 双相施加）：相位1（数组 A，+0 键）
    先于相位3（数组 B，+4 键）——custom 基继承=基键原版施加在前、本记录
    修改施加在后的现行承载依据（item 支直证，单位族同一规则=沿留注记）。
  - 增补十二 **事实X-1**（记录头语义）：原版表={目标id(+0), 空(+4)}；
    修改表={基id(+0), 新id(+4)}。
- **raw 直读复核（本刀）**：`evidence/raw/out-20261114050739-e0229u-apply-core-tuaa.json`
  内 `ev_4fe7445f…`（subject.digest=e04d1716…）FUN_6f6c5990 伪码全文——
  槽寻址 `iVar3 + iVar2 * 0x18`（**0x18 步长六 dword 槽**），键命中时**同一下标
  整槽覆写**：`*puVar1=*param_1`（+0）、`puVar1[1]=param_1[1]`（+4）、
  mods 经 `FUN_6f6e33a0(param_1[3],param_1[4])` 从**源记录**拷贝、
  `puVar1[5]=param_1[5]`（+0x14 计数）——旧槽 mods 不存活、不并集。
  佐证：`evidence/raw/out-20261114050650-e0229t-apply-entry-5ej9.json`
  FUN_6f6e5ca0 相位1 循环体（逐记录抽栈副本→数组移位→FUN_6f6c5990(rec,0)）。
- **裁决来源**：`plan-object-merge-20261116.md`（只读参考）gap 6 明文移交——
  「objdb `effective_field` 同键多记录**全量贡献**读法 vs raw **整槽替换**，
  objdb.rs 禁改归其归属窗裁决」。本刀即该归属窗，裁决=raw 整槽替换。

## 证据契约（本刀闭合面边界）

**已闭合（可实现）**：
1. 同表同键多记录 → **末记录整槽替换**胜出，早记录不相交字段不存活
   （FUN_6f6c5990 伪码直证：0x18 槽键命中=全字段来自末记录）；
2. original 直查：按 +0 键末记录（`iter().rev().find()`）；
3. custom：按 +4 键末记录选择保持一致（现行 rev-first 即末记录，不变）；
4. custom 基对象的 original 覆盖：同样只选**该基键**的末记录（custom 继承
   面结构不动——基末记录 mods 在前、本记录 mods 在后，依据=事实T-1 相位序）；
5. 单记录/零记录行为不变（末记录=唯一记录；空表=纯标准值路径）。

**不实现/不扩张（显式排除）**：
- 跨表组合竞争规则（object_merge gap 2 的 Conflict/CrossSourceComposition
  面不动——本刀不给跨表竞逐新规则）；
- 同记录内同 fourCC 多条目施加序（维持现行「序列化序推断」沿留注记）；
- 等级/变体辅对施加（UnprovenAux 分流不动）、Code2 读体（Code2Value 不动）、
  MetaData 写侧/引擎逐单元格写方（增补十二沿留）。
- 缺口核对结论：任务五项目标均有 raw 直证支持，**无缺口**；唯一未证关联面=
  custom 继承面本身（T-1 仅 item 支直证）系既有沿留注记，本刀不加深也不收敛。

## 验收输入与预期（写实现前登记）

构造同键两记录：早记录 mods=[uhpm:A]、末记录 mods=[umvs:B]（A/B 为合成
值 999/77 等；标准库真值 hfoo×uhpm=420 语料钉值）。

| 面 | 输入 | 预期 |
|---|---|---|
| ① 直接 original | original 两条 hfoo 记录（早 uhpm=999/末 umvs=77），查 hfoo | uhpm：applied=None、value=standard=420（早记录覆盖不存活，回落标准值路径）；umvs：applied=Original、value=77（末记录值） |
| ② custom 基侧 | original 两条 hfoo（早 uhpm=999/末 umvs=77）+custom 一条 hfoo→zC09（ua1b=3），查 zC09 | uhpm：applied=None、standard=420、value=420（基早记录不继承）；umvs：applied=Original、value=77（基末记录继承）；ua1b：applied=Custom、value=3（本记录施加不动） |
| ③ custom 同键 | custom 两条同 +4=zC09（早 uhpm=5/末 umvs=66），查 zC09 | uhpm：applied=None、value=420（早 custom 记录被整替）；umvs：applied=Custom、value=66 |
| ④ 单记录不变 | original 单条 hfoo(uhpm=999)/custom 单条 hfoo→zC09(uhpm=5)/空表 | 单条：applied 命中值 999/5；空表：420 applied=None |
| ⑤ 一致性 | ①+③ 混合表查 map_record | original 面 record_index=末记录下标、base_id=自身；custom 面 record_index=末条 custom 下标、base_id=+0 基；且该下标处记录的 mods 正是 effective_field 施加来源（umvs=77/66 对合） |

## 修改范围（白名单四文件）

- `crates/war3/src/objdb.rs`：`effective_field` 两处同键收集改末记录选择
  （custom 基侧循环+original 直查循环→`rev().find()`）；`map_record` 选择
  本已是末记录，仅勘正其「全量贡献」陈旧注释与模块头施加规则表述。
- `crates/war3/tests/objdb_record_replace_e0229.rs`：新增（上表五面）。
- `.zcode/plans/dev-objdb-record-replace-e0229.md`：本记录。
- `docs/evidence/e0229.md`：仅追加本刀独立消费段（消费注记十）。
- 禁改核对：`game_session/object_merge.rs` 及其测试/任务记录、game_session、
  world_entities、script_runtime、原版语料零触碰；不把他窗在途文件纳入提交。

## 验证结果（实际输出——收刀回填）

- `cargo check -p war3 --lib` → `Finished dev profile … in 6.56s` 零错零警。
- `cargo test -p war3 --test objdb_record_replace_e0229` → **5 passed;
  0 failed; 0 ignored**（①直接 original：早 uhpm=999 不存活→standard=420+
  applied=None；末 umvs=77 applied=Original ②custom 基侧：基早记录不继承/
  基末记录 umvs=77 applied=Original/本记录 ua1b=3 applied=Custom ③custom
  同 +4 键：早 uhpm=5 被整替→420 applied=None；末 umvs=66 applied=Custom
  ④单记录 999/5 照常施加+空表 420 纯标准 ⑤map_record 末记录下标=1（original/
  custom 两面）+该下标 mods 即施加来源对合）；修一处 non_snake_case 后
  **零警告**。
- `cargo test -p war3 --test objdb_e0229` → **4 passed; 0 failed**（回归=
  Human01 语料钉值 hC01/nC00/hfoo 全不动——单记录键零行为变化实证）。
- `rustfmt --edition 2021` objdb.rs+新测试 → clean；e0229.md 消费注记十
  CRLF 追加（26 行纯插入，既有内容零触碰）。
- 不跑全仓 test/build、不跑 object_merge 或其他窗口专项（任务书口径）。

## 未决项

- custom 继承面（基侧施加序 item 支直证、单位族沿留）——既有注记沿承。
- 同记录内多条目施加序=序列化序推断（沿留注记）沿承。
- 引擎逐单元格写方（MetaData→DB cell）未逐体——读侧组合边界沿承。
- object_merge gap 6 分歧本刀裁决后销账侧注记归其任务记录（本刀不代改）。
