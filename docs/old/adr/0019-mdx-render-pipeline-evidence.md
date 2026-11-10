# ADR-0019：原版 MDX 渲染管线定点逆向（REA 定案）

> **2026-11-10 证据复核**：见 [ADR-0021](0021-client-contract-revalidation.md)。
> 设备状态缓存、混合/alpha test 与三表数值复核通过；MDX→设备模式映射仍未闭合。
> 本文「没有 shader/LOD」「不存在 billboard」等由字符串未命中推出的绝对结论
> 证据不足，改列未决；设备表不能直接作为 MDX 枚举表。当前重写范围与验收
> 以 ADR-0020 / CLIENT_REWRITE 为准，不能据本档禁止 GPU 蒙皮等实现选型。

日期：2026-11-09 ｜ 状态：**架构级定案 + 状态层定案**（Q7-c 已结案见 §7，
仅余 Q7-d 一项待验，见 §8）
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

## 6. 两处纠正与残余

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

### 残余一（Q7-c）：已结案

见 §7。原计划「在状态设置函数族反编译抄立即数」已执行完毕，结论比预期更硬——
不是抄分支立即数，而是直接拿到了三张**按图层过滤模式索引的常量表**。

### 残余二（Q7-d）：见 §8

## 7. 状态层定案（Q7-c 结案）

### 7.1 通道与方法（本轮新增两件工具）

上一轮卡在「设备方法全走 COM vtable，无导入名」。本轮换了三条路互补：

| 手段 | 做法 | 产出 |
|---|---|---|
| `read_bytes` | 桥支持按 VA 读内存（单次上限 1 KB），用于读常量表 | 三张状态表原值 |
| 本地机器码扫描 | `Game.dll` 就在 `testdata/`，**不必走桥**；`scan_d3d.py` 按 vtable 槽位偏移扫 `.text` | 全部设备调用点 |
| `__FILE__` 指纹 | 搜 `\.cpp$` 得到 **267 条源码路径**，等于一张源码树地图 | 模块级定位 |

第三条是本轮最有效的一招，值得记进方法论：release 版虽无符号，但
`operator new(size, file, line, ...)` 的首参把 **`CGxDeviceD3d\CGxD3dPrim.cpp`
这类源码路径**留在了 `.rdata` 里。`xrefs` 一条路径串即可圈出整模块函数。
（同法得到 `CGxDevice\CGxDevice.cpp` `0x6f95d7ec`、`CGxDeviceD3d\CGxDeviceD3d.cpp`
`0x6f95d93c`、`CGxDeviceOpenGL\CGxOglPrim.cpp` `0x6f95ff34` 等。）

### 7.2 设备是抽象的，D3D9 只是一个后端（观察）

RTTI 里并存 `.?AVCGxDevice@@` `0x6fb7e45c`、`.?AVCGxDeviceD3d@@` `0x6fb7e48c`、
`.?AVCGxDeviceOpenGl@@` `0x6fb7e4a8`，且两套后端各有独立 `.cpp`
（`CGxD3dPrim.cpp` / `CGxOglPrim.cpp`、`CGxD3dScene.cpp` / `CGxOglScene.cpp`）。

→ 原版对齐的粒度是 **`CGxDevice` 抽象状态机**，不是「一串 D3D9 调用」。
对 Bevy 移植的含义：我们要复现的是**状态语义**（混合因子、alpha 测试、双面、
深度），不是 D3D 具体 API。

### 7.3 状态缓存器（观察）

`FUN_6f0ef3a0(type, state, value)` @ `0x6f0ef3a0`：

- 在 `this+0x748` 起有一张 **256 槽 × 0xc 字节**的 `{type, state, value}` 表，
  哈希探测步长 `(state + 7) & 0xFF`；
- **命中且值相同则不调用后端**——原版对状态设置做了去重；
- `type == 0` → 调设备对象 `+0xE4` 槽（`SetRenderState(dev, state, value)`）；
  `type == 1` → 调 `+0x13C` 槽（单参，纹理阶段类）。

这条对开发文档有用：Bevy 的 `Material` 变体切换本身带 pipeline 缓存，
天然具备同等去重；但**不要每帧重建材质句柄**，否则等于废掉这层缓存。

### 7.4 材质状态 flush 链（观察）

`FUN_6f0ef910` @ `0x6f0ef910` 是设备每次提交前的状态 flush：

```text
FUN_6f0efb60   // 顶点色 / 光照材质
FUN_6f0efac0   // 雾：FOGTABLEMODE/FOGSTART/FOGEND/FOGDENSITY（0x23/0x24/0x25/0x26）+ FOGVERTEXMODE(0x8C)
FUN_6f0ef940   // 纹理阶段
FUN_6f0efe30   // ★ alpha 混合 + alpha 测试（本节核心）
FUN_6f0e54f0   // 收尾
```

### 7.5 混合 / alpha 测试：三张按模式索引的常量表（观察）

`FUN_6f0efe30` @ `0x6f0efe30` 反编译（节选，保留原始立即数）：

```c
switch (in_ECX[0x8a]) {                       // 与本节无关（模板/参考相关位）
  case 0: case 2: case 4: SetState(0, 0x91, 0); break;   // 0x91=145
  case 1: case 3: case 5: SetState(0, 0x91, 1); break;
}
SetState(0, 0x93, ...);                       // 0x93=147
...
if (in_ECX[0xe8] != 0) {                      // ★ 混合模式，0 = 关闭
    SetState(0, 0x1B /*ALPHABLENDENABLE*/, 1);
    SetState(0, 0x13 /*SRCBLEND*/,  *(int*)(0x6fb66cc8 + mode*4));
    SetState(0, 0x14 /*DESTBLEND*/, *(int*)(0x6fb66ce0 + mode*4));
    SetState(0, 0x0F /*ALPHATESTENABLE*/, 1);
    SetState(0, 0x19 /*ALPHAFUNC*/, 7);       // 7 = D3DCMP_GREATEREQUAL
    SetState(0, 0x18 /*ALPHAREF*/, *(int*)(0x6fb66618 + mode*4));
    return;
}
SetState(0, 0x1B, 0);                          // 模式 0：混合关
SetState(0, 0x0F, 0);                          //         alpha 测试也关
```

三张表原值（`read_bytes` 直读，单位 dword）：

| 索引 | SRCBLEND<br>`0x6fb66cc8` | DESTBLEND<br>`0x6fb66ce0` | ALPHAREF<br>`0x6fb66618` |
|---|---|---|---|
| 0 | 2 `ONE` | 1 `ZERO` | 255 `0xFF` |
| 1 | 5 `SRCALPHA` | 6 `INVSRCALPHA` | 192 `0xC0` |
| 2 | 5 `SRCALPHA` | 6 `INVSRCALPHA` | 4 |
| 3 | 5 `SRCALPHA` | 2 `ONE` | 4 |
| 4 | 9 `DESTCOLOR` | 1 `ZERO` | 4 |
| 5 | 9 `DESTCOLOR` | 3 `SRCCOLOR` | 4 |
| 6 | 1 `ZERO` | 1 `ZERO` | 32 `0x20` |

**注意 0x6fb66ce0 是两张表的接缝**：它既是 `DESTBLEND[0]`，也是 `SRCBLEND[6]`
（值同为 1）。`xrefs` 确认这三张表各只有一个读者，都在本函数内。

### 7.6 语义判定（推论）

把上表按混合结果反推（`src*S + dst*D`）：

| 索引 | 结果 | 对应 MDX `FilterMode` |
|---|---|---|
| 0 | 不混合，且 alpha 测试关 | `0 None` |
| 1 | `src*a + dst*(1-a)` | `1 Transparent`（alpha ref 192） |
| 2 | `src*a + dst*(1-a)` | `2 Blend`（alpha ref 4） |
| 3 | `src*a + dst` | `3 Additive` |
| 4 | `src*dst` | `5 Modulate` |
| 5 | `2*src*dst` | `6 Modulate2x` |
| 6 | `0`（黑） | — 哑槽 |

索引 1–5 与 MDX 语义**逐条吻合**（含 `Modulate2x = 2×src*dst` 这条不易猜对的）。
但索引 4/5 对应的是 MDX 的 **5/6**，说明存在一处**压缩**：`4 AddAlpha` 没有
独立槽位。同时索引 6 取值 `(ZERO, ZERO)` 会渲染成黑，不可能是有效模式。

→ **残余 Q7-c′**：MDX `FilterMode` → 设备混合模式索引的**映射函数**（在
`CLayer` / 材质装载侧）未闭合。两种可能：(a) `AddAlpha` 折叠进 `Additive`，
枚举压成 0–5；(b) 索引 6 有效而 `AddAlpha` 走别的分支。这题不影响动工
（`AddAlpha` 在实际地图材质层里占比很低），但**逐项像素比对时必须以本表为准，
不能按 MDX 字面 0–6 直映射**。

### 7.7 对开发文档的直接影响

1. **透明排序验收从定性升为逐项**：`CLIENT_RENDER_PARITY §6.1` 可按 §7.5 表
   逐模式比对（五组状态对 + alpha ref + 比较函数 `GREATEREQUAL`）。
2. **`AlphaKey` 不是「开个 alpha test」**：原版是 `ALPHAFUNC=GREATEREQUAL` +
   **按模式不同的 ALPHAREF**（Transparent 192 / 其余 4）。Bevy 侧
   `AlphaMode::Mask(threshold)` 的阈值必须按模式分开给，**统一 0.5 是错的**。
3. **`Modulate` / `Modulate2x` 在原版是 alpha blend 的 DESTCOLOR 组合**，
   不是 Bevy `StandardMaterial` 的默认乘算——需要 `BlendState` 自定义。
4. **状态去重是原版既有行为**（§7.3），Bevy 侧别每帧重建材质。

## 8. 残余（仅一项，不阻塞动工）

### 残余 Q7-d：蒙皮发生在 CPU 还是固定管线索引顶点混合

- 观察：存在 `CCustomSkinData`（`0x6fb79fac`，名字即「自定义蒙皮」），`NumBones` 在册；
- 未验：draw 前 `SetFVF` 是否含 `D3DFVF_LASTBETA_UBYTE4`（索引顶点混合），
  或顶点在 CPU 算好后写入动态缓冲。
- 卡点：设备方法全走 COM vtable，本轮虽已拿到 vtable 槽位语义（`0xE0/0xE4`
  = `SetRenderState`/`GetRenderState`，`0x144` = `DrawIndexedPrimitive`），
  但 D3D9 设备的**对象实例**尚未定位，无法把 `SetFVF` 与具体绘制串起来。
- **影响**：只影响「一期用 CPU 蒙皮还是直接上 GPU skinning」的性价比判断；
  两种情形下原版都不生成贴图，架构结论不变。



## 结论

原版渲染路径的架构事实（全部有地址）：

1. D3D9 固定功能管线，无 shader；
2. Gx 抽象层（`CGxMesh`/`CGxD3dMesh`）隔离后端；
3. 资产身份 = **字符串路径**，纹理/模型/材质各有全局哈希表，材质分共享与实例两级；
4. geoset 是**独立的数据对象**，进**按内存计容的缓存**（del/load 统计、固定上限句柄池），
   缓存内容是**几何**，永不缓存像素；
5. 材质层语义（FilterMode/TwoSided/AlphaKey/Unshaded/NoDepthTest/ReplaceableId）
   逐项映射到管线状态，**且已取到精确取值**（§7.5 三张常量表）；
6. 没有 LOD，没有 3D billboard 单位层；
7. 设备层带 **256 槽状态去重缓存**，状态 flush 按「光照 → 雾 → 纹理阶段 → alpha」顺序提交。

对照当前实现（`crates/w3render/src/scene/model/impostor.rs`：每键 256² CPU 软光栅 +
`Assets<Image>` 上传 + `billboard_mats` 只增不减），**偏离的不只是性能，是资产模型**：
我们把「几何缓存」换成了「像素缓存」，键空间因此必然爆炸。

因此 `CLIENT_RENDER_PARITY.md` 的路线**方向正确**。v2 已按本 ADR 修正三处：
GPU skinning 与 LOD 改标「实现自由度」，一期 CPU 蒙皮降为「可选过渡」——
三项均不再计入原版等价验收。Q7-c 结案后，§6.1「透明排序」从定性升为逐项比对。

## 复现

```bash
node D:/tools/rea-snapshots/rea-job.mjs --status

# Q7-c 主链：状态 flush → 混合表
node D:/tools/rea-snapshots/rea-job.mjs --calls='[
 {"tool":"search_strings","args":{"pattern":"\\.cpp$","mode":"regex"}},
 {"tool":"xrefs","args":{"address":"0x6f0efe30"}},
 {"tool":"batch_decompile","args":{"addresses":["0x6f0efe30","0x6f0ef910","0x6f0ef3a0"]}}]'

# 常量表原值（桥单次上限 1 KB，分三次读）
node D:/tools/rea-snapshots/rea-job.mjs --calls='[
 {"tool":"read_bytes","args":{"address":"0x6fb66cc8","length":32}},
 {"tool":"read_bytes","args":{"address":"0x6fb66ce0","length":32}},
 {"tool":"read_bytes","args":{"address":"0x6fb66618","length":32}}]'
```

本地旁路脚本（不经桥，直读 `testdata/.../Game.dll`）：

| 脚本 | 用途 |
|---|---|
| `D:\tools\rea-snapshots\va.py` | VA → 字节 / 指针表转储（PE 段映射） |
| `D:\tools\rea-snapshots\scan_d3d.py` | 按 D3D9 vtable 槽位偏移扫 `.text`，列全部设备调用点 |
| `D:\tools\rea-snapshots\scan_blend.py` | 按渲染状态立即数指纹（`push 0x13/0x14/0x1B`）定位混合设置点 |
| `D:\tools\rea-snapshots\scan_field.py` | 扫对象字段 `+disp` 的写入点（`mov [reg+disp], r/imm`） |

证据落盘：`D:\tools\rea-snapshots\spool\out-2026110909*.json`（两轮合计 30 份）。

## 与既有文档

- [ADR-0015](0015-targeted-re-evidence-channel.md)：通道与成本纪律；
- [CLIENT_LAG_INVESTIGATION.md](../CLIENT_LAG_INVESTIGATION.md)：现象与实测（本 ADR 回答其 §9 路线选型）；
- [CLIENT_RENDER_PARITY.md](../CLIENT_RENDER_PARITY.md)：开发基线，按本 ADR §6 修订。
