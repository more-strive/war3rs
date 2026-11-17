# 任务记录：E-0260 0x30 调色板蒙皮承载消费刀（W2 写码班线B，2026-11-17）

- **提交实录：7f1c2a75（临时 index CAS，11 文件 855+/73−）→ 被线A 陈旧树
  efdb84ec 短暂整批回滚（我 11 文件全部回退=#29 坑形态反转）→ 线A 自查
  CAS 重放 8cd0c146（树修正+并集保全：我 9 文件/EVIDENCE 双行/TRACKS 双行
  全存活）**。终态核验：HEAD 8cd0c146 全 SAME+套件复跑绿。

- 线位：W2 写码班线B（纯消费零新 REA job）。班前认领按班次提示词执行；同班
  线C（E-0261 运动验证层）/线D（E-0253 U-B6 世界成型）/线E（合帧出图）/线F
  （E-0255 HUD 会话接线）并行在途。
- 消费：E-0260 ②（FUN_6f0f1370 蒙皮核——u8 索引→`[device+0x19c]+idx*0x30`
  调色板 4x3 列主序 行·矩阵+平移、法线免平移、顶点级零多骨加权定谳）+③
  （多骨组语义唯一落点=调色板构建侧，U-① 未定谳）+E-0235 组链刀/ak 班
  （GNDX→MTGC/MATS→节点带；装载侧 0x18 步 `{值,长,u16 指针}` 带）。
- 目标二进制哈希核对：本刀零取证零 attach，未触目标（消费在库 raw
  `out-20261115110001-e235u-draw-bodies-to1l.json`〔Game.dll sha256
  `e04d1716…d0c3a`，subject 逐份断言在档〕+`e0260-animeval-slotchain.txt`
  摘要〔断言 38/38 双跑同 sha256 `c4ba5701…`〕）。

## 证据 ID 与依赖

- E-0260 ②③（docs/evidence/e0260.md）：蒙皮核伪码复读自 e235u raw（在库，
  零重投）；`pfVar15[1]=p1·x+p4·y+p7·z+p10`/`pfVar15[2]=p2·x+p5·y+p8·z+
  p11`/`pfVar15[0]=p0·x+p3·y+p6·z+p9` 三行+法线臂逐式转录。
- E-0235 组链消费刀（e0235.md 档尾）：`resolve_vertex_nodes` 单一源语义；
  ak 班消费段（anima.rs 模块头锚常量族）原样继承。
- 真值探针：`D:/Temp/e0260_anchor/probe_palette_anchors.py`（一次性未入仓，
  刀4 先例）——三模型（MainMenu3d/MainMenu3D_exp/HeroArchMage）GEOS 逐集
  MTGC/GNDX/多骨普查，真档锚值来源；与 bin MODEL3D-SKEL 行（2687）对合。

## 实现范围

- `render/anima.rs`：`PaletteEntry`（0x30=12 浮点 4x3 列主序）+
  `xform_to_palette_entry`（末行舍弃，平移=Xform 第 3 列）+
  `palette_transform_vertex`/`palette_transform_normal`（位置臂/法线臂逐式；
  法线面=证据完备承载，网格无 NRMS 带）；`VertexNodeMap` 扩三域
  `group_of_vertex`/`geoset_of_vertex`/`palette_nodes`（首组员带下标表——
  **U-① 未定谳承载原样，不升级不定谳不猜组合式**）；`resolve_vertex_nodes`
  单走查同产两视图；`skin_vertex` 保留=带下标交叉对拍面。
- 四消费面接线：`entity_render.rs`（EntityBinding 持全 map+snapshot 调色板
  路径）/`model3d.rs`（with_skeleton 入参 `Vec<u16>`→`VertexNodeMap`；
  render_animated=世界矩阵→逐几何集带→u8 直索引；新增
  palette_band_count/palette_entry_total/multi_group_vertices 统计访问器）/
  `game_frame.rs`（ModelFace.vertex_nodes）/`menu_preview.rs`
  （model_vertex_nodes）。**零权重插值引入=如实转录纪律**；多骨组
  `multi_group_vertices` 审计语义不动（②交付）。
- 测试：anima 新 `palette_entry_transcription_anchors`（字面值锚 (59,70,81)/
  (49,59,69)+恒等条目+平移列+两路径对合）+组链测试三域断言；新
  `tests/model_palette_e0260.rs` 五测（真档组链锚 MainMenu3d/ArchMage+t=0
  全 9307 顶点交叉对拍+世界帧 FrameOutcome/统计访问器+零骨架零调色板面）。

## 验证结果（实际输出）

- anima 单测 9/9；`model_palette_e0260` 5/5；回归 model_mdlx_e0235 19/19+
  entity_render_e0235 9/9+entity_model_binding 9/9+render_frame3d 8/8+
  render_game_frame 4/4+preview_pack 7/7+preview_runtime 7/7（features）。
- evidence_index_format 5/5（本刀行改合规；E-0264 行红已被其窗收口）。
- menu_preview headless 冒烟：`MODEL3D-SKEL ok nodes=211 period_ms=33333
  skinned_verts=15979 multi_group_verts=2687`——0x30 换路后统计锚零漂移
  （数值等价端到端）。
- lib（非 test）0 错；menu_preview bin 0 错（features render,fontraster）。

## 未决项与沿留

- U-① 调色板构建体（逐组矩阵=成员矩阵组合积 vs 首员承载）未定谳——本面
  首员承载=未证承载注记原样（E-0260 未决①不变）。
- U-② 单位动画求值体（0x6f74x 带 515 函数）不变。
- NRMS 法线带消费（`palette_transform_normal` 已备）=后续渲染刀。
- 本真档锚=静态绑定姿态骨架求值（anima 工程承载族）之上的调色板路径；动画
  插值/四元数布局承载族原样（E-0235 刀10·⑤班声明不变）。

## 竞速与坑（实录）

- **他窗整存覆写卷 hunk**：render_frame3d.rs 我方适配 hunk 落后，他窗提交
  5c23da42（合帧出图刀）以旧副本整存覆写该文件，卷掉未提交 hunk→官方门禁
  红编译；在 5c23da42 新形（TerrainLayer 三态+FrameOutcome.terrain_textured）
  上重落同语义 hunk 后 8/8 绿。防再犯=共享文件 hunk 落后即刻暂存或提交，
  不留「先改着」状态过他窗提交窗口。
- **他窗 WIP 挡共享 lib test 目标**：W2 线D 未跟踪 `order_validation.rs`
  cfg(test) 段红（闭包 Copy）+game_client bin 测试 HudSessionLink 红——均
  归其窗；本刀验收走非 test lib+各独立测试目标+bin 冒烟（cfg(test) 段不入
  集成测试目标编译单元）。
- **新测试文件自持**：真档锚测试放本刀自有 `model_palette_e0260.rs`，不触
  他窗在途的 render_game_frame.rs/frame3d.rs（其 TerrainLayer 迁移在途）。
- 探针坑二则：MDLX 顶层头=4B 魔数无长度域（pos 起点 4）；GEOS 子块=
  `[tag][count][data]` 计数形非长度形（FUN_6f82dc70 转录读法）。
