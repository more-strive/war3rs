# 世界渲染 w44 第⑧轮（W9 窗·纯消费写码）：消费 E-0300 增补九 F 节——裙边空操作／掩码贴图数据面／重放置后处理／设备层调用边界／类型纹理

- 开工：2026-12-01。窗=主目录（分支 main），开工基点 HEAD=`839fe885`==`origin/main`（fetch 后核）。
- 身份核对：War3.exe sha256 `487622df…7e0f2`、Game.dll sha256 `e04d1716…0c3a`（testdata 实测全同）。
- 纪律：公共记忆 `war3rs-window-common-prompt` 全读并照做；零 REA job、零 War3.exe 启动、零 attach。
- 开工 `git status`：仅四份未跟踪的派工单（`parallel-development-prompts-20261128/-20261130/-20261130b/-20261201.md`）
  =派工窗件，不碰。同日在途他窗（`.local/` 可见）：对局写码窗 B6（`b6-unitwalk-20261201`）、菜单窗
  （`menu-layers-wordtable-20261201`）——文件面按任务书避让（`world_runtime/`、`world_entry.rs`、`menuflow/` 等不碰）。
- 任务书路径勘正：`bin/game_client/main.rs` 实为 `crates/war3/src/bin/game_client/main.rs`。

## 目标

只消费 e0300.md 增补九 F 节 1–5：①CliffSkirt＝空操作（门 0 恒早退）；②ShadowProjection＝掩码贴图数据面
（记录/创建、填充式、四表 LUT、标脏、投影 pass 编排数据与块级 quad 源、回退门）——**呈现不落**；
③CliffReplacePost＝bit0 支全序（`FUN_6f73f580` 段＝空操作并审计）；④CliffDevicePath＝调用边界抽象；
⑤CliffTypeTexture＝旗标位命名＋缺省桶色。把 w44⑥ 新登的五个结构化 Unsupported 逐项换成真实操作或销案。
接 game_client 对局入口审计行扩列。零 REA job、零 War3.exe 启动。

## 证据 ID

E-0300（增补九 A–K 节＝本窗唯一消费面；F 节＝落码契约、G＝销案表、H＝验收向量、K＝勘正候选只引用不重裁；
增补八 E 节、消费注记七＝在库复用件）；E-0235（`model::parse`／装配体）；E-0252（事实③）；E-0268／E-0249／
E-0298（记录解码、法线载荷、z 全加成——在库件复用）；E-0106／E-0212／E-0112（GL 侧槽内沿，只引用）；
E-0304（③逐物体选灯格 `FUN_6f0cc650`）；E-0127（设置 id：`miplevel`=0x09、`texquality`=0x08、`unitshadows`=0x0e）。

## 资源/REA 依赖

- 零 REA job。方法注（增补九 K8）：各式以 `evidence/parsers/e0300-w44g-models.py` 的可执行式为准。
- 验收向量＝`evidence/summaries/e0300-w44g-cliffskirt-probe.txt` I1（LUT 20 行 sha256）／I2（对拍 32 节）／
  I3（三图门=0 调用数）；w44f 四份规范串钉值＝`evidence/summaries/e0300-w44f-cliffband-probe.txt`。
- **预期值机械生成通道**：I2 各对拍节在摘要里只有「不符=0」判定行、无数据。本窗用外部生成脚本
  （`.local/w9/gen_vectors.py`，不入仓）直接 import 已登记的 `e0300-w44g-models.py`，按 `e0300-w44g-compare.py`／
  `-compare2.py` 的随机序列复现输入、取模型输出，落成 Rust 向量／摘要 sha256 嵌进新套件——不手算、不手抄数值；
  生成器自检＝模型 LUT 的 20 行 sha256 须逐行等于摘要 I1 钉值（证明生成器吃到的就是登记模型）。
- 语料：三图（`(2)BootyBay.w3m`／`(4)LostTemple.w3m`／`DotA v6.83d.w3x`）真档（本机全在）。

## 查库先行（开窗首动，结论）

- 增补九全文、可执行模型件、探针摘要 B2／B3／B4／D／I1／I2／I3 节逐段回读；`FUN_6f740ac0`、`FUN_6f721a50`、
  `FUN_6f741770`、`FUN_6f73f750`、`FUN_6f73f580`、`FUN_6f72abd0`、`FUN_6f727210` asm 直读对合文字式。
- 在库旧件对账：
  - `terrain_geoset::block_level_uv`（w41 R7，增补三 J6 读法：UV 顶点序后两顶点对调、x87 扩展精度）与增补九
    B9 真身对拍（顶点序 `(U0,V0),(U1,V0),(U0,V1),(U1,V1)`＝与位置角序一一对应、f32 逐运算）不符
    ——增补九 K4 勘正候选，**只引用不重裁**：不改旧件，新模块按可执行模型另写 `FUN_6f718400`。
  - `terrain_geoset::block_positions`（FUN_6f740ac0）吃已解码的 `CornerGrid.position/normal`——与新模块的
    块级 quad 位置/法线同式（x/y 位域解码、z=`full_z_pass`＝FUN_6f727a80(rec,7)），z 复用 `terrain_normal::full_z_pass`。
  - `terrain_cliff_band::dispatch_dirty_bit0`＝bit0 支前三段（法线流刷新→旗=0 重放置），文档写「后处理四体
    阻塞、脏位不清」——增补九 G③ 闭合后，全序与清位由新模块承接（见「实现范围」），本函数保留为段级件、
    只做文档对账补丁。
  - `terrain_cliff_draw::plan_text`＝与已登记探针 `e0300-w44f-cliffband-probe.py` 同形的规范串
    （「改其一定改其二」）；三图 face／shadow 钉值含 `U skirt`／`U shadow-texture`／`U block-quad` 站点行。

## 未决项（取证侧，沿增补九 I 节；写码窗不投 job）

- I2 设备状态（投影 pass／回退绘制的混合、纹理环境、深度）＝**呈现阻塞首项**——本窗只落数据面＋审计行。
- I3 表 0 起点色（BSS，盘面口径 0）；I4 控制台 `termesh` 可达性（`ctx+0x150`）；I5 回退对象 0xa0 槽注册方与
  类号表内容；I6 脏窗字节数组生产；I7 脏后重传路径；I8 两个创建站宿主可达性；I1 43 体待桥复采；I11 运行期面
  只走 J 节他机配方。
- 继承：边界角法线载荷（E-0298 六期 T）——Pending 法线标记（190／247／957 顶点）保持不钉。
- 块原点 `块+0x38/+0x3c`、`+0x40/+0x44 z 最小/最大` 的写方不在本增补——逐块灯色取点式与节点 UV 的块原点
  作显式入参。

## 实现范围（本窗实际）

- **`render/terrain_fog_lut.rs`（新，387 行）**：FogOfWar 色源——`FogOfWarColors::pack`（`FUN_6f701d50`）／
  `MISCDATA_LOCAL`／`FogTable`／`fog_table`／`FogDepth`／`fog_lut_rgba`／`fog_lut_argb4`／`fog_lut_bytes`／
  `FogLutSet`（两掩码变体×四表×两色深）。
- **`render/terrain_fog_mask.rs`（新）**：`MaskTexture`／`MaskRecord`／`MaskSet`（`rebuild`＝`FUN_6f72abd0`、
  `mark_block`／`mark_all`／`mark_rect`、`set_depth_setting`＝`FUN_6f73d850`、`set_boundary_flag`＝`FUN_6f73d8b0`）／
  `dirty_record`／`tex_dirty_union`／`dirty_blocks_for_rect`（返回 `i32` 块下标，32 位有符号乘加）／
  `fill_mask`＋`FillError`／`tex_upload_params`＋`TexParamError`／`row_convert_rgba8`／`row_convert_argb4`；
  创建站 `MASK_CREATE_SITES`（两链有静态引用的两处）与 `MASK_CREATE_SITES_UNREFERENCED`（I8 两宿主，登记不落）。
- **`render/terrain_cliff_shadow.rs`（新）**：`block_rect`／`block_quad_positions`／`BlockSlotUv`／`block_slot_uv`／
  `node_uv`／`visible_gate`／`conv_gate`／`fallback_gate`／`ShadowBlockPlan`／`ShadowPassPlan`／`shadow_pass_plan`／
  `dispatch_table`／`ReplaceUpload`／`CascadeTrace`／`ReplacePost`／`Bit0Inputs`／`Bit0Outcome`／`dispatch_bit0`。
- **`render/terrain_cliff_device.rs`（新）**：`DeviceCall`（7 原语）／`VertexFormat`／`StreamSpec`／`VertexStream`／
  `BoundaryEvent`／`boundary_events`／`event_text`／`mode_to_gl`／`primitive_count`／`TextureFlagBits`／
  `texture_flag_bits`／`default_bucket_color`／`solid_texture_flags`／`solid_texture_gl_pixels`／`light_point`＋
  地址、槽号与静态表锚。
- **`render/terrain_cliff_draw.rs`（改写）**：`DrawGap` 与 `CliffDrawOp::Unsupported` 退役，换 `Skirt{entry,gate}`／
  `BindShadowTexture{block}`／`BlockQuad{block}`；`plan_text` 保 w44f 规范形；新增 `cliff_entry_calls`／
  `cliff_pass_calls`／`shadow_pass_calls`、`AUDIT_SKIRT`／`AUDIT_WIRE`。
- **`render/terrain_geoset.rs`（只改注册表与调用点）**：`GeosetUnsupported` 销四项、`ShadowProjection` 改述，
  `GEOSET_UNSUPPORTED` 15→11；枚举文档、模块文档一行、库内 `unsupported_registry_pinned` 同步。
- **`render/terrain_cliff_band.rs`（只做对账直接补丁，零行为变更）**：模块文档五处＋`TypeTexture`／
  `DEFAULT_BUCKET_COLOR`／`replace_block`／`DirtyBit0::Done`／`dispatch_dirty_bit0` 文档对账。
- **`render/mod.rs`**：四条 mod 声明（CRLF 保持；`terrain_cliff_draw` 声明的注释行同步）。
- **`bin/game_client/main.rs`（只改对局入口审计段）**：`build_cliff_band_audit` 扩列四值，调用点注释同步。
  `rustfmt` 曾把非本窗的一段（`build_geoset_cpu` 的 `rebuild_corners`）并成一行——已按 HEAD 原形恢复。
- **测试**：新套件 `crates/war3/tests/render_terrain_cliff_shadow.rs`（16 测）＋机械生成的
  `render_terrain_cliff_shadow/vectors.rs`；既有套件断言同步两件（`render_terrain_cliff_band`：注册表 11 项、
  审计行整行；`render_terrain_geoset_source`：注册表 11 项）。库内新单测 11 个（fog_lut 2／fog_mask 4／
  cliff_shadow 2／cliff_device 2／cliff_draw +1）。
- **账目**：e0300.md 认领块＋消费注记八；EVIDENCE.md E-0300 行开发列；TRACKS.md 三处；世界渲染台账 w44 第⑧轮；本记录。

## 设计裁定（消费中落定，均有出处）

1. **w44f 四份规范串字节不变**：占位换真实操作后操作流会变，但规范串是与已登记探针冻结同形的锚，且任务书
   要求既有钉值保持。做法：操作流里 `DrawGap::Unsupported` 退役，换成真实操作（裙边调用点／掩码贴图绑定／
   块级 quad 段）；`plan_text` 仍按冻结语法输出，三种站点行保留原记号（`U`＝w44f 站点行字头，不再表示缺口，
   模块文档写明）。完整无丢失的调用序另走设备调用边界抽象，对拍 `e0300-w44g-models.py::cliff_face` 事件骨架
   与投影 pass 8 组判读。
2. **模块划分**：色源/LUT、掩码贴图、投影数据面、设备调用边界、发射序五件按职责分文件；行数 387–733
   （>500 的四件均为单一职责＋长证据契约表，评估后未再拆）。
3. **`dispatch_dirty_bit0` 保留为段级件**（不清位）：`terrain_cliff_band.rs` 只允许对账直接补丁，所以 bit0 支
   全序与清位落在新模块 `terrain_cliff_shadow::dispatch_bit0`，前者只改文档指向。
4. **`block_level_uv` 不动**：w41 R7 的 `terrain_geoset::block_level_uv` 读法与 K4 不符，按「只引用不重裁」不改，
   新写 `terrain_cliff_shadow::block_slot_uv`；影响登记为勘正候选。
5. **块下标类型**：`dirty_blocks_for_rect` 返回 `Vec<i32>`（asm `imul` 32 位有符号，矩形越界时为负），
   `MaskSet::mark_rect` 对越界下标不标。
6. **预期值通道**：I2 各节只有判定行——用外部生成器 import 登记模型复现同种子输入（40 块 UV／84 矩形／
   15 轮 quad〔24 轮中记录数 ≤130 的轮；33×17／64×64 的 9 轮输入过大未嵌〕／20 例 cliff 面／32768 回退门
   ／2048 GL 参数／184 分派的摘要）；迷雾填充另用同模型函数、本窗种子 12 例。

## 验证结果（只认命令实际输出；日志在 `.local/w9/`）

- **探针**：本窗零 REA job；预期值生成器 `.local/w9/gen_vectors.py`（含自检）产出
  `crates/war3/tests/render_terrain_cliff_shadow/vectors.rs`（769 行）。
- **主目录聚焦口径**（对局窗 B6 的 `world_runtime/` 在途并存，其半成品错误只在其文件）：
  - 新套件 `cargo test --workspace --test render_terrain_cliff_shadow` ⇒ **16 passed／0 failed**，EXIT=0，
    连跑三次全绿（`test-new-9-{1,2,3}.txt`；首跑 EXIT=101 未解析模块＝先红，`.local/w9/test-red-1.txt`）。
  - 定向同域 10 套件 `--no-fail-fast` EXIT=0、零 SKIP_ENV、零 LNK1104（`test-reg-1.txt`）：
    `render_terrain_cliff_band` 8／`render_terrain_cliff_shadow` 16／`render_terrain_cliff_types` 6／
    `render_terrain_geoset_band2` 8／`render_terrain_geoset_e0300` 6／`render_terrain_geoset_source` 5〔w41
    三图帧哈希＝E-0305 重钉后新钉值保持〕／`render_terrain_gpu_e0212` 4／`render_terrain_model_load` 5〔w44④
    钉值保持〕／`evidence_index_format` 5／`game_client_entry` 7（含 Booty Bay smoke 的 `SCENE-CLIFFBAND`
    整行＝扩列后钉值）。
  - 库内 `cargo test --workspace --lib terrain_` ⇒ **65 passed／0 failed**（`test-lib-3.txt`；含本窗 11 个
    新单测）。
  - `cargo check --workspace --all-targets` 的 10 条错误全在对局窗 B6 在途的
    `tests/motion_wire_e0250.rs`（`git diff` 归属核对，不代修）；本窗文件零警告、零错误
    （`check-all-1.txt`；警告分布 grep 全为他窗/既有件）。
  - rustfmt：新五文件＋测试文件 `--edition 2021` 已跑（单文件形）；`terrain_geoset.rs`／`main.rs`/
    `render_terrain_cliff_band.rs`／`render_terrain_geoset_source.rs` 以 `--check` 读数 0 差异；
    `render/mod.rs`（CRLF blob）行尾保持（`git ls-files --eol` 复核 `i/crlf w/crlf`）。HEAD 态本就 fmt
    干净的既有件核对用 `git show HEAD:…` 副本——含子模块的文件（`main.rs`）`--check` 因找不到子模块
    文件静默零输出，改以 `git diff` hunk 归属核对；rustfmt 曾并掉 `build_geoset_cpu` 一段（非本窗域），
    已按 HEAD 原形恢复。
- **全量门·隔离树（正式数）**：基点=开工 HEAD `839fe885`（==`origin/main`）＋仅本窗文件叠加（17 件：
  15 件代码/测试/文档＋`docs/TRACKS.md`＋台账；逐件 sha256 与工作树相同，`iso_refresh.py` 回读断言），
  树在 `.local/w9/iso`（独立 `target/`，testdata 为 Junction，拆树先删 Junction）：
  - `./war3rs.ps1 test`：**EXIT=0，317 块，3187 passed／0 failed／0 ignored**，零 LNK1104、零 SKIP_ENV
    （`iso-test-2.log`，11:09:06–11:15:43，sha256 `94f925ff97cbfad0…`；对账＝基线 839fe885 第 73 轮
    312 块 3157＋本窗新套件 16＋库内新单测 11＝3157+30=3187、312+5=317 ✓）。
  - `./war3rs.ps1 build`：**EXIT=0**（release Finished 47.40s；`iso-build-2.log`，11:16:31，sha256
    `36cc279afc464ec1…`；本窗文件零警告）。
  - 同树前一同读（F2 创建站补丁前，17 件中 15 件已同）：test EXIT=0 317 块 3186／0／0（`iso-test-1.log`，
    sha256 `b5f4d018…`）、build EXIT=0（sha256 `39e2157f…`）。
  - 特性门：默认特性（render）；`fontraster` 门内套件不在默认门、本窗未触及。

## 坑

1. 手写 f32 位型连错两个（`0.9375`／`0.0390625` 写成 `3f000000`／`3d800000`）——被 40 块 UV 向量拦下；
   常数一律按值定义、位型只放进断言。
2. `shadow_pass_plan` 首版在 pass 门不过时仍报回退调用——被投影 pass 8 组拦下（B10：回退调用在 pass 内）。
3. 库内单测三处手抄钉值错（W7 夹具的 `new_letter`／`EntryKind::Letter`、`MIN[3]`、`BUCKET_COLOR_TABLE[0xc]`）
   与生成器三处（cliff 面组元组序、脏矩形步后态切片、行变换入参像素数）——自检红先核自己的钉值，实现无误处
   不动实现。
4. 同套件两个语料测试并行时临时地图同名（`w44h_{pid}_map.map`）写/删竞速假红——临时名加原子序号。
5. heredoc 传含转义（`\r\n`／三引号）的 python 会被吃——脚本一律 Write 落文件再 `python -I`。
6. `git show HEAD:… > 副本` 后对含 `mod vectors;` 的文件跑 `rustfmt --check` 会因找不到子模块文件静默零
   输出，误判「HEAD 干净」——判 HEAD 是否 fmt 干净须连子模块一起取，或以 `git diff` hunk 归属核对。

- **落库后补跑（同日，main 被 B6/M8 推进到 `e314e956`、工作树全净后）**：主目录完整 `cargo check --workspace --all-targets` EXIT=0、零错误（此前 10 条错误全为 B6 在途件，已随 `26a8183e` 落库消解）；连带删本窗测试文件的两条警告（未使用导入 `FN_DIRTY_DISPATCH`／`FN_FALLBACK`／`FN_SHADOW_BLOCK`／`FN_SHADOW_PASS`／`FN_SLOT_ADDRESS` 与未读字段 `MapPin.ref_ids`）——本窗文件警告清零；新套件复跑 16/16（`test-new-10.txt`）。随本刀收敛提交入库。
