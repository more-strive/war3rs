# 菜单 M2 追刀⑦（2026-11-28）：设备态极性勘误＋逐趟带 TEXS 升序——任务记录

日期：2026-11-28（晚）。窗口：菜单像素面写码窗（用户回执「还是盖住的啊」＝菜单台账第 64 节未闭合项「逐趟带带内序」）。
零 REA job、零 War3.exe 启动/attach、零视觉模型/OCR/图像生成；像素只做确定性数值统计（menu_preview 为我方自产程序）。
取证＝查库（在库 raw 复读）＋零桥 capstone 直读盘面 Game.dll（`evidence/parsers/zero_disasm_func.py` 通道）。

## 目标

用户目测第 64 节包（本机重出包）后报「还是盖住的啊」——与第 64 节「用户回执所指现象本刀不改变」的预登记一致。
本窗从第 64 节留下的闭合路径 (a) 入手（第 49 轮跑 3 原始采样——任务书记为「他机」，**实为本机在档**：
`D:/tools/war3-runtime-ws/out/menu49-run3-summary.json` 与 `.local/menu-probe49-20261125/` 两份逐字节相同），
闭合带内序证据；闭合过程中回 raw 核比较器方向时暴露矛盾（升序下天穹后画会盖冰山，与原版观感不符），
顺藤追到**更深一层根因：E-0303 事实⑭ 设备态极性读反**。两处一并按证据落码。

## 开工核对

- `git reflog`：本机 11-26/27/28 三晚只有 `pull: Fast-forward`（最后 19:39 → HEAD=`636d5c0d`），工作树干净；
  **dist 里是 11-25 旧包**（`255a5da6…`，source `3483e520`）——11-26 以来的开发与出包在另一台机器上做。
  先按用户 19:4x 令「分析最新的代码打包看看」重出包作修前基线：`package-milestone` run1 EXIT=1（对旧基线
  mismatch，预期）→ run2 EXIT=0 `REPRO result=match`；`dist/menu-preview/menu_preview.exe` 9,554,432 B，sha256
  `9ea69a91b5f98b685b43643c88355aa2de4623820761a341748d185da03f635c`，manifest source=`636d5c0d`（代码面 `eb946421`）；
  dist／`target/release`／manifest 三方同哈希；headless 装配 `quads=165 textures=9`、`MODEL3D-BG … tex=42 … flip_tex=30`。
- 基准身份：War3.exe `487622df…e5e0f2`、Game.dll `e04d1716…d0c3a`——逐位符（本窗 sha256sum 实测）。
- 第 49 轮跑 3 原始采样：`menu49-run3-summary.json` sha256 `b3087fed6c8ea60060f519c0ee423174cc790807ea0d9d30818f679b72418207`（12,421 B）。
- 工具：capstone 5.0.7（本机 Python 原缺，本窗 `pip install capstone`）。

## 证据（查库 → 零桥补取 → 登记）

查库命中（零新 REA job；raw 在库）：

- **比较器 `FUN_6f137d50`**（raw `out-20261118102953-e0274e-statehop-8x3e.json`，sha256 `f4cc5761…89f27ba`）＋壳
  `FUN_6f1378b0`（raw `out-20261118102644-e0274d-submit-sort-zb0y.json`，`93d76f8e…c25b3`）：壳＝`真→-1`；非 bit1 组
  `a` 在前 ⇔ `[a.d4+0xc] < [b.d4+0xc]`（槽条目 +0x10 纹理对象指针**无符号升序**）→ 槽条目 +4 起 0x14 字节逐字节 →
  `[child+0xc] <= `[b 的]`（渲染对象指针升序）。
- **walker `FUN_6f1380a0`**（raw `out-20261117115916-e0265m-walkers-7zkb.json`，`b29fd314…4bdd51`＋零桥 asm）：
  `qsort(DAT_6fbc6be8, n, 4, FUN_6f1378b0)` 后 `local_10` 0→n 升序走表 ⇒ 升序绘制。
- **设备态机四体**：差分 `FUN_6f0eaa60`（raw `out-20261115045829-e0234m-predraw-l3zz.json`，`a13b416b…edc69d`）、
  抽取 `FUN_6f0eb3c0`＋深度写 `FUN_6f0ea4d0`（raw `out-20261115072535-e0234u-relays-p1wy.json`，`b1a63967…f64c8`）、
  位提取 `FUN_6f0ea2a0`（raw `out-20261115074435-e0231w-tail-bodies-buns.json`，`66854aa2…9af5c`）、
  初始状态重放 `FUN_6f0ea500`（摘要 `evidence/summaries/e0022-close-pseudo.txt`，`bedcedb6…927ea`）、
  OGL 虚表 45 槽（`evidence/summaries/e0106-col-vtable.txt`，`502722ce…f61be`：槽 37＝`FUN_6f0e57e0`、槽 38＝`FUN_6f0e5840`）。
- 第 52 轮在库钉值（`evidence/summaries/e0303-model-matfmt.txt`）：槽条目 +0x04 旗标公式、fmt=M(filter)。

零桥补取（本窗；脚本＋摘要在库，双跑同 sha256）：

- `evidence/parsers/e0303_devstate_polarity_extract.py` v1 → `evidence/summaries/e0303-devstate-polarity.txt`
  （**90/90 PASS**，sha256 `e5758eaf2685b000cad40bb20148e89100475d43c386ea07f2592e33208d8825`）：位提取/设置/暂存体、合成式、
  初值（基类构造 `[ctx+0x388]=0x7f`、`[ctx+0x504]=0x7f`；OGL 构造 `[ctx+0x574]=1`）、`[reg+0x388]` 写站全集、槽 37
  调用站 11 处逐站分类（无一是设备对象；设备基态位只经全局包装 `FUN_6f0e3480` 改位 0）、模型路喂槽 38 的两条路径、
  IAT 名解析（glDepthFunc/glDepthMask/…）。
- `evidence/parsers/e0274_menu49_q1_texorder.py` v1 → `evidence/summaries/e0274-menu49-q1-texorder.txt`
  （**62/62 PASS**，sha256 `3b96401539170ec2874dca837b3e526a7f1311a9e87e77bfa9bd20a20e01945f`）：第 49 轮跑 3 的 13 条逐趟带
  记录——child 下标＝几何集下标（空洞＝距离带件集）、槽下标＝材质首次使用序、旗标/fmt 13/13 对合、纹理对象地址≡
  `0x24bf0110＋TEXS 下标×0x40`（静态 10 格点零失配＋水面格点 37∈翻页域 18..47）、比较器序＝[4,16,5,17,1,3,9,15,10,0,11,14,2]。

## 证据契约（写码前定稿）

- **契约 A·设备态极性（E-0303 事实⑭勘误）**：CGxDeviceOpenGl 的逐 draw 渲染态＝**基态 ∧ ¬材质记录首 dword**。
  基态掩码 `[ctx+0x388]`（槽 37 `FUN_6f0e57e0` 逐位设置；基类构造置 `0x7f`＝位 0..6 全开；.text 内无槽 37 调用站
  改写位 2/3/4——立即数站 6 处全为位 1（雾）、包装体 3 站全为位 0（2D 绘图临时关光照））。材质记录首 dword＝
  槽条目 +0x04 旗标（槽 38 `FUN_6f0e5840` 暂存 0x14 字节；模型路两条喂入路径首域同此）。差分体 `FUN_6f0eaa60`
  位值 `v=bit(基态)∧¬bit(旗)`，**仅当 v≠影子位值才发射**：bit2→`glDepthFunc(v?0x203 LEQUAL:0x207 ALWAYS)`、
  bit3→`FUN_6f0ea4d0(v)`＝`v≠[ctx+0x574]` 才 `glDepthMask(v)`、bit4→GL_CULL_FACE、bit0→GL_LIGHTING、bit1→GL_FOG。
  ⇒ 旗 0（filter 0/1、无 shading 位）＝零覆盖＝**LEQUAL＋写深度＋CULL 开**；旗 0xA（加色）＝关雾＋关深度写；
  旗 0x10（TwoSided）＝CULL 关；旗 1（Unshaded）＝关光照。
- **契约 B·逐趟带带内序（E-0274 事实④）**：非 bit1 组按纹理对象指针升序，同指针件按渲染对象指针升序。
  文件域代理：纹理对象指针→部件本帧有效纹理的 **TEXS 下标**（创建序：编排 `FUN_6f13cc20` 按 doc 纹理 0x10c 步
  →运行期地址≡基址＋TEXS×0x40）；渲染对象指针→登记序（未观测：child 块按几何集序、`[child+0x114]` 子结构随 k
  单调为旁证——**推断级**）。
- **门**：两处都只作用于菜单材质路径（`ModelMesh::build_menu` 构造的渲染器）；对局模型管线不动。带序仍只给主菜单
  背景模型渲染器开启（`queue_bands`）。
- **产品承载（非引擎事实，如实）**：CULL——引擎对非 TwoSided 件开剔除；正面绕序/glFrontFace 调用站未取证
  （E-0235 首点灯「绕序关剔除」工程承载沿留）⇒ 产品剔除保持关；只纠正「TwoSided 反被剔除」的极性。
- **不落／未决**：①GL_DEPTH_TEST 使能切换站（初始重放 `glEnable(0xb71)` 置开）；②正面绕序与 glFrontFace/glCullFace
  调用站；③基态位 6 语义；④多层层材质趟≥1 的暂存地址与槽条目步长 0x24 错位（单层语料不触发）；⑤记录域/记录
  影子初值来源（基类构造体内无显式写）；⑥距离带带内序（键 `[渲染对象+0x120]`→视距²，第 64 节沿留；语料域内加色
  可交换）；⑦bit1/kind3 组不在菜单语料（flags∈{0,1}），代理记录按非 bit1 组构造。

## 验收（预登记；先红后绿）

新套件 `crates/war3/tests/menu_band_order_e0274.rs`：

1. **深度态极性·纯函数**：`MenuMaterial` 旗→有效态表：旗 0＝比较开＋写深度；0x8＝不写；0x4＝不比较；0xA＝不写＋
   比较开；0x10＝（产品承载）剔除关。
2. **深度态极性·语料锚**：`MainMenu3D_exp` 经菜单构造器的 13 件逐趟带件比较＝LessEqual、写深度＝真（gs9/gs15 亦然）；
   5 件加色件写深度＝假、比较＝LessEqual；全 18 件剔除＝关。
3. **深度态极性·WARP 接线**：合成模型两件不透明共面重叠四边形——修前（恒过不写）后画的几何集 1 留存；修后深度
   比较对共面件仍后画留存（LEQUAL 等深度通过）⇒ 改用**非共面**对：几何集 0 在前、几何集 1 在后、登记序先 0 后 1
   ⇒ 修前中心＝几何集 1 色（后画覆盖），修后中心＝几何集 0 色（几何序）。
4. **带内序·纯函数**：`draw_order_bands_sorted(档表, 隐藏表, TEXS 键)`：键升序、同键登记序、逐趟带先于距离带。
5. **带内序·语料锚**：`MainMenu3D_exp` 静态 TEXS 键下序＝[4,16,5,17,1,3,9,15,10,0,11,14,2]＋[6,7,8,12,13]（第 49 轮
   运行期指针序）；TEXS 键表由档内 GEOS→MTLS→TEXS 独立重导（与 Python 摘要的转写表互证）。
6. **带内序·翻页不变量**：KMTF 30 键逐个作为水面有效纹理 ⇒ 水面恒末位、恒后于 gs14。
7. **带内序·WARP 接线**：合成模型两件不透明共面四边形，几何集 0 用高 TEXS 贴图、几何集 1 用低 TEXS 贴图 ⇒
   带序关闭＝后画的几何集 1 留存（登记序）；开启＝几何集 1 先画、几何集 0 留存。
8. **运行期采样对合**：第 49 轮跑 3 的 13 条 (child 下标, 纹理对象指针) 向量（转写自摘要）按指针升序排序＝第 5 条序。
9. **守卫**：构造缺省 `queue_bands()==false` 走登记序；非菜单构造（对局管线）深度态不变（Less＋写、不剔除）。

既有套件保持：`menu_queue_bands_e0303`、`menu_bg_material_table_e0303`、`drawpass_e0274`、`render_frame3d`、
`menu_texanim_e0303`、`menu_layer_flipbook_e0303`、`menu_layer_alpha_e0303`、`model_mesh_segments_e0285`、
`game_client_menu`／`game_client_menu_mouse`／`menu_nav_e0270_e0271`／`preview_runtime_e0008_e0094`（fontraster 门内）。

## 实现范围

- `crates/war3/src/render/model3d.rs`：`DepthCompare`／`PartDepthState`／`menu_effective_state(flags)`（有效态＝
  `MENU_BASE_STATE` ∧ ¬旗；产品承载 `MENU_BASE_STATE`＝LEQUAL＋写深度＋不剔除——剔除位见契约「产品承载」）；`PartPipeline`
  改持 `state: PartDepthState`，菜单支经上式（旧式＝旗位当使能位的绝对映射，作废），对局支不变（Less＋写＋不剔除）；
  新字段 `part_tex_ids`（构造＝层静态纹理号；`update_flipbook` 每帧改写为有效纹理号）；`render` 在 `queue_bands` 开启时
  走 `draw_order_bands_sorted`；审计面 `part_depth_states()`／`part_texture_ids()`。
- `crates/war3/src/render/drawpass.rs`：`q1_proxy_record(part, texture_id)`（比较器两个堆地址项的文件域保序代理）＋
  `draw_order_bands_sorted(档表, 隐藏表, TEXS 键)`；`draw_order_bands`／`q1_compare` 本体不动，只改注记。
- `crates/war3/src/render/layer_anim.rs`：`LayerAnimTable::static_texture_id(part)` 访问器。
- `crates/war3/src/render/mod.rs`：重导出上三项。
- 新套件 `crates/war3/tests/menu_band_order_e0274.rs`；既有锚 `crates/war3/tests/render_frame3d.rs`
  `menu_material_blend_alpha_depth_and_culling` 的深度／剔除段按勘正改写（旧三条「加色写深度」「旗 0 不写深度」
  「0x10 剔除背面」作废；混合／alpha 测试段不动）。
- 证据面：`evidence/parsers/e0303_devstate_polarity_extract.py`／`e0274_menu49_q1_texorder.py`＋两份摘要；
  `docs/evidence/e0303.md`（第 52 轮契约第 8 条指针＋文末「勘误·事实⑭设备态极性」事实㊻–㊽）／`e0274.md`（增补节）／
  `evidence/experiments/menu49-runtime-probe.md`（补读节）／`docs/EVIDENCE.md` 两行 token。零 `menuflow/` 触碰。

## 验证结果（只认命令实际输出；日志 `.local/pkg-analyze-20261128/`）

- **先红后绿**（`red-1.log`／`green-2.log`）：把三个实现文件退回 HEAD，以只依赖旧 API 的两条 WARP 行为测试跑旧实现
  → **0 passed／2 failed**——`warp_depth_test_keeps_near_part` 中心 `[40,200,40]`（恒过不写 ⇒ 后画远件盖掉近件）、
  `warp_band_order_sorts_by_texs` 中心 `[200,40,40]`（带内仍是登记序）；恢复新实现 → 新套件 **11/11**（WARP 真跑，无 SKIP_ENV）。
  （新套件首跑 4 红＝测试自身断言错：对照序漏距离带件、水面静态 TEXS 号是 0、末位应指逐趟带内——按真值改断言，未动行为码。）
- **既有锚改写后**：`render_frame3d` 9/9。
- **默认门**：`war3rs.ps1 test` 首跑 **EXIT=101**＝`evidence_index_format::列内容_开发增补单段上限`（本窗把 E-0274 开发列
  写成 47 字超 45——索引行纪律，缩为「带序+带内序」后 5/5）；`cargo test --workspace --no-fail-fast` **EXIT=0，305 块
  3095 passed／0 failed／0 ignored**、零 LNK1104（`full-test-nff.log`）；正式口径重跑 `war3rs.ps1 test` **EXIT=0，305 块
  3095／0／0**（`gate-test.log`）；`war3rs.ps1 build` **EXIT=0**（release 39.15s，`gate-build.log`）。
- **特性门**（预览包特性集 `render fontraster win32`，不在默认门内）：`cargo test -p war3 --features "render fontraster win32"
  --no-fail-fast` **EXIT=0，307 块 3044 passed／0 failed**（`gate-feat.log`）——`menu_band_order_e0274` 11/0、
  `menu_queue_bands_e0303` 5/0、`render_frame3d` 9/0、`game_client_menu` 11/0、`game_client_menu_mouse` 9/0、
  `menu_layer_flipbook_e0303` 9/0、`menu_texanim_e0303` 6/0、`font_cjk_atlas_e0275` 3/0。
- rustfmt（1.10）`--check`：本窗六个 Rust 文件过（`render/mod.rs` 的两处差异为既有项——rustfmt 版本间 import 排序互翻
  与其递归扫到的 `terrain_normal.rs`，非本窗改动，不碰）；测试文件盘面行尾保持 CRLF。
- 证据脚本：极性摘要 **90/90 PASS**（sha256 `e5758eaf2685b000cad40bb20148e89100475d43c386ea07f2592e33208d8825`）；
  采样对合摘要 **62/62 PASS**（sha256 `3b96401539170ec2874dca837b3e526a7f1311a9e87e77bfa9bd20a20e01945f`）；各双跑逐字节相同。

## 出包与同口径读数

（出包后回填）
