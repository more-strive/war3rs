# 世界渲染 w44 第⑥轮（W7 窗·纯消费写码）：cliff 带／字母码路带的放置·变换·吸附·绘制形

- 开工：2026-11-30。窗=主目录（分支 main），开工基点 HEAD=`d85ceec7`==`origin/main`（fetch 后核）。
- **提交基点 `af3246b7`**：过程中 main 被对局线 B4 推进两笔（`7e5f4acd`、`af3246b7`，10:43–10:46；
  文件面与本刀不相交，仅共享文档 `docs/EVIDENCE.md`／`docs/TRACKS.md` 重叠）——全量门在新基点重取
  （见「全量门·隔离树」），提交前 fetch 核 HEAD==`origin/main`==`af3246b7`。
- 身份核对：War3.exe sha256 `487622df…7e0f2`、Game.dll sha256 `e04d1716…0c3a`（testdata 实测全同）。
- 纪律：公共记忆 `war3rs-window-common-prompt` 全读并照做；零 REA job、零 War3.exe 启动、零 attach。
- 任务书路径勘正：任务书写的 `bin/game_client/main.rs`（2778 行）实为
  `crates/war3/src/bin/game_client/main.rs`（2778 行核对相同）。
- 开工 `git status`：仅两份未跟踪的派工单（`parallel-development-prompts-20261128.md`／`-20261130.md`）
  =派工窗件，不碰。**过程中他窗在途改动进入主目录**（对局写码窗 B4：`world_runtime/motion_*`、
  `world_entry.rs`、`game_session/load.rs`、`tests/motion_*`、`melee_parity_e2e_b8.rs`、
  `unit_cmdexec_e0250.rs`、`docs/evidence/e0250.md`；以及 `docs/EVIDENCE.md` 第 281 行 E-0250 行、
  `docs/TRACKS.md` 第 44／53／212／215／217 行；菜单窗 `evidence/parsers/e0303_devstate_cull_ev_extract.py`）
  ——一律不碰、不代修；两份共享文档按纪律从 HEAD blob 只叠本窗增量构造提交。B4 上述改动其后自行落 main
  （`7e5f4acd`／`af3246b7`；经核该两笔的 `+`／`-` 行不含本窗标记，与本窗 16 件的文件交集仅两份共享文档），
  菜单窗 `e0303_*` 两件至本窗提交时仍在途、不碰。

## 目标

只消费 e0300.md 增补八 E 节 1–8：格记录解码→世界→格→条目生成（对账复用 w44④）→放置原语→变换→
吸附→重放置前三段→绘制形；接 game_client 对局入口 Geoset 主路径；注册表销案。「仍缺」八项=阻塞，
涉及分支登记结构化 Unsupported，不猜、不投 job。

## 证据 ID

E-0300（增补八 A–G 节＝本窗唯一消费面；消费注记六／补记；增补三 J5／J6、增补四 L＝在库复用件）；
E-0235（`model::parse`、装配体）；E-0249（事实D／E／F：原点＝w3e 头、`FUN_6f7279d0`）；E-0252
（事实③：`FUN_6f6fe6d0` 第二参＝旗标指针）；E-0268（面④：`ctx+0xc8/+0xc4`＝世界下界）；E-0298
（六期 T：法线载荷生成；边界支沿留）；E-0305（w41 帧哈希重钉，旧基线不可比）。

## 资源/REA 依赖

- 零 REA job。探针只读复跑（本机，2026-11-30）：`e0300-w44e-matrix-probe.py --check` ⇒
  `DOUBLE-RUN(main): ALL-MATCH`（输出 `84b8cdb4…`）；`--mode sweep78 --check` ⇒ `ALL-MATCH`
  （`61293694…`）；`e0300-w44d-model-probe.py --check` ⇒ `ALL-MATCH`（`f46991d5…`）。六件 w44e 脚本
  sha256 与增补八依赖表逐件相同。环境 Python 3.12.10／numpy 2.4.6／capstone 5.0.7；Rust 1.100.0
  （`D:\c-migrated`）。
- 语料：三图（`(2)BootyBay.w3m`／`(4)LostTemple.w3m`／`DotA v6.83d.w3x`）真档 CliffTypes 与
  cliff/水面 .mdx（本机全在）。
- 新探针（入 `evidence/parsers/`）：`e0300-w44f-cliffband-probe.py` v1（sha256 `4180283c…5985f`）；
  摘要 `evidence/summaries/e0300-w44f-cliffband-probe.txt`（文件 sha256 `20f7f8e5…c55c5`；输出
  sha256 `10a7fb03…1b785d`）双跑 `ALL-MATCH`。日志 `.local/w44f/probe-run3.txt`（`--write`）、
  `probe-check2.txt`（`--check`）。

## 查库先行（开窗首动，结论）

- 增补八 A／B 节全部函数体 asm 逐体回读（主摘要 6086 行）：矩阵原语四体＋轴角阵、放置两体、变换体、
  吸附三体、世界→格、角高度、双线性、条目生成四体、变体探测、拼名、类型纹理、占位替换、方位匹配、
  重放置两体、绘制两体、pass 编排三体、设备薄包装六体——与 A／B 节文字逐条对合。
- **在库旧件对账**（任务书「先读」清单未列，按「先查库后取证」补查）：
  - `render/world_coords.rs`（E-0268 面④，2026-11-18）：`corner_index` 用 `floor`（自注「取整面未逐」；
    asm＝截断）、返记录下标非 `rec1&0x3ffff` 格键、缺行界；`corner_world_axis` f64 混算；
    `z_write_gate` NaN 语义与 asm 相反——非位级，**不复用**（登记勘正候选）。
  - `render/terrain_blend.rs`（E-0249／E-0252 raw）：`bilinear_corner_z` 线性段结合序与 asm 相同；
    `corner_normal_family` 加法结合序 `((t3+t2)+t1)+t0` ≠ asm `t3+(t2+(t1+(t0+0.0)))`，缺 `+0.0`；
    容差门／回写门在 NaN 上与 asm 相反——**不复用**（登记勘正候选）。
  - `render/world_scene.rs::TerrainZModel`：印证原点＝w3e 头 `tail10`。
  - `render/terrain_geoset.rs::cliff_node_uv`（`FUN_6f718400` 尾段，w41 R7 落码）＝阴影投影 pass 的
    节点 `+0x64` UV 来源，**复用**（只引用来源）。
  - 门与取值体（增补八「仍缺④」）：w44② 已按增补四 K 班 asm 落码于 `terrain_cliff_types.rs`／
    `terrain_normal.rs`（三图探针钉值）——在库既有证据，**复用**。`FUN_6f725f70`（阴影块级 quad 源）
    无体＝阻塞。
  - 装配体节点计数：`FUN_6f749c10` 伪码（e235ac／w44d）三次同实参 `FUN_6f0e0490(VRTX 计数)` 分配并
    逐顶点拷 VRTX 计数个——寄存器实参被伪码隐藏，`+0x30`／`+0x40`／`+0x50` 的写入点未直接可见
    （**推断**）；本层按三流等长承载（w44④ `assemble` 已拒法线流长度失配），asm 级写入点未逐指令。

## 对账（步 3：w44④ 拼名／变体探测 × 增补八 asm）

| 体 | w44④ 在库 | 增补八 asm | 结论 |
|---|---|---|---|
| `FUN_6f713700` | `cliff_request`＋`cliff_model_name` | 三门→方位串→'R'→'L'→变体(0xf→0)→行门→`"%s\%s%c%c%c%c%d%s"`(…,0,".mdl") | 一致，复用 |
| `FUN_6f712360`／`6f712950` | `ramp_request` | 四角序 (x,y),(x+1,y),(x,y+1),(x+1,y+1)；钳 min+2；门 max≠min∧max≤cap；减 min | 一致，复用 |
| 变体取余 | `u32 % count` | `cdq; idiv ecx`（有符号） | 种子域 `byte9>>5`∈0..7 内等价，不改 |
| `FUN_6f726570` 缓存槽 | `variant_probe_slot` | I-Q：`l0+3·(l1+1)+9·(3·l2+l3)+84·tile` | 一致，复用 |
| `FUN_6f725990`／`6f733040`／`6f748380` | `ramp_model_name`／`orientation_index`／`substitute_replaceable` | `'A'+{l2,l3,l1,l0}`、4 字符线性匹配、`+4==占位号→+0=纹理值` | 一致，复用 |
| **方位表字段** | `Orientation{field_08,field_0c 语义未证; dx,dy=放置偏移(+0x10/+0x14)}` | 放置偏移＝**+8/+0xc**（`0x6fa58410/414`）；+0x10/+0x14＝条目范围偏移（`0x6fa58418/41c`） | **语义标注对调**→对账直接补丁（数值不变） |
| `FUN_6f725bc0` 类型纹理 | 无 | 行 +0x24→`FUN_6f6fe6d0(path,&flags,1,1)`，flags=`(类型号&~0x2e)\|0x11`；失败→缺省桶(色类 2,α 下标 3) | 本窗落码；flags 位命名＝仍缺⑦ |

## 未决项（阻塞登记，写码窗不投 job）

增补八 E 节「仍缺」①–⑧全部沿留（映射到注册表五项：`CliffSkirt`／`ShadowProjection`／
`CliffReplacePost`／`CliffDevicePath`／`CliffTypeTexture`）＋消费中新落定范围：
`FUN_6f741770` 本体与矩形实参（级联上传段）；**边界角法线载荷**（E-0298 六期 T 沿留）——近角吸附
顶点取到它时三图命中 190／247／957，吸附法线真实取值取决于该未决项；`FUN_6f726500` 逐块灯色；
`ctx+0x150`／`ctx+0x95c`。带**不入呈现**。

## 实现范围（本窗实际）

- **`render/terrain_cliff_band.rs`（新，E 节 1–7）**：A 节矩阵原语（`mat_axis_angle`＝`FUN_6f1ad5f0`、
  `mat_compose`＝`6f1ab770`、`mat_translate`＝`6f1ade60`、`mat_rotate_into`＝`6f1ad590`、
  `mat_transform`＝`6f1ab630`；逐槽式＝I-S 导出式）；记录解码；`world_to_cell`（`6f722900`，含
  `cvttss2si` 整数不定值形）；`place_hl`（`6f742080`）／`place_letter`（`6f73f610`）／
  `orientation_index_at`（`6f733040`，放置时重算方位）／`rect_layer_range`（`6f726380`＋`6f7262b0`，
  无钳位、越界结构化拒）；`transform_entry`（`6f73e130`；法线就地累次旋转）；`snap_entry`
  （`6f714650`）＋`near_corner_gate`／`bilinear`（`6f72c2f0`）／`writeback_gate`；`dispatch_dirty_bit0`
  （`6f721a50` bit0 支前三段，后处理四体阻塞、脏位不清）；`TypeTextureCache`（`6f725bc0`）；带编排
  `build_cliff_band(_observed)`；几何规范串。结构化拒／继承未决 `BandIssue`。
- **`render/terrain_cliff_draw.rs`（新，E 节 8）**：设备调用边界上的发射序 `cliff_face_plan`
  （`6f7370a0`→`6f736c20`：逐节点逐纹理槽绑定→本槽首次发射→该节点全部组→结束批发射；统计桶 0）／
  `shadow_projection_plan`（`6f737500` 节点段；阴影纹理对象与块级 quad＝`DrawGap` 占位；统计桶 2／
  conv 0／转发参 −1）；规范串 `plan_text`。
- **对账直接补丁**（每处有出处）：`terrain_model_load.rs` 方位表字段语义（`place_x`／`place_y`／
  `range_dx`／`range_dy`）与两处模块文档改述。
- **注册表**：`terrain_geoset.rs` 销案 `CliffBand`／`WaterBand`，新登五项（12→15）；模块文档一行。
- **接线**：`render/mod.rs` 两条 mod 声明（CRLF 保持）；`bin/game_client/main.rs` 对局入口新增
  `build_cliff_band_audit`→`SCENE-CLIFFBAND` 行，`SCENE-CLIFFMODEL` 行尾改
  `band=see-SCENE-CLIFFBAND`（数值钉值不变）。
- **测试**：新文件 `crates/war3/tests/render_terrain_cliff_band.rs`（8 测：静态锚／矩阵原语位型锚／
  吸附门与双线性样例／合成 ctx／注册表锁／三图对拍／入口审计行／纯函数面）；既有套件断言同步
  （`render_terrain_model_load`：方位表字段名与审计针；`render_terrain_geoset_source`：注册表在册项与
  计数；`terrain_geoset` 库内 `unsupported_registry_pinned`）。
- **称谓**：按 E 节「H/L 码路／字母码路」命名；模块文档列旧称谓对照（D-7 归归属窗裁定）。
- **探针**：`evidence/parsers/e0300-w44f-cliffband-probe.py`＋摘要（双跑 ALL-MATCH）。
- **账目**：e0300.md 认领块＋消费注记七；EVIDENCE.md E-0300 行开发列；TRACKS.md 三处；世界渲染台账
  w44 第⑥轮；本记录。

## 验证结果（只认命令实际输出；日志在 `.local/w44f/`）

- **探针**：`--write` 自检 45 项全过后落摘要（`probe-run3.txt`）；`--check` ⇒ `DOUBLE-RUN: ALL-MATCH`
  （`probe-check2.txt`）。
- **主目录聚焦口径**（他窗在途改动并存，含其半成品；仅作参考数）：
  - 新套件 `cargo test --workspace --test render_terrain_cliff_band` ⇒ **8 passed／0 failed**，EXIT=0
    （`test-new-5.txt`）：三图四份规范串 sha256、全部计数、首个 H/L 码路条目＝探针；旗=0 重放置后
    几何规范串全等；Booty Bay 入口 `SCENE-CLIFFBAND` 整行＝探针钉值。**四份哈希在 Rust 首次
    编译通过时即位级吻合**（`test-new-1.txt` 的入口行读数）。
  - 同域 8 套件 `--no-fail-fast` EXIT=0、零 SKIP_ENV、零 LNK1104（`test-reg-1.txt`）：
    `render_terrain_geoset_e0300` 6／`render_terrain_geoset_band2` 8／`render_terrain_model_load` 5
    〔w44④ 钉值保持〕／`render_terrain_cliff_types` 6／`render_terrain_gpu_e0212` 4／
    `render_terrain_geoset_source` 5〔w41 三图帧哈希＝E-0305 重钉后的新钉值〕／
    `evidence_index_format` 5／`game_client_entry` 7。
  - 库内 `cargo test --workspace --lib terrain_` ⇒ **55 passed／0 failed**（`test-lib-2.txt`；含本窗
    6 个新单测与注册表锁）。
  - `cargo check --workspace --all-targets` EXIT=0（`check-all-1.txt`）；本窗文件零警告（13 条既有
    警告全在他窗文件：`world_runtime/attack_chain.rs`、`menuflow/runtime.rs`、
    `render/entity_model_source.rs`、`world_runtime/unit_decay.rs`、`world_runtime/production.rs`）。
  - rustfmt：新三文件与改动的四文件 `--check` 0 差异；`render/mod.rs`（CRLF）与
    `render_terrain_geoset_source.rs`（CRLF 检出形）行尾保持。
- **全量门·隔离树（正式数）**：基准=提交基点 HEAD `af3246b7`（==`origin/main`）＋仅本窗 16 件叠加
  （`git archive af3246b7`＋base-delta 补齐；`docs/EVIDENCE.md`／`docs/TRACKS.md` 用「HEAD＋本窗增量」
  构造 blob），树在 `.local/w44f/iso`（独立 `target/`，testdata 为 Junction）。过门前核：base-delta
  21 件与 `af3246b7` 逐字节同、两共享文档==构造 blob、其余 14 件==工作树；过门后复核隔离树 16 件==
  待提交态（sha256 逐件相同），其后仅回填三份 markdown 的读数（e0300.md／台账／本记录，无测试消费），
  零码变：
  - `./war3rs.ps1 test`：**EXIT=0，310 套件，3147 passed／0 failed／0 ignored**，零 LNK1104、零
    SKIP_ENV（`iso-test2.log`，10:58:55–11:06:15，sha256
    `94ceb0df639dd21ad29440ecf14923ed30e7b5fc7af76c081a8b358c27eeb42f`）。
  - `./war3rs.ps1 build`：**EXIT=0**（release Finished 45s；`iso-build2.log`，11:06:16–11:07:01，
    sha256 `8150b4e1095f7d7e960a15f875e99fef81774942841bf4236dfaec43d1f9f4da`）；13 条警告全是既有
    他窗文件，本窗文件零警告（测试 profile 另有 3 条 `game_client/session_hud.rs` 既有警告，非本窗件）。
  - 与基线对账：基线 af3246b7＝309 块 3133／0／0（对局线 B4 任务记录在档数）→ ＋本窗新套件 1 块 8 测＋
    库内新单测 6 ⇒ 310 块 3147 ✓（实测＝预期）。特性门：默认特性（render）；`fontraster` 门内套件不在
    默认门、本窗未触及。
  - **开工基点 `d85ceec7` 上的前一读**（同 16 件，main 被推进前取；两共享文档 blob 自 d85ceec7 构造）：
    test **EXIT=0，309 套件，3129 passed／0 failed／0 ignored**，零 LNK1104、零 SKIP_ENV（`iso-test.log`，
    10:45:11–10:50:32，sha256 `f1ae03832a2fd7d3854535cacb7ab2e3862a7e611199718c6fbe069eb53d3e3c`；
    对账＝308 块 3115＋8＋6 ⇒ 309 块 3129 ✓）；build **EXIT=0**（release Finished 1m17s；`iso-build.log`，
    10:54:06–10:55:25，sha256 `6bec784f8036512a4b3eddd64d79a99832bdff741b71d3d8b10aac6456d0b3bc`）。该跑
    首次启动（10:40:39）在依赖编译期同步进一措辞修订（`terrain_cliff_band.rs` 模块文档一行，零行为
    差异），为免编译起点含糊，停掉后于 10:45:11 干净重启——读数取自重启后的完整一跑。

## 消费中纠错（单测拦下，语料不触发）

- `near_corner_gate` 首版 `!(4.0≤a)∧!(4.0≤c)` 在 NaN 上可吸；asm `comiss 4.0,a; jbe→不吸` 无序亦跳
  ⇒ 改 `4.0>a ∧ 4.0>c` 有序比较。语料无 NaN 位置，三图读数不暴露。
- 类型纹理计数首版按条目计；改按惰建槽（类型号）计（探针钉值 R1/R2）。

## 勘正候选（归各档归属窗裁定；本窗不改他处原文；全文在 e0300.md 消费注记七）

1. 矩形层号扫描 `FUN_6f726380`／`6f7262b0` 无钳位（A 节文字、I-N-5 标题、`e0300-w44e-f32model.py::
   rect_min_layer` 的钳位不成立；I-Q 未覆盖该体）。
2. E 节步 8「统计桶 −1」：`FUN_6f705090` 本体栈参序＝(idx, 统计桶, conv, 转发参)——cliff 纹理面桶 0／
   阴影 pass 桶 2＋转发参 −1。
3. `FUN_6f714650` 对世界→格 −1 无防护（B 节未记）。
4. bit2 附加层加成体地址 `6f726660`（B 节与 `terrain_normal.rs` 写作 `6f727660`）。
5. 「仍缺⑦」可收窄：`FUN_6f6fe6d0` 第二参＝旗标指针（E-0252 事实③在档）。
6. `render/terrain_blend.rs::corner_normal_family` 结合序与 NaN 语义。
7. `render/world_coords.rs` 取整／格键／f64 混算。
8. 方位表字段旧标注（本窗已改 Rust 侧）；既有「水面带块级 quad」称谓。

## 坑

1. 长文件一次写到底两次出现尾部残片（模块后半、测试后半、探针首稿）——改分块写（Write 前半＋Edit
   追加后半），以编译器为准核对，不信「写入成功」回执。
2. 同一批并行调用里「改文件」与「编译／读文件」并行会读到旧内容——有依赖的调用必须串行。
3. 手算样例三连错（格键掩码 18 位、合成网格角点数与格数、矩形含行＝H；探针量化括号与 32768 位型）——
   自检红先核自己的钉值，实现无误时不动实现。
4. 含反引号的串放进 bash 双引号会被当命令执行——含反引号／中文／长哈希的内容一律 Write／Edit。

## 后续消费接口

- `terrain_cliff_band::{CliffBandCtx, build_cliff_band, CliffBand, CliffEntry, place_hl, place_letter,
  snap_entry, dispatch_dirty_bit0, rect_layer_range, world_to_cell, bilinear, TypeTextureCache}`：
  放置·变换·吸附的数据面；`build_cliff_band(ctx, scan, pool, refs, src)` 直接吃 w44④ 的
  `load_terrain_models` 产物；`geom_text` 规范串为回归锚。
- `terrain_cliff_draw::{cliff_face_plan, shadow_projection_plan, plan_text, CliffDrawOp, DrawGap}`：
  设备调用边界上的发射序（操作流）；`DrawGap::registry()` 指回注册表项——下一取证班闭合裙边体／
  阴影贴图／设备层后，在对应 `Unsupported` 操作位替换为真实操作。
- `SCENE-CLIFFBAND` 审计行：三份规范串 sha256 前 8 位（探针钉值）。
- 下一取证班向量：裙边体 `FUN_6f736d50` 逐指令判读；阴影贴图子系统（ShadowTexture 创建／渲目标／
  脏矩形重渲／回退绘制）＋块级 quad 源 `FUN_6f725f70`；重放置后处理四体；设备 vt 槽
  +0x60／+0x64／+0x68／+0x78 状态语义与格式 (0,2)、已上传支 `FUN_6f0e3500`／`ctx+0x150`；
  `FUN_6f741770` 本体；边界角法线载荷的缺省槽读法；`FUN_6f726500`。

## 提交

`python -I scripts/window_stage.py sentinel --fix` → `window_stage.py commit -F .local/w44f/commit-msg.txt`
（临时 index＋CAS），清单=本窗 16 件：新增 6（`terrain_cliff_band.rs`、`terrain_cliff_draw.rs`、
`render_terrain_cliff_band.rs`、探针、摘要、本记录）；改动 10（`render/mod.rs`、
`terrain_geoset.rs`、`terrain_model_load.rs`、`bin/game_client/main.rs`、
`tests/render_terrain_model_load.rs`、`tests/render_terrain_geoset_source.rs`、`docs/evidence/e0300.md`、
`.zcode/plans/worldrender-parity-ledger.md`，以及 `docs/EVIDENCE.md=.local/w44f/blob/EVIDENCE.md`、
`docs/TRACKS.md=.local/w44f/blob/TRACKS.md`——「HEAD＋本窗增量」构造 blob）。提交号见 git log 与
项目记忆 `war3rs-w44f-cliffband-draw-20261130`。
