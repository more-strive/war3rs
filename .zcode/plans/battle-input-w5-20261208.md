# INPUT-W5：对局线·纯消费写码（E-0313 增补 INPUT-FHDRV-EV2 契约 C-EV2-1..C-EV2-5）

- **日期**：2026-12-08
- **开工基点**：`HEAD = 3f9e7d0a`（对局台账末节 `R195`）
- **窗口性质**：纯消费写码窗——零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉推断；主目录开发不建 worktree。
- **文件面边界**：限 `crates/war3/src/game_input/**`、`crates/war3/tests/battle_input_*.rs`、`docs/evidence/e0313.md` 与收尾三共享档（BLOBFILE 自提交时 HEAD 构造）；**严禁触碰 `crates/war3/src/render/**`、`game_hud/`、`menuflow/`、`world_runtime/`、`script_runtime/`、`tick_consumers.rs`**。

## 目标与证据 ID

- **证据 ID**：`E-0313` 增补（`INPUT-FHDRV-EV2`，battle R195，`9813d88d`）§A–§G；交叉引用 `E-0335`、`E-0324`、`E-0333`。
- **摘要与依赖**：`evidence/summaries/e0313j-fhdrv-ev2-static.txt`（95/95 PASS，LF 归一 sha256 `c992dfde…0804`）；无额外 MPQ/REA 运行期依赖。

## 契约与验收输入/预期

1. **C-EV2-2（`game_input/world_pick.rs`）**：
   - `FUN_6f3655d0` 尾段 `[0x6f3667c1, 0x6f36683a)` 返回值装配：`WorldPickResult` 严格 `{NoHit(0), SpriteHit(1), TerrainHit(2)}`（无 `3`）。
   - `FUN_6f36ec40` 三分支（`SpriteHit` / `TerrainHit` / `NoHit`）＋`[wf+0x1c4]` 静默清旧门（`gate_f1c4!=0` 时首次 `NoHit` 静默清旧不发离场）＋三路实体分流（`'+wgh'` `CGhostImage`→`0x1a0067`、`'+trk'` `CTrackable`→enter 时 `0x1a006a`→`CTrackable::OnTrack` (`FUN_6f210b30`)→入场门＋订阅门→`0x80208` `EVENT_GAME_TRACKABLE_TRACK` 经 `slot4 fire`、其余→`0x1a0066`），先离场（`+0x34=0`）后入场（`+0x34=1`）。
   - 四事件类 RTTI 锚与 `0x6f35edb0` 唯一站宿主（`0x6f367f6e`∈`CWorldFrameWar3::slot14`）；同步勘正 `handler_stack.rs` / `modes.rs` 旧标签注释。
   - `FUN_6f36c240` 清当前 hover 并发离场 `0x1a0066`（`+0x34=0`）纯核。
2. **C-EV2-3（`game_input/modes.rs`）**：
   - `CSelectMode`（`slot9=0x6f372590` 激活含 `[wf+0x1c0]` 门＋注册 `0x1a0066`/`0x1a0067`＋尾部 `FUN_6f36f210` 按缓存坐标重跑拾取；`slot10=0x6f373400` 注销）、`CTargetMode`（`slot9=0x6f38c070` 兼置 `[wf+0x1c4]=1`＋注册／`slot10=0x6f390c40` 注销）、`CBuildMode`（`0x6f3c33e0`/`0x6f3c2a90`）对称注册注销模型与三张 `slot3` 跳表锚。
3. **C-EV2-4（`game_input/mouse_event.rs`）**：
   - `CMouseEvent`（`vt=0x6f956574`，52 B = 13 dword，初值 `event_id=-1, ui_x=ui_y=0.5f = 0x3f000000`，勘正 R188 `1.0f`）、`FUN_6f097310`（12 dword 清零）、`FUN_6f097f10`（`operator=` 拷 `+0x04..+0x30` 保持 `+0x00` vt 不变）。
   - `slot46`（157 类恰 4 种：基体 `0x6f0a20f0` 154 张、`CLayer` `0x6f09b950` 恒返 0、`CModelCinematic`/`CPortraitButton` thunk）与 `slot48`（157 类恰 2 种：空桩 `0x6f09b940` 156 张、`CScrollFrame` `0x6f0a3d00` 唯一实装读 `[+0x168/+0x16c]` 返 1）。
4. **C-EV2-5（`game_input/mouse_event.rs`）**：
   - `0x6fb66308` 52 B 静态 `CMouseEvent` 镜像域 13 字段＋atexit `0x6f943b00` 复位 `vt=0x6f95214c`；仅 `ca` 移动臂（`FUN_6f09bc10`）写 `+0x04..+0x30` 12 dword（`c8/c9/cb/cc/cd` 零写），`FUN_6f09be30` 帧尾传 `&0x6fb66308` 驱动 `FUN_6f0996e0`；OS→UI 缩放核 `FUN_6f78a2d0` 固定乘 `(0.8f, 0.6f)`（`0x3f4ccccd` / `0x3f19999a`）。
5. **C-EV2-1（`game_input/layout_anchors.rs` 边界登记，零 `render/` 改动）**：
   - 仅作输入域/世界渲染域划界注记与 `CSelectable`/`CItem`/`CDestructable`/`CUnit` 主 vtable 身份锚（`CWorldFrameWar3::slot11 → FUN_6f368e90 → slot104` 归世界渲染/选圈窗）。
6. **验收测试（`crates/war3/tests/battle_input_fhdrv_e0313.rs`）**：
   - 机械解析 `e0313j-fhdrv-ev2-static.txt`（LF 归一 sha256 钉定），逐项断言 C-EV2-1..C-EV2-5 常量、状态机行为、位型（`0.5f`/`0.8f`/`0.6f`）与 95/95 计数行。

## 未决项（沿留，不阻本窗消费）

1. `CSelectMode`/`CTargetMode`/`CBuildMode` 六枚 `0x1a0066`/`0x1a0067` 消费体（`0x6f3775c0`/`0x6f375a60`/`0x6f3a5e40`/`0x6f3a1620`/`0x6f3c3210`/`0x6f3c2e80`）内部高亮/提示行为逐句未逐（归后续模式消费前置取证）。
2. `FUN_6f368e90` 待刷数组另三路与 `CUnit::slot104` 尾段 `FUN_6f336c30`→`FUN_6f76f4e0` 归世界渲染/选圈窗（本窗严禁碰 `render/`）。
3. `CMouseEvent` `+0x10/+0x1c/+0x20/+0x2c/+0x30` 五枚透传字段上游 Win32 WndProc 填充语义归窗口输入窗。

## 实现范围与验证结果

- **轮号**：对局台账 **R196**（基点 `3f9e7d0a` 末节 `R195`）。
- **实现文件**：
  - `crates/war3/src/game_input/world_pick.rs`（新增，C-EV2-2）
  - `crates/war3/src/game_input/mouse_event.rs`（新增，C-EV2-4/C-EV2-5）
  - `crates/war3/src/game_input/modes.rs`（增补 C-EV2-3＋勘正旧标签注释）
  - `crates/war3/src/game_input/layout_anchors.rs`（增补 C-EV2-1 `world_render_boundary` 边界登记，零 `render/` 改动）
  - `crates/war3/src/game_input/handler_stack.rs`（仅勘正 3 处旧标签注释）
  - `crates/war3/src/game_input.rs`（注册并导出 `world_pick` / `mouse_event` / `modes` 新符号）
  - `crates/war3/tests/battle_input_fhdrv_e0313.rs`（新增验收测试，机械解析 `e0313j-fhdrv-ev2-static.txt` 95/95＋LF sha256 钉）
  - `docs/evidence/e0313.md`（追加「消费注记十一」）
- **定向验证实际输出**（独立缓存 `CARGO_TARGET_DIR=.local/inputw5-20261208/target`，`CARGO_NET_OFFLINE=true`）：
  - `rustfmt --edition 2021 --check`（本窗 7 份 Rust 文件）：PASS
  - `cargo check -p war3 --lib`：PASS（零错误）
  - `cargo test -p war3 --lib game_input::`：**74 passed; 0 failed**
  - `battle_input_fhdrv_e0313`：**4 passed; 0 failed**
  - `battle_input_e0335b`：**9 passed; 0 failed**
  - `battle_input_e0335c`：**10 passed; 0 failed**
  - `game_input_e0094_e0213`：**23 passed; 0 failed**
  - `input_mouse_click_e0174_e0244`：**2 passed; 0 failed**
  - `battle_input_e0335`：**15 passed; 1 failed**（`s9_slot10_window_bytes_and_return_order` 挂因＝HEAD 既有 `e0313g-fhdrv-ev2-static.txt` CRLF 哈希钉，非本窗改动）
  - `world_entry_fxhost_e0231_e0313`：**17 passed; 1 failed**（`walk_container_evidence_anchors_parse_from_library` 挂因＝HEAD 既有 EV6 摘要 CRLF 哈希钉，非本窗改动）
  - `evidence_index_format`（对本窗 `EVIDENCE.md.blob` 实跑）：**5 passed; 0 failed**（EXIT=0）
  - **全量未跑（多窗口令 2026-12-05）**。

