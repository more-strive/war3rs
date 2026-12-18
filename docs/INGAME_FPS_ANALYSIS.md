# 进入对局后帧率过低的分析

## 结论摘要

**当前结果（`8458e896`）**。同一 1080p 离屏诊断构建打开视域裁剪后，DotA v6.83d 横扫平均从 **48.27 提升到 59.68 FPS**，P90 帧间隔从 **24 降到 19 ms**。最终反序复测横扫平均 **60.90 FPS**，P90 为 **18 ms**。剩余开销主要在场景准备和渲染编码、提交，下一轮以压低慢帧为目标。 [实测数据与剩余优化](#视域裁剪复测与剩余优化)

早期 800×600 的 DotA v6.83d 诊断构建测得约 **20～29 FPS**，帧间隔中位 **35～50 ms**。分段计时和省略实验将主要开销定位到渲染线程的逐帧工作。下表为该轮的历史基线。

| 优先级 | 逐帧开销 | 实测单帧 CPU 中位 | 占单帧比例 | 直接原因 |
|---|---|---:|---:|---|
| 1 | HUD 首帧面 `first_frame_with_controls` | **15～22 ms** | ~45% | 每帧重新用 `Archive::read_file` 核验 9 张 HUD 纹理，读取并解压 2,727,638 字节后丢弃；`HudTextureCache` 的复用发生在核验之后 |
| 2 | `render_frame` 编码与提交 | **11～17 ms** | ~34% | 世界模型逐实例发射（清单 5,053 条、按部件×实例单次 `draw_indexed`）、每帧全部渲染器重跑 `render_animated`、5,053 段实例 uniform 重写；地形 2,919 个发射项全量 `draw_all`、水体全槽扫描；入口无视域裁剪 |
| 3 | 逐实例姿态层 `UnitPoseLayer::step` | **3.8～5.7 ms** | ~11% | 每帧仍遍历全部 4,932 个可绘实例并逐实体哈希查找；实测活跃脚本单位 122（121 个产生姿态），`pose_refs` 又为 5,053 条绘制项建全表（无姿态时也非空，使渲染走 `render_frame_posed` 分支） |
| 4 | 粒子步进与上传 | **1.4～2.0 ms** | ~4% | 191 个 PRE2 宿主每帧 `step_all_from_clock` + `upload_particles` |
| 5 | 场景快照 | **1.1～1.6 ms** | ~3% | 每帧 `world_state()` 快照与 `update_script_units` |

仅第 1 项（HUD 纹理核验）就接近 45% 帧预算之外的全部时间；第 1+2+3 项合计约 31～44 ms，已单独超过 60 FPS 预算。以下为复现、分段计时、代码根因、原版对照、已实施修复与验证边界。

首轮实施了 HUD 纹理核验缓存、共享模型实例化、地形状态去重及姿态层活跃集遍历。后续实现了对局窗口的地形、水面和共享模型视域裁剪。

## 复现基线

在本机使用 `dist/game-client/game_client.exe` 的 release 包直进 DotA v6.83d。800×600 客户区的一轮在 18 秒世界窗口预算内累计呈现 395 帧，约 **21.9 FPS**，平均约 **45.6 ms/帧**。这轮 `game_ticks=0`、`game_ticks_pumped=0`，低帧率在世界 tick 未推进时已经出现。对于 60 Hz 显示器，60 FPS 的帧间隔预算是 16.7 ms。

| 发布包运行 | 客户区实测 | 呈现计数 | 按 18 秒预算折算 | 稳态 10 秒内进程 CPU 用量 |
|---|---:|---:|---:|---:|
| 小窗口 A | 826×626 | 233 | 12.9 FPS | 0.63 核 |
| 大窗口 | 2586×1466 | 200 | 11.1 FPS | 0.38 核 |
| 小窗口 B | 800×600 | 395 | 21.9 FPS | 0.92 核 |

三轮均走 Intel Arc 130T 硬件适配器和 Vulkan，驱动 101.8991，显示器 60 Hz，均按预算退出且世界 tick 为 0。两轮小窗之间已有明显波动（12.9 vs 21.9 FPS），且前两轮在初始客户区尚为 0×0 时请求调整尺寸，表中的尺寸为 4 秒后的实测值。这个对照表明小窗口也会掉帧。分辨率本身的影响量仍需以固定尺寸、重复采样确认。`--ms` 从世界窗口 GPU 配置完成后起算，包含首帧准备，实际退场发生在越过预算的呈现之后。表中是近似整段吞吐。`SUMMARY elapsed_ms` 从程序入口起算，包含地图装载，直接用作稳态分母会低估 FPS。进程 CPU 用量是多线程 CPU 时间差除以墙钟时间，1.0 核代表一颗逻辑核的容量。

包清单标注 `source-commit=388b8488723c4bc4e5db32ca2a2c6b58b8446e0d`，`build-profile=release`，特性 `render, fontraster, win32`。可执行文件 SHA-256 `0be129f726bf47b4e0bc37474c8fb173458c575ae654eb6f47d9ea190a04e4af` 与清单一致。测试机器 CPU 为 Intel Core Ultra 5 225H，地图 SHA-256 `f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c`。用户报障时的包、地图、窗口尺寸和菜单进入路径尚未逐项确认，本次复现对应上述本机直进场景。

```powershell
& .\dist\game-client\game_client.exe --datadir .\testdata\WarcraftIIIFrozenThrone `
  --map '.\testdata\DotA v6.83d.w3x' --window --ms 18000 --prefs-store memory
```

## 逐帧分段实测（profiling 构建）

为定位单帧耗时分布，另用同一提交 `388b8488` 的 `git archive` 源码构建了只加时间戳的 profiling 可执行文件（仍为 `-C opt-level=3`，不改变产品代码，`windowed.rs::frame` 入口至各阶段末尾插入 14 个 `Instant::now()` 差值）。运行参数同上，`--ms 12000` 或 `18000`，客户区 800×600；统计取 `ts_ms >= 7000` 的稳态帧，中位数如下（单位 ms）。两次同构建基线（`detail` / `detail2`）间隔中位分别为 50.0 / 35.0 ms，显示本机存在明显运行间波动，下面给范围内结论：

| 阶段（对应 `windowed.rs::frame` 内一段） | 基线 1 中位 | 基线 2 中位 | 占总阶段耗时 |
|---|---:|---:|---:|
| 取交换链图像 `acquire` | 0.03 | 0.02 | ~0% |
| 输入与帧驱动 `driver` | 0.07 | 0.06 | ~0% |
| 场景快照 `snapshot_scene` | 1.51 | 1.15 | ~3% |
| HUD 域投影（前/后合计） | 0.03 | 0.02 | ~0% |
| **HUD 首帧面与控件 `hud_first_frame`** | **21.64** | **15.32** | **~45%** |
| HUD 字形与缓存 `hud_glyphs_and_cache` | 0.07 | 0.05 | ~0% |
| 相机 / HUD GPU 维护 `camera_hud_gpu` | 0.04 | 0.03 | ~0% |
| 场景与 GPU 准备 `scene_and_gpu_prep` | 0.45 | 0.30 | ~1% |
| 粒子步进与上传 `particle_step_upload` | 1.74 | 1.36 | ~4% |
| **逐实例姿态 `pose`** | **4.99** | **3.75** | **~11%** |
| 水体动画 / 姿态引用 / 相机矩阵 `water_bind_prep` | 0.13 | 0.10 | ~0% |
| **渲染编码与提交 `encode_submit`**（`render_frame*` 整段） | **16.70** | **11.39** | **~34%** |
| `present` 提交交换链 | 0.09 | 0.05 | ~0% |
| 阶段合计 | 48.3 | 33.6 | |
| 实际帧间隔中位 | 50.0 | 35.0 | 20.0 / 28.6 FPS |

说明：`encode_submit` 覆盖 `frame3d.render_frame(_posed)` 的编码与 `queue.submit`，可能包含 GPU 队列/驱动背压等待；`present` 本身仅 0.05～0.09 ms，不能据此排除 GPU 压力。profiling 原始日志与脚本已入仓于 [`evidence/profiling/ingame-fps-analysis/`](../evidence/profiling/ingame-fps-analysis/)（本机工作件仍在 `.local/ingame-fps-analysis/`）。

补充：`profile-posecheck` 轮在姿态步进处追加了一次 `POSE-PROFILE` 打印，实测 `units=122 posed=121 unposed=4932 attached=0 applied=0 deferred=0 dropped=0 anim_len=121 live_events=161`。即进入对局画面后并非“没有脚本单位”，而是 122 个单位里 121 个实际产姿态，但 `step` 仍按 4,932 条可绘实例扫描。早期输出中的 `SCENE-ENTITIES script_units=0` 只反映更早的初始化时点，不能代表稳态对局帧。

### 省略实验与对局态对照

在同一 profiling 构建上用环境变量跳过单项路径（仅用于归因，非产品分支），`--ms 12000`，同样取稳态中位：

| 运行 | 帧间隔中位 / FPS | `hud_first_frame` | `encode_submit` | `pose` |
|---|---:|---:|---:|---:|
| 基线 1 (`detail`) | 50.0 ms / 20.0 | 21.64 | 16.70 | 4.99 |
| 基线 2 (`detail2`) | 35.0 ms / 28.6 | 15.32 | 11.39 | 3.75 |
| 跳过地形层（`TerrainLayer::None`） | 39.0 ms / 25.6 | 17.96 | **10.01** | 4.12 |
| 跳过世界模型层（`world_models=None`） | 29.0 ms / 34.5 | 15.23 | **3.38** | 3.95 |
| 跳过姿态层 `layer.step` | 31.0 ms / 32.3 | 15.23 | 10.98 | **0.00** |
| 同时跳过世界模型与姿态 | 30.0 ms / 33.3 | 19.05 | **4.24** | **0.00** |
| 对局门打开（18 s，`game_ticks=2157`） | 50.0 ms（p90 91 ms）/ 15.9 | 21.76 | 17.33 | 5.72 |
| 对局门关闭（18 s） | 47.0 ms / 21.3 | 19.75 | 16.01 | 5.25 |

可读出的结论：

- 即使把世界模型和姿态层整体去掉（末行），帧间隔仍约 30 ms，其中 `hud_first_frame` 19 ms 左右独占大半；HUD 纹理核验是单项最大且独立的固定成本。
- 跳过世界模型使 `encode_submit` 从 11.4～16.7 ms 降到 3.4～4.2 ms，即世界模型编码本身约 **8～13 ms**；跳过地形使 `encode_submit` 在该轮降 6.7 ms（16.70→10.01），地形/水体编码合计数毫秒。两项存在 GPU 背压叠加，不能简单相加，但世界模型路径明显更大。
- 跳过 `layer.step` 使 `pose` 从 3.8～5.7 ms 归零；同时该轮 `encode_submit` 也降到 10.98 ms，说明姿态步与后续编码共享缓存/内存压力，或彼时 GPU 背压较低；姿态步本身的直接成本按阶段计时为 ~4～6 ms。
- `GATE-OPENED state=GAME_STATE_PLAYING` 的对照轮（注入开局门，仅作对局态估算，不是产品行为）中位帧间隔 50 ms，**p90 达到 91 ms**，整段 19.8 s 仅 315 帧（15.9 FPS）；比门关轮多出的开销主要在 `pose`（+0.5 ms）、`encode_submit`（+1.3 ms）、`hud_first_frame`（+2.0 ms）与 `particle_step_upload`（+0.2 ms），且帧时间抖动放大。这解释了用户体感「进入对局后只有 20 几 FPS」并伴随卡顿。

## FPS 的读数与单帧链路

左下角读数来自 `PresentedFps`，在 `queue.present` 返回后累计一帧，每隔至少一秒用新增呈现数除以实际经过时间。它反映应用向表面提交呈现的频率，显示器完成扫描输出的帧数需另行观测。E-0333 的资源栏 FPS/mem 站与左下角使用各自的数据源，本路径对资源栏传 `fps_source: None`。因此无需用原版计数槽的 `/100` 换算来解释本次 20 多 FPS。 [对局呈现计数](../crates/war3/src/bin/game_client/windowed.rs#L1045) · [采样实现](../crates/war3/src/render/present.rs#L22) · [E-0333](evidence/e0333.md) · [E-0313](evidence/e0313.md)

世界窗口在 `RedrawRequested` 内串行完成取交换链图像、输入及帧驱动、场景快照、HUD、场景模型与粒子准备、渲染命令编码及提交、呈现，再请求下一次重绘（[对局帧入口](../crates/war3/src/bin/game_client/windowed.rs#L407) · [Redraw 事件](../crates/war3/src/bin/game_client/windowed.rs#L1195)）。这里用墙钟给帧驱动供时，窗口没有显式等待固定 25 ms 的渲染节拍；事件循环为 `ControlFlow::Poll`（[事件循环](../crates/war3/src/bin/game_client/phase.rs#L332)）。`WindowGfx` 优先选择 FIFO，配置的最大帧延迟为 2（[交换链取帧](../crates/war3/src/render/window_gfx.rs#L131) · [呈现参数](../crates/war3/src/render/params.rs#L126)）。分段实测中阶段合计与实际帧间隔只差 ~1～2 ms，说明帧率主要由 CPU 阶段串行耗时决定；但在大窗口等高分辨率下进程 CPU 用量降到 0.38 核、FPS 降到 11.1，表明分辨率升高后 GPU/呈现侧也可能成为主导，需要用 GPU 时间戳或固定尺寸重复实验进一步拆分。

## 首轮定位的逐帧开销来源

| 路径 | 当时的实现与实测 | 代码入口 / 证据 | 首轮处理及沿留 |
|---|---|---|---|
| **HUD 纹理每帧核验** | 每帧在 `first_frame_with_controls` 内对 `list.textures` 9 个路径逐个走覆盖链 `Archive::read_file`，命中即读出整个文件（压缩条目解压），读出字节丢弃；实测每帧 9 命中、2,727,638 字节，单独循环计时 15～23 ms，与 `hud_first_frame` 中位 15～22 ms 吻合。后续 `HudTextureCache` 只按表恒等复用已解码纹理，不能跳过前面的核验。 | [核验循环](../crates/war3/src/game_hud/first_frame.rs#L211) · [MPQ 读档](../crates/war3/src/mpq/mod.rs#L264) · [纹理缓存](../crates/war3/src/bin/game_client/frame_run.rs#L23) | **已修复**：`HudRuntime` 绑定期只读的 `archives`/`skins` 之上新增 `texture_presence: HashMap<String, TexturePresence>`（`Direct`/`Resolved(path)`/`Missing`），首次碰到路径时走一次原核验/皮肤回落链并记录结论，后续同路径只查缓存；`skins_resolved`/`missing_textures` 语义不变。预计回收 15～22 ms/帧。 |
| **世界模型逐帧发射** | 开局装配 5,198 实例、4,932 可绘、110 个模型；profiling 帧记录绘制清单 5,053 条（`world_model_instances`）。每帧 `refresh_draws` 重建清单；编码内对全部渲染器调用 `render_animated(t)`（110 个模型每帧 CPU 蒙皮重写），写入 5,053 段×112B 实例 uniform，随后按部件×逐实例 `set_bind_group` + `draw_indexed(seg..seg+1)` 单次发射。`WorldScene::draw_instances` 只过滤显隐/模型/放置，无相机视域筛选。省略世界模型后 `encode_submit` 由 11.4～16.7 降到 3.4～4.2 ms。 | [世界实例枚举](../crates/war3/src/render/world_scene.rs#L672) · [清单刷新](../crates/war3/src/render/world_scene/gpu.rs#L159) · [动画调用](../crates/war3/src/render/frame3d/encode.rs#L347) · [uniform 写入](../crates/war3/src/render/model3d/draw.rs#L157) · [逐实例发射](../crates/war3/src/render/model3d/draw.rs#L318) | **已修复发射部分**：新增 `vs_instanced` 入口与 `instanced_pipelines`，实例缓冲同时作 `VERTEX` 顶点流（槽 1，步进 256B；槽位 3–6 取每实例 MVP 的 4 个 `vec4f`）；无姿态实例按渲染器/部件一次 `draw_indexed(range, 0, 0..count)`，有姿态实例仍走原动态偏移单实例路径与 `render_frame_posed`，绘制顺序与两相深度语义不变。仍待办：相机视域裁剪、未动画模型蒙皮缓存、只写可见实例 uniform。 |
| **地形与水体全量发射** | 地图载入 1,024 地形块、2,919 地形发射项、120 水块。`TerrainLayer::Geoset` 每帧 `draw_all` 遍历全部 2,919 项，每项 `set_pipeline` + 两次 `set_bind_group` + 顶点/索引切片 + `draw_indexed`；水体逐槽扫描有索引即提交。写相机矩阵不缩小发射范围。跳过地形轮 `encode_submit` 降 6.7 ms（16.70→10.01）。 | [地形发射](../crates/war3/src/render/terrain_geoset_gpu.rs#L565) · [水体发射](../crates/war3/src/render/terrain_water_gpu.rs#L538) · [合帧调用](../crates/war3/src/render/frame3d/encode.rs#L320) | **已做状态去重**：`draw_range` 的视图绑定组每段只绑一次，管线/纹理绑定仅在变化时重设，发射序、切片与 `draw_indexed` 次数原样。仍待办：按相机/可见块列表裁剪（原版 `ctx+0x110/0x114` 可见块链 E-0268/E-0300），先测实际可见发射数与 GPU 时间。 |
| **逐实例姿态层** | `UnitPoseLayer::step` 每帧遍历全部 `scene.draw_instances()`（4,932 条）并做 `handle_of` 哈希查找，随后 `poses.retain`；`pose_refs` 再为 5,053 条绘制项生成表，无姿态时也非空，使调用走 `render_frame_posed`。实测 `pose` 3.75～5.72 ms；追加打印确认稳态有 122 脚本单位、121 个姿态实例。 | [姿态步进](../crates/war3/src/render/world_scene/pose.rs#L112) · [姿态引用](../crates/war3/src/render/world_scene/pose.rs#L198) | **已修复**：`step` 直接遍历本帧 `face.units` 并经 `WorldScene::instance_of` + 新增 `drawable_model_at(inst)` 定位可绘实例（去重实体），不再扫描 4,932 条可绘清单；`face.units` 为空时零扫描短路；`pose_refs` 在 `poses` 为空时直接返回空表，调用方走普通 `render_frame`。 |
| **粒子步进与上传** | 开局 191 个 PRE2 宿主，每帧 `step_all_from_clock` + `upload_particles`；实测 1.4～2.0 ms（p90 最高 3.5 ms）。 | [粒子步进与上传](../crates/war3/src/bin/game_client/windowed.rs#L921) | **未改**：记录活跃宿主/批数，按需步进与上传；低负载时可考虑隔帧上传，需与原版粒子时序证据对拍。 |
| **场景快照** | 每帧 `world_state()` 拷出快照并 `update_script_units`；实测 1.1～1.6 ms。 | `windowed.rs` 场景快照段 | **未改**：记录脚本单位数与快照拷贝字节，变化时增量更新。 |

## 裁剪前重建端与原版的机制差异

结论分两类：一类是**原版机制早已取证，但重建端没有把周边缓存/可见性筛选接上**；另一类是**性能预算本身不是静态 RE 的取证对象**，重建端新增的宿主层循环（姿态、粒子、快照）在证据里没有逐帧成本信息，需要运行期 profiling 才能发现。

1. **HUD 纹理每帧重读不是原版行为，且原版机制有取证。** E-0223 记录原版 `FUN_6f197450(flags,0,1)` 为 HTEXTURE 注册入口：先 `FUN_6f194270` 查缓存，未中才按类型装载（`FUN_6f193d20`/`FUN_6f193b30`）并经 `FUN_6f194830` 插缓存，全败才用 `FUN_6f1974f0(0xFF00FF00)` 洋红兜底。也就是说原版对已注册纹理是**一次装载、按名取用**，没有每帧把整张 BLP 再解压一遍的行为。重建端 `first_frame_with_controls` 每次调用都先用 `Archive::read_file` 重新“核验在场”再让 `HudTextureCache` 复用，属于实现层把“核验”和“取用”绑在首帧调用上；静态证据已经给了缓存语义，只是消费实现没按这个语义缓存核验结果。
2. **原版的地面、悬崖和水体提交消费可见块表。** E-0268/E-0300 记录原版每帧由 `FUN_6f721b70` 重建 `ctx+0x114` 可见块指针表（计数在 `ctx+0x110`）。可见性筛选读取块 AABB，水体提交读取块包围球（`FUN_6f726430`/`FUN_6f726500`）。早期重建端对全部 2,919 个地形发射项调用 `draw_all`，之后在 `8458e896` 为对局窗口引入视域裁剪。 [E-0268](evidence/e0268.md) · [E-0300](evidence/e0300.md)
3. **世界模型逐实例发射与逐实例姿态是重建端消费形，取证覆盖的是语义/顺序，不是逐帧成本。** E-0326/E-0332 钉的是 PRE2 宿主、姿态缓冲与两相深度/实例段顺序等行为语义，说明重建端“按实体驱动、逐实例绑定发射”必须保持同样的绘制顺序；但静态 RE 证据没有、也不适合给出 5,053 条实例在每帧 CPU 侧要多少次 `set_bind_group`/`draw_indexed`、多少字节 uniform 重写。重建端选择了最直白的逐实例路径，于是产生了 11～17 ms 的编码/提交成本（省略世界模型后降到 3.4～4.2 ms），这部分是**实现形态成本**，不能归为“原版也这样但没取证到”。本次用实例化管线替代无姿态实例的逐实例发射，同时保留有姿态实例的原路径与顺序。
4. **姿态/粒子/快照的宿主循环是重建端新增代码。** `UnitPoseLayer::step`、PRE2 粒子步进上传、每帧 `world_state()` 快照在既有原版证据中对应的是动画链与宿主生命周期语义（E-0332/E-0326 等），并不存在“原版每帧遍历 4,932 条可绘实例”的事实。因此这类开销属于重建端宿主实现，只能靠 profiling 发现，不能用“原版没这么慢”直接推出实现细节；本次修复也是重建端内部等价优化（单位集合定位实例、空集短路、空姿态表走普通入口），不改变任何已钉原版行为。
5. **原版本机没有实测对照。** 本机禁止启动/附加原版 `War3.exe`，所以“原版不会出现这些问题”依据的是上述静态证据与原版注册表/可见块机制，不是原版帧率实测；也没有做原版与重建端同机帧率对拍。若后续需要原版量化基线，应在允许的取证环境中另行采集，不能伪造。

## 已实施的修复（2026-12-18）

1. **P0 HUD 纹理在场核验缓存**（`game_hud.rs` / `game_hud/bind.rs` / `game_hud/first_frame.rs`）。`HudRuntime` 增加 `texture_presence: HashMap<String, TexturePresence>` 与诊断计数 `texture_verify_reads`。`first_frame_with_controls` 对每条纹理路径先查缓存，未命中才执行一次原逻辑：覆盖序四档直查 → `skins` 解析（含 `.blp` 裸名重试与值侧变体补全）→ 在档变体验证；结果记为 `Direct`/`Resolved(candidate)`/`Missing`，后续帧直接复用，`skins_resolved`/`missing_textures` 与重映射表内容不变。归档与 `war3skins` 域在 `bind` 后只读，故缓存结论在运行期稳定；新增路径（如显示 `CinematicPanel` 带来的 4 条）仍各自核验一次。预计回收 15～22 ms/帧。
2. **P0/P1 世界模型实例化发射 + 地形状态去重**（`render/model3d.rs` / `pipeline.rs` / `draw.rs` / `render/terrain_geoset_gpu.rs`）。世界模型新增 `vs_instanced` 顶点入口与 `instanced_pipelines`：实例 uniform 缓冲增加 `VERTEX` 用法，槽 1 以 `step_mode: Instance`、步长 256B 提供每实例 MVP（`@location(3..6)` 四个 `vec4f`）；无姿态实例在 `emit_instances` 中按部件一次 `draw_indexed(range, 0, 0..count)`，有姿态实例保持原 `render_frame_posed` 逐实例动态偏移路径，菜单模型路径不变。地形 `draw_range` 将视图绑定组提到段首一次性绑定，管线/纹理绑定仅在变化时重设，绘制顺序与每发射参数不变。仍保留原绘制序与两相深度交互约束。
3. **P1 姿态层活跃集遍历与空集短路**（`render/world_scene/pose.rs` / `world_scene.rs`）。`UnitPoseLayer::step` 以本帧 `face.units` 为入口，通过 `instance_of` 与新增 `WorldScene::drawable_model_at`（与 `draw_instances` 同过滤）定位可绘实例并去重，不再扫描 4,932 条可绘实例；无脚本单位时跳过扫描并用新帧号清空陈旧姿态缓冲。`pose_refs` 在 `poses` 为空时返回空 `Vec`，调用方（windowed/headless 均按 `poses.is_empty()` 选择）走普通 `render_frame`；有姿态时仍生成与绘制清单平行同序的表。

### 窗口移动时的帧率下降（2026-12-18 续查）

用户后续反馈“当窗口在移动的时候 fps 还是会降低”。用同一提交 `e0dd3fbc` 的 profiling 构建（`.local/window-move-fps/profile_alt.py`，未入仓）做受控 A/B，先区分两类“移动窗口”：

- **游戏内镜头平移（边缘滚动／中键拖拽）没有可测劣化。** 真实游戏窗口（类名 `Window Class`，客户区 800×600）加上真实中键 `mouse_event`，每 2.5s 活动相位 `CAMERA-GAME` 行 95–138 次，证明相机确实在动；交替静态／活动相位（边缘：59.7 / 56.0 / 53.7 / 52.3 / 50.7 / 49.5 / 48.2 / 48.3 fps；中键：59.4 / 52.9 / 53.7 / 48.4 / 48.0 / 46.0 / 46.4 / 44.4 fps）中，活动相位相对相邻静态没有一致的额外损失；纯静态八相位对照也出现 35.6→28.4→47.4 fps 的漂移，说明共享机器上的外部负载足以解释同量波动。隐藏 `CAMERA-GAME` 打印的对照构建结果相同。
- **系统标题栏拖动会掉帧。** 实测真实游戏窗口一次完整标题栏拖动：活动相位 23.3 fps（n=63，帧间隔中位 46 ms、p90 50 ms、max 61 ms），前后静态相位 53.7 / 51.8 fps（中位 18 ms）。拖动开始约 5 帧仍是 20–21 ms，随后整段稳定在约 46 ms，没有间歇性尖峰（即节拍被均匀压低，而不是偶发卡顿）。该组只有第一个拖动相位有效（脚本后续拖动坐标失效，改动后未再运行），且机器存在外部负载，故仅作归因证据，不作数值承诺。

机制（winit 0.30.13 源码）：标题栏按下 `WM_NCLBUTTONDOWN` 后由 `DefWindowProc` 进入系统原生模态移动环（`WM_ENTERSIZEMOVE`）；期间低优先级的 `WM_PAINT` 投递被系统合并／节流，而每次移动产生的 `WM_WINDOWPOSCHANGED` 仍同步到达，winit 将其映射为 `WindowEvent::Moved` 并直接回调应用。

**修复**（`crates/war3/src/bin/game_client/windowed.rs`）：新增 `FrameGate` 重入闸，`frame` 入口统一经闸、闸内只允许一帧在途；`WindowEvent::Moved(_)` 直接调用 `frame`，在 `WM_WINDOWPOSCHANGED` 同步回调里渲染一帧，绕开被节流的 `WM_PAINT` 排队。帧内仍以 `request_redraw` 续链，常规 `RedrawRequested` 节拍、相机输入、绘制序、present 模式与窗口样式均未改动。未新增任何 Win32 子类化或窗口过程钩子。

**验证与沿留**：`cargo check -p war3 --bin game_client --features "render,fontraster,win32"` 通过；定向单测 `cargo test -p war3 --bin game_client --features "render,fontraster,win32" frame_gate` 1/1 通过（新增 `frame_gate_rejects_reentrant_frame_and_reopens`；全量未跑〔多窗口令〕）。按用户令（“不要启动窗口了”）本次未再启动窗口做修复后在窗实测，因此“修复后拖动期帧率恢复”尚未在窗复核；此外，实测无法单独拆分节拍下降究竟来自 `WM_PAINT` 投递节流还是模态环内的呈现阻塞，`Moved` 补帧只直接针对前者，若后续允许在窗复测需重新采集拖动相位确认。

### 鼠标边缘滚动时的帧率下降（2026-12-18 续查）

用户继续反馈“鼠标移动到窗口边缘的时候画面移动的时候，帧数还是会降低”。按“不要启动窗口了”的约束，本次只复核既有 profiling 日志与逐帧代码，未再启动窗口：

- **既有日志的逐相位重算**：`alt-edge2` / `alt-panA` / `alt-panB` 三次 20 s 运行的帧间隔中位数都随时间单调上漂（约 17 ms → 20–23 ms，500 ms 分箱中位同向），静态与活动相位共享同一漂移，因此上节“活动相位相对相邻静态无可测劣化”不能排除共享机器的时变负载；`alt-panB` 是不打印 `CAMERA-GAME` 的对照构建，在 stdout 重定向到文件时走势与打印版相同，说明重定向文件 I/O 成本可忽略。
- **代码路径逐项核查**：边缘滚动热路径只多出 `MousePanState::edge_delta`（钳制光标进 16 px 边带→轴分量×速度×dt）与 `camera_scroll_step`（累加目标点），均为常数级运算；`from_state`、`override_camera`、`ground`/`water.write_view_proj`、地形/世界发射、粒子/姿态/快照/水体动画都是每帧无条件执行。唯一随“相机值变化”逐帧发生的外部动作是 `CAMERA-GAME` 诊断行的 `format!` + `println!`（活动相位实测 95–138 行/2.5 s）。交互窗口的 stdout 若接控制台/终端，每帧一次同步写不在此前 stdout 重定向 profiling 的覆盖内，且静止时不写、边缘滚动时持续写，与“画面一动就掉”的体感吻合；但本次无法在窗确认这就是唯一原因。
- **修复**：`crates/war3/src/bin/game_client/windowed.rs` 新增 `CameraLogGate` 节流闸替代 `last_camera_line`：检查/输出最小间隔 1000 ms，间隔内直接返回（不格式化、不比较）；到期时行内容变化才输出。首帧立即输出，移动中约 1 行/s，停稳后到期补出末态行，静止零输出。`CAMERA-GAME` 行格式、字段与含义不变，证据与脚本仍可取到相机值。
- **验证边界**：`cargo check -p war3 --bin game_client --features "render,fontraster,win32"` 通过；定向单测 `camera_log_gate_throttles_changes_to_one_per_interval` 通过；新增 `windowed::tests` 断言首行/间隔抑制/到期变化/回同不重复/停稳末态行（全量未跑〔多窗口令〕）。按“不要启动窗口了”未做修复后在窗 FPS 复测，也未测真实控制台附着时的逐帧写成本；若修复后边缘滚动仍掉帧，剩余候选为高分辨率下的 GPU/呈现节拍、机器负载或系统合成，需在允许启动窗口后用 GPU 时间戳/固定尺寸实验拆分。

## 视域裁剪复测与剩余优化

`8458e896` 在对局窗口按当前视锥筛选地形块、水面槽和共享模型几何，只跳过完全处于同一裁剪面外的几何。独立姿态与粒子沿既有路径提交。同一相机下，筛选前后的地形、水面和世界模型通过了对应的像素读回对照。 [实现入口](../crates/war3/src/render/frame3d/encode.rs#L584) · [实现与验证记录](../.zcode/plans/ingame-visibility-fps-20261218.md)

| 1920×1080 离屏诊断轮 | 静止平均 FPS | 横扫平均 FPS | 横扫 P90 帧间隔 | 横扫模型实例数中位 | 横扫编码与提交均值 |
|---|---:|---:|---:|---:|---:|
| 同构建关闭裁剪 | 47.39 | 48.27 | 24 ms | 5,053 | 11.35 ms |
| 同构建开启裁剪 | 57.59 | 59.68 | 19 ms | 231.5 | 6.51 ms |
| 最终代码反序复测 | 58.68 | 60.90 | 18 ms | 232 | 6.56 ms |

测试使用本机 Intel Arc 130T、Vulkan 和 DotA v6.83d，对局窗口位于所有显示器之外。前两轮用同一个 release 诊断构建切换裁剪开关，末轮反转静止和横扫阶段的顺序。最终横扫的场景准备平均 **6.72 ms**，渲染编码与提交平均 **6.56 ms**。编码与提交是 CPU 侧墙钟计时，可能含驱动等待。横扫 P90 仍比 60 FPS 的 **16.67 ms** 帧间隔多约 **1.33 ms**。屏内合成、拥挤团战和原版同条件性能对拍待验证。 [分段汇总](../.local/edge-fps-offscreen-20261218/summary.json) · [测量方法](../.local/edge-fps-offscreen-20261218/README.md)

### 屏外姿态优化复测

对局窗口用本帧蒙皮顶点的包围盒确认独立姿态整个位于视锥外时，跳过顶点打包、缓冲上传和绘制。动画时钟、请求队列和蒙皮采样继续推进。已上传过的缓冲可在重新入镜时复用，并写入当帧姿态。重新入镜的像素读回与全程未剔除的对照逐字节一致。 [姿态步进](../crates/war3/src/render/world_scene/pose.rs#L125) · [实现与验证记录](../.zcode/plans/ingame-pose-visibility-20261218.md)

| 同一 1920×1080 诊断构建的横扫阶段 | 姿态上传中位数，关 → 开 | 场景准备均值，关 → 开 | P90 帧间隔，关 → 开 |
|---|---:|---:|---:|
| 近距离横扫 A | 121 → 12 | 6.30 → 4.07 ms | 18.0 → 18.0 ms |
| 反序近距离横扫 B | 121 → 12 | 8.65 → 6.05 ms | 27.7 → 23.8 ms |
| Win32 鼠标消息连续横扫 | 121 → 1 | 6.77 → 3.72 ms | 18.0 → 18.0 ms |

两轮近距离横扫中，姿态上传次数中位数减少约 **90%**，场景准备平均省 **2.2～2.6 ms/帧**。A 轮横扫开关两组均约 **60 FPS**，节省的时间主要体现为呈现前的余量。B 轮各阶段帧率随时间明显漂移。连续横扫的开关阶段所在地图区域有差异，用于核对实际窗口输入和长距离平移下的上传数量。稳定 60 FPS 仍需屏内和团战验收。 [离屏分段汇总](../.local/edge-fps-offscreen-20261218/pose-summary.json)

### 剩余优化顺序

1. **缓存未变化的场景数据。** 每帧仍重建模型绘制清单和放置矩阵。可按实体位置、模型、显隐和生命周期变化增量刷新，优先覆盖静态装饰物和建筑。保留清单顺序以及姿态引用与实例的对应关系，并回归新增、移除、换模和显隐切换。 [世界模型清单刷新](../crates/war3/src/render/world_scene/gpu.rs#L164)
2. **拆分粒子、蒙皮和提交的耗时。** 单列粒子步进及网格上传、姿态采样及缓冲写入、共享网格动画及渲染编码，再用 GPU 时间戳或同构建开关区分 GPU 执行、CPU 编码和驱动等待。若仍需减少屏外的蒙皮采样，先证明覆盖动画、过渡和实例变换的保守包围范围。 [对局渲染帧入口](../crates/war3/src/bin/game_client/windowed.rs#L949)

复测沿用同地图、分辨率、镜头起点和路线及日志配置，交替运行开关两组，并记录静止、横扫和团战的平均 FPS、P50/P90/P99 帧间隔及超过 16.67 ms 的帧比例。稳定 60 FPS 的验收须覆盖慢帧和屏内场景。原版比较另需在相同硬件与测试条件下采集原版帧间隔和画面。

## 证据与验证范围

- 原版 `War3.exe` 与 `Game.dll` 在本机静态验 SHA-256，分别为 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，和项目基准一致。`War3Patch.mpq` 哈希 `873825f51ea7213e6a62a40f52967036d6f980411d1f7d76172febe12723b53f`，资源覆盖按 `War3Patch → War3XLocal → War3X → War3` 查找。 [基准与覆盖顺序](EVIDENCE.md) · [E-0130](evidence/e0130.md)
- 原版相关证据复用 E-0012 的 `FUN_6f0f0cc0` 呈现、E-0313 的 `FUN_6f0e65a0`/`FUN_6f0e5b40` 统计链和 E-0333 HUD-EV5 §D。E-0268 / E-0300 记录 `FUN_6f721b70` 逐帧收集的 `ctx+0x114` 可见块列表，以及 `FUN_6f7376e0` / `FUN_6f737960` 的视域消费与块 AABB/包围球读点。E-0183 / E-0223 记录源侧皮肤路径解析与 `FUN_6f197450` 纹理注册缓存（`FUN_6f194270` 查→`FUN_6f194830` 插→`FUN_6f1974f0` 洋红兜底）。 [呈现伪码](../evidence/summaries/e0012-devicechain-pseudo.txt) · [帧统计摘要](../evidence/summaries/e0313s-splatstrip-ev6-static.txt) · [HUD FPS 真字节向量](../evidence/summaries/e0333f-hud-ev5-emu.txt) · [E-0268](evidence/e0268.md) · [E-0300](evidence/e0300.md) · [E-0183 资源摘要](../evidence/summaries/e0183-fdfclosure-mech.txt) · [E-0223](evidence/e0223.md)
- 逐帧分段数据来自本机 profiling 构建（同一提交 `388b8488` 的源码副本 + 时间戳），原始日志与脚本入仓于 [`evidence/profiling/ingame-fps-analysis/`](../evidence/profiling/ingame-fps-analysis/)（本机工作件仍在 `.local/ingame-fps-analysis/`，不入仓）。运行对象为重建端 `game_client`；未投新 REA job，未运行原版 `War3.exe`，未做原版帧率对拍、GPU 时间戳或帧捕获。省略实验只用于归因，不代表产品行为。
- 本次修复验证（多窗口令下只跑定向面）：`cargo check -p war3` 在隔离 worktree 通过（零错误）；定向套件 `game_hud_render_e0209`（2/2，新增 `texture_verify_reads` 缓存断言）、`world_scene_e0249`（5/5，含 `gpu_world_models_frame_oracle`）、`battle_unit_anim_integrate_e0332`（12/12，含 `c8` 两段实例序与 `c9_pose_layer_follows_scene_units`）、`render_frame3d`（13/13）、`menu_shading_e0304`（10/10）、`world_pre2_host_e0326`（8/8）、`render_terrain_water_e0300`（11/11）、`render_terrain_geoset_e0300`（5/6：`frame3d_geoset_layer_composite_and_overlay_order` 覆盖层像素断言失败，已用还原基线 `terrain_geoset_gpu.rs` 复现同一失败，属既有失败非本次改动引入）。全量未跑（多窗口令）。
