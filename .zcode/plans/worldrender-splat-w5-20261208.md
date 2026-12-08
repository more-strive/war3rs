# SPLAT-W5 纯消费写码窗任务记录（世界渲染线 `worldrender w44㉞`）

- **日期**：2026-12-08
- **窗口类型**：纯消费写码窗（零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉模型/OCR/截图推断）
- **开工基线**：本地 main `3f9e7d0a`（世界渲染台账末节 `w44 第㉝轮` `SPLAT-EV2` 76130f5b 在库可见，本窗顺延认领 `w44 第㉞轮`、消费注记十九）
- **目标二进制（sha256 实测核对）**：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe`：`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- **权威证据与依赖（纯消费，零新 REA job）**：
  - `E-0300` 增补十五（`SPLAT-EV2`，`docs/evidence/e0300.md` L2789–2852）：§A（站 19 `FUN_6f7376b0` 与 `CTerrainUberSplats`）、§B（站 21 AOE 目标指示圈强刷边界 `FUN_6f740f10`/`6f7373d0`/`6f76f190`/`6f36d700`/`6f36d870`/`6f3679a0`/`6f367a90`/`6f368d60`）、§C（GPU 栅格化 pass 五缺口静态全闭）、§D（勘误候选 D.1 `FUN_6f7261d0` `lea edx,[esi+0x48]`＋`[CTerrain+0x2fc]=ShadowImageColor`、D.2 `FUN_6f740f10` 恰 2 站精化、D.3 `FOG_SCALE_16BPP` 字面量 `0x3e19_999a`）、§E（落码契约 `S-EV2-1`/`S-EV2-2`/`S-EV2-3`）
  - 验收摘要（LF 归一 sha256 机械钉）：
    - `evidence/summaries/e0300-splat-ev-static.txt`（34/34 PASS，LF sha256 `f339d77df50981a787e7f39ac8ddd350f450c4779d0487ec8e289170af2857c7`）
    - `evidence/summaries/e0300-splat-ev-emu.txt`（17/17 PASS，LF sha256 `dd0685a19bb664193ffb808b65fb0aac9edcd3fb7cfb8e91c5843e81723e15b2`）
  - 既有互补证据：`E-0300` 增补九/十/十一/（SPLAT-EV）及消费注记十四–十八、`E-0268` 增补 A/B、`E-0304` 增补四–六（`SceneFog`/`EngineLight`/GL 1.2.1 光照与雾）、`evidence/summaries/e0300-w44g-cliffskirt-probe.txt`（L1354/L9263/L9346 钉 `0x6fa4d4d8 = 0x3e19999a`）
  - 公共原语复用（`docs/CONVENTIONS.md` §1）：`crate::math::cvtt::cvttss2si_i32`、`crate::render::model_shading::{EngineLight, SceneFog, select_lights_e0304, vertex_light_e0304, LIGHT_CAP_E0304}`、`crate::render::terrain_fog_lut::{FogDepth, FogLutSet, FogOfWarColors, FogTable}`
- **并行避让**：严禁触碰 `menuflow/`、`render/atlas/`、`render/frameui/`、`game_input/`、`game_hud/`、`world_runtime/`、`script_runtime/`；独立构建目录 `CARGO_TARGET_DIR=.local/splatw5-20261208/target`＋`CARGO_NET_OFFLINE=true`。

## 1. 目标

消费 `E-0300` 增补十五（`SPLAT-EV2`）三项落码契约与三项勘误/核修：

1. **S-EV2-1（UberSplat 管理器＋站 19 色刷）**：新建 `crates/war3/src/render/ubersplat_mgr.rs`，实现 `CTerrainUberSplats`（`UberSplatRecord` 0x50B 字段偏移对齐、`create`/`advance`/`apply_station19_colors`/`finish`/`reset`/`destroy`/旗标转发及 `station19_prepare` 站 19 门控编排），严格保持「每帧更新推进 vs 渲染站 19 纯色刷（零脏位、不推时间、不销槽）」分治语义，对拍 `e0300-splat-ev-emu.txt` E1–E3。
2. **S-EV2-2（站 21 AOE 目标指示圈强刷边界）**：在 `terrain_cliff_fallback/walk.rs` 与 `vertex_fill.rs` 精化 `FUN_6f740f10` 恰 2 站（D.2），登记 `[CWorldFrameWar3 + 0x300/+0x2fc/+0x2f8]` 实名边界与 `AoeTargetIndicator` 生命周期模型，并强制帧宿主仅在层 21 渲染技能 AOE 目标指示圈（class 5，`single_slot_enabled ∧ single_slot.is_some()`）时调 `walk::force_refresh`（`force_refresh_station21` 结构化拒绝其余六站；无视 bit1/2/3、不清 bit3 脏位），对拍 E4。
3. **S-EV2-3（采纳 D.1 重大勘误＋核修 D.3＋FOW 逐顶点查色＋解锁 `Frame3d` 叠层 GPU 栅格化 pass）**：
   - **D.1 重大勘误采纳**：`FUN_6f7261d0@0x6f7261da` 为 `lea edx,[esi+0x48]`，`[CTerrain+0x2fc]` 为 `[FogOfWar] ShadowImageColor`（语料 `0xaa000000`）；退役 `constant_color` 的虚假 `chain_edx` 参数与 `SplatColorInputs.chain_edx`/`fog_color` 误名，正名为 `shadow_image_color`，影常量色恒为 `magic_div_argb(slot_color, shadow_image_color)`，对拍 E9；
   - **D.3 字面量核修**：修复 `terrain_fog_lut.rs:38` `FOG_SCALE_16BPP` `0x3e19_99a`→`0x3e19_999a`（`0.15f`，原版 `0x6fa4d4d8`），同步更新 `terrain_fog_lut.rs:362` 与 `tests/render_terrain_cliff_shadow.rs:179` 并附源证据注记；
   - **逐顶点 FOW 查色 `FUN_6f725d90`→`6f725e80`→`6f7231a0`**：落地于 `terrain_fog_lut.rs`（含 64.0f 偏置、`shr 31` 负格折叠怪癖、位 9 开关、`0xc0` 边界位、表 2/3 32bpp 与 16bpp ARGB4444 nibble 展开、越界 `0xff`），对拍 E8 并可直连 `ColorInputs::fog_at`；
   - **叠层 GPU 栅格化 pass**：新建 `crates/war3/src/render/splat_pass.rs` 并接入 `Frame3d`（经 `SplatFrame::gpu: Option<SplatGpuInputs>` 显式输入承载 `view_proj`/纹理映射表/可选 `SceneFog`/可选场景灯光，缺纹理走结构化 `Frame3dError::SplatTextureMissing` 不白垫）：
     - 顶点流 `{pos3f, norm3f, color_rgba8 (Unorm8x4, BGRA→RGBA 洗牌), uv2f}`（36B/顶点，对拍 E7）；
     - 图元 `TriangleStrip` u16 索引；`FrontFace::Ccw` + `Face::Back`（与 `index_body` 行首退化点使全部三角正面朝 +Z 精确匹配）；
     - 纹理采样：`ClampToEdge` 双轴，class 4 开全 mip（`Linear/Linear/Nearest`，`lod_max=32.0`），其余 5 类单层（`Linear/Linear`，`lod_max=0.0`），配套 `splat_texture_flags`/`splat_texture_path`/`splat_texture_cache_flags_match` 对拍 E5；
     - 片元合成：`GL_MODULATE`（class 4 Lighting ON 经 `GL_COLOR_MATERIAL(A&D)` 受最多 8 盏选出场景灯，其余 5 类直与纹相乘）→ 硬件 `GL_FOG`（复用 `SceneFog`，仅混 RGB，配套 `GlFogSync` 对拍 E10）→ `if (alpha < f32::from_bits(0x3c80_8081)) { discard; }`（`GL_GEQUAL`，对拍 E6b）→ 混合 `(SrcAlpha, OneMinusSrcAlpha, Add)`，全类 `DepthMask OFF`（class 0/1/4 `LEQUAL`，class 2/3/5 `ALWAYS`）；
     - 保持 `RenderFrame.splats: None`（及 `gpu: None`）输出逐位不变（无退化），并在 WARP 正常 `Frame3d::render_frame` 入口实测带叠层真像素输出。

## 2. 证据契约与验收输入/预期

| 编号 | 消费证据 | 验收向量（机械解析摘要） | 预期输出 |
|---|---|---|---|
| V-EV2-1a | `FUN_6f7290b0`（A7 / E1a） | E1a：`pos=(128,256,0), r=64, start=0x00102030, mid=0xFF406080, end=0, times=(1,2,0.5)` | `type=4, size=(128,128), origin=(64,64), ticks=(256,512,128), total=896, d0=[255,48,64,80], d1=[-255,-64,-96,-128], state=0, paused=false` |
| V-EV2-1b | `FUN_6f7290b0`（A7 / E1b） | E1b：`birth=0, pause=0, decay=1.0` | `state=1, paused=true, total=256`（无限驻留态 1） |
| V-EV2-2 | `FUN_6f7376b0`/`6f7369f0`（A3–A5 / E2） | E2：4 项（slot 0/1/2/-1，态 0/1/2/dead） | 逆序写入 `[(2, 0x7f284058), (1, 0xcc556677), (0, 0x7f284058)]`，flags 保持 `0x03` 零脏位，elapsed 不变 |
| V-EV2-3a | `FUN_6f73ec80`（A6 / E3a） | E3a：`dt = 1/256.0f (0x3b800000)` | 早退返 `true`，`elapsed=10` 不变 |
| V-EV2-3b | `FUN_6f7426d0`/`6f73ec80`（A6 / E3b） | E3b：`dt = 3.5f`，0 号 total=896、1 号 paused=true | 0 号同帧级联销毁（slot→None、调 remove、压空闲栈 `[0]`、elapsed=0）；1 号冻结 `state=1, elapsed=256` |
| V-EV2-3c | `FUN_6f73eb00`＋`6f738df0`（A8 / E3c） | E3c：birth 中途 `elapsed=128/256` 调 `finish` | `mid=0x7f284058`, `d1=[-127,-40,-64,-88]`, `state=2`, `paused=false`, `elapsed=768`；另验 `reset` 三态落位 |
| V-EV2-4 | `FUN_6f7373d0`/层 21（B1–B6 / E4） | E4：class 5 槽 `flags=0x09`（hidden/invisible/dirty） | `force_refresh_station21` 仅站 21 门开执行 `fill`、不检查 bit1/2/3、不清 bit3（`flags_after==0x09`）；其余 6 站结构化拒绝 |
| V-EV2-5 | `FUN_6f73ca20`/`6f1964a0`（C1 / E5） | E5a/E5b：6 类×脏栈、高 26 位垃圾 `0xDEADBEC1` | class 0 拼 `ReplaceableTextures\Shadows\`、非 4 flags=`0x01`（单层 ClampToEdge）、class 4=`0x02`（全 mip Linear/Linear/Nearest ClampToEdge）；缓存键低 6 位命中 `0xDEADBEC1`、不中 `0x02` |
| V-EV2-6 | `FUN_6f0eb230`（C2/C5 / E6） | E6a/E6b：unit 0 `GL_MODULATE(0x2100)`、blend `(0x302,0x303)`、alpha `(0x206, 0x3c808081)` | 管线描述符、片元 `alpha < 0x3c808081` discard 阈值真像素验证（alpha=3/255 丢弃、alpha=4/255 保留） |
| V-EV2-7 | `FUN_6f0f12f0`（C3 / E7） | E7a/E7b：3 顶点 stride=4 / stride=0 洗牌 | 逐字节匹配 `22334411556677aa804020ff` 与 `102030aa102030aa102030aa` |
| V-EV2-8 | `FUN_6f725d90`/`5e80`/`31a0`（C4b / E8） | E8：5 场景（32bpp 表 2、边界表 3、位 9 关、16bpp ARGB4444 展开、越界 0xff） | 精确返回 `[0xff404060, 0xff202030, 0xffffffff, 0xaa55cc33, 0xff000000]` |
| V-EV2-9 | `FUN_6f7261d0` 重大勘误（C4c/D.1 / E9） | E9：`slot.color=0xff804020`，`shadow_image_color=0xaa000000 / 0xaa804020` | 精确返回 `0xaa000000` 与 `0xaa401004`；无 `chain_edx` 概念 |
| V-EV2-10 | `FUN_6f0eac20` 硬件雾（C4a / E10）＋WARP 实绘 | E10：`TerrainZFog` 首跑 5 发＋次跑 0 发；WARP `Frame3d::render_frame` 实绘 | 实绘真像素验证：①`splats: None` 零退化；②选圈/影常量色/逐顶点 FOW 色/UberSplat 受光/硬件雾/alpha discard/LEQUAL vs ALWAYS 深度测试均产出可预测的确定性真像素变化且双跑逐位相同 |

## 3. 实现范围

- 新增：`crates/war3/src/render/ubersplat_mgr.rs`、`crates/war3/src/render/splat_pass.rs`、`crates/war3/tests/render_splat_gpu_e0300.rs`（`Cargo.toml` 登记 `required-features = ["render"]`）
- 修改：`crates/war3/src/render/terrain_cliff_fallback/constant_color.rs`、`vertex_color.rs`、`vertex_fill.rs`、`walk.rs`、`crates/war3/src/render/terrain_cliff_fallback.rs`、`crates/war3/src/render/terrain_fog_lut.rs`、`crates/war3/src/render/splat_draw.rs`、`crates/war3/src/render/frame_splat.rs`、`crates/war3/src/render/frame3d.rs`、`crates/war3/src/render/mod.rs`、`crates/war3/Cargo.toml`
- 测试更新：`crates/war3/tests/render_splat_w_e0300.rs`、`crates/war3/tests/render_frame3d.rs`、`crates/war3/tests/render_terrain_cliff_shadow.rs`、`crates/war3/tests/selection_circle_e0264.rs`（仅 D.1 结构体字段同步）
- 账目：`docs/evidence/e0300.md`（消费注记十九，保持纯 CRLF）、`docs/EVIDENCE.md`（BLOBFILE）、`docs/TRACKS.md`（BLOBFILE）、`.zcode/plans/worldrender-parity-ledger.md`（BLOBFILE）

## 4. 未决项（沿留，不猜不造）

1. 可选他机运行期对照（`docs/evidence/e0300.md` 增补十五 §F）：他机窗口模式 BootyBay 实拍帧像素哈希与均值对照、活帧 `[host+0x9c4]`/`[host+0x970]&0x200` 只读采样、缺失 `GL_EXT_texture_edge_clamp` 老驱动回退 `GL_CLAMP`（wgpu 仅 `ClampToEdge`）。
2. `Frame3d` 叠层带与水带（层 14）、第二模型带（层 11）进帧时的站序分拆（层 19/3/8/17 在层 14 前，层 4/7/21 在层 11 后；e0268 增补 B 沿留）。
3. 既有非本窗缺口：帧宿主 `world_entry`/`IdleTick` 接线（每帧调 `walk::refresh` 与 `CTerrainUberSplats::advance`）、地形角记录 `TerrainGrid` 与 `w3e` 活源桥接、视域矩形 `[宿主+0x838]` 与块可见生产方、bin 两组合点 `splats: None`。

## 5. 验证结果

- **世界渲染台账轮号**：开工 `HEAD = 3f9e7d0a`（末节 `w44 第㉝轮`），班中对局线三窗（R196–R198）与 UANIM-W7（R199，`3b8a6eef`）先落（零文件面交集），本窗干净实取 **`w44 第㉞轮`**；原窗 2026-12-08 夜间停止后由并行协调窗按本记录代跑收班（验证在重搭 `git -c core.autocrlf=false archive 3b8a6eef` 快照树叠加本窗 18 件＋`testdata` 联接、独立缓存 `CARGO_TARGET_DIR=.local/splatw5-20261208/target`＋`CARGO_NET_OFFLINE=true` 下实跑）。
- **定向测试套件（8 套件 97/97，零失败）**：
  - `render_splat_gpu_e0300`（本窗新套件，WARP 真像素）：**5/5 passed**（`--nocapture` 复核运行期零 `SKIP_ENV` 打印＝非适配器空转绿；`splats: None` 零退化＋带叠层真像素双跑逐位相同均在内）
  - `render_splat_w_e0300`：**21/21**（沿守＋S-EV2-1/S-EV2-2 扩测）
  - `render_frame3d`：**13/13**
  - `render_terrain_cliff_stategl`：**4/4**
  - `render_terrain_w13_e0300`：**7/7**
  - `render_terrain_cliff_shadow`：**16/16**（D.3 字面量核修后同步锚）
  - `selection_circle_e0264`：**12/12**（D.1 结构体字段同步）
  - `render_team_color_e0279`：**19/19**
- **波及旧锚**：`FrameOutcome` 新增 `splat_gpu_draws` 字段触发 `model_palette_e0260` 补锚（+1 行 `splat_gpu_draws: 0`），补后 **5/5 passed**。
- **编译与格式**：`cargo check -p war3 --features render --all-targets` EXIT=0；出包组合 `cargo check -p war3 --features "render fontraster win32"` EXIT=0（32.57s Finished）；本窗 17 个触及 Rust 文件单文件 `rustfmt --edition 2021 --check` 全过（`terrain_cliff_fallback.rs` 收班时就地格式化 19+/6-，纯排版零行为）；`evidence_index_format` 对本窗 `docs/EVIDENCE.md` BLOBFILE 实跑 **5/5 EXIT=0**（收班代跑窗对最终 blob 复跑确认）。
- **全量未跑（多窗口令 2026-12-05）**；本机既有红 `menu_panel_alpha_fix_e0307` 未跑未归因。
