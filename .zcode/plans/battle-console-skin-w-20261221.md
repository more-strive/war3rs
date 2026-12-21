# 对局底部控制台整体布局×阵营皮肤审计/接线窗（CONSOLE-LAYOUT-W 2026-12-21；battle R649）

## 目标

审计 DotA v6.83d 近卫/天灾底部控制台实际绘制链（阵营皮肤选择/控制台背景资源装载/贴图分块及 UV/矩形位置和缩放/透明通道及混合模式/绘制顺序和遮挡关系/窗口尺寸变化后的重新布局），核对各区域（小地图外框/信息栏/肖像/物品栏/命令面板）与证据的一致性，补齐证据支持的接线缺口；双皮肤×四分辨率（800×600/1280×720/1920×1080/2560×1440）定向验收。

## 证据 ID（纯消费零新取证零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读）

- **E-0209 CAM-EV3 ⑦**（`evidence/summaries/cam-ev3-static.txt` T7）：ConsoleUI.fdf 生效档 sha16 `76a3208eef2cbfa8` 9 面（顶带 5/底带 4）全 ALPHAKEY、锚/宽高/TexCoord 语料值；ResourceBar.fdf sha16 `88a62703a9a8a023` 3 图标。
- **E-0333 C-EV10-5**（`evidence/summaries/e0333k-hud-ev10-static.txt` S6.56 机读锚站表）：ResourceBarFrame 锚站 `0x6f34ac85` 锚 2↔2 (0,0)；**UpperButtonBarFrame 锚站 `0x6f34acbd` 锚 0↔0 (0,0)**（站序寄存器流 `ecx=eax`＝S6.49 存 `[CGameUI+0x3d0]` 同一 eax）；CCommandBar 锚站 `0x6f34aba0` 锚 8↔SimpleConsole 锚 8 (−0.007375, 0.002)。SimpleConsole bd750 填满 CGameUI＝屏矩形。
- **E-0333 增补 2026-12-17**（`evidence/summaries/hud-empty-selection-static.txt`）：空选遮盖 `FUN_6f380f40` 站 `0x6f3811ba`＝`FUN_6f0bd830(帧, 8, 0.6, 0, 1)`（bd830 参序轴名＝RENDER-TAIL3-EV U-1 定谳）＝绝对点锚 (0.6, 0)·0.128×0.175·UV `(0.31640625,0,1,1)`·皮肤键 ConsoleInventoryCoverTexture。
- **E-0333 §Q2 MINIMAP-NORMBOX-EV2 §A2**：CMinimap 两锚（0.009375, 0.006875)/(0.14875, 0.145)——`norm_box_from_scale` 单源。
- **E-0264 ctor 补读**（e0264.md 增补七 L751）：CInfoBar（FUN_6f380f40）相对锚站 `0x6f380fc4`（own 6↔rel 6 偏移 (0.309375, 0)·参序注记沿守）＋宽/高位型 `0x3e40a3d7/0x3de9999a`＝0.188125×0.1140625；八个 Detail 索引槽帧=CInfoBar ctor 按名建齐（E-0333 增补 2026-12-17 §L144）。
- **E-0183① 皮肤链**：ConsoleTexture01..04/ConsoleInventoryCoverTexture/UpperMenuButtonTexture 五键四节语料直读（本窗 probe 台账：war3skins [NightElf]/[Undead] 节值＝UI\Console\<皮肤>\…）。
- **UpperButtonBar.fdf** sha16 `f185b4f4dc4d7eca`（HUD-PRESENT-EV2 C4）：框 0.34×0.022、四钮 0.085×0.022、Quests TOPLEFT→框 TOPLEFT +0.002、Menu/Allies/Chat LEFT→前邻 RIGHT（Y 链经中行模板组 {3,4,5}＝E-0222②）。

## 审计定谳（面面核对结论）

1. **控制台九面/UV/ALPHAKEY/拼接＝已正确**（FDF 声明侧直发；底带四片 x 连续 [0,W]、片 2 高 0.15sy＝FDF 透明凹口；顶带中缝 [0.343sx,0.459sx]＝消息区缺口）。
2. **阵营皮肤链＝已正确**（`local_console_skin` 槽→种族→节名；war3skins 节值解析；R647-era 提交 9e40e86bb 面）。注意：节名大小写＝war3skins 原形 "NightElf"/"Undead"（E-0183① 位串）。
3. **ResourceBar 三图标/命令栏矩形/小地图 NormBox/空选遮盖/UpperButtonBar 四钮＝已正确**（S6.56 站表/§A2/CMD-BAR 位型/遮盖 ctor 位型全部机械复核合）。
4. **缺口①（本窗修复）＝Detail 子树走查宿主**：原版八个 Detail 索引槽帧由 CInfoBar ctor 按名建齐（SetAllPoints 填 CInfoBar [0.309375..0.4975]×[0..0.1140625] UI）；产品此前以整屏 host 走查——`Anchor TOP` 的 SimpleNameValue 会顶到屏顶＝「单位信息区域内容位置」缺口。修复＝`selection::info_bar_rect` 单源（位型常量 INFO_BAR_*）＋first_frame Detail 走查宿主=CInfoBar 矩形＋translate_to_host 回屏系。
5. **缺口②（本窗校正）＝UpperButtonBarFrame 走查基座语义**：产品此前以整屏 host 充当框矩形（输出逐位同值仅因锚=(0,0)）；校正为框证据矩形＋屏分轴定标（`UiScale::from_size`，非框域定标——框域定标会把 UI 偏移/宽高按框域缩放＝本窗实测红点）。
6. **勘误候选①（登记 e0333.md 勘误候选节，原文不改）**：e0333 C-EV10-5 叙事「UpperButtonBarFrame 同 2↔2」系转写偏差——机读站表 S6.56 站 0x6f34acbd＝锚 0(上左)↔锚 0(上左) (0,0)。顶左钉定与 ResourceBar 顶右钉定互不冲突（按钮带 [0.002,0.342]×[0,0.022] UI 与资源栏 [0.4617,0.8]×[0,0.0218] UI 无重叠＝按钮左上/资源右上）。
7. **范围外如实登记（沿留）**：信息图标帧（SimpleInfoPanelIcon*）父域/几何未取证（S6.56 站表 [edi+0x3d8/3e4/3e8/3ec/3f0] 槽宿主身份未逐）＝不发射不猜；肖像模型外观（E-0333 Q3 沿留）；Detail 文本屏上发射（font 线沿留——本窗换线后信息栏宿主基座已就绪）；遮盖初显/画层序/有无容量切换（E-0333 增补 2026-12-17 沿留维持）。

## 实现范围（触及文件）

- `crates/war3/src/game_hud/selection.rs`：INFO_BAR_ANCHOR_X_BITS/INFO_BAR_WIDTH_BITS/INFO_BAR_HEIGHT_BITS/INFO_BAR_ANCHOR_SLOT 位型常量＋`info_bar_rect(ctx_w, ctx_h)`（BL 锚 6，`anchor_point_px`/`rect_from_point` 同式）。
- `crates/war3/src/game_hud/first_frame.rs`：Detail 子树走查宿主从整屏 host 改为 CInfoBar 矩形（engine y-up 形转换）＋translate_to_host；附 E-0264/E-0333 引注。
- `crates/war3/src/game_hud/upper_button_draw.rs`：UPPER_BAR_WIDTH_UI/HEIGHT_UI 常量（0.34/0.022＝UpperButtonBar.fdf）＋`upper_button_bounds` 走查宿主=框证据矩形＋屏分轴定标；附 S6.56 站表引注＋勘误候选注记。
- `crates/war3/tests/hud_console_layout_e0209_e0333.rs`（新）：审计套件。

## 复用符号（先查库命中）

`UiScale::from_size/from_host`（fdf/layout）、`emission::anchor_point_px/rect_from_point`、`normbox_supply::norm_box_from_scale`、`translate_to_host`、`walk_screen_with_widgets_xy`、`command_bar_rect`、E-0333 `frame_chain::anchor_point`（ResourceBar 锚注记沿守）。

## 验证结果（定向；全量未跑〔多窗口令〕）

- 新套件 `hud_console_layout_e0209_e0333` **5/5**（九面 dst/UV/ALPHAKEY/接缝/顶缝×双皮肤×四分辨率；三图标分轴宽高；命令栏/信息栏/小地图箱位型×四分辨率；四钮上左锚×四分辨率；遮盖双皮肤 dst/UV/模式/发射序；信息栏常量位型＋Detail 发射宿主结构面）。
- 同域回归：hud_console_tex_e0209 **5/5**、game_hud_e0209 **8/8**、hud_selection_state_e0333 **3/3**（TMP 子目录配方）、battle_hud_e0333g **21/21**、battle_hud_e0333m **16/16**、battle_hud_e0333n **9/9**、hud_minimap_normbox_supply_r469 **8/8**、game_hud_render_e0209 **2/2**。
- bin：`cargo test --bin game_client` **15/15**（含 DotA 双世界测试 check_console nightelf/undead）。
- `cargo check -p war3 --all-targets` 绿（warning 全在既有他窗面）；rustfmt 触及四件 `--check` CLEAN。
- headless 冒烟（slot 1/7×60 帧）：hud_quads=12、hud_textures=7、TEXTURE-DEGRADED 零、live_violations=0。

## 未决项（沿留）

①信息图标帧父域/几何（S6.56 槽宿主身份）②遮盖初显/画层序/容量切换 ③肖像模型外观 ④Detail/资源栏文本屏上发射（font 线）⑤R647 沿留「R648 起」承原样（VTDOM 域窗）。

## 提交

`window_stage.py commit`：三 src 件＋一新测试件＋e0333.md（注记二十六·勘误候选）＋e0264.md（注记十四）＋EVIDENCE.md（E-0333/E-0264 两行）＋tr-battle.md（前沿 R649）＋台账 R649 节＋本任务记录。README.md 他窗在途零触碰。
