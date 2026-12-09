# 任务记录：battle FHDRV-W2 沿留清账纯取证窗（对局线帧驱动第六班）

- 开工：2026-12-09。开工 `HEAD=a13bff23`（对局台账末节 R202＝E-0311-W）。
- 台账号位：预认 **R203**（先落保号/后到让号；开工 HEAD=a13bff23 台账末节 R202，班中菜单轮不动对局台账＝号位成立；提交后核父=e629b4fd＋末节序列 R201→R202→R203 核定）。
- 目标二进制核对：`War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`；`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（testdata\WarcraftIIIFrozenThrone\ 下）＝与档头一致。
- REA 桥判活：驱动运行中 pid=23736、Ghidra 桥热、队列 0（本班取证面全部零桥可闭＝在库摘要/raw 复读＋capstone 探针；如无空洞不投 job）。

## 目标

消费注记九（FHDRV-W2，R185，`9f212a0c`）未决①–⑥沿留定谳，交付落码契约给后续纯消费写码窗：

1. **①上游根实例槽 9 派发站**（EV6 §D.1 登记不造面）——定谳其归属与证据面（注册链/驱动链/根实例身份）；
2. **②p1 派生 dtime 帧宿内来源 [+0x23c]**（U-FH-4 邻域显式输入）——定谳真实来源与写方；
3. **③负分数消费者 FUN_6f0a27a0 族**（只落 [+0x13c] 写入事实）——逐件定谳消费语义；
4. **④0.8／0.6 异除数几何理据**——两处异除数（FUN_6f78a1d0 视口换算 ÷0.8/÷0.6；FUN_6f78a2d0 os→UI ×0.8/×0.6）的几何来源定谳；
5. **⑤槽 46/47/48 callee 体**（boundary_rect/inner_rect/flip_bit_c 显式输入）——逐件转录；
6. **⑥析构通道调用场景**（FUN_6f361130/FUN_6f3602f0）——FUN_6f0a2300 门内析构支的触发场景定谳。

## 证据 ID 与依赖

- 本档既有面（命中即引零重复取证）：E-0313 全节——增补（FHDRV-EV2，R171）§A–§I／增补（FHDRV-EV3，R174）§A–§M／增补（FHDRV-EV4，R188）§A–§H／增补（INPUT-FHDRV-EV2，R195）§A–§I／消费注记八（R161）／消费注记九（R185，沿留源）／消费注记十（R186）／消费注记十一（R196）／消费注记十二（R201）；增补（FXENV-EV5，R147）§A–§C（帧宿主门/帧头段/[+0x390]）／增补（FXENV-EV6，R150）§A/§D.1（根派发站登记）。
- 摘要：`evidence/summaries/e0313g-fhdrv-ev2-static.txt`（§5 槽体全体＝⑤主源；§11 根派发站窗）、`e0313h-fhdrv-ev3-static.txt`（§5 剪裁推弹体＝④主源；§9 施加体尾窗＝⑥/③源）、`e0313i-fhdrv-ev4-static.txt`（§5 FUN_6f09be30 头/尾窗全录＝①源）、`e0313j-fhdrv-ev2-static.txt`（§4 镜像域＝④ os→UI 源）、`e0313d-fxenv-ev4-static.txt`（§2 帧头 [+0x23c] 站字节＝②源）、`e0313e-fxenv-ev5-static.txt`（§2 vt 0x6f98dcd0 全表＝① slot6 面）。
- raw：e94a（FUN_6f099210 伪码 181 行＝取值链/交换块/根派发行级锚）、e2219h（FUN_6f30ff00 泵 5637B；0x23c 引用＝0）。
- 跨档：e0170 事实⑤（FUN_6f09a430 总装→FUN_6f1759d0 CILayer 层插入→FUN_6f09be30 帧率刷新回调；glue init 0x6f0280e0 驱动）、e0304 事实㉝、e0244/e0297/e0216、e0335/e0335c。
- 产品落码面（消费边界锚）：`crates/war3/src/world_entry/frame_walk.rs`（模块头 UNPROVEN 边界①–⑥＋`boundary_rect`/`inner_rect`/`flip_bit_c` 显式输入）、`world_entry/drive.rs`、`world_entry/mouse_dispatch.rs`。

## 文件面（本窗专属）

- `docs/evidence/e0313.md`（各消费窗均已收班＝面空闲）：认领块登记＋增补节（FHDRV-W2 沿留清账）。
- `evidence/parsers/probe_e0313k_fhdrv_ev4_static.py`＋`evidence/summaries/e0313k-fhdrv-ev4-static.txt`（双跑同哈希）。
- 共享三文档（EVIDENCE.md／TRACKS.md／battle-parity-ledger.md）：BLOBFILE 自 HEAD 字节构造＋增量；提交后 `git diff HEAD~1 HEAD` 逐行核他窗段落存在性。
- 任务记录本档。零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、不写行为代码。

## 号位与命名史

- 增补节标号：任务书示「FHDRV-EV4」，但 e0313.md 已有「增补（FHDRV-EV4，2026-12-08…）」节＝R188 窗（先落保号）；按撞号让号纪律，本窗增补节标号顺延取 **FHDRV-EV5**（fhdrv 系列第六班：EV2=R171、EV3=R174、EV4=R188、INPUT-FHDRV-EV2=R195）。
- 探针/摘要前缀：任务书指定 `e0313k-fhdrv-ev4-*`（e0313a–j 已被 fxenv-ev2..6／fhdrv-ev2/3/4／input-fhdrv-ev2 占用，k＝顺延位；`e0313k` 前缀保证唯一，避让他窗成立，沿任务书字面）。

## 实现范围

纯取证窗：查库复用＋零桥 capstone 探针（配方先例 probe_e0313f/i；函数边界沿 probe_e0250e_bodies.py 规则）；无空洞不投 REA job。定谳落 e0313.md 增补节＋落码契约节。

## 验证结果

- **零桥探针**：`python -I evidence/parsers/probe_e0313k_fhdrv_ev4_static.py`（sha256 `26aa249834af7e1a419f1d928d365c815a275384949aa86c9cf8a7c886eebd8c`）→**40/40 自检 PASS**；`--write` 双跑同哈希 `131000aa0792beee513bd8fe509483f37dc90cdc5016ea4815bf00a95476beeb`（摘要 80,519 B＝`evidence/summaries/e0313k-fhdrv-ev4-static.txt`，1379 行）。运行日志 `.local/e0313k-run*.txt`。
- **取证纯度**：零 REA job（桥热未用：判活 pid=23736 队列 0）、零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零行为代码。**全量未跑（多窗口令 2026-12-05）——纯取证窗无码面，定向套件不适用；evidence_index_format 对本窗 EVIDENCE.md BLOBFILE 实跑见下。**
- 六件定谳概要：②[+0x23c] 写方链闭合（泵 AsyncIdleTick→handler FUN_6f34d3d0→FUN_6f3617d0 累加存入体）；③FUN_6f0a27a0 族＝FUN_6f190000 渲染变换体且负分数死栈参；④0.8/0.6＝UI↔os/设备固定逐轴互逆常数（.rdata 字面量）；⑤槽 46/47/48 逐件转录＋CScrollFrame 32B 勘误候选；⑥析构通道五通道负结论（任务书门内析构支假设证否；FUN_6f0a2300 185B 全体零析构触点＋E8 callers 恰 16＝共享施加体＋this=wf 勘误落定）；①注册/驱动链全闭合＋become-root 全局语义＋挂接站静态未定位（带界沿留）。

## 未决项

1. FUN_6f36ffb0 溢出臂深体；0x6f094a00/0x6f094be0 下游 FUN_6f0bb1e0/0x6f0c2f90 深体与容器身份。
2. FUN_6f0a83c0 表基身份（0x6f95af54 COL 回溯未命中）与施加体其余 15 caller 逐站定性；消费尾链 FUN_6f0a8930/0x6f0a8da0/0x6f0a8e90。
3. become-root 挂接站（slot6 虚派发静态未定位）与 LAYERNODE↔walk 子链桥接体；HLAYER 层运行体。
4. 设备 vt+0x48 slot18 体；os_pkt 坐标上游定义（归窗口输入窗）。
5. FUN_6f3602f0 析构核 921 B 体级转录；CGameUI/wf 两级析构链运行期触发。
6. ②扫描界：lea 间接派生指针寻址未扫（沿 EV3 §B 界口径）。

## 账目

- `docs/evidence/e0313.md`：认领块登记＋增补节（FHDRV-EV5，让号说明在节头）＋落码契约 C-EV5-1..6。
- 共享三档 BLOBFILE 自**提交时 HEAD=e629b4fd** 字节构造（勘误记录：开工基 a13bff23，班中菜单窗连落 138–143 轮；blobbuild 脚本运行时读 `git show HEAD:`＝构造时点当前 HEAD＝竞速正确形；首笔提交 cbb4fc3fd0fd 核父=e629b4fd、三文档 diff 仅本窗三增量、他窗行全保留——本条与 e0313.md J 节、台账 R203 节的「自 HEAD=a13bff23」初稿误述由随后的勘误提交更正）：EVIDENCE E-0313 行增补 token／TRACKS TR-BATTLE 链头 R203 段／台账 R203 节；提交后 `git diff HEAD~1 HEAD` 三文档逐行核他窗段落存在性（33fcd925 的 EVIDENCE 行与 22bfcd47/e629b4fd 的 TRACKS 菜单行全部在位）。
- 台账号位：预认 R203（开工 HEAD=a13bff23 末节 R202；班中菜单轮不动对局台账＝号位成立；提交后核父=e629b4fd＋末节序列 R201→R202→R203 核定）。
