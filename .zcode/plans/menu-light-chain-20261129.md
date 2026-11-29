# 菜单像素面·模型光源链取证（2026-11-29，菜单台账第 66 轮·纯取证零写码）

## 目标

用户令（2026-11-28 晚）「需要推送，推送后继续分析」。推送已完成（`636d5c0d..af04cc3b main -> main`，本地＝origin/main）。续作对象＝第 65 节包 `c15e774b…` 的残差面：首帧全帧均仍偏暗 1.372/1.271/1.237×、bright 面占比差——入口＝同一设备态机的光照位（bit0→GL_LIGHTING）与 E-0303 事实④「菜单零灯雾」旧读法。

## 开工核对

- 基点：HEAD=`af04cc3b`（=origin/main），工作树干净、无他窗在途 ⇒ 主目录直做。
- 目标哈希：`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（脚本逐跑断言）；`War3.exe` 未触及。
- 号位：`E-0304` 全库 grep 零命中。
- 查库先行：E-0235 增补 aq..au（`model_lights.rs`）／bb..bk（`scene_lights.rs`）、E-0234（设备灯环 `light_calls_e0234`）、E-0022（初态重放）、E-0303 事实④与运行期注记、`evidence/experiments/e0303-runtime-probe.md`——零重投，全部旧 raw/摘要在库复读。
- 纪律：零 `crates/` 改动、零 War3.exe 启动/attach、零 REA job（零桥 capstone 直读，未动共享桥）。

## 证据 ID

- 新登记 **E-0304**「模型光源链：LITE→引擎灯→选灯堆→设备八灯环＋COLOR_MATERIAL 门」——`docs/evidence/e0304.md`；摘要 `evidence/summaries/e0304-model-light-chain.txt`（236/236，sha256 `48f422bfa78799278ca91c6ab2e3593241e86bacdc1f25081e83dcb2d44fea20`，双跑同值）；解析 `evidence/parsers/e0304_model_light_chain_extract.py` v1（sha256 `490654099050e1e7d80f2cbab954f8dd84616845119e63c4dd017d7b611f8008`）。
- 勘误（引用定案 E-0304）：E-0235 增补 bb 负结论；E-0303 运行期注记「灯全禁」；E-0022／E-0234 GL 枚举标名；E-0235 scene_lights 四处注记。

## 资源／REA 依赖

- 盘面 `testdata/WarcraftIIIFrozenThrone/Game.dll`（零桥直读）。
- 解密模型档 `MainMenu3D_exp`（本机安装资源经产品装载链提取，sha256 `d974d4863220d6efb91faa8c0052c051b11efacbd59b5016f24f07107304b8ec`，798,240 字节；**不入库**，收尾删除本地拷贝）。
- 无 REA job／raw 新增。

## 证据契约（事实面，全部可由断言清单回溯）

1. 引擎灯对象布局与更新对（`FUN_6f0e4430／6f0cc610／6f0cc630／6f0cc9b0／6f0cc640`）。
2. 全局灯表与 CreateLight（调用站四：`0x6f132324／0x6f13d9c7／0x6f190ae6／0x6f707e9b`；场景缺省灯建即禁用）。
3. 逐物体选灯 `FUN_6f0cc650`：格键缓存、权重式、`n=min(候选−1, 上限)`、八槽补禁；上限设置 0→1／1→4／其余→8。
4. 选灯堆比较器（方向光在前、点光权重降序、等值后入先出）。
5. 设备槽 33–38 真身（35=衰减设置、36=雾设置）；衰减常量 线性 0／二次 0.0005（设备初始化唯一设置站）。
6. 逐灯增量环 `FUN_6f0ead80`：设备灯记录布局、`ctx+0x4c8` 脏旗语义、GL 枚举 0x1200/0x1201/0x1203/0x1208/0x1209。
7. 带色顶点格式恒开 `GL_COLOR_MATERIAL`（交织绘制站 `FUN_6f0f1a40`、起收站、初态重放）。
8. LITE→灯字段映射与逐帧使能/位置更新。
9. 语料：LITE 5 盏 Omni（枢轴/色/强度）；18 几何集受光 13／Unshaded 5；无逐顶点色数据。
10. 运行期旁证：第 47 轮探针原始采样槽 0/1＝点光 Omni01/Omni03 ⇒ 菜单相灯在施、上传 4 盏。

## 未决项

- E-0304 ①选灯物体位置来源字段与菜单背景实例世界位置；②场景缺省灯 ApplyLight 虚调用站；③灯色超 1 的驱动行为；④色字节缓冲构建体与色基/帧字节对接；⑤雾使能偏好门。
- 第 65 节未决①–⑦沿留（CULL 正面绕序、GL_DEPTH_TEST 使能站、距离带带内序、渲染对象指针序、多层层材质暂存地址、gs11 同相位对拍、原版同相位对拍与残差归因）。

## 实现范围

无（纯取证零写码）。登记面：`docs/evidence/e0304.md`（新）；`docs/EVIDENCE.md`（索引 303 条＋E-0304 行＋E-0022/0234/0235/0303 四行勘误 token）；`docs/evidence/e0235.md`、`e0303.md`（尾勘误注记）；`docs/TRACKS.md`（台账行／范围／可写刀／待取证）；`README.md`（菜单像素面段一句）；`.zcode/plans/menu-parity-ledger.md` 第 66 节；本记录。

## 验证结果

- 解析脚本：`python -I evidence/parsers/e0304_model_light_chain_extract.py <Game.dll> <mdx>` → `asserts 236/236 PASS`；`--summary` 双跑 sha256 同值 `48f422bf…fea20`。
- 定向：`cargo test -p war3 --test evidence_index_format` → 5 passed／0 failed（索引 303 条、E-0304 行各列在限、详情档在档）。
- 正式门禁 `./war3rs.ps1 test`（`powershell.exe -NoProfile -ExecutionPolicy Bypass -File`，退出码直取）：**EXIT=0，305 块 3095 passed／0 failed／0 ignored**（含 doc-tests；块数与用例数同第 65 节——本轮零测试增减）。日志 `.local/pkg-analyze-20261128/gate-test-66.log`。
- 收尾：本地游戏资产拷贝（解密 .mdx）与两份预览包副本（修后副本与 `dist/menu-preview/menu_preview.exe` 哈希相同后删）已清；零 `crates/` 改动故未跑 `build`／特性门／出包。

## 续作（2026-11-29，用户令「继续」——E-0304 增补一·同窗取证零写码）

- 目标：闭第 66 轮登记的写码前置未决①（选灯物体位置来源）与④（色字节缓冲构建体），顺带②⑤。
- 证据：脚本升 v2（sha256 `af3be80c70813d35ff8ef1fe80a374b11399d296c675c534a7f2f81b94ac88ab`）；摘要重生成（362/362，sha256 `883a8a161c5a156a97e5b1cd225ec07cc793d520000e7502df57a1a1ce85c03d`，双跑同值）；详情 `docs/evidence/e0304.md` 增补一（事实⑪–⑯、本档勘误、消费契约 v2、未决 v2）。
- 定谳要点：①选灯位置＝`CSpriteMini_` 世界基（+0x64）× 对象记录枢轴（+0x10c＝子对象枢轴均值）；**勘正本档 v1 事实⑦后半**——`GL_COLOR_MATERIAL` 只随带顶点色的奇数档格式开，独立色槽全镜像无喂数站、交织路唯一入口是精灵四边形发射 ⇒ 模型批走材质路径（强推断），Unshaded 层仅 EMISSION（未决④销案）；⑤雾门＝状态位 ∧ (`Gfx NoFog`==0)；设备 vtable 基/派生关系。
- 资源：模型档自 `testdata/WarcraftIIIFrozenThrone/War3x.mpq` 重提取（sha256 同 v1）；用后即删本地拷贝。零 `crates/` 改动、零 War3.exe、零 REA job。
- 未决（现行）：①′对象记录枢轴的对象树来源与菜单相精灵基实值；②场景缺省灯 ApplyLight 虚调用站；③灯色超 1 的驱动行为；④′趟记录顶点格式写方；⑥菜单相雾参数效果。
- 实现范围：无（纯取证）。登记面：`e0304.md` 增补一＋⑦/契约 3 行内勘正标记；`docs/EVIDENCE.md` E-0304/E-0303 行 token；`docs/evidence/e0303.md` 尾续注；`docs/TRACKS.md` 三处；`README.md` 一句；台账第 66 节续作条目；本记录。
- 验证结果：解析脚本 v2 `asserts 362/362 PASS`（`--summary` 双跑 sha256 同值）；`evidence_index_format` 5 passed／0 failed；正式门禁 `./war3rs.ps1 test`（`powershell.exe -NoProfile -ExecutionPolicy Bypass -File`）**EXIT=0，305 块 3095 passed／0 failed／0 ignored**（日志 `.local/pkg-analyze-20261128/gate-test-66b.log`）。零 `crates/` 改动故未跑 `build`／特性门／出包。本地模型拷贝用后已删。

## 续作二（2026-11-29，E-0304 增补二·同窗取证零写码）

- 目标：闭增补一余下的写码前置①′（对象记录枢轴来源）与④′（模型批顶点流格式写方）。
- 证据：脚本 v3（sha256 `35385fcc…b19e`）；摘要 389/389（sha256 `493158a645278bacdc5bf9decea250fed18c3b56d9a2fdeeb6219938f0abe32b`，双跑同值）；详情 `docs/evidence/e0304.md` 增补二（事实⑰⑱／契约 v3／未决 v3）。
- 定谳：④′闭（格式恒 2）；①′收口（枢轴恒零 ⇒ 选灯位置＝模型实例世界原点）。**勘正增补一一处读法**：`FUN_6f138ee0` 取的是材质槽带条目 +0（非对象记录）——增补一 N 段「[趟记录+0]」的措辞在摘要 v3 已随 P 段钉正。
- 未决（现行）：①″②③⑥（详 e0304.md 增补二）。
- 实现范围：无（纯取证）。登记面：`e0304.md` 增补二；`docs/EVIDENCE.md` E-0304 行 token；`docs/TRACKS.md` 三处；台账第 66 节续作二条目；本记录。
- 资源：模型档再次自 testdata `War3x.mpq` 临时提取，用后即删。零 `crates/` 改动、零 War3.exe、零 REA job。
- 验证结果：解析脚本 v3 `asserts 389/389 PASS`（`--summary` 双跑 sha256 同值）；`evidence_index_format` 5 passed／0 failed；正式门禁 `./war3rs.ps1 test` **EXIT=0，305 块 3095 passed／0 failed／0 ignored**（日志 `.local/pkg-analyze-20261128/gate-test-66c.log`）。零 `crates/` 改动故未跑 `build`／特性门／出包。本地模型拷贝用后已删。

## 续作三（2026-11-29，用户令「继续」——转写码窗；开启即遇证据洞，回取证登记，零行为代码）

- 目标：开写「受光层光照消费刀」（契约 v3）。
- 写码前复核：契约 v3 的前提「场景灯未使能 ⇒ 受光面只会≤现行」只由第 47 轮镜像 16 字节支撑；复核场景灯对象时发现 `CLight::ApplyLight`（槽 3）即置使能并带环境 (1,1,1)·1.0——**前提不成立的风险高，方向可能相反**（详见 `docs/evidence/e0304.md` 增补三）。
- 处置（按 AGENTS「消费中发现证据空洞：先登记未决、补录、再回写码」）：零桥复读登记事实⑲–㉒；FDF 语料扫描（74 档零灯语句；临时提取档已删）；**写码刀标阻塞**，不开写。
- 证据：脚本 v4（sha256 `4d71bd72…e840`）；摘要 476/476（sha256 `2e1b0ec50df82e47632954947f170c381539d2103d60f9221e6008a81a025111`，双跑同值）。
- 未决（现行，阻塞级）：②′场景灯在菜单相的使能与参数；沿留①″③⑥。
- 实现范围：无（零 `crates/` 改动）。登记面：`e0304.md` 增补三；`docs/EVIDENCE.md` E-0304 行 token；`docs/TRACKS.md` 三处（可写刀改「阻塞」、下一取证窗）；台账第 66 节续作三；本记录。
- 验证结果：解析脚本 v4 `asserts 476/476 PASS`（`--summary` 双跑 sha256 同值）；`evidence_index_format` 5 passed／0 failed；正式门禁 `./war3rs.ps1 test` **EXIT=0，305 块 3095 passed／0 failed／0 ignored**（日志 `.local/pkg-analyze-20261128/gate-test-66d.log`）。零 `crates/` 改动故未跑 `build`／特性门／出包。临时提取的 FDF 与模型档均已删。
