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
