# 任务记录：真实地图首帧刀——地形层+已证模型层接线（render::game_frame）

窗口：P2 渲染链窗（2026-11-16）。范围声明（用户令）：wgpu/winit 设备与呈现、
BLP 纹理、W3E 地形、MDX/MDL 模型、entity_render/terrain/HUD/present 帧序、
game_client 真实首帧渲染；优先目标=真实地图首帧从「HUD-only」推进到
「地形 + 已证模型 + HUD」。

## 目标

`game_client` 两路（窗口化/headless）的 RenderFrame 从
`terrain=None + model=Absent`（HUD-only）升级为挂接真实地形层+已证模型层：
- 地形=真实地图 w3e（Booty Bay 语料）→ 引擎读体 → 结构层 → 网格 →
  TerrainGpu 诊断管线（验证面编码，非原版地形外观）；
- 模型=显式声明已证语料档 HeroArchMage.mdx（E-0235 锚二）→ 解析 →
  网格/骨架/纹理 → Model3dRenderer（含 CPU 蒙皮动画面）；
- HUD=既有 HudRuntime 链不变。

## 证据 ID（全部既有，零新 REA job）

- E-0212 刀15：w3e 引擎读体（`mapload::parse_w3e_terrain`；BootyBay 锚
  v11/'L'/193×97，tests/game_session_e0212 同源）。
- E-0235：MDLX 解析核刀1..12 + 刀2/3（ModelMesh/纹理槽/灰回退）+
  刀10·⑤班（anima Skeleton/CPU 蒙皮）+ 语料锚二 HeroArchMage.mdx
  （182613B，sha256 693d6a43…，tests/model_mdlx_e0235 在案）。
- E-0216 事实①④ + E-0135/ADR-0002 §3：组合序与 WARP 离屏确定性口径。
- U-ER-1（entity_render 未决①）：实体→模型路径解析源未证——本刀模型=
  显式声明已证语料档，**非真实对局实体驱动**；实体级绑定（entity_render
  +世界实体）=后续刀（world_entities/doo 窗在途面不越界）。

## 资源/REA 依赖

- testdata/WarcraftIIIFrozenThrone（war3.mpq）：
  - `(2)BootyBay.w3m`（地图容器→war3map.w3e v11 'L' 193×97）
  - `Units\Human\HeroArchMage\HeroArchMage.mdx`（182613B，
    sha256 693d6a438cbe7620227e4bf1fb4b772cb956038d72efadeb025593f2b530baea）
  - 模型 TEXS 路径族（链首中 BLP→mip0 RGBA8；缺档=软记录+1×1 白垫）
- 零新 REA job（纯消费）。

## 实现范围

1. `render/game_frame.rs` 新模块（render 门）：`TerrainFace`（地图容器→
   五阶段装配，结构化错误面）+ `ModelFace`（读取闭包注入→解析/网格/
   骨架/纹理/相机，纹理软失败面）+ `SceneGpu`（TerrainGpu+
   Model3dRenderer 格式绑定就绪件）+ `PROVEN_MODEL_MPQ_PATH` 常量。
2. `game_client/main.rs` 接线：HUD 绑定后装配两 CPU 面（结构化
   SCENE-TERRAIN/SCENE-MODEL 行；失败=显式 FAILED 行+降级 HUD-only——
   帧契约合法缺席，非原版行为声明）；headless=SceneGpu→RenderFrame
   {terrain: Some, model: Attached, anim Some(0.0)}→PRESENTED 扩展
   terrain/model/anim 字段；窗口化=按格式惰建 SceneGpu（surface 格式
   变化重建），逐帧 Attached+显式时间戳动画。
3. `tests/render_game_frame.rs` 新套件（render 门）：真实资源锚
   （BootyBay w3e 字段/网格数+HeroArchMage 长度/SHA-256）+双建确定性+
   失败面（Read/Parse 拒）+组合离屏帧（双跑逐位稳定+层间差分 T/TM/TH/
   TMH+outcome 断言）；合成 HUD 单 quad=结构承载（红线：不宣称真实地图
   渲染完成）。
4. `tests/game_client_entry.rs`：无头正链测试扩展 SCENE-TERRAIN/
   SCENE-MODEL/PRESENTED terrain=1 model=1 断言。
5. Cargo.toml [[test]] 登记；docs/RENDER.md 收口注记；e0212/e0235 消费
   注记；TRACKS TR-RENDER 行联动。

## 未决项（不猜不实现）

- U-GF-1：地形纹理链（tileset→BLP→分层/混合）——诊断编码维持，原版
  地形外观解锁前置。
- U-GF-2：相机逐域语义（fov 弧度/模型场景摆放）——CAMS[0] 证据形+无
  相机回退承载（menu_preview 同形声明），非原版语义。
- U-GF-3：模型光照/材质混合（AlphaMode 方程）/剔除绕序——Pending。
- U-GF-4：anima 承载族（线性插值/四元数 wxyz 布局/序列选择）沿刀10·⑤班
  声明继承，本刀不新增承载。
- U-GF-5：实体级驱动（真实对局实体→模型绑定→逐实体渲染挂接）——
  U-ER-1 未决+world_entities/doo 在途窗，不越界。
- U-GF-6：窗口化真机开窗验证归 TR-HARNESS（headless 结构化行=本刀承载）。

## 验证结果

本窗补记：`cargo check -p war3 --all-targets --target-dir target-route` 通过（仅既有测试 warning）。
针对性 render/game-client 测试和 `./war3rs.ps1 test` 在链接阶段受 Windows `link.exe` LNK1104
文件占用影响失败；失败发生于生成测试 exe，未见 Rust 编译错误。完整测试需在共享链接锁释放后重跑。
