# CAM-OWNERTEAM-W 任务记录（2026-12-13，脚本单位 per-owner 队色逐实例施加窗，battle 台账 **R317**〔开工实读前沿 R316＝WSIM-W27 6e903022 本班顺延零撞号〕）

## 目标

R293/R312 沿留①：脚本单位从全局单队色（12）升级为 per-instance owner 队色施加——owner 玩家槽→`team_color_index` no-game 臂解析→逐实例网格变体（bind_with_owner 逐实例形同口径）。

## 证据 ID / 依赖（查库先行零新取证）

- e0264 增补④（执行台 §2）：FUN_6f324c90(slot)＝slot≥0x10→族计数−1；槽记录缺→槽本身；else [rec+0x264] mod 族计数；D6＝族计数 16 下「槽本身」同值。
- e0264 增补④消费链：FUN_6f31f0d0→FUN_6f339390(模型,idx,fallback)＝TeamColor[idx]→槽1/TeamGlow[idx]→槽2；关系色域四域（62f0/f4/f8/fc＝1/2/12/0 盘上真值）＝运行期面沿留。
- E-0250 事实C／E-0253 §3：owner 玩家槽（ScriptUnitFace.owner）。
- e0279（SPLAT-EV）A/B：corpus 队色谱 32 路径＋bind_with_owner 声明形（entity_render.rs）。

## 落码（world_scene.rs 一件＋新套件一件）

1. `SceneInstance.team: Option<u32>` 逐实例队色下标字段（doo=None；越建模集 owner=None）。
2. `ModelKey{path,team,tree}` 模型键三元组（原路径单键退役）——同路径不同 owner＝各自独立网格；同 owner 共网格；树纹理键入键。
3. `ensure_model` 显式 team 入参（doo 面=调用方传全局默认；脚本单位=逐实例解析面）。
4. `script_unit_team(owner)`＝team_color_index（player_index 转录）no-game 臂＋owner_team_input（entity_render 单源复用）——负槽/越谱＝`unit_team_unmodeled` 审计＋回退全局默认面（12=中性被动声明形）；谱内＝`unit_team_baked` 审计。
5. SceneAudit 增 `unit_team_baked`/`unit_team_unmodeled` 计数。
6. 新套件 `world_scene_owner_team_e0264.rs`：no-game 臂槽恒等（0..15→slot、16..23→15）＋六单位 face（owner{1,2,7×2,12,−1}）分/共/回退网格锚＋审计 5/1。

## 验证（定向；全量未跑〔多窗口令 2026-12-05〕）

- cargo check --lib EXIT=0＋--bins EXIT=0。
- world_scene_owner_team_e0264 **2/2**；render_team_color_e0279 **25/25**（同域零回归）。
- 同域四套件（e0281 2P/2F、threemaps 0P/2F、pre2_host 7P/1F、battle_unit_anim 11P/1F）＝**失败全数 TEMP 根写 code 5 环境拒**（2026-12-10 环境令；各 fixture 写 temp 根——HEAD 现存环境红非本窗触及；本窗 fixture 已走临时子目录）。
- headless DotA 生产链烟雾：SCRIPT-MAIN ok/WORLD-STARTED/GATE-CLOSED(no-open-gate) EXIT=0＝boot 路径零回归（脚本编译 1266408 words→world-start→退出）；门开单位入集呈现段＝沿留（--input-script 开门＋GPU 读回＝他机/用户配合面）
- rustfmt 触及两件 --check 幂等 CLEAN。

## 沿留移交（R317 起）

1. 关系色域链运行期面（FUN_6f31f0d0 四域 1/2/12/0——装配时点无带存续沿留；TickExecCore 有带时改穿 ColorIndexEnv 全形）。
2. per-owner 呈现 GPU 读回（离屏窗口协议＝他机/用户配合面）。
3. doo 面全局 team_input 时序声明面（生产 set_team_input(12) 在 from_prelude 后＝doo 模板装载期零队色烘焙——doo 族无队色语义，维持；若翻转须先证据）。
4. Blight 变体＋R279 清单余项原样。
