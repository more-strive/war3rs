# E-0262 消费刀：对局选择集合与选择命令数据链（任务记录）

- 窗口：R2 线F 消费刀（写码窗·纯消费零新 REA job）；日期：2026-11-17。
- 前置核查：HEAD b54e8c05；E-0262 取证面已闭合挂号（TRACKS 361 行，
  「未开发」）；全库 grep 无 E-0262 消费刀认领。目标哈希开工复核
  `testdata/WarcraftIIIFrozenThrone/Game.dll` sha256
  `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 吻合。
- 查库引用（零重证）：E-0262 全档+`_dump/e0260/` 74 体逐读（本窗新读：
  0x6f379120/0x6f379b40/0x6f376360/0x6f373c00/0x6f272340/0x6f272610/
  0x6f272bc0/0x6f272c50）；E-0210（码表/SEND_PATHS/读域体 raw
  e0210-a/e；e0210d18-serializers/send1/xrefs raw）；E-0250 事实F/G。

## 证据契约（已闭字段 → 模型面）

| 事实 | 证据 | 模型承载 |
|---|---|---|
| 选集容器=[player+0x34]；+0xc 链（节点 +4=next/+8=单位） | E-0262② 双站 asm（FUN_6f1e6bf0/FUN_6f379b40） | `SelectionSet` 保序成员表 |
| 计数域 B=[this+0x1f8]（现选中数） | FUN_6f272610 体 | `count()` |
| 12 格预算=0xc−现数；已在链成员逐员 +1 回填 | FUN_6f379120 头+FUN_6f272bc0 链游走比对 | `budget_for()` |
| 提交截断=applied=min(budget,count)；子码 3 强制 12 | FUN_6f373c00 尾段（401-402 行） | `apply()` 截断 |
| count>1∧mode==0→四全局清零 | FUN_6f379120/60-62 | `ApplyReport.globals_cleared` |
| 组域 0..10（>10 拒）；组读取 组号<10→快照、组号 10=空调用方零初始化 | FUN_6f379b40 门+FUN_6f272340 体 | `GroupStore`（11 槽）/`read()` |
| 0x16/0x17 wire=[u8 模式][u16 N][N×(u32,u32)] | 发侧 FUN_6f314340/0x6f314590 + 收侧 FUN_6f314000/0x6f314250 四体同形（本窗直读 raw） | `encode_selection_array_payload`/`decode_selection_array_payload` |
| 0x18 wire=[byte@cmd+0x19][byte@cmd+0x18] | FUN_6f314500+FUN_6f3141d0 收发同序 | `encode_select_control_group_payload` |
| 队列接口=CommandOutbox（门序/0x400/flush_frame） | E-0210 队列刀在库 `netcmd/chain.rs` | `enqueue_*` 三函数（不复制队列） |
| 发送体 VA 单一源 | `netcmd::sendpaths::SEND_PATHS` 0x16/0x17/0x18 行 | `send_body_path()` 查表 |

**未证显式排除（不实现）**：0x16 模式字节值域、0x18 双字节业务语义
（fire 体=通用观察者派发，引擎消费在观察者下游未闭）、(u32,u32) 对域
语义（构造体 FUN_6f2753f0 未取）、框选几何/子组/热键/点击优先级/命令卡
交互（E-0262 未决①..⑧ 沿留）、泵观察者注册边（归移动取证窗）。

## 勘误候选（本窗发现，回写 e0250.md）

E-0250 事实F「尾随 read_dword×2 → wire 序=[...][u32][u32]」与四体原文
不闭合：FUN_6f314250/0x6f314000（收）与 FUN_6f314340/0x6f314590（发）
均止于 N×(u32,u32) 数组对；「read_dword,read_dword」=e0210-commands.txt
表 2 载荷列的数组对扁平记法，非两个额外尾随域。

## 验收输入/预期

1. 空集：apply(∅) → applied=0、globals_cleared=false（count>1 门假）。
2. 重复：预算回填——已有 3 员、重选含 2 旧员 4 新员的快照 → budget=9+2=11，
   applied=min(11,6)=6 全量；选集成员唯一（链域查重语义）。
3. 移除：apply 换选集=旧成员不在新快照即移出（提交原语 applied 数组整体
   覆写语义，FUN_6f373c00 尾段 puVar3[1]=uVar8 覆写）；空快照 apply=清空。
4. 数量边界：现数 12 满员、新快照 5 新员 → budget=0 → applied=0 截断；
   budget=3、快照 7 员 → applied=3（截断保序取前 3）。
5. 组：define(0..10) 存取；read(10)=空（FUN_6f272340 组 10 无分派）；
   组号 11 → 拒（>10 门）。
6. 选择→命令字节链：selection→payload 字节钉值（[mode][N LE][对 LE]）
   →CommandOutbox.enqueue（门开读数）→flush_frame→ChainRecord 命令流
   [0x16][payload] 逐字节断言；0x400 预算门拒绝路径。
7. 收发回环：encode→decode 互逆；截断输入错误面。

## 验证边界

模型 API 与正式入口接线分离：本刀不触 route/input_ring/客户端入口/
tick_exec/world_entry/渲染；未接线即不宣称用户操作完成。零真机步骤。

## 实现范围（收尾实录）

- `crates/war3/src/game_input/selection.rs`（新，~470 行含测试）：
  引擎锚 11 枚+域常量 4 枚（SEL_BUDGET=12/GROUP_INDEX_MAX=10/
  GROUP_READ_DISPATCH_MAX=9/COMMIT_KIND_FORCE_BUDGET=3）；
  `SelectionSnapshot`（保序去重）/`SelectionSet`（count/contains/
  budget_for/apply/apply_with_budget——12−现数+重选回填、
  min(预算,数) 截断、kind==3 强制 12、快照数>1∧mode==0 全局清零）；
  `GroupStore`（0..10 十一组、组 10 读恒空=FUN_6f272340 无分派支）+
  `recall`（三门+模态预算支+循环预算 0 即断）；wire 编解码四体转录
  （0x16/0x17=[u8][u16][N×(u32,u32)]、0x18=[b19][b18]，Truncated/
  Trailing 错误面）；`enqueue_selection_modify`/`enqueue_define_
  control_group`/`enqueue_select_control_group`→`CommandOutbox::
  enqueue`（发送体 VA=SEND_PATHS 查表单一源，不复制队列/编码器）。
- `crates/war3/src/game_input.rs`：+3 行（`pub mod selection;` 声明+
  注释），既有内容零改动。
- `docs/evidence/e0250.md`：+勘误候选段（事实F 尾随双 dword 不成立，
  四体直读论证；payload_min_size 影响面注记归 netcmd 归属窗）。
- `docs/EVIDENCE.md`：E-0262 行开发列 未开发→部分（选择域数据链落码）
  外科单行（evidence_index_format 5/5 绿）。

## 验证结果（实际输出）

- `cargo test -p war3 --lib game_input::selection` **8/8 绿**（预算回填/
  截断/移除覆写/mode 门/kind 强制/组域+组10 空/唤回三门+模态预算+
  组>12/wire 字节钉值+回环+错误面/选择→命令字节链含 flush_frame 帧字节/
  0x400 门/turn 门/SEND_PATHS 锚+引擎锚）。
- 同域回归：`--lib game_input::` 18/18；`--test netcmd_e0210` 10/10；
  `--test input_cmdqueue_e0174_e0210_e0219` 18/18；
  `--test evidence_index_format` 5/5；`cargo check --all-targets` 0 error。
- rustfmt --edition 2021 单文件 clean。
- 语义修正实录（测试驱动）：applied==0 → 输出=空（提交尾段语义；引擎
  中段行为未转录=未决⑥注记，测试断言尾段定谳面）；组唤回预算截断在
  循环侧（预算 0 即断、非逐员扣减）——初版把未证「保持旧选」期望混入
  测试已按证据修正。
- 全量 `war3rs.ps1 test`：**EXIT=0**（cargo test --workspace，`test result:
  ok` 246 套件、0 FAILED；e0253 套件 5/5 绿）。归因注记：收刀中途曾见
  `world_read_units_e0253` 编译红（TickExecCore::try_call 缺失）=该窗
  （plan-world-read-units-e0253-20261117.md 在途）瞬态——终跑时其 lib
  改动已在树内，红自消；本窗未触碰其文件。
- 全量 `war3rs.ps1 build`（release）：**EXIT=0**（0 error；release
  libwar3 rlib 新于 selection.rs=产物含本模块）。
- 日志：/tmp/war3rs-test-e0262.log（246 ok 段+EXIT=0）、
  /tmp/war3rs-build-e0262.log（EXIT=0）。

## 提交实录（2026-11-17 22:30 用户令后提交）

- 主树哨兵 clean → `window_stage.py commit`（临时 index+plumbing+CAS）：
  首笔 19977b6b **扫入事故**——e0250.md 提交了 69 行：纯度检查（22:29，18 行）
  与提交（22:30）之间 he 窗 ev-unitmov-exec-e0250 追加了 ~51 行（事实O/
  job 账本）被工作树整文件暂存卷入（**共享文件暂存必须在提交瞬间重验**，
  记忆配方「以当前 HEAD 重建」的竞速新形态：检查与提交间的写入窗口）。
- **CAS amend 修正**：blob=HEAD~1 e0250.md+仅本刀 18 行段（标记对切
  `## 勘误候选（…E-0262…`..`## 增补三（…ev-unitmov-exec-e0250`，逐字节；
  外窗关键词零断言过）→ 临时 index write-tree→commit-tree -p HEAD~1→
  update-ref CAS → 终笔 **c00d1e35**（5 文件：selection.rs 新增+game_input.rs
  +3+e0250.md 18 行+EVIDENCE.md 外科单行+任务记录；他窗在途内容留工作区
  未动，归其窗自提交）。
- 提交后核对：`git diff HEAD~1 HEAD` e0250.md 外窗关键词=0；EVIDENCE.md
  blob=HEAD 基+单行（工具 SKIP-WORKTREE-SYNC=盘面他窗行未覆盖，正确）。
