# 菜单失真排查与骨架乘序修复（w13，2026-11-18）

## 目标、范围与基准

用户反馈当前打包菜单 exe 的背景、文字、布局均明显偏离原版。本窗为写码消费窗，只核查在库证据与已打包程序，不投新 REA job、不凭截图推断、不启动或 attach 原版。独立 worktree `war3rs-w13`，起点 `7576593d`，testdata Junction 引主树，独立 CARGO_TARGET_DIR。

开工实测 SHA-256：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`；Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。与 EVIDENCE 一致。

证据依赖：E-0233（三精灵层与 Logo 资源身份）；E-0235（模型解析、骨架消费及其沿留）；E-0260/E-0265（组链、调色板接口，组合求值仍未闭）；E-0236（字体选择）；E-0222（布局 from/to 已闭合）；E-0234（设备混合表）。原始输入已复读 content[].text JSON/normalized_result：e235s-geos-chunks、e235r-nested-readers、e235i-section-handlers、e235ac-runtime-eval、e0265l-batchsub、e0265o-scene。

## 实测产物与结论

仓内现存预览包：`D:/code/GameCode/war3rs-w7/dist/menu-preview/menu_preview.exe`，SHA-256 `f028c78768fd26358c3b544045a78d16daf41e277dd8b985898a679aa0b305e2`，manifest source-commit=`7576593d47cdd9e5f2c3800aebfcf411e3581e60`。用户截图所对应的 exe 路径尚未指定，不能断言两者相同。

无头复跑（memory 偏好，10 帧）退出 0；日志外部路径 `D:/Temp/war3rs-menu-audit-20261118.log`。得到：背景 18 geosets/15979 顶点/47889 源索引/12 纹理/tex_fail=0；骨架 211 节点、多骨组顶点 2687；主菜单 153 quads，文本 8 帧/84 glyph quads；初始屏 0 Title 为 NO-DRAW，导航后才切屏 2。此验证仅证明装配与输入链，不证明呈现一致。

### 代码已确认的问题与未决

1. **骨架矩阵乘法反序（本刀修复）**：`anima::eval_node` 请求 `mul(parent, local)`，但 `mul` 原体实际为 `local * parent`；纯平移可交换，现有纯平移测试无法区分。此为自身列主序乘法实现错误，参照同项目 `model3d::mat_mul` 的同布局代数修正，不新增原版行为声明。
2. **拓扑口径冲突（阻塞，不能直接改成三角表）**：`ModelMesh::build` 按文件 PTYP=4 扩为条带，E-0235 事实⑦将其与 E-0234 设备图元枚举直接等同；原始读体 `6f82bff0` 只读值，`6f0f1370` 的 case0..5 实际为设备 +0x228 顶点流格式（E-0260/0268），不是文件 PTYP 到设备 +0xbc0 图元类型的映射。尚无闭合映射，不能用常识/截图换值。下一取证需覆盖模型批建立→元素提交的转换链（`6f13ac00/6f138f70/6f137bd0` 及上游）。
3. **动画求值未闭**：四元数 wxyz 为明确工程假设；PIVT 未消费；切线插值未消费；多骨组首员承载；序列仅保留区间长度未带起始时刻。以上须逐面追踪模型求值体，不能依据“有动画”宣称正确。
4. **材质与透明未接**：model3d shader 强制 alpha=1、blend=None、深度 ramp 工程着色，未完整消费 MTLS/KMTA/GEOA/LITE。E-0234 设备混合表已在库，模型层 filter→设备档位与 alpha 门还需闭合；2D FramePipeline 同有 blend=None 沿留。
5. **完整菜单层缺失**：仅背景模型绘制；TopLeft/TopRight/Logo、Title 代码建帧、版本文字沿留。不能把“Title 背景已出像素”称为主菜单视觉完成。
6. **字体选择未接**：运行期只装 FRIZQT，一张 provider 覆盖全屏；帧名字选择当前只统计，不能据此认定字体正确。应按 E-0236 名称装载/回退链逐帧消费，不能任意指定中文字体替换。
7. **布局归因边界**：from/to 与 0.8 满宽定标已经有 E-0222/E-0235 消费；尚未证明用户所有布局差异来自求值器。缺模型层、文本矩形/状态、窗口尺寸变化必须分别按数值核对。

## 修复前证据契约与验收输入

仅修复骨架内部 `mul(a,b)` 的列主序 A·B 代数，保持节点注册、组链、采样、序列、相机与材质行为不变。接口依赖=E-0235 骨架消费注记的 parent×local 意图、`Xform` 列主序和既有 `skin_vertex` 位变换。

验收输入必须不交换：父节点绕 Z 旋转 90°、缩放 (2,3,1)、平移 (10,20,30)，子节点局部平移 (1,2,3)。组合后原点应到 (4,22,33)，点 (1,0,0) 应到 (4,24,33)；另用 Skeleton 实例的父级缩放与子级平移钉住真实 eval_node 路径。不得只比较两个同源乘法函数。

## 验证结果

- `cargo check -p war3 --lib --features "render fontraster win32"`：exit 0。
- 同特性 `cargo test -p war3 --lib render::anima::tests`：11 passed / 0 failed，两项新增非交换回归通过。最终复跑日志 `D:/Temp/war3rs-w13-anima-final.log`。
- `./war3rs.ps1 build`：exit 0（冷编 1m53s，最终复跑 0.60s）。日志 `D:/Temp/war3rs-w13-build-final.log`。
- `./war3rs.ps1 test` 首轮 exit 101：基点 `docs/EVIDENCE.md` E-0250/0251 间空行触发表结构守卫；核对 HEAD 原文同有空行，只删该空行。格式专项随后 5/5。最终全仓复跑 exit 0，256 套件/2564 passed/0 ignored/0 failed；日志 `D:/Temp/war3rs-w13-test-final.log`。
- 完整预览特性 release 编译 exit 0；重建 exe 无头 10 帧复跑 exit 0，背景 18 集/15979 顶点/12 纹理/0 缺档、211 节点与 Title→MainMenu→SP/Options→返回链在案。日志 `D:/Temp/war3rs-w13-menu-final.log`。提交后预览包位于本 worktree 的 `dist/menu-preview/`，以 manifest 的 source-commit 与双跑哈希为准。
- 不得据此文档宣称已修复整个菜单；未进行原版/重建运行期一致性验收。

## 后续证据与验收接口（本窗不投新 job）

1. **背景几何优先**：批建立/绘制上游面闭合文件 PTYP、PCNT 的分段规则到设备图元枚举映射；产出需引用读取体、转换体、写入 +0xbc0 的连续链。消费测试应覆盖至少两个独立图元组、退化长度与真实资源索引区间，不以当前实现输出作真值。
2. **背景动画与材质**：先闭四元数分量顺序、PIVT 应用和多骨组调色板构建、序列起点，再接证据支持的层 filter/alpha 与设备混合档位；验收以原始公式和资源字段的数值对拍，不以截图观感调整。
3. **文字与完整层**：消费 E-0233 三层/Logo 创建与状态切换、E-0236 字体名失败后的父链与默认字体解析；逐屏记录实际字体源、文本、矩形、字号/颜色和可见性，与 FDF/代码建帧字段核对后接真实 provider。
4. **布局核对**：在上述缺失层和字体接入后，按 E-0222 的锚点/from/to/尺寸传播逐帧输出坐标数值；不要把缺图层或字形差异统一归咎于整体缩放。
