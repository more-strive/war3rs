# C2-W 纯消费写码窗任务记录：E-0323 镜头 Camera 37 ＋ 战争迷雾/可见性 Fog/Visibility 24 ＝ 61 native 全量入桥

- **窗口身份**：C2-W 纯消费写码窗（对局线，接力 U2-W `eb58b5f6`）
- **日期**：2026-12-03
- **开工基线**：`HEAD = origin/main = ed025d1b`
- **台账轮号**：**R66**（续 `.zcode/plans/battle-parity-ledger.md` 末节 R65）
- **目标二进制**：`testdata/WarcraftIIIFrozenThrone/Game.dll`（sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，size 13,187,048，ImageBase `0x6f000000`）；`War3.exe`（sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`）
- **消费证据 ID**：**E-0323**（主契约 C1–C5、勘正 K-1..K-3、未决①..④），引用既有证据 E-0211 / E-0213 / E-0254 / E-0259 / E-0292 / E-0319
- **纯消费与避让纪律**：零 REA job、零零桥新取证、零 War3.exe 启动/attach、零视觉模型/截图观感；不碰 `menuflow/`、`glue/`、`fdf/`、`prefs/`、`render/`、`harness/`、`menu-parity-ledger.md`、`worldrender-parity-ledger.md`、工作区残改 `docs/evidence/e0213.md` 以及 `e0235/e0300/e0326/e0329/e0257/e0258.md`。
- **摘要与探针 SHA-256 依赖**（LF 规范化实测）：
  - `evidence/summaries/e0323-camera-fog-static.txt`：`2e7feffdfadafcd2970f173c3972cbc6ffd9704b83e672637db29c5601aa7b86`（152 行，PASS=35 FAIL=0；`CAM_37_VA_SHA1=c6c8520ca8916598043b6cec6952d87c850dbe6f`、`FOG_24_VA_SHA1=75146f99223062e7f02167a31308efef9a0364e8`、`ALL_61_VA_SHA1=d9f552fdfa044208a3824848d5a999057fc1516b`）
  - `evidence/summaries/e0323-camera-fog-emu.txt`：`7fbf1c10d4435d530299f6247a18957f3459ddd88e028e1c4e744dc7327457df`（83 行，PASS=72 FAIL=0）
  - `evidence/parsers/probe_e0323_camera_fog_static.py`：`50994c9d8c8433ab266376e34e498bf5f5dbf73212cf659dd5f2c94b96f0cd7a`
  - `evidence/parsers/probe_e0323_camera_fog_emu.py`：`629b87c29381a488e471a1dfd2ba7c0e53a46002daa967e3abe62da5824bf813`
- **基线审计目标**：
  - 「镜头」族：46 | 9 | 37 → **46 | 46 | 0**（清零）
  - 「战争迷雾/可见性」族：29 | 5 | 24 → **29 | 29 | 0**（清零）
  - 全表：736/1291 → **797/1291**（`common.j` 736 → **797/1160**）

---

## 一、证据契约与验收输入／预期（写码前先钉）

### C1：61 名权威分派表与统一句柄门
- **契约**：按 `e0323-camera-fog-static.txt` 建立 `CAMERA_FOG_NATIVES: [CameraFogNativeSpec; 61]`（37 镜头 + 24 迷雾），精确钉死 `CAM_37_VA_SHA1` / `FOG_24_VA_SHA1` / `ALL_61_VA_SHA1`，逐名核对 `NATIVE_TABLE` 的 `fn_va` 与 `sig`。
- 句柄门：`CCameraSetup`（`+cst`，句柄基 `CAMERA_SETUP_HANDLE_BASE = 0x2F30_0000`）、`CFogModifier`（`+fgm`，句柄基 `FOG_MODIFIER_HANDLE_BASE = 0x2F31_0000`）；null/未知句柄全入口静默/返 `0.0f` / `0` / `false`。

### C2：`CCameraWar3` 状态机（A1–A4、A6）
- **契约**：
  - 10 字段（0..9）钳位表：`0 TARGET_DISTANCE [100,10000]`、`1 FARZ [100,10000]`、`2 ANGLE_OF_ATTACK [-inf,+inf] (rad)`、`3 FIELD_OF_VIEW [20°,120°] (rad)`、`4 ROLL [-inf,+inf] (rad)`、`5 ROTATION [-inf,+inf] (rad)`、`6 ZOFFSET [-4096,4096]`、`7 NEARZ [0,100]`、`8 LISTENER_DIST [100,10000]`、`9 LISTENER_AOA [0,π/2] (rad)`。
  - **度数入/弧度出不对称**：`SetCameraField` / `AdjustCameraField` 对角字段 2/3/4/5/9 乘 `π/180` 写入；`GetCameraField` 经 `wrap_angle_0_2pi`（`FUN_6f045760`）直接返 `[0, 2π)` 弧度；`field > 9` 返 `0.0f`。
  - 保留 `wrap_angle_6f3426a0_quirk`（`x < -2π` 回卷、`x >= +2π` 直返原值，K-3）及 `shortest_arc_diff`（`FUN_6f11fe70` `[-π, π]`）。
  - **立即/插值门**：`|dur| < 0.001f` 立即写入并取消该槽补间；`|dur| >= 0.001f`（含 `dur < 0`，如 `-1.0`）走插值分支，记录 `(field, dur, rate)`（角字段经最短弧差 `/ dur`）。
  - **噪声**：`CameraSetSourceNoise{,Ex}` 阈值 `2.3841858e-7`，`CameraSetTargetNoise{,Ex}` 阈值 `2.0e-7`；开启写缩放系数 `mag×(-1, +0.25, -0.25, +1)`、`vel×(0.8, 1.0, 0.01, 0.01)`，Ex 置 `vert_only`。
  - `CameraSetSmoothingFactor` 钳 `[0.0, 10.0]`；`StopCamera` 取消 pan + 全部 10 槽补间（0..9）；`ResetToGameCamera(dur)` 清锁定/噪声/电影镜头/zoom/preset 并按 6 档表恢复 0 档初值；`SetCameraTargetController` / `SetCameraOrientController` 传 null 单位静默早退不清除旧锁（A6.4 vs `clear_controller` A6.5）；`SetCinematicCamera` 记模型名切 mode=1；`SetCameraRotateMode` 记中心/速度切 mode=2；`GetCameraEye/TargetPosition{X,Y,Z,Loc}` 支持 slot 7/8 注入并可在 headless 面由球坐标导出。
- **验收**：完整对拍 A1.1–A1.4、A2.1–A2.6、A3.1–A3.6、A4.1–A4.10、A6.1–A6.5。

### C3：`CCameraSetup` 对象与 Apply 族（A5）
- **契约**：
  - 默认 8 字段（原始度数）：`[1650, 5000, 304, 70, 0, 90, 0, 100]`（field `0..=7`），目标坐标 `(0, 0, 0)`，9 时长槽初值 `0.0`。
  - `CameraSetupSetField` / `GetField` 存取原始度数与对应时长槽；`CameraSetupSetDestPosition` 写 `(x, y)` 与 `dest_dur`（`+0x130`）。
  - **`CameraSetupApply` 原版怪癖（K-3 / A5.4）**：`force_duration == false` 时，应用 field 4（ROLL）时读取 field 3（FOV）时长槽 `+0xe0` 而非 `+0x110`；`CameraSetupApplyForceDuration*` 强制全部 8 字段用 `forceDuration`；`CameraSetupApplyWithZ(z)` 调 `pan_timed(dest_x, dest_y, dest_dur, z)`；null 句柄静默/返 `0.0f`。
- **验收**：完整对拍 A5.1–A5.10。

### C4：`CFogOfWarMap` 格网与写核（B1–B4、B5.4–B5.7）
- **契约**：
  - 默认 64×64（`origin=(-4096,-4096)`、`inv_cell=1/128`），可按地图重配；`world_to_cell`（`FUN_6f1ce680`）纯向零截断并钳位 `[0, W-1]` / `[0, H-1]`。
  - 矩形写核（`FUN_6f1f5180`）：四向钳至 `[0, W-1]` / `[0, H-1]`，左闭右开 `[x0, x1) × [y0, y1)`，三态 `MASKED(1)` / `FOGGED(2)` / `VISIBLE(4)`，16 玩家位隔离。
  - 圆域写核（`FUN_6f1f4dd0`）：`R = trunc(radius * inv_cell_x)`：`R==0` 0 格；`R==1` 半开 2×2＝4 格；`R==2` 2×2 + 4 臂＝8 格；`R>=3` 标准 Bresenham 1/8 圆弧生成 `2R+1` 行跨度表，遍历 `2R` 行 `[max(0, cy-R), min(cy+R, H))` 写闭区间 `[max(0, cx+dx0), min(W-1, cx+dx1)]`。
  - `FogEnable(flag)`：`flag==false` 清零可见表 `+0x30` 并置 `+0x14=0`；`FogMaskEnable(flag)`：`+0x10=flag` 且 `clear=0` 保留黑掩表 `+0x2c`；两入口同时回写 `TickExecCore.map_host` 以与既有 `IsFogEnabled`/`IsFogMaskEnabled` 保持单一真相。
  - 三态判定 `FUN_6f1c3010` 4×3 真值表 `[4,4,4 | 4,4,1 | 4,2,2 | 4,2,1]` 与中立槽 12..15 `0xf000` 恒可见哨兵；`FUN_6f2321d0` 共享视野掩码查询。
  - 场景雾与杂项：`SetTerrainFog`/`SetUnitFog` 1B `ret` 空桩 no-op；`SetTerrainFogEx` 打包 ARGB `0xFF000000 | (trunc(R*255)&0xff)<<16 | G<<8 | B` 写 5 槽 `[1, 3, 4, 2, 0]`；`ResetTerrainFog` 恢复默认槽；`EnableWorldFogBoundary` 写布尔开关；`Get/SetCustomCampaignButtonVisible` 读写战役按钮表（无上下文返 false/no-op）。
- **验收**：完整对拍 B1.1–B1.5、B2.1–B2.6、B3.1–B3.6、B4.1–B4.6、B5.4–B5.7。

### C5：`CFogModifier` 生命周期与 E-0319 对接（B5.1–B5.3）
- **契约**：
  - `+0x20` 位域：`bits 0..2 = FogState(1/2/4)`、`0x08 = SHAPE_RECT`、`0x10 = SHAPE_RADIUS`、`0x20 = SHAPE_RADIUS_LOC`、`0x40 = ACTIVE`、`0x80 = USE_SHARED_VISION`、`0x100 = AFTER_UNITS`；`+0x24 = 1 << slot`。
  - 创建时 `ACTIVE=0` 但立即 apply 一次到 `CFogOfWarMap`（记录 apply 日志）；`FogModifierStart`/`Stop` 仅置/清 `0x40`；`DestroyFogModifier` 置 `destroy_requested=true`（E-0292 延迟销毁）；帧重建分 `!after_units` 与 `after_units` 两轮；
  - 对接 `cache_hashtable_natives.rs::CoreLiveness`：使 `+fgm`（`tag=1`）和 `+cst` 句柄支持 E-0319 `Save/LoadFogModifierHandle` / `Save/LoadCameraSetupHandle` 存活门（`Save/LoadFogStateHandle` 沿用已有 `tag=6` 值型句柄）。
- **验收**：完整对拍 B5.1–B5.3 及 E-0319 `Save/LoadFogModifierHandle` + `Save/LoadFogStateHandle` 互通测试。

---

## 二、未决项与消费裁决（沿用 E-0323 未决①..④，不猜测）
- ① 负时长补间运行期每帧终止规则未展开：保留补间构造与 `(field, dur, rate)` 记录，不做猜测式帧步进；
- ② `SetCinematicCamera` `.mdx` 相机轨迹采样归渲染线，本窗记录模型名并切 mode=1；
- ③ `Get/SetCustomCampaignButtonVisible` 战役存档键格式归战役存储层，本窗用显式按钮表承接（无上下文返 false/no-op）；
- ④ `CCameraWar3::Tick` 噪声与旋转模式积分留渲染/视口验收面。

---

## 三、实现范围
- `crates/war3/src/world_runtime/camera_fog/{mod,camera,camera_setup,fog_map,fog_modifier}.rs`
- `crates/war3/src/script_runtime/camera_fog_natives.rs`
- 最小接线：`world_runtime.rs`、`script_runtime.rs`、`tick_exec.rs`、`cache_hashtable_natives.rs`（`CoreLiveness` 补 2 行识别 `+cst`/`+fgm`）
- 验收与审计：`crates/war3/tests/battle_camera_fog_e0323.rs`、`crates/war3/tests/native_coverage_audit_e0211.rs`
- 文档同步：`docs/evidence/e0323.md`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/matrix.md` §3.3、`.zcode/plans/battle-parity-ledger.md`（R66）

---

## 四、验证结果（2026-12-03 实跑，聚焦验证口径，全量未跑）

- **单文件行数与格式化**：
  - `world_runtime/camera_fog/{mod,camera,camera_setup,fog_map,fog_modifier}.rs`：`247 / 454 / 141 / 428 / 193` 行（全部 ≤ 1000 行）
  - `script_runtime/camera_fog_natives.rs`：`610` 行
  - `rustfmt --edition 2021 --check`：触及文件全部 EXIT=0（零 diff）
- **聚焦测试（6 套件，合计 53 passed / 0 failed）**：
  - `cargo test -p war3 --test battle_camera_fog_e0323`：**6 passed / 0 failed**（4 份证据 LF SHA-256、35/35 与 72/72 摘要钉值、61 名 VA SHA-1 与 `NATIVE_TABLE` 三方互证、全部 72 条真字节向量 A1.1–A6.5 & B1.1–B5.7、E-0319 `FogState`/`FogModifier` 对接、61 名桥全覆）
  - `cargo test -p war3 --test native_coverage_audit_e0211`：**10 passed / 0 failed**（新增 `camera_fog_e0323_families_armed_46_and_29` 锁：`镜头` **46/46**、`战争迷雾/可见性` **29/29** 全清零；`NATIVE_TABLE` **797/1291**、`common.j` **797/1160**，`ArmedOk=728, ArmedReject=69, TableUnsupported=363/494, NotInTable=0, Panic=0`）
  - `cargo test -p war3 --test jass_tick_exec_e0211_e0231`：**18 passed / 0 failed**
  - `cargo test -p war3 --test battle_unit_attrs_e0318`：**6 passed / 0 failed**
  - `cargo test -p war3 --test battle_cache_hashtable_e0319`：**8 passed / 0 failed**
  - `cargo test -p war3 --test evidence_index_format`：**5 passed / 0 failed**
- **工作区编译检查**：`cargo check --workspace --all-targets`：**EXIT=0**（本窗新增 `camera_fog` 与 `camera_fog_natives` 模块零 warning）。

