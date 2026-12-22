# 实际地图三维场景提交审计与增量 GPU 模型登记

## 范围与证据

追踪地图与脚本供给、CPU 模型/地形装配、裁剪和 GPU 发射。基准 SHA-256 与 EVIDENCE 一致：War3.exe 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2，Game.dll e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a；真实地图 f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c。仅消费库内证据。

E-0249 面①/消费注记二和 E-0281 约束场景实体→资源→多实例路径；E-0264 增补④的 FUN_6f324c90 / FUN_6f339390 约束同一模型的不同队色槽；E-0326 增补二⑧⑨的 FUN_6f13e0f0 约束 PRE2 模板共享、宿主分实例。E-0268 地面路径、E-0300 地形与水面、E-0235 MDX、E-0274 GEOA 和 E-0323 镜头用于审计。E-0335 属于对局输入与命令链。

## 写码契约与验收输入

CPU 场景模型表按路径、队色和替换纹理键只追加。修正 GPU 模型索引只在初始化装入的问题。新模型登记后应能得到 GPU 下标并进入实例列表，旧下标和粒子宿主保持稳定，读档失败槽继续记录失败并无 GPU 下标。用真实资源测试首次装配后追加模型或队色变体，检查刷新前后的下标、实例数和幂等性。

材质提交计数应在实际 draw_indexed 发射处累加，覆盖普通实例批与独立姿态，GEOA 隐藏层不计入。计数反映编码命令，片元可见性另行核验。

## 补充写码契约

E-0098 / E-0130：地图嵌套 MPQ 在生效链优先，模型、TEXS 和 PRE2 的读取复用同一个地图优先闭包。地图成员不可读时继续查安装档，两处均失败时保留读取原因。地图安装/读取通道只在三维场景使用。

E-0323 增补 C5、E-0254 和现有窗口接线：离屏相机在首次 camera_step_dt 前接入同一 W3E 高度回调。真实 DotA 开局日志应与窗口入口及四组合装配测试给出的目标三坐标一致。

E-0046 的 FUN_6f6f0260 装载分派已有实现。地图导入模型装入后暴露显式 TEXS 路径 SharedModels\TeamGlow00.tga。场景贴图按显式后缀调用现成 TGA 解码，输出 BGRA 转 RGBA 上传。BLP 继续按 mip0 路径读取，读档和解码失败继续保留路径。验收用该模型的实际 TEXS 槽，确认上传载荷尺寸与真实纹理解码相符。

## 实现与复用

- render/world_scene.rs 让初始 doo 和后续脚本单位共用 MapArchive::read → 现有安装资源读链，沿用 ModelFace、ReplaceableTexture 和队色槽装配。对同一模型的网格、TEXS 与 PRE2 模板输入应用同一层级。game_frame.rs 复用 tga::decode、render::texture::bgra_to_rgba 和既有 BLP 解码。真实导入路径 war3mapImported\final_export.mdx，TEXS 显式引用 SharedModels\TeamGlow00.tga。两处缺口先后闭合。
- render/world_scene/gpu.rs 复用 Model3dRenderer::with_skeleton、world_display_sequence、mapped_draws 和已有 PRE2 宿主对账。首帧与增量共走 sync_models。windowed.rs 在对账、步进和姿态上传前登记增量模型。
- Model3dRenderer::emit_instances 在现有 pass/distance 门、GEOA 门之后累计 draw_indexed 命令。Frame3d 汇总普通实例批和单实例姿态批。离屏 逐材质带审计，窗口首帧记录候选、裁剪后实例和编码命令。实例数、部件数、编码命令与片元覆盖各有独立口径。
- headless.rs 复用 W3E ground_z 回调与 game_camera::from_state，数值参数沿用当前证据链。脚本建筑分类复用 objinfo::resolve_unit_obj_fields，脚本特效记录读取 FxEnvState::effects。未新增 HUD、小地图或购买业务逻辑。

## 实际地图与 GPU 验证

- 真实 DotA 语料 W3E 角网格 129×129、地表单元 128×128。1,024 地形块、9 地表纹理载荷、2,896 Geoset 发射条目。悬崖/斜坡审计 2,233 条。水面 120 块、1,133 四边形、45/45 纹理。
- 5,320 CPU 实例、5,299 可绘制、0 标记隐藏。3,871 可破坏物、1,061 装饰物、266 地图物件（245 可绘制）、122 脚本单位（116 已归为建筑、6 分类未明，122 可绘制）。地图物件剩余 21 个缺少可绘制绑定。
- 158/158 模型变体装载成功，134 个纹理路径、352 个模型纹理槽、0 读档/解码失败，481 个构建材质部件、157 个具备骨架与顶点绑定的模型。解析 PREM 0、PRE2 109、RIBB 10、挂点 287、灯 15。以上组件以模型变体计，可能重复同一模型路径。脚本特效账本开局为 0，本次未覆盖后续脚本特效的生命周期。
- 近卫槽 1 和天灾槽 7 直进离屏均退出 0，各编码 447 个逐趟带、173 个距离带绘制命令。8 帧与 24 帧预算分别产生 96 和 143 PRE2 批，水纹页分别为 2 和 7。离屏入口使用完整的世界模型列表。
- 天灾槽 7 自产窗口程序呈现 24 帧并退出 0。首帧 5,299 个模型候选，裁剪后 143 个实例、61 个逐趟带、18 个距离带绘制命令、30 个 PRE2 批，splat GPU 绘制 0。裁剪数量来自窗口提交路径，尚未验证每个被裁实例的独立原版对照。
- 四组合入口测试分别调用菜单 Play 交接与直接启动，脚本目标均 (-6990,6840,1024)，可绘制分布相同。离屏与窗口实测目标同值，FOV 1.221731 rad，near 100，far 5000。800×600 和 1280×720 投影矩阵单独验证，实际窗口 GPU 运行宽高比 4:3。
- 定向套件实际输出：game_camera_render_e0323 3/3、model_palette_e0260 5/5、render_frame3d 13/13、tga_e0046 9/9、world_scene_threemaps_e0282 2/2、game_client::dota_scene_entry_parity 1/1。三图 GPU 回归覆盖初次装配之后追加单位模型与队色变体。game_client 定向 cargo check 通过，保留已有未使用项告警。首次三图套件遇到系统 TEMP 根拒写，改用 .local/scene-gpu-audit/temp 后通过。全量未跑（多窗口令）。
- 可重查日志位于 .local/scene-gpu-audit 的 headless-slot1-verified.log、headless-slot7-verified.log、windowed-slot7-verified.log、regression-tga.log 和 entry-matrix-tga.log。未启动原版、无 attach、无新 REA job。

## 小地图交接与未决项

- 小地图可取 W3E 的角点原点和尺寸，按 render::world_coords::CELL_EDGE 将格数转换为世界单位。该语料的地形外包范围为 x/y 各 [-8192,8192]。地图脚本的相机边界单独从 WorldEntryChain::camera_state().boundary 读取。视图、投影和目标点共用 game_client::game_camera::from_state；E-0333 的小地图专用矩阵及视口覆盖框仍按其既有证据域接线。
- 悬崖投影阴影日志明确为 shadow-presented=no。单位和建筑阴影、昼夜场景灯、地图雾以及战争迷雾的三维 GPU 供给仍待闭合。
- 当前帧已提交距离材质带。通用世界模型多层全覆盖、距离带全局排序、TXAN/KMTF/KMTA 运行时、GEOA 非零透明度和颜色、世界光照与法线、纹理 mip 链仍需分别核对。RIBB、PREM、模型挂点、地图脚本特效生命周期和真实游玩阶段特效提交仍待验。现有地图记录给出的构造计数保留，未用截图调参。
