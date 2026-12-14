# 开发任务书：相机链收尾（CAM-FINISH，取证窗＋写码窗两阶段）

> 2026-12-12 WORLD-BLANK-W 班段（R255/R256/R259/R260）收尾移交。本任务书含**两阶段**：
> 阶段一取证窗（纯取证零码）、阶段二写码窗（纯消费）——按项目「取证与写码分窗」纪律
> **先开阶段一窗做完，再开阶段二窗**；两窗各自建任务记录、各自提交推送。

开工前先完整读项目记忆 war3rs-window-common-prompt（窗口公共纪律：身份核对、开工流程、查库、REA 桥、构建环境、多窗构建、提交、验证与收尾）并照做；本机路径 `C:\Users\Administrator\.zcode\cli\memories\projects\war3rs-c77917f49ec1234c\memory\war3rs-window-common-prompt.md`。找不到这个文件就停下报告用户，不要凭印象补纪律。另读本班四份任务记录对齐现状：`.zcode/plans/world-blank-w-20261212.md`、`cam-w-20261212.md`、`cam-tween-w-20261212.md`、`cam-noise-w-20261212.md`。

## 现状基线（本班已收口，不要重做）

- 提交链：`54b4ca05`（R255 CinematicPanel ctor 隐藏）→ `335b4fe8`（R256 对局相机接线）→ `d45257e0`（R259 补间推进体）→ `e08c19ed`（R260 噪声/旋转纯函数核）；开工 fetch 后以实际 HEAD 为准。
- 产品现状：进入对局＝默认相机（Reset 表 dist1650/AOA304°/ROT90°）俯视地形＋4932 场景实体；`CAMERA-GAME` 结构化行（变化才打印）；HUD 首帧 0 quad 基线（CinematicPanel ctor 隐藏＋控制台皮肤缺）；PLAYABILITY=false 红线维持。
- 在库产品承载：`world_entry::camera_state()/camera_step_dt`、`camera_fog/camera.rs`（CameraState＋step_tweens）、`camera_fog/noise.rs`（走值核/应用/合成纯函数核）、`bin/game_client/game_camera.rs`（from_state 单一源）、`WorldModelsGpu::override_camera`、`TerrainGeosetGpu::write_view_proj`。
- 台账注意：R256/R257 班中与并行窗撞号（双 R256 已成事实他窗已注记）；开工**实读台账末节取新号**，前沿行含本窗预取号即按「先落库保号、后到让号」改号。
- 实跑配方：`.local/world-blank-20261212/drive_dota.py`（离屏窗口 y=-30000＋PrintWindow 800×600；帧面=纯数值像素统计非视觉判读）；隔离树配方见公共纪律（git archive HEAD＋本窗文件叠加＋独立 CARGO_TARGET_DIR）。

## 阶段一（取证窗 CAM-EV3，纯取证零码）：铺齐写码前的证据洞

全部零桥 capstone＋在库 raw 复读优先（共享桥 `node D:/tools/rea-snapshots/rea-job.mjs --status` 判活，冷则按公共纪律报用户），按性价比排序：

1. **世界视图消费归属**（E-0323 CAM-EV2 沿留㊁＋E-0254 FUN_6f37be80 ECX 归属）：FUN_6f37be80 体级＋调用链——定谳「模式 0 世界视图取 CCameraWar3 槽缓存还是场景相机」，eye/target 接线正确性的收口键。
2. **up 源域**（E-0295 未决④）：对局相机（CCameraWar3）视基构造体的 up 三角度源域——定位 FUN_6f190210 同族在世界带的 up 构造体（0x6f3789xx 世界带基 A 写站＝E-0295 事实㉑未读体，从它反查），钉 a0/a5/a6↔域值映射。
3. **旋转角积分源**（CAM-EV ⑾ 余项）：`+0x4ac` 旋转角载体的时间推进写方（FUN_6f342020 Tick 内读、写站普查）——SetCameraRotateMode sweep 补间语义。
4. **eye 侧噪声应用段**：Tick 内 source noise（+0x31c 使能）施加体——⑽ 只钉了 target 侧（esi），eye 侧对称面补齐。
5. **FUN_6f341a70 体级**（边界投影+9 点地形采样；A6.4 只有调用形，执行台是恒等替身）：钳制域与采样式——边界钳制刀的前置。
6. **CinematicPanel 显示触发源**：vt+0xd4 对该帧的施加方普查（过场模式族——E-0193 消费注记沿留）。
7. **控制台皮肤运行期路径**：ConsoleUI（SIMPLEFRAME）皮肤纹理写方——E-0209②「走运行期代码路径」的具体体（ConsoleTexture* 键消费站；E-0183① war3skins 链在档作语料面）。
8. **滚轮 OnWheel 三数**（ADR-0018 残留）：从 FUN_6f149710 视图注册链定位战略视图类 vftable 取槽 17（OnWheel 体）——静态续探路线 ADR-0018 已写明；若静态成本超窗内预算，如实登记留他机动态探针，不强凑。

交付：对应 E-ID 增补节或新档＋零桥探针/摘要（双跑同哈希）＋每面「落码契约」小节（输入/公式/对拍预期）。**本窗零 crates/ 触碰。**

## 阶段二（写码窗 CAM-TICK-W＋CONSOLE-W，纯消费）：把阶段一交付接完

按证据就绪序逐刀，每刀独立小提交（可在一窗内多刀，提交粒度按刀）：

1. **Tick 接线**（消费 ⑻–⑾ 既有核＋阶段一 1/4）：`CameraState` 增噪声走值态实例化（target noise 使能门 +0x1e4 语义）；渲染读面（`game_camera::from_state` 或新增 `render_target_position()`）按 ⑽ 公式施加 target 侧噪声偏移（基线=committed target 每帧重导出非累积，R4 注记）；`camera_step_dt` 扩为 camera tick（噪声 gen 推进＋⑾ 旋转 mode=2 合成若角源已证）。gen 步长/寿命/系数=显式状态输入（⑿ RNG=沿留㊁不猜）；eye 侧只接阶段一取证交付的部分。
2. **up/视图归属落码**（消费阶段一 1/2）：按定谳改 `from_state` 的 up 承载（一般式三角度或维持 ẑ＋对局域映射），同步更新 `game_camera_render_e0323` 契约断言。
3. **边界钳制**（消费阶段一 5）：Pan/Tick 路径 target 钳制（若体级取证闭合）。
4. **控制台皮肤**（消费阶段一 7＋E-0183①）：ConsoleUI 皮肤纹理面落码——ConsoleUI/ResourceBarFrame/UpperButtonBarFrame 首帧 quad 从 0 恢复原版基线（新钉值须六套件基线再勘正＋离屏实跑对照）。
5. **滚轮 zoom**（仅当阶段一 8 静态闭合三数）：WM_MOUSEWHEEL→格数→distance 补间直建通道（FUN_6f341600 形＋FLT_MAX 哨兵门）；否则登记留他机。
6. **CinematicPanel 显示触发**（仅当阶段一 6 闭合）：触发源建模＋产品承接位声明。

每刀验收：新套件（真字节/摘要独立模型钉值，不抄产品输出）＋同域回归（camera_tween_step_e0323 / camera_noise_e0323 / game_camera_render_e0323 / battle_camera_fog_e0323 ＋触及域）＋`cargo check`＋rustfmt/行尾守卫；相机行为面以 debug game_client 离屏实跑对照（drive_dota.py 配方；主树被并行窗破编译时走隔离树配方）。**全量未跑（多窗口令）如实登记。**

## 红线（不做清单）

- 不做视觉判读/OCR；不启动 War3.exe/attach（AGENTS.md 现行令）；不自启 release/出包（用户令 2026-12-12）。
- 重定目标 RNG 词流真字节化（CAM-EV 沿留㊁）＝沿留不猜；x87 通道值流不可用边界照 CAM-EV 执行台注记。
- 证据不闭合就登记待取证，不猜步长/限值/映射（ADR-0018 滚轮硬门先例）。
- 他窗在途件（menuflow M 件、bsev13 系未跟踪件等）零触碰零卷入；撞号按实读台账改号＋注记。

## 收班

每刀任务记录（目标/证据 ID/依赖/未决/范围/验证）＋台账节＋tr-battle 前沿行＋对应证据档消费注记；`window_stage.py sentinel --fix` → commit（只本窗文件）→ push；收尾报告写：已完成分支、实现/证据路径、真实验证读数、未决清单、后续接口。全部阶段收口后写一条项目记忆到对局线 INDEX-battle.md（相机链收尾状态与接口指针）。
