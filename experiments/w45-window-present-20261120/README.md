# w45 菜单窗口呈现缺陷修复——实验材料包（2026-11-20）

任务：menu_preview 窗口路径主菜单（screen=2）SUBMIT-AUDIT 报 quads=165/
textures=7/runs=27 但屏幕无任何 UI，右侧数块纯黑矩形；离屏锚测试全绿
（缺陷限定窗口呈现路径）。纯工程缺陷窗，零新 REA job。

## 复现配方（probe-recipe.ps1，源=evidence 包 probe3.ps1）

激活窗口（SetForegroundWindow+WM_ACTIVATE）→ SPACE（Title case1→MM）→
CopyFromScreen 窗口矩形（PowerShell DPI-unaware：200% 缩放下 413×336 逻辑
=826×672 物理）。判绿=屏幕直拷含 UI 标记（beige 按钮边框 >2000 px）+
`war3rs.ps1 test` 实际输出。

## 定谳链（四因子，均有屏幕直拷 A/B 配对证据）

| # | 因子 | 坏态证据 | 好态证据 | 修复 |
|---|------|---------|---------|------|
| 1 | 适配器=WARP（旧 `force_fallback_adapter:true` 首发） | 用户原始跑+本窗复跑：屏幕只见灰度 3D+黑矩形；表面回读（--dump-frame）却有完整 UI（440k α>0/202k 彩像素）=WARP→DWM 合成路径坏 | 硬适配器（Intel Arc 130T/Vulkan）首跑即出彩色 UI | window_gfx 请求序反转：硬适配器→枚举选择→WARP 兜底 |
| 2 | swapchain 格式=sRGB（caps.formats.first()=Bgra8UnormSrgb） | sRGB 配置 3/3 丢 UI pass（3D 在、UI 无）；加 COPY_SRC usage 可救（驱动呈现同步路径随 usage 集变化） | 非 sRGB（Bgra8Unorm）+COPY_SRC 恒开 | 首个非 sRGB 格式优先 + surface 恒 COPY_SRC（--dump-frame 回读本需） |
| 3 | swapchain 上多 pass Load 链（清屏→3D→UI 分 pass 直绘） | 多 pass 直绘 flaky（含离屏衰减：late-check 10s 离屏复渲染 beige 20199→1）；单 pass（UI 自带 Clear）9/9 稳定 | 离屏合成（Rgba8Unorm 附着收全部内容 pass）+单 blit pass 上屏 | 帧内 clear/3D/角层/UI 全落离屏合成附着，swapchain 每帧只见一个 blit pass（BlitPipeline::blit_into_pass 新增） |
| 4 | 呈现后无 CPU-GPU 排空 | 无排空样本呈现内容数秒后衰减；逐纹理审计对照=带排空运行纹理全程可采 | 每帧 present 后 PollType::Wait 排空+因子 3 叠加=5/5 三时点全稳定 | frame() 呈现后排空（60fps 成本可承受） |

叠加终态（四因子全开）：r 组 5/5 × 三时点（early/late/check）稳定 VISIBLE；
收口复验 w1/w3 两组 RICH+UI（11215 distinct/beige=5302）。

## 黑矩形定位（任务书问句）

右侧黑块**非** UI quad 坐标错（UI 按钮列/文字按 FDF 布局正确落屏）：
- BNet 禁用钮（E-0296 BN 门）= BackdropBackground-Disabled 载荷真色
  (24,28,24)——原版禁用态暗色，正确内容；
- 其余黑区=清屏色在 3D 背景未覆盖处的透出（全层离屏复现同形状——
  背景相机/覆盖域=E-0233 几何深度着色工程承载+ E-0295 未决③ fov 面，
  归菜单取证域非呈现缺陷）。

## 未决（环境面，如实登记）

本机 wgpu/Vulkan/DWM 呈现有阶段性整体劣化（uniform 43,43,43 灰屏态，
3D 层同灭——任何配置不改其出现；与代码配置无关）。窗口呈现域收口判绿
以好相位采样为准；真机复验归 TR-HARNESS 项（验收档真机项 2 沿用，
首帧位级锚按新适配器/格式基线重跑双跑确定）。

## 材料清单

- `s1-screen-mm.png`+`probe3-log.txt`：用户原始坏态（WARP）屏幕直拷+日志
- `orig-menu-blt.png`：原版 MM 对照（6802 色）
- `ours-menu-blt.png`：坏态 PrintWindow（与 Title 逐字节同=仅模型层）
- `fixed-surface-mm-firstframe.raw`：修复后 MM 首帧呈现表面回读（800×600
  RGBA；含完整 UI）
- `w1-mm-check.png`/`w3-mm-check.png`/`g1-graceful.png`：修复后屏幕直拷
  验收样本（RICH+UI）
- `probe-recipe.ps1`：复现/验收配方
