# 任务记录：B5 取证窗——对局线运动域「单位行走」引擎步进链（2026-11-30 开工）

本窗=纯取证窗（对局线运动域）。零 `crates/` 触碰、零 War3.exe 启动、零 attach、零写码、零 REA job（共享桥开工判活=冷）。
任务书=`parallel-development-prompts-20261130b.md`「B5」。产出=E-0250 增补六（事实编号接档尾顺延＋「单位行走落码契约」C18 起）；
不占新号。待答四问：Q1 路径带每帧步进体／Q2 再施加节拍对照／Q3 放置链两体／Q4 数据侧余量项。

## 1. 开工核对

- 公共纪律：开工前完整读项目记忆 `war3rs-window-common-prompt`（文件存在）并照做；二级索引 `INDEX-battle.md` 已读；
  任务书指定六条记忆已读（R37／R36／R34／零桥探针教训／unicorn 执行台／手抄公式须机械对拍）。
- `git fetch`：成功。HEAD＝`origin/main`＝`e397284c`（开工基）。任务书引用的提交 `5d761364`（R37）／`7e5f4acd`（R38）
  在当前 main 可见（`merge-base --is-ancestor` 均 yes）。R38 之后对局零提交，任务面与 R38 收班时相同。
- 开工 `git status --porcelain`：仅三份派工文件未跟踪（`parallel-development-prompts-20261128.md`／`…20261130.md`／
  `…20261130b.md`，非本窗，不碰）。`window_stage.py sentinel --fix`＝clean（index==HEAD tree）。
- 目标二进制（`testdata/WarcraftIIIFrozenThrone/``，sha256sum 实测）：War3.exe `487622df…e0f2`、Game.dll `e04d1716…0c3a`，
  均与纪律所载吻合。
- 必读已读：AGENTS.md／docs/PROJECT.md／docs/COLLABORATION.md／docs/EVIDENCE.md（登记格式＋E-0250／0261／0284／0241／0229 行）
  ／docs/TRACKS.md（TR-BATTLE 节、总表行、台账末节索引对局行）；e0250.md 全文（主班、增补、增补三、增补四、消费注记四／五、
  增补五、消费注记六）；e0261.md 全文；e0284.md 全文；e0241.md 全文；`evidence/summaries/e0250g-agile-judgement.txt` 全文；
  R37 产物 `e0250g-agile-asm.txt` 十一节（路径带出向直方图、`FUN_6f118440` 全尸）；任务记录 R37／R38；对局台账 R34–R38。
- **REA 共享桥开工判活=冷**（`node D:/tools/rea-snapshots/rea-job.mjs --status`：驱动未运行、Ghidra 桥冷、队列 15 项
  =冷态探针文件计数）。已当场报用户；按任务书零 job、不自行预热、不另开冷桥。走零桥 capstone 通道＋uc_emu32 执行台；
  Ghidra 伪码与 xrefs 列待桥项。
- 行尾实测（`git ls-files --eol`＋HEAD blob 数 CR）：`docs/EVIDENCE.md`／`docs/TRACKS.md` 工作区 CRLF 检出形、HEAD 纯 LF
  ⇒ 提交走「HEAD blob＋仅本窗增量、LF」直造；`docs/evidence/e0250.md` 与对局台账 `battle-parity-ledger.md` 工作区与 HEAD
  均纯 LF。台账末节=R38 ⇒ 本窗轮号 R39（提交前重取，撞号让号）。
- 工具环境：Python 3.12.10、capstone 5.0.7（全局）、unicorn 2.1.4（`.local/pylib`）；调用 cargo 前把工具链真身目录前置 PATH
  （绕开 rustup 代理自动更新，见公共纪律 2026-11-30 条）。

## 2. 查库先行（命中引用不重证）

- **E-0250 增补五**：事实AD（施加核四直调站站址、`FUN_6f6b2480`＝CMissileBounce +0xbc、`FUN_6f773bf0` 唯一直调站）与
  AE.6（`FUN_6f6afb60`＝CMissile 族 59 张 vtable 的 +0xb4、`FUN_6f6af9f0`＝CArtillery 族 10 张的 +0xb4、`FUN_6f6b57d0` 见
  77 张 vtable）——本窗只补读四站体并分类，调用站计数与在档一致（静态探针 C 段复核）。事实AB＝放置体五步骨架（本窗逐句）。
  事实AE.1 软开方相对误差 2.04e-05——解释了直线行走的朝向抖动。C11/C12/C15 的钳制、换算、软开方原语＝执行台合成输入的依据。
- **E-0284 增补二 G8**：`FUN_6f6b2480` 四支门——直接引用，不重证。
- **E-0261**：事实D（`FUN_6f118440` 下单尾站）成立，本窗细化 this＝簇生成器；「A\* 未见」「+0x74 段数」「入口候选」三处
  登记勘正候选 24／25／26，归 E-0261 窗复核。
- **E-0241**：doo 记录装载链在档；未决①（kind2 宿主静态缺席）决定「doo 是否同链」仍阻塞。
- **E-0229**：'umvs' 列映射数据驱动沿留；本窗未推进。
- **E-0257／E-0259**：对 `FUN_6f76e560` 的两种读法（地形高比对／RNG）与本窗 40 条转录不一致——勘正候选 27。
- **E-0231**：GameTick 载荷毫秒×0.001f、25ms/turn——执行台 dt=0.025s 的依据。

## 3. 目标与结果对照

| 问 | 目标 | 结果 | 可落码／阻塞 |
|---|---|---|---|
| Q1 每帧步进体 | 入口链、vtable 更新槽、步进公式、位置写回链、验收向量 | 入口链与步进体逐句全出；CPrCluster 无更新虚槽（帧更新直调）；位置读链＝实时算；三场景真字节向量＋独立 IEEE 模型数值对拍 | **可落码** C18..C20；**阻塞** 逐位相等（三角表位级）、航点切换帧（台内寻路层退化）、多成员簇 |
| Q2 再施加节拍 | 四直调站触发条件、单位行走有无再施加来路、对 R38 的相容判定 | 四站分类（仅 vt+0xbc 是再施加）；两通道负结论；判定不相容 | **可落码** C21；无阻塞 |
| Q3 放置链 | 邻位搜索与碰撞调整逐句、第⑤步写站、doo 是否同链 | 放置体五步与写回站；CUnit 包装与基类核两支；非单位支驱动＋执行向量；碰撞调整＝格架吸附 | **可落码** C22（钳制后写回）；**阻塞** 单位支核心、足迹数据、地形格读数、doo 同链 |
| Q4 余量 | umvs／Agile+0x7c/0x80／+0x1dc/+0x1e0／'e~jp'／数组头 | `[Agile+0x80]`＝速度上限钳；+0x1dc/+0x1e0 单位带 10 写站登记 | 其余四项未做（如实） |

任务书的「入口候选一句」按查库改述：`FUN_6f118500`/`6f1163a0`/`6f1164b0`/`6f1186c0`/`6f118740` 是下单尾站内层，不是步进体。

## 4. 证据 ID

- E-0250（主档；本窗=增补六：事实 AF..AM、勘正候选 24..28、落码契约 C18..C23）。查库命中引用：E-0261、E-0284、E-0241、E-0229、E-0257、E-0259、E-0231。

## 5. 资源/REA 依赖

- 盘面 `testdata/WarcraftIIIFrozenThrone/Game.dll`（sha256 `e04d1716…0c3a`；零桥 capstone 直读＋unicorn 执行；不启动、不 attach）。
- 入库探针与产物：
  - `evidence/parsers/probe_e0250h_walk.py` → `evidence/summaries/e0250h-walk-asm.txt`（11439 行；A 类与 vtable／B 函数体转录
    159 体／C 调用站／D 调用图闭包／E 字段写站；自检 224/224；输出 sha256 `2d014e1108113062f03e956900c10291791d7f3a8b5b10790976a4782c2cba5e`；
    文件 sha256 `622eaa22f87b19605dc72a9772261018bafd1f6115b38e602ae98f48729eefe5`）。
  - `evidence/parsers/probe_e0250h_walk_emu.py` → `evidence/summaries/e0250h-walk-emu.txt`（110 行；静态 cell 真值／路径上下文退化态／
    邻位驱动向量／角度原语钉值／三场景逐帧位型＋调用计数＋参考模型对拍；自检 61/61；输出 sha256
    `ae483f7ed7d3d20f665d48b49dcdc74de299d6827002cfd1472e819748f1deb1`；文件 sha256
    `788c3045c926ecddf355d41ed7e87b0ba09a6439a4dde2a91a2ee1e68482aece`）。
  - 两探针各双跑，两次输出字节相同。
- REA 共享桥：开工冷；全程零 job（任务书明示）。待桥项（非阻塞）=本窗新转录各体的 Ghidra 伪码与 xrefs。

## 6. 未决项

1. 「航点切换帧」向量与路径层逐句（A/B 取用、方环扫四图样、A\* 优先式与估值式）——需地图装载态：查询对象 B 的路径上下文填充、
   移动类型调度表 `0x6fbc5ff8` 运行期初始化（搜索预算 `[C+0x9c]`、并发额度）、provider 通行分类 `[P+0x90]` 的类型来源、带真实标签的 wpm 格。
2. 软浮点三角三原语（acos 核 `FUN_6f052db0`／cos `FUN_6f054090`／sin `FUN_6f0535a0`）位级模型——逐位相等的前提。
3. 多成员簇：`FUN_6f117d10` 的 T 限速、`FUN_6f117f00` 散布、`FUN_6f116640` 质心、`FUN_6f118ae0`/`FUN_6f119c30` 复位支的逐句与向量。
4. 记录旗 0x200000 支 `FUN_6f11c4e0`、`FUN_6f113380`、`FUN_6f1125b0` 截断、`FUN_6f115650` 搬移的触发条件与向量。
5. 放置链单位支 `FUN_6f11b410`、'pPathingFootprint' 数据、`FUN_6f76e560` 两层格读数语义；doo 同链问题。
6. 问题④未做四项（`[Agile+0x7c]`、'umvs' 列映射、'e~jp' vt+0x18、数组头登记站）。
7. 待桥项＝本窗转录各体的 Ghidra 伪码与 xrefs（非阻塞）。
8. 勘正候选 24..28 归各归属窗复核（E-0261 三则、E-0257/E-0259 一则、本档事实AB 一则）。

## 7. 实现范围

纯取证：零行为代码、零 `crates/` 触碰。文件面：

- `docs/evidence/e0250.md`：文末认领块＋增补六（事实 AF..AM／勘正候选 24..28／落码契约 C18..C23／可落码与阻塞分支表／未决项／验证／适用范围）。
- `docs/EVIDENCE.md`：E-0250 行增补列加一段 token「增补六=B5取证（AF..AM；C18..C23）」（HEAD blob＋增量，LF）。
- `docs/TRACKS.md`：TR-BATTLE 总表行三列、台账末节索引对局行、新增取证条目、待取证②运动线句、前沿行①（HEAD blob＋增量，LF）。
- `.zcode/plans/battle-parity-ledger.md`：文末追加 R39。
- `evidence/parsers/probe_e0250h_walk.py`、`evidence/parsers/probe_e0250h_walk_emu.py`；`evidence/summaries/e0250h-walk-asm.txt`、
  `evidence/summaries/e0250h-walk-emu.txt`。
- 本任务记录。

## 8. 实录

1. **入口链与类**：帧消息体→`FUN_6f030850`→`FUN_6f1071d0`→链 mgr+0x3b8 逐节点 `FUN_6f1188a0`；RTTI 定类（CLrPath／CPrCluster／
   CPrClusterGroup／CPrClusterGen／CPoPosCl／SmartPosition／CUnit／CWidget／CMissileBounce）。CPrCluster vtable 无更新槽。
2. **执行台搭建**：真构造器（管理器／句柄表／格族／provider／簇生成器／CMoveReq）＋真下单链＋逐帧真时钟与帧更新。排除的错配：
   伪造句柄对（真句柄表在复位时重分配真自身句柄对）、`FUN_6f773630` 实参须按值、槽条目须 `FUN_6f119fa0` 激活、格族须真构造、
   时间步长是 0.025 秒（曾误取重同步间隔 300 当步长）。
3. **步进公式**：逐句转录 `FUN_6f116ee0`→`FUN_6f11c320`→`FUN_6f11b060`／`FUN_6f11cfd0`→`FUN_6f117d10`→`FUN_6f11c570`→
   `FUN_6f10bf30`。独立 IEEE 参考模型对拍纠正两处手推：角度差 fold 只折一次且 ±π 不动（黑盒 `FUN_6f11fe70`：实参角色
   edx=&y、栈=&x，输出 fold(x−y)）；速度累加基数是当前速度向量的模（渐升位型 `3ffffffb` 等略低于整数）。
4. **抖动来源**：轴对齐向量的模长经软开方略大于 x（`417da0f7` 对 `417da010`），acos(dx/模长)＝0.00527 rad——直线行走朝向
   ±0.005、世界 y ±0.025 的极限环（角度原语钉值入执行台探针）。
5. **寻路核**：`FUN_6f1135e0`→`FUN_6f0f4860`→`FUN_6f0f7170`／`FUN_6f0f6c20`／`FUN_6f0f7ec0`；格值＝覆盖链下标＋标签。
   台内试验：向格表写「墙」无效、向 A 塞航点被重算覆盖——查明是退化态（移动类型调度表全零 ⇒ 搜索预算 0；路径上下文为裸构造态
   〔+0x1c 格 1×1、+0x64=0、+0x68=FLT_MAX〕），把上下文格改指 768×384 格后出现零页访问，判为非自洽配置、放弃；「航点切换帧」
   登记阻塞。
6. **再施加**：四直调站分类；调用图闭包脚本两次纠错——站址键用文件偏移而非 VA（空结果）、函数起点规则（16 对齐锚点会被指令
   立即数里的 0xcc 字节劈开：`FUN_6f6af9f0+0xc0` 实证；改为「对齐 ∧〔被引用 ∨ 前 ≥2 个 int3〕」后前向闭包由 6352 桶升到 8412 桶，
   再施加族可达数仍为 0）。执行通道三场景 154 帧零调用。
7. **放置链**：放置体／初始化器实参装配／CUnit 包装／基类核两支／非单位支驱动（候选点＝格心：`FUN_6f0543d0` 是截断取整而非随机数，
   此前误读）／碰撞调整（格架吸附）。执行台整链跑到取类型记录 'pPathingFootprint' 处因数据驱动注册表未装载而异常，改以直接调用
   非单位支驱动取得五点向量。
8. **正式探针**：静态探针初版 19 项自检失败（槽计数按旧记录写 15/21，实测 17/24；站址键错）→ 修正后 224/224；执行台探针初版
   7 项失败（停止位型沿用旧记录的帧 102 值、角度钉值误取追踪里的调用前值、模型 wrap 端点）→ 修正后 61/61。两探针双跑同哈希。
9. **登记**：增补六追加 `e0250.md`（字节级追加，LF）；共享文档由 `git show HEAD:` 构造「HEAD＋仅本窗增量」blob 并同步工作区
   （脚本逐锚断言唯一）；台账追加 R39；索引格式专项 5/0。

## 9. 验证结果

- `python -I evidence/parsers/probe_e0250h_walk.py testdata/WarcraftIIIFrozenThrone/Game.dll`：exit 0，自检 224/224；双跑输出同值
  （文内 sha256 `2d014e11…ba5e`）。
- `python -I evidence/parsers/probe_e0250h_walk_emu.py testdata/WarcraftIIIFrozenThrone/Game.dll`：exit 0，自检 61/61；双跑输出同值
  （文内 sha256 `ae483f7e…deb1`）；零页探测命中 0；再施加族/投射步进核/搬移体调用数全 0。
- 参考模型对拍（最大偏差）：直线 104 帧——世界位置 0.05029、速度 0.03550、朝向 0.00598 rad、速度标量 0，速度位型 104/104 逐位相等；
  原地转向 30 帧——0.09998／0.00900／0.00152／0，速度位型 30/30；速度渐升 14 帧——0.01221／0.02907／0.00507／0.000003，速度位型 10/14
  （渐升段位型 `3ffffffb` 等略低于整数，属引擎软开方＋三角表的自身数值特性）。
- `cargo test --workspace --test evidence_index_format`（工具链真身目录前置 PATH；cargo 1.100.0）：**exit 0，5 passed／0 failed／0 ignored**
  （表结构连续无空行且行数与索引头计数一致；行序 id 升序且唯一；标题 56／状态枚举／日期规范；开发增补单段上限；链接格式与详情档在档）。
- 零行为代码，按任务书不跑全量、不跑 build。

## 10. 收班

- **提交**：主体 `c45b49c4`（`window_stage.py commit` 临时 index；9 文件＝`docs/evidence/e0250.md`、`docs/EVIDENCE.md`
  〔HEAD blob＋仅本窗 token，LF〕、`docs/TRACKS.md`〔HEAD blob＋仅本窗七处，LF〕、对局台账 R39、任务记录、两探针、两产物）。
  `git show --stat` 回读＝9 files changed、12629 insertions／5 deletions；四份文档 blob 收班自查 CR 计数前后均 0。
  推送 `e397284c..c45b49c4`，`origin/main`＝本地 HEAD。收班节补记提交＝本节（哈希见 git log）。
- **清理**：`.local/b5-motion-pathev-20261130/`（103 件草稿：转录 dump、`x_*` 探索脚本、执行台试跑输出、blob 与提交消息文件、
  增补六分部草稿）已整目录删除——全部可由入库探针再生；正式件全在 `evidence/`。
- **工作树复核**：`git status --porcelain` 余项＝他窗在途（`docs/evidence/e0233.md`／`e0300.md`／`e0303.md`／`e0304.md`、
  派工档与他窗 plans／parsers／summaries），本窗零残留。
- **项目记忆**：新增 `war3rs-b5-motion-pathev-r39-20261130.md`（指针行加进 `INDEX-battle.md`「运动与寻路」最前，计数 11→12）；
  `war3rs-unicorn-exec-channel.md` 追加第⑩组（真句柄对／独立模型对拍／台内寻路层退化态／转义折叠坑）；
  `war3rs-zero-bridge-probe-lessons.md` 追加第 12 条（调用图闭包的函数起点规则）；`MEMORY.md` 两条钩子与轨道路由计数同步。
- **给用户的结论**（可落码／仍阻塞）：可落码＝C18 单位行走每帧步进（数值对拍通过）、C19 三场景真字节向量、C20 位置读穿单一源、
  C21 单位行走不挂再施加、C22 钳制后写回；仍阻塞＝逐位相等（acos／cos／sin 位级模型）、航点切换帧与路径层逐句（需地图装载态）、
  多成员簇、记录旗 0x200000 支、放置链单位支与足迹数据、doo 同链、问题④四项。
- **下一窗入口**：对局运动线下一刀=写码窗，消费 C18..C21（C22 随同）；开工先读 e0250.md 增补六与
  `evidence/summaries/e0250h-walk-emu.txt`。再取证窗=路径层〔地图装载态：查询对象 B 路径上下文、移动类型调度表初始化、
  `[P+0x90]` 来源、带真实标签的 wpm 格〕＋三角三原语位级＋放置链单位支。待各归属窗复核：E-0261 勘正候选 24／25／26、
  E-0257／E-0259 勘正候选 27。待桥项（非阻塞）＝本窗转录各体的 Ghidra 伪码与 xrefs。
