# C1-EV 窗任务记录：镜头 `Camera` 37 缺口 ＋ 战争迷雾/可见性 `Fog/Visibility` 24 缺口 ＝ 61 native 全链静态＋`uc_emu32` 真字节（E-0323）

- **日期**：2026-12-02
- **窗口角色**：C1-EV 窗（对局线纯取证窗；零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach；全程零桥 Capstone ＋ `uc_emu32.py` 真字节执行台）
- **开工基线**：`git fetch` 后 `HEAD == origin/main == 38037ae0a16e982e11881ec09d9685e3aacc14ab`（E-0313 消费刀，battle 台账 R58；任务书基线 `38037ae0` 满足）。开工 `git status` 未跟踪文件 `.zcode/plans/campaign-scroll-ev-20261202.md`（及其后出现的 `evidence/parsers/probe_e0322_campaign_scroll_emu.py`）属并开菜单线 S6 窗（E-0322），零交集不触碰。
- **目标二进制哈希核对**（开工 sha256sum 实测）：
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（一致）
  - `testdata/WarcraftIIIFrozenThrone/War3.exe`：`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（一致）
- **新登证据 ID**：**E-0323**（动态顺延领号）。开工核对：`docs/EVIDENCE.md` 末号 E-0321（319 条）；E-0322 已被菜单线 S6 窗在任务记录 `.zcode/plans/campaign-scroll-ev-20261202.md` 认领在途（索引行未落，按在途占号避让）；全库严格 grep `E-0323|e0323[-_]|probe_e0323` 零占用。若收刀前撞号，按「先提交保号、后到让号」处理并在本记录留让号注记。
- **台账轮号**：`battle-parity-ledger.md` 开工末节 R58（E-0313 消费刀）；本窗拟落 **R59**，提交前 `git fetch` 对账顺延。
- **REA 桥**：本窗零 job（任务书明令），不查桥、不投 job、不触队列、不切分析目标。

## 查库先行（先查库后取证；引用既有 E-ID 与在库 raw，不重证）

- **E-0211**（面1 native 注册表）：61 名入口 VA 与 JASS 签名的唯一来源＝`crates/war3/src/jass/native_table.rs`（1291 唯一名）；权威分类口径＝`crates/war3/tests/native_coverage_audit_e0211.rs::family()`。增补 V/X 已闭：`GetCameraMargin`＝偏好×128.0、`SetCameraBounds` 折叠域 `+0x4cc..+0x4d8`、`ConvertCameraField` 恒等族——**这 4 名＋`GetCameraBoundMin/Max{X,Y}`＋`SetCameraPosition`/`SetCameraQuickPosition`＝镜头族已落码 9 名，不在本窗 37 缺口内**（任务书 Q2 列了后两名，属已落码面，本窗只做交叉指纹不重证）。
- **E-0213**（镜头与游戏状态）：面① 16 名 Camera native→实现指针表（含写码刀勘正后的 Apply 族四行与 Noise 两名）；面② 管理器＝`CGameUI+0x254`（`FUN_6f34da20`）、pan `FUN_6f344420/6f344750`、reset `FUN_6f344ca0`、bounds `FUN_6f345420`、position `FUN_6f346440`、quickpos `FUN_6f346210`、`SetCameraField` 核 `FUN_6f345760`（域 id 0..9）、target/orient `FUN_6f345e70`、rotate `FUN_6f345c80`、默认表 `FUN_6f341350`、`CameraSetup` 应用核 `FUN_6f209f40`；面③ 平移 tick 门链。**在库 raw：`evidence/raw/out-20261112*-e0213{d,e,i,j}-*.json`＋摘要 `evidence/summaries/e0213-camera.txt`**——本窗体级转录优先复读在库 raw，不投 job。
- **E-0254**（相机视图/投影矩阵）：`FUN_6f666d50` 目标点缓存域（`+0xa0` 旗标/`+0xa1..+0xa4` xy zw 缓存/`+0xa5..+0xad` 状态块）、域 id 语义逐域定谳（浮点域 {0,1,6,7,8}、角度域 {2,3,4,5,9}、field 1＝FARZ、FOV＝field 3＝70°）、旋转当前值读点。本窗字段偏移表与之对齐。
- **E-0259**（战争迷雾全域）：`CFogOfWarMap` 布局、三态判据 `FUN_6f1c3010`、三查询核 `FUN_6f1e7980/8ec0/7e70`、写核四族、开关门 `FUN_6f231d00/6f231d90`、native handler 全表（事实⑥）、`CFogModifier` 创建链骨架（`FUN_6f1dc1a0`→vt `+0x60/64/68`→`FUN_6f1c3200`→`FUN_6f2651d0`）、Start/Stop `+0x20 |= 0x40`。消费刀 `crates/war3/src/world_runtime/fog.rs` 已落码核心面并登记**未决**：r≥3 圆域 span 表、世界→格缩放域 `FUN_6f1ce680`、`CFogModifier` 布局/句柄分配——正是本窗 Q3 的增量面。
- **E-0319**（存档句柄序列化）：`SaveFogStateHandle`/`SaveFogModifierHandle` 走共享核心 `0x6f1f3a90`，**FogState tag＝6**（本窗 Q3「句柄分配与 E-0319 tag=6 互证」的在库锚）。
- **crates 现有实现**：`camstate.rs`（静态契约：18 名表/域 id/复位集/默认档常量/管理器方法族 VA/平移门链/目标点缓存模型）、`world_runtime/fog.rs`（格坐标域核心）。本窗零触碰，只作对齐参照。

## 名表边界（机械口径与任务书列举的出入，如实登记）

`family()` 先中先得规则下的机械事实（审计测试 `NATIVE_AUDIT_NAMES=1` 实跑，`native_coverage_audit_e0211` 7/7 绿、热构建零重编）：

- **镜头族 46｜9｜37**：37 名＝`AdjustCameraField`、`CameraSetSmoothingFactor`、`CameraSetSourceNoise{,Ex}`、`CameraSetTargetNoise{,Ex}`、`CameraSetupApply`、`CameraSetupApplyForceDuration`、`CameraSetupApplyForceDurationWithZ`、`CameraSetupApplyWithZ`、`CameraSetupGetDestPosition{Loc,X,Y}`、`CameraSetupGetField`、`CameraSetupSetDestPosition`、`CameraSetupSetField`、`CreateCameraSetup`、`GetCameraEyePosition{Loc,X,Y,Z}`、`GetCameraField`、`GetCameraTargetPosition{Loc,X,Y,Z}`、`PanCameraTo`、`PanCameraToTimed`、`PanCameraToTimedWithZ`、`PanCameraToWithZ`、`ResetToGameCamera`、`SetCameraField`、`SetCameraOrientController`、`SetCameraRotateMode`、`SetCameraTargetController`、`SetCinematicCamera`、`StopCamera`。已落码 9 名＝`ConvertCameraField`、`GetCameraBoundMax{X,Y}`、`GetCameraBoundMin{X,Y}`、`GetCameraMargin`、`SetCameraBounds`、`SetCameraPosition`、`SetCameraQuickPosition`。
- **`SetCinematicScene`/`SetCineFilter*`/`DisplayCineFilter`/`EndCinematicScene` 不在镜头族**（名中无 "Camera"，`family()` 落「其他」）——不计入 37/61；本窗按「域邻接面」另列入口指纹与归属，供后续窗领。
- **迷雾族 29｜5｜24**：24 名＝`CreateFogModifier{Radius,RadiusLoc,Rect}`、`DestroyFogModifier`、`EnableWorldFogBoundary`、`FogEnable`、`FogMaskEnable`、`FogModifierStart`、`FogModifierStop`、`GetCustomCampaignButtonVisible`、`IsFoggedToPlayer`、`IsLocationFoggedToPlayer`、`IsLocationVisibleToPlayer`、`IsUnitFogged`、`IsUnitVisible`、`IsVisibleToPlayer`、`ResetTerrainFog`、`SetCustomCampaignButtonVisible`、`SetFogState{Radius,RadiusLoc,Rect}`、`SetTerrainFog`、`SetTerrainFogEx`、`SetUnitFog`。已落码 5 名＝`ConvertFogState`、`ConvertMapVisibility`、`IsFogEnabled`、`IsFogMaskEnabled`、`SetTextTagVisibility`。
  - 机械分类混入：`Get/SetCustomCampaignButtonVisible`（战役按钮，仅因含 "Visib"）、场景雾四名（`SetTerrainFog{,Ex}`/`ResetTerrainFog`/`EnableWorldFogBoundary`，非战争迷雾）——本窗按机械口径一并归档取证，但在证据档标明域归属（勘正候选）。
- **任务书列的 `IsLocationMaskedToPlayer`（`0x6f1e7da0`）/`IsMaskedToPlayer`（`0x6f1e7ef0`）均在注册表 1291 名与 `common.j` 内**（因名中不含 `"Fog"`/`"Visib"`，按 `family()` 归「玩家」族；`IsUnitMasked` `0x6f1e8b00` 归「单位」族），不计入迷雾 24/61；本窗已在静态摘要单列域邻接表并在真字节探针 B4.2–B4.4 对其完整对拍。

## 目标与四问

1. **Q1 机械名表对齐**：61 名有序名表＋入口 VA sha1 钉死（无重无漏，与生效 `common.j` 对齐）。
2. **Q2 镜头状态机与 `CameraSetup`（37 名）**：`CCamera`/`CCameraSetup` 字段偏移表；native 入口壳实参门、`SetCameraField` 度⇄弧度、插值 `duration<=0` 立即切换、本地玩家过滤、null 句柄门。
3. **Q3 战争迷雾与可见性修饰器（24 名）**：承 E-0259，闭开关四名、`CFogModifier` 布局/玩家掩码/状态枚举/`useSharedVision`/`afterUnits` 标志/句柄分配（与 E-0319 tag＝6 互证）、`SetFogState*` 三体、位置/单位可见性查询。
4. **Q4 首批可落码契约 C1–C5**：headless 可落码数据面 vs 渲染/滤镜提交边界，未决项与勘正候选。

## 资源/REA 依赖

- 目标二进制：上述 `Game.dll`（盘面只读；capstone 线性反汇编＋unicorn 映射执行，零进程）。
- 资源：四档 MPQ 覆盖序下的 `Scripts\common.j`（E-0130 生效档 `War3Patch.mpq`，166690B）——native 声明对齐。
- REA：**零 job**。在库 raw 只读复用（E-0213 d/e/i/j、E-0259 a..q）。

## 实现范围

- 新增：`evidence/parsers/probe_e0323_camera_fog_static.py`、`evidence/parsers/probe_e0323_camera_fog_emu.py`、`evidence/summaries/e0323-camera-fog-{static,emu}.txt`、`docs/evidence/e0323.md`、本任务记录。
- 同步（仅本窗增量）：`docs/EVIDENCE.md`（索引行＋认领注记）、`docs/TRACKS.md`（TR-BATTLE 范围行/取证行/台账末节索引）、`docs/matrix.md` §3.3、`.zcode/plans/battle-parity-ledger.md`（R59）、`docs/evidence/e0213.md`/`e0259.md` 承接注记。
- **零触碰**：`crates/` 全部、菜单线与 `worldrender-parity-ledger.md`、并开窗文件。

## 未决项

- ① 负时长补间（`|dur|>=0.001 && dur<0`）进入 `FUN_6f341600` 构造后的时间轴 tick 终止语义未跑帧更新链；
- ② `SetCinematicCamera` 加载 `.mdx` 相机模型后 `FUN_6f346730` 逐帧采样驱动留渲染/资产线；
- ③ `Get/SetCustomCampaignButtonVisible` 经 `FUN_6f22f780` 格式化键名与战役存档落盘细节（邻接 E-0322）未展开；
- ④ `CCameraWar3::Tick` 噪声发生器 `FUN_6f880720` 与旋转模式 `+0x4ac` 逐帧积分留渲染验收面。

## 验证结果

- `python -I evidence/parsers/probe_e0323_camera_fog_static.py --write && --check`：**PASS=35 FAIL=0**，双跑同 SHA-256 `2e7feffdfadafcd2970f173c3972cbc6ffd9704b83e672637db29c5601aa7b86`（14,885 B；脚本 sha256 `50994c9d…6f0cd7a`）；61/61 与 `common.j` 对齐，`CAM_37_VA_SHA1=c6c8520c…`、`FOG_24_VA_SHA1=75146f99…`、`ALL_61_VA_SHA1=d9f552fd…`。
- `python -I evidence/parsers/probe_e0323_camera_fog_emu.py --write && --check`：**PASS=72 FAIL=0**（镜头 41 组＋迷雾 30 组＋身份 1 组），双跑同 SHA-256 `7fbf1c10d4435d530299f6247a18957f3459ddd88e028e1c4e744dc7327457df`（6,761 B；脚本 sha256 `629b87c2…24bf813`）。
- `docs/EVIDENCE.md` 索引行经独立规则校验＋`cargo test --workspace --test evidence_index_format` 实跑 5/5 绿（见提交前/后实跑输出）。
- 零 `crates/` 改动、零 REA job、零 War3.exe 启动或 attach。
