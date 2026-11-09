# Client 渲染原版等价开发文档

日期：2026-11-09（v2，证据基线版）
状态：开发基线，作为 `CLIENT_LAG_INVESTIGATION.md` 的根治方案
证据基线：[ADR-0019](adr/0019-mdx-render-pipeline-evidence.md)（REA × Game.dll 1.27.0.5224）
目标：客户端单位、地形、贴图和动画采用与 Warcraft III 同类的实时模型渲染路径，
消除当前 impostor 贴图烘焙造成的 4–7 FPS 瓶颈。

> **v1 → v2 变更**：v1 的「原版路径」是推断档（来自 MDX 格式语义与社区实现）。
> v2 起每一条「原版如何」都挂 ADR-0019 的地址证据；无法挂证据的三条
> （GPU skinning、LOD、CPU 蒙皮过渡）已改标为**实现自由度**，不再计入
> 原版等价验收。另修正 v1 §2 对卡顿主因的过度归因（见 §3）。

## 1. 目标定义

「按照 War3 的方式渲染」有精确含义。原版渲染路径的六条架构事实（全部有
Game.dll 地址证据，见 ADR-0019 §1–§5）：

| # | 原版事实 | 证据 |
|---|---|---|
| 1 | D3D9 **固定功能管线**，全程无 shader | 全域检索 `shader`/`VertexShader`/`vs_2_0` 零命中 |
| 2 | 图形后端经 `CGxMesh`/`CGxD3dMesh` 抽象层 | RTTI `0x6fb7e474` / `0x6fb7e4e0` |
| 3 | 资产身份 = **字符串路径**；纹理/模型/材质各有全局哈希表 | `TSHashTable<..., HASHKEY_STR>` ×3，`CModelHash`/`CModelNameHash` |
| 4 | 材质分**共享模板 + 实例**两级 | `CMaterialShared` / `CMaterial` |
| 5 | geoset 是独立数据对象，进**按内存计容的缓存**，缓存几何不缓存像素 | `Geoset Cache Statistics`、`FUN_6f131320`、`FUN_6f730a70` |
| 6 | 材质层语义（FilterMode/TwoSided/AlphaKey/Unshaded/NoDepthTest/ReplaceableId）逐项映射管线状态 | MDX 字段名字符串全在册 |

由此，「原版等价」的可验收定义（**只含上表**）：

- MDX 是可渲染几何，动画推进**不产生任何新贴图**；
- BLP 按**路径**解码一次并全局共享，纹理键不含帧/朝向/实体 id；
- 材质模板共享、实例按需派生；
- 单位实体在生命周期内稳定存在，每帧只更新变换、动画时间与顶点/骨骼数据；
- MDX 材质层的过滤、透明混合、双面、UV 动画、纹理替换语义保留；
- 逻辑 tick、快照插值、渲染帧互相独立，渲染改动不影响模拟确定性与 tick 哈希。

**明确不属于「原版等价」的三项**（实现自由度，ADR-0019 §6）：

- **GPU skinning / storage buffer 骨骼矩阵**——原版无 shader，这是我们的性能选择；
- **LOD 降级**——原版既无 LOD 块也无 LOD 字符串；
- **CPU 蒙皮作为第一阶段过渡**——工程节奏选择，不是还原要求。

`impostor` 仅作兼容降级路径保留，不得作为 3D 单位实现，且不得计入任何验收。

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

现状：`crates/w3render/src/app/mdx_gpu/` **不存在**；本节四个模块全部待建。

### 4.1 资产注册表

新增 `w3render/src/app/mdx_gpu/assets.rs`：

- 以归一化 BLP 路径作为纹理键（对应原版 `TSHashTable<...,HASHKEY_STR>`）；
- `ModelTexture` → Bevy `Image` 只转换一次；
- 以 MDX 资产路径 + team/texture 替换表作为模型键；
- 共享 `Handle<Image>` / `Handle<Mesh>` / 材质模板（对应 `CMaterialShared`）；
- 记录引用计数与加载失败原因。

禁止以动画帧、实体 id、朝向作为纹理资源键。

### 4.2 MDX 网格转换

新增 `w3render/src/app/mdx_gpu/mesh.rs`：

- 每个 geoset → Bevy vertex/index buffer；
- 保留位置、法线、UV、骨骼权重与索引；
- 按 MDX layer 分组，不同 FilterMode 不得粗暴合并；
- 建立 MDX 节点 → GPU 骨骼索引的稳定映射；
- 同模型多实例共享几何缓冲（原版 geoset 缓存的下限等价物）。

蒙皮策略（自由度，见 §1）：一期可 CPU 更新动态顶点缓冲，二期迁 GPU skinning；
两期均**不得重新生成贴图**。

### 4.3 材质与纹理动画

新增 `w3render/src/app/mdx_gpu/material.rs`：

- `None` / 透明 / 加色 / AlphaKey / 双面 / 无光照 / 无深度测试 → Bevy 材质变体
  （字段来源见 ADR-0019 §5 的 MDX 字段名）；
- 纹理动画只更新 UV 矩阵或材质参数，不动贴图句柄；
- team color / 地面阴影 / ghost / 幻象走实例参数或材质变体；
- 材质缓存键只含真正影响 pipeline 的字段，模板与实例分层（对应
  `CMaterialShared` + `CMaterial`）。

### 4.4 单位实体池

新增 `w3render/src/app/terrain3d/unit_pool.rs`：

- `EntityId → UnitRenderInstance` 稳定映射；
- 首次出现创建，离场回收进池，**不再全量 despawn**；
- 每帧只更新 Transform / Visibility / 动画状态 / 实例参数；
- 血条、选择圈、命令标记与模型实体分开更新。

## 5. 实施阶段

### P0 测量与锁基线

- 在 `impostor_for`、`sync_units_3d`、材质创建、Image 创建处记录计数与耗时；
- 存 3D 真图 FPS、CPU/GPU frame time、Image/Mesh/Material 数量；
- 固定 1280×720，DPR 1 / DPR 2 两组基线；
- 保留 impostor A/B 开关，仅供对照。

### P1 资源去重与实体池（不改视觉）

- 纹理、材质、Mesh 句柄提升到长期资源表；
- `sync_units_3d` 改实体池；
- 验收：稳定场景 `Assets<Image>` / `Assets<StandardMaterial>` 不持续增长，
  连续 60 s 无全量 despawn。

### P2 MDX 几何 GPU 绘制

- geoset → Bevy Mesh；CPU 蒙皮动态顶点更新（可替换）；
- 与离线 `model::place` 输出做像素对照（同 MDX、同 BLP、同机位）；
- 验收：动画推进不产生新 `Image`；单位绘制路径不调用 `impostor::render`。

### P3 动画与材质语义

- 序列时间、节点层级、插值、TextureAnim、FilterMode、粒子、飘带；
- 事件特效由服务器事件驱动，客户端不自行推断；
- 验收：探针地图逐动作、逐方向、逐材质层比对原版截图/录制帧。

### P4 剔除与降级

- 视锥剔除按相机可见域执行；
- 需要降级时**先降细节、最后才允许 billboard**（LOD 为我们自选，非原版要求）；
- 验收：DotA 6.83d 真图在目标硬件 60 FPS 档，60 s 内资源计数稳定。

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
| 透明排序 | Alpha / Additive / AlphaKey 场景分别过截图锁 |
| 视野 | 雾外单位不渲染，残影只呈现服务器下发状态 |
| 确定性 | 渲染改动不改变 tick 哈希、命令与快照协议 |

### 6.2 实现自由度（自选，不作为等价条件）

| 项 | 说明 |
|---|---|
| GPU skinning | 原版无 shader；我们上不上属性能取舍 |
| LOD | 原版无 LOD；降级策略自定 |
| 一期 CPU 蒙皮 | 过渡手段 |

## 7. 明确禁止的「伪完成」

- 把 `FRAME_BUCKET_MS` 调大、`CACHE_CAP` 调大来伪装性能提升；
- 每帧继续 despawn/respawn，只加缓存；
- 用固定颜色或低清贴图替代未实现的 MDX 材质；
- 以客户端推断服务器未下发的单位或动画事件；
- **把 GPU skinning 或 LOD 的落地记作「原版等价达成」**（原版没有这两样）；
- 把 4–7 FPS 的 3D 档称为「可玩」或「原版等价」；
- 拿实体池的落地宣称帧率问题已解（§3）。

## 8. 待验残余（不阻塞动工）

| 项 | 内容 | 归属 |
|---|---|---|
| Q7-c | MDX FilterMode 0–6 → D3D 状态立即数表（验收尺子） | ADR-0019 §6 残余一 |
| Q7-d | 蒙皮在 CPU 还是固定管线索引顶点混合 | ADR-0019 §6 残余二 |

Q7-c 完成后，§6.1「透明排序」一栏可升级为按状态表逐项比对；Q7-d 只影响
一期蒙皮选择。

## 9. 与现有文档

- [CLIENT_LAG_INVESTIGATION.md](CLIENT_LAG_INVESTIGATION.md)：现象、实测数与候选瓶颈；
- [adr/0019](adr/0019-mdx-render-pipeline-evidence.md)：本文所有「原版如何」的证据源；
- [ARCHITECTURE.md](../ARCHITECTURE.md) §5.1、§5.7：客户端资产边界与渲染隔离；
- 本文：把「原版等价渲染」定为根治路线与验收标准。

每完成一个阶段，在本文更新实测数字并对齐 ADR-0019，不用近似方案覆盖未完成项。
