# Client 渲染原版等价开发文档

日期：2026-11-09（v3，刀序版）
状态：开发基线，作为 `CLIENT_LAG_INVESTIGATION.md` 的根治方案

> **2026-11-10 复核说明**：完整客户端主线与验收以
> [CLIENT_REWRITE.md](CLIENT_REWRITE.md) / [ADR-0020](adr/0020-client-first-rewrite.md)
> 为准。下文 v3 的刀序保留作历史实现建议，不能当作已闭合的原版契约。
> 尤其「无字符串命中→不存在 shader/LOD」「设备表索引=MDX 枚举」尚缺充分证据；
> Q7-c′ 映射未闭合前，不能把各 MDX 模式取值当成已定案。
> CPU 蒙皮的 1–2 ms 与改造后 60 FPS 是待测目标，GPU 蒙皮可按测量重新选型。
证据基线：[ADR-0019](adr/0019-mdx-render-pipeline-evidence.md)（REA × Game.dll 1.27.0.5224，
架构级 + 状态层均已定案）
目标：客户端单位、地形、贴图和动画采用与 Warcraft III 同类的实时模型渲染路径，
消除当前 impostor 贴图烘焙造成的 4–7 FPS 瓶颈。

> **版本变更**
> - **v1 → v2**：v1 的「原版路径」是推断档（来自 MDX 格式语义与社区实现）。
>   v2 起每一条「原版如何」都挂 ADR-0019 的地址证据；无法挂证据的三条
>   （GPU skinning、LOD、CPU 蒙皮过渡）改标**实现自由度**。
> - **v2 → v3（本版）**：
>   ① Q7-c 结案，材质语义有了**精确取值**（§4.3 与 §6.1），不再是「大致对齐」；
>   ② 按代码现状重估工作量——`bevy_pbr` 已开、单位已在 3D 管线里、CPU 蒙皮函数
>      已存在，P2 的真实内容是「换出口」而非「造渲染器」，故把原 4 阶段压成
>      **5 刀**（§5）；
>   ③ 明确**砍掉** GPU skinning 与 LOD 两项的实施（不是改标，是不做）；
>   ④ 修正 v2 §5「先做 P0 测量」的顺序：测量并进 P1，不再单列阶段。

## 1. 目标定义

「按照 War3 的方式渲染」有精确含义。原版渲染路径的七条架构事实（全部有 Game.dll
地址证据，见 ADR-0019 §1–§7）：

| # | 原版事实 | 证据 |
|---|---|---|
| 1 | D3D9 **固定功能管线**，全程无 shader | 全域检索 `shader`/`VertexShader`/`vs_2_0` 零命中 |
| 2 | 设备层抽象 `CGxDevice`，D3D9 与 OpenGL 双后端 | RTTI `0x6fb7e45c` / `0x6fb7e48c` / `0x6fb7e4a8` |
| 3 | 资产身份 = **字符串路径**；纹理/模型/材质各有全局哈希表 | `TSHashTable<..., HASHKEY_STR>` ×3，`CModelHash`/`CModelNameHash` |
| 4 | 材质分**共享模板 + 实例**两级 | `CMaterialShared` / `CMaterial` |
| 5 | geoset 是独立数据对象，进**按内存计容的缓存**，缓存几何不缓存像素 | `Geoset Cache Statistics`、`FUN_6f131320`、`FUN_6f730a70` |
| 6 | 材质层语义逐项映射管线状态，**取值已取到** | ADR-0019 §7.5 三张常量表 |
| 7 | 设备层带 **256 槽状态去重缓存** | `FUN_6f0ef3a0`，`this+0x748` 起 stride `0xc` |

由此，「原版等价」的可验收定义（**只含上表**）：

- MDX 是可渲染几何，动画推进**不产生任何新贴图**；
- BLP 按**路径**解码一次并全局共享，纹理键不含帧/朝向/实体 id；
- 材质模板共享、实例按需派生；
- 单位实体在生命周期内稳定存在，每帧只更新变换、动画时间与顶点/骨骼数据；
- MDX 材质层的过滤、透明混合、双面、UV 动画、纹理替换语义保留，
  且**混合因子与 alpha 阈值按 ADR-0019 §7.5 的表**；
- 逻辑 tick、快照插值、渲染帧互相独立，渲染改动不影响模拟确定性与 tick 哈希。

**明确不属于「原版等价」的三项**（实现自由度，ADR-0019 §2 / §6）：

- **GPU skinning / storage buffer 骨骼矩阵**——原版无 shader；本版决定**不做**；
- **LOD 降级**——原版既无 LOD 块也无 LOD 字符串；本版决定**不做**；
- **CPU 蒙皮作为第一阶段过渡**——这是我们的实现方式，本来就是原版的等效做法。

`impostor` 仅作兼容降级路径保留（`--flat-units` 对照档），不得作为 3D 单位实现，
且不得计入任何验收。

## 2. 当前实现与原版的结构差异

```text
当前： MDX → CPU 软光栅 → 256×256 RGBA → Assets<Image> → billboard 贴图
原版： MDX geoset → 顶点/索引数据对象 → 缓存 → 固定管线绘制（每帧只更新矩阵/顶点）
```

差异不在「用了 CPU」，而在**缓存的到底是什么**：

| 维度 | 原版 | 当前 |
|---|---|---|
| 缓存内容 | 几何（顶点/索引） | 渲染结果（位图） |
| 键 | 资源路径 | 模型×动作×帧桶×朝向×影宽 |
| 键空间 | 资产数（有限） | 单动作一秒 320 键 |
| 容量 | 按内存 used/alloc，固定上限句柄池 | LRU 192 **张图** |
| 未命中代价 | 解析/上传几何 | 完整 256² 软光栅 + 贴图上传 + 新材质 |

键空间 > 容量是结构性必然，不是参数没调好。把 `FRAME_BUCKET_MS` 调大只是
让键变少，不改变「缓存像素」这个错误前提。

## 3. 卡顿归因（修正 v1）

v1 §2 称「当前卡顿的直接来源是……`sync_units_3d` 每帧销毁和创建全部实体」。
按 `CLIENT_LAG_INVESTIGATION.md §3.2` 的实测，这条归因过重：

- `sync_units_3d` 实测 1185.7 ms/s，其中 **948–977 ms/s 是它内部调用的
  `models::impostor_for`（`app/terrain3d/units.rs:97`）软光栅**；
- despawn/respawn（`units.rs:42` 起）在 ~70 可见实体量级是次要开销。

→ 实体池（§4.4）必须做，理由是**资源生命周期与句柄 churn**（配合
`billboard_mats` 只增不减，实测 10 秒 2083→3905），**不是**因为它能单独把
4 fps 救回来。写汇报时不得把实体池计作帧率修复。

两条独立卡顿链见 `CLIENT_LAG_INVESTIGATION.md`：P1 重连风暴（网络侧，帧率恒 60，
表现是世界冻结）与 P2 impostor 光栅打满（4–7 fps）。本文件只处理 P2。

## 4. 目标模块

**预算前提（v3 新增）**：以下模块不是从零造渲染器。三个前提已经就位：

1. `bevy_pbr` **已开**（`crates/w3render/Cargo.toml` features，注释写明
   「W7 GPU 地形（ADR-0016 c 路线）……编译预算已在 ADR-0016 让渡」）。
   impostor 当初的选型理由「不开 bevy 3D 特性，编译预算不膨胀」**已经过期**；
2. 单位**已经在 3D 管线里画**——`units.rs:109` 的 spawn 是
   `Mesh3d(rt.billboard_mesh.clone())` + `MeshMaterial3d(mat)`，管线、相机、
   RenderLayers、深度全在跑，唯独几何是一块 quad 顶着 CPU 光栅位图；
3. **CPU 蒙皮算法已写好**——`model/pose.rs:268`
   `pub fn skin(g: &Geoset, pose: &Pose) -> Skinned`，输出 `positions` + `normals`，
   与 Geoset 顶点一一对应，UV 原样在 Geoset 里；动画状态机 `models::advance`
   实测 **0.1 ms/s**。

所以 P2 的真实内容是：**把 `skin()` 的输出从「喂给软光栅画一张图」改成
「写进顶点缓冲」**。

### 4.1 资产注册表

新增 `w3render/src/app/mdx_gpu/assets.rs`：

- 以归一化 BLP 路径作为纹理键（对应原版 `TSHashTable<...,HASHKEY_STR>`）；
- `ModelTexture` → Bevy `Image` 只转换一次；
- 以 MDX 资产路径 + team/texture 替换表作为模型键；
- 共享 `Handle<Image>` / `Handle<Mesh>` / 材质模板（对应 `CMaterialShared`）；
- 记录引用计数与加载失败原因；
- 重烘/替换时**同时释放**旧 `Image`/`Mesh`/`Material`（治 `billboard_mats` 泄漏）。

禁止以动画帧、实体 id、朝向作为纹理资源键。

### 4.2 MDX 网格转换

新增 `w3render/src/app/mdx_gpu/mesh.rs`：

- 每个 geoset → Bevy vertex/index buffer；
- 保留位置、法线、UV、骨骼权重与索引；
- 按 MDX layer 分组，不同 FilterMode 不得粗暴合并；
- 建立 MDX 节点 → 骨骼索引的稳定映射；
- 同模型多实例共享几何缓冲（原版 geoset 缓存的下限等价物）。

蒙皮：一期 **CPU 更新动态顶点缓冲**（复用 `pose::skin` 输出），
两期均**不得重新生成贴图**。GPU skinning 明确不做（§1）。

### 4.3 材质与纹理动画

新增 `w3render/src/app/mdx_gpu/material.rs`。本版有精确目标，
取值来自 ADR-0019 §7.5（**逐项比对基准，不是近似**）：

| FilterMode | 候选语义与实现约束（须先复核 MDX→设备索引） |
|---|---|
| `0 None` | 不透明，`alpha_mode = Opaque`，无 alpha test |
| `1 Transparent` | 若映射到设备槽 1：SrcAlpha/InvSrcAlpha 混合，同时 alpha test >=192/255；单独 Mask 不能表达两者 |
| `2 Blend` | 若映射到设备槽 2：SrcAlpha/InvSrcAlpha 混合，同时 alpha test >=4/255；不能以 Mask 替代 Blend |
| `3 Additive` | `BlendState::Add`（src=SrcAlpha, dst=One） |
| `5 Modulate` | `BlendState { src: Dst, dst: Zero }` |
| `6 Modulate2x` | `BlendState { src: Dst, dst: Src }` |
| `4 AddAlpha` | **待定**（残余 Q7-c′，见 §8），暂按 `3 Additive` 降级 |

配套规则：

- alpha 测试是 `GREATEREQUAL` + **按模式不同的阈值**——**不要统一 0.5 或 0.1**；
- 纹理动画只更新 UV 矩阵或材质参数，不动贴图句柄；
- team color / 地面阴影 / ghost / 幻象走实例参数或材质变体；
- 材质缓存键只含真正影响 pipeline 的字段，模板与实例分层（对应
  `CMaterialShared` + `CMaterial`）；
- **不要每帧重建材质句柄**——原版有 256 槽状态去重（ADR-0019 §7.3），
  重建句柄等于废掉 Bevy 侧的等效缓存。

### 4.4 单位实体池

新增 `w3render/src/app/terrain3d/unit_pool.rs`：

- `EntityId → UnitRenderInstance` 稳定映射；
- 首次出现创建，离场回收进池，**不再全量 despawn**；
- 每帧只更新 Transform / Visibility / 动画状态 / 实例参数；
- 血条、选择圈、命令标记与模型实体分开更新。

## 5. 实施刀序

v2 的 P0–P4 四阶段已压缩为五刀，按**依赖与收益**排序。每刀独立可验收。

### 刀 0：状态尺子 —— 已完成

Q7-c 已结案（ADR-0019 §7），§4.3 与 §6.1 直接可用。**不占工期**。

### 刀 1：资源注册表 + 实体池（不改视觉）

- 纹理、材质、Mesh 句柄提升到长期资源表（§4.1 的键规则）；
- `sync_units_3d` 改实体池（§4.4）；
- 顺手件：`billboard_mats` 随图同寿命、阴影批去重（`frame.rs:154` 与 `:173`
  逐字两份）、`Cargo.toml` 加 `[profile.dev] opt-level = 1`；
- **测量并进本刀**：在 `impostor_for`、`sync_units_3d`、材质创建、Image 创建处
  记计数与耗时；存 1280×720 / DPR 1 与 2 两组基线；
- 验收：稳定场景 `Assets<Image>` / `Assets<StandardMaterial>` 不持续增长，
  连续 60 s 无全量 despawn。
- **注意**：本刀的收益是**止漏**，帧率只会小幅上升，不得宣称帧率问题已解（§3）。

### 刀 2：geoset → Mesh + CPU 蒙皮接管道（帧率在这里翻盘）

- geoset → Bevy Mesh（§4.2）；`pose::skin` 输出写进动态顶点缓冲；
- 与离线 `model::place` 输出做像素对照（同 MDX、同 BLP、同机位）；
- 验收：动画推进不产生新 `Image`；单位绘制路径不调用 `impostor::render`；
  **DotA 6.83d 真图目标 60 FPS**。
- 预期：这一步就该看到 4–7 fps → 60 fps。若没有，先查材质层数
  （每单位 draw call 数）而不是回头调 impostor 参数。

### 刀 3：五个材质语义

- `FilterMode`（§4.3 表）/ `TwoSided` / `Unshaded` / `NoDepthTest` / `ReplaceableId`；
- `NoDepthTest` 必须通过自定义深度状态表达；`depth_bias` 只改变深度值，不能代替关闭深度测试；
- **粒子 / 飘带不重写**：R5 已落「3286/3286 解析零失败、粒子上画」，接管道即可；
- 验收：探针地图逐动作、逐方向、逐材质层比对原版截图/录制帧；
  §6.1「透明排序」按 §4.3 表逐项过。

### 刀 4：视锥剔除

- 视锥剔除按相机可见域执行（纯收益，无语义风险）；
- 需要降级时**先降细节、最后才允许 billboard**（LOD 为我们自选，非原版要求）；
- 验收：DotA 6.83d 真图在目标硬件 60 FPS 档，60 s 内资源计数稳定。

**不做**：GPU skinning（原版无 shader，~70 可见单位 CPU 蒙皮 1–2 ms/帧够用，
且 `bevy_animation` 会加编译时间）；LOD 降级（原版没有）。

## 6. 验收矩阵

### 6.1 原版等价（有证据，必须过）

| 项目 | 通过条件 |
|---|---|
| 纹理生命周期 | 同一 BLP 只产生一个 GPU Image |
| 纹理键 | 键 = 路径，不含帧/朝向/实体 id |
| 动画 | 帧变化不创建 Image/Mesh |
| 实体生命周期 | EntityId 不变时渲染实体不销毁重建 |
| 材质分层 | 模板共享、实例派生，FilterMode/Alpha/双面/UV 动画分别可验证 |
| 骨骼 | 节点父子层级、Pivot、插值与原版探针一致 |
| **透明排序** | **按 ADR-0019 §7.5 表逐模式比对**：`None` 不混合且 alpha 测试关；`Transparent` 阈值 192；`Blend` 阈值 4；`Additive` = SrcAlpha/One；`Modulate` = Dst/Zero；`Modulate2x` = Dst/Src；比较函数 `GREATEREQUAL` |
| 状态去重 | 同帧内相同状态不重复提交（Bevy 侧以材质句柄稳定为准） |
| 视野 | 雾外单位不渲染，残影只呈现服务器下发状态 |
| 确定性 | 渲染改动不改变 tick 哈希、命令与快照协议 |

### 6.2 实现自由度（自选，不作为等价条件）

| 项 | 说明 |
|---|---|
| 一期 CPU 蒙皮 | 我们的实现方式；本版定为最终方案，不迁 GPU |
| 视锥剔除 | 纯性能，不影响语义 |
| impostor 降级路径 | 仅 `--flat-units` 对照，不进任何验收 |

## 7. 明确禁止的「伪完成」

- 把 `FRAME_BUCKET_MS` 调大、`CACHE_CAP` 调大来伪装性能提升；
- 每帧继续 despawn/respawn，只加缓存；
- 用固定颜色或低清贴图替代未实现的 MDX 材质；
- 以客户端推断服务器未下发的单位或动画事件；
- 把 GPU skinning 或 LOD 的落地记作「原版等价达成」（原版没有这两样，本版也不做）；
- 把 4–7 FPS 的 3D 档称为「可玩」或「原版等价」；
- 拿实体池的落地宣称帧率问题已解（§3）；
- **把 alpha 测试阈值统一成 0.5 或 0.1**——原版按模式分档（192 / 4），
  统一阈值必然在 `Transparent` 层上出现边缘差异。

## 8. 待验残余（不阻塞动工）

| 项 | 内容 | 归属 |
|---|---|---|
| Q7-c′ | MDX `FilterMode` → 设备混合模式索引的**映射函数**（`AddAlpha` 折叠到哪；索引 6 的 `(ZERO,ZERO)` 是否哑槽） | ADR-0019 §7.6 |
| Q7-d | 蒙皮在 CPU 还是固定管线索引顶点混合 | ADR-0019 §8 |

影响面：Q7-c′ 只影响 `4 AddAlpha` 一种材质层（实际地图占比低，暂按 Additive 降级）；
Q7-d 只影响「要不要迁 GPU skinning」——而本版已决定不迁，故**无实际影响**。

## 9. 与现有文档

- [CLIENT_LAG_INVESTIGATION.md](CLIENT_LAG_INVESTIGATION.md)：现象、实测数与候选瓶颈；
- [adr/0019](adr/0019-mdx-render-pipeline-evidence.md)：本文所有「原版如何」的证据源，
  §7 为状态层定案；
- [ARCHITECTURE.md](../ARCHITECTURE.md) §5.1、§5.7：客户端资产边界与渲染隔离；
- 本文：把「原版等价渲染」定为根治路线与验收标准。

每完成一刀，在本文更新实测数字并对齐 ADR-0019，不用近似方案覆盖未完成项。
