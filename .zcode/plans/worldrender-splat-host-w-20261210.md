# 世界渲染线 w44 第 57 轮｜SPLAT-W5b 纯消费写码窗（2026-12-10）

## 目标

消费 E-0300 增补十六（SPLAT-HOST-EV）与增补十七（SPLAT-HEIGHT-EV）（×增补十八×勘误裁定五处全采纳）已闭取证，把地形 splat 条带接入 bin 两组合点（旧 `splats: None`＝SPLAT-W2 登记沿留，本窗销面）；帧宿主 dt_world/dt_idle 两站＋视域矩形五体链＋TerrainGrid（x_min/y_min=w3e 头两 f32）＋TerrainCorner.height=FUN_6f727a80(rec,7)（bit0 常数 −256.0、bit2 只按空集形态）；mask 三路执行台向量与形变容器三面按增补十七 §B-2/§B-3。

## 证据 ID 与依赖

- 权威面：`docs/evidence/e0300.md` 增补十六 §A–§F／增补十七 §A–§G／增补十八 §A–§G／勘误裁定节（`E0300-ERRATA`）。
- 验收向量：`evidence/summaries/e0300-splat-host-ev-static.txt`（67/67，`b1b8ca3e…1a86`）、`e0300-splat-height-ev.txt`（38/38，`a47a0bc7…2d48`）、`evidence/summaries/e0300-splat-height-ev2.txt`（52/52，`63f90680…1808`）——套件机械解析，期望值零手抄。
- 既有产品单源复用：`walk::refresh`/`WalkInputs`、`vertex_fill::fill/TerrainCorner`、`terrain_normal::{full_z_at,loadtail_normal_pass,cliff_corner_addendum}`、`ubersplat_mgr::CTerrainUberSplats`、`frame_splat::SplatFrame`、`terrain_blight_conv::TERRAIN_CTX_DEFAULT_FLAGS`（0x7d91）、`terrain_cliff_shadow::visible_gate`、`math::cvtt`；mapload `parse_w3e_terrain`/`CornerRecordLoad::from_w3e`（只读消费）。
- 基准哈希（开工实核一致）：`War3.exe` `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`Game.dll` `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- 零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 号位

世界渲染台账 `.zcode/plans/worldrender-parity-ledger.md` 开工末节＝第56轮（W3ELEG-W），本窗顺延认领 **第 57 轮**；收尾重读末节未被占。

## 实现范围（文件域＝渲染侧 terrain/splat 帧宿主相关＋新套件）

| 件 | 内容 |
|---|---|
| `render/splat_host.rs`（新） | `SplatHostChannels`（+0x238 addss 累加／+0x23c 分治钉面／+0x328 乙置位／+0x330 ctor 置 1／+0x38c ctor 清 0；甲站不建模＝勘误零引用）＋`TerrainSplatStrip::update` 两站体（门读→视域→站 1 dt=5.0f→汇合→门清面〔每帧必调＋门开无条件清〕→视域→站 2 dt=[+0x238]→帧尾清零；逐站 journal 带地址钉）＋`viewport_bounds`（±inf 初值＋±256 外扩）＋`ViewportRegion`＋`BlockVisibility::run_pass`（AABB 清 bit0／视锥置 bit0 压表／逐块自增；+0x50 写站沿留＝stamp 显式维护）＋`DeformationContainer` 三面＋四键注册查重＋`splat_frame`（门源 0x7d91＋visible_gate 单源） |
| `render/terrain_normal.rs` | `DeformationGate`（present/field_1c/entry_count 读数；空集三态）＋`z_at_mask`＝B-1 逐式（bit0 −256.0 裁定③态、bit1 第三参 0 站、bit2 空集门；非空域契约违例 panic）；`full_z_at` 改 `z_at_mask(7,ABSENT)` 委托（行为零变） |
| `render/terrain_cliff_fallback/vertex_fill.rs` | `TerrainGrid::from_corner_records` 装载桥（cols/rows=w−1/h−1＋x_min/y_min=w3e 头两 f32＋角高 FUN_6f727a80(rec,7)＋装载尾段法线环＋water_bits=rec[4]／special=rec[0xc] 真式） |
| `bin/game_client/terrain.rs` | `SplatStripFace`＋`build_splat_strip_face`（构建即校验＋SCENE-SPLATGRID 锚行；网格值不出装配面＝离线相机域缺席沿留） |
| `bin/game_client/{main,headless,windowed}.rs` | 桥面装配传递＋条带每帧两站（`strip.update(None,None)`＝离线声明）＋两组合点 `splats: None→Some(strip.splat_frame(false, LOCAL_MISCDATA, None))`（gpu=None＝无 view_proj 显式缺席） |
| `render/mod.rs` | 挂 `pub mod splat_host` |
| `Cargo.toml` | 新套件 `render_splat_e0300` 注册（required-features=render） |
| `tests/render_splat_e0300.rs`（新） | 16 测（见验证） |

零触碰：glue/textarea、menu_resolution_*、game_session/loadchain/glue loadingpump·session_channel/menuflow、mapload/w3e/legacy.rs（及 mapload 全域只读）；工作树中他窗在途件（`render/frameui/{editbox,text}.rs`、loadchain accept 两任务记录、e0313n 探针）未触碰不卷入。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- 新套件 `render_splat_e0300` **16 passed / 0 failed**（EXIT=0；`.local/run_test_temp.sh` 通道）：T0 三摘要 sha256/PASS 计数/锚行；B3 运行期六 mask／B2 未初始化行 −256 换算对拍／B5 空集三态＋B6 沿留钉；b56 非空域违例 should_panic；帧宿主两站站序两路径/位型/分治钉；视域 min/max 外扩；块可见 pass；形变容器三面/四键/查重；四基线图 F1–F7 全锚（真档 `war3map.w3e` 内存态提取）＋DotA C1–C6 全真命（tile[11314] rec[0xc]=0x02 真式＋C5 运行期 mask 表＋C6 九 [VEC] 行机械重算）；桥行为向量＋3×3 内部角法线刷新环。
- 同域回归：`render_terrain_e0212` 5/5、`mapload_e0212` 11/11、`render_splat_w_e0300` 21/21、`render_terrain_w13_e0300` 7/7、`render_terrain_cliff_shadow` 16/16（全 EXIT=0）。
- `cargo check -p war3 --features render --lib` EXIT=0；`--all-targets`（含 bins）零 error。
- 触及 10 文件 rustfmt 幂等＋行尾守恒（CRLF 档 Cargo.toml/terrain.rs/vertex_fill.rs/mod.rs 保持 CRLF，LF 档保持 LF，零 MIXED）。

## 未决项/沿留

1. 帧尾 `[wf+0x238]` 清零「主支」谓词未转录（字节钉 `0x6f368a51` 在档；本建模面=主路径）。
2. `FUN_6f721b70` 体级：AABB/视锥两支先后消费关系、`[block+0x50]` 写站、`[+0x940]` 与块表耦合（本窗按调用序承载＋谓词面）。
3. `FUN_6f6ee550` 矩阵/拆面体（`FUN_6f0e3a10`/`FUN_6f0d2830`）与 18 位标志双字——视锥显式谓词口径维持（相机域视域重装生产方＝下一取证/写码面）。
4. 形变容器条目生产方（`FUN_6f712c50` 族）——基线图入口容器空＝bit2 空集形态成立面；非空域显式违例。
5. `[terrain+0xf0]` 钳制上界写方沿留（显式入参承载；基线四图钳制恒不触发）。
6. **FUN_6f7426d0 双产品面欠账**：fx_env `ImageSplatManager::advance_ubersplats`（E-0313 域，含 `render/ubersplat_mgr` 无关的 0xa0 图像池）与本带 `render/ubersplat_mgr::CTerrainUberSplats`（E-0300 域）为同一引擎 FUN 的两张并行模型——合并/分治裁决归对账窗，本窗不合并。
7. 运行期 drive 臂条带接线沿留：world_entry 链不触 render（头注纪律）＋`[wf+0x238]` 链侧消费单一源问题（arm 内消费即清）——需先裁决条带通道载体归属再接线。
8. 他机核实项：本窗全为盘面静态＋纯 CPU 行为验证，未运行 War3.exe；WARP 呈现域（splat GPU pass 带真槽）待叠层生产方（选圈/AOE 圈）落位后归屏上验收窗。
