# 小地图动态内容供给（MINIMAP-CONTENT-W R656）

任务书：继续完成小地图实际动态显示与镜头交互（2026-12-22 直派；接 R652
MINIMAP-RUNTIME-W 之后）。本窗职责＝小地图内部所有内容与对应交互；底部外框
归控制台窗；复用既有世界状态与镜头接口。

## 证据 ID 与资源依赖（全部查库引用，零新 REA job 零新 E-ID）

- 基准哈希：Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
  （sha256sum testdata/WarcraftIIIFrozenThrone/Game.dll 实跑一致，本窗开工核对）。
- **E-0333**（docs/evidence/e0333.md）：§Q2① 虚表与入口；§Q2② 换算式（M(+0x750)
  apply+ping 钳制、M(+0x72c) 两向、视口四角）；增补①（EV7）Draw 通道2 组色
  `+0x23c+4g`、`[+0x2e4]` 16 组计数、K17 pass1/pass2（门≠0：pass1 绘 z==0、
  pass2 绘 z≠0）；EV12 A5 `+0x580`=1×1 纯白辅助纹理（画视口白框/纯色小地图
  点绑定）；EV59 A2 重建体体级（三 `FUN_6f0d3340` 落 +0x678/+0x6c0/+0x708、
  更新步 5/6＝`RebuildSlots::update_layout` 既有承载）；EV59 A4 视口指示体；
  EV12 A2/A6 u,v 填写站（M(+0x72c) 六槽公式）＝dispatch 既有单源。
- **E-0259**（docs/evidence/e0259.md）：事实④ 小地图渲染抑制站 `FUN_6f76d270`
  （记录 bit0＝小地图上该单位是否出像素；雾开关门 `(uVar2&1)==0` 时查询
  `FUN_6f1c3010==4`→出像素；世界→格＋钳制）＝可见性门语义正源；事实⑤ 小地
  图雾色域九键＋MinimapColorBorder/CampColor（ctor 装载，语义未闭合＝沿留）。
- **E-0327**（docs/evidence/e0327.md）：A5.1 `GetPlayerColor`=`[player+0x264]`；
  A9 槽 0..11 玩家、12..15 中立。
- **E-0264**（docs/evidence/e0264.md）：面③ 队色总装（TeamColor/TeamGlow/
  TeamColors 三族 16 全谱；语料钉值 `ReplaceableTextures\TeamColor\TeamColor00..15.blp`）；
  增补④ `FUN_6f324c90` 槽→色索引（no-game 臂）＋`FUN_6f31f0d0` 关系色域
  （运行期沿留）；RENDER-EV-99① 填装体 `[记录+0x264]=槽序号`（缺省色=槽本
  身）。产品单源＝`render::team_colors::script_unit_team_index`（本窗自
  world_scene 私有式迁出单源化，world_scene 改委托）。
- **E-0308**：`UnitRecord::hero` 英雄记录域（script_hero_handles 读面）。
- **E-0318 U6**：`SetUnitColor` 显式覆盖（ScriptUnitFace.team_color 既有域）。
- **E-0253 U-D3／E-0250 C20**：`ScriptUnitFace`（obj_id/owner/team_color/x/y）
  ＝世界单位单一数据源（读穿）。
- **E-0333 增补 HUD-EV3 Q4／EV5 E5／EV6 F1**：`FUN_6f0d2370` 全转录
  （transform_ctx::poly_vertices）＋变换核＋远/近路种子＝视口覆盖框计算面。
- **E-0254 WRES-EV §1**：透视/look-at 公式面（game_camera::from_state 单源，
  CAM-W 已登记承载）——覆盖框视图/投影输入。
- 既有产品面复用：`minimap/{base_matrix,dispatch,draw,update_chain,
  normbox_supply,interaction,click_route,transform_ctx,viewport_poly}`（R351/
  R469/R652 消费面）；`tests/dota_lane` 台架（真三文件脚本 config+main 完成）
  ＝`dota_lane_spawn_e0328` 同面；`game_client::game_camera`。

## 任务书四项的核对结论（矩阵面＝如实登记，不猜不造）

1. **FUN_6f39a680**（重建体）：EV59 A2 体级在档——三基矩阵 `FUN_6f0d3340`
   落位、更新步、像素界、地形图装载、视口四角全链；`+0x168..+0x174` 投影界
   矩形与 rect A 的真实运行期来源（`FUN_6f3431f0`/`FUN_6f0622b0`/
   `FUN_6f029c50`/`FUN_6f76d940`）＝**零在档（R652 需求③原样未闭）**。
2. **FUN_6f0d3340**：33B 薄壳在档（EV12 A3 勘正＝行列式/伴随逆阵）；**三处
   调用之间 local_17c 的突变站未读**＝三基矩阵各异的机理缺失。
3. **FUN_6f1a85a0／FUN_6f1a9110**：五项式/基×(1/f) 在档且有产品承载
   （base_matrix::scalar_f/basis_scaled）；**黑盒 emu §2 仅 4 例首元**＝完整
   9 元输出不在档（R652 需求①原样）。
4. **FUN_6f1a8330**：68 条整函数钉（sha16 `445402edc415a57b`）**体未转录**＝
   基矩阵构建不可重建（R652 需求①核心）。
5. **重建触发**：`[+0x1cc]==0→[vt+0xe4]`（EV59 A3 体级）＝update_chain 既有
   承载。**M(+0x72c)／世界↔小地图变换**：乘序（K6）与点击消费面在档，三基
   矩阵缺席⇒运行时矩阵结构性缺席（R652 interaction MatrixAbsent 契约维持）。
   **结论：本窗不造估算比例映射；屏上像素发射（点/框/ping）结构化不发射**
   （任务令「禁止在证据不足时直接用估算比例生成矩阵」「禁止仅通过测试注入
   人工矩阵宣称运行时完成」）。

## 实现范围

- **`render/team_colors.rs`**：`script_unit_team_index(owner, color)` 单源化
  （原 `world_scene.rs` 私有式迁出；E-0318 U6 显式色优先→E-0264 增补④
  no-game 臂）；`world_scene.rs` 改单行委托（行为逐位同值）。
- **`game_hud/minimap/content.rs`（新）**：内容供给模型——`DotRow` 输入、
  `color_index`（单源委托）、`is_neutral`（owner≥0xc）、`DotVisibility`
  （FogDisabled/Visible/Hidden{state}/GridAbsent——`FUN_6f76d270` 记录 bit0
  语义结构化承载）＋`dot_visibility`（查询走 `FogOfWarGrid::query_world_state`
  B4.1 单源）、`viewport_coverage`（`poly_vertices` 8 顶点→min/max＝Draw
  消费面）、`build_plan`（16 组计数域＋组色透传＋ping 投影）、
  `summary_line` 结构化行。**缺口显式登记在模块头**（矩阵映射缺席＝屏上像
  素不造；点几何/雾罩层未证沿留）。
- **`world_entry.rs`**（共享件·仅本窗增量）：四个只读面——
  `minimap_fog_state_at`（E-0259 查询侧供给）、`minimap_fog_grid`、
  `minimap_ping_ring`（E-0259 事实⑥ 16 槽环现读）、`script_hero_handles`
  （E-0308 活性集投影）。Insert 在 camera 域与 `script_unit_active` 之间，
  与他窗在途增量（ability_db 块）行级不相交。
- **`bin/game_client/minimap_content.rs`（新）**：帧组装——组色表懒装载
  （语料 TeamColor%02u.blp 16 档中心像素解码，任一失败＝整体缺席并结构化记
  录）、isbldg 缓存解析（objdb+Profile 表既有供给）、真实世界状态→
  `ContentPlan`→变化才打印 `MINIMAP-CONTENT` 行。
- **`bin/game_client/windowed.rs`**（共享件·仅本窗增量）：`ContentState`
  字段＋ctor 初始化＋`append_map` 块后内容帧调用（menu 在局门）。
- **`bin/game_client/main.rs`**：`mod minimap_content;` 一行。
- **`tests/hud_minimap_content_r655.rs`（新）**：8 测（详见验证）。

## 验证（定向；全量未跑（多窗口令），未打包、未推送、未建 worktree）

- 严格语料 `WAR3_REQUIRE_DOTA_CORPUS=1`、`TMP/TEMP=.local/tmp`、测试 exe 走
  用户 Temp 通道（`.local/run_test_temp.sh` 同配方）：
  - 新套件 `hud_minimap_content_r656` **8/8**（t01 色索引单源向量〔no-game
    臂全谱＋负槽 None〕／t02 中立槽域／t03 雾关臂／t04 可见性写核 fixture
    ／t05 组色语料 16 档机械解码／t06 真实 DotA 车道〔真三文件脚本
    config+main 完成＋`SPO` 显式运行一次＝首波 30+ 真实单位读数；零写网格
    全体 Hidden 如实；ping 环空如实；覆盖框缺席如实；`matrix=absent`〕
    ／t07 恒等阵转录面 sanity／t08 计划组装审计）。
  - 同域回归六套件全绿：`render_team_color_e0279` 25／
    `world_scene_owner_team_e0264` 2（单源迁出回归）／`hud_minimap_click_r351`
    5／`hud_minimap_normbox_supply_r469` 8／`hud_minimap_runtime_r652` 6／
    `battle_hud_e0333b` 12。
  - `cargo check -p war3 --lib --features "render fontraster"` EXIT=0；
    `cargo check -p war3 --bin game_client --features "render fontraster
    win32"` EXIT=0（两 warning 均他窗在途件 world_build.rs `unitui`／
    cmd_tooltip.rs `ability_hotkey_matches`——非本窗面不代修）。
  - 触及件 rustfmt：本窗件 CLEAN（content.rs/minimap_content.rs/套件件/
    team_colors.rs/minimap.rs）；world_entry.rs/world_scene.rs/main.rs 三处
    fmt diff 均他窗已落库件/既有漂移（gpu.rs 模块·mod 排序）不代修。
- **实跑勘正三笔**（期望误设·机械读数为准）：①零写雾网格缺省查询态＝
  MASKED(1)（黑掩表 0xffff＋掩开关开——首版误设 FOGGED）；②覆盖框矩阵约定
  ＝产品相机矩阵喂入角点爆量（x 合理/y -1.7M）＝设备矩阵存储域/组合序未证
  ——bin 覆盖框降级结构化缺席（`coverage=None`），恒等阵转录面 fixture
  验自洽（`viewport_coverage` 显式输入面维持）；③同 far 下近/远相机覆盖框
  宽近同（5118.19）＝框为近远两深平面角点并集远平面主导，非地面足迹
  （Draw 裁剪环语义沿留）——首版「远距覆盖更宽」期望误设。
- LNK1104 收敛实录：共享 target 陈旧 proc-macro dll（document-features/
  windows-implement/windows-interface/bytemuck_derive/thiserror-impl/
  zerocopy-derive 六单元）定点删除换新链自愈循环全过（非新拦截＝12-21
  批次产物覆写被拦）；隔离 target（.local）freetype 冷编仍撞路径拦截
  ＝既有配方记忆维持（仓外路径才可冷编）。

## 未决项（登记移交）

1. **矩阵真实供给**（R652 需求①②③原样，本窗复核确认零在档）：
   `FUN_6f1a8330` 逐指令转录＋黑盒 9 元完整向量；三 ctx 突变站；
   `+0x168..+0x174`/rect A 运行期来源；`+0x654/+0x678/+0x69c/+0x708/+0x6e4`
   重建前既有元素的 ctor/初始化写方。闭合后：`interaction.rs` 注入 m_local、
   `content.rs` 注入世界→箱映射即可落像素（数据面已就绪，零重接线）。
2. **车道迷雾写核零生产写方**：视野累加链 `FUN_6f233e90` 单位循环未接线＝
   雾网格零写→组点查询全体 Hidden（真实车道测试如实钉读）；接上写核后内容
   面自动出点（模型零改动）。
3. **`[+0x23c]` 组色表引擎写方**未证：产品以语料 TeamColor 解码值供给显式
   输入（E-0264 语料钉值路径），不冒充引擎采样链。
4. **点几何**（尺寸/英雄/建筑形状差异）、**迷雾罩层**（雾色域九键语义）、
   **pass2 非地面分类**（z≠0 判据的运行期供给）：未证沿留。
5. **小地图功能按钮**（四钮命中/状态）：证据未闭合到运行期＝未动。
6. **右键交互**：R353 定谳点击体=AllyPing 命令支、相机跳转=拖拽域；产品
   左键按下+拖动同驱 `camera_pan_to` 的差异口径维持 R652 登记。
7. **真车道英雄行**：DotA main/SPO 期无英雄创建（真图读数）——英雄标记的
   真实车道验收待酒馆拾取链车道路径（归购买/选英雄窗 lane 消费）。
