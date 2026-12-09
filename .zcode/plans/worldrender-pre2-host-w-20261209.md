# 任务记录：worldrender PRE2-HOST-W 对局模型 PRE2 实体挂载与已应用偏好（2026-12-09）

## 目标

消费 E-0326 增补二（事实⑧–⑪＋写码接口表＋验收向量），把对局（P2）世界模型的 `PRE2`
粒子从「无挂载」推进到「每稳定场景实体持有发射器状态、共享已解析模型与只读资源、按
已应用偏好档施加密度」，并在 `frame3d` 组合点产出零/非零绘制观察面。本窗为纯消费写码
窗：零新 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉/OCR/截图判读。

## 证据 ID（消费面）

- **E-0326 增补二 事实⑧**：doc 装载/更新链线性拓扑；管理器（doc+0x18）只读承载记录带
  （PRE2 计数 `+0x4c14`/记录 `+0x4c18` 步 0x210）；渲染对象自持 holder
  `+0xe4{cap,+4 count,+8 array}`；每调用新分配 ⇒ 多实体共享同 MDX 时粒子状态互不渗漏。
- **E-0326 增补二 事实⑨**：安装体 `FUN_6f13e0f0`（经 `FUN_6f13e790` `add edx,0xe4` 直跳）——
  计数失配 → `FUN_6f135340` `new_count*4` 重分配＋`min(旧,新)` 指针搬运（保留旧前缀）；
  记录数 0 → 释放＋`{+0,+4,+8}` 三清零（显式空支）；逐记录参数施加（speed `+0xa4`、
  variation `+0xc0`、gravity `+0xf8`、latitude `+0xdc` 度→弧度）。
- **E-0326 增补二 事实⑩**：帧更新走查器 db20 case5=`0x6f77dc56`＝PRE2 步进分支；dt 自
  `[ctx0+0x9c]+idx*0x8c+0x88` 带读出（写站未闭＝沿留⑥）；绘制走查带读同一 holder
  （`+0xe8` 计数/`+0xec` 数组）。
- **E-0326 增补二 事实⑪**：密度三值分立——暂存=控件 `+0x1f0`／已应用=偏好缓存
  `FUN_6f023ed0(0xb)`／全局生效 `0x6fb689ec`；OK 差异才施加；取消不施加；进对局
  `FUN_6f38e650` 7 项不含 0xb＝全局值延续、零重施加；初始化批量点相位沿留⑥。
- **E-0326 增补一 事实⑥⑦**：四档 `0→0.25f/1→0.50f/2→0.90f/其余→1.0f`；未应用=`1.0f`；
  `FUN_6f19a2c0` 拒 `[0,1]` 外；RIBB 零消费。
- **E-0326 消费注记四**：菜单侧 `BackgroundParticlesPref` 已落（OK 边沿＋差异＋重建恢复）。
- **E-0326 事实①–⑤ / C1–C5**：`Particle2System`/`Particle2Gpu` 既有模拟与绘制面。
- **E-0235 事实㉑㉙㉜㉟**：doc 带/安装链/逐帧编排/绘制走查交叉锚。
- **E-0235 aq 勘误候选**：case5=PRE2（按增补二字节面处理，本窗不改 e0235 正文）。

## 资源与 REA 依赖

- 真档：`testdata/WarcraftIIIFrozenThrone/War3x.mpq!Units\Creeps\Archnathid\Archnathid.mdx`
  （200,355 B，sha256 `b895ba736257865abc2060c057a4c9681acfca266beedc27f8028c283f28e904`，
  1 PRE2 节 / 6 条记录）。测试经 `mpq::Archive` 直读 + `EffectChain` 覆盖序读贴图。
- 摘要：`evidence/summaries/e0326w-pre2-host.txt`（167/167 PASS）；探针
  `evidence/parsers/probe_e0326w_pre2_host.py`。**本窗不重跑探针、不投 REA job**。
- 基线二进制：`War3.exe` sha256 `487622df…e0f2`、`Game.dll` sha256 `e04d1716…0c3a`（开工核对）。
- 临时目录：`.local/worldrender-pre2-host-w-20261209/`（本窗仅测试临时容器）。

## 验收输入与预期

1. **双实体同 MDX 共享模板**：同一模型路径两个场景实体 → 同一 `SceneModel`/渲染器，两个
   独立 holder（各 6 发射器）；显式实体输入步进 A 后 B 的粒子池/累计器/PRNG 状态零变化，
   反之亦然。
2. **刷新/重排不串**：`refresh_draws` 增减绘制项、`set_present` 切可见性后，实体→holder
   归属不变；隐藏实体不绘制但状态保留。
3. **计数收缩扩张保留前缀**：同一实体 holder 由 6 记录模板重建为 2 记录 → 保留前 2 个
   发射器状态（粒子/PRNG 指针身份），尾部释放；再扩回 6 → 前缀保留、尾部新建。
4. **无 PRE2 清空**：记录数 0 → holder 清空（三清零语义），零发射器零绘制。
5. **已应用与从未应用分立**：未显式应用=`1.0f`（`0x3f800000`）；显式 `Applied(0/1/2)` →
   `0.25/0.50/0.90f`；应用后新建 holder 继承已应用档；取消/临时编辑不产生应用事件
   （菜单侧合同由 `menu_particles_e0326` 既有用例承载，本窗只接已生效值）。
6. **绘制产出**：未步进（dt 未接生产）→ `world_particle_batches=0`；显式向量步进并上传后
   → 批数 >0，且 WARP 帧相对关粒子帧有像素差。
7. **真档六条 PRE2 字段**：名称/oid/parent/flags/speed/variation/latitude/gravity/lifespan/
   emission_rate/width/length/filter_mode/rows/cols/head_or_tail/tail_length/time/texture_id
   与摘要 `Q5_anchor_rec0..5` 逐项对拍。

## 实现范围

- `crates/war3/src/render/particle2.rs`：`Particle2System::from_template`（每实体独立状态）。
- 新 `crates/war3/src/render/particle2_host.rs`：`Pre2Template`（每模型只读：记录模板＋
  解码贴图）、`WorldParticleHosts`（每实体 holder：sync/rebuild/clear/step/upload/draw/密度）。
- `crates/war3/src/render/world_scene.rs`：`SceneModel.particles2`（装配期物化，共享）、
  `WorldModelsGpu.particles` 与 `sync_particles`、`SceneStats.models_with_pre2`。
- `crates/war3/src/render/model3d/particles.rs`：`step_external_particles2`（外部系统＋可选
  实例放置矩阵复合，node world = placement × 节点世界矩阵）。
- `crates/war3/src/render/frame3d.rs`：`WorldModels.particles` 组合点＋
  `FrameOutcome.world_particle_batches`（同 pass、模型几何之后）。
- `crates/war3/src/prefs/apply.rs`：`ParticlesAppliedInput`（显式已应用 vs 从未应用）。
- `crates/war3/src/bin/game_client/{cli,main,windowed,headless}.rs`：`--particles-applied`
  显式输入与施加行。
- 新测试 `crates/war3/tests/world_pre2_host_e0326.rs`；既有 `WorldModels`/`FrameOutcome`
  字面量补字段（机械一行）。

**不在本窗**：`splats: None` 字段（贴花高度/帧门独立取证）；屏 1 加载、屏 11 聊天历史、
英雄经验；菜单侧偏好施加状态机（只接已生效值）；`frame3d` 之外的新 GPU pass。

## 未决项

- ⑥ **dt 生产写方**（`[ctx0+0x9c]+idx*0x8c+0x88` 写站）未闭 ⇒ 生产帧推进**不接线**，
  步进只走显式实体输入（测试）；禁止把任意渲染帧间隔当原版 PRE2 dt。
- ⑦ **PRE2 纹理精确施加站**（安装体尾 `FUN_6f1a1310`/`FUN_6f19ef80` 与 TEXS/replaceable
  绑定）未闭 ⇒ 生产绘制按既有 C4 `texture_id→TEXS path` 面接线；纹理槽为 `None`/解码失败
  的发射器按审计记录，不声明生产绘制闭环。
- ④ db20 kind 字节（节点 `+0xb0`）写站；⑤ 渲染对象销毁/池回收站与 init 克隆（132190）
  vs 更新重建（13e0f0）两写站时序；⑥ 初始化批量应用精确相位（`FUN_6f0280e0` 回调注册带）
  ——均按证据原文沿留，不在本窗猜。
- 世界模型光照/雾（E-0304 面）未接入粒子路径（`shading_on=false`，`fog=None` 显式承载）；
  对局实体绘制序（跨实体粒子批序）按 holder 登记序，引擎逐渲染对象序未逐站钉。

## 验证命令

```
cargo test -p war3 --features "render fontraster win32" --test world_pre2_host_e0326 \
  --test menu_particles_e0326 --test particles_e0235 --test world_scene_e0281 \
  --test render_frame3d --test evidence_index_format
cargo check -p war3 --features "render fontraster win32" --lib --bin game_client
```

多窗期不跑全量（2026-12-05 用户令）；任务记录写实跑输出与通过数。

## 实现结果（本窗实跑）

### 已验收的生产接线

| 面 | 入口 | 验收用例 |
|---|---|---|
| 共享只读模板物化 | `world_scene.rs::ensure_model` → `SceneModel::particles2`（每唯一路径一次） | h7（`models_with_pre2`＝模板非空模型数） |
| 每实体 holder 对账 | `WorldModelsGpu::build`/`sync_particles`（实体全集→模板闭包） | h7（30 具＝实例→模型→模板闭包数） |
| 帧内同 pass 发射 | `Frame3d` world models pass（`WorldModels.particles`） | h7（生产帧 `world_particle_batches=0`，未接线 dt） |
| 粒子视空间上传 | `WorldModelsGpu::upload_particles`（`particles_camera.view`，与 `Model3dRenderer` 同源） | h7（零存活粒子时零批、零副作用） |
| 已应用偏好施加 | `--particles-applied <n>` → `WorldParticleHosts::apply_particles_pref` ＋ `PARTICLES-PREF` 分立行 | h6（四档位型＋继承） |

### 仅由显式向量验证的行为（不声明生产闭环）

| 行为 | 显式输入 | 用例 |
|---|---|---|
| 双实体共享模板且状态互不渗漏 | `step_entity_placed(entity, dt)` 逐实体 | h2 |
| 清单重排/可见性刷新不串状态 | `sync` 输入重排＋`visible` 翻转 | h3 |
| 计数收缩/扩张保留前缀（`FUN_6f135340`） | 换模 `model` 下标 3→1→3 | h4 |
| 无 PRE2 记录清空（三清零空支） | `template=None` | h5 |
| 密度四档与从未应用 | `apply_particles_pref(0/1/2)`＋未施加 | h6 |
| 帧内发射到达像素 | 无轨合成模板＋显式相机（`look_at_d3d_z_up`/`ndc_z_unit_range∘perspective_e0295`） | h8 |
| 真档六条 PRE2 字段 | 摘要 `Q5_anchor_rec0..5` 机械解析对拍 | h1 |

### 实跑输出（多窗期定向套件；全量未跑〔多窗口令 2026-12-05〕）

```
cargo test -p war3 --features "render fontraster win32" --test world_pre2_host_e0326
  → 8 passed; 0 failed（h1..h8）
--test menu_particles_e0326   → 11 passed; 0 failed
--test particles_e0235        → 7 passed; 0 failed
--test world_scene_e0281      → 13 passed; 0 failed
--test render_frame3d         → 4 passed; 0 failed
--test evidence_index_format  → 5 passed; 0 failed
cargo check -p war3 --features "render fontraster win32" --lib --bin game_client
  → Finished dev profile，零 error（既有 25 条 lib warning 不变）
```

共享 `target/` 被他窗 cargo 进程占锁（`cargo-build-lock` 拒绝访问）⇒ 全部命令用隔离
`CARGO_TARGET_DIR=.local/worldrender-pre2-host-w-20261209/target`、`CARGO_NET_OFFLINE=true`。

### 落码期修正（缺陷面，记录备查）

1. **相机两矩阵不可合成**：初版 `sync_particles` 把 `view_proj`（合成）填入粒子 proj 槽，
   与 `upload(view)` 叠加＝双重变换。改为 `WorldModelsGpu::particles_camera{view, proj}`
   （`look_at_d3d_z_up`／`ndc_z_unit_range∘perspective_e0295`，与 `Model3dRenderer::with_*`
   构造面同源）＋新增 `upload_particles()`；生产帧零粒子时零副作用。
2. **`Particle2Gpu::draw` 借用签名**：`draw<'a>(&'a self, pass: &mut RenderPass<'a>)` 无法在
   同一 pass 内多宿主发射（wgpu 30 的 `set_pipeline`/`set_bind_group` 不要求同寿），改为
   `draw(&self, pass: &mut RenderPass<'_>)`。
3. **`WorldModelsGpu` 无 `apply_particles_pref`**：客户端口误调 `g.apply_particles_pref` →
   改 `g.particles.apply_particles_pref`（lib/bin check 抓出）。

### 新事实（真档发射边界，非猜测）

- 真档 PRE2 记录普遍带 KPEV 可见性轨；`Particle2Emitter::step` 在无 `SeqTime` 上下文时按
  绝对时刻采样该轨。Booty Bay 目标记录（rate=8）在 0/100/250/500/1000/2000/4000ms 采样全为
  `0.0` ⇒ 忠实零发射。**结论：真档连续发射须序列钟（＝生产时间源，沿留⑥ 未闭）**；本窗
  不接线、不以占位时刻冒充发射面，连续发射/到达像素由 h8 无轨显式向量验证。
- 效率面（非证据面）：每宿主自持管线/着色器；Booty Bay 实测 30 具宿主（2011 实例／67 唯一
  模型／6 个含 PRE2 模型／32 条记录）可承受；全量地图规模随 dt 接线刀评估。

### 余量

- 沿留 ④⑤⑥⑦ 照旧（含本窗新证的「序列钟接线」必要性）；世界模型光照/雾未接粒子路径
  （`shading_on=false`、`fog=None` 显式承载）；跨实体粒子批序＝holder 登记序（引擎逐渲染
  对象序未逐站钉）。
