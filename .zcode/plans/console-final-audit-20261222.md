# 对局底部 HUD 控制台·最终合成审计窗（CONSOLE-FINAL-AUDIT-W 2026-12-22）

任务书：对局底部 HUD 控制台整体布局/背景/分层/遮挡/区域边界＋完整绘制链审计＋五分辨率布局核验＋真实产品接线。
窗口定位：**底部控制台整体布局、背景、分层、遮挡和区域边界**；不负责动态肖像模型、命令卡业务、英雄购买、小地图内部内容及三维场景。
基点：开工 fetch 后本地 HEAD=`c8f190be0`（origin/main=`c929f27d7`＋四笔未推本地提交，按形态⑰/⑱ 口径在其上开发，不推送不代推）。
基准哈希开工核对：War3.exe `487622df…e0f2`、Game.dll `e04d1716…0c3a`（与 docs/EVIDENCE.md 一致）。
纯消费零新 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读；全量未跑（多窗口令）。

## 零、姊妹窗边界核对（开工必读）

**SELINFO-PORTRAIT-FACE-W（2026-12-22）在途**：任务书=肖像及中央单位信息区域内容，**明示「底部框架/命令卡/小地图/顶栏不碰」**＝与本窗互补。
其盘面在途件（本窗零触碰零卷入零提交）：`crates/war3/src/game_hud/portrait_face.rs`（新）、
`crates/war3/src/game_hud.rs`（mod 行）、`crates/war3/src/game_hud/selection.rs`（portrait_runtime 字段＋SetUnit 同步沿）、
`crates/war3/src/bin/game_client/frame_run.rs`（HudTextureCache 内建纯色载体支）、
`crates/war3/src/bin/game_client/windowed.rs`（append_portrait_bar_strips 接线行）、`.zcode/plans/selinfo-portrait-face-20261222.md`。
任务书「生命魔法条背景」＝其窗阶段2（D1 懒建底色×LAZY 几何条带发射）——本窗不重复实现，只作只读消费方（几何单源 `portrait_bar_rects_for` 审计复用）。

## 一、证据 ID（全部查库命中，零新取证）

| 面 | 证据 | 消费 |
|---|---|---|
| 控制台九面（顶带 5/底带 4）锚/宽高/TexCoord/ALPHAKEY | E-0209 CAM-EV3 ⑦（cam-ev3-static.txt T7；ConsoleUI.fdf 生效档 sha16 `76a3208eef2cbfa8`——本窗语料直读复核同值 1963B） | 既有 `first_frame` 走查发射面（hud_console_tex_e0209/hud_console_layout 两套件在档） |
| CGameUI ctor 锚表 19 站（SimpleConsole 填满/ResourceBar 2↔2/UpperButtonBar 0↔0/CCommandBar 8↔8 (−0.007375,0.002)/CMinimap 双锚） | E-0333 C-EV10-5（e0333k 摘要 S6.56 机读站表——本窗逐站复读） | `frame_chain.rs`/`selection.rs`/`normbox_supply.rs` 单源（位型复核全合） |
| 空选遮盖（bd830 槽 8 绝对点锚 (0.6,0)·0.128×0.175·UV (0.31640625,0,1,1)·皮肤键） | E-0333 增补 2026-12-17（hud-empty-selection-static.txt）＋e0264 增补七 L751 | `first_frame` 遮盖发射（R649 已审计位型） |
| CInfoBar 相对锚/宽高位型＋八 Detail 槽帧 | E-0264 ctor 补读（站 0x6f380fc4·0x3e9e6666/0x3e40a3d7/0x3de9999a）＋E-0333 增补 2026-12-17 §L144 | `selection::info_bar_rect`＋Detail 走查宿主（R649 换线） |
| CCommandBar ctor 全形＋CCommandButton ctor＋12 格循环 | E-0333 增补 CMD-BAR-EV3（R424）＋CMD-BAR-EV2/4..10（R423–R519 装配驱动链五环） | `selection::CMD_BAR_*` 位型＋`command_cell_rects`＋`cmdbar_*` 链 |
| UpperButtonBar 四钮/四态切片 | E-0209 增补 HUD-PRESENT-EV2 C4＋UpperButtonBar.fdf sha16 `f185b4f4dc4d7eca` | `upper_button_draw.rs`（框证据矩形＋屏分轴定标·R649 校正） |
| 定标 | E-0235（x=W/0.8、y=H/0.6 分轴） | `UiScale::from_host`（R329 勘正在档） |
| 纹理解码（BLP1 调色板路 tag 3/4/5） | E-0023 头布局＋E-0046/E-0051/E-0057（`crates/war3/src/blp/mod.rs` 转录在档） | 真路径 `decode_blp_bytes` |
| ALPHA 混合（ALPHAKEY ref 192/255、BLEND、ADD、纯色载体 0xff） | E-0085 ②（AlphaMode 枚举）＋E-0234 表对＋E-0223⑤ | `frameui/backend.rs` 逐纹理管线 |
| UV 窗重排（TexCoord left,right,top,bottom→[u0,v0,u1,v1]） | E-0085 0x1da＋E-0223（TEXCOORD_FDF_ORDER=[0,2,1,3]） | `texture_face_texcoord`（HUD-CONSOLEFIX R329 勘正在档） |
| 皮肤键值链（裸名→war3skins [皮肤] 节→变体路径） | E-0183①＋E-0130 覆盖序 | `probe_texture_presence`/`skins_resolved` 重映射 |
| 肖像双条几何/底色/显隐门 | E-0333 增补 HUD-EV4 Q7 D1（`portrait::bars::LAZY_*`） | **姊妹窗** `portrait_face.rs`（本窗只读审计复用 `portrait_bar_rects_for`） |
| Minimap NormBox 双锚 | E-0333 增补 MINIMAP-NORMBOX-EV2 §A2 | `norm_box_from_scale` 单源 |
| 布局求值（多锚/补锚律/TOP-only 洞） | E-0140②③＋E-0222②③＋E-0209 沿留补录一二 | `fdf::layout`/walk（在档） |

## 二、绘制链审计定谳（八段逐链，机械依据）

1. **资源路径与覆盖序**＝九面裸名 ConsoleTexture01..04 → war3skins [皮肤] 节（本窗语料直读：四节值全在档 `UI\Console\<皮肤>\<皮肤>UITile0N`、遮盖键 `ConsoleInventoryCoverTexture`、四态键 `UpperMenuButtonTexture`）→ 覆盖序 War3Patch→War3xLocal→War3x→war3 首中（E-0130）。真路径 `probe_texture_presence` 缓存态三值（Direct/Resolved/Missing）＋`skins_resolved` 重映射（first_frame 域）。
2. **纹理解码与透明通道**＝真路径 `decode_blp_bytes`（BLP1 调色板路 tag 3=RGB555+α1/tag 4=ARGB4444/tag 5=RGB565 无 α；E-0057）。**本窗 alpha 机械统计**（`.local/console-final-audit/blp_alpha.py`，语料直读）：九面用 UV 窗内 alpha≥192 占比**全部 100%**（HumanUITile01..04 tag=3·Undead 族 tag=4·遮盖 tag=3）＝控制台面在 ALPHAKEY（ref 192）下无孔洞；暗部透明＝FDF 凹口几何（下条），非纹理 α。
3. **UV/切分**＝`TEXCOORD_FDF_ORDER=[0,2,1,3]` 重排（R329 勘正）＋平铺门（u1>1||v1>1）。九面 UV 语料值逐位在档（hud_console_layout CONSOLE_FACES 重抄表）。
4. **FDF 布局求解**＝`UiScale::from_host`（E-0235 分轴 x=W/0.8·y=H/0.6）＋走查宿主体系：SimpleConsole=屏矩形（bd750 填满）；ResourceBar=右上 2↔2；UpperButtonBar=左上 0↔0（勘误候选①已裁 0↔0）；CCommandBar=右下 8↔8 (−0.007375,0.002)（本窗位型复核：`0xbbf1a9fc`=−0.007375000044703484 位级全等＝CMD-BAR-EV3 叙事「≈−0.00473f」为近似标注、位型为准）；CInfoBar=下左 (0.309375,0)·0.188125×0.1140625；Detail 子树走查宿主=CInfoBar（R649 换线）。
5. **DrawList 构建**＝`walk_screen_with_widgets_xy`（槽9 序）＋merge（纹理表去重按 (路径,flags,mode)）＋皮肤重映射＋发射序（九面→遮盖→Detail→结果屏→顶钮）。
6. **材质与混合**＝逐纹理 AlphaMode：ALPHAKEY=1（档 2 因子对+ref 192 discard）、BLEND=2、ADD=3、纯色载体 `SOLID_FILL_BLEND_MODE=0xff`（姊妹窗条带/菜单线先例）。
7. **深度/裁剪/绘制序**＝Frame3d 固定三 pass（pass1 地形 Clear→pass2 模型→pass3 HUD Load——HUD 恒在场景之上＝场景穿透仅可能来自发射缺席，非绘制序）；DrawList 内序=发射序；z=None 逐序绘制。
8. **最终合成**＝`GpuUiRenderer::render_list_to_view`（bin windowed `frame3d.render_windowed_world` HUD pass）＋HudTextureCache 载荷表（下标对齐纪律：bin 侧 append（minimap/命令卡图标/姊妹条带）均须在 `cache.refresh` 前）。

**审计结论（八段全通）**：产品控制台绘制链与证据逐面闭合；九面/UV/ALPHAKEY/拼接/锚定/发射序在档四套件机械锁定（hud_console_tex 5/5＋hud_console_layout 5/5＋bin check_console 双皮肤双分辨率＋hud_selection_state 3/3）。**「背景缺失/场景穿透」可修面**＝①肖像双条底色条块（姊妹窗在途——本窗不重复）；②余项＝证据缺口（第四节登记，不猜不伪造）；③纹理级透明孔洞＝零（第 2 条 100% 机械统计）。

## 三、本窗实现范围

1. **布局审计套件第五分辨率**：`tests/hud_console_layout_e0209_e0333.rs` 分辨率矩阵加 (1024,768)（4→5；4:3 恒等定标 sx=sy=1280 档），测试名 four_resolutions→five_resolutions 如实改名；新增**区域覆盖/凹口边界断言**：底带凹口条 [0.256sx,0.512sx]×[H−0.176sy,H−0.15sy] 零控制台面 quad（FDF 透明凹口＝世界可见面，禁裁禁补）；info bar⊂中间片、portrait 双条⊂中间片、command bar⊂右片、NormBox⊂片 1、遮盖⊂底带、上钮⊂顶带（区域边界机械断言×五分辨率）。
2. **bin 真路径第五分辨率**：`world_build.rs::check_console` 分辨率矩阵加 (1024,768)（真 first_frame→append_map→cache.refresh→纹理解码 dims 门，双皮肤）。
3. **证据缺口登记**（第四节）＝写码窗任务记录留痕，不伪造发射。

## 四、证据缺口登记（未决项；不猜不落码）

| 缺口 | 证据现状 | 影响 |
|---|---|---|
| ① 命令卡格底板（ControlBackdrop 四态/ConsoleButton* 键运行期接线） | CCommandButton ctor（CMD-BAR-EV3 ②）无背板建站；CONTROL 施加体机制（E-0209 消费注记五）未链到命令钮；图标 BTN 纹理自带金框＝填充格视觉由图标承载（语料级） | 空格底板=tile03/04 贴图承载（语料级推断非站级证据）；四态（按下/禁用/悬停）底板无证据面 |
| ② 小地图功能按钮（Signal/Terrain/Ally/Creep/Formation 五钮） | 全库零帧/几何/纹理接线证据（键值在 war3skins [皮肤] 节在档＝语料面） | 按钮态贴图缺席（槽位艺术=tile01 贴图承载）；显隐/开关态无证据 |
| ③ 信息图标帧（SimpleInfoPanelIcon*）父域/几何 | R649 沿留①维持（S6.56 站表 [CGameUI+0x3d8/3e4/3e8/3ec/3f0] 槽宿主身份未逐；FDF SetAllPoints+Height 无行定位＝代码定位域） | 攻/防/三围/人口图标行缺席（数据面 R650 就绪） |
| ④ 物品栏（CInventoryBar 六槽）构造/几何/槽底板 | 仅 TD 0x6fb8e1a4 在档（E-0333 L1398 四 Bar 构造不经 .text COL/TD）；ctor/槽位/槽填充链零证据 | 物品槽位/底板缺席（命令卡业务沿留） |
| ⑤ 遮盖帧冷启动初显/画层序/容量切换 | E-0333 增补 2026-12-17 沿留维持 | 空选遮盖显隐时序未证（位型已钉） |
| ⑥ 肖像模型 3D 外观/相机通道 | 姊妹窗登记沿留①（portraitModelPath 值源零在档） | 肖像区模型内容缺席（本窗不涉） |

## 五、复用符号（先查库命中）

`UiScale::from_host/from_size`、`console_face_dst`（套件内期望函数）、`command_bar_rect`/`info_bar_rect`/`INFO_BAR_*`/`CMD_BAR_*`（selection 单源）、`norm_box_from_scale`、`portrait_bar_rects_for`（selection_info 单源·只读）、`upper_button_bounds`、`anchor_point_px/rect_from_point`、CONSOLE_FACES 语料重抄表、HudTextureCache（bin 真路径）。

## 六、验证计划（定向；全量未跑〔多窗口令〕）

新扩展套件 `hud_console_layout_e0209_e0333`（五分辨率×双皮肤＋区域边界）＋回归 `hud_console_tex_e0209`/`game_hud_e0209`/`hud_selection_state_e0333`/`battle_hud_e0333 系`＋bin `cargo test --bin game_client`（check_console 五分辨率）＋`cargo check -p war3 --all-targets`＋触及件 rustfmt。

## 七、进度

- [x] 强制入口阅读＋目标哈希核对＋证据库检索＋姊妹窗边界核对
- [x] 绘制链八段审计（本记录第二节）＋语料直读复核（War3Skins/五 FDF/BLP alpha 统计）
- [x] 任务记录建档
- [x] 布局审计套件第五分辨率＋区域边界断言
- [x] bin check_console 五分辨率
- [x] 定向验证＋收口登记

## 八、验证结果（定向；全量未跑〔多窗口令〕）

- **新扩展套件 `hud_console_layout_e0209_e0333` 6/6**（console_faces 五分辨率×双皮肤／anchors 五分辨率／upper_buttons 五分辨率／inventory_cover 双皮肤／info_bar 常量与 Detail 宿主／**console_region_coverage_and_boundaries_five_resolutions 新测**）。
- **bin `cargo test --bin game_client` 24/24**（含 check_console 双皮肤×三分辨率真路径——first_frame→append_map→cache.refresh→纹理解码 dims 门）。
- 同域回归（TMP 子目录配方 `.local/console-final-audit/tmp`）：hud_console_tex_e0209 5/5、game_hud_e0209 8/8、hud_selection_state_e0333 3/3、battle_hud_e0333 30/30、battle_hud_e0333g 21/21、battle_hud_e0333m 16/16、battle_hud_e0333n 9/9、battle_hud_selinfo_e0333 13/13。
- `cargo check -p war3 --all-targets` 绿（6 warning 全在既有他窗面，非本刀）。
- rustfmt：`hud_console_layout_e0209_e0333.rs` --check CLEAN；`world_build.rs` 本窗 hunk 单独 CLEAN（636/644/1090 段＝ed8251622 遗留非 CLEAN，本窗不代整文件重排）。
- headless 自产程序冒烟（`--headless --frames 60` slot 1/7×双皮肤 800×600）：SUMMARY hud_quads=12 hud_textures=7 presented=1 live_violations=0、TEXTURE-DEGRADED 零、exit=budget-frames（R649 基线同值；headless WaitWorld 相位无遮盖/条带＝相位门语义，suite/bin 已覆盖在局发射面）。
- 班中自纠两笔：①新测初版皮肤实参小写 "nightelf"＝skin_domains 域表键（节名原形 "NightElf"）miss 回落 [Default]＝Human 贴图（textures 前缀不合）→九面 0 假红；改原形大小写即绿（E-0183① 节名原形纪律的运行侧实证，登记记忆）。②python 脚本经 Git Bash heredoc 补丁把 `\xff` 折半破坏 bytes 字面量（既有坑复发）→改 Edit 工具修。

## 九、号位与提交

- 取号 R653（fetch 后 origin/main=c929f27d7；占用核：台账末节 R651＋git log R652 已占〔8757e7f22·其台账档未落节＝零占用如实注记〕）＝**班中撞号注记：姊妹窗 SELINFO-PORTRAIT-FACE-W 测试件名 battle_hud_portrait_face_r653.rs（其收口在途）＝本窗 R653 先落库保号，姊妹窗按「先落库保号、后到让号」让号顺延**。
- 提交 `46c39c246414`（window_stage 临时 index；files changed=3 恰本刀清单：hud_console_layout_e0209_e0333.rs＋world_build.rs＋本任务记录）。姊妹窗在途件（frame_run/windowed/game_hud.rs/selection.rs/portrait_face.rs/其任务记录/其 docs 三件）零触碰零卷入。
- 未推送（多窗纪律：不打包不推送不 worktree）。

