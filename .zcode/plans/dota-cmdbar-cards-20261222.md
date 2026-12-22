# CMD-CARD-W 任务记录（通用命令卡生成及显示系统，2026-12-22）

窗口代号：CMD-CARD-W（任务书直派：对局通用命令卡生成及显示系统；优先解决开局能量圈和非酒馆单位缺少命令按钮的问题）。

## 目标

现有客户端 `bin/game_client/command_card.rs::bind` 经 `sell_ability_for_entity`
单一来源绑定命令卡，无销售能力对象（能量圈/普通单位/英雄/建筑）整路径早退。
本窗建立通用命令卡来源：真实选中实体 → 单位能力列表（uabi/heroAbilList）→
能力按钮域（图标/按钮位/热键/等级/法力/冷却/订单）→ 十二格计划 → 绑定/
图标/点击/热键/悬停贯通；销售格恒胜（酒馆英雄销售能力不得被通用刷新覆盖）。

## 证据 ID 与查库命中（零新 REA job；开工哈希核验 War3.exe `487622df…`/
Game.dll `e04d1716…` 与 EVIDENCE 登记一致）

- **E-0333**（对局 HUD 深层四问；CMD-BAR-EV2–EV13 增补链）：
  - CMD-BAR-EV3：CCommandBar ctor 全形＝4 列×3 行十二格（宽 0x3e32b021/
    高 0x3e041894/BR 锚 8）＋CCommandButton ctor＋`[btn+0x90]`/`[+0x190]`
    ——`game_hud/selection.rs` `COMMAND_CELLS`/`command_cell_rects`/
    `bind_command_cells` 既有单源复用；
  - CMD-BAR-EV7/R467/R518/R526：装配驱动链五环（选中→总控→sink 表→脏
    计数→按钮内容重算）＋发射核/发射编排——内容装配「能力枚举」环＝
    R423 沿留①（本窗为**数据面等价承载**，枚举真值序沿留）；
  - 增补（空选清理 2026-12-17）：`FUN_6f38f300` 十二格清理＝换选沿清理
    契约（`HudRuntime::clear_command_cells` 既有）。
- **E-0335**（对局输入与命令链）：CAbilityButton 事件臂合同（按下/释放
  锁存 `[+0x20]&0x80`）；HOTKEYTRIG-EV/R601④：热键→12 可见卡槽 `[+0x5ac]`
  热键域线性比对→子分派直派发；命令对象布局 `{+0x15 槽,+0x18 flags,
  +0x1c 订单 id,+0x28/+0x2c 坐标}`＝订单 id 域在档锚。
- **E-0310**（非攻击技能与施法链）：`CAbilityDefData` stride-0x68＋
  `AbilityDataSlk::build_defs`／`AbilityMetaDataSlk`（748 行 26 列）；
  **`ORDER_TABLE` 348 条**（0x6f46a570 真字节）＝订单名→id 单源；
  **`KNOWN_FLAG_SITES` 33 条真字节旗标**＝订单形状 bit1(0x2=POINT) 单源；
  `OrderTypeTable`「首次注册者胜」＝同格冲突裁决同形承载；`Unit_AddAbility_core`
  头插容器＝运行期能力面单源。
- **E-0229**（SLK/Database 对象数据域）：CAbilityDB 0x6f6bf400=
  `Units\AbilityData` 键 `alias`；AbilityMetaData 装载器 FUN_6f6bf480
  （事实W-1 九基名串）；MetaData 驱动 machinery＝objdb 单源复用。
- **E-0308**（英雄系统）：技能学习（SelectHeroSkill→等级；未学不上卡）
  ＝heroAbilList 运行期等级门语义。
- **E-0323**（OPENING-A）＋R530/R532：酒馆售表/图标链沿守（销售格恒胜）。
- **E-0252**（任务书列）：检索确认＝地形纹理链域（非本面）——如实登记
  零消费。
- **语料机械读数**（`.local/cmdcard-w` 提取带；Python 探针，零 attach）：
  - `UnitAbilities.slk`（MetaData `uabi`Y89→abilList/`uhab`Y91→heroAbilList
    映射；UnitAbilities 带）真档行值：**ncop＝9 能力**（`A14J,Asud,
    A0K5,A14C,A14D,A0HU,A0HX,A04R,Avul`——地图包行；首探针误读安装带
    提取件单格得 `Avul` 单值＝勘正）、hfoo=`Adef,Aihn`、
    Hmbr abil=`AInv`+hero=`AHtc,AHtb,AHbh,AHav`、n008=`Asud,Ane2,Avul`；
  - `AbilityMetaData.slk`（安装 War3Patch 216,026B）字段域真档读数：
    `aart`→Profile/Art、`abpx`/`abpy`→Profile/Buttonpos（index 0/1，
    maxVal 3/2）、`ahky`→Profile/Hotkey、`atp1`→Profile/Tip（repeat 3）、
    `aub1`→Profile/**Ubertip**、`aut1`→Profile/Untip、`anam`→Profile/Name、
    `aord`→Profile/Order、`alev`→AbilityData/levels、`amcs`→Cost（级后缀
    列 Cost1..4）、`acdn`→Cool、`atar`→targs；
  - **地图覆盖带＝alias 键行胜出（负证定形）**：DotA 包自嵌
    AbilityData.slk 1,247,984B/4,374 行 **缺 `AHtc` X1 alias 行**（包内
    `K"AHtc"` 全为 X2 code 引用）而 DotA 英雄 heroAbilList 恒用标准
    AHtc id——整档替换语义下 AHtc 面全失＝负证 ⇒ 覆盖带（行在档=行胜
    出，缺行回落安装带）；AHtb 双档行值互异（安装 3 级/75/9 vs 地图
    4 级/140/8）＝行级覆写正证；包无 `Units\AbilityMetaData.slk`（恒
    安装生效链）；
  - 能力 Profile txt 八族（Common/Campaign/Item/Human/Orc/NightElf/
    Undead/Neutral 各 Func+Strings）安装链全在档＋地图包覆盖档（DotA
    Human Func 105,964B/Strings 222,816B 等）；节真值：[Adef] Art=
    BTNDefend.blp/Buttonpos=0,2/Order=defend/Strings Hotkey=D；
    [AHtc] Art=BTNThunderclap.blp/Buttonpos=1,2/Order=thunderclap/
    Hotkey=C；[AIat] 有 Art 无 Buttonpos＝不显；内置命令（Amov/Aatk/
    Astp/Ahld/Apat）**全带无 Art/Buttonpos 节**＝引擎内置常量域真档
    缺席读数（零语料可造——零硬编码，登记沿留）；
  - `CustomAbilityFunc.txt`/裸名 `AbilityFunc.txt` 安装链与地图包均缺
    ＝真档缺席，不入带列。

## 实现范围（全数据面；零视觉判读零假图标零写死按钮列表）

1. **能力对象数据面** `crates/war3/src/objability.rs`（新）：
   `AbilityObjDb::load_effective`（安装带＋地图 alias 覆盖带＋
   AbilityMetaData）、`standard_field`/`standard_field_level`（级后缀
   列）、`profile_field`（Profile txt＋MetaData index 引号感知逗号拆
   分＋alias→code 节回落）、`card_fields`（按钮域一次解析）、
   `load_ability_profile`（Func/Strings 八族安装链＋地图包 merge）；
   `lexical_value` objdb pub(crate) 单源复用。
2. **命令卡计划面** `crates/war3/src/game_hud/cmdbar_cards.rs`（新）：
   `plan_generic_cells`（uabi→heroAbilList→运行期新增三源序；showable
   门＝图标在∧按钮位 4×3 域内；学习门＝heroAbilList 运行期等级>0；
   隐藏位门；销售占格恒胜；同格首者胜）；`CardCell::{Sell,Ability}`/
   `CardAbility{art,hotkey,order_id,point_order,levels,level,cost,
   cooldown,source}`；`order_id_from_name`（ORDER_TABLE 单源）；订单
   形状＝KNOWN_FLAG_SITES bit1 单源（未注册＝None 不派发）。
3. **运行期能力投影** `world_state.rs`：`UnitAbilityFace{id,level,
   hidden}`＋`unit_abilities_face`（spell_abilities 活记录现算）＋
   `WorldStateSnapshot.selected_unit_abilities`（`selected_unit_vitals`
   同窗供域先例；`world_entry::world_state` 投影接线）。
4. **链数据面** `world_entry.rs`：`set_ability_db`/`ability_db`/
   `set_ability_profile`/`ability_profile` 供给面。
5. **bin 接线**（`bin/game_client/`）：
   - `command_card.rs`：`bind` 通用化（销售格先行＋通用计划、无销售
     能力不再早退；返回 (bound, plan)）；`append_icons` 按计划条目
     图标（能力 aart/销售 Art；缺＝DefaultButton 兜底链沿守）；
     `install_ability_tables`（能力数据面装载＋结构化行）；
   - `world_build.rs`：能力数据面装载接线（install_costs 后）；
   - `windowed.rs`：`command_plan` 帧持存；点击分发（Sell→购买链沿
     守；Ability→`run_command_ability`：点单武装待目标态/立即直发
     `UnitOrder::Basic`〔0x10·订单 id 域 [+0x1c]〕/形状未证结构化不
     派发）；`consume_pending_order`（待目标态世界左键取点下发；
     `mat4_inverse`+`camstate::unproject_ground`＝显式产品推导非引擎
     转录；换选核符失效）；热键计划分发（能力 ahky 直对/销售沿
     cmd_tooltip 链）；tooltip 计划分发（能力格=
     `build_ability_tip_frame`）；
   - `cmd_tooltip.rs`：`CommandTipData.ability_profile`（八族并档）＋
     `ability_tip_text`（Name/Tip 级 0/Ubertip 级 0/Hotkey；TRIGSTR
     展开沿守）＋`build_ability_tip_frame`（帧形同源；费用格=零——
     能力法力成本行绑定体未转录＝沿留）。

## 冲突裁决（任务令五）

- 销售格恒胜（bind 先放售表格、通用计划按 occupied 跳过）——真档
  n008 世界链测试锁（dota_lane_tavern_sell_cells_survive）。
- 通用能力源序 abilList→heroAbilList→运行期新增，同格首者胜
  （OrderTypeTable「首次注册者胜」同形承载）。
- 技能菜单（学习面板）/物品命令（背包 6 格）/内置命令按钮面（引擎
  常量域）＝不入本面（沿留登记，不伪造）。

## 验证结果（定向套件实际输出；全量未跑〔多窗口令〕）

- 新套件 `crates/war3/tests/dota_cmdbar_cards_r655.rs` **10/10**
  （语料真档钉：覆盖带语义〔AHtb 双档互异覆写/AHtc 安装回落/A06M
  覆盖带胜/Adef targs 级列·`dims()` 行列语义钉〕＋按钮域真值〔Adef/
  AHtc/Avul/AInv/AIat 无按钮位〕＋订单 id/形状钉〔KNOWN_FLAG_SITES
  单源·bash 不在 348 表＝零订单如实〕＋Ubertip 级 0 拆＋hfoo Adef
  单钮＋**ncop 能量圈五钮真集**（真档 abilList 9 能力勘正后——首探针
  误读安装带提取件单格得 `Avul` 单值，地图包行真档复读勘正；按钮域
  在档五钮＝A14D Pickup/A14C Drop/A0K5 Disassemble/A0HU Leaver
  Freeze/A0HX Leaver Unfreeze，格 8/9/10/7/11，Hotkey A/D/B/Z/U，订单
  0xD0117/0xD0116/0xD0265/0xD007F/0xD0080）＋Hmbr 学习门/四钮格位
  8/9/10/11/热键 T/C/None/V〔AHav=V DotA 覆写真档〕/订单
  0xD007F/0xD0080/None〔bash 不在表〕/0xD0076/销售占格恒胜＋运行期
  新增 AIbk blink=0xD022D＋**dota_lane 能量圈六钮世界链**（＋脚本
  运行期新增 A141 Glyph (3,0)/F/coldarrows=0xD0114＝RuntimeAdded 源
  贯通）＋酒馆售表 12 项恒胜＋通用段数据面 Ane2 (0,0) 单钮真档）
  ——期望全自语料直读＋独立推导，非实现输出。
- 同域回归十五套件 **126/126 全绿**：cmdbar_sell_art_r532 3/
  dota_cmdbar_interact_r650 9/battle_hud_selinfo_e0333 13/
  hud_selection_state_e0333 3/objdb_e0229 4/world_state_e0212_e0229_e0231 5/
  battle_hud_e0333 30/e0333m 16/e0333n 9/battle_hud_cmdbar_assembly_r467 4/
  emit_chain_r517 5/emit_core_r519 5/emit3_r525 4/portrait_face_r654 12/
  hud_console_layout_e0209_e0333 5〔TMP 子目录配方〕＋
  evidence_index_format 6/6（EVIDENCE.md 触及加跑）。
- cargo check：lib/bin isolated-target 绿；主 target LNK1104＝
  rust-analyzer-proc-macro-srv 锁 document_features.dll（环境类阻塞
  如实·isolated CARGO_TARGET_DIR 配方验证，零行为差异）。
- rustfmt：触及件 CLEAN；rustfmt 全树递归事故实录＝自 lib.rs 触发
  递归把 game_hud.rs（CRLF 档）整档翻 LF＋foreign 13 件重排——foreign
  件全量 `git checkout --` 复原（零他窗内容损伤·git status 复核），
  game_hud.rs/world_build.rs 行尾保真字节手术复原重插（恰行差断言：
  game_hud.rs +4 CR 884 守恒/world_build.rs +3）。

## 未决项（沿留）

1. **订单形状**：未注册订单（DotA 英雄技能 0xD0080 等）＝引擎
   vt+0x308 取值器域（E-0335 U-S7 沿留）——形状未证不派发（结构化
   行 `outcome=shape-unknown`）；取证窗补 KNOWN_FLAG_SITES 族后即通。
2. **内置命令按钮面**（move/stop/hold/attack/patrol/build/学习面板/
   取消）：订单 id/旗标已入库（E-0310 KNOWN_FLAG_SITES），按钮
   Art/位置/热键＝引擎常量域（语料全带缺席＝真档读数）——取证窗
   （按钮内容写边四消费体 own-body／RegisterButtons 站 a7 串域）
   后接线，零硬编码。
3. **能力枚举主链真值序**：R423 沿留①（引擎选中→bar→能力枚举→按钮
   内容）own-body 未转录——本面数据面等价承载；同格冲突真值序沿留。
4. **Profile 多档叠加真值装载序**（安装八族序＋地图包相对序）与
   alias→code 节回落序＝显式声明承载（DotA 语料跨档键级实测无交集
   /alias 节优先）；引擎 profile 查取体体级沿留。
5. **能力域地图修改面**（war3map.w3a）不入 objability 本面（E-0310
   装载链域）；行内格级 merge vs 行级替换真值序沿留。
6. **技能菜单/物品栏交互**（E-0309 AInv 6 格/物品使用按钮）、目标
   单位型订单（0x12–0x15 TargetImage 族）、能力法力成本 tooltip 成
   本行绑定体＝沿留。
7. **目标选择光标域**（待目标态十字光标皮肤切换）＝光标域沿留；
   本窗订单态只承载状态机。
8. RunPage 绿窗口径：lib `lexical_value` pub(crate) 化（单源复用）；
   `world_state::assemble` 新字段恒空面缺省（选择未选＝空）。

## 账目（提交清单）

- crates/war3/src/objability.rs（新）＋lib.rs（模块声明）＋objdb.rs
  （lexical_value pub(crate)）；
- crates/war3/src/game_hud/cmdbar_cards.rs（新）＋game_hud.rs（声明）；
- crates/war3/src/world_state.rs＋world_entry.rs＋world_entry/script.rs
  （运行期投影＋链数据面）；
- crates/war3/src/bin/game_client/{command_card,windowed,world_build,
  cmd_tooltip}.rs；
- crates/war3/tests/dota_cmdbar_cards_r655.rs（新套件）；
- docs/evidence/e0333.md（消费注记二十九＋索引行迁移节）＋
  docs/EVIDENCE.md（E-0333 行两格）＋docs/tracks/tr-battle.md（前沿
  R655 置顶）＋.zcode/plans/battle-parity-ledger.md（R655 节）＋
  本任务记录。
