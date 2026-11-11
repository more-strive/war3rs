# 客户端渲染路径立档

立档日期：2026-11-10。性质：方向档与门槛清单，记录当前任务状态与工作假设；**不自成验收依据**，验收仍以 `docs/EVIDENCE.md` 证据契约为准，冲突以 `docs/PROJECT.md` 为准。

## 定案方向（工作假设，ADR 前不写渲染代码）

不用引擎框架，自建薄客户端层：

- **否决 Bevy**：引擎观点（相机/变换、自带 UI、render graph、ECS 调度）与逐字段证据还原冲突，且 0.x 破坏性变更是多年期项目的持续税负。旧立项的 Bevy 决定以「渲染可更好看 + 客户端只渲快照」为前提，两前提在新立项下均不成立。
- **否决 GPUI**：2D 应用 UI 框架（Flexbox/Taffy、文本栈），无 3D 场景能力；FDF 锚点布局与其自动布局模型相反，且引入双 GPU 栈与 Zed 耦合的 API 漂移。
- **方向**：winit（窗口/输入/事件循环）+ wgpu（默认后端）+ **自有固定管线状态模型层**（原版渲染状态/纹理阶段/绘制序证据一对一映射）。
- **原版渲染 API（E-0011 实证）**：Game.dll 1.27 静态导入 **OPENGL32.dll**（50 函数：wgl 上下文族 + glLight/glFog/glTexEnv/glTexGen/glAlphaFunc/glBlendFunc/glDepthFunc 固定管线状态族 + 顶点数组路径），**无 d3d8/ddraw 静态导入**——此前「war3=D3D8」预设证伪。状态模型层的映射对象是 GL 固定管线状态机语义（导入面即第一个状态语义清单锚）。
- **状态层与后端解耦**：保真逻辑住在状态模型层，后端薄且可替换。翻转条件：证据证明 wgpu 无法表达的原始行为且状态层无法等价重建 → 增加 D3D11 (windows-rs) 后端，状态层与证据映射不动。

## 进入 wgpu 开发的门槛（全部满足才动第一行渲染代码）

| 门槛 | 内容 | 依赖 |
|---|---|---|
| G1 设备链证据闭合 | Game.dll 窗口创建（RegisterClass/CreateWindowExA）→ 像素格式（ChoosePixelFormat/SetPixelFormat）→ wgl 上下文（wglCreateContext/MakeCurrent）→ 显示模式（ChangeDisplaySettings*/EnumDisplaySettings*）→ 帧呈现循环的 REA 调用链 | **E-0011 导入面 + E-0012 结构面 + E-0018 语义面（wndproc/总装/GL 扩展/模式表 24 行/gamma 公式）已锚；收尾 E-0021 起（GL 初始状态/偏好 gamma 消费/上游链）** |
| G2 首屏契约闭合 | 首屏画什么、资源身份、坐标锚点全部有证据（FDF 文法 + glue 精灵层 `GlueSpriteLayer{Background,TopLeft,TopRight}`） | E-0007 语料 + E-0008/0009 在跑工作 |
| G3 无 GPU 前置件完成 | BLP 解码、FDF 解析器、字体——全部可无头实现、真档哈希验收，不需要 wgpu 在场 | 后续证据项 |
| G4 ADR 固化 | 「固定管线状态模型层 + wgpu 默认后端」正式立渲染 ADR（ADR-0001 已占首条，本条顺延编号），含翻转条件 | G1+G2 落地后 |

## 队列关系

现行深挖顺序（EVIDENCE.md 待办）不变：FDF 完整文法 → 被包含模板装载路径 → CGlueMgr 屏幕枚举映射 → War3.exe→Game.dll 动态加载链。**新增并行项：Game.dll GL/wgl 设备链取证（E-0011/0012/0018 已完成导入面+结构面+语义面锚定，本窗口认领；下一刀 E-0021 收尾）**，它是 wgpu 进入的卡脖子项，与 FDF 取证可不同窗口并行，不互相阻塞。

**渲染域下一取证窗候选面（2026-11-11 规划登记，同域一刀批量投；多数未决已散登于各证据档，本段聚合认领入口）**：

1. 窗口化/全屏分支选择器（EDX 实参上游灌入方）+ 全屏参数结构 +8/+0xc ↔ 偏好真值连线（E-0131 未决④⑤）；
2. GL 版本/扩展检测消费分支：DAT_6fbc5df4（GL_VERSION sscanf 存值）比较方、FUN_6f0ebda0（GL_EXTENSIONS 子串检测）消费方（E-0011/E-0018 未决）——弱 GL 机器走什么分支的钥匙；
3. **FUN_6f0e8d40（24 行模式表逐行 CDS_TEST，E-0018）↔ FUN_6f0e7980（S0 全屏支试探原型，E-0012/E-0131）链路核对**——两者是否同一显示模式链无任何证据档写明；若同链，S0 全屏试探（当前保守实现=同尺寸最高刷新）按 24 行表升级；
4. adapter 偏好项（E-0005 表项 id 3）枚举/选择语义（adapter.rs 注记，未冒充原版行为）。

另记（非取证、写码面）：错误弹框还原面——FUN_6f0e7670 模式切换失败两轮重试→"Unable to set graphics mode" 弹框（E-0022 增补段登记，raw E-0106）——未入首批切片 S0-S3，归后续错误 UI 面；S0 `ShellError` 直接退进程为开发工位行为，非原版行为声明。

## 首批切片（每片先证据契约与验收输入/预期，后实现）

- **S0** 窗口 + surface + present 空循环（吃 G1；分辨率/窗口行为按 E-0005 偏好域 reswidth/resheight/colordepth/refreshrate/adapter）。
- **S1** BLP → 纹理 quad（glue 精灵层为证据锚点，E-0004b）。
- **S2** FDF 帧树渲染（G2 完成后）。
- **S3** 固定管线状态模型层 + MDX（CModelCinematic 菜单 3D 背景，E-0004b）——状态层真正开工点。

## 验证纪律

- 每切片按 EVIDENCE.md 开发窗口记录模板登记；无头确定性渲染（wgpu WARP 软件适配器）做像素级自动验证是目标形态，验证方式本身随 G1 证据定案。
- 本档为方向记录：渲染实现完成度始终以证据契约为准，本文不构成任何「已还原」声明。

---

**收口注记（2026-11-11，并行窗R）**：上节候选面 1-4 项已由 **E-0139** 整面收口（详情 `docs/evidence/e0139.md`）——①分支选择器="Gfx Fullscreen" 注册表直读+命令行翻转（非偏好表项），偏好真值经 FUN_6f027960 **最近邻匹配**选模式（全屏结构 +8/+0xc=选中记录 w/h，非直灌）；②GL 能力分支钥匙=四扩展 needle（compiled_vertex_array/multitexture/bgra/texture_edge_clamp），GL_VERSION 存而不比；③**8d40 与 7980 非同链**——24 行表仅 BlizPlay 片头窗候选集，**S0 全屏试探维持 FUN_6f0e7980 语义、不按 24 行表升级**；④adapter 偏好=匹配硬谓词 record+0==值，枚举面恒主适配器（≠0 零匹配走失败路径）。S0/S2 写码窗按此消费；新开未决七项见 e0139.md（FUN_6f026e90 体/第二后端 d3d9 连线/FUN_6f0e8400 等）。

---

**认领（2026-11-11 21:0x，并行窗R/渲染域取证线，共享桥+零桥；基 16b8ebd 核定）：E-0139 渲染域四项聚合取证刀（本档「渲染域下一取证窗候选面」1-4 项整面承接）**——号位核验：E-0135=P8 已收口（16b8ebd）、E-0136=P9 屏事件号全表在途（e0102.md 20:40 认领块）、E-0137=W 窗泵面在途（e0117.md 22:1x 认领块——按先认领序实为 11-11 深夜，晚于本块）、E-0138=V 窗装载序在途（e0132.md 尾 20:49 认领块）；E-0139 建档前实测全库零引用（grep docs/ crates/ evidence/）。查库先行已完成：E-0012/E-0018/E-0022/E-0106 在库伪码与摘要全读，四项空洞确认——①分支选择器：总装 FUN_6f0e74e0 仅虚表数据引用 0x6f95d96c（E-0022），其调用方/param_2（全屏旗）来源/EDX 全屏参数结构灌入方零证据；FUN_6f0e7980 的 this+0x94 五字结构（devIdx,modeIdx,w,h,+2）写方零证据；②GL 能力分支：DAT_6fbc5df4（GL_VERSION sscanf 存值）比较方、FUN_6f0ebda0（GL_EXTENSIONS 子串检测）消费方零证据；③模式链核对：FUN_6f0e8d40（24 行表 CDS_TEST，BlizPlay 前置）↔ FUN_6f0e7980（devIdx/modeIdx CDS_FULLSCREEN，主窗路径）是否同一链零证据；④adapter 项：E-0127 已证应用分发 id 0..4 全无动作→消费在读点侧，读取点→模式结构 devIdx 连线零证据。刀面：共享桥批量 job（callers/xrefs 扫描+逐体反编译：FUN_6f0e7670/6f0e7b70/6f0e94f0/6f0e3160/6f0e3360/6f0e3050/6f0ebda0 及扫描命中体）+ 零桥活档直读（Game.dll e04d1716 基线核对），产 evidence/{jobs,raw,parsers,summaries}/ e139* + 详情档 docs/evidence/e0139.md + EVIDENCE.md 索引行 + matrix G1 行增补 + 本档候选面段收口注记。不触 `src/`、不触他窗在途（P9 events/glue、controls 窗、W 窗 pump/e0137、V 窗 loadsrc、e0131/e0135 已收口档只读引用）。
