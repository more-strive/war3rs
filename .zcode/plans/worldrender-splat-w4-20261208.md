# SPLAT-W4 纯消费写码窗任务记录（世界渲染与模型资产线 `worldrender w44㉜`）

- **日期**：2026-12-08
- **窗口类型**：纯消费写码窗（零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉推断/OCR/截图）
- **开工基线**：本地 main `a21ecf06`（`2d4fd2e5` SPLAT-W3 在库可见；任务书所注「w44 第㊼轮／消费注记十」核对实为 `worldrender-parity-ledger.md` **w44 第㉛轮**与 `docs/evidence/e0300.md` **消费注记十七**，本窗顺延认领 **w44 第㉜轮**、**消费注记十八**）
- **目标二进制（sha256 实测核对）**：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe`：`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
  - 状态表与七站分派门（`0x6fa585a0`/`0x6fa585d0`/`0x6fb66c30`/`0x6fb66c48`/`0x6fb66618`/`0x6fb6a680`、`FUN_6f3681c0`/`FUN_6f363020` 七臂、`FUN_6f7378d0`/`FUN_6f737620`/`FUN_6f7373d0`/`FUN_6f76f190`）已用只读 Python（`.local/pylib` capstone 5.0.7）复核，全部与在档证据吻合，零新 REA job。
- **权威证据（全部在库，纯消费）**：
  - `E-0300` 增补十 A/B（设备态机位、`FUN_6f0eaa60`/`FUN_6f0eb3c0` 差量门、`CLASS_STATE@0x6fa585a0`、`CLASS_FMT@0x6fa585d0`、`BLEND_SRC@0x6fb66c30`、`BLEND_DST@0x6fb66c48`、`ALPHAREF@0x6fb66618` 六档、回退六类生效态）／E（`FUN_6f737620` 编排门 `ctx+0x970&0x80 ∧ visible_gate ∧ ctx+0x970&0x100`）
  - `E-0300` 增补十一 C/E（0xa0 六类归属正名、混合/alpha 6 项表界定谳）
  - `E-0300` 增补（SPLAT-EV）A/B/C/D/E/F/G/H/I（建站/索引/填充/走查/逐顶点色/V6 发射序与勘误①②/`FUN_6f7261d0` 常量色影支与非影支/`FUN_6f7373d0` 单槽站/+0x970 census）
  - `E-0300` 消费注记十四／十五／十六／十七（SPLAT-W / W2 / SELPOOL-W / W3 既落承载）
  - `E-0268` 增补 A（分派器 `FUN_6f76f060` 17 臂 case→类号/子模式）／B（帧层 21 站序 `FUN_6f3681c0`→`FUN_6f363020`）＋消费注记一／二
  - 验收摘要：`evidence/summaries/splat-ev-static.txt`（S1/S2/S3/S4b/S5/S6/S14/S15/S16/S17/S18）、`evidence/summaries/splat-ev-emu.txt`（V2a/V2b/V5/V6/V6b/V9/V10）、`evidence/summaries/e0300-w10-statetable-probe.txt`
- **并行避让**：他窗在途文件（`menuflow/**`、`glue/cases/single_player.rs`、`render/atlas/providers.rs`、`render/terrain_cliff_fallback/index_body.rs`、`docs/evidence/e0275.md`、`docs/evidence/e0334.md`、`docs/evidence/e0313.md`、`docs/evidence/e0335.md`、`.zcode/plans/menu-parity-ledger.md`、`.zcode/plans/menu-editbox-cjk-20261208.md`）零触碰。

## 1. 目标

消费 SPLAT-W3 沿留①——把 `SplatFrame::emission()` 叠层中尚未提交数据化的**其余六站（19/3/8/17/4/21）**按 E-0300 增补十 A/B 与消费注记十七同构承载逐站补齐，使全帧叠层七站（19→3→8→17→4→7→21）统一由 `SplatFrame::submission()` 产出 `SplatDraw`／`SplatDrawSkip`，经正常 `Frame3d::encode_frame`／`render_frame` 入口写入 `FrameOutcome::splat_draws`／`splat_skips`；同时把站 3／4（影回退）在 `FUN_6f737620(0,1,1/2)` 中的 CTerrain 门显式落入 `SplatFrame::shadow_fallback_gate`。

沿留②③④不属本窗：GPU 栅格化 pass 四缺口（采样 wrap/clamp、纹理单元模式、逐顶点色 GL 类型/分量序、雾参数与 alpha test 等价）维持未闭、**不开 pass**；选圈生命周期／宿主建池／视域活值／帧宿主接线归各自窗口，零触碰。

## 2. 证据契约与验收输入/预期

### 2.1 七站全表（`FRAME_STATION_ORDER` 序＝19→3→8→17→4→7→21；e0268 增补 A/B + e0300 增补十 A/B/E + SPLAT-EV F/G/H）

| 序 | `SplatStation` | 层号常量 | 分派 case | 入口链 | 站级门（`SplatFrame`） | 槽选法 | 类号 | `CLASS_STATE` | 生效态（base=0x7f） | 常量色支（`FUN_6f7261d0`） |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | `UberSplatClass4` | `LAYER_UBERSPLAT_CLASS4 = 19` | `0x0e` | `FUN_6f7378d0`→`6f7276d0`→`6f7376b0`→`6f737400(4,0)` | `ubersplat_gate`（`[ctx+0x970]&0x4000`） | `iter_gate(4, 0, load_flag)` | 4 | `0x8` | **Lighting ON**/Fog ON/LEQUAL/DepthMask OFF/Cull ON/BACK | `[+0x48]` 直返 |
| 2 | `ShadowFallbackSub1` | `LAYER_SHADOW_FALLBACK_SUB1 = 3` | `2` | `FUN_6f737620(0,1,1)`→`6f737400(0,1)` | `shadow_fallback_gate`（`[ctx+0x970]&0x80 ∧ visible ∧ &0x100`） | `iter_gate(0, 1, load_flag)`（`!(f&0x200)`） | 0 | `0x9` | Lighting OFF/Fog ON/LEQUAL/DepthMask OFF/Cull ON/BACK | 影支 `magic_div_argb(chain_edx, fog_color)` |
| 3 | `MarkerClass2` | `LAYER_MARKER_CLASS2 = 8` | `0x0a` | `FUN_6f737400(2,0)` | 无（恒开） | `iter_gate(2, 0, load_flag)` | 2 | `0xd` | Lighting OFF/Fog ON/**ALWAYS**/DepthMask OFF/Cull ON/BACK | `[+0x48]` 直返 |
| 4 | `MarkerClass3` | `LAYER_MARKER_CLASS3 = 17` | `0x0b` | `FUN_6f737400(3,0)` | `class3_enabled`（`[esi+0x324]≠0`） | `iter_gate(3, 0, load_flag)` | 3 | `0xd` | Lighting OFF/Fog ON/**ALWAYS**/DepthMask OFF/Cull ON/BACK | `[+0x48]` 直返 |
| 5 | `ShadowFallbackSub2Water` | `LAYER_SHADOW_FALLBACK_SUB2_WATER = 4` | `3` | `FUN_6f737620(0,1,2)`→`6f737400(0,2)` | `shadow_fallback_gate`（同站 3） | `iter_gate(0, 2, load_flag)`（`f&0x200`） | 0 | `0x9` | Lighting OFF/Fog ON/LEQUAL/DepthMask OFF/Cull ON/BACK | 影支（或 `bit9|bit10` 走 `PerVertex` stride 4） |
| 6 | `SelectionClass1` | `LAYER_SELECTION_CLASS1 = 7` | `9` | `FUN_6f737400(1,0)` | 无（恒开） | `iter_gate(1, 0, load_flag)` | 1 | `0x9` | Lighting OFF/Fog ON/LEQUAL/DepthMask OFF/Cull ON/BACK | `[+0x48]` 直返（SPLAT-W3 既有） |
| 7 | `SingleSlot` | `LAYER_SINGLE_SLOT = 21` | `0x0d` 尾 | `FUN_6f363289`→`6f76f190`→`6f7373d0(idx)`→`6f740f10`+`6f737310` | `single_slot_enabled ∧ single_slot.is_some()`（`[+0x2fc]≠0 ∧ [+0x300]≠−1`） | **直取 `[idx]`**（不过 `iter_gate`） | 槽自身 `0..=5` | `CLASS_STATE[c+6·bit9]` | 按槽自身类号 | 按槽自身类号与色分支 |

- 全七站混合/alpha 共享：`CLASS_FMT` 六类全 2 ⇒ `fmt=2, blend=2, blend_src=0x302 (GL_SRC_ALPHA), blend_dst=0x303 (GL_ONE_MINUS_SRC_ALPHA), alpha_ref=4 (ALPHAREF_TABLE[2] ⇒ GEQUAL(4/255)), draw_mode=4 (GL_TRIANGLE_STRIP)`，`vertex_format = VertexFormat::FALLBACK`，`stream = {12, 12, 4|0, 8}`。
- `SplatFrame::submission()` 与 `SplatFrame::emission()` 共享唯一站序/门控/选槽逻辑：门关站既不入 `splat_stations`，也不产生任何 `draws`/`skips`。
- 站 19 `FUN_6f7376b0([+0xb0])` 前置 tick 属未闭深体（e0300 J 节④）＝调用方侧边界，本带只读 registry，不造替身 tick。
- 站 21 `FUN_6f7373d0` 强刷半边 `FUN_6f740f10` 沿 SPLAT-W2 登记＝调用方侧 `walk::force_refresh`；本带只做绘半边 `FUN_6f737310`；`single_slot` 越界/空槽/非 active 落 `SplatDrawSkip { layer: 21, slot, reason: SplatSkipReason::Inactive }`（引擎无守卫直址读，产品不镜像 OOB）。

### 2.2 验收输入与预期

1. **库单测 `render::splat_draw`（六类设备态＋双色带＋跳过面）**：
   - 遍历 `class 0..=5 × bit9 ∈ {0,1}`，逐类断言 `state`（`[0x9,0x9,0xd,0xd,0x8,0xd]` 双行同值）、`fmt=2`、六位生效态（class 4 Lighting ON／class 2·3·5 DepthFunc ALWAYS／全类 DepthMask OFF）、混合 `(0x302,0x303)`、`alpha_ref=4`；
   - 断言 class 0 常量色支走 `FUN_6f7261d0` 影支（V6b：`chain_edx=0xff0000ff, fog=0xff808080 → Constant(0xff000080)`），非影类 1/2/3/4/5 直返 `[+0x48]`。
2. **套件 `render_splat_w_e0300`（新增 SPLAT-W4 验收测试）**：
   - **全七站提交面**：池中按建站契约建立六类槽（class 4 UberSplat、class 0 非水上影、class 0 水上影带 `bit9|bit10`、class 2、class 3、class 1 选圈、外加一枚隐藏非可视 `f&4==0` 的 class 5 槽供站 21 单槽直绘＋一枚无纹理裸槽验跳过），经 `walk::refresh`（＋站 21 目标槽经 `walk::force_refresh`）后跑 `SplatFrame::submission()`：
     - 断言 `draws` 精确站序与层号：`[(19, i4), (3, i0), (8, i2), (17, i3), (4, i0w), (7, i1), (21, i5)]`；
     - 逐站断言 `class`、z 抬升（`Z_TABLE[c]` 机械取自 S5 摘要）、`device` 全字段（站 19 `state=0x8` Lighting ON；站 3/4/7 `state=0x9` LEQUAL+Lighting OFF；站 8/17/21(class 5) `state=0xd` ALWAYS+Lighting OFF；全类 `depth_write=false`）、色带（站 3 影常量色 V6b `0xff000080`；站 4 水上影 `bit9|bit10` 走 `PerVertex` stride 4 且逐顶点 A 通道＝V10 `0x80` 乘雾/LUT；站 19/8/17/7/21 走 `Constant(slot.color)` stride 0）；
     - 断言站 21 绕过 `iter_gate`（目标槽 `f&4==0` 且 `load_flag=false` 仍合法出 `SplatDraw`）；
     - 断言全七站序列喂入 `terrain_cliff_glstate::DeviceState::fresh()` 差量门产生精确 GL 差量链（`0→0x8: [DepthMask(false)]`、`0x8→0x9: [Disable(GL_LIGHTING)]`、`0x9→0xd: [DepthFunc(GL_ALWAYS)]`、`0xd→0xd: []`、`0xd→0x9: [DepthFunc(GL_LEQUAL)]`、`0x9→0x9: []`、`0x9→0xd: [DepthFunc(GL_ALWAYS)]`）；
   - **门控与跳过面**：
     - `ubersplat_gate=false` → 层 19 缺席（零 draw 零 skip）；
     - `shadow_fallback_gate=false` → 层 3 与层 4 同缺席（零 draw 零 skip，`emission()` 亦不含两站）；
     - `class3_enabled=false` → 层 17 缺席；
     - `single_slot_enabled=false` 或 `single_slot=None` → 层 21 缺席；
     - 站 21 指向空槽/越界槽/无纹理槽/未填充空几何槽 → 分别落对应 `SplatDrawSkip { layer: 21, slot, reason }`（`Inactive` / `TextureMissing` / `GeometryEmpty`）。
3. **套件 `render_frame3d`（新增 SPLAT-W4 正常帧入口 WARP 测试）**：
   - 经 `Frame3d::render_frame` 正常入口喂全七站非空 `SplatFrame`：断言 `FrameOutcome::splat_stations` 七站序、`FrameOutcome::splat_draws` 七站全字段（层号 `19/3/8/17/4/7/21`、设备态差量、影常量色与水上逐顶点色、单槽直绘）、`FrameOutcome::splat_skips`（各站异常槽跳过含站 19 无纹理裸槽）；
   - 断言带与不带全七站叠层带 `read_frame` 逐位相同（无 GPU 栅格化 pass）。

## 3. 实现范围

- `crates/war3/src/render/frame_splat.rs`：补齐七站层号常量、`SplatStation::ALL`/`dispatch_case`/`from_layer`、`SplatFrame::shadow_fallback_gate`、`emission()` 接入 `shadow_fallback_gate`、`submission()` 扩展至全七站（共享 `emission()` 单源站序与门控）。
- `crates/war3/src/render/splat_draw.rs`：更新头注契约表覆盖六类七站、`SplatDeviceState::from_class` 以 `blend = fmt` 对齐 `FUN_6f704950(tex, state, fmt)`、新增六类设备态与影常量色单测。
- `crates/war3/src/render/frame3d.rs`：更新头注与 `FrameOutcome::splat_draws` 文档注释为全七站提交面（代码路径已直接消费 `s.submission()`，确认 `emission` 与 `submission` 同态调用零冗余差异）。
- `crates/war3/src/render/mod.rs`：再导出新七站层号常量（保持 CRLF 行尾）。
- `crates/war3/tests/render_splat_w_e0300.rs`：既有 5 处 `SplatFrame` 补 `shadow_fallback_gate: true`；新增 SPLAT-W4 全七站提交数据化、差量门序、门控与跳过面测试。
- `crates/war3/tests/render_frame3d.rs`：既有 3 处 `SplatFrame` 补 `shadow_fallback_gate: true`；新增 SPLAT-W4 经 `render_frame` 正常入口全七站提交＋逐位无呈现验收测试。
- 账目：`docs/evidence/e0300.md` 消费注记十八、`docs/evidence/e0268.md` 消费注记三、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`.zcode/plans/worldrender-parity-ledger.md`。

## 4. 未决项（沿留，登记不造缺省）

1. GPU 栅格化 pass 四缺口（原版地址沿 `splat_draw.rs` 头注）：①采样 wrap/clamp 装载侧 `FUN_6f73ca20` 之下；②纹理单元模式 `FUN_6f0eb230`/`FUN_6f0e5220`；③逐顶点色 GL 类型/分量序 `FUN_6f0f1370`；④雾参数站 `FUN_6f725d90`；⑤wgpu 无固定 alpha test 等价承载。
2. 站 19 前置 tick `FUN_6f7376b0([+0xb0])`（e0300 J 节④）＝调用方侧未消费深体。
3. 站 21 `FUN_6f7373d0` 强刷半边 `FUN_6f740f10`＝调用方侧 `walk::force_refresh`（产品只读帧带映射）；`FUN_6f3681c0` 顶层 `edi==0` 子通道门归帧宿主。
4. `case 16`（class 5）无帧层站（e0268 增补 B 21 站序无 16，仅可由站 21 单槽直绘），如实不造第 8 站。
5. 选圈生命周期／宿主建池／视域活值／帧宿主接线／带插位分拆（水带 14、模型带 11）归各自窗口。

## 5. 验证结果（定向口径；**全量未跑（多窗口令 2026-12-05）**）

- 核心套件（`cargo test --workspace --features war3/render --test render_splat_w_e0300 --test render_frame3d --test render_terrain_cliff_stategl`）：
  - `render_splat_w_e0300`：**21 passed / 0 failed**（原 19＋新增 `splat_w4_all_seven_stations_submission`〔七站序 S2 严格子序列与分派臂双向闭合／六类设备态逐项对齐 V6 12 项表／S5 z 抬升表／V6b 影常量色 `0xff000080` 与水上逐顶点色 V10 `0x80000080`／单槽站绕过 `iter_gate` 绘隐藏 class 5／`DeviceState::fresh()` 差量门八步精确 GL 链／站 19 裸槽 `TextureMissing`〕＋`splat_w4_station_gates_and_single_slot_skips`〔`shadow_fallback_gate=false` 同时关层 3/4／全可选门关仅留站 8·7 且裸槽零跳过／站 21 越界·空槽·未映射类·缺纹理·空几何五类结构化跳过〕）
  - `render_frame3d`：**13 passed / 0 failed**（原 12＋新增 `splat_all_seven_stations_submission_through_render_frame`：WARP 设备经正常 `render_frame` 入口断言七站 `splat_stations`／`splat_draws`／`splat_skips`、`shadow_fallback_gate=false` 双站裁切，以及带全七站与无带 `read_frame` 逐位相同）
  - `render_terrain_cliff_stategl`：**4 passed / 0 failed**
- 库内单测：
  - `render::splat_draw`：**4 passed / 0 failed**（原 3＋新增 `all_six_classes_device_state_and_color_branch` 覆盖 `class 0..=5 × bit9 ∈ {0,1}`）
  - `render::terrain_cliff_fallback`：**4 passed / 0 failed**
- 同域回归（`cargo test --workspace --features war3/render --test ...`，10 套件全绿）：
  - `render_terrain_w13_e0300` 7/7、`render_terrain_cliff_shadow` 16/16、`render_terrain_cliff_band` 8/8、`render_terrain_cliff_types` 6/6、`render_terrain_water_e0300` 7/7、`render_terrain_geoset_e0300` 6/6、`selection_circle_e0264` 12/12、`model_palette_e0260` 5/5、`team_shadow_e0264` 8/8、`battle_upres_e0264` 24/24。
- 编译检查：
  - `cargo check -p war3 --all-targets`：**EXIT=0**
  - `cargo check -p war3 --features render --all-targets`：**EXIT=0**（本窗触及文件零警告；顺手清除了 `splat_draw.rs` 单测既有的一处 `unused_mut`）
- 格式化与行尾：`rustfmt --edition 2021 --check` 本窗 6 件 **EXIT=0**；`render/mod.rs` CRLF 保持（diff 仅 `3/1`）。
- 过程实录（如实）：首跑链接遇到经典 LNK1104 瞬时文件锁，按 `--no-run` 收敛配方重跑第 1 轮即收敛全绿；测试初版 `splat_w4_station_gates_and_single_slot_skips` 把 `remove(removed_idx)` 置于 `clone_append` 前导致空槽被复用，已调整顺序后全绿。
- 索引格式门：`evidence_index_format` **5 passed / 0 failed**（`EVFMT_EXIT=0`；账目落盘后实跑）。
- 全量未跑（多窗口令 2026-12-05）；日志留存 `.local/splat-w4-20261208/`。
