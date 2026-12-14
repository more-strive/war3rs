# 第四轮模块拆分（2026-12-14）

承接第三轮模块拆分（`82ec621a`、`4e18558b`、`c14f99c8` 及同日 `lightning_strip.rs` 单刀补录），把 `crates/war3/src` 下新增超过 1000 行且当前无在途窗口冲突的 5 个源文件按职责拆成同目录子模块。范围是纯组织调整：不改任何行为，公开导入路径经 `pub use` 保持不变，行内单测外移为同名目录 `tests.rs`；仅同步联动 `crates/war3/tests/battle_wsimsub_e0231.rs` 中 6 处直读 `request_queue.rs` 源码文本的红线/勘误检查，改为读取 `request_queue` 模块全树（4 文件拼接，断言零删减、反查更严）。

## 证据 ID 与依赖

- 零新取证、零 REA job。本窗不读二进制、不写行为代码；各模块文档头登记的证据 ID（E-0109、E-0200、E-0212、E-0216、E-0223、E-0231、E-0234、E-0235、E-0249、E-0250、E-0268、E-0281、E-0287、E-0300、E-0326、E-0332 等）及其未决项原样随代码迁移，未动。
- 基准身份：`War3.exe` SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`，`Game.dll` SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（开工实跑 sha256 核对一致）。
- 开工基线 HEAD=`71fc225a`（WSIM-W29）；班中远端/主线推进至 `c4fdfe67`（MENU-EV40 + WSIM-EV33），均零涉本窗触及的 6 个源文件/测试文件与 `docs/CODE_AUDIT.md`。
- 本机未启动 War3.exe、未 attach，未使用任何视觉模型或 OCR。

## 实现范围

5 个源文件（合计 5522 行）拆至入口 2716 行，新增 12 个子模块（其中 1 个为测试外移件 `glue/netglue/tests.rs`），拆后最长的根/子文件为 727 行（`render/world_scene.rs`），最长新子文件为 540 行（`render/frame3d/encode.rs`）：

| 源文件 | 拆分前 | 入口行数 | 新增子模块（行数） |
|---|---:|---:|---|
| `crates/war3/src/glue/netglue.rs` | 1020 | 606 | `netglue/cases.rs`（285）、`netglue/tests.rs`（132，行内 `mod tests` 外移） |
| `crates/war3/src/render/world_scene.rs` | 1004 | 727 | `world_scene/terrain_z.rs`（91）、`world_scene/gpu.rs`（194）（保留既有 `pose.rs` 零触碰） |
| `crates/war3/src/render/frame3d.rs` | 1022 | 489 | `frame3d/encode.rs`（540，`impl Frame3d` 前置校验与编码提交） |
| `crates/war3/src/render/frameui/backend.rs` | 1001 | 391 | `backend/shader.rs`（110）、`backend/geometry.rs`（151）、`backend/draw.rs`（304）、`backend/submit_audit.rs`（66） |
| `crates/war3/src/world_runtime/world_sim_sub/request_queue.rs` | 1475 | 503 | `request_queue/ws29_prov_arms.rs`（200）、`ws30_threshold_timer.rs`（307）、`ws31_ws32_joins.rs`（478） |

测试联动：
- `crates/war3/tests/battle_wsimsub_e0231.rs`：新增 `read_request_queue_module_src()`，把 6 处 `read_evidence(".../request_queue.rs")` 改为拼接读取 `request_queue.rs` 与 3 个新子模块，所有正向 token 断言与负向残留反查均完整覆盖模块全树。

## 机械审计（token 恒等式）

复用 `.local/split-modules-20261204/split.py` 流水线（副本落 `.local/split-modules-20261214/`，隔离树 `git -c core.autocrlf=false archive 71fc225a` + 独立 `CARGO_TARGET_DIR`）：

- `netglue.json`：original 3778 = range 3767 + drop 11 -> **OK**（2 diff hunks；仅 `#[cfg(test)] mod tests { ... }` 壳丢弃与新模块声明）
- `world_scene.json`：original 5952 = range 5952 + drop 0 -> **OK**（3 diff hunks）
- `frame3d.json`：original 5469 = range 5469 + drop 0 -> **OK**（3 diff hunks）
- `frameui_backend.json`：original 5113 = range 5113 + drop 0 -> **OK**（7 diff hunks；`shader_src` 升 `pub(super)`，去除 `draw.rs`/`submit_audit.rs` 冗余 `use super::super::*` 后零警告）
- `request_queue.json`：original 4125 = range 4125 + drop 0 -> **OK**（4 diff hunks）

## 验证结果

全量未跑（多窗口令 2026-12-05）；隔离树聚焦验证全部实际运行输出如下：

- `cargo check -p war3 --lib --bins`（隔离树）：EXIT=0，**0 warning / 0 error**（与基线 `71fc225a` 持平）。
- 定向集成回归套件（14 套，合计 **192 passed / 0 failed / 0 ignored**）：
  - `glue_netglue_e0109`：5 passed, 0 failed（EXIT=0）
  - `glue_netglue_cases_e0109_e0200`：3 passed, 0 failed（EXIT=0）
  - `slot55_band_chain_e0287e`：7 passed, 0 failed（EXIT=0）
  - `world_scene_e0249`：5 passed, 0 failed（EXIT=0，经 `%LOCALAPPDATA%\Temp\split-modules-20261214-exes\` 子目录通道实跑规避 D:\Temp 根写拦截）
  - `world_scene_e0281`：4 passed, 0 failed（EXIT=0，同上通道实跑）
  - `world_scene_owner_team_e0264`：2 passed, 0 failed（EXIT=0）
  - `render_frame3d`：13 passed, 0 failed（EXIT=0）
  - `render_game_frame`：4 passed, 0 failed（EXIT=0，同上通道实跑）
  - `render_direct_e0216`：24 passed, 0 failed（EXIT=0）
  - `frameui_e0216`：6 passed, 0 failed（EXIT=0）
  - `frameui_texture_e0223`：9 passed, 0 failed（EXIT=0）
  - `frameui_slotquad_e0222`：2 passed, 0 failed（EXIT=0）
  - `battle_wsimsub_e0231`：100 passed, 0 failed（EXIT=0）
  - `tick_pool_fire_hook_e0231`：8 passed, 0 failed（EXIT=0）
- `--lib` 同域单测（EXIT=0）：`glue::netglue` 8/8（外移至 `netglue/tests.rs` 数量守恒）、`render::frameui` 5/5、`world_runtime::world_sim_sub` 1/1、`render::world_scene` 0/0、`render::frame3d` 0/0。
- `rustfmt --edition 2021 --check`：全部 18 个触及 `.rs` 文件 EXIT=0 幂等 CLEAN。
- 行尾守恒：18 个 `.rs` 文件与任务记录均为纯 LF（`CR=0`）；`docs/CODE_AUDIT.md` 经 HEAD blob 纯 LF 构造提交。

## 未决项与后续沿留

- 本轮零新增行为未决项。
- 拆分后 `crates/war3/src` 非测试文件 >1000 行剩余 14 个：11 个既有登记结构/单表/单函数沿留正身，外加 3 个待后续窗口空闲后评估拆分的非沿留文件：`world_runtime/unit_attrs/mod.rs`（1825）、`menuflow/runtime/lan.rs`（1781）、`world_runtime/economy.rs`（1042）。
- 规格与日志留 `.local/split-modules-20261214/`（不入仓）；隔离树、Junction 与独立 target 收尾已清理。
