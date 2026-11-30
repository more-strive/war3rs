# 菜单写码窗 M4（2026-11-30）：CULL 承载消费刀＋背景层屏域扩张＋旗式公式勘正——任务记录

日期：2026-11-30。窗口：菜单像素面写码窗（接 M3 取证窗，菜单台账第 70 节）。纯消费：只认已登记证据，零 REA job、零 War3.exe 启动／attach、零视觉判读；像素只做确定性数值统计。
写码纪律：先写证据契约与验收输入／预期（本记录「证据契约」「验收」两节先于任何 `crates/` 改动落笔），先红后绿。

## 目标

三件同窗小刀：①菜单模型路径开背面剔除（CULL 承载契约，产品 wgpu `FrontFace` 枚举以验收向量数值钉死）；②三层背景层的屏域由 `[0,2]` 扩到全部胶合屏；③`MenuMaterial::from_layer` 旗式公式的 depth-write 位由 shading bit31 勘正为 shading 位 7（0x80）。连带改写旧测试锚与过时注记。

## 开工核对

- HEAD：开工 `51dd77a5`（=origin/main）。开工复核发现本窗上一班证据一处勘误（见下节），勘误提交 `3c0748c8` 已推送；写码基点＝`3c0748c8`。
- 目标身份：Game.dll sha256 `e04d1716…b09d0c3a`（勘误探针逐跑断言）；语料 `testdata/WarcraftIIIFrozenThrone`（1.27）。
- 工作树：干净（仅他窗未跟踪的 `.zcode/plans/parallel-development-prompts-20261128.md`／`-20261130.md`，不碰）。
- 工具链：`D:\c-migrated`（cargo／rustc 1.100.0），调用前显式导出 `CARGO_HOME`／`RUSTUP_HOME` 并把工具链真身目录前置 PATH。

## 开工复核勘误（M3 证据；提交 `3c0748c8`）

- **错处**：M3 探针的透视构造实参取 aspect＝600/800（E-0295 事实⑥旧注「高/宽」），而 E-0295 增补注记五已定谳为 800/600（宽/高），产品 `bg_camera_mvp_e0295` 也按此接线。
- **受影响**：只有「在屏」口径数值（E-0303 增补事实 C 的在屏顶点数、事实 B／契约第 3 条的 NDC 有向面积：±0.269419→±0.284534）。正面判据与全部结论不受影响（绕序符号与 aspect 无关）。
- **改法**：探针 v1.1 与摘要重生成（144/144，双跑同 sha256 `c9975690919fd77f344b0c3f9b535dc03326a4e2fd4391ac74bd7e2e2ab7f73a`）；E-0303 增补节就地改正＋文末勘误注记；E-0304／E-0233 哈希指针同步；M3 任务记录补记。本窗余下一切以 v1.1 数值为准。

## 证据契约（写码前落笔）

**契约 C——CULL 承载**（`docs/evidence/e0303.md`「增补·设备态沿留闭证」事实 A／B／C 与「CULL 承载契约」；摘要 `evidence/summaries/e0303-devstate-cull-ev.txt` v1.1）：
1. 有效剔除使能＝基态位 4（恒 1）∧ ¬组记录旗位 4 ⇒ `menu_effective_state(flags).cull_back == (flags & 0x10 == 0)`。TwoSided 件（shading 0x10）剔除关。
2. 正面判据（顶点序＝PVTX 索引序，世界空间）：透视相机路 `dot((v1−v0)×(v2−v0), eye−v0) > 0`；正交路 绕序法向 z 分量 `> 0`。剔除面＝背面。
3. 验收向量（引擎真实字节执行读数）：透视路——菜单相机静态位 eye (4204.580078125, 506.31298828125, 414.7569885253906)、at (−1802.1300048828125, 349.0220031738281, 940.4559936523438)、up (0,0,1)，fov 1.0465600490570068、aspect 800/600、近 331、远 70000；三角形 (c−e1−e2, c+e1−e2, c−e1+e2)（c＝eye+3000·f，e1＝300·s，e2＝300·u）为正面（NDC 有向面积 +0.284534），交换后两顶点为背面（−0.284534）。正交路——恒等视图＋`ortho(0,1,0,1,0,500)`，三角形 (0.2,0.2,498)／(0.4,0.2,498)／(0.2,0.4,498) 为正面（+0.16），交换后为背面（−0.16）。
4. 产品枚举：wgpu `FrontFace` 须用第 3 条两三角形在自家管线数值钉死——正面者开剔除后存活、背面者被剔除；证据档不替产品选枚举值。
5. 语料影响：开 CULL 只改变 gs0／1／2／3／4／5／10／11／16／17 的背面三角形是否提交；无整件消失的在屏件；角层可见件与 Logo 全正面。
6. 范围：只改菜单模型路径（`render/model3d.rs` 的 `MENU_BASE_STATE`／`menu_effective_state`）；对局实体路径（非菜单构造）不变；D3D 派生体不在内。

**契约 S——三层帧显隐**（`docs/evidence/e0233.md` 第 70 轮增补节事实⑤与消费注记）：三层帧显隐写方只有 CGlueMgr 构造（无 `-loadfile`→显）与 ScoreScreen 退场族 `FUN_6f2e2790`（当前屏≠7→显）；SetScreen 不触 ⇒ 常规启动下三层在全部胶合屏常显。可落码分支＝屏域扩到全部胶合屏；仍阻塞＝逐屏动态显隐（`FUN_6f2e2790` 进入时序）与 `-loadfile` 启动——不建模。

**契约 F——组记录旗式**（E-0303 增补事实 F，真实字节执行 297 例）：`旗 = (filter==2 ? 8 : 0) | (3≤filter≤6 ? 0xA : 0) | (shading&0x10 ? 0x10 : 0) | (shading&0x20 ? 2 : 0) | (shading&0x40 ? 4 : 0) | (shading&0x80 ? 8 : 0)`。depth-write 关闭位（旗位 3）的 shading 来源＝位 7（0x80），不是 bit31。

## 验收输入／预期（写码前落笔）

| 编号 | 输入 | 预期 |
|---|---|---|
| T1 | `menu_effective_state` 对旗 0／0x1／0x2／0x8／0x4／0xA／0x10／0x1A／0xC | 基态＝LEQUAL＋写深度＋`cull_back=true`；0x8／0xA 关写；0x4／0xC 比较恒过；0x10／0x1A `cull_back=false` |
| T2 | `MenuMaterial::from_layer`：filter 0..=8 × shading {0,1,0x10,0x20,0x40,0x80,0x37,0x8000_0000,0x8000_0037,0x8000_0010,0x93}（297 例） | 旗值逐一等于契约 F；其中 shading=0x8000_0000 且 filter∈{0,1,7,8} → 旗 0；shading=0x80 → 旗位 3 置位 |
| T3 | WARP 透视路：契约 C 第 3 条相机与三角形（红色纯色贴图），32×32 目标，中心像素 | 仅正面三角形 → 红；仅背面三角形 → 清屏色；两者同画（等深度、背面后画）→ 红（背面被剔除）；`set_queue_bands(true)` 同结果 |
| T4 | WARP 正交路：`set_view_proj(ortho_e0233(0,1,0,1,0,500))`，三角形 (0.2,0.2,498)／(0.4,0.2,498)／(0.2,0.4,498) 与交换序，64×64 目标，样本像素＝模型点 (0.26,0.26) 所在格 | 正面 → 红；交换序 → 清屏色 |
| T5 | 守卫：非菜单构造 `ModelMesh::build`（对局管线） | 深度态仍 Less＋写深度＋`cull_back=false` |
| T6 | 语料接线：`MainMenu3D_exp` 菜单构造后逐部件 `part_depth_states` | gs8／gs9／gs15（TwoSided）`cull_back=false`，其余 15 件 `true`；`test-data` 缺席时 skip-with-reason |
| T7 | 屏域函数对 `Some(0..=16)` 与 `None` | 有当前屏即显示；`None` 不显示 |
| T8 | `render_frame3d` 旧锚改写：恒等视投满视口四边形 | shading 0x80 关深度写（绿留存）；0x8000_0000 不关（红留存）；非 TwoSided 背面被剔除（清屏色）；TwoSided 背面仍画（红）；正面画（红） |

## 实现范围

`crates/war3/src/render/model3d.rs`（`MENU_BASE_STATE`、`menu_effective_state` 注记、`MenuMaterial::from_layer`、管线 `front_face` 注记）、`crates/war3/src/menuflow/window.rs`（屏域）、测试（新 `crates/war3/tests/menu_cull_e0303.rs`；改 `menu_band_order_e0274.rs`、`render_frame3d.rs` 旧锚）。

## 验证结果（聚焦口径，全量未跑；日志在 `.local/menu-consume-devstate-20261130/`）

- **先红后绿**：新套件 `menu_cull_e0303` 在落码前 0/5（`test-cull-red.log`；逐条红因＝旗式未改、剔除未开、背面件未被剔），落码后 5/5（`test-cull-g1.log`、格式化后复跑 `test-cull-g2.log`）。`render_frame3d::menu_material_blend_alpha_depth_and_culling` 旧锚三条按契约改写（bit31→位 7；非 TwoSided 背面＝清屏色）。
- **产品 `FrontFace` 枚举钉值**：`FrontFace::Ccw`＋`Face::Back` 下，引擎正面三角形（透视路／正交路两条验收向量）开剔除后存活、交换绕序者被剔除（WARP，`menu_cull_e0303` 两条 WARP 测试）——不改枚举。真后端（Intel Arc 130T，Vulkan）见下条首帧读数：变化面 2.475%、最大通道差 24，无整片翻面迹象。
- **聚焦回归**（`cargo test --workspace --test …` 13 套件，`test-focused-a.log`）：**110 passed／0 failed**——`menu_cull_e0303` 5（新）、`menu_band_order_e0274` 11、`render_frame3d` 9、`menu_bg_material_table_e0303` 3、`menu_shading_e0304` 9、`menu_queue_bands_e0303` 5、`menu_layer_alpha_e0303` 4、`menu_layer_flipbook_e0303` 9、`menu_texanim_e0303` 6、`anima_billboard_e0302` 8、`anima_seqclock_e0302` 14、`render_device_e0106` 17、`game_client_menu` 10；EXIT=0。库内单测 `cargo test --workspace --lib model_bg_layers_visible`：1 passed（`test-lib-unit.log`）。
- `cargo check --workspace --all-targets`：EXIT=0，触及文件零警告（36 条既有警告均在他人文件；`check-a.log`）。rustfmt：触及五文件 `--check` rc=0，新测试文件已格式化。
- **首帧同口径读数**（第 54 节配方，`readout54.py` 逐字节未改；取帧封装＝M2 窗 `captureM2.sh` 改输出目录的自产副本 `capture.sh`；命令行 `--datadir … --dump-frame <前缀> --frames 5`，Intel Arc 130T／Vulkan，窗口 800×600）——只做确定性数值统计：

| 读数 | 修前（HEAD `3c0748c8`，包 `c37e28a9…`） | 修后（`3687539f` 包 `dc0a8189…`） |
|---|---|---|
| 首帧 sha256（5 跑） | `603dcd77…205f09e` 5/5 | `d32c4d8c…cc6f86` 5/5 |
| 上带三格 luma601 | 166.0／170.4／139.4 | 165.9／169.7／139.0 |
| 中行首格 RGB | (156.9,156.8,180.8) | (156.9,156.8,180.8) |
| 全帧均 RGB | (114.5,119.7,142.3) | (114.4,119.6,142.2) |
| bright（luma601>140） | 61,963 | 61,963 |

  逐像素差（`framediff.py`，`framediff-pre1-post1.txt`）：11,878／480,000 像素（2.475%）变化，最大通道差 24、均 4.16；变暗 11,724、变亮 154；包围盒 x∈[159,517]、y∈[0,427]（3D 背景区），按钮列与右侧 UI 面零变化。**判读（只报数与方向）**：与「开 CULL 后单面件的背面三角形不再提交」相容（E-0303 增补事实 C：受影响件 gs0／1／2／3／4／5／10／11／16／17），未做原版同相位对拍。

- **选项页（屏 3）首帧**（离屏驱动 `drive.py`：按本进程 PID＋类名 `Window Class` 定位窗、首次轮询到即移至 y=−30000〔矩形采样 3,956／3,697 次零在屏〕、同步投递鼠标消息点 OptionsButton(683,319)→`MOUSE-CLICK-FIRED case=0x4`→`SCREEN-SWITCHED 2→3`，`--dump-frame` 逐屏首帧）：纯黑像素 **440,461／480,000（91.76%）→ 8,341／480,000（1.74%）**；非黑像素均 RGB (14.1,14.7,48.0)→(121.4,126.4,151.0)。即屏域扩张后选项页画出三层背景。驱动坑两条：本机显示缩放 200%，DPI 不知情的驱动进程看到的客户域是 400×300，跨进程鼠标消息坐标被系统按 2 倍放大（实投 (342,160)→产品读 (684,320)）；`PostMessage` 投递不被处理，须用 `SendMessageTimeoutW`（`SMTO_BLOCK`）。
- 预览包（`war3rs.ps1 package-milestone`）：修前基线 run1 EXIT=1（对旧包 `697a1ad7…` 失配，预期）→ run2 EXIT=0 `REPRO result=match`；本刀代码提交 `3687539f` 后 `crates/` 无在途改动出包，run1／run2 均 EXIT=0 `match`（二进制与提交前工作包逐字节同）——`dist/menu-preview/menu_preview.exe` sha256 `dc0a81890dd99e15319a075002b6e7361d424772b91cec7da1d5713d94839c5e`，manifest `source-commit=3687539f595669622935524e918866691b37a535`、`features=render, fontraster, win32`、`build-profile=release`。终包复核取帧（`final1..5`、`optfinal1`）：主菜单首帧 5/5 同 sha256 `d32c4d8c…cc6f86`、读数逐项同上表；选项页首帧纯黑 8,341／480,000（1.74%）。**用户尚未目测本包**。

## 登记

- `docs/evidence/e0303.md`：第 70 轮增补节文末追加「消费注记（2026-11-30 菜单 M4 写码窗）」；开工复核勘误另成「勘误注记」（提交 `3c0748c8`）。
- `docs/evidence/e0233.md`：文末追加「消费注记（2026-11-30 菜单 M4 写码窗）」；哈希指针随勘误同步。
- `docs/EVIDENCE.md`：E-0303／E-0233 两行增补列 token（`evidence_index_format` 5/5）。`docs/TRACKS.md`：TR-RENDER 可写刀句、待取证①句、前沿①句与 TR-GLUE 前沿行⑤句。
- `.zcode/plans/menu-parity-ledger.md`：第 71 节。`evidence/parsers/e0303_devstate_cull_ev_extract.py` v1.1 与摘要重生成（勘误）。

## 收班（提交／推送／清理）

- 提交：`3c0748c8`（M3 证据勘误：探针 v1.1、摘要、三份证据档、M3 任务记录补记）→ `3687539f`（码＋测试＋本记录）→ `e374f151`（文档登记＋本记录登记／收班节）→ 本补记提交；均推送，`git ls-remote origin main` 逐次复核。
- 产物留存：预览包见 `dist/menu-preview/`（见上）；修前基线 exe 副本 `.local/menu-consume-devstate-20261130/pkg-pre-3c0748c8.exe`（sha256 `c37e28a9…`）；读数记录 `readout/`（取帧 `.meta`／运行日志／`readout-pre.txt`、`readout-pre-vs-final.txt`、`framediff-pre1-post1.txt`、`optpage-black.txt` 与代表性帧 `pre1.s2`、`final1.s2`、`optpre1.s3`、`optfinal1.s3`）；验证日志与脚本副本（`capture.sh`／`drive.py`／`framediff.py`／`sumlog.py`）。终包 exe 即 `dist/menu-preview/menu_preview.exe`（sha256 `dc0a8189…`）。
- 清理：`.local/menu-devstate-ev-20261130/corpus/`（勘误重跑时解出的两档 FDF，游戏资产不入库）与本窗冗余帧副本、exe 工作副本、blob／草稿脚本一并删除；两目录余 18MB 记录。
- 工作树复核：`git status --porcelain` 仅余他窗未跟踪的 `.zcode/plans/parallel-development-prompts-20261128.md`／`-20261130.md`，无本窗残留。
- 下一窗入口：用户目测本包（主菜单与选项页）；原版同相位、同宽高比机械对拍（他机／用户手动）；取证窗候选＝E-0304 未决⑮⑯；对局实体路径的绕序与剔除面未取证（管线维持不剔除）。
