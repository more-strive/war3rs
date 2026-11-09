# ADR-0019：原版 MDX 渲染管线定点逆向（REA 定案）

日期：2026-11-09 ｜ 状态：**架构级定案**（残余两项待验，见 §6）
通道：[ADR-0015](0015-targeted-re-evidence-channel.md) 常驻热桥 `rea-job.mjs`
目标：`testdata/WarcraftIIIFrozenThrone/Game.dll`
（13,187,048 B，sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，
1.27.0.5224）；Ghidra 12.1.4 / REA 6.8.0

## 问题

`docs/CLIENT_RENDER_PARITY.md` 把「原版路径 = MDX 网格 + BLP → GPU 材质 → 骨骼/顶点变换
→ 网格绘制」定为根治路线，但那条描述此前**没有引擎侧证据**——它来自 MDX 格式语义
与社区实现（`mdx-m3-viewer`、`HiveWE`），属推断档。ADR-0015 三岔口规定渲染模式归
REA，本次补齐。

同时回答一个直接影响工期的问题：**原版到底是不是「GPU 直绘 MDX」？** 若是，现在的
impostor 就不只是性能事故，而是路线性错误。

## 探针方法与成本

- 一律走常驻热桥（`--status` 判活，单探针 0.07–0.3 s）；本次 12 轮、30+ 次调用，
  总耗时 < 4 s。冷启动成本与 ADR-0015 §成本节同（本会话未重付）。
- 调用面：`search_strings`（字符串/RTTI/字段名）、`xrefs`（引用点）、
  `batch_decompile`（伪代码）、`search_symbols`（无导出符号，返回空——本项目
  Game.dll 属 release 无符号面，定位只能靠串与 RTTI）。
- 证据判级：`观察`＝伪代码/串直接可见；`推论`＝由观察唯一合理归因，
  文档标注并留待残余项闭合。

## 1. 图形 API 与抽象层（观察）

| 结论 | 证据 | 地址 |
|---|---|---|
| 渲染后端 = **Direct3D 9**，动态加载 | 串 `d3d9.dll` / `Direct3DCreate9` | `0x6f95fe3c` / `0x6f95fe48` |
| 工厂创建走 `LoadLibraryA` + `GetProcAddress` | 伪代码全文（`(*pFVar1)(0x20)` = D3D_SDK_VERSION 32） | `FUN_6f0ec530` @ `0x6f0ec530` |
| 后续设备方法**全部走 COM vtable**，无导出名 | 无 `SetVertexShaderConstant*` / `DrawIndexedPrimitive` 等导入串（检索 0 命中） | — |
| 引擎有图形抽象层 `CGxMesh` / `CGxD3dMesh` | RTTI `.?AVCGxMesh@@` / `.?AVCGxD3dMesh@@` | `0x6fb7e474` / `0x6fb7e4e0` |

**判定**：原版不是「散调 D3D」，而是 Gx 抽象层 + D3D9 后端。移植时对应的是
「渲染后端适配层」，不是「直接抄一串 D3D 调用」。

## 2. 着色器：不存在（观察 + 推论）

对 `shader`（不区分大小写，单串全域）、`VertexShader|PixelShader`、
`vs_2_0|vs_3_0|ps_2_0|vs_1_1` 三次检索，**命中数全为 0**。程序里连「shader」
这个词都不出现，也没有任何 `CreateVertexShader` / `CreatePixelShader` 的
导入名残留（D3D9 该族方法走 vtable，若引擎用过，通常仍会留下 D3DX 汇编串或
调试串）。

**推论**：原版渲染走 **D3D9 固定功能管线**（FFP）。这意味着：

- 顶点变换/光照由 D3D 固定管线完成，**不存在自定义顶点着色器**；
- 纹理混合靠 `SetTextureStageState` / `SetRenderState` 组合表达，而不是 shader 常量；
- 我们要对齐的是「固定管线状态组合」，Bevy 侧则必须用自己的材质/pipeline 复现等效语义。

**对开发文档的直接影响**：v1 的 `P4：GPU skinning（骨骼矩阵进入 GPU buffer）`
不能照字面抄——原版没有 shader，也就没有 storage buffer 蒙皮。
Bevy 侧做 GPU skinning 是**我们的实现选择**（性能更优），不是「原版等价」的要求。
文档必须把这条从「还原原版」改列为「实现自由度」，否则验收口径自相矛盾。

## 3. 模型资产模型：四层对象 + 句柄池 + 字符串哈希（观察）

RTTI 全表（地址为 type descriptor 名串）：

| 对象 | RTTI 地址 | 语义 |
|---|---|---|
| `CModel` / `CModelData` / `CModelComplex_` | `0x6fb7fe90` / `0x6fb7fef8` / `0x6fb7ff50` | 模型实例 / 模型数据 / 复杂模型 |
| `CGeoset` / `CGeosetData` | `0x6fb7fea8` / `0x6fb7fe38` | geoset 句柄 / geoset 顶点+索引数据 |
| `CMaterial` / `CMaterialShared` | `0x6fb7fde4` / `0x6fb7ff70` | 材质实例 / **共享**材质 |
| `CLayer` | `0x6fb7cbe8` | MDX 材质层 |
| `CSimpleTexture` | `0x6fb7d828` | 单贴图对象 |
| `CCustomSkinData` | `0x6fb79fac` | 蒙皮数据 |
| `CRibbonEmitter` | `0x6fb7fdac` | 飘带 |

句柄池（`TAllocatedHandleObject<..., N>` 模板，N 为非类型参数）：

- `TAllocatedHandleObject<CGeosetData, N>` ——`0x6fb7fe54`
- `TAllocatedHandleObject<CMaterial, N>` ——`0x6fb7fdfc`
- `TAllocatedHandleObject<CMaterialShared, N>` ——`0x6fb80128`
- `TAllocatedHandleObject<CModelData, ...>` ——`0x6fb7ff14`
- `TAllocatedHandleObjectLeaf<CModel, ...>` / `<CModelComplex_, ...>` ——
  `0x6fb80168` / `0x6fb801a8`

（N 为 MSVC 模板非类型参数的修饰编码，本次未解码成十进制——**结论只需要
「存在固定上限句柄池」这一点**，具体上限值属余量，勿据此写死容量。）

**按字符串键的全局注册表**（这是本次最硬的一条，直接对应「纹理按路径共享」）：

| 类型 | 地址 |
|---|---|
| `TSHashTable<TEXTUREHASHNODE, HASHKEY_STR>` | `0x6fb7bf48` |
| `TSExplicitList<TEXTUREHASHNODE, ...>` | `0x6fb7bd48` |
| `TSHashTable<SIMPLETEXTUREREGHASH, HASHKEY_STR>` | `0x6fb7dae8` |
| `TSExplicitList<SIMPLETEXTUREREGHASH, ...>` | `0x6fb7d9d0` |
| `TSHashObjectChunk<CModelHash, HASHKEY_STRI>` | `0x6fb80008` |
| `TSExplicitList<CModelHash, ...>` / `<CModelNameHash, ...>` | `0x6fb800a8` / `0x6fb800e4` |

**判定**：原版的资产身份是**字符串路径**，且纹理、简单纹理、模型、模型名各有独立
哈希表；材质有 `CMaterialShared` 与 `CMaterial` 两级（共享模板 + 实例）。
这条坐实了开发文档「禁止以动画帧/实体 id 作为资源键」「同一 BLP 只上传一次」的
方向不是我们的发明，而是原版的既有结构。

## 4. Geoset：数据对象 + 带统计的缓存（观察）

- 统计串：`Geoset Cache Statistics`（`0x6fa587f4`）、`Geoset cache    `（`0x6fa58d48`，
  引用点 `0x6f73121b` → `FUN_6f730a70`）、
  `Terrain geoset cache: %d del, %d load, mem - %d used / %d alloc (%.1f%%)`（`0x6fa591c0`）。
- `FUN_6f730a70` 伪代码：按 `+0xe0` 计数遍历、条目步长 `0x1c`——缓存条目表。
- geoset 构造 `FUN_6f131320`（`0x6f131320`，由 `HGEOSET` 引用点
  `0x6f126258/0x6f126386/0x6f131354/0x6f131a6c/0x6f1325e4/0x6f132636/0x6f13b978/0x6f13be88`
  定位）：
  - `FUN_6f04d150(0,"HGEOSET",0xfffffffe)` 分配句柄对象，写 `CGeoset::vftable`；
  - 同法分配 `HGEOSETDATA` → `FUN_6f1216a0` 构造数据对象；
  - 累加 `+0xdc`（顶点数）、`+0xf0`（索引数）、`+0xfc`（第三缓冲）；
  - 容量增长走 2 的幂对齐（`FUN_6f135990`，>0x80 时步长 0x80）——**容量是复用缓冲，
    不是每次重建**。

**判定**：原版缓存的是**顶点/索引数据本体**（按内存 used/alloc 统计、有 del/load
计数、有句柄池上限）。它**从不缓存「渲染出来的像素」**。这是当前 impostor 方案
最本质的偏离：我们缓存的是每（模型×动作×帧×朝向）的 256² RGBA 位图，
原版缓存的是一份几何。

## 5. 材质语义：MDX 字段名逐项在册（观察）

引擎内保留的 MDX 字段名字符串（解析用）：

`FilterMode` `0x6fa64f20`、`TwoSided` `0x6fa65420`、`AlphaKey` `0x6fa64d18`、
`Unshaded` `0x6fa65448`、`NoDepthTest` `0x6fa650e0`、`ReplaceableId` `0x6fa65278`、
`GeosetAnimId` `0x6fa64f58`、`NumBones` `0x6fa65124`、`NumGeosets` `0x6fa6513c`、
`NumGeosetAnims` `0x6fa65148`。

另有状态名大写表：`ALPHAKEY` `0x6f95806c`（引用 `0x6f07cdff` / `0x6f07e3af` /
`0x6f08a6f5` / `0x6f08a746`，其中 `FUN_6f07c990` 用 `Ordinal_508(...,"ALPHAKEY",...)`
做枚举解析）、`NODEPTHTEST` `0x6f956bbc`。

**判定**：材质层语义（过滤模式、双面、AlphaKey、无光照、无深度测试、纹理替换）
是引擎一等公民，逐层映射到管线状态。开发文档的「FilterMode/Alpha/双面/UV 动画
分别可验证」验收项由此有据。

## 6. 两处纠正与两处残余

### 纠正一：原版没有「远距离 LOD」

`\bLOD\b|LodLevel|level of detail` 全域仅 1 命中，且是无关的调试格式串
（`lmg[%s] ldl[%s] lor[%s] lod[%s]...`，`0x6f961628`）。MDX 格式本身也无 LOD 块。

→ v1 §1「远距离对象使用明确的 LOD」是**我们的设计选择**，
不是原版行为，须改标「实现自由度」。

### 纠正二：原版 3D 单位层不是 billboard

`Sprite` 族串全部落在 UI/2D 层：`SPRITE`（`0x6f957d50`）、`HSPRITEBASE/MINI/UBER`
（`0x6f964948/954/960`）、`CSpriteFrame.cpp`（`0x6f95a9b8`）、
`CursorSprite`/`StatusBarSprite`。`Billboard` 检索 0 命中。

→ 当前 impostor「把单位画成 billboard 贴图」在原版对应物里**不存在**。
它只能作为兼容降级路径，不能作为 3D 单位实现——v2 §1 已据此把 impostor
降为「仅兼容降级」，本次为其提供了证据。

### 残余一（Q7-c）：固定管线的精确状态组合

MDX `FilterMode` 0–6 → D3D `SetRenderState`/`SetTextureStageState` 的具体取值
（`D3DTOP_*`、`D3DBLEND_*`、`D3DALPHATEST`）尚未逐项取出。需在状态设置函数族
（`0x6f07c000–0x6f08b000` 区间，`ALPHAKEY` 引用点所在）做一次定向反编译，
把每个分支的立即数抄成表。**用途**：逐项像素比对时的权威尺子。
**优先级**：P2——不影响动工，影响验收细节。

### 残余二（Q7-d）：蒙皮发生在 CPU 还是固定管线顶点混合

- 观察：存在 `CCustomSkinData`（名字即「自定义蒙皮」），`NumBones` 在册；
- 未验：draw 前的 `SetFVF` 是否含 `D3DFVF_LASTBETA_UBYTE4`（索引顶点混合），
  或顶点是否在 CPU 算好后写入动态缓冲。

**为什么没闭合**：设备方法全走 COM vtable（无导入名），定位 draw 需先拿到设备
全局指针再 `xrefs` 出全部使用者，本次未完成该跳。
**影响**：只影响「我们第一阶段用 CPU 蒙皮还是直接上 GPU skinning」的性价比判断，
不影响架构结论——两种情形下**原版都不生成贴图**。

## 结论

原版渲染路径的架构事实（全部有地址）：

1. D3D9 固定功能管线，无 shader；
2. Gx 抽象层（`CGxMesh`/`CGxD3dMesh`）隔离后端；
3. 资产身份 = **字符串路径**，纹理/模型/材质各有全局哈希表，材质分共享与实例两级；
4. geoset 是**独立的数据对象**，进**按内存计容的缓存**（del/load 统计、固定上限句柄池），
   缓存内容是**几何**，永不缓存像素；
5. 材质层语义（FilterMode/TwoSided/AlphaKey/Unshaded/NoDepthTest/ReplaceableId）
   逐项映射到管线状态；
6. 没有 LOD，没有 3D billboard 单位层。

对照当前实现（`crates/w3render/src/scene/model/impostor.rs`：每键 256² CPU 软光栅 +
`Assets<Image>` 上传 + `billboard_mats` 只增不减），**偏离的不只是性能，是资产模型**：
我们把「几何缓存」换成了「像素缓存」，键空间因此必然爆炸。

因此 `CLIENT_RENDER_PARITY.md` 的路线**方向正确**。v2 已按本 ADR 修正三处：
GPU skinning 与 LOD 改标「实现自由度」，一期 CPU 蒙皮降为「可选过渡」——
三项均不再计入原版等价验收。

## 复现

```bash
node D:/tools/rea-snapshots/rea-job.mjs --status
node D:/tools/rea-snapshots/rea-job.mjs --calls='[
 {"tool":"search_strings","args":{"pattern":"d3d9|Direct3DCreate","mode":"regex"}},
 {"tool":"batch_decompile","args":{"addresses":["0x6f0ec530"]}}]'
```

证据落盘：`D:\tools\rea-snapshots\spool\out-2026110909*.json`（本轮 12 份）。

## 与既有文档

- [ADR-0015](0015-targeted-re-evidence-channel.md)：通道与成本纪律；
- [CLIENT_LAG_INVESTIGATION.md](../CLIENT_LAG_INVESTIGATION.md)：现象与实测（本 ADR 回答其 §9 路线选型）；
- [CLIENT_RENDER_PARITY.md](../CLIENT_RENDER_PARITY.md)：开发基线，按本 ADR §6 修订。
