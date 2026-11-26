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

- **① 装载链**（`crates/war3/src/render/terrain_model_load.rs`，新）：`enumerate_requests`=
  `FUN_6f715ff0`（块序内 x 外环 y 内环）→cliff 拼名（`FUN_6f713700` asm：复杂门→方位串
  `FUN_6f726e20`→`FUN_6f733040` 表匹配→'R'→'L'→`cliff_model_name`）／斜坡拼名
  （`FUN_6f712360`+`FUN_6f712950` 前置段：层钳制/门→`FUN_6f725350` 双出参→
  `variant_count`=`FUN_6f726570`→`ramp_model_name`=`FUN_6f725990`）；`ModelPool`=
  `FUN_6f748610`+`FUN_6f749130`；`arbitrate_and_load`=`FUN_6f81ab30`+`FUN_6f819e50`
  （`.mdl`→`.mdx`）→`model::parse`；`resolve_texture_path`=`FUN_6f6fe6d0`。行串槽
  `row_model_dir`=`FUN_6f6c8330/6f6df090` 的 `"%s\%s"`。结构化拒：`ModelLoadError`
  六面＋`RequestScan::issues`。
- **② 装配**（`render/terrain_cliff_model.rs`，新）：`assemble`=`FUN_6f749c10`（节点三流／
  绘制组 PTYP×PCNT×PVTX／纹理槽逐材质层，UV 集=层 +0x28）；`substitute_replaceable`=
  `FUN_6f748380`；`resolve_texture_keys`；`canonical_text`（跨语言对拍规范串）；
  `AssembleError` 六面。
- **⑤ 部分**：`bin/game_client/main.rs` 对局入口新增 `SCENE-CLIFFMODEL` 审计行（不入呈现）；
  `render/terrain_geoset.rs` 仅模块文档一行＋`GEOSET_UNSUPPORTED` 的 CliffBand/WaterBand
  文案改述（**不销案**，12 项不变——余项改为变换步矩阵原语洞）；`render/terrain_cliff_types.rs`
  四谓词开 `pub(crate)`＋`water_index_source`；`render/mod.rs` 两条 mod 声明（CRLF 保持）。
- **model.rs 对账直接补丁**（每处有出处）：①零长节不分派（`FUN_6f819a80` `if (iVar2 != 0)`）；
  ②`MaterialLayer::uv_set_id`／`field_24` 访问器＋字段文档（文件序→内存偏移
  {+0x00,+0x04,+0x08,+0x24,+0x28,+0x44}；旧名 `uv_slot`/`alpha_u32` 错位，字段名保持不扰
  既有消费方）；③`Geoset` 的 MTGC／MATS／`matrix_groups`／`group_extents` 文档归属勘正。
- **③④ 不落**：cliff 带／水面带的放置·变换·吸附·绘制整段登记为下一刀（阻塞清单见上）。
  未新建 `terrain_cliff_band.rs`／`terrain_water_band.rs`。
- **探针**（`evidence/parsers/`）：`e0300-w44d-static-pins-probe.py` v1（Game.dll 零桥静态钉值：
  GEOS 定序表/方位表/扩展名表/串/常量）与 `e0300-w44d-model-probe.py` v1（三图语料预期值，
  独立 Python MDX 解析）；摘要 `evidence/summaries/e0300-w44d-{static-pins,model}-probe.txt`
  双跑 ALL-MATCH（输出 sha256 `5659f2fc…5304f`／`f46991d5…8736`）。
- **测试**（新文件 `crates/war3/tests/render_terrain_model_load.rs`）：静态锚／拼名／三图装载＋
  装配／文本与缺档拒面／入口审计行，5 测。

## 对账中追加钉出的两条（原表外）

- **行串槽自拼接**：`FUN_6f7190b0` 写 +0x128/+0x22c 经 `FUN_6f6c8330`（列 0）／
  `FUN_6f6df090`（列 1），asm e0300s 二者仅差列号，均为 `sprintf("%s\%s", v, v)`
  （格式串 @0x6f962da4 零桥钉）——槽值=`Cliffs\Cliffs`／`CliffTrans\CliffTrans`。增补六 O
  「+0x128=field0 列值」漏此步；语料路径 `Doodads\Terrain\Cliffs\CliffsAABB0.mdx` 对合。
- **`FUN_6f726570` 缓存槽单射**：`(l1+1+(l2·3+l3)·3+tile·0x1c)·3+l0`=
  `3+3·l1+27·l2+9·l3+84·tile+l0`，相对层 0..2 域内位权互不重叠（探针三图碰撞=0）。

## 验证结果（只认命令实际输出；日志在 `.local/w44d/logs/`）

- **定向**（主目录，2026-11-26 19:3x–19:5x）：`cargo check --workspace --all-targets` EXIT=0
  （`check2.log`）；`cargo test --workspace --lib` **642/0**（`t-liball-1.log`）；
  回归 14 套件 EXIT=0（`t-reg1.log`）：drawpass_e0274 5／entity_model_binding_e0229_e0235 9／
  evidence_index_format 5／game_client_entry 7／model_mdlx_e0235 19／model_mesh_segments_e0285 10／
  render_game_frame 4／render_terrain_cliff_types 6／render_terrain_geoset_band2 8／
  render_terrain_geoset_e0300 6／render_terrain_geoset_source 5（w41 三图帧哈希钉值保持）／
  render_terrain_gpu_e0212 4／render_terrain_model_load 5／terrain_normal_e0298 6。
  rustfmt：新三文件 `--check` 0 差异；model.rs／terrain_cliff_types.rs／terrain_geoset.rs 0 差异；
  main.rs 与 render/mod.rs 仅有 HEAD 既存差异，本窗行零新增差异。
- **全量门·主目录**：`./war3rs.ps1 test` **编译即红 EXIT=101**（`full-test.log`，19:55）——
  8 个错误全在菜单窗在途文件（`render/geoset_anim.rs:150–153`、`menuflow/window.rs:187`、
  `render/model3d.rs:1266`），本窗文件零错误；按纪律不代修，不作本窗验证数。
- **全量门·隔离树（正式数）**：基准=HEAD `335db76f`＋仅本窗文件叠加（`git archive HEAD`；
  `render/mod.rs` 用 HEAD blob＋本窗 6 行的构造 blob，因工作树同文件含菜单窗在途的
  `anima_seqclock` 声明；`docs/EVIDENCE.md` 取含本窗两行的版本），树在
  `.local/w44d/iso`（独立 `target/` 冷构建，testdata 为 Junction）：
  - `./war3rs.ps1 test`：**EXIT=0，294 套件，2985 passed／0 failed／0 ignored**，
    零 LNK1104（`iso-test.log`，19:57:12–20:03:58，sha256 `4f0437ac…9441`）。
    与基线对账：记忆所载 HEAD 89722cbd 本机 293 块 2970/0/0 → ＋本窗新套件 1 块 5 测
    ＋库内新单测 10 ＝ 294 块 2985 ✓。
  - `./war3rs.ps1 build`：**EXIT=0**（release Finished 1m01s；`iso-build.log`，
    sha256 `8e4ae2e3…6cde`）。
- **未解决**：③④ 带绘制（阻塞清单）；勘正候选 11 条待归属窗裁定；缺省纯色桶像素、
  `DAT_6fbede6c` 运行期值、`TerrainModel+0x78` 写方沿留。

## 后续消费接口

- `terrain_model_load::load_terrain_models(records, width, height, refs, layer_cap, src) ->
  (RequestScan, ModelPool, VariantCache)`：请求序（引擎块序）＋池；`ModelRequest` 带格坐标、
  变体/tile、模型名。下一刀（带绘制）据此取放置请求，再接变换/吸附/绘制。
- `terrain_cliff_model::{assemble, substitute_replaceable, resolve_texture_keys}`：模型对象侧
  契约（节点 +0x34/+0x44/+0x54 三流、绘制组、纹理槽）；`REPLACEABLE_CLIFF`=0xb 替换键。
- `model::MaterialLayer::uv_set_id()`：UV 集 id 正读法（层 +0x28）。
- 下一取证班向量：e0300.md 消费注记六「阻塞清单」。

## 语料勘正（开工自查）

任务记录初稿曾写「本机无 Lost Temple／DotA」——误，两图均在（见上）；已按任务书三图取语料。
