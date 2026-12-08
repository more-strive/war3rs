# SPLAT-W3 纯消费写码窗任务记录（世界渲染与模型资产线 `worldrender w44㉛`）

- **日期**：2026-12-08
- **窗口类型**：纯消费写码窗（零 REA job、零 War3.exe 启动/attach、零视觉推断/OCR/截图）
- **开工基线**：本地 main `bd8ce1ab6e3aa82b7f6bd42f712fd65fbdbd3296`（开工核 `git rev-parse HEAD` 与任务书基点一致）
- **目标二进制（sha256 实测核对）**：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe`：`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
  - 状态表/跳表锚点用一次性 Python 直读 `Game.dll` 字节（`struct.unpack_from`）复核，全部命中，未新投 REA job（本机无 capstone，`probe_splat_ev_static.py --check` 不可跑，改用字节直读等价核对）。
- **权威证据（全部在库，纯消费）**：
  - `E-0300` 增补十 A/B（设备态差量门 `CLASS_STATE@0x6fa585a0`／`CLASS_FMT@0x6fa585d0`／`BLEND_SRC/DST`／`ALPHAREF@0x6fb66618` 六档表）
  - `E-0300` 增补（SPLAT-EV）F（绘制流位级发射序 V6/V6b＋勘误候选①②）、G（常量色核 `FUN_6f7261d0` 与 `edx` 链携带）、H（单槽站 `FUN_6f7373d0`）
  - `E-0300` 消费注记十四／十五／十六（A–C 生成链落码、走查器＋逐顶点色＋帧带七站序落码、选圈池建站提交落码）
  - `E-0268` 增补 A（分派器 17 臂 case→类号）／B（帧层 21 站发射序）
  - 验收向量：`evidence/summaries/splat-ev-static.txt`（S1/S2/S4b/S5/S8/S16/S18）、`splat-ev-emu.txt`（V2a/V2b/V4/V6/V6b/V7/V9/V10）
- **并行避让**：他窗在途文件（`menuflow*`、`glue/cases/single_player.rs`、`render/atlas/providers.rs`、`render/terrain_cliff_fallback/index_body.rs`、`tests/menu_particles_e0326.rs`、`docs/EVIDENCE.md` E-0275 行、`docs/evidence/e0275.md`、`.zcode/plans/menu-editbox-cjk-20261208.md`、`menuflow/sp_profile.rs`）零触碰。

## 1. 目标

把 SPLAT-W2 已产出、SELREFRESH-W 已刷新位置的**合法 class 1（选圈）叠层槽**，从「只写槽号进 `FrameOutcome`」推进到**实际提交数据**（顶点/法线/UV/逐顶点色或常量色/纹理/索引/设备态），以**层 7 / case 9 / class 1** 为首个交付范围；其余六站（19 UberSplat／3 影回退 sub1／8 类 2／17 类 3／4 影回退 sub2／21 单槽站）保持各自已登记契约（只出槽清单）。

交付面判定：**交付到提交数据**（`FrameOutcome::splat_draws`／`splat_skips`），**未开 GPU 栅格化 pass**——采样面（纹理 wrap/clamp 装载侧、纹理单元模式、逐顶点色 GL 类型与分量序、雾参数站）未闭合，按任务书「未闭合时先交付可由帧入口验证的提交数据，并登记具体缺失状态与原版地址」执行。

## 2. 证据契约与验收输入/预期

### 2.1 提交集合（层 7 门与槽序）
- 站层号：`SplatStation::layer()` 逐站定值 `UberSplat=19／ShadowFallback1=3／Class2=8／Class3=17／ShadowFallback2=4／SelectionCircle=7／SingleSlot=21`（e0268 增补 B 的 21 站序中叠层七站位次）。
- 首交付范围常量 `LAYER_SELECTION_CLASS1 = 7`；`SplatFrame::submission()` 只出该站，其余站不进提交面。
- 槽门＝既有 `iter_gate(CLASS_SELECTION_CIRCLE, 0, load_flag)`（`fallback_gate` 五门含 `f&4` 本帧可视位；`load_flag` 为回退门第二析取项的显式输入）。
- 预期：两枚合法槽（Plain／Dotted）→ `draws` 槽序 `[0,1]`；一枚 `SLOT_ACTIVE|SLOT_SHOWN` 但未装纹理的裸槽 → 不入 `draws`，落一条 `SplatDrawSkip{layer:7, slot, reason:TextureMissing}`（**不静默造空提交**）。

### 2.2 顶点流与色带（V6/V6b 位级）
- 发射序：格式 (0,3)（`FUN_6f0e38e0(0)`＋`FUN_6f0e38d0(3)`）→ 顶点流 `FUN_6f0e35b0`（ECX=顶点数、EDX=位置指针）→ `FUN_6f704950` 纹理绑定 → `FUN_6f0e3520(4)`（`GL_TRIANGLE_STRIP`）→ `FUN_6f0e3670` 结束批。
- 顶点流步长族：位置 12／法线 12／色 `4 或 0`／UV 8 ⇒ `VertexStream{position:12, normal:12, color:4|0, uv:8}`、`VertexFormat::FALLBACK`。
- 色分支（勘误②采纳）：`[+0x84]==[+0x54]`（色数==顶点数）⇒ `SplatColorBand::PerVertex`（stride 4）；否则 `FUN_6f7261d0` 单常量色 ⇒ `SplatColorBand::Constant(u32)`（stride 0）。
- 预期：两槽均未置 bit10（`SLOT_FOG` 以外无逐顶点色体）⇒ 均走常量色支，值＝`SplatColorInputs::neutral`（`0xffff_ffff` 显式输入；缺省 0 不代表示引擎值，头注明示）。

### 2.3 几何与纹理身份
- 索引体（V2b）：sx=sy=2 ⇒ 顶点数 `(2+1)(2+1)=9`、u16 索引数 `2((H−1)W+H)−2 = 16`；行首尾各一退化点、行模式行首 `[rb,rb]` 行尾 `[rb+2W−1,rb+2W−1]`。
- 顶点填充（C 节式）：世界 128 网格吸附；`u=(格线x−(pos.x−origin.x))/size_x`、`v=1−(格线y−(pos.y−origin.y))/size_y`；z 末段 `+Z_TABLE[imageType]`（`@0x6fb6a680` 十项表，class 1→`3.0`）。
- 纹理身份：分档键 `Med`／`MedDotted`（选圈池建站分档，`config.texture_path` 与 Dotted 分档）。

### 2.4 设备态（只用已核证条件）
- `SplatDeviceState::from_class(1)`：`state=0x9`／`fmt=2`／`blend`／`draw_mode`／`blend_src`／`blend_dst`／`alpha_ref=0xc0`（`ALPHAREF_TABLE[1]`）。
- base=0x7f 六位生效 `base & ~record`：bit0 Lighting **OFF**／bit1 Fog **ON**／bit2 DepthFunc **LEQUAL**／bit3 DepthMask **OFF**／bit4 Cull **ON**／bit5 DrawBuffer **BACK**。
- **不入**：采样（wrap/clamp）、纹理单元模式、逐顶点色 GL 类型与分量序、雾参数——见 §4 未决。

### 2.5 帧入口验收
- 经**正常 `render_frame_3d` 入口**（encode+submit）喂真实结构非空 `SplatFrame`：`FrameOutcome::splat_draws` 断言层号 7、槽序 `[(7,0),(7,1)]`、顶点 9、索引 16、`SplatColorBand::Constant(0xffff_ffff)`、设备态、纹理身份；`splat_skips` 一条 `(7, bare)` `TextureMissing`。
- 交付面机械钉死：同一帧**带/不带叠层带** `read_frame` 逐位相同 ⇒ 提交数据不改变呈现（无 GPU pass）。

## 3. 实现范围

- **新增** `crates/war3/src/render/splat_draw.rs`（约 480 行）：0xa0 槽 → 绘制提交记录。
  - `SplatColorBand{PerVertex, Constant(u32)}`＋`stride()`；`SplatSkipReason{Inactive, ClassStateUnmapped, TextureMissing, GeometryEmpty, GeometryInconsistent}`；`SplatDrawSkip{layer, slot, reason}`。
  - `SplatColorInputs{fog_color, chain_edx}`（常量色支两操作数显式输入）；`SplatDeviceState{state, fmt, blend, draw_mode, lighting, fog, depth_lequal, depth_write, cull_face, draw_buffer_back, blend_src, blend_dst, alpha_ref}`＋`from_class()`。
  - `SplatDraw{layer, slot, class, texture, device, vertex_format, stream, color_band, positions, normals, uvs, vertex_colors, indices}`＋`from_slot()`（active→类号表→纹理→几何 四道前置检）＋`vertex_count()`／`index_count()`／`summary()`；`SplatDrawSummary` 同字段只读快照。
  - 地址锚常量 `FN_CONSTANT_COLOR=0x6f7261d0`、`FN_FALLBACK=0x6f737400`、`FN_FALLBACK_DRAW=0x6f737310`、`FN_SET_FORMAT_A/B`、`FN_EMIT_STREAM`、`FN_DRAW_INDEXED_RAW`、`FN_END_BATCH`、`FN_BIND_TEXTURE`、`CLASS_STATE_VA=0x6fa585a0`、`CLASS_FMT_VA=0x6fa585d0`、`BLEND_SRC_VA=0x6fb66c30`、`BLEND_DST_VA=0x6fb66c48`、`ALPHAREF_VA=0x6fb66618`、`HOST_FOG_COLOR_OFFSET=0x2fc`；3 个单元测试（`class1_device_state`／`color_band_two_ways`／`skip_reasons`）。
- **改** `crates/war3/src/render/frame_splat.rs`（149→约 225 行）：`LAYER_SELECTION_CLASS1`、`SplatStation::layer()`、`SplatFrame.colors`、`SplatSubmission{draws, skips}`＋`SplatFrame::submission()`。
- **改** `crates/war3/src/render/frame3d.rs`（800→823 行）：`FrameOutcome` 增 `splat_draws`／`splat_skips`，`encode_impl` 在 `validate` 后构造；头注 pass3 段改写为「叠层带」（仍无 GPU 栅格化 pass）。
- **改** `crates/war3/src/render/mod.rs`（仅本窗 10/1 增量，行尾保持 CRLF）：模块与再导出。
- **改测试**：`tests/render_splat_w_e0300.rs`（1647→1843 行，新增 `splat_w3_class1_submission`）、`tests/render_frame3d.rs`（1461→1668 行，新增 `splat_class1_submission_through_render_frame`）、`tests/model_palette_e0260.rs`（`FrameOutcome` 字面适配）。
- **文档**：`docs/evidence/e0300.md`（消费注记十七）、`docs/evidence/e0268.md`（消费注记二）、`docs/EVIDENCE.md`（两行增补/开发列短引用）、`docs/TRACKS.md`、`.zcode/plans/worldrender-parity-ledger.md`。

## 4. 未决项（登记不造缺省；均给原版地址）

1. **纹理采样 wrap/clamp**：装载侧 `FUN_6f73ca20` 之下的采样参数设置未取证 ⇒ 提交面只带 `TextureKey` 身份，不带采样态。
2. **纹理单元模式**：`FUN_6f0eb230`／`FUN_6f0e5220(record)` 未逐句 ⇒ 不带 `TEXTURE_ENV` 类状态。
3. **逐顶点色 GL 类型与分量序**：`FUN_6f0f1370` 未逐句 ⇒ `PerVertex` 只记 stride 4，不记 GL 类型/分量顺序（本窗交付面无逐顶点色支实例，两槽走常量色）。
4. **雾参数站**：`SplatColorInputs{fog_color, chain_edx}` 两操作数只承载调用方链携带值，雾体（`FUN_6f725d90`）未消费 ⇒ 常量色核的雾支在本窗不启用。
5. **wgpu 无固定 alpha test**：`alpha_ref` 只作数据承载，呈现侧若开 pass 需以着色器 discard 等价实现（归 GPU 窗）。

## 5. 验证结果（定向口径；**全量未跑（多窗口令 2026-12-05）**）

- 任务书指定三套件（`cargo test -p war3 --features render --test render_splat_w_e0300 --test render_frame3d --test render_terrain_cliff_stategl`）：
  - `render_splat_w_e0300`：**19 passed / 0 failed**（原 18＋新增 `splat_w3_class1_submission`：跳过面 `TextureMissing@(7,2)`、槽序 `[0,1]`、层号 7、class 1、顶点 9／索引 16、索引内容＝V2b 摘要前缀、步长 `(12,12,0,8)`、`VertexFormat::FALLBACK`、色带 `Constant(0xffff_ffff)`、设备态全字段、128 吸附、z＝`Z_TABLE[1]=3.0`、UV 按 C 节式〔`u=−88/100`、`v=1+88/100`〕、纹理身份 Med／MedDotted、`summary()` 同字段）
  - `render_frame3d`：**12 passed / 0 failed**（原 11＋新增 `splat_class1_submission_through_render_frame`：正常 `render_frame` 入口断言层号/槽序/顶点/索引/色带/设备态/纹理＋`splat_skips` 一条＋带与不带叠层带 `read_frame` 逐位相同）
  - `render_terrain_cliff_stategl`：**4 passed / 0 failed**
- 库内单测：`render::splat_draw` **3 passed / 0 failed**。
- 同域回归：`model_palette_e0260` 5/5、`selection_circle_e0264` 12/12、`battle_upres_e0264` 24/24、`team_shadow_e0264` 7/7、`render_terrain_w13_e0300` 8/8 —— 全绿。
- `cargo check -p war3 --features render --lib`：**EXIT=0**；`cargo check -p war3 --features render --all-targets`：**EXIT=0**。
- `evidence_index_format`：**5 passed / 0 failed**（索引改动后加跑）。
- 行尾纪律：`render/mod.rs` 工作树为 CRLF，rustfmt 曾把整文件翻成 LF（`git diff --numstat` 332/323）——已用 Python 恢复 CRLF，diff 回到 10/1 仅本窗增量；`index_body.rs`（他窗在途，CRLF 工作树）零触碰。

## 6. 沿留与下一窗入口

- 其余六站（19/3/8/17/4/21）的提交数据化＝后续刀（各自已登记契约不变；本窗只加 `SplatStation::layer()` 常量与站门）。
- GPU 栅格化 pass＝需先闭 §4 的 1/2/3/5 四缺口（采样装载侧、纹理单元模式、逐顶点色 GL 形、alpha test 等价），届时才有离屏读回断言的验收面。
- 选圈生命周期、宿主建池、视域活值、帧宿主接线归各自窗口（本窗零触碰）。
- 零新 E-ID、零 REA job、零 War3.exe 启动/attach。
