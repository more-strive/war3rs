# battle-jgap-q4-owner-20261207（JGAP-Q4-W 纯消费写码窗·对局线 R138）

## 目标

消费 `docs/evidence/e0269.md`「增补（JGAP-EV 2026-12-06）」节 Q4＝owner 写原语
FUN_6f67b5b0 逐站体级契约：SetUnitOwner native 真臂落码，替换现拒面
（`tick_exec/native/units.rs:97`「体未逐」结构化拒）。写域=unit+0x58＋九域
登记面；深尾段 callee 深体=依赖接口沿留。全程零 REA job、零 War3.exe 启动/
attach、零运行期探针、零新 E-ID。

## 身份与基线

- 开工 HEAD=`2023ac28955a77ea037340c58f2730a7fa730c1c`（fetch 后无新远端提交）。
- 台账 HEAD 末节=R137（JGAP-Q2-W DestroyTrigger）；本窗初认 R138，**E0292-W
  （Force/Rect 对齐窗）先提交保号（65ce2bfd，作业期间入库）→本窗让号
  R139**（收班构造基 HEAD=`c6996e92`）。
- 在途他窗（开工实况）：Force/Rect E0292 对齐窗——**作业期间已提交入库**
  （65ce2bfd/c6996e92=R138 班，全表 1182/109）；收班实况新增两窗在途：
  HUD-W5（game_hud.rs/build_contract.rs/emission.rs/battle_hud_e0333e.rs 等，
  其测试件破编译）与 UANIM-EV4（probe_e0336d 取证脚本）。**本窗对三窗全部
  零触碰**。
- 本窗文件面：`tick_exec/native/units.rs`（臂）＋`tick_exec.rs`（域字段）＋
  `tick_exec/state.rs`（accessor）＋`tests/native_coverage_audit_e0211.rs`
  （期望更新）＋新套件＋任务记录＋共享文档四件（BLOBFILE）。

## 证据 ID 与原始输入

| 来源 | 用途 |
| --- | --- |
| `docs/evidence/e0269.md` L596–598（Q4 逐站＋emu E6＋消费入口句） | 主契约 |
| `docs/evidence/e0269.md` L369–389 补记九（SetUnitOwner 0x6f1f7870 包装形状：双解析门→6f67b5b0(槽字节, flag, 1)） | 包装门契约 |
| `evidence/summaries/jgap-ev-static.txt` §Q4（L345–784，asm 逐站＋[PASS] 8 项＋逐站注记 ①–⑪） | 体级逐站 |
| `evidence/summaries/jgap-ev-emu.txt` E6（L26–32：E6a 同主快路零人口调用+owner 保持；E6b 人口对 旧 0xfffffffd/新 0x3＋终写 0x22） | 位级对拍锚 |
| raw e0211q（out-20261114140437-…-iw92.json，在库纯消费） | FUN_6f67b5b0 体 |
| E-0327 D4.2（e0327.md L133）人口退还原语互证（FUN_6f662960→FUN_6f23dac0） | ⑦ 原语互证 |
| E-0318（unit_field_bits FLAGS_64_FOOD_ACTIVE=0x200/FOOD_MASK=0x300＋type_data food_made/food_used） | flags_64/type 面复用 |

### 复用的产品面（查库命中，零重复取证）

- `adjust_player_food_used(slot, delta)`（tick_exec/access.rs:174）＝FUN_6f23dac0
  产品面（D4.2 同先例 timer_unit.rs:130–132）。
- `unit_attrs.type_data_of(unit_id).food_made/.food_used`（unit_attrs/mod.rs:337,
  710）＝FUN_6f662900/6f662960 产品面（GetUnitFoodMade/Used 同尾跳，q4.rs:275–291）。
- `unit_attrs` UnitAttrRecord.flags_20/flags_60/flags_64（mod.rs:198–218）＝
  CUnit +0x20/+0x60/+0x64 字段面；`record()/record_or_default_mut()`（mod.rs:698–704）。
- UnitRecord.owner（[unit+0x58]）/unit_id（[unit+0x30]）/flags_5c（[unit+0x5c]）/
  class_bits_248（[unit+0x248]）（records.rs:119–178）。
- GetPlayerController 读序（players.rs:283–292：players_state→session_controllers→
  缺省 5）＝③门 `[新玩家+0x268]` 读面。
- state.rs 既有显式输入 accessor 先例：set_unit_flags_5c/set_unit_class_bits。

## 证据契约（写码前定谳；asm 地址序转录，emu E6 对拍）

FUN_6f67b5b0(thiscall ECX=unit; 栈参 new_slot@+8, flag@+0xc, flag3@+0x10; ret 0xc)。
包装（0x6f1f7870，补记九）：unit/player 双解析门→失败静默 void；实参=
(槽字节 [player+0x30], JASS bool flag, **常数 1**)。

1. **①同主快路**（0x6f67b5e3 `cmp esi,edi; je 0x6f67baae`）：new==old→尾
   epilogue，**零副作用零登记**（emu E6a：零人口调用＋owner 保持）。
2. **②双解析**（0x6f67b5f5–612）：FUN_6f1c3200 会话→FUN_6f1c3330 旧槽→旧玩家
   对象、新槽→新玩家对象（产品=槽键读面；引擎 null 解引用面由包装门保证非空
   ＝注记沿留）。
3. **③USER 控制器门**（0x6f67b619）：`[新玩家+0x268]==0`→FUN_6f03f7a0(unit+0x164,旗)
   ＋unit vt+0x98（深体沿留，登记门命中面）。
4. **④选区支**（0x6f67b638）：`[unit+0x20] bit0==0 ∧ [unit+0x5c] bit0x100==0`→
   FUN_6f673200（ecx=0xd0004 选区事件键，edx=旧槽，栈 0/1/1）→FUN_6f662bf0；
   否则 FUN_6f656750（两臂深体沿留，登记支别）。
5. **⑤科技树对偶**（0x6f67b66b）：[unit+0x64] 位门两 else-if 对：
   bit8→FUN_6f23e630(基型,0)@旧主（否则 bit0x10→FUN_6f249350(基型)@旧主）；
   bit1→FUN_6f24d520(基型,0)@新主（否则 bit2→FUN_6f23ddd0(基型)@新主）；
   基型=[unit+0x30]（四 callee 深体沿留，登记支面；else-if 配对机械转录）。
6. **⑤′型别顶替**（0x6f67b6b3）：FUN_6f61be20(1,0,1,1)→FUN_6f46f440 能力记录→
   vt+0x368 门≠0→type=[rec+0xe0]（仅 ⑥⑦⑧ 消费；vt 门=依赖接口沿留，命中面
   =显式输入 `owner_transfer_type_override`）。
7. **⑥food 掩码域·旧主**（0x6f67b6e5，bit0x800）：food=FUN_6f662900(type)→
   [旧主+0x80] 格 −food（32 位回绕）→**无符号**上限维护 [旧主+0x248]=
   max(格,旧值)（jbe 门）。
8. **⑦人口转移**（0x6f67b732/74f）：bit0x200→FUN_6f662960(type)→neg→
   FUN_6f23dac0(−food)@旧主；bit0x100→FUN_6f23dac0(+food)@新主（emu E6b：
   旧 0xfffffffd/新 0x3 位级）。
9. **⑧food 掩码域·新主**（0x6f67b76f，bit0x400）：+0x80 格 +food→同⑥上限维护。
10. **⑨本机槽门**（0x6f67b7b4/7bb）：FUN_6f6ad4e0(unit)（沿留）；`[host+0x28]
    u16==旧槽`（local_slot 显式输入）→[unit+0x248] bit0x10→FUN_6f67ff30(1)、
    bit0x40→FUN_6f680380(1)（臂沿留，登记门面）。
11. **⑩选区集定序**（0x6f67b7f5–820）：FUN_6f039860(host+0x80)≠0 择
    FUN_6f64d6f0/FUN_6f64d660→旧集值；flag3≠0→FUN_6f66b670(旧槽,新槽,型)
    （沿留）。
12. **⑪终写**（0x6f67b83b–8ac）：`[unit+0x58]=新槽`（UnitRecord.owner）→
    FUN_6f03ee00/FUN_6f03f620（+0x164 双挂，沿留）→FUN_6f676620/FUN_6f6aa8e0
    （沿留）→新集值双读→FUN_6f0528b0 f32 差→FUN_6f653170（选区集深链沿留，
    集值未钉=差不可算注记）→FUN_6f1ccf30(host,新槽,本机槽,新==本机旗)（沿留）。
13. **深尾段＝整体依赖接口沿留**（消费入口句口径）：race 门（`[unit+0x30]>>0x18
    ∈['A','Z'] ∧ [unit+0x5c] bit0x40000000==0`→FUN_6f67fa80；门可算臂沿留＝
    不登记不落）、FUN_6f66e5f0/358* 三站、FUN_6f2412c0/FUN_6f6781a0、
    FUN_6f668e40(type)==0xa∧new==0xf→0x80000 位站（门 callee 深体未取＝整站
    沿留）、FUN_6f67fb00 位站、vt+0xb4 站、FUN_6f66ea60 门 0x40000 位站、
    flag2→FUN_6f6a1230、vt+0x1cc 站（包装 flag3=1 恒跳过）、FUN_6f272c50/
    vt+0x194 本机成员站、FUN_6f65dcd0、尾链 FUN_6f633980…FUN_6f6374a0 与
    `[unit+0x5c]&~4` 尾写（体级事实，归深尾段整体沿留＝未决登记）。
    **0xd01a2 事件记录**（0x6f67ba40–ba6d）：{tag 0x6fa4bb2c, 0, key 0xd01a2,
    unit, 旧槽, 新槽} 六字段结构位级在档＝登记面承载；vt+0x10 post 派发体
    ＝沿留（不冒充点火）。

### 产品承载面（新增）

- `OwnerTransferRecord`（native/units.rs 定义，tick_exec.rs re-export）：每次
  跨主转移恰一条（fast path 零登记）；字段=unit/old_slot/new_slot/flag/flag3/
  attach_user_branch/selection_reissue_branch/tech 四支/type_override/
  food_made_old|new_delta/food_used_old|new_delta/local_slot_gate_hit/
  local_arm_bit10|bit40/ownership_event（OwnerChangeEvent）。
- TickExecCore 新字段：`owner_transfers: Vec<OwnerTransferRecord>`、
  `player_food_made_cells/caps: BTreeMap<slot,i32>`（[player+0x80] 格与
  [player+0x248] 上限产品面；写方=会话/运行域沿留＝显式输入缺省 0）、
  `local_slot: Option<i32>`（[host+0x28] u16 显式输入）、
  `owner_transfer_type_override: BTreeMap<unit, i32>`（⑤′ 显式输入）。
- state.rs accessor：owner_transfers()/set_local_slot()/local_slot()/
  player_food_made_cell()/player_food_made_cap()/set_player_food_made_cell()/
  set_player_food_made_cap()/set_owner_transfer_type_override()。

### 明确不做（沿留/未决登记）

- 深尾段全部站（上 13）＝callee 深体沿留；0xd01a2 只承载记录结构不点火。
- `[unit+0x5c]&~4` 尾写：体级事实，归深尾段整体沿留（未决①：待深尾段消费窗）。
- ②双解析的引擎 null 解引用面（`[edi+0x268]` 无门直引）＝包装门保证非空注记。
- ⑩选区集值/FUN_6f653170 差值：FUN_6f64d6f0/660 深体未取＝值未钉，差不可算。
- food 掩码格/上限格的引擎侧写方（会话域）＝显式输入。

## 验收输入/预期（新套件 `battle_unit_owner_e0269`；预期值机械解析自摘要/emu 钉值）

- E1 emu E6a 对拍：同主 SetUnitOwner → owner 保持＋player_states 零变＋
  unit_attrs 记录零建＋owner_transfers 空。
- E2 emu E6b 对拍（SetUnitUseFood(true) 置 0x300＝0x200|0x100，type_data
  food_used=3）：旧槽 food_used −3（GetPlayerState(5) 位级核对）、新槽 +3；
  log 两 delta=−3/+3；终写 owner=新槽。
- E3 摘要 §Q4 [PASS] 行锚：jgap-ev-static.txt 8 条 Q4 PASS 行全在；emu E6
  6 行全在（机械 grep）。
- E4 ⑥⑧：food_made=5、cell/cap 预置（cell=7,cap=7 → 减后 cell=2、cap 保持 7；
  cell=2,cap=2 → 加后 cell=7、cap=7＝无符号 max 维护）；bit0x800/bit0x400 门。
- E5 ⑤ else-if 配对：bit8|bit0x10 同置→仅 bit8 支；bit1|bit2 同置→仅 bit1 支；
  单置各自命中。
- E6 ④：缺省→reissue 支；flags_20 bit0 置→else 支；flags_5c bit0x100 置→else 支。
- E7 ③：SetPlayerController(new,0)→attach_user_branch=true；缺省 controller=5→false。
- E8 ⑨：set_local_slot(旧槽)→门命中＋class_bits bit0x10/bit0x40 臂面；None→未命中。
- E9 ⑤′：override 型 food_used=9→delta ±9（基型 3 不生效）；无 override→基型。
- E10 0xd01a2 记录：tag/key/unit/old/new 六字段逐位断言。
- E11 包装门：未知单位/未知玩家句柄→静默 void＋零登记零写；fast path 优先于
  ④–⑨（同主带旗零副作用）。
- E12 NATIVE_TABLE SetUnitOwner fn_va=0x6f1f7870 锚＋native_coverage_audit
  期望更新（SetUnitOwner ArmedReject→ArmedOk；全表=R138 班 1182/109 基上
  本刀 +1/−1）。

## 同域回归清单（聚焦口径）

jass_tick_exec_e0211_e0231（在途他窗件，只跑不改）、native_coverage_audit_e0211、
battle_unit_attrs_e0318、battle_player_trig_geom_e0327、melee_closure_audit_e0269、
jass_trigger_e0211。cargo check -p war3 --all-targets；触及件 rustfmt。
**全量未跑（多窗口令 2026-12-05）**。

## 未决项

1. 深尾段整体（race 门臂/0x80000·0x40000 位站门 callee/0xd01a2 post 派发/vt
   三站/尾链含 `[unit+0x5c]&~4` 尾写）＝依赖接口沿留，归后续深尾段消费窗。
2. ⑩选区集值与 FUN_6f653170 差值：FUN_6f64d6f0/660 深体未取。
3. [host+0x28] u16 与 [host+0x80] AGILE 格双载体恒等未单证＝产品单源
   local_slot（⑩门本身在深尾段沿留，不消费）。
4. food 掩码格 [player+0x80]/上限格 [player+0x248] 的引擎写方（创建/会话域）
   未取证＝显式输入缺省 0。
5. ②双解析 null 面（引擎无门直引）＝包装门保证非空注记，产品不建 null 臂。

## 实现范围

见上「产品承载面」；不改 trigger_host/tick_exec 既有臂行为（SetUnitOwner 单臂
替换）；不改 records.rs/collections.rs 等在途件。

## 验证结果

（以下为实跑输出；混合树基=E0292-W R138 已入库（c6996e92）＋HUD-W5/UANIM-EV4
两窗在途。**聚焦口径，全量未跑（多窗口令 2026-12-05）**。）

- 新套件 `battle_unit_owner_e0269`：**10 passed; 0 failed**（e0269q4_evidence_
  anchors／emu_e6a_same_owner_fast_path／emu_e6b_cross_owner_food_used_bit_
  level／food_made_mask_cell_and_unsigned_cap／tech_tree_else_if_pairs／
  selection_branch_gates／attach_user_controller_gate／local_slot_gate_and_
  arms／type_override_face／wrapper_gates_silent_void_and_fast_path_precedence）。
  首跑即绿；emu 钉值机械解析（引号/等号语境 hex token，u32 回绕读法）全过
  ＝E6b 旧 delta=−3（0xfffffffd）/新 +3/终写 0x22 三钉位级对拍成立。
- 同域回归：native_coverage_audit_e0211 **15/15**（空参分类 SetUnitOwner
  ArmedReject→ArmedOk；全表实测 **1183/108/0/0/0**＝R138 班 1182/109 基上
  +1/−1，零他窗同期落码混入——E0292-W 已在 R138 班计 +2/−2）＋
  battle_unit_attrs_e0318 **7/7**＋battle_player_trig_geom_e0327 **7/7**＋
  melee_closure_audit_e0269 **1/1**＋jass_trigger_e0211 **9/9**＋
  jass_tick_exec_e0211_e0231 **20/20**＋battle_boolexpr_e0211 **80/80**＋
  evidence_index_format **5/5**。
- `cargo check -p war3` EXIT=0，触及件零警告（units.rs 既有 `drop(rec)`
  死释放警告顺修＝行为等价、borrow 自然终结）；`cargo check -p war3
  --all-targets` EXIT=101＝**他窗 HUD-W5 在途件 battle_hud_e0333e.rs 破编译**
  （E0593/E0594/E0599）——非本窗文件零触碰不代修，如实登记；本窗测试件与
  lib 全部可编译（--test 单套件构建全过）。
- rustfmt：六触及件（units.rs/tick_exec.rs/state.rs/native.rs/
  native_coverage_audit_e0211.rs/battle_unit_owner_e0269.rs）`rustfmt
  --edition 2021 --check` 全 clean；tick_exec.rs 工作树 CRLF 归一后按检出形
  恢复（742 CRLF 行，i/lf 基不变）。
- 共享文档：e0269.md 消费注记直列（工作树纯 CRLF 一致，667 行零 LF 混入）；
  EVIDENCE/TRACKS/台账三件 BLOBFILE 自 HEAD=c6996e92 字节构造（锚唯一预验：
  EVIDENCE 单行替换行数 0 增、TRACKS 内联前置行数 0 增、台账 R139 节 +8 行）。
