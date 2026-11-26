# 世界渲染 w44 第⑤轮（T2 窗·纯取证）：cliff 带／水面带绘制前置——变换步矩阵原语

- 开工：2026-11-26；收班：2026-11-27。窗=主目录（分支 main），基点 HEAD=`ad0a5eae`（开工时本地
  `origin/main` 同；`git fetch` 两次 TLS 断连，收班前重试）。任务书引用的 `a518cb72`（w44④）在 log
  可见；收班时 HEAD 已被菜单窗推进到 `c9265676`（提交前重核）。
- 身份核对：War3.exe sha256 `487622df…7e0f2`、Game.dll sha256 `e04d1716…0c3a`（testdata 实测全同）。
- 纪律：公共记忆 `war3rs-window-common-prompt` 全读并照做。**零 crates/ 触碰、零 War3.exe 启动、零
  attach、零 REA job 投递**。共享桥 `--status`=驱动未运行／Ghidra 桥冷（队列 7）——按纪律不预热、
  不开冷桥、不动队列；全程走零桥 capstone 通道，Ghidra 伪码与 xrefs 列待桥项。
- 撞面：菜单取证窗（T3）在 `e0303.md`／`e0302.md`／菜单台账追加，本窗不碰；开工 `git status` 另见
  `docs/evidence/e0250.md`（M）与 `battle-motion-ev2`／`menu-evidence56` 两份任务记录=他窗在途，不碰。
- 文件面：`docs/evidence/e0300.md`（文末追加认领块＋增补八；纯 CRLF，逐行保留）、`docs/EVIDENCE.md`
  （E-0300 行增补列 token）、`docs/TRACKS.md`（TR-RENDER 待取证②与前沿行、台账索引行）、本台账
  `.zcode/plans/worldrender-parity-ledger.md` 新一轮、`evidence/parsers/e0300-w44e-*`、
  `evidence/summaries/e0300-w44e-*`。

## 目标

任务书四项（按价值序）：①五矩阵原语本体（`FUN_6f1ad590`／`6f1ab630`／`6f1ade60`／`6f729040`／
`6f726380`）；②连带 12 体 asm（仅伪码单发、寄存器实参被隐藏）；③三个零散值（`FUN_6f703b80` 调用站
EDX、`DAT_6fbede6c` 写方、`TerrainModel+0x78` 写方）；④定稿「cliff 带／水面带放置·变换·吸附·绘制
落码契约」。产出=e0300.md 增补八（事实、勘正候选、定稿契约、未决）。

## 证据 ID

E-0300（消费注记六阻塞清单、增补三 J/K、增补四 L、增补五 R·S、增补六 O·Q、增补七 T）；E-0235
（装配体 FUN_6f749c10）；E-0268（面①②④：FUN_6f736c20／6f737500／6f722900／6f714650·520）；E-0252
（事实④）；E-0282（五期 M 勘正候选）；E-0298（R-G3 收窄）；E-0249（R3 `DAT_6fbede6c` 裁决）。
本窗为 E-0300 增补（不占新号）。

## 查库先行（开窗首动）

- 全库 `docs/evidence/`＋`evidence/summaries/`＋`evidence/raw/`＋`evidence/jobs/`＋`crates/` 逐地址计数；
  `e0300-rawindex.py`（11348 结果／5798 地址）复核：五矩阵原语与内层体 `6f1ad5f0` **NOT IN LIBRARY**
  （仅作 `FUN_6f73e130` 伪码里的 callee 名出现）=真空洞；12 体在库**仅伪码**（无 asm）。
- 连带内层体：`6f1ad5f0`（轴角阵）无体；`6f1ab770`（矩阵乘）／`6f0d0af0`（恒等阵）／`6f7262b0`
  （格四角层 min/max）在库仅伪码。
- `6f714650`／`6f714520` 各档判读汇总：e0252 事实④1「角点 12-float 载荷刷新带…精确生成算术=残留
  R-G3」→e0282 五期 M 勘正候选「该体只读，生成公式不在其内」→e0298 一期收窄升定谳（生成体=
  `FUN_6f71f570` 经 `FUN_6f73cd30`）；e0268 面④给细读（cell idx→(row,col)→四角基面高度
  `FUN_6f7279d0(rec,4)`→`FUN_6f714520` 近角门→z 差 ≥2^-23 才回写）；e0300 增补五 R=格角吸附。
  （逐条对 asm 的裁定见 e0300.md 增补八。）

## 资源/REA 依赖

- 零桥通道：`evidence/parsers/probe_e0250e_cells.py` 的 `Img`（PE 映射／锚点／`func_range` 边界规则／
  调用目标解析）＋`probe_e0250e_bodies.py --dump`；本机 capstone 5.0.7。
- 在库伪码回读：`evidence/parsers/e0300-rawindex.py --body`。
- 语料对合只读引用：`evidence/summaries/e0130-mpq-effective.txt`（E-0130 MPQ 覆盖序生效清单）。
- 本窗探针（复跑即再取证，确定性输出）：`python -I -X utf8 evidence/parsers/e0300-w44e-matrix-probe.py
  [--mode main|sweep78] [--check] [--write]`；六件脚本与两份摘要的 sha256 登记在 e0300.md 增补八依赖表。

## 取证面（结果）

- ①五矩阵原语：`FUN_6f1ad590`／`6f1ab630`／`6f1ade60`／`6f729040`／`6f726380`＋内层 `FUN_6f1ad5f0`／
  `6f1ab770`／`6f0d0af0`／`6f7262b0` 全尸（e0300.md 增补八 A 节）。答清：16×f32 行向量约定、平移在
  下标 12／13／14、`FUN_6f1ab770`＝B 先 A 后、轴角阵第三参＝跳过归一（调用站传 1）、逐顶点含平移、
  法线只旋转；`FUN_6f729040`＝冗余恒等置位；`FUN_6f726380`＝矩形层号 min（cap 钳）。
- ②12 体 asm：`6f73e130／6f742080／6f73f610／6f714650／6f714520／6f712950／6f712360／6f726570／
  6f725990／6f725bc0／6f748380／6f733040` 全尸＋放置·变换·吸附·绘制链（B 节步 1–5）。
- ③三个零散值全闭（C 节）：`FUN_6f703b80` 调用站 EDX 不参与；`DAT_6fbede6c` 写方＝初始化 thunk
  `0x6f017bb0`；`TerrainModel+0x78`＝ShadowTexture 记录指针（写站三处；负结论两通道=带内扫描＋
  全 .text 普查 661 站）。
- ④定稿契约：e0300.md 增补八 E 节（八步＋「仍缺」八项单列）。
- 意外发现：「水面带」实为块阴影贴图投影 pass；项目沿用的「cliff 条目／斜坡条目」称谓与
  CliffTypes.slk 列名相反（两路拼名各读行 `+0x22c`／`+0x128`；语料对合）——均列勘正候选。

## 未决项

定稿在 e0300.md 增补八 F 节（取证侧）与 E 节「仍缺」（写码侧，单列八项）。要点：

1. **待桥项**（桥冷未投 job）：五原语、`FUN_6f1ad5f0`、12 体与 ShadowTexture 链新体的 Ghidra 伪码／
   asm／xrefs 复采——现有零桥 capstone 单通道＋（有伪码者）直调序列互证；桥热后批量补投并与增补八对账。
2. **下一取证班向量**：裙边体 `FUN_6f736d50` 逐指令判读；阴影贴图子系统（ShadowTexture 创建
   `FUN_6f0e37e0`、渲目标开启 `FUN_6f7424c0／6f7424e0／6f73ede0`、脏矩形重渲 `FUN_6f742500`、回退
   绘制 `FUN_6f737400`）；重放置后处理 `FUN_6f73f580／6f7424b0／6f740df0／6f741b90`。
3. **归归属窗裁定的勘正候选 8 条**（e0300.md 增补八 D 节）：「水面带」＝块阴影贴图投影 pass；
   `FUN_6f714520` ε 括注 2^-23→2^-22；纯色回退实参；`FUN_6f729040` 冗余恒等；`FUN_6f705090`
   实参记法；`DAT_6fbede6c` 写方；**称谓与 CliffTypes 列名相反**（连带 `terrain_model_load.rs` 的
   `cliff_model_name`／`ramp_model_name` 函数名）；方位表第二串澄清。
4. `FUN_6f732f20` 与方位表第二串的消费语义（未判读）。

## 实现范围

纯取证零码（零 `crates/` 触碰、零 War3.exe 启动、零 REA job）。落盘件：

- `docs/evidence/e0300.md`：文末认领块＋**增补八**（A 矩阵原语／B 放置·变换·吸附·绘制链／C 三个
  零散值／D 勘正候选 8 条／E 落码契约（定稿）／F 未决项／G 验证）；纯 CRLF 逐行保留（+420 行）。
- `docs/EVIDENCE.md`：E-0300 行开发列、增补列各加一段 token。
- `docs/TRACKS.md`：TR-RENDER 可写刀／待取证②／前沿②三行改述＋台账索引世界渲染行。
- `.zcode/plans/worldrender-parity-ledger.md`：w44 第⑤轮。
- `evidence/parsers/e0300-w44e-{zero,f32model,symexec,probe-facts,probe-model,matrix-probe}.py`；
  `evidence/summaries/e0300-w44e-matrix-probe.txt`（6086 行，输出 sha256 `84b8cdb4…`）、
  `e0300-w44e-sweep78.txt`（13 行，输出 sha256 `61293694…`）。

## 验证结果

- 探针：`python -I -X utf8 evidence/parsers/e0300-w44e-matrix-probe.py --check` ⇒ `DOUBLE-RUN(main):
  ALL-MATCH`；`--mode sweep78 --check` ⇒ `DOUBLE-RUN(sweep78): ALL-MATCH`；自检 15 项全过（H 节
  Ghidra 汇编 16 份零差异、H2 节在档体文本 59 份直调序列无「异」、I-P 接线钉 327 条、I-Q 整数下标
  9 式 7292 组、I-R 语料对合 32/32＋94、I-N 位级对拍 474 项、三 cell 写站与位型锚）。
- **聚焦口径（零行为代码，全量未跑）**：因改 `docs/EVIDENCE.md` 索引行跑
  `cargo test --workspace --test evidence_index_format` ⇒ `test result: ok. 5 passed; 0 failed;
  0 ignored`，EXIT=0（日志 `.local/w44e/fmt-test.txt`）。
- 共享桥冷：未预热、未投 job（需用户决定谁预热）。`git fetch`：开工时两次 TLS 断连、收班直连
  （`git -c http.proxy=`）两次 `Could not connect to server`；收班末次按配置代理 `git fetch` rc=0——
  `origin/main`=`c9265676`=本地 HEAD，无需重放。
- **收班**：`window_stage sentinel --fix`=clean → `window_stage.py commit -F … `（13 件，仅本窗文件）=
  `c19bdc26`（+9324/−5）→ `git push origin main` rc=0（`c9265676..c19bdc26`）；他窗在途
  （`docs/evidence/e0250.md`、`battle-motion-ev2`、`parallel-development-prompts`、`probe_e0250g_agile.py`、
  `e0250g-agile-*.txt`）未触碰、未卷入提交。
