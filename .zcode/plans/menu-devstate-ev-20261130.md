# 菜单像素面取证窗 M3（2026-11-30）：设备态与装载器沿留闭证——任务记录

日期：2026-11-30。窗口：菜单像素面纯取证窗（任务书「M3 窗」）。零 `crates/` 触碰、零 REA job（共享桥未动）、零 War3.exe 启动／attach、零视觉模型／OCR／图像生成／截图判读。
取证＝查库先行＋零桥 capstone 直读盘面 Game.dll＋`evidence/parsers/uc_emu32.py`（unicorn 2.1.4）执行真实字节。

## 目标

闭菜单台账第 65／67 轮登记的设备态与装载器沿留未决，给下一把菜单写码刀铺契约。六问按值序：Q1「Color 偏好三通道施加链」（E-0304 未决⑬）；Q2 CULL 正面绕序（E-0303 未决②，负结论须双通道）；Q3 GL_DEPTH_TEST 使能切换站（未决①）；Q4 基态位 6 语义（未决③）；Q5 选项页背景层显隐（第 67 节未决⑥）；Q6 槽带条目 +0x04 逐层写方与距离带带内序的运行期读点配方。用户未回执第 69 轮包 `42895e32…` 的目测，班中无新缺陷回执。

## 开工核对

- HEAD：开工 `d85ceec7`（=origin/main）；续作时 `af3246b7`；落笔提交前 `e523ff04`（W7 已入，工作树复净）。共享文档一律自提交时的 HEAD blob 构造增量。
- 目标身份：Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`、War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（探针 A 节逐跑断言 Game.dll；War3.exe 本窗未用）。
- 项目记忆 `war3rs-window-common-prompt` 在档并已照做。

## 证据 ID、资源与依赖

- **证据 ID**：E-0303（第 70 轮增补节：事实 A–F＋CULL 承载契约）、E-0304（增补五：事实㉙–㉛＋「Color 偏好」消费契约）、E-0233（增补节：事实④⑤＋事实②勘误）。引用 E-0126（`FUN_6f2e2790` ScoreScreen 退场族）、E-0177（显隐极性）、E-0216④、E-0233 消费注记四、E-0254／E-0268（位 6 缩放门旧读法）、E-0295 事实⑥（透视构造与 aspect 口径）。
- **查库命中（零新 job）**：`evidence/summaries/e0004-gluemgr-funcs.txt`、`e0303-devstate-polarity.txt`（第 65 轮）、`e0303-model-matfmt.txt`（第 52 轮）、`e0304-model-light-chain.txt`；`evidence/experiments/e0304-rt-menu-lights-fog.md`（第 66 轮运行期读数）；解析器 `e0303_devstate_polarity_extract.py`、`e0304_model_light_chain_extract.py`、`uc_emu32.py`、`probe_e0302_keyrange_corpus.py`、`probe_e0302_corner_death_pose.py`、`probe_e0302_camera_emu.py`、`probe_e0130_mpq_effective.py`。
- **外部参照（只用于标名与缺省值，非取证源）**：Khronos OpenGL 参考页 glFrontFace／glCullFace（`registry.khronos.org/OpenGL-Refpages/gl2.1/xhtml/`，2026-11-30 取阅：初值 GL_CCW／GL_BACK）；本机 Windows SDK `10.0.19041.0/um/GL/gl.h` 的 `#define`（枚举名逐值核对）。
- **语料（临时解出到 `.local/`，收班删除）**：`War3x.mpq` 版 `MainMenu3D_exp.mdx`（798240B `d974d486…`）、`TopLeftPanel-Expansion.mdx`（360016B `b028fb84…`）、`WarCraftIIILogo_exp.mdx`；`War3Patch.mpq` 版 `TopRightPanel-Expansion.mdx`（339976B `cc779477…`）、`UI\MiscData.txt`（9954B `d097d3cb…`）、`UI\FrameDef\Glue\OptionsMenu.fdf`（27371B `9fbd1b70…`）；`War3xLocal.mpq` 版 `StandardTemplates.fdf`（42243B `5abcba7a…`）。
- **REA 依赖**：无（零 job；Ghidra 伪码与 xrefs 不需要——全部结论出自字节直读与执行）。

## 产物

- `evidence/parsers/e0303_devstate_cull_ev_extract.py` v1（sha256 `94287c2007aeecedd4bc9693c6c9964d21a75add5bbcd5e73b68ffc27bb37181`）：A 身份／B Q1 装载器与帧三元组／C Q2 静态／D 执行对拍（lookAt、透视、正交、GL 上传、帧效果走查门、清色体）／E Q6／F Q3／G Q4／H Q5＋FDF／I 语料朝向／J 结论／K 断言清单。
- `evidence/summaries/e0303-devstate-cull-ev.txt`：**143/143 PASS**；带 `--install` 与两档 FDF 参数双跑同 sha256 `ac6b3bea78e77cf5abcef96dba54d3a2076da2223c6fb6bd8473ff6a8bfc4977`（digest `fb176faa92e98cd4`）；不带语料的静态跑 126/126（digest `82b6ec31bcf78b3e`）。
  - 复现：`python -I evidence/parsers/e0303_devstate_cull_ev_extract.py testdata/WarcraftIIIFrozenThrone/Game.dll --install testdata/WarcraftIIIFrozenThrone --fdf <OptionsMenu.fdf> --templates <StandardTemplates.fdf> --summary`

## 结论（只报事实与相容性，不归因、不解释读数）

- **Q1**：装载器 `FUN_6f2c2d10` 尾段无「Color 偏好」——是 `UI\MiscData.txt` `[MenuZFog]` 五键的装载（态号 1／0／2／3／4；「态 kind6」是把 float 设态体的值类型标签当成了态号），对象 CFog 经 `FUN_6f0a25b0` 挂到 Background 帧。**时序闭**：三层帧＝CSpriteFrame（虚表 `0x6f95a8a4`），三元组＝槽 11 施加→槽 12 提交并冲刷绘制→槽 13 还原；两走查器只被冲刷体 `FUN_6f139800` 调用。⇒ 背景模型批画在 `[MenuZFog]` 施加与还原之间，角层不受其作用。与 E-0304 事实㉘ 运行期读数**相容**；第 67 节残差候选②**不相容→销案**。
- **Q2**：glFrontFace／glCullFace 双通道负结论（导入表＋镜像名串）；缺省正面 CCW、剔除面 BACK。真实字节执行给出正面判据：透视相机路 `dot((v1−v0)×(v2−v0), eye−v0)＞0`，正交路 绕序法向 z＞0。语料：背景模型全程全背面件仅 gs12／gs13（全程采样均在视点后）；含视点前背面三角形的单面件＝gs0/1/2/3/4/5/10/11/16/17；角层可见件与 Logo 全正面。
- **Q3**：`GL_DEPTH_TEST` 全 .text 只有重放体尾的无条件 `glEnable`（上下文每次激活）；无关站。
- **Q4**：基态位 6＝「投影原样装载／清屏取设备清色」功能门，GL／D3D 各两读点；构造置 1 后无清零写方。
- **Q5**：三层帧显隐写方只有两站——CGlueMgr 构造（无 `-loadfile`→显）与 ScoreScreen 退场族 `FUN_6f2e2790`（当前屏≠7→显）；SetScreen 不触 ⇒ 常规启动下三层在全部胶合屏常显。选项页 FDF 无满屏不透明底板。
- **Q6**：组记录 +0x04 逐层写方＝`FUN_6f13ca00` 循环 0x6f13cbb7；旗式执行 297 例 0 不符；**勘正 E-0303 事实㊽**「bit31→|8」为「shading 位 7（0x80）→|8」；组记录首 dword＝层 UV 集号≠−1 ? 2 : 0。
- **距离带带内序**：仍是纯运行期值，只登记读点配方（E-0303 第 70 轮未决项 2），未执行。

## 交付分支

- **可落码**：①CULL 承载消费刀（E-0303「CULL 承载契约」；wgpu `FrontFace` 枚举须以契约第 3 条两三角形在自家管线数值钉死，本窗不替产品选枚举）；②三层背景层屏域由 `[0,2]` 扩到全部胶合屏（E-0233 第 70 轮消费注记）；③`crates/war3/src/render/model3d.rs:102` 旗式公式勘正（`(shading>>28)&8` → shading 位 7；菜单语料像素不受影响）。
- **仍阻塞**：逐屏动态显隐（`FUN_6f2e2790` 进入时序）；对局实体路径的绕序与剔除面；D3D 派生体；正交路「视图取恒等」前提（沿 E-0216④／E-0233 消费注记四，本窗未重证）。
- **消费侧勘正候选（不改码）**：`model3d.rs` 的 `MENU_BASE_STATE` 注记「正面绕序与 glFrontFace 调用站未取证」「shading bit31 关深度写」；E-0304 消费注记「角层…未证」的雾半边与残差候选②；角层帧路投影 z 域 [−500,+500]（`FUN_6f190000`）与合成层站 [0,500] 的叠加关系（E-0304 未决⑯）。

## 未决项（现行）

1. 第 65 节未决③／排序指针表 `DAT_6fbc6be8` 的原版运行期取值——读点配方在档，执行须用户另行批准并归他机。
2. 第 65 节未决④⑤⑥、E-0303「勘正内容」未决④⑤——沿留。
3. E-0166 未决⑦（TFT 门槽52 极性）——运行期面沿留。
4. E-0304 未决⑮（背景模型的两条候选提交站与子链序）、⑯（两处投影 z 域的叠加）——新登。
5. E-0233 未决①②③④——沿留；新增 CampaignMenu (7) 与 `-loadfile` 启动下三层帧的实际可见态（运行期面）。

## 实现范围

零行为代码。改动面＝新探针与摘要两件、三份证据详情档增补节、EVIDENCE 三行增补列 token、TRACKS 三行对应句、菜单台账第 70 节、本任务记录。

## 验证结果（聚焦口径，全量未跑）

- `cargo test --workspace --test evidence_index_format`（主目录，HEAD `e523ff04`＋本窗文档）：**EXIT=0，5 passed／0 failed／0 ignored**（日志 `.local/menu-devstate-ev-20261130/test-evidence_index_format.log`；编译 15.17s，无整库重编）。
- 探针双跑同哈希见「产物」节。零行为代码 ⇒ 不跑 `war3rs.ps1 test`／`build`。

## 坑实录

1. **虚表定名错**：把 CFrame 基类虚表 `0x6f95a760` 当成 CSpriteFrame，据此得出「雾施加与还原之间无绘制」并写进了摘要初稿；落笔前复核 `FUN_6f0a2c20` 发现它写的是 `0x6f95a8a4`（RTTI `.?AVCSpriteFrame@@`），按 RTTI 串重定全部帧类后结论翻正。
2. **伪对齐反汇编的假阴性**：从任意地址起线性反汇编「证明」某字节不是指令起点——`push 0x901` 站 0x6f69d54e 实为对齐指令（`Ordinal_401(0x10,"NetUnit.cpp",0x901,ebx)` 的行号实参）。
3. **GL 枚举标名手写两处错**（GL_CW／GL_CCW 对调、0xba1 误标逻辑操作）与一处未核的规范章节号引用——按 Windows SDK `gl.h` 逐值核对、改引 Khronos 参考页后才入档。
4. 探针自错五处（改断言不改事实）：位移正则漏了无 `0x` 前缀的小位移；执行停止地址落在步长指令之前；调用站集合把转跳来源混入目标入口；视锥统计输出标签与实参序不符；CGlueMgr 槽 11 断言文案只写了精灵支。
5. blob 构造脚本自错三处（基点末行比对、链接名格式、行表在循环内重建）——断言拦下，未产出错 blob。
6. 教训入记忆候选：帧类与枚举名一律按 RTTI 串／头文件 `#define` 机械核对；「不是指令」类负结论不能用任意起点的线性反汇编。

## 登记

`docs/evidence/e0303.md`（增补节）、`docs/evidence/e0304.md`（增补五）、`docs/evidence/e0233.md`（增补节）；`docs/EVIDENCE.md` E-0303／E-0304／E-0233 三行增补列；`docs/TRACKS.md` TR-RENDER 待取证①、前沿①与 TR-GLUE 前沿行；`.zcode/plans/menu-parity-ledger.md` 第 70 节。

## 收班（提交／推送／清理）

- 提交：`2dde5eec`（9 文件：探针、摘要、三份证据详情档增补节、EVIDENCE 三行、TRACKS 三行、台账第 70 节、本记录）。共享文档自 HEAD `e523ff04` 的 blob 构造增量后走 `window_stage commit` 的 `路径=blob` 形；e0303.md 保纯 CRLF、其余保纯 LF（`git ls-files --eol` 复核）。入仓探针与摘要的 blob sha256 与「产物」节逐位符。
- 推送：`e523ff04..2dde5eec main -> main`；`git ls-remote origin main` 复核为 `2dde5eec…`。
- 清理：`.local/menu-devstate-ev-20261130/` 删除临时解出的游戏资产（mdx×4、fdf×2、MiscData.txt、war3skins.txt）与可再生草稿；保留 `test-evidence_index_format.log`、摘要双跑副本 `sum-run1.txt`／`sum-run2.txt`、静态跑副本 `sum-nocorpus.txt`。
- 工作树复核：`git status --porcelain` 仅余他窗未跟踪的 `.zcode/plans/parallel-development-prompts-20261128.md`／`-20261130.md`，无本窗残留。
- 项目记忆：`war3rs-menu-devstate-ev-20261130`（菜单线二级索引 `INDEX-menu.md` 置顶一行）。
- 下一窗入口：写码窗「CULL 承载消费刀＋背景层屏域扩张＋旗式公式勘正」（三件同窗小刀，开写前先落验收向量；认 E-0303「CULL 承载契约」、E-0233 第 70 轮消费注记、E-0303 勘正候选）；取证窗候选＝E-0304 未决⑮⑯。

## 补记（2026-11-30 M4 写码窗开工复核——本窗证据一处勘误）

- **错处**：探针 v1 的透视构造实参取 aspect＝600/800，依据是 E-0295 事实⑥ 的旧注「帧 rect 高/宽」；E-0295 增补注记五（w51）已定谳引擎实参是宽/高（800/600），产品 `bg_camera_mvp_e0295` 也按此接线。查库时只读了事实⑥，没读同一份档的增补注记与勘误候选，也没与产品现行接线对一下。
- **受影响**：只有「在屏」口径的数值（E-0303 增补事实 C 的 t=0 在屏顶点数、事实 B 与契约第 3 条的 NDC 有向面积）。**不受影响**：正面判据与全部结论（绕序符号与 aspect 无关；「视点前」口径统计不含 aspect）。
- **改法**：探针 v1.1（sha256 `48a502a031e2eb6e823107041f76055ad9a70d481ecd91d12dc5b6d7b8db511e`，两值同号断言在案）与摘要重生成（**144/144**，双跑同 sha256 `c9975690919fd77f344b0c3f9b535dc03326a4e2fd4391ac74bd7e2e2ab7f73a`；静态跑 127/127）；E-0303 增补节事实 B／C／契约第 3 条就地改正并保留旧值，文末追加勘误注记；E-0304／E-0233 的哈希指针同步。详 `docs/evidence/e0303.md` 文末「勘误注记」。
