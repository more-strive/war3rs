# 世界渲染 w44 第④轮（W 窗·纯消费写码）：cliff/水面带装载链、装配与绘制

- 开工：2026-11-26。窗=主目录（分支 main），基点 HEAD=`89722cbd`==`origin/main`（fetch 后核）。
- 身份核对：War3.exe sha256 `487622df…7e0f2`、Game.dll sha256 `e04d1716…0c3a`（testdata 实测全同）。
- 纪律：公共记忆 `war3rs-window-common-prompt` 全读并照做；零 REA job、零 War3.exe 启动、零 attach。
- 文件面：新增 `crates/war3/src/render/terrain_model_load.rs`、`terrain_cliff_model.rs`、
  `evidence/parsers/e0300-w44d-geoset-table-probe.py`、`e0300-w44d-model-probe.py`、
  `crates/war3/tests/render_terrain_model_load.rs`；改 `render/mod.rs`（仅 mod 声明）、
  `render/terrain_cliff_types.rs`（仅内部函数可见性）、`render/terrain_geoset.rs`（仅注册表文案）、
  `model.rs`（仅对账直接补丁）、`bin/game_client/main.rs`（仅对局入口装配段）；
  账目档 `docs/evidence/e0300.md`、`docs/evidence/e0235.md`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、
  世界渲染台账。不碰 anima.rs/model3d.rs 混合管线段、menuflow/、world_runtime/。

## 目标

任务书五步：①装载链 ②装配 ③cliff 带 ④水面带 ⑤入口接线+注册表销案。
**任务书前提纠正（用户令，已核实成立）**：MDX 文件体读取面早在 E-0235 取证并落码
`src/model.rs`（`parse()` 928 行），本窗不新写第二套读取器，MDX 一律走 `model::parse`。

## 证据 ID

E-0300（增补二 H/增补三 J·K/增补四 L/增补五 R·S/增补六 O·Q/增补七 R·S·T）、
E-0235（事实③⑦⑧⑭⑮⑰⑲⑳㉑㉒㉓、刀1/刀2/刀12）、E-0268 面①②、E-0282、E-0290（6f736c20 判读）。
在档 raw 回读（零新 job）：e235f/e235i/e235q/e235r/e235ac/e235af/e235ak、e0300a/c/d/e/i/j/k/q/v、
w44b/w44d/w44e、ev-scene-chain b/c、e0249s/e0249t、e0252a/c/i/m。

## 第一步：对账（零码）——E-0300 文件体/装载编排条目 × E-0235 × model.rs

| # | E-0300 条目 | E-0235 出处 | model.rs 承载 | 结论 |
|---|---|---|---|---|
| 1 | 增补六 Q：池查重 `FUN_6f749130` | 事实⑰「前置门」+事实㉒②（池单例 0x6fbedf5c）；**本体 raw 首见 w44b** | 无 | 一致；本体为 E-0300 新增（非重叠） |
| 2 | 增补六 Q：装载链 `FUN_6f748610`→MDLHANDLER→`6f8193a0`→`6f748c90`→`6f749a00` | 事实⑰（1433B，asm e235ak）+事实⑲⑳ | 无 | 一致 |
| 3 | 增补六 Q：`FUN_6f748c90` vt+4 工厂插池 | 事实⑲（哈希表 GetOrInsert）+事实㉒③ | 无 | 一致 |
| 4 | 增补六 Q／增补七 R-a：vt0 含 MDLX 魔数（增补七勘正→`FUN_6f819a80`） | 事实③（`FUN_6f819a80`=二进制装载头，魔数 0x584c444d） | `parse()` 装载头 | 一致（勘正成立；E-0235 早在档） |
| 5 | 增补六 Q「缺段（唯一阻塞）=文件体读取器」／增补七 S·T「MDX 容器定稿」「①容器读取器②块表」 | 事实③（装载头+22 分派表+读原语族）+事实㉒（走查序与 `parse()` 全等） | `parse()`+`SectionTag` 22 臂 | **重叠**：二进制文件体 2026-11-15 已在库并落码；两处表述不成立 |
| 6 | 增补七 S：装载仲裁 `FUN_6f81ab30`（名尾改 'x'） | 事实⑧+三层装载刀（`glue::spritelayers::extension_probe`/`mdx_open_path`） | 无（消费在 glue::spritelayers） | 一致 |
| 7 | 增补七 S：块分发器 `FUN_6f81b330` 22 块 | 事实③ 分派表（地址逐一相同） | `SectionTag::from_u32` | 一致；「SDNS」笔误→勘正候选 |
| 8 | 增补七 S：TEXS `FUN_6f826800` | 事实③+刀1 | `Texture` | 一致 |
| 9 | 增补七 S：MTLS `6f828f30`/`6f828d40` | 事实⑧+刀2 | `parse_materials` | 一致；层缺省「+8=−1」微勘（raw：+8=0、+0x20=−1） |
| 10 | 增补七未决 1：`FUN_6f828c60` 层体域序 | 事实⑧「[len][5×u32][f32]（0x18）+KMTA/KMTF」，raw e235r/e235q×3 | `MaterialLayer` 六字段 | **销案**；回读钉文件序→内存 {+0x00,+0x04,+0x08 纹理 id,+0x24,+0x28,+0x44}；**model.rs 第 4/5 字段命名错位**→补丁 |
| 11 | 增补七 S：GEOS `6f82df10`/`6f82dc70`/`6f82de30` | 事实⑧+刀2 | `parse_geosets` | 结构一致；读法见 #12/#13 |
| 12 | 增补七 S：定序表映射+未决 5 | 事实⑧（仅记表地址与 kind 0..4，未钉字节） | 无（按 tag 匹配） | **冲突→零桥字节钉**：VRTX+0x00/NRMS+0x10/PTYP+0x40/PCNT+0x50/PVTX+0x60/GNDX+0x30/MTGC+0x70/MATS+0x80；增补七 VRTX/NRMS 记反=勘正候选；未决 5 销案 |
| 13 | 增补七 S：「`FUN_6f82bd00`：VRTX=0x1c/顶点交织→+0xb8」 | 事实⑧/刀2「组带（f32+vec3×2，步长 0x1c）」 | `group_extents` | **冲突→伪码权威**：`[count][n×{f32,vec3,vec3}]`→+0xb8（内存 {+0 vec3,+0xc vec3,+0x18 f32}）；E-0235 文件序正确；增补七=勘正候选 |
| 14 | 增补七未决 2：`FUN_6f81dd60`「展开数组与 +0xb8 派生关系」 | 事实㉑ 全尸（节点 id→对象指针解析表十类） | `node_registry()` | **定性不成立→销案**（无数组派生；+0xb8 由 #13 直读） |
| 15 | 增补七未决 3：anim-track 族 | 事实⑦⑮+刀8/刀12 | `KeyTrackF32` 等 | 大部分已闭；余=层内 KMTA/KMTF 转录（静态 cliff 不需） |
| 16 | 增补七未决 4：SNEM `FUN_6f83cf00` | 事实⑮（gen+恰一 KSEK，零语料） | `parse_sound_emitters` | **销案** |
| 17 | 增补五 R：`FUN_6f749a00` 深拷贝体 | 事实⑲+事实㉓ | 无 | 一致；事实⑭③/㉓③「矩阵组展开」=勘正候选（见 #18） |
| 18 | 增补六 Q：`FUN_6f749c10` 装配体 | 事实⑭（5688B 全尸） | 无（本窗落 `terrain_cliff_model.rs`） | 结构一致；**组环语义冲突→asm（w44e 9851B）+定序表权威**：组环=PTYP 计数×PCNT[i]×PVTX u16 切片（绘制组），非「矩阵组展开（MTGC/MATS）」；纹理门=`TEXS[tex].path[0]≠0`（asm 0x6f749eab）非「replaceable 分流」；Q 节「+8 纹理引用」微勘（+8=count） |

**增补七未决 1..5 处置**：1 销（E-0235 事实⑧）、2 销（定性不成立）、4 销（事实⑮+刀12）、
5 销（本窗零桥钉）、3 大部已闭（余 KMTA/KMTF）。——不停落，继续。

## 未决项（阻塞登记——归下一取证班，写码窗不投 job）

**③④ 两带在变换步共用的矩阵原语本体不在库**（全库 raw/文档零本体；`6f1ad590` 仅作
`FUN_6f1ab770` 的 caller 名出现于 e0268-d）：

| 地址 | 角色（由在档伪码调用形可知） | 需要的输入输出 |
|---|---|---|
| `FUN_6f1ad590` | 绕轴旋转换阵：`FUN_6f73e130` 两调，实参 `(角=DAT_6fb6a66c×−90.0, 轴=(0,0,1), 1)`；caller 含 `FUN_6f1ab770` | 全尸+asm：矩阵布局、乘法方向、角/轴用法、第三参 |
| `FUN_6f1ab630` | 逐顶点变换：`FUN_6f73e130` 对节点 +0x44 位置/`param_4≠0` 时 +0x54 法线逐顶点 CALL | 全尸+asm：ECX/EDX 实参、出参、是否含平移 |
| `FUN_6f1ade60` | 平移写入：`FUN_6f73e130` 第 3 调（实参=位置 {x,y,z}） | 全尸+asm |
| `FUN_6f729040` | `FUN_6f73e130` 第 2 调（`FUN_6f0d0af0` 恒等阵之后），角色未明 | 全尸+asm |
| `FUN_6f726380` | `FUN_6f73f610` 首调（出参=斜坡最小层 local_c） | 全尸+asm |

连带（同批）：仅伪码单发、寄存器实参隐藏的 `FUN_6f73e130/6f742080/6f73f610/6f714650/6f714520/
6f712950/6f712360/6f726570/6f725990/6f725bc0/6f748380/6f733040` 的 asm；`FUN_6f703b80` 调用站
EDX（缺省纯色桶类别）残留值（`FUN_6f73c520`/`FUN_6f6fe6d0` 返回时 EDX）；
`DAT_6fbede6c` 运行期值（E-0249 R3 裁决 −256.0，写方未证）；`TerrainModel+0x78` 水纹理指针写方
（增补五 S/六 P②真空洞，沿留）。

**处置**：按任务书「③④ 之一吃不下整段登记为下一刀，不半落」——cliff 带/水面带的放置、变换、
吸附、绘制本窗零码；注册表 `CliffBand`/`WaterBand` 不销案，仅把余项文案从「Storm MDL 文件体
解析核」改述为上述矩阵原语洞。

## 资源/REA 依赖

- 语料（任务书三图，本机全在）：`(2)BootyBay.w3m`（war3.mpq）、`(4)LostTemple.w3m`
  （War3x.mpq 按覆盖序胜出；war3.mpq 另有一份）、`DotA v6.83d.w3x`（testdata 散档）；
  `TerrainArt\CliffTypes.slk`（War3x.mpq 胜出 7573B，36 行 12 列）；cliff/斜坡模型
  `Doodads\Terrain\{Cliffs,CliffTrans,CityCliffs,CityCliffTrans}\*.mdx`
  （war3.mpq 446+War3x.mpq 135 个 .mdx，**全为二进制 .mdx，语料零 .mdl**）。
  既有三图（BootyBay／IceCrown／Forestwalk）钉值所在套件不动。
- REA：零 job（在档 raw 直读+零桥 PE 字节直读：Game.dll 0x6fb77fc0 定序表、0x6fa58408 方位表、
  0x6fa53854 扩展名表、0x6f970c48/50 串、0x6fb6a66c/0x6fb6a6a4 常量）。

## 实现范围（本窗实际）

（随写随记，见下「实现」与「验证结果」。）

## 语料勘正（开工自查）

任务记录初稿曾写「本机无 Lost Temple／DotA」——误，两图均在（见上）；已按任务书三图取语料。
