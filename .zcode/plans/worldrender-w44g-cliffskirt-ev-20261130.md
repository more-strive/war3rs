# 世界渲染 w44 第⑦轮（W8 窗·纯取证）：裙边体／阴影掩码贴图子系统／重放置后处理／设备层调用边界

- 开工：2026-11-30。窗=主目录（分支 main），开工基点 HEAD=`e397284c`==`origin/main`（`git fetch` 后核）。
- 身份核对：War3.exe sha256 `487622df…7e0f2`、Game.dll sha256 `e04d1716…0c3a`（testdata 实测全同）。
- 纪律：公共记忆 `war3rs-window-common-prompt` 全读并照做；零 `crates/` 触碰、零 War3.exe 启动、零 attach、
  零 REA job。共享桥 `--status`=驱动未运行／Ghidra 桥冷（队列 16）——不预热、不开冷桥、不动队列；全程
  零桥 capstone（复用 `evidence/parsers/e0300-w44e-zero.py`）＋`uc_emu32.py` 真实字节执行对拍；Ghidra
  伪码与 xrefs 复采列待桥项。
- 撞面：并行窗 M5（菜单取证，`e0303.md`）、B5（对局取证，`e0250.md`）与本窗零文件交集；共享文档只有
  `docs/EVIDENCE.md`、`docs/TRACKS.md`。开工 `git status` 仅三份未跟踪派工单
  （`parallel-development-prompts-20261128／-20261130／-20261130b.md`）=派工窗件，不碰。收班时他窗已把
  `ff086602`／`44e1cd38` 等提交落到 main（文件面与本窗不相交，仅共享文档重叠）。

## 目标

把 E-0300 增补八 E 节「仍缺」八项闭合为写码窗可消费的落码契约＋验收向量（任务书 Q1–Q6），给 w44⑥ 登记的
五个结构化 Unsupported（`CliffSkirt`／`ShadowProjection`／`CliffReplacePost`／`CliffDevicePath`／
`CliffTypeTexture`）铺落码契约。带是否入呈现由下一把写码窗按本窗证据定，本窗不宣称外观。

## 证据 ID

E-0300（增补八 A–G、消费注记七、增补三 J／M、增补五 U〔`FUN_6f740da0` 级联〕；本窗产出＝增补九，不占新号）；
E-0268（面①设备槽 18..32 全表、面②PTYP2 顶点变换站、`FUN_6f705120` 记述〔本窗勘正候选〕）；E-0234（提交原语族、
槽 26-30/38 包装层）；E-0106（GL 45 槽表 @0x6f95d960）；E-0274（`FUN_6f0e38d0` 槽 25→ctx+0x228；模型侧
`FUN_6f0e35b0` 实参形）；E-0252（事实③ `FUN_6f6fe6d0` 第二参＝旗标指针）；E-0112（行变换体与 GL 常量命名）；
E-0127（设置 id 语义表：`miplevel`＝0x09、`texquality`＝0x08、`unitshadows`＝0x0e、`particles`＝0x0b）；
E-0026／E-0055／E-0095（INI 读键族：一键多值 KEYVALUE 链、按序号取值、串转 int）；E-0298（六期 T 法线载荷、
边界支）；E-0249／E-0212（地形点表与角记录）；E-0304（设备格式应用侧、逐物体选灯格）。

## 资源/REA 依赖

- 零 REA job。零桥公共件 `evidence/parsers/e0300-w44e-zero.py`、`e0300-w44e-probe-facts.py`（体转录／调用站／
  跨通道比对）；执行台 `evidence/parsers/uc_emu32.py`（unicorn 2.1.4，`.local/pylib`；capstone 5.0.7；numpy）。
- 目标 `testdata/WarcraftIIIFrozenThrone/Game.dll`（sha256 见上，探针首步不符即停）。
- 原版文件解析：`UI\MiscData.txt`（War3Patch.mpq 生效，9954B，sha256 `d097d3cb…7d9b516`，`[FogOfWar]` 节 10 键）；
  `TerrainArt\CliffTypes.slk`（War3x.mpq 生效，36 行）与三图（`(2)BootyBay.w3m`／`(4)LostTemple.w3m`／
  `DotA v6.83d.w3x`）沿 w44f 探针同一读取器（解析器版本＝在库件，未改）。
- 在库体回读：`evidence/parsers/e0300-rawindex.py --body`（11348 结果／5798 地址）＋w44e 主摘要的 capstone 转录。

## 查库先行（开窗首动；结论）

- 命中并引用：增补八／消费注记七全部函数体与「仍缺」「仍阻塞清单」；增补三 J3（0x4c 槽布局）／J6（块级槽 UV
  式——本窗以真身执行勘正其顶点序，见增补九 K4）；E-0268 的 `FUN_6f705120`「条带／四边形展开」记述（本窗
  勘正为线框边展开）；E-0127 设置 id 表（`dev+0xd4`＝`miplevel`、`ctx+0x970` bit8＝`unitshadows`、
  `ctx+0x21e4`＝`texquality==0` 均由此对号）；E-0112（行变换与 GL 常量）；E-0106／E-0212（GL 侧，调用边界内
  不另起炉灶）；E-0026／E-0055／E-0095（INI 读键族，解释 `FUN_6f701d50` 的「键+序号」四次读）。
- 语料侧查库：本机四档 MPQ 生效文件中仅 `UI\MiscData.txt` 含 `[FogOfWar]` 节（`config.txt` 只有
  `[Game]`／`[Battle.net]`，`UI\war3skins.txt` 只有界面节）；配置对象 `[0x6fbed44c]` 的装载体沿 E-0264
  未决⑨（同域），未重裁。
- 空洞（本窗零桥首采、在档无 Ghidra 体文本的 43 体）：`FUN_6f72abd0／6f7217b0／6f743e80／6f727210／6f7424c0／
  6f7424e0／6f73ede0／6f742500／6f729fc0／6f73d850／6f73f430／6f70a260／6f0e57a0／6f0e5790／6f0e6d80／
  6f0e6d70／6f0d3760／6f0e6980／6f0e45d0／6f0f0a30／6f0e5040／6f0ec030／6f0e3280／6f0e6b40／6f0e3830／
  6f0d6d90／6f76f820／6f76f240／6f70a6c0／6f73d8d0／6f742970／6f70e240／6f770510／6f76ca70／6f73cf60／
  6f73df60／6f71f040／6f71ef30／6f71ede0／6f7209c0／6f017bb0／6f017bf0／6f017c10`——零桥 capstone 全尸已入
  摘要 B 节，对拍以真实字节执行为准；Ghidra 伪码／xrefs 复采列待桥项（增补九 I1）。
- 在档互证：体文本直调序列 110 份（序列同 104／集合同·序异 5／异 1——异者＝`FUN_6f7178d0` 在档伪码缺
  `0x6f771b16`〔向量析构迭代器〕1 个直调，字节为准）；procedure_assembly 21 份共同地址归一后零差异。

## 实现范围（纯取证零码）

- `docs/evidence/e0300.md`：认领块＋**增补九**（A 裙边体／B 阴影掩码贴图子系统／C 重放置后处理与上传体／
  D 设备层调用边界／E 任务书 Q6 与勘正候选复核／F 落码契约／G 销案表／H 验收向量／I 未决／J 他机运行期
  配方／K 勘正候选／L 验证；CRLF 追加 154 行）。
- `docs/EVIDENCE.md`：E-0300 行增补列追加 token「增补九：裙边/掩码贴图/后处理/设备边界契约（零桥+真字节
  对拍）」（只改增补列；HEAD blob＋本窗增量）。
- `docs/TRACKS.md`：TR-RENDER 待取证②与前沿行②里世界渲染那几句（HEAD blob＋本窗增量）。
- 台账 `.zcode/plans/worldrender-parity-ledger.md`：文末追加 w44 第⑦轮。
- `evidence/parsers/`：主探针 `e0300-w44g-cliffskirt-probe.py` v1（sha256
  `78eff139f8ef257b9dd7748992e0b985eb3aaf40d71d46b81dda7fe30c734f1e`）、执行台 `e0300-w44g-emu.py`、场景
  `e0300-w44g-scenarios.py`、手写模型 `e0300-w44g-models.py`、对拍 `e0300-w44g-compare.py`／
  `e0300-w44g-compare2.py`、三图向量 `e0300-w44g-corpus.py`；摘要
  `evidence/summaries/e0300-w44g-cliffskirt-probe.txt`（10082 行，sha256
  `91177837e181383fd0d3a2145498e14016a5babd8ef332817ca989d09a8a2ae1`）。
- 零 `crates/` 触碰、零 War3.exe 启动、零 attach、零 REA job。

## 未决项（取证侧；详增补九 I）

1. 待桥项 43 体（上节空洞清单）。
2. 投影 pass 与回退绘制的**设备状态**（混合、纹理环境、深度、`FUN_6f0e3710` 辅助纹理级应用侧）——决定掩码贴图
   在帧内的着色含义，是 `ShadowProjection` 的呈现阻塞。
3. 表 0 起点色 `[0x6fbeda0c]` 无直接写方（BSS，盘面口径 0；负结论带界）。
4. 控制台 `termesh` 在发布版的可达性（`ctx+0x150` 常规路径恒 0 的口径界）。
5. 回退对象：0xa0 槽对象注册方、类号表 `0x6fa585a0／0x6fa585d0`、`FUN_6f737310` 颜色分支。
6. 脏窗字节数组 `ctx+0x280` 的生产与重建体。
7. 脏后重传路径（设备态重载体→纹理对象槽 14→槽 0）。
8. `FUN_6f729260`／`FUN_6f738ed0` 两个创建站宿主两通道零引用（未排除相对偏移表或运行期计算引用）。
9. 死码判定（13 体）的界；D3D 派生体不逐；GL 上传脏矩形支对掩码贴图不触发但未单独执行验证。
10. 运行期面（ShadowTexture 实值、脏位时序、旗标实值）只写他机配方（增补九 J）。

## 验证结果

- 主探针：自检 **24 项全过**；`--write` 后 `--check` 双跑 **ALL-MATCH**（输出 sha256
  `2c4f1ffff6b8b8595dc0f3fe446f3f8bfffba9247259f8648d081414b45c7202`；复跑 `python -I -X utf8
  evidence/parsers/e0300-w44g-cliffskirt-probe.py --check`，约 5.5 分钟）。
- 手写模型 × 真实字节执行对拍 **32 节全符**（裙边 108 节点／数组粒度 624 点／reserve 各 40 步／线框 104 例／
  脏块 84 矩形／脏矩形 16 步／LUT 32 表／行变换 24 例／块级 quad 24 轮／上传体 10 例／块级槽 UV·索引·节点 UV
  40 块／cliff 纹理面 80 例／脏位分派 184 例／迷雾填充 40 例／回退门 32768 例／投影 pass 8 组／GL 上传参数
  2048 例／…）；三图语料模型通道＝执行通道、门=0 调用 7779 次零事件、吸附后几何＝w44f 在档钉值。
- 负结论两通道：裙边门（dword 出现点分类＋全 .text 绝对地址操作数扫描）；`ctx+0x95c`（全 .text 存取站＋在档
  体文本）；`ctx+0x970` 位 6/7/15（存取站×宿主可达性）；`ctx+0x150`（地形带写站×地形单例线索）；死码 13 体
  （E8/E9 站数 0 ∧ 全文件地址 dword 出现数 0）。
- `cargo test --workspace --test evidence_index_format`：**5/5 绿**（EXIT=0，1m32s；日志
  `.local/w44g/evidence_index_format.log`，sha256 `4e1aa57ac786f4cdf9476f8ae2df46d9ab0d44f42ed05215496f673679f72b5b`；
  工具链 `D:\c-migrated` 真身目录前置 PATH；lib 13 条既有警告全在他窗文件）。
- 聚焦口径：纯取证零行为代码，未跑全量 `war3rs.ps1 test`／`build`。
- 被对拍拦下并在入档前改正的手读错误四处（增补九篇首）；另两处草稿笔误在落盘前自检改正（`FogOfWar` LUT 向量
  行数 24→20、内部图元 mode→GL 映射笔误）。

## 坑（本窗实录）

1. unicorn 执行台的整函数替身对同址重复挂钩不生效——复用 rig 时可变状态须挂 rig 属性（闭包捕旧值会读到上一
   场景的集合）；同理合成纹理值区布局写错会以「绑定块对象为 0」暴露，先核自己的合成件再疑真身。
2. `python -I` 的 heredoc 超 ~150 行尾残；长脚本一律先写文件再跑。`Write` 工具路径打错会在仓外建目录
   （`D:\code\GameCodeCode\…`，已移回并删除）。
3. 探针自检期望先跑后填：首跑 7 项不符全是台架（存取标记解析、thunk 是增量链接形 `55 8b ec 5d e9`、
   对齐填充判据缺 `mov r,r`／`lea esp,[esp]`、在档伪码缺一直调），逐项对照读数再定稿；模型侧另有 3 处真错
   由对拍拦下（见篇首）。
4. `window_stage.py index-row` 只做「锚行后插新行」，改既有行须自 `git show HEAD:path` 构造 blob。

## 收班节回填（2026-11-30）

- **提交**：`3a460529`（`window_stage.py commit`，临时 index＋CAS；13 件：`docs/evidence/e0300.md`〔认领块＋增补九
  154 行，CRLF 保持〕、`docs/EVIDENCE.md`〔E-0300 行 1 行〕、`docs/TRACKS.md`〔TR-RENDER 两行各一句〕、世界渲染台账
  〔w44 第⑦轮 13 行〕、任务记录、`evidence/parsers/e0300-w44g-*` 七件、摘要一件；`--dry-run` 与 `git show --stat`
  清单一致）。共享文档两件走 `PATH=BLOBFILE`（自 HEAD `44e1cd38` 构造、行尾原样；工具报 `SKIP-WORKTREE-SYNC`
  后以 `git show HEAD:path` 对盘面 bytes 比对＝全同）。sentinel=`clean`。
- **推送**：`44e1cd38..3a460529 main -> main`（按默认配置的代理路线，快推非强推；`git ls-remote` 核远端＝
  `3a460529`；`rev-list --left-right --count origin/main...HEAD`＝`0 0`）。本节与其后的勘误小提交另行推送。
- **工作树复核**：提交后 `git status --short` 仅余三份他窗未跟踪派工单（`parallel-development-prompts-*.md`），
  零本窗残留。
- **清理**：`.local/w44g/` 草稿 244 件（约 4.2MB：在库伪码回读件 `lib/`、转录件、调试脚本、探针各轮运行输出、
  blob 件、增补九草稿）已删；保留 `evidence_index_format.log`（清理后重跑件）。探针可随时重新生成摘要
  （`--write`／`--check` 各约 5.5 分钟）。
- **失误与补救（如实）**：清理脚本前半段按保留名单删顶层文件、后半段又对整目录做了一遍递归删除而未带名单，
  把 5 个该留的记录一并删了——其中 `evidence_index_format.log` 的 sha256 `4e1aa57a…` 已被本记录「验证结果」与
  `e0300.md` 增补九 L 节引用。`os.remove` 不进回收站，无法逐字节找回。补救＝同口径重跑该套件（5 passed／0
  failed、EXIT=0；构建缓存命中 0.2s）留新日志于同路径，sha256
  `6dbdaca87cdf7d42fe9dd0313cf65f985b695f738b4b81aea18b2f4d9e01a211`；`e0300.md` 增补九 L 节末追加「收班注记」
  写明误删与新哈希（旧记载不改）。已提交的探针、摘要与增补九正文不受影响。
- **项目记忆**：新增 `war3rs-w44g-cliffskirt-ev-20261130`（世界渲染二级索引 `INDEX-worldrender.md` 指针行）；
  `war3rs-unicorn-exec-channel` 补 ⑫（同址重复挂钩不生效、合成纹理值两级、定稿后改依赖件即 MISMATCH 等）；
  `war3rs-window-toolkit` 补 2026-11-30 条（`index-row` 只插新行；清理脚本须 dry-run＋单一保留判定）。
- **下一窗入口**：写码窗（消费增补九 F 节：`CliffSkirt`／`CliffReplacePost`／`CliffDevicePath`／`CliffTypeTexture`
  销案＋`ShadowProjection` 数据面，以 H 节向量为验收；带仍不入呈现）或取证班（投影 pass 设备状态＝呈现阻塞
  首项；脏后重传路径；43 体待桥复采）。运行期面走增补九 J 他机配方。
