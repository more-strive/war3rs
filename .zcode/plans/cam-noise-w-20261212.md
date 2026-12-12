# CAM-NOISE-W 任务记录（2026-12-12，噪声/旋转纯函数核刀，battle 台账 R260；CAM-TWEEN R259 同班续刀·「继续跑」令）

## 目标

消费 E-0323 增补 CAM-EV ⑻–⑾ 真字节定谳面（噪声发生器结构/走值核/Tick 应用/旋转合成）——落纯函数核＋套件；Tick 接线宿主沿留分列。

## 证据 ID / 资源 / REA 依赖（查库先行，零新 REA job）

- **E-0323** 增补 CAM-EV（R223）：⑼ 走值核（FUN_6f880ee0 静态转录+独立模型 N2 逐位）×⑽ 应用公式（R1/R4＋IAT 三角定名勘正：0x6f77212e=cos_precise/0x6f771fb6=sin_precise）×⑾ 轴角矩阵 FUN_6f1a93f0＋Tick 内联列主序合成（R5/R6/R7）；⑻ 发生器布局（θ=+0x1ec/mag=+0x284、值域 +0x58）。
- 执行台摘要 `evidence/summaries/e0323-camtw-emu.txt`（28/28 双跑同哈希）＋脚本 `probe_e0323_camtw_emu.py`（seed/基线参数机械转录源：N2 v0=10/pos0=0/step=0.5/c1=3/c2=2/base=1；R1 基线 (444,555,666)/θ=1.5/mag=2.5；R5 center=(1000,2000,0)/offset=(30,−40,0)/angle=π/2）。
- **ADR-0018**（docs/old/adr/0018-camera-wheel-perspective.md）：滚轮 zoom 直建通道残留三数（OnWheel 每格步长/距离限值/AoA 联动式）——**自设硬门「落实现刀前补此证据」**＝本刀裁决不落码（动态探针本机禁令不可行），登记待取证。

## 实现范围

- 新件 `camera_fog/noise.rs`：`NoiseGenerator` 走值态＋`step()`（thunk 真门＝`旗==0 ∧ countdown>0`→倒计时支（−1 钳 0 值不动）；**其余一律 walk 支**——N4 步 4 countdown 到 0 当步自动转 walk；walk 支=逐 op 一次 f32 舍入二次式＋寿命 −1＋≤0 当步 snap 目标＋life 钳 0）；`noise_offset`（⑽ 公式＋vertOnly 分支）；`axis_angle_z_matrix`/`rotate_compose`（⑾）。`mod.rs` 挂模块。
- **纯函数核边界（承载声明）**：Tick 接线沿留（噪声偏移施加的输出管线坐标 esi/committed target 重导出链——R4 注记已钉基线保持机制=每帧重导出非累积，产品承接位=下一步）；eye 侧应用段未取＝沿留；重定目标状态机 ⑿ RNG＝沿留㊁（gen 状态=显式输入，本核不生产）；snap 后重定门=调用方显式再 seed；旋转角 +0x4ac 积分源未消费＝角显式输入。
- 测试新件 `camera_noise_e0323.rs`（六测，期望值独立模型逐 op 舍入复算＋摘要钉值）。

## 验证结果（定向；全量未跑〔多窗口令〕）

- `camera_noise_e0323` **6/6**（隔离树 HEAD d45257e0＋本刀件＋独立 target——主树同前由他窗件破编译时的口径已解，但沿用隔离树配方保零干扰）：N2 六步逐位独立模型＋前三步摘要钉值 2.75/5.0/7.75；N3 life=2 snap 77.0 位级＋snap 后保持；N4 倒计时序列 (1.5/0.5/0.0/0.0)＋步 4 walk 空域 0.0；R1 三值 444.17685/557.49371/666.17682；R4 vertOnly 668.5；R5 合成 (1040,2030,0)＋R6 不变式＋R7 有界。
- rustfmt 三件幂等；行尾守恒（全 LF）。
- 班中自检红＝N4 门逻辑（初版以 walk 旗为唯一门——真体门=双条件 `旗==0 ∧ countdown>0`），改**实现**不改钉值（与 CAM-TWEEN 刀两笔「改测试」性质不同：这次是产品核初版门写错，执行台真字节为准）。

## 未决项 / 沿留移交

1. Tick 接线（噪声偏移输出管线 esi 承载位＋eye 侧应用段取证）＝待取证＋可写刀候选。
2. 重定目标状态机 ⑿ RNG 真字节（沿留㊁）＝待他机执行台。
3. 旋转角积分源（+0x4ac 写方）＝待取证。
4. 滚轮 zoom OnWheel 三数（ADR-0018 残留）＝待取证（他机动态探针路线已写明）。
5. R259/R256/R255 沿留原样。
6. 零 War3.exe 启动/attach、零运行期探针、零视觉判读。
