# SELINFO-PORTRAIT-FACE-W 任务记录（battle 台账 R654·2026-12-22）

号位：R651 占＝DOTA-CMDBAR-INTERACT-W（tr-battle 前沿行顶行）；R652 占＝
MINIMAP-RUNTIME-W（8757e7f22 提交消息，`git log --all --grep=R652` 实证）；
首取 R653 后班中撞 CONSOLE-FINAL-AUDIT-W 46c39c246（其「R653」提交先落库）＝
按先落库改号配方改取 R654（落库前现读台账/前沿行/提交消息三面核零占用）。

任务书：对局选中单位的动态肖像、信息面板、属性、生命魔法条及状态内容。
窗口定位：肖像及中央单位信息区域内容（底部框架/命令卡/小地图/顶栏不碰）。
基点：本地 HEAD `c8f190be0`（origin/main `c929f27d7` + 四笔未推本地提交，fetch 核对）。
基准哈希开工核对：War3.exe `487622df…e0f2`、Game.dll `e04d1716…0c3a`（与 docs/EVIDENCE.md 一致）。
纯消费零新 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读；全量未跑（多窗口令）。

## 一、证据契约（开工查库定谳；全部既有 E-ID）

| 面 | 证据锚 | 定谳内容 |
|---|---|---|
| 肖像 SetUnit 门序 | E-0333 Q3①（H18）＋增补 Q-B C6 | `FUN_6f3bd260`：忙位→空参→解析空→标签 `'lga+'`→`[对象+0x20]`→隐位（`[wrapper+0x5c]&0x100` ⇒ 清肖像）→变体键（`'PnUA'+0xa8` 覆盖缺省 `[wrapper+0x30]`）→去抖（`[+0x238]`==wrapper ∧ `[+0x23c]`==类型键 ⇒ 跳重装）→重装与上色链→尾段（换对象/类型键/双条刷新/HP·MP 条显隐/回调挂接）→出口引用 −1 归零析构。产品模型 `portrait::set_unit`（HUD-W 已落码） |
| 装载链 | E-0333 增补 Q-B C6（`portrait::load_chain`） | `FUN_6f3b2ce0` 九步；**路径 0 ⇒ 全静**（零装载零释放） |
| 肖像模型路径源 | E-0333 Q3⑤（H21）＋e0333 消费注记二十七① | `FUN_6f324cd0(类型键)`＝`[节点+0x38]`（'portraitModelPath'）；**值源全库零在档**（本窗复读 `.local/selinfo` 提取带：UnitUI/UnitData/UnitMetaData 全档 grep `portrait` 零命中）⇒ 1.27 语料单位路径恒 0 ⇒ 装载链全静。DestructableData 带 Portrait 列（E-0249 L54）＝造物族才有值 |
| 双条懒建与几何 | E-0333 增补 HUD-EV4 Q7（D1；`portrait::bars`） | 单块双条；锚 slot0↔父 `[CGameUI+0x428]` slot6 偏移 (0.214375, 0.0283 HP/0.01375 MP)；宽 0.078125；高 0x3c428f5c；底色 HP `0xff23cd00`/MP `0xffc3dbff`；材质旗 0xee000000 族；文本 `"%u / %u"`；宽门 0.078125 恰等保留；HP 文本色=刷新路色段；MP 刷新路零色写（K8）恒懒建底色 |
| 条显隐门 | E-0333 Q3①尾段 | HP 帧 `[+0x240]`：存活 ∧ `[wrapper+0x20]&8` ⇒ 隐否则显；MP 帧 `[+0x244]`：`FUN_6f03ae60(wrapper+0xb8)`>0 ⇒ 显否则隐（=法力上限门；ncop manaN=−1000000 真档 ⇒ 隐） |
| 生命比例/色段 | E-0333 Q3②③（H16/H17） | `FUN_6f398ff0` 安全除（非 IEEE）；色段 0.6/0.3 断点 cvttss2si 低 8 位——产品 `portrait::{life_frac,hp_color}` 已落码 |
| Detail 索引/切换 | E-0333 Q3④（H19/H20）＋增补 Q-B | CInfoBar 八索引槽（0 当前/1 Unit/2 Building/3 Cargo/4 Group/5 Item/6 Destructable/7 清）；`FUN_6f3ad030` 分派体五处切换＝5/6/3/2/1（**无 Group 臂**）；空选清空切 7 |
| 图标帧几何 | R649 沿留①（维持） | S6.56 站表 `[CGameUI+0x3d8/3e4/3e8/3ec/3f0]` 槽宿主身份未逐＝SimpleInfoPanelIcon* 运行期父域/几何未取证 ⇒ **不发射不猜**（FDF SetAllPoints+Height 无行定位，代码定位域） |
| 状态效果/buff 图标 | 沿留 | 无证据面＝缺席 |
| 无敌屏上表达 | 沿留 | E-0318 U4 数据面在档；屏上差异表达无证据面 |
| 等级条绑定 | 沿留⑤ | SimpleHeroLevelBar 数值绑定未证；FDF 几何在档（SetPoint TOP↔SimpleNameValue BOTTOM (0,−0.0015)、Height 0.015625） |

## 二、实现范围（本窗刀面）

1. **阶段1·SetUnit 运行期接线**（新 `game_hud/portrait_face.rs`）：`PortraitRuntime`——选集目标变化沿驱动既有 `portrait::set_unit`（H18 门序全模型）：忙位持久、wrapper 代理（obj id=类型键、句柄对、flags_20/5c 显式输入域）、去抖（同对象同类型键零操作）、清肖像（隐位）、装载链（路径=外观查表回值；1.27 语料恒 0 ⇒ 全静）、条帧显隐尾门、双条刷新。装载路径数据面＝`portrait_model_path`：外观查表域（1.27 语料单位恒 None，机械复读）；`umdl` 模型路径透出（世界模型同源字段）。
2. **阶段2·双条条带发射**：`HudRuntime::append_portrait_bar_strips`——两枚纯色 quad（D1 懒建底色×LAZY 几何＝既有 `portrait_bar_rects_for` 单源），显隐=读数存在门（HP=readout Some；MP=上限门 >0 同 `derive_mp`）＋条帧显隐尾门（存活）。载体=产品内建 `SOLID_WHITE_TEX_KEY`（LMCREATE-W 先例）＋`HudTextureCache` 内建支（1×1 不透明白载荷——缺省降级透明档不适用于载体）。文本既有（R650）在其上层。
3. **阶段3·信息面**：R650 数据面已就绪（攻击跨度/防御/三围/等级/人口/无敌旗/controlled）；屏上域缺口按第一节数据不猜不伪造（图标几何/等级条绑定/类别词/描述文案/无敌表达/buff）——沿留逐条登记，零新伪造发射。
4. **阶段4·开局能量圈**：dota_lane 真档链验收——脚本建 `ncop`（Circle of Power）→选中→Building 类（isbldg=1 真档）→名=地图串档→HP 条在（HP=150000）→MP 条隐（manaN=−1000000 门）→条带+名文本进最终 DrawList。零硬编码特殊界面（全部经 classify/objdb/vitals 通用链）。
5. **阶段5·接线链核对**：选择快照→classify→SelectedEntityFace（obj/attrs/vitals）→视图投影→发射计划→DrawList quads（first_frame Detail 子树走查＋selection_info_quads＋条带）→Frame3d HUD pass（`GpuUiRenderer::render_list_to_view`）→GPU 提交。运行时已验证=真机域（他机），本窗交付「数据已解析＋绘制已提交」两级并逐条标注。

## 三、验证（实际输出；全量未跑〔多窗口令〕）

- 新套件 `battle_hud_portrait_face_r654` **12/12**（setunit_first_sync_reload_branch／reentry_debounce／switch_destroys_old_proxy／busy_gate_skips／hide_flag_clears／resolve_empty_early_exit／strip_geometry_and_colors_match_d1／strip_visibility_gates／strip_specs_of_view_passthrough／drawlist_strips_for_ncop_selection／drawlist_switch_and_clear_edges／dota_lane_circle_of_power_real_chain）。
- 同域回归：battle_hud_e0333 30/0、e0333b 12/0、e0333d 18/0、e0333g 21/0、e0333m 16/0、e0333n 9/0、battle_hud_selinfo_e0333 13/0、hud_selection_state_e0333 3/0（TMP 子目录配方）、game_hud_e0209 8/0、game_hud_render_e0209 2/0、objdb_e0229 4/0、bin `cargo test --bin game_client` 24/0。
- `cargo check -p war3 --lib` 绿；触及件 rustfmt --check CLEAN（portrait_face.rs/套件/rustfmt 自面）；selection.rs/frame_run.rs CLEAN。
- `cargo check -p war3 --all-targets` 红＝`preview_runtime_e0008_e0094`（DefNode tree_id/SCREEN_MUSIC WordView）＝他窗在途破编译（菜单/preview 域，本窗零触及）；`hud_console_layout_e0209_e0333` 新测 `console_region_coverage_and_boundaries_five_resolutions` 红＝CONSOLE-FINAL-AUDIT-W 在途稿（其文件其任务记录，本窗不代跑不代修）。
- 自检红四笔全自身面：StripSpec Eq derive（f32 数组）→PartialEq；1280 档 x0 手估 343.0625 实 343.0；busy 支期望带 Resolve 实为调用序全空（探针 busy 例「调用序空」原样）；同 wrapper 重入未刷新显式输入域（隐位支复用旧 flags_5c）→重入刷新修正。

## 四、未决/沿留（交接下一窗）

1. **肖像模型外观（3D 渲染）＝本窗最大缺口**：①单位族 portraitModelPath 值源零在档（1.27 机械事实）⇒ 装载链全静＝肖像模型帧空；②单位肖像模型初始装载源（非 SetUnit 路径）未取证；③相机通道 5/6 回调体（`6f3a77b0`/`6f3a7760`）＝线索级不进契约，肖像专用相机参数/视口域未证——**不伪造相机与模型路径**，3D 肖像渲染沿留待取证窗（通道回调体 own-body＋`FUN_6f0a3300` 模型帧域＋肖像区视口域）。
2. 图标行（攻击/护甲/三围标签值）屏上发射＝R649 沿留①继承（图标帧父域/几何未取证）——数据面已就绪（`UnitInfoView`）。
3. SimpleClassValue 类别词/SimpleBuildingDescriptionValue 描述文案域、无敌屏上表达、SimpleHeroLevelBar XP 绑定、TRIGSTR 换链（e0229）——沿留维持。
4. MP 条宽门/文本格式串（图标 Update 体）＝线索级不进契约——图标行发射窗承接。

## 2026-12-23 DotA 底栏报差复核

- 字形验收补充：实际字体输出首字顶 474.9485，越过 800×600 名称锚 y=485.9375。E-0224 FUN_6f0db0c0 行高域、E-0234 FUN_6f0dc380 阴影提交（e0224a-ctextframe-params-7vev、e0234f-draw-primitives-4h4u）要求发射空间单位一致，行高转像素，影先主后、影取基色 alpha。验收检查两尺寸字形落在信息栏内；读数同一路径核对。

- 目标为单选详情与名称定位。实核 War3.exe 487622df…e0f2、Game.dll e04d1716…0c3a、E-0323 第二地图 326d7ea8…7495。只消费 E-0333 Q-B、E-0256 增补十（evidence/raw/out-20261212073945-bsev13-m-queue-consumers2-b4r8.json，前两项 normalized_result 均 ok）、E-0264 构造锚、E-0328 开局选集与 E-0209。无新 REA job。
- 契约：FUN_6f3a9d20 / FUN_6f3ad030 单位路径由载货、+0x5c 两位及能力查询结果分派 3/2/1，isbldg 只证明对象分类。普通单选无生产状态时索引 1，0x02000000 或 0x04000000 触发 2。保持同一目标的命令绑定。载货、权限、生产能力虚槽与背包特殊分支未完全投影，不能从建筑或英雄身份猜值。
- War3xLocal.mpq（973f32a6…f86e）按 E-0130 顺序首中 UI\FrameDef\UI\SimpleInfoPanel.fdf，probe_e0209_fdf.py v1 explode_read 复读 16826 B，sha256 91cacc789f1c1833dcc2bb39bcadbb45168745e9e40d3a2475c566b976b4403e。仅 BuildingDetail 带 SimpleBuildQueueBackdrop。两名称均 Anchor TOP,0,0，Title 0.013。验收含真实地图 ncop、同对象状态切换、清选、800×600 及 1280×720，屏锚应为 ((0.309375+0.188125/2)×W/0.8, H−0.1140625×H/0.6)。

### 底栏选择详情修正实施

- `world_state::unit_runtime_face` 投影 `UnitRecord.flags_5c`，`game_hud/selection.rs::SelectionClass::active_detail` 同时供 `sync_selection_state` 与 `selection_info::project_info` 使用。复用 `portrait::switch_detail`，没有改动选择与命令输入。名称用 `fdf::tree::FrameTree::named` 与 `game_hud::emission::{anchor_point_px,rect_from_point}`，同一 `info_bar_layout` 供首帧与文本。通用 `render::frameui::resolve_frame_rect_px_xy` 需要四边，不能用于无尺寸单点。字体复用 `render::frameui` 的 `font_pixel_height_e0224`、`text_markup_quads_e0224_anchored`、`shadow_offset_e0234_xy`、`shadow_quads_e0234`，测试复用 `menuflow::assemble::font::assemble_font_reads`、`tests/common::sha256`、`tests/dota_lane`。仅两个开局 HUD 测试显式接受 E-0323 登记的两份容器，原脚本和其他套件的单样本门保留。
- 复现与边界：修前空闲酒馆断言实际 2、应为 1。无头客户端 WARP 八帧默认及 --open-gate 各提交一帧并正常退出。开门后 game_ticks=21、live_violations=8，`bin/game_client/world_build.rs` 的记录流路径进入 Live，`bin/game_client/frame_run.rs::push_frame_audited` 仍要求每帧 WaitWorld，归启动域核对。默认关门 game_ticks=0、live_violations=0。无头提交不走窗口文字路径，字形验收由带 fontraster 的定向测试覆盖。未启动原版、未读图、未改发布包。
- 验证：cargo check -p war3 --features "render fontraster win32" --lib --bin game_client 通过（另窗 unitui、ability_hotkey_matches 两项未用警告）。同特性 WAR3_REQUIRE_DOTA_CORPUS=1 定向 10 套件 72/72：battle_hud_portrait_face_r654 13、battle_hud_selinfo_e0333 13、battle_hud_e0333b 12、hud_selection_state_e0333 3、game_hud_world_e0209 3、game_hud_e0209 8、hud_console_layout_e0209_e0333 6、hud_console_tex_e0209 5、hud_emission_wiring_r340 3、evidence_index_format 6。真图初选、显式 HP、两分辨率标题位置及阴影、切换与命令保留均通过。日志 .local/hud-detail-1223/{final,check-latest,smoke,smoke-default}.log。全量未跑（多窗口令）。
