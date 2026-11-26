# B2 窗任务记录：对局主线·运动执行真值接线（2026-11-26）

- 窗口：B2（第二批派工 `parallel-development-prompts-20261126b.md`「第二轮」；上午批同面为 W7）。纯消费写码，零 REA job、零 War3.exe 启动。
- 开工：2026-11-26 晚（本窗桥判活 18:51），HEAD=`89722cbd`（`git fetch` 后与 origin/main 一致）。
- 目标：消费 E-0250 新增增补节的落码契约——① 六个运行期 cell 接真值／来源；② 到期派发目标 vt+0x48 体转录＋0xd019c 实参供给层；③ `motion_exec.rs` 头注「未闭边界」逐项转录。
- 证据 ID：E-0250（主班＋增补一/二/三）、E-0284（G 清单十二项终态）、E-0231（walker／timer 域）、E-0261（运动验证层）、E-0269（DAT_6fbb81d8 值级推断）。
- 资源/REA 依赖：本窗零 job；前置=B1 取证窗交付的 e0250.md 增补节＋「落码契约」。

## 结论

**开工核对未过：前置 B1 尚未收口，本窗没有可写范围，零码停工。** B1 正在并行窗口取证（18:53 开工，见 §1），其增补节与落码契约还没写出来。本窗未改 `crates/`、未改共享文档（EVIDENCE／TRACKS／台账／e0250.md）、未投 job、未启动 War3.exe；唯一提交是本记录。依据=公共纪律「核对任务书引用的提交、E-ID 与文件在当前 main 可见，不可见就停下报告用户」与「没有可写范围时交付缺口清单」。

## 1. 开工核对

**身份**：War3.exe sha256 `487622df…e0f2`、Game.dll `e04d1716…0c3a`，`sha256sum` 实测两项吻合。

**B1 前置核查**：

1. `docs/evidence/e0250.md` HEAD 版止于「消费注记三」（2026-11-18 移动窗），无 B1 增补节、无「落码契约」。
2. `docs/EVIDENCE.md` E-0250 行开发列仍为「部分（执行链已接线；G1..G12 沿留）」——B1 任务书要求改成与 E-0284 增补二一致，未改。
3. 对局台账末节=R33（攻击域 E-0257 增补六消费刀，4b2165ad），无运动取证节；`docs/TRACKS.md` TR-BATTLE 待取证②仍是「运动执行 tick 接线的 0xd019c 供给层取证缺口」，认领=空。
4. 共享桥（本窗 18:51 `--status`）：驱动未运行、Ghidra 桥冷、队列 3 项。3 项全是 `status-*` 探针文件（18:14、18:50 他窗，18:51 本窗），没有取证 job；`spool/done` 末单是 16:29 的 w44l（世界渲染窗）；`evidence/raw|jobs|summaries` 当日只有 w44 系列与 e0300／e0303 摘要。
5. **B1 在途**：本窗开工时 `git status` 只有派工文件一个未跟踪项；18:56 复查时工作树出现 B1 的两处未提交改动——任务记录 `.zcode/plans/battle-motion-static-evidence-20261126.md`（18:53）与 `docs/evidence/e0250.md` 的「增补四」认领块（18:54，仅认领段，正文未写）。B1 记录自述：桥冷已报用户、不自行预热，先做查库与零桥 capstone 字节直读，job 等用户裁决预热后投。即 B1 刚开工，离收口还差整轮取证。

**时序观察**：派工文件把 B1 列在「第一轮（并行）」、B2 列在「第二轮（各自前置收口后派）」，实际两窗几乎同时开（本窗探针 18:51，B1 记录 18:53）。B1 在途的两处改动本窗不碰；本窗提交只带本记录（临时 index）。

## 2. 现状对照与缺口清单（查库：docs/evidence/ 全文＋evidence/summaries/）

### ① 六个运行期 cell

| cell | 现行承载 | 库内登记 | 值 | 写站 |
|---|---|---|---|---|
| DAT_6fbb81d4 零元 | `MotionCells.zero_cell` | e0250 事实P「零元 cell 定谳」；另见 e0213/e0229/e0231/e0240/e0245/e0247/e0251/e0253/e0254/e0257/e0261/e0263/e0278/e0284/e0292 | 多处按 0.0f 在档（e0245:55 read_bytes 定谳 `00000000`；e0257:90 构造实参） | 未见登记 |
| DAT_6fbc6a48 步进门 2 乘子 | `MotionCells.step_gate` | 仅 e0250（事实M 门 2：`speed²×D6a48 > dist²`，「Δt² 候选」） | 无 | 未见登记 |
| DAT_6fbc6a4c 尾乘窗 | `MotionCells.tail_window` | 仅 e0250（增补三勘正一：`t=D6a4c·*p3`） | 无 | 未见登记 |
| DAT_6fbb81d8 夹取减数 | `MotionCells.cap_subtrahend` | e0213/e0240/e0250/e0257/e0261/e0269 | **值级推断 1.0f**：e0269 增补段补记四「静态镜像 0=预初始化态，运行期=1.0f」（八点 atan 数值复算，analyst-inference 锚）；e0257:70/81 与 e0269 Atan2 已按 1.0f 消费 | 未证：e0240:58「其余写方未证」；e0261 N8 列运行期值未证 |
| DAT_6fbb82d4 泵步长 | `MotionCells.quantum` | e0250（快环 `t>[0x6fbb82d4]`，三 walker 传其地址）；e0231:187/212 | 无 | 未见登记 |
| DAT_6fbb8238 地图域余量 | `MotionChainCells.map_margin`（motion_chain.rs） | 仅 e0250（零镜像留界清单） | 无 | 未见登记 |

- 「未见登记／无」是文件级与上下文行检索的结果，本窗没有穷尽读每一处出现；除上表点名的行外不判读。
- **两档表述不一（归 B1 对账）**：e0231:187/212 把 `DAT_6fbb81d4／DAT_6fbb82d4` 称作「族列表头」，e0250 把前者定为浮点零元、后者定为泵步长。
- `DAT_6fbb81d4` 在 16 份证据档里出现，是全引擎通用的浮点零比较元；写站扫描若只按地址命中会得到大量读站。
- 供给现状：`set_motion_cells`（world_entry.rs:1263）全 `crates/` 零产品调用方，只有 `motion_chain_e0250`、`unit_cmdexec_e0250` 两份测试在调，给的是测试夹具值（step_gate 0.25、tail_window 1.0、quantum 0.05 等），不是真值。game_client 走 `MotionChainCells::default()` 全零；motion_chain.rs:742 有退化守卫（quantum≤零元不切量子），所以不挂死，但模型是在未供给的退化位形上跑。
- 附带观察（不在 B1 任务书六 cell 之内，是否扩面由用户定）：显式供给面比六个 cell 宽——`MotionChainCells` 另有 p4（DAT_6fbb8240，B1 已声明旁证面一并扫）、p5（延迟对象 +0x8c）、map_lo_x／y（[DAT_6fbb82bc+0x6c/0x70]），`MotionDomainFace` 还有 origin、阈链三元（含 DAT_6fbb81d8）、wall_offset_pair 等运行期值。

### ② 到期派发目标 vt+0x48 与 0xd019c 供给层

- 现行：`dispatch_outcome`（motion_exec.rs:457）只建 FUN_6f037190 的门——bit16 置=抑制、bit0 置=派发＋重插（FiredReinsertUnclosed）、其余=派发；`[obj vt+0x48]` 目标体未建模。消费点 motion_chain.rs:771 对 `Fired | FiredReinsertUnclosed` 走同一臂。
- 库内已有：037190 门=e0250 消费注记二（刀2）；FUN_6f6b2480 体级四支=E-0284 增补二 G8（已落码 `deferred_step`）；0xd019c 下游分发站 FUN_6f039010=E-0284 G7（已落码 `tail_dispatch`）；队节点类 `NIpse::CSiRequest<CPrBehavior,J>`=e0250 事实P，另见 e0231/e0267/e0292 与 summaries `e0231-template-lattice`／`e0002-rtti-all-classes`。
- 仍缺（B1 目标②）：运动组件自身的 vtable 与 vt+0x48 体；vtable 表窗 0x6f9ebe70..0x6f9ebf18 的类名（槽 0x6f9ebf08=FUN_6f6b2480，e0250 沿留⑰）；6b2480 主臂行为域 FUN_6f661060／FUN_6f6b3750 与订单记录链（沿留⑳）。两条线索（延迟对象 vtable 表窗／队节点类）是否同一对象，未核。

### ③ `motion_exec.rs` 头注「未闭边界」逐项

| 项 | 头注写法 | 库内现状 |
|---|---|---|
| 角度主臂 FUN_6f052db0 | 体未档 → `AngleValue::Unclosed` | 仅 e0250 提及，体未取——仍开 |
| FLT_MAX 三连 FUN_6f10c690／6f11f460／6f11f480 | 体未档 → `ApplyStep::TrioUnclosed` | e0250 事实R 只有调用形；6f10c690 另见 e0261——体未档，仍开 |
| ce30 增量写第二原语 FUN_6f10ce30 | 体未档 | 仅 e0250——仍开 |
| 预步 callee FUN_6f11e060／6f1203a0 | 「体未档（journal 承载）」 | **已闭且已落码**：E-0284 G4（w25 R12）=`prestep_detach`（motion_exec.rs:1150）＋`ensure_scheduled`（:1174）。头注陈旧，查库即可销案 |
| 重插臂 FUN_6f036530 | 体未档 | e0250 与 summaries `e0231-timerdomain` 有提及，体级本窗未核 |
| 堆弹核 FUN_6f0321e0／sift-up FUN_6f032700 | 体未档（序=(due,serial) 模型级） | 6f0321e0 见 e0231 与 `e0231-timerdomain`；6f032700 仅 e0250 |
| 三 walker 0325c0／032600／0325e0 与 036fb0 同一性 | E-0231 四族同形注记级 | 同注记级，未升级 |
| prov+0x70/+0x74 锚·帧更新写方（⑲） | 装配方沿留 | e0250 沿留⑲；E-0284 G2/G5 只半闭步进锚 +0x68/+0x6c，provider 锚／帧仍开 |

表中「有提及／见」只表示该地址出现在那份档里；除 E-0284 G4 一项外不判开闭，判读归 B1。

## 3. 本窗账目

- 实现范围：零。
- 验证：未跑（零行为代码，不伪造验证数）。
- 文件面：仅本记录。共享文档零改动，B1 在途两处未碰。
- 提交：本记录一笔，经 `window_stage.py commit` 入库；纯文档，未跑测试套件。

## 4. B1 收口后再开本窗的开工清单

1. 先核三件：e0250.md 有 B1 增补节正文与「落码契约」；EVIDENCE E-0250 行开发列已改；对局台账有 B1 节。任一不见仍是前置未到。
2. 消费按契约分三类落：有静态真值的 cell 接来源；「只能运行期读」的保持显式供给并登记探针地址与采样时机；没闭的边界原样保留。
3. `motion_exec.rs`（1348 行）、`motion_chain.rs`（1249 行）已超 1000 行，新增落子模块。
4. 顺带勘正 `motion_exec.rs` 头注第 21–22 行的预步 callee 句（E-0284 G4 已落码）。
5. 验收照任务书：V-M1..V-M8 保持；新增向量覆盖零元／步进门／尾乘窗／钳制界与派发各支；melee e2e 真图「下令→逐帧位移→到达」位置链。该 e2e 要求「不手工注入状态」，而 cell 现在只能经 `set_motion_cells` 注入——这一条能否成立取决于 B1 对 cell ①的结论：有静态真值就接产品侧来源；若多数 cell 只能运行期读，e2e 只能在显式供给下跑，口径需用户定。
