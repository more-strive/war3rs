# 任务记录：B1 取证窗——对局主线「单位按命令持续移动」静态证据补齐（2026-11-26）

本窗=纯取证窗（对局线运动域）。零 `crates/` 触碰、零 War3.exe 启动、零 attach、零写码、零 REA job。
产出=E-0250 增补四节＋「落码契约」节（不占新号——运动域面，先补既有 E-ID 的增补节）。

## 开工核对（2026-11-26）

- 公共纪律：开工前完整读项目记忆 `war3rs-window-common-prompt` 并照做。
- `git fetch` 后 HEAD=`89722cbd`=`origin/main`（任务书未引用提交号；任务书引用的
  E-0250/E-0284/e0257 与文件在当前 main 可见）。开工 `git status --porcelain` 只有
  `?? .zcode/plans/parallel-development-prompts-20261126b.md`（派工文件，非本窗，不碰）。
- 目标二进制（`testdata/WarcraftIIIFrozenThrone/`，sha256sum 实测）：
  - War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（吻合）
  - Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（吻合）
  - 辅助静态输入 `msvcr120.dll` `129f4d54cb4de378e96b32d8cde3a36f053b0e3c443f3b11760206201d614252`
    （只读其导出 `_initterm` 体，用于闭合「初始化器在启动时被调用」）
- 必读已读：AGENTS.md / docs/PROJECT.md / docs/EVIDENCE.md（登记格式+E-0250 行）/
  docs/TRACKS.md（TR-BATTLE 节）/ docs/COLLABORATION.md；任务指向档 e0250.md 全文、
  e0284.md 全文、ev-movexec-consume-e0250-20261117.md、ev-motionchain-e0250-20261118.md、
  runtime-probe-batch-request-20261125.md 批次 B；`motion_exec.rs`/`motion_chain.rs`
  模块头「未闭边界」；对局台账 R5/R20/R32/R33 节。
- **REA 共享桥开工判活=冷**（`node D:/tools/rea-snapshots/rea-job.mjs --status`：驱动未运行、
  Ghidra 桥冷；队列项=各窗的 status 探针文件，无真任务）。已当场报给用户；按纪律不自行预热、
  不另开冷桥、不动队列。**全程（含收尾前复判）桥始终为冷，本窗零 REA job**——全部证据出自
  零桥 capstone 盘面字节直读（asm 为权威，不受影响）。
- 任务书与现状的出入（以证据档/源码为准）：
  - 任务书写 EVIDENCE 行「G1..G12 沿留」需改成与 E-0284 增补二一致——核对属实，已改。
  - 任务书写六个 BSS cell——模块头列四 cell+泵步长+地图域余量；E-0250 事实T 另列
    `DAT_6fbb8240`（*p4）为同批留界，本窗一并扫描（旁证面，结果同样闭合）。
  - 任务书写「0xd019c 实参供给层缺口」里的派发函数 FUN_6f037190——核对发现 comp 条目所在
    队列的派发其实是 FUN_6f037140（037190 服务另一族队列）；见 e0250.md 增补四勘正候选 4。
  - 公共纪律记忆写「台账是纯 CRLF」——实测 `.zcode/plans/battle-parity-ledger.md`
    工作区与 HEAD blob 均纯 LF（CR 字节数 0）；本窗按该文件实际行尾（LF）写。
  - 档内节号：e0250.md 既有节为「增补（命令执行域）→增补三（tailchain）」，索引行把 d 班记作
    「执行链增补二」——档内无「增补二」标题；本窗节按档内末号顺延为「增补四」，已在节首注记。

## 查库先行（命中引用不重证）

- 六个 cell 地址 grep `docs/evidence/`（`6fbb81d4` 16 档、`6fbb81d8` 6 档、`6fbb82d4` 2 档、其余各 1 档）
  与 `evidence/summaries/`、`evidence/parsers/_dump/`：全部是**读点/取址点/「BSS 零镜像」警示**级的地址引用；
  唯一一条值级记录是 E-0269 增补段补记四「DAT_6fbb81d8 运行期 1.0f」，其依据是 atan 八点数值复算
  （档内自标 analyst-inference），不是写站直证。写站、初始化器、启动链：零在库。
- 派发目标与未闭边界各函数：FUN_6f037190/6f6b2480/6f6b6700/6f773bf0/6f036fb0/6f1095f0 等有 asm 或伪码 dump；
  体级空洞=6f052db0、6f10c690、6f11f460、6f11f480、6f10ce30、6f11e060、6f1203a0、6f036530、6f0321e0、
  6f032700、6f11df40（本窗全部转录）。相邻在库复用：FUN_6f052f30（E-0269 asm）、常量 DAT_6fb59468
  （E-0253 read_bytes）、π 常数带（E-0269）、vtable 写站法（RTTI 直读惯例）。
- 类身份：E-0250 沿留⑰「延迟对象类名」、E-0284 G10 的 CUnit vt 槽——本窗用 RTTI 直读补齐。

## 目标与结果对照

1. **六个 cell 的写站**——闭合。每个 cell 恰一处写站=静态初始化器 thunk（.text 开头），同被指针表
   [0x6f94eb54,0x6f950a94) 收录，由 MSVCR120!_initterm 在 DLL_PROCESS_ATTACH 时逐项调用
   （PE 入口→0x6f77192d→0x6f771713→`push 表尾; push 表首; call 0x6f77267c`→IAT=_initterm）。
   真值（位型由脚本内软浮点位级模型算出）：零元 0x00000000；步进门 2 乘子 **0x3C23D70B**
   （软除(1,100)，比 IEEE 0.01f 高 1 ulp）；尾乘窗 **0xC0800000（−4.0）**；夹取减数 0x3F800000；
   泵步长 **0x43958000（299.0）**；地图域余量 **0x42000000（32.0）**；旁证 *p4 **0x42700000（60.0）**。
   无其他写方：直接写站点 0；取址落 ECX 的站逐站有归宿，被调体数据流只有七个 thunk 的被调体命中。
2. **派发目标体**——闭合到体级。运动组件 comp=`NIpse::CBhPoProjectile`（RTTI）；**vt+0x48=FUN_6f120440**
   （22 条全录）。队列模板族四实例归一化比对零差异；comp 队列=类型 #1（mgr+0xbc／mgr+0x110）。
   **两线索不是同一个对象**：延迟对象=`.?AVCMissileBounce@@`（FUN_6f6b2480 是其 +0xBC 槽），经
   FUN_6f773bf0→FUN_6f773b90 以 `comp=*(*(X+0xa8))` 取到 comp。供给层主臂未档体五个已转录（中性命名）。
3. **未闭边界**——八项处置见 e0250.md 增补四事实Y：角度（门比 |v| 非 v²、门值 1e-5、acos 核＋2π 折叠）、
   FLT_MAX 三连（三处确定性写）、ce30（加速度增量原语全式）、预步 callee、重插臂、堆弹核＋sift-up、
   walker 同一性（升格直证）、prov+0x70/+0x74 写方（仿射写尾自时钟头拷贝）。

## 证据 ID

- E-0250（主档；本窗=增补四：事实U..Y＋勘正候选九条＋落码契约 C1..C10＋沿留）
- E-0284（运动链 G 清单；增补二终态=十二项全处置；本窗把索引开发列回写到此现状）
- 关联在库：E-0231（时钟泵/四步族）、E-0261（N8 零镜像清单）、E-0269（FUN_6f052f30；补记四 1.0f 数值反推）、
  E-0253（DAT_6fb59468）、E-0211/E-0267（'e~jp' 事件键）。

## 资源/REA 依赖

- 盘面 `testdata/WarcraftIIIFrozenThrone/Game.dll`（零桥 capstone 直读；不启动、不 attach）。
- 盘面 `msvcr120.dll`（`_initterm` 体）。
- REA 共享桥：**全程冷**；零 job。待桥项（非阻塞）=新转录各体的 Ghidra 伪码与 xrefs。

## 材料（入库；哈希=HEAD blob 值；双跑同哈希）

- `evidence/parsers/probe_e0250e_cells.py`（sha256 `6fd29bd95a2dcfcef791e6e5ff1718f47b15b8716bb8b8f6910c8fb8a59f86b9`）
  → `evidence/summaries/e0250e-cells-scan.txt`（`7230a43870bcc83c8161e3d4d286cd48c907317409a1db1a8db4a8b8c5de6945`，2028 行）
- `evidence/parsers/probe_e0250e_bodies.py`（`285c51649c0292fef0e1a03dc3b0cc265e13ab5c2e91510156bdad75092f461e`）
  → `evidence/summaries/e0250e-bodies-asm.txt`（`d6e55ed3ae33ddfb389914361335f54060b4dfd399a0be5c27f394d5160812ea`，6674 行）
- 判读摘要 `evidence/summaries/e0250e-cells-dispatch.txt`（自足；含 bodies 产物生成命令全文）。
- 登记面：docs/evidence/e0250.md 增补四；docs/EVIDENCE.md E-0250 行（开发列改现状＋增补列引用 token）；
  对局台账 R34；docs/TRACKS.md 四处（总表 TR-BATTLE 行、台账末节索引行、待核清单 (e)、TR-BATTLE 待取证②与前沿行）。

## 未决项（沿留，不猜）

- acos 核 FUN_6f052db0 的数值转录（asm＋两表在档，未做落码级验证）。
- 类型 #1 队列的重插臂 0x6f0364c0／时同步 0x6f034fd0／堆弹核 0x6f0320d0 逐句（#2 对应体已录）。
- `e~jp` 后续请求条目到期时的消费站：vt+0x48 第二支把 `[entry+0x1c]` 当对象指针，而该条目的 +0x1c 是
  fourCC 值——二者如何对合未证。
- CMissileBounce 在单位移动订单中的角色、`X`（FUN_6f037350 解析对象）的类与 `X+0xa8` 写方、
  FUN_6f661060 跳表各臂、0x6f6b7703/0x6f6bbb83 的函数归属。
- 零元／1.0 两个 cell 的「按址传参」站：被调是否写穿未逐体追（软浮点族按 ABI 只经 ECX 写）。
- `[comp+0x14]`／`[prov+0x14]` bit31 的写方（E-0284 G11 已记无独立置位站）；本窗只给出「实时域选择位」判读候选。

## 实现范围

纯取证：零行为代码。本窗提交清单=docs/evidence/e0250.md、docs/EVIDENCE.md（仅 E-0250 行）、
docs/TRACKS.md（仅四处）、.zcode/plans/battle-parity-ledger.md（R34 节）、本任务记录、
evidence/parsers/probe_e0250e_{cells,bodies}.py、evidence/summaries/e0250e-{cells-scan,bodies-asm,cells-dispatch}.txt。

## 验证结果（2026-11-26 实跑；聚焦口径，全量未跑——零行为代码）

- `cargo test --workspace --test evidence_index_format`（工具链 D:\c-migrated，共享工作区态）：**exit 0，
  5 passed / 0 failed / 0 ignored**（26.46s 编译＋0.01s 运行，仅 Compiling war3 一行，无整库重编）。
  日志 `.local/b1-motion-ev-20261126/evidence_index_format.log`。日志中的 unused 警告来自菜单窗在途代码
  （menuflow/window.rs、render/anima*.rs 等），非本窗。
  口径说明：该套件跑在共享工作区态（含菜单窗在途的 E-0302 行改动）；本窗提交的 EVIDENCE blob=HEAD＋仅
  E-0250 行，套件检查为逐行列限＋表结构，二者可加，结论对本窗 blob 成立（blob 相对 HEAD 只变 1 行，已 diff 核对）。
- 零桥脚本自检：cells 产物末尾自检 a–d 全过（退出码 0）；两份产物双跑同哈希、零「无法解码」。
- `./war3rs.ps1 test`/`build` 全量：未跑（零行为代码、任务书明示零行为代码不跑全量）。

## 共享面处理

- 开工后 HEAD 前移到 `a518cb72`（他窗三笔）；其中 `acc9f60f` 是「B2 开窗核对——前置 B1 未收口，零码停工」
  ——下游写码窗在等本窗产出。
- 菜单窗在途改动压在 `docs/EVIDENCE.md`（E-0302 行）、`docs/TRACKS.md`（5 行）等文件上。本窗对这两份
  共享文档的提交内容=自 `git show HEAD:path` 出发只加本窗增量的 blob（`.local/b1-motion-ev-20261126/apply_incr.py`：
  七处替换各断言原文在 HEAD 恰一次；`--base` 参数提交），已 diff 核对：TRACKS blob 相对 HEAD 只变 5 行、
  EVIDENCE blob 只变 1 行；工作区文件里他窗在途行原样保留。
- e0250.md、台账无他窗在途改动，直接提交工作区文件（已核对 diff 只含本窗增量）。全部文件 LF。

## 实录（工具坑，供后窗）

- 扫描器初版把「.text 相对偏移」和「文件偏移」混用（.text raw 不在文件头），锚点高 0x400、读字节低 0x400，
  两错抵消后标签看着对，实际每次扫描从失步处起步再自同步；操作数校验挡住了大部分错，但确有误分类
  （旧版把零元 cell 误报 1 处直接写）。**教训=命中点、锚点、扫描状态一律存文件偏移。**
- 字节级「CC 填充后的首字节」锚点有假锚点：`call rel32` 负偏移、`mov [ebp-0x34],eax`（`89 45 CC`）里的
  CC 字节都会造出落在指令中段的「入口」。对策=多锚点投票＋最远锚点仲裁＋序言回溯独立通道＋三通道入口下界取最靠后者。
- 函数末不能用字节锚点定（同上），也不能只看 INT3 填充（函数可紧跟前一函数的 ret/jmp 无填充）；用边界规则
  （ret/无条件 jmp 之后、其前无函数内直接转移目标越过它），并以 E8 调用目标集合区分尾调用与内部前跳。
- vtable 段后常紧跟类名字串，其字节会落进 .text 地址范围，单看「值在 .text 内」会把它当末尾一槽
  （`0x6f506842`="BhPo"）；且它不是奇地址，「奇地址=数据」判据抓不到。对策=并段不切、对可疑槽加标注。
- Bash 工具 stdout 按 cp936 解码：中文输出须经 `iconv -c -f UTF-8 -t GBK`；`grep -c $'\r$'` 在 MSYS 下
  模式里的 CR 被吃成 `$`（全匹配），数行尾用 `tr -cd '\r' | wc -c`。
- Python 文本模式重定向在 Windows 下会把 `\n` 写成 `\r\n`：确定性产物要 `sys.stdout.reconfigure(..., newline="\n")`。
- **含转义的内容不要用 `sed -i` 改**：`\\n` 被替成真实换行，字符串被截断，脚本语法错；且随后的命令链把
  摘要文件覆盖成了语法错误信息（已重生成）。改含转义/中文的文件一律用 Write/Edit。
- Edit 工具在文件被外部工具（sed）改过后会拒绝写入，需先重读。

## 进度

- [x] 开工核对（fetch/HEAD/哈希/必读/桥判活）
- [x] 查库（cell 地址/派发目标/未闭边界函数）
- [x] ① 零桥扫描器＋七 cell 写站与真值＋启动链
- [x] ② 派发目标体／类身份／队列模板族／两线索同一性／供给层未档体
- [x] ③ 未闭边界八项
- [x] 登记五件＋evidence 入库（双跑同哈希）
- [x] evidence_index_format 套件 5/5
- [x] 提交（本记录随同一提交入库；提交号与 push 结果见收尾报告 `git log`）
