# OPENING-CAM-W 任务记录（battle 台账 R420·SetCameraBounds 折叠消费落码窗）

- 身份：war3rs 对局线写码窗（纯消费零 REA job；GLM-5.3-Flash）。
- 目标：闭合 E-0323 增补 OPENING-A 逐阶段验收向量「SetCameraBounds」行的边界
  施加层（事实 C：脚本执行不缺、消费缺——`presentation.camera_bounds` 无读取
  方、`boundary=None`），并升级 GetCameraBound* 折叠域读（W-⑤ 运行期半面）。
  开局镜头目标行（事实 A.5）已由 8ddfbf57（用户手开窗）先行消费，本窗零触碰；
  其任务档明列未决「相机边界和首帧投影」——本窗只补相机边界，首帧投影归呈现
  面另窗。
- 开工对账：主目录工作树（无 worktree）。fetch 后 HEAD 37b0cc48；开工实读
  battle 台账末节 R418 顺延初取 R419；落库前重 fetch 发现 BATTLE-R419-EV
  （b6ebc27d）先落库保号＝按「先落库保号、后到让号」改取 R420（与 R419 沿留
  移交「R420 起」实顺）；重钉基线 1ddd4420（AUDIO-R1BIND2-EV 同班先落，与本窗
  零交集）。`War3.exe` `487622df…5e0f2`／`Game.dll` `e04d1716…0c3a` 与 EVIDENCE
  基准同。查库先行命中即引：E-0323 增补 OPENING-A（事实 A/C＋逐阶段验收向量）、
  E-0213（FUN_6f345420 体级伪码）、E-0211v（FUN_6f347ae0/FUN_6f347b80 变换链
  定谳＋SetCameraBounds 无 CGameUI 零门）、E-0211x（GetCameraBound* 折叠域四
  字段布局钉定＝+0x4cc/+0x4d0/+0x4d4/+0x4d8）。零 REA job、零 War3.exe 启动/
  attach、零视觉判读。
- 证据 ID / 依赖：消费 E-0323 增补 OPENING-A＋E-0213＋E-0211v/x（全部在档，
  零新取证）；复用 noise::axis_angle_z_matrix（CAM-EV ⑾ R5/R6 位级锁单一源）。
- 实现范围（三件面，全部纯消费既有定谳）：
  1. `crates/war3/src/world_runtime/camera_fog/camera.rs` 新方法
     `apply_bounds_corners`＝FUN_6f345420 折叠核（首角初始化＋do-while 逐角
     min/max 同形）×FUN_6f347ae0（SetCameraBounds 路 param_4==1→偏移 (0,0)）
     ×FUN_6f347b80 运行期角度矩阵（FUN_6f1a93f0(π/2−wrap(rotation),1) 列主序）
     →写 +0x4cc=min_y/+0x4d0=min_x/+0x4d4=max_y/+0x4d8=max_x 四界。缺省
     rotation=90°→恒等变换（DotA main 唯一处 SetCameraBounds 折叠为原值四界）。
  2. `crates/war3/src/script_runtime/tick_exec/native/presentation.rs`
     SetCameraBounds 臂＝记录面保持＋施加（无 CGameUI 零门＝E-0211v）。
  3. `crates/war3/src/script_runtime/tick_exec/state.rs` `camera_fold`＝显式
     输入 camera_bound_folds 优先→边界折叠四值→0.0 缺省（W-⑤ 维持）。
- 验证结果（实际输出，全量未跑〔多窗口令〕）：
  - 新套件 `battle_opening_camera_e0323` 4/4：恒等折叠钉值／零旋转换轴容差面
    （f32 FRAC_PI_2 δ=4.37e-8 微差注记；锁换轴语义非三角位级）／native 臂＋
    GetCameraBound* 折叠读／DotA 真图端到端（语料门）：config 完成码 1→目标
    (-6990,6840,0)→main 完成码 1→折叠四界→目标不被 main 扰动→界内钳制零
    扰动→记录面保持。
  - 同域回归十套件 82/82：battle_camera_fog_e0323 6／camera_noise_e0323 6／
    camera_tween_step_e0323 5／camera_tick_e0323 10／camera_record_eye_e0323 5／
    camera_state_e0213 15／camstate_e0213 16／game_camera_render_e0323 3／
    world_entry_script_e0231 10／evidence_index_format 6。
  - `cargo check -p war3 --lib` EXIT=0 零警告；触及件 rustfmt CLEAN。
  - **既有红（非本窗面未代修）**＝game_client_dota_entry_e0211 1 红：
    `scripts\war3map.j` 字节钉 3,169,637 为 OPENING-A 样本（容器 f7bbaad8…）
    独有钉值；本机语料＝登记双身份之第二身份 326d7ea8…（8,218,959B，嵌套脚本
    3,026,043B）→双身份语料门×无条件字节钉在第二身份必红。勘误候选归 E-0211
    入口域窗裁定；本窗真图端到端在第二身份语料上行为级全绿（两身份 config
    起点与 SetCameraBounds 八参行为一致互证）。
- 未决项／沿留移交（R421 起）：①变换块 +0x528..+0x568/逆角 +0x4dc.. 建模
  （非恒等旋转下的边界钳制轴·按需）②SetCameraPosition 消费层（FUN_6f346440
  体未逐·CO2/PO2 运行期触达未决＝OPENING-A 原样）③首帧投影/普通入口启动
  条件＝8ddfbf57 任务档原样④OPENING-A ㊀–㊅ 沿留原样⑤R419 沿留移交原样
  接转。
- 工作件：`.local/battle-opening-cam-w/`（BLOBFILE 构造脚本与 blob 件）不入仓。
