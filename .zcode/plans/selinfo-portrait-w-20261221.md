# SELINFO-PORTRAIT-W 任务记录（2026-12-21）

写码窗：对局选中单位的信息显示与肖像系统（选集信息面·肖像读数面·信息栏文本发射）。
基点：开工 fetch 后 HEAD=dec352c3d（R649 CONSOLE-LAYOUT-W，本地领先 origin/main=77cd207d7——
他窗未推提交，按形态⑰/⑱ 口径在其上开发，不推送不代推）。哨兵开工跑 clean。

## 目标

1. 审计完整选择链：世界点击→本地玩家→选中实体→单位类型/对象数据→HUD SelectionView→绘制提交。
2. 多对象类型信息显示（空选/普通/英雄/建筑/酒馆/CoP/多选/所有权）。
3. 单位信息区（名称/等级/HP·MP/攻防/无敌/三围/状态）。
4. 肖像区域动态内容（读数/路径解析/模型沿留）。
5. 文字显示（中英名称/字体字号色/自定义串/覆盖优先级）。

## 证据登记（全部查库命中，零新 REA job）

| 面 | 证据 | 消费 |
|---|---|---|
| 肖像 SetUnit 门序/双条刷新核/HP 色段 | E-0333 Q3①②③＋增补（HUD-EV4）Q7/D1（H16–H18） | 既有 `portrait.rs`/`portrait/bars.rs` 原样复用 |
| Detail 索引/切换/外观查表 | E-0333 Q3④⑤（H19–H21） | 既有 `selection.rs`/`portrait::switch_detail` |
| 空选信息栏清理/遮盖帧 | E-0333 增补（空选的底部信息栏与命令卡清理，2026-12-17） | 既有（本窗不动） |
| 信息栏几何单源/CInfoBar 宿主 | E-0264 ctor 补读＋R649 消费注记二十六 | `selection::INFO_BAR_*`/`info_bar_rect` 复用 |
| 肖像双条几何（懒建锚/宽高/底色/宽门/字体链） | E-0333 增补（HUD-EV4）Q7（LAZY_* 常量已落 `bars.rs`） | 本窗发射 quad 复用常量 |
| 单位数据字段 fourCC→带→列映射 | **UnitMetaData.slk（War3Patch 生效档，原版文件解析）**：unam/upro→Profile；uhpm/ulev/ubdg(=isbldg)/udef/udty/ustr/uagi/uint/ustp/uagp/uinp/upra/umpi/umpm/ufma/ufoo→UnitBalance；ua1d/ua1s/ua1b/ua1t/uwu1/uaen→UnitWeapons；uarm→UnitUI | 本窗 `objdb` 查询面（通用 fourCC 驱动，非 DotA 硬编码） |
| 带文件地图覆盖 | E-0323 OPENING-A B（`unitui_for_map` 先例：地图档在档=整档替换，缺=安装档） | 本窗 `UnitObjDb::load_effective` 推广到六带 |
| Profile 串带 txt（地图覆写安装） | 真档读数：地图内嵌 Units\*Strings.txt（Human 99,993B 含 [Hmbr] Name="Lord of Olympus"、[ncop] Name=Circle of Power）；安装链 *Strings.txt（zh-CN）；objtxt merge 先例（R532 后表覆写） | 本窗扩展 txt 合入（Strings+Func 同表异键） |
| 英雄三围/等级/无敌 | E-0308（HeroState/get_hero_str/agi/int＝total=base+trunc(lv×plus)）；E-0318 U4（SetUnitInvulnerable→record.invulnerable）/U6（GetUnitLevel hero_class=首字节大写∧非幻影） | `world_runtime::hero::attrs`/`unit_attrs` 原样复用 |
| 字号链 | E-0334（[FontHeights]）；**UI\MiscUI.txt（War3Patch 6,348B）[FontHeights] PortraitStats=0.011**（真档读数） | `font::misc_ui::MiscUiFace::font_height("PortraitStats")` |
| 信息栏 FDF 文本帧/模板 | **SimpleInfoPanel.fdf（war3.mpq 生效档 15,508B，原版资源解析）**：SimpleNameValue(Title 0.013 白)/SimpleClassValue/IconDamage/IconArmor/IconHero 三围标签值/BuildingDetail 名+描述+BuildTimeIndicator/CargoDetail/ItemDetail/DestructableDetail 无名帧 | 帧矩形走 `LayoutSolver` 解析（W4 辅助函数）；模板字号/色常量入档钉 |
| 本地化键 | COLON_DAMAGE=攻击力：/COLON_STRENGTH=力量：/COLON_AGILITY=敏捷度：/COLON_INTELLECT=智力：/COLON_FOOD=食物：/COLON_GOLD=黄金：（InfoPanelStrings.fdf 回退表）；COLON_ARMOR=护甲：/COLON_RANK=等级：（GlobalStrings.fdf 主表）——E-0246 双表语义 | 既有 `glue::getstr::GetStringTables`（l10n 主表+回退表已在 windowed 装载） |
| 选择链（点击拾取/写选集/空选清除） | E-0335 Q4 产品接线（R351 同窗先例）/E-0262/E-0328 | 既有 `world_entry::pick`/`select_entity`/`clear_selection` 原样复用 |

## 语料机械读数（原版文件解析，值面钉）

- 地图 UnitBalance（603,499B）行值：`Hmbr` HP=150/level=5/STR=19/AGI=11/INT=20/plus 2.3/1.2/2.7/Primary=INT/def=1(defType=hero)；`n008` isbldg=1/HP=150000/type=Mechanical,neutral；`ncop` isbldg=1/HP=150000/**manaN=-1000000（负上限→MP 条缺席门同源）**/type=ancient,standon；`hfoo` HP=420/def=2/level=2/fused=2。
- 地图 UnitUI：`ncop` file=buildings\other\CircleOfPower\CircleOfPower；`Hmbr` file=units\human\Muradin\Muradin。
- 元数据四带字段清单（UnitData/UnitUI/UnitBalance/UnitWeapons/Profile）见上表。

## 实现范围（认领）

- `objdb.rs`：`UnitObjDb::load_effective(chain, map)`（六带逐档：地图 `Units\<带>.slk` 在档=整档替换〔`unitui_for_map` 先例推广〕）＋`field_with_profile(obj_id, fourcc, txt)`（MetaData 驱动通用查询：Profile 带=txt 表查取，SLK 带=格读）。
- `world_state.rs`：`UnitRuntimeFace`（invulnerable/name_override/hero{level,str,agi,int,primary}）＋快照 `selected_unit_attrs`（先例=`selected_unit_vitals`）；`world_entry::world_state` 投影。
- `game_hud/data.rs`：`SelectedEntityFace` 增 `obj: Option<UnitObjFields>`/`attrs: Option<UnitRuntimeFace>`；`world_data` 投影。
- `game_hud/selection.rs`：`classify` 升级（isbldg→Building；英雄域）；`SelectionView` 增 `info: UnitInfoView`（名称/等级/三围/攻防/食物/无敌/所有权）。
- `game_hud/selection_info.rs`（新）：信息视图投影（纯函数）＋文本行编排（FDF 模板字号/色）＋肖像双条文本 quad（bars.rs 几何常量单源）。
- `render/frameui/walk.rs`：公开按名解帧矩形辅助（LayoutSolver 单源包装，零布局数学复制）。
- bin 接线：`command_card::install_sell_tables` 合入 Strings txt（地图覆写安装）；`world_build` 换 `load_effective`＋链供 `Arc<UnitObjDb>`；windowed emit 块追加信息栏文本发射（PortraitStats 字号自 MiscUiFace）。

## 显式未决（不猜不落）

1. **肖像模型外观内容**：`portraitModelPath` 外观定义查表本体已证（H21）但其**值源（FourccUiDefCache 装载源）全库零在档**——Units 族六带/MetaData/Func+Strings txt 全无 portrait 列（本窗全档扫描实证）；单位侧无 portrait 字段（E-0249 L54 仅 DestructableData 有 Portrait 列）。模型内容继续缺席（R649 沿留③继承），登记证据空洞。
2. Detail 文本**帧槽写方**（名称/属性→帧字段映射）未取证（E-0333 Q3⑥ 线索级不进契约；data.rs UNIT_PANEL_PENDING ②）——本窗按产品等价发射承载（`command_cell_quads`/`upper_button_text` 先例同型：FDF 帧矩形×模板字号色直发 quad，不冒充引擎调用序）。
3. 状态效果图标/buff 图标：全库无图标槽证据面——缺席不猜。
4. 等级条（SimpleHeroLevelBar）XP 数值绑定：xp 三函数显式输入域（statusbar.rs 在档）——本窗不绑 XP 值。
5. SimpleInfoPanelIcon* 五图标帧父域/几何未取证（R649 沿留①）——帧矩形走 LayoutSolver 从 FDF 定义解析（定义树在档），帧图标纹理挂载沿留。
6. TRIGSTR 串引用（wts 链）：DotA Strings 值面全字面（本窗抽查），TRIGSTR 换链沿留（e0229 沿留维持）。
7. 建筑类 Detail（Building）FDF 帧 SimpleBuildingNameValue/Description 发射同 Unit 域；SimpleBuildTimeIndicator 进度域＝statusbar 显式输入域（沿留）。
8. 无敌状态屏上表达（原版无敌单位面板文本/图标差异）：无证据面——`UnitRuntimeFace.invulnerable` 数据透出，屏上不伪造差异。

## 复用清单

`world_entry::pick`/`select_entity`、`SelectionModel`、`script_units_face`、`selected_unit_vitals` 投影先例、`portrait::bars`（读数+常量）、`selection::info_bar_rect`、`emission::anchor_point_px/rect_from_point/argb_to_rgba`、`glue::getstr`、`font::misc_ui::MiscUiFace`、`objtxt::TxtObjectTable`、`objdb::UnitObjDb/EffectChain`、`text_markup_quads_e0224_anchored`、`LayoutSolver`、`AtlasGlyphProvider`、`command_card` 表装载先例。

## 验证计划（定向；全量未跑〔多窗口令〕）

新套件 `battle_hud_selinfo_e0333`（语料直读钉值：MetaData 映射/行值/FDF 模板/条几何；发射布局位型）＋同域回归 `hud_selection_state_e0333`/`battle_hud_e0333*`/`hud_console_layout_e0209_e0333`/`game_hud_render`＋`cargo check -p war3 --all-targets`＋触及文件 rustfmt。

## 进度

- [x] 强制入口阅读＋证据检索＋语料字段面核查
- [x] 任务记录建档
- [x] W1 objdb `load_effective`/`field_with_profile`＋新 `objinfo.rs`
- [x] W2 world_state `UnitRuntimeFace`/`selected_unit_attrs`/`selected_obj_fields`＋链供给
- [x] W3 data.rs face 扩展＋classify isbldg 升级＋`selection_info.rs` 视图/发射计划
- [x] W4 `resolve_frame_rect_px_xy`（walk.rs 真布局解算器单源）＋`selection_info_quads` 发射面
- [x] W5 bin 接线（Strings 合入/load_effective/set_unit_obj_db/emit 块）
- [x] 新套件 `battle_hud_selinfo_e0333` **13/13**（语料直读钉值＋台架世界面贯通）
- [ ] 同域回归补跑（bin 测试目标被 DOTA-CMDBAR-INTERACT-W 在途窗临时破编译——cmd_data 字段/command_hover 半成品＝他窗文件面；battle_hud_e0333 系等其收口后补跑）
- [ ] 收口登记（消费注记二十七/EVIDENCE 行/tr-battle 前沿行/台账 R650/提交）

## 班中观察（如实）

- **他窗同 bin 目标在途**：DOTA-CMDBAR-INTERACT-W（cmd_tooltip.rs/cmd_prices.rs 新件＋main.rs/windowed.rs/world_build.rs 在途编辑）与本窗共享 windowed.rs/world_build.rs——本窗改动与其在途增量在盘面共存（各自 hunks 无重叠行）；提交时按 COLLABORATION 通道 B 自 HEAD blob 构造仅含本窗增量的 blob（PATH=blobfile 等号形）。
- **MetaData 键形勘正候选**：`MetaTable::by_id` 键＝ID 串字节 **LE** u32（objdb `MetaTable::load` 在档）——与 `UnitRecord::unit_id` 的 BE fourCC 互为字节反转；本窗 `objinfo::cc` 按 LE 承载（两域键形不同＝在档事实，登记非勘误）。
- **`uaen` weapsOn＝attackBits 型**：MetaData type 列非 int——objdb `lexical_value` Str 承载；本窗 `as_bits_i32` 数值前缀宽容读（消费注记登记）。
- **DotA Profile 串值带对称引号**（`Name="Lord of Olympus"` 真档读数）：objtxt 原样承载维持；本窗 `objinfo::unquote` 对称剥离（ini 惯例承载，引擎引号语义深证＝沿留登记）。
- **语料档形态**：SimpleInfoPanel.fdf 生效档=war3.mpq 11 顶层帧（frames.rs 注册表 12 帧含 SimpleInfoPanelDestructableDetail——当前语料 War3xLocal 无此档/帧＝绑定失败面，既有承载如实；Destructable 类名帧缺席随此）。
