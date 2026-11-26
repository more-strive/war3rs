# 任务记录：T1 取证窗——对局线运动域收尾＋给整合窗补证据（2026-11-26 开工，2026-11-27 收班）

本窗=纯取证窗（对局线运动域）。零 `crates/` 触碰、零 War3.exe 启动、零 attach、零写码、零 REA job（桥全程冷）。
产出=E-0250 增补五节（事实 Z／AA／AB／AC／AD／AE）＋「落码契约」节（C11..C17）；不占新号。
任务书=`parallel-development-prompts-20261126b.md`「T1」（本文件名按任务书=`battle-motion-ev2-<开工日期>.md`）。

## 开工核对

- 公共纪律：开工前完整读项目记忆 `war3rs-window-common-prompt`（文件存在）并照做；二级索引 INDEX-battle.md 已读。
- `git fetch`：开工时 **TLS 连接错误**（代理 127.0.0.1:7897 对 GitHub `unexpected eof while reading`）；改
  `git -c http.proxy= -c https.proxy= fetch` 直连成功。开工基 `ad0a5eae`（R35）；取证期间 HEAD 前移三次
  ——`586723d9`（整合窗 R36）→`c9265676`（菜单台账 R56）→`75231b47`（世界渲染 w44⑥，收班基，提交前再重取）；
  其中一次直连 fetch 失败（443 连不上）、稍后默认代理路由成功。两次路由交替可用，不改配置。
- `git status --porcelain`（开工）：仅派工文件 `parallel-development-prompts-20261126b.md`（非本窗，不碰）。
- 目标二进制（`testdata/WarcraftIIIFrozenThrone/`，sha256sum 实测，收班未变）：
  - War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（吻合）
  - Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（吻合）
- 必读已读：AGENTS.md／docs/PROJECT.md／docs/EVIDENCE.md（登记格式＋E-0250 行）／docs/TRACKS.md（TR-BATTLE 节）／
  docs/COLLABORATION.md／evidence/README.md；任务指向档 e0250.md 全文、e0284.md 全文、
  `evidence/summaries/e0250e-cells-dispatch.txt`、`evidence/parsers/probe_e0250e_cells.py`／`probe_e0250e_bodies.py`、
  `.zcode/plans/battle-motion-static-evidence-20261126.md`（含「实录」）、`.zcode/plans/battle-motion-consume-20261126.md`
  §4／§5；对局台账 R34／R35／R36 节。
- **REA 共享桥开工判活=冷**（`node D:/tools/rea-snapshots/rea-job.mjs --status`：驱动未运行、Ghidra 桥冷、队列 8 项
  =探针文件）。已当场报用户；按纪律不自行预热、不另开冷桥、不动队列。本窗走零桥 capstone 通道；Ghidra 伪码与
  xrefs 列待桥项（非阻塞）。全程未再触碰桥。
- 行尾实测：e0250.md／EVIDENCE.md／TRACKS.md／对局台账工作区与 HEAD 均纯 LF；本窗新增三件均 LF。
- 多窗同目录：整合窗（J）与本窗共用主目录工作树；e0250.md 与对局台账提交前重取 HEAD、只在文末追加。

## 查库先行（命中引用不重证）

- E-0250 主班／增补（命令执行域）／增补三／增补四／消费注记四／消费注记五全文读；`_dump/e0250-c3/asm_6f054290.txt`
  （软开方体）直读并与本窗 capstone 重反汇编逐条对合（63 条一致）。命中引用：事实Q 的 0xd019c 到期链各体地址、
  事实V 的 comp 类身份与 TD、事实W 的条目布局与 vt+0x48 体、事实X 的 CMissileBounce 归属、消费注记四的 ce30 全式。
- E-0284（运动链 G 清单；G1 clamp 五连装配）、E-0298（wpm 装载真身即本窗的地图装载流程 `FUN_6f76e960` 一族；
  wpm 网格 768×384）、E-0268（Booty Bay 地形原点 (−12544,−6400)）、E-0249（地图宽高锚 193×97、首角 158/206）、
  E-0231（宿主单例 `DAT_6fbb82bc`）、E-0257 增补六（CUnit 初始化器 `FUN_6f66c930`）、E-0229／E-0241（umvs／doo）。
- 零空洞投 job：本窗任务书明示零 job；全部结论出自盘面字节直读。

## 目标与结果对照

| 目标 | 结果 | 账目 |
|---|---|---|
| ① 地图域下界 `[Agile+0x6c/0x70]` 的对象、写方、取值来源、与世界坐标／provider 域换算 | **闭**。对象＝`UAGILE_DATA`（指针槽 `DAT_6fbb82bc`）；写方恰两处（地图装载 `FUN_6f02f680`、读档 `FUN_6f02fcf0`，两路独立通道）；`x_min=T(Xfirst)=128·(Xfirst−256)`（角坐标＝地形点表首记录 dword0 的 9 位段）；provider＝世界÷32；Booty Bay (−12544,−6400)…(12032,5888) | e0250.md 事实Z／事实AA；C11／C12 |
| ② 装配期挂接的引擎侧读点＋「挂接输入→引擎读点」对照表 | **闭**。位置＝放置体 `[unit vt+0xd8]`（钳制→邻位搜索→碰撞调整→写 provider→终值写回描述块）；速度＝类型表项→`[unit+0xe4]`，当前移速走 `[unit+0x1ec]` 子对象；订单「掩码对」＝句柄对（构造 −1/−1）；死亡门位 bit8 构造 0 且创建／初始化 13 条写不触。对照表：位置／速度／死亡旗 bit8 初值／下界＝同源，掩码＝工程承载 | e0250.md 事实AB；C13 |
| ② 运动组件 CBhPoProjectile 在单位创建时的初始化 | **闭（负结论）**。CBhPoProjectile 只经 `ProjectilePosition`（驱动体 +0x78，provider＝CPoPosBh）的 vt+0x0c 惰建；CUnit 内嵌 `SmartPosition`（+0x164，provider＝CPoPosCl），初始化时放进 provider +0xa8 的是 `CLrPath` | e0250.md 事实AC |
| ③ 沿留：缩放支 | **闭**。`FUN_6f10c3c0`＝`k=cap·rcp(软开方(vx²+vy²))`；软开方 `FUN_6f054290`＋整数开方 `FUN_6f054340` 位级模型（对 IEEE 最大相对误差 2.04e-05） | 事实AE.1；C15 |
| ③ 'e~jp' 到期消费 | **主体闭**。第二支不把 `[entry+0x1c]` 当对象指针：清 `comp+0x20` 槽＋以事件码通知；监听者 vt+0x18 目标体未转录 | 事实AE.2；C16；勘正候选 18 |
| ③ 复位站 this | **闭**。四调用站 this 均＝provider（勘正候选 14 成立） | 事实AE.3；C17 |
| ③ 类型 #1 时同步／堆弹核逐句 | **闭（同构）**。五对体归一化零差异，逐句以在库 #2 体为准 | 事实AE.4 |
| ③ prov+0x88 构造初值／provider 域单位 | **闭**。FLT_MAX；÷32 | 事实AE.7／事实AA |
| ③ CMissileBounce 角色、X 的类、X+0xa8 写方 | **闭**。角色＝命中后再施加的调用方；X＝CPoPosBh／CPoPosCl 两种；+0xa8 三写方 | 事实AC／事实AD |
| ③ FUN_6f661060 跳表、FUN_6f6afb60 主路 callee | **闭（转录）**。32 臂；callee 十体 | 事实AE.5／.6 |
| 适用范围（取证中发现的额外结论） | 步进核与施加链＝**弹道／驱动体**的运动步进，单位行走的静态路径不经过它（三路通道）；单位行走＝路径带 CLrPath 族，**未取证** | 事实AD；勘正候选 15；C14 |

## 证据 ID

- E-0250（主档；本窗=增补五：事实 Z／AA／AB／AC／AD／AE＋勘正候选 15..19＋落码契约 C11..C17）。
- E-0284、E-0298、E-0268、E-0249、E-0231、E-0257、E-0229、E-0241：查库命中引用（不重证）。

## 资源/REA 依赖

- 盘面 `testdata/WarcraftIIIFrozenThrone/Game.dll`（零桥 capstone 5.0.7 直读；不启动、不 attach）。
- REA 共享桥：开工冷；全程零 job。待桥项（非阻塞）=本窗新转录各体的 Ghidra 伪码与 xrefs。
- 材料（三件，均 LF，入 `evidence/`）：
  - `evidence/parsers/probe_e0250g_agile.py`（sha256 `943e5bf9044b6e34b2b6482824237b7711045c88de08f34a4ffd84d13e84e5f2`）
  - `evidence/summaries/e0250g-agile-asm.txt`（sha256 `d5402eb2e6cff6ba67a9ee9fba30dc0010b5e1c598419bd1962c79c8b3706a5f`；10735 行）
  - `evidence/summaries/e0250g-agile-judgement.txt`（sha256 `4c11eef57ccfd64ef1dc20f3f7c2a5671052308d317033245c4de319cc8ba3d8`）
- 位型值全部由探针内位级模型算出：软浮点乘／除／倒数沿 `probe_e0250e_cells.py`；本窗新增软开方、整数开方、
  世界↔provider 两个位型的模型（自检 o／p／q／r）。

## 未决项（=e0250.md 增补五「沿留」）

- 路径带 [0x6f112000,0x6f11a000)（CLrPath 族）每帧步进体未转录——单位行走的步进公式、与投射步进核是否同构
  （下一取证面；入口候选 `FUN_6f118500`／`6f1163a0`／`6f1164b0`／`6f1186c0`／`6f118740`）。
- 'umvs'→类型表项→描述块 +0x154 的列映射（数据驱动）；`+0x1dc/+0x1e0` 句柄对运行期赋值站；e0257「能力链非空」
  读法与本档读法是否同指（未裁定）；`[Agile+0x7c]`／`[Agile+0x80]` 语义；'e~jp' 监听者 vt+0x18 目标体；
  `ProjectilePosition::vt+0x0c` 经 vtable 分发的调用者全表；provider 行为数组头登记站；单位包装器绑 provider 站；
  邻位搜索与碰撞调整逐句；`+0x5c` bit8 四置位站对象类型（死亡域 E-0264）。
- 运行期值一概未读（他机待测）：Agile 矩形当前值、provider 初始锚、`[unit+0x1ec]` 子对象速度、
  `[0x6fbe4238]+0x3e0` 门。

## 实现范围

纯取证：零行为代码、零 `crates/` 触碰。文件面=`docs/evidence/e0250.md`（文末追加增补五＋上方认领块 2 行）、
`docs/EVIDENCE.md`（E-0250 行增补列加一段 token）、`.zcode/plans/battle-parity-ledger.md`（文末追加 R37）、
`docs/TRACKS.md`（总表 TR-BATTLE 行、台账末节索引对局行、TR-BATTLE 待取证②与前沿行及前沿行标题轮次）、
`evidence/` 三件、本任务记录。

## 实录（本窗自我撤回，均未写进登记面）

- 早期读法三处撤回：「运动链读速度走 vt+0x118」（实为高程偏移读出）、「单位行走链与投射链完全不相交」（过强，
  改为共用设目标体与包装器带三体、但路径带不进施加核）、「创建核心把创建旗整体写入 +0x5c」（实为两位 OR）。
- `FUN_6f03ec80` 先读成「把单位包装器绑到 provider、只有单位初始化器一个调用站」——asm 显示它对已绑定的
  provider 操作、直接站六处；自检 m 第一次钉值即红（钉了 1 站，实际 6 站），按事实重钉。
- 事实X 的 X 先记成 CPoPosCl（以单位侧 'ucp`' 链以偏概全）——投射包装器的 provider 按创建链是 CPoPosBh。
- 自检 i 第一次报红：把「胶水带」定义成整个 0x6f77 页，路径带有 5 站指向页内的 CRT 辅助体
  （栈 cookie 校验 0x6f771125、向量析构迭代 0x6f771b16）；收窄到 [0x6f773000,0x6f774000) 后结论成立，
  两个 CRT 体全文入产物作对照。另一处红是扫描量下限随手设了 1000（实际 997）。
- 软开方模型三次修错（都在探针内、被自检 o／p 与对 IEEE 标定拦下）：整数开方把 `sub ecx,eax` 多减一次；
  把 `shl ecx,0x1f; sar ecx,0x1f`（最低位符号扩展＝指数奇偶）读成符号位；`cdq` 后 `sub eax,edx` 的符号写反。
- 读库里 `asm_6f054290.txt` 时漏看第 49 行 `or eax,ecx`，一度拟登「库内转储漏条」勘正——探针的库内对照行
  打出「含该行」后复核，撤回该勘正（库内 63 行齐全）。同批撤回：把池分配标签 0x6fb7ecb4／0x6fb7ecd8 记作
  「库内把它们当 TD」（库内无此说法，只是本窗探针早期标题用词）。
- 验收向量第一版把角坐标常量 C（−98304）当成「下界」——改为 Booty Bay 两个下界（T(158)／T(206)）。
- `vt+0x0c` 调用者惯用法第一次扫 0 命中：用了 disp32 形，编译器实为 disp8 形；改后 4 函数。
- 控制台 cp936 坑照旧（中文输出走 `iconv`／Python 重设 stdout）；含 `\0` 的替换走 heredoc 会被吃成 NUL，
  改用 Edit 工具。

## 验证结果

- 聚焦口径（零行为代码不跑全量）：`cargo test --workspace --test evidence_index_format`＝**exit 0，5 passed／
  0 failed／0 ignored**（缓存热，Finished in 0.25s；日志 `.local/battle-motion-ev2-20261126/eif.log`）。
- 探针双跑：两次 sha256 相同（`d5402eb2…6a5f`），10735 行，零 CR，自检 a–s 全过。
- 行尾：四个共享文档与三件证据均 LF；`docs/evidence/e0250.md` 相对 HEAD 仅插入（认领块 2 行＋增补五 110 行
  ＝+112，638→750 行，零删行，HEAD 全部行按序保留）；对局台账仅文末追加（+45）；TRACKS 4 行、EVIDENCE 1 行。
- 提交与推送结果见下「收班」。

## 收班

- 提交基=`75231b47`（提交前重取，origin/main 同；两次 fetch 路由均通）；sentinel=clean（index==HEAD tree）；
  提交走 `window_stage.py commit`，共享四文档均为「HEAD＋仅本窗增量」：e0250.md +112 行（认领块 2＋增补五 110，
  零删行）、对局台账 +45 行、TRACKS 4 行、EVIDENCE 1 行；新件=探针＋两份摘要＋本任务记录。
- 提交＝`5d761364`（8 件，13079 插入／5 删除；`git show --stat` 回读相符）。本段其后的一笔仅改本任务记录
  （上行数笔误勘正：初稿误写「+114（认领 2＋增补五 112）」）。
- 下一窗入口：**写码窗**消费增补五落码契约 C11..C17（台账 R37「下一刀」）；写码后的取证面=路径带 CLrPath 族
  每帧步进体（单位行走）。
