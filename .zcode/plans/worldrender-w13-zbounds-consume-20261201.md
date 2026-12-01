# 世界渲染 W13 窗（纯消费写码）：E-0300 增补十一 F 节 1–5 落码（w44⑫）

- 开工：2026-12-01。窗=主目录（分支 main），开工基点 `HEAD=38e59e60`==`origin/main`（工作树内 B8-W 在途改动 `world_runtime/` 与 `e0250.md`，本窗严禁触碰）。
- 身份核对：
  - `War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- 纪律：纯消费写码窗，零 REA job、零 War3.exe 启动、零 attach；先写测试后写行为码；预期值全部由已登记探针模型 `evidence/parsers/e0300-w12-models.py`（经 `e0300-w12-zbounds-predicates.py --check` PASS=42/FAIL=0 双跑同哈希 `56df3e65…6e5d` 与 Game.dll 真字节逐位对拍 0 不符）机械生成，不手抄；定向测试与正式全量门一律在隔离树 `.local/w13-iso/`（`git archive 38e59e60`＋仅本窗文件叠加＋`testdata` PowerShell Junction）执行。

## 目标

逐字消费 `docs/evidence/e0300.md` 增补十一「F 落码契约」1–5 与「G 勘正候选」W12-1..5：

1. **Q1 块 z 界／AABB／包围球**：新增 `crates/war3/src/render/terrain_block_bounds.rs`，落 `block_z_bounds`（`FUN_6f71f370`：闭区间 5×5 角、初值 `+inf/-inf`、地形高 `6f727a80(7)`＋水面高 `6f72e430(0,0.0f)` 门 `[host+0x30c]!=0 ∧ bit4 ∧ (water_z - gz) > 0.0`、包围球半径 `[+0x48]`、`[host+0xd4/+0xd8]` 同步更新）、`block_aabb`（`6f726430`：`[+38]-128..([+38]+512)+128`）、`block_sphere`（`6f726500`）。
2. **Q2 特殊格四路真算＋`corner_is_high` 4-角/格修复**：
   - `terrain_cliff_shadow::special_cell` 消除外部三布尔占位，按 `FUN_6f72d060` 直连角网格（复用 `6f72e020`/`6f72cf30` 并新增 `6f732f20` 的 `0x6fa58408` 表 `+0`/`+4` 双 16 串匹配；标注 `6f72cf30` 语义为 4 角悬崖层差非水域，依据 W12-3）；
   - 修正 `terrain_normal.rs:258` `corner_is_high`（`FUN_6f72d1d0` 改为每邻格查全部 4 角，依据 W12-2；逐处核对既有 `terrain_normal`/三图锚）。
3. **Q3 设备态上电初值与首模板槽**：
   - 修正 `terrain_cliff_glstate::DeviceState::fresh()` 为 `(base=0x7f, record=0, shadow_base=0x7f, shadow_record=0, depth_mask=true)` 配 `FUN_6f0ea500` 重放语义，并修正 `bit5`（`glDrawBuffer`）差量门传 `record=0, recordShadow=0`（依据 W12-4）；
   - `terrain_cliff_fallback` 增首建 `FUN_6f713250`（`flags=0x3`）与六类归属注记（`class 0`=影、`class 4`=UberSplat，依据 W12-4）。
4. **Q4/Q5 水层表装载映射＋混合表 6 档收紧**：
   - 新增 `crates/war3/src/render/terrain_water_table.rs`，实现 `Water.slk`→`WaterLevelInfo` 装载映射（`FUN_6f6c6130` `alphaMode→fmt {0→2,1→3,2→4,3→5,4→1,else→0}`、`+0x158=(lighting!=0)?8:9`、`+0x108=height*128`、little-endian 4CC `FUN_6f6c8d20`（W12-5）、`+0x110..0x12c` 缩放、`ctx+0x964/968/96c` 岸波旗）；
   - 将 `terrain_cliff_glstate::BLEND_TABLE` / `ALPHAREF_TABLE` 收紧为 6 项（`mode 0..=5`，与 `device/submitband.rs` E-0234 一致）。
5. **注册表同步（`terrain_geoset.rs` 11→9）**：销案 `BindBlockB08`、`LayerTableLoad`；改述 `ShadowProjection`（同步 W10/W11 现状：静态 GL 站已落码闭合、残余仅 J6 他机像素）与 `LayerRingBand`（装载与态链闭、余水体网格几何按需转录）；其余 7 项不变。

## 证据 ID

- 主依据：`E-0300` 增补十一（A–H 节，含 F 节 1–5 落码契约与 G 节勘正候选 W12-1..5）；连带引用 E-0300 增补三/五/六/八/九/十、E-0234（6 档混合表）、E-0298（法线公式）。

## 资源／REA 依赖

- 零 REA job；零新建外部解析脚本入库（向量生成器仅在 `.local/w13/` 临时运行，引用仓库内已登记的 `evidence/parsers/e0300-w12-models.py`）。
- 权威摘要：`evidence/summaries/e0300-w12-zbounds-predicates.txt`（复跑 `--check` PASS=42 / FAIL=0，sha256 `56df3e65c7254debdbb83ecf5f69fcd5efd3b1e34c160af7b6ec9f7e1c4e6e5d`）。
- 真档语料：`testdata/WarcraftIIIFrozenThrone/` 下 `War3Patch.mpq→War3xLocal.mpq→War3x.mpq→war3.mpq` 中的 `TerrainArt\Water.slk` 及三图 `war3map.w3e`。

## 实现范围

- 新增模块：
  - `crates/war3/src/render/terrain_block_bounds.rs`（LF）
  - `crates/war3/src/render/terrain_water_table.rs`（LF）
- 修改模块：
  - `crates/war3/src/render/terrain_normal.rs`（LF）
  - `crates/war3/src/render/terrain_cliff_shadow.rs`（LF）
  - `crates/war3/src/render/terrain_cliff_glstate.rs`（LF）
  - `crates/war3/src/render/terrain_cliff_fallback.rs`（LF）
  - `crates/war3/src/render/terrain_geoset.rs`（LF；仅改注册表、W12-3 注记与单测）
  - `crates/war3/src/render/mod.rs`（**CRLF 保持**）
- 测试套件：
  - 新增 `crates/war3/tests/render_terrain_w13_e0300.rs`＋`crates/war3/tests/render_terrain_w13_e0300/vectors.rs`
  - 同步既有测试（按 W12-2 / W12-4 / Q5 / 11→9 逐处注依据）
- 账目文档：
  - `docs/evidence/e0300.md`（CRLF 保持；认领块＋消费注记十）
  - `docs/EVIDENCE.md`（LF；仅改 E-0300 行开发列）
  - `.zcode/plans/worldrender-parity-ledger.md`（LF；追加 w44 第⑫轮）
  - `docs/TRACKS.md`（LF；仅动 TR-RENDER 与台账末节索引世界渲染行）

## 未决项（本窗不猜测、沿留登记）

1. J6 运行期他机像素：投影／回退两路实际 framebuffer 像素、sampled shadow texel、`0xa0` 槽实际注册时序；本窗不接入帧合成。
2. 水体每块网格几何生成与帧动画填充体（`FUN_6f718a70/6f71a0f0/6f72f790/6f72f6e0/6f73a830`）：未取证不猜，保持按需转录沿留。
3. 增补九待桥 43 体 Ghidra 复采（桥热后另窗补）。
4. `rec+0xc bit3` 运行期置位方（`NoGroundGateWriter` 沿留）与附加形变层 `host+0x790` 非空域沿留。

## 验证结果

- 权威摘要复核：`python -I -X utf8 evidence/parsers/e0300-w12-zbounds-predicates.py --check` → `MATCH PASS=42 FAIL=0 sha256=56df3e65c7254debdbb83ecf5f69fcd5efd3b1e34c160af7b6ec9f7e1c4e6e5d`。
- 先红后绿：在隔离树首跑 `cargo test --workspace --test render_terrain_w13_e0300 --no-run` → `EXIT=101`（17 处未解析模块/符号错误）；落码并按 W12-2 独立 Python 4-角/格补丁副本复算更新受波及旧锚后全绿。
- 聚焦验证（隔离树，基点 `38e59e60`＋仅本窗 16 档）：
  - 新套件 `render_terrain_w13_e0300`：**7 passed / 0 failed**；
  - 库内 `render::terrain_`：**80 passed / 0 failed**；
  - 同域回归 12 套件：`render_terrain_cliff_stategl` 4/4、`render_terrain_cliff_shadow` 16/16、`render_terrain_cliff_band` 8/8、`render_terrain_geoset_e0300` 6/6、`render_terrain_geoset_band2` 8/8、`render_terrain_geoset_source` 5/5、`render_terrain_model_load` 5/5、`render_terrain_cliff_types` 6/6、`render_terrain_gpu_e0212` 4/4、`render_terrain_overlay_wpm_e0298` 8/8、`terrain_normal_e0298` 6/6、`evidence_index_format` 5/5（共 13 套 88/88）；
  - `cargo check --workspace --all-targets`：**EXIT=0**（本窗新建与修改文件零警告）；
  - `rustfmt --edition 2021` 单文件格式化新档＋全 16 档字节级行尾核对（`render/mod.rs` 与 `docs/evidence/e0300.md` 保持纯 CRLF，其余纯 LF）。
- 正式全量门（隔离树 `.local/w13-iso/`，基准＝最新 `HEAD a40cd9fd`［含 B8-W `b71600ed`/`a40cd9fd`；开工前基线 `38e59e60` 为 320 块 3224/0，`a40cd9fd` 为 321 块 3233/0］＋仅本窗 16 档＋`docs/EVIDENCE.md` 纯 W13 增量 blob，`testdata` 为 PowerShell Junction，收尾前已先删 Junction 并移除隔离树）：
  - `cargo test --workspace --no-run` 预热：`EXIT=0`（零 LNK1104）；
  - `./war3rs.ps1 test`：**EXIT=0，322 块，3242 passed / 0 failed / 0 ignored / 0 SKIP_ENV / 0 LNK1104**（相对 `a40cd9fd` 恰好 +1 块 +9 测：`render_terrain_w13_e0300` 7 测＋库内 `terrain_block_bounds`/`terrain_water_table` 单测 2 测；含 `evidence_index_format` 5/5；日志 `.local/w13/full_test.log`，sha256 `73aaf924b21bda3e9191c17b0cf05dde89fa469c9573a94da29cb70987b408ce`）；
  - `./war3rs.ps1 build`：**EXIT=0**（`Finished release profile [optimized + debuginfo] target(s) in 1m 06s`；日志 `.local/w13/full_build.log`，sha256 `57b9b17f6472118d20ad376da5444d34f3efcb67e3012be3eb14f29290cb8926`）。

