# 美术 / 3D 渲染线（轨道⑧）开发计划

日期：2026-11-04 ｜ 配套：[ROADMAP.md](ROADMAP.md)（主线 M5/M6）、
[PARALLEL.md](PARALLEL.md)（占用登记）、ARCHITECTURE.md §5.1（资产层）、
[ADR-0002](adr/0002-terrain-bake-procedural-first.md)（地形美术双层纪律）

**一句话**：把客户端从「图标精灵 + 烘焙地形」升级为「MDX 模型 + 骨骼动画 +
3D 地形」，全部美术取自用户安装的 War3，且**不改动 M5 的任何在途代码路径**。

**前提判断（已定，不再讨论）**：渲染不需要位级一致（ARCHITECTURE §2 关键洞察），
所以本线是纯增量工程，不承担确定性义务；信息分发必须位级受控，所以**动画/序列的
触发时机必须来自服务器**（见 §5）。

---

## 0. 为什么这条线能独立跑

依赖图事实（2026-11-04 实测）：

- `w3render` 正常依赖只有 `w3proto` + `w3formats`（dev 侧才拉 `w3mpq`/`w3map`），
  `cargo tree -p w3render` 里没有 `w3sim`/`w3server`
- `w3game` 走 `w3net { default-features = false }` 取客户端网络，同样不链接模拟核心
- M5 在途文件面是 `w3sim` / `w3server` / `w3jassvm` / `w3bridge` / `w3objdata`
  —— 与本线新增文件面**不相交**

本线与主线只有三处物理相连，全部列在 §5（EntityState、GameEvent、objdata 美术字段），
其余是自己的新 crate + 新文件。

## 1. 目标与非目标

**目标**
- 观感接近原版：单位/建筑/装饰物是真 MDX 模型，有骨骼动画、队伍色、粒子
- 资产 100% 来自用户安装目录（不分发、不入库，沿用现有 `--game` 约定）
- 缺资产降级：缺模型/保护图/残缺安装时回退到当前图标精灵，
  **美术是增益不是门槛**（ADR-0002 纪律原样延续）

**非目标**
- 位级像素一致（不需要，也不划算）
- 现代 PBR 重制（原版是 2002 年固定管线，不做材质升级）
- 自带美术资源（版权红线）
- 首期不做 `.fdf` UI（与 M7 合流，见 R6）

## 2. 现状盘点（2026-11-04）

| 层 | 现状 | 结论 |
|---|---|---|
| 地表贴图 | `w3formats::blp`（JPEG / 调色板变体）+ `terrain_art` 变体库 + 四角混合 | 可复用 |
| 悬崖 / 坡道 | 只有高度光影与坡度明暗，无立面网格 | 需 3D 网格 |
| 装饰物 | `w3formats::doo` 已解析摆放数据，无模型可画 | 等 MDX |
| 单位 | `Camera2d` + `Sprite`；图标来自 `art.rs` 的 (类别 × 阵营) 表 | 需换 3D |
| 骨骼动画 | 无（MDX 完全未解析） | 从零 |
| 粒子 / 飘带 | `PRE2` / `RIBB` 未解析 | 从零 |
| 对象数据 | `w3objdata::units` 明确「不加载模型」，FIELDS 无美术字段 | 需加 `umdl` |
| 协议 | `w3proto::EntityState` 19 B，无动作/朝向 | 需加 2–3 B |
| Bevy 特性 | 只开 sprite 管线，无 `bevy_pbr` | 需加（藏 `window` 后） |

## 2.5 资产面清单与「1:1」口径

**不做任何替代美术。** 画面里每一个模型、每一张贴图都来自用户安装目录的 MPQ。
这不只是版权边界（资产不入库、不分发、运行时按 `--game` 读），更是**目标本身**的
要求：2002 年暴雪那套手绘资产是"像 War3"的信息源，程序化重绘任何一处，
等于主动放弃 1:1 而去追求一个"风格相近的另一款游戏"。

实测本机 1.27 经典版安装目录（4 个 MPQ，合计 9 726 个美术文件）：

| 类别 | 数量 | 主要分布 |
|---|---|---|
| `.mdx` 模型 | 3 332 | Doodads 1 799 ／ Units 1 130 ／ Abilities 546 ／ Buildings 329 ／ SharedModels 33 |
| `.blp` 贴图 | 6 394 | ReplaceableTextures 3 254 ／ UI 1 745 ／ Textures 754 ／ TerrainArt 161 ／ Environment 51 |
| `.fdf` 界面 | 168 | 与 M7 合流（R6） |
| `.ttf` 字体 | 2 | UI 字体，R6 |

**覆盖率体检**（两把尺子同一口径：全量跑、失败点名，可当门禁）：

- `w3cli mdx scan`：`units\` 下 **743/743 解析成功**，0 失败、全 v800、6 s
- `w3cli blp scan`：**6 394/6 394 解码成功**，0 失败；JPEG 变体 5 033 + 调色板 1 361；
  带透明像素 2 975 张（46.5%）；mip 1–10 级；55 s

这条实测顺手钉死两个判断：

1. **经典版 1:1 不需要 DXT**——1.27 的贴图全是 BLP1（JPEG / 调色板两种存储），
   当前 `w3formats::blp` 已全覆盖；DXT 只出现在重制版资产里（非本期目标）
2. **贴图不是瓶颈**——解码层已全绿，剩下的工作量全在"模型 + 管线"上

**「1:1」的可验收口径**（写清楚，才不会被这句话拖着走）：

| 档 | 内容 | 是否做 |
|---|---|---|
| **A 资产级一致** | 模型/贴图/UI 全是原文件；几何、UV、骨骼层级、材质层参数一一对应 | ✅ 本线目标 |
| **B 管线级近似** | 混合精度、gamma、采样滤波、光照公式的实现细节与原版有微差：观感一致，像素不逐位相同 | ✅ 接受 |
| **C 像素级一致** | 逐像素比对原版截图 | ❌ 不做（ARCHITECTURE §2：渲染不承担位级义务） |

**资产解决"是什么"，管线解决"看起来像不像"**——以下七项没有一项能靠资产白送，
正是本文档的主体工程量：

1. 材质两层语义：filter mode（None/Transparent/Blend/Additive/Modulate/AddAlpha）+ 双面 + alpha test 阈值
2. 顶点光照与 per-material ambient/diffuse
3. 队伍色：`ReplaceableTextures\TeamColor` 乘算（模型里只存 ID，颜色是运行时注入的）
4. 地形：四角混合 + 悬崖立面模型（`TerrainArt\Cliff*`）+ 水面
5. 相机：原版俯角/视距/无滚转（自由轨道相机第一眼就不像 War3）
6. 战争迷雾两次着色：未探索全黑、已探索变暗——"像不像 War3"有一半在这一层
7. 序列时间轴与过渡：动画插值在客户端，但**切换时机来自服务器**（§5）

## 3. 架构落位

```
w3assets（新，纯字节解析，仅客户端）
  ├─ mdx/  chunk 树 · 节点与关键帧 · geoset · 材质 · 序列 · 发射器
  └─ (依赖 w3formats::blp，不搬、不重复实现)
        ▲
        │ 解好的 Model/Texture
w3render/model（新，w3render 内平行模块）
  └─ mesh 构建 · 材质语义 · 骨骼求值 · 相机（3D 正交/透视）· 图元
        ▲
w3cli/src/mdx.rs（新命令）—— MPQ 抽取仍在 CLI 层
```

**三条硬纪律**

1. **`w3assets` 不依赖 `w3mpq`**：只吃 `&[u8]`，保持「渲染侧不碰 MPQ，抽取在
   w3cli」的既有约定（ARCHITECTURE §5.1）。好处是合成语料即可单测，真语料走
   `w3cli` e2e。
2. **不搬 `w3formats::blp`**：它是 M5 也会碰的公共文件，搬 crate = 无谓的跨轨冲突。
3. **`Scene` 只加不删**：3D 图元走平行的 `scene::model`，现有 sprite 路径与
   像素断言原样保留，直到 3D 路径能完整替代（M5 DoD 不能被本线拖住）。

## 4. 里程碑（一刀一提交，验收可自动化）

| 编号 | 内容 | 文件面 | 验收 |
|---|---|---|---|
| **R0** | `w3assets` crate 骨架：版本识别 + chunk 目录走读 + 统计 | `crates/w3assets/**`、根 `Cargo.toml`(+1)、`w3cli/src/{cli,mdx}.rs` | ✅ **已落（2026-11-04）**：`w3cli mdx scan` 对 testdata 安装目录 **743/743 个模型零失败**（全 v800，6 s）；fuzz 靶两件（变异 150 轮 + 截断 24 段）进 `w3fuzz`。**语料推翻一处假设**：版本号在 `VERS` chunk 载荷里、头只有 4 字节 magic——按"头里带版本"实现时 200 个真模型 198 个失败，正好被这道闸抓住 |
| **R1** | 静帧几何：geoset（顶点/法线/UV/矩阵组）+ 材质层（贴图路径/blend/双面）+ BLP 采样 → 无头软件光栅出 PNG | `w3assets/mdx/{geoset,material}.rs`、`w3render/src/model/**`、`w3cli/src/mdx.rs` | ✅ **已落（2026-11-04）**：`w3cli mdx render` 出 PNG；全量 3 286 个模型解析零失败（GEOS+MTLS 全部吃下）；`w3render` 40 个真模型出图断言（三角形>0、画面非空、包围盒在框内）全绿。**语料又抓出四处格式陷阱**，见下方 R1 实测 |
| **R2** | 骨骼与序列：节点层级 + `KGTR/KGRT/KGSC` 关键帧 + 序列时间轴（Stand 循环） | `w3assets/src/mdx/node.rs`、`w3render/src/model/pose.rs`、`w3cli/src/mdx.rs` | ✅ **已落（2026-11-04）**：`w3cli mdx render --sequence <名> --time <0..1>` 出动画帧；全量 **3 286/3 286** 模型含骨骼解析零失败（15 s）；`w3render` 真语料断言「骨骼位移在模型尺度内 + 同帧两次采样逐位相同」。**语料抓出两条致命口径**，见下方 R2 实测 |
| **R2.5** | 模型内可见性动画：`GEOA`（整块透明度/染色）+ 材质层 `KMTF`/`KMTA` + 节点旗标位序校对 | `w3assets/mdx/{geoset_anim,track}.rs`、`w3assets/mdx/material.rs`、`w3render/src/model/**`、`w3cli/src/mdx.rs` | ✅ **已落（2026-11-04）**：血渍贴花/死亡换装只在对应序列出现；全量 **3 286/3 286** 仍零失败（带 GEOA 1 425 个、带层动画 643 个）；真语料断言「沿序列扫一遍，可见块数出现过两种取值」 |
| **R3** | 单位进画面：`scene::model` 图元 + objdata `umdl` + 服务器动作码 | `w3render/src/scene/model/**`、`w3objdata/src/units.rs`(FIELDS)、`w3proto/src/entity.rs` | 窗口内英雄用真模型 + Stand/Walk 切换；**现有 sprite 测试与像素断言全绿不变** |
| **R4** | 地形 3D + 悬崖 + 装饰物 | `w3render/src/terrain/mesh.rs`、`w3assets` 无改动 | DotA 真图 3D 地形出图、相机可俯仰；悬崖立面不穿插 |
| **R5** | 粒子 / 飘带 / 事件对象 | `w3assets/mdx/{particle,ribbon}.rs`、`w3render/src/model/fx.rs` | 攻击命中特效由服务器事件触发（不是客户端自播） |
| **R6** | `.fdf` UI | — | 与 M7 生态批合流，本线不排期 |

**R0–R2 完全不依赖主线**，今天就能开工；R3 起需要 §5 的契约落定。

**R0 实测结论（2026-11-04）**——把"解析器能不能吃真资产"这件事钉死了：
安装目录 `units\` 下 **743 个 `.mdx` 全部解析成功**（0 失败、0 尾部残余，全部 v800，
6 s 内跑完），每份都有 SEQS 与 TEXS；序列名分布（Death 390 / Walk 346 / Stand 280…）
说明 SEQS 记录长 132 B 的口径正确。**唯一被推翻的假设是头部布局**：War3 模型是
`MDLX`(4 B) + chunk 流，版本号在 `VERS` 载荷里，头里没有 version 字段——这条
如果只靠合成语料，会一路错到 R2 才发现。

**R1 实测结论（2026-11-04）**——自描述结构比"照文档背字段序"可靠得多：

1. **`size` 含自身 4 字节**：GEOS 的每个 geoset、MTLS 的每个材质与每层都是
   `[u32 size][字段…]`，`size` 把 size 自己也数进去。按"不含自身"实现时，
   Footman 的 5 个 geoset 会在第一个结束后错开 4 字节，把顶点坐标当 size 读。
2. **`UVAS` 没有载荷**：它只声明"有几套 UV"，数据全在紧随其后的 `UVBS`。
   按"有一份 u32 数组"去跳会正好错开 4 字节——这条让 Footman 的 UV 读成乱码。
3. **`PCNT` 记的是索引个数、不是三角面个数**：Footman 首网格 `PCNT=864`
   而 `PVTX` 也是 864（288 个三角面）。按三角面校验会得到 864×3≠864 的假故障。
4. **队伍辉光在 `Textures\TeamGlowXX.blp`**，不在 `ReplaceableTextures\TeamGlow\`；
   而队伍色在 `ReplaceableTextures\TeamColor\TeamColorXX.blp`。两者路径不同源。

另外一条渲染侧的经验：**没有可解析贴图的材质层必须整层跳过**，不能画白。
战3 里这类层通常是队伍辉光或运行时注入的可替换贴图，画白会把整个模型糊掉
（大法师的 163×149 辉光面片就是活例）。

**R2 实测结论（2026-11-04）**——两条都会让模型"炸成几根针"，且都不会报错：

1. **节点是自描述的**：`[u32 size][name 80][objectId][parentId][flags][tracks…]`，
   `size` 含自身、覆盖到轨道结束；`BONE` 在这之后**还有** `geosetId` /
   `geosetAnimationId` 两个 `i32`（**不计入 size**），`HELP` 没有。按"不含尾 8 字节"
   实现时第一个骨骼之后就错位。
2. **轨道头固定 16 字节**：`tag` + `count` + `interpolationType` + `globalSeqId`。
   `interpolationType` **v800 就有**，不是 v900 才加的——按"只有 v900 才有"实现会
   每条轨道错开 4 字节。
3. **Hermite 的 inTan/outTan 是归一化系数，不乘帧间隔**。按"每秒导数"实现再乘
   毫秒 dt（≈200）会把位移放大两个数量级：大法师的骨骼飞到 `(432, 0, 1306)`，
   出图只剩几根针。这条**只能靠"骨骼位移是否在模型尺度内"这种量纲断言抓住**，
   肉眼看 PNG 很难立刻判断"多大算大"。
4. **`matrix index` 是 `BONE` 数组下标**（不含 `HELP`）。Footman 的索引值域
   0..24 正好等于它的 25 个骨骼，而节点表里 25..39 是 `HELP`（`Bone_Root` 等）。
   按"全局节点下标"实现会把顶点绑到错误的骨骼上。

另外两条观察，留给 R3：**骨骼的 `parent` 可以指向 `HELP`**（Footman 的装备挂点
`Mesh09` 挂在腿骨下、pivot 却在胸高），所以挂点会随腿动——这是模型自带的数据，
不是解析错；以及**序列区间内没有关键帧时夹到最近帧**（`Bone_Root` 的旋转从
12500 ms 才开始，Stand 区间内只有这一帧，行为等于"保持"）。

**R2.5 实测结论（2026-11-04）**——模型内的"时间"不止骨骼，还有三处，坑集中在语义：

1. **`GEOA` 的 `size` 含自身、`geosetId` 在 `size` 内**（与 `BONE` 的尾部字段相反）：
   `[u32 size][f32 alpha][u32 flags][r g b][i32 geosetId][KGAO/KGAC…]`，最短 28 字节。
   3093 条实测里 `geosetId` 全部落在 `0..geosets.len()`——按"不含自身"解会整体错 4 字节。
   反查要按 `geosetId`、不能按下标：条目顺序不保证与 GEOS 一致。
2. **轨道的时间范围外必须回静态值，不能夹端点**。这条是本刀最贵的一课：Knight 的
   alpha 轨覆盖 `29700..176667ms`（Death/Decay 段），若沿用骨骼的"越界夹端点"，
   Stand 一帧就会把**整匹马判成不可见**（第一版出图：`网格 0 / 三角形 0`）。
   两种语义因此并存：`Track::eval`（骨骼用，夹端点）与 `Track::eval_in_range`
   （GEOA / 层动画用，范围外返回 `None` → 静态值）。
3. **层轨道的位置不能按固定偏移读**：v800 的层头 28 字节后直接是 `KMTF`/`KMTA`，
   而 v900+ 在头与轨道之间还夹 emissive/fresnel（实测层 size 从 28 到 140+）。
   做法是找四字符 tag 再按轨道格式顺序解，找不到就当"这层没有动画"。
   语料里带层轨道的是 **407 个模型，tag 偏移恒为 28**——但写死 28 会在 v900 上错。
4. **`GEOA.flags` 不解**：只有 0/1/2/3 四个值，`0x2` 与"颜色字段非白"相关但不充要
   （461 条非白 / 122 条白）。渲染侧根本不需要它——**白色就是恒等元**，颜色字段
   恒当乘法调制用，语义自动成立。这是"不解不确定的旗标、找恒成立的等价式"的一例。
5. **节点 `flags` 的位序被真语料纠正**：`0x2`（不继承旋转）出现 2349 次、`0x4`
   （不继承缩放）只有个位数——之前写反了。`0x8 = Billboarded` 的铁证是名字：
   带这一位的节点在特效模型里清一色 `Plane04` / `Box02`。`0x100` 在 77% 的节点上
   置位、名字上分辨不出共性，语义未知，**原样保留且不参与任何逻辑**。

## 5. 三处共享缝（改动必须两边一起提）

| 缝 | 位置 | 谁定 | 需要时点 | 预算 |
|---|---|---|---|---|
| **动作码 + 朝向** | `w3proto/src/entity.rs`（`EntityState` 19 B） | 协议/模拟线（M5 波次② 客户端刀） | R3 前 | +2~3 B/条，增量快照只编变化实体，对 ~8 kbps 基线影响约 10% |
| **事件族语义** | `w3proto::GameEvent` + `w3sim` 事件点 | 模拟线（3.11c 起已在扩） | R3 前 | 零新字节（复用现有事件） |
| **模型路径字段** | `w3objdata/src/units.rs` `FIELDS`（`umdl` 等） | 轨道④ 对象数据线 | R3 前 | 一个 4CC + 一个 test 列 |

**关于动作码的立场**：客户端**不能**自己推「这个单位现在该放哪个动作」——那是推演
状态，会把反开图的地基挖开一角。所以动作码由服务器下发。表现层保留的自由度只有：
走路动画按速度自驱、攻击动画由事件触发、插值随便做（§5.6 表观预测的精神）。

**不要**让渲染线自己造影子协议：字段进 `EntityState` 而不是旁路。

## 6. 验收与门禁

- **无头优先**：R1/R2 的验收全部在 `cargo test -p w3assets`（零 GPU、零窗口）里跑；
  像素断言用现有软件光栅（`w3render::raster`）
- **真语料**：`w3cli` e2e 走 `--game <安装目录>`，与 `art.rs` 共用 `open_cascade`；
  新增资产必修必跑 `mdx scan` / `blp scan`（零失败是硬门槛，不许用 `--limit` 敷衍最终验收）
- **体量门禁**：`w3assets` 按 chunk 域拆文件（chunk / nodes / keyframes / geoset /
  material / sequence / particle / ribbon），**不进** `file_size_limit.rs` 豁免表
- **CI 时间**：3D 特性继续藏在 `w3render` 的 `window` feature 后，headless 默认构建
  不拉 `bevy_pbr`；`cargo test --workspace` 的耗时不因本线上升
- **测试圈定**：占用表有他人活刀时只跑 `-p w3assets` / `-p w3render`

## 7. 风险

| 风险 | 影响 | 缓解 |
|---|---|---|
| MDX 脏细节（版本差异、未知 chunk、材质组合） | 工期不可预测 | 先锁「能出可辨认画面」，再逐模型精修；真语料清单驱动，用统计看覆盖率而非单模型完美 |
| 材质语义对不齐（队伍色、additive、alpha test） | 观感差一截 | 以 mdx-m3-viewer 为事实标准对照实现，不靠猜 |
| DXT / BLP2 变体（Reforged 类资产） | 贴图解不出 | 按 §5.1：直接上传 BC 压缩纹理不解 CPU；经典 1.26 资产以 BLP1 JPEG/调色板为主，非阻塞 |
| draw call（数百单位） | 帧率 | 按材质 + 贴图分组合批；2002 年的三角形量级不是 GPU 压力，是提交开销 |
| 与 M5 验收撞车 | 客户端 DoD 被拖 | `Scene` 只加不删 + 运行时开关，sprite 路径保底 |
| 版权 | 无法分发 | 资产不入库、只读用户目录（现有约定） |

## 8. 认领检查清单

1. 读本文 §5，确认本次改动是否动到三处共享缝——动则先与对应轨道对齐时点
2. 在 PARALLEL.md 占用表登记（轨道⑧），写清文件面
3. `git diff` 确认要碰的共享文件（根 `Cargo.toml`、`w3cli/src/cli.rs`、
   `w3objdata/src/units.rs`）无他人未提交改动
4. 只 `git add` 明确文件；R 系列每刀单独提交，提交信息注明「轨道⑧ R<n>」
5. 刀落即回写本文状态列与 ROADMAP 对应行

## 9. 参考资料

- `mdx-m3-viewer`（TS）—— MDX 全量渲染的事实标准实现，材质/动画对照首选
- `WarsmashModdingCore`（Java）—— 同类复刻，验证「自研渲染 + 原版资产」路线
- `HiveWE` —— 地形/悬崖与变体映射的逆向来源（ADR-0002 补记二已引用）
- Hive Workshop 模型/材质规范 —— chunk 语义与 filter mode 取值
