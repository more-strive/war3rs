# 菜单开发进度复核（2026-11-19）

## 结论

相较 2026-11-18 的审计，菜单证据、独立模块及部分运行接线都有实质推进。
当前阶段是「已证公式继续消费、独立模块接入真实菜单、剩余证据定点补齐」，
不能判为菜单还原完成。尤其 PTYP 映射、字体选择/状态色、Options 初值和
CLoading 帧泵，存在「模块与测试已有，菜单运行链尚未使用」的断层。

`menu-parity-ledger.md` 的 D1..D5 全绿仅能覆盖其限定验面；不能推导实际 GPU
画面、全部页面内容和原版流程已经一致。本报告不以用例数量估算完成百分比。

## 任务记录与输入

- 目标：静态复核最新菜单实现、证据消费和验收边界；不改行为代码，不投新 REA job。
- 冻结基点：`bdb0b7f3f3308d77589bfc316a995a7ade04cd4f`；对照上次报告提交
  `98f1d85e`，其后至冻结基点有 92 个提交。结论只覆盖此快照。
- 隔离 worktree：`D:/code/GameCode/war3rs-w29`；独占 target 预留
  `D:/code/GameCode/war3rs-w29/target`，本轮未创建。本轮不启动/attach 原版。
- 本轮复核目标哈希：War3.exe SHA-256
  `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`；
  Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- 证据依赖：E-0124/0166/0167、E-0222/0224、E-0233/0234/0235/0236、
  E-0260/0265、E-0270..0277、E-0285/0286/0288/0289/0290/0291。
  先查 `docs/EVIDENCE.md`、`docs/evidence/`、`evidence/summaries/`，消费既有记录。
- 资源依赖：原版 FDF、war3skins 字体设置、MDLX 的 GEOS/PTYP/PCNT/PVTX、
  材质/纹理/节点/序列/CAMS 等字段；不读取截图作判断，不产生新资源事实。
- 实现范围：仅本报告。未决项与验收要求列于下文；本轮没有游戏构建或功能测试。

## 分面进度

| 面 | 比上次增加的有效进展 | 真实菜单运行链现状 | 判定 |
|---|---|---|---|
| 模型几何 | E-0285e 已闭 PTYP→mode；drawpass 有分段构建 | ModelMesh 仍把 PTYP4 当 strip，未用新段表 | 已可开发，尚未修到实际图元 |
| 背景/两角层 | 公共 assemble_model_art；角层真正进入 window 绘制 | 共用旧 ModelMesh；角层相机硬编码、深度独立，显隐/矩形未完整消费 | 装配有进展，外观未闭 |
| Logo/代码文字 | Logo FDF SPRITE 帧存在的依据已澄清 | 帧存在不代表模型提交；标题路径仍 NO-DRAW | 仍缺绘制接线 |
| 字体与状态色 | E-0275 内层装载/父链/默认链及颜色模块落码 | 菜单只加载 FRIZQT；选择函数在出字后计数，未切换 face | 已证核心可接线 |
| 动画 | 标量/向量切线基表、多骨组平均已进入渲染 | 四元数仍统一双键 slerp；支点/序列时基/相机更新等未闭 | 部分接入，继续消费最新证据 |
| 导航/弹窗 | 弹窗按保存 token/payload 回投；SetScreen 与 SP 链推进 | 定时器仍按 pump 批到期，媒体时长/投递源未还原 | 可走链，不等于原版时序 |
| Options/Loading | 偏好初值函数、装载预算/队列模块与测试已有 | 两者无菜单运行调用；设置值与实时控件尚未打通 | 模型层完成限定刀面 |
| 页面/控件覆盖 | 24 屏处置矩阵、19/20 分发与模态建模 | 支持构建 16 屏；其余处置非完整页面；动态 enabled 恒 true | 距全部页面/操作仍有缺口 |

## 关键代码核验

### 1. 背景几何的证据缺口已关闭，实现缺口仍在

`crates/war3/src/render/drawpass.rs:89` 已有
`PTYP_TO_MODE=[0,1,6,2,3,4,5]`；E-0285e 原始结果与本模块测试都明确
PTYP4→mode3→GL_TRIANGLES。`geoset_segments` 消费 PCNT 分段，
`build_menu_pass_table` 构造趟表，但当前源码未见模块外生产调用。

真实链是 `menuflow/assemble.rs:249` → `ModelMesh::build` →
`render/model3d.rs:57`：只看首 PTYP，4 则对每个连续三索引滑窗展开，
不按 PCNT 分段。这是可定位的原版契约冲突，优先级高于继续泛查图元定义。

同一渲染器仍只取材质首层、首 UV 集，采用深度 ramp 着色，片元 alpha=1，
GPU `blend=None`（`model3d.rs:499`）；FrameUI 后端也关闭混合
（`render/frameui/backend.rs:306`）。这足以解释为何装载真实资源仍不能证明外观正确，
但不能据此猜设一个全局 alpha 混合方式。

E-0290/0291 已将材质写方、收集/flush/绘制链串起来；原档仍沿留
`FUN_6f13ac00` 最终设置语义及 HMATERIALDATA 与趟记录字段对接。
「链路锚定」不能代替这些字段的数值契约；完整材质一致性仍受其约束。

### 2. 字体代码具备基础，实际出字未选择对应字体

新增 `font/face_load.rs`、`font/statecolor.rs` 与 FDF 文本字段消费有明确进展。
但 `menuflow/assemble.rs:143` 固定读取 `Fonts\\FRIZQT__.TTF`；
`menuflow/runtime.rs:661` 只构造一个 AtlasGlyphProvider，未声明/切换实际文件，
图集命名仍为 `atlas://frizqt/`。`render/atlas.rs:446..483` 先生成字形，
随后才调用 `select_text_font` 增加计数；该调用没有影响已生成的字形。

当前 render/menuflow 未消费 E-0275 face_load/statecolor 的完整解析与选色链。
文本颜色仍来自静态 FDF 参数，不能据此宣称悬停/禁用色已还原。
中文版 glue 安装字体涉及 `Fonts\\dfst-m3u.ttf`，但正确接法是逐控件消费
文件装载→父链→默认链，不能把所有控件统一改成该字体。
注册写方、配置高度、ChatFont ini 与部分构造默认值继续按 E-0275 未决保留。

### 3. 两角层已绘制；Logo 仍须区分帧与模型

`bf63905a` 抽取公共装配并让 TopLeft/TopRight 进入
`menuflow/window.rs:318` 后的真实绘制段，不能继续写成「只装 Background」。
但角层相机固定 `[0,-1000,400]`，fov=.54、near=1、far=35000；
每层独立 depth，代码明确是工程承载。循环没有按当前 SpriteLayerSet
完整消费 visible/帧矩形/播放状态。模型绘制门还局限 `MODEL_BG_SCREENS=[0,2]`。

`bdb0b7f3` 澄清 MainMenuLogo 的 FDF SPRITE 帧与槽55依据已经在库，不能再称
Logo 装配依据完全缺席。但 src 中 Logo 目前主要是名字、绑定和测试，未见
实际模型提交消费者；FrameUI 帧存在也不自动产生 3D sprite 绘制。
`menuflow/assemble.rs:434` 的标题路径仍输出 `NO-DRAW screen=0 reason=pure-code-title`。

### 4. 动画已有接入成果，新四元数证据尚未消费

E-0276 的标量/向量 Hermite、Bezier 基表与多骨组全员平均已落码；
`model3d.rs:736` 消费 palette_members/build_palette_band，旧「只取首成员」缺口已关闭。

但 `render/anima.rs:224` 的 slerp 近线性阈值仍是 **0.9995**，
E-0235 ao 原始体阈值为 **0.9**。旋转轨仍统一走双键 slerp，未按 lineType
消费四元数切线；al..ap 已证的 lt2 球面 Hermite 与 lt3 原版空分支不能
用通用 Bezier 代替。wxyz/矩阵承载、PIVT、序列起点/非循环及时间生产链仍需闭合。
window 相机仍使用 `SceneCamera::from_first`，没有按帧调用采样链。
相机终站已有原始体，并不意味着字段和全链解释已经完成；先复读，空洞才补证。

### 5. 导航、Options 和装载流程需要继续接实际状态

`menuflow/mouse.rs:354` 附近已按弹窗回调绑定回投 screen/token/payload，
旧 DIALOG-REPLAY-PENDING 缺口已关闭。SetScreen 有顺序、失败及音频模型，
SP 的模式延迟链和 ViewReplay→13 也有进展。
但 `runtime.rs:375` 明确以 pump 批代替真实定时器时长，部分入场中间事件
直接到 case0x16 布防终态；不能认为媒体完成和事件时序已经复现。

`glue/evtrt/opttabs.rs:370` 的 `apply_options_prefs_init` 仅本文件测试调用，
生成 PrefsInitEvent；没有菜单调用把初值落到实时控件。Options OK 使用外部输入
`ok_values`（默认空），也不能证明用户编辑→读取→持久化全闭环。
`glue/loadingpump.rs` 的 LoadingScreenRt 同样仅模块内部测试使用，尚无生产调用。

`screen_disposition_matrix_d1` 的 24 项是处置覆盖：16 支持构建屏及其他模态/
子屏/外域处置，并非 24 个完整可用页面。TeamSetup/PlayerSlot 的19/20分发
不等于对应页面已能构建。动态命中候选的 enabled 仍固定 true；列表、滑条、
输入等控件完整交互、Realm/BN/LAN/地图装载/Credits 全过程仍不能判完成。

## 验证与打包状态应如何理解

- 原版可达集 9 屏录制与探针联判，是原版行为样本进展；原版跨跑非确定性
  可以否定无条件逐帧哈希相等的验收假设，但不能证明重建画面正确。
- 重建窗口 WARP 首帧双跑确定性证明自身可复现；这与原版采集是两项验证。
  当前记录未提供原版与重建在受控时间/状态下的完整对应对比。
- 状态序、帧数/特征分布、EVENTS 可以辅助验证流程；不能取代图元索引、
  矩形、字体文件/字形/度量、颜色、材质态、动画采样值等逐面契约。
- `evidence/harness/menu-acceptance-20261119.md` 的测试全绿与 REPRO 是历史
  限定版本记录；不得把它们扩张为本快照已经验证所有上述链路。
- 本轮只读发现的 `war3rs-w26/dist/menu-preview/manifest.txt` 标记源提交
  `88e90673208f4c4b9ff78a5b1e1bb66910fa643e`，exe SHA-256
  `9dc191fc55ecc522d7b64c353c1b11ac43c11bd24ec45ba9638c5883d1b16f25`。
  该源提交是本快照祖先，但早于角层装配提交 `bf63905a`。
  因此这份已记录包不包含全部最新源码；用户实际运行包仍须以路径/哈希确认，
  本轮不能将此 manifest 当作用户当前 exe 的身份证明。

## 后续开发顺序与窗口边界

1. **实际模型提交接线**：消费 E-0285 的 PTYP/PCNT 段表，替换真实 ModelMesh
   旧展开；核对真档分段、索引计数/范围与设备拓扑。材质未闭字段单列阻塞，
   不为让画面可见自行补默认混合。此窗拥有 drawpass→model3d 接线。
2. **逐控件字体/状态色接线**：把 E-0275 选择链放在字形生成之前，按实际 face
   管理 cache/atlas，消费 enabled/hover 状态并刷新；以文件、度量、颜色数值验收。
   此窗拥有 font→文本发射接口，避免与模型窗争改窗口渲染主体。
3. **Options 与装载运行链**：将初值事件绑定真实控件，打通修改/OK/Cancel/重启回读；
   CLoading 单独接真实队列与时钟契约。共享接口为当前控件值与持久化输入，
   禁止用事件日志代替控件变化或地图装载。
4. **动画已证公式消费**：按 E-0235 al..ap 与 E-0276 修四元数分支、阈值等已闭面；
   pivot/时间/相机字段解释未闭部分登记未决，不泛化插值公式。
5. **精灵/Logo/文字装配**：待共用渲染接口稳定后接实际 SpriteDraw，逐层消费
   资源、矩形、可见和播放状态，再补代码文字。Logo 帧无需重复取证。

以上写码窗只消费既有证据；剩余取证窗集中处理材质最终 apply/字段对接、
时间生产和相机尚未闭合面，先查库及原始体再确定是否需新 job。
模型与角层/Logo 会共享渲染接口，应先固定接口或串行合入；不能无边界同时改同一路径。

## 本轮实际验证

- 以冻结提交全文搜索生产调用，核对上述源文件与现有证据/验收记录。
- 复读 E-0285e 图元映射、E-0275a 字体/颜色、E-0235ao 四元数原始结果；
  解析 `content[].text` 内 JSON 与 `normalized_result`，只采纳成功结果。
- 运行现有 `probe_e0275_fontchain.py`（原版 Game.dll + 在库 raw），**30/30 PASS**。
  这是原始证据断言，不是菜单功能测试；不把原始文件行尾差异当语义结论。
- 本轮为纯文档审计，未运行 `war3rs.ps1 test/build/package`，未重新打包。
  未引入或宣称新的游戏测试通过结果。提交前执行文档 diff 检查。

交付判据：报告中的「证据已得」「模块已实现」「运行链已接」「原版一致性已验」
分别判断，任何一层不能代替后一层。
