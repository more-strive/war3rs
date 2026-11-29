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

## 续作四（2026-11-29，用户令「继续」——取证窗：运行期只读探针＋雾设备面＋数据源；场景灯冲突闭、写码刀阻塞解除，零行为代码）

- 目标：闭 E-0304 增补三的阻塞项（菜单相场景灯使能与参数）并补雾面。
- 证据 ID：E-0304 增补四（事实㉓–㉘、契约 v4）；引用 E-0022／E-0056／E-0096／E-0234／E-0303。
- 资源/依赖：Game.dll 基准哈希（脚本逐跑断言）；`War3x.mpq!UI\Glues\MainMenu\MainMenu3d_exp\MainMenu3d_exp.mdx` 与 `War3Patch.mpq!UI\MiscData.txt` 经 `w3cli mpq extract` 临时提取（用后已删、不入库）；**本机原版运行三跑**（AGENTS 2026-11-13 15:58 口径：窗口模式＋离屏巡视＋只读原语＋外部 taskkill；探针源码留外部工作区不入仓）。
- 运行期经过（如实）：跑 1（pid 42156）探针脚本命名冲突在首次巡视内崩溃且位于 try/finally 之前 ⇒ 自动收进程未执行，窗口可能短暂在屏，由我方外部 taskkill 收进程；跑 2（pid 32344）读数整读跨页失败零有效字段，且旧判据的在屏目击标志为真（计入首轮移动前位置，未记时刻，不能排除曾回屏）；跑 3（pid 42760）有效（40 样本，修正后判据全程未见在屏）。
- 关键事实：场景缺省灯全程禁用、八槽零方向型记录；本模型五盏 Omni 全上传（堆下标 0 为占位槽——v1「候选数−1」读错）；模型批记录 0x0/0x10（光照开、雾开）；模型批雾＝线性／起 0.0／终 7000.0／色 (178,178,204)＝`UI\MiscData.txt` `[MenuZFog]` 第 2 组，UI 象限＝`[DefaultZFog]` 且雾关（第 47 轮「雾不生效」读于 UI 象限）；雾字段按 glFogf 实参定名（起/终/密，E-0022／E-0234 旧标勘误）；施加体属场景雾类 CFog（v4 读作 CLight 环境块有误）；灯位置按视图矩阵入眼空间。
- 契约 v4 改订（e0304.md 增补四）：五灯全参与；受光层逐顶点光照且 **alpha 同受光照**（v3「alpha＝趟色 A」勘正）；Unshaded 仅 EMISSION；雾在线性 0→7000 混 RGB（光照钳位后→纹理→雾→混合）；产品前置＝`FogParamsE0234` 字段名正名；验收输入/预期已列（单元数值例＋首帧同口径读数）。
- 未决（现行，不阻刀）：③灯色超 1 的驱动行为；⑩雾因子逐片元/逐顶点（驱动相关）；⑪进菜单瞬态过渡；⑫槽带条目逐层写方（记录 0x10 来源）。
- 实现范围：无（纯取证，零 `crates/` 改动）。登记面：`evidence/parsers/e0304_model_light_chain_extract.py` v5（R–U 段）；摘要重生成；`evidence/experiments/e0304-rt-menu-lights-fog.md`＋探针 JSON（gz）；`e0304.md` 增补四与行内勘正标记；`docs/EVIDENCE.md` 四行（E-0304 状态→部分证据→契约闭合；E-0022／E-0234／E-0303 勘误 token）；`docs/TRACKS.md` 四处；`e0022.md`／`e0234.md`／`e0303.md` 尾勘误补注；台账第 66 节续作四；本记录。
- 验证结果：解析脚本 v5 `asserts 812/812 PASS`（`--summary` 双跑 sha256 同值；不带可选输入 783/783）；`evidence_index_format` 5 passed／0 failed；正式门禁 `./war3rs.ps1 test` **EXIT=0，305 块 3095 passed／0 failed／0 ignored**（日志 `.local/pkg-analyze-20261128/gate-test-66f.log`；末次门禁前仅余文档改动——README 一句、契约 GL 规范出处、工厂调用站补钉后的哈希回填）。零 `crates/` 改动故未跑 `build`／特性门／出包。临时提取的模型档、MiscData 与规范 PDF 均已删。
- 下一步：写码窗「模型批光照＋雾消费刀」（契约 v4）——待用户发话再开；本地领先 origin 五笔未推送。

## 续作五（2026-11-29，用户令「继续」——写码窗：模型批光照＋雾消费刀；E-0304 契约 v4）

- 目标：落契约 v4 第 1–7 条并按第 7 条验收。
- 证据 ID：E-0304（事实㉓–㉘、契约 v4）；引用 E-0022／E-0056／E-0096／E-0234／E-0303。开工核对：目标哈希＝基准、解析器静态跑 783/783。
- 资源/REA 依赖：零 REA job；`War3Patch.mpq!UI\MiscData.txt` 经产品链读（运行期）；测试语料=`War3x.mpq!…MainMenu3d_exp.mdx` 与 `War3Patch.mpq!UI\MiscData.txt`（经 testdata，临时解出件已删）。
- 实现范围：`crates/war3/src/render/model_shading.rs`（新）、`render/model3d.rs`、`render/mod.rs`、`render/device/submitband.rs`、`menuflow/{assemble,runtime,window}.rs`；测试 `tests/menu_shading_e0304.rs`（新）、`tests/render_device_e0106.rs`、`tests/menu_bg_material_table_e0303.rs`。只开主菜单背景渲染器；角层与对局实体路径不动。
- 验证结果：`menu_shading_e0304` 9/9；定向 11 套件 94 项全绿；`./war3rs.ps1 test` **EXIT=0，306 块 3104 passed／0 failed／0 ignored**（日志 `.local/pkg-analyze-20261128/gate-test-67b.log`；首轮 `gate-test-67a.log` 在 `game_client_entry` 三测红后中止——见门禁实案）；`./war3rs.ps1 build` **EXIT=0**（日志 `.local/pkg-analyze-20261128/gate-build-67b.log`）。首帧同口径读数：首帧全帧均 (74.7,84.0,102.5)→(111.5,116.3,136.7)（参考 102.5,106.8,126.8：由偏暗 1.24–1.37× 转反超 1.08×）、bright 22,500→61,098（面占比 18.75%→50.9%，参考 42.4%）。出包 `dist/menu-preview/menu_preview.exe` sha256 `80301633…0ce9fd`（package-milestone 第二跑 REPRO match EXIT=0）。
- 未决（现行）：e0304.md 未决③⑩⑪⑫ 沿留；新增 ⑬Color 偏好三通道施加链、⑭同相位同宽高比机械对拍；残差（全帧反超约 8%、亮面占比 1.20×）无归因证据，不调参。
- 下一步：用户目测第 67 轮包；下一取证窗首选 ⑬（装载器 `FUN_6f2c2d10` 尾段 Color 偏好三通道／态 kind6 的消费体）；本地领先 origin 六笔未推送。

## 续作六（2026-11-29，用户目测回执＋新报缺陷查证——零码）

- 任务：用户令（目测第 67 轮包 `fc29030d…`）「现在的效果很好了，取消和确认的按钮还是往左偏移了」——回执登记＋查「确认／取消」位置。
- 证据 ID：E-0289（槽55 事实③）、E-0272（事实①）、E-0275（SetAlpha 定谳）、E-0233（背景层装配）；语料＝`UI\FrameDef\Glue\OptionsMenu.fdf` 三版本与 `UI\FrameDef\Glue\StandardTemplates.fdf`、`DialogWar3.fdf`（经 `w3cli mpq extract` 临时提取，用后已删、不入库）。
- 查证结论（详见台账第 67 节未决⑤）：FDF 三版本与三安装生效档逐字一致、模板尺寸一致、引擎槽55 初始化体直调面无布局写站、**窗口路径首帧数值定位**（包内原样 exe 离屏驱动进选项页）与无头布局矩形逐值一致——未复现「往左偏移」，不改位置。
- 未决（现行）：⑤原版同屏参照读数／所指对象／引擎虚调用改位；⑥选项页背景层显隐（窗口路径选项页首帧 91.8% 纯黑；屏域 [0,2] 为消费期承载，原版未取证）。
- 实现范围：无（零 `crates/` 改动）。登记面：台账第 67 节、`docs/TRACKS.md`、`README.md`、本记录。
- 验证结果：`evidence_index_format` 5 passed／0 failed（纯文档改动未跑全量门禁）；窗口路径驱动三跑如实记于台账（首跑类名失配致预览窗口在屏约 90 秒后收进程）。
- 远端状态：`origin/main` 现为 `f94fc02f`（前六笔已在远端——非本窗推送）；续作五「六笔未推送」一句自此作废；本续作登记提交本地领先一笔未推送（用户未令推送）。
- 下一步：待用户给原版选项页参考截图（或澄清所指屏／按钮对）后做确定性读数对拍；不凭观感调位。下一取证窗候选＝未决⑥。

## 续作七（2026-11-29，用户截图定址——写码刀「主菜单 RealmSelect 子面初始化隐藏＋case 0xe/0xf 显隐」；第 68 节）

- 任务：用户发来产品主菜单截图——所指「取消和确认的按钮往左偏移」＝主菜单**左侧中部**两枚「取消／确定」，不是上一轮核的选项页那一对。按产品命中表定址＝主菜单帧树 `RealmSelectCancelButton [35,383,114,406]`／`RealmSelectOKButton [215,383,294,406]`（战网「区域选择」子树）。续作六对选项页 OK／Cancel 的核查结论（与 FDF 逐值一致）不变，但「未复现」一句作废：偏移对象是这对。
- 目标哈希：`Game.dll` sha256 `e04d1716…b09d0c3a`／`War3.exe` `487622df…e5e0f2`（开工核，逐位符）。
- 证据 ID（全部在库，零新 REA job）：E-0166（槽55 `FUN_6f2be270` 汇编 raw `out-20261112014252-e166a-bind55-fields-253c.json`）、E-0177（显隐极性定案）、E-0114（case 0xe/0xf/0x17/0x18 表）、E-0273 事实②（realm 模式体）、E-0270（入场布防机制）；字节锚＝零桥直读基准盘面（capstone）。
- 根因：原版主菜单初始化体对 `RealmSelect`（+0x220）做 `SetAlpha(0,0)`＋槽52（＝隐藏），产品从未消费这一步（menuflow 档头「RealmSelect 子面」列为结构化沿留；E-0166 当年把槽52 读作「显示」——早于 E-0177 极性定案）⇒ 子树自早期版本起常驻主菜单。

**证据契约（落码前预登记）**

1. 槽55 `FUN_6f2be270`：`0x6f2be5d3 MOV ECX,"RealmSelect"`→查名→`0x6f2be5fb MOV [EBX+0x220],ESI`→`flags|=(+0x10|2)`→`0x6f2be614 CALL FUN_6f09ca50(0,0)`〔ECX=[+0x220]〕→`0x6f2be621 CALL [EAX+0xd0]`〔ECX=[+0x220]〕。字节 `0x6f2be601..0x6f2be627`＝`6a 00 6a 00 8b 41 10 83 c8 02 09 41 0c 8b 8b 20 02 00 00 e8 37 e4 dd ff 8b 8b 20 02 00 00 8b 01 ff 90 d0 00 00 00`。
2. 极性：E-0177 定案 `vt+0xd4（槽53）=显示、vt+0xd0（槽52）=隐藏`（产品单一源 `glue::gameover::frame_vt`）。
3. 槽3 `FUN_6f2d2410`（跳转表 `0x6f2d27a4`）：case 0xe→`0x6f2d2499`（`LEA ECX,[EDI+0x4b0]; CALL FUN_6f2c6450; [EAX]=1; PUSH 0; PUSH 0; MOV ECX,[EDI+0x220]; CALL FUN_6f09ca50; MOV ECX,[EDI+0x220]; CALL [EAX+0xd4]`@`0x6f2d24c1`＋音频 tag 0x1a）；case 0xf→`0x6f2d2504`（`FUN_6f2e5ae0([EDI+0x4b4]−1)`→`MOV ECX,[EDI+0x220]; CALL [EAX+0xd0]`@`0x6f2d251f`→`CMP [EDI+0x4ac],0; JNE 返回`，＝0 落穿 case 0x1a）。
4. 同构对照（ControlLayer +0x21c）：槽55 同式隐藏（`CALL [EAX+0xd0]`@`0x6f2be4a6`）；case 0x17 隐藏（@`0x6f2d2482`）／case 0x18 显示（@`0x6f2d2437`）；入场槽30 `0x6f2d7be0`＝`FUN_6f30eda0(this,0)`＋时长查询＋`FUN_6f7c0480(时长,0x18,this,0)` 布防（raw `out-20261111083540-e118b-cores-jtx4.json`）。
5. 进入条件（E-0273②＋零桥 asm）：`FUN_6f2dac00` 的门 `FUN_6f0be360(1)` 测的是 **RealmButton（+0x22c）+0x1d4 位 0**（`push 1; mov ecx,[esi+0x22c]`），非 RealmSelect 可见位；`+0x4a8==0`→`FUN_6f2c1a00`〔ECX=+0x4a0〕→存 +0x4c0→`FUN_6f2ec560(1)`；`FUN_6f2af360(1)`＝时长查询→`FUN_6f7c0480(d,0xe,this,0)` 布防＋`+0x4a8=1`；退出 `FUN_6f2af360(0)` 布防 tag 0xf。

**产品承载**

- RealmSelect 隐藏位＝`FrameBody::flags_c` 低 2 位（与 `show_war3_dialog` 屏隐同承载；槽9 守卫位＝绘制与 `layout_px_rects` 命中的单一门）——只置 RealmSelect 自身，后代经槽9 守卫随子树退出。
- 装配期：屏 2 `register_screen` 后执行槽55 初始化隐藏；每次切入屏 2 重走（原版主菜单屏按需构造、槽55 每构造执行一次；产品单趟构建⇒重进对接，同 `enter_options_controls` 口径）。
- 运行期：case 0xe→显示 RealmSelect；case 0xf→隐藏 RealmSelect（栈 resize／+0x4ac 落穿沿留形状级）。
- 不实现（沿留）：realm 模式进入链本体（case 2/0x12/0x13→`FUN_6f2ec560`→tag 0xe/0xf 定时器泵）；ControlLayer 初始隐＋入场定时 0x18 显示（产品现行＝入场即显示，稳态相同）；TFT 门对版本文字帧／Logo 的槽52（E-0166④ 旧读法「显」与 E-0177 极性相反——产品现行按显承载，待运行期读数定谳，本刀不动）。

**验收输入／预期（预登记）**

1. 字节锚：Game.dll sha256＝基准；上述三处站字节、跳转表四项、名字串逐位符。
2. 模型：`visibility_for_case(0xe)=Some(true)`、`(0xf)=Some(false)`、其余 `None`；合成帧树上 `apply_slot55_init` 只置 RealmSelect 自身隐藏位，子树矩形全部退出 `layout_px_rects`。
3. 真语料端到端：屏 2 装配后 `layout_px_rects` 无 RealmSelect 子树帧；绘制列表 quad 减少量＝RealmSelect 子树 quad 数、其余 quad 逐位不变；屏 3..15 绘制列表逐位不变；鼠标候选表屏 2 不含 RealmSelectOKButton／RealmSelectCancelButton。
4. 分发：`dispatch_case(2,0xe,0)`→RealmSelect 可见且重走出 quad；`dispatch_case(2,0xf,0)`→隐藏。
5. 窗口路径首帧：主菜单首帧客户域 x∈[30,370) y∈[375,415) 内两枚按钮面消失（数值定位）。

**续作七 结果（回填）**

- 实现范围：`crates/war3/src/glue/evtrt/realmselect.rs`（新）、`glue/evtrt.rs`、`menuflow.rs`（档头沿留清单）、`menuflow/assemble.rs`、`menuflow/runtime.rs`；测试 `tests/menu_realmselect_e0166.rs`（新）、`tests/game_client_menu.rs`（+1）。
- 验证结果（实际输出）：定向 `menu_realmselect_e0166` 4/4、`game_client_menu` 10/10；`./war3rs.ps1 test` **EXIT=0，307 块 3109 passed／0 failed／0 ignored**（`.local/pkg-analyze-20261128/gate-test-68a.log`）；`./war3rs.ps1 build` EXIT=0；`package-milestone` 首跑 EXIT=1（对旧包失配，预期）／第二跑 EXIT=0——包 `5878bb0a…ed4acb` REPRO match。窗口路径首帧对拍（新旧包）：全帧仅 10,162 像素变化、全部在 x∈[35,366] y∈[375,415]。预登记验收第 2 条「合成帧树」改以真语料帧树执行（覆盖面相同），其余逐条如验。
- 驾驶过程如实：窗口驱动三跑——首跑按窗口类名「winit window」定位失配（本库 winit 0.30.13 类名＝`Window Class`）致预览窗口在屏约 90 秒后收进程；二跑误选 winit 辅助消息窗（18×18）；三跑起按 800×600 客户域筛窗成功。自产预览程序，非 War3.exe。
- 未决（现行）：E-0166 未决⑦（版本帧／Logo TFT 门槽52 极性，需运行期读数）；realm 模式进入链本体；ControlLayer 初始隐＋入场定时 0x18。

## 续作八（2026-11-29，用户令「还有水面会一闪一闪的」——取证＋写码：E-0305 BLP JPEG 路四分量分量序勘误；第 69 节）

- 任务：定位并修主菜单水面闪烁。开工核：四 MPQ 哈希＝摘要 A 节同值（探针逐跑断言）；Game.dll 不涉。
- 方法：自产预览窗口离屏抓帧 240 张→纯水面窗逐帧统计（实验记录 `evidence/experiments/e0305-water-flash-series.md`）→单帧突变周期＝翻页轨周期 1.290 s→产品链审计定位 TEXS[20]→文件域双编码逐像素对拍→全链普查。零 REA job、零 War3.exe 启动／attach。
- 证据 ID：E-0305（事实①–⑦、落码契约 1–4）；勘误引用 E-0235 刀4、E-0051 档头；复用 E-0303 事实㉝、E-0112、E-0057。
- 查库先行结论：E-0235 刀4 的「Adobe 反相 CMYK」读法以 PIL 等价为据，非引擎字节证据；其未决17／18 即本洞。
- **证据契约（落码前预登记，详 e0305.md「落码契约」）**：四分量分支 `R=255−c2`、`G=255−c1`、`B=255−c0`、`A=255−c3`（c＝`jpeg-decoder 0.3.2` 对无 Adobe 标记流的输出），落 `Pixels::Bgra`；不乘 K、alpha 不恒 255、不按头 alpha 深度分支；`rgba8_payload`／调色板路／mip 链／采样映射不变；Adobe APP14 流语料零样本不立契约。
- **验收输入／预期（预登记）**：①真语料锁——产品路径解 `Textures\ocean_h.03.blp` 对调色板路同帧逐像素差 <2.5 且逐通道均衡、alpha 平面统计一致；②`Blue_Glow2` 中心像素 (97,95,137,255)、`Albatross` 抠图 alpha、`Ice_Natural01` 右下角 alpha=0；旧 PIL 锚测试替换；③全量 `./war3rs.ps1 test`／`build`／`package-milestone` 第二跑 EXIT=0；④修复后包离屏序列抓帧纯水面窗零单帧突变；⑤首帧同口径读数修复前后对参考（只报数字与方向）。

**续作八 结果（回填）**

- 取证落库：E-0305 证据档＋探针 v1＋摘要（19/19）＋修复前抓帧序列实验记录——提交 `0917547c`（纯取证零写码）。
- 实现范围：`crates/war3/src/blp/mod.rs`（四分量分支映射＋`has_adobe_app14`＋档头勘误）；测试 `tests/blp_jpeg4_e0305.rs`（新，6 条）、`tests/blp_e0051.rs`（旧 PIL 锚替换）；连带 `tests/render_terrain_geoset_source.rs`（w41 三图帧哈希重钉＋三图失配一次报齐）。探针升 v2（G 节读修复前／后两份序列并逐份断言，摘要 23/23 双跑同哈希）。
- 验证结果（实际输出）：定向 `blp_jpeg4_e0305` 6/6、`blp_e0051` 7/7；`./war3rs.ps1 test` 首跑 EXIT=101（唯一红＝`render_terrain_geoset_source::three_maps_source_truth_chain_oracle` 帧哈希钉；`--no-fail-fast` 复核 308 块 3114 passed／1 failed——解码修正的预期后果）→ 重钉后复跑 **EXIT=0，308 块 3115 passed／0 failed／0 ignored**（`.local/pkg-analyze-20261128/gate-test-69b.log`）；`./war3rs.ps1 build` EXIT=0；`package-milestone` 首跑 EXIT=1（对第 68 轮包失配，预期）／第二跑 EXIT=0——包 `42895e32…908b0392` REPRO match。
- 预登记验收对账：①②③如验；④「零单帧突变」**未按字面达成**——紫闪（红蓝对调帧）消失（>6 占比 >0.10 的抓帧 12→0），同翻页位置残余 +1.5…+1.7 的单帧变亮（调色板帧每通道 4 位对 JPEG 帧 8 位；转写上引擎同构，原版未观测）→ E-0305 未决④；⑤首帧读数只报数字与方向（详 e0305.md 消费注记），未调参。
- 驾驶过程如实：自产预览程序（非 War3.exe），按本进程 PID 定位窗口、首次轮询到即移至 y=−30000（同续作七）；抓帧序列 1 跑（240 张）、首帧读数配方 5 跑、首帧 dump 1 跑；零 War3.exe 启动、零 attach。
- 未决（现行）：E-0305 未决①–④；用户尚未目测本包。
