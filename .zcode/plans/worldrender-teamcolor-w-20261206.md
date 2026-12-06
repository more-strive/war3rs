# TEAMCOLOR-W 消费刀（2026-12-06，世界渲染线）

## 目标

纯消费写码：把单位模型队色／队辉从「灰阶回退」推进到「按键替换」。权威面＝`docs/evidence/e0279.md`「增补（SPLAT-EV，2026-12-06）」A／B／C 三节＋`docs/evidence/e0264.md`「增补（SPLAT-EV）」头段（Q6 互指句）；验收向量＝`evidence/summaries/splat-ev-static.txt` 第 59–65 行（S10 七检；逐行 `[PASS] S…` 无节标题）；转录依据＝`evidence/parsers/probe_splat_ev_static.py` §10（第 368–402 行，可复跑不改）。**证据档位＝静态钉转录，没有执行台向量**——落码与测试按静态钉，注释与测试名标「静态钉级」。

## 证据 ID 与依赖

- E-0279 增补（SPLAT-EV）A：FUN_6f186f40 参数向与材质表布局（模型门 [model+0x20]、[inner+0x94] bit4 门→队列形 FUN_6f1328c0／直写形 FUN_6f1329b0、写体 FUN_6f135bf0、材质表 [geoset+0x38]{count+0xc,base+0x10} 步长 0x2c、ID@+0x14/+0x18、纹理槽@+0x1c、geoset 数组 [model+0x2c]/[model+0x30]）。
- E-0279 增补（SPLAT-EV）B：站点表（FUN_6f339390 双槽键 1/2；FUN_6f336dd0 键 0x15/0x16；FUN_6f36d230 键 0x15；FUN_6f5da930 键 0x1f；FUN_6f6a6d90 运行期键）。
- E-0279 增补（SPLAT-EV）C：FUN_6f339390 调用方勘误 6→7 宿主（+0x6f335140，总装体 FUN_6f335e90 邻域）。
- E-0264 增补节④／增补（SPLAT-EV）头段：队色索引链（team_color_index／resolve_color_index／apply_team_textures——player_index.rs 既有）。
- 验收向量：splat-ev-static.txt 第 59–65 行（S10）；预期值机械解析不手抄。

## (d) 先读后定——逐实例绑定最小改法（动手前记录）

读面：`pipeline.rs` 逐部件绑定（618–652 白贴图垫、703–707 `part.texture_slot`→视图绑定）、`entity_render.rs` 快照面（PartTexture 146–152、578–593）与绑定入口（bind/bind_with_plan/bind_inner@279–430）。

**读后定谳**：
1. 产品网格**已逐实体**——`bind_inner` 每次绑定新建 `ModelMesh`（entity_render.rs:378），`bindings.insert(entity, binding)` 逐实体持有；「模型共享」只发生在 `MdlxModel` 资源层（`ModelResource::Present(Arc/MdlxModel)`）。⇒ 逐实体队色＝绑定期按该实体的队色输入建网格，**无需运行期共享视图表**。
2. `pipeline.rs` 逐部件绑定读 `part.texture_slot`（703–707），队色槽经建网格期写进 `MeshPart.texture_slot` 后**自动生效**——pipeline.rs **零改动**（任务书列它为「仅 (d) 的绑定」，读后定谳为零改）。`entity_render.rs` 快照面同（读 part.texture_slot→Bound{slot,path}），**零改动**。
3. 最小改法＝**新增入口不改旧签名**：`ModelMesh::build_with_team(model, team: &TeamColorMeshInput)`（mesh.rs；两张队色纹理路径先登记进 `texture_paths` 再换算槽对）＋`EntityRenderRegistry::bind_with_team(..., team)`（entity_render.rs；bind/bind_with_plan 内部传 None）。旧 `bind`／`bind_with_plan`／`build`／`build_menu` 签名与全部既有调用点（含 menuflow/assemble.rs、game_frame.rs、battle_unit_anim_* 套件）**零改动**——不碰清单（menuflow/**）与未点名套件因此不被波及。
4. 批内混玩家：逐实体绑定各自带 `TeamColorMeshInput`，批渲染只读逐部件槽——无共享可变态，天然混玩家。引擎侧「模型是否跨单位共享、队列形何时冲刷」未取证——产品逐实例方案是产品架构面，注记写明，不写成引擎语义。
5. 队色纹理供给契约：两张队色纹理路径由调用方计入 `supplied_textures`（缺失面如实报 Missing）；路径格式归 corpus_paths（team_colors.rs 既有），装载域=render 装载域（同选圈边界，沿留）。
6. 屏上验证只用既有测试面（entity_render_e0235 同类 CPU 快照软验），不新增 bin 子命令；WARP 帧面不进本刀（队色纹理解码/上传链沿留）。

## 实现范围（四件）

- **(a) 键匹配替换纯核**（A 节；S10 第 59–62 行）：新 `render/team_colors/texture_slot.rs`——运行期材质表视图（逐 geoset 材质记录：id0/id1/纹理槽）＋`slot_set(table, key, texture, shape)`（队列形：FUN_6f132ca0 匹配门扫 +0x14/+0x18 两 dword→写体仍只认 +0x14；直写形：只认 +0x14）＋两形枚举（bit4 只落门与形名，不解释）＋MDLX 适配（replaceable=匹配键、texture_id=TEXS 下标，句柄映射显式闭包；id1↔MDLX 字段对应未取证=显式输入缺省 0）＋常量/站点表钉 S10 第 59–65 行。
- **(b) 双槽算子＋逐层有效纹理表**（B 节；S10 第 63–65 行）：player_index.rs 增 `replacement_operators`（键 1←TeamColor[索引]、键 2←TeamGlow[索引]）＋`effective_layer_textures`（模型＋队色下标＋句柄 ⇒ 逐层有效纹理；无输入 ⇒ 全层维持）；键 0x15/0x16/0x1f/运行期键只登记常量不实现。C 节勘误：team_colors.rs 头注补 7 宿主指针一句；player_index.rs FN_TEXTURE_SLOT_SET 旧参向注记按 A 节勘正。
- **(c) 灰阶回退改按队色输入**：texture_slot_for／registered_slot 增 `team: Option<&TeamColorInput>` 参数（replaceable==1/2 且有输入 ⇒ 对应队色槽；无输入 ⇒ None 维持；其余 replaceable 值维持 None）；layer_anim.rs 两调用处（157/173）与 LayerAnimTable::build 穿线；mesh.rs 建网格改走新签名（build 旧入口传 None=行为不变）；frame3d.rs 第 44 行契约句改写；model3d.rs 模块头文档句同步。
- **(d) 逐实例绑定**：按上文最小改法落 build_with_team＋bind_with_team。

## 文件面

`render/team_colors.rs`（头注勘误指针）、`render/team_colors/texture_slot.rs`（新）、`render/team_colors/player_index.rs`（(b)＋参向勘正）、`render/layer_anim.rs`、`render/model3d/mesh.rs`、`render/model3d.rs`（文档句）、`render/entity_render.rs`（仅 (d)）、`render/frame3d.rs`（仅契约句）；`render/mod.rs` 预计零改（texture_slot 挂 team_colors 下，layer_anim 已挂载）。不碰清单：terrain_cliff_fallback*／terrain_cliff_glstate.rs／selection_circle/**／unit_shadow/**／frameui*／world_scene/**／menuflow/**／world_runtime/**／game_hud/**／game_input/**／script_runtime/**／bin/**。新测试 `tests/render_team_color_e0279.rs`（单文件，不落子模块目录）。

## 未决项（登记不改）

1. [model+0x94] bit4 语义与队列冲刷时机未取证（只落门与形名）；入队体 FUN_6f197840/FUN_6f136e20 语义未取证（queued_gates 只记门命中）。
2. +0x18 第二 ID dword 与 MDLX 字段对应未取证（适配 id1=显式输入缺省 0；队列形门扫描按 A 节照录）。
3. 键 0x15/0x16/0x1f 与运行期解析键的纹理语义不在证据内（只登记常量）。
4. 顶点色通道（team_colors.rs 头注未决③）不在本刀。
5. 零柄释放守卫未取证（releases 计数按「旧纹理非零才计」承载＝产品口径，登记）。
6. S10 第 63 行宿主回溯 0x6f5da920 与 B 节体名 FUN_6f5da930 差 0x10（探针 entry_of 无 int3 垫启发式在案）——常量表按 S10 第 63 行机械值，注记 B 节体名。
7. 菜单路径（build_menu）无队色输入入口＝沿留；队色纹理 BLP 解码与 GPU 上传链沿留。

## 验证（定向口径，全量未跑〔多窗口令〕）

新套件 render_team_color_e0279（预期值自 splat-ev-static.txt 第 59–65 行机械解析）先红后绿；同域回归≥任务书「至少含」15 项逐项勾对：battle_upres_e0264／team_shadow_e0264／selection_circle_e0264／entity_render_e0235／entity_model_binding_e0229_e0235／render_frame3d／model_mdlx_e0235／model_layer_audit／menu_layer_flipbook_e0303／menu_layer_alpha_e0303／menu_texanim_e0303／menu_texs_wrap_e0303／menu_bg_material_table_e0303／spritelayers_e0233／evidence_index_format，另加被改函数引用 grep 取全；cargo check -p war3 --all-targets；单文件 rustfmt --edition 2021。隔离树取数（git archive HEAD＋本窗文件，独立 target）。

## 验证结果

- **开工核对**：git log 开工 HEAD=838eb447（派出）；班中 HEAD 八度前移——d3dae25d（HUD-W3 对局线 crates）→35370aa4／084971dd／5e674df3（纯文档）→c7e1af11（M-MISC-W1 菜单线 crates）→704161cc（UANIM-W4 对局线 crates）→fc34e81c／a3c06d7e／1d12f15c（M-MISC-W2 菜单线 crates）＝终基，全部与本窗文件面（render/team_colors*＋layer_anim＋model3d*＋entity_render＋frame3d）零交集；crates/ 四度有变按取数基守卫四基换基重验（d3dae25d／c7e1af11／704161cc／1d12f15c 各整单重跑）；AGENTS.md 用户令段重读（多窗口令 2026-12-05 生效中——全量未跑）。
- **先红**：隔离树（git archive d3dae25d＋测试文件、独立 target）`cargo check -p war3 --test render_team_color_e0279` EXIT=101＝缺 API 17 错（texture_slot 模块/replacement_operators/effective_layer_textures/TeamColorMeshInput/TeamTextureHandles/LayerEffectiveTexture/snapshot 2 参形）——隔离 lib 本身零错（HEAD 干净态）。主目录共享树 lib 有他窗在途错（UANIM-W4 world_runtime 面 MSG_0XD0159 等 8 错，零本窗因果）＝按任务书隔离树取数。
- **后绿**：新套件 `render_team_color_e0279` **19/0** EXIT=0（隔离树；中途 1 自纠＝对局构造层动画表为空表的设计面误设断言，改经部件槽/直建表承载——产品码零因）。rustfmt --edition 2021 --check 9 文件全过（write 后复 check 清；layer_anim/player_index/entity_render 行尾由 autocrlf 归一＝blob LF 形，diff 零整文件翻转核过）。
- **定向回归（首跑，fmt 前）**：39 个二进制〔新 1＋任务书「至少含」15 项逐项勾对全取＋被改函数引用 grep 取全 23（ModelMesh::build/EntityRenderRegistry/LayerAnimTable::build/texture_slot/PartTexture 引用面归一）〕＝**311 过 1 挂**；挂＝`menu_panel_alpha_fix_e0307` 的 `warp_top_right_panel_parts_render_nonzero_at_stand` part#9 2991≠2990——**纯 HEAD 基线复跑同值**（隔离树回退本窗 9 文件后单跑该套件仍 2991≠2990 EXIT=101）＝HEAD 既有非本刀（R100 在档实案 e0307 既有红）。fmt 后终版重跑读数见下节。
- **最终定向回归（fmt 后终版字节）**：39 个二进制全跑（Running 计 39）＝**311 过 1 挂 EXIT=0**（run.sh 三道门过：清单 39 项逐个 `--test` 显式、日志头核对、套件文件存在断言）——读数与首跑逐位同（fmt 零语义）；挂＝`menu_panel_alpha_fix_e0307` part#9 2991≠2990（同上 HEAD 既有归因）。任务书 15 项清单逐项勾对＝全取无缺（脚本集合差＝空）；被改函数引用 grep 取全 23 套件在册。
- **换基重验（取数基守卫）**：班中 crates/ 四度有变（c7e1af11／704161cc／fc34e81c·a3c06d7e·1d12f15c 落库）触发守卫——四基〔d3dae25d／c7e1af11／704161cc／1d12f15c〕各重归档＋本窗 9 文件重同步＋39 套件整单重跑＝读数逐位同（311 过 1 挂；挂件与归因同上）＝四基四跑一致。
- **cargo check**：`cargo check -p war3 --all-targets` 四基各一遍全 EXIT=0 零错。
- **账目（收班节回填）**：收班前重读 git log＝HEAD 前移史如上；blob 自当时 HEAD 重建（build_blobs.py 锚恰一断言＋逆替换/前缀自证）；文档门 evidence_index_format 隔离树置入五 blob 后实跑（读数见提交消息）；提交号见提交消息/收班回执（本档与提交同笔，无法自引用）。

## 账目

e0279.md 文末「消费注记四」；e0264.md 文末指针段；世界渲染台账 w44 第㉕轮；TRACKS 三处（TR-RENDER 现状句／台账末节索引㉕前插／前沿行 ⓪ 换轮·旧㉔降此前）；EVIDENCE E-0279 行开发列消费 token。
