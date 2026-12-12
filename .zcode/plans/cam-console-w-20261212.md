# CAM-CONSOLE-W 任务记录（2026-12-12，控制台 Texture 面发射刀，battle 台账 **R268**〔开工实读前沿 R267（CAM-EV4）顺延；班中 CAM-FINISH-W R265／WSIM-EV16 R266 先落〕）

## 目标

CAM-FINISH 阶段二刀④：消费 E-0323 增补 CAM-EV3 ⑦ 语料定谳（控制台纹理=帧定义声明侧）——ConsoleUI/ResourceBarFrame/UpperButtonBarFrame 首帧 quad 从 0 恢复原版基线。刀⑤（滚轮 zoom）刀⑥（CinematicPanel 显示触发）证据未闭合＝不落码（ADR-0018 硬门＋CAM-EV3 ⑥ 三通道负结论维持）。

## 证据 ID（纯消费，零新 REA job）

- **E-0323 增补 CAM-EV3（1448161d）⑦**：语料三档直读（ConsoleUI.fdf 9 Texture 面 sha16 76a3208eef2cbfa8／ResourceBar.fdf 3 图标 88a62703a9a8a023／UpperButtonBar.fdf f185b4f4dc4d7eca；DecorateFileNames 裸名链）；②表述收窄（无 Backdrop 面≠无 Texture 面）。
- **E-0183①**（裸名→war3skins 键→皮肤值路径）、**E-0223②**（CSimpleTexture 槽9 调制链）、**E-0223⑤**（名字完成端锚 FUN_6f0c11e0＋texture_flags/modes）、**E-0085**（AlphaMode 四名 DISABLE=0/ALPHAKEY=1/BLEND=2/ADD=3＋锚点表）、**E-0009**（Anchor ID NUM NUM 文法）、**E-0333**（(e)沿留清单 Texture 语句解封）、**E-0255/E-0222①**（FUN_6f0bd8a0 锚写入原语——本窗零桥体转录六参形）。
- 消费注记对齐：e0209.md 消费注记（CAM-CONSOLE）。

## 实现范围

- 发射层：`walk::emit_texture_face`（File/TexCoord/AlphaMode→DrawQuad）＋`texture_index_mode`（modes 同下标入表；既有调用=显式 0）＋Texture 帧与背板路互斥（防双发）。
- 匿名元素帧通道：`FrameBody::def_node`（装载链回填）＋DefNode.tree_id 线程＋`node_of_frame` def_node 回退——无名 Texture 面 name 查不可达=原 0-quad 根因。
- Anchor 单点语句：`Anchor A,x,y`＝同槽父锚（tree.rs 构建期解析→`LayoutInputs::anchor_points`→solver 消费；父矩形=relative）。
- 值侧名字完成：first_frame 变体检索前置 `.blp` 补名（Console 族值无扩展名）。
- `bg_resolver` 并 File 读；DefNode 字面量 37 站机械补 tree_id（v2 锚定脚本；首版花括号扫描对字符串内大括号失衡→回滚重做，班中注记）。
- 基线再勘正：六套件 quad/纹理钉值（基线 12；Ending 增量语义不变）＋新套件 `hud_console_tex_e0209` 4/4。

## 验证结果（定向；全量未跑〔多窗口令〕）

- 新套件 4/4＋六套件重钉全绿（8/8、3/3、2/2、3/3、6/6、12/12）＋树消费回归八套件全绿（19/10/5/8/11/6/17/11）＋`cargo check -p war3 --lib`／`--bin game_client --features "render win32"` EXIT=0＋rustfmt 触及件幂等＋行尾守恒（触及件 LF/CRLF 各守原形零混合——v1 脚本混合事故已整体回滚重做）。
- **debug game_client 离屏实跑对照**（drive_dota 配方）：SUMMARY **hud_quads=12 hud_textures=7**（刀前 0/0）＋PLAYABILITY playable=false 红线维持＋exit=budget。
- 预存破编译登记（他窗域欠账不代修）：`jass_vm_exec_e0211`（variable_events_e0242）12dc7972 串堆迁 core 未同步（NativeBridge 三件/VmSession.strings）＝BRIDGE-FIX-W2 同类——`cargo check --tests` 全目标被其阻断，触及套件逐一定向验证。
- 班中基点注记：CAM-FINISH-W R265／WSIM-EV16 R266／CAM-EV4 R267 三笔先后落库，触及面零交集；本轮机械脚本两版迭代（v1 失衡回滚＝班中事故注记）。

## 未决项 / 沿留移交

1. SIMPLEBUTTON NormalTexture/Pushed/Disabled 状态面机制＝待取证/可写刀。
2. String 面（CSimpleRender 字形）发射与 HUD pass 集成＝E-0333 (e)① 沿留原样。
3. skin 域门显式输入面（玩家种族→[种族] 节值）＝E-0183 增补① 消费口径不变。
4. Anchor 语句 loader 侧调用站（推断面）＝登记；滚轮三数＝他机动态探针；CAM-EV3 沿留㊀–㊅ 原样。
