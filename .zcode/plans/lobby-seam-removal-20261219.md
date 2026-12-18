# SEAM-DEV·按钮边框暗槽去除窗（2026-12-19·用户令「完全去掉按钮暗槽」·有意偏离豁免刀）

## 目标

用户在 2026-12-18 对拍闭环（`.zcode/plans/lobby-shadow-blackedge-20261218.md`·暗槽=贴图原画、
原版忠实）之后明确选择「完全去掉按钮暗槽」（选项：彻底移除、全 UI 生效）＝**有意偏离原版
渲染的登记豁免项**（沿 e0223 消费注记六先例：偏离入档、不冒充还原）。

## 依据与豁免登记

- 2026-12-18 对拍定谳（e0287 消费注记五＋本窗前案任务记录）：暗槽＝
  `GlueScreen-Button1-*BackdropBorder*.blp` 四边带厚度向原画近黑槽行（T 带唇缘下 u4-9、
  B 带底部纯黑 u23-27），原版同样渲染。
- 本刀偏离登记：**e0223 消费注记十四**（机制/取舍/影响面/钉全录）。
- 语义边界：标题字黑影（e0287 注记五已闭环＝原版自有）**不动**；仅按钮边框暗槽去除。

## 实现范围

- `render/frameui/border.rs` 新 `strip_dark_seams_rgba`＋三常量：装载期 **u<0.5 半区行扫**
  短暗行程（lum<35、≤8 texel、alpha>0）**双端亮**（>60）线性渐变回填。约束取舍＝三迭代
  模拟实测（`.local/lobby-defect-20261218/seam_sim_v2/v3/v4.png`）：单端亮/列扫会把角片
  灰框内部阴影洗成灰团＝否决；终形角片与长暗行程（深蓝体 20+ texel）原样保留。
- `menuflow/runtime/walk.rs load_cache_misses`：仅路径含 "BackdropBorder" 的 EdgeFile 族
  接线（Bordered/非 Bordered 两变体；背景平铺/字体/箭头/队色贴图不在域）。
- `assetflow` 解码面零改动（证据保真）；滤镜只在装载层。

## 验证结果（定向；全量未跑〔多窗口令〕）

- 新集成套件 `tests/border_seam_dev_20261219.rs` **5/5 绿**（T1 边半区回填/角半区不动、
  T2 长行程保留、T3 单端亮保留、T4 alpha-0 断行程、T5 真语料边框贴图暗槽提升＋深蓝体/
  角片逐字节不变）。
- 回归：frameui_texture_e0223 **9/9**＋menu_lobby_dropdown_e0321 **4/4**＋
  menu_teamcolor_geom_e0287 **6/6**；`cargo check -p war3 --lib` 过。
- 视觉：贴图级 before/after 模拟 `seam_sim_v4.png`（槽行→平滑渐变、角片/暗体不动）。

## 未决项

- 重编译客户端后生效；若用户对效果不满意（渐变带亮度等）按同豁免框架调常量另开小刀。
- 深蓝体/角片原样保留＝按钮整体深蓝观感不变；如后续要更大范围提亮另立豁免项。
